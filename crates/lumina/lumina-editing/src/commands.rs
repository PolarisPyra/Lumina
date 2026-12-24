//! Edit menu commands that add, remove and select objects.
//!
//! See `docs/editing.md` for the behavior each one reproduces.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeMap;

use chunithm_charting::model::{CRUSH_HEAD_ONLY, Chart, LongAttribute, Note, NoteKind, Tick};

use crate::clipboard;
use crate::events;
use crate::selection::{NotePath, Object, Selection};
use crate::transform::mirror;

/// Scale factors closer to 1 than this leave the objects as they are.
const SCALE_TOLERANCE_X: f64 = 1e-6;
const SCALE_TOLERANCE_Y: f32 = 1e-6;
/// The last lane of the 16-lane field; a CLICK note is inside lanes that hold the whole field.
const LAST_LANE: i32 = 15;

/// Edit > Delete: removes the selected objects.
///
/// A note goes with everything attached to it. Deleting the end of a long note that has
/// another point makes the point before it the new end. Clear the selection afterwards.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, commands};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(0), 0, 4);
/// hold.children.push(Note::new(NoteKind::Hold, LongAttribute::Step, Tick(480), 0, 4));
/// hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(960), 0, 4));
/// let mut chart = Chart::new_default();
/// chart.notes.push(hold);
/// commands::delete(&mut chart, &[Object::Note(NotePath::root(0).child(1))].into_iter().collect());
/// assert_eq!(chart.notes[0].children.len(), 1);
/// assert_eq!(chart.notes[0].children[0].long_attribute, LongAttribute::End);
/// ```
pub fn delete(chart: &mut Chart, selection: &Selection) {
    let mut root_remove: Vec<bool> = Vec::new();
    let mut child_notes: Vec<&NotePath> = Vec::new();
    for path in selection.notes() {
        if path.is_root() {
            let index = path.0[0];
            if index < chart.notes.len() {
                if root_remove.is_empty() {
                    root_remove.resize(chart.notes.len(), false);
                }
                root_remove[index] = true;
            }
        } else {
            child_notes.push(path);
        }
    }
    // Later paths first, so removing one never shifts another that is still to come.
    child_notes.sort_unstable_by(|a, b| b.cmp(a));
    for path in child_notes {
        if !root_remove.get(path.0[0]).copied().unwrap_or(false) {
            delete_note(&mut chart.notes, path);
        }
    }
    if !root_remove.is_empty() {
        let mut index = 0usize;
        chart.notes.retain(|_| {
            let keep = !root_remove[index];
            index += 1;
            keep
        });
    }
    let mut events: Vec<&Object> = selection.iter().filter(|o| !matches!(o, Object::Note(_))).collect();
    events.sort_unstable_by(|a, b| b.cmp(a));
    let chart_events = &mut chart.events;
    for object in events {
        match *object {
            Object::Bpm(i) if i < chart_events.bpm_changes.len() => drop(chart_events.bpm_changes.remove(i)),
            Object::ScrollSpeed(i) if i < chart_events.scroll_speeds.len() => drop(chart_events.scroll_speeds.remove(i)),
            Object::NoteSpeed(i) if i < chart_events.note_speeds.len() => drop(chart_events.note_speeds.remove(i)),
            Object::TimeSignature(i) if i < chart_events.time_signatures.len() => drop(chart_events.time_signatures.remove(i)),
            _ => {}
        }
    }
}

/// Removes the note at `path` the way a click of the Eraser does (`FUN_1400aaa00`).
///
/// The end of an AIR-HOLD or AIR-SLIDE that has no other point takes the whole long note with
/// it; an end cannot go on its own. Every other note is removed as [`delete`] removes it.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, commands};
/// use chunithm_charting::model::{Chart, Direction, LongAttribute, Note, NoteKind, Tick};
///
/// let mut tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4);
/// let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(0), 0, 4);
/// air.direction = Direction::Up;
/// let mut hold = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(0), 0, 4);
/// hold.children.push(Note::new(NoteKind::AirHold, LongAttribute::End, Tick(480), 0, 4));
/// air.children.push(hold);
/// tap.children.push(air);
/// let mut chart = Chart::new_default();
/// chart.notes.push(tap);
///
/// let end = NotePath::root(0).child(0).child(0).child(0);
/// commands::erase(&mut chart, &end);
/// assert!(chart.notes[0].children[0].children.is_empty());
/// ```
pub fn erase(chart: &mut Chart, path: &NotePath) {
    let Some(note) = path.get(&chart.notes) else { return };
    let air_end = matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide)
        && matches!(note.long_attribute, LongAttribute::End | LongAttribute::EndNoAction);
    let begin = path.0.split_last().map(|(_, parent)| NotePath(parent.to_vec())).filter(|parent| !parent.0.is_empty());
    match begin {
        Some(begin) if air_end && begin.get(&chart.notes).is_some_and(|begin| begin.children.len() == 1) => {
            delete_note(&mut chart.notes, &begin);
        }
        _ => delete_note(&mut chart.notes, path),
    }
}

/// Switches the note at `path` to its other form (`FUN_1400ac1f0`); `false` if it has none.
///
/// This is the double click of the Pen tool on a note:
///
/// - the begin of an AIR-CRUSH is judged every `snap` ticks, or not at all if it was judged;
/// - the end of an AIR-CRUSH makes only the head judged, or the AIR-CRUSH judged every `snap`
///   ticks if only the head was;
/// - the end of an AIR-HOLD or AIR-SLIDE gains or loses its action;
/// - a step of a SLIDE or AIR-SLIDE becomes a control point, and a control point a step.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, commands};
/// use chunithm_charting::model::{CRUSH_HEAD_ONLY, Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(0), 0, 4);
/// crush.children.push(Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(480), 0, 4));
/// let mut chart = Chart::new_default();
/// chart.notes.push(crush);
///
/// let begin = NotePath::root(0);
/// assert!(commands::switch(&mut chart, &begin, 240));
/// assert_eq!(chart.notes[0].crush_interval, 240);
/// assert!(commands::switch(&mut chart, &begin.child(0), 240));
/// assert_eq!(chart.notes[0].crush_interval, CRUSH_HEAD_ONLY);
/// ```
pub fn switch(chart: &mut Chart, path: &NotePath, snap: i32) -> bool {
    let Some(note) = path.get_mut(&mut chart.notes) else { return false };
    match (note.kind, note.long_attribute) {
        (NoteKind::AirCrush, LongAttribute::Begin) => note.crush_interval = if note.crush_interval == 0 { snap } else { 0 },
        (NoteKind::AirCrush, LongAttribute::End) => {
            let begin = path.0.split_last().map(|(_, parent)| NotePath(parent.to_vec()));
            let Some(begin) = begin.and_then(|begin| begin.get_mut(&mut chart.notes)) else { return false };
            begin.crush_interval = if begin.crush_interval == CRUSH_HEAD_ONLY { snap } else { CRUSH_HEAD_ONLY };
        }
        (NoteKind::AirHold | NoteKind::AirSlide, LongAttribute::End) => note.long_attribute = LongAttribute::EndNoAction,
        (NoteKind::AirHold | NoteKind::AirSlide, LongAttribute::EndNoAction) => note.long_attribute = LongAttribute::End,
        (NoteKind::Slide | NoteKind::AirSlide, LongAttribute::Step) => note.long_attribute = LongAttribute::Control,
        (NoteKind::Slide | NoteKind::AirSlide, LongAttribute::Control) => note.long_attribute = LongAttribute::Step,
        _ => return false,
    }
    true
}

