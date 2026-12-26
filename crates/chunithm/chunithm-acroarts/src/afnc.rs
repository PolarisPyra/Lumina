//! SEGA AcroArts `FILS` / `AFNC` / `AFRC` scene graph and resource container parser.
//!
//! Decodes any CHUNITHM stage (`st_*.afb`), notefield (`nf_*.afb`), or gameplay VFX
//! (`CHU_EF_*.afb`) archive into a self-contained [`AfncScene`].

use std::collections::HashSet;
use std::sync::Arc;

use crate::svo::SvoModel;
use crate::uvc::UvcAnimation;
use lumina_graphics::dds::{Texture, WrapMode};
use lumina_graphics::raster::{BlendMode, GpuTexture};

/// One embedded resource inside an `.afb` `AFRC` archive.
#[derive(Debug, Clone)]
pub enum AfrcResource {
    Svo(Arc<SvoModel>),
    Uvc(Arc<UvcAnimation>),
    Dds {
        name: String,
        texture: GpuTexture,
        is_dxt1: bool,
    },
    Unknown {
        name: String,
    },
}

/// One `T100` animation channel block (`0x74` bytes).
#[derive(Debug, Clone, Copy)]
pub struct AfncTransformChannel {
    /// `0` = node TRS, `1` = camera eye, `2` = camera target.
    pub target_id: u32,
    /// `0` = static / keyframe, `1` = continuous per-frame velocity, `3` = ping-pong / oscillation.
    pub mode: u32,
    /// `0` = translation, `1` = rotation (deg), `2` = scale.
    pub channel: u32,
    pub duration_frames: f32,
    pub fps: f32,
    pub start: [f32; 3],
    pub delta_or_end: [f32; 3],
    /// Whether `delta_or_end` carries a real animated endpoint (rather than unused zeros).
    pub has_end: bool,
}

/// One `T106` keyframe transform entry (`0x5c` bytes).
#[derive(Debug, Clone, Copy)]
pub struct AfncTransformKey {
    /// `0` = translation, `1` = rotation (deg), `2` = scale.
    pub channel: u32,
    /// Keyframe timestamp in 60 fps frames.
    pub frame: f32,
    pub value: [f32; 3],
}

/// Color keyframe for `T300` or `6001008` particle emitters.
#[derive(Debug, Clone, Copy)]
pub struct AfncColorKey {
    /// Straight RGBA in `0.0..=1.0`.
    pub color: [f32; 4],
    /// Duration or timestamp in frames (60 fps).
    pub frames: f32,
}

/// Sprite flipbook animation (`T401`) for `t=200` 2D/3D sprites.
#[derive(Debug, Clone, Copy)]
pub struct AfncFlipbook {
    pub columns: u32,
    pub rows: u32,
    pub first_index: u32,
    pub frame_count: u32,
    pub frames_per_cell: f32,
}

/// 2D/3D Sprite node data (`t=200`).
#[derive(Debug, Clone, Copy)]
pub struct AfncSpriteSpecification {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub uv_rectangle: [f32; 4],
    pub texture_index: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    pub flipbook: Option<AfncFlipbook>,
    pub is_fullscreen_background: bool,
    /// `Sgl2DPrimitive` data `+0xc` (f32): the depth offset its sort getter (`0x1524080`)
    /// adds to the world Z. `-1.0` on all but one retail sprite.
    pub z: f32,
}

/// Explicit vertex from AcroArts modifier `102` (`M102`) on `t=204` 3D quad nodes.
#[derive(Debug, Clone, Copy)]
pub struct AfncQuadVertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

/// Vertices of the strip a `102` modifier gives a quad.
const QUAD_VERTEX_COUNT: usize = 4;

/// 3D textured plane/sky backdrop (`t=204`) or horizontal cloud/sea sheet (`t=205`).
#[derive(Debug, Clone, Copy)]
pub struct AfncQuad3DSpecification {
    pub width: f32,
    pub height: f32,
    pub texture_index: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    /// `true` for horizontal XZ plane (`t=205`, e.g. AIR clouds/horizon), `false` for vertical XY (`t=204`, e.g. AIR sky).
    pub horizontal: bool,
    /// Optional 4-vertex triangle-strip geometry from `M102` (`[v0, v1, v2, v3]` -> `(0,1,2), (2,1,3)`).
    pub custom_vertices: Option<[AfncQuadVertex; QUAD_VERTEX_COUNT]>,
}

/// 3D `.svo` Model node data (`t=6001001`).
#[derive(Debug, Clone)]
pub struct AfncModelSpecification {
    pub svo_index: usize,
    /// Motion modifier `400` (`EscMotion`): one `.uvc` per motion index, `None` where the
    /// entry names no resource.
    pub uvc_animations: Vec<Option<usize>>,
    /// UV motion modifier `402`: one `.uvc` per motion index.
    pub uvc_uvs: Vec<Option<usize>>,
}

impl AfncModelSpecification {
    /// Motion `0`, the one a model shows before any `MomMotionSet` picks another.
    #[must_use]
    pub fn uvc_animation_index(&self) -> Option<usize> {
        self.uvc_animations.first().copied().flatten()
    }

    #[must_use]
    pub fn uvc_uv_index(&self) -> Option<usize> {
        self.uvc_uvs.first().copied().flatten()
    }
}

/// One animated scale keyframe of a `6001008` particle emitter (`+08/+0c`, stride `0x20`).
#[derive(Debug, Clone, Copy)]
pub struct AfncParticleScaleKey {
    pub scale: [f32; 2],
    pub duration_frames: f32,
}

/// One velocity/accel/radial physics vector of a `6001008` particle emitter (`+10/+14`, stride `0x34`).
#[derive(Debug, Clone, Copy)]
pub struct AfncParticlePhysics {
    /// `0` = linear velocity, `1` = acceleration (`0.5*a*t^2`), `2` = radial velocity.
    pub kind: u8,
    pub start_frame: f32,
    pub end_frame: f32,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// One force timeline keyframe of a `6001008` particle emitter (`+18/+1c`, stride `0x28`).
#[derive(Debug, Clone, Copy)]
pub struct AfncParticleForceKey {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub duration_frames: f32,
}

/// Flipbook UV animation settings of a `6001008` particle emitter (`+bc..+d0`).
#[derive(Debug, Clone, Copy)]
pub struct AfncParticleFlipbook {
    pub u_division: u32,
    pub v_division: u32,
    pub random_start: bool,
    pub frame_count: u32,
    pub frames_per_cell: f32,
    pub looping: bool,
}

/// Deterministic particle emitter data (`t=6001008` `SglBasicParticle` or `t=209`).
#[derive(Debug, Clone)]
pub struct AfncParticleSpecification {
    pub texture_index: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    pub is_2d_emitter: bool,
    /// Emit shape (`+30`): `2|11|12` = box, `3` = XZ disc, else sphere.
    pub emit_shape: u32,
    /// Shape extents (`+34/+38/+3c`): box full extents, or radius in `[0]`.
    pub emit_extents: [f32; 3],
    /// Coordinate space (`+44`): `0` = local, `1` = emit-world, `2` = world.
    pub space_mode: u32,
    /// Maximum simultaneous particle pool (`+54`).
    pub max_particles: u32,
    /// Initial prewarm time added to animation frame (`+5c`).
    pub prewarm_frames: f32,
    /// Frames between emissions (`+60`).
    pub emit_interval: f32,
    /// Random per-particle time-rate multiplier (`+64`).
    pub time_rate_random: f32,
    /// Max particles per emission (`max(+68, +6c)`).
    pub emit_count_high: u32,
    /// Cull ratio `(hi - lo) / hi` used by `lerp(1, r, cull_var) < 0.5` in `ParticleSystem.h`.
    pub emit_cull_var: f32,
    /// Emit stop mode (`+70`): `0` = continuous, `1` = total count limit, `2` = time limit.
    pub emit_stop_mode: u32,
    /// Emit stop threshold (`+74`): count (`mode == 1`) or frames (`mode == 2`).
    pub emit_stop_parameter: f32,
    /// Particle lifetime in 60 Hz frames (`+7c`).
    pub life_frames: f32,
    /// Independent width range (`+80/+84`).
    pub width_range: [f32; 2],
    /// Independent height range (`+88/+8c`); `None` locks height to sampled width (square).
    pub height_range: Option<[f32; 2]>,
    /// Initial quad rotation range in radians (`+90/+94 * TAU / 65536`).
    pub rotation_range: [f32; 2],
    /// Quad angular velocity range in radians/frame (`+98/+9c * TAU / 65536`).
    pub rotation_velocity_range: [f32; 2],
    /// Billboard mode (`+a0`): `0` = non-billboard local XY, `1` = screen, `2` = Y-axis.
    pub billboard_mode: u32,
    /// Optional flipbook UV sprite-sheet config (`+bc..+d0`).
    pub flipbook: Option<AfncParticleFlipbook>,
    /// Camera distance fade near/far (`+dc`, `+e0`).
    pub min_distance: f32,
    pub max_distance: f32,
    /// Color timeline keyframes (`+00/+04`, stride `0x1c`).
    pub color_keys: Vec<AfncColorKey>,
    pub color_keys_alternate: Vec<[f32; 4]>,
    /// Scale timeline keyframes (`+08/+0c`, stride `0x20`).
    pub scale_keys: Vec<AfncParticleScaleKey>,
    /// Velocity/accel/radial physics blocks (`+10/+14`, stride `0x34`).
    pub physics_vectors: Vec<AfncParticlePhysics>,
    /// Force timeline keyframes (`+18/+1c`, stride `0x28`).
    pub force_keys: Vec<AfncParticleForceKey>,
    /// Speed/decel timeline (`+20/+24`, stride `0x08`: `(speed_mult, duration_frames)`).
    pub deceleration_keys: Vec<(f32, f32)>,
    /// Exe-exact `SglBasicParticle` parameters (`t=6001008` only).
    pub basic: Option<Box<super::particle::BasicParticleParameters>>,
    /// Exe-exact `Sgl2DParticle2` parameters (`t=209` only).
    pub sgl2d: Option<Box<super::particle2d::Sgl2DParameters>>,
    /// Exe-exact `SglParticle2` parameters (`t=205` only).
    pub sgl3d: Option<Box<super::particle3d::Sgl3DParameters>>,
}

/// Stage camera data (`t=6000001`).
#[derive(Debug, Clone, Copy)]
pub struct AfncCameraSpecification {
    pub fov_degrees: f32,
    pub near: f32,
    pub far: f32,
    /// Record `+0x00`: roll in degrees, the start value of camera param `4` (base ctor
    /// `0x14b23e0`). The camera update `0x14b2c90` hands param `4` to the camera object's
    /// roll `+0xbc` (`0x12b0320`) only while this is `>= 0`; retail `-1` disables it.
    pub roll_degrees: f32,
    /// Record `+0x2c`: `0` adds the camera node's world translation to the eye and target
    /// (`0x14b2f8a`); every retail camera has `0`.
    pub offset_flag: u32,
    /// Record `+0x44`/`+0x48`/`+0x4c`: the eye's record id (`< 0` none), `1` translation
    /// only, the bone index (`< 0` none). The target's are at `+0x50`/`+0x54`/`+0x58`.
    pub eye: AfncCameraLink,
    pub target: AfncCameraLink,
}

/// Where a camera takes its eye or target from (`0x14b2d0d`): the world matrix of the first
/// node with this record id (`0x12a3ca0`, pre-order from the scene root).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AfncCameraLink {
    pub id: i32,
    pub mode: i32,
    pub index: i32,
}

impl AfncCameraLink {
    pub const NONE: Self = Self { id: -1, mode: 0, index: -1 };
}

/// Stage light type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AfncLightKind {
    Ambient,
    Parallel,
    Point { start_radius: f32, end_radius: f32 },
    Fog { mode: u32, start: f32, end: f32, min_alpha: f32, max_alpha: f32 },
    Hemisphere,
    Rim { power: f32, intensity: f32 },
    ShadowParallel,
    ReflectionMap { intensity: f32 },
    SphereEnvironmentMap { intensity: f32 },
}

/// `SglLocusBelt@star` (`t=103`, ctor `0x13430b0`): a camera-facing ribbon through the node's
/// world position over the last `history` game frames. Data block `0x30` bytes.
#[derive(Debug, Clone, Copy)]
pub struct AfncLocusBeltSpecification {
    /// `+0x00`: `1` keeps the history in the node's parent space (unused by retail data).
    pub world_mode: u32,
    /// `+0x04`: `0` linear, `1` Kochanek-Bartels spline, anything else keeps the last points.
    pub interpolation: u32,
    /// `+0x08`: history length in game frames.
    pub history: u32,
    /// `+0x0c`: segments (the ctor clamps it to `history - 1` for linear trails).
    pub segments: u32,
    /// `+0x10`/`+0x14`: full width at the head and the tail.
    pub width: [f32; 2],
    /// `+0x18`/`+0x1c`: alpha (0..255) at the head and the tail.
    pub alpha: [i32; 2],
    /// `+0x20`: world length of one texture repeat.
    pub uv_length: f32,
    /// `+0x24`: shift of every point toward the camera.
    pub camera_offset: f32,
    /// `+0x28`: recompute the ribbon side per point (else the head's side for all).
    pub per_point_side: bool,
    /// `+0x2c`: texture U follows travelled distance.
    pub distance_uv: bool,
    pub texture_index: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
}

/// One end of an [`AfncLocusFlagSpecification`] (stride `0x2c`).
#[derive(Debug, Clone, Copy, Default)]
pub struct AfncLocusFlagEnd {
    /// `+0x00`: `0` the flag node's own world (the only mode retail data uses).
    pub space: u32,
    /// `+0x04`: node index for the other space modes.
    pub node: u32,
    /// `+0x08`: `1` takes only the position of the space matrix.
    pub position_only: bool,
    /// `+0x0c`: bone index, `-1` none.
    pub bone: i32,
    /// `+0x10`: spread along the flag (`0` none, `1` linear, `2` sine).
    pub spread: u32,
    /// `+0x14`: spread amount.
    pub spread_amount: f32,
    /// `+0x18`: local position of the end.
    pub offset: [f32; 3],
    /// `+0x28`: colour (`0xAABBGGRR`).
    pub color: u32,
}

/// `SglLocusFlag` (`t=102`, ctor `0x1511e70`): a strip between two points carried by the node,
/// trailing over the last `history` clock ticks. Data block `0x78` bytes.
#[derive(Debug, Clone, Copy)]
pub struct AfncLocusFlagSpecification {
    /// `+0x00`: `0` linear, `1` Kochanek-Bartels spline.
    pub interpolation: u32,
    /// `+0x04`: history length in clock ticks.
    pub history: u32,
    /// `+0x08`: segments (clamped to `history - 1` for linear flags).
    pub segments: u32,
    /// `+0x0c`/`+0x10`: alpha (0..255) at the head and the tail.
    pub alpha: [i32; 2],
    /// `+0x14`: world length of one texture repeat.
    pub uv_length: f32,
    /// `+0x18`: shift of every point toward the camera.
    pub camera_offset: f32,
    /// `+0x1c`/`+0x48`: the two ends.
    pub ends: [AfncLocusFlagEnd; 2],
    /// `+0x74`: texture U follows travelled distance.
    pub distance_uv: bool,
    pub texture_index: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
}

/// One `SglFilterColor2` (`6001205`) keyframe (stride `0x1c` = 28 bytes, `chusanApp.exe @ 0x13181a0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AfncColorGradeKey {
    pub frame: f32,
    pub tint: [f32; 4],
    pub saturation: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub gamma: f32,
    pub power: f32,
}

/// Stage post-process filter parameters (`SglFilterBloom` `6001203`/`6001213`, `SglFilterColor2` `6001205`,
/// `SglFilterDof` `6001208`, `SglFilterMlaa` `6001211`).
#[derive(Debug, Clone)]
pub enum AfncFilterSpecification {
    Bloom { intensity: f32 },
    ColorGrade { looping: bool, keys: Vec<AfncColorGradeKey> },
    Dof,
    Mlaa,
    Other,
}

/// Channel value of the ambient light until the manifest's `LightAmbient` node sets one.
const DEFAULT_STAGE_AMBIENT: f32 = 0.65_f32;

/// Parsed `st_effect_use_list.afb` (`AcroartsTableRecord[57]` `FLT_ST_Use`) stage-effect registry.
///
/// CHUNITHM preloads this 16-node scene at startup to register the 15 supported AcroArts stage
/// light, wind, and post-process filter classes (`6001100`..`6001213`) and their engine defaults.
#[derive(Debug, Clone)]
pub struct StageEffectUseList {
    pub scene: AfncScene,
    /// All non-root AcroArts node type IDs declared in `st_effect_use_list.afb`.
    pub registered_node_types: HashSet<u32>,
    /// Default lights declared in the manifest (`Ambient`, `Parallel`, `Point`, `Fog`, `Hemisphere`,
    /// `ReflectionMap`, `Rim`, `SphereEnvironmentMap`, `ShadowParallel`).
    pub default_lights: Vec<AfncLightKind>,
    /// Default post-process filters declared in the manifest (`Bloom`, `ColorGrade`, `Dof`, `Mlaa`).
    pub default_filters: Vec<AfncFilterSpecification>,
    /// Default ambient color extracted from the manifest's `LightAmbient` (`6001100`) node.
    pub default_ambient: [f32; 3],
}

impl StageEffectUseList {
    /// Parses `st_effect_use_list.afb` bytes into a typed [`StageEffectUseList`].
    #[must_use]
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let scene = AfncScene::parse(raw)?;
        let mut registered_node_types = HashSet::new();
        let mut default_lights = Vec::new();
        let mut default_filters = Vec::new();
        let mut default_ambient = [DEFAULT_STAGE_AMBIENT; 3];

        for node in &scene.nodes {
            if matches!(node.kind, AfncNodeKind::Root) {
                continue;
            }
            registered_node_types.insert(node.node_type);
            match &node.kind {
                AfncNodeKind::Light(light) => {
                    if matches!(light, AfncLightKind::Ambient) {
                        default_ambient = [node.color[0], node.color[1], node.color[2]];
                    }
                    default_lights.push(*light);
                }
                AfncNodeKind::Filter(filter) => default_filters.push(filter.clone()),
                _ => {}
            }
        }

        Some(Self {
            scene,
            registered_node_types,
            default_lights,
            default_filters,
            default_ambient,
        })
    }

    /// Returns whether `node_type` is registered in `st_effect_use_list.afb`.
    #[must_use]
    pub fn supports_node_type(&self, node_type: u32) -> bool {
        self.registered_node_types.contains(&node_type)
    }
}

/// 3D oriented or billboard sprite quad (`t=100`, used by `CHU_EF_Tap_reaction`, `KeyBeam`, `Tap_text`, `Slide_Keep`).
#[derive(Debug, Clone, Copy)]
pub struct AfncSprite3DSpecification {
    pub width: f32,
    pub height: f32,
    pub texture_index: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    pub billboard: bool,
    pub flipbook: Option<AfncFlipbook>,
    pub uv_crop: Option<[f32; 4]>,
    pub material_color: [f32; 4],
    pub additive: bool,
    /// The node's first two textures when it has both, before [`bake_modulated_dds`] merged
    /// them into `texture_index`: Mom-driven draws sample each with its own UV set.
    pub dual: Option<[usize; 2]>,
    /// Address modes of the second `300` modifier's texture.
    pub dual_wrap: (WrapMode, WrapMode),
}

/// `SglSolid` (`106`): a procedural sphere, box, cylinder or ring (see `solid`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AfncSolidSpecification {
    pub parameters: super::solid::SolidParameters,
    /// First `300` modifier's resource; untextured when it names no texture.
    pub texture_index: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
}

/// Node payload variant.
#[derive(Debug, Clone)]
pub enum AfncNodeKind {
    Root,
    Group,
    LightGroup(u32),
    LightMask(u32),
    Sprite(AfncSpriteSpecification),
    Sprite3D(AfncSprite3DSpecification),
    LocusBelt(AfncLocusBeltSpecification),
    LocusFlag(AfncLocusFlagSpecification),
    Solid(AfncSolidSpecification),
    Quad3D(AfncQuad3DSpecification),
    Model(AfncModelSpecification),
    Particle(AfncParticleSpecification),
    Camera(AfncCameraSpecification),
    Light(AfncLightKind),
    TimeRate(AfncTimeRateSpecification),
    Wind { strength: [f32; 3], period: f32 },
    Filter(AfncFilterSpecification),
}

/// One `SglTimeRate` (`6001016`) key: rate `value` reached over `dur` node frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AfncTimeRateKey {
    pub duration: f32,
    /// Already `0` for a `hold` key, as the ctor `0x1321ab0` writes it.
    pub value: f32,
    /// Flag dword: the children's rate is clamped so their clock catches up to the
    /// curve integral through this key (`0x1321dd0`).
    pub hold: bool,
}

/// `SglTimeRate` data (`+0` loop flag, `+4` key count, `+8` 12-byte keys).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AfncTimeRateSpecification {
    pub looping: bool,
    pub keys: Vec<AfncTimeRateKey>,
}

impl AfncTimeRateSpecification {
    /// Rate when the curve is constant (one key, or every key equal and none held).
    #[must_use]
    pub fn constant(&self) -> Option<f32> {
        let first = self.keys.first()?;
        self.keys.iter().all(|k| !k.hold && k.value.to_bits() == first.value.to_bits()).then_some(first.value)
    }
}

/// One `MomMatrix` (track `100`) channel, `0x74` bytes, as read by ctor `0x14db610` and
/// update `0x14dbc00` in `chusanApp.exe`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationMatrixChannel {
    /// `+0x00` value mode `0..=7` (`0/4` set, `1` linear, `5` velocity, `2/6` accel, `3/7` sine).
    pub mode: u32,
    /// `+0x04` `0` translate, `1` rotate (degrees), `2` scale.
    pub kind: u32,
    /// `+0x08` translate sub-mode.
    pub sub: i32,
    /// `+0x0c` `0` table seeded by node, `1` table seeded by param, `2` global rand once, `3` global rand every frame.
    pub random_mode: u32,
    /// `+0x10` time source (`0` = Mom elapsed).
    pub time_source: u32,
    /// `+0x14` one random scalar for all axes.
    pub uniform: bool,
    /// `+0x18` first active frame.
    pub start: f32,
    /// `+0x1c` last active frame (`< 0` = none).
    pub end: f32,
    /// `+0x20` keep the last value after `end`.
    pub hold: bool,
    /// `+0x24/+0x28` sine period range in frames.
    pub period: [f32; 2],
    /// `+0x2c/+0x30` sine phase range in degrees.
    pub phase: [f32; 2],
    /// `+0x34` / `+0x44` value A range.
    pub a: [[f32; 4]; 2],
    /// `+0x54` / `+0x64` value B range.
    pub b: [[f32; 4]; 2],
}

/// `MomMatrix` (track `100`) payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationMatrixTrack {
    /// `P+0` `0` node world, `1` camera eye object, `2` camera target object.
    pub target: u32,
    pub channels: Vec<AnimationMatrixChannel>,
}

/// One `MomMatrixGoal` (track `106`) entry, `0x5c` bytes (`0x14df420`, `0x14e0740`, `0x14e1160`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationGoalEntry {
    /// `+0x00` goal value.
    pub goal: [f32; 4],
    /// `+0x10` other end of the random goal range.
    pub alternate: [f32; 4],
    /// `+0x20` start frame (`< 0` = after the previous entry).
    pub start: f32,
    /// `+0x24` `0` translate, `1` rotate, `2` scale.
    pub kind: u32,
    /// `+0x28` interpolation (`0` eased approach, `1` constant speed, `2` velocity).
    pub interpolation: u32,
    /// `+0x2c/+0x30` duration range in frames (`hi < 0` = fixed `lo`).
    pub duration: [f32; 2],
    /// `+0x34` goal space (only read in goal mode `3`).
    pub space: u32,
    /// `+0x38` easing (`0` linear, `1` sine out, `2` sine in, `3` pow, `4` root).
    pub easing: u32,
    /// `+0x3c` easing exponent.
    pub exponent: f32,
    /// `+0x40` alternate kind-0 accumulator (`0x14e1730`).
    pub alternate_accumulator: u32,
    /// `+0x54` random goal between `alt` and `goal`.
    pub random_goal: bool,
    /// `+0x58` one random position for all axes.
    pub uniform_t: bool,
}

/// `MomMatrixGoal` (track `106`) payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationGoalTrack {
    pub entries: Vec<AnimationGoalEntry>,
    /// `H+0x08` `-1` node world, otherwise object id.
    pub target: i32,
    /// `H+0x0c` goal mode.
    pub mode: u32,
    /// `H+0x10` extra loops (`-1` forever).
    pub loops: i32,
    /// `H+0x14` keep the finished matrix as the next loop's base.
    pub keep: bool,
    /// `H+0x18` re-roll random goals and durations on each loop.
    pub reroll: bool,
}

/// `i32` words of one action record.
const ACTION_WORDS: usize = 7;

/// `MomChangeState` (track `751`) payload (`0x14f6660`, actions via `0x14c94e0`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationChangeStateTrack {
    /// `P+0x00` fires before the Mom disables itself (`<= 0` = unlimited).
    pub max_fires: i32,
    /// `P+0x04` condition (`0` = elapsed frames).
    pub condition: u32,
    /// `P+0x08` frame threshold.
    pub threshold: i32,
    /// `P+0x14` actions, `0x1c` bytes each: `[type, scope, _, tag, b, a, _]`.
    pub actions: Vec<[i32; ACTION_WORDS]>,
}

/// One AcroArts Mom track as the exe instantiates it.
#[derive(Debug, Clone, PartialEq)]
pub enum AnimationTrack {
    Matrix(AnimationMatrixTrack),
    Goal(AnimationGoalTrack),
    ChangeState(AnimationChangeStateTrack),
    TimeRate(AnimationTimeRateTrack),
    TurnCamera(AnimationTurnCameraTrack),
    PlaceLinear(AnimationPlaceLinearTrack),
    PlaceFan(AnimationPlaceFanTrack),
    MatrixErase(AnimationMatrixEraseTrack),
    MatrixErase2(AnimationMatrixErase2Track),
    MultiCoordinate(AnimationMultiCoordinateTrack),
    UvScroll(AnimationUvScrollTrack),
    UvSet(AnimationUvSetTrack),
    Pattern(AnimationPatternTrack),
    Material(AnimationMaterialTrack),
    MotionSet(AnimationMotionSetTrack),
    PlaceIndividual(AnimationPlaceIndividualTrack),
    Coordinate(AnimationCoordinateTrack),
    ModelTextureChange(AnimationModelTextureChangeTrack),
    EssenceSet(AnimationEssenceSetTrack),
    MaterialInterlocked(AnimationMaterialInterlockedTrack),
    SendParameter(AnimationSendParameterTrack),
    Other(u32),
}

/// One `MomSendParam` key (`0x18` bytes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationSendParameterKey {
    /// `+0x00`: `0` constant, `1` linear, `3` sine; the rest are not modelled.
    pub kind: u32,
    /// `+0x04`/`+0x08`/`+0x0c`/`+0x10`.
    pub v: [f32; 4],
    /// `+0x14`: key length in node frames (`<= -1` never ends).
    pub duration: f32,
}

/// `MomSendParam` (track `900`, ctor `0x14f6a50`, update `0x14f6cc0` → `0x14f6e20`): a key
/// curve whose value goes to a node parameter each frame (`0x14f7ae0`), mode `0` through the
/// target's vfunc `+0x74` (`0x12a58d0`, `params[id]` when `id < node+0xec`).
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationSendParameterTrack {
    /// `P+0x00`: start offset source (`0x14f7a80`); only `0` (none) is modelled.
    pub offset_mode: u32,
    /// `P+0x04`: the first update runs the curve until this time (`0x14f6dc0`).
    pub start: f32,
    /// `P+0x08`: end time after `start`, `< 0` never.
    pub end: f32,
    /// `P+0x0c`: at `end`, hold the value (`!= 0`) or stop.
    pub end_hold: bool,
    pub keys: Vec<AnimationSendParameterKey>,
    /// `P+0x18`: `0` first child, `3` this node, `4` parent, `5` this node and its first
    /// child, `1`/`2` by id (not modelled).
    pub target: u32,
    pub target_id: i32,
    /// `P+0x20`: `0` sets a node parameter; others are not modelled.
    pub mode: u32,
    /// `P+0x28`: parameter index.
    pub parameter: i32,
    /// `P+0x2c`: past the last key `1` hold, `2` restart at key `0`, other values stop.
    pub end_mode: u32,
    /// `P+0x30`: next key `0`/`1` sequential, `2` same, `3` random, `< 0` same.
    pub order: i32,
    /// `P+0x34`: `0` advance by the node step `+0xd0`, other values by `1`.
    pub time_mode: u32,
    /// `P+0x38`: `1` clamp to `[bounds[1], bounds[0]]`, `2` wrap.
    pub clamp: u32,
    /// `P+0x3c` upper, `P+0x40` lower bound.
    pub bounds: [f32; 2],
}

/// `MomMaterialInterlocked` (track `302`, ctor `0x14f05b0`, update `0x14f07d0`): each frame
/// a scalar from the node's position against the camera picks a colour off a gradient, which
/// the op blends into the node's material colour.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationMaterialInterlockedTrack {
    /// `P+0x04` (`P+0x00` entries): `(colour 0xAABBGGRR, position)` in rising position.
    pub keys: Vec<(u32, f32)>,
    /// `P+0x08`: `0` eye distance, `1` view angle, `2`/`3`/`4` world x/y/z, `5` the sent
    /// parameter, `6` facing angle, `7` distance to node `P+0x10`.
    pub mode: u32,
    /// `P+0x0c`: `0x14cc210` op of (material, gradient).
    pub operation: u32,
    /// `P+0x10`: mode `7`'s node id.
    pub node_id: i32,
}

/// `MomEssenceSet` (track `700`, ctor `0x14f5cc0`, update `0x14f5f30`): picks the index of one
/// node resource (an `EscTexture` `300`, `EscMotion` `400`, ... list), found by its type with
/// `0x12ad5b0`, through the resource's vfunc `+4`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationEssenceSetTrack {
    /// Header `+0x1c`: the resource slot `0x12ad5b0` tries first.
    pub resource_preference: i32,
    /// `P+0x00`: the resource type to drive.
    pub resource_type: u32,
    /// `P+0x04`: mode `0` the index (`-1` random); mode `1` the copies per index.
    pub index: i32,
    /// `P+0x08`: `0` fixed, `1` from the copy serial (`+0xe4`), `2` keyed by the node clock.
    pub mode: u32,
    /// `P+0x10` (`P+0x0c` entries of `0xc` bytes): mode `2` keys `(index, from, to)`; `to == 0`
    /// means open ended.
    pub keys: Vec<(i32, f32, f32)>,
}

/// `MomModelTexChange` (track `6002003`, ctor `0x13258e0`, update `0x1325b50`): swaps one
/// texture of an `SglBasicModel` for an entry of the node's `300` resource list, picked from
/// the motion clock.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationModelTextureChangeTrack {
    /// Header `+0x1c`: the node resource the ctor prefers (`0x12ad5b0`); `-1` in all retail data.
    pub resource_preference: i32,
    /// `P+0x00`: `>= 0` the material slot (model vfunc `0xa0`), else match by name (`0xa4`).
    pub slot: i32,
    /// `P+0x04`: the layer's original texture file name (stevia `Image._fileName`), compared
    /// byte for byte.
    pub name: String,
    /// `P+0x08`: frames per entry (divisor floored at `1e-4`).
    pub speed: f32,
    /// `P+0x0c`: wrap the entry index instead of holding the last one.
    pub looped: bool,
    /// `P+0x10`: first entry.
    pub start: i32,
    /// `P+0x14`: last entry (`< 0`: only `start`).
    pub end: i32,
    /// `P+0x18`: the ctor rolls a start offset in `[lo, hi + 1]`.
    pub random: bool,
}

