//! Audio BPM analysis (`Tools > BPM Analyze`, command `33004`).
//!
//! The estimator has three steps:
//! 1. Onset envelope: half-wave-rectified log-magnitude spectral flux, every 256 samples with a
//!    1024-point Hann STFT, with its local mean removed.
//! 2. Phase-folded comb: for each candidate period the envelope is folded modulo the period. The
//!    score is the mean envelope at the best (smoothed) phase, which is the average onset strength
//!    on a beat grid laid over the whole track.
//! 3. Refinement: a coarse 0.05 BPM scan over the requested range, then 0.01 BPM steps around the
//!    best candidate. The best phase is the grid offset.

#![expect(
    clippy::cast_precision_loss,
    reason = "hop and scan indices are small; exact in f64"
)]

// Rust guideline compliant 2026-10-09

use std::sync::Arc;

use crate::decoder::Decoder;

/// Decoded mono PCM audio cached so repeated BPM analyses with different ranges avoid re-decoding.
#[derive(Debug, Clone)]
pub struct DecodedAudio {
    samples: Arc<[f32]>,
    sample_rate: u32,
}

impl DecodedAudio {
    /// Decodes the whole of `decoder` to mono, or `None` when it holds no samples.
    #[must_use]
    pub fn decode(decoder: Decoder) -> Option<Self> {
        let channels = usize::from(decoder.channels().get());
        let sample_rate = decoder.sample_rate().get();
        let interleaved: Vec<f32> = decoder.collect();
        if interleaved.is_empty() {
            return None;
        }
        let mono: Vec<f32> = if channels == 1 {
            interleaved
        } else {
            interleaved
                .chunks(channels)
                .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32)
                .collect()
        };
        Some(Self {
            samples: Arc::from(mono),
            sample_rate,
        })
    }

    /// Analyzes the decoded audio with `options`.
    #[must_use]
    pub fn analyze(&self, options: BpmOptions) -> BpmAnalysis {
        analyze_samples(&self.samples, self.sample_rate, options)
    }
}

const SECONDS_PER_MINUTE: f64 = 60.0;
const DEFAULT_MINIMUM_BPM: f64 = 60.0;
const DEFAULT_MAXIMUM_BPM: f64 = 240.0;

/// Onset envelopes shorter than this are not analyzed.
const MINIMUM_ENVELOPE_FRAMES: usize = 64;
/// Distance between the candidates of the first scan.
const COARSE_STEP_BPM: f64 = 0.05;
/// Distance between the candidates of the second scan.
const FINE_STEP_BPM: f64 = 0.01;
/// Fine steps tried below and above the best coarse candidate.
const FINE_STEPS_BELOW: i32 = 10i32;
const FINE_STEPS_ABOVE: i32 = 10;
/// Centre of the prior that picks the musical octave.
const PREFERRED_BPM: f64 = 140.0;
/// The reported tempo is rounded to hundredths.
const ROUNDING_STEPS_PER_BPM: f64 = 100.0;

/// Factor on a spectral magnitude before its logarithm.
const MAGNITUDE_COMPRESSION: f32 = 100.0;
/// Envelope frames on each side of the moving average.
const MOVING_AVERAGE_HALF_WIDTH: usize = 32usize;
/// Smoothing of the phase bins over a bin and its two neighbours.
const CENTER_PHASE_WEIGHT: f64 = 0.5;
const NEIGHBOR_PHASE_WEIGHT: f64 = 0.25;

/// Configuration for [`analyze_samples`] and [`DecodedAudio::analyze`].
#[derive(Debug, Clone, Copy)]
pub struct BpmOptions {
    /// Lower bound of the BPM search range.
    pub min_bpm: f64,
    /// Upper bound of the BPM search range.
    pub max_bpm: f64,
}

