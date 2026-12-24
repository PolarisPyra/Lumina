//! Streamed decoding of music and sound files.
//!
//! WAV, FLAC, MP3, Ogg Vorbis and MP4 (AAC, ALAC) decode through [`crate::codec`]. An engine with
//! formats of its own wraps its reader with [`Decoder::from_source`].

// Rust guideline compliant 2026-12-24

use crate::codec::{self, PcmSource};
use std::io;
use std::num::NonZero;
use std::time::Duration;

/// Frames decoded per refill.
const CHUNK_FRAMES: usize = 2048;

/// A music or sound file being decoded.
pub struct Decoder {
    source: Box<dyn PcmSource>,
    buffer: Box<[f32]>,
    cursor: usize,
    len: usize,
}

fn invalid(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

impl Decoder {
    /// Decodes a file held in memory, detecting its format from the contents.
    ///
    /// # Errors
    /// Reports data no decoder of [`crate::codec`] reads.
    pub fn from_bytes(data: Vec<u8>) -> io::Result<Self> {
        codec::open(data).map(Self::from_source).map_err(invalid)
    }

    /// Reads `source`, which an engine made for a format of its own.
    #[must_use]
    pub fn from_source(source: Box<dyn PcmSource>) -> Self {
        let buffer = vec![0.0; CHUNK_FRAMES * source.channels()].into_boxed_slice();
        Self {
            source,
            buffer,
            cursor: 0,
            len: 0,
        }
    }

    /// Interleaved channels.
    #[must_use]
    pub fn channels(&self) -> NonZero<u16> {
        NonZero::new(self.source.channels() as u16).unwrap_or(NonZero::<u16>::MIN)
    }

    /// Frames per second.
    #[must_use]
    pub fn sample_rate(&self) -> NonZero<u32> {
        NonZero::new(self.source.sample_rate()).unwrap_or(NonZero::<u32>::MIN)
    }

    /// The length the file states, if it does.
    #[must_use]
    pub fn total_duration(&self) -> Option<Duration> {
        const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;
        let rate = u64::from(self.source.sample_rate().max(1));
        let frames = self.source.frames()?;
        Some(
            Duration::from_secs(frames / rate)
                + Duration::from_nanos((frames % rate) * NANOSECONDS_PER_SECOND / rate),
        )
    }

    /// The length in seconds: as the file states it, or by decoding it all, as BASS does with
    /// `BASS_STREAM_PRESCAN`.
    #[must_use]
    pub fn length_seconds(self) -> f64 {
        if let Some(length) = self.total_duration() {
            return length.as_secs_f64();
        }
        let channels = f64::from(self.channels().get());
        let rate = f64::from(self.sample_rate().get());
        #[expect(
            clippy::cast_precision_loss,
            reason = "a song has far fewer than 2^52 samples"
        )]
        let samples = self.count() as f64;
        samples / channels / rate
    }

    /// Moves to `position`, rounded down to a whole sample frame.
    ///
    /// # Errors
    /// Reports a position the file cannot be read from.
    pub fn try_seek(&mut self, position: Duration) -> io::Result<()> {
        const NANOSECONDS_PER_SECOND: u128 = 1_000_000_000;
        let frame = position.as_nanos() * u128::from(self.source.sample_rate()) / NANOSECONDS_PER_SECOND;
        self.source
            .seek(u64::try_from(frame).unwrap_or(u64::MAX))
            .map_err(invalid)?;
        (self.cursor, self.len) = (0, 0);
        Ok(())
    }
}

impl std::fmt::Debug for Decoder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Decoder")
            .field("channels", &self.channels())
            .field("sample_rate", &self.sample_rate())
            .finish_non_exhaustive()
    }
}

impl Iterator for Decoder {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.cursor == self.len {
            self.len = self.source.read(&mut self.buffer);
            self.cursor = 0;
            if self.len == 0 {
                return None;
            }
        }
        let s = self.buffer[self.cursor];
        self.cursor += 1;
        Some(s)
    }
}
