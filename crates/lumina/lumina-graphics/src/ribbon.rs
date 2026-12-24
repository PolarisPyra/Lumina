//! Joins the segments of a camera-facing ribbon with mitered corners.

use crate::raster::TraceSegment;

/// Shortest cross product of segment and view direction that still gives a perpendicular.
const MINIMUM_CROSS_LENGTH: f32 = 1e-4;
/// Cosine between two perpendiculars below which a corner folds back too far to miter.
const FOLDBACK_COSINE: f32 = -0.2;
/// Shortest sum of two perpendiculars that still gives a miter direction.
const MINIMUM_MITER_LENGTH: f32 = 1e-4;
/// Lower limit of the cosine a miter is lengthened by.
const MINIMUM_MITER_COSINE: f32 = 0.5;
/// Longest miter, in half widths of the ribbon.
const MAXIMUM_MITER_HALF_WIDTHS: f32 = 2.0;
/// Squared distance below which the ends of two segments count as the same joint.
const JOINT_DISTANCE_SQUARED: f32 = 1e-2;
/// Fewest segments that can close to a loop.
const MINIMUM_LOOP_SEGMENTS: usize = 3;

#[inline]
#[must_use]
pub fn distance_squared3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let delta_x = a[0] - b[0];
    let delta_y = a[1] - b[1];
    let delta_z = a[2] - b[2];
    delta_x * delta_x + delta_y * delta_y + delta_z * delta_z
}

#[inline]
#[must_use]
pub fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Computes camera-facing unit perpendicular `normalize(cross(seg_dir, view_dir))` for an
/// Air-Crush trace ribbon from the active camera eye, preserving `(±1, 0, 0)` for Z-running traces
/// while giving horizontal XY-plane strokes full perpendicular thickness.
#[inline]
#[must_use]
pub fn air_trace_unit_perpendicular(p0: [f32; 3], p1: [f32; 3], eye: [f32; 3]) -> [f32; 3] {
    let segment = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let view = [
        f32::midpoint(p0[0], p1[0]) - eye[0],
        f32::midpoint(p0[1], p1[1]) - eye[1],
        f32::midpoint(p0[2], p1[2]) - eye[2],
    ];
    let cx = segment[1] * view[2] - segment[2] * view[1];
    let cy = segment[2] * view[0] - segment[0] * view[2];
    let cz = segment[0] * view[1] - segment[1] * view[0];
    let length = (cx * cx + cy * cy + cz * cz).sqrt();
    if length > MINIMUM_CROSS_LENGTH {
        let inverse = 1.0 / length;
        [cx * inverse, cy * inverse, cz * inverse]
    } else {
        [1.0, 0.0, 0.0]
    }
}

/// Computes mitered joint half-width offset between two consecutive trace perpendiculars.
/// Returns `Some(miter_offset)` (clamped to `<= 2.0 * half_width`) when the corner can be seamlessly
/// mitered, or `None` when an extreme foldback (`dot < -0.2`) needs a bevel fill instead.
#[inline]
#[must_use]
pub fn air_trace_miter_offset(perpendicular_a: [f32; 3], perpendicular_b: [f32; 3], half_width: f32) -> Option<[f32; 3]> {
    if dot3(perpendicular_a, perpendicular_b) < FOLDBACK_COSINE {
        return None;
    }
    let sx = perpendicular_a[0] + perpendicular_b[0];
    let sy = perpendicular_a[1] + perpendicular_b[1];
    let sum_z = perpendicular_a[2] + perpendicular_b[2];
    let length = (sx * sx + sy * sy + sum_z * sum_z).sqrt();
    if length <= MINIMUM_MITER_LENGTH {
        return None;
    }
    let m = [sx / length, sy / length, sum_z / length];
    let denominator = dot3(m, perpendicular_b).max(MINIMUM_MITER_COSINE);
    let scale = (half_width / denominator).min(MAXIMUM_MITER_HALF_WIDTHS * half_width);
    Some([m[0] * scale, m[1] * scale, m[2] * scale])
}