/// One `MomPlaceIndividual` placement (`0x30` bytes): translate, rotate Z·Y·X, scale.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationPlaceEntry {
    /// `+0x00` translation.
    pub position: [f32; 3],
    /// `+0x10` X, Y, Z rotation in degrees (applied Z first).
    pub rotation: [f32; 3],
    /// `+0x20` scale.
    pub scale: [f32; 3],
}

/// `MomPlaceIndividual` (track `202`, update `0x12c5f20`): picks one placement per node
/// and post-multiplies it onto the node matrix every frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationPlaceIndividualTrack {
    /// `P+0x00`: `0` the copy serial (`+0xe4`), `1`/`2` the seed table at seed base
    /// `0x12c2080`/`0x12c20a0`, `3` one roll of the RNG, other values a new roll every frame.
    pub mode: u32,
    /// `P+0x04` count, `P+0x08` entries.
    pub entries: Vec<AnimationPlaceEntry>,
}

/// One `MomCoordinate` attachment (`0x14` bytes, the copy index picks one).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationCoordinateEntry {
    /// `+0x00`: `0` node `id`'s matrix, `-1` the scene root, `-2`/`-3` camera paths,
    /// `-4` node `id`'s bone.
    pub mode: i32,
    /// `+0x04` node id, searched from the root (`0x12a3ca0`).
    pub id: i32,
    /// `+0x08` `1` keeps only the translation.
    pub translation_only: bool,
    /// `+0x0c` bone index (`-1` look the bone up by `name`).
    pub index: i32,
    /// `+0x10` bone name.
    pub name: String,
}

/// `MomCoordinate` (track `250`, update `0x14b1a90`): attaches the node to another node's
/// coordinate system once (`0x12a5090` sets `+0x64`, `0x12a5050` the bone at `+0xf4`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationCoordinateTrack {
    /// `P+0x00` count, `P+0x04` entries.
    pub entries: Vec<AnimationCoordinateEntry>,
}

/// One `MomMotionSet` playlist entry (`0x5c` bytes at `P+0x20`, read by `0x14f3c30`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationMotionSetEntry {
    /// `+0x00` motion index in the target resource (`-1` = random).
    pub motion: i32,
    /// `+0x04` second argument of the resource's setMotion.
    pub parameter: i32,
    /// `+0x08` frames per node frame.
    pub speed: f32,
    /// `+0x0c` first frame (`-1` = random below the length when playing forward; below `0`
    /// the length when playing backward).
    pub start: f32,
    /// `+0x10` last frame (below `0` = the length forward, `0` backward).
    pub end: f32,
    /// `+0x14` loops (`0` = play once, negative = forever).
    pub repeat: i32,
    /// `+0x1c` set: the loop count is cut by a random amount at start (always `0` in the exe).
    pub random_repeat: bool,
    /// `+0x20` frames held at the end of each loop.
    pub loop_hold: f32,
    /// `+0x24` frames held at the end before the next entry.
    pub end_hold: f32,
    /// `+0x28` set: loops wrap from frame `0` (or the length backward), else from `start`.
    pub wrap_from_edge: bool,
    /// `+0x4c` frame the resource blends from when this entry is left.
    pub blend_from: f32,
    /// `+0x54`/`+0x58` actions (`0x1c` bytes, as `MomChangeState`'s) fired when this entry is
    /// left; `+0x50` enables them.
    pub actions: Vec<[i32; ACTION_WORDS]>,
}

/// `MomMotionSet` (track `600`, ctor `0x14f2a90`, update `0x14f2f20`): plays a playlist of
/// motions on one of the node's animation resources.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationMotionSetTrack {
    /// `P+0x00` resource: `0` motion (`400`), `1` camera (`600`), `2` `401`, `3` UV motion (`402`).
    pub target: u32,
    /// `P+0x04` entry order: `0` in turn, `1` random each time, `2` one random entry for good.
    pub order: u32,
    /// `P+0x08` passes over the list in order `0` (`0` = stop after the last, negative = forever).
    pub repeat: i32,
    /// `P+0x0c` random source of orders `1`/`2`: `0`/`1` the node's seeds, `2` the generator.
    pub random: u32,
    /// `P+0x10` set: blend into each new motion over `P+0x14` frames.
    pub blend: bool,
    pub blend_frames: i32,
    /// `P+0x18` matrix index re-applied at each entry (`-1` = none).
    pub matrix: i32,
    pub entries: Vec<AnimationMotionSetEntry>,
    /// `star::MomMotionSet` (`6000002`/`6000003`, ctor `0x132b500`): the base class with one
    /// more motion sentinel in its start `0x132c6a0` (`0x132c811`), entry motion `-2` plays the
    /// motion numbered by the node's copy index (`+0xe0`).
    pub star: bool,
}

/// One `MomMaterial` key (`0x28` bytes at `P+0x10`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnimationMaterialKey {
    /// `+0x00`/`+0x04` colours (`0xAARRGGBB`); sources `1`..`5` pick between them.
    pub a: u32,
    pub b: u32,
    /// `+0x08` blend of the key colour into the material colour (`0x14cc210`).
    pub operation: u32,
    /// `+0x0c` colour source: `0` `a`, `1`/`2` seeded pick, `3` random once per key,
    /// `4` random every `period` frames, `5` sine with period `period`, `6` the material colour.
    pub source: u32,
    /// `+0x10` period, `+0x14` its random maximum (used when `> -1`).
    pub period: [f32; 2],
    /// `+0x18` ease (`0x14c9290`) and `+0x1c` its exponent.
    pub ease: u32,
    pub exponent: f32,
    /// `+0x20` frames from the previous key, `+0x24` its random maximum (used when `> -1`).
    pub duration: [f32; 2],
}

/// `MomMaterial` (track `300`, ctor `0x14ef8e0`, update `0x14efcd0`): animates the colour of the
/// node's material resource (`101`) through its keys.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationMaterialTrack {
    /// `P+0x00` random start mode (`0` none; the data has no other) and `P+0x04` start frame.
    pub random_start: u32,
    pub start: f32,
    /// `P+0x08` frame limit (`< 0` none).
    pub limit: f32,
    pub keys: Vec<AnimationMaterialKey>,
    /// `P+0x14` `0` writes the material, `0xa` also the screen colour, others do not write.
    pub target: u32,
    /// `P+0x18`.
    pub looping: bool,
    /// `P+0x1c`/`P+0x20`: blend another material in: `< 0` the parent's, else the first node
    /// tagged with the id under the root.
    pub secondary: Option<i32>,
    /// `P+0x24` blend of the result into the secondary colour.
    pub secondary_operation: u32,
    /// `P+0x28` channels written: `1` byte 16 (B), `2` byte 8 (G), `4` byte 0 (R), `8` byte 24 (A)
    /// (`0xf` the whole colour).
    pub mask: u32,
}

/// `MomUvScroll` (track `403`, ctor `0x14f5390`, update `0x14f5670`): moves the texture
/// offset of up to three `300` resources of the node (`EscTexture` `+0x50/+0x54`, or the
/// per-material-slot offsets of an `SglBasicModel`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationUvScrollTrack {
    /// `P+0x00` `0` set, `1` add per step (or per interval), `2` sine between two points,
    /// `3` add once, `4` add every update (not scaled by the step).
    pub mode: u32,
    /// `P+0x04` model texture slot or resource index (`-1` all).
    pub layer: i32,
    /// `P+0x08` mode `1`: frames between steps (`<= 0` continuous); mode `2`: period.
    pub interval: f32,
    /// `P+0x0c` mode `2` phase in degrees.
    pub phase: f32,
    /// `P+0x10/+0x14` offset (mode `2`: first point).
    pub uv: [f32; 2],
    /// `P+0x18/+0x1c` mode `2` second point.
    pub end: [f32; 2],
}

/// `MomUvSet` (track `402`, ctor `0x14f44b0`, update `0x14f4910`): writes the texture rect
/// (`EscTexture` `+0x2c..+0x38`) of up to three `300` resources of the node.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationUvSetTrack {
    /// `P+0x00` `-1` every target, otherwise one target through `0x14f4ec0`.
    pub target: i32,
    /// `P+0x04` `0` set, `1` scroll, `2` sine.
    pub mode: u32,
    /// `P+0x08..+0x14` rect `[u0, v0, u1, v1]`.
    pub rectangle: [f32; 4],
    /// `P+0x18/+0x1c` mode `1` scroll per step (or per interval); mode `2` `[0]` is the period.
    pub speed: [f32; 2],
    /// `P+0x20` mode `1` interval in frames (`<= 0` continuous), mode `2` phase in degrees.
    pub interval: f32,
    /// `P+0x24` bit `0`/`1` mode `0` `u1`/`v1` are sizes, bit `2` modes `1`/`2` add to the rect.
    pub flags: u32,
}

/// `MomTexturePatternAnimation` (track `401`, ctor `0x14f0fe0`, update `0x14f1250`, advance
/// `0x14f1460`): steps through texture cells and writes the rect of the first `300` resource.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationPatternTrack {
    /// `P+0x00/+0x04` texture index range.
    pub texture: [i32; 2],
    /// `P+0x08` starts on a random texture.
    pub random_texture: bool,
    /// `P+0x0c/+0x10` repeat range.
    pub repeat: [i32; 2],
    /// `P+0x14` `0` row-major grid, `1` column-major grid, `2` rect table.
    pub layout: u32,
    /// `P+0x18/+0x1c` grid columns and rows (`< 1` rows means as many as columns).
    pub columns: i32,
    pub rows: i32,
    /// `P+0x20` frames per cell (`< 0` never advances).
    pub frames_per_cell: f32,
    /// `P+0x24/+0x28` cell range.
    pub cells: [i32; 2],
    /// `P+0x2c` `0` forward, `1` backward, `2` random.
    pub direction: u32,
    /// `P+0x30` start cell (`< 0` random cell and repeat).
    pub start: i32,
    /// `P+0x34` wraps at the end instead of holding.
    pub looping: bool,
    /// `P+0x38` written to the target's `+0x40`.
    pub target_flag: i32,
    /// `P+0x3c/+0x40` rect table for layout `2`.
    pub rectangles: Vec<[f32; 4]>,
}

/// `MME2` (track `6002001`, update `0x1324560`): splits the node's world matrix into
/// rotation (through a quaternion), translation and per-axis scale, and drops the flagged parts.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationMatrixErase2Track {
    /// `P+0x00` rotation becomes identity.
    pub rotation: bool,
    /// `P+0x04..0x0c` X/Y/Z translation becomes `0`.
    pub translation: [bool; 3],
    /// `P+0x10..0x18` X/Y/Z scale becomes `1`.
    pub scale: [bool; 3],
}

/// `MomMultiCoordinate` (track `6002002`, update `0x1325220`): replaces the node's world
/// matrix with another node's world (`coordinate_id` `-4` is the parent) times that node's model
/// bone `index` (`0x12f0490`: the animated model-space `air::BasicBone` matrix).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationMultiCoordinateTrack {
    /// `P+0x08` `-1`/`-2`/`-3` scene/camera paths, `-4` parent (every stage uses `-4`).
    pub coordinate_id: i32,
    /// `P+0x0c` `1` keeps only the translation.
    pub translation_only: bool,
    /// `P+0x10` bone index mode (`0` by index in all data).
    pub index_mode: u32,
    /// `P+0x14` bone index (`-1` no bone).
    pub index: i32,
    /// `P+0x1c` calls `0x14c94e0` when the bone lookup fails.
    pub notify: bool,
    /// `P+0x00`/`P+0x04` `{flag, index, name}` entries (12 bytes each).
    pub entries: Vec<(u32, i32)>,
}

/// `MomPlaceLinear` (track `200`, update `0x14f1710`): moves the node along the line
/// `from`→`to` by its copy index (createArgs `+0xdc` count, `+0xe0` index). Only the
/// `CorForester` spawner (`0x12c3700`) makes copies; scene loading (`0x12ea8d0`) creates every
/// AFB node with count `1`, index `0`, which takes the midpoint.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationPlaceLinearTrack {
    /// `P+0x00` (vec4, `w` unused).
    pub from: [f32; 3],
    /// `P+0x10`.
    pub to: [f32; 3],
}

/// `MomPlaceFanShaped` (track `201`, update `0x14f1bf0`): places or turns the node on an arc
/// by its copy index. A single copy (every AFB node) sits at angle `0`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationPlaceFanTrack {
    /// `P+0x00` `0` arc in YZ, `1` in XZ, `2` in XY.
    pub axis: u32,
    /// `P+0x04`/`P+0x08` arc start/end in degrees.
    pub start: f32,
    pub end: f32,
    /// `P+0x0c`.
    pub radius: f32,
    /// `P+0x10` `0` translate only, otherwise rotate then step out by the radius.
    pub rotate: u32,
}

/// `MomMatrixErase` (track `105`, update `0x14e3ef0`): strips parts of the node's world
/// matrix.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationMatrixEraseTrack {
    /// `P+0x00` resets the linear part to identity (moved into the Mom output).
    pub rotation: bool,
    /// `P+0x04..0x0c` zero the X/Y/Z translation.
    pub axes: [bool; 3],
}

/// `MomTurnCamera` (track `120`, ctor `0x14eabf0`, update `0x14eab40`): turns the node
/// matrix toward the current camera.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationTurnCameraTrack {
    /// `P+0x00` `0` minimal rotation of local +Z onto the eye (`0x14ebb50`), `1` basis
    /// `[up × D, up, D]` (`0x14ec110`), `2..=4` `0x14eafb0` (unused by the data).
    pub mode: u32,
    /// `P+0x04` offset along the node-to-eye direction (`0` in all data).
    pub distance: f32,
}

/// `MomTimeRate` (track `750`, ctor `0x14f60e0`, update `0x14f6310`): multiplies the node step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimationTimeRateTrack {
    /// `P+0x00` factor applied to the node's `+0xd0` step each update.
    pub rate: f32,
    /// `P+0x04` updates before the Mom disables itself (`<= 0` = unlimited).
    pub count: i32,
}

/// One motion record (`0x20` bytes at node `+0x40`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationMotion {
    /// `+0x00` motion id.
    pub id: i32,
    /// `+0x04` bit 0 resets the node clock, bit 1 overwrites the carried matrix.
    pub flags: u32,
    /// `+0x08` carry mode (`0` drop, `1` translation only, other = full matrix).
    pub carry_mode: u32,
    /// `+0x10` motion id used by lookup id `-2`.
    pub next_id: i32,
    pub tracks: Vec<AnimationTrack>,
}

/// Every Mom list of one node, read the way `AcroArtsNode` (`0x12a6320`, `0x12a69a0`) reads them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationProgram {
    /// `+0x48` tracks created once with the node.
    pub initial: Vec<AnimationTrack>,
    /// `+0x40/+0x44` motion records.
    pub motions: Vec<AnimationMotion>,
    /// `+0x4c` tracks updated after the motion tracks.
    pub post: Vec<AnimationTrack>,
    /// `+0x34` fallback motion id (`-1` = none).
    pub default_motion: i32,
}

/// Motion ids [`AnimationProgram::lookup`] resolves itself.
mod motion_lookup_id {
    /// The node's default motion.
    pub const DEFAULT: i32 = -1;
    /// The motion the current record names as its next one.
    pub const NEXT: i32 = -2;
}

/// [`AnimationProgram::default_motion`] of a node without one.
const NO_DEFAULT_MOTION: i32 = -1;
/// [`AnimationMatrixChannel::random_mode`] that takes a new global random value every frame.
const MATRIX_RANDOM_EVERY_FRAME: u32 = 3;
/// [`AnimationPlaceIndividualTrack::mode`] that rolls once; higher modes roll every frame.
const PLACE_MODE_ROLL_ONCE: u32 = 3;

impl AnimationProgram {
    /// `0x12a6180`: motion index for `id` (`-1` default, `-2` current record's next id).
    #[must_use]
    pub fn lookup(&self, id: i32, current: usize, strict: bool) -> Option<usize> {
        let find = |want: i32| self.motions.iter().position(|m| m.id == want);
        let fallback = || if self.default_motion == NO_DEFAULT_MOTION { None } else { find(self.default_motion) };
        let miss = if strict { None } else { Some(0) };
        match id {
            motion_lookup_id::DEFAULT => if self.default_motion == NO_DEFAULT_MOTION { Some(0) } else { fallback().or(miss) },
            motion_lookup_id::NEXT => {
                let next = self.motions.get(current).map_or(-1, |m| m.next_id);
                let hit = if next < 0 { None } else { find(next) };
                hit.or_else(fallback).or(Some(0))
            }
            _ => find(id).or_else(fallback).or(miss),
        }
    }

    /// True when the Mom tracks can change the node's matrix, material, UVs, textures, motion
    /// clip, or parameters after frame 0.
    #[must_use]
    pub fn is_time_varying(&self) -> bool {
        fn track_varies(t: &AnimationTrack) -> bool {
            match t {
                AnimationTrack::Matrix(m) => m.channels.iter().any(|c| c.mode != 0 || c.random_mode == MATRIX_RANDOM_EVERY_FRAME),
                AnimationTrack::Goal(_)
                | AnimationTrack::ChangeState(_)
                | AnimationTrack::TurnCamera(_)
                | AnimationTrack::MultiCoordinate(_)
                | AnimationTrack::Coordinate(_)
                | AnimationTrack::MotionSet(_)
                | AnimationTrack::MaterialInterlocked(_) => true,
                AnimationTrack::PlaceIndividual(p) => p.mode > PLACE_MODE_ROLL_ONCE,
                AnimationTrack::UvScroll(u) => u.mode != 0 && u.mode != 3,
                AnimationTrack::UvSet(u) => u.mode != 0,
                AnimationTrack::Pattern(p) => p.frames_per_cell >= 0.0,
                AnimationTrack::Material(m) => {
                    m.keys.len() > 1
                        || m.secondary.is_some()
                        || m.keys.iter().any(|k| k.source == 4 || k.source == 5)
                }
                AnimationTrack::EssenceSet(e) => e.mode == 2,
                AnimationTrack::ModelTextureChange(c) => c.end >= 0 && c.end != c.start,
                AnimationTrack::SendParameter(p) => p.keys.len() > 1 || p.keys.iter().any(|k| k.kind != 0),
                AnimationTrack::TimeRate(_)
                | AnimationTrack::PlaceLinear(_)
                | AnimationTrack::PlaceFan(_)
                | AnimationTrack::MatrixErase(_)
                | AnimationTrack::MatrixErase2(_)
                | AnimationTrack::Other(_) => false,
            }
        }
        self.motions.len() > 1
            || self.initial.iter().chain(&self.post).any(track_varies)
            || self.motions.iter().flat_map(|m| &m.tracks).any(track_varies)
    }
}

#[derive(Debug, Clone)]
pub struct AfncAlternateMotion {
    pub motion_id: i32,
    pub transform_channels: Vec<AfncTransformChannel>,
    pub color_keys: Vec<AfncColorKey>,
    pub uv_crop: Option<[f32; 4]>,
}

#[derive(Debug, Clone)]
pub struct AfncNode {
    pub index: u32,
    pub node_type: u32,
    pub duration_or_tag: i32,
    pub flags: u32,
    pub blend_hint: u32,
    pub detach_transform: bool,
    pub kind: AfncNodeKind,
    pub primary_motion_id: i32,
    pub transform_channels: Vec<AfncTransformChannel>,
    pub alternate_motions: Vec<AfncAlternateMotion>,
    pub transform_keys: Vec<AfncTransformKey>,
    pub color: [f32; 4],
    pub color_keys: Vec<AfncColorKey>,
    pub color_secondary: [f32; 4],
    pub color_keys_secondary: Vec<AfncColorKey>,
    pub uv_scroll: [f32; 2],
    pub uv_scale: [f32; 2],
    pub uv1_scroll: [f32; 2],
    pub uv1_scale: [f32; 2],
    /// Exe-order Mom tracks (init, motions, post) driving the stage runtime in [`super::animation_tracks`].
    pub animation: AnimationProgram,
    /// `300` (texture) modifiers: the `EscTexture` resources the UV Moms (`401`..`403`) target.
    pub textures: u32,
    /// Each `300` modifier as `(modifier index, its {resource, -1} list)`: the `EscTexture`
    /// list `MomModelTexChange` (`6002003`) indexes (`0x12a9ee0`).
    pub texture_lists: Vec<(usize, Vec<Option<usize>>)>,
    /// Each `300` modifier's extension `+0x20` (EscTexture `+0x28`, a copy of the extension at
    /// `+0xc` made by `0x14b3dd0`, read at `+0x2c`): non-zero binds a
    /// special source (`0x13311b0`) and makes `0x14b3ff0` report one texture.
    pub texture_source: Vec<u32>,
    /// The material resource (`101` modifier, ctor `0x14c9fc0`): its start colour
    /// (`0xAABBGGRR`, `0xffffffff` without data). `None`: the node has no material.
    pub material: Option<u32>,
    pub children: Vec<usize>,
    /// Cor spawn copy this node is (`None` for the root and for records without flag bit 0,
    /// which the Cor never spawns).
    pub spawn: Option<AfncSpawnCopy>,
    /// The resource lists of the node's first `400` (`EscMotion`, `[0]`) and `402`
    /// (`EscMaterialMotion`, `[1]`) modifiers: one `.uvc` per motion index (`None` for a
    /// `-1` entry). `None`: no such modifier.
    pub motion_resource: [Option<Vec<Option<usize>>>; 2],
    /// Draw layer (node `+0x111`, base ctor `0x12a6320`): record `+0x28`, where `-1` takes the
    /// parent's layer (`5` at the root), resolved by [`resolve_draw_layers`]. The frame loop
    /// (`0x154d550`) draws layers `0..32` in turn; other layers never draw.
    pub draw_layer: i32,
    /// Draw priority (node `+0x112`): `(i8)` record `+0x2c`.
    pub draw_priority: i8,
    /// Drawn in the translucent pass (`0x12a3e60`): record `+0x10` is `0` → flag `0x10`,
    /// otherwise record `+0x10 == 1`.
    pub translucent: bool,
    /// Record `+0x10 == 0` without flag `0x10`: `0x12a3e60` then reads node `+0xf0`, which the
    /// material Moms set from the material alpha (`AnimationNodeOut::alpha_flag`).
    pub translucent_from_flag: bool,
}

/// Bits of [`AfncNode::flags`].
mod node_flag {
    /// The record has a Cor spawn schedule.
    pub const SPAWN: u32 = 1;
    /// Keeps the node out of the sort manager's list, unless `SORTED_ANYWAY` is set too.
    pub const NOT_SORTED: u32 = 0x8;
    /// Draws in the translucent pass when the record's `TRANSLUCENT_MODE` is `0`.
    pub const TRANSLUCENT: u32 = 0x10;
    pub const SORTED_ANYWAY: u32 = 0x200;
}

/// Layers the frame loop (`0x154d550`) draws.
const DRAW_LAYER_COUNT: i32 = 32;
/// Draw layer of a record that takes its parent's.
const INHERITED_DRAW_LAYER: i32 = -1;
/// Layer the root's children inherit.
const ROOT_DRAW_LAYER: i32 = 5_i32;

/// How [`AfncNode::draw_rank`] packs layer, pass and priority into one number.
mod draw_rank {
    /// Turns an `i8` priority into `0..=255`.
    pub const PRIORITY_BIAS: i32 = 128;
    /// The opaque pass counts down from here.
    pub const LAST_OPAQUE: i32 = 255;
    /// The translucent pass counts up from here.
    pub const FIRST_TRANSLUCENT: i32 = 256;
    pub const RANKS_PER_LAYER: u32 = 512;
}

impl AfncNode {
    /// Whether the node registers with the sort manager: record flag `0x8` (without `0x200`)
    /// sets node `+0xcc` bit `0x400`, which keeps the node itself out of the list (`0x12a4b50`)
    /// while its children still register.
    #[must_use]
    pub const fn sort_registered(&self) -> bool {
        self.flags & node_flag::NOT_SORTED == 0 || self.flags & node_flag::SORTED_ANYWAY != 0
    }

    /// The node's position among the draw passes of one frame: layer, then the opaque pass
    /// (high priority first), then the translucent pass (low priority first). Nodes of equal
    /// rank are ordered by depth, which can change per frame. `None`: never drawn.
    #[must_use]
    pub fn draw_rank(&self) -> Option<u32> {
        if !self.sort_registered() || !(0..DRAW_LAYER_COUNT).contains(&self.draw_layer) {
            return None;
        }
        let p = i32::from(self.draw_priority) + draw_rank::PRIORITY_BIAS;
        let within = if self.translucent { draw_rank::FIRST_TRANSLUCENT + p } else { draw_rank::LAST_OPAQUE - p };
        Some(self.draw_layer as u32 * draw_rank::RANKS_PER_LAYER + within as u32)
    }

    /// Highest possible runtime draw rank of this node: equals [`Self::draw_rank`] unless
    /// `translucent_from_flag` allows the node to move into the translucent pass of its layer.
    #[must_use]
    pub fn max_draw_rank(&self) -> Option<u32> {
        if !self.sort_registered() || !(0..DRAW_LAYER_COUNT).contains(&self.draw_layer) {
            return None;
        }
        let p = i32::from(self.draw_priority) + draw_rank::PRIORITY_BIAS;
        let within = if self.translucent || self.translucent_from_flag {
            draw_rank::FIRST_TRANSLUCENT + p
        } else {
            draw_rank::LAST_OPAQUE - p
        };
        Some(self.draw_layer as u32 * draw_rank::RANKS_PER_LAYER + within as u32)
    }
}

/// Resolves inherited draw layers (`-1` → the parent's layer, `5` at the root) as the base
/// ctor `0x12a6320` does when each node is built under its parent.
fn resolve_draw_layers(nodes: &mut [AfncNode], root: usize) {
    let mut stack = vec![(root, ROOT_DRAW_LAYER)];
    while let Some((index, parent_layer)) = stack.pop() {
        let Some(node) = nodes.get_mut(index) else { continue };
        if node.draw_layer == INHERITED_DRAW_LAYER {
            node.draw_layer = parent_layer;
        }
        let layer = node.draw_layer;
        stack.extend(node.children.iter().map(|&c| (c, layer)));
    }
}

/// The schedule `Q` of a Cor spawn. Fields named `MAXIMUM` are the upper ends of random ranges.
mod spawn_schedule_record {
    pub const FLAGS: usize = 4;
    pub const START: usize = 8;
    pub const START_MAXIMUM: usize = 0xc;
    pub const END: usize = 0x18;
    pub const END_MAXIMUM: usize = 0x1c;
    pub const COUNT: usize = 0x20;
    pub const COUNT_MAXIMUM: usize = 0x24;
    pub const INTERVAL: usize = 0x28;
    pub const INTERVAL_MAXIMUM: usize = 0x2c;
    pub const PROBABILITY: usize = 0x30;
    pub const REPEATS: usize = 0x34;
    pub const REPEATS_MAXIMUM: usize = 0x38;
    pub const LIFE: usize = 0x3c;
    pub const LIFE_MAXIMUM: usize = 0x40;
    pub const SIZE: usize = 0x44;
}

/// [`AfncSpawn::flags`] bit that skips the probability roll on the first spawn.
const SPAWN_FLAG_SKIP_FIRST_ROLL: u32 = 0x10;
/// [`AfncSpawn::probability`] from which every roll of `randint(99)` succeeds.
const CERTAIN_SPAWN_PROBABILITY: u32 = 99;

/// A child record's Cor spawn schedule: record `+0x38` points at `{type, Q}`, read by the
/// descriptor init `0x12c34b0`, the check `0x12c3230` and the spawner `0x12c3700`. Only
/// records with flag bit 0 get one; times are in parent frames.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AfncSpawn {
    /// `Q+0x04`: `0x10` skips the probability roll on the first spawn.
    pub flags: u32,
    /// `Q+0x08`/`Q+0x0c`: start, or `floor(rand(start, max + 1))` when the max is positive.
    pub start: f32,
    pub start_max: f32,
    /// `Q+0x18`/`Q+0x1c`: spawn window end (`<= 0` none).
    pub end: f32,
    pub end_max: f32,
    /// `Q+0x20`/`Q+0x24`: copies per spawn (`<= 0` is one; random up to the max).
    pub count: i32,
    pub count_max: i32,
    /// `Q+0x28`/`Q+0x2c`: frames between spawns (`< 0` spawns once).
    pub interval: f32,
    pub interval_max: f32,
    /// `Q+0x30`: percent chance, rolled as `randint(99) <= p`.
    pub probability: u32,
    /// `Q+0x34`/`Q+0x38`: spawn events (`<= 0` unlimited).
    pub repeats: i32,
    pub repeats_max: i32,
    /// `Q+0x3c`/`Q+0x40`: frames after the first spawn that later spawns may happen in.
    pub life: f32,
    pub life_max: f32,
}

impl AfncSpawn {
    fn read(afnc: &[u8], q: usize) -> Option<Self> {
        if q == 0 || q + spawn_schedule_record::SIZE > afnc.len() {
            return None;
        }
        Some(Self {
            flags: read_u32(afnc, q + spawn_schedule_record::FLAGS),
            start: read_f32(afnc, q + spawn_schedule_record::START),
            start_max: read_f32(afnc, q + spawn_schedule_record::START_MAXIMUM),
            end: read_f32(afnc, q + spawn_schedule_record::END),
            end_max: read_f32(afnc, q + spawn_schedule_record::END_MAXIMUM),
            count: read_i32(afnc, q + spawn_schedule_record::COUNT),
            count_max: read_i32(afnc, q + spawn_schedule_record::COUNT_MAXIMUM),
            interval: read_f32(afnc, q + spawn_schedule_record::INTERVAL),
            interval_max: read_f32(afnc, q + spawn_schedule_record::INTERVAL_MAXIMUM),
            probability: read_u32(afnc, q + spawn_schedule_record::PROBABILITY),
            repeats: read_i32(afnc, q + spawn_schedule_record::REPEATS),
            repeats_max: read_i32(afnc, q + spawn_schedule_record::REPEATS_MAXIMUM),
            life: read_f32(afnc, q + spawn_schedule_record::LIFE),
            life_max: read_f32(afnc, q + spawn_schedule_record::LIFE_MAXIMUM),
        })
    }

    /// Most copies one spawn can make.
    #[must_use]
    pub fn max_count(&self) -> u32 {
        self.count.max(self.count_max).max(1).unsigned_abs()
    }

    /// Most spawn events (an unlimited repeat is not in the data and is held to one).
    #[must_use]
    pub fn max_batches(&self) -> u32 {
        if self.interval < 0.0 || self.repeats <= 0 { 1 } else { self.repeats.max(self.repeats_max).unsigned_abs() }
    }

    /// Parent clock (whole frames, step 1) at the spawn pass that makes spawn event `batch`,
    /// with random starts and intervals at their minimum.
    #[must_use]
    pub fn batch_frame(&self, batch: u32) -> f32 {
        // Check `0x12c3230`: the first spawn needs `start <= now`, later ones `now > next`;
        // next time `0x12c38d0` is `start + interval` before the first spawn (start `> 0`) and
        // `interval + now` after each.
        let mut now = self.start.ceil().max(0.0);
        if batch == 0 || self.interval < 0.0 {
            return now;
        }
        let mut next = if self.start > 0.0 { self.start + self.interval } else { self.interval };
        for _ in 0..batch {
            now = next.floor() + 1.0;
            next = self.interval + now;
        }
        now
    }
}

