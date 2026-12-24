//! AIR shapes of the chart context menu and the Front View (port only): AIR-CRUSH art built
//! for the player to see in 3D, across the lanes and up the AIR heights.
//!
//! - **Flat shapes** (Circle, Hexagon, Star, Heart) are drawn across the lanes and heights at
//!   the right-clicked tick, one tick a point, so they stand as one picture. They are
//!   [`RADIUS`] lanes around the clicked lane and centred at height [`CENTER_HEIGHT`]; a
//!   lane counts as [`HEIGHT_PER_LANE`] heights, so a circle looks round.
//! - **Shapes along time** run for the clicked measure: a **Helix** turns twice around the
//!   centre, a **Spiral** does the same while closing to the centre, and **Rings** puts a flat
//!   circle every snap step (at most [`MAX_RINGS`]), growing from a quarter of the size.
//! - **Freehand**: a Ctrl-drag in the Front View draws a stroke at the cursor; it is thinned
//!   with [`thin`] to a point every half lane of change or so.
//! - **Import Outline** traces the edges of an SVG or a high-contrast image as flat AIR-CRUSHes,
//!   thinned until they take at most [`IMPORT_BUDGET`] points; see [`Mask`] and [`outline`].
//!
//! Every shape is made of AIR-CRUSHes with the Pen width, judged as traces (interval 0).

// Rust guideline compliant 2026-10-09

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    reason = "lanes, heights, ticks and mask pixels are small numbers"
)]

use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::path::Path;

use chunithm_charting::model::{FIELD_LANES, MAX_AIR_HEIGHT};
use resvg::{tiny_skia, usvg};

use crate::curved_slide::SampledPoint;

/// Lanes from the centre of a 3D AIR shape to its edge.
const RADIUS: f64 = 4.0;
/// Lanes from the centre of a 2D flat playfield trace preset to its edge (12 lanes wide).
const FLAT_RADIUS: f64 = 6.0;
/// AIR heights a lane counts as, matching the 3D camera's true 1:1 aspect ratio (~20.5 H/lane).
const HEIGHT_PER_LANE: f64 = 20.0;
/// Height of the centre of a shape; with `RADIUS * HEIGHT_PER_LANE = 80`, presets span `h = 20..180`
/// so they stay completely below the top HUD without clipping.
const CENTER_HEIGHT: f64 = 100.0;
/// Half-sides of a Circle (each symmetric half has `HALF_CIRCLE_SEGMENTS + 1` points).
const HALF_CIRCLE_SEGMENTS: usize = 12;
/// Turns of a Helix or Spiral in its measure, and the points a turn.
const TURNS: (usize, usize) = (2, 16);
/// Most Rings in a measure, and the half-sides of each.
const MAX_RINGS: i32 = 8;
const RING_HALF_SEGMENTS: usize = 8;
/// How far a freehand stroke may be moved by thinning, in lanes.
const FREEHAND_TOLERANCE: f64 = 0.5;
/// Default maximum points an imported SVG or image outline takes.
pub const IMPORT_BUDGET: usize = 1024;
/// Longest side, in pixels, a raster image or line-art skeleton is traced at.
const MASK_SIDE: u32 = 384;
/// Shortest outline traced, in pixels around; shorter ones are specks.
const MIN_PERIMETER: f64 = 6.0;
/// Normalized RDP simplification tolerance range `[min, max]` for imported outlines.
const IMPORT_NORMALIZED_TOLERANCE: (f64, f64) = (0.0015, 0.05);
/// Default width in lanes for imported 2D flat artwork on a 16-lane playfield.
const IMPORT_FLAT_LANES: f64 = 14.5;
/// Ticks per lane in 2D flat mode at 4/4 (1920 ticks/bar), matching UMIGURI's 3D playfield at 10.00 speed.
const IMPORT_TICKS_PER_LANE: f64 = 16.5;
/// Default max span in lanes / height units for imported 3D upright artwork (stays below UMIGURI's top HUD).
const IMPORT_3D_LANES: f64 = 13.0;
const IMPORT_3D_HEIGHT: f64 = 175.0;
const IMPORT_3D_CENTER_HEIGHT: f64 = 100.0;
/// Maximum points per AIR-CRUSH trace chunk in 3D upright mode to prevent Z-skew.
const IMPORT_3D_MAX_CHUNK: usize = 16;
/// Outline tables that are computed: how finely, and how far from the unit circle.
mod outline {
    /// Tips and notches from the top of a star to its bottom.
    pub const STAR_SIDES: i32 = 5;
    pub const STAR_SIDES_EXACT: f64 = 5.0;
    pub const STAR_INNER_RADIUS: f64 = 0.4;
    pub const INFINITY_SIDES: i32 = 12;
    pub const INFINITY_SIDES_EXACT: f64 = 12.0;
    /// Stretches the lemniscate to its height.
    pub const INFINITY_HEIGHT: f64 = 1.4;
    pub const ARCH_SIDES: i32 = 8;
    pub const ARCH_SIDES_EXACT: f64 = 8.0;
    /// Where the feet of the arch stand, and how far its top rises above them.
    pub const ARCH_BASE: f64 = -0.5;
    pub const ARCH_RISE: f64 = 1.5;
    /// Sides of half a hexagon.
    pub const HEXAGON_HALF_SEGMENTS: usize = 3;
}

/// Ticks a flat shape spans: a share of the measure, within these limits.
mod flat_span {
    pub const MEASURE_DIVISOR: i32 = 8;
    pub const LEAST: i32 = 144;
    pub const MOST: i32 = 240;
    /// Least ticks one flat ring spans.
    pub const LEAST_RING: i32 = 16;
}

/// Size of the first ring, and how much the last one is larger, as shares of the full size.
const RING_SCALE_BASE: f64 = 0.25;
const RING_SCALE_GROWTH: f64 = 0.75;
/// How much a Spiral shrinks from its begin to its end.
const SPIRAL_SHRINK: f64 = 0.9;

/// The walls of a Wave Tunnel, in shares of [`RADIUS`].
mod wave_tunnel {
    pub const SEGMENTS: usize = 32;
    /// Least half width, and how much it swings.
    pub const HALF_WIDTH_BASE: f64 = 0.25;
    pub const HALF_WIDTH_SWING: f64 = 0.75;
    pub const HEIGHT_SWING: f64 = 0.75;
}

/// Flatness of the curves of an SVG, as a share of its longer side.
const SVG_FLATNESS: f64 = 0.0015;
/// Share of the length of all outlines the drawn strokes must have for only the strokes to count.
const STROKE_ONLY_SHARE: f64 = 0.75;
/// Average thickness, as a share of the longer side, below which an artwork is thin line art.
const LINE_ART_THICKNESS: f64 = 0.085;
/// Alpha from which a pixel of an image is opaque.
const ALPHA_CUTOFF: u8 = 128;
/// Brightness that parts dark pixels from light ones.
const MIDDLE_LUMA: f64 = 128.0;

/// Cleaning the centre lines traced from a mask, in pixels.
mod skeleton {
    /// Lines that meet at a junction.
    pub const JUNCTION_DEGREE: usize = 3;
    /// Longest barb that is pruned: a multiple of the average thickness, within these limits.
    pub const SPUR_THICKNESS: f64 = 1.25;
    pub const SPUR_LEAST: f64 = 3.0;
    pub const SPUR_MOST: f64 = 15.0;
    /// Longest closed loop that is dropped as an artifact of a thick crossing.
    pub const LONGEST_DROPPED_LOOP: f64 = 6.0;
    pub const PRUNING_PASSES: usize = 4;
    /// Points at the end of a chain its direction is taken from.
    pub const END_TANGENT_POINTS: usize = 6;
    pub const LEAST_TANGENT_LENGTH: f64 = 1e-6;
    /// Two chains are one line when the product of their end directions is below this; exactly
    /// opposite ones give -1.
    pub const COLLINEAR_DOT: f64 = -0.75_f64;
    /// Shortest isolated chain that is kept: a share of the mask's longer side, but at least this
    /// many pixels.
    pub const ISOLATED_SHARE: f64 = 0.025;
    pub const ISOLATED_LEAST: f64 = 5.0;
    /// Points from which a chain is smoothed twice.
    pub const TWICE_SMOOTHED_POINTS: usize = 5;
}

/// Points of the smallest closed ring, its first point repeated at the end.
const LEAST_RING_POINTS: usize = 4;
/// Points of the smallest ring without that repeated point.
const LEAST_OPEN_RING_POINTS: usize = 3;
/// Distance up to which two points of a path are one.
const SAME_POINT: f64 = 1e-6;
/// Halvings of a curve after which it is taken as straight.
const DEEPEST_CURVE_SPLIT: u8 = 10;
/// Weight of each neighbour when a line is smoothed; the point itself has the rest, a half.
const NEIGHBOR_WEIGHT: f64 = 0.25;

/// Taking the AIR-CRUSH colours from the colours of an artwork.
mod trace_color {
    /// Points along a stroke that are sampled.
    pub const SAMPLES: usize = 16;
    /// Least alpha of a sampled pixel.
    pub const LEAST_ALPHA: u8 = 32;
    /// Least saturation that makes a drawing a coloured one.
    pub const LEAST_SATURATION: u8 = 40;
    /// Least summed channel difference of two distinct colours.
    pub const LEAST_DIFFERENCE: u32 = 96;
    /// Ink darker and duller than this is drawn white.
    pub const INK_LUMA: f64 = 45.0;
    pub const INK_SATURATION: u8 = 32;
    /// The white and the black AIR-CRUSH variation.
    pub const WHITE: u8 = 10;
    pub const BLACK: u8 = 9;
    /// Weights of the channels in the distance between two colours.
    pub const RED_WEIGHT: i64 = 2;
    pub const GREEN_WEIGHT: i64 = 4;
    pub const BLUE_WEIGHT: i64 = 3;
}

/// Halvings of the search for the tolerance that meets the point budget.
const TOLERANCE_SEARCH_STEPS: usize = 14;

/// Fitting an outline to the half lanes notes can stand on, in lanes.
mod half_lane {
    /// Closest two neighbouring points may be.
    pub const LEAST_DISTANCE: f64 = 1e-4;
    /// Shortest side of a corner that is looked at.
    pub const LEAST_CORNER_SIDE: f64 = 1e-5;
    /// A corner is sharp when the product of its side directions is below this.
    pub const SHARP_CORNER_DOT: f64 = 0.82;
    /// Least sideways move, in half lanes, that is searched for crossings.
    pub const LEAST_MOVE: f64 = 1e-6;
    /// A corner nearer than this to a crossing of its half lane is dropped.
    pub const MERGE_DISTANCE: f64 = 0.08;
    /// How far the quantized points may be moved by thinning.
    pub const QUANTIZED_TOLERANCE: f64 = 0.03;
}

/// Placing an imported artwork.
mod import {
    pub const LEAST_BUDGET: usize = 8;
    pub const SCALE_MIN: f64 = 0.25;
    pub const SCALE_MAX: f64 = 2.5;
    /// Ticks of a 4/4 bar, for which [`super::IMPORT_TICKS_PER_LANE`] holds.
    pub const BAR_TICKS: f64 = 1920.0;
    /// Limits of what a longer or shorter bar stretches the artwork by.
    pub const BAR_SCALE_MIN: f64 = 0.5;
    pub const BAR_SCALE_MAX: f64 = 2.0;
    /// Most height of flat artwork, as a multiple of its target width.
    pub const FLAT_MOST_HEIGHT: f64 = 1.35;
    /// Height units kept free at the bottom and at the top, and both together.
    pub const HEIGHT_MARGIN: f64 = 10.0;
    pub const HEIGHT_MARGINS: f64 = 20.0;
}

/// A shape of the AIR Shapes submenu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Circle,
    Hexagon,
    Star,
    Heart,
    Diamond,
    Infinity,
    Wings,
    Cross,
    Arch,
    Crown,
    Lightning,
    Helix,
    Spiral,
    Rings,
    WaveTunnel,
}

impl Shape {
    /// The entries of the submenu, in order.
    pub const ALL: [Self; 15] = [
        Self::Circle,
        Self::Hexagon,
        Self::Star,
        Self::Heart,
        Self::Diamond,
        Self::Infinity,
        Self::Wings,
        Self::Cross,
        Self::Arch,
        Self::Crown,
        Self::Lightning,
        Self::Helix,
        Self::Spiral,
        Self::Rings,
        Self::WaveTunnel,
    ];

    /// English and Japanese labels.
    #[must_use]
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Circle => ("Circle", "円"),
            Self::Hexagon => ("Hexagon", "六角形"),
            Self::Star => ("Star", "星"),
            Self::Heart => ("Heart", "ハート"),
            Self::Diamond => ("Diamond", "ひし形"),
            Self::Infinity => ("Infinity", "無限大"),
            Self::Wings => ("Wings", "翼"),
            Self::Cross => ("X-Cross", "クロス"),
            Self::Arch => ("Arch", "アーチ"),
            Self::Crown => ("Crown", "王冠"),
            Self::Lightning => ("Lightning", "稲妻"),
            Self::Helix => ("Helix", "らせん"),
            Self::Spiral => ("Spiral", "渦巻き"),
            Self::Rings => ("Rings", "リング"),
            Self::WaveTunnel => ("Wave Tunnel", "ウェーブトンネル"),
        }
    }
}

/// Where a shape is made.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    /// Clicked lane, fractional, at the centre of the shape.
    pub lane: f64,
    /// First tick.
    pub tick: i32,
    /// Length in ticks of the shapes along time: a measure.
    pub length: i32,
    /// Snap interval in ticks.
    pub snap: i32,
    /// Width of each note.
    pub width: i32,
    /// Whether the chart uses the extended field (lanes -16 to 32).
    pub extended: bool,
}

impl Place {
    fn lanes(&self) -> (i32, i32) {
        if self.extended {
            (-FIELD_LANES, 2 * FIELD_LANES)
        } else {
            (0, FIELD_LANES)
        }
    }

    /// A point centred on `lane` at `height`, kept on the field.
    fn point(&self, (lane, height): (f64, f64), tick: i32) -> SampledPoint {
        let (min, max) = self.lanes();
        let x = ((lane - f64::from(self.width) * 0.5).round() as i32).clamp(min, max - self.width);
        SampledPoint {
            x,
            width: self.width,
            tick,
            height: (height.round() as i32).clamp(0, MAX_AIR_HEIGHT),
            step: false,
        }
    }

