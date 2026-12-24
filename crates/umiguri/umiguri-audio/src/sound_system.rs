//! Playback of the sounds on the shared output.

// Rust guideline compliant 2026-12-24

use lumina_audio::{Output, SamplePlayer, SoundSample};

use crate::sound::{StandIns, UmiguriSound, sound_sample};

/// UMIGURI's sound effects, ready to play.
#[derive(Debug)]
pub struct SoundSystem {
    player: SamplePlayer,
}

impl SoundSystem {
    /// Puts the sounds on a track of `output`, or `None` when every track is taken.
    #[must_use]
    pub fn open(output: &Output, stand_ins: &StandIns) -> Option<Self> {
        let sounds: Vec<SoundSample> = UmiguriSound::ALL
            .into_iter()
            .map(|sound| sound_sample(sound, stand_ins))
            .collect();
        let player = SamplePlayer::install(output, &sounds)?;
        Some(Self { player })
    }

    /// Plays `sound` at `gain`, starting on mixer frame `due` (0: the next one).
    pub fn play(&self, sound: UmiguriSound, gain: f32, due: u64) {
        self.player.play(sound.index(), gain, due);
    }

    /// Holds the sounds where they are, or runs them on.
    pub fn set_paused(&self, paused: bool) {
        self.player.set_paused(paused);
    }

    /// Cuts off every sound and lifts a pause.
    pub fn stop_all(&self) {
        self.player.stop_all();
    }
}
