//! `SglLocusBelt@star` (`t=103`) and `SglLocusFlag` (`t=102`) trails, ported from `chusanApp.exe`.
//!
//! Both keep a ring of past positions that shifts once per clock tick (the belt every game frame,
//! the flag whenever its `TimeRate`-scaled clock crosses an integer), resample it to
//! `segments + 1` points by linear interpolation or a Kochanek-Bartels spline, and submit a
//! triangle strip of two vertices per point (`D3DPT_TRIANGLESTRIP`, no culling).
//!
//! Belt: ctor `0x13430b0`, update `0x1343da0`, vertex build `0x13445e0`, draw `0x1343a20`.
//! Flag: ctor `0x1511e70`, update `0x1512c20`, vertex build `0x15134b0`, point transform
//! `0x1514250`, draw `0x1512ab0`. Spline: finalize `0x14cee80`, middle-key tangents
//! `0x14ce870`, eval `0x14ce370`, ease `0x14cf2a0`. All arithmetic is `f32` in the exe's order.

#![allow(clippy::needless_range_loop, clippy::manual_midpoint, reason = "indexed loops and sums mirror the exe's arithmetic")]

use crate::afnc::{AfncLocusBeltSpecification, AfncLocusFlagSpecification};

/// `0x195abc4`: lengths below this count as zero.
const EPSILON: f32 = 1.0e-7;
/// Degrees to 16-bit angle units.
const DEGREES_TO_ANGLE: f32 = 182.044_44;
/// 16-bit angle units in one turn.
const ANGLE_UNITS_PER_TURN: f32 = 65536.0;
/// The blue, green and red bytes of a `0xAABBGGRR` colour.
const COLOR_WITHOUT_ALPHA_MASK: u32 = 0x00ff_ffff;

/// How a trail is resampled between its past positions (`interpolation` of both specifications).
mod interpolation {
    pub const LINEAR: u32 = 0;
    pub const SPLINE: u32 = 1;
}

/// How a flag end spreads along the flag ([`crate::afnc::AfncLocusFlagEnd::spread`]).
mod flag_spread {
    pub const LINEAR: u32 = 1;
    pub const SINE: u32 = 2;
}

/// Fewest keys with a middle key; a shorter spline is a straight line.
const SPLINE_KEYS_WITH_MIDDLE: usize = 3;
/// Half the share of the first two segments that the end segment covers when keys are evenly
/// spaced; the end tangent is corrected by the difference to it.
const EVEN_KEY_SPACING_RATIO: f32 = 0.25;
/// Weight of the end segment's difference to half the two-segment chord in an end tangent.
const END_TANGENT_DIFFERENCE_WEIGHT: f32 = 1.5;

type V3 = [f32; 3];

/// One strip vertex: world position, colour (`0xAABBGGRR`), texture coordinate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripVertex {
    pub position: V3,
    pub color: u32,
    pub uv: [f32; 2],
}

