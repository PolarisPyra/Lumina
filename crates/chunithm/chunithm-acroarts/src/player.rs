//! Generic AcroArts stage and gameplay VFX runtime player.
//!
//! Plays any parsed [`AfncScene`] — 2D sprite/flipbook stages, 3D `.svo` stages with `.uvc`
//! animations and `LightAmbient`/`LightParallel`/`LightRim` lighting, deterministic 2D/3D
//! particle emitters, and `CHU_EF_*.afb` gameplay hit/hold VFX.

#![expect(clippy::cast_precision_loss, reason = "viewport dimensions and particle indices are small")]
#![expect(clippy::many_single_char_names, reason = "standard 3D matrix and vector math")]

use std::f32::consts::TAU;
use std::sync::LazyLock;

use crate::afnc::{
    AfncColorKey, AfncFilterSpecification, AfncLightKind, AfncModelSpecification, AfncNode,
    AfncNodeKind, AfncParticleSpecification, AfncQuad3DSpecification, AfncScene, AfncSolidSpecification, AfncSprite3DSpecification,
    AfncSpriteSpecification, AfncTransformChannel, AfncTransformKey, StageStaticSplit, particle_blend,
};
use crate::locus;
use crate::animation_tracks::{self, AnimationFrame, AnimationStart};
use crate::particle;
use crate::particle2d::{self, Sgl2DFrame};
use crate::particle3d;
use crate::solid;
use crate::svo::{SvoLayerBlend, SvoModel};
use crate::uvc::UvcAnimation;
use lumina_graphics::raster::{
    BlendMode, DepthMode, Framebuffer, GpuTexture, StageLightFog, StageLightHemisphere,
    StageLightParallel, StageLightPoint, StageLightRim, StageLights, Vertex,
};

type Matrix4 = [[f32; 4]; 4];

const IDENTITY: Matrix4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// The game runs, and counts its animation tracks, at this fixed rate.
const GAME_FRAMES_PER_SECOND: f32 = 60.0;
/// [`GAME_FRAMES_PER_SECOND`] for the frame index of a time.
const GAME_FRAMES_PER_SECOND_F64: f64 = 60.0;
/// Added before rounding down, in frames, so that a time computed from a frame number gives that frame.
const FRAME_INDEX_TOLERANCE: f64 = 1.0e-4;
/// Lumina playfield units in one cabinet unit.
const PLAYFIELD_UNITS_PER_CABINET_UNIT: f32 = 16.0;
/// The judgment line lies at cabinet `Z = -65`; the scenes move by this much to put it at playfield `Z = 0`.
const JUDGMENT_LINE_CABINET_DISTANCE: f32 = 65.0;
/// Screen size the 2D scenes are authored for, in pixels.
const SCREEN_WIDTH: f32 = 1920.0;
const SCREEN_HEIGHT: f32 = 1080.0;
/// Nothing is drawn at or below this alpha.
const INVISIBLE_ALPHA: f32 = 0.005;
/// From this tint alpha on a model keeps the passes of its materials; below it everything is translucent.
const NEARLY_OPAQUE_ALPHA: f32 = 0.98;
/// The air judgment line is not drawn at or below this visibility.
const INVISIBLE_AIR_FLOAT: f32 = 0.001;
/// Packed material colour of a node without one.
const OPAQUE_WHITE: u32 = 0xffff_ffff;
const OPAQUE_ALPHA_BYTE: u32 = 0xff;
/// A post grade value this close to neutral has no effect.
const IDENTITY_GRADE_TOLERANCE: f32 = 1e-4;
/// Colour grade keys closer than this are not blended.
const SHORTEST_GRADE_SPAN_FRAMES: f32 = 1e-5;
/// Shortest track or key length, in frames, that is animated.
const SHORTEST_TRACK_FRAMES: f32 = 1e-4;
/// A first key up to this frame counts as a key at frame 0.
const FRAME_ZERO_TOLERANCE: f32 = 1e-3;
/// A counter pop this close to no change is skipped.
const IDENTITY_POP_TOLERANCE: f32 = 1e-4;
/// A scale value below this is an unset axis and counts as 1.
const UNSET_SCALE_TOLERANCE: f32 = 1e-4;
/// A billboard this small is not drawn.
const SMALLEST_BILLBOARD_HALF_SIZE: f32 = 1e-4;
/// A texture rectangle or scale this close to the full texture leaves the sprite untouched.
const IDENTITY_UV_TOLERANCE: f32 = 1e-4;
/// Texture scroll per frame that counts as standing still.
const STILL_UV_SCROLL: f32 = 1e-6;
/// Node clock step per game frame up to which the node clock itself is taken as the game time.
const SMALLEST_FRAME_STEP: f32 = 1.0e-6;
/// Up to this time the clock step of a node cannot be measured and is 1.
const SCENE_START_SECONDS: f32 = 1.0e-6;
/// Squared length of the right axis below which the view direction is parallel to the up vector.
const PARALLEL_UP_LENGTH_SQUARED: f32 = 1e-6;
/// Lower limit of a length that is divided by.
const SHORTEST_VECTOR_LENGTH: f32 = 1e-6;
/// A still sprite from this width on counts as the backdrop of the stage.
const BACKDROP_MINIMUM_WIDTH: f32 = 1200.0;
/// A background sprite from this size on is stretched over the whole screen.
const FULLSCREEN_MINIMUM_WIDTH: f32 = 1900.0;
const FULLSCREEN_MINIMUM_HEIGHT: f32 = 1000.0;
/// Lower limit of the scale of a 2D sprite.
const SMALLEST_SPRITE_SCALE: f32 = 0.05;
/// Parts of [`SortEntry::key`] (`0x15639f0`).
const SORT_KEY_PER_LAYER: i32 = 1000;
const SORT_KEY_PRIORITY_OFFSET: i32 = 128;
/// Draw layers of the frame loop (`0x154d550`).
const DRAW_LAYER_COUNT: i32 = 32;
/// IR sensors of the cabinet, and the height bars that show them.
const IR_SENSOR_COUNT: usize = 5;
/// A counter digit outside these playfield limits is hidden by its motion.
const HIDDEN_DIGIT_BELOW_Y: f32 = -500.0;
const HIDDEN_DIGIT_BEYOND_Z: f32 = 500.0;
/// Highest field colour setting; the motions of the note field count down from it.
const HIGHEST_FIELD_COLOR: u8 = 5;
/// Tag of the note field nodes that take the field motion (`0x00d85f69`).
const NOTEFIELD_DECK_TAG: i32 = 100;
/// Tag of the digit group of a counter scene, which takes the pop.
const COUNTER_DIGITS_TAG: i32 = 100;
/// Playfield `Z` range the deck is drawn in.
const DECK_Z_CLIP: (f32, f32) = (-6961.0, 241.0);
/// An untagged alpha blended quad from this width on is an under-layer of the deck.
const DECK_UNDERLAY_MINIMUM_WIDTH: f32 = 32.0;
/// Every bit of [`pass_bit`].
const ALL_PASSES: u8 = 0b111;
/// `MomMultiCoordinate` node id that means the parent.
const PARENT_COORDINATE: i32 = -4;
/// A `setMotion` walk with this tag reaches every node.
const ANY_TAG: i32 = -1;
/// Limits of the frame rate of a `T100` channel.
const LOWEST_CHANNEL_FRAME_RATE: f32 = 1.0;
const HIGHEST_CHANNEL_FRAME_RATE: f32 = 240.0;
/// `CHU_EF_Airhold_Keep_v10.afb` standard cabinet Y (`KeyBeamManager::update` `0x1954714`).
const AIR_HOLD_KEEP_CABINET_Y: f32 = 15.574;
/// Minimum and maximum height ratios clamped by `KeyBeamManager::update` (`0xb58710`).
const AIR_HOLD_MIN_HEIGHT_RATIO: f32 = 0.5;
const AIR_HOLD_MAX_HEIGHT_RATIO: f32 = 1.5;
/// Maximum 60 Hz frame index simulated for one-shot `CHU_EF_Airhold_Keep_v10.afb` transitions
/// (both fade-in and fade-out settle completely after 30 frames).
const AIR_HOLD_KEEP_MAX_FRAME: i64 = 60;
/// Spread the node, channel and axis numbers over the seed bits.
const NODE_SEED_MULTIPLIER: u32 = 0x9e37_79b9;
const CHANNEL_SEED_MULTIPLIER: u32 = 0xc2b2_ae35;
const AXIS_SEED_MULTIPLIER: u32 = 0x27d4_eb2d;
/// Mixed into the node number for the seed of a particle emitter.
const PARTICLE_SEED_MASK: u32 = 0x9e37_79b9;
/// Multipliers of [`hash_u32`].
const HASH_FIRST_MULTIPLIER: u32 = 0x7feb_352d;
const HASH_SECOND_MULTIPLIER: u32 = 0x846c_a68b;
/// Seed bits [`random01`] uses, and the largest value they hold.
const RANDOM_BITS_MASK: u32 = 0x00ff_ffff;
const LARGEST_RANDOM_BITS: f32 = 16_777_215.0;
/// Squared distance of eye and target below which the camera has no direction.
const COINCIDENT_CAMERA_DISTANCE_SQUARED: f32 = 1e-8;
/// Like [`COINCIDENT_CAMERA_DISTANCE_SQUARED`], for scenes without a `Camera` node.
const COINCIDENT_ANCHOR_DISTANCE_SQUARED: f32 = 1e-4;
/// The eye then moves this far from the target in +Z.
const COINCIDENT_EYE_OFFSET: f32 = 50.0;
/// Parameter slot of the camera roll.
const CAMERA_ROLL_PARAMETER: usize = 4;
/// Degrees to 16-bit angle units.
const DEGREES_TO_ANGLE: f32 = 182.044_45;
/// Radians to 16-bit angle units.
const RADIANS_TO_ANGLE: f32 = 10_430.378;
const ANGLE_UNITS_PER_TURN: f32 = 65_536.0;
/// Upper limit of the summed ambient light.
const MAXIMUM_AMBIENT: f32 = 2.0;
/// Scale and upper limit of a rim light.
const RIM_INTENSITY_SCALE: f32 = 0.2;
const MAXIMUM_RIM_INTENSITY: f32 = 2.0;
/// Lower limit of the distance over which a point light fades out.
const SHORTEST_POINT_LIGHT_FALLOFF: f32 = 1e-3;
/// Distance between fog start and end up to which the fog has no slope.
const SHORTEST_FOG_RANGE: f32 = 1e-3;
/// Lights of each kind that fit in [`gpui::SvoLightsGpu`].
const GPU_PARALLEL_LIGHT_LIMIT: usize = 3;
const GPU_POINT_LIGHT_LIMIT: usize = 3;
/// Place of the rim light mask in `SvoLightsGpu::parallel_masks`.
const RIM_MASK_SLOT: usize = 3;
/// Place of the fog mask in `SvoLightsGpu::point_masks`.
const FOG_MASK_SLOT: usize = 3;
/// [`solid::SolidParameters::kind`] of a ring.
const RING_SOLID_KIND: u32 = 4;
/// Vertices of the shortest trail that is drawn, one quad.
const SHORTEST_LOCUS_STRIP: usize = 4;
/// Frame of a trail that has not run yet.
const BEFORE_FIRST_FRAME: i64 = -1;
/// Trails kept between calls; one more empties the cache.
const CACHED_LOCUS_LIMIT: usize = 512;
/// Stage frames kept between calls; above it only the frames near the current one stay.
const CACHED_STAGE_FRAME_LIMIT: usize = 4096;
const KEPT_STAGE_FRAME_DISTANCE: i64 = 1024;
/// Highest mip level a model samples.
const HIGHEST_MIP_LEVEL: u32 = 4;
/// Deepest parent chain of a model that is followed.
const MAXIMUM_NODE_DEPTH: usize = 64;
/// A material effect at or below this strength is left out.
const INVISIBLE_INCANDESCENCE_SCALE: f32 = 1e-4;
const INVISIBLE_RIM_LIGHT_RATE: f32 = 1e-4;
/// Bits of [`SvoMaterial::specular_map_type`](crate::svo::SvoMaterial::specular_map_type) the shader reads.
const SPECULAR_MAP_TYPE_MASK: u8 = 3;
/// A specular colour whose channels sum to this or less gets [`SPECULAR_MAP_DEFAULT_COLOR`] when there is a specular map.
const BLACK_SPECULAR_SUM: f32 = 0.01;
const SPECULAR_MAP_DEFAULT_COLOR: [f32; 3] = [0.55, 0.55, 0.55];
/// Alpha test reference that every pixel passes.
const NO_ALPHA_TEST: f32 = -1.0;

/// Node types (class ids) that are drawn or read in their own way.
mod node_type {
    pub const ROOT: u32 = 2;
    /// Type of the eye and target anchors of scenes without a `Camera` node.
    pub const CAMERA_ANCHOR: u32 = 3;
    /// `Sgl2DPrimitive`.
    pub const SGL_2D_PRIMITIVE: u32 = 200;
    /// `SglBasicModel`.
    pub const SGL_BASIC_MODEL: u32 = 6_001_001;
    /// Always fills the screen; its class name is not known.
    pub const FULLSCREEN_SPRITE: u32 = 6_001_020;
}

/// [`AfncNode::flags`] of a trail (`0x14c8530`).
mod node_flag {
    pub const NO_DEPTH_WRITE: u32 = 0x10;
    pub const NO_DEPTH_TEST: u32 = 0x20;
    /// Limits colour writes to alpha.
    pub const ALPHA_WRITES_ONLY: u32 = 0x80;
}

/// [`AfncNode::blend_hint`]. Any other value leaves the blend mode to the texture or material.
mod blend_hint {
    pub const UNSPECIFIED: u32 = 0;
    pub const ALPHA: u32 = 3;
    pub const ADDITIVE: u32 = 4;
    pub const SUBTRACT: u32 = 5;
    pub const MULTIPLY: u32 = 6;
}

/// [`AfncTransformChannel::target_id`].
mod channel_target {
    pub const NODE: u32 = 0;
}

/// [`AfncTransformChannel::channel`] and [`AfncTransformKey::channel`].
mod channel_kind {
    pub const TRANSLATION: u32 = 0;
    /// In degrees.
    pub const ROTATION: u32 = 1;
    pub const SCALE: u32 = 2;
}

/// [`AfncTransformChannel::mode`], named like the modes of `animation_tracks`. The code here plays them without the
/// simulation state, in a simpler way.
mod channel_mode {
    /// Swings to the end value when the channel has one.
    pub const SET: u32 = 0;
    pub const LINEAR: u32 = 1;
    pub const SINE: u32 = 3;
    /// A random value per spawn; plays like [`SINE`] when the channel has an end value.
    pub const RANDOM_SET: u32 = 4;
    /// Uses the velocity in the middle of start and end.
    pub const RANDOM_VELOCITY: u32 = 5;
    /// Plays like [`SINE`].
    pub const RANDOM_SINE: u32 = 7;
}

/// `duration_or_tag` of the camera anchors.
mod camera_anchor_tag {
    pub const TARGET: i32 = 999;
    pub const EYE: i32 = 1000;
    pub const ALTERNATE_TARGET: i32 = 1001;
}

/// `duration_or_tag` of the nodes `KeyBeamManager::update` drives in `CHU_EF_Airhold_Float_v10.afb`.
mod air_float_tag {
    pub const JUDGMENT_LINE: i32 = 1000;
    pub const IR_BAR_1: i32 = 2000;
    pub const IR_BAR_2: i32 = 2001;
    pub const IR_BAR_3: i32 = 2002;
    pub const IR_BAR_4: i32 = 2003;
    pub const IR_BAR_5: i32 = 2004;
}

/// Tags of the hit effect scenes a tag filter looks at.
mod effect_tag {
    /// Holds one child per judgment.
    pub const JUDGMENT_SWITCH: i32 = 100;
    /// Filters below this pick a child of the judgment switch.
    pub const JUDGMENT_CHILDREN_END: i32 = 1000;
    /// Filters from here up to the end pick a child of the scene root.
    pub const ROOT_CHILDREN_START: i32 = 1000;
    pub const ROOT_CHILDREN_END: i32 = 2000;
}

/// Lumina's glow for a `Bloom` filter: a faint additive rectangle over the whole screen.
mod bloom {
    pub const INTENSITY_TO_LIFT: f32 = 0.08;
    pub const MAXIMUM_LIFT: f32 = 0.28;
    pub const INVISIBLE_LIFT: f32 = 1e-3;
    pub const LIFT_TO_ALPHA: f32 = 0.28;
    pub const MAXIMUM_ALPHA: f32 = 0.09;
    /// Brightness of the glow without ambient light, which adds its share.
    pub const BASE_BRIGHTNESS: f32 = 0.55;
    pub const AMBIENT_SHARE: f32 = 0.45;
}

/// Strength of the environment maps.
mod environment_map {
    /// Without a reflection light.
    pub const DEFAULT_STRENGTH: f32 = 0.35;
    pub const INTENSITY_TO_STRENGTH: f32 = 1.5;
    pub const MINIMUM_STRENGTH: f32 = 0.35;
    pub const MAXIMUM_STRENGTH: f32 = 0.9;
}

/// Clear colour made from the ambient light, in 0..255.
mod ambient_clear {
    pub const RED_SCALE: f32 = 32.0;
    pub const MINIMUM_RED: f32 = 8.0;
    pub const MAXIMUM_RED: f32 = 48.0;
    pub const GREEN_SCALE: f32 = 32.0;
    pub const MINIMUM_GREEN: f32 = 10.0;
    pub const MAXIMUM_GREEN: f32 = 52.0;
    pub const BLUE_SCALE: f32 = 36.0;
    pub const MINIMUM_BLUE: f32 = 14.0;
    pub const MAXIMUM_BLUE: f32 = 64.0;
}

/// Light on the note field scene.
mod notefield_light {
    pub const AMBIENT: [f32; 3] = [0.68, 0.68, 0.70];
    /// Toward the light, before normalizing.
    pub const DIRECTION: [f32; 3] = [0.0, 0.85, 0.52];
    pub const COLOR: [f32; 3] = [0.55, 0.55, 0.55];
}

/// Light on the note models.
mod note_light {
    pub const AMBIENT: [f32; 3] = [0.82, 0.82, 0.82];
    /// Toward the light, before normalizing.
    pub const DIRECTION: [f32; 3] = [0.0, 0.85, 0.52];
    pub const COLOR: [f32; 3] = [0.30, 0.30, 0.30];
}

/// Light on a stage without lights of its own.
mod fallback_light {
    pub const AMBIENT: [f32; 3] = [0.62, 0.62, 0.65];
    /// Toward the light, before normalizing.
    pub const DIRECTION: [f32; 3] = [0.25, 0.80, 0.55];
    pub const COLOR: [f32; 3] = [0.48, 0.48, 0.48];
    /// For a stage that has lights but no ambient or hemisphere one.
    pub const AMBIENT_BESIDE_OTHER_LIGHTS: [f32; 3] = [0.45, 0.45, 0.48];
}

/// Length and fade-out of a hit effect that plays once.
mod one_shot {
    /// An effect stays at least this long.
    pub const MINIMUM_SECONDS: f32 = 0.26;
    /// A last colour key at or below this alpha means the scene fades out by itself.
    pub const FADED_OUT_ALPHA: f32 = 0.08;
    /// Limits of the length of the fallback fade.
    pub const SHORTEST_FALLBACK_SECONDS: f32 = 0.18;
    pub const LONGEST_FALLBACK_SECONDS: f32 = 0.26;
    /// Start and length of the fade-out, as parts of the fallback length.
    pub const FADE_START: f32 = 0.45;
    pub const FADE_LENGTH: f32 = 0.55;
}

/// 2D sprites inside a hit effect scene, drawn as billboards.
mod effect_sprite {
    /// Half size in playfield units per authored unit.
    pub const HALF_SIZE_SCALE: f32 = 0.025;
    pub const MINIMUM_HALF_SIZE: f32 = 1.0;
    pub const MAXIMUM_HALF_SIZE: f32 = 14.0;
}

/// Bits of [`SvoModel::pass_mask`].
mod pass_bit {
    pub const OPAQUE: u32 = 0;
    pub const ALPHA: u32 = 1;
    pub const ADDITIVE: u32 = 2;
}

/// Indices of [`SvoMaterial::layer_files`](crate::svo::SvoMaterial::layer_files).
mod texture_layer {
    pub const BASE: usize = 0;
    pub const SECOND_BASE: usize = 1;
    pub const ENVIRONMENT: usize = 2;
    pub const SPECULAR: usize = 3;
    pub const INCANDESCENCE: usize = 4;
    pub const NORMAL: usize = 5;
}

/// `SvoDraw::lighting_model` as in `svo.wgsl`.
mod gpu_lighting_model {
    pub const CONSTANT: u8 = 0;
    pub const LAMBERT: u8 = 1;
    pub const PHONG: u8 = 2;
    pub const HALF_LAMBERT: u8 = 3;
    pub const TWO_SIDED: u8 = 4;
}

/// Indices of `SvoLightsGpu::counts`.
mod gpu_count_slot {
    pub const PARALLEL: usize = 0;
    pub const POINT: usize = 1;
    pub const FOG_MODE: usize = 2;
    pub const HEMISPHERE_MASK: usize = 3;
}

/// TeaGFX fog modes, as in `svo.wgsl`.
mod fog_mode {
    pub const LINEAR: u32 = 1;
    pub const DREAMCAST: u32 = 2;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SvoPass {
    Opaque,
    TranslucentAlpha,
    TranslucentAdditive,
}

struct EvaluatedNode {
    node_index: usize,
    /// Drawn in the translucent pass this frame (`0x12a3e60`).
    translucent: bool,
    world: Matrix4,
    color: [f32; 4],
    color_secondary: [f32; 4],
    uv_crop: Option<[f32; 4]>,
    light_group: u32,
    light_mask: u32,
    local_time: f32,
    /// Node frames the node clock advances per game frame, from the Mom simulator.
    step: Option<f32>,
    /// Texture resources the Mom simulator left on the node; `None` for stateless nodes.
    uv: Option<animation_tracks::AnimationUv>,
    /// `MomModelTexChange` swaps on the node's model.
    texture_swaps: Vec<animation_tracks::TextureSwap>,
    /// Final resolved `0xAABBGGRR` material colour when evaluated under the Mom simulator.
    material_u32: Option<u32>,
}

#[derive(Clone, Copy)]
struct StagePostGrade {
    tint: [f32; 3],
    saturation: f32,
    brightness: f32,
    contrast: f32,
    gamma: f32,
    power: f32,
    bloom_lift: f32,
    environment_strength: f32,
}

impl Default for StagePostGrade {
    fn default() -> Self {
        Self {
            tint: [1.0, 1.0, 1.0],
            saturation: 1.0,
            brightness: 0.0,
            contrast: 1.0,
            gamma: 1.0,
            power: 1.0,
            bloom_lift: 0.0,
            environment_strength: environment_map::DEFAULT_STRENGTH,
        }
    }
}

impl StagePostGrade {
    #[inline]
    fn is_identity(self) -> bool {
        (self.tint[0] - 1.0).abs() <= IDENTITY_GRADE_TOLERANCE
            && (self.tint[1] - 1.0).abs() <= IDENTITY_GRADE_TOLERANCE
            && (self.tint[2] - 1.0).abs() <= IDENTITY_GRADE_TOLERANCE
            && (self.saturation - 1.0).abs() <= IDENTITY_GRADE_TOLERANCE
            && self.brightness.abs() <= IDENTITY_GRADE_TOLERANCE
            && (self.contrast - 1.0).abs() <= IDENTITY_GRADE_TOLERANCE
            && (self.gamma - 1.0).abs() <= IDENTITY_GRADE_TOLERANCE
            && (self.power - 1.0).abs() <= IDENTITY_GRADE_TOLERANCE
            && self.bloom_lift <= IDENTITY_GRADE_TOLERANCE
    }