impl Default for BpmOptions {
    fn default() -> Self {
        Self {
            min_bpm: DEFAULT_MINIMUM_BPM,
            max_bpm: DEFAULT_MAXIMUM_BPM,
        }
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
    pub duration_seconds: f64,
}

/// Detects the BPM of mono `f32` PCM `samples` at `sample_rate` Hz.
#[must_use]
pub fn analyze_samples(samples: &[f32], sample_rate: u32, options: BpmOptions) -> BpmAnalysis {
    #[expect(
        clippy::cast_precision_loss,
        reason = "audio sample count fits comfortably in f64"
    )]
    let duration_seconds = if sample_rate > 0 {
        samples.len() as f64 / f64::from(sample_rate)
    } else {
        0.0
    };
    let empty = BpmAnalysis {
        bpm: 0.0,
        confidence: 0.0,
        grid_offset: 0.0,
        sample_rate,
        duration_seconds,
    };
    let (low, high) = (
        options.min_bpm.min(options.max_bpm),
        options.max_bpm.max(options.min_bpm),
    );
    if sample_rate == 0 || !(low > 0.0 && high.is_finite()) {
        return empty;
    }
    let envelope = onset_envelope(samples);
    if envelope.len() < MINIMUM_ENVELOPE_FRAMES {
        return empty;
    }
    let frame_rate = f64::from(sample_rate) / HOP as f64;
    let mut folded = Vec::new();
    let mut scores = Vec::new();
    let mut best = (0.0f64, f64::NEG_INFINITY, 0.0f64); // (bpm, score, phase frames)
    let steps = ((high - low) / COARSE_STEP_BPM).ceil() as usize;
    for i in 0..=steps {
        let bpm = (low + i as f64 * COARSE_STEP_BPM).min(high);
        let (score, phase) = fold(&envelope, frame_rate * SECONDS_PER_MINUTE / bpm, &mut folded);
        scores.push(score);
        // A sub-multiple of the tempo folds every beat too and scores the same, so a weak
        // log-normal prior (centre 140 BPM, one octave deviation) picks the musical octave.
        let weighted = score * (-0.5 * (bpm / PREFERRED_BPM).log2().powi(2)).exp();
        if weighted > best.1 {
            best = (bpm, weighted, phase);
        }
    }
    let coarse = best.0;
    best.1 = f64::NEG_INFINITY;
    for i in -FINE_STEPS_BELOW..=FINE_STEPS_ABOVE {
        let bpm = coarse + f64::from(i) * FINE_STEP_BPM;
        if bpm < low || bpm > high {
            continue;
        }
        let (score, phase) = fold(&envelope, frame_rate * SECONDS_PER_MINUTE / bpm, &mut folded);
        if score > best.1 {
            best = (bpm, score, phase);
        }
    }
    let (bpm, score, phase) = best;
    // Contrast of the winner against the typical candidate.
    scores.sort_by(f64::total_cmp);
    let median = scores[scores.len() / 2];
    let confidence = if score > 0.0 {
        ((score - median) / score).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Envelope frame n is centred on sample n * HOP + WINDOW / 2.
    let period = SECONDS_PER_MINUTE / bpm;
    let offset = (phase * HOP as f64 + WINDOW as f64 / 2.0) / f64::from(sample_rate);
    let grid_offset = offset.rem_euclid(period);
    BpmAnalysis {
        bpm: (bpm * ROUNDING_STEPS_PER_BPM).round() / ROUNDING_STEPS_PER_BPM,
        confidence,
        grid_offset,
        sample_rate,
        duration_seconds,
    }
}

/// Samples per Fourier transform of the onset envelope.
const WINDOW: usize = 1024;
/// Samples from one envelope frame to the next.
const HOP: usize = 256;

/// Log-magnitude spectral flux, one value per `HOP` samples, with its local mean removed.
#[expect(clippy::cast_precision_loss, reason = "window indices are small")]
fn onset_envelope(samples: &[f32]) -> Vec<f32> {
    if samples.len() < WINDOW {
        return Vec::new();
    }
    let frames = (samples.len() - WINDOW) / HOP + 1;
    let hann_window: Vec<f32> = (0..WINDOW)
        .map(|i| (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / WINDOW as f64).cos()) as f32)
        .collect();
    let fourier_transform = FourierTransform::new(WINDOW);
    let mut real = vec![0.0f32; WINDOW];
    let mut imaginary = vec![0.0f32; WINDOW];
    let bins = WINDOW / 2;
    let mut previous = vec![0.0f32; bins];
    let mut flux = Vec::with_capacity(frames);
    for f in 0..frames {
        let x = &samples[f * HOP..f * HOP + WINDOW];
        for ((r, i), (&s, &w)) in real.iter_mut().zip(imaginary.iter_mut()).zip(x.iter().zip(&hann_window)) {
            *r = s * w;
            *i = 0.0;
        }
        fourier_transform.run(&mut real, &mut imaginary);
        let mut sum = 0.0f32;
        for k in 1..bins {
            let magnitude = (1.0 + MAGNITUDE_COMPRESSION * (real[k] * real[k] + imaginary[k] * imaginary[k]).sqrt()).ln();
            sum += (magnitude - previous[k]).max(0.0);
            previous[k] = magnitude;
        }
        flux.push(if f == 0 { 0.0 } else { sum });
    }
    // Remove a ~0.4 s moving average so sustained energy does not count as onsets.
    let half = MOVING_AVERAGE_HALF_WIDTH;
    let mut prefix = vec![0.0f64; flux.len() + 1];
    for (i, &v) in flux.iter().enumerate() {
        prefix[i + 1] = prefix[i] + f64::from(v);
    }
    (0..flux.len())
        .map(|i| {
            let (a, b) = (i.saturating_sub(half), (i + half + 1).min(flux.len()));
            let mean = (prefix[b] - prefix[a]) / (b - a) as f64;
            (f64::from(flux[i]) - mean).max(0.0) as f32
        })
        .collect()
}

