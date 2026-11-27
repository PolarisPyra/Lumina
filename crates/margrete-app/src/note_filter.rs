//! The Visible Notes filter: which note kinds the chart view lets the user reach.
//!
//! Margrete keeps one flag per note kind in the global byte array `DAT_1404067a8`, indexed
//! by the note's kind byte, with slot 0 for the ALL row and slot 13 (`DAT_1404067b5`) for
//! the events. The program's constructor (`FUN_1400bcd00`) sets every flag, and they are not
//! saved. The Visible Notes pane (`CPaneNoteFilter`) shows them as the rows of
//! `DAT_1403f26e0`.
//!
//! A note of a hidden kind is drawn dimmed, like the notes of the other timelines, and the
//! hit test, the region selection and Select All pass over it.

// Rust guideline compliant 2026-10-09

use margrete_model::NoteKind;

/// Number of flags: slot 0 for ALL, the note kind bytes 1 to 12, and slot 13 for the events.
const SLOTS: usize = 14;
/// Slot of the ALL row.
const ALL: usize = 0;
/// Slot of the Events row (`DAT_1404067b5`).
const EVENTS: usize = 13;

/// One row of the Visible Notes list (`DAT_1403f26e0`, 24 bytes a row).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    /// Slot of the filter the row's check stands for.
    slot: usize,
    /// Text of the row.
    pub label: &'static str,
    /// Command whose toolbar image the row shows; the ALL row has none (`-1`).
    pub image: Option<u16>,
}

/// The rows of the Visible Notes list, top to bottom.
pub const ROWS: [Row; 13] = [
    Row { slot: ALL, label: "ALL", image: None },
    Row { slot: 1, label: "TAP", image: Some(32793) },
    Row { slot: 2, label: "ExTAP", image: Some(32794) },
    Row { slot: 3, label: "FLICK", image: Some(32795) },
    Row { slot: 6, label: "SLIDE", image: Some(32797) },
    Row { slot: 5, label: "HOLD", image: Some(32796) },
    Row { slot: 7, label: "AIR", image: Some(32799) },
    Row { slot: 8, label: "AIR-HOLD", image: Some(32806) },
    Row { slot: 9, label: "AIR-SLIDE", image: Some(32807) },
    Row { slot: 10, label: "AIR-CRUSH / AIR-TRACE", image: Some(32809) },
    Row { slot: 4, label: "DAMAGE", image: Some(32811) },
    Row { slot: 11, label: "CLICK", image: Some(33028) },
    Row { slot: EVENTS, label: "Events", image: Some(33047) },
];

/// The flags of the Visible Notes filter, all set at start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteFilter([bool; SLOTS]);

impl Default for NoteFilter {
    fn default() -> Self {
        Self([true; SLOTS])
    }
}

impl NoteFilter {
    /// Whether notes of `kind` are shown.
    pub fn shows(&self, kind: NoteKind) -> bool {
        // Every kind byte is from 1 to 13, a slot of the array.
        self.0[usize::from(kind.to_raw().unsigned_abs())]
    }

    /// Whether the events row is checked in the Visible Notes pane.
    #[cfg(test)]
    pub fn events(&self) -> bool {
        self.0[EVENTS]
    }

    /// Whether the row at `row` of [`ROWS`] is checked.
    pub fn is_checked(&self, row: usize) -> bool {
        self.0[ROWS[row].slot]
    }

    /// A click or a double click on the row at `row` of [`ROWS`] (`FUN_1400b1bc0`).
    ///
    /// The ALL row sets every row to the opposite of its own check. Another row toggles its
    /// own check, and unchecks ALL when it was checked before.
    pub fn click(&mut self, row: usize) {
        let checked = !self.is_checked(row);
        if row == 0 {
            for other in &ROWS {
                self.0[other.slot] = checked;
            }
        } else {
            if !checked {
                self.0[ALL] = false;
            }
            self.0[ROWS[row].slot] = checked;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(label: &str) -> usize {
        ROWS.iter().position(|row| row.label == label).unwrap()
    }

    #[test]
    fn everything_is_shown_at_start() {
        let filter = NoteFilter::default();
        assert!((0..ROWS.len()).all(|row| filter.is_checked(row)));
        assert!(filter.shows(NoteKind::AirCrush) && filter.events());
    }

    #[test]
    fn a_row_toggles_its_kind_and_clears_all() {
        let mut filter = NoteFilter::default();
        filter.click(row("SLIDE"));
        assert!(!filter.shows(NoteKind::Slide));
        assert!(filter.shows(NoteKind::Hold));
        assert!(!filter.is_checked(0));
        filter.click(row("SLIDE"));
        assert!(filter.shows(NoteKind::Slide));
        // Checking every row again leaves ALL unchecked, as in Margrete.
        assert!(!filter.is_checked(0));
    }

    #[test]
    fn all_sets_every_row_to_its_own_new_check() {
        let mut filter = NoteFilter::default();
        filter.click(0);
        assert!((0..ROWS.len()).all(|row| !filter.is_checked(row)));
        assert!(!filter.events() && !filter.shows(NoteKind::Tap));
        filter.click(row("TAP"));
        assert!(filter.shows(NoteKind::Tap) && !filter.is_checked(0));
        filter.click(0);
        assert!((0..ROWS.len()).all(|row| filter.is_checked(row)));
    }

    #[test]
    fn rows_map_to_the_kind_bytes() {
        let mut filter = NoteFilter::default();
        filter.click(row("DAMAGE"));
        filter.click(row("Events"));
        assert!(!filter.shows(NoteKind::Damage) && !filter.events());
        assert!(filter.shows(NoteKind::Flick) && filter.shows(NoteKind::Click));
    }
}
