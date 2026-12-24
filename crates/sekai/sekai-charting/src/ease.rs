//! The 42 easing curves of SEKAI level data and the helpers built on them.
//!
//! Every curve is a port of the Sonolus runtime's `ease_*` functions (Penner's forms with the
//! input clamped to `[0, 1]`), which the Next-SEKAI engine uses for connectors, timescale
//! transitions, camera and stage events. The tests compare every curve against values the
//! Python reference produced.
//!
//! [`Ease::NONE`](Ease::None) and the step family hold a value and jump; [`Ease::at`] gives
//! their held value at a point, and [`event_progress`] gives the in-out step's jump with the
//! reference's rounding tolerance.

// Rust guideline compliant 2026-10-09

use std::f64::consts::PI;
use std::fmt;

/// Back easing's overshoot constant (Penner's `c1`).
const BACK_C1: f64 = 1.701_58;
/// `c1 + 1`, the cubic coefficient of the back curves.
const BACK_C3: f64 = BACK_C1 + 1.0;
/// `c1 * 1.525`, the in-out back overshoot.
const BACK_C2: f64 = BACK_C1 * 1.525;
/// Angular frequency of the in and out elastic curves (`2π / 3`).
const ELASTIC_C4: f64 = 2.0 * PI / 3.0;
/// Angular frequency of the in-out elastic curve (`2π / 4.5`).
const ELASTIC_C5: f64 = 2.0 * PI / 4.5;
/// Number of eases.
const EASE_COUNT: usize = 42;
/// Value of the first ease that has a [`Family`]; from here on the values run family by family.
const FIRST_FAMILY_VALUE: u8 = 2;
/// Eases per [`Family`], one for each [`Mode`].
const MODES_PER_FAMILY: u8 = 4;
/// How far an elastic ease leaves `[0, 1]` at most.
const ELASTIC_OVERSHOOT: f64 = 0.374;
/// How far a back ease leaves `[0, 1]` at most.
const BACK_OVERSHOOT: f64 = 0.101;
/// Power of two of the relative tolerance around the jump of [`Ease::InOutStep`].
///
/// The reference engine runs in f32: 2^-21 relative covers its rounding near the jump.
const JUMP_TOLERANCE_EXPONENT: i32 = -21;
/// The tolerance around the jump is at most the event's length divided by this.
const JUMP_TOLERANCE_LENGTH_DIVISOR: f64 = 8.0;
/// Endpoints closer than this have no usable interval between them.
const SMALLEST_INTERVAL: f64 = 1e-6;

/// An easing curve, as level data stores it in `ease` and `connectorEase` fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Ease {
    /// Holds the start value; the same as [`Ease::InStep`].
    #[default]
    None = 0,
    /// Straight interpolation.
    Linear = 1,
    /// In quad.
    InQuad = 2,
    /// Out quad.
    OutQuad = 3,
    /// In-out quad.
    InOutQuad = 4,
    /// Out-in quad.
    OutInQuad = 5,
    /// In sine.
    InSine = 6,
    /// Out sine.
    OutSine = 7,
    /// In-out sine.
    InOutSine = 8,
    /// Out-in sine.
    OutInSine = 9,
    /// In cubic.
    InCubic = 10,
    /// Out cubic.
    OutCubic = 11,
    /// In-out cubic.
    InOutCubic = 12,
    /// Out-in cubic.
    OutInCubic = 13,
    /// In quart.
    InQuart = 14,
    /// Out quart.
    OutQuart = 15,
    /// In-out quart.
    InOutQuart = 16,
    /// Out-in quart.
    OutInQuart = 17,
    /// In quint.
    InQuint = 18,
    /// Out quint.
    OutQuint = 19,
    /// In-out quint.
    InOutQuint = 20,
    /// Out-in quint.
    OutInQuint = 21,
    /// In expo.
    InExponential = 22,
    /// Out expo.
    OutExponential = 23,
    /// In-out expo.
    InOutExponential = 24,
    /// Out-in expo.
    OutInExponential = 25,
    /// In circ.
    InCirc = 26,
    /// Out circ.
    OutCirc = 27,
    /// In-out circ.
    InOutCirc = 28,
    /// Out-in circ.
    OutInCirc = 29,
    /// In back.
    InBack = 30,
    /// Out back.
    OutBack = 31,
    /// In-out back.
    InOutBack = 32,
    /// Out-in back.
    OutInBack = 33,
    /// In elastic.
    InElastic = 34,
    /// Out elastic.
    OutElastic = 35,
    /// In-out elastic.
    InOutElastic = 36,
    /// Out-in elastic.
    OutInElastic = 37,
    /// In step.
    InStep = 38,
    /// Out step.
    OutStep = 39,
    /// In-out step.
    InOutStep = 40,
    /// Out-in step.
    OutInStep = 41,
}

