//! Copy and paste as `MGCF0` text.
//!
//! Margrete puts the copied objects on the clipboard as `MGCF0` text under its own format name
//! `Margrete.ChuniChart.mgxc` (`FUN_1400ced10`). This module builds and parses that text; the
//! application puts it on the system clipboard.

// Rust guideline compliant 2026-10-09

use chunithm_charting::FormatError;
use umiguri_charting::mgcf;
use chunithm_charting::model::{Chart, Note, Tick};

use crate::selection::{Object, Selection};

/// Clipboard format name Margrete registers for the copied text.
pub const FORMAT_NAME: &str = "Margrete.ChuniChart.mgxc";

/// Builds the clipboard text for Edit > Copy.
///
/// Copies each selected root note with all its attached notes, and the selected BPM, TIL and
/// SPDMOD events. Selected attached notes and time signatures are skipped. Positions are
/// shifted so that the earlier of the first selected object and `cursor` is at tick 0, which
/// keeps the gap between the cursor and a selection above it. Margrete passes the cursor
/// unless the selection was last built by Ctrl-click, and `None` then (`FUN_1400df1c0`).
/// Returns `None` when nothing is selected, in which case Margrete leaves the clipboard alone.
///
/// # Examples
///
/// ```
/// use lumina_editing::{Object, NotePath, Selection, clipboard};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(960), 4, 4));
/// let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
/// let text = clipboard::copy(&chart, &selection, None).unwrap();
/// assert!(text.ends_with("t\tN\tN\tN\t0\t4\t4\t0.00000\t0\t0\t0\n"));
/// let text = clipboard::copy(&chart, &selection, Some(Tick(480))).unwrap();
/// assert!(text.ends_with("t\tN\tN\tN\t480\t4\t4\t0.00000\t0\t0\t0\n"));
/// ```
#[must_use]
pub fn copy(chart: &Chart, selection: &Selection, cursor: Option<Tick>) -> Option<String> {
    let first = selection.min_tick(chart)?;
    let origin = cursor.map_or(first, |c| first.min(c.0));
    let events = &chart.events;
    let mut clip = Chart::default();
    for object in selection.iter() {
        match object {
            Object::Note(path) if path.is_root() => clip.notes.extend(path.get(&chart.notes).cloned()),
            Object::Note(_) | Object::TimeSignature(_) => {}
            Object::Bpm(i) => clip.events.bpm_changes.extend(events.bpm_changes.get(*i).copied()),
            Object::ScrollSpeed(i) => clip.events.scroll_speeds.extend(events.scroll_speeds.get(*i).copied()),
            Object::NoteSpeed(i) => clip.events.note_speeds.extend(events.note_speeds.get(*i).copied()),
        }
    }
    shift(&mut clip, -origin);
    Some(mgcf::write(&clip))
}

/// Parses clipboard text into the chart it describes, with positions relative to the paste point.
///
/// # Errors
///
/// Returns an error when the text is not a readable `MGCF0` chart.
pub fn parse(text: &str) -> Result<Chart, FormatError> {
    mgcf::read(text)
}

/// Moves every note and every BPM, TIL and SPDMOD event by `delta` ticks (`FUN_140048200`).
pub(crate) fn shift(chart: &mut Chart, delta: i32) {
    fn note(n: &mut Note, delta: i32) {
        n.tick = n.tick + delta;
        for child in &mut n.children {
            note(child, delta);
        }
    }
    for n in &mut chart.notes {
        note(n, delta);
    }
    let events = &mut chart.events;
    let ticks = events
        .bpm_changes
        .iter_mut()
        .map(|e| &mut e.tick)
        .chain(events.scroll_speeds.iter_mut().map(|e| &mut e.tick))
        .chain(events.note_speeds.iter_mut().map(|e| &mut e.tick));
    for tick in ticks {
        *tick = *tick + delta;
    }
}
