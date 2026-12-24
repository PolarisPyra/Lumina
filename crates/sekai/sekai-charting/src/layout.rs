//! Perspective layout of the SEKAI playfield.
//!
//! A port of the reference engine's layout module. Screen coordinates follow Sonolus: the origin
//! is the screen centre, y points up, and the screen is 2 units high. Travel is the depth of a
//! lane-space point: 1 at the judge line and [`APPROACH_SCALE`] where notes spawn.

// Rust guideline compliant 2026-10-09

use crate::ease::{Ease, event_progress, lerp};

/// Top of the lane sprite, in travel units.
pub const LANE_T: f64 = 47.0 / 850.0;
/// Bottom of the lane sprite, in travel units.
pub const LANE_B: f64 = 1176.0 / 850.0;
/// Half-height of a note at default camera size, in travel units.
pub const NOTE_HEIGHT: f64 = 75.0 / 850.0 / 2.0;
/// Width of a regular note's end caps, in lanes.
pub const NOTE_EDGE_WIDTH: f64 = 0.25;
/// Width of a slim (trace) note's end caps, in lanes.
pub const NOTE_SLIM_EDGE_WIDTH: f64 = 0.125;
/// Aspect ratio the playfield is designed for.
pub const TARGET_ASPECT: f64 = 16.0 / 9.0;
/// Screen y of the vanishing edge, as a fraction of the field height.
pub const FIELD_T_FACTOR: f64 = 0.56;
/// Screen y of the judge line, as a fraction of the field height.
pub const FIELD_B_FACTOR: f64 = 0.5 - 336.5 / 415.0;
/// Lane width, as a fraction of the field width.
pub const FIELD_W_FACTOR: f64 = 592.0 / 739.0 / 12.0;
/// Depth where notes spawn, `1.06^-45`; smaller values accelerate the approach more.
pub const APPROACH_SCALE: f64 = 0.072_650_074_349_098_73;
/// Depth past the judge line beyond which nothing is drawn.
pub const APPROACH_CUTOFF: f64 = 5.0;
/// Tilt below which the approach curve blends to linear, for numerical stability.
const APPROACH_TILT_LERP_MIN: f64 = 0.05;
/// Stage width factor at zero tilt.
pub const STAGE_WIDTH_MID: f64 = f64::midpoint(APPROACH_SCALE, 1.0);
/// Smallest camera half-width, in lanes.
pub const CAMERA_MIN_SIZE: f64 = 0.01;
/// Smallest camera zoom.
pub const CAMERA_MIN_ZOOM: f64 = 0.01;
/// Smallest tilt used when extending the stage toward the vanishing point.
const STAGE_TILT_VANISH_MIN: f64 = 0.2;

/// Camera half-width, in lanes, at which the field shows the lanes at their designed width.
pub const DEFAULT_CAMERA_SIZE: f64 = 6.0;
/// Half-width, in lanes, of the full 12-lane stage.
pub const DEFAULT_STAGE_SIZE: f64 = 6.0;

/// Approach time in seconds at [`FASTEST_NOTE_SPEED`].
const SHORTEST_PREEMPT: f64 = 0.35;
/// Approach time in seconds at note speed 1.
const LONGEST_PREEMPT: f64 = 4.0;
const FASTEST_NOTE_SPEED: f64 = 12.0;
/// Difference between the fastest and the slowest note speed.
const NOTE_SPEED_SPAN: f64 = 11.0;
/// Bends the approach time between its two ends.
const PREEMPT_EXPONENT: f64 = 1.31;

/// Progress range that [`inverse_approach`] searches when the tilt is too small to invert directly.
const INVERSE_SEARCH_LOWEST: f64 = -8.0;
const INVERSE_SEARCH_HIGHEST: f64 = 8.0;
/// Halvings of that range.
const INVERSE_SEARCH_STEPS: i32 = 20;

/// Share of the note height that follows the camera's size; the rest stays fixed.
const NOTE_HEIGHT_SCALED_SHARE: f64 = 0.6;
const NOTE_HEIGHT_FIXED_SHARE: f64 = 0.4;

/// Note approach time in seconds at a note speed between 1 and 12.
#[must_use]
pub fn preempt(speed: f64) -> f64 {
    lerp(SHORTEST_PREEMPT, LONGEST_PREEMPT, ((FASTEST_NOTE_SPEED - speed) / NOTE_SPEED_SPAN).powf(PREEMPT_EXPONENT))
}

