//! The sampled outline of a SLIDE, AIR-SLIDE or AIR-CRUSH.
//!
//! Margrete caches this outline on each long-note begin (`FUN_140048f50`) and the `.ugc` writer
//! emits it instead of the raw points: curve controls disappear and the curve between them is
//! replaced by points where both edges cross a lane boundary. The port reproduces the cache
//! bit for bit, including its single- and double-precision steps, so exported files match.

// Rust guideline compliant 2026-10-09

use crate::model::note::{LongAttribute, Note, NoteKind};
use crate::model::time::Tick;

/// Lanes per unit of the cached coordinates; the cache stores lanes divided by 16.
const LANE_SCALE: f32 = 16.0;

/// Number of curve samples per segment (`0x400`).
const SAMPLES: i32 = 1024;

/// How close both edges must be to a lane boundary for a sample to become a point (`DAT_140398630`).
const SNAP_TOLERANCE: f64 = 0.05;

/// Divisor applied to the height before comparing points (`DAT_140398758`).
const HEIGHT_STEP: f32 = 5.0;

/// Points closer than this to an equal predecessor are dropped (`0xf0`, half a beat).
const MIN_GAP: i32 = 240;
/// First whole number above the `i32` range; its negative is `i32::MIN`.
const I32_RANGE_END: f64 = 2_147_483_648.0;

/// Control points a curve can have before it needs a heap allocation.
const STACK_POINTS: usize = 16;

/// Left and right edge of the field, in lanes.
const FIELD_EDGES: (f64, f64) = (0.0, 16.0);

/// Left and right edge of the extended field, in lanes.
const EXTENDED_FIELD_EDGES: (f64, f64) = (-16.0, 32.0);

/// One point of a cached outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathPoint {
    /// Position of the point.
    pub tick: Tick,
    /// Left edge in units of 16 lanes.
    pub left: f32,
    /// Right edge in units of 16 lanes.
    pub right: f32,
    /// AIR height in units of 16.
    pub height: f32,
    /// Whether the source point was a step or an end, as opposed to a control or a sample.
    pub step: bool,
    /// Scroll-speed timeline of the point.
    pub timeline: i32,
}

impl PathPoint {
    #[expect(clippy::cast_precision_loss, reason = "Margrete converts lanes to single precision")]
    fn from_note(note: &Note, step: bool) -> Self {
        let scale = 1.0 / LANE_SCALE;
        Self {
            tick: note.tick,
            left: note.x as f32 * scale,
            right: (note.x + note.width) as f32 * scale,
            height: note.height as f32 * scale,
            step,
            timeline: note.timeline,
        }
    }

    /// The left edge in lanes, rounded as Margrete does.
    #[must_use]
    pub fn left_lane(&self) -> i32 {
        (self.left * LANE_SCALE).round() as i32
    }

    /// The right edge in lanes, rounded as Margrete does.
    #[must_use]
    pub fn right_lane(&self) -> i32 {
        (self.right * LANE_SCALE).round() as i32
    }

    /// The comparison key of the thinning passes: rounded edges and height in steps of 5.
    fn key(&self) -> (i32, i32, i32) {
        (self.left_lane(), self.right_lane(), (self.height * LANE_SCALE / HEIGHT_STEP).round() as i32)
    }
}

/// Converts like `cvttsd2si`: truncates, and gives `i32::MIN` for NaN or out-of-range values.
fn truncate(value: f64) -> i32 {
    if value.is_nan() || value >= I32_RANGE_END || value < -I32_RANGE_END { i32::MIN } else { value as i32 }
}

/// A Bezier curve over `(value, t)` pairs, evaluated by De Casteljau as `FUN_140008fe0` does.
///
/// Uses a fixed stack buffer for up to 16 control points (covering all practical curves without
/// heap allocation) and reuses `scratch` for larger control lists.
fn bezier(points: &[(f64, f64)], u: f64, scratch: &mut Vec<(f64, f64)>) -> (f64, f64) {
    let length = points.len();
    let one_minus_u = 1.0 - u;
    if length <= STACK_POINTS {
        let mut buffer = [(0.0_f64, 0.0_f64); STACK_POINTS];
        buffer[..length].copy_from_slice(points);
        for n in (1..length).rev() {
            for j in 0..n {
                buffer[j] = (u * buffer[j + 1].0 + one_minus_u * buffer[j].0, u * buffer[j + 1].1 + one_minus_u * buffer[j].1);
            }
        }
        buffer[0]
    } else {
        scratch.clear();
        scratch.extend_from_slice(points);
        for n in (1..length).rev() {
            for j in 0..n {
                scratch[j] =
                    (u * scratch[j + 1].0 + one_minus_u * scratch[j].0, u * scratch[j + 1].1 + one_minus_u * scratch[j].1);
            }
        }
        scratch[0]
    }
}

