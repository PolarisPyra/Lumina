//! Exact UMIGURI 3D playfield camera (`lightgl` `se` at `game_pretty.js` line 9468).
//!
//! ```text
//! perspective(45°, 1920/1080, 0.1, 5120)
//! lookAt(eye = (0, 850, 850), target = (0, -290, -1536), up = (0, 1, 0))
//! translate(0, 0, -6)
//! ```

use gpui::{Bounds, Pixels, Point, point, px};

/// Reference UMIGURI viewport dimensions (`yn = 1920`, `Sn = 1080`).
pub const VIEWPORT_WIDTH: f64 = 1920.0;
pub const VIEWPORT_HEIGHT: f64 = 1080.0;

/// Total width of the 16 ground lanes (`x0 = 1024`), half-width (`we = 512`), and lane width (`64`).
pub const FIELD_WIDTH: f64 = 1024.0;
pub const FIELD_HALF_WIDTH: f64 = 512.0;
pub const FIELD_RAIL_HALF_WIDTH: f64 = 579.0;
pub const FIELD_LANE_WIDTH: f64 = 64.0;

/// Track depth span (`ve = 5120`): `Z = -Pg * 5120`, ground spans `[-5120, +200]`.
pub const FIELD_Z_SPAN: f64 = 5120.0;
pub const FIELD_Z_FAR: f64 = -5120.0;
pub const FIELD_Z_NEAR: f64 = 200.0;

/// Standard AIR height (`M0 = 233` at `G0 = 8` / model height `80`) and `E0 = 466` at `G0 = 16`.
pub const AIR_BASE_Y: f64 = 233.0;
pub const AIR_SCALE_Y: f64 = 466.0;

/// World Z a point leans away by for every [`SLANT_HEIGHT`] of world Y.
const SLANT_DEPTH: f64 = -75.0;
/// World Y over which the slant reaches [`SLANT_DEPTH`].
const SLANT_HEIGHT: f64 = 233.0;
/// AIR height in chart units that stands at [`AIR_SCALE_Y`] (`G0 = 16`).
const AIR_SCALE_HEIGHT: f64 = 160.0;
/// AIR height in chart units per `.c2s` height `1.0`.
const AIR_HEIGHT_PER_C2S_UNIT: f64 = 16.0;
/// CHUNITHM's world Y per `.c2s` height `1.0`: `3.8935 * 16.0` (`chusanApp.exe:0x00b52890`).
const CHUNITHM_WORLD_Y_PER_C2S_UNIT: f64 = 62.296;
/// World Y an AirLadder step bar sits above its height: `0.15 * 16.0` (`chusanApp.exe:0x00b528b0`).
const CHUNITHM_CRUSH_BAR_LIFT: f64 = 2.4;

/// Smallest length a vector is divided by, so that the zero vector stays zero.
const MINIMUM_VECTOR_LENGTH: f64 = 1e-12;

/// Vertical field of view at 16:9.
const FIELD_OF_VIEW_DEGREES: f64 = 45.0_f64;
/// Distance of the near clipping plane.
const NEAR_PLANE: f64 = 0.1_f64;
/// Projected `w` at or below which a point lies behind the near plane.
const MINIMUM_PROJECTED_W: f64 = 0.1;
/// Position of the camera.
const EYE: [f64; 3] = [0.0, 850.0, 850.0];
/// Point the camera looks at.
const TARGET: [f64; 3] = [0.0, -290.0, -1536.0];
/// Translation of the whole playfield along Z, applied before the view matrix.
const WORLD_OFFSET_Z: f64 = -6.0;

/// Vertical Z-slant ratio (`j(y) = -75 / 233 * y`, `game_pretty.js` line 5827).
#[must_use]
pub fn slant_j(y: f64) -> f64 {
    (SLANT_DEPTH / SLANT_HEIGHT) * y
}

