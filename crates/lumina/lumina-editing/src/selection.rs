//! Selected chart objects.

// Rust guideline compliant 2026-10-09

use std::collections::{HashMap, HashSet};

use chunithm_charting::model::{BpmChange, Chart, Note, NoteSpeedChange, ObjectId, ScrollSpeedChange, TimeSignature};

/// Location of a note in the note forest: a root index, then child indices.
///
/// Paths are only valid for the chart they were taken from. Margrete selects objects by pointer,
/// so its selection survives edits; here, clear the selection after an edit that adds, removes
/// or moves notes (delete, paste, merge, split and convert), or carry it over with
/// [`Selection::follow`]. `commands::move_selection` returns the selection that names the moved
/// objects.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NotePath(pub Vec<usize>);

impl NotePath {
    /// Path of root note `index`.
    #[must_use]
    pub fn root(index: usize) -> Self {
        Self(vec![index])
    }

    /// Path of child `index` of this note.
    #[must_use]
    pub fn child(&self, index: usize) -> Self {
        let mut path = self.0.clone();
        path.push(index);
        Self(path)
    }

    /// Whether this path names a root note.
    #[must_use]
    pub fn is_root(&self) -> bool {
        self.0.len() == 1
    }

    /// Looks the note up in `notes`.
    #[must_use]
    pub fn get<'a>(&self, notes: &'a [Note]) -> Option<&'a Note> {
        let (first, rest) = self.0.split_first()?;
        rest.iter().try_fold(notes.get(*first)?, |note, i| note.children.get(*i))
    }

    /// Looks the note up in `notes` for editing.
    #[must_use]
    pub fn get_mut<'a>(&self, notes: &'a mut [Note]) -> Option<&'a mut Note> {
        let (first, rest) = self.0.split_first()?;
        rest.iter().try_fold(notes.get_mut(*first)?, |note, i| note.children.get_mut(*i))
    }
}

/// A selectable chart object.
///
/// Events are named by their index in the matching `Events` list. Margrete also lets the user
/// select time signatures; Copy skips them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Object {
    /// A note, root or attached.
    Note(NotePath),
    /// A BPM change.
    Bpm(usize),
    /// A scroll-speed (TIL) change.
    ScrollSpeed(usize),
    /// A note-speed (SPDMOD) change.
    NoteSpeed(usize),
    /// A time signature.
    TimeSignature(usize),
}

/// A selected object that an edit took out of the chart, as it was then.
///
/// Margrete's selection keeps a `shared_ptr` to a deleted object, so the view goes on drawing
/// its highlight where the object last was, and an undo that puts the object back makes it a
/// selected object again. See [`Selection::follow`].
#[derive(Debug, Clone, PartialEq)]
pub enum Detached {
    /// A note, without its children.
    Note(Note),
    /// A BPM change.
    Bpm(BpmChange),
    /// A scroll-speed (TIL) change.
    ScrollSpeed(ScrollSpeedChange),
    /// A note-speed (SPDMOD) change.
    NoteSpeed(NoteSpeedChange),
    /// A time signature.
    TimeSignature(TimeSignature),
}

impl Detached {
    /// Takes `object` out of `chart` as it is now, or `None` when it is not there.
    fn of(chart: &Chart, object: &Object) -> Option<Self> {
        let events = &chart.events;
        Some(match object {
            Object::Note(path) => {
                let note = path.get(&chart.notes)?;
                Self::Note(Note { children: Vec::new(), ..note.clone() })
            }
            Object::Bpm(i) => Self::Bpm(*events.bpm_changes.get(*i)?),
            Object::ScrollSpeed(i) => Self::ScrollSpeed(*events.scroll_speeds.get(*i)?),
            Object::NoteSpeed(i) => Self::NoteSpeed(*events.note_speeds.get(*i)?),
            Object::TimeSignature(i) => Self::TimeSignature(*events.time_signatures.get(*i)?),
        })
    }

    /// Which object this was.
    #[must_use]
    pub fn id(&self) -> ObjectId {
        match self {
            Self::Note(note) => note.id,
            Self::Bpm(e) => e.id,
            Self::ScrollSpeed(e) => e.id,
            Self::NoteSpeed(e) => e.id,
            Self::TimeSignature(e) => e.id,
        }
    }
}

