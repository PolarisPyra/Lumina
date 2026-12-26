//! Exe-order runtime for the AcroArts Mom tracks that animate stage (`st_*`) and notefield
//! (`nf_*`) nodes, ported from `chusanApp.exe`.
//!
//! - Node update `0x12a3330`: init Moms, deferred queue, motion Moms (composed into the local
//!   matrix `+0x74`), post Moms, deferred queue. Each Mom multiplies straight into its target.
//! - World reset `0x12a3090`: every frame the node matrix restarts as parent × carry, so the
//!   relative matrix kept here is carry × (channel matrices in update order).
//! - `MomMatrix` (`100`, ctor `0x14db610`, update `0x14dbc00`), `MomMatrixGoal` (`106`,
//!   `0x14df7d0`) and `MomChangeState` (`751`, `0x14f6660`).
//! - setMotion `0x12a69a0` (clock reset, carry), lookup `0x12a6180`, tag walk `0x12a7370`, and
//!   the `0x8000` deferral of a setMotion aimed at the node that is updating.
//! - A game frame is three tree passes (`0x1536914`): spawn `0x12a4f70` (clock object slot 2,
//!   the Cor spawner), update `0x12a4cb0` (the parent's step into `+0xd0`, then the Moms) and
//!   clocks `0x12a4e30` (clock object `0x12c2cb0` adds the node's own `+0xd0`). `MomTimeRate`
//!   (`750`, `0x14f6310`) multiplies the step for the Moms after it, the children and the node's
//!   own clocks, and an `SglTimeRate` node (`6001016`, `0x1321dd0`) sets its children's step from
//!   its key curve at its clock from before the frame.
//!
//! The exe's global xorshift is seeded from the clock, so draws from it (rand modes 2/3, random
//! goal durations, random motion picks) use one deterministic [`ExeRandom`] per scene, called in exe
//! order. Everything seeded from the file (rand modes 0/1) matches the exe exactly.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::rc::Rc;

use super::afnc::{AfncNodeKind, AfncScene, AfncSpawn, AfncTimeRateSpecification, AnimationChangeStateTrack, AnimationGoalTrack, AnimationMatrixChannel, AnimationMaterialKey, AnimationMaterialTrack, AnimationMatrixTrack, AnimationMatrixErase2Track, AnimationMatrixEraseTrack, AnimationMaterialInterlockedTrack, AnimationEssenceSetTrack, AnimationModelTextureChangeTrack, AnimationMotionSetTrack, AnimationPlaceFanTrack, AnimationPatternTrack, AnimationPlaceLinearTrack, AnimationPlaceEntry, AnimationPlaceIndividualTrack, AnimationProgram, AnimationSendParameterKey, AnimationSendParameterTrack, AnimationTrack, AnimationUvScrollTrack, AnimationUvSetTrack};
use super::particle2d::{ExeRandom, cos16, sin16};

/// Column-vector matrix, `m[row][col]`, translation in `m[i][3]` (same layout as the player).
pub type Matrix4 = [[f32; 4]; 4];

const IDENTITY: Matrix4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// `0x1952b98`: degrees to 16-bit angle units.
const DEGREES_TO_ANGLE: f32 = f32::from_bits(0x4336_0b61);
/// `0x195abc4`.
const EPSILON: f32 = f32::from_bits(0x33d6_bf95);
/// `0x17da794`: `1 / 255`.
const INVERSE_255: f32 = f32::from_bits(0x3b80_8081);
/// `0x17db140`: `FLT_EPSILON`, the shortest key the curve evaluator interpolates over.
const KEY_EPSILON: f32 = f32::from_bits(0x3400_0000);
/// Game frames between saved simulator states.
const CHECKPOINT_FRAMES: i64 = 240;
/// Keeps a seed inside [`SEED_TABLE`].
const SEED_TABLE_INDEX_MASK: i32 = 0xff;
/// `0.01`: below this `sqrt(2 * dot + 2)` two directions count as opposite.
const OPPOSITE_DIRECTION_LIMIT: f32 = f32::from_bits(0x3c23_d70a);
/// The largest `f32` below the `i32` range.
const BELOW_I32_RANGE: f32 = -2_147_483_904.0;
/// The smallest `f32` above the `i32` range.
const ABOVE_I32_RANGE: f32 = 2_147_483_648.0;
/// `1e-4`: the least frames per entry `MomModelTexChange` divides by.
const MINIMUM_TEXTURE_CHANGE_SPEED: f32 = f32::from_bits(0x38d1_b717);
/// The loop length of a key curve whose keys add up to nothing.
const MINIMUM_LOOP_LENGTH: f32 = f32::from_bits(0x3480_0000);
/// Degrees where a quarter turn of sine rises from `-1` to `0` (the ease-in curves).
const SINE_IN_PHASE: f32 = 270.0;
/// [`AnimationChangeStateTrack::condition`]: fires on elapsed frames.
const ELAPSED_FRAMES_CONDITION: u32 = 0;
/// [`AnimationGoalTrack::mode`] that clears the translation of the finished matrix.
const DROP_BASE_TRANSLATION: u32 = 1;
/// `AnimationGoalEntry::interpolation` whose goal is a speed.
const VELOCITY_INTERPOLATION: u32 = 2;
/// The only action type that is run: a setMotion.
const SET_MOTION_ACTION: i32 = 2;
/// Values in one action record (`0x1c` bytes).
const ACTION_FIELDS: usize = 7;
/// A tag that fits every node.
const ANY_TAG: i32 = -1;
/// Motion id a node ctor looks up (`setMotion(lookup(-1))`).
const DEFAULT_MOTION_LOOKUP: i32 = -1;
/// [`AnimationPlaceFanTrack::rotate`] that steps along the arc without turning.
const TRANSLATE_ONLY: u32 = 0;
/// `AnimationCoordinateEntry::mode`: the matrix of the node with the id.
const TARGET_NODE_MATRIX: i32 = 0;
/// [`interlocked_mode::WORLD_X`] as an index base for the world axes.
const FIRST_WORLD_AXIS_MODE: usize = 2;
const OPAQUE_WHITE: u32 = 0xffff_ffff;
/// Alpha byte of a `0xAABBGGRR` colour.
const ALPHA_MASK: u32 = 0xff00_0000;
/// Colour bytes of a `0xAABBGGRR` colour.
const COLOR_WITHOUT_ALPHA_MASK: u32 = 0x00ff_ffff;
const OPAQUE_ALPHA: u32 = 0xff;
/// A random maximum at or below this is not used.
const NO_RANDOM_MAXIMUM: f32 = -1.0;
/// No material key has a cached colour yet.
const NO_KEY_PICKED: i32 = -1;
/// `EscTexture`.
const TEXTURE_RESOURCE_TYPE: u32 = 300;
/// Texture resources a UV Mom ctor fetches from its node.
const UV_TEXTURES: usize = 3;
/// [`UV_TEXTURES`] in the type of a node's texture count.
const UV_TEXTURES_LIMIT: u32 = 3;
/// Texture resources `Sgl2DPrimitive` copies its data rect into.
const PRIMITIVE_RECTANGLE_TEXTURES: u32 = 2;
/// [`AnimationUvScrollTrack::layer`] that moves them all.
const EVERY_LAYER: i32 = -1;
/// [`AnimationUvSetTrack::target`] that writes them all.
const EVERY_TARGET: i32 = -1;
/// Periods and intervals of the UV Moms up to this count as none.
const UV_PERIOD_EPSILON: f32 = 1e-7;
/// `AnimationMotionSetEntry::motion`: a random motion.
const RANDOM_MOTION: i32 = -1;
/// `AnimationMotionSetEntry::motion` of `star::MomMotionSet`: the node's copy index.
const COPY_INDEX_MOTION: i32 = -2;
/// `AnimationMotionSetEntry::start`: a random first frame.
const RANDOM_START: f32 = -1.0;
/// A `MomMotionSet` speed or blend frame before the first entry starts.
const UNSET_MOTION_VALUE: f32 = -1.0;
/// [`AnimationEssenceSetTrack::index`]: a random entry.
const RANDOM_ESSENCE_INDEX: i32 = -1;
/// A constant `MomSendParam` key below this keeps the last value sent.
const MINIMUM_CONSTANT_VALUE: f32 = -100_000.0;
const ANGLE_UNITS_PER_TURN: f32 = 65536.0;
/// A `MomSendParam` key this long or shorter never ends.
const ENDLESS_KEY: f32 = -1.0;
/// [`AnimationSendParameterTrack::time_mode`]: advance by the node's step.
const NODE_STEP_TIME: u32 = 0;
/// [`AnimationSendParameterTrack::mode`]: the value sets a node parameter.
const NODE_PARAMETER_MODE: u32 = 0;
/// Node parameters kept for `MomSendParam`.
const NODE_PARAMETERS: usize = 8;
/// A spawn window without an end.
const NO_WINDOW_END: f32 = -1.0_f32;
/// The next spawn time of a one-shot descriptor.
const NO_NEXT_SPAWN: f32 = -1.0;
/// Later spawns may happen at any time.
const NO_LIFE_LIMIT: f32 = -1.0;
const UNLIMITED_SPAWNS: i32 = -1;
/// `AfncSpawn::flags`: the first spawn does not roll its probability.
const SKIP_FIRST_ROLL: u32 = 0x10;
/// The probability roll is `randint(99)`, compared with the percent chance.
const HIGHEST_PERCENT_ROLL: i32 = 99;
/// Memory for the frames a runner keeps.
const FRAME_RING_BYTES: usize = 16 * 1024 * 1024;
const MINIMUM_RING_FRAMES: usize = 64;
const MAXIMUM_RING_FRAMES: usize = 1200;
/// Cached runners before the cache is emptied.
const MAXIMUM_RUNNERS: usize = 8;

/// Node types (class ids) the Moms test.
mod node_type {
    /// `SglBasicModel`.
    pub const SGL_BASIC_MODEL: u32 = 6_001_001;
    /// `Sgl2DPrimitive`.
    pub const SGL_2D_PRIMITIVE: u32 = 200;
}

/// [`AnimationMatrixChannel::mode`]. The second half of the list draws its values from a range.
mod matrix_mode {
    pub const SET: u32 = 0;
    pub const LINEAR: u32 = 1;
    pub const ACCELERATION: u32 = 2;
    pub const SINE: u32 = 3;
    pub const RANDOM_SET: u32 = 4;
    pub const RANDOM_VELOCITY: u32 = 5;
    pub const RANDOM_ACCELERATION: u32 = 6;
    pub const RANDOM_SINE: u32 = 7;
}

/// [`AnimationMatrixChannel::kind`]: what a channel changes.
mod matrix_kind {
    pub const TRANSLATE: u32 = 0;
    pub const ROTATE: u32 = 1;
    pub const SCALE: u32 = 2;
}

/// [`AnimationMatrixChannel::sub`]: how a translation channel writes its target (`0x14dd030`).
mod translate_mode {
    /// Replaces the target translation.
    pub const ABSOLUTE: i32 = 1;
    /// Adds to the target translation without its rotation.
    pub const ADD: i32 = 2;
}

/// [`AnimationMatrixChannel::random_mode`]. The other value rolls the global generator once.
mod matrix_random_mode {
    /// Seed table, seeded by the node.
    pub const NODE_SEED: u32 = 0;
    /// Seed table, seeded by the parameter.
    pub const PARAMETER_SEED: u32 = 1;
    /// The global generator, every frame.
    pub const EVERY_FRAME: u32 = 3;
}

/// Seed table steps from a channel's seed to its other random values (the first range starts at the seed itself).
mod matrix_seed_offset {
    pub const SECOND_RANGE: i32 = 3;
    pub const PERIOD: i32 = 6;
    pub const PHASE: i32 = 7;
}

/// [`AnimationMatrixTrack::target`].
mod matrix_target {
    pub const NODE: u32 = 0;
    pub const CAMERA_EYE: u32 = 1;
    pub const CAMERA_TARGET: u32 = 2;
}

/// `AnimationGoalEntry::kind`, also the index of its accumulator.
mod goal_kind {
    pub const TRANSLATE: usize = 0;
    pub const ROTATE: usize = 1;
    pub const SCALE: usize = 2;
}

/// `AnimationGoalEntry::easing`. The other value is linear.
mod goal_easing {
    pub const SINE_OUT: u32 = 1;
    pub const SINE_IN: u32 = 2;
    pub const POWER: u32 = 3;
    pub const ROOT: u32 = 4;
}

/// [`GoalEntryState::state`].
mod goal_progress {
    pub const WAITING: u8 = 0;
    pub const RUNNING: u8 = 1;
    pub const DONE: u8 = 2;
}

/// Fields of one action record of `MomChangeState` and of a `MomMotionSet` entry.
mod action_field {
    pub const TYPE: usize = 0;
    pub const SCOPE: usize = 1;
    pub const TAG: usize = 3;
    /// The motion id, or the end of the random range.
    pub const HIGHEST_MOTION: usize = 4;
    /// Start of the random range; negative without one.
    pub const LOWEST_MOTION: usize = 5;
}

/// Where an action looks for its nodes.
mod action_scope {
    pub const CHILDREN: i32 = 0;
    /// From the first child of the parent.
    pub const SIBLINGS: i32 = 1;
    pub const SCENE: i32 = 2;
    pub const THIS_NODE: i32 = 3;
    pub const PARENT: i32 = 4;
}

/// [`AnimationPlaceIndividualTrack::mode`]. Any other value rolls every frame.
mod place_individual_mode {
    pub const COPY_SERIAL: u32 = 0;
    pub const NODE_SEED: u32 = 1;
    pub const PARAMETER_SEED: u32 = 2;
    /// One roll of the generator, kept.
    pub const ONE_ROLL: u32 = 3;
}

/// [`AnimationPlaceFanTrack::axis`]: the plane of the arc.
mod fan_plane {
    pub const YZ: u32 = 0;
    pub const XZ: u32 = 1;
    pub const XY: u32 = 2;
}

/// `AnimationTurnCameraTrack::mode`.
mod turn_camera_mode {
    /// Local +Z onto the eye direction (`0x14ebb50`).
    pub const MINIMAL_ROTATION: u32 = 0;
    /// Basis from the camera's up vector (`0x14ec110`).
    pub const UP_BASIS: u32 = 1;
}

/// Blend of one material colour into another (`0x14cc210`).
mod material_operation {
    pub const REPLACE: u32 = 0;
    pub const ADD: u32 = 1;
    pub const SUBTRACT: u32 = 2;
    pub const AVERAGE: u32 = 3;
    pub const MULTIPLY: u32 = 4;
    pub const KEEP_BASE: u32 = 5;
    pub const REPLACE_ALPHA: u32 = 6;
    /// Red, green and blue; the alpha stays.
    pub const REPLACE_COLOR: u32 = 7;
}

/// [`AnimationMaterialKey::ease`] (`0x14c9290`). Any other value is linear.
mod material_ease_kind {
    pub const HOLD_PREVIOUS: u32 = 0;
    pub const SINE_OUT: u32 = 2;
    pub const SINE_IN: u32 = 3;
    pub const POWER: u32 = 4;
    pub const ROOT: u32 = 5;
    /// Does the same as `POWER`.
    pub const POWER_AGAIN: u32 = 6;
}

/// [`AnimationMaterialKey::source`].
mod material_source {
    /// Colour `a`.
    pub const FIXED: u32 = 0;
    pub const NODE_SEED: u32 = 1;
    pub const PARAMETER_SEED: u32 = 2;
    pub const RANDOM_PER_KEY: u32 = 3;
    pub const RANDOM_PER_PERIOD: u32 = 4;
    pub const SINE: u32 = 5;
    /// The material colour itself.
    pub const MATERIAL: u32 = 6;
}

/// [`AnimationMaterialTrack::mask`]: the channels written.
mod material_mask {
    pub const BLUE: u32 = 1;
    pub const GREEN: u32 = 2;
    pub const RED: u32 = 4;
    pub const ALPHA: u32 = 8;
    pub const ALL: u32 = 0xf;
}

/// [`AnimationMaterialTrack::target`].
mod material_target {
    pub const MATERIAL: u32 = 0;
    /// Also sets the screen colour.
    pub const MATERIAL_AND_SCREEN: u32 = 0xa;
}

/// [`AnimationMaterialInterlockedTrack::mode`].
mod interlocked_mode {
    pub const EYE_DISTANCE: u32 = 0;
    pub const VIEW_ANGLE: u32 = 1;
    pub const WORLD_X: u32 = 2;
    pub const WORLD_Z: u32 = 4;
    pub const FACING_ANGLE: u32 = 6;
    pub const NODE_DISTANCE: u32 = 7;
}

/// [`AnimationUvScrollTrack::mode`].
mod uv_scroll_mode {
    pub const SET: u32 = 0;
    /// Per step, or once per interval.
    pub const ADD: u32 = 1;
    pub const SINE: u32 = 2;
    pub const ADD_ONCE: u32 = 3;
    /// Not scaled by the step.
    pub const ADD_EVERY_UPDATE: u32 = 4;
}

/// [`AnimationUvSetTrack::mode`].
mod uv_set_mode {
    pub const SET: u32 = 0;
    pub const SCROLL: u32 = 1;
    pub const SINE: u32 = 2;
}

/// [`AnimationUvSetTrack::flags`].
mod uv_set_flag {
    pub const U1_IS_WIDTH: u32 = 1;
    pub const V1_IS_HEIGHT: u32 = 2;
    pub const ADD_TO_RECTANGLE: u32 = 4;
}

/// [`AnimationPatternTrack::layout`].
mod pattern_layout {
    pub const ROW_MAJOR: u32 = 0;
    pub const COLUMN_MAJOR: u32 = 1;
    pub const RECTANGLE_TABLE: u32 = 2;
}

/// [`AnimationPatternTrack::direction`]. The random direction (`2`) is not run.
mod pattern_direction {
    pub const FORWARD: u32 = 0;
    pub const BACKWARD: u32 = 1;
}

/// [`AnimationMotionSetTrack::target`]: the resource whose clock the Mom writes.
mod motion_set_target {
    /// `EscMotion` (`400`).
    pub const MOTION: u32 = 0;
    /// `EscMaterialMotion` (`402`).
    pub const MATERIAL_MOTION: u32 = 3;
}

/// [`AnimationMotionSetTrack::order`].
mod motion_set_order {
    pub const IN_TURN: u32 = 0;
    pub const RANDOM_EACH_TIME: u32 = 1;
    pub const ONE_RANDOM_ENTRY: u32 = 2;
}

/// [`AnimationMotionSetTrack::random`].
mod motion_set_random {
    pub const NODE_SEED: u32 = 0;
    pub const PARAMETER_SEED: u32 = 1;
    pub const GENERATOR: u32 = 2;
}

/// [`AnimationSendParameterKey::kind`].
mod send_parameter_key {
    pub const CONSTANT: u32 = 0;
    pub const LINEAR: u32 = 1;
    /// The kinds up to this one start from the last value sent; what this one itself does is not known.
    pub const LAST_CONTINUING: u32 = 2;
    pub const SINE: u32 = 3;
}

/// [`AnimationSendParameterTrack::order`]: the key after the current one. Negative values stay on the key.
mod send_parameter_order {
    pub const SEQUENTIAL: i32 = 0;
    /// In turn, but the first key is rolled.
    pub const SEQUENTIAL_FROM_RANDOM_KEY: i32 = 1;
    pub const RANDOM: i32 = 3;
}

/// [`AnimationSendParameterTrack::end_mode`]. Any other value stops.
mod send_parameter_end {
    pub const HOLD: u32 = 1;
    pub const RESTART: u32 = 2;
}

/// [`AnimationSendParameterTrack::clamp`].
mod send_parameter_clamp {
    pub const CLAMP: u32 = 1;
    pub const WRAP: u32 = 2;
}

/// [`AnimationSendParameterTrack::target`].
mod send_parameter_target {
    pub const FIRST_CHILD: u32 = 0;
    pub const THIS_NODE: u32 = 3;
    pub const PARENT: u32 = 4;
    pub const THIS_NODE_AND_FIRST_CHILD: u32 = 5;
}

/// [`DescriptorState::flags`] (`+0x10`).
mod descriptor_flag {
    /// Spawned once.
    pub const SPAWNED: u32 = 1;
    /// The spawn window closed before it opened.
    pub const CLOSED_BEFORE_OPEN: u32 = 2;
    /// Nothing after the first spawn is made. When the exe sets it is not known.
    pub const BLOCKS_LATER_SPAWNS: u32 = 4;
}

/// `AnimationMotion::flags`.
mod motion_flag {
    pub const RESETS_CLOCK: u32 = 1;
    pub const OVERWRITES_CARRY: u32 = 2;
}

/// `AnimationMotion::carry_mode`. Any other value keeps the whole matrix.
mod carry_mode {
    pub const DROP: u32 = 0;
    pub const TRANSLATION_ONLY: u32 = 1;
}

/// [`AnimationEssenceSetTrack::mode`].
mod essence_mode {
    pub const FIXED: u32 = 0;
    pub const COPY_SERIAL: u32 = 1;
    pub const NODE_CLOCK: u32 = 2;
}

/// The three Mom lists of a node, in update order.
mod track_list {
    pub const INITIAL: u8 = 0;
    pub const MOTION: u8 = 1;
    pub const POST: u8 = 2;
}

/// `0x19ec8a0`: the table read by the seeded random `0x12a8720`.
const SEED_TABLE: [u8; 256] = [
    6, 128, 80, 27, 174, 56, 0, 132, 28, 150, 163, 182, 148, 23, 60, 73,
    196, 53, 92, 160, 50, 91, 112, 185, 78, 238, 147, 33, 219, 223, 124, 133,
    10, 129, 119, 225, 218, 213, 215, 76, 2, 61, 105, 211, 9, 101, 239, 127,
    26, 116, 206, 170, 104, 79, 88, 86, 240, 237, 74, 151, 115, 4, 207, 44,
    146, 178, 126, 210, 35, 34, 172, 90, 183, 253, 252, 13, 103, 161, 110, 212,
    43, 192, 15, 248, 5, 135, 106, 169, 95, 46, 66, 49, 195, 177, 131, 190,
    140, 221, 227, 217, 68, 226, 173, 159, 154, 14, 77, 52, 38, 82, 245, 11,
    137, 62, 220, 166, 214, 45, 130, 156, 71, 93, 242, 58, 158, 254, 141, 100,
    83, 21, 222, 108, 55, 181, 153, 16, 228, 18, 96, 201, 187, 189, 134, 144,
    186, 57, 203, 29, 114, 123, 193, 37, 244, 122, 251, 109, 236, 30, 229, 8,
    117, 199, 145, 136, 209, 99, 247, 235, 22, 164, 20, 224, 138, 87, 249, 198,
    69, 118, 149, 155, 102, 188, 39, 75, 31, 143, 12, 165, 51, 42, 67, 184,
    7, 63, 113, 208, 204, 191, 233, 17, 205, 94, 3, 24, 142, 250, 36, 89,
    125, 41, 81, 255, 231, 241, 70, 64, 176, 84, 157, 167, 25, 139, 234, 65,
    59, 200, 1, 168, 120, 216, 48, 72, 243, 98, 54, 197, 111, 47, 179, 121,
    246, 162, 202, 175, 152, 40, 180, 19, 230, 107, 85, 171, 194, 97, 232, 32,
];

fn multiply(a: &Matrix4, b: &Matrix4) -> Matrix4 {
    let mut r = [[0.0_f32; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + a[i][3] * b[3][j];
        }
    }
    r
}

fn translation(v: [f32; 3]) -> Matrix4 {
    let mut m = IDENTITY;
    m[0][3] = v[0];
    m[1][3] = v[1];
    m[2][3] = v[2];
    m
}

fn translation_only(m: &Matrix4) -> Matrix4 {
    translation([m[0][3], m[1][3], m[2][3]])
}

/// The `|v|²` test the camera Moms use before normalising: only when it is neither near 0 nor near 1.
fn normalize_condition(v: [f32; 3]) -> [f32; 3] {
    let l2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if EPSILON > l2 || EPSILON > (l2 - 1.0).abs() {
        return v;
    }
    let l = l2.sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `0x12b16e0` on the linear part (zero matrix when `|determinant| < EPSILON`), applied to `d`.
fn inverse_linear_apply(m: &Matrix4, d: [f32; 3]) -> [f32; 3] {
    let a = |r: usize, c: usize| m[r][c];
    let c00 = a(1, 1) * a(2, 2) - a(1, 2) * a(2, 1);
    let c01 = a(1, 2) * a(2, 0) - a(1, 0) * a(2, 2);
    let c02 = a(1, 0) * a(2, 1) - a(1, 1) * a(2, 0);
    let determinant = a(0, 0) * c00 + a(0, 1) * c01 + a(0, 2) * c02;
    if determinant.abs() < EPSILON {
        return [0.0; 3];
    }
    let inverse = [
        [c00, a(0, 2) * a(2, 1) - a(0, 1) * a(2, 2), a(0, 1) * a(1, 2) - a(0, 2) * a(1, 1)],
        [c01, a(0, 0) * a(2, 2) - a(0, 2) * a(2, 0), a(0, 2) * a(1, 0) - a(0, 0) * a(1, 2)],
        [c02, a(0, 1) * a(2, 0) - a(0, 0) * a(2, 1), a(0, 0) * a(1, 1) - a(0, 1) * a(1, 0)],
    ];
    std::array::from_fn(|r| (inverse[r][0] * d[0] + inverse[r][1] * d[1] + inverse[r][2] * d[2]) / determinant)
}

/// `0x14eacc0` with `a = +Z`: the quaternion rotation taking `+Z` onto `b`, or `None` when
/// `sqrt(2·dot + 2) < 0.01` (opposite directions).
fn rotation_from_z(b: [f32; 3]) -> Option<Matrix4> {
    let s = (2.0 * b[2] + 2.0).sqrt();
    if s < OPPOSITE_DIRECTION_LIMIT || s.is_nan() {
        return None;
    }
    let (x, y, z, w) = (-b[1] / s, b[0] / s, 0.0_f32, s * 0.5);
    Some([
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w), 0.0],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w), 0.0],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y), 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ])
}

/// The world-space Mom of `world_operation` on the node's world matrix before it (parent × [`WorldOperation::pre`]);
/// returns the world matrix the Moms after it build on (the caller multiplies [`WorldOperation::post`]),
/// or `None` for a camera turn without a camera.
#[must_use]
///
/// `coordinate` is the matrix a `MomMultiCoordinate` copies in (the other node's world times
/// its bone, see [`WorldOperationKind::Coordinate`]); without one the node keeps `world`.
pub fn apply_world_operation(world: &Matrix4, world_operation: &WorldOperation, eye: Option<[f32; 3]>, coordinate: Option<Matrix4>) -> Option<Matrix4> {
    match world_operation.kind {
        WorldOperationKind::Turn { mode, distance } => eye.map(|e| turn_camera(world, mode, distance, e, [0.0, 1.0, 0.0])),
        WorldOperationKind::Erase(e) => Some(matrix_erase(world, e).0),
        WorldOperationKind::Erase2(e) => Some(matrix_erase2(world, e)),
        WorldOperationKind::Coordinate { translation_only: t, .. } => {
            let m = coordinate.unwrap_or(*world);
            Some(if t { translation_only(&m) } else { m })
        }
    }
}

/// General 4×4 inverse (`0x43cd85`); a singular matrix gives identity.
fn inverse(m: &Matrix4) -> Matrix4 {
    let a: [f32; 16] = std::array::from_fn(|i| m[i / 4][i % 4]);
    let mut inverse = [0.0_f32; 16];
    inverse[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15] + a[9] * a[7] * a[14] + a[13] * a[6] * a[11] - a[13] * a[7] * a[10];
    inverse[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15] - a[8] * a[7] * a[14] - a[12] * a[6] * a[11] + a[12] * a[7] * a[10];
    inverse[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15] + a[8] * a[7] * a[13] + a[12] * a[5] * a[11] - a[12] * a[7] * a[9];
    inverse[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14] - a[8] * a[6] * a[13] - a[12] * a[5] * a[10] + a[12] * a[6] * a[9];
    inverse[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15] - a[9] * a[3] * a[14] - a[13] * a[2] * a[11] + a[13] * a[3] * a[10];
    inverse[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15] + a[8] * a[3] * a[14] + a[12] * a[2] * a[11] - a[12] * a[3] * a[10];
    inverse[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15] - a[8] * a[3] * a[13] - a[12] * a[1] * a[11] + a[12] * a[3] * a[9];
    inverse[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14] + a[8] * a[2] * a[13] + a[12] * a[1] * a[10] - a[12] * a[2] * a[9];
    inverse[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15] + a[5] * a[3] * a[14] + a[13] * a[2] * a[7] - a[13] * a[3] * a[6];
    inverse[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15] - a[4] * a[3] * a[14] - a[12] * a[2] * a[7] + a[12] * a[3] * a[6];
    inverse[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15] + a[4] * a[3] * a[13] + a[12] * a[1] * a[7] - a[12] * a[3] * a[5];
    inverse[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14] - a[4] * a[2] * a[13] - a[12] * a[1] * a[6] + a[12] * a[2] * a[5];
    inverse[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11] - a[5] * a[3] * a[10] - a[9] * a[2] * a[7] + a[9] * a[3] * a[6];
    inverse[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11] + a[4] * a[3] * a[10] + a[8] * a[2] * a[7] - a[8] * a[3] * a[6];
    inverse[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11] - a[4] * a[3] * a[9] - a[8] * a[1] * a[7] + a[8] * a[3] * a[5];
    inverse[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10] + a[4] * a[2] * a[9] + a[8] * a[1] * a[6] - a[8] * a[2] * a[5];
    let determinant = a[0] * inverse[0] + a[1] * inverse[4] + a[2] * inverse[8] + a[3] * inverse[12];
    if determinant == 0.0 {
        return IDENTITY;
    }
    std::array::from_fn(|r| std::array::from_fn(|c| inverse[r * 4 + c] / determinant))
}

