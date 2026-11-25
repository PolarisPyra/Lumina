//! The chart an extension edits while it runs, shared by the handles the extension holds.
//!
//! Margrete hands a plugin wrappers around its live notes and events. The port turns the chart
//! into a tree of shared nodes when the command is invoked, so a handle stays valid while the
//! note moves between the chart and nowhere, and turns the tree back into a [`Chart`] whenever
//! the undo history needs it and when the command returns.

// Rust guideline compliant 2026-10-09

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use margrete_edit::History;
use margrete_model::{
    BpmChange, Chart, Direction, ExAttr, FIELD_LANES, LongAttr, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange,
    Tick, TimeSignature,
};

/// A note the extension can hold.
pub(crate) type NoteRef = Rc<RefCell<NoteNode>>;

/// An event the extension can hold.
pub(crate) type EventRef = Rc<RefCell<EventNode>>;

/// The fields of `MP_NOTEINFO`, in its order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NoteInfo {
    pub kind: i32,
    pub long_attr: i32,
    pub direction: i32,
    pub ex_attr: i32,
    pub variation: i32,
    pub x: i32,
    pub width: i32,
    pub height: i32,
    pub tick: i32,
    pub timeline: i32,
    /// AIR-CRUSH interval (`optionValue`).
    pub option: i32,
}

impl NoteInfo {
    fn of(note: &Note) -> Self {
        Self {
            kind: note.kind.to_raw().into(),
            long_attr: note.long_attr.to_raw().into(),
            direction: note.direction.to_raw().into(),
            ex_attr: note.ex_attr.to_raw().into(),
            variation: note.variation.into(),
            x: note.x,
            width: note.width,
            height: note.height,
            tick: note.tick.0,
            timeline: note.timeline,
            option: note.crush_interval,
        }
    }

    /// The note these fields describe, without children.
    ///
    /// # Errors
    ///
    /// Names the first field whose value the chart cannot hold.
    pub fn to_note(self) -> Result<Note, String> {
        fn field<T>(name: &str, value: i32, convert: impl FnOnce(i8) -> Option<T>) -> Result<T, String> {
            i8::try_from(value).ok().and_then(convert).ok_or_else(|| format!("{name} {value} is not valid"))
        }
        let mut note = Note::new(
            field("type", self.kind, NoteKind::from_raw)?,
            field("longAttr", self.long_attr, LongAttr::from_raw)?,
            Tick(self.tick),
            self.x,
            self.width,
        );
        note.direction = field("direction", self.direction, Direction::from_raw)?;
        note.ex_attr = field("exAttr", self.ex_attr, ExAttr::from_raw)?;
        note.variation =
            u8::try_from(self.variation).map_err(|_out_of_range| format!("variationId {} is not valid", self.variation))?;
        note.height = self.height;
        note.timeline = self.timeline;
        note.crush_interval = self.option;
        Ok(note)
    }

    /// Whether the chart can hold these fields; a note made by `createNote` cannot until set.
    pub fn is_valid(self) -> bool {
        self.to_note().is_ok()
    }
}

/// One note of the tree.
#[derive(Debug)]
pub(crate) struct NoteNode {
    /// Id the handle reports; a clone keeps it.
    pub id: i32,
    /// The chart note this node stands for, kept so that views selecting it go on doing so.
    pub object: ObjectId,
    pub info: NoteInfo,
    pub children: Vec<NoteRef>,
    /// The note this one is attached to; empty for a top-level or detached note.
    pub parent: Weak<RefCell<NoteNode>>,
}

/// The events an extension can reach, one `MP_EVENT_*INFO` each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EventInfo {
    TimelineSpeed { timeline: i32, tick: i32, speed: f64 },
    NoteSpeedModifier { tick: i32, speed: f64 },
    Bpm { tick: i32, bpm: f64 },
    BeatChange { bar: i32, beats_per_bar: i32, beat_unit: i32 },
}

/// Which list of the chart an event belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EventKind {
    TimelineSpeed,
    NoteSpeedModifier,
    Bpm,
    BeatChange,
}

impl EventKind {
    pub const ALL: [Self; 4] = [Self::TimelineSpeed, Self::NoteSpeedModifier, Self::Bpm, Self::BeatChange];