/// The shape shared by the four modes of a curved ease.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    /// `x²`.
    Quad,
    /// Quarter sine wave.
    Sine,
    /// `x³`.
    Cubic,
    /// `x⁴`.
    Quart,
    /// `x⁵`.
    Quint,
    /// `2^(10x - 10)`.
    Exponential,
    /// Quarter circle.
    Circ,
    /// Cubic with overshoot.
    Back,
    /// Decaying oscillation.
    Elastic,
    /// Held value with a jump.
    Step,
}

/// Which end of the curve is slow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Slow start.
    In,
    /// Slow end.
    Out,
    /// Slow at both ends.
    InOut,
    /// Slow in the middle.
    OutIn,
}

impl Ease {
    /// Every ease in value order.
    pub const ALL: [Self; EASE_COUNT] = [
        Self::None,
        Self::Linear,
        Self::InQuad,
        Self::OutQuad,
        Self::InOutQuad,
        Self::OutInQuad,
        Self::InSine,
        Self::OutSine,
        Self::InOutSine,
        Self::OutInSine,
        Self::InCubic,
        Self::OutCubic,
        Self::InOutCubic,
        Self::OutInCubic,
        Self::InQuart,
        Self::OutQuart,
        Self::InOutQuart,
        Self::OutInQuart,
        Self::InQuint,
        Self::OutQuint,
        Self::InOutQuint,
        Self::OutInQuint,
        Self::InExponential,
        Self::OutExponential,
        Self::InOutExponential,
        Self::OutInExponential,
        Self::InCirc,
        Self::OutCirc,
        Self::InOutCirc,
        Self::OutInCirc,
        Self::InBack,
        Self::OutBack,
        Self::InOutBack,
        Self::OutInBack,
        Self::InElastic,
        Self::OutElastic,
        Self::InOutElastic,
        Self::OutInElastic,
        Self::InStep,
        Self::OutStep,
        Self::InOutStep,
        Self::OutInStep,
    ];

    /// The ease stored as `value`, or `None` outside `0..=41`.
    #[must_use]
    pub const fn from_value(value: i64) -> Option<Self> {
        Some(match value {
            0 => Self::None,
            1 => Self::Linear,
            2 => Self::InQuad,
            3 => Self::OutQuad,
            4 => Self::InOutQuad,
            5 => Self::OutInQuad,
            6 => Self::InSine,
            7 => Self::OutSine,
            8 => Self::InOutSine,
            9 => Self::OutInSine,
            10 => Self::InCubic,
            11 => Self::OutCubic,
            12 => Self::InOutCubic,
            13 => Self::OutInCubic,
            14 => Self::InQuart,
            15 => Self::OutQuart,
            16 => Self::InOutQuart,
            17 => Self::OutInQuart,
            18 => Self::InQuint,
            19 => Self::OutQuint,
            20 => Self::InOutQuint,
            21 => Self::OutInQuint,
            22 => Self::InExponential,
            23 => Self::OutExponential,
            24 => Self::InOutExponential,
            25 => Self::OutInExponential,
            26 => Self::InCirc,
            27 => Self::OutCirc,
            28 => Self::InOutCirc,
            29 => Self::OutInCirc,
            30 => Self::InBack,
            31 => Self::OutBack,
            32 => Self::InOutBack,
            33 => Self::OutInBack,
            34 => Self::InElastic,
            35 => Self::OutElastic,
            36 => Self::InOutElastic,
            37 => Self::OutInElastic,
            38 => Self::InStep,
            39 => Self::OutStep,
            40 => Self::InOutStep,
            41 => Self::OutInStep,
            _ => return None,
        })
    }

