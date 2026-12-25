//! Note-chain helpers, intrinsic validation, `ExPromote` (`0x0122f280`), and `SLA` resolution (`0x0122edb0`).

use std::collections::HashMap;
use std::fmt;

use crate::geometry::FIELD_LANES;
use crate::time::Tick;
use crate::types::{Direction, ExAttribute, LongAttribute, Note, NoteKind};

/// `chusanApp.exe:0x0122edf0` adds `+0.0052083335` beats (`+1/192` beat = `+0.5` `.c2s` ticks
/// = `+2.5` model ticks) before comparing a note's position against `[sla.start, sla.end)`.
/// Expressed in half-ticks (`2 * tick + 5`) so integer arithmetic is exact.
pub const SLA_TOLERANCE_HALF_TICKS: i64 = 5;

/// A CHUNITHM `SLA` (Soflan Area) rectangle in `(tick, lane)` space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoflanArea {
    pub start_tick: Tick,
    pub end_tick: Tick,
    pub x0: i32,
    pub x1: i32,
    pub timeline: i32,
}

/// Resolves the scroll-speed timeline (`area_id`) for a note/node at `(tick, x, width)`,
/// matching `chusanApp.exe:0x0122edb0`:
/// - Half-open time interval: `area.start_tick <= tick + 2.5 && tick + 2.5 < area.end_tick`
///   (`+0.0052083335` beats = `+1/192` beat = `+0.5` `.c2s` ticks = `+2.5` model ticks).
/// - Exact lane containment: `area.x0 <= x && x + width <= area.x1`.
/// - **Maximum** matching `area.timeline` wins (default `0`).
#[must_use]
pub fn resolve_soflan_area(areas: &[SoflanArea], tick: Tick, x: i32, width: i32) -> i32 {
    let query_half = i64::from(tick.0) * 2 + SLA_TOLERANCE_HALF_TICKS;
    let x_end = x + width;
    let mut best = 0_i32;
    for area in areas {
        let start_half = i64::from(area.start_tick.0) * 2;
        let end_half = i64::from(area.end_tick.0) * 2;
        if area.timeline > best
            && start_half <= query_half
            && query_half < end_half
            && area.x0 <= x
            && x_end <= area.x1
        {
            best = area.timeline;
        }
    }
    best
}

/// Recursively applies [`resolve_soflan_area`] to every node in a note tree.
pub fn apply_soflan_areas(note: &mut Note, areas: &[SoflanArea]) {
    if areas.is_empty() {
        return;
    }
    note.timeline = resolve_soflan_area(areas, note.tick, note.x, note.width);
    for child in &mut note.children {
        apply_soflan_areas(child, areas);
    }
}

/// Counts of notes promoted by [`ex_promote_notes`] (`chusanApp.exe:0x0122f280`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExPromotionStats {
    pub taps_promoted: usize,
    pub holds_promoted: usize,
    pub slides_promoted: usize,
}

/// Builds the `(tick, lane) -> Direction` Ex-coverage map used by `chusanApp.exe:0x0122f280`.
///
/// Every `ExTap` (`CHR`) and Ex-head `Hold`/`HeavenHold`/`Slide` (`HXD`/`HHX`/`SXD`/`SXC`)
/// registers its head `(tick, lane)` cells (first writer wins).
#[must_use]
pub fn build_ex_promotion_map(notes: &[Note]) -> HashMap<(Tick, i32), Direction> {
    let mut coverage: HashMap<(Tick, i32), Direction> = HashMap::new();
    for note in notes {
        let is_ex_source = match note.kind {
            NoteKind::ExTap => true,
            NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide => {
                note.ex_attribute == ExAttribute::ExJudge
            }
            _ => false,
        };
        if !is_ex_source || note.width <= 0 {
            continue;
        }
        let dir = if note.direction == Direction::None { Direction::Up } else { note.direction };
        for lane in note.x..(note.x + note.width) {
            coverage.entry((note.tick, lane)).or_insert(dir);
        }
    }
    coverage
}