    fn sample_color_grade_keys(
        keys: &[crate::afnc::AfncColorGradeKey],
        looping: bool,
        frame: f32,
    ) -> crate::afnc::AfncColorGradeKey {
        if keys.len() == 1 {
            return keys[0];
        }
        let first_f = keys[0].frame;
        let last_f = keys[keys.len() - 1].frame;
        let f = if looping && last_f > first_f {
            let span = last_f - first_f;
            first_f + (frame - first_f).rem_euclid(span)
        } else {
            frame.clamp(first_f, last_f)
        };
        if f <= first_f {
            return keys[0];
        }
        if f >= last_f {
            return keys[keys.len() - 1];
        }
        let index = keys.partition_point(|k| k.frame <= f).saturating_sub(1);
        let a = keys[index];
        let b = keys[(index + 1).min(keys.len() - 1)];
        let span = b.frame - a.frame;
        if span <= SHORTEST_GRADE_SPAN_FRAMES {
            return a;
        }
        let t = ((f - a.frame) / span).clamp(0.0, 1.0);
        let lerp = |u: f32, v: f32| u + (v - u) * t;
        crate::afnc::AfncColorGradeKey {
            frame: f,
            tint: [
                lerp(a.tint[0], b.tint[0]),
                lerp(a.tint[1], b.tint[1]),
                lerp(a.tint[2], b.tint[2]),
                lerp(a.tint[3], b.tint[3]),
            ],
            saturation: lerp(a.saturation, b.saturation),
            brightness: lerp(a.brightness, b.brightness),
            contrast: lerp(a.contrast, b.contrast),
            gamma: lerp(a.gamma, b.gamma),
            power: lerp(a.power, b.power),
        }
    }

    fn from_evaluations(scene: &AfncScene, evaluations: &[EvaluatedNode]) -> Self {
        let mut g = Self::default();
        for evaluated_node in evaluations {
            match &scene.nodes[evaluated_node.node_index].kind {
                AfncNodeKind::Filter(AfncFilterSpecification::Bloom { intensity }) if *intensity > 0.0 => {
                    g.bloom_lift = g.bloom_lift.max((*intensity * bloom::INTENSITY_TO_LIFT).clamp(0.0, bloom::MAXIMUM_LIFT));
                }
                AfncNodeKind::Filter(AfncFilterSpecification::ColorGrade { looping, keys }) if !keys.is_empty() => {
                    let k = Self::sample_color_grade_keys(keys, *looping, evaluated_node.local_time * GAME_FRAMES_PER_SECOND);
                    g.tint = [g.tint[0] * k.tint[0], g.tint[1] * k.tint[1], g.tint[2] * k.tint[2]];
                    g.saturation = k.saturation;
                    g.brightness = k.brightness;
                    g.contrast = k.contrast;
                    g.gamma = k.gamma;
                    g.power = k.power;
                }
                AfncNodeKind::Light(AfncLightKind::ReflectionMap { intensity } | AfncLightKind::SphereEnvironmentMap { intensity }) => {
                    g.environment_strength = g.environment_strength.max((*intensity * environment_map::INTENSITY_TO_STRENGTH).clamp(environment_map::MINIMUM_STRENGTH, environment_map::MAXIMUM_STRENGTH));
                }
                _ => {}
            }
        }
        g
    }
}

fn is_2d_backdrop(node: &AfncNode, specification: AfncSpriteSpecification) -> bool {
    if node.node_type == node_type::FULLSCREEN_SPRITE {
        return true;
    }
    if matches!(node.blend_hint, blend_hint::ADDITIVE..=blend_hint::MULTIPLY) {
        return false;
    }
    specification.is_fullscreen_background || (specification.width >= BACKDROP_MINIMUM_WIDTH && specification.flipbook.is_none())
}

/// One registered node in the exe's stage `SpkSpangleSortManager` (vtable `0x1a28698`).
#[derive(Clone, Copy)]
struct SortEntry {
    /// `layer * 1000 + priority + 128` (slot 3, `0x15639f0`).
    key: i32,
    /// The node's sort depth (vtable `+0x38`; the manager's `+0x14` mode is `0`).
    depth: f32,
    evaluated: usize,
}

/// The exe's in-place quicksort (`0x15640d0` on keys, `0x1563fb0` on depths): pivot `a[low]`,
/// every later entry that `before` the pivot is swapped down to the next store slot, then the
/// pivot is swapped into the last store slot. Unstable, so ties keep the exact exe order only
/// when this exact scheme runs.
fn exe_quicksort(a: &mut [SortEntry], before: fn(&SortEntry, &SortEntry) -> bool) {
    let (mut low, high) = (0_usize, a.len());
    while high > low + 1 {
        let mut store = low;
        for i in low + 1..high {
            if before(&a[i], &a[low]) {
                store += 1;
                a.swap(store, i);
            }
        }
        a.swap(low, store);
        exe_quicksort(&mut a[low..store], before);
        low = store + 1;
    }
}

/// Sort depth of a stage node (vtable `+0x38`). `Sgl2DPrimitive` (`200`, `0x1524080`):
/// `|data z + world z|`; every other class (`0x12a3860`): the squared distance from the camera
/// to the world translation.
fn stage_sort_depth(node: &AfncNode, world: &Matrix4, eye: [f32; 3]) -> f32 {
    if node.node_type == node_type::SGL_2D_PRIMITIVE
        && let AfncNodeKind::Sprite(s) = node.kind
    {
        let z = s.z + world[2][3];
        return (z * z).sqrt();
    }
    let delta_x = world[0][3] - eye[0];
    let delta_y = world[1][3] - eye[1];
    let delta_z = world[2][3] - eye[2];
    delta_y * delta_y + delta_x * delta_x + delta_z * delta_z
}

/// The evals in the exe's stage draw order. Each frame the sort manager is cleared
/// (`0x1563920`) and refilled by a pre-order walk of the node tree (`0x12a4b50`, eval order),
/// sorted by descending key, then by ascending depth within each run of equal keys
/// (`0x15639f0`). The frame loop (`0x154d550`) then draws each layer `0..32` in turn: its
/// opaque nodes front to back through the array (high priority first, `0x1562cd0`), then its
/// translucent nodes from the back (low priority first, `0x15631c0`). No depth clear runs
/// between layers.
fn stage_draw_order(scene: &AfncScene, evaluations: &[EvaluatedNode], eye: [f32; 3]) -> Vec<usize> {
    let mut entries: Vec<SortEntry> = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluated_node)| scene.nodes[evaluated_node.node_index].sort_registered())
        .map(|(i, evaluated_node)| {
            let node = &scene.nodes[evaluated_node.node_index];
            SortEntry { key: node.draw_layer * SORT_KEY_PER_LAYER + i32::from(node.draw_priority) + SORT_KEY_PRIORITY_OFFSET, depth: stage_sort_depth(node, &evaluated_node.world, eye), evaluated: i }
        })
        .collect();
    exe_quicksort(&mut entries, |a, p| a.key > p.key);
    let mut i = 0;
    while i < entries.len() {
        let mut j = i + 1;
        while j < entries.len() && entries[j].key == entries[i].key {
            j += 1;
        }
        exe_quicksort(&mut entries[i..j], |a, p| a.depth < p.depth);
        i = j;
    }
    let mut order = Vec::with_capacity(entries.len());
    for layer in 0..DRAW_LAYER_COUNT {
        let in_layer = |e: &&SortEntry| scene.nodes[evaluations[e.evaluated].node_index].draw_layer == layer;
        let translucent = |e: &SortEntry| evaluations[e.evaluated].translucent;
        order.extend(entries.iter().filter(in_layer).filter(|e| !translucent(e)).map(|e| e.evaluated));
        order.extend(entries.iter().rev().filter(in_layer).filter(|e| translucent(e)).map(|e| e.evaluated));
    }
    order
}

fn is_stage_3d(kind: &AfncNodeKind) -> bool {
    match kind {
        AfncNodeKind::Model(_)
        | AfncNodeKind::Quad3D(_)
        | AfncNodeKind::Sprite3D(_)
        | AfncNodeKind::Solid(_)
        | AfncNodeKind::LocusBelt(_)
        | AfncNodeKind::LocusFlag(_) => true,
        AfncNodeKind::Particle(p) => !p.is_2d_emitter,
        _ => false,
    }
}

/// Lumina's clear colour: the fog or a dim ambient when no 2D backdrop covers the screen.
fn paint_stage_clear(framebuffer: &mut Framebuffer, scene: &AfncScene, evaluations: &[EvaluatedNode], lights: &StageLights) {
    let has_2d_background = evaluations.iter().any(|e| {
        let node = &scene.nodes[e.node_index];
        matches!(node.kind, AfncNodeKind::Sprite(s) if is_2d_backdrop(node, s))
    });
    if has_2d_background {
        return;
    }
    let background = if let Some(fog) = lights.fog.first() {
        [
            (fog.color[0] * 255.0).clamp(0.0, 255.0) as u8,
            (fog.color[1] * 255.0).clamp(0.0, 255.0) as u8,
            (fog.color[2] * 255.0).clamp(0.0, 255.0) as u8,
            255,
        ]
    } else {
        let ambient = lights.ambient;
        [
            (ambient[0] * ambient_clear::RED_SCALE).clamp(ambient_clear::MINIMUM_RED, ambient_clear::MAXIMUM_RED) as u8,
            (ambient[1] * ambient_clear::GREEN_SCALE).clamp(ambient_clear::MINIMUM_GREEN, ambient_clear::MAXIMUM_GREEN) as u8,
            (ambient[2] * ambient_clear::BLUE_SCALE).clamp(ambient_clear::MINIMUM_BLUE, ambient_clear::MAXIMUM_BLUE) as u8,
            255,
        ]
    };
    framebuffer.fill_2d_rectangle(0, 0, framebuffer.width as i32, framebuffer.height as i32, background, BlendMode::Alpha);
}

fn paint_stage_bloom_lift(framebuffer: &mut Framebuffer, post_grade: StagePostGrade, lights: &StageLights) {
    if post_grade.bloom_lift <= bloom::INVISIBLE_LIFT {
        return;
    }
    let a = ((post_grade.bloom_lift * bloom::LIFT_TO_ALPHA).clamp(0.0, bloom::MAXIMUM_ALPHA) * 255.0) as u8;
    if a > 0 {
        let r = (post_grade.tint[0] * (bloom::BASE_BRIGHTNESS + lights.ambient[0] * bloom::AMBIENT_SHARE) * 255.0).clamp(0.0, 255.0) as u8;
        let g = (post_grade.tint[1] * (bloom::BASE_BRIGHTNESS + lights.ambient[1] * bloom::AMBIENT_SHARE) * 255.0).clamp(0.0, 255.0) as u8;
        let b = (post_grade.tint[2] * (bloom::BASE_BRIGHTNESS + lights.ambient[2] * bloom::AMBIENT_SHARE) * 255.0).clamp(0.0, 255.0) as u8;
        framebuffer.fill_2d_rectangle(0, 0, framebuffer.width as i32, framebuffer.height as i32, [r, g, b, a], BlendMode::Additive);
    }
}

/// Paints the stage nodes `keep` accepts in the exe draw order ([`stage_draw_order`]).
#[expect(clippy::too_many_arguments, reason = "one stage frame's shared state")]
fn paint_stage_ordered(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    evaluations: &[EvaluatedNode],
    camera: StageCamera,
    lights: &StageLights,
    post_grade: StagePostGrade,
    time_seconds: f32,
    motion_index: Option<usize>,
    keep: &dyn Fn(&AfncNode, usize) -> bool,
) {
    let StageCamera { eye, target, up } = camera;
    let (camera_right, camera_up) = camera_basis_up(eye, target, up);
    let order = stage_draw_order(scene, evaluations, eye);
    let mut camera_set = false;
    for ei in order {
        let evaluated_node = &evaluations[ei];
        let node = &scene.nodes[evaluated_node.node_index];
        if !keep(node, evaluated_node.node_index) {
            continue;
        }
        if !camera_set && is_stage_3d(&node.kind) {
            framebuffer.set_custom_camera(eye, target, up, scene.camera_fov, scene.camera_near, scene.camera_far);
            camera_set = true;
        }
        match &node.kind {
            AfncNodeKind::Sprite(specification) => {
                let specification = AfncSpriteSpecification { texture_index: animation_tracks::bound_texture(node, evaluated_node.uv.as_ref(), 0, specification.texture_index), ..*specification };
                paint_2d_sprite(framebuffer, scene, node, specification, evaluated_node.world, evaluated_node.color, time_seconds, evaluated_node.uv.as_ref());
            }
            AfncNodeKind::Particle(specification) if specification.is_2d_emitter => {
                paint_2d_particles(framebuffer, scene, node, specification, evaluated_node.world, evaluated_node.color, time_seconds, evaluated_node.step.unwrap_or_else(|| stage_frame_step(evaluated_node.local_time, time_seconds)), motion_index, evaluated_node.node_index);
            }
            AfncNodeKind::Quad3D(specification) => {
                let specification = &AfncQuad3DSpecification { texture_index: animation_tracks::bound_texture(node, evaluated_node.uv.as_ref(), 0, specification.texture_index), ..*specification };
                paint_3d_quad(framebuffer, scene, *specification, node.blend_hint, evaluated_node.world, evaluated_node.color, node.uv_scroll, node.uv_scale, time_seconds, specification.horizontal, None, evaluated_node.uv.as_ref());
            }
            // The model submits all its meshes at its slot; their order inside the model is
            // Lumina's (opaque, then alpha, then additive).
            AfncNodeKind::Model(specification) => {
                for pass in [SvoPass::Opaque, SvoPass::TranslucentAlpha, SvoPass::TranslucentAdditive] {
                    paint_svo_model(framebuffer, scene, node, specification, evaluated_node.world, evaluated_node.color, evaluated_node.light_group, lights, post_grade, eye, camera_right, camera_up, evaluated_node.local_time, pass, true, None, evaluated_node.uv.as_ref(), &evaluated_node.texture_swaps);
                }
            }
            AfncNodeKind::Sprite3D(specification) => {
                let specification = animation_bound_sprite3d(node, specification, evaluated_node.uv.as_ref());
                paint_sprite3d(framebuffer, scene, specification, node.blend_hint, evaluated_node.world, evaluated_node.color, camera_right, camera_up, evaluated_node.local_time, DepthMode::TestOnly, false, None, evaluated_node.uv.as_ref());
            }
            AfncNodeKind::Solid(specification) => {
                let specification = AfncSolidSpecification { texture_index: animation_tracks::bound_texture(node, evaluated_node.uv.as_ref(), 0, specification.texture_index), ..*specification };
                paint_solid(framebuffer, scene, node, &specification, evaluated_node.world, evaluated_node.color, evaluated_node.uv.as_ref());
            }
            AfncNodeKind::LocusBelt(_) | AfncNodeKind::LocusFlag(_) => paint_locus(framebuffer, scene, node, evaluated_node, motion_index, time_seconds, eye),
            AfncNodeKind::Particle(specification) => {
                paint_3d_particles(
                    framebuffer,
                    scene,
                    node,
                    specification,
                    evaluated_node.world,
                    evaluated_node.color,
                    eye,
                    camera_right,
                    camera_up,
                    evaluated_node.local_time,
                    evaluated_node.step.unwrap_or_else(|| stage_frame_step(evaluated_node.local_time, time_seconds)),
                    Some(&|k| stage_particle_world_at(scene, motion_index, evaluated_node.node_index, k, evaluated_node.world)),
                    true,
                    motion_index,
                    evaluated_node.node_index,
                    Some(&|k| stage_camera_at(scene, motion_index, k)),
                );
            }
            _ => {}
        }
    }
    if camera_set {
        framebuffer.restore_playfield_camera();
    }
}

/// Renders an entire AcroArts stage (`st_*.afb`) at `time_seconds` into `framebuffer`, every node in the
/// exe's draw order ([`stage_draw_order`]): 2D sprites without depth, 3D geometry against one
/// depth buffer shared by all layers.
pub fn paint_stage_scene(framebuffer: &mut Framebuffer, scene: &AfncScene, time_seconds: f32, motion_index: Option<usize>) {
    if scene.nodes.is_empty() {
        return;
    }
    let (evaluations, _, camera) = collect_stage_evaluations(scene, IDENTITY, [1.0; 3], time_seconds, stage_animation_start(motion_index), stage_frame_index(time_seconds), true);
    let lights = build_stage_lights(scene, &evaluations);
    let post_grade = StagePostGrade::from_evaluations(scene, &evaluations);
    paint_stage_clear(framebuffer, scene, &evaluations, &lights);
    paint_stage_ordered(framebuffer, scene, &evaluations, camera, &lights, post_grade, time_seconds, motion_index, &|_, _| true);
    paint_stage_bloom_lift(framebuffer, post_grade, &lights);
}

/// Renders the cacheable start of an AcroArts stage's draw order: the static nodes whose draw
/// rank comes before every dynamic node's ([`StageStaticSplit::dynamic_from`]). Paired with
/// [`paint_stage_scene_dynamic`], which draws the rest every frame on the same depth buffer.
pub fn paint_stage_scene_static(framebuffer: &mut Framebuffer, scene: &AfncScene, split: &StageStaticSplit, motion_index: Option<usize>) {
    if scene.nodes.is_empty() {
        return;
    }
    let time_seconds = 0.0_f32;
    let (evaluations, _, camera) = collect_stage_evaluations(scene, IDENTITY, [1.0; 3], time_seconds, stage_animation_start(motion_index), 0, true);
    let lights = build_stage_lights(scene, &evaluations);
    let post_grade = StagePostGrade::from_evaluations(scene, &evaluations);
    paint_stage_clear(framebuffer, scene, &evaluations, &lights);
    let keep = |node: &AfncNode, index: usize| !split.is_dynamic[index] && split.is_static_slot(node);
    paint_stage_ordered(framebuffer, scene, &evaluations, camera, &lights, post_grade, time_seconds, motion_index, &keep);
    if split.dynamic_from.is_none() {
        paint_stage_bloom_lift(framebuffer, post_grade, &lights);
    }
}

/// Renders the per-frame rest of an AcroArts stage's draw order (every node from the first
/// dynamic draw rank on) over the cached static start at the full target frame rate.
pub fn paint_stage_scene_dynamic(framebuffer: &mut Framebuffer, scene: &AfncScene, split: &StageStaticSplit, time_seconds: f32, motion_index: Option<usize>) {
    if scene.nodes.is_empty() || split.dynamic_from.is_none() {
        return;
    }
    let (evaluations, _, camera) = collect_stage_evaluations(scene, IDENTITY, [1.0; 3], time_seconds, stage_animation_start(motion_index), stage_frame_index(time_seconds), true);
    let lights = build_stage_lights(scene, &evaluations);
    let post_grade = StagePostGrade::from_evaluations(scene, &evaluations);
    let keep = |node: &AfncNode, _: usize| !split.is_static_slot(node);
    paint_stage_ordered(framebuffer, scene, &evaluations, camera, &lights, post_grade, time_seconds, motion_index, &keep);
    paint_stage_bloom_lift(framebuffer, post_grade, &lights);
}

/// Exact `chusanApp.exe:0x1954670` IR sensor height lookup table (11 rows × `(max_height, flags[5])`)
/// driving `CHU_EF_Airhold_Float_v10.afb` tags `2000..=2004` (`KeyBeamManager::update` `0x00b59ba1`).
pub const IR_HEIGHT_TABLE: [(i32, [u8; IR_SENSOR_COUNT]); 11] = [
    (50, [0, 0, 0, 0, 0]),
    (70, [1, 0, 0, 0, 0]),
    (90, [1, 1, 0, 0, 0]),
    (110, [0, 1, 0, 0, 0]),
    (130, [0, 1, 1, 0, 0]),
    (150, [0, 0, 1, 0, 0]),
    (170, [0, 0, 1, 1, 0]),
    (190, [0, 0, 0, 1, 0]),
    (210, [0, 0, 0, 1, 1]),
    (230, [0, 0, 0, 0, 1]),
    (i32::MAX, [0, 0, 0, 0, 0]),
];

/// Evaluates `chusanApp.exe:0x00b59ba1` (`0x1954670`) to determine which of the 5 IR sensor
/// height bars (`tags 2000..=2004`) should play motion `1` (lit) for `height_mm`.
#[must_use]
pub fn ir_sensor_bar_flags(height_mm: i32) -> [bool; IR_SENSOR_COUNT] {
    for &(max_height, flags) in &IR_HEIGHT_TABLE {
        if height_mm <= max_height {
            return flags.map(|f| f != 0);
        }
    }
    [false; IR_SENSOR_COUNT]
}

/// Renders `CHU_EF_Airhold_Keep_v10.afb` (`KeyBeamManager::update` `chusanApp.exe:0x00b59c36..0x00b59e0a`).
///
/// Places `tag = 1000` at cabinet `(0, height_ratio * 15.574, -65)` (playfield `Z = 0`), switches
/// motion `1` (30f fade-in) while `active` and motion `0` (30f fade-out) once released, and runs
/// the Mom simulator so `node[2]`'s `MomMaterialInterlocked(mode=3 WORLD_Y)` tints `node[3]`
/// emerald-cyan at `y >= 15.565` or warning red-orange at `y <= 15.564`.
pub fn paint_air_hold_keep_scene(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    active: bool,
    height_ratio: f32,
    elapsed_seconds: f32,
) {
    if scene.nodes.is_empty() || (!active && elapsed_seconds >= scene.duration_seconds) {
        return;
    }
    let y_cab = height_ratio.clamp(AIR_HOLD_MIN_HEIGHT_RATIO, AIR_HOLD_MAX_HEIGHT_RATIO) * AIR_HOLD_KEEP_CABINET_Y;
    let root_world = matrix4_multiply(
        matrix4_translate(0.0, y_cab * PLAYFIELD_UNITS_PER_CABINET_UNIT, 0.0),
        matrix4_scale(PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT),
    );
    let clamped_elapsed = elapsed_seconds.max(0.0);
    let frame = ((clamped_elapsed * GAME_FRAMES_PER_SECOND).floor() as i64).clamp(0, AIR_HOLD_KEEP_MAX_FRAME);
    let sim_time = frame as f32 / GAME_FRAMES_PER_SECOND;
    let start = AnimationStart::Tag {
        tag: air_float_tag::JUDGMENT_LINE,
        motion: i32::from(active),
    };
    let animation_frame = animation_tracks::frame_at(scene, start, frame);
    let (eye, target) = framebuffer.active_camera_eye_target();
    let (camera_right, camera_up) = camera_basis(eye, target);
    let view = AnimationView { frame: &animation_frame, eye: Some(eye), root: root_world, previous: None };
    let mut evaluations = Vec::with_capacity(scene.nodes.len());
    collect_evaluated_nodes_with_animations(
        scene,
        scene.root_index,
        root_world,
        [PLAYFIELD_UNITS_PER_CABINET_UNIT; 3],
        [1.0; 4],
        [1.0; 4],
        u32::MAX,
        u32::MAX,
        sim_time,
        true,
        None,
        None,
        None,
        None,
        0,
        Some(view),
        &mut evaluations,
    );
    for evaluated_node in &evaluations {
        let node = &scene.nodes[evaluated_node.node_index];
        if let AfncNodeKind::Sprite3D(specification) = node.kind
            && evaluated_node.color[3] > INVISIBLE_ALPHA
        {
            paint_sprite3d(
                framebuffer,
                scene,
                specification,
                node.blend_hint,
                evaluated_node.world,
                evaluated_node.color,
                camera_right,
                camera_up,
                evaluated_node.local_time,
                DepthMode::None,
                false,
                None,
                evaluated_node.uv.as_ref(),
            );
        }
    }
}

