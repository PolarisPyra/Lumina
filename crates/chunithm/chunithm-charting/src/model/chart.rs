//! A complete chart document.

// Rust guideline compliant 2026-10-09

use crate::model::event::{BpmChange, Events, ScrollSpeedChange, TimeSignature};
use crate::model::id::ObjectId;
use crate::model::metadata::{ChartMetadata, DEFAULT_BPM, EX_VERSION_NEXT, UNTITLED_TITLE};
use crate::model::note::Note;
use crate::model::time::Tick;

/// A chart: properties, events and the note forest.
#[derive(Debug, Default, PartialEq)]
pub struct Chart {
    /// Chart properties.
    pub metadata: ChartMetadata,
    /// Timing and editor events.
    pub events: Events,
    /// Top-level notes; attached notes are in `Note::children`.
    pub notes: Vec<Note>,
}

impl Clone for Chart {
    fn clone(&self) -> Self {
        Self { metadata: self.metadata.clone(), events: self.events.clone(), notes: self.notes.clone() }
    }

    fn clone_from(&mut self, source: &Self) {
        self.metadata.clone_from(&source.metadata);
        self.events.clone_from(&source.events);
        self.notes.clone_from(&source.notes);
    }
}

impl Chart {
    /// Creates the chart that File > New produces, apart from its song id and designer.
    ///
    /// Like `FUN_1400c3680`, it is titled "Untitled", in the UMIGURI NEXT format, with a 4/4
    /// time signature, 120 BPM and a scroll speed of 1 on the main timeline, all at the start.
    /// Margrete also sets the song id to a new GUID ([`SONG_ID_PREFIX`]) and the designer to
    /// the default from the preferences; that is up to the caller.
    #[must_use]
    pub fn new_default() -> Self {
        let metadata = ChartMetadata { title: UNTITLED_TITLE.to_owned(), ex_version: EX_VERSION_NEXT, ..ChartMetadata::default() };
        let mut chart = Self { metadata, ..Self::default() };
        chart.events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 });
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: DEFAULT_BPM });
        let timeline = chart.metadata.main_timeline;
        chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline, tick: Tick(0), speed: 1.0 });
        chart
    }

    /// Number of note records including attached notes.
    #[must_use]
    pub fn record_count(&self) -> usize {
        let mut n = 0;
        for note in &self.notes {
            note.walk(&mut |_| n += 1);
        }
        n
    }
}
