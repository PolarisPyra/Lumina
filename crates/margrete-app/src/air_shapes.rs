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

use margrete_model::{FIELD_LANES, MAX_AIR_HEIGHT};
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
/// Most points an imported outline takes.
pub const IMPORT_BUDGET: usize = 128;
/// Longest side, in pixels, an image is traced at.
const MASK_SIDE: u32 = 128;
/// Shortest outline traced, in pixels around; shorter ones are specks.
const MIN_PERIMETER: f64 = 6.0;
/// Thinning tolerances tried for an import, in pixels: from the first, doubled up to the last.
const IMPORT_TOLERANCE: (f64, f64) = (0.5, 16.0);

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
        if self.extended { (-FIELD_LANES, 2 * FIELD_LANES) } else { (0, FIELD_LANES) }
    }

    /// A point centred on `lane` at `height`, kept on the field.
    fn point(&self, (lane, height): (f64, f64), tick: i32) -> SampledPoint {
        let (min, max) = self.lanes();
        let x = ((lane - f64::from(self.width) * 0.5).round() as i32).clamp(min, max - self.width);
        SampledPoint { x, width: self.width, tick, height: (height.round() as i32).clamp(0, MAX_AIR_HEIGHT), step: false }
    }

    /// `points` `(lane, height)` from `tick`, a tick apart.
    fn flat(&self, points: &[(f64, f64)], tick: i32) -> Vec<SampledPoint> {
        points.iter().zip(tick..).map(|(&at, tick)| self.point(at, tick)).collect()
    }

    /// Where the point `[x, y]` of a shape of radius 1, scaled by `scale`, lies.
    fn unit(&self, [x, y]: [f64; 2], scale: f64) -> (f64, f64) {
        (self.lane + x * RADIUS * scale, CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE * scale)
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
        SampledPoint { x, width, tick, height: (height.round() as i32).clamp(0, MAX_AIR_HEIGHT), step: false }
    }

    /// Emits two mirror-symmetric AIR-CRUSH halves (right half and left half) from `right_half`
    /// (`[dx, y]` with `dx >= 0`), giving matching left/right points identical ticks and exact
    /// half-lane symmetry around the snapped anchor centre (zero Z-skew and zero quantization drift).
    fn symmetric(&self, right_half: &[[f64; 2]], scale: f64, tick: i32) -> [Vec<SampledPoint>; 2] {
        let anchor_twice = (self.lane * 2.0).round() as i32;
        let mut right = Vec::with_capacity(right_half.len());
        let mut left = Vec::with_capacity(right_half.len());
        for (i, &[dx, y]) in right_half.iter().enumerate() {
            let t = tick + i as i32;
            let qdx = (dx * RADIUS * scale * 2.0).round() as i32;
            let height = CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE * scale;
            right.push(self.point_half_lane(anchor_twice + qdx, height, t));
            left.push(self.point_half_lane(anchor_twice - qdx, height, t));
        }
        [right, left]
    }

    /// Splits a sequence of `(twice_lane, tick)` vertices into strictly-rising-tick polylines at
    /// `height = 0`, reversing any downward-tick runs so every emitted AIR-CRUSH stays valid in
    /// Margrete and UMIGURI while preserving the exact 2D playfield outline.
    fn flat_rising_paths(&self, verts: &[(i32, i32)]) -> Vec<Vec<SampledPoint>> {
        if verts.len() < 2 {
            return Vec::new();
        }
        let mut paths = Vec::new();
        let mut i = 0;
        while i + 1 < verts.len() {
            let rising_run = verts[i + 1].1 >= verts[i].1;
            let start = i;
            i += 1;
            while i + 1 < verts.len() && (verts[i + 1].1 >= verts[i].1) == rising_run {
                i += 1;
            }
            let slice = &verts[start..=i];
            let mut raw: Vec<(i32, i32)> = if rising_run {
                slice.to_vec()
            } else {
                slice.iter().rev().copied().collect()
            };
            // Ensure strictly rising ticks when consecutive vertices land on the same tick.
            for k in 1..raw.len() {
                if raw[k].1 <= raw[k - 1].1 {
                    raw[k].1 = raw[k - 1].1 + 1;
                }
            }
            paths.push(raw.into_iter().map(|(tl, t)| self.point_half_lane(tl, 0.0, t)).collect());
        }
        paths
    }

    /// Emits mirror-symmetric flat playfield outline halves (`height = 0`) from `right_half`
    /// (`[dx, y]` with `dx >= 0`, `y ∈ [-1, 1]`), mapping `y` across `tick_span` ticks.
    fn symmetric_flat(&self, right_half: &[[f64; 2]], tick_span: i32) -> Vec<Vec<SampledPoint>> {
        let anchor_twice = (self.lane * 2.0).round() as i32;
        let span = f64::from(tick_span.max(2));
        let mut right_verts = Vec::with_capacity(right_half.len());
        let mut left_verts = Vec::with_capacity(right_half.len());
        for &[dx, y] in right_half.iter().rev() {
            let qdx = (dx * FLAT_RADIUS * 2.0).round() as i32;
            let tick = self.tick + (f64::midpoint(y, 1.0) * span).round() as i32;
            right_verts.push((anchor_twice + qdx, tick));
            left_verts.push((anchor_twice - qdx, tick));
        }
        let mut out = self.flat_rising_paths(&right_verts);
        out.extend(self.flat_rising_paths(&left_verts));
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
    (0..=5)
        .map(|i| {
            let r = if i % 2 == 0 { 1.0 } else { 0.4 };
            let angle = PI * 0.5 - PI * f64::from(i) / 5.0;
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
    (0..=12)
        .map(|i| {
            let t = -PI * 0.5 + PI * f64::from(i) / 12.0;
            let (sin, cos) = t.sin_cos();
            let denom = 1.0 + sin * sin;
            [(cos / denom).max(0.0), 1.4 * sin * cos / denom]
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
    (0..=8)
        .map(|i| {
            let angle = PI * 0.5 * (1.0 - f64::from(i) / 8.0);
            let (sin, cos) = angle.sin_cos();
            [cos.max(0.0), -0.5 + 1.5 * sin]
        })
        .collect()
}

/// Right half of a 3-peak crown emblem (`h = 40..176`).
const RIGHT_CROWN: [[f64; 2]; 5] = [[0.00, 0.95], [0.32, 0.10], [0.85, 0.70], [0.95, -0.75], [0.00, -0.75]];

/// Asymmetric thunderbolt accent (`h = 20..180`).
const LIGHTNING: [[f64; 2]; 4] = [[0.35, 1.00], [-0.45, 0.15], [0.15, 0.10], [-0.35, -1.00]];

/// Builds `shape` either standing in 3D (`flat == false`) or lying flat on the playfield at
/// `height = 0` (`flat == true`).
#[must_use]
pub fn build_with_mode(shape: Shape, place: Place, flat: bool) -> Vec<Vec<SampledPoint>> {
    if flat { build_flat(shape, place) } else { build(shape, place) }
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
    place.lane = place.lane.clamp(f64::from(min) + FLAT_RADIUS, f64::from(max) - FLAT_RADIUS);
    let flat_span = (place.length / 8).clamp(144, 240);
    match shape {
        Shape::Circle => place.symmetric_flat(&right_semicircle(HALF_CIRCLE_SEGMENTS), flat_span),
        Shape::Hexagon => place.symmetric_flat(&right_semicircle(3), flat_span),
        Shape::Star => place.symmetric_flat(&right_star(), flat_span),
        Shape::Heart => place.symmetric_flat(&RIGHT_HEART, flat_span),
        Shape::Diamond => place.symmetric_flat(&RIGHT_DIAMOND, flat_span),
        Shape::Infinity => place.symmetric_flat(&right_infinity(), flat_span),
        Shape::Wings => place.symmetric_flat(&RIGHT_WINGS, flat_span),
        Shape::Arch => place.symmetric_flat(&right_arch(), flat_span),
        Shape::Crown => place.symmetric_flat(&RIGHT_CROWN, flat_span),
        Shape::Cross => {
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let qdx = (FLAT_RADIUS * 2.0).round() as i32;
            let end = place.tick + flat_span;
            vec![
                vec![
                    place.point_half_lane(anchor_twice - qdx, 0.0, place.tick),
                    place.point_half_lane(anchor_twice + qdx, 0.0, end),
                ],
                vec![
                    place.point_half_lane(anchor_twice + qdx, 0.0, place.tick),
                    place.point_half_lane(anchor_twice - qdx, 0.0, end),
                ],
            ]
        }
        Shape::Lightning => {
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let span = f64::from(flat_span);
            let verts: Vec<(i32, i32)> = LIGHTNING
                .iter()
                .rev()
                .map(|&[dx, y]| {
                    let qdx = (dx * FLAT_RADIUS * 2.0).round() as i32;
                    let tick = place.tick + (f64::midpoint(y, 1.0) * span).round() as i32;
                    (anchor_twice + qdx, tick)
                })
                .collect();
            place.flat_rising_paths(&verts)
        }
        Shape::Rings => {
            let step = place.snap.max(place.length / MAX_RINGS).max(1);
            let count = (place.length / step).max(1);
            let semi = right_semicircle(RING_HALF_SEGMENTS);
            let ring_span = (step / 2).clamp(16, flat_span / 2);
            (0..count)
                .flat_map(|k| {
                    let scale = 0.25 + 0.75 * f64::from(k) / f64::from((count - 1).max(1));
                    let scaled: Vec<[f64; 2]> = semi.iter().map(|&[dx, y]| [dx * scale, y * scale]).collect();
                    let sub = Place { tick: place.tick + k * step, ..place };
                    sub.symmetric_flat(&scaled, ring_span)
                })
                .collect()
        }
        Shape::Helix | Shape::Spiral | Shape::WaveTunnel => build(shape, place)
            .into_iter()
            .map(|path| path.into_iter().map(|p| SampledPoint { height: 0, ..p }).collect())
            .collect(),
    }
}

/// The AIR-CRUSHes of `shape` at `place`, each as its points in tick order.
#[must_use]
pub fn build(shape: Shape, place: Place) -> Vec<Vec<SampledPoint>> {
    let mut place = Place { width: place.width.clamp(1, FIELD_LANES), snap: place.snap.clamp(1, place.length.max(1)), ..place };
    let (min, max) = place.lanes();
    place.lane = place.lane.clamp(f64::from(min) + RADIUS, f64::from(max) - RADIUS);
    match shape {
        Shape::Circle => place.symmetric(&right_semicircle(HALF_CIRCLE_SEGMENTS), 1.0, place.tick).into(),
        Shape::Hexagon => place.symmetric(&right_semicircle(3), 1.0, place.tick).into(),
        Shape::Star => place.symmetric(&right_star(), 1.0, place.tick).into(),
        Shape::Heart => place.symmetric(&RIGHT_HEART, 1.0, place.tick).into(),
        Shape::Diamond => place.symmetric(&RIGHT_DIAMOND, 1.0, place.tick).into(),
        Shape::Infinity => place.symmetric(&right_infinity(), 1.0, place.tick).into(),
        Shape::Wings => place.symmetric(&RIGHT_WINGS, 1.0, place.tick).into(),
        Shape::Cross => {
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let qdx = (RADIUS * 2.0).round() as i32;
            let h_lo = CENTER_HEIGHT - RADIUS * HEIGHT_PER_LANE;
            let h_hi = CENTER_HEIGHT + RADIUS * HEIGHT_PER_LANE;
            vec![
                vec![
                    place.point_half_lane(anchor_twice - qdx, h_lo, place.tick),
                    place.point_half_lane(anchor_twice + qdx, h_hi, place.tick + 1),
                ],
                vec![
                    place.point_half_lane(anchor_twice + qdx, h_lo, place.tick),
                    place.point_half_lane(anchor_twice - qdx, h_hi, place.tick + 1),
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
                    .map(|(i, &[dx, y])| {
                        let qdx = (dx * RADIUS * 2.0).round() as i32;
                        let height = CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE;
                        place.point_half_lane(anchor_twice + qdx, height, place.tick + i as i32)
                    })
                    .collect(),
            ]
        }
        Shape::Helix => vec![place.around(|_| 1.0)],
        Shape::Spiral => vec![place.around(|done| 1.0 - 0.9 * done)],
        Shape::Rings => {
            let step = place.snap.max(place.length / MAX_RINGS).max(1);
            let count = (place.length / step).max(1);
            let semi = right_semicircle(RING_HALF_SEGMENTS);
            (0..count)
                .flat_map(|k| {
                    let scale = 0.25 + 0.75 * f64::from(k) / f64::from((count - 1).max(1));
                    place.symmetric(&semi, scale, place.tick + k * step)
                })
                .collect()
        }
        Shape::WaveTunnel => {
            let count = 32;
            let anchor_twice = (place.lane * 2.0).round() as i32;
            let mut right = Vec::with_capacity(count + 1);
            let mut left = Vec::with_capacity(count + 1);
            let mut last = place.tick - 1;
            for i in 0..=count {
                let done = i as f64 / count as f64;
                last = (place.tick + (done * f64::from(place.length)).round() as i32).max(last + 1);
                let dx = 0.25 + 0.75 * (PI * 2.0 * done).sin().abs();
                let y = 0.75 * (TAU * 2.0 * done).sin();
                let qdx = (dx * RADIUS * 2.0).round() as i32;
                let height = CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE;
                right.push(place.point_half_lane(anchor_twice + qdx, height, last));
                left.push(place.point_half_lane(anchor_twice - qdx, height, last));
            }
            vec![right, left]
        }
    }
}

/// A freehand stroke `(lane, height)` drawn in the Front View as an AIR-CRUSH at `place`, or
/// `None` when it thins to a single point.
#[must_use]
pub fn freehand(stroke: &[(f64, f64)], place: Place) -> Option<Vec<SampledPoint>> {
    let place = Place { width: place.width.clamp(1, FIELD_LANES), ..place };
    let squared: Vec<[f64; 2]> = stroke.iter().map(|&(lane, height)| [lane, height / HEIGHT_PER_LANE]).collect();
    let thinned = thin(&squared, FREEHAND_TOLERANCE);
    let points: Vec<(f64, f64)> = thinned.iter().map(|&[lane, h]| (lane, h * HEIGHT_PER_LANE)).collect();
    let points = place.flat(&points, place.tick);
    points.iter().any(|p| (p.x, p.height) != (points[0].x, points[0].height)).then_some(points)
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
        let far = (from + 1..to).map(|i| (i, distance(points[i], points[from], points[to]))).max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, d)) = far
            && d > tolerance
        {
            keep[i] = true;
            spans.extend([(from, i), (i, to)]);
        }
    }
    points.iter().zip(keep).filter_map(|(&p, kept)| kept.then_some(p)).collect()
}

/// Distance of `p` from the segment `a`–`b`.
fn distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length).clamp(0.0, 1.0) };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