    /// The name `createEvent` takes: the SDK interface name without `IMargretePluginEvent`.
    pub fn name(self) -> &'static str {
        match self {
            Self::TimelineSpeed => "TimelineSpeed",
            Self::NoteSpeedModifier => "NoteSpeedModifier",
            Self::Bpm => "Bpm",
            Self::BeatChange => "BeatChange",
        }
    }

    /// What `createEvent` makes: every field zero.
    fn empty(self) -> EventInfo {
        match self {
            Self::TimelineSpeed => EventInfo::TimelineSpeed { timeline: 0, tick: 0, speed: 0.0 },
            Self::NoteSpeedModifier => EventInfo::NoteSpeedModifier { tick: 0, speed: 0.0 },
            Self::Bpm => EventInfo::Bpm { tick: 0, bpm: 0.0 },
            Self::BeatChange => EventInfo::BeatChange { bar: 0, beats_per_bar: 0, beat_unit: 0 },
        }
    }
}

impl EventInfo {
    pub fn kind(self) -> EventKind {
        match self {
            Self::TimelineSpeed { .. } => EventKind::TimelineSpeed,
            Self::NoteSpeedModifier { .. } => EventKind::NoteSpeedModifier,
            Self::Bpm { .. } => EventKind::Bpm,
            Self::BeatChange { .. } => EventKind::BeatChange,
        }
    }

    /// Where the event sits: its tick, or its bar for a beat change.
    fn position(self) -> i32 {
        match self {
            Self::TimelineSpeed { tick, .. } | Self::NoteSpeedModifier { tick, .. } | Self::Bpm { tick, .. } => tick,
            Self::BeatChange { bar, .. } => bar,
        }
    }
}

/// One event of the chart or a detached one.
#[derive(Debug)]
pub(crate) struct EventNode {
    pub id: i32,
    /// The chart event this node stands for, as [`NoteNode::object`].
    pub object: ObjectId,
    pub info: EventInfo,
}

/// A message box the extension asked for, shown after the command returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Body text.
    pub text: String,
    /// Window title.
    pub caption: String,
}

/// The chart, history and cursor of one command invocation.
#[derive(Debug)]
pub(crate) struct Session {
    /// The chart without its notes and the four event lists the tree holds.
    frame: Chart,
    pub roots: Vec<NoteRef>,
    events: [Vec<EventRef>; 4],
    next_id: i32,
    pub history: History,
    /// The chart as far as `history` knows it.
    synced: Chart,
    /// Nesting of `beginRecording`.
    depth: u32,
    /// Tick of the cursor.
    pub cursor: i32,
    pub messages: Vec<Message>,
}

impl Session {
    pub fn new(chart: Chart, history: History, cursor: i32) -> Self {
        let mut session = Self {
            frame: Chart::default(),
            roots: Vec::new(),
            events: Default::default(),
            next_id: 1,
            history,
            synced: Chart::default(),
            depth: 0,
            cursor,
            messages: Vec::new(),
        };
        session.load(&chart);
        session.synced = chart;
        session
    }

    /// Replaces the tree with `chart`; handles held so far are left detached.
    fn load(&mut self, chart: &Chart) {
        let mut frame = chart.clone();
        frame.notes.clear();
        let events = &mut frame.events;
        let timeline = events
            .scroll_speeds
            .drain(..)
            .map(|e| (e.id, EventInfo::TimelineSpeed { timeline: e.timeline, tick: e.tick.0, speed: e.speed }));
        let speeds =
            events.note_speeds.drain(..).map(|e| (e.id, EventInfo::NoteSpeedModifier { tick: e.tick.0, speed: e.speed }));
        let bpms = events.bpm_changes.drain(..).map(|e| (e.id, EventInfo::Bpm { tick: e.tick.0, bpm: e.bpm }));
        let beats = events
            .time_signatures
            .drain(..)
            .map(|e| (e.id, EventInfo::BeatChange { bar: e.bar, beats_per_bar: e.numerator, beat_unit: e.denominator }));
        let infos: Vec<(ObjectId, EventInfo)> = timeline.chain(speeds).chain(bpms).chain(beats).collect();
        self.frame = frame;
        self.events = Default::default();
        for (object, info) in infos {
            let event = self.new_event(info);
            event.borrow_mut().object = object;
            self.events[info.kind() as usize].push(event);
        }
        self.roots = chart.notes.iter().map(|note| self.node_of(note, Weak::new())).collect();
    }

    fn node_of(&mut self, note: &Note, parent: Weak<RefCell<NoteNode>>) -> NoteRef {
        let created = self.new_note(NoteInfo::of(note));
        created.borrow_mut().object = note.id;
        created.borrow_mut().parent = parent;
        let children = note.children.iter().map(|child| self.node_of(child, Rc::downgrade(&created))).collect();
        created.borrow_mut().children = children;
        created
    }

