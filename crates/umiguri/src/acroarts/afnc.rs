//! SEGA AcroArts `FILS` / `AFNC` / `AFRC` scene graph and resource container parser.
//!
//! Decodes any CHUNITHM stage (`st_*.afb`), notefield (`nf_*.afb`), or gameplay VFX
//! (`CHU_EF_*.afb`) archive into a self-contained [`AfncScene`].

use std::collections::HashSet;
use std::sync::Arc;

use crate::acroarts::svo::SvoModel;
use crate::acroarts::uvc::UvcAnim;
use crate::dds::{Texture, WrapMode};
use crate::raster::{BlendMode, GpuTexture};

/// One embedded resource inside an `.afb` `AFRC` archive.
#[derive(Debug, Clone)]
pub enum AfrcResource {
    Svo(Arc<SvoModel>),
    Uvc(Arc<UvcAnim>),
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

/// One `T202` instanced placement entry (`0x30` bytes), e.g. dual arcade cabinets in `st_00012`.
#[derive(Debug, Clone, Copy)]
pub struct AfncInstanceTransform {
    pub pos: [f32; 3],
    pub rot_deg: [f32; 3],
    pub scale: [f32; 3],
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
    pub cols: u32,
    pub rows: u32,
    pub first_idx: u32,
    pub frame_count: u32,
    pub frames_per_cell: f32,
}

/// 2D/3D Sprite node data (`t=200`).
#[derive(Debug, Clone, Copy)]
pub struct AfncSpriteSpec {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub uv_rect: [f32; 4],
    pub texture_idx: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    pub flipbook: Option<AfncFlipbook>,
    pub is_fullscreen_bg: bool,
}

/// Explicit vertex from AcroArts modifier `102` (`M102`) on `t=204` 3D quad nodes.
#[derive(Debug, Clone, Copy)]
pub struct AfncQuadVertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

/// 3D textured plane/sky backdrop (`t=204`) or horizontal cloud/sea sheet (`t=205`).
#[derive(Debug, Clone, Copy)]
pub struct AfncQuad3DSpec {
    pub width: f32,
    pub height: f32,
    pub texture_idx: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    /// `true` for horizontal XZ plane (`t=205`, e.g. AIR clouds/horizon), `false` for vertical XY (`t=204`, e.g. AIR sky).
    pub horizontal: bool,
    /// Optional 4-vertex triangle-strip geometry from `M102` (`[v0, v1, v2, v3]` -> `(0,1,2), (2,1,3)`).
    pub custom_verts: Option<[AfncQuadVertex; 4]>,
}

/// 3D `.svo` Model node data (`t=6001001`).
#[derive(Debug, Clone, Copy)]
pub struct AfncModelSpec {
    pub svo_idx: usize,
    pub uvc_anim_idx: Option<usize>,
    pub uvc_uv_idx: Option<usize>,
}

/// One animated scale keyframe of a `6001008` particle emitter (`+08/+0c`, stride `0x20`).
#[derive(Debug, Clone, Copy)]
pub struct AfncParticleScaleKey {
    pub scale: [f32; 2],
    pub duration_frames: f32,
}

/// One velocity/accel/radial physics vector of a `6001008` particle emitter (`+10/+14`, stride `0x34`).
#[derive(Debug, Clone, Copy)]
pub struct AfncParticlePhys {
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
    pub u_div: u32,
    pub v_div: u32,
    pub random_start: bool,
    pub frame_count: u32,
    pub frames_per_cell: f32,
    pub looping: bool,
}

/// Deterministic particle emitter data (`t=6001008` `SglBasicParticle` or `t=209`).
#[derive(Debug, Clone)]
pub struct AfncParticleSpec {
    pub texture_idx: Option<usize>,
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
    pub time_rate_rand: f32,
    /// Max particles per emission (`max(+68, +6c)`).
    pub emit_count_hi: u32,
    /// Cull ratio `(hi - lo) / hi` used by `lerp(1, r, cull_var) < 0.5` in `ParticleSystem.h`.
    pub emit_cull_var: f32,
    /// Emit stop mode (`+70`): `0` = continuous, `1` = total count limit, `2` = time limit.
    pub emit_stop_mode: u32,
    /// Emit stop threshold (`+74`): count (`mode == 1`) or frames (`mode == 2`).
    pub emit_stop_param: f32,
    /// Particle lifetime in 60 Hz frames (`+7c`).
    pub life_frames: f32,
    /// Independent width range (`+80/+84`).
    pub width_range: [f32; 2],
    /// Independent height range (`+88/+8c`); `None` locks height to sampled width (square).
    pub height_range: Option<[f32; 2]>,
    /// Initial quad rotation range in radians (`+90/+94 * TAU / 65536`).
    pub rot_range: [f32; 2],
    /// Quad angular velocity range in radians/frame (`+98/+9c * TAU / 65536`).
    pub rot_vel_range: [f32; 2],
    /// Billboard mode (`+a0`): `0` = non-billboard local XY, `1` = screen, `2` = Y-axis.
    pub billboard_mode: u32,
    /// Optional flipbook UV sprite-sheet config (`+bc..+d0`).
    pub flipbook: Option<AfncParticleFlipbook>,
    /// Camera distance fade near/far (`+dc`, `+e0`).
    pub min_dist: f32,
    pub max_dist: f32,
    /// Color timeline keyframes (`+00/+04`, stride `0x1c`).
    pub color_keys: Vec<AfncColorKey>,
    pub color_keys_alt: Vec<[f32; 4]>,
    /// Scale timeline keyframes (`+08/+0c`, stride `0x20`).
    pub scale_keys: Vec<AfncParticleScaleKey>,
    /// Velocity/accel/radial physics blocks (`+10/+14`, stride `0x34`).
    pub phys_vecs: Vec<AfncParticlePhys>,
    /// Force timeline keyframes (`+18/+1c`, stride `0x28`).
    pub force_keys: Vec<AfncParticleForceKey>,
    /// Speed/decel timeline (`+20/+24`, stride `0x08`: `(speed_mult, duration_frames)`).
    pub decel_keys: Vec<(f32, f32)>,
}

/// Stage camera data (`t=6000001`).
#[derive(Debug, Clone, Copy)]
pub struct AfncCameraSpec {
    pub fov_deg: f32,
    pub near: f32,
    pub far: f32,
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
    SphereEnvMap { intensity: f32 },
}

/// 3D animated ribbon/trail (`t=103`, `SglLocusBelt`).
#[derive(Debug, Clone, Copy)]
pub struct AfncLocusBeltSpec {
    pub billboard: bool,
    pub segments: u32,
    pub duration_frames: f32,
    pub start_width: f32,
    pub end_width: f32,
    pub texture_idx: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    pub material_color: [f32; 4],
    pub additive: bool,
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
pub enum AfncFilterSpec {
    Bloom { intensity: f32 },
    ColorGrade { looping: bool, keys: Vec<AfncColorGradeKey> },
    Dof,
    Mlaa,
    Other,
}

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
    /// `ReflectionMap`, `Rim`, `SphereEnvMap`, `ShadowParallel`).
    pub default_lights: Vec<AfncLightKind>,
    /// Default post-process filters declared in the manifest (`Bloom`, `ColorGrade`, `Dof`, `Mlaa`).
    pub default_filters: Vec<AfncFilterSpec>,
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
        let mut default_ambient = [0.65_f32; 3];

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
pub struct AfncSprite3DSpec {
    pub width: f32,
    pub height: f32,
    pub texture_idx: Option<usize>,
    pub wrap: (WrapMode, WrapMode),
    pub billboard: bool,
    pub flipbook: Option<AfncFlipbook>,
    pub uv_crop: Option<[f32; 4]>,
    pub material_color: [f32; 4],
    pub additive: bool,
}

/// Node payload variant.
#[derive(Debug, Clone)]
pub struct AfncTextureOverride {
    pub target_name: String,
    pub res_idx: usize,
}

#[derive(Debug, Clone)]
pub enum AfncNodeKind {
    Root,
    Group,
    LightGroup(u32),
    LightMask(u32),
    Sprite(AfncSpriteSpec),
    Sprite3D(AfncSprite3DSpec),
    LocusBelt(AfncLocusBeltSpec),
    Quad3D(AfncQuad3DSpec),
    Model(AfncModelSpec),
    Particle(AfncParticleSpec),
    Camera(AfncCameraSpec),
    Light(AfncLightKind),
    TimeRate(f32),
    Wind { strength: [f32; 3], period: f32 },
    Filter(AfncFilterSpec),
}

/// One node in the `AFNC` scene tree.
#[derive(Debug, Clone, Copy)]
pub struct AfncFollowConstraint {
    pub target_tag: i32,
    pub mode: u32,
}

#[derive(Debug, Clone)]
pub struct AfncAltMotion {
    pub mot_id: i32,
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
    pub primary_mot_id: i32,
    pub transform_channels: Vec<AfncTransformChannel>,
    pub alt_motions: Vec<AfncAltMotion>,
    pub transform_keys: Vec<AfncTransformKey>,
    pub follow: Option<AfncFollowConstraint>,
    pub texture_overrides: Vec<AfncTextureOverride>,
    pub instances: Vec<AfncInstanceTransform>,
    pub color: [f32; 4],
    pub color_keys: Vec<AfncColorKey>,
    pub color_secondary: [f32; 4],
    pub color_keys_secondary: Vec<AfncColorKey>,
    pub uv_scroll: [f32; 2],
    pub uv_scale: [f32; 2],
    pub uv1_scroll: [f32; 2],
    pub uv1_scale: [f32; 2],
    pub children: Vec<usize>,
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
    /// True if any dynamic node is a 3D model with opaque batches (`DepthMode::TestWrite`),
    /// meaning translucent models must wait until after dynamic opaque models.
    pub has_dynamic_opaque_model: bool,
    /// True if any dynamic node draws 3D translucent geometry (translucent `.svo` model or 3D quad),
    /// meaning static translucent models & 3D sprites must be depth-sorted alongside dynamic ones
    /// rather than baked underneath them.
    pub has_dynamic_3d_translucent: bool,
}

impl StageStaticSplit {
    /// Whether static translucent 3D models and 3D sprites must be deferred to the dynamic pass
    /// so they test against dynamic opaque depth and sort back-to-front with dynamic translucent meshes.
    #[inline]
    #[must_use]
    pub const fn defer_static_translucent(&self) -> bool {
        self.has_dynamic_opaque_model || self.has_dynamic_3d_translucent
    }
}

/// Parsed AcroArts `.afb` scene (stage, notefield, or VFX).
#[derive(Debug, Clone)]
pub struct AfncScene {
    pub resources: Vec<AfrcResource>,
    pub nodes: Vec<AfncNode>,
    pub root_idx: usize,
    /// Resolved camera eye/target/fov from `6000001` + `dur=999/1000/1001` nodes.
    pub camera_eye: [f32; 3],
    pub camera_target: [f32; 3],
    pub camera_fov: f32,
    pub camera_near: f32,
    pub camera_far: f32,
    /// Total duration of the scene in seconds (useful for one-shot VFX).
    pub duration_sec: f32,
    /// True if any node carries a follow constraint (`T105`/`follow`).
    pub has_any_follow: bool,
}

impl AfncScene {
    /// Parses raw `.afb` bytes (`FILS` container with `AFNC` + `AFRC` chunks).
    #[must_use]
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let (mut resources, raw_dds) = parse_afrc(raw);
        let afnc_off = find_chunk(raw, *b"AFNC")?;
        if afnc_off + 0x30 > raw.len() {
            return None;
        }
        let afnc_sz = read_u32(raw, afnc_off + 4) as usize;
        let afnc_end = afnc_off.checked_add(0x20)?.checked_add(afnc_sz)?.min(raw.len());
        let afnc = &raw[afnc_off..afnc_end];
        let root_ptr = read_u32(afnc, 0x24) as usize;

