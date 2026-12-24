//! Note brush (port only): a Pen drag with Alt held that puts a short note at each snap step
//! between the press and the pointer, in a lane pattern. An Eraser drag with Alt held is the
//! erase brush: it removes the short notes along the drag.
//!
//! The press sets the start lane and the pointer the end lane. Each pattern places note `i` of
//! `n` as follows, with lanes counted at the left edge of the note:
//!
//! - **Stair** walks from the start lane toward the end lane by the lane step, bouncing back at
//!   either; with both lanes equal it bounces between the field edges.
//! - **Trill** alternates between the start and the end lane, or the start lane and one step
//!   over when they are equal.
//! - **Jack** follows the path the pointer took, rounded to the lane step from the start lane,
//!   so a straight drag repeats one lane and a curved one draws the curve.
//! - **Alternate** is Jack for even notes and its mirror across the field centre for odd ones,
//!   as two hands moving in step.
//! - **Waterfall** starts every note on the lane line nearest the press and gives the first one
//!   the lanes from there to the pointer, or the Pen width while the pointer is on that line. The
//!   others narrow evenly from it, note `i` taking `first * (n - i) / n` lanes; they reach right,
//!   or left when the pointer is left of the press. The lane step and taper do not apply.
//!
//! With taper on, the width shrinks evenly from the Pen width at the first note to 1 at the last.
//! Mirrored flips the whole run across the field centre.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::FIELD_LANES;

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
    /// Narrows evenly from a first note as wide as the drag.
    Waterfall,
}

impl Pattern {
    /// Every pattern, in the order Space cycles through them.
    pub const ALL: [Self; 5] = [
        Self::Stair,
        Self::Trill,
        Self::Jack,
        Self::Alternate,
        Self::Waterfall,
    ];

    /// English and Japanese names.
    #[must_use]
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Stair => ("Stair", "階段"),
            Self::Trill => ("Trill", "トリル"),
            Self::Jack => ("Jack", "縦連"),
            Self::Alternate => ("Alternate", "交互"),
            Self::Waterfall => ("Waterfall", "滝"),
        }
    }

    /// The pattern after this one.
    #[must_use]
    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// Position in [`Self::ALL`], as the preferences store it.
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&p| p == self).unwrap_or(0)
    }

    /// The pattern at `index` in [`Self::ALL`], or the default for any other number.
    #[must_use]
    pub fn from_index(index: i32) -> Self {
        usize::try_from(index)
            .ok()
            .and_then(|i| Self::ALL.get(i).copied())
            .unwrap_or_default()
    }
}

/// Settings of the brush, kept in the preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brush {
    /// Lane pattern.
    pub pattern: Pattern,
    /// Lanes between neighbouring positions, from 1 to [`MAX_STEP`].
    pub step: i32,
    /// Whether the width shrinks along the run.
    pub taper: bool,
    /// Whether the run is flipped across the field centre.
    pub mirrored: bool,
    /// Whether a brushed note replaces the short notes it lands on; otherwise it is left out.
    pub replace: bool,
}

/// Largest lane step.
pub const MAX_STEP: i32 = 8;