/// Which Cor copy an expanded node is: node ctor `0x12a6320` stores the spawner's createArgs
/// count at `+0xdc`, copy index at `+0xe0` and serial at `+0xe4`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AfncSpawnCopy {
    pub schedule: AfncSpawn,
    /// The record's slot in its parent's child list (descriptor array index, `0x12c3400`).
    pub description: u32,
    /// Spawn event (`0` first) and copy within it.
    pub batch: u32,
    pub k: u32,
    /// Copies per spawn event.
    pub count: u32,
    /// Descriptor serial `batch * count + k` (`desc+0x34`).
    pub serial: u32,
}

/// Static vs. dynamic node partition of an [`AfncScene`] for a given `motion_index`.
#[derive(Debug, Clone)]
pub struct StageStaticSplit {
    /// True when camera, lights, post-grade filters, and 2D backdrops are all time-invariant,
    /// so static stage geometry can be baked once into a GPU-cached vertex buffer.
    pub can_split: bool,
    /// Per-node flag (`true` = depends on `time_sec` or descends from a dynamic node).
    pub is_dynamic: Vec<bool>,
    /// True if any drawable node is dynamic (when `false` and `can_split`, dynamic pass is a no-op).
    pub has_dynamic_drawables: bool,
    /// The lowest [`AfncNode::draw_rank`] of a dynamic drawable node: everything drawn at or
    /// after it is repainted each frame, so the cache holds only the draw order's static start.
    /// `None`: nothing is dynamic.
    pub dynamic_from: Option<u32>,
}

impl StageStaticSplit {
    /// Whether `node` draws in the cached start of the draw order (before every dynamic rank).
    #[must_use]
    pub fn is_static_slot(&self, node: &AfncNode) -> bool {
        match (node.max_draw_rank(), self.dynamic_from) {
            (Some(r), Some(from)) => r < from,
            (_, None) => true,
            (None, Some(_)) => false,
        }
    }
}

/// Tag of the scene graph chunk.
const AFNC_TAG: &[u8; 4] = b"AFNC";
/// Tag of the resource archive chunk.
const AFRC_TAG: &[u8; 4] = b"AFRC";
/// Bytes of a chunk or resource tag.
const TAG_SIZE: usize = 4;

/// The `AFNC` chunk. Pointers in it count from its start.
mod afnc_chunk {
    /// Bytes after the header.
    pub const DATA_SIZE: usize = 4;
    pub const ROOT_POINTER: usize = 0x24;
    pub const HEADER_SIZE: usize = 0x20;
    /// Smallest chunk that is read.
    pub const MINIMUM_SIZE: usize = 0x30;
}

/// Camera of a scene without camera nodes.
mod default_camera {
    pub const EYE: [f32; 3] = [0.0_f32, 57.0, 44.0];
    pub const TARGET: [f32; 3] = [0.0_f32, 3.0, -146.5];
    /// Degrees.
    pub const FIELD_OF_VIEW: f32 = 27.5_f32;
    pub const NEAR: f32 = 1.0_f32;
    pub const FAR: f32 = 1500.0_f32;
}

/// Values the original camera object starts with (`0x12af910`).
mod camera_object_default {
    /// `0x2aaa` in the original, 60 degrees.
    pub const FIELD_OF_VIEW: f32 = 60.0;
    pub const NEAR: f32 = 1.0;
    pub const FAR: f32 = 10000.0;
}

/// Tags of the group nodes that place the camera of a scene without a `Camera` node.
mod camera_anchor_tag {
    pub const TARGET: i32 = 999;
    pub const EYE: i32 = 1000;
    /// Also read as the target.
    pub const TARGET_AFTER_EYE: i32 = 1001;
}

/// Eye and target closer than this (squared distance) count as the same point.
const COINCIDENT_CAMERA_DISTANCE_SQUARED: f32 = 1e-4;
/// Distance the eye moves back along +Z when it sits on the target.
const COINCIDENT_CAMERA_BACK_OFF: f32 = 50.0;
/// Particle lives, key times and colour tracks of this many frames or more do not count for the scene's length.
const SCENE_LENGTH_FRAME_LIMIT: f32 = 900.0;
const FRAMES_PER_SECOND: f32 = 60.0;
/// Smaller UV scroll speeds count as standing still.
const MINIMUM_UV_SCROLL: f32 = 1e-6;
/// Node parameter of a camera that holds its roll.
const CAMERA_ROLL_PARAMETER: i32 = 4;

/// Parsed AcroArts `.afb` scene (stage, notefield, or VFX).
#[derive(Debug, Clone)]
pub struct AfncScene {
    pub resources: Vec<AfrcResource>,
    pub nodes: Vec<AfncNode>,
    pub root_index: usize,
    /// Resolved camera eye/target/fov from `6000001` + `dur=999/1000/1001` nodes.
    pub camera_eye: [f32; 3],
    pub camera_target: [f32; 3],
    pub camera_fov: f32,
    pub camera_near: f32,
    pub camera_far: f32,
    /// Total duration of the scene in seconds (useful for one-shot VFX).
    pub duration_seconds: f32,
    /// Process-unique id given at parse, so per-scene caches never mix up two scenes that
    /// reuse one address.
    pub uid: u64,
}

static NEXT_SCENE_UID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl AfncScene {
    /// Parses raw `.afb` bytes (`FILS` container with `AFNC` + `AFRC` chunks).
    #[must_use]
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let (mut resources, raw_dds) = parse_afrc(raw);
        let afnc_offset = find_chunk(raw, *AFNC_TAG)?;
        if afnc_offset + afnc_chunk::MINIMUM_SIZE > raw.len() {
            return None;
        }
        let afnc_size = read_u32(raw, afnc_offset + afnc_chunk::DATA_SIZE) as usize;
        let afnc_end = afnc_offset.checked_add(afnc_chunk::HEADER_SIZE)?.checked_add(afnc_size)?.min(raw.len());
        let afnc = &raw[afnc_offset..afnc_end];
        let root_pointer = read_u32(afnc, afnc_chunk::ROOT_POINTER) as usize;

        let mut nodes = Vec::new();
        let mut visited = HashSet::new();
        let root_index = parse_node_recursive(afnc, root_pointer, &mut resources, &raw_dds, &mut nodes, &mut visited)?;
        expand_spawn_copies(&mut nodes, root_index);
        resolve_draw_layers(&mut nodes, root_index);

        // Pre-sort `T106` keyframes by `(channel, frame)` so runtime evaluation is zero-allocation.
        for node in &mut nodes {
            if node.transform_keys.len() > 1 {
                node.transform_keys.sort_by(|a, b| {
                    a.channel
                        .cmp(&b.channel)
                        .then_with(|| a.frame.max(0.0).total_cmp(&b.frame.max(0.0)))
                });
            }
        }
        // `pp5` seed rotations draw msvcrt `rand()` in emitter construction order, which is
        // node creation order.
        let mut emitter_index = 0_u32;
        for index in creation_order(&nodes, root_index) {
            if let AfncNodeKind::Particle(p) = &mut nodes[index].kind
                && let Some(b) = p.basic.as_deref_mut()
            {
                b.set_random_index(emitter_index);
                emitter_index += 1;
            }
        }

        // Resolve camera parameters from `6000001` + `dur == 1000` (eye) + `dur == 999 || 1001` (target).
        let mut camera_eye = default_camera::EYE;
        let mut camera_target = default_camera::TARGET;
        let mut camera_fov = default_camera::FIELD_OF_VIEW;
        let mut camera_near = default_camera::NEAR;
        let mut camera_far = default_camera::FAR;
        let mut has_eye = false;
        let mut has_target = false;
        let mut max_duration_frames = 0.0_f32;

        for node in &nodes {
            // `duration_or_tag` is a container ID on VFX groups (100 = judgment switch,
            // 110/120/130/140 = JC/Justice/Attack/Miss), not a frame count, so the one-shot
            // length comes only from the keyframe tracks and particle lifetimes.
            // An emitter whose own `T300` alpha fades out ends there (particles are tinted by it).
            let node_fades = node.color_keys.len() > 1 && node.color_keys.last().is_some_and(|k| k.color[3] <= 0.0);
            if let (AfncNodeKind::Particle(p), false) = (&node.kind, node_fades) {
                let color_duration: f32 = p.color_keys.iter().skip(1).map(|k| k.frames.max(0.0)).sum();
                let life = p.life_frames.max(color_duration);
                if life.is_finite() && life > 0.0 && life < SCENE_LENGTH_FRAME_LIMIT {
                    max_duration_frames = max_duration_frames.max(life);
                }
            }
            for k in &node.transform_keys {
                if k.frame.is_finite() && k.frame > 0.0 && k.frame < SCENE_LENGTH_FRAME_LIMIT {
                    max_duration_frames = max_duration_frames.max(k.frame);
                }
            }
            if node.color_keys.len() > 1 {
                let color_duration: f32 = node.color_keys.iter().skip(1).map(|k| k.frames.max(0.0)).sum();
                if color_duration.is_finite() && color_duration > 0.0 && color_duration < SCENE_LENGTH_FRAME_LIMIT {
                    max_duration_frames = max_duration_frames.max(color_duration);
                }
            }
            if let AfncNodeKind::Camera(camera) = node.kind {
                // The camera update (`0x14b2c90`) applies each record field only when it is
                // `>= 0`; a negative field keeps the camera object's default from its ctor
                // (`0x12af910`: fov `0x2aaa` = 60 degrees, near 1, far 10000).
                let pick = |v: f32, default: f32| if v.is_finite() && v >= 0.0 { v } else { default };
                camera_fov = pick(camera.fov_degrees, camera_object_default::FIELD_OF_VIEW);
                camera_near = pick(camera.near, camera_object_default::NEAR);
                camera_far = pick(camera.far, camera_object_default::FAR);
            }
            if node.node_type == node_type::GROUP && node.duration_or_tag == camera_anchor_tag::EYE && !has_eye {
                if let Some(t) = node.transform_channels.iter().find(|c| c.channel == 0) {
                    camera_eye = t.start;
                    has_eye = true;
                }
            } else if node.node_type == node_type::GROUP
                && (node.duration_or_tag == camera_anchor_tag::TARGET || node.duration_or_tag == camera_anchor_tag::TARGET_AFTER_EYE)
                && !has_target
                && let Some(t) = node.transform_channels.iter().find(|c| c.channel == 0) {
                    camera_target = t.start;
                    has_target = true;
                }
        }
        // If eye and target ended up identical, back the eye up slightly along +Z.
        let d2 = (camera_eye[0] - camera_target[0]).powi(2)
            + (camera_eye[1] - camera_target[1]).powi(2)
            + (camera_eye[2] - camera_target[2]).powi(2);
        if d2 < COINCIDENT_CAMERA_DISTANCE_SQUARED {
            camera_eye = [camera_target[0], camera_target[1], camera_target[2] + COINCIDENT_CAMERA_BACK_OFF];
        }

        Some(Self {
            resources,
            nodes,
            root_index,
            camera_eye,
            camera_target,
            camera_fov,
            camera_near,
            camera_far,
            duration_seconds: if max_duration_frames > 0.0 { max_duration_frames / FRAMES_PER_SECOND } else { 1.0 },
            uid: NEXT_SCENE_UID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        })
    }

    /// Classifies every node as static vs. dynamic for `motion_index` so static stage geometry
    /// can be cached once on the GPU while animated nodes run at the full target frame rate.
    #[must_use]
    pub fn compute_stage_split(&self, motion_index: Option<usize>) -> StageStaticSplit {
        fn node_self_dynamic(node: &AfncNode, motion_index: Option<usize>) -> bool {
            let active_t100 = match motion_index.and_then(|m| m.checked_sub(1)).and_then(|index| node.alternate_motions.get(index)) {
                Some(alternate) if !alternate.transform_channels.is_empty() => &alternate.transform_channels,
                _ => &node.transform_channels,
            };
            // `MomMatrix::update` (`chusanApp.exe:0x14dbe0d..0x14dbe6b`): mode `0` (`SET`) always
            // outputs `start` and ignores `delta_or_end` even when `has_end` is true.
            if active_t100.iter().any(|transform_channel| transform_channel.mode != 0) {
                return true;
            }
            // A Cor copy that may appear after frame 0 (or not at all) changes the scene over
            // time; copies never despawn, so one surely made at frame 0 is time-invariant.
            let late_copy = node.spawn.is_some_and(|s| {
                let c = s.schedule;
                let sure = c.probability >= CERTAIN_SPAWN_PROBABILITY || (s.batch == 0 && c.flags & SPAWN_FLAG_SKIP_FIRST_ROLL != 0);
                c.batch_frame(s.batch) > 0.0 || c.start_max > c.start.max(0.0) || c.count_max > c.count.max(1) || !sure
            });
            if !node.transform_keys.is_empty() || node.animation.is_time_varying() || late_copy {
                return true;
            }
            let active_colors = match motion_index.and_then(|m| m.checked_sub(1)).and_then(|index| node.alternate_motions.get(index)) {
                Some(alternate) if !alternate.color_keys.is_empty() => &alternate.color_keys,
                _ => &node.color_keys,
            };
            if active_colors.len() > 1 || node.color_keys_secondary.len() > 1 {
                return true;
            }
            if node.uv_scroll[0].abs() > MINIMUM_UV_SCROLL
                || node.uv_scroll[1].abs() > MINIMUM_UV_SCROLL
                || node.uv1_scroll[0].abs() > MINIMUM_UV_SCROLL
                || node.uv1_scroll[1].abs() > MINIMUM_UV_SCROLL
            {
                return true;
            }
            match &node.kind {
                AfncNodeKind::Particle(_)
                | AfncNodeKind::LocusBelt(_)
                | AfncNodeKind::LocusFlag(_)
                | AfncNodeKind::Wind { .. }
                | AfncNodeKind::TimeRate(_) => true,
                AfncNodeKind::Model(specification) => specification.uvc_animation_index().is_some() || specification.uvc_uv_index().is_some(),
                AfncNodeKind::Sprite(specification) => specification.flipbook.is_some(),
                AfncNodeKind::Sprite3D(specification) => specification.flipbook.is_some(),
                _ => false,
            }
        }

        fn mark_tree(
            scene: &AfncScene,
            index: usize,
            parent_dynamic: bool,
            motion_index: Option<usize>,
            out: &mut [bool],
            visited: &mut [bool],
        ) {
            if index >= scene.nodes.len() || visited[index] {
                return;
            }
            visited[index] = true;
            let node = &scene.nodes[index];
            let dynamic_here = parent_dynamic || node_self_dynamic(node, motion_index);
            out[index] = dynamic_here;
            for &child in &node.children {
                mark_tree(scene, child, dynamic_here, motion_index, out, visited);
            }
        }

        let n = self.nodes.len();
        let mut is_dynamic = vec![false; n];
        if n == 0 {
            return StageStaticSplit { can_split: false, is_dynamic, has_dynamic_drawables: false, dynamic_from: None };
        }

        let mut visited = vec![false; n];
        mark_tree(self, self.root_index, false, motion_index, &mut is_dynamic, &mut visited);

        let mut can_split = true;
        let mut dynamic_from: Option<u32> = None;

        // The camera follows the nodes its record names by tag (`0x14b2c90`); scenes without a
        // `Camera` node fall back to the 999..=1001 anchor convention. A `900` track sending
        // parameter 4 rolls a camera whose record roll is `>= 0`.
        let cameras: Vec<&AfncCameraSpecification> = self.nodes.iter().filter_map(|n| match &n.kind { AfncNodeKind::Camera(c) => Some(c), _ => None }).collect();
        let anchor_tags: Vec<i32> = if cameras.is_empty() { vec![camera_anchor_tag::TARGET, camera_anchor_tag::EYE, camera_anchor_tag::TARGET_AFTER_EYE] } else { cameras.iter().flat_map(|c| [c.eye.id, c.target.id]).filter(|&id| id >= 0).collect() };
        let rolls = cameras.iter().any(|c| c.roll_degrees >= 0.0)
            && self.nodes.iter().any(|n| {
                n.animation.initial.iter().chain(&n.animation.post).chain(n.animation.motions.iter().flat_map(|m| &m.tracks)).any(|t| matches!(t, AnimationTrack::SendParameter(p) if p.parameter == CAMERA_ROLL_PARAMETER))
            });
        if rolls {
            can_split = false;
        }

        for (i, node) in self.nodes.iter().enumerate() {
            if !can_split {
                break;
            }
            if !is_dynamic[i] {
                continue;
            }
            let is_camera_anchor = anchor_tags.contains(&node.duration_or_tag);
            if is_camera_anchor {
                can_split = false;
                break;
            }
            match &node.kind {
                AfncNodeKind::Camera(_) | AfncNodeKind::Light(_) | AfncNodeKind::Filter(_) => {
                    can_split = false;
                    break;
                }
                AfncNodeKind::Sprite(_)
                | AfncNodeKind::Model(_)
                | AfncNodeKind::Quad3D(_)
                | AfncNodeKind::Solid(_)
                | AfncNodeKind::Sprite3D(_)
                | AfncNodeKind::LocusBelt(_)
                | AfncNodeKind::LocusFlag(_)
                | AfncNodeKind::Particle(_) => {
                    if let Some(r) = node.draw_rank() {
                        dynamic_from = Some(dynamic_from.map_or(r, |f| f.min(r)));
                    }
                }
                _ => {}
            }
        }

        StageStaticSplit { can_split, is_dynamic, has_dynamic_drawables: dynamic_from.is_some(), dynamic_from }
    }

    /// Returns a parsed `.svo` model by `AFRC` resource index.
    #[must_use]
    pub fn svo(&self, index: usize) -> Option<&Arc<SvoModel>> {
        match self.resources.get(index)? {
            AfrcResource::Svo(m) => Some(m),
            _ => None,
        }
    }

    /// Returns a parsed `.uvc` animation by `AFRC` resource index.
    #[must_use]
    pub fn uvc(&self, index: usize) -> Option<&Arc<UvcAnimation>> {
        match self.resources.get(index)? {
            AfrcResource::Uvc(u) => Some(u),
            _ => None,
        }
    }

    #[must_use]
    pub fn dds(&self, index: usize) -> Option<(&GpuTexture, bool)> {
        match self.resources.get(index)? {
            AfrcResource::Dds { texture, is_dxt1, .. } => Some((texture, *is_dxt1)),
            _ => None,
        }
    }

    pub fn predecode_textures(&self) {
        for resource in &self.resources {
            match resource {
                AfrcResource::Dds { texture, .. } => texture.predecode(),
                AfrcResource::Svo(svo) => svo.predecode_textures(),
                _ => {}
            }
        }
    }

    /// Finds the first embedded `.dds` texture whose resource filename contains `needle`
    /// (ASCII case-insensitive).
    #[must_use]
    pub fn dds_by_name(&self, needle: &str) -> Option<&GpuTexture> {
        let needle_lower = needle.to_ascii_lowercase();
        self.resources.iter().find_map(|resource| match resource {
            AfrcResource::Dds { name, texture, .. }
                if name.to_ascii_lowercase().contains(&needle_lower) =>
            {
                Some(texture)
            }
            _ => None,
        })
    }
}

/// Look of a notefield, and how the deck colour follows from the rails.
mod note_field_tint {
    pub const DEFAULT_RAIL: [f32; 4] = [0.059, 0.239, 0.055, 1.0];
    pub const DEFAULT_DECK: [f32; 4] = [0.04, 0.08, 0.04, 0.72];
    /// A node colour with a channel below this is a real tint, not plain white.
    pub const WHITE_THRESHOLD: f32 = 0.99;
    /// Deck alpha when the deck node has a tint of its own.
    pub const TINTED_DECK_ALPHA: f32 = 0.72;
    /// Share of the rail colour a deck without its own tint takes.
    pub const DECK_SHARE_OF_RAIL: f32 = 0.25;
    pub const MINIMUM_DECK_CHANNEL: f32 = 0.02;
    pub const MAXIMUM_DECK_CHANNEL: f32 = 0.14;
    /// Deck alpha when the tint comes from the rails.
    pub const RAIL_TINTED_DECK_ALPHA: f32 = 0.74;
}

/// Divider line tints by the colour in the `Stage.xml` name.
mod line_tint {
    pub const YELLOW: [f32; 4] = [1.0, 0.92, 0.45, 1.0];
    pub const RED: [f32; 4] = [1.0, 0.52, 0.62, 1.0];
    pub const BLUE: [f32; 4] = [0.55, 0.88, 1.0, 1.0];
    pub const GREEN: [f32; 4] = [0.65, 1.0, 0.65, 1.0];
    pub const PURPLE: [f32; 4] = [0.85, 0.65, 1.0, 1.0];
    pub const BLACK: [f32; 4] = [0.25, 0.25, 0.28, 1.0];
    pub const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
}

/// Extracted CHUNITHM notefield styling from a stage's `nf_*.afb` and `Stage.xml`.
#[derive(Debug, Clone)]
pub struct NoteFieldStyle {
    /// Side rail tint color (`nf_*_side` `T300` color track).
    pub rail_color: [f32; 4],
    /// Optional stage-specific rail texture embedded inside `nf_*_side.svo`.
    pub rail_texture: Option<GpuTexture>,
    /// Deck tint color (`nf_*_main` `T300` color track or dark translucent default).
    pub deck_color: [f32; 4],
    /// Divider line tint from `Stage.xml` `<notesFieldLine>`.
    pub line_tint: [f32; 4],
}

impl Default for NoteFieldStyle {
    fn default() -> Self {
        Self {
            rail_color: note_field_tint::DEFAULT_RAIL,
            rail_texture: None,
            deck_color: note_field_tint::DEFAULT_DECK,
            line_tint: line_tint::WHITE,
        }
    }
}

impl NoteFieldStyle {
    /// Extracts rail tint, optional rail texture, and deck tint directly from a stage's `nf_*.afb`.
    #[must_use]
    pub fn from_notefield_afb(notefield_bytes: &[u8], line_color_name: &str) -> Self {
        let mut style = Self {
            line_tint: line_tint_from_name(line_color_name),
            ..Self::default()
        };
        let Some(scene) = AfncScene::parse(notefield_bytes) else {
            return style;
        };

        // Find the first 3D model node (`nf_*_side`, resource 0) for rail color & texture.
        let mut side_found = false;
        for node in &scene.nodes {
            if let AfncNodeKind::Model(specification) = &node.kind {
                if side_found {
                    // Second model node is `nf_*_main` (deck).
                    if node.color[0] < note_field_tint::WHITE_THRESHOLD || node.color[1] < note_field_tint::WHITE_THRESHOLD || node.color[2] < note_field_tint::WHITE_THRESHOLD {
                        style.deck_color = [node.color[0], node.color[1], node.color[2], note_field_tint::TINTED_DECK_ALPHA];
                    } else {
                        // Subtle tint derived from the stage's rail hue so dark deck matches the stage.
                        style.deck_color = [
                            (style.rail_color[0] * note_field_tint::DECK_SHARE_OF_RAIL).clamp(note_field_tint::MINIMUM_DECK_CHANNEL, note_field_tint::MAXIMUM_DECK_CHANNEL),
                            (style.rail_color[1] * note_field_tint::DECK_SHARE_OF_RAIL).clamp(note_field_tint::MINIMUM_DECK_CHANNEL, note_field_tint::MAXIMUM_DECK_CHANNEL),
                            (style.rail_color[2] * note_field_tint::DECK_SHARE_OF_RAIL).clamp(note_field_tint::MINIMUM_DECK_CHANNEL, note_field_tint::MAXIMUM_DECK_CHANNEL),
                            note_field_tint::RAIL_TINTED_DECK_ALPHA,
                        ];
                    }
                    break;
                }
                side_found = true;
                // Use T300 color if non-white, otherwise fall back to SVO material diffuse / vertex color.
                if node.color[0] < note_field_tint::WHITE_THRESHOLD || node.color[1] < note_field_tint::WHITE_THRESHOLD || node.color[2] < note_field_tint::WHITE_THRESHOLD {
                    style.rail_color = [node.color[0], node.color[1], node.color[2], 1.0];
                } else if let Some(svo) = scene.svo(specification.svo_index)
                    && let Some(material) = svo.materials.first()
                {
                    if let Some(texture) = &material.texture {
                        style.rail_texture = Some(texture.clone());
                    }
                    style.rail_color = material.lighting.diffuse;
                }
                // Also capture texture if present alongside tint.
                if style.rail_texture.is_none()
                    && let Some(svo) = scene.svo(specification.svo_index)
                    && let Some(material) = svo.materials.first()
                    && let Some(texture) = &material.texture
                {
                    style.rail_texture = Some(texture.clone());
                }
            }
        }
        style
    }
}

fn line_tint_from_name(name: &str) -> [f32; 4] {
    let lower = name.to_ascii_lowercase();
    if lower.contains("yellow") || lower.contains("gold") {
        line_tint::YELLOW
    } else if lower.contains("red") || lower.contains("pink") {
        line_tint::RED
    } else if lower.contains("blue") || lower.contains("cyan") {
        line_tint::BLUE
    } else if lower.contains("green") {
        line_tint::GREEN
    } else if lower.contains("purple") || lower.contains("violet") {
        line_tint::PURPLE
    } else if lower.contains("black") {
        line_tint::BLACK
    } else {
        line_tint::WHITE
    }
}

/// The `AFRC` chunk. Offsets in it count from its start.
mod afrc_chunk {
    pub const TABLE_OFFSET: usize = 0x24;
    pub const ENTRY_COUNT: usize = 0x28;
    /// Smallest chunk that is read.
    pub const MINIMUM_SIZE: usize = 0x30;
}

/// An entry of the resource table. It starts with the offset of the data.
mod afrc_entry {
    pub const DATA_SIZE: usize = 4;
    pub const NAME_OFFSET: usize = 12;
    pub const SIZE: usize = 16;
}

/// An archive that announces more resources is not read.
const MAXIMUM_ARCHIVE_ENTRIES: usize = 512;
/// Most mip levels taken from a texture file.
const MAXIMUM_TEXTURE_MIPS: usize = 4;

/// Tags the embedded files start with.
mod resource_tag {
    pub const MODEL: &[u8; 4] = b"AVTS";
    pub const ANIMATION: &[u8; 4] = b"CVU\0";
    pub const TEXTURE: &[u8; 4] = b"DDS ";
}

/// Pixel format fields of a DDS header, with the magic in front.
mod dds_header {
    pub const PIXEL_FORMAT_FLAGS: usize = 0x50;
    pub const PIXEL_FORMAT_FLAGS_END: usize = 0x54;
    pub const FOUR_CHARACTER_CODE: usize = 0x54;
    pub const FOUR_CHARACTER_CODE_END: usize = 0x58;
    /// Pixel format flag: the pixels have an alpha channel.
    pub const HAS_ALPHA: u32 = 0x1;
    /// Pixel format flag: the four character code names the format.
    pub const HAS_FOUR_CHARACTER_CODE: u32 = 0x4;
    pub const DXT1: &[u8; 4] = b"DXT1";
}

fn parse_afrc(raw: &[u8]) -> (Vec<AfrcResource>, Vec<Option<&[u8]>>) {
    let Some(ai) = find_chunk(raw, *AFRC_TAG) else {
        return (Vec::new(), Vec::new());
    };
    if ai + afrc_chunk::MINIMUM_SIZE > raw.len() {
        return (Vec::new(), Vec::new());
    }
    let table_offset = read_u32(raw, ai + afrc_chunk::TABLE_OFFSET) as usize;
    let count = read_u32(raw, ai + afrc_chunk::ENTRY_COUNT) as usize;
    if count == 0 || count > MAXIMUM_ARCHIVE_ENTRIES {
        return (Vec::new(), Vec::new());
    }
    let mut out = Vec::with_capacity(count);
    let mut raw_dds = Vec::with_capacity(count);
    for i in 0..count {
        let entry_offset = ai + table_offset + i * afrc_entry::SIZE;
        if entry_offset + afrc_entry::SIZE > raw.len() {
            break;
        }
        let doff = ai + read_u32(raw, entry_offset) as usize;
        let data_size = read_u32(raw, entry_offset + afrc_entry::DATA_SIZE) as usize;
        let short_offset = ai + read_u32(raw, entry_offset + afrc_entry::NAME_OFFSET) as usize;
        let name = read_cstr(raw, short_offset);
        if doff.checked_add(data_size).is_none_or(|e| e > raw.len()) || data_size < TAG_SIZE {
            out.push(AfrcResource::Unknown { name });
            raw_dds.push(None);
            continue;
        }
        let slice = &raw[doff..doff + data_size];
        if &slice[0..TAG_SIZE] == resource_tag::MODEL {
            if let Some(svo) = SvoModel::parse(slice) {
                out.push(AfrcResource::Svo(Arc::new(svo)));
            } else {
                out.push(AfrcResource::Unknown { name });
            }
            raw_dds.push(None);
        } else if &slice[0..TAG_SIZE] == resource_tag::ANIMATION {
            if let Some(uvc) = UvcAnimation::parse(slice) {
                out.push(AfrcResource::Uvc(Arc::new(uvc)));
            } else {
                out.push(AfrcResource::Unknown { name });
            }
            raw_dds.push(None);
        } else if &slice[0..TAG_SIZE] == resource_tag::TEXTURE {
            let playfield_flags = if slice.len() >= dds_header::PIXEL_FORMAT_FLAGS_END { read_u32(slice, dds_header::PIXEL_FORMAT_FLAGS) } else { 0 };
            let is_dxt1_fourcc = slice.len() >= dds_header::FOUR_CHARACTER_CODE_END && &slice[dds_header::FOUR_CHARACTER_CODE..dds_header::FOUR_CHARACTER_CODE_END] == dds_header::DXT1;
            let is_no_alpha_rgb = (playfield_flags & dds_header::HAS_FOUR_CHARACTER_CODE) == 0 && (playfield_flags & dds_header::HAS_ALPHA) == 0;
            let is_dxt1 = is_dxt1_fourcc || is_no_alpha_rgb;
            let texture = GpuTexture::from_owned_dds(Arc::from(slice), MAXIMUM_TEXTURE_MIPS);
            out.push(AfrcResource::Dds { name, texture, is_dxt1 });
            raw_dds.push(Some(slice));
        } else {
            out.push(AfrcResource::Unknown { name });
            raw_dds.push(None);
        }
    }
    (out, raw_dds)
}

/// Track types of the original (`Mom` classes).
mod track_type {
    pub const MATRIX: u32 = 100;
    pub const MATRIX_ERASE: u32 = 105;
    pub const MATRIX_GOAL: u32 = 106;
    pub const TURN_CAMERA: u32 = 120;
    pub const PLACE_LINEAR: u32 = 200;
    pub const PLACE_FAN: u32 = 201;
    pub const PLACE_INDIVIDUAL: u32 = 202;
    pub const COORDINATE: u32 = 250;
    pub const MATERIAL: u32 = 300;
    pub const MATERIAL_INTERLOCKED: u32 = 302;
    pub const PATTERN: u32 = 401;
    pub const UV_SET: u32 = 402;
    pub const UV_SCROLL: u32 = 403;
    pub const MOTION_SET: u32 = 600;
    pub const ESSENCE_SET: u32 = 700;
    pub const TIME_RATE: u32 = 750;
    pub const CHANGE_STATE: u32 = 751;
    pub const SEND_PARAMETER: u32 = 900;
    /// `star::MomMotionSet`, which has two types.
    pub const STAR_MOTION_SET: u32 = 6_000_002;
    pub const STAR_MOTION_SET_SECOND: u32 = 6_000_003;
    /// `MME2`.
    pub const MATRIX_ERASE_2: u32 = 6_002_001;
    pub const MULTI_COORDINATE: u32 = 6_002_002;
    pub const MODEL_TEXTURE_CHANGE: u32 = 6_002_003;
}

/// A Mom track: its `track_type` first, then these fields.
mod track_record {
    /// Index of the node resource the track tries first.
    pub const RESOURCE_PREFERENCE: usize = 0x1c;
    /// Pointer to the next track of the list.
    pub const NEXT: usize = 0x20;
    pub const PAYLOAD: usize = 0x24;
    pub const SIZE: usize = 0x28;
}

