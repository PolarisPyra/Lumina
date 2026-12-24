//! Repeat Selection and Linked Repeat (port only, no Margrete counterpart).
//!
//! Both repeat the measures the selection spans, from the start of the first selected note's
//! measure to the end of the last selected tick's measure, right after them. Mirrored repeats
//! flip every other copy, so the copies alternate.
//!
//! [`repeat`] copies the selected notes and leaves the result alone. [`link`] copies every note
//! that starts in those measures, replacing what the target measures held, and returns a
//! [`Link`]. [`sync`] then carries an edit of any one copy over to the others; run it inside the
//! same undo step as the edit.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Chart, Note, Tick};

use crate::selection::Selection;
use crate::transform::mirror;

/// Measures a repeat copies: the start tick and the length in ticks.
fn span(chart: &Chart, selection: &Selection) -> Option<(i32, i32)> {
    let mut ticks = Vec::new();
    for path in selection.notes() {
        if let Some(note) = path.get(&chart.notes) {
            note.walk(&mut |n| ticks.push(n.tick.0));
        }
    }
    let (first, last) = (*ticks.iter().min()?, *ticks.iter().max()?);
    let events = &chart.events;
    let start = events.bar_tick(events.bar_at(Tick(first))).0;
    let end = events.bar_tick(events.bar_at(Tick(last)) + 1).0;
    Some((start, end - start))
}

/// Root indices of the notes owning the selected ones, in chart order.
fn owners(selection: &Selection) -> Vec<usize> {
    let mut roots: Vec<usize> = selection.notes().filter_map(|p| p.0.first().copied()).collect();
    roots.sort_unstable();
    roots.dedup();
    roots
}

/// Moves a note and its attached notes by `delta` ticks.
fn shift(note: &mut Note, delta: i32) {
    note.tick = note.tick + delta;
    for child in &mut note.children {
        shift(child, delta);
    }
}

/// A fresh copy of `note`, moved by `delta` and mirrored when asked.
fn copy(note: &Note, delta: i32, mirrored: bool) -> Note {
    let mut note = note.clone();
    note.renew_ids();
    shift(&mut note, delta);
    if mirrored {
        mirror(&mut note);
    }
    note
}

/// Context-menu Repeat Selection: puts `count` copies of the selected notes after them.
///
/// With `mirrored`, odd copies are mirrored. Returns whether anything was added.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, repeat};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4));
/// let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
/// assert!(repeat::repeat(&mut chart, &selection, 2, true));
/// let placed: Vec<_> = chart.notes.iter().map(|n| (n.tick.0, n.x)).collect();
/// assert_eq!(placed, [(480, 0), (2400, 12), (4320, 0)]);
/// ```
pub fn repeat(chart: &mut Chart, selection: &Selection, count: u32, mirrored: bool) -> bool {
    let Some((_, length)) = span(chart, selection) else { return false };
    let notes: Vec<Note> = owners(selection).into_iter().filter_map(|i| chart.notes.get(i).cloned()).collect();
    for k in 1..=count {
        let offset = length * i32::try_from(k).unwrap_or(i32::MAX);
        let flip = mirrored && k % 2 == 1;
        chart.notes.extend(notes.iter().map(|n| copy(n, offset, flip)));
    }
    count > 0 && !notes.is_empty()
}

/// Copies of measures kept equal to each other.
#[derive(Debug, Clone)]
pub struct Link {
    /// First tick of the first copy.
    start: i32,
    /// Length of one copy in ticks.
    len: i32,
    /// Copies, the original included.
    count: i32,
    /// Whether odd copies are mirrored.
    mirrored: bool,
    /// Notes of one copy, as the first copy holds them, at ticks from its start.
    content: Vec<Note>,
}

impl Link {
    /// Ticks the copies cover, from the first tick to the end.
    #[must_use]
    pub fn range(&self) -> (i32, i32) {
        (self.start, self.start + self.len * self.count)
    }

    /// First tick of copy `k`.
    fn at(&self, k: i32) -> i32 {
        self.start + self.len * k
    }

    /// Whether copy `k` is mirrored.
    fn flipped(&self, k: i32) -> bool {
        self.mirrored && k % 2 == 1
    }

    /// Whether `note` starts in copy `k`.
    fn holds(&self, k: i32, note: &Note) -> bool {
        (self.at(k)..self.at(k + 1)).contains(&note.tick.0)
    }

    /// The notes of copy `k`, brought back to the first copy's ticks and orientation.
    fn region(&self, chart: &Chart, k: i32) -> Vec<Note> {
        let notes = chart.notes.iter().filter(|n| self.holds(k, n));
        notes.map(|n| copy(n, -self.len * k, self.flipped(k))).collect()
    }

    /// Replaces the notes of copy `k` with the link's content.
    fn write(&self, chart: &mut Chart, k: i32) {
        chart.notes.retain(|n| !self.holds(k, n));
        let flip = self.flipped(k);
        chart.notes.extend(self.content.iter().map(|n| copy(n, self.len * k, flip)));
    }
}

/// Whether two lists hold the same notes in any order, ignoring ids.
fn same(a: &[Note], b: &[Note]) -> bool {
    let mut used = vec![false; b.len()];
    a.len() == b.len()
        && a.iter().all(|n| {
            let found = b.iter().enumerate().position(|(i, m)| !used[i] && m == n);
            found.inspect(|&i| used[i] = true).is_some()
        })
}

