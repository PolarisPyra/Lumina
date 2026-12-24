//! What Lumina plays a chart with: the cues of the chart and the engine that sounds them.
//!
//! [`Schedule`] lists what sounds when and [`Session`] walks it. [`Engine`] owns the sound output,
//! which every game shares, and one audio engine per game on top of it. Those stay apart: a game's
//! sounds go through its own engine from the file to the output, so none is shaped by the rules of
//! another. [`GameSound`] says which sound and volume a gameplay event has.

// Rust guideline compliant 2026-12-24

mod audio_file;
mod editor_sounds;
mod engine;
mod game_sound;
mod schedule;
mod session;

pub use audio_file::{decode_audio_stereo, open_audio_file};
pub use editor_sounds::EditorSounds;
pub use engine::{Engine, Volumes};
pub use game_sound::{GameSound, chunithm_mix_settings, umiguri_sound};
pub use schedule::{Action, Cue, Music, Schedule};
pub use session::{Session, Status, Step};
