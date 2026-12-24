//! Edit > Transform: flip and scale the selected notes.
//!
//! These act on the selected root notes and everything attached to them; selected attached
//! notes and events are left alone (`FUN_1400e0ac0` collects the roots). See `docs/editing.md`.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Chart, Direction, FIELD_LANES, LongAttribute, Note, NoteKind, Tick};

use crate::selection::Selection;

/// Mirrors a note and its attached notes across the field centre (`FUN_1400ca3c0`).
///
/// Paste Flipped uses this too.
pub(crate) fn mirror(note: &mut Note) {
    note.x = FIELD_LANES - note.width - note.x;
    note.direction = mirrored(note.direction);
    for child in &mut note.children {
        mirror(child);
    }
}

/// The direction pointing the other way horizontally.
fn mirrored(direction: Direction) -> Direction {
    match direction {
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
        Direction::UpLeft => Direction::UpRight,
        Direction::UpRight => Direction::UpLeft,
        Direction::DownLeft => Direction::DownRight,
        Direction::DownRight => Direction::DownLeft,
        Direction::RotateLeft => Direction::RotateRight,
        Direction::RotateRight => Direction::RotateLeft,
        other => other,
    }
}

/// Edit > Transform > Flip Horizontally.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, transform};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4));
/// let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
/// transform::flip_horizontally(&mut chart, &selection);
/// assert_eq!(chart.notes[0].x, 12);
/// ```
pub fn flip_horizontally(chart: &mut Chart, selection: &Selection) {
    for path in selection.roots() {
        if let Some(note) = path.get_mut(&mut chart.notes) {
            mirror(note);
        }
    }
}

/// Long-note kinds whose begin and end trade places when flipped vertically (mask `0x1760`).
fn is_long(kind: NoteKind) -> bool {
    matches!(
        kind,
        NoteKind::Hold | NoteKind::Slide | NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush | NoteKind::Reserved12
    )
}

fn has_air(note: &Note) -> bool {
    note.children.iter().any(|c| c.kind == NoteKind::Air)
}

/// Whether Flip Vertically leaves `root` alone because reversing it would detach an AIR
/// (`FUN_1400ca880`).
fn keeps_orientation(root: &Note) -> bool {
    let heads_air_long = root
        .children
        .iter()
        .any(|c| c.kind == NoteKind::Air && c.children.iter().any(|g| matches!(g.kind, NoteKind::AirHold | NoteKind::AirSlide)));
    let long = is_long(root.kind);
    heads_air_long || (long && has_air(root)) || (long && root.children.last().is_some_and(has_air))
}

/// Reverses `note` in time between `min` and `max` (`FUN_1400caec0`).
fn reverse(note: &mut Note, min: i32, max: i32) {
    for child in &mut note.children {
        reverse(child, min, max);
    }
    note.tick = Tick(max - note.tick.0 + min);
    if is_long(note.kind) && note.long_attribute == LongAttribute::Begin {
        if let Some(end) = note.children.last_mut() {
            std::mem::swap(&mut note.tick, &mut end.tick);
            std::mem::swap(&mut note.x, &mut end.x);
            std::mem::swap(&mut note.width, &mut end.width);
            std::mem::swap(&mut note.height, &mut end.height);
            std::mem::swap(&mut note.timeline, &mut end.timeline);
        }
        note.children.sort_by_key(|c| c.tick);
    }
}

/// Edit > Transform > Flip Vertically: reverses the selected notes in time.
///
/// Ticks are mirrored between the earliest and latest selected object, and a long note's begin
/// and end trade position. Notes carrying an AIR at a point that would move are skipped.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, transform};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4));
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4));
/// let selection: Selection = (0..2).map(|i| Object::Note(NotePath::root(i))).collect();
/// transform::flip_vertically(&mut chart, &selection);
/// assert_eq!((chart.notes[0].tick, chart.notes[1].tick), (Tick(480), Tick(0)));
/// ```
pub fn flip_vertically(chart: &mut Chart, selection: &Selection) {
    let (Some(min), Some(max)) = (selection.min_tick(chart), selection.max_tick(chart)) else { return };
    if min == max {
        return;
    }
    for path in selection.roots() {
        if let Some(note) = path.get_mut(&mut chart.notes)
            && !keeps_orientation(note)
        {
            reverse(note, min, max);
        }
    }
}

/// Edit > Transform > Scale: stretches the selected notes in time by `factor`.
///
/// The earliest selected object stays put. Margrete computes in single precision and truncates
/// (`FUN_1400e0ac0`, command `0x8052`); this does the same so the results match. Events do not
/// move.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, transform};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4));
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(960), 0, 4));
/// let selection: Selection = (0..2).map(|i| Object::Note(NotePath::root(i))).collect();
/// transform::scale_time(&mut chart, &selection, 1.5);
/// assert_eq!(chart.notes[1].tick, Tick(1200));
/// ```
pub fn scale_time(chart: &mut Chart, selection: &Selection, factor: f32) {
    #[expect(clippy::cast_precision_loss, reason = "Margrete scales in single precision")]
    fn scale(note: &mut Note, pivot: i32, factor: f32) {
        note.tick = Tick(((note.tick.0 - pivot) as f32 * factor + pivot as f32) as i32);
        for child in &mut note.children {
            scale(child, pivot, factor);
        }
    }
    let Some(pivot) = selection.min_tick(chart) else { return };
    for path in selection.roots() {
        if let Some(note) = path.get_mut(&mut chart.notes) {
            scale(note, pivot, factor);
        }
    }
}