    fn take_id(&mut self) -> i32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// A detached note with a new id (`createNote`).
    pub fn new_note(&mut self, info: NoteInfo) -> NoteRef {
        Rc::new(RefCell::new(NoteNode {
            id: self.take_id(),
            object: ObjectId::new(),
            info,
            children: Vec::new(),
            parent: Weak::new(),
        }))
    }

    /// A detached event of `kind` with every field zero and a new id (`createEvent`).
    pub fn create_event(&mut self, kind: EventKind) -> EventRef {
        self.new_event(kind.empty())
    }

    fn new_event(&mut self, info: EventInfo) -> EventRef {
        Rc::new(RefCell::new(EventNode { id: self.take_id(), object: ObjectId::new(), info }))
    }

    /// The chart the tree describes.
    ///
    /// Each event list comes sorted by position, keeping the order of events on the same
    /// position, as the rest of the editor expects. Margrete's `appendEvent` and `setInfo` were
    /// not traced that far.
    pub fn chart(&self) -> Chart {
        let mut chart = self.frame.clone();
        chart.notes = self.roots.iter().filter_map(note_of).collect();
        let events = &mut chart.events;
        let mut infos: Vec<(ObjectId, EventInfo)> =
            self.events.iter().flatten().map(|event| (event.borrow().object, event.borrow().info)).collect();
        infos.sort_by_key(|(_, info)| info.position());
        for (id, info) in infos {
            match info {
                EventInfo::TimelineSpeed { timeline, tick, speed } => {
                    events.scroll_speeds.push(ScrollSpeedChange { id, timeline, tick: Tick(tick), speed });
                }
                EventInfo::NoteSpeedModifier { tick, speed } => {
                    events.note_speeds.push(NoteSpeedChange { id, tick: Tick(tick), speed });
                }
                EventInfo::Bpm { tick, bpm } => events.bpm_changes.push(BpmChange { id, tick: Tick(tick), bpm }),
                EventInfo::BeatChange { bar, beats_per_bar, beat_unit } => {
                    events.time_signatures.push(TimeSignature { id, bar, numerator: beats_per_bar, denominator: beat_unit });
                }
            }
        }
        chart
    }

    /// Whether `node` is in the chart: a top-level note or attached below one.
    pub fn contains_note(&self, node: &NoteRef) -> bool {
        let base = base_note(node);
        self.roots.iter().any(|root| Rc::ptr_eq(root, &base))
    }

    /// Appends a detached, valid note to the top level (`appendNote`, `FUN_1400d87f0`).
    pub fn append_note(&mut self, node: &NoteRef) -> bool {
        if !is_free(node) || self.roots.iter().any(|root| Rc::ptr_eq(root, node)) {
            return false;
        }
        self.roots.push(Rc::clone(node));
        true
    }

    /// Attaches a free note below `parent` (`appendChild`); see [`attach`].
    pub fn append_child(&self, parent: &NoteRef, child: &NoteRef) -> bool {
        !self.roots.iter().any(|root| Rc::ptr_eq(root, child)) && attach(parent, child)
    }

    /// Takes a note out of the chart, wherever it is (`deleteNote`, `FUN_1400d8a80`).
    pub fn delete_note(&mut self, node: &NoteRef) -> bool {
        if let Some(index) = self.roots.iter().position(|root| Rc::ptr_eq(root, node)) {
            self.roots.remove(index);
            return true;
        }
        let parent = node.borrow().parent.upgrade();
        match parent {
            Some(parent) if self.contains_note(&parent) => delete_child(&parent, node),
            _ => false,
        }
    }

    /// Moves every note and every tick-based event by `offset` (`offsetNotes`, `FUN_1400d8dd0`).
    pub fn offset_notes(&mut self, offset: i32) {
        for root in &self.roots {
            let mut node = root.borrow_mut();
            node.info.tick = node.info.tick.wrapping_add(offset);
            drop(node);
            offset_children(root, offset);
        }
        for event in self.events.iter().flatten() {
            let mut event = event.borrow_mut();
            match &mut event.info {
                EventInfo::TimelineSpeed { tick, .. }
                | EventInfo::NoteSpeedModifier { tick, .. }
                | EventInfo::Bpm { tick, .. } => {
                    *tick = tick.wrapping_add(offset);
                }
                // Beat changes sit on bars and stay.
                EventInfo::BeatChange { .. } => {}
            }
        }
    }