/// Converts a `chunithm-charting` AIR height (`0..=360`, where `80` = standard height `G0 = 8`)
/// to UMIGURI world Y (`466 * G0 / 16`).
#[must_use]
pub fn air_height_to_y(height: i32) -> f64 {
    AIR_SCALE_Y * (f64::from(height) / AIR_SCALE_HEIGHT)
}

/// Converts a `chunithm-charting` AIR height (`16` = `.c2s` height `1.0`, `80` = `5.0`) to CHUNITHM's
/// exact world Y at Lumina's `16x` playfield scale (`chusanApp.exe:0x00b52890`:
/// `(h_c2s - 1.0) * 3.8935 * 16.0 = (height / 16.0 - 1.0) * 62.296`).
#[must_use]
pub fn chunithm_air_height_to_y(height: i32) -> f64 {
    ((f64::from(height) / AIR_HEIGHT_PER_C2S_UNIT) - 1.0) * CHUNITHM_WORLD_Y_PER_C2S_UNIT
}

/// Converts a `chunithm-charting` AIR-CRUSH step height to CHUNITHM's exact AirLadder step bar Y
/// (`chusanApp.exe:0x00b528b0`: `((h_c2s - 1.0) * 3.8935 + 0.15) * 16.0`).
#[must_use]
pub fn chunithm_air_crush_bar_y(height: i32) -> f64 {
    chunithm_air_height_to_y(height) + CHUNITHM_CRUSH_BAR_LIFT
}

/// Converts a lane index (`0..16`) to its left world X coordinate (`64 * lane - 512`).
#[must_use]
pub fn lane_left_x(lane: f64) -> f64 {
    lane * FIELD_LANE_WIDTH - FIELD_HALF_WIDTH
}

/// Converts a lane span `(lane, width)` to its center world X coordinate.
#[must_use]
pub fn lane_center_x(lane: f64, width: f64) -> f64 {
    (lane + width * 0.5) * FIELD_LANE_WIDTH - FIELD_HALF_WIDTH
}

/// 4x4 projection-view matrix for UMIGURI's 3D playfield.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    /// Combined `Projection * View` matrix (row-major `[row][col]`).
    mvp: [[f64; 4]; 4],
    /// Origin of the GPUI viewport bounds.
    origin: Point<Pixels>,
    /// Viewport width and height in logical pixels.
    width: f64,
    height: f64,
}

impl Camera {
    /// Builds UMIGURI's exact 3D camera fitted to `bounds`.
    ///
    /// When `bounds` is wider than or equal to 16:9, uses UMIGURI's exact 45° vertical FOV.
    /// When `bounds` is narrower than 16:9 (e.g., a side-docked editor pane), widens the
    /// vertical FOV proportionally so the full 16-lane field width stays visible without cropping.
    #[must_use]
    pub fn new(bounds: Bounds<Pixels>) -> Self {
        let width = f64::from(f32::from(bounds.size.width)).max(1.0);
        let height = f64::from(f32::from(bounds.size.height)).max(1.0);
        let aspect = width / height;
        let reference_aspect = VIEWPORT_WIDTH / VIEWPORT_HEIGHT;

        let base_f = 1.0 / (FIELD_OF_VIEW_DEGREES.to_radians() * 0.5).tan();
        // Keep horizontal FOV at least as wide as 16:9 so all 16 lanes fit in narrow side panes.
        let fy = if aspect < reference_aspect { base_f * (aspect / reference_aspect) } else { base_f };
        let fx = fy / aspect;

        let near = NEAR_PLANE;
        let far = FIELD_Z_SPAN;
        let projection = [
            [fx, 0.0, 0.0, 0.0],
            [0.0, fy, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];

        // lookAt(eye=(0, 850, 850), target=(0, -290, -1536), up=(0, 1, 0)) * translate(0, 0, -6)
        let view = look_at(EYE, TARGET, [0.0, 1.0, 0.0]);
        let translate = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, WORLD_OFFSET_Z],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let mv = matrix4_multiply(view, translate);
        let mvp = matrix4_multiply(projection, mv);

        Self { mvp, origin: bounds.origin, width, height }
    }