/// Applies seamless mitered joints across consecutive connected segments (and closing seam if looped),
/// populating `bevels` with any bevel-fill triangles needed for extreme hairpin corners (`dot < -0.2`).
pub fn apply_trace_miters(
    segments: &mut [TraceSegment],
    half_width: f32,
    bevels: &mut Vec<([f32; 3], [f32; 3], [f32; 3])>,
) {
    bevels.clear();
    let n = segments.len();
    if n < 2 {
        return;
    }
    let mut join = |a: &mut TraceSegment, b: &mut TraceSegment| {
        if distance_squared3(a.p1, b.p0) >= JOINT_DISTANCE_SQUARED {
            return;
        }
        if let Some(m) = air_trace_miter_offset(a.perpendicular, b.perpendicular, half_width) {
            a.offset1 = m;
            b.offset0 = m;
        } else {
            let p = a.p1;
            bevels.push((
                p,
                [p[0] + a.offset1[0], p[1] + a.offset1[1], p[2] + a.offset1[2]],
                [p[0] + b.offset0[0], p[1] + b.offset0[1], p[2] + b.offset0[2]],
            ));
            bevels.push((
                p,
                [p[0] - a.offset1[0], p[1] - a.offset1[1], p[2] - a.offset1[2]],
                [p[0] - b.offset0[0], p[1] - b.offset0[1], p[2] - b.offset0[2]],
            ));
        }
    };
    for i in 0..n - 1 {
        let (left, right) = segments.split_at_mut(i + 1);
        join(&mut left[i], &mut right[0]);
    }
    if n >= MINIMUM_LOOP_SEGMENTS {
        let (first_slice, rest) = segments.split_at_mut(1);
        join(&mut rest[rest.len() - 1], &mut first_slice[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn air_trace_mitered_joints_are_seamless_and_clamped() {
        let half_width = 14.0_f32;
        let eye = [0.0, 850.0, 850.0];
        // Standard Z-running trace: perpendicular stays purely along world X.
        let p_z = air_trace_unit_perpendicular([0.0, 233.0, -500.0], [0.0, 233.0, -1500.0], eye);
        assert!((p_z[0].abs() - 1.0).abs() < 1e-3);
        assert!(p_z[1].abs() < 1e-3 && p_z[2].abs() < 1e-3);

        // Horizontal XY-plane bar: perpendicular is in YZ instead of collapsing along X.
        let p_h = air_trace_unit_perpendicular([-256.0, 291.25, -1000.0], [256.0, 291.25, -1000.0], eye);
        assert!(p_h[0].abs() < 1e-3);
        assert!(p_h[1].abs() > 0.85);

        // Degenerate zero-length segment falls back cleanly to `[1, 0, 0]`.
        assert_eq!(air_trace_unit_perpendicular([0.0, 200.0, -500.0], [0.0, 200.0, -500.0], eye), [1.0, 0.0, 0.0]);

        // Seamless 90-degree corner: shared vertex offsets match bit-for-bit and stay <= 2*hw.
        let a0 = [-100.0, 200.0, -1000.0];
        let corner = [100.0, 200.0, -1000.0];
        let b1 = [100.0, 380.0, -1000.0];
        let pa = air_trace_unit_perpendicular(a0, corner, eye);
        let pb = air_trace_unit_perpendicular(corner, b1, eye);
        let mut segments = vec![
            TraceSegment { p0: a0, p1: corner, perpendicular: pa, offset0: [pa[0] * half_width, pa[1] * half_width, pa[2] * half_width], offset1: [pa[0] * half_width, pa[1] * half_width, pa[2] * half_width] },
            TraceSegment { p0: corner, p1: b1, perpendicular: pb, offset0: [pb[0] * half_width, pb[1] * half_width, pb[2] * half_width], offset1: [pb[0] * half_width, pb[1] * half_width, pb[2] * half_width] },
        ];
        let mut bevels = Vec::new();
        apply_trace_miters(&mut segments, half_width, &mut bevels);
        assert!(bevels.is_empty(), "90-degree corner should miter cleanly without bevels");
        assert_eq!(segments[0].offset1, segments[1].offset0, "shared corner vertices must match identically");
        let miter_length = dot3(segments[0].offset1, segments[0].offset1).sqrt();
        assert!(miter_length >= half_width && miter_length <= 2.0 * half_width + 1e-3, "miter length {miter_length} out of bounds");
    }
}