/// A track list header, which starts with the pointer to the first track.
mod track_list {
    pub const COUNT: usize = 4;
    pub const SIZE: usize = 8;
}

/// Most tracks read from one list.
const MAXIMUM_TRACKS: usize = 256;
/// Initial track lists of this length or more are left out of the simplified tracks.
const INITIAL_TRACK_COUNT_LIMIT: usize = 64;

struct ParsedTracks {
    transform_channels: Vec<AfncTransformChannel>,
    transform_keys: Vec<AfncTransformKey>,
    color: [f32; 4],
    color_keys: Vec<AfncColorKey>,
    color_secondary: [f32; 4],
    color_keys_secondary: Vec<AfncColorKey>,
    uv_scroll: [f32; 2],
    uv_scale: [f32; 2],
    uv1_scroll: [f32; 2],
    uv1_scale: [f32; 2],
    flipbook: Option<AfncFlipbook>,
    uv_crop: Option<[f32; 4]>,
}

fn parse_track_list(
    afnc: &[u8],
    start_tick: usize,
    max_tracks: usize,
    split_t300: bool,
    out: &mut ParsedTracks,
) {
    let mut tick = start_tick;
    let mut kseen = HashSet::new();
    while tick != 0 && tick + track_record::SIZE <= afnc.len() && kseen.len() < max_tracks && kseen.insert(tick) {
        let tt = read_u32(afnc, tick);
        let next_t = read_u32(afnc, tick + track_record::NEXT) as usize;
        let pay_p = read_u32(afnc, tick + track_record::PAYLOAD) as usize;
        match tt {
            track_type::MATRIX => parse_t100(afnc, pay_p, &mut out.transform_channels),
            track_type::MATRIX_GOAL => parse_t106(afnc, pay_p, &mut out.transform_keys),
            track_type::MATERIAL => {
                let (keys, mask) = parse_t300(afnc, pay_p);
                if !keys.is_empty() {
                    if split_t300 && !out.color_keys.is_empty() && out.color_keys_secondary.is_empty() {
                        merge_color_track(&mut out.color_keys_secondary, keys, mask);
                        out.color_secondary = out.color_keys_secondary[0].color;
                    } else {
                        merge_color_track(&mut out.color_keys, keys, mask);
                        out.color = out.color_keys[0].color;
                    }
                }
            }
            track_type::PATTERN => {
                if let Some(refined_flipbook) = parse_t401(afnc, pay_p) {
                    out.flipbook = Some(refined_flipbook);
                }
            }
            track_type::UV_SET => {
                if let Some(rectangle) = parse_t402(afnc, pay_p) {
                    out.uv_crop = Some(rectangle);
                }
            }
            track_type::UV_SCROLL => {
                if let Some((layer, scroll, scale)) = parse_t403(afnc, pay_p) {
                    if layer == 1 {
                        out.uv1_scroll = scroll;
                        out.uv1_scale = scale;
                    } else {
                        out.uv_scroll = scroll;
                        out.uv_scale = scale;
                    }
                }
            }
            _ => {}
        }
        tick = next_t;
    }
}

/// Bytes of one RGBA pixel.
const BYTES_PER_PIXEL: usize = 4;
/// Widest texture [`bake_modulated_dds`] makes.
const MAXIMUM_BAKED_WIDTH: f32 = 1024.0;

#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    reason = "small texture dimensions and coordinates"
)]
fn sample_rgba_bilinear(rgba: &[u8], w: u32, h: u32, u: f32, v: f32, repeat_u: bool) -> [f32; 4] {
    let wf = w as f32;
    let hf = h as f32;
    let fx = if repeat_u { u.rem_euclid(1.0) * wf - 0.5 } else { u.clamp(0.0, 1.0) * (wf - 1.0) };
    let fy = v.clamp(0.0, 1.0) * (hf - 1.0);
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let wi = w as i32;
    let high = h as i32;
    let index = |x: i32| {
        if repeat_u {
            x.rem_euclid(wi) as usize
        } else {
            x.clamp(0, wi - 1) as usize
        }
    };
    let iy = |y: i32| y.clamp(0, high - 1) as usize;
    let px = |x: i32, y: i32| {
        let offset = (iy(y) * w as usize + index(x)) * BYTES_PER_PIXEL;
        [
            f32::from(rgba[offset]) / 255.0,
            f32::from(rgba[offset + 1]) / 255.0,
            f32::from(rgba[offset + 2]) / 255.0,
            f32::from(rgba[offset + 3]) / 255.0,
        ]
    };
    let c00 = px(x0, y0);
    let c10 = px(x0 + 1, y0);
    let c01 = px(x0, y0 + 1);
    let c11 = px(x0 + 1, y0 + 1);
    std::array::from_fn(|k| {
        let top = c00[k] + (c10[k] - c00[k]) * tx;
        let bot = c01[k] + (c11[k] - c01[k]) * tx;
        top + (bot - top) * ty
    })
}

