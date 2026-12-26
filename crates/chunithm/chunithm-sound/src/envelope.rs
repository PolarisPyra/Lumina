//! The envelope of one CRI ASR software voice, and how a stopped voice fades out.
//!
//! CRI's ASR voice (vtable `0x1a0a2c8`) mixes every voice in blocks of at most
//! [`ASR_BLOCK_FRAMES`] (`0x13c3ac3`: `min(256, request rounded up to 32)`). Per block it sets
//! the voice gain and ramps from the previous block's gain sample by sample: sample `i` of an
//! `n` sample block gets `g0 + i * (g1 - g0) / n` (`0x13bd16a`).
//!
//! A voice has an envelope generator (EG, `0x13d4f6c`, 0x54 bytes) only when its cue sets an EG
//! parameter (`Op 36`..`Op 40`): the applier `0x138aa93` enables component 14 only then. The EG
//! level is the voice gain:
//!
//! * key-on (`0x13d519a`) starts a delay stage (EG parameter 11, never set by AtomEx) at level 0;
//! * attack rises `0 -> 1`, hold stays at 1, decay falls `1 -> sustain`, then sustain holds;
//! * a stop (`0x13c5dbe` -> `0x13d5127`) starts the release from the level the EG is at, falling
//!   to 0 over `max(release_ms, 5)` ms (`0x19652d8` is `5.0f`), unless it is already releasing;
//! * each stage is `trunc(ms * rate * 0.001)` samples long and its level is
//!   `start + delta * curve(type, pos / len, strength)` (`0x13d4eab`, curve `0x13e0f4c`).
//!
//! A voice with no EG has gain 1; a stop zeroes the gain (`0x13c5164`), so the voice fades to
//! silence over the one block the mixer ramps it in, and ends after it (`0x13c5e05`).
//!
//! The EG is evaluated at block ends and ramped linearly in between. How a server tick's request is
//! split into blocks depends on how much the output ring takes (`0x13c4006`), so the game's block
//! grid is not reproducible; this model evaluates every sample, which is the game's EG exactly for
//! linear curves (every curve in `chu.acb`) away from stage ends, and the steady-state 256-sample
//! block for the stop fade of a voice without an EG.

/// Samples in one full mix block of CRI's ASR (`0x13c3af4`: `mov edx, 0x100`).
pub const ASR_BLOCK_FRAMES: u32 = 256;
/// The rate CRI's ASR mixes at in `chusanApp.exe`.
pub const ASR_RATE: u32 = 48_000;
/// The shortest EG release, in ms (`0x13d5127` clamps to `0x19652d8` = `5.0f`).
pub const MIN_RELEASE_MS: u16 = 5;

/// A CRI EG curve: `curve(type, t, strength)` at `0x13e0f4c`. `t` is clamped to `0..=1` and
/// `strength` to `0..=2`; an unknown type falls back to linear, as the game does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnvelopeCurve {
    pub kind: u8,
    pub strength: f32,
}

impl Default for EnvelopeCurve {
    fn default() -> Self {
        Self::LINEAR
    }
}

/// Curve strengths above this count as this.
const STRONGEST_CURVE_STRENGTH: f32 = 2.0;
impl EnvelopeCurve {
    /// Type 0: a straight line, whatever the strength.
    pub const LINEAR: Self = Self {
        kind: 0,
        strength: 1.0,
    };

