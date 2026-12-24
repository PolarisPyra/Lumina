//! Chart domain types.
//!
//! A [`Chart`] holds the chart properties ([`ChartMetadata`]), timing events ([`Events`]) and the
//! note forest ([`Note`]). Positions are in [`Tick`]s, 480 per beat. The types mirror what the
//! `.mgxc` format stores so that files round-trip without loss.

// Rust guideline compliant 2026-10-09

mod chart;
mod event;
mod id;
mod metadata;
mod note;
mod path;
mod time;

pub use chart::Chart;
pub use event::{Bookmark, BpmChange, Events, NoteSpeedChange, ReferenceImage, ScrollSpeedChange, TimeSignature};
pub use id::ObjectId;
pub use metadata::{ChartMetadata, DEFAULT_BPM, Difficulty, EX_VERSION_NEXT, SONG_ID_PREFIX, UNTITLED_TITLE};
pub use note::{CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, DEFAULT_AIR_LONG_HEIGHT, Direction, ExAttribute, FIELD_LANES, LongAttribute, MAX_AIR_HEIGHT, Note, NoteKind};
pub use path::{PathPoint, slide_path};
pub use time::{TICKS_PER_BAR, TICKS_PER_BEAT, Tick};
