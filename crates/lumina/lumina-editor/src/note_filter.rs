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

use chunithm_fumen::model::NoteKind;
use crate::command_id;

/// Number of flags: slot 0 for ALL, the note kind bytes 1 to 12, and slot 13 for the events.
const SLOTS: usize = 14;
/// Slot of the ALL row.
const ALL: usize = 0;
/// Slot of the Events row (`DAT_1404067b5`).
const EVENTS: usize = 13;
/// Slots of the note rows: the kind byte of their notes.
mod slot {
    pub const TAP: usize = 1;
    pub const EX_TAP: usize = 2;
    pub const FLICK: usize = 3;
    pub const DAMAGE: usize = 4;
    pub const HOLD: usize = 5;
    pub const SLIDE: usize = 6;
    pub const AIR: usize = 7;
    pub const AIR_HOLD: usize = 8;
    pub const AIR_SLIDE: usize = 9;
    pub const AIR_CRUSH: usize = 10;
    pub const CLICK: usize = 11;
}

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
    Row {
        slot: ALL,
        label: "ALL",
        image: None,
    },
    Row {
        slot: slot::TAP,
        label: "TAP",
        image: Some(command_id::NOTE_TAP),
    },
    Row {
        slot: slot::EX_TAP,
        label: "ExTAP",
        image: Some(command_id::NOTE_EX_TAP),
    },
    Row {
        slot: slot::FLICK,
        label: "FLICK",
        image: Some(command_id::NOTE_FLICK),
    },
    Row {
        slot: slot::SLIDE,
        label: "SLIDE",
        image: Some(command_id::NOTE_SLIDE_CONTROL),
    },
    Row {
        slot: slot::HOLD,
        label: "HOLD",
        image: Some(command_id::NOTE_HOLD),
    },
    Row {
        slot: slot::AIR,
        label: "AIR",
        image: Some(command_id::NOTE_AIR_UP),
    },
    Row {
        slot: slot::AIR_HOLD,
        label: "AIR-HOLD",
        image: Some(command_id::NOTE_AIR_HOLD),
    },
    Row {
        slot: slot::AIR_SLIDE,
        label: "AIR-SLIDE",
        image: Some(command_id::NOTE_AIR_SLIDE_STEP),
    },
    Row {
        slot: slot::AIR_CRUSH,
        label: "AIR-CRUSH / AIR-TRACE",
        image: Some(command_id::NOTE_AIR_CRUSH_INTERVAL),
    },
    Row {
        slot: slot::DAMAGE,
        label: "DAMAGE",
        image: Some(command_id::NOTE_DAMAGE),
    },
    Row {
        slot: slot::CLICK,
        label: "CLICK",
        image: Some(command_id::NOTE_CLICK),
    },
    Row {
        slot: EVENTS,
        label: "Events",
        image: Some(command_id::EVENTS_IMAGE),
    },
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
        let slot = match kind {
            NoteKind::HeavenHold => slot::HOLD,
            NoteKind::AirString => slot::AIR_CRUSH,
            _ => usize::from(kind.to_raw().unsigned_abs()),
        };
        self.0.get(slot).copied().unwrap_or(true)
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

    #[test]
    fn chunithm_heaven_hold_and_air_string_map_without_panicking() {
        let mut filter = NoteFilter::default();
        assert!(filter.shows(NoteKind::HeavenHold));
        assert!(filter.shows(NoteKind::AirString));
        filter.click(row("HOLD"));
        assert!(!filter.shows(NoteKind::HeavenHold));
        assert!(filter.shows(NoteKind::AirString));
        filter.click(row("AIR-CRUSH / AIR-TRACE"));
        assert!(!filter.shows(NoteKind::AirString));
    }
}