        let mut nodes = Vec::new();
        let mut visited = HashSet::new();
        let root_idx = parse_node_recursive(afnc, root_ptr, &mut resources, &raw_dds, &mut nodes, &mut visited)?;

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
        let has_any_follow = nodes.iter().any(|n| n.follow.is_some());

        // Resolve camera parameters from `6000001` + `dur == 1000` (eye) + `dur == 999 || 1001` (target).
        let mut camera_eye = [0.0_f32, 57.0, 44.0];
        let mut camera_target = [0.0_f32, 3.0, -146.5];
        let mut camera_fov = 27.5_f32;
        let mut camera_near = 1.0_f32;
        let mut camera_far = 1500.0_f32;
        let mut has_eye = false;
        let mut has_target = false;
        let mut max_dur_frames = 0.0_f32;

        for node in &nodes {
            // `duration_or_tag` is a container ID on VFX groups (100 = judgment switch,
            // 110/120/130/140 = JC/Justice/Attack/Miss), not a frame count, so the one-shot
            // length comes only from the keyframe tracks and particle lifetimes.
            // An emitter whose own `T300` alpha fades out ends there (particles are tinted by it).
            let node_fades = node.color_keys.len() > 1 && node.color_keys.last().is_some_and(|k| k.color[3] <= 0.0);
            if let (AfncNodeKind::Particle(p), false) = (&node.kind, node_fades) {
                let csum: f32 = p.color_keys.iter().skip(1).map(|k| k.frames.max(0.0)).sum();
                let life = p.life_frames.max(csum);
                if life.is_finite() && life > 0.0 && life < 900.0 {
                    max_dur_frames = max_dur_frames.max(life);
                }
            }
            for k in &node.transform_keys {
                if k.frame.is_finite() && k.frame > 0.0 && k.frame < 900.0 {
                    max_dur_frames = max_dur_frames.max(k.frame);
                }
            }
            if node.color_keys.len() > 1 {
                let csum: f32 = node.color_keys.iter().skip(1).map(|k| k.frames.max(0.0)).sum();
                if csum.is_finite() && csum > 0.0 && csum < 900.0 {
                    max_dur_frames = max_dur_frames.max(csum);
                }
            }
            if let AfncNodeKind::Camera(cam) = node.kind {
                if cam.fov_deg.is_finite() && cam.fov_deg > 5.0 && cam.fov_deg < 150.0 {
                    camera_fov = cam.fov_deg;
                }
                if cam.near.is_finite() && cam.near > 0.01 {
                    camera_near = cam.near;
                }
                if cam.far.is_finite() && cam.far > camera_near + 1.0 {
                    camera_far = cam.far;
                }
            }
            if node.node_type == 3 && node.duration_or_tag == 1000 && !has_eye {
                if let Some(t) = node.transform_channels.iter().find(|c| c.channel == 0) {
                    camera_eye = t.start;
                    has_eye = true;
                }
            } else if node.node_type == 3
                && (node.duration_or_tag == 999 || node.duration_or_tag == 1001)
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
        if d2 < 1e-4 {
            camera_eye = [camera_target[0], camera_target[1], camera_target[2] + 50.0];
        }

        Some(Self {
            resources,
            nodes,
            root_idx,
            camera_eye,
            camera_target,
            camera_fov,
            camera_near,
            camera_far,
            duration_sec: if max_dur_frames > 0.0 { max_dur_frames / 60.0 } else { 1.0 },
            has_any_follow,
        })
    }

    /// Classifies every node as static vs. dynamic for `motion_index` so static stage geometry
    /// can be cached once on the GPU while animated nodes run at the full target frame rate.
    #[must_use]
    pub fn compute_stage_split(&self, motion_index: Option<usize>) -> StageStaticSplit {
        fn node_self_dynamic(node: &AfncNode, motion_index: Option<usize>) -> bool {
            let active_t100 = match motion_index.and_then(|m| m.checked_sub(1)).and_then(|idx| node.alt_motions.get(idx)) {
                Some(alt) if !alt.transform_channels.is_empty() => &alt.transform_channels,
                _ => &node.transform_channels,
            };
            if active_t100.iter().any(|ch| ch.mode != 0 || ch.has_end) {
                return true;
            }
            if !node.transform_keys.is_empty() {
                return true;
            }
            let active_colors = match motion_index.and_then(|m| m.checked_sub(1)).and_then(|idx| node.alt_motions.get(idx)) {
                Some(alt) if !alt.color_keys.is_empty() => &alt.color_keys,
                _ => &node.color_keys,
            };
            if active_colors.len() > 1 || node.color_keys_secondary.len() > 1 {
                return true;
            }
            if node.follow.is_some() {
                return true;
            }
            if node.uv_scroll[0].abs() > 1e-6
                || node.uv_scroll[1].abs() > 1e-6
                || node.uv1_scroll[0].abs() > 1e-6
                || node.uv1_scroll[1].abs() > 1e-6
            {
                return true;
            }
            match &node.kind {
                AfncNodeKind::Particle(_)
                | AfncNodeKind::LocusBelt(_)
                | AfncNodeKind::Wind { .. }
                | AfncNodeKind::TimeRate(_) => true,
                AfncNodeKind::Model(spec) => spec.uvc_anim_idx.is_some() || spec.uvc_uv_idx.is_some(),
                AfncNodeKind::Sprite(spec) => spec.flipbook.is_some(),
                AfncNodeKind::Sprite3D(spec) => spec.flipbook.is_some(),
                _ => false,
            }
        }

        fn mark_tree(
            scene: &AfncScene,
            idx: usize,
            parent_dyn: bool,
            motion_index: Option<usize>,
            out: &mut [bool],
            visited: &mut [bool],
        ) {
            if idx >= scene.nodes.len() || visited[idx] {
                return;
            }
            visited[idx] = true;
            let node = &scene.nodes[idx];
            let dyn_here = parent_dyn || node_self_dynamic(node, motion_index);
            out[idx] = dyn_here;
            for &child in &node.children {
                mark_tree(scene, child, dyn_here, motion_index, out, visited);
            }
        }

        let n = self.nodes.len();
        let mut is_dynamic = vec![false; n];
        if n == 0 {
            return StageStaticSplit {
                can_split: false,
                is_dynamic,
                has_dynamic_drawables: false,
                has_dynamic_opaque_model: false,
                has_dynamic_3d_translucent: false,
            };
        }

        let mut visited = vec![false; n];
        mark_tree(self, self.root_idx, false, motion_index, &mut is_dynamic, &mut visited);

        let mut can_split = true;
        let mut has_dynamic_drawables = false;
        let mut has_dynamic_opaque_model = false;
        let mut has_dynamic_3d_translucent = false;

        for (i, node) in self.nodes.iter().enumerate() {
            if !is_dynamic[i] {
                continue;
            }
            let is_cam_anchor = node.node_type == 3 && matches!(node.duration_or_tag, 999..=1001);
            if is_cam_anchor {
                can_split = false;
                break;
            }
            match &node.kind {
                AfncNodeKind::Camera(_) | AfncNodeKind::Light(_) | AfncNodeKind::Filter(_) => {
                    can_split = false;
                    break;
                }
                AfncNodeKind::Sprite(spec) => {
                    let is_bg = node.node_type == 6_001_020
                        || (!matches!(node.blend_hint, 4..=6)
                            && (spec.is_fullscreen_bg || (spec.width >= 1200.0 && spec.flipbook.is_none())));
                    if is_bg {
                        can_split = false;
                        break;
                    }
                    has_dynamic_drawables = true;
                }
                AfncNodeKind::Model(spec) => {
                    has_dynamic_drawables = true;
                    if let Some(svo) = self.svo(spec.svo_idx) {
                        if (svo.pass_mask & 1) != 0 {
                            has_dynamic_opaque_model = true;
                        }
                        let active_colors = match motion_index
                            .and_then(|m| m.checked_sub(1))
                            .and_then(|idx| node.alt_motions.get(idx))
                        {
                            Some(alt) if !alt.color_keys.is_empty() => &alt.color_keys,
                            _ => &node.color_keys,
                        };
                        let has_alpha_override = node.color[3] < 0.98
                            || active_colors.iter().any(|k| k.color[3] < 0.98);
                        if (svo.pass_mask & 0b110) != 0 || node.blend_hint != 0 || has_alpha_override {
                            has_dynamic_3d_translucent = true;
                        }
                    }
                }
                AfncNodeKind::Quad3D(_) => {
                    has_dynamic_drawables = true;
                    has_dynamic_3d_translucent = true;
                }
                AfncNodeKind::Sprite3D(_)
                | AfncNodeKind::LocusBelt(_)
                | AfncNodeKind::Particle(_) => {
                    has_dynamic_drawables = true;
                }
                _ => {}
            }
        }

        StageStaticSplit {
            can_split,
            is_dynamic,
            has_dynamic_drawables,
            has_dynamic_opaque_model,
            has_dynamic_3d_translucent,
        }
    }

    /// Returns a parsed `.svo` model by `AFRC` resource index.
    #[must_use]
    pub fn svo(&self, idx: usize) -> Option<&Arc<SvoModel>> {
        match self.resources.get(idx)? {
            AfrcResource::Svo(m) => Some(m),
            _ => None,
        }
    }

    /// Returns a parsed `.uvc` animation by `AFRC` resource index.
    #[must_use]
    pub fn uvc(&self, idx: usize) -> Option<&Arc<UvcAnim>> {
        match self.resources.get(idx)? {
            AfrcResource::Uvc(u) => Some(u),
            _ => None,
        }
    }