pub fn paint_air_float_scene(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    visibility: f32,
    active: bool,
    ir_height_mm: Option<i32>,
    animation_time: f32,
) {
    if scene.nodes.is_empty() || visibility <= INVISIBLE_AIR_FLOAT {
        return;
    }
    let clamped_visibility = visibility.clamp(0.0, 1.0);
    let root_world = matrix4_multiply(
        matrix4_translate(0.0, 0.0, JUDGMENT_LINE_CABINET_DISTANCE * PLAYFIELD_UNITS_PER_CABINET_UNIT),
        matrix4_scale(PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT),
    );
    // `KeyBeamManager::update` (`chusanApp.exe:0x00b59b98..0x00b59de4`):
    // - `tag = 1000` (`0x3e8`): motion `1` while AirHold/AirSlide active, `0` when inactive.
    // - `tags = 2000..=2004` (`0x7d0..=0x7d4`): 5 IR sensor height bars driven by `0x1954670`.
    let ir_flags = ir_height_mm.map_or([false; IR_SENSOR_COUNT], ir_sensor_bar_flags);
    let tag_motions = [
        (air_float_tag::JUDGMENT_LINE, usize::from(active)),
        (air_float_tag::IR_BAR_1, usize::from(ir_flags[0])),
        (air_float_tag::IR_BAR_2, usize::from(ir_flags[1])),
        (air_float_tag::IR_BAR_3, usize::from(ir_flags[2])),
        (air_float_tag::IR_BAR_4, usize::from(ir_flags[3])),
        (air_float_tag::IR_BAR_5, usize::from(ir_flags[4])),
    ];
    let mut evaluations = Vec::with_capacity(scene.nodes.len());
    collect_evaluated_nodes_with_animations(
        scene,
        scene.root_index,
        root_world,
        [PLAYFIELD_UNITS_PER_CABINET_UNIT; 3],
        [1.0, 1.0, 1.0, clamped_visibility],
        [1.0, 1.0, 1.0, clamped_visibility],
        u32::MAX,
        u32::MAX,
        animation_time,
        true,
        None,
        None,
        Some(&tag_motions),
        None,
        0,
        None,
        &mut evaluations,
    );

    let (eye, target) = framebuffer.active_camera_eye_target();
    let (camera_right, camera_up) = camera_basis(eye, target);

    for evaluated_node in &evaluations {
        let node = &scene.nodes[evaluated_node.node_index];
        let tag = node.duration_or_tag;
        match node.kind {
            AfncNodeKind::Sprite3D(specification) if tag == air_float_tag::JUDGMENT_LINE && evaluated_node.color[3] > INVISIBLE_ALPHA => {
                paint_sprite3d(
                    framebuffer,
                    scene,
                    specification,
                    node.blend_hint,
                    evaluated_node.world,
                    evaluated_node.color,
                    camera_right,
                    camera_up,
                    evaluated_node.local_time,
                    DepthMode::None,
                    false,
                    None,
                    evaluated_node.uv.as_ref(),
                );
            }
            AfncNodeKind::Sprite(specification)
                if (air_float_tag::IR_BAR_1..=air_float_tag::IR_BAR_5).contains(&tag)
                    && ir_flags[(tag - air_float_tag::IR_BAR_1) as usize]
                    && evaluated_node.color[3] > INVISIBLE_ALPHA =>
            {
                // `tags 2000..=2004` are 2D screen-space `1920x1080` IR sensor height bars
                // (`CHU_EF_Airline_00_v10.dds`); pass identity transform so `root_world`'s
                // 3D `16x` playfield scale does not distort 2D pixel coordinates.
                paint_2d_sprite(framebuffer, scene, node, specification, matrix4_scale(1.0, 1.0, 1.0), evaluated_node.color, evaluated_node.local_time, evaluated_node.uv.as_ref());
            }
            _ => {}
        }
    }
}

/// Evaluates and draws a native CHUNITHM playfield counter scene (`chu_count_combo.afb`,
/// `chu_count_score.afb`, `chu_count_border.afb`, `chu_count_chain.afb`).
///
/// `tag_motions` maps each node `duration_or_tag` (`100`, `101..=109`, `201..=209`, `301..=305`,
/// `900`) to its exact `chusanApp.exe` motion ID. `pop_tag100` optionally applies the
/// `chu_mark_number_countup_v10.uvc` `(sx, sz, tz_cab)` pop around the digit group's baseline.
pub fn paint_counter_scene(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    tag_motions: &[(i32, usize)],
    pop_tag100: Option<(f32, f32, f32)>,
    root_tint: [f32; 4],
    time_seconds: f32,
) {
    if scene.nodes.is_empty() || root_tint[3] <= INVISIBLE_ALPHA {
        return;
    }
    // `AcroCounter*::Init` places `tag=1000` at cabinet `[0, 0, -65]`, which equals playfield
    // `[0, 0, 0]` (judgment line Z=0), scaled by the standard 16 playfield units per cabinet unit.
    let root_world = matrix4_scale(PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT);
    let mut evaluations = Vec::with_capacity(scene.nodes.len());
    collect_evaluated_nodes_with_animations(
        scene,
        scene.root_index,
        root_world,
        [PLAYFIELD_UNITS_PER_CABINET_UNIT; 3],
        root_tint,
        root_tint,
        u32::MAX,
        u32::MAX,
        time_seconds,
        true,
        None,
        None,
        Some(tag_motions),
        pop_tag100,
        0,
        None,
        &mut evaluations,
    );

    let (eye, target) = framebuffer.active_camera_eye_target();
    let (camera_right, camera_up) = camera_basis(eye, target);

    for evaluated_node in &evaluations {
        let node = &scene.nodes[evaluated_node.node_index];
        if let AfncNodeKind::Sprite3D(mut specification) = node.kind {
            // Skip digits/commas moved off-camera by their hidden motion (`mot[10]` / `mot[0]`).
            if evaluated_node.world[1][3] < HIDDEN_DIGIT_BELOW_Y || evaluated_node.world[2][3] > HIDDEN_DIGIT_BEYOND_Z {
                continue;
            }
            if let Some(uv) = evaluated_node.uv_crop {
                specification.uv_crop = Some(uv);
            }
            paint_sprite3d(
                framebuffer,
                scene,
                specification,
                node.blend_hint,
                evaluated_node.world,
                evaluated_node.color,
                camera_right,
                camera_up,
                evaluated_node.local_time,
                DepthMode::None,
                false,
                None,
                evaluated_node.uv.as_ref(),
            );
        }
    }
}

pub fn paint_notefield_scene(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    time_seconds: f32,
    field_color: u8,
) {
    if scene.nodes.is_empty() {
        return;
    }

    let motion_index = usize::from(HIGHEST_FIELD_COLOR.saturating_sub(field_color.min(HIGHEST_FIELD_COLOR)));
    let root_world = matrix4_multiply(
        matrix4_translate(0.0, 0.0, JUDGMENT_LINE_CABINET_DISTANCE * PLAYFIELD_UNITS_PER_CABINET_UNIT),
        matrix4_scale(PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT),
    );
    // `0x00d85f69`: `vfn 0xcc(100, field motion, -1)`, a tag-100 setMotion walk at load.
    let start = AnimationStart::Tag { tag: NOTEFIELD_DECK_TAG, motion: i32::try_from(motion_index).unwrap_or(0) };
    let (evaluations, _, _) = collect_stage_evaluations(scene, root_world, [PLAYFIELD_UNITS_PER_CABINET_UNIT; 3], time_seconds, start, stage_frame_index(time_seconds), false);

    let (eye, target) = framebuffer.active_camera_eye_target();
    let (camera_right, camera_up) = camera_basis(eye, target);
    let notefield_lights = StageLights {
        ambient: notefield_light::AMBIENT,
        parallel: vec![StageLightParallel {
            direction_to_light: normalize(notefield_light::DIRECTION),
            color: notefield_light::COLOR,
            mask: u32::MAX,
        }],
        ..StageLights::default()
    };
    let deck_z_clip = Some(DECK_Z_CLIP);
    let is_deck_backing_quad = |node: &AfncNode| -> bool {
        match node.kind {
            AfncNodeKind::Quad3D(specification) => {
                node.duration_or_tag == NOTEFIELD_DECK_TAG || (node.blend_hint == blend_hint::ALPHA && specification.width >= DECK_UNDERLAY_MINIMUM_WIDTH)
            }
            AfncNodeKind::Sprite3D(specification) => {
                node.duration_or_tag == NOTEFIELD_DECK_TAG || (node.blend_hint == blend_hint::ALPHA && specification.width >= DECK_UNDERLAY_MINIMUM_WIDTH)
            }
            _ => false,
        }
    };

    // Draw deck backing quads/sprites first (`tag == 100` decks like `stage001002`, `002101`,
    // `005501`, `005901`, `000057`, `010201`, and `tag == -1` `bl=3` full-width under-layers at
    // `Y <= 0` like `stage000004`, `000058`, `009401`, `010601`), then `tag == 100` SVO deck
    // models (including `bl=6` Multiply overlays), all clipped to the visible lane Z slab.
    for evaluated_node in &evaluations {
        let node = &scene.nodes[evaluated_node.node_index];
        if !is_deck_backing_quad(node) {
            continue;
        }
        match node.kind {
            AfncNodeKind::Quad3D(specification) => {
                paint_3d_quad(
                    framebuffer,
                    scene,
                    specification,
                    node.blend_hint,
                    evaluated_node.world,
                    evaluated_node.color,
                    node.uv_scroll,
                    node.uv_scale,
                    time_seconds,
                    false,
                    deck_z_clip,
                    evaluated_node.uv.as_ref(),
                );
            }
            AfncNodeKind::Sprite3D(specification) => {
                paint_sprite3d(
                    framebuffer,
                    scene,
                    specification,
                    node.blend_hint,
                    evaluated_node.world,
                    evaluated_node.color,
                    camera_right,
                    camera_up,
                    time_seconds,
                    DepthMode::None,
                    true,
                    deck_z_clip,
                    evaluated_node.uv.as_ref(),
                );
            }
            _ => {}
        }
    }

    for evaluated_node in &evaluations {
        let node = &scene.nodes[evaluated_node.node_index];
        if let AfncNodeKind::Model(specification) = &node.kind
            && node.duration_or_tag == NOTEFIELD_DECK_TAG
        {
            for pass in [SvoPass::Opaque, SvoPass::TranslucentAlpha, SvoPass::TranslucentAdditive] {
                paint_svo_model(
                    framebuffer,
                    scene,
                    node,
                    specification,
                    evaluated_node.world,
                    evaluated_node.color,
                    u32::MAX,
                    &notefield_lights,
                    StagePostGrade::default(),
                    eye,
                    camera_right,
                    camera_up,
                    time_seconds,
                    pass,
                    false,
                    deck_z_clip,
                    evaluated_node.uv.as_ref(),
                    &evaluated_node.texture_swaps,
                );
            }
        }
    }

    for evaluated_node in &evaluations {
        let node = &scene.nodes[evaluated_node.node_index];
        if node.duration_or_tag == NOTEFIELD_DECK_TAG || is_deck_backing_quad(node) {
            continue;
        }
        match node.kind {
            AfncNodeKind::Model(ref specification) => {
                for pass in [SvoPass::Opaque, SvoPass::TranslucentAlpha, SvoPass::TranslucentAdditive] {
                    paint_svo_model(
                        framebuffer,
                        scene,
                        node,
                        specification,
                        evaluated_node.world,
                        evaluated_node.color,
                        u32::MAX,
                        &notefield_lights,
                        StagePostGrade::default(),
                        eye,
                        camera_right,
                        camera_up,
                        time_seconds,
                        pass,
                        false,
                        None,
                        evaluated_node.uv.as_ref(),
                        &evaluated_node.texture_swaps,
                    );
                }
            }
            AfncNodeKind::Quad3D(specification) => {
                paint_3d_quad(
                    framebuffer,
                    scene,
                    specification,
                    node.blend_hint,
                    evaluated_node.world,
                    evaluated_node.color,
                    node.uv_scroll,
                    node.uv_scale,
                    time_seconds,
                    false,
                    None,
                    evaluated_node.uv.as_ref(),
                );
            }
            AfncNodeKind::Sprite3D(specification) => {
                paint_sprite3d(
                    framebuffer,
                    scene,
                    specification,
                    node.blend_hint,
                    evaluated_node.world,
                    evaluated_node.color,
                    camera_right,
                    camera_up,
                    time_seconds,
                    DepthMode::None,
                    true,
                    None,
                    evaluated_node.uv.as_ref(),
                );
            }
            _ => {}
        }
    }
}

static DEFAULT_NOTE_LIGHTS: LazyLock<StageLights> = LazyLock::new(|| StageLights {
    ambient: note_light::AMBIENT,
    parallel: vec![StageLightParallel {
        direction_to_light: normalize(note_light::DIRECTION),
        color: note_light::COLOR,
        mask: u32::MAX,
    }],
    ..StageLights::default()
});

#[expect(clippy::too_many_arguments, reason = "3D SVO note placement parameters")]
pub fn paint_svo_model_at(
    framebuffer: &mut Framebuffer,
    svo: &SvoModel,
    uvc_uv: Option<&UvcAnimation>,
    position: [f32; 3],
    rotation_radians: [f32; 3],
    scale: [f32; 3],
    tint: [f32; 4],
    time_seconds: f32,
    z_clip: Option<(f32, f32)>,
) {
    if tint[3] <= INVISIBLE_ALPHA {
        return;
    }
    let world = matrix4_transform(position, rotation_radians, scale);
    let (eye, target) = framebuffer.active_camera_eye_target();
    let (camera_right, camera_up) = camera_basis(eye, target);
    let note_lights = &*DEFAULT_NOTE_LIGHTS;
    let fast_mask = if tint[3] >= NEARLY_OPAQUE_ALPHA { svo.pass_mask } else { ALL_PASSES };
    for (bit, pass) in [
        (1u8 << pass_bit::OPAQUE, SvoPass::Opaque),
        (1u8 << pass_bit::ALPHA, SvoPass::TranslucentAlpha),
        (1u8 << pass_bit::ADDITIVE, SvoPass::TranslucentAdditive),
    ] {
        if (fast_mask & bit) == 0 {
            continue;
        }
        paint_svo_direct(
            framebuffer,
            svo,
            None,
            uvc_uv.map(|u| (u, UvcClock::Looping(time_seconds))),
            &[],
            blend_hint::UNSPECIFIED,
            world,
            tint,
            [0.0, 0.0],
            [1.0, 1.0],
            [0.0, 0.0],
            [1.0, 1.0],
            u32::MAX,
            note_lights,
            StagePostGrade::default(),
            eye,
            camera_right,
            camera_up,
            time_seconds,
            pass,
            false,
            z_clip,
            None,
        );
    }
}

/// Renders one gameplay hit/hold VFX instance (`CHU_EF_*.afb`) directly inside the active
/// 3D playfield camera at `world_position` (e.g., on the judge line or air note position).
pub fn paint_effect_instance(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    world_position: [f32; 3],
    scale: f32,
    elapsed_seconds: f32,
    tint: [f32; 4],
    looping: bool,
) {
    paint_effect_instance_tagged(framebuffer, scene, world_position, [scale, scale, scale], elapsed_seconds, tint, looping, None, None);
}

/// Renders one gameplay hit/hold VFX instance with optional particle emitter variant filtering
/// (e.g. `CHU_EF_Tap_bomb_v10.afb` packs JC/Justice/Attack flares as emitters `0`, `1`, `2`).
#[expect(clippy::too_many_arguments, reason = "VFX playback parameters")]
pub fn paint_effect_instance_filtered(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    world_position: [f32; 3],
    scale: f32,
    elapsed_seconds: f32,
    tint: [f32; 4],
    looping: bool,
    particle_variant: Option<usize>,
) {
    paint_effect_instance_tagged(
        framebuffer,
        scene,
        world_position,
        [scale, scale, scale],
        elapsed_seconds,
        tint,
        looping,
        None,
        particle_variant,
    );
}

/// Renders one gameplay hit/hold/judgment VFX instance with non-uniform `scale_xyz`, judgment
/// container tag filtering (`tag_filter`: `Some(110)` = JC, `120` = Justice, `130` = Attack,
/// `140` = Miss), and optional particle emitter variant filtering.
#[expect(clippy::too_many_arguments, reason = "VFX playback parameters")]
pub fn paint_effect_instance_tagged(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    world_position: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_seconds: f32,
    tint: [f32; 4],
    looping: bool,
    tag_filter: Option<i32>,
    particle_variant: Option<usize>,
) {
    let seed = position_seed(world_position);
    paint_effect_instance_oriented(framebuffer, scene, world_position, scale_xyz, elapsed_seconds, tint, looping, tag_filter, particle_variant, false, seed);
}

/// Like [`paint_effect_instance_tagged`] (one-shot, upright), with the random values of mode-4
/// channels drawn from `seed`: pass something unique to the spawn so repeated hits differ.
#[expect(clippy::too_many_arguments, reason = "VFX playback parameters")]
pub fn paint_effect_instance_seeded(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    world_position: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_seconds: f32,
    tint: [f32; 4],
    tag_filter: Option<i32>,
    seed: u32,
) {
    paint_effect_instance_oriented(framebuffer, scene, world_position, scale_xyz, elapsed_seconds, tint, false, tag_filter, None, false, seed);
}

/// Default spawn seed: hits at different places draw different random values.
fn position_seed(p: [f32; 3]) -> u32 {
    hash_u32(p[0].to_bits() ^ hash_u32(p[1].to_bits() ^ hash_u32(p[2].to_bits())))
}

/// Like [`paint_effect_instance_tagged`], but lays the effect flat on the lane: its local +y
/// points toward the camera along the lane (`CHU_EF_Tap_bomb` sprays its sparks in -y,
/// i.e. up the lane away from the judgment line). `scale_xyz` is in the effect's local axes.
#[allow(clippy::too_many_arguments, reason = "oriented VFX instance draw parameters")]
pub fn paint_effect_instance_on_lane(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    world_position: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_seconds: f32,
    tint: [f32; 4],
    tag_filter: Option<i32>,
) {
    paint_effect_instance_oriented(framebuffer, scene, world_position, scale_xyz, elapsed_seconds, tint, false, tag_filter, None, true, position_seed(world_position));
}