    /// `points` `(lane, height)` from `tick`, a tick apart.
    fn flat(&self, points: &[(f64, f64)], tick: i32) -> Vec<SampledPoint> {
        points
            .iter()
            .zip(tick..)
            .map(|(&at, tick)| self.point(at, tick))
            .collect()
    }

    /// Where the point `[x, y]` of a shape of radius 1, scaled by `scale`, lies.
    fn unit(&self, [x, y]: [f64; 2], scale: f64) -> (f64, f64) {
        (
            self.lane + x * RADIUS * scale,
            CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE * scale,
        )
    }

    /// A point with exact half-lane centre `twice_lane / 2.0` (using `width = 1` for half-integer
    /// centres and `width = 2` for integer centres) at `height`, kept on the field.
    fn point_half_lane(&self, twice_lane: i32, height: f64, tick: i32) -> SampledPoint {
        let (min, max) = self.lanes();
        let clamped = twice_lane.clamp(2 * min + 1, 2 * max - 1);
        let (x, width) = if clamped.rem_euclid(2) == 0 {
            (clamped.div_euclid(2) - 1, 2)
        } else {
            (clamped.div_euclid(2), 1)
        };
        SampledPoint {
            x,
            width,
            tick,
            height: (height.round() as i32).clamp(0, MAX_AIR_HEIGHT),
            step: false,
        }
    }

    /// Emits two mirror-symmetric AIR-CRUSH halves (right half and left half) from `right_half`
    /// (`[delta_x, y]` with `delta_x >= 0`), giving matching left/right points identical ticks and exact
    /// half-lane symmetry around the snapped anchor centre (zero Z-skew and zero quantization drift).
    fn symmetric(&self, right_half: &[[f64; 2]], scale: f64, tick: i32) -> [Vec<SampledPoint>; 2] {
        let anchor_twice = (self.lane * 2.0).round() as i32;
        let mut right = Vec::with_capacity(right_half.len());
        let mut left = Vec::with_capacity(right_half.len());
        for (i, &[delta_x, y]) in right_half.iter().enumerate() {
            let t = tick + i as i32;
            let quantized_delta_x = (delta_x * RADIUS * scale * 2.0).round() as i32;
            let height = CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE * scale;
            right.push(self.point_half_lane(anchor_twice + quantized_delta_x, height, t));
            left.push(self.point_half_lane(anchor_twice - quantized_delta_x, height, t));
        }
        [right, left]
    }

    /// Splits a sequence of `(twice_lane, tick)` vertices into strictly-rising-tick polylines at
    /// `height = 0`, reversing downward-tick runs and isolating horizontal edges (`dt == 0`) as
    /// 1-tick flat segments so every emitted AIR-CRUSH stays valid without cumulative tick drift.
    fn flat_rising_paths(&self, vertices: &[(i32, i32)]) -> Vec<Vec<SampledPoint>> {
        // Deduplicate consecutive identical quantized vertices first.
        let mut dedup: Vec<(i32, i32)> = Vec::with_capacity(vertices.len());
        for &v in vertices {
            if dedup.last() != Some(&v) {
                dedup.push(v);
            }
        }
        if dedup.len() < 2 {
            return Vec::new();
        }
        // Absorb isolated equal-tick pauses/apexes on smooth curves via a <=1-tick nudge when
        // strictly bounded by adjacent ticks, avoiding tiny 2-point horizontal stub traces.
        for k in 1..dedup.len() - 1 {
            let previous_t = dedup[k - 1].1;
            let current_t = dedup[k].1;
            let next_t = dedup[k + 1].1;
            if (current_t == previous_t && next_t > current_t + 1) || (current_t == next_t && previous_t > current_t + 1) {
                dedup[k].1 = current_t + 1;
            } else if (current_t == previous_t && next_t < current_t - 1)
                || (current_t == next_t && previous_t < current_t - 1)
            {
                dedup[k].1 = current_t - 1;
            }
        }
        let max_tick = dedup.iter().map(|&(_, t)| t).max().unwrap_or(self.tick);
        let mut paths = Vec::new();
        let mut i = 0;
        while i + 1 < dedup.len() {
            let cmp = dedup[i + 1].1.cmp(&dedup[i].1);
            if cmp == std::cmp::Ordering::Equal {
                // Horizontal run: collapse monotonic X steps into a single 1-tick segment.
                let start = i;
                let direction = (dedup[i + 1].0 - dedup[i].0).signum();
                i += 1;
                while i + 1 < dedup.len()
                    && dedup[i + 1].1 == dedup[i].1
                    && (dedup[i + 1].0 - dedup[i].0).signum() == direction
                {
                    i += 1;
                }
                let (start_half_lane, t) = dedup[start];
                let (half_lane, _) = dedup[i];
                if start_half_lane != half_lane {
                    let (t0, t1) = if t >= max_tick && t > self.tick {
                        (t - 1, t)
                    } else {
                        (t, t + 1)
                    };
                    paths.push(vec![
                        self.point_half_lane(start_half_lane, 0.0, t0),
                        self.point_half_lane(half_lane, 0.0, t1),
                    ]);
                }
                continue;
            }
            let start = i;
            i += 1;
            while i + 1 < dedup.len() && dedup[i + 1].1.cmp(&dedup[i].1) == cmp {
                i += 1;
            }
            let slice = &dedup[start..=i];
            let iter: Vec<(i32, i32)> = if cmp == std::cmp::Ordering::Greater {
                slice.to_vec()
            } else {
                slice.iter().rev().copied().collect()
            };
            paths.push(
                iter.into_iter()
                    .map(|(half_lane, t)| self.point_half_lane(half_lane, 0.0, t))
                    .collect(),
            );
        }
        paths
    }

    /// Emits mirror-symmetric flat playfield outline halves (`height = 0`) from `right_half`
    /// (`[delta_x, y]` with `delta_x >= 0`, `y ∈ [-1, 1]`), mapping `y` across `tick_span` ticks.
    fn symmetric_flat(&self, right_half: &[[f64; 2]], tick_span: i32) -> Vec<Vec<SampledPoint>> {
        let anchor_twice = (self.lane * 2.0).round() as i32;
        let span = f64::from(tick_span.max(2));
        let mut right_vertices = Vec::with_capacity(right_half.len());
        let mut left_vertices = Vec::with_capacity(right_half.len());
        for &[delta_x, y] in right_half.iter().rev() {
            let quantized_delta_x = (delta_x * FLAT_RADIUS * 2.0).round() as i32;
            let tick = self.tick + (f64::midpoint(y, 1.0) * span).round() as i32;
            right_vertices.push((anchor_twice + quantized_delta_x, tick));
            left_vertices.push((anchor_twice - quantized_delta_x, tick));
        }
        let mut out = self.flat_rising_paths(&right_vertices);
        out.extend(self.flat_rising_paths(&left_vertices));
        out
    }

    /// A path around the centre through the measure, `radius` of its fraction done.
    fn around(&self, radius: impl Fn(f64) -> f64) -> Vec<SampledPoint> {
        let count = TURNS.0 * TURNS.1;
        let mut last = self.tick - 1;
        (0..=count)
            .map(|i| {
                let done = i as f64 / count as f64;
                let angle = PI * 0.5 + TAU * TURNS.0 as f64 * done;
                let r = radius(done);
                last = (self.tick + (done * f64::from(self.length)).round() as i32).max(last + 1);
                self.point(self.unit([r * angle.cos(), r * angle.sin()], 1.0), last)
            })
            .collect()
    }
}

/// Right half of a regular polygon/circle from top `(0, 1)` to bottom `(0, -1)` (`dx >= 0`).
fn right_semicircle(half_sides: usize) -> Vec<[f64; 2]> {
    (0..=half_sides)
        .map(|i| {
            let angle = PI * 0.5 - PI * i as f64 / half_sides as f64;
            let (sin, cos) = angle.sin_cos();
            [cos.max(0.0), sin]
        })
        .collect()
}

/// Right half of a five-pointed star from top tip `(0, 1)` to bottom inner notch `(0, -0.4)`.
fn right_star() -> Vec<[f64; 2]> {
    (0..=outline::STAR_SIDES)
        .map(|i| {
            let r = if i % 2 == 0 { 1.0 } else { outline::STAR_INNER_RADIUS };
            let angle = PI * 0.5 - PI * f64::from(i) / outline::STAR_SIDES_EXACT;
            let (sin, cos) = angle.sin_cos();
            [(r * cos).max(0.0), r * sin]
        })
        .collect()
}

/// Right half of a plump, symmetric heart from top cleft `(0, 0.42)` around the upper lobe to
/// bottom tip `(0, -1.0)`, avoiding the vertical pinch near `t = 0` of `sin(t)^3`.
const RIGHT_HEART: [[f64; 2]; 10] = [
    [0.00, 0.42],
    [0.25, 0.74],
    [0.55, 0.90],
    [0.83, 0.80],
    [0.99, 0.52],
    [0.96, 0.18],
    [0.76, -0.18],
    [0.50, -0.50],
    [0.24, -0.76],
    [0.00, -1.00],
];

/// Right half of a crystal diamond from top `(0, 1)` to bottom `(0, -1)`.
const RIGHT_DIAMOND: [[f64; 2]; 3] = [[0.0, 1.0], [0.85, 0.0], [0.0, -1.0]];

/// Right half of a symmetric lemniscate / infinity loop (`h = 60..140`).
fn right_infinity() -> Vec<[f64; 2]> {
    (0..=outline::INFINITY_SIDES)
        .map(|i| {
            let t = -PI * 0.5 + PI * f64::from(i) / outline::INFINITY_SIDES_EXACT;
            let (sin, cos) = t.sin_cos();
            let denominator = 1.0 + sin * sin;
            [(cos / denominator).max(0.0), outline::INFINITY_HEIGHT * sin * cos / denominator]
        })
        .collect()
}

/// Right half of symmetric angel/butterfly wings (`h = 48..176`).
const RIGHT_WINGS: [[f64; 2]; 10] = [
    [0.00, 0.00],
    [0.35, 0.45],
    [0.75, 0.85],
    [1.00, 0.95],
    [0.95, 0.55],
    [0.70, 0.20],
    [0.88, -0.25],
    [0.65, -0.65],
    [0.30, -0.45],
    [0.00, -0.20],
];

/// Right half of an overhead rainbow/bridge arch (`h = 60..180`).
fn right_arch() -> Vec<[f64; 2]> {
    (0..=outline::ARCH_SIDES)
        .map(|i| {
            let angle = PI * 0.5 * (1.0 - f64::from(i) / outline::ARCH_SIDES_EXACT);
            let (sin, cos) = angle.sin_cos();
            [cos.max(0.0), outline::ARCH_BASE + outline::ARCH_RISE * sin]
        })
        .collect()
}

/// Right half of a 3-peak crown emblem (`h = 40..176`).
const RIGHT_CROWN: [[f64; 2]; 5] = [
    [0.00, 0.95],
    [0.32, 0.10],
    [0.85, 0.70],
    [0.95, -0.75],
    [0.00, -0.75],
];

/// Asymmetric thunderbolt accent (`h = 20..180`).
const LIGHTNING: [[f64; 2]; 4] = [[0.35, 1.00], [-0.45, 0.15], [0.15, 0.10], [-0.35, -1.00]];

/// Builds `shape` either standing in 3D (`flat == false`) or lying flat on the playfield at
/// `height = 0` (`flat == true`).
#[must_use]
pub fn build_with_mode(shape: Shape, place: Place, flat: bool) -> Vec<Vec<SampledPoint>> {
    if flat {
        build_flat(shape, place)
    } else {
        build(shape, place)
    }
}

/// Builds `shape` lying flat on the playfield (`height = 0`), spanning `2 * FLAT_RADIUS` (12)
/// lanes across and a 3D-proportioned half-beat (`(place.length / 8).clamp(144, 240)` ticks, i.e.
/// 240 ticks in 4/4) along the track so shapes are bold and ~1:1 on the 3D playfield while
/// preserving exact mirror symmetry on all symmetric shapes.
#[must_use]
pub fn build_flat(shape: Shape, place: Place) -> Vec<Vec<SampledPoint>> {
    let mut place = Place {
        width: place.width.clamp(1, FIELD_LANES),
        length: place.length.max(2),
        snap: place.snap.clamp(1, place.length.max(2)),
        ..place
    };
    let (min, max) = place.lanes();
    place.lane = place
        .lane
        .clamp(f64::from(min) + FLAT_RADIUS, f64::from(max) - FLAT_RADIUS);
    let flat_span = (place.length / flat_span::MEASURE_DIVISOR).clamp(flat_span::LEAST, flat_span::MOST);
    match shape {
        Shape::Circle => place.symmetric_flat(&right_semicircle(HALF_CIRCLE_SEGMENTS), flat_span),
        Shape::Hexagon => place.symmetric_flat(&right_semicircle(outline::HEXAGON_HALF_SEGMENTS), flat_span),
        Shape::Star => place.symmetric_flat(&right_star(), flat_span),
        Shape::Heart => place.symmetric_flat(&RIGHT_HEART, flat_span),
        Shape::Diamond => place.symmetric_flat(&RIGHT_DIAMOND, flat_span),
        Shape::Infinity => place.symmetric_flat(&right_infinity(), flat_span),
        Shape::Wings => place.symmetric_flat(&RIGHT_WINGS, flat_span),
        Shape::Arch => place.symmetric_flat(&right_arch(), flat_span),
        Shape::Crown => place.symmetric_flat(&RIGHT_CROWN, flat_span),
        Shape::Cross => {
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let quantized_delta_x = (FLAT_RADIUS * 2.0).round() as i32;
            let end = place.tick + flat_span;
            vec![
                vec![
                    place.point_half_lane(anchor_twice - quantized_delta_x, 0.0, place.tick),
                    place.point_half_lane(anchor_twice + quantized_delta_x, 0.0, end),
                ],
                vec![
                    place.point_half_lane(anchor_twice + quantized_delta_x, 0.0, place.tick),
                    place.point_half_lane(anchor_twice - quantized_delta_x, 0.0, end),
                ],
            ]
        }
        Shape::Lightning => {
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let span = f64::from(flat_span);
            let vertices: Vec<(i32, i32)> = LIGHTNING
                .iter()
                .rev()
                .map(|&[delta_x, y]| {
                    let quantized_delta_x = (delta_x * FLAT_RADIUS * 2.0).round() as i32;
                    let tick = place.tick + (f64::midpoint(y, 1.0) * span).round() as i32;
                    (anchor_twice + quantized_delta_x, tick)
                })
                .collect();
            place.flat_rising_paths(&vertices)
        }
        Shape::Rings => {
            let step = place.snap.max(place.length / MAX_RINGS).max(1);
            let count = (place.length / step).max(1);
            let semi = right_semicircle(RING_HALF_SEGMENTS);
            let ring_span = (step / 2).clamp(flat_span::LEAST_RING, flat_span / 2);
            (0..count)
                .flat_map(|k| {
                    let scale = RING_SCALE_BASE + RING_SCALE_GROWTH * f64::from(k) / f64::from((count - 1).max(1));
                    let scaled: Vec<[f64; 2]> = semi
                        .iter()
                        .map(|&[delta_x, y]| [delta_x * scale, y * scale])
                        .collect();
                    let sub = Place {
                        tick: place.tick + k * step,
                        ..place
                    };
                    sub.symmetric_flat(&scaled, ring_span)
                })
                .collect()
        }
        Shape::Helix | Shape::Spiral | Shape::WaveTunnel => build(shape, place)
            .into_iter()
            .map(|path| {
                path.into_iter()
                    .map(|p| SampledPoint { height: 0, ..p })
                    .collect()
            })
            .collect(),
    }
}

