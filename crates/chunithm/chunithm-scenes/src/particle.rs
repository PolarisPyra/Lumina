//! Exact port of chusanApp's `SglBasicParticle@star` (AFNC node type `6001008`).
//!
//! Everything here mirrors one routine of `chusanApp.exe`:
//!
//! - [`BasicParticleParameters::bake`]: the init at `0x131b7e9` (file data to `ParticleInitParam`) and the constant
//!   upload at `0x6e10e0` (`ParticleInitParam` to the `particleParam[59]` vertex shader constants).
//! - [`EmitState`]: the stateful emission window builder at `0x131dbc0`, run once per frame.
//! - [`tangent_table`]: the eight static seed vertex buffers built at `0x66a4xx` from one MT19937 stream
//!   seeded with `1`, using the exe's own polynomial `cos` (`0x66c8a0`) and `sin` (`0x66dc30`).
//! - [`emit_basic_particles`]: the ring window and a CPU port of `ParticleSystem.h` `calcParticleWorldPos`.
//!
//! Time is in 60 Hz frames throughout, like the node clock the exe feeds the emitter.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

type Matrix4 = [[f32; 4]; 4];
/// `[ip38 cube][ip39 small][ip3a reverse]` seed tables.
type SeedTables = [[[Vec<[f32; 3]>; 2]; 2]; 2];
/// File angle unit (`2pi / 65536`).
const ANGLE: f32 = std::f32::consts::TAU / 65536.0;

/// Byte offsets in the emitter data block (node `+0x5c`).
mod emitter_block {
    pub const SIZE: usize = 0xe4;
    pub const COLOR_KEY_COUNT: usize = 0;
    pub const COLOR_KEYS_POINTER: usize = 4;
    pub const SCALE_KEY_COUNT: usize = 8;
    pub const SCALE_KEYS_POINTER: usize = 0x0c;
    pub const PHYSICS_COUNT: usize = 0x10;
    pub const PHYSICS_POINTER: usize = 0x14;
    pub const FORCE_COUNT: usize = 0x18;
    pub const FORCES_POINTER: usize = 0x1c;
    pub const DECELERATION_COUNT: usize = 0x20;
    pub const DECELERATIONS_POINTER: usize = 0x24;
    /// One of [`super::emit_shape`].
    pub const EMIT_SHAPE: usize = 0x30;
    /// Radius of every shape that is not a box; boxes read the same word as their X extent.
    pub const EMIT_RADIUS: usize = 0x34;
    pub const EMIT_EXTENT_X: usize = 0x34;
    pub const EMIT_EXTENT_Y: usize = 0x38;
    pub const EMIT_EXTENT_Z: usize = 0x3c;
    /// `0` follows the node, `1` and `2` keep the transform of the spawn frame.
    pub const SPACE: usize = 0x44;
    pub const MAXIMUM_PARTICLES: usize = 0x54;
    pub const EMIT_VALUE: usize = 0x58;
    pub const PREWARM: usize = 0x5c;
    pub const EMIT_INTERVAL: usize = 0x60;
    pub const TIME_RATE_RANDOM: usize = 0x64;
    /// Particles per emission; a negative second value means no range.
    pub const EMIT_COUNT: usize = 0x68;
    pub const EMIT_COUNT_SECOND: usize = 0x6c;
    /// One of [`super::stop_mode`].
    pub const STOP_MODE: usize = 0x70;
    pub const STOP_PARAMETER: usize = 0x74;
    pub const LIFE: usize = 0x7c;
    pub const WIDTH: usize = 0x80;
    pub const WIDTH_SECOND: usize = 0x84;
    pub const HEIGHT: usize = 0x88;
    pub const HEIGHT_SECOND: usize = 0x8c;
    pub const ROTATION: usize = 0x90;
    pub const ROTATION_SECOND: usize = 0x94;
    pub const ANGULAR_VELOCITY: usize = 0x98;
    pub const ANGULAR_VELOCITY_SECOND: usize = 0x9c;
    pub const BILLBOARD: usize = 0xa0;
    pub const COLUMNS: usize = 0xbc;
    pub const ROWS: usize = 0xc0;
    pub const RANDOM_START: usize = 0xc4;
    pub const FRAMES: usize = 0xc8;
    pub const FRAME_TIME: usize = 0xcc;
    pub const LOOPING: usize = 0xd0;
    pub const REVERSE: usize = 0xd4;
    pub const NEAR_FADE_DISTANCE: usize = 0xdc;
    pub const FAR_FADE_DISTANCE: usize = 0xe0;
}

/// Colour key record.
mod color_key_record {
    pub const SIZE: usize = 0x1c;
    /// Kind word at the start of the record: random colour between the two colours.
    pub const KIND_RANDOM: u32 = 1;
    pub const COLOR: usize = 4;
    pub const COLOR_SECOND: usize = 8;
    pub const DURATION: usize = 0x10;
}

/// Scale key record.
mod scale_key_record {
    pub const SIZE: usize = 0x20;
    pub const SCALE_X: usize = 4;
    pub const SCALE_Y: usize = 8;
    pub const DURATION: usize = 0x14;
}

/// Physics record (velocity, acceleration or radial speed).
mod physics_record {
    pub const SIZE: usize = 0x34;
    pub const MINIMUM_X: usize = 0;
    pub const MINIMUM_Y: usize = 4;
    pub const MINIMUM_Z: usize = 8;
    pub const MAXIMUM_X: usize = 0x10;
    pub const MAXIMUM_Y: usize = 0x14;
    pub const MAXIMUM_Z: usize = 0x18;
    pub const KIND: usize = 0x20;
    pub const START: usize = 0x24;
    /// Negative for no end.
    pub const END: usize = 0x28;

    pub const KIND_ACCELERATION: u32 = 1;
    pub const KIND_RADIAL: u32 = 2;
    pub const KIND_IGNORED: u32 = 3;
}

/// Force record.
mod force_record {
    pub const SIZE: usize = 0x28;
    pub const MINIMUM_X: usize = 0;
    pub const MINIMUM_Y: usize = 4;
    pub const MINIMUM_Z: usize = 8;
    pub const MAXIMUM_X: usize = 0x10;
    pub const MAXIMUM_Y: usize = 0x14;
    pub const MAXIMUM_Z: usize = 0x18;
    pub const DURATION: usize = 0x20;
}

/// Deceleration (speed curve) record: the speed factor, then its duration.
mod deceleration_record {
    pub const SIZE: usize = 8;
    pub const DURATION: usize = 4;
}

/// Emit shapes (`+30`); every other value is a full sphere of seeds.
mod emit_shape {
    pub const BOX: u32 = 2;
    pub const DISC: u32 = 3;
    /// Boxes with the camera wrap of slots `56..58`; how `11` and `12` differ is not known.
    pub const WRAPPED_BOX_11: u32 = 11;
    pub const WRAPPED_BOX_12: u32 = 12;
}

/// Stop modes (`+70`).
mod stop_mode {
    pub const NEVER: u32 = 0;
    pub const AFTER_PARTICLES: u32 = 1;
    pub const AT_FRAME: u32 = 2;
}

/// Slots of the `particleParam` vertex shader constants.
mod shader_slot {
    pub const COUNT: usize = 59;
    /// Current time, frames between two particles, space, billboard mode.
    pub const TIMING_AND_SPACE: usize = 0;
    pub const SIZE: usize = 1;
    pub const ROTATION: usize = 2;
    pub const EMIT_SHAPE: usize = 3;
    pub const SEED_ROTATION: usize = 5;
    /// `x` time of the fifth colour key, `z` time rate randomness, `w` vanish ratio.
    pub const VARIATION: usize = 6;
    /// Times of the first four colour keys.
    pub const COLOR_KEY_TIMES: usize = 7;
    /// Two slots per colour key: the random range, then the base colour.
    pub const COLOR_KEY_DIFFERENCE: usize = 8;
    pub const COLOR_KEY_BASE: usize = 9;
    pub const SCALE_KEYS: usize = 18;
    /// The physics groups hold three elements of two slots each.
    pub const VELOCITY: usize = 22;
    pub const ACCELERATION: usize = 28;
    pub const RADIAL: usize = 34;
    pub const FORCE: usize = 40;
    pub const DECELERATION: usize = 46;
    pub const FLIPBOOK_GRID: usize = 54;
    pub const FLIPBOOK_TIMING: usize = 55;
    pub const WRAP_AND_NEAR_FADE: usize = 56;
    pub const WRAP_AND_FAR_FADE: usize = 57;
    pub const WRAP_LAST: usize = 58;
}

/// Seeds of `random4` in the vertex shader, one per random property.
mod shader_random_seed {
    pub const TIME: f32 = 0.634;
    pub const VELOCITY: f32 = 0.234;
    pub const ACCELERATION: f32 = 0.345;
    pub const RADIAL: f32 = 0.456;
    pub const FORCE: f32 = 0.567;
    pub const SIZE: f32 = 0.123;
    pub const COLOR: f32 = 0.789;
    pub const PATTERN: f32 = 0.179_34;
}
/// Added to the seed for the four components `random4` returns.
mod shader_random_offset {
    pub const X: f32 = 700.0;
    pub const Y: f32 = 800.0;
    pub const Z: f32 = 900.0;
    pub const W: f32 = 1000.0;
}