#[allow(clippy::too_many_arguments, reason = "oriented VFX instance draw parameters")]
fn paint_effect_instance_oriented(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    world_position: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_seconds: f32,
    tint: [f32; 4],
    looping: bool,
    tag_filter: Option<i32>,
    particle_variant: Option<usize>,
    lay_flat: bool,
    seed: u32,
) {
    if scene.nodes.is_empty() || elapsed_seconds < 0.0 || tint[3] <= INVISIBLE_ALPHA {
        return;
    }
    // One-shot length comes from the scene's own keyframes; scenes without a native fade-out
    // (`CHU_EF_Tap_KeyBeam_v10`) get the short fallback envelope below.
    if !looping && elapsed_seconds > scene.duration_seconds.max(one_shot::MINIMUM_SECONDS) {
        return;
    }

    let rotation = if lay_flat { [std::f32::consts::FRAC_PI_2, 0.0, 0.0] } else { [0.0; 3] };
    let root_world = matrix4_transform(world_position, rotation, scale_xyz);
    let mut evaluations = Vec::with_capacity(scene.nodes.len());
    collect_evaluated_nodes(scene, scene.root_index, root_world, scale_xyz, tint, tint, u32::MAX, u32::MAX, elapsed_seconds, !looping, tag_filter, None, seed, &mut evaluations);

    let effect_lights = StageLights {
        ambient: [1.0, 1.0, 1.0],
        ..StageLights::default()
    };
    let (eye, target) = framebuffer.active_camera_eye_target();
    let (camera_right, camera_up) = camera_basis(eye, target);

    // Only skip the fallback end fade-out if the scene actually fades its `T300` alpha down
    // near zero at the end (e.g., `CHU_EF_Tap_KeyBeam_v10.afb` only has a 3-frame fade-in).
    let has_native_fade = evaluations.iter().any(|evaluated_node| {
        let n = &scene.nodes[evaluated_node.node_index];
        n.color_keys.len() > 1 && n.color_keys.last().is_some_and(|k| k.color[3] <= one_shot::FADED_OUT_ALPHA)
    });
    let environment_alpha = if looping || has_native_fade {
        1.0
    } else {
        let duration = scene.duration_seconds.clamp(one_shot::SHORTEST_FALLBACK_SECONDS, one_shot::LONGEST_FALLBACK_SECONDS);
        let u = (elapsed_seconds / duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            0.0
        } else if u > one_shot::FADE_START {
            ((1.0 - u) / one_shot::FADE_LENGTH).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    if environment_alpha <= INVISIBLE_ALPHA {
        return;
    }

    let uniform_scale = (scale_xyz[0].abs() + scale_xyz[1].abs() + scale_xyz[2].abs()) / 3.0;
    let mut particle_index = 0usize;
    for evaluated_node in &evaluations {
        let mut tinted_color = evaluated_node.color;
        tinted_color[3] *= environment_alpha;
        let node = &scene.nodes[evaluated_node.node_index];
        match &node.kind {
            AfncNodeKind::Model(specification) => {
                for pass in [SvoPass::Opaque, SvoPass::TranslucentAlpha, SvoPass::TranslucentAdditive] {
                    paint_svo_model(
                        framebuffer,
                        scene,
                        node,
                        specification,
                        evaluated_node.world,
                        tinted_color,
                        u32::MAX,
                        &effect_lights,
                        StagePostGrade::default(),
                        eye,
                        camera_right,
                        camera_up,
                        elapsed_seconds,
                        pass,
                        false,
                        None,
                        evaluated_node.uv.as_ref(),
                        &evaluated_node.texture_swaps,
                    );
                }
            }
            AfncNodeKind::Sprite3D(specification) => {
                paint_sprite3d(framebuffer, scene, *specification, node.blend_hint, evaluated_node.world, tinted_color, camera_right, camera_up, elapsed_seconds, DepthMode::None, false, None, evaluated_node.uv.as_ref());
            }
            AfncNodeKind::Particle(specification) => {
                let my_index = particle_index;
                particle_index += 1;
                if particle_variant.is_some_and(|want| want != my_index) {
                    continue;
                }
                paint_3d_particles(
                    framebuffer,
                    scene,
                    node,
                    specification,
                    evaluated_node.world,
                    tinted_color,
                    eye,
                    camera_right,
                    camera_up,
                    elapsed_seconds,
                    1.0,
                    None,
                    false,
                    None,
                    evaluated_node.node_index,
                    None,
                );
            }
            AfncNodeKind::Sprite(specification) => {
                if let Some(track_index) = specification.texture_index
                    && let Some((texture, is_dxt1)) = scene.dds(track_index)
                {
                    let center = matrix4_point(evaluated_node.world, [0.0, 0.0, 0.0]);
                    let half_width = (specification.width * effect_sprite::HALF_SIZE_SCALE).clamp(effect_sprite::MINIMUM_HALF_SIZE, effect_sprite::MAXIMUM_HALF_SIZE) * uniform_scale;
                    let half_height = (specification.height * effect_sprite::HALF_SIZE_SCALE).clamp(effect_sprite::MINIMUM_HALF_SIZE, effect_sprite::MAXIMUM_HALF_SIZE) * uniform_scale;
                    let (u0, v0, u1, v1) = evaluate_flipbook_uv(specification.flipbook, elapsed_seconds);
                    let blend = resolve_blend_hint(node.blend_hint, particle_blend(is_dxt1, true));
                    let c = if blend == BlendMode::Additive {
                        [tinted_color[0] * tinted_color[3], tinted_color[1] * tinted_color[3], tinted_color[2] * tinted_color[3], 1.0]
                    } else {
                        tinted_color
                    };
                    let quad = billboard_quad(center, camera_right, camera_up, half_width, half_height, (u0, v0, u1, v1), c);
                    framebuffer.draw_quad_textured(quad, texture, specification.wrap, blend, [1.0; 4]);
                }
            }
            AfncNodeKind::Quad3D(specification) => {
                let mut q = *specification;
                q.width /= EFFECT_QUAD_UNITS;
                q.height /= EFFECT_QUAD_UNITS;
                let additive = node.blend_hint == blend_hint::ADDITIVE || q.texture_index.and_then(|t| scene.dds(t)).is_some_and(|(_, dxt1)| dxt1);
                let c = if additive { [tinted_color[0] * tinted_color[3], tinted_color[1] * tinted_color[3], tinted_color[2] * tinted_color[3], tinted_color[3]] } else { tinted_color };
                paint_3d_quad(framebuffer, scene, q, node.blend_hint, evaluated_node.world, c, node.uv_scroll, node.uv_scale, elapsed_seconds, true, None, evaluated_node.uv.as_ref());
            }
            _ => {}
        }
    }
}

/// Authored size units per local unit for `Quad3D` nodes inside hit-effect scenes.
const EFFECT_QUAD_UNITS: f32 = 128.0;

#[inline]
const fn resolve_blend_hint(blend_hint: u32, fallback: BlendMode) -> BlendMode {
    match blend_hint {
        blend_hint::ALPHA => BlendMode::Alpha,
        blend_hint::ADDITIVE => BlendMode::Additive,
        blend_hint::SUBTRACT => BlendMode::Subtract,
        blend_hint::MULTIPLY => BlendMode::Multiply,
        _ => fallback,
    }
}

/// [`animation_tracks::bound_texture`] for both of a 3D sprite's texture resources.
fn animation_bound_sprite3d(node: &AfncNode, specification: &AfncSprite3DSpecification, uv: Option<&animation_tracks::AnimationUv>) -> AfncSprite3DSpecification {
    let mut s = *specification;
    s.texture_index = animation_tracks::bound_texture(node, uv, 0, s.texture_index);
    if let Some([a, b]) = s.dual {
        let a = animation_tracks::bound_texture(node, uv, 0, Some(a)).unwrap_or(a);
        let b = animation_tracks::bound_texture(node, uv, 1, Some(b)).unwrap_or(b);
        s.dual = Some([a, b]);
    }
    s
}

fn paint_sprite3d(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    specification: AfncSprite3DSpecification,
    blend_hint: u32,
    world: Matrix4,
    color: [f32; 4],
    camera_right: [f32; 3],
    camera_up: [f32; 3],
    time_seconds: f32,
    depth: DepthMode,
    allow_untextured: bool,
    z_clip: Option<(f32, f32)>,
    animation_uv: Option<&animation_tracks::AnimationUv>,
) {
    // Mom-simulated nodes (`animation_uv` set) already carry the material colour in `color`.
    let matrix = if animation_uv.is_some() { [1.0; 4] } else { specification.material_color };
    let tinted_color = [color[0] * matrix[0], color[1] * matrix[1], color[2] * matrix[2], color[3] * matrix[3]];
    if tinted_color[3] <= INVISIBLE_ALPHA {
        return;
    }
    let (texture, is_dxt1) = match specification.texture_index.and_then(|track_index| scene.dds(track_index)) {
        Some((t, dxt1)) => (Some(t), dxt1),
        None if allow_untextured => (None, false),
        None => return,
    };
    // Mom-driven: `SglPrimitive` writes a texture's rect into every quad's vertices once a Mom
    // set it (`0x14fee19` texture 0, `0x15001d0` either UV set); until then the vertices keep
    // the full texture. The offset is added as on models (unverified for sprites).
    let animation_rectangle = |t: &animation_tracks::AnimationTexture| {
        let [a, b, c, d] = if t.rectangle_set { t.rectangle } else { [0.0, 0.0, 1.0, 1.0] };
        (a + t.offset[0], b + t.offset[1], c + t.offset[0], d + t.offset[1])
    };
    let (u0, v0, u1, v1) = match (animation_uv, specification.uv_crop) {
        (Some(u), _) => animation_rectangle(&u.result[0]),
        (None, Some([a, b, c, d])) => (a, b, c, d),
        (None, None) => evaluate_flipbook_uv(specification.flipbook, time_seconds),
    };
    // Both textures with their own UV sets (`tex0 * tex1`), instead of the baked merge.
    let dual = match (animation_uv, specification.dual) {
        (Some(u), Some([t0, t1])) => scene.dds(t0).zip(scene.dds(t1)).map(|((a, _), (b, _))| (a, b, animation_rectangle(&u.result[1]))),
        _ => None,
    };
    let default_blend = if specification.additive || is_dxt1 { BlendMode::Additive } else { BlendMode::Alpha };
    let blend = resolve_blend_hint(blend_hint, default_blend);
    let c = if blend == BlendMode::Additive {
        [tinted_color[0] * tinted_color[3], tinted_color[1] * tinted_color[3], tinted_color[2] * tinted_color[3], 1.0]
    } else {
        tinted_color
    };

    let q = if specification.billboard {
        let center = matrix4_point(world, [0.0, 0.0, 0.0]);
        let sx = (world[0][0] * world[0][0] + world[1][0] * world[1][0] + world[2][0] * world[2][0]).sqrt();
        let sy = (world[0][1] * world[0][1] + world[1][1] * world[1][1] + world[2][1] * world[2][1]).sqrt();
        let half_width = specification.width * 0.5 * sx;
        let half_height = specification.height * 0.5 * sy;
        if half_width <= SMALLEST_BILLBOARD_HALF_SIZE || half_height <= SMALLEST_BILLBOARD_HALF_SIZE {
            return;
        }
        billboard_quad(center, camera_right, camera_up, half_width, half_height, (u0, v0, u1, v1), c)
    } else {
        let half_width = specification.width * 0.5;
        let hh = specification.height * 0.5;
        [
            Vertex::with_color(matrix4_point(world, [-half_width, hh, 0.0]), [u0, v0], c),
            Vertex::with_color(matrix4_point(world, [half_width, hh, 0.0]), [u1, v0], c),
            Vertex::with_color(matrix4_point(world, [half_width, -hh, 0.0]), [u1, v1], c),
            Vertex::with_color(matrix4_point(world, [-half_width, -hh, 0.0]), [u0, v1], c),
        ]
    };
    if let Some((t0, t1, (a, b, c, d))) = dual {
        let uv1 = [[a, b], [c, b], [c, d], [a, d]];
        let mut q = q;
        for (v, w) in q.iter_mut().zip(uv1) {
            v.uv1 = w;
        }
        let (eye, _) = framebuffer.active_camera_eye_target();
        framebuffer.draw_indexed_mesh_3d_dual_multiply(
            &q,
            &[0, 1, 2, 0, 2, 3],
            t0,
            specification.wrap,
            t1,
            specification.dual_wrap,
            blend,
            depth,
            false,
            eye,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
        return;
    }
    if texture.is_none() || z_clip.is_some() {
        let (eye, _) = framebuffer.active_camera_eye_target();
        framebuffer.draw_indexed_mesh_3d_with_options(
            &q,
            &[0, 1, 2, 0, 2, 3],
            texture,
            specification.wrap,
            blend,
            depth,
            true,
            false,
            eye,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
    } else if let Some(t) = texture {
        framebuffer.draw_triangle_textured_depth([q[0], q[1], q[2]], t, specification.wrap, blend, depth, true);
        framebuffer.draw_triangle_textured_depth([q[0], q[2], q[3]], t, specification.wrap, blend, depth, true);
    }
}

#[expect(clippy::too_many_arguments, reason = "scene graph traversal state")]
fn collect_evaluated_nodes(
    scene: &AfncScene,
    node_index: usize,
    parent_world: Matrix4,
    root_scale: [f32; 3],
    parent_color: [f32; 4],
    root_color: [f32; 4],
    parent_light_group: u32,
    parent_light_mask: u32,
    time_seconds: f32,
    clamp_one_shot: bool,
    tag_filter: Option<i32>,
    motion_index: Option<usize>,
    seed: u32,
    out: &mut Vec<EvaluatedNode>,
) {
    collect_evaluated_nodes_with_animations(
        scene,
        node_index,
        parent_world,
        root_scale,
        parent_color,
        root_color,
        parent_light_group,
        parent_light_mask,
        time_seconds,
        clamp_one_shot,
        tag_filter,
        motion_index,
        None,
        None,
        seed,
        None,
        out,
    );
}

/// The matrix `MomMultiCoordinate` (`0x1325220`) copies into the node's world: the
/// `coordinate_id` node's world (`-4` the parent, the only id the data uses), times its bone
/// `index` when it has one. A `6001001` model's bone (`0x12f0490`) is its `air::BasicBone`
/// matrix in model space (`0x715a50`) at the model's animation time; every other node type
/// keeps the base slot, which has no bones.
fn coordinate_world(
    scene: &AfncScene,
    node_index: usize,
    coordinate_id: i32,
    index: i32,
    parent_world: Matrix4,
    time_seconds: f32,
    frame: Option<(&animation_tracks::AnimationFrame, f32)>,
) -> Option<Matrix4> {
    if coordinate_id != PARENT_COORDINATE {
        return None;
    }
    let p = scene.nodes.iter().position(|n| n.children.contains(&node_index))?;
    let parent = &scene.nodes[p];
    let bone = usize::try_from(index).ok().and_then(|bi| {
        let AfncNodeKind::Model(specification) = &parent.kind else { return None };
        if parent.node_type != node_type::SGL_BASIC_MODEL {
            return None;
        }
        let svo = scene.svo(specification.svo_index)?;
        if bi >= svo.nodes.len() {
            return None;
        }
        // The parent's `EscMotion` clock as its draw reads it this frame.
        let clock = frame.map(|(f, fraction)| f.nodes.get(p).and_then(|o| o.uv.led(fraction).motion[0]));
        let uvc_animation = model_clip(scene, &specification.uvc_animations, clock, time_seconds, true);
        let (mut resolved, mut matrices, mut clamped_visibility) = (Vec::new(), Vec::new(), Vec::new());
        compute_svo_node_worlds_into(svo, IDENTITY, uvc_animation, &mut resolved, &mut matrices, &mut clamped_visibility);
        matrices.get(bi).copied()
    });
    Some(bone.map_or(parent_world, |b| matrix4_multiply(parent_world, b)))
}

#[expect(clippy::too_many_arguments, reason = "scene graph traversal state with per-tag overrides")]
fn collect_evaluated_nodes_with_animations(
    scene: &AfncScene,
    node_index: usize,
    parent_world: Matrix4,
    root_scale: [f32; 3],
    parent_color: [f32; 4],
    root_color: [f32; 4],
    parent_light_group: u32,
    parent_light_mask: u32,
    time_seconds: f32,
    clamp_one_shot: bool,
    tag_filter: Option<i32>,
    motion_index: Option<usize>,
    tag_motions: Option<&[(i32, usize)]>,
    tag100_pop: Option<(f32, f32, f32)>,
    seed: u32,
    animation: Option<AnimationView<'_>>,
    out: &mut Vec<EvaluatedNode>,
) {
    let Some(node) = scene.nodes.get(node_index) else {
        return;
    };
    // A Cor copy exists only once its parent spawned it: the simulator says when; the stateless
    // path starts each copy at its spawn frame with random schedules at their minimum.
    if animation.is_some_and(|m| m.frame.nodes.get(node_index).is_some_and(|o| !o.alive)) {
        return;
    }
    let time_seconds = match (animation, node.spawn) {
        (None, Some(s)) => {
            let delay = s.schedule.batch_frame(s.batch) / GAME_FRAMES_PER_SECOND;
            if time_seconds < delay {
                return;
            }
            time_seconds - delay
        }
        _ => time_seconds,
    };
    let light_group = match node.kind {
        AfncNodeKind::LightGroup(m) => m,
        _ => parent_light_group,
    };
    let light_mask = match node.kind {
        AfncNodeKind::LightMask(m) => m,
        _ => parent_light_mask,
    };
    // Stage and notefield nodes run the exe's Mom simulator ([`animation`]); the rest keep the
    // stateless track evaluation.
    let animation_out = animation.and_then(|m| m.frame.nodes.get(node_index));
    // Simulated nodes read their own clocks (state after the shown game frame's update, plus
    // the elapsed part of the next frame); `time_seconds` stays the game time for them.
    let fraction = animation.map_or(0.0, |m| (time_seconds * GAME_FRAMES_PER_SECOND - m.frame.frame as f32).clamp(0.0, 1.0));
    let local_time = match (animation_out, &node.kind) {
        (Some(o), _) => (o.clock + fraction * o.step) / GAME_FRAMES_PER_SECOND,
        (None, AfncNodeKind::TimeRate(s)) => time_seconds * s.constant().unwrap_or(1.0),
        (None, _) => time_seconds,
    };
    let child_time = if animation_out.is_some() { time_seconds } else { local_time };
    let effective_motion = match animation_out {
        Some(o) => o
            .motion_id
            .filter(|&id| node.primary_motion_id == id || node.alternate_motions.iter().any(|m| m.motion_id == id))
            .and_then(|id| usize::try_from(id).ok()),
        None => tag_motions
            .and_then(|tm| tm.iter().find(|&&(tag, _)| tag == node.duration_or_tag).map(|&(_, mi)| mi))
            .or(motion_index),
    };
    // A setMotion with record flag bit 0 restarts the motion clock (`0x12a69a0`).
    let color_time = animation_out.map_or(local_time, |o| (o.motion_clock + fraction * o.step) / GAME_FRAMES_PER_SECOND);
    let node_seed = hash_u32(seed ^ u32::try_from(node_index).unwrap_or(0).wrapping_mul(NODE_SEED_MULTIPLIER));
    let mut local = match animation_out {
        Some(o) => o.relative,
        None => evaluate_node_local_matrix(node, local_time, clamp_one_shot, effective_motion, node_seed),
    };
    if node.duration_or_tag == COUNTER_DIGITS_TAG
        && let Some((pop_scale_x, pop_scale_z, pop_translation_z)) = tag100_pop
        && ((pop_scale_x - 1.0).abs() > IDENTITY_POP_TOLERANCE || (pop_scale_z - 1.0).abs() > IDENTITY_POP_TOLERANCE || pop_translation_z.abs() > IDENTITY_POP_TOLERANCE)
    {
        // Scale around `tag=100`'s authored Z baseline (`local[2][3]`, `-55.0` cab) so digits
        // stay centered horizontally at X=0 while expanding upward along `-Z`.
        let base_z = local[2][3];
        let pop_m = matrix4_multiply(
            matrix4_translate(0.0, 0.0, base_z + pop_translation_z),
            matrix4_multiply(matrix4_scale(pop_scale_x, 1.0, pop_scale_z), matrix4_translate(0.0, 0.0, -base_z)),
        );
        local = matrix4_multiply(pop_m, local);
    }
    // `MomCoordinate` (`250`): the world reset reads the target's world (`+0x64`), this pass's
    // when the target updated earlier, the previous frame's otherwise.
    let coordinate_parent = animation.zip(animation_out.and_then(|o| o.coordinate)).map(|(m, c)| {
        let w = if c.lag {
            m.previous.and_then(|p| p.get(c.target).copied().flatten())
        } else {
            out.iter().find(|e| e.node_index == c.target).map(|e| e.world)
        };
        animation_tracks::coordinate_parent_world(&m.root, &w.unwrap_or(m.root), c.translation_only)
    });
    let effective_parent = if let Some(w) = coordinate_parent {
        w
    } else if node.detach_transform {
        let origin = matrix4_point(parent_world, [0.0, 0.0, 0.0]);
        matrix4_multiply(
            matrix4_translate(origin[0], origin[1], origin[2]),
            matrix4_scale(root_scale[0], root_scale[1], root_scale[2]),
        )
    } else {
        parent_world
    };
    // `MomTurnCamera` and `MomMatrixErase` work on the world matrix they see (parent × the
    // Moms before them); the turn also needs the camera.
    let turned = animation_out.and_then(|o| o.world_operation).and_then(|world_operation| {
        let coordinate = match world_operation.kind {
            animation_tracks::WorldOperationKind::Coordinate { coordinate_id, index, .. } => {
                coordinate_world(scene, node_index, coordinate_id, index, parent_world, time_seconds, animation.map(|m| (m.frame, fraction)))
            }
            _ => None,
        };
        animation_tracks::apply_world_operation(&matrix4_multiply(effective_parent, world_operation.pre), &world_operation, animation.and_then(|m| m.eye), coordinate)
            .map(|w| matrix4_multiply(w, world_operation.post))
    });
    let mut base_world = turned.unwrap_or_else(|| matrix4_multiply(effective_parent, local));
    // `MomPlaceIndividual` (`202`) outside the simulator: the copy's own entry (the simulator
    // already multiplied it into `rel`).
    if animation_out.is_none()
        && let Some(m) = animation_tracks::place_individual_matrix(node, node.spawn.map_or(0, |s| s.serial))
    {
        base_world = matrix4_multiply(base_world, m);
    }
    let (active_color_keys, active_default_color) = select_node_color_keys(node, effective_motion);
    let node_color = evaluate_node_color_keys(active_color_keys, active_default_color, color_time, clamp_one_shot);
    let uv_crop = select_node_uv_crop(node, effective_motion);
    // Nodes flagged with `detach_transform` (e.g. `chu_ef_slidekeep_lightball.dds` parented under
    // the fading `CHU_EF_Glow_Ring_01_v10.dds` in `CHU_EF_Slide_Keep_v10.afb`) detach from their
    // immediate parent's animated scale and alpha curve, inheriting only the root tint.
    let effective_parent_color = if node.detach_transform { root_color } else { parent_color };
    // With the Mom simulator, a drawn node's vertex colour is its own material colour
    // (`0x1523bd0` copies resource `0x65`'s colour into the vertices, nothing from the parent);
    // `MomMaterial` reaches other nodes' colours only through its secondary lookup.
    // Re-apply any secondary blend from a parent/target whose colour was deferred to world space,
    // then run `MomMaterialInterlocked` (`302`) in cabinet coordinates (unscaled by `root_scale`).
    let secondary_interlocked = animation_out.and_then(|o| o.interlocked_secondary).and_then(|sec| {
        let src_color = out.iter().rev().find(|e| e.node_index == sec.source).and_then(|e| e.material_u32)?;
        Some(animation_tracks::apply_interlocked_secondary(src_color, &sec))
    });
    let interlocked = animation_out.and_then(|o| o.interlocked).and_then(|interlock| {
        let t = animation_tracks::interlocked_track(node, &interlock)?;
        let mut world = matrix4_multiply(effective_parent, interlock.relative);
        for axis in 0..3 {
            if root_scale[axis].abs() > SHORTEST_VECTOR_LENGTH {
                world[axis][3] /= root_scale[axis];
            }
        }
        let base = secondary_interlocked.unwrap_or(interlock.base);
        animation_tracks::interlocked_color(t, base, &world, animation.and_then(|m| m.eye))
    });
    let resolved_material_u32 = animation_out.map(|o| interlocked.or(secondary_interlocked).or(o.material).unwrap_or(OPAQUE_WHITE));
    // `0x12a3e60`: the record's pass, or node `+0xf0` (the material alpha) when it leaves it open.
    let translucent = node.translucent
        || node.translucent_from_flag && interlocked.or(secondary_interlocked).map_or(animation_out.is_some_and(|o| o.alpha_flag), |c| c >> 24 != OPAQUE_ALPHA_BYTE);
    let animation_material = resolved_material_u32
        .filter(|_| !matches!(node.kind, AfncNodeKind::Light(_) | AfncNodeKind::Filter(_)))
        .map(crate::afnc::unpack_rgba_u32);
    let color = match animation_material {
        Some(m) => [root_color[0] * m[0], root_color[1] * m[1], root_color[2] * m[2], root_color[3] * m[3]],
        None => [
            effective_parent_color[0] * node_color[0],
            effective_parent_color[1] * node_color[1],
            effective_parent_color[2] * node_color[2],
            effective_parent_color[3] * node_color[3],
        ],
    };
    let node_color2 = evaluate_node_color_keys(&node.color_keys_secondary, node.color_secondary, color_time, clamp_one_shot);
    let color_secondary = [
        effective_parent_color[0] * node_color2[0],
        effective_parent_color[1] * node_color2[1],
        effective_parent_color[2] * node_color2[2],
        effective_parent_color[3] * node_color2[3],
    ];

    let filter_children = tag_filter.is_some_and(|t| {
        node.duration_or_tag == effect_tag::JUDGMENT_SWITCH && t < effect_tag::JUDGMENT_CHILDREN_END || node.node_type == node_type::ROOT && (effect_tag::ROOT_CHILDREN_START..effect_tag::ROOT_CHILDREN_END).contains(&t)
    });

    out.push(EvaluatedNode {
        node_index,
        translucent,
        world: base_world,
        color,
        color_secondary,
        uv_crop,
        light_group,
        light_mask,
        local_time,
        step: animation_out.map(|o| o.step),
        uv: animation_out.map(|o| o.uv.led(fraction)),
        texture_swaps: match animation {
            Some(m) => m.frame.texture_swaps.get(node_index).cloned().unwrap_or_default(),
            None => animation_tracks::model_texture_swaps(node, local_time * GAME_FRAMES_PER_SECOND),
        },
        material_u32: resolved_material_u32,
    });
    for &child_index in &node.children {
        if filter_children
            && let Some(want) = tag_filter
            && let Some(child) = scene.nodes.get(child_index)
            && child.duration_or_tag > 0
            && child.duration_or_tag != want
        {
            continue;
        }
        collect_evaluated_nodes_with_animations(
            scene,
            child_index,
            base_world,
            root_scale,
            color,
            root_color,
            light_group,
            light_mask,
            child_time,
            clamp_one_shot,
            tag_filter,
            motion_index,
            tag_motions,
            tag100_pop,
            node_seed,
            animation,
            out,
        );
    }
}

fn select_node_uv_crop(node: &AfncNode, motion_index: Option<usize>) -> Option<[f32; 4]> {
    let base_crop = match node.kind {
        AfncNodeKind::Sprite3D(specification) => specification.uv_crop,
        _ => None,
    };
    if let Some(mi) = motion_index
        && !node.alternate_motions.is_empty()
    {
        let want_id = i32::try_from(mi).unwrap_or(0);
        if node.primary_motion_id == want_id {
            return base_crop;
        }
        if let Some(alternate) = node.alternate_motions.iter().find(|m| m.motion_id == want_id) {
            return alternate.uv_crop.or(base_crop);
        }
    }
    base_crop
}

fn evaluate_node_color_keys(keys: &[AfncColorKey], default_color: [f32; 4], time_seconds: f32, clamp_one_shot: bool) -> [f32; 4] {
    if keys.is_empty() {
        return default_color;
    }
    if keys.len() == 1 {
        return keys[0].color;
    }
    let total_frames: f32 = keys.iter().skip(1).map(|k| k.frames.max(0.0)).sum();
    if total_frames <= SHORTEST_TRACK_FRAMES {
        return keys.last().map_or(default_color, |k| k.color);
    }
    let mut f = time_seconds * GAME_FRAMES_PER_SECOND;
    if clamp_one_shot {
        f = f.clamp(0.0, total_frames);
    } else {
        f = f.rem_euclid(total_frames);
    }
    for i in 1..keys.len() {
        let segment = keys[i].frames.max(0.0);
        if f <= segment || i + 1 == keys.len() {
            let a = keys[i - 1].color;
            let b = keys[i].color;
            let t = if segment > SHORTEST_TRACK_FRAMES { (f / segment).clamp(0.0, 1.0) } else { 1.0 };
            return [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                a[3] + (b[3] - a[3]) * t,
            ];
        }
        f -= segment;
    }
    keys.last().map_or(default_color, |k| k.color)
}

fn select_node_color_keys(node: &AfncNode, motion_index: Option<usize>) -> (&[AfncColorKey], [f32; 4]) {
    if let Some(mi) = motion_index
        && !node.alternate_motions.is_empty()
    {
        let want_id = i32::try_from(mi).unwrap_or(0);
        if node.primary_motion_id == want_id {
            return (&node.color_keys, node.color);
        }
        if let Some(alternate) = node.alternate_motions.iter().find(|m| m.motion_id == want_id) {
            if !alternate.color_keys.is_empty() {
                return (&alternate.color_keys, alternate.color_keys[0].color);
            }
            return (&node.color_keys, node.color);
        }
        if let Some(alternate) = node
            .alternate_motions
            .iter()
            .min_by_key(|m| (m.motion_id - want_id).abs())
            && !alternate.color_keys.is_empty()
        {
            return (&alternate.color_keys, alternate.color_keys[0].color);
        }
    }
    (&node.color_keys, node.color)
}

fn evaluate_node_local_matrix(
    node: &AfncNode,
    time_seconds: f32,
    clamp_one_shot: bool,
    motion_index: Option<usize>,
    seed: u32,
) -> Matrix4 {
    let channels: &[AfncTransformChannel] = match motion_index {
        Some(mi) if !node.alternate_motions.is_empty() => {
            let want_id = i32::try_from(mi).unwrap_or(0);
            if node.primary_motion_id == want_id {
                &node.transform_channels
            } else if let Some(alternate) = node.alternate_motions.iter().find(|m| m.motion_id == want_id) {
                if alternate.transform_channels.is_empty() {
                    &node.transform_channels
                } else {
                    &alternate.transform_channels
                }
            } else if let Some(alternate) = node.alternate_motions.iter().min_by_key(|m| (m.motion_id - want_id).abs())
                && !alternate.transform_channels.is_empty()
            {
                &alternate.transform_channels
            } else {
                &node.transform_channels
            }
        }
        _ => &node.transform_channels,
    };
    if channels.is_empty() && node.transform_keys.is_empty() {
        return IDENTITY;
    }

    // Detect non-TRS authored order where rotation precedes translation (e.g. `nt=100`
    // flat notefield quads: `rot_x(-90)` followed by `trans(0, 250, -0.1)` = `R * T`).
    let mut saw_rotation = false;
    let mut rotation_before_translation = false;
    for transform_channel in channels {
        if transform_channel.target_id != channel_target::NODE {
            continue;
        }
        if transform_channel.channel == channel_kind::ROTATION {
            saw_rotation = true;
        } else if transform_channel.channel == channel_kind::TRANSLATION && saw_rotation {
            rotation_before_translation = true;
            break;
        }
    }
    if rotation_before_translation && node.transform_keys.is_empty() {
        let mut m = IDENTITY;
        for (ch_no, transform_channel) in (1_u32..).zip(channels) {
            if transform_channel.target_id != channel_target::NODE {
                continue;
            }
            let v = evaluate_t100_channel(*transform_channel, time_seconds, clamp_one_shot, hash_u32(seed ^ ch_no.wrapping_mul(CHANNEL_SEED_MULTIPLIER)));
            let step = match transform_channel.channel {
                channel_kind::TRANSLATION => matrix4_translate(v[0], v[1], v[2]),
                channel_kind::ROTATION => matrix4_transform([0.0; 3], [v[0].to_radians(), v[1].to_radians(), v[2].to_radians()], [1.0; 3]),
                channel_kind::SCALE if v[0].abs() + v[1].abs() + v[2].abs() > UNSET_SCALE_TOLERANCE => matrix4_scale(
                    if v[0].abs() < UNSET_SCALE_TOLERANCE { 1.0 } else { v[0] },
                    if v[1].abs() < UNSET_SCALE_TOLERANCE { 1.0 } else { v[1] },
                    if v[2].abs() < UNSET_SCALE_TOLERANCE { 1.0 } else { v[2] },
                ),
                _ => IDENTITY,
            };
            m = matrix4_multiply(m, step);
        }
        return m;
    }
    let mut t = [0.0_f32; 3];
    let mut r_degrees = [0.0_f32; 3];
    let mut s = [1.0_f32; 3];
    let mut s_velocity = [0.0_f32; 3];

    for (ch_no, transform_channel) in (1_u32..).zip(channels) {
        if transform_channel.target_id != channel_target::NODE {
            continue;
        }
        let v = evaluate_t100_channel(*transform_channel, time_seconds, clamp_one_shot, hash_u32(seed ^ ch_no.wrapping_mul(CHANNEL_SEED_MULTIPLIER)));
        match transform_channel.channel {
            channel_kind::TRANSLATION => {
                t[0] += v[0];
                t[1] += v[1];
                t[2] += v[2];
            }
            channel_kind::ROTATION => {
                r_degrees[0] += v[0];
                r_degrees[1] += v[1];
                r_degrees[2] += v[2];
            }
            channel_kind::SCALE => {
                if transform_channel.mode == channel_mode::LINEAR || transform_channel.mode == channel_mode::RANDOM_VELOCITY {
                    // Velocity scale channels (`mode 1`/`5`, e.g. `hamon_02` expanding ring) add to base scale.
                    s_velocity[0] += v[0];
                    s_velocity[1] += v[1];
                    s_velocity[2] += v[2];
                } else if v[0].abs() + v[1].abs() + v[2].abs() > UNSET_SCALE_TOLERANCE {
                    // Static/oscillating scale channels multiply; guard uninitialized zero axes.
                    s[0] *= if v[0].abs() < UNSET_SCALE_TOLERANCE { 1.0 } else { v[0] };
                    s[1] *= if v[1].abs() < UNSET_SCALE_TOLERANCE { 1.0 } else { v[1] };
                    s[2] *= if v[2].abs() < UNSET_SCALE_TOLERANCE { 1.0 } else { v[2] };
                }
            }
            _ => {}
        }
    }
    s[0] += s_velocity[0];
    s[1] += s_velocity[1];
    s[2] += s_velocity[2];

    if !node.transform_keys.is_empty() {
        if let Some((value, has_t0)) = evaluate_t106_channel(&node.transform_keys, channel_kind::TRANSLATION, t, time_seconds, clamp_one_shot) {
            if has_t0 {
                t[0] += value[0];
                t[1] += value[1];
                t[2] += value[2];
            } else {
                t = value;
            }
        }
        if let Some((value, has_t0)) = evaluate_t106_channel(&node.transform_keys, channel_kind::ROTATION, r_degrees, time_seconds, clamp_one_shot) {
            if has_t0 {
                r_degrees[0] += value[0];
                r_degrees[1] += value[1];
                r_degrees[2] += value[2];
            } else {
                r_degrees = value;
            }
        }
        if let Some((value, _)) = evaluate_t106_channel(&node.transform_keys, channel_kind::SCALE, [1.0, 1.0, 1.0], time_seconds, clamp_one_shot) {
            s[0] *= value[0];
            s[1] *= value[1];
            s[2] *= value[2];
        }
    }

    matrix4_transform(t, [r_degrees[0].to_radians(), r_degrees[1].to_radians(), r_degrees[2].to_radians()], s)
}

/// Evaluates pre-sorted `T106` keyframes for `channel` (`0=pos, 1=rot, 2=scale`) at `time_seconds` (60 fps)
/// without heap allocation. Returns `(value, had_explicit_frame_zero)`.
fn evaluate_t106_channel(
    keys: &[AfncTransformKey],
    channel: u32,
    implicit_t0: [f32; 3],
    time_seconds: f32,
    clamp_one_shot: bool,
) -> Option<([f32; 3], bool)> {
    // `keys` is sorted by `(channel, frame)` at parse time.
    let start = keys.partition_point(|k| k.channel < channel);
    if start >= keys.len() || keys[start].channel != channel {
        return None;
    }
    let mut end = start + 1;
    while end < keys.len() && keys[end].channel == channel {
        end += 1;
    }
    let slice = &keys[start..end];
    let first_f = slice[0].frame.max(0.0);
    let has_t0 = first_f <= FRAME_ZERO_TOLERANCE;
    let last_k = slice[slice.len() - 1];
    let max_f = last_k.frame.max(0.0);
    if max_f <= SHORTEST_TRACK_FRAMES || (slice.len() == 1 && has_t0) {
        return Some((last_k.value, has_t0));
    }
    let f = if clamp_one_shot {
        (time_seconds * GAME_FRAMES_PER_SECOND).clamp(0.0, max_f)
    } else {
        (time_seconds * GAME_FRAMES_PER_SECOND).rem_euclid(max_f)
    };

    if !has_t0 && f <= first_f {
        let u = (f / first_f.max(SHORTEST_TRACK_FRAMES)).clamp(0.0, 1.0);
        let v1 = slice[0].value;
        return Some((
            [
                implicit_t0[0] + (v1[0] - implicit_t0[0]) * u,
                implicit_t0[1] + (v1[1] - implicit_t0[1]) * u,
                implicit_t0[2] + (v1[2] - implicit_t0[2]) * u,
            ],
            false,
        ));
    }

    for i in 1..slice.len() {
        let f0 = slice[i - 1].frame.max(0.0);
        let v0 = slice[i - 1].value;
        let f1 = slice[i].frame.max(0.0);
        let v1 = slice[i].value;
        if f <= f1 || i + 1 == slice.len() {
            let span = (f1 - f0).max(SHORTEST_TRACK_FRAMES);
            let u = ((f - f0) / span).clamp(0.0, 1.0);
            return Some((
                [
                    v0[0] + (v1[0] - v0[0]) * u,
                    v0[1] + (v1[1] - v0[1]) * u,
                    v0[2] + (v1[2] - v0[2]) * u,
                ],
                has_t0,
            ));
        }
    }
    Some((last_k.value, has_t0))
}

fn evaluate_t100_channel(transform_channel: AfncTransformChannel, time_seconds: f32, clamp_one_shot: bool, seed: u32) -> [f32; 3] {
    // Mode 4 without an endpoint: a random value drawn once per spawn (`seed`). Translation and
    // rotation pick from `±start` (`chu_ef_exbg_center` spins its sweep to a random 0–360°,
    // `chu_ef_exbg_nml` scatters its streak walls by `±(20, 5, 10)`); scale picks one factor
    // from `1..=start` for all axes (`chu_ef_exbg_rotLeft` grows its swirl 1–8×).
    if transform_channel.mode == channel_mode::RANDOM_SET && !transform_channel.has_end {
        if transform_channel.channel == channel_kind::SCALE {
            let r = random01(hash_u32(seed));
            return [1.0 + (transform_channel.start[0] - 1.0) * r, 1.0 + (transform_channel.start[1] - 1.0) * r, 1.0 + (transform_channel.start[2] - 1.0) * r];
        }
        let r = |axis: u32| random01(hash_u32(seed ^ axis.wrapping_mul(AXIS_SEED_MULTIPLIER))) * 2.0 - 1.0;
        return [transform_channel.start[0] * r(1), transform_channel.start[1] * r(2), transform_channel.start[2] * r(3)];
    }

    let fps = transform_channel.fps.clamp(LOWEST_CHANNEL_FRAME_RATE, HIGHEST_CHANNEL_FRAME_RATE);
    let duration_seconds = (transform_channel.duration_frames / fps).max(1.0 / GAME_FRAMES_PER_SECOND);

    // Mode 1: continuous per-frame velocity (e.g., WORLD'S END rotating noise spheres: `0.10 deg/frame`).
    if transform_channel.mode == channel_mode::LINEAR {
        let frames = time_seconds * fps;
        return [transform_channel.start[0] * frames, transform_channel.start[1] * frames, transform_channel.start[2] * frames];
    }

    // Mode 5: continuous per-frame velocity using midpoint of start/end velocity range.
    if transform_channel.mode == channel_mode::RANDOM_VELOCITY {
        let frames = time_seconds * fps;
        let velocity = if transform_channel.has_end {
            [
                f32::midpoint(transform_channel.start[0], transform_channel.delta_or_end[0]),
                f32::midpoint(transform_channel.start[1], transform_channel.delta_or_end[1]),
                f32::midpoint(transform_channel.start[2], transform_channel.delta_or_end[2]),
            ]
        } else {
            transform_channel.start
        };
        return [velocity[0] * frames, velocity[1] * frames, velocity[2] * frames];
    }

    // Mode 0 (`SET`, `MomMatrix::update` `chusanApp.exe:0x14dbe0d..0x14dbe6b`): always returns
    // `start` and never interpolates toward `delta_or_end`, even when `has_end` is true (retail
    // `.afb` files such as `CHU_EF_Airhold_Keep_v10.afb` store stale authoring values in `b`).
    if transform_channel.mode == channel_mode::SET {
        return transform_channel.start;
    }

    // Modes 3, 4, 7: smooth cosine oscillation between `start` and `delta_or_end` over `duration_seconds`.
    if transform_channel.mode == channel_mode::SINE || transform_channel.mode == channel_mode::RANDOM_SET || transform_channel.mode == channel_mode::RANDOM_SINE {
        let u = if clamp_one_shot {
            (time_seconds / duration_seconds).clamp(0.0, 1.0)
        } else {
            0.5 - 0.5 * ((time_seconds / duration_seconds) * TAU).cos()
        };
        return [
            transform_channel.start[0] + (transform_channel.delta_or_end[0] - transform_channel.start[0]) * u,
            transform_channel.start[1] + (transform_channel.delta_or_end[1] - transform_channel.start[1]) * u,
            transform_channel.start[2] + (transform_channel.delta_or_end[2] - transform_channel.start[2]) * u,
        ];
    }

    transform_channel.start
}

/// A Mom frame for [`collect_evaluated_nodes_with_animations`], with the camera eye `MomTurnCamera` faces.
#[derive(Clone, Copy)]
struct AnimationView<'a> {
    frame: &'a AnimationFrame,
    eye: Option<[f32; 3]>,
    /// The exe's identity world in the pass's space (the root's parent world).
    root: Matrix4,
    /// Previous frame's world per node, for `MomCoordinate` parents that update later.
    previous: Option<&'a [Option<Matrix4>]>,
}

/// Stage and notefield evaluation driven by the exe's Mom simulator at 60 Hz game frame `frame`.
fn collect_stage_evaluations(
    scene: &AfncScene,
    root_world: Matrix4,
    root_scale: [f32; 3],
    time_seconds: f32,
    start: AnimationStart,
    frame: i64,
    camera_turns: bool,
) -> (Vec<EvaluatedNode>, std::rc::Rc<AnimationFrame>, StageCamera) {
    let animation_frame = animation_tracks::frame_at(scene, start, frame);
    // A `MomCoordinate` node whose target updates after it reads the target's world from the
    // previous frame. No target depends on a coordinate node in the data, so that pass needs no
    // previous frame of its own.
    // The camera reads a linked node that updates after it the same way (`0x14b2c90`).
    let lagged = animation_frame.nodes.iter().any(|o| o.coordinate.is_some_and(|c| c.lag) || o.camera_link.iter().flatten().any(|l| !l.current));
    let previous = (frame > 0 && lagged).then(|| {
        let previous_frame = animation_tracks::frame_at(scene, start, frame - 1);
        let evaluations = stage_pass(scene, root_world, root_scale, time_seconds - 1.0 / GAME_FRAMES_PER_SECOND, &previous_frame, camera_turns, None);
        let mut worlds = vec![None; scene.nodes.len()];
        for evaluated_node in &evaluations {
            if let Some(w) = worlds.get_mut(evaluated_node.node_index) {
                w.get_or_insert(evaluated_node.world);
            }
        }
        worlds
    });
    let evaluations = stage_pass(scene, root_world, root_scale, time_seconds, &animation_frame, camera_turns, previous.as_deref());
    let camera = resolve_stage_camera(scene, &evaluations, &animation_frame, previous.as_deref());
    (evaluations, animation_frame, camera)
}

/// One evaluation of the scene for an already simulated Mom frame.
fn stage_pass(
    scene: &AfncScene,
    root_world: Matrix4,
    root_scale: [f32; 3],
    time_seconds: f32,
    animation_frame: &AnimationFrame,
    camera_turns: bool,
    previous: Option<&[Option<Matrix4>]>,
) -> Vec<EvaluatedNode> {
    let mut evaluations = Vec::with_capacity(scene.nodes.len());
    let pass = |eye: Option<[f32; 3]>, evaluations: &mut Vec<EvaluatedNode>| {
        collect_evaluated_nodes_with_animations(
            scene,
            scene.root_index,
            root_world,
            root_scale,
            [1.0; 4],
            [1.0; 4],
            u32::MAX,
            u32::MAX,
            time_seconds,
            false,
            None,
            None,
            None,
            None,
            0,
            Some(AnimationView { frame: animation_frame, eye, root: root_world, previous }),
            evaluations,
        );
    };
    pass(None, &mut evaluations);
    // `MomTurnCamera` nodes face the stage camera of the same frame (the exe reads the current
    // `sea::Camera` at `ctx+0x58` when the Mom runs; which frame's camera that is is unverified).
    if camera_turns && animation_frame.nodes.iter().any(|o| matches!(o.world_operation, Some(animation_tracks::WorldOperation { kind: animation_tracks::WorldOperationKind::Turn { .. }, .. }))) {
        let eye = resolve_stage_camera(scene, &evaluations, animation_frame, previous).eye;
        evaluations.clear();
        pass(Some(eye), &mut evaluations);
    }
    evaluations
}

/// Stages start on the ctor's default motion (`0x00d8656b`); an explicit index is applied as a
/// tag `-1` setMotion walk.
fn stage_animation_start(motion_index: Option<usize>) -> AnimationStart {
    match motion_index {
        None => AnimationStart::Default,
        Some(m) => AnimationStart::Tag { tag: ANY_TAG, motion: i32::try_from(m).unwrap_or(0) },
    }
}

/// 60 Hz game frame shown at `time_seconds`.
fn stage_frame_index(time_seconds: f32) -> i64 {
    (f64::from(time_seconds) * GAME_FRAMES_PER_SECOND_F64 + FRAME_INDEX_TOLERANCE).floor() as i64
}

/// The stage camera of one frame as `0x14b2c90` sets it: eye, target and the up vector with the
/// camera's roll.
#[derive(Debug, Clone, Copy)]
struct StageCamera {
    eye: [f32; 3],
    target: [f32; 3],
    up: [f32; 3],
}

/// `0x14b2c90`, the `Camera` (`6000001`) node update. The eye and target matrices start as
/// identity, take the world of the node the record links (`+0x44` / `+0x50`, by record id), then
/// the node's Moms write them (`MomMatrix` targets `1` / `2`); their translations plus the camera
/// node's own world translation (record `+0x2c == 0`) are the eye and target. The roll is param
/// slot `4` (seeded from record `+0` by the ctor, overwritten by `MomSendParam`), applied only
/// when the record roll is not negative. `previous` holds last frame's worlds for links that update
/// after the camera. No retail stage links a node and also writes the same matrix with a Mom.
fn resolve_stage_camera(scene: &AfncScene, evaluations: &[EvaluatedNode], animation_frame: &AnimationFrame, previous: Option<&[Option<Matrix4>]>) -> StageCamera {
    let world_now = |n: usize| evaluations.iter().find(|e| e.node_index == n).map(|e| e.world);
    let camera = evaluations.iter().find_map(|evaluated_node| match &scene.nodes[evaluated_node.node_index].kind {
        AfncNodeKind::Camera(specification) => Some((evaluated_node, specification)),
        _ => None,
    });
    if let Some((evaluated_node, specification)) = camera
        && let Some(out) = animation_frame.nodes.get(evaluated_node.node_index)
    {
        let linked = |l: animation_tracks::CameraLink| -> Matrix4 {
            if l.current {
                return world_now(l.node).unwrap_or(IDENTITY);
            }
            match previous {
                Some(p) => p.get(l.node).copied().flatten().unwrap_or(IDENTITY),
                // Without a previous frame (the first frame, or a nested pass) the current world is
                // read. On its very first frame the exe would see the anchor's unset world and a
                // degenerate look-at for one frame; holding the settled pose avoids that.
                None => world_now(l.node).unwrap_or(IDENTITY),
            }
        };
        let end = |k: usize| out.camera_link[k].map_or(out.camera[k], |l| matrix4_point(linked(l), [0.0; 3]));
        let offset = if specification.offset_flag == 0 { matrix4_point(evaluated_node.world, [0.0; 3]) } else { [0.0; 3] };
        let add = |a: [f32; 3]| [a[0] + offset[0], a[1] + offset[1], a[2] + offset[2]];
        let (mut eye, target) = (add(end(0)), add(end(1)));
        if distance2(eye, target) < COINCIDENT_CAMERA_DISTANCE_SQUARED {
            eye = [target[0], target[1], target[2] + COINCIDENT_EYE_OFFSET];
        }
        let roll = if specification.roll_degrees >= 0.0 { out.parameters[CAMERA_ROLL_PARAMETER].unwrap_or(specification.roll_degrees) } else { 0.0 };
        return StageCamera { eye, target, up: exe_camera_up(eye, target, roll) };
    }

    // Scenes without a `Camera` node: the eye/target anchors of the authoring convention.
    let mut eye: Option<[f32; 3]> = None;
    let mut target: Option<[f32; 3]> = None;
    for evaluated_node in evaluations {
        let node = &scene.nodes[evaluated_node.node_index];
        if node.node_type == node_type::CAMERA_ANCHOR && node.duration_or_tag == camera_anchor_tag::EYE && eye.is_none() {
            eye = Some(matrix4_point(evaluated_node.world, [0.0, 0.0, 0.0]));
        } else if node.node_type == node_type::CAMERA_ANCHOR && (node.duration_or_tag == camera_anchor_tag::TARGET || node.duration_or_tag == camera_anchor_tag::ALTERNATE_TARGET) && target.is_none() {
            target = Some(matrix4_point(evaluated_node.world, [0.0, 0.0, 0.0]));
        }
    }
    let mut e = eye.unwrap_or(scene.camera_eye);
    let t = target.unwrap_or(scene.camera_target);
    if distance2(e, t) < COINCIDENT_ANCHOR_DISTANCE_SQUARED {
        e = [t[0], t[1], t[2] + COINCIDENT_EYE_OFFSET];
    }
    StageCamera { eye: e, target: t, up: [0.0, 1.0, 0.0] }
}

fn distance2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

/// The camera's up vector (`0x14b2ff6` then the roll `0x450cb3`): a roll in degrees wraps once
/// past 360 and becomes a 16-bit angle (`x 182.04445`, truncated); a zero angle keeps world up.
/// Otherwise the basis is turned by the 16-bit yaw (`atan2(dx, dz)`) and pitch, then rolled, and
/// its Y axis is the up vector.
fn exe_camera_up(eye: [f32; 3], target: [f32; 3], roll_degrees: f32) -> [f32; 3] {
    let mut v = roll_degrees;
    if v > 360.0 {
        v -= ((v as i32) / 360) as f32 * 360.0;
    }
    let roll = (v * DEGREES_TO_ANGLE) as i32;
    if roll == 0 {
        return [0.0, 1.0, 0.0];
    }
    let d = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    let yaw = (d[0].atan2(d[2]) * RADIANS_TO_ANGLE) as i32;
    let pitch = (d[1].atan2((d[0] * d[0] + d[2] * d[2]).sqrt()) * -RADIANS_TO_ANGLE) as i32;
    let sine_cosine = |a: i32| (a as f32 * std::f32::consts::TAU / ANGLE_UNITS_PER_TURN).sin_cos();
    let linear = |p: [f32; 3], pa: f32, q: [f32; 3], qa: f32| [p[0] * pa + q[0] * qa, p[1] * pa + q[1] * qa, p[2] * pa + q[2] * qa];
    let (mut a, mut b, mut c) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    if yaw != 0 {
        let (s, co) = sine_cosine(yaw);
        (a, c) = (linear(a, co, c, -s), linear(c, co, a, s));
    }
    if pitch != 0 {
        let (s, co) = sine_cosine(pitch);
        b = linear(c, s, b, co);
    }
    let (s, co) = sine_cosine(roll);
    b = linear(b, co, a, -s);
    normalize(b)
}

#[expect(clippy::too_many_arguments, reason = "3D quad parameters")]
fn paint_3d_quad(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    specification: AfncQuad3DSpecification,
    blend_hint: u32,
    world: Matrix4,
    color: [f32; 4],
    uv_scroll: [f32; 2],
    uv_scale: [f32; 2],
    time_seconds: f32,
    translucent: bool,
    z_clip: Option<(f32, f32)>,
    animation_uv: Option<&animation_tracks::AnimationUv>,
) {
    if color[3] <= INVISIBLE_ALPHA {
        return;
    }
    let (texture, is_dxt1) = match specification.texture_index.and_then(|track_index| scene.dds(track_index)) {
        Some((t, dxt1)) => (Some(t), dxt1),
        None if specification.custom_vertices.is_some() => (None, false),
        None => return,
    };
    // Mom-driven nodes take texture 0's offset (`+0x50/+0x54`, applied as `uv + offset`); the
    // stateless path scrolls by the first `403` speed.
    let (uv_scale, delta_u, delta_v) = match animation_uv {
        Some(u) => ([1.0, 1.0], u.result[0].offset[0], u.result[0].offset[1]),
        None => (uv_scale, uv_scroll[0] * time_seconds * GAME_FRAMES_PER_SECOND, uv_scroll[1] * time_seconds * GAME_FRAMES_PER_SECOND),
    };
    let default_blend = if translucent && is_dxt1 { BlendMode::Additive } else { BlendMode::Alpha };
    let blend = resolve_blend_hint(blend_hint, default_blend);
    let depth = if !specification.horizontal {
        DepthMode::None
    } else if translucent || blend != BlendMode::Alpha {
        DepthMode::TestOnly
    } else {
        DepthMode::TestWrite
    };

    let (vertices, indices) = if let Some(quad_vertices) = specification.custom_vertices {
        let mut out = [Vertex::with_color([0.0; 3], [0.0; 2], [1.0; 4]); 4];
        for (i, v) in quad_vertices.iter().enumerate() {
            let mut vc = [
                v.color[0] * color[0],
                v.color[1] * color[1],
                v.color[2] * color[2],
                v.color[3] * color[3],
            ];
            if blend == BlendMode::Additive {
                vc = [vc[0] * vc[3], vc[1] * vc[3], vc[2] * vc[3], 1.0];
            }
            out[i] = Vertex::with_color(
                matrix4_point(world, v.position),
                [v.uv[0] * uv_scale[0] + delta_u, v.uv[1] * uv_scale[1] + delta_v],
                vc,
            );
        }
        (out, [0u32, 1, 2, 2, 1, 3])
    } else {
        let half_width = specification.width * 0.5;
        let hh = specification.height * 0.5;
        let corners = if specification.horizontal {
            [
                matrix4_point(world, [-half_width, 0.0, -hh]),
                matrix4_point(world, [half_width, 0.0, -hh]),
                matrix4_point(world, [half_width, 0.0, hh]),
                matrix4_point(world, [-half_width, 0.0, hh]),
            ]
        } else {
            [
                matrix4_point(world, [-half_width, hh, 0.0]),
                matrix4_point(world, [half_width, hh, 0.0]),
                matrix4_point(world, [half_width, -hh, 0.0]),
                matrix4_point(world, [-half_width, -hh, 0.0]),
            ]
        };
        let u1 = uv_scale[0] + delta_u;
        let v1 = uv_scale[1] + delta_v;
        (
            [
                Vertex::with_color(corners[0], [delta_u, delta_v], color),
                Vertex::with_color(corners[1], [u1, delta_v], color),
                Vertex::with_color(corners[2], [u1, v1], color),
                Vertex::with_color(corners[3], [delta_u, v1], color),
            ],
            [0u32, 1, 2, 0, 2, 3],
        )
    };

    if texture.is_none() || z_clip.is_some() || specification.custom_vertices.is_some() {
        let (eye, _) = framebuffer.active_camera_eye_target();
        framebuffer.draw_indexed_mesh_3d_with_options(
            &vertices,
            &indices,
            texture,
            specification.wrap,
            blend,
            depth,
            true,
            false,
            eye,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
    } else if let Some(t) = texture {
        framebuffer.draw_triangle_textured_depth(
            [vertices[indices[0] as usize], vertices[indices[1] as usize], vertices[indices[2] as usize]],
            t,
            specification.wrap,
            blend,
            depth,
            true,
        );
        framebuffer.draw_triangle_textured_depth(
            [vertices[indices[3] as usize], vertices[indices[4] as usize], vertices[indices[5] as usize]],
            t,
            specification.wrap,
            blend,
            depth,
            true,
        );
    }
}

fn build_stage_lights(scene: &AfncScene, evaluations: &[EvaluatedNode]) -> StageLights {
    let mut lights = StageLights {
        ambient: [0.0, 0.0, 0.0],
        ambient_lights: Vec::new(),
        parallel: Vec::new(),
        point: Vec::new(),
        hemisphere: Vec::new(),
        rim: Vec::new(),
        fog: Vec::new(),
    };

    for evaluated_node in evaluations {
        let AfncNodeKind::Light(kind) = scene.nodes[evaluated_node.node_index].kind else {
            continue;
        };
        let c = [evaluated_node.color[0], evaluated_node.color[1], evaluated_node.color[2]];
        let mask = evaluated_node.light_mask;
        match kind {
            AfncLightKind::Ambient => {
                lights.ambient_lights.push((c, mask));
                lights.ambient[0] = (lights.ambient[0] + c[0]).clamp(0.0, MAXIMUM_AMBIENT);
                lights.ambient[1] = (lights.ambient[1] + c[1]).clamp(0.0, MAXIMUM_AMBIENT);
                lights.ambient[2] = (lights.ambient[2] + c[2]).clamp(0.0, MAXIMUM_AMBIENT);
            }
            AfncLightKind::Parallel | AfncLightKind::ShadowParallel => {
                let direction = normalize(matrix4_direction(evaluated_node.world, [0.0, 0.0, -1.0]));
                lights.parallel.push(StageLightParallel { direction_to_light: direction, color: c, mask });
            }
            AfncLightKind::Point { start_radius, end_radius } => {
                let position = [evaluated_node.world[0][3], evaluated_node.world[1][3], evaluated_node.world[2][3]];
                lights.point.push(StageLightPoint { position, color: c, start_radius, end_radius, mask });
            }
            AfncLightKind::Hemisphere => {
                let up_direction = normalize(matrix4_direction(evaluated_node.world, [0.0, 1.0, 0.0]));
                let ground = [evaluated_node.color_secondary[0], evaluated_node.color_secondary[1], evaluated_node.color_secondary[2]];
                lights.hemisphere.push(StageLightHemisphere { up_direction, sky_color: c, ground_color: ground, mask });
            }
            AfncLightKind::Rim { power, intensity } => {
                lights.rim.push(StageLightRim {
                    color: c,
                    power,
                    intensity: (intensity * RIM_INTENSITY_SCALE).clamp(0.0, MAXIMUM_RIM_INTENSITY),
                    mask,
                });
            }
            AfncLightKind::Fog { mode, start, end, min_alpha, max_alpha } => {
                lights.fog.push(StageLightFog { mode, start, end, min_alpha, max_alpha, color: c, mask });
            }
            AfncLightKind::ReflectionMap { .. } | AfncLightKind::SphereEnvironmentMap { .. } => {}
        }
    }

    let has_any_light = !lights.ambient_lights.is_empty()
        || !lights.hemisphere.is_empty()
        || !lights.parallel.is_empty()
        || !lights.point.is_empty();
    if !has_any_light {
        lights.ambient = fallback_light::AMBIENT;
        lights.parallel.push(StageLightParallel {
            direction_to_light: normalize(fallback_light::DIRECTION),
            color: fallback_light::COLOR,
            mask: u32::MAX,
        });
    } else if lights.ambient_lights.is_empty() && lights.hemisphere.is_empty() {
        lights.ambient = fallback_light::AMBIENT_BESIDE_OTHER_LIGHTS;
    }
    lights
}

/// `SglSolid` draw: the mesh in node space, vertex colour the material colour (the refresher
/// writes it, times the cylinder's per-vertex alpha), textured by the first `300` resource.
fn paint_solid(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    specification: &AfncSolidSpecification,
    world: Matrix4,
    node_color: [f32; 4],
    animation_uv: Option<&animation_tracks::AnimationUv>,
) {
    // Mom-simulated nodes already carry the material colour.
    let color = if animation_uv.is_some() {
        node_color
    } else {
        let m = crate::afnc::unpack_rgba_u32(node.material.unwrap_or(OPAQUE_WHITE));
        [node_color[0] * m[0], node_color[1] * m[1], node_color[2] * m[2], node_color[3] * m[3]]
    };
    if color[3] <= 0.0 {
        return;
    }
    let Some(mesh) = solid::build(&specification.parameters) else { return };
    let texture = specification.texture_index.and_then(|t| scene.dds(t)).map(|(t, _)| t);
    let blend = resolve_blend_hint(node.blend_hint, BlendMode::Alpha);
    let result = animation_uv.map(|u| u.result[0]);
    let ring = specification.parameters.kind == RING_SOLID_KIND;
    let vertices: Vec<Vertex> = mesh
        .vertices
        .iter()
        .map(|v| {
            let mut uv = v.uv;
            if let Some(r) = result {
                if ring && r.rectangle_set {
                    uv = solid::ring_rectangle_uv(uv, r.rectangle);
                }
                uv = [uv[0] + r.offset[0], uv[1] + r.offset[1]];
            }
            let mut c = [color[0] * v.color[0], color[1] * v.color[1], color[2] * v.color[2], color[3] * v.color[3]];
            if blend == BlendMode::Additive {
                c = [c[0] * c[3], c[1] * c[3], c[2] * c[3], 1.0];
            }
            Vertex::with_color(matrix4_point(world, v.position), uv, c)
        })
        .collect();
    let indices = mesh.indices();
    let (eye, _) = framebuffer.active_camera_eye_target();
    framebuffer.draw_indexed_mesh_3d_with_options(
        &vertices,
        &indices,
        texture,
        specification.wrap,
        blend,
        DepthMode::TestOnly,
        true,
        false,
        eye,
        None,
        None,
        [0.0; 3],
        0.0,
    );
}

/// Material colour of a node as the exe's packed `0xAABBGGRR` (Mom-simulated nodes already
/// carry it in their colour).
fn node_material_u32(node: &AfncNode, node_color: [f32; 4], animation_uv: Option<&animation_tracks::AnimationUv>) -> u32 {
    let c = if animation_uv.is_some() {
        node_color
    } else {
        let m = crate::afnc::unpack_rgba_u32(node.material.unwrap_or(OPAQUE_WHITE));
        [node_color[0] * m[0], node_color[1] * m[1], node_color[2] * m[2], node_color[3] * m[3]]
    };
    c.iter().enumerate().fold(0, |accumulated, (i, v)| accumulated | (((v.clamp(0.0, 1.0) * 255.0).round() as u32) << (8 * i)))
}

/// `SglLocusBelt@star` / `SglLocusFlag` strip (renderer `0x14c8530`): primitive 3 (triangle
/// strip) without culling, blend from the record's blend hint, depth test off with flag
/// `0x20`, depth write off with `0x10`, colour writes limited to alpha (or none) with `0x80`.
fn paint_locus(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    evaluated_node: &EvaluatedNode,
    motion_index: Option<usize>,
    time_seconds: f32,
    eye: [f32; 3],
) {
    let (texture_index, wrap) = match &node.kind {
        AfncNodeKind::LocusBelt(s) => (s.texture_index, s.wrap),
        AfncNodeKind::LocusFlag(s) => (s.texture_index, s.wrap),
        _ => return,
    };
    if node.flags & node_flag::ALPHA_WRITES_ONLY != 0 {
        return;
    }
    let material = node_material_u32(node, evaluated_node.color, evaluated_node.uv.as_ref());
    let result = evaluated_node.uv.as_ref().map(|u| u.result[0]);
    let rectangle = result.and_then(|r| r.rectangle_set.then_some(r.rectangle));
    let offset = result.map_or([0.0; 2], |r| r.offset);
    let strip = locus_strip(scene, motion_index, evaluated_node.node_index, stage_frame_index(time_seconds), material, rectangle);
    if strip.len() < SHORTEST_LOCUS_STRIP {
        return;
    }
    let texture = animation_tracks::bound_texture(node, evaluated_node.uv.as_ref(), 0, texture_index).and_then(|t| scene.dds(t)).map(|(t, _)| t);
    let blend = resolve_blend_hint(node.blend_hint, BlendMode::Alpha);
    let depth = if node.flags & node_flag::NO_DEPTH_TEST != 0 {
        DepthMode::None
    } else if node.flags & node_flag::NO_DEPTH_WRITE != 0 {
        DepthMode::TestOnly
    } else {
        DepthMode::TestWrite
    };
    let vertices: Vec<Vertex> = strip
        .iter()
        .map(|v| {
            let mut c = crate::afnc::unpack_rgba_u32(v.color);
            if blend == BlendMode::Additive {
                c = [c[0] * c[3], c[1] * c[3], c[2] * c[3], 1.0];
            }
            Vertex::with_color(v.position, [v.uv[0] + offset[0], v.uv[1] + offset[1]], c)
        })
        .collect();
    let n = vertices.len() as u32;
    let indices: Vec<u32> = (0..n - 2).flat_map(|i| [i, i + 1, i + 2]).collect();
    framebuffer.draw_indexed_mesh_3d_with_options(&vertices, &indices, texture, wrap, blend, depth, true, false, eye, None, None, [0.0; 3], 0.0);
}

/// Trail runtime of one node, advanced one game frame at a time.
enum LocusRuntime {
    Belt(locus::BeltSimulation),
    Flag(locus::FlagSimulation),
}

/// Scene identity, motion index, node index.
type LocusKey = (usize, usize, Option<usize>, usize);

thread_local! {
    static LOCUS_SIMULATIONS: std::cell::RefCell<std::collections::HashMap<LocusKey, (i64, LocusRuntime)>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Strip of trail node `node_index` after the update of game frame `k`. The runtime is created at
/// frame 0 (the exe constructs stage nodes with the stage) and stepped through every frame
/// since, so seeking back replays from the start.
fn locus_strip(
    scene: &AfncScene,
    motion_index: Option<usize>,
    node_index: usize,
    k: i64,
    material: u32,
    rectangle: Option<[f32; 4]>,
) -> Vec<locus::StripVertex> {
    let key = (scene.uid as usize, scene.nodes.as_ptr() as usize, motion_index, node_index);
    let mut entry = LOCUS_SIMULATIONS.with(|c| c.borrow_mut().remove(&key)).filter(|(at, _)| *at <= k);
    if entry.is_none() {
        let fresh = match &scene.nodes[node_index].kind {
            AfncNodeKind::LocusBelt(s) => locus::BeltSimulation::new(s).map(LocusRuntime::Belt),
            AfncNodeKind::LocusFlag(s) => locus::FlagSimulation::new(s).map(LocusRuntime::Flag),
            _ => None,
        };
        entry = Some((BEFORE_FIRST_FRAME, match fresh {
            Some(f) => f,
            None => return Vec::new(),
        }));
    }
    let Some((mut at, mut simulation)) = entry else { return Vec::new() };
    while at < k {
        at += 1;
        let frame = stage_frame_at(scene, motion_index, at);
        let Some(world) = frame.0.iter().find(|(i, _)| *i == node_index).map(|(_, w)| *w) else { continue };
        match &mut simulation {
            LocusRuntime::Belt(b) => b.step(matrix4_point(world, [0.0; 3]), frame.1),
            LocusRuntime::Flag(f) => {
                let AfncNodeKind::LocusFlag(specification) = &scene.nodes[node_index].kind else { continue };
                let step = frame.3.iter().find(|(i, _)| *i == node_index).map_or(1.0, |(_, s)| *s);
                // Point transform `0x1514250` space 0: the end offset through the node's world.
                // Spaces 1..4 (other nodes, bones) do not occur in retail data.
                f.step(specification.ends.map(|e| matrix4_point(world, e.offset)), step, frame.1);
            }
        }
    }
    let out = match &simulation {
        LocusRuntime::Belt(b) => b.strip(material, rectangle),
        LocusRuntime::Flag(f) => f.strip(material, rectangle),
    };
    LOCUS_SIMULATIONS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > CACHED_LOCUS_LIMIT {
            c.clear();
        }
        c.insert(key, (at, simulation));
    });
    out
}

#[expect(clippy::too_many_arguments, reason = "3D SVO pass parameters")]
fn paint_svo_model(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    specification: &AfncModelSpecification,
    node_world: Matrix4,
    node_color: [f32; 4],
    light_group: u32,
    lights: &StageLights,
    post_grade: StagePostGrade,
    eye_position: [f32; 3],
    camera_right: [f32; 3],
    camera_up: [f32; 3],
    time_seconds: f32,
    pass: SvoPass,
    use_depth_buffer: bool,
    z_clip: Option<(f32, f32)>,
    animation_uv: Option<&animation_tracks::AnimationUv>,
    texture_swaps: &[animation_tracks::TextureSwap],
) {
    let Some(svo) = scene.svo(specification.svo_index) else {
        return;
    };
    // `ObjModel::update` (`chusanApp.exe:0x012f0110`): `EscMotion` (`400`) gates its layer on
    // flag `0x20` (`off`), while `EscMaterialMotion` (`402`) never checks `off`.
    let uvc_animation = model_clip(scene, &specification.uvc_animations, animation_uv.map(|u| u.motion[0]), time_seconds, true);
    let uvc_uv = model_clip(scene, &specification.uvc_uvs, animation_uv.map(|u| u.motion[1]), time_seconds, false);
    let override_textures: Vec<(&str, &GpuTexture)> =
        texture_swaps.iter().filter_map(|s| scene.dds(s.texture_index).map(|(texture, _)| (s.name.as_str(), texture))).collect();
    paint_svo_direct(
        framebuffer,
        svo,
        uvc_animation,
        uvc_uv,
        &override_textures,
        node.blend_hint,
        node_world,
        node_color,
        node.uv_scroll,
        node.uv_scale,
        node.uv1_scroll,
        node.uv1_scale,
        light_group,
        lights,
        post_grade,
        eye_position,
        camera_right,
        camera_up,
        time_seconds,
        pass,
        use_depth_buffer,
        z_clip,
        animation_uv,
    );
}

fn to_svo_texture_slot(
    texture: &GpuTexture,
    wrap: (lumina_graphics::dds::WrapMode, lumina_graphics::dds::WrapMode),
) -> gpui::SvoTexSlot {
    let mw = |w| match w {
        lumina_graphics::dds::WrapMode::Clamp => gpui::MeshWrap::Clamp,
        lumina_graphics::dds::WrapMode::Repeat => gpui::MeshWrap::Repeat,
        lumina_graphics::dds::WrapMode::MirroredRepeat => gpui::MeshWrap::Mirror,
    };
    gpui::SvoTexSlot {
        texture: Some(texture.mesh_texture()),
        wrap: [mw(wrap.0), mw(wrap.1)],
        max_lod: texture.mips().min(HIGHEST_MIP_LEVEL),
    }
}

fn stage_lights_to_gpu(lights: &StageLights, light_group: u32) -> gpui::SvoLightsGpu {
    let mut gpu = gpui::SvoLightsGpu::default();
    if let Some(h) = lights.hemisphere.iter().find(|h| (h.mask & light_group) != 0) {
        gpu.hemi_dir = [h.up_direction[0], h.up_direction[1], h.up_direction[2], 1.0];
        gpu.hemi_sky = [h.sky_color[0], h.sky_color[1], h.sky_color[2], 0.0];
        gpu.hemi_ground = [h.ground_color[0], h.ground_color[1], h.ground_color[2], 0.0];
        gpu.counts[gpu_count_slot::HEMISPHERE_MASK] = h.mask;
    }
    let mut p_count = 0usize;
    for l in &lights.parallel {
        if (l.mask & light_group) == 0 {
            continue;
        }
        if p_count >= GPU_PARALLEL_LIGHT_LIMIT {
            break;
        }
        gpu.parallel_dir[p_count] = [l.direction_to_light[0], l.direction_to_light[1], l.direction_to_light[2], 0.0];
        gpu.parallel_color[p_count] = [l.color[0], l.color[1], l.color[2], 0.0];
        gpu.parallel_masks[p_count] = l.mask;
        p_count += 1;
    }
    gpu.counts[gpu_count_slot::PARALLEL] = p_count as u32;

    let mut point_count = 0usize;
    for l in &lights.point {
        if (l.mask & light_group) == 0 {
            continue;
        }
        if point_count >= GPU_POINT_LIGHT_LIMIT {
            break;
        }
        let inverse_span = 1.0 / (l.end_radius - l.start_radius).max(SHORTEST_POINT_LIGHT_FALLOFF);
        gpu.point_pos_end[point_count] = [l.position[0], l.position[1], l.position[2], l.end_radius];
        gpu.point_color_invspan[point_count] = [l.color[0], l.color[1], l.color[2], inverse_span];
        gpu.point_masks[point_count] = l.mask;
        point_count += 1;
    }
    gpu.counts[gpu_count_slot::POINT] = point_count as u32;

    if let Some(r) = lights.rim.iter().find(|r| (r.mask & light_group) != 0) {
        gpu.rim_color_bias = [r.color[0], r.color[1], r.color[2], r.intensity];
        gpu.rim_power_enable = [r.power, 1.0, 0.0, 0.0];
        gpu.parallel_masks[RIM_MASK_SLOT] = r.mask;
    }

    if let Some(f) = lights.active_fog(light_group) {
        let span = f.end - f.start;
        let inverse_span = if span.abs() > SHORTEST_FOG_RANGE { 1.0 / span } else { 0.0 };
        gpu.counts[gpu_count_slot::FOG_MODE] = if f.mode == fog_mode::DREAMCAST { fog_mode::DREAMCAST } else { fog_mode::LINEAR };
        gpu.fog_color = [f.color[0], f.color[1], f.color[2], 1.0];
        gpu.fog_range = [f.end, inverse_span, f.min_alpha.clamp(0.0, 1.0), f.max_alpha.clamp(0.0, 1.0)];
        gpu.point_masks[FOG_MASK_SLOT] = f.mask;
    }
    gpu
}

#[expect(clippy::too_many_arguments, reason = "3D SVO mesh draw parameters")]
fn paint_svo_direct(
    framebuffer: &mut Framebuffer,
    svo: &SvoModel,
    uvc_animation: Option<(&UvcAnimation, UvcClock)>,
    uvc_uv: Option<(&UvcAnimation, UvcClock)>,
    override_textures: &[(&str, &GpuTexture)],
    blend_hint: u32,
    node_world: Matrix4,
    node_color: [f32; 4],
    uv_scroll: [f32; 2],
    uv_scale: [f32; 2],
    uv1_scroll: [f32; 2],
    uv1_scale: [f32; 2],
    light_group: u32,
    lights: &StageLights,
    post_grade: StagePostGrade,
    _eye_position: [f32; 3],
    _camera_right: [f32; 3],
    _camera_up: [f32; 3],
    time_seconds: f32,
    pass: SvoPass,
    use_depth_buffer: bool,
    z_clip: Option<(f32, f32)>,
    animation_uv: Option<&animation_tracks::AnimationUv>,
) {
    if node_color[3] <= INVISIBLE_ALPHA {
        return;
    }
    let classify_pass = |material: &crate::svo::SvoMaterial| -> (BlendMode, SvoPass) {
        let blend = resolve_blend_hint(blend_hint, material.blend);
        let is_transparent = !material.alpha_test
            && (material.is_translucent
                || blend != BlendMode::Alpha
                || node_color[3] < NEARLY_OPAQUE_ALPHA);
        let p = if !is_transparent {
            SvoPass::Opaque
        } else if matches!(blend, BlendMode::Additive | BlendMode::Subtract) {
            SvoPass::TranslucentAdditive
        } else {
            SvoPass::TranslucentAlpha
        };
        (blend, p)
    };

    if blend_hint == blend_hint::UNSPECIFIED && node_color[3] >= NEARLY_OPAQUE_ALPHA {
        let bit = match pass {
            SvoPass::Opaque => 1u8 << pass_bit::OPAQUE,
            SvoPass::TranslucentAlpha => 1u8 << pass_bit::ALPHA,
            SvoPass::TranslucentAdditive => 1u8 << pass_bit::ADDITIVE,
        };
        if (svo.pass_mask & bit) == 0 {
            return;
        }
    } else {
        let has_pass_batch = svo.nodes.iter().any(|n| {
            n.batches.iter().any(|&bi| {
                let Some(batch) = svo.batches.get(bi) else { return false };
                let Some(material) = svo.materials.get(batch.material_index) else { return false };
                classify_pass(material).1 == pass
            })
        });
        if !has_pass_batch {
            return;
        }
    }

    // Compute SVO node transforms in model-local space (`IDENTITY` root) so GPU skinning
    // stays in model-local space and `draw.model = node_world` preserves mirrored determinants.
    let mut scratch = std::mem::take(&mut framebuffer.svo_scratch);
    compute_svo_node_worlds_into(
        svo,
        IDENTITY,
        uvc_animation,
        &mut scratch.resolved,
        &mut scratch.world_matrices,
        &mut scratch.visible_flags,
    );

    let camera_index = framebuffer.push_svo_camera();
    let lights_index = framebuffer.push_svo_lights(stage_lights_to_gpu(lights, light_group));
    let active_fog = lights.active_fog(light_group).is_some();
    // Mom-driven models: texture slot `i` takes resource 0's layer `i` offset with scale 1
    // (`0x12f014e`); slots 0 and 1 are the two UV sets the material samples.
    let (uv_scale, uv1_scale, t403_offset, t403_offset1) = if let Some(u) = animation_uv {
        ([1.0; 2], [1.0; 2], u.slots[0], u.slots[1])
    } else {
        let frames = time_seconds * GAME_FRAMES_PER_SECOND;
        (uv_scale, uv1_scale, [uv_scroll[0] * frames, uv_scroll[1] * frames], [uv1_scroll[0] * frames, uv1_scroll[1] * frames])
    };

    let mut uploaded_bones: Option<(&[Option<usize>], u32, u32)> = None;
    let (z_clip_enabled, z_clip_min, z_clip_max) = match z_clip {
        Some((mn, mx)) => (true, mn, mx),
        None => (false, 0.0, 0.0),
    };

    for (ni, svo_node) in svo.nodes.iter().enumerate() {
        if svo_node.batches.is_empty() || !scratch.visible_flags[ni] {
            continue;
        }
        let local_m = scratch.world_matrices[ni];
        for &batch_index in &svo_node.batches {
            let Some(batch) = svo.batches.get(batch_index) else { continue };
            let Some(material) = svo.materials.get(batch.material_index) else { continue };
            let (blend, batch_pass) = classify_pass(material);
            if batch_pass != pass {
                continue;
            }
            let depth = if !use_depth_buffer {
                DepthMode::None
            } else if pass == SvoPass::Opaque {
                DepthMode::TestWrite
            } else {
                DepthMode::TestOnly
            };
            let uvc_offset = uvc_uv
                .map_or([0.0, 0.0], |(u, c)| c.sample_uv(u, &material.name, &material.texture_name));
            let uv_offset = [uvc_offset[0] + t403_offset[0], uvc_offset[1] + t403_offset[1]];
            let uvc_offset1 = uvc_uv
                .map_or([0.0, 0.0], |(u, c)| c.sample_uv(u, "", &material.texture1_name));
            let uv1_offset = [uvc_offset1[0] + t403_offset1[0], uvc_offset1[1] + t403_offset1[1]];

            let bone_palette: &[Option<usize>] = if batch.bone_palette.is_empty() {
                &svo.bone_node_indices
            } else {
                &batch.bone_palette
            };
            let use_skinning = batch.is_skinned && !bone_palette.is_empty();
            let (bone_offset, bone_count, model_matrix) = if use_skinning {
                let (bo, bc) = match uploaded_bones {
                    Some((prev_palette, bo, bc)) if prev_palette == bone_palette => (bo, bc),
                    _ => {
                        scratch.bone_gpu.clear();
                        scratch.bone_gpu.reserve(bone_palette.len());
                        for &option_ni in bone_palette {
                            let blend_mode = match option_ni {
                                None => IDENTITY,
                                Some(bni) => {
                                    let bw = scratch.world_matrices[bni];
                                    match svo.nodes[bni].inverse_bind {
                                        Some(inverse_bind) => matrix4_multiply(bw, inverse_bind),
                                        None => bw,
                                    }
                                }
                            };
                            scratch.bone_gpu.push(gpui::SvoBoneGpu {
                                rows: [blend_mode[0], blend_mode[1], blend_mode[2]],
                            });
                        }
                        let (bo, bc) = framebuffer.push_svo_bones(&scratch.bone_gpu);
                        uploaded_bones = Some((bone_palette, bo, bc));
                        (bo, bc)
                    }
                };
                (bo, bc, node_world)
            } else {
                (0, 0, matrix4_multiply(node_world, local_m))
            };

            // `MomModelTexChange` (`0x6f35c0`): a layer whose original file name equals the
            // swap's byte for byte draws the swapped resource.
            let layer = |i: usize, own| {
                let file = &material.layer_files[i];
                override_textures
                    .iter()
                    .find(|&&(name, _)| !file.is_empty() && name == file.as_str())
                    .map(|&(_, t)| t)
                    .or(own)
            };
            let texture = layer(texture_layer::BASE, material.texture.as_ref());
            let texture1 = layer(texture_layer::SECOND_BASE, material.texture1.as_ref());
            let texture_environment = layer(texture_layer::ENVIRONMENT, material.environment_texture.as_ref());
            let texture_specular = layer(texture_layer::SPECULAR, material.specular_texture.as_ref());
            let texture_incandescence = layer(texture_layer::INCANDESCENCE, material.incandescence_texture.as_ref());
            let texture_normal = layer(texture_layer::NORMAL, material.normal_texture.as_ref());
            let use_multi0 = texture1.is_some() && material.layer_blend != SvoLayerBlend::None;
            let use_incandescence = texture_incandescence.is_some() && material.incandescence_scale > INVISIBLE_INCANDESCENCE_SCALE;

            let mut flags = 0u32;
            if use_skinning {
                flags |= gpui::svo_flags::IS_SKINNED;
            }
            if material.use_vertex_color {
                flags |= gpui::svo_flags::USE_VERTEX_COLOR;
            } else if material.is_translucent {
                flags |= gpui::svo_flags::USE_VERTEX_ALPHA;
            }
            if texture.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_BASE;
            }
            if use_multi0 {
                flags |= gpui::svo_flags::HAS_TEX_MULTI0;
            }
            if texture_environment.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_ENV;
            }
            if texture_specular.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_SPECULAR;
            }
            if use_incandescence {
                flags |= gpui::svo_flags::HAS_TEX_INCAND;
            }
            if texture_normal.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_NORMAL;
            }
            if material.normal_compressed {
                flags |= gpui::svo_flags::NORMAL_DXT5NM;
            }
            if material.use_fresnel {
                flags |= gpui::svo_flags::USE_FRESNEL;
            }
            if material.rim_light_rate > INVISIBLE_RIM_LIGHT_RATE {
                flags |= gpui::svo_flags::USE_RIM_LIGHT;
            }
            if material.use_edge_alpha {
                flags |= gpui::svo_flags::USE_EDGE_ALPHA;
            }
            flags |= u32::from(material.specular_map_type & SPECULAR_MAP_TYPE_MASK) << gpui::svo_flags::SPEC_MAP_TYPE_SHIFT;
            if !post_grade.is_identity() && blend != BlendMode::Multiply {
                flags |= gpui::svo_flags::HAS_POST_GRADE;
            }
            if pass == SvoPass::Opaque && !material.alpha_test {
                flags |= gpui::svo_flags::OPAQUE_ALPHA_ONE;
            }

            let mut lighting_model: u8 = match material.lighting.model {
                lumina_graphics::raster::StageLightingModel::Constant => gpu_lighting_model::CONSTANT,
                lumina_graphics::raster::StageLightingModel::Lambert => gpu_lighting_model::LAMBERT,
                lumina_graphics::raster::StageLightingModel::Phong => gpu_lighting_model::PHONG,
                lumina_graphics::raster::StageLightingModel::HalfLambert => gpu_lighting_model::HALF_LAMBERT,
                lumina_graphics::raster::StageLightingModel::TwoSided => gpu_lighting_model::TWO_SIDED,
            };
            if texture_specular.is_some() && lighting_model == gpu_lighting_model::LAMBERT {
                lighting_model = gpu_lighting_model::PHONG;
            }

            // `0` is `gpu_lighting_model::CONSTANT`: no lighting at all.
            let group_ambient = if lighting_model != 0 {
                lights.ambient_for_group(light_group, material.lighting.additive)
            } else {
                [0.0; 3]
            };
            let ambient = [
                group_ambient[0] + material.lighting.ambient[0],
                group_ambient[1] + material.lighting.ambient[1],
                group_ambient[2] + material.lighting.ambient[2],
            ];
            let specular = if texture_specular.is_some()
                && material.lighting.specular[0] + material.lighting.specular[1] + material.lighting.specular[2] <= BLACK_SPECULAR_SUM
            {
                SPECULAR_MAP_DEFAULT_COLOR
            } else {
                material.lighting.specular
            };

            let cull = if material.cull_back && !material.transparent_double_side {
                let m = model_matrix;
                let determinant = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
                    - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                    + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
                if determinant < 0.0 {
                    gpui::SvoCullMode::Front
                } else {
                    gpui::SvoCullMode::Back
                }
            } else {
                gpui::SvoCullMode::None
            };

            framebuffer.push_svo_draw(gpui::SvoDraw {
                mesh: std::sync::Arc::clone(&batch.gpu_mesh),
                camera_idx: camera_index,
                lights_idx: lights_index,
                bone_offset,
                bone_count,
                model: model_matrix,
                uv0_xform: [uv_scale[0], uv_scale[1], uv_offset[0], uv_offset[1]],
                uv1_xform: [uv1_scale[0], uv1_scale[1], uv1_offset[0], uv1_offset[1]],
                diffuse_color: [
                    material.lighting.diffuse[0] * node_color[0],
                    material.lighting.diffuse[1] * node_color[1],
                    material.lighting.diffuse[2] * node_color[2],
                    material.lighting.diffuse[3] * node_color[3],
                ],
                specular_shininess: [specular[0], specular[1], specular[2], material.lighting.shininess],
                emissive_rim: [
                    material.lighting.emissive[0],
                    material.lighting.emissive[1],
                    material.lighting.emissive[2],
                    material.rim_light_rate,
                ],
                mat_ambient_normal: [ambient[0], ambient[1], ambient[2], material.normal_scale],
                fresnel: [
                    material.fresnel_scale,
                    material.fresnel_bias,
                    material.fresnel_power,
                    post_grade.environment_strength,
                ],
                alpha_clip_fog: [
                    if material.alpha_test { material.alpha_reference } else { NO_ALPHA_TEST },
                    z_clip_min,
                    if z_clip_enabled { 1.0 } else { 0.0 },
                    if active_fog { 1.0 } else { 0.0 },
                ],
                post_grade_tint: [
                    post_grade.tint[0],
                    post_grade.tint[1],
                    post_grade.tint[2],
                    post_grade.saturation,
                ],
                post_grade_adj: [
                    post_grade.brightness - 0.5,
                    post_grade.contrast,
                    post_grade.gamma,
                    post_grade.power,
                ],
                edge_alpha_sb: [
                    material.edge_alpha_scale,
                    material.edge_alpha_bias,
                    z_clip_max,
                    material.edge_alpha_power,
                ],
                bloom_lift: post_grade.bloom_lift,
                blend: blend.mesh_with_depth(depth),
                cull,
                flags,
                lighting_model: u32::from(lighting_model),
                layer_blend_fn: material.layer_blend_fn,
                layer_blend_src: material.layer_blend_source,
                layer_blend_dst: material.layer_blend_destination,
                light_group: light_group.trailing_zeros().min(255) as u8,
                light_mask: light_group,
                tex_base: texture.map(|t| to_svo_texture_slot(t, material.wrap)).unwrap_or_default(),
                tex_multi0: if use_multi0 {
                    texture1.map(|t| to_svo_texture_slot(t, material.wrap1)).unwrap_or_default()
                } else {
                    gpui::SvoTexSlot::default()
                },
                tex_normal: texture_normal.map(|t| to_svo_texture_slot(t, material.normal_wrap)).unwrap_or_default(),
                tex_specular: texture_specular.map(|t| to_svo_texture_slot(t, material.specular_wrap)).unwrap_or_default(),
                tex_env: texture_environment.map(|t| to_svo_texture_slot(t, material.environment_wrap)).unwrap_or_default(),
                tex_incand: if use_incandescence {
                    texture_incandescence.map(|t| to_svo_texture_slot(t, material.incandescence_wrap)).unwrap_or_default()
                } else {
                    gpui::SvoTexSlot::default()
                },
            });
        }
    }
    framebuffer.svo_scratch = scratch;
}

