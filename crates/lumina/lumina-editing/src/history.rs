//! Undo and redo.
//!
//! Margrete records each edit as per-object before/after snapshots in an undo manager with a
//! nesting counter (`doc+0x190`). Edits that changed nothing record no step. This port records
//! each step as the run of root notes that changed, plus the events and properties when they
//! changed. Undo swaps that run back in, which restores the same state with far less code.
//!
//! The history also tells whether the document is modified. Margrete numbers each step it
//! commits (from 1, `FUN_1400f02d0`) and saving remembers the number of the step the chart is
//! at (`FUN_1400f0690`, 0 below the first). The document is modified when steps exist and the
//! current number differs from the saved one (`FUN_1400f0770`, after undo and redo).
//!
//! Margrete also has a flag that keeps the document modified until the next save
//! (`*(undo manager + 0x1c)`, read by `FUN_1400f0770` and cleared by `FUN_1400f0690`). Setting
//! or deleting a bookmark sets it instead of recording a step (`FUN_1400ca5b0`, `FUN_1400ca710`);
//! see [`History::mark_modified`]. The failure paths of Flip Horizontally (`0x1400ca6ce`,
//! `0x1400ca841`) and the unidentified command `FUN_1400d0090` set it too; the port has neither.
//!
//! Because bookmarks are outside the steps, undo and redo leave them as they are, also when a
//! step restores the other events. The same holds for reference images, which Margrete adds,
//! moves, resizes and deletes without a transaction and without setting the flag
//! (`FUN_1400df9f0` case `0x8111`, `FUN_1400ab540`, `FUN_1400ab6a0`, `FUN_1400ab7d0`).

// Rust guideline compliant 2026-10-09

use std::collections::VecDeque;
use std::mem;

use chunithm_charting::model::{Chart, ChartMetadata, Events, Note};

/// Undo steps Margrete keeps (`0x7ff`, set where the document creates its undo manager at
/// `0x1400d383c`). Recording one more drops the oldest.
pub const MAX_STEPS: usize = 2047;

/// Soft RAM cap on retained undo steps (always keeping at least the most recent step).
const MAX_HISTORY_BYTES: usize = 64 * 1024 * 1024;
/// Bytes counted for what the properties of a step hold on the heap; not measured.
const METADATA_HEAP_ESTIMATE: usize = 256;

/// Approximate heap footprint of a note subtree in bytes.
fn note_bytes(note: &Note) -> usize {
    let mut bytes = mem::size_of::<Note>() + note.children.capacity() * mem::size_of::<Note>();
    for child in &note.children {
        bytes += note_bytes(child);
    }
    bytes
}

/// Approximate heap footprint of a recorded [`Step`] in bytes.
fn step_bytes(step: &Step) -> usize {
    let mut bytes = mem::size_of::<Step>() + step.notes.capacity() * mem::size_of::<Note>();
    for note in &step.notes {
        bytes += note_bytes(note);
    }
    if let Some(events) = &step.events {
        bytes += events.breaking_markers.capacity() * mem::size_of::<i32>()
            + events.time_signatures.capacity() * mem::size_of::<chunithm_charting::model::TimeSignature>()
            + events.bpm_changes.capacity() * mem::size_of::<chunithm_charting::model::BpmChange>()
            + events.scroll_speeds.capacity() * mem::size_of::<chunithm_charting::model::ScrollSpeedChange>()
            + events.note_speeds.capacity() * mem::size_of::<chunithm_charting::model::NoteSpeedChange>();
    }
    if step.metadata.is_some() {
        bytes += mem::size_of::<ChartMetadata>() + METADATA_HEAP_ESTIMATE;
    }
    bytes
}

/// One recorded change, stored as what to put back to reverse it.
#[derive(Debug, Clone)]
struct Step {
    /// Commit number, from 1.
    id: u32,
    /// First root note index that differs.
    start: usize,
    /// Root notes to put at `start`.
    notes: Vec<Note>,
    /// Number of root notes at `start` that `notes` replaces.
    len: usize,
    /// Events to restore, when they changed.
    events: Option<Events>,
    /// Properties to restore, when they changed.
    metadata: Option<ChartMetadata>,
}

impl Step {
    /// Records how to turn `after` back into `before`; `None` when they are equal.
    fn between(id: u32, before: &Chart, after: &Chart) -> Option<Self> {
        let (old, new) = (&before.notes, &after.notes);
        let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
        let max_suffix = old.len().min(new.len()) - prefix;
        let suffix = old.iter().rev().zip(new.iter().rev()).take(max_suffix).take_while(|(a, b)| a == b).count();
        let step = Self {
            id,
            start: prefix,
            notes: old[prefix..old.len() - suffix].to_vec(),
            len: new.len() - prefix - suffix,
            events: (before.events != after.events).then(|| before.events.clone()),
            metadata: (before.metadata != after.metadata).then(|| before.metadata.clone()),
        };
        let changed = !step.notes.is_empty() || step.len > 0 || step.events.is_some() || step.metadata.is_some();
        changed.then_some(step)
    }

    /// Applies the step to `chart` and returns the step that reverses it.
    fn apply(self, chart: &mut Chart) -> Self {
        let inserted = self.notes.len();
        let replaced = chart.notes.splice(self.start..self.start + self.len, self.notes).collect();
        Self {
            id: self.id,
            start: self.start,
            notes: replaced,
            len: inserted,
            events: self.events.map(|mut events| {
                // Bookmarks and reference images are not part of any step; keep the chart's
                // current ones.
                mem::swap(&mut events.bookmarks, &mut chart.events.bookmarks);
                mem::swap(&mut events.reference_images, &mut chart.events.reference_images);
                mem::replace(&mut chart.events, events)
            }),
            metadata: self.metadata.map(|m| mem::replace(&mut chart.metadata, m)),
        }
    }
}

