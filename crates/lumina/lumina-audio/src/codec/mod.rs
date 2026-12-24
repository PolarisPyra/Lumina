//! Native audio file decoders that replace third-party codec libraries.
//!
//! Every decoder works on the whole file in memory and exposes a [`PcmSource`]: interleaved
//! `f32` PCM with sample-accurate seeking and gapless trimming (encoder delay and padding removed).
//! `read` never allocates; buffers are sized when the stream opens.

use std::fmt;

pub mod flac;
pub mod m4a;
pub mod mp3;
pub mod vorbis;
pub mod wav;

/// Opens an audio file held in memory, detecting its format from the contents.
///
/// # Errors
/// Fails when the format is not recognized or the stream headers are invalid.
pub fn open(data: Vec<u8>) -> Result<Box<dyn PcmSource>, CodecError> {
    if wav::probe(&data) {
        wav::open(data)
    } else if flac::probe(&data) {
        flac::open(data)
    } else if vorbis::probe(&data) {
        vorbis::open(data)
    } else if m4a::probe(&data) {
        m4a::open(data)
    } else if mp3::probe(&data) {
        // Last: an MPEG sync word can appear by chance inside other formats.
        mp3::open(data)
    } else {
        Err(CodecError::Unsupported("unrecognized audio format"))
    }
}

/// Why a file could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecError {
    /// The data is corrupt or truncated.
    Invalid(&'static str),
    /// The data is valid but uses a feature this decoder does not implement.
    Unsupported(&'static str),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid audio data: {m}"),
            Self::Unsupported(m) => write!(f, "unsupported audio feature: {m}"),
        }
    }
}

impl std::error::Error for CodecError {}

/// Decoded PCM, read in order.
pub trait PcmSource: Send {
    /// Interleaved channel count (at least 1).
    fn channels(&self) -> usize;
    /// Sample rate in Hz.
    fn sample_rate(&self) -> u32;
    /// Total frames after gapless trimming, when the container states it.
    fn frames(&self) -> Option<u64>;
    /// Moves to `frame` exactly (the next `read` starts there). Past the end reads nothing.
    ///
    /// # Errors
    /// Fails when the data needed to resume decoding is corrupt.
    fn seek(&mut self, frame: u64) -> Result<(), CodecError>;
    /// Fills `out` with interleaved samples and returns how many were written: a multiple of
    /// `channels()`, and 0 only at the end of the stream. Corrupt packets decode as silence.
    fn read(&mut self, out: &mut [f32]) -> usize;
}

/// MSB-first bit reader over a byte slice. Reads past the end return zero bits.
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> BitReader<'a> {
    /// Starts at the first bit of `data`.
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    /// Bit position from the start.
    #[must_use]
    pub fn position(&self) -> usize {
        self.position
    }

    /// Bits left before the end of the data.
    #[must_use]
    pub fn remaining(&self) -> usize {
        (self.data.len() * 8).saturating_sub(self.position)
    }

    /// Moves to bit `position`.
    pub fn set_position(&mut self, position: usize) {
        self.position = position;
    }

    /// Skips `n` bits.
    pub fn skip(&mut self, n: usize) {
        self.position += n;
    }

    /// Advances to the next byte boundary.
    pub fn align(&mut self) {
        self.position = self.position.next_multiple_of(8);
    }

    /// Reads `n` (at most 32) bits without advancing.
    #[must_use]
    pub fn peek(&self, n: u32) -> u32 {
        debug_assert!(n <= 32);
        if n == 0 {
            return 0;
        }
        let byte = self.position / 8;
        let mut w = [0u8; 8];
        let end = self.data.len().min(byte + 8);
        if byte < end {
            w[..end - byte].copy_from_slice(&self.data[byte..end]);
        }
        let v = u64::from_be_bytes(w) << (self.position % 8);
        (v >> (64 - n)) as u32
    }

    /// Reads `n` (at most 32) bits.
    pub fn read(&mut self, n: u32) -> u32 {
        let v = self.peek(n);
        self.position += n as usize;
        v
    }

    /// Reads one bit as a flag.
    pub fn bit(&mut self) -> bool {
        self.read(1) != 0
    }

    /// Reads `n` (at most 32) bits as a two's-complement signed value.
    pub fn read_signed(&mut self, n: u32) -> i32 {
        if n == 0 {
            return 0;
        }
        let v = self.read(n);
        ((v << (32 - n)) as i32) >> (32 - n)
    }
}
