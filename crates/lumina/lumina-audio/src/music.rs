//! The music of a chart, opened once and played from a position.

// Rust guideline compliant 2026-12-24

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::decoder::Decoder;
use crate::output::Output;
use crate::output::Track;
use crate::player::{MusicProgress, Player};

/// Opens a music file; an engine passes one that knows its game's formats.
pub type OpenMusic = fn(&Path) -> io::Result<Decoder>;

#[derive(Debug)]
struct LoadedMusic {
    path: PathBuf,
    length: f64,
    player: Option<Player>,
    progress: Arc<MusicProgress>,
}

/// Plays one music file at a time. Without an output it knows the music but stays silent.
#[derive(Debug)]
pub struct MusicPlayer {
    output: Option<Arc<Output>>,
    track: Option<Track>,
    open: OpenMusic,
    music: Option<LoadedMusic>,
    /// Whether the prepared music was told to play, so resuming from a pause before its scheduled
    /// start keeps it silent until then.
    started: AtomicBool,
    volume: f32,
}

impl MusicPlayer {
    /// A player at `volume` on a track of `output`, opening its files with `open`.
    #[must_use]
    pub fn new(output: Option<Arc<Output>>, open: OpenMusic, volume: f32) -> Self {
        Self {
            track: output.as_ref().and_then(|output| output.track()),
            output,
            open,
            music: None,
            started: AtomicBool::new(false),
            volume,
        }
    }

    /// Sets the volume, from 0 (silent) to 1 (as recorded).
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
        if let Some(player) = self.player() {
            player.set_volume(volume);
        }
    }

    fn player(&self) -> Option<&Player> {
        self.music.as_ref()?.player.as_ref()
    }

    /// Stops the music and makes `path` the music, giving its length in seconds, or `None` when
    /// there is none or it cannot be opened.
    pub fn load(&mut self, path: Option<&Path>) -> Option<f64> {
        self.stop();
        let Some(path) = path else {
            self.music = None;
            return None;
        };
        if self.music.as_ref().is_none_or(|music| music.path != path) {
            self.music = (self.open)(path).ok().map(|decoder| LoadedMusic {
                path: path.to_owned(),
                length: decoder.length_seconds(),
                player: None,
                progress: Arc::default(),
            });
        }
        self.length()
    }

    /// Length in seconds of the loaded music, if any.
    #[must_use]
    pub fn length(&self) -> Option<f64> {
        self.music.as_ref().map(|music| music.length)
    }

    /// Gets the music ready to play from `position` seconds at `speed` times its rate, paused
    /// until [`MusicPlayer::play`]. `gain` is asked once per played frame.
    ///
    /// A speed of 0 plays at the normal rate, as a BASS frequency of 0 does.
    pub fn prepare(
        &mut self,
        position: f64,
        speed: f32,
        gain: impl FnMut() -> f32 + Send + 'static,
    ) {
        self.started.store(false, Ordering::Release);
        let (Some(output), Some(track), Some(music)) =
            (&self.output, &self.track, &mut self.music)
        else {
            return;
        };
        music.player = None;
        let Ok(mut decoder) = (self.open)(&music.path) else {
            return;
        };
        // A position BASS cannot set leaves the stream at its start; so does a failed seek.
        if let Ok(at) = Duration::try_from_secs_f64(position)
            && !at.is_zero()
            && decoder.try_seek(at).is_err()
        {
            let Ok(fresh) = (self.open)(&music.path) else {
                return;
            };
            decoder = fresh;
        }
        music.progress = Arc::default();
        if let Some((player, frames)) = Player::stream(
            decoder,
            speed,
            self.volume,
            gain,
            Arc::clone(&music.progress),
            output.starvation(),
        ) {
            track.install(frames);
            music.player = Some(player);
        }
    }

    /// Whole milliseconds of the prepared music the mixer has pulled since
    /// [`MusicPlayer::prepare`], as CHUNITHM reads its music position (`0xaabec0`).
    ///
    /// `None` when no music is prepared or it has played to its end.
    #[must_use]
    pub fn position_ms(&self) -> Option<u64> {
        let music = self.music.as_ref().filter(|music| music.player.is_some())?;
        music.progress.position_ms()
    }

    /// Starts the prepared music.
    pub fn play(&self) {
        self.started.store(true, Ordering::Release);
        if let Some(player) = self.player() {
            player.play();
        }
    }

    /// Holds the music where it is.
    pub fn pause(&self) {
        if let Some(player) = self.player() {
            player.pause();
        }
    }

    /// Runs paused music on, if [`MusicPlayer::play`] had started it.
    pub fn resume(&self) {
        if self.started.load(Ordering::Acquire)
            && let Some(player) = self.player()
        {
            player.play();
        }
    }

    /// Stops the music. It stays loaded.
    pub fn stop(&mut self) {
        self.started.store(false, Ordering::Release);
        if let Some(player) = self.music.as_mut().and_then(|music| music.player.take()) {
            player.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(path: &Path) -> io::Result<Decoder> {
        Decoder::from_bytes(std::fs::read(path)?)
    }

    #[test]
    fn music_is_measured_and_seeks() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-data/sine-1s.flac");
        let mut music = MusicPlayer::new(None, open, 1.);
        let length = music.load(Some(&path)).unwrap();
        assert!((length - 1.).abs() < 0.01, "{length}");
        assert_eq!(music.position_ms(), None);
        assert_eq!(music.load(None), None);
        assert_eq!(music.length(), None);
        let mut decoder = open(&path).unwrap();
        let whole = open(&path).unwrap().count();
        decoder.try_seek(Duration::from_millis(500)).unwrap();
        assert_eq!(decoder.count(), whole / 2);
    }
}