/// Returns `Some(direction)` if `note` should be promoted to Ex under `coverage`
/// (`chusanApp.exe:0x0122f280`: non-Ex `Tap`/`Hold`/`HeavenHold`/`Slide` whose full head span
/// `[x..x + width)` is covered at `note.tick`).
#[must_use]
pub fn promoted_ex_direction<S: std::hash::BuildHasher>(
    coverage: &HashMap<(Tick, i32), Direction, S>,
    note: &Note,
) -> Option<Direction> {
    if coverage.is_empty() || note.width <= 0 {
        return None;
    }
    let candidate = match note.kind {
        NoteKind::Tap => true,
        NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide => {
            note.ex_attribute != ExAttribute::ExJudge
        }
        _ => false,
    };
    if !candidate {
        return None;
    }
    let mut first_dir: Option<Direction> = None;
    for lane in note.x..(note.x + note.width) {
        let dir = coverage.get(&(note.tick, lane)).copied()?;
        if first_dir.is_none() {
            first_dir = Some(dir);
        }
    }
    first_dir
}

/// Runs `chusanApp.exe:0x0122f280` (`ExPromote`) across a slice of root notes.
///
/// Every `ExTap` (`CHR`) and Ex-head `Hold`/`HeavenHold`/`Slide` (`HXD`/`HHX`/`SXD`/`SXC`)
/// registers its head `(tick, lane)` cells with its effect direction (first writer wins).
/// Any non-Ex `Tap`, `Hold`, `HeavenHold`, or `Slide` whose entire head lane span
/// `[x..x + width)` is covered at the same tick is promoted to Ex and inherits the leftmost
/// covering lane's direction.
pub fn ex_promote_notes(notes: &mut [Note]) -> ExPromotionStats {
    let coverage = build_ex_promotion_map(notes);
    let mut stats = ExPromotionStats::default();
    if coverage.is_empty() {
        return stats;
    }
    for note in notes.iter_mut() {
        let Some(dir) = promoted_ex_direction(&coverage, note) else {
            continue;
        };
        note.direction = dir;
        match note.kind {
            NoteKind::Tap => {
                note.kind = NoteKind::ExTap;
                stats.taps_promoted += 1;
            }
            NoteKind::Hold | NoteKind::HeavenHold => {
                note.ex_attribute = ExAttribute::ExJudge;
                stats.holds_promoted += 1;
            }
            NoteKind::Slide => {
                note.ex_attribute = ExAttribute::ExJudge;
                stats.slides_promoted += 1;
            }
            _ => {}
        }
    }
    stats
}

/// Returns whether `note` or any descendant extends outside the standard 16-lane field `0..16`.
#[must_use]
pub fn note_outside_standard_field(note: &Note) -> bool {
    note.x < 0
        || note.x + note.width > FIELD_LANES
        || note.children.iter().any(note_outside_standard_field)
}

/// Returns whether `note` has an attached AIR arrow child (`NoteKind::Air`).
#[must_use]
pub fn has_air_child(note: &Note) -> bool {
    note.children.iter().any(|c| c.kind == NoteKind::Air)
}

/// Returns the terminal end node (`LongAttribute::End` or `EndNoAction`) of a long note, if any.
#[must_use]
pub fn end_node(note: &Note) -> Option<&Note> {
    note.children
        .iter()
        .rev()
        .find(|c| matches!(c.long_attribute, LongAttribute::End | LongAttribute::EndNoAction))
}

/// Returns the maximum tick across `note` and all its descendants.
#[must_use]
pub fn max_note_tick(note: &Note) -> Tick {
    let mut best = note.tick;
    note.walk(&mut |n| {
        if n.tick > best {
            best = n.tick;
        }
    });
    best
}

/// Structural invariant violation detected by [`validate_note_tree`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteValidationError {
    /// Width was less than 1.
    NonPositiveWidth { kind: NoteKind, tick: Tick, width: i32 },
    /// Long-note child tick preceded its predecessor.
    NonMonotonicLongTick { kind: NoteKind, prev: Tick, next: Tick },
    /// Long-note root had no terminal child (`End` / `EndNoAction`).
    MissingLongEnd { kind: NoteKind, tick: Tick },
}

