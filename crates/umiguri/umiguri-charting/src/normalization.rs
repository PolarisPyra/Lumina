//! Fix-ups Margrete applies to a chart right after loading it.
//!
//! - [`sort_events`] (`FUN_14004a460`) runs after `.mgxc` and `MGCF0` loads.
//! - [`prune`] (`FUN_14004aa40`) runs after `MGCF0` and `.ugc` loads.
//! - [`upgrade_legacy`] runs when File > Import opens a `.ugc` file older than `@VER 8`:
//!   `FUN_140063ba0` (AIR-CRUSH steps), then `FUN_140064720` (ExTAP Out-In).
//!
//! Sources: `research/out/decomp_ugc_import_open.c`, `research/out/crush_fix.asm` and
//! `research/out/decomp_crush_helpers.c`.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Chart, Direction, Events, ExAttribute, LongAttribute, Note, NoteKind, Tick};

use crate::ugc::write::truncate;

/// What the legacy upgrade (`FUN_140063ba0`, `FUN_140064720`) changed, as listed in Margrete's "the chart is fixed" message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Upgrade {
    /// Kind of change.
    pub kind: UpgradeKind,
    /// Index of the changed note in [`Chart::notes`].
    pub note: usize,
}

/// Kinds of [`Upgrade`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeKind {
    /// The AIR-CRUSH's judged steps had uneven spacing; each became its own head-only AIR-CRUSH,
    /// appended to the chart, and the steps were removed (report code 21).
    CrushStepsSplit,
    /// The ExTAP used the retired Out-In effect and now uses Center (report code 20).
    ExTapOutIn,
}

/// Sorts time signatures by bar and tempo, scroll-speed and note-speed changes by tick.
///
/// The sort is stable, as the original `std::stable_sort`, so equal positions keep file order.
pub(crate) fn sort_events(events: &mut Events) {
    events.time_signatures.sort_by_key(|e| e.bar);
    events.bpm_changes.sort_by_key(|e| e.tick);
    events.scroll_speeds.sort_by_key(|e| e.tick);
    events.note_speeds.sort_by_key(|e| e.tick);
}

/// Removes AIR-HOLD and AIR-SLIDE begins that have no parts, at any depth.
pub(crate) fn prune(notes: &mut Vec<Note>) {
    notes.retain(|c| {
        !(matches!(c.kind, NoteKind::AirHold | NoteKind::AirSlide) && c.long_attribute == LongAttribute::Begin && c.children.is_empty())
    });
    for note in notes {
        prune(&mut note.children);
    }
}

/// Rewrites notes that `.ugc` versions before 8 express differently.
///
/// AIR-CRUSHes with interval 0 come first, in chart order. Their [`ExAttribute::HasNote`] flags on
/// the head and the last part, and their step parts, become a judgement interval where they
/// can; otherwise every step turns into a separate head-only AIR-CRUSH appended to the chart.
/// Then every top-level ExTAP with [`Direction::OutIn`] gets [`Direction::Center`].
///
/// Only top-level notes are visited. Indices in the result stay valid because new notes are
/// only appended.
pub(crate) fn upgrade_legacy(chart: &mut Chart) -> Vec<Upgrade> {
    let mut upgrades = Vec::new();
    let mut added = Vec::new();
    for (i, note) in chart.notes.iter_mut().enumerate() {
        if note.kind == NoteKind::AirCrush
            && note.long_attribute == LongAttribute::Begin
            && note.crush_interval == 0
            && upgrade_crush(note, &mut added)
        {
            upgrades.push(Upgrade { kind: UpgradeKind::CrushStepsSplit, note: i });
        }
    }
    chart.notes.append(&mut added);
    for (i, note) in chart.notes.iter_mut().enumerate() {
        if note.kind == NoteKind::ExTap && note.direction == Direction::OutIn {
            note.direction = Direction::Center;
            upgrades.push(Upgrade { kind: UpgradeKind::ExTapOutIn, note: i });
        }
    }
    upgrades
}