/// Where a model's uvc clip is read.
#[derive(Debug, Clone, Copy)]
enum UvcClock {
    /// No Mom frame: the clip loops on the node clock (seconds).
    Looping(f32),
    /// The `EscMotion` layer's frame (`UvcAnimation::layer_frame`).
    Frame(f32),
}

impl UvcClock {
    fn sample_transform(self, u: &UvcAnimation, name: &str) -> Option<crate::uvc::UvcNodeSample> {
        match self {
            Self::Looping(t) => u.sample_node_transform(name, t),
            Self::Frame(f) => u.sample_node_transform_at_frame(name, f),
        }
    }

    fn sample_uv(self, u: &UvcAnimation, material: &str, texture: &str) -> [f32; 2] {
        match self {
            Self::Looping(t) => u.sample_uv_offset(material, texture, t),
            Self::Frame(f) => u.sample_uv_offset_at_frame(material, texture, f),
        }
    }
}

/// The clip a model's `400` (or `402`) layer plays. With a Mom frame (`clock` is `Some`) it
/// is the exe's (`0x012f0110`): `400` (`respect_off = true`) disables its layer while `off` is
/// set, whereas `402` (`respect_off = false`) ignores `off`. Without a Mom frame, the first
/// resource loops on the node clock.
#[allow(clippy::option_option, reason = "no Mom frame, a frame without the modifier, a clock")]
fn model_clip<'a>(
    scene: &'a AfncScene,
    list: &[Option<usize>],
    clock: Option<Option<animation_tracks::EscapeClock>>,
    time_seconds: f32,
    respect_off: bool,
) -> Option<(&'a UvcAnimation, UvcClock)> {
    let Some(clock) = clock else {
        return list.first().copied().flatten().and_then(|i| scene.uvc(i)).map(|u| (u.as_ref(), UvcClock::Looping(time_seconds)));
    };
    let c = clock.filter(|c| !respect_off || !c.off)?;
    let u = list.get(c.motion.checked_rem(list.len())?).copied().flatten().and_then(|i| scene.uvc(i))?;
    Some((u.as_ref(), UvcClock::Frame(u.layer_frame(c.time))))
}