/// Rotation quaternion `[x, y, z, w]` of the normalized linear part `f`, as `0x1324560` builds
/// it (trace first, else the largest diagonal).
fn quaternion_of(f: &Matrix4) -> [f32; 4] {
    let (f0, f1, f2, f4, f5, f6, f8, f9, f10) = (f[0][0], f[0][1], f[0][2], f[1][0], f[1][1], f[1][2], f[2][0], f[2][1], f[2][2]);
    let trace = f0 + f5 + f10;
    let q = if trace >= 0.0 {
        let s = (trace + 1.0).sqrt();
        let k = -0.5 / s;
        [(f6 - f9) * k, (f8 - f2) * k, (f1 - f4) * k, s * 0.5]
    } else {
        let mut i = 0;
        if f5 > f0 {
            i = 1;
        }
        if f10 > [f0, f5][i] {
            i = 2;
        }
        match i {
            0 => {
                let s = (f0 - f5 - f10 + 1.0).sqrt();
                let k = 0.5 / s;
                [s * 0.5, (f4 + f1) * k, (f8 + f2) * k, -(f6 - f9) * k]
            }
            1 => {
                let s = (f5 - f0 - f10 + 1.0).sqrt();
                let k = 0.5 / s;
                [(f4 + f1) * k, s * 0.5, (f9 + f6) * k, -(f8 - f2) * k]
            }
            _ => {
                let s = (f10 - (f0 + f5) + 1.0).sqrt();
                let k = 0.5 / s;
                [(f8 + f2) * k, (f9 + f6) * k, s * 0.5, -(f1 - f4) * k]
            }
        }
    };
    let n = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if n > f32::EPSILON { q.map(|v| v / n) } else { q }
}

/// `MME2` (`0x1324560`) on `target`: rotation rebuilt from its quaternion (or identity),
/// translation per axis (or `0`), column scale per axis (or `1`).
fn matrix_erase2(target: &Matrix4, e: AnimationMatrixErase2Track) -> Matrix4 {
    let mut f = *target;
    let t = [f[0][3], f[1][3], f[2][3]];
    for r in f.iter_mut().take(3) {
        r[3] = 0.0;
    }
    let l: [f32; 3] = std::array::from_fn(|c| (f[0][c] * f[0][c] + f[1][c] * f[1][c] + f[2][c] * f[2][c]).sqrt());
    if l.iter().all(|&v| v > f32::EPSILON) {
        for r in f.iter_mut().take(3) {
            for (v, length) in r.iter_mut().zip(l) {
                *v /= length;
            }
        }
    }
    let mut out = IDENTITY;
    if !e.rotation {
        let [x, y, z, w] = quaternion_of(&f);
        out[0] = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (z * x + w * y), 0.0];
        out[1] = [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x), 0.0];
        out[2] = [2.0 * (z * x - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y), 0.0];
    }
    for (k, r) in out.iter_mut().take(3).enumerate() {
        r[3] = if e.translation[k] { 0.0 } else { t[k] };
        for (c, v) in r.iter_mut().take(3).enumerate() {
            *v *= if e.scale[c] { 1.0 } else { l[c] };
        }
    }
    out
}

/// `MomMatrixErase` (`0x14e3ef0`) on `target`: the new target and the Mom output. Erasing the
/// rotation moves the linear part into the output and leaves identity with the translation;
/// erasing axes zeroes them and outputs the change as a translation.
fn matrix_erase(target: &Matrix4, e: AnimationMatrixEraseTrack) -> (Matrix4, Matrix4) {
    let mut t = *target;
    let mut accumulated = IDENTITY;
    if e.rotation {
        for ((target_row, ar), id) in t.iter_mut().zip(accumulated.iter_mut()).zip(IDENTITY) {
            ar[..3].copy_from_slice(&target_row[..3]);
            target_row[..3].copy_from_slice(&id[..3]);
        }
        t[3][3] = 1.0;
    }
    if e.axes.contains(&true) {
        for (k, &on) in e.axes.iter().enumerate() {
            let old = t[k][3];
            let new = if on { 0.0 } else { old };
            t[k][3] = new;
            accumulated[k][3] = new - old;
        }
        t[3][3] = 1.0;
        accumulated[3][3] = 1.0;
    }
    (t, accumulated)
}

/// `MomPlaceLinear` (`0x14f1710`) offset for copy `index` of `count` (`0x17dba70` = 0.5).
fn place_linear_offset(p: &AnimationPlaceLinearTrack, count: u32, index: u32) -> [f32; 3] {
    if count <= 1 {
        // The exe's f32 sum times 0.5, not `f32::midpoint` (which rounds once in f64).
        #[expect(clippy::manual_midpoint, reason = "exe f32 operation order")]
        return std::array::from_fn(|k| (p.to[k] + p.from[k]) * 0.5);
    }
    let f = index as f32 / (count - 1) as f32;
    let g = 1.0 - f;
    std::array::from_fn(|k| p.from[k] * g + p.to[k] * f)
}

/// `MomPlaceFanShaped` (`0x14f1bf0`) arc angle of copy `k` of `count` (`+0xe0`/`+0xdc`), in
/// 16-bit units: copies share the arc from `start` to `end`, or a full turn when the two match.
fn place_fan_angle(p: &AnimationPlaceFanTrack, count: u32, k: u32) -> i32 {
    if count <= 1 {
        return 0;
    }
    let (divisor, span) = if EPSILON > (p.end - p.start).abs() { (count as f32, 360.0) } else { ((count - 1) as f32, p.end - p.start) };
    let mut a = (1.0 / divisor) * (k as f32 * span) + p.start;
    if a > 360.0 {
        a -= ((a as i32) / 360) as f32 * 360.0;
    }
    (a * DEGREES_TO_ANGLE) as i32
}

/// `MomPlaceIndividual` (`0x12c5f20`) local matrix of one entry, built in place from identity:
/// translation, then Z, Y and X (each skipped at angle index `0`, the angle reduced like
/// [`place_fan_angle`]), then the scale (column form `T·Rz·Ry·Rx·S`).
fn place_individual_local(e: &AnimationPlaceEntry) -> Matrix4 {
    let index = |mut a: f32| {
        if a > 360.0 {
            a -= ((a as i32) / 360) as f32 * 360.0;
        }
        (a * DEGREES_TO_ANGLE) as i32
    };
    let mut m = translation(e.position);
    for axis in [2, 1, 0] {
        m = multiply(&m, &axis_rotation(axis, index(e.rotation[axis as usize])));
    }
    multiply(&m, &scale(e.scale))
}

/// `0x12c5f20`'s entry pick: mode `0` the copy serial (`+0xe4`), `1`/`2` the seed-table byte of
/// seed 0/1 mod the count, otherwise `randint(n - 1)`; then wrapped below the count.
fn place_individual_index(t: &AnimationPlaceIndividualTrack, serial: u32, seeds: [i32; 2], random: &mut ExeRandom) -> usize {
    let n = t.entries.len() as i32;
    let mut i = match t.mode {
        place_individual_mode::COPY_SERIAL => serial as i32,
        place_individual_mode::NODE_SEED => i32::from(SEED_TABLE[(seeds[0] & SEED_TABLE_INDEX_MASK) as usize]) % n,
        place_individual_mode::PARAMETER_SEED => i32::from(SEED_TABLE[(seeds[1] & SEED_TABLE_INDEX_MASK) as usize]) % n,
        _ => random.randint(n - 1),
    };
    while i >= n && n > 0 {
        i -= n;
    }
    i.max(0) as usize
}

/// The world a `MomCoordinate` node's reset starts from, given its target's world: the whole
/// world, or on a translation-only find frame identity plus the target's translation. `root` maps
/// exe world space into the caller's (the exe's identity world).
#[must_use]
pub fn coordinate_parent_world(root: &Matrix4, target: &Matrix4, translation: bool) -> Matrix4 {
    if translation { multiply(root, &translation_only(&multiply(&inverse(root), target))) } else { *target }
}

/// `cvttss2si`: truncation, `0x8000_0000` when out of range or NaN.
fn truncate_to_i32(v: f32) -> i32 {
    if v.is_finite() && v > BELOW_I32_RANGE && v < ABOVE_I32_RANGE { v as i32 } else { i32::MIN }
}

/// A texture swap `MomModelTexChange` (`6002003`) made on a node's model: every material
/// layer whose original texture file name (stevia `Image._fileName`) equals `name` byte for
/// byte now draws resource `res` (`0x6f35c0`). The model keeps it after the Mom stops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureSwap {
    pub name: String,
    pub texture_index: usize,
}

/// The `300` list a `MomModelTexChange` ctor picks (`0x12ad5b0(0x12c)`): the preferred node
/// resource when it is a `300` one, else the first `300`. `None`: flag `0x2`, never runs.
fn texture_change_list(node: &super::afnc::AfncNode, resource_preference: i32) -> Option<&[Option<usize>]> {
    let l = &node.texture_lists;
    let hit = (resource_preference >= 0).then(|| l.iter().find(|(p, _)| *p == resource_preference as usize)).flatten();
    hit.or_else(|| l.first()).map(|(_, v)| &v[..])
}

/// The `300` resource `0x12ad5b0(0x12c)` finds: the preferred modifier when it is a `300`
/// one, else the first `300`; as an index into [`AfncNode::texture_lists`].
fn texture_slot(node: &super::afnc::AfncNode, resource_preference: i32) -> Option<usize> {
    let l = &node.texture_lists;
    let hit = (resource_preference >= 0).then(|| l.iter().position(|(p, _)| *p == resource_preference as usize)).flatten();
    hit.or_else(|| (!l.is_empty()).then_some(0))
}

/// `EscTexture` vfunc `+0xc` (`0x12c1920`): entries in texture resource `slot`'s list.
fn texture_list_length(node: &super::afnc::AfncNode, slot: usize) -> u32 {
    node.texture_lists.get(slot).map_or(0, |(_, l)| l.len() as u32)
}

/// `0x14b3ff0`: one texture when the extension binds a special source, else the list length.
fn texture_count_reported(node: &super::afnc::AfncNode, slot: usize) -> i32 {
    if node.texture_source.get(slot).is_some_and(|&s| s != 0) { 1 } else { texture_list_length(node, slot) as i32 }
}

/// The resource an `EscTexture` binds (`0x14b3fc0` with index `-1`): its list entry at the
/// current index (`+0x18`, `0` until a Mom sets it), or `fallback` without a Mom state.
#[must_use]
pub fn bound_texture(node: &super::afnc::AfncNode, uv: Option<&AnimationUv>, slot: usize, fallback: Option<usize>) -> Option<usize> {
    let Some(u) = uv else { return fallback };
    let i = u.result.get(slot).and_then(|r| r.texture).unwrap_or(0);
    // Index 0 is the entry the spec already resolved (possibly baked with its material).
    if i == 0 { return fallback }
    match node.texture_lists.get(slot) {
        Some((_, l)) => usize::try_from(i).ok().and_then(|i| l.get(i).copied()).flatten(),
        None => fallback,
    }
}

/// `MomEssenceSet` mode 1 (`0x14f5cc0`): copy serial `serial` over `per` copies per entry,
/// wrapped by the list's `count` entries once past it; the serial itself when any is 0.
fn essence_serial_index(serial: i32, per: i32, count: u32) -> i32 {
    if serial == 0 || per == 0 || count == 0 {
        return serial;
    }
    let u = serial.wrapping_div(per) as u32;
    if count < u {
        let span = (count as i32).wrapping_mul(per);
        serial.wrapping_sub(span.wrapping_mul((serial as u32 / span as u32) as i32)).wrapping_div(per)
    } else {
        u as i32
    }
}

/// `0x1325b50` / `0x13258e0` range: `end < 0` only `start`, else the ordered pair.
fn texture_change_range(t: &AnimationModelTextureChangeTrack) -> (i32, i32) {
    if t.end < 0 { (t.start, t.start) } else { (t.start.min(t.end), t.start.max(t.end)) }
}

/// `0x1325b50`: the list entry at node motion clock `clock` (clock `+0x14`) with ctor
/// offset `offset`: `frame = (offset·speed + clock) / max(speed, 1e-4)` truncated, then
/// `low + frame % count` when looping, else `low + min(high - low, frame)`.
fn texture_change_index(t: &AnimationModelTextureChangeTrack, offset: i32, clock: f32) -> i32 {
    let (low, high) = texture_change_range(t);
    let span = high.wrapping_sub(low);
    let divisor = if t.speed > MINIMUM_TEXTURE_CHANGE_SPEED { t.speed } else { MINIMUM_TEXTURE_CHANGE_SPEED };
    let frame = truncate_to_i32((offset as f32 * t.speed + clock) / divisor);
    if t.looped {
        let count = span.wrapping_add(1);
        if count == 0 { low } else { low.wrapping_add(frame.wrapping_rem(count)) }
    } else {
        low.wrapping_add(span.min(frame))
    }
}

/// One `MomModelTexChange` update on an `SglBasicModel` (class `0x5b9169`, node type
/// `6001001` with a model): the swap it makes, or `None` (no layer change). The material
/// slot form (`P+0x00 >= 0`, vfunc `0xa0`) is not modelled; no retail track uses it.
fn texture_change_swap(node: &super::afnc::AfncNode, t: &AnimationModelTextureChangeTrack, offset: i32, clock: f32) -> Option<TextureSwap> {
    if node.node_type != node_type::SGL_BASIC_MODEL || !matches!(node.kind, AfncNodeKind::Model(_)) || t.slot >= 0 {
        return None;
    }
    let list = texture_change_list(node, t.resource_preference)?;
    let i = texture_change_index(t, offset, clock);
    let texture_index = (*list.get(usize::try_from(i).ok()?)?)?;
    Some(TextureSwap { name: t.name.clone(), texture_index })
}

fn apply_texture_swap(swaps: &mut Vec<TextureSwap>, s: TextureSwap) {
    match swaps.iter_mut().find(|o| o.name == s.name) {
        Some(o) => o.texture_index = s.texture_index,
        None => swaps.push(s),
    }
}

/// Stateless `MomModelTexChange` for nodes outside the simulator: the swaps after
/// `motion_clock` frames of the first motion, without the random start offset.
#[must_use]
pub fn model_texture_swaps(node: &super::afnc::AfncNode, motion_clock: f32) -> Vec<TextureSwap> {
    let first = node.animation.motions.first().map_or(&[][..], |m| &m.tracks[..]);
    let mut out = Vec::new();
    for t in node.animation.initial.iter().chain(first).chain(&node.animation.post) {
        if let AnimationTrack::ModelTextureChange(t) = t
            && let Some(s) = texture_change_swap(node, t, 0, motion_clock)
        {
            apply_texture_swap(&mut out, s);
        }
    }
    out
}

/// Stateless `MomPlaceIndividual` (`202`) for nodes outside the simulator: the entry copy
/// `serial` draws. The random modes need the simulator's seeds and take entry `0` (no retail
/// track uses them).
#[must_use]
pub fn place_individual_matrix(node: &super::afnc::AfncNode, serial: u32) -> Option<Matrix4> {
    let first = node.animation.motions.first().map_or(&[][..], |m| &m.tracks[..]);
    let t = node.animation.initial.iter().chain(first).chain(&node.animation.post).find_map(|t| match t {
        AnimationTrack::PlaceIndividual(p) if !p.entries.is_empty() => Some(p),
        _ => None,
    })?;
    let i = if t.mode == place_individual_mode::COPY_SERIAL { serial as usize % t.entries.len() } else { 0 };
    Some(place_individual_local(&t.entries[i]))
}

/// `0x14f1bf0`'s local matrix for copy `k` of `count`. Place mode steps `radius` along the arc
/// (`sin16·r`, `cos16·r` on the axis plane); turn mode rotates about the axis by the arc angle,
/// then steps `radius` along local X (axis `2`) or Z (axes `0`/`1`).
fn place_fan_local(p: &AnimationPlaceFanTrack, count: u32, k: u32) -> Matrix4 {
    let angle = place_fan_angle(p, count, k);
    let r = p.radius;
    if p.rotate == TRANSLATE_ONLY {
        let (s, c) = (sin16(angle) * r, cos16(angle) * r);
        return translation(match p.axis {
            fan_plane::YZ => [0.0, s, c],
            fan_plane::XZ => [s, 0.0, c],
            fan_plane::XY => [c, s, 0.0],
            _ => [0.0; 3],
        });
    }
    let (rotation, step) = match p.axis {
        fan_plane::YZ => (axis_rotation(0, angle), [0.0, 0.0, r]),
        fan_plane::XZ => (axis_rotation(1, angle), [0.0, 0.0, r]),
        fan_plane::XY => (axis_rotation(2, angle), [r, 0.0, 0.0]),
        _ => return IDENTITY,
    };
    multiply(&rotation, &translation(step))
}

/// One axis of [`rotation`] (`0` X, `1` Y, `2` Z) by a 16-bit angle; identity at `0`.
fn axis_rotation(axis: u32, angle: i32) -> Matrix4 {
    let mut m = IDENTITY;
    if angle == 0 {
        return m;
    }
    let (s, c) = (sin16(angle), cos16(angle));
    for row in &mut m {
        match axis {
            2 => {
                let (a, b) = (row[0], row[1]);
                row[0] = c * a + s * b;
                row[1] = c * b - s * a;
            }
            1 => {
                let (a, b) = (row[0], row[2]);
                row[0] = c * a - s * b;
                row[2] = s * a + c * b;
            }
            _ => {
                let (a, b) = (row[1], row[2]);
                row[1] = c * a + s * b;
                row[2] = c * b - s * a;
            }
        }
    }
    m
}