    #[must_use]
    pub fn dds(&self, idx: usize) -> Option<(&GpuTexture, bool)> {
        match self.resources.get(idx)? {
            AfrcResource::Dds { texture, is_dxt1, .. } => Some((texture, *is_dxt1)),
            _ => None,
        }
    }

    pub fn predecode_textures(&self) {
        for res in &self.resources {
            match res {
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
        self.resources.iter().find_map(|res| match res {
            AfrcResource::Dds { name, texture, .. }
                if name.to_ascii_lowercase().contains(&needle_lower) =>
            {
                Some(texture)
            }
            _ => None,
        })
    }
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
            rail_color: [0.059, 0.239, 0.055, 1.0],
            rail_texture: None,
            deck_color: [0.04, 0.08, 0.04, 0.72],
            line_tint: [1.0, 1.0, 1.0, 1.0],
        }
    }
}

impl NoteFieldStyle {
    /// Extracts rail tint, optional rail texture, and deck tint directly from a stage's `nf_*.afb`.
    #[must_use]
    pub fn from_nf_afb(nf_bytes: &[u8], line_color_name: &str) -> Self {
        let mut style = Self {
            line_tint: line_tint_from_name(line_color_name),
            ..Self::default()
        };
        let Some(scene) = AfncScene::parse(nf_bytes) else {
            return style;
        };

        // Find the first 3D model node (`nf_*_side`, resource 0) for rail color & texture.
        let mut side_found = false;
        for node in &scene.nodes {
            if let AfncNodeKind::Model(spec) = node.kind {
                if side_found {
                    // Second model node is `nf_*_main` (deck).
                    if node.color[0] < 0.99 || node.color[1] < 0.99 || node.color[2] < 0.99 {
                        style.deck_color = [node.color[0], node.color[1], node.color[2], 0.72];
                    } else {
                        // Subtle tint derived from the stage's rail hue so dark deck matches the stage.
                        style.deck_color = [
                            (style.rail_color[0] * 0.25).clamp(0.02, 0.14),
                            (style.rail_color[1] * 0.25).clamp(0.02, 0.14),
                            (style.rail_color[2] * 0.25).clamp(0.02, 0.14),
                            0.74,
                        ];
                    }
                    break;
                }
                side_found = true;
                // Use T300 color if non-white, otherwise fall back to SVO material diffuse / vertex color.
                if node.color[0] < 0.99 || node.color[1] < 0.99 || node.color[2] < 0.99 {
                    style.rail_color = [node.color[0], node.color[1], node.color[2], 1.0];
                } else if let Some(svo) = scene.svo(spec.svo_idx)
                    && let Some(mat) = svo.materials.first()
                {
                    if let Some(tex) = &mat.texture {
                        style.rail_texture = Some(tex.clone());
                    }
                    style.rail_color = mat.lighting.diffuse;
                }
                // Also capture texture if present alongside tint.
                if style.rail_texture.is_none()
                    && let Some(svo) = scene.svo(spec.svo_idx)
                    && let Some(mat) = svo.materials.first()
                    && let Some(tex) = &mat.texture
                {
                    style.rail_texture = Some(tex.clone());
                }
            }
        }
        style
    }
}

fn line_tint_from_name(name: &str) -> [f32; 4] {
    let lower = name.to_ascii_lowercase();
    if lower.contains("yellow") || lower.contains("gold") {
        [1.0, 0.92, 0.45, 1.0]
    } else if lower.contains("red") || lower.contains("pink") {
        [1.0, 0.52, 0.62, 1.0]
    } else if lower.contains("blue") || lower.contains("cyan") {
        [0.55, 0.88, 1.0, 1.0]
    } else if lower.contains("green") {
        [0.65, 1.0, 0.65, 1.0]
    } else if lower.contains("purple") || lower.contains("violet") {
        [0.85, 0.65, 1.0, 1.0]
    } else if lower.contains("black") {
        [0.25, 0.25, 0.28, 1.0]
    } else {
        [1.0, 1.0, 1.0, 1.0]
    }
}

fn parse_afrc(raw: &[u8]) -> (Vec<AfrcResource>, Vec<Option<&[u8]>>) {
    let Some(ai) = find_chunk(raw, *b"AFRC") else {
        return (Vec::new(), Vec::new());
    };
    if ai + 0x30 > raw.len() {
        return (Vec::new(), Vec::new());
    }
    let table_off = read_u32(raw, ai + 0x24) as usize;
    let count = read_u32(raw, ai + 0x28) as usize;
    if count == 0 || count > 512 {
        return (Vec::new(), Vec::new());
    }
    let mut out = Vec::with_capacity(count);
    let mut raw_dds = Vec::with_capacity(count);
    for i in 0..count {
        let eoff = ai + table_off + i * 16;
        if eoff + 16 > raw.len() {
            break;
        }
        let doff = ai + read_u32(raw, eoff) as usize;
        let dsz = read_u32(raw, eoff + 4) as usize;
        let short_off = ai + read_u32(raw, eoff + 12) as usize;
        let name = read_cstr(raw, short_off);
        if doff.checked_add(dsz).is_none_or(|e| e > raw.len()) || dsz < 4 {
            out.push(AfrcResource::Unknown { name });
            raw_dds.push(None);
            continue;
        }
        let slice = &raw[doff..doff + dsz];
        if &slice[0..4] == b"AVTS" {
            if let Some(svo) = SvoModel::parse(slice) {
                out.push(AfrcResource::Svo(Arc::new(svo)));
            } else {
                out.push(AfrcResource::Unknown { name });
            }
            raw_dds.push(None);
        } else if &slice[0..4] == b"CVU\0" {
            if let Some(uvc) = UvcAnim::parse(slice) {
                out.push(AfrcResource::Uvc(Arc::new(uvc)));
            } else {
                out.push(AfrcResource::Unknown { name });
            }
            raw_dds.push(None);
        } else if &slice[0..4] == b"DDS " {
            let pf_flags = if slice.len() >= 0x54 { read_u32(slice, 0x50) } else { 0 };
            let is_dxt1_fourcc = slice.len() >= 0x58 && &slice[0x54..0x58] == b"DXT1";
            let is_no_alpha_rgb = (pf_flags & 0x4) == 0 && (pf_flags & 0x1) == 0;
            let is_dxt1 = is_dxt1_fourcc || is_no_alpha_rgb;
            let texture = GpuTexture::from_owned_dds(Arc::from(slice), 4);
            out.push(AfrcResource::Dds { name, texture, is_dxt1 });
            raw_dds.push(Some(slice));
        } else {
            out.push(AfrcResource::Unknown { name });
            raw_dds.push(None);
        }
    }
    (out, raw_dds)
}

struct ParsedTracks {
    transform_channels: Vec<AfncTransformChannel>,
    transform_keys: Vec<AfncTransformKey>,
    follow: Option<AfncFollowConstraint>,
    texture_overrides: Vec<AfncTextureOverride>,
    instances: Vec<AfncInstanceTransform>,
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
    start_tk: usize,
    max_tracks: usize,
    resources: &[AfrcResource],
    mod_textures: &[usize],
    split_t300: bool,
    out: &mut ParsedTracks,
) {
    let mut tk = start_tk;
    let mut kseen = HashSet::new();
    while tk != 0 && tk + 0x28 <= afnc.len() && kseen.len() < max_tracks && kseen.insert(tk) {
        let tt = read_u32(afnc, tk);
        let nxt_t = read_u32(afnc, tk + 0x20) as usize;
        let pay_p = read_u32(afnc, tk + 0x24) as usize;
        match tt {
            100 => parse_t100(afnc, pay_p, &mut out.transform_channels),
            106 => parse_t106(afnc, pay_p, &mut out.transform_keys),
            202 => parse_t202(afnc, pay_p, &mut out.instances),
            250 => {
                if let Some(fc) = parse_t250(afnc, pay_p) {
                    out.follow = Some(fc);
                }
            }
            300 => {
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
            401 => {
                if let Some(fb) = parse_t401(afnc, pay_p) {
                    out.flipbook = Some(fb);
                }
            }
            402 => {
                if let Some(rect) = parse_t402(afnc, pay_p) {
                    out.uv_crop = Some(rect);
                }
            }
            403 => {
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
            6_002_003 => {
                if let Some(ov) = parse_t6002003(afnc, pay_p, resources, mod_textures) {
                    out.texture_overrides.push(ov);
                }
            }
            _ => {}
        }
        tk = nxt_t;
    }
}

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
    let hi = h as i32;
    let ix = |x: i32| {
        if repeat_u {
            x.rem_euclid(wi) as usize
        } else {
            x.clamp(0, wi - 1) as usize
        }
    };
    let iy = |y: i32| y.clamp(0, hi - 1) as usize;
    let px = |x: i32, y: i32| {
        let off = (iy(y) * w as usize + ix(x)) * 4;
        [
            f32::from(rgba[off]) / 255.0,
            f32::from(rgba[off + 1]) / 255.0,
            f32::from(rgba[off + 2]) / 255.0,
            f32::from(rgba[off + 3]) / 255.0,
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
    primary_idx: usize,
    secondary_idx: usize,
    uv_crop: Option<[f32; 4]>,
) -> Option<GpuTexture> {
    let p_bytes = raw_dds.get(primary_idx).and_then(|o| *o)?;
    let s_bytes = raw_dds.get(secondary_idx).and_then(|o| *o)?;
    let (pw, ph, p_rgba) = Texture::decode_dds(p_bytes)?;
    let (sw, sh, s_rgba) = Texture::decode_dds(s_bytes)?;
    let [u0, v0, u1, v1] = uv_crop.unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let u_span = (u1 - u0).abs().max(1.0);
    let out_w = ((pw as f32) * u_span).round().clamp(pw as f32, 1024.0) as u32;
    let out_h = ph.max(1);
    let mut out_rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
    for y in 0..out_h {
        let ty = (y as f32 + 0.5) / out_h as f32;
        let pv = v0 + (v1 - v0) * ty;
        for x in 0..out_w {
            let tx = (x as f32 + 0.5) / out_w as f32;
            let pu = u0 + (u1 - u0) * tx;
            let base = sample_rgba_bilinear(&p_rgba, pw, ph, pu, pv, true);
            let tint = sample_rgba_bilinear(&s_rgba, sw, sh, tx, 0.5, false);
            let off = ((y * out_w + x) as usize) * 4;
            for c in 0..4 {
                out_rgba[off + c] = ((base[c] * tint[c]).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    Some(GpuTexture::from_texture(Arc::new(Texture::from_rgba(out_w, out_h, out_rgba))))
}

fn parse_node_recursive(
    afnc: &[u8],
    ptr: usize,
    resources: &mut Vec<AfrcResource>,
    raw_dds: &[Option<&[u8]>],
    nodes: &mut Vec<AfncNode>,
    visited: &mut HashSet<usize>,
) -> Option<usize> {
    if ptr == 0 || ptr + 0x60 > afnc.len() || !visited.insert(ptr) || nodes.len() >= 1024 {
        return None;
    }

    let node_type = read_u32(afnc, ptr);
    let duration_or_tag = read_i32(afnc, ptr + 4);
    let flags = read_u32(afnc, ptr + 8);
    let blend_hint = read_u32(afnc, ptr + 0x0c);
    let detach_transform = read_u32(afnc, ptr + 0x18) != 0;
    let index = read_u32(afnc, ptr + 0x24);
    let mod_p = read_u32(afnc, ptr + 0x3c) as usize;
    let mot_p = read_u32(afnc, ptr + 0x40) as usize;
    let init_p = read_u32(afnc, ptr + 0x48) as usize;
    let child_p = read_u32(afnc, ptr + 0x50) as usize;
    let data_p = read_u32(afnc, ptr + 0x5c) as usize;

    let mut mod_svo: Option<usize> = None;
    let mut mod_tex: Option<usize> = None;
    let mut mod_tex_secondary: Option<usize> = None;
    let mut mod_textures: Vec<usize> = Vec::new();
    let mut mod_uvc_anim: Option<usize> = None;
    let mut mod_uvc_uv: Option<usize> = None;
    let mut mod_wrap = (WrapMode::Clamp, WrapMode::Clamp);
    let mut mod_mat_color = [1.0_f32; 4];
    let mut mod_quad_verts: Option<[AfncQuadVertex; 4]> = None;
    let mut mod_billboard = false;

    let mut mp = mod_p;
    let mut mseen = HashSet::new();
    while mp != 0 && mp + 0x18 <= afnc.len() && mseen.insert(mp) {
        let mt = read_u32(afnc, mp);
        let res_p = read_u32(afnc, mp + 8) as usize;
        let nxt = read_u32(afnc, mp + 0x10) as usize;
        let ext_p = read_u32(afnc, mp + 0x14) as usize;
        let res_idx = if res_p != 0 && res_p + 4 <= afnc.len() {
            let ri = read_i32(afnc, res_p);
            (ri >= 0 && (ri as usize) < resources.len()).then_some(ri as usize)
        } else {
            None
        };
        match mt {
            101 => {
                if ext_p != 0 && ext_p + 4 <= afnc.len() {
                    let raw_c = read_u32(afnc, ext_p);
                    if raw_c != 0 {
                        mod_mat_color = unpack_rgba_u32(raw_c);
                    }
                }
            }
            102 => {
                if ext_p != 0 && ext_p + 8 <= afnc.len() {
                    let vcnt = read_u32(afnc, ext_p) as usize;
                    let vptr = read_u32(afnc, ext_p + 4) as usize;
                    if vcnt == 4 && vptr != 0 && vptr + 4 * 0x18 <= afnc.len() {
                        let mut verts = [AfncQuadVertex {
                            pos: [0.0; 3],
                            uv: [0.0; 2],
                            color: [1.0; 4],
                        }; 4];
                        let mut valid = true;
                        for (i, dst) in verts.iter_mut().enumerate() {
                            let o = vptr + i * 0x18;
                            let uv = [read_f32(afnc, o), read_f32(afnc, o + 4)];
                            let color = unpack_rgba_u32(read_u32(afnc, o + 8));
                            let pos = [read_f32(afnc, o + 0x0c), read_f32(afnc, o + 0x10), read_f32(afnc, o + 0x14)];
                            if !uv.iter().all(|v| v.is_finite()) || !pos.iter().all(|v| v.is_finite()) {
                                valid = false;
                                break;
                            }
                            *dst = AfncQuadVertex { pos, uv, color };
                        }
                        if valid {
                            mod_quad_verts = Some(verts);
                        }
                    }
                }
            }
            200 | 6_003_013 => mod_svo = res_idx,
            300 => {
                if let Some(ridx) = res_idx {
                    mod_textures.push(ridx);
                }
                if mod_tex.is_none() {
                    mod_tex = res_idx;
                    if ext_p != 0 && ext_p + 8 <= afnc.len() {
                        let wu = read_u32(afnc, ext_p);
                        let wv = read_u32(afnc, ext_p + 4);
                        mod_wrap = (
                            if wu == 1 { WrapMode::Repeat } else { WrapMode::Clamp },
                            if wv == 1 { WrapMode::Repeat } else { WrapMode::Clamp },
                        );
                    }
                } else if mod_tex_secondary.is_none() {
                    mod_tex_secondary = res_idx;
                }
            }
            400 => mod_uvc_anim = res_idx,
            402 => mod_uvc_uv = res_idx,
            6_003_002 => mod_billboard = true,
            _ => {}
        }
        mp = nxt;
    }

    let split_t300 = node_type == 6_001_106;
    let mut tracks = ParsedTracks {
        transform_channels: Vec::new(),
        transform_keys: Vec::new(),
        follow: None,
        texture_overrides: Vec::new(),
        instances: Vec::new(),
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

    if init_p != 0 && init_p + 8 <= afnc.len() {
        let trk_p = read_u32(afnc, init_p) as usize;
        let trk_cnt = read_u32(afnc, init_p + 4) as usize;
        if trk_p != 0 && trk_cnt > 0 && trk_cnt < 64 {
            parse_track_list(afnc, trk_p, trk_cnt, resources, &mod_textures, split_t300, &mut tracks);
        }
    }
    let init_color_keys = tracks.color_keys.clone();
    let init_transform_channels = tracks.transform_channels.clone();

    let mut primary_mot_id = -1_i32;
    let mut alt_motions = Vec::new();
    let mut tp = mot_p;
    let mut tseen = HashSet::new();
    let mut first_mot = true;
    while tp != 0 && tp + 0x20 <= afnc.len() && tseen.insert(tp) {
        let mot_id = read_i32(afnc, tp);
        let trk_p = read_u32(afnc, tp + 0x14) as usize;
        let nxt_m = read_u32(afnc, tp + 0x1c) as usize;
        if first_mot {
            primary_mot_id = mot_id;
            parse_track_list(afnc, trk_p, 64, resources, &mod_textures, split_t300, &mut tracks);
            first_mot = false;
        } else {
            let mut extra_channels = init_transform_channels.clone();
            let mut extra_colors = init_color_keys.clone();
            let mut has_extra_color = false;
            let mut extra_uv_crop = None;
            let mut tk = trk_p;
            let mut kseen = HashSet::new();
            while tk != 0 && tk + 0x28 <= afnc.len() && kseen.insert(tk) {
                let tt = read_u32(afnc, tk);
                let nxt_t = read_u32(afnc, tk + 0x20) as usize;
                let pay_p = read_u32(afnc, tk + 0x24) as usize;
                if tt == 100 {
                    parse_t100(afnc, pay_p, &mut extra_channels);
                } else if tt == 300 {
                    let (keys, mask) = parse_t300(afnc, pay_p);
                    if !keys.is_empty() {
                        merge_color_track(&mut extra_colors, keys, mask);
                        has_extra_color = true;
                    }
                } else if tt == 402
                    && let Some(rect) = parse_t402(afnc, pay_p)
                {
                    extra_uv_crop = Some(rect);
                }
                tk = nxt_t;
            }
            if !has_extra_color {
                extra_colors.clear();
            }
            alt_motions.push(AfncAltMotion {
                mot_id,
                transform_channels: extra_channels,
                color_keys: extra_colors,
                uv_crop: extra_uv_crop,
            });
        }
        tp = nxt_m;
    }

    let ParsedTracks {
        transform_channels,
        transform_keys,
        follow,
        texture_overrides,
        instances,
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
        200 => {
            let (x, y, w, h, uv_rect) = if data_p != 0 && data_p + 0x18 <= afnc.len() {
                let uv = if data_p + 0x28 <= afnc.len() {
                    let u0 = read_f32(afnc, data_p + 0x18);
                    let v0 = read_f32(afnc, data_p + 0x1c);
                    let u1 = read_f32(afnc, data_p + 0x20);
                    let v1 = read_f32(afnc, data_p + 0x24);
                    if u0.is_finite()
                        && v0.is_finite()
                        && u1.is_finite()
                        && v1.is_finite()
                        && (u1 - u0).abs() > 1e-4
                        && (v1 - v0).abs() > 1e-4
                        && u0.abs() <= 16.0
                        && v0.abs() <= 16.0
                        && u1.abs() <= 16.0
                        && v1.abs() <= 16.0
                    {
                        [u0, v0, u1, v1]
                    } else {
                        [0.0, 0.0, 1.0, 1.0]
                    }
                } else {
                    [0.0, 0.0, 1.0, 1.0]
                };
                (
                    read_i32(afnc, data_p + 0x04) as f32,
                    read_i32(afnc, data_p + 0x08) as f32,
                    read_i32(afnc, data_p + 0x10) as f32,
                    read_i32(afnc, data_p + 0x14) as f32,
                    uv,
                )
            } else {
                (0.0, 0.0, 256.0, 256.0, [0.0, 0.0, 1.0, 1.0])
            };
            let is_fullscreen_bg = w >= 1200.0 && h >= 700.0;
            let mut refined_flip = flipbook;
            if let (Some(fb), Some(tidx)) = (&mut refined_flip, mod_tex)
                && let Some(AfrcResource::Dds { texture, .. }) = resources.get(tidx)
                && h >= 1.0
            {
                let tex_rows = (texture.height as f32 / h).round() as u32;
                let min_rows = (fb.first_idx + fb.frame_count).div_ceil(fb.cols.max(1));
                fb.rows = tex_rows.max(min_rows).clamp(1, 16);
            }
            AfncNodeKind::Sprite(AfncSpriteSpec {
                x,
                y,
                width: w.max(1.0),
                height: h.max(1.0),
                uv_rect,
                texture_idx: mod_tex,
                wrap: mod_wrap,
                flipbook: refined_flip,
                is_fullscreen_bg,
            })
        }
        6_001_020 => {
            if data_p != 0 && data_p + 0x28 <= afnc.len() {
                let su = read_f32(afnc, data_p + 0x20);
                let sv = read_f32(afnc, data_p + 0x24);
                if su.is_finite() && su.abs() > 1e-4 && su.abs() < 100.0 {
                    uv_scale[0] = su;
                }
                if sv.is_finite() && sv.abs() > 1e-4 && sv.abs() < 100.0 {
                    uv_scale[1] = sv;
                }
            }
            AfncNodeKind::Sprite(AfncSpriteSpec {
                x: 0.0,
                y: 0.0,
                width: 1920.0,
                height: 1080.0,
                uv_rect: [0.0, 0.0, 1.0, 1.0],
                texture_idx: mod_tex,
                wrap: mod_wrap,
                flipbook: None,
                is_fullscreen_bg: true,
            })
        }
        204 => {
            let (mut w, mut h) = mod_tex
                .and_then(|i| match resources.get(i)? {
                    AfrcResource::Dds { texture, .. } => Some((texture.width as f32, texture.height as f32)),
                    _ => None,
                })
                .unwrap_or((128.0, 128.0));
            // 1D sky gradient strips (e.g. CHUNITHM AIR `8x64` sky DDS) are scaled into world units (`* 64`).
            if w <= 64.0 || h <= 64.0 {
                w *= 64.0;
                h *= 64.0;
            }
            AfncNodeKind::Quad3D(AfncQuad3DSpec {
                width: w.max(1.0),
                height: h.max(1.0),
                texture_idx: mod_tex,
                wrap: mod_wrap,
                horizontal: false,
                custom_verts: mod_quad_verts,
            })
        }
        205 => {
            let (mut w, mut h) = (0.0_f32, 0.0_f32);
            if data_p != 0 && data_p + 0x40 <= afnc.len() {
                let fw = read_f32(afnc, data_p + 0x34);
                let fh = read_f32(afnc, data_p + 0x3c);
                if fw.is_finite() && fw > 1.0 && fw < 1_000_000.0 {
                    w = fw;
                }
                if fh.is_finite() && fh > 1.0 && fh < 1_000_000.0 {
                    h = fh;
                }
            }
            if w <= 1.0 || h <= 1.0 {
                let (tw, th) = mod_tex
                    .and_then(|i| match resources.get(i)? {
                        AfrcResource::Dds { texture, .. } => Some((texture.width as f32, texture.height as f32)),
                        _ => None,
                    })
                    .unwrap_or((1000.0, 1000.0));
                w = tw * 4.0;
                h = th * 4.0;
            }
            AfncNodeKind::Quad3D(AfncQuad3DSpec {
                width: w,
                height: h,
                texture_idx: mod_tex,
                wrap: mod_wrap,
                horizontal: true,
                custom_verts: mod_quad_verts,
            })
        }
        6_001_001 | 6_001_010 => {
            if let Some(svo_idx) = mod_svo {
                AfncNodeKind::Model(AfncModelSpec {
                    svo_idx,
                    uvc_anim_idx: mod_uvc_anim,
                    uvc_uv_idx: mod_uvc_uv,
                })
            } else {
                AfncNodeKind::Group
            }
        }
        100 => {
            if let (Some(primary), Some(secondary)) = (mod_tex, mod_tex_secondary)
                && let Some(baked) = bake_modulated_dds(raw_dds, primary, secondary, uv_crop)
            {
                let new_idx = resources.len();
                resources.push(AfrcResource::Dds {
                    name: String::new(),
                    texture: baked,
                    is_dxt1: true,
                });
                mod_tex = Some(new_idx);
                uv_crop = None;
            }
            let (w, h, data_billboard) = if data_p != 0 && data_p + 0x24 <= afnc.len() {
                let fw = read_f32(afnc, data_p + 0x10);
                let fh = read_f32(afnc, data_p + 0x18);
                let bb = read_u32(afnc, data_p + 0x20) == 1;
                (
                    if fw.is_finite() && fw > 0.01 && fw < 10_000.0 { fw } else { 10.0 },
                    if fh.is_finite() && fh > 0.01 && fh < 10_000.0 { fh } else { 10.0 },
                    bb,
                )
            } else {
                (10.0, 10.0, false)
            };
            let tex_no_alpha = mod_tex.is_some_and(|i| {
                matches!(resources.get(i), Some(AfrcResource::Dds { is_dxt1: true, .. }))
            });
            let mut refined_flip = flipbook;
            if let (Some(fb), Some(tidx)) = (&mut refined_flip, mod_tex)
                && let Some(AfrcResource::Dds { .. }) = resources.get(tidx)
            {
                let min_rows = (fb.first_idx + fb.frame_count).div_ceil(fb.cols.max(1));
                fb.rows = fb.rows.max(min_rows).clamp(1, 16);
            }
            AfncNodeKind::Sprite3D(AfncSprite3DSpec {
                width: w,
                height: h,
                texture_idx: mod_tex,
                wrap: mod_wrap,
                billboard: mod_billboard || data_billboard,
                flipbook: refined_flip,
                uv_crop,
                material_color: mod_mat_color,
                additive: blend_hint == 4 || tex_no_alpha,
            })
        }
        209 => AfncNodeKind::Particle(parse_particle_spec(
            afnc,
            data_p,
            true,
            mod_tex,
            mod_wrap,
            color,
        )),
        6_001_008 => AfncNodeKind::Particle(parse_particle_spec(
            afnc,
            data_p,
            false,
            mod_tex,
            mod_wrap,
            color,
        )),
        6_001_011 => {
            let mask = if data_p != 0 && data_p + 4 <= afnc.len() {
                read_u32(afnc, data_p)
            } else {
                u32::MAX
            };
            AfncNodeKind::LightGroup(mask)
        }
        6_001_012 => {
            let mask = if data_p != 0 && data_p + 4 <= afnc.len() {
                read_u32(afnc, data_p)
            } else {
                u32::MAX
            };
            AfncNodeKind::LightMask(mask)
        }
        6_000_001 => {
            let (fov, near, far) = if data_p != 0 && data_p + 0x18 <= afnc.len() {
                (read_f32(afnc, data_p + 0x0c), read_f32(afnc, data_p + 0x10), read_f32(afnc, data_p + 0x14))
            } else {
                (45.0, 1.0, 5000.0)
            };
            AfncNodeKind::Camera(AfncCameraSpec { fov_deg: fov, near, far })
        }
        6_001_100 => AfncNodeKind::Light(AfncLightKind::Ambient),
        6_001_101 => AfncNodeKind::Light(AfncLightKind::Parallel),
        6_001_102 => {
            let (start_radius, end_radius) = if data_p != 0 && data_p + 0x10 <= afnc.len() {
                let s = read_f32(afnc, data_p + 0x08);
                let e = read_f32(afnc, data_p + 0x0c);
                (
                    if s.is_finite() && s >= 0.0 { s } else { 10.0 },
                    if e.is_finite() && e > 0.0 { e } else { 100.0 },
                )
            } else {
                (10.0, 100.0)
            };
            AfncNodeKind::Light(AfncLightKind::Point { start_radius, end_radius })
        }
        6_001_104 => {
            let (mode, start, end, min_alpha, max_alpha) = if data_p != 0 && data_p + 0x1c <= afnc.len() {
                let mode = read_u32(afnc, data_p + 0x08);
                let s = read_f32(afnc, data_p + 0x0c);
                let e = read_f32(afnc, data_p + 0x10);
                let mn = read_f32(afnc, data_p + 0x14);
                let mx = read_f32(afnc, data_p + 0x18);
                (
                    mode,
                    if s.is_finite() { s } else { 10.0 },
                    if e.is_finite() && (e - s).abs() > 1e-3 { e } else { s + 100.0 },
                    if mn.is_finite() { mn.clamp(0.0, 1.0) } else { 0.0 },
                    if mx.is_finite() { mx.clamp(0.0, 1.0) } else { 1.0 },
                )
            } else {
                (1, 10.0, 200.0, 0.0, 1.0)
            };
            AfncNodeKind::Light(AfncLightKind::Fog { mode, start, end, min_alpha, max_alpha })
        }
        6_001_106 => AfncNodeKind::Light(AfncLightKind::Hemisphere),
        6_001_109 => {
            let (power, intensity) = if data_p != 0 && data_p + 0x14 <= afnc.len() {
                let p = read_f32(afnc, data_p + 0x0c);
                let inten = read_f32(afnc, data_p + 0x10);
                (
                    if p.is_finite() && p > 0.1 { p } else { 4.0 },
                    if inten.is_finite() && inten >= 0.0 { inten } else { 1.0 },
                )
            } else {
                (4.0, 1.0)
            };
            AfncNodeKind::Light(AfncLightKind::Rim { power, intensity })
        }
        103 => {
            let (billboard, segments, duration_frames, start_width, end_width) =
                if data_p != 0 && data_p + 0x18 <= afnc.len() {
                    let bb = read_u32(afnc, data_p + 0x04) != 0;
                    let seg = read_u32(afnc, data_p + 0x08).clamp(4, 64);
                    let dur = (read_u32(afnc, data_p + 0x0c) as f32).clamp(10.0, 360.0);
                    let sw = read_f32(afnc, data_p + 0x10);
                    let ew = read_f32(afnc, data_p + 0x14);
                    (
                        bb,
                        seg,
                        dur,
                        if sw.is_finite() && sw > 0.001 && sw < 10_000.0 { sw } else { 0.5 },
                        if ew.is_finite() && ew > 0.001 && ew < 10_000.0 { ew } else { 0.5 },
                    )
                } else {
                    (true, 32, 60.0, 0.5, 0.5)
                };
            let tex_no_alpha = mod_tex.is_some_and(|i| {
                matches!(resources.get(i), Some(AfrcResource::Dds { is_dxt1: true, .. }))
            });
            AfncNodeKind::LocusBelt(AfncLocusBeltSpec {
                billboard,
                segments,
                duration_frames,
                start_width,
                end_width,
                texture_idx: mod_tex,
                wrap: mod_wrap,
                material_color: mod_mat_color,
                additive: blend_hint == 4 || tex_no_alpha,
            })
        }
        6_001_016 => {
            let mut rate = 1.0_f32;
            if data_p != 0 && data_p + 0x0c <= afnc.len() {
                let kf_ptr = read_u32(afnc, data_p + 0x08) as usize;
                if kf_ptr != 0 && kf_ptr + 8 <= afnc.len() {
                    let r = read_f32(afnc, kf_ptr + 4);
                    if r.is_finite() && r > 0.01 && r < 20.0 {
                        rate = r;
                    }
                }
            }
            AfncNodeKind::TimeRate(rate)
        }
        6_001_019 => {
            let (strength, period) = if data_p != 0 && data_p + 0x18 <= afnc.len() {
                let wx = read_f32(afnc, data_p + 0x04);
                let wy = read_f32(afnc, data_p + 0x08);
                let wz = read_f32(afnc, data_p + 0x0c);
                let p = read_f32(afnc, data_p + 0x14);
                (
                    [
                        if wx.is_finite() { wx.clamp(-10.0, 10.0) } else { 0.0 },
                        if wy.is_finite() { wy.clamp(-10.0, 10.0) } else { 0.0 },
                        if wz.is_finite() { wz.clamp(-10.0, 10.0) } else { 0.0 },
                    ],
                    if p.is_finite() && p > 1.0 { p } else { 200.0 },
                )
            } else {
                ([0.0; 3], 200.0)
            };
            AfncNodeKind::Wind { strength, period }
        }
        6_001_107 => {
            let intensity = if data_p != 0 && data_p + 0x1c <= afnc.len() {
                let v = read_f32(afnc, data_p + 0x18);
                if v.is_finite() && v > 0.0 && v <= 2.0 { v } else { 0.35 }
            } else {
                0.35
            };
            AfncNodeKind::Light(AfncLightKind::ReflectionMap { intensity })
        }
        6_001_112 => {
            let intensity = if data_p != 0 && data_p + 0x1c <= afnc.len() {
                let v = read_f32(afnc, data_p + 0x18);
                if v.is_finite() && v > 0.0 && v <= 2.0 { v } else { 0.35 }
            } else {
                0.35
            };
            AfncNodeKind::Light(AfncLightKind::SphereEnvMap { intensity })
        }
        6_001_114 => AfncNodeKind::Light(AfncLightKind::ShadowParallel),
        6_001_203 | 6_001_213 => {
            let mut intensity = 0.0_f32;
            if data_p != 0 && data_p + 0x24 <= afnc.len() && read_u32(afnc, data_p + 0x04) != 0 {
                let ptr_off = if node_type == 6_001_203 { 0x1c } else { 0x20 };
                let kf_ptr = read_u32(afnc, data_p + ptr_off) as usize;
                if kf_ptr != 0 && kf_ptr + 8 <= afnc.len() {
                    let v = read_f32(afnc, kf_ptr + 4);
                    if v.is_finite() && v > 0.0 && v < 10.0 {
                        intensity = v;
                    }
                }
            }
            AfncNodeKind::Filter(AfncFilterSpec::Bloom { intensity })
        }
        6_001_205 => {
            let mut spec = AfncFilterSpec::Other;
            if data_p != 0 && data_p + 0x18 <= afnc.len() && read_u32(afnc, data_p + 0x04) != 0 {
                let looping = read_u32(afnc, data_p + 0x0c) != 0;
                let kf_cnt = (read_u32(afnc, data_p + 0x10) as usize).min(256);
                let kf_ptr = read_u32(afnc, data_p + 0x14) as usize;
                if kf_cnt > 0 && kf_ptr != 0 && kf_ptr + kf_cnt * 0x1c <= afnc.len() {
                    let mut keys = Vec::with_capacity(kf_cnt);
                    for i in 0..kf_cnt {
                        let o = kf_ptr + i * 0x1c;
                        let frame = read_f32(afnc, o);
                        let tint = unpack_rgba_u32(read_u32(afnc, o + 0x04));
                        let saturation = read_f32(afnc, o + 0x08);
                        let brightness = read_f32(afnc, o + 0x0c);
                        let contrast = read_f32(afnc, o + 0x10);
                        let gamma = read_f32(afnc, o + 0x14);
                        let power = read_f32(afnc, o + 0x18);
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
                                saturation: saturation.clamp(0.0, 2.0),
                                brightness: brightness.clamp(-0.5, 0.5),
                                contrast: contrast.clamp(0.0, 8.0),
                                gamma: gamma.clamp(0.05, 8.0),
                                power: power.clamp(0.05, 8.0),
                            });
                        }
                    }
                    if !keys.is_empty() {
                        spec = AfncFilterSpec::ColorGrade { looping, keys };
                    }
                }
            }
            AfncNodeKind::Filter(spec)
        }
        6_001_208 => AfncNodeKind::Filter(AfncFilterSpec::Dof),
        6_001_211 => AfncNodeKind::Filter(AfncFilterSpec::Mlaa),
        6_001_212 => AfncNodeKind::Filter(AfncFilterSpec::Other),
        _ => AfncNodeKind::Group,
    };

    let my_idx = nodes.len();
    nodes.push(AfncNode {
        index,
        node_type,
        duration_or_tag,
        flags,
        blend_hint,
        detach_transform,
        kind,
        primary_mot_id,
        transform_channels,
        alt_motions,
        transform_keys,
        follow,
        texture_overrides,
        instances,
        color,
        color_keys,
        color_secondary,
        color_keys_secondary,
        uv_scroll,
        uv_scale,
        uv1_scroll,
        uv1_scale,
        children: Vec::new(),
    });

    // Walk child linked list via `next_sibling` (`+0x54`).
    let mut cp = child_p;
    let mut cseen = HashSet::new();
    while cp != 0 && cp + 0x60 <= afnc.len() && cseen.insert(cp) {
        let sib = read_u32(afnc, cp + 0x54) as usize;
        if let Some(cidx) = parse_node_recursive(afnc, cp, resources, raw_dds, nodes, visited) {
            nodes[my_idx].children.push(cidx);
        }
        cp = sib;
    }

    Some(my_idx)
}

fn parse_t100(afnc: &[u8], pay_p: usize, out: &mut Vec<AfncTransformChannel>) {
    if pay_p == 0 || pay_p + 12 > afnc.len() {
        return;
    }
    let target_id = read_u32(afnc, pay_p);
    let cnt = read_u32(afnc, pay_p + 4) as usize;
    let base = read_u32(afnc, pay_p + 8) as usize;
    if cnt == 0 || cnt > 16 || base == 0 {
        return;
    }
    for i in 0..cnt {
        let bp = base + i * 0x74;
        if bp + 0x60 > afnc.len() {
            break;
        }
        let mode = read_u32(afnc, bp);
        let channel = read_u32(afnc, bp + 4);
        let duration_frames = read_f32(afnc, bp + 0x24);
        let fps = read_f32(afnc, bp + 0x28);
        let start = [read_f32(afnc, bp + 0x34), read_f32(afnc, bp + 0x38), read_f32(afnc, bp + 0x3c)];
        let raw_end = [read_f32(afnc, bp + 0x54), read_f32(afnc, bp + 0x58), read_f32(afnc, bp + 0x5c)];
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
            let has_end = delta_or_end.iter().any(|v| v.abs() > 5e-4);
            out.push(AfncTransformChannel {
                target_id,
                mode,
                channel,
                duration_frames: if duration_frames.is_finite() && duration_frames > 0.0 {
                    duration_frames
                } else {
                    60.0
                },
                fps: if fps.is_finite() && fps > 0.0 { fps } else { 60.0 },
                start,
                delta_or_end,
                has_end,
            });
        }
    }
}

fn parse_t106(afnc: &[u8], pay_p: usize, out: &mut Vec<AfncTransformKey>) {
    if pay_p == 0 || pay_p + 8 > afnc.len() {
        return;
    }
    let ptr = read_u32(afnc, pay_p) as usize;
    let cnt = read_u32(afnc, pay_p + 4) as usize;
    if cnt == 0 || cnt > 64 || ptr == 0 {
        return;
    }
    let mut acc = [0.0_f32; 4];
    for i in 0..cnt {
        let ep = ptr + i * 0x5c;
        if ep + 0x34 > afnc.len() {
            break;
        }
        let value = [read_f32(afnc, ep), read_f32(afnc, ep + 4), read_f32(afnc, ep + 8)];
        let channel = read_u32(afnc, ep + 0x24);
        let delta = read_f32(afnc, ep + 0x2c);
        if value.iter().all(|v| v.is_finite()) && delta.is_finite() && (0.0..60_000.0).contains(&delta) {
            let slot = (channel as usize).min(3);
            acc[slot] += delta;
            out.push(AfncTransformKey {
                channel,
                frame: acc[slot],
                value,
            });
        }
    }
}

fn parse_t250(afnc: &[u8], pay_p: usize) -> Option<AfncFollowConstraint> {
    if pay_p == 0 || pay_p + 8 > afnc.len() {
        return None;
    }
    let cnt = read_u32(afnc, pay_p);
    let eptr = read_u32(afnc, pay_p + 4) as usize;
    if cnt == 0 || eptr == 0 || eptr + 12 > afnc.len() {
        return None;
    }
    let target_tag = read_i32(afnc, eptr + 4);
    let mode = read_u32(afnc, eptr + 8);
    Some(AfncFollowConstraint { target_tag, mode })
}

fn parse_t6002003(
    afnc: &[u8],
    pay_p: usize,
    resources: &[AfrcResource],
    mod_textures: &[usize],
) -> Option<AfncTextureOverride> {
    if pay_p == 0 || pay_p + 8 > afnc.len() {
        return None;
    }
    let str_ptr = read_u32(afnc, pay_p + 4) as usize;
    if str_ptr == 0 || str_ptr >= afnc.len() {
        return None;
    }
    let target_name = read_cstr(afnc, str_ptr);
    if target_name.is_empty() {
        return None;
    }
    let slot = if pay_p + 0x14 <= afnc.len() {
        read_u32(afnc, pay_p + 0x10) as usize
    } else {
        0
    };
    let res_idx = mod_textures.get(slot).copied().or_else(|| {
        resources.iter().position(|r| {
            matches!(r, AfrcResource::Dds { name: rname, .. } if rname.eq_ignore_ascii_case(&target_name))
        })
    })?;
    Some(AfncTextureOverride { target_name, res_idx })
}

fn parse_t202(afnc: &[u8], pay_p: usize, out: &mut Vec<AfncInstanceTransform>) {
    if pay_p == 0 || pay_p + 12 > afnc.len() {
        return;
    }
    let cnt = read_u32(afnc, pay_p + 4) as usize;
    let ptr = read_u32(afnc, pay_p + 8) as usize;
    if cnt == 0 || cnt > 64 || ptr == 0 {
        return;
    }
    for i in 0..cnt {
        let ep = ptr + i * 0x30;
        if ep + 0x2c > afnc.len() {
            break;
        }
        let pos = [read_f32(afnc, ep), read_f32(afnc, ep + 4), read_f32(afnc, ep + 8)];
        let rot_deg = [read_f32(afnc, ep + 0x10), read_f32(afnc, ep + 0x14), read_f32(afnc, ep + 0x18)];
        let scale = [read_f32(afnc, ep + 0x20), read_f32(afnc, ep + 0x24), read_f32(afnc, ep + 0x28)];
        if pos.iter().all(|v| v.is_finite())
            && rot_deg.iter().all(|v| v.is_finite())
            && scale.iter().all(|v| v.is_finite())
        {
            out.push(AfncInstanceTransform { pos, rot_deg, scale });
        }
    }
}

fn parse_t402(afnc: &[u8], pay_p: usize) -> Option<[f32; 4]> {
    if pay_p == 0 || pay_p + 0x18 > afnc.len() {
        return None;
    }
    let rect = [
        read_f32(afnc, pay_p + 0x08),
        read_f32(afnc, pay_p + 0x0c),
        read_f32(afnc, pay_p + 0x10),
        read_f32(afnc, pay_p + 0x14),
    ];
    (rect.iter().all(|v| v.is_finite() && *v >= -10.0 && *v <= 10.0)
        && (rect[2] - rect[0]).abs() > 1e-4 && (rect[3] - rect[1]).abs() > 1e-4).then_some(rect)
}

#[inline]
fn apply_masked_color(base: [f32; 4], src: [f32; 4], mask: u32) -> [f32; 4] {
    [
        if (mask & 1) != 0 { src[0] } else { base[0] },
        if (mask & 2) != 0 { src[1] } else { base[1] },
        if (mask & 4) != 0 { src[2] } else { base[2] },
        if (mask & 8) != 0 { src[3] } else { base[3] },
    ]
}

fn keys_constant_on_mask(keys: &[AfncColorKey], mask: u32) -> bool {
    let Some(first) = keys.first() else {
        return true;
    };
    keys.iter().skip(1).all(|k| {
        (0..4).all(|c| (mask & (1 << c)) == 0 || (k.color[c] - first.color[c]).abs() <= 1e-5)
    })
}

fn sample_color_keys_at_frame(keys: &[AfncColorKey], frame: f32) -> [f32; 4] {
    if keys.is_empty() {
        return [1.0; 4];
    }
    if keys.len() == 1 {
        return keys[0].color;
    }
    let mut rem = frame.max(0.0);
    for i in 1..keys.len() {
        let seg = keys[i].frames.max(0.0);
        if rem <= seg || i + 1 == keys.len() {
            let a = keys[i - 1].color;
            let b = keys[i].color;
            let t = if seg > 1e-4 { (rem / seg).clamp(0.0, 1.0) } else { 1.0 };
            return [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                a[3] + (b[3] - a[3]) * t,
            ];
        }
        rem -= seg;
    }
    keys.last().map_or([1.0; 4], |k| k.color)
}

/// Applies an AcroArts `T300` (`ActionColor`) keyframe track onto `dst` using its 4-bit RGBA
/// channel write mask (`pay_p + 0x28`: `0x7` = RGB, `0x8` = A, `0xf` = RGBA).
///
/// Later `T300` tracks overwrite only the channels selected by `mask` rather than multiplying
/// previous tracks (e.g. `stage000057` `cloudC` carries duplicate `mask=0xf` tracks with
/// `rgba=(160,160,160,255)` that must stay `160/255`, not `(160/255)^2`).
fn merge_color_track(dst: &mut Vec<AfncColorKey>, src: Vec<AfncColorKey>, mask: u32) {
    if src.is_empty() {
        return;
    }
    if dst.is_empty() {
        *dst = src
            .into_iter()
            .map(|mut k| {
                k.color = apply_masked_color([1.0; 4], k.color, mask);
                k
            })
            .collect();
        return;
    }
    if (mask & 0xf) == 0xf && (src.len() > 1 || dst.len() == 1 || keys_constant_on_mask(dst, 0xf)) {
        *dst = src;
        return;
    }
    if src.len() == 1 || keys_constant_on_mask(&src, mask) {
        let c = src[0].color;
        for k in dst.iter_mut() {
            k.color = apply_masked_color(k.color, c, mask);
        }
        return;
    }
    if dst.len() == 1 || keys_constant_on_mask(dst, 0xf) {
        let base = dst[0].color;
        *dst = src
            .into_iter()
            .map(|mut k| {
                k.color = apply_masked_color(base, k.color, mask);
                k
            })
            .collect();
        return;
    }
    if (mask & 0xf) == 0xf {
        *dst = src;
        return;
    }
    // Both tracks are animated on disjoint/overlapping channel subsets: merge on the union of timestamps.
    let mut times = Vec::with_capacity(dst.len() + src.len());
    let mut t = 0.0_f32;
    times.push(0.0);
    for k in dst.iter().skip(1) {
        t += k.frames.max(0.0);
        times.push(t);
    }
    t = 0.0;
    for k in src.iter().skip(1) {
        t += k.frames.max(0.0);
        times.push(t);
    }
    times.sort_by(f32::total_cmp);
    times.dedup_by(|a, b| (*a - *b).abs() <= 1e-3);
    let mut merged = Vec::with_capacity(times.len());
    let mut prev_t = 0.0_f32;
    for ts in times {
        let base = sample_color_keys_at_frame(dst, ts);
        let over = sample_color_keys_at_frame(&src, ts);
        merged.push(AfncColorKey {
            color: apply_masked_color(base, over, mask),
            frames: (ts - prev_t).max(0.0),
        });
        prev_t = ts;
    }
    *dst = merged;
}

fn parse_t300(afnc: &[u8], pay_p: usize) -> (Vec<AfncColorKey>, u32) {
    if pay_p == 0 || pay_p + 0x14 > afnc.len() {
        return (Vec::new(), 0xf);
    }
    let cnt = (read_u32(afnc, pay_p + 0x0c) as usize).clamp(1, 32);
    let ptr = read_u32(afnc, pay_p + 0x10) as usize;
    if ptr == 0 || ptr + 4 > afnc.len() {
        return (Vec::new(), 0xf);
    }
    // 4-bit RGBA write mask at `pay_p + 0x28` (`0x7` = RGB, `0x8` = A, `0xf` = RGBA).
    let raw_mask = if pay_p + 0x2c <= afnc.len() {
        read_u32(afnc, pay_p + 0x28) & 0xf
    } else {
        0xf
    };
    let mask = if raw_mask == 0 { 0xf } else { raw_mask };
    let mut keys = Vec::with_capacity(cnt);
    for i in 0..cnt {
        let o = ptr + i * 0x28;
        if o + 4 > afnc.len() {
            break;
        }
        let color = unpack_rgba_u32(read_u32(afnc, o));
        let frames = if o + 0x24 <= afnc.len() {
            let f = read_f32(afnc, o + 0x20);
            if f.is_finite() && (0.0..60_000.0).contains(&f) { f } else { 0.0 }
        } else {
            0.0
        };
        keys.push(AfncColorKey { color, frames });
    }
    (keys, mask)
}

fn parse_t403(afnc: &[u8], pay_p: usize) -> Option<(u32, [f32; 2], [f32; 2])> {
    if pay_p == 0 || pay_p + 0x20 > afnc.len() {
        return None;
    }
    let layer = read_u32(afnc, pay_p + 0x04);
    let du = read_f32(afnc, pay_p + 0x10);
    let dv = read_f32(afnc, pay_p + 0x14);
    let su = read_f32(afnc, pay_p + 0x18);
    let sv = read_f32(afnc, pay_p + 0x1c);
    let scroll = [
        if du.is_finite() && du.abs() < 10.0 { du } else { 0.0 },
        if dv.is_finite() && dv.abs() < 10.0 { dv } else { 0.0 },
    ];
    let scale = [
        if su.is_finite() && su.abs() > 1e-4 && su.abs() < 100.0 { su } else { 1.0 },
        if sv.is_finite() && sv.abs() > 1e-4 && sv.abs() < 100.0 { sv } else { 1.0 },
    ];
    Some((layer, scroll, scale))
}

fn parse_t401(afnc: &[u8], pay_p: usize) -> Option<AfncFlipbook> {
    if pay_p == 0 || pay_p + 0x30 > afnc.len() {
        return None;
    }
    let cols = read_u32(afnc, pay_p + 0x18).clamp(1, 16);
    let fpc = read_f32(afnc, pay_p + 0x20);
    let first_idx = read_u32(afnc, pay_p + 0x24).min(255);
    let last_idx = read_u32(afnc, pay_p + 0x28).max(first_idx).min(255);
    let frame_count = (last_idx - first_idx + 1).clamp(1, 64);
    let rows = (last_idx + 1).div_ceil(cols).clamp(1, 16);
    Some(AfncFlipbook {
        cols,
        rows,
        first_idx,
        frame_count,
        frames_per_cell: if fpc.is_finite() && fpc > 0.5 { fpc } else { 6.0 },
    })
}

fn parse_particle_spec(
    afnc: &[u8],
    data_p: usize,
    is_2d_emitter: bool,
    texture_idx: Option<usize>,
    wrap: (WrapMode, WrapMode),
    fallback_color: [f32; 4],
) -> AfncParticleSpec {
    let mut spec = AfncParticleSpec {
        texture_idx,
        wrap,
        is_2d_emitter,
        emit_shape: 0,
        emit_extents: [40.0, 40.0, 40.0],
        space_mode: 0,
        max_particles: 500,
        prewarm_frames: 0.0,
        emit_interval: 1.0,
        time_rate_rand: 0.0,
        emit_count_hi: 1,
        emit_cull_var: 0.0,
        emit_stop_mode: 0,
        emit_stop_param: 0.0,
        life_frames: 180.0,
        width_range: [4.0, 4.0],
        height_range: None,
        rot_range: [0.0, 0.0],
        rot_vel_range: [0.0, 0.0],
        billboard_mode: 1,
        flipbook: None,
        min_dist: 0.0,
        max_dist: 1_000_000.0,
        color_keys: vec![AfncColorKey { color: fallback_color, frames: 0.0 }],
        color_keys_alt: vec![fallback_color],
        scale_keys: Vec::new(),
        phys_vecs: Vec::new(),
        force_keys: Vec::new(),
        decel_keys: Vec::new(),
    };
    if data_p == 0 || data_p + 0x90 > afnc.len() {
        return spec;
    }

    let finite_or = |o: usize, fallback: f32| -> f32 {
        if o + 4 <= afnc.len() {
            let f = read_f32(afnc, o);
            if f.is_finite() { f } else { fallback }
        } else {
            fallback
        }
    };

    // Color keyframe array (`+00 count, +04 ptr`, stride `0x1c`).
    let c_cnt = read_u32(afnc, data_p) as usize;
    let c_ptr = read_u32(afnc, data_p + 4) as usize;
    if c_cnt > 0 && c_cnt <= 16 && c_ptr != 0 && c_ptr + c_cnt * 0x1c <= afnc.len() {
        let mut keys = Vec::with_capacity(c_cnt);
        let mut alt = Vec::with_capacity(c_cnt);
        for i in 0..c_cnt {
            let o = c_ptr + i * 0x1c;
            let col = unpack_rgba_u32(read_u32(afnc, o + 4));
            let random_pick = read_u32(afnc, o) == 1;
            alt.push(if random_pick { unpack_rgba_u32(read_u32(afnc, o + 8)) } else { col });
            let fr = finite_or(o + 0x10, 0.0).max(0.0);
            keys.push(AfncColorKey { color: col, frames: fr });
        }
        spec.color_keys = keys;
        spec.color_keys_alt = alt;
    }

    // Scale keyframes (`+08 count, +0c ptr`, stride `0x20`: `+04 scale_x, +08 scale_y, +14 dur`).
    let s_cnt = read_u32(afnc, data_p + 8) as usize;
    let s_ptr = read_u32(afnc, data_p + 0x0c) as usize;
    if s_cnt > 0 && s_cnt <= 16 && s_ptr != 0 && s_ptr + s_cnt * 0x20 <= afnc.len() {
        let mut scale_keys = Vec::with_capacity(s_cnt);
        for i in 0..s_cnt {
            let o = s_ptr + i * 0x20;
            let sx = finite_or(o + 4, 1.0).clamp(0.0, 200.0);
            let sy = finite_or(o + 8, 1.0).clamp(0.0, 200.0);
            let dur = finite_or(o + 0x14, 0.0).max(0.0);
            scale_keys.push(AfncParticleScaleKey {
                scale: [sx, sy],
                duration_frames: dur,
            });
        }
        spec.scale_keys = scale_keys;
    }

    // Life (`+7c`) needed early for unbounded physics end frames (`end < 0 => life`).
    let life = finite_or(data_p + 0x7c, 180.0);
    if (1.0..60_000.0).contains(&life) {
        spec.life_frames = life;
    }

    // Physics vectors (`+10 count, +14 ptr`, stride `0x34`: `vecA +00, vecB +10, type +20, start +24, end +28`).
    let p_cnt = read_u32(afnc, data_p + 0x10) as usize;
    let p_ptr = read_u32(afnc, data_p + 0x14) as usize;
    if p_cnt > 0 && p_cnt <= 16 && p_ptr != 0 && p_ptr + p_cnt * 0x34 <= afnc.len() {
        for i in 0..p_cnt {
            let o = p_ptr + i * 0x34;
            let ty = read_u32(afnc, o + 0x20);
            if ty >= 3 {
                continue;
            }
            let a = [
                finite_or(o, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 4, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 8, 0.0).clamp(-1000.0, 1000.0),
            ];
            let b = [
                finite_or(o + 0x10, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 0x14, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 0x18, 0.0).clamp(-1000.0, 1000.0),
            ];
            let start = finite_or(o + 0x24, 0.0).max(0.0);
            let raw_end = finite_or(o + 0x28, -1.0);
            let end = if raw_end < 0.0 { spec.life_frames } else { raw_end.max(start) };
            spec.phys_vecs.push(AfncParticlePhys {
                kind: ty as u8,
                start_frame: start,
                end_frame: end,
                min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
                max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
            });
        }
    }

    // Force timeline (`+18 count, +1c ptr`, stride `0x28`: `vecA +00, vecB +10, dur +20`).
    let f_cnt = read_u32(afnc, data_p + 0x18) as usize;
    let f_ptr = read_u32(afnc, data_p + 0x1c) as usize;
    if f_cnt > 0 && f_cnt <= 16 && f_ptr != 0 && f_ptr + f_cnt * 0x28 <= afnc.len() {
        for i in 0..f_cnt {
            let o = f_ptr + i * 0x28;
            let a = [
                finite_or(o, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 4, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 8, 0.0).clamp(-1000.0, 1000.0),
            ];
            let b = [
                finite_or(o + 0x10, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 0x14, 0.0).clamp(-1000.0, 1000.0),
                finite_or(o + 0x18, 0.0).clamp(-1000.0, 1000.0),
            ];
            let dur = finite_or(o + 0x20, 0.0).max(0.0);
            spec.force_keys.push(AfncParticleForceKey {
                min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
                max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
                duration_frames: dur,
            });
        }
    }

    // Decel / speed multiplier timeline (`+20 count, +24 ptr`, stride `0x08`: `speed +00, dur +04`).
    let d_cnt = read_u32(afnc, data_p + 0x20) as usize;
    let d_ptr = read_u32(afnc, data_p + 0x24) as usize;
    if d_cnt > 0 && d_cnt <= 16 && d_ptr != 0 && d_ptr + d_cnt * 8 <= afnc.len() {
        for i in 0..d_cnt {
            let o = d_ptr + i * 8;
            let spd = finite_or(o, 1.0).clamp(-100.0, 100.0);
            let dur = finite_or(o + 4, 0.0).max(0.0);
            spec.decel_keys.push((spd, dur));
        }
    }

    spec.emit_shape = read_u32(afnc, data_p + 0x30);
    spec.emit_extents = [
        finite_or(data_p + 0x34, 0.0).clamp(0.0, 50_000.0),
        finite_or(data_p + 0x38, 0.0).clamp(0.0, 50_000.0),
        finite_or(data_p + 0x3c, 0.0).clamp(0.0, 50_000.0),
    ];
    spec.space_mode = read_u32(afnc, data_p + 0x44);
    spec.max_particles = read_u32(afnc, data_p + 0x54).clamp(1, 4096);
    spec.prewarm_frames = (read_u32(afnc, data_p + 0x5c).min(1_000_000)) as f32;
    spec.emit_interval = finite_or(data_p + 0x60, 1.0).max(1e-3);
    spec.time_rate_rand = finite_or(data_p + 0x64, 0.0).clamp(-0.9, 10.0);

    // Emit count range (`+68`, `+6c`): `hi = max(a, b)`, `lo = b < 0 ? hi : min(a, b)`.
    let cnt_a = read_i32(afnc, data_p + 0x68);
    let cnt_b = read_i32(afnc, data_p + 0x6c);
    let hi = cnt_a.max(cnt_b).clamp(1, 512);
    let lo = if cnt_b < 0 { hi } else { cnt_a.min(cnt_b).clamp(0, hi) };
    spec.emit_count_hi = hi as u32;
    spec.emit_cull_var = (hi - lo) as f32 / hi as f32;

    spec.emit_stop_mode = read_u32(afnc, data_p + 0x70);
    spec.emit_stop_param = finite_or(data_p + 0x74, 0.0).max(0.0);

    // Independent width (`+80/+84`) and height (`+88/+8c`, negative => square locked to width).
    let wa = finite_or(data_p + 0x80, 4.0).clamp(0.0, 10_000.0);
    let wb_raw = finite_or(data_p + 0x84, -1.0);
    let wb = if wb_raw < 0.0 { wa } else { wb_raw.clamp(0.0, 10_000.0) };
    spec.width_range = [wa.min(wb), wa.max(wb)];

    let ha = finite_or(data_p + 0x88, -1.0);
    let hb_raw = finite_or(data_p + 0x8c, -1.0);
    let hb = if hb_raw < 0.0 { ha } else { hb_raw };
    if ha.max(hb) >= 0.0 {
        let ha_c = ha.clamp(0.0, 10_000.0);
        let hb_c = hb.clamp(0.0, 10_000.0);
        spec.height_range = Some([ha_c.min(hb_c), ha_c.max(hb_c)]);
    } else {
        spec.height_range = None;
    }

    // Rotation & angular velocity (`+90..+9c`, i32 * TAU / 65536), billboard (`+a0`), flipbook (`+bc..+d0`), distance fade (`+dc/+e0`).
    if data_p + 0xa4 <= afnc.len() {
        const ANG_TO_RAD: f32 = std::f32::consts::TAU / 65536.0;
        let ra = read_i32(afnc, data_p + 0x90) as f32 * ANG_TO_RAD;
        let rb = read_i32(afnc, data_p + 0x94) as f32 * ANG_TO_RAD;
        spec.rot_range = [ra.min(rb), ra.max(rb)];
        let rva = read_i32(afnc, data_p + 0x98) as f32 * ANG_TO_RAD;
        let rvb = read_i32(afnc, data_p + 0x9c) as f32 * ANG_TO_RAD;
        spec.rot_vel_range = [rva.min(rvb), rva.max(rvb)];
        spec.billboard_mode = read_u32(afnc, data_p + 0xa0);
    }

    if data_p + 0xd4 <= afnc.len() {
        let u_div = read_i32(afnc, data_p + 0xbc).clamp(1, 32) as u32;
        let raw_v = read_i32(afnc, data_p + 0xc0);
        let v_div = if raw_v > 0 { raw_v.clamp(1, 32) as u32 } else { u_div };
        let random_start = read_i32(afnc, data_p + 0xc4) > 0;
        let raw_fc = read_i32(afnc, data_p + 0xc8);
        let frame_count = if raw_fc > 0 { raw_fc.clamp(1, 256) as u32 } else { (u_div * v_div).max(1) };
        let raw_fpc = finite_or(data_p + 0xcc, -1.0);
        let frames_per_cell = if raw_fpc < 0.0 {
            (spec.life_frames / frame_count as f32).max(1e-3)
        } else {
            raw_fpc.max(1e-3)
        };
        let looping = read_u32(afnc, data_p + 0xd0) != 0;
        if u_div > 1 || v_div > 1 || frame_count > 1 {
            spec.flipbook = Some(AfncParticleFlipbook {
                u_div,
                v_div,
                random_start,
                frame_count,
                frames_per_cell,
                looping,
            });
        }
    }

    if data_p + 0xe4 <= afnc.len() {
        spec.min_dist = finite_or(data_p + 0xdc, 0.0).max(0.0);
        spec.max_dist = finite_or(data_p + 0xe0, 1_000_000.0).max(0.0);
    }

    spec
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

fn find_chunk(buf: &[u8], tag: [u8; 4]) -> Option<usize> {
    buf.windows(4).position(|w| w == tag)
}

fn read_cstr(buf: &[u8], off: usize) -> String {
    if off >= buf.len() {
        return String::new();
    }
    let end = buf[off..].iter().position(|&b| b == 0).map_or(buf.len(), |i| off + i);
    String::from_utf8_lossy(&buf[off..end]).into_owned()
}

#[inline]
fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn read_i32(buf: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn read_f32(buf: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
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
    fn stage_static_split_defers_static_translucent_when_dynamic_3d_translucent_exists() {
        let split = StageStaticSplit {
            can_split: true,
            is_dynamic: vec![false, true],
            has_dynamic_drawables: true,
            has_dynamic_opaque_model: false,
            has_dynamic_3d_translucent: true,
        };
        assert!(split.defer_static_translucent());
    }
}
