//! Exe-exact port of `Sgl2DParticle2` (AFNC node type `209`) from chusanApp.exe: a CPU 2D particle
//! emitter stepped once per 60 Hz game frame in 1920x1080 screen pixels (top-left origin, y down) and
//! drawn through the node's world matrix.
//!
//! Frame driver: free dead particles (`0x1340540`), update (`0x1340870`), emit (`0x133e900`), build
//! vertices, then `elapsed += dt`. Prewarm runs the same sequence `+0x4c` times with `dt = 1`. The exe
//! seeds its shared xorshift RNG from the clock, so placement differs run to run; this port seeds a
//! private copy of the same generator per emitter so playback and seeking are stable.

use std::cell::RefCell;
use std::collections::HashMap;

type Matrix4 = [[f32; 4]; 4];

/// `0x195abc4`.
const EPSILON: f32 = 1.0e-7;
/// Degrees to 16-bit angle units.
const DEGREES_TO_ANGLE: f32 = 182.044_45;
/// `0x1952b90`: 16-bit angle unit to radians.
const ANGLE_TO_RADIANS: f32 = 9.587_38e-5;
/// `2^-31`.
const RANDOM_SCALE: f32 = 1.0 / 2_147_483_648.0;
/// Game frames between replay checkpoints.
const CHECKPOINT_EVERY: i64 = 1200;
const MAX_CHECKPOINTS: usize = 64;
/// Emitters kept between calls; one more empties the cache.
pub(crate) const CACHED_SIMULATION_LIMIT: usize = 256;
/// A cached emitter replays when its frame step changes by more than this.
pub(crate) const DELTA_TIME_TOLERANCE: f32 = 1e-6;

/// Largest values the parser accepts.
pub(crate) const MAXIMUM_ARRAY_LENGTH: usize = 4096;
pub(crate) const MAXIMUM_POOL_PARTICLES: usize = 100_000;
pub(crate) const MAXIMUM_PREWARM_FRAMES: i32 = 100_000;
/// Speed curve keys passed in one frame.
pub(crate) const CURVE_ADVANCE_LIMIT: i32 = 4096;

/// `interval_random` at or below this: the first interval is not random.
pub(crate) const NO_RANDOM_INTERVAL: f32 = -1.0;
/// Largest 16-bit angle a random direction can roll.
pub(crate) const LARGEST_ANGLE: i32 = 0xffff;
pub(crate) const OPAQUE_WHITE: u32 = 0xffff_ffff;
const ALPHA_MASK: u32 = 0xff00_0000;
const COLOR_WITHOUT_ALPHA_MASK: u32 = 0x00ff_ffff;
/// Z of a spawned particle before its motion.
const SPAWN_DEPTH: f32 = -1.0;
/// [`Sgl2DParameters::space`]: particles live in screen space.
const SCREEN_SPACE: i32 = 2;

/// Byte offsets in the data block; the arrays are a count followed by a pointer.
mod data_block {
    pub const SIZE: usize = 0xc4;
    /// Pointer word of an array, after its count.
    pub const ARRAY_POINTER: usize = 4;
    pub const COLOR_KEYS: usize = 0x00;
    pub const SCALE_KEYS: usize = 0x08;
    pub const MOTIONS: usize = 0x10;
    pub const FORCE_KEYS: usize = 0x18;
    pub const CURVE_KEYS: usize = 0x20;
    pub const SHAPE: usize = 0x28;
    pub const AREA: usize = 0x2c;
    pub const SECOND_AREA: usize = 0x30;
    pub const SPACE: usize = 0x3c;
    pub const MAXIMUM_PARTICLES: usize = 0x44;
    pub const PREWARM: usize = 0x4c;
    pub const INTERVAL: usize = 0x50;
    pub const INTERVAL_RANDOM: usize = 0x54;
    pub const COUNT: usize = 0x58;
    pub const COUNT_RANDOM: usize = 0x5c;
    pub const STOP_MODE: usize = 0x60;
    pub const STOP_VALUE: usize = 0x64;
    pub const DEATH_MODE: usize = 0x68;
    pub const DEATH_VALUE: usize = 0x6c;
    pub const WIDTH: usize = 0x70;
    pub const WIDTH_RANDOM: usize = 0x74;
    pub const HEIGHT: usize = 0x78;
    pub const HEIGHT_RANDOM: usize = 0x7c;
    pub const ROTATION: usize = 0x80;
    pub const ROTATION_RANDOM: usize = 0x84;
    pub const SPIN: usize = 0x88;
    pub const SPIN_RANDOM: usize = 0x8c;
    pub const FACE_VELOCITY: usize = 0x90;
    pub const COLOR_BLEND: usize = 0x94;
    pub const COLOR_LOOP: usize = 0x98;
    pub const MATRIX_SCALE: usize = 0x9c;
    pub const SCALE_LOOP: usize = 0xa0;
    pub const COLUMNS: usize = 0xa4;
    pub const ROWS: usize = 0xa8;
    pub const FLIP_MODE: usize = 0xac;
    pub const FLIP_FRAMES: usize = 0xb0;
    pub const FLIP_DURATION: usize = 0xb4;
    pub const FLIP_LOOP: usize = 0xb8;
    pub const CURVE_LOOP: usize = 0xbc;
}

/// Colour key record; its first word is the kind.
pub(crate) mod color_key_record {
    pub const SIZE: usize = 0x1c;
    pub const COLOR_A: usize = 4;
    pub const COLOR_B: usize = 8;
    pub const INTERPOLATION: usize = 0xc;
    pub const DURATION: usize = 0x10;
    pub const PERIOD: usize = 0x14;
    pub const PHASE: usize = 0x18;
}

