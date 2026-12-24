//! UMIGURI's audio engine: the gameplay sounds, played on the shared output.
//!
//! The sounds are the WAV files UMIGURI ships. Most of its slide, flick and air files are silent
//! placeholders the player is meant to replace; [`sound_sample`] gives those a sound of their own.

// Rust guideline compliant 2026-12-24

mod sound;
mod sound_system;
mod synthesis;

pub use sound::{StandIns, UmiguriSound, sound_sample};
pub use sound_system::SoundSystem;