    /// The ease for a level-data number; fractional or unknown values read as [`Ease::None`].
    #[must_use]
    pub fn from_f64(value: f64) -> Self {
        if value.fract() != 0.0 {
            return Self::None;
        }
        Self::from_value(value as i64).unwrap_or_default()
    }

    /// The value level data stores.
    #[must_use]
    pub const fn value(self) -> u8 {
        self as u8
    }

    /// The family, or `None` for [`Ease::None`] and [`Ease::Linear`].
    #[must_use]
    pub const fn family(self) -> Option<Family> {
        let index = self as u8;
        if index < FIRST_FAMILY_VALUE {
            return None;
        }
        Some(match (index - FIRST_FAMILY_VALUE) / MODES_PER_FAMILY {
            0 => Family::Quad,
            1 => Family::Sine,
            2 => Family::Cubic,
            3 => Family::Quart,
            4 => Family::Quint,
            5 => Family::Exponential,
            6 => Family::Circ,
            7 => Family::Back,
            8 => Family::Elastic,
            _ => Family::Step,
        })
    }

    /// The mode, or `None` for [`Ease::None`] and [`Ease::Linear`].
    #[must_use]
    pub const fn mode(self) -> Option<Mode> {
        let index = self as u8;
        if index < FIRST_FAMILY_VALUE {
            return None;
        }
        Some(match (index - FIRST_FAMILY_VALUE) % MODES_PER_FAMILY {
            0 => Mode::In,
            1 => Mode::Out,
            2 => Mode::InOut,
            _ => Mode::OutIn,
        })
    }

    /// Whether the ease is a smooth curve from quad through elastic.
    #[must_use]
    pub const fn is_curved(self) -> bool {
        let index = self as u8;
        index >= Self::InQuad as u8 && index <= Self::OutInElastic as u8
    }

    /// Whether the ease holds a value and jumps ([`Ease::None`] or a step).
    #[must_use]
    pub const fn is_step(self) -> bool {
        matches!(self, Self::None) || self as u8 >= Self::InStep as u8
    }

    /// Whether the ease holds its start value to the end.
    #[must_use]
    pub const fn is_in_step(self) -> bool {
        matches!(self, Self::None | Self::InStep)
    }

    /// An upper bound on how far the curve leaves `[0, 1]`.
    #[must_use]
    pub const fn overshoot(self) -> f64 {
        match self.family() {
            Some(Family::Elastic) => ELASTIC_OVERSHOOT,
            Some(Family::Back) => BACK_OVERSHOOT,
            _ => 0.0,
        }
    }

    /// The ease that draws the same curve with the endpoints swapped.
    ///
    /// In and out modes trade places, [`Ease::None`] becomes [`Ease::OutStep`], and the
    /// symmetric modes are their own complement.
    #[must_use]
    pub fn complement(self) -> Self {
        if self == Self::None {
            return Self::OutStep;
        }
        match self.mode() {
            Some(Mode::In) => Self::from_value(i64::from(self.value()) + 1).unwrap_or(self),
            Some(Mode::Out) => Self::from_value(i64::from(self.value()) - 1).unwrap_or(self),
            _ => self,
        }
    }