/// Upgrades one AIR-CRUSH; returns whether Margrete reports it.
///
/// Margrete reads the last part without checking that one exists. The import never builds an
/// AIR-CRUSH begin without parts, and this function leaves such a note unchanged.
fn upgrade_crush(head: &mut Note, added: &mut Vec<Note>) -> bool {
    let Some(last) = head.children.last() else {
        return false;
    };
    let (last_x, last_width, last_height, last_tick) = (last.x, last.width, last.height, last.tick);
    let head_flag = head.ex_attribute == ExAttribute::HasNote;
    let last_flag = last.ex_attribute == ExAttribute::HasNote;

    // Judged parts are steps and a flagged end. They are evenly spaced when each one lies the
    // same number of ticks after the previous judged part (or the head).
    let judged = |c: &Note| c.long_attribute == LongAttribute::Step || c.long_attribute == LongAttribute::End && c.ex_attribute == ExAttribute::HasNote;
    let mut interval = None;
    let mut even = true;
    let mut previous = head.tick.0;
    for c in head.children.iter().filter(|c| judged(c)) {
        let gap = c.tick.0.wrapping_sub(previous);
        if *interval.get_or_insert(gap) != gap {
            even = false;
            break;
        }
        previous = c.tick.0;
    }
    let any_judged = interval.is_some();

    head.ex_attribute = ExAttribute::None;
    if let Some(last) = head.children.last_mut() {
        last.ex_attribute = ExAttribute::None;
    }

    let remove_steps = |head: &mut Note| head.children.retain(|c| c.long_attribute != LongAttribute::Step);
    match (head_flag, last_flag) {
        (true, true) if even => {
            if let Some(interval) = interval {
                head.crush_interval = interval;
                remove_steps(head);
                return false;
            }
        }
        (_, false) if !any_judged => {
            head.crush_interval = if head_flag { CRUSH_HEAD_ONLY } else { 0 };
            return false;
        }
        (false, true) if !any_judged => {
            head.crush_interval = 0;
            remove_steps(head);
            added.push(head_only_crush(last_x, last_width, last_height, last_tick));
            return false;
        }
        _ => {}
    }

    // Each step becomes a head-only AIR-CRUSH placed on the line between the parts around it.
    // Steps after the last other part are dropped.
    let mut steps: Vec<Tick> = Vec::new();
    let mut from = (head.tick, head.x, head.width, head.height);
    for c in &head.children {
        if c.long_attribute == LongAttribute::Step {
            steps.push(c.tick);
            continue;
        }
        for &tick in &steps {
            let (x, width, height) = interpolate(from, c, tick);
            added.push(head_only_crush(x, width, height, tick));
        }
        steps.clear();
        from = (c.tick, c.x, c.width, c.height);
    }
    head.crush_interval = if head_flag { CRUSH_HEAD_ONLY } else { 0 };
    if last_flag {
        added.push(head_only_crush(last_x, last_width, last_height, last_tick));
    }
    remove_steps(head);
    true
}

/// Lane, width and height of a step at `tick` between `from` and `to`, as Margrete computes them.
///
/// The fraction is computed in `f64` from `f32` operands and stored as `f32`; the blend is
/// computed in `f64`, stored as `f32`, then floored (lane), ceiled (width) or rounded half
/// away from zero (height, `FUN_1402ad884`) and truncated to an integer.
#[expect(clippy::cast_precision_loss, reason = "Margrete converts the integers to float")]
fn interpolate((tick0, x0, width0, height0): (Tick, i32, i32, i32), to: &Note, tick: Tick) -> (i32, i32, i32) {
    let f = |v: i32| f64::from(v as f32);
    let t = f64::from(((f(tick.0) - f(tick0.0)) / (f(to.tick.0) - f(tick0.0))) as f32);
    let u = 1.0 - t;
    let blend = |a: i32, b: i32| (f(a) * u + f(b) * t) as f32;
    let integer = |v: f32| truncate(f64::from(v));
    (integer(blend(x0, to.x).floor()), integer(blend(width0, to.width).ceil()), integer(blend(height0, to.height).round()))
}

