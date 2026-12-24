//! The passes that run after the last line.
//!
//! In order: `FUN_14006cd40` (time signatures), `FUN_14006cee0` (BPM), `FUN_14006d3e0`
//! (speeds), the note tick conversion and sort, `FUN_14006d650` (long-note grouping),
//! `FUN_14006da70` (AIR attachment), `FUN_14006dca0` (roots and copy) and `FUN_14004aa40`
//! (pruning). They differ from the `.ugc` passes where noted.

// Rust guideline compliant 2026-10-09

use std::collections::HashMap;

use chunithm_charting::model::{
    BpmChange, Chart, Direction, ExAttribute, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, TICKS_PER_BAR, Tick,
    TimeSignature,
};

use super::{Importer, RawNote};
use chunithm_charting::format_error::{ErrorKind, FormatError};
use crate::normalization::prune;
use crate::ugc::read::build::{bar_start, time_signatures};
use crate::ugc::read::sort::sort;
use crate::ugc::write::truncate;

/// The tempo Margrete adds when tick 0 has none.
const DEFAULT_BPM: f64 = 120.0;

/// Height of every imported note (the raw note constructor `FUN_14006ea40`); `.sus` has no
/// height and the copy does not scale it.
const NOTE_HEIGHT: i32 = 80;

/// Turns the parsed state into a chart.
///
/// # Errors
///
/// Fails when `#TIL` speeds are present and ticks per beat is 0, where Margrete divides by zero.
pub(super) fn build(mut importer: Importer) -> Result<Chart, FormatError> {
    let events = &mut importer.chart.events;
    time_signatures(&mut events.time_signatures);
    let signatures = events.time_signatures.clone();

    for r in &importer.bpm_references {
        if let Some(&bpm) = importer.bpm_definitions.get(&r.id) {
            events.bpm_changes.push(BpmChange {
                id: ObjectId::new(),
                tick: Tick(note_tick(&signatures, r.bar, r.index, r.count)),
                bpm,
            });
        }
    }
    if !events.bpm_changes.iter().any(|e| e.tick == Tick(0)) {
        events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: DEFAULT_BPM });
    }
    sort(&mut events.bpm_changes, |a, b| a.tick < b.tick);

    for s in &importer.speeds {
        // `idiv` faults on division by zero; `ticks_per_bar` is a multiple of 4, so never -1.
        let offset = s.tick.wrapping_mul(TICKS_PER_BAR).checked_div(importer.ticks_per_bar).ok_or_else(|| {
            FormatError::new(ErrorKind::Malformed("ticks_per_beat is 0, so #TIL positions cannot be converted".into()), None)
        })?;
        let tick = truncate(bar_start(&signatures, s.bar)).wrapping_add(offset);
        events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: s.timeline,
            tick: Tick(tick),
            speed: s.speed,
        });
    }
    sort(&mut events.scroll_speeds, |a, b| a.tick < b.tick);

    let arena = &mut importer.notes;
    for n in arena.iter_mut() {
        n.tick = note_tick(&signatures, n.bar, n.index, n.count);
    }
    let mut flat: Vec<usize> = (0..arena.len()).collect();
    sort(&mut flat, |&a, &b| {
        let (a, b) = (&arena[a], &arena[b]);
        a.tick < b.tick || a.tick == b.tick && a.priority > b.priority
    });

    group(arena, &flat);
    attach(arena, &flat);
    importer.chart.notes = flat.iter().copied().filter(|&i| is_root(arena, i)).map(|i| convert(arena, i)).collect();
    prune(&mut importer.chart.notes);
    Ok(importer.chart)
}

/// Tick of pair `index` of `count` in `bar`.
///
/// The bar is split by the length of the last signature at or before the bar as written, even
/// for a negative bar, whose start counts as bar 0.
fn note_tick(signatures: &[TimeSignature], bar: i32, index: i32, count: i32) -> i32 {
    let ratio = signatures
        .iter()
        .take_while(|time_signature| time_signature.bar <= bar)
        .last()
        .map_or(1.0, |time_signature| f64::from(time_signature.numerator) / f64::from(time_signature.denominator));
    let length = truncate(ratio * f64::from(TICKS_PER_BAR));
    // `count` is at least 1.
    truncate(bar_start(signatures, bar)).wrapping_add(length.wrapping_mul(index) / count)
}