/// `MomTurnCamera` (`0x14eab40`) on a node whose world matrix before the Mom is `world`, for
/// camera `eye` and `up`.
#[must_use]
pub fn turn_camera(world: &Matrix4, mode: u32, distance: f32, eye: [f32; 3], up: [f32; 3]) -> Matrix4 {
    let t = [world[0][3], world[1][3], world[2][3]];
    let d = [eye[0] - t[0], eye[1] - t[1], eye[2] - t[2]];
    let mut out = match mode {
        // `0x14ebb50`: minimal rotation of local +Z onto the eye direction in node space; the
        // opposite case is identity turned by angle `0x8000` about Y.
        turn_camera_mode::MINIMAL_ROTATION => {
            let v = normalize_condition(inverse_linear_apply(world, d));
            let r = rotation_from_z(v).unwrap_or([[-1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
            multiply(world, &r)
        }
        // `0x14ec110`: basis `[normalize(up × D), up, D]` at the old translation; rotation and
        // scale are replaced, `up` is not re-orthogonalised.
        turn_camera_mode::UP_BASIS => {
            let dn = normalize_condition(d);
            let r = normalize_condition(cross(up, dn));
            let mut m = *world;
            for i in 0..3 {
                m[i][0] = r[i];
                m[i][1] = up[i];
                m[i][2] = dn[i];
            }
            m[3][3] = 1.0;
            m
        }
        _ => return *world,
    };
    if distance.abs() > EPSILON {
        let dn = normalize_condition(d);
        for i in 0..3 {
            out[i][3] = t[i] + dn[i] * distance;
        }
        out[3][3] = 1.0;
    }
    out
}

/// Angle as the exe prepares it in `0x14dc6d0`: `fmodf` by 360 (written back), wrap, 16-bit units.
fn angle_index(a: &mut f32) -> i32 {
    let mut v = *a % 360.0;
    *a = v;
    if v > 360.0 {
        v -= (v / 360.0).trunc() * 360.0;
    }
    (v * DEGREES_TO_ANGLE) as i32
}

/// `0x14dc6d0`: Z, then Y, then X, each skipped at angle index 0 (column form `Rz·Ry·Rx`).
fn rotation(angles: &mut [f32; 4]) -> Matrix4 {
    let index = angle_index(&mut angles[0]);
    let iy = angle_index(&mut angles[1]);
    let iz = angle_index(&mut angles[2]);
    let mut m = IDENTITY;
    if iz != 0 {
        let (s, c) = (sin16(iz), cos16(iz));
        for row in &mut m {
            let (a, b) = (row[0], row[1]);
            row[0] = c * a + s * b;
            row[1] = c * b - s * a;
        }
    }
    if iy != 0 {
        let (s, c) = (sin16(iy), cos16(iy));
        for row in &mut m {
            let (a, b) = (row[0], row[2]);
            row[0] = c * a - s * b;
            row[2] = s * a + c * b;
        }
    }
    if index != 0 {
        let (s, c) = (sin16(index), cos16(index));
        for row in &mut m {
            let (a, b) = (row[1], row[2]);
            row[1] = c * a + s * b;
            row[2] = c * b - s * a;
        }
    }
    m
}

fn scale(v: [f32; 3]) -> Matrix4 {
    let mut m = IDENTITY;
    m[0][0] = v[0];
    m[1][1] = v[1];
    m[2][2] = v[2];
    m
}

/// Wraps a degree value the way the sine helpers do (`> 360` minus whole turns).
fn wrap_degrees(v: f32) -> f32 {
    if v > 360.0 { v - (v / 360.0).trunc() * 360.0 } else { v }
}

fn table_t(seed: i32) -> f32 {
    f32::from(SEED_TABLE[(seed & SEED_TABLE_INDEX_MASK) as usize]) * INVERSE_255
}

/// `0x14dd5f0`: random vector between `range[0]` and `range[1]`.
fn random_vector(c: &AnimationMatrixChannel, range: &[[f32; 4]; 2], seed: i32, first: bool, random: &mut ExeRandom) -> [f32; 4] {
    let (low, high) = (range[0], range[1]);
    if !(matrix_mode::RANDOM_SET..=matrix_mode::RANDOM_SINE).contains(&c.mode) {
        return [low[0], low[1], low[2], 1.0];
    }
    let base = if first { seed } else { seed.wrapping_add(matrix_seed_offset::SECOND_RANGE) };
    let mut out = [0.0, 0.0, 0.0, 1.0];
    if c.uniform {
        let t = if c.random_mode <= matrix_random_mode::PARAMETER_SEED { table_t(base) } else { random.range(0.0, 1.0) };
        for i in 0..3 {
            out[i] = low[i] + t * (high[i] - low[i]);
        }
    } else {
        for i in 0..3 {
            out[i] = if c.random_mode <= matrix_random_mode::PARAMETER_SEED {
                low[i] + table_t(base.wrapping_add(i as i32)) * (high[i] - low[i])
            } else {
                random.range(low[i], high[i])
            };
        }
    }
    out
}

/// `0x14dd4d0`: random scalar between `range[0]` and `range[1]`.
fn random_scalar(c: &AnimationMatrixChannel, range: [f32; 2], seed: i32, random: &mut ExeRandom) -> f32 {
    if !(matrix_mode::RANDOM_SET..=matrix_mode::RANDOM_SINE).contains(&c.mode) {
        return range[0];
    }
    if c.random_mode <= matrix_random_mode::PARAMETER_SEED { range[0] + table_t(seed) * (range[1] - range[0]) } else { random.range(range[0], range[1]) }
}

#[derive(Debug, Clone)]
struct ChannelState {
    s: [f32; 4],
    s10: [f32; 4],
    s20: [f32; 4],
    s30: f32,
    s34: f32,
}

#[derive(Debug, Clone)]
struct MatrixState {
    channels: Vec<ChannelState>,
    elapsed: f32,
}

fn channel_seed(c: &AnimationMatrixChannel, seeds: [i32; 2], ch: usize) -> i32 {
    // `0x12c2080` (file index + copy index `+0xe0`) or `0x12c20a0` (file index + int(`+0xd4`)),
    // see [`CopyArguments::seeds`].
    let base = match c.random_mode {
        matrix_random_mode::NODE_SEED => seeds[0],
        matrix_random_mode::PARAMETER_SEED => seeds[1],
        _ => 0,
    };
    base.wrapping_add(ch as i32)
}

fn roll_channel(c: &AnimationMatrixChannel, channel_state: &mut ChannelState, seed: i32, random: &mut ExeRandom) {
    match c.mode {
        matrix_mode::SET | matrix_mode::LINEAR | matrix_mode::RANDOM_SET | matrix_mode::RANDOM_VELOCITY => channel_state.s10 = random_vector(c, &c.a, seed, true, random),
        matrix_mode::ACCELERATION | matrix_mode::RANDOM_ACCELERATION => {
            channel_state.s10 = random_vector(c, &c.a, seed, true, random);
            channel_state.s20 = random_vector(c, &c.b, seed, false, random);
        }
        matrix_mode::SINE | matrix_mode::RANDOM_SINE => {
            channel_state.s10 = random_vector(c, &c.a, seed, true, random);
            channel_state.s20 = random_vector(c, &c.b, seed, false, random);
            channel_state.s30 = 360.0 / random_scalar(c, c.period, seed.wrapping_add(matrix_seed_offset::PERIOD), random).max(EPSILON);
            channel_state.s34 = random_scalar(c, c.phase, seed.wrapping_add(matrix_seed_offset::PHASE), random);
        }
        _ => {}
    }
}

impl MatrixState {
    fn new(track: &AnimationMatrixTrack, seeds: [i32; 2], random: &mut ExeRandom) -> Self {
        let channels = track
            .channels
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let mut channel_state = ChannelState { s: [0.0, 0.0, 0.0, 1.0], s10: [0.0; 4], s20: [0.0; 4], s30: 0.0, s34: 0.0 };
                roll_channel(c, &mut channel_state, channel_seed(c, seeds, i), random);
                channel_state
            })
            .collect();
        Self { channels, elapsed: 0.0 }
    }

    /// `0x14dbc00`. Returns true when the target is the node matrix (`*arg3 = 1`).
    fn update(&mut self, track: &AnimationMatrixTrack, seeds: [i32; 2], step: f32, random: &mut ExeRandom, targets: &mut Targets, accumulated: &mut Matrix4) -> bool {
        let e = self.elapsed;
        for (i, (c, channel_state)) in track.channels.iter().zip(&mut self.channels).enumerate() {
            if c.start > e {
                continue;
            }
            let past = c.end >= 0.0 && e > c.end;
            if past && !c.hold {
                continue;
            }
            if !past {
                let reroll = c.random_mode == matrix_random_mode::EVERY_FRAME;
                match c.mode {
                    matrix_mode::SET | matrix_mode::RANDOM_SET => {
                        if reroll && c.mode == matrix_mode::RANDOM_SET {
                            roll_channel(c, channel_state, channel_seed(c, seeds, i), random);
                        }
                        channel_state.s = channel_state.s10;
                    }
                    matrix_mode::LINEAR => {
                        let t = e - c.start;
                        channel_state.s = [channel_state.s10[0] * t, channel_state.s10[1] * t, channel_state.s10[2] * t, 1.0];
                    }
                    matrix_mode::RANDOM_VELOCITY => {
                        for k in 0..3 {
                            channel_state.s[k] += channel_state.s10[k] * step;
                        }
                    }
                    matrix_mode::ACCELERATION | matrix_mode::RANDOM_ACCELERATION => {
                        if reroll && c.mode == matrix_mode::RANDOM_ACCELERATION {
                            roll_channel(c, channel_state, channel_seed(c, seeds, i), random);
                        }
                        let q = 0.5 * ((e + step) * (e + step) - e * e);
                        for k in 0..3 {
                            channel_state.s[k] += channel_state.s10[k] * step + channel_state.s20[k] * q;
                        }
                    }
                    matrix_mode::SINE | matrix_mode::RANDOM_SINE => {
                        if reroll && c.mode == matrix_mode::RANDOM_SINE {
                            roll_channel(c, channel_state, channel_seed(c, seeds, i), random);
                        }
                        let ph = wrap_degrees(channel_state.s30 * e + channel_state.s34);
                        let s = sin16((ph * DEGREES_TO_ANGLE) as i32);
                        for ((v, a), b) in channel_state.s.iter_mut().zip(channel_state.s10).zip(channel_state.s20).take(3) {
                            #[expect(clippy::manual_midpoint, reason = "exe f32 operation order")]
                            let mid = (a + b) * 0.5;
                            *v = mid + (a - b) * 0.5 * s;
                        }
                    }
                    _ => {}
                }
            }
            let target = targets.pick(track.target);
            let out = match c.kind {
                matrix_kind::TRANSLATE => {
                    let out = translation([channel_state.s[0], channel_state.s[1], channel_state.s[2]]);
                    match c.sub {
                        // `0x14dd030` sub 1: absolute translation on both matrices.
                        translate_mode::ABSOLUTE => {
                            for (row, v) in target.iter_mut().zip(channel_state.s).take(3) {
                                row[3] = v;
                            }
                        }
                        // Sub 2: add to the target translation; the output takes the result.
                        translate_mode::ADD => {
                            for (row, v) in target.iter_mut().zip(channel_state.s).take(3) {
                                row[3] += v;
                            }
                            let t = translation([target[0][3], target[1][3], target[2][3]]);
                            *accumulated = multiply(accumulated, &t);
                            continue;
                        }
                        _ => *target = multiply(target, &out),
                    }
                    out
                }
                matrix_kind::ROTATE => {
                    let out = rotation(&mut channel_state.s);
                    *target = multiply(target, &out);
                    out
                }
                matrix_kind::SCALE => {
                    let add = if matches!(c.mode, matrix_mode::LINEAR | matrix_mode::ACCELERATION | matrix_mode::RANDOM_VELOCITY | matrix_mode::RANDOM_ACCELERATION) { 1.0 } else { 0.0 };
                    let out = scale([channel_state.s[0] + add, channel_state.s[1] + add, channel_state.s[2] + add]);
                    *target = multiply(target, &out);
                    out
                }
                _ => continue,
            };
            *accumulated = multiply(accumulated, &out);
        }
        self.elapsed += step;
        track.target == matrix_target::NODE
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct GoalEntryState {
    goal: [f32; 4],
    duration: f32,
    elapsed: f32,
    state: u8,
}

#[derive(Debug, Clone)]
struct GoalState {
    entries: Vec<GoalEntryState>,
    base: Matrix4,
    time: f32,
    loops: i32,
    finished: bool,
    inited: bool,
}

fn goal_ease(easing: u32, u: f32, exponent: f32) -> f32 {
    match easing {
        goal_easing::SINE_OUT => sin16((wrap_degrees(90.0 * u) * DEGREES_TO_ANGLE) as i32),
        goal_easing::SINE_IN => 1.0 + sin16((wrap_degrees(90.0 * u + SINE_IN_PHASE) * DEGREES_TO_ANGLE) as i32),
        goal_easing::POWER => u.powf(exponent),
        goal_easing::ROOT => u.powf(1.0 / exponent),
        _ => u,
    }
}

impl GoalState {
    fn new(track: &AnimationGoalTrack) -> Self {
        Self {
            entries: vec![GoalEntryState::default(); track.entries.len()],
            base: IDENTITY,
            time: 0.0,
            loops: track.loops,
            finished: false,
            inited: false,
        }
    }

    /// Durations and goals (`0x14e0740`, `0x14e1160`).
    fn roll(&mut self, track: &AnimationGoalTrack, random: &mut ExeRandom) {
        for (goal_entry_state, e) in self.entries.iter_mut().zip(&track.entries) {
            goal_entry_state.duration = if e.duration[1] < 0.0 { e.duration[0] } else { random.range(e.duration[1], e.duration[0]) };
            let mut g = e.goal;
            if e.random_goal {
                if e.uniform_t {
                    let x = random.range(e.alternate[0], e.goal[0]);
                    let span = e.goal[0] - e.alternate[0];
                    let t = if span == 0.0 { 0.0 } else { (x - e.alternate[0]) / span };
                    g[0] = x;
                    for ((v, a), b) in g.iter_mut().zip(e.alternate).zip(e.goal).skip(1) {
                        *v = a + (b - a) * t;
                    }
                } else {
                    for ((v, a), b) in g.iter_mut().zip(e.alternate).zip(e.goal) {
                        *v = random.range(a, b);
                    }
                }
            }
            g[3] = 0.0;
            goal_entry_state.goal = g;
        }
    }

    /// `0x14df7d0`. Always reports the node matrix as written.
    fn update(&mut self, track: &AnimationGoalTrack, step: f32, random: &mut ExeRandom, targets: &mut Targets, accumulated: &mut Matrix4) -> bool {
        if !self.inited {
            self.roll(track, random);
            self.inited = true;
        }
        let target = if track.target < 0 { &mut targets.node } else { &mut targets.object };
        if self.finished {
            if track.mode == DROP_BASE_TRANSLATION {
                for row in self.base.iter_mut().take(3) {
                    row[3] = 0.0;
                }
            }
            *target = multiply(target, &self.base);
            *accumulated = multiply(accumulated, &self.base);
            return true;
        }
        let mut accumulator = [[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]];
        let mut used = [false; 3];
        let mut all_done = true;
        for i in 0..track.entries.len() {
            let e = &track.entries[i];
            if e.start < 0.0 {
                if i > 0 {
                    let previous = self.entries[i - 1];
                    if previous.state != goal_progress::DONE {
                        all_done = false;
                        continue;
                    }
                    if self.entries[i].state == goal_progress::WAITING {
                        let f = previous.duration.fract();
                        self.entries[i].elapsed = if f > EPSILON { step - f } else { 0.0 };
                        self.entries[i].state = goal_progress::RUNNING;
                    }
                }
            } else {
                if self.time < e.start {
                    all_done = false;
                    continue;
                }
                if self.entries[i].state == goal_progress::WAITING {
                    self.entries[i].elapsed = self.time - e.start;
                    self.entries[i].state = goal_progress::RUNNING;
                }
            }
            let kind = e.kind as usize;
            if kind > goal_kind::SCALE {
                continue;
            }
            used[kind] = true;
            let goal_entry_state = &mut self.entries[i];
            let v = &mut accumulator[kind];
            if e.interpolation == VELOCITY_INTERPOLATION {
                if goal_entry_state.elapsed >= goal_entry_state.duration {
                    for (x, goal_value) in v.iter_mut().zip(goal_entry_state.goal).take(3) {
                        *x += goal_value * goal_entry_state.duration;
                    }
                    goal_entry_state.state = goal_progress::DONE;
                } else {
                    all_done = false;
                    for (x, goal_value) in v.iter_mut().zip(goal_entry_state.goal).take(3) {
                        *x += goal_value * goal_entry_state.elapsed;
                    }
                }
            } else if goal_entry_state.elapsed >= goal_entry_state.duration {
                v[..3].copy_from_slice(&goal_entry_state.goal[..3]);
                goal_entry_state.state = goal_progress::DONE;
            } else {
                all_done = false;
                if goal_entry_state.duration > EPSILON {
                    let f = goal_ease(e.easing, goal_entry_state.elapsed / goal_entry_state.duration, e.exponent);
                    for (x, goal_value) in v.iter_mut().zip(goal_entry_state.goal).take(3) {
                        *x += (goal_value - *x) * f;
                    }
                }
            }
            goal_entry_state.elapsed += step;
        }
        let mut m = self.base;
        if used[goal_kind::TRANSLATE] {
            m = multiply(&m, &translation([accumulator[goal_kind::TRANSLATE][0], accumulator[goal_kind::TRANSLATE][1], accumulator[goal_kind::TRANSLATE][2]]));
        }
        if used[goal_kind::ROTATE] {
            m = multiply(&m, &rotation(&mut accumulator[goal_kind::ROTATE]));
        }
        if used[goal_kind::SCALE] {
            m = multiply(&m, &scale([accumulator[goal_kind::SCALE][0], accumulator[goal_kind::SCALE][1], accumulator[goal_kind::SCALE][2]]));
        }
        *target = multiply(target, &m);
        *accumulated = m;
        if all_done {
            if track.keep {
                self.base = m;
            }
            self.loops -= 1;
            if track.loops >= 0 && self.loops < 0 {
                self.base = m;
                self.finished = true;
            } else {
                for goal_entry_state in &mut self.entries {
                    goal_entry_state.state = goal_progress::WAITING;
                    goal_entry_state.elapsed = 0.0;
                }
                self.time = 0.0;
                if track.reroll {
                    self.roll(track, random);
                }
            }
        } else {
            self.time += step;
        }
        true
    }
}

#[derive(Debug, Clone, Default)]
struct ChangeState {
    elapsed: f32,
    fires: i32,
    disabled: bool,
}

impl ChangeState {
    /// `0x14f6660`: true when the actions run this frame.
    fn update(&mut self, track: &AnimationChangeStateTrack, step: f32) -> bool {
        if self.disabled {
            return false;
        }
        let fire = track.condition == ELAPSED_FRAMES_CONDITION && track.threshold >= 0 && self.elapsed >= track.threshold as f32;
        if fire {
            self.fires += 1;
            if track.max_fires > 0 && self.fires >= track.max_fires {
                self.disabled = true;
            }
        }
        self.elapsed += step;
        fire
    }
}

/// `MomTimeRate` runtime: `+0x28` update counter, flag `0x10` once it reaches the count.
#[derive(Debug, Clone, Default)]
struct TimeRateState {
    updates: i32,
    disabled: bool,
}

/// Material texture slots `SglBasicModel` gives its texture resource (`allocLayers(14)` at
/// `0x12ef956`).
pub const MODEL_UV_SLOTS: usize = 14;

/// One `EscTexture` (a node's `300` resource) as the UV Moms leave it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationTexture {
    /// `+0x2c..+0x38` rect `[u0, v0, u1, v1]`.
    pub rectangle: [f32; 4],
    /// `+0x3c`: a Mom wrote the rect.
    pub rectangle_set: bool,
    /// `+0x50/+0x54` offset (resources without layers).
    pub offset: [f32; 2],
    /// Texture index the last `401` update selected (`0x14b4190`).
    pub texture: Option<i32>,
}

impl Default for AnimationTexture {
    fn default() -> Self {
        Self { rectangle: [0.0, 0.0, 1.0, 1.0], rectangle_set: false, offset: [0.0; 2], texture: None }
    }
}

/// A blend a `MomMotionSet` with `P+0x10` set writes into the `EscMotion` (`+0x30..+0x38`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EscapeBlend {
    /// `+0x34`: the left entry's blend-from frame (entry `+0x4c`).
    pub frame: f32,
    /// `+0x38`: the layer weight (`air::AnimNode` vfn `+0x38`).
    pub weight: f32,
}

/// An `EscMotion` (`400`, ctor `0x14b4260`) or `EscMaterialMotion` (`402`, `0x14b4840`, the
/// same ctor): the motion index and clock the model's animation layer reads every frame
/// (`0x12f0200` → `0x6f5310`). Only `MomMotionSet` (`600`) writes them; without one a
/// model holds motion 0 at frame 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EscapeClock {
    /// `+0x18`: index into the modifier's resource list.
    pub motion: usize,
    /// `+0x2c`: the index before the last switch (`-1` until one).
    pub previous: i32,
    /// `+0x28`: the entry param of the last setMotion.
    pub parameter: i32,
    /// `+0x24`: the layer's clock; the layer samples [`super::uvc::UvcAnim::layer_frame`].
    pub time: f32,
    /// Flag `0x20`: a `MomMotionSet` on the node was destroyed and none has run since; the
    /// model's layer is off (`layer+0x30` bit 0 clear) and the bind pose shows.
    pub off: bool,
    pub blend: Option<EscapeBlend>,
    /// Not in the exe: what the next frame adds to `time` and where it stops, so a frame
    /// drawn between game frames can lead the clock.
    pub rate: f32,
    pub until: f32,
}

impl Default for EscapeClock {
    /// After the ctor's `setMotion(0, -1)`.
    fn default() -> Self {
        Self { motion: 0, previous: -1, parameter: -1, time: 0.0, off: false, blend: None, rate: 0.0, until: 0.0 }
    }
}

impl EscapeClock {
    /// `0x14b4750`: switches only to an index below the resource count (unsigned compare);
    /// the param is always kept.
    fn set_motion(&mut self, id: i32, parameter: i32, count: usize) {
        if (id as u32 as usize) < count {
            self.previous = self.motion as i32;
            self.motion = id as usize;
        }
        self.parameter = parameter;
    }
}

/// The `300` resources of a node (the first three, as the UV Mom ctors fetch them).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnimationUv {
    pub result: [AnimationTexture; UV_TEXTURES],
    /// Model nodes: resource 0's per-slot offsets (`+0x58/+0x5c`). Model update `0x12f014e`
    /// writes slot `i` to every mesh's material texture slot `i` as offset `(u, v)`, scale `1`.
    pub slots: [[f32; 2]; MODEL_UV_SLOTS],
    /// A UV Mom (`401`..`403`) ran on the node.
    pub driven: bool,
    /// The node's `EscMotion` (`[0]`, model transforms) and `EscMaterialMotion` (`[1]`, model
    /// UVs); `None` without the modifier. Like the textures, they outlive motions.
    pub motion: [Option<EscapeClock>; 2],
}

impl AnimationUv {
    /// Texture state after the node ctor: `Sgl2DPrimitive` (`200`) copies its data rect
    /// (desc `+0x18..+0x24`) into texture 0 and, when present, texture 1, flagged set
    /// (`0x15234df`).
    /// The clocks as a draw `fraction` of the way into the next game frame sees them: led by that
    /// share of the last advance, never past the entry's end. Frame-exact at `fraction = 0`.
    #[must_use]
    pub fn led(mut self, fraction: f32) -> Self {
        for c in self.motion.iter_mut().flatten() {
            let t = c.time + fraction * c.rate;
            let past = if c.rate > 0.0 { t > c.until && c.time <= c.until } else { c.rate < 0.0 && t < c.until && c.time >= c.until };
            c.time = if past { c.until } else { t };
        }
        self
    }

    fn seeded(node: &super::afnc::AfncNode) -> Self {
        let mut uv = Self { motion: node.motion_resource.each_ref().map(|l| l.as_ref().map(|_| EscapeClock::default())), ..Self::default() };
        if node.node_type == node_type::SGL_2D_PRIMITIVE
            && let AfncNodeKind::Sprite(specification) = &node.kind
        {
            for r in uv.result.iter_mut().take(node.textures.clamp(1, PRIMITIVE_RECTANGLE_TEXTURES) as usize) {
                r.rectangle = specification.uv_rectangle;
                r.rectangle_set = true;
            }
        }
        uv
    }

    /// `MomUvScroll` set/add (`0x467422`/`0x45ef7f`): a layered resource 0 (models) takes
    /// the layer as its slot (`-1` every slot, `0x13314a0`/`0x13310d0`); otherwise layer `-1`
    /// is every resource and `0..3` one.
    fn scroll(&mut self, layer: i32, layered: bool, count: usize, add: bool, d: [f32; 2]) {
        let operation = |o: &mut [f32; 2]| {
            if add {
                o[0] += d[0];
                o[1] += d[1];
            } else {
                *o = d;
            }
        };
        if layered {
            match layer {
                EVERY_LAYER => self.slots.iter_mut().for_each(operation),
                // No bounds check in the exe; the data only uses `0..=3`.
                l if (0..MODEL_UV_SLOTS as i32).contains(&l) => operation(&mut self.slots[l as usize]),
                _ => {}
            }
        } else if layer == EVERY_LAYER {
            self.result[..count].iter_mut().for_each(|r| operation(&mut r.offset));
        } else if (0..count as i32).contains(&layer) {
            operation(&mut self.result[layer as usize].offset);
        }
        self.driven = true;
    }
}

/// `0x12a7f40`: `a + randint(b - a)` without the `abs` of [`ExeRandom::int_range`].
fn int_range_raw(random: &mut ExeRandom, a: i32, b: i32) -> i32 {
    if a == b { a } else { a.wrapping_add(random.randint(b.wrapping_sub(a))) }
}

/// `0x14cc210`: blends `c` into `base` by key op (per channel where noted).
#[allow(clippy::manual_midpoint, reason = "exe operation order")]
fn material_blend(base: u32, c: u32, operation: u32) -> u32 {
    let per = |f: &dyn Fn(u32, u32) -> u32| -> u32 {
        [24, 16, 8, 0].iter().fold(0, |accumulated, &s| accumulated | (f((base >> s) & 0xff, (c >> s) & 0xff) & 0xff) << s)
    };
    match operation {
        material_operation::REPLACE => c,
        material_operation::ADD => per(&|a, b| (a + b).min(255)),
        material_operation::SUBTRACT => per(&|a, b| a.saturating_sub(b)),
        material_operation::AVERAGE => per(&|a, b| (a + b) >> 1),
        material_operation::MULTIPLY => per(&|a, b| a * b / 255),
        material_operation::KEEP_BASE => base,
        material_operation::REPLACE_ALPHA => (c & ALPHA_MASK) | (base & COLOR_WITHOUT_ALPHA_MASK),
        material_operation::REPLACE_COLOR => (base & ALPHA_MASK) | (c & COLOR_WITHOUT_ALPHA_MASK),
        _ => OPAQUE_WHITE,
    }
}

/// `0x14cc070`: per-channel `(1 - t)·previous + current·t`, truncated.
fn material_lerp(previous: u32, current: u32, t: f32) -> u32 {
    if previous == current {
        return current;
    }
    [24, 16, 8, 0].iter().fold(0, |accumulated, &s| {
        let (a, b) = (((previous >> s) & 0xff) as f32, ((current >> s) & 0xff) as f32);
        accumulated | ((((1.0 - t) * a + b * t) as i32 as u32) & 0xff) << s
    })
}

/// `0x14c9290`: the eased colour between the previous and the current key.
fn material_ease(k: &AnimationMaterialKey, previous: u32, current: u32, e: f32, d: f32) -> u32 {
    if k.ease == material_ease_kind::HOLD_PREVIOUS {
        return previous;
    }
    if k.duration[0] <= EPSILON {
        return current;
    }
    let u = e / d;
    let u = match k.ease {
        material_ease_kind::SINE_OUT => sin16((wrap_degrees(u * 90.0) * DEGREES_TO_ANGLE) as i32),
        material_ease_kind::SINE_IN => 1.0 + sin16((wrap_degrees(u * 90.0 + SINE_IN_PHASE) * DEGREES_TO_ANGLE) as i32),
        material_ease_kind::POWER | material_ease_kind::POWER_AGAIN => u.powf(k.exponent),
        material_ease_kind::ROOT => u.powf(1.0 / k.exponent),
        _ => u,
    };
    material_lerp(previous, current, u.min(1.0))
}

/// `0x12a8770` per channel of `0x14f01f0`: `a + table[seed] % (b - a + 1)`.
fn material_seeded(b: u32, a: u32, seed: i32) -> u32 {
    [16, 8, 0, 24].iter().zip(0..).fold(0, |accumulated, (&s, k): (&u32, i32)| {
        let (low, high) = (((b >> s) & 0xff) as i32, ((a >> s) & 0xff) as i32);
        let v = if low == high {
            low
        } else {
            let d = high - low + 1;
            let r = i32::from(SEED_TABLE[(seed.wrapping_add(k) & SEED_TABLE_INDEX_MASK) as usize]);
            low + if d == 0 { 0 } else { r.wrapping_rem(d) }
        };
        accumulated | ((v as u32) & 0xff) << s
    })
}

/// `0x14cc500`: a random channel between the two colours', R, G, B then A.
fn material_random(b: u32, a: u32, random: &mut ExeRandom) -> u32 {
    [16, 8, 0, 24].iter().fold(0, |accumulated, &s| {
        let (x, y) = (((b >> s) & 0xff) as i32, ((a >> s) & 0xff) as i32);
        let v = int_range_raw(random, x.min(y), x.max(y));
        accumulated | ((v as u32) & 0xff) << s
    })
}

/// `0x14cc670`: `(a - b)/2 · sin + (a + b)/2` per channel.
fn material_sine(b: u32, a: u32, angle: i32) -> u32 {
    let s = sin16(angle);
    [24, 16, 8, 0].iter().fold(0, |accumulated, &shift| {
        let (low, high) = (((b >> shift) & 0xff) as i32, ((a >> shift) & 0xff) as i32);
        let v = ((high - low) as f32 * 0.5 * s + (high + low) as f32 * 0.5) as i32;
        accumulated | ((v as u32) & 0xff) << shift
    })
}

/// A value with an optional random maximum (`> -1`): `random.range(max, value)` (`0x12a7e70`).
fn material_random_values(v: [f32; 2], random: &mut ExeRandom) -> f32 {
    if v[1] > NO_RANDOM_MAXIMUM { random.range(v[1], v[0]) } else { v[0] }
}

/// `MomMaterial` (`300`) state (ctor `0x14ef8e0`, update `0x14efcd0`).
#[derive(Debug, Clone)]
struct MaterialState {
    /// The node has a material (flag `0x2` clear).
    on: bool,
    /// `+0x2c`: the node whose material is the secondary.
    secondary: Option<usize>,
    /// `+0x30` frames into the key, `+0x34` the key's frames.
    elapsed: f32,
    duration: f32,
    /// `+0x38` source timer and `+0x3c` its period (sources `4`, `5`).
    timer: f32,
    period: f32,
    /// `+0x40` key, `+0x44` the key `+0x48` was picked for.
    index: i32,
    picked: i32,
    /// `+0x48` the source colour, `+0x4c` the previous key's colour.
    cached: u32,
    previous: u32,
    /// `+0x50`.
    finished: bool,
    /// `P+0x08`, which the exe lowers in the shared payload.
    limit: f32,
}

/// What a `MomMaterial` update reads besides its own state.
struct MaterialEnvironment<'a> {
    seeds: [i32; 2],
    step: f32,
    random: &'a mut ExeRandom,
    /// The node's material colour as the Moms before left it.
    material: u32,
}

impl MaterialState {
    /// `0x14ef8e0`. `secondary`: the ctor's lookup; `None` when it found no node.
    #[allow(clippy::option_option, reason = "no node, a node without a material, a node with one")]
    fn new(t: &AnimationMaterialTrack, material: Option<u32>, secondary: Option<Option<usize>>, environment: &mut MaterialEnvironment<'_>) -> Self {
        let mut s = Self {
            on: material.is_some(),
            secondary: None,
            elapsed: 0.0,
            duration: 0.0,
            timer: 0.0,
            period: 0.0,
            index: 0,
            picked: NO_KEY_PICKED,
            cached: OPAQUE_WHITE,
            previous: OPAQUE_WHITE,
            finished: false,
            limit: t.limit,
        };
        if !s.on || t.keys.is_empty() {
            s.on = false;
            return s;
        }
        let count = t.keys.len() as i32;
        if !matches!(t.keys[0].source, material_source::FIXED | material_source::SINE | material_source::MATERIAL) {
            s.cached = s.key_color(t, 0, 0, environment);
        }
        let last = if EPSILON > t.keys[0].duration[0] { 0 } else { count - 1 };
        s.previous = s.key_color(t, last, 1, environment);
        s.segment(t, environment.random);
        if let Some(found) = secondary {
            s.secondary = found;
        }
        // Pre-roll to the start frame (rand start mode `0` adds nothing).
        let mut t0 = t.start;
        while t0 > s.elapsed {
            let c = s.key_color(t, s.index, 0, environment);
            s.elapsed += environment.step;
            if s.elapsed > s.duration {
                s.elapsed = environment.step;
                t0 -= s.duration;
                s.previous = c;
                s.picked = s.index;
                s.index += 1;
                if s.index >= count {
                    if t.looping {
                        s.index = 0;
                        s.elapsed = 0.0;
                    } else {
                        s.finished = true;
                        s.index = count - 1;
                    }
                }
                s.segment(t, environment.random);
            }
        }
        s
    }

    /// `0x14f04e0`: the key's period then its frames.
    fn segment(&mut self, t: &AnimationMaterialTrack, random: &mut ExeRandom) {
        let k = &t.keys[self.index as usize];
        self.period = material_random_values(k.period, random);
        self.duration = material_random_values(k.duration, random);
    }

    /// `0x14eff40`: the source colour of key `i`; the pick caches compare `+0x44` with `+0x40`.
    fn key_color(&mut self, t: &AnimationMaterialTrack, i: i32, flag: i32, environment: &mut MaterialEnvironment<'_>) -> u32 {
        let k = &t.keys[i as usize];
        match k.source {
            material_source::FIXED => {
                self.cached = k.a;
                k.a
            }
            material_source::NODE_SEED | material_source::PARAMETER_SEED => {
                if self.picked != self.index {
                    let seed = environment.seeds[(k.source - 1) as usize];
                    self.cached = material_seeded(k.b, k.a, seed.wrapping_add(flag));
                    self.picked = self.index;
                }
                self.cached
            }
            material_source::RANDOM_PER_KEY => {
                if self.picked != self.index {
                    self.cached = material_random(k.b, k.a, environment.random);
                    self.picked = self.index;
                }
                self.cached
            }
            material_source::RANDOM_PER_PERIOD => {
                if self.period > self.timer {
                    self.timer += environment.step;
                } else {
                    self.timer = 0.0;
                    self.cached = material_random(k.b, k.a, environment.random);
                    self.picked = self.index;
                }
                self.cached
            }
            material_source::SINE => {
                let live = self.period.abs() > EPSILON;
                let angle = if live { (wrap_degrees(self.timer / self.period * 360.0) * DEGREES_TO_ANGLE) as i32 } else { 0 };
                self.cached = material_sine(k.b, k.a, angle);
                self.timer += environment.step;
                if live {
                    self.timer %= self.period;
                }
                self.cached
            }
            material_source::MATERIAL => environment.material,
            _ => OPAQUE_WHITE,
        }
    }

    /// `0x14f02f0`: the eased key colour, then the clock advance.
    fn interpolation(&mut self, t: &AnimationMaterialTrack, flag: i32, environment: &mut MaterialEnvironment<'_>) -> u32 {
        let count = t.keys.len() as i32;
        if self.finished {
            return if t.keys[self.index as usize].source == material_source::RANDOM_PER_PERIOD { self.key_color(t, self.index, flag, environment) } else { self.previous };
        }
        let current = self.key_color(t, self.index, flag, environment);
        let out = material_ease(&t.keys[self.index as usize], self.previous, current, self.elapsed, self.duration);
        if !(self.limit >= 0.0 && t.start + self.elapsed > self.limit) {
            self.elapsed += environment.step;
        }
        if self.elapsed > self.duration {
            if self.limit >= 0.0 {
                self.limit -= self.duration;
            }
            self.elapsed = environment.step;
            self.picked = self.index;
            self.previous = current;
            self.index += 1;
            if self.index >= count {
                if t.looping {
                    self.index = 0;
                    self.elapsed = 0.0;
                } else {
                    self.finished = true;
                    self.index = count - 1;
                }
            }
            self.segment(t, environment.random);
        }
        out
    }

    /// `0x14efcd0`: the material colour after this frame (`None`: no write), plus the pre-secondary
    /// colour `own` so world-space `MomMaterialInterlocked` on a secondary node can be re-applied
    /// once world transforms are known. `secondary`: the lookup this frame (`None` found no node)
    /// and the materials of the nodes it may name.
    #[allow(clippy::option_option, reason = "no node, a node without a material, a node with one")]
    fn update(&mut self, t: &AnimationMaterialTrack, secondary: Option<Option<usize>>, secondary_color_of: impl Fn(usize) -> Option<u32>, environment: &mut MaterialEnvironment<'_>) -> Option<(u32, u32)> {
        if !self.on {
            return None;
        }
        let old = self.index as usize;
        let base = environment.material;
        let c = if t.keys.len() == 1 {
            let c = self.key_color(t, 0, 0, environment);
            self.picked = self.index;
            c
        } else {
            self.interpolation(t, 0, environment)
        };
        let own = material_blend(base, c, t.keys[old].operation);
        let mut color = own;
        if let Some(found) = secondary {
            self.secondary = found;
        }
        if t.secondary.is_some()
            && let Some(secondary_color) = self.secondary.and_then(&secondary_color_of)
        {
            color = material_blend(secondary_color, color, t.secondary_operation);
        }
        let merged = apply_material_mask(base, color, t.mask);
        matches!(t.target, material_target::MATERIAL | material_target::MATERIAL_AND_SCREEN).then_some((merged, own))
    }
}

fn apply_material_mask(base: u32, color: u32, mask: u32) -> u32 {
    if mask & material_mask::ALL == material_mask::ALL {
        return color;
    }
    let mut v = base;
    for (bit, shift) in [(material_mask::BLUE, 16), (material_mask::GREEN, 8), (material_mask::RED, 0), (material_mask::ALPHA, 24)] {
        if mask & bit != 0 {
            v = (v & !(0xff << shift)) | (color & (0xff << shift));
        }
    }
    v
}

