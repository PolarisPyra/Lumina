//! Chart playback for Margrete: Play > Play from Cursor Position, Play from Start and Play at
//! the set speed.
//!
//! Playback is three parts. A [`Schedule`] is everything that happens from the start tick on,
//! built when playback starts (`FUN_14000a830`). A [`Session`] is its clock: given the time
//! since the start, it fires the cues that came due and keeps what the status bar shows
//! (`FUN_14000b470`). The [`Engine`] makes the sounds. The first two are pure and tested; the
//! caller drives the clock from a timer and passes the sounds to the engine. `docs/editing.md`
//! (Playback) describes the whole.

// Rust guideline compliant 2026-10-09

pub mod bpm;
mod chunithm_se;
mod engine;
mod schedule;
mod session;
mod tags;
mod waveform;

pub use bpm::{BpmAnalysis, BpmOptions};
pub use chunithm_se::ChunithmSeBank;
pub use engine::{
    Engine, UmiguriSe, Volumes, decode_audio_stereo_f32, decode_umiguri_se_stereo, mix_stereo_at, resample_to_stereo,
    write_wav_stereo_i16,
};
pub use schedule::{Action, Cue, Music, Schedule};
pub use session::{Session, Status, Step};
pub use tags::{MusicTags, read_tags};
pub use waveform::{Waveform, WaveformBucket};
