//! The editor's own tap and metronome sounds.

// Rust guideline compliant 2026-12-24

use lumina_audio::SoundSample;
use umiguri_audio::StandIns;

/// The tap sound, Margrete's `data/tap.wav` (CC0).
const TAP_WAV: &[u8] = include_bytes!("../../assets/editor_sounds/tap.wav");
/// The metronome sound, Margrete's `data/met2.wav` (CC0).
const METRONOME_WAV: &[u8] = include_bytes!("../../assets/editor_sounds/met2.wav");

/// The decoded sounds.
#[derive(Debug, Clone)]
pub struct EditorSounds {
    pub tap: SoundSample,
    pub metronome: SoundSample,
}

impl EditorSounds {
    /// Decodes the sounds built into the program.
    ///
    /// # Panics
    /// Never: a test decodes both files.
    #[must_use]
    pub fn load() -> Self {
        let decode = |bytes| SoundSample::decode(bytes).expect("a built-in sound decodes");
        Self {
            tap: decode(TAP_WAV),
            metronome: decode(METRONOME_WAV),
        }
    }

    /// The sounds UMIGURI's engine borrows from the editor.
    #[must_use]
    pub fn umiguri_stand_ins(&self) -> StandIns {
        StandIns {
            tap: self.tap.clone(),
            metronome: self.metronome.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EditorSounds;

    #[test]
    fn built_in_sounds_are_audible() {
        const AUDIBLE_PEAK: f32 = 0.05;
        let sounds = EditorSounds::load();
        assert!(sounds.tap.peak() > AUDIBLE_PEAK);
        assert!(sounds.metronome.peak() > AUDIBLE_PEAK);
    }
}
