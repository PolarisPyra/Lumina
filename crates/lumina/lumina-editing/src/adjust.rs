//! Moving and resizing one note, as a drag with the Pen tool does.
//!
//! See `docs/editing.md` for the behavior this reproduces.

// Rust guideline compliant 2026-10-09

use chunithm_fumen::model::{Chart, FIELD_LANES, LongAttribute, MAX_AIR_HEIGHT, Note, NoteKind};

use crate::selection::NotePath;

/// Where [`move_note`] puts a note; `None` keeps what the note has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Target {
    /// Leftmost lane.
    pub x: Option<i32>,
    /// Position on the timeline.
    pub tick: Option<i32>,
    /// Width in lanes.
    pub width: Option<i32>,
    /// AIR height.
    pub height: Option<i32>,
}

/// Moves the note at `path` toward `target` and returns where it is then (`FUN_1400c48d0`).
///
/// Each part of the move that the note cannot make is dropped on its own, so the note may
/// move in time but not sideways, or not at all:
///
/// - A TAP, ExTAP, FLICK, DAMAGE, HOLD or SLIDE note keeps its height.
/// - A later point of a HOLD or AIR-HOLD only moves in time.
/// - The begin of an AIR-HOLD or AIR-SLIDE only changes height.
/// - The end of a long note stays after the begin and after the point before it; any other
///   later point stays strictly between the begin and the end and off the tick of every
///   other point.
/// - The lanes, the width and the height change together or not at all: the note must stay in
///   the field, 1 to 16 lanes wide, and an AIR-HOLD, AIR-SLIDE or AIR-CRUSH note within the
///   height range.
///
/// With `linked`, every note below the moved one moves by the same amounts, and the lanes,
/// width and height only change if every note below stays in range too. Without it they stay
/// where they are, and the note only moves in time while it stays before all of them.
///
/// The points of a long note are kept in time order, so the note may trade places with its
/// neighbors; paths to those are stale after the call.
///
/// Returns `None` when `path` names no note or an AIR, which has no position of its own.
///
/// # Examples
///
/// ```
/// use lumina_editing::adjust::{self, Target};
/// use lumina_editing::NotePath;
/// use chunithm_fumen::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(0), 0, 4);
/// hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(480), 0, 4));
/// chart.notes.push(hold);
///
/// // The end follows its begin.
/// let target = Target { x: Some(6), tick: Some(240), ..Target::default() };
/// adjust::move_note(&mut chart, &NotePath::root(0), target, true);
/// let end = &chart.notes[0].children[0];
/// assert_eq!((end.x, end.tick), (6, Tick(720)));
///
/// // On its own the end only moves in time, and not onto its begin.
/// let end = NotePath::root(0).child(0);
/// adjust::move_note(&mut chart, &end, Target { x: Some(0), tick: Some(960), ..Target::default() }, true);
/// adjust::move_note(&mut chart, &end, Target { tick: Some(240), ..Target::default() }, true);
/// let end = &chart.notes[0].children[0];
/// assert_eq!((end.x, end.tick), (6, Tick(960)));
/// ```
pub fn move_note(chart: &mut Chart, path: &NotePath, target: Target, linked: bool) -> Option<NotePath> {
    let (min, max) = if chart.metadata.extended_field { (-FIELD_LANES, 2 * FIELD_LANES) } else { (0, FIELD_LANES) };
    let (&index, parent_path) = path.0.split_last()?;
    let parent = if parent_path.is_empty() { None } else { NotePath(parent_path.to_vec()).get(&chart.notes) };
    let note = path.get(&chart.notes)?;
    if note.kind == NoteKind::Air && parent.is_some() {
        return None;
    }
    let begin = note.long_attribute == LongAttribute::Begin;
    let mut by = Shift {
        x: target.x.map_or(0, |x| x - note.x),
        tick: target.tick.map_or(0, |tick| tick - note.tick.0),
        width: target.width.map_or(0, |width| width - note.width),
        height: target.height.map_or(0, |height| height - note.height),
    };
    // Kinds 1 to 7; a CLICK is not among them, and nothing gives one a height to move to.
    let grounded = matches!(
        note.kind,
        NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage | NoteKind::Hold | NoteKind::Slide
    );
    if grounded {
        by.height = 0;
    }
    if matches!(note.kind, NoteKind::Hold | NoteKind::AirHold) && !begin {
        by = Shift { tick: by.tick, ..Shift::default() };
    }
    if matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide) && begin && parent.is_some() {
        by = Shift { height: by.height, ..Shift::default() };
    }
    if let Some(parent) = parent.filter(|_| is_long(note.kind)) {
        let tick = note.tick.0 + by.tick;
        let after_begin = tick > parent.tick.0;
        let free = if matches!(note.long_attribute, LongAttribute::End | LongAttribute::EndNoAction) {
            // The point before the end is taken to be the second to last note below the begin.
            let before = parent.children.len().checked_sub(2).map_or(parent, |i| &parent.children[i]);
            after_begin && tick > before.tick.0
        } else {
            let last = parent.children.last().map_or(tick, |last| last.tick.0);
            after_begin && tick < last && parent.children.iter().all(|point| point.tick.0 != tick)
        };
        if !free {
            by.tick = 0;
        }
    }
    if !by.fits(note, min, max) {
        by = Shift { tick: by.tick, ..Shift::default() };
    }
    if linked {
        if !below_fit(note, by, min, max) {
            by = Shift { tick: by.tick, ..Shift::default() };
        }
    } else if !all_after(note, note.tick.0 + by.tick) {
        by.tick = 0;
    }

    let note = path.get_mut(&mut chart.notes)?;
    by.apply(note);
    if linked {
        shift_below(note, by);
    }
    let Some(parent) = NotePath(parent_path.to_vec()).get_mut(&mut chart.notes) else { return Some(path.clone()) };
    // A stable sort by tick, done on the indices to learn where the moved note ends up.
    let mut order: Vec<usize> = (0..parent.children.len()).collect();
    order.sort_by_key(|&i| parent.children[i].tick);
    let mut points: Vec<Option<Note>> = std::mem::take(&mut parent.children).into_iter().map(Some).collect();
    parent.children = order.iter().filter_map(|&i| points[i].take()).collect();
    Some(NotePath(parent_path.to_vec()).child(order.iter().position(|&i| i == index)?))
}

