//! SEGA SurfRide `.srd` runtime animation evaluator and 2D renderer.
//!
//! Renders any [`SrdLayer`] onto a [`Framebuffer`] in `1920x1080` virtual coordinates mapped to
//! the framebuffer viewport, supporting:
//! - Full hierarchical 2D transforms (`pos`, `rot.z`, `scale`), color & visibility inheritance.
//! - Keyframe track evaluation (`Constant`, `Linear`, `Hermite`) across all SurfRide tracks.
//! - `CIMG` image sprites (alpha & additive blend, 4-corner vertex colors, texel-clamped atlas
//!   crops, horizontal fill clipping for gauges, solid untextured rects, runtime texture swaps).
//! - `CSLI` / `SLIC` 3x1, 1x3, and 3x3 9-slice sprites.
//! - `CRFD` instanced reference layers (resolving within the same or another [`SrdProject`]).
//! - `CNUM` bitmap digit rendering with alignment, thousands commas, and fractional digits.
//! - `TEXT` and text-placeholder `CIMG` boxes collected into [`SurfRideTextSlot`]s for crisp
//!   GPUI text rendering (supporting CJK titles/artists without requiring `.rfz` raster fonts).

use std::collections::HashMap;

use crate::raster::{BlendMode, Framebuffer, GpuTexture};

use super::model::{
    SrdAnimation, SrdBlendMode, SrdCast, SrdCastData, SrdCropRef, SrdImageData, SrdInterp, SrdKey, SrdKeyValue,
    SrdLayer, SrdNumberData, SrdProject, SrdSliceData, SrdTrack, SrdTrackKind,
};

/// Dynamic texture override for a `CIMG` cast (e.g. Frame, Nameplate, Trophy, Character, Skill).
#[derive(Debug, Clone, Copy)]
pub struct TextureOverride<'a> {
    pub tex: &'a GpuTexture,
    /// Optional source sub-rect `(sx, sy, sw, sh)` in texels; `None` uses the full texture.
    pub src: Option<(f32, f32, f32, f32)>,
}

/// Dynamic numeric value override for a `CNUM` cast.
#[derive(Debug, Clone, Copy)]
pub enum NumberOverride {
    Int(u64),
    FixedDecimal { value: f32, frac_digits: u16 },
}

/// Text alignment emitted for a [`SurfRideTextSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSlotAlign {
    Left,
    Center,
    Right,
}

/// One resolved screen-space text slot produced by a SurfRide `TEXT` or text-placeholder `CIMG`.
#[derive(Debug, Clone)]
pub struct SurfRideTextSlot {
    pub cast_name: String,
    pub text: String,
    /// Bounding box in framebuffer pixels `[x, y, width, height]`.
    pub rect: [f32; 4],
    pub color: [f32; 4],
    pub align: TextSlotAlign,
    pub font_scale: f32,
}

/// Runtime overrides applied while rendering a SurfRide layer (and its referenced sub-layers).
#[derive(Debug, Default)]
pub struct SurfRideOverrides<'a> {
    pub visible: HashMap<String, bool>,
    pub crop_idx0: HashMap<String, i32>,
    pub crop_idx1: HashMap<String, i32>,
    pub fill_ratio_x: HashMap<String, f32>,
    pub width: HashMap<String, f32>,
    pub color: HashMap<String, [f32; 4]>,
    pub textures: HashMap<String, TextureOverride<'a>>,
    pub numbers: HashMap<String, NumberOverride>,
    pub texts: HashMap<String, String>,
    pub ref_anims: HashMap<String, (String, f32)>,
    pub ref_overlay_anims: HashMap<String, (String, f32)>,
    pub pos_offset: HashMap<String, [f32; 2]>,
    /// Optional per-reference-cast scoped overrides (keyed by parent `CRFD` cast name).
    pub scoped_visible: HashMap<(String, String), bool>,
    pub scoped_crop_idx0: HashMap<(String, String), i32>,
    pub scoped_color: HashMap<(String, String), [f32; 4]>,
    pub scoped_numbers: HashMap<(String, String), NumberOverride>,
    pub scoped_textures: HashMap<(String, String), TextureOverride<'a>>,
}

/// Texture lookup trait bridging SurfRide's texture names to uploaded [`GpuTexture`]s.
pub trait SurfRideTextureResolver {
    fn resolve_texture(&self, name: &str) -> Option<&GpuTexture>;
    fn resolve_project(&self, scene_name: &str) -> Option<&SrdProject>;
    fn resolve_masked_crop(
        &self,
        _tex0: &str,
        _crop0: [f32; 4],
        _tex1: &str,
        _crop1: [f32; 4],
        _additive: bool,
    ) -> Option<&GpuTexture> {
        None
    }
}

/// 2D affine matrix `[[a, c, tx], [b, d, ty]]` mapping local `(x, y)` to scene `(X, Y)`.
#[derive(Debug, Clone, Copy)]
struct Mat2D {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    tx: f32,
    ty: f32,
}

impl Mat2D {
    fn from_trs(tx: f32, ty: f32, rot_z: f32, sx: f32, sy: f32) -> Self {
        let (sin, cos) = rot_z.sin_cos();
        Self { a: cos * sx, b: sin * sx, c: -sin * sy, d: cos * sy, tx, ty }
    }

