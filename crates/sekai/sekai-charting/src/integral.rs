//! Closed-form and quadrature integrals of eased timescale curves.
//!
//! A port of the reference engine's `timescale_math` in `f64`. A timescale
//! change eases the note speed from `v0` to `v1` over `[start, end]`.
//! Integrating that speed gives scroll distance. Every function here matches
//! the reference's piece splits so rounding behaves alike.

// Rust guideline compliant 2026-10-09

use std::f64::consts::{LN_2, PI};

use crate::ease::{Ease, Family, Mode};

/// Simpson's rule handles pieces narrower than this share of the curve.
///
/// Very short pieces would otherwise subtract two nearly equal integrals.
const QUADRATURE_WIDTH: f64 = 1.0 / 64.0;

/// The ease-in integral of `family` from 0 to `y`.
fn in_integral(family: Family, y: f64) -> f64 {
    match family {
        Family::Quad => y.powi(3) / 3.0,
        Family::Sine => y - (y * PI / 2.0).sin() * 2.0 / PI,
        Family::Cubic => y.powi(4) / 4.0,
        Family::Quart => y.powi(5) / 5.0,
        Family::Quint => y.powi(6) / 6.0,
        Family::Exponential => (10.0f64.mul_add(y, -10.0).exp2() - (-10.0f64).exp2()) / (10.0 * LN_2),
        Family::Circ => y - f64::midpoint(y * y.mul_add(-y, 1.0).sqrt(), y.asin()),
        Family::Back | Family::Elastic | Family::Step => 0.0,
    }
}

/// The ease-in integral of `family` over the whole unit interval.
fn in_integral_total(family: Family) -> f64 {
    match family {
        Family::Quad => 1.0 / 3.0,
        Family::Sine => 1.0 - 2.0 / PI,
        Family::Cubic => 1.0 / 4.0,
        Family::Quart => 1.0 / 5.0,
        Family::Quint => 1.0 / 6.0,
        Family::Exponential => (1.0 - (-10.0f64).exp2()) / (10.0 * LN_2),
        Family::Circ => 1.0 - PI / 4.0,
        Family::Back | Family::Elastic | Family::Step => 0.0,
    }
}

/// The integral of the easing curve from 0 to `u`, holding 1 past the end.
fn ease_integral(ease: Ease, u: f64) -> f64 {
    let extra = (u - 1.0).max(0.0);
    let u = u.clamp(0.0, 1.0);
    let (Some(family), Some(mode)) = (ease.family(), ease.mode()) else {
        return if ease == Ease::Linear {
            u * u / 2.0 + extra
        } else {
            extra
        };
    };
    let total = in_integral_total(family);
    let (base, scale, y) = match mode {
        Mode::In => (0.0, 1.0, u),
        Mode::Out => (u - total, 1.0, 1.0 - u),
        Mode::InOut if u <= 0.5 => (0.0, 0.25, 2.0 * u),
        Mode::InOut => (u - 0.5, 0.25, 2.0 - 2.0 * u),
        Mode::OutIn if u <= 0.5 => (u / 2.0 - total / 4.0, 0.25, 1.0 - 2.0 * u),
        Mode::OutIn => (0.25 - total / 4.0 + (u - 0.5) / 2.0, 0.25, 2.0 * u - 1.0),
    };
    base + scale * in_integral(family, y) + extra
}

/// Whether a combined ease splits its curve at the midpoint.
fn is_combined(ease: Ease) -> bool {
    matches!(ease.mode(), Some(Mode::InOut | Mode::OutIn))
}

/// The speed at time `t` of a change easing from `v0` to `v1`.
pub fn speed_at(v0: f64, v1: f64, ease: Ease, start: f64, end: f64, t: f64) -> f64 {
    if ease.is_in_step() || t <= start {
        return v0;
    }
    if t >= end {
        return v1;
    }
    let u = (t - start) / (end - start);
    // Reverse falling curves for precision; keep the original midpoint value.
    if v1 < v0 && u != 0.5 {
        let u = (end - t) / (end - start);
        return v1 + (v0 - v1) * ease.complement().at(u);
    }
    v0 + (v1 - v0) * ease.at(u)
}

/// Mirrors a falling curve so it rises, for less rounding error.
fn rising(
    v0: f64,
    v1: f64,
    ease: Ease,
    span: f64,
    left: f64,
    right: f64,
) -> (f64, f64, Ease, f64, f64) {
    if v1 < v0 {
        (v1, v0, ease.complement(), span - right, span - left)
    } else {
        (v0, v1, ease, left, right)
    }
}

/// A quadratic ease; linear and ease-in extrapolate like the reference.
fn quadratic_ease(ease: Ease, u: f64) -> f64 {
    match ease {
        Ease::Linear => u,
        Ease::InQuad => u * u,
        _ => ease.at(u),
    }
}

/// One quadratic piece by Simpson's 1:4:1 rule, which is exact for quadratics.
fn quadratic_piece(
    v0: f64,
    v1: f64,
    ease: Ease,
    span: f64,
    left: f64,
    right: f64,
    width: f64,
) -> f64 {
    let (v0, v1, ease, left, right) = rising(v0, v1, ease, span, left, right);
    let first = left / span;
    let middle = first + width / span * 0.5;
    let last = right / span;
    let average = (quadratic_ease(ease, first)
        + 4.0 * quadratic_ease(ease, middle)
        + quadratic_ease(ease, last))
        / 6.0;
    width * (v0 + (v1 - v0) * average)
}

