//! Creating notes, as the Pen tool does.
//!
//! See `docs/editing.md` for the behavior this reproduces.

// Rust guideline compliant 2026-10-09

use margrete_model::{Chart, Direction, FIELD_LANES, LongAttr, Note, NoteKind, Tick};

use crate::selection::NotePath;

/// AIR height every created note starts with (`FUN_1400c5250`).
pub const DEFAULT_HEIGHT: i32 = 80;

/// What [`insert`] creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewNote {
    /// Note kind.
    pub kind: NoteKind,
    /// Role inside a long note; an end cannot be created on its own.
    pub long_attr: LongAttr,
    /// Direction attribute.
    pub direction: Direction,
    /// Leftmost lane; moved into the field if the note would stick out.
    pub x: i32,
    /// Width in lanes; kept within 1 to 16.
    pub width: i32,
    /// Position on the timeline.
    pub tick: Tick,
    /// Scroll-speed timeline the note belongs to.
    pub timeline: i32,
    /// Ticks from the begin of a long note to the end created with it.
    pub length: i32,
    /// AIR-CRUSH judgement interval in ticks.
    pub crush_interval: i32,
    /// AIR height; [`DEFAULT_HEIGHT`] unless the note continues a long note.
    pub height: i32,
}

/// Adds a note to `chart` and returns where it is (`FUN_1400c5250`).
///
/// An AIR, an AIR-HOLD or AIR-SLIDE note and every later point of a SLIDE or AIR-CRUSH is
/// attached to the note at `parent`; everything else becomes a top-level note. The begin of a
/// long note gets an end `length` ticks later, and the returned path names that end, the note
/// a drag after the click moves.
///
/// An attached note takes over what its parent dictates: an AIR and the begin of an AIR-HOLD
/// or AIR-SLIDE sit exactly on their parent, a later AIR-HOLD point keeps the parent's lanes
/// and height.
///
/// Returns `None` and leaves `chart` alone when the note cannot exist there:
///
/// - `new` is an end, or the note needs a parent and `parent` names none;
/// - an AIR on a note that has one already, or that is not a TAP, ExTAP, FLICK, DAMAGE or the
///   end of a HOLD or SLIDE;
/// - an AIR-HOLD or AIR-SLIDE on a note that already begins one;
/// - a later point whose parent is not the begin of the same kind of long note, or whose tick
///   is not strictly inside that long note, or is taken by another point.
///
/// # Examples
///
/// ```
/// use margrete_edit::insert::{self, NewNote};
/// use margrete_edit::NotePath;
/// use margrete_model::{Chart, Direction, LongAttr, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// let hold = NewNote {
///     kind: NoteKind::Hold,
///     long_attr: LongAttr::Begin,
///     direction: Direction::None,
///     x: 14,
///     width: 4,
///     tick: Tick(480),
///     timeline: 0,
///     length: 240,
///     crush_interval: 0,
///     height: insert::DEFAULT_HEIGHT,
/// };
/// let end = insert::insert(&mut chart, &hold, None);
/// assert_eq!(end, Some(NotePath::root(0).child(0)));
/// // The note was moved left to fit the 16 lanes.
/// assert_eq!(chart.notes[0].x, 12);
/// assert_eq!(chart.notes[0].children[0].tick, Tick(720));
/// ```
pub fn insert(chart: &mut Chart, new: &NewNote, parent: Option<&NotePath>) -> Option<NotePath> {
    if matches!(new.long_attr, LongAttr::End | LongAttr::EndNoAction) {
        return None;
    }
    let (min, max) = if chart.meta.extended_field { (-FIELD_LANES, 2 * FIELD_LANES) } else { (0, FIELD_LANES) };
    let width = new.width.clamp(1, FIELD_LANES);
    let mut note = Note::new(new.kind, new.long_attr, new.tick, new.x.max(min).min(max - width), width);
    note.direction = new.direction;
    note.height = new.height;
    note.timeline = new.timeline;
    note.crush_interval = new.crush_interval;

    let begin = new.long_attr == LongAttr::Begin;
    let attached = match new.kind {
        NoteKind::Air | NoteKind::AirHold | NoteKind::AirSlide => true,
        NoteKind::Slide | NoteKind::AirCrush => !begin,
        _ => false,
    };
    let owner = if attached {
        let path = parent?;
        adopt(&mut note, path.get(&chart.notes)?)?;
        Some(path)
    } else {
        None
    };

    let with_end = begin && is_long(new.kind);
    if with_end {
        let mut end = note.clone();
        end.renew_ids();
        end.long_attr = LongAttr::End;
        end.tick.0 += new.length;
        end.timeline = new.timeline;
        note.children.push(end);
    }
    let tick = note.tick;
    let path = match owner {
        None => {
            chart.notes.push(note);
            NotePath::root(chart.notes.len() - 1)
        }
        Some(path) => {
            let siblings = &mut path.get_mut(&mut chart.notes)?.children;
            siblings.push(note);
            // The sort is stable, so the new note is the last one on its tick.
            siblings.sort_by_key(|child| child.tick);
            path.child(siblings.iter().rposition(|child| child.tick == tick)?)
        }
    };
    Some(if with_end { path.child(0) } else { path })
}