/// Folds `envelope` modulo `period` frames into one-frame phase bins (linear split of fractional
/// positions) and returns the best smoothed bin's mean onset strength and its phase in frames.
#[expect(
    clippy::cast_precision_loss,
    reason = "frame counts are far below 2^52"
)]
fn fold(envelope: &[f32], period: f64, bins: &mut Vec<f64>) -> (f64, f64) {
    let n = period.ceil() as usize;
    bins.clear();
    bins.resize(n, 0.0);
    for (i, &v) in envelope.iter().enumerate() {
        let p = (i as f64).rem_euclid(period);
        let b = p.floor() as usize % n;
        let t = p - p.floor();
        bins[b] += f64::from(v) * (1.0 - t);
        bins[(b + 1) % n] += f64::from(v) * t;
    }
    let beats = envelope.len() as f64 / period;
    let mut best = (f64::NEG_INFINITY, 0.0);
    for b in 0..n {
        let s = NEIGHBOR_PHASE_WEIGHT * bins[(b + n - 1) % n] + CENTER_PHASE_WEIGHT * bins[b] + NEIGHBOR_PHASE_WEIGHT * bins[(b + 1) % n];
        if s > best.0 {
            best = (s, b as f64);
        }
    }
    (best.0 / beats, best.1)
}

/// In-place iterative radix-2 complex FFT.
struct FourierTransform {
    n: usize,
    cos: Vec<f32>,
    sin: Vec<f32>,
}

impl FourierTransform {
    #[expect(clippy::cast_precision_loss, reason = "FFT sizes are small")]
    fn new(n: usize) -> Self {
        debug_assert!(n.is_power_of_two());
        let (cos, sin) = (0..n / 2)
            .map(|k| {
                let a = -std::f64::consts::TAU * k as f64 / n as f64;
                (a.cos() as f32, a.sin() as f32)
            })
            .unzip();
        Self { n, cos, sin }
    }

    fn run(&self, real: &mut [f32], imaginary: &mut [f32]) {
        let n = self.n;
        let bits = n.trailing_zeros();
        for i in 0..n {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            if j > i {
                real.swap(i, j);
                imaginary.swap(i, j);
            }
        }
        let mut length = 2;
        while length <= n {
            let step = n / length;
            for start in (0..n).step_by(length) {
                for k in 0..length / 2 {
                    let (wr, wi) = (self.cos[k * step], self.sin[k * step]);
                    let (a, b) = (start + k, start + k + length / 2);
                    let product_real = real[b] * wr - imaginary[b] * wi;
                    let product_imaginary = real[b] * wi + imaginary[b] * wr;
                    real[b] = real[a] - product_real;
                    imaginary[b] = imaginary[a] - product_imaginary;
                    real[a] += product_real;
                    imaginary[a] += product_imaginary;
                }
            }
            length *= 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "test sample indices and rate are tiny"
    )]
    fn detects_synthetic_120_bpm_click_track() {
        let sr = 44_100u32;
        let duration = 12usize;
        let mut samples = vec![0.0f32; sr as usize * duration];
        let beat_samples = sr as usize / 2; // 120 BPM = 2 beats/sec
        let click_length = 882; // 20 ms percussive pulse
        for beat in 0..(duration * 2) {
            let start = beat * beat_samples;
            for i in 0..click_length {
                if start + i < samples.len() {
                    let decay = (-(i as f32) / 180.0).exp();
                    let tone = (TAU * 120.0 * i as f32 / sr as f32).sin();
                    samples[start + i] = decay * tone;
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

    /// A 174.37 BPM kick-and-hat pattern over noise, starting 0.3 s in: exact tempo and grid.
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "test sample indices and rate are tiny"
    )]
    fn detects_fractional_tempo_and_grid_offset() {
        let sr = 48_000u32;
        let bpm = 174.37;
        let period = 60.0 / bpm * f64::from(sr);
        let mut samples = vec![0.0f32; sr as usize * 60];
        let mut seed = 1u32;
        for s in &mut samples {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *s = ((seed >> 9) as f32 / 8_388_608.0 - 1.0) * 0.05;
        }
        let mut k = 0;
        loop {
            let start = (0.3 * f64::from(sr) + f64::from(k) * period / 2.0) as usize;
            if start >= samples.len() {
                break;
            }
            let beat = k % 2 == 0;
            for i in 0..2400.min(samples.len() - start) {
                let t = i as f32 / sr as f32;
                let hat = (-t * 120.0).exp() * if i % 2 == 0 { 0.15 } else { -0.15 };
                samples[start + i] += if beat {
                    (-t * 30.0).exp() * (TAU * 60.0 * t).sin() * 0.8 + 2.0 * hat
                } else {
                    hat
                };
            }
            k += 1;
        }
        let a = analyze_samples(
            &samples,
            sr,
            BpmOptions {
                min_bpm: 120.0,
                max_bpm: 239.0,
            },
        );
        assert!((a.bpm - bpm).abs() <= 0.02, "bpm {}", a.bpm);
        let p = 60.0 / bpm;
        let error = (a.grid_offset - 0.3).rem_euclid(p);
        assert!(error.min(p - error) < 0.012, "offset {}", a.grid_offset);
        assert!(a.confidence > 0.3, "confidence {}", a.confidence);
    }
}