/// The untilted approach curve: depth at a raw progress.
fn curve(x: f64) -> f64 {
    APPROACH_SCALE.powf(1.0 - x)
}

/// Inverse of [`curve`].
fn inverse_curve(depth: f64) -> f64 {
    1.0 - depth.ln() / APPROACH_SCALE.ln()
}

/// Width factor of a stage tilted by `tilt` at `depth`.
#[must_use]
pub fn width_factor(depth: f64, tilt: f64) -> f64 {
    tilt * depth + (1.0 - tilt) * STAGE_WIDTH_MID
}

/// The raw progress window a tilted stage samples from the curve, and the depth it starts at.
fn slice_window(tilt: f64) -> (f64, f64) {
    let spawn_fraction = tilt * (1.0 - APPROACH_SCALE) / width_factor(1.0, tilt);
    let slice_spawn = 1.0 - spawn_fraction;
    (inverse_curve(slice_spawn), slice_spawn)
}

fn slice(progress: f64, tilt: f64) -> f64 {
    let (start, slice_spawn) = slice_window(tilt);
    let travel = curve(lerp(start, 1.0, progress));
    remap(slice_spawn, 1.0, APPROACH_SCALE, 1.0, travel)
}

/// Maps `value` from `from_low..from_hi` onto `to_low..to_hi`.
fn remap(from_low: f64, from_high: f64, to_low: f64, to_high: f64, value: f64) -> f64 {
    lerp(to_low, to_high, (value - from_low) / (from_high - from_low))
}

/// Depth of a note at `progress` (0 at spawn, 1 at the judge line) on a stage tilted by `tilt`.
#[must_use]
pub fn approach(progress: f64, tilt: f64) -> f64 {
    if tilt >= 1.0 {
        return curve(progress);
    }
    if tilt <= 0.0 {
        return lerp(APPROACH_SCALE, 1.0, progress);
    }
    if tilt < APPROACH_TILT_LERP_MIN {
        let linear = lerp(APPROACH_SCALE, 1.0, progress);
        return lerp(
            linear,
            slice(progress, APPROACH_TILT_LERP_MIN),
            tilt / APPROACH_TILT_LERP_MIN,
        );
    }
    slice(progress, tilt)
}

/// Progress at which a note reaches `depth`; the inverse of [`approach`].
#[must_use]
pub fn inverse_approach(depth: f64, tilt: f64) -> f64 {
    if tilt >= 1.0 {
        return inverse_curve(depth);
    }
    if tilt < APPROACH_TILT_LERP_MIN {
        let (mut low, mut high) = (INVERSE_SEARCH_LOWEST, INVERSE_SEARCH_HIGHEST);
        for _ in 0..INVERSE_SEARCH_STEPS {
            let mid = f64::midpoint(low, high);
            if approach(mid, tilt) < depth {
                low = mid;
            } else {
                high = mid;
            }
        }
        return f64::midpoint(low, high);
    }
    let (start, slice_spawn) = slice_window(tilt);
    let raw = remap(APPROACH_SCALE, 1.0, slice_spawn, 1.0, depth);
    (inverse_curve(raw) - start) / (1.0 - start)
}

/// A point or offset in screen space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate, up.
    pub y: f64,
}

impl Vector2 {
    /// A vector from its coordinates.
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// This vector rotated counter-clockwise by `angle` radians.
    #[must_use]
    pub fn rotate(self, angle: f64) -> Self {
        if angle == 0.0 {
            return self;
        }
        let (sin, cos) = angle.sin_cos();
        Self::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }
}

/// A screen-space quadrilateral; bottom is nearer the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quad {
    /// Bottom-left corner.
    pub bottom_left: Vector2,
    /// Bottom-right corner.
    pub bottom_right: Vector2,
    /// Top-left corner.
    pub top_left: Vector2,
    /// Top-right corner.
    pub top_right: Vector2,
}

/// A camera keyframe as a chart stores it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraKey {
    /// Time in seconds.
    pub time: f64,
    /// Centre lane.
    pub lane: f64,
    /// Half-width in lanes.
    pub size: f64,
    /// Zoom factor.
    pub zoom: f64,
    /// Zoom target lane, relative to `lane`.
    pub target_lane: f64,
    /// Zoom target height, 0 at the judge line and 1 at spawn.
    pub target_y: f64,
    /// Whether the zoom anchors at the screen centre rather than the judge line.
    pub centered: bool,
    /// Rotation in radians.
    pub rotate: f64,
    /// Stage tilt, 0 flat to 1 full perspective.
    pub tilt: f64,
    /// Easing toward the next keyframe.
    pub ease: Ease,
}