/// Scale key record; its first word is the kind.
pub(crate) mod scale_key_record {
    pub const SIZE: usize = 0x20;
    pub const SCALE_X: usize = 4;
    pub const SCALE_Y: usize = 8;
    pub const SECOND_SCALE_X: usize = 0xc;
    pub const SECOND_SCALE_Y: usize = 0x10;
    pub const DURATION: usize = 0x14;
    pub const PERIOD: usize = 0x18;
    pub const PHASE: usize = 0x1c;
}

/// Motion record; it starts with the minimum vector.
pub(crate) mod motion_record {
    pub const SIZE: usize = 0x34;
    pub const MAXIMUM: usize = 0x10;
    pub const KIND: usize = 0x20;
    pub const START: usize = 0x24;
    pub const MODE: usize = 0x2c;
    pub const PERIOD: usize = 0x30;
}

/// Force key record; it starts with the minimum vector.
pub(crate) mod force_record {
    pub const SIZE: usize = 0x28;
    pub const MAXIMUM: usize = 0x10;
    pub const DURATION: usize = 0x20;
    pub const HOLD: usize = 0x24;
}

/// Speed curve key record; it starts with the value.
pub(crate) mod curve_record {
    pub const SIZE: usize = 0x08;
    pub const DURATION: usize = 4;
}

/// [`ColorKey2D::kind`]; every other value is `color_a` alone.
pub(crate) mod color_key_kind {
    pub const RANDOM: i32 = 1;
    pub const SINE: i32 = 4;
}
/// [`ColorKey2D::interpolation`].
pub(crate) const INTERPOLATE_FROM_PREVIOUS_COLOR: i32 = 1;

/// [`ScaleKey2D::kind`]; every other value is the first scale alone.
pub(crate) mod scale_key_kind {
    pub const SINE: i32 = 4;
}

/// [`Physics2D::kind`].
pub(crate) mod motion_kind {
    pub const VELOCITY: i32 = 0;
    pub const ACCELERATION: i32 = 1;
    pub const RADIAL: i32 = 2;
    pub const SINE: i32 = 3;
}

/// [`Physics2D::mode`] of a sine motion; every other value starts at phase zero.
pub(crate) mod sine_phase_mode {
    /// One random phase for the three axes.
    pub const SHARED: i32 = 1;
    pub const PER_AXIS: i32 = 2;
}

/// `stop_mode`: `stop_value` counts spawned particles or frames.
pub(crate) mod stop_mode {
    pub const AFTER_SPAWNS: i32 = 1;
    pub const AFTER_FRAMES: i32 = 2;
}

/// `death_mode`: what `death_value` limits.
pub(crate) mod death_mode {
    pub const AGE: i32 = 1;
    pub const POSITION_X_ABOVE: i32 = 4;
    pub const POSITION_X_BELOW: i32 = 5;
    pub const POSITION_Y_ABOVE: i32 = 6;
    pub const POSITION_Y_BELOW: i32 = 7;
    pub const POSITION_Z_ABOVE: i32 = 8;
    pub const POSITION_Z_BELOW: i32 = 9;
    pub const DISTANCE_ABOVE: i32 = 10;
    pub const DISTANCE_BELOW: i32 = 11;
}

/// `flip_mode`: order of the flipbook frames; every other value keeps the first frame.
pub(crate) mod flip_mode {
    pub const SEQUENTIAL: i32 = 0;
    pub const SEQUENTIAL_RANDOM_START: i32 = 1;
    pub const RANDOM: i32 = 10;
}

/// [`Sgl2DParameters::shape`]; every other value is the node origin.
mod emit_shape {
    pub const BOX: i32 = 2;
    pub const DISC: i32 = 3;
    pub const RANDOM_DIRECTION: i32 = 6;
}

/// Modes of [`blend_color`]; every other value keeps the node colour.
mod blend_mode {
    pub const ADD: i32 = 1;
    pub const SUBTRACT: i32 = 2;
    pub const AVERAGE: i32 = 3;
    pub const MULTIPLY: i32 = 4;
    /// Node colour with the particle's alpha.
    pub const PARTICLE_ALPHA: i32 = 6;
    /// Particle colour with the node's alpha.
    pub const PARTICLE_COLOR: i32 = 7;
}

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

/// Colour key (`+0x00/+0x04`, stride `0x1c`). Colours are `0xAABBGGRR` (byte 0 is red), as everywhere in AFB data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorKey2D {
    /// `1` = random between `color_b` and `color_a`, `4` = sine between them, else `color_a`.
    pub kind: i32,
    pub color_a: u32,
    pub color_b: u32,
    /// `1` = interpolate from the previous key's colour over `duration`.
    pub interpolation: i32,
    pub duration: f32,
    pub period: f32,
    pub phase: f32,
}

/// Scale key (`+0x08/+0x0c`, stride `0x20`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleKey2D {
    /// `4` = sine between `(sx, sy)` and `(sx2, sy2)`, else `(sx, sy)`.
    pub kind: i32,
    pub sx: f32,
    pub sy: f32,
    pub sx2: f32,
    pub sy2: f32,
    pub duration: f32,
    pub period: f32,
    pub phase: f32,
}

/// Motion record (`+0x10/+0x14`, stride `0x34`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Physics2D {
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// `0` = velocity, `1` = acceleration, `2` = radial velocity, `3` = sine offset.
    pub kind: i32,
    pub start: f32,
    /// Sine phase mode: `0` none, `1` one random phase, `2` one per axis.
    pub mode: i32,
    pub period: f32,
}

/// Force key (`+0x18/+0x1c`, stride `0x28`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Force2D {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub duration: f32,
    /// Non-zero = no interpolation from the previous force.
    pub hold: i32,
}

