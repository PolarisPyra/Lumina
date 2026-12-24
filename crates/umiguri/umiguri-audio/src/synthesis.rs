//! Sounds made for the effects UMIGURI ships as silent placeholders.

// Rust guideline compliant 2026-12-24

use std::f32::consts::TAU;

use lumina_audio::{OUTPUT_RATE, SoundSample};

/// Peak of every made sound.
const PEAK: f32 = 0.85;
/// Seconds a sound takes to reach its level, which keeps its start from clicking.
const ATTACK_SECONDS: f32 = 0.0004;
/// Samples over which a sound fades out at its end.
const TAIL_SAMPLES: u16 = 96;

const EX_TAP_MILLISECONDS: usize = 110;
const FLICK_MILLISECONDS: usize = 80;
const STEP_MILLISECONDS: usize = 30;
const AIR_CRUSH_MILLISECONDS: usize = 110;

const MILLISECONDS_PER_SECOND: usize = 1000;

/// Partials of the ExTAP chime and the noise under it. Levels are relative: [`render`] sets the peak.
mod ex_tap_tone {
    pub const FIRST_HERTZ: f32 = 1760.0;
    pub const FIRST_LEVEL: f32 = 0.45;
    pub const SECOND_HERTZ: f32 = 2637.0;
    pub const SECOND_LEVEL: f32 = 0.35;
    pub const THIRD_HERTZ: f32 = 3520.0;
    pub const THIRD_LEVEL: f32 = 0.25;
    pub const DECAY_SECONDS: f32 = 0.036;
    pub const NOISE_DECAY_SECONDS: f32 = 0.012;
    pub const NOISE_LEVEL: f32 = 0.22;
}

/// The FLICK sweep and the noise under it.
mod flick_tone {
    pub const DECAY_SECONDS: f32 = 0.022;
    pub const LEVEL: f32 = 0.6;
    pub const NOISE_DECAY_SECONDS: f32 = 0.018;
    pub const NOISE_LEVEL: f32 = 0.35;
}

/// Partials of the step tick.
mod step_tone {
    pub const FIRST_HERTZ: f32 = 2200.0;
    pub const FIRST_LEVEL: f32 = 0.6;
    pub const SECOND_HERTZ: f32 = 3300.0;
    pub const SECOND_LEVEL: f32 = 0.4;
    pub const DECAY_SECONDS: f32 = 0.007;
}

/// Partials of the AIR-CRUSH chord.
mod air_crush_tone {
    pub const FIRST_HERTZ: f32 = 1318.5;
    pub const FIRST_LEVEL: f32 = 0.45;
    pub const SECOND_HERTZ: f32 = 1975.5;
    pub const SECOND_LEVEL: f32 = 0.35;
    pub const THIRD_HERTZ: f32 = 2637.0;
    pub const THIRD_LEVEL: f32 = 0.25;
    pub const DECAY_SECONDS: f32 = 0.038;
}

/// Noise seeds; any other nonzero values would do, but these keep the sounds as they were.
const EX_TAP_NOISE: u32 = 0x9e37_79b9 ^ 0x85eb_ca6b_u32.wrapping_mul(2);
const FLICK_NOISE: u32 = 0x9e37_79b9 ^ 0x85eb_ca6b_u32.wrapping_mul(3);

/// A bright chime with a breath of noise.
pub(crate) fn ex_tap() -> SoundSample {
    let mut noise = Noise(EX_TAP_NOISE);
    render(EX_TAP_MILLISECONDS, |t| {
        let chime = sine(ex_tap_tone::FIRST_HERTZ, t) * ex_tap_tone::FIRST_LEVEL + sine(ex_tap_tone::SECOND_HERTZ, t) * ex_tap_tone::SECOND_LEVEL + sine(ex_tap_tone::THIRD_HERTZ, t) * ex_tap_tone::THIRD_LEVEL;
        chime * decay(t, ex_tap_tone::DECAY_SECONDS) + noise.next() * decay(t, ex_tap_tone::NOISE_DECAY_SECONDS) * ex_tap_tone::NOISE_LEVEL
    })
}

/// A tone sweeping up over noise.
pub(crate) fn flick() -> SoundSample {
    /// Frequencies the sweep starts at and rises by, in hertz, and the seconds it takes.
    const SWEEP: (f32, f32, f32) = (1400.0, 3600.0, 0.055);
    let mut noise = Noise(FLICK_NOISE);
    let mut phase = 0.0_f32;
    render(FLICK_MILLISECONDS, |t| {
        let (start, rise, seconds) = SWEEP;
        phase += TAU * (start + rise * (t / seconds).min(1.0)) / sample_rate();
        phase.sin() * decay(t, flick_tone::DECAY_SECONDS) * flick_tone::LEVEL + noise.next() * decay(t, flick_tone::NOISE_DECAY_SECONDS) * flick_tone::NOISE_LEVEL
    })
}

/// A short tick.
pub(crate) fn step() -> SoundSample {
    render(STEP_MILLISECONDS, |t| {
        (sine(step_tone::FIRST_HERTZ, t) * step_tone::FIRST_LEVEL + sine(step_tone::SECOND_HERTZ, t) * step_tone::SECOND_LEVEL) * decay(t, step_tone::DECAY_SECONDS)
    })
}

/// A ringing chord.
pub(crate) fn air_crush() -> SoundSample {
    render(AIR_CRUSH_MILLISECONDS, |t| {
        let chord = sine(air_crush_tone::FIRST_HERTZ, t) * air_crush_tone::FIRST_LEVEL + sine(air_crush_tone::SECOND_HERTZ, t) * air_crush_tone::SECOND_LEVEL + sine(air_crush_tone::THIRD_HERTZ, t) * air_crush_tone::THIRD_LEVEL;
        chord * decay(t, air_crush_tone::DECAY_SECONDS)
    })
}

/// `wave` of the time in seconds, for a duration, with soft ends and its peak at [`PEAK`].
fn render(milliseconds: usize, mut wave: impl FnMut(f32) -> f32) -> SoundSample {
    let length = OUTPUT_RATE as usize * milliseconds / MILLISECONDS_PER_SECOND;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a sound is a few thousand samples"
    )]
    let samples = (0..length)
        .map(|i| {
            let t = i as f32 / sample_rate();
            let attack = (t / ATTACK_SECONDS).min(1.0);
            let tail = ((length - i) as f32 / f32::from(TAIL_SAMPLES)).min(1.0);
            wave(t) * attack * tail
        })
        .collect();
    SoundSample::new(samples, 1, OUTPUT_RATE).with_peak(PEAK)
}

#[expect(clippy::cast_precision_loss, reason = "the rate is exact in f32")]
const fn sample_rate() -> f32 {
    OUTPUT_RATE as f32
}

fn sine(hertz: f32, t: f32) -> f32 {
    (TAU * hertz * t).sin()
}

/// A level falling to 1/e every `seconds`.
fn decay(t: f32, seconds: f32) -> f32 {
    (-t / seconds).exp()
}

/// Xorshift noise in -1 to 1.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        #[expect(clippy::cast_precision_loss, reason = "noise needs no exact values")]
        let unit = self.0 as f32 / u32::MAX as f32;
        unit * 2.0 - 1.0
    }
}