/// Sine of `t * rate + phase` degrees, wrapped below 360 by integer division (`0x14f5850`).
fn uv_sine(t: f32, rate: f32, phase: f32) -> f32 {
    let mut a = t * rate + phase;
    if a > 360.0 {
        a -= ((a / 360.0) as i32) as f32 * 360.0;
    }
    sin16((a * DEGREES_TO_ANGLE) as i32)
}

/// `MomUvScroll` runtime: `+0x34` elapsed frames, `+0x3c` interval countdown.
#[derive(Debug, Clone)]
struct UvScrollState {
    elapsed: f32,
    countdown: f32,
}

impl UvScrollState {
    fn new(t: &AnimationUvScrollTrack) -> Self {
        Self { elapsed: 0.0, countdown: if t.mode == uv_scroll_mode::ADD_EVERY_UPDATE { -1.0 } else { t.interval } }
    }

    #[allow(clippy::manual_midpoint, reason = "exe operation order")]
    fn update(&mut self, t: &AnimationUvScrollTrack, step: f32, uv: &mut AnimationUv, layered: bool, count: usize) {
        if count == 0 {
            return;
        }
        let [u, v] = t.uv;
        match t.mode {
            uv_scroll_mode::SET => uv.scroll(t.layer, layered, count, false, t.uv),
            uv_scroll_mode::ADD if t.interval > 0.0 => {
                self.countdown -= step;
                while 0.0 > self.countdown {
                    let m = self.countdown.abs().min(1.0);
                    uv.scroll(t.layer, layered, count, true, [u * m, v * m]);
                    if -1.0 < self.countdown {
                        break;
                    }
                    self.countdown = self.countdown + 1.0 + t.interval;
                }
            }
            uv_scroll_mode::ADD => uv.scroll(t.layer, layered, count, true, [u * step, v * step]),
            uv_scroll_mode::SINE => {
                let half = [(t.end[0] - u) * 0.5, (t.end[1] - v) * 0.5];
                let mid = [(u + t.end[0]) * 0.5, (v + t.end[1]) * 0.5];
                let rate = if t.interval.abs() > UV_PERIOD_EPSILON { 360.0 / t.interval } else { 0.0 };
                let s = uv_sine(self.elapsed, rate, t.phase);
                uv.scroll(t.layer, layered, count, false, [half[0] * s + mid[0], half[1] * s + mid[1]]);
            }
            uv_scroll_mode::ADD_ONCE => {
                if 0.0 > self.countdown {
                    uv.scroll(t.layer, layered, count, true, t.uv);
                    self.countdown = 1.0;
                }
            }
            uv_scroll_mode::ADD_EVERY_UPDATE => uv.scroll(t.layer, layered, count, true, t.uv),
            _ => {}
        }
        self.elapsed += step;
    }
}

/// `MomUvSet` runtime: `[0x18]` the four rect values, `+0x34` timer, `+0x38..+0x44` sine
/// half-extent and centre, `+0x48` degrees per frame.
#[derive(Debug, Clone)]
struct UvSetState {
    values: [f32; 4],
    timer: f32,
    half: [f32; 2],
    mid: [f32; 2],
    rate: f32,
}

impl UvSetState {
    #[allow(clippy::manual_midpoint, reason = "exe operation order")]
    fn new(t: &AnimationUvSetTrack) -> Self {
        let r = t.rectangle;
        let mut s = Self { values: r, timer: if t.mode == uv_set_mode::SCROLL { t.interval } else { 0.0 }, half: [0.0; 2], mid: [0.0; 2], rate: 0.0 };
        if t.mode == uv_set_mode::SINE {
            s.half = [(r[2] - r[0]) * 0.5, (r[3] - r[1]) * 0.5];
            s.mid = [(r[2] + r[0]) * 0.5, (r[3] + r[1]) * 0.5];
            if t.speed[0] > UV_PERIOD_EPSILON {
                s.rate = 360.0 / t.speed[0];
            }
            s.values = [0.0, 0.0, 1.0, 1.0];
        }
        s
    }

    /// `0x14f4910` (every target) / `0x14f4ec0` (target `P+0`): the mode runs once per present
    /// target, so its timer and values advance once per target each frame.
    fn update(&mut self, t: &AnimationUvSetTrack, step: f32, uv: &mut AnimationUv, count: usize) {
        let targets = if t.target == EVERY_TARGET { 0..UV_TEXTURES } else { t.target.max(0) as usize..t.target.max(0) as usize + 1 };
        for i in targets {
            if i >= count.min(UV_TEXTURES) {
                continue;
            }
            let v = &mut self.values;
            let rectangle = match t.mode {
                uv_set_mode::SET => {
                    let r = [v[0], v[1], if t.flags & uv_set_flag::U1_IS_WIDTH != 0 { v[2] + v[0] } else { v[2] }, if t.flags & uv_set_flag::V1_IS_HEIGHT != 0 { v[3] + v[1] } else { v[3] }];
                    let result = &mut uv.result[i];
                    result.rectangle = r;
                    result.rectangle_set = true;
                    uv.driven = true;
                    continue;
                }
                uv_set_mode::SCROLL => {
                    let [su, sv] = t.speed;
                    if t.interval > UV_PERIOD_EPSILON {
                        self.timer -= step;
                        if 0.0 >= self.timer {
                            *v = [v[0] + su, v[1] + sv, v[2] + su, v[3] + sv];
                            self.timer += t.interval;
                        }
                    } else {
                        *v = [v[0] + su * step, v[1] + sv * step, v[2] + su * step, v[3] + sv * step];
                    }
                    *v
                }
                uv_set_mode::SINE => {
                    let s = uv_sine(self.timer, self.rate, t.interval);
                    let delta_u = self.half[0] * s + self.mid[0];
                    let delta_v = self.half[1] * s + self.mid[1];
                    self.timer += step;
                    [v[0] + delta_u, v[1] + delta_v, v[2] + delta_u, v[3] + delta_v]
                }
                _ => continue,
            };
            let result = &mut uv.result[i];
            if t.flags & uv_set_flag::ADD_TO_RECTANGLE != 0 {
                result.rectangle = std::array::from_fn(|k| result.rectangle[k] + rectangle[k]);
            } else {
                result.rectangle = rectangle;
            }
            result.rectangle_set = true;
            uv.driven = true;
        }
    }
}

/// `MomTexturePatternAnimation@star` runtime (the star registry `0x12e7540` registers `401`
/// after the base one, so ctor `0x13460e0` / update `0x1346360` / advance `0x13465a0` win over
/// the base `0x14f0fe0` / `0x14f1250` / `0x14f1460`): `+0x2c/+0x30` cell size, `+0x34` frames
/// on the cell, `+0x38` cell, `+0x3c` texture, `+0x40` repeat; `rows`/`last`/`texture_end` are
/// the payload's `P+0x1c`/`P+0x28`/`P+0x4` after the ctor's fix-ups.
#[derive(Debug, Clone)]
struct PatternState {
    size: [f32; 2],
    elapsed: f32,
    cell: i32,
    texture: i32,
    repeat: i32,
    rows: i32,
    last: i32,
    texture_end: i32,
    /// Entries in the `EscTexture` list (vfunc `+0xc`, `0x12c1920`): `0x12c1940` ignores a
    /// texture index at or past it.
    list_length: u32,
}

impl PatternState {
    /// `0x13460e0`. RNG order: texture, repeat, cell. The texture count of the resource
    /// (`0x14b3ff0`, [`texture_count_reported`]) is `texture_count`. Unlike the base ctor, a zero `P+0x4` (last
    /// texture) becomes the start texture; the exe writes that into the shared payload.
    fn new(t: &AnimationPatternTrack, random: &mut ExeRandom, texture_count: i32, list_length: u32) -> Self {
        let rows = if t.rows >= 1 { t.rows } else { t.columns };
        let size = [1.0 / t.columns as f32, 1.0 / rows as f32];
        let texture = if t.random_texture { random.randint(texture_count - 1) } else { t.texture[0] };
        let (repeat, cell) = if 0 > t.start {
            let repeat = int_range_raw(random, t.repeat[0], t.repeat[1]);
            (repeat, int_range_raw(random, t.cells[0], t.cells[1]))
        } else {
            (t.repeat[0], t.start.min(t.cells[1]))
        };
        let n = t.rectangles.len() as i32;
        let last = if t.layout == pattern_layout::RECTANGLE_TABLE && t.cells[1] >= n { n - 1 } else { t.cells[1] };
        let texture_end = if t.texture[1] == 0 { texture } else { t.texture[1] };
        Self { size, elapsed: 0.0, cell, texture, repeat, rows, last, texture_end, list_length }
    }

    /// `0x1346360`: writes the current cell, then counts frames and advances once per whole
    /// period, keeping the remainder (the base `0x14f1250` advanced once and cleared it).
    fn update(&mut self, t: &AnimationPatternTrack, step: f32, uv: &mut AnimationUv, count: usize) {
        if count == 0 {
            return;
        }
        let index = self.cell;
        let grid = |u: i32, v: i32, s: [f32; 2]| {
            let (u, v) = (u as f32 * s[0], v as f32 * s[1]);
            [u, v, s[0] + u, s[1] + v]
        };
        let rectangle = match t.layout {
            pattern_layout::ROW_MAJOR if t.columns != 0 => grid(index % t.columns, index / t.columns, self.size),
            pattern_layout::COLUMN_MAJOR if self.rows != 0 => grid(index / self.rows, index % self.rows, self.size),
            pattern_layout::ROW_MAJOR | pattern_layout::COLUMN_MAJOR => return,
            _ => usize::try_from(index).ok().and_then(|i| t.rectangles.get(i).copied()).unwrap_or([0.0, 0.0, 1.0, 1.0]),
        };
        let result = &mut uv.result[0];
        result.rectangle = rectangle;
        result.rectangle_set = true;
        // `0x14b4190` → `0x12c1940`: an index past the list leaves the texture as it was.
        if (self.texture as u32) < self.list_length {
            result.texture = Some(self.texture);
        }
        uv.driven = true;
        self.elapsed += step;
        // A zero period never leaves the exe's loop; no retail track has one, so stop at one step.
        while t.frames_per_cell >= 0.0 && self.elapsed >= t.frames_per_cell {
            self.advance(t);
            if t.frames_per_cell <= 0.0 {
                self.elapsed = 0.0;
                break;
            }
            self.elapsed -= t.frames_per_cell;
        }
    }

    /// `0x13465a0` (same as the base `0x14f1460`) by direction `P+0x2c`.
    fn advance(&mut self, t: &AnimationPatternTrack) {
        let (first, last) = (t.cells[0], self.last);
        match t.direction {
            pattern_direction::FORWARD => {
                self.cell += 1;
                if self.cell > last {
                    self.repeat += 1;
                    if self.repeat <= t.repeat[1] {
                        self.cell = first;
                    } else {
                        self.texture += 1;
                        if self.texture <= self.texture_end {
                            (self.repeat, self.cell) = (t.repeat[0], first);
                        } else if t.looping {
                            (self.texture, self.repeat, self.cell) = (t.texture[0], t.repeat[0], first);
                        } else {
                            (self.texture, self.repeat, self.cell) = (self.texture_end, t.repeat[1], last);
                        }
                    }
                }
            }
            pattern_direction::BACKWARD => {
                self.cell -= 1;
                if self.cell < first {
                    self.repeat -= 1;
                    if self.repeat >= t.repeat[0] {
                        self.cell = last;
                    } else {
                        self.texture -= 1;
                        if self.texture >= t.texture[0] {
                            (self.repeat, self.cell) = (t.repeat[1], last);
                        } else if t.looping {
                            (self.texture, self.repeat, self.cell) = (self.texture_end, t.repeat[1], last);
                        } else {
                            (self.texture, self.repeat, self.cell) = (t.texture[0], t.repeat[0], first);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// `MomMotionSet` (`600`, ctor `0x14f2a90`) runtime.
#[derive(Debug, Clone)]
struct MotionSetState {
    /// `+0x24`: the playlist index.
    index: usize,
    /// `+0x60`: the entry started last (the ctor points it at entry 0).
    entry: usize,
    /// `+0x28`: playlist repeats left (order 0; `< 0` forever).
    playlist_repeat: i32,
    /// `+0x2c`: the clock written to the target.
    time: f32,
    /// `+0x30`/`+0x34`: where a loop restarts from and where the entry ends.
    rs: f32,
    end: f32,
    /// `+0x38`: entry repeats left (`< 0` forever).
    repeats: i32,
    /// `+0x3c`/`+0x40`/`+0x44`/`+0x48`: blending on, its weight, weight per frame, from-frame.
    blending: bool,
    blend_t: f32,
    blend_rate: f32,
    blend_from: f32,
    /// `+0x4c`/`+0x50`: frames to hold at the loop end and at the entry end.
    loop_hold: f32,
    end_hold: f32,
    /// `+0x54`.
    started: bool,
    /// EscValue slot `+0x50`: the entry speed (the other four slots stay `-1`, so entry
    /// values apply).
    speed: f32,
    /// Flag `0x10`: the order-0 playlist ran out.
    stopped: bool,
    /// `+0x58`: frames run.
    elapsed: f32,
}

impl MotionSetState {
    fn new(t: &AnimationMotionSetTrack) -> Self {
        let bf = t.blend_frames as f32;
        Self {
            index: 0,
            entry: 0,
            playlist_repeat: t.repeat,
            time: 0.0,
            rs: 0.0,
            end: 0.0,
            repeats: 0,
            blending: false,
            blend_t: 0.0,
            blend_rate: if bf > 0.0 { 1.0 / bf } else { 0.0 },
            blend_from: UNSET_MOTION_VALUE,
            loop_hold: 0.0,
            end_hold: 0.0,
            started: false,
            speed: UNSET_MOTION_VALUE,
            stopped: false,
            elapsed: 0.0,
        }
    }
}

/// The `MomMotionSet` target slot in [`AnimationUv::motion`]: `0` the `400` (`+0xa8`), `3` the
/// `402` (`+0xb4`). Targets `1` (camera `600`) and `2` (`401`) are unused by the data.
fn motion_set_slot(target: u32) -> Option<usize> {
    match target {
        motion_set_target::MOTION => Some(0),
        motion_set_target::MATERIAL_MOTION => Some(1),
        _ => None,
    }
}

/// `MomSendParam` runtime (ctor `0x14f6a50`): `+0x2c` key time, `+0x30` total time, `+0x34`
/// key base, `+0x3c` last sent value, `+0x40` sine amplitude, `+0x44` sine rate, `+0x48` key
/// index, `+0x50` hold, `+0x58` start offset, flag `0x10` stopped.
#[derive(Debug, Clone)]
struct SendParameterState {
    t: f32,
    total: f32,
    base: f32,
    last: f32,
    amplitude: f32,
    rate: f32,
    index: usize,
    hold: bool,
    started: bool,
    stopped: bool,
    offset: f32,
}

/// `0x14f6a50` constants: `0x195abc4`, `0x1952b98`, `0x1a253d8`, `0x19f5320`.
const SEND_EPSILON: f32 = 1e-7;
const DEGREES16: f32 = 182.04445;

impl SendParameterState {
    /// The ctor; `None` when it leaves the Mom off (flag `0x2`). Orders `1`..`3` roll the first
    /// key (`0x41a6c7`).
    fn new(t: &AnimationSendParameterTrack, random: &mut ExeRandom) -> Option<Self> {
        if t.keys.is_empty() {
            return None;
        }
        let n = t.keys.len();
        let index = if (send_parameter_order::SEQUENTIAL_FROM_RANDOM_KEY..=send_parameter_order::RANDOM).contains(&t.order) { (random.randint(n as i32 - 1) as usize).min(n - 1) } else { 0 };
        let mut s = Self { t: 0.0, total: 0.0, base: 0.0, last: 0.0, amplitude: 0.0, rate: 0.0, index, hold: false, started: false, stopped: false, offset: 0.0 };
        s.last = s.initialize_key(&t.keys[n - 1]);
        s.base = s.initialize_key(&t.keys[index]);
        Some(s)
    }

    /// `0x14f7890`: a key's start value (and the sine's amplitude and rate).
    fn initialize_key(&mut self, k: &AnimationSendParameterKey) -> f32 {
        match k.kind {
            send_parameter_key::CONSTANT if k.v[0] >= MINIMUM_CONSTANT_VALUE => k.v[0],
            send_parameter_key::CONSTANT..=send_parameter_key::LAST_CONTINUING => self.last,
            send_parameter_key::SINE => {
                self.rate = 0.0;
                let mid = f32::midpoint(k.v[0], k.v[1]);
                self.amplitude = k.v[0] - mid;
                if k.v[2].abs() > SEND_EPSILON {
                    self.rate = ANGLE_UNITS_PER_TURN / k.v[2];
                }
                mid
            }
            _ => 0.0,
        }
    }

    /// `0x14f6cc0`: the values sent this frame, in order (the first update catches up to the
    /// start time first, `0x14f6dc0`).
    fn update(&mut self, t: &AnimationSendParameterTrack, step: f32, random: &mut ExeRandom, mut send: impl FnMut(f32)) {
        if self.stopped {
            return;
        }
        if !self.started {
            self.started = true;
            // A zero step would never reach the start time (the exe would spin); stop there.
            while self.total < t.start + self.offset && !self.hold && !self.stopped && (t.time_mode != NODE_STEP_TIME || step > 0.0) {
                self.step(t, step, random, &mut send);
            }
            if self.stopped {
                return;
            }
        }
        self.step(t, step, random, &mut send);
    }

    /// `0x14f6e20`: one key step.
    fn step(&mut self, t: &AnimationSendParameterTrack, step: f32, random: &mut ExeRandom, send: &mut impl FnMut(f32)) {
        if self.hold {
            send(self.last);
            return;
        }
        let k = &t.keys[self.index.min(t.keys.len() - 1)];
        let mut v = match k.kind {
            send_parameter_key::LINEAR => {
                self.base = k.v[1] * self.t;
                self.last + self.base
            }
            send_parameter_key::SINE => {
                let mut phase = k.v[3];
                if phase > 360.0 {
                    phase -= ((phase as i32) / 360 * 360) as f32;
                }
                let angle = if k.v[2] >= SEND_EPSILON {
                    ((self.rate * self.t) as i32).wrapping_sub((phase * -DEGREES16) as i32)
                } else {
                    (phase * DEGREES16) as i32
                };
                self.base + sin16(angle) * self.amplitude
            }
            _ => self.base,
        };
        match t.clamp {
            send_parameter_clamp::CLAMP => v = if v > t.bounds[0] { t.bounds[0] } else { v.max(t.bounds[1]) },
            send_parameter_clamp::WRAP => {
                let (high, low) = (t.bounds[0], t.bounds[1]);
                let range = high - low;
                if v > high {
                    v = (v - high) % range + low;
                } else if v < low {
                    v = high - (low + v).abs() % range;
                }
            }
            _ => {}
        }
        send(v);
        if t.end >= 0.0 && self.total > t.start + self.offset + t.end - 1.0 {
            self.last = v;
            if !t.end_hold {
                self.stopped = true;
                return;
            }
            self.hold = true;
        }
        if k.duration > ENDLESS_KEY && self.t >= k.duration {
            self.last = v;
            self.t -= k.duration;
            let n = t.keys.len();
            match t.order {
                o if o < 0 => {}
                send_parameter_order::SEQUENTIAL | send_parameter_order::SEQUENTIAL_FROM_RANDOM_KEY => self.index += 1,
                send_parameter_order::RANDOM => self.index = random.randint(n as i32 - 1) as usize,
                _ => {}
            }
            if self.index < n {
                self.base = self.initialize_key(&t.keys[self.index]);
            } else {
                match t.end_mode {
                    send_parameter_end::HOLD => self.hold = true,
                    send_parameter_end::RESTART => {
                        self.index = 0;
                        self.base = self.initialize_key(&t.keys[0]);
                        return;
                    }
                    _ => {
                        self.stopped = true;
                        return;
                    }
                }
            }
        }
        let delta_time = if t.time_mode == NODE_STEP_TIME { step } else { 1.0 };
        self.t += delta_time;
        self.total += delta_time;
    }
}

#[derive(Debug, Clone)]
enum AnimationState {
    MotionSet(MotionSetState),
    Matrix(MatrixState),
    Goal(GoalState),
    Change(ChangeState),
    TimeRate(TimeRateState),
    UvScroll(UvScrollState),
    UvSet(UvSetState),
    Pattern(PatternState),
    Material(MaterialState),
    /// `MomPlaceIndividual` (`202`): the entry matrix once picked (`+0x28`, kept while `+0x68`).
    PlaceIndividual(Option<Matrix4>),
    /// `MomCoordinate` (`250`): found its target (flag `0x10`, the update returns at once).
    Coordinate(bool),
    /// `MomModelTexChange` (`6002003`): the start offset `+0x2c` the ctor rolled.
    TextureChange(i32),
    /// `MomSendParam` (`900`); `None` while off.
    SendParameter(Option<SendParameterState>),
    Other,
}

/// Key track evaluator `0x1492d00` on an `SglTimeRate` curve at node clock `t`: the value
/// `+0x30` and the key index `+0x40`. Every insert (`0x1492780`) also writes the key as the
/// track's default key, so the first segment starts from the last key's value.
fn time_rate_curve(specification: &AfncTimeRateSpecification, mut t: f32) -> (f32, i32) {
    let keys = &specification.keys;
    let Some(last) = keys.last() else { return (0.0, -1) };
    if specification.looping {
        // `0x1493090`: the loop length is the running sum of the key durations.
        let mut length = keys.iter().fold(0.0_f32, |s, k| s + k.duration);
        if length.abs() <= KEY_EPSILON {
            length = MINIMUM_LOOP_LENGTH;
        }
        t %= length;
    }
    let mut previous = last.value;
    for (i, k) in keys.iter().enumerate() {
        t -= k.duration;
        if 0.0 > t {
            if k.duration > KEY_EPSILON {
                let f = (k.duration + t) / k.duration;
                return ((k.value - previous) * f + previous, i as i32);
            }
            return (k.value, keys.len() as i32 - 1);
        }
        previous = k.value;
    }
    (last.value, keys.len() as i32 - 1)
}

/// `SglTimeRate` runtime (`0x1321ab0`): `+0x124` the step before the curve, `+0x128` the
/// accumulated child steps, `+0x12c` the first-frame flag.
#[derive(Debug, Clone)]
struct TimeRateNode {
    accumulated: f32,
    first: bool,
}

impl AnimationState {
    fn new(track: &AnimationTrack, seeds: [i32; 2], random: &mut ExeRandom) -> Self {
        match track {
            AnimationTrack::Matrix(m) => Self::Matrix(MatrixState::new(m, seeds, random)),
            AnimationTrack::Goal(g) => Self::Goal(GoalState::new(g)),
            AnimationTrack::ChangeState(_) => Self::Change(ChangeState::default()),
            AnimationTrack::TimeRate(_) => Self::TimeRate(TimeRateState::default()),
            AnimationTrack::UvScroll(t) => Self::UvScroll(UvScrollState::new(t)),
            AnimationTrack::UvSet(t) => Self::UvSet(UvSetState::new(t)),
            AnimationTrack::MotionSet(t) => Self::MotionSet(MotionSetState::new(t)),
            AnimationTrack::PlaceIndividual(_) => Self::PlaceIndividual(None),
            AnimationTrack::Coordinate(_) => Self::Coordinate(false),
            AnimationTrack::TurnCamera(_) | AnimationTrack::MatrixErase(_) | AnimationTrack::PlaceLinear(_) | AnimationTrack::PlaceFan(_)
            | AnimationTrack::MatrixErase2(_)
            | AnimationTrack::MultiCoordinate(_)
            // Built by [`AnimationSimulation::new_state`], which has the node.
            | AnimationTrack::Material(_)
            | AnimationTrack::ModelTextureChange(_)
            | AnimationTrack::Pattern(_)
            | AnimationTrack::EssenceSet(_)
            | AnimationTrack::MaterialInterlocked(_)
            | AnimationTrack::Other(_) => Self::Other,
            AnimationTrack::SendParameter(t) => Self::SendParameter(SendParameterState::new(t, random)),
        }
    }
}

/// The matrices a Mom can write: the node matrix, the camera eye/target objects
/// (`12a3920(100, 1|2)`, reset each frame), and a scratch matrix for other object ids.
struct Targets {
    node: Matrix4,
    camera: [Matrix4; 2],
    object: Matrix4,
}

impl Targets {
    fn pick(&mut self, target: u32) -> &mut Matrix4 {
        match target {
            matrix_target::NODE => &mut self.node,
            matrix_target::CAMERA_EYE => &mut self.camera[0],
            matrix_target::CAMERA_TARGET => &mut self.camera[1],
            _ => &mut self.object,
        }
    }
}

/// The createArgs a node keeps from its ctor (`0x12a6320`): `+0xd4` the spawning descriptor's
/// elapsed frames, `+0xdc` copies in its spawn, `+0xe0` its copy index, `+0xe4` its serial.
#[derive(Debug, Clone, Copy)]
struct CopyArguments {
    elapsed: f32,
    count: u32,
    k: u32,
    serial: u32,
}

/// The root and the nodes the game creates itself: `-1`, count `1`, copy `0`, serial `0`.
const ROOT_ARGUMENTS: CopyArguments = CopyArguments { elapsed: -1.0, count: 1, k: 0, serial: 0 };

impl CopyArguments {
    /// `MomMatrix` seed bases for rand modes `0` and `1` (`0x12c2080`, `0x12c20a0`).
    fn seeds(&self, index: i32) -> [i32; 2] {
        [index.wrapping_add(self.k as i32), index.wrapping_add(self.elapsed as i32)]
    }
}

/// One Cor spawn descriptor (`0x12c34b0`, 0x44 bytes), times in the parent's clock.
#[derive(Debug, Clone)]
struct DescriptorState {
    schedule: AfncSpawn,
    /// `+0x0c`: frames since the first spawn (clock pass `0x12a4e30`).
    elapsed: f32,
    /// `+0x10`: `1` spawned once, `2` window closed before it opened.
    flags: u32,
    /// `+0x14` first spawn time, `+0x1c` window end (`-1` none).
    start: f32,
    end: f32,
    /// `+0x28`: next spawn time.
    next: f32,
    /// `+0x2c`: spawn events left (`-1` unlimited).
    repeats: i32,
    /// `+0x30`: frames after the first spawn later spawns may happen in (`-1` any).
    life: f32,
    /// `+0x34`: copies made so far.
    serial: u32,
}

impl DescriptorState {
    /// `0x12c34b0` at parent clock `now`. RNG order: start, end, next, repeats, life.
    fn new(schedule: AfncSpawn, now: f32, random: &mut ExeRandom) -> Self {
        let q = schedule;
        let mut start = q.start;
        if q.start_max > 0.0 {
            start = random.range(q.start, q.start_max + 1.0).floor();
        }
        start += now;
        let mut flags = 0;
        let mut end = NO_WINDOW_END;
        if q.end > 0.0 {
            end = q.end;
            if q.end_max > 0.0 {
                end = random.range(q.end, q.end_max + 1.0).floor();
            }
            end -= start;
            if 0.0 > end {
                flags |= descriptor_flag::CLOSED_BEFORE_OPEN;
            }
            end += now;
        }
        let mut d = Self { schedule, elapsed: 0.0, flags, start, end, next: 0.0, repeats: UNLIMITED_SPAWNS, life: NO_LIFE_LIMIT, serial: 0 };
        d.next = d.next_time(now, random);
        if q.repeats > 0 {
            d.repeats = if q.repeats_max > q.repeats { random.int_range(q.repeats, q.repeats_max) } else { q.repeats };
        }
        if q.life > 0.0 {
            d.life = if q.life_max > 0.0 { random.range(q.life, q.life_max + 1.0).floor() } else { q.life };
        }
        d
    }

    /// `0x12c38d0`: `-1` for a one-shot; before the first spawn of a delayed descriptor the time
    /// is `start + interval` (a random interval is still drawn).
    fn next_time(&self, now: f32, random: &mut ExeRandom) -> f32 {
        let q = &self.schedule;
        if 0.0 > q.interval {
            return NO_NEXT_SPAWN;
        }
        let mut v = q.interval + now;
        if q.interval_max > 0.0 {
            v = (random.range(q.interval, q.interval_max + 1.0) + now).floor();
        }
        if self.flags & descriptor_flag::SPAWNED == 0 && q.start > 0.0 {
            v = self.start + q.interval;
        }
        v
    }

    /// `0x12c3230` at parent clock `now`: how many spawn events happen this pass.
    fn check(&mut self, now: f32, random: &mut ExeRandom) -> u32 {
        let q = self.schedule;
        if self.flags & descriptor_flag::CLOSED_BEFORE_OPEN != 0 || self.start > now {
            return 0;
        }
        if self.end > 0.0 && self.elapsed > self.end {
            return 0;
        }
        let mut n = 1_u32;
        if self.flags & descriptor_flag::SPAWNED == 0 {
            self.flags |= descriptor_flag::SPAWNED;
            if self.repeats > 0 {
                self.repeats -= 1;
            }
            if q.flags & SKIP_FIRST_ROLL != 0 {
                return 1;
            }
        } else {
            let next = self.next;
            if 0.0 > next || now <= next {
                return 0;
            }
            if self.life > 0.0 && self.elapsed > self.life {
                return 0;
            }
            if self.repeats != UNLIMITED_SPAWNS && self.repeats <= 0 {
                return 0;
            }
            if q.interval > 0.0 {
                n = (((now - next) / q.interval) as i32).max(0).unsigned_abs();
                if n == 0 {
                    n = 1;
                }
            }
            if self.repeats > 0 {
                n = n.min(self.repeats.unsigned_abs());
                self.repeats -= n as i32;
            }
            self.next = self.next_time(now, random);
            if self.flags & descriptor_flag::BLOCKS_LATER_SPAWNS != 0 {
                return 0;
            }
        }
        // `randint(99)` against the percent chance (`Q+0x30`, unsigned).
        let r = random.randint(HIGHEST_PERCENT_ROLL);
        if q.probability >= r.unsigned_abs() { n } else { 0 }
    }
}

#[derive(Debug, Clone)]
struct NodeState {
    /// Created (the root and game-made nodes at load, Cor copies when spawned).
    alive: bool,
    arguments: CopyArguments,
    /// Live children in list order (`+0x50` chain): copies are appended as they spawn.
    kids: Vec<usize>,
    /// Cor descriptors, one per flag-bit-0 child record in record order.
    descriptors: Vec<DescriptorState>,
    motion: usize,
    initial: Vec<AnimationState>,
    animations: Vec<AnimationState>,
    post: Vec<AnimationState>,
    local: Matrix4,
    carry: Option<Matrix4>,
    /// `+0xd0` this frame: the parent's step, times every `MomTimeRate` run so far.
    rate: f32,
    /// Step the node's children start from (`+0xd0` after the node's own update).
    child_rate: f32,
    time_rate: Option<TimeRateNode>,
    /// First world-space Mom this frame and the node matrix it saw.
    world_pre: Option<(WorldOperationKind, Matrix4)>,
    /// The node's texture resources; they outlive motions.
    uv: AnimationUv,
    /// The node's material colour (resource `0x65`, `+0x2c`); `None` without one.
    material: Option<u32>,
    /// `+0x64` once a `MomCoordinate` found its target (otherwise the scene parent).
    coordinate: Option<usize>,
    /// Texture swaps `MomModelTexChange` made on the node's model; they outlive motions.
    texture_swaps: Vec<TextureSwap>,
    /// `+0xf8` this frame: the coordinate parent's translation only (the find frame).
    coordinate_translation_only: bool,
    /// Node `+0xf0` (`0` from the ctor at `0x12a642e`): the material alpha was not `0xff` when
    /// a `MomMaterial` with target `0` (`0x14efe28`) or a `MomMaterialInterlocked` last set it.
    alpha_flag: bool,
    /// The node parameters (`+0xc8`, set through vfunc `+0x74`) a `MomSendParam` last sent;
    /// `None` keeps the node's own value.
    parameters: [Option<f32>; NODE_PARAMETERS],
    out: AnimationNodeOut,
}

impl NodeState {
    /// A node before its ctor ran (`+0xd0 = 1` at `0x12a641a`).
    fn fresh(node: &super::afnc::AfncNode) -> Self {
        Self {
            alive: false,
            arguments: ROOT_ARGUMENTS,
            kids: Vec::new(),
            descriptors: Vec::new(),
            motion: 0,
            initial: Vec::new(),
            animations: Vec::new(),
            post: Vec::new(),
            local: IDENTITY,
            carry: None,
            world_pre: None,
            uv: AnimationUv::seeded(node),
            material: node.material,
            coordinate: None,
            texture_swaps: Vec::new(),
            coordinate_translation_only: false,
            alpha_flag: false,
            parameters: [None; NODE_PARAMETERS],
            rate: 1.0,
            child_rate: 1.0,
            time_rate: matches!(node.kind, AfncNodeKind::TimeRate(_)).then_some(TimeRateNode { accumulated: 0.0, first: true }),
            out: AnimationNodeOut::default(),
        }
    }
}

/// A camera eye or target link (record `+0x44` / `+0x50`) as `0x14b2c90` resolved it: the first
/// live node with that record id, pre-order from the root (`0x12a3ca0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraLink {
    pub node: usize,
    /// The node updated before the camera this frame, so the camera read this frame's world; else
    /// it read the previous frame's (identity, the ctor's `+0xc4`, before the node's first update).
    pub current: bool,
}

/// One node's state after a game frame.
#[derive(Debug, Clone, Copy)]
pub struct AnimationNodeOut {
    /// Node matrix relative to its (effective) parent: carry × Mom channel matrices.
    pub relative: Matrix4,
    /// Camera eye (`[0]`) and target (`[1]`) object translations.
    pub camera: [[f32; 3]; 2],
    /// `Camera` nodes: the eye (`[0]`) and target (`[1]`) record-id links; `None` when the id is
    /// negative or no live node has it (the matrix stays identity before the Moms run).
    pub camera_link: [Option<CameraLink>; 2],
    /// Current motion record id (`None` without motion records).
    pub motion_id: Option<i32>,
    /// Clock object `+0x10`: node frames since the node was created.
    pub clock: f32,
    /// Clock object `+0x14`: node frames since the last setMotion with record flag bit 0.
    pub motion_clock: f32,
    /// Node frames both clocks advanced this game frame (`+0xd0` after the node's update).
    pub step: f32,
    /// World-space Mom split of `rel` (`pre × post`); the player applies it to `parent × pre`
    /// with [`apply_world_operation`] and multiplies `post` after it.
    pub world_operation: Option<WorldOperation>,
    /// The node exists: Cor copies (records with flag bit 0) only after their parent spawns them.
    pub alive: bool,
    /// Texture resources as the UV Moms (`401`..`403`) left them.
    pub uv: AnimationUv,
    /// The node's material colour (`0xAABBGGRR`) as `MomMaterial` (`300`) left it; `None`
    /// without a material resource.
    pub material: Option<u32>,
    /// `MomCoordinate` (`250`) parent: the world reset reads this node's world instead of the
    /// scene parent's.
    pub coordinate: Option<CoordinateParent>,
    /// Node `+0xf0`, the translucent pass flag `0x12a3e60` falls back to (see
    /// [`AfncNode::translucent_from_flag`](super::afnc::AfncNode::translucent_from_flag)).
    pub alpha_flag: bool,
    /// The last `MomMaterialInterlocked` (`302`) that ran this frame; it needs the world.
    pub interlocked: Option<Interlocked>,
    /// Last `MomMaterial` (`300`) whose secondary node had a deferred `MomMaterialInterlocked`
    /// colour, so the player can re-blend after the secondary node's world-space colour resolves.
    pub interlocked_secondary: Option<InterlockedSecondary>,
    /// Node parameters a `MomSendParam` (`900`) set (the camera's are fov, near, far, aspect,
    /// roll); `None` keeps the record's value.
    pub parameters: [Option<f32>; NODE_PARAMETERS],
}

/// Secondary `MomMaterial` blend that depends on a node whose colour is finalised in world space
/// by `MomMaterialInterlocked` (e.g. `CHU_EF_Airhold_Keep_v10.afb` `node[2] -> node[3]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterlockedSecondary {
    /// Node whose resolved world-space material colour feeds `secondary_operation`.
    pub source: usize,
    /// This node's colour after its own key blend and before `secondary_operation`.
    pub own: u32,
    /// This node's base material before the `MomMaterial` track ran (for partial `mask`).
    pub base: u32,
    pub operation: u32,
    pub mask: u32,
}

/// Re-applies a `MomMaterial` secondary blend once `source`'s world-space `MomMaterialInterlocked`
/// colour `secondary_color` has been evaluated (`chusanApp.exe:0x14efcd0`).
#[must_use]
pub fn apply_interlocked_secondary(secondary_color: u32, s: &InterlockedSecondary) -> u32 {
    let blended = material_blend(secondary_color, s.own, s.operation);
    apply_material_mask(s.base, blended, s.mask)
}

/// Where a `MomMaterialInterlocked` ran: the player finishes it with the world matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interlocked {
    /// Node matrix relative to the parent at the Mom (carry × the Moms before it).
    pub relative: Matrix4,
    /// Material colour before it.
    pub base: u32,
    /// Track list (`0` init, `1` the motion, `2` post), motion and track index.
    pub list: u8,
    pub motion: usize,
    pub track: usize,
}

/// The `MomMaterialInterlocked` track an [`Interlocked`] names.
#[must_use]
pub fn interlocked_track<'a>(node: &'a super::afnc::AfncNode, interlocked: &Interlocked) -> Option<&'a AnimationMaterialInterlockedTrack> {
    let list: &[AnimationTrack] = match interlocked.list {
        track_list::INITIAL => &node.animation.initial,
        track_list::MOTION => node.animation.motions.get(interlocked.motion).map_or(&[][..], |r| &r.tracks),
        _ => &node.animation.post,
    };
    match list.get(interlocked.track) {
        Some(AnimationTrack::MaterialInterlocked(t)) => Some(t),
        _ => None,
    }
}

/// `0x14f0eb0`: the gradient colour at `v`; the ends hold, and keys closer than `0x195abc4`
/// take the earlier one.
fn interlocked_gradient(keys: &[(u32, f32)], v: f32) -> Option<u32> {
    let (first, last) = (keys.first()?, keys.last()?);
    if v <= first.1 {
        return Some(first.0);
    }
    if last.1 <= v {
        return Some(last.0);
    }
    let i = (1..keys.len()).find(|&i| v < keys[i].1)?;
    let (a, b) = (keys[i - 1], keys[i]);
    if (b.1 - a.1).abs() < EPSILON {
        return Some(a.0);
    }
    Some(material_lerp(a.0, b.0, (v - a.1) / (b.1 - a.1)))
}

/// `0x14f07d0`: the material colour `MomMaterialInterlocked` leaves for a node with world
/// `world`, blended over `base`. `None` where the exe returns without a write, and for the
/// view (`1`), facing (`6`) and node distance (`7`) modes, which need state the player does
/// not keep (no retail data uses them).
#[must_use]
pub fn interlocked_color(t: &AnimationMaterialInterlockedTrack, base: u32, world: &Matrix4, eye: Option<[f32; 3]>) -> Option<u32> {
    let p = [world[0][3], world[1][3], world[2][3]];
    let v = match t.mode {
        interlocked_mode::EYE_DISTANCE => {
            let e = eye?;
            ((p[1] - e[1]) * (p[1] - e[1]) + (p[0] - e[0]) * (p[0] - e[0]) + (p[2] - e[2]) * (p[2] - e[2])).sqrt()
        }
        interlocked_mode::WORLD_X..=interlocked_mode::WORLD_Z => p[t.mode as usize - FIRST_WORLD_AXIS_MODE],
        interlocked_mode::VIEW_ANGLE | interlocked_mode::FACING_ANGLE | interlocked_mode::NODE_DISTANCE => return None,
        // Mode 5 reads the variant parameter object `+0x18` (`0x12ab530`); nothing sends it a value.
        _ => 0.0,
    };
    Some(material_blend(base, interlocked_gradient(&t.keys, v)?, t.operation))
}

/// The coordinate parent `+0x64` a `MomCoordinate` set (`0x14b1a90`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoordinateParent {
    /// The target node (the first live node with the record id, pre-order from the root).
    pub target: usize,
    /// The find frame of a translation-only entry: only the target's translation is used.
    pub translation_only: bool,
    /// The target updates after this node in the frame, so this node reads its world from the
    /// previous frame (identity, the ctor's `+0xc4`, before its first update).
    pub lag: bool,
}

/// A Mom that works on the world matrix (the node matrix is parent × carry when Moms run).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorldOperationKind {
    /// `MomTurnCamera` (`120`).
    Turn { mode: u32, distance: f32 },
    /// `MomMatrixErase` (`105`).
    Erase(AnimationMatrixEraseTrack),
    /// `MME2` (`6002001`).
    Erase2(AnimationMatrixErase2Track),
    /// `MomMultiCoordinate` (`6002002`): the world becomes the `coordinate_id` node's world times
    /// its bone `index` (`pre` is ignored).
    Coordinate { coordinate_id: i32, index: i32, translation_only: bool },
}