    pub fn contains_event(&self, event: &EventRef) -> bool {
        let kind = event.borrow().info.kind();
        self.events[kind as usize].iter().any(|other| Rc::ptr_eq(other, event))
    }

    /// Adds a detached event to its list (`appendEvent`).
    pub fn append_event(&mut self, event: &EventRef) -> bool {
        if self.contains_event(event) {
            return false;
        }
        let kind = event.borrow().info.kind();
        self.events[kind as usize].push(Rc::clone(event));
        true
    }

    /// Takes an event out of its list (`deleteEvent`).
    pub fn delete_event(&mut self, event: &EventRef) -> bool {
        let kind = event.borrow().info.kind();
        let list = &mut self.events[kind as usize];
        let Some(index) = list.iter().position(|other| Rc::ptr_eq(other, event)) else { return false };
        list.remove(index);
        true
    }

    /// The first event of `kind` that `matches` (`findEvent*`).
    pub fn find_event(&self, kind: EventKind, matches: impl Fn(EventInfo) -> bool) -> Option<EventRef> {
        self.events[kind as usize].iter().find(|event| matches(event.borrow().info)).cloned()
    }

    /// Records the changes made outside a recording as their own undo step.
    ///
    /// Margrete applies those without undo; the port's history replays steps by note position,
    /// so a change it does not know about could make an earlier step land on the wrong notes.
    fn flush(&mut self) {
        let chart = self.chart();
        self.history.commit(&self.synced, &chart);
        self.synced = chart;
    }

    /// `beginRecording` (always succeeds, nests).
    pub fn begin_recording(&mut self) {
        if self.depth == 0 {
            self.flush();
        }
        self.depth += 1;
    }

    /// `commitRecording` (`FUN_1400f02d0`): the outermost commit makes the undo step.
    pub fn commit_recording(&mut self) -> bool {
        if self.depth == 0 {
            return false;
        }
        self.depth -= 1;
        if self.depth == 0 {
            self.flush();
        }
        true
    }

    /// `discardRecording`: puts back the chart from the outermost `beginRecording`.
    pub fn discard_recording(&mut self) -> bool {
        if self.depth == 0 {
            return false;
        }
        self.depth = 0;
        let chart = self.synced.clone();
        self.load(&chart);
        true
    }

    pub fn is_recording(&self) -> bool {
        self.depth > 0
    }

    /// `undo` or `redo`; refused while recording, where the port has no step to apply.
    pub fn step(&mut self, forward: bool) -> bool {
        if self.is_recording() {
            return false;
        }
        self.flush();
        let mut chart = self.synced.clone();
        let done = if forward { self.history.redo(&mut chart) } else { self.history.undo(&mut chart) };
        if done {
            self.load(&chart);
            self.synced = chart;
        }
        done
    }

    /// Ends the invocation: closes an open recording and returns the chart and history.
    ///
    /// A recording left open is committed when the command succeeded and discarded when it
    /// failed. Margrete leaves it open, so the next edits of the user join it.
    pub fn finish(mut self, succeeded: bool) -> (Chart, History, Vec<Message>) {
        if self.is_recording() {
            if succeeded {
                self.depth = 1;
                self.commit_recording();
            } else {
                self.discard_recording();
            }
        }
        self.flush();
        (self.synced, self.history, self.messages)
    }
}

/// The note with `node`'s info and children; `None` for a note the chart cannot hold, which
/// only `createNote` makes and which cannot be attached.
fn note_of(node: &NoteRef) -> Option<Note> {
    let source = node.borrow();
    let mut converted = source.info.to_note().ok()?;
    converted.id = source.object;
    converted.children = source.children.iter().filter_map(note_of).collect();
    Some(converted)
}

/// Whether `node` may be attached somewhere: valid and not attached yet.
pub(crate) fn is_free(node: &NoteRef) -> bool {
    let node = node.borrow();
    node.info.is_valid() && node.parent.upgrade().is_none()
}

/// The top of `node`'s tree (`getBaseNote`).
pub(crate) fn base_note(node: &NoteRef) -> NoteRef {
    let mut current = Rc::clone(node);
    loop {
        let parent = current.borrow().parent.upgrade();
        match parent {
            Some(parent) => current = parent,
            None => return current,
        }
    }
}

/// Sorts `children` by tick, keeping the order of notes on the same tick.
///
/// Margrete sorts with `FUN_14004d120`, which was not examined; tick order is what the chart
/// needs everywhere else.
pub(crate) fn sort_children(children: &mut [NoteRef]) {
    children.sort_by_key(|child| child.borrow().info.tick);
}

