//! Edit > SLIDE and AIR-CRUSH: merge, split and convert long notes.
//!
//! The merge and Slide-to-AIR-SLIDE commands act on the selected root notes. The split commands
//! and AIR-SLIDE-to-SLIDE act on the whole chart at the cursor tick; Margrete runs them only when
//! nothing is selected (`FUN_1400e0ac0`). See `docs/editing.md`.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Chart, Direction, ExAttribute, LongAttribute, Note, NoteKind, Tick};

use crate::selection::Selection;

/// How Merge SLIDE marks the point where two slides join.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Joint {
    /// A judged step (Merge SLIDE (Step), command `0x804d`).
    Step,
    /// An unjudged control point (Merge SLIDE (Control), command `0x804e`).
    Control,
}

impl Joint {
    fn long_attribute(self) -> LongAttribute {
        match self {
            Self::Step => LongAttribute::Step,
            Self::Control => LongAttribute::Control,
        }
    }
}

fn is_head(note: &Note, kind: NoteKind) -> bool {
    note.kind == kind && note.long_attribute == LongAttribute::Begin && !note.children.is_empty()
}

/// Indices of the selected root notes that pass `keep`, in selection order.
fn selected_roots(chart: &Chart, selection: &Selection, keep: impl Fn(&Note) -> bool) -> Vec<usize> {
    selection.roots().map(|p| p.0[0]).filter(|&i| chart.notes.get(i).is_some_and(&keep)).collect()
}

/// Removes root `index` and renumbers the remaining candidate indices.
fn take_root(chart: &mut Chart, candidates: &mut Vec<usize>, index: usize) -> Note {
    candidates.retain(|&i| i != index);
    for i in candidates.iter_mut() {
        if *i > index {
            *i -= 1;
        }
    }
    chart.notes.remove(index)
}

/// Whether `b` starts where `end` is: same tick, position, width and timeline.
fn meets(end: &Note, b: &Note) -> bool {
    (end.tick, end.x, end.width, end.timeline) == (b.tick, b.x, b.width, b.timeline)
}

/// Joins chains of selected long notes whose ends meet the next one's start.
///
/// Repeats until nothing joins. `accepts` says whether the end of a candidate may take a
/// follower, and `matches` whether a follower fits it.
fn merge(
    chart: &mut Chart,
    mut candidates: Vec<usize>,
    joint: LongAttribute,
    accepts: impl Fn(&Note) -> bool,
    matches: impl Fn(&Note, &Note) -> bool,
    sort: bool,
) {
    'again: loop {
        for (n, &a) in candidates.iter().enumerate() {
            let Some(end) = chart.notes[a].children.last().filter(|e| accepts(e)) else { continue };
            let Some(&b) = candidates.iter().enumerate().find(|&(m, &b)| m != n && matches(end, &chart.notes[b])).map(|(_, b)| b)
            else {
                continue;
            };
            let follower = take_root(chart, &mut candidates, b);
            let a = if b < a { a - 1 } else { a };
            let head = &mut chart.notes[a];
            if let Some(end) = head.children.last_mut() {
                end.long_attribute = joint;
            }
            head.children.extend(follower.children);
            if sort {
                head.children.sort_by_key(|c| c.tick);
            }
            continue 'again;
        }
        return;
    }
}

/// Edit > SLIDE > Merge SLIDE: joins selected slides where one ends exactly where another starts.
///
/// The second slide's start is dropped and the first slide's end becomes a `joint`.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, long::{self, Joint}};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let slide = |from: i32, to: i32| {
///     let mut n = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(from), 0, 4);
///     n.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(to), 0, 4));
///     n
/// };
/// let mut chart = Chart::new_default();
/// chart.notes.extend([slide(0, 480), slide(480, 960)]);
/// let selection: Selection = (0..2).map(|i| Object::Note(NotePath::root(i))).collect();
/// long::merge_slides(&mut chart, &selection, Joint::Step);
/// assert_eq!(chart.notes.len(), 1);
/// assert_eq!(chart.notes[0].children[0].long_attribute, LongAttribute::Step);
/// ```
pub fn merge_slides(chart: &mut Chart, selection: &Selection, joint: Joint) {
    let candidates = selected_roots(chart, selection, |n| is_head(n, NoteKind::Slide));
    merge(chart, candidates, joint.long_attribute(), |end| end.children.is_empty(), meets, false);
}

/// Edit > AIR-CRUSH > Merge AIR-CRUSH: joins selected AIR-CRUSH notes end to start.
///
/// Like [`merge_slides`], but the height must match too, the joint is always a control point,
/// and the first note keeps its interval and colour.
pub fn merge_air_crushes(chart: &mut Chart, selection: &Selection) {
    let candidates = selected_roots(chart, selection, |n| is_head(n, NoteKind::AirCrush));
    let matches = |end: &Note, b: &Note| meets(end, b) && end.height == b.height;
    merge(chart, candidates, LongAttribute::Control, |_| true, matches, true);
}