/// The objects selected in the chart view, in selection order and without duplicates.
///
/// Besides the objects in the chart it may hold [`Detached`] ones, which are only drawn: the
/// commands, like [`Selection::is_empty`] and [`Selection::iter`], leave them out.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    objects: Vec<Object>,
    /// Shadow set for $O(1)$ membership checks during `insert`, `contains`, and `follow`.
    set: HashSet<Object>,
    detached: Vec<Detached>,
}

impl PartialEq for Selection {
    fn eq(&self, other: &Self) -> bool {
        self.objects == other.objects && self.detached == other.detached
    }
}

impl Selection {
    /// Adds `object` unless it is already selected.
    pub fn insert(&mut self, object: Object) {
        if self.set.insert(object.clone()) {
            self.objects.push(object);
        }
    }

    /// Deselects `object`; the others keep their order.
    pub fn remove(&mut self, object: &Object) {
        if self.set.remove(object) {
            self.objects.retain(|o| o != object);
        }
    }

    /// Whether `object` is selected.
    #[must_use]
    pub fn contains(&self, object: &Object) -> bool {
        self.set.contains(object)
    }

    /// Deselects everything (Edit > Unselect).
    pub fn clear(&mut self) {
        self.objects.clear();
        self.set.clear();
        self.detached.clear();
    }

    /// Whether no object in the chart is selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    /// Selected objects in selection order.
    pub fn iter(&self) -> impl Iterator<Item = &Object> {
        self.objects.iter()
    }

    /// Paths of the selected notes, in selection order.
    pub fn notes(&self) -> impl Iterator<Item = &NotePath> {
        self.objects.iter().filter_map(|o| match o {
            Object::Note(path) => Some(path),
            _ => None,
        })
    }

    /// Paths of the selected root notes; most commands act only on these.
    pub fn roots(&self) -> impl Iterator<Item = &NotePath> {
        self.notes().filter(|p| p.is_root())
    }

