//! Offline mixing, for exports.

// Rust guideline compliant 2026-12-24

use std::fs::File;
use std::path::Path;

/// Header of a stereo 16-bit PCM WAV file.
mod wave_header {
    /// The RIFF size field counts everything after itself: this much, then the samples.
    pub const RIFF_SIZE_WITHOUT_DATA: u32 = 36_u32;
    pub const FORMAT_CHUNK_SIZE: u32 = 16_u32;
    pub const PCM_FORMAT_TAG: u16 = 1_u16;
    pub const CHANNELS: u16 = 2_u16;
    /// Bytes per stereo frame.
    pub const BLOCK_ALIGN: u16 = 4_u16;
    /// Bytes per stereo frame, for the byte rate.
    pub const BYTES_PER_FRAME: u32 = 4;
    pub const BITS_PER_SAMPLE: u16 = 16_u16;
}
/// Samples converted per write, and the bytes they take.
const WRITE_CHUNK_SAMPLES: usize = 4096;
const WRITE_CHUNK_BYTES: usize = 8192;

/// Mixes stereo interleaved `source` into `destination` starting at stereo frame `start_frame` with linear `gain`.
pub fn mix_stereo_at(destination: &mut [f32], source: &[f32], start_frame: usize, gain: f32) {
    if gain <= 0.0 || source.len() < 2 {
        return;
    }
    let start_sample = start_frame.saturating_mul(2);
    if start_sample >= destination.len() {
        return;
    }
    let available = (destination.len() - start_sample).min(source.len()) & !1;
    for (d, &s) in destination[start_sample..start_sample + available]
        .iter_mut()
        .zip(&source[..available])
    {
        *d += s * gain;
    }
}

/// Writes soft-clipped stereo interleaved `f32` PCM samples as a 16-bit PCM WAV file.
///
/// # Errors
/// Returns an error string if the file cannot be created or written.
pub fn write_wav_stereo_i16(path: &Path, samples: &[f32], sample_rate: u32) -> Result<(), String> {
    use std::io::{BufWriter, Write as _};

    let sample_count = samples.len() & !1;
    let data_bytes = u32::try_from(sample_count * 2)
        .map_err(|_error| "Audio buffer exceeds WAV size limit".to_owned())?;
    let riff_size = wave_header::RIFF_SIZE_WITHOUT_DATA
        .checked_add(data_bytes)
        .ok_or_else(|| "Audio buffer exceeds WAV size limit".to_owned())?;
    let byte_rate = sample_rate * wave_header::BYTES_PER_FRAME;

    let file = File::create(path)
        .map_err(|e| format!("Failed to create temp WAV {}: {e}", path.display()))?;
    let mut w = BufWriter::new(file);
    let write_error = |e: std::io::Error| format!("Failed to write temp WAV {}: {e}", path.display());
    w.write_all(b"RIFF").map_err(write_error)?;
    w.write_all(&riff_size.to_le_bytes()).map_err(write_error)?;
    w.write_all(b"WAVEfmt ").map_err(write_error)?;
    w.write_all(&wave_header::FORMAT_CHUNK_SIZE.to_le_bytes()).map_err(write_error)?;
    w.write_all(&wave_header::PCM_FORMAT_TAG.to_le_bytes()).map_err(write_error)?; // PCM
    w.write_all(&wave_header::CHANNELS.to_le_bytes()).map_err(write_error)?; // stereo
    w.write_all(&sample_rate.to_le_bytes()).map_err(write_error)?;
    w.write_all(&byte_rate.to_le_bytes()).map_err(write_error)?;
    w.write_all(&wave_header::BLOCK_ALIGN.to_le_bytes()).map_err(write_error)?; // block align
    w.write_all(&wave_header::BITS_PER_SAMPLE.to_le_bytes()).map_err(write_error)?; // bits per sample
    w.write_all(b"data").map_err(write_error)?;
    w.write_all(&data_bytes.to_le_bytes()).map_err(write_error)?;

    let mut chunk_buffer = Vec::with_capacity(WRITE_CHUNK_BYTES);
    for chunk in samples[..sample_count].chunks(WRITE_CHUNK_SAMPLES) {
        chunk_buffer.clear();
        for &s in chunk {
            let q = crate::output::sample_to_i16(s);
            chunk_buffer.extend_from_slice(&q.to_le_bytes());
        }
        w.write_all(&chunk_buffer).map_err(write_error)?;
    }
    w.flush().map_err(write_error)?;
    Ok(())
}
