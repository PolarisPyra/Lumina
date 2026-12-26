//! Exe-exact port of `SglParticle2@star` (AFNC node type `205`) from chusanApp.exe: a CPU 3D
//! particle emitter stepped once per 60 Hz game frame and drawn as camera-facing quads.
//!
//! Frame driver (`0x13384a0`): free dead particles (`0x1337cf0`), update (`0x1338580`), emit
//! (`0x13353d0`), `elapsed += dt`. Draw prep (`0x1337d70`) then depth-sorts the live list when
//! `+0xa4` and `+0xa0` are set, which also fixes the next frame's update order, and the quad
//! flush (`0x14c7180`) offsets each corner in view space by the particle's half size rotated by its
//! 16-bit angle. Prewarm (`0x1339bb0`) runs the frame sequence `+0x5c` times with `dt = 1`. The exe
//! draws from its shared clock-seeded RNG (seed mode `+0x48 == 0` everywhere in retail data); this
//! port gives each emitter a private copy of the same generator so playback and seeking are stable.
//!
//! Only draw type `5` (`+0x4c`, the only one in retail data) is ported; model-point (`7`) and
//! history (`10`) spawn shapes are not used by any retail emitter.

use std::cell::RefCell;
use std::collections::HashMap;

use super::particle2d::{angle16, color_key_kind, color_key_record, curve_record, death_mode, flip_mode, force_record, motion_kind, motion_record, scale_key_kind, scale_key_record, sine_phase_mode, stop_mode};
use super::particle2d::{blend_color, cos16, lerp, lerp_color, period_degrees, random_color, sin16, sine_color, wrap_angle, ColorKey2D, ExeRandom, Force2D, Physics2D, ScaleKey2D};
use super::particle2d::{CACHED_SIMULATION_LIMIT, CURVE_ADVANCE_LIMIT, DELTA_TIME_TOLERANCE, INTERPOLATE_FROM_PREVIOUS_COLOR, LARGEST_ANGLE, MAXIMUM_ARRAY_LENGTH, MAXIMUM_POOL_PARTICLES, MAXIMUM_PREWARM_FRAMES, NO_RANDOM_INTERVAL, OPAQUE_WHITE};

type Matrix4 = [[f32; 4]; 4];

/// `0x195abc4`.
const EPSILON: f32 = 1.0e-7;
/// `65536 / 2pi`: radians to 16-bit angle units (`0x12a79d0`).
const RADIANS_TO_ANGLE: f32 = 10_430.378;
/// Game frames between replay checkpoints.
const CHECKPOINT_EVERY: i64 = 1200;
const MAX_CHECKPOINTS: usize = 64;
/// Render height the exe projects to (`0x1d2e18c + 0x118`).
const SCREEN_HEIGHT: f32 = 1080.0;

/// Byte offsets in the data block; the arrays are a count followed by a pointer.
mod data_block {
    pub const SIZE: usize = 0x100;
    /// Pointer word of an array, after its count.
    pub const ARRAY_POINTER: usize = 4;
    pub const COLOR_KEYS: usize = 0x00;
    pub const SCALE_KEYS: usize = 0x08;
    pub const MOTIONS: usize = 0x10;
    pub const FORCE_KEYS: usize = 0x18;
    pub const CURVE_KEYS: usize = 0x20;
    pub const SHAPE: usize = 0x30;
    pub const EMIT_SIZE: usize = 0x34;
    pub const TRAIL_STEP: usize = 0x40;
    pub const SPACE: usize = 0x44;
    pub const DRAW_TYPE: usize = 0x4c;
    pub const MAXIMUM_PARTICLES: usize = 0x54;
    pub const PREWARM: usize = 0x5c;
    pub const INTERVAL: usize = 0x60;
    pub const INTERVAL_RANDOM: usize = 0x64;
    pub const COUNT: usize = 0x68;
    pub const COUNT_RANDOM: usize = 0x6c;
    pub const STOP_MODE: usize = 0x70;
    pub const STOP_VALUE: usize = 0x74;
    pub const DEATH_MODE: usize = 0x78;
    pub const DEATH_VALUE: usize = 0x7c;
    pub const WIDTH: usize = 0x80;
    pub const WIDTH_RANDOM: usize = 0x84;
    pub const HEIGHT: usize = 0x88;
    pub const HEIGHT_RANDOM: usize = 0x8c;
    pub const ROTATION: usize = 0x90;
    pub const ROTATION_RANDOM: usize = 0x94;
    pub const SPIN: usize = 0x98;
    pub const SPIN_RANDOM: usize = 0x9c;
    pub const BILLBOARD: usize = 0xa0;
    pub const SORT: usize = 0xa4;
    pub const FACE_VELOCITY: usize = 0xa8;
    pub const COLOR_BLEND: usize = 0xac;
    pub const COLOR_LOOP: usize = 0xb0;
    pub const MATRIX_SCALE: usize = 0xb4;
    pub const SCALE_LOOP: usize = 0xb8;
    pub const COLUMNS: usize = 0xbc;
    pub const ROWS: usize = 0xc0;
    pub const FLIP_MODE: usize = 0xc4;
    pub const FLIP_FRAMES: usize = 0xc8;
    pub const FLIP_DURATION: usize = 0xcc;
    pub const FLIP_LOOP: usize = 0xd0;
    pub const CURVE_LOOP: usize = 0xd4;
}

/// [`Sgl3DParameters::shape`]; every other value is the node origin.
mod emit_shape {
    pub const SPHERE: i32 = 0;
    /// Sphere with its lower half mirrored up.
    pub const HEMISPHERE: i32 = 1;
    pub const BOX: i32 = 2;
    /// Lies in the XZ plane.
    pub const DISC: i32 = 3;
    /// Sphere spread along the last positions of the node.
    pub const TRAIL: i32 = 6;
    pub const MODEL_POINT: i32 = 7;
}

/// [`Sgl3DParameters::space`] from here on: particles live in world space.
const FIRST_WORLD_SPACE: i32 = 2;
/// [`Sgl3DParameters::draw_type`].
const DRAW_TYPE_TEXTURED_QUADS: i32 = 5;
/// [`Physics2D::mode`] of a velocity record.
const VELOCITY_ROTATED_BY_NODE: i32 = 1;
/// Node positions the trail shape keeps.
const TRAIL_HISTORY_POSITIONS: usize = 3;
/// `history_length` once every kept position is filled.
const TRAIL_HISTORY_FULL: i32 = 3;
/// Height of the bulge parabola in the middle of a trail segment.
const TRAIL_BULGE_PEAK: f32 = 0.25;