/// One world-space Mom run: the node matrix before it and the Moms' product after it. The data
/// never has two on one node; only the first per frame is kept.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldOperation {
    pub kind: WorldOperationKind,
    pub pre: Matrix4,
    pub post: Matrix4,
}

impl Default for AnimationNodeOut {
    fn default() -> Self {
        Self { relative: IDENTITY, camera: [[0.0; 3]; 2], camera_link: [None; 2], motion_id: None, clock: 0.0, motion_clock: 0.0, step: 1.0, world_operation: None, alive: false, uv: AnimationUv::default(), material: None, coordinate: None, alpha_flag: false, interlocked: None, interlocked_secondary: None, parameters: [None; NODE_PARAMETERS] }
    }
}

/// All nodes after one 60 Hz game frame.
#[derive(Debug, Clone)]
pub struct AnimationFrame {
    pub frame: i64,
    pub nodes: Vec<AnimationNodeOut>,
    /// Per node, the `MomModelTexChange` swaps on its model.
    pub texture_swaps: Vec<Vec<TextureSwap>>,
}

/// How the game starts the scene's motions after creating the nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimationStart {
    /// Only the node ctor's `setMotion(lookup(-1))` (stages, `0x00d8656b`).
    Default,
    /// Then one tag walk from the root, as `vfn 0xcc(tag, motion, -1)` (`nf_` at `0x00d85f69`).
    Tag { tag: i32, motion: i32 },
}

#[derive(Debug, Clone)]
struct AnimationSimulation {
    nodes: Vec<NodeState>,
    random: ExeRandom,
    frames_done: i64,
    /// Each node's parent record (the `+0x5c` link).
    parent: Vec<Option<usize>>,
}

/// One Cor descriptor slot of a parent: the child record's schedule and the expanded copies it
/// may create, by serial.
struct SpawnSlot {
    schedule: AfncSpawn,
    pool: Vec<usize>,
}

/// Static tree data shared by every simulator state of a scene.
struct Tree {
    parent: Vec<Option<usize>>,
    /// Children the game makes itself (records without flag bit 0), created with their parent.
    load_kids: Vec<Vec<usize>>,
    /// Per node: its Cor descriptors in record order (`0x12c3400`).
    slots: Vec<Vec<SpawnSlot>>,
}

impl Tree {
    fn new(scene: &AfncScene) -> Self {
        let n = scene.nodes.len();
        let mut parent = vec![None; n];
        let mut load_kids = vec![Vec::new(); n];
        let mut slots: Vec<Vec<SpawnSlot>> = (0..n).map(|_| Vec::new()).collect();
        let mut seen = vec![false; n];
        let mut stack = vec![scene.root_index];
        while let Some(index) = stack.pop() {
            if index >= n || seen[index] {
                continue;
            }
            seen[index] = true;
            let mut by_descriptor: BTreeMap<u32, (AfncSpawn, Vec<(u32, usize)>)> = BTreeMap::new();
            for &c in &scene.nodes[index].children {
                if c >= n {
                    continue;
                }
                parent[c] = Some(index);
                match scene.nodes[c].spawn {
                    Some(s) => by_descriptor.entry(s.description).or_insert_with(|| (s.schedule, Vec::new())).1.push((s.serial, c)),
                    None => load_kids[index].push(c),
                }
                stack.push(c);
            }
            slots[index] = by_descriptor
                .into_values()
                .map(|(schedule, mut pool)| {
                    pool.sort_unstable();
                    SpawnSlot { schedule, pool: pool.into_iter().map(|p| p.1).collect() }
                })
                .collect();
        }
        Self { parent, load_kids, slots }
    }
}

impl AnimationSimulation {
    fn new(scene: &AfncScene, tree: &Tree, start: AnimationStart) -> Self {
        let nodes = scene.nodes.iter().map(NodeState::fresh).collect();
        let mut simulation = Self { nodes, random: ExeRandom::new(0), frames_done: 0, parent: tree.parent.clone() };
        if scene.root_index < scene.nodes.len() {
            simulation.construct(scene, tree, scene.root_index, ROOT_ARGUMENTS);
            // The scene's first spawn pass runs before the game starts any motion.
            simulation.spawn_pass(scene, tree);
        }
        if let AnimationStart::Tag { tag, motion } = start {
            let mut hit = Vec::new();
            simulation.subtree(scene.root_index, &mut hit);
            for index in hit {
                if tag == ANY_TAG || scene.nodes[index].duration_or_tag == tag {
                    let progress = &scene.nodes[index].animation;
                    if let Some(m) = progress.lookup(motion, simulation.nodes[index].motion, true) {
                        simulation.set_motion(scene, index, m, false);
                    }
                }
            }
        }
        simulation
    }

    /// Node ctor `0x12a6320`: fresh state with `arguments`, the Cor's descriptors (`0x12c3400`), then
    /// `setMotion(lookup(-1), 1)`, then the init and post Moms, all on the shared RNG. The
    /// game-made children follow.
    fn construct(&mut self, scene: &AfncScene, tree: &Tree, index: usize, arguments: CopyArguments) {
        let node = &scene.nodes[index];
        let mut node_state = NodeState::fresh(node);
        node_state.alive = true;
        node_state.out.alive = true;
        node_state.arguments = arguments;
        node_state.out.material = node_state.material;
        node_state.kids.clone_from(&tree.load_kids[index]);
        node_state.descriptors = tree.slots[index].iter().map(|s| DescriptorState::new(s.schedule, 0.0, &mut self.random)).collect();
        self.nodes[index] = node_state;
        if let Some(m) = node.animation.lookup(DEFAULT_MOTION_LOOKUP, 0, false) {
            self.set_motion(scene, index, m, true);
        }
        let seeds = arguments.seeds(node.index as i32);
        let initial = node.animation.initial.iter().map(|t| self.new_state(scene, index, t, seeds)).collect();
        let post = node.animation.post.iter().map(|t| self.new_state(scene, index, t, seeds)).collect();
        self.nodes[index].initial = initial;
        self.nodes[index].post = post;
        for c in tree.load_kids[index].clone() {
            self.construct(scene, tree, c, ROOT_ARGUMENTS);
        }
    }

    /// Spawn pass `0x12a4f70`: pre-order over live nodes; each node's Cor update `0x12c2d70`
    /// runs its descriptors in slot order before the walk enters its children, so copies made
    /// here run their own descriptors in the same pass.
    fn spawn_pass(&mut self, scene: &AfncScene, tree: &Tree) {
        let mut stack = vec![scene.root_index];
        while let Some(p) = stack.pop() {
            if !self.nodes[p].alive {
                continue;
            }
            let now = self.nodes[p].out.clock;
            for d in 0..self.nodes[p].descriptors.len() {
                let random = &mut self.random;
                let n = self.nodes[p].descriptors[d].check(now, random);
                if n > 0 {
                    self.spawn(scene, tree, p, d, n);
                }
            }
            stack.extend(self.nodes[p].kids.iter().rev());
        }
    }

    /// Spawner `0x12c3700`: `n` events of `count` copies each, every copy a node ctor linked at
    /// the end of the parent's list. Copies past the expanded pool are not made.
    fn spawn(&mut self, scene: &AfncScene, tree: &Tree, p: usize, d: usize, n: u32) {
        let q = self.nodes[p].descriptors[d].schedule;
        for _ in 0..n {
            let count = if q.count > 0 {
                if q.count_max > q.count { self.random.int_range(q.count, q.count_max) } else { q.count }
            } else {
                1
            }
            .unsigned_abs();
            for k in 0..count {
                let descriptor = &mut self.nodes[p].descriptors[d];
                let serial = descriptor.serial;
                descriptor.serial += 1;
                let elapsed = descriptor.elapsed;
                let Some(&index) = tree.slots[p][d].pool.get(serial as usize) else { continue };
                self.nodes[p].kids.push(index);
                self.construct(scene, tree, index, CopyArguments { elapsed, count, k, serial });
            }
        }
    }

    /// `0x12a7370` from `start`: the node, its subtree, then its later siblings' subtrees.
    fn walk_from(&self, tree: &Tree, root: usize, start: usize, out: &mut Vec<usize>) {
        let siblings: &[usize] = match tree.parent.get(start).copied().flatten() {
            Some(p) => &self.nodes[p].kids,
            None => std::slice::from_ref(&root),
        };
        let position = siblings.iter().position(|&c| c == start).unwrap_or(0);
        for &s in &siblings[position..] {
            self.subtree(s, out);
        }
    }

    fn subtree(&self, index: usize, out: &mut Vec<usize>) {
        let mut stack = vec![index];
        while let Some(i) = stack.pop() {
            let Some(node_state) = self.nodes.get(i) else { continue };
            if !node_state.alive {
                continue;
            }
            out.push(i);
            stack.extend(node_state.kids.iter().rev());
        }
    }

    /// `0x12a3c00` then `0x12a3ca0`: the first live node with record id `id`, pre-order from the
    /// afb's root (each afb instance has its own root, so the search stays in the file).
    fn find_record(&self, scene: &AfncScene, id: i32) -> Option<usize> {
        let mut order = Vec::new();
        self.subtree(scene.root_index, &mut order);
        order.into_iter().find(|&i| scene.nodes[i].duration_or_tag == id)
    }

    /// A Mom's ctor on node `index`.
    fn new_state(&mut self, scene: &AfncScene, index: usize, track: &AnimationTrack, seeds: [i32; 2]) -> AnimationState {
        // `0x13258e0`: no `300` resource sets flag `0x2` before the roll.
        if let AnimationTrack::ModelTextureChange(t) = track {
            if texture_change_list(&scene.nodes[index], t.resource_preference).is_none() {
                return AnimationState::Other;
            }
            let (low, high) = texture_change_range(t);
            return AnimationState::TextureChange(if t.random { int_range_raw(&mut self.random, low, high.wrapping_add(1)) } else { 0 });
        }
        // `0x13460e0`: the texture count it rolls in comes from the node's first `300`.
        if let AnimationTrack::Pattern(t) = track {
            let node = &scene.nodes[index];
            return AnimationState::Pattern(PatternState::new(t, &mut self.random, texture_count_reported(node, 0), texture_list_length(node, 0)));
        }
        if let AnimationTrack::EssenceSet(t) = track {
            self.essence_set_constructor(scene, index, t);
            return AnimationState::Other;
        }
        let AnimationTrack::Material(m) = track else { return AnimationState::new(track, seeds, &mut self.random) };
        let secondary = m.secondary.and_then(|id| self.material_lookup(scene, index, id));
        let material = self.nodes[index].material;
        let mut environment = MaterialEnvironment { seeds, step: self.nodes[index].rate, random: &mut self.random, material: material.unwrap_or(OPAQUE_WHITE) };
        AnimationState::Material(MaterialState::new(m, material, secondary, &mut environment))
    }

    /// `MomEssenceSet` ctor `0x14f5cc0`: sets the index of the node's resource of type `P+0`
    /// (`0x12ad5b0`) once. Only `EscTexture` (`300`) lists are modelled, the only type retail
    /// stages use (16 tracks, all mode `0` with index `-1`); mode `2`'s clock-keyed update
    /// (`0x14f6000`) is used by none and is not run.
    fn essence_set_constructor(&mut self, scene: &AfncScene, index: usize, t: &AnimationEssenceSetTrack) {
        if t.resource_type != TEXTURE_RESOURCE_TYPE {
            return;
        }
        let node = &scene.nodes[index];
        let Some(slot) = texture_slot(node, t.resource_preference) else { return };
        // vfunc `+0xc` (`0x12c1920`): the list's entry count.
        let count = texture_list_length(node, slot);
        let serial = self.nodes[index].arguments.serial as i32;
        let pick = match t.mode {
            essence_mode::FIXED if t.index != RANDOM_ESSENCE_INDEX => Some(t.index),
            essence_mode::FIXED => (count != 0).then(|| self.random.randint(count as i32 - 1)),
            essence_mode::COPY_SERIAL => Some(essence_serial_index(serial, t.index, count)),
            essence_mode::NODE_CLOCK => Some(0),
            _ => None,
        };
        // vfunc `+4` (`0x1331490`): ignored at or past the count.
        if let Some(i) = pick
            && (i as u32) < count
            && let Some(r) = self.nodes[index].uv.result.get_mut(slot)
        {
            r.texture = Some(i);
        }
    }

    /// `MomMaterial`'s secondary lookup: `id < 0` the parent, else the first live node with
    /// that id in a pre-order walk from the root (`0x12a3ca0`). `None` finds no node;
    /// `Some(None)` finds one without a material.
    #[allow(clippy::option_option, reason = "no node, a node without a material, a node with one")]
    fn material_lookup(&self, scene: &AfncScene, index: usize, id: i32) -> Option<Option<usize>> {
        let n = if id < 0 {
            self.parent.get(index).copied().flatten()?
        } else {
            let mut all = Vec::new();
            self.subtree(scene.root_index, &mut all);
            all.into_iter().find(|&n| scene.nodes[n].duration_or_tag == id)?
        };
        Some(self.nodes[n].material.is_some().then_some(n))
    }

    /// `0x12a69a0`.
    fn set_motion(&mut self, scene: &AfncScene, index: usize, motion: usize, from_constructor: bool) {
        let progress: &AnimationProgram = &scene.nodes[index].animation;
        let seeds = self.nodes[index].arguments.seeds(scene.nodes[index].index as i32);
        let old_flags = progress.motions.get(self.nodes[index].motion).map_or(0, |r| r.flags);
        let record = progress.motions.get(motion);
        let animations = record.map(|r| r.tracks.iter().map(|t| self.new_state(scene, index, t, seeds)).collect()).unwrap_or_default();
        let node_state = &mut self.nodes[index];
        // `MomMotionSet`'s dtor `0x14f2da0` sets flag `0x20` on the node's `400` whatever its
        // target; one with no entries never looked it up.
        let old = progress.motions.get(node_state.motion).map_or(&[][..], |r| &r.tracks);
        if old.iter().zip(&node_state.animations).any(|(t, s)| matches!((t, s), (AnimationTrack::MotionSet(m), AnimationState::MotionSet(_)) if !m.entries.is_empty()))
            && let Some(c) = node_state.uv.motion[0].as_mut()
        {
            c.off = true;
        }
        node_state.motion = motion;
        if record.is_some_and(|r| r.flags & motion_flag::RESETS_CLOCK != 0) {
            node_state.out.motion_clock = 0.0;
        }
        node_state.animations = animations;
        if !from_constructor {
            let mode = record.map_or(0, |r| r.carry_mode);
            if mode == carry_mode::DROP {
                node_state.carry = None;
            } else {
                let c = match node_state.carry {
                    None => node_state.local,
                    Some(_) if old_flags & motion_flag::OVERWRITES_CARRY != 0 => node_state.local,
                    Some(c) => multiply(&c, &node_state.local),
                };
                node_state.carry = Some(if mode == carry_mode::TRANSLATION_ONLY { translation_only(&c) } else { c });
            }
        }
        node_state.out.motion_id = record.map(|r| r.id);
    }

    fn request(&mut self, scene: &AfncScene, index: usize, motion: usize, updating: usize, deferred: &mut Vec<(usize, usize)>) {
        if index == updating {
            deferred.push((index, motion));
        } else {
            self.set_motion(scene, index, motion, false);
        }
    }

    /// `0x14c94e0`: `MomChangeState` actions (and `MomMotionSet` entry actions, via `0x40b87a`).
    fn run_actions(&mut self, scene: &AfncScene, tree: &Tree, actions: &[[i32; ACTION_FIELDS]], index: usize, deferred: &mut Vec<(usize, usize)>) {
        for a in actions {
            if a[action_field::TYPE] != SET_MOTION_ACTION {
                continue;
            }
            let (scope, tag, high, low) = (a[action_field::SCOPE], a[action_field::TAG], a[action_field::HIGHEST_MOTION], a[action_field::LOWEST_MOTION]);
            let motion = if low >= 0 { self.random.int_range(low, high) } else { high };
            let parent = tree.parent[index];
            let direct = |simulation: &mut Self, n: usize, deferred: &mut Vec<(usize, usize)>| {
                if let Some(m) = scene.nodes[n].animation.lookup(motion, simulation.nodes[n].motion, true) {
                    simulation.request(scene, n, m, index, deferred);
                }
            };
            let start = match scope {
                action_scope::CHILDREN => self.nodes[index].kids.first().copied(),
                action_scope::SIBLINGS => parent.and_then(|p| self.nodes[p].kids.first().copied()),
                action_scope::SCENE => Some(scene.root_index),
                action_scope::THIS_NODE => {
                    direct(self, index, deferred);
                    None
                }
                action_scope::PARENT => {
                    if let Some(p) = parent {
                        direct(self, p, deferred);
                    }
                    None
                }
                _ => None,
            };
            if let Some(s) = start {
                let mut hit = Vec::new();
                self.walk_from(tree, scene.root_index, s, &mut hit);
                for n in hit {
                    if tag == ANY_TAG || scene.nodes[n].duration_or_tag == tag {
                        direct(self, n, deferred);
                    }
                }
            }
        }
    }

