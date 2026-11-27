//! The passes that run after the last line: tick conversion, grouping and the note tree.
//!
//! They follow `FUN_14007d5e0` after its line loop: `FUN_14006cd40` (time signatures),
//! `FUN_14008bc30` (BPM), `FUN_14008bdc0` (speeds), the tick conversion, the version 1-3 sort,
//! `FUN_14008c0b0` (long-note grouping), `FUN_14008c7b0` (AIR attachment), the root selection
//! and copy, and `FUN_14004aa40` (pruning).

// Rust guideline compliant 2026-10-09

use std::collections::HashMap;

use margrete_model::{
    BpmChange, Chart, Direction, ExAttr, LongAttr, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange, TICKS_PER_BAR,
    Tick, TimeSignature,
};

use super::raw::{Entry, Importer, RawNote};
use super::sort::sort;
use super::text::Position;
use crate::error::{ErrorKind, FormatError};
use crate::fixup::prune;
use crate::ugc::write::truncate;

/// First version whose long notes are closed by child lines (`>`), not sorted by tick.
const CHILD_LINES_SINCE: u32 = 4;

/// Last version where an AIR-CRUSH ending on a step gets the "has note" flag.
const CRUSH_STEP_FLAG_BEFORE: u32 = 8;

/// Scale of the stored height relative to the file's height at low precision.
const HEIGHT_SCALE: f64 = 10.0;

/// Turns the parsed state into a chart.
///
/// # Errors
///
/// Fails where Margrete's tick conversion divides by zero or overflows (`@TICKS 0`).
pub(super) fn build(mut st: Importer) -> Result<Chart, FormatError> {
    time_signatures(&mut st.chart.events.time_signatures);
    let conv = Converter { signatures: st.chart.events.time_signatures.clone(), ticks_per_bar: st.ticks_per_bar };

    let events = &mut st.chart.events;
    for e in &st.bpm {
        events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(conv.tick(e.position)?), bpm: e.value });
    }
    for e in &st.scroll_speeds {
        events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: e.timeline,
            tick: Tick(conv.tick(e.position)?),
            speed: e.value,
        });
    }
    sort(&mut events.scroll_speeds, |a, b| a.tick < b.tick);
    for e in &st.note_speeds {
        events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(conv.tick(e.position)?), speed: e.value });
    }

    for note in &mut st.arena {
        note.tick = conv.tick(note.position)?;
    }
    if st.version < CHILD_LINES_SINCE {
        let arena = &st.arena;
        let key = |e: &Entry| match *e {
            Entry::Note(i) => (arena[i].tick, arena[i].priority),
            // Only version 4 and later close long notes with markers.
            Entry::End { .. } => (i32::MAX, 0),
        };
        sort(&mut st.flat, |a, b| {
            let (a, b) = (key(a), key(b));
            a.0 < b.0 || a.0 == b.0 && a.1 > b.1
        });
    }

    group(&mut st);
    attach(&mut st.arena, &st.flat);
    let scale = HEIGHT_SCALE / st.height_divisor;
    let roots: Vec<Note> = st
        .flat
        .iter()
        .filter_map(|e| match *e {
            Entry::Note(i) => Some(i),
            Entry::End { .. } => None,
        })
        .filter(|&i| is_root(&st.arena, i))
        .map(|i| convert(&st.arena, i, scale))
        .collect();
    st.chart.notes = roots;
    prune(&mut st.chart.notes);
    Ok(st.chart)
}

/// `FUN_14006cd40`: ensures a bar 0 signature, then sorts by bar.
pub(crate) fn time_signatures(list: &mut Vec<TimeSignature>) {
    if !list.iter().any(|ts| ts.bar == 0) {
        // 4/4, the signature Margrete adds when bar 0 has none.
        list.push(TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 });
    }
    sort(list, |a, b| a.bar < b.bar);
}

/// Position-to-tick conversion (`FUN_14008cf90`).
struct Converter {
    signatures: Vec<TimeSignature>,
    ticks_per_bar: i32,
}