const COLOR_KEYS_IN_SHADER: usize = 5;
const SCALE_KEYS_IN_SHADER: usize = 4;
const PHYSICS_ELEMENTS_PER_GROUP: usize = 3;
/// End frame of a physics element whose file value is negative (no end).
const OPEN_ENDED_PHYSICS_END: f32 = 1.0e7;
/// Frames.
const MINIMUM_EMIT_INTERVAL: f32 = 1.0e-4;
/// Frames.
const MINIMUM_FRAME_TIME: f32 = 1.0e-4;
/// The shader takes `fmod(seed * w, xyz)`: a box stretches its seeds by this and wraps them into its half extents.
const BOX_SEED_SCALE: f32 = 10000.0;
/// `fmod` divisor on the axes a sphere or disc does not flatten.
const UNBOUNDED_SHAPE_MODULUS: f32 = 10000.0;
/// Wrap extent of emitters without camera wrap.
const UNBOUNDED_WRAP_EXTENT: f32 = 2.0e8;
/// Far fade distance of emitters without one.
const UNBOUNDED_FAR_FADE_DISTANCE: f32 = 2.0e8;
/// `emit_value` of an emitter that keeps emitting.
const EMIT_VALUE_ON: u32 = 1;

// The shader compares the integer modes it gets as floats with half-way values.
/// Space `1` and above: the transform of the spawn frame instead of the current one.
const WORLD_SPACE_THRESHOLD: f32 = 0.5;
/// Space `2`: that transform applies before the physics, not after.
const BIRTH_TRANSFORM_FIRST_THRESHOLD: f32 = 1.5;
/// Billboard `1` and above: the quad faces the camera.
const BILLBOARD_THRESHOLD: f32 = 0.5;
/// Billboard `2`: the quad's up axis is the emitter's Y axis instead of the camera's.
const EMITTER_UP_BILLBOARD_THRESHOLD: f32 = 1.5;
/// Particles whose vanish roll ends below this are not drawn.
const VANISH_THRESHOLD: f32 = 0.5;

/// Records of the two seed table sizes.
const SMALL_SEED_TABLE_RECORDS: usize = 2000;
const LARGE_SEED_TABLE_RECORDS: usize = 10000;
/// Twice the particles in flight up to which an emitter uses the small table.
const SMALL_SEED_TABLE_MAXIMUM_DOUBLED_PARTICLES: i32 = 2000;
/// MT19937 seed of the seed tables.
const SEED_TABLE_SEED: u32 = 1;
/// Seed tables draw `next % this`.
const SEED_DRAW_MODULUS: u32 = 0xffff;

const RANDOM_CALLS_PER_EMITTER: u32 = 3;
/// Bits of `rand()` a seed rotation angle uses.
const SEED_ROTATION_RANDOM_MASK: u32 = 0x3ff;
/// `1 / 124`.
const SEED_ROTATION_RANDOM_TO_RADIANS: f32 = 0.008_064_516;

/// Birth-time windows an emitter keeps.
const MAXIMUM_WINDOWS: usize = 4;
/// Up to this many frames the windows are replayed from the start without the cache.
const DIRECT_REPLAY_FRAMES: i64 = 2048;
/// Entries after which the window cache is emptied.
const WINDOW_CACHE_LIMIT: usize = 1024;
/// `SHORT4N` vertex format: signed 16-bit normalised components.
const SHORT4N_SCALE: f32 = 32767.0;