    fn mul(self, rhs: Self) -> Self {
        Self {
            a: self.a * rhs.a + self.c * rhs.b,
            b: self.b * rhs.a + self.d * rhs.b,
            c: self.a * rhs.c + self.c * rhs.d,
            d: self.b * rhs.c + self.d * rhs.d,
            tx: self.a * rhs.tx + self.c * rhs.ty + self.tx,
            ty: self.b * rhs.tx + self.d * rhs.ty + self.ty,
        }
    }

    #[inline]
    fn transform_pt(self, x: f32, y: f32) -> [f32; 2] {
        [self.a * x + self.c * y + self.tx, self.b * x + self.d * y + self.ty]
    }
}

/// Evaluated local cast state for a single frame (after applying animation tracks + overrides).
#[derive(Debug, Clone)]
struct EvalCast {
    pos: [f32; 3],
    rot: [f32; 3],
    scale: [f32; 3],
    visible: bool,
    color: [f32; 4],
    illum_color: [f32; 4],
    width_override: Option<f32>,
    height_override: Option<f32>,
    crop_idx0: Option<i32>,
    crop_idx1: Option<i32>,
    ref_frame: Option<f32>,
    vertex_colors: Option<[[f32; 4]; 4]>,
}

/// Evaluates a single [`SrdTrack`] at `frame`.
#[must_use]
pub fn eval_track(track: &SrdTrack, frame: f32) -> Option<SrdKeyValue> {
    if track.keys.is_empty() {
        return None;
    }
    let start_f = track.start_frame as f32;
    let span = if track.end_frame != u32::MAX && track.end_frame > track.start_frame {
        (track.end_frame - track.start_frame) as f32
    } else {
        0.0
    };
    let frame = if track.is_loop() && span > 0.0 && frame > start_f {
        start_f + (frame - start_f).rem_euclid(span)
    } else {
        frame
    };
    if track.keys.len() == 1 || frame <= track.keys[0].frame {
        return Some(track.keys[0].value);
    }
    let last = track.keys.last()?;
    if frame >= last.frame {
        return Some(last.value);
    }

    // Binary search for the segment containing `frame`.
    let idx = track.keys.partition_point(|k| k.frame <= frame).saturating_sub(1);
    let k0 = &track.keys[idx];
    let k1 = &track.keys[idx + 1];
    let dt = (k1.frame - k0.frame).max(1e-6);
    let t = ((frame - k0.frame) / dt).clamp(0.0, 1.0);

    match k0.interp {
        SrdInterp::Constant => Some(k0.value),
        SrdInterp::Linear => Some(lerp_key_value(k0.value, k1.value, t)),
        SrdInterp::Hermite => Some(hermite_key_value(k0, k1, t, dt)),
    }
}

fn lerp_key_value(a: SrdKeyValue, b: SrdKeyValue, t: f32) -> SrdKeyValue {
    match (a, b) {
        (SrdKeyValue::Float(v0), SrdKeyValue::Float(v1)) => SrdKeyValue::Float(v0 + (v1 - v0) * t),
        (SrdKeyValue::Int(v0), SrdKeyValue::Int(v1)) => {
            SrdKeyValue::Int((v0 as f32 + (v1 - v0) as f32 * t).round() as i32)
        }
        (SrdKeyValue::Color(c0), SrdKeyValue::Color(c1)) => {
            SrdKeyValue::Color(std::array::from_fn(|i| c0[i] + (c1[i] - c0[i]) * t))
        }
        _ => a,
    }
}

fn hermite_key_value(k0: &SrdKey, k1: &SrdKey, t: f32, dt: f32) -> SrdKeyValue {
    match (k0.value, k1.value) {
        (SrdKeyValue::Float(p0), SrdKeyValue::Float(p1)) => {
            let t2 = t * t;
            let t3 = t2 * t;
            let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
            let h10 = t3 - 2.0 * t2 + t;
            let h01 = -2.0 * t3 + 3.0 * t2;
            let h11 = t3 - t2;
            let val = h00 * p0 + h10 * (k0.out_slope * dt) + h01 * p1 + h11 * (k1.in_slope * dt);
            SrdKeyValue::Float(val)
        }
        _ => lerp_key_value(k0.value, k1.value, t),
    }
}

/// Renders one SurfRide layer onto `fb` mapped from the scene's virtual resolution (`1920x1080`)
/// into `viewport = [vx, vy, vw, vh]` in framebuffer pixels.
#[expect(clippy::too_many_arguments, reason = "SurfRide render context")]
pub fn render_layer(
    fb: &mut Framebuffer,
    project: &SrdProject,
    scene_size: [f32; 2],
    layer: &SrdLayer,
    anim_name: Option<&str>,
    frame: f32,
    viewport: [f32; 4],
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    let anim = anim_name
        .and_then(|n| layer.anim_index_by_name.get(n).copied())
        .and_then(|i| layer.animations.get(i));
    let scale_x = viewport[2] / scene_size[0].max(1.0);
    let scale_y = viewport[3] / scene_size[1].max(1.0);
    let is_3d = (layer.flags & 0x01) != 0;
    let root_mat = if is_3d {
        Mat2D {
            a: scale_x,
            b: 0.0,
            c: 0.0,
            d: scale_y,
            tx: viewport[0] + scene_size[0] * 0.5 * scale_x,
            ty: viewport[1] + scene_size[1] * 0.5 * scale_y,
        }
    } else {
        Mat2D { a: scale_x, b: 0.0, c: 0.0, d: scale_y, tx: viewport[0], ty: viewport[1] }
    };

    render_layer_inner(
        fb,
        project,
        layer,
        anim,
        frame,
        None,
        root_mat,
        [1.0; 4],
        [0.0; 4],
        None,
        resolver,
        overrides,
        text_slots,
        0,
    );
}

