//! Sounds held decoded in memory.

// Rust guideline compliant 2026-12-24

use std::num::NonZero;
use std::sync::Arc;

use crate::decoder::Decoder;

/// Peak at or below which a file counts as silent: UMIGURI ships such files as placeholders.
const SILENT_PEAK: f32 = 0.01;
/// Peak below which a buffer is left as it is rather than scaled up.
const NORMALIZABLE_PEAK: f32 = 1e-6;
const MILLISECONDS_PER_SECOND: u64 = 1000;

/// A decoded sound. Clones share the samples.
#[derive(Debug, Clone)]
pub struct SoundSample {
    /// Interleaved samples.
    pub samples: Arc<[f32]>,
    /// Interleaved channels.
    pub channels: NonZero<u16>,
    /// Frames per second.
    pub rate: NonZero<u32>,
}

impl SoundSample {
    /// Interleaved `samples` as a sound; a channel count or rate of 0 counts as 1.
    #[must_use]
    pub fn new(samples: Vec<f32>, channels: u16, rate: u32) -> Self {
        Self {
            samples: samples.into(),
            channels: NonZero::new(channels).unwrap_or(NonZero::<u16>::MIN),
            rate: NonZero::new(rate).unwrap_or(NonZero::<u32>::MIN),
        }
    }

    /// Decodes a file held in memory, or `None` when it cannot be decoded or is silent.
    #[must_use]
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let decoder = Decoder::from_bytes(bytes.to_vec()).ok()?;
        let (channels, rate) = (decoder.channels(), decoder.sample_rate());
        let samples: Arc<[f32]> = decoder.collect();
        (peak(&samples) > SILENT_PEAK).then_some(Self {
            samples,
            channels,
            rate,
        })
    }

    /// The same sound with its peak at `target`.
    #[must_use]
    pub fn with_peak(&self, target: f32) -> Self {
        let mut samples = self.samples.to_vec();
        normalize_peak(&mut samples, target);
        Self {
            samples: samples.into(),
            ..*self
        }
    }

    /// The largest magnitude of the samples.
    #[must_use]
    pub fn peak(&self) -> f32 {
        peak(&self.samples)
    }

    /// How long the sound plays, in whole milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> u32 {
        let frames = self.samples.len() / usize::from(self.channels.get());
        u32::try_from(frames as u64 * MILLISECONDS_PER_SECOND / u64::from(self.rate.get())).unwrap_or(u32::MAX)
    }

    /// Whether there is nothing to play.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// The samples as interleaved stereo at `rate` frames per second.
    #[must_use]
    pub fn stereo_at(&self, rate: u32) -> Vec<f32> {
        crate::resample_to_stereo(&self.samples, self.channels.get(), self.rate.get(), rate)
    }
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0_f32, |peak, &s| peak.max(s.abs()))
}

/// Scales `samples` so their peak magnitude equals `target` (leaving all-zero buffers alone).
pub fn normalize_peak(samples: &mut [f32], target: f32) {
    let peak = peak(samples);
    if peak > NORMALIZABLE_PEAK {
        let gain = target / peak;
        for sample in samples {
            *sample *= gain;
        }
    }
}

/// The front pair of interleaved `samples` of `channels` channels, frame by frame; a mono frame
/// goes to both sides.
pub(crate) fn stereo_frames(
    mut samples: impl Iterator<Item = f32>,
    channels: usize,
) -> impl Iterator<Item = [f32; 2]> {
    std::iter::from_fn(move || {
        let l = samples.next()?;
        let r = if channels == 1 { l } else { samples.next()? };
        for _ in 2..channels {
            samples.next()?;
        }
        Some([l, r])
    })
}