/// Baked `SglBasicParticle@star` emitter.
#[derive(Debug, Clone)]
pub struct BasicParticleParameters {
    /// `particleParam[0..59]` as uploaded by `0x6e10e0`. The per-frame slots (`0.x`, `4`, `52`, `53`,
    /// `55.w`, `56..58.xyz`) are filled when drawing.
    pub pp: [[f32; 4]; shader_slot::COUNT],
    /// Particles per frame: `max(+68, +6c) / max(+60, 1e-4)`.
    pub rate: f32,
    /// Particle life in frames (`+7c`). Only bounds the ring; the shader has no life test.
    pub life: f32,
    /// Particle budget (`+54`).
    pub max_particles: i32,
    /// Prewarm frames added to the node clock (`+5c`, int).
    pub prewarm: i32,
    /// Emit switch (`+58`): emits while `== 1`, starts emitting when `!= 0`.
    pub emit_value: u32,
    /// Stop mode (`+70`): `1` = after `+74 + 1` particles, `2` = at frame `+74`.
    pub stop_mode: u32,
    pub stop_parameter: f32,
    /// Seed table selector `ip38`: raw cube seeds for box shapes (`+30` in `2|11|12`).
    pub cube_seeds: bool,
    /// Seed table selector `ip39`: `2 * min(max, int(life * rate)) <= 2000` picks the 2000-record table.
    pub small_buffer: bool,
    /// Seed table selector `ip3a`: reverse draw order (`+d4 != 0`).
    pub reverse: bool,
    /// Sum of the colour key durations after the first (used for one-shot VFX length).
    pub color_time_sum: f32,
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
fn rgba(v: u32) -> [f32; 4] {
    [
        f32::from((v & 0xff) as u8) / 255.0,
        f32::from(((v >> 8) & 0xff) as u8) / 255.0,
        f32::from(((v >> 16) & 0xff) as u8) / 255.0,
        f32::from(((v >> 24) & 0xff) as u8) / 255.0,
    ]
}

/// One `0x6e10e0` physics element `e[0..8]`: value = `rand * (e0..2 - e3..5) + e3..5`, active `[e6, e7)`.
type PhysicsElement = [f32; 8];

/// Writes one physics group (up to three elements) at `pp[base..base + 6]`.
fn put_physics_group(pp: &mut [[f32; 4]; shader_slot::COUNT], base: usize, elements: &[PhysicsElement]) {
    for j in 0..PHYSICS_ELEMENTS_PER_GROUP {
        let (a, b) = match (elements.get(j), elements.last()) {
            (Some(e), _) => (
                [e[0] - e[3], e[1] - e[4], e[2] - e[5], e[6]],
                [e[3], e[4], e[5], if e[7] < 0.0 { OPEN_ENDED_PHYSICS_END } else { e[7] }],
            ),
            // Missing element after a non-empty group: last element's diffs, 1-frame window.
            (None, Some(e)) => ([e[0] - e[3], e[1] - e[4], e[2] - e[5], 1.0], [e[3], e[4], e[5], 1.0]),
            (None, None) => ([0.0; 4], [0.0; 4]),
        };
        pp[base + 2 * j] = a;
        pp[base + 2 * j + 1] = b;
    }
}

impl BasicParticleParameters {
    /// Bakes the emitter whose node data starts at `q` (node `+0x5c`).
    ///
    /// `random_index` is this emitter's position among the scene's particle emitters. The exe seeds the
    /// `pp5` seed rotation from three global msvcrt `rand()` calls whose stream position depends on the whole
    /// process; this uses the stream from `srand(1)` advanced three calls per emitter instead.
    #[must_use]
    pub fn bake(afnc: &[u8], q: usize, random_index: u32) -> Option<Self> {
        if q == 0 || q + emitter_block::SIZE > afnc.len() {
            return None;
        }
        let f = |o: usize| rd_f32(afnc, q + o);
        let i = |o: usize| rd_i32(afnc, q + o);
        let u = |o: usize| rd_u32(afnc, q + o);
        let mut pp = [[0.0_f32; 4]; shader_slot::COUNT];

        // Rate, vanish ratio, life (`ip+8..ip+0x14`).
        let (a, b) = (i(emitter_block::EMIT_COUNT), i(emitter_block::EMIT_COUNT_SECOND));
        let high = a.max(b);
        let low = if b < 0 { high } else { a.min(b) };
        let rate = high as f32 / f(emitter_block::EMIT_INTERVAL).max(MINIMUM_EMIT_INTERVAL);
        let life = f(emitter_block::LIFE);
        let max_particles = i(emitter_block::MAXIMUM_PARTICLES);
        let space = i(emitter_block::SPACE);
        let billboard = i(emitter_block::BILLBOARD);
        pp[shader_slot::TIMING_AND_SPACE] = [0.0, if rate == 0.0 { 0.0 } else { 1.0 / rate }, space as f32, billboard as f32];
        pp[shader_slot::VARIATION][2] = f(emitter_block::TIME_RATE_RANDOM);
        pp[shader_slot::VARIATION][3] = if high != 0 { (high - low) as f32 / high as f32 } else { 0.0 };

        // Emit shape (`+30`).
        let shape = u(emitter_block::EMIT_SHAPE);
        let cube_seeds = matches!(shape, emit_shape::BOX | emit_shape::WRAPPED_BOX_11 | emit_shape::WRAPPED_BOX_12);
        pp[shader_slot::EMIT_SHAPE] = match shape {
            emit_shape::BOX | emit_shape::WRAPPED_BOX_11 | emit_shape::WRAPPED_BOX_12 => [f(emitter_block::EMIT_EXTENT_X) * 0.5, f(emitter_block::EMIT_EXTENT_Y) * 0.5, f(emitter_block::EMIT_EXTENT_Z) * 0.5, BOX_SEED_SCALE],
            emit_shape::DISC => [UNBOUNDED_SHAPE_MODULUS, 0.0, UNBOUNDED_SHAPE_MODULUS, f(emitter_block::EMIT_RADIUS)],
            _ => [UNBOUNDED_SHAPE_MODULUS, UNBOUNDED_SHAPE_MODULUS, UNBOUNDED_SHAPE_MODULUS, f(emitter_block::EMIT_RADIUS)],
        };

        // Size (`+80..+8c`): negative second value repeats the first; each pair sorted max/min.
        let sorted = |x: f32, y: f32| (x.max(y), x.min(y));
        let (w_high, w_low) = sorted(f(emitter_block::WIDTH), if f(emitter_block::WIDTH_SECOND) < 0.0 { f(emitter_block::WIDTH) } else { f(emitter_block::WIDTH_SECOND) });
        let (h_high, h_low) = sorted(f(emitter_block::HEIGHT), if f(emitter_block::HEIGHT_SECOND) < 0.0 { f(emitter_block::HEIGHT) } else { f(emitter_block::HEIGHT_SECOND) });
        pp[shader_slot::SIZE] = [w_high - w_low, w_low, if h_high < 0.0 { -1.0 } else { h_high - h_low }, h_low];

        // Rotation and angular velocity (`+90..+9c`, int angle units of `2pi / 65536`).
        let (r_high, r_low) = sorted(i(emitter_block::ROTATION) as f32 * ANGLE, i(emitter_block::ROTATION_SECOND) as f32 * ANGLE);
        let (v_high, v_low) = sorted(i(emitter_block::ANGULAR_VELOCITY) as f32 * ANGLE, i(emitter_block::ANGULAR_VELOCITY_SECOND) as f32 * ANGLE);
        pp[shader_slot::ROTATION] = [r_high - r_low, r_low, v_high - v_low, v_low];

        // Seed rotation quaternion (`pp5`).
        pp[shader_slot::SEED_ROTATION] = seed_rotation_quaternion(random_index);

        // Colour keys (`+00/+04`, stride `0x1c`).
        let c_count = u(emitter_block::COLOR_KEY_COUNT) as usize;
        let c_pointer = u(emitter_block::COLOR_KEYS_POINTER) as usize;
        let mut ckeys: Vec<([f32; 4], [f32; 4], f32)> = Vec::new();
        for k in 0..c_count.min(COLOR_KEYS_IN_SHADER) {
            let o = c_pointer + k * color_key_record::SIZE;
            if c_pointer == 0 || o + color_key_record::SIZE > afnc.len() {
                break;
            }
            let color1 = rgba(rd_u32(afnc, o + color_key_record::COLOR));
            let first = if rd_u32(afnc, o) == color_key_record::KIND_RANDOM { rgba(rd_u32(afnc, o + color_key_record::COLOR_SECOND)) } else { color1 };
            ckeys.push((first, color1, rd_f32(afnc, o + color_key_record::DURATION)));
        }
        let mut times = [0.0_f32; COLOR_KEYS_IN_SHADER];
        for k in 0..COLOR_KEYS_IN_SHADER {
            let (d, s, tm) = match (ckeys.get(k), ckeys.last()) {
                (Some(&(first, second, duration)), _) => ([first[0] - second[0], first[1] - second[1], first[2] - second[2], first[3] - second[3]], second, duration),
                (None, Some(&(first, second, _))) => ([first[0] - second[0], first[1] - second[1], first[2] - second[2], first[3] - second[3]], second, 0.0),
                (None, None) => ([1.0; 4], [1.0; 4], 0.0),
            };
            pp[shader_slot::COLOR_KEY_DIFFERENCE + 2 * k] = d;
            pp[shader_slot::COLOR_KEY_BASE + 2 * k] = s;
            times[k] = tm;
        }
        pp[shader_slot::COLOR_KEY_TIMES] = [times[0], times[1], times[2], times[3]];
        pp[shader_slot::VARIATION][0] = times[4];
        let color_time_sum = ckeys.iter().skip(1).map(|k| k.2.max(0.0)).sum();

        // Scale keys (`+08/+0c`, stride `0x20`).
        let s_count = u(emitter_block::SCALE_KEY_COUNT) as usize;
        let s_pointer = u(emitter_block::SCALE_KEYS_POINTER) as usize;
        let mut skeys: Vec<[f32; 4]> = Vec::new();
        for k in 0..s_count.min(SCALE_KEYS_IN_SHADER) {
            let o = s_pointer + k * scale_key_record::SIZE;
            if s_pointer == 0 || o + scale_key_record::SIZE > afnc.len() {
                break;
            }
            skeys.push([rd_f32(afnc, o + scale_key_record::SCALE_X), rd_f32(afnc, o + scale_key_record::SCALE_Y), 1.0, rd_f32(afnc, o + scale_key_record::DURATION)]);
        }
        for k in 0..SCALE_KEYS_IN_SHADER {
            pp[shader_slot::SCALE_KEYS + k] = match (skeys.get(k), skeys.last()) {
                (Some(&s), _) => s,
                (None, Some(&s)) => [s[0], s[1], s[2], 1.0],
                (None, None) => [1.0, 1.0, 1.0, 0.0],
            };
        }

        // Physics (`+10/+14`, stride `0x34`): type `1` accel, `2` radial, `3` ignored, else velocity.
        let (mut velocity, mut acceleration, mut radial) = (Vec::new(), Vec::new(), Vec::new());
        let p_pointer = u(emitter_block::PHYSICS_POINTER) as usize;
        for k in 0..u(emitter_block::PHYSICS_COUNT) as usize {
            let o = p_pointer + k * physics_record::SIZE;
            if p_pointer == 0 || o + physics_record::SIZE > afnc.len() {
                break;
            }
            let g = |x: usize| rd_f32(afnc, o + x);
            let e = [g(physics_record::MAXIMUM_X), g(physics_record::MAXIMUM_Y), g(physics_record::MAXIMUM_Z), g(physics_record::MINIMUM_X), g(physics_record::MINIMUM_Y), g(physics_record::MINIMUM_Z), g(physics_record::START), g(physics_record::END)];
            match rd_u32(afnc, o + physics_record::KIND) {
                physics_record::KIND_ACCELERATION => acceleration.push(e),
                physics_record::KIND_RADIAL => radial.push(e),
                physics_record::KIND_IGNORED => {}
                _ => velocity.push(e),
            }
        }
        let mut force = Vec::new();
        let f_pointer = u(emitter_block::FORCES_POINTER) as usize;
        for k in 0..u(emitter_block::FORCE_COUNT) as usize {
            let o = f_pointer + k * force_record::SIZE;
            if f_pointer == 0 || o + force_record::SIZE > afnc.len() {
                break;
            }
            let g = |x: usize| rd_f32(afnc, o + x);
            force.push([g(force_record::MAXIMUM_X), g(force_record::MAXIMUM_Y), g(force_record::MAXIMUM_Z), g(force_record::MINIMUM_X), g(force_record::MINIMUM_Y), g(force_record::MINIMUM_Z), g(force_record::DURATION), g(force_record::DURATION)]);
        }
        let mut deceleration = Vec::new();
        let d_pointer = u(emitter_block::DECELERATIONS_POINTER) as usize;
        for k in 0..u(emitter_block::DECELERATION_COUNT) as usize {
            let o = d_pointer + k * deceleration_record::SIZE;
            if d_pointer == 0 || o + deceleration_record::SIZE > afnc.len() {
                break;
            }
            let duration = rd_f32(afnc, o + deceleration_record::DURATION);
            deceleration.push([rd_f32(afnc, o), 0.0, 0.0, 0.0, 0.0, 0.0, duration, duration]);
        }
        let cap = |v: Vec<PhysicsElement>| v.into_iter().take(PHYSICS_ELEMENTS_PER_GROUP).collect::<Vec<_>>();
        put_physics_group(&mut pp, shader_slot::VELOCITY, &cap(velocity));
        put_physics_group(&mut pp, shader_slot::ACCELERATION, &cap(acceleration));
        put_physics_group(&mut pp, shader_slot::RADIAL, &cap(radial));
        put_physics_group(&mut pp, shader_slot::FORCE, &cap(force));
        put_physics_group(&mut pp, shader_slot::DECELERATION, &cap(deceleration));

        // Flipbook (`+bc..+d0`, ints).
        let columns = i(emitter_block::COLUMNS);
        let rows = if i(emitter_block::ROWS) <= 0 { columns } else { i(emitter_block::ROWS) };
        let frames = if i(emitter_block::FRAMES) <= 0 { columns * rows } else { i(emitter_block::FRAMES) };
        pp[shader_slot::FLIPBOOK_GRID] = [1.0 / columns as f32, 1.0 / rows as f32, i(emitter_block::RANDOM_START).min(1) as f32, frames as f32];
        let frame_time = if f(emitter_block::FRAME_TIME) < 0.0 { life / frames as f32 } else { f(emitter_block::FRAME_TIME) };
        pp[shader_slot::FLIPBOOK_TIMING] = [frame_time.max(MINIMUM_FRAME_TIME), f32::from(afnc[q + emitter_block::LOOPING]), 0.0, 1.0];

        // Wrap (`56..58`) defaults and distance fade (`+dc`, `+e0`).
        pp[shader_slot::WRAP_AND_NEAR_FADE] = [0.0, 0.0, 0.0, f(emitter_block::NEAR_FADE_DISTANCE)];
        pp[shader_slot::WRAP_AND_FAR_FADE] = [UNBOUNDED_WRAP_EXTENT, UNBOUNDED_WRAP_EXTENT, UNBOUNDED_WRAP_EXTENT, if f(emitter_block::FAR_FADE_DISTANCE) <= 0.0 { UNBOUNDED_FAR_FADE_DISTANCE } else { f(emitter_block::FAR_FADE_DISTANCE) }];
        pp[shader_slot::WRAP_LAST] = [0.0; 4];

        let ring = (life * rate) as i32;
        Some(Self {
            pp,
            rate,
            life,
            max_particles,
            prewarm: i(emitter_block::PREWARM),
            emit_value: u(emitter_block::EMIT_VALUE),
            stop_mode: u(emitter_block::STOP_MODE),
            stop_parameter: f(emitter_block::STOP_PARAMETER),
            cube_seeds,
            small_buffer: 2 * max_particles.min(ring) <= SMALL_SEED_TABLE_MAXIMUM_DOUBLED_PARTICLES,
            reverse: u(emitter_block::REVERSE) != 0,
            color_time_sum,
        })
    }