fn rd_u32(b: &[u8], o: usize) -> u32 {
    b.get(o..o + 4).map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn rd_i32(b: &[u8], o: usize) -> i32 {
    rd_u32(b, o) as i32
}
fn rd_f32(b: &[u8], o: usize) -> f32 {
    f32::from_bits(rd_u32(b, o))
}
fn rd_vector3(b: &[u8], o: usize) -> [f32; 3] {
    [rd_f32(b, o), rd_f32(b, o + 4), rd_f32(b, o + 8)]
}

/// Parsed `SglParticle2` data block (`0x100` bytes). The key records share the `Sgl2DParticle2` layouts.
#[derive(Debug, Clone, PartialEq)]
pub struct Sgl3DParameters {
    pub colors: Vec<ColorKey2D>,
    pub scales: Vec<ScaleKey2D>,
    /// `+0x10`; kind `0` with mode `1` rotates the rolled velocity by the node matrix.
    pub physics: Vec<Physics2D>,
    pub forces: Vec<Force2D>,
    /// Velocity multiplier curve `(value, duration)` (`+0x20/+0x24`).
    pub curve: Vec<(f32, f32)>,
    /// `+0x30`: `0`/`6` sphere, `1` hemisphere, `2` box, `3` XZ disc; `6` also trails the node
    /// along its last three positions.
    pub shape: i32,
    /// `+0x34..+0x3c`: box size, or outer/inner radius in the first two.
    pub size: [f32; 3],
    /// `+0x40`: shape `6` distance per emission step.
    pub trail_step: f32,
    /// `+0x44`: `>= 2` = particles spawn through the node matrix and live in world space.
    pub space: i32,
    /// `+0x4c`: draw type (`5` = textured quads).
    pub draw_type: i32,
    pub max_particles: usize,
    pub prewarm: i32,
    pub interval: f32,
    pub interval_random: f32,
    pub count: i32,
    pub count_random: i32,
    /// `+0x70`: `1` = stop after `stop_value` spawns, `2` = stop after `stop_value` frames.
    pub stop_mode: i32,
    pub stop_value: f32,
    /// `+0x78`: `1` = age, `4..=9` = position bounds, `10/11` = distance.
    pub death_mode: i32,
    pub death_value: f32,
    /// `+0x80/+0x84`: full width, width random low bound (`< 0` = fixed).
    pub width: [f32; 2],
    /// `+0x88/+0x8c`: full height (`< 0` = width), height random low bound.
    pub height: [f32; 2],
    /// `+0x90/+0x94`: rotation, random low bound (16-bit angle units).
    pub rotation: [i32; 2],
    /// `+0x98/+0x9c`: spin per frame, random low bound.
    pub spin: [i32; 2],
    /// `+0xa0`: draw through the node matrix / allow sorting and face-velocity.
    pub billboard: bool,
    /// `+0xa4`: back-to-front depth sort.
    pub sort: bool,
    /// `+0xa8`: point each quad along its projected velocity.
    pub face_velocity: bool,
    /// `+0xac`: node-colour blend mode.
    pub color_blend: i32,
    pub color_loop: bool,
    /// `+0xb4`: scale by the node matrix's x/y axis lengths.
    pub matrix_scale: bool,
    pub scale_loop: bool,
    pub columns: i32,
    pub rows: i32,
    /// `+0xc4`: `0/1` sequential (`1` random start), `10` random, else fixed.
    pub flip_mode: i32,
    pub flip_frames: i32,
    pub flip_duration: f32,
    pub flip_loop: bool,
    pub curve_loop: bool,
}

impl Sgl3DParameters {
    /// Reads the data block at `q`; `None` if it is out of range.
    #[must_use]
    pub fn parse(b: &[u8], q: usize) -> Option<Self> {
        if q == 0 || q.checked_add(data_block::SIZE)? > b.len() {
            return None;
        }
        let array = |o: usize, stride: usize| -> Option<(usize, usize)> {
            let n = rd_i32(b, q + o);
            if n <= 0 {
                return Some((0, 0));
            }
            let n = usize::try_from(n).ok()?;
            let p = rd_u32(b, q + o + data_block::ARRAY_POINTER) as usize;
            if n > MAXIMUM_ARRAY_LENGTH || p == 0 || p.checked_add(n * stride)? > b.len() {
                return None;
            }
            Some((n, p))
        };
        let (nc, pc) = array(data_block::COLOR_KEYS, color_key_record::SIZE)?;
        let (ns, ps) = array(data_block::SCALE_KEYS, scale_key_record::SIZE)?;
        let (np, pp) = array(data_block::MOTIONS, motion_record::SIZE)?;
        let (notefield, playfield) = array(data_block::FORCE_KEYS, force_record::SIZE)?;
        let (nv, pv) = array(data_block::CURVE_KEYS, curve_record::SIZE)?;
        let colors = (0..nc)
            .map(|i| {
                let o = pc + i * color_key_record::SIZE;
                ColorKey2D {
                    kind: rd_i32(b, o),
                    color_a: rd_u32(b, o + color_key_record::COLOR_A),
                    color_b: rd_u32(b, o + color_key_record::COLOR_B),
                    interpolation: rd_i32(b, o + color_key_record::INTERPOLATION),
                    duration: rd_f32(b, o + color_key_record::DURATION),
                    period: rd_f32(b, o + color_key_record::PERIOD),
                    phase: rd_f32(b, o + color_key_record::PHASE),
                }
            })
            .collect();
        let scales = (0..ns)
            .map(|i| {
                let o = ps + i * scale_key_record::SIZE;
                ScaleKey2D {
                    kind: rd_i32(b, o),
                    sx: rd_f32(b, o + scale_key_record::SCALE_X),
                    sy: rd_f32(b, o + scale_key_record::SCALE_Y),
                    sx2: rd_f32(b, o + scale_key_record::SECOND_SCALE_X),
                    sy2: rd_f32(b, o + scale_key_record::SECOND_SCALE_Y),
                    duration: rd_f32(b, o + scale_key_record::DURATION),
                    period: rd_f32(b, o + scale_key_record::PERIOD),
                    phase: rd_f32(b, o + scale_key_record::PHASE),
                }
            })
            .collect();
        let physics = (0..np)
            .map(|i| {
                let o = pp + i * motion_record::SIZE;
                Physics2D {
                    min: rd_vector3(b, o),
                    max: rd_vector3(b, o + motion_record::MAXIMUM),
                    kind: rd_i32(b, o + motion_record::KIND),
                    start: rd_f32(b, o + motion_record::START),
                    mode: rd_i32(b, o + motion_record::MODE),
                    period: rd_f32(b, o + motion_record::PERIOD),
                }
            })
            .collect();
        let forces = (0..notefield)
            .map(|i| {
                let o = playfield + i * force_record::SIZE;
                Force2D { min: rd_vector3(b, o), max: rd_vector3(b, o + force_record::MAXIMUM), duration: rd_f32(b, o + force_record::DURATION), hold: rd_i32(b, o + force_record::HOLD) }
            })
            .collect();
        let curve = (0..nv).map(|i| (rd_f32(b, pv + i * curve_record::SIZE), rd_f32(b, pv + i * curve_record::SIZE + curve_record::DURATION))).collect();
        let max_particles = usize::try_from(rd_i32(b, q + data_block::MAXIMUM_PARTICLES)).ok().filter(|&n| n > 0 && n <= MAXIMUM_POOL_PARTICLES)?;
        Some(Self {
            colors,
            scales,
            physics,
            forces,
            curve,
            shape: rd_i32(b, q + data_block::SHAPE),
            size: rd_vector3(b, q + data_block::EMIT_SIZE),
            trail_step: rd_f32(b, q + data_block::TRAIL_STEP),
            space: rd_i32(b, q + data_block::SPACE),
            draw_type: rd_i32(b, q + data_block::DRAW_TYPE),
            max_particles,
            prewarm: rd_i32(b, q + data_block::PREWARM).clamp(0, MAXIMUM_PREWARM_FRAMES),
            interval: rd_f32(b, q + data_block::INTERVAL),
            interval_random: rd_f32(b, q + data_block::INTERVAL_RANDOM),
            count: rd_i32(b, q + data_block::COUNT),
            count_random: rd_i32(b, q + data_block::COUNT_RANDOM),
            stop_mode: rd_i32(b, q + data_block::STOP_MODE),
            stop_value: rd_f32(b, q + data_block::STOP_VALUE),
            death_mode: rd_i32(b, q + data_block::DEATH_MODE),
            death_value: rd_f32(b, q + data_block::DEATH_VALUE),
            width: [rd_f32(b, q + data_block::WIDTH), rd_f32(b, q + data_block::WIDTH_RANDOM)],
            height: [rd_f32(b, q + data_block::HEIGHT), rd_f32(b, q + data_block::HEIGHT_RANDOM)],
            rotation: [rd_i32(b, q + data_block::ROTATION), rd_i32(b, q + data_block::ROTATION_RANDOM)],
            spin: [rd_i32(b, q + data_block::SPIN), rd_i32(b, q + data_block::SPIN_RANDOM)],
            billboard: rd_i32(b, q + data_block::BILLBOARD) != 0,
            sort: rd_i32(b, q + data_block::SORT) != 0,
            face_velocity: rd_i32(b, q + data_block::FACE_VELOCITY) != 0,
            color_blend: rd_i32(b, q + data_block::COLOR_BLEND),
            color_loop: rd_i32(b, q + data_block::COLOR_LOOP) != 0,
            matrix_scale: rd_i32(b, q + data_block::MATRIX_SCALE) != 0,
            scale_loop: rd_i32(b, q + data_block::SCALE_LOOP) != 0,
            columns: rd_i32(b, q + data_block::COLUMNS),
            rows: rd_i32(b, q + data_block::ROWS),
            flip_mode: rd_i32(b, q + data_block::FLIP_MODE),
            flip_frames: rd_i32(b, q + data_block::FLIP_FRAMES),
            flip_duration: rd_f32(b, q + data_block::FLIP_DURATION),
            flip_loop: rd_i32(b, q + data_block::FLIP_LOOP) != 0,
            curve_loop: rd_i32(b, q + data_block::CURVE_LOOP) != 0,
        })
    }

    /// Whether replay needs the node matrix of every past frame, not just the current one: world-space
    /// spawns, the shape `6` trail, and matrix-rotated velocities.
    #[must_use]
    pub fn needs_world_history(&self) -> bool {
        self.space >= FIRST_WORLD_SPACE || self.shape == emit_shape::TRAIL || self.physics.iter().any(|r| r.kind == motion_kind::VELOCITY && r.mode == VELOCITY_ROTATED_BY_NODE)
    }

    /// Whether the depth sort changes what the sim does: the sort fixes the next update's order, which
    /// only matters when updates draw random numbers (re-rolled kind `1` colour keys, flip mode `10`).
    #[must_use]
    pub fn sort_order_matters(&self) -> bool {
        self.sort && self.billboard && ((self.colors.len() > 1 && self.colors.iter().any(|k| k.kind == color_key_kind::RANDOM)) || (self.flip_mode == flip_mode::RANDOM && self.last_frame() > 1))
    }

    /// `[0x184]`: rows, defaulting to `cols`.
    fn effective_rows(&self) -> i32 {
        if self.rows < 1 { self.columns } else { self.rows }
    }

    /// `[0x17c]`: last flipbook frame index.
    fn last_frame(&self) -> i32 {
        let cells = self.columns.wrapping_mul(self.effective_rows());
        if self.flip_frames > cells || self.flip_frames < 0 { cells - 1 } else { self.flip_frames }
    }

    /// `[0x1b8]`: frames per flipbook cell (`lifetime / last frame` when unset).
    fn frame_duration(&self) -> f32 {
        if self.flip_duration < 0.0 {
            let n = self.last_frame();
            if n >= 1 { self.death_value / n as f32 } else { 0.0 }
        } else {
            self.flip_duration
        }
    }

    /// `(P44 < 2 && shape != 6)` with `+0xa0`: positions are node-local and drawn through the matrix.
    fn local_space(&self) -> bool {
        self.billboard && self.space < FIRST_WORLD_SPACE && self.shape != emit_shape::TRAIL
    }
}

// Math helpers.

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Normalize, skipped when the squared length is within `EPSILON` of `0` or `1`.
fn normalize_skip(v: [f32; 3]) -> [f32; 3] {
    let l2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if l2.abs() < EPSILON || (l2 - 1.0).abs() < EPSILON {
        return v;
    }
    let inverse = 1.0 / l2.sqrt();
    v.map(|c| c * inverse)
}

fn transform_point(m: &Matrix4, p: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3])
}

