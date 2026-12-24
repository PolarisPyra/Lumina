//! The music decoded for the Waveform pane (`FUN_14000b2e0`).
//!
//! Margrete decodes the whole music file once, in mono, into a vector of floats that the pane
//! reads on every paint. It sizes the vector from the stream's length in bytes of 16-bit
//! samples, so the vector holds twice as many entries as there are samples, and the second
//! half stays 0. The pane reads that silence past the music's end, and [`Waveform`] keeps it.

// Rust guideline compliant 2026-10-09

use std::sync::Arc;

use crate::decoder::Decoder;

/// Bytes of one 16-bit sample, which the stream's length is counted in.
const SAMPLE_BYTES: usize = 2;
/// Mask Margrete applies to the stream's length in bytes (`FUN_14000b2e0`).
const LENGTH_MASK: usize = 0x3ff_ffff;

/// Pyramid block sizes (power-of-4 levels) for $O(\log N)$ waveform queries.
const PYRAMID_LEVELS: [usize; 3] = [256, 1024, 4096];

/// Fixed-point scale for storing mono samples as `i16` (`2^15`), keeping binary fractions exact.
const I16_SCALE: f32 = 32_768.0;
const INVERSE_I16_SCALE: f32 = 1.0 / 32_768.0;

#[inline]
#[expect(
    clippy::cast_possible_truncation,
    reason = "clamped to i16 range before cast"
)]
fn f32_to_i16(v: f32) -> i16 {
    (v * I16_SCALE)
        .round()
        .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16
}

#[inline]
fn i16_to_f32(s: i16) -> f32 {
    f32::from(s) * INVERSE_I16_SCALE
}

/// Aggregated statistics over a contiguous range of mono samples.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveformBucket {
    /// Minimum sample value in the range.
    pub min: f32,
    /// Maximum sample value in the range.
    pub max: f32,
    /// Count of non-negative (`>= 0.0`) samples.
    pub positive_count: u32,
    /// Count of negative (`< 0.0`) samples.
    pub negative_count: u32,
    /// Sum of non-negative samples.
    pub positive_sum: f64,
    /// Sum of negative samples.
    pub negative_sum: f64,
    /// Sum of squares of non-negative samples.
    pub positive_squared: f64,
    /// Sum of squares of negative samples.
    pub negative_squared: f64,
}

impl Default for WaveformBucket {
    fn default() -> Self {
        Self {
            min: f32::INFINITY,
            max: f32::NEG_INFINITY,
            positive_count: 0,
            negative_count: 0,
            positive_sum: 0.0,
            negative_sum: 0.0,
            positive_squared: 0.0,
            negative_squared: 0.0,
        }
    }
}

impl WaveformBucket {
    /// Adds a single sample `v` into this bucket.
    #[inline]
    pub fn push(&mut self, v: f32) {
        self.min = self.min.min(v);
        self.max = self.max.max(v);
        let d = f64::from(v);
        if v >= 0.0 {
            self.positive_count += 1;
            self.positive_sum += d;
            self.positive_squared += d * d;
        } else {
            self.negative_count += 1;
            self.negative_sum += d;
            self.negative_squared += d * d;
        }
    }

    /// Merges another precomputed bucket into `self`.
    #[inline]
    pub fn merge(&mut self, other: &Self) {
        if other.positive_count == 0 && other.negative_count == 0 {
            return;
        }
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.positive_count += other.positive_count;
        self.negative_count += other.negative_count;
        self.positive_sum += other.positive_sum;
        self.negative_sum += other.negative_sum;
        self.positive_squared += other.positive_squared;
        self.negative_squared += other.negative_squared;
    }

    /// Adds `count` zero (silent) samples into `self`.
    #[inline]
    fn push_zeros(&mut self, count: u32) {
        if count == 0 {
            return;
        }
        self.min = self.min.min(0.0);
        self.max = self.max.max(0.0);
        self.positive_count += count;
    }
}

/// A music file decoded to mono, as the Waveform pane reads it.
#[derive(Debug, Clone)]
pub struct Waveform {
    /// The decoded samples quantized to `i16` (50% lower RAM than `f32`, -1 to ~1).
    samples: Arc<[i16]>,
    /// Multi-resolution mipmap pyramid at [`PYRAMID_LEVELS`] samples per bucket.
    pyramid: Arc<[Box<[WaveformBucket]>]>,
    /// Half the samples per second, as Margrete stores it (`doc + 0x1c0`).
    half_rate: f32,
    /// Entries of Margrete's vector; those past `samples` are 0.
    len: usize,
}