/// The closed polyline `ring` (last point equal to the first) thinned with [`thin`], split at
/// the point farthest from its start so both halves keep their shape.
fn thin_ring(ring: &[[f64; 2]], tolerance: f64) -> Vec<[f64; 2]> {
    let open = &ring[..ring.len() - 1];
    let start = open[0];
    let Some(far) = (1..open.len()).max_by(|&a, &b| {
        let d = |i: usize| (open[i][0] - start[0]).hypot(open[i][1] - start[1]);
        d(a).total_cmp(&d(b))
    }) else {
        return ring.to_vec();
    };
    let mut thinned = thin(&open[..=far], tolerance);
    let back: Vec<[f64; 2]> = open[far..].iter().copied().chain([start]).collect();
    thinned.extend_from_slice(&thin(&back, tolerance)[1..]);
    thinned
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
    /// where it is dark.
    ///
    /// # Errors
    ///
    /// Returns a message when the file cannot be read or decoded.
    pub fn load(path: &Path) -> Result<Self, String> {
        let svg = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
        let rgba = if svg {
            let data = std::fs::read(path).map_err(|error| error.to_string())?;
            let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).map_err(|error| error.to_string())?;
            let size = tree.size();
            let scale = MASK_SIDE as f32 / size.width().max(size.height());
            let (width, height) = ((size.width() * scale).ceil() as u32, (size.height() * scale).ceil() as u32);
            let mut pixmap = tiny_skia::Pixmap::new(width.max(1), height.max(1)).ok_or("the SVG has no size")?;
            resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
            image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take()).ok_or("the SVG could not be drawn")?
        } else {
            let image = image::open(path).map_err(|error| error.to_string())?;
            image.thumbnail(MASK_SIDE, MASK_SIDE).to_rgba8()
        };
        let transparent = rgba.pixels().any(|pixel| pixel[3] < 128);
        let alpha_cutoff = if svg { 32 } else { 128 };
        let inside = rgba
            .pixels()
            .map(|&image::Rgba([r, g, b, a])| {
                if transparent { a >= alpha_cutoff } else { 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b) < 128.0 }
            })
            .collect();
        Ok(Self { width: rgba.width() as usize, height: rgba.height() as usize, inside })
    }

    fn at(&self, x: i32, y: i32) -> bool {
        (0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y) && self.inside[y as usize * self.width + x as usize]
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
                let (top, right, bottom, left) = ((2 * x + 1, 2 * y), (2 * x + 2, 2 * y + 1), (2 * x + 1, 2 * y + 2), (2 * x, 2 * y + 1));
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
                let Some(&next) = ends[&at].iter().find(|&&index| !used[index]) else { break };
                used[next] = true;
                at = if segments[next][0] == at { segments[next][1] } else { segments[next][0] };
                ring.push(at);
            }
            rings.push(ring.into_iter().map(|(x, y)| [f64::from(x) * 0.5, f64::from(y) * 0.5]).collect());
        }
        rings
    }
}