/// The AIR-CRUSHes of `shape` at `place`, each as its points in tick order.
#[must_use]
pub fn build(shape: Shape, place: Place) -> Vec<Vec<SampledPoint>> {
    let mut place = Place {
        width: place.width.clamp(1, FIELD_LANES),
        snap: place.snap.clamp(1, place.length.max(1)),
        ..place
    };
    let (min, max) = place.lanes();
    place.lane = place
        .lane
        .clamp(f64::from(min) + RADIUS, f64::from(max) - RADIUS);
    match shape {
        Shape::Circle => place
            .symmetric(&right_semicircle(HALF_CIRCLE_SEGMENTS), 1.0, place.tick)
            .into(),
        Shape::Hexagon => place
            .symmetric(&right_semicircle(outline::HEXAGON_HALF_SEGMENTS), 1.0, place.tick)
            .into(),
        Shape::Star => place.symmetric(&right_star(), 1.0, place.tick).into(),
        Shape::Heart => place.symmetric(&RIGHT_HEART, 1.0, place.tick).into(),
        Shape::Diamond => place.symmetric(&RIGHT_DIAMOND, 1.0, place.tick).into(),
        Shape::Infinity => place.symmetric(&right_infinity(), 1.0, place.tick).into(),
        Shape::Wings => place.symmetric(&RIGHT_WINGS, 1.0, place.tick).into(),
        Shape::Cross => {
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let quantized_delta_x = (RADIUS * 2.0).round() as i32;
            let h_low = CENTER_HEIGHT - RADIUS * HEIGHT_PER_LANE;
            let h_high = CENTER_HEIGHT + RADIUS * HEIGHT_PER_LANE;
            vec![
                vec![
                    place.point_half_lane(anchor_twice - quantized_delta_x, h_low, place.tick),
                    place.point_half_lane(anchor_twice + quantized_delta_x, h_high, place.tick + 1),
                ],
                vec![
                    place.point_half_lane(anchor_twice + quantized_delta_x, h_low, place.tick),
                    place.point_half_lane(anchor_twice - quantized_delta_x, h_high, place.tick + 1),
                ],
            ]
        }
        Shape::Arch => place.symmetric(&right_arch(), 1.0, place.tick).into(),
        Shape::Crown => place.symmetric(&RIGHT_CROWN, 1.0, place.tick).into(),
        Shape::Lightning => {
            let anchor_twice = (place.lane * 2.0).round() as i32;
            vec![
                LIGHTNING
                    .iter()
                    .enumerate()
                    .map(|(i, &[delta_x, y])| {
                        let quantized_delta_x = (delta_x * RADIUS * 2.0).round() as i32;
                        let height = CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE;
                        place.point_half_lane(anchor_twice + quantized_delta_x, height, place.tick + i as i32)
                    })
                    .collect(),
            ]
        }
        Shape::Helix => vec![place.around(|_| 1.0)],
        Shape::Spiral => vec![place.around(|done| 1.0 - SPIRAL_SHRINK * done)],
        Shape::Rings => {
            let step = place.snap.max(place.length / MAX_RINGS).max(1);
            let count = (place.length / step).max(1);
            let semi = right_semicircle(RING_HALF_SEGMENTS);
            (0..count)
                .flat_map(|k| {
                    let scale = RING_SCALE_BASE + RING_SCALE_GROWTH * f64::from(k) / f64::from((count - 1).max(1));
                    place.symmetric(&semi, scale, place.tick + k * step)
                })
                .collect()
        }
        Shape::WaveTunnel => {
            let count = wave_tunnel::SEGMENTS;
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let mut right = Vec::with_capacity(count + 1);
            let mut left = Vec::with_capacity(count + 1);
            let mut last = place.tick - 1;
            for i in 0..=count {
                let done = i as f64 / count as f64;
                last = (place.tick + (done * f64::from(place.length)).round() as i32).max(last + 1);
                let delta_x = wave_tunnel::HALF_WIDTH_BASE + wave_tunnel::HALF_WIDTH_SWING * (PI * 2.0 * done).sin().abs();
                let y = wave_tunnel::HEIGHT_SWING * (TAU * 2.0 * done).sin();
                let quantized_delta_x = (delta_x * RADIUS * 2.0).round() as i32;
                let height = CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE;
                right.push(place.point_half_lane(anchor_twice + quantized_delta_x, height, last));
                left.push(place.point_half_lane(anchor_twice - quantized_delta_x, height, last));
            }
            vec![right, left]
        }
    }
}

/// A freehand stroke `(lane, height)` drawn in the Front View as an AIR-CRUSH at `place`, or
/// `None` when it thins to a single point.
#[must_use]
pub fn freehand(stroke: &[(f64, f64)], place: Place) -> Option<Vec<SampledPoint>> {
    let place = Place {
        width: place.width.clamp(1, FIELD_LANES),
        ..place
    };
    let squared: Vec<[f64; 2]> = stroke
        .iter()
        .map(|&(lane, height)| [lane, height / HEIGHT_PER_LANE])
        .collect();
    let thinned = thin(&squared, FREEHAND_TOLERANCE);
    let points: Vec<(f64, f64)> = thinned
        .iter()
        .map(|&[lane, h]| (lane, h * HEIGHT_PER_LANE))
        .collect();
    let points = place.flat(&points, place.tick);
    points
        .iter()
        .any(|p| (p.x, p.height) != (points[0].x, points[0].height))
        .then_some(points)
}

/// The polyline `points` with the points dropped that lie within `tolerance` of the line
/// between those kept around them (Ramer–Douglas–Peucker). The ends are kept.
#[must_use]
pub fn thin(points: &[[f64; 2]], tolerance: f64) -> Vec<[f64; 2]> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    let last = points.len() - 1;
    (keep[0], keep[last]) = (true, true);
    let mut spans = vec![(0, last)];
    while let Some((from, to)) = spans.pop() {
        let far = (from + 1..to)
            .map(|i| (i, distance(points[i], points[from], points[to])))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, d)) = far
            && d > tolerance
        {
            keep[i] = true;
            spans.extend([(from, i), (i, to)]);
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(&p, kept)| kept.then_some(p))
        .collect()
}

/// Distance of `p` from the segment `a`–`b`.
fn distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (delta_x, delta_y) = (b[0] - a[0], b[1] - a[1]);
    let length = delta_x * delta_x + delta_y * delta_y;
    let t = if length == 0.0 {
        0.0
    } else {
        (((p[0] - a[0]) * delta_x + (p[1] - a[1]) * delta_y) / length).clamp(0.0, 1.0)
    };
    (p[0] - a[0] - t * delta_x).hypot(p[1] - a[1] - t * delta_y)
}

/// The closed polyline `ring` (last point equal to the first) thinned with [`thin`], split at
/// the point farthest from the ring's centroid and its opposite farthest point so corners keep
/// their shape.
fn thin_ring(ring: &[[f64; 2]], tolerance: f64) -> Vec<[f64; 2]> {
    if ring.len() < LEAST_RING_POINTS {
        return ring.to_vec();
    }
    let open = &ring[..ring.len() - 1];
    let n = open.len();
    let (cx, cy) = open
        .iter()
        .fold((0.0, 0.0), |(sx, sy), p| (sx + p[0], sy + p[1]));
    let center = [cx / n as f64, cy / n as f64];
    let anchor = (0..n)
        .max_by(|&a, &b| {
            let d = |i: usize| (open[i][0] - center[0]).hypot(open[i][1] - center[1]);
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(0);
    let mut rotated: Vec<[f64; 2]> = Vec::with_capacity(n);
    rotated.extend_from_slice(&open[anchor..]);
    rotated.extend_from_slice(&open[..anchor]);
    let start = rotated[0];
    let Some(far) = (1..rotated.len()).max_by(|&a, &b| {
        let d = |i: usize| (rotated[i][0] - start[0]).hypot(rotated[i][1] - start[1]);
        d(a).total_cmp(&d(b))
    }) else {
        return ring.to_vec();
    };
    let mut thinned = thin(&rotated[..=far], tolerance);
    let back: Vec<[f64; 2]> = rotated[far..].iter().copied().chain([start]).collect();
    thinned.extend_from_slice(&thin(&back, tolerance)[1..]);
    thinned
}

/// How an imported SVG or raster image is traced into AIR-CRUSH strokes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceStyle {
    /// Single-line medial-axis / centerline extraction (best for ink line art & stroked SVGs).
    Centerline,
    /// Direct vector contours / boundary outlines (best for solid silhouettes & filled shapes).
    Outline,
}

impl TraceStyle {
    /// Toggles between [`Self::Centerline`] and [`Self::Outline`].
    #[must_use]
    pub fn toggled(self) -> Self {
        match self {
            Self::Centerline => Self::Outline,
            Self::Outline => Self::Centerline,
        }
    }

    /// Short HUD label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Centerline => "Centerline",
            Self::Outline => "Outline",
        }
    }
}

/// One extracted polyline in source coordinates (`y` down), with an optional source RGB color.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorStroke {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
    pub rgb: Option<[u8; 3]>,
}

/// One projected AIR-CRUSH path and its `variation` color index (`0..=15`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColoredCrush {
    pub points: Vec<SampledPoint>,
    /// AIR-CRUSH color index (`0` = default thick magenta, `1..=15` = thin `AIR_CRUSH_COLORS`).
    pub variation: u8,
}

/// Live projection options for [`build_imported`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImportOptions {
    /// `true` for flat 2D playfield traces (`height = 0`), `false` for 3D upright traces.
    pub flat: bool,
    /// Centerline (single-line) vs Outline (boundary contour).
    pub style: TraceStyle,
    /// Live scale multiplier (re-quantized from continuous geometry).
    pub scale: f64,
    /// Mirror horizontally around `place.lane`.
    pub mirrored: bool,
    /// Map colors to thin `AIR_CRUSH_COLORS` (`1..=15`), or `false` for default `variation = 0`.
    pub use_colors: bool,
    /// Point budget across all strokes.
    pub budget: usize,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            flat: true,
            style: TraceStyle::Centerline,
            scale: 1.0,
            mirrored: false,
            use_colors: true,
            budget: IMPORT_BUDGET,
        }
    }
}

/// Loaded SVG or raster image storing both vector/boundary outlines and single-line centerlines
/// so placement can switch 2D/3D, Centerline/Outline, scale, mirror, and color losslessly.
#[derive(Debug, Clone)]
pub struct ImportedArt {
    pub outlines: Vec<VectorStroke>,
    pub centerlines: Vec<VectorStroke>,
    pub default_style: TraceStyle,
    pub has_distinct_colors: bool,
}

impl ImportedArt {
    /// Loads an SVG or raster image from `path`, extracting direct vector paths for SVGs and
    /// high-resolution medial-axis centerlines for filled line art.
    ///
    /// # Errors
    ///
    /// Returns a message when the file cannot be read or decoded.
    pub fn load(path: &Path) -> Result<Self, String> {
        let is_svg = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
        if is_svg {
            let data = std::fs::read(path).map_err(|e| e.to_string())?;
            Self::from_svg_bytes(&data)
        } else {
            let image = image::open(path).map_err(|e| e.to_string())?;
            let rgba = image.thumbnail(MASK_SIDE, MASK_SIDE).to_rgba8();
            Ok(Self::from_rgba(&rgba))
        }
    }

    /// Parses SVG bytes directly via `usvg`, preserving vector curves and colors while also
    /// computing a high-resolution centerline skeleton for thin filled line art (e.g. Potrace).
    ///
    /// # Errors
    ///
    /// Returns a message when the SVG cannot be parsed or has zero size.
    pub fn from_svg_bytes(data: &[u8]) -> Result<Self, String> {
        let tree =
            usvg::Tree::from_data(data, &usvg::Options::default()).map_err(|e| e.to_string())?;
        let size = tree.size();
        let (w, h) = (f64::from(size.width()), f64::from(size.height()));
        if w <= 0.0 || h <= 0.0 {
            return Err("the SVG has no size".to_owned());
        }
        let flatness = w.max(h) * SVG_FLATNESS;
        let mut outlines = Vec::new();
        let mut explicit_strokes = Vec::new();
        collect_usvg_group(tree.root(), flatness, &mut outlines, &mut explicit_strokes);

        let scale = MASK_SIDE as f32 / size.width().max(size.height());
        let (pw, ph) = (
            (size.width() * scale).ceil() as u32,
            (size.height() * scale).ceil() as u32,
        );
        let mut pixmap =
            tiny_skia::Pixmap::new(pw.max(1), ph.max(1)).ok_or("the SVG has no size")?;
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let rgba = image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take())
            .ok_or("the SVG could not be drawn")?;

        let mask = Mask::from_rgba(&rgba);
        let relative_thickness = mask.relative_thickness();
        let explicit_length: f64 = explicit_strokes
            .iter()
            .map(|s| stroke_length(&s.points))
            .sum();
        let total_length: f64 = outlines.iter().map(|s| stroke_length(&s.points)).sum();
        let stroke_only = !explicit_strokes.is_empty() && explicit_length >= total_length * STROKE_ONLY_SHARE;

        let centerlines = if stroke_only {
            explicit_strokes
        } else {
            let sx = w / f64::from(rgba.width().max(1));
            let sy = h / f64::from(rgba.height().max(1));
            let mut skeleton = mask.skeleton_strokes(Some(&rgba), sx, sy);
            // Keep explicit stroked paths alongside skeletonized filled paths if mixed.
            if !explicit_strokes.is_empty() {
                skeleton.extend(explicit_strokes);
            }
            if skeleton.is_empty() {
                outlines.clone()
            } else {
                skeleton
            }
        };

