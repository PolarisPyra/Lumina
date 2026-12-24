//! Project SEKAI's audio engine: a level's music and hit sounds, played on the shared output.

// Rust guideline compliant 2026-12-24

mod hits;
mod sound_system;

pub use hits::hit_times;
pub use sound_system::SoundSystem;