impl fmt::Display for NoteValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveWidth { kind, tick, width } => {
                write!(f, "{kind:?} at tick {tick} has non-positive width {width}")
            }
            Self::NonMonotonicLongTick { kind, prev, next } => {
                write!(f, "{kind:?} child tick {next} precedes {prev}")
            }
            Self::MissingLongEnd { kind, tick } => {
                write!(f, "{kind:?} at tick {tick} has no terminal end node")
            }
        }
    }
}

impl std::error::Error for NoteValidationError {}

/// Validates intrinsic structural invariants of a note tree.
///
/// # Errors
/// Returns the first [`NoteValidationError`] encountered.
pub fn validate_note_tree(note: &Note) -> Result<(), NoteValidationError> {
    if note.width < 1 {
        return Err(NoteValidationError::NonPositiveWidth {
            kind: note.kind,
            tick: note.tick,
            width: note.width,
        });
    }
    let is_long_begin = matches!(
        note.kind,
        NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide | NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush
    ) && note.long_attribute == LongAttribute::Begin;
    if is_long_begin {
        let mut prev_tick = note.tick;
        let mut saw_end = false;
        for child in &note.children {
            if child.kind == note.kind {
                if child.tick < prev_tick {
                    return Err(NoteValidationError::NonMonotonicLongTick {
                        kind: note.kind,
                        prev: prev_tick,
                        next: child.tick,
                    });
                }
                prev_tick = child.tick;
                if matches!(child.long_attribute, LongAttribute::End | LongAttribute::EndNoAction) {
                    saw_end = true;
                }
            }
        }
        if !saw_end {
            return Err(NoteValidationError::MissingLongEnd { kind: note.kind, tick: note.tick });
        }
    }
    for child in &note.children {
        validate_note_tree(child)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sla_is_half_open_with_tolerance_and_picks_max_timeline() {
        let areas = [
            SoflanArea { start_tick: Tick(1000), end_tick: Tick(2000), x0: 0, x1: 4, timeline: 15 },
            SoflanArea { start_tick: Tick(1000), end_tick: Tick(2000), x0: 0, x1: 8, timeline: 21 },
            SoflanArea { start_tick: Tick(1000), end_tick: Tick(2000), x0: 0, x1: 8, timeline: 20 },
        ];
        // Max timeline (21) wins over earlier (15) and later smaller (20).
        assert_eq!(resolve_soflan_area(&areas, Tick(1000), 0, 3), 21);
        // End boundary is excluded (`2000 + 2.5 >= 2000`).
        assert_eq!(resolve_soflan_area(&areas, Tick(2000), 0, 3), 0);
        // Tolerance allows a note 2 model ticks before start (`998 + 2.5 >= 1000`), not 5 ticks before.
        assert_eq!(resolve_soflan_area(&areas, Tick(998), 0, 3), 21);
        assert_eq!(resolve_soflan_area(&areas, Tick(995), 0, 3), 0);
        // 1 c2s tick (5 model ticks) duration SLA matches the note at start.
        let one_tick = [SoflanArea { start_tick: Tick(1000), end_tick: Tick(1005), x0: 0, x1: 4, timeline: 6 }];
        assert_eq!(resolve_soflan_area(&one_tick, Tick(1000), 0, 4), 6);
        assert_eq!(resolve_soflan_area(&one_tick, Tick(1005), 0, 4), 0);
    }

    #[test]
    fn ex_promote_promotes_covered_tap_and_hold_with_first_direction() {
        let mut ex = Note::new(NoteKind::ExTap, LongAttribute::None, Tick(480), 0, 8);
        ex.direction = Direction::Center;
        let tap_covered = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 2, 4);
        let tap_partial = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 6, 4);
        let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(480), 0, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(960), 0, 4));
        let mut notes = vec![ex, tap_covered, tap_partial, hold];

        let stats = ex_promote_notes(&mut notes);
        assert_eq!(stats, ExPromotionStats { taps_promoted: 1, holds_promoted: 1, slides_promoted: 0 });
        assert_eq!(notes[1].kind, NoteKind::ExTap);
        assert_eq!(notes[1].direction, Direction::Center);
        assert_eq!(notes[2].kind, NoteKind::Tap);
        assert_eq!(notes[3].ex_attribute, ExAttribute::ExJudge);
        assert_eq!(notes[3].direction, Direction::Center);
    }
}
