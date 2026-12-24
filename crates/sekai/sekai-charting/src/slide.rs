//! Slide connector and attached-note interpolation.
//!
//! Ports the reference engine's connector fractions: a connector between two chain notes is
//! eased by its head's `connectorEase`, and an attached note sits on the ease curve between its
//! non-attached chain neighbours at the fraction its time gives.

// Rust guideline compliant 2026-10-09

use crate::ease::{Ease, lerp, safe_unlerp, safe_unlerp_clamped};

/// Eases a connector endpoint fraction, pinning the ends so steps keep notes in place.
#[must_use]
pub fn endpoint_ease(ease: Ease, fraction: f64) -> f64 {
    if fraction <= 0.0 {
        0.0
    } else if fraction >= 1.0 {
        1.0
    } else {
        ease.at(fraction)
    }
}

/// Lane interpolation fraction at `fraction` along a connector piece.
///
/// `head` and `tail` are the piece's endpoint fractions on the whole eased span: 0 and 1 for
/// a plain connector, or an attached note's own fraction.
#[must_use]
pub fn interpolation_fraction(ease: Ease, head: f64, tail: f64, fraction: f64) -> f64 {
    if ease.is_in_step() {
        return 0.0;
    }
    safe_unlerp(
        endpoint_ease(ease, head),
        endpoint_ease(ease, tail),
        ease.at(lerp(head, tail, fraction)),
        fraction,
    )
}

/// Time fraction and lane interpolation fraction of a connector piece at time `t`.
#[must_use]
pub fn fractions(ease: Ease, head: (f64, f64), tail: (f64, f64), t: f64) -> (f64, f64) {
    let (head_time, head_fraction) = head;
    let (tail_time, tail_fraction) = tail;
    let fraction = safe_unlerp_clamped(head_time, tail_time, t, 0.5);
    (fraction, interpolation_fraction(ease, head_fraction, tail_fraction, fraction))
}

/// One end of an attachment span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    /// Beat as authored.
    pub beat: f64,
    /// Hit time in seconds.
    pub time: f64,
    /// Lane.
    pub lane: f64,
    /// Half-width.
    pub size: f64,
    /// Elevation.
    pub elevation: f64,
}

/// Where a note at `time` (and `elevation`) sits between `head` and `tail`, from 0 to 1.
///
/// Spans whose ends share a beat interpolate by elevation instead of time.
#[must_use]
pub fn attach_fraction(head: &Anchor, tail: &Anchor, time: f64, elevation: f64) -> f64 {
    if head.beat == tail.beat {
        safe_unlerp_clamped(head.elevation, tail.elevation, elevation, 0.5)
    } else {
        safe_unlerp_clamped(head.time, tail.time, time, 0.5)
    }
}

/// Lane and half-width of a note attached at `fraction` between `head` and `tail`.
#[must_use]
pub fn attach(ease: Ease, head: &Anchor, tail: &Anchor, fraction: f64) -> (f64, f64) {
    let eased = ease.at(fraction);
    (
        lerp(head.lane, tail.lane, eased),
        lerp(head.size, tail.size, eased).max(0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_connector_follows_ease() {
        for ease in [Ease::Linear, Ease::InQuad, Ease::OutCubic, Ease::InOutSine] {
            for i in 0..=10 {
                let x = f64::from(i) / 10.0;
                assert!(
                    (interpolation_fraction(ease, 0.0, 1.0, x) - ease.at(x)).abs() < 1e-12,
                    "{ease:?} {x}"
                );
            }
        }
        assert_eq!(interpolation_fraction(Ease::None, 0.0, 1.0, 0.7), 0.0);
    }

    #[test]
    fn split_pieces_trace_one_curve() {
        // A note attached at 0.4 splits a span; each piece must land on the whole curve.
        let ease = Ease::InOutQuad;
        let split = 0.4;
        for i in 0..=10 {
            let x = f64::from(i) / 10.0;
            let first = lerp(0.0, ease.at(split), interpolation_fraction(ease, 0.0, split, x));
            assert!((first - ease.at(split * x)).abs() < 1e-12);
            let second = lerp(ease.at(split), 1.0, interpolation_fraction(ease, split, 1.0, x));
            assert!((second - ease.at(lerp(split, 1.0, x))).abs() < 1e-12);
        }
    }

    #[test]
    fn attach_uses_time_or_elevation() {
        let head = Anchor {
            beat: 1.0,
            time: 1.0,
            lane: -2.0,
            size: 1.0,
            elevation: 0.0,
        };
        let tail = Anchor {
            beat: 2.0,
            time: 3.0,
            lane: 2.0,
            size: 3.0,
            elevation: 1.0,
        };
        let fraction = attach_fraction(&head, &tail, 2.0, 0.0);
        assert_eq!(fraction, 0.5);
        assert_eq!(attach(Ease::Linear, &head, &tail, fraction), (0.0, 2.0));
        let flat = Anchor { beat: 1.0, ..tail };
        assert_eq!(attach_fraction(&head, &flat, 9.0, 0.25), 0.25);
    }
}