    /// The curve at `t`, `0.0` at `t = 0` and `1.0` at `t = 1`.
    #[must_use]
    pub fn evaluate(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let s = self.strength.clamp(0.0, STRONGEST_CURVE_STRENGTH);
        match self.kind {
            // Ease in: `t^2` at strength 1, `t^4` at 2.
            1 if s <= 1.0 => t * (s * t + (1.0 - s)),
            1 => {
                let t2 = t * t;
                t2 * ((s - 1.0) * t2 + (2.0 - s))
            }
            // Ease out: `t(2 - t)` at strength 1.
            2 if s <= 1.0 => t * ((1.0 - t) * s + 1.0),
            2 => {
                let u = (2.0 - t) * t;
                (s * (1.0 - u) + u) * u
            }
            // Ease in and out: smoothstep `t^2(3 - 2t)` at strength 1.
            3 if s <= 1.0 => (t * s * (3.0 - (t + t)) + (1.0 - s)) * t,
            3 => {
                let k = 8.0 - s * 6.0;
                if t <= 0.5 {
                    (k * (0.5 - t) + 2.0) * (t * t)
                } else {
                    let r = 1.0 - t;
                    1.0 - (k * (t - 0.5) + 2.0) * (r * r)
                }
            }
            // Fast at both ends, slow through the middle.
            4 if s <= 1.0 => {
                if t <= 0.5 {
                    ((s + 1.0) - (s + s) * t) * t
                } else {
                    (t + t - 3.0) * (t * s) + s + t
                }
            }
            4 => {
                let a = (t - 1.0) * (t * 4.0);
                let b = a * 0.5;
                if t <= 0.5 {
                    (a - a * s - s) * b
                } else {
                    1.0 - (a - s - a * s) * b
                }
            }
            _ => t,
        }
    }
}

/// The EG parameters of a cue as `chu.acb` sets them, in ms.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnvelopeParameters {
    pub attack_ms: u16,
    pub attack_curve: EnvelopeCurve,
    pub hold_ms: u16,
    pub decay_ms: u16,
    pub decay_curve: EnvelopeCurve,
    /// `0.0..=1.0`; `1.0` when `Op 39` is absent.
    pub sustain: f32,
    pub release_ms: u16,
    pub release_curve: EnvelopeCurve,
}

/// The gain envelope of one voice at one rate, in frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Envelope {
    pub attack: u32,
    pub attack_curve: EnvelopeCurve,
    pub hold: u32,
    pub decay: u32,
    pub decay_curve: EnvelopeCurve,
    pub sustain: f32,
    /// How many frames a stop fades the voice out over.
    pub release: u32,
    pub release_curve: EnvelopeCurve,
}

const MILLISECONDS_PER_SECOND: u64 = 1000;
fn frames(ms: u16, rate: u32) -> u32 {
    u32::try_from(u64::from(ms) * u64::from(rate) / MILLISECONDS_PER_SECOND).unwrap_or(u32::MAX)
}

impl Envelope {
    /// A voice with no EG: gain 1 until a stop, then a linear fade over one full ASR block.
    #[must_use]
    pub fn without_envelope(rate: u32) -> Self {
        let release =
            u32::try_from(u64::from(ASR_BLOCK_FRAMES) * u64::from(rate) / u64::from(ASR_RATE))
                .unwrap_or(u32::MAX)
                .max(1);
        Self {
            attack: 0,
            attack_curve: EnvelopeCurve::LINEAR,
            hold: 0,
            decay: 0,
            decay_curve: EnvelopeCurve::LINEAR,
            sustain: 1.0,
            release,
            release_curve: EnvelopeCurve::LINEAR,
        }
    }

    /// The EG of `parameters` at `rate`, or [`Self::without_envelope`] for none.
    #[must_use]
    pub fn new(parameters: Option<EnvelopeParameters>, rate: u32) -> Self {
        let Some(p) = parameters else {
            return Self::without_envelope(rate);
        };
        Self {
            attack: frames(p.attack_ms, rate),
            attack_curve: p.attack_curve,
            hold: frames(p.hold_ms, rate),
            decay: frames(p.decay_ms, rate),
            decay_curve: p.decay_curve,
            sustain: p.sustain.clamp(0.0, 1.0),
            release: frames(p.release_ms.max(MIN_RELEASE_MS), rate).max(1),
            release_curve: p.release_curve,
        }
    }

    /// Whether the level never moves before a stop.
    #[must_use]
    pub fn is_flat(&self) -> bool {
        self.attack == 0 && self.sustain >= 1.0
    }

    /// The level `frame` frames after key-on, before any stop.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "stage lengths are under 2^24 frames"
    )]
    pub fn level(&self, frame: u32) -> f32 {
        if frame < self.attack {
            return self.attack_curve.evaluate(frame as f32 / self.attack as f32);
        }
        let k = frame - self.attack;
        if k < self.hold {
            return 1.0;
        }
        let k = k - self.hold;
        if k < self.decay {
            let fall = 1.0 - self.sustain;
            return 1.0 - fall * self.decay_curve.evaluate(k as f32 / self.decay as f32);
        }
        self.sustain
    }

    /// The level `k` frames into a release that started at level `from`, or `None` once the
    /// release is over.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "a release is under 2^24 frames")]
    pub fn released(&self, from: f32, k: u32) -> Option<f32> {
        (k < self.release)
            .then(|| from - from * self.release_curve.evaluate(k as f32 / self.release as f32))
    }
}

