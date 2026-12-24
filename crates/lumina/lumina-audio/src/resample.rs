//! Sample-rate conversion with a windowed sinc filter.

// Rust guideline compliant 2026-12-24

/// Zero crossings of the resampling kernel on each side of its centre at unity cutoff.
const RESAMPLE_HALF_WIDTH: usize = 32;
/// Fractional positions the resampling kernel is tabulated at (interpolated linearly in between).
const RESAMPLE_PHASES: usize = 256;
/// Upper limit of the zero crossings on each side, reached when reading much faster than the input rate.
const MAXIMUM_HALF_WIDTH: usize = 512;
/// Cutoff as a share of the new Nyquist frequency when reading faster than the input rate.
const CUTOFF_MARGIN: f64 = 0.93;
/// Arguments closer to zero than this take the limit of `sin(x) / x`.
const SINC_ORIGIN: f64 = 1e-9;
/// The Bessel series stops at a term this small relative to the sum.
const BESSEL_PRECISION: f64 = 1e-12;

/// Kaiser window shape of the resampling kernel (about 80 dB of stopband rejection).
const RESAMPLE_KAISER_BETA: f64 = 8.0;

/// Zeroth-order modified Bessel function of the first kind, for the Kaiser window.
fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > sum * BESSEL_PRECISION {
        term *= (x / (2.0 * k)) * (x / (2.0 * k));
        sum += term;
        k += 1.0;
    }
    sum
}

/// The tabulated windowed-sinc filter for one ratio of rates.
pub struct SincKernel {
    /// Taps on each side of the read position.
    pub half: usize,
    table: Vec<f32>,
}

impl SincKernel {
    /// The filter for reading `step` input frames per output frame.
    pub fn new(step: f64) -> Self {
        // Reading faster than the input rate puts the cutoff a little under the new Nyquist, so the
        // transition band ends there instead of straddling it.
        let cutoff = if step > 1.0 { CUTOFF_MARGIN / step } else { 1.0 };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "a few dozen taps"
        )]
        let half =
            ((RESAMPLE_HALF_WIDTH as f64 / cutoff).ceil() as usize).clamp(RESAMPLE_HALF_WIDTH, MAXIMUM_HALF_WIDTH);
        let taps = half * 2;
        let i0_beta = bessel_i0(RESAMPLE_KAISER_BETA);
        // Row `p` holds the taps for a fractional position of `p / RESAMPLE_PHASES`; tap `k` weighs the
        // input frame `floor(pos) - half + 1 + k`.
        let mut table = vec![0.0_f32; (RESAMPLE_PHASES + 1) * taps];
        for (p, row) in table.chunks_exact_mut(taps).enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "small table indices")]
            let fraction = p as f64 / RESAMPLE_PHASES as f64;
            let mut weights = vec![0.0_f64; taps];
            let mut sum = 0.0;
            for (k, w) in weights.iter_mut().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "small table indices")]
                let t = k as f64 - (half as f64 - 1.0) - fraction;
                #[expect(clippy::cast_precision_loss, reason = "small table indices")]
                let u = t / half as f64;
                if u.abs() >= 1.0 {
                    continue;
                }
                let x = std::f64::consts::PI * cutoff * t;
                let sinc = if x.abs() < SINC_ORIGIN { 1.0 } else { x.sin() / x };
                *w = cutoff * sinc * bessel_i0(RESAMPLE_KAISER_BETA * (1.0 - u * u).sqrt())
                    / i0_beta;
                sum += *w;
            }
            for (destination, w) in row.iter_mut().zip(&weights) {
                #[expect(clippy::cast_possible_truncation, reason = "normalized kernel tap")]
                {
                    *destination = (w / sum) as f32;
                }
            }
        }

        Self { half, table }
    }

    /// The `2 * half` weights of the input frames around position `position`.
    pub fn weights(&self, position: f64) -> impl Iterator<Item = f32> + '_ {
        let base = position.floor();
        let table = &self.table;
        let taps = 2 * self.half;
        #[expect(clippy::cast_precision_loss, reason = "phase count is small")]
        let phase = (position - base) * RESAMPLE_PHASES as f64;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "phase is in 0..RESAMPLE_PHASES"
        )]
        let p0 = (phase as usize).min(RESAMPLE_PHASES - 1);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_precision_loss,
            reason = "interpolation weight in 0..1"
        )]
        let blend = (phase - p0 as f64) as f32;
        let row0 = &table[p0 * taps..(p0 + 1) * taps];
        let row1 = &table[(p0 + 1) * taps..(p0 + 2) * taps];
        row0.iter().zip(row1).map(move |(a, b)| a + (b - a) * blend)
    }
}