/// Removes one note (`FUN_1400c5f30`).
fn delete_note(roots: &mut Vec<Note>, path: &NotePath) {
    let Some((&last, parent)) = path.0.split_last() else { return };
    if parent.is_empty() {
        if last < roots.len() {
            roots.remove(last);
        }
        return;
    }
    let Some(parent) = NotePath(parent.to_vec()).get_mut(roots) else { return };
    let Some(note) = parent.children.get(last) else { return };
    if matches!(note.long_attribute, LongAttribute::End | LongAttribute::EndNoAction) {
        // An end needs a point before it to take over; Margrete keeps it otherwise.
        let count = parent.children.len();
        if count < 2 {
            return;
        }
        parent.children[count - 2].long_attribute = LongAttribute::End;
    }
    parent.children.remove(last);
}

/// Edit > Select All.
///
/// Selects every root note whose kind, and every attached note's kind, passes `shown` (the note
/// filter in the toolbar), together with its attached notes. With `events`, also selects every
/// BPM, TIL, SPDMOD and time signature.
///
/// # Examples
///
/// ```
/// use lumina_editing::commands;
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4));
/// let selection = commands::select_all(&chart, |_| true, false);
/// assert_eq!(selection.iter().count(), 1);
/// ```
#[must_use]
pub fn select_all(chart: &Chart, shown: impl Fn(NoteKind) -> bool, events: bool) -> Selection {
    fn add(note: &Note, path: NotePath, selection: &mut Selection) {
        for (i, child) in note.children.iter().enumerate() {
            add(child, path.child(i), selection);
        }
        selection.insert(Object::Note(path));
    }
    let mut selection = Selection::default();
    for (i, note) in chart.notes.iter().enumerate() {
        if all_shown(note, &shown) {
            add(note, NotePath::root(i), &mut selection);
        }
    }
    if events {
        let chart_events = &chart.events;
        selection.extend((0..chart_events.bpm_changes.len()).map(Object::Bpm));
        selection.extend((0..chart_events.scroll_speeds.len()).map(Object::ScrollSpeed));
        selection.extend((0..chart_events.note_speeds.len()).map(Object::NoteSpeed));
        selection.extend((0..chart_events.time_signatures.len()).map(Object::TimeSignature));
    }
    selection
}

/// Set on a note the move shifted.
const MOVED: u8 = 1;
/// Set on a note that takes the lane of the note it is attached to.
const FOLLOW: u8 = 2;
/// Set on a note whose long note must be checked and put back in tick order.
const CHECK: u8 = 4;

/// A note during a move, with Margrete's edit flags and its place in the selection.
struct Node {
    note: Note,
    flags: u8,
    slot: Option<usize>,
    children: Vec<Self>,
}

impl Node {
    fn wrap(mut note: Note) -> Self {
        let children = std::mem::take(&mut note.children).into_iter().map(Self::wrap).collect();
        Self { note, flags: 0, slot: None, children }
    }

    /// Turns the node back into a note and records where the selected notes ended up.
    fn unwrap(self, path: &NotePath, moved: &mut [Option<Object>]) -> Note {
        if let Some(slot) = self.slot {
            moved[slot] = Some(Object::Note(path.clone()));
        }
        let mut note = self.note;
        note.children = self.children.into_iter().enumerate().map(|(i, child)| child.unwrap(&path.child(i), moved)).collect();
        note
    }

    fn get_descendant_mut<'a>(&'a mut self, rest: &[usize]) -> Option<&'a mut Self> {
        rest.iter().try_fold(self, |node, i| node.children.get_mut(*i))
    }

    /// Marks the notes that share the lane of a moved HOLD or AIR-HOLD (`FUN_1400a8e00`).
    fn mark_followers(&mut self) {
        let follows = matches!(self.note.kind, NoteKind::Hold | NoteKind::Air | NoteKind::AirHold)
            || (self.note.kind == NoteKind::AirSlide && self.note.long_attribute == LongAttribute::Begin);
        if follows {
            self.flags |= MOVED | FOLLOW;
        }
        for child in &mut self.children {
            child.mark_followers();
        }
    }

    /// Keeps HOLD and AIR-HOLD notes straight, parents before children (`FUN_1400a8b70`).
    fn settle(&mut self, parent_x: Option<i32>) {
        if self.flags & MOVED != 0 {
            if matches!(self.note.kind, NoteKind::Hold | NoteKind::AirHold) {
                if self.note.long_attribute == LongAttribute::Begin {
                    for child in &mut self.children {
                        child.mark_followers();
                    }
                } else {
                    self.flags |= FOLLOW;
                }
            }
            if let (true, Some(x)) = (self.flags & FOLLOW != 0, parent_x) {
                self.note.x = x;
            }
            self.flags &= !(MOVED | FOLLOW);
        }
        for child in &mut self.children {
            child.settle(Some(self.note.x));
        }
    }

    /// Visits the notes below `self` in Margrete's order (`FUN_14004af90`).
    ///
    /// A visit may reorder the list being walked; like the original, the walk then carries on
    /// with whichever note now sits at the visited position.
    fn check_children(&mut self, state: &mut Check) {
        for index in 0..self.children.len() {
            state.visit(self, Some(index));
            self.children[index].check_children(state);
        }
    }
}

/// Progress of the order check after a move (`FUN_1400a8e40`).
#[derive(Default)]
struct Check {
    failed: bool,
    /// Whether an earlier note of the same root asked for the check.
    spread: bool,
}

impl Check {
    /// Checks the list `owner.children[index]` is in, or the children of root `owner` itself.
    fn visit(&mut self, owner: &mut Node, index: Option<usize>) {
        let visited = match index {
            Some(index) => &mut owner.children[index],
            None => &mut *owner,
        };
        let (kind, flags) = (visited.note.kind, visited.flags);
        visited.flags &= !CHECK;
        if self.failed {
            return;
        }
        if index.is_none() {
            self.spread = false;
        }
        if !self.spread && flags & CHECK == 0 {
            visited.flags = flags;
            return;
        }
        self.spread = true;
        let Some((last, inner)) = owner.children.split_last() else { return };
        let (begin, end) = (owner.note.tick, last.note.tick);
        self.failed = end < begin
            || (owner.note.kind == last.note.kind && begin == end)
            || inner.iter().any(|child| child.note.tick <= begin || child.note.tick >= end);
        if self.failed {
            return;
        }
        if owner.note.kind != NoteKind::Air {
            owner.children.sort_by_key(|child| child.note.tick);
            if matches!(kind, NoteKind::Slide | NoteKind::AirHold | NoteKind::AirSlide) {
                let mut previous = begin;
                for child in &owner.children {
                    if child.note.tick == previous {
                        self.failed = true;
                        return;
                    }
                    previous = child.note.tick;
                }
            }
        }
        if let Some(last) = owner.children.last_mut() {
            last.flags |= CHECK;
        }
    }
}