/// `FUN_14006d650`: links long-note parts to their begin notes, by kind and group.
fn group(arena: &mut [RawNote], flat: &[usize]) {
    let mut heads: HashMap<(NoteKind, i32), usize> = HashMap::new();
    for &i in flat {
        let kind = arena[i].kind;
        if !matches!(kind, NoteKind::Hold | NoteKind::Slide | NoteKind::AirHold) {
            continue;
        }
        let key = (kind, arena[i].group);
        if arena[i].attribute == LongAttribute::Begin {
            heads.insert(key, i);
            continue;
        }
        let Some(&head) = heads.get(&key) else {
            continue;
        };
        let tick = arena[i].tick;
        if arena[head].children.last().is_none_or(|&c| arena[c].tick != tick) {
            arena[head].children.push(i);
        }
        if matches!(arena[head].kind, NoteKind::Hold | NoteKind::AirHold) {
            arena[i].x = arena[head].x;
            arena[i].width = arena[head].width;
        }
        if matches!(arena[i].attribute, LongAttribute::End | LongAttribute::EndNoAction) {
            heads.remove(&key);
        }
    }
}

/// `FUN_14006da70`: puts each AIR on the ground note it sits on and each AIR-HOLD under its
/// AIR. Unlike `.ugc`, the AIR does not have to follow its ground note in the file.
fn attach(arena: &mut [RawNote], flat: &[usize]) {
    let mut ground_by_place: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    let mut air_up_by_place: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();

    for &i in flat {
        let n = &arena[i];
        let place = (n.tick, n.x, n.width);
        let is_ground = matches!(n.kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage)
            || matches!(n.kind, NoteKind::Hold | NoteKind::Slide) && matches!(n.attribute, LongAttribute::End | LongAttribute::EndNoAction);
        if is_ground {
            ground_by_place.entry(place).or_default().push(i);
        } else if n.kind == NoteKind::Air && n.direction == Direction::Up {
            air_up_by_place.entry(place).or_default().push(i);
        }
    }

    for &a in flat {
        if arena[a].kind != NoteKind::Air {
            continue;
        }
        let place = (arena[a].tick, arena[a].x, arena[a].width);
        let target = ground_by_place.get(&place).and_then(|bucket| {
            bucket
                .iter()
                .copied()
                .find(|&b| !arena[b].children.iter().any(|&c| arena[c].kind == NoteKind::Air))
        });
        if let Some(b) = target {
            arena[b].children.push(a);
        }
    }

    for &a in flat {
        if arena[a].kind != NoteKind::AirHold || arena[a].attribute != LongAttribute::Begin {
            continue;
        }
        let place = (arena[a].tick, arena[a].x, arena[a].width);
        let target = air_up_by_place.get(&place).and_then(|bucket| {
            bucket
                .iter()
                .copied()
                .find(|&b| !arena[b].children.iter().any(|&c| arena[c].kind == NoteKind::AirHold && arena[c].attribute == LongAttribute::Begin))
        });
        if let Some(b) = target {
            arena[b].children.push(a);
        }
    }
}

/// Whether the flat note `i` becomes a top-level note of the chart.
fn is_root(arena: &[RawNote], i: usize) -> bool {
    let n = &arena[i];
    match n.kind {
        NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage => true,
        NoteKind::Hold | NoteKind::Slide if n.attribute == LongAttribute::Begin => {
            n.children.last().is_some_and(|&c| matches!(arena[c].attribute, LongAttribute::End | LongAttribute::EndNoAction))
        }
        _ => false,
    }
}

/// Copies a raw note and its subtree into the model.
fn convert(arena: &[RawNote], i: usize) -> Note {
    let n = &arena[i];
    Note {
        id: ObjectId::new(),
        kind: n.kind,
        long_attribute: n.attribute,
        direction: n.direction,
        ex_attribute: ExAttribute::None,
        variation: 0,
        x: n.x,
        width: n.width,
        height: NOTE_HEIGHT,
        tick: Tick(n.tick),
        timeline: n.timeline,
        crush_interval: 0,
        children: n.children.iter().map(|&c| convert(arena, c)).collect(),
    }
}