fn transform_direction(m: &Matrix4, v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

fn translation(m: &Matrix4) -> [f32; 3] {
    [m[0][3], m[1][3], m[2][3]]
}

/// `0x12a79d0`: `(int)(asinf(v) * 65536 / 2pi)`; NaN converts like `cvttss2si`.
fn asin16(v: f32) -> i32 {
    let a = v.asin() * RADIANS_TO_ANGLE;
    if a.is_nan() { i32::MIN } else { a as i32 }
}

/// Camera used for the depth sort and the face-velocity projection (right-handed view space).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sgl3DView {
    pub eye: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    /// Vertical field of view in degrees.
    pub fov_degrees: f32,
}

impl Sgl3DView {
    fn back(&self) -> [f32; 3] {
        cross(self.right, self.up)
    }

    fn view_position(&self, p: [f32; 3]) -> [f32; 3] {
        let d = sub(p, self.eye);
        [dot(d, self.right), dot(d, self.up), dot(d, self.back())]
    }

    /// `0x12b0ec0` perspective branch: pixel offset from the screen centre, y down.
    fn project(&self, p: [f32; 3]) -> [f32; 2] {
        let [x, y, z] = self.view_position(p);
        let k = SCREEN_HEIGHT / (2.0 * (self.fov_degrees.to_radians() * 0.5).tan());
        [-k * x / z, k * y / z]
    }
}

// Emitter state.

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct PhysicsEntry {
    v: [f32; 3],
    period: f32,
    phase: [f32; 3],
}

/// One pool slot (`0xc4` bytes in the exe).
#[derive(Debug, Clone, Default, PartialEq)]
struct Particle {
    position: [f32; 3],
    /// Accumulated displacement (`+0x40`).
    display: [f32; 3],
    /// Spawn position (`+0x50`).
    base: [f32; 3],
    uv: [f32; 4],
    physics: Vec<PhysicsEntry>,
    /// Half width and height before scaling (`+0x70/+0x74`).
    w0: f32,
    h0: f32,
    /// Scaled half width and height (`+0x14/+0x18`).
    w: f32,
    h: f32,
    age: f32,
    rotation: i32,
    spin: i32,
    /// Vector last passed to the face-velocity angle (`0x133a650`): spawn displacement, then velocity.
    face_vector: [f32; 3],
    /// Key colour before the node-colour blend.
    color_key: u32,
    color_current: u32,
    color_previous: u32,
    color_t: f32,
    color_index: usize,
    sx: f32,
    scale_x_previous: f32,
    sy: f32,
    scale_y_previous: f32,
    scale_t: f32,
    scale_index: usize,
    flip_t: f32,
    frame: i32,
    curve_t: f32,
    curve_index: usize,
    flags: u32,
}

/// [`Particle::flags`] bit: freed at the start of the next frame.
const DEAD: u32 = 1;
/// [`Particle::flags`] bit: the current random colour key has not rolled its colour yet.
const RANDOM_COLOR_PENDING: u32 = 0x1_0000;

#[derive(Debug, Clone, PartialEq)]
struct Emitter {
    random: ExeRandom,
    pool: Vec<Particle>,
    /// Free list, head at the end.
    free: Vec<usize>,
    /// Live list, head at the end (newest first, or farthest first after a sort).
    active: Vec<usize>,
    elapsed: f32,
    timer: f32,
    burst: f32,
    interval: f32,
    spawned: i32,
    stopped: bool,
    force: Vec<[f32; 3]>,
    force_index: usize,
    force_t: f32,
    force_previous: [f32; 3],
    /// Shape `6` node positions, newest first (`+0x13c`), and how many are filled (`+0x18c`).
    history: [[f32; 3]; TRAIL_HISTORY_POSITIONS],
    history_length: i32,
    /// Shape `6` arc bulge (`+0x164`).
    trail_direction: [f32; 3],
    death_squared: f32,
}

impl Emitter {
    fn new(p: &Sgl3DParameters, seed: u64) -> Self {
        let mut random = ExeRandom::new(seed);
        let interval = if p.interval_random > NO_RANDOM_INTERVAL { random.range(p.interval_random, p.interval) } else { p.interval };
        let pool = (0..p.max_particles).map(|_| Particle { physics: vec![PhysicsEntry::default(); p.physics.len()], ..Particle::default() }).collect();
        let mut e = Self {
            random,
            pool,
            free: (0..p.max_particles).rev().collect(),
            active: Vec::new(),
            elapsed: 0.0,
            timer: p.interval,
            burst: 0.0,
            interval,
            spawned: 0,
            stopped: false,
            force: vec![[0.0; 3]; p.forces.len()],
            force_index: 0,
            force_t: 0.0,
            force_previous: [0.0; 3],
            history: [[0.0; 3]; TRAIL_HISTORY_POSITIONS],
            history_length: 0,
            trail_direction: [0.0; 3],
            death_squared: p.death_value * p.death_value,
        };
        if let Some(f0) = p.forces.first() {
            e.force_t = f0.duration;
            e.roll_force(p);
            e.force_previous = e.force[0];
        }
        e
    }