        if outlines.is_empty() {
            let sx = w / f64::from(rgba.width().max(1));
            let sy = h / f64::from(rgba.height().max(1));
            outlines = mask
                .contours()
                .into_iter()
                .filter(|r| perimeter(r) >= MIN_PERIMETER)
                .map(|r| VectorStroke {
                    rgb: sample_stroke_rgb(&rgba, &r),
                    points: r.into_iter().map(|[x, y]| [x * sx, y * sy]).collect(),
                    closed: true,
                })
                .collect();
        }

        let default_style = if stroke_only
            || (relative_thickness > 0.0 && relative_thickness < LINE_ART_THICKNESS && !centerlines.is_empty())
        {
            TraceStyle::Centerline
        } else {
            TraceStyle::Outline
        };
        let has_distinct_colors =
            detect_distinct_colors(&outlines) || detect_distinct_colors(&centerlines);
        Ok(Self {
            outlines,
            centerlines,
            default_style,
            has_distinct_colors,
        })
    }

    fn from_rgba(rgba: &image::RgbaImage) -> Self {
        let mask = Mask::from_rgba(rgba);
        let outlines: Vec<VectorStroke> = mask
            .contours()
            .into_iter()
            .filter(|r| perimeter(r) >= MIN_PERIMETER)
            .map(|r| VectorStroke {
                rgb: sample_stroke_rgb(rgba, &r),
                points: r,
                closed: true,
            })
            .collect();
        let mut centerlines = mask.skeleton_strokes(Some(rgba), 1.0, 1.0);
        if centerlines.is_empty() {
            centerlines.clone_from(&outlines);
        }
        let relative_thickness = mask.relative_thickness();
        let default_style =
            if relative_thickness > 0.0 && relative_thickness < LINE_ART_THICKNESS && !centerlines.is_empty() {
                TraceStyle::Centerline
            } else {
                TraceStyle::Outline
            };
        let has_distinct_colors =
            detect_distinct_colors(&outlines) || detect_distinct_colors(&centerlines);
        Self {
            outlines,
            centerlines,
            default_style,
            has_distinct_colors,
        }
    }

    /// Active stroke list for `style`, falling back to the other list if empty.
    fn strokes_for(&self, style: TraceStyle) -> &[VectorStroke] {
        match style {
            TraceStyle::Centerline if !self.centerlines.is_empty() => &self.centerlines,
            _ if !self.outlines.is_empty() => &self.outlines,
            _ => &self.centerlines,
        }
    }

    /// `true` when no strokes could be extracted in either mode.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.outlines.is_empty() && self.centerlines.is_empty()
    }
}

/// Which pixels of an image are inside its shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    width: usize,
    height: usize,
    inside: Vec<bool>,
}