fn compute_svo_node_worlds_into(
    svo: &SvoModel,
    root_world: Matrix4,
    uvc_animation: Option<(&crate::uvc::UvcAnimation, UvcClock)>,
    resolved: &mut Vec<Option<(Matrix4, bool)>>,
    matrices: &mut Vec<Matrix4>,
    clamped_visibility: &mut Vec<bool>,
) {
    fn resolve(
        index: usize,
        svo: &SvoModel,
        root_world: Matrix4,
        uvc_animation: Option<(&crate::uvc::UvcAnimation, UvcClock)>,
        resolved: &mut [Option<(Matrix4, bool)>],
        depth: usize,
    ) -> (Matrix4, bool) {
        if let Some(m) = resolved[index] {
            return m;
        }
        if depth > MAXIMUM_NODE_DEPTH {
            return (root_world, true);
        }
        let node = &svo.nodes[index];
        let sample = uvc_animation.and_then(|(u, c)| c.sample_transform(u, &node.name));
        let t = sample.and_then(|s| s.translation).unwrap_or(node.translation);
        let scale = sample.and_then(|s| s.scale).unwrap_or(node.scale);
        let local = if let Some(q) = sample.and_then(|s| s.rotation_quaternion) {
            matrix4_from_translation_quaternion_scale(t, q, scale)
        } else if let Some(e) = sample.and_then(|s| s.rotation_euler) {
            matrix4_transform(t, e, scale)
        } else if let Some(q) = node.quaternion {
            matrix4_from_translation_quaternion_scale(t, q, scale)
        } else {
            matrix4_transform(t, node.rotation, scale)
        };
        let self_visibility = sample.is_none_or(|s| s.visible);
        let (parent_m, parent_visibility) = match node.parent {
            Some(p) if p < svo.nodes.len() && p != index => {
                resolve(p, svo, root_world, uvc_animation, resolved, depth + 1)
            }
            _ => (root_world, true),
        };
        let resolved_node = (matrix4_multiply(parent_m, local), parent_visibility && self_visibility);
        resolved[index] = Some(resolved_node);
        resolved_node
    }

    let n = svo.nodes.len();
    resolved.clear();
    resolved.resize(n, None);
    for i in 0..n {
        let _ = resolve(i, svo, root_world, uvc_animation, resolved, 0);
    }
    matrices.clear();
    matrices.reserve(n);
    clamped_visibility.clear();
    clamped_visibility.reserve(n);
    for entry in resolved.iter().copied() {
        let (m, v) = entry.unwrap_or((root_world, true));
        matrices.push(m);
        clamped_visibility.push(v);
    }
}