/// The camera at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Centre lane.
    pub lane: f64,
    /// Half-width in lanes.
    pub size: f64,
    /// Zoom factor.
    pub zoom: f64,
    /// Zoom target, in unzoomed screen space.
    pub target: Vector2,
    /// Zoom anchor, in screen space.
    pub anchor: Vector2,
    /// Rotation in radians.
    pub rotate: f64,
    /// Stage tilt.
    pub tilt: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            lane: 0.0,
            size: DEFAULT_CAMERA_SIZE,
            zoom: 1.0,
            target: Vector2::default(),
            anchor: Vector2::default(),
            rotate: 0.0,
            tilt: 1.0,
        }
    }
}

impl Camera {
    /// The camera at time `t` on a field `field_h` high, given keyframes sorted by time.
    ///
    /// Keys at exactly `t` take effect, as the engine's right limit does.
    #[must_use]
    pub fn at(keys: &[CameraKey], t: f64, field: Field) -> Self {
        let split = keys.partition_point(|k| k.time <= t);
        let resolve = |k: &CameraKey| {
            let size = k.size.max(CAMERA_MIN_SIZE);
            (
                size,
                field.zoom_target(k.lane, size, k.target_lane, k.target_y, k.tilt),
                field.zoom_anchor(k.centered),
            )
        };
        let single = |k: &CameraKey| {
            let (size, target, anchor) = resolve(k);
            Self {
                lane: k.lane,
                size,
                zoom: k.zoom,
                target,
                anchor,
                rotate: k.rotate,
                tilt: k.tilt,
            }
        };
        match (split.checked_sub(1).map(|i| &keys[i]), keys.get(split)) {
            (Some(a), Some(b)) => {
                let p = event_progress(a.ease, t, a.time, b.time, true, false);
                let (_, top_a, anchor_a) = resolve(a);
                let (_, top_b, anchor_b) = resolve(b);
                Self {
                    lane: lerp(a.lane, b.lane, p),
                    size: lerp(a.size, b.size, p).max(CAMERA_MIN_SIZE),
                    zoom: lerp(a.zoom, b.zoom, p).max(CAMERA_MIN_ZOOM),
                    target: Vector2::new(lerp(top_a.x, top_b.x, p), lerp(top_a.y, top_b.y, p)),
                    anchor: Vector2::new(lerp(anchor_a.x, anchor_b.x, p), lerp(anchor_a.y, anchor_b.y, p)),
                    rotate: lerp(a.rotate, b.rotate, p),
                    tilt: lerp(a.tilt, b.tilt, p),
                }
            }
            (Some(k), None) | (None, Some(k)) => single(k),
            (None, None) => Self::default(),
        }
    }
}

/// The drawable field, in screen units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

impl Field {
    /// The field for a screen `aspect` wide and 2 high, letterboxed to 16:9.
    #[must_use]
    pub fn new(aspect: f64) -> Self {
        if aspect > TARGET_ASPECT {
            Self {
                w: 2.0 * TARGET_ASPECT,
                h: 2.0,
            }
        } else {
            Self {
                w: 2.0 * aspect,
                h: 2.0 * aspect / TARGET_ASPECT,
            }
        }
    }

    fn zoom_target(self, lane: f64, size: f64, target_lane: f64, target_y: f64, tilt: f64) -> Vector2 {
        let w = self.w * FIELD_W_FACTOR * DEFAULT_CAMERA_SIZE / size;
        let top = self.h * FIELD_T_FACTOR;
        let bottom = self.h * FIELD_B_FACTOR;
        let travel = approach(1.0 - target_y, tilt);
        Vector2::new(
            (lane + target_lane) * width_factor(travel, tilt) * w - lane * w,
            travel * (bottom - top) + top,
        )
    }

    fn zoom_anchor(self, centered: bool) -> Vector2 {
        Vector2::new(
            0.0,
            if centered {
                0.0
            } else {
                self.h * FIELD_B_FACTOR
            },
        )
    }
}

/// The projection from lane space to screen space for one camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen y at travel 0.
    pub t: f64,
    /// Screen units per lane at width factor 1.
    pub w_scale: f64,
    /// Screen units per travel unit.
    pub h_scale: f64,
    /// Screen x of lane 0.
    pub x_translate: f64,
    /// Rotation in radians.
    pub rotate: f64,
    /// Stage tilt.
    pub tilt: f64,
    /// Note half-height in travel units.
    pub note_height: f64,
    /// Top of the lanes in travel units, extended toward the vanishing point at low tilt.
    pub lane_t: f64,
    /// Bottom of the lanes in travel units.
    pub lane_b: f64,
    /// Progress at which notes appear.
    pub progress_start: f64,
    /// Progress past which notes are no longer drawn.
    pub progress_cutoff: f64,
}