impl Mask {
    /// Reads the SVG or image at `path`, at most [`MASK_SIDE`] pixels on its longer side.
    ///
    /// A pixel is inside where it is opaque if the picture has any transparent pixels, else
    /// where it contrasts with the image border (dark on light, or light on dark).
    ///
    /// # Errors
    ///
    /// Returns a message when the file cannot be read or decoded.
    #[cfg(test)]
    pub fn load(path: &Path) -> Result<Self, String> {
        let svg = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
        let rgba = if svg {
            let data = std::fs::read(path).map_err(|error| error.to_string())?;
            let tree = usvg::Tree::from_data(&data, &usvg::Options::default())
                .map_err(|error| error.to_string())?;
            let size = tree.size();
            let scale = MASK_SIDE as f32 / size.width().max(size.height());
            let (width, height) = (
                (size.width() * scale).ceil() as u32,
                (size.height() * scale).ceil() as u32,
            );
            let mut pixmap =
                tiny_skia::Pixmap::new(width.max(1), height.max(1)).ok_or("the SVG has no size")?;
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(scale, scale),
                &mut pixmap.as_mut(),
            );
            image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take())
                .ok_or("the SVG could not be drawn")?
        } else {
            let image = image::open(path).map_err(|error| error.to_string())?;
            image.thumbnail(MASK_SIDE, MASK_SIDE).to_rgba8()
        };
        Ok(Self::from_rgba(&rgba))
    }

    fn from_rgba(rgba: &image::RgbaImage) -> Self {
        let transparent = rgba.pixels().any(|pixel| pixel[3] < ALPHA_CUTOFF);
        let alpha_cutoff = ALPHA_CUTOFF;
        let luma = |r: u8, g: u8, b: u8| {
            0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b)
        };
        let dark_background = if transparent {
            false
        } else {
            let (width, height) = (rgba.width(), rgba.height());
            let mut sum = 0.0;
            let mut count = 0usize;
            for x in 0..width {
                for y in [0, height.saturating_sub(1)] {
                    let image::Rgba([r, g, b, _]) = *rgba.get_pixel(x, y);
                    sum += luma(r, g, b);
                    count += 1;
                }
            }
            for y in 1..height.saturating_sub(1) {
                for x in [0, width.saturating_sub(1)] {
                    let image::Rgba([r, g, b, _]) = *rgba.get_pixel(x, y);
                    sum += luma(r, g, b);
                    count += 1;
                }
            }
            count > 0 && (sum / count as f64) < MIDDLE_LUMA
        };
        let inside = rgba
            .pixels()
            .map(|&image::Rgba([r, g, b, a])| {
                if transparent {
                    a >= alpha_cutoff
                } else if dark_background {
                    luma(r, g, b) >= MIDDLE_LUMA
                } else {
                    luma(r, g, b) < MIDDLE_LUMA
                }
            })
            .collect();
        Self {
            width: rgba.width() as usize,
            height: rgba.height() as usize,
            inside,
        }
    }

    fn at(&self, x: i32, y: i32) -> bool {
        (0..self.width as i32).contains(&x)
            && (0..self.height as i32).contains(&y)
            && self.inside[y as usize * self.width + x as usize]
    }

    /// Average stroke thickness (`2 * area / boundary`) divided by the longer side.
    /// Thin ink line art scores `< 0.085`; solid filled silhouettes score much higher.
    fn relative_thickness(&self) -> f64 {
        let mut area = 0usize;
        let mut boundary = 0usize;
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                if !self.at(x, y) {
                    continue;
                }
                area += 1;
                if !self.at(x - 1, y)
                    || !self.at(x + 1, y)
                    || !self.at(x, y - 1)
                    || !self.at(x, y + 1)
                {
                    boundary += 1;
                }
            }
        }
        if area == 0 || boundary == 0 {
            return 0.0;
        }
        let side = self.width.max(self.height).max(1) as f64;
        (2.0 * area as f64 / boundary as f64) / side
    }

    /// Zhang-Suen morphological thinning into a 1-pixel 8-connected medial-axis skeleton,
    /// followed by graph tracing, barb pruning, degree-2 chain merging, and gentle smoothing.
    #[expect(
        clippy::too_many_lines,
        clippy::many_single_char_names,
        reason = "self-contained Zhang-Suen skeletonization and graph tracer"
    )]
    fn skeleton_strokes(
        &self,
        rgba: Option<&image::RgbaImage>,
        scale_x: f64,
        scale_y: f64,
    ) -> Vec<VectorStroke> {
        let (w, h) = (self.width, self.height);
        if w == 0 || h == 0 {
            return Vec::new();
        }
        let pw = w + 2;
        let ph = h + 2;
        let mut grid = vec![false; pw * ph];
        for y in 0..h {
            for x in 0..w {
                grid[(y + 1) * pw + (x + 1)] = self.inside[y * w + x];
            }
        }

        // Zhang-Suen iterative thinning.
        let mut to_clear = Vec::new();
        loop {
            let mut changed = false;
            for step in 0..2 {
                to_clear.clear();
                for y in 1..=h {
                    for x in 1..=w {
                        let index = y * pw + x;
                        if !grid[index] {
                            continue;
                        }
                        let p2 = u8::from(grid[(y - 1) * pw + x]);
                        let p3 = u8::from(grid[(y - 1) * pw + (x + 1)]);
                        let p4 = u8::from(grid[y * pw + (x + 1)]);
                        let p5 = u8::from(grid[(y + 1) * pw + (x + 1)]);
                        let p6 = u8::from(grid[(y + 1) * pw + x]);
                        let p7 = u8::from(grid[(y + 1) * pw + (x - 1)]);
                        let p8 = u8::from(grid[y * pw + (x - 1)]);
                        let p9 = u8::from(grid[(y - 1) * pw + (x - 1)]);
                        let b = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                        if !(2..=6).contains(&b) {
                            continue;
                        }
                        let ring = [p2, p3, p4, p5, p6, p7, p8, p9];
                        let mut a = 0u8;
                        for k in 0..8 {
                            if ring[k] == 0 && ring[(k + 1) & 7] == 1 {
                                a += 1;
                            }
                        }
                        if a != 1 {
                            continue;
                        }
                        let condition = if step == 0 {
                            p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
                        } else {
                            p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
                        };
                        if condition {
                            to_clear.push(index);
                        }
                    }
                }
                if !to_clear.is_empty() {
                    changed = true;
                    for &index in &to_clear {
                        grid[index] = false;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        // Build undirected adjacency list, omitting redundant diagonals that share a 4-neighbor
        // (eliminates spurious 3-cycles at L-corners and junctions).
        let mut id_of = vec![usize::MAX; pw * ph];
        let mut coordinates: Vec<(usize, usize)> = Vec::new();
        for y in 1..=h {
            for x in 1..=w {
                let index = y * pw + x;
                if grid[index] {
                    id_of[index] = coordinates.len();
                    coordinates.push((x - 1, y - 1));
                }
            }
        }
        let n = coordinates.len();
        if n == 0 {
            return Vec::new();
        }
        let mut adjacency: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
        let mut edges: Vec<(usize, usize)> = Vec::new();
        let mut add_edge = |u: usize, v: usize| {
            let edge_id = edges.len();
            edges.push((u, v));
            adjacency[u].push((v, edge_id));
            adjacency[v].push((u, edge_id));
        };
        for (u, &(x, y)) in coordinates.iter().enumerate() {
            let (gx, gy) = (x + 1, y + 1);
            // East (4-connected)
            if grid[gy * pw + (gx + 1)] {
                add_edge(u, id_of[gy * pw + (gx + 1)]);
            }
            // South (4-connected)
            if grid[(gy + 1) * pw + gx] {
                add_edge(u, id_of[(gy + 1) * pw + gx]);
            }
            // South-East (diagonal only if neither East nor South is on)
            if grid[(gy + 1) * pw + (gx + 1)]
                && !grid[gy * pw + (gx + 1)]
                && !grid[(gy + 1) * pw + gx]
            {
                add_edge(u, id_of[(gy + 1) * pw + (gx + 1)]);
            }
            // South-West (diagonal only if neither West nor South is on)
            if grid[(gy + 1) * pw + (gx - 1)]
                && !grid[gy * pw + (gx - 1)]
                && !grid[(gy + 1) * pw + gx]
            {
                add_edge(u, id_of[(gy + 1) * pw + (gx - 1)]);
            }
        }

        // Contract connected clusters of degree>=3 junction pixels into single centroid vertices
        // to eliminate spurious 2x2 micro-loops and jagged T-junction clusters from thinning.
        let mut cluster_of = vec![usize::MAX; n];
        let mut c_coordinates: Vec<[f64; 2]> = Vec::new();
        for u in 0..n {
            if cluster_of[u] != usize::MAX {
                continue;
            }
            if adjacency[u].len() < skeleton::JUNCTION_DEGREE {
                cluster_of[u] = c_coordinates.len();
                c_coordinates.push([coordinates[u].0 as f64 + 0.5, coordinates[u].1 as f64 + 0.5]);
                continue;
            }
            let cid = c_coordinates.len();
            let mut stack = vec![u];
            cluster_of[u] = cid;
            let (mut sx, mut sy, mut count) = (0.0, 0.0, 0usize);
            while let Some(current) = stack.pop() {
                sx += coordinates[current].0 as f64 + 0.5;
                sy += coordinates[current].1 as f64 + 0.5;
                count += 1;
                for &(nb, _) in &adjacency[current] {
                    if adjacency[nb].len() >= skeleton::JUNCTION_DEGREE && cluster_of[nb] == usize::MAX {
                        cluster_of[nb] = cid;
                        stack.push(nb);
                    }
                }
            }
            c_coordinates.push([sx / count as f64, sy / count as f64]);
        }
        let cn = c_coordinates.len();
        let mut c_adjacency: Vec<Vec<(usize, usize)>> = vec![Vec::new(); cn];
        let mut c_edges: Vec<(usize, usize)> = Vec::new();
        let mut seen_pair: std::collections::HashSet<(usize, usize)> =
            std::collections::HashSet::new();
        for &(u, v) in &edges {
            let (cu, cv) = (cluster_of[u], cluster_of[v]);
            if cu == cv {
                continue;
            }
            let key = if cu < cv { (cu, cv) } else { (cv, cu) };
            if seen_pair.insert(key) {
                let edge_id = c_edges.len();
                c_edges.push((cu, cv));
                c_adjacency[cu].push((cv, edge_id));
                c_adjacency[cv].push((cu, edge_id));
            }
        }

        // Trace maximal chains between non-degree-2 vertices, then trace pure closed loops.
        let mut used = vec![false; c_edges.len()];
        let mut chains: Vec<(Vec<usize>, bool)> = Vec::new();
        for start in 0..cn {
            if c_adjacency[start].len() == 2 || c_adjacency[start].is_empty() {
                continue;
            }
            for &(next, edge_id) in &c_adjacency[start] {
                if used[edge_id] {
                    continue;
                }
                used[edge_id] = true;
                let mut chain = vec![start, next];
                let mut current = next;
                while c_adjacency[current].len() == 2 {
                    let Some(&(nb, neighbor_edge)) = c_adjacency[current].iter().find(|&&(_, e)| !used[e]) else {
                        break;
                    };
                    used[neighbor_edge] = true;
                    chain.push(nb);
                    current = nb;
                    if current == start {
                        break;
                    }
                }
                let closed = chain.len() >= LEAST_RING_POINTS && chain.first() == chain.last();
                chains.push((chain, closed));
            }
        }
        // Remaining unvisited edges belong to pure closed loops (every vertex has degree 2).
        for edge_id in 0..c_edges.len() {
            if used[edge_id] {
                continue;
            }
            used[edge_id] = true;
            let (start, mut current) = c_edges[edge_id];
            let mut chain = vec![start, current];
            while current != start {
                let Some(&(nb, neighbor_edge)) = c_adjacency[current].iter().find(|&&(_, e)| !used[e]) else {
                    break;
                };
                used[neighbor_edge] = true;
                chain.push(nb);
                current = nb;
            }
            let closed = chain.len() >= LEAST_RING_POINTS && chain.first() == chain.last();
            chains.push((chain, closed));
        }

        // Iteratively prune short morphological barbs (junction -> endpoint with length <= spur_limit)
        // and microscopic closed loops (<= 6 px perimeter) left at thick crossings.
        let average_thickness = self.relative_thickness() * w.max(h) as f64;
        let spur_limit = (average_thickness * skeleton::SPUR_THICKNESS).clamp(skeleton::SPUR_LEAST, skeleton::SPUR_MOST);
        let chain_length = |chain: &[usize]| -> f64 {
            chain
                .windows(2)
                .map(|pair| {
                    let [ax, ay] = c_coordinates[pair[0]];
                    let [bx, by] = c_coordinates[pair[1]];
                    (bx - ax).hypot(by - ay)
                })
                .sum()
        };
        let mut active: Vec<(Vec<usize>, bool)> = chains
            .into_iter()
            .filter(|(chain, closed)| !*closed || chain_length(chain) > skeleton::LONGEST_DROPPED_LOOP)
            .collect();
        for _ in 0..skeleton::PRUNING_PASSES {
            let mut degrees: HashMap<usize, usize> = HashMap::new();
            for (chain, closed) in &active {
                if *closed || chain.len() < 2 {
                    continue;
                }
                *degrees.entry(chain[0]).or_default() += 1;
                *degrees.entry(chain[chain.len() - 1]).or_default() += 1;
            }
            let before = active.len();
            active.retain(|(chain, closed)| {
                if *closed {
                    return true;
                }
                let (a, b) = (chain[0], chain[chain.len() - 1]);
                let (degree_a, degree_b) = (
                    degrees.get(&a).copied().unwrap_or(0),
                    degrees.get(&b).copied().unwrap_or(0),
                );
                let is_barb = (degree_a >= skeleton::JUNCTION_DEGREE && degree_b == 1) || (degree_b >= skeleton::JUNCTION_DEGREE && degree_a == 1);
                !is_barb || chain_length(chain) > spur_limit
            });
            if active.len() == before {
                break;
            }
        }

        // Merge open chains that meet at a now-degree-2 junction (or smooth collinear pair at a
        // 3-way T-junction) so curves stay long, continuous, and artifact-free.
        let end_tangent = |chain: &[usize], at_end: bool| -> [f64; 2] {
            let k = chain.len().min(skeleton::END_TANGENT_POINTS);
            let (p0, p1) = if at_end {
                (
                    c_coordinates[chain[chain.len() - 1]],
                    c_coordinates[chain[chain.len() - k]],
                )
            } else {
                (c_coordinates[chain[0]], c_coordinates[chain[k - 1]])
            };
            let (delta_x, delta_y) = (p1[0] - p0[0], p1[1] - p0[1]);
            let length = delta_x.hypot(delta_y).max(skeleton::LEAST_TANGENT_LENGTH);
            [delta_x / length, delta_y / length]
        };
        loop {
            let mut end_counts: HashMap<usize, Vec<(usize, bool)>> = HashMap::new();
            for (ci, (chain, closed)) in active.iter().enumerate() {
                if *closed || chain.len() < 2 {
                    continue;
                }
                end_counts.entry(chain[0]).or_default().push((ci, false));
                end_counts
                    .entry(chain[chain.len() - 1])
                    .or_default()
                    .push((ci, true));
            }
            // Prefer exact degree-2 merges first; then smooth collinear pairs at T-junctions (dot < -0.75, i.e. > 138°).
            let mut merge = end_counts.values().find_map(|list| {
                (list.len() == 2 && list[0].0 != list[1].0).then(|| (list[0], list[1]))
            });
            if merge.is_none() {
                let mut best_dot = skeleton::COLLINEAR_DOT;
                for list in end_counts.values() {
                    if list.len() < skeleton::JUNCTION_DEGREE {
                        continue;
                    }
                    for p in 0..list.len() {
                        for q in p + 1..list.len() {
                            if list[p].0 == list[q].0 {
                                continue;
                            }
                            let ta = end_tangent(&active[list[p].0].0, list[p].1);
                            let tb = end_tangent(&active[list[q].0].0, list[q].1);
                            let dot = ta[0] * tb[0] + ta[1] * tb[1];
                            if dot < best_dot {
                                best_dot = dot;
                                merge = Some((list[p], list[q]));
                            }
                        }
                    }
                }
            }
            let Some(((i, end_i), (j, end_j))) = merge else {
                break;
            };
            let (high, low) = if i > j { (i, j) } else { (j, i) };
            let (second, _) = active.remove(high);
            let (first, _) = active.remove(low);
            let (mut a, a_at_end, mut b, b_at_end) = if low == i {
                (first, end_i, second, end_j)
            } else {
                (second, end_j, first, end_i)
            };
            if !a_at_end {
                a.reverse();
            }
            if b_at_end {
                b.reverse();
            }
            a.extend_from_slice(&b[1..]);
            let closed = a.len() >= LEAST_RING_POINTS && a.first() == a.last();
            active.push((a, closed));
        }

        // Drop tiny isolated specks (< 2.5% of mask longer side) that render as stray glitch dashes.
        let min_isolated_length = (w.max(h) as f64 * skeleton::ISOLATED_SHARE).max(skeleton::ISOLATED_LEAST);
        let mut end_degrees: HashMap<usize, usize> = HashMap::new();
        for (chain, closed) in &active {
            if !*closed && chain.len() >= 2 {
                *end_degrees.entry(chain[0]).or_default() += 1;
                *end_degrees.entry(chain[chain.len() - 1]).or_default() += 1;
            }
        }

        // Convert surviving chains to gently smoothed source-space VectorStrokes.
        let mut strokes = Vec::with_capacity(active.len());
        for (chain, closed) in active {
            if chain.len() < 2 {
                continue;
            }
            if closed {
                if chain_length(&chain) < min_isolated_length {
                    continue;
                }
            } else {
                let start_degree = end_degrees.get(&chain[0]).copied().unwrap_or(0);
                let end_degree = end_degrees.get(&chain[chain.len() - 1]).copied().unwrap_or(0);
                if start_degree <= 1 && end_degree <= 1 && chain_length(&chain) < min_isolated_length {
                    continue;
                }
            }
            let raw: Vec<[f64; 2]> = chain.iter().map(|&u| c_coordinates[u]).collect();
            let smoothed = if raw.len() >= skeleton::TWICE_SMOOTHED_POINTS {
                smooth_polyline(&smooth_polyline(&raw, closed), closed)
            } else {
                smooth_polyline(&raw, closed)
            };
            let rgb = rgba.and_then(|image| sample_stroke_rgb(image, &smoothed));
            let points = smoothed
                .into_iter()
                .map(|[x, y]| [x * scale_x, y * scale_y])
                .collect();
            strokes.push(VectorStroke {
                points,
                closed,
                rgb,
            });
        }
        strokes
    }

    /// The edges of the shape as closed polylines in pixels, y down (marching squares through
    /// the pixel centres, with the outside all around).
    fn contours(&self) -> Vec<Vec<[f64; 2]>> {
        // Edge midpoints in doubled pixel units: top, right, bottom and left of a cell.
        let mut segments: Vec<[(i32, i32); 2]> = Vec::new();
        for y in -1..self.height as i32 {
            for x in -1..self.width as i32 {
                let case = u8::from(self.at(x, y)) << 3
                    | u8::from(self.at(x + 1, y)) << 2
                    | u8::from(self.at(x + 1, y + 1)) << 1
                    | u8::from(self.at(x, y + 1));
                let (top, right, bottom, left) = (
                    (2 * x + 1, 2 * y),
                    (2 * x + 2, 2 * y + 1),
                    (2 * x + 1, 2 * y + 2),
                    (2 * x, 2 * y + 1),
                );
                let pairs: &[[(i32, i32); 2]] = match case {
                    1 | 14 => &[[left, bottom]],
                    2 | 13 => &[[bottom, right]],
                    3 | 12 => &[[left, right]],
                    4 | 11 => &[[top, right]],
                    5 => &[[left, top], [bottom, right]],
                    6 | 9 => &[[top, bottom]],
                    7 | 8 => &[[left, top]],
                    10 => &[[top, right], [left, bottom]],
                    _ => &[],
                };
                segments.extend_from_slice(pairs);
            }
        }
        let mut ends: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (index, segment) in segments.iter().enumerate() {
            for end in segment {
                ends.entry(*end).or_default().push(index);
            }
        }
        let mut used = vec![false; segments.len()];
        let mut rings = Vec::new();
        for first in 0..segments.len() {
            if used[first] {
                continue;
            }
            used[first] = true;
            let [start, mut at] = segments[first];
            let mut ring = vec![start, at];
            while at != start {
                let Some(&next) = ends[&at].iter().find(|&&index| !used[index]) else {
                    break;
                };
                used[next] = true;
                at = if segments[next][0] == at {
                    segments[next][1]
                } else {
                    segments[next][0]
                };
                ring.push(at);
            }
            rings.push(
                ring.into_iter()
                    .map(|(x, y)| [f64::from(x) * 0.5, f64::from(y) * 0.5])
                    .collect(),
            );
        }
        rings
    }
}

/// Recursively flattens all visible paths in a `usvg` group into vector polylines.
fn collect_usvg_group(
    group: &usvg::Group,
    flatness: f64,
    outlines: &mut Vec<VectorStroke>,
    explicit_strokes: &mut Vec<VectorStroke>,
) {
    let paint_rgb = |paint: &usvg::Paint| match paint {
        usvg::Paint::Color(c) => Some([c.red, c.green, c.blue]),
        _ => None,
    };
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => collect_usvg_group(g, flatness, outlines, explicit_strokes),
            usvg::Node::Path(path) => {
                if !path.is_visible() {
                    continue;
                }
                let has_fill = path.fill().is_some();
                let has_stroke = path.stroke().is_some();
                if !has_fill && !has_stroke {
                    continue;
                }
                let stroke_rgb = path.stroke().and_then(|s| paint_rgb(s.paint()));
                let fill_rgb = path.fill().and_then(|f| paint_rgb(f.paint()));
                let rgb = if has_stroke && !has_fill {
                    stroke_rgb
                } else {
                    fill_rgb.or(stroke_rgb)
                };
                let transform = path.abs_transform();
                let map_point = |mut p: tiny_skia::Point| -> [f64; 2] {
                    transform.map_point(&mut p);
                    [f64::from(p.x), f64::from(p.y)]
                };
                let mut current: Vec<[f64; 2]> = Vec::new();
                let mut push_subpath = |points: &mut Vec<[f64; 2]>, closed: bool| {
                    if points.len() >= 2 {
                        let stroke = VectorStroke {
                            points: std::mem::take(points),
                            closed,
                            rgb,
                        };
                        if has_stroke && !has_fill {
                            explicit_strokes.push(stroke.clone());
                        }
                        outlines.push(stroke);
                    } else {
                        points.clear();
                    }
                };
                for segment in path.data().segments() {
                    match segment {
                        tiny_skia::PathSegment::MoveTo(point) => {
                            push_subpath(&mut current, false);
                            current.push(map_point(point));
                        }
                        tiny_skia::PathSegment::LineTo(point) => {
                            let p = map_point(point);
                            if current
                                .last()
                                .is_none_or(|&previous| (previous[0] - p[0]).hypot(previous[1] - p[1]) > SAME_POINT)
                            {
                                current.push(p);
                            }
                        }
                        tiny_skia::PathSegment::QuadTo(c, end) => {
                            let Some(&p0) = current.last() else { continue };
                            flatten_quad(p0, map_point(c), map_point(end), flatness, 0, &mut current);
                        }
                        tiny_skia::PathSegment::CubicTo(c1, c2, end) => {
                            let Some(&p0) = current.last() else { continue };
                            flatten_cubic(
                                p0,
                                map_point(c1),
                                map_point(c2),
                                map_point(end),
                                flatness,
                                0,
                                &mut current,
                            );
                        }
                        tiny_skia::PathSegment::Close => {
                            if let (Some(&first), Some(&last)) = (current.first(), current.last())
                                && (first[0] - last[0]).hypot(first[1] - last[1]) > SAME_POINT
                            {
                                current.push(first);
                            }
                            let closed = current.len() >= LEAST_RING_POINTS;
                            push_subpath(&mut current, closed);
                        }
                    }
                }
                push_subpath(&mut current, false);
            }
            usvg::Node::Image(_) | usvg::Node::Text(_) => {}
        }
    }
}

fn flatten_quad(
    p0: [f64; 2],
    p1: [f64; 2],
    p2: [f64; 2],
    tolerance: f64,
    depth: u8,
    out: &mut Vec<[f64; 2]>,
) {
    if depth >= DEEPEST_CURVE_SPLIT || distance(p1, p0, p2) <= tolerance {
        out.push(p2);
        return;
    }
    let m01 = [f64::midpoint(p0[0], p1[0]), f64::midpoint(p0[1], p1[1])];
    let m12 = [f64::midpoint(p1[0], p2[0]), f64::midpoint(p1[1], p2[1])];
    let mid = [f64::midpoint(m01[0], m12[0]), f64::midpoint(m01[1], m12[1])];
    flatten_quad(p0, m01, mid, tolerance, depth + 1, out);
    flatten_quad(mid, m12, p2, tolerance, depth + 1, out);
}

fn flatten_cubic(
    p0: [f64; 2],
    p1: [f64; 2],
    p2: [f64; 2],
    p3: [f64; 2],
    tolerance: f64,
    depth: u8,
    out: &mut Vec<[f64; 2]>,
) {
    let error = distance(p1, p0, p3).max(distance(p2, p0, p3));
    if depth >= DEEPEST_CURVE_SPLIT || error <= tolerance {
        out.push(p3);
        return;
    }
    let q0 = [f64::midpoint(p0[0], p1[0]), f64::midpoint(p0[1], p1[1])];
    let q1 = [f64::midpoint(p1[0], p2[0]), f64::midpoint(p1[1], p2[1])];
    let q2 = [f64::midpoint(p2[0], p3[0]), f64::midpoint(p2[1], p3[1])];
    let r0 = [f64::midpoint(q0[0], q1[0]), f64::midpoint(q0[1], q1[1])];
    let r1 = [f64::midpoint(q1[0], q2[0]), f64::midpoint(q1[1], q2[1])];
    let mid = [f64::midpoint(r0[0], r1[0]), f64::midpoint(r0[1], r1[1])];
    flatten_cubic(p0, q0, r0, mid, tolerance, depth + 1, out);
    flatten_cubic(mid, r1, q2, p3, tolerance, depth + 1, out);
}

/// One gentle `[0.25, 0.5, 0.25]` smoothing pass to remove pixel-grid staircase jitter.
fn smooth_polyline(points: &[[f64; 2]], closed: bool) -> Vec<[f64; 2]> {
    if points.len() < 3 {
        return points.to_vec();
    }
    if closed && points.len() >= LEAST_RING_POINTS {
        let open = &points[..points.len() - 1];
        let n = open.len();
        let mut out = Vec::with_capacity(points.len());
        for i in 0..n {
            let previous = open[(i + n - 1) % n];
            let current = open[i];
            let next = open[(i + 1) % n];
            out.push([
                NEIGHBOR_WEIGHT * previous[0] + 0.5 * current[0] + NEIGHBOR_WEIGHT * next[0],
                NEIGHBOR_WEIGHT * previous[1] + 0.5 * current[1] + NEIGHBOR_WEIGHT * next[1],
            ]);
        }
        out.push(out[0]);
        out
    } else {
        let mut out = Vec::with_capacity(points.len());
        out.push(points[0]);
        for w in points.windows(3) {
            out.push([
                NEIGHBOR_WEIGHT * w[0][0] + 0.5 * w[1][0] + NEIGHBOR_WEIGHT * w[2][0],
                NEIGHBOR_WEIGHT * w[0][1] + 0.5 * w[1][1] + NEIGHBOR_WEIGHT * w[2][1],
            ]);
        }
        out.push(points[points.len() - 1]);
        out
    }
}

/// Samples the average opaque RGB color along `points` in pixel coordinates.
fn sample_stroke_rgb(rgba: &image::RgbaImage, points: &[[f64; 2]]) -> Option<[u8; 3]> {
    let (width, height) = (rgba.width() as i32, rgba.height() as i32);
    let (mut sr, mut sg, mut sb, mut count) = (0u64, 0u64, 0u64, 0u64);
    let step = (points.len() / trace_color::SAMPLES).max(1);
    for point in points.iter().step_by(step) {
        let px = (point[0].floor() as i32).clamp(0, width - 1);
        let py = (point[1].floor() as i32).clamp(0, height - 1);
        let image::Rgba([red, green, blue, alpha]) = *rgba.get_pixel(px as u32, py as u32);
        if alpha >= trace_color::LEAST_ALPHA {
            sr += u64::from(red);
            sg += u64::from(green);
            sb += u64::from(blue);
            count += 1;
        }
    }
    (count > 0).then_some([(sr / count) as u8, (sg / count) as u8, (sb / count) as u8])
}

/// `true` when `strokes` contain at least two visually distinct colors (or any saturated color).
fn detect_distinct_colors(strokes: &[VectorStroke]) -> bool {
    let mut first: Option<[u8; 3]> = None;
    for s in strokes {
        let Some(rgb) = s.rgb else { continue };
        let saturation = rgb[0].max(rgb[1]).max(rgb[2]) - rgb[0].min(rgb[1]).min(rgb[2]);
        if saturation >= trace_color::LEAST_SATURATION {
            return true;
        }
        if let Some(previous) = first {
            let difference = i32::from(rgb[0]).abs_diff(i32::from(previous[0]))
                + i32::from(rgb[1]).abs_diff(i32::from(previous[1]))
                + i32::from(rgb[2]).abs_diff(i32::from(previous[2]));
            if difference >= trace_color::LEAST_DIFFERENCE {
                return true;
            }
        } else {
            first = Some(rgb);
        }
    }
    false
}

/// Maps an optional source RGB color to a crisp thin `AIR_CRUSH_COLORS` `variation` (`1..=15`).
///
/// Monochrome black-ink drawings map to White (`10`) so they stand out cleanly on dark backgrounds
/// and render at UMIGURI's crisp `hw = 7.0` thickness instead of `variation = 0`'s double thickness.
fn map_crush_variation(rgb: Option<[u8; 3]>, has_distinct_colors: bool, use_colors: bool) -> u8 {
    if !use_colors {
        return 0;
    }
    let Some([r, g, b]) = rgb else { return trace_color::WHITE };
    if !has_distinct_colors {
        return trace_color::WHITE;
    }
    let luma = 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b);
    let saturation = r.max(g).max(b) - r.min(g).min(b);
    if luma < trace_color::INK_LUMA && saturation < trace_color::INK_SATURATION {
        return trace_color::WHITE; // Bright white for black ink outlines on dark playfield.
    }
    let mut best_var = trace_color::WHITE;
    let mut best_distance = i64::MAX;
    for (index, &bgr) in crate::palette::AIR_CRUSH_COLORS.iter().enumerate() {
        let var = (index + 1) as u8;
        if var == trace_color::BLACK {
            continue; // Skip pure black (invisible on dark background).
        }
        let pr = i64::from(bgr & 0xff);
        let pg = i64::from((bgr >> 8) & 0xff);
        let pb = i64::from((bgr >> 16) & 0xff);
        let (delta_red, delta_green, delta_blue) = (i64::from(r) - pr, i64::from(g) - pg, i64::from(b) - pb);
        let distance = trace_color::RED_WEIGHT * delta_red * delta_red + trace_color::GREEN_WEIGHT * delta_green * delta_green + trace_color::BLUE_WEIGHT * delta_blue * delta_blue;
        if distance < best_distance {
            best_distance = distance;
            best_var = var;
        }
    }
    best_var
}