/// Shifts the events at `picked` (selection slot, index) by `ticks` and restores tick order.
///
/// Returns the new index of each picked event next to its slot.
fn shift_events<T>(
    list: &mut Vec<T>,
    picked: &[(usize, usize)],
    ticks: i32,
    tick: impl Fn(&mut T) -> &mut Tick,
) -> Vec<(usize, usize)> {
    if picked.is_empty() {
        return Vec::new();
    }
    for &(_, index) in picked {
        if let Some(event) = list.get_mut(index) {
            tick(event).0 += ticks;
        }
    }
    let keys: Vec<Tick> = list.iter_mut().map(|event| *tick(event)).collect();
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by_key(|&index| keys[index]);
    let mut old: Vec<Option<T>> = list.drain(..).map(Some).collect();
    list.extend(order.iter().filter_map(|&index| old[index].take()));
    picked.iter().filter_map(|&(slot, index)| Some((slot, order.iter().position(|&from| from == index)?))).collect()
}

/// Moves the selected objects by `lanes` and `ticks` (dragging the selection, `FUN_1400a80b0`).
///
/// Notes move in both directions; BPM, scroll-speed and note-speed changes only in time; time
/// signatures stay. Each selected note moves on its own, so its long note is afterwards put
/// back in order: the notes of a HOLD or AIR-HOLD return to the lane of the note they are
/// attached to, and the notes of every touched long note are sorted by tick.
///
/// Returns the selection that names the same objects after the move. If the move would leave a
/// long note without length, push a note outside its long note, or put two notes of a SLIDE,
/// AIR-HOLD or AIR-SLIDE on one tick, `chart` is left as it was and `None` is returned;
/// Margrete then beeps.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, commands};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(0), 0, 4);
/// hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(480), 0, 4));
/// let mut chart = Chart { notes: vec![hold], ..Chart::default() };
/// let begin: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
///
/// // The end stays in time but follows the begin sideways.
/// let moved = commands::move_selection(&mut chart, &begin, 2, 240);
/// assert_eq!(moved, Some(begin.clone()));
/// assert_eq!((chart.notes[0].x, chart.notes[0].tick), (2, Tick(240)));
/// assert_eq!((chart.notes[0].children[0].x, chart.notes[0].children[0].tick), (2, Tick(480)));
///
/// // The begin cannot reach the end.
/// assert_eq!(commands::move_selection(&mut chart, &begin, 0, 240), None);
/// assert_eq!(chart.notes[0].tick, Tick(240));
/// ```
pub fn move_selection(chart: &mut Chart, selection: &Selection, lanes: i32, ticks: i32) -> Option<Selection> {
    let mut moved: Vec<Option<Object>> = selection.iter().map(|_| None).collect();
    // Only wrap, settle, and validate root subtrees actually touched by `selection`. Untouched
    // roots have no MOVED/CHECK flags, so `settle` and `Check::visit` are no-ops on them.
    let mut touched: BTreeMap<usize, Node> = BTreeMap::new();
    let (mut bpm, mut scroll, mut speed) = (Vec::new(), Vec::new(), Vec::new());
    for (slot, object) in selection.iter().enumerate() {
        match object {
            Object::Note(path) => {
                let Some((&root_index, rest)) = path.0.split_first() else { continue };
                if root_index >= chart.notes.len() {
                    continue;
                }
                let root = touched.entry(root_index).or_insert_with(|| Node::wrap(chart.notes[root_index].clone()));
                if let Some(node) = root.get_descendant_mut(rest) {
                    node.note.x += lanes;
                    node.note.tick.0 += ticks;
                    node.flags |= MOVED | CHECK;
                    node.slot = Some(slot);
                }
            }
            Object::Bpm(index) => bpm.push((slot, *index)),
            Object::ScrollSpeed(index) => scroll.push((slot, *index)),
            Object::NoteSpeed(index) => speed.push((slot, *index)),
            Object::TimeSignature(_) => moved[slot] = Some(object.clone()),
        }
    }
    let mut state = Check::default();
    for node in touched.values_mut() {
        node.settle(None);
    }
    for node in touched.values_mut() {
        state.visit(node, None);
        node.check_children(&mut state);
    }
    if state.failed {
        return None;
    }
    for (root_index, node) in touched {
        chart.notes[root_index] = node.unwrap(&NotePath::root(root_index), &mut moved);
    }
    let events = &mut chart.events;
    for (slot, index) in shift_events(&mut events.bpm_changes, &bpm, ticks, |e| &mut e.tick) {
        moved[slot] = Some(Object::Bpm(index));
    }
    for (slot, index) in shift_events(&mut events.scroll_speeds, &scroll, ticks, |e| &mut e.tick) {
        moved[slot] = Some(Object::ScrollSpeed(index));
    }
    for (slot, index) in shift_events(&mut events.note_speeds, &speed, ticks, |e| &mut e.tick) {
        moved[slot] = Some(Object::NoteSpeed(index));
    }
    Some(moved.into_iter().flatten().collect())
}

/// Where scaling the selection by `scale` about tick `anchor` puts `tick` (`FUN_1400aa860`).
///
/// The distance from the anchor is scaled in single precision and truncated toward zero.
///
/// # Examples
///
/// ```
/// use lumina_editing::commands;
///
/// assert_eq!(commands::scale_tick(960, 480, 1.5), 1200);
/// assert_eq!(commands::scale_tick(0, 480, 0.3), 336);
/// ```
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "Margrete scales in single precision")]
pub fn scale_tick(tick: i32, anchor: i32, scale: f32) -> i32 {
    ((tick - anchor) as f32 * scale) as i32 + anchor
}