impl Waveform {
    /// Decodes the whole music of `decoder`.
    ///
    /// Several channels are mixed to one by their mean directly while streaming, avoiding a
    /// separate full-track interleaved buffer.
    #[must_use]
    pub fn decode(mut decoder: Decoder) -> Self {
        let channels = usize::from(decoder.channels().get()).max(1);
        let rate = decoder.sample_rate().get();
        let capacity = decoder.total_duration().map_or(0, |d| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "duration is non-negative"
            )]
            let estimate = (d.as_secs_f64() * f64::from(rate)) as usize;
            estimate.min(LENGTH_MASK)
        });
        let mut mono: Vec<i16> = Vec::with_capacity(capacity);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a file has at most a few channels"
        )]
        let inverse_channels = 1.0 / channels as f32;
        if channels == 1 {
            for s in decoder {
                mono.push(f32_to_i16(s));
            }
        } else {
            while let Some(first) = decoder.next() {
                let mut sum = first;
                let mut count = 1usize;
                for _ in 1..channels {
                    let Some(s) = decoder.next() else { break };
                    sum += s;
                    count += 1;
                }
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a file has at most a few channels"
                )]
                let average = if count == channels {
                    sum * inverse_channels
                } else {
                    sum / count as f32
                };
                mono.push(f32_to_i16(average));
            }
        }
        Self::from_mono_i16(mono, rate)
    }

    /// The waveform of mono `samples` played at `rate` samples per second.
    #[must_use]
    pub fn from_mono(samples: Vec<f32>, rate: u32) -> Self {
        let length = (samples.len() * SAMPLE_BYTES) & LENGTH_MASK;
        let kept = samples.len().min(length);
        let quantized: Vec<i16> = samples.into_iter().take(kept).map(f32_to_i16).collect();
        let pyramid = build_pyramid(&quantized);
        #[expect(
            clippy::cast_precision_loss,
            reason = "sample rates are far below 2^24"
        )]
        let half_rate = (rate >> 1) as f32;
        Self {
            samples: quantized.into(),
            pyramid: pyramid.into(),
            half_rate,
            len: length,
        }
    }

    fn from_mono_i16(mut samples: Vec<i16>, rate: u32) -> Self {
        let length = (samples.len() * SAMPLE_BYTES) & LENGTH_MASK;
        let kept = samples.len().min(length);
        samples.truncate(kept);
        samples.shrink_to_fit();
        let pyramid = build_pyramid(&samples);
        #[expect(
            clippy::cast_precision_loss,
            reason = "sample rates are far below 2^24"
        )]
        let half_rate = (rate >> 1) as f32;
        Self {
            samples: samples.into(),
            pyramid: pyramid.into(),
            half_rate,
            len: length,
        }
    }

    /// Aggregates statistics over `[start, end)` in $O(\log(\text{end}-\text{start}))$ using the
    /// precomputed mipmap pyramid across all levels so unaligned edges never scan more than
    /// `PYRAMID_LEVELS[0]` raw samples.
    #[must_use]
    pub fn query_range(&self, start: usize, end: usize) -> WaveformBucket {
        let mut out = WaveformBucket::default();
        let end = end.min(self.len);
        if start >= end {
            return out;
        }
        let sample_end = end.min(self.samples.len());
        if start < sample_end {
            self.query_level(PYRAMID_LEVELS.len() - 1, start, sample_end, &mut out);
        }
        if end > sample_end {
            let silent = end - sample_end.max(start);
            if let Ok(count) = u32::try_from(silent) {
                out.push_zeros(count);
            }
        }
        out
    }

    fn query_level(&self, level_index: usize, start: usize, end: usize, out: &mut WaveformBucket) {
        if start >= end {
            return;
        }
        let block = PYRAMID_LEVELS[level_index];
        let blocks = &self.pyramid[level_index];
        let first_block = start.div_ceil(block);
        let last_block = (end / block).min(blocks.len());
        if first_block < last_block {
            let head_end = first_block * block;
            let tail_start = last_block * block;
            if level_index > 0 {
                self.query_level(level_index - 1, start, head_end, out);
            } else {
                for &s in &self.samples[start..head_end] {
                    out.push(i16_to_f32(s));
                }
            }
            for b in &blocks[first_block..last_block] {
                out.merge(b);
            }
            if level_index > 0 {
                self.query_level(level_index - 1, tail_start, end, out);
            } else {
                for &s in &self.samples[tail_start..end] {
                    out.push(i16_to_f32(s));
                }
            }
        } else if level_index > 0 {
            self.query_level(level_index - 1, start, end, out);
        } else {
            for &s in &self.samples[start..end] {
                out.push(i16_to_f32(s));
            }
        }
    }

    /// Entries the pane may read.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether there is nothing to read.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The entry at `index`; 0 past the decoded samples.
    #[must_use]
    pub fn sample(&self, index: usize) -> f32 {
        self.samples.get(index).copied().map_or(0.0, i16_to_f32)
    }

    /// Index of the entry at `seconds` into the music, as Margrete computes it: twice the
    /// stored half rate times the time, truncated.
    #[must_use]
    pub fn index_at(&self, seconds: f64) -> i32 {
        let scaled = f64::from(self.half_rate) * seconds;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "truncated to an index as Margrete does"
        )]
        let index = (scaled + scaled) as i32;
        index
    }
}