impl Converter {
    fn tick(&self, p: Position) -> Result<i32, FormatError> {
        let start = bar_start(&self.signatures, p.bar);
        // `idiv` faults on division by zero and on `i32::MIN / -1`.
        let offset = p.tick.wrapping_mul(TICKS_PER_BAR).checked_div(self.ticks_per_bar).ok_or_else(|| {
            FormatError::new(ErrorKind::Malformed("@TICKS is 0, so positions cannot be converted to ticks".into()), None)
        })?;
        Ok(offset.wrapping_add(truncate(start)))
    }
}

/// First tick of `bar`, before truncation; negative bars count as bar 0.
///
/// Each bar is [`TICKS_PER_BAR`] times the ratio of the last signature at or before it, and the
/// sum is rounded down. `signatures` must be sorted by bar.
pub(crate) fn bar_start(signatures: &[TimeSignature], bar: i32) -> f64 {
    let bar = bar.max(0);
    let mut acc = 0.0_f64;
    let mut prev = 0_i32;
    let mut ratio = 1.0_f64;
    for ts in signatures {
        if bar < ts.bar {
            break;
        }
        acc += f64::from(ts.bar.wrapping_sub(prev).wrapping_mul(TICKS_PER_BAR)) * ratio;
        ratio = f64::from(ts.numerator) / f64::from(ts.denominator);
        prev = ts.bar;
    }
    (f64::from(bar.wrapping_sub(prev).wrapping_mul(TICKS_PER_BAR)) * ratio + acc).floor()
}

/// `FUN_14008c0b0`: links long-note parts to their begin notes.
fn group(st: &mut Importer) {
    // One `std::map<int, note>` per long-note kind, keyed by group; only lookups matter.
    let mut maps: HashMap<(NoteKind, i32), usize> = HashMap::new();
    let arena = &mut st.arena;
    for entry in &st.flat {
        match *entry {
            Entry::End { kind, group } => {
                if is_long(kind)
                    && let Some(&head) = maps.get(&(kind, group))
                {
                    close(arena, head, st.version);
                }
            }
            Entry::Note(i) => {
                let kind = arena[i].kind;
                if !is_long(kind) {
                    continue;
                }
                let group = arena[i].group;
                if arena[i].attr == LongAttr::Begin {
                    if kind == NoteKind::Reserved12 {
                        arena[i].kind = NoteKind::AirCrush;
                    }
                    maps.insert((kind, group), i);
                    continue;
                }
                let Some(&head) = maps.get(&(kind, group)) else {
                    continue;
                };
                let tick = arena[i].tick;
                if arena[head].children.last().is_none_or(|&c| arena[c].tick != tick) {
                    if arena[i].kind == NoteKind::Reserved12 {
                        arena[i].kind = NoteKind::AirCrush;
                    }
                    arena[head].children.push(i);
                }
                if matches!(arena[head].kind, NoteKind::Hold | NoteKind::AirHold) {
                    arena[i].x = arena[head].x;
                    arena[i].width = arena[head].width;
                }
                if matches!(arena[i].attr, LongAttr::End | LongAttr::EndNoAction) {
                    maps.remove(&(kind, group));
                }
            }
        }
    }
}

/// The kinds `FUN_14008c0b0` groups (mask `0x1760`).
fn is_long(kind: NoteKind) -> bool {
    matches!(
        kind,
        NoteKind::Hold | NoteKind::Slide | NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush | NoteKind::Reserved12
    )
}

