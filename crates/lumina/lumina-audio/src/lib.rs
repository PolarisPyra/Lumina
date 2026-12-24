//! Everything the games' audio engines share, and nothing that belongs to one game.
//!
//! [`Output`] is the one device stream of the process. Each engine takes [`Track`]s of it and
//! installs its own sources there; the mixer adds the tracks as floats and converts the sum once,
//! as CHUNITHM's CRI Atom output does, so an engine's sound reaches the device as it made it. The
//! rest reads files ([`Decoder`], [`read_tags`]), converts rates ([`resample_interleaved`]) and
//! plays the two things every game has: its music ([`MusicPlayer`]) and plain samples
//! ([`SamplePlayer`]).

// Rust guideline compliant 2026-12-24

mod bpm;
pub mod codec;
mod decoder;
mod mixdown;
mod music;
mod output;
mod player;
mod resample;
mod ring;
mod sample;
mod sample_player;
mod start_queue;
mod tags;
mod waveform;

pub use bpm::{BpmAnalysis, BpmOptions, DecodedAudio, analyze_samples};
pub use decoder::Decoder;
pub use mixdown::{mix_stereo_at, write_wav_stereo_i16};
pub use music::{MusicPlayer, OpenMusic};
pub use output::{Clock, Mailbox, Mixer, OUTPUT_RATE, Output, OutputStatistics, Track};
pub use output::{sample_to_i16, sample_to_i24};
pub use player::{MusicProgress, Player};
pub use resample::{resample_interleaved, resample_to_stereo};
pub use ring::{Latest, Ring};
pub use sample::{SoundSample, normalize_peak};
pub use sample_player::SamplePlayer;
pub use start_queue::{Start, StartQueue, StartReader};
pub use tags::{MusicTags, read_tags};
pub use waveform::{Waveform, WaveformBucket};