/// `FUN_140064590`: a head-only AIR-CRUSH with no colour, ending one tick after it starts.
fn head_only_crush(x: i32, width: i32, height: i32, tick: Tick) -> Note {
    let mut head = Note::new(NoteKind::AirCrush, LongAttribute::Begin, tick, x, width);
    head.height = height;
    head.variation = CRUSH_COLOUR_NONE;
    head.crush_interval = CRUSH_HEAD_ONLY;
    let mut end = Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(tick.0.wrapping_add(1)), x, width);
    end.height = height;
    head.children.push(end);
    head
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::ObjectId;

    use super::*;

    fn crush(tick: i32, x: i32, width: i32, height: i32, flag: bool) -> Note {
        let mut head = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(tick), x, width);
        head.height = height;
        if flag {
            head.ex_attribute = ExAttribute::HasNote;
        }
        head
    }

    fn part(attribute: LongAttribute, tick: i32, x: i32, width: i32, height: i32, flag: bool) -> Note {
        let mut c = crush(tick, x, width, height, flag);
        c.long_attribute = attribute;
        c
    }

    fn chart(notes: Vec<Note>) -> Chart {
        Chart { notes, ..Chart::default() }
    }

    #[test]
    fn evenly_spaced_steps_become_an_interval() {
        let mut head = crush(0, 0, 4, 80, true);
        head.children = vec![part(LongAttribute::Step, 120, 0, 4, 80, false), part(LongAttribute::End, 240, 0, 4, 80, true)];
        let mut c = chart(vec![head]);
        assert_eq!(upgrade_legacy(&mut c), []);

        let mut want = crush(0, 0, 4, 80, false);
        want.crush_interval = 120;
        want.children = vec![part(LongAttribute::End, 240, 0, 4, 80, false)];
        assert_eq!(c.notes, [want]);
    }

    #[test]
    fn unflagged_crush_without_steps_keeps_interval_0() {
        let mut head = crush(0, 0, 4, 80, false);
        head.children = vec![part(LongAttribute::End, 240, 0, 4, 80, false)];
        let mut c = chart(vec![head.clone()]);
        assert_eq!(upgrade_legacy(&mut c), []);
        assert_eq!(c.notes, [head]);
    }

    #[test]
    fn flagged_head_without_steps_is_head_only() {
        let mut head = crush(0, 0, 4, 80, true);
        head.children = vec![part(LongAttribute::End, 240, 0, 4, 80, false)];
        let mut c = chart(vec![head]);
        assert_eq!(upgrade_legacy(&mut c), []);
        assert_eq!(c.notes[0].crush_interval, CRUSH_HEAD_ONLY);
        assert_eq!(c.notes[0].ex_attribute, ExAttribute::None);
    }

    #[test]
    fn flagged_end_without_steps_still_splits() {
        let mut head = crush(0, 0, 4, 80, false);
        head.children = vec![part(LongAttribute::Control, 120, 2, 4, 80, false), part(LongAttribute::End, 240, 1, 3, 90, false)];
        head.children[1].ex_attribute = ExAttribute::HasNote;
        // A flagged end counts as judged, so this goes through the general branch.
        let mut c = chart(vec![head]);
        assert_eq!(upgrade_legacy(&mut c), [Upgrade { kind: UpgradeKind::CrushStepsSplit, note: 0 }]);
        assert_eq!(c.notes[1], head_only_crush(1, 3, 90, Tick(240)));
    }

    #[test]
    fn uneven_steps_split_into_crushes() {
        let mut head = crush(0, 0, 4, 0, true);
        head.children = vec![
            part(LongAttribute::Step, 100, 0, 0, 0, false),
            part(LongAttribute::Step, 150, 0, 0, 0, false),
            part(LongAttribute::Control, 200, 10, 7, 25, false),
            part(LongAttribute::Step, 300, 0, 0, 0, false),
            part(LongAttribute::End, 400, 0, 0, 0, false),
            part(LongAttribute::Step, 500, 0, 0, 0, false),
        ];
        let tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4);
        let mut c = chart(vec![head, tap]);
        assert_eq!(upgrade_legacy(&mut c), [Upgrade { kind: UpgradeKind::CrushStepsSplit, note: 0 }]);

        assert_eq!(c.notes[0].crush_interval, CRUSH_HEAD_ONLY);
        let kept: Vec<_> = c.notes[0].children.iter().map(|n| n.long_attribute).collect();
        assert_eq!(kept, [LongAttribute::Control, LongAttribute::End]);
        // From (0, 4, 0) at tick 0 to (10, 7, 25) at 200: t = 0.5 and 0.75.
        // From (10, 7, 25) at 200 to (0, 0, 0) at 400: t = 0.5. The step at 500 is dropped.
        assert_eq!(
            c.notes[2..],
            [head_only_crush(5, 6, 13, Tick(100)), head_only_crush(7, 7, 19, Tick(150)), head_only_crush(5, 4, 13, Tick(300)),]
        );
    }

    #[test]
    fn crushes_with_an_interval_are_left_alone() {
        let mut head = crush(0, 0, 4, 80, true);
        head.crush_interval = 60;
        head.children = vec![part(LongAttribute::Step, 100, 0, 4, 80, false), part(LongAttribute::End, 240, 0, 4, 80, true)];
        let mut c = chart(vec![head.clone()]);
        assert_eq!(upgrade_legacy(&mut c), []);
        assert_eq!(c.notes, [head]);
    }

    #[test]
    fn extap_out_in_becomes_center() {
        let mut extap = Note::new(NoteKind::ExTap, LongAttribute::None, Tick(0), 0, 4);
        extap.direction = Direction::OutIn;
        let mut c = chart(vec![Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4), extap]);
        assert_eq!(upgrade_legacy(&mut c), [Upgrade { kind: UpgradeKind::ExTapOutIn, note: 1 }]);
        assert_eq!(c.notes[1].direction, Direction::Center);
    }

    #[test]
    fn events_sort_stably() {
        let mut events = Events {
            bpm_changes: vec![
                chunithm_charting::model::BpmChange { id: ObjectId::new(), tick: Tick(960), bpm: 1.0 },
                chunithm_charting::model::BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 2.0 },
                chunithm_charting::model::BpmChange { id: ObjectId::new(), tick: Tick(960), bpm: 3.0 },
            ],
            ..Events::default()
        };
        sort_events(&mut events);
        let bpm: Vec<_> = events.bpm_changes.iter().map(|e| e.bpm).collect();
        assert_eq!(bpm, [2.0, 1.0, 3.0]);
    }
}