    /// `0x1339f40`: new random force for the current key, rolled z, y, x.
    fn roll_force(&mut self, p: &Sgl3DParameters) {
        let k = p.forces[self.force_index];
        let z = self.random.range(k.min[2], k.max[2]);
        let y = self.random.range(k.min[1], k.max[1]);
        let x = self.random.range(k.min[0], k.max[0]);
        self.force[self.force_index] = [x, y, z];
    }

    /// `0x13394d0`: this frame's force displacement. A held key (`hold != 0`) leaves the output at
    /// its zero initial value.
    fn step_force(&mut self, p: &Sgl3DParameters, delta_time: f32) -> [f32; 3] {
        if p.forces.len() == 1 {
            return self.force[0].map(|v| v * delta_time);
        }
        let key = p.forces[self.force_index];
        let target = self.force[self.force_index];
        let out = if key.hold == 0 {
            let t = if key.duration > EPSILON { (self.force_t / key.duration).min(1.0) } else { 1.0 };
            std::array::from_fn(|i| lerp(self.force_previous[i], target[i], t))
        } else {
            [0.0; 3]
        };
        if self.force_t >= key.duration {
            self.force_index = (self.force_index + 1) % p.forces.len();
            self.force_t = 0.0;
            self.force_previous = out;
            self.roll_force(p);
        }
        self.force_t += delta_time;
        out.map(|v| v * delta_time)
    }

    /// One game frame (without the draw prep).
    fn frame(&mut self, p: &Sgl3DParameters, delta_time: f32, world: &Matrix4) {
        self.free_dead();
        self.update(p, delta_time, world);
        self.emit(p, delta_time, world);
        self.elapsed += delta_time;
    }

    /// `0x1337cf0`: unlink dead particles, walking from the head, onto the free list head.
    fn free_dead(&mut self) {
        let pool = &self.pool;
        for &i in self.active.iter().rev() {
            if pool[i].flags & DEAD != 0 {
                self.free.push(i);
            }
        }
        self.active.retain(|&i| pool[i].flags & DEAD == 0);
    }

    /// `0x1337d70`: stable sort of the live list, head first, by ascending view-space z (farthest
    /// first). Positions go through the node matrix when they are node-local.
    fn depth_sort(&mut self, p: &Sgl3DParameters, world: &Matrix4, view: &Sgl3DView) {
        if !(p.sort && p.billboard) || self.active.len() < 2 {
            return;
        }
        let local = p.space < FIRST_WORLD_SPACE && p.shape != emit_shape::TRAIL;
        let z = |q: &Particle| view.view_position(if local { transform_point(world, q.position) } else { q.position })[2];
        let mut keyed: Vec<(f32, usize)> = self.active.iter().rev().map(|&i| (z(&self.pool[i]), i)).collect();
        keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        self.active.clear();
        self.active.extend(keyed.iter().rev().map(|&(_, i)| i));
    }

    fn can_emit(&mut self, p: &Sgl3DParameters, delta_time: f32) -> bool {
        if self.stopped || self.free.is_empty() || self.interval >= self.timer || delta_time < EPSILON {
            return false;
        }
        if p.stop_mode == stop_mode::AFTER_FRAMES && self.elapsed >= 0.0 && self.elapsed >= p.stop_value {
            self.stopped = true;
            return false;
        }
        true
    }

    fn roll_count(&mut self, p: &Sgl3DParameters) -> i32 {
        if p.count_random < 0 { p.count } else { self.random.int_range(p.count_random, p.count) }
    }

    /// `0x13353d0`.
    fn emit(&mut self, p: &Sgl3DParameters, delta_time: f32, world: &Matrix4) {
        self.timer += delta_time;
        if !self.can_emit(p, delta_time) {
            if p.shape == emit_shape::TRAIL {
                self.history[0] = translation(world);
            }
            return;
        }
        let count = if p.shape == emit_shape::TRAIL {
            let t = translation(world);
            let d = sub(t, self.history[0]);
            let distance = dot(d, d).sqrt();
            if p.trail_step >= EPSILON && distance < p.trail_step && self.history_length != 0 {
                0
            } else {
                self.history[2] = self.history[1];
                self.history[1] = self.history[0];
                self.history[0] = t;
                self.history_length = (self.history_length + 1).min(TRAIL_HISTORY_FULL);
                let count = if self.history_length == 1 {
                    1
                } else {
                    let c = self.roll_count(p);
                    if p.trail_step > EPSILON { (c as f32 * distance / p.trail_step) as i32 } else { c }
                };
                let segment = sub(self.history[0], self.history[1]);
                let length = dot(segment, segment).sqrt();
                let direction = normalize_skip(sub(self.history[1], self.history[2]));
                let k = p.size[2] * length;
                self.trail_direction = direction.map(|c| c * k);
                count
            }
        } else {
            self.roll_count(p)
        };
        // Unlike type 209, a sub-unit step tests the accumulator before adding to it.
        let n = if delta_time < 1.0 {
            if self.burst >= 1.0 {
                let n = (count as f32 * self.burst) as i32;
                self.burst = 0.0;
                n
            } else {
                self.burst += delta_time;
                0
            }
        } else {
            (count as f32 * delta_time) as i32
        };
        for i in 0..n {
            if !self.spawn(p, delta_time, world, i, n) {
                break;
            }
        }
        self.interval = if 0.0 > p.interval_random { p.interval } else { self.random.range(p.interval_random, p.interval) };
        self.timer = 0.0;
    }