/// Context-menu Linked Repeat: makes `count` linked copies of the measures the selection spans.
///
/// The target measures lose the notes they held. Returns `None` when nothing is selected.
///
/// # Examples
///
/// ```
/// use lumina_editing::{NotePath, Object, Selection, repeat};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4));
/// let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
/// let mut links = vec![repeat::link(&mut chart, &selection, 1, false).unwrap()];
/// chart.notes[1].x = 8;
/// repeat::sync(&mut links, &mut chart);
/// assert_eq!(chart.notes.iter().map(|n| n.x).collect::<Vec<_>>(), [8, 8]);
/// ```
pub fn link(chart: &mut Chart, selection: &Selection, count: u32, mirrored: bool) -> Option<Link> {
    let (start, length) = span(chart, selection)?;
    let mut link = Link { start, len: length, count: 1, mirrored, content: Vec::new() };
    link.content = link.region(chart, 0);
    link.count = i32::try_from(count).ok()?.checked_add(1)?;
    for k in 1..link.count {
        link.write(chart, k);
    }
    Some(link)
}

/// Carries an edit of one linked copy over to the others.
///
/// The first copy that no longer matches its link becomes the content; every other copy that
/// differs from it is rewritten. Copies already equal keep their notes, and their ids. Returns
/// whether any note changed.
pub fn sync(links: &mut [Link], chart: &mut Chart) -> bool {
    let mut changed = false;
    for link in links {
        let regions: Vec<Vec<Note>> = (0..link.count).map(|k| link.region(chart, k)).collect();
        let Some(edited) = regions.iter().position(|r| !same(r, &link.content)) else { continue };
        link.content.clone_from(&regions[edited]);
        for (k, region) in (0..link.count).zip(&regions) {
            if !same(region, &link.content) {
                link.write(chart, k);
                changed = true;
            }
        }
    }
    changed
}

/// Keeps the links whose copies all agree, as after an undo or redo, and drops the others.
///
/// An undo can take a copy back to what its measures held before the link, and [`sync`] would
/// then carry that over to every copy.
pub fn settle(links: &mut Vec<Link>, chart: &Chart) {
    links.retain_mut(|link| {
        let first = link.region(chart, 0);
        let agree = (1..link.count).all(|k| same(&link.region(chart, k), &first));
        link.content = first;
        agree
    });
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::{LongAttribute, NoteKind};

    use super::*;
    use crate::selection::{NotePath, Object};

    fn tap(tick: i32, x: i32) -> Note {
        Note::new(NoteKind::Tap, LongAttribute::None, Tick(tick), x, 2)
    }

    fn all(chart: &Chart) -> Selection {
        (0..chart.notes.len()).map(|i| Object::Note(NotePath::root(i))).collect()
    }

    fn placed(chart: &Chart) -> Vec<(i32, i32)> {
        let mut v: Vec<_> = chart.notes.iter().map(|n| (n.tick.0, n.x)).collect();
        v.sort_unstable();
        v
    }

    #[test]
    fn repeat_spans_whole_measures_and_keeps_long_notes_together() {
        let mut chart = Chart::new_default();
        let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(1800), 4, 2);
        hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(2400), 4, 2));
        chart.notes.push(hold);
        let selection = all(&chart);
        assert!(repeat(&mut chart, &selection, 1, false));
        // The hold ends in the second measure, so one copy is two measures long.
        assert_eq!(chart.notes[1].tick, Tick(1800 + 3840));
        assert_eq!(chart.notes[1].children[0].tick, Tick(2400 + 3840));
        assert_ne!(chart.notes[1].id, chart.notes[0].id);
    }

    #[test]
    fn linked_copies_follow_an_edit_of_any_copy() {
        let mut chart = Chart::new_default();
        chart.notes.extend([tap(0, 0), tap(480, 2), tap(2000, 14)]);
        let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
        let mut links = vec![link(&mut chart, &selection, 2, true).unwrap()];
        // The note at 2000 sat in the second measure and was replaced.
        assert_eq!(placed(&chart), [(0, 0), (480, 2), (1920, 14), (2400, 12), (3840, 0), (4320, 2)]);
        let kept = chart.notes.iter().find(|n| n.tick == Tick(1920)).unwrap().id;

        // Edit the mirrored copy: move its note at 2400 one lane left.
        let i = chart.notes.iter().position(|n| n.tick == Tick(2400)).unwrap();
        chart.notes[i].x = 11;
        assert!(sync(&mut links, &mut chart));
        assert_eq!(placed(&chart), [(0, 0), (480, 3), (1920, 14), (2400, 11), (3840, 0), (4320, 3)]);
        assert!(chart.notes.iter().any(|n| n.id == kept), "the edited copy keeps its notes");
        assert!(!sync(&mut links, &mut chart));
    }

    #[test]
    fn settle_drops_a_link_an_undo_took_apart() {
        let mut chart = Chart::new_default();
        chart.notes.push(tap(0, 0));
        let before = chart.clone();
        let selection = all(&chart);
        let mut links = vec![link(&mut chart, &selection, 1, false).unwrap()];
        settle(&mut links, &chart);
        assert_eq!(links.len(), 1);
        settle(&mut links, &before);
        assert!(links.is_empty());
    }

    #[test]
    fn notes_compare_as_a_multiset() {
        assert!(same(&[tap(0, 1), tap(0, 2)], &[tap(0, 2), tap(0, 1)]));
        assert!(!same(&[tap(0, 1), tap(0, 1)], &[tap(0, 1), tap(0, 2)]));
    }
}
