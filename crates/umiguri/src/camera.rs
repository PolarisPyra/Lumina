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

/// Vertical Z-slant ratio (`j(y) = -75 / 233 * y`, `game_pretty.js` line 5827).
#[must_use]
pub fn slant_j(y: f64) -> f64 {
    (-75.0 / 233.0) * y
}

/// Converts a `margrete-model` AIR height (`0..=360`, where `80` = standard height `G0 = 8`)
/// to UMIGURI world Y (`466 * G0 / 16`).
#[must_use]
pub fn air_height_to_y(height: i32) -> f64 {
    AIR_SCALE_Y * (f64::from(height) / 160.0)
}

/// Converts a `margrete-model` AIR height (`16` = `.c2s` height `1.0`, `80` = `5.0`) to CHUNITHM's
/// exact world Y at Lumina's `16x` playfield scale (`chusanApp.exe:0x00b52890`:
/// `(h_c2s - 1.0) * 3.8935 * 16.0 = (height / 16.0 - 1.0) * 62.296`).
#[must_use]
pub fn chu_air_height_to_y(height: i32) -> f64 {
    ((f64::from(height) / 16.0) - 1.0) * 62.296
}

/// Converts a `margrete-model` AIR-CRUSH step height to CHUNITHM's exact AirLadder step bar Y
/// (`chusanApp.exe:0x00b528b0`: `((h_c2s - 1.0) * 3.8935 + 0.15) * 16.0`).
#[must_use]
pub fn chu_air_crush_bar_y(height: i32) -> f64 {
    chu_air_height_to_y(height) + 2.4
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

/// 4x4 column-major projection-view matrix for UMIGURI's 3D playfield.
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
        let ref_aspect = VIEWPORT_WIDTH / VIEWPORT_HEIGHT;

        let base_f = 1.0 / (45.0_f64.to_radians() * 0.5).tan();
        // Keep horizontal FOV at least as wide as 16:9 so all 16 lanes fit in narrow side panes.
        let fy = if aspect < ref_aspect { base_f * (aspect / ref_aspect) } else { base_f };
        let fx = fy / aspect;

        let near = 0.1_f64;
        let far = FIELD_Z_SPAN;
        let proj = [
            [fx, 0.0, 0.0, 0.0],
            [0.0, fy, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];

        // lookAt(eye=(0, 850, 850), target=(0, -290, -1536), up=(0, 1, 0)) * translate(0, 0, -6)
        let view = look_at([0.0, 850.0, 850.0], [0.0, -290.0, -1536.0], [0.0, 1.0, 0.0]);
        let translate = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, -6.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let mv = mat4_mul(view, translate);
        let mvp = mat4_mul(proj, mv);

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
        if cw <= 0.1 {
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
    pub fn project_poly(&self, pts: &[[f64; 3]]) -> Option<Vec<Point<Pixels>>> {
        pts.iter().map(|&p| self.project(p)).collect()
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
    let len = dot(v, v).sqrt().max(1e-12);
    [v[0] / len, v[1] / len, v[2] / len]
}

fn mat4_mul(a: [[f64; 4]; 4], b: [[f64; 4]; 4]) -> [[f64; 4]; 4] {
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
    fn chu_air_height_matches_chusan_app_formulas() {
        // `h_c2s = 1.0` (`height = 16`) sits flush on the deck (`y = 0`), step bar at `+2.4`.
        assert!((chu_air_height_to_y(16) - 0.0).abs() < 1e-9);
        assert!((chu_air_crush_bar_y(16) - 2.4).abs() < 1e-9);
        // `h_c2s = 5.0` (`height = 80`): `(5.0 - 1.0) * 3.8935 * 16.0 = 249.184`.
        assert!((chu_air_height_to_y(80) - 249.184).abs() < 1e-6);
        assert!((chu_air_crush_bar_y(80) - 251.584).abs() < 1e-6);
    }

    #[test]
    fn judgment_line_projects_centered_in_lower_half_of_viewport() {
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(1920.0), px(1080.0)));
        let cam = Camera::new(bounds);
        let center = cam.project([0.0, 0.0, 0.0]).expect("origin is in front of camera");
        let left = cam.project([-FIELD_HALF_WIDTH, 0.0, 0.0]).expect("left edge visible");
        let right = cam.project([FIELD_HALF_WIDTH, 0.0, 0.0]).expect("right edge visible");
        let far = cam.project([0.0, 0.0, -4096.0]).expect("far center visible");

        // Center X is 960, left/right are symmetric and inside [0, 1920].
        assert!((f32::from(center.x) - 960.0).abs() < 1.0);
        assert!(f32::from(left.x) > 0.0 && f32::from(right.x) < 1920.0);
        assert!((f32::from(left.x) + f32::from(right.x) - 1920.0).abs() < 1.0);
        // Judgment line sits in the lower half, far end sits above it.
        assert!(f32::from(center.y) > 540.0 && f32::from(center.y) < 1080.0);
        assert!(f32::from(far.y) < f32::from(center.y));
    }
}