fn apply_anim_tracks(layer: &SrdLayer, evals: &mut [EvalCast], anim: &SrdAnimation, frame: f32) {
    // SurfRide TRK vertex color tracks (13..=16) are `[TL, TR, BL, BR]`,
    // while static CIMG `vertex_colors` are stored in `[TL, BL, TR, BR]` order.
    const TRK_VC_TO_CIMG: [usize; 4] = [0, 2, 1, 3];
    for mot in &anim.motions {
        let Ok(ci) = usize::try_from(mot.cast_idx) else { continue };
        let Some(ev) = evals.get_mut(ci) else { continue };
        let static_vcols = match &layer.casts[ci].data {
            SrdCastData::Image(img) => img.vertex_colors,
            _ => [[1.0; 4]; 4],
        };
        let mut alpha_override: Option<f32> = None;
        let mut illum_alpha_override: Option<f32> = None;
        for trk in &mot.tracks {
            let Some(val) = eval_track(trk, frame) else { continue };
            match (trk.kind, val) {
                (SrdTrackKind::PosX, SrdKeyValue::Float(v)) => ev.pos[0] = v,
                (SrdTrackKind::PosY, SrdKeyValue::Float(v)) => ev.pos[1] = v,
                (SrdTrackKind::PosZ, SrdKeyValue::Float(v)) => ev.pos[2] = v,
                (SrdTrackKind::RotX, SrdKeyValue::Float(v)) => ev.rot[0] = v,
                (SrdTrackKind::RotY, SrdKeyValue::Float(v)) => ev.rot[1] = v,
                (SrdTrackKind::RotZ, SrdKeyValue::Float(v)) => ev.rot[2] = v,
                (SrdTrackKind::ScaleX, SrdKeyValue::Float(v)) => ev.scale[0] = v,
                (SrdTrackKind::ScaleY, SrdKeyValue::Float(v)) => ev.scale[1] = v,
                (SrdTrackKind::ScaleZ, SrdKeyValue::Float(v)) => ev.scale[2] = v,
                (SrdTrackKind::MaterialColor, SrdKeyValue::Color(c)) => ev.color = c,
                (SrdTrackKind::IllumColor, SrdKeyValue::Color(c)) => ev.illum_color = c,
                (SrdTrackKind::Visible, SrdKeyValue::Int(v)) => ev.visible = v != 0,
                (SrdTrackKind::Visible, SrdKeyValue::Float(v)) => ev.visible = v >= 0.5,
                (SrdTrackKind::Width, SrdKeyValue::Float(v)) => ev.width_override = Some(v),
                (SrdTrackKind::Height, SrdKeyValue::Float(v)) => ev.height_override = Some(v),
                (SrdTrackKind::CropIdx0, SrdKeyValue::Int(v)) => ev.crop_idx0 = Some(v),
                (SrdTrackKind::CropIdx0, SrdKeyValue::Float(v)) => ev.crop_idx0 = Some(v.round() as i32),
                (SrdTrackKind::CropIdx1, SrdKeyValue::Int(v)) => ev.crop_idx1 = Some(v),
                (SrdTrackKind::CropIdx1, SrdKeyValue::Float(v)) => ev.crop_idx1 = Some(v.round() as i32),
                (SrdTrackKind::Alpha, SrdKeyValue::Float(v)) => alpha_override = Some(v.clamp(0.0, 1.0)),
                (SrdTrackKind::IllumAlpha, SrdKeyValue::Float(v)) => illum_alpha_override = Some(v.clamp(0.0, 1.0)),
                (SrdTrackKind::VertexColor(vi), SrdKeyValue::Color(c)) if vi < 4 => {
                    let vc = ev.vertex_colors.get_or_insert(static_vcols);
                    vc[TRK_VC_TO_CIMG[vi as usize]] = c;
                }
                _ => {}
            }
        }
        if let Some(a) = alpha_override {
            ev.color[3] = a;
        }
        if let Some(ia) = illum_alpha_override {
            ev.illum_color[3] = ia;
        }
    }
}