/// Scales the selected objects in time by `scale` about tick `anchor` (the selection frame's
/// handles, `FUN_1400a9470`).
///
/// Each selected note and BPM, scroll-speed and note-speed change moves to
/// [`scale_tick`]; time signatures stay. Taken in selection order, an event that lands on the
/// tick of another event of its list, and for scroll speeds of its timeline, deletes the first
/// such event. Afterwards no note of a touched long note stays at or before its root: an AIR,
/// or the begin of an AIR-HOLD or AIR-SLIDE, moves up to the root's tick, any other note to the
/// tick after it (`FUN_1400ad510`). Nothing else is put in order.
///
/// Returns the selection that names the same objects afterwards, without deleted events.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, commands};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(480), 0, 4);
/// hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(960), 0, 4));
/// let mut chart = Chart { notes: vec![hold], ..Chart::default() };
/// let end: Selection = [Object::Note(NotePath::root(0).child(0))].into_iter().collect();
/// commands::scale_selection(&mut chart, &end, 0, 0.25);
/// assert_eq!(chart.notes[0].children[0].tick, Tick(481));
/// ```
pub fn scale_selection(chart: &mut Chart, selection: &Selection, anchor: i32, scale: f32) -> Selection {
    let map = |tick: &mut Tick| tick.0 = scale_tick(tick.0, anchor, scale);
    let mut kept: Vec<Option<Object>> = selection.iter().map(|object| Some(object.clone())).collect();
    let (mut bpm, mut scroll, mut speed) = (Vec::new(), Vec::new(), Vec::new());
    let mut roots = Vec::new();
    for (slot, object) in selection.iter().enumerate() {
        match object {
            Object::Note(path) => {
                if let Some(note) = path.get_mut(&mut chart.notes) {
                    map(&mut note.tick);
                    roots.extend(path.0.first().copied());
                }
            }
            Object::Bpm(index) => bpm.push((slot, *index)),
            Object::ScrollSpeed(index) => scroll.push((slot, *index)),
            Object::NoteSpeed(index) => speed.push((slot, *index)),
            Object::TimeSignature(_) => {}
        }
    }
    roots.sort_unstable();
    roots.dedup();
    for index in roots {
        let Some(root) = chart.notes.get_mut(index) else { continue };
        let tick = root.tick;
        for child in &mut root.children {
            keep_after(child, tick);
        }
    }
    let events = &mut chart.events;
    let placed = [
        (scale_events(&mut events.bpm_changes, &bpm, map, |e| &mut e.tick, |_, _| true), Object::Bpm as fn(usize) -> Object),
        (
            scale_events(&mut events.scroll_speeds, &scroll, map, |e| &mut e.tick, |a, b| a.timeline == b.timeline),
            Object::ScrollSpeed,
        ),
        (scale_events(&mut events.note_speeds, &speed, map, |e| &mut e.tick, |_, _| true), Object::NoteSpeed),
    ];
    for (events, object) in placed {
        for (slot, index) in events {
            kept[slot] = index.map(object);
        }
    }
    kept.into_iter().flatten().collect()
}

/// Horizontal and vertical scaling parameters for [`scale_selection_2d`].
#[derive(Debug, Clone, Copy)]
pub struct Scale2D {
    /// Lane anchor held fixed during horizontal scaling.
    pub anchor_lane: f64,
    /// Horizontal scale factor (`1.0` leaves lanes unchanged).
    pub scale_x: f64,
    /// Tick anchor held fixed during vertical scaling.
    pub anchor_tick: i32,
    /// Vertical scale factor (`1.0` leaves ticks unchanged).
    pub scale_y: f32,
    /// Playfield lane bounds `(min_lane, max_lane)` (e.g. `(0, 16)` or `(-16, 32)`).
    pub field_lanes: (i32, i32),
}

/// Scales the selected objects in lanes (`scale_x` about `anchor_lane`) and/or time (`scale_y`
/// about `anchor_tick`).
///
/// Thin `AIR-CRUSH` traces (chains where every node has `width <= 2`, such as imported artwork
/// and drawn shapes) preserve their exact half-lane centerline precision (`width = 1` for
/// half-integer centers, `width = 2` for integer centers) when scaled horizontally instead of
/// bloating into wider bars. All other notes scale their `[x, x + width]` edges within
/// `field_lanes` (skipping full-field `CLICK` notes). Scaled ticks are clamped to `>= 0`.
pub fn scale_selection_2d(chart: &mut Chart, selection: &Selection, parameters: Scale2D) -> Selection {
    let do_x = (parameters.scale_x - 1.0).abs() > SCALE_TOLERANCE_X;
    let do_y = (parameters.scale_y - 1.0).abs() > SCALE_TOLERANCE_Y;
    if !do_x && !do_y {
        return selection.clone();
    }
    // Precompute which root AIR-CRUSH chains are thin centerline traces (`width <= 2` throughout).
    let mut thin_crush = vec![false; chart.notes.len()];
    if do_x {
        for (index, root) in chart.notes.iter().enumerate() {
            if root.kind == NoteKind::AirCrush && is_thin_crush(root) {
                thin_crush[index] = true;
            }
        }
    }
    let map_tick = |tick: &mut Tick| tick.0 = scale_tick(tick.0, parameters.anchor_tick, parameters.scale_y).max(0);
    let (min_lane, max_lane) = parameters.field_lanes;
    let mut kept: Vec<Option<Object>> = selection.iter().map(|object| Some(object.clone())).collect();
    let (mut bpm, mut scroll, mut speed) = (Vec::new(), Vec::new(), Vec::new());
    let mut roots = Vec::new();
    for (slot, object) in selection.iter().enumerate() {
        match object {
            Object::Note(path) => {
                let root_index = path.0.first().copied();
                let is_thin = root_index.is_some_and(|i| thin_crush.get(i).copied().unwrap_or(false));
                if let Some(note) = path.get_mut(&mut chart.notes) {
                    if do_y {
                        map_tick(&mut note.tick);
                        roots.extend(root_index);
                    }
                    if do_x && note.kind != NoteKind::Click {
                        if is_thin {
                            let center = f64::from(note.x) + f64::from(note.width) * 0.5;
                            let next = parameters.anchor_lane + (center - parameters.anchor_lane) * parameters.scale_x;
                            let twice = ((next * 2.0).round() as i32).clamp(2 * min_lane + 1, 2 * max_lane - 1);
                            if twice.rem_euclid(2) == 0 {
                                note.x = twice.div_euclid(2) - 1;
                                note.width = 2;
                            } else {
                                note.x = twice.div_euclid(2);
                                note.width = 1;
                            }
                        } else {
                            let l = (parameters.anchor_lane + (f64::from(note.x) - parameters.anchor_lane) * parameters.scale_x).round()
                                as i32;
                            let r = (parameters.anchor_lane
                                + (f64::from(note.x + note.width) - parameters.anchor_lane) * parameters.scale_x)
                                .round() as i32;
                            let left = l.clamp(min_lane, max_lane - 1);
                            let right = r.max(left + 1).min(max_lane);
                            note.x = left;
                            note.width = right - left;
                        }
                    }
                }
            }
            Object::Bpm(index) if do_y => bpm.push((slot, *index)),
            Object::ScrollSpeed(index) if do_y => scroll.push((slot, *index)),
            Object::NoteSpeed(index) if do_y => speed.push((slot, *index)),
            Object::Bpm(_) | Object::ScrollSpeed(_) | Object::NoteSpeed(_) | Object::TimeSignature(_) => {}
        }
    }
    if do_y {
        roots.sort_unstable();
        roots.dedup();
        for index in roots {
            let Some(root) = chart.notes.get_mut(index) else { continue };
            let tick = root.tick;
            for child in &mut root.children {
                keep_after(child, tick);
            }
        }
        let events = &mut chart.events;
        let placed = [
            (
                scale_events(&mut events.bpm_changes, &bpm, map_tick, |e| &mut e.tick, |_, _| true),
                Object::Bpm as fn(usize) -> Object,
            ),
            (
                scale_events(&mut events.scroll_speeds, &scroll, map_tick, |e| &mut e.tick, |a, b| a.timeline == b.timeline),
                Object::ScrollSpeed,
            ),
            (
                scale_events(&mut events.note_speeds, &speed, map_tick, |e| &mut e.tick, |_, _| true),
                Object::NoteSpeed,
            ),
        ];
        for (events, object) in placed {
            for (slot, index) in events {
                kept[slot] = index.map(object);
            }
        }
    }
    kept.into_iter().flatten().collect()
}