/// Splits every `kind` long note at its first point on `cursor` that is not its end.
///
/// The point becomes the end and a new note of `kind` starts there with the remaining points.
fn split(chart: &mut Chart, kind: NoteKind, cursor: Tick) {
    for index in 0..chart.notes.len() {
        let head = &mut chart.notes[index];
        if !is_head(head, kind) {
            continue;
        }
        let last = head.children.len() - 1;
        let Some(at) = head.children[..last].iter().position(|c| c.tick == cursor) else { continue };
        let point = &mut head.children[at];
        point.long_attribute = LongAttribute::End;
        let mut start = Note::new(kind, LongAttribute::Begin, point.tick, point.x, point.width);
        start.height = point.height;
        start.timeline = point.timeline;
        if kind == NoteKind::AirCrush {
            start.crush_interval = head.crush_interval;
            start.variation = head.variation;
        }
        start.children = head.children.split_off(at + 1);
        chart.notes.push(start);
    }
}

/// Edit > SLIDE > Split SLIDE at the cursor.
///
/// # Examples
///
/// ```
/// use lumina_editing::long;
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 0, 4);
/// slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(480), 2, 4));
/// slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(960), 4, 4));
/// let mut chart = Chart::new_default();
/// chart.notes.push(slide);
/// long::split_slides(&mut chart, Tick(480));
/// assert_eq!(chart.notes.len(), 2);
/// assert_eq!(chart.notes[1].x, 2);
/// ```
pub fn split_slides(chart: &mut Chart, cursor: Tick) {
    split(chart, NoteKind::Slide, cursor);
}

/// Edit > AIR-CRUSH > Split AIR-CRUSH at the cursor; the new note keeps the interval and colour.
pub fn split_air_crushes(chart: &mut Chart, cursor: Tick) {
    split(chart, NoteKind::AirCrush, cursor);
}

/// Path from a root note to the AIR that can head its AIR-SLIDE (`FUN_1400cc4f0`).
///
/// A HOLD or SLIDE carries it on its end; a TAP, ExTAP, FLICK, DAMAGE or AIR on itself.
fn air_of(root: &Note) -> Option<(Option<usize>, usize)> {
    let first_air = |n: &Note| n.children.iter().position(|c| c.kind == NoteKind::Air);
    match root.kind {
        NoteKind::Hold | NoteKind::Slide => {
            let end = root.children.len().checked_sub(1)?;
            Some((Some(end), first_air(&root.children[end])?))
        }
        NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage | NoteKind::Air => Some((None, first_air(root)?)),
        _ => None,
    }
}

fn air_reference(root: &Note, (end, air): (Option<usize>, usize)) -> &Note {
    let owner = end.map_or(root, |end| &root.children[end]);
    &owner.children[air]
}

fn air_mut(root: &mut Note, (end, air): (Option<usize>, usize)) -> &mut Note {
    let owner = match end {
        Some(end) => &mut root.children[end],
        None => root,
    };
    &mut owner.children[air]
}

/// Edit > SLIDE > Convert SLIDE to AIR-SLIDE.
///
/// For each selected note with an AIR that does not yet head an AIR-HOLD or AIR-SLIDE, a
/// selected slide starting exactly at that AIR is moved onto it and becomes an AIR-SLIDE. The
/// AIR turns to point up.
pub fn slides_to_air_slides(chart: &mut Chart, selection: &Selection) {
    let mut slides = selected_roots(chart, selection, |n| is_head(n, NoteKind::Slide));
    let mut hosts = selected_roots(chart, selection, |n| air_of(n).is_some());
    while let Some(host) = (!hosts.is_empty()).then(|| hosts.remove(0)) {
        let Some(at) = air_of(&chart.notes[host]) else { continue };
        let air = air_reference(&chart.notes[host], at);
        if air.children.iter().any(|c| matches!(c.kind, NoteKind::AirHold | NoteKind::AirSlide)) {
            continue;
        }
        let fits = |s: &Note| {
            meets(air, s) && s.children.last().is_some_and(|end| !end.children.iter().any(|c| c.kind == NoteKind::Air))
        };
        let Some(&s) = slides.iter().find(|&&s| s != host && fits(&chart.notes[s])) else { continue };
        hosts.retain(|&h| h != s);
        for h in &mut hosts {
            if *h > s {
                *h -= 1;
            }
        }
        let mut slide = take_root(chart, &mut slides, s);
        to_kind(&mut slide, NoteKind::AirSlide);
        let host = if s < host { host - 1 } else { host };
        let air = air_mut(&mut chart.notes[host], at);
        air.direction = Direction::Up;
        air.children.push(slide);
    }
}

fn to_kind(note: &mut Note, kind: NoteKind) {
    note.kind = kind;
    if note.long_attribute == LongAttribute::CurveControl {
        note.long_attribute = LongAttribute::Control;
    }
    for child in &mut note.children {
        to_kind(child, kind);
    }
}

/// Edit > SLIDE > Convert AIR-SLIDE to SLIDE at the cursor.
///
/// Every AIR-SLIDE starting on `cursor` leaves its AIR, which stays, and becomes a ground slide.
pub fn air_slides_to_slides(chart: &mut Chart, cursor: Tick) {
    for index in 0..chart.notes.len() {
        let root = &mut chart.notes[index];
        let at = match root.kind {
            NoteKind::Air => None,
            _ => air_of(root),
        };
        let Some(at) = at else { continue };
        let air = air_mut(root, at);
        let Some(head) = air.children.iter().position(|c| c.kind == NoteKind::AirSlide && c.tick == cursor) else {
            continue;
        };
        let mut slide = air.children.remove(head);
        slide.kind = NoteKind::Slide;
        for child in &mut slide.children {
            child.kind = NoteKind::Slide;
            child.ex_attribute = ExAttribute::None;
        }
        chart.notes.push(slide);
    }
}