    /// Moves the selected events past each inserted event of the same kind.
    ///
    /// `inserted` lists events in the order they went in, each with the index it took then,
    /// as [`commands::paste`](crate::commands::paste) returns them. Notes are unaffected.
    pub fn shift_for_inserted(&mut self, inserted: &[Object]) {
        if inserted.is_empty() {
            return;
        }
        let mut changed = false;
        for new in inserted {
            for object in &mut self.objects {
                match (object, new) {
                    (Object::Bpm(i), Object::Bpm(at))
                    | (Object::ScrollSpeed(i), Object::ScrollSpeed(at))
                    | (Object::NoteSpeed(i), Object::NoteSpeed(at))
                    | (Object::TimeSignature(i), Object::TimeSignature(at))
                        if *i >= *at =>
                    {
                        *i += 1;
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
        if changed {
            self.set.clear();
            self.set.extend(self.objects.iter().cloned());
        }
    }

    /// Selected objects that are no longer in the chart, as they were when they left it.
    pub fn detached(&self) -> impl Iterator<Item = &Detached> {
        self.detached.iter()
    }

    /// Carries the selection from `before` over to `after`, a later state of the same chart,
    /// by object identity, as Margrete's pointers do.
    ///
    /// An object still in the chart stays selected wherever it is now, with whatever an edit
    /// did to it. An object no longer there becomes [`Detached`], as it was in `before`; a
    /// detached object that is back, as after an undo, is selected again.
    pub fn follow(&mut self, before: &Chart, after: &Chart) {
        if self.objects.is_empty() && self.detached.is_empty() {
            return;
        }
        // Only index IDs that are actually selected or detached — avoids allocating NotePaths for
        // the entire chart when only a few notes are selected.
        let mut wanted = HashSet::with_capacity(self.objects.len() + self.detached.len());
        let mut active_ids = Vec::with_capacity(self.objects.len());
        for object in &self.objects {
            if let Some(id) = object_id_in(before, object) {
                wanted.insert(id);
                active_ids.push(Some(id));
            } else {
                active_ids.push(None);
            }
        }
        for was in &self.detached {
            wanted.insert(was.id());
        }
        let now = index_wanted(after, &wanted);
        let mut kept = Self::default();
        kept.objects.reserve(self.objects.len());
        kept.set.reserve(self.objects.len());
        for (object, id_option) in self.objects.iter().zip(active_ids) {
            let Some(id) = id_option else { continue };
            match now.get(&id) {
                Some(new_object) => kept.insert(new_object.clone()),
                None => {
                    if let Some(was) = Detached::of(before, object) {
                        kept.detached.push(was);
                    }
                }
            }
        }
        for was in self.detached.drain(..) {
            match now.get(&was.id()) {
                Some(new_object) => kept.insert(new_object.clone()),
                None => kept.detached.push(was),
            }
        }
        *self = kept;
    }

    /// Smallest tick among the selected objects that still exist in `chart`.
    ///
    /// Copy shifts pasted objects by this amount, and the time transforms pivot on it
    /// (`FUN_140010320`). A time signature counts at the tick its bar starts.
    #[must_use]
    pub fn min_tick(&self, chart: &Chart) -> Option<i32> {
        self.ticks(chart).min()
    }

    /// Largest tick among the selected objects that still exist in `chart`.
    #[must_use]
    pub fn max_tick(&self, chart: &Chart) -> Option<i32> {
        self.ticks(chart).max()
    }

    fn ticks<'a>(&'a self, chart: &'a Chart) -> impl Iterator<Item = i32> + 'a {
        let events = &chart.events;
        self.objects.iter().filter_map(move |o| match o {
            Object::Note(path) => path.get(&chart.notes).map(|n| n.tick.0),
            Object::Bpm(i) => events.bpm_changes.get(*i).map(|e| e.tick.0),
            Object::ScrollSpeed(i) => events.scroll_speeds.get(*i).map(|e| e.tick.0),
            Object::NoteSpeed(i) => events.note_speeds.get(*i).map(|e| e.tick.0),
            Object::TimeSignature(i) => events.time_signatures.get(*i).map(|time_signature| events.bar_tick(time_signature.bar).0),
        })
    }
}

/// Returns the `ObjectId` of `object` in `chart`, or `None` if it is no longer present.
fn object_id_in(chart: &Chart, object: &Object) -> Option<ObjectId> {
    let events = &chart.events;
    Some(match object {
        Object::Note(path) => path.get(&chart.notes)?.id,
        Object::Bpm(i) => events.bpm_changes.get(*i)?.id,
        Object::ScrollSpeed(i) => events.scroll_speeds.get(*i)?.id,
        Object::NoteSpeed(i) => events.note_speeds.get(*i)?.id,
        Object::TimeSignature(i) => events.time_signatures.get(*i)?.id,
    })
}

/// Room reserved for the indices of a note's path while walking the note tree.
const PATH_CAPACITY: usize = 4;

/// Where each object of `chart` is, restricted to `wanted` IDs when non-empty.
fn index_wanted(chart: &Chart, wanted: &HashSet<ObjectId>) -> HashMap<ObjectId, Object> {
    fn walk(notes: &[Note], path: &mut Vec<usize>, wanted: &HashSet<ObjectId>, found: &mut HashMap<ObjectId, Object>) {
        for (i, note) in notes.iter().enumerate() {
            path.push(i);
            if wanted.contains(&note.id) {
                found.insert(note.id, Object::Note(NotePath(path.clone())));
            }
            if !note.children.is_empty() {
                walk(&note.children, path, wanted, found);
            }
            path.pop();
        }
    }
    let mut found = HashMap::with_capacity(wanted.len());
    let mut path = Vec::with_capacity(PATH_CAPACITY);
    walk(&chart.notes, &mut path, wanted, &mut found);
    let events = &chart.events;
    for (i, e) in events.bpm_changes.iter().enumerate() {
        if wanted.contains(&e.id) {
            found.insert(e.id, Object::Bpm(i));
        }
    }
    for (i, e) in events.scroll_speeds.iter().enumerate() {
        if wanted.contains(&e.id) {
            found.insert(e.id, Object::ScrollSpeed(i));
        }
    }
    for (i, e) in events.note_speeds.iter().enumerate() {
        if wanted.contains(&e.id) {
            found.insert(e.id, Object::NoteSpeed(i));
        }
    }
    for (i, e) in events.time_signatures.iter().enumerate() {
        if wanted.contains(&e.id) {
            found.insert(e.id, Object::TimeSignature(i));
        }
    }
    found
}

impl FromIterator<Object> for Selection {
    fn from_iter<I: IntoIterator<Item = Object>>(iter: I) -> Self {
        let mut selection = Self::default();
        selection.extend(iter);
        selection
    }
}

impl Extend<Object> for Selection {
    fn extend<I: IntoIterator<Item = Object>>(&mut self, iter: I) {
        for object in iter {
            self.insert(object);
        }
    }
}