/// Attaches a free note below `parent` and sorts the children.
///
/// Refuses a note that is attached already, not valid, or `parent`'s own top, which would make
/// a loop; [`Session::append_child`] also refuses a top-level note. Margrete checks none of this.
fn attach(parent: &NoteRef, child: &NoteRef) -> bool {
    if !is_free(child) || Rc::ptr_eq(&base_note(parent), child) {
        return false;
    }
    child.borrow_mut().parent = Rc::downgrade(parent);
    let mut node = parent.borrow_mut();
    node.children.push(Rc::clone(child));
    sort_children(&mut node.children);
    true
}

/// Detaches a direct child of `parent` (`deleteChild`).
pub(crate) fn delete_child(parent: &NoteRef, child: &NoteRef) -> bool {
    let mut node = parent.borrow_mut();
    let Some(index) = node.children.iter().position(|other| Rc::ptr_eq(other, child)) else { return false };
    node.children.remove(index);
    drop(node);
    child.borrow_mut().parent = Weak::new();
    true
}

/// A detached deep copy that keeps the ids (`clone`, `FUN_1400d5920`); to the chart it is a
/// new note.
pub(crate) fn clone_note(node: &NoteRef) -> NoteRef {
    let source = node.borrow();
    let copy = Rc::new(RefCell::new(NoteNode {
        id: source.id,
        object: ObjectId::new(),
        info: source.info,
        children: Vec::new(),
        parent: Weak::new(),
    }));
    let children = source
        .children
        .iter()
        .map(|child| {
            let child = clone_note(child);
            child.borrow_mut().parent = Rc::downgrade(&copy);
            child
        })
        .collect();
    copy.borrow_mut().children = children;
    copy
}

/// Copies `source`'s info into `target` and its children's into theirs by id (`replaceWith`).
///
/// Does nothing unless the ids are equal. Children are matched, never added or removed.
pub(crate) fn replace_with(target: &NoteRef, source: &NoteRef, sort_parent: bool) {
    if Rc::ptr_eq(target, source) {
        return;
    }
    {
        let source = source.borrow();
        let mut node = target.borrow_mut();
        if node.id != source.id {
            return;
        }
        node.info = source.info;
        let children = node.children.clone();
        drop(node);
        for child in &children {
            let id = child.borrow().id;
            if let Some(matching) = source.children.iter().find(|other| other.borrow().id == id) {
                replace_with(child, matching, false);
            }
        }
        sort_children(&mut target.borrow_mut().children);
    }
    if sort_parent && let Some(parent) = target.borrow().parent.upgrade() {
        sort_children(&mut parent.borrow_mut().children);
    }
}

/// Moves every note below `node`, not `node` itself (`offsetChild`).
pub(crate) fn offset_children(node: &NoteRef, offset: i32) {
    for child in &node.borrow().children {
        let mut child_node = child.borrow_mut();
        child_node.info.tick = child_node.info.tick.wrapping_add(offset);
        drop(child_node);
        offset_children(child, offset);
    }
}