fn paint_2d_sprite(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    specification: AfncSpriteSpecification,
    world: Matrix4,
    color: [f32; 4],
    time_seconds: f32,
    animation_uv: Option<&animation_tracks::AnimationUv>,
) {
    let Some(track_index) = specification.texture_index else { return };
    let Some((texture, is_dxt1)) = scene.dds(track_index) else { return };
    if color[3] <= INVISIBLE_ALPHA {
        return;
    }

    let fw = framebuffer.width as f32;
    let fh = framebuffer.height as f32;
    let default_blend = if is_dxt1 && !specification.is_fullscreen_background { BlendMode::Additive } else { BlendMode::Alpha };
    let blend = resolve_blend_hint(node.blend_hint, default_blend);

    if node.node_type == node_type::FULLSCREEN_SPRITE || (specification.is_fullscreen_background && specification.width >= FULLSCREEN_MINIMUM_WIDTH && specification.height >= FULLSCREEN_MINIMUM_HEIGHT) {
        let (u0, v0, u1, v1) = if let Some(u) = animation_uv {
            // Texture 0's rect once a Mom set it, times the data scale (`+0x20/+0x24`), plus its
            // offset.
            let t = &u.result[0];
            let [a, b, c, d] = if t.rectangle_set { t.rectangle } else { [0.0, 0.0, 1.0, 1.0] };
            let [su, sv] = node.uv_scale;
            (a * su + t.offset[0], b * sv + t.offset[1], c * su + t.offset[0], d * sv + t.offset[1])
        } else {
            let frames = time_seconds * GAME_FRAMES_PER_SECOND;
            let (fu0, fv0, fu1, fv1) = evaluate_flipbook_uv(specification.flipbook, time_seconds);
            (
                fu0 * node.uv_scale[0] + node.uv_scroll[0] * frames,
                fv0 * node.uv_scale[1] + node.uv_scroll[1] * frames,
                fu1 * node.uv_scale[0] + node.uv_scroll[0] * frames,
                fv1 * node.uv_scale[1] + node.uv_scroll[1] * frames,
            )
        };
        framebuffer.blit_2d_quad(
            [[0.0, 0.0], [fw, 0.0], [fw, fh], [0.0, fh]],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            texture,
            specification.wrap,
            color,
            blend,
        );
        return;
    }

    let sx = fw / SCREEN_WIDTH;
    let sy = fh / SCREEN_HEIGHT;
    let tx = world[0][3];
    let ty = world[1][3];
    let scale_x = (world[0][0] * world[0][0] + world[1][0] * world[1][0]).sqrt().max(SMALLEST_SPRITE_SCALE);
    let scale_y = (world[0][1] * world[0][1] + world[1][1] * world[1][1]).sqrt().max(SMALLEST_SPRITE_SCALE);
    let w_px = specification.width * scale_x * sx;
    let h_px = specification.height * scale_y * sy;
    let destination_x = (specification.x + tx + specification.width * 0.5 * (1.0 - scale_x)) * sx;
    let destination_y = (specification.y + ty + specification.height * 0.5 * (1.0 - scale_y)) * sy;

    if let Some(u) = animation_uv {
        // `Sgl2DPrimitive` UV mode 0 (`0x1524c34`, the only mode in the data): texture 0's rect,
        // seeded from the data rect by the ctor and rewritten by `401`/`402`, becomes the vertex
        // UVs (v0 `(u0, v0)`, v1 `(u0, v1)`, v2 `(u1, v0)`, v3 `(u1, v1)`). The offset is added
        // as on models; its sprite consumer is unverified.
        let t = &u.result[0];
        let [a, b, c, d] = t.rectangle;
        let [ou, ov] = t.offset;
        #[allow(clippy::float_cmp, reason = "the untouched data rect, exactly")]
        let identity = t.rectangle == [0.0, 0.0, 1.0, 1.0] && t.offset == [0.0, 0.0];
        if !identity || matches!(blend, BlendMode::Subtract | BlendMode::Multiply) {
            framebuffer.blit_2d_quad(
                [
                    [destination_x, destination_y],
                    [destination_x + w_px, destination_y],
                    [destination_x + w_px, destination_y + h_px],
                    [destination_x, destination_y + h_px],
                ],
                [[a + ou, b + ov], [c + ou, b + ov], [c + ou, d + ov], [a + ou, d + ov]],
                texture,
                specification.wrap,
                color,
                blend,
            );
            return;
        }
        let tw = texture.width as f32;
        let th = texture.height as f32;
        framebuffer.blit_2d_sprite(texture, (0.5, 0.5, (tw - 1.0).max(1.0), (th - 1.0).max(1.0)), (destination_x, destination_y, w_px, h_px), color, blend);
        return;
    }

    let frames = time_seconds * GAME_FRAMES_PER_SECOND;
    let (fu0, fv0, fu1, fv1) = evaluate_flipbook_uv(specification.flipbook, time_seconds);
    let [ru0, rv0, ru1, rv1] = specification.uv_rectangle;
    let has_uv_rectangle = (ru0 - 0.0).abs() > IDENTITY_UV_TOLERANCE
        || (rv0 - 0.0).abs() > IDENTITY_UV_TOLERANCE
        || (ru1 - 1.0).abs() > IDENTITY_UV_TOLERANCE
        || (rv1 - 1.0).abs() > IDENTITY_UV_TOLERANCE;
    let has_uv_animation = has_uv_rectangle
        || node.uv_scroll[0].abs() > STILL_UV_SCROLL
        || node.uv_scroll[1].abs() > STILL_UV_SCROLL
        || (node.uv_scale[0] - 1.0).abs() > IDENTITY_UV_TOLERANCE
        || (node.uv_scale[1] - 1.0).abs() > IDENTITY_UV_TOLERANCE;
    if has_uv_animation || matches!(blend, BlendMode::Subtract | BlendMode::Multiply) {
        let su0 = fu0 + (fu1 - fu0) * ru0;
        let sv0 = fv0 + (fv1 - fv0) * rv0;
        let su1 = fu0 + (fu1 - fu0) * ru1;
        let sv1 = fv0 + (fv1 - fv0) * rv1;
        let u0 = su0 * node.uv_scale[0] + node.uv_scroll[0] * frames;
        let v0 = sv0 * node.uv_scale[1] + node.uv_scroll[1] * frames;
        let u1 = su1 * node.uv_scale[0] + node.uv_scroll[0] * frames;
        let v1 = sv1 * node.uv_scale[1] + node.uv_scroll[1] * frames;
        framebuffer.blit_2d_quad(
            [
                [destination_x, destination_y],
                [destination_x + w_px, destination_y],
                [destination_x + w_px, destination_y + h_px],
                [destination_x, destination_y + h_px],
            ],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            texture,
            specification.wrap,
            color,
            blend,
        );
        return;
    }
    let tw = texture.width as f32;
    let th = texture.height as f32;
    let source = (fu0 * tw + 0.5, fv0 * th + 0.5, ((fu1 - fu0) * tw - 1.0).max(1.0), ((fv1 - fv0) * th - 1.0).max(1.0));
    framebuffer.blit_2d_sprite(texture, source, (destination_x, destination_y, w_px, h_px), color, blend);
}

fn evaluate_flipbook_uv(flipbook: Option<crate::afnc::AfncFlipbook>, time_seconds: f32) -> (f32, f32, f32, f32) {
    let Some(flip) = flipbook else {
        return (0.0, 0.0, 1.0, 1.0);
    };
    let total = flip.frame_count.max(1);
    let cell_duration = (flip.frames_per_cell.max(1.0)) / GAME_FRAMES_PER_SECOND;
    let index = flip.first_index + (((time_seconds / cell_duration).floor() as u32) % total);
    let columns = flip.columns.max(1);
    let rows = flip.rows.max(1);
    let column = index % columns;
    let row = (index / columns) % rows;
    let delta_u = 1.0 / columns as f32;
    let delta_v = 1.0 / rows as f32;
    (column as f32 * delta_u, row as f32 * delta_v, (column + 1) as f32 * delta_u, (row + 1) as f32 * delta_v)
}

#[expect(clippy::too_many_arguments, reason = "3D particle emitter state")]
fn paint_3d_particles(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    specification: &AfncParticleSpecification,
    world: Matrix4,
    node_color: [f32; 4],
    eye: [f32; 3],
    camera_right: [f32; 3],
    camera_up: [f32; 3],
    time_seconds: f32,
    step: f32,
    birth_world: Option<&dyn Fn(i64) -> Matrix4>,
    stage: bool,
    motion_index: Option<usize>,
    node_index: usize,
    camera_at: Option<&dyn Fn(i64) -> StageCamera>,
) {
    let Some(track_index) = specification.texture_index else { return };
    let Some((texture, is_dxt1)) = scene.dds(track_index) else { return };
    if let Some(parameters) = specification.sgl3d.as_deref() {
        paint_sgl3d(framebuffer, scene, node, specification, parameters, texture, is_dxt1, world, node_color, (eye, camera_right, camera_up), time_seconds, step, birth_world, camera_at, stage, (motion_index, node_index));
        return;
    }
    paint_emitter(framebuffer, node, specification, texture, is_dxt1, world, node_color, eye, camera_right, camera_up, time_seconds, step, birth_world, stage);
}

/// `SglParticle2` (`t=205`) emitter drawn through [`particle3d::sgl3d_quads`], the exe-exact CPU sim
/// stepped once per 60 Hz game frame by the node's `TimeRate` step; quads face the camera.
#[allow(clippy::too_many_arguments, reason = "3D emitter render state")]
fn paint_sgl3d(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    specification: &AfncParticleSpecification,
    parameters: &particle3d::Sgl3DParameters,
    texture: &lumina_graphics::raster::GpuTexture,
    is_dxt1: bool,
    world: Matrix4,
    node_color: [f32; 4],
    (eye, camera_right, camera_up): ([f32; 3], [f32; 3], [f32; 3]),
    time_seconds: f32,
    step: f32,
    world_at: Option<&dyn Fn(i64) -> Matrix4>,
    camera_at: Option<&dyn Fn(i64) -> StageCamera>,
    stage: bool,
    (motion_index, node_index): (Option<usize>, usize),
) {
    let byte = |v: f32| u32::from((v.clamp(0.0, 1.0) * 255.0).round() as u8);
    let abgr = (byte(node_color[3]) << 24) | (byte(node_color[2]) << 16) | (byte(node_color[1]) << 8) | byte(node_color[0]);
    // `time_seconds` is the node clock; dividing by its per-frame step gives the 60 Hz game frame.
    let view_at = camera_at.map(|camera| {
        move |k: i64| {
            let c = camera(k);
            let (right, up) = camera_basis_up(c.eye, c.target, c.up);
            particle3d::Sgl3DView { eye: c.eye, right, up, fov_degrees: scene.camera_fov }
        }
    });
    let game_frames = if step > SMALLEST_FRAME_STEP { time_seconds * GAME_FRAMES_PER_SECOND / step } else { time_seconds * GAME_FRAMES_PER_SECOND };
    let frame = particle3d::Sgl3DFrame {
        key: (scene.uid as usize, scene.nodes.as_ptr() as usize, motion_index.unwrap_or(usize::MAX), node_index),
        seed: u64::from(hash_u32(node.index ^ PARTICLE_SEED_MASK)) | (u64::from(hash_u32(node_index as u32)) << 32),
        frame: game_frames.floor() as i64,
        delta_time: step,
        world: &world,
        world_at,
        view: particle3d::Sgl3DView { eye, right: camera_right, up: camera_up, fov_degrees: scene.camera_fov },
        view_at: view_at.as_ref().map(|f| f as &dyn Fn(i64) -> particle3d::Sgl3DView),
        node_color: abgr,
    };
    let mut quads = Vec::new();
    particle3d::sgl3d_quads(parameters, &frame, &mut quads);
    if quads.is_empty() {
        return;
    }
    let blend = resolve_blend_hint(node.blend_hint, particle_blend(is_dxt1, !stage));
    let depth = if stage { DepthMode::TestOnly } else { DepthMode::None };
    for q in &quads {
        let ch = |s: u32| ((q.color >> s) & 0xff) as f32 / 255.0;
        let c = [ch(0), ch(8), ch(16), ch(24)];
        let vc = if blend == BlendMode::Additive { [c[0] * c[3], c[1] * c[3], c[2] * c[3], 1.0] } else { c };
        let v = |i: usize| Vertex::with_color(q.corners[i], q.uv[i], vc);
        let (top_left, bottom_left, top_right, bottom_right) = (v(0), v(1), v(2), v(3));
        framebuffer.draw_triangle_textured_depth([top_left, bottom_left, top_right], texture, specification.wrap, blend, depth, true);
        framebuffer.draw_triangle_textured_depth([top_right, bottom_left, bottom_right], texture, specification.wrap, blend, depth, true);
    }
}

