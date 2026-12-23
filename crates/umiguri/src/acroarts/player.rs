//! Generic AcroArts stage and gameplay VFX runtime player.
//!
//! Plays any parsed [`AfncScene`] — 2D sprite/flipbook stages, 3D `.svo` stages with `.uvc`
//! animations and `LightAmbient`/`LightParallel`/`LightRim` lighting, deterministic 2D/3D
//! particle emitters, and `CHU_EF_*.afb` gameplay hit/hold VFX.

#![expect(clippy::cast_precision_loss, reason = "viewport dimensions and particle indices are small")]
#![expect(clippy::many_single_char_names, reason = "standard 3D matrix and vector math")]

use std::f32::consts::TAU;
use std::sync::LazyLock;

use crate::acroarts::afnc::{
    AfncColorKey, AfncFilterSpec, AfncLightKind, AfncLocusBeltSpec, AfncModelSpec, AfncNode,
    AfncNodeKind, AfncParticleSpec, AfncQuad3DSpec, AfncScene, AfncSprite3DSpec, AfncSpriteSpec,
    AfncTransformChannel, AfncTransformKey, StageStaticSplit, particle_blend,
};
use crate::acroarts::svo::{SvoLayerBlend, SvoModel};
use crate::acroarts::uvc::UvcAnim;
use crate::raster::{
    BlendMode, DepthMode, Framebuffer, GpuTexture, StageLightFog, StageLightHemisphere,
    StageLightParallel, StageLightPoint, StageLightRim, StageLights, Vertex,
};

type Mat4 = [[f32; 4]; 4];

const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum SvoPass {
    Opaque,
    TranslucentAlpha,
    TranslucentAdditive,
}

struct EvalNode {
    node_idx: usize,
    world: Mat4,
    parent_world: Mat4,
    color: [f32; 4],
    color_secondary: [f32; 4],
    uv_crop: Option<[f32; 4]>,
    light_group: u32,
    light_mask: u32,
    local_time: f32,
    node_seed: u32,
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
    env_strength: f32,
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
            env_strength: 0.35,
        }
    }
}

impl StagePostGrade {
    #[inline]
    fn is_identity(self) -> bool {
        (self.tint[0] - 1.0).abs() <= 1e-4
            && (self.tint[1] - 1.0).abs() <= 1e-4
            && (self.tint[2] - 1.0).abs() <= 1e-4
            && (self.saturation - 1.0).abs() <= 1e-4
            && self.brightness.abs() <= 1e-4
            && (self.contrast - 1.0).abs() <= 1e-4
            && (self.gamma - 1.0).abs() <= 1e-4
            && (self.power - 1.0).abs() <= 1e-4
            && self.bloom_lift <= 1e-4
    }

    fn sample_color_grade_keys(
        keys: &[crate::acroarts::afnc::AfncColorGradeKey],
        looping: bool,
        frame: f32,
    ) -> crate::acroarts::afnc::AfncColorGradeKey {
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
        let idx = keys.partition_point(|k| k.frame <= f).saturating_sub(1);
        let a = keys[idx];
        let b = keys[(idx + 1).min(keys.len() - 1)];
        let span = b.frame - a.frame;
        if span <= 1e-5 {
            return a;
        }
        let t = ((f - a.frame) / span).clamp(0.0, 1.0);
        let lerp = |u: f32, v: f32| u + (v - u) * t;
        crate::acroarts::afnc::AfncColorGradeKey {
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

    fn from_evals(scene: &AfncScene, evals: &[EvalNode]) -> Self {
        let mut g = Self::default();
        for ev in evals {
            match &scene.nodes[ev.node_idx].kind {
                AfncNodeKind::Filter(AfncFilterSpec::Bloom { intensity }) if *intensity > 0.0 => {
                    g.bloom_lift = g.bloom_lift.max((*intensity * 0.08).clamp(0.0, 0.28));
                }
                AfncNodeKind::Filter(AfncFilterSpec::ColorGrade { looping, keys }) if !keys.is_empty() => {
                    let k = Self::sample_color_grade_keys(keys, *looping, ev.local_time * 60.0);
                    g.tint = [g.tint[0] * k.tint[0], g.tint[1] * k.tint[1], g.tint[2] * k.tint[2]];
                    g.saturation = k.saturation;
                    g.brightness = k.brightness;
                    g.contrast = k.contrast;
                    g.gamma = k.gamma;
                    g.power = k.power;
                }
                AfncNodeKind::Light(AfncLightKind::ReflectionMap { intensity } | AfncLightKind::SphereEnvMap { intensity }) => {
                    g.env_strength = g.env_strength.max((*intensity * 1.5).clamp(0.35, 0.9));
                }
                _ => {}
            }
        }
        g
    }
}

fn collect_stage_wind(scene: &AfncScene, evals: &[EvalNode], time_sec: f32) -> [f32; 3] {
    let mut wind = [0.0_f32; 3];
    for ev in evals {
        if let AfncNodeKind::Wind { strength, period } = scene.nodes[ev.node_idx].kind {
            let phase = (time_sec * 60.0 / period.max(1.0)) * TAU;
            let gust = 0.65 + 0.35 * phase.sin();
            wind[0] += strength[0] * gust;
            wind[1] += strength[1] * gust;
            wind[2] += strength[2] * gust;
        }
    }
    wind
}

/// Mean squared distance from `eye` to all rest-pose vertices of `svo` transformed by `world`.
///
/// By the parallel-axis theorem, `mean(|M*p - eye|^2) = |M*c - eye|^2 + sum_i |col_i|^2 * var_i`,
/// which sorts both enclosing sky domes (origin near the camera, shell far away) and foreground
/// cutouts accurately back-to-front in O(1) time.
#[inline]
fn svo_sort_dist_sq(svo: &SvoModel, world: Mat4, eye: [f32; 3]) -> f32 {
    let c = mat4_point(world, svo.bounds_centroid);
    let dx = c[0] - eye[0];
    let dy = c[1] - eye[1];
    let dz = c[2] - eye[2];
    let sx2 = world[0][0] * world[0][0] + world[1][0] * world[1][0] + world[2][0] * world[2][0];
    let sy2 = world[0][1] * world[0][1] + world[1][1] * world[1][1] + world[2][1] * world[2][1];
    let sz2 = world[0][2] * world[0][2] + world[1][2] * world[1][2] + world[2][2] * world[2][2];
    dx * dx + dy * dy + dz * dz
        + sx2 * svo.bounds_var_xyz[0]
        + sy2 * svo.bounds_var_xyz[1]
        + sz2 * svo.bounds_var_xyz[2]
}

fn is_2d_backdrop(node: &AfncNode, spec: AfncSpriteSpec) -> bool {
    if node.node_type == 6_001_020 {
        return true;
    }
    if matches!(node.blend_hint, 4..=6) {
        return false;
    }
    spec.is_fullscreen_bg || (spec.width >= 1200.0 && spec.flipbook.is_none())
}

/// Renders an entire AcroArts stage (`st_*.afb`) at `time_sec` into `fb`.
///
/// Rendering order preserves exact 2D/3D layering:
/// 1. Fullscreen 2D backdrop sprites (no depth write).
/// 2. Stage 3D camera + opaque `.svo` meshes (`DepthMode::TestWrite`) with stage lighting.
/// 3. Translucent & additive `.svo` meshes (`DepthMode::TestOnly`).
/// 4. 3D particle emitters (`DepthMode::TestOnly`).
/// 5. Restore UMIGURI playfield camera.
/// 6. Foreground 2D sprites (flipbooks, stage characters) and 2D particles.
pub fn paint_stage_scene(fb: &mut Framebuffer, scene: &AfncScene, time_sec: f32, motion_index: Option<usize>) {
    if scene.nodes.is_empty() {
        return;
    }

    let mut evals = Vec::with_capacity(scene.nodes.len());
    collect_eval_nodes(scene, scene.root_idx, IDENTITY, [1.0; 3], [1.0; 4], [1.0; 4], u32::MAX, u32::MAX, time_sec, false, None, motion_index, None, 0, &mut evals);
    if scene.has_any_follow {
        let offsets = collect_follow_offsets(scene, &evals);
        evals.clear();
        collect_eval_nodes(scene, scene.root_idx, IDENTITY, [1.0; 3], [1.0; 4], [1.0; 4], u32::MAX, u32::MAX, time_sec, false, None, motion_index, Some(&offsets), 0, &mut evals);
    }

    let lights = build_stage_lights(scene, &evals);
    let post_grade = StagePostGrade::from_evals(scene, &evals);
    let wind = collect_stage_wind(scene, &evals, time_sec);

    let has_2d_bg = evals.iter().any(|e| {
        let node = &scene.nodes[e.node_idx];
        matches!(node.kind, AfncNodeKind::Sprite(s) if is_2d_backdrop(node, s))
    });
    if !has_2d_bg {
        let bg = if let Some(fog) = lights.fog.first() {
            [
                (fog.color[0] * 255.0).clamp(0.0, 255.0) as u8,
                (fog.color[1] * 255.0).clamp(0.0, 255.0) as u8,
                (fog.color[2] * 255.0).clamp(0.0, 255.0) as u8,
                255,
            ]
        } else {
            let amb = lights.ambient;
            [
                (amb[0] * 32.0).clamp(8.0, 48.0) as u8,
                (amb[1] * 32.0).clamp(10.0, 52.0) as u8,
                (amb[2] * 36.0).clamp(14.0, 64.0) as u8,
                255,
            ]
        };
        fb.fill_2d_rect(0, 0, fb.width as i32, fb.height as i32, bg, BlendMode::Alpha);
    }

    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        if let AfncNodeKind::Sprite(spec) = node.kind
            && is_2d_backdrop(node, spec)
        {
            paint_2d_sprite(fb, scene, node, spec, ev.world, ev.color, time_sec);
        }
    }

    let has_3d = evals.iter().any(|e| match &scene.nodes[e.node_idx].kind {
        AfncNodeKind::Model(_)
        | AfncNodeKind::Quad3D(_)
        | AfncNodeKind::Sprite3D(_)
        | AfncNodeKind::LocusBelt(_) => true,
        AfncNodeKind::Particle(p) => !p.is_2d_emitter,
        _ => false,
    });

    if has_3d {
        let (eye, target) = resolve_stage_camera(scene, &evals, time_sec);
        let (cam_right, cam_up) = camera_basis(eye, target);
        fb.set_custom_camera(eye, target, [0.0, 1.0, 0.0], scene.camera_fov, scene.camera_near, scene.camera_far);

        for ev in &evals {
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Quad3D(spec) = node.kind
                && !spec.horizontal
            {
                paint_3d_quad(fb, scene, spec, node.blend_hint, ev.world, ev.color, node.uv_scroll, node.uv_scale, time_sec, false, None);
            }
        }

        for ev in &evals {
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Model(spec) = node.kind {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    ev.light_group,
                    &lights,
                    post_grade,
                    eye,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    SvoPass::Opaque,
                    true,
                    None,
                );
            }
        }

        for ev in &evals {
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Quad3D(spec) = node.kind
                && spec.horizontal
            {
                paint_3d_quad(fb, scene, spec, node.blend_hint, ev.world, ev.color, node.uv_scroll, node.uv_scale, time_sec, true, None);
            }
        }

        let mut trans_models: Vec<(f32, usize)> = Vec::new();
        for (ei, ev) in evals.iter().enumerate() {
            if let AfncNodeKind::Model(spec) = scene.nodes[ev.node_idx].kind {
                let dist_sq = scene.svo(spec.svo_idx).map_or_else(
                    || {
                        let dx = ev.world[0][3] - eye[0];
                        let dy = ev.world[1][3] - eye[1];
                        let dz = ev.world[2][3] - eye[2];
                        dx * dx + dy * dy + dz * dz
                    },
                    |svo| svo_sort_dist_sq(svo, ev.world, eye),
                );
                trans_models.push((dist_sq, ei));
            }
        }
        trans_models.sort_by(|a, b| b.0.total_cmp(&a.0));

        for &(_, ei) in &trans_models {
            let ev = &evals[ei];
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Model(spec) = node.kind {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    ev.light_group,
                    &lights,
                    post_grade,
                    eye,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    SvoPass::TranslucentAlpha,
                    true,
                    None,
                );
            }
        }