    /// Re-seeds `pp5` for this emitter's position in the scene's construction order.
    pub fn set_random_index(&mut self, random_index: u32) {
        self.pp[shader_slot::SEED_ROTATION] = seed_rotation_quaternion(random_index);
    }

    /// `particleParam[0].z >= 0.5`: particles keep the emitter transform of their spawn frame.
    #[must_use]
    pub fn world_space(&self) -> bool {
        self.pp[shader_slot::TIMING_AND_SPACE][2] >= WORLD_SPACE_THRESHOLD
    }

    /// Emission can never reach the budget: the window list stays `[(0, t)]` forever.
    fn never_saturates(&self) -> bool {
        self.stop_mode == stop_mode::NEVER && self.emit_value == EMIT_VALUE_ON && ((self.life * self.rate) as i32) < self.max_particles
    }
}

// ---------------------------------------------------------------------------------------------
// The exe's polynomial cos (`0x66c8a0`) and sin (`0x66dc30`).

fn cos_polynomial(z: f64) -> f64 {
    let z2 = z * z;
    (((z2 * (1.0 / 40320.0) - 1.0 / 720.0) * z2 + 1.0 / 24.0) * z2 - 0.5) * z2 + 1.0
}
fn sin_polynomial(z: f64) -> f64 {
    let z2 = z * z;
    ((((z2 * (1.0 / 362_880.0) - 1.0 / 5040.0) * z2 + 1.0 / 120.0) * z2 - 1.0 / 6.0) * z2 + 1.0) * z
}
/// `1 / 2pi`.
const TURNS_PER_RADIAN: f64 = 0.159_154_943_091_895_35;
/// The first of the four quarter-turn sectors is centred on phase zero.
const HALF_SECTOR_TURN: f64 = 0.125;
/// Sector bounds in turns.
const FIRST_SECTOR_END: f64 = 0.125;
const SECOND_SECTOR_END: f64 = 0.375;
const THIRD_SECTOR_END: f64 = 0.625;
/// Centres of the second and fourth sectors in turns.
const QUARTER_TURN: f64 = 0.25;
const THREE_QUARTER_TURN: f64 = 0.75;

/// Quarter-turn phase in `[-0.125, 0.875)` as the exe computes it.
fn phase(x: f64) -> f64 {
    let y = x * TURNS_PER_RADIAN + HALF_SECTOR_TURN;
    y - f64::from(y as i32) - HALF_SECTOR_TURN
}
const TAU64: f64 = std::f64::consts::TAU;

/// `chusanApp.exe:0x66c8a0` (cos).
#[must_use]
pub fn exe_cos(x: f32) -> f32 {
    let mut x = f64::from(x);
    if x < 0.0 {
        x = -x;
    }
    let p = phase(x);
    let r = if p < FIRST_SECTOR_END {
        cos_polynomial(p * TAU64)
    } else if p < SECOND_SECTOR_END {
        -sin_polynomial((p - QUARTER_TURN) * TAU64)
    } else if p < THIRD_SECTOR_END {
        -cos_polynomial((p - 0.5) * TAU64)
    } else {
        sin_polynomial((p - THREE_QUARTER_TURN) * TAU64)
    };
    r as f32
}

/// `chusanApp.exe:0x66dc30` (sin).
#[must_use]
pub fn exe_sin(x: f32) -> f32 {
    let mut x = f64::from(x);
    if x < 0.0 {
        x = std::f64::consts::PI - x;
    }
    let p = phase(x);
    let r = if p < FIRST_SECTOR_END {
        sin_polynomial(p * TAU64)
    } else if p < SECOND_SECTOR_END {
        cos_polynomial((p - QUARTER_TURN) * TAU64)
    } else if p < THIRD_SECTOR_END {
        -sin_polynomial((p - 0.5) * TAU64)
    } else {
        -cos_polynomial((p - THREE_QUARTER_TURN) * TAU64)
    };
    r as f32
}

/// `Rx(a) * Ry(b) * Rz(c)` (column vectors), as built by `0x769e10`, `0xc39d30`, `0x769f60`.
fn rotation_xyz(a: f32, b: f32, c: f32) -> [[f32; 3]; 3] {
    let (c1, s1) = (exe_cos(a), exe_sin(a));
    let (c2, s2) = (exe_cos(b), exe_sin(b));
    let (c3, s3) = (exe_cos(c), exe_sin(c));
    [
        [c2 * c3, -(c2 * s3), s2],
        [c1 * s3 + s1 * s2 * c3, c1 * c3 - s1 * s2 * s3, -(s1 * c2)],
        [s1 * s3 - c1 * s2 * c3, s1 * c3 + c1 * s2 * s3, c1 * c2],
    ]
}

/// Quaternion `(x, y, z, w)` whose `calcRotMatrix` is `m`.
fn matrix3_to_quaternion(m: [[f32; 3]; 3]) -> [f32; 4] {
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, 0.25 * s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [0.25 * s, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][1] + m[1][0]) / s, 0.25 * s, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, 0.25 * s, (m[1][0] - m[0][1]) / s]
    }
}

/// The msvcrt `rand()` generator.
mod msvcrt_random {
    /// State without a `srand` call, or after `srand(1)`.
    pub const INITIAL_SEED: u32 = 1;
    pub const MULTIPLIER: u32 = 214_013;
    pub const INCREMENT: u32 = 2_531_011;
    pub const OUTPUT_SHIFT: u32 = 16;
    pub const OUTPUT_MASK: u32 = 0x7fff;
}

/// msvcrt `rand()` from `srand(1)`, skipped `skip` calls ahead.
fn msvcrt_random_sequence(skip: u32, out: &mut [u32]) {
    let mut s: u32 = msvcrt_random::INITIAL_SEED;
    let mut step = || {
        s = s.wrapping_mul(msvcrt_random::MULTIPLIER).wrapping_add(msvcrt_random::INCREMENT);
        (s >> msvcrt_random::OUTPUT_SHIFT) & msvcrt_random::OUTPUT_MASK
    };
    for _ in 0..skip {
        step();
    }
    for v in out {
        *v = step();
    }
}

/// `pp5`: three `(rand() & 0x3ff) / 124` radian angles fed to `Rx * Ry * Rz` (init `0x131ba10`).
fn seed_rotation_quaternion(random_index: u32) -> [f32; 4] {
    let mut r = [0_u32; 3];
    msvcrt_random_sequence(random_index.saturating_mul(RANDOM_CALLS_PER_EMITTER), &mut r);
    let angle = |v: u32| (v & SEED_ROTATION_RANDOM_MASK) as f32 * SEED_ROTATION_RANDOM_TO_RADIANS;
    matrix3_to_quaternion(rotation_xyz(angle(r[0]), angle(r[1]), angle(r[2])))
}

// ---------------------------------------------------------------------------------------------
// Seed tables.

/// Parameters of the standard MT19937 generator; the tempering names follow its paper.
mod mt19937 {
    pub const STATE_WORDS: usize = 624;
    pub const MIDDLE_WORD: usize = 397;
    pub const SEED_MULTIPLIER: u32 = 1_812_433_253_u32;
    pub const SEED_SHIFT: u32 = 30;
    pub const UPPER_MASK: u32 = 0x8000_0000;
    pub const LOWER_MASK: u32 = 0x7fff_ffff;
    pub const TWIST_MATRIX: u32 = 0x9908_b0df;
    pub const TEMPERING_SHIFT_U: u32 = 11;
    pub const TEMPERING_SHIFT_S: u32 = 7;
    pub const TEMPERING_MASK_B: u32 = 0x9d2c_5680;
    pub const TEMPERING_SHIFT_T: u32 = 15;
    pub const TEMPERING_MASK_C: u32 = 0xefc6_0000;
    pub const TEMPERING_SHIFT_L: u32 = 18;
}

struct Mt19937 {
    mt: [u32; mt19937::STATE_WORDS],
    index: usize,
}
impl Mt19937 {
    fn new(seed: u32) -> Self {
        let mut mt = [0_u32; mt19937::STATE_WORDS];
        mt[0] = seed;
        for i in 1..mt19937::STATE_WORDS {
            mt[i] = mt19937::SEED_MULTIPLIER.wrapping_mul(mt[i - 1] ^ (mt[i - 1] >> mt19937::SEED_SHIFT)).wrapping_add(i as u32);
        }
        Self { mt, index: mt19937::STATE_WORDS }
    }
    fn next_u32(&mut self) -> u32 {
        if self.index >= mt19937::STATE_WORDS {
            for i in 0..mt19937::STATE_WORDS {
                let y = (self.mt[i] & mt19937::UPPER_MASK) | (self.mt[(i + 1) % mt19937::STATE_WORDS] & mt19937::LOWER_MASK);
                let mut v = self.mt[(i + mt19937::MIDDLE_WORD) % mt19937::STATE_WORDS] ^ (y >> 1);
                if y & 1 != 0 {
                    v ^= mt19937::TWIST_MATRIX;
                }
                self.mt[i] = v;
            }
            self.index = 0;
        }
        let mut y = self.mt[self.index];
        self.index += 1;
        y ^= y >> mt19937::TEMPERING_SHIFT_U;
        y ^= (y << mt19937::TEMPERING_SHIFT_S) & mt19937::TEMPERING_MASK_B;
        y ^= (y << mt19937::TEMPERING_SHIFT_T) & mt19937::TEMPERING_MASK_C;
        y ^ (y >> mt19937::TEMPERING_SHIFT_L)
    }
}

