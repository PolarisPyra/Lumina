//! Slide presets of the chart context menu (port only): SLIDE shapes built at the right-click.
//!
//! - **Fan** puts `count` straight slides from the clicked lane to ends spread evenly across
//!   the field, one measure long.
//! - **Braid** puts two slides that cross each snap step, mirrored about the clicked lane, over
//!   an 8-lane band, for one measure.
//! - **Square Wave** puts one slide that holds a lane for a snap step, then jumps to the other
//!   edge of the 8-lane band in an eighth of the step, for one measure. Each landing is a step
//!   point. `zigzag.lua` makes the triangle wave instead.
//!
//! Every slide has the Pen width.

// Rust guideline compliant 2026-10-09

use std::f32::consts::{PI, TAU};

use chunithm_charting::model::FIELD_LANES;

use crate::curved_slide::SampledPoint;

/// Lanes a banded preset spans around the anchor lane.
const BAND: i32 = 8;

/// Height of a `SLIDE` point; see [`SampledPoint::height`].
const SLIDE_HEIGHT: i32 = 200;

/// Sample count for smooth wave slides (`SineWave`, `DoubleWave`).
const WAVE_SAMPLES: i32 = 24;

/// Sample count for smooth S-curve crossover slides (`Crossover`).
const CROSS_SAMPLES: i32 = 8;
/// The jump between two held lanes takes the snap step divided by this.
const JUMPS_PER_SNAP: i32 = 8;

/// Fewest and most lanes a `Staircase` holds.
const MIN_STAIR_STEPS: i32 = 2;
const MAX_STAIR_STEPS: i32 = 8;

/// A shape of the Slide Presets submenu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// This many slides from one point.
    Fan(i32),
    /// Two crossing slides.
    Braid,
    /// One slide jumping between two lanes with flat holds.
    SquareWave,
    /// Rapid triangle-wave sawtooth alternating each snap step.
    ZigZag,
    /// Smooth 2-cycle sine wave across the band.
    SineWave,
    /// Two slides swapping sides once via a smooth S-curve.
    Crossover,
    /// Two mirror slides pinching from edges to center and expanding back.
    Hourglass,
    /// Two mirror slides expanding from center to edges and reconverging.
    Diamond,
    /// Stepped staircase climbing monotonically across the band.
    Staircase,
    /// Two counter-phase smooth sine waves weaving across the band.
    DoubleWave,
}

impl Preset {
    /// The entries of the submenu, in order.
    pub const ALL: [Self; 12] = [
        Self::Fan(3),
        Self::Fan(5),
        Self::Fan(7),
        Self::Braid,
        Self::SquareWave,
        Self::ZigZag,
        Self::SineWave,
        Self::Crossover,
        Self::Hourglass,
        Self::Diamond,
        Self::Staircase,
        Self::DoubleWave,
    ];

    /// English and Japanese labels.
    #[must_use]
    pub fn label(self) -> (String, String) {
        match self {
            Self::Fan(n) => (format!("Fan ({n} slides)"), format!("扇形 ({n} 本)")),
            Self::Braid => ("Braid".to_owned(), "編み込み".to_owned()),
            Self::SquareWave => ("Square Wave".to_owned(), "矩形波".to_owned()),
            Self::ZigZag => ("Zig-Zag".to_owned(), "ジグザグ".to_owned()),
            Self::SineWave => ("Sine Wave".to_owned(), "サイン波".to_owned()),
            Self::Crossover => ("Crossover (X)".to_owned(), "交差 (X)".to_owned()),
            Self::Hourglass => ("Hourglass".to_owned(), "砂時計".to_owned()),
            Self::Diamond => ("Diamond".to_owned(), "ひし形".to_owned()),
            Self::Staircase => ("Staircase".to_owned(), "階段".to_owned()),
            Self::DoubleWave => ("Double Wave".to_owned(), "二重波".to_owned()),
        }
    }
}

/// Where and how large a preset is made.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    /// Clicked lane, fractional, at the centre of the notes.
    pub lane: f32,
    /// First tick.
    pub tick: i32,
    /// Length in ticks, a measure.
    pub length: i32,
    /// Snap interval in ticks.
    pub snap: i32,
    /// Width of each note.
    pub width: i32,
}

impl Place {
    /// Left lane of a note of the place's width centred on `lane`.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "lanes are small"
    )]
    fn left(&self, lane: f32) -> i32 {
        ((lane - self.width as f32 * 0.5).round() as i32).clamp(0, FIELD_LANES - self.width)
    }

    /// The two left lanes of the band around the clicked lane.
    fn band(&self) -> (i32, i32) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_precision_loss,
            reason = "lanes are small"
        )]
        let low = ((self.lane - BAND as f32 * 0.5).round() as i32).clamp(0, FIELD_LANES - BAND);
        (low, (low + BAND - self.width).max(low))
    }

    fn point(&self, x: i32, tick: i32, step: bool) -> SampledPoint {
        SampledPoint {
            x,
            width: self.width,
            tick,
            height: SLIDE_HEIGHT,
            step,
        }
    }
}