impl View {
    /// The projection for `camera` on `field`.
    #[must_use]
    pub fn new(camera: Camera, field: Field) -> Self {
        let size_zoom = DEFAULT_CAMERA_SIZE / camera.size;
        let t = field.h * FIELD_T_FACTOR;
        let w = field.w * FIELD_W_FACTOR * size_zoom;
        let h_scale = field.h * FIELD_B_FACTOR - t;
        let tilt = camera.tilt.clamp(0.0, 1.0);
        let vanish_tilt = tilt.max(STAGE_TILT_VANISH_MIN);
        let vanish_extension = (1.0 - vanish_tilt) * STAGE_WIDTH_MID / vanish_tilt;
        let base_note_height = NOTE_HEIGHT * (NOTE_HEIGHT_SCALED_SHARE * size_zoom + NOTE_HEIGHT_FIXED_SHARE);
        let flat_note_height = STAGE_WIDTH_MID * w / (2.0 * h_scale.abs());
        let zoom = camera.zoom;
        Self {
            t: zoom * (t - camera.target.y) + camera.anchor.y,
            w_scale: zoom * w,
            h_scale: zoom * h_scale,
            x_translate: zoom * (-camera.lane * w - camera.target.x) + camera.anchor.x,
            rotate: camera.rotate,
            tilt,
            note_height: lerp(flat_note_height, base_note_height, tilt),
            lane_t: LANE_T - vanish_extension,
            lane_b: LANE_B + vanish_extension,
            progress_start: inverse_approach(APPROACH_SCALE - vanish_extension, tilt),
            progress_cutoff: inverse_approach(APPROACH_CUTOFF, tilt),
        }
    }

    /// Depth of a note at `progress`.
    #[must_use]
    pub fn travel(&self, progress: f64) -> f64 {
        approach(progress, self.tilt)
    }

    /// Width factor at `depth`.
    #[must_use]
    pub fn width(&self, depth: f64) -> f64 {
        width_factor(depth, self.tilt)
    }

    /// Depth of the line `line_y` (1 at the note centre) of something at `travel`.
    #[must_use]
    pub fn depth(&self, line_y: f64, travel: f64) -> f64 {
        travel + (line_y - 1.0) * lerp(1.0, travel, self.tilt)
    }

    /// Screen position of a pre-perspective point.
    #[must_use]
    pub fn transform(&self, v: Vector2) -> Vector2 {
        Vector2::new(
            v.x * self.w_scale + self.x_translate,
            v.y * self.h_scale + self.t,
        )
        .rotate(-self.rotate)
    }

    /// Screen position of `lane` at `travel`.
    #[must_use]
    pub fn point(&self, lane: f64, travel: f64) -> Vector2 {
        self.transform(Vector2::new(lane * self.width(travel), travel))
    }

    /// Screen quad spanning lanes `l..r` and lines `t..b` of something at `travel`.
    #[must_use]
    pub fn rectangle(&self, l: f64, r: f64, t: f64, b: f64, travel: f64) -> Quad {
        let depth_b = self.depth(b, travel);
        let depth_t = self.depth(t, travel);
        let wb = self.width(depth_b);
        let wt = self.width(depth_t);
        Quad {
            bottom_left: self.transform(Vector2::new(l * wb, depth_b)),
            bottom_right: self.transform(Vector2::new(r * wb, depth_b)),
            top_left: self.transform(Vector2::new(l * wt, depth_t)),
            top_right: self.transform(Vector2::new(r * wt, depth_t)),
        }
    }

    /// The body of a note centred on `lane` with half-width `size` at `travel`.
    #[must_use]
    pub fn note(&self, lane: f64, size: f64, travel: f64) -> Quad {
        self.rectangle(
            lane - size,
            lane + size,
            1.0 - self.note_height,
            1.0 + self.note_height,
            travel,
        )
    }

    /// The lane area between `l` and `r`.
    #[must_use]
    pub fn lanes(&self, l: f64, r: f64) -> Quad {
        self.rectangle(l, r, self.lane_t, self.lane_b, 1.0)
    }

