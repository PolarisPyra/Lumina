//! Coordinate clamping, mirroring, AIR heights, Bezier evaluation, and sampled slide outlines.

use crate::time::Tick;
use crate::types::{DEFAULT_AIR_LONG_HEIGHT, Direction, LongAttribute, Note, NoteKind};

/// Standard CHUNITHM playfield lane count (`0..16`).
pub const FIELD_LANES: i32 = 16;

/// Leftmost extended-field lane (`chusanApp.exe:0x01232760`, `NotePosFixed(-16, 32)`).
pub const EXTENDED_MIN_LANE: i32 = -FIELD_LANES;

/// Exclusive rightmost extended-field lane (`chusanApp.exe:0x01232760`, `NotePosFixed(-16, 32)`).
pub const EXTENDED_MAX_LANE: i32 = 2 * FIELD_LANES;

/// Internal model height units per `.c2s` height unit (`80` internal = `5.0` `.c2s`).
pub const MODEL_HEIGHT_PER_C2S_HEIGHT: f64 = 16.0;

/// Lanes per unit of the cached [`PathPoint`] coordinates.
const LANE_SCALE: f32 = 16.0;

/// Number of curve samples per segment (`0x400`).
const SAMPLES: i32 = 1024;

/// How close both edges must be to a lane boundary for a sample to become a point (`DAT_140398630`).
const SNAP_TOLERANCE: f64 = 0.05;

/// Divisor applied to height before comparing points (`DAT_140398758`).
const HEIGHT_STEP: f32 = 5.0;

/// Points closer than this to an equal predecessor are dropped (`0xf0`, half a beat).
const MIN_GAP: i32 = 240;

/// First whole number above the `i32` range; its negative is `i32::MIN`.
const I32_RANGE_END: f64 = 2_147_483_648.0;

/// Control points a curve can hold on the stack without allocating.
const STACK_POINTS: usize = 16;

/// Left and right edge of the standard field, in lanes.
const FIELD_EDGES: (f64, f64) = (0.0, 16.0);

/// Left and right edge of the extended field, in lanes.
const EXTENDED_FIELD_EDGES: (f64, f64) = (-16.0, 32.0);

/// Clamps a note width to the valid CHUNITHM range `1..=16`.
#[inline]
#[must_use]
pub const fn clamp_width(width: i32) -> i32 {
    if width < 1 {
        1
    } else if width > FIELD_LANES {
        FIELD_LANES
    } else {
        width
    }
}

/// Exact `chusanApp.exe:0x01232760` (`NotePosFixed(min_x = -16, max_x = 32)`).
///
/// Width is first clamped to `1..=16`. When `x < min_x`, width shrinks by `min_x - x` (down to at
/// least `1`) and `x` resets to `0` (matching the executable's `*param_1 = 0`). When `x + w > max_x`,
/// width shrinks by the overhang (down to at least `1`) and `x` is placed at `max_x - w`.
#[inline]
#[must_use]
pub const fn clamp_note_position(x: i32, width: i32) -> (i32, i32) {
    let mut px = x;
    let mut pw = clamp_width(width);
    if px < EXTENDED_MIN_LANE || EXTENDED_MAX_LANE <= px + pw {
        if EXTENDED_MIN_LANE - px > 0 {
            let shrunk = pw - (EXTENDED_MIN_LANE - px);
            pw = if shrunk < 1 { 1 } else { shrunk };
            px = 0;
        }
        let over = (px - EXTENDED_MAX_LANE) + pw;
        if over > 0 {
            let shrunk = pw - over;
            pw = if shrunk < 1 { 1 } else { shrunk };
            px = EXTENDED_MAX_LANE - pw;
        }
    }
    (px, pw)
}

/// Mirrors a note's leftmost lane across the 16-lane playfield (`16 - width - lane`).
#[inline]
#[must_use]
pub const fn mirror_lane(lane: i32, width: i32, mirror: bool) -> i32 {
    if mirror { FIELD_LANES - width - lane } else { lane }
}