/// `0x46804d`.
fn fraction(x: f32) -> f32 {
    x - x.floor()
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `sqrt(y² + x² + z²)`, the exe's summation order.
fn length_yxz(d: V3) -> f32 {
    (d[1] * d[1] + d[0] * d[0] + d[2] * d[2]).sqrt()
}

/// In-place normalise that leaves near-zero and already-unit vectors alone.
fn normalize_exe(v: &mut V3) {
    let l2 = v[1] * v[1] + v[0] * v[0] + v[2] * v[2];
    if l2.abs() >= EPSILON && (l2 - 1.0).abs() >= EPSILON {
        let inverse = 1.0 / l2.sqrt();
        *v = [v[0] * inverse, v[1] * inverse, v[2] * inverse];
    }
}

/// Kochanek-Bartels spline through `points` at `t = 0, 1, 2, ..` with tension, continuity,
/// bias and ease all zero, which is how both trails fill it (`0x45332d` with zero parameters).
struct Spline {
    p: Vec<V3>,
    tangents_in: Vec<V3>,
    tangents_out: Vec<V3>,
}

impl Spline {
    fn new(points: &[V3]) -> Self {
        let n = points.len();
        let mut s = Self { p: points.to_vec(), tangents_in: vec![[0.0; 3]; n], tangents_out: vec![[0.0; 3]; n] };
        let t = |i: usize| i as f32;
        if n < 2 {
            return s;
        }
        if n < SPLINE_KEYS_WITH_MIDDLE {
            // (1 - tension) with tension 0.
            let d = sub(points[1], points[0]);
            s.tangents_out[0] = d;
            s.tangents_in[1] = d;
            return s;
        }
        let last = n - 1;
        for i in 1..last {
            // 0x14ce870 with every factor (1 ± tension/continuity/bias) = 1.
            let (tp, tc, tn) = (t(i - 1), t(i), t(i + 1));
            let inverse = 1.0 / (tn - tp);
            let f_out = (tn - tc) * inverse;
            let f_in = (tc - tp) * inverse;
            for c in 0..3 {
                let a = points[i + 1][c] - points[i][c];
                let b = points[i][c] - points[i - 1][c];
                s.tangents_out[i][c] = (a * 1.0 + b * 1.0) * f_out;
                s.tangents_in[i][c] = (a * 1.0 + b * 1.0) * f_in;
            }
        }
        // Open-curve ends (0x14cee80, `+0x18 == 0`).
        let k0 = EVEN_KEY_SPACING_RATIO - (t(1) - t(0)) / ((t(2) - t(0)) * 2.0);
        for c in 0..3 {
            let d2 = points[2][c] - points[0][c];
            let h = d2 * 0.5;
            s.tangents_out[0][c] = (((points[1][c] - points[0][c]) - h) * END_TANGENT_DIFFERENCE_WEIGHT + k0 * d2 + h) * 1.0;
        }
        let kl = EVEN_KEY_SPACING_RATIO - (t(last) - t(last - 1)) / ((t(last) - t(last - 2)) * 2.0);
        for c in 0..3 {
            let d2 = points[last][c] - points[last - 2][c];
            let h = d2 * 0.5;
            s.tangents_in[last][c] = (((points[last][c] - points[last - 1][c]) - h) * END_TANGENT_DIFFERENCE_WEIGHT + kl * d2 + h) * 1.0;
        }
        s
    }

    /// 0x14ce370.
    fn evaluate(&self, tt: f32) -> V3 {
        let n = self.p.len();
        let last = n - 1;
        if tt < 0.0 {
            return self.p[0];
        }
        if tt > last as f32 {
            return self.p[last];
        }
        let mut i = 0;
        while i < last {
            if tt <= (i + 1) as f32 {
                break;
            }
            i += 1;
        }
        let i = i.min(last.saturating_sub(1));
        let t0 = i as f32;
        // Ease 0x14cf2a0 is the identity when both ease weights are 0.
        let u = (tt - t0) / ((i + 1) as f32 - t0);
        let u2 = u * u;
        let u3 = u2 * u;
        let h11 = u3 - u2;
        let h01 = u2 * 3.0 - (u3 + u3);
        let h00 = ((u3 + u3) - u2 * 3.0) + 1.0;
        let h10 = (u3 - (u2 + u2)) + u;
        let mut out = [0.0; 3];
        for (c, o) in out.iter_mut().enumerate() {
            *o = self.p[i + 1][c] * h01 + self.p[i][c] * h00 + self.tangents_out[i][c] * h10 + self.tangents_in[i + 1][c] * h11;
        }
        out
    }
}

/// Linear resample of `history[..filled]` to `destination[1..pts-1]` (both vertex builds).
fn resample_linear(history: &[V3], filled: usize, destination: &mut [V3], point_count: usize) {
    let denominator = (point_count - 1) as f32;
    for (i, d) in destination.iter_mut().enumerate().take(point_count - 1).skip(1) {
        let f = (i as f32 / denominator) * (filled - 1) as f32;
        let fr = fraction(f);
        let fl = f.floor() as usize;
        let inverse = 1.0 - fr;
        let (a, b) = (history[fl], history[fl + 1]);
        // The flag's two edges take separate exe branches that only reorder the x sum (same `f32`).
        *d = [inverse * a[0] + fr * b[0], a[1] * inverse + b[1] * fr, a[2] * inverse + b[2] * fr];
    }
}

/// Spline resample of `history[..filled]` to `destination[1..pts-1]`, `t` accumulating by
/// `(filled - 1) / (point_count - 1)`.
fn resample_spline(history: &[V3], filled: usize, destination: &mut [V3], point_count: usize) {
    let spline = Spline::new(&history[..filled]);
    let step = (filled - 1) as f32 / (point_count - 1) as f32;
    let mut t = step;
    for d in destination.iter_mut().take(point_count - 1).skip(1) {
        *d = spline.evaluate(t);
        t += step;
    }
}

/// Integer alpha scale of the exe: `(A * a) / 255` in signed 32-bit, placed in the top byte.
fn alpha_rgb(a_material: u32, a: i32, rgb: u32) -> u32 {
    let v = (a_material as i32).wrapping_mul(a) / 255;
    ((v as u32) << 24) | (rgb & COLOR_WITHOUT_ALPHA_MASK)
}

/// `SglLocusBelt@star` runtime.
#[derive(Debug, Clone)]
pub struct BeltSimulation {
    specification: AfncLocusBeltSpecification,
    /// `+0x150`.
    point_count: usize,
    /// `+0x144` vertex count at construction, `+0x148` current.
    vertex_count0: usize,
    vertex_count: usize,
    /// `+0x134` history, `+0x138` resampled points.
    history: Vec<V3>,
    buffer: Vec<V3>,
    /// `+0x154`.
    filled: usize,
    started: bool,
    /// `+0x158` half width, `+0x15c` its step, `+0x164` alpha step.
    half_width: f32,
    w_step: f32,
    a_step: f32,
    /// `+0x114` last head side.
    side: V3,
    /// `+0x178` distance UV accumulator.
    accumulated: f32,
    /// Vertex pairs (`+0x16c`, stride `0x28`): A, B, U.
    a: Vec<V3>,
    b: Vec<V3>,
    u: Vec<f32>,
}

impl BeltSimulation {
    #[must_use]
    pub fn new(specification: &AfncLocusBeltSpecification) -> Option<Self> {
        let mut segment = specification.segments as i32;
        if specification.interpolation == interpolation::LINEAR && specification.history as i32 <= segment {
            segment = specification.history as i32 - 1;
        }
        if segment < 1 || specification.history < 1 || specification.uv_length < EPSILON {
            return None;
        }
        let point_count = segment as usize + 1;
        let inverse = 1.0 / segment as f32;
        let mut half_width = specification.width[0] * 0.5;
        if half_width < EPSILON {
            half_width = EPSILON;
        }
        let w_step = ((specification.width[1] - specification.width[0]) * 0.5) / segment as f32;
        let a_step = (specification.alpha[1] - specification.alpha[0]) as f32 * inverse;
        let mut u = vec![0.0; point_count];
        let mut f = 0.0_f32;
        for v in &mut u {
            *v = f;
            f += specification.uv_length * inverse;
        }
        let h = specification.history as usize;
        Some(Self {
            specification: *specification,
            point_count,
            vertex_count0: point_count * 2,
            vertex_count: point_count * 2,
            history: vec![[0.0; 3]; h],
            buffer: vec![[0.0; 3]; h.max(point_count)],
            filled: 0,
            started: false,
            half_width,
            w_step,
            a_step,
            side: [0.0; 3],
            accumulated: 0.0,
            a: vec![[0.0; 3]; point_count.max(h)],
            b: vec![[0.0; 3]; point_count.max(h)],
            u,
        })
    }

    /// One game-frame update with the node's world position `position` and the camera eye.
    pub fn step(&mut self, position: V3, eye: V3) {
        let h = self.history.len();
        if !self.started {
            self.filled = 0;
            self.history.fill(position);
            self.started = true;
        }
        // The belt forces its clock step to 1, so every frame shifts.
        for j in (1..h).rev() {
            self.history[j] = self.history[j - 1];
        }
        if self.filled < h {
            self.filled += 1;
        }
        self.history[0] = position;
        if self.filled < 2 {
            return;
        }
        let d = sub(self.history[1], self.history[0]);
        self.accumulated = fraction(length_yxz(d) * (1.0 / self.specification.uv_length) + self.accumulated);
        self.build(eye);
    }

    fn build(&mut self, eye: V3) {
        let specification = self.specification;
        let point_count = self.point_count;
        let filled = self.filled;
        let h = self.history.len();
        match specification.interpolation {
            interpolation::LINEAR if h == point_count => {
                self.buffer[..h].copy_from_slice(&self.history);
                self.vertex_count = filled * 2;
                let f = 1.0 / (self.vertex_count / 2 - 1) as f32;
                self.w_step = (specification.width[1] - specification.width[0]) * 0.5 * f;
                self.a_step = (specification.alpha[1] - specification.alpha[0]) as f32 * f;
            }
            interpolation::LINEAR => {
                self.buffer[0] = self.history[0];
                resample_linear(&self.history, filled, &mut self.buffer, point_count);
                self.buffer[point_count - 1] = self.history[filled - 1];
            }
            interpolation::SPLINE => {
                self.buffer[0] = self.history[0];
                resample_spline(&self.history, filled, &mut self.buffer, point_count);
                self.buffer[point_count - 1] = self.history[filled - 1];
            }
            _ => {}
        }
        // Camera `+0xc0 == 0` (perspective): the view vector runs from each point to the eye.
        if specification.camera_offset.abs() > EPSILON {
            let mut v = sub(eye, self.buffer[0]);
            normalize_exe(&mut v);
            let o = specification.camera_offset;
            for p in self.buffer.iter_mut().take(point_count) {
                *p = [v[0] * o + p[0], p[1] + v[1] * o, p[2] + v[2] * o];
            }
        }
        let cross = |d: V3, v: V3| -> V3 { [d[1] * v[2] - d[2] * v[1], d[2] * v[0] - d[0] * v[2], d[0] * v[1] - d[1] * v[0]] };
        let mut w = self.half_width;
        let d = sub(self.buffer[0], self.buffer[1]);
        let mut side = if length_yxz(d) <= EPSILON {
            self.side
        } else {
            let mut s = cross(d, sub(eye, self.buffer[0]));
            normalize_exe(&mut s);
            let s = [s[0] * w, s[1] * w, s[2] * w];
            self.side = s;
            s
        };
        let p0 = self.buffer[0];
        self.a[0] = [p0[0] + side[0], p0[1] + side[1], p0[2] + side[2]];
        self.b[0] = [p0[0] - side[0], p0[1] - side[1], p0[2] - side[2]];
        let n = self.vertex_count / 2;
        for i in 1..n {
            w += self.w_step;
            if specification.per_point_side {
                let d = sub(self.buffer[i - 1], self.buffer[i]);
                if length_yxz(d) > EPSILON {
                    side = cross(d, sub(eye, self.buffer[i]));
                }
            }
            normalize_exe(&mut side);
            side = [side[0] * w, side[1] * w, side[2] * w];
            let p = self.buffer[i];
            self.a[i] = [p[0] + side[0], p[1] + side[1], p[2] + side[2]];
            self.b[i] = [p[0] - side[0], p[1] - side[1], p[2] - side[2]];
        }
    }

    /// The strip to draw after this frame's update, with material colour `material` (`0xAABBGGRR`)
    /// and the texture rect a Mom wrote (`None` when none did). Empty while fewer than two
    /// positions are known.
    #[must_use]
    pub fn strip(&self, material: u32, rectangle: Option<[f32; 4]>) -> Vec<StripVertex> {
        if self.filled < 2 {
            return Vec::new();
        }
        let specification = &self.specification;
        let point_count = self.point_count;
        // Colours (material dirty): alpha from a0 stepping by `+0x164`, the last point exact.
        let a_material = material >> 24;
        let mut colors = vec![0_u32; point_count.max(self.vertex_count / 2)];
        let mut f = specification.alpha[0] as f32;
        for c in colors.iter_mut().take(point_count) {
            *c = alpha_rgb(a_material, f as i32, material);
            f += self.a_step;
        }
        colors[point_count - 1] = alpha_rgb(a_material, specification.alpha[1], material);
        let _ = self.vertex_count0;
        // Texture coordinates.
        let mut u = self.u.clone();
        u.resize(colors.len(), 0.0);
        let mut v = [0.0, 1.0];
        if rectangle.is_some() || specification.distance_uv {
            let r = rectangle.unwrap_or([0.0, 0.0, 1.0, 1.0]);
            let mut f = r[0];
            let mut step = ((r[2] - r[0]) / (self.vertex_count / 2 - 1) as f32) * specification.uv_length;
            if specification.distance_uv {
                f = self.accumulated;
                for i in 0..point_count {
                    if i < point_count - 1 {
                        let d = [
                            ((self.b[i][0] + self.a[i][0]) - (self.b[i + 1][0] + self.a[i + 1][0])) * 0.5,
                            ((self.b[i][1] + self.a[i][1]) - (self.b[i + 1][1] + self.a[i + 1][1])) * 0.5,
                            ((self.b[i][2] + self.a[i][2]) - (self.b[i + 1][2] + self.a[i + 1][2])) * 0.5,
                        ];
                        step = length_yxz(d) * (-1.0 / specification.uv_length);
                    }
                    u[i] = f;
                    f += step;
                }
            } else {
                for ui in u.iter_mut().take(point_count) {
                    *ui = f;
                    f += step;
                }
            }
            v = [r[1], r[3]];
            // The last point takes the value after the loop (one step past it).
            u[point_count - 1] = f;
        }
        let n = self.vertex_count / 2;
        let mut out = Vec::with_capacity(n * 2);
        for i in 0..n {
            out.push(StripVertex { position: self.a[i], color: colors[i], uv: [u[i], v[0]] });
            out.push(StripVertex { position: self.b[i], color: colors[i], uv: [u[i], v[1]] });
        }
        out
    }
}

/// `SglLocusFlag` runtime.
#[derive(Debug, Clone)]
pub struct FlagSimulation {
    specification: AfncLocusFlagSpecification,
    /// `+0x180` segments after the clamp, `+0x188` points.
    segment: usize,
    point_count: usize,
    /// `+0x120`/`+0x124` histories, `+0x128`/`+0x12c` resampled points.
    history: [Vec<V3>; 2],
    buffer: [Vec<V3>; 2],
    /// `+0x18c`.
    filled: usize,
    started: bool,
    /// `+0x190` clock.
    clock: f32,
    /// `+0x1a8` distance UV accumulator (not wrapped).
    accumulated: f32,
    /// Per-point base colours of both ends (`+0x2c`/`+0x30`) and ctor U (`+0x20`).
    base: [Vec<u32>; 2],
    u: Vec<f32>,
    built: bool,
}

impl FlagSimulation {
    #[must_use]
    pub fn new(specification: &AfncLocusFlagSpecification) -> Option<Self> {
        let mut segment = specification.segments as i32;
        if specification.interpolation == interpolation::LINEAR && specification.history as i32 <= segment {
            segment = specification.history as i32 - 1;
        }
        if segment < 1 || specification.history < 1 || specification.uv_length < EPSILON {
            return None;
        }
        let point_count = segment as usize + 1;
        let f15 = 1.0 / segment as f32;
        let [a0, a1] = specification.alpha;
        let mut base = [vec![0_u32; point_count], vec![0_u32; point_count]];
        for (e, end) in specification.ends.iter().enumerate() {
            let byte = end.color >> 24;
            let f18 = ((byte as i32).wrapping_mul(a0)) as f32 * (1.0 / 255.0);
            let f17 = byte as f32 * (a1 - a0) as f32 * (1.0 / 255.0);
            let rgb = end.color & COLOR_WITHOUT_ALPHA_MASK;
            base[e][0] = ((f18 as i32 as u32) << 24) | rgb;
            // Point `i` takes the alpha the ctor computed for `i - 1` (it advances after storing).
            for i in 1..point_count {
                let a = ((i - 1) as f32 * f17 * f15 + f18) as i32;
                base[e][i] = ((a as u32) << 24) | rgb;
            }
        }
        let mut u = vec![0.0; point_count];
        let mut f = 0.0_f32;
        for v in &mut u {
            *v = f;
            f += specification.uv_length * f15;
        }
        let h = specification.history as usize;
        Some(Self {
            specification: *specification,
            segment: segment as usize,
            point_count,
            history: [vec![[0.0; 3]; h], vec![[0.0; 3]; h]],
            buffer: [vec![[0.0; 3]; h.max(point_count)], vec![[0.0; 3]; h.max(point_count)]],
            filled: 0,
            started: false,
            clock: 0.0,
            accumulated: 0.0,
            base,
            u,
            built: false,
        })
    }

    /// One game-frame update: `ends` are both end points this frame (the point transform),
    /// `step` the node's clock step (`+0xd0`).
    pub fn step(&mut self, ends: [V3; 2], step: f32, eye: V3) {
        let h = self.history[0].len();
        let clock = step + self.clock;
        if !self.started {
            self.filled = 0;
            self.history[0].fill(ends[0]);
            self.history[1].fill(ends[1]);
            self.started = true;
        }
        if clock - self.clock.floor() >= 1.0 {
            for history in &mut self.history {
                for j in (1..h).rev() {
                    history[j] = history[j - 1];
                }
            }
            self.history[0][0] = ends[0];
            self.history[1][0] = ends[1];
            if self.filled < h {
                self.filled += 1;
            }
            if self.filled < 2 {
                self.clock = clock;
                return;
            }
            let (a, b) = (&self.history[0], &self.history[1]);
            let d = [
                ((b[0][0] + a[0][0]) - (b[1][0] + a[1][0])) * 0.5,
                ((a[0][1] + b[0][1]) - (b[1][1] + a[1][1])) * 0.5,
                ((b[0][2] + a[0][2]) - (b[1][2] + a[1][2])) * 0.5,
            ];
            self.accumulated += length_yxz(d) * (1.0 / self.specification.uv_length);
        }
        if self.filled > 1 {
            self.build(eye);
        }
        self.clock = clock;
    }

    fn build(&mut self, eye: V3) {
        let specification = self.specification;
        let point_count = self.point_count;
        let filled = self.filled;
        let h = self.history[0].len();
        let mut tail = true;
        match specification.interpolation {
            interpolation::LINEAR if h == point_count && filled == h => {
                for e in 0..2 {
                    self.buffer[e][..h].copy_from_slice(&self.history[e]);
                }
                tail = false;
            }
            interpolation::LINEAR => {
                for e in 0..2 {
                    self.buffer[e][0] = self.history[e][0];
                    resample_linear(&self.history[e], filled, &mut self.buffer[e], point_count);
                }
            }
            interpolation::SPLINE => {
                for e in 0..2 {
                    self.buffer[e][0] = self.history[e][0];
                    resample_spline(&self.history[e], filled, &mut self.buffer[e], point_count);
                }
            }
            _ => tail = false,
        }
        if tail {
            for e in 0..2 {
                self.buffer[e][point_count - 1] = self.history[e][filled - 1];
            }
        }
        if specification.camera_offset.abs() > EPSILON {
            let mut v = sub(eye, self.buffer[0][0]);
            normalize_exe(&mut v);
            let o = specification.camera_offset;
            for e in 0..2 {
                for p in self.buffer[e].iter_mut().take(point_count) {
                    *p = [p[0] + v[0] * o, p[1] + v[1] * o, p[2] + v[2] * o];
                }
            }
        }
        let [flag_end_a, flag_end_b] = specification.ends;
        if flag_end_a.spread as i32 > 0 || flag_end_b.spread as i32 > 0 {
            let segment = self.segment as f32;
            let angle_step = || {
                let mut f = 180.0 / segment;
                if 360.0 < f {
                    f -= ((f as i32) / 360) as f32 * 360.0;
                }
                (f * DEGREES_TO_ANGLE) as i32
            };
            // `0x47217e`: sine of a 16-bit angle (65536 = one turn).
            let sin16 = |a: i32| ((a as f32) * (std::f32::consts::TAU / ANGLE_UNITS_PER_TURN)).sin();
            let linear_a = if flag_end_a.spread == flag_spread::LINEAR { flag_end_a.spread_amount / segment } else { 0.0 };
            let start_angle_a = if flag_end_a.spread == flag_spread::SINE { angle_step() } else { 0 };
            let linear_b = if flag_end_b.spread == flag_spread::LINEAR { flag_end_b.spread_amount / segment } else { 0.0 };
            let start_angle_b = if flag_end_b.spread == flag_spread::SINE { angle_step() } else { 0 };
            let (mut acc_a, mut angle_a, mut acc_b, mut angle_b) = (linear_a, start_angle_a, linear_b, start_angle_b);
            for i in 1..point_count {
                let d = sub(self.buffer[0][i], self.buffer[1][i]);
                let ka = match flag_end_a.spread {
                    flag_spread::LINEAR => {
                        let k = acc_a;
                        acc_a += linear_a;
                        Some(k)
                    }
                    flag_spread::SINE => {
                        let k = sin16(angle_a) * flag_end_a.spread_amount;
                        angle_a += start_angle_a;
                        Some(k)
                    }
                    _ => None,
                };
                if let Some(k) = ka {
                    let p = &mut self.buffer[0][i];
                    *p = [d[0] * k + p[0], p[1] + d[1] * k, p[2] + d[2] * k];
                }
                let kb = match flag_end_b.spread {
                    flag_spread::LINEAR => {
                        let k = -acc_b;
                        acc_b += linear_b;
                        Some(k)
                    }
                    flag_spread::SINE => {
                        let k = -(sin16(angle_b) * flag_end_b.spread_amount);
                        angle_b += start_angle_b;
                        Some(k)
                    }
                    _ => None,
                };
                if let Some(k) = kb {
                    let p = &mut self.buffer[1][i];
                    *p = [d[0] * k + p[0], p[1] + d[1] * k, p[2] + d[2] * k];
                }
            }
        }
        self.built = true;
    }

    /// The strip to draw after this frame's update; see [`BeltSimulation::strip`].
    #[must_use]
    pub fn strip(&self, material: u32, rectangle: Option<[f32; 4]>) -> Vec<StripVertex> {
        if self.filled < 2 || !self.built {
            return Vec::new();
        }
        let specification = &self.specification;
        let point_count = self.point_count;
        let multiplier = |c: u32| -> u32 {
            (0..4).fold(0_u32, |accumulated, s| {
                let x = ((c >> (s * 8)) & 0xff) * ((material >> (s * 8)) & 0xff) / 255;
                accumulated | ((x & 0xff) << (s * 8))
            })
        };
        let mut u = self.u.clone();
        let mut v = [0.0, 1.0];
        let r = rectangle.unwrap_or([0.0, 0.0, 1.0, 1.0]);
        if specification.distance_uv {
            let (a, b) = (&self.buffer[0], &self.buffer[1]);
            let mut f = self.accumulated;
            let mut step = ((r[2] - r[0]) / self.segment as f32) * specification.uv_length;
            for i in 0..point_count {
                if i < point_count - 1 {
                    let d = [
                        ((b[i][0] + a[i][0]) - (b[i + 1][0] + a[i + 1][0])) * 0.5,
                        ((b[i][1] + a[i][1]) - (b[i + 1][1] + a[i + 1][1])) * 0.5,
                        ((b[i][2] + a[i][2]) - (b[i + 1][2] + a[i + 1][2])) * 0.5,
                    ];
                    step = length_yxz(d) * (-1.0 / specification.uv_length);
                }
                u[i] = f;
                f += step;
            }
            v = [r[1], r[3]];
        } else if rectangle.is_some() {
            let step = ((r[2] - r[0]) / self.segment as f32) * specification.uv_length;
            let mut f = r[0];
            for ui in &mut u {
                *ui = f;
                f += step;
            }
            v = [r[1], r[3]];
        }
        let mut out = Vec::with_capacity(point_count * 2);
        for i in 0..point_count {
            out.push(StripVertex { position: self.buffer[0][i], color: multiplier(self.base[0][i]), uv: [u[i], v[0]] });
            out.push(StripVertex { position: self.buffer[1][i], color: multiplier(self.base[1][i]), uv: [u[i], v[1]] });
        }
        out
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use lumina_graphics::dds::WrapMode;

    fn belt_specification() -> AfncLocusBeltSpecification {
        AfncLocusBeltSpecification {
            world_mode: 0,
            interpolation: 0,
            history: 100,
            segments: 60,
            width: [2.4, 3.0],
            alpha: [255, 0],
            uv_length: 1.0,
            camera_offset: 0.0,
            per_point_side: true,
            distance_uv: false,
            texture_index: None,
            wrap: (WrapMode::Clamp, WrapMode::Clamp),
        }
    }

    #[test]
    fn belt_rejects_degenerate_specifications() {
        assert!(BeltSimulation::new(&AfncLocusBeltSpecification { uv_length: 0.0, ..belt_specification() }).is_none());
        assert!(BeltSimulation::new(&AfncLocusBeltSpecification { history: 0, ..belt_specification() }).is_none());
        assert!(BeltSimulation::new(&belt_specification()).is_some());
    }

    #[test]
    fn belt_needs_two_positions_and_spans_its_head_width() {
        let mut b = BeltSimulation::new(&belt_specification()).unwrap();
        let eye = [0.0, 0.0, -10.0];
        b.step([0.0; 3], eye);
        assert_eq!(b.strip(0xffff_ffff, None).len(), 0);
        b.step([1.0, 0.0, 0.0], eye);
        let s = b.strip(0xffff_ffff, None);
        assert!(s.len() >= 4, "{}", s.len());
        // The head pair sits either side of the newest point, a full start width apart,
        // perpendicular to the motion and the view.
        let (a0, b0) = (s[0].position, s[1].position);
        let gap = length_yxz(sub(a0, b0));
        assert!((gap - 2.4).abs() < 1e-4, "{gap}");
        let mid = [(a0[0] + b0[0]) * 0.5, (a0[1] + b0[1]) * 0.5, (a0[2] + b0[2]) * 0.5];
        assert!(length_yxz(sub(mid, [1.0, 0.0, 0.0])) < 1e-4, "{mid:?}");
        assert!((a0[1] - b0[1]).abs() > 2.3, "{a0:?} {b0:?}");
        assert_eq!(s[0].color >> 24, 0xff);
    }
}