/// Whether notes of `kind` come as a begin with an end (`0x1760` in `FUN_1400c5250`).
fn is_long(kind: NoteKind) -> bool {
    matches!(
        kind,
        NoteKind::Hold | NoteKind::Slide | NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush | NoteKind::Reserved12
    )
}

/// Checks that `note` may be attached to `owner` and fits it to `owner`.
fn adopt(note: &mut Note, owner: &Note) -> Option<()> {
    let begin = note.long_attr == LongAttr::Begin;
    match note.kind {
        NoteKind::Air => {
            let ground = matches!(owner.kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage)
                || (matches!(owner.kind, NoteKind::Hold | NoteKind::Slide)
                    && matches!(owner.long_attr, LongAttr::End | LongAttr::EndNoAction));
            if !ground || owner.children.iter().any(|child| child.kind == NoteKind::Air) {
                return None;
            }
        }
        NoteKind::AirHold | NoteKind::AirSlide => {
            let begins_long =
                |child: &Note| matches!(child.kind, NoteKind::AirHold | NoteKind::AirSlide) && child.long_attr == LongAttr::Begin;
            if owner.children.iter().any(begins_long) {
                return None;
            }
        }
        _ => {}
    }
    if is_long(note.kind) && !begin {
        let last = owner.children.last()?.tick;
        let inside = owner.kind == note.kind && owner.tick < note.tick && note.tick < last;
        if !inside || owner.children.iter().any(|child| child.tick == note.tick) {
            return None;
        }
    }
    if matches!(note.kind, NoteKind::Air | NoteKind::AirHold) || (note.kind == NoteKind::AirSlide && begin) {
        note.x = owner.x;
        note.width = owner.width;
    }
    if note.kind == NoteKind::Air || begin {
        note.tick = owner.tick;
        note.timeline = owner.timeline;
    }
    if note.kind == NoteKind::AirHold && !begin {
        note.height = owner.height;
    }
    Some(())
}

/// One point of a SLIDE built by [`insert_slide_points`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlidePoint {
    /// Leftmost lane.
    pub x: i32,
    /// Width in lanes.
    pub width: i32,
    /// Ticks after the insertion tick.
    pub offset: i32,
}

/// Adds a SLIDE through `points` and returns the path of its begin (`FUN_1400c5a30`).
///
/// This is how a script SLIDE is inserted: the first point becomes the begin at
/// `tick + offset`, the points in between become controls and the last one the end, all on
/// `timeline` with [`DEFAULT_HEIGHT`]. The points are taken as given, so they should already be
/// clamped to the field with strictly increasing offsets, as the script runner returns them.
///
/// Returns `None` and leaves `chart` alone when there are fewer than two points. (The original
/// returns a null note there and then dereferences it.)
pub fn insert_slide_points(chart: &mut Chart, points: &[SlidePoint], tick: Tick, timeline: i32) -> Option<NotePath> {
    let [first, rest @ .., last] = points else { return None };
    let note = |point: &SlidePoint, long_attr| {
        let mut note = Note::new(NoteKind::Slide, long_attr, Tick(tick.0 + point.offset), point.x, point.width);
        note.height = DEFAULT_HEIGHT;
        note.timeline = timeline;
        note
    };
    let mut begin = note(first, LongAttr::Begin);
    begin.children.extend(rest.iter().map(|point| note(point, LongAttr::Control)));
    begin.children.push(note(last, LongAttr::End));
    chart.notes.push(begin);
    Some(NotePath::root(chart.notes.len() - 1))
}