/// Whether `note` and all its descendants are thin centerline nodes (`width <= 2`).
fn is_thin_crush(note: &Note) -> bool {
    note.width <= 2 && note.children.iter().all(is_thin_crush)
}

/// Moves `note` and everything below it to no earlier than the root at `root` (`FUN_1400ad510`).
fn keep_after(note: &mut Note, root: Tick) {
    let air_head = note.kind == NoteKind::Air
        || (note.long_attribute == LongAttribute::Begin && matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide));
    note.tick.0 = if air_head { note.tick.0.max(root.0) } else { note.tick.0.max(root.0 + 1) };
    for child in &mut note.children {
        keep_after(child, root);
    }
}

/// Scales the events at `picked` (selection slot, index) with `map` and restores tick order.
///
/// An event that lands on another event `same_line` deletes the first such event. Returns the
/// new index of each picked event next to its slot, or `None` for one that was deleted.
fn scale_events<T>(
    list: &mut Vec<T>,
    picked: &[(usize, usize)],
    map: impl Fn(&mut Tick),
    tick: impl Fn(&mut T) -> &mut Tick,
    same_line: impl Fn(&T, &T) -> bool,
) -> Vec<(usize, Option<usize>)> {
    let mut alive = vec![true; list.len()];
    for &(_, index) in picked {
        let Some(mut target) = list.get_mut(index).map(|event| *tick(event)) else { continue };
        map(&mut target);
        let taken = (0..list.len())
            .find(|&other| alive[other] && *tick(&mut list[other]) == target && same_line(&list[other], &list[index]));
        if let Some(other) = taken.filter(|&other| other != index) {
            alive[other] = false;
        }
        *tick(&mut list[index]) = target;
    }
    let keys: Vec<Tick> = list.iter_mut().map(|event| *tick(event)).collect();
    let mut order: Vec<usize> = (0..keys.len()).filter(|&index| alive[index]).collect();
    order.sort_by_key(|&index| keys[index]);
    let mut old: Vec<Option<T>> = list.drain(..).map(Some).collect();
    list.extend(order.iter().filter_map(|&index| old[index].take()));
    picked.iter().map(|&(slot, index)| (slot, order.iter().position(|&from| from == index))).collect()
}

/// Whether the kind of `note` and of every note attached to it passes `shown` (`FUN_14000e560`).
/// Selects `object` if it is not selected and deselects it if it is (Ctrl+click, `FUN_1400dc970`).
///
/// A note takes along every note of its long note that sits at the same tick: the root and
/// all notes below it, such as the AIR on top of a TAP or the AIR-HOLD that starts there.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, commands};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4);
/// tap.children.push(Note::new(NoteKind::Air, LongAttribute::None, Tick(480), 0, 4));
/// let chart = Chart { notes: vec![tap], ..Chart::default() };
/// let mut selection = Selection::default();
/// let air = Object::Note(NotePath::root(0).child(0));
/// commands::toggle(&chart, &mut selection, &air);
/// assert!(selection.contains(&Object::Note(NotePath::root(0))));
/// commands::toggle(&chart, &mut selection, &air);
/// assert!(selection.is_empty());
/// ```
pub fn toggle(chart: &Chart, selection: &mut Selection, object: &Object) {
    fn set(selection: &mut Selection, object: Object, selected: bool) {
        if selected { selection.insert(object) } else { selection.remove(&object) }
    }
    fn follow(note: &Note, path: &NotePath, tick: Tick, selection: &mut Selection, selected: bool) {
        if note.tick == tick {
            set(selection, Object::Note(path.clone()), selected);
        }
        for (index, child) in note.children.iter().enumerate() {
            follow(child, &path.child(index), tick, selection, selected);
        }
    }
    let selected = !selection.contains(object);
    set(selection, object.clone(), selected);
    let Object::Note(path) = object else { return };
    let (Some(note), Some(&root)) = (path.get(&chart.notes), path.0.first()) else { return };
    if let Some(head) = chart.notes.get(root) {
        follow(head, &NotePath::root(root), note.tick, selection, selected);
    }
}

fn all_shown(note: &Note, shown: &impl Fn(NoteKind) -> bool) -> bool {
    shown(note.kind) && note.children.iter().all(|c| all_shown(c, shown))
}

/// Lanes and ticks dragged out with the Select tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    /// First lane inside the region and the first lane right of it.
    pub lanes: (i32, i32),
    /// First and last tick inside the region.
    pub ticks: (Tick, Tick),
}

/// The notes a drag of the Select tool over `region` selects (`FUN_14000e680`).
///
/// A note counts only if its kind, and every attached note's kind, passes `shown`. Without
/// `each`, a root note is selected together with its attached notes when all of them lie inside
/// the region. With `each` (Shift held), every note that lies inside the region is selected on
/// its own, whether its parent is or not. A CLICK spans all 16 lanes.
///
/// # Examples
///
/// ```
/// use lumina_editing::commands::{self, Region};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4));
/// let region = Region { lanes: (4, 8), ticks: (Tick(0), Tick(480)) };
/// assert_eq!(commands::select_region(&chart, |_| true, region, false).iter().count(), 1);
/// let narrow = Region { lanes: (4, 7), ..region };
/// assert!(commands::select_region(&chart, |_| true, narrow, false).is_empty());
/// ```
#[must_use]
pub fn select_region(chart: &Chart, shown: impl Fn(NoteKind) -> bool, region: Region, each: bool) -> Selection {
    fn add(note: &Note, path: &NotePath, selection: &mut Selection) {
        selection.insert(Object::Note(path.clone()));
        for (i, child) in note.children.iter().enumerate() {
            add(child, &path.child(i), selection);
        }
    }
    fn add_each(note: &Note, path: &NotePath, region: Region, shown: &impl Fn(NoteKind) -> bool, selection: &mut Selection) {
        if !all_shown(note, shown) {
            return;
        }
        let (lanes, ticks) = (region.lanes, region.ticks);
        let in_lanes = if note.kind == NoteKind::Click {
            lanes.0 < 1 && lanes.1 > LAST_LANE
        } else {
            lanes.0 <= note.x && note.x + note.width <= lanes.1
        };
        if ticks.0 <= note.tick && note.tick <= ticks.1 && in_lanes {
            selection.insert(Object::Note(path.clone()));
        }
        for (i, child) in note.children.iter().enumerate() {
            add_each(child, &path.child(i), region, shown, selection);
        }
    }
    let mut selection = Selection::default();
    for (i, note) in chart.notes.iter().enumerate() {
        if each {
            add_each(note, &NotePath::root(i), region, &shown, &mut selection);
        } else if all_shown(note, &shown) && Bounds::of(note, None).is_inside(region) {
            add(note, &NotePath::root(i), &mut selection);
        }
    }
    selection
}

