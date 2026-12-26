//! Chart domain types.
//!
//! A [`Chart`] holds the chart properties ([`ChartMetadata`]), timing events ([`Events`]) and the
//! note forest ([`Note`]). Canonical note types, geometry, and chain semantics are owned by
//! [`chunithm_notes`] and re-exported here for chart-level consumers.

mod chart;
mod event;
mod metadata;

pub use chart::Chart;
pub use chunithm_notes::{
    AirColor, AirCrushAxis, AirCrushColor, AirSeat, C2S_TICKS_PER_BAR, CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY,
    DEFAULT_AIR_LONG_HEIGHT, Direction, ExAttribute, ExDirection, FIELD_LANES, LongAttribute, MAX_AIR_HEIGHT, Note,
    NoteKind, ObjectId, PathPoint, SlideLineStyle, TICKS_PER_BAR, TICKS_PER_BEAT, Tick, slide_path,
};
pub use event::{Bookmark, BpmChange, Events, NoteSpeedChange, ReferenceImage, ScrollSpeedChange, TimeSignature};
pub use metadata::{ChartMetadata, DEFAULT_BPM, Difficulty, EX_VERSION_NEXT, SONG_ID_PREFIX, UNTITLED_TITLE};
