//! `SglSolid` (node `106`) meshes, built the way `chusanApp.exe` builds them.
//!
//! The node ctor reads the data block below; slot 4 (`0x1519240`) jumps to a builder per
//! kind and, each frame, to a refresher that rewrites vertex colours (and UVs) when the
//! node's material or texture resource is dirty. Version-5 data (every retail node) builds a
//! non-indexed vertex buffer (`0x44bfc4`) drawn as a triangle list or strip.

#![allow(clippy::manual_midpoint, reason = "sums mirror the exe's arithmetic")]

use super::particle2d::{cos16, sin16};

/// Degrees to 16-bit angle units.
const DEGREES_TO_ANGLE: f32 = f32::from_bits(0x4336_0b61);
/// Lengths and squared lengths below this count as zero.
const EPSILON: f32 = 1e-7;
/// One full turn in 16-bit angle units.
const FULL_TURN_ANGLE: i32 = 0x10000;

/// Corners of a triangle in a triangle list.
const VERTICES_PER_TRIANGLE: u32 = 3;
/// Indices one strip triangle expands to.
const INDICES_PER_TRIANGLE: usize = 3;

/// [`SolidParameters::kind`] values.
mod solid_kind {
    pub const SPHERE: u32 = 0;
    pub const BOX: u32 = 1;
    pub const CYLINDER: u32 = 3;
    pub const RING: u32 = 4;
}

/// Box mesh layout and its UV modes.
mod cuboid_layout {
    pub const FACES: usize = 6;
    pub const VERTICES_PER_FACE: usize = 6;
    pub const VERTICES: usize = 36;

    /// UV mode: every face has its own cell of a grid three cells wide.
    pub const UV_MODE_THREE_COLUMN_GRID: i32 = 1;
    pub const THREE_COLUMN_GRID_COLUMNS: usize = 3;
    pub const THREE_COLUMN_GRID_CELL: f32 = 1.0 / 3.0_f32;

    /// UV mode: every face has its own cell of a grid four cells wide.
    pub const UV_MODE_FOUR_COLUMN_GRID: i32 = 2;
    pub const FOUR_COLUMN_GRID_COLUMN_MASK: usize = 3;
    /// Face number to row: a shift by two divides by the four columns.
    pub const FOUR_COLUMN_GRID_ROW_SHIFT: usize = 2;
    pub const FOUR_COLUMN_GRID_CELL: f32 = 0.25;
}

/// Cylinder mesh layout and its UV modes.
mod cylinder_layout {
    pub const SIDE_VERTICES_PER_SEGMENT: usize = 6;
    pub const CAP_VERTICES_PER_SEGMENT: usize = 6;
    pub const SIDE_AND_CAP_VERTICES_PER_SEGMENT: usize = 12;
    /// Cap vertices before this many per segment get the top colour, the rest the bottom one.
    pub const TOP_COLOR_END_PER_SEGMENT: usize = 9;

    /// UV mode: every cap triangle has its centre at the middle of the texture.
    pub const UV_MODE_SHARED_CAP_CENTER: i32 = 0;
    /// UV mode: the side fills the lower half of the texture and the caps are two discs above it.
    pub const UV_MODE_CAP_DISCS: i32 = 2;
    pub const CAP_DISC_RADIUS: f32 = 0.25;
    pub const CAP_DISC_CENTER_V: f32 = 0.25;
    pub const TOP_CAP_DISC_CENTER_U: f32 = 0.25;
    pub const BOTTOM_CAP_DISC_CENTER_U: f32 = 0.75;
}

/// Ring mesh layout and its UV modes.
mod ring_layout {
    /// UV mode: U runs along the ring, V across it; other modes project the ring from above.
    pub const UV_MODE_LINEAR: i32 = 1;
    /// With the chord midpoints between the segment ends.
    pub const LINEAR_VERTICES_PER_SEGMENT: usize = 6;
    pub const PROJECTED_VERTICES_PER_SEGMENT: usize = 4;
}