#[expect(clippy::too_many_arguments, reason = "recursive SurfRide layer render state")]
fn render_layer_inner(
    fb: &mut Framebuffer,
    project: &SrdProject,
    layer: &SrdLayer,
    anim: Option<&SrdAnimation>,
    frame: f32,
    overlay_anim: Option<(&SrdAnimation, f32)>,
    parent_mat: Mat2D,
    parent_color: [f32; 4],
    parent_illum: [f32; 4],
    scope: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
    depth: u8,
) {
    if depth > 6 || layer.is_mask() || layer.casts.is_empty() {
        return;
    }

    // Build per-cast evaluated state initialized from static `TRS2`/`TRS3`.
    let mut evals: Vec<EvalCast> = layer
        .casts
        .iter()
        .map(|c| EvalCast {
            pos: c.transform.pos,
            rot: c.transform.rot,
            scale: c.transform.scale,
            visible: c.transform.visible,
            color: c.transform.color,
            illum_color: [0.0; 4],
            width_override: None,
            height_override: None,
            crop_idx0: None,
            crop_idx1: None,
            ref_frame: None,
            vertex_colors: None,
        })
        .collect();

    if let Some(anim) = anim {
        apply_anim_tracks(layer, &mut evals, anim, frame);
    }
    if let Some((ov_anim, ov_frame)) = overlay_anim {
        apply_anim_tracks(layer, &mut evals, ov_anim, ov_frame);
    }

    // Apply runtime overrides.
    for (ci, cast) in layer.casts.iter().enumerate() {
        let ev = &mut evals[ci];
        if let Some(sc) = scope {
            if let Some(&v) = overrides.scoped_visible.get(&(sc.to_owned(), cast.name.clone())) {
                ev.visible = v;
            }
            if let Some(&c) = overrides.scoped_crop_idx0.get(&(sc.to_owned(), cast.name.clone())) {
                ev.crop_idx0 = Some(c);
            }
            if let Some(&col) = overrides.scoped_color.get(&(sc.to_owned(), cast.name.clone())) {
                ev.color = col;
            }
        }
        if let Some(&v) = overrides.visible.get(&cast.name) {
            ev.visible = v;
        }
        if let Some(&c) = overrides.crop_idx0.get(&cast.name) {
            ev.crop_idx0 = Some(c);
        }
        if let Some(&c) = overrides.crop_idx1.get(&cast.name) {
            ev.crop_idx1 = Some(c);
        }
        if let Some(&col) = overrides.color.get(&cast.name) {
            ev.color = col;
        }
        if let Some(&off) = overrides.pos_offset.get(&cast.name) {
            ev.pos[0] += off[0];
            ev.pos[1] += off[1];
        }
        if let Some(&w) = overrides.width.get(&cast.name) {
            ev.width_override = Some(w);
        }
    }

    // Walk cast tree starting from node 0 (and its top-level siblings).
    let mut cur = 0i32;
    let mut guard = 0usize;
    while cur >= 0 && (cur as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let idx = cur as usize;
        walk_cast(
            fb,
            project,
            layer,
            &evals,
            idx,
            parent_mat,
            parent_color,
            parent_illum,
            scope,
            None,
            resolver,
            overrides,
            text_slots,
            depth,
        );
        cur = layer.casts[idx].next_sibling;
    }
}

#[expect(clippy::too_many_arguments, reason = "recursive SurfRide cast traversal")]
fn walk_cast(
    fb: &mut Framebuffer,
    project: &SrdProject,
    layer: &SrdLayer,
    evals: &[EvalCast],
    idx: usize,
    parent_mat: Mat2D,
    parent_color: [f32; 4],
    parent_illum: [f32; 4],
    scope: Option<&str>,
    parent_name: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
    depth: u8,
) {
    let cast = &layer.casts[idx];
    let ev = &evals[idx];
    if !ev.visible {
        return;
    }

    let world_color = std::array::from_fn(|i| (parent_color[i] * ev.color[i]).clamp(0.0, 1.0));
    if world_color[3] <= 0.001 {
        return;
    }
    let world_illum = [
        (parent_illum[0] + ev.illum_color[0] * ev.illum_color[3]).clamp(0.0, 1.0),
        (parent_illum[1] + ev.illum_color[1] * ev.illum_color[3]).clamp(0.0, 1.0),
        (parent_illum[2] + ev.illum_color[2] * ev.illum_color[3]).clamp(0.0, 1.0),
        parent_illum[3].max(ev.illum_color[3]).clamp(0.0, 1.0),
    ];

    let is_3d = (layer.flags & 0x01) != 0;
    let local_mat = if is_3d {
        let sx = ev.scale[0] * ev.rot[1].cos();
        let sy = ev.scale[1] * ev.rot[0].cos();
        Mat2D::from_trs(ev.pos[0], -ev.pos[1], -ev.rot[2], sx, sy)
    } else {
        Mat2D::from_trs(ev.pos[0], ev.pos[1], -ev.rot[2], ev.scale[0], ev.scale[1])
    };
    let world_mat = parent_mat.mul(local_mat);

    match &cast.data {
        SrdCastData::Null => {}
        SrdCastData::Image(img) => {
            draw_image_cast(fb, project, cast, ev, img, world_mat, world_color, world_illum, scope, resolver, overrides, text_slots);
        }
        SrdCastData::Slice(sl) => {
            draw_slice_cast(fb, project, ev, sl, world_mat, world_color, resolver);
        }
        SrdCastData::Number(num) => {
            draw_number_cast(
                fb,
                project,
                cast,
                ev,
                num,
                world_mat,
                world_color,
                scope,
                parent_name,
                resolver,
                overrides,
            );
        }
        SrdCastData::Reference(rf) => {
            let target_proj = if rf.scene_name.is_empty() || rf.scene_name == project.name {
                Some(project)
            } else {
                resolver.resolve_project(&rf.scene_name).or(Some(project))
            };
            if let Some(tp) = target_proj
                && let Some((_, sub_layer)) = tp.find_layer(&rf.layer_name)
                && !sub_layer.is_mask()
            {
                    let (sub_anim, sub_frame) = if let Some((an, fr)) = overrides.ref_anims.get(&cast.name) {
                        let a = sub_layer
                            .anim_index_by_name
                            .get(an)
                            .copied()
                            .and_then(|i| sub_layer.animations.get(i));
                        (a, *fr)
                    } else {
                        let a = if rf.anim_name.is_empty() {
                            sub_layer.animations.get(usize::from(rf.anim_index))
                        } else {
                            sub_layer
                                .anim_index_by_name
                                .get(&rf.anim_name)
                                .copied()
                                .and_then(|i| sub_layer.animations.get(i))
                        };
                        (a, ev.ref_frame.unwrap_or(rf.frame))
                    };
                    let sub_overlay = overrides.ref_overlay_anims.get(&cast.name).and_then(|(an, fr)| {
                        sub_layer
                            .anim_index_by_name
                            .get(an)
                            .copied()
                            .and_then(|i| sub_layer.animations.get(i))
                            .map(|a| (a, *fr))
                    });
                    render_layer_inner(
                        fb,
                        tp,
                        sub_layer,
                        sub_anim,
                        sub_frame,
                        sub_overlay,
                        world_mat,
                        world_color,
                        world_illum,
                        Some(cast.name.as_str()),
                        resolver,
                        overrides,
                        text_slots,
                        depth + 1,
                    );
                }
        }
        SrdCastData::Text(txt) => {
            let text = overrides.texts.get(&cast.name).cloned().unwrap_or_else(|| txt.default_text.clone());
            if !text.is_empty() {
                let p = world_mat.transform_pt(0.0, 0.0);
                let align = match txt.align {
                    1 | 4 => TextSlotAlign::Center,
                    2 | 5 => TextSlotAlign::Right,
                    _ => TextSlotAlign::Left,
                };
                text_slots.push(SurfRideTextSlot {
                    cast_name: cast.name.clone(),
                    text,
                    rect: [p[0], p[1], 320.0 * world_mat.a.abs(), 24.0 * world_mat.d.abs()],
                    color: world_color,
                    align,
                    font_scale: txt.scale[1].max(0.5) * world_mat.d.abs(),
                });
            }
        }
    }

    // Recurse into children.
    let mut child = cast.first_child;
    let mut guard = 0usize;
    while child >= 0 && (child as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let cidx = child as usize;
        walk_cast(
            fb,
            project,
            layer,
            evals,
            cidx,
            world_mat,
            world_color,
            world_illum,
            scope,
            Some(cast.name.as_str()),
            resolver,
            overrides,
            text_slots,
            depth,
        );
        child = layer.casts[cidx].next_sibling;
    }
}