/// One layer of an SE as a mixer plays it: interleaved stereo and its EG.
#[derive(Clone, Debug)]
pub struct SoundLayer {
    pub stereo: Vec<f32>,
    pub envelope: Envelope,
}

/// The most layers of one SE a play follows the EGs of. `chu.acb`'s note cues have at most two.
pub const MAX_SOUND_LAYERS: usize = 4;

#[cfg(test)]
mod tests {
    use super::{Envelope, EnvelopeCurve, EnvelopeParameters};

    const STRENGTHS: [f32; 7] = [0.0, 0.25, 0.5, 1.0, 1.25, 1.5, 2.0];

    #[test]
    fn every_curve_runs_from_zero_to_one() {
        for kind in 0..=5 {
            for strength in STRENGTHS {
                let c = EnvelopeCurve { kind, strength };
                assert!(c.evaluate(0.0).abs() < 1e-6, "{c:?} at 0");
                assert!((c.evaluate(1.0) - 1.0).abs() < 1e-6, "{c:?} at 1");
                // Out-of-range times clamp, as `0x13e0f4c` does.
                assert!(c.evaluate(-1.0).abs() < 1e-6 && (c.evaluate(2.0) - 1.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn linear_and_unknown_curves_are_the_identity() {
        for kind in [0, 5, 255] {
            for strength in STRENGTHS {
                let c = EnvelopeCurve { kind, strength };
                for i in 0..=16_u8 {
                    let t = f32::from(i) / 16.0;
                    assert!((c.evaluate(t) - t).abs() < 1e-6, "{c:?} at {t}");
                }
            }
        }
    }

    #[test]
    fn curve_strengths_meet_at_one() {
        for kind in 1..=4 {
            let at_one = EnvelopeCurve {
                kind,
                strength: 1.0,
            };
            let above = EnvelopeCurve {
                kind,
                strength: 1.0 + 1e-6,
            };
            for i in 0..=16_u8 {
                let t = f32::from(i) / 16.0;
                assert!(
                    (at_one.evaluate(t) - above.evaluate(t)).abs() < 1e-4,
                    "type {kind} at {t}"
                );
            }
        }
        // Strength 1 of type 3 is smoothstep.
        let smooth = EnvelopeCurve {
            kind: 3,
            strength: 1.0,
        };
        assert!((smooth.evaluate(0.25) - 0.156_25).abs() < 1e-6);
    }

    #[test]
    fn a_voice_without_an_envelope_releases_over_one_block() {
        let envelope = Envelope::without_envelope(48_000);
        assert_eq!(envelope.release, 256);
        assert!(envelope.is_flat());
        assert_eq!(envelope.level(10_000), 1.0);
        assert_eq!(envelope.released(1.0, 0), Some(1.0));
        assert_eq!(envelope.released(1.0, 128), Some(0.5));
        assert_eq!(envelope.released(1.0, 256), None);
        assert_eq!(Envelope::without_envelope(96_000).release, 512);
    }

    #[test]
    fn an_envelope_holds_decays_to_sustain_and_releases_at_least_five_ms() {
        let envelope = Envelope::new(
            Some(EnvelopeParameters {
                hold_ms: 20,
                decay_ms: 100,
                sustain: 0.4,
                release_ms: 2,
                ..EnvelopeParameters::default()
            }),
            48_000,
        );
        assert!(!envelope.is_flat());
        assert_eq!(envelope.level(0), 1.0);
        assert_eq!(envelope.level(959), 1.0);
        assert!((envelope.level(960 + 2400) - 0.7).abs() < 1e-6);
        assert!((envelope.level(960 + 4800) - 0.4).abs() < 1e-6);
        assert!((envelope.level(48_000) - 0.4).abs() < 1e-6);
        assert_eq!(envelope.release, 240);
        assert!((envelope.released(0.4, 120).expect("releasing") - 0.2).abs() < 1e-6);
    }
}