/// Mirrors a [`Direction`] horizontally (`chusanApp.exe` AIR / FLICK / ExTAP mirror rules).
#[inline]
#[must_use]
pub const fn mirror_direction(direction: Direction, mirror: bool) -> Direction {
    if !mirror {
        return direction;
    }
    match direction {
        Direction::UpLeft => Direction::UpRight,
        Direction::UpRight => Direction::UpLeft,
        Direction::DownLeft => Direction::DownRight,
        Direction::DownRight => Direction::DownLeft,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
        Direction::RotateLeft => Direction::RotateRight,
        Direction::RotateRight => Direction::RotateLeft,
        other => other,
    }
}

/// Converts a `.c2s` floating-point AIR height (e.g. `5.0`) to internal units (`80`).
///
/// Retail `.c2s` charts use high `ALD` heights (up to `99.0` = `1584` internal units), so this
/// conversion only clamps below `0.0` rather than truncating at `.mgxc`'s `MAX_AIR_HEIGHT` (`360`).
#[inline]
#[must_use]
pub fn c2s_height_to_model(height: f64) -> i32 {
    (height * MODEL_HEIGHT_PER_C2S_HEIGHT).round().max(0.0) as i32
}

/// Converts an internal AIR height to `.c2s` floating-point units (`80` -> `5.0`).
#[inline]
#[must_use]
pub fn model_height_to_c2s(height: i32) -> f64 {
    f64::from(height) / MODEL_HEIGHT_PER_C2S_HEIGHT
}

/// Maps an unset (`0`) AIR-HOLD / AIR-SLIDE height to the default `80` (`5.0` `.c2s`).
#[inline]
#[must_use]
pub const fn default_air_long_height(height: i32) -> i32 {
    if height == 0 { DEFAULT_AIR_LONG_HEIGHT } else { height }
}

/// Evaluates a 1D Bezier curve of arbitrary degree via De Casteljau's algorithm without heap
/// allocation for up to 16 control points.
#[must_use]
pub fn evaluate_bezier_1d(points: &[f64], t: f64) -> f64 {
    let len = points.len();
    if len == 0 {
        return 0.0;
    }
    if len == 1 {
        return points[0];
    }
    if len <= STACK_POINTS {
        let mut work = [0.0_f64; STACK_POINTS];
        work[..len].copy_from_slice(points);
        for n in (1..len).rev() {
            for i in 0..n {
                work[i] += (work[i + 1] - work[i]) * t;
            }
        }
        work[0]
    } else {
        let mut work = points.to_vec();
        for n in (1..len).rev() {
            for i in 0..n {
                work[i] += (work[i + 1] - work[i]) * t;
            }
        }
        work[0]
    }
}

/// Evaluates a 2D Bezier curve `(x, t_norm)` of arbitrary degree via De Casteljau's algorithm
/// without heap allocation for up to 16 control points.
#[must_use]
pub fn evaluate_bezier_2d(points: &[[f64; 2]], t: f64) -> [f64; 2] {
    let len = points.len();
    if len == 0 {
        return [0.0, 0.0];
    }
    if len == 1 {
        return points[0];
    }
    if len <= STACK_POINTS {
        let mut work = [[0.0_f64; 2]; STACK_POINTS];
        work[..len].copy_from_slice(points);
        for n in (1..len).rev() {
            for i in 0..n {
                work[i][0] += (work[i + 1][0] - work[i][0]) * t;
                work[i][1] += (work[i + 1][1] - work[i][1]) * t;
            }
        }
        work[0]
    } else {
        let mut work = points.to_vec();
        for n in (1..len).rev() {
            for i in 0..n {
                work[i][0] += (work[i + 1][0] - work[i][0]) * t;
                work[i][1] += (work[i + 1][1] - work[i][1]) * t;
            }
        }
        work[0]
    }
}

/// One point of a sampled SLIDE / AIR-SLIDE / AIR-CRUSH outline (`FUN_140048f50`).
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