impl Default for Brush {
    fn default() -> Self {
        Self {
            pattern: Pattern::Stair,
            step: 2,
            taper: false,
            mirrored: false,
            replace: false,
        }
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

/// Reflects `position` into `low..=high`, as a walk bouncing between them.
fn bounce(position: i32, low: i32, high: i32) -> i32 {
    let span = high - low;
    if span <= 0 {
        return low;
    }
    let offset = (position - low).rem_euclid(2 * span);
    low + if offset > span {
        2 * span - offset
    } else {
        offset
    }
}

/// The lane under the drag `path` (points as fractional lane and tick, in drag order) at `tick`:
/// interpolated on the latest segment that spans the tick, else the lane of the nearest point.
#[must_use]
pub fn lane_on_path(path: &[(f32, i32)], tick: i32) -> f32 {
    let spanning = path.windows(2).rev().find_map(|pair| {
        let [(l0, t0), (l1, t1)] = [pair[0], pair[1]];
        if t0.min(t1) > tick || tick > t0.max(t1) {
            return None;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "ticks of one drag are far below 2^24 apart"
        )]
        let at = if t0 == t1 {
            1.0
        } else {
            (tick - t0) as f32 / (t1 - t0) as f32
        };
        Some(l0 + (l1 - l0) * at)
    });
    spanning.unwrap_or_else(|| {
        path.iter()
            .min_by_key(|(_, t)| (t - tick).abs())
            .map_or(0.0, |&(lane, _)| lane)
    })
}

impl Brush {
    /// The notes of a run over `ticks`, in order from the press, for a drag from lane `from` to
    /// lane `to` (fractional, at the pointer) with the Pen width `width`. `path` holds the lane
    /// of the drag path at each tick of `ticks`; `field` is the first lane and the end of the
    /// lanes notes may take (`0..16`, or `-16..32` on an extended field).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::many_single_char_names,
        reason = "lanes, widths and runs are small numbers; the names follow the module docs"
    )]
    #[must_use]
    pub fn run(
        self,
        ticks: &[i32],
        from: f32,
        to: f32,
        path: &[f32],
        width: i32,
        field: (i32, i32),
    ) -> Vec<Stamp> {
        let n = ticks.len();
        let (first, end) = field;
        let width = width.clamp(1, end - first);
        let left =
            |lane: f32| ((lane - width as f32 * 0.5).round() as i32).clamp(first, end - width);
        let (a, b) = (left(from), left(to));
        let step = self.step.clamp(1, MAX_STEP);
        let (low, high) = if a == b {
            (first, end - width)
        } else {
            (a.min(b), a.max(b))
        };
        let direction = if b < a { -1 } else { 1 };
        let other = if a != b {
            b
        } else if a + step <= end - width {
            a + step
        } else {
            a - step
        };
        if self.pattern == Pattern::Waterfall {
            let anchor = (from.round() as i32).clamp(first, end);
            let reach = (to.round() as i32).clamp(first, end) - anchor;
            let full = if reach == 0 { width } else { reach.abs() };
            return (0..n)
                .map(|i| {
                    let w = ((full * (n - i) as i32) as f32 / n as f32).round().max(1.0) as i32;
                    let x = if reach < 0 { anchor - w } else { anchor };
                    let x = if self.mirrored {
                        FIELD_LANES - w - x
                    } else {
                        x
                    };
                    Stamp {
                        x: x.clamp(first, end - w),
                        width: w,
                        tick: ticks[i],
                    }
                })
                .collect();
        }
        (0..n)
            .map(|i| {
                let t = if n > 1 {
                    i as f32 / (n - 1) as f32
                } else {
                    0.0
                };
                let under = left(path.get(i).copied().unwrap_or(from));
                let along = a + (((under - a) as f32 / step as f32).round() as i32) * step;
                let i = i32::try_from(i).unwrap_or(i32::MAX);
                let x = match self.pattern {
                    Pattern::Stair => bounce(a + i * step * direction, low, high),
                    Pattern::Trill => {
                        if i % 2 == 0 {
                            a
                        } else {
                            other
                        }
                    }
                    // Waterfall runs are worked out above.
                    Pattern::Jack | Pattern::Waterfall => along,
                    Pattern::Alternate => {
                        if i % 2 == 0 {
                            along
                        } else {
                            FIELD_LANES - width - along
                        }
                    }
                };
                let w = if self.taper {
                    (width as f32 + (1 - width) as f32 * t).round() as i32
                } else {
                    width
                };
                // A tapered note stays centred on the lane the full width would cover.
                let x = if self.taper { x + (width - w) / 2 } else { x };
                let x = if self.mirrored {
                    FIELD_LANES - w - x
                } else {
                    x
                };
                Stamp {
                    x: x.clamp(first, end - w),
                    width: w,
                    tick: ticks[usize::try_from(i).unwrap_or(0)],
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lanes(brush: Brush, n: i32, from: f32, to: f32, width: i32) -> Vec<i32> {
        let ticks: Vec<i32> = (0..n).map(|i| i * 120).collect();
        #[expect(clippy::cast_precision_loss, reason = "small test runs")]
        let path: Vec<f32> = (0..n)
            .map(|i| from + (to - from) * i as f32 / (n - 1).max(1) as f32)
            .collect();
        brush
            .run(&ticks, from, to, &path, width, (0, FIELD_LANES))
            .iter()
            .map(|s| s.x)
            .collect()
    }

    #[test]
    fn stair_bounces_between_the_drag_lanes() {
        let brush = Brush {
            pattern: Pattern::Stair,
            step: 2,
            ..Brush::default()
        };
        // Width 2: lane 1.0 is left lane 0, lane 7.0 is left lane 6.
        assert_eq!(lanes(brush, 7, 1.0, 7.0, 2), [0, 2, 4, 6, 4, 2, 0]);
        assert_eq!(lanes(brush, 4, 7.0, 1.0, 2), [6, 4, 2, 0]);
    }

    #[test]
    fn trill_jack_and_alternate() {
        let trill = Brush {
            pattern: Pattern::Trill,
            ..Brush::default()
        };
        assert_eq!(lanes(trill, 4, 1.0, 9.0, 2), [0, 8, 0, 8]);
        assert_eq!(lanes(trill, 3, 1.0, 1.0, 2), [0, 2, 0]);
        let jack = Brush {
            pattern: Pattern::Jack,
            step: 1,
            ..Brush::default()
        };
        assert_eq!(lanes(jack, 3, 5.0, 5.0, 2), [4, 4, 4]);
        assert_eq!(lanes(jack, 3, 1.0, 9.0, 2), [0, 4, 8]);
        let alternate = Brush {
            pattern: Pattern::Alternate,
            step: 1,
            ..Brush::default()
        };
        assert_eq!(lanes(alternate, 4, 1.0, 1.0, 2), [0, 14, 0, 14]);
    }

    #[test]
    fn taper_narrows_to_one_lane() {
        let brush = Brush {
            pattern: Pattern::Jack,
            step: 1,
            taper: true,
            ..Brush::default()
        };
        let ticks = [0, 120, 240, 360];
        let widths: Vec<i32> = brush
            .run(&ticks, 8.0, 8.0, &[8.0; 4], 4, (0, FIELD_LANES))
            .iter()
            .map(|s| s.width)
            .collect();
        assert_eq!(widths, [4, 3, 2, 1]);
    }

    #[test]
    fn patterns_cycle() {
        assert_eq!(Pattern::Waterfall.next(), Pattern::Stair);
    }
}