/// How far a note moves in lanes, ticks, width and height.
#[derive(Debug, Clone, Copy, Default)]
struct Shift {
    x: i32,
    tick: i32,
    width: i32,
    height: i32,
}

impl Shift {
    /// Whether `note` is in the field and in the height range after the shift.
    fn fits(self, note: &Note, min: i32, max: i32) -> bool {
        let (x, width) = (note.x + self.x, note.width + self.width);
        x >= min
            && (1..=FIELD_LANES).contains(&width)
            && x + width <= max
            && (!has_height(note.kind) || (0..=MAX_AIR_HEIGHT).contains(&(note.height + self.height)))
    }

    fn apply(self, note: &mut Note) {
        note.x += self.x;
        note.tick.0 += self.tick;
        note.width += self.width;
        note.height += self.height;
    }
}

/// Whether notes of `kind` have a height of their own.
fn has_height(kind: NoteKind) -> bool {
    matches!(
        kind,
        NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush | NoteKind::AirString | NoteKind::HeavenHold
    )
}

/// Whether notes of `kind` are the points of a long note.
fn is_long(kind: NoteKind) -> bool {
    matches!(
        kind,
        NoteKind::Hold
            | NoteKind::HeavenHold
            | NoteKind::Slide
            | NoteKind::AirHold
            | NoteKind::AirSlide
            | NoteKind::AirCrush
            | NoteKind::AirString
            | NoteKind::Reserved12
    )
}

/// Whether every note below `note` comes after `tick` (`FUN_1400c4ff0`).
fn all_after(note: &Note, tick: i32) -> bool {
    note.children.iter().all(|child| child.tick.0 > tick && all_after(child, tick))
}

/// Whether every note below `note` fits in the field and height range after `by`
/// (`FUN_1400c4ef0`).
fn below_fit(note: &Note, by: Shift, min: i32, max: i32) -> bool {
    note.children.iter().all(|child| by.fits(child, min, max) && below_fit(child, by, min, max))
}

/// Moves every note below `note` by `by` (`FUN_1400c5060`).
fn shift_below(note: &mut Note, by: Shift) {
    for child in &mut note.children {
        by.apply(child);
        shift_below(child, by);
    }
}