/// De Casteljau evaluation preserving `FUN_140008fe0` floating-point operation order.
fn bezier_pair(points: &[(f64, f64)], u: f64, scratch: &mut Vec<(f64, f64)>) -> (f64, f64) {
    let length = points.len();
    let one_minus_u = 1.0 - u;
    if length <= STACK_POINTS {
        let mut buffer = [(0.0_f64, 0.0_f64); STACK_POINTS];
        buffer[..length].copy_from_slice(points);
        for n in (1..length).rev() {
            for j in 0..n {
                buffer[j] = (
                    u * buffer[j + 1].0 + one_minus_u * buffer[j].0,
                    u * buffer[j + 1].1 + one_minus_u * buffer[j].1,
                );
            }
        }
        buffer[0]
    } else {
        scratch.clear();
        scratch.extend_from_slice(points);
        for n in (1..length).rev() {
            for j in 0..n {
                scratch[j] = (
                    u * scratch[j + 1].0 + one_minus_u * scratch[j].0,
                    u * scratch[j + 1].1 + one_minus_u * scratch[j].1,
                );
            }
        }
        scratch[0]
    }
}

/// Builds the sampled outline of `head`, which should be the begin of a long note.
///
/// - SLIDE and AIR-SLIDE: the begin, then for each non-curve-control point the lane-crossing
///   samples of the curve leading to it and the point itself.
/// - AIR-CRUSH: the begin and every point unchanged, all without the step flag.
/// - Other kinds: empty.
///
/// `extended_field` widens sample clamping from `0..=16` to `-16..=32`.
///
/// # Examples
///
/// ```
/// use chunithm_notes::{LongAttribute, Note, NoteKind, Tick, slide_path};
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
        NoteKind::AirCrush | NoteKind::AirString => {
            std::iter::once(PathPoint::from_note(head, false))
                .chain(head.children.iter().map(|c| PathPoint::from_note(c, false)))
                .collect()
        }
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
        let (l, lt) = bezier_pair(&left, u, &mut scratch);
        let (r, _) = bezier_pair(&right, u, &mut scratch);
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
                height: (bezier_pair(&height, u, &mut scratch).0 * scale) as f32,
                step: false,
                timeline: start.timeline,
            });
            last = tick;
        }
    }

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
    let mut i = anchor + 1;
    while i < points.len() {
        if points[i].key() == points[i - 1].key() && points[i].tick - points[i - 1].tick < MIN_GAP {
            points.remove(i);
        } else {
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_note_position_matches_chusan_note_pos_fixed() {
        assert_eq!(clamp_note_position(0, 4), (0, 4));
        assert_eq!(clamp_note_position(-16, 4), (-16, 4));
        assert_eq!(clamp_note_position(28, 4), (28, 4));
        // Overhanging right edge shrinks width down to >= 1 and pins to max_x - w.
        assert_eq!(clamp_note_position(30, 4), (30, 2));
        assert_eq!(clamp_note_position(35, 4), (31, 1));
        // Overhanging left edge (< -16) shrinks width and resets x to 0 (`0x012327a1`).
        assert_eq!(clamp_note_position(-18, 4), (0, 2));
        assert_eq!(clamp_note_position(-24, 4), (0, 1));
    }

    #[test]
    fn mirror_lane_and_direction_are_involutions() {
        assert_eq!(mirror_lane(2, 4, true), 10);
        assert_eq!(mirror_lane(10, 4, true), 2);
        for &dir in Direction::ALL {
            assert_eq!(mirror_direction(mirror_direction(dir, true), true), dir);
        }
    }

    #[test]
    fn slide_path_supports_air_string() {
        let mut head = Note::new(NoteKind::AirString, LongAttribute::Begin, Tick(0), 2, 4);
        head.height = 80;
        let mut end = Note::new(NoteKind::AirString, LongAttribute::End, Tick(480), 8, 4);
        end.height = 160;
        head.children.push(end);
        let path = slide_path(&head, false);
        assert_eq!(path.len(), 2);
        assert_eq!(path[0].tick, Tick(0));
        assert_eq!(path[1].tick, Tick(480));
        assert_eq!((path[1].left_lane(), path[1].right_lane()), (8, 12));
    }
}