/// Builds the multi-resolution mipmap pyramid at [`PYRAMID_LEVELS`] samples per bucket.
///
/// Level 0 aggregates raw `i16` samples in blocks of 256; each higher level merges 4 blocks from
/// the previous level in $O(N)$ total time.
fn build_pyramid(samples: &[i16]) -> Vec<Box<[WaveformBucket]>> {
    let mut levels: Vec<Box<[WaveformBucket]>> = Vec::with_capacity(PYRAMID_LEVELS.len());
    let base = PYRAMID_LEVELS[0];
    let finest: Vec<WaveformBucket> = samples
        .chunks_exact(base)
        .map(|chunk| {
            let mut b = WaveformBucket::default();
            for &s in chunk {
                b.push(i16_to_f32(s));
            }
            b
        })
        .collect();
    levels.push(finest.into_boxed_slice());
    for pair in PYRAMID_LEVELS.windows(2) {
        let ratio = pair[1] / pair[0];
        let previous = levels.last().expect("level 0 was pushed");
        let next: Vec<WaveformBucket> = previous
            .chunks_exact(ratio)
            .map(|chunk| {
                let mut b = WaveformBucket::default();
                for child in chunk {
                    b.merge(child);
                }
                b
            })
            .collect();
        levels.push(next.into_boxed_slice());
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vector_is_twice_the_samples_with_silence_after_them() {
        let wave = Waveform::from_mono(vec![0.5, -0.5, 0.25], 44_100);
        assert_eq!(wave.len(), 6);
        assert!((wave.sample(1) + 0.5).abs() < f32::EPSILON);
        assert!(wave.sample(4).abs() < f32::EPSILON);
        assert_eq!(wave.index_at(1.0), 44_100);
        assert_eq!(wave.index_at(0.5), 22_050);
    }

    #[test]
    fn an_odd_rate_loses_its_last_sample_per_second() {
        let wave = Waveform::from_mono(vec![0.0; 4], 11_025);
        assert_eq!(wave.index_at(1.0), 11_024);
    }

    #[test]
    fn the_flac_fixture_decodes_to_one_channel() {
        let flac = include_bytes!("../../test-data/sine-1s.flac").to_vec();
        let wave = Waveform::decode(Decoder::from_bytes(flac).expect("the FLAC file decodes"));
        assert!(!wave.is_empty());
        assert!((0..wave.len()).any(|index| wave.sample(index) != 0.0));
    }

    #[test]
    fn query_range_matches_raw_scan_across_levels_and_silence() {
        #[expect(clippy::cast_precision_loss, reason = "small test index")]
        let samples: Vec<f32> = (0..10_000).map(|i| ((i as f32) * 0.037).sin()).collect();
        let wave = Waveform::from_mono(samples, 44_100);
        for (start, end) in [
            (0, 50),
            (13, 300),
            (77, 2500),
            (123, 9999),
            (9000, 12_500),
            (11_000, 15_000),
        ] {
            let fast = wave.query_range(start, end);
            let mut exact = WaveformBucket::default();
            for i in start..end.min(wave.len()) {
                exact.push(wave.sample(i));
            }
            assert_eq!(
                fast.positive_count, exact.positive_count,
                "pos_count mismatch for {start}..{end}"
            );
            assert_eq!(
                fast.negative_count, exact.negative_count,
                "neg_count mismatch for {start}..{end}"
            );
            assert!(
                (fast.min - exact.min).abs() < 1e-6,
                "min mismatch for {start}..{end}"
            );
            assert!(
                (fast.max - exact.max).abs() < 1e-6,
                "max mismatch for {start}..{end}"
            );
            assert!(
                (fast.positive_sum - exact.positive_sum).abs() < 1e-6,
                "pos_sum mismatch for {start}..{end}"
            );
            assert!(
                (fast.negative_sum - exact.negative_sum).abs() < 1e-6,
                "neg_sum mismatch for {start}..{end}"
            );
            assert!(
                (fast.positive_squared - exact.positive_squared).abs() < 1e-6,
                "pos_sq mismatch for {start}..{end}"
            );
            assert!(
                (fast.negative_squared - exact.negative_squared).abs() < 1e-6,
                "neg_sq mismatch for {start}..{end}"
            );
        }
    }
}