/// Lanes and ticks a note and its attached notes cover (`FUN_1400108e0`).
#[derive(Debug, Clone, Copy)]
struct Bounds {
    left: i32,
    right: i32,
    first: Tick,
    last: Tick,
}

impl Bounds {
    /// Bounds of `note` and its attached notes, joined with `outer`.
    fn of(note: &Note, outer: Option<Self>) -> Self {
        let mut bounds = outer.unwrap_or(Self { left: note.x, right: note.x + note.width, first: note.tick, last: note.tick });
        bounds.include(note.x, note.x + note.width, note.tick);
        bounds.first = bounds.first.min(note.tick);
        if note.kind == NoteKind::AirCrush && note.long_attribute == LongAttribute::Begin {
            bounds.include_crush(note);
        } else {
            for child in &note.children {
                bounds = Self::of(child, Some(bounds));
            }
        }
        bounds
    }

    fn include(&mut self, left: i32, right: i32, tick: Tick) {
        self.left = self.left.min(left);
        self.right = self.right.max(right);
        self.last = self.last.max(tick);
    }

    /// Adds the points of an AIR-CRUSH, whose steps lie on the line between the points around them.
    ///
    /// Steps after the last such point are left out, as in Margrete.
    #[expect(clippy::cast_precision_loss, reason = "lanes and tick distances are far below the 2^24 limit of f32")]
    fn include_crush(&mut self, begin: &Note) {
        let mut previous = begin;
        let mut steps: Vec<&Note> = Vec::new();
        for child in &begin.children {
            if child.long_attribute == LongAttribute::Step {
                steps.push(child);
                continue;
            }
            for step in steps.drain(..) {
                let t = f64::from((step.tick.0 - previous.tick.0) as f32 / (child.tick.0 - previous.tick.0) as f32);
                let center_of = |note: &Note| f64::from(note.x as f32 + note.width as f32 * 0.5);
                let center = (center_of(child) * t + center_of(previous) * (1.0 - t)) as f32;
                let half = (f64::from(previous.width) * (1.0 - t) + f64::from(child.width) * t) as f32 * 0.5;
                self.include((center - half).floor() as i32, (center + half).ceil() as i32, step.tick);
            }
            self.include(child.x, child.x + child.width, child.tick);
            previous = child;
        }
    }

    fn is_inside(&self, region: Region) -> bool {
        region.ticks.0 <= self.first && self.last <= region.ticks.1 && region.lanes.0 <= self.left && self.right <= region.lanes.1
    }
}

/// Moves every selected note, root or attached, to `timeline` (`FUN_1400c7be0`).
///
/// Attached notes that are not selected keep their timeline.
pub fn move_to_timeline(chart: &mut Chart, selection: &Selection, timeline: i32) {
    for path in selection.notes() {
        if let Some(note) = path.get_mut(&mut chart.notes) {
            note.timeline = timeline;
        }
    }
}

/// Edit > Paste and Paste Flipped: adds the copied objects at `cursor` (`FUN_1400cf7a0`).
///
/// `clip` is what [`clipboard::parse`] returned. Notes keep their own timeline; TIL events go to
/// `timeline`, the one being edited. A pasted event replaces the value of an event of the same
/// kind already at its tick (and timeline, for TIL).
///
/// Returns the events added, each at the index it took when it went in, in that order. Pass
/// them to [`Selection::shift_for_inserted`] so the selection keeps naming the same objects, as
/// Margrete leaves its selection alone.
///
/// # Examples
///
/// ```
/// use lumina_editing::{clipboard, commands};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut source = Chart::new_default();
/// source.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4));
/// let clip = clipboard::parse(&umiguri_charting::mgcf::write(&source)).unwrap();
/// let mut chart = Chart::new_default();
/// commands::paste(&mut chart, clip, Tick(960), 0, true);
/// assert_eq!((chart.notes[0].tick, chart.notes[0].x), (Tick(960), 12));
/// ```
pub fn paste(chart: &mut Chart, mut clip: Chart, cursor: Tick, timeline: i32, flipped: bool) -> Vec<Object> {
    clipboard::shift(&mut clip, cursor.0);
    for mut note in clip.notes {
        // Each paste makes new notes, even of a clip pasted before.
        note.renew_ids();
        if flipped {
            mirror(&mut note);
        }
        chart.notes.push(note);
    }
    let mut inserted = Vec::new();
    for e in clip.events.bpm_changes {
        inserted.extend(events::put_bpm(chart, e.tick, e.bpm).map(Object::Bpm));
    }
    for e in clip.events.note_speeds {
        inserted.extend(events::put_note_speed(chart, e.tick, e.speed).map(Object::NoteSpeed));
    }
    for e in clip.events.scroll_speeds {
        inserted.extend(events::put_scroll_speed(chart, e.tick, timeline, e.speed).map(Object::ScrollSpeed));
    }
    inserted
}

/// Pastes `clip` at `cursor`, explicitly preserving every note's lane (`x`, `width`) and
/// `timeline`, as well as every scroll-speed event's original `timeline`.
///
/// When `flipped` is `true`, notes are mirrored horizontally across the 16-lane playfield.
pub fn paste_exact(chart: &mut Chart, mut clip: Chart, cursor: Tick, flipped: bool) -> Vec<Object> {
    clipboard::shift(&mut clip, cursor.0);
    for mut note in clip.notes {
        note.renew_ids();
        if flipped {
            mirror(&mut note);
        }
        chart.notes.push(note);
    }
    let mut inserted = Vec::new();
    for e in clip.events.bpm_changes {
        inserted.extend(events::put_bpm(chart, e.tick, e.bpm).map(Object::Bpm));
    }
    for e in clip.events.note_speeds {
        inserted.extend(events::put_note_speed(chart, e.tick, e.speed).map(Object::NoteSpeed));
    }
    for e in clip.events.scroll_speeds {
        inserted.extend(events::put_scroll_speed(chart, e.tick, e.timeline, e.speed).map(Object::ScrollSpeed));
    }
    inserted
}

/// Shifts `note` and its children by `delta` ticks whenever a node's tick is at or after `from`.
fn shift_note_from(note: &mut Note, from: Tick, delta: i32) {
    if note.tick >= from {
        note.tick.0 += delta;
    }
    for child in &mut note.children {
        shift_note_from(child, from, delta);
    }
}

/// Shifts `note` and all of its children unconditionally by `delta` ticks.
fn shift_note_all(note: &mut Note, delta: i32) {
    note.tick.0 += delta;
    for child in &mut note.children {
        shift_note_all(child, delta);
    }
}