    /// `0x1335a10`: particle `i` of `n` this frame.
    fn spawn(&mut self, p: &Sgl3DParameters, delta_time: f32, world: &Matrix4, i: i32, n: i32) -> bool {
        if self.stopped {
            return false;
        }
        let Some(slot) = self.free.pop() else { return false };
        let random = &mut self.random;
        let q = &mut self.pool[slot];
        q.w0 = if 0.0 > p.width[1] { p.width[0] * 0.5 } else { random.range(p.width[1] * 0.5, p.width[0] * 0.5) };
        q.h0 = if 0.0 > p.height[0] {
            q.w0
        } else if 0.0 > p.height[1] {
            p.height[0] * 0.5
        } else {
            random.range(p.height[1] * 0.5, p.height[0] * 0.5)
        };
        let [s0, s1, s2] = p.size;
        let mut position = match p.shape {
            emit_shape::SPHERE | emit_shape::HEMISPHERE | emit_shape::TRAIL => {
                let x = random.range(-1.0, 1.0);
                let y = random.range(-1.0, 1.0);
                let z = random.range(-1.0, 1.0);
                let d = normalize_skip([x, y, z]);
                let r = random.range(s1, s0);
                let mut v = d.map(|c| c * r);
                if p.shape == emit_shape::HEMISPHERE {
                    v[1] = v[1].abs();
                }
                v
            }
            emit_shape::BOX => {
                let x = random.range(0.0, s0) - s0 * 0.5;
                let y = random.range(0.0, s1) - s1 * 0.5;
                let z = random.range(0.0, s2) - s2 * 0.5;
                [x, y, z]
            }
            emit_shape::DISC => {
                let r = random.range(s1, s0);
                let angle = random.int_range(0, LARGEST_ANGLE);
                [cos16(angle) * r, 0.0, sin16(angle) * r]
            }
            _ => [0.0; 3],
        };
        q.display = [0.0; 3];
        for (record, e) in p.physics.iter().zip(q.physics.iter_mut()) {
            let x = random.range(record.min[0], record.max[0]);
            let y = random.range(record.min[1], record.max[1]);
            let z = random.range(record.min[2], record.max[2]);
            e.v = [x, y, z];
            e.period = record.period;
            match record.kind {
                motion_kind::SINE => {
                    e.phase = match record.mode {
                        sine_phase_mode::SHARED => [random.range(0.0, 360.0); 3],
                        sine_phase_mode::PER_AXIS => {
                            let a = random.range(0.0, 360.0);
                            let b = random.range(0.0, 360.0);
                            let c = random.range(0.0, 360.0);
                            [a, b, c]
                        }
                        _ => [0.0; 3],
                    };
                }
                motion_kind::RADIAL => {
                    let d = normalize_skip(position);
                    e.v = d.map(|c| c * x);
                    for k in 0..3 {
                        q.display[k] += e.v[k] * delta_time;
                    }
                }
                motion_kind::VELOCITY => {
                    if record.mode == VELOCITY_ROTATED_BY_NODE {
                        e.v = transform_direction(world, e.v);
                    }
                    for k in 0..3 {
                        q.display[k] += e.v[k] * delta_time;
                    }
                }
                _ => {}
            }
        }
        if p.shape == emit_shape::TRAIL {
            if self.history_length == 1 {
                position = std::array::from_fn(|k| position[k] + self.history[0][k]);
            } else {
                let t = (i + 1) as f32 / n as f32;
                let u = 1.0 - t;
                position = std::array::from_fn(|k| position[k] + (self.history[0][k] * t + self.history[1][k] * u));
                let bulge = TRAIL_BULGE_PEAK - (t - 0.5) * (t - 0.5);
                if bulge > 0.0 {
                    position = std::array::from_fn(|k| position[k] + self.trail_direction[k] * bulge);
                }
            }
        } else if p.shape != emit_shape::MODEL_POINT && p.space >= FIRST_WORLD_SPACE {
            position = transform_point(world, position);
        }
        q.base = position;
        q.position = position;
        if p.face_velocity && p.billboard {
            q.face_vector = q.display;
        } else {
            q.rotation = random.int_range(p.rotation[1], p.rotation[0]);
            q.spin = random.int_range(p.spin[1], p.spin[0]);
        }
        q.display = [0.0; 3];
        q.color_index = 0;
        q.scale_index = 0;
        q.age = delta_time;
        q.color_t = delta_time;
        q.scale_t = 0.0;
        q.flip_t = delta_time;
        q.curve_t = 0.0;
        q.curve_index = 1;
        q.flags = RANDOM_COLOR_PENDING;

        if p.colors.len() > 1 {
            let last = p.colors[p.colors.len() - 1];
            q.color_previous = match last.kind {
                color_key_kind::RANDOM => random_color(random, last.color_b, last.color_a),
                color_key_kind::SINE => lerp_color(last.color_b, last.color_a, 0.5),
                _ => last.color_a,
            };
        }
        if let Some(&k0) = p.colors.first() {
            evaluate_color_key(q, &k0, random);
            q.color_key = if k0.interpolation == INTERPOLATE_FROM_PREVIOUS_COLOR && k0.duration > EPSILON { lerp_color(q.color_previous, q.color_current, q.color_t / k0.duration) } else { q.color_current };
        } else {
            q.color_key = OPAQUE_WHITE;
        }

        if let Some(&first) = p.scales.first() {
            if p.scales.len() > 1 {
                let last = p.scales[p.scales.len() - 1];
                q.scale_t = last.duration;
                evaluate_scale_key(q, &last);
                q.scale_x_previous = q.sx;
                q.scale_y_previous = q.sy;
                q.scale_t = 0.0;
                evaluate_scale_key(q, &first);
                if first.duration > EPSILON {
                    let t = q.color_t / first.duration;
                    q.w = lerp(q.scale_x_previous, q.sx, t) * q.w0;
                    q.h = lerp(q.scale_y_previous, q.sy, t) * q.h0;
                } else {
                    q.w = q.sx * q.w0;
                    q.h = q.sy * q.h0;
                }
            } else {
                evaluate_scale_key(q, &first);
                q.w = q.sx * q.w0;
                q.h = q.sy * q.h0;
            }
        } else {
            q.w = q.w0;
            q.h = q.h0;
        }
        q.scale_t = delta_time;

        let last_frame = p.last_frame();
        q.frame = if last_frame > 1 && matches!(p.flip_mode, flip_mode::SEQUENTIAL_RANDOM_START | flip_mode::RANDOM) { random.randint(last_frame) } else { 0 };
        q.uv = frame_uv(p, q.frame);

        self.active.push(slot);
        self.spawned += 1;
        if p.stop_mode == stop_mode::AFTER_SPAWNS && self.spawned >= p.stop_value as i32 {
            self.stopped = true;
        }
        true
    }

    /// `0x1338580`, head first.
    fn update(&mut self, p: &Sgl3DParameters, delta_time: f32, world: &Matrix4) {
        let force = if p.forces.is_empty() { None } else { Some(self.step_force(p, delta_time)) };
        let (msx, msy) = if p.matrix_scale {
            (world[0][0].hypot(world[1][0]).hypot(world[2][0]), world[0][1].hypot(world[1][1]).hypot(world[2][1]))
        } else {
            (1.0, 1.0)
        };
        let last_frame = p.last_frame();
        let frame_duration = p.frame_duration();
        let face = p.face_velocity && p.billboard;
        let random = &mut self.random;
        for &slot in self.active.iter().rev() {
            let q = &mut self.pool[slot];
            let mut position = [0.0_f32; 3];
            let mut accumulated = [0.0_f32; 3];
            for (record, e) in p.physics.iter().zip(q.physics.iter()) {
                // Unlike type 209, each record is gated on the particle's own age.
                if record.start > q.age {
                    continue;
                }
                match record.kind {
                    motion_kind::VELOCITY | motion_kind::RADIAL => {
                        for (a, v) in accumulated.iter_mut().zip(e.v) {
                            *a += v * delta_time;
                        }
                    }
                    motion_kind::ACCELERATION => {
                        let t = q.age - record.start;
                        for (a, v) in accumulated.iter_mut().zip(e.v) {
                            *a += v * t;
                        }
                    }
                    motion_kind::SINE => {
                        let mut t = q.age - record.start;
                        if e.period > EPSILON {
                            while t >= e.period {
                                t -= e.period;
                            }
                        }
                        let fraction = t / e.period * 360.0;
                        for ((p, v), ph) in position.iter_mut().zip(e.v).zip(e.phase) {
                            *p += sin16(wrap_angle(fraction, ph)) * v;
                        }
                    }
                    _ => {}
                }
            }
            let s = velocity_scale(p, q);
            let velocity = accumulated.map(|a| a * s);
            for i in 0..3 {
                position[i] += q.base[i];
                q.display[i] += velocity[i];
                if let Some(f) = force {
                    q.display[i] += f[i];
                }
                position[i] += q.display[i];
            }
            q.position = position;
            update_color(p, q, random);
            update_scale(p, q);
            if p.matrix_scale {
                q.w *= msx;
                q.h *= msy;
            }
            if last_frame > 1 {
                update_flipbook(p, q, random, last_frame, frame_duration);
            }
            let delta_v = p.death_value;
            // Modes 10 and 11 are the literal exe expression.
            let distance = q.position[0] * q.position[0] + 2.0 * q.position[1] + 2.0 * q.position[2];
            let dead = match p.death_mode {
                death_mode::AGE => q.age >= delta_v,
                death_mode::POSITION_X_ABOVE => q.position[0] >= delta_v,
                death_mode::POSITION_X_BELOW => q.position[0] <= delta_v,
                death_mode::POSITION_Y_ABOVE => q.position[1] >= delta_v,
                death_mode::POSITION_Y_BELOW => q.position[1] <= delta_v,
                death_mode::POSITION_Z_ABOVE => q.position[2] >= delta_v,
                death_mode::POSITION_Z_BELOW => q.position[2] <= delta_v,
                death_mode::DISTANCE_ABOVE => distance >= self.death_squared,
                death_mode::DISTANCE_BELOW => distance <= self.death_squared,
                _ => false,
            };
            if dead {
                q.flags |= DEAD;
            }
            if face {
                q.face_vector = velocity;
            } else {
                q.rotation = q.rotation.wrapping_add((q.spin as f32 * delta_time) as i32);
            }
            q.age += delta_time;
            q.color_t += delta_time;
            q.scale_t += delta_time;
            q.flip_t += delta_time;
            q.curve_t += delta_time;
        }
    }
}