    /// The curve's value at `x`, which is clamped to `[0, 1]`.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per ease, mirroring the reference table"
    )]
    #[must_use]
    pub fn at(self, x: f64) -> f64 {
        if self.is_step() {
            return step_at(self, x);
        }
        let x = x.clamp(0.0, 1.0);
        match self {
            Self::InQuad => x * x,
            Self::OutQuad => 1.0 - (1.0 - x).powi(2),
            Self::InOutQuad => {
                if x < 0.5 {
                    2.0 * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(2) / 2.0
                }
            }
            Self::OutInQuad => {
                if x < 0.5 {
                    (1.0 - (1.0 - 2.0 * x).powi(2)) / 2.0
                } else {
                    (2.0 * x - 1.0).powi(2) / 2.0 + 0.5
                }
            }
            Self::InSine => 1.0 - (x * PI / 2.0).cos(),
            Self::OutSine => (x * PI / 2.0).sin(),
            Self::InOutSine => -((PI * x).cos() - 1.0) / 2.0,
            Self::OutInSine => {
                if x < 0.5 {
                    (PI * x).sin() / 2.0
                } else {
                    1.0 - (PI * x).sin() / 2.0
                }
            }
            Self::InCubic => x.powi(3),
            Self::OutCubic => 1.0 - (1.0 - x).powi(3),
            Self::InOutCubic => {
                if x < 0.5 {
                    4.0 * x.powi(3)
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
                }
            }
            Self::OutInCubic => {
                if x < 0.5 {
                    (1.0 - (1.0 - 2.0 * x).powi(3)) / 2.0
                } else {
                    (2.0 * x - 1.0).powi(3) / 2.0 + 0.5
                }
            }
            Self::InQuart => x.powi(4),
            Self::OutQuart => 1.0 - (1.0 - x).powi(4),
            Self::InOutQuart => {
                if x < 0.5 {
                    8.0 * x.powi(4)
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(4) / 2.0
                }
            }
            Self::OutInQuart => {
                if x < 0.5 {
                    (1.0 - (1.0 - 2.0 * x).powi(4)) / 2.0
                } else {
                    (2.0 * x - 1.0).powi(4) / 2.0 + 0.5
                }
            }
            Self::InQuint => x.powi(5),
            Self::OutQuint => 1.0 - (1.0 - x).powi(5),
            Self::InOutQuint => {
                if x < 0.5 {
                    16.0 * x.powi(5)
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(5) / 2.0
                }
            }
            Self::OutInQuint => {
                if x < 0.5 {
                    (1.0 - (1.0 - 2.0 * x).powi(5)) / 2.0
                } else {
                    (2.0 * x - 1.0).powi(5) / 2.0 + 0.5
                }
            }
            Self::InExponential => {
                if x == 0.0 {
                    0.0
                } else {
                    2f64.powf(10.0 * x - 10.0)
                }
            }
            Self::OutExponential => {
                if x == 1.0 {
                    1.0
                } else {
                    1.0 - 2f64.powf(-10.0 * x)
                }
            }
            Self::InOutExponential => {
                if x == 0.0 || x == 1.0 {
                    x
                } else if x < 0.5 {
                    2f64.powf(20.0 * x - 10.0) / 2.0
                } else {
                    (2.0 - 2f64.powf(-20.0 * x + 10.0)) / 2.0
                }
            }
            Self::OutInExponential => {
                if x == 0.0 || x == 1.0 {
                    x
                } else if x < 0.5 {
                    (1.0 - 2f64.powf(-20.0 * x)) / 2.0
                } else {
                    2f64.powf(20.0 * x - 20.0) / 2.0 + 0.5
                }
            }
            Self::InCirc => 1.0 - (1.0 - x * x).sqrt(),
            Self::OutCirc => (1.0 - (x - 1.0).powi(2)).sqrt(),
            Self::InOutCirc => {
                if x < 0.5 {
                    (1.0 - (1.0 - (2.0 * x).powi(2)).sqrt()) / 2.0
                } else {
                    f64::midpoint((1.0 - (2.0 * x - 2.0).powi(2)).sqrt(), 1.0)
                }
            }
            Self::OutInCirc => {
                if x < 0.5 {
                    (1.0 - (2.0 * x - 1.0).powi(2)).sqrt() / 2.0
                } else {
                    (1.0 - (1.0 - (2.0 * x - 1.0).powi(2)).sqrt()) / 2.0 + 0.5
                }
            }
            Self::InBack => BACK_C3 * x.powi(3) - BACK_C1 * x * x,
            Self::OutBack => 1.0 + BACK_C3 * (x - 1.0).powi(3) + BACK_C1 * (x - 1.0).powi(2),
            Self::InOutBack => {
                if x < 0.5 {
                    (2.0 * x).powi(2) * ((BACK_C2 + 1.0) * 2.0 * x - BACK_C2) / 2.0
                } else {
                    f64::midpoint(
                        (2.0 * x - 2.0).powi(2) * ((BACK_C2 + 1.0) * (2.0 * x - 2.0) + BACK_C2),
                        2.0,
                    )
                }
            }
            Self::OutInBack => {
                if x < 0.5 {
                    (1.0 + BACK_C3 * (2.0 * x - 1.0).powi(3) + BACK_C1 * (2.0 * x - 1.0).powi(2))
                        / 2.0
                } else {
                    (BACK_C3 * (2.0 * x - 1.0).powi(3) - BACK_C1 * (2.0 * x - 1.0).powi(2)) / 2.0
                        + 0.5
                }
            }
            Self::InElastic => {
                if x == 0.0 || x == 1.0 {
                    x
                } else {
                    -(2f64.powf(10.0 * x - 10.0)) * ((x * 10.0 - 10.75) * ELASTIC_C4).sin()
                }
            }
            Self::OutElastic => {
                if x == 0.0 || x == 1.0 {
                    x
                } else {
                    2f64.powf(-10.0 * x) * ((x * 10.0 - 0.75) * ELASTIC_C4).sin() + 1.0
                }
            }
            Self::InOutElastic => {
                if x == 0.0 || x == 1.0 {
                    x
                } else if x < 0.5 {
                    -(2f64.powf(20.0 * x - 10.0) * ((20.0 * x - 11.125) * ELASTIC_C5).sin()) / 2.0
                } else {
                    2f64.powf(-20.0 * x + 10.0) * ((20.0 * x - 11.125) * ELASTIC_C5).sin() / 2.0
                        + 1.0
                }
            }
            Self::OutInElastic => {
                if x < 0.5 {
                    if x == 0.0 {
                        0.0
                    } else {
                        2f64.powf(-20.0 * x) * ((20.0 * x - 0.75) * ELASTIC_C4).sin() / 2.0 + 0.5
                    }
                } else if x == 1.0 {
                    1.0
                } else {
                    -(2f64.powf(10.0 * (2.0 * x - 1.0) - 10.0))
                        * ((20.0 * x - 20.75) * ELASTIC_C4).sin()
                        / 2.0
                        + 0.5
                }
            }
            // Linear; None and the steps returned above.
            _ => x,
        }
    }

    /// The curve's English name as an editor shows it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        LABELS[self as usize]
    }
}