/// Length around the closed polyline `ring`.
fn perimeter(ring: &[[f64; 2]]) -> f64 {
    ring.windows(2).map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1])).sum()
}

/// The outlines of `mask`, longest first, thinned until they take at most `budget` points; at
/// the coarsest tolerance the shortest that do not fit are left out.
fn fit_budget(mask: &Mask, budget: usize) -> Vec<Vec<[f64; 2]>> {
    let mut rings: Vec<Vec<[f64; 2]>> = mask.contours().into_iter().filter(|ring| perimeter(ring) >= MIN_PERIMETER).collect();
    rings.sort_by(|a, b| perimeter(b).total_cmp(&perimeter(a)));
    let mut tolerance = IMPORT_TOLERANCE.0;
    loop {
        let thinned: Vec<Vec<[f64; 2]>> = rings.iter().map(|ring| thin_ring(ring, tolerance)).filter(|ring| ring.len() >= 4).collect();
        if thinned.iter().map(Vec::len).sum::<usize>() <= budget || tolerance >= IMPORT_TOLERANCE.1 {
            let mut total = 0;
            return thinned
                .into_iter()
                .take_while(|ring| {
                    total += ring.len();
                    total <= budget
                })
                .collect();
        }
        tolerance *= 2.0;
    }
}

/// The outlines of `mask` lying flat on the playfield (`height = 0`) at `place`, centred on its
/// lane and fitting within a compact 1-beat tick span (`(place.length / 4).clamp(240, 480)`)
/// while preserving aspect ratio and strictly rising ticks.
#[must_use]
pub fn outline_flat(mask: &Mask, place: Place, budget: usize) -> Vec<Vec<SampledPoint>> {
    let place = Place {
        width: place.width.clamp(1, FIELD_LANES),
        length: place.length.max(2),
        ..place
    };
    let rings = fit_budget(mask, budget);
    if rings.is_empty() {
        return Vec::new();
    }
    let all = rings.iter().flatten();
    let (left, right) = all.clone().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, r), p| (l.min(p[0]), r.max(p[0])));
    let (top, bottom) = all.fold((f64::INFINITY, f64::NEG_INFINITY), |(t, b), p| (t.min(p[1]), b.max(p[1])));
    let src_w = (right - left).max(1.0);
    let src_h = (bottom - top).max(1.0);
    let max_lanes = 2.0 * FLAT_RADIUS;
    let flat_span = f64::from((place.length / 8).clamp(144, 240));
    // Match 1:1 visual aspect between `2 * RADIUS` lanes across and `flat_span` ticks along.
    let norm = src_w.max(src_h);
    let lane_scale = max_lanes / norm;
    let tick_scale = flat_span / norm;
    let half_lanes = src_w * lane_scale * 0.5;
    let (min, max) = place.lanes();
    let lane = place.lane.clamp(f64::from(min) + half_lanes, f64::from(max) - half_lanes);
    let middle_x = f64::midpoint(left, right);
    let mut out = Vec::new();
    for ring in &rings {
        let verts: Vec<(i32, i32)> = ring
            .iter()
            .map(|p| {
                let l = lane + (p[0] - middle_x) * lane_scale;
                let tl = (l * 2.0).round() as i32;
                // Image y increases downward; timeline tick increases upward (top of image = highest tick).
                let tick = place.tick + ((bottom - p[1]) * tick_scale).round() as i32;
                (tl, tick)
            })
            .collect();
        out.extend(place.flat_rising_paths(&verts));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: Place = Place { lane: 8.0, tick: 960, length: 1920, snap: 240, width: 1, extended: false };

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
        assert!(rising(right) && right[0].tick == 960 && right[HALF_CIRCLE_SEGMENTS].tick == 960 + HALF_CIRCLE_SEGMENTS as i32);
        // Top and bottom meet seamlessly on the centre axis.
        assert_eq!((right[0].x, right[0].width, right[0].height), (left[0].x, left[0].width, left[0].height));
        assert_eq!(
            (right[HALF_CIRCLE_SEGMENTS].x, right[HALF_CIRCLE_SEGMENTS].width, right[HALF_CIRCLE_SEGMENTS].height),
            (left[HALF_CIRCLE_SEGMENTS].x, left[HALF_CIRCLE_SEGMENTS].width, left[HALF_CIRCLE_SEGMENTS].height)
        );
        let heights = right.iter().map(|p| p.height);
        assert_eq!((heights.clone().min(), heights.max()), (Some(20), Some(180)));
        let centers: Vec<f64> = halves.iter().flatten().map(|p| f64::from(p.x) + f64::from(p.width) * 0.5).collect();
        assert_eq!(centers.iter().copied().reduce(f64::min), Some(4.0));
        assert_eq!(centers.iter().copied().reduce(f64::max), Some(12.0));
    }

    #[test]
    fn a_shape_near_the_edge_moves_onto_the_field() {
        let halves = build(Shape::Circle, Place { lane: 0.5, ..PLACE });
        assert!(halves.iter().flatten().all(|p| p.x >= 0 && p.x + p.width <= FIELD_LANES));
    }

    #[test]
    fn a_helix_turns_twice_through_the_measure_and_a_spiral_closes() {
        let helix = &build(Shape::Helix, PLACE)[0];
        assert!(rising(helix));
        assert_eq!((helix[0].tick, helix[helix.len() - 1].tick), (960, 960 + 1920));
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
            let place = Place { lane: anchor, ..PLACE };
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
            assert!(!paths.is_empty(), "{shape:?} must produce at least one path");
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
        let line: Vec<[f64; 2]> = (0..=10).map(|i| [f64::from(i), 0.0]).chain((1..=10).map(|i| [10.0, f64::from(i)])).collect();
        assert_eq!(thin(&line, 0.1), [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
    }

    #[test]
    fn a_freehand_stroke_is_thinned_to_its_turns() {
        let stroke: Vec<(f64, f64)> = (0..=20).map(|i| (4.0 + f64::from(i) * 0.4, 60.0 + f64::from(i) * 12.0)).collect();
        let points = freehand(&stroke, PLACE).unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!((points[0].tick, points[1].tick), (960, 961));
        assert_eq!((points[0].height, points[1].height), (60, 300));
        assert_eq!(freehand(&[(4.0, 60.0)], PLACE), None);
    }

    fn mask(rows: &[&str]) -> Mask {
        let inside = rows.iter().flat_map(|row| row.chars().map(|c| c == '#')).collect();
        Mask { width: rows[0].len(), height: rows.len(), inside }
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
        let disc = |x: i32, y: i32| if (x - 30).pow(2) + (y - 20).pow(2) < 300 { '#' } else { '.' };
        let rows: Vec<String> = (0..40).map(|y| (0..60).map(|x| disc(x, y)).collect()).collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let crushes = outline_flat(&mask(&rows), PLACE, 12);
        assert!(crushes.len() >= 2);
        assert!(crushes.iter().all(|path| rising(path)));
        assert!(crushes.iter().flatten().all(|p| (0..=FIELD_LANES - p.width).contains(&p.x) && p.height == 0));
    }

    #[test]
    fn an_svg_file_loads_as_its_opaque_shape() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/air_shapes_load_test.svg");
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect x="5" y="0" width="10" height="10"/></svg>"#;
        std::fs::write(&path, svg).unwrap();
        let loaded = Mask::load(&path);
        std::fs::remove_file(&path).unwrap();
        let mask = loaded.unwrap();
        assert_eq!((mask.width, mask.height), (MASK_SIDE as usize, MASK_SIDE as usize / 2));
        assert!(mask.at(MASK_SIDE as i32 / 2, 10) && !mask.at(2, 10));
        let flat = outline_flat(&mask, PLACE, 24);
        assert!(flat.len() >= 2);
        for path in &flat {
            assert!(rising(path));
            for p in path {
                assert_eq!(p.height, 0);
                assert!(p.x >= 0 && p.x + p.width <= FIELD_LANES);
                assert!(p.tick >= PLACE.tick && p.tick <= PLACE.tick + 240 + path.len() as i32);
            }
        }
    }

    #[test]
    fn flat_outlines_lie_on_playfield_with_rising_ticks_and_symmetry() {
        for shape in Shape::ALL {
            let paths = build_flat(shape, PLACE);
            assert!(!paths.is_empty(), "flat {shape:?} must emit paths");
            let is_static_2d = !matches!(shape, Shape::Helix | Shape::Spiral | Shape::Rings | Shape::WaveTunnel);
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
            let place = Place { lane: anchor, ..PLACE };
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
                assert_eq!(paths.len() % 2, 0, "flat {shape:?} must emit paired mirror halves");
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