fn is_engine_postfx_cast(name: &str) -> bool {
    name.starts_with("EXT_distortion")
        || name.starts_with("EXP_distortion")
        || name.starts_with("EXT_blur")
        || name.starts_with("distortion_")
        || name.starts_with("RefractionEff")
}

#[expect(clippy::too_many_arguments, reason = "SurfRide CIMG draw parameters")]
fn draw_image_cast(
    fb: &mut Framebuffer,
    project: &SrdProject,
    cast: &SrdCast,
    ev: &EvalCast,
    img: &SrdImageData,
    world_mat: Mat2D,
    world_color: [f32; 4],
    world_illum: [f32; 4],
    scope: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    if is_engine_postfx_cast(&cast.name) {
        return;
    }
    let w = ev.width_override.unwrap_or(img.width);
    let h = ev.height_override.unwrap_or(img.height);
    if w <= 0.0 || h <= 0.0 {
        return;
    }

    let pivot_x = match ev.width_override {
        Some(ow) if img.width > 0.0 => img.pivot[0] * (ow / img.width),
        _ => img.pivot[0],
    };
    let pivot_y = match ev.height_override {
        Some(oh) if img.height > 0.0 => img.pivot[1] * (oh / img.height),
        _ => img.pivot[1],
    };
    let x0 = -pivot_x;
    let y0 = -pivot_y;

    // Text-placeholder `CIMG` (e.g. `T_music_title`, `T_player_name`, `T_team_name`, `T_credit_txt_00`):
    // emit a screen-space `SurfRideTextSlot` for crisp GPUI text rendering instead of drawing a white box.
    if img.is_text_placeholder() {
        let maybe_text = overrides
            .texts
            .get(&cast.name)
            .cloned()
            .or_else(|| img.text.as_ref().map(|t| t.default_text.clone()));
        if let Some(text) = maybe_text
            && !text.is_empty() {
                let tl = world_mat.transform_pt(x0, y0);
                let br = world_mat.transform_pt(x0 + w, y0 + h);
                let rx0 = tl[0].min(br[0]);
                let ry0 = tl[1].min(br[1]);
                let rw = (br[0] - tl[0]).abs();
                let rh = (br[1] - tl[1]).abs();
                let align = img
                    .text
                    .as_ref()
                    .map_or(TextSlotAlign::Left, |t| match t.align {
                        1 | 4 => TextSlotAlign::Center,
                        2 | 5 => TextSlotAlign::Right,
                        _ => TextSlotAlign::Left,
                    });
                let font_scale = img.text.as_ref().map_or(1.0, |t| t.scale[1].max(0.5));
                text_slots.push(SurfRideTextSlot {
                    cast_name: cast.name.clone(),
                    text,
                    rect: [rx0, ry0, rw, rh],
                    color: world_color,
                    align,
                    font_scale,
                });
            }
        return;
    }

    // Optional horizontal fill clip (`0.0..=1.0`, used for `C_gauge_body_00`).
    let fill_x = overrides.fill_ratio_x.get(&cast.name).copied().unwrap_or(1.0).clamp(0.0, 1.0);
    if fill_x <= 0.0005 {
        return;
    }
    let eff_w = w * fill_x;

    let pts = [
        world_mat.transform_pt(x0, y0),
        world_mat.transform_pt(x0 + eff_w, y0),
        world_mat.transform_pt(x0 + eff_w, y0 + h),
        world_mat.transform_pt(x0, y0 + h),
    ];

    let raw_vcols = ev.vertex_colors.unwrap_or(img.vertex_colors);
    // SurfRide stores CIMG vertex colors in `[TL, BL, TR, BR]` order; map to clockwise `[TL, TR, BR, BL]`.
    let vcols = [raw_vcols[0], raw_vcols[2], raw_vcols[3], raw_vcols[1]];
    let colors: [[f32; 4]; 4] = std::array::from_fn(|i| {
        std::array::from_fn(|ch| (world_color[ch] * vcols[i][ch]).clamp(0.0, 1.0))
    });
    let blend = match img.blend_mode() {
        SrdBlendMode::Alpha => BlendMode::Alpha,
        SrdBlendMode::Additive => BlendMode::Additive,
        SrdBlendMode::Subtract => BlendMode::Subtract,
        SrdBlendMode::Multiply => BlendMode::Multiply,
    };
    let flip_x = img.flip_x();
    let flip_y = img.flip_y();

    // Resolve optional secondary mask crop (`crops1`).
    let mut active_c1: Option<(&str, [f32; 4])> = None;
    if !img.crops1.is_empty() {
        let c1i = ev.crop_idx1.unwrap_or(img.crop_idx1);
        if c1i >= 0
            && let Some(c1_ref) = img.crops1.get(c1i as usize)
        {
            if c1_ref.tex_idx < 0 || c1_ref.crop_idx < 0 {
                return;
            }
            active_c1 = project.resolve_crop(*c1_ref);
        }
    }

    let illum_active = world_illum[3] > 0.005
        && (world_illum[0] + world_illum[1] + world_illum[2]) > 0.005;
    let illum_col = [
        world_illum[0],
        world_illum[1],
        world_illum[2],
        world_color[3].clamp(0.0, 1.0),
    ];

    // 1. Check scoped or global runtime texture override (Frame, Nameplate, Trophy, Character, Skill, Jacket).
    let tex_override = scope
        .and_then(|sc| overrides.scoped_textures.get(&(sc.to_owned(), cast.name.clone())))
        .or_else(|| overrides.textures.get(&cast.name));
    if let Some(ov) = tex_override {
        let (sx, sy, sw, sh) = ov
            .src
            .or_else(|| placeholder_crop_on(project, img, ov.tex))
            .unwrap_or((0.0, 0.0, ov.tex.width as f32, ov.tex.height as f32));
        fb.blit_2d_quad_clamped_flipped(pts, ov.tex, (sx, sy, sw * fill_x, sh), colors, blend, flip_x, flip_y);
        if illum_active {
            fb.blit_2d_quad_clamped_flipped(
                pts,
                ov.tex,
                (sx, sy, sw * fill_x, sh),
                [illum_col; 4],
                BlendMode::Additive,
                flip_x,
                flip_y,
            );
        }
        return;
    }

    // 2. Otherwise resolve crop from `CREF`.
    if img.crops0.is_empty() {
        fb.draw_2d_solid_quad(pts, colors, blend);
        return;
    }

    let ci = ev.crop_idx0.unwrap_or(img.crop_idx0).clamp(0, img.crops0.len().saturating_sub(1) as i32) as usize;
    let crop_ref = img.crops0[ci];
    if crop_ref.tex_idx < 0 || crop_ref.crop_idx < 0 {
        fb.draw_2d_solid_quad(pts, colors, blend);
        return;
    }
    if let Some((tex_name, c0_rect)) = project.resolve_crop(crop_ref) {
        if let Some((t1_name, c1_rect)) = active_c1
            && let Some(masked) =
                resolver.resolve_masked_crop(tex_name, c0_rect, t1_name, c1_rect, blend == BlendMode::Additive)
        {
            let sw = masked.width as f32 * fill_x;
            let sh = masked.height as f32;
            fb.blit_2d_quad_clamped_flipped(pts, masked, (0.0, 0.0, sw, sh), colors, blend, flip_x, flip_y);
            if illum_active {
                fb.blit_2d_quad_clamped_flipped(
                    pts,
                    masked,
                    (0.0, 0.0, sw, sh),
                    [illum_col; 4],
                    BlendMode::Additive,
                    flip_x,
                    flip_y,
                );
            }
            return;
        }
        if let Some(tex) = resolver.resolve_texture(tex_name) {
            let [cx0, cy0, cx1, cy1] = c0_rect;
            let sw = (cx1 - cx0).max(0.0) * fill_x;
            let sh = (cy1 - cy0).max(0.0);
            if sw > 0.0 && sh > 0.0 {
                fb.blit_2d_quad_clamped_flipped(pts, tex, (cx0, cy0, sw, sh), colors, blend, flip_x, flip_y);
                if illum_active {
                    fb.blit_2d_quad_clamped_flipped(
                        pts,
                        tex,
                        (cx0, cy0, sw, sh),
                        [illum_col; 4],
                        BlendMode::Additive,
                        flip_x,
                        flip_y,
                    );
                }
            }
        }
    }
}