    /// The current resource's length (`0x14b4220` → `0x14b4540`): its `_frameNumber`, `0`
    /// without one.
    fn motion_length(&self, scene: &AfncScene, index: usize, slot: Option<usize>) -> f32 {
        let Some(k) = slot else { return 0.0 };
        let (Some(list), Some(c)) = (scene.nodes[index].motion_resource[k].as_ref(), self.nodes[index].uv.motion[k]) else { return 0.0 };
        list.get(c.motion).copied().flatten().and_then(|i| scene.uvc(i)).map_or(0.0, |u| u.frame_number as f32)
    }

    /// `MomMotionSet` start `0x14f3c30`: leaves the current entry and starts the next.
    #[allow(clippy::too_many_arguments, reason = "the sim, the Mom and its state")]
    fn motion_set_start(&mut self, scene: &AfncScene, tree: &Tree, index: usize, t: &AnimationMotionSetTrack, s: &mut MotionSetState, seeds: [i32; 2], deferred: &mut Vec<(usize, usize)>) {
        let n = t.entries.len();
        if s.started && !t.entries[s.entry].actions.is_empty() {
            self.run_actions(scene, tree, &t.entries[s.entry].actions, index, deferred);
        }
        if t.order == motion_set_order::IN_TURN && s.started {
            if s.index + 1 == n {
                if s.playlist_repeat == 0 {
                    // `0x14f4460` also flags the `400`/`600`/`401` `0x10`, which nothing drawn reads.
                    s.stopped = true;
                    return;
                }
                if s.playlist_repeat > 0 {
                    s.playlist_repeat -= 1;
                }
                s.index = 0;
            } else {
                s.index += 1;
            }
        }
        // `0x14f3ba0`.
        if t.order == motion_set_order::RANDOM_EACH_TIME || (t.order == motion_set_order::ONE_RANDOM_ENTRY && !s.started) {
            s.index = match t.random {
                motion_set_random::NODE_SEED => usize::from(SEED_TABLE[(seeds[0] & SEED_TABLE_INDEX_MASK) as usize]) % n,
                motion_set_random::PARAMETER_SEED => usize::from(SEED_TABLE[(seeds[1] & SEED_TABLE_INDEX_MASK) as usize]) % n,
                motion_set_random::GENERATOR => self.random.randint(n as i32 - 1) as usize,
                _ => s.index,
            };
        }
        s.blend_from = t.entries[s.entry].blend_from;
        s.entry = s.index;
        let e = &t.entries[s.entry];
        let slot = motion_set_slot(t.target);
        let count = slot.and_then(|k| scene.nodes[index].motion_resource[k].as_ref()).map_or(0, Vec::len);
        let motion = if e.motion == RANDOM_MOTION {
            if count != 0 { self.random.randint(count as i32 - 1) } else { 0 }
        } else if t.star && e.motion == COPY_INDEX_MOTION {
            // `0x132c811`: `star::MomMotionSet` only, the node's copy index.
            self.nodes[index].arguments.k as i32
        } else {
            e.motion
        };
        if let Some(c) = slot.and_then(|k| self.nodes[index].uv.motion[k].as_mut()) {
            c.set_motion(motion, e.parameter, count);
        }
        s.speed = e.speed;
        let length = self.motion_length(scene, index, slot);
        let mut time;
        if s.speed >= 0.0 {
            #[allow(clippy::float_cmp, reason = "exe compares the -1 sentinel exactly")]
            let random_start = e.start == RANDOM_START;
            time = if random_start { self.random.range(0.0, length) } else { e.start };
            if time < 0.0 {
                time = 0.0;
            }
            s.rs = if e.wrap_from_edge { 0.0 } else { time };
            s.end = if e.end < 0.0 { length } else { e.end };
        } else {
            time = e.start;
            if time < 0.0 {
                time = length;
            }
            s.rs = if e.wrap_from_edge { length } else { time };
            s.end = if e.end < 0.0 { 0.0 } else { e.end };
        }
        s.time = time;
        s.repeats = e.repeat;
        s.loop_hold = e.loop_hold;
        s.end_hold = e.end_hold;
        s.blend_t = 0.0;
        s.blending = t.blend;
        // The random cut is `trunc(0.0)` (`0x12a7fd0`, no draw), so only a negative count changes.
        if e.random_repeat && s.repeats < 0 {
            s.repeats = 0;
            s.time = s.end;
        }
    }

    /// `MomMotionSet` update `0x14f2f20`.
    #[allow(clippy::too_many_arguments, reason = "the sim, the Mom and its state")]
    fn motion_set_update(&mut self, scene: &AfncScene, tree: &Tree, index: usize, t: &AnimationMotionSetTrack, s: &mut MotionSetState, step: f32, seeds: [i32; 2], deferred: &mut Vec<(usize, usize)>) {
        // No entries: flag `0x2` in the ctor, so it never runs.
        if t.entries.is_empty() {
            return;
        }
        let slot = motion_set_slot(t.target);
        let mut run = true;
        if !s.started {
            self.motion_set_start(scene, tree, index, t, s, seeds, deferred);
            s.started = true;
        } else if s.stopped {
            run = false;
        } else {
            s.time += s.speed * step;
        }
        if run {
            let e = &t.entries[s.entry];
            let forward = s.speed >= 0.0;
            if s.repeats != 0 {
                let past = if forward { s.time > s.end } else { s.end > s.time };
                if past {
                    if s.loop_hold > 0.0 {
                        s.loop_hold -= step;
                        s.time = s.end;
                    } else {
                        let span = (s.end - s.rs).abs();
                        s.time = if forward { s.time - span } else { s.time + span };
                        if s.repeats > 0 {
                            s.repeats -= 1;
                        }
                        s.loop_hold = e.loop_hold;
                    }
                }
            } else {
                #[allow(clippy::float_cmp, reason = "exe compares exactly")]
                let done = if forward { s.time > s.end || s.rs == s.end } else { s.end > s.time };
                if done {
                    s.time = s.end;
                    if s.end_hold > 0.0 {
                        s.end_hold -= step;
                    } else if t.order != motion_set_order::ONE_RANDOM_ENTRY {
                        self.motion_set_start(scene, tree, index, t, s, seeds, deferred);
                    }
                }
            }
            // `setTime` (`0x14b4730`); the matrix (`P+0x18`) is `-1` in every retail file.
            let (time, end) = (s.time, s.end);
            #[allow(clippy::float_cmp, reason = "exe compares exactly")]
            let holding = (s.loop_hold > 0.0 || s.repeats == 0) && time == end;
            let rate = if s.stopped || holding { 0.0 } else { s.speed * step };
            if let Some(c) = slot.and_then(|k| self.nodes[index].uv.motion[k].as_mut()) {
                c.time = time;
                c.rate = rate;
                c.until = end;
            }
            s.elapsed += step;
        } else if let Some(c) = slot.and_then(|k| self.nodes[index].uv.motion[k].as_mut()) {
            c.rate = 0.0;
        }
        // The blend goes to the `400` whatever the target, which is then switched back on.
        if let Some(c) = self.nodes[index].uv.motion[0].as_mut() {
            c.blend = None;
            if s.blending {
                c.blend = Some(EscapeBlend { frame: s.blend_from, weight: s.blend_t });
                s.blend_t += s.blend_rate * step;
                if s.blend_t > 1.0 {
                    c.blend = None;
                    s.blending = false;
                }
            }
            c.off = false;
        }
    }

    fn run_list(&mut self, scene: &AfncScene, tree: &Tree, index: usize, list: u8, targets: &mut Targets, deferred: &mut Vec<(usize, usize)>) {
        let node = &scene.nodes[index];
        let arguments = self.nodes[index].arguments;
        let seeds = arguments.seeds(node.index as i32);
        let tracks: &[AnimationTrack] = match list {
            track_list::INITIAL => &node.animation.initial,
            track_list::MOTION => node.animation.motions.get(self.nodes[index].motion).map_or(&[][..], |r| &r.tracks),
            _ => &node.animation.post,
        };
        let mut states = std::mem::take(match list {
            track_list::INITIAL => &mut self.nodes[index].initial,
            track_list::MOTION => &mut self.nodes[index].animations,
            _ => &mut self.nodes[index].post,
        });
        if list == track_list::MOTION && !states.is_empty() {
            self.nodes[index].local = IDENTITY;
        }
        for (ti, (t, state)) in tracks.iter().zip(&mut states).enumerate() {
            let mut accumulated = IDENTITY;
            // Every Mom reads `+0xd0` when it runs, so an earlier `MomTimeRate` already applies.
            let step = self.nodes[index].rate;
            let wrote = match (t, state) {
                (AnimationTrack::Matrix(m), AnimationState::Matrix(s)) => s.update(m, seeds, step, &mut self.random, targets, &mut accumulated),
                (AnimationTrack::Goal(g), AnimationState::Goal(s)) => s.update(g, step, &mut self.random, targets, &mut accumulated),
                (AnimationTrack::ChangeState(c), AnimationState::Change(s)) => {
                    if s.update(c, step) {
                        self.run_actions(scene, tree, &c.actions, index, deferred);
                    }
                    false
                }
                // `0x14eab40`: needs the world matrix and the camera, so the sim only records
                // where it ran ([`AnimationNodeOut::world_operation`]); it always reports a write.
                (AnimationTrack::TurnCamera(c), _) => {
                    if matches!(c.mode, turn_camera_mode::MINIMAL_ROTATION | turn_camera_mode::UP_BASIS) && self.nodes[index].world_pre.is_none() {
                        self.nodes[index].world_pre = Some((WorldOperationKind::Turn { mode: c.mode, distance: c.distance }, targets.node));
                        targets.node = IDENTITY;
                    }
                    true
                }
                // `0x14e3ef0`: also a world-space Mom. Its output only feeds the carried matrix
                // (no `105` node carries), so it is taken from the relative matrix.
                (AnimationTrack::MatrixErase(e), _) => {
                    if e.rotation || e.axes.contains(&true) {
                        accumulated = matrix_erase(&targets.node, *e).1;
                        if self.nodes[index].world_pre.is_none() {
                            self.nodes[index].world_pre = Some((WorldOperationKind::Erase(*e), targets.node));
                            targets.node = IDENTITY;
                        }
                        true
                    } else {
                        false
                    }
                }
                // `0x1324560`: world-space like `105`; it reports a write and outputs old⁻¹ × new.
                (AnimationTrack::MatrixErase2(e), _) => {
                    if e.rotation || e.translation.contains(&true) || e.scale.contains(&true) {
                        let n = matrix_erase2(&targets.node, *e);
                        accumulated = multiply(&inverse(&targets.node), &n);
                        if self.nodes[index].world_pre.is_none() {
                            self.nodes[index].world_pre = Some((WorldOperationKind::Erase2(*e), targets.node));
                            targets.node = IDENTITY;
                        }
                        true
                    } else {
                        false
                    }
                }
                // `0x1325220`: overwrites the world matrix (so any world op before it is moot) and
                // never reports a write.
                (AnimationTrack::MultiCoordinate(c), _) => {
                    // The bone index is offset by the copy serial (`+0xe4`).
                    let kind = WorldOperationKind::Coordinate { coordinate_id: c.coordinate_id, index: c.index.wrapping_add(arguments.serial as i32), translation_only: c.translation_only };
                    self.nodes[index].world_pre = Some((kind, IDENTITY));
                    targets.node = IDENTITY;
                    false
                }
                // `0x14f1710`/`0x14f1bf0`: a local pre-translation of the node matrix and the output.
                (AnimationTrack::PlaceLinear(p), _) => {
                    let t = translation(place_linear_offset(p, arguments.count, arguments.k));
                    targets.node = multiply(&targets.node, &t);
                    accumulated = multiply(&accumulated, &t);
                    true
                }
                // `0x12c5f20`: the copy's entry matrix, picked once (modes `0`..`3`) or every frame.
                (AnimationTrack::PlaceIndividual(p), AnimationState::PlaceIndividual(m)) if !p.entries.is_empty() => {
                    let t = if let Some(t) = *m {
                        t
                    } else {
                        let i = place_individual_index(p, arguments.serial, seeds, &mut self.random);
                        let t = place_individual_local(&p.entries[i]);
                        if p.mode <= place_individual_mode::ONE_ROLL {
                            *m = Some(t);
                        }
                        t
                    };
                    targets.node = multiply(&targets.node, &t);
                    accumulated = multiply(&accumulated, &t);
                    true
                }
                // `0x14b1a90` mode `0`: until found, a pre-order search from the root for the
                // record id each frame. The find overwrites the world with the target's (so every
                // Mom before it this frame is moot) and repoints `+0x64`, which every later world
                // reset reads. A translation-only find also outputs the target's rotation, which
                // only reaches a carry; that is not modelled (no world matrices in the sim).
                (AnimationTrack::Coordinate(c), AnimationState::Coordinate(done)) => {
                    let i = if arguments.count > 1 && (arguments.k as usize) < c.entries.len() { arguments.k as usize } else { 0 };
                    if !*done
                        && let Some(e) = c.entries.get(i)
                        && e.mode == TARGET_NODE_MATRIX
                        && let Some(f) = self.find_record(scene, e.id)
                    {
                        *done = true;
                        let node_state = &mut self.nodes[index];
                        node_state.coordinate = Some(f);
                        node_state.coordinate_translation_only = e.translation_only;
                        node_state.world_pre = None;
                        targets.node = IDENTITY;
                    }
                    false
                }
                (AnimationTrack::PlaceFan(p), _) => {
                    let t = place_fan_local(p, arguments.count, arguments.k);
                    targets.node = multiply(&targets.node, &t);
                    accumulated = multiply(&accumulated, &t);
                    true
                }
                // The UV Moms fetch the node's first three `300` resources and stay off without one.
                (AnimationTrack::UvScroll(u), AnimationState::UvScroll(s)) => {
                    let layered = matches!(node.kind, AfncNodeKind::Model(_));
                    s.update(u, step, &mut self.nodes[index].uv, layered, node.textures.min(UV_TEXTURES_LIMIT) as usize);
                    false
                }
                (AnimationTrack::UvSet(u), AnimationState::UvSet(s)) => {
                    s.update(u, step, &mut self.nodes[index].uv, node.textures.min(UV_TEXTURES_LIMIT) as usize);
                    false
                }
                (AnimationTrack::Pattern(p), AnimationState::Pattern(s)) => {
                    s.update(p, step, &mut self.nodes[index].uv, node.textures.min(UV_TEXTURES_LIMIT) as usize);
                    false
                }
                // `0x14efcd0`: the node's material colour, blended over what the Moms before left.
                (AnimationTrack::Material(m), AnimationState::Material(s)) => {
                    let secondary = m.secondary.and_then(|id| self.material_lookup(scene, index, id));
                    let base = self.nodes[index].material.unwrap_or(OPAQUE_WHITE);
                    let nodes = &self.nodes;
                    let mut environment = MaterialEnvironment { seeds, step, random: &mut self.random, material: base };
                    if let Some((c, own)) = s.update(m, secondary, |n| nodes[n].material, &mut environment) {
                        let source_interlocked = m.secondary.and_then(|_| s.secondary).filter(|&src| {
                            self.nodes.get(src).is_some_and(|n| n.out.interlocked.is_some() || n.out.interlocked_secondary.is_some())
                        });
                        self.nodes[index].material = Some(c);
                        self.nodes[index].out.interlocked_secondary = source_interlocked.map(|source| InterlockedSecondary {
                            source,
                            own,
                            base,
                            operation: m.secondary_operation,
                            mask: m.mask,
                        });
                        // `0x14efe28`: target `0` only (`0xa` also sets the screen colour).
                        if m.target == material_target::MATERIAL {
                            self.nodes[index].alpha_flag = c >> 24 != OPAQUE_ALPHA;
                        }
                    }
                    false
                }
                // `0x14f07d0`: needs the world matrix (node `+0xc4`) and the camera, so the sim
                // records where it ran; the ctor leaves it off without a material resource.
                (AnimationTrack::MaterialInterlocked(_), _) => {
                    let node_state = &mut self.nodes[index];
                    if let Some(base) = node_state.material {
                        let relative = node_state.world_pre.as_ref().map_or(targets.node, |(_, pre)| multiply(pre, &targets.node));
                        node_state.out.interlocked = Some(Interlocked { relative, base, list, motion: node_state.motion, track: ti });
                    }
                    false
                }
                // `0x1325b50`: reads the motion clock before this frame's clock pass.
                (AnimationTrack::ModelTextureChange(t), AnimationState::TextureChange(offset)) => {
                    let node_state = &mut self.nodes[index];
                    if let Some(s) = texture_change_swap(node, t, *offset, node_state.out.motion_clock) {
                        apply_texture_swap(&mut node_state.texture_swaps, s);
                    }
                    false
                }
                // `0x14f7ae0` mode `0`: each value goes to `params[id]` of the target nodes.
                (AnimationTrack::SendParameter(p), AnimationState::SendParameter(Some(s))) => {
                    let mut sent = None;
                    s.update(p, step, &mut self.random, |v| sent = Some(v));
                    if let Some(v) = sent
                        && p.mode == NODE_PARAMETER_MODE
                        && let Ok(id) = usize::try_from(p.parameter)
                        && id < NODE_PARAMETERS
                    {
                        let first = self.nodes[index].kids.first().copied();
                        let targets: [Option<usize>; 2] = match p.target {
                            send_parameter_target::FIRST_CHILD => [first, None],
                            send_parameter_target::THIS_NODE => [Some(index), None],
                            send_parameter_target::PARENT => [tree.parent[index], None],
                            send_parameter_target::THIS_NODE_AND_FIRST_CHILD => [Some(index), first],
                            _ => [None, None],
                        };
                        for n in targets.into_iter().flatten() {
                            self.nodes[n].parameters[id] = Some(v);
                        }
                    }
                    false
                }
                (AnimationTrack::MotionSet(m), AnimationState::MotionSet(s)) => {
                    self.motion_set_update(scene, tree, index, m, s, step, seeds, deferred);
                    false
                }
                (AnimationTrack::TimeRate(r), AnimationState::TimeRate(s)) => {
                    if !s.disabled {
                        self.nodes[index].rate *= r.rate;
                        if r.count > 0 {
                            s.updates += 1;
                            s.disabled = s.updates >= r.count;
                        }
                    }
                    false
                }
                _ => false,
            };
            if list == track_list::MOTION && wrote {
                let l = self.nodes[index].local;
                self.nodes[index].local = multiply(&l, &accumulated);
            }
        }
        let slot = match list {
            track_list::INITIAL => &mut self.nodes[index].initial,
            track_list::MOTION => &mut self.nodes[index].animations,
            _ => &mut self.nodes[index].post,
        };
        *slot = states;
        // `0x12a5d60`: the deferred setMotion calls aimed at this node.
        for (n, m) in deferred.drain(..) {
            self.set_motion(scene, n, m, false);
        }
    }

    /// One game frame: the spawn pass `0x12a4f70`, the update pass `0x12a4cb0` (`0x12a3090` then
    /// `0x12a3330` per node, pre-order) and the clock pass `0x12a4e30`.
    fn update(&mut self, scene: &AfncScene, tree: &Tree) {
        self.spawn_pass(scene, tree);
        let mut order = Vec::new();
        self.subtree(scene.root_index, &mut order);
        let mut deferred = Vec::new();
        let mut update_position = vec![usize::MAX; self.nodes.len()];
        for (k, &i) in order.iter().enumerate() {
            update_position[i] = k;
        }
        for &index in &order {
            // `0x14b2c90`: the camera seeds its eye/target matrices from the linked nodes' worlds
            // before its Moms run; a node later in the walk still holds last frame's world.
            if let AfncNodeKind::Camera(c) = &scene.nodes[index].kind {
                let link = |id: i32| {
                    if id < 0 {
                        return None;
                    }
                    let n = order.iter().copied().find(|&n| scene.nodes[n].duration_or_tag == id)?;
                    Some(CameraLink { node: n, current: update_position[n] <= update_position[index] })
                };
                self.nodes[index].out.camera_link = [link(c.eye.id), link(c.target.id)];
            }
            // `0x12a4cb0`: the parent's step.
            let step = tree.parent[index].map_or(1.0, |p| self.nodes[p].child_rate);
            {
                let node_state = &mut self.nodes[index];
                node_state.rate = step;
                node_state.world_pre = None;
                node_state.out.interlocked = None;
                node_state.out.interlocked_secondary = None;
            }
            let mut targets = Targets { node: self.nodes[index].carry.unwrap_or(IDENTITY), camera: [IDENTITY; 2], object: IDENTITY };
            self.run_list(scene, tree, index, track_list::INITIAL, &mut targets, &mut deferred);
            self.run_list(scene, tree, index, track_list::MOTION, &mut targets, &mut deferred);
            self.run_list(scene, tree, index, track_list::POST, &mut targets, &mut deferred);
            if let AfncNodeKind::TimeRate(specification) = &scene.nodes[index].kind {
                self.time_rate_children(specification, index, step);
            }
            let node_state = &mut self.nodes[index];
            node_state.child_rate = node_state.rate;
            node_state.out.uv = node_state.uv;
            node_state.out.material = node_state.material;
            node_state.out.alpha_flag = node_state.alpha_flag;
            if let Some((kind, pre)) = node_state.world_pre.take() {
                node_state.out.relative = multiply(&pre, &targets.node);
                node_state.out.world_operation = Some(WorldOperation { kind, pre, post: targets.node });
            } else {
                node_state.out.relative = targets.node;
                node_state.out.world_operation = None;
            }
            node_state.out.camera = [
                [targets.camera[0][0][3], targets.camera[0][1][3], targets.camera[0][2][3]],
                [targets.camera[1][0][3], targets.camera[1][1][3], targets.camera[1][2][3]],
            ];
        }
        // A node reads its coordinate parent's world when its own reset runs: this frame's when the
        // parent updated earlier in the pass. A destroyed parent hands `+0x64` back (`0x12a28d0`).
        let mut position = vec![usize::MAX; self.nodes.len()];
        for (k, &i) in order.iter().enumerate() {
            position[i] = k;
        }
        for &index in &order {
            if self.nodes[index].coordinate.is_some_and(|t| position[t] == usize::MAX) {
                self.nodes[index].coordinate = None;
            }
            let node_state = &mut self.nodes[index];
            node_state.out.coordinate = node_state.coordinate.map(|target| CoordinateParent { target, translation_only: node_state.coordinate_translation_only, lag: position[target] > position[index] });
            node_state.coordinate_translation_only = false;
        }
        // Clock pass: clock object `0x12c2cb0` adds the node's own `+0xd0` as its update left it
        // (its `MomTimeRate`s and an `SglTimeRate` curve included), so every Mom above saw the
        // clocks from before this frame; started descriptors age by the same step.
        for &index in &order {
            let node_state = &mut self.nodes[index];
            node_state.out.parameters = node_state.parameters;
            node_state.out.step = node_state.rate;
            node_state.out.clock += node_state.rate;
            node_state.out.motion_clock += node_state.rate;
            for d in &mut node_state.descriptors {
                if d.flags & descriptor_flag::SPAWNED != 0 {
                    d.elapsed += node_state.rate;
                }
            }
        }
        self.frames_done += 1;
    }

    /// `0x1321dd0` after the node's Moms: the children's step from the key curve at the node
    /// clock, held keys clamped so the children's clock meets the curve integral through them.
    fn time_rate_children(&mut self, specification: &AfncTimeRateSpecification, index: usize, saved: f32) {
        let node_state = &mut self.nodes[index];
        let Some(time_rate_node) = node_state.time_rate.as_mut() else { return };
        let (value, key) = time_rate_curve(specification, node_state.out.clock);
        node_state.rate *= value;
        if let Ok(k) = usize::try_from(key)
            && specification.keys.get(k).is_some_and(|c| c.hold)
        {
            // `0x17da798`: the integral starts from rate 1.
            let mut previous = 1.0_f32;
            let mut target = 0.0_f32;
            for c in &specification.keys[..=k] {
                target += (c.value + previous) * c.duration * 0.5;
                previous = c.value;
            }
            node_state.rate = (target - time_rate_node.accumulated).max(0.0).min(saved);
        }
        if time_rate_node.first {
            time_rate_node.first = false;
        } else {
            time_rate_node.accumulated += node_state.rate;
        }
    }

    fn frame(&self) -> AnimationFrame {
        AnimationFrame {
            frame: self.frames_done - 1,
            nodes: self.nodes.iter().map(|n| n.out).collect(),
            texture_swaps: self.nodes.iter().map(|n| n.texture_swaps.clone()).collect(),
        }
    }
}

struct Runner {
    tree: Tree,
    simulation: AnimationSimulation,
    checkpoints: BTreeMap<i64, AnimationSimulation>,
    ring: VecDeque<Rc<AnimationFrame>>,
    capacity: usize,
}

type RunnerKey = (u64, usize, usize, AnimationStart);

thread_local! {
    static RUNNERS: RefCell<HashMap<RunnerKey, Runner>> = RefCell::new(HashMap::new());
}

impl Runner {
    fn new(scene: &AfncScene, start: AnimationStart) -> Self {
        let tree = Tree::new(scene);
        let simulation = AnimationSimulation::new(scene, &tree, start);
        let per_frame = scene.nodes.len().max(1) * std::mem::size_of::<AnimationNodeOut>();
        let capacity = (FRAME_RING_BYTES / per_frame).clamp(MINIMUM_RING_FRAMES, MAXIMUM_RING_FRAMES);
        Self { tree, simulation, checkpoints: BTreeMap::new(), ring: VecDeque::new(), capacity }
    }

    fn frame(&mut self, scene: &AfncScene, k: i64) -> Rc<AnimationFrame> {
        if let Some(f) = self.ring.iter().rev().find(|f| f.frame == k) {
            return Rc::clone(f);
        }
        if k < self.simulation.frames_done {
            let (_, checkpoint) = self.checkpoints.range(..=k).next_back().expect("frame 0 checkpoint");
            self.simulation = checkpoint.clone();
            self.ring.clear();
        }
        while self.simulation.frames_done <= k {
            if self.simulation.frames_done % CHECKPOINT_FRAMES == 0 {
                self.checkpoints.entry(self.simulation.frames_done).or_insert_with(|| self.simulation.clone());
            }
            self.simulation.update(scene, &self.tree);
            if self.ring.len() >= self.capacity {
                self.ring.pop_front();
            }
            self.ring.push_back(Rc::new(self.simulation.frame()));
        }
        Rc::clone(self.ring.back().expect("frame just simulated"))
    }
}

/// Every node's Mom state after 60 Hz game frame `frame` (`frame + 1` updates; negative = 0).
#[must_use]
pub fn frame_at(scene: &AfncScene, start: AnimationStart, frame: i64) -> Rc<AnimationFrame> {
    // `uid` tells apart scenes parsed at a reused address; the node pointer tells apart clones.
    let key = (scene.uid, scene.nodes.as_ptr() as usize, scene.nodes.len(), start);
    RUNNERS.with(|r| {
        let mut r = r.borrow_mut();
        if !r.contains_key(&key) && r.len() >= MAXIMUM_RUNNERS {
            r.clear();
        }
        r.entry(key).or_insert_with(|| Runner::new(scene, start)).frame(scene, frame.max(0))
    })
}