/// Undo and redo stacks.
///
/// # Examples
///
/// ```
/// use lumina_editing::History;
/// use chunithm_charting::model::Chart;
///
/// let mut chart = Chart::new_default();
/// let mut history = History::default();
/// assert!(history.record(&mut chart, |c| c.metadata.title = "Song".to_owned()));
/// assert!(!history.record(&mut chart, |_| {}));
/// assert!(history.is_modified());
/// assert!(history.undo(&mut chart));
/// assert_eq!(chart.metadata.title, "Untitled");
/// assert!(!history.is_modified());
/// ```
#[derive(Debug, Default)]
pub struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    /// Approximate retained heap bytes across `undo`.
    undo_bytes: usize,
    /// Steps committed so far, which is also the number of the last one.
    committed: u32,
    /// Number of the step the chart was at when it was saved.
    saved: u32,
    /// Keeps the chart modified until the next save, whatever the steps say.
    forced: bool,
    /// Monotonic counter bumped on every committed edit, undo, redo, or reset.
    generation: u64,
    /// Reusable pre-edit snapshot buffer for [`History::record`] to avoid reallocating the
    /// entire note forest on every edit.
    scratch: Option<Chart>,
}

impl Clone for History {
    fn clone(&self) -> Self {
        Self {
            undo: self.undo.clone(),
            redo: self.redo.clone(),
            undo_bytes: self.undo_bytes,
            committed: self.committed,
            saved: self.saved,
            forced: self.forced,
            generation: self.generation,
            scratch: None,
        }
    }
}

impl History {
    /// Applies `edit` to `chart` and records an undo step if the chart changed.
    ///
    /// Returns whether it changed. An edit that changes nothing records no step and keeps the
    /// redo stack, like Margrete's empty transactions.
    pub fn record(&mut self, chart: &mut Chart, edit: impl FnOnce(&mut Chart)) -> bool {
        let mut before = self.scratch.take().unwrap_or_default();
        before.clone_from(chart);
        edit(chart);
        let changed = self.commit(&before, chart);
        self.scratch = Some(before);
        changed
    }

    /// Records the change from `before` to `chart` as one undo step, if there is any.
    ///
    /// This is [`record`](Self::record) for an edit made in several calls, such as a drag: keep
    /// a copy of the chart from before the first of them and commit once after the last.
    /// Returns whether the chart changed.
    pub fn commit(&mut self, before: &Chart, chart: &Chart) -> bool {
        let Some(step) = Step::between(self.committed.wrapping_add(1), before, chart) else { return false };
        self.committed = step.id;
        self.undo_bytes += step_bytes(&step);
        self.undo.push_back(step);
        while self.undo.len() > MAX_STEPS || (self.undo.len() > 1 && self.undo_bytes > MAX_HISTORY_BYTES) {
            if let Some(evicted) = self.undo.pop_front() {
                self.undo_bytes = self.undo_bytes.saturating_sub(step_bytes(&evicted));
            }
        }
        self.redo.clear();
        self.generation = self.generation.wrapping_add(1);
        true
    }

    /// Reverts the last step; returns `false` when there is none.
    pub fn undo(&mut self, chart: &mut Chart) -> bool {
        let Some(step) = self.undo.pop_back() else { return false };
        self.undo_bytes = self.undo_bytes.saturating_sub(step_bytes(&step));
        self.redo.push(step.apply(chart));
        self.generation = self.generation.wrapping_add(1);
        true
    }

    /// Reapplies the last undone step; returns `false` when there is none.
    pub fn redo(&mut self, chart: &mut Chart) -> bool {
        let Some(step) = self.redo.pop() else { return false };
        let reversed = step.apply(chart);
        self.undo_bytes += step_bytes(&reversed);
        self.undo.push_back(reversed);
        self.generation = self.generation.wrapping_add(1);
        true
    }

    /// Monotonic revision counter bumped on every committed edit, undo, redo, or reset.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether Edit > Undo is enabled.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether Edit > Redo is enabled.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Whether the chart differs from its last saved state.
    ///
    /// The chart is modified after [`mark_modified`](Self::mark_modified) until the next save.
    /// Otherwise a history without undo or redo steps is never modified, whatever was saved:
    /// Margrete checks the step list before the numbers. A saved step that was trimmed away
    /// ([`MAX_STEPS`]) can no longer be reached, so the chart stays modified until saved again.
    #[must_use]
    pub fn is_modified(&self) -> bool {
        self.forced || (!self.undo.is_empty() || !self.redo.is_empty()) && self.current() != self.saved
    }

    /// Keeps the chart modified until the next save, for a change that records no step.
    ///
    /// Margrete does this when it sets or deletes a bookmark (`FUN_1400ca5b0`, `FUN_1400ca710`).
    ///
    /// # Examples
    ///
    /// ```
    /// use lumina_editing::History;
    ///
    /// let mut history = History::default();
    /// history.mark_modified();
    /// assert!(history.is_modified());
    /// assert!(!history.can_undo());
    /// history.mark_saved();
    /// assert!(!history.is_modified());
    /// ```
    pub fn mark_modified(&mut self) {
        self.forced = true;
        self.generation = self.generation.wrapping_add(1);
    }

    /// Remembers the current step as the saved state, as saving does.
    pub fn mark_saved(&mut self) {
        self.saved = self.current();
        self.forced = false;
    }

    /// Drops every step and the saved state, as when a chart is opened or created.
    pub fn clear(&mut self) {
        let next = self.generation.wrapping_add(1);
        *self = Self { generation: next, ..Self::default() };
    }

    /// Number of the step the chart is at; 0 below the first.
    fn current(&self) -> u32 {
        self.undo.back().map_or(0, |step| step.id)
    }
}