    /// The judge line across lanes `l..r`.
    #[must_use]
    pub fn judge_line(&self, l: f64, r: f64) -> Quad {
        self.rectangle(l, r, 1.0 - self.note_height, 1.0 + self.note_height, 1.0)
    }

    /// A slide connector slice between two lane spans at two depths.
    #[must_use]
    pub fn connector(&self, a: (f64, f64, f64), b: (f64, f64, f64)) -> Quad {
        let ((near_lane, near_size, near), (far_lane, far_size, far)) =
            if a.2 < b.2 { (b, a) } else { (a, b) };
        let wn = self.width(near);
        let wf = self.width(far);
        Quad {
            bottom_left: self.transform(Vector2::new((near_lane - near_size) * wn, near)),
            bottom_right: self.transform(Vector2::new((near_lane + near_size) * wn, near)),
            top_left: self.transform(Vector2::new((far_lane - far_size) * wf, far)),
            top_right: self.transform(Vector2::new((far_lane + far_size) * wf, far)),
        }
    }

    /// The line joining two simultaneous notes.
    #[must_use]
    pub fn simultaneous_line(&self, a: (f64, f64), b: (f64, f64)) -> Quad {
        let ((ll, lt), (rl, rt)) = if a.0 <= b.0 { (a, b) } else { (b, a) };
        let middle_left = self.point(ll, lt);
        let middle_right = self.point(rl, rt);
        let (delta_x, delta_y) = (middle_right.x - middle_left.x, middle_right.y - middle_left.y);
        let length = delta_x.hypot(delta_y);
        let perpendicular = if length > 0.0 {
            Vector2::new(-delta_y / length, delta_x / length)
        } else {
            Vector2::default()
        };
        let scaled = self.note_height * self.h_scale;
        let hl = scaled * self.width(lt);
        let hr = scaled * self.width(rt);
        Quad {
            bottom_left: Vector2::new(middle_left.x + perpendicular.x * hl, middle_left.y + perpendicular.y * hl),
            bottom_right: Vector2::new(middle_right.x + perpendicular.x * hr, middle_right.y + perpendicular.y * hr),
            top_left: Vector2::new(middle_left.x - perpendicular.x * hl, middle_left.y - perpendicular.y * hl),
            top_right: Vector2::new(middle_right.x - perpendicular.x * hr, middle_right.y - perpendicular.y * hr),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approach_scale_matches_definition() {
        assert!((APPROACH_SCALE - 1.06f64.powi(-45)).abs() < 1e-17);
    }

    #[test]
    fn approach_round_trips() {
        for tilt in [1.0, 0.7, 0.3, 0.04, 0.0] {
            assert!(
                (approach(0.0, tilt) - APPROACH_SCALE).abs() < 1e-9,
                "tilt {tilt}"
            );
            assert!((approach(1.0, tilt) - 1.0).abs() < 1e-9, "tilt {tilt}");
            if tilt > 0.0 {
                for p in [0.1, 0.5, 0.9, 1.2] {
                    assert!(
                        (inverse_approach(approach(p, tilt), tilt) - p).abs() < 1e-5,
                        "tilt {tilt} p {p}"
                    );
                }
            }
        }
    }

    #[test]
    fn default_view_places_judge_line() {
        let field = Field::new(TARGET_ASPECT);
        let view = View::new(Camera::default(), field);
        let p = view.point(0.0, 1.0);
        assert!((p.y - field.h * FIELD_B_FACTOR).abs() < 1e-12);
        let edge = view.point(6.0, 1.0);
        assert!((edge.x - 6.0 * field.w * FIELD_W_FACTOR).abs() < 1e-12);
        assert!((preempt(12.0) - 0.35).abs() < 1e-12 && (preempt(1.0) - 4.0).abs() < 1e-12);
    }

    #[test]
    fn camera_interpolates() {
        let field = Field::new(TARGET_ASPECT);
        let key = |time, lane| CameraKey {
            time,
            lane,
            size: 6.0,
            zoom: 1.0,
            target_lane: 0.0,
            target_y: 0.0,
            centered: false,
            rotate: 0.0,
            tilt: 1.0,
            ease: Ease::Linear,
        };
        let keys = [key(1.0, 0.0), key(3.0, 4.0)];
        assert_eq!(Camera::at(&keys, 0.0, field).lane, 0.0);
        assert!((Camera::at(&keys, 2.0, field).lane - 2.0).abs() < 1e-12);
        assert_eq!(Camera::at(&keys, 5.0, field).lane, 4.0);
    }
}