/// Samples a smooth slide of `samples` segments over `[start, start + length]`, keeping ticks
/// strictly rising and lanes clamped inside `0..=FIELD_LANES - place.width`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "sample indices and lanes are small"
)]
fn sampled_curve(place: Place, samples: i32, lane_at: impl Fn(f32) -> f32) -> Vec<SampledPoint> {
    let max_x = FIELD_LANES - place.width;
    let mut points = Vec::with_capacity((samples + 1) as usize);
    let mut last_tick = place.tick - 1;
    for i in 0..=samples {
        let t = i as f32 / samples as f32;
        let tick = (place.tick + (place.length * i) / samples).max(last_tick + 1);
        last_tick = tick;
        let x = (lane_at(t).round() as i32).clamp(0, max_x);
        points.push(place.point(x, tick, false));
    }
    points
}

/// The slides of `preset` at `place`, each as its points in tick order.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "dispatches all 12 slide presets cleanly"
)]
pub fn build(preset: Preset, place: Place) -> Vec<Vec<SampledPoint>> {
    let place = Place {
        width: place.width.clamp(1, FIELD_LANES),
        length: place.length.max(2),
        snap: place.snap.clamp(1, place.length.max(2)),
        ..place
    };
    let (start, end) = (place.tick, place.tick + place.length);
    match preset {
        Preset::Fan(count) => {
            let begin = place.left(place.lane);
            let last = FIELD_LANES - place.width;
            (0..count)
                .map(|i| {
                    let x = if count > 1 {
                        (last * i + (count - 1) / 2) / (count - 1)
                    } else {
                        begin
                    };
                    vec![place.point(begin, start, false), place.point(x, end, false)]
                })
                .collect()
        }
        Preset::Braid => {
            let (low, high) = place.band();
            let strand = |first: i32, second: i32| {
                let mut points = Vec::new();
                let mut tick = start;
                let mut k = 0;
                while tick <= end {
                    points.push(place.point(if k % 2 == 0 { first } else { second }, tick, false));
                    tick += place.snap;
                    k += 1;
                }
                if points.last().is_some_and(|p| p.tick < end) {
                    points.push(place.point(if k % 2 == 0 { first } else { second }, end, false));
                }
                points
            };
            vec![strand(low, high), strand(high, low)]
        }
        Preset::SquareWave => {
            let (low, high) = place.band();
            let jump = (place.snap / JUMPS_PER_SNAP).max(1);
            let mut points = vec![place.point(low, start, false)];
            let (mut tick, mut x) = (start + place.snap, low);
            while tick < end {
                points.push(place.point(x, tick - jump, false));
                x = if x == low { high } else { low };
                points.push(place.point(x, tick, true));
                tick += place.snap;
            }
            points.push(place.point(x, end, false));
            vec![points]
        }
        Preset::ZigZag => {
            let (low, high) = place.band();
            let mut points = Vec::new();
            let mut tick = start;
            let mut k = 0;
            while tick < end {
                let x = if k % 2 == 0 { low } else { high };
                points.push(place.point(x, tick, k > 0));
                tick += place.snap;
                k += 1;
            }
            let final_x = if k % 2 == 0 { low } else { high };
            points.push(place.point(final_x, end, false));
            vec![points]
        }
        Preset::SineWave => {
            let (low, high) = place.band();
            #[expect(clippy::cast_precision_loss, reason = "lanes are small")]
            let (center, amplitude) = ((low + high) as f32 * 0.5, (high - low) as f32 * 0.5);
            vec![sampled_curve(place, WAVE_SAMPLES, |t| {
                center + amplitude * (TAU * 2.0 * t).sin()
            })]
        }
        Preset::Crossover => {
            let (low, high) = place.band();
            #[expect(clippy::cast_precision_loss, reason = "lanes are small")]
            let (low_height, high_height) = (low as f32, high as f32);
            let ease = |t: f32| 0.5 - 0.5 * (PI * t).cos();
            let a = sampled_curve(place, CROSS_SAMPLES, |t| low_height + (high_height - low_height) * ease(t));
            let b = sampled_curve(place, CROSS_SAMPLES, |t| high_height + (low_height - high_height) * ease(t));
            vec![a, b]
        }
        Preset::Hourglass => {
            let (low, high) = place.band();
            let mid_x = place.left(place.lane);
            let mid_tick = start + place.length / 2;
            vec![
                vec![
                    place.point(low, start, false),
                    place.point(mid_x, mid_tick, true),
                    place.point(low, end, false),
                ],
                vec![
                    place.point(high, start, false),
                    place.point(mid_x, mid_tick, true),
                    place.point(high, end, false),
                ],
            ]
        }
        Preset::Diamond => {
            let (low, high) = place.band();
            let mid_x = place.left(place.lane);
            let mid_tick = start + place.length / 2;
            vec![
                vec![
                    place.point(mid_x, start, false),
                    place.point(low, mid_tick, true),
                    place.point(mid_x, end, false),
                ],
                vec![
                    place.point(mid_x, start, false),
                    place.point(high, mid_tick, true),
                    place.point(mid_x, end, false),
                ],
            ]
        }
        Preset::Staircase => {
            let (low, high) = place.band();
            let steps = (place.length / place.snap).clamp(MIN_STAIR_STEPS, MAX_STAIR_STEPS);
            let jump = (place.snap / JUMPS_PER_SNAP).max(1);
            let lane_for = |k: i32| low + (high - low) * k / (steps - 1);
            let mut points = vec![place.point(lane_for(0), start, false)];
            for k in 1..steps {
                let tick = start + (place.length * k) / steps;
                let previous_x = lane_for(k - 1);
                let previous_tick = points.last().map_or(start, |p| p.tick);
                let hold_tick = tick - jump;
                if hold_tick > previous_tick && hold_tick < tick {
                    points.push(place.point(previous_x, hold_tick, false));
                }
                if tick > points.last().map_or(start, |p| p.tick) {
                    points.push(place.point(lane_for(k), tick, true));
                }
            }
            let last_x = lane_for(steps - 1);
            if points.last().is_none_or(|p| p.tick < end) {
                points.push(place.point(last_x, end, false));
            }
            vec![points]
        }
        Preset::DoubleWave => {
            let (low, high) = place.band();
            #[expect(clippy::cast_precision_loss, reason = "lanes are small")]
            let (center, amplitude) = ((low + high) as f32 * 0.5, (high - low) as f32 * 0.5);
            let a = sampled_curve(place, WAVE_SAMPLES, |t| {
                center + amplitude * (TAU * 2.0 * t).sin()
            });
            let b = sampled_curve(place, WAVE_SAMPLES, |t| {
                center - amplitude * (TAU * 2.0 * t).sin()
            });
            vec![a, b]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: Place = Place {
        lane: 8.0,
        tick: 0,
        length: 1920,
        snap: 480,
        width: 4,
    };

    fn lanes(points: &[SampledPoint]) -> Vec<(i32, i32)> {
        points.iter().map(|p| (p.tick, p.x)).collect()
    }

    #[test]
    fn fan_spreads_ends_across_the_field() {
        let slides = build(Preset::Fan(3), PLACE);
        let ends: Vec<i32> = slides.iter().map(|s| s[1].x).collect();
        assert_eq!(ends, [0, 6, 12]);
        assert!(slides.iter().all(|s| s[0].x == 6 && s[1].tick == 1920));
    }

    #[test]
    fn braid_strands_cross_each_snap_step() {
        let slides = build(Preset::Braid, PLACE);
        assert_eq!(
            lanes(&slides[0]),
            [(0, 4), (480, 8), (960, 4), (1440, 8), (1920, 4)]
        );
        assert_eq!(
            lanes(&slides[1]),
            [(0, 8), (480, 4), (960, 8), (1440, 4), (1920, 8)]
        );
    }

    #[test]
    fn square_wave_holds_then_jumps() {
        let slides = build(
            Preset::SquareWave,
            Place {
                length: 960,
                ..PLACE
            },
        );
        assert_eq!(lanes(&slides[0]), [(0, 4), (420, 4), (480, 8), (960, 8)]);
        assert!(slides[0][2].step);
    }

    #[test]
    fn all_slide_presets_produce_valid_strictly_rising_in_bounds_paths() {
        for preset in Preset::ALL {
            for anchor in [0.5_f32, 6.0, 8.0, 15.5] {
                let place = Place {
                    lane: anchor,
                    ..PLACE
                };
                let slides = build(preset, place);
                assert!(
                    !slides.is_empty(),
                    "{preset:?} must emit at least one slide"
                );
                for path in &slides {
                    assert!(
                        path.len() >= 2,
                        "{preset:?} path must have at least 2 points"
                    );
                    assert!(
                        path.windows(2).all(|w| w[0].tick < w[1].tick),
                        "{preset:?} ticks must strictly rise: {path:?}"
                    );
                    for p in path {
                        assert!(
                            p.x >= 0 && p.x + p.width <= FIELD_LANES,
                            "{preset:?} point out of bounds: x={}, w={}",
                            p.x,
                            p.width
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn hourglass_diamond_and_crossover_are_symmetric_about_anchor() {
        let hourglass = build(Preset::Hourglass, PLACE);
        assert_eq!(hourglass.len(), 2);
        assert_eq!(lanes(&hourglass[0]), [(0, 4), (960, 6), (1920, 4)]);
        assert_eq!(lanes(&hourglass[1]), [(0, 8), (960, 6), (1920, 8)]);

        let diamond = build(Preset::Diamond, PLACE);
        assert_eq!(diamond.len(), 2);
        assert_eq!(lanes(&diamond[0]), [(0, 6), (960, 4), (1920, 6)]);
        assert_eq!(lanes(&diamond[1]), [(0, 6), (960, 8), (1920, 6)]);

        let cross = build(Preset::Crossover, PLACE);
        assert_eq!(cross.len(), 2);
        assert_eq!(
            (cross[0].first().unwrap().x, cross[0].last().unwrap().x),
            (4, 8)
        );
        assert_eq!(
            (cross[1].first().unwrap().x, cross[1].last().unwrap().x),
            (8, 4)
        );
    }
}