/// Velocity multiplier from the `(value, duration)` curve.
fn velocity_scale(p: &Sgl3DParameters, q: &mut Particle) -> f32 {
    let c = &p.curve;
    if c.len() < 2 {
        return c.first().map_or(1.0, |k| k.0);
    }
    q.curve_index = q.curve_index.clamp(1, c.len() - 1);
    // Bounded so an all-zero looping curve cannot hang (the exe would spin forever).
    for _ in 0..CURVE_ADVANCE_LIMIT {
        if q.curve_t <= c[q.curve_index].1 {
            break;
        }
        q.curve_t -= c[q.curve_index].1;
        q.curve_index += 1;
        if q.curve_index >= c.len() {
            if p.curve_loop {
                q.curve_index = 1;
            } else {
                q.curve_index = c.len() - 1;
                q.curve_t = c[q.curve_index].1;
            }
        }
    }
    let (v0, (v1, d)) = (c[q.curve_index - 1].0, c[q.curve_index]);
    lerp(v0, v1, q.curve_t / d)
}

fn evaluate_color_key(q: &mut Particle, k: &ColorKey2D, random: &mut ExeRandom) {
    match k.kind {
        color_key_kind::RANDOM => {
            if q.flags & RANDOM_COLOR_PENDING != 0 {
                q.color_current = random_color(random, k.color_b, k.color_a);
                q.flags &= !RANDOM_COLOR_PENDING;
            }
        }
        color_key_kind::SINE => q.color_current = sine_color(k.color_b, k.color_a, wrap_angle(period_degrees(q.color_t, k.period), k.phase)),
        _ => q.color_current = k.color_a,
    }
}

/// `0x133a140`; the node-colour blend it ends with is applied at draw time (same frame, same colour).
fn update_color(p: &Sgl3DParameters, q: &mut Particle, random: &mut ExeRandom) {
    let keys = &p.colors;
    if keys.is_empty() {
        q.color_key = OPAQUE_WHITE;
        return;
    }
    if keys.len() == 1 {
        evaluate_color_key(q, &keys[0], random);
        q.color_key = q.color_current;
        return;
    }
    let duration = keys[q.color_index].duration;
    if q.color_t >= duration {
        q.color_previous = q.color_current;
        q.flags |= RANDOM_COLOR_PENDING;
        q.color_index += 1;
        q.color_t -= duration;
        if q.color_index >= keys.len() {
            if p.color_loop {
                q.color_index = 0;
            } else {
                q.color_t = duration;
                q.color_index = keys.len() - 1;
            }
        }
    }
    let k = keys[q.color_index];
    evaluate_color_key(q, &k, random);
    q.color_key = if k.interpolation == INTERPOLATE_FROM_PREVIOUS_COLOR {
        if k.duration > EPSILON {
            let t = q.color_t / k.duration;
            if t >= 1.0 { q.color_current } else { lerp_color(q.color_previous, q.color_current, t) }
        } else {
            q.color_previous
        }
    } else {
        q.color_current
    };
}

#[allow(clippy::manual_midpoint, reason = "exe operation order")]
fn evaluate_scale_key(q: &mut Particle, k: &ScaleKey2D) {
    if k.kind == scale_key_kind::SINE {
        let s = (sin16(wrap_angle(period_degrees(q.scale_t, k.period), k.phase)) + 1.0) * 0.5;
        q.sx = s * (k.sx - k.sx2) + k.sx2;
        q.sy = s * (k.sy - k.sy2) + k.sy2;
    } else {
        q.sx = k.sx;
        q.sy = k.sy;
    }
}

/// `0x133a2f0`; unlike type 209 the key fraction is clamped to `[0, 1]`.
fn update_scale(p: &Sgl3DParameters, q: &mut Particle) {
    let keys = &p.scales;
    if keys.is_empty() {
        q.w = q.w0;
        q.h = q.h0;
        return;
    }
    if keys.len() == 1 {
        evaluate_scale_key(q, &keys[0]);
        q.w = q.sx * q.w0;
        q.h = q.sy * q.h0;
        return;
    }
    let duration = keys[q.scale_index].duration;
    if q.scale_t >= duration {
        q.scale_x_previous = q.sx;
        q.scale_y_previous = q.sy;
        q.scale_index += 1;
        q.scale_t -= duration;
        if q.scale_index >= keys.len() {
            if p.scale_loop {
                q.scale_index = 0;
            } else {
                q.scale_t = duration;
                q.scale_index = keys.len() - 1;
            }
        }
    }
    let k = keys[q.scale_index];
    evaluate_scale_key(q, &k);
    let t = if k.duration > EPSILON {
        let t = q.scale_t / k.duration;
        if t > 1.0 { 1.0 } else { t.max(0.0) }
    } else {
        0.0
    };
    q.w = lerp(q.scale_x_previous, q.sx, t) * q.w0;
    q.h = lerp(q.scale_y_previous, q.sy, t) * q.h0;
}

/// `0x133a4e0`.
fn update_flipbook(p: &Sgl3DParameters, q: &mut Particle, random: &mut ExeRandom, last_frame: i32, frame_duration: f32) {
    if q.flip_t < frame_duration {
        return;
    }
    q.flip_t -= frame_duration;
    match p.flip_mode {
        flip_mode::SEQUENTIAL | flip_mode::SEQUENTIAL_RANDOM_START => {
            q.frame += 1;
            if q.frame > last_frame {
                q.frame = if p.flip_loop { 0 } else { q.frame - 1 };
            }
        }
        flip_mode::RANDOM => {
            // A particle on frame 0 stays there without drawing.
            if q.frame > 0 {
                let mut f = random.randint(last_frame - 1);
                if f >= q.frame {
                    f += 1;
                }
                if f > last_frame {
                    f = 0;
                }
                q.frame = f;
            } else {
                q.frame = 0;
            }
        }
        _ => return,
    }
    q.uv = frame_uv(p, q.frame);
}

/// UV rect of flipbook frame `f`.
fn frame_uv(p: &Sgl3DParameters, f: i32) -> [f32; 4] {
    let columns = p.columns;
    let rows = p.effective_rows();
    let delta_u = if columns > 0 { 1.0 / columns as f32 } else { 0.0 };
    let delta_v = if rows > 0 { 1.0 / rows as f32 } else { 0.0 };
    let (cx, cy) = if columns > 0 { (f % columns, f / columns) } else { (0, 0) };
    let u0 = cx as f32 * delta_u;
    let v0 = cy as f32 * delta_v;
    [u0, v0, u0 + delta_u, v0 + delta_v]
}

/// `0x133a650`: screen-space angle of velocity `q.face_vector` at the particle, through the node
/// matrix when particles are node-local (`+0x44 < 2`).
fn face_angle(p: &Sgl3DParameters, q: &Particle, world: &Matrix4, view: &Sgl3DView) -> i32 {
    let (a, b) = if p.space < FIRST_WORLD_SPACE { (transform_point(world, q.position), transform_direction(world, q.face_vector)) } else { (q.position, q.face_vector) };
    let d = sub(a, b);
    let sa = view.project(a);
    let sd = view.project(d);
    let (mut delta_x, mut delta_y) = (sa[0] - sd[0], sa[1] - sd[1]);
    let l2 = delta_x * delta_x + delta_y * delta_y;
    if !(l2.abs() < EPSILON || (l2 - 1.0).abs() < EPSILON) {
        let inverse = 1.0 / l2.sqrt();
        delta_x *= inverse;
        delta_y *= inverse;
    }
    if delta_x > 0.0 { asin16(delta_y).wrapping_add(angle16::HALF_TURN) } else { asin16(-delta_y) }
}

// Output.

/// One camera-facing particle quad in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sgl3DQuad {
    /// Corners `[tl, bl, tr, br]`; triangles are `(tl, bl, tr)` and `(tr, bl, br)`.
    pub corners: [[f32; 3]; 4],
    pub uv: [[f32; 2]; 4],
    /// `0xAABBGGRR` vertex colour with the node colour blended in.
    pub color: u32,
}