/// Node-clock frames per 60 Hz game frame of an eval node: its cascaded `TimeRate`.
fn stage_frame_step(local_time: f32, time_seconds: f32) -> f32 {
    if time_seconds.abs() > SCENE_START_SECONDS { local_time / time_seconds } else { 1.0 }
}

/// Stage frame key: scene identity, motion index, 60 Hz game frame.
type BirthKey = (usize, usize, Option<usize>, i64);
/// One game frame of a stage: the world matrices of its history-dependent particle and trail
/// nodes, the camera eye and target, and the clock step of each trail node.
type BirthWorlds = std::rc::Rc<(Vec<(usize, Matrix4)>, [f32; 3], StageCamera, Vec<(usize, f32)>)>;

thread_local! {
    static STAGE_BIRTH_CACHE: std::cell::RefCell<std::collections::HashMap<BirthKey, BirthWorlds>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// World matrix of world-space particle node `node_index` at 60 Hz game frame `k`, which the exe
/// captures per particle when it is spawned (`0x6ccbe0`). Frames are evaluated once and cached.
fn stage_particle_world_at(scene: &AfncScene, motion_index: Option<usize>, node_index: usize, k: i64, fallback: Matrix4) -> Matrix4 {
    stage_frame_at(scene, motion_index, k).0.iter().find(|(i, _)| *i == node_index).map_or(fallback, |(_, w)| *w)
}

/// Stage camera at 60 Hz game frame `k`.
fn stage_camera_at(scene: &AfncScene, motion_index: Option<usize>, k: i64) -> StageCamera {
    stage_frame_at(scene, motion_index, k).2
}

fn stage_frame_at(scene: &AfncScene, motion_index: Option<usize>, k: i64) -> BirthWorlds {
    let key = (scene.uid as usize, scene.nodes.as_ptr() as usize, motion_index, k);
    let cached = STAGE_BIRTH_CACHE.with(|c| c.borrow().get(&key).cloned());
    cached.unwrap_or_else(|| {
        let t = k as f32 / GAME_FRAMES_PER_SECOND;
        let (evaluations, _, camera) = collect_stage_evaluations(scene, IDENTITY, [1.0; 3], t, stage_animation_start(motion_index), k, true);
        let worlds: Vec<(usize, Matrix4)> = evaluations
            .iter()
            .filter(|e| match &scene.nodes[e.node_index].kind {
                AfncNodeKind::Particle(s) => {
                    s.basic.as_deref().is_some_and(particle::BasicParticleParameters::world_space)
                        || s.sgl3d.as_deref().is_some_and(particle3d::Sgl3DParameters::needs_world_history)
                }
                AfncNodeKind::LocusBelt(_) | AfncNodeKind::LocusFlag(_) => true,
                _ => false,
            })
            .map(|e| (e.node_index, e.world))
            .collect();
        let steps: Vec<(usize, f32)> = evaluations
            .iter()
            .filter(|e| matches!(scene.nodes[e.node_index].kind, AfncNodeKind::LocusFlag(_)))
            .map(|e| (e.node_index, e.step.unwrap_or_else(|| stage_frame_step(e.local_time, t))))
            .collect();
        let rc = std::rc::Rc::new((worlds, camera.eye, camera, steps));
        STAGE_BIRTH_CACHE.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() > CACHED_STAGE_FRAME_LIMIT {
                c.retain(|kk, _| (kk.3 - k).abs() <= KEPT_STAGE_FRAME_DISTANCE);
            }
            c.insert(key, std::rc::Rc::clone(&rc));
        });
        rc
    })
}

/// `SglBasicParticle@star` emitter drawn through [`particle::emit_basic_particles`], the CPU port of
/// `ParticleSystem.h` fed with the exe's seed tables, emission windows and ring buffer.
#[allow(clippy::too_many_arguments, reason = "particle emitter render state")]
fn paint_emitter(
    framebuffer: &mut Framebuffer,
    node: &AfncNode,
    specification: &AfncParticleSpecification,
    texture: &lumina_graphics::raster::GpuTexture,
    is_dxt1: bool,
    world: Matrix4,
    node_color: [f32; 4],
    eye: [f32; 3],
    camera_right: [f32; 3],
    camera_up: [f32; 3],
    time_seconds: f32,
    step: f32,
    birth_world: Option<&dyn Fn(i64) -> Matrix4>,
    stage: bool,
) {
    let Some(parameters) = specification.basic.as_deref() else { return };
    if node_color[3] <= 0.0 {
        return;
    }
    let view = particle::ParticleView { eye, right: camera_right, up: camera_up };
    let mut quads = Vec::new();
    particle::emit_basic_particles(parameters, world, node_color, time_seconds * GAME_FRAMES_PER_SECOND, step, birth_world, &view, &mut quads);
    if quads.is_empty() {
        return;
    }
    let blend = resolve_blend_hint(node.blend_hint, particle_blend(is_dxt1, !stage));
    let depth = if stage { DepthMode::TestOnly } else { DepthMode::None };
    for q in &quads {
        // D3D9 clamps the interpolated `COLOR0` to `[0, 1]`.
        let c = q.color.map(|v| v.clamp(0.0, 1.0));
        let vc = if blend == BlendMode::Additive { [c[0] * c[3], c[1] * c[3], c[2] * c[3], 1.0] } else { c };
        let v = |i: usize| Vertex::with_color(q.position[i], q.uv[i], vc);
        let (v0, v1, v2, v3) = (v(0), v(1), v(2), v(3));
        framebuffer.draw_triangle_textured_depth([v0, v1, v3], texture, specification.wrap, blend, depth, true);
        framebuffer.draw_triangle_textured_depth([v0, v3, v2], texture, specification.wrap, blend, depth, true);
    }
}

/// `Sgl2DParticle2` (`t=209`) emitter drawn through [`particle2d::sgl2d_quads`], the exe-exact CPU
/// sim stepped once per 60 Hz game frame by the node's `TimeRate` step in 1920x1080 screen pixels.
#[allow(clippy::too_many_arguments, reason = "2D emitter render state")]
fn paint_2d_particles(
    framebuffer: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    specification: &AfncParticleSpecification,
    world: Matrix4,
    node_color: [f32; 4],
    time_seconds: f32,
    step: f32,
    motion_index: Option<usize>,
    node_index: usize,
) {
    let Some(parameters) = specification.sgl2d.as_deref() else { return };
    let Some(track_index) = specification.texture_index else { return };
    let Some((texture, is_dxt1)) = scene.dds(track_index) else { return };
    let byte = |v: f32| u32::from((v.clamp(0.0, 1.0) * 255.0).round() as u8);
    let abgr = (byte(node_color[3]) << 24) | (byte(node_color[2]) << 16) | (byte(node_color[1]) << 8) | byte(node_color[0]);
    let frame = Sgl2DFrame {
        key: (scene.uid as usize, scene.nodes.as_ptr() as usize, motion_index.unwrap_or(usize::MAX), node_index),
        seed: u64::from(hash_u32(node.index ^ PARTICLE_SEED_MASK)) | (u64::from(hash_u32(node_index as u32)) << 32),
        frame: (time_seconds * GAME_FRAMES_PER_SECOND).floor() as i64,
        delta_time: step,
        world: &world,
        node_color: abgr,
    };
    let mut quads = Vec::new();
    particle2d::sgl2d_quads(parameters, &frame, &mut quads);
    if quads.is_empty() {
        return;
    }
    let sx = framebuffer.width as f32 / SCREEN_WIDTH;
    let sy = framebuffer.height as f32 / SCREEN_HEIGHT;
    let blend = resolve_blend_hint(node.blend_hint, particle_blend(is_dxt1, false));
    for q in &quads {
        let ch = |s: u32| ((q.color >> s) & 0xff) as f32 / 255.0;
        let tint = [ch(0), ch(8), ch(16), ch(24)];
        let points = q.corners.map(|[x, y]| [x * sx, y * sy]);
        framebuffer.blit_2d_quad(points, q.uv, texture, specification.wrap, tint, blend);
    }
}

fn billboard_quad(
    center: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    half_width: f32,
    half_height: f32,
    uv: (f32, f32, f32, f32),
    color: [f32; 4],
) -> [Vertex; 4] {
    let (u0, v0, u1, v1) = uv;
    let corner = |sx: f32, sy: f32, u: f32, v: f32| Vertex::with_color(
        [
            center[0] + right[0] * sx * half_width + up[0] * sy * half_height,
            center[1] + right[1] * sx * half_width + up[1] * sy * half_height,
            center[2] + right[2] * sx * half_width + up[2] * sy * half_height,
        ],
        [u, v],
        color,
    );
    [
        corner(-1.0, 1.0, u0, v0),
        corner(1.0, 1.0, u1, v0),
        corner(1.0, -1.0, u1, v1),
        corner(-1.0, -1.0, u0, v1),
    ]
}

fn camera_basis(eye: [f32; 3], target: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    camera_basis_up(eye, target, [0.0, 1.0, 0.0])
}

/// Right and up axes of a look-at view with up hint `up` (as [`Framebuffer::set_custom_camera`]).
fn camera_basis_up(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let forward = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
    let mut right = cross(forward, up);
    if dot(right, right) < PARALLEL_UP_LENGTH_SQUARED {
        right = [1.0, 0.0, 0.0];
    } else {
        right = normalize(right);
    }
    let up = normalize(cross(right, forward));
    (right, up)
}

#[inline]
fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(HASH_FIRST_MULTIPLIER);
    x ^= x >> 15;
    x = x.wrapping_mul(HASH_SECOND_MULTIPLIER);
    x ^= x >> 16;
    x
}

#[inline]
fn random01(seed: u32) -> f32 {
    (seed & RANDOM_BITS_MASK) as f32 / LARGEST_RANDOM_BITS
}

#[inline]
fn matrix4_translate(x: f32, y: f32, z: f32) -> Matrix4 {
    [
        [1.0, 0.0, 0.0, x],
        [0.0, 1.0, 0.0, y],
        [0.0, 0.0, 1.0, z],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

#[inline]
fn matrix4_scale(x: f32, y: f32, z: f32) -> Matrix4 {
    [
        [x, 0.0, 0.0, 0.0],
        [0.0, y, 0.0, 0.0],
        [0.0, 0.0, z, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn matrix4_from_translation_quaternion_scale(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> Matrix4 {
    let [x, y, z, w] = q;
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;

    let r00 = 1.0 - 2.0 * (yy + zz);
    let r01 = 2.0 * (xy - wz);
    let r02 = 2.0 * (xz + wy);
    let r10 = 2.0 * (xy + wz);
    let r11 = 1.0 - 2.0 * (xx + zz);
    let r12 = 2.0 * (yz - wx);
    let r20 = 2.0 * (xz - wy);
    let r21 = 2.0 * (yz + wx);
    let r22 = 1.0 - 2.0 * (xx + yy);

    [
        [r00 * s[0], r01 * s[1], r02 * s[2], t[0]],
        [r10 * s[0], r11 * s[1], r12 * s[2], t[1]],
        [r20 * s[0], r21 * s[1], r22 * s[2], t[2]],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn matrix4_transform(t: [f32; 3], r_radians: [f32; 3], s: [f32; 3]) -> Matrix4 {
    let (sx, cx) = r_radians[0].sin_cos();
    let (sy, cy) = r_radians[1].sin_cos();
    let (sin_z, cz) = r_radians[2].sin_cos();

    // Z * Y * X Euler rotation (matches Maya / SEGA `stevia` XYZ rotation order).
    let r00 = cy * cz;
    let r01 = cz * sx * sy - cx * sin_z;
    let r02 = cx * cz * sy + sx * sin_z;
    let r10 = cy * sin_z;
    let r11 = cx * cz + sx * sy * sin_z;
    let r12 = cx * sy * sin_z - cz * sx;
    let r20 = -sy;
    let r21 = cy * sx;
    let r22 = cx * cy;

    [
        [r00 * s[0], r01 * s[1], r02 * s[2], t[0]],
        [r10 * s[0], r11 * s[1], r12 * s[2], t[1]],
        [r20 * s[0], r21 * s[1], r22 * s[2], t[2]],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

#[inline]
fn matrix4_multiply(a: Matrix4, b: Matrix4) -> Matrix4 {
    let mut out = [[0.0_f32; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + a[r][3] * b[3][c];
        }
    }
    out
}

#[inline]
fn matrix4_point(m: Matrix4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

#[inline]
fn matrix4_direction(m: Matrix4, d: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * d[0] + m[0][1] * d[1] + m[0][2] * d[2],
        m[1][0] * d[0] + m[1][1] * d[1] + m[1][2] * d[2],
        m[2][0] * d[0] + m[2][1] * d[1] + m[2][2] * d[2],
    ]
}

#[inline]
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(SHORTEST_VECTOR_LENGTH);
    [v[0] / length, v[1] / length, v[2] / length]
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::afnc::AfncAlternateMotion;

    #[test]
    fn ordered_rotation_then_translation_lays_notefield_quad_flat_on_lane() {
        let node = AfncNode {
            index: 4,
            node_type: 100,
            duration_or_tag: 100,
            flags: 0x11,
            blend_hint: 3,
            detach_transform: false,
            kind: AfncNodeKind::Group,
            primary_motion_id: 0,
            transform_channels: vec![
                AfncTransformChannel {
                    target_id: 0,
                    mode: 0,
                    channel: 1,
                    duration_frames: 60.0,
                    fps: 60.0,
                    start: [-90.0, 0.0, 0.0],
                    delta_or_end: [0.0; 3],
                    has_end: false,
                },
                AfncTransformChannel {
                    target_id: 0,
                    mode: 0,
                    channel: 0,
                    duration_frames: 60.0,
                    fps: 60.0,
                    start: [0.0, 250.0, -0.1],
                    delta_or_end: [0.0; 3],
                    has_end: false,
                },
            ],
            alternate_motions: vec![AfncAlternateMotion {
                motion_id: 1,
                transform_channels: Vec::new(),
                color_keys: vec![AfncColorKey {
                    color: [0.0, 0.0, 0.0, 0.9],
                    frames: 0.0,
                }],
                uv_crop: None,
            }],
            transform_keys: Vec::new(),
            texture_lists: Vec::new(),
            texture_source: Vec::new(),
            color: [0.0, 0.0, 0.0, 0.86],
            color_keys: vec![AfncColorKey {
                color: [0.0, 0.0, 0.0, 0.86],
                frames: 0.0,
            }],
            color_secondary: [1.0; 4],
            color_keys_secondary: Vec::new(),
            uv_scroll: [0.0; 2],
            uv_scale: [1.0; 2],
            uv1_scroll: [0.0; 2],
            uv1_scale: [1.0; 2],
            animation: crate::afnc::AnimationProgram::default(),
            textures: 0,
            material: None,
            children: Vec::new(),
            spawn: None,
            motion_resource: [None, None],
            draw_layer: 5,
            draw_priority: 0,
            translucent: false,
            translucent_from_flag: false,
        };

        // Both mot 0 and alt mot 1 (which has empty transform_channels) must preserve `init` R*T.
        for motion in [Some(0), Some(1)] {
            let m = evaluate_node_local_matrix(&node, 0.0, false, motion, 0);
            let near_point = matrix4_point(m, [0.0, -250.0, 0.0]);
            let far_point = matrix4_point(m, [0.0, 250.0, 0.0]);
            assert!((near_point[1] - (-0.1)).abs() < 1e-3, "mot {motion:?} near Y={}", near_point[1]);
            assert!((far_point[1] - (-0.1)).abs() < 1e-3, "mot {motion:?} far Y={}", far_point[1]);
            assert!(near_point[2].abs() < 1e-3, "mot {motion:?} near Z={}", near_point[2]);
            assert!((far_point[2] - (-500.0)).abs() < 1e-3, "mot {motion:?} far Z={}", far_point[2]);
        }
    }

    #[test]
    fn color_grade_keyframes_interpolate_and_loop() {
        use crate::afnc::AfncColorGradeKey;
        let keys = [
            AfncColorGradeKey {
                frame: 0.0,
                tint: [1.0, 0.5, 0.25, 1.0],
                saturation: 0.0,
                brightness: -0.2,
                contrast: 1.0,
                gamma: 1.0,
                power: 1.0,
            },
            AfncColorGradeKey {
                frame: 60.0,
                tint: [0.5, 1.0, 0.75, 1.0],
                saturation: 1.0,
                brightness: 0.2,
                contrast: 2.0,
                gamma: 3.0,
                power: 1.5,
            },
        ];

        let mid = StagePostGrade::sample_color_grade_keys(&keys, false, 30.0);
        assert!((mid.tint[0] - 0.75).abs() < 1e-4);
        assert!((mid.saturation - 0.5).abs() < 1e-4);
        assert!(mid.brightness.abs() < 1e-4);
        assert!((mid.contrast - 1.5).abs() < 1e-4);
        assert!((mid.gamma - 2.0).abs() < 1e-4);
        assert!((mid.power - 1.25).abs() < 1e-4);

        // Clamps past end when non-looping, wraps modulo span when looping.
        let clamped = StagePostGrade::sample_color_grade_keys(&keys, false, 90.0);
        assert!((clamped.gamma - 3.0).abs() < 1e-4);
        let looped = StagePostGrade::sample_color_grade_keys(&keys, true, 90.0);
        assert!((looped.gamma - 2.0).abs() < 1e-4);
    }

    #[test]
    fn exe_quicksort_sorts_keys_descending_then_depths_ascending() {
        let e = |key: i32, depth: f32, evaluated: usize| SortEntry { key, depth, evaluated };
        let mut a = vec![e(5129, 3.0, 0), e(5128, 1.0, 1), e(5135, 9.0, 2), e(5129, 1.0, 3), e(2128, 0.0, 4), e(5129, 2.0, 5)];
        exe_quicksort(&mut a, |x, p| x.key > p.key);
        let keys: Vec<i32> = a.iter().map(|x| x.key).collect();
        assert_eq!(keys, [5135, 5129, 5129, 5129, 5128, 2128]);
        exe_quicksort(&mut a[1..4], |x, p| x.depth < p.depth);
        let evaluations: Vec<usize> = a.iter().map(|x| x.evaluated).collect();
        assert_eq!(evaluations, [2, 3, 5, 0, 1, 4]);
    }


    #[test]
    fn camera_up_matches_the_exe_roll() {
        // Reference values from the exe's basis steps (`0x14b2ff6`..`0x14b331e`): 16-bit yaw,
        // pitch, then roll; a roll past 360 wraps once.
        type Case = ([f32; 3], [f32; 3], f32, [f32; 3]);
        let cases: [Case; 5] = [
            ([0.0, 57.0, 44.0], [0.0, 3.0, -146.5], 10.0, [0.173_632, 0.947_486, -0.268_556]),
            ([0.0, 57.0, 44.0], [0.0, 3.0, -146.5], -10.0, [-0.173_58, 0.947_486, -0.268_589]),
            ([0.0, 6.88, 14.49], [0.0, 3.0, 0.0], -10.0, [-0.173_582, 0.951_324, -0.254_662]),
            ([0.0, 1.4, 0.0], [0.0, 1.8, 1.0], 5.0, [-0.087_135, 0.924_975, -0.369_905]),
            ([3.0, 2.0, 1.0], [-4.0, 0.5, -6.0], 370.0, [0.018_445, 0.973_708, -0.227_051]),
        ];
        for (eye, target, roll, want) in cases {
            let up = exe_camera_up(eye, target, roll);
            assert!(up.iter().zip(want).all(|(a, b)| (a - b).abs() < 2e-4), "{roll}: {up:?} vs {want:?}");
        }
        assert_eq!(exe_camera_up([0.0, 57.0, 44.0], [0.0, 3.0, -146.5], 0.0), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn model_clip_respects_off_for_esc_motion_only() {
        use crate::afnc::{AfncScene, AfrcResource};
        use crate::animation_tracks::EscapeClock;
        use crate::uvc::UvcAnimation;
        use std::sync::Arc;

        let scene = AfncScene {
            resources: vec![AfrcResource::Uvc(Arc::new(UvcAnimation::for_test(60)))],
            nodes: Vec::new(),
            root_index: 0,
            camera_eye: [0.0; 3],
            camera_target: [0.0, 0.0, -1.0],
            camera_fov: 60.0,
            camera_near: 1.0,
            camera_far: 1000.0,
            duration_seconds: 1.0,
            uid: 0,
        };
        let list = [Some(0)];
        let off_clock = Some(Some(EscapeClock { motion: 0, time: 12.0, off: true, ..EscapeClock::default() }));
        assert!(
            model_clip(&scene, &list, off_clock, 0.0, true).is_none(),
            "EscMotion (400) disables layer when off is set (0x012f0110)"
        );
        assert!(
            model_clip(&scene, &list, off_clock, 0.0, false).is_some(),
            "EscMaterialMotion (402) ignores off flag (0x012f0110)"
        );
    }

    #[test]
    fn t100_mode_set_ignores_stale_end_value() {
        use crate::afnc::{AfncNode, AfncNodeKind, AfncScene, AfncTransformChannel, AnimationProgram};

        // Matches `CHU_EF_Airhold_Keep_v10.afb` node[3] rotation channel (`mode = 0` SET,
        // `start = [90, 0, 0]`, stale `b = [0.9, 1, 1]`): `MomMatrix::update` (`0x14dbe0d..0x14dbe6b`)
        // always returns `start` and must treat the channel as static.
        let channel = AfncTransformChannel {
            target_id: channel_target::NODE,
            mode: channel_mode::SET,
            channel: channel_kind::ROTATION,
            duration_frames: 60.0,
            fps: 60.0,
            start: [90.0, 0.0, 0.0],
            delta_or_end: [0.9, 1.0, 1.0],
            has_end: true,
        };
        for clamp_one_shot in [false, true] {
            for t in [0.0, 0.25, 0.5, 1.0] {
                assert_eq!(
                    evaluate_t100_channel(channel, t, clamp_one_shot, 0),
                    [90.0, 0.0, 0.0],
                    "mode=0 SET must return start at t={t} (clamp={clamp_one_shot})"
                );
            }
        }

        let make_node = |index: u32, kind: AfncNodeKind, transform_channels: Vec<AfncTransformChannel>, children: Vec<usize>| AfncNode {
            index,
            node_type: 100,
            duration_or_tag: 0,
            flags: 0,
            blend_hint: 0,
            detach_transform: false,
            kind,
            primary_motion_id: 0,
            transform_channels,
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
            children,
            spawn: None,
            motion_resource: [None, None],
            draw_layer: 5,
            draw_priority: 0,
            translucent: false,
            translucent_from_flag: false,
        };
        let scene = AfncScene {
            resources: Vec::new(),
            nodes: vec![
                make_node(0, AfncNodeKind::Root, Vec::new(), vec![1]),
                make_node(1, AfncNodeKind::Group, vec![channel], Vec::new()),
            ],
            root_index: 0,
            camera_eye: [0.0; 3],
            camera_target: [0.0, 0.0, -1.0],
            camera_fov: 60.0,
            camera_near: 1.0,
            camera_far: 1000.0,
            duration_seconds: 1.0,
            uid: 0,
        };
        let split = scene.compute_stage_split(None);
        assert!(!split.is_dynamic[1], "mode=0 SET channel with stale end must remain static");
    }
}
