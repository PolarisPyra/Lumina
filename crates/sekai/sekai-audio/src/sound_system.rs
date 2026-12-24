//! The music and hit sounds of the level being played.

// Rust guideline compliant 2026-12-24

use std::io;
use std::path::Path;

use lumina_audio::{Decoder, MusicPlayer, Output, SamplePlayer, SoundSample};

/// Level of the music.
const MUSIC_VOLUME: f32 = 0.8;
/// Level of the hit sound.
const HIT_VOLUME: f32 = 0.6;
/// The hit sound's index in its player.
const HIT: usize = 0;

/// Plays a level.
#[derive(Debug)]
pub struct SoundSystem {
    music: MusicPlayer,
    hits: Option<SamplePlayer>,
}

impl SoundSystem {
    /// Opens the engine on the shared output, with `hit` as the sound of a note. Without an
    /// output device it stays silent.
    #[must_use]
    pub fn open(hit: &SoundSample) -> Self {
        let output = Output::shared();
        Self {
            hits: output
                .as_deref()
                .and_then(|output| SamplePlayer::install(output, [hit])),
            music: MusicPlayer::new(output, open_music, MUSIC_VOLUME),
        }
    }

    /// Opens the music at `path` and returns its length in seconds, or `None` when it cannot be
    /// played.
    pub fn load_music(&mut self, path: &Path) -> Option<f64> {
        self.music.load(Some(path))
    }

    /// Gets the music ready to play from `position` seconds, silent until
    /// [`SoundSystem::play_music`].
    pub fn prepare_music(&mut self, position: f64) {
        self.music.prepare(position, 1.0, || 1.0);
    }

    /// Starts the prepared music.
    pub fn play_music(&self) {
        self.music.play();
    }

    /// Sounds a hit.
    pub fn play_hit(&self) {
        if let Some(hits) = &self.hits {
            hits.play(HIT, HIT_VOLUME, 0);
        }
    }

    /// Stops the music and the hits.
    pub fn stop(&mut self) {
        self.music.stop();
        if let Some(hits) = &self.hits {
            hits.stop_all();
        }
    }
}

fn open_music(path: &Path) -> io::Result<Decoder> {
    Decoder::from_bytes(std::fs::read(path)?)
}