/// `0x13380a0` + `0x14c7180`: centre through the node matrix when node-local, then corners offset
/// along the camera's right/up axes by the half size rotated by `rotation` (or the face-velocity angle).
fn build_quads(p: &Sgl3DParameters, e: &Emitter, world: &Matrix4, view: &Sgl3DView, node_color: u32, out: &mut Vec<Sgl3DQuad>) {
    let local = p.local_space();
    let face = p.face_velocity && p.billboard;
    for &slot in e.active.iter().rev() {
        let q = &e.pool[slot];
        let c = if local { transform_point(world, q.position) } else { q.position };
        let rotation = if face { face_angle(p, q, world, view) } else { q.rotation };
        let (a, b) = (q.w, q.h);
        let (e24, e28, e14, e2c) = if rotation == 0 {
            (a, a, b, b)
        } else {
            let (s, k) = (sin16(rotation), cos16(rotation));
            (k * a + s * b, k * a - s * b, k * b - s * a, s * a + k * b)
        };
        let corner = |ox: f32, oy: f32| std::array::from_fn(|i| c[i] + ox * view.right[i] + oy * view.up[i]);
        let [u0, v0, u1, v1] = q.uv;
        out.push(Sgl3DQuad {
            corners: [corner(-e24, e14), corner(-e28, -e2c), corner(e28, e2c), corner(e24, -e14)],
            uv: [[u0, v0], [u0, v1], [u1, v0], [u1, v1]],
            color: blend_color(node_color, q.color_key, p.color_blend),
        });
    }
}

/// Cached emitter after game frame `frame`, plus replay checkpoints.
struct Simulation {
    parameters: Sgl3DParameters,
    seed: u64,
    delta_time: f32,
    frame: i64,
    emitter: Emitter,
    checkpoints: Vec<(i64, Emitter)>,
}

thread_local! {
    static SIMULATIONS: RefCell<HashMap<(usize, usize, usize, usize), Simulation>> = RefCell::new(HashMap::new());
}

/// Draw state for one emitter evaluation.
#[derive(Clone, Copy)]
#[allow(missing_debug_implementations, reason = "holds a closure")]
pub struct Sgl3DFrame<'a> {
    /// Identity of the emitter instance (scene, node table, motion, node index).
    pub key: (usize, usize, usize, usize),
    pub seed: u64,
    /// 60 Hz game frame; frames before `0` show frame `0`.
    pub frame: i64,
    /// Node `TimeRate` step per game frame.
    pub delta_time: f32,
    /// Node world matrix now.
    pub world: &'a Matrix4,
    /// Node world matrix at game frame `k`, for emitters whose replay depends on past matrices.
    pub world_at: Option<&'a dyn Fn(i64) -> Matrix4>,
    pub view: Sgl3DView,
    /// Camera at game frame `k`, for sorted emitters whose replay depends on past sort orders.
    pub view_at: Option<&'a dyn Fn(i64) -> Sgl3DView>,
    /// `0xAABBGGRR` node colour.
    pub node_color: u32,
}

impl Sgl3DFrame<'_> {
    fn world_for(&self, p: &Sgl3DParameters, k: i64) -> Matrix4 {
        match self.world_at {
            Some(f) if p.needs_world_history() => f(k),
            _ => *self.world,
        }
    }

    fn view_for(&self, p: &Sgl3DParameters, k: i64) -> Sgl3DView {
        match self.view_at {
            Some(f) if p.sort_order_matters() => f(k),
            _ => self.view,
        }
    }
}

fn prewarmed(p: &Sgl3DParameters, f: &Sgl3DFrame<'_>) -> Emitter {
    let mut e = Emitter::new(p, f.seed);
    if p.prewarm > 0 {
        let world = f.world_for(p, 0);
        for _ in 0..p.prewarm {
            e.frame(p, 1.0, &world);
        }
    }
    e
}