#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "small texture dimensions and pixel channels"
)]
fn bake_modulated_dds(
    raw_dds: &[Option<&[u8]>],
    primary_index: usize,
    secondary_index: usize,
    uv_crop: Option<[f32; 4]>,
) -> Option<GpuTexture> {
    let p_bytes = raw_dds.get(primary_index).and_then(|o| *o)?;
    let s_bytes = raw_dds.get(secondary_index).and_then(|o| *o)?;
    let (pw, ph, p_rgba) = Texture::decode_dds(p_bytes)?;
    let (sw, sh, s_rgba) = Texture::decode_dds(s_bytes)?;
    let [u0, v0, u1, v1] = uv_crop.unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let u_span = (u1 - u0).abs().max(1.0);
    let out_width = ((pw as f32) * u_span).round().clamp(pw as f32, MAXIMUM_BAKED_WIDTH) as u32;
    let out_height = ph.max(1);
    let mut out_rgba = vec![0u8; (out_width as usize) * (out_height as usize) * BYTES_PER_PIXEL];
    for y in 0..out_height {
        let ty = (y as f32 + 0.5) / out_height as f32;
        let pv = v0 + (v1 - v0) * ty;
        for x in 0..out_width {
            let tx = (x as f32 + 0.5) / out_width as f32;
            let pu = u0 + (u1 - u0) * tx;
            let base = sample_rgba_bilinear(&p_rgba, pw, ph, pu, pv, true);
            let tint = sample_rgba_bilinear(&s_rgba, sw, sh, tx, 0.5, false);
            let offset = ((y * out_width + x) as usize) * BYTES_PER_PIXEL;
            for c in 0..4 {
                out_rgba[offset + c] = ((base[c] * tint[c]).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    Some(GpuTexture::from_texture(Arc::new(Texture::from_rgba(out_width, out_height, out_rgba))))
}

/// Node types of the scene graph.
mod node_type {
    pub const GROUP: u32 = 3;
    pub const SPRITE_3D: u32 = 100;
    pub const LOCUS_FLAG: u32 = 102;
    pub const LOCUS_BELT: u32 = 103;
    pub const SOLID: u32 = 106;
    pub const SPRITE: u32 = 200;
    pub const QUAD_3D: u32 = 204;
    pub const PARTICLE_3D: u32 = 205;
    pub const PARTICLE_2D: u32 = 209;
    pub const CAMERA: u32 = 6_000_001;
    pub const MODEL: u32 = 6_001_001;
    pub const BASIC_PARTICLE: u32 = 6_001_008;
    pub const INSTANCED_MODEL: u32 = 6_001_010;
    pub const LIGHT_GROUP: u32 = 6_001_011;
    pub const LIGHT_MASK: u32 = 6_001_012;
    pub const TIME_RATE: u32 = 6_001_016;
    pub const WIND: u32 = 6_001_019;
    pub const FULLSCREEN_BACKGROUND: u32 = 6_001_020;
    pub const AMBIENT_LIGHT: u32 = 6_001_100;
    pub const PARALLEL_LIGHT: u32 = 6_001_101;
    pub const POINT_LIGHT: u32 = 6_001_102;
    pub const FOG: u32 = 6_001_104;
    pub const HEMISPHERE_LIGHT: u32 = 6_001_106;
    pub const REFLECTION_MAP: u32 = 6_001_107;
    pub const RIM_LIGHT: u32 = 6_001_109;
    pub const SPHERE_ENVIRONMENT_MAP: u32 = 6_001_112;
    pub const SHADOW_PARALLEL_LIGHT: u32 = 6_001_114;
    pub const BLOOM: u32 = 6_001_203;
    pub const COLOR_GRADE: u32 = 6_001_205;
    pub const DEPTH_OF_FIELD: u32 = 6_001_208;
    pub const MORPHOLOGICAL_ANTIALIASING: u32 = 6_001_211;
    /// A filter whose effect is not known.
    pub const OTHER_FILTER: u32 = 6_001_212;
    pub const BLOOM_2: u32 = 6_001_213;
}

/// Types of the modifiers of a node.
mod modifier_type {
    pub const MATERIAL: u32 = 101;
    pub const QUAD_VERTICES: u32 = 102;
    pub const MODEL: u32 = 200;
    pub const TEXTURE: u32 = 300;
    pub const MOTION: u32 = 400;
    pub const UV_MOTION: u32 = 402;
    pub const BILLBOARD: u32 = 6_003_002;
    pub const STAR_MODEL: u32 = 6_003_013;
}

/// A node of the scene graph: its type first, then these fields.
mod node_record {
    pub const DURATION_OR_TAG: usize = 4;
    pub const FLAGS: usize = 8;
    pub const BLEND_HINT: usize = 0x0c;
    /// `0` follows the `TRANSLUCENT` flag, `1` is translucent.
    pub const TRANSLUCENT_MODE: usize = 0x10;
    pub const DETACH_TRANSFORM: usize = 0x18;
    pub const INDEX: usize = 0x24;
    pub const DRAW_LAYER: usize = 0x28;
    pub const DRAW_PRIORITY: usize = 0x2c;
    pub const DEFAULT_MOTION: usize = 0x34;
    pub const SPAWN_ENTRY: usize = 0x38;
    pub const MODIFIERS: usize = 0x3c;
    pub const MOTIONS: usize = 0x40;
    pub const MOTION_COUNT: usize = 0x44;
    pub const INITIAL_TRACKS: usize = 0x48;
    pub const POST_TRACKS: usize = 0x4c;
    pub const FIRST_CHILD: usize = 0x50;
    pub const NEXT_SIBLING: usize = 0x54;
    pub const DATA: usize = 0x5c;
    pub const SIZE: usize = 0x60;
}

/// The spawn list entry a node points at.
mod spawn_entry {
    pub const SCHEDULE: usize = 4;
    pub const SIZE: usize = 8;
}

/// A modifier of a node: its type first, then these fields.
mod modifier_record {
    pub const RESOURCES: usize = 8;
    pub const RESOURCE_COUNT: usize = 0xc;
    pub const NEXT: usize = 0x10;
    pub const DATA: usize = 0x14;
    pub const SIZE: usize = 0x18;
}

/// An entry of a modifier resource list, which starts with the resource index.
mod resource_entry {
    pub const INDEX_SIZE: usize = 4;
    pub const SIZE: usize = 8;
}

/// Data of a texture modifier, which starts with the U address mode.
mod texture_data {
    pub const ADDRESS_MODE_V: usize = 4;
    /// A value other than zero binds a special source (`0x13311b0`).
    pub const SOURCE: usize = 0x20;
    pub const ADDRESS_MODES_END: usize = 8;
    pub const SIZE: usize = 0x30;
}

/// Data of the quad vertex modifier, which starts with the vertex count.
mod quad_vertex_list {
    pub const VERTICES: usize = 4;
    pub const SIZE: usize = 8;
}

/// A quad vertex, which starts with its U coordinate.
mod quad_vertex {
    pub const V: usize = 4;
    pub const COLOR: usize = 8;
    pub const X: usize = 0x0c;
    pub const Y: usize = 0x10;
    pub const Z: usize = 0x14;
    pub const SIZE: usize = 0x18;
}

/// A motion of a node: its id first, then these fields.
mod motion_record {
    pub const FLAGS: usize = 4;
    pub const CARRY_MODE: usize = 8;
    pub const NEXT_ID: usize = 0x10;
    pub const TRACKS: usize = 0x14;
    pub const TRACK_COUNT: usize = 0x18;
    pub const SIZE: usize = 0x20;
}

/// Most nodes read from one file.
const MAXIMUM_NODES: usize = 1024;
/// Most entries read from the resource list of one modifier.
const MAXIMUM_MODIFIER_RESOURCES: usize = 256;
/// Most motions read from one node.
const MAXIMUM_MOTIONS: usize = 256;
/// Bytes of a colour packed into one `u32`.
const PACKED_COLOR_SIZE: usize = 4;
/// Colour of a material modifier without data (`0x14c9f80`).
const NO_MATERIAL_COLOR: u32 = 0xffff_ffff;

/// Data of a 2D sprite node. Positions and sizes are whole numbers.
mod sprite_data {
    pub const X: usize = 0x04;
    pub const Y: usize = 0x08;
    pub const DEPTH: usize = 0xc;
    pub const WIDTH: usize = 0x10;
    pub const HEIGHT: usize = 0x14;
    pub const UV_LEFT: usize = 0x18;
    pub const UV_TOP: usize = 0x1c;
    pub const UV_RIGHT: usize = 0x20;
    pub const UV_BOTTOM: usize = 0x24;
    pub const DEPTH_END: usize = 0x10;
    pub const SIZE_WITHOUT_UV: usize = 0x18;
    pub const SIZE: usize = 0x28;
}

/// A sprite whose UV rectangle is not wider and higher than this shows the whole texture.
const MINIMUM_SPRITE_UV_SPAN: f32 = 1e-4;
/// A sprite with a UV coordinate beyond this (either sign) shows the whole texture.
const MAXIMUM_SPRITE_UV: f32 = 16.0;
/// Side of a sprite without data.
const DEFAULT_SPRITE_SIZE: f32 = 256.0;
/// A sprite this wide and `MINIMUM_BACKGROUND_SPRITE_HEIGHT` high counts as a fullscreen background.
const MINIMUM_BACKGROUND_SPRITE_WIDTH: f32 = 1200.0;
const MINIMUM_BACKGROUND_SPRITE_HEIGHT: f32 = 700.0;
/// Most columns a flipbook texture is cut into.
const MAXIMUM_FLIPBOOK_COLUMNS: u32 = 16;
/// Most rows a flipbook texture is cut into.
const MAXIMUM_FLIPBOOK_ROWS: u32 = 16;

/// Data of a fullscreen background node.
mod fullscreen_background_data {
    pub const SCALE_U: usize = 0x20;
    pub const SCALE_V: usize = 0x24;
    pub const SIZE: usize = 0x28;
}

/// UV scales up to this, or from `UV_SCALE_LIMIT` on, count as `1.0`.
const MINIMUM_UV_SCALE: f32 = 1e-4;
const UV_SCALE_LIMIT: f32 = 100.0;
/// Size of the 2D canvas a fullscreen background fills.
const CANVAS_WIDTH: f32 = 1920.0;
const CANVAS_HEIGHT: f32 = 1080.0;

/// Side of a 3D quad without a texture.
const DEFAULT_QUAD_SIZE: f32 = 128.0;
/// A texture with a side of at most this many texels is a gradient strip.
const MAXIMUM_GRADIENT_STRIP_TEXELS: f32 = 64.0;
/// World units per texel of a gradient strip.
const GRADIENT_STRIP_WORLD_SCALE: f32 = 64.0;

/// Data of a 3D sprite node.
mod sprite_3d_data {
    pub const WIDTH: usize = 0x10;
    pub const HEIGHT: usize = 0x18;
    pub const BILLBOARD: usize = 0x20;
    pub const SIZE: usize = 0x24;
}

/// 3D sprite sizes up to this, or from `SPRITE_3D_SIZE_LIMIT` on, are replaced by the default.
const MINIMUM_SPRITE_3D_SIZE: f32 = 0.01;
const SPRITE_3D_SIZE_LIMIT: f32 = 10_000.0;
const DEFAULT_SPRITE_3D_SIZE: f32 = 10.0;
/// Blend hint of a node that is drawn additively.
const ADDITIVE_BLEND_HINT: u32 = 4;

/// Bytes of the mask a light group or light mask node holds.
const LIGHT_MASK_SIZE: usize = 4;

/// Data of a camera node, which starts with the roll.
mod camera_data {
    pub const FIELD_OF_VIEW: usize = 0x0c;
    pub const NEAR: usize = 0x10;
    pub const FAR: usize = 0x14;
    pub const OFFSET_FLAG: usize = 0x2c;
    pub const EYE_LINK: usize = 0x44;
    pub const TARGET_LINK: usize = 0x50;
    pub const SIZE_WITHOUT_LINKS: usize = 0x18;
    pub const SIZE: usize = 0x5c;
}

/// A link to the node that drives the eye or the target. It starts with the node id.
mod camera_link {
    pub const MODE: usize = 4;
    pub const INDEX: usize = 8;
}

/// Values of a camera node without data.
mod camera_node_default {
    /// Degrees.
    pub const FIELD_OF_VIEW: f32 = 45.0;
    pub const NEAR: f32 = 1.0;
    pub const FAR: f32 = 5000.0;
    pub const ROLL: f32 = -1.0;
}

/// Data of a point light node.
mod point_light_data {
    pub const START_RADIUS: usize = 0x08;
    pub const END_RADIUS: usize = 0x0c;
    pub const SIZE: usize = 0x10;
}

const DEFAULT_POINT_LIGHT_START_RADIUS: f32 = 10.0;
const DEFAULT_POINT_LIGHT_END_RADIUS: f32 = 100.0;

/// Data of a fog node.
mod fog_data {
    pub const MODE: usize = 0x08;
    pub const START: usize = 0x0c;
    pub const END: usize = 0x10;
    pub const MINIMUM_ALPHA: usize = 0x14;
    pub const MAXIMUM_ALPHA: usize = 0x18;
    pub const SIZE: usize = 0x1c;
}

/// Replacements for unusable fog distances.
mod fog_default {
    pub const START: f32 = 10.0;
    /// End of a fog node without data.
    pub const END: f32 = 200.0;
    /// A fog whose start and end are closer than this gets `RANGE` instead.
    pub const MINIMUM_RANGE: f32 = 1e-3;
    pub const RANGE: f32 = 100.0;
}

/// Data of a rim light node.
mod rim_light_data {
    pub const POWER: usize = 0x0c;
    pub const INTENSITY: usize = 0x10;
    pub const SIZE: usize = 0x14;
}

/// Rim light powers up to this are replaced by the default.
const MINIMUM_RIM_LIGHT_POWER: f32 = 0.1;
const DEFAULT_RIM_LIGHT_POWER: f32 = 4.0;

/// Data of a belt locus (trail) node.
mod locus_belt_data {
    pub const INTERPOLATION: usize = 0x04;
    pub const HISTORY: usize = 0x08;
    pub const SEGMENTS: usize = 0x0c;
    pub const HEAD_WIDTH: usize = 0x10;
    pub const TAIL_WIDTH: usize = 0x14;
    pub const HEAD_ALPHA: usize = 0x18;
    pub const TAIL_ALPHA: usize = 0x1c;
    pub const UV_LENGTH: usize = 0x20;
    pub const CAMERA_OFFSET: usize = 0x24;
    pub const PER_POINT_SIDE: usize = 0x28;
    pub const DISTANCE_UV: usize = 0x2c;
    pub const SIZE: usize = 0x30;
}

/// Data of a flag locus (trail) node.
mod locus_flag_data {
    pub const HISTORY: usize = 0x04;
    pub const SEGMENTS: usize = 0x08;
    pub const HEAD_ALPHA: usize = 0x0c;
    pub const TAIL_ALPHA: usize = 0x10;
    pub const UV_LENGTH: usize = 0x14;
    pub const CAMERA_OFFSET: usize = 0x18;
    pub const FIRST_END: usize = 0x1c;
    pub const SECOND_END: usize = 0x48;
    pub const DISTANCE_UV: usize = 0x74;
    pub const SIZE: usize = 0x78;
}

/// One end of a flag locus.
mod locus_flag_end {
    pub const NODE: usize = 0x04;
    pub const POSITION_ONLY: usize = 0x08;
    pub const BONE: usize = 0x0c;
    pub const SPREAD: usize = 0x10;
    pub const SPREAD_AMOUNT: usize = 0x14;
    pub const OFFSET_X: usize = 0x18;
    pub const OFFSET_Y: usize = 0x1c;
    pub const OFFSET_Z: usize = 0x20;
    pub const COLOR: usize = 0x28;
}

/// A locus with a shorter UV length is not drawn.
const MINIMUM_LOCUS_UV_LENGTH: f32 = 1.0e-7;

/// Data of a time rate node.
mod time_rate_data {
    pub const KEY_COUNT: usize = 0x04;
    pub const KEYS: usize = 0x08;
    pub const SIZE: usize = 0x0c;
}

/// A time rate key, which starts with its duration in frames.
mod time_rate_key {
    pub const RATE: usize = 4;
    pub const HOLD: usize = 8;
    pub const SIZE: usize = 12;
}

/// A time rate node with this many keys or more is read without keys.
const TIME_RATE_KEY_LIMIT: usize = 0x10000;

/// Data of a wind node.
mod wind_data {
    pub const STRENGTH_X: usize = 0x04;
    pub const STRENGTH_Y: usize = 0x08;
    pub const STRENGTH_Z: usize = 0x0c;
    pub const PERIOD: usize = 0x14;
    pub const SIZE: usize = 0x18;
}

/// Wind strengths are limited to this in both directions.
const MAXIMUM_WIND_STRENGTH: f32 = 10.0;
/// Period of a wind node without a usable one.
const DEFAULT_WIND_PERIOD: f32 = 200.0;

/// Data of the reflection map and sphere environment map nodes.
mod environment_map_data {
    pub const INTENSITY: usize = 0x18;
    pub const SIZE: usize = 0x1c;
}

/// Intensities above this are replaced by the default.
const MAXIMUM_ENVIRONMENT_MAP_INTENSITY: f32 = 2.0;
const DEFAULT_ENVIRONMENT_MAP_INTENSITY: f32 = 0.35;

/// Data of the bloom filter nodes.
mod bloom_data {
    pub const ENABLED: usize = 0x04;
    pub const KEYS: usize = 0x1c;
    pub const KEYS_OF_BLOOM_2: usize = 0x20;
    pub const SIZE: usize = 0x24;
}

/// A bloom key.
mod bloom_key {
    pub const INTENSITY: usize = 4;
    pub const SIZE: usize = 8;
}

/// Bloom intensities from this on are ignored.
const BLOOM_INTENSITY_LIMIT: f32 = 10.0;

/// Data of the colour grade filter node.
mod color_grade_data {
    pub const ENABLED: usize = 0x04;
    pub const LOOPING: usize = 0x0c;
    pub const KEY_COUNT: usize = 0x10;
    pub const KEYS: usize = 0x14;
    pub const SIZE: usize = 0x18;
}

/// A colour grade key, which starts with its frame.
mod color_grade_key {
    pub const TINT: usize = 0x04;
    pub const SATURATION: usize = 0x08;
    pub const BRIGHTNESS: usize = 0x0c;
    pub const CONTRAST: usize = 0x10;
    pub const GAMMA: usize = 0x14;
    pub const POWER: usize = 0x18;
    pub const SIZE: usize = 0x1c;
}

/// Most keys read from a colour grade node.
const MAXIMUM_COLOR_GRADE_KEYS: usize = 256;

/// Limits of the values of a colour grade key.
mod color_grade_limit {
    pub const MAXIMUM_SATURATION: f32 = 2.0;
    /// In both directions.
    pub const MAXIMUM_BRIGHTNESS: f32 = 0.5;
    pub const MAXIMUM_CONTRAST: f32 = 8.0;
    pub const MINIMUM_GAMMA: f32 = 0.05;
    pub const MAXIMUM_GAMMA: f32 = 8.0;
    pub const MINIMUM_POWER: f32 = 0.05;
    pub const MAXIMUM_POWER: f32 = 8.0;
}

/// Data of a solid (primitive) node.
mod solid_data {
    pub const KIND: usize = 4;
    pub const PARAMETER_1: usize = 8;
    pub const PARAMETER_2: usize = 0xc;
    pub const PARAMETER_3: usize = 0x10;
    pub const PARAMETER_4: usize = 0x14;
    pub const TOP_ALPHA: usize = 0x1c;
    pub const BOTTOM_ALPHA: usize = 0x20;
    pub const UV_MODE: usize = 0x24;
    pub const CAPS: usize = 0x2c;
    pub const SMOOTH: usize = 0x30;
    pub const SIZE: usize = 0x34;
}

/// Bit of `solid_data::CAPS` that closes the ends.
const SOLID_CAPS_BIT: u32 = 1;
/// Bit of `solid_data::SMOOTH` that smooths the shading.
const SOLID_SMOOTH_BIT: u32 = 2;

fn parse_node_recursive(
    afnc: &[u8],
    pointer: usize,
    resources: &mut Vec<AfrcResource>,
    raw_dds: &[Option<&[u8]>],
    nodes: &mut Vec<AfncNode>,
    visited: &mut HashSet<usize>,
) -> Option<usize> {
    if pointer == 0 || pointer + node_record::SIZE > afnc.len() || !visited.insert(pointer) || nodes.len() >= MAXIMUM_NODES {
        return None;
    }

    let node_type = read_u32(afnc, pointer);
    let duration_or_tag = read_i32(afnc, pointer + node_record::DURATION_OR_TAG);
    let flags = read_u32(afnc, pointer + node_record::FLAGS);
    let blend_hint = read_u32(afnc, pointer + node_record::BLEND_HINT);
    let detach_transform = read_u32(afnc, pointer + node_record::DETACH_TRANSFORM) != 0;
    let index = read_u32(afnc, pointer + node_record::INDEX);
    let draw_layer = read_i32(afnc, pointer + node_record::DRAW_LAYER);
    let draw_priority = afnc[pointer + node_record::DRAW_PRIORITY] as i8;
    let translucent = match read_u32(afnc, pointer + node_record::TRANSLUCENT_MODE) {
        0 => flags & node_flag::TRANSLUCENT != 0,
        v => v == 1,
    };
    let translucent_from_flag = read_u32(afnc, pointer + node_record::TRANSLUCENT_MODE) == 0 && flags & node_flag::TRANSLUCENT == 0;
    let model_p = read_u32(afnc, pointer + node_record::MODIFIERS) as usize;
    let default_motion = read_i32(afnc, pointer + node_record::DEFAULT_MOTION);
    let motion_p = read_u32(afnc, pointer + node_record::MOTIONS) as usize;
    let motion_count = read_u32(afnc, pointer + node_record::MOTION_COUNT) as usize;
    let initial_p = read_u32(afnc, pointer + node_record::INITIAL_TRACKS) as usize;
    let post_p = read_u32(afnc, pointer + node_record::POST_TRACKS) as usize;
    let child_p = read_u32(afnc, pointer + node_record::FIRST_CHILD) as usize;
    let data_p = read_u32(afnc, pointer + node_record::DATA) as usize;
    // Cor spawn schedule (`rec+0x38` → `{type, Q}`); its descriptor slot is set by the parent below.
    let schedule_p = read_u32(afnc, pointer + node_record::SPAWN_ENTRY) as usize;
    let spawn = (flags & node_flag::SPAWN != 0 && schedule_p != 0 && schedule_p + spawn_entry::SIZE <= afnc.len())
        .then(|| AfncSpawn::read(afnc, read_u32(afnc, schedule_p + spawn_entry::SCHEDULE) as usize))
        .flatten()
        .map(|schedule| AfncSpawnCopy { schedule, description: 0, batch: 0, k: 0, count: schedule.max_count(), serial: 0 });

    let mut model_svo: Option<usize> = None;
    let mut model_texture: Option<usize> = None;
    let mut model_texture_secondary: Option<usize> = None;
    let mut texture_modifiers = 0_u32;
    let mut model_texture_lists: Vec<(usize, Vec<Option<usize>>)> = Vec::new();
    let mut model_texture_source: Vec<u32> = Vec::new();
    let mut model_position = 0_usize;
    let mut model_uvc_animations: Option<Vec<Option<usize>>> = None;
    let mut model_uvc_uvs: Option<Vec<Option<usize>>> = None;
    let mut model_wrap = (WrapMode::Clamp, WrapMode::Clamp);
    let mut model_wrap_secondary = (WrapMode::Clamp, WrapMode::Clamp);
    // An `EscTexture` sampler block (`0x14b3c60` copies it to a descriptor at `0x14b3dd0`):
    // `0x12d29f0` sets each address mode to CLAMP when its word is non-zero, WRAP when zero.
    let extended_wrap = |extended_p: usize| {
        (extended_p != 0 && extended_p + texture_data::ADDRESS_MODES_END <= afnc.len()).then(|| {
            let mode = |w: u32| if w == 0 { WrapMode::Repeat } else { WrapMode::Clamp };
            (mode(read_u32(afnc, extended_p)), mode(read_u32(afnc, extended_p + texture_data::ADDRESS_MODE_V)))
        })
    };
    let mut model_material_color = [1.0_f32; 4];
    let mut model_material: Option<u32> = None;
    let mut model_quad_vertices: Option<[AfncQuadVertex; QUAD_VERTEX_COUNT]> = None;
    let mut model_billboard = false;

    let mut mp = model_p;
    let mut mseen = HashSet::new();
    while mp != 0 && mp + modifier_record::SIZE <= afnc.len() && mseen.insert(mp) {
        let mt = read_u32(afnc, mp);
        let resource_p = read_u32(afnc, mp + modifier_record::RESOURCES) as usize;
        let next = read_u32(afnc, mp + modifier_record::NEXT) as usize;
        let extended_p = read_u32(afnc, mp + modifier_record::DATA) as usize;
        // `+0x0c`: entries in the `{resource, -1}` list at `+0x08` (the motion count of a
        // motion modifier, `0x12c1920`).
        let resource_list = || -> Vec<Option<usize>> {
            let n = (read_u32(afnc, mp + modifier_record::RESOURCE_COUNT) as usize).min(MAXIMUM_MODIFIER_RESOURCES);
            (0..n)
                .map(|k| resource_p + resource_entry::SIZE * k)
                .take_while(|&p| resource_p != 0 && p + resource_entry::INDEX_SIZE <= afnc.len())
                .map(|p| {
                    let ri = read_i32(afnc, p);
                    (ri >= 0 && (ri as usize) < resources.len()).then_some(ri as usize)
                })
                .collect()
        };
        let resource_index = if resource_p != 0 && resource_p + resource_entry::INDEX_SIZE <= afnc.len() {
            let ri = read_i32(afnc, resource_p);
            (ri >= 0 && (ri as usize) < resources.len()).then_some(ri as usize)
        } else {
            None
        };
        match mt {
            modifier_type::MATERIAL => {
                // `0x14c9f80`: `0xffffffff` unless the data holds a colour; the node's
                // resource lookup (`0x12a3920(0x65, 0)`) finds the first one.
                if model_material.is_none() {
                    model_material = Some(if extended_p != 0 && extended_p + PACKED_COLOR_SIZE <= afnc.len() { read_u32(afnc, extended_p) } else { NO_MATERIAL_COLOR });
                }
                if extended_p != 0 && extended_p + PACKED_COLOR_SIZE <= afnc.len() {
                    let raw_c = read_u32(afnc, extended_p);
                    if raw_c != 0 {
                        model_material_color = unpack_rgba_u32(raw_c);
                    }
                }
            }
            modifier_type::QUAD_VERTICES => {
                if extended_p != 0 && extended_p + quad_vertex_list::SIZE <= afnc.len() {
                    let vertex_count = read_u32(afnc, extended_p) as usize;
                    let vertices_offset = read_u32(afnc, extended_p + quad_vertex_list::VERTICES) as usize;
                    if vertex_count == QUAD_VERTEX_COUNT && vertices_offset != 0 && vertices_offset + QUAD_VERTEX_COUNT * quad_vertex::SIZE <= afnc.len() {
                        let mut vertices = [AfncQuadVertex {
                            position: [0.0; 3],
                            uv: [0.0; 2],
                            color: [1.0; 4],
                        }; QUAD_VERTEX_COUNT];
                        let mut valid = true;
                        for (i, destination) in vertices.iter_mut().enumerate() {
                            let o = vertices_offset + i * quad_vertex::SIZE;
                            let uv = [read_f32(afnc, o), read_f32(afnc, o + quad_vertex::V)];
                            let color = unpack_rgba_u32(read_u32(afnc, o + quad_vertex::COLOR));
                            let position = [read_f32(afnc, o + quad_vertex::X), read_f32(afnc, o + quad_vertex::Y), read_f32(afnc, o + quad_vertex::Z)];
                            if !uv.iter().all(|v| v.is_finite()) || !position.iter().all(|v| v.is_finite()) {
                                valid = false;
                                break;
                            }
                            *destination = AfncQuadVertex { position, uv, color };
                        }
                        if valid {
                            model_quad_vertices = Some(vertices);
                        }
                    }
                }
            }
            modifier_type::MODEL | modifier_type::STAR_MODEL => model_svo = resource_index,
            modifier_type::TEXTURE => {
                texture_modifiers += 1;
                model_texture_lists.push((model_position, resource_list()));
                model_texture_source.push(if extended_p != 0 && extended_p + texture_data::SIZE <= afnc.len() { read_u32(afnc, extended_p + texture_data::SOURCE) } else { 0 });
                if model_texture.is_none() {
                    model_texture = resource_index;
                    if let Some(w) = extended_wrap(extended_p) {
                        model_wrap = w;
                    }
                } else if model_texture_secondary.is_none() {
                    model_texture_secondary = resource_index;
                    if let Some(w) = extended_wrap(extended_p) {
                        model_wrap_secondary = w;
                    }
                }
            }
            // The node's lookup (`0x12ad5b0`) finds the first modifier of a type.
            modifier_type::MOTION if model_uvc_animations.is_none() => model_uvc_animations = Some(resource_list()),
            modifier_type::UV_MOTION if model_uvc_uvs.is_none() => model_uvc_uvs = Some(resource_list()),
            modifier_type::BILLBOARD => model_billboard = true,
            _ => {}
        }
        mp = next;
        model_position += 1;
    }

    let split_t300 = node_type == node_type::HEMISPHERE_LIGHT;
    let mut tracks = ParsedTracks {
        transform_channels: Vec::new(),
        transform_keys: Vec::new(),
        color: [1.0_f32; 4],
        color_keys: Vec::new(),
        color_secondary: [1.0_f32; 4],
        color_keys_secondary: Vec::new(),
        uv_scroll: [0.0_f32; 2],
        uv_scale: [1.0_f32; 2],
        uv1_scroll: [0.0_f32; 2],
        uv1_scale: [1.0_f32; 2],
        flipbook: None,
        uv_crop: None,
    };

    if initial_p != 0 && initial_p + track_list::SIZE <= afnc.len() {
        let track_p = read_u32(afnc, initial_p) as usize;
        let track_count = read_u32(afnc, initial_p + track_list::COUNT) as usize;
        if track_p != 0 && track_count > 0 && track_count < INITIAL_TRACK_COUNT_LIMIT {
            parse_track_list(afnc, track_p, track_count, split_t300, &mut tracks);
        }
    }
    let initial_color_keys = tracks.color_keys.clone();
    let initial_transform_channels = tracks.transform_channels.clone();

    // `setMotion` (`0x12a69a0`) indexes the `+0x40` records by `+0x44` count with a `0x20` stride and
    // creates exactly `rec+0x18` Moms by following each track's `+0x20` link.
    let motion_count = if motion_p != 0 && motion_p.checked_add(motion_count.saturating_mul(motion_record::SIZE)).is_some_and(|e| e <= afnc.len()) {
        motion_count.min(MAXIMUM_MOTIONS)
    } else {
        0
    };
    let mut animation = AnimationProgram {
        initial: read_animation_list(afnc, initial_p),
        motions: Vec::with_capacity(motion_count),
        post: read_animation_list(afnc, post_p),
        default_motion,
    };
    let mut primary_motion_id = -1_i32;
    let mut alternate_motions = Vec::new();
    for mi in 0..motion_count {
        let tp = motion_p + mi * motion_record::SIZE;
        let motion_id = read_i32(afnc, tp);
        let track_p = read_u32(afnc, tp + motion_record::TRACKS) as usize;
        let track_count = read_u32(afnc, tp + motion_record::TRACK_COUNT) as usize;
        animation.motions.push(AnimationMotion {
            id: motion_id,
            flags: read_u32(afnc, tp + motion_record::FLAGS),
            carry_mode: read_u32(afnc, tp + motion_record::CARRY_MODE),
            next_id: read_i32(afnc, tp + motion_record::NEXT_ID),
            tracks: parse_animation_tracks(afnc, track_p, track_count),
        });
        if mi == 0 {
            primary_motion_id = motion_id;
            parse_track_list(afnc, track_p, track_count.min(MAXIMUM_TRACKS), split_t300, &mut tracks);
        } else {
            let mut extra_channels = initial_transform_channels.clone();
            let mut extra_colors = initial_color_keys.clone();
            let mut has_extra_color = false;
            let mut extra_uv_crop = None;
            let mut tick = track_p;
            let mut kseen = HashSet::new();
            while tick != 0 && tick + track_record::SIZE <= afnc.len() && kseen.len() < track_count && kseen.insert(tick) {
                let tt = read_u32(afnc, tick);
                let next_t = read_u32(afnc, tick + track_record::NEXT) as usize;
                let pay_p = read_u32(afnc, tick + track_record::PAYLOAD) as usize;
                if tt == track_type::MATRIX {
                    parse_t100(afnc, pay_p, &mut extra_channels);
                } else if tt == track_type::MATERIAL {
                    let (keys, mask) = parse_t300(afnc, pay_p);
                    if !keys.is_empty() {
                        merge_color_track(&mut extra_colors, keys, mask);
                        has_extra_color = true;
                    }
                } else if tt == track_type::UV_SET
                    && let Some(rectangle) = parse_t402(afnc, pay_p)
                {
                    extra_uv_crop = Some(rectangle);
                }
                tick = next_t;
            }
            if !has_extra_color {
                extra_colors.clear();
            }
            alternate_motions.push(AfncAlternateMotion {
                motion_id,
                transform_channels: extra_channels,
                color_keys: extra_colors,
                uv_crop: extra_uv_crop,
            });
        }
    }

    let ParsedTracks {
        transform_channels,
        transform_keys,
        color,
        color_keys,
        color_secondary,
        color_keys_secondary,
        uv_scroll,
        mut uv_scale,
        uv1_scroll,
        uv1_scale,
        flipbook,
        mut uv_crop,
    } = tracks;

    let kind = match node_type {
        2 => AfncNodeKind::Root,
        node_type::SPRITE => {
            let (x, y, w, h, uv_rectangle) = if data_p != 0 && data_p + sprite_data::SIZE_WITHOUT_UV <= afnc.len() {
                let uv = if data_p + sprite_data::SIZE <= afnc.len() {
                    let u0 = read_f32(afnc, data_p + sprite_data::UV_LEFT);
                    let v0 = read_f32(afnc, data_p + sprite_data::UV_TOP);
                    let u1 = read_f32(afnc, data_p + sprite_data::UV_RIGHT);
                    let v1 = read_f32(afnc, data_p + sprite_data::UV_BOTTOM);
                    if u0.is_finite()
                        && v0.is_finite()
                        && u1.is_finite()
                        && v1.is_finite()
                        && (u1 - u0).abs() > MINIMUM_SPRITE_UV_SPAN
                        && (v1 - v0).abs() > MINIMUM_SPRITE_UV_SPAN
                        && u0.abs() <= MAXIMUM_SPRITE_UV
                        && v0.abs() <= MAXIMUM_SPRITE_UV
                        && u1.abs() <= MAXIMUM_SPRITE_UV
                        && v1.abs() <= MAXIMUM_SPRITE_UV
                    {
                        [u0, v0, u1, v1]
                    } else {
                        [0.0, 0.0, 1.0, 1.0]
                    }
                } else {
                    [0.0, 0.0, 1.0, 1.0]
                };
                (
                    read_i32(afnc, data_p + sprite_data::X) as f32,
                    read_i32(afnc, data_p + sprite_data::Y) as f32,
                    read_i32(afnc, data_p + sprite_data::WIDTH) as f32,
                    read_i32(afnc, data_p + sprite_data::HEIGHT) as f32,
                    uv,
                )
            } else {
                (0.0, 0.0, DEFAULT_SPRITE_SIZE, DEFAULT_SPRITE_SIZE, [0.0, 0.0, 1.0, 1.0])
            };
            let is_fullscreen_background = w >= MINIMUM_BACKGROUND_SPRITE_WIDTH && h >= MINIMUM_BACKGROUND_SPRITE_HEIGHT;
            let mut refined_flip = flipbook;
            if let (Some(refined_flipbook), Some(track_index)) = (&mut refined_flip, model_texture)
                && let Some(AfrcResource::Dds { texture, .. }) = resources.get(track_index)
                && h >= 1.0
            {
                let texture_rows = (texture.height as f32 / h).round() as u32;
                let min_rows = (refined_flipbook.first_index + refined_flipbook.frame_count).div_ceil(refined_flipbook.columns.max(1));
                refined_flipbook.rows = texture_rows.max(min_rows).clamp(1, MAXIMUM_FLIPBOOK_ROWS);
            }
            AfncNodeKind::Sprite(AfncSpriteSpecification {
                x,
                y,
                width: w.max(1.0),
                height: h.max(1.0),
                uv_rectangle,
                texture_index: model_texture,
                wrap: model_wrap,
                flipbook: refined_flip,
                is_fullscreen_background,
                z: if data_p != 0 && data_p + sprite_data::DEPTH_END <= afnc.len() { read_f32(afnc, data_p + sprite_data::DEPTH) } else { 0.0 },
            })
        }
        node_type::FULLSCREEN_BACKGROUND => {
            if data_p != 0 && data_p + fullscreen_background_data::SIZE <= afnc.len() {
                let su = read_f32(afnc, data_p + fullscreen_background_data::SCALE_U);
                let sv = read_f32(afnc, data_p + fullscreen_background_data::SCALE_V);
                if su.is_finite() && su.abs() > MINIMUM_UV_SCALE && su.abs() < UV_SCALE_LIMIT {
                    uv_scale[0] = su;
                }
                if sv.is_finite() && sv.abs() > MINIMUM_UV_SCALE && sv.abs() < UV_SCALE_LIMIT {
                    uv_scale[1] = sv;
                }
            }
            AfncNodeKind::Sprite(AfncSpriteSpecification {
                x: 0.0,
                y: 0.0,
                width: CANVAS_WIDTH,
                height: CANVAS_HEIGHT,
                uv_rectangle: [0.0, 0.0, 1.0, 1.0],
                texture_index: model_texture,
                wrap: model_wrap,
                flipbook: None,
                is_fullscreen_background: true,
                z: 0.0,
            })
        }
        node_type::QUAD_3D => {
            let (mut w, mut h) = model_texture
                .and_then(|i| match resources.get(i)? {
                    AfrcResource::Dds { texture, .. } => Some((texture.width as f32, texture.height as f32)),
                    _ => None,
                })
                .unwrap_or((DEFAULT_QUAD_SIZE, DEFAULT_QUAD_SIZE));
            // 1D sky gradient strips (e.g. CHUNITHM AIR `8x64` sky DDS) are scaled into world units (`* 64`).
            if w <= MAXIMUM_GRADIENT_STRIP_TEXELS || h <= MAXIMUM_GRADIENT_STRIP_TEXELS {
                w *= GRADIENT_STRIP_WORLD_SCALE;
                h *= GRADIENT_STRIP_WORLD_SCALE;
            }
            AfncNodeKind::Quad3D(AfncQuad3DSpecification {
                width: w.max(1.0),
                height: h.max(1.0),
                texture_index: model_texture,
                wrap: model_wrap,
                horizontal: false,
                custom_vertices: model_quad_vertices,
            })
        }
        // `SglParticle2@star`: the exe-exact CPU emitter in [`super::particle3d`].
        node_type::PARTICLE_3D => {
            let mut specification = parse_particle_specification(afnc, 0, false, model_texture, model_wrap, color);
            specification.sgl3d = super::particle3d::Sgl3DParameters::parse(afnc, data_p).map(Box::new);
            AfncNodeKind::Particle(specification)
        }
        node_type::MODEL | node_type::INSTANCED_MODEL => {
            if let Some(svo_index) = model_svo {
                AfncNodeKind::Model(AfncModelSpecification {
                    svo_index,
                    uvc_animations: model_uvc_animations.clone().unwrap_or_default(),
                    uvc_uvs: model_uvc_uvs.clone().unwrap_or_default(),
                })
            } else {
                AfncNodeKind::Group
            }
        }
        node_type::SPRITE_3D => {
            let dual = model_texture.zip(model_texture_secondary).map(|(a, b)| [a, b]);
            if let (Some(primary), Some(secondary)) = (model_texture, model_texture_secondary)
                && let Some(baked) = bake_modulated_dds(raw_dds, primary, secondary, uv_crop)
            {
                let new_index = resources.len();
                resources.push(AfrcResource::Dds {
                    name: String::new(),
                    texture: baked,
                    is_dxt1: true,
                });
                model_texture = Some(new_index);
                uv_crop = None;
            }
            let (w, h, data_billboard) = if data_p != 0 && data_p + sprite_3d_data::SIZE <= afnc.len() {
                let fw = read_f32(afnc, data_p + sprite_3d_data::WIDTH);
                let fh = read_f32(afnc, data_p + sprite_3d_data::HEIGHT);
                let bb = read_u32(afnc, data_p + sprite_3d_data::BILLBOARD) == 1;
                (
                    if fw.is_finite() && fw > MINIMUM_SPRITE_3D_SIZE && fw < SPRITE_3D_SIZE_LIMIT { fw } else { DEFAULT_SPRITE_3D_SIZE },
                    if fh.is_finite() && fh > MINIMUM_SPRITE_3D_SIZE && fh < SPRITE_3D_SIZE_LIMIT { fh } else { DEFAULT_SPRITE_3D_SIZE },
                    bb,
                )
            } else {
                (DEFAULT_SPRITE_3D_SIZE, DEFAULT_SPRITE_3D_SIZE, false)
            };
            let texture_no_alpha = model_texture.is_some_and(|i| {
                matches!(resources.get(i), Some(AfrcResource::Dds { is_dxt1: true, .. }))
            });
            let mut refined_flip = flipbook;
            if let (Some(refined_flipbook), Some(track_index)) = (&mut refined_flip, model_texture)
                && let Some(AfrcResource::Dds { .. }) = resources.get(track_index)
            {
                let min_rows = (refined_flipbook.first_index + refined_flipbook.frame_count).div_ceil(refined_flipbook.columns.max(1));
                refined_flipbook.rows = refined_flipbook.rows.max(min_rows).clamp(1, MAXIMUM_FLIPBOOK_ROWS);
            }
            AfncNodeKind::Sprite3D(AfncSprite3DSpecification {
                width: w,
                height: h,
                texture_index: model_texture,
                wrap: model_wrap,
                billboard: model_billboard || data_billboard,
                flipbook: refined_flip,
                uv_crop,
                material_color: model_material_color,
                additive: blend_hint == ADDITIVE_BLEND_HINT || texture_no_alpha,
                dual,
                dual_wrap: model_wrap_secondary,
            })
        }
        node_type::PARTICLE_2D => AfncNodeKind::Particle(parse_particle_specification(
            afnc,
            data_p,
            true,
            model_texture,
            model_wrap,
            color,
        )),
        node_type::BASIC_PARTICLE => AfncNodeKind::Particle(parse_particle_specification(
            afnc,
            data_p,
            false,
            model_texture,
            model_wrap,
            color,
        )),
        node_type::LIGHT_GROUP => {
            let mask = if data_p != 0 && data_p + LIGHT_MASK_SIZE <= afnc.len() {
                read_u32(afnc, data_p)
            } else {
                u32::MAX
            };
            AfncNodeKind::LightGroup(mask)
        }
        node_type::LIGHT_MASK => {
            let mask = if data_p != 0 && data_p + LIGHT_MASK_SIZE <= afnc.len() {
                read_u32(afnc, data_p)
            } else {
                u32::MAX
            };
            AfncNodeKind::LightMask(mask)
        }
        node_type::CAMERA => {
            let (fov, near, far, roll) = if data_p != 0 && data_p + camera_data::SIZE_WITHOUT_LINKS <= afnc.len() {
                (read_f32(afnc, data_p + camera_data::FIELD_OF_VIEW), read_f32(afnc, data_p + camera_data::NEAR), read_f32(afnc, data_p + camera_data::FAR), read_f32(afnc, data_p))
            } else {
                (camera_node_default::FIELD_OF_VIEW, camera_node_default::NEAR, camera_node_default::FAR, camera_node_default::ROLL)
            };
            let full = data_p != 0 && data_p + camera_data::SIZE <= afnc.len();
            let integer = |o: usize| i32::from_le_bytes(afnc[data_p + o..data_p + o + 4].try_into().unwrap_or([0; 4]));
            let link = |o: usize| if full { AfncCameraLink { id: integer(o), mode: integer(o + camera_link::MODE), index: integer(o + camera_link::INDEX) } } else { AfncCameraLink::NONE };
            AfncNodeKind::Camera(AfncCameraSpecification { fov_degrees: fov, near, far, roll_degrees: roll, offset_flag: if full { integer(camera_data::OFFSET_FLAG) as u32 } else { 0 }, eye: link(camera_data::EYE_LINK), target: link(camera_data::TARGET_LINK) })
        }
        node_type::AMBIENT_LIGHT => AfncNodeKind::Light(AfncLightKind::Ambient),
        node_type::PARALLEL_LIGHT => AfncNodeKind::Light(AfncLightKind::Parallel),
        node_type::POINT_LIGHT => {
            let (start_radius, end_radius) = if data_p != 0 && data_p + point_light_data::SIZE <= afnc.len() {
                let s = read_f32(afnc, data_p + point_light_data::START_RADIUS);
                let e = read_f32(afnc, data_p + point_light_data::END_RADIUS);
                (
                    if s.is_finite() && s >= 0.0 { s } else { DEFAULT_POINT_LIGHT_START_RADIUS },
                    if e.is_finite() && e > 0.0 { e } else { DEFAULT_POINT_LIGHT_END_RADIUS },
                )
            } else {
                (DEFAULT_POINT_LIGHT_START_RADIUS, DEFAULT_POINT_LIGHT_END_RADIUS)
            };
            AfncNodeKind::Light(AfncLightKind::Point { start_radius, end_radius })
        }
        node_type::FOG => {
            let (mode, start, end, min_alpha, max_alpha) = if data_p != 0 && data_p + fog_data::SIZE <= afnc.len() {
                let mode = read_u32(afnc, data_p + fog_data::MODE);
                let s = read_f32(afnc, data_p + fog_data::START);
                let e = read_f32(afnc, data_p + fog_data::END);
                let mn = read_f32(afnc, data_p + fog_data::MINIMUM_ALPHA);
                let mx = read_f32(afnc, data_p + fog_data::MAXIMUM_ALPHA);
                (
                    mode,
                    if s.is_finite() { s } else { fog_default::START },
                    if e.is_finite() && (e - s).abs() > fog_default::MINIMUM_RANGE { e } else { s + fog_default::RANGE },
                    if mn.is_finite() { mn.clamp(0.0, 1.0) } else { 0.0 },
                    if mx.is_finite() { mx.clamp(0.0, 1.0) } else { 1.0 },
                )
            } else {
                (1, fog_default::START, fog_default::END, 0.0, 1.0)
            };
            AfncNodeKind::Light(AfncLightKind::Fog { mode, start, end, min_alpha, max_alpha })
        }
        node_type::HEMISPHERE_LIGHT => AfncNodeKind::Light(AfncLightKind::Hemisphere),
        node_type::RIM_LIGHT => {
            let (power, intensity) = if data_p != 0 && data_p + rim_light_data::SIZE <= afnc.len() {
                let p = read_f32(afnc, data_p + rim_light_data::POWER);
                let raw_intensity = read_f32(afnc, data_p + rim_light_data::INTENSITY);
                (
                    if p.is_finite() && p > MINIMUM_RIM_LIGHT_POWER { p } else { DEFAULT_RIM_LIGHT_POWER },
                    if raw_intensity.is_finite() && raw_intensity >= 0.0 { raw_intensity } else { 1.0 },
                )
            } else {
                (DEFAULT_RIM_LIGHT_POWER, 1.0)
            };
            AfncNodeKind::Light(AfncLightKind::Rim { power, intensity })
        }
        // Both ctors bail out (no geometry) when the texture repeat length is below `EPSILON`.
        node_type::LOCUS_BELT if data_p != 0 && data_p + locus_belt_data::SIZE <= afnc.len() && read_f32(afnc, data_p + locus_belt_data::UV_LENGTH) >= MINIMUM_LOCUS_UV_LENGTH => {
            AfncNodeKind::LocusBelt(AfncLocusBeltSpecification {
                world_mode: read_u32(afnc, data_p),
                interpolation: read_u32(afnc, data_p + locus_belt_data::INTERPOLATION),
                history: read_u32(afnc, data_p + locus_belt_data::HISTORY),
                segments: read_u32(afnc, data_p + locus_belt_data::SEGMENTS),
                width: [read_f32(afnc, data_p + locus_belt_data::HEAD_WIDTH), read_f32(afnc, data_p + locus_belt_data::TAIL_WIDTH)],
                alpha: [read_i32(afnc, data_p + locus_belt_data::HEAD_ALPHA), read_i32(afnc, data_p + locus_belt_data::TAIL_ALPHA)],
                uv_length: read_f32(afnc, data_p + locus_belt_data::UV_LENGTH),
                camera_offset: read_f32(afnc, data_p + locus_belt_data::CAMERA_OFFSET),
                per_point_side: read_u32(afnc, data_p + locus_belt_data::PER_POINT_SIDE) != 0,
                distance_uv: read_u32(afnc, data_p + locus_belt_data::DISTANCE_UV) != 0,
                texture_index: model_texture,
                wrap: model_wrap,
            })
        }
        node_type::LOCUS_FLAG if data_p != 0 && data_p + locus_flag_data::SIZE <= afnc.len() && read_f32(afnc, data_p + locus_flag_data::UV_LENGTH) >= MINIMUM_LOCUS_UV_LENGTH => {
            let end = |p: usize| AfncLocusFlagEnd {
                space: read_u32(afnc, p),
                node: read_u32(afnc, p + locus_flag_end::NODE),
                position_only: read_u32(afnc, p + locus_flag_end::POSITION_ONLY) == 1,
                bone: read_i32(afnc, p + locus_flag_end::BONE),
                spread: read_u32(afnc, p + locus_flag_end::SPREAD),
                spread_amount: read_f32(afnc, p + locus_flag_end::SPREAD_AMOUNT),
                offset: [read_f32(afnc, p + locus_flag_end::OFFSET_X), read_f32(afnc, p + locus_flag_end::OFFSET_Y), read_f32(afnc, p + locus_flag_end::OFFSET_Z)],
                color: read_u32(afnc, p + locus_flag_end::COLOR),
            };
            AfncNodeKind::LocusFlag(AfncLocusFlagSpecification {
                interpolation: read_u32(afnc, data_p),
                history: read_u32(afnc, data_p + locus_flag_data::HISTORY),
                segments: read_u32(afnc, data_p + locus_flag_data::SEGMENTS),
                alpha: [read_i32(afnc, data_p + locus_flag_data::HEAD_ALPHA), read_i32(afnc, data_p + locus_flag_data::TAIL_ALPHA)],
                uv_length: read_f32(afnc, data_p + locus_flag_data::UV_LENGTH),
                camera_offset: read_f32(afnc, data_p + locus_flag_data::CAMERA_OFFSET),
                ends: [end(data_p + locus_flag_data::FIRST_END), end(data_p + locus_flag_data::SECOND_END)],
                distance_uv: read_u32(afnc, data_p + locus_flag_data::DISTANCE_UV) != 0,
                texture_index: model_texture,
                wrap: model_wrap,
            })
        }
        node_type::TIME_RATE => {
            // Ctor `0x1321ab0`: every key goes into channel 0 of the key track; a flagged
            // key's value is zeroed in place first.
            let mut specification = AfncTimeRateSpecification::default();
            if data_p != 0 && data_p + time_rate_data::SIZE <= afnc.len() {
                specification.looping = read_u32(afnc, data_p) != 0;
                let count = read_u32(afnc, data_p + time_rate_data::KEY_COUNT) as usize;
                let kf_pointer = read_u32(afnc, data_p + time_rate_data::KEYS) as usize;
                if kf_pointer != 0 && count < TIME_RATE_KEY_LIMIT && kf_pointer + count * time_rate_key::SIZE <= afnc.len() {
                    specification.keys = (0..count)
                        .map(|i| {
                            let p = kf_pointer + i * time_rate_key::SIZE;
                            let hold = read_u32(afnc, p + time_rate_key::HOLD) != 0;
                            AfncTimeRateKey { duration: read_f32(afnc, p), value: if hold { 0.0 } else { read_f32(afnc, p + time_rate_key::RATE) }, hold }
                        })
                        .collect();
                }
            }
            AfncNodeKind::TimeRate(specification)
        }
        node_type::WIND => {
            let (strength, period) = if data_p != 0 && data_p + wind_data::SIZE <= afnc.len() {
                let wx = read_f32(afnc, data_p + wind_data::STRENGTH_X);
                let wy = read_f32(afnc, data_p + wind_data::STRENGTH_Y);
                let wz = read_f32(afnc, data_p + wind_data::STRENGTH_Z);
                let p = read_f32(afnc, data_p + wind_data::PERIOD);
                (
                    [
                        if wx.is_finite() { wx.clamp(-MAXIMUM_WIND_STRENGTH, MAXIMUM_WIND_STRENGTH) } else { 0.0 },
                        if wy.is_finite() { wy.clamp(-MAXIMUM_WIND_STRENGTH, MAXIMUM_WIND_STRENGTH) } else { 0.0 },
                        if wz.is_finite() { wz.clamp(-MAXIMUM_WIND_STRENGTH, MAXIMUM_WIND_STRENGTH) } else { 0.0 },
                    ],
                    if p.is_finite() && p > 1.0 { p } else { DEFAULT_WIND_PERIOD },
                )
            } else {
                ([0.0; 3], DEFAULT_WIND_PERIOD)
            };
            AfncNodeKind::Wind { strength, period }
        }
        node_type::REFLECTION_MAP => {
            let intensity = if data_p != 0 && data_p + environment_map_data::SIZE <= afnc.len() {
                let v = read_f32(afnc, data_p + environment_map_data::INTENSITY);
                if v.is_finite() && v > 0.0 && v <= MAXIMUM_ENVIRONMENT_MAP_INTENSITY { v } else { DEFAULT_ENVIRONMENT_MAP_INTENSITY }
            } else {
                DEFAULT_ENVIRONMENT_MAP_INTENSITY
            };
            AfncNodeKind::Light(AfncLightKind::ReflectionMap { intensity })
        }
        node_type::SPHERE_ENVIRONMENT_MAP => {
            let intensity = if data_p != 0 && data_p + environment_map_data::SIZE <= afnc.len() {
                let v = read_f32(afnc, data_p + environment_map_data::INTENSITY);
                if v.is_finite() && v > 0.0 && v <= MAXIMUM_ENVIRONMENT_MAP_INTENSITY { v } else { DEFAULT_ENVIRONMENT_MAP_INTENSITY }
            } else {
                DEFAULT_ENVIRONMENT_MAP_INTENSITY
            };
            AfncNodeKind::Light(AfncLightKind::SphereEnvironmentMap { intensity })
        }
        node_type::SHADOW_PARALLEL_LIGHT => AfncNodeKind::Light(AfncLightKind::ShadowParallel),
        node_type::BLOOM | node_type::BLOOM_2 => {
            let mut intensity = 0.0_f32;
            if data_p != 0 && data_p + bloom_data::SIZE <= afnc.len() && read_u32(afnc, data_p + bloom_data::ENABLED) != 0 {
                let pointer_offset = if node_type == node_type::BLOOM { bloom_data::KEYS } else { bloom_data::KEYS_OF_BLOOM_2 };
                let kf_pointer = read_u32(afnc, data_p + pointer_offset) as usize;
                if kf_pointer != 0 && kf_pointer + bloom_key::SIZE <= afnc.len() {
                    let v = read_f32(afnc, kf_pointer + bloom_key::INTENSITY);
                    if v.is_finite() && v > 0.0 && v < BLOOM_INTENSITY_LIMIT {
                        intensity = v;
                    }
                }
            }
            AfncNodeKind::Filter(AfncFilterSpecification::Bloom { intensity })
        }
        node_type::COLOR_GRADE => {
            let mut specification = AfncFilterSpecification::Other;
            if data_p != 0 && data_p + color_grade_data::SIZE <= afnc.len() && read_u32(afnc, data_p + color_grade_data::ENABLED) != 0 {
                let looping = read_u32(afnc, data_p + color_grade_data::LOOPING) != 0;
                let kf_count = (read_u32(afnc, data_p + color_grade_data::KEY_COUNT) as usize).min(MAXIMUM_COLOR_GRADE_KEYS);
                let kf_pointer = read_u32(afnc, data_p + color_grade_data::KEYS) as usize;
                if kf_count > 0 && kf_pointer != 0 && kf_pointer + kf_count * color_grade_key::SIZE <= afnc.len() {
                    let mut keys = Vec::with_capacity(kf_count);
                    for i in 0..kf_count {
                        let o = kf_pointer + i * color_grade_key::SIZE;
                        let frame = read_f32(afnc, o);
                        let tint = unpack_rgba_u32(read_u32(afnc, o + color_grade_key::TINT));
                        let saturation = read_f32(afnc, o + color_grade_key::SATURATION);
                        let brightness = read_f32(afnc, o + color_grade_key::BRIGHTNESS);
                        let contrast = read_f32(afnc, o + color_grade_key::CONTRAST);
                        let gamma = read_f32(afnc, o + color_grade_key::GAMMA);
                        let power = read_f32(afnc, o + color_grade_key::POWER);
                        if frame.is_finite()
                            && saturation.is_finite()
                            && brightness.is_finite()
                            && contrast.is_finite()
                            && gamma.is_finite()
                            && power.is_finite()
                        {
                            keys.push(AfncColorGradeKey {
                                frame: frame.max(0.0),
                                tint,
                                saturation: saturation.clamp(0.0, color_grade_limit::MAXIMUM_SATURATION),
                                brightness: brightness.clamp(-color_grade_limit::MAXIMUM_BRIGHTNESS, color_grade_limit::MAXIMUM_BRIGHTNESS),
                                contrast: contrast.clamp(0.0, color_grade_limit::MAXIMUM_CONTRAST),
                                gamma: gamma.clamp(color_grade_limit::MINIMUM_GAMMA, color_grade_limit::MAXIMUM_GAMMA),
                                power: power.clamp(color_grade_limit::MINIMUM_POWER, color_grade_limit::MAXIMUM_POWER),
                            });
                        }
                    }
                    if !keys.is_empty() {
                        specification = AfncFilterSpecification::ColorGrade { looping, keys };
                    }
                }
            }
            AfncNodeKind::Filter(specification)
        }
        node_type::DEPTH_OF_FIELD => AfncNodeKind::Filter(AfncFilterSpecification::Dof),
        node_type::MORPHOLOGICAL_ANTIALIASING => AfncNodeKind::Filter(AfncFilterSpecification::Mlaa),
        node_type::OTHER_FILTER => AfncNodeKind::Filter(AfncFilterSpecification::Other),
        // `SglSolid` ctor: the data block is copied as is (`+0x18` and `+0x28` unused).
        node_type::SOLID if data_p != 0 && data_p + solid_data::SIZE <= afnc.len() => AfncNodeKind::Solid(AfncSolidSpecification {
            parameters: super::solid::SolidParameters {
                version: read_u32(afnc, data_p),
                kind: read_u32(afnc, data_p + solid_data::KIND),
                parameters: [
                    read_f32(afnc, data_p + solid_data::PARAMETER_1),
                    read_f32(afnc, data_p + solid_data::PARAMETER_2),
                    read_f32(afnc, data_p + solid_data::PARAMETER_3),
                    read_f32(afnc, data_p + solid_data::PARAMETER_4),
                ],
                alpha: [afnc[data_p + solid_data::TOP_ALPHA], afnc[data_p + solid_data::BOTTOM_ALPHA]],
                uv_mode: read_u32(afnc, data_p + solid_data::UV_MODE) as i32,
                caps: read_u32(afnc, data_p + solid_data::CAPS) & SOLID_CAPS_BIT != 0,
                smooth: read_u32(afnc, data_p + solid_data::SMOOTH) & SOLID_SMOOTH_BIT != 0,
            },
            texture_index: model_texture,
            wrap: model_wrap,
        }),
        _ => {
            AfncNodeKind::Group
        }
    };

    let my_index = nodes.len();
    nodes.push(AfncNode {
        index,
        node_type,
        duration_or_tag,
        flags,
        blend_hint,
        detach_transform,
        kind,
        primary_motion_id,
        transform_channels,
        alternate_motions,
        transform_keys,
        color,
        color_keys,
        color_secondary,
        color_keys_secondary,
        uv_scroll,
        uv_scale,
        uv1_scroll,
        uv1_scale,
        animation,
        textures: texture_modifiers,
        texture_lists: model_texture_lists,
        texture_source: model_texture_source,
        material: model_material,
        children: Vec::new(),
        spawn,
        motion_resource: [model_uvc_animations, model_uvc_uvs],
        draw_layer,
        draw_priority,
        translucent,
        translucent_from_flag,
    });

    // Walk child linked list via `next_sibling` (`+0x54`).
    let mut cp = child_p;
    let mut child_seen = HashSet::new();
    let mut slot = 0_u32;
    while cp != 0 && cp + node_record::SIZE <= afnc.len() && child_seen.insert(cp) {
        let sibling = read_u32(afnc, cp + node_record::NEXT_SIBLING) as usize;
        if let Some(child_index) = parse_node_recursive(afnc, cp, resources, raw_dds, nodes, visited) {
            if let Some(s) = nodes[child_index].spawn.as_mut() {
                s.description = slot;
            }
            nodes[my_index].children.push(child_index);
        }
        slot += 1;
        cp = sibling;
    }

    Some(my_index)
}

/// Most nodes a scene may reach once Cor copies are cloned.
const MAX_EXPANDED_NODES: usize = 8192;

fn clone_subtree(nodes: &mut Vec<AfncNode>, source: usize) -> usize {
    let mut copy = nodes[source].clone();
    let kids = std::mem::take(&mut copy.children);
    let index = nodes.len();
    nodes.push(copy);
    let cloned = kids.into_iter().map(|c| clone_subtree(nodes, c)).collect();
    nodes[index].children = cloned;
    index
}

/// Clones every Cor spawn copy past the first (copies per spawn × spawn events) and orders each
/// child list the way the exe builds it: the spawner appends new nodes at the end of the list
/// (`0x12a6627`) and a spawn pass runs the descriptors in slot order, so children sort by
/// spawn frame, slot, event and copy.
fn expand_spawn_copies(nodes: &mut Vec<AfncNode>, root: usize) {
    if let Some(r) = nodes.get_mut(root) {
        r.spawn = None;
    }
    let mut stack = vec![root];
    while let Some(p) = stack.pop() {
        let kids = std::mem::take(&mut nodes[p].children);
        let mut out: Vec<(f32, u32, u32, u32, usize)> = Vec::with_capacity(kids.len());
        for (child_order, &c) in (0_u32..).zip(&kids) {
            let Some(s) = nodes[c].spawn else {
                out.push((0.0, child_order, 0, 0, c));
                continue;
            };
            let count = s.schedule.max_count();
            for batch in 0..s.schedule.max_batches() {
                let frame = s.schedule.batch_frame(batch);
                for k in 0..count {
                    let index = if batch == 0 && k == 0 {
                        c
                    } else if nodes.len() < MAX_EXPANDED_NODES {
                        clone_subtree(nodes, c)
                    } else {
                        continue;
                    };
                    nodes[index].spawn = Some(AfncSpawnCopy { batch, k, count, serial: batch * count + k, ..s });
                    out.push((frame, s.description, batch, k, index));
                }
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
        nodes[p].children = out.iter().map(|e| e.4).collect();
        stack.extend(nodes[p].children.iter().rev());
    }
}

/// Node creation order with step-1 clocks: the root, then each spawn pass in turn; a pass walks
/// the tree in pre-order and each node creates its due children in list order (`0x12a4f70`).
fn creation_order(nodes: &[AfncNode], root: usize) -> Vec<usize> {
    // (frame created, pre-order position of the parent, position among siblings, node)
    let mut keys: Vec<(f32, usize, usize, usize)> = vec![(-1.0, 0, 0, root)];
    let mut pre = 0_usize;
    let mut stack = vec![(root, 0.0_f32)];
    while let Some((p, born)) = stack.pop() {
        let here = pre;
        pre += 1;
        let Some(node) = nodes.get(p) else { continue };
        for (position, &c) in node.children.iter().enumerate() {
            let t = born + nodes[c].spawn.map_or(0.0, |s| s.schedule.batch_frame(s.batch));
            keys.push((t, here, position, c));
        }
        for &c in node.children.iter().rev() {
            let t = born + nodes[c].spawn.map_or(0.0, |s| s.schedule.batch_frame(s.batch));
            stack.push((c, t));
        }
    }
    keys.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    keys.into_iter().map(|k| k.3).collect()
}

/// Bytes of one `u32`, `i32` or `f32` of an array.
const WORD_SIZE: usize = 4;

/// Payload of a motion set track.
mod motion_set_payload {
    pub const ORDER: usize = 4;
    pub const REPEAT: usize = 8;
    pub const RANDOM: usize = 0xc;
    pub const BLEND: usize = 0x10;
    pub const BLEND_FRAMES: usize = 0x14;
    pub const MATRIX: usize = 0x18;
    pub const ENTRY_COUNT: usize = 0x1c;
    pub const ENTRIES: usize = 0x20;
    pub const SIZE: usize = 0x24;
}

/// An entry of a motion set: the motion first, then these fields.
mod motion_set_entry {
    pub const PARAMETER: usize = 4;
    pub const SPEED: usize = 8;
    pub const START: usize = 0xc;
    pub const END: usize = 0x10;
    pub const REPEAT: usize = 0x14;
    pub const RANDOM_REPEAT: usize = 0x1c;
    pub const LOOP_HOLD: usize = 0x20;
    pub const END_HOLD: usize = 0x24;
    pub const WRAP_FROM_EDGE: usize = 0x28;
    pub const BLEND_FROM: usize = 0x4c;
    pub const ACTIONS_ENABLED: usize = 0x50;
    pub const ACTIONS: usize = 0x54;
    pub const ACTION_COUNT: usize = 0x58;
    pub const SIZE: usize = 0x5c;
}

/// An action of a motion set entry or a change state track: seven words.
mod action_record {
    pub const SIZE: usize = 0x1c;
}

/// Most entries read from one motion set.
const MAXIMUM_MOTION_SET_ENTRIES: usize = 256;
/// Most actions read from one motion set entry.
const MAXIMUM_ENTRY_ACTIONS: usize = 256;

/// `MomMotionSet` payload (`0x14f2a90`); `None` when the ctor leaves the Mom off.
fn parse_animation_motion_set(afnc: &[u8], pay: usize) -> Option<AnimationMotionSetTrack> {
    if pay == 0 || pay + motion_set_payload::SIZE > afnc.len() {
        return None;
    }
    let n = (read_u32(afnc, pay + motion_set_payload::ENTRY_COUNT) as usize).min(MAXIMUM_MOTION_SET_ENTRIES);
    if n == 0 {
        return None;
    }
    let ep = read_u32(afnc, pay + motion_set_payload::ENTRIES) as usize;
    let entries: Vec<AnimationMotionSetEntry> = (0..n)
        .map(|k| ep + motion_set_entry::SIZE * k)
        .take_while(|&p| ep != 0 && p + motion_set_entry::SIZE <= afnc.len())
        .map(|p| {
            let na = (read_u32(afnc, p + motion_set_entry::ACTION_COUNT) as usize).min(MAXIMUM_ENTRY_ACTIONS);
            let ap = read_u32(afnc, p + motion_set_entry::ACTIONS) as usize;
            let actions = if read_u32(afnc, p + motion_set_entry::ACTIONS_ENABLED) == 0 {
                Vec::new()
            } else {
                (0..na)
                    .map(|k| ap + action_record::SIZE * k)
                    .take_while(|&q| ap != 0 && q + action_record::SIZE <= afnc.len())
                    .map(|q| std::array::from_fn(|i| read_i32(afnc, q + WORD_SIZE * i)))
                    .collect()
            };
            AnimationMotionSetEntry {
                motion: read_i32(afnc, p),
                parameter: read_i32(afnc, p + motion_set_entry::PARAMETER),
                speed: read_f32(afnc, p + motion_set_entry::SPEED),
                start: read_f32(afnc, p + motion_set_entry::START),
                end: read_f32(afnc, p + motion_set_entry::END),
                repeat: read_i32(afnc, p + motion_set_entry::REPEAT),
                random_repeat: read_u32(afnc, p + motion_set_entry::RANDOM_REPEAT) != 0,
                loop_hold: read_f32(afnc, p + motion_set_entry::LOOP_HOLD),
                end_hold: read_f32(afnc, p + motion_set_entry::END_HOLD),
                wrap_from_edge: read_u32(afnc, p + motion_set_entry::WRAP_FROM_EDGE) != 0,
                blend_from: read_f32(afnc, p + motion_set_entry::BLEND_FROM),
                actions,
            }
        })
        .collect();
    (entries.len() == n).then(|| AnimationMotionSetTrack {
        target: read_u32(afnc, pay),
        order: read_u32(afnc, pay + motion_set_payload::ORDER),
        repeat: read_i32(afnc, pay + motion_set_payload::REPEAT),
        random: read_u32(afnc, pay + motion_set_payload::RANDOM),
        blend: read_u32(afnc, pay + motion_set_payload::BLEND) != 0,
        blend_frames: read_i32(afnc, pay + motion_set_payload::BLEND_FRAMES),
        matrix: read_i32(afnc, pay + motion_set_payload::MATRIX),
        entries,
        star: false,
    })
}

/// A `{track ptr, count}` list header (node `+0x48` init / `+0x4c` post).
fn read_animation_list(afnc: &[u8], list_p: usize) -> Vec<AnimationTrack> {
    if list_p == 0 || list_p + track_list::SIZE > afnc.len() {
        return Vec::new();
    }
    parse_animation_tracks(afnc, read_u32(afnc, list_p) as usize, read_u32(afnc, list_p + track_list::COUNT) as usize)
}

/// A vector of three floats, which starts with X.
mod vector {
    pub const Y: usize = 4;
    pub const Z: usize = 8;
}

/// Payload of a time rate track, which starts with the rate.
mod time_rate_payload {
    pub const COUNT: usize = 4;
    pub const SIZE: usize = 8;
}

/// Payload of a turn camera track, which starts with the mode.
mod turn_camera_payload {
    pub const DISTANCE: usize = 4;
    pub const SIZE: usize = 8;
}

/// Payload of a linear placement track, which starts with the first point.
mod place_linear_payload {
    pub const TO: usize = 0x10;
    pub const SIZE: usize = 0x1c;
}

/// Payload of a fan placement track.
mod place_fan_payload {
    pub const START: usize = 4;
    pub const END: usize = 8;
    pub const RADIUS: usize = 0xc;
    pub const ROTATE: usize = 0x10;
    pub const SIZE: usize = 0x14;
}

/// Payload of an individual placement track, which starts with the mode.
mod place_individual_payload {
    pub const ENTRY_COUNT: usize = 4;
    pub const ENTRIES: usize = 8;
    pub const SIZE: usize = 0xc;
}

/// A placement, which starts with the position.
mod place_individual_entry {
    pub const ROTATION: usize = 0x10;
    pub const SCALE: usize = 0x20;
    pub const SIZE: usize = 0x30;
}

/// Payload of a matrix erase track, which starts with the switch of the rotation.
mod matrix_erase_payload {
    pub const AXIS_X: usize = 4;
    pub const AXIS_Y: usize = 8;
    pub const AXIS_Z: usize = 0xc;
    pub const SIZE: usize = 0x10;
}

/// Payload of the second matrix erase track.
mod matrix_erase_2_payload {
    pub const TRANSLATION_X: usize = 4;
    pub const TRANSLATION_Y: usize = 8;
    pub const TRANSLATION_Z: usize = 0xc;
    pub const SCALE_X: usize = 0x10;
    pub const SCALE_Y: usize = 0x14;
    pub const SCALE_Z: usize = 0x18;
    pub const SIZE: usize = 0x1c;
}

/// Payload of a coordinate track, which starts with the entry count.
mod coordinate_payload {
    pub const ENTRIES: usize = 4;
    pub const SIZE: usize = 8;
}

/// An entry of a coordinate track.
mod coordinate_entry {
    pub const ID: usize = 4;
    pub const TRANSLATION_ONLY: usize = 8;
    pub const BONE_INDEX: usize = 0xc;
    pub const BONE_NAME: usize = 0x10;
    pub const SIZE: usize = 0x14;
}

/// Payload of a multi coordinate track, which starts with the entry count.
mod multi_coordinate_payload {
    pub const ENTRIES: usize = 4;
    pub const COORDINATE_ID: usize = 8;
    pub const TRANSLATION_ONLY: usize = 0xc;
    pub const INDEX_MODE: usize = 0x10;
    pub const INDEX: usize = 0x14;
    pub const NOTIFY: usize = 0x1c;
    pub const SIZE: usize = 0x20;
}

/// An entry of a multi coordinate track.
mod multi_coordinate_entry {
    pub const INDEX: usize = 4;
    pub const SIZE: usize = 12;
}

/// Payload of an essence set track.
mod essence_set_payload {
    pub const INDEX: usize = 4;
    pub const MODE: usize = 8;
    pub const KEY_COUNT: usize = 0xc;
    pub const KEYS: usize = 0x10;
    pub const SIZE: usize = 0x14;
}

/// A key of an essence set track.
mod essence_set_key {
    pub const FROM: usize = 4;
    pub const TO: usize = 8;
    pub const SIZE: usize = 0xc;
}

/// Payload of a model texture change track.
mod model_texture_change_payload {
    pub const NAME: usize = 4;
    pub const SPEED: usize = 8;
    pub const LOOPED: usize = 0xc;
    pub const START: usize = 0x10;
    pub const END: usize = 0x14;
    pub const RANDOM: usize = 0x18;
    pub const SIZE: usize = 0x1c;
}

/// Payload of a UV scroll track.
mod uv_scroll_payload {
    pub const LAYER: usize = 4;
    pub const INTERVAL: usize = 8;
    pub const PHASE: usize = 0xc;
    pub const OFFSET_U: usize = 0x10;
    pub const OFFSET_V: usize = 0x14;
    pub const END_U: usize = 0x18;
    pub const END_V: usize = 0x1c;
    pub const SIZE: usize = 0x20;
}

/// Payload of a UV set track.
mod uv_set_payload {
    pub const MODE: usize = 4;
    pub const LEFT: usize = 8;
    pub const TOP: usize = 0x0c;
    pub const RIGHT: usize = 0x10;
    pub const BOTTOM: usize = 0x14;
    pub const SPEED_U: usize = 0x18;
    pub const SPEED_V: usize = 0x1c;
    pub const INTERVAL: usize = 0x20;
    pub const FLAGS: usize = 0x24;
    pub const RECTANGLE_END: usize = 0x18;
    pub const SIZE: usize = 0x28;
}

/// Payload of a pattern (flipbook) track, which starts with the first texture.
mod pattern_payload {
    pub const TEXTURE_LAST: usize = 4;
    pub const RANDOM_TEXTURE: usize = 8;
    pub const REPEAT_FIRST: usize = 0xc;
    pub const REPEAT_SECOND: usize = 0x10;
    pub const LAYOUT: usize = 0x14;
    pub const COLUMNS: usize = 0x18;
    pub const ROWS: usize = 0x1c;
    pub const FRAMES_PER_CELL: usize = 0x20;
    pub const FIRST_CELL: usize = 0x24;
    pub const LAST_CELL: usize = 0x28;
    pub const DIRECTION: usize = 0x2c;
    pub const START: usize = 0x30;
    pub const LOOPING: usize = 0x34;
    pub const TARGET_FLAG: usize = 0x38;
    pub const RECTANGLES: usize = 0x3c;
    pub const RECTANGLE_COUNT: usize = 0x40;
    pub const DIRECTION_END: usize = 0x30;
    pub const SIZE: usize = 0x44;
}

/// A cell rectangle of a pattern track: four floats.
mod pattern_rectangle {
    pub const SIZE: usize = 16;
}

/// Payload of an interlocked material track, which starts with the key count.
mod material_interlocked_payload {
    pub const KEYS: usize = 4;
    pub const MODE: usize = 8;
    pub const OPERATION: usize = 0xc;
    pub const NODE_ID: usize = 0x10;
    pub const SIZE: usize = 0x14;
}

/// A key of an interlocked material track, which starts with the colour.
mod material_interlocked_key {
    pub const POSITION: usize = 4;
    pub const SIZE: usize = 8;
}

/// Payload of a send parameter track.
mod send_parameter_payload {
    pub const START: usize = 4;
    pub const END: usize = 8;
    pub const END_HOLD: usize = 0xc;
    pub const KEY_COUNT: usize = 0x10;
    pub const KEYS: usize = 0x14;
    pub const TARGET: usize = 0x18;
    pub const TARGET_ID: usize = 0x1c;
    pub const MODE: usize = 0x20;
    pub const PARAMETER: usize = 0x28;
    pub const END_MODE: usize = 0x2c;
    pub const ORDER: usize = 0x30;
    pub const TIME_MODE: usize = 0x34;
    pub const CLAMP: usize = 0x38;
    pub const UPPER_BOUND: usize = 0x3c;
    pub const LOWER_BOUND: usize = 0x40;
    pub const SIZE: usize = 0x44;
}

/// A key of a send parameter track, which starts with the kind.
mod send_parameter_key {
    pub const VALUES: usize = 4;
    pub const DURATION: usize = 0x14;
    pub const SIZE: usize = 0x18;
}

/// Most entries or keys read from one track.
const MAXIMUM_TRACK_ENTRIES: usize = 4096;
/// Most entries read from one multi coordinate track.
const MAXIMUM_MULTI_COORDINATE_ENTRIES: usize = 256;
/// [`AnimationSendParameterTrack::clamp`] mode that wraps the value into the bounds.
const SEND_PARAMETER_CLAMP_WRAP: u32 = 2;
/// A wrapping track whose bounds are closer than this is left out (`0x14f6a50`).
const MINIMUM_WRAP_RANGE: f32 = 1e-7;

/// `count` tracks from `tick`, following each track's `+0x20` link (`0x12a6a60` loop).
fn parse_animation_tracks(afnc: &[u8], mut tick: usize, count: usize) -> Vec<AnimationTrack> {
    let mut out = Vec::new();
    for _ in 0..count.min(MAXIMUM_TRACKS) {
        if tick == 0 || tick + track_record::SIZE > afnc.len() {
            break;
        }
        let tt = read_u32(afnc, tick);
        let pay = read_u32(afnc, tick + track_record::PAYLOAD) as usize;
        let parsed = match tt {
            track_type::MATRIX => parse_animation_matrix(afnc, pay).map(AnimationTrack::Matrix),
            track_type::MATRIX_GOAL => parse_animation_goal(afnc, pay).map(AnimationTrack::Goal),
            track_type::CHANGE_STATE => parse_animation_change_state(afnc, pay).map(AnimationTrack::ChangeState),
            // No payload: the ctor sets flag `0x2` and the Mom never runs.
            track_type::TIME_RATE => (pay != 0 && pay + time_rate_payload::SIZE <= afnc.len())
                .then(|| AnimationTrack::TimeRate(AnimationTimeRateTrack { rate: read_f32(afnc, pay), count: read_i32(afnc, pay + time_rate_payload::COUNT) })),
            // No payload: flag `0x2`, never runs.
            track_type::TURN_CAMERA => (pay != 0 && pay + turn_camera_payload::SIZE <= afnc.len())
                .then(|| AnimationTrack::TurnCamera(AnimationTurnCameraTrack { mode: read_u32(afnc, pay), distance: read_f32(afnc, pay + turn_camera_payload::DISTANCE) })),
            track_type::PLACE_LINEAR => (pay != 0 && pay + place_linear_payload::SIZE <= afnc.len()).then(|| {
                let v = |p: usize| [read_f32(afnc, p), read_f32(afnc, p + vector::Y), read_f32(afnc, p + vector::Z)];
                AnimationTrack::PlaceLinear(AnimationPlaceLinearTrack { from: v(pay), to: v(pay + place_linear_payload::TO) })
            }),
            track_type::PLACE_FAN => (pay != 0 && pay + place_fan_payload::SIZE <= afnc.len()).then(|| {
                AnimationTrack::PlaceFan(AnimationPlaceFanTrack {
                    axis: read_u32(afnc, pay),
                    start: read_f32(afnc, pay + place_fan_payload::START),
                    end: read_f32(afnc, pay + place_fan_payload::END),
                    radius: read_f32(afnc, pay + place_fan_payload::RADIUS),
                    rotate: read_u32(afnc, pay + place_fan_payload::ROTATE),
                })
            }),
            track_type::MATRIX_ERASE => (pay != 0 && pay + matrix_erase_payload::SIZE <= afnc.len()).then(|| {
                let on = |p: usize| read_u32(afnc, p) != 0;
                AnimationTrack::MatrixErase(AnimationMatrixEraseTrack { rotation: on(pay), axes: [on(pay + matrix_erase_payload::AXIS_X), on(pay + matrix_erase_payload::AXIS_Y), on(pay + matrix_erase_payload::AXIS_Z)] })
            }),
            track_type::MATRIX_ERASE_2 => (pay != 0 && pay + matrix_erase_2_payload::SIZE <= afnc.len()).then(|| {
                let on = |p: usize| read_u32(afnc, p) != 0;
                AnimationTrack::MatrixErase2(AnimationMatrixErase2Track {
                    rotation: on(pay),
                    translation: [on(pay + matrix_erase_2_payload::TRANSLATION_X), on(pay + matrix_erase_2_payload::TRANSLATION_Y), on(pay + matrix_erase_2_payload::TRANSLATION_Z)],
                    scale: [on(pay + matrix_erase_2_payload::SCALE_X), on(pay + matrix_erase_2_payload::SCALE_Y), on(pay + matrix_erase_2_payload::SCALE_Z)],
                })
            }),
            track_type::MULTI_COORDINATE => (pay != 0 && pay + multi_coordinate_payload::SIZE <= afnc.len()).then(|| {
                let n = (read_u32(afnc, pay) as usize).min(MAXIMUM_MULTI_COORDINATE_ENTRIES);
                let ep = read_u32(afnc, pay + multi_coordinate_payload::ENTRIES) as usize;
                let entries = (0..n)
                    .map(|k| ep + multi_coordinate_entry::SIZE * k)
                    .take_while(|&p| ep != 0 && p + multi_coordinate_entry::SIZE <= afnc.len())
                    .map(|p| (read_u32(afnc, p), read_i32(afnc, p + multi_coordinate_entry::INDEX)))
                    .collect();
                AnimationTrack::MultiCoordinate(AnimationMultiCoordinateTrack {
                    coordinate_id: read_i32(afnc, pay + multi_coordinate_payload::COORDINATE_ID),
                    translation_only: read_u32(afnc, pay + multi_coordinate_payload::TRANSLATION_ONLY) == 1,
                    index_mode: read_u32(afnc, pay + multi_coordinate_payload::INDEX_MODE),
                    index: read_i32(afnc, pay + multi_coordinate_payload::INDEX),
                    notify: read_u32(afnc, pay + multi_coordinate_payload::NOTIFY) != 0,
                    entries,
                })
            }),
            // The ctor (`0x12c5e10`) keeps the payload; none sets flag `0x2`.
            track_type::PLACE_INDIVIDUAL => (pay != 0 && pay + place_individual_payload::SIZE <= afnc.len()).then(|| {
                let n = (read_i32(afnc, pay + place_individual_payload::ENTRY_COUNT).max(0) as usize).min(MAXIMUM_TRACK_ENTRIES);
                let ep = read_u32(afnc, pay + place_individual_payload::ENTRIES) as usize;
                let v = |p: usize| [read_f32(afnc, p), read_f32(afnc, p + vector::Y), read_f32(afnc, p + vector::Z)];
                let entries = (0..n)
                    .map(|k| ep + place_individual_entry::SIZE * k)
                    .take_while(|&p| ep != 0 && p + place_individual_entry::SIZE <= afnc.len())
                    .map(|p| AnimationPlaceEntry { position: v(p), rotation: v(p + place_individual_entry::ROTATION), scale: v(p + place_individual_entry::SCALE) })
                    .collect();
                AnimationTrack::PlaceIndividual(AnimationPlaceIndividualTrack { mode: read_u32(afnc, pay), entries })
            }),
            // `0x14f5cc0`: no payload or no resource of the type leaves it off (flag `0x2`).
            track_type::ESSENCE_SET => (pay != 0 && pay + essence_set_payload::SIZE <= afnc.len()).then(|| {
                let n = (read_i32(afnc, pay + essence_set_payload::KEY_COUNT).max(0) as usize).min(MAXIMUM_TRACK_ENTRIES);
                let kp = read_u32(afnc, pay + essence_set_payload::KEYS) as usize;
                let keys = (0..n)
                    .map(|k| kp + essence_set_key::SIZE * k)
                    .take_while(|&p| kp != 0 && p + essence_set_key::SIZE <= afnc.len())
                    .map(|p| (read_i32(afnc, p), read_f32(afnc, p + essence_set_key::FROM), read_f32(afnc, p + essence_set_key::TO)))
                    .collect();
                AnimationTrack::EssenceSet(AnimationEssenceSetTrack {
                    resource_preference: read_i32(afnc, tick + track_record::RESOURCE_PREFERENCE),
                    resource_type: read_u32(afnc, pay),
                    index: read_i32(afnc, pay + essence_set_payload::INDEX),
                    mode: read_u32(afnc, pay + essence_set_payload::MODE),
                    keys,
                })
            }),
            // The ctor needs the payload; the name pointer may be null (no layer matches).
            track_type::MODEL_TEXTURE_CHANGE => (pay != 0 && pay + model_texture_change_payload::SIZE <= afnc.len()).then(|| {
                let np = read_u32(afnc, pay + model_texture_change_payload::NAME) as usize;
                AnimationTrack::ModelTextureChange(AnimationModelTextureChangeTrack {
                    resource_preference: read_i32(afnc, tick + track_record::RESOURCE_PREFERENCE),
                    slot: read_i32(afnc, pay),
                    name: if np != 0 && np < afnc.len() { read_cstr(afnc, np) } else { String::new() },
                    speed: read_f32(afnc, pay + model_texture_change_payload::SPEED),
                    looped: read_u32(afnc, pay + model_texture_change_payload::LOOPED) != 0,
                    start: read_i32(afnc, pay + model_texture_change_payload::START),
                    end: read_i32(afnc, pay + model_texture_change_payload::END),
                    random: read_u32(afnc, pay + model_texture_change_payload::RANDOM) != 0,
                })
            }),
            track_type::COORDINATE => (pay != 0 && pay + coordinate_payload::SIZE <= afnc.len()).then(|| {
                let n = (read_i32(afnc, pay).max(0) as usize).min(MAXIMUM_TRACK_ENTRIES);
                let ep = read_u32(afnc, pay + coordinate_payload::ENTRIES) as usize;
                let entries = (0..n)
                    .map(|k| ep + coordinate_entry::SIZE * k)
                    .take_while(|&p| ep != 0 && p + coordinate_entry::SIZE <= afnc.len())
                    .map(|p| {
                        let np = read_u32(afnc, p + coordinate_entry::BONE_NAME) as usize;
                        AnimationCoordinateEntry {
                            mode: read_i32(afnc, p),
                            id: read_i32(afnc, p + coordinate_entry::ID),
                            translation_only: read_u32(afnc, p + coordinate_entry::TRANSLATION_ONLY) == 1,
                            index: read_i32(afnc, p + coordinate_entry::BONE_INDEX),
                            name: if np != 0 && np < afnc.len() { read_cstr(afnc, np) } else { String::new() },
                        }
                    })
                    .collect();
                AnimationTrack::Coordinate(AnimationCoordinateTrack { entries })
            }),
            track_type::UV_SCROLL => (pay != 0 && pay + uv_scroll_payload::SIZE <= afnc.len()).then(|| {
                AnimationTrack::UvScroll(AnimationUvScrollTrack {
                    mode: read_u32(afnc, pay),
                    layer: read_i32(afnc, pay + uv_scroll_payload::LAYER),
                    interval: read_f32(afnc, pay + uv_scroll_payload::INTERVAL),
                    phase: read_f32(afnc, pay + uv_scroll_payload::PHASE),
                    uv: [read_f32(afnc, pay + uv_scroll_payload::OFFSET_U), read_f32(afnc, pay + uv_scroll_payload::OFFSET_V)],
                    end: [read_f32(afnc, pay + uv_scroll_payload::END_U), read_f32(afnc, pay + uv_scroll_payload::END_V)],
                })
            }),
            track_type::UV_SET => (pay != 0 && pay + uv_set_payload::SIZE <= afnc.len()).then(|| {
                AnimationTrack::UvSet(AnimationUvSetTrack {
                    target: read_i32(afnc, pay),
                    mode: read_u32(afnc, pay + uv_set_payload::MODE),
                    rectangle: read_vector4(afnc, pay + uv_set_payload::LEFT),
                    speed: [read_f32(afnc, pay + uv_set_payload::SPEED_U), read_f32(afnc, pay + uv_set_payload::SPEED_V)],
                    interval: read_f32(afnc, pay + uv_set_payload::INTERVAL),
                    flags: read_u32(afnc, pay + uv_set_payload::FLAGS),
                })
            }),
            track_type::PATTERN => (pay != 0 && pay + pattern_payload::SIZE <= afnc.len()).then(|| {
                let n = (read_u32(afnc, pay + pattern_payload::RECTANGLE_COUNT) as usize).min(MAXIMUM_TRACK_ENTRIES);
                let rp = read_u32(afnc, pay + pattern_payload::RECTANGLES) as usize;
                let rectangles = (0..n)
                    .map(|k| rp + pattern_rectangle::SIZE * k)
                    .take_while(|&p| rp != 0 && p + pattern_rectangle::SIZE <= afnc.len())
                    .map(|p| read_vector4(afnc, p))
                    .collect();
                AnimationTrack::Pattern(AnimationPatternTrack {
                    texture: [read_i32(afnc, pay), read_i32(afnc, pay + pattern_payload::TEXTURE_LAST)],
                    random_texture: read_u32(afnc, pay + pattern_payload::RANDOM_TEXTURE) != 0,
                    repeat: [read_i32(afnc, pay + pattern_payload::REPEAT_FIRST), read_i32(afnc, pay + pattern_payload::REPEAT_SECOND)],
                    layout: read_u32(afnc, pay + pattern_payload::LAYOUT),
                    columns: read_i32(afnc, pay + pattern_payload::COLUMNS),
                    rows: read_i32(afnc, pay + pattern_payload::ROWS),
                    frames_per_cell: read_f32(afnc, pay + pattern_payload::FRAMES_PER_CELL),
                    cells: [read_i32(afnc, pay + pattern_payload::FIRST_CELL), read_i32(afnc, pay + pattern_payload::LAST_CELL)],
                    direction: read_u32(afnc, pay + pattern_payload::DIRECTION),
                    start: read_i32(afnc, pay + pattern_payload::START),
                    looping: read_u32(afnc, pay + pattern_payload::LOOPING) != 0,
                    target_flag: read_i32(afnc, pay + pattern_payload::TARGET_FLAG),
                    rectangles,
                })
            }),
            track_type::MATERIAL => parse_animation_material(afnc, pay).map(AnimationTrack::Material),
            // `0x14f05b0`: no payload or no material resource (`101`) leaves it off (flag `0x2`).
            track_type::MATERIAL_INTERLOCKED => (pay != 0 && pay + material_interlocked_payload::SIZE <= afnc.len()).then(|| {
                let n = (read_i32(afnc, pay).max(0) as usize).min(MAXIMUM_TRACK_ENTRIES);
                let kp = read_u32(afnc, pay + material_interlocked_payload::KEYS) as usize;
                let keys = (0..n)
                    .map(|k| kp + material_interlocked_key::SIZE * k)
                    .take_while(|&p| kp != 0 && p + material_interlocked_key::SIZE <= afnc.len())
                    .map(|p| (read_u32(afnc, p), read_f32(afnc, p + material_interlocked_key::POSITION)))
                    .collect();
                AnimationTrack::MaterialInterlocked(AnimationMaterialInterlockedTrack {
                    keys,
                    mode: read_u32(afnc, pay + material_interlocked_payload::MODE),
                    operation: read_u32(afnc, pay + material_interlocked_payload::OPERATION),
                    node_id: read_i32(afnc, pay + material_interlocked_payload::NODE_ID),
                })
            }),
            // No payload or no entries: flag `0x2`, never runs.
            track_type::MOTION_SET => parse_animation_motion_set(afnc, pay).map(AnimationTrack::MotionSet),
            // `star::MomMotionSet`: the same ctor and payload as `600` (`0x132b500`).
            track_type::STAR_MOTION_SET | track_type::STAR_MOTION_SET_SECOND => parse_animation_motion_set(afnc, pay).map(|m| AnimationTrack::MotionSet(AnimationMotionSetTrack { star: true, ..m })),
            // `0x14f6a50`: no payload, or a wrap range below `1e-7`, sets flag `0x2`.
            track_type::SEND_PARAMETER => (pay != 0 && pay + send_parameter_payload::SIZE <= afnc.len()).then(|| {
                let n = (read_i32(afnc, pay + send_parameter_payload::KEY_COUNT).max(0) as usize).min(MAXIMUM_TRACK_ENTRIES);
                let kp = read_u32(afnc, pay + send_parameter_payload::KEYS) as usize;
                let keys = (0..n)
                    .map(|k| kp + send_parameter_key::SIZE * k)
                    .take_while(|&p| kp != 0 && p + send_parameter_key::SIZE <= afnc.len())
                    .map(|p| AnimationSendParameterKey { kind: read_u32(afnc, p), v: std::array::from_fn(|i| read_f32(afnc, p + send_parameter_key::VALUES + WORD_SIZE * i)), duration: read_f32(afnc, p + send_parameter_key::DURATION) })
                    .collect();
                AnimationSendParameterTrack {
                    offset_mode: read_u32(afnc, pay),
                    start: read_f32(afnc, pay + send_parameter_payload::START),
                    end: read_f32(afnc, pay + send_parameter_payload::END),
                    end_hold: read_u32(afnc, pay + send_parameter_payload::END_HOLD) != 0,
                    keys,
                    target: read_u32(afnc, pay + send_parameter_payload::TARGET),
                    target_id: read_i32(afnc, pay + send_parameter_payload::TARGET_ID),
                    mode: read_u32(afnc, pay + send_parameter_payload::MODE),
                    parameter: read_i32(afnc, pay + send_parameter_payload::PARAMETER),
                    end_mode: read_u32(afnc, pay + send_parameter_payload::END_MODE),
                    order: read_i32(afnc, pay + send_parameter_payload::ORDER),
                    time_mode: read_u32(afnc, pay + send_parameter_payload::TIME_MODE),
                    clamp: read_u32(afnc, pay + send_parameter_payload::CLAMP),
                    bounds: [read_f32(afnc, pay + send_parameter_payload::UPPER_BOUND), read_f32(afnc, pay + send_parameter_payload::LOWER_BOUND)],
                }
            })
            .filter(|t| t.clamp != SEND_PARAMETER_CLAMP_WRAP || t.bounds[0] - t.bounds[1] >= MINIMUM_WRAP_RANGE)
            .map(AnimationTrack::SendParameter),
            _ => None,
        };
        out.push(parsed.unwrap_or(AnimationTrack::Other(tt)));
        tick = read_u32(afnc, tick + track_record::NEXT) as usize;
    }
    out
}

fn read_vector4(afnc: &[u8], p: usize) -> [f32; 4] {
    std::array::from_fn(|k| read_f32(afnc, p + WORD_SIZE * k))
}

/// Payload of a matrix track.
mod matrix_payload {
    pub const CHANNEL_COUNT: usize = 4;
    pub const CHANNELS: usize = 8;
    pub const SIZE: usize = 12;
}

/// A channel of a matrix track. The points are vectors of four floats.
mod matrix_channel_record {
    pub const KIND: usize = 4;
    pub const SUB_MODE: usize = 8;
    pub const RANDOM_MODE: usize = 0x0c;
    pub const TIME_SOURCE: usize = 0x10;
    pub const UNIFORM: usize = 0x14;
    pub const START: usize = 0x18;
    pub const END: usize = 0x1c;
    pub const HOLD: usize = 0x20;
    pub const PERIOD_FIRST: usize = 0x24;
    pub const PERIOD_SECOND: usize = 0x28;
    pub const PHASE_FIRST: usize = 0x2c;
    pub const PHASE_SECOND: usize = 0x30;
    pub const A_FIRST: usize = 0x34;
    pub const A_FIRST_Y: usize = 0x38;
    pub const A_FIRST_Z: usize = 0x3c;
    pub const A_SECOND: usize = 0x44;
    pub const B_FIRST: usize = 0x54;
    pub const B_FIRST_Y: usize = 0x58;
    pub const B_FIRST_Z: usize = 0x5c;
    pub const B_SECOND: usize = 0x64;
    pub const B_FIRST_Z_END: usize = 0x60;
    pub const SIZE: usize = 0x74;
}

/// A matrix track with more channels than this is not read.
const MAXIMUM_MATRIX_CHANNELS: usize = 256;

fn parse_animation_matrix(afnc: &[u8], pay: usize) -> Option<AnimationMatrixTrack> {
    if pay == 0 || pay + matrix_payload::SIZE > afnc.len() {
        return None;
    }
    let target = read_u32(afnc, pay);
    let count = read_u32(afnc, pay + matrix_payload::CHANNEL_COUNT) as usize;
    let base = read_u32(afnc, pay + matrix_payload::CHANNELS) as usize;
    if count > MAXIMUM_MATRIX_CHANNELS || (count > 0 && (base == 0 || base.checked_add(count * matrix_channel_record::SIZE)? > afnc.len())) {
        return None;
    }
    let channels = (0..count)
        .map(|i| {
            let c = base + i * matrix_channel_record::SIZE;
            AnimationMatrixChannel {
                mode: read_u32(afnc, c),
                kind: read_u32(afnc, c + matrix_channel_record::KIND),
                sub: read_i32(afnc, c + matrix_channel_record::SUB_MODE),
                random_mode: read_u32(afnc, c + matrix_channel_record::RANDOM_MODE),
                time_source: read_u32(afnc, c + matrix_channel_record::TIME_SOURCE),
                uniform: read_u32(afnc, c + matrix_channel_record::UNIFORM) != 0,
                start: read_f32(afnc, c + matrix_channel_record::START),
                end: read_f32(afnc, c + matrix_channel_record::END),
                hold: read_u32(afnc, c + matrix_channel_record::HOLD) != 0,
                period: [read_f32(afnc, c + matrix_channel_record::PERIOD_FIRST), read_f32(afnc, c + matrix_channel_record::PERIOD_SECOND)],
                phase: [read_f32(afnc, c + matrix_channel_record::PHASE_FIRST), read_f32(afnc, c + matrix_channel_record::PHASE_SECOND)],
                a: [read_vector4(afnc, c + matrix_channel_record::A_FIRST), read_vector4(afnc, c + matrix_channel_record::A_SECOND)],
                b: [read_vector4(afnc, c + matrix_channel_record::B_FIRST), read_vector4(afnc, c + matrix_channel_record::B_SECOND)],
            }
        })
        .collect();
    Some(AnimationMatrixTrack { target, channels })
}

/// Payload of a matrix goal track, which starts with the pointer to the entries.
mod goal_payload {
    pub const ENTRY_COUNT: usize = 4;
    pub const TARGET: usize = 8;
    pub const MODE: usize = 0x0c;
    pub const LOOPS: usize = 0x10;
    pub const KEEP: usize = 0x14;
    pub const REROLL: usize = 0x18;
    pub const ENTRY_COUNT_END: usize = 8;
    pub const SIZE: usize = 0x24;
}

/// An entry of a matrix goal track, which starts with the goal.
mod goal_entry {
    pub const GOAL_Y: usize = 4;
    pub const GOAL_Z: usize = 8;
    pub const ALTERNATE: usize = 0x10;
    pub const START: usize = 0x20;
    pub const KIND: usize = 0x24;
    pub const INTERPOLATION: usize = 0x28;
    pub const DURATION_FIRST: usize = 0x2c;
    pub const DURATION_SECOND: usize = 0x30;
    pub const SPACE: usize = 0x34;
    pub const EASING: usize = 0x38;
    pub const EXPONENT: usize = 0x3c;
    pub const ALTERNATE_ACCUMULATOR: usize = 0x40;
    pub const RANDOM_GOAL: usize = 0x54;
    pub const UNIFORM_POSITION: usize = 0x58;
    pub const DURATION_END: usize = 0x34;
    pub const SIZE: usize = 0x5c;
}

/// A goal track with more entries than this is not read.
const MAXIMUM_GOAL_ENTRIES: usize = 256;

fn parse_animation_goal(afnc: &[u8], pay: usize) -> Option<AnimationGoalTrack> {
    if pay == 0 || pay + goal_payload::SIZE > afnc.len() {
        return None;
    }
    let ep = read_u32(afnc, pay) as usize;
    let count = read_u32(afnc, pay + goal_payload::ENTRY_COUNT) as usize;
    if count > MAXIMUM_GOAL_ENTRIES || (count > 0 && (ep == 0 || ep.checked_add(count * goal_entry::SIZE)? > afnc.len())) {
        return None;
    }
    let entries = (0..count)
        .map(|i| {
            let e = ep + i * goal_entry::SIZE;
            AnimationGoalEntry {
                goal: read_vector4(afnc, e),
                alternate: read_vector4(afnc, e + goal_entry::ALTERNATE),
                start: read_f32(afnc, e + goal_entry::START),
                kind: read_u32(afnc, e + goal_entry::KIND),
                interpolation: read_u32(afnc, e + goal_entry::INTERPOLATION),
                duration: [read_f32(afnc, e + goal_entry::DURATION_FIRST), read_f32(afnc, e + goal_entry::DURATION_SECOND)],
                space: read_u32(afnc, e + goal_entry::SPACE),
                easing: read_u32(afnc, e + goal_entry::EASING),
                exponent: read_f32(afnc, e + goal_entry::EXPONENT),
                alternate_accumulator: read_u32(afnc, e + goal_entry::ALTERNATE_ACCUMULATOR),
                random_goal: read_u32(afnc, e + goal_entry::RANDOM_GOAL) != 0,
                uniform_t: read_u32(afnc, e + goal_entry::UNIFORM_POSITION) != 0,
            }
        })
        .collect();
    Some(AnimationGoalTrack {
        entries,
        target: read_i32(afnc, pay + goal_payload::TARGET),
        mode: read_u32(afnc, pay + goal_payload::MODE),
        loops: read_i32(afnc, pay + goal_payload::LOOPS),
        keep: read_u32(afnc, pay + goal_payload::KEEP) != 0,
        reroll: read_u32(afnc, pay + goal_payload::REROLL) != 0,
    })
}

/// Payload of a change state track.
mod change_state_payload {
    pub const CONDITION: usize = 4;
    pub const THRESHOLD: usize = 8;
    pub const ACTIONS: usize = 0x14;
    pub const ACTION_COUNT: usize = 0x18;
    pub const SIZE: usize = 0x1c;
}

/// A change state track with more actions than this is not read.
const MAXIMUM_STATE_ACTIONS: usize = 256;

fn parse_animation_change_state(afnc: &[u8], pay: usize) -> Option<AnimationChangeStateTrack> {
    if pay == 0 || pay + change_state_payload::SIZE > afnc.len() {
        return None;
    }
    let ap = read_u32(afnc, pay + change_state_payload::ACTIONS) as usize;
    let count = read_u32(afnc, pay + change_state_payload::ACTION_COUNT) as usize;
    if count > MAXIMUM_STATE_ACTIONS || (count > 0 && (ap == 0 || ap.checked_add(count * action_record::SIZE)? > afnc.len())) {
        return None;
    }
    let actions = (0..count).map(|i| std::array::from_fn(|k| read_i32(afnc, ap + i * action_record::SIZE + WORD_SIZE * k))).collect();
    Some(AnimationChangeStateTrack {
        max_fires: read_i32(afnc, pay),
        condition: read_u32(afnc, pay + change_state_payload::CONDITION),
        threshold: read_i32(afnc, pay + change_state_payload::THRESHOLD),
        actions,
    })
}

/// [`parse_t100`] leaves out a matrix track with more channels than this.
const MAXIMUM_SIMPLE_MATRIX_CHANNELS: usize = 16;
/// An end point whose components all stay within this counts as unused, which covers the `-0.0001` sentinel.
const MINIMUM_TRANSFORM_END: f32 = 5e-4;
/// Duration in frames of a transform channel without a usable one.
const DEFAULT_TRANSFORM_DURATION: f32 = 60.0;

fn parse_t100(afnc: &[u8], pay_p: usize, out: &mut Vec<AfncTransformChannel>) {
    if pay_p == 0 || pay_p + matrix_payload::SIZE > afnc.len() {
        return;
    }
    let target_id = read_u32(afnc, pay_p);
    let count = read_u32(afnc, pay_p + matrix_payload::CHANNEL_COUNT) as usize;
    let base = read_u32(afnc, pay_p + matrix_payload::CHANNELS) as usize;
    if count == 0 || count > MAXIMUM_SIMPLE_MATRIX_CHANNELS || base == 0 {
        return;
    }
    for i in 0..count {
        let bp = base + i * matrix_channel_record::SIZE;
        if bp + matrix_channel_record::B_FIRST_Z_END > afnc.len() {
            break;
        }
        let mode = read_u32(afnc, bp);
        let channel = read_u32(afnc, bp + matrix_channel_record::KIND);
        let duration_frames = read_f32(afnc, bp + matrix_channel_record::PERIOD_FIRST);
        let fps = read_f32(afnc, bp + matrix_channel_record::PERIOD_SECOND);
        let start = [read_f32(afnc, bp + matrix_channel_record::A_FIRST), read_f32(afnc, bp + matrix_channel_record::A_FIRST_Y), read_f32(afnc, bp + matrix_channel_record::A_FIRST_Z)];
        let raw_end = [read_f32(afnc, bp + matrix_channel_record::B_FIRST), read_f32(afnc, bp + matrix_channel_record::B_FIRST_Y), read_f32(afnc, bp + matrix_channel_record::B_FIRST_Z)];
        if start.iter().all(|v| v.is_finite()) {
            let delta_or_end = std::array::from_fn(|k| {
                if raw_end[k].is_finite() {
                    raw_end[k]
                } else {
                    0.0
                }
            });
            // AcroArts authors unused `T100` endpoints as `[0, 0, 0]` or the `[-0.0001; 3]` sentinel
            // (e.g. `CHU_EF_Slide_Keep_v10.afb` Node 4's static `rot_x = 90°` and base `scale = 1`).
            let has_end = delta_or_end.iter().any(|v| v.abs() > MINIMUM_TRANSFORM_END);
            out.push(AfncTransformChannel {
                target_id,
                mode,
                channel,
                duration_frames: if duration_frames.is_finite() && duration_frames > 0.0 {
                    duration_frames
                } else {
                    DEFAULT_TRANSFORM_DURATION
                },
                fps: if fps.is_finite() && fps > 0.0 { fps } else { FRAMES_PER_SECOND },
                start,
                delta_or_end,
                has_end,
            });
        }
    }
}

/// [`parse_t106`] leaves out a goal track with more entries than this.
const MAXIMUM_SIMPLE_GOAL_ENTRIES: usize = 64;
/// [`parse_t106`] sums the goals of each entry kind; kinds past the last share it.
const GOAL_ACCUMULATOR_COUNT: usize = 4;
const LAST_GOAL_ACCUMULATOR: usize = 3;
/// Key durations in frames from this on are not used.
const KEY_DURATION_LIMIT: f32 = 60_000.0;

fn parse_t106(afnc: &[u8], pay_p: usize, out: &mut Vec<AfncTransformKey>) {
    if pay_p == 0 || pay_p + goal_payload::ENTRY_COUNT_END > afnc.len() {
        return;
    }
    let pointer = read_u32(afnc, pay_p) as usize;
    let count = read_u32(afnc, pay_p + goal_payload::ENTRY_COUNT) as usize;
    if count == 0 || count > MAXIMUM_SIMPLE_GOAL_ENTRIES || pointer == 0 {
        return;
    }
    let mut accumulated = [0.0_f32; GOAL_ACCUMULATOR_COUNT];
    for i in 0..count {
        let ep = pointer + i * goal_entry::SIZE;
        if ep + goal_entry::DURATION_END > afnc.len() {
            break;
        }
        let value = [read_f32(afnc, ep), read_f32(afnc, ep + goal_entry::GOAL_Y), read_f32(afnc, ep + goal_entry::GOAL_Z)];
        let channel = read_u32(afnc, ep + goal_entry::KIND);
        let delta = read_f32(afnc, ep + goal_entry::DURATION_FIRST);
        if value.iter().all(|v| v.is_finite()) && delta.is_finite() && (0.0..KEY_DURATION_LIMIT).contains(&delta) {
            let slot = (channel as usize).min(LAST_GOAL_ACCUMULATOR);
            accumulated[slot] += delta;
            out.push(AfncTransformKey {
                channel,
                frame: accumulated[slot],
                value,
            });
        }
    }
}

/// A crop rectangle with a coordinate beyond this (either sign) is not used.
const MAXIMUM_CROP_COORDINATE: f32 = 10.0;
/// A crop rectangle has to be wider and higher than this.
const MINIMUM_CROP_SPAN: f32 = 1e-4;

fn parse_t402(afnc: &[u8], pay_p: usize) -> Option<[f32; 4]> {
    if pay_p == 0 || pay_p + uv_set_payload::RECTANGLE_END > afnc.len() {
        return None;
    }
    let rectangle = [
        read_f32(afnc, pay_p + uv_set_payload::LEFT),
        read_f32(afnc, pay_p + uv_set_payload::TOP),
        read_f32(afnc, pay_p + uv_set_payload::RIGHT),
        read_f32(afnc, pay_p + uv_set_payload::BOTTOM),
    ];
    (rectangle.iter().all(|v| v.is_finite() && *v >= -MAXIMUM_CROP_COORDINATE && *v <= MAXIMUM_CROP_COORDINATE)
        && (rectangle[2] - rectangle[0]).abs() > MINIMUM_CROP_SPAN && (rectangle[3] - rectangle[1]).abs() > MINIMUM_CROP_SPAN).then_some(rectangle)
}

/// Bits of a colour mask, named after the channel [`apply_masked_color`] writes for them.
mod color_channel_bit {
    pub const RED: u32 = 1;
    pub const GREEN: u32 = 2;
    pub const BLUE: u32 = 4;
    pub const ALPHA: u32 = 8;
    pub const ALL: u32 = 0xf;
}

/// Colour channels this close count as equal.
const CONSTANT_COLOR_TOLERANCE: f32 = 1e-5;
/// Shorter colour segments (in frames) jump to their end colour.
const MINIMUM_COLOR_SEGMENT: f32 = 1e-4;
/// Key times (in frames) this close are merged.
const KEY_TIME_TOLERANCE: f32 = 1e-3;

#[inline]
fn apply_masked_color(base: [f32; 4], source: [f32; 4], mask: u32) -> [f32; 4] {
    [
        if (mask & color_channel_bit::RED) != 0 { source[0] } else { base[0] },
        if (mask & color_channel_bit::GREEN) != 0 { source[1] } else { base[1] },
        if (mask & color_channel_bit::BLUE) != 0 { source[2] } else { base[2] },
        if (mask & color_channel_bit::ALPHA) != 0 { source[3] } else { base[3] },
    ]
}

fn keys_constant_on_mask(keys: &[AfncColorKey], mask: u32) -> bool {
    let Some(first) = keys.first() else {
        return true;
    };
    keys.iter().skip(1).all(|k| {
        (0..4).all(|c| (mask & (1 << c)) == 0 || (k.color[c] - first.color[c]).abs() <= CONSTANT_COLOR_TOLERANCE)
    })
}

fn sample_color_keys_at_frame(keys: &[AfncColorKey], frame: f32) -> [f32; 4] {
    if keys.is_empty() {
        return [1.0; 4];
    }
    if keys.len() == 1 {
        return keys[0].color;
    }
    let mut remainder = frame.max(0.0);
    for i in 1..keys.len() {
        let segment = keys[i].frames.max(0.0);
        if remainder <= segment || i + 1 == keys.len() {
            let a = keys[i - 1].color;
            let b = keys[i].color;
            let t = if segment > MINIMUM_COLOR_SEGMENT { (remainder / segment).clamp(0.0, 1.0) } else { 1.0 };
            return [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                a[3] + (b[3] - a[3]) * t,
            ];
        }
        remainder -= segment;
    }
    keys.last().map_or([1.0; 4], |k| k.color)
}

/// Applies an AcroArts `T300` (`ActionColor`) keyframe track onto `destination` using its 4-bit RGBA
/// channel write mask (`pay_p + 0x28`: `0x7` = RGB, `0x8` = A, `0xf` = RGBA).
///
/// Later `T300` tracks overwrite only the channels selected by `mask` rather than multiplying
/// previous tracks (e.g. `stage000057` `cloudC` carries duplicate `mask=0xf` tracks with
/// `rgba=(160,160,160,255)` that must stay `160/255`, not `(160/255)^2`).
fn merge_color_track(destination: &mut Vec<AfncColorKey>, source: Vec<AfncColorKey>, mask: u32) {
    if source.is_empty() {
        return;
    }
    if destination.is_empty() {
        *destination = source
            .into_iter()
            .map(|mut k| {
                k.color = apply_masked_color([1.0; 4], k.color, mask);
                k
            })
            .collect();
        return;
    }
    if (mask & color_channel_bit::ALL) == color_channel_bit::ALL && (source.len() > 1 || destination.len() == 1 || keys_constant_on_mask(destination, color_channel_bit::ALL)) {
        *destination = source;
        return;
    }
    if source.len() == 1 || keys_constant_on_mask(&source, mask) {
        let c = source[0].color;
        for k in destination.iter_mut() {
            k.color = apply_masked_color(k.color, c, mask);
        }
        return;
    }
    if destination.len() == 1 || keys_constant_on_mask(destination, color_channel_bit::ALL) {
        let base = destination[0].color;
        *destination = source
            .into_iter()
            .map(|mut k| {
                k.color = apply_masked_color(base, k.color, mask);
                k
            })
            .collect();
        return;
    }
    if (mask & color_channel_bit::ALL) == color_channel_bit::ALL {
        *destination = source;
        return;
    }
    // Both tracks are animated on disjoint/overlapping channel subsets: merge on the union of timestamps.
    let mut times = Vec::with_capacity(destination.len() + source.len());
    let mut t = 0.0_f32;
    times.push(0.0);
    for k in destination.iter().skip(1) {
        t += k.frames.max(0.0);
        times.push(t);
    }
    t = 0.0;
    for k in source.iter().skip(1) {
        t += k.frames.max(0.0);
        times.push(t);
    }
    times.sort_by(f32::total_cmp);
    times.dedup_by(|a, b| (*a - *b).abs() <= KEY_TIME_TOLERANCE);
    let mut merged = Vec::with_capacity(times.len());
    let mut previous_t = 0.0_f32;
    for ts in times {
        let base = sample_color_keys_at_frame(destination, ts);
        let over = sample_color_keys_at_frame(&source, ts);
        merged.push(AfncColorKey {
            color: apply_masked_color(base, over, mask),
            frames: (ts - previous_t).max(0.0),
        });
        previous_t = ts;
    }
    *destination = merged;
}

/// Payload of a material track.
mod material_payload {
    pub const START: usize = 4;
    pub const LIMIT: usize = 8;
    pub const KEY_COUNT: usize = 0xc;
    pub const KEYS: usize = 0x10;
    pub const TARGET: usize = 0x14;
    pub const LOOPING: usize = 0x18;
    pub const SECONDARY_ENABLED: usize = 0x1c;
    pub const SECONDARY_ID: usize = 0x20;
    pub const SECONDARY_OPERATION: usize = 0x24;
    pub const MASK: usize = 0x28;
    pub const KEYS_END: usize = 0x14;
    pub const SIZE: usize = 0x2c;
}

/// A key of a material track, which starts with the colour.
mod material_key {
    pub const COLOR_SECOND: usize = 4;
    pub const OPERATION: usize = 8;
    pub const SOURCE: usize = 0xc;
    pub const PERIOD: usize = 0x10;
    pub const PERIOD_MAXIMUM: usize = 0x14;
    pub const EASE: usize = 0x18;
    pub const EXPONENT: usize = 0x1c;
    pub const DURATION: usize = 0x20;
    pub const DURATION_MAXIMUM: usize = 0x24;
    pub const DURATION_END: usize = 0x24;
    pub const SIZE: usize = 0x28;
}

/// `MomMaterial` payload. No payload or keys: the ctor sets flag `0x2` and the Mom never runs.
fn parse_animation_material(afnc: &[u8], pay: usize) -> Option<AnimationMaterialTrack> {
    if pay == 0 || pay + material_payload::SIZE > afnc.len() {
        return None;
    }
    let n = (read_u32(afnc, pay + material_payload::KEY_COUNT) as usize).min(MAXIMUM_TRACK_ENTRIES);
    let kp = read_u32(afnc, pay + material_payload::KEYS) as usize;
    let keys: Vec<AnimationMaterialKey> = (0..n)
        .map(|k| kp + material_key::SIZE * k)
        .take_while(|&p| kp != 0 && p + material_key::SIZE <= afnc.len())
        .map(|p| AnimationMaterialKey {
            a: read_u32(afnc, p),
            b: read_u32(afnc, p + material_key::COLOR_SECOND),
            operation: read_u32(afnc, p + material_key::OPERATION),
            source: read_u32(afnc, p + material_key::SOURCE),
            period: [read_f32(afnc, p + material_key::PERIOD), read_f32(afnc, p + material_key::PERIOD_MAXIMUM)],
            ease: read_u32(afnc, p + material_key::EASE),
            exponent: read_f32(afnc, p + material_key::EXPONENT),
            duration: [read_f32(afnc, p + material_key::DURATION), read_f32(afnc, p + material_key::DURATION_MAXIMUM)],
        })
        .collect();
    if keys.is_empty() {
        return None;
    }
    Some(AnimationMaterialTrack {
        random_start: read_u32(afnc, pay),
        start: read_f32(afnc, pay + material_payload::START),
        limit: read_f32(afnc, pay + material_payload::LIMIT),
        keys,
        target: read_u32(afnc, pay + material_payload::TARGET),
        looping: read_u32(afnc, pay + material_payload::LOOPING) != 0,
        secondary: (read_u32(afnc, pay + material_payload::SECONDARY_ENABLED) != 0).then(|| read_i32(afnc, pay + material_payload::SECONDARY_ID)),
        secondary_operation: read_u32(afnc, pay + material_payload::SECONDARY_OPERATION),
        mask: read_u32(afnc, pay + material_payload::MASK),
    })
}

/// Most keys [`parse_t300`] reads.
const MAXIMUM_SIMPLE_COLOR_KEYS: usize = 32;

fn parse_t300(afnc: &[u8], pay_p: usize) -> (Vec<AfncColorKey>, u32) {
    if pay_p == 0 || pay_p + material_payload::KEYS_END > afnc.len() {
        return (Vec::new(), color_channel_bit::ALL);
    }
    let count = (read_u32(afnc, pay_p + material_payload::KEY_COUNT) as usize).clamp(1, MAXIMUM_SIMPLE_COLOR_KEYS);
    let pointer = read_u32(afnc, pay_p + material_payload::KEYS) as usize;
    if pointer == 0 || pointer + PACKED_COLOR_SIZE > afnc.len() {
        return (Vec::new(), color_channel_bit::ALL);
    }
    // 4-bit RGBA write mask at `pay_p + 0x28` (`0x7` = RGB, `0x8` = A, `0xf` = RGBA).
    let raw_mask = if pay_p + material_payload::SIZE <= afnc.len() {
        read_u32(afnc, pay_p + material_payload::MASK) & color_channel_bit::ALL
    } else {
        color_channel_bit::ALL
    };
    let mask = if raw_mask == 0 { color_channel_bit::ALL } else { raw_mask };
    let mut keys = Vec::with_capacity(count);
    for i in 0..count {
        let o = pointer + i * material_key::SIZE;
        if o + PACKED_COLOR_SIZE > afnc.len() {
            break;
        }
        let color = unpack_rgba_u32(read_u32(afnc, o));
        let frames = if o + material_key::DURATION_END <= afnc.len() {
            let f = read_f32(afnc, o + material_key::DURATION);
            if f.is_finite() && (0.0..KEY_DURATION_LIMIT).contains(&f) { f } else { 0.0 }
        } else {
            0.0
        };
        keys.push(AfncColorKey { color, frames });
    }
    (keys, mask)
}

/// UV scroll offsets from this on (either sign) are not used.
const UV_SCROLL_LIMIT: f32 = 10.0;

fn parse_t403(afnc: &[u8], pay_p: usize) -> Option<(u32, [f32; 2], [f32; 2])> {
    if pay_p == 0 || pay_p + uv_scroll_payload::SIZE > afnc.len() {
        return None;
    }
    let layer = read_u32(afnc, pay_p + uv_scroll_payload::LAYER);
    let delta_u = read_f32(afnc, pay_p + uv_scroll_payload::OFFSET_U);
    let delta_v = read_f32(afnc, pay_p + uv_scroll_payload::OFFSET_V);
    let su = read_f32(afnc, pay_p + uv_scroll_payload::END_U);
    let sv = read_f32(afnc, pay_p + uv_scroll_payload::END_V);
    let scroll = [
        if delta_u.is_finite() && delta_u.abs() < UV_SCROLL_LIMIT { delta_u } else { 0.0 },
        if delta_v.is_finite() && delta_v.abs() < UV_SCROLL_LIMIT { delta_v } else { 0.0 },
    ];
    let scale = [
        if su.is_finite() && su.abs() > MINIMUM_UV_SCALE && su.abs() < UV_SCALE_LIMIT { su } else { 1.0 },
        if sv.is_finite() && sv.abs() > MINIMUM_UV_SCALE && sv.abs() < UV_SCALE_LIMIT { sv } else { 1.0 },
    ];
    Some((layer, scroll, scale))
}

/// Highest cell index [`parse_t401`] uses.
const LAST_FLIPBOOK_CELL: u32 = 255;
/// Most cells [`parse_t401`] plays.
const MAXIMUM_FLIPBOOK_CELLS: u32 = 64;
/// Cell times up to this are replaced by the default.
const MINIMUM_FRAMES_PER_CELL: f32 = 0.5;
const DEFAULT_FRAMES_PER_CELL: f32 = 6.0;

fn parse_t401(afnc: &[u8], pay_p: usize) -> Option<AfncFlipbook> {
    if pay_p == 0 || pay_p + pattern_payload::DIRECTION_END > afnc.len() {
        return None;
    }
    let columns = read_u32(afnc, pay_p + pattern_payload::COLUMNS).clamp(1, MAXIMUM_FLIPBOOK_COLUMNS);
    let frames_per_cell = read_f32(afnc, pay_p + pattern_payload::FRAMES_PER_CELL);
    let first_index = read_u32(afnc, pay_p + pattern_payload::FIRST_CELL).min(LAST_FLIPBOOK_CELL);
    let last_index = read_u32(afnc, pay_p + pattern_payload::LAST_CELL).max(first_index).min(LAST_FLIPBOOK_CELL);
    let frame_count = (last_index - first_index + 1).clamp(1, MAXIMUM_FLIPBOOK_CELLS);
    let rows = (last_index + 1).div_ceil(columns).clamp(1, MAXIMUM_FLIPBOOK_ROWS);
    Some(AfncFlipbook {
        columns,
        rows,
        first_index,
        frame_count,
        frames_per_cell: if frames_per_cell.is_finite() && frames_per_cell > MINIMUM_FRAMES_PER_CELL { frames_per_cell } else { DEFAULT_FRAMES_PER_CELL },
    })
}

/// Data of a particle node, which starts with the count of the colour keys.
mod emitter_data {
    pub const COLOR_KEYS: usize = 4;
    pub const SCALE_KEY_COUNT: usize = 8;
    pub const SCALE_KEYS: usize = 0x0c;
    pub const PHYSICS_COUNT: usize = 0x10;
    pub const PHYSICS: usize = 0x14;
    pub const FORCE_COUNT: usize = 0x18;
    pub const FORCES: usize = 0x1c;
    pub const DECELERATION_COUNT: usize = 0x20;
    pub const DECELERATIONS: usize = 0x24;
    pub const EMIT_SHAPE: usize = 0x30;
    pub const EXTENT_X: usize = 0x34;
    pub const EXTENT_Y: usize = 0x38;
    pub const EXTENT_Z: usize = 0x3c;
    pub const SPACE: usize = 0x44;
    pub const MAXIMUM_PARTICLES: usize = 0x54;
    pub const PREWARM: usize = 0x5c;
    pub const EMIT_INTERVAL: usize = 0x60;
    pub const TIME_RATE_RANDOM: usize = 0x64;
    pub const EMIT_COUNT: usize = 0x68;
    pub const EMIT_COUNT_SECOND: usize = 0x6c;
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
    pub const NEAR_FADE_DISTANCE: usize = 0xdc;
    pub const FAR_FADE_DISTANCE: usize = 0xe0;
    pub const SIZE_WITHOUT_ROTATION: usize = 0x90;
    pub const BILLBOARD_END: usize = 0xa4;
    pub const LOOPING_END: usize = 0xd4;
    pub const SIZE: usize = 0xe4;
}

/// A colour key of a particle, which starts with the kind.
mod emitter_color_key {
    pub const COLOR: usize = 4;
    pub const COLOR_SECOND: usize = 8;
    pub const DURATION: usize = 0x10;
    pub const SIZE: usize = 0x1c;
}

/// A scale key of a particle.
mod emitter_scale_key {
    pub const SCALE_X: usize = 4;
    pub const SCALE_Y: usize = 8;
    pub const DURATION: usize = 0x14;
    pub const SIZE: usize = 0x20;
}

/// A physics vector of a particle: two corner points, the kind and the frame range.
mod emitter_physics_record {
    pub const FIRST_Y: usize = 4;
    pub const FIRST_Z: usize = 8;
    pub const SECOND_X: usize = 0x10;
    pub const SECOND_Y: usize = 0x14;
    pub const SECOND_Z: usize = 0x18;
    pub const KIND: usize = 0x20;
    pub const START: usize = 0x24;
    pub const END: usize = 0x28;
    pub const SIZE: usize = 0x34;
}

/// A force key of a particle: two corner points and the duration.
mod emitter_force_key {
    pub const FIRST_Y: usize = 4;
    pub const FIRST_Z: usize = 8;
    pub const SECOND_X: usize = 0x10;
    pub const SECOND_Y: usize = 0x14;
    pub const SECOND_Z: usize = 0x18;
    pub const DURATION: usize = 0x20;
    pub const SIZE: usize = 0x28;
}

/// A deceleration key of a particle, which starts with the speed factor.
mod emitter_deceleration_key {
    pub const DURATION: usize = 4;
    pub const SIZE: usize = 8;
}

/// Kind of a colour key that picks one of its two colours at random.
const EMITTER_COLOR_KIND_RANDOM: u32 = 1;
/// Physics vectors of this kind or higher are left out.
const EMITTER_PHYSICS_KIND_COUNT: u32 = 3;
/// `i32` angle units of the original in one turn.
const ANGLE_UNITS_PER_TURN: f32 = 65536.0;

/// Values of a particle node without usable data.
mod default_emitter {
    pub const EXTENT: f32 = 40.0;
    pub const MAXIMUM_PARTICLES: u32 = 500;
    /// Frames.
    pub const LIFE: f32 = 180.0;
    pub const SIZE: f32 = 4.0;
    /// Far fade distance of a node without one.
    pub const FAR_DISTANCE: f32 = 1_000_000.0;
}

/// Limits the values of a particle node are held to.
mod emitter_limit {
    /// A list with more keys than this is not read.
    pub const KEYS: usize = 16;
    pub const SCALE: f32 = 200.0;
    /// Components of physics and force vectors, in both directions.
    pub const VECTOR: f32 = 1000.0;
    /// In both directions.
    pub const DECELERATION_SPEED: f32 = 100.0;
    /// Lives in frames from this on are not used.
    pub const LIFE: f32 = 60_000.0;
    pub const EXTENT: f32 = 50_000.0;
    pub const PARTICLES: u32 = 4096;
    pub const PREWARM_FRAMES: u32 = 1_000_000;
    pub const MINIMUM_EMIT_INTERVAL: f32 = 1e-3;
    pub const MINIMUM_TIME_RATE_RANDOM: f32 = -0.9;
    pub const MAXIMUM_TIME_RATE_RANDOM: f32 = 10.0;
    pub const EMIT_COUNT: i32 = 512;
    pub const SIZE: f32 = 10_000.0;
    /// Columns or rows of a flipbook.
    pub const FLIPBOOK_DIVISIONS: i32 = 32;
    pub const FLIPBOOK_FRAMES: i32 = 256;
    pub const MINIMUM_FRAME_TIME: f32 = 1e-3;
}

fn parse_particle_specification(
    afnc: &[u8],
    data_p: usize,
    is_2d_emitter: bool,
    texture_index: Option<usize>,
    wrap: (WrapMode, WrapMode),
    fallback_color: [f32; 4],
) -> AfncParticleSpecification {
    let mut specification = AfncParticleSpecification {
        texture_index,
        wrap,
        is_2d_emitter,
        emit_shape: 0,
        emit_extents: [default_emitter::EXTENT, default_emitter::EXTENT, default_emitter::EXTENT],
        space_mode: 0,
        max_particles: default_emitter::MAXIMUM_PARTICLES,
        prewarm_frames: 0.0,
        emit_interval: 1.0,
        time_rate_random: 0.0,
        emit_count_high: 1,
        emit_cull_var: 0.0,
        emit_stop_mode: 0,
        emit_stop_parameter: 0.0,
        life_frames: default_emitter::LIFE,
        width_range: [default_emitter::SIZE, default_emitter::SIZE],
        height_range: None,
        rotation_range: [0.0, 0.0],
        rotation_velocity_range: [0.0, 0.0],
        billboard_mode: 1,
        flipbook: None,
        min_distance: 0.0,
        max_distance: default_emitter::FAR_DISTANCE,
        color_keys: vec![AfncColorKey { color: fallback_color, frames: 0.0 }],
        color_keys_alternate: vec![fallback_color],
        scale_keys: Vec::new(),
        physics_vectors: Vec::new(),
        force_keys: Vec::new(),
        deceleration_keys: Vec::new(),
        basic: if is_2d_emitter {
            None
        } else {
            super::particle::BasicParticleParameters::bake(afnc, data_p, 0).map(Box::new)
        },
        sgl2d: if is_2d_emitter { super::particle2d::Sgl2DParameters::parse(afnc, data_p).map(Box::new) } else { None },
        sgl3d: None,
    };
    if data_p == 0 || data_p + emitter_data::SIZE_WITHOUT_ROTATION > afnc.len() {
        return specification;
    }

    let finite_or = |o: usize, fallback: f32| -> f32 {
        if o + WORD_SIZE <= afnc.len() {
            let f = read_f32(afnc, o);
            if f.is_finite() { f } else { fallback }
        } else {
            fallback
        }
    };

    // Color keyframe array (`+00 count, +04 pointer`, stride `0x1c`).
    let c_count = read_u32(afnc, data_p) as usize;
    let c_pointer = read_u32(afnc, data_p + emitter_data::COLOR_KEYS) as usize;
    if c_count > 0 && c_count <= emitter_limit::KEYS && c_pointer != 0 && c_pointer + c_count * emitter_color_key::SIZE <= afnc.len() {
        let mut keys = Vec::with_capacity(c_count);
        let mut alternate = Vec::with_capacity(c_count);
        for i in 0..c_count {
            let o = c_pointer + i * emitter_color_key::SIZE;
            let color = unpack_rgba_u32(read_u32(afnc, o + emitter_color_key::COLOR));
            let random_pick = read_u32(afnc, o) == EMITTER_COLOR_KIND_RANDOM;
            alternate.push(if random_pick { unpack_rgba_u32(read_u32(afnc, o + emitter_color_key::COLOR_SECOND)) } else { color });
            let fr = finite_or(o + emitter_color_key::DURATION, 0.0).max(0.0);
            keys.push(AfncColorKey { color, frames: fr });
        }
        specification.color_keys = keys;
        specification.color_keys_alternate = alternate;
    }

    // Scale keyframes (`+08 count, +0c pointer`, stride `0x20`: `+04 scale_x, +08 scale_y, +14 dur`).
    let s_count = read_u32(afnc, data_p + emitter_data::SCALE_KEY_COUNT) as usize;
    let s_pointer = read_u32(afnc, data_p + emitter_data::SCALE_KEYS) as usize;
    if s_count > 0 && s_count <= emitter_limit::KEYS && s_pointer != 0 && s_pointer + s_count * emitter_scale_key::SIZE <= afnc.len() {
        let mut scale_keys = Vec::with_capacity(s_count);
        for i in 0..s_count {
            let o = s_pointer + i * emitter_scale_key::SIZE;
            let sx = finite_or(o + emitter_scale_key::SCALE_X, 1.0).clamp(0.0, emitter_limit::SCALE);
            let sy = finite_or(o + emitter_scale_key::SCALE_Y, 1.0).clamp(0.0, emitter_limit::SCALE);
            let duration = finite_or(o + emitter_scale_key::DURATION, 0.0).max(0.0);
            scale_keys.push(AfncParticleScaleKey {
                scale: [sx, sy],
                duration_frames: duration,
            });
        }
        specification.scale_keys = scale_keys;
    }

    // Life (`+7c`) needed early for unbounded physics end frames (`end < 0 => life`).
    let life = finite_or(data_p + emitter_data::LIFE, default_emitter::LIFE);
    if (1.0..emitter_limit::LIFE).contains(&life) {
        specification.life_frames = life;
    }

    // Physics vectors (`+10 count, +14 pointer`, stride `0x34`: `vecA +00, vecB +10, type +20, start +24, end +28`).
    let p_count = read_u32(afnc, data_p + emitter_data::PHYSICS_COUNT) as usize;
    let p_pointer = read_u32(afnc, data_p + emitter_data::PHYSICS) as usize;
    if p_count > 0 && p_count <= emitter_limit::KEYS && p_pointer != 0 && p_pointer + p_count * emitter_physics_record::SIZE <= afnc.len() {
        for i in 0..p_count {
            let o = p_pointer + i * emitter_physics_record::SIZE;
            let ty = read_u32(afnc, o + emitter_physics_record::KIND);
            if ty >= EMITTER_PHYSICS_KIND_COUNT {
                continue;
            }
            let a = [
                finite_or(o, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_physics_record::FIRST_Y, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_physics_record::FIRST_Z, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
            ];
            let b = [
                finite_or(o + emitter_physics_record::SECOND_X, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_physics_record::SECOND_Y, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_physics_record::SECOND_Z, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
            ];
            let start = finite_or(o + emitter_physics_record::START, 0.0).max(0.0);
            let raw_end = finite_or(o + emitter_physics_record::END, -1.0);
            let end = if raw_end < 0.0 { specification.life_frames } else { raw_end.max(start) };
            specification.physics_vectors.push(AfncParticlePhysics {
                kind: ty as u8,
                start_frame: start,
                end_frame: end,
                min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
                max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
            });
        }
    }

    // Force timeline (`+18 count, +1c pointer`, stride `0x28`: `vecA +00, vecB +10, duration +20`).
    let f_count = read_u32(afnc, data_p + emitter_data::FORCE_COUNT) as usize;
    let f_pointer = read_u32(afnc, data_p + emitter_data::FORCES) as usize;
    if f_count > 0 && f_count <= emitter_limit::KEYS && f_pointer != 0 && f_pointer + f_count * emitter_force_key::SIZE <= afnc.len() {
        for i in 0..f_count {
            let o = f_pointer + i * emitter_force_key::SIZE;
            let a = [
                finite_or(o, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_force_key::FIRST_Y, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_force_key::FIRST_Z, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
            ];
            let b = [
                finite_or(o + emitter_force_key::SECOND_X, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_force_key::SECOND_Y, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
                finite_or(o + emitter_force_key::SECOND_Z, 0.0).clamp(-emitter_limit::VECTOR, emitter_limit::VECTOR),
            ];
            let duration = finite_or(o + emitter_force_key::DURATION, 0.0).max(0.0);
            specification.force_keys.push(AfncParticleForceKey {
                min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
                max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
                duration_frames: duration,
            });
        }
    }

    // Decel / speed multiplier timeline (`+20 count, +24 pointer`, stride `0x08`: `speed +00, duration +04`).
    let d_count = read_u32(afnc, data_p + emitter_data::DECELERATION_COUNT) as usize;
    let d_pointer = read_u32(afnc, data_p + emitter_data::DECELERATIONS) as usize;
    if d_count > 0 && d_count <= emitter_limit::KEYS && d_pointer != 0 && d_pointer + d_count * emitter_deceleration_key::SIZE <= afnc.len() {
        for i in 0..d_count {
            let o = d_pointer + i * emitter_deceleration_key::SIZE;
            let speed = finite_or(o, 1.0).clamp(-emitter_limit::DECELERATION_SPEED, emitter_limit::DECELERATION_SPEED);
            let duration = finite_or(o + emitter_deceleration_key::DURATION, 0.0).max(0.0);
            specification.deceleration_keys.push((speed, duration));
        }
    }

    specification.emit_shape = read_u32(afnc, data_p + emitter_data::EMIT_SHAPE);
    specification.emit_extents = [
        finite_or(data_p + emitter_data::EXTENT_X, 0.0).clamp(0.0, emitter_limit::EXTENT),
        finite_or(data_p + emitter_data::EXTENT_Y, 0.0).clamp(0.0, emitter_limit::EXTENT),
        finite_or(data_p + emitter_data::EXTENT_Z, 0.0).clamp(0.0, emitter_limit::EXTENT),
    ];
    specification.space_mode = read_u32(afnc, data_p + emitter_data::SPACE);
    specification.max_particles = read_u32(afnc, data_p + emitter_data::MAXIMUM_PARTICLES).clamp(1, emitter_limit::PARTICLES);
    specification.prewarm_frames = (read_u32(afnc, data_p + emitter_data::PREWARM).min(emitter_limit::PREWARM_FRAMES)) as f32;
    specification.emit_interval = finite_or(data_p + emitter_data::EMIT_INTERVAL, 1.0).max(emitter_limit::MINIMUM_EMIT_INTERVAL);
    specification.time_rate_random = finite_or(data_p + emitter_data::TIME_RATE_RANDOM, 0.0).clamp(emitter_limit::MINIMUM_TIME_RATE_RANDOM, emitter_limit::MAXIMUM_TIME_RATE_RANDOM);

    // Emit count range (`+68`, `+6c`): `hi = max(a, b)`, `lo = b < 0 ? hi : min(a, b)`.
    let count_a = read_i32(afnc, data_p + emitter_data::EMIT_COUNT);
    let count_b = read_i32(afnc, data_p + emitter_data::EMIT_COUNT_SECOND);
    let high = count_a.max(count_b).clamp(1, emitter_limit::EMIT_COUNT);
    let low = if count_b < 0 { high } else { count_a.min(count_b).clamp(0, high) };
    specification.emit_count_high = high as u32;
    specification.emit_cull_var = (high - low) as f32 / high as f32;

    specification.emit_stop_mode = read_u32(afnc, data_p + emitter_data::STOP_MODE);
    specification.emit_stop_parameter = finite_or(data_p + emitter_data::STOP_PARAMETER, 0.0).max(0.0);

    // Independent width (`+80/+84`) and height (`+88/+8c`, negative => square locked to width).
    let wa = finite_or(data_p + emitter_data::WIDTH, default_emitter::SIZE).clamp(0.0, emitter_limit::SIZE);
    let wb_raw = finite_or(data_p + emitter_data::WIDTH_SECOND, -1.0);
    let wb = if wb_raw < 0.0 { wa } else { wb_raw.clamp(0.0, emitter_limit::SIZE) };
    specification.width_range = [wa.min(wb), wa.max(wb)];

    let ha = finite_or(data_p + emitter_data::HEIGHT, -1.0);
    let hb_raw = finite_or(data_p + emitter_data::HEIGHT_SECOND, -1.0);
    let hb = if hb_raw < 0.0 { ha } else { hb_raw };
    if ha.max(hb) >= 0.0 {
        let ha_c = ha.clamp(0.0, emitter_limit::SIZE);
        let hb_c = hb.clamp(0.0, emitter_limit::SIZE);
        specification.height_range = Some([ha_c.min(hb_c), ha_c.max(hb_c)]);
    } else {
        specification.height_range = None;
    }

    // Rotation & angular velocity (`+90..+9c`, i32 * TAU / 65536), billboard (`+a0`), flipbook (`+bc..+d0`), distance fade (`+dc/+e0`).
    if data_p + emitter_data::BILLBOARD_END <= afnc.len() {
        const ANGLE_TO_RADIANS: f32 = std::f32::consts::TAU / ANGLE_UNITS_PER_TURN;
        let ra = read_i32(afnc, data_p + emitter_data::ROTATION) as f32 * ANGLE_TO_RADIANS;
        let rb = read_i32(afnc, data_p + emitter_data::ROTATION_SECOND) as f32 * ANGLE_TO_RADIANS;
        specification.rotation_range = [ra.min(rb), ra.max(rb)];
        let rotation_velocity_a = read_i32(afnc, data_p + emitter_data::ANGULAR_VELOCITY) as f32 * ANGLE_TO_RADIANS;
        let rotation_velocity_b = read_i32(afnc, data_p + emitter_data::ANGULAR_VELOCITY_SECOND) as f32 * ANGLE_TO_RADIANS;
        specification.rotation_velocity_range = [rotation_velocity_a.min(rotation_velocity_b), rotation_velocity_a.max(rotation_velocity_b)];
        specification.billboard_mode = read_u32(afnc, data_p + emitter_data::BILLBOARD);
    }

    if data_p + emitter_data::LOOPING_END <= afnc.len() {
        let u_division = read_i32(afnc, data_p + emitter_data::COLUMNS).clamp(1, emitter_limit::FLIPBOOK_DIVISIONS) as u32;
        let raw_v = read_i32(afnc, data_p + emitter_data::ROWS);
        let v_division = if raw_v > 0 { raw_v.clamp(1, emitter_limit::FLIPBOOK_DIVISIONS) as u32 } else { u_division };
        let random_start = read_i32(afnc, data_p + emitter_data::RANDOM_START) > 0;
        let raw_fc = read_i32(afnc, data_p + emitter_data::FRAMES);
        let frame_count = if raw_fc > 0 { raw_fc.clamp(1, emitter_limit::FLIPBOOK_FRAMES) as u32 } else { (u_division * v_division).max(1) };
        let raw_frames_per_cell = finite_or(data_p + emitter_data::FRAME_TIME, -1.0);
        let frames_per_cell = if raw_frames_per_cell < 0.0 {
            (specification.life_frames / frame_count as f32).max(emitter_limit::MINIMUM_FRAME_TIME)
        } else {
            raw_frames_per_cell.max(emitter_limit::MINIMUM_FRAME_TIME)
        };
        let looping = read_u32(afnc, data_p + emitter_data::LOOPING) != 0;
        if u_division > 1 || v_division > 1 || frame_count > 1 {
            specification.flipbook = Some(AfncParticleFlipbook {
                u_division,
                v_division,
                random_start,
                frame_count,
                frames_per_cell,
                looping,
            });
        }
    }

    if data_p + emitter_data::SIZE <= afnc.len() {
        specification.min_distance = finite_or(data_p + emitter_data::NEAR_FADE_DISTANCE, 0.0).max(0.0);
        specification.max_distance = finite_or(data_p + emitter_data::FAR_FADE_DISTANCE, default_emitter::FAR_DISTANCE).max(0.0);
    }

    specification
}

/// Unpacks AcroArts packed `0xAABBGGRR` color into straight RGBA `[0..1]`.
/// (Verified on `nf_27001.afb` `0xff0e3d0f` = Zunda dark forest-green `R=15, G=61, B=14, A=255`.)
#[inline]
#[must_use]
pub fn unpack_rgba_u32(v: u32) -> [f32; 4] {
    [
        f32::from((v & 0xff) as u8) / 255.0,
        f32::from(((v >> 8) & 0xff) as u8) / 255.0,
        f32::from(((v >> 16) & 0xff) as u8) / 255.0,
        f32::from(((v >> 24) & 0xff) as u8) / 255.0,
    ]
}

fn find_chunk(buffer: &[u8], tag: [u8; 4]) -> Option<usize> {
    buffer.windows(TAG_SIZE).position(|w| w == tag)
}

fn read_cstr(buffer: &[u8], offset: usize) -> String {
    if offset >= buffer.len() {
        return String::new();
    }
    let end = buffer[offset..].iter().position(|&b| b == 0).map_or(buffer.len(), |i| offset + i);
    String::from_utf8_lossy(&buffer[offset..end]).into_owned()
}

#[inline]
fn read_u32(buffer: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([buffer[offset], buffer[offset + 1], buffer[offset + 2], buffer[offset + 3]])
}

#[inline]
fn read_i32(buffer: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([buffer[offset], buffer[offset + 1], buffer[offset + 2], buffer[offset + 3]])
}

#[inline]
fn read_f32(buffer: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes([buffer[offset], buffer[offset + 1], buffer[offset + 2], buffer[offset + 3]])
}

/// Helper to decide blend mode for a sprite/particle texture.
#[inline]
pub(crate) const fn particle_blend(is_dxt1: bool, force_additive: bool) -> BlendMode {
    if force_additive || is_dxt1 {
        BlendMode::Additive
    } else {
        BlendMode::Alpha
    }
}

#[cfg(test)]
mod tests {
    use super::{AfncColorKey, StageStaticSplit, merge_color_track};

    #[test]
    fn merge_color_track_overwrites_masked_channels_without_squaring() {
        // Duplicate full-RGBA tracks (e.g. `stage000057` `cloudC` `rgba=(160,160,160,255)`):
        // the second track must overwrite, never multiply into `(160/255)^2`.
        let gray = 160.0 / 255.0;
        let mut keys = Vec::new();
        merge_color_track(
            &mut keys,
            vec![AfncColorKey { color: [gray, gray, gray, 1.0], frames: 0.0 }],
            0xf,
        );
        merge_color_track(
            &mut keys,
            vec![AfncColorKey { color: [gray, gray, gray, 1.0], frames: 0.0 }],
            0xf,
        );
        assert_eq!(keys.len(), 1);
        assert!((keys[0].color[0] - gray).abs() < 1e-5);
        assert!((keys[0].color[3] - 1.0).abs() < 1e-5);

        // Partial RGB (`0x7`) followed by animated alpha (`0x8`) must preserve RGB and keep alpha curve.
        let mut mixed = Vec::new();
        merge_color_track(
            &mut mixed,
            vec![AfncColorKey { color: [0.2, 0.4, 0.8, 0.0], frames: 0.0 }],
            0x7,
        );
        assert!((mixed[0].color[3] - 1.0).abs() < 1e-5, "unmasked alpha starts at 1.0");
        merge_color_track(
            &mut mixed,
            vec![
                AfncColorKey { color: [0.0, 0.0, 0.0, 0.25], frames: 0.0 },
                AfncColorKey { color: [0.0, 0.0, 0.0, 0.75], frames: 30.0 },
            ],
            0x8,
        );
        assert_eq!(mixed.len(), 2);
        assert!((mixed[0].color[0] - 0.2).abs() < 1e-5);
        assert!((mixed[0].color[2] - 0.8).abs() < 1e-5);
        assert!((mixed[0].color[3] - 0.25).abs() < 1e-5);
        assert!((mixed[1].color[0] - 0.2).abs() < 1e-5);
        assert!((mixed[1].color[3] - 0.75).abs() < 1e-5);
    }

    #[test]
    fn draw_rank_orders_layers_then_opaque_then_translucent() {
        use crate::afnc::{AfncNode, AfncNodeKind, AnimationProgram};
        let test_node = || AfncNode {
            index: 0,
            node_type: 3,
            duration_or_tag: 0,
            flags: 0,
            blend_hint: 0,
            detach_transform: false,
            kind: AfncNodeKind::Group,
            primary_motion_id: 0,
            transform_channels: Vec::new(),
            alternate_motions: Vec::new(),
            transform_keys: Vec::new(),
            color: [1.0; 4],
            color_keys: Vec::new(),
            color_secondary: [1.0; 4],
            color_keys_secondary: Vec::new(),
            uv_scroll: [0.0; 2],
            uv_scale: [1.0; 2],
            uv1_scroll: [0.0; 2],
            uv1_scale: [1.0; 2],
            animation: AnimationProgram::default(),
            textures: 0,
            texture_lists: Vec::new(),
            texture_source: Vec::new(),
            material: None,
            children: Vec::new(),
            spawn: None,
            motion_resource: [None, None],
            draw_layer: 5,
            draw_priority: 0,
            translucent: false,
            translucent_from_flag: false,
        };
        let rank = |layer: i32, priority: i8, translucent: bool, flags: u32| {
            let mut n = test_node();
            n.draw_layer = layer;
            n.draw_priority = priority;
            n.translucent = translucent;
            n.flags = flags;
            n.draw_rank()
        };
        // Opaque: high priority first; translucent after all opaque, low priority first.
        assert!(rank(0, 5, false, 1) < rank(0, -5, false, 1));
        assert!(rank(0, -128, false, 1) < rank(0, 127, true, 0x11));
        assert!(rank(0, -5, true, 0x11) < rank(0, 5, true, 0x11));
        assert!(rank(0, 127, true, 0x11) < rank(1, 127, false, 1));
        // Layers outside 0..32 and flag-0x8 groups never draw.
        assert_eq!(rank(32, 0, false, 1), None);
        assert_eq!(rank(5, 0, false, 9), None);
        assert!(rank(5, 0, false, 0x209).is_some());

        let split = StageStaticSplit { can_split: true, is_dynamic: vec![false; 1], has_dynamic_drawables: true, dynamic_from: rank(5, 0, true, 0x11) };
        let mut n = test_node();
        n.draw_layer = 5;
        n.flags = 1;
        assert!(split.is_static_slot(&n), "opaque layer 5 draws before translucent layer 5");
        n.translucent_from_flag = true;
        assert!(!split.is_static_slot(&n), "translucent_from_flag node may flip into translucent pass at or after dynamic_from");
        n.translucent_from_flag = false;
        n.draw_layer = 6;
        assert!(!split.is_static_slot(&n), "layer 6 draws after the first dynamic node");

        // Verify `AnimationProgram::is_time_varying` catches UV/material/motion tracks.
        let mut prog = AnimationProgram::default();
        assert!(!prog.is_time_varying());
        prog.initial.push(crate::afnc::AnimationTrack::UvScroll(crate::afnc::AnimationUvScrollTrack { mode: 1, uv: [0.01, 0.0], ..Default::default() }));
        assert!(prog.is_time_varying(), "scrolling UV track must mark node time-varying");
        prog.initial.clear();
        prog.initial.push(crate::afnc::AnimationTrack::UvScroll(crate::afnc::AnimationUvScrollTrack { mode: 0, uv: [0.5, 0.0], ..Default::default() }));
        assert!(!prog.is_time_varying(), "constant set UV track is static");
        prog.initial.clear();
        prog.initial.push(crate::afnc::AnimationTrack::MotionSet(crate::afnc::AnimationMotionSetTrack::default()));
        assert!(prog.is_time_varying(), "MotionSet track must mark node time-varying");
    }

    #[test]
    #[ignore = "needs CHUNITHM data"]
    fn retail_stages_resolve_all_skinned_bone_palettes() {
        let Ok(root) = std::env::var("LUMINA_CHUSAN_DATA") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let mut skinned_batches = 0usize;
        let mut max_global_bones = 0usize;
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("afb")) {
                    let Ok(bytes) = std::fs::read(&path) else { continue };
                    let Some(scene) = super::AfncScene::parse(&bytes) else { continue };
                    for res in &scene.resources {
                        if let super::AfrcResource::Svo(svo) = res {
                            max_global_bones = max_global_bones.max(svo.bone_node_indices.len());
                            for (bi, batch) in svo.batches.iter().enumerate() {
                                if !batch.is_skinned {
                                    continue;
                                }
                                skinned_batches += 1;
                                assert!(
                                    !batch.bone_palette.is_empty(),
                                    "{}: {} batch {bi} missing bone palette",
                                    path.display(),
                                    svo.name
                                );
                                assert!(
                                    batch.bone_palette.iter().all(Option::is_some),
                                    "{}: {} batch {bi} has unresolved bone palette entry",
                                    path.display(),
                                    svo.name
                                );
                                let max_idx = batch.bone_palette.len();
                                for v in &batch.gpu_mesh.vertices {
                                    for k in 0..4 {
                                        if v.blend_weights[k] > 0.0 {
                                            assert!(
                                                usize::from(v.blend_indices[k]) < max_idx,
                                                "{}: {} batch {bi} vertex bone index {} >= palette len {max_idx}",
                                                path.display(),
                                                svo.name,
                                                v.blend_indices[k]
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(skinned_batches >= 250, "expected >= 250 skinned retail batches, got {skinned_batches}");
        assert!(max_global_bones > 255, "expected retail models with >255 bones (e.g. st_00011_starpattern), got {max_global_bones}");
    }
}