impl fmt::Display for Ease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

const LABELS: [&str; EASE_COUNT] = [
    "None",
    "Linear",
    "In Quad",
    "Out Quad",
    "In-Out Quad",
    "Out-In Quad",
    "In Sine",
    "Out Sine",
    "In-Out Sine",
    "Out-In Sine",
    "In Cubic",
    "Out Cubic",
    "In-Out Cubic",
    "Out-In Cubic",
    "In Quart",
    "Out Quart",
    "In-Out Quart",
    "Out-In Quart",
    "In Quint",
    "Out Quint",
    "In-Out Quint",
    "Out-In Quint",
    "In Expo",
    "Out Expo",
    "In-Out Expo",
    "Out-In Expo",
    "In Circ",
    "Out Circ",
    "In-Out Circ",
    "Out-In Circ",
    "In Back",
    "Out Back",
    "In-Out Back",
    "Out-In Back",
    "In Elastic",
    "Out Elastic",
    "In-Out Elastic",
    "Out-In Elastic",
    "In Step",
    "Out Step",
    "In-Out Step",
    "Out-In Step",
];

/// Steps keep their held value at 0 and 1 and outside the interval.
fn step_at(ease: Ease, x: f64) -> f64 {
    if x < 0.0 {
        return 0.0;
    }
    if x > 1.0 {
        return 1.0;
    }
    match ease {
        Ease::OutStep => 1.0,
        Ease::InOutStep => {
            if x < 0.5 {
                0.0
            } else {
                1.0
            }
        }
        Ease::OutInStep => 0.5,
        _ => 0.0,
    }
}