/// Arc length of an open or closed polyline.
fn stroke_length(points: &[[f64; 2]]) -> f64 {
    points
        .windows(2)
        .map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]))
        .sum()
}

/// Length around the closed polyline `ring`.
fn perimeter(ring: &[[f64; 2]]) -> f64 {
    stroke_length(ring)
}

/// Simplifies `strokes` (normalized to `[0, 1]` scale) using binary-searched RDP tolerance so
/// they fit within `budget` points with minimum distortion, longest strokes prioritized if capped.
fn fit_strokes_budget(strokes: &[VectorStroke], normalized: f64, budget: usize) -> Vec<VectorStroke> {
    if strokes.is_empty() || budget < 2 {
        return Vec::new();
    }
    let mut ordered: Vec<&VectorStroke> = strokes.iter().filter(|s| s.points.len() >= 2).collect();
    ordered.sort_by(|a, b| stroke_length(&b.points).total_cmp(&stroke_length(&a.points)));

    let simplify_all = |normalized_tolerance: f64| -> Vec<VectorStroke> {
        let tolerance = normalized_tolerance * normalized;
        ordered
            .iter()
            .filter_map(|s| {
                let points = if s.closed && s.points.len() >= LEAST_RING_POINTS {
                    thin_ring(&s.points, tolerance)
                } else {
                    thin(&s.points, tolerance)
                };
                (points.len() >= 2).then_some(VectorStroke {
                    points,
                    closed: s.closed,
                    rgb: s.rgb,
                })
            })
            .collect()
    };

    let (mut low, mut high) = IMPORT_NORMALIZED_TOLERANCE;
    let initial = simplify_all(low);
    if initial.iter().map(|s| s.points.len()).sum::<usize>() <= budget {
        return initial;
    }
    let mut best = simplify_all(high);
    if best.iter().map(|s| s.points.len()).sum::<usize>() <= budget {
        for _ in 0..TOLERANCE_SEARCH_STEPS {
            let mid = f64::midpoint(low, high);
            let candidate = simplify_all(mid);
            if candidate.iter().map(|s| s.points.len()).sum::<usize>() <= budget {
                best = candidate;
                high = mid;
            } else {
                low = mid;
            }
        }
        return best;
    }
    let mut total = 0;
    best.into_iter()
        .take_while(|s| {
            total += s.points.len();
            total <= budget
        })
        .collect()
}

#[derive(Clone, Copy)]
struct HalfLaneSample {
    half_lane: i32,
    y: i32,
    exact_crossing: bool,
}

/// Projects a continuous `(lane, y)` curve onto exact half-lane center crossings (`lane = 0.5 * k`)
/// plus true corners and local X/Y extrema so smooth curves stay genuinely curved with zero
/// staircase artifacts while preserving fine details (fingers, eyes, toes, sharp corners).
fn sample_curve_half_lanes(
    points: &[[f64; 2]],
    closed: bool,
    y_per_lane: f64,
    y_clamp: Option<(i32, i32)>,
) -> Vec<(i32, i32)> {
    if points.len() < 2 {
        return Vec::new();
    }
    let clamp_y = |v: f64| -> i32 {
        let r = v.round() as i32;
        y_clamp.map_or(r, |(low, high)| r.clamp(low, high))
    };

    let mut clean: Vec<[f64; 2]> = Vec::with_capacity(points.len());
    for &p in points {
        if clean
            .last()
            .is_none_or(|&q| (p[0] - q[0]).hypot((p[1] - q[1]) / y_per_lane) > half_lane::LEAST_DISTANCE)
        {
            clean.push(p);
        }
    }
    if closed
        && clean.len() >= LEAST_OPEN_RING_POINTS
        && (clean[0][0] - clean[clean.len() - 1][0]).hypot(clean[0][1] - clean[clean.len() - 1][1])
            > SAME_POINT
    {
        clean.push(clean[0]);
    }
    let n = clean.len();
    if n < 2 {
        return Vec::new();
    }

    let mut is_feature = vec![false; n];
    if !closed {
        (is_feature[0], is_feature[n - 1]) = (true, true);
    }
    let loop_closed = closed
        && n >= LEAST_RING_POINTS
        && (clean[0][0] - clean[n - 1][0]).hypot(clean[0][1] - clean[n - 1][1]) <= SAME_POINT;
    let last_index = if loop_closed { n - 1 } else { n };
    for i in 0..last_index {
        if !closed && (i == 0 || i + 1 == last_index) {
            continue;
        }
        let (previous, current, next) = (
            clean[(i + last_index - 1) % last_index],
            clean[i],
            clean[(i + 1) % last_index],
        );
        let (delta_x0, delta_y0) = (current[0] - previous[0], (current[1] - previous[1]) / y_per_lane);
        let (delta_x1, delta_y1) = (next[0] - current[0], (next[1] - current[1]) / y_per_lane);
        let (l0, l1) = (delta_x0.hypot(delta_y0), delta_x1.hypot(delta_y1));
        let sharp_corner = l0 > half_lane::LEAST_CORNER_SIDE && l1 > half_lane::LEAST_CORNER_SIDE && (delta_x0 * delta_x1 + delta_y0 * delta_y1) / (l0 * l1) < half_lane::SHARP_CORNER_DOT;
        let y_extremum = (current[1] - previous[1]) * (next[1] - current[1]) < 0.0;
        let x_extremum = (current[0] - previous[0]) * (next[0] - current[0]) < 0.0;
        is_feature[i] = sharp_corner || y_extremum || x_extremum;
    }

    let mut samples: Vec<HalfLaneSample> = Vec::with_capacity(n * 2);
    let push_sample = |samples: &mut Vec<HalfLaneSample>, s: HalfLaneSample| {
        if samples
            .last()
            .is_none_or(|previous| previous.half_lane != s.half_lane || previous.y != s.y)
        {
            samples.push(s);
        }
    };
    for i in 0..n - 1 {
        let (p0, p1) = (clean[i], clean[i + 1]);
        if is_feature[i] {
            push_sample(
                &mut samples,
                HalfLaneSample {
                    half_lane: (p0[0] * 2.0).round() as i32,
                    y: clamp_y(p0[1]),
                    exact_crossing: false,
                },
            );
        }
        let (u0, u1) = (p0[0] * 2.0, p1[0] * 2.0);
        let delta_u = u1 - u0;
        if delta_u > half_lane::LEAST_MOVE {
            for k in (u0.floor() as i32 + 1)..(u1.ceil() as i32) {
                let y = p0[1] + (p1[1] - p0[1]) * ((f64::from(k) - u0) / delta_u);
                push_sample(
                    &mut samples,
                    HalfLaneSample {
                        half_lane: k,
                        y: clamp_y(y),
                        exact_crossing: true,
                    },
                );
            }
        } else if delta_u < -half_lane::LEAST_MOVE {
            for k in ((u1.floor() as i32 + 1)..(u0.ceil() as i32)).rev() {
                let y = p0[1] + (p1[1] - p0[1]) * ((f64::from(k) - u0) / delta_u);
                push_sample(
                    &mut samples,
                    HalfLaneSample {
                        half_lane: k,
                        y: clamp_y(y),
                        exact_crossing: true,
                    },
                );
            }
        }
    }
    if !closed && is_feature[n - 1] {
        let p = clean[n - 1];
        push_sample(
            &mut samples,
            HalfLaneSample {
                half_lane: (p[0] * 2.0).round() as i32,
                y: clamp_y(p[1]),
                exact_crossing: false,
            },
        );
    }

    let mut out: Vec<(i32, i32)> = Vec::with_capacity(samples.len() + 1);
    for (index, s) in samples.iter().enumerate() {
        if !s.exact_crossing && (closed || (index > 0 && index + 1 < samples.len())) {
            let previous = samples[(index + samples.len() - 1) % samples.len()];
            let next = samples[(index + 1) % samples.len()];
            let near_previous = previous.exact_crossing
                && previous.half_lane == s.half_lane
                && f64::from((s.y - previous.y).abs()) < half_lane::MERGE_DISTANCE * y_per_lane;
            let near_next = next.exact_crossing
                && next.half_lane == s.half_lane
                && f64::from((s.y - next.y).abs()) < half_lane::MERGE_DISTANCE * y_per_lane;
            if (near_previous || near_next) && (s.y - previous.y) * (next.y - s.y) >= 0 {
                continue;
            }
        }
        let point = (s.half_lane, s.y);
        if out.last() != Some(&point) {
            out.push(point);
        }
    }
    if closed && out.len() >= LEAST_OPEN_RING_POINTS && out.first() != out.last() {
        out.push(out[0]);
    }
    simplify_quantized(&out, closed, y_per_lane, half_lane::QUANTIZED_TOLERANCE)
}