/// Appends the emitter's quads after `f.frame` game frames. The emitter is replayed from its
/// prewarmed state with `f.dt` per frame and cached, so forward playback costs one step per frame.
/// Each step's depth sort uses that frame's camera (`f.view_at`) when the order feeds back into the sim.
pub fn sgl3d_quads(p: &Sgl3DParameters, f: &Sgl3DFrame<'_>, out: &mut Vec<Sgl3DQuad>) {
    if p.draw_type != DRAW_TYPE_TEXTURED_QUADS {
        return;
    }
    let frame = f.frame.max(0);
    let delta_time = if f.delta_time.is_finite() && f.delta_time > 0.0 { f.delta_time } else { 1.0 };
    SIMULATIONS.with(|cell| {
        let mut map = cell.borrow_mut();
        let stale = map.get(&f.key).is_none_or(|s| s.parameters != *p || s.seed != f.seed || (s.delta_time - delta_time).abs() > DELTA_TIME_TOLERANCE);
        if stale {
            if map.len() > CACHED_SIMULATION_LIMIT {
                map.clear();
            }
            map.insert(f.key, Simulation { parameters: p.clone(), seed: f.seed, delta_time, frame: -1, emitter: prewarmed(p, f), checkpoints: Vec::new() });
        }
        let Some(simulation) = map.get_mut(&f.key) else { return };
        if frame < simulation.frame {
            if let Some((cf, e)) = simulation.checkpoints.iter().rev().find(|(cf, _)| *cf <= frame) {
                simulation.frame = *cf;
                simulation.emitter = e.clone();
            } else {
                simulation.frame = -1;
                simulation.emitter = prewarmed(p, f);
            }
        }
        while simulation.frame < frame {
            let k = simulation.frame + 1;
            let world = f.world_for(p, k);
            simulation.emitter.frame(p, delta_time, &world);
            simulation.emitter.depth_sort(p, &world, &f.view_for(p, k));
            simulation.frame = k;
            if simulation.frame % CHECKPOINT_EVERY == 0 && simulation.checkpoints.len() < MAX_CHECKPOINTS && simulation.checkpoints.last().is_none_or(|(cf, _)| *cf < simulation.frame) {
                simulation.checkpoints.push((simulation.frame, simulation.emitter.clone()));
            }
        }
        build_quads(p, &simulation.emitter, f.world, &f.view, f.node_color, out);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY: Matrix4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    const VIEW: Sgl3DView = Sgl3DView { eye: [0.0, 0.0, 100.0], right: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0], fov_degrees: 60.0 };

    fn base_parameters() -> Sgl3DParameters {
        Sgl3DParameters {
            colors: vec![ColorKey2D { kind: 0, color_a: 0xffff_ffff, color_b: 0, interpolation: 0, duration: 0.0, period: 0.0, phase: 0.0 }],
            scales: Vec::new(),
            physics: vec![Physics2D { min: [1.0, 0.0, 0.0], max: [1.0, 0.0, 0.0], kind: 0, start: 0.0, mode: 0, period: 0.0 }],
            forces: Vec::new(),
            curve: Vec::new(),
            shape: 5,
            size: [0.0; 3],
            trail_step: 0.0,
            space: 0,
            draw_type: 5,
            max_particles: 64,
            prewarm: 0,
            interval: 10.0,
            interval_random: -1.0,
            count: 1,
            count_random: -1,
            stop_mode: 0,
            stop_value: 0.0,
            death_mode: 1,
            death_value: 25.0,
            width: [4.0, -1.0],
            height: [-1.0, -1.0],
            rotation: [0, 0],
            spin: [0, 0],
            billboard: true,
            sort: false,
            face_velocity: false,
            color_blend: 0,
            color_loop: false,
            matrix_scale: false,
            scale_loop: false,
            columns: 1,
            rows: 1,
            flip_mode: 0,
            flip_frames: -1,
            flip_duration: -1.0,
            flip_loop: false,
            curve_loop: false,
        }
    }

    fn run(p: &Sgl3DParameters, frames: usize) -> Emitter {
        let mut e = Emitter::new(p, 9);
        for _ in 0..frames {
            e.frame(p, 1.0, &IDENTITY);
            e.depth_sort(p, &IDENTITY, &VIEW);
        }
        e
    }

    #[test]
    fn parses_block_offsets() {
        let mut b = vec![0_u8; 0x200];
        let put = |b: &mut Vec<u8>, o: usize, v: u32| b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        put(&mut b, 0x30, 3);
        put(&mut b, 0x44, 2);
        put(&mut b, 0x4c, 5);
        put(&mut b, 0x54, 200);
        put(&mut b, 0x60, 2.5_f32.to_bits());
        put(&mut b, 0x64, (-1.0_f32).to_bits());
        put(&mut b, 0x80, 8.0_f32.to_bits());
        put(&mut b, 0xa4, 1);
        put(&mut b, 0xbc, 4);
        put(&mut b, 0xc4, 10);
        put(&mut b, 0xd4, 1);
        put(&mut b, 0xc8, u32::MAX);
        assert!(Sgl3DParameters::parse(&b, 0).is_none(), "q = 0 is no block");
        let mut wide = vec![0_u8; 4];
        wide.extend_from_slice(&b);
        let p = Sgl3DParameters::parse(&wide, 4).unwrap();
        assert_eq!((p.shape, p.space, p.draw_type, p.max_particles), (3, 2, 5, 200));
        assert_eq!((p.interval, p.interval_random, p.width[0]), (2.5, -1.0, 8.0));
        assert!(p.sort && !p.billboard && p.curve_loop);
        assert_eq!((p.columns, p.effective_rows(), p.flip_mode, p.last_frame()), (4, 4, 10, 15));
        assert!(p.needs_world_history());
        assert!(Sgl3DParameters::parse(&wide, wide.len() - 0x80).is_none());
    }

    #[test]
    fn constant_velocity_moves_one_unit_per_update() {
        let p = base_parameters();
        let e = run(&p, 40);
        assert_ne!(e.active.len(), 0);
        for &i in &e.active {
            let q = &e.pool[i];
            // Spawned with age = dt, then one unit per update.
            let updates = q.age - 1.0;
            assert!((q.position[0] - updates).abs() < 1e-4, "x {} after {updates} updates", q.position[0]);
            assert_eq!(q.w, 2.0);
        }
        // One spawn every 11 frames (timer must exceed the interval), each living 25 updates.
        assert!(e.active.len() <= 3);
    }

    #[test]
    fn spin_and_quad_corners() {
        let mut p = base_parameters();
        p.physics.clear();
        p.rotation = [0x4000, 0x4000];
        let e = run(&p, 12);
        let mut out = Vec::new();
        build_quads(&p, &e, &IDENTITY, &VIEW, 0xffff_ffff, &mut out);
        let q = out.first().unwrap();
        // 90 degrees: R(x, y) = (-y, x), so TL = R(-A, B) = (-B, -A) with A = B = 2.
        let top_left = q.corners[0];
        assert!((top_left[0] + 2.0).abs() < 1e-4 && (top_left[1] + 2.0).abs() < 1e-4, "{top_left:?}");
        let bottom_right = q.corners[3];
        assert!((bottom_right[0] - 2.0).abs() < 1e-4 && (bottom_right[1] - 2.0).abs() < 1e-4, "{bottom_right:?}");
        assert_eq!(q.uv, [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]]);
    }

    #[test]
    fn depth_sort_puts_farthest_first() {
        let mut p = base_parameters();
        p.sort = true;
        p.physics[0].min = [0.0, 0.0, 1.0];
        p.physics[0].max = [0.0, 0.0, 1.0];
        p.interval = 0.0;
        let e = run(&p, 6);
        let zs: Vec<f32> = e.active.iter().rev().map(|&i| e.pool[i].position[2]).collect();
        assert!(zs.windows(2).all(|w| w[0] <= w[1]), "{zs:?}");
    }

    #[test]
    fn face_velocity_angle_follows_screen_motion() {
        let mut q = Particle { position: [0.0, 0.0, 0.0], face_vector: [1.0, 0.0, 0.0], ..Particle::default() };
        let mut p = base_parameters();
        p.face_velocity = true;
        // Moving right on screen: dx = sxA - sxD > 0 (D is behind A), so angle = asin(0) + 0x8000.
        assert_eq!(face_angle(&p, &q, &IDENTITY, &VIEW), 0x8000);
        q.face_vector = [-1.0, 0.0, 0.0];
        assert_eq!(face_angle(&p, &q, &IDENTITY, &VIEW), 0);
        p.space = 2;
        q.face_vector = [0.0, 1.0, 0.0];
        // Up in world is up on screen (y down): dy = syA - syD < 0, dx = 0 -> asin(1).
        assert_eq!(face_angle(&p, &q, &IDENTITY, &VIEW), asin16(1.0));
    }

    #[test]
    fn cached_replay_matches_fresh_and_seeks_back() {
        let mut p = base_parameters();
        p.colors = vec![
            ColorKey2D { kind: 1, color_a: 0xff00_ff00, color_b: 0x0000_00ff, interpolation: 1, duration: 5.0, period: 0.0, phase: 0.0 },
            ColorKey2D { kind: 1, color_a: 0xffff_0000, color_b: 0x0000_ff00, interpolation: 1, duration: 5.0, period: 0.0, phase: 0.0 },
        ];
        p.physics[0].min = [-1.0, -1.0, -1.0];
        p.interval = 1.0;
        p.count = 3;
        let make = |frame: i64, key: usize| {
            let f = Sgl3DFrame { key: (1, 2, 3, key), seed: 77, frame, delta_time: 1.0, world: &IDENTITY, world_at: None, view: VIEW, view_at: None, node_color: 0xffff_ffff };
            let mut out = Vec::new();
            sgl3d_quads(&p, &f, &mut out);
            out
        };
        let a: Vec<_> = (0..300).map(|k| make(k, 0)).collect();
        let back = make(120, 0);
        assert_eq!(back, a[120]);
        assert_eq!(make(299, 1), a[299]);
        assert_ne!(a[299].len(), 0);
    }

    /// Parses and steps every `t=205` emitter in the game's AcroArts files (set `LUMINA_CHUSAN_DATA`).
    #[test]
    #[ignore = "needs CHUNITHM data"]
    fn game_3d_emitters_stay_finite() {
        let Ok(root) = std::env::var("LUMINA_CHUSAN_DATA") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let (mut files, mut emitters, mut unparsed) = (0, 0, 0);
        let view = Sgl3DView { eye: [0.0, 60.0, 400.0], right: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0], fov_degrees: 45.0 };
        while let Some(directory) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&directory) else { continue };
            for e in entries.flatten() {
                let path = e.path();
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_symlink() {
                    continue;
                }
                if ft.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().and_then(|x| x.to_str()) != Some("afb") {
                    continue;
                }
                let Ok(raw) = std::fs::read(&path) else { continue };
                let Some(scene) = crate::AfncScene::parse(&raw) else { continue };
                files += 1;
                for (ni, node) in scene.nodes.iter().enumerate() {
                    if node.node_type != 205 {
                        continue;
                    }
                    let crate::afnc::AfncNodeKind::Particle(specification) = &node.kind else {
                        unparsed += 1;
                        continue;
                    };
                    let Some(p) = specification.sgl3d.as_deref() else {
                        unparsed += 1;
                        continue;
                    };
                    emitters += 1;
                    let mut statistics = Vec::new();
                    for frame in [0_i64, 60, 600, 3600] {
                        let mut out = Vec::new();
                        let f = Sgl3DFrame { key: (9, ni, files, 0), seed: 5, frame, delta_time: 1.0, world: &IDENTITY, world_at: None, view, view_at: None, node_color: 0xffff_ffff };
                        sgl3d_quads(p, &f, &mut out);
                        assert!(out.len() <= p.max_particles);
                        for q in &out {
                            assert!(q.corners.iter().flatten().chain(q.uv.iter().flatten()).all(|v| v.is_finite()), "{} frame {frame}", path.display());
                        }
                        statistics.push(format!("f{frame}:{}", out.len()));
                    }
                    eprintln!("{} node {ni} shape {} space {} sort {} {}", path.display(), p.shape, p.space, p.sort, statistics.join(" "));
                }
            }
        }
        eprintln!("{files} files, {emitters} emitters, {unparsed} unparsed");
        assert_eq!(unparsed, 0);
    }
}