/// Progress of an event eased from `t_a` to `t_b`, at time `t`.
///
/// For [`Ease::InOutStep`] the jump is at the midpoint; times within rounding error of it count
/// as on it unless `exact`, and `right_limit` picks which side of the jump a time on it reads.
#[must_use]
pub fn event_progress(
    ease: Ease,
    t: f64,
    t_a: f64,
    t_b: f64,
    right_limit: bool,
    exact: bool,
) -> f64 {
    if ease == Ease::InOutStep {
        let jump = f64::midpoint(t_a, t_b);
        let tolerance = if exact {
            0.0
        } else {
            (jump.abs().max(1.0) * 2f64.powi(JUMP_TOLERANCE_EXPONENT)).min((t_b - t_a) / JUMP_TOLERANCE_LENGTH_DIVISOR)
        };
        return if right_limit {
            f64::from(u8::from(t >= jump - tolerance))
        } else {
            f64::from(u8::from(t > jump + tolerance))
        };
    }
    ease.at((t - t_a) / (t_b - t_a))
}

/// The range an eased value from `a` to `b` can reach, overshoot included.
#[must_use]
pub fn eased_range(a: f64, b: f64, ease: Ease) -> (f64, f64) {
    let margin = ease.overshoot() * (b - a).abs();
    (a.min(b) - margin, a.max(b) + margin)
}

/// Where `x` lies between `a` and `b`, or `fallback` when they are within 1e-6.
#[must_use]
pub fn safe_unlerp(a: f64, b: f64, x: f64, fallback: f64) -> f64 {
    if (a - b).abs() < SMALLEST_INTERVAL {
        fallback
    } else {
        (x - a) / (b - a)
    }
}

/// [`safe_unlerp`] clamped to `[0, 1]`.
#[must_use]
pub fn safe_unlerp_clamped(a: f64, b: f64, x: f64, fallback: f64) -> f64 {
    if (a - b).abs() < SMALLEST_INTERVAL {
        fallback
    } else {
        ((x - a) / (b - a)).clamp(0.0, 1.0)
    }
}

/// Linear interpolation from `a` to `b` by `t`.
#[must_use]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference values from the Python engine (`crates/sekai/test-data/ease_reference.txt`): one line per
    /// ease of `value x0 y0 x1 y1 ...`.
    const REFERENCE: &str = include_str!("../../test-data/ease_reference.txt");

    #[test]
    fn matches_python_reference() {
        let mut checked = 0;
        for line in REFERENCE.lines() {
            let mut parts = line
                .split_whitespace()
                .map(|p| p.parse::<f64>().expect("number"));
            let ease = Ease::from_f64(parts.next().expect("ease"));
            let values: Vec<f64> = parts.collect();
            for pair in values.chunks(2) {
                let got = ease.at(pair[0]);
                assert!(
                    (got - pair[1]).abs() < 1e-12,
                    "{ease:?} at {}: {got} vs {}",
                    pair[0],
                    pair[1]
                );
                checked += 1;
            }
        }
        assert!(checked > 1000);
    }

    #[test]
    fn complements_pair_up() {
        for ease in Ease::ALL {
            assert_eq!(
                ease.complement().complement(),
                if ease == Ease::None {
                    Ease::InStep
                } else {
                    ease
                },
                "{ease:?}"
            );
        }
        assert_eq!(Ease::InQuad.complement(), Ease::OutQuad);
        assert_eq!(Ease::OutStep.complement(), Ease::InStep);
    }

    #[test]
    fn classifies() {
        assert_eq!(Ease::OutInElastic.family(), Some(Family::Elastic));
        assert_eq!(Ease::OutInElastic.mode(), Some(Mode::OutIn));
        assert_eq!(Ease::InOutStep.family(), Some(Family::Step));
        assert!(Ease::None.is_in_step() && Ease::InStep.is_in_step());
        assert!(!Ease::Linear.is_step());
        assert_eq!(Ease::from_f64(2.5), Ease::None);
        assert_eq!(Ease::from_f64(41.0), Ease::OutInStep);
    }
}