/// The cast's own crop, as a fraction of its placeholder texture, mapped onto `tex`.
fn placeholder_crop_on(project: &SrdProject, img: &SrdImageData, tex: &GpuTexture) -> Option<(f32, f32, f32, f32)> {
    let crop_ref = *img.crops0.first()?;
    let ti = usize::try_from(crop_ref.tex_idx).ok()?;
    let placeholder = project.textures.get(ti)?;
    let (_, [x0, y0, x1, y1]) = project.resolve_crop(crop_ref)?;
    let (pw, ph) = (placeholder.width as f32, placeholder.height as f32);
    if pw <= 0.0 || ph <= 0.0 || x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (tw, th) = (tex.width as f32, tex.height as f32);
    Some((x0 / pw * tw, y0 / ph * th, (x1 - x0) / pw * tw, (y1 - y0) / ph * th))
}

fn draw_slice_cast(
    fb: &mut Framebuffer,
    project: &SrdProject,
    ev: &EvalCast,
    sl: &SrdSliceData,
    world_mat: Mat2D,
    world_color: [f32; 4],
    resolver: &dyn SurfRideTextureResolver,
) {
    let w = ev.width_override.unwrap_or(sl.width);
    let h = ev.height_override.unwrap_or(sl.height);
    let hc = usize::from(sl.h_count).clamp(1, 3);
    let vc = usize::from(sl.v_count).clamp(1, 3);
    if w <= 0.0 || h <= 0.0 || sl.cells.len() < hc * vc {
        return;
    }

    // Compute column widths and row heights from fixed cells vs stretch cells.
    let mut col_w = [0.0f32; 3];
    let mut fixed_w_sum = 0.0f32;
    let mut flex_cols = 0usize;
    for (cx, dst) in col_w.iter_mut().enumerate().take(hc) {
        let fw = sl.cells[cx].fixed_width;
        if fw > 0.0 {
            *dst = fw;
            fixed_w_sum += fw;
        } else {
            flex_cols += 1;
        }
    }
    if flex_cols > 0 {
        let rem = (w - fixed_w_sum).max(0.0) / flex_cols as f32;
        for cw in col_w.iter_mut().take(hc) {
            if *cw <= 0.0 {
                *cw = rem;
            }
        }
    } else if fixed_w_sum > 0.0 {
        let s = w / fixed_w_sum;
        for cw in col_w.iter_mut().take(hc) {
            *cw *= s;
        }
    }

    let mut row_h = [0.0f32; 3];
    let mut fixed_h_sum = 0.0f32;
    let mut flex_rows = 0usize;
    for (ry, dst) in row_h.iter_mut().enumerate().take(vc) {
        let fh = sl.cells[ry * hc].fixed_height;
        if fh > 0.0 {
            *dst = fh;
            fixed_h_sum += fh;
        } else {
            flex_rows += 1;
        }
    }
    if flex_rows > 0 {
        let rem = (h - fixed_h_sum).max(0.0) / flex_rows as f32;
        for rh in row_h.iter_mut().take(vc) {
            if *rh <= 0.0 {
                *rh = rem;
            }
        }
    } else if fixed_h_sum > 0.0 {
        let s = h / fixed_h_sum;
        for rh in row_h.iter_mut().take(vc) {
            *rh *= s;
        }
    }

    let mut y_cur = -sl.pivot[1];
    for (ry, &ch) in row_h.iter().enumerate().take(vc) {
        let mut x_cur = -sl.pivot[0];
        for (cx, &cw) in col_w.iter().enumerate().take(hc) {
            let cell = &sl.cells[ry * hc + cx];
            if cw > 0.5 && ch > 0.5 {
                let ci = usize::try_from(cell.crop_idx).ok();
                if let Some(crop_ref) = ci.and_then(|i| sl.crops.get(i).copied())
                    && let Some((tex_name, [sx0, sy0, sx1, sy1])) = project.resolve_crop(crop_ref)
                        && let Some(tex) = resolver.resolve_texture(tex_name) {
                            let pts = [
                                world_mat.transform_pt(x_cur, y_cur),
                                world_mat.transform_pt(x_cur + cw, y_cur),
                                world_mat.transform_pt(x_cur + cw, y_cur + ch),
                                world_mat.transform_pt(x_cur, y_cur + ch),
                            ];
                            let tint: [f32; 4] =
                                std::array::from_fn(|k| (world_color[k] * cell.color[k]).clamp(0.0, 1.0));
                            fb.blit_2d_quad_clamped(
                                pts,
                                tex,
                                (sx0, sy0, (sx1 - sx0).max(0.0), (sy1 - sy0).max(0.0)),
                                [tint; 4],
                                BlendMode::Alpha,
                            );
                        }
            }
            x_cur += cw;
        }
        y_cur += ch;
    }
}