/// Removes collinear redundant points after integer quantization by running index-based RDP
/// in visual lane units (`[tl * 0.5, y / y_per_lane]`) with `tolerance_lanes`.
fn simplify_quantized(
    points: &[(i32, i32)],
    closed: bool,
    y_per_lane: f64,
    tolerance_lanes: f64,
) -> Vec<(i32, i32)> {
    let mut dedup: Vec<(i32, i32)> = Vec::with_capacity(points.len());
    for &p in points {
        if dedup.last() != Some(&p) {
            dedup.push(p);
        }
    }
    if dedup.len() <= 2 {
        return dedup;
    }
    let to_visibility = |p: (i32, i32)| [f64::from(p.0) * 0.5, f64::from(p.1) / y_per_lane];
    let keep_open = |slice: &[(i32, i32)]| -> Vec<(i32, i32)> {
        if slice.len() <= 2 {
            return slice.to_vec();
        }
        let mut keep = vec![false; slice.len()];
        keep[0] = true;
        keep[slice.len() - 1] = true;
        let mut stack = vec![(0usize, slice.len() - 1)];
        while let Some((a, b)) = stack.pop() {
            if b <= a + 1 {
                continue;
            }
            let va = to_visibility(slice[a]);
            let vb = to_visibility(slice[b]);
            let mut far_index = a;
            let mut far_distance = -1.0f64;
            for (i, &p) in slice.iter().enumerate().take(b).skip(a + 1) {
                let d = distance(to_visibility(p), va, vb);
                if d > far_distance {
                    far_distance = d;
                    far_index = i;
                }
            }
            if far_distance > tolerance_lanes {
                keep[far_index] = true;
                stack.push((a, far_index));
                stack.push((far_index, b));
            }
        }
        slice
            .iter()
            .zip(keep)
            .filter_map(|(&p, k)| k.then_some(p))
            .collect()
    };

    if closed && dedup.len() >= LEAST_RING_POINTS && dedup.first() == dedup.last() {
        let open = &dedup[..dedup.len() - 1];
        let v0 = to_visibility(open[0]);
        let (split, _) = open
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, &p)| {
                let visible_point = to_visibility(p);
                (i, (visible_point[0] - v0[0]).hypot(visible_point[1] - v0[1]))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((open.len() / 2, 0.0));
        let mut first = keep_open(&open[..=split]);
        let second_in: Vec<(i32, i32)> = open[split..]
            .iter()
            .copied()
            .chain(std::iter::once(open[0]))
            .collect();
        let second = keep_open(&second_in);
        first.extend_from_slice(&second[1..]);
        first
    } else {
        keep_open(&dedup)
    }
}

