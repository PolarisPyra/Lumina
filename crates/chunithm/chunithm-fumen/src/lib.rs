//! CHUNITHM's chart engine, from the bytes of a `.c2s` file to the notes the game plays.
//!
//! - [`model`]: the chart, its notes and its timing events.
//! - [`c2s`]: the game's own chart format.
//! - [`combo`]: combo counting by the game's rules.
//! - [`playback`]: a chart compiled into the notes and timelines the game engine plays.
//! - [`format_error`]: the error every chart reader returns.

pub mod c2s;
pub mod combo;
pub mod format_error;
pub mod model;
pub mod playback;

pub use format_error::FormatError;