#[expect(clippy::too_many_arguments, reason = "SurfRide CNUM draw parameters")]
fn draw_number_cast(
    fb: &mut Framebuffer,
    project: &SrdProject,
    cast: &SrdCast,
    ev: &EvalCast,
    num: &SrdNumberData,
    world_mat: Mat2D,
    world_color: [f32; 4],
    scope: Option<&str>,
    parent_name: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
) {
    if num.crops.len() < 10 {
        return;
    }
    let val = parent_name
        .and_then(|pn| overrides.scoped_numbers.get(&(pn.to_owned(), cast.name.clone())).copied())
        .or_else(|| scope.and_then(|sc| overrides.scoped_numbers.get(&(sc.to_owned(), cast.name.clone())).copied()))
        .or_else(|| overrides.numbers.get(&cast.name).copied())
        .unwrap_or_else(|| {
            if (num.num_flags & 0x18) != 0 && num.frac_digits > 0 {
                NumberOverride::FixedDecimal {
                    value: num.default_int as f32 + num.default_frac,
                    frac_digits: num.frac_digits,
                }
            } else {
                NumberOverride::Int(u64::from(num.default_int))
            }
        });

    let comma_idx = if (num.num_flags & 0x02) != 0 && num.crops.len() >= 11 {
        usize::try_from(num.comma_crop).ok().map(|i| {
            if i < num.crops.len() { i } else { num.crops.len() - 1 }
        })
    } else {
        None
    };

    // Build glyph sequence: `(crop_ref, width, height, is_punct)`.
    let mut glyphs: Vec<(SrdCropRef, f32, f32, bool)> = Vec::with_capacity(12);
    let push_int_digits = |n: u64, with_comma: Option<usize>, out: &mut Vec<(SrdCropRef, f32, f32, bool)>| {
        let s = n.to_string();
        let bytes = s.as_bytes();
        for (i, &b) in bytes.iter().enumerate() {
            if let Some(ci) = with_comma
                && i > 0
                && (bytes.len() - i).is_multiple_of(3)
                && let Some(&cr) = num.crops.get(ci)
            {
                out.push((cr, num.punct_w, num.punct_h, true));
            }
            let d = usize::from(b.saturating_sub(b'0')).min(9);
            out.push((num.crops[d], num.digit_w, num.digit_h, false));
        }
    };

    match val {
        NumberOverride::Int(n) => {
            push_int_digits(n, comma_idx, &mut glyphs);
        }
        NumberOverride::FixedDecimal { value, frac_digits } => {
            let scale = 10_f64.powi(i32::from(frac_digits));
            let scaled = (f64::from(value.max(0.0)) * scale).round() as u64;
            let div = scale as u64;
            let int_part = scaled / div.max(1);
            let frac_part = scaled % div.max(1);
            push_int_digits(int_part, None, &mut glyphs);
            if frac_digits > 0 {
                if let Ok(di) = usize::try_from(num.dot_crop)
                    && let Some(&cr) = num.crops.get(di) {
                        glyphs.push((cr, num.punct_w, num.punct_h, true));
                    }
                let frac_str = format!("{frac_part:0width$}", width = usize::from(frac_digits));
                for &b in frac_str.as_bytes() {
                    let d = usize::from(b.saturating_sub(b'0')).min(9);
                    glyphs.push((num.crops[d], num.digit_w, num.digit_h, false));
                }
            }
        }
    }

    if glyphs.is_empty() {
        return;
    }

    // Compute total advance width using digit & punctuation kerning.
    let mut total_w = 0.0f32;
    for (i, &(_, gw, _, is_p)) in glyphs.iter().enumerate() {
        total_w += gw;
        if i + 1 < glyphs.len() {
            let next_p = glyphs[i + 1].3;
            total_w += if is_p || next_p { num.punct_spacing } else { num.digit_spacing };
        }
    }

    let box_w = ev.width_override.unwrap_or(num.width);
    let box_h = ev.height_override.unwrap_or(num.height);
    let x_box0 = -num.pivot[0];
    let y_box0 = -num.pivot[1];

    // SurfRide `CNUM` alignment (`align_flags & 0x0f`): 0 = Left, 4 = Center, 8 = Right.
    let start_x = match num.align_flags & 0x0f {
        0 => x_box0,
        8 => x_box0 + box_w - total_w,
        _ => x_box0 + (box_w - total_w) * 0.5,
    };

    let mut cur_x = start_x;
    for (i, &(crop_ref, gw, gh, is_p)) in glyphs.iter().enumerate() {
        if let Some((tex_name, [sx0, sy0, sx1, sy1])) = project.resolve_crop(crop_ref)
            && let Some(tex) = resolver.resolve_texture(tex_name) {
                // Punctuation (dots/commas) align to the bottom baseline of digits.
                let gy = if is_p { y_box0 + (box_h - gh) } else { y_box0 + (box_h - gh) * 0.5 };
                let pts = [
                    world_mat.transform_pt(cur_x, gy),
                    world_mat.transform_pt(cur_x + gw, gy),
                    world_mat.transform_pt(cur_x + gw, gy + gh),
                    world_mat.transform_pt(cur_x, gy + gh),
                ];
                fb.blit_2d_quad_clamped(
                    pts,
                    tex,
                    (sx0, sy0, (sx1 - sx0).max(0.0), (sy1 - sy0).max(0.0)),
                    [world_color; 4],
                    BlendMode::Alpha,
                );
            }
        let next_p = glyphs.get(i + 1).is_some_and(|g| g.3);
        cur_x += gw + if is_p || next_p { num.punct_spacing } else { num.digit_spacing };
    }
}