/// Parsed `Sgl2DParticle2` data block.
#[derive(Debug, Clone, PartialEq)]
pub struct Sgl2DParameters {
    pub colors: Vec<ColorKey2D>,
    pub scales: Vec<ScaleKey2D>,
    pub physics: Vec<Physics2D>,
    pub forces: Vec<Force2D>,
    /// Velocity multiplier curve `(value, duration)` (`+0x20/+0x24`).
    pub curve: Vec<(f32, f32)>,
    /// `+0x28`: `2` box, `3` disc, `6` random direction, else the node origin.
    pub shape: i32,
    /// `+0x2c/+0x30`: box size, or outer/inner radius.
    pub area: [f32; 2],
    /// `+0x3c`: `2` = particles live in screen space (spawned through the matrix, drawn without it).
    pub space: i32,
    pub max_particles: usize,
    pub prewarm: i32,
    pub interval: f32,
    pub interval_random: f32,
    pub count: i32,
    pub count_random: i32,
    /// `+0x60`: `1` = stop after `stop_value` spawns, `2` = stop after `stop_value` frames.
    pub stop_mode: i32,
    pub stop_value: f32,
    /// `+0x68`: `1` = age, `4..=9` = position bounds, `10/11` = distance.
    pub death_mode: i32,
    pub death_value: f32,
    /// `+0x70/+0x74`: width, width random low bound (`< 0` = fixed).
    pub width: [f32; 2],
    /// `+0x78/+0x7c`: height (`< 0` = width), height random low bound.
    pub height: [f32; 2],
    /// `+0x80/+0x84`: rotation range in 16-bit angle units.
    pub rotation: [i32; 2],
    /// `+0x88/+0x8c`: angular velocity range per frame.
    pub spin: [i32; 2],
    pub face_velocity: i32,
    /// `+0x94`: blend of the node colour with the key colour.
    pub color_blend: i32,
    pub color_loop: bool,
    pub matrix_scale: bool,
    pub scale_loop: bool,
    pub columns: i32,
    pub rows: i32,
    /// `+0xac`: `0/1` sequential (`1` with a random start), `10` random frame.
    pub flip_mode: i32,
    /// `+0xb0`: last frame index (`< 0` = `cols * rows - 1`).
    pub flip_frames: i32,
    pub flip_duration: f32,
    pub flip_loop: bool,
    pub curve_loop: bool,
}

impl Sgl2DParameters {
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
            area: [rd_f32(b, q + data_block::AREA), rd_f32(b, q + data_block::SECOND_AREA)],
            space: rd_i32(b, q + data_block::SPACE),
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
            face_velocity: rd_i32(b, q + data_block::FACE_VELOCITY),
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

    /// `[0x160]`: last flipbook frame index.
    fn last_frame(&self) -> i32 {
        if self.flip_frames < 0 { self.columns.wrapping_mul(self.rows) - 1 } else { self.flip_frames }
    }

    /// `[0x168]`: rows, defaulting to `cols`.
    fn effective_rows(&self) -> i32 {
        if self.rows < 1 { self.columns } else { self.rows }
    }

    /// `[0x190]`: frames per flipbook cell (`lifetime / last frame` when unset).
    fn frame_duration(&self) -> f32 {
        if self.flip_duration < 0.0 {
            let n = self.last_frame();
            if n == 0 { 0.0 } else { self.death_value / n as f32 }
        } else {
            self.flip_duration
        }
    }
}

// Exe math helpers.

/// State used for a zero seed.
const ZERO_SEED_REPLACEMENT: u64 = 0x2545_f491_4f6c_dd1d;
/// Mixed into the low word of the state, shifted left by the word's own low bits.
const RANDOM_SCRAMBLE: u32 = 0xac89_7965_u32;
const RANDOM_SCRAMBLE_SHIFT_MASK: u32 = 3;
/// The generator returns 31 bits.
const RANDOM_OUTPUT_MASK: u32 = 0x7fff_ffff;

/// The exe's 64-bit xorshift generator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExeRandom {
    state: u64,
}

impl ExeRandom {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self { state: if seed == 0 { ZERO_SEED_REPLACEMENT } else { seed } }
    }

    /// One step; returns the low 31 bits of the new state.
    pub fn next_u31(&mut self) -> u32 {
        let mut low = self.state as u32;
        let high = (self.state >> 32) as u32;
        low ^= RANDOM_SCRAMBLE << (low & RANDOM_SCRAMBLE_SHIFT_MASK);
        let mut x = (u64::from(high) << 32) | u64::from(low);
        x ^= ((x ^ (x >> 1)) >> 2) ^ ((x ^ (x << 1)) << 2);
        self.state = x;
        (x as u32) & RANDOM_OUTPUT_MASK
    }

    /// `r * (b - a) * 2^-31 + a`.
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        (self.next_u31() as f32 * (b - a)) * RANDOM_SCALE + a
    }

    /// `r % (n + 1)` with C signed remainder.
    pub fn randint(&mut self, n: i32) -> i32 {
        let r = self.next_u31() as i32;
        let d = n.wrapping_add(1);
        if d == 0 { 0 } else { r.wrapping_rem(d) }
    }

    /// `a` if `a == b`, else `a + randint(|b - a|)`.
    pub fn int_range(&mut self, a: i32, b: i32) -> i32 {
        if a == b { a } else { a.wrapping_add(self.randint(b.wrapping_sub(a).wrapping_abs())) }
    }
}

/// Taylor coefficients of the sine: `1 / 3!` and `1 / 5!`.
const SINE_CUBIC_COEFFICIENT: f32 = 0.166_666_67;
const SINE_QUINTIC_COEFFICIENT: f32 = 0.008_333_334;
/// Taylor coefficients of the cosine: `1 / 4!` and `1 / 6!`.
const COSINE_QUARTIC_COEFFICIENT: f32 = 0.041_666_668;
const COSINE_SEXTIC_COEFFICIENT: f32 = 0.001_388_888_9;