/// Applies a version 4+ end marker to the long note `head`.
fn close(arena: &mut [RawNote], head: usize, version: u32) {
    let Some(&last) = arena[head].children.last() else {
        return;
    };
    let end_or_no_action = |attr| {
        if attr == LongAttr::Control { LongAttr::EndNoAction } else { LongAttr::End }
    };
    match arena[head].kind {
        NoteKind::Hold | NoteKind::Slide => arena[last].attr = LongAttr::End,
        NoteKind::AirHold => {
            arena[last].attr = end_or_no_action(arena[last].attr);
            let count = arena[head].children.len().saturating_sub(1);
            for idx in 0..count {
                let c = arena[head].children[idx];
                arena[c].attr = LongAttr::Step;
            }
        }
        NoteKind::AirSlide => arena[last].attr = end_or_no_action(arena[last].attr),
        NoteKind::AirCrush => {
            if version < CRUSH_STEP_FLAG_BEFORE && arena[last].attr == LongAttr::Step {
                arena[last].ex_attr = ExAttr::HasNote;
            }
            arena[last].attr = LongAttr::End;
        }
        _ => {}
    }
}

/// `FUN_14008c7b0`: puts each AIR under the ground note it sits on and each AIR-HOLD or
/// AIR-SLIDE under its AIR.
fn attach(arena: &mut [RawNote], flat: &[Entry]) {
    let mut ground_by_place: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    let mut air_up_by_place: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    let mut notes = Vec::with_capacity(flat.len());

    for entry in flat {
        let Entry::Note(i) = *entry else { continue };
        notes.push(i);
        let n = &arena[i];
        let place = (n.tick, n.x, n.width);
        let is_ground = matches!(n.kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage)
            || matches!(n.kind, NoteKind::Hold | NoteKind::Slide) && matches!(n.attr, LongAttr::End | LongAttr::EndNoAction);
        if is_ground {
            ground_by_place.entry(place).or_default().push(i);
        } else if n.kind == NoteKind::Air && n.direction == Direction::Up {
            air_up_by_place.entry(place).or_default().push(i);
        }
    }

    for &a in &notes {
        if arena[a].kind != NoteKind::Air {
            continue;
        }
        let place = (arena[a].tick, arena[a].x, arena[a].width);
        let prev_kind = arena[a].prev_kind;
        let target = ground_by_place.get(&place).and_then(|bucket| {
            bucket.iter().copied().find(|&b| {
                let n = &arena[b];
                prev_kind == Some(n.kind) && !n.children.iter().any(|&c| arena[c].kind == NoteKind::Air)
            })
        });
        if let Some(b) = target {
            arena[b].children.push(a);
        }
    }

    for kind in [NoteKind::AirHold, NoteKind::AirSlide] {
        for &a in &notes {
            if arena[a].kind != kind || arena[a].attr != LongAttr::Begin {
                continue;
            }
            let place = (arena[a].tick, arena[a].x, arena[a].width);
            let target = air_up_by_place.get(&place).and_then(|bucket| {
                bucket.iter().copied().find(|&b| {
                    !arena[b].children.iter().any(|&c| {
                        matches!(arena[c].kind, NoteKind::AirHold | NoteKind::AirSlide) && arena[c].attr == LongAttr::Begin
                    })
                })
            });
            if let Some(b) = target {
                arena[b].children.push(a);
            }
        }
    }
}

/// Whether the flat note `i` becomes a top-level note of the chart.
fn is_root(arena: &[RawNote], i: usize) -> bool {
    let n = &arena[i];
    match n.kind {
        NoteKind::Click | NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage => true,
        NoteKind::Hold | NoteKind::Slide | NoteKind::AirCrush if n.attr == LongAttr::Begin => {
            n.children.last().is_some_and(|&c| matches!(arena[c].attr, LongAttr::End | LongAttr::EndNoAction))
        }
        _ => false,
    }
}

/// Copies a raw note and its subtree into the model, scaling heights.
fn convert(arena: &[RawNote], i: usize, scale: f64) -> Note {
    let n = &arena[i];
    Note {
        id: ObjectId::new(),
        kind: n.kind,
        long_attr: n.attr,
        direction: n.direction,
        ex_attr: n.ex_attr,
        variation: n.variation,
        x: n.x,
        width: n.width,
        height: truncate(scale * f64::from(n.height)),
        tick: Tick(n.tick),
        timeline: n.timeline,
        crush_interval: n.crush_interval,
        children: n.children.iter().map(|&c| convert(arena, c, scale)).collect(),
    }
}