/// `SglSolid` data block (`data_p`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidParameters {
    /// `+0x00`: `5` in all retail data (`6` takes an indexed path not modelled here).
    pub version: u32,
    /// `+0x04`: `0` sphere, `1` box, `3` cylinder, `4` ring (`2`, `5` unused in retail).
    pub kind: u32,
    /// `+0x08..+0x14`.
    pub parameters: [f32; 4],
    /// `+0x1c`/`+0x20`: cylinder top/bottom vertex alpha.
    pub alpha: [u8; 2],
    /// `+0x24`: UV layout.
    pub uv_mode: i32,
    /// `+0x2c`: bit 0 adds cylinder caps.
    pub caps: bool,
    /// `+0x30`: bit 1 gives the cylinder smooth normals.
    pub smooth: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Factor on the material colour the refresher writes (`[1; 4]` except cylinder alpha).
    pub color: [f32; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct SolidMesh {
    pub vertices: Vec<SolidVertex>,
    /// Triangle strip (`0x44bfc4` prim flag `1`) rather than a list.
    pub strip: bool,
}

impl SolidMesh {
    /// Triangle indices for the vertex buffer.
    #[must_use]
    pub fn indices(&self) -> Vec<u32> {
        let n = self.vertices.len() as u32;
        if !self.strip {
            return (0..n - n % VERTICES_PER_TRIANGLE).collect();
        }
        let mut out = Vec::with_capacity(n.saturating_sub(2) as usize * INDICES_PER_TRIANGLE);
        for i in 0..n.saturating_sub(2) {
            if i % 2 == 0 {
                out.extend_from_slice(&[i, i + 1, i + 2]);
            } else {
                out.extend_from_slice(&[i + 1, i, i + 2]);
            }
        }
        out
    }
}

/// `(1/n, angle)`: `full/n` degrees, wrapped by integer division when above `360`, in
/// 16-bit angle units.
fn step(n: i32, full: f32) -> (f32, i32) {
    let inverse = 1.0 / n as f32;
    let mut a = inverse * full;
    if a > 360.0 {
        a -= ((a as i32) / 360) as f32 * 360.0;
    }
    (inverse, (a * DEGREES_TO_ANGLE) as i32)
}

/// The builders' normalisation: left as is when the squared length is within `1e-7` of `0`
/// or `1`.
fn normalized(v: [f32; 3]) -> [f32; 3] {
    let l2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if l2.abs() < EPSILON || (l2 - 1.0).abs() < EPSILON {
        return v;
    }
    let inverse = 1.0 / l2.sqrt();
    [v[0] * inverse, v[1] * inverse, v[2] * inverse]
}

fn vertex(position: [f32; 3], normal: [f32; 3], uv: [f32; 2]) -> SolidVertex {
    SolidVertex { position, normal, uv, color: [1.0; 4] }
}

/// Builds the mesh; `None` where the game builds nothing (bad counts, ring radii, kinds it
/// has no builder for here).
#[must_use]
pub fn build(p: &SolidParameters) -> Option<SolidMesh> {
    match p.kind {
        solid_kind::SPHERE => sphere(p),
        solid_kind::BOX => Some(cuboid(p)),
        solid_kind::CYLINDER => cylinder(p),
        solid_kind::RING => ring(p),
        _ => None,
    }
}

/// Kind `0` (`0x1520470`): one strip of `n` columns of `2m` vertices, even columns pole to
/// pole downwards, odd ones upwards (angles mirrored from `0x10000`).
fn sphere(p: &SolidParameters) -> Option<SolidMesh> {
    let r = p.parameters[0];
    let m = p.parameters[1] as i32;
    let n = p.parameters[2] as i32;
    if m <= 0 || n <= 0 {
        return None;
    }
    let (inverse_n, longitude_step) = step(n, 360.0);
    let (inverse_m, latitude_step) = step(m, 180.0);
    let per = 2 * m as usize;
    let mut vertices = vec![vertex([0.0; 3], [0.0; 3], [0.0; 2]); per * n as usize];
    let half = inverse_n * 0.5;
    let (mut u, mut longitude) = (0.0_f32, 0_i32);
    let mut down = true;
    for column in 0..n as usize {
        let base = per * column;
        let mid = half + u;
        let top = vertex([0.0, r, 0.0], [0.0, 1.0, 0.0], [mid, 0.0]);
        let bottom = vertex([0.0, -r, 0.0], [0.0, -1.0, 0.0], [mid, 1.0]);
        let (mut latitude, mut v) = if down { (0_i32, 0.0_f32) } else { (FULL_TURN_ANGLE, 1.0) };
        vertices[base] = if down { top } else { bottom };
        let u1 = u + inverse_n;
        let mut k = base + 1;
        while k < base + per - 1 {
            let (s, y);
            if down {
                latitude += latitude_step;
                s = sin16(latitude) * r;
                y = cos16(latitude) * r;
                v += inverse_m;
            } else {
                latitude -= latitude_step;
                s = -(sin16(latitude) * r);
                y = -(cos16(latitude) * r);
                v -= inverse_m;
            }
            let a = [sin16(longitude) * s, y, cos16(longitude) * s];
            let b = [sin16(longitude + longitude_step) * s, y, cos16(longitude + longitude_step) * s];
            let (first, second) = if down { ((a, u), (b, u1)) } else { ((b, u1), (a, u)) };
            vertices[k] = vertex(first.0, normalized(first.0), [first.1, v]);
            vertices[k + 1] = vertex(second.0, normalized(second.0), [second.1, v]);
            k += 2;
        }
        vertices[base + per - 1] = if down { bottom } else { top };
        down = !down;
        longitude += longitude_step;
        u += inverse_n;
    }
    Some(SolidMesh { vertices, strip: true })
}

/// Kind `1` (`0x151aee0`): 36-vertex list, six faces of two triangles.
fn cuboid(p: &SolidParameters) -> SolidMesh {
    let (x, y, z) = (p.parameters[0] * 0.5, p.parameters[1] * 0.5, p.parameters[2] * 0.5);
    let faces: [([f32; 3], [[f32; 3]; cuboid_layout::VERTICES_PER_FACE]); cuboid_layout::FACES] = [
        ([0.0, 1.0, 0.0], [[-x, y, -z], [-x, y, z], [x, y, -z], [x, y, -z], [-x, y, z], [x, y, z]]),
        ([0.0, 0.0, 1.0], [[-x, y, z], [-x, -y, z], [x, y, z], [x, y, z], [-x, -y, z], [x, -y, z]]),
        ([0.0, -1.0, 0.0], [[-x, -y, z], [-x, -y, -z], [x, -y, z], [x, -y, z], [-x, -y, -z], [x, -y, -z]]),
        ([-1.0, 0.0, 0.0], [[-x, y, -z], [-x, -y, -z], [-x, y, z], [-x, y, z], [-x, -y, -z], [-x, -y, z]]),
        ([0.0, 0.0, -1.0], [[x, y, -z], [x, -y, -z], [-x, y, -z], [-x, y, -z], [x, -y, -z], [-x, -y, -z]]),
        ([1.0, 0.0, 0.0], [[x, y, z], [x, -y, z], [x, y, -z], [x, y, -z], [x, -y, z], [x, -y, -z]]),
    ];
    let mut vertices = Vec::with_capacity(cuboid_layout::VERTICES);
    for (f, (n, ps)) in faces.iter().enumerate() {
        let (u0, v0, s) = match p.uv_mode {
            cuboid_layout::UV_MODE_THREE_COLUMN_GRID => {
                let s = cuboid_layout::THREE_COLUMN_GRID_CELL;
                ((f % cuboid_layout::THREE_COLUMN_GRID_COLUMNS) as f32 * s, (f / cuboid_layout::THREE_COLUMN_GRID_COLUMNS) as f32 * s, s)
            }
            cuboid_layout::UV_MODE_FOUR_COLUMN_GRID => (((f & cuboid_layout::FOUR_COLUMN_GRID_COLUMN_MASK) as f32) * cuboid_layout::FOUR_COLUMN_GRID_CELL, ((f >> cuboid_layout::FOUR_COLUMN_GRID_ROW_SHIFT) as f32) * cuboid_layout::FOUR_COLUMN_GRID_CELL, cuboid_layout::FOUR_COLUMN_GRID_CELL),
            _ => (0.0, 0.0, 1.0),
        };
        let uvs = [[u0, v0], [u0, v0 + s], [u0 + s, v0], [u0 + s, v0], [u0, v0 + s], [u0 + s, v0 + s]];
        for (position, uv) in ps.iter().zip(uvs) {
            vertices.push(vertex(*position, *n, uv));
        }
    }
    SolidMesh { vertices, strip: false }
}

/// Kind `3` (`0x151ca90`): `6n` side vertices (`12n` with caps) as a list, starting at
/// `(0, r)` and closing exactly on it. Colours as the refresher `0x1521530` leaves them.
fn cylinder(p: &SolidParameters) -> Option<SolidMesh> {
    let r = p.parameters[0];
    let full_height = p.parameters[1];
    let h = full_height * 0.5;
    let n = p.parameters[2] as i32;
    if n <= 0 {
        return None;
    }
    let (inverse, dang) = step(n, 360.0);
    let nn = n as usize;
    let count = if p.caps { cylinder_layout::SIDE_AND_CAP_VERTICES_PER_SEGMENT * nn } else { cylinder_layout::SIDE_VERTICES_PER_SEGMENT * nn };
    let mut vertices = vec![vertex([0.0; 3], [0.0; 3], [0.0; 2]); count];
    let t = r / (r + r + full_height);
    let (mut px, mut pz) = (0.0_f32, r);
    let mut previous_n = [0.0_f32, 0.0, 1.0];
    let (mut u0, mut angle) = (0.0_f32, dang);
    let mut a0 = 0_i32;
    for i in 0..nn {
        let last = i + 1 == nn;
        let (qx, qz) = if last { (0.0, r) } else { (sin16(angle) * r, cos16(angle) * r) };
        let a1 = if last { 0 } else { angle };
        let (np, nq) = if p.smooth {
            let nq = normalized([qx, 0.0, qz]);
            (previous_n, nq)
        } else {
            let f = normalized([(px + qx) * 0.5, 0.0, (pz + qz) * 0.5]);
            (f, f)
        };
        let u1 = if last { 1.0 } else { u0 + inverse };
        let side_uv = if p.uv_mode == cylinder_layout::UV_MODE_CAP_DISCS {
            [[u0, 0.5], [u0, 1.0], [u1, 0.5], [u1, 0.5], [u0, 1.0], [u1, 1.0]]
        } else {
            [[u0, t], [u0, 1.0 - t], [u1, t], [u1, t], [u0, 1.0 - t], [u1, 1.0 - t]]
        };
        let b = cylinder_layout::SIDE_VERTICES_PER_SEGMENT * i;
        vertices[b] = vertex([px, h, pz], np, side_uv[0]);
        vertices[b + 1] = vertex([px, -h, pz], np, side_uv[1]);
        vertices[b + 2] = vertex([qx, h, qz], nq, side_uv[2]);
        vertices[b + 3] = vertex([qx, h, qz], nq, side_uv[3]);
        vertices[b + 4] = vertex([px, -h, pz], np, side_uv[4]);
        vertices[b + 5] = vertex([qx, -h, qz], nq, side_uv[5]);
        if p.caps {
            let cap_uv = if p.uv_mode == cylinder_layout::UV_MODE_CAP_DISCS {
                let (s0, c0, s1, c1) = (sin16(a0), cos16(a0), sin16(a1), cos16(a1));
                [
                    [cylinder_layout::TOP_CAP_DISC_CENTER_U, cylinder_layout::CAP_DISC_CENTER_V],
                    [(s0 + 1.0) * cylinder_layout::CAP_DISC_RADIUS, (c0 + 1.0) * cylinder_layout::CAP_DISC_RADIUS],
                    [(s1 + 1.0) * cylinder_layout::CAP_DISC_RADIUS, (c1 + 1.0) * cylinder_layout::CAP_DISC_RADIUS],
                    [cylinder_layout::BOTTOM_CAP_DISC_CENTER_U, cylinder_layout::CAP_DISC_CENTER_V],
                    [s1 * cylinder_layout::CAP_DISC_RADIUS + cylinder_layout::BOTTOM_CAP_DISC_CENTER_U, (c1 + 1.0) * cylinder_layout::CAP_DISC_RADIUS],
                    [s0 * cylinder_layout::CAP_DISC_RADIUS + cylinder_layout::BOTTOM_CAP_DISC_CENTER_U, (c0 + 1.0) * cylinder_layout::CAP_DISC_RADIUS],
                ]
            } else {
                let mid = if p.uv_mode == cylinder_layout::UV_MODE_SHARED_CAP_CENTER { 0.5 } else { (u0 + u1) * 0.5 };
                [[mid, 0.0], [u0, t], [u1, t], [mid, 1.0], [u1, 1.0 - t], [u0, 1.0 - t]]
            };
            let up = [0.0, 1.0, 0.0];
            let dn = [0.0, -1.0, 0.0];
            let c = cylinder_layout::SIDE_VERTICES_PER_SEGMENT * nn + cylinder_layout::CAP_VERTICES_PER_SEGMENT * i;
            vertices[c] = vertex([0.0, h, 0.0], up, cap_uv[0]);
            vertices[c + 1] = vertex([px, h, pz], up, cap_uv[1]);
            vertices[c + 2] = vertex([qx, h, qz], up, cap_uv[2]);
            vertices[c + 3] = vertex([0.0, -h, 0.0], dn, cap_uv[3]);
            vertices[c + 4] = vertex([qx, -h, qz], dn, cap_uv[4]);
            vertices[c + 5] = vertex([px, -h, pz], dn, cap_uv[5]);
        }
        previous_n = nq;
        (px, pz) = (qx, qz);
        u0 += inverse;
        a0 = angle;
        angle += dang;
    }
    // `0x1521530`: top/bottom colour is `(alpha << 24 | 0xffffff)` times the material colour
    // (`0x14cc210` op 4); sides by vertex role, caps by a layout that does not match them.
    let top = [1.0, 1.0, 1.0, f32::from(p.alpha[0]) / 255.0];
    let bot = [1.0, 1.0, 1.0, f32::from(p.alpha[1]) / 255.0];
    for i in 0..nn {
        for (k, c) in [top, bot, top, top, bot, bot].into_iter().enumerate() {
            vertices[cylinder_layout::SIDE_VERTICES_PER_SEGMENT * i + k].color = c;
        }
    }
    if p.caps {
        for (j, v) in vertices.iter_mut().enumerate().skip(cylinder_layout::SIDE_VERTICES_PER_SEGMENT * nn) {
            v.color = if j < cylinder_layout::TOP_COLOR_END_PER_SEGMENT * nn { top } else { bot };
        }
    }
    Some(SolidMesh { vertices, strip: false })
}

/// Kind `4` (`0x151f2b0`): flat ring in XZ as a strip, `6` vertices a segment in UV mode
/// `1` (chord midpoints between) and `4` otherwise.
fn ring(p: &SolidParameters) -> Option<SolidMesh> {
    let (ri, ro) = (p.parameters[0], p.parameters[1]);
    let n = p.parameters[2] as i32;
    if ro < EPSILON || ri >= ro || n <= 0 {
        return None;
    }
    let (_, dang) = step(n, 360.0);
    let nn = n as usize;
    let linear = p.uv_mode == ring_layout::UV_MODE_LINEAR;
    let per = if linear { ring_layout::LINEAR_VERTICES_PER_SEGMENT } else { ring_layout::PROJECTED_VERTICES_PER_SEGMENT };
    let up = [0.0, 1.0, 0.0];
    let s = 1.0 / (ro + ro);
    let polar = |a: i32, radius: f32| [sin16(a) * s * radius + 0.5, cos16(a) * s * radius + 0.5];
    let point = |a: i32, radius: f32| [sin16(a) * radius, 0.0, cos16(a) * radius];
    let us = p.parameters[3] / n as f32;
    let mut vertices = Vec::with_capacity(per * nn);
    for i in 0..nn {
        let a = i as i32 * dang;
        let b = if i + 1 == nn { 0 } else { a + dang };
        let (pi, po, qi, qo) = (point(a, ri), point(a, ro), point(b, ri), point(b, ro));
        if linear {
            let mi = [(pi[0] + qi[0]) * 0.5, 0.0, (pi[2] + qi[2]) * 0.5];
            let mo = [(po[0] + qo[0]) * 0.5, 0.0, (po[2] + qo[2]) * 0.5];
            let fi = i as f32;
            vertices.push(vertex(pi, up, [fi * us, 0.0]));
            vertices.push(vertex(po, up, [fi * us, 1.0]));
            vertices.push(vertex(mi, up, [(fi + 0.5) * us, 0.0]));
            vertices.push(vertex(mo, up, [(fi + 0.5) * us, 1.0]));
            vertices.push(vertex(qi, up, [(fi + 1.0) * us, 0.0]));
            vertices.push(vertex(qo, up, [(fi + 1.0) * us, 1.0]));
        } else {
            vertices.push(vertex(pi, up, polar(a, ri)));
            vertices.push(vertex(po, up, polar(a, ro)));
            vertices.push(vertex(qi, up, polar(b, ri)));
            vertices.push(vertex(qo, up, polar(b, ro)));
        }
    }
    Some(SolidMesh { vertices, strip: true })
}

/// Ring UV refresh `0x1521f90`: once a Mom set the texture rect, every UV becomes
/// `lo + uv * (hi - lo)` from its build value.
#[must_use]
pub fn ring_rectangle_uv(uv: [f32; 2], rectangle: [f32; 4]) -> [f32; 2] {
    [rectangle[0] + uv[0] * (rectangle[2] - rectangle[0]), rectangle[1] + uv[1] * (rectangle[3] - rectangle[1])]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parameters(kind: u32, parameters: [f32; 4], uv_mode: i32) -> SolidParameters {
        SolidParameters { version: 5, kind, parameters, alpha: [0xff, 0xff], uv_mode, caps: false, smooth: false }
    }

    #[test]
    fn sphere_is_one_strip_of_alternating_columns() {
        let m = build(&parameters(0, [50.0, 32.0, 32.0, 10.0], 0)).unwrap();
        assert!(m.strip);
        assert_eq!(m.vertices.len(), 2 * 32 * 32);
        // Column 0 runs top to bottom, column 1 bottom to top.
        assert_eq!(m.vertices[0].position, [0.0, 50.0, 0.0]);
        assert_eq!(m.vertices[63].position, [0.0, -50.0, 0.0]);
        assert_eq!(m.vertices[64].position, [0.0, -50.0, 0.0]);
        assert_eq!(m.vertices[127].position, [0.0, 50.0, 0.0]);
        assert_eq!(m.vertices[0].uv, [0.5 / 32.0, 0.0]);
        for v in &m.vertices {
            let l = (v.position[0].powi(2) + v.position[1].powi(2) + v.position[2].powi(2)).sqrt();
            assert!((l - 50.0).abs() < 0.05, "{v:?}");
        }
        // Column 1 starts at the bottom and its left edge is column 0's right edge.
        assert_eq!(m.vertices[66].position, m.vertices[62].position);
    }

    #[test]
    fn box_has_six_faces() {
        let m = build(&parameters(1, [50.0, 30.0, 0.0, 0.0], 0)).unwrap();
        assert!(!m.strip);
        assert_eq!(m.vertices.len(), 36);
        assert_eq!(m.vertices[0].position, [-25.0, 15.0, -0.0]);
        assert_eq!(m.vertices[5].uv, [1.0, 1.0]);
        assert_eq!(m.indices().len(), 36);
        let m2 = build(&parameters(1, [2.0, 2.0, 2.0, 0.0], 2)).unwrap();
        assert_eq!(m2.vertices[6 * 5].uv, [0.25, 0.25]);
    }

    #[test]
    fn cylinder_mode2_uvs_and_closure() {
        let m = build(&parameters(3, [1000.0, 8.0, 128.0, 10.0], 2)).unwrap();
        assert_eq!(m.vertices.len(), 6 * 128);
        assert_eq!(m.vertices[0].position, [0.0, 4.0, 1000.0]);
        assert_eq!(m.vertices[0].uv, [0.0, 0.5]);
        assert_eq!(m.vertices[1].uv, [0.0, 1.0]);
        let last = 6 * 127;
        assert_eq!(m.vertices[last + 2].position, [0.0, 4.0, 1000.0]);
        assert_eq!(m.vertices[last + 2].uv[0], 1.0);
        let mut caps = parameters(3, [10.0, 4.0, 8.0, 0.0], 0);
        caps.caps = true;
        caps.alpha = [0xff, 0x00];
        let c = build(&caps).unwrap();
        assert_eq!(c.vertices.len(), 12 * 8);
        assert_eq!(c.vertices[1].color[3], 0.0);
        assert_eq!(c.vertices[6 * 8 + 3].color[3], 1.0);
        assert_eq!(c.vertices[9 * 8].color[3], 0.0);
    }

    /// Every retail `106` node parses to a version-5 solid the builders accept (set
    /// `LUMINA_CHUSAN_DATA`).
    #[test]
    #[ignore = "needs CHUNITHM data"]
    fn game_solids_build() {
        use crate::afnc::AfncNodeKind;
        let Ok(root) = std::env::var("LUMINA_CHUSAN_DATA") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let mut found = 0;
        while let Some(directory) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&directory) else { continue };
            for e in entries.flatten() {
                let path = e.path();
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().and_then(|x| x.to_str()) != Some("afb") {
                    continue;
                }
                let Ok(raw) = std::fs::read(&path) else { continue };
                let Some(scene) = crate::AfncScene::parse(&raw) else { continue };
                for node in scene.nodes.iter().filter(|n| n.node_type == 106) {
                    let AfncNodeKind::Solid(s) = &node.kind else { panic!("{} node {} not parsed", path.display(), node.index) };
                    assert_eq!(s.parameters.version, 5, "{}", path.display());
                    let mesh = build(&s.parameters).unwrap_or_else(|| panic!("{} {:?}", path.display(), s.parameters));
                    assert!(mesh.vertices.iter().all(|v| v.position.iter().chain(&v.uv).all(|x| x.is_finite())));
                    eprintln!("SOLID {} {:?} verts={}", path.display(), s.parameters, mesh.vertices.len());
                    found += 1;
                }
            }
        }
        assert!(found > 0);
    }

    #[test]
    fn ring_layouts() {
        let m = build(&parameters(4, [10.0, 12.0, 200.0, 0.0], 1)).unwrap();
        assert!(m.strip);
        assert_eq!(m.vertices.len(), 6 * 200);
        assert_eq!(m.vertices[0].position, [0.0, 0.0, 10.0]);
        assert_eq!(m.vertices[1].position, [0.0, 0.0, 12.0]);
        assert_eq!(m.vertices[6 * 199 + 4].position, m.vertices[0].position);
        assert_eq!(m.vertices[6].position, m.vertices[4].position);
        let p = build(&parameters(4, [1.0, 2.0, 4.0, 0.0], 0)).unwrap();
        assert_eq!(p.vertices.len(), 16);
        assert_eq!(p.vertices[1].uv, [0.5, 1.0]);
        assert!(build(&parameters(4, [2.0, 2.0, 4.0, 0.0], 0)).is_none());
    }
}