/// Angles of 65536 units per turn, and the octants [`sin16`] tells apart by their start.
pub(crate) mod angle16 {
    pub const WRAP_MASK: i32 = 0xffff;
    pub const OCTANT_MASK: i32 = 0xe000;
    pub const SECOND_OCTANT: i32 = 0x2000;
    pub const THIRD_OCTANT: i32 = 0x4000;
    pub const FOURTH_OCTANT: i32 = 0x6000;
    pub const FIFTH_OCTANT: i32 = 0x8000;
    pub const SIXTH_OCTANT: i32 = 0xa000;
    pub const SEVENTH_OCTANT: i32 = 0xc000;
    pub const QUARTER_TURN: i32 = 0x4000;
    pub const HALF_TURN: i32 = 0x8000;
    pub const THREE_QUARTER_TURN: i32 = 0xc000;
    pub const FULL_TURN: i32 = 0x10000;
}

fn polynomial_sin(x: f32) -> f32 {
    let x2 = x * x;
    x * (1.0 - x2 * (SINE_CUBIC_COEFFICIENT - x2 * SINE_QUINTIC_COEFFICIENT))
}

fn polynomial_cos(x: f32) -> f32 {
    let x2 = x * x;
    1.0 + x2 * (x2 * (COSINE_QUARTIC_COEFFICIENT - x2 * COSINE_SEXTIC_COEFFICIENT) - 0.5)
}

/// Octant polynomial sine of a 16-bit angle (`0x12a8100`; `0x12a8340` is the sin/cos pair).
#[must_use]
pub fn sin16(a: i32) -> f32 {
    let c = a & angle16::WRAP_MASK;
    match c & angle16::OCTANT_MASK {
        0 => polynomial_sin(c as f32 * ANGLE_TO_RADIANS),
        angle16::SECOND_OCTANT | angle16::THIRD_OCTANT => polynomial_cos((c - angle16::QUARTER_TURN) as f32 * ANGLE_TO_RADIANS),
        angle16::FOURTH_OCTANT | angle16::FIFTH_OCTANT => -polynomial_sin((c - angle16::HALF_TURN) as f32 * ANGLE_TO_RADIANS),
        angle16::SIXTH_OCTANT | angle16::SEVENTH_OCTANT => -polynomial_cos((c - angle16::THREE_QUARTER_TURN) as f32 * ANGLE_TO_RADIANS),
        _ => polynomial_sin((c - angle16::FULL_TURN) as f32 * ANGLE_TO_RADIANS),
    }
}

#[must_use]
pub fn cos16(a: i32) -> f32 {
    sin16(a.wrapping_add(angle16::QUARTER_TURN))
}

/// Degrees plus phase, wrapped below 360 by integer division, as 16-bit angle units.
pub(crate) fn wrap_angle(fraction_degrees: f32, phase: f32) -> i32 {
    let mut angle = fraction_degrees + phase;
    if angle > 360.0 {
        angle -= 360.0 * ((angle / 360.0) as i32) as f32;
    }
    (angle * DEGREES_TO_ANGLE) as i32
}

/// Position of `t` in `period`, in degrees (`0` for a zero period).
pub(crate) fn period_degrees(t: f32, period: f32) -> f32 {
    let period = period.max(0.0);
    let fraction = if period.abs() > EPSILON { (t % period) / period } else { 0.0 };
    fraction * 360.0
}

fn channel(c: u32, i: u32) -> i32 {
    ((c >> (i * 8)) & 0xff) as i32
}

fn pack(f: impl Fn(u32) -> i32) -> u32 {
    (0..4).fold(0, |accumulated, i| accumulated | (u32::from(f(i) as u8) << (i * 8)))
}

pub(crate) fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a * (1.0 - t) + b * t
}

/// Per-byte truncated lerp.
pub(crate) fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    if a == b {
        return a;
    }
    pack(|i| lerp(channel(a, i) as f32, channel(b, i) as f32, t) as i32)
}

/// `0x14cc670`: per byte `(b - a) / 2 * sin + (a + b) / 2`.
#[allow(clippy::manual_midpoint, reason = "exe operation order")]
pub(crate) fn sine_color(a: u32, b: u32, angle: i32) -> u32 {
    let s = sin16(angle);
    pack(|i| {
        let (x, y) = (channel(a, i), channel(b, i));
        ((y - x) as f32 * 0.5 * s + (x + y) as f32 * 0.5) as i32
    })
}

/// `0x14cc500`: each byte between the two colours' (ordered low, high), rolled bytes 2, 1, 0
/// then 3, each with `0x12a7f40` (`low + randint(high - low)`, no draw when equal).
pub(crate) fn random_color(random: &mut ExeRandom, a: u32, b: u32) -> u32 {
    let mut out = 0;
    for i in [2, 1, 0, 3] {
        let (x, y) = (channel(a, i), channel(b, i));
        let (low, high) = (x.min(y), x.max(y));
        let v = if low == high { low } else { low + random.randint(high - low) };
        out |= u32::from(v as u8) << (i * 8);
    }
    out
}

/// Blend of node colour `a` with particle colour `b` (`+0x94`).
#[must_use]
#[allow(clippy::manual_midpoint, reason = "exe operation order")]
pub fn blend_color(a: u32, b: u32, mode: i32) -> u32 {
    match mode {
        blend_mode::ADD => pack(|i| (channel(a, i) + channel(b, i)).min(255)),
        blend_mode::SUBTRACT => pack(|i| (channel(a, i) - channel(b, i)).max(0)),
        blend_mode::AVERAGE => pack(|i| (channel(a, i) + channel(b, i)) / 2),
        blend_mode::MULTIPLY => pack(|i| channel(a, i) * channel(b, i) / 255),
        blend_mode::PARTICLE_ALPHA => (b & ALPHA_MASK) | (a & COLOR_WITHOUT_ALPHA_MASK),
        blend_mode::PARTICLE_COLOR => (a & ALPHA_MASK) | (b & COLOR_WITHOUT_ALPHA_MASK),
        _ => a,
    }
}

// Emitter state.

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct PhysicsEntry {
    v: [f32; 3],
    period: f32,
    phase: [f32; 3],
}