/// Band-limited resampling of interleaved PCM: output frame `i` is the input at frame `i * step`.
///
/// A Kaiser-windowed sinc whose cutoff drops to the output Nyquist when `step > 1`, so reading faster
/// (a downward rate conversion or an upward pitch shift) does not alias and reading slower does not
/// dull the top octave the way linear interpolation does.
#[must_use]
pub fn resample_interleaved(
    samples: &[f32],
    channels: usize,
    step: f64,
    destination_frames: usize,
) -> Vec<f32> {
    let ch = channels.max(1);
    let source_frames = samples.len() / ch;
    if source_frames == 0 || destination_frames == 0 || !step.is_finite() || step <= 0.0 {
        return Vec::new();
    }
    let kernel = SincKernel::new(step);
    let half = kernel.half;
    let mut out = vec![0.0_f32; destination_frames * ch];
    for (i, frame) in out.chunks_exact_mut(ch).enumerate() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "audio frame index fits well within f64 precision"
        )]
        let position = i as f64 * step;
        let base = position.floor();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "frame index of an in-memory buffer"
        )]
        let first = base as i64 - half as i64 + 1;
        for (k, w) in kernel.weights(position).enumerate() {
            let Ok(source) = usize::try_from(first + k as i64) else {
                continue;
            };
            if source >= source_frames {
                break;
            }
            for (c, accumulated) in frame.iter_mut().enumerate() {
                *accumulated += samples[source * ch + c] * w;
            }
        }
    }
    out
}

/// Resamples interleaved PCM (`source_channels` channels at `source_rate`) into interleaved stereo at `destination_rate`.
#[must_use]
pub fn resample_to_stereo(samples: &[f32], source_channels: u16, source_rate: u32, destination_rate: u32) -> Vec<f32> {
    let ch = usize::from(source_channels.max(1));
    let source_frames = samples.len() / ch;
    if source_frames == 0 || source_rate == 0 || destination_rate == 0 {
        return Vec::new();
    }
    let mut stereo = Vec::with_capacity(source_frames * 2);
    if ch == 1 {
        for &s in samples {
            stereo.push(s);
            stereo.push(s);
        }
    } else {
        for frame in samples.chunks_exact(ch) {
            stereo.push(frame[0]);
            stereo.push(frame[1]);
        }
    }
    if source_rate == destination_rate {
        return stereo;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "frame count of an in-memory buffer"
    )]
    let destination_frames =
        ((source_frames as u64 * u64::from(destination_rate)) / u64::from(source_rate)).max(1) as usize;
    resample_interleaved(
        &stereo,
        2,
        f64::from(source_rate) / f64::from(destination_rate),
        destination_frames,
    )
}

#[cfg(test)]
mod tests {
    use super::resample_to_stereo;


    #[test]
    fn resampling_keeps_the_top_octave_and_rejects_aliases() {
        let tone = |hz: f64, rate: u32| -> Vec<f32> {
            (0..rate / 2)
                .map(|i| (std::f64::consts::TAU * hz * f64::from(i) / f64::from(rate)).sin() as f32)
                .collect()
        };
        let rms = |x: &[f32]| {
            let mid = &x[x.len() / 4..x.len() * 3 / 4];
            let power: f64 = mid.iter().map(|s| f64::from(*s) * f64::from(*s)).sum();
            (power / f64::from(u32::try_from(mid.len()).expect("short test tone"))).sqrt()
        };
        // 15 kHz survives 48k -> 44.1k -> 48k within 0.1 dB (linear interpolation lost about 6 dB).
        let down = resample_to_stereo(&tone(15_000.0, 48_000), 1, 48_000, 44_100);
        let back = resample_to_stereo(&down, 2, 44_100, 48_000);
        let level = 20.0 * (rms(&back) / std::f64::consts::FRAC_1_SQRT_2).log10();
        assert!(level.abs() < 0.1, "15 kHz round trip changed by {level} dB");
        // 23 kHz is above the 22.05 kHz output Nyquist and must not fold back into the band.
        let alias = resample_to_stereo(&tone(23_000.0, 48_000), 1, 48_000, 44_100);
        let alias_decibels = 20.0 * (rms(&alias) / std::f64::consts::FRAC_1_SQRT_2).log10();
        assert!(alias_decibels < -40.0, "alias at {alias_decibels} dB");
        // Same-rate input is only widened to stereo.
        assert_eq!(
            resample_to_stereo(&[0.25, -0.5], 1, 48_000, 48_000),
            vec![0.25, 0.25, -0.5, -0.5]
        );
    }
}