/// One piece of a non-quadratic curve, by quadrature or closed form.
fn piece(v0: f64, v1: f64, ease: Ease, span: f64, left: f64, right: f64, width: f64) -> f64 {
    let (v0, v1, ease, left, right) = rising(v0, v1, ease, span, left, right);
    let first = left / span;
    let last = right / span;
    let sampled = ease.value() <= Ease::OutInQuad.value()
        || (Ease::InCubic.value()..=Ease::OutInCubic.value()).contains(&ease.value())
        || width <= span * QUADRATURE_WIDTH;
    let average = if sampled {
        let half = (last - first) * 0.5;
        (ease.at(first) + 4.0 * ease.at(first + half) + ease.at(first + 2.0 * half)) / 6.0
    } else {
        (ease_integral(ease, last) - ease_integral(ease, first)) * span / width
    };
    width * (v0 + (v1 - v0) * average)
}

/// Integrates the eased speed over `[left, right]`, signed by direction.
///
/// The change runs from `start` to `end` and eases `v0` into `v1`.
pub fn integrate(v0: f64, v1: f64, ease: Ease, start: f64, end: f64, left: f64, right: f64) -> f64 {
    if ease == Ease::None || ease.value() > Ease::OutInQuad.value() {
        return integrate_eased(v0, v1, ease, start, end, left, right);
    }
    if start == end || left == right {
        return 0.0;
    }
    let (left, right, sign) = if left > right {
        (right, left, -1.0)
    } else {
        (left, right, 1.0)
    };
    let span = end - start;
    let (low, high) = (left - start, right - start);
    let midpoint = span * 0.5;
    if is_combined(ease) && low < midpoint && midpoint < high {
        let first = quadratic_piece(v0, v1, ease, span, low, midpoint, midpoint - low);
        let last = quadratic_piece(v0, v1, ease, span, midpoint, high, high - midpoint);
        return sign * (first + last);
    }
    sign * quadratic_piece(v0, v1, ease, span, low, high, high - low)
}

/// Integrates any ease, without the quadratic fast path of [`integrate`].
pub fn integrate_eased(
    v0: f64,
    v1: f64,
    ease: Ease,
    start: f64,
    end: f64,
    left: f64,
    right: f64,
) -> f64 {
    if start == end || left == right {
        return 0.0;
    }
    let (left, right, sign) = if left > right {
        (right, left, -1.0)
    } else {
        (left, right, 1.0)
    };
    let width = right - left;
    let span = end - start;
    let (low, high) = (left - start, right - start);
    let midpoint = span * 0.5;
    if ease.is_step() {
        return sign
            * match ease {
                Ease::OutStep => width * v1,
                Ease::OutInStep => width * (v0 + v1) * 0.5,
                Ease::InOutStep => {
                    let before = (high.min(midpoint) - low).max(0.0);
                    before * v0 + (width - before) * v1
                }
                _ => width * v0,
            };
    }
    if is_combined(ease) && low < midpoint && midpoint < high {
        let first = piece(v0, v1, ease, span, low, midpoint, midpoint - low);
        let last = piece(v0, v1, ease, span, midpoint, high, high - midpoint);
        return sign * (first + last);
    }
    sign * piece(v0, v1, ease, span, low, high, high - low)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows of `ease v0 v1 left right integral speed` from the Python engine.
    const REFERENCE: &str = include_str!("../../test-data/integral_reference.txt");

    #[test]
    fn matches_python_reference() {
        let mut rows = 0;
        for line in REFERENCE.lines() {
            let f: Vec<f64> = line.split(' ').map(|s| s.parse().unwrap()).collect();
            let ease = Ease::from_value(f[0] as i64).unwrap();
            let (v0, v1, l, r) = (f[1], f[2], f[3], f[4]);
            let area = integrate(v0, v1, ease, 0.0, 1.0, l, r);
            let speed = speed_at(v0, v1, ease, 0.0, 1.0, l);
            assert!((area - f[5]).abs() <= 1e-12, "{line}: integral {area}");
            assert!((speed - f[6]).abs() <= 1e-12, "{line}: speed {speed}");
            rows += 1;
        }
        assert!(rows > 1000);
    }

    #[test]
    fn closed_form_agrees_with_quadrature() {
        for ease in Ease::ALL
            .into_iter()
            .filter(|e| e.overshoot() == 0.0 && !e.is_step())
        {
            let exact = integrate_eased(1.0, 3.0, ease, 0.0, 1.0, 0.2, 0.9);
            let n = 20_000;
            let sum: f64 = (0..n)
                .map(|i| {
                    let t = 0.2 + 0.7 * (f64::from(i) + 0.5) / f64::from(n);
                    speed_at(1.0, 3.0, ease, 0.0, 1.0, t)
                })
                .sum::<f64>()
                * 0.7
                / f64::from(n);
            assert!((exact - sum).abs() < 1e-6, "{ease}: {exact} vs {sum}");
        }
    }
}