/// One pool slot (`0xbc` bytes in the exe).
#[derive(Debug, Clone, Default, PartialEq)]
struct Particle {
    position: [f32; 3],
    /// Accumulated displacement.
    display: [f32; 3],
    /// Spawn position.
    base: [f32; 3],
    uv: [f32; 4],
    physics: Vec<PhysicsEntry>,
    w0: f32,
    h0: f32,
    w: f32,
    h: f32,
    age: f32,
    rotation: i32,
    spin: i32,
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
    /// Active list, head (newest) at the end.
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
}

fn transform_point(m: &Matrix4, p: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3])
}

impl Emitter {
    fn new(p: &Sgl2DParameters, seed: u64) -> Self {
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
        };
        if let Some(f0) = p.forces.first() {
            e.force_t = f0.duration;
            e.roll_force(p);
            e.force_previous = e.force[0];
        }
        e
    }

    /// New random force for the current key (rolled z, y, x).
    fn roll_force(&mut self, p: &Sgl2DParameters) {
        let k = p.forces[self.force_index];
        let z = self.random.range(k.min[2], k.max[2]);
        let y = self.random.range(k.min[1], k.max[1]);
        let x = self.random.range(k.min[0], k.max[0]);
        self.force[self.force_index] = [x, y, z];
    }

    /// This frame's force displacement.
    fn step_force(&mut self, p: &Sgl2DParameters, delta_time: f32) -> [f32; 3] {
        if p.forces.len() == 1 {
            return self.force[0].map(|v| v * delta_time);
        }
        let key = p.forces[self.force_index];
        let target = self.force[self.force_index];
        let out = if key.hold == 0 {
            let t = if key.duration > EPSILON { (self.force_t / key.duration).min(1.0) } else { 1.0 };
            std::array::from_fn(|i| lerp(self.force_previous[i], target[i], t))
        } else {
            target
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

    /// One game frame (without the vertex build).
    fn frame(&mut self, p: &Sgl2DParameters, delta_time: f32, world: &Matrix4) {
        self.free_dead();
        self.update(p, delta_time, world);
        self.emit(p, delta_time, world);
        self.elapsed += delta_time;
    }

    /// Unlink dead particles, walking from the newest, onto the free list head.
    fn free_dead(&mut self) {
        let pool = &self.pool;
        for &i in self.active.iter().rev() {
            if pool[i].flags & DEAD != 0 {
                self.free.push(i);
            }
        }
        self.active.retain(|&i| pool[i].flags & DEAD == 0);
    }

    fn can_emit(&mut self, p: &Sgl2DParameters, delta_time: f32) -> bool {
        if self.stopped || self.free.is_empty() || self.interval >= self.timer || delta_time < EPSILON {
            return false;
        }
        if p.stop_mode == stop_mode::AFTER_FRAMES && self.elapsed >= 0.0 && self.elapsed >= p.stop_value {
            self.stopped = true;
            return false;
        }
        true
    }

    fn emit(&mut self, p: &Sgl2DParameters, delta_time: f32, world: &Matrix4) {
        self.timer += delta_time;
        if !self.can_emit(p, delta_time) {
            return;
        }
        let count = if p.count_random < 0 { p.count } else { self.random.int_range(p.count_random, p.count) };
        let n = if delta_time < 1.0 {
            self.burst += delta_time;
            if self.burst >= 1.0 {
                let n = (count as f32 * self.burst) as i32;
                self.burst = 0.0;
                n
            } else {
                0
            }
        } else {
            (count as f32 * delta_time) as i32
        };
        for _ in 0..n {
            if !self.spawn(p, delta_time, world) {
                break;
            }
        }
        self.interval = if 0.0 > p.interval_random { p.interval } else { self.random.range(p.interval_random, p.interval) };
        self.timer = 0.0;
    }

    fn spawn(&mut self, p: &Sgl2DParameters, delta_time: f32, world: &Matrix4) -> bool {
        if self.stopped {
            return false;
        }
        let Some(slot) = self.free.pop() else { return false };
        let random = &mut self.random;
        let q = &mut self.pool[slot];
        q.w0 = if p.width[1] < 0.0 { p.width[0] } else { random.range(p.width[1], p.width[0]) };
        q.h0 = if p.height[0] < 0.0 {
            q.w0
        } else if p.height[1] < 0.0 {
            p.height[0]
        } else {
            random.range(p.height[1], p.height[0])
        };
        let [a0, a1] = p.area;
        let mut position = match p.shape {
            emit_shape::BOX => {
                let x = random.range(0.0, a0) - a0 * 0.5;
                let y = random.range(0.0, a1) - a1 * 0.5;
                [x, y, 0.0]
            }
            emit_shape::DISC => {
                let r = random.range(a1, a0);
                let angle = random.int_range(0, LARGEST_ANGLE);
                [cos16(angle) * r, sin16(angle) * r, 0.0]
            }
            emit_shape::RANDOM_DIRECTION => {
                let delta_x = random.range(-1.0, 1.0);
                let delta_y = random.range(-1.0, 1.0);
                let length = delta_x.hypot(delta_y);
                let (delta_x, delta_y) = if length.abs() > EPSILON && (length - 1.0).abs() > EPSILON { (delta_x / length, delta_y / length) } else { (delta_x, delta_y) };
                let r = random.range(a1, a0);
                [delta_x * r, delta_y * r, 0.0]
            }
            _ => [0.0; 3],
        };
        position[2] = SPAWN_DEPTH;
        for (record, e) in p.physics.iter().zip(q.physics.iter_mut()) {
            let x = random.range(record.min[0], record.max[0]);
            let y = random.range(record.min[1], record.max[1]);
            e.v = [x, y, 0.0];
            e.period = record.period;
            e.phase = [0.0; 3];
            match record.kind {
                motion_kind::RADIAL => {
                    let length = position[0].hypot(position[1]);
                    e.v = if length > EPSILON { [position[0] / length * x, position[1] / length * x, 0.0] } else { [0.0; 3] };
                }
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
                _ => {}
            }
        }
        if p.space == SCREEN_SPACE {
            position = transform_point(world, position);
        }
        q.position = position;
        q.base = position;
        q.rotation = random.int_range(p.rotation[1], p.rotation[0]);
        q.spin = random.int_range(p.spin[1], p.spin[0]);
        q.display = [0.0; 3];
        q.color_index = 0;
        q.scale_index = 0;
        q.age = delta_time;
        q.color_t = delta_time;
        q.flip_t = delta_time;
        q.curve_t = 0.0;
        q.curve_index = 1;
        q.flags = RANDOM_COLOR_PENDING;

        q.color_previous = 0;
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

        q.scale_t = 0.0;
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

    fn update(&mut self, p: &Sgl2DParameters, delta_time: f32, world: &Matrix4) {
        let force = if p.forces.is_empty() { None } else { Some(self.step_force(p, delta_time)) };
        // The exe compares each record's start against pool slot 0's age, not the particle's own.
        let slot0_age = self.pool.first().map_or(0.0, |q| q.age);
        let (msx, msy) = if p.matrix_scale {
            (world[0][0].hypot(world[1][0]).hypot(world[2][0]), world[0][1].hypot(world[1][1]).hypot(world[2][1]))
        } else {
            (1.0, 1.0)
        };
        let last_frame = p.last_frame();
        let frame_duration = p.frame_duration();
        let random = &mut self.random;
        for &slot in self.active.iter().rev() {
            let q = &mut self.pool[slot];
            let mut position = [0.0_f32; 3];
            let mut accumulated = [0.0_f32; 3];
            for (record, e) in p.physics.iter().zip(q.physics.iter()) {
                if record.start > slot0_age {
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
                        if e.period > 0.0 {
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
            for i in 0..3 {
                position[i] += q.base[i];
                q.display[i] += accumulated[i] * s;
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
                death_mode::DISTANCE_ABOVE => distance >= delta_v * delta_v,
                death_mode::DISTANCE_BELOW => distance <= delta_v * delta_v,
                _ => false,
            };
            if dead {
                q.flags |= DEAD;
            }
            if p.face_velocity == 0 {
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
fn velocity_scale(p: &Sgl2DParameters, q: &mut Particle) -> f32 {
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
    if d.abs() > 0.0 { lerp(v0, v1, q.curve_t / d) } else { v1 }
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

/// Colour key step; the node-colour blend happens at draw time.
fn update_color(p: &Sgl2DParameters, q: &mut Particle, random: &mut ExeRandom) {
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

fn update_scale(p: &Sgl2DParameters, q: &mut Particle) {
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
    let t = if k.duration > EPSILON { q.scale_t / k.duration } else { 0.0 };
    q.w = lerp(q.scale_x_previous, q.sx, t) * q.w0;
    q.h = lerp(q.scale_y_previous, q.sy, t) * q.h0;
}

fn update_flipbook(p: &Sgl2DParameters, q: &mut Particle, random: &mut ExeRandom, last_frame: i32, frame_duration: f32) {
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
            let mut f = random.randint(last_frame - 1);
            if f >= q.frame {
                f += 1;
            }
            if f > last_frame {
                f = 0;
            }
            q.frame = f;
        }
        _ => return,
    }
    q.uv = frame_uv(p, q.frame);
}

/// UV rect of flipbook frame `f`.
fn frame_uv(p: &Sgl2DParameters, f: i32) -> [f32; 4] {
    let columns = p.columns;
    let rows = p.effective_rows();
    let delta_u = if columns > 0 { 1.0 / columns as f32 } else { 0.0 };
    let delta_v = if rows > 0 { 1.0 / rows as f32 } else { 0.0 };
    let (cx, cy) = if columns > 0 { (f % columns, f / columns) } else { (0, 0) };
    let u0 = cx as f32 * delta_u;
    let v0 = cy as f32 * delta_v;
    [u0, v0, u0 + delta_u, v0 + delta_v]
}

// Output.

/// One particle quad in 1920x1080 screen pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad2D {
    /// Corners `[tl, tr, br, bl]`.
    pub corners: [[f32; 2]; 4],
    pub uv: [[f32; 2]; 4],
    /// `0xAABBGGRR` vertex colour with the node colour blended in.
    pub color: u32,
}

/// Vertex build: centre through the node matrix (identity when `space == 2` or shape `6`), corners
/// offset in unscaled screen pixels and rotated by `rot`. Newest particle first, dead ones included.
fn build_quads(p: &Sgl2DParameters, e: &Emitter, world: &Matrix4, node_color: u32, out: &mut Vec<Quad2D>) {
    let use_world = !(p.space == SCREEN_SPACE || p.shape == emit_shape::RANDOM_DIRECTION);
    for &slot in e.active.iter().rev() {
        let q = &e.pool[slot];
        let c = if use_world { transform_point(world, q.position) } else { q.position };
        let half_width = q.w * 0.5;
        let hh = q.h * 0.5;
        let (s, k) = (sin16(q.rotation), cos16(q.rotation));
        let corner = |x: f32, y: f32| [c[0] + x * k + y * s, c[1] - x * s + y * k];
        let [u0, v0, u1, v1] = q.uv;
        out.push(Quad2D {
            corners: [corner(-half_width, -hh), corner(half_width, -hh), corner(half_width, hh), corner(-half_width, hh)],
            uv: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            color: blend_color(node_color, q.color_key, p.color_blend),
        });
    }
}

/// Cached emitter after game frame `frame`, plus replay checkpoints.
struct Simulation {
    parameters: Sgl2DParameters,
    seed: u64,
    delta_time: f32,
    frame: i64,
    emitter: Emitter,
    checkpoints: Vec<(i64, Emitter)>,
}

thread_local! {
    static SIMULATIONS: RefCell<HashMap<(usize, usize, usize, usize), Simulation>> = RefCell::new(HashMap::new());
}

fn prewarmed(p: &Sgl2DParameters, seed: u64, world: &Matrix4) -> Emitter {
    let mut e = Emitter::new(p, seed);
    for _ in 0..p.prewarm {
        e.frame(p, 1.0, world);
    }
    e
}

/// Draw state for one emitter evaluation.
#[derive(Debug, Clone, Copy)]
pub struct Sgl2DFrame<'a> {
    /// Identity of the emitter instance (scene, node table, motion, node index).
    pub key: (usize, usize, usize, usize),
    pub seed: u64,
    /// 60 Hz game frame; frames before `0` show frame `0`.
    pub frame: i64,
    /// Node `TimeRate` step per game frame.
    pub delta_time: f32,
    pub world: &'a Matrix4,
    /// `0xAABBGGRR` node colour.
    pub node_color: u32,
}

/// Appends the emitter's quads after `f.frame` game frames. The emitter is replayed from its
/// prewarmed state with `f.dt` per frame and cached, so forward playback costs one step per frame.
pub fn sgl2d_quads(p: &Sgl2DParameters, f: &Sgl2DFrame<'_>, out: &mut Vec<Quad2D>) {
    let frame = f.frame.max(0);
    let delta_time = if f.delta_time.is_finite() && f.delta_time > 0.0 { f.delta_time } else { 1.0 };
    SIMULATIONS.with(|cell| {
        let mut map = cell.borrow_mut();
        let stale = map.get(&f.key).is_none_or(|s| s.parameters != *p || s.seed != f.seed || (s.delta_time - delta_time).abs() > DELTA_TIME_TOLERANCE);
        if stale {
            if map.len() > CACHED_SIMULATION_LIMIT {
                map.clear();
            }
            map.insert(f.key, Simulation { parameters: p.clone(), seed: f.seed, delta_time, frame: -1, emitter: prewarmed(p, f.seed, f.world), checkpoints: Vec::new() });
        }
        let Some(simulation) = map.get_mut(&f.key) else { return };
        if frame < simulation.frame {
            if let Some((cf, e)) = simulation.checkpoints.iter().rev().find(|(cf, _)| *cf <= frame) {
                simulation.frame = *cf;
                simulation.emitter = e.clone();
            } else {
                simulation.frame = -1;
                simulation.emitter = prewarmed(p, f.seed, f.world);
            }
        }
        while simulation.frame < frame {
            simulation.emitter.frame(p, delta_time, f.world);
            simulation.frame += 1;
            if simulation.frame % CHECKPOINT_EVERY == 0 && simulation.checkpoints.len() < MAX_CHECKPOINTS && simulation.checkpoints.last().is_none_or(|(cf, _)| *cf < simulation.frame) {
                simulation.checkpoints.push((simulation.frame, simulation.emitter.clone()));
            }
        }
        build_quads(p, &simulation.emitter, f.world, f.node_color, out);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY: Matrix4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

    fn base_parameters() -> Sgl2DParameters {
        Sgl2DParameters {
            colors: vec![ColorKey2D { kind: 0, color_a: 0xffff_ffff, color_b: 0, interpolation: 1, duration: 0.0, period: 0.0, phase: 0.0 }],
            scales: vec![ScaleKey2D { kind: 0, sx: 1.0, sy: 1.0, sx2: 0.0, sy2: 0.0, duration: 0.0, period: 0.0, phase: 0.0 }],
            physics: vec![Physics2D { min: [0.0, -0.3, 0.0], max: [0.0, -0.3, 0.0], kind: 0, start: 0.0, mode: 0, period: 0.0 }],
            forces: vec![Force2D { min: [0.0; 3], max: [0.0; 3], duration: 0.0, hold: 0 }],
            curve: vec![(1.0, 0.0)],
            shape: 2,
            area: [0.0, 0.0],
            space: 0,
            max_particles: 100,
            prewarm: 0,
            interval: 10.0,
            interval_random: -1.0,
            count: 1,
            count_random: -1,
            stop_mode: 0,
            stop_value: 0.0,
            death_mode: 1,
            death_value: 50.0,
            width: [10.0, -1.0],
            height: [-1.0, -1.0],
            rotation: [0, 0],
            spin: [0, 0],
            face_velocity: 0,
            color_blend: 4,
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

    #[test]
    fn sin16_matches_quadrants() {
        for a in (0..65536).step_by(97) {
            let r = a as f32 * ANGLE_TO_RADIANS;
            assert!((sin16(a) - r.sin()).abs() < 2e-4, "a={a}");
            assert!((cos16(a) - r.cos()).abs() < 2e-4, "a={a}");
        }
        assert!(sin16(0).abs() < f32::EPSILON && (cos16(0) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn random_ranges() {
        let mut r = ExeRandom::new(1234);
        for _ in 0..1000 {
            let v = r.range(5.0, 20.0);
            assert!((5.0..=20.0).contains(&v));
            let i = r.int_range(1, 2);
            assert!(i == 1 || i == 2);
            assert!((0..=15).contains(&r.randint(15)));
        }
    }

    #[test]
    fn random_step_matches_exe_formula() {
        let mut r = ExeRandom::new(0x0000_0001_0000_0002);
        // lo = 2 ^ (0xac897965 << 2), then the 64-bit mix.
        let low = 2_u32 ^ (0xac89_7965_u32 << 2);
        let mut x = (1_u64 << 32) | u64::from(low);
        x ^= ((x ^ (x >> 1)) >> 2) ^ ((x ^ (x << 1)) << 2);
        assert_eq!(r.next_u31(), (x as u32) & 0x7fff_ffff);
    }

    #[test]
    fn blend_multiply_floors() {
        assert_eq!(blend_color(0xff80_4020, 0x80ff_ffff, 4), 0x8080_4020);
        assert_eq!(blend_color(0xffff_ffff, 0x0000_0000, 1), 0xffff_ffff);
        assert_eq!(lerp_color(0x0000_0000, 0xff00_0000, 0.5), 0x7f00_0000);
    }

    #[test]
    fn constant_velocity_interval_and_lifetime() {
        let p = base_parameters();
        let mut e = Emitter::new(&p, 7);
        // The timer starts at the interval, so frame 0 emits.
        e.frame(&p, 1.0, &IDENTITY);
        assert_eq!(e.active.len(), 1);
        assert!(e.pool[e.active[0]].position[1].abs() < 1e-6);
        for _ in 0..10 {
            e.frame(&p, 1.0, &IDENTITY);
        }
        let q = &e.pool[e.active[0]];
        assert!((q.position[1] + 3.0).abs() < 1e-4, "y={}", q.position[1]);
        assert!((q.age - 11.0).abs() < 1e-6);
        // The next spawn needs timer > interval: 11 frames after the last.
        assert_eq!(e.active.len(), 1);
        e.frame(&p, 1.0, &IDENTITY);
        assert_eq!(e.active.len(), 2);
        // Killed when its age reaches 50, freed at the start of the following frame.
        for _ in 0..60 {
            e.frame(&p, 1.0, &IDENTITY);
        }
        assert!(e.active.iter().all(|&i| e.pool[i].age <= 51.0));
    }

    #[test]
    fn color_keys_step_and_lerp() {
        let mut p = base_parameters();
        p.colors = vec![
            ColorKey2D { kind: 0, color_a: 0x00ff_ffff, color_b: 0, interpolation: 1, duration: 0.0, period: 0.0, phase: 0.0 },
            ColorKey2D { kind: 0, color_a: 0xffff_ffff, color_b: 0, interpolation: 1, duration: 10.0, period: 0.0, phase: 0.0 },
        ];
        let mut e = Emitter::new(&p, 3);
        e.frame(&p, 1.0, &IDENTITY);
        assert_eq!(e.pool[e.active[0]].color_key, 0x00ff_ffff);
        for _ in 0..5 {
            e.frame(&p, 1.0, &IDENTITY);
        }
        // The fifth update evaluates key 1 at col_t = 5 of 10.
        assert_eq!(e.pool[e.active[0]].color_key >> 24, 127);
    }

    #[test]
    fn cached_replay_is_deterministic() {
        let mut p = base_parameters();
        p.area = [1920.0, 1080.0];
        p.interval = 0.0;
        p.prewarm = 30;
        let f = |frame| Sgl2DFrame { key: (1, 2, 3, 4), seed: 9, frame, delta_time: 1.0, world: &IDENTITY, node_color: 0xffff_ffff };
        let mut a = Vec::new();
        let mut b = Vec::new();
        sgl2d_quads(&p, &f(200), &mut a);
        sgl2d_quads(&p, &f(50), &mut b);
        b.clear();
        sgl2d_quads(&p, &f(200), &mut b);
        assert_eq!(a, b);
        assert_ne!(a.len(), 0);
    }

/// Parses and steps every `t=209` emitter in the game's AcroArts files (set `LUMINA_CHUSAN_DATA`).
    #[test]
    #[ignore = "needs CHUNITHM data"]
    fn game_2d_emitters_stay_finite() {
        let Ok(root) = std::env::var("LUMINA_CHUSAN_DATA") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let (mut files, mut emitters, mut unparsed) = (0, 0, 0);
        let world = [[1.0, 0.0, 0.0, 960.0], [0.0, 1.0, 0.0, 540.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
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
                    let crate::afnc::AfncNodeKind::Particle(specification) = &node.kind else { continue };
                    if !specification.is_2d_emitter {
                        continue;
                    }
                    let Some(p) = specification.sgl2d.as_deref() else {
                        unparsed += 1;
                        continue;
                    };
                    emitters += 1;
                    let mut out = Vec::new();
                    let mut statistics = Vec::new();
                    for frame in [0_i64, 60, 600, 3600] {
                        out.clear();
                        let f = Sgl2DFrame { key: (7, ni, files, 0), seed: 5, frame, delta_time: 1.0, world: &world, node_color: 0xffff_ffff };
                        sgl2d_quads(p, &f, &mut out);
                        let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
                        for q in &out {
                            assert!(q.corners.iter().flatten().chain(q.uv.iter().flatten()).all(|v| v.is_finite()), "{} frame {frame}", path.display());
                            for c in q.corners {
                                for i in 0..2 {
                                    low[i] = low[i].min(c[i]);
                                    high[i] = high[i].max(c[i]);
                                }
                            }
                        }
                        statistics.push(format!("f{frame}:n{} x[{:.0},{:.0}] y[{:.0},{:.0}]", out.len(), low[0], high[0], low[1], high[1]));
                    }
                    eprintln!("{} node{ni} {}", path.file_name().and_then(|s| s.to_str()).unwrap_or(""), statistics.join(" "));
                }
            }
        }
        eprintln!("files {files} emitters {emitters} unparsed {unparsed}");
        assert_eq!(unparsed, 0);
    }

    #[test]
    fn quad_rotation_is_screen_space() {
        let p = base_parameters();
        let mut e = Emitter::new(&p, 1);
        e.frame(&p, 1.0, &IDENTITY);
        let s = e.active[0];
        e.pool[s].rotation = 0x4000;
        let world = [[1.0, 0.0, 0.0, 960.0], [0.0, 1.0, 0.0, 540.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let mut out = Vec::new();
        build_quads(&p, &e, &world, 0xffff_ffff, &mut out);
        let top_left = out[0].corners[0];
        // 90 degrees: (-5, -5) -> (x*c + y*s, -x*s + y*c) = (-5, 5).
        assert!((top_left[0] - 955.0).abs() < 1e-3 && (top_left[1] - 545.0).abs() < 1e-3, "{top_left:?}");
    }
}
