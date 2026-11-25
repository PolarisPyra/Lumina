//! Audio BPM analysis powered by `open-bpm` (`Tools > BPM Analyze`, command `33004`).

// Rust guideline compliant 2026-10-09

use std::path::Path;
use std::sync::Arc;

use open_bpm::{DetectOptions, detect_with_options};
use rodio::Source as _;

use crate::engine::open;

/// Decoded mono PCM audio cached so repeated BPM analyses with different ranges avoid re-decoding.
#[derive(Debug, Clone)]
pub struct DecodedAudio {
    samples: Arc<[f32]>,
    sample_rate: u32,
}

impl DecodedAudio {
    /// Analyzes the decoded audio with `options`.
    #[must_use]
    pub fn analyze(&self, options: BpmOptions) -> BpmAnalysis {
        analyze_samples(&self.samples, self.sample_rate, options)
    }
}

/// Configuration for [`analyze_samples`] and [`analyze_file`].
#[derive(Debug, Clone, Copy)]
pub struct BpmOptions {
    /// Lower bound of the BPM search range.
    pub min_bpm: f64,
    /// Upper bound of the BPM search range.
    pub max_bpm: f64,
}

impl Default for BpmOptions {
    fn default() -> Self {
        Self { min_bpm: 60.0, max_bpm: 240.0 }
    }
}

/// Result of analyzing an audio file's tempo.
#[derive(Debug, Clone, Copy)]
pub struct BpmAnalysis {
    /// Detected tempo in beats per minute (0.01 precision).
    pub bpm: f64,
    /// Confidence score in `0.0..=1.0`.
    pub confidence: f64,
    /// Estimated time in seconds of the first beat.
    pub grid_offset: f64,
    /// Decoded sample rate in Hz.
    pub sample_rate: u32,
    /// Duration of the decoded audio in seconds.
    pub duration_secs: f64,
}

/// Detects the BPM of mono `f32` PCM `samples` at `sample_rate` Hz using `open-bpm`.
#[must_use]
pub fn analyze_samples(samples: &[f32], sample_rate: u32, options: BpmOptions) -> BpmAnalysis {
    let opts = DetectOptions { min_bpm: options.min_bpm, max_bpm: options.max_bpm, ..DetectOptions::default() };
    let result = detect_with_options(samples, sample_rate, &opts);
    #[expect(clippy::cast_precision_loss, reason = "audio sample count fits comfortably in f64")]
    let duration_secs = if sample_rate > 0 { samples.len() as f64 / f64::from(sample_rate) } else { 0.0 };
    BpmAnalysis { bpm: result.bpm, confidence: result.confidence, grid_offset: result.grid_offset, sample_rate, duration_secs }
}

/// Decodes the audio file at `path` to mono PCM, returning `None` if the file cannot be opened
/// or contains no audio samples.
#[must_use]
pub fn decode_file(path: &Path) -> Option<DecodedAudio> {
    let decoder = open(path)?;
    let channels = usize::from(decoder.channels().get());
    let sample_rate = decoder.sample_rate().get();
    if channels == 0 || sample_rate == 0 {
        return None;
    }
    let interleaved: Vec<f32> = decoder.collect();
    if interleaved.is_empty() {
        return None;
    }
    #[expect(clippy::cast_precision_loss, reason = "a file has at most a few channels")]
    let mono: Vec<f32> = if channels == 1 {
        interleaved
    } else {
        interleaved.chunks(channels).map(|frame| frame.iter().sum::<f32>() / frame.len() as f32).collect()
    };
    Some(DecodedAudio { samples: Arc::from(mono), sample_rate })
}

/// Decodes the audio file at `path` to mono PCM and analyzes its BPM, returning `None` if the
/// file cannot be opened or contains no audio samples.
#[must_use]
pub fn analyze_file(path: &Path, options: BpmOptions) -> Option<BpmAnalysis> {
    decode_file(path).map(|audio| audio.analyze(options))
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    #[test]
    #[expect(clippy::cast_precision_loss, reason = "test sample indices and rate are tiny")]
    fn detects_synthetic_120_bpm_click_track() {
        let sr = 44_100u32;
        let duration = 12usize;
        let mut samples = vec![0.0f32; sr as usize * duration];
        let beat_samples = sr as usize / 2; // 120 BPM = 2 beats/sec
        let click_len = 882; // 20 ms percussive pulse
        for beat in 0..(duration * 2) {
            let start = beat * beat_samples;
            for i in 0..click_len {
                if start + i < samples.len() {
                    let env = (-(i as f32) / 180.0).exp();
                    let tone = (TAU * 120.0 * i as f32 / sr as f32).sin();
                    samples[start + i] = env * tone;
                }
            }
        }
        let analysis = analyze_samples(&samples, sr, BpmOptions::default());
        assert!(
            (analysis.bpm - 120.0).abs() < 1.5,
            "expected ~120 BPM for synthetic 120 BPM click track, got {:.2}",
            analysis.bpm
        );
    }
}