/// Seed draw to `[0, 1]`: one over the largest 16-bit value.
const INVERSE_65535: f32 = 1.525_902_2e-5;
/// Seed draw to radians: four full turns over the 16-bit range.
const SEED_ANGLE: f32 = 0.000_383_501_06;

/// Seed tangent `xyz` records of one table; index with `[ip38 cube][ip39 small][ip3a reverse]`.
static TABLES: OnceLock<SeedTables> = OnceLock::new();

fn build_tables() -> SeedTables {
    let mut mersenne_twister = Mt19937::new(SEED_TABLE_SEED);
    let draw = |mersenne_twister: &mut Mt19937| (mersenne_twister.next_u32() % SEED_DRAW_MODULUS) as f32;
    let mut out: SeedTables = Default::default();
    for (a, per_a) in out.iter_mut().enumerate() {
        for (b, per_b) in per_a.iter_mut().enumerate() {
            let n = if b == 1 { SMALL_SEED_TABLE_RECORDS } else { LARGE_SEED_TABLE_RECORDS };
            for table in per_b.iter_mut() {
                table.reserve(n);
                for _ in 0..n {
                    let mut v = [0.0_f32; 3];
                    for c in &mut v {
                        let x = draw(&mut mersenne_twister) * INVERSE_65535;
                        *c = x + x - 1.0;
                    }
                    if a == 0 {
                        let t1 = draw(&mut mersenne_twister) * SEED_ANGLE;
                        let t2 = draw(&mut mersenne_twister) * SEED_ANGLE;
                        let t3 = draw(&mut mersenne_twister) * SEED_ANGLE;
                        let m = rotation_xyz(t1, t2, t3);
                        let mut o = [
                            m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
                            m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
                            m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
                        ];
                        let length = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt();
                        if length.abs() > f32::EPSILON {
                            let inverse = 1.0 / length;
                            for c in &mut o {
                                *c *= inverse;
                            }
                        }
                        let r = draw(&mut mersenne_twister) * INVERSE_65535;
                        v = [r * o[0], r * o[1], r * o[2]];
                    }
                    table.push(v);
                }
            }
        }
    }
    out
}

/// Seed table `(cube, small, reverse)` (`N` records; the GPU buffer holds `2N` with `w` = slot).
#[must_use]
pub fn tangent_table(cube: bool, small: bool, reverse: bool) -> &'static [[f32; 3]] {
    &TABLES.get_or_init(build_tables)[usize::from(cube)][usize::from(small)][usize::from(reverse)]
}

// ---------------------------------------------------------------------------------------------
// Emission windows (`0x131dbc0`).

/// Emission state of one emitter: up to four `[start, end)` birth-time windows.
#[derive(Debug, Clone, PartialEq)]
pub struct EmitState {
    pub emitting: bool,
    pub windows: Vec<[f32; 2]>,
}

impl EmitState {
    #[must_use]
    pub fn new(p: &BasicParticleParameters) -> Self {
        Self { emitting: p.emit_value != 0, windows: vec![[0.0, 0.0]] }
    }

    /// One frame update at emitter time `t` (node clock + prewarm).
    pub fn step(&mut self, p: &BasicParticleParameters, t: f32) {
        let stopped = (p.stop_mode == stop_mode::AT_FRAME && t >= p.stop_parameter) || (p.stop_mode == stop_mode::AFTER_PARTICLES && p.rate * t > p.stop_parameter + 1.0);
        let want = if stopped {
            false
        } else if p.emit_value == EMIT_VALUE_ON {
            let life_start = (t - p.life).max(0.0);
            let sum: f32 = self.windows.iter().map(|w| (t.min(w[1]) - life_start.max(w[0])).max(0.0)).sum();
            let n = (p.rate * sum) as i32;
            if n >= p.max_particles {
                if self.emitting
                    && let Some(last) = self.windows.last_mut()
                {
                    last[1] = (t - (n - p.max_particles) as f32 / p.rate).max(0.0);
                }
                false
            } else {
                true
            }
        } else {
            false
        };
        if want && !self.emitting {
            self.windows.push([t, t]);
            if self.windows.len() > MAXIMUM_WINDOWS {
                self.windows.remove(0);
            }
        }
        self.emitting = want;
        if want && let Some(last) = self.windows.last_mut() {
            last[1] = t;
        }
    }
}

thread_local! {
    static WINDOW_CACHE: RefCell<HashMap<(usize, u32), (i64, EmitState)>> = RefCell::new(HashMap::new());
}

/// Node-clock frames per 60 Hz game frame (`TimeRate`), sanitised.
#[inline]
fn frame_step(step: f32) -> f32 {
    if step.is_finite() && step > 0.0 { step } else { 1.0 }
}

/// Emission windows at emitter time `prewarm + clock`. The exe runs its per-frame update once per
/// 60 Hz game frame `k` at `t = prewarm + node clock`, and the node clock advances `step`
/// (`TimeRate`) frames per game frame; an open window is extended to the exact time.
#[must_use]
pub fn windows_at(p: &BasicParticleParameters, clock: f32, step: f32) -> Vec<[f32; 2]> {
    let t = p.prewarm as f32 + clock;
    if clock < 0.0 {
        return Vec::new();
    }
    if p.never_saturates() {
        return vec![[0.0, t]];
    }
    let step = frame_step(step);
    let k_end = (clock / step).floor() as i64;
    let run = |emit_state: &mut EmitState, from: i64| {
        for k in from..=k_end {
            emit_state.step(p, p.prewarm as f32 + k as f32 * step);
        }
    };
    let mut emit_state = if k_end <= DIRECT_REPLAY_FRAMES {
        let mut emit_state = EmitState::new(p);
        run(&mut emit_state, 0);
        emit_state
    } else {
        let key = (std::ptr::from_ref(p) as usize, step.to_bits());
        WINDOW_CACHE.with(|c| {
            let mut c = c.borrow_mut();
            let (mut done, mut emit_state) = match c.get(&key) {
                Some((d, s)) if *d <= k_end => (*d, s.clone()),
                _ => (-1, EmitState::new(p)),
            };
            if done < k_end {
                run(&mut emit_state, done + 1);
                done = k_end;
            }
            if c.len() > WINDOW_CACHE_LIMIT {
                c.clear();
            }
            c.insert(key, (done, emit_state.clone()));
            emit_state
        })
    };
    if emit_state.emitting
        && let Some(last) = emit_state.windows.last_mut()
    {
        last[1] = t;
    }
    emit_state.windows
}

// ---------------------------------------------------------------------------------------------
// Ring and vertex shader.

/// Camera inputs of `calcParticleWorldPos`.
#[derive(Debug, Clone, Copy)]
pub struct ParticleView {
    pub eye: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
}

/// One drawn particle: corners in `_color0.w` order `(0,0) (1,0) (0,1) (1,1)`.
#[derive(Debug, Clone, Copy)]
pub struct ParticleQuad {
    pub position: [[f32; 3]; 4],
    pub uv: [[f32; 2]; 4],
    /// `color * particleParam[4]` (straight alpha).
    pub color: [f32; 4],
}

#[inline]
fn fraction(x: f32) -> f32 {
    x - x.floor()
}
#[inline]
fn hlsl_fmod(x: f32, y: f32) -> f32 {
    if y == 0.0 { 0.0 } else { x % y }
}
#[inline]
fn lerp(a: f32, b: f32, s: f32) -> f32 {
    a + (b - a) * s
}
#[inline]
fn lerp4(a: [f32; 4], b: [f32; 4], s: f32) -> [f32; 4] {
    [lerp(a[0], b[0], s), lerp(a[1], b[1], s), lerp(a[2], b[2], s), lerp(a[3], b[3], s)]
}
#[inline]
fn saturate(x: f32) -> f32 {
    if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) }
}
#[inline]
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
#[inline]
fn random4(t: [f32; 3], seed: f32) -> [f32; 4] {
    [
        fraction(t[0] * (seed + shader_random_offset::X)),
        fraction(t[1] * (seed + shader_random_offset::Y)),
        fraction(t[2] * (seed + shader_random_offset::Z)),
        fraction(t[0] * (seed + shader_random_offset::W)),
    ]
}
fn quaternion_matrix(q: [f32; 4]) -> [[f32; 3]; 3] {
    let [x, y, z, w] = q;
    [
        [1.0 - 2.0 * y * y - 2.0 * z * z, 2.0 * x * y - 2.0 * w * z, 2.0 * x * z + 2.0 * w * y],
        [2.0 * x * y + 2.0 * w * z, 1.0 - 2.0 * x * x - 2.0 * z * z, 2.0 * y * z - 2.0 * w * x],
        [2.0 * x * z - 2.0 * w * y, 2.0 * y * z + 2.0 * w * x, 1.0 - 2.0 * x * x - 2.0 * y * y],
    ]
}
#[inline]
fn multiply3(m: [[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}
#[inline]
fn m4_point(m: Matrix4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}
#[inline]
fn m4_direction(m: Matrix4, d: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * d[0] + m[0][1] * d[1] + m[0][2] * d[2],
        m[1][0] * d[0] + m[1][1] * d[1] + m[1][2] * d[2],
        m[2][0] * d[0] + m[2][1] * d[1] + m[2][2] * d[2],
    ]
}
#[inline]
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline]
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = dot(v, v).sqrt();
    if l > 0.0 { [v[0] / l, v[1] / l, v[2] / l] } else { v }
}

