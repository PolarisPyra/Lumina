//! The sounds and the samples behind them.

// Rust guideline compliant 2026-12-24

use lumina_audio::SoundSample;

use crate::synthesis;

/// Peak of the guide sound, which plays under the others.
const GUIDE_PEAK: f32 = 0.48;
/// Peak of the air crush sound, which repeats quickly.
const AIR_CRUSH_PEAK: f32 = 0.45;

/// The embedded `$name` file of UMIGURI's sound folder.
macro_rules! sound_file {
    ($name:literal) => {
        include_bytes!(concat!("../../assets/sound_effects/", $name))
    };
}

/// A gameplay sound effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UmiguriSound {
    /// The clap on every note of the guide.
    Guide,
    Tap,
    ExTap,
    Flick,
    HoldStep,
    SlideStep,
    Air,
    AirDown,
    AirHold,
    AirAction,
    AirCrush,
    Attack,
    Miss,
    Damage,
    Metronome,
}

impl UmiguriSound {
    /// Every sound, in the order of [`UmiguriSound::index`].
    pub const ALL: [Self; 15] = [
        Self::Guide,
        Self::Tap,
        Self::ExTap,
        Self::Flick,
        Self::HoldStep,
        Self::SlideStep,
        Self::Air,
        Self::AirDown,
        Self::AirHold,
        Self::AirAction,
        Self::AirCrush,
        Self::Attack,
        Self::Miss,
        Self::Damage,
        Self::Metronome,
    ];

    /// Place in [`UmiguriSound::ALL`].
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Sounds of the host that UMIGURI's engine borrows.
#[derive(Debug, Clone)]
pub struct StandIns {
    /// Plays for the air notes, whose shipped files are silent.
    pub tap: SoundSample,
    /// The host's metronome.
    pub metronome: SoundSample,
}

/// The samples `sound` plays.
#[must_use]
pub fn sound_sample(sound: UmiguriSound, stand_ins: &StandIns) -> SoundSample {
    match sound {
        UmiguriSound::Guide => shipped(sound_file!("Guide.wav")).with_peak(GUIDE_PEAK),
        UmiguriSound::Tap => shipped(sound_file!("Tap_default.wav")),
        UmiguriSound::Attack => shipped(sound_file!("Attack.wav")),
        UmiguriSound::Miss => shipped(sound_file!("Miss.wav")),
        UmiguriSound::Damage => shipped(sound_file!("Damage.wav")),
        UmiguriSound::ExTap => synthesis::ex_tap(),
        UmiguriSound::Flick => synthesis::flick(),
        UmiguriSound::HoldStep | UmiguriSound::SlideStep => synthesis::step(),
        UmiguriSound::AirCrush => synthesis::air_crush().with_peak(AIR_CRUSH_PEAK),
        UmiguriSound::Air
        | UmiguriSound::AirDown
        | UmiguriSound::AirHold
        | UmiguriSound::AirAction => stand_ins.tap.clone(),
        UmiguriSound::Metronome => stand_ins.metronome.clone(),
    }
}

/// A sound file built into the program.
fn shipped(file: &[u8]) -> SoundSample {
    SoundSample::decode(file).expect("the built-in sound files decode")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand_ins() -> StandIns {
        let click = |level| SoundSample::new(vec![level; 4], 1, 48_000);
        StandIns {
            tap: click(0.5),
            metronome: click(0.25),
        }
    }

    #[test]
    fn every_sound_is_audible() {
        for (index, sound) in UmiguriSound::ALL.into_iter().enumerate() {
            assert_eq!(sound.index(), index);
            let peak = sound_sample(sound, &stand_ins()).peak();
            assert!(peak > 0.1, "{sound:?} has a peak of {peak}");
        }
    }

    #[test]
    fn guide_and_air_crush_are_quieter() {
        for (sound, expected) in [
            (UmiguriSound::Guide, GUIDE_PEAK),
            (UmiguriSound::AirCrush, AIR_CRUSH_PEAK),
        ] {
            let peak = sound_sample(sound, &stand_ins()).peak();
            assert!((peak - expected).abs() < 1e-3, "{sound:?}: {peak}");
        }
    }

    /// The files replaced above; one that gains a sound should be played instead.
    #[test]
    fn the_replaced_files_are_silent() {
        for file in [
            &sound_file!("ExTap.wav")[..],
            sound_file!("Flick.wav"),
            sound_file!("SlideStep.wav"),
            sound_file!("Air.wav"),
            sound_file!("AirDown.wav"),
            sound_file!("AirAction.wav"),
            sound_file!("AirCrush.wav"),
        ] {
            assert!(SoundSample::decode(file).is_none());
        }
    }
}