/// Builds the outline of `head`, which should be the begin of a long note.
///
/// - SLIDE and AIR-SLIDE: the begin, then for each point that is not a curve control the samples
///   of the curve leading to it and the point itself. The step flag is set for steps and ends.
/// - AIR-CRUSH: the begin and every point unchanged, all without the step flag.
/// - Other kinds: empty. Margrete leaves a stale cache there, which nothing reads.
///
/// `extended_field` widens the lanes samples are clamped to from 0..=16 to -16..=32.
///
/// # Examples
///
/// ```
/// use chunithm_charting::model::{LongAttribute, Note, NoteKind, Tick, slide_path};
///
/// let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 0, 4);
/// slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(480), 8, 4));
/// let path = slide_path(&slide, false);
/// assert_eq!(path.len(), 2);
/// assert_eq!((path[1].left_lane(), path[1].right_lane()), (8, 12));
/// ```
#[must_use]
pub fn slide_path(head: &Note, extended_field: bool) -> Vec<PathPoint> {
    match head.kind {
        NoteKind::Slide | NoteKind::AirSlide => curve_path(head, extended_field),
        NoteKind::AirCrush => std::iter::once(PathPoint::from_note(head, false))
            .chain(head.children.iter().map(|c| PathPoint::from_note(c, false)))
            .collect(),
        _ => Vec::new(),
    }
}

fn curve_path(head: &Note, extended_field: bool) -> Vec<PathPoint> {
    let mut points = vec![PathPoint::from_note(head, false)];
    let mut anchor = head;
    let mut controls: Vec<&Note> = Vec::new();
    for child in &head.children {
        if child.long_attribute == LongAttribute::CurveControl {
            controls.push(child);
            continue;
        }
        if !controls.is_empty() {
            sample(&mut points, anchor, &controls, child, extended_field);
        }
        let step = matches!(child.long_attribute, LongAttribute::Step | LongAttribute::End | LongAttribute::EndNoAction);
        points.push(PathPoint::from_note(child, step));
        anchor = child;
        controls.clear();
    }
    points
}

/// Appends the lane crossings of the curve from `start` through `controls` to `end`, then thins them.
#[expect(clippy::cast_precision_loss, reason = "Margrete compares the end height in single precision")]
#[expect(clippy::manual_midpoint, reason = "keeps the operation order of `FUN_140048f50`")]
fn sample(points: &mut Vec<PathPoint>, start: &Note, controls: &[&Note], end: &Note, extended_field: bool) {
    let (low, high) = if extended_field { EXTENDED_FIELD_EDGES } else { FIELD_EDGES };
    let t0 = f64::from(start.tick.0);
    let duration = f64::from(end.tick.0) - t0;
    let (w0, w_end) = (f64::from(start.width), f64::from(end.width));

    let mut left = Vec::with_capacity(controls.len() + 2);
    let mut right = Vec::with_capacity(controls.len() + 2);
    let mut height = Vec::with_capacity(controls.len() + 2);
    for p in std::iter::once(start).chain(controls.iter().copied()) {
        let t = (f64::from(p.tick.0) - t0) / duration;
        let half = ((1.0 - t) * w0 + t * w_end) * 0.5;
        let center = f64::from(p.width) * 0.5 + f64::from(p.x);
        left.push((center - half, t));
        right.push((center + half, t));
        height.push((f64::from(p.height), t));
    }
    left.push((f64::from(end.x), 1.0));
    right.push((f64::from(end.x + end.width), 1.0));
    height.push((f64::from(end.height), 1.0));

    let clamp = |v: f64| {
        let m = if low <= v { v } else { low };
        if m <= high { m } else { high }
    };
    let anchor = points.len() - 1;
    let scale = 1.0 / f64::from(LANE_SCALE);
    let mut last = 0;
    let mut scratch = Vec::new();
    for i in 0..SAMPLES {
        let u = f64::from(i) * (1.0 / f64::from(SAMPLES));
        let (l, lt) = bezier(&left, u, &mut scratch);
        let (r, _) = bezier(&right, u, &mut scratch);
        let (lc, rc) = (clamp(l), clamp(r));
        if (lc - lc.round()).abs() > SNAP_TOLERANCE || (rc - rc.round()).abs() > SNAP_TOLERANCE {
            continue;
        }
        let tick = truncate(lt * duration + t0);
        if last < tick && tick != start.tick.0 && tick != end.tick.0 {
            points.push(PathPoint {
                tick: Tick(tick),
                left: (lc.round() * scale) as f32,
                right: (rc.round() * scale) as f32,
                height: (bezier(&height, u, &mut scratch).0 * scale) as f32,
                step: false,
                timeline: start.timeline,
            });
            last = tick;
        }
    }

    // Pass 1: drop samples equal to both neighbours. The last sample compares with the end,
    // whose edges are not rounded and whose height is truncated.
    let end_key = (end.x, end.x + end.width, (end.height as f32 / HEIGHT_STEP) as i32);
    let mut i = anchor + 1;
    while i < points.len() {
        let next = points.get(i + 1).map_or(end_key, PathPoint::key);
        let key = points[i].key();
        if key == points[i - 1].key() && key == next {
            points.remove(i);
        } else {
            i += 1;
        }
    }
    // Pass 2: drop samples equal to their predecessor and closer than half a beat.
    let mut i = anchor + 1;
    while i < points.len() {
        if points[i].key() == points[i - 1].key() && points[i].tick - points[i - 1].tick < MIN_GAP {
            points.remove(i);
        } else {
            i += 1;
        }
    }
}