/// True when any Mom of `progress` writes camera object `which` (`1` eye, `2` target).
#[must_use]
pub fn writes_camera_object(progress: &AnimationProgram, which: u32) -> bool {
    let hit = |t: &AnimationTrack| matches!(t, AnimationTrack::Matrix(m) if m.target == which);
    progress.initial.iter().chain(&progress.post).any(hit) || progress.motions.iter().flat_map(|m| &m.tracks).any(hit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-5)
    }


    fn rodrigues(axis: [f32; 3], degrees: f32) -> Matrix4 {
        let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let [x, y, z] = axis.map(|v| v / n);
        let (s, c) = degrees.to_radians().sin_cos();
        let t = 1.0 - c;
        [
            [t * x * x + c, t * x * y - s * z, t * x * z + s * y, 0.0],
            [t * x * y + s * z, t * y * y + c, t * y * z - s * x, 0.0],
            [t * x * z - s * y, t * y * z + s * x, t * z * z + c, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn transform(axis: [f32; 3], degrees: f32, t: [f32; 3], s: [f32; 3]) -> Matrix4 {
        multiply(&multiply(&translation(t), &rodrigues(axis, degrees)), &scale(s))
    }

    fn matrix_close(a: &Matrix4, b: &Matrix4, epsilon: f32) -> bool {
        a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < epsilon)
    }

fn scroll_track(mode: u32, layer: i32, interval: f32) -> AnimationUvScrollTrack {
        AnimationUvScrollTrack { mode, layer, interval, phase: 0.0, uv: [0.25, -0.5], end: [0.0; 2] }
    }

    #[test]
    fn uv_scroll_interval_mode_adds_fractional_steps_then_waits() {
        // Mode 1, interval 2: countdown 2 -> 1 -> 0 -> -1 (add 1x, reset to 2) ...
        let t = scroll_track(1, 0, 2.0);
        let mut s = UvScrollState::new(&t);
        let mut uv = AnimationUv::default();
        for _ in 0..2 {
            s.update(&t, 1.0, &mut uv, false, 1);
        }
        assert_eq!(uv.result[0].offset, [0.0, 0.0]);
        s.update(&t, 1.0, &mut uv, false, 1);
        assert_eq!(uv.result[0].offset, [0.25, -0.5]);
        assert_eq!(s.countdown, 2.0);
        // A half step crossing zero adds half the step.
        let mut s = UvScrollState::new(&t);
        let mut uv = AnimationUv::default();
        for _ in 0..5 {
            s.update(&t, 0.5, &mut uv, false, 1);
        }
        assert_eq!(uv.result[0].offset, [0.125, -0.25]);
        // No interval: per-step scaling.
        let t = scroll_track(1, -1, 0.0);
        let mut s = UvScrollState::new(&t);
        let mut uv = AnimationUv::default();
        s.update(&t, 2.0, &mut uv, false, 2);
        assert_eq!(uv.result[0].offset, [0.5, -1.0]);
        assert_eq!(uv.result[1].offset, [0.5, -1.0]);
        assert_eq!(uv.result[2].offset, [0.0, 0.0]);
    }

    #[test]
    #[allow(clippy::float_cmp, reason = "exact products of binary fractions")]
    fn uv_scroll_layer_on_models_is_the_material_slot() {
        let t = scroll_track(4, -1, 0.0);
        let mut s = UvScrollState::new(&t);
        let mut uv = AnimationUv::default();
        s.update(&t, 3.0, &mut uv, true, 1);
        assert!(uv.slots.iter().all(|o| *o == [0.25, -0.5]));
        assert_eq!(uv.result[0].offset, [0.0, 0.0]);
        let t = scroll_track(0, 1, 0.0);
        let mut uv = AnimationUv::default();
        UvScrollState::new(&t).update(&t, 1.0, &mut uv, true, 1);
        assert_eq!(uv.slots[0], [0.0, 0.0]);
        assert_eq!(uv.slots[1], [0.25, -0.5]);
        // Mode 3 adds once, mode 2 swings between start and end.
        let t = scroll_track(3, 0, 0.0);
        let mut s = UvScrollState::new(&t);
        let mut uv = AnimationUv::default();
        for _ in 0..4 {
            s.update(&t, 1.0, &mut uv, false, 1);
        }
        assert_eq!(uv.result[0].offset, [0.0, 0.0]);
        let t = AnimationUvScrollTrack { mode: 2, layer: 0, interval: 4.0, phase: 0.0, uv: [0.0, 0.0], end: [1.0, 2.0] };
        let mut s = UvScrollState::new(&t);
        let mut uv = AnimationUv::default();
        s.update(&t, 1.0, &mut uv, false, 1);
        assert!((uv.result[0].offset[0] - 0.5).abs() < 1e-4);
        s.update(&t, 1.0, &mut uv, false, 1);
        assert!((uv.result[0].offset[0] - 1.0).abs() < 1e-3 && (uv.result[0].offset[1] - 2.0).abs() < 1e-3);
    }

    #[test]
    fn uv_set_advances_once_per_present_target() {
        let t = AnimationUvSetTrack { target: -1, mode: 1, rectangle: [0.0, 0.0, 1.0, 1.0], speed: [0.1, 0.0], interval: 0.0, flags: 0 };
        let mut s = UvSetState::new(&t);
        let mut uv = AnimationUv::default();
        s.update(&t, 1.0, &mut uv, 2);
        assert!((uv.result[0].rectangle[0] - 0.1).abs() < 1e-6);
        assert!((uv.result[1].rectangle[0] - 0.2).abs() < 1e-6);
        assert!(!uv.result[2].rectangle_set);
        // Mode 0 with the size flags and a single target.
        let t = AnimationUvSetTrack { target: 1, mode: 0, rectangle: [0.5, 0.25, 0.5, 0.25], speed: [0.0; 2], interval: 0.0, flags: 3 };
        let mut uv = AnimationUv::default();
        UvSetState::new(&t).update(&t, 1.0, &mut uv, 2);
        assert_eq!(uv.result[1].rectangle, [0.5, 0.25, 1.0, 0.5]);
        assert!(!uv.result[0].rectangle_set);
        // Interval timer: a jump every 2 frames; flag 4 adds onto the target rect.
        let t = AnimationUvSetTrack { target: 0, mode: 1, rectangle: [0.0, 0.0, 0.5, 0.5], speed: [0.5, 0.0], interval: 2.0, flags: 4 };
        let mut s = UvSetState::new(&t);
        let mut uv = AnimationUv::default();
        s.update(&t, 1.0, &mut uv, 1);
        assert_eq!(uv.result[0].rectangle, [0.0, 0.0, 1.5, 1.5]);
        s.update(&t, 1.0, &mut uv, 1);
        assert_eq!(uv.result[0].rectangle, [0.5, 0.0, 2.5, 2.0]);
    }

    fn pattern(layout: u32, direction: u32, start: i32, looping: bool) -> AnimationPatternTrack {
        AnimationPatternTrack {
            texture: [0, 1],
            random_texture: false,
            repeat: [0, 1],
            layout,
            columns: 2,
            rows: 0,
            frames_per_cell: 1.0,
            cells: [0, 2],
            direction,
            start,
            looping,
            target_flag: 0,
            rectangles: vec![[0.0, 0.0, 0.5, 0.5], [0.5, 0.5, 1.0, 1.0]],
        }
    }

    fn run_pattern(t: &AnimationPatternTrack, frames: usize) -> Vec<(i32, [f32; 4])> {
        let mut random = ExeRandom::new(1);
        let mut s = PatternState::new(t, &mut random, 1, 2);
        let mut uv = AnimationUv::default();
        (0..frames)
            .map(|_| {
                s.update(t, 1.0, &mut uv, 1);
                (uv.result[0].texture.unwrap(), uv.result[0].rectangle)
            })
            .collect()
    }

    #[test]
    fn pattern_grid_layouts_and_hold() {
        // Rows 0 means square cells (cols), row-major for layout 0.
        let t = pattern(0, 0, 0, false);
        let f = run_pattern(&t, 8);
        assert_eq!(f[0], (0, [0.0, 0.0, 0.5, 0.5]));
        assert_eq!(f[1], (0, [0.5, 0.0, 1.0, 0.5]));
        assert_eq!(f[2], (0, [0.0, 0.5, 0.5, 1.0]));
        // Cells 0..=2 twice (repeat 0..=1), then texture 1, then hold on the last cell.
        let cells: Vec<i32> = f.iter().map(|(_, r)| (r[0] * 2.0) as i32 + (r[1] * 4.0) as i32).collect();
        assert_eq!(cells, [0, 1, 2, 0, 1, 2, 0, 1]);
        assert_eq!(f[6].0, 1);
        let long = run_pattern(&t, 20);
        assert_eq!(*long.last().unwrap(), (1, [0.0, 0.5, 0.5, 1.0]));
        // Column-major for layout 1, reversed direction starts from its start cell.
        let t = pattern(1, 1, 2, true);
        let f = run_pattern(&t, 2);
        assert_eq!(f[0].1, [0.5, 0.0, 1.0, 0.5]);
        assert_eq!(f[1].1, [0.0, 0.5, 0.5, 1.0]);
        // Table layout clamps the last cell to the table and falls back to the full rect.
        let mut t = pattern(2, 0, 0, true);
        t.cells = [0, 5];
        let f = run_pattern(&t, 3);
        assert_eq!(f[0].1, [0.0, 0.0, 0.5, 0.5]);
        assert_eq!(f[1].1, [0.5, 0.5, 1.0, 1.0]);
        assert_eq!(f[2].1, [0.0, 0.0, 0.5, 0.5]);
    }

    #[test]
    fn inverse_undoes_transform_and_singular_gives_identity() {
        let m = transform([1.0, 2.0, -0.5], 37.0, [3.0, -4.0, 12.0], [2.0, 0.5, 1.5]);
        assert!(matrix_close(&multiply(&inverse(&m), &m), &IDENTITY, 1e-5));
        assert!(matrix_close(&multiply(&m, &inverse(&m)), &IDENTITY, 1e-5));
        let mut flat = IDENTITY;
        flat[2][2] = 0.0;
        assert_eq!(inverse(&flat), IDENTITY);
    }

    #[test]
    fn quaternion_of_covers_every_branch() {
        // Trace >= 0, then each largest-diagonal branch (180 degree turns about X, Y and Z).
        for (axis, degrees) in [([0.0, 0.0, 1.0], 90.0), ([1.0, 0.0, 0.0], 180.0), ([0.0, 1.0, 0.0], 180.0), ([0.0, 0.0, 1.0], 180.0), ([1.0, 1.0, 0.2], 160.0)] {
            let r = rodrigues(axis, degrees);
            let [x, y, z, w] = quaternion_of(&r);
            assert!(((x * x + y * y + z * z + w * w).sqrt() - 1.0).abs() < 1e-5);
            let back = matrix_erase2(&r, AnimationMatrixErase2Track::default());
            assert!(matrix_close(&back, &r, 1e-5), "{axis:?} {degrees}");
        }
        // The trace branch's sign: +90 degrees about Z.
        let [_, _, z, w] = quaternion_of(&rodrigues([0.0, 0.0, 1.0], 90.0));
        assert!((z - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5 && (w - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
    }

    #[test]
    fn matrix_erase2_drops_selected_parts() {
        let m = transform([0.3, 1.0, 0.0], 50.0, [3.0, -4.0, 12.0], [2.0, 0.5, 1.5]);
        assert!(matrix_close(&matrix_erase2(&m, AnimationMatrixErase2Track::default()), &m, 1e-5));
        let e = AnimationMatrixErase2Track { rotation: true, translation: [false, true, false], scale: [false, false, true] };
        let want = multiply(&translation([3.0, 0.0, 12.0]), &scale([2.0, 0.5, 1.0]));
        assert!(matrix_close(&matrix_erase2(&m, e), &want, 1e-5));
    }

    #[test]
    fn turn_camera_mode0_points_local_z_at_eye() {
        let world = translation([5.0, 0.0, 0.0]);
        let m = turn_camera(&world, 0, 0.0, [5.0, 10.0, 0.0], [0.0, 1.0, 0.0]);
        assert!(close([m[0][2], m[1][2], m[2][2]], [0.0, 1.0, 0.0]));
        assert!(close([m[0][3], m[1][3], m[2][3]], [5.0, 0.0, 0.0]));
        // Opposite direction: identity turned half way about Y.
        let m = turn_camera(&IDENTITY, 0, 0.0, [0.0, 0.0, -3.0], [0.0, 1.0, 0.0]);
        assert!(close([m[0][0], m[1][1], m[2][2]], [-1.0, 1.0, -1.0]));
    }

    #[test]
    fn place_linear_single_copy_is_midpoint() {
        let p = AnimationPlaceLinearTrack { from: [0.0, 0.0, 0.0], to: [0.0, 0.0, -100_000.0] };
        assert!(close(place_linear_offset(&p, 1, 0), [0.0, 0.0, -50_000.0]));
        assert!(close(place_linear_offset(&p, 3, 1), [0.0, 0.0, -50_000.0]));
        assert!(close(place_linear_offset(&p, 3, 2), p.to));
    }

    fn fan_t(p: &AnimationPlaceFanTrack, count: u32, k: u32) -> [f32; 3] {
        let m = place_fan_local(p, count, k);
        [m[0][3], m[1][3], m[2][3]]
    }

    fn close_epsilon(a: [f32; 3], b: [f32; 3], epsilon: f32) -> bool {
        a.iter().zip(&b).all(|(x, y)| (x - y).abs() < epsilon)
    }

    fn place_entry(position: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) -> AnimationPlaceEntry {
        AnimationPlaceEntry { position, rotation, scale }
    }

    #[test]
    fn place_individual_entry_is_t_rz_ry_rx_s() {
        let e = place_entry([1.0, 2.0, 3.0], [0.0, 0.0, 90.0], [2.0, 2.0, 2.0]);
        assert!(matrix_close(&place_individual_local(&e), &transform([0.0, 0.0, 1.0], 90.0, [1.0, 2.0, 3.0], [2.0; 3]), 1e-3));
        // Above 360 the whole turns come off before the 16-bit conversion.
        let wrapped = place_entry([1.0, 2.0, 3.0], [0.0, 0.0, 450.0], [2.0, 2.0, 2.0]);
        assert_eq!(place_individual_local(&wrapped), place_individual_local(&e));
        let e = place_entry([0.0; 3], [30.0, 45.0, 60.0], [1.0, 2.0, 3.0]);
        let want = multiply(&multiply(&multiply(&rodrigues([0.0, 0.0, 1.0], 60.0), &rodrigues([0.0, 1.0, 0.0], 45.0)), &rodrigues([1.0, 0.0, 0.0], 30.0)), &scale([1.0, 2.0, 3.0]));
        assert!(matrix_close(&place_individual_local(&e), &want, 1e-3));
    }

    #[test]
    fn place_individual_picks_by_serial_and_wraps() {
        let t = AnimationPlaceIndividualTrack { mode: 0, entries: vec![place_entry([0.0; 3], [0.0; 3], [1.0; 3]); 3] };
        let mut random = ExeRandom::new(0);
        assert_eq!(place_individual_index(&t, 1, [0, 0], &mut random), 1);
        assert_eq!(place_individual_index(&t, 5, [0, 0], &mut random), 2);
        let seeded = AnimationPlaceIndividualTrack { mode: 1, ..t.clone() };
        assert_eq!(place_individual_index(&seeded, 0, [7, 0], &mut random), usize::from(SEED_TABLE[7]) % 3);
    }

    fn sp_track(keys: Vec<crate::afnc::AnimationSendParameterKey>, end: f32, end_hold: bool) -> AnimationSendParameterTrack {
        AnimationSendParameterTrack { offset_mode: 0, start: 0.0, end, end_hold, keys, target: 3, target_id: -1, mode: 0, parameter: 4, end_mode: 1, order: 0, time_mode: 0, clamp: 0, bounds: [0.0; 2] }
    }

    fn sp_run(t: &AnimationSendParameterTrack, frames: usize) -> Vec<Vec<f32>> {
        let mut random = ExeRandom::new(1);
        let mut s = SendParameterState::new(t, &mut random).unwrap();
        (0..frames)
            .map(|_| {
                let mut sent = Vec::new();
                s.update(t, 1.0, &mut random, |v| sent.push(v));
                sent
            })
            .collect()
    }

    #[test]
    fn send_parameter_sine_swings_between_the_key_bounds() {
        // crypton_digital's camera rock: +-10 over 1600 frames, phase 0.
        let key = crate::afnc::AnimationSendParameterKey { kind: 3, v: [10.0, -10.0, 1600.0, 0.0], duration: -1.0 };
        let out = sp_run(&sp_track(vec![key], -1.0, false), 1601);
        assert!(out.iter().all(|f| f.len() == 1));
        let v: Vec<f32> = out.iter().map(|f| f[0]).collect();
        assert!(v[0].abs() < 1e-4);
        assert!((v[400] - 10.0).abs() < 1e-3, "{}", v[400]);
        assert!((v[1200] + 10.0).abs() < 1e-3, "{}", v[1200]);
        assert!(v[1600].abs() < 1e-2 && (v[800]).abs() < 1e-2);
        assert!(v.iter().all(|x| x.abs() <= 10.0 + 1e-4));
    }

    #[test]
    #[allow(clippy::float_cmp, reason = "a constant key is sent as stored")]
    fn send_parameter_stops_or_holds_at_the_end_time() {
        let key = crate::afnc::AnimationSendParameterKey { kind: 0, v: [3.0, 0.0, 0.0, 0.0], duration: -1.0 };
        let out = sp_run(&sp_track(vec![key], 5.0, false), 12);
        assert_eq!(out.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0]);
        let out = sp_run(&sp_track(vec![key], 5.0, true), 12);
        assert!(out.iter().all(|f| f == &[3.0]));
    }

    fn camera_scene(kids: Vec<usize>, eye: i32, target: i32) -> AfncScene {
        use crate::afnc::{AfncCameraLink, AfncCameraSpecification};
        let link = |id| AfncCameraLink { id, mode: 0, index: -1 };
        let specification = AfncCameraSpecification { fov_degrees: 60.0, near: 1.0, far: 100.0, roll_degrees: -1.0, offset_flag: 0, eye: link(eye), target: link(target) };
        let mut a = ms_node(2, AfncNodeKind::Group, AnimationProgram::default(), Vec::new(), [None, None]);
        let mut b = ms_node(3, AfncNodeKind::Group, AnimationProgram::default(), Vec::new(), [None, None]);
        (a.node_type, a.duration_or_tag, b.node_type, b.duration_or_tag) = (3, 8, 3, 7);
        let mut scene = coordinate_scene(AnimationProgram::default(), 0, false);
        scene.nodes = vec![
            ms_node(0, AfncNodeKind::Root, AnimationProgram::default(), kids, [None, None]),
            ms_node(1, AfncNodeKind::Camera(specification), AnimationProgram::default(), Vec::new(), [None, None]),
            a,
            b,
        ];
        scene
    }

    fn camera_links(scene: &AfncScene) -> [Option<CameraLink>; 2] {
        let tree = Tree::new(scene);
        let mut simulation = AnimationSimulation::new(scene, &tree, AnimationStart::Default);
        simulation.update(scene, &tree);
        simulation.nodes[1].out.camera_link
    }

    #[test]
    fn camera_links_by_record_tag_and_flags_later_nodes() {
        // Anchors after the camera in pre-order are read before they update (last frame's world).
        let s = camera_scene(vec![1, 2, 3], 7, 8);
        assert_eq!(camera_links(&s), [Some(CameraLink { node: 3, current: false }), Some(CameraLink { node: 2, current: false })]);
        let s = camera_scene(vec![2, 3, 1], 7, 8);
        assert_eq!(camera_links(&s), [Some(CameraLink { node: 3, current: true }), Some(CameraLink { node: 2, current: true })]);
        // Reversed ids (karma, studio) swap the anchors; unknown or negative ids link nothing.
        let s = camera_scene(vec![2, 3, 1], 8, 7);
        assert_eq!(camera_links(&s)[0].map(|l| l.node), Some(2));
        let s = camera_scene(vec![1, 2, 3], 900, -1);
        assert_eq!(camera_links(&s), [None, None]);
    }

    /// Root → `[a, b]`: `a` runs `a_animation`; `b` has record id `b_id`.
    fn coordinate_scene(a_animation: AnimationProgram, b_id: i32, b_first: bool) -> AfncScene {
        let mut a = ms_node(1, AfncNodeKind::Group, a_animation, Vec::new(), [None, None]);
        let mut b = ms_node(2, AfncNodeKind::Group, AnimationProgram::default(), Vec::new(), [None, None]);
        a.node_type = 3;
        b.node_type = 3;
        b.duration_or_tag = b_id;
        let kids = if b_first { vec![2, 1] } else { vec![1, 2] };
        AfncScene {
            resources: Vec::new(),
            nodes: vec![ms_node(0, AfncNodeKind::Root, AnimationProgram::default(), kids, [None, None]), a, b],
            root_index: 0,
            camera_eye: [0.0; 3],
            camera_target: [0.0; 3],
            camera_fov: 0.0,
            camera_near: 0.0,
            camera_far: 0.0,
            duration_seconds: 0.0,
            uid: 0,
        }
    }

    fn coordinate_progress(id: i32, translation_only: bool) -> AnimationProgram {
        let e = crate::afnc::AnimationCoordinateEntry { mode: 0, id, translation_only, index: 0, name: String::new() };
        let shift = AnimationTrack::PlaceLinear(AnimationPlaceLinearTrack { from: [5.0, 0.0, 0.0], to: [5.0, 0.0, 0.0] });
        // A Mom before the coordinate one only lasts until the find overwrites the world.
        AnimationProgram { initial: vec![shift, AnimationTrack::Coordinate(crate::afnc::AnimationCoordinateTrack { entries: vec![e] })], ..AnimationProgram::default() }
    }

    fn coordinate_run(scene: &AfncScene, frames: usize) -> Vec<(Option<CoordinateParent>, Matrix4)> {
        let tree = Tree::new(scene);
        let mut simulation = AnimationSimulation::new(scene, &tree, AnimationStart::Default);
        (0..frames)
            .map(|_| {
                simulation.update(scene, &tree);
                (simulation.nodes[1].out.coordinate, simulation.nodes[1].out.relative)
            })
            .collect()
    }

    fn tc_track(speed: f32, looped: bool, start: i32, end: i32, random: bool) -> AnimationModelTextureChangeTrack {
        AnimationModelTextureChangeTrack { resource_preference: -1, slot: -1, name: "a.dds".into(), speed, looped, start, end, random }
    }

    #[test]
    fn texture_change_index_matches_the_exe() {
        // Retail form: speed -1 floors the divisor at 1e-4, so entry `lo` only on the first frame.
        let hold = tc_track(-1.0, false, 2, 0, false);
        assert_eq!(texture_change_index(&hold, 0, 0.0), 0);
        assert_eq!(texture_change_index(&hold, 0, 1.0), 2);
        assert_eq!(texture_change_index(&tc_track(-1.0, false, 3, -1, false), 0, 0.0), 3);
        // Past ~214748 frames `cvttss2si` overflows to `0x80000000`: no entry.
        assert!(texture_change_index(&hold, 0, 300_000.0) < 0);
        let model_texture_change_track = tc_track(10.0, true, 3, 0, false);
        assert_eq!(texture_change_index(&model_texture_change_track, 0, 25.0), 2);
        assert_eq!(texture_change_index(&model_texture_change_track, 0, 45.0), 0);
        assert_eq!(texture_change_index(&model_texture_change_track, 1, 25.0), 3);
        assert_eq!(texture_change_index(&tc_track(10.0, false, 0, 3, false), 0, 95.0), 3);
    }

    fn tc_scene(t: AnimationModelTextureChangeTrack, node_type: u32) -> AfncScene {
        let specification = crate::afnc::AfncModelSpecification { svo_index: 0, uvc_animations: Vec::new(), uvc_uvs: Vec::new() };
        let progress = AnimationProgram { initial: vec![AnimationTrack::ModelTextureChange(t)], ..AnimationProgram::default() };
        let mut a = ms_node(1, AfncNodeKind::Model(specification), progress, Vec::new(), [None, None]);
        a.node_type = node_type;
        a.texture_lists = vec![(0, vec![Some(10), Some(11), None, Some(13)])];
        AfncScene {
            resources: Vec::new(),
            nodes: vec![ms_node(0, AfncNodeKind::Root, AnimationProgram::default(), vec![1], [None, None]), a],
            root_index: 0,
            camera_eye: [0.0; 3],
            camera_target: [0.0; 3],
            camera_fov: 0.0,
            camera_near: 0.0,
            camera_far: 0.0,
            duration_seconds: 0.0,
            uid: 0,
        }
    }

    fn tc_run(scene: &AfncScene, frames: usize) -> Vec<Vec<TextureSwap>> {
        let tree = Tree::new(scene);
        let mut simulation = AnimationSimulation::new(scene, &tree, AnimationStart::Default);
        (0..frames)
            .map(|_| {
                simulation.update(scene, &tree);
                simulation.nodes[1].texture_swaps.clone()
            })
            .collect()
    }

    #[test]
    fn texture_change_swaps_on_basic_models_and_keeps_the_swap() {
        let sw = |texture_index| vec![TextureSwap { name: "a.dds".into(), texture_index }];
        // Entry 2 is `-1` in the list: the update leaves the last swap.
        let runs = tc_run(&tc_scene(tc_track(1.0, true, 0, 3, false), 6_001_001), 5);
        assert_eq!(runs, vec![sw(10), sw(11), sw(11), sw(13), sw(10)]);
        // `SglInstancingModel` (`6001010`) has another class id: never.
        assert!(tc_run(&tc_scene(tc_track(1.0, true, 0, 3, false), 6_001_010), 3).iter().all(Vec::is_empty));
        let mut none = tc_scene(tc_track(1.0, true, 0, 3, false), 6_001_001);
        none.nodes[1].texture_lists.clear();
        assert!(tc_run(&none, 2).iter().all(Vec::is_empty));
    }

    fn es_scene(index: i32, mode: u32) -> AfncScene {
        let essence_set_track = AnimationEssenceSetTrack { resource_preference: -1, resource_type: 300, index, mode, keys: Vec::new() };
        let mut s = tc_scene(tc_track(1.0, true, 0, 0, false), 100);
        s.nodes[1].animation.initial = vec![AnimationTrack::EssenceSet(essence_set_track)];
        s
    }

    fn es_index(scene: &AfncScene) -> Option<i32> {
        let tree = Tree::new(scene);
        let simulation = AnimationSimulation::new(scene, &tree, AnimationStart::Default);
        simulation.nodes[1].uv.result[0].texture
    }

    #[test]
    fn essence_set_picks_a_bounded_texture_index() {
        let scene = es_scene(3, 0);
        let tree = Tree::new(&scene);
        let simulation = AnimationSimulation::new(&scene, &tree, AnimationStart::Default);
        assert_eq!(simulation.nodes[1].uv.result[0].texture, Some(3));
        assert_eq!(bound_texture(&scene.nodes[1], Some(&simulation.nodes[1].uv), 0, Some(99)), Some(13));
        // Index 0 keeps the spec's resolved texture; no Mom state keeps it too.
        assert_eq!(bound_texture(&scene.nodes[1], None, 0, Some(99)), Some(99));
        // vfunc `+4` ignores an index at or past the count.
        assert_eq!(es_index(&es_scene(4, 0)), None);
        // Index `-1`: `randint(count - 1)` from the scene RNG.
        let mut random = ExeRandom::new(0);
        assert_eq!(es_index(&es_scene(-1, 0)), Some(random.randint(3)));
        // Mode 2 starts at entry 0.
        assert_eq!(es_index(&es_scene(2, 2)), Some(0));
    }


    #[test]
    fn interlocked_fades_by_world_z() {
        // st_21701 node 12: alpha 0 at z -70, opaque over -50..-16, 0 again at -10.
        let t = AnimationMaterialInterlockedTrack { keys: vec![(0x00ff_ffff, -70.0), (0xffff_ffff, -50.0), (0xffff_ffff, -16.0), (0x00ff_ffff, -10.0)], mode: 4, operation: 0, node_id: 0 };
        let at = |z: f32| interlocked_color(&t, 0xffff_ffff, &translation([0.0, 0.0, z]), None);
        assert_eq!(at(-80.0), Some(0x00ff_ffff));
        assert_eq!(at(-60.0), Some(0x7fff_ffff));
        assert_eq!(at(-30.0), Some(0xffff_ffff));
        assert_eq!(at(-13.0), Some(0x7fff_ffff));
        assert_eq!(at(0.0), Some(0x00ff_ffff));
        // Op 4 multiplies the material by the gradient.
        let m = AnimationMaterialInterlockedTrack { operation: 4, ..t.clone() };
        assert_eq!(interlocked_color(&m, 0x80ff_ffff, &translation([0.0, 0.0, -60.0]), None), Some(0x3fff_ffff));
        // Eye distance needs the camera; the view/facing/node modes are not modelled.
        let d = AnimationMaterialInterlockedTrack { mode: 0, keys: vec![(0, 0.0), (0xffff_ffff, 10.0)], ..t.clone() };
        assert_eq!(interlocked_color(&d, 0, &translation([3.0, 4.0, 0.0]), None), None);
        assert_eq!(interlocked_color(&d, 0, &translation([3.0, 4.0, 0.0]), Some([0.0; 3])), Some(0x7f7f_7f7f));
        assert_eq!(interlocked_color(&AnimationMaterialInterlockedTrack { mode: 1, ..t.clone() }, 0, &IDENTITY, Some([0.0; 3])), None);
        assert_eq!(interlocked_gradient(&[], 0.0), None);
        // Keys closer than `0x195abc4` take the earlier colour.
        assert_eq!(interlocked_gradient(&[(1, 0.0), (2, 1.0), (3, 1.0), (4, 2.0)], 1.0), Some(3));
    }

    #[test]
    fn essence_set_serial_mode_wraps_by_copies_per_entry() {
        assert_eq!(essence_serial_index(0, 2, 4), 0);
        assert_eq!(essence_serial_index(5, 0, 4), 5);
        assert_eq!(essence_serial_index(5, 2, 4), 2);
        assert_eq!(essence_serial_index(8, 2, 4), 4);
        assert_eq!(essence_serial_index(11, 2, 4), 1);
        assert_eq!(essence_serial_index(7, 1, 0), 7);
    }

    #[test]
    fn texture_change_constructor_rolls_in_low_to_high_plus_one() {
        let scene = tc_scene(tc_track(1.0, true, 0, 3, true), 6_001_001);
        let tree = Tree::new(&scene);
        let simulation = AnimationSimulation::new(&scene, &tree, AnimationStart::Default);
        let mut random = ExeRandom::new(0);
        let want = int_range_raw(&mut random, 0, 4);
        let got = simulation.nodes[1].initial.iter().find_map(|s| match s { AnimationState::TextureChange(o) => Some(*o), _ => None });
        assert_eq!(got, Some(want));
    }

    #[test]
    fn coordinate_finds_the_record_and_keeps_it() {
        let later = coordinate_run(&coordinate_scene(coordinate_progress(7, true), 7, false), 3);
        assert_eq!(later[0].0, Some(CoordinateParent { target: 2, translation_only: true, lag: true }));
        assert_eq!(later[0].1, IDENTITY);
        assert_eq!(later[1].0, Some(CoordinateParent { target: 2, translation_only: false, lag: true }));
        // Found: the update returns at once, so the earlier Mom shows again from the next frame.
        assert_eq!(later[1].1, translation([5.0, 0.0, 0.0]));
        let earlier = coordinate_run(&coordinate_scene(coordinate_progress(7, false), 7, true), 1);
        assert_eq!(earlier[0].0, Some(CoordinateParent { target: 2, translation_only: false, lag: false }));
        let missing = coordinate_run(&coordinate_scene(coordinate_progress(8, false), 7, false), 2);
        assert!(missing.iter().all(|(c, relative)| c.is_none() && *relative == translation([5.0, 0.0, 0.0])));
    }

    #[test]
    fn coordinate_parent_world_translation_only_in_exe_space() {
        let root = multiply(&translation([0.0, 0.0, 10.0]), &scale([16.0; 3]));
        let target = multiply(&root, &transform([0.0, 1.0, 0.0], 30.0, [1.0, 2.0, 3.0], [1.0; 3]));
        assert_eq!(coordinate_parent_world(&root, &target, false), target);
        let w = coordinate_parent_world(&root, &target, true);
        assert!(matrix_close(&w, &multiply(&root, &translation([1.0, 2.0, 3.0])), 1e-4));
    }

    #[test]
    fn place_fan_single_copy_steps_radius() {
        let p = AnimationPlaceFanTrack { axis: 2, start: 0.0, end: 90.0, radius: 85.0, rotate: 0 };
        assert!(close(fan_t(&p, 1, 0), [85.0, 0.0, 0.0]));
        assert!(close(fan_t(&AnimationPlaceFanTrack { axis: 1, rotate: 1, ..p }, 1, 0), [0.0, 0.0, 85.0]));
        assert!(close(fan_t(&AnimationPlaceFanTrack { axis: 0, ..p }, 1, 0), [0.0, 0.0, 85.0]));
    }

    #[test]
    fn place_fan_copies_share_the_arc() {
        // Equal ends: a full turn over `count` copies; otherwise `count - 1` steps from start to end.
        let full = AnimationPlaceFanTrack { axis: 2, start: 0.0, end: 0.0, radius: 85.0, rotate: 0 };
        assert_eq!(place_fan_angle(&full, 4, 1), (90.0 * DEGREES_TO_ANGLE) as i32);
        assert_eq!(place_fan_angle(&AnimationPlaceFanTrack { end: 90.0, ..full }, 4, 3), (90.0 * DEGREES_TO_ANGLE) as i32);
        assert!(close_epsilon(fan_t(&full, 4, 1), [0.0, 85.0, 0.0], 1e-2));
        // Turn mode rotates the copy about the axis, then steps the radius along local X.
        let turn = AnimationPlaceFanTrack { rotate: 1, ..full };
        let m = place_fan_local(&turn, 4, 1);
        assert!(close_epsilon([m[0][3], m[1][3], m[2][3]], [0.0, 85.0, 0.0], 1e-2));
        assert!(close_epsilon([m[0][0], m[1][0], m[2][0]], [0.0, 1.0, 0.0], 1e-4));
    }

    #[test]
    fn spawn_descriptor_fires_after_each_interval() {
        // Start 0, every 10 frames, 3 events, no probability roll (`Q+0x04` bit `0x10`).
        let q = AfncSpawn { flags: 0x10, interval: 10.0, repeats: 3, probability: 100, ..AfncSpawn::default() };
        let mut random = ExeRandom::new(0);
        let mut d = DescriptorState::new(q, 0.0, &mut random);
        let mut fired = Vec::new();
        for now in 0..60 {
            let n = d.check(now as f32, &mut random);
            if n > 0 {
                fired.push((now, n));
            }
            if d.flags & 1 != 0 {
                d.elapsed += 1.0;
            }
        }
        // The check needs `now > next` and the next time is set from the frame that spawned.
        assert_eq!(fired, vec![(0, 1), (11, 1), (22, 1)]);
        assert_eq!((0..3).map(|b| q.batch_frame(b)).collect::<Vec<_>>(), vec![0.0, 11.0, 22.0]);
    }

    #[test]
    fn spawn_descriptor_waits_for_start_and_closes_window() {
        let q = AfncSpawn { flags: 0x10, start: 5.0, end: 3.0, interval: 1.0, repeats: 10, probability: 100, ..AfncSpawn::default() };
        let mut random = ExeRandom::new(0);
        // The window ends before the start: flag `2`, never spawns.
        let mut d = DescriptorState::new(q, 0.0, &mut random);
        assert_eq!(d.flags & 2, 2);
        assert!((0..20).all(|now| d.check(now as f32, &mut random) == 0));
        let mut d = DescriptorState::new(AfncSpawn { end: 8.0, ..q }, 0.0, &mut random);
        let fired: Vec<i32> = (0..20).filter(|&now| {
            let n = d.check(now as f32, &mut random);
            if d.flags & 1 != 0 {
                d.elapsed += 1.0;
            }
            n > 0
        }).collect();
        // First at the start, then past each next time (set from the spawning frame, so a 1-frame
        // interval fires every other frame) while elapsed <= end - start.
        assert_eq!(fired, vec![5, 7]);
    }

    #[test]
    fn matrix_erase_rotation_and_axes() {
        let mut m = multiply(&rotation_from_z([1.0, 0.0, 0.0]).unwrap(), &scale([2.0, 2.0, 2.0]));
        m[0][3] = 1.0;
        m[1][3] = 2.0;
        m[2][3] = 3.0;
        let (t, accumulated) = matrix_erase(&m, AnimationMatrixEraseTrack { rotation: true, axes: [false; 3] });
        for r in 0..3 {
            assert!(close([t[r][0], t[r][1], t[r][2]], [IDENTITY[r][0], IDENTITY[r][1], IDENTITY[r][2]]));
            assert!(close([accumulated[r][0], accumulated[r][1], accumulated[r][2]], [m[r][0], m[r][1], m[r][2]]));
        }
        assert!(close([t[0][3], t[1][3], t[2][3]], [1.0, 2.0, 3.0]));
        let (t, accumulated) = matrix_erase(&m, AnimationMatrixEraseTrack { rotation: false, axes: [false, true, false] });
        assert!(close([t[0][3], t[1][3], t[2][3]], [1.0, 0.0, 3.0]));
        assert!(close([accumulated[0][3], accumulated[1][3], accumulated[2][3]], [0.0, -2.0, 0.0]));
        assert!(close([t[0][0], t[1][1], t[2][2]], [m[0][0], m[1][1], m[2][2]]));
    }

    #[test]
    fn turn_camera_mode1_basis_and_distance() {
        let mut world = scale([2.0, 2.0, 2.0]);
        world[0][3] = 1.0;
        let m = turn_camera(&world, 1, 0.5, [1.0, 0.0, 10.0], [0.0, 1.0, 0.0]);
        assert!(close([m[0][0], m[1][0], m[2][0]], [1.0, 0.0, 0.0]));
        assert!(close([m[0][1], m[1][1], m[2][1]], [0.0, 1.0, 0.0]));
        assert!(close([m[0][2], m[1][2], m[2][2]], [0.0, 0.0, 1.0]));
        assert!(close([m[0][3], m[1][3], m[2][3]], [1.0, 0.0, 0.5]));
    }
    fn material_key(a: u32, duration: f32) -> AnimationMaterialKey {
        AnimationMaterialKey { a, b: 0xff00_0000, operation: 0, source: 0, period: [0.0, -1.0], ease: 1, exponent: 1.0, duration: [duration, -1.0] }
    }

    fn run_material(t: &AnimationMaterialTrack, base: u32, frames: usize) -> Vec<u32> {
        let mut random = ExeRandom::new(0);
        let mut environment = MaterialEnvironment { seeds: [0, 0], step: 1.0, random: &mut random, material: base };
        let mut s = MaterialState::new(t, Some(base), None, &mut environment);
        let mut material = base;
        (0..frames)
            .map(|_| {
                environment.material = material;
                if let Some((c, _)) = s.update(t, None, |_| None, &mut environment) {
                    material = c;
                }
                material
            })
            .collect()
    }

    #[test]
    fn material_blend_ops() {
        let (a, b) = (0x80_40_20_10, 0x90_f0_10_08);
        assert_eq!(material_blend(a, b, 0), b);
        assert_eq!(material_blend(a, b, 1), 0xff_ff_30_18);
        assert_eq!(material_blend(a, b, 2), 0x00_00_10_08);
        assert_eq!(material_blend(a, b, 3), 0x88_98_18_0c);
        assert_eq!(material_blend(a, b, 4), 0x48_3c_02_00);
        assert_eq!(material_blend(a, b, 5), a);
        assert_eq!(material_blend(a, b, 6), 0x90_40_20_10);
        assert_eq!(material_blend(a, b, 7), 0x80_f0_10_08);
    }

    #[test]
    fn material_lerp_truncates() {
        assert_eq!(material_lerp(0xff00_0000, 0x00ff_ffff, 0.5), 0x7f7f_7f7f);
        assert_eq!(material_lerp(0x1234_5678, 0x1234_5678, 0.3), 0x1234_5678);
        assert_eq!(material_sine(0x0000_0000, 0xffff_ffff, 0), 0x7f7f_7f7f);
    }

    /// `CHU_EF_AirBounce_BombFin_v10.afb`: alpha held for 5 frames, then a 17-frame fade; the
    /// mask `0x8` keeps the node's other channels.
    #[test]
    fn material_bombfin_alpha_fade() {
        let t = AnimationMaterialTrack {
            keys: vec![material_key(0xffff_ffff, 0.0), material_key(0xffff_ffff, 5.0), material_key(0x00ff_ffff, 17.0)],
            limit: -1.0,
            mask: 0x8,
            ..AnimationMaterialTrack::default()
        };
        let out = run_material(&t, 0xff12_3456, 30);
        for c in &out {
            assert_eq!(c & 0x00ff_ffff, 0x0012_3456);
        }
        let alpha: Vec<u32> = out.iter().map(|c| c >> 24).collect();
        assert!(alpha[..6].iter().all(|&a| a == 255), "{alpha:?}");
        let fade = |e: f32| ((1.0 - e / 17.0) * 255.0) as u32;
        for (f, e) in (6..23).zip(1..) {
            assert_eq!(alpha[f], fade(e as f32), "frame {f}");
        }
        assert!(alpha[22..].iter().all(|&a| a == 0), "{alpha:?}");
    }

    #[test]
    fn material_loop_wraps_to_first_key() {
        let t = AnimationMaterialTrack {
            keys: vec![material_key(0xff00_0000, 2.0), material_key(0xffff_ffff, 2.0)],
            limit: -1.0,
            looping: true,
            mask: 0xf,
            ..AnimationMaterialTrack::default()
        };
        let out = run_material(&t, 0xffff_ffff, 12);
        // Key 0 eases from the last key (the ctor's previous colour) for 2 frames, key 1 from
        // key 0; the wrap restarts at elapsed 0 so key 0 shows one extra frame.
        let r: Vec<u32> = out.iter().map(|c| c & 0xff).collect();
        assert_eq!(r, [255, 127, 0, 127, 255, 255, 127, 0, 127, 255, 255, 127]);
    }
    /// Runs every AcroArts file's Moms for 20 seconds (set `LUMINA_CHUSAN_DATA`).
    #[test]
    #[ignore = "needs CHUNITHM data"]
    fn game_scenes_run_animations() {
        let Ok(root) = std::env::var("LUMINA_CHUSAN_DATA") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let (mut files, mut materials, mut changed) = (0, 0, 0_usize);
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
                let Some(scene) = AfncScene::parse(&raw) else { continue };
                files += 1;
                let tree = Tree::new(&scene);
                let mut simulation = AnimationSimulation::new(&scene, &tree, AnimationStart::Default);
                let first: Vec<Option<u32>> = simulation.nodes.iter().map(|n| n.material).collect();
                for _ in 0..1200 {
                    simulation.update(&scene, &tree);
                }
                for (n, f) in simulation.nodes.iter().zip(&first) {
                    materials += usize::from(n.material.is_some());
                    changed += usize::from(n.material != *f);
                    assert!(n.out.relative.iter().flatten().all(|v| v.is_finite()), "{}", path.display());
                }
            }
        }
        eprintln!("{files} files, {materials} materials, {changed} changed by MomMaterial");
        assert!(files > 0);
    }


    fn ms_node(index: u32, kind: AfncNodeKind, animation: AnimationProgram, children: Vec<usize>, motion_resource: [Option<Vec<Option<usize>>>; 2]) -> crate::afnc::AfncNode {
        crate::afnc::AfncNode {
            index,
            node_type: 6_001_001,
            duration_or_tag: 0,
            flags: 0,
            blend_hint: 0,
            detach_transform: false,
            kind,
            primary_motion_id: 0,
            transform_channels: Vec::new(),
            alternate_motions: Vec::new(),
            transform_keys: Vec::new(),
            texture_lists: Vec::new(),
            texture_source: Vec::new(),
            color: [1.0; 4],
            color_keys: Vec::new(),
            color_secondary: [1.0; 4],
            color_keys_secondary: Vec::new(),
            uv_scroll: [0.0; 2],
            uv_scale: [1.0; 2],
            uv1_scroll: [0.0; 2],
            uv1_scale: [1.0; 2],
            animation,
            textures: 0,
            material: None,
            children,
            spawn: None,
            motion_resource,
            draw_layer: 5,
            draw_priority: 0,
            translucent: false,
            translucent_from_flag: false,
        }
    }

    /// A root and one model whose `400` lists clips of `lens` frames, running `animation`.
    fn ms_scene(lens: &[u32], animation: AnimationProgram) -> AfncScene {
        let resources = lens.iter().map(|&n| crate::afnc::AfrcResource::Uvc(std::sync::Arc::new(crate::uvc::UvcAnimation::for_test(n)))).collect();
        let list: Vec<Option<usize>> = (0..lens.len()).map(Some).collect();
        let specification = crate::afnc::AfncModelSpecification { svo_index: usize::MAX, uvc_animations: list.clone(), uvc_uvs: Vec::new() };
        AfncScene {
            resources,
            nodes: vec![ms_node(0, AfncNodeKind::Root, AnimationProgram::default(), vec![1], [None, None]), ms_node(1, AfncNodeKind::Model(specification), animation, Vec::new(), [Some(list), None])],
            root_index: 0,
            camera_eye: [0.0; 3],
            camera_target: [0.0; 3],
            camera_fov: 0.0,
            camera_near: 0.0,
            camera_far: 0.0,
            duration_seconds: 0.0,
            uid: 0,
        }
    }

    fn ms_entry(motion: i32, speed: f32, start: f32, end: f32, repeat: i32, edge: bool) -> crate::afnc::AnimationMotionSetEntry {
        crate::afnc::AnimationMotionSetEntry { motion, parameter: -1, speed, start, end, repeat, random_repeat: false, loop_hold: 0.0, end_hold: 0.0, wrap_from_edge: edge, blend_from: -1.0, actions: Vec::new() }
    }

    fn ms_track(order: u32, repeat: i32, random: u32, entries: Vec<crate::afnc::AnimationMotionSetEntry>) -> AnimationTrack {
        AnimationTrack::MotionSet(AnimationMotionSetTrack { target: 0, order, repeat, random, blend: false, blend_frames: 0, matrix: -1, entries, star: false })
    }

    /// The model's `EscMotion` (motion, time) after each of `frames` updates.
    fn ms_run(scene: &AfncScene, frames: usize) -> Vec<(usize, f32)> {
        let tree = Tree::new(scene);
        let mut simulation = AnimationSimulation::new(scene, &tree, AnimationStart::Default);
        (0..frames)
            .map(|_| {
                simulation.update(scene, &tree);
                let c = simulation.nodes[1].uv.motion[0].unwrap();
                (c.motion, c.time)
            })
            .collect()
    }

    #[test]
    #[allow(clippy::float_cmp, reason = "whole frame counts")]
    fn motion_set_forward_loop_wraps_by_the_span() {
        // Frame 1 starts the entry without advancing; past the end the clock drops by
        // `|end - rs|`, so the edge wrap lands on 1, never on 0.
        let animation = AnimationProgram { initial: vec![ms_track(0, 0, 0, vec![ms_entry(0, 1.0, 0.0, -1.0, -1, true)])], ..AnimationProgram::default() };
        let times: Vec<f32> = ms_run(&ms_scene(&[10], animation), 14).into_iter().map(|c| c.1).collect();
        assert_eq!(times, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 1.0, 2.0, 3.0]);
        // From the start frame instead of the edge: the span is `end - start`.
        let animation = AnimationProgram { initial: vec![ms_track(0, 0, 0, vec![ms_entry(0, 2.0, 4.0, 8.0, -1, false)])], ..AnimationProgram::default() };
        let times: Vec<f32> = ms_run(&ms_scene(&[10], animation), 5).into_iter().map(|c| c.1).collect();
        assert_eq!(times, [4.0, 6.0, 8.0, 6.0, 8.0]);
        let u = crate::uvc::UvcAnimation::for_test(10);
        assert_eq!((u.layer_frame(10.0), u.layer_frame(-3.0), u.layer_frame(4.5)), (9.0, 0.0, 4.5));
    }

    #[test]
    fn star_motion_set_minus_two_plays_the_copy_index() {
        // `0x132c811`: entry motion `-2` on `star::MomMotionSet` takes the node's copy index.
        let AnimationTrack::MotionSet(m) = ms_track(0, 0, 0, vec![ms_entry(-2, 1.0, 0.0, -1.0, -1, false)]) else { unreachable!() };
        let animation = AnimationProgram { initial: vec![AnimationTrack::MotionSet(AnimationMotionSetTrack { star: true, ..m })], ..AnimationProgram::default() };
        let scene = ms_scene(&[10, 10, 10], animation);
        let tree = Tree::new(&scene);
        let mut simulation = AnimationSimulation::new(&scene, &tree, AnimationStart::Default);
        simulation.nodes[1].arguments.k = 2;
        simulation.update(&scene, &tree);
        assert_eq!(simulation.nodes[1].uv.motion[0].unwrap().motion, 2);
    }

    #[test]
    #[allow(clippy::float_cmp, reason = "whole frame counts")]
    fn motion_set_playlist_advances_then_stops() {
        let animation = AnimationProgram { initial: vec![ms_track(0, 0, 0, vec![ms_entry(0, 2.0, 0.0, 4.0, 0, false), ms_entry(1, 5.0, 1.0, -1.0, 0, false)])], ..AnimationProgram::default() };
        let run = ms_run(&ms_scene(&[10, 20], animation), 9);
        // 0, 2, 4, then 6 > 4 ends entry 0 and starts entry 1 at 1 on motion 1 (20 frames).
        assert_eq!(&run[..4], &[(0, 0.0), (0, 2.0), (0, 4.0), (1, 1.0)]);
        // 6, 11, 16, 21 > 20: the last entry of a playlist with no repeats stops at its end.
        assert_eq!(&run[4..], &[(1, 6.0), (1, 11.0), (1, 16.0), (1, 20.0), (1, 20.0)]);
        // A repeating playlist goes back to entry 0.
        let animation = AnimationProgram { initial: vec![ms_track(0, -1, 0, vec![ms_entry(0, 3.0, 0.0, -1.0, 0, false), ms_entry(1, 3.0, 0.0, -1.0, 0, false)])], ..AnimationProgram::default() };
        let run = ms_run(&ms_scene(&[4, 4], animation), 7);
        assert_eq!(run, [(0, 0.0), (0, 3.0), (1, 0.0), (1, 3.0), (0, 0.0), (0, 3.0), (1, 0.0)]);
    }

    #[test]
    #[allow(clippy::float_cmp, reason = "whole frame counts")]
    fn motion_set_backward_and_random_starts() {
        // Backward from the length (start `-1`) down to 0, wrapping up by the span.
        let animation = AnimationProgram { initial: vec![ms_track(0, 0, 0, vec![ms_entry(0, -4.0, -1.0, -1.0, -1, false)])], ..AnimationProgram::default() };
        let times: Vec<f32> = ms_run(&ms_scene(&[10], animation), 5).into_iter().map(|c| c.1).collect();
        assert_eq!(times, [10.0, 6.0, 2.0, 8.0, 4.0]);
        // A forward random start draws `range(0, len)` from the scene generator; speed 0 holds it.
        let animation = AnimationProgram { initial: vec![ms_track(0, 0, 0, vec![ms_entry(0, 0.0, -1.0, -1.0, -1, false)])], ..AnimationProgram::default() };
        let scene = ms_scene(&[50], animation);
        let tree = Tree::new(&scene);
        let mut simulation = AnimationSimulation::new(&scene, &tree, AnimationStart::Default);
        let want = simulation.random.clone().range(0.0, 50.0);
        for _ in 0..3 {
            simulation.update(&scene, &tree);
            assert_eq!(simulation.nodes[1].uv.motion[0].unwrap().time, want);
        }
        // Motion `-1` draws `randint(count - 1)` before the start frame.
        let animation = AnimationProgram { initial: vec![ms_track(0, 0, 0, vec![ms_entry(-1, 1.0, 0.0, -1.0, -1, false)])], ..AnimationProgram::default() };
        let scene = ms_scene(&[5, 5, 5], animation);
        let tree = Tree::new(&scene);
        let mut simulation = AnimationSimulation::new(&scene, &tree, AnimationStart::Default);
        let want = simulation.random.clone().randint(2) as usize;
        simulation.update(&scene, &tree);
        assert_eq!(simulation.nodes[1].uv.motion[0].unwrap().motion, want);
    }

    #[test]
    fn motion_set_dtor_switches_the_layer_off() {
        let motions = vec![
            crate::afnc::AnimationMotion { id: 0, tracks: vec![ms_track(0, 0, 0, vec![ms_entry(0, 1.0, 0.0, -1.0, -1, false)])], ..crate::afnc::AnimationMotion::default() },
            crate::afnc::AnimationMotion { id: 1, ..crate::afnc::AnimationMotion::default() },
        ];
        let animation = AnimationProgram { motions, default_motion: 0, ..AnimationProgram::default() };
        let scene = ms_scene(&[10], animation);
        let tree = Tree::new(&scene);
        let mut simulation = AnimationSimulation::new(&scene, &tree, AnimationStart::Default);
        simulation.update(&scene, &tree);
        assert!(!simulation.nodes[1].uv.motion[0].unwrap().off);
        simulation.set_motion(&scene, 1, 1, false);
        simulation.update(&scene, &tree);
        assert!(simulation.nodes[1].uv.motion[0].unwrap().off);
        // Back on motion 0 the new set's first update clears it again.
        simulation.set_motion(&scene, 1, 0, false);
        assert!(simulation.nodes[1].uv.motion[0].unwrap().off);
        simulation.update(&scene, &tree);
        assert!(!simulation.nodes[1].uv.motion[0].unwrap().off);
    }

    #[test]
    fn interlocked_secondary_propagates_world_y_tint_to_child() {
        use crate::afnc::{AnimationMaterialInterlockedTrack, AnimationMaterialKey, AnimationMaterialTrack};

        // Mirrors `CHU_EF_Airhold_Keep_v10.afb`:
        // - node[1]: alpha driver (0xFFFFFFFF)
        // - node[2]: copies parent alpha (op 5 KEEP_BASE), then `MomMaterialInterlocked(mode=3 WORLD_Y, op=4 MULTIPLY)`
        //   mapping y<=15.564 -> 0xFF4E40FF (red-orange) and y>=15.565 -> 0xFFFFBD35 (cyan-blue)
        // - node[3]: `MomMaterial(a=0xFF6CD2FF, secondary=-1, op=4 MULTIPLY)` reading parent node[2]
        let mut node1 = ms_node(1, AfncNodeKind::Group, AnimationProgram::default(), vec![2], [None, None]);
        node1.material = Some(0xffff_ffff);

        let mut node2 = ms_node(
            2,
            AfncNodeKind::Group,
            AnimationProgram {
                initial: vec![
                    AnimationTrack::Material(AnimationMaterialTrack {
                        limit: -1.0,
                        keys: vec![AnimationMaterialKey { a: 0xffff_ffff, b: 0xffff_ffff, duration: [0.0, -1.0], ..AnimationMaterialKey::default() }],
                        secondary: Some(-1),
                        secondary_operation: 5,
                        mask: 0xf,
                        ..AnimationMaterialTrack::default()
                    }),
                    AnimationTrack::MaterialInterlocked(AnimationMaterialInterlockedTrack {
                        keys: vec![
                            (0xff4e_40ff, 7.787),
                            (0xff4e_40ff, 15.564),
                            (0xffff_bd35, 15.565),
                            (0xffff_bd35, 23.361),
                        ],
                        mode: 3,
                        operation: 4,
                        node_id: 0,
                    }),
                ],
                ..AnimationProgram::default()
            },
            vec![3],
            [None, None],
        );
        node2.material = Some(0xffff_ffff);

        let mut node3 = ms_node(
            3,
            AfncNodeKind::Group,
            AnimationProgram {
                initial: vec![AnimationTrack::Material(AnimationMaterialTrack {
                    limit: -1.0,
                    keys: vec![AnimationMaterialKey { a: 0xff6c_d2ff, b: 0xff6c_d2ff, duration: [0.0, -1.0], ..AnimationMaterialKey::default() }],
                    secondary: Some(-1),
                    secondary_operation: 4,
                    mask: 0xf,
                    ..AnimationMaterialTrack::default()
                })],
                ..AnimationProgram::default()
            },
            Vec::new(),
            [None, None],
        );
        node3.material = Some(0xffff_ffff);

        let scene = AfncScene {
            resources: Vec::new(),
            nodes: vec![
                ms_node(0, AfncNodeKind::Root, AnimationProgram::default(), vec![1], [None, None]),
                node1,
                node2,
                node3,
            ],
            root_index: 0,
            camera_eye: [0.0; 3],
            camera_target: [0.0; 3],
            camera_fov: 0.0,
            camera_near: 0.0,
            camera_far: 0.0,
            duration_seconds: 0.5,
            uid: 0,
        };

        let frame = frame_at(&scene, AnimationStart::Default, 1);
        let interlock = frame.nodes[2].interlocked.expect("node[2] must defer MaterialInterlocked");
        let secondary = frame.nodes[3].interlocked_secondary.expect("node[3] must record interlocked_secondary from node[2]");
        assert_eq!(secondary.source, 2);

        let track = interlocked_track(&scene.nodes[2], &interlock).expect("interlocked track exists");

        // Normal hand height (y = 15.574 cab): emerald-cyan 0xFF6C9B35.
        let mut world_ok = IDENTITY;
        world_ok[1][3] = 15.574;
        let node2_ok = interlocked_color(track, interlock.base, &world_ok, None).expect("world Y evaluation succeeds");
        assert_eq!(node2_ok, 0xffff_bd35);
        assert_eq!(apply_interlocked_secondary(node2_ok, &secondary), 0xff6c_9b35);

        // Low-hand warning height (y = 10.0 cab <= 15.564): warning red-orange 0xFF2134FF.
        let mut world_low = IDENTITY;
        world_low[1][3] = 10.0;
        let node2_low = interlocked_color(track, interlock.base, &world_low, None).expect("world Y evaluation succeeds");
        assert_eq!(node2_low, 0xff4e_40ff);
        assert_eq!(apply_interlocked_secondary(node2_low, &secondary), 0xff21_34ff);
    }
}