/// Inserts an empty measure at 0-based `bar`, shifting all notes and events at or after that
/// measure cleanly by the length of `bar`.
///
/// Long notes starting before `bar` that extend into or past `bar` have their nodes at or after
/// `bar` shifted forward by the inserted measure's length. Time signatures strictly after `bar`
/// and breaking markers at or after `bar` shift by `+1` bar.
pub fn insert_measure(chart: &mut Chart, bar: i32) {
    let bar = bar.max(0);
    let bar_start = chart.events.bar_tick(bar);
    let bar_length = (chart.events.bar_tick(bar + 1).0 - bar_start.0).max(0);
    if bar_length == 0 {
        return;
    }
    for note in &mut chart.notes {
        shift_note_from(note, bar_start, bar_length);
    }
    let chart_events = &mut chart.events;
    for e in &mut chart_events.bpm_changes {
        if e.tick >= bar_start {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.scroll_speeds {
        if e.tick >= bar_start {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.note_speeds {
        if e.tick >= bar_start {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.bookmarks {
        if e.tick >= bar_start {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.reference_images {
        if e.tick >= bar_start {
            e.tick.0 += bar_length;
        }
    }
    for time_signature in &mut chart_events.time_signatures {
        if time_signature.bar > bar {
            time_signature.bar += 1;
        }
    }
    for marker in &mut chart_events.breaking_markers {
        if *marker >= bar {
            *marker += 1;
        }
    }
}

/// Trims children of a note that started before `bar_start` when `[bar_start, bar_end)` is deleted.
fn trim_spanning_children(note: &mut Note, bar_start: Tick, bar_end: Tick, bar_length: i32) {
    let mut kept = Vec::with_capacity(note.children.len());
    let mut dropped_end = None;
    for mut child in std::mem::take(&mut note.children) {
        if child.tick >= bar_end {
            shift_note_all(&mut child, -bar_length);
            kept.push(child);
        } else if child.tick < bar_start {
            trim_spanning_children(&mut child, bar_start, bar_end, bar_length);
            kept.push(child);
        } else if matches!(child.long_attribute, LongAttribute::End | LongAttribute::EndNoAction) {
            child.tick = bar_start.max(Tick(note.tick.0 + 1));
            dropped_end = Some(child);
        }
    }
    if let Some(end) = dropped_end
        && !kept.iter().any(|c| matches!(c.long_attribute, LongAttribute::End | LongAttribute::EndNoAction))
    {
        kept.push(end);
    }
    note.children = kept;
}

/// Deletes 0-based `bar`, removing notes and events inside it and shifting everything after it
/// backward by the deleted measure's length.
pub fn delete_measure(chart: &mut Chart, bar: i32) {
    let bar = bar.max(0);
    let bar_start = chart.events.bar_tick(bar);
    let bar_end = chart.events.bar_tick(bar + 1);
    let bar_length = (bar_end.0 - bar_start.0).max(0);
    if bar_length == 0 {
        return;
    }
    let mut notes = Vec::with_capacity(chart.notes.len());
    for mut note in std::mem::take(&mut chart.notes) {
        if note.tick >= bar_end {
            shift_note_all(&mut note, -bar_length);
            notes.push(note);
        } else if note.tick < bar_start {
            trim_spanning_children(&mut note, bar_start, bar_end, bar_length);
            notes.push(note);
        }
        // Notes starting inside [bar_start, bar_end) are removed.
    }
    chart.notes = notes;

    let chart_events = &mut chart.events;
    let shift_tick_list = |tick: Tick| -> Option<Tick> {
        if tick >= bar_end {
            Some(Tick(tick.0 - bar_length))
        } else if tick < bar_start {
            Some(tick)
        } else {
            None
        }
    };
    chart_events.bpm_changes.retain_mut(|e| {
        if let Some(t) = shift_tick_list(e.tick) {
            e.tick = t;
            true
        } else {
            false
        }
    });
    chart_events.scroll_speeds.retain_mut(|e| {
        if let Some(t) = shift_tick_list(e.tick) {
            e.tick = t;
            true
        } else {
            false
        }
    });
    chart_events.note_speeds.retain_mut(|e| {
        if let Some(t) = shift_tick_list(e.tick) {
            e.tick = t;
            true
        } else {
            false
        }
    });
    chart_events.bookmarks.retain_mut(|e| {
        if let Some(t) = shift_tick_list(e.tick) {
            e.tick = t;
            true
        } else {
            false
        }
    });
    chart_events.reference_images.retain_mut(|e| {
        if let Some(t) = shift_tick_list(e.tick) {
            e.tick = t;
            true
        } else {
            false
        }
    });
    chart_events.time_signatures.retain_mut(|time_signature| {
        if time_signature.bar == bar && bar > 0 {
            false
        } else {
            if time_signature.bar > bar {
                time_signature.bar -= 1;
            }
            true
        }
    });
    // If deleting `bar == 0` shifted a bar-1 time signature onto bar 0, keep the shifted one.
    let mut i = 1;
    while i < chart_events.time_signatures.len() {
        if chart_events.time_signatures[i].bar == chart_events.time_signatures[i - 1].bar {
            chart_events.time_signatures.remove(i - 1);
        } else {
            i += 1;
        }
    }
    chart_events.breaking_markers.retain_mut(|m| {
        if *m == bar {
            false
        } else {
            if *m > bar {
                *m -= 1;
            }
            true
        }
    });
}

/// Duplicates 0-based `bar` immediately after itself, shifting later measures forward cleanly
/// and copying all notes and tick-based events inside `bar` into the inserted copy.
pub fn duplicate_measure(chart: &mut Chart, bar: i32) {
    let bar = bar.max(0);
    let bar_start = chart.events.bar_tick(bar);
    let bar_end = chart.events.bar_tick(bar + 1);
    let bar_length = (bar_end.0 - bar_start.0).max(0);
    if bar_length == 0 {
        return;
    }
    let copied_notes: Vec<Note> = chart
        .notes
        .iter()
        .filter(|n| n.tick >= bar_start && n.tick < bar_end)
        .cloned()
        .map(|mut n| {
            n.renew_ids();
            shift_note_all(&mut n, bar_length);
            n
        })
        .collect();
    let copied_bpm: Vec<(Tick, f64)> = chart
        .events
        .bpm_changes
        .iter()
        .filter(|e| e.tick >= bar_start && e.tick < bar_end)
        .map(|e| (Tick(e.tick.0 + bar_length), e.bpm))
        .collect();
    let copied_scroll: Vec<(Tick, i32, f64)> = chart
        .events
        .scroll_speeds
        .iter()
        .filter(|e| e.tick >= bar_start && e.tick < bar_end)
        .map(|e| (Tick(e.tick.0 + bar_length), e.timeline, e.speed))
        .collect();
    let copied_speed: Vec<(Tick, f64)> = chart
        .events
        .note_speeds
        .iter()
        .filter(|e| e.tick >= bar_start && e.tick < bar_end)
        .map(|e| (Tick(e.tick.0 + bar_length), e.speed))
        .collect();

    // Open space right after `bar`. Because `bar` and `bar + 1` might have different time
    // signatures, shift everything at or after `bar_end` by `bar_length` (the length of `bar`)
    // and shift time signatures strictly after `bar` by `+1`.
    for note in &mut chart.notes {
        shift_note_from(note, bar_end, bar_length);
    }
    let chart_events = &mut chart.events;
    for e in &mut chart_events.bpm_changes {
        if e.tick >= bar_end {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.scroll_speeds {
        if e.tick >= bar_end {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.note_speeds {
        if e.tick >= bar_end {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.bookmarks {
        if e.tick >= bar_end {
            e.tick.0 += bar_length;
        }
    }
    for e in &mut chart_events.reference_images {
        if e.tick >= bar_end {
            e.tick.0 += bar_length;
        }
    }
    for time_signature in &mut chart_events.time_signatures {
        if time_signature.bar > bar {
            time_signature.bar += 1;
        }
    }
    for marker in &mut chart_events.breaking_markers {
        if *marker > bar {
            *marker += 1;
        }
    }

    chart.notes.extend(copied_notes);
    for (tick, bpm) in copied_bpm {
        events::set_bpm(chart, tick, bpm);
    }
    for (tick, timeline, speed) in copied_scroll {
        events::set_scroll_speed(chart, tick, timeline, speed);
    }
    for (tick, speed) in copied_speed {
        events::set_note_speed(chart, tick, speed);
    }
}

#[cfg(test)]
mod measure_tests {
    use chunithm_charting::model::{BpmChange, ObjectId, ScrollSpeedChange, TimeSignature};

    use super::*;

    #[test]
    fn insert_delete_and_duplicate_measure_shift_notes_and_events() {
        let mut chart = Chart::default();
        chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 2, 4));
        chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(1920 + 240), 6, 4));
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(1920), bpm: 150.0 });
        chart.events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 2, numerator: 3, denominator: 4 });
        chart.events.breaking_markers.push(1);

        insert_measure(&mut chart, 1);
        assert_eq!(chart.notes[0].tick, Tick(480));
        assert_eq!(chart.notes[1].tick, Tick(3840 + 240));
        assert_eq!(chart.events.bpm_changes[0].tick, Tick(3840));
        assert_eq!(chart.events.time_signatures[0].bar, 3);
        assert_eq!(chart.events.breaking_markers, vec![2]);

        delete_measure(&mut chart, 1);
        assert_eq!(chart.notes[0].tick, Tick(480));
        assert_eq!(chart.notes[1].tick, Tick(1920 + 240));
        assert_eq!(chart.events.bpm_changes[0].tick, Tick(1920));
        assert_eq!(chart.events.time_signatures[0].bar, 2);
        assert_eq!(chart.events.breaking_markers, vec![1]);

        duplicate_measure(&mut chart, 0);
        assert_eq!(chart.notes.len(), 3);
        let ticks: Vec<i32> = chart.notes.iter().map(|n| n.tick.0).collect();
        assert!(ticks.contains(&480));
        assert!(ticks.contains(&(1920 + 480)));
        assert!(ticks.contains(&(3840 + 240)));
        assert_eq!(chart.events.time_signatures[0].bar, 3);
    }

    #[test]
    fn paste_exact_preserves_lanes_and_timelines() {
        let mut source = Chart::default();
        let mut note = Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 5, 3);
        note.timeline = 2;
        source.notes.push(note);
        source.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: 2,
            tick: Tick(0),
            speed: 1.5,
        });
        let clip = clipboard::parse(&umiguri_charting::mgcf::write(&source)).unwrap();
        let mut chart = Chart::default();
        paste_exact(&mut chart, clip, Tick(960), false);
        assert_eq!(chart.notes[0].x, 5);
        assert_eq!(chart.notes[0].width, 3);
        assert_eq!(chart.notes[0].timeline, 2);
        assert_eq!(chart.events.scroll_speeds[0].timeline, 2);
        assert_eq!(chart.events.scroll_speeds[0].tick, Tick(960));
    }

    #[test]
    fn scale_selection_2d_preserves_thin_air_crush_half_lanes_and_scales_ticks() {
        // Thin AIR-CRUSH chain from center 2.0 (x=1, w=2) at tick 100 to center 10.0 (x=9, w=2) at tick 300.
        let mut root = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(100), 1, 2);
        root.children.push(Note::new(NoteKind::AirCrush, LongAttribute::Control, Tick(200), 5, 1)); // center 5.5
        root.children.push(Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(300), 9, 2)); // center 10.0
        let mut chart = Chart { notes: vec![root], ..Chart::default() };
        let selection: Selection = [
            Object::Note(NotePath::root(0)),
            Object::Note(NotePath::root(0).child(0)),
            Object::Note(NotePath::root(0).child(1)),
        ]
        .into_iter()
        .collect();

        // Scale 0.5x horizontally around anchor_lane=1.0 and 2.0x vertically around anchor_tick=100.
        scale_selection_2d(
            &mut chart,
            &selection,
            Scale2D { anchor_lane: 1.0, scale_x: 0.5, anchor_tick: 100, scale_y: 2.0, field_lanes: (0, 16) },
        );

        let r = &chart.notes[0];
        // Every node stays a thin centerline (width <= 2) with exact half-lane centers:
        // 2.0 -> 1.5 (x=1, w=1), 5.5 -> 3.25 -> 3.5 (x=3, w=1) or 3.0 (x=2, w=2), 10.0 -> 5.5 (x=5, w=1).
        assert_eq!((r.tick, r.x, r.width), (Tick(100), 1, 1));
        assert_eq!(r.children[0].tick, Tick(300));
        assert!(r.children[0].width <= 2);
        assert_eq!((r.children[1].tick, r.children[1].x, r.children[1].width), (Tick(500), 5, 1));
    }

    #[test]
    fn scale_selection_2d_scales_regular_notes_horizontally_and_clamps_to_field() {
        let mut chart = Chart {
            notes: vec![
                Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 2, 4),
                Note::new(NoteKind::Tap, LongAttribute::None, Tick(960), 6, 4),
            ],
            ..Chart::default()
        };
        let selection: Selection = [Object::Note(NotePath::root(0)), Object::Note(NotePath::root(1))].into_iter().collect();
        scale_selection_2d(
            &mut chart,
            &selection,
            Scale2D { anchor_lane: 2.0, scale_x: 1.5, anchor_tick: 480, scale_y: 0.5, field_lanes: (0, 16) },
        );
        // [2, 6] -> [2, 8] (w=6); [6, 10] -> [8, 14] (w=6); ticks 480 -> 480, 960 -> 720.
        assert_eq!((chart.notes[0].x, chart.notes[0].width, chart.notes[0].tick), (2, 6, Tick(480)));
        assert_eq!((chart.notes[1].x, chart.notes[1].width, chart.notes[1].tick), (8, 6, Tick(720)));
    }
}