/// The emitter matrix stored in each vertex at birth (`_color1` rotation, `_position`; no scale).
fn emission_matrix(world: Matrix4) -> Matrix4 {
    let color = |c: usize| normalize([world[0][c], world[1][c], world[2][c]]);
    let (x, y, z) = (color(0), color(1), color(2));
    [
        [x[0], y[0], z[0], world[0][3]],
        [x[1], y[1], z[1], world[1][3]],
        [x[2], y[2], z[2], world[2][3]],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Spawn-frame emitter transforms (`0x6ccbe0`). A particle created during game frame `k` stores
/// `slerp(q[k-1], q[k], x)` packed as `SHORT4N` and `lerp(p[k-1], p[k], x)`, `x = i / new`
/// over that frame's new particles; frame 0 uses the current transform for both ends.
/// `(k, count before, count after, (quat, pos) at k - 1, (quat, pos) at k)`.
type BirthFrame = (i64, i64, i64, ([f32; 4], [f32; 3]), ([f32; 4], [f32; 3]));

struct BirthFrames<'a> {
    p: &'a BasicParticleParameters,
    step: f32,
    k_now: i64,
    b_now: i64,
    world: Matrix4,
    birth_world: Option<&'a dyn Fn(i64) -> Matrix4>,
    /// `(k, b_prev, b_current, (q, pos) previous, (q, pos) current)` of the last frame looked up.
    last: Option<BirthFrame>,
}

impl<'a> BirthFrames<'a> {
    fn new(p: &'a BasicParticleParameters, world: Matrix4, clock: f32, step: f32, birth_world: Option<&'a dyn Fn(i64) -> Matrix4>) -> Self {
        let k_now = (clock / step).floor() as i64;
        let b_now = (p.rate * (p.prewarm as f32 + clock)) as i64;
        Self { p, step, k_now, b_now, world, birth_world, last: None }
    }

    /// `int(rate * t)` after the update of game frame `k`.
    fn count_at(&self, k: i64) -> i64 {
        if k < 0 { 0 } else { (self.p.rate * (self.p.prewarm as f32 + k as f32 * self.step)) as i64 }
    }

    fn rotation_position(m: Matrix4) -> ([f32; 4], [f32; 3]) {
        let e = emission_matrix(m);
        let q = matrix3_to_quaternion([[e[0][0], e[0][1], e[0][2]], [e[1][0], e[1][1], e[1][2]], [e[2][0], e[2][1], e[2][2]]]);
        (q, [e[0][3], e[1][3], e[2][3]])
    }

    fn matrix(&mut self, n: i64) -> Matrix4 {
        let Some(bw) = self.birth_world else { return emission_matrix(self.world) };
        // Game frame whose update created emission index `n`.
        let estimate = ((n + 1) as f32 / self.p.rate - self.p.prewarm as f32) / self.step;
        let mut k = if estimate.is_finite() { (estimate.ceil() as i64).clamp(0, self.k_now + 1) } else { self.k_now + 1 };
        while k > 0 && self.count_at(k - 1) > n {
            k -= 1;
        }
        while k <= self.k_now && self.count_at(k) <= n {
            k += 1;
        }
        if self.last.is_none_or(|l| l.0 != k) {
            let current_m = if k > self.k_now { self.world } else { bw(k) };
            let current = Self::rotation_position(current_m);
            let previous = if k == 0 { current } else { Self::rotation_position(bw(k - 1)) };
            let b_current = if k > self.k_now { self.b_now } else { self.count_at(k) };
            self.last = Some((k, self.count_at(k - 1), b_current, previous, current));
        }
        let (_, b_previous, b_current, (q0, p0), (q1, p1)) = self.last.unwrap_or_default();
        let new = (b_current - b_previous).max(1);
        let x = (n - b_previous) as f32 * (1.0 / new as f32);
        let q = slerp_exe(q0, q1, x);
        let q = q.map(|c| (c * SHORT4N_SCALE).trunc() / SHORT4N_SCALE);
        let r = quaternion_matrix(q);
        [
            [r[0][0], r[0][1], r[0][2], lerp(p0[0], p1[0], x)],
            [r[1][0], r[1][1], r[1][2], lerp(p0[1], p1[1], x)],
            [r[2][0], r[2][1], r[2][2], lerp(p0[2], p1[2], x)],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }
}

/// Quaternion slerp `0xf4ae10` (shortest arc, linear weights within `FLT_EPSILON` of parallel)
/// followed by the normalise of `0x6ccbe0`.
fn slerp_exe(a: [f32; 4], b: [f32; 4], s: f32) -> [f32; 4] {
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let sign = if d < 0.0 {
        d = -d;
        -1.0
    } else {
        1.0
    };
    // The exe's antiparallel branch (`d + 1 <= FLT_EPSILON`) cannot trigger after the sign flip.
    // `1 - d < FLT_EPSILON` (exact for `d >= 0.5`).
    let (wa, wb) = if d > 1.0 - f32::EPSILON {
        (1.0 - s, s)
    } else {
        let th = d.acos();
        let sine_total = th.sin();
        (((1.0 - s) * th).sin() / sine_total, (s * th).sin() / sine_total)
    };
    normalize4([0, 1, 2, 3].map(|c| wa * a[c] + sign * wb * b[c]))
}

fn normalize4(q: [f32; 4]) -> [f32; 4] {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 0.0 { q.map(|c| c / l) } else { [0.0, 0.0, 0.0, 1.0] }
}

fn calculate_velocity(position: &mut [f32; 3], t: f32, p0: [f32; 4], p1: [f32; 4], r: [f32; 4], accel: bool) {
    let v = [r[0] * p0[0] + p1[0], r[1] * p0[1] + p1[1], r[2] * p0[2] + p1[2]];
    let delta_time = if p0[3] >= t {
        return;
    } else if t >= p1[3] {
        p1[3] - p0[3]
    } else {
        t - p0[3]
    };
    let k = if accel { 0.5 * delta_time * delta_time } else { delta_time };
    for c in 0..3 {
        position[c] += v[c] * k;
    }
}

fn calculate_radial(position: &mut [f32; 3], t: f32, p0: [f32; 4], p1: [f32; 4], r: [f32; 4]) {
    let d = normalize([r[0] - 0.5, r[1] - 0.5, r[2] - 0.5]);
    let s = r[3] * p0[0] + p1[0];
    let delta_time = if p0[3] >= t {
        return;
    } else if t >= p1[3] {
        p1[3] - p0[3]
    } else {
        t - p0[3]
    };
    for c in 0..3 {
        position[c] += d[c] * s * delta_time;
    }
}

/// Appends the visible particles of one `6001008` emitter at node-clock frame `clock`.
#[expect(clippy::too_many_arguments, reason = "emitter state, clock and camera inputs of the vertex shader")]
pub fn emit_basic_particles(
    p: &BasicParticleParameters,
    world: Matrix4,
    node_color: [f32; 4],
    clock: f32,
    step: f32,
    birth_world: Option<&dyn Fn(i64) -> Matrix4>,
    view: &ParticleView,
    out: &mut Vec<ParticleQuad>,
) {
    if p.rate.is_nan() || p.rate <= 0.0 || p.life.is_nan() || p.life <= 0.0 || clock < 0.0 {
        return;
    }
    let step = frame_step(step);
    let t = p.prewarm as f32 + clock;
    let windows = windows_at(p, clock, step);
    let table = tangent_table(p.cube_seeds, p.small_buffer, p.reverse);
    let n_buffer = table.len() as i64;

    // Ring window (`0x6ccbe0`): `A` oldest live index, `B` one past the newest.
    let a = (p.rate * (t - p.life).max(0.0)) as i64;
    let rt = p.rate * t;
    let b = rt as i64;
    let fraction_b = rt - b as f32;
    let mut count = b - a;
    let mut start = a % n_buffer;
    if count > n_buffer {
        start += count - n_buffer;
        count = n_buffer;
    }
    // Emission index of the first drawn slot.
    let n_first = b - count;
    if start + count > 2 * n_buffer {
        count = (2 * n_buffer - start).max(0);
    }
    if count <= 0 {
        return;
    }
    // `particleParam[0].x`: the newest slot's age reference, `(end + frac) / rate - 1 / rate`.
    let current_time = ((start + count) as f32 + fraction_b) / p.rate - 1.0 / p.rate;
    // `particleParam[52..53]`: windows relative to `t`.
    let relative: Vec<[f32; 2]> = windows.iter().map(|w| [w[0] - t, w[1] - t]).collect();

    let pp = &p.pp;
    let seed_rotation = quaternion_matrix(pp[shader_slot::SEED_ROTATION]);
    let space = pp[shader_slot::TIMING_AND_SPACE][2];
    let billboard = pp[shader_slot::TIMING_AND_SPACE][3];
    let emit_m = emission_matrix(world);
    let mut births = BirthFrames::new(p, world, clock, step, birth_world);
    let world_scale = {
        let v = m4_direction(world, [1.0, 1.0, 1.0]);
        dot(v, v).sqrt() / 3.0_f32.sqrt()
    };
    // `eyeDir` and the billboard basis. The exe builds `x = normalize(cross(up, eyeDir))` in its
    // left-handed view space; its sign is fixed here so that `up = camera up` gives the camera right.
    let forward = normalize(cross(view.up, view.right));
    let handed = if dot(cross(view.up, forward), view.right) < 0.0 { -1.0 } else { 1.0 };
    let bb_up = if billboard > EMITTER_UP_BILLBOARD_THRESHOLD { m4_direction(world, [0.0, 1.0, 0.0]) } else { view.up };
    let y_axis = normalize(bb_up);
    let xr = normalize(cross(y_axis, forward));
    let x_axis = [xr[0] * handed, xr[1] * handed, xr[2] * handed];

    for i in 0..count {
        let s = start + i;
        let record = if p.reverse { table[((2 * n_buffer - 1 - s) % n_buffer) as usize] } else { table[(s % n_buffer) as usize] };
        let tangent = multiply3(seed_rotation, record);

        let vertex_time = s as f32 * pp[shader_slot::TIMING_AND_SPACE][1];
        if !relative.iter().any(|w| vertex_time >= w[0] + current_time && vertex_time < w[1] + current_time) {
            continue;
        }
        let r_time = random4(tangent, shader_random_seed::TIME);
        let time = (current_time - vertex_time) * (1.0 + pp[shader_slot::VARIATION][2] * r_time[0]);
        let ratio = fraction(tangent[0] * r_time[1] + r_time[2]);
        if lerp(1.0, ratio, pp[shader_slot::VARIATION][3]) < VANISH_THRESHOLD {
            continue;
        }

        let mut position = [
            hlsl_fmod(tangent[0] * pp[shader_slot::EMIT_SHAPE][3], pp[shader_slot::EMIT_SHAPE][0]),
            hlsl_fmod(tangent[1] * pp[shader_slot::EMIT_SHAPE][3], pp[shader_slot::EMIT_SHAPE][1]),
            hlsl_fmod(tangent[2] * pp[shader_slot::EMIT_SHAPE][3], pp[shader_slot::EMIT_SHAPE][2]),
        ];
        // `calcWorldMatrix`: the emitter rotation and position captured when the particle spawned.
        let birth_m = if space < WORLD_SPACE_THRESHOLD { emit_m } else { births.matrix(n_first + i) };
        if space >= BIRTH_TRANSFORM_FIRST_THRESHOLD {
            position = m4_point(birth_m, position);
        }

        // Decel (speed curve) integrates the physics time.
        let mut remaining_time = time;
        let mut tt = [0.0_f32, 1.0];
        for (k, base) in [shader_slot::DECELERATION, shader_slot::DECELERATION + 2, shader_slot::DECELERATION + 4].into_iter().enumerate() {
            let p0 = pp[base];
            if remaining_time > 0.0 {
                let next = remaining_time - p0[3];
                if next < 0.0 {
                    let next_speed = lerp(tt[1], p0[0], saturate(remaining_time / p0[3]));
                    tt[0] += remaining_time * lerp(tt[1], next_speed, 0.5);
                    tt[1] = next_speed;
                } else if k == 2 {
                    let next_speed = lerp(tt[1], p0[0], saturate(remaining_time / p0[3]));
                    tt[0] += p0[3] * lerp(tt[1], next_speed, 0.5);
                    tt[1] = next_speed;
                    tt[0] += next * p0[0];
                } else {
                    tt[0] += p0[3] * lerp(tt[1], p0[0], 0.5);
                    tt[1] = p0[0];
                }
                remaining_time = next;
            }
        }
        let decelerated_time = tt[0];

        let rv = random4(tangent, shader_random_seed::VELOCITY);
        calculate_velocity(&mut position, decelerated_time, pp[shader_slot::VELOCITY], pp[shader_slot::VELOCITY + 1], rv, false);
        calculate_velocity(&mut position, decelerated_time, pp[shader_slot::VELOCITY + 2], pp[shader_slot::VELOCITY + 2], rv, false);
        calculate_velocity(&mut position, decelerated_time, pp[shader_slot::VELOCITY + 4], pp[shader_slot::VELOCITY + 3], rv, false);
        let ra = random4(tangent, shader_random_seed::ACCELERATION);
        calculate_velocity(&mut position, decelerated_time, pp[shader_slot::ACCELERATION], pp[shader_slot::ACCELERATION + 1], ra, true);
        calculate_velocity(&mut position, decelerated_time, pp[shader_slot::ACCELERATION + 2], pp[shader_slot::ACCELERATION + 3], ra, true);
        calculate_velocity(&mut position, decelerated_time, pp[shader_slot::ACCELERATION + 4], pp[shader_slot::ACCELERATION + 5], ra, true);
        let rr = random4(tangent, shader_random_seed::RADIAL);
        calculate_radial(&mut position, decelerated_time, pp[shader_slot::RADIAL], pp[shader_slot::RADIAL + 1], rr);
        calculate_radial(&mut position, decelerated_time, pp[shader_slot::RADIAL + 2], pp[shader_slot::RADIAL + 3], rr);
        calculate_radial(&mut position, decelerated_time, pp[shader_slot::RADIAL + 4], pp[shader_slot::RADIAL + 5], rr);

        let rf = random4(tangent, shader_random_seed::FORCE);
        let mut remaining_time = decelerated_time;
        let mut force = [0.0_f32; 3];
        for (k, base) in [shader_slot::FORCE, shader_slot::FORCE + 2, shader_slot::FORCE + 4].into_iter().enumerate() {
            if remaining_time > 0.0 {
                let (p0, p1) = (pp[base], pp[base + 1]);
                let next = remaining_time - p0[3];
                let acceleration = [rf[0] * p0[0] + p1[0], rf[1] * p0[1] + p1[1], rf[2] * p0[2] + p1[2]];
                if next < 0.0 || k == 2 {
                    let s = saturate(remaining_time / p0[3]);
                    for c in 0..3 {
                        force[c] = lerp(force[c], acceleration[c], s);
                        position[c] += force[c] * remaining_time;
                    }
                } else {
                    force = acceleration;
                    for c in 0..3 {
                        position[c] += force[c] * p0[3];
                    }
                }
                remaining_time = next;
            }
        }

        // Size, scale curve, world scale.
        let rs = random4(tangent, shader_random_seed::SIZE);
        let size_x = rs[0] * pp[shader_slot::SIZE][0] + pp[shader_slot::SIZE][1];
        let size_y = if pp[shader_slot::SIZE][2] < 0.0 { size_x } else { rs[1] * pp[shader_slot::SIZE][2] + pp[shader_slot::SIZE][3] };
        let mut scale = [1.0_f32, 1.0, 0.0, 0.0];
        let mut remaining_time = time;
        for key in &pp[shader_slot::SCALE_KEYS..shader_slot::SCALE_KEYS + SCALE_KEYS_IN_SHADER] {
            if remaining_time > 0.0 {
                let next = remaining_time - key[3];
                scale = if next < 0.0 { lerp4(scale, *key, remaining_time / key[3]) } else { *key };
                remaining_time = next;
            }
        }
        let angle0 = rs[2] * pp[shader_slot::ROTATION][0] + pp[shader_slot::ROTATION][1];
        let angle1 = (rs[3] * pp[shader_slot::ROTATION][2] + pp[shader_slot::ROTATION][3]) * time;
        let (s0, c0) = angle0.sin_cos();
        let (s1, c1) = angle1.sin_cos();

        // Colour keys.
        let rc = random4(tangent, shader_random_seed::COLOR);
        let mut color = [1.0_f32, 1.0, 1.0, 0.0];
        let mut ct = time;
        let key_times = [pp[shader_slot::COLOR_KEY_TIMES][0], pp[shader_slot::COLOR_KEY_TIMES][1], pp[shader_slot::COLOR_KEY_TIMES][2], pp[shader_slot::COLOR_KEY_TIMES][3], pp[shader_slot::VARIATION][0]];
        for (k, &kt) in key_times.iter().enumerate() {
            if ct > 0.0 {
                let (p0, p1) = (pp[shader_slot::COLOR_KEY_DIFFERENCE + 2 * k], pp[shader_slot::COLOR_KEY_BASE + 2 * k]);
                let next = ct - kt;
                let pc = [rc[0] * p0[0] + p1[0], rc[1] * p0[1] + p1[1], rc[2] * p0[2] + p1[2], rc[3] * p0[3] + p1[3]];
                color = if next < 0.0 { lerp4(color, pc, ct / kt) } else { pc };
                ct = next;
            }
        }

        // Pattern index.
        let rp = random4(tangent, shader_random_seed::PATTERN);
        let mut index = (time / pp[shader_slot::FLIPBOOK_TIMING][0] + pp[shader_slot::FLIPBOOK_GRID][2] * pp[shader_slot::FLIPBOOK_GRID][3] * rp[2]).floor();
        index = if pp[shader_slot::FLIPBOOK_TIMING][1] == 0.0 { index.min(pp[shader_slot::FLIPBOOK_GRID][3]) } else { hlsl_fmod(index, pp[shader_slot::FLIPBOOK_GRID][3]) };
        let index_s = index * pp[shader_slot::FLIPBOOK_GRID][0];
        let uv_offset = [pp[shader_slot::FLIPBOOK_GRID][0] * (fraction(index_s) / pp[shader_slot::FLIPBOOK_GRID][0]), pp[shader_slot::FLIPBOOK_GRID][1] * index_s.floor()];

        let center = if space < WORLD_SPACE_THRESHOLD {
            m4_point(world, position)
        } else if space < BIRTH_TRANSFORM_FIRST_THRESHOLD {
            m4_point(birth_m, position)
        } else {
            position
        };
        // Wrap (`56..58`) is the identity for every shipped emitter (no shape 11/12).

        let dx = [center[0] - view.eye[0], center[1] - view.eye[1], center[2] - view.eye[2]];
        let distance = dot(dx, dx).sqrt();
        color[3] *= smoothstep(0.0, pp[shader_slot::WRAP_AND_NEAR_FADE][3], distance);
        color[3] *= smoothstep(pp[shader_slot::WRAP_AND_FAR_FADE][3], pp[shader_slot::WRAP_AND_FAR_FADE][3] * 0.5, distance);

        let mut quad = ParticleQuad {
            position: [[0.0; 3]; 4],
            uv: [[0.0; 2]; 4],
            color: [
                color[0] * node_color[0],
                color[1] * node_color[1],
                color[2] * node_color[2],
                color[3] * node_color[3],
            ],
        };
        if quad.color[3] <= 0.0 {
            continue;
        }
        for (ci, corner) in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].into_iter().enumerate() {
            let mut sv = [(corner[0] - 0.5) * size_x, (corner[1] - 0.5) * size_y];
            sv = [sv[0] * scale[0] * pp[shader_slot::FLIPBOOK_TIMING][3] * world_scale, sv[1] * scale[1] * pp[shader_slot::FLIPBOOK_TIMING][3] * world_scale];
            sv = [c0 * sv[0] - s0 * sv[1], s0 * sv[0] + c0 * sv[1]];
            sv = [c1 * sv[0] - s1 * sv[1], s1 * sv[0] + c1 * sv[1]];
            let offset = if billboard > BILLBOARD_THRESHOLD {
                [
                    sv[0] * x_axis[0] + sv[1] * y_axis[0],
                    sv[0] * x_axis[1] + sv[1] * y_axis[1],
                    sv[0] * x_axis[2] + sv[1] * y_axis[2],
                ]
            } else {
                m4_direction(world, [sv[0], sv[1], 0.0])
            };
            quad.position[ci] = [center[0] + offset[0], center[1] + offset[1], center[2] + offset[2]];
            quad.uv[ci] = [corner[0] * pp[shader_slot::FLIPBOOK_GRID][0] + uv_offset[0], corner[1] * pp[shader_slot::FLIPBOOK_GRID][1] + uv_offset[1]];
        }
        out.push(quad);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mt19937_matches_reference() {
        let mut mersenne_twister = Mt19937::new(5489);
        assert_eq!(mersenne_twister.next_u32(), 3_499_211_612);
        let mut mersenne_twister = Mt19937::new(1);
        assert_eq!(mersenne_twister.next_u32(), 1_791_095_845);
    }

    #[test]
    fn exe_trig_tracks_libm() {
        let mut x = -30.0_f32;
        while x < 30.0 {
            assert!((exe_cos(x) - x.cos()).abs() < 2.0e-6, "cos {x}");
            assert!((exe_sin(x) - x.sin()).abs() < 2.0e-6, "sin {x}");
            x += 0.013;
        }
    }

    #[test]
    fn seed_tables_have_exe_shapes() {
        for small in [false, true] {
            let n = if small { 2000 } else { 10000 };
            let ball = tangent_table(false, small, false);
            let cube = tangent_table(true, small, false);
            assert_eq!(ball.len(), n);
            assert_eq!(cube.len(), n);
            assert!(ball.iter().all(|v| v[0] * v[0] + v[1] * v[1] + v[2] * v[2] <= 1.0 + 1.0e-5));
            assert!(cube.iter().all(|v| v.iter().all(|c| (-1.0..=1.0).contains(c))));
        }
        // Each table continues the single MT stream: no two tables are equal.
        assert_ne!(tangent_table(true, false, false)[0], tangent_table(true, false, true)[0]);
    }

    #[test]
    fn rotation_matches_composed_axes() {
        let (a, b, c) = (0.3_f32, -1.1_f32, 2.0_f32);
        let m = rotation_xyz(a, b, c);
        let q = matrix3_to_quaternion(m);
        let back = quaternion_matrix(q);
        for r in 0..3 {
            for k in 0..3 {
                assert!((m[r][k] - back[r][k]).abs() < 1.0e-5);
            }
        }
    }

    fn parameters(rate: f32, life: f32, max: i32, stop_mode: u32, stop_parameter: f32) -> BasicParticleParameters {
        let mut pp = [[0.0_f32; 4]; 59];
        pp[0][1] = 1.0 / rate;
        BasicParticleParameters {
            pp,
            rate,
            life,
            max_particles: max,
            prewarm: 0,
            emit_value: 1,
            stop_mode,
            stop_parameter,
            cube_seeds: false,
            small_buffer: true,
            reverse: false,
            color_time_sum: 0.0,
        }
    }

    #[test]
    fn birth_matrices_interpolate_between_game_frames() {
        let p = parameters(2.0, 60.0, 500, 0, 0.0);
        let frame = |k: i64| {
            let a = k as f32 * 0.1;
            let (s, c) = a.sin_cos();
            [[c, -s, 0.0, k as f32], [s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
        };
        let bw: &dyn Fn(i64) -> Matrix4 = &frame;
        let mut births = BirthFrames::new(&p, frame(10), 10.0, 1.0, Some(bw));
        // Frame 0 creates nothing (`int(2 * 0) = 0`); frame `k` creates `2k - 2, 2k - 1` from
        // `k - 1` towards `k`, so index `n` sits at emitter time `n / 2`.
        for n in 0..20 {
            let m = births.matrix(n);
            let want = n as f32 * 0.5;
            assert!((m[0][3] - want).abs() < 1.0e-5, "pos {n}: {}", m[0][3]);
            let angle = m[1][0].atan2(m[0][0]);
            assert!((angle - want * 0.1).abs() < 2.0e-4, "rot {n}: {angle}");
        }
        // Half-speed node clock: game frame `k` is node time `k / 2`.
        let mut births = BirthFrames::new(&p, frame(20), 10.0, 0.5, Some(bw));
        for n in 0..20 {
            assert!((births.matrix(n)[0][3] - n as f32).abs() < 1.0e-5);
        }
    }

    #[test]
    fn unsaturated_emitter_keeps_one_window() {
        let p = parameters(2.0, 60.0, 500, 0, 0.0);
        assert_eq!(windows_at(&p, 1234.5, 1.0), vec![[0.0, 1234.5]]);
    }

    #[test]
    fn saturated_emitter_pauses_until_particles_expire() {
        // 1 particle per frame, 100 frame life, budget 50: emits for 50 frames, then waits.
        let p = parameters(1.0, 100.0, 50, 0, 0.0);
        let w = windows_at(&p, 80.0, 1.0);
        let last = *w.last().unwrap();
        assert!(last[1] <= 51.0, "{w:?}");
        let live: f32 = w.iter().map(|x| (80.0_f32.min(x[1]) - x[0]).max(0.0)).sum();
        assert!((live - 50.0).abs() <= 1.0, "{w:?}");
        // Emission resumes once the oldest particles fall out of the life span (frame 102).
        let w = windows_at(&p, 130.0, 1.0);
        assert_eq!(w, vec![[0.0, 51.0], [102.0, 130.0]]);
        let w = windows_at(&p, 160.0, 1.0);
        assert_eq!(w, vec![[0.0, 51.0], [102.0, 153.0]]);
    }

    #[test]
    fn stop_modes_close_the_window() {
        let p = parameters(1.0, 30.0, 500, 2, 40.0);
        let w = windows_at(&p, 100.0, 1.0);
        assert!(w.last().unwrap()[1] < 40.0, "{w:?}");
        let p = parameters(2.0, 30.0, 500, 1, 9.0);
        let w = windows_at(&p, 100.0, 1.0);
        assert!(w.last().unwrap()[1] <= 5.0, "{w:?}");
    }

    /// Bakes and steps every emitter in the game's AcroArts files (set `LUMINA_CHUSAN_DATA`).
    #[test]
    #[ignore = "needs CHUNITHM data"]
    fn game_emitters_stay_finite() {
        let Ok(root) = std::env::var("LUMINA_CHUSAN_DATA") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let (mut files, mut emitters, mut drawn) = (0, 0, 0_usize);
        let view = ParticleView { eye: [0.0, 57.0, 44.0], right: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0] };
        while let Some(directory) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&directory) else { continue };
            for e in entries.flatten() {
                let path = e.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().and_then(|x| x.to_str()) != Some("afb") {
                    continue;
                }
                let Ok(raw) = std::fs::read(&path) else { continue };
                let Some(scene) = crate::AfncScene::parse(&raw) else { continue };
                files += 1;
                for node in &scene.nodes {
                    let crate::afnc::AfncNodeKind::Particle(specification) = &node.kind else { continue };
                    let Some(p) = specification.basic.as_deref() else { continue };
                    emitters += 1;
                    assert!(p.pp.iter().flatten().all(|v| v.is_finite()), "{} {:?}", path.display(), p);
                    let mut out = Vec::new();
                    for clock in [0.0, 1.0, 37.5, 600.0, 5000.25] {
                        out.clear();
                        emit_basic_particles(p, IDENT, [1.0; 4], clock, 1.0, None, &view, &mut out);
                        drawn += out.len();
                        for q in &out {
                            assert!(q.position.iter().flatten().all(|v| v.is_finite()), "{} t={clock}", path.display());
                        }
                    }
                }
            }
        }
        eprintln!("files {files} emitters {emitters} quads {drawn}");
        assert!(emitters > 0);
    }

    const IDENT: Matrix4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
}
