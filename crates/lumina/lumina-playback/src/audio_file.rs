//! Opening audio files of any format Lumina plays.

// Rust guideline compliant 2026-12-24

use std::io;
use std::path::Path;

use lumina_audio::{Decoder, resample_to_stereo};

/// Opens the audio file at `path`: a CHUNITHM music stream or an ordinary audio file.
///
/// # Errors
/// The file cannot be read, or its format is not known.
pub fn open_audio_file(path: &Path) -> io::Result<Decoder> {
    let bytes = std::fs::read(path)?;
    if chunithm_sound::is_music_stream(&bytes) {
        chunithm_sound::open_music_stream(bytes)
    } else {
        Decoder::from_bytes(bytes)
    }
}

/// Decodes the audio file at `path` whole, as interleaved stereo at `rate`.
///
/// # Errors
/// As [`open_audio_file`].
pub fn decode_audio_stereo(path: &Path, rate: u32) -> io::Result<Vec<f32>> {
    let decoder = open_audio_file(path)?;
    let channels = decoder.channels().get();
    let source_rate = decoder.sample_rate().get();
    let samples: Vec<f32> = decoder.collect();
    Ok(resample_to_stereo(&samples, channels, source_rate, rate))
}