/// Mirrors `node` across the field and swaps its sideways directions (`flipH`).
pub(crate) fn flip(node: &NoteRef, recursive: bool) {
    const PAIRS: [(Direction, Direction); 4] = [
        (Direction::Left, Direction::Right),
        (Direction::UpLeft, Direction::UpRight),
        (Direction::DownLeft, Direction::DownRight),
        (Direction::RotateLeft, Direction::RotateRight),
    ];
    let mut current = node.borrow_mut();
    let info = &mut current.info;
    info.x = FIELD_LANES - info.width - info.x;
    for (a, b) in PAIRS.map(|(a, b)| (i32::from(a.to_raw()), i32::from(b.to_raw()))) {
        if info.direction == a {
            info.direction = b;
        } else if info.direction == b {
            info.direction = a;
        }
    }
    drop(current);
    if recursive {
        for child in &node.borrow().children {
            flip(child, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tap(tick: i32, x: i32) -> NoteInfo {
        NoteInfo { kind: 1, x, width: 4, tick, ..NoteInfo::default() }
    }

    #[test]
    fn the_tree_turns_back_into_the_same_chart() {
        let mut chart = Chart::new_default();
        let mut hold = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(0), 2, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(480), 2, 4));
        chart.notes.push(hold);
        let session = Session::new(chart.clone(), History::default(), 0);
        assert_eq!(session.chart(), chart);
    }

    #[test]
    fn notes_need_valid_info_and_no_owner_to_be_appended() {
        let mut session = Session::new(Chart::new_default(), History::default(), 0);
        let fresh = session.new_note(NoteInfo::default());
        assert!(!session.append_note(&fresh));
        fresh.borrow_mut().info = tap(0, 0);
        assert!(session.append_note(&fresh));
        assert!(!session.append_note(&fresh));
        let air = session.new_note(NoteInfo { kind: 7, ..tap(0, 0) });
        assert!(!session.append_child(&air, &fresh), "already in the chart");
        assert!(session.append_child(&fresh, &air));
        assert!(!session.append_child(&air, &fresh), "would make a loop");
        assert!(session.contains_note(&air));
        assert!(session.delete_note(&air));
        assert!(!session.contains_note(&air));
        assert_eq!(session.chart().notes.len(), 1);
    }

    #[test]
    fn recordings_make_one_undo_step() {
        let mut session = Session::new(Chart::new_default(), History::default(), 0);
        session.begin_recording();
        session.begin_recording();
        let note = session.new_note(tap(0, 0));
        session.append_note(&note);
        assert!(session.commit_recording());
        assert!(!session.history.can_undo(), "only the outermost commit records");
        assert!(session.commit_recording());
        assert!(!session.commit_recording());
        assert!(session.history.can_undo());
        assert!(session.step(false));
        assert_eq!(session.chart().notes, []);
        assert!(!session.contains_note(&note), "undo leaves earlier handles detached");
    }

    #[test]
    fn discarding_puts_back_the_chart() {
        let mut session = Session::new(Chart::new_default(), History::default(), 0);
        session.begin_recording();
        let note = session.new_note(tap(0, 0));
        session.append_note(&note);
        session.offset_notes(10);
        assert!(session.discard_recording());
        let (chart, history, _) = session.finish(true);
        assert_eq!(chart, Chart::new_default());
        assert!(!history.can_undo());
    }

    #[test]
    fn changes_outside_a_recording_become_a_step() {
        let mut session = Session::new(Chart::new_default(), History::default(), 0);
        let note = session.new_note(tap(0, 0));
        session.append_note(&note);
        let (chart, mut history, _) = session.finish(true);
        assert_eq!(chart.notes.len(), 1);
        let mut chart = chart;
        assert!(history.undo(&mut chart));
        assert_eq!(chart.notes, []);
    }

    #[test]
    fn offset_notes_moves_notes_and_tick_events_but_not_beats() {
        let mut session = Session::new(Chart::new_default(), History::default(), 0);
        let note = session.new_note(tap(100, 0));
        let child = session.new_note(NoteInfo { kind: 7, ..tap(100, 0) });
        session.append_child(&note, &child);
        session.append_note(&note);
        session.offset_notes(20);
        let chart = session.chart();
        assert_eq!(chart.notes[0].tick, Tick(120));
        assert_eq!(chart.notes[0].children[0].tick, Tick(120));
        assert_eq!(chart.events.bpm_changes[0].tick, Tick(20));
        assert_eq!(chart.events.time_signatures[0].bar, 0);
    }

    #[test]
    fn flip_mirrors_lanes_and_directions() {
        let mut session = Session::new(Chart::new_default(), History::default(), 0);
        let note = session.new_note(NoteInfo { direction: 7, ..tap(0, 1) });
        let child = session.new_note(NoteInfo { direction: 5, kind: 7, ..tap(0, 1) });
        session.append_child(&note, &child);
        flip(&note, false);
        assert_eq!((note.borrow().info.x, note.borrow().info.direction), (11, 8));
        assert_eq!(child.borrow().info.direction, 5);
        flip(&note, true);
        assert_eq!((child.borrow().info.x, child.borrow().info.direction), (11, 6));
    }

    #[test]
    fn replace_with_copies_matching_ids_only() {
        let mut session = Session::new(Chart::new_default(), History::default(), 0);
        let note = session.new_note(tap(0, 0));
        let child = session.new_note(NoteInfo { kind: 7, ..tap(0, 0) });
        session.append_child(&note, &child);
        let copy = clone_note(&note);
        copy.borrow().children[0].borrow_mut().info.x = 5;
        copy.borrow_mut().info.x = 3;
        replace_with(&note, &copy, true);
        assert_eq!((note.borrow().info.x, child.borrow().info.x), (3, 5));
        let other = session.new_note(tap(0, 9));
        replace_with(&note, &other, false);
        assert_eq!(note.borrow().info.x, 3);
    }
}