        for &(_, ei) in &trans_models {
            let ev = &evals[ei];
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Model(spec) = node.kind {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    ev.light_group,
                    &lights,
                    post_grade,
                    eye,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    SvoPass::TranslucentAdditive,
                    true,
                    None,
                );
            }
        }

        for ev in &evals {
            let node = &scene.nodes[ev.node_idx];
            match &node.kind {
                AfncNodeKind::Sprite3D(spec) => {
                    paint_sprite3d(
                        fb,
                        scene,
                        *spec,
                        node.blend_hint,
                        ev.world,
                        ev.color,
                        cam_right,
                        cam_up,
                        ev.local_time,
                        DepthMode::TestOnly,
                        false,
                        None,
                    );
                }
                AfncNodeKind::LocusBelt(spec) => {
                    paint_locus_belt(
                        fb,
                        scene,
                        node,
                        *spec,
                        ev.parent_world,
                        ev.color,
                        ev.local_time,
                        ev.node_seed,
                        eye,
                        cam_up,
                    );
                }
                AfncNodeKind::Particle(spec) if !spec.is_2d_emitter => {
                    let mut pworld = ev.world;
                    if wind[0].abs() + wind[1].abs() + wind[2].abs() > 1e-4 {
                        pworld[0][3] += wind[0] * 0.5;
                        pworld[1][3] += wind[1] * 0.5;
                        pworld[2][3] += wind[2] * 0.5;
                    }
                    paint_3d_particles(
                        fb,
                        scene,
                        node,
                        spec,
                        pworld,
                        ev.color,
                        eye,
                        cam_right,
                        cam_up,
                        ev.local_time,
                        true,
                    );
                }
                _ => {}
            }
        }

        fb.restore_playfield_camera();
        if post_grade.bloom_lift > 1e-3 {
            let a = ((post_grade.bloom_lift * 0.28).clamp(0.0, 0.09) * 255.0) as u8;
            if a > 0 {
                let r = (post_grade.tint[0] * (0.55 + lights.ambient[0] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                let g = (post_grade.tint[1] * (0.55 + lights.ambient[1] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                let b = (post_grade.tint[2] * (0.55 + lights.ambient[2] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                fb.fill_2d_rect(0, 0, fb.width as i32, fb.height as i32, [r, g, b, a], BlendMode::Additive);
            }
        }
    }

    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        match &node.kind {
            AfncNodeKind::Sprite(spec) if !is_2d_backdrop(node, *spec) => {
                paint_2d_sprite(fb, scene, node, *spec, ev.world, ev.color, time_sec);
            }
            AfncNodeKind::Particle(spec) if spec.is_2d_emitter => {
                paint_2d_particles(fb, scene, node, spec, ev.world, ev.color, time_sec);
            }
            _ => {}
        }
    }
}

/// Renders ONLY the time-invariant portion of an AcroArts stage (`st_*.afb`) into `fb` so it can
/// be cached once on the GPU (`cacheable = true`). Paired with [`paint_stage_scene_dynamic`].
pub fn paint_stage_scene_static(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    split: &StageStaticSplit,
    motion_index: Option<usize>,
) {
    if scene.nodes.is_empty() {
        return;
    }
    let time_sec = 0.0_f32;
    let mut evals = Vec::with_capacity(scene.nodes.len());
    collect_eval_nodes(
        scene,
        scene.root_idx,
        IDENTITY,
        [1.0; 3],
        [1.0; 4],
        [1.0; 4],
        u32::MAX,
        u32::MAX,
        time_sec,
        false,
        None,
        motion_index,
        None,
        0,
        &mut evals,
    );
    if scene.has_any_follow {
        let offsets = collect_follow_offsets(scene, &evals);
        evals.clear();
        collect_eval_nodes(
            scene,
            scene.root_idx,
            IDENTITY,
            [1.0; 3],
            [1.0; 4],
            [1.0; 4],
            u32::MAX,
            u32::MAX,
            time_sec,
            false,
            None,
            motion_index,
            Some(&offsets),
            0,
            &mut evals,
        );
    }

    let lights = build_stage_lights(scene, &evals);
    let post_grade = StagePostGrade::from_evals(scene, &evals);

    let has_2d_bg = evals.iter().any(|e| {
        let node = &scene.nodes[e.node_idx];
        matches!(node.kind, AfncNodeKind::Sprite(s) if is_2d_backdrop(node, s))
    });
    if !has_2d_bg {
        let bg = if let Some(fog) = lights.fog.first() {
            [
                (fog.color[0] * 255.0).clamp(0.0, 255.0) as u8,
                (fog.color[1] * 255.0).clamp(0.0, 255.0) as u8,
                (fog.color[2] * 255.0).clamp(0.0, 255.0) as u8,
                255,
            ]
        } else {
            let amb = lights.ambient;
            [
                (amb[0] * 32.0).clamp(8.0, 48.0) as u8,
                (amb[1] * 32.0).clamp(10.0, 52.0) as u8,
                (amb[2] * 36.0).clamp(14.0, 64.0) as u8,
                255,
            ]
        };
        fb.fill_2d_rect(0, 0, fb.width as i32, fb.height as i32, bg, BlendMode::Alpha);
    }

    for ev in &evals {
        if split.is_dynamic[ev.node_idx] {
            continue;
        }
        let node = &scene.nodes[ev.node_idx];
        if let AfncNodeKind::Sprite(spec) = node.kind
            && is_2d_backdrop(node, spec)
        {
            paint_2d_sprite(fb, scene, node, spec, ev.world, ev.color, time_sec);
        }
    }

    let has_static_3d = evals.iter().any(|e| {
        !split.is_dynamic[e.node_idx]
            && matches!(
                scene.nodes[e.node_idx].kind,
                AfncNodeKind::Model(_) | AfncNodeKind::Quad3D(_) | AfncNodeKind::Sprite3D(_)
            )
    });

    if has_static_3d {
        let (eye, target) = resolve_stage_camera(scene, &evals, time_sec);
        let (cam_right, cam_up) = camera_basis(eye, target);
        fb.set_custom_camera(eye, target, [0.0, 1.0, 0.0], scene.camera_fov, scene.camera_near, scene.camera_far);

        for ev in &evals {
            if split.is_dynamic[ev.node_idx] {
                continue;
            }
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Quad3D(spec) = node.kind
                && !spec.horizontal
            {
                paint_3d_quad(fb, scene, spec, node.blend_hint, ev.world, ev.color, node.uv_scroll, node.uv_scale, time_sec, false, None);
            }
        }

        for ev in &evals {
            if split.is_dynamic[ev.node_idx] {
                continue;
            }
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Model(spec) = node.kind {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    ev.light_group,
                    &lights,
                    post_grade,
                    eye,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    SvoPass::Opaque,
                    true,
                    None,
                );
            }
        }

        for ev in &evals {
            if split.is_dynamic[ev.node_idx] {
                continue;
            }
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Quad3D(spec) = node.kind
                && spec.horizontal
            {
                paint_3d_quad(fb, scene, spec, node.blend_hint, ev.world, ev.color, node.uv_scroll, node.uv_scale, time_sec, true, None);
            }
        }

        // If no dynamic opaque or translucent 3D geometry exists, static translucent models & 3D
        // sprites also live in the cached static GPU vertex buffer (zero per-frame rebuild!).
        if !split.defer_static_translucent() {
            let mut trans_models: Vec<(f32, usize)> = Vec::new();
            for (ei, ev) in evals.iter().enumerate() {
                if !split.is_dynamic[ev.node_idx]
                    && let AfncNodeKind::Model(spec) = scene.nodes[ev.node_idx].kind
                {
                    let dist_sq = scene.svo(spec.svo_idx).map_or_else(
                        || {
                            let dx = ev.world[0][3] - eye[0];
                            let dy = ev.world[1][3] - eye[1];
                            let dz = ev.world[2][3] - eye[2];
                            dx * dx + dy * dy + dz * dz
                        },
                        |svo| svo_sort_dist_sq(svo, ev.world, eye),
                    );
                    trans_models.push((dist_sq, ei));
                }
            }
            trans_models.sort_by(|a, b| b.0.total_cmp(&a.0));

            for &(_, ei) in &trans_models {
                let ev = &evals[ei];
                let node = &scene.nodes[ev.node_idx];
                if let AfncNodeKind::Model(spec) = node.kind {
                    paint_svo_model(
                        fb,
                        scene,
                        node,
                        spec,
                        ev.world,
                        ev.color,
                        ev.light_group,
                        &lights,
                        post_grade,
                        eye,
                        cam_right,
                        cam_up,
                        ev.local_time,
                        SvoPass::TranslucentAlpha,
                        true,
                        None,
                    );
                }
            }

            for &(_, ei) in &trans_models {
                let ev = &evals[ei];
                let node = &scene.nodes[ev.node_idx];
                if let AfncNodeKind::Model(spec) = node.kind {
                    paint_svo_model(
                        fb,
                        scene,
                        node,
                        spec,
                        ev.world,
                        ev.color,
                        ev.light_group,
                        &lights,
                        post_grade,
                        eye,
                        cam_right,
                        cam_up,
                        ev.local_time,
                        SvoPass::TranslucentAdditive,
                        true,
                        None,
                    );
                }
            }

            for ev in &evals {
                if split.is_dynamic[ev.node_idx] {
                    continue;
                }
                let node = &scene.nodes[ev.node_idx];
                if let AfncNodeKind::Sprite3D(spec) = node.kind {
                    paint_sprite3d(
                        fb,
                        scene,
                        spec,
                        node.blend_hint,
                        ev.world,
                        ev.color,
                        cam_right,
                        cam_up,
                        ev.local_time,
                        DepthMode::TestOnly,
                        false,
                        None,
                    );
                }
            }
        }

        fb.restore_playfield_camera();
        if !split.has_dynamic_drawables && post_grade.bloom_lift > 1e-3 {
            let a = ((post_grade.bloom_lift * 0.28).clamp(0.0, 0.09) * 255.0) as u8;
            if a > 0 {
                let r = (post_grade.tint[0] * (0.55 + lights.ambient[0] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                let g = (post_grade.tint[1] * (0.55 + lights.ambient[1] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                let b = (post_grade.tint[2] * (0.55 + lights.ambient[2] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                fb.fill_2d_rect(0, 0, fb.width as i32, fb.height as i32, [r, g, b, a], BlendMode::Additive);
            }
        }
    }

    if !split.has_dynamic_drawables {
        for ev in &evals {
            if split.is_dynamic[ev.node_idx] {
                continue;
            }
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Sprite(spec) = node.kind
                && !is_2d_backdrop(node, spec)
            {
                paint_2d_sprite(fb, scene, node, spec, ev.world, ev.color, time_sec);
            }
        }
    }
}

/// Renders ONLY the time-varying nodes of an AcroArts stage (`st_*.afb`) over the cached static
/// stage layer at the full target frame rate (60/120 fps).
pub fn paint_stage_scene_dynamic(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    split: &StageStaticSplit,
    time_sec: f32,
    motion_index: Option<usize>,
) {
    if scene.nodes.is_empty() || (!split.has_dynamic_drawables && !split.defer_static_translucent()) {
        return;
    }

    let mut evals = Vec::with_capacity(scene.nodes.len());
    collect_eval_nodes(
        scene,
        scene.root_idx,
        IDENTITY,
        [1.0; 3],
        [1.0; 4],
        [1.0; 4],
        u32::MAX,
        u32::MAX,
        time_sec,
        false,
        None,
        motion_index,
        None,
        0,
        &mut evals,
    );
    if scene.has_any_follow {
        let offsets = collect_follow_offsets(scene, &evals);
        evals.clear();
        collect_eval_nodes(
            scene,
            scene.root_idx,
            IDENTITY,
            [1.0; 3],
            [1.0; 4],
            [1.0; 4],
            u32::MAX,
            u32::MAX,
            time_sec,
            false,
            None,
            motion_index,
            Some(&offsets),
            0,
            &mut evals,
        );
    }

    let lights = build_stage_lights(scene, &evals);
    let post_grade = StagePostGrade::from_evals(scene, &evals);
    let wind = collect_stage_wind(scene, &evals, time_sec);

    let has_dyn_3d = evals.iter().any(|e| {
        if !split.is_dynamic[e.node_idx] && !split.defer_static_translucent() {
            return false;
        }
        match &scene.nodes[e.node_idx].kind {
            AfncNodeKind::Model(_)
            | AfncNodeKind::Quad3D(_)
            | AfncNodeKind::Sprite3D(_)
            | AfncNodeKind::LocusBelt(_) => true,
            AfncNodeKind::Particle(p) => !p.is_2d_emitter,
            _ => false,
        }
    });

    if has_dyn_3d {
        let (eye, target) = resolve_stage_camera(scene, &evals, time_sec);
        let (cam_right, cam_up) = camera_basis(eye, target);
        fb.set_custom_camera(eye, target, [0.0, 1.0, 0.0], scene.camera_fov, scene.camera_near, scene.camera_far);

        for ev in &evals {
            if !split.is_dynamic[ev.node_idx] {
                continue;
            }
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Quad3D(spec) = node.kind
                && !spec.horizontal
            {
                paint_3d_quad(fb, scene, spec, node.blend_hint, ev.world, ev.color, node.uv_scroll, node.uv_scale, time_sec, false, None);
            }
        }

        for ev in &evals {
            if !split.is_dynamic[ev.node_idx] {
                continue;
            }
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Model(spec) = node.kind {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    ev.light_group,
                    &lights,
                    post_grade,
                    eye,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    SvoPass::Opaque,
                    true,
                    None,
                );
            }
        }

        for ev in &evals {
            if !split.is_dynamic[ev.node_idx] {
                continue;
            }
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Quad3D(spec) = node.kind
                && spec.horizontal
            {
                paint_3d_quad(fb, scene, spec, node.blend_hint, ev.world, ev.color, node.uv_scroll, node.uv_scale, time_sec, true, None);
            }
        }

        let mut trans_models: Vec<(f32, usize)> = Vec::new();
        for (ei, ev) in evals.iter().enumerate() {
            if (split.is_dynamic[ev.node_idx] || split.defer_static_translucent())
                && let AfncNodeKind::Model(spec) = scene.nodes[ev.node_idx].kind
            {
                let dist_sq = scene.svo(spec.svo_idx).map_or_else(
                    || {
                        let dx = ev.world[0][3] - eye[0];
                        let dy = ev.world[1][3] - eye[1];
                        let dz = ev.world[2][3] - eye[2];
                        dx * dx + dy * dy + dz * dz
                    },
                    |svo| svo_sort_dist_sq(svo, ev.world, eye),
                );
                trans_models.push((dist_sq, ei));
            }
        }
        trans_models.sort_by(|a, b| b.0.total_cmp(&a.0));

        for &(_, ei) in &trans_models {
            let ev = &evals[ei];
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Model(spec) = node.kind {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    ev.light_group,
                    &lights,
                    post_grade,
                    eye,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    SvoPass::TranslucentAlpha,
                    true,
                    None,
                );
            }
        }

        for &(_, ei) in &trans_models {
            let ev = &evals[ei];
            let node = &scene.nodes[ev.node_idx];
            if let AfncNodeKind::Model(spec) = node.kind {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    ev.light_group,
                    &lights,
                    post_grade,
                    eye,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    SvoPass::TranslucentAdditive,
                    true,
                    None,
                );
            }
        }

        for ev in &evals {
            let node = &scene.nodes[ev.node_idx];
            match &node.kind {
                AfncNodeKind::Sprite3D(spec) if split.is_dynamic[ev.node_idx] || split.defer_static_translucent() => {
                    paint_sprite3d(
                        fb,
                        scene,
                        *spec,
                        node.blend_hint,
                        ev.world,
                        ev.color,
                        cam_right,
                        cam_up,
                        ev.local_time,
                        DepthMode::TestOnly,
                        false,
                        None,
                    );
                }
                AfncNodeKind::LocusBelt(spec) if split.is_dynamic[ev.node_idx] => {
                    paint_locus_belt(
                        fb,
                        scene,
                        node,
                        *spec,
                        ev.parent_world,
                        ev.color,
                        ev.local_time,
                        ev.node_seed,
                        eye,
                        cam_up,
                    );
                }
                AfncNodeKind::Particle(spec) if !spec.is_2d_emitter && split.is_dynamic[ev.node_idx] => {
                    let mut pworld = ev.world;
                    if wind[0].abs() + wind[1].abs() + wind[2].abs() > 1e-4 {
                        pworld[0][3] += wind[0] * 0.5;
                        pworld[1][3] += wind[1] * 0.5;
                        pworld[2][3] += wind[2] * 0.5;
                    }
                    paint_3d_particles(
                        fb,
                        scene,
                        node,
                        spec,
                        pworld,
                        ev.color,
                        eye,
                        cam_right,
                        cam_up,
                        ev.local_time,
                        true,
                    );
                }
                _ => {}
            }
        }

        fb.restore_playfield_camera();
        if post_grade.bloom_lift > 1e-3 {
            let a = ((post_grade.bloom_lift * 0.28).clamp(0.0, 0.09) * 255.0) as u8;
            if a > 0 {
                let r = (post_grade.tint[0] * (0.55 + lights.ambient[0] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                let g = (post_grade.tint[1] * (0.55 + lights.ambient[1] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                let b = (post_grade.tint[2] * (0.55 + lights.ambient[2] * 0.45) * 255.0).clamp(0.0, 255.0) as u8;
                fb.fill_2d_rect(0, 0, fb.width as i32, fb.height as i32, [r, g, b, a], BlendMode::Additive);
            }
        }
    }

    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        match &node.kind {
            AfncNodeKind::Sprite(spec) if !is_2d_backdrop(node, *spec) => {
                paint_2d_sprite(fb, scene, node, *spec, ev.world, ev.color, time_sec);
            }
            AfncNodeKind::Particle(spec) if spec.is_2d_emitter => {
                paint_2d_particles(fb, scene, node, spec, ev.world, ev.color, time_sec);
            }
            _ => {}
        }
    }
}

/// Exact `chusanApp.exe:0x1954670` IR sensor height lookup table (11 rows × `(max_height, flags[5])`)
/// driving `CHU_EF_Airhold_Float_v10.afb` tags `2000..=2004` (`KeyBeamManager::update` `0x00b59ba1`).
pub const IR_HEIGHT_TABLE: [(i32, [u8; 5]); 11] = [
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
pub fn ir_sensor_bar_flags(height_mm: i32) -> [bool; 5] {
    for &(max_h, flags) in &IR_HEIGHT_TABLE {
        if height_mm <= max_h {
            return flags.map(|f| f != 0);
        }
    }
    [false; 5]
}

pub fn paint_air_float_scene(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    visibility: f32,
    active: bool,
    ir_height_mm: Option<i32>,
    anim_time: f32,
) {
    if scene.nodes.is_empty() || visibility <= 0.001 {
        return;
    }
    let vis = visibility.clamp(0.0, 1.0);
    let root_world = mat4_mul(
        mat4_translate(0.0, 0.0, 65.0 * 16.0),
        mat4_scale(16.0, 16.0, 16.0),
    );
    // `KeyBeamManager::update` (`chusanApp.exe:0x00b59b98..0x00b59de4`):
    // - `tag = 1000` (`0x3e8`): motion `1` while AirHold/AirSlide active, `0` when inactive.
    // - `tags = 2000..=2004` (`0x7d0..=0x7d4`): 5 IR sensor height bars driven by `0x1954670`.
    let ir_flags = ir_height_mm.map_or([false; 5], ir_sensor_bar_flags);
    let tag_motions = [
        (1000_i32, usize::from(active)),
        (2000_i32, usize::from(ir_flags[0])),
        (2001_i32, usize::from(ir_flags[1])),
        (2002_i32, usize::from(ir_flags[2])),
        (2003_i32, usize::from(ir_flags[3])),
        (2004_i32, usize::from(ir_flags[4])),
    ];
    let mut evals = Vec::with_capacity(scene.nodes.len());
    collect_eval_nodes_ex(
        scene,
        scene.root_idx,
        root_world,
        [16.0; 3],
        [1.0, 1.0, 1.0, vis],
        [1.0, 1.0, 1.0, vis],
        u32::MAX,
        u32::MAX,
        anim_time,
        true,
        None,
        None,
        Some(&tag_motions),
        None,
        None,
        0,
        &mut evals,
    );

    let (eye, target) = fb.active_camera_eye_target();
    let (cam_right, cam_up) = camera_basis(eye, target);

    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        let tag = node.duration_or_tag;
        match node.kind {
            AfncNodeKind::Sprite3D(spec) if tag == 1000 && ev.color[3] > 0.005 => {
                paint_sprite3d(
                    fb,
                    scene,
                    spec,
                    node.blend_hint,
                    ev.world,
                    ev.color,
                    cam_right,
                    cam_up,
                    ev.local_time,
                    DepthMode::None,
                    false,
                    None,
                );
            }
            AfncNodeKind::Sprite(spec)
                if (2000..=2004).contains(&tag)
                    && ir_flags[(tag - 2000) as usize]
                    && ev.color[3] > 0.005 =>
            {
                // `tags 2000..=2004` are 2D screen-space `1920x1080` IR sensor height bars
                // (`CHU_EF_Airline_00_v10.dds`); pass identity transform so `root_world`'s
                // 3D `16x` playfield scale does not distort 2D pixel coordinates.
                paint_2d_sprite(fb, scene, node, spec, mat4_scale(1.0, 1.0, 1.0), ev.color, ev.local_time);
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
    fb: &mut Framebuffer,
    scene: &AfncScene,
    tag_motions: &[(i32, usize)],
    pop_tag100: Option<(f32, f32, f32)>,
    root_tint: [f32; 4],
    time_sec: f32,
) {
    if scene.nodes.is_empty() || root_tint[3] <= 0.005 {
        return;
    }
    // `AcroCounter*::Init` places `tag=1000` at cabinet `[0, 0, -65]`, which equals playfield
    // `[0, 0, 0]` (judgment line Z=0), scaled by the standard 16 playfield units per cabinet unit.
    let root_world = mat4_scale(16.0, 16.0, 16.0);
    let mut evals = Vec::with_capacity(scene.nodes.len());
    collect_eval_nodes_ex(
        scene,
        scene.root_idx,
        root_world,
        [16.0; 3],
        root_tint,
        root_tint,
        u32::MAX,
        u32::MAX,
        time_sec,
        true,
        None,
        None,
        Some(tag_motions),
        pop_tag100,
        None,
        0,
        &mut evals,
    );

    let (eye, target) = fb.active_camera_eye_target();
    let (cam_right, cam_up) = camera_basis(eye, target);

    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        if let AfncNodeKind::Sprite3D(mut spec) = node.kind {
            // Skip digits/commas moved off-camera by their hidden motion (`mot[10]` / `mot[0]`).
            if ev.world[1][3] < -500.0 || ev.world[2][3] > 500.0 {
                continue;
            }
            if let Some(uv) = ev.uv_crop {
                spec.uv_crop = Some(uv);
            }
            paint_sprite3d(
                fb,
                scene,
                spec,
                node.blend_hint,
                ev.world,
                ev.color,
                cam_right,
                cam_up,
                ev.local_time,
                DepthMode::None,
                false,
                None,
            );
        }
    }
}

pub fn paint_notefield_scene(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    time_sec: f32,
    field_color: u8,
) {
    if scene.nodes.is_empty() {
        return;
    }

    let mot_idx = usize::from(5u8.saturating_sub(field_color.min(5)));
    let root_world = mat4_mul(
        mat4_translate(0.0, 0.0, 65.0 * 16.0),
        mat4_scale(16.0, 16.0, 16.0),
    );
    let mut evals = Vec::with_capacity(scene.nodes.len());
    collect_eval_nodes(scene, scene.root_idx, root_world, [16.0; 3], [1.0; 4], [1.0; 4], u32::MAX, u32::MAX, time_sec, false, None, Some(mot_idx), None, 0, &mut evals);

    let (eye, target) = fb.active_camera_eye_target();
    let (cam_right, cam_up) = camera_basis(eye, target);
    let nf_lights = StageLights {
        ambient: [0.68, 0.68, 0.70],
        parallel: vec![StageLightParallel {
            dir_to_light: normalize([0.0, 0.85, 0.52]),
            color: [0.55, 0.55, 0.55],
            mask: u32::MAX,
        }],
        ..StageLights::default()
    };
    let deck_z_clip = Some((-6961.0, 241.0));
    let is_deck_backing_quad = |node: &AfncNode| -> bool {
        match node.kind {
            AfncNodeKind::Quad3D(spec) => {
                node.duration_or_tag == 100 || (node.blend_hint == 3 && spec.width >= 32.0)
            }
            AfncNodeKind::Sprite3D(spec) => {
                node.duration_or_tag == 100 || (node.blend_hint == 3 && spec.width >= 32.0)
            }
            _ => false,
        }
    };

    // Draw deck backing quads/sprites first (`tag == 100` decks like `stage001002`, `002101`,
    // `005501`, `005901`, `000057`, `010201`, and `tag == -1` `bl=3` full-width under-layers at
    // `Y <= 0` like `stage000004`, `000058`, `009401`, `010601`), then `tag == 100` SVO deck
    // models (including `bl=6` Multiply overlays), all clipped to the visible lane Z slab.
    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        if !is_deck_backing_quad(node) {
            continue;
        }
        match node.kind {
            AfncNodeKind::Quad3D(spec) => {
                paint_3d_quad(
                    fb,
                    scene,
                    spec,
                    node.blend_hint,
                    ev.world,
                    ev.color,
                    node.uv_scroll,
                    node.uv_scale,
                    time_sec,
                    false,
                    deck_z_clip,
                );
            }
            AfncNodeKind::Sprite3D(spec) => {
                paint_sprite3d(
                    fb,
                    scene,
                    spec,
                    node.blend_hint,
                    ev.world,
                    ev.color,
                    cam_right,
                    cam_up,
                    time_sec,
                    DepthMode::None,
                    true,
                    deck_z_clip,
                );
            }
            _ => {}
        }
    }

    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        if let AfncNodeKind::Model(spec) = node.kind
            && node.duration_or_tag == 100
        {
            for pass in [SvoPass::Opaque, SvoPass::TranslucentAlpha, SvoPass::TranslucentAdditive] {
                paint_svo_model(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    ev.color,
                    u32::MAX,
                    &nf_lights,
                    StagePostGrade::default(),
                    eye,
                    cam_right,
                    cam_up,
                    time_sec,
                    pass,
                    false,
                    deck_z_clip,
                );
            }
        }
    }

    for ev in &evals {
        let node = &scene.nodes[ev.node_idx];
        if node.duration_or_tag == 100 || is_deck_backing_quad(node) {
            continue;
        }
        match node.kind {
            AfncNodeKind::Model(spec) => {
                for pass in [SvoPass::Opaque, SvoPass::TranslucentAlpha, SvoPass::TranslucentAdditive] {
                    paint_svo_model(
                        fb,
                        scene,
                        node,
                        spec,
                        ev.world,
                        ev.color,
                        u32::MAX,
                        &nf_lights,
                        StagePostGrade::default(),
                        eye,
                        cam_right,
                        cam_up,
                        time_sec,
                        pass,
                        false,
                        None,
                    );
                }
            }
            AfncNodeKind::Quad3D(spec) => {
                paint_3d_quad(
                    fb,
                    scene,
                    spec,
                    node.blend_hint,
                    ev.world,
                    ev.color,
                    node.uv_scroll,
                    node.uv_scale,
                    time_sec,
                    false,
                    None,
                );
            }
            AfncNodeKind::Sprite3D(spec) => {
                paint_sprite3d(
                    fb,
                    scene,
                    spec,
                    node.blend_hint,
                    ev.world,
                    ev.color,
                    cam_right,
                    cam_up,
                    time_sec,
                    DepthMode::None,
                    true,
                    None,
                );
            }
            _ => {}
        }
    }
}

static DEFAULT_NOTE_LIGHTS: LazyLock<StageLights> = LazyLock::new(|| StageLights {
    ambient: [0.82, 0.82, 0.82],
    parallel: vec![StageLightParallel {
        dir_to_light: normalize([0.0, 0.85, 0.52]),
        color: [0.30, 0.30, 0.30],
        mask: u32::MAX,
    }],
    ..StageLights::default()
});

#[expect(clippy::too_many_arguments, reason = "3D SVO note placement parameters")]
pub fn paint_svo_model_at(
    fb: &mut Framebuffer,
    svo: &SvoModel,
    uvc_uv: Option<&UvcAnim>,
    pos: [f32; 3],
    rot_rad: [f32; 3],
    scale: [f32; 3],
    tint: [f32; 4],
    time_sec: f32,
    z_clip: Option<(f32, f32)>,
) {
    if tint[3] <= 0.005 {
        return;
    }
    let world = mat4_trs(pos, rot_rad, scale);
    let (eye, target) = fb.active_camera_eye_target();
    let (cam_right, cam_up) = camera_basis(eye, target);
    let note_lights = &*DEFAULT_NOTE_LIGHTS;
    let fast_mask = if tint[3] >= 0.98 { svo.pass_mask } else { 0b111 };
    for (bit, pass) in [
        (1u8 << 0, SvoPass::Opaque),
        (1u8 << 1, SvoPass::TranslucentAlpha),
        (1u8 << 2, SvoPass::TranslucentAdditive),
    ] {
        if (fast_mask & bit) == 0 {
            continue;
        }
        paint_svo_direct(
            fb,
            svo,
            None,
            uvc_uv,
            &[],
            0,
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
            cam_right,
            cam_up,
            time_sec,
            pass,
            false,
            z_clip,
        );
    }
}

/// Renders one gameplay hit/hold VFX instance (`CHU_EF_*.afb`) directly inside the active
/// 3D playfield camera at `world_pos` (e.g., on the judge line or air note position).
pub fn paint_vfx_instance(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    world_pos: [f32; 3],
    scale: f32,
    elapsed_sec: f32,
    tint: [f32; 4],
    looping: bool,
) {
    paint_vfx_instance_tagged(fb, scene, world_pos, [scale, scale, scale], elapsed_sec, tint, looping, None, None);
}

/// Renders one gameplay hit/hold VFX instance with optional particle emitter variant filtering
/// (e.g. `CHU_EF_Tap_bomb_v10.afb` packs JC/Justice/Attack flares as emitters `0`, `1`, `2`).
#[expect(clippy::too_many_arguments, reason = "VFX playback parameters")]
pub fn paint_vfx_instance_filtered(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    world_pos: [f32; 3],
    scale: f32,
    elapsed_sec: f32,
    tint: [f32; 4],
    looping: bool,
    particle_variant: Option<usize>,
) {
    paint_vfx_instance_tagged(
        fb,
        scene,
        world_pos,
        [scale, scale, scale],
        elapsed_sec,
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
pub fn paint_vfx_instance_tagged(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    world_pos: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_sec: f32,
    tint: [f32; 4],
    looping: bool,
    tag_filter: Option<i32>,
    particle_variant: Option<usize>,
) {
    let seed = position_seed(world_pos);
    paint_vfx_instance_oriented(fb, scene, world_pos, scale_xyz, elapsed_sec, tint, looping, tag_filter, particle_variant, false, seed);
}

/// Like [`paint_vfx_instance_tagged`] (one-shot, upright), with the random values of mode-4
/// channels drawn from `seed`: pass something unique to the spawn so repeated hits differ.
#[expect(clippy::too_many_arguments, reason = "VFX playback parameters")]
pub fn paint_vfx_instance_seeded(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    world_pos: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_sec: f32,
    tint: [f32; 4],
    tag_filter: Option<i32>,
    seed: u32,
) {
    paint_vfx_instance_oriented(fb, scene, world_pos, scale_xyz, elapsed_sec, tint, false, tag_filter, None, false, seed);
}

/// Default spawn seed: hits at different places draw different random values.
fn position_seed(p: [f32; 3]) -> u32 {
    hash_u32(p[0].to_bits() ^ hash_u32(p[1].to_bits() ^ hash_u32(p[2].to_bits())))
}

/// Like [`paint_vfx_instance_tagged`], but lays the effect flat on the lane: its local +y
/// points toward the camera along the lane (`CHU_EF_Tap_bomb` sprays its sparks in -y,
/// i.e. up the lane away from the judgment line). `scale_xyz` is in the effect's local axes.
#[allow(clippy::too_many_arguments, reason = "oriented VFX instance draw parameters")]
pub fn paint_vfx_instance_on_lane(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    world_pos: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_sec: f32,
    tint: [f32; 4],
    tag_filter: Option<i32>,
) {
    paint_vfx_instance_oriented(fb, scene, world_pos, scale_xyz, elapsed_sec, tint, false, tag_filter, None, true, position_seed(world_pos));
}

#[allow(clippy::too_many_arguments, reason = "oriented VFX instance draw parameters")]
fn paint_vfx_instance_oriented(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    world_pos: [f32; 3],
    scale_xyz: [f32; 3],
    elapsed_sec: f32,
    tint: [f32; 4],
    looping: bool,
    tag_filter: Option<i32>,
    particle_variant: Option<usize>,
    lay_flat: bool,
    seed: u32,
) {
    if scene.nodes.is_empty() || elapsed_sec < 0.0 || tint[3] <= 0.005 {
        return;
    }
    // One-shot length comes from the scene's own keyframes; scenes without a native fade-out
    // (`CHU_EF_Tap_KeyBeam_v10`) get the short fallback envelope below.
    if !looping && elapsed_sec > scene.duration_sec.max(0.26) {
        return;
    }

    let rot = if lay_flat { [std::f32::consts::FRAC_PI_2, 0.0, 0.0] } else { [0.0; 3] };
    let root_world = mat4_trs(world_pos, rot, scale_xyz);
    let mut evals = Vec::with_capacity(scene.nodes.len());
    collect_eval_nodes(scene, scene.root_idx, root_world, scale_xyz, tint, tint, u32::MAX, u32::MAX, elapsed_sec, !looping, tag_filter, None, None, seed, &mut evals);

    let vfx_lights = StageLights {
        ambient: [1.0, 1.0, 1.0],
        ..StageLights::default()
    };
    let (eye, target) = fb.active_camera_eye_target();
    let (cam_right, cam_up) = camera_basis(eye, target);

    // Only skip the fallback end fade-out if the scene actually fades its `T300` alpha down
    // near zero at the end (e.g., `CHU_EF_Tap_KeyBeam_v10.afb` only has a 3-frame fade-in).
    let has_native_fade = evals.iter().any(|ev| {
        let n = &scene.nodes[ev.node_idx];
        n.color_keys.len() > 1 && n.color_keys.last().is_some_and(|k| k.color[3] <= 0.08)
    });
    let env_alpha = if looping || has_native_fade {
        1.0
    } else {
        let dur = scene.duration_sec.clamp(0.18, 0.26);
        let u = (elapsed_sec / dur).clamp(0.0, 1.0);
        if u >= 1.0 {
            0.0
        } else if u > 0.45 {
            ((1.0 - u) / 0.55).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    if env_alpha <= 0.005 {
        return;
    }

    let uniform_scale = (scale_xyz[0].abs() + scale_xyz[1].abs() + scale_xyz[2].abs()) / 3.0;
    let mut particle_idx = 0usize;
    for ev in &evals {
        let mut col = ev.color;
        col[3] *= env_alpha;
        let node = &scene.nodes[ev.node_idx];
        match &node.kind {
            AfncNodeKind::Model(spec) => {
                for pass in [SvoPass::Opaque, SvoPass::TranslucentAlpha, SvoPass::TranslucentAdditive] {
                    paint_svo_model(
                        fb,
                        scene,
                        node,
                        *spec,
                        ev.world,
                        col,
                        u32::MAX,
                        &vfx_lights,
                        StagePostGrade::default(),
                        eye,
                        cam_right,
                        cam_up,
                        elapsed_sec,
                        pass,
                        false,
                        None,
                    );
                }
            }
            AfncNodeKind::Sprite3D(spec) => {
                paint_sprite3d(fb, scene, *spec, node.blend_hint, ev.world, col, cam_right, cam_up, elapsed_sec, DepthMode::None, false, None);
            }
            AfncNodeKind::Particle(spec) => {
                let my_idx = particle_idx;
                particle_idx += 1;
                if particle_variant.is_some_and(|want| want != my_idx) {
                    continue;
                }
                paint_3d_particles(
                    fb,
                    scene,
                    node,
                    spec,
                    ev.world,
                    col,
                    eye,
                    cam_right,
                    cam_up,
                    elapsed_sec,
                    false,
                );
            }
            AfncNodeKind::Sprite(spec) => {
                if let Some(tidx) = spec.texture_idx
                    && let Some((tex, is_dxt1)) = scene.dds(tidx)
                {
                    let center = mat4_point(ev.world, [0.0, 0.0, 0.0]);
                    let half_w = (spec.width * 0.025).clamp(1.0, 14.0) * uniform_scale;
                    let half_h = (spec.height * 0.025).clamp(1.0, 14.0) * uniform_scale;
                    let (u0, v0, u1, v1) = eval_flipbook_uv(spec.flipbook, elapsed_sec);
                    let blend = resolve_blend_hint(node.blend_hint, particle_blend(is_dxt1, true));
                    let c = if blend == BlendMode::Additive {
                        [col[0] * col[3], col[1] * col[3], col[2] * col[3], 1.0]
                    } else {
                        col
                    };
                    let quad = billboard_quad(center, cam_right, cam_up, half_w, half_h, (u0, v0, u1, v1), c);
                    fb.draw_quad_textured(quad, tex, spec.wrap, blend, [1.0; 4]);
                }
            }
            AfncNodeKind::Quad3D(spec) => {
                let mut q = *spec;
                q.width /= VFX_QUAD_UNITS;
                q.height /= VFX_QUAD_UNITS;
                let additive = node.blend_hint == 4 || q.texture_idx.and_then(|t| scene.dds(t)).is_some_and(|(_, dxt1)| dxt1);
                let c = if additive { [col[0] * col[3], col[1] * col[3], col[2] * col[3], col[3]] } else { col };
                paint_3d_quad(fb, scene, q, node.blend_hint, ev.world, c, node.uv_scroll, node.uv_scale, elapsed_sec, true, None);
            }
            _ => {}
        }
    }
}

/// Authored size units per local unit for `Quad3D` nodes inside hit-effect scenes.
const VFX_QUAD_UNITS: f32 = 128.0;

#[inline]
const fn resolve_blend_hint(blend_hint: u32, fallback: BlendMode) -> BlendMode {
    match blend_hint {
        3 => BlendMode::Alpha,
        4 => BlendMode::Additive,
        5 => BlendMode::Subtract,
        6 => BlendMode::Multiply,
        _ => fallback,
    }
}

fn collect_follow_offsets(scene: &AfncScene, evals: &[EvalNode]) -> Vec<(i32, [f32; 3])> {
    let mut targets = Vec::new();
    for node in &scene.nodes {
        if let Some(fc) = node.follow
            && !targets.iter().any(|&(t, _)| t == fc.target_tag)
            && let Some(ev) = evals.iter().find(|e| scene.nodes[e.node_idx].duration_or_tag == fc.target_tag)
        {
            targets.push((fc.target_tag, [ev.world[0][3], ev.world[1][3], ev.world[2][3]]));
        }
    }
    targets
}

#[expect(clippy::too_many_arguments, reason = "3D sprite quad parameters")]
fn paint_sprite3d(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    spec: AfncSprite3DSpec,
    blend_hint: u32,
    world: Mat4,
    color: [f32; 4],
    cam_right: [f32; 3],
    cam_up: [f32; 3],
    time_sec: f32,
    depth: DepthMode,
    allow_untextured: bool,
    z_clip: Option<(f32, f32)>,
) {
    let col = [
        color[0] * spec.material_color[0],
        color[1] * spec.material_color[1],
        color[2] * spec.material_color[2],
        color[3] * spec.material_color[3],
    ];
    if col[3] <= 0.005 {
        return;
    }
    let (tex, is_dxt1) = match spec.texture_idx.and_then(|tidx| scene.dds(tidx)) {
        Some((t, dxt1)) => (Some(t), dxt1),
        None if allow_untextured => (None, false),
        None => return,
    };
    let (u0, v0, u1, v1) = match spec.uv_crop {
        Some([a, b, c, d]) => (a, b, c, d),
        None => eval_flipbook_uv(spec.flipbook, time_sec),
    };
    let default_blend = if spec.additive || is_dxt1 { BlendMode::Additive } else { BlendMode::Alpha };
    let blend = resolve_blend_hint(blend_hint, default_blend);
    let c = if blend == BlendMode::Additive {
        [col[0] * col[3], col[1] * col[3], col[2] * col[3], 1.0]
    } else {
        col
    };

    let q = if spec.billboard {
        let center = mat4_point(world, [0.0, 0.0, 0.0]);
        let sx = (world[0][0] * world[0][0] + world[1][0] * world[1][0] + world[2][0] * world[2][0]).sqrt();
        let sy = (world[0][1] * world[0][1] + world[1][1] * world[1][1] + world[2][1] * world[2][1]).sqrt();
        let half_w = spec.width * 0.5 * sx;
        let half_h = spec.height * 0.5 * sy;
        if half_w <= 1e-4 || half_h <= 1e-4 {
            return;
        }
        billboard_quad(center, cam_right, cam_up, half_w, half_h, (u0, v0, u1, v1), c)
    } else {
        let hw = spec.width * 0.5;
        let hh = spec.height * 0.5;
        [
            Vertex::with_color(mat4_point(world, [-hw, hh, 0.0]), [u0, v0], c),
            Vertex::with_color(mat4_point(world, [hw, hh, 0.0]), [u1, v0], c),
            Vertex::with_color(mat4_point(world, [hw, -hh, 0.0]), [u1, v1], c),
            Vertex::with_color(mat4_point(world, [-hw, -hh, 0.0]), [u0, v1], c),
        ]
    };
    if tex.is_none() || z_clip.is_some() {
        let (eye, _) = fb.active_camera_eye_target();
        fb.draw_indexed_mesh_3d_ex(
            &q,
            &[0, 1, 2, 0, 2, 3],
            tex,
            spec.wrap,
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
    } else if let Some(t) = tex {
        fb.draw_tri_textured_depth([q[0], q[1], q[2]], t, spec.wrap, blend, depth, true);
        fb.draw_tri_textured_depth([q[0], q[2], q[3]], t, spec.wrap, blend, depth, true);
    }
}

#[expect(clippy::too_many_arguments, reason = "scene graph traversal state")]
fn collect_eval_nodes(
    scene: &AfncScene,
    node_idx: usize,
    parent_world: Mat4,
    root_scale: [f32; 3],
    parent_color: [f32; 4],
    root_color: [f32; 4],
    parent_light_group: u32,
    parent_light_mask: u32,
    time_sec: f32,
    clamp_one_shot: bool,
    tag_filter: Option<i32>,
    motion_idx: Option<usize>,
    follow_offsets: Option<&[(i32, [f32; 3])]>,
    seed: u32,
    out: &mut Vec<EvalNode>,
) {
    collect_eval_nodes_ex(
        scene,
        node_idx,
        parent_world,
        root_scale,
        parent_color,
        root_color,
        parent_light_group,
        parent_light_mask,
        time_sec,
        clamp_one_shot,
        tag_filter,
        motion_idx,
        None,
        None,
        follow_offsets,
        seed,
        out,
    );
}

#[expect(clippy::too_many_arguments, reason = "scene graph traversal state with per-tag overrides")]
fn collect_eval_nodes_ex(
    scene: &AfncScene,
    node_idx: usize,
    parent_world: Mat4,
    root_scale: [f32; 3],
    parent_color: [f32; 4],
    root_color: [f32; 4],
    parent_light_group: u32,
    parent_light_mask: u32,
    time_sec: f32,
    clamp_one_shot: bool,
    tag_filter: Option<i32>,
    motion_idx: Option<usize>,
    tag_motions: Option<&[(i32, usize)]>,
    tag100_pop: Option<(f32, f32, f32)>,
    follow_offsets: Option<&[(i32, [f32; 3])]>,
    seed: u32,
    out: &mut Vec<EvalNode>,
) {
    let Some(node) = scene.nodes.get(node_idx) else {
        return;
    };
    let light_group = match node.kind {
        AfncNodeKind::LightGroup(m) => m,
        _ => parent_light_group,
    };
    let light_mask = match node.kind {
        AfncNodeKind::LightMask(m) => m,
        _ => parent_light_mask,
    };
    let local_time = match node.kind {
        AfncNodeKind::TimeRate(rate) => time_sec * rate,
        _ => time_sec,
    };
    let effective_motion = tag_motions
        .and_then(|tm| tm.iter().find(|&&(tag, _)| tag == node.duration_or_tag).map(|&(_, mi)| mi))
        .or(motion_idx);
    let node_seed = hash_u32(seed ^ u32::try_from(node_idx).unwrap_or(0).wrapping_mul(0x9e37_79b9));
    let mut local = eval_node_local_matrix(node, local_time, clamp_one_shot, effective_motion, node_seed);
    if node.duration_or_tag == 100
        && let Some((pop_sx, pop_sz, pop_tz_cab)) = tag100_pop
        && ((pop_sx - 1.0).abs() > 1e-4 || (pop_sz - 1.0).abs() > 1e-4 || pop_tz_cab.abs() > 1e-4)
    {
        // Scale around `tag=100`'s authored Z baseline (`local[2][3]`, `-55.0` cab) so digits
        // stay centered horizontally at X=0 while expanding upward along `-Z`.
        let base_z = local[2][3];
        let pop_m = mat4_mul(
            mat4_translate(0.0, 0.0, base_z + pop_tz_cab),
            mat4_mul(mat4_scale(pop_sx, 1.0, pop_sz), mat4_translate(0.0, 0.0, -base_z)),
        );
        local = mat4_mul(pop_m, local);
    }
    let effective_parent = if node.detach_transform {
        let origin = mat4_point(parent_world, [0.0, 0.0, 0.0]);
        mat4_mul(
            mat4_translate(origin[0], origin[1], origin[2]),
            mat4_scale(root_scale[0], root_scale[1], root_scale[2]),
        )
    } else {
        parent_world
    };
    let mut base_world = mat4_mul(effective_parent, local);
    if let (Some(fc), Some(offsets)) = (node.follow, follow_offsets)
        && let Some(&(_, offset)) = offsets.iter().find(|&&(t, _)| t == fc.target_tag)
    {
        base_world = mat4_mul(mat4_translate(offset[0], offset[1], offset[2]), base_world);
    }
    let (active_color_keys, active_default_color) = select_node_color_keys(node, effective_motion);
    let node_col = eval_node_color_keys(active_color_keys, active_default_color, local_time, clamp_one_shot);
    let uv_crop = select_node_uv_crop(node, effective_motion);
    // Nodes flagged with `detach_transform` (e.g. `chu_ef_slidekeep_lightball.dds` parented under
    // the fading `CHU_EF_Glow_Ring_01_v10.dds` in `CHU_EF_Slide_Keep_v10.afb`) detach from their
    // immediate parent's animated scale and alpha curve, inheriting only the root tint.
    let effective_parent_color = if node.detach_transform { root_color } else { parent_color };
    let color = [
        effective_parent_color[0] * node_col[0],
        effective_parent_color[1] * node_col[1],
        effective_parent_color[2] * node_col[2],
        effective_parent_color[3] * node_col[3],
    ];
    let node_col2 = eval_node_color_keys(&node.color_keys_secondary, node.color_secondary, local_time, clamp_one_shot);
    let color_secondary = [
        effective_parent_color[0] * node_col2[0],
        effective_parent_color[1] * node_col2[1],
        effective_parent_color[2] * node_col2[2],
        effective_parent_color[3] * node_col2[3],
    ];

    let filter_children = tag_filter.is_some_and(|t| {
        node.duration_or_tag == 100 && t < 1000 || node.node_type == 2 && (1000..2000).contains(&t)
    });

    if node.instances.is_empty() {
        out.push(EvalNode {
            node_idx,
            world: base_world,
            parent_world: effective_parent,
            color,
            color_secondary,
            uv_crop,
            light_group,
            light_mask,
            local_time,
            node_seed,
        });
        for &child_idx in &node.children {
            if filter_children
                && let Some(want) = tag_filter
                && let Some(child) = scene.nodes.get(child_idx)
                && child.duration_or_tag > 0
                && child.duration_or_tag != want
            {
                continue;
            }
            collect_eval_nodes_ex(
                scene,
                child_idx,
                base_world,
                root_scale,
                color,
                root_color,
                light_group,
                light_mask,
                local_time,
                clamp_one_shot,
                tag_filter,
                motion_idx,
                tag_motions,
                tag100_pop,
                follow_offsets,
                node_seed,
                out,
            );
        }
    } else {
        for (inst_no, inst) in (1_u32..).zip(&node.instances) {
            let inst_seed = hash_u32(node_seed ^ inst_no.wrapping_mul(0x85eb_ca6b));
            let inst_m = mat4_trs(
                inst.pos,
                [inst.rot_deg[0].to_radians(), inst.rot_deg[1].to_radians(), inst.rot_deg[2].to_radians()],
                inst.scale,
            );
            let world = mat4_mul(base_world, inst_m);
            out.push(EvalNode {
                node_idx,
                world,
                parent_world: effective_parent,
                color,
                color_secondary,
                uv_crop,
                light_group,
                light_mask,
                local_time,
                node_seed: inst_seed,
            });
            for &child_idx in &node.children {
                if filter_children
                    && let Some(want) = tag_filter
                    && let Some(child) = scene.nodes.get(child_idx)
                    && child.duration_or_tag > 0
                    && child.duration_or_tag != want
                {
                    continue;
                }
                collect_eval_nodes_ex(
                    scene,
                    child_idx,
                    world,
                    root_scale,
                    color,
                    root_color,
                    light_group,
                    light_mask,
                    local_time,
                    clamp_one_shot,
                    tag_filter,
                    motion_idx,
                    tag_motions,
                    tag100_pop,
                    follow_offsets,
                    inst_seed,
                    out,
                );
            }
        }
    }
}

fn select_node_uv_crop(node: &AfncNode, motion_idx: Option<usize>) -> Option<[f32; 4]> {
    let base_crop = match node.kind {
        AfncNodeKind::Sprite3D(spec) => spec.uv_crop,
        _ => None,
    };
    if let Some(mi) = motion_idx
        && !node.alt_motions.is_empty()
    {
        let want_id = i32::try_from(mi).unwrap_or(0);
        if node.primary_mot_id == want_id {
            return base_crop;
        }
        if let Some(alt) = node.alt_motions.iter().find(|m| m.mot_id == want_id) {
            return alt.uv_crop.or(base_crop);
        }
    }
    base_crop
}

fn eval_node_color_keys(keys: &[AfncColorKey], default_color: [f32; 4], time_sec: f32, clamp_one_shot: bool) -> [f32; 4] {
    if keys.is_empty() {
        return default_color;
    }
    if keys.len() == 1 {
        return keys[0].color;
    }
    let total_frames: f32 = keys.iter().skip(1).map(|k| k.frames.max(0.0)).sum();
    if total_frames <= 1e-4 {
        return keys.last().map_or(default_color, |k| k.color);
    }
    let mut f = time_sec * 60.0;
    if clamp_one_shot {
        f = f.clamp(0.0, total_frames);
    } else {
        f = f.rem_euclid(total_frames);
    }
    for i in 1..keys.len() {
        let seg = keys[i].frames.max(0.0);
        if f <= seg || i + 1 == keys.len() {
            let a = keys[i - 1].color;
            let b = keys[i].color;
            let t = if seg > 1e-4 { (f / seg).clamp(0.0, 1.0) } else { 1.0 };
            return [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                a[3] + (b[3] - a[3]) * t,
            ];
        }
        f -= seg;
    }
    keys.last().map_or(default_color, |k| k.color)
}

fn select_node_color_keys(node: &AfncNode, motion_idx: Option<usize>) -> (&[AfncColorKey], [f32; 4]) {
    if let Some(mi) = motion_idx
        && !node.alt_motions.is_empty()
    {
        let want_id = i32::try_from(mi).unwrap_or(0);
        if node.primary_mot_id == want_id {
            return (&node.color_keys, node.color);
        }
        if let Some(alt) = node.alt_motions.iter().find(|m| m.mot_id == want_id) {
            if !alt.color_keys.is_empty() {
                return (&alt.color_keys, alt.color_keys[0].color);
            }
            return (&node.color_keys, node.color);
        }
        if let Some(alt) = node
            .alt_motions
            .iter()
            .min_by_key(|m| (m.mot_id - want_id).abs())
            && !alt.color_keys.is_empty()
        {
            return (&alt.color_keys, alt.color_keys[0].color);
        }
    }
    (&node.color_keys, node.color)
}

fn eval_node_local_matrix(
    node: &AfncNode,
    time_sec: f32,
    clamp_one_shot: bool,
    motion_idx: Option<usize>,
    seed: u32,
) -> Mat4 {
    let channels: &[AfncTransformChannel] = match motion_idx {
        Some(mi) if !node.alt_motions.is_empty() => {
            let want_id = i32::try_from(mi).unwrap_or(0);
            if node.primary_mot_id == want_id {
                &node.transform_channels
            } else if let Some(alt) = node.alt_motions.iter().find(|m| m.mot_id == want_id) {
                if alt.transform_channels.is_empty() {
                    &node.transform_channels
                } else {
                    &alt.transform_channels
                }
            } else if let Some(alt) = node.alt_motions.iter().min_by_key(|m| (m.mot_id - want_id).abs())
                && !alt.transform_channels.is_empty()
            {
                &alt.transform_channels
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
    let mut saw_rot = false;
    let mut rot_before_trans = false;
    for ch in channels {
        if ch.target_id != 0 {
            continue;
        }
        if ch.channel == 1 {
            saw_rot = true;
        } else if ch.channel == 0 && saw_rot {
            rot_before_trans = true;
            break;
        }
    }
    if rot_before_trans && node.transform_keys.is_empty() {
        let mut m = IDENTITY;
        for (ch_no, ch) in (1_u32..).zip(channels) {
            if ch.target_id != 0 {
                continue;
            }
            let v = eval_t100_channel(*ch, time_sec, clamp_one_shot, hash_u32(seed ^ ch_no.wrapping_mul(0xc2b2_ae35)));
            let step = match ch.channel {
                0 => mat4_translate(v[0], v[1], v[2]),
                1 => mat4_trs([0.0; 3], [v[0].to_radians(), v[1].to_radians(), v[2].to_radians()], [1.0; 3]),
                2 if v[0].abs() + v[1].abs() + v[2].abs() > 1e-4 => mat4_scale(
                    if v[0].abs() < 1e-4 { 1.0 } else { v[0] },
                    if v[1].abs() < 1e-4 { 1.0 } else { v[1] },
                    if v[2].abs() < 1e-4 { 1.0 } else { v[2] },
                ),
                _ => IDENTITY,
            };
            m = mat4_mul(m, step);
        }
        return m;
    }
    let mut t = [0.0_f32; 3];
    let mut r_deg = [0.0_f32; 3];
    let mut s = [1.0_f32; 3];
    let mut s_vel = [0.0_f32; 3];

    for (ch_no, ch) in (1_u32..).zip(channels) {
        if ch.target_id != 0 {
            continue;
        }
        let v = eval_t100_channel(*ch, time_sec, clamp_one_shot, hash_u32(seed ^ ch_no.wrapping_mul(0xc2b2_ae35)));
        match ch.channel {
            0 => {
                t[0] += v[0];
                t[1] += v[1];
                t[2] += v[2];
            }
            1 => {
                r_deg[0] += v[0];
                r_deg[1] += v[1];
                r_deg[2] += v[2];
            }
            2 => {
                if ch.mode == 1 || ch.mode == 5 {
                    // Velocity scale channels (`mode 1`/`5`, e.g. `hamon_02` expanding ring) add to base scale.
                    s_vel[0] += v[0];
                    s_vel[1] += v[1];
                    s_vel[2] += v[2];
                } else if v[0].abs() + v[1].abs() + v[2].abs() > 1e-4 {
                    // Static/oscillating scale channels multiply; guard uninitialized zero axes.
                    s[0] *= if v[0].abs() < 1e-4 { 1.0 } else { v[0] };
                    s[1] *= if v[1].abs() < 1e-4 { 1.0 } else { v[1] };
                    s[2] *= if v[2].abs() < 1e-4 { 1.0 } else { v[2] };
                }
            }
            _ => {}
        }
    }
    s[0] += s_vel[0];
    s[1] += s_vel[1];
    s[2] += s_vel[2];

    if !node.transform_keys.is_empty() {
        if let Some((val, has_t0)) = eval_t106_channel(&node.transform_keys, 0, t, time_sec, clamp_one_shot) {
            if has_t0 {
                t[0] += val[0];
                t[1] += val[1];
                t[2] += val[2];
            } else {
                t = val;
            }
        }
        if let Some((val, has_t0)) = eval_t106_channel(&node.transform_keys, 1, r_deg, time_sec, clamp_one_shot) {
            if has_t0 {
                r_deg[0] += val[0];
                r_deg[1] += val[1];
                r_deg[2] += val[2];
            } else {
                r_deg = val;
            }
        }
        if let Some((val, _)) = eval_t106_channel(&node.transform_keys, 2, [1.0, 1.0, 1.0], time_sec, clamp_one_shot) {
            s[0] *= val[0];
            s[1] *= val[1];
            s[2] *= val[2];
        }
    }

    mat4_trs(t, [r_deg[0].to_radians(), r_deg[1].to_radians(), r_deg[2].to_radians()], s)
}

/// Evaluates pre-sorted `T106` keyframes for `channel` (`0=pos, 1=rot, 2=scale`) at `time_sec` (60 fps)
/// without heap allocation. Returns `(value, had_explicit_frame_zero)`.
fn eval_t106_channel(
    keys: &[AfncTransformKey],
    channel: u32,
    implicit_t0: [f32; 3],
    time_sec: f32,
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
    let has_t0 = first_f <= 1e-3;
    let last_k = slice[slice.len() - 1];
    let max_f = last_k.frame.max(0.0);
    if max_f <= 1e-4 || (slice.len() == 1 && has_t0) {
        return Some((last_k.value, has_t0));
    }
    let f = if clamp_one_shot {
        (time_sec * 60.0).clamp(0.0, max_f)
    } else {
        (time_sec * 60.0).rem_euclid(max_f)
    };

    if !has_t0 && f <= first_f {
        let u = (f / first_f.max(1e-4)).clamp(0.0, 1.0);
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
            let span = (f1 - f0).max(1e-4);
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

fn eval_t100_channel(ch: AfncTransformChannel, time_sec: f32, clamp_one_shot: bool, seed: u32) -> [f32; 3] {
    // Mode 4 without an endpoint: a random value drawn once per spawn (`seed`). Translation and
    // rotation pick from `±start` (`chu_ef_exbg_center` spins its sweep to a random 0–360°,
    // `chu_ef_exbg_nml` scatters its streak walls by `±(20, 5, 10)`); scale picks one factor
    // from `1..=start` for all axes (`chu_ef_exbg_rotLeft` grows its swirl 1–8×).
    if ch.mode == 4 && !ch.has_end {
        if ch.channel == 2 {
            let r = rand01(hash_u32(seed));
            return [1.0 + (ch.start[0] - 1.0) * r, 1.0 + (ch.start[1] - 1.0) * r, 1.0 + (ch.start[2] - 1.0) * r];
        }
        let r = |axis: u32| rand01(hash_u32(seed ^ axis.wrapping_mul(0x27d4_eb2d))) * 2.0 - 1.0;
        return [ch.start[0] * r(1), ch.start[1] * r(2), ch.start[2] * r(3)];
    }

    let fps = ch.fps.clamp(1.0, 240.0);
    let dur_sec = (ch.duration_frames / fps).max(1.0 / 60.0);

    // Mode 1: continuous per-frame velocity (e.g., WORLD'S END rotating noise spheres: `0.10 deg/frame`).
    if ch.mode == 1 {
        let frames = time_sec * fps;
        return [ch.start[0] * frames, ch.start[1] * frames, ch.start[2] * frames];
    }

    // Mode 5: continuous per-frame velocity using midpoint of start/end velocity range.
    if ch.mode == 5 {
        let frames = time_sec * fps;
        let vel = if ch.has_end {
            [
                f32::midpoint(ch.start[0], ch.delta_or_end[0]),
                f32::midpoint(ch.start[1], ch.delta_or_end[1]),
                f32::midpoint(ch.start[2], ch.delta_or_end[2]),
            ]
        } else {
            ch.start
        };
        return [vel[0] * frames, vel[1] * frames, vel[2] * frames];
    }

    // Static channel: mode == 0 with no endpoint.
    if ch.mode == 0 && !ch.has_end {
        return ch.start;
    }

    // Modes 3, 4, 7: smooth cosine oscillation between `start` and `delta_or_end` over `dur_sec`.
    if ch.mode == 3 || ch.mode == 4 || ch.mode == 7 {
        let u = if clamp_one_shot {
            (time_sec / dur_sec).clamp(0.0, 1.0)
        } else {
            0.5 - 0.5 * ((time_sec / dur_sec) * TAU).cos()
        };
        return [
            ch.start[0] + (ch.delta_or_end[0] - ch.start[0]) * u,
            ch.start[1] + (ch.delta_or_end[1] - ch.start[1]) * u,
            ch.start[2] + (ch.delta_or_end[2] - ch.start[2]) * u,
        ];
    }

    // Mode 0 with explicit endpoint (`has_end`): linear/ping-pong or 360-degree spin.
    let u = if clamp_one_shot {
        (time_sec / dur_sec).clamp(0.0, 1.0)
    } else {
        let is_full_spin = ch.channel == 1
            && ((ch.delta_or_end[0] - ch.start[0]).abs() >= 359.0
                || (ch.delta_or_end[1] - ch.start[1]).abs() >= 359.0
                || (ch.delta_or_end[2] - ch.start[2]).abs() >= 359.0);
        if is_full_spin {
            (time_sec / dur_sec).rem_euclid(1.0)
        } else {
            let phase = (time_sec / dur_sec).rem_euclid(2.0);
            if phase <= 1.0 { phase } else { 2.0 - phase }
        }
    };

    [
        ch.start[0] + (ch.delta_or_end[0] - ch.start[0]) * u,
        ch.start[1] + (ch.delta_or_end[1] - ch.start[1]) * u,
        ch.start[2] + (ch.delta_or_end[2] - ch.start[2]) * u,
    ]
}

fn resolve_stage_camera(scene: &AfncScene, evals: &[EvalNode], time_sec: f32) -> ([f32; 3], [f32; 3]) {
    let mut eye: Option<[f32; 3]> = None;
    let mut target: Option<[f32; 3]> = None;

    // 1. Prefer `dur == 1000` (eye) and `dur == 999 || 1001` (target) evaluated through parent hierarchy.
    for ev in evals {
        let node = &scene.nodes[ev.node_idx];
        if node.node_type == 3 && node.duration_or_tag == 1000 && eye.is_none() {
            eye = Some(mat4_point(ev.world, [0.0, 0.0, 0.0]));
        } else if node.node_type == 3 && (node.duration_or_tag == 999 || node.duration_or_tag == 1001) && target.is_none() {
            target = Some(mat4_point(ev.world, [0.0, 0.0, 0.0]));
        }
    }

    // 2. Fallback to `Camera` (`6000001`) node's own `T100` target_id=1 (eye) & target_id=2 (target)
    //    transformed by its parent hierarchy (used by WORLD'S END `stage000000`).
    if eye.is_none() || target.is_none() {
        for ev in evals {
            let node = &scene.nodes[ev.node_idx];
            if !matches!(node.kind, AfncNodeKind::Camera(_)) {
                continue;
            }
            if eye.is_none()
                && let Some(ch) = node.transform_channels.iter().find(|c| c.target_id == 1 && c.channel == 0)
            {
                let local_eye = eval_t100_channel(*ch, time_sec, false, 0);
                eye = Some(mat4_point(ev.world, local_eye));
            }
            if target.is_none()
                && let Some(ch) = node.transform_channels.iter().find(|c| c.target_id == 2 && c.channel == 0)
            {
                let local_tgt = eval_t100_channel(*ch, time_sec, false, 0);
                target = Some(mat4_point(ev.world, local_tgt));
            }
        }
    }

    let mut e = eye.unwrap_or(scene.camera_eye);
    let t = target.unwrap_or(scene.camera_target);
    let d2 = (e[0] - t[0]).powi(2) + (e[1] - t[1]).powi(2) + (e[2] - t[2]).powi(2);
    if d2 < 1e-4 {
        e = [t[0], t[1], t[2] + 50.0];
    }
    (e, t)
}

#[expect(clippy::too_many_arguments, reason = "3D quad parameters")]
fn paint_3d_quad(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    spec: AfncQuad3DSpec,
    blend_hint: u32,
    world: Mat4,
    color: [f32; 4],
    uv_scroll: [f32; 2],
    uv_scale: [f32; 2],
    time_sec: f32,
    translucent: bool,
    z_clip: Option<(f32, f32)>,
) {
    if color[3] <= 0.005 {
        return;
    }
    let (tex, is_dxt1) = match spec.texture_idx.and_then(|tidx| scene.dds(tidx)) {
        Some((t, dxt1)) => (Some(t), dxt1),
        None if spec.custom_verts.is_some() => (None, false),
        None => return,
    };
    let frames = time_sec * 60.0;
    let du = uv_scroll[0] * frames;
    let dv = uv_scroll[1] * frames;
    let default_blend = if translucent && is_dxt1 { BlendMode::Additive } else { BlendMode::Alpha };
    let blend = resolve_blend_hint(blend_hint, default_blend);
    let depth = if !spec.horizontal {
        DepthMode::None
    } else if translucent || blend != BlendMode::Alpha {
        DepthMode::TestOnly
    } else {
        DepthMode::TestWrite
    };

    let (verts, indices) = if let Some(cv) = spec.custom_verts {
        let mut out = [Vertex::with_color([0.0; 3], [0.0; 2], [1.0; 4]); 4];
        for (i, v) in cv.iter().enumerate() {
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
                mat4_point(world, v.pos),
                [v.uv[0] * uv_scale[0] + du, v.uv[1] * uv_scale[1] + dv],
                vc,
            );
        }
        (out, [0u32, 1, 2, 2, 1, 3])
    } else {
        let hw = spec.width * 0.5;
        let hh = spec.height * 0.5;
        let corners = if spec.horizontal {
            [
                mat4_point(world, [-hw, 0.0, -hh]),
                mat4_point(world, [hw, 0.0, -hh]),
                mat4_point(world, [hw, 0.0, hh]),
                mat4_point(world, [-hw, 0.0, hh]),
            ]
        } else {
            [
                mat4_point(world, [-hw, hh, 0.0]),
                mat4_point(world, [hw, hh, 0.0]),
                mat4_point(world, [hw, -hh, 0.0]),
                mat4_point(world, [-hw, -hh, 0.0]),
            ]
        };
        let u1 = uv_scale[0] + du;
        let v1 = uv_scale[1] + dv;
        (
            [
                Vertex::with_color(corners[0], [du, dv], color),
                Vertex::with_color(corners[1], [u1, dv], color),
                Vertex::with_color(corners[2], [u1, v1], color),
                Vertex::with_color(corners[3], [du, v1], color),
            ],
            [0u32, 1, 2, 0, 2, 3],
        )
    };

    if tex.is_none() || z_clip.is_some() || spec.custom_verts.is_some() {
        let (eye, _) = fb.active_camera_eye_target();
        fb.draw_indexed_mesh_3d_ex(
            &verts,
            &indices,
            tex,
            spec.wrap,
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
    } else if let Some(t) = tex {
        fb.draw_tri_textured_depth(
            [verts[indices[0] as usize], verts[indices[1] as usize], verts[indices[2] as usize]],
            t,
            spec.wrap,
            blend,
            depth,
            true,
        );
        fb.draw_tri_textured_depth(
            [verts[indices[3] as usize], verts[indices[4] as usize], verts[indices[5] as usize]],
            t,
            spec.wrap,
            blend,
            depth,
            true,
        );
    }
}

fn build_stage_lights(scene: &AfncScene, evals: &[EvalNode]) -> StageLights {
    let mut lights = StageLights {
        ambient: [0.0, 0.0, 0.0],
        ambient_lights: Vec::new(),
        parallel: Vec::new(),
        point: Vec::new(),
        hemisphere: Vec::new(),
        rim: Vec::new(),
        fog: Vec::new(),
    };

    for ev in evals {
        let AfncNodeKind::Light(kind) = scene.nodes[ev.node_idx].kind else {
            continue;
        };
        let c = [ev.color[0], ev.color[1], ev.color[2]];
        let mask = ev.light_mask;
        match kind {
            AfncLightKind::Ambient => {
                lights.ambient_lights.push((c, mask));
                lights.ambient[0] = (lights.ambient[0] + c[0]).clamp(0.0, 2.0);
                lights.ambient[1] = (lights.ambient[1] + c[1]).clamp(0.0, 2.0);
                lights.ambient[2] = (lights.ambient[2] + c[2]).clamp(0.0, 2.0);
            }
            AfncLightKind::Parallel | AfncLightKind::ShadowParallel => {
                let dir = normalize(mat4_dir(ev.world, [0.0, 0.0, -1.0]));
                lights.parallel.push(StageLightParallel { dir_to_light: dir, color: c, mask });
            }
            AfncLightKind::Point { start_radius, end_radius } => {
                let pos = [ev.world[0][3], ev.world[1][3], ev.world[2][3]];
                lights.point.push(StageLightPoint { pos, color: c, start_radius, end_radius, mask });
            }
            AfncLightKind::Hemisphere => {
                let up_dir = normalize(mat4_dir(ev.world, [0.0, 1.0, 0.0]));
                let ground = [ev.color_secondary[0], ev.color_secondary[1], ev.color_secondary[2]];
                lights.hemisphere.push(StageLightHemisphere { up_dir, sky_color: c, ground_color: ground, mask });
            }
            AfncLightKind::Rim { power, intensity } => {
                lights.rim.push(StageLightRim {
                    color: c,
                    power,
                    intensity: (intensity * 0.2).clamp(0.0, 2.0),
                    mask,
                });
            }
            AfncLightKind::Fog { mode, start, end, min_alpha, max_alpha } => {
                lights.fog.push(StageLightFog { mode, start, end, min_alpha, max_alpha, color: c, mask });
            }
            AfncLightKind::ReflectionMap { .. } | AfncLightKind::SphereEnvMap { .. } => {}
        }
    }

    let has_any_light = !lights.ambient_lights.is_empty()
        || !lights.hemisphere.is_empty()
        || !lights.parallel.is_empty()
        || !lights.point.is_empty();
    if !has_any_light {
        lights.ambient = [0.62, 0.62, 0.65];
        lights.parallel.push(StageLightParallel {
            dir_to_light: normalize([0.25, 0.80, 0.55]),
            color: [0.48, 0.48, 0.48],
            mask: u32::MAX,
        });
    } else if lights.ambient_lights.is_empty() && lights.hemisphere.is_empty() {
        lights.ambient = [0.45, 0.45, 0.48];
    }
    lights
}

fn tex_stem(s: &str) -> &str {
    let base = s.rsplit(['/', '\\']).next().unwrap_or(s);
    let no_ext = base.strip_suffix(".dds").or_else(|| base.strip_suffix(".DDS")).unwrap_or(base);
    no_ext.strip_suffix('s').or_else(|| no_ext.strip_suffix('S')).unwrap_or(no_ext)
}

fn tex_override_matches(target: &str, chunk_name: &str, mat_tex_name: &str) -> bool {
    if target.is_empty() {
        return false;
    }
    if (!chunk_name.is_empty() && chunk_name.eq_ignore_ascii_case(target))
        || (!mat_tex_name.is_empty() && mat_tex_name.eq_ignore_ascii_case(target))
    {
        return true;
    }
    let ts = tex_stem(target);
    (!chunk_name.is_empty() && tex_stem(chunk_name).eq_ignore_ascii_case(ts))
        || (!mat_tex_name.is_empty() && tex_stem(mat_tex_name).eq_ignore_ascii_case(ts))
}

#[expect(clippy::too_many_arguments, reason = "3D ribbon trail parameters")]
fn paint_locus_belt(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    spec: AfncLocusBeltSpec,
    parent_world: Mat4,
    node_color: [f32; 4],
    time_sec: f32,
    node_seed: u32,
    eye_pos: [f32; 3],
    cam_up: [f32; 3],
) {
    let Some(tex_idx) = spec.texture_idx else { return };
    let Some((tex, _)) = scene.dds(tex_idx) else { return };
    let base_alpha = node_color[3] * spec.material_color[3];
    if base_alpha <= 0.004 {
        return;
    }

    let steps = (spec.segments as usize).clamp(4, 24);
    let dur_sec = (spec.duration_frames / 60.0).clamp(0.15, 4.0);
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let frac = i as f32 / steps as f32;
        let sample_t = (time_sec - frac * dur_sec).max(0.0);
        let local = eval_node_local_matrix(node, sample_t, false, None, node_seed);
        let w = mat4_mul(parent_world, local);
        pts.push(mat4_point(w, [0.0, 0.0, 0.0]));
    }

    let mut total_dist = 0.0_f32;
    for i in 0..steps {
        let d = [pts[i + 1][0] - pts[i][0], pts[i + 1][1] - pts[i][1], pts[i + 1][2] - pts[i][2]];
        total_dist += (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    }
    if total_dist <= 1e-3 {
        return;
    }

    let blend = if spec.additive { BlendMode::Additive } else { BlendMode::Alpha };
    let mut prev_pair: Option<(Vertex, Vertex)> = None;
    for i in 0..=steps {
        let frac = i as f32 / steps as f32;
        let p = pts[i];
        let tangent = if i == 0 {
            [pts[1][0] - p[0], pts[1][1] - p[1], pts[1][2] - p[2]]
        } else if i == steps {
            [p[0] - pts[i - 1][0], p[1] - pts[i - 1][1], p[2] - pts[i - 1][2]]
        } else {
            [pts[i + 1][0] - pts[i - 1][0], pts[i + 1][1] - pts[i - 1][1], pts[i + 1][2] - pts[i - 1][2]]
        };
        let to_eye = if spec.billboard {
            normalize([eye_pos[0] - p[0], eye_pos[1] - p[1], eye_pos[2] - p[2]])
        } else {
            cam_up
        };
        let mut side = cross(tangent, to_eye);
        let slen = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
        if slen > 1e-5 {
            side = [side[0] / slen, side[1] / slen, side[2] / slen];
        } else {
            side = cam_up;
        }
        let half_w = f32::midpoint(spec.start_width, (spec.end_width - spec.start_width) * frac);
        let fade = (1.0 - frac).clamp(0.0, 1.0);
        let col = [
            node_color[0] * spec.material_color[0],
            node_color[1] * spec.material_color[1],
            node_color[2] * spec.material_color[2],
            base_alpha * fade,
        ];
        let v_top = Vertex::with_color(
            [p[0] + side[0] * half_w, p[1] + side[1] * half_w, p[2] + side[2] * half_w],
            [frac, 0.0],
            col,
        );
        let v_bot = Vertex::with_color(
            [p[0] - side[0] * half_w, p[1] - side[1] * half_w, p[2] - side[2] * half_w],
            [frac, 1.0],
            col,
        );
        if let Some((pt, pb)) = prev_pair {
            fb.draw_tri_textured_depth([pt, v_top, v_bot], tex, spec.wrap, blend, DepthMode::TestOnly, true);
            fb.draw_tri_textured_depth([pt, v_bot, pb], tex, spec.wrap, blend, DepthMode::TestOnly, true);
        }
        prev_pair = Some((v_top, v_bot));
    }
}

#[expect(clippy::too_many_arguments, reason = "3D SVO pass parameters")]
fn paint_svo_model(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    spec: AfncModelSpec,
    node_world: Mat4,
    node_color: [f32; 4],
    light_group: u32,
    lights: &StageLights,
    post_grade: StagePostGrade,
    eye_pos: [f32; 3],
    cam_right: [f32; 3],
    cam_up: [f32; 3],
    time_sec: f32,
    pass: SvoPass,
    use_depth_buffer: bool,
    z_clip: Option<(f32, f32)>,
) {
    let Some(svo) = scene.svo(spec.svo_idx) else {
        return;
    };
    let uvc_anim = spec.uvc_anim_idx.and_then(|i| scene.uvc(i));
    let uvc_uv = spec.uvc_uv_idx.and_then(|i| scene.uvc(i));
    let mut override_textures: Vec<(&str, &GpuTexture)> = Vec::new();
    for ov in &node.texture_overrides {
        if let Some((tex, _)) = scene.dds(ov.res_idx) {
            override_textures.push((ov.target_name.as_str(), tex));
        }
    }
    paint_svo_direct(
        fb,
        svo,
        uvc_anim.map(AsRef::as_ref),
        uvc_uv.map(AsRef::as_ref),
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
        eye_pos,
        cam_right,
        cam_up,
        time_sec,
        pass,
        use_depth_buffer,
        z_clip,
    );
}

fn to_svo_tex_slot(
    tex: &GpuTexture,
    wrap: (crate::dds::WrapMode, crate::dds::WrapMode),
) -> gpui::SvoTexSlot {
    let mw = |w| match w {
        crate::dds::WrapMode::Clamp => gpui::MeshWrap::Clamp,
        crate::dds::WrapMode::Repeat => gpui::MeshWrap::Repeat,
        crate::dds::WrapMode::MirroredRepeat => gpui::MeshWrap::Mirror,
    };
    gpui::SvoTexSlot {
        texture: Some(tex.mesh_texture()),
        wrap: [mw(wrap.0), mw(wrap.1)],
        max_lod: tex.mips().min(4),
    }
}

fn stage_lights_to_gpu(lights: &StageLights, light_group: u32) -> gpui::SvoLightsGpu {
    let mut gpu = gpui::SvoLightsGpu::default();
    if let Some(h) = lights.hemisphere.iter().find(|h| (h.mask & light_group) != 0) {
        gpu.hemi_dir = [h.up_dir[0], h.up_dir[1], h.up_dir[2], 1.0];
        gpu.hemi_sky = [h.sky_color[0], h.sky_color[1], h.sky_color[2], 0.0];
        gpu.hemi_ground = [h.ground_color[0], h.ground_color[1], h.ground_color[2], 0.0];
        gpu.counts[3] = h.mask;
    }
    let mut p_count = 0usize;
    for l in &lights.parallel {
        if (l.mask & light_group) == 0 {
            continue;
        }
        if p_count >= 3 {
            break;
        }
        gpu.parallel_dir[p_count] = [l.dir_to_light[0], l.dir_to_light[1], l.dir_to_light[2], 0.0];
        gpu.parallel_color[p_count] = [l.color[0], l.color[1], l.color[2], 0.0];
        gpu.parallel_masks[p_count] = l.mask;
        p_count += 1;
    }
    gpu.counts[0] = p_count as u32;

    let mut pt_count = 0usize;
    for l in &lights.point {
        if (l.mask & light_group) == 0 {
            continue;
        }
        if pt_count >= 3 {
            break;
        }
        let inv_span = 1.0 / (l.end_radius - l.start_radius).max(1e-3);
        gpu.point_pos_end[pt_count] = [l.pos[0], l.pos[1], l.pos[2], l.end_radius];
        gpu.point_color_invspan[pt_count] = [l.color[0], l.color[1], l.color[2], inv_span];
        gpu.point_masks[pt_count] = l.mask;
        pt_count += 1;
    }
    gpu.counts[1] = pt_count as u32;

    if let Some(r) = lights.rim.iter().find(|r| (r.mask & light_group) != 0) {
        gpu.rim_color_bias = [r.color[0], r.color[1], r.color[2], r.intensity];
        gpu.rim_power_enable = [r.power, 1.0, 0.0, 0.0];
        gpu.parallel_masks[3] = r.mask;
    }

    if let Some(f) = lights.active_fog(light_group) {
        let span = f.end - f.start;
        let inv_span = if span.abs() > 1e-3 { 1.0 / span } else { 0.0 };
        gpu.counts[2] = if f.mode == 2 { 2 } else { 1 };
        gpu.fog_color = [f.color[0], f.color[1], f.color[2], 1.0];
        gpu.fog_range = [f.end, inv_span, f.min_alpha.clamp(0.0, 1.0), f.max_alpha.clamp(0.0, 1.0)];
        gpu.point_masks[3] = f.mask;
    }
    gpu
}

#[expect(clippy::too_many_arguments, reason = "3D SVO mesh draw parameters")]
fn paint_svo_direct(
    fb: &mut Framebuffer,
    svo: &SvoModel,
    uvc_anim: Option<&UvcAnim>,
    uvc_uv: Option<&UvcAnim>,
    override_textures: &[(&str, &GpuTexture)],
    blend_hint: u32,
    node_world: Mat4,
    node_color: [f32; 4],
    uv_scroll: [f32; 2],
    uv_scale: [f32; 2],
    uv1_scroll: [f32; 2],
    uv1_scale: [f32; 2],
    light_group: u32,
    lights: &StageLights,
    post_grade: StagePostGrade,
    _eye_pos: [f32; 3],
    _cam_right: [f32; 3],
    _cam_up: [f32; 3],
    time_sec: f32,
    pass: SvoPass,
    use_depth_buffer: bool,
    z_clip: Option<(f32, f32)>,
) {
    if node_color[3] <= 0.005 {
        return;
    }
    let classify_pass = |mat: &crate::acroarts::svo::SvoMaterial| -> (BlendMode, SvoPass) {
        let blend = resolve_blend_hint(blend_hint, mat.blend);
        let is_trans = !mat.alpha_test
            && (mat.is_translucent
                || blend != BlendMode::Alpha
                || node_color[3] < 0.98);
        let p = if !is_trans {
            SvoPass::Opaque
        } else if matches!(blend, BlendMode::Additive | BlendMode::Subtract) {
            SvoPass::TranslucentAdditive
        } else {
            SvoPass::TranslucentAlpha
        };
        (blend, p)
    };

    if blend_hint == 0 && node_color[3] >= 0.98 {
        let bit = match pass {
            SvoPass::Opaque => 1u8 << 0,
            SvoPass::TranslucentAlpha => 1u8 << 1,
            SvoPass::TranslucentAdditive => 1u8 << 2,
        };
        if (svo.pass_mask & bit) == 0 {
            return;
        }
    } else {
        let has_pass_batch = svo.nodes.iter().any(|n| {
            n.batches.iter().any(|&bi| {
                let Some(batch) = svo.batches.get(bi) else { return false };
                let Some(mat) = svo.materials.get(batch.material_index) else { return false };
                classify_pass(mat).1 == pass
            })
        });
        if !has_pass_batch {
            return;
        }
    }

    // Compute SVO node transforms in model-local space (`IDENTITY` root) so GPU skinning
    // stays in model-local space and `draw.model = node_world` preserves mirrored determinants.
    let mut scratch = std::mem::take(&mut fb.svo_scratch);
    compute_svo_node_worlds_into(
        svo,
        IDENTITY,
        uvc_anim,
        time_sec,
        &mut scratch.resolved,
        &mut scratch.world_mats,
        &mut scratch.visible_flags,
    );

    let cam_idx = fb.push_svo_camera();
    let lights_idx = fb.push_svo_lights(stage_lights_to_gpu(lights, light_group));
    let active_fog = lights.active_fog(light_group).is_some();
    let frames = time_sec * 60.0;
    let t403_off = [uv_scroll[0] * frames, uv_scroll[1] * frames];
    let t403_off1 = [uv1_scroll[0] * frames, uv1_scroll[1] * frames];

    let mut uploaded_bones: Option<(u32, u32)> = None;
    let (z_clip_enabled, z_clip_min, z_clip_max) = match z_clip {
        Some((mn, mx)) => (true, mn, mx),
        None => (false, 0.0, 0.0),
    };

    for (ni, svo_node) in svo.nodes.iter().enumerate() {
        if svo_node.batches.is_empty() || !scratch.visible_flags[ni] {
            continue;
        }
        let local_m = scratch.world_mats[ni];
        for &batch_idx in &svo_node.batches {
            let Some(batch) = svo.batches.get(batch_idx) else { continue };
            let Some(mat) = svo.materials.get(batch.material_index) else { continue };
            let (blend, batch_pass) = classify_pass(mat);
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
            let uvc_off = uvc_uv
                .map_or([0.0, 0.0], |u| u.sample_uv_offset(&mat.name, &mat.texture_name, time_sec));
            let uv_off = [uvc_off[0] + t403_off[0], uvc_off[1] + t403_off[1]];
            let uvc_off1 = uvc_uv
                .map_or([0.0, 0.0], |u| u.sample_uv_offset("", &mat.texture1_name, time_sec));
            let uv1_off = [uvc_off1[0] + t403_off1[0], uvc_off1[1] + t403_off1[1]];

            let use_skinning = batch.is_skinned && !svo.bone_node_indices.is_empty();
            let (bone_offset, bone_count, model_mat) = if use_skinning {
                let (bo, bc) = *uploaded_bones.get_or_insert_with(|| {
                    scratch.bone_gpu.clear();
                    scratch.bone_gpu.reserve(svo.bone_node_indices.len());
                    for &opt_ni in &svo.bone_node_indices {
                        let bm = match opt_ni {
                            None => IDENTITY,
                            Some(bni) => {
                                let bw = scratch.world_mats[bni];
                                match svo.nodes[bni].inv_bind {
                                    Some(inv_bind) => mat4_mul(bw, inv_bind),
                                    None => bw,
                                }
                            }
                        };
                        scratch.bone_gpu.push(gpui::SvoBoneGpu {
                            rows: [bm[0], bm[1], bm[2]],
                        });
                    }
                    fb.push_svo_bones(&scratch.bone_gpu)
                });
                (bo, bc, node_world)
            } else {
                (0, 0, mat4_mul(node_world, local_m))
            };

            let tex0_override = override_textures
                .iter()
                .find(|&&(tname, _)| tex_override_matches(tname, &mat.texture_chunk_name, &mat.texture_name))
                .map(|&(_, tex)| tex);
            let tex = tex0_override.or(mat.texture.as_ref());

            let tex1_override = override_textures
                .iter()
                .find(|&&(tname, _)| tex_override_matches(tname, &mat.texture1_chunk_name, &mat.texture1_name))
                .map(|&(_, tex)| tex);
            let tex1 = tex1_override.or(mat.texture1.as_ref());
            let use_multi0 = tex1.is_some() && mat.layer_blend != SvoLayerBlend::None;
            let use_incand = mat.incandescence_texture.is_some() && mat.incandescence_scale > 1e-4;

            let mut flags = 0u32;
            if use_skinning {
                flags |= gpui::svo_flags::IS_SKINNED;
            }
            if mat.use_vertex_color {
                flags |= gpui::svo_flags::USE_VERTEX_COLOR;
            } else if mat.is_translucent {
                flags |= gpui::svo_flags::USE_VERTEX_ALPHA;
            }
            if tex.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_BASE;
            }
            if use_multi0 {
                flags |= gpui::svo_flags::HAS_TEX_MULTI0;
            }
            if mat.env_texture.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_ENV;
            }
            if mat.specular_texture.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_SPECULAR;
            }
            if use_incand {
                flags |= gpui::svo_flags::HAS_TEX_INCAND;
            }
            if mat.normal_texture.is_some() {
                flags |= gpui::svo_flags::HAS_TEX_NORMAL;
            }
            if mat.normal_compressed {
                flags |= gpui::svo_flags::NORMAL_DXT5NM;
            }
            if mat.use_fresnel {
                flags |= gpui::svo_flags::USE_FRESNEL;
            }
            if mat.rim_light_rate > 1e-4 {
                flags |= gpui::svo_flags::USE_RIM_LIGHT;
            }
            if mat.use_edge_alpha {
                flags |= gpui::svo_flags::USE_EDGE_ALPHA;
            }
            flags |= u32::from(mat.specular_map_type & 3) << gpui::svo_flags::SPEC_MAP_TYPE_SHIFT;
            if !post_grade.is_identity() && blend != BlendMode::Multiply {
                flags |= gpui::svo_flags::HAS_POST_GRADE;
            }
            if pass == SvoPass::Opaque && !mat.alpha_test {
                flags |= gpui::svo_flags::OPAQUE_ALPHA_ONE;
            }

            let mut lighting_model: u8 = match mat.lighting.model {
                crate::raster::StageLightingModel::Constant => 0,
                crate::raster::StageLightingModel::Lambert => 1,
                crate::raster::StageLightingModel::Phong => 2,
                crate::raster::StageLightingModel::HalfLambert => 3,
                crate::raster::StageLightingModel::TwoSided => 4,
            };
            if mat.specular_texture.is_some() && lighting_model == 1 {
                lighting_model = 2;
            }

            let group_amb = if lighting_model != 0 {
                lights.ambient_for_group(light_group, mat.lighting.additive)
            } else {
                [0.0; 3]
            };
            let ambient = [
                group_amb[0] + mat.lighting.ambient[0],
                group_amb[1] + mat.lighting.ambient[1],
                group_amb[2] + mat.lighting.ambient[2],
            ];
            let specular = if mat.specular_texture.is_some()
                && mat.lighting.specular[0] + mat.lighting.specular[1] + mat.lighting.specular[2] <= 0.01
            {
                [0.55, 0.55, 0.55]
            } else {
                mat.lighting.specular
            };

            let cull = if mat.cull_back && !mat.transparent_double_side {
                let m = model_mat;
                let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
                    - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                    + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
                if det < 0.0 {
                    gpui::SvoCullMode::Front
                } else {
                    gpui::SvoCullMode::Back
                }
            } else {
                gpui::SvoCullMode::None
            };

            fb.push_svo_draw(gpui::SvoDraw {
                mesh: std::sync::Arc::clone(&batch.gpu_mesh),
                camera_idx: cam_idx,
                lights_idx,
                bone_offset,
                bone_count,
                model: model_mat,
                uv0_xform: [uv_scale[0], uv_scale[1], uv_off[0], uv_off[1]],
                uv1_xform: [uv1_scale[0], uv1_scale[1], uv1_off[0], uv1_off[1]],
                diffuse_color: [
                    mat.lighting.diffuse[0] * node_color[0],
                    mat.lighting.diffuse[1] * node_color[1],
                    mat.lighting.diffuse[2] * node_color[2],
                    mat.lighting.diffuse[3] * node_color[3],
                ],
                specular_shininess: [specular[0], specular[1], specular[2], mat.lighting.shininess],
                emissive_rim: [
                    mat.lighting.emissive[0],
                    mat.lighting.emissive[1],
                    mat.lighting.emissive[2],
                    mat.rim_light_rate,
                ],
                mat_ambient_normal: [ambient[0], ambient[1], ambient[2], mat.normal_scale],
                fresnel: [
                    mat.fresnel_scale,
                    mat.fresnel_bias,
                    mat.fresnel_power,
                    post_grade.env_strength,
                ],
                alpha_clip_fog: [
                    if mat.alpha_test { mat.alpha_ref } else { -1.0 },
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
                    mat.edge_alpha_scale,
                    mat.edge_alpha_bias,
                    z_clip_max,
                    mat.edge_alpha_power,
                ],
                bloom_lift: post_grade.bloom_lift,
                blend: blend.mesh_with_depth(depth),
                cull,
                flags,
                lighting_model: u32::from(lighting_model),
                layer_blend_fn: mat.layer_blend_fn,
                layer_blend_src: mat.layer_blend_src,
                layer_blend_dst: mat.layer_blend_dst,
                light_group: light_group.trailing_zeros().min(255) as u8,
                light_mask: light_group,
                tex_base: tex.map(|t| to_svo_tex_slot(t, mat.wrap)).unwrap_or_default(),
                tex_multi0: if use_multi0 {
                    tex1.map(|t| to_svo_tex_slot(t, mat.wrap1)).unwrap_or_default()
                } else {
                    gpui::SvoTexSlot::default()
                },
                tex_normal: mat
                    .normal_texture
                    .as_ref()
                    .map(|t| to_svo_tex_slot(t, mat.normal_wrap))
                    .unwrap_or_default(),
                tex_specular: mat
                    .specular_texture
                    .as_ref()
                    .map(|t| to_svo_tex_slot(t, mat.specular_wrap))
                    .unwrap_or_default(),
                tex_env: mat
                    .env_texture
                    .as_ref()
                    .map(|t| to_svo_tex_slot(t, mat.env_wrap))
                    .unwrap_or_default(),
                tex_incand: if use_incand {
                    mat.incandescence_texture
                        .as_ref()
                        .map(|t| to_svo_tex_slot(t, mat.incandescence_wrap))
                        .unwrap_or_default()
                } else {
                    gpui::SvoTexSlot::default()
                },
            });
        }
    }
    fb.svo_scratch = scratch;
}

fn compute_svo_node_worlds_into(
    svo: &SvoModel,
    root_world: Mat4,
    uvc_anim: Option<&crate::acroarts::uvc::UvcAnim>,
    time_sec: f32,
    resolved: &mut Vec<Option<(Mat4, bool)>>,
    mats: &mut Vec<Mat4>,
    vis: &mut Vec<bool>,
) {
    fn resolve(
        idx: usize,
        svo: &SvoModel,
        root_world: Mat4,
        uvc_anim: Option<&crate::acroarts::uvc::UvcAnim>,
        time_sec: f32,
        resolved: &mut [Option<(Mat4, bool)>],
        depth: usize,
    ) -> (Mat4, bool) {
        if let Some(m) = resolved[idx] {
            return m;
        }
        if depth > 64 {
            return (root_world, true);
        }
        let node = &svo.nodes[idx];
        let sample = uvc_anim.and_then(|u| u.sample_node_trs(&node.name, time_sec));
        let t = sample.and_then(|s| s.translation).unwrap_or(node.translation);
        let sc = sample.and_then(|s| s.scale).unwrap_or(node.scale);
        let local = if let Some(q) = sample.and_then(|s| s.rotation_quat) {
            mat4_tqs(t, q, sc)
        } else if let Some(e) = sample.and_then(|s| s.rotation_euler) {
            mat4_trs(t, e, sc)
        } else if let Some(q) = node.quaternion {
            mat4_tqs(t, q, sc)
        } else {
            mat4_trs(t, node.rotation, sc)
        };
        let self_vis = sample.is_none_or(|s| s.visible);
        let (parent_m, parent_vis) = match node.parent {
            Some(p) if p < svo.nodes.len() && p != idx => {
                resolve(p, svo, root_world, uvc_anim, time_sec, resolved, depth + 1)
            }
            _ => (root_world, true),
        };
        let res = (mat4_mul(parent_m, local), parent_vis && self_vis);
        resolved[idx] = Some(res);
        res
    }

    let n = svo.nodes.len();
    resolved.clear();
    resolved.resize(n, None);
    for i in 0..n {
        let _ = resolve(i, svo, root_world, uvc_anim, time_sec, resolved, 0);
    }
    mats.clear();
    mats.reserve(n);
    vis.clear();
    vis.reserve(n);
    for entry in resolved.iter().copied() {
        let (m, v) = entry.unwrap_or((root_world, true));
        mats.push(m);
        vis.push(v);
    }
}

fn paint_2d_sprite(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    spec: AfncSpriteSpec,
    world: Mat4,
    color: [f32; 4],
    time_sec: f32,
) {
    let Some(tidx) = spec.texture_idx else { return };
    let Some((tex, is_dxt1)) = scene.dds(tidx) else { return };
    if color[3] <= 0.005 {
        return;
    }

    let fw = fb.width as f32;
    let fh = fb.height as f32;
    let default_blend = if is_dxt1 && !spec.is_fullscreen_bg { BlendMode::Additive } else { BlendMode::Alpha };
    let blend = resolve_blend_hint(node.blend_hint, default_blend);

    if node.node_type == 6_001_020 || (spec.is_fullscreen_bg && spec.width >= 1900.0 && spec.height >= 1000.0) {
        let frames = time_sec * 60.0;
        let (fu0, fv0, fu1, fv1) = eval_flipbook_uv(spec.flipbook, time_sec);
        let u0 = fu0 * node.uv_scale[0] + node.uv_scroll[0] * frames;
        let v0 = fv0 * node.uv_scale[1] + node.uv_scroll[1] * frames;
        let u1 = fu1 * node.uv_scale[0] + node.uv_scroll[0] * frames;
        let v1 = fv1 * node.uv_scale[1] + node.uv_scroll[1] * frames;
        fb.blit_2d_quad(
            [[0.0, 0.0], [fw, 0.0], [fw, fh], [0.0, fh]],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            tex,
            spec.wrap,
            color,
            blend,
        );
        return;
    }

    let sx = fw / 1920.0;
    let sy = fh / 1080.0;
    let tx = world[0][3];
    let ty = world[1][3];
    let scale_x = (world[0][0] * world[0][0] + world[1][0] * world[1][0]).sqrt().max(0.05);
    let scale_y = (world[0][1] * world[0][1] + world[1][1] * world[1][1]).sqrt().max(0.05);
    let w_px = spec.width * scale_x * sx;
    let h_px = spec.height * scale_y * sy;
    let dst_x = (spec.x + tx + spec.width * 0.5 * (1.0 - scale_x)) * sx;
    let dst_y = (spec.y + ty + spec.height * 0.5 * (1.0 - scale_y)) * sy;

    let frames = time_sec * 60.0;
    let (fu0, fv0, fu1, fv1) = eval_flipbook_uv(spec.flipbook, time_sec);
    let [ru0, rv0, ru1, rv1] = spec.uv_rect;
    let has_uv_rect = (ru0 - 0.0).abs() > 1e-4
        || (rv0 - 0.0).abs() > 1e-4
        || (ru1 - 1.0).abs() > 1e-4
        || (rv1 - 1.0).abs() > 1e-4;
    let has_uv_anim = has_uv_rect
        || node.uv_scroll[0].abs() > 1e-6
        || node.uv_scroll[1].abs() > 1e-6
        || (node.uv_scale[0] - 1.0).abs() > 1e-4
        || (node.uv_scale[1] - 1.0).abs() > 1e-4;
    if has_uv_anim || matches!(blend, BlendMode::Subtract | BlendMode::Multiply) {
        let su0 = fu0 + (fu1 - fu0) * ru0;
        let sv0 = fv0 + (fv1 - fv0) * rv0;
        let su1 = fu0 + (fu1 - fu0) * ru1;
        let sv1 = fv0 + (fv1 - fv0) * rv1;
        let u0 = su0 * node.uv_scale[0] + node.uv_scroll[0] * frames;
        let v0 = sv0 * node.uv_scale[1] + node.uv_scroll[1] * frames;
        let u1 = su1 * node.uv_scale[0] + node.uv_scroll[0] * frames;
        let v1 = sv1 * node.uv_scale[1] + node.uv_scroll[1] * frames;
        fb.blit_2d_quad(
            [
                [dst_x, dst_y],
                [dst_x + w_px, dst_y],
                [dst_x + w_px, dst_y + h_px],
                [dst_x, dst_y + h_px],
            ],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            tex,
            spec.wrap,
            color,
            blend,
        );
        return;
    }
    let tw = tex.width as f32;
    let th = tex.height as f32;
    let src = (fu0 * tw + 0.5, fv0 * th + 0.5, ((fu1 - fu0) * tw - 1.0).max(1.0), ((fv1 - fv0) * th - 1.0).max(1.0));
    fb.blit_2d_sprite(tex, src, (dst_x, dst_y, w_px, h_px), color, blend);
}

fn eval_flipbook_uv(fb: Option<crate::acroarts::afnc::AfncFlipbook>, time_sec: f32) -> (f32, f32, f32, f32) {
    let Some(flip) = fb else {
        return (0.0, 0.0, 1.0, 1.0);
    };
    let total = flip.frame_count.max(1);
    let cell_dur = (flip.frames_per_cell.max(1.0)) / 60.0;
    let idx = flip.first_idx + (((time_sec / cell_dur).floor() as u32) % total);
    let cols = flip.cols.max(1);
    let rows = flip.rows.max(1);
    let col = idx % cols;
    let row = (idx / cols) % rows;
    let du = 1.0 / cols as f32;
    let dv = 1.0 / rows as f32;
    (col as f32 * du, row as f32 * dv, (col + 1) as f32 * du, (row + 1) as f32 * dv)
}

#[expect(clippy::too_many_arguments, reason = "3D particle emitter state")]
fn paint_3d_particles(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    spec: &AfncParticleSpec,
    world: Mat4,
    node_color: [f32; 4],
    eye: [f32; 3],
    cam_right: [f32; 3],
    cam_up: [f32; 3],
    time_sec: f32,
    stage: bool,
) {
    let Some(tidx) = spec.texture_idx else { return };
    let Some((tex, is_dxt1)) = scene.dds(tidx) else { return };
    paint_emitter(fb, node, spec, tex, is_dxt1, world, node_color, eye, cam_right, cam_up, time_sec, stage);
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    if denom.abs() <= 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Exact `ParticleSystem.h` `calcDecel`: integrates piecewise-linear speed multiplier over `age`.
fn eval_particle_decel(keys: &[(f32, f32)], age: f32) -> f32 {
    if keys.is_empty() {
        return age;
    }
    let mut target_time = 0.0_f32;
    let mut cur_speed = 1.0_f32;
    let mut rem = age;
    for (i, &(speed, dur)) in keys.iter().enumerate() {
        if rem <= 0.0 {
            break;
        }
        let last = i + 1 == keys.len();
        let next_t = rem - dur;
        if next_t < 0.0 && dur > 1e-6 {
            let frac = (rem / dur).clamp(0.0, 1.0);
            let nst = cur_speed + (speed - cur_speed) * frac;
            target_time += rem * f32::midpoint(cur_speed, nst);
            cur_speed = nst;
            rem = next_t;
        } else if last {
            if dur > 1e-6 {
                target_time += dur * f32::midpoint(cur_speed, speed);
            }
            cur_speed = speed;
            target_time += next_t.max(0.0) * speed;
            rem = next_t;
        } else {
            if dur > 1e-6 {
                target_time += dur * f32::midpoint(cur_speed, speed);
            }
            cur_speed = speed;
            rem = next_t;
        }
    }
    target_time
}

/// Exact `ParticleSystem.h` `calcTimeScale`: piecewise-linear XY scale curve over `age`.
fn eval_particle_scale(keys: &[crate::acroarts::afnc::AfncParticleScaleKey], age: f32) -> [f32; 2] {
    if keys.is_empty() {
        return [1.0, 1.0];
    }
    let mut scale = [1.0_f32, 1.0_f32];
    let mut rem = age.max(1e-4);
    for k in keys {
        if rem <= 0.0 {
            break;
        }
        let dur = k.duration_frames;
        let next_t = rem - dur;
        if next_t < 0.0 && dur > 1e-6 {
            let frac = (rem / dur).clamp(0.0, 1.0);
            scale[0] += (k.scale[0] - scale[0]) * frac;
            scale[1] += (k.scale[1] - scale[1]) * frac;
        } else {
            scale = k.scale;
        }
        rem = next_t;
    }
    scale
}

/// Exact `ParticleSystem.h` `calcTimeColor`: sequential duration color ramp with per-particle pick.
fn eval_particle_color(keys: &[AfncColorKey], alt: &[[f32; 4]], age: f32, pick: f32) -> [f32; 4] {
    if keys.is_empty() {
        return [1.0, 1.0, 1.0, 1.0];
    }
    let mut col = [1.0_f32, 1.0, 1.0, 0.0];
    let mut rem = age.max(1e-4);
    for (i, k) in keys.iter().enumerate() {
        if rem <= 0.0 {
            break;
        }
        let a = k.color;
        let b = alt.get(i).copied().unwrap_or(a);
        let target = [
            a[0] + (b[0] - a[0]) * pick,
            a[1] + (b[1] - a[1]) * pick,
            a[2] + (b[2] - a[2]) * pick,
            a[3] + (b[3] - a[3]) * pick,
        ];
        let dur = k.frames;
        let next_t = rem - dur;
        if next_t < 0.0 && dur > 1e-6 {
            let frac = (rem / dur).clamp(0.0, 1.0);
            for c in 0..4 {
                col[c] += (target[c] - col[c]) * frac;
            }
        } else {
            col = target;
        }
        rem = next_t;
    }
    col
}

/// Exact `SglBasicParticle@star` + `ParticleSystem.h` 3D particle emitter.
#[allow(clippy::too_many_arguments, reason = "particle emitter render state")]
fn paint_emitter(
    fb: &mut Framebuffer,
    node: &AfncNode,
    spec: &AfncParticleSpec,
    tex: &crate::raster::GpuTexture,
    is_dxt1: bool,
    world: Mat4,
    node_color: [f32; 4],
    eye: [f32; 3],
    cam_right: [f32; 3],
    cam_up: [f32; 3],
    time_sec: f32,
    stage: bool,
) {
    if node_color[3] <= 0.004 || spec.life_frames <= 0.0 {
        return;
    }
    let cur_time = time_sec * 60.0 + spec.prewarm_frames;
    let life = spec.life_frames.max(1.0);
    let interval = spec.emit_interval.max(1e-3);
    let per = spec.emit_count_hi.max(1) as usize;
    let emit_rate = per as f32 / interval;

    // Emit stop mode (`+70`, `+74`) from `SglBasicParticle@star` (`0x0131dbc0`):
    // `0` = continuous, `1` = stop after `emit_stop_param + 1` emitted particles, `2` = stop at `curTime >= emit_stop_param`.
    let emit_end = match spec.emit_stop_mode {
        2 => cur_time.min(spec.emit_stop_param - 1e-4),
        1 => cur_time.min((spec.emit_stop_param + 1.0) / emit_rate.max(1e-4)),
        _ => cur_time,
    };
    if emit_end < 0.0 {
        return;
    }

    let k_lo = (((cur_time - life) / interval).floor() as i64 + 1).max(0);
    let mut k_hi = (emit_end / interval).floor() as i64;
    let max_p = spec.max_particles.max(1) as usize;
    if spec.emit_stop_mode != 0 {
        let max_k = ((max_p as i64).saturating_sub(1)) / (per as i64).max(1);
        k_hi = k_hi.min(max_k);
    }
    if k_hi < k_lo {
        return;
    }

    // When continuous emission exceeds `max_particles` over `life`, `SglBasicParticle@star` pauses
    // emission once `max_particles` are alive and resumes as older ones expire, yielding a steady
    // duty cycle `duty = max_particles / emit_rate` within each `life` period with zero popping.
    let use_duty_cap = spec.emit_stop_mode == 0 && emit_rate * life > max_p as f32;
    let duty = max_p as f32 / emit_rate.max(1e-4);

    let blend = resolve_blend_hint(node.blend_hint, particle_blend(is_dxt1, !stage));
    let depth = if stage { DepthMode::TestOnly } else { DepthMode::None };

    let world_scale = {
        let o = mat4_point(world, [0.0; 3]);
        let axis_len = |axis: [f32; 3]| {
            let p = mat4_point(world, axis);
            ((p[0] - o[0]).powi(2) + (p[1] - o[1]).powi(2) + (p[2] - o[2]).powi(2)).sqrt()
        };
        let x = axis_len([1.0, 0.0, 0.0]);
        if stage { x } else { x.min(axis_len([0.0, 1.0, 0.0])).min(axis_len([0.0, 0.0, 1.0])) }
    };

    // Precompute quad basis axes for the emitter's billboard mode (`+a0`).
    let (base_x, base_y) = match spec.billboard_mode {
        0 => (mat4_dir(world, [1.0, 0.0, 0.0]), mat4_dir(world, [0.0, 1.0, 0.0])),
        2 => {
            let y_axis = normalize(mat4_dir(world, [0.0, 1.0, 0.0]));
            let fwd = cross(cam_up, cam_right);
            let x_raw = cross(fwd, y_axis);
            let x_axis = if dot(x_raw, x_raw) > 1e-6 { normalize(x_raw) } else { cam_right };
            (
                [x_axis[0] * world_scale, x_axis[1] * world_scale, x_axis[2] * world_scale],
                [y_axis[0] * world_scale, y_axis[1] * world_scale, y_axis[2] * world_scale],
            )
        }
        _ => (
            [cam_right[0] * world_scale, cam_right[1] * world_scale, cam_right[2] * world_scale],
            [cam_up[0] * world_scale, cam_up[1] * world_scale, cam_up[2] * world_scale],
        ),
    };

    let has_rot = spec.rot_range[0].abs() > 1e-5
        || spec.rot_range[1].abs() > 1e-5
        || spec.rot_vel_range[0].abs() > 1e-5
        || spec.rot_vel_range[1].abs() > 1e-5;
    let has_dist_fade = spec.min_dist > 1e-3 || (spec.max_dist > 1e-3 && spec.max_dist < 500_000.0);

    let mut emitted = 0usize;
    for k in k_lo..=k_hi {
        let birth_t = k as f32 * interval;
        if use_duty_cap && birth_t.rem_euclid(life) >= duty {
            continue;
        }
        let raw_age = cur_time - birth_t;
        if !(0.0..life).contains(&raw_age) {
            continue;
        }
        for j in 0..per {
            if emitted >= max_p {
                return;
            }
            let seed = hash_u32(
                node.index.wrapping_mul(2654435761)
                    ^ (k as u32).wrapping_mul(2246822519)
                    ^ (j as u32).wrapping_mul(3266489917),
            );
            let r = |salt: u32| rand01(hash_u32(seed ^ salt));

            // Cull probability (`ParticleSystem.h:290`: `lerp(1.0, ratio, cull_var) < 0.5`).
            if spec.emit_cull_var > 1e-5 && (1.0 - spec.emit_cull_var) + spec.emit_cull_var * r(0x61c8_8647) < 0.5 {
                continue;
            }

            let age = if spec.time_rate_rand.abs() > 1e-5 {
                raw_age * (1.0 + spec.time_rate_rand * r(0x27d4_eb2d))
            } else {
                raw_age
            };
            if !(0.0..life).contains(&age) {
                continue;
            }

            // Spawn position (`+30` shape).
            let mut pos = match spec.emit_shape {
                2 | 11 | 12 => [
                    (r(0x1357_9bdf) - 0.5) * spec.emit_extents[0],
                    (r(0x2468_ace0) - 0.5) * spec.emit_extents[1],
                    (r(0x9e37_79b9) - 0.5) * spec.emit_extents[2],
                ],
                3 => {
                    let ang = r(0x1357_9bdf) * TAU;
                    let rad = r(0x2468_ace0).sqrt() * spec.emit_extents[0];
                    [ang.cos() * rad, 0.0, ang.sin() * rad]
                }
                _ => {
                    let rad_max = spec.emit_extents[0];
                    if rad_max > 1e-4 {
                        let d = normalize([
                            r(0x1357_9bdf) * 2.0 - 1.0,
                            r(0x2468_ace0) * 2.0 - 1.0,
                            r(0x9e37_79b9) * 2.0 - 1.0,
                        ]);
                        let rad = r(0x85eb_ca6b).cbrt() * rad_max;
                        [d[0] * rad, d[1] * rad, d[2] * rad]
                    } else {
                        [0.0; 3]
                    }
                }
            };

            // Space mode `2` transforms spawn into world space before physics.
            if spec.space_mode >= 2 {
                pos = mat4_point(world, pos);
            }

            let dec_time = eval_particle_decel(&spec.decel_keys, age);

            // Physics vectors (`+10/+14`: Velocity, Accel, Radial).
            for (pi, pv) in spec.phys_vecs.iter().enumerate() {
                if dec_time <= pv.start_frame {
                    continue;
                }
                let dt = dec_time.min(pv.end_frame) - pv.start_frame;
                if dt <= 0.0 {
                    continue;
                }
                let psalt = (pi as u32).wrapping_mul(0x9e37_79b9);
                match pv.kind {
                    0 => {
                        for (c, s) in [0x1111_2222u32, 0x3333_4444, 0x5555_6666].into_iter().enumerate() {
                            let v = pv.min[c] + (pv.max[c] - pv.min[c]) * r(s ^ psalt);
                            pos[c] += v * dt;
                        }
                    }
                    1 => {
                        let half_dt2 = 0.5 * dt * dt;
                        for (c, s) in [0x2222_3333u32, 0x4444_5555, 0x6666_7777].into_iter().enumerate() {
                            let a = pv.min[c] + (pv.max[c] - pv.min[c]) * r(s ^ psalt);
                            pos[c] += a * half_dt2;
                        }
                    }
                    2 => {
                        let dir = normalize([
                            r(0x7777_8888 ^ psalt) - 0.5,
                            r(0x8888_9999 ^ psalt) - 0.5,
                            r(0x9999_aaaa ^ psalt) - 0.5,
                        ]);
                        let spd = pv.min[0] + (pv.max[0] - pv.min[0]) * r(0xaaaa_bbbb ^ psalt);
                        pos[0] += dir[0] * spd * dt;
                        pos[1] += dir[1] * spd * dt;
                        pos[2] += dir[2] * spd * dt;
                    }
                    _ => {}
                }
            }

            // Force timeline (`+18/+1c`, exact `calcForce`).
            if !spec.force_keys.is_empty() {
                let mut force = [0.0_f32; 3];
                let mut rem = dec_time;
                for (fi, fk) in spec.force_keys.iter().enumerate() {
                    if rem <= 0.0 {
                        break;
                    }
                    let last = fi + 1 == spec.force_keys.len();
                    let fsalt = (fi as u32).wrapping_mul(0x7f4a_7c15);
                    let accel = [
                        fk.min[0] + (fk.max[0] - fk.min[0]) * r(0xbbbb_cccc ^ fsalt),
                        fk.min[1] + (fk.max[1] - fk.min[1]) * r(0xcccc_dddd ^ fsalt),
                        fk.min[2] + (fk.max[2] - fk.min[2]) * r(0xdddd_eeee ^ fsalt),
                    ];
                    let dur = fk.duration_frames;
                    let next_t = rem - dur;
                    if next_t < 0.0 || last {
                        let frac = if dur > 1e-6 { (rem / dur).clamp(0.0, 1.0) } else { 1.0 };
                        for c in 0..3 {
                            force[c] += (accel[c] - force[c]) * frac;
                            pos[c] += force[c] * rem;
                        }
                    } else {
                        force = accel;
                        if dur > 1e-6 {
                            for c in 0..3 {
                                pos[c] += force[c] * dur;
                            }
                        }
                    }
                    rem = next_t;
                }
            }

            let p = if spec.space_mode < 2 { mat4_point(world, pos) } else { pos };

            // Color timeline + camera distance fade.
            let col = eval_particle_color(&spec.color_keys, &spec.color_keys_alt, age, r(0x7f4a_7c15));
            let mut a = (col[3] * node_color[3]).clamp(0.0, 1.0);
            if has_dist_fade && a > 0.004 {
                let dx = p[0] - eye[0];
                let dy = p[1] - eye[1];
                let dz = p[2] - eye[2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                if spec.min_dist > 1e-3 {
                    a *= smoothstep(0.0, spec.min_dist, dist);
                }
                if spec.max_dist > 1e-3 && spec.max_dist < 500_000.0 {
                    a *= smoothstep(spec.max_dist, spec.max_dist * 0.5, dist);
                }
            }
            if a <= 0.004 {
                continue;
            }

            // Independent width/height (`+80..+8c`) * animated scale keyframes (`+08/+0c`).
            let rw = r(0x55aa_55aa);
            let w = spec.width_range[0] + (spec.width_range[1] - spec.width_range[0]) * rw;
            let h = match spec.height_range {
                None => w,
                Some([h0, h1]) => h0 + (h1 - h0) * r(0xaa55_aa55),
            };
            let sc = eval_particle_scale(&spec.scale_keys, age);
            let half_w = w * sc[0] * 0.5;
            let half_h = h * sc[1] * 0.5;
            if half_w <= 1e-5 || half_h <= 1e-5 {
                continue;
            }

            // Quad rotation (`+90..+9c`).
            let (axis_x, axis_y) = if has_rot {
                let ang0 = spec.rot_range[0] + (spec.rot_range[1] - spec.rot_range[0]) * r(0x3c6e_f372);
                let ang_v = spec.rot_vel_range[0] + (spec.rot_vel_range[1] - spec.rot_vel_range[0]) * r(0x4cf5_ad43);
                let (s, c) = (ang0 + ang_v * age).sin_cos();
                (
                    [
                        base_x[0] * c + base_y[0] * s,
                        base_x[1] * c + base_y[1] * s,
                        base_x[2] * c + base_y[2] * s,
                    ],
                    [
                        -base_x[0] * s + base_y[0] * c,
                        -base_x[1] * s + base_y[1] * c,
                        -base_x[2] * s + base_y[2] * c,
                    ],
                )
            } else {
                (base_x, base_y)
            };

            // Flipbook UV (`+bc..+d0`, exact `calcPattern`).
            let uv = if let Some(fb_spec) = spec.flipbook {
                let fc = fb_spec.frame_count.max(1);
                let mut idx_f = age / fb_spec.frames_per_cell.max(1e-3);
                if fb_spec.random_start {
                    idx_f += fc as f32 * r(0x1f12_3bb5);
                }
                let mut idx = idx_f.floor().max(0.0) as u32;
                if fb_spec.looping {
                    idx %= fc;
                } else {
                    idx = idx.min(fc - 1);
                }
                let col_i = idx % fb_spec.u_div.max(1);
                let row_i = (idx / fb_spec.u_div.max(1)) % fb_spec.v_div.max(1);
                let du = 1.0 / fb_spec.u_div.max(1) as f32;
                let dv = 1.0 / fb_spec.v_div.max(1) as f32;
                (col_i as f32 * du, row_i as f32 * dv, (col_i + 1) as f32 * du, (row_i + 1) as f32 * dv)
            } else {
                (0.0, 0.0, 1.0, 1.0)
            };

            let rgb = [col[0] * node_color[0], col[1] * node_color[1], col[2] * node_color[2]];
            let vc = if blend == BlendMode::Additive {
                [rgb[0] * a, rgb[1] * a, rgb[2] * a, 1.0]
            } else {
                [rgb[0], rgb[1], rgb[2], a]
            };
            let q = billboard_quad(p, axis_x, axis_y, half_w, half_h, uv, vc);
            fb.draw_tri_textured_depth([q[0], q[1], q[2]], tex, spec.wrap, blend, depth, true);
            fb.draw_tri_textured_depth([q[0], q[2], q[3]], tex, spec.wrap, blend, depth, true);
            emitted += 1;
        }
    }
}

fn paint_2d_particles(
    fb: &mut Framebuffer,
    scene: &AfncScene,
    node: &AfncNode,
    spec: &AfncParticleSpec,
    world: Mat4,
    node_color: [f32; 4],
    time_sec: f32,
) {
    let Some(tidx) = spec.texture_idx else { return };
    let Some((tex, is_dxt1)) = scene.dds(tidx) else { return };

    let fw = fb.width as f32;
    let fh = fb.height as f32;
    let sx = fw / 1920.0;
    let sy = fh / 1080.0;
    let life_sec = (spec.life_frames / 60.0).clamp(0.5, 16.0);
    let count = (spec.max_particles as usize).clamp(8, 22);
    let origin_x = (960.0 + world[0][3]) * sx;
    let origin_y = (540.0 + world[1][3]) * sy;
    let blend = resolve_blend_hint(node.blend_hint, particle_blend(is_dxt1, false));
    let tw = tex.width as f32;
    let th = tex.height as f32;
    let base_w = f32::midpoint(spec.width_range[0], spec.width_range[1]).clamp(16.0, 128.0);
    let spawn_range = spec.emit_extents[0].max(120.0);

    for i in 0..count {
        let seed = hash_u32(node.index.wrapping_mul(1597334677) ^ (i as u32).wrapping_mul(3812015801));
        let phase = rand01(seed);
        let u = (time_sec / life_sec + phase).rem_euclid(1.0);
        let rx = (rand01(seed ^ 0x1357_9bdf) - 0.5) * 2.0;
        let ry = (rand01(seed ^ 0x2468_ace0) - 0.5) * 2.0;
        let spread_x = spawn_range.clamp(120.0, 960.0) * sx;
        let spread_y = spawn_range.clamp(80.0, 480.0) * sy;
        let x = origin_x + rx * spread_x + (u * TAU + phase * TAU).sin() * 14.0 * sx;
        let y = origin_y + ry * spread_y - u * 260.0 * sy;
        let sc = eval_particle_scale(&spec.scale_keys, u * spec.life_frames);
        let sz = base_w * sc[0] * sy;

        let key_c = eval_color_keys(&spec.color_keys, u);
        let fade = (u / 0.14).min(1.0) * ((1.0 - u) / 0.22).min(1.0);
        let a = (key_c[3] * node_color[3] * fade).clamp(0.0, 1.0);
        if a <= 0.008 {
            continue;
        }
        let col = if blend == BlendMode::Additive {
            [key_c[0] * node_color[0] * a, key_c[1] * node_color[1] * a, key_c[2] * node_color[2] * a, 1.0]
        } else {
            [key_c[0] * node_color[0], key_c[1] * node_color[1], key_c[2] * node_color[2], a]
        };
        fb.blit_2d_sprite(tex, (0.0, 0.0, tw, th), (x - sz * 0.5, y - sz * 0.5, sz, sz), col, blend);
    }
}

fn eval_color_keys(keys: &[AfncColorKey], u: f32) -> [f32; 4] {
    if keys.is_empty() {
        return [1.0, 1.0, 1.0, 1.0];
    }
    if keys.len() == 1 {
        return keys[0].color;
    }
    let scaled = u.clamp(0.0, 1.0) * (keys.len() - 1) as f32;
    let i0 = (scaled.floor() as usize).min(keys.len() - 2);
    let frac = scaled - i0 as f32;
    let a = keys[i0].color;
    let b = keys[i0 + 1].color;
    [
        a[0] + (b[0] - a[0]) * frac,
        a[1] + (b[1] - a[1]) * frac,
        a[2] + (b[2] - a[2]) * frac,
        a[3] + (b[3] - a[3]) * frac,
    ]
}

fn billboard_quad(
    center: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    half_w: f32,
    half_h: f32,
    uv: (f32, f32, f32, f32),
    color: [f32; 4],
) -> [Vertex; 4] {
    let (u0, v0, u1, v1) = uv;
    let corner = |sx: f32, sy: f32, u: f32, v: f32| Vertex::with_color(
        [
            center[0] + right[0] * sx * half_w + up[0] * sy * half_h,
            center[1] + right[1] * sx * half_w + up[1] * sy * half_h,
            center[2] + right[2] * sx * half_w + up[2] * sy * half_h,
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
    let fwd = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
    let mut right = cross(fwd, [0.0, 1.0, 0.0]);
    if dot(right, right) < 1e-6 {
        right = [1.0, 0.0, 0.0];
    } else {
        right = normalize(right);
    }
    let up = normalize(cross(right, fwd));
    (right, up)
}

#[inline]
fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
fn rand01(seed: u32) -> f32 {
    (seed & 0x00ff_ffff) as f32 / 16_777_215.0
}

#[inline]
fn mat4_translate(x: f32, y: f32, z: f32) -> Mat4 {
    [
        [1.0, 0.0, 0.0, x],
        [0.0, 1.0, 0.0, y],
        [0.0, 0.0, 1.0, z],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

#[inline]
fn mat4_scale(x: f32, y: f32, z: f32) -> Mat4 {
    [
        [x, 0.0, 0.0, 0.0],
        [0.0, y, 0.0, 0.0],
        [0.0, 0.0, z, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn mat4_tqs(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> Mat4 {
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

fn mat4_trs(t: [f32; 3], r_rad: [f32; 3], s: [f32; 3]) -> Mat4 {
    let (sx, cx) = r_rad[0].sin_cos();
    let (sy, cy) = r_rad[1].sin_cos();
    let (sz, cz) = r_rad[2].sin_cos();

    // Z * Y * X Euler rotation (matches Maya / SEGA `stevia` XYZ rotation order).
    let r00 = cy * cz;
    let r01 = cz * sx * sy - cx * sz;
    let r02 = cx * cz * sy + sx * sz;
    let r10 = cy * sz;
    let r11 = cx * cz + sx * sy * sz;
    let r12 = cx * sy * sz - cz * sx;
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
fn mat4_mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0_f32; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + a[r][3] * b[3][c];
        }
    }
    out
}

#[inline]
fn mat4_point(m: Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

#[inline]
fn mat4_dir(m: Mat4, d: [f32; 3]) -> [f32; 3] {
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
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acroarts::afnc::AfncAltMotion;

    #[test]
    fn ordered_rot_then_trans_lays_notefield_quad_flat_on_lane() {
        let node = AfncNode {
            index: 4,
            node_type: 100,
            duration_or_tag: 100,
            flags: 0x11,
            blend_hint: 3,
            detach_transform: false,
            kind: AfncNodeKind::Group,
            primary_mot_id: 0,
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
            alt_motions: vec![AfncAltMotion {
                mot_id: 1,
                transform_channels: Vec::new(),
                color_keys: vec![AfncColorKey {
                    color: [0.0, 0.0, 0.0, 0.9],
                    frames: 0.0,
                }],
                uv_crop: None,
            }],
            transform_keys: Vec::new(),
            follow: None,
            texture_overrides: Vec::new(),
            instances: Vec::new(),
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
            children: Vec::new(),
        };

        // Both mot 0 and alt mot 1 (which has empty transform_channels) must preserve `init` R*T.
        for mot in [Some(0), Some(1)] {
            let m = eval_node_local_matrix(&node, 0.0, false, mot, 0);
            let near_pt = mat4_point(m, [0.0, -250.0, 0.0]);
            let far_pt = mat4_point(m, [0.0, 250.0, 0.0]);
            assert!((near_pt[1] - (-0.1)).abs() < 1e-3, "mot {mot:?} near Y={}", near_pt[1]);
            assert!((far_pt[1] - (-0.1)).abs() < 1e-3, "mot {mot:?} far Y={}", far_pt[1]);
            assert!(near_pt[2].abs() < 1e-3, "mot {mot:?} near Z={}", near_pt[2]);
            assert!((far_pt[2] - (-500.0)).abs() < 1e-3, "mot {mot:?} far Z={}", far_pt[2]);
        }
    }

    #[test]
    fn color_grade_keyframes_interpolate_and_loop() {
        use crate::acroarts::afnc::AfncColorGradeKey;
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
    fn svo_sort_dist_sq_orders_enclosing_sky_domes_behind_foreground_cutouts() {
        let mk_model = |centroid: [f32; 3], var: [f32; 3]| SvoModel {
            name: String::new(),
            nodes: Vec::new(),
            materials: Vec::new(),
            batches: Vec::new(),
            bone_node_indices: Vec::new(),
            first_vertex_color: None,
            pass_mask: 0b010,
            bounds_centroid: centroid,
            bounds_var_xyz: var,
        };

        let eye = [0.0_f32, 0.125, 10.45];
        // Nested cloud domes centered at world origin (scale 0.1) vs. foreground bg at z=-11.
        let cloud_outer = mk_model([0.0, 1058.0, -1336.0], [7_650_641.0, 628_540.0, 1_227_412.0]);
        let cloud_inner = mk_model([0.0, 504.0, -1793.0], [2_168_933.0, 151_389.0, 727_772.0]);
        let foreground = mk_model([195.0, -129.0, 0.0], [391_244.0, 43_334.0, 0.0]);

        let d_outer = svo_sort_dist_sq(&cloud_outer, mat4_scale(0.1, 0.1, 0.1), eye);
        let d_inner = svo_sort_dist_sq(&cloud_inner, mat4_scale(0.1, 0.1, 0.1), eye);
        let d_fg = svo_sort_dist_sq(
            &foreground,
            mat4_mul(mat4_translate(0.0, 0.0, -11.0), mat4_scale(0.0118, 0.0118, 0.0118)),
            eye,
        );

        assert!(d_outer > d_inner, "outer cloud dome ({d_outer}) must sort behind inner dome ({d_inner})");
        assert!(d_inner > d_fg, "cloud dome ({d_inner}) must sort behind foreground cutout ({d_fg})");
    }
}
