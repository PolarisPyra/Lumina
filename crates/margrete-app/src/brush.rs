//! Tap-run brush (port only): a Pen drag with Alt held that puts a short note at each snap step
//! between the press and the pointer, in a lane pattern.
//!
//! The press sets the start lane and the pointer the end lane. Each pattern places note `i` of
//! `n` as follows, with lanes counted at the left edge of the note:
//!
//! - **Stair** walks from the start lane toward the end lane by the lane step, bouncing back at
//!   either; with both lanes equal it bounces between the field edges.
//! - **Trill** alternates between the start and the end lane, or the start lane and one step
//!   over when they are equal.
//! - **Jack** follows the drag line, rounded to the lane step from the start lane, so a straight
//!   drag repeats one lane.
//! - **Alternate** is Jack for even notes and its mirror across the field centre for odd ones,
//!   as two hands moving in step.
//!
//! With taper on, the width shrinks evenly from the Pen width at the first note to 1 at the last.

// Rust guideline compliant 2026-10-09

use margrete_model::FIELD_LANES;

/// Lane pattern of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pattern {
    /// Walks across and back.
    #[default]
    Stair,
    /// Two lanes in turn.
    Trill,
    /// Follows the drag.
    Jack,
    /// Follows the drag, every other note mirrored.
    Alternate,
}

impl Pattern {
    /// Every pattern, in the order Space cycles through them.
    pub const ALL: [Self; 4] = [Self::Stair, Self::Trill, Self::Jack, Self::Alternate];

    /// English and Japanese names.
    #[must_use]
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Stair => ("Stair", "階段"),
            Self::Trill => ("Trill", "トリル"),
            Self::Jack => ("Jack", "縦連"),
            Self::Alternate => ("Alternate", "交互"),
        }
    }

    /// The pattern after this one.
    #[must_use]
    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

/// Settings of the brush, kept for the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brush {
    /// Lane pattern.
    pub pattern: Pattern,
    /// Lanes between neighbouring positions, from 1 to [`MAX_STEP`].
    pub step: i32,
    /// Whether the width shrinks along the run.
    pub taper: bool,
}

/// Largest lane step.
pub const MAX_STEP: i32 = 8;

impl Default for Brush {
    fn default() -> Self {
        Self { pattern: Pattern::Stair, step: 2, taper: false }
    }
}

/// One note of a run: left lane, width and tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    /// Left lane.
    pub x: i32,
    /// Width in lanes.
    pub width: i32,
    /// Tick.
    pub tick: i32,
}

/// Reflects `pos` into `lo..=hi`, as a walk bouncing between them.
fn bounce(pos: i32, lo: i32, hi: i32) -> i32 {
    let span = hi - lo;
    if span <= 0 {
        return lo;
    }
    let offset = (pos - lo).rem_euclid(2 * span);
    lo + if offset > span { 2 * span - offset } else { offset }
}

impl Brush {
    /// The notes of a run over `ticks`, in order from the press, for a drag from lane `from` to
    /// lane `to` (fractional, at the pointer) with the Pen width `width`.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::many_single_char_names,
        reason = "lanes, widths and runs are small numbers; the names follow the module docs"
    )]
    #[must_use]
    pub fn run(self, ticks: &[i32], from: f32, to: f32, width: i32) -> Vec<Stamp> {
        let n = ticks.len();
        let width = width.clamp(1, FIELD_LANES);
        let left = |lane: f32| ((lane - width as f32 * 0.5).round() as i32).clamp(0, FIELD_LANES - width);
        let (a, b) = (left(from), left(to));
        let step = self.step.clamp(1, MAX_STEP);
        let (lo, hi) = if a == b { (0, FIELD_LANES - width) } else { (a.min(b), a.max(b)) };
        let direction = if b < a { -1 } else { 1 };
        let other = if a != b {
            b
        } else if a + step <= FIELD_LANES - width {
            a + step
        } else {
            a - step
        };
        (0..n)
            .map(|i| {
                let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
                let along = a + (((b - a) as f32 * t / step as f32).round() as i32) * step;
                let i = i32::try_from(i).unwrap_or(i32::MAX);
                let x = match self.pattern {
                    Pattern::Stair => bounce(a + i * step * direction, lo, hi),
                    Pattern::Trill => {
                        if i % 2 == 0 {
                            a
                        } else {
                            other
                        }
                    }
                    Pattern::Jack => along,
                    Pattern::Alternate => {
                        if i % 2 == 0 {
                            along
                        } else {
                            FIELD_LANES - width - along
                        }
                    }
                };
                let w = if self.taper { (width as f32 + (1 - width) as f32 * t).round() as i32 } else { width };
                // A tapered note stays centred on the lane the full width would cover.
                let x = if self.taper { x + (width - w) / 2 } else { x };
                Stamp { x: x.clamp(0, FIELD_LANES - w), width: w, tick: ticks[usize::try_from(i).unwrap_or(0)] }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lanes(brush: Brush, n: i32, from: f32, to: f32, width: i32) -> Vec<i32> {
        let ticks: Vec<i32> = (0..n).map(|i| i * 120).collect();
        brush.run(&ticks, from, to, width).iter().map(|s| s.x).collect()
    }

    #[test]
    fn stair_bounces_between_the_drag_lanes() {
        let brush = Brush { pattern: Pattern::Stair, step: 2, taper: false };
        // Width 2: lane 1.0 is left lane 0, lane 7.0 is left lane 6.
        assert_eq!(lanes(brush, 7, 1.0, 7.0, 2), [0, 2, 4, 6, 4, 2, 0]);
        assert_eq!(lanes(brush, 4, 7.0, 1.0, 2), [6, 4, 2, 0]);
    }

    #[test]
    fn trill_jack_and_alternate() {
        let trill = Brush { pattern: Pattern::Trill, ..Brush::default() };
        assert_eq!(lanes(trill, 4, 1.0, 9.0, 2), [0, 8, 0, 8]);
        assert_eq!(lanes(trill, 3, 1.0, 1.0, 2), [0, 2, 0]);
        let jack = Brush { pattern: Pattern::Jack, step: 1, taper: false };
        assert_eq!(lanes(jack, 3, 5.0, 5.0, 2), [4, 4, 4]);
        assert_eq!(lanes(jack, 3, 1.0, 9.0, 2), [0, 4, 8]);
        let alternate = Brush { pattern: Pattern::Alternate, step: 1, taper: false };
        assert_eq!(lanes(alternate, 4, 1.0, 1.0, 2), [0, 14, 0, 14]);
    }

    #[test]
    fn taper_narrows_to_one_lane() {
        let brush = Brush { pattern: Pattern::Jack, step: 1, taper: true };
        let ticks = [0, 120, 240, 360];
        let widths: Vec<i32> = brush.run(&ticks, 8.0, 8.0, 4).iter().map(|s| s.width).collect();
        assert_eq!(widths, [4, 3, 2, 1]);
    }

    #[test]
    fn patterns_cycle() {
        assert_eq!(Pattern::Alternate.next(), Pattern::Stair);
    }
}
