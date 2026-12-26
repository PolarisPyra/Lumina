//! Creating notes, as the Pen tool does.
//!
//! See `docs/editing.md` for the behavior this reproduces.

// Rust guideline compliant 2026-10-09

use chunithm_fumen::model::{Chart, Direction, FIELD_LANES, LongAttribute, Note, NoteKind, Tick};

use crate::selection::NotePath;

/// AIR height every created note starts with (`FUN_1400c5250`).
pub const DEFAULT_HEIGHT: i32 = 80;

/// What [`insert`] creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewNote {
    /// Note kind.
    pub kind: NoteKind,
    /// Role inside a long note; an end cannot be created on its own.
    pub long_attribute: LongAttribute,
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
/// use lumina_editing::insert::{self, NewNote};
/// use lumina_editing::NotePath;
/// use chunithm_fumen::model::{Chart, Direction, LongAttribute, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// let hold = NewNote {
///     kind: NoteKind::Hold,
///     long_attribute: LongAttribute::Begin,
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
    if matches!(new.long_attribute, LongAttribute::End | LongAttribute::EndNoAction) {
        return None;
    }
    let fit = footprint(chart, new, parent)?;
    let mut note = Note::new(new.kind, new.long_attribute, fit.tick, fit.x, fit.width);
    note.direction = new.direction;
    note.height = new.height;
    note.timeline = new.timeline;
    note.crush_interval = new.crush_interval;
    let begin = new.long_attribute == LongAttribute::Begin;
    let owner = if is_attached(new, parent) {
        let path = parent?;
        let owner = path.get(&chart.notes)?;
        if note.kind == NoteKind::Air || begin {
            note.timeline = owner.timeline;
        }
        if note.kind == NoteKind::AirHold && !begin {
            note.height = owner.height;
        }
        Some(path)
    } else {
        None
    };

    let with_end = begin && is_long(new.kind);
    if with_end {
        let mut end = note.clone();
        end.renew_ids();
        end.long_attribute = LongAttribute::End;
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

/// Where [`insert`] would put `new`: its leftmost lane, width and tick.
///
/// The footprint is the note after it is moved into the field and fitted to its owner, so a
/// preview drawn from it lands exactly where the note goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Footprint {
    /// Leftmost lane.
    pub x: i32,
    /// Width in lanes.
    pub width: i32,
    /// Position on the timeline.
    pub tick: Tick,
}

/// Returns where [`insert`] would put `new` under `parent`, without changing `chart`.
///
/// Returns `None` exactly when [`insert`] would, for the reasons listed there.
///
/// # Examples
///
/// ```
/// use lumina_editing::insert::{self, Footprint, NewNote};
/// use chunithm_fumen::model::{Chart, Direction, LongAttribute, NoteKind, Tick};
///
/// let chart = Chart::new_default();
/// let tap = NewNote {
///     kind: NoteKind::Tap,
///     long_attribute: LongAttribute::None,
///     direction: Direction::None,
///     x: 15,
///     width: 4,
///     tick: Tick(480),
///     timeline: 0,
///     length: 0,
///     crush_interval: 0,
///     height: insert::DEFAULT_HEIGHT,
/// };
/// assert_eq!(insert::footprint(&chart, &tap, None), Some(Footprint { x: 12, width: 4, tick: Tick(480) }));
/// ```
#[must_use]
pub fn footprint(chart: &Chart, new: &NewNote, parent: Option<&NotePath>) -> Option<Footprint> {
    if matches!(new.long_attribute, LongAttribute::End | LongAttribute::EndNoAction) {
        return None;
    }
    let (min, max) = if chart.metadata.extended_field { (-FIELD_LANES, 2 * FIELD_LANES) } else { (0, FIELD_LANES) };
    let width = new.width.clamp(1, FIELD_LANES);
    let fit = Footprint { x: new.x.max(min).min(max - width), width, tick: new.tick };
    if !is_attached(new, parent) {
        return Some(fit);
    }
    let owner = parent?.get(&chart.notes)?;
    adopt(new.kind, new.long_attribute, fit, owner)
}

/// Whether `new` hangs under an owner note rather than standing at the top level.
///
/// Standalone `AIR`, `AIR-HOLD` begin, and `AIR-SLIDE` begin notes (`parent == None`) are
/// permitted at the top level so CHUNITHM `.c2s` `NONE`-parent floating air gimmicks can be
/// authored directly.
fn is_attached(new: &NewNote, parent: Option<&NotePath>) -> bool {
    match new.kind {
        NoteKind::Air => parent.is_some(),
        NoteKind::AirHold | NoteKind::AirSlide => new.long_attribute != LongAttribute::Begin || parent.is_some(),
        NoteKind::Slide | NoteKind::AirCrush | NoteKind::AirString => new.long_attribute != LongAttribute::Begin,
        _ => false,
    }
}

/// Whether notes of `kind` come as a begin with an end (`0x1760` in `FUN_1400c5250`).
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

/// Checks that a note of `kind` and `long_attribute` may be attached to `owner` and returns `fit`
/// fitted to `owner`.
fn adopt(kind: NoteKind, long_attribute: LongAttribute, mut fit: Footprint, owner: &Note) -> Option<Footprint> {
    let begin = long_attribute == LongAttribute::Begin;
    match kind {
        NoteKind::Air => {
            let ground = matches!(owner.kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage)
                || (matches!(owner.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide)
                    && matches!(owner.long_attribute, LongAttribute::End | LongAttribute::EndNoAction));
            if !ground || owner.children.iter().any(|child| child.kind == NoteKind::Air) {
                return None;
            }
        }
        NoteKind::AirHold | NoteKind::AirSlide => {
            let begins_long =
                |child: &Note| matches!(child.kind, NoteKind::AirHold | NoteKind::AirSlide) && child.long_attribute == LongAttribute::Begin;
            if owner.children.iter().any(begins_long) {
                return None;
            }
        }
        _ => {}
    }
    if is_long(kind) && !begin {
        let last = owner.children.last()?.tick;
        let inside = owner.kind == kind && owner.tick < fit.tick && fit.tick < last;
        if !inside || owner.children.iter().any(|child| child.tick == fit.tick) {
            return None;
        }
    }
    if matches!(kind, NoteKind::Air | NoteKind::AirHold) || (kind == NoteKind::AirSlide && begin) {
        fit.x = owner.x;
        fit.width = owner.width;
    }
    if kind == NoteKind::Air || begin {
        fit.tick = owner.tick;
    }
    Some(fit)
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
    let note = |point: &SlidePoint, long_attribute| {
        let mut note = Note::new(NoteKind::Slide, long_attribute, Tick(tick.0 + point.offset), point.x, point.width);
        note.height = DEFAULT_HEIGHT;
        note.timeline = timeline;
        note
    };
    let mut begin = note(first, LongAttribute::Begin);
    begin.children.extend(rest.iter().map(|point| note(point, LongAttribute::Control)));
    begin.children.push(note(last, LongAttribute::End));
    chart.notes.push(begin);
    Some(NotePath::root(chart.notes.len() - 1))
}