    /// Projects a world point `[x, y, z]` into GPUI window coordinates.
    ///
    /// Returns `None` if the point lies behind the near plane (`w <= 0.1`).
    #[must_use]
    pub fn project(&self, [x, y, z]: [f64; 3]) -> Option<Point<Pixels>> {
        let cx = self.mvp[0][0] * x + self.mvp[0][1] * y + self.mvp[0][2] * z + self.mvp[0][3];
        let cy = self.mvp[1][0] * x + self.mvp[1][1] * y + self.mvp[1][2] * z + self.mvp[1][3];
        let cw = self.mvp[3][0] * x + self.mvp[3][1] * y + self.mvp[3][2] * z + self.mvp[3][3];
        if cw <= MINIMUM_PROJECTED_W {
            return None;
        }
        let ndc_x = cx / cw;
        let ndc_y = cy / cw;
        let sx = (ndc_x * 0.5 + 0.5) * self.width;
        let sy = (0.5 - ndc_y * 0.5) * self.height;
        Some(point(self.origin.x + px(sx as f32), self.origin.y + px(sy as f32)))
    }

    /// Projects a polygon of world points, returning `None` if any vertex is behind the near plane.
    #[must_use]
    pub fn project_polygon(&self, points: &[[f64; 3]]) -> Option<Vec<Point<Pixels>>> {
        points.iter().map(|&p| self.project(p)).collect()
    }
}

fn look_at(eye: [f64; 3], target: [f64; 3], up: [f64; 3]) -> [[f64; 4]; 4] {
    let f = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
    let s = normalize(cross(f, up));
    let u = cross(s, f);
    [
        [s[0], s[1], s[2], -dot(s, eye)],
        [u[0], u[1], u[2], -dot(u, eye)],
        [-f[0], -f[1], -f[2], dot(f, eye)],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let length = dot(v, v).sqrt().max(MINIMUM_VECTOR_LENGTH);
    [v[0] / length, v[1] / length, v[2] / length]
}

fn matrix4_multiply(a: [[f64; 4]; 4], b: [[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + a[r][3] * b[3][c];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn chunithm_air_height_matches_chusan_app_formulas() {
        // `h_c2s = 1.0` (`height = 16`) sits flush on the deck (`y = 0`), step bar at `+2.4`.
        assert!((chunithm_air_height_to_y(16) - 0.0).abs() < 1e-9);
        assert!((chunithm_air_crush_bar_y(16) - 2.4).abs() < 1e-9);
        // `h_c2s = 5.0` (`height = 80`): `(5.0 - 1.0) * 3.8935 * 16.0 = 249.184`.
        assert!((chunithm_air_height_to_y(80) - 249.184).abs() < 1e-6);
        assert!((chunithm_air_crush_bar_y(80) - 251.584).abs() < 1e-6);
    }

    #[test]
    fn judgment_line_projects_centered_in_lower_half_of_viewport() {
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(1920.0), px(1080.0)));
        let camera = Camera::new(bounds);
        let center = camera.project([0.0, 0.0, 0.0]).expect("origin is in front of camera");
        let left = camera.project([-FIELD_HALF_WIDTH, 0.0, 0.0]).expect("left edge visible");
        let right = camera.project([FIELD_HALF_WIDTH, 0.0, 0.0]).expect("right edge visible");
        let far = camera.project([0.0, 0.0, -4096.0]).expect("far center visible");

        // Center X is 960, left/right are symmetric and inside [0, 1920].
        assert!((f32::from(center.x) - 960.0).abs() < 1.0);
        assert!(f32::from(left.x) > 0.0 && f32::from(right.x) < 1920.0);
        assert!((f32::from(left.x) + f32::from(right.x) - 1920.0).abs() < 1.0);
        // Judgment line sits in the lower half, far end sits above it.
        assert!(f32::from(center.y) > 540.0 && f32::from(center.y) < 1080.0);
        assert!(f32::from(far.y) < f32::from(center.y));
    }
}