/// Projects `art` into colored 2D flat (`height = 0`) or 3D upright (`height = 0..=360`) AIR-CRUSH
/// traces directly from continuous vector / skeleton coordinates at the live `options`.
#[must_use]
pub fn build_imported(art: &ImportedArt, place: Place, options: ImportOptions) -> Vec<ColoredCrush> {
    let place = Place {
        width: place.width.clamp(1, FIELD_LANES),
        length: place.length.max(2),
        ..place
    };
    let raw_strokes = art.strokes_for(options.style);
    if raw_strokes.is_empty() {
        return Vec::new();
    }
    let (mut left, mut right, mut top, mut bottom) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for s in raw_strokes {
        for &[x, y] in &s.points {
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    if !left.is_finite() || !top.is_finite() {
        return Vec::new();
    }
    let source_width = (right - left).max(1.0);
    let source_height = (bottom - top).max(1.0);
    let normalized = source_width.max(source_height);
    let strokes = fit_strokes_budget(raw_strokes, normalized, options.budget.max(import::LEAST_BUDGET));
    if strokes.is_empty() {
        return Vec::new();
    }
    let middle_x = f64::midpoint(left, right);
    let middle_y = f64::midpoint(top, bottom);
    let scale = options.scale.clamp(import::SCALE_MIN, import::SCALE_MAX);
    let mirror = if options.mirrored { -1.0 } else { 1.0 };
    let (min_lane, max_lane) = place.lanes();
    let max_field_lanes = f64::from(max_lane - min_lane) - 1.0;

    let mut out = Vec::new();
    if options.flat {
        // Fit artwork width generously (up to `IMPORT_FLAT_LANES * scale`, capped to playfield width),
        // preserving true visual aspect in ticks (`IMPORT_TICKS_PER_LANE` ticks per lane at 4/4).
        let bar_scale = (f64::from(place.length) / import::BAR_TICKS).clamp(import::BAR_SCALE_MIN, import::BAR_SCALE_MAX);
        let ticks_per_lane = IMPORT_TICKS_PER_LANE * bar_scale;
        let target_lanes = (IMPORT_FLAT_LANES * scale).min(max_field_lanes);
        // Keep tall portrait images crisp horizontally while capping vertical height at 1.35x target.
        let lane_scale = (target_lanes / source_width).min((target_lanes * import::FLAT_MOST_HEIGHT) / source_height);
        let tick_scale = lane_scale * ticks_per_lane;
        let half_lanes = source_width * lane_scale * 0.5;
        let anchor_lane = place.lane.clamp(
            f64::from(min_lane) + 0.5 + half_lanes,
            f64::from(max_lane) - 0.5 - half_lanes,
        );
        for s in &strokes {
            let variation = map_crush_variation(s.rgb, art.has_distinct_colors, options.use_colors);
            let contour: Vec<[f64; 2]> = s
                .points
                .iter()
                .map(|&[x, y]| {
                    let l = anchor_lane + mirror * (x - middle_x) * lane_scale;
                    let tick = f64::from(place.tick) + (bottom - y) * tick_scale;
                    [l, tick]
                })
                .collect();
            let vertices = sample_curve_half_lanes(&contour, s.closed, ticks_per_lane, None);
            for path in place.flat_rising_paths(&vertices) {
                out.push(ColoredCrush {
                    points: path,
                    variation,
                });
            }
        }
    } else {
        // 3D upright facing the player: `HEIGHT_PER_LANE = 20.0` matches UMIGURI's 1:1 3D camera.
        let max_lanes = (IMPORT_3D_LANES * scale).min(max_field_lanes);
        let max_height = (IMPORT_3D_HEIGHT * scale).min(f64::from(MAX_AIR_HEIGHT) - import::HEIGHT_MARGINS);
        let lane_scale = (max_lanes / source_width).min((max_height / HEIGHT_PER_LANE) / source_height);
        let height_scale = lane_scale * HEIGHT_PER_LANE;
        let half_lanes = source_width * lane_scale * 0.5;
        let half_height = source_height * height_scale * 0.5;
        let anchor_lane = place.lane.clamp(
            f64::from(min_lane) + 0.5 + half_lanes,
            f64::from(max_lane) - 0.5 - half_lanes,
        );
        let center_height = IMPORT_3D_CENTER_HEIGHT.clamp(
            import::HEIGHT_MARGIN + half_height,
            f64::from(MAX_AIR_HEIGHT) - import::HEIGHT_MARGIN - half_height,
        );

        for s in &strokes {
            let variation = map_crush_variation(s.rgb, art.has_distinct_colors, options.use_colors);
            let contour: Vec<[f64; 2]> = s
                .points
                .iter()
                .map(|&[x, y]| {
                    let l = anchor_lane + mirror * (x - middle_x) * lane_scale;
                    let h = center_height + (middle_y - y) * height_scale;
                    [l, h]
                })
                .collect();
            let quantized = sample_curve_half_lanes(
                &contour,
                s.closed,
                HEIGHT_PER_LANE,
                Some((0, MAX_AIR_HEIGHT)),
            );
            if quantized.len() < 2 {
                continue;
            }
            // Split long 3D strokes into short overlapping chunks anchored at `place.tick` to
            // eliminate Z-skew while keeping every segment strictly rising (`dt = 1`).
            let step = IMPORT_3D_MAX_CHUNK - 1;
            let mut start = 0;
            while start + 1 < quantized.len() {
                let end = (start + step).min(quantized.len() - 1);
                let chunk: Vec<SampledPoint> = quantized[start..=end]
                    .iter()
                    .enumerate()
                    .map(|(k, &(timeline, h))| {
                        place.point_half_lane(timeline, f64::from(h), place.tick + k as i32)
                    })
                    .collect();
                out.push(ColoredCrush {
                    points: chunk,
                    variation,
                });
                start = end;
            }
        }
    }
    out
}

/// The outlines of `mask` lying flat on the playfield (`height = 0`) at `place`, centred on its
/// lane while preserving aspect ratio and strictly rising ticks.
#[cfg(test)]
#[must_use]
pub fn outline_flat(mask: &Mask, place: Place, budget: usize) -> Vec<Vec<SampledPoint>> {
    let outlines: Vec<VectorStroke> = mask
        .contours()
        .into_iter()
        .filter(|ring| perimeter(ring) >= MIN_PERIMETER)
        .map(|ring| VectorStroke {
            points: ring,
            closed: true,
            rgb: None,
        })
        .collect();
    if outlines.is_empty() {
        return Vec::new();
    }
    let art = ImportedArt {
        outlines,
        centerlines: Vec::new(),
        default_style: TraceStyle::Outline,
        has_distinct_colors: false,
    };
    let options = ImportOptions {
        flat: true,
        style: TraceStyle::Outline,
        scale: 1.0,
        mirrored: false,
        use_colors: false,
        budget,
    };
    build_imported(&art, place, options)
        .into_iter()
        .map(|c| c.points)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: Place = Place {
        lane: 8.0,
        tick: 960,
        length: 1920,
        snap: 240,
        width: 1,
        extended: false,
    };

    fn rising(points: &[SampledPoint]) -> bool {
        points.windows(2).all(|pair| pair[0].tick < pair[1].tick)
    }

    #[test]
    fn a_circle_is_closed_and_round_around_the_click() {
        let halves = build(Shape::Circle, PLACE);
        assert_eq!(halves.len(), 2);
        let (right, left) = (&halves[0], &halves[1]);
        assert_eq!(right.len(), HALF_CIRCLE_SEGMENTS + 1);
        assert_eq!(left.len(), HALF_CIRCLE_SEGMENTS + 1);
        assert!(
            rising(right)
                && right[0].tick == 960
                && right[HALF_CIRCLE_SEGMENTS].tick == 960 + HALF_CIRCLE_SEGMENTS as i32
        );
        // Top and bottom meet seamlessly on the centre axis.
        assert_eq!(
            (right[0].x, right[0].width, right[0].height),
            (left[0].x, left[0].width, left[0].height)
        );
        assert_eq!(
            (
                right[HALF_CIRCLE_SEGMENTS].x,
                right[HALF_CIRCLE_SEGMENTS].width,
                right[HALF_CIRCLE_SEGMENTS].height
            ),
            (
                left[HALF_CIRCLE_SEGMENTS].x,
                left[HALF_CIRCLE_SEGMENTS].width,
                left[HALF_CIRCLE_SEGMENTS].height
            )
        );
        let heights = right.iter().map(|p| p.height);
        assert_eq!(
            (heights.clone().min(), heights.max()),
            (Some(20), Some(180))
        );
        let centers: Vec<f64> = halves
            .iter()
            .flatten()
            .map(|p| f64::from(p.x) + f64::from(p.width) * 0.5)
            .collect();
        assert_eq!(centers.iter().copied().reduce(f64::min), Some(4.0));
        assert_eq!(centers.iter().copied().reduce(f64::max), Some(12.0));
    }

    #[test]
    fn a_shape_near_the_edge_moves_onto_the_field() {
        let halves = build(Shape::Circle, Place { lane: 0.5, ..PLACE });
        assert!(
            halves
                .iter()
                .flatten()
                .all(|p| p.x >= 0 && p.x + p.width <= FIELD_LANES)
        );
    }

    #[test]
    fn a_helix_turns_twice_through_the_measure_and_a_spiral_closes() {
        let helix = &build(Shape::Helix, PLACE)[0];
        assert!(rising(helix));
        assert_eq!(
            (helix[0].tick, helix[helix.len() - 1].tick),
            (960, 960 + 1920)
        );
        let tops = helix.iter().filter(|p| p.height == 180).count();
        assert_eq!(tops, 3);
        let spiral = &build(Shape::Spiral, PLACE)[0];
        assert!((spiral[spiral.len() - 1].height - 108).abs() <= 1);
    }

    #[test]
    fn rings_grow_every_snap_step() {
        let rings = build(Shape::Rings, PLACE);
        // 8 rings * 2 symmetric halves = 16 paths.
        assert_eq!(rings.len(), 16);
        assert_eq!(rings[2][0].tick - rings[0][0].tick, 240);
        let top = |ring: &Vec<SampledPoint>| ring[0].height;
        assert_eq!((top(&rings[0]), top(&rings[14])), (120, 180));
    }

    #[test]
    fn symmetric_shapes_have_exact_mirror_symmetry_in_x_height_and_tick() {
        let symmetric_shapes = [
            Shape::Circle,
            Shape::Hexagon,
            Shape::Star,
            Shape::Heart,
            Shape::Diamond,
            Shape::Infinity,
            Shape::Wings,
            Shape::Cross,
            Shape::Arch,
            Shape::Crown,
            Shape::WaveTunnel,
        ];
        for anchor in [7.5, 8.0] {
            let place = Place {
                lane: anchor,
                ..PLACE
            };
            for shape in symmetric_shapes {
                let halves = build(shape, place);
                assert_eq!(halves.len(), 2, "{shape:?} must emit two mirror halves");
                let (right, left) = (&halves[0], &halves[1]);
                assert_eq!(right.len(), left.len());
                for (r, l) in right.iter().zip(left.iter()) {
                    assert_eq!(r.tick, l.tick, "{shape:?} tick mismatch causes Z-skew");
                    assert_eq!(r.height, l.height, "{shape:?} height mismatch");
                    let rc = f64::from(r.x) + f64::from(r.width) * 0.5;
                    let lc = f64::from(l.x) + f64::from(l.width) * 0.5;
                    assert!(
                        ((rc + lc) - 2.0 * anchor).abs() < 1e-6,
                        "{shape:?} asymmetric around {anchor}: left={lc}, right={rc}"
                    );
                }
            }
        }
    }

    #[test]
    fn all_presets_fit_below_hud_ceiling_with_balanced_proportions() {
        for shape in Shape::ALL {
            let paths = build(shape, PLACE);
            assert!(
                !paths.is_empty(),
                "{shape:?} must produce at least one path"
            );
            for path in paths {
                for p in path {
                    assert!(
                        (20..=180).contains(&p.height),
                        "{shape:?} point height {} exceeds safe HUD-below range 20..=180",
                        p.height
                    );
                }
            }
        }
    }

    #[test]
    fn thinning_keeps_corners_and_drops_straight_runs() {
        let line: Vec<[f64; 2]> = (0..=10)
            .map(|i| [f64::from(i), 0.0])
            .chain((1..=10).map(|i| [10.0, f64::from(i)]))
            .collect();
        assert_eq!(thin(&line, 0.1), [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
    }

    #[test]
    fn a_freehand_stroke_is_thinned_to_its_turns() {
        let stroke: Vec<(f64, f64)> = (0..=20)
            .map(|i| (4.0 + f64::from(i) * 0.4, 60.0 + f64::from(i) * 12.0))
            .collect();
        let points = freehand(&stroke, PLACE).unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!((points[0].tick, points[1].tick), (960, 961));
        assert_eq!((points[0].height, points[1].height), (60, 300));
        assert_eq!(freehand(&[(4.0, 60.0)], PLACE), None);
    }

    fn mask(rows: &[&str]) -> Mask {
        let inside = rows
            .iter()
            .flat_map(|row| row.chars().map(|c| c == '#'))
            .collect();
        Mask {
            width: rows[0].len(),
            height: rows.len(),
            inside,
        }
    }

    #[test]
    fn a_square_with_a_hole_has_two_outlines() {
        let ring = mask(&["#####", "#...#", "#...#", "#...#", "#####"]);
        let contours = ring.contours();
        assert_eq!(contours.len(), 2);
        assert!(contours.iter().all(|c| c.first() == c.last()));
        let solid = mask(&["###", "###", "###"]);
        let square = thin_ring(&solid.contours()[0], 0.1);
        assert_eq!(square.len(), 9, "{square:?}");
    }

    #[test]
    fn an_import_fits_its_budget_and_the_field() {
        let disc = |x: i32, y: i32| {
            if (x - 30).pow(2) + (y - 20).pow(2) < 300 {
                '#'
            } else {
                '.'
            }
        };
        let rows: Vec<String> = (0..40)
            .map(|y| (0..60).map(|x| disc(x, y)).collect())
            .collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let crushes = outline_flat(&mask(&rows), PLACE, 12);
        assert!(crushes.len() >= 2);
        assert!(crushes.iter().all(|path| rising(path)));
        assert!(
            crushes
                .iter()
                .flatten()
                .all(|p| (0..=FIELD_LANES - p.width).contains(&p.x) && p.height == 0)
        );
    }

    #[test]
    fn an_svg_file_loads_as_its_opaque_shape() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/air_shapes_load_test.svg");
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect x="5" y="0" width="10" height="10"/></svg>"#;
        std::fs::write(&path, svg).unwrap();
        let loaded = Mask::load(&path);
        std::fs::remove_file(&path).unwrap();
        let mask = loaded.unwrap();
        assert_eq!(
            (mask.width, mask.height),
            (MASK_SIDE as usize, MASK_SIDE as usize / 2)
        );
        assert!(mask.at(MASK_SIDE as i32 / 2, 10) && !mask.at(2, 10));
        let flat = outline_flat(&mask, PLACE, 24);
        assert!(flat.len() >= 2);
        for path in &flat {
            assert!(rising(path));
            for p in path {
                assert_eq!(p.height, 0);
                assert!(p.x >= 0 && p.x + p.width <= FIELD_LANES);
                assert!(p.tick >= PLACE.tick && p.tick <= PLACE.tick + 480 + path.len() as i32);
            }
        }
    }

    #[test]
    fn stroked_svg_extracts_vector_centerline_directly() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">
            <path d="M 10 90 Q 50 10 90 90" fill="none" stroke="#00e5ff" stroke-width="4"/>
        </svg>"##;
        let art = ImportedArt::from_svg_bytes(svg).expect("parse stroked svg");
        assert_eq!(art.default_style, TraceStyle::Centerline);
        assert_eq!(art.centerlines.len(), 1);
        assert!(!art.centerlines[0].closed);
        assert!(
            art.centerlines[0].points.len() >= 4,
            "quadratic curve should be flattened"
        );

        let crushes = build_imported(&art, PLACE, ImportOptions::default());
        assert_ne!(crushes.len(), 0);
        for c in &crushes {
            assert!(rising(&c.points));
            assert!(c.points.iter().all(|p| p.height == 0 && p.width <= 2));
            assert!((1..=15).contains(&c.variation) && c.variation != 9);
        }
    }

    #[test]
    fn thin_filled_line_art_auto_selects_centerline_while_solid_selects_outline() {
        // Thin rectangular frame (like Potrace-outlined ink): even-odd ring with 4px walls on 200x200 canvas.
        let line_art = br##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200">
            <path fill="#000000" fill-rule="evenodd" d="M 20 20 H 180 V 180 H 20 Z M 26 26 H 174 V 174 H 26 Z"/>
        </svg>"##;
        let thin_art = ImportedArt::from_svg_bytes(line_art).expect("parse thin line art");
        assert_eq!(thin_art.default_style, TraceStyle::Centerline);
        assert_eq!(
            thin_art.outlines.len(),
            2,
            "vector outlines preserve outer + inner boundary"
        );
        assert_eq!(
            thin_art.centerlines.len(),
            1,
            "skeleton collapses double walls into one single loop"
        );

        // Solid filled square: high thickness -> Outline mode.
        let solid = br##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200">
            <rect x="20" y="20" width="160" height="160" fill="#000000"/>
        </svg>"##;
        let solid_art = ImportedArt::from_svg_bytes(solid).expect("parse solid silhouette");
        assert_eq!(solid_art.default_style, TraceStyle::Outline);
        assert_eq!(solid_art.outlines.len(), 1);
    }

    #[test]
    fn imported_colors_map_distinct_hues_and_never_emit_invisible_black() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">
            <path d="M 10 10 L 90 10" fill="none" stroke="#ff0000" stroke-width="4"/>
            <path d="M 10 50 L 90 50" fill="none" stroke="#00ff00" stroke-width="4"/>
            <path d="M 10 90 L 90 90" fill="none" stroke="#000000" stroke-width="4"/>
        </svg>"##;
        let art = ImportedArt::from_svg_bytes(svg).expect("parse multi-color svg");
        assert!(art.has_distinct_colors);

        let colored = build_imported(
            &art,
            PLACE,
            ImportOptions {
                use_colors: true,
                ..ImportOptions::default()
            },
        );
        let variables: Vec<u8> = colored.iter().map(|c| c.variation).collect();
        assert!(
            variables.contains(&1),
            "red stroke should map to variation 1 (red): {variables:?}"
        );
        assert!(
            variables.contains(&4),
            "green stroke should map to variation 4 (green): {variables:?}"
        );
        assert!(
            variables.contains(&10),
            "black stroke should map to variation 10 (white): {variables:?}"
        );
        assert!(
            !variables.contains(&9),
            "invisible black variation 9 must never be emitted"
        );

        let uncolored = build_imported(
            &art,
            PLACE,
            ImportOptions {
                use_colors: false,
                ..ImportOptions::default()
            },
        );
        assert!(uncolored.iter().all(|c| c.variation == 0));
    }

    #[test]
    fn imported_3d_upright_stays_below_hud_and_scales_without_width_bloat() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="150">
            <ellipse cx="50" cy="75" rx="40" ry="65" fill="none" stroke="#ffffff" stroke-width="4"/>
        </svg>"##;
        let art = ImportedArt::from_svg_bytes(svg).expect("parse upright svg");
        let options = ImportOptions {
            flat: false,
            style: TraceStyle::Centerline,
            scale: 1.0,
            mirrored: false,
            use_colors: true,
            budget: IMPORT_BUDGET,
        };
        let crushes = build_imported(&art, PLACE, options);
        assert_ne!(crushes.len(), 0);
        for c in &crushes {
            assert!(rising(&c.points));
            assert!(
                c.points.len() <= IMPORT_3D_MAX_CHUNK,
                "3D chunks must stay short to prevent Z-skew"
            );
            for p in &c.points {
                assert!(
                    (10..=190).contains(&p.height),
                    "3D height {} exceeds HUD-safe ceiling",
                    p.height
                );
                assert!(
                    p.width <= 2,
                    "half-lane width parity must stay 1 or 2, got {}",
                    p.width
                );
                assert!(p.x >= 0 && p.x + p.width <= FIELD_LANES);
            }
        }

        // Scaling up + mirroring re-samples continuously without bloating point widths.
        let scaled = build_imported(
            &art,
            PLACE,
            ImportOptions {
                scale: 1.5,
                mirrored: true,
                ..options
            },
        );
        assert_ne!(scaled.len(), 0);
        assert!(
            scaled
                .iter()
                .flat_map(|c| &c.points)
                .all(|p| p.width <= 2 && (0..=MAX_AIR_HEIGHT).contains(&p.height))
        );
    }

    #[test]
    fn curve_sampling_preserves_smooth_arcs_and_small_fingers() {
        // Semicircle spanning 6 lanes (12 half-lane crossings): must keep every curved step.
        let arc: Vec<[f64; 2]> = (0..=48)
            .map(|i| {
                let a = PI * f64::from(i) / 48.0;
                [
                    8.0 - 3.0 * a.cos(),
                    960.0 + 3.0 * a.sin() * IMPORT_TICKS_PER_LANE,
                ]
            })
            .collect();
        let sampled = sample_curve_half_lanes(&arc, false, IMPORT_TICKS_PER_LANE, None);
        assert!(
            sampled.len() >= 9,
            "smooth 6-lane arc should keep half-lane curve crossings, got {}",
            sampled.len()
        );
        let unique_half_lanes: std::collections::HashSet<i32> = sampled.iter().map(|&(half_lane, _)| half_lane).collect();
        assert!(
            unique_half_lanes.len() >= 9,
            "arc should visit distinct half-lane columns, got {}",
            unique_half_lanes.len()
        );
        // Every sampled vertex must lie within 0.05 lanes of the exact radius-3 circle.
        for &(half_lane, tick) in &sampled {
            let delta_x = f64::from(half_lane) * 0.5 - 8.0;
            let delta_y = (f64::from(tick) - 960.0) / IMPORT_TICKS_PER_LANE;
            assert!(
                (delta_x.hypot(delta_y) - 3.0).abs() < 0.06,
                "vertex ({half_lane}, {tick}) drifted from true arc"
            );
        }

        // Narrow 3-finger wave within 1.5 lanes must preserve all 3 local Y minima (fingertips).
        let fingers: Vec<[f64; 2]> = vec![
            [6.0, 1100.0],
            [6.1, 1020.0], // tip 1
            [6.35, 1055.0],
            [6.6, 1015.0], // tip 2
            [6.85, 1055.0],
            [7.1, 1025.0], // tip 3
            [7.3, 1100.0],
        ];
        let q = sample_curve_half_lanes(&fingers, false, IMPORT_TICKS_PER_LANE, None);
        let y_minima = q
            .windows(3)
            .filter(|w| w[1].1 < w[0].1 && w[1].1 < w[2].1)
            .count();
        assert_eq!(
            y_minima, 3,
            "all three fingertips must survive quantization: {q:?}"
        );
    }

    #[test]
    fn skeleton_contracts_junction_clusters_and_drops_specks() {
        // 160x160 T-junction with 6px thick strokes plus a tiny 2x2 isolated speck.
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160">
            <path fill="#000000" d="M 20 77 H 140 V 83 H 20 Z M 77 80 H 83 V 145 H 77 Z M 30 30 H 32 V 32 H 30 Z"/>
        </svg>"##;
        let art = ImportedArt::from_svg_bytes(svg).expect("parse T-junction svg");
        assert_eq!(art.default_style, TraceStyle::Centerline);
        // Horizontal bar merges cleanly across the T-junction, plus vertical stem -> 2 strokes, no speck or micro-loop.
        assert_eq!(
            art.centerlines.len(),
            2,
            "expected 2 clean strokes without micro-loops or specks, got {:?}",
            art.centerlines.len()
        );
    }

    #[test]
    fn flat_outlines_lie_on_playfield_with_rising_ticks_and_symmetry() {
        for shape in Shape::ALL {
            let paths = build_flat(shape, PLACE);
            assert!(!paths.is_empty(), "flat {shape:?} must emit paths");
            let is_static_2d = !matches!(
                shape,
                Shape::Helix | Shape::Spiral | Shape::Rings | Shape::WaveTunnel
            );
            for path in &paths {
                assert!(path.len() >= 2, "flat {shape:?} path must have >= 2 points");
                assert!(rising(path), "flat {shape:?} ticks must strictly rise");
                for p in path {
                    assert_eq!(p.height, 0, "flat {shape:?} must have height == 0");
                    assert!(p.x >= 0 && p.x + p.width <= FIELD_LANES);
                    if is_static_2d {
                        assert!(
                            p.tick <= PLACE.tick + 240,
                            "flat {shape:?} tick {} exceeds compact 3D-proportioned (240-tick) span",
                            p.tick
                        );
                    }
                }
            }
        }
        // Symmetric flat outlines preserve exact mirror symmetry in X and tick.
        for anchor in [7.5, 8.0] {
            let place = Place {
                lane: anchor,
                ..PLACE
            };
            for shape in [
                Shape::Circle,
                Shape::Hexagon,
                Shape::Star,
                Shape::Heart,
                Shape::Diamond,
                Shape::Infinity,
                Shape::Wings,
                Shape::Cross,
                Shape::Arch,
                Shape::Crown,
                Shape::WaveTunnel,
            ] {
                let paths = build_flat(shape, place);
                assert_eq!(
                    paths.len() % 2,
                    0,
                    "flat {shape:?} must emit paired mirror halves"
                );
                let half = paths.len() / 2;
                for (r_path, l_path) in paths[..half].iter().zip(&paths[half..]) {
                    assert_eq!(r_path.len(), l_path.len());
                    for (r, l) in r_path.iter().zip(l_path.iter()) {
                        assert_eq!(r.tick, l.tick, "flat {shape:?} tick mismatch");
                        assert_eq!(r.height, 0);
                        assert_eq!(l.height, 0);
                        let rc = f64::from(r.x) + f64::from(r.width) * 0.5;
                        let lc = f64::from(l.x) + f64::from(l.width) * 0.5;
                        assert!(
                            ((rc + lc) - 2.0 * anchor).abs() < 1e-6,
                            "flat {shape:?} asymmetric around {anchor}: left={lc}, right={rc}"
                        );
                    }
                }
            }
        }
    }
}
