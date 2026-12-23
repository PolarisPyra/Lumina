//! SEGA SurfRide `.srd` runtime animation evaluator and 2D/3D renderer.
//!
//! Renders any [`SrdLayer`] onto a [`Framebuffer`] in scene virtual coordinates (typically
//! `1920x1080`) mapped to the framebuffer viewport, supporting:
//! - Full hierarchical 2D (`TRS2`) and 3D perspective (`TRS3` + `CAM `) transforms with `NODE`
//!   inheritance flags (`material`, `illum`, `display`), static & animated `illum` glow.
//! - Keyframe track evaluation (`Constant`, `Linear`, `Hermite`) across all SurfRide tracks
//!   including `RefFrame` (kind 23), signed frame bounds, per-track looping, and `AnimParamData`
//!   `nextAnim` chaining.
//! - Real stencil/mask layer clipping (`LAYR` `flags & 0x10` + tag `35` bitset and sibling `CRFD`
//!   mask references) via exact Sutherland-Hodgman polygon clipping.
//! - `CIMG` image sprites (alpha/additive/subtract/multiply + `ExtParamData` custom blend/post-fx,
//!   4-corner vertex colors, dual-crop `CRE1` combining via `crop1_blend`, texel-clamped atlas
//!   crops, horizontal fill clipping, solid untextured rects, runtime texture swaps).
//! - `CSLI` / `SLIC` 3x1, 1x3, and 3x3 9-slice sprites with blend modes, vertex colors, and illum.
//! - `CRFD` instanced reference layers (resolving within the same or another [`SrdProject`]).
//! - `CNUM` bitmap digit rendering with alignment, thousands commas, +/- signs, zero-padding,
//!   fractional digits, blend modes, vertex colors, and illum.
//! - `TEXT` and text-placeholder `CIMG` boxes collected into [`SurfRideTextSlot`]s carrying full
//!   `FontParamData` styling (outline, shadow, point size, bold/italic, scroll speed).

use std::collections::HashMap;
use std::sync::Arc;

use crate::dds::Texture;
use crate::raster::{BlendMode, Framebuffer, GpuTexture};

use super::model::{
    SrdAnimation, SrdBlendMode, SrdCamera, SrdCast, SrdCastData, SrdCropRef, SrdExtParam, SrdFontParam,
    SrdImageData, SrdInterp, SrdKey, SrdKeyValue, SrdLayer, SrdNumberData, SrdProject, SrdScene,
    SrdSliceData, SrdTrack, SrdTrackKind,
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
    SignedInt(i64),
    FixedDecimal { value: f32, frac_digits: u16 },
}

/// Horizontal text alignment emitted for a [`SurfRideTextSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSlotAlign {
    Left,
    Center,
    Right,
}

/// Vertical text alignment emitted for a [`SurfRideTextSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSlotVAlign {
    Top,
    Middle,
    Bottom,
}

/// Decodes H/V alignment from SurfRide `TEXT` tag 120 (`flags`), verified in `chusanApp.exe`
/// (`SrTextCast`: `0xad7080..0xad7344`):
/// - bits `0x0c`: `0` Left, `4` Center, `8` Right
/// - bits `0x30`: `0` Top, `0x10` Middle, `0x20` Bottom
#[inline]
const fn decode_text_flags(flags: u32) -> (TextSlotAlign, TextSlotVAlign) {
    let align = match flags & 0x0c {
        4 => TextSlotAlign::Center,
        8 => TextSlotAlign::Right,
        _ => TextSlotAlign::Left,
    };
    let valign = match flags & 0x30 {
        0x10 => TextSlotVAlign::Middle,
        0x20 => TextSlotVAlign::Bottom,
        _ => TextSlotVAlign::Top,
    };
    (align, valign)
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
    pub valign: TextSlotVAlign,
    /// Nominal point size from `SrdProject::fonts[TEXT.font_index]` (e.g. `14.0`, `18.0`, `24.0`, `32.0`, `60.0`).
    pub font_point_size: Option<f32>,
    /// `TEXT.scale.x` multiplier from the SurfRide `TEXT` chunk.
    pub font_scale_x: f32,
    /// `TEXT.scale.y` multiplier from the SurfRide `TEXT` chunk.
    pub font_scale: f32,
    /// World cast scale mapped to framebuffer pixels (`[rw / local_w, rh / local_h]`).
    pub cast_scale: [f32; 2],
    pub font_param: Option<SrdFontParam>,
    /// `true` when already rendered directly into the framebuffer using authentic SEGA `.rfz` fonts.
    pub rendered_by_rfo: bool,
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
    /// Additional stacked animations applied in order on a `CRFD` reference cast
    /// (matching `chusanApp.exe:0xbb9910` concurrent animation slots).
    pub ref_extra_anims: HashMap<String, Vec<(String, f32)>>,
    pub pos_offset: HashMap<String, [f32; 2]>,
    /// Optional per-reference-cast scoped overrides (keyed by parent `CRFD` cast name).
    pub scoped_visible: HashMap<(String, String), bool>,
    pub scoped_crop_idx0: HashMap<(String, String), i32>,
    pub scoped_color: HashMap<(String, String), [f32; 4]>,
    pub scoped_numbers: HashMap<(String, String), NumberOverride>,
    pub scoped_textures: HashMap<(String, String), TextureOverride<'a>>,
    /// When `true`, skips automatic scene mask-layer clipping (useful in the SRD inspector).
    pub disable_masks: bool,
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
    ) -> Option<GpuTexture> {
        None
    }

    fn resolve_masked_crop_mode(
        &self,
        tex0: &str,
        crop0: [f32; 4],
        tex1: &str,
        crop1: [f32; 4],
        additive: bool,
        _crop1_blend: i16,
    ) -> Option<GpuTexture> {
        self.resolve_masked_crop(tex0, crop0, tex1, crop1, additive)
    }

    /// Returns whether `crop` within `tex_name` contains any pixel with `alpha < 250`,
    /// used by the GPU dual-textured masked quad shader to pick alpha vs luminance masking.
    fn resolve_crop_has_alpha(&self, _tex_name: &str, _crop: [f32; 4]) -> Option<bool> {
        None
    }
}

#[inline]
fn get_scoped<'m, V>(map: &'m HashMap<(String, String), V>, scope: &str, name: &str) -> Option<&'m V> {
    if map.is_empty() {
        return None;
    }
    if let Some(v) = map.iter().find_map(|((s, n), v)| (s == scope && n == name).then_some(v)) {
        return Some(v);
    }
    if let Some((_, tail)) = scope.rsplit_once('/') {
        return map.iter().find_map(|((s, n), v)| (s == tail && n == name).then_some(v));
    }
    None
}

/// Key identifying a pre-baked dual-crop (`crop0` + `crop1`) composite texture.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MaskedCropKey {
    tex0: String,
    crop0: [i32; 4],
    tex1: String,
    crop1: [i32; 4],
    additive: bool,
    crop1_blend: i16,
}

impl MaskedCropKey {
    #[must_use]
    pub fn new(
        tex0: &str,
        crop0: [f32; 4],
        tex1: &str,
        crop1: [f32; 4],
        additive: bool,
        crop1_blend: i16,
    ) -> Self {
        Self {
            tex0: tex0.to_owned(),
            crop0: crop0.map(|v| v.round() as i32),
            tex1: tex1.to_owned(),
            crop1: crop1.map(|v| v.round() as i32),
            additive,
            crop1_blend,
        }
    }
}

fn sample_crop_bilinear(tex: &Texture, crop: [f32; 4], u: f32, v: f32) -> [f32; 4] {
    let tw = tex.width.max(1) as f32;
    let th = tex.height.max(1) as f32;
    let cx0 = crop[0].clamp(0.0, tw - 1.0);
    let cy0 = crop[1].clamp(0.0, th - 1.0);
    let cx1 = crop[2].clamp(cx0 + 1.0, tw);
    let cy1 = crop[3].clamp(cy0 + 1.0, th);
    let fx = (cx0 + u * (cx1 - cx0) - 0.5).clamp(cx0, cx1 - 1.0);
    let fy = (cy0 + v * (cy1 - cy0) - 0.5).clamp(cy0, cy1 - 1.0);
    let x0 = fx.floor() as u32;
    let y0 = fy.floor() as u32;
    let x1 = (x0 + 1).min((cx1.ceil() as u32).saturating_sub(1)).min(tex.width - 1);
    let y1 = (y0 + 1).min((cy1.ceil() as u32).saturating_sub(1)).min(tex.height - 1);
    let tx = (fx - x0 as f32).clamp(0.0, 1.0);
    let ty = (fy - y0 as f32).clamp(0.0, 1.0);
    let px = |x: u32, y: u32| -> [f32; 4] {
        let i = ((y as usize) * (tex.width as usize) + (x as usize)) * 4;
        [
            f32::from(tex.rgba[i]) / 255.0,
            f32::from(tex.rgba[i + 1]) / 255.0,
            f32::from(tex.rgba[i + 2]) / 255.0,
            f32::from(tex.rgba[i + 3]) / 255.0,
        ]
    };
    let p00 = px(x0, y0);
    let p10 = px(x1, y0);
    let p01 = px(x0, y1);
    let p11 = px(x1, y1);
    std::array::from_fn(|c| {
        let top = p00[c] + (p10[c] - p00[c]) * tx;
        let bot = p01[c] + (p11[c] - p01[c]) * tx;
        top + (bot - top) * ty
    })
}

/// Combines a SurfRide dual-texture `CIMG` (`crop0` + `crop1`) according to `crop1_blend` (`tag 76`).
#[must_use]
pub fn bake_masked_crop(
    tex0: &Texture,
    crop0: [f32; 4],
    tex1: &Texture,
    crop1: [f32; 4],
    additive: bool,
    crop1_blend: i16,
) -> Option<GpuTexture> {
    let w0 = (crop0[2] - crop0[0]).round().max(0.0) as u32;
    let h0 = (crop0[3] - crop0[1]).round().max(0.0) as u32;
    let w1 = (crop1[2] - crop1[0]).round().max(0.0) as u32;
    let h1 = (crop1[3] - crop1[1]).round().max(0.0) as u32;
    if w0 == 0 || h0 == 0 || w1 == 0 || h1 == 0 {
        return None;
    }
    let out_w = w0.max(w1).min(1024);
    let out_h = h0.max(h1).min(1024);

    let x1_start = (crop1[0].floor().max(0.0) as u32).min(tex1.width.saturating_sub(1));
    let y1_start = (crop1[1].floor().max(0.0) as u32).min(tex1.height.saturating_sub(1));
    let x1_end = (crop1[2].ceil().max(0.0) as u32).min(tex1.width);
    let y1_end = (crop1[3].ceil().max(0.0) as u32).min(tex1.height);
    let mut c1_has_alpha = false;
    'scan: for y in y1_start..y1_end {
        let row = (y as usize) * (tex1.width as usize);
        for x in x1_start..x1_end {
            if tex1.rgba[(row + x as usize) * 4 + 3] < 250 {
                c1_has_alpha = true;
                break 'scan;
            }
        }
    }

    let mut rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
    for y in 0..out_h {
        let v = (y as f32 + 0.5) / out_h as f32;
        for x in 0..out_w {
            let u = (x as f32 + 0.5) / out_w as f32;
            let p0 = sample_crop_bilinear(tex0, crop0, u, v);
            let p1 = sample_crop_bilinear(tex1, crop1, u, v);
            let (r, g, b, a) = match crop1_blend {
                // Mode 2: `crop0` shape filled/tinted by `crop1` gradient/color (e.g. `L_Playing_clear` banners).
                2 => (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * p1[3]),
                // Mode 3: `crop0` swatch colored & masked by `crop1` aura/spark silhouette
                // (e.g. `L_Common_Avatar_Cover_Eff_00`).
                3 => {
                    if c1_has_alpha {
                        (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * p1[3])
                    } else {
                        let luma = (p1[0] * 0.299 + p1[1] * 0.587 + p1[2] * 0.114).clamp(0.0, 1.0);
                        (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * luma)
                    }
                }
                // Mode 1 / 4 / default: alpha or luminance mask.
                _ => {
                    if additive || c1_has_alpha {
                        (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * p1[3])
                    } else {
                        let luma = (p1[0] * 0.299 + p1[1] * 0.587 + p1[2] * 0.114).clamp(0.0, 1.0);
                        (p0[0], p0[1], p0[2], p0[3] * luma)
                    }
                }
            };
            let idx = ((y as usize) * (out_w as usize) + (x as usize)) * 4;
            rgba[idx] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }

    Some(GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(out_w, out_h, rgba))))
}

/// 2D affine matrix `[[a, c, tx], [b, d, ty]]` mapping local `(x, y)` to screen `(X, Y)`.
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

/// Row-major 4x4 matrix for SurfRide 3D layers (`TRS3` + `CAM ` perspective projection).
#[derive(Debug, Clone, Copy)]
struct Mat4([[f32; 4]; 4]);

impl Mat4 {
    const fn identity() -> Self {
        Self([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    fn mul(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|r| {
            std::array::from_fn(|c| {
                self.0[r][0] * rhs.0[0][c]
                    + self.0[r][1] * rhs.0[1][c]
                    + self.0[r][2] * rhs.0[2][c]
                    + self.0[r][3] * rhs.0[3][c]
            })
        }))
    }

    /// `T(pos) * Rz(rot[2]) * Ry(rot[1]) * Rx(rot[0]) * S(scale)`.
    fn from_trs(pos: [f32; 3], rot: [f32; 3], scale: [f32; 3]) -> Self {
        let (sx, cx) = rot[0].sin_cos();
        let (sy, cy) = rot[1].sin_cos();
        let (sz, cz) = rot[2].sin_cos();

        // R = Rz * Ry * Rx
        let r00 = cz * cy;
        let r01 = cz * sy * sx - sz * cx;
        let r02 = cz * sy * cx + sz * sx;
        let r10 = sz * cy;
        let r11 = sz * sy * sx + cz * cx;
        let r12 = sz * sy * cx - cz * sx;
        let r20 = -sy;
        let r21 = cy * sx;
        let r22 = cy * cx;

        Self([
            [r00 * scale[0], r01 * scale[1], r02 * scale[2], pos[0]],
            [r10 * scale[0], r11 * scale[1], r12 * scale[2], pos[1]],
            [r20 * scale[0], r21 * scale[1], r22 * scale[2], pos[2]],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    #[inline]
    fn transform_vec4(self, v: [f32; 4]) -> [f32; 4] {
        [
            self.0[0][0] * v[0] + self.0[0][1] * v[1] + self.0[0][2] * v[2] + self.0[0][3] * v[3],
            self.0[1][0] * v[0] + self.0[1][1] * v[1] + self.0[1][2] * v[2] + self.0[1][3] * v[3],
            self.0[2][0] * v[0] + self.0[2][1] * v[1] + self.0[2][2] * v[2] + self.0[2][3] * v[3],
            self.0[3][0] * v[0] + self.0[3][1] * v[1] + self.0[3][2] * v[2] + self.0[3][3] * v[3],
        ]
    }

    /// Computes the inverse of an affine 4x4 matrix (assuming bottom row `[0, 0, 0, 1]`).
    fn inverse_affine(self) -> Option<Self> {
        let m = self.0;
        let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
        let c01 = m[1][2] * m[2][0] - m[1][0] * m[2][2];
        let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
        let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
        if det.abs() < 1e-8 {
            return None;
        }
        let inv_det = 1.0 / det;
        let i00 = c00 * inv_det;
        let i01 = (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv_det;
        let i02 = (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv_det;
        let i10 = c01 * inv_det;
        let i11 = (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv_det;
        let i12 = (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv_det;
        let i20 = c02 * inv_det;
        let i21 = (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv_det;
        let i22 = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv_det;
        let tx = -(i00 * m[0][3] + i01 * m[1][3] + i02 * m[2][3]);
        let ty = -(i10 * m[0][3] + i11 * m[1][3] + i12 * m[2][3]);
        let tz = -(i20 * m[0][3] + i21 * m[1][3] + i22 * m[2][3]);
        Some(Self([
            [i00, i01, i02, tx],
            [i10, i11, i12, ty],
            [i20, i21, i22, tz],
            [0.0, 0.0, 0.0, 1.0],
        ]))
    }
}

/// Active 3D projection context for a `LAYR` with `is_3d() == true`.
#[derive(Debug, Clone, Copy)]
struct Camera3D {
    view_proj: Mat4,
    /// Inverse of the camera view's 3x3 rotation (`scene + 0x88` in `chusanApp.exe`), used for
    /// 3D billboard casts (`NODE` flag `0x10000`).
    inv_view_rot: Mat4,
    viewport: [f32; 4],
    /// Additional 2D screen offset/scale when a 3D layer is embedded inside a 2D `CRFD` parent.
    offset_px: [f32; 2],
    scale_2d: [f32; 2],
}

impl Camera3D {
    fn from_srd(cam: SrdCamera, scene_size: [f32; 2], viewport: [f32; 4]) -> Self {
        let aspect = (scene_size[0] / scene_size[1].max(1.0)).max(0.1);
        let f = 1.0 / (cam.fov_deg.clamp(5.0, 140.0).to_radians() * 0.5).tan();
        let near = cam.near.max(0.1);
        let far = cam.far.max(near + 10.0);
        let proj = Mat4([
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ]);
        let fwd_raw = [
            cam.target[0] - cam.eye[0],
            cam.target[1] - cam.eye[1],
            cam.target[2] - cam.eye[2],
        ];
        let fwd_len = (fwd_raw[0] * fwd_raw[0] + fwd_raw[1] * fwd_raw[1] + fwd_raw[2] * fwd_raw[2]).sqrt().max(1e-6);
        let fwd = [fwd_raw[0] / fwd_len, fwd_raw[1] / fwd_len, fwd_raw[2] / fwd_len];
        let up = [0.0f32, 1.0, 0.0];
        let rx_raw = [
            fwd[1] * up[2] - fwd[2] * up[1],
            fwd[2] * up[0] - fwd[0] * up[2],
            fwd[0] * up[1] - fwd[1] * up[0],
        ];
        let r_len = (rx_raw[0] * rx_raw[0] + rx_raw[1] * rx_raw[1] + rx_raw[2] * rx_raw[2]).sqrt();
        let right = if r_len < 1e-6 {
            [1.0, 0.0, 0.0]
        } else {
            [rx_raw[0] / r_len, rx_raw[1] / r_len, rx_raw[2] / r_len]
        };
        let cam_up = [
            right[1] * fwd[2] - right[2] * fwd[1],
            right[2] * fwd[0] - right[0] * fwd[2],
            right[0] * fwd[1] - right[1] * fwd[0],
        ];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let view = Mat4([
            [right[0], right[1], right[2], -dot(right, cam.eye)],
            [cam_up[0], cam_up[1], cam_up[2], -dot(cam_up, cam.eye)],
            [-fwd[0], -fwd[1], -fwd[2], dot(fwd, cam.eye)],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        let inv_view_rot = Mat4([
            [right[0], cam_up[0], -fwd[0], 0.0],
            [right[1], cam_up[1], -fwd[1], 0.0],
            [right[2], cam_up[2], -fwd[2], 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        Self {
            view_proj: proj.mul(view),
            inv_view_rot,
            viewport,
            offset_px: [0.0, 0.0],
            scale_2d: [1.0, 1.0],
        }
    }

    /// Projects a 3D world point to `(screen_x, screen_y, clip_w)`. Returns `None` if behind camera.
    fn project(&self, world_pt: [f32; 3]) -> Option<[f32; 3]> {
        let clip = self.view_proj.transform_vec4([world_pt[0], world_pt[1], world_pt[2], 1.0]);
        if clip[3] <= 0.1 {
            return None;
        }
        let inv_w = 1.0 / clip[3];
        let ndc_x = clip[0] * inv_w;
        let ndc_y = clip[1] * inv_w;
        let cx = self.viewport[0] + self.viewport[2] * 0.5;
        let cy = self.viewport[1] + self.viewport[3] * 0.5;
        let sx = cx + (ndc_x * 0.5 * self.viewport[2]) * self.scale_2d[0] + self.offset_px[0];
        let sy = cy - (ndc_y * 0.5 * self.viewport[3]) * self.scale_2d[1] + self.offset_px[1];
        Some([sx, sy, clip[3]])
    }
}

/// Active transform state for either a 2D or 3D SurfRide cast hierarchy.
#[derive(Debug, Clone, Copy)]
enum WorldTransform {
    D2 { mat: Mat2D, root_scale: [f32; 2] },
    D3 { mat: Mat4, cam: Camera3D },
}

impl WorldTransform {
    /// Projects a cast-local `(lx, ly)` where `lx` is right and `ly` is down (standard 2D `CIMG`
    /// coordinates `[-px, w-px] x [-py, h-py]`) into `(screen_x, screen_y, clip_w)`.
    /// In 3D (`+Y` up), `ly` is negated (`-ly`) so top-of-cast (`ly = -pivot_y`) maps to `+pivot_y`.
    fn project_local(&self, lx: f32, ly: f32) -> Option<[f32; 3]> {
        match *self {
            Self::D2 { mat, .. } => {
                let p = mat.transform_pt(lx, ly);
                Some([p[0], p[1], 1.0])
            }
            Self::D3 { mat, cam } => {
                let w = mat.transform_vec4([lx, -ly, 0.0, 1.0]);
                cam.project([w[0], w[1], w[2]])
            }
        }
    }

    fn is_3d(&self) -> bool {
        matches!(self, Self::D3 { .. })
    }
}

/// Screen-space stencil mask region collected from one or more SurfRide mask layers.
#[derive(Debug, Clone, Default)]
pub struct MaskRegion {
    /// Whether a mask layer with geometric casts is active. When `true` and `quads` is empty,
    /// everything is clipped out.
    pub active: bool,
    /// Convex screen-space clip quads (normalized to clockwise winding in Y-down screen space).
    pub quads: Vec<[[f32; 2]; 4]>,
}

impl MaskRegion {
    fn normalize_quad(mut q: [[f32; 2]; 4]) -> Option<[[f32; 2]; 4]> {
        let mut area2 = 0.0f32;
        for i in 0..4 {
            let a = q[i];
            let b = q[(i + 1) & 3];
            area2 += a[0] * b[1] - b[0] * a[1];
        }
        if area2.abs() < 0.25 {
            return None;
        }
        if area2 < 0.0 {
            q.reverse();
        }
        Some(q)
    }
}

#[derive(Debug, Clone, Copy)]
struct ClipPolyVert {
    pos: [f32; 2],
    uv: [f32; 2],
    uv1: [f32; 2],
    color: [f32; 4],
}

/// Sutherland-Hodgman clips a 2D polygon against a clockwise convex clip quad in Y-down screen space.
fn clip_poly_against_quad(subject: &[ClipPolyVert], clip: &[[f32; 2]; 4]) -> Vec<ClipPolyVert> {
    let mut input = subject.to_vec();
    let mut output = Vec::with_capacity(8);
    for e in 0..4 {
        let a = clip[e];
        let b = clip[(e + 1) & 3];
        let ex = b[0] - a[0];
        let ey = b[1] - a[1];
        // In clockwise Y-down screen space, interior points satisfy `cross(edge, p - a) >= 0`.
        let inside = |p: [f32; 2]| -> f32 { ex * (p[1] - a[1]) - ey * (p[0] - a[0]) };

        output.clear();
        if input.is_empty() {
            break;
        }
        let mut s = *input.last().unwrap();
        let mut ds = inside(s.pos);
        for &p in &input {
            let dp = inside(p.pos);
            let s_in = ds >= -1e-4;
            let p_in = dp >= -1e-4;
            if p_in {
                if !s_in {
                    let denom = ds - dp;
                    let t = if denom.abs() > 1e-6 { (ds / denom).clamp(0.0, 1.0) } else { 0.0 };
                    output.push(lerp_clip_vert(s, p, t));
                }
                output.push(p);
            } else if s_in {
                let denom = ds - dp;
                let t = if denom.abs() > 1e-6 { (ds / denom).clamp(0.0, 1.0) } else { 0.0 };
                output.push(lerp_clip_vert(s, p, t));
            }
            s = p;
            ds = dp;
        }
        std::mem::swap(&mut input, &mut output);
    }
    input
}

#[inline]
fn lerp_clip_vert(a: ClipPolyVert, b: ClipPolyVert, t: f32) -> ClipPolyVert {
    let s = 1.0 - t;
    ClipPolyVert {
        pos: [a.pos[0] * s + b.pos[0] * t, a.pos[1] * s + b.pos[1] * t],
        uv: [a.uv[0] * s + b.uv[0] * t, a.uv[1] * s + b.uv[1] * t],
        uv1: [a.uv1[0] * s + b.uv1[0] * t, a.uv1[1] * s + b.uv1[1] * t],
        color: std::array::from_fn(|i| a.color[i] * s + b.color[i] * t),
    }
}

/// Emits a textured quad onto `fb`, respecting both 3D perspective projection and optional stencil masks.
#[expect(clippy::too_many_arguments, reason = "quad submission with optional mask and 3D w")]
fn emit_textured_quad(
    fb: &mut Framebuffer,
    pts3: [[f32; 3]; 4],
    is_3d: bool,
    tex: &GpuTexture,
    src: (f32, f32, f32, f32),
    colors: [[f32; 4]; 4],
    blend: BlendMode,
    flip_x: bool,
    flip_y: bool,
    mask: &MaskRegion,
) {
    if mask.active {
        if mask.quads.is_empty() {
            return;
        }
        let (sx, sy, sw, sh) = src;
        if sw <= 0.0 || sh <= 0.0 {
            return;
        }
        let tw = tex.width as f32;
        let th = tex.height as f32;
        let (u0, u1) = if flip_x { ((sx + sw) / tw, sx / tw) } else { (sx / tw, (sx + sw) / tw) };
        let (v0, v1) = if flip_y { ((sy + sh) / th, sy / th) } else { (sy / th, (sy + sh) / th) };
        let uvs = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        let subj: [ClipPolyVert; 4] = std::array::from_fn(|i| ClipPolyVert {
            pos: [pts3[i][0], pts3[i][1]],
            uv: uvs[i],
            uv1: [0.0, 0.0],
            color: colors[i],
        });
        for mq in &mask.quads {
            let clipped = clip_poly_against_quad(&subj, mq);
            if clipped.len() >= 3 {
                let verts: Vec<([f32; 2], [f32; 2], [f32; 4])> =
                    clipped.into_iter().map(|v| (v.pos, v.uv, v.color)).collect();
                fb.blit_2d_poly_clamped(&verts, tex, src, blend);
            }
        }
        return;
    }

    if is_3d {
        fb.blit_2d_quad_projected(pts3, tex, src, colors, blend, flip_x, flip_y);
    } else {
        let pts2 = std::array::from_fn(|i| [pts3[i][0], pts3[i][1]]);
        fb.blit_2d_quad_clamped_flipped(pts2, tex, src, colors, blend, flip_x, flip_y);
    }
}

/// Emits a GPU dual-textured (`crop0` + `crop1`) masked quad directly without CPU texture baking.
#[expect(clippy::too_many_arguments, reason = "dual-textured quad submission")]
fn emit_dual_textured_quad(
    fb: &mut Framebuffer,
    pts3: [[f32; 3]; 4],
    is_3d: bool,
    tex0: &GpuTexture,
    c0: [f32; 4],
    tex1: &GpuTexture,
    c1: [f32; 4],
    fill_x: f32,
    colors: [[f32; 4]; 4],
    blend: BlendMode,
    shade: gpui::MeshShade,
    flip_x: bool,
    flip_y: bool,
    mask: &MaskRegion,
) {
    let crop_uvs = |tex: &GpuTexture, rect: [f32; 4]| -> Option<[[f32; 2]; 4]> {
        let tw = tex.width.max(1) as f32;
        let th = tex.height.max(1) as f32;
        let sx = rect[0].clamp(0.0, tw);
        let sy = rect[1].clamp(0.0, th);
        let sw = (rect[2] - rect[0]).max(0.0) * fill_x;
        let sh = (rect[3] - rect[1]).max(0.0);
        if sw <= 0.0 || sh <= 0.0 {
            return None;
        }
        // Inset by 0.5 texels inside the crop bounds so bilinear sampling never bleeds across
        // neighboring atlas tiles (matches `sample_crop_bilinear` clamping).
        let (x_lo, x_hi) = if sw > 1.0 {
            ((sx + 0.5) / tw, (sx + sw - 0.5) / tw)
        } else {
            let c = (sx + sw * 0.5) / tw;
            (c, c)
        };
        let (y_lo, y_hi) = if sh > 1.0 {
            ((sy + 0.5) / th, (sy + sh - 0.5) / th)
        } else {
            let c = (sy + sh * 0.5) / th;
            (c, c)
        };
        let (u0, u1) = if flip_x { (x_hi, x_lo) } else { (x_lo, x_hi) };
        let (v0, v1) = if flip_y { (y_hi, y_lo) } else { (y_lo, y_hi) };
        Some([[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
    };
    let (Some(uv0), Some(uv1)) = (crop_uvs(tex0, c0), crop_uvs(tex1, c1)) else {
        return;
    };
    if mask.active {
        if mask.quads.is_empty() {
            return;
        }
        let subj: [ClipPolyVert; 4] = std::array::from_fn(|i| ClipPolyVert {
            pos: [pts3[i][0], pts3[i][1]],
            uv: uv0[i],
            uv1: uv1[i],
            color: colors[i],
        });
        for mq in &mask.quads {
            let clipped = clip_poly_against_quad(&subj, mq);
            if clipped.len() >= 3 {
                let verts: Vec<crate::raster::DualMaskedVertex> =
                    clipped.into_iter().map(|v| (v.pos, v.uv, v.uv1, v.color)).collect();
                fb.blit_2d_poly_dual_masked(&verts, tex0, tex1, blend, shade);
            }
        }
        return;
    }
    fb.blit_2d_quad_dual_masked(pts3, is_3d, tex0, uv0, tex1, uv1, colors, blend, shade);
}

/// Emits a solid quad onto `fb`, respecting optional stencil masks.
fn emit_solid_quad(
    fb: &mut Framebuffer,
    pts3: [[f32; 3]; 4],
    colors: [[f32; 4]; 4],
    blend: BlendMode,
    mask: &MaskRegion,
) {
    if mask.active {
        if mask.quads.is_empty() {
            return;
        }
        let subj: [ClipPolyVert; 4] = std::array::from_fn(|i| ClipPolyVert {
            pos: [pts3[i][0], pts3[i][1]],
            uv: [0.0, 0.0],
            uv1: [0.0, 0.0],
            color: colors[i],
        });
        for mq in &mask.quads {
            let clipped = clip_poly_against_quad(&subj, mq);
            if clipped.len() >= 3 {
                let verts: Vec<([f32; 2], [f32; 4])> = clipped.into_iter().map(|v| (v.pos, v.color)).collect();
                fb.draw_2d_solid_poly(&verts, blend);
            }
        }
        return;
    }

    let pts2 = std::array::from_fn(|i| [pts3[i][0], pts3[i][1]]);
    fb.draw_2d_solid_quad(pts2, colors, blend);
}

/// Resolves effective `(BlendMode, color_mul_rgba)` from base SurfRide blend + `ExtParamData`
/// (`blendMode` codes `0..=27`). Returns `None` when the cast is a screen-space refraction /
/// distortion shader pass (`blendMode#27` -> `SSF_RefractionMap` in `chusanApp.exe:0x6d1a90`)
/// that must not be approximated as an opaque/additive white sprite.
fn resolve_blend_and_ext(
    base: SrdBlendMode,
    ext: Option<SrdExtParam>,
    cast_name: &str,
) -> Option<(BlendMode, [f32; 4])> {
    let base_bm = match base {
        SrdBlendMode::Alpha => BlendMode::Alpha,
        SrdBlendMode::Additive => BlendMode::Additive,
        SrdBlendMode::Subtract => BlendMode::Subtract,
        SrdBlendMode::Multiply => BlendMode::Multiply,
    };
    let ext_bm = ext.map_or(0, |e| e.blend_mode);
    match ext_bm {
        0 | 3 => {
            // Fallback name check for legacy casts that omit `ExtParamData`.
            if cast_name.starts_with("EXT_distortion")
                || cast_name.starts_with("EXP_distortion")
                || cast_name.starts_with("distortion_")
                || cast_name.starts_with("RefractionEff")
            {
                None
            } else if cast_name.starts_with("EXT_blur") {
                Some((BlendMode::Additive, [1.0, 1.0, 1.0, 0.20]))
            } else {
                Some((base_bm, [1.0; 4]))
            }
        }
        // Lighten / Cloud rays
        8 => Some((BlendMode::Additive, [1.0, 1.0, 1.0, 0.72])),
        // Screen (`EXP_screen`)
        9 => Some((BlendMode::Additive, [1.0, 1.0, 1.0, 0.85])),
        // Overlay (`EXT_OverRay`)
        10 => Some((BlendMode::Additive, [1.0, 1.0, 1.0, 0.55])),
        // Backdrop dim / frosted veil (`C_device_hide`, `C_base`, `C_cover`)
        20 | 21 => Some((BlendMode::Alpha, [0.85, 0.85, 0.90, 0.65])),
        // Gaussian / bokeh blur (`EXT_blur_small`, `C_boke`)
        24 | 25 => Some((BlendMode::Additive, [1.0, 1.0, 1.0, 0.22])),
        // Screen refraction / shockwave distortion (`EXT_distortion*`, `C_Refraction_SSS`).
        // The arcade client renders these with `SSF_RefractionMap` (normal-map UV warp of the
        // scene behind), never as white additive rings.
        27 => None,
        _ => Some((base_bm, [1.0; 4])),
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
    /// Continuous UV crop-rect interpolation `(idx0, idx1, t)` for tracks with `(flags & 3) == 3`
    /// (`chusanApp.exe:0xae3680` -> `0x12d84b0`).
    crop_lerp0: Option<(i32, i32, f32)>,
    crop_lerp1: Option<(i32, i32, f32)>,
    ref_frame: Option<f32>,
    vertex_colors: Option<[[f32; 4]; 4]>,
}

/// Resolves an animation name + frame, following `AnimParamData::next_anim` chains if `frame`
/// exceeds the initial animation's duration.
#[must_use]
pub fn resolve_chained_anim<'a>(
    layer: &'a SrdLayer,
    anim_name: Option<&str>,
    frame: f32,
) -> (Option<&'a SrdAnimation>, f32) {
    let Some(mut cur_anim) = anim_name
        .and_then(|n| layer.anim_index_by_name.get(n).copied())
        .and_then(|i| layer.animations.get(i))
    else {
        return (None, frame);
    };
    let mut cur_frame = frame;
    for _ in 0..4 {
        let max_f = cur_anim.max_frame();
        let Some(next_name) = cur_anim.next_anim.as_deref() else { break };
        if max_f <= 0.0 || cur_frame <= max_f {
            break;
        }
        let Some(next_anim) = layer
            .anim_index_by_name
            .get(next_name)
            .copied()
            .and_then(|i| layer.animations.get(i))
        else {
            break;
        };
        cur_frame -= max_f;
        cur_anim = next_anim;
    }
    (Some(cur_anim), cur_frame)
}

/// Evaluates a single [`SrdTrack`] at `frame`.
#[must_use]
pub fn eval_track(track: &SrdTrack, frame: f32) -> Option<SrdKeyValue> {
    if track.keys.is_empty() {
        return None;
    }
    let start_f = track.start_frame as f32;
    let span = if track.end_frame != i32::MAX && track.end_frame > track.start_frame {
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

#[derive(Debug, Clone, Copy)]
enum CropEval {
    Discrete(i32),
    Lerp(i32, i32, f32),
}

/// Evaluates a SurfRide `CropIdx0` / `CropIdx1` track matching `chusanApp.exe:0xae3680 -> 0x12d84b0`.
/// When `(track.flags & 3) == 3` and the active keyframe uses non-constant interpolation, returns
/// continuous `(idx0, idx1, t)` so the renderer linearly interpolates the 4 UV crop bounds.
fn eval_crop_track(track: &SrdTrack, frame: f32) -> Option<CropEval> {
    if track.keys.is_empty() {
        return None;
    }
    if (track.flags & 0x03) != 0x03 {
        return match eval_track(track, frame)? {
            SrdKeyValue::Int(v) => Some(CropEval::Discrete(v)),
            SrdKeyValue::Float(v) => Some(CropEval::Discrete(v.round() as i32)),
            SrdKeyValue::Color(_) => None,
        };
    }
    let key_idx = |v: SrdKeyValue| -> Option<i32> {
        match v {
            SrdKeyValue::Int(i) => Some(i),
            SrdKeyValue::Float(f) => Some(f.round() as i32),
            SrdKeyValue::Color(_) => None,
        }
    };
    let start_f = track.start_frame as f32;
    let span = if track.end_frame != i32::MAX && track.end_frame > track.start_frame {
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
        return key_idx(track.keys[0].value).map(CropEval::Discrete);
    }
    let last = track.keys.last()?;
    if frame >= last.frame {
        return key_idx(last.value).map(CropEval::Discrete);
    }
    let idx = track.keys.partition_point(|k| k.frame <= frame).saturating_sub(1);
    let k0 = &track.keys[idx];
    let k1 = &track.keys[idx + 1];
    let i0 = key_idx(k0.value)?;
    if k0.interp == SrdInterp::Constant {
        return Some(CropEval::Discrete(i0));
    }
    let i1 = key_idx(k1.value)?;
    let dt = (k1.frame - k0.frame).max(1e-6);
    let t = ((frame - k0.frame) / dt).clamp(0.0, 1.0);
    if i0 == i1 || t <= 1e-4 {
        Some(CropEval::Discrete(i0))
    } else if t >= 1.0 - 1e-4 {
        Some(CropEval::Discrete(i1))
    } else {
        Some(CropEval::Lerp(i0, i1, t))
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

fn find_scene_for_layer<'a>(project: &'a SrdProject, layer: &SrdLayer) -> Option<(&'a SrdScene, usize)> {
    for sc in &project.scenes {
        for (i, ly) in sc.layers.iter().enumerate() {
            if std::ptr::eq(ly, layer) {
                return Some((sc, i));
            }
        }
    }
    None
}

/// Evaluates a SurfRide stencil mask layer (`is_mask() == true`) into screen-space convex clip quads.
fn collect_mask_layer_quads(
    layer: &SrdLayer,
    anim: Option<&SrdAnimation>,
    frame: f32,
    root_xform: WorldTransform,
    overrides: &SurfRideOverrides<'_>,
    scope: Option<&str>,
) -> MaskRegion {
    let has_geom = layer
        .casts
        .iter()
        .any(|c| matches!(c.data, SrdCastData::Image(_) | SrdCastData::Slice(_)));
    if !has_geom {
        return MaskRegion::default();
    }
    let anims: Vec<(&SrdAnimation, f32)> = anim.into_iter().map(|a| (a, frame)).collect();
    let evals = build_evals(layer, &anims, scope, overrides);
    let mut region = MaskRegion { active: true, quads: Vec::new() };
    let mut cur = 0i32;
    let mut guard = 0usize;
    while cur >= 0 && (cur as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let idx = cur as usize;
        walk_mask_cast(layer, &evals, idx, root_xform, true, None, &mut region);
        cur = layer.casts[idx].next_sibling;
    }
    region
}

fn walk_mask_cast(
    layer: &SrdLayer,
    evals: &[EvalCast],
    idx: usize,
    parent_xform: WorldTransform,
    parent_visible: bool,
    parent_slice: Option<(&SrdSliceData, &EvalCast)>,
    out: &mut MaskRegion,
) {
    let cast = &layer.casts[idx];
    let ev = &evals[idx];
    let world_visible = if cast.inherits_display() {
        parent_visible && ev.visible
    } else {
        ev.visible
    };
    let slice_off = parent_slice
        .and_then(|(sl, pev)| slice_cell_center(sl, pev, cast.attach_slice_idx, parent_xform.is_3d()))
        .unwrap_or([0.0, 0.0]);
    let world_xform = compose_world_transform(parent_xform, cast, ev, slice_off);

    if world_visible {
        let dims = match &cast.data {
            SrdCastData::Image(img) => Some((
                ev.width_override.unwrap_or(img.width),
                ev.height_override.unwrap_or(img.height),
                img.pivot,
                img.width,
                img.height,
            )),
            SrdCastData::Slice(sl) => Some((
                ev.width_override.unwrap_or(sl.width),
                ev.height_override.unwrap_or(sl.height),
                sl.pivot,
                sl.width,
                sl.height,
            )),
            _ => None,
        };
        if let Some((w, h, pivot, orig_w, orig_h)) = dims
            && w > 0.0
            && h > 0.0
        {
            let px = if orig_w > 0.0 { pivot[0] * (w / orig_w) } else { pivot[0] };
            let py = if orig_h > 0.0 { pivot[1] * (h / orig_h) } else { pivot[1] };
            let x0 = -px;
            let y0 = -py;
            if let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
                world_xform.project_local(x0, y0),
                world_xform.project_local(x0 + w, y0),
                world_xform.project_local(x0 + w, y0 + h),
                world_xform.project_local(x0, y0 + h),
            ) && let Some(q) = MaskRegion::normalize_quad([
                [p0[0], p0[1]],
                [p1[0], p1[1]],
                [p2[0], p2[1]],
                [p3[0], p3[1]],
            ]) {
                out.quads.push(q);
            }
        }
    }

    let next_slice = match &cast.data {
        SrdCastData::Slice(sl) => Some((sl, ev)),
        _ => None,
    };
    let mut child = cast.first_child;
    let mut guard = 0usize;
    while child >= 0 && (child as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let cidx = child as usize;
        walk_mask_cast(layer, evals, cidx, world_xform, world_visible, next_slice, out);
        child = layer.casts[cidx].next_sibling;
    }
}

fn root_transform_for_layer(
    layer: &SrdLayer,
    camera: SrdCamera,
    scene_size: [f32; 2],
    viewport: [f32; 4],
) -> WorldTransform {
    if layer.is_3d() {
        WorldTransform::D3 {
            mat: Mat4::identity(),
            cam: Camera3D::from_srd(camera, scene_size, viewport),
        }
    } else {
        let scale_x = viewport[2] / scene_size[0].max(1.0);
        let scale_y = viewport[3] / scene_size[1].max(1.0);
        WorldTransform::D2 {
            mat: Mat2D {
                a: scale_x,
                b: 0.0,
                c: 0.0,
                d: scale_y,
                tx: viewport[0],
                ty: viewport[1],
            },
            root_scale: [scale_x, scale_y],
        }
    }
}

fn compose_world_transform(
    parent: WorldTransform,
    cast: &SrdCast,
    ev: &EvalCast,
    slice_offset: [f32; 2],
) -> WorldTransform {
    let pos = [ev.pos[0] + slice_offset[0], ev.pos[1] + slice_offset[1], ev.pos[2]];
    let rot_mode = cast.rot_inherit_mode();
    match parent {
        WorldTransform::D2 { mat: pm, root_scale } => {
            let local = Mat2D::from_trs(pos[0], pos[1], -ev.rot[2], ev.scale[0], ev.scale[1]);
            let mut world = pm.mul(local);
            if rot_mode != 0 {
                // `chusanApp.exe` `SrLayer::CombineMatrix:0xacf4cc..0xacf5d8`:
                // Cancel parent rotation/scale while preserving child's world translation `(tx, ty)`.
                // In virtual space `inv(P_scene) * (P_scene * L) = L`; re-apply viewport `root_scale`
                // and optionally parent column scale lengths when bit 24 (`0x1000000`) is set.
                let (saved_tx, saved_ty) = (world.tx, world.ty);
                let (mut sx, mut sy) = (root_scale[0], root_scale[1]);
                if cast.preserve_parent_scale() {
                    let rx = root_scale[0].max(1e-6);
                    let ry = root_scale[1].max(1e-6);
                    let psx = (pm.a / rx).hypot(pm.b / ry);
                    let psy = (pm.c / rx).hypot(pm.d / ry);
                    sx *= psx;
                    sy *= psy;
                }
                world = Mat2D {
                    a: sx * local.a,
                    b: sy * local.b,
                    c: sx * local.c,
                    d: sy * local.d,
                    tx: saved_tx,
                    ty: saved_ty,
                };
            }
            WorldTransform::D2 { mat: world, root_scale }
        }
        WorldTransform::D3 { mat: pm, cam } => {
            let local = Mat4::from_trs(pos, ev.rot, ev.scale);
            let mut world = pm.mul(local);
            if rot_mode != 0 {
                // `chusanApp.exe` `SrLayer::CombineMatrix:0xacf5da..0xacf664`:
                let (tx, ty, tz) = (world.0[0][3], world.0[1][3], world.0[2][3]);
                match rot_mode {
                    2 => {
                        if let Some(inv_p) = pm.inverse_affine() {
                            world = world.mul(inv_p);
                        }
                    }
                    3..=5 => {}
                    _ => {
                        // Mode 1 (and default 6/7): camera-facing 3D billboard (`0x90701`).
                        // `inv(P) * (P * L) = L`, then `inv_view_rot * L`.
                        world = cam.inv_view_rot.mul(local);
                    }
                }
                world.0[0][3] = tx;
                world.0[1][3] = ty;
                world.0[2][3] = tz;
            }
            WorldTransform::D3 { mat: world, cam }
        }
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
    render_layer_with_overlay(
        fb,
        project,
        scene_size,
        layer,
        anim_name,
        frame,
        None,
        viewport,
        resolver,
        overrides,
        text_slots,
    );
}

/// Like [`render_layer`], with an optional secondary overlay animation layered onto the same cast
/// hierarchy (e.g. `L_Playing_player` combining `A_level_disp` with `A_rating_color_ef_loop`).
#[expect(clippy::too_many_arguments, reason = "SurfRide render context with overlay animation")]
pub fn render_layer_with_overlay(
    fb: &mut Framebuffer,
    project: &SrdProject,
    scene_size: [f32; 2],
    layer: &SrdLayer,
    anim_name: Option<&str>,
    frame: f32,
    overlay_anim: Option<(&str, f32)>,
    viewport: [f32; 4],
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    let mut stack: Vec<(&str, f32)> = Vec::with_capacity(2);
    if let Some(an) = anim_name {
        stack.push((an, frame));
    }
    if let Some((oname, oframe)) = overlay_anim {
        stack.push((oname, oframe));
    }
    render_layer_stacked(fb, project, scene_size, layer, &stack, viewport, resolver, overrides, text_slots);
}

/// Renders one SurfRide layer evaluating an ordered stack of concurrent animations
/// (`chusanApp.exe:0xbb9910`), where later animations override tracks touched by earlier ones.
#[expect(clippy::too_many_arguments, reason = "SurfRide render context with stacked animations")]
pub fn render_layer_stacked(
    fb: &mut Framebuffer,
    project: &SrdProject,
    scene_size: [f32; 2],
    layer: &SrdLayer,
    anims: &[(&str, f32)],
    viewport: [f32; 4],
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    let mut resolved: Vec<(&SrdAnimation, f32)> = Vec::with_capacity(anims.len());
    for &(aname, aframe) in anims {
        let (a, f) = resolve_chained_anim(layer, Some(aname), aframe);
        if let Some(anim) = a {
            resolved.push((anim, f));
        }
    }

    let scene_info = find_scene_for_layer(project, layer);
    let cam = scene_info.map_or_else(SrdCamera::default, |(sc, _)| sc.active_camera());
    let root_xform = root_transform_for_layer(layer, cam, scene_size, viewport);

    // Automatically evaluate any scene stencil mask layers (`LAYR` tag 35 bitset) targeting this layer.
    let primary_req = anims.first().copied();
    let mut mask = MaskRegion::default();
    if !overrides.disable_masks
        && let Some((scene, layer_idx)) = scene_info
    {
        for mask_idx in scene.mask_layers_for(layer_idx) {
            let mlayer = &scene.layers[mask_idx];
            let (manim, mframe) = primary_req
                .and_then(|(n, fr)| {
                    let (a, f) = resolve_chained_anim(mlayer, Some(n), fr);
                    a.map(|anim| (Some(anim), f))
                })
                .unwrap_or_else(|| (mlayer.animations.first(), 0.0));
            let m_root = root_transform_for_layer(mlayer, cam, scene_size, viewport);
            let sub = collect_mask_layer_quads(mlayer, manim, mframe, m_root, overrides, None);
            if sub.active {
                mask.active = true;
                mask.quads.extend(sub.quads);
            }
        }
    }

    render_layer_inner(
        fb,
        project,
        scene_size,
        viewport,
        layer,
        &resolved,
        root_xform,
        [1.0; 4],
        [0.0; 4],
        true,
        &mask,
        None,
        resolver,
        overrides,
        text_slots,
        0,
    );
}

fn apply_anim_tracks(layer: &SrdLayer, evals: &mut [EvalCast], anim: &SrdAnimation, frame: f32) {
    // SurfRide TRK vertex color tracks (13..=16) are `[TL, TR, BL, BR]`,
    // while static CIMG/CSLI/CNUM `vertex_colors` are stored in `[TL, BL, TR, BR]` order.
    const TRK_VC_TO_CIMG: [usize; 4] = [0, 2, 1, 3];
    for mot in &anim.motions {
        let Ok(ci) = usize::try_from(mot.cast_idx) else { continue };
        let Some(ev) = evals.get_mut(ci) else { continue };
        let static_vcols = match &layer.casts[ci].data {
            SrdCastData::Image(img) => img.vertex_colors,
            SrdCastData::Slice(sl) => sl.vertex_colors,
            SrdCastData::Number(num) => num.vertex_colors,
            _ => [[1.0; 4]; 4],
        };
        let mut alpha_override: Option<f32> = None;
        let mut illum_alpha_override: Option<f32> = None;
        for trk in &mot.tracks {
            if matches!(trk.kind, SrdTrackKind::CropIdx0 | SrdTrackKind::CropIdx1) {
                let Some(ce) = eval_crop_track(trk, frame) else { continue };
                match (trk.kind, ce) {
                    (SrdTrackKind::CropIdx0, CropEval::Discrete(v)) => {
                        ev.crop_idx0 = Some(v);
                        ev.crop_lerp0 = None;
                    }
                    (SrdTrackKind::CropIdx0, CropEval::Lerp(i0, i1, t)) => {
                        ev.crop_idx0 = Some(i0);
                        ev.crop_lerp0 = Some((i0, i1, t));
                    }
                    (SrdTrackKind::CropIdx1, CropEval::Discrete(v)) => {
                        ev.crop_idx1 = Some(v);
                        ev.crop_lerp1 = None;
                    }
                    (SrdTrackKind::CropIdx1, CropEval::Lerp(i0, i1, t)) => {
                        ev.crop_idx1 = Some(i0);
                        ev.crop_lerp1 = Some((i0, i1, t));
                    }
                    _ => {}
                }
                continue;
            }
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
                (SrdTrackKind::Alpha, SrdKeyValue::Float(v)) => alpha_override = Some(v.clamp(0.0, 1.0)),
                (SrdTrackKind::IllumAlpha, SrdKeyValue::Float(v)) => illum_alpha_override = Some(v.clamp(0.0, 1.0)),
                (SrdTrackKind::RefFrame, SrdKeyValue::Float(v)) => ev.ref_frame = Some(v),
                (SrdTrackKind::RefFrame, SrdKeyValue::Int(v)) => ev.ref_frame = Some(v as f32),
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

fn build_evals(
    layer: &SrdLayer,
    anims: &[(&SrdAnimation, f32)],
    scope: Option<&str>,
    overrides: &SurfRideOverrides<'_>,
) -> Vec<EvalCast> {
    let mut evals: Vec<EvalCast> = layer
        .casts
        .iter()
        .map(|c| EvalCast {
            pos: c.transform.pos,
            rot: c.transform.rot,
            scale: c.transform.scale,
            visible: c.transform.visible,
            color: c.transform.color,
            illum_color: c.transform.illum,
            width_override: None,
            height_override: None,
            crop_idx0: None,
            crop_idx1: None,
            crop_lerp0: None,
            crop_lerp1: None,
            ref_frame: None,
            vertex_colors: None,
        })
        .collect();

    for &(anim, frame) in anims {
        apply_anim_tracks(layer, &mut evals, anim, frame);
    }

    for (ci, cast) in layer.casts.iter().enumerate() {
        let ev = &mut evals[ci];
        if let Some(sc) = scope {
            if let Some(&v) = get_scoped(&overrides.scoped_visible, sc, &cast.name) {
                ev.visible = v;
            }
            if let Some(&c) = get_scoped(&overrides.scoped_crop_idx0, sc, &cast.name) {
                ev.crop_idx0 = Some(c);
                ev.crop_lerp0 = None;
            }
            if let Some(&col) = get_scoped(&overrides.scoped_color, sc, &cast.name) {
                ev.color = col;
            }
        }
        if let Some(&v) = overrides.visible.get(&cast.name) {
            ev.visible = v;
        }
        if let Some(&c) = overrides.crop_idx0.get(&cast.name) {
            ev.crop_idx0 = Some(c);
            ev.crop_lerp0 = None;
        }
        if let Some(&c) = overrides.crop_idx1.get(&cast.name) {
            ev.crop_idx1 = Some(c);
            ev.crop_lerp1 = None;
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

    evals
}

#[expect(clippy::too_many_arguments, reason = "recursive SurfRide layer render state")]
fn render_layer_inner(
    fb: &mut Framebuffer,
    project: &SrdProject,
    scene_size: [f32; 2],
    viewport: [f32; 4],
    layer: &SrdLayer,
    anims: &[(&SrdAnimation, f32)],
    parent_xform: WorldTransform,
    parent_color: [f32; 4],
    parent_illum: [f32; 4],
    parent_visible: bool,
    mask: &MaskRegion,
    scope: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
    depth: u8,
) {
    if depth > 6 || layer.is_mask() || layer.casts.is_empty() {
        return;
    }

    let evals = build_evals(layer, anims, scope, overrides);
    let mut sibling_mask = mask.clone();

    let mut cur = 0i32;
    let mut guard = 0usize;
    while cur >= 0 && (cur as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let idx = cur as usize;
        walk_cast(
            fb,
            project,
            scene_size,
            viewport,
            layer,
            &evals,
            idx,
            parent_xform,
            parent_color,
            parent_illum,
            parent_visible,
            None,
            None,
            None,
            None,
            None,
            &mut sibling_mask,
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
    scene_size: [f32; 2],
    viewport: [f32; 4],
    layer: &SrdLayer,
    evals: &[EvalCast],
    idx: usize,
    parent_xform: WorldTransform,
    parent_color: [f32; 4],
    parent_illum: [f32; 4],
    parent_visible: bool,
    parent_crop0: Option<i32>,
    parent_crop_lerp0: Option<(i32, i32, f32)>,
    parent_crop1: Option<i32>,
    parent_crop_lerp1: Option<(i32, i32, f32)>,
    parent_slice: Option<(&SrdSliceData, &EvalCast)>,
    sibling_mask: &mut MaskRegion,
    scope: Option<&str>,
    parent_name: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
    depth: u8,
) {
    let cast = &layer.casts[idx];
    let ev = &evals[idx];

    let world_visible = if cast.inherits_display() {
        parent_visible && ev.visible
    } else {
        ev.visible
    };

    let world_color = if cast.inherits_material_color() {
        std::array::from_fn(|i| (parent_color[i] * ev.color[i]).clamp(0.0, 1.0))
    } else {
        ev.color.map(|c| c.clamp(0.0, 1.0))
    };

    // Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf697 -> 0x602b80`):
    // saturating RGBA addition when `NODE` bit 19 (`0x80000`) is set.
    let world_illum = if cast.inherits_illum_color() {
        std::array::from_fn(|i| (parent_illum[i] + ev.illum_color[i]).clamp(0.0, 1.0))
    } else {
        ev.illum_color.map(|c| c.clamp(0.0, 1.0))
    };

    // Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf6c9` / `0xacf6e1`):
    // `NODE` bit 20 (`0x100000`) inherits parent's crop index 0; bit 21 (`0x200000`) inherits crop index 1.
    let (eff_crop0, eff_crop_lerp0) = if cast.inherits_crop0() && parent_crop0.is_some() {
        (parent_crop0, parent_crop_lerp0)
    } else {
        let own = ev.crop_idx0.or(match &cast.data {
            SrdCastData::Image(img) => Some(img.crop_idx0),
            _ => None,
        });
        (own, ev.crop_lerp0)
    };
    let (eff_crop1, eff_crop_lerp1) = if cast.inherits_crop1() && parent_crop1.is_some() {
        (parent_crop1, parent_crop_lerp1)
    } else {
        let own = ev.crop_idx1.or(match &cast.data {
            SrdCastData::Image(img) => Some(img.crop_idx1),
            _ => None,
        });
        (own, ev.crop_lerp1)
    };

    let slice_off = parent_slice
        .and_then(|(sl, pev)| slice_cell_center(sl, pev, cast.attach_slice_idx, parent_xform.is_3d()))
        .unwrap_or([0.0, 0.0]);
    let world_xform = compose_world_transform(parent_xform, cast, ev, slice_off);

    if world_visible && world_color[3] > 0.001 && cast.is_display_enabled() {
        match &cast.data {
            SrdCastData::Null => {}
            SrdCastData::Image(img) => {
                draw_image_cast(
                    fb,
                    project,
                    cast,
                    ev,
                    eff_crop0,
                    eff_crop_lerp0,
                    eff_crop1,
                    eff_crop_lerp1,
                    img,
                    world_xform,
                    world_color,
                    world_illum,
                    sibling_mask,
                    scope,
                    resolver,
                    overrides,
                    text_slots,
                );
            }
            SrdCastData::Slice(sl) => {
                draw_slice_cast(
                    fb,
                    project,
                    cast,
                    ev,
                    sl,
                    world_xform,
                    world_color,
                    world_illum,
                    sibling_mask,
                    resolver,
                );
            }
            SrdCastData::Number(num) => {
                draw_number_cast(
                    fb,
                    project,
                    cast,
                    ev,
                    num,
                    world_xform,
                    world_color,
                    world_illum,
                    sibling_mask,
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
                    && let Some((sub_scene, sub_layer)) = tp.find_layer(&rf.layer_name)
                {
                    let (sub_anim, sub_frame) = if let Some((an, fr)) = overrides.ref_anims.get(&cast.name) {
                        resolve_chained_anim(sub_layer, Some(an.as_str()), *fr)
                    } else {
                        let base_anim = if rf.anim_name.is_empty() {
                            sub_layer.animations.get(usize::from(rf.anim_index)).map(|a| a.name.as_str())
                        } else {
                            Some(rf.anim_name.as_str())
                        };
                        resolve_chained_anim(sub_layer, base_anim, ev.ref_frame.unwrap_or(rf.frame))
                    };

                    // Sibling mask `CRFD` (e.g. `REF_Avatar_Mask` -> `L_Mask_UpperBody`) updates
                    // `sibling_mask` so subsequent sibling casts under the same parent are clipped.
                    if sub_layer.is_mask() {
                        if !overrides.disable_masks {
                            let sub_mask = collect_mask_layer_quads(
                                sub_layer,
                                sub_anim,
                                sub_frame,
                                world_xform,
                                overrides,
                                Some(cast.name.as_str()),
                            );
                            if sub_mask.active {
                                sibling_mask.active = true;
                                sibling_mask.quads.extend(sub_mask.quads);
                            }
                        }
                    } else {
                        let mut sub_anims: Vec<(&SrdAnimation, f32)> = Vec::with_capacity(4);
                        if let Some(a) = sub_anim {
                            sub_anims.push((a, sub_frame));
                        }
                        if let Some((an, fr)) = overrides.ref_overlay_anims.get(&cast.name) {
                            let (oa, of) = resolve_chained_anim(sub_layer, Some(an.as_str()), *fr);
                            if let Some(a) = oa {
                                sub_anims.push((a, of));
                            }
                        }
                        if let Some(extras) = overrides.ref_extra_anims.get(&cast.name) {
                            for (an, fr) in extras {
                                let (ea, ef) = resolve_chained_anim(sub_layer, Some(an.as_str()), *fr);
                                if let Some(a) = ea {
                                    sub_anims.push((a, ef));
                                }
                            }
                        }
                        let sub_scene_size = [sub_scene.width, sub_scene.height];
                        let sub_xform = match (world_xform, sub_layer.is_3d()) {
                            (WorldTransform::D2 { mat: m2, .. }, true) => {
                                // Transition from 2D parent into a 3D referenced layer.
                                let mut cam = Camera3D::from_srd(sub_scene.active_camera(), sub_scene_size, viewport);
                                let cx = viewport[0] + viewport[2] * 0.5;
                                let cy = viewport[1] + viewport[3] * 0.5;
                                let anchor = m2.transform_pt(0.0, 0.0);
                                let sx = viewport[2] / scene_size[0].max(1.0);
                                let sy = viewport[3] / scene_size[1].max(1.0);
                                cam.offset_px = [anchor[0] - cx, anchor[1] - cy];
                                cam.scale_2d = [(m2.a / sx.max(1e-4)).abs().max(1e-3), (m2.d / sy.max(1e-4)).abs().max(1e-3)];
                                WorldTransform::D3 { mat: Mat4::identity(), cam }
                            }
                            (WorldTransform::D3 { mat, cam }, false) => {
                                // Transition from 3D parent into a 2D referenced layer.
                                let w = mat.transform_vec4([0.0, 0.0, 0.0, 1.0]);
                                let p = cam.project([w[0], w[1], w[2]]).unwrap_or([
                                    viewport[0] + viewport[2] * 0.5,
                                    viewport[1] + viewport[3] * 0.5,
                                    1.0,
                                ]);
                                let sx = viewport[2] / sub_scene_size[0].max(1.0);
                                let sy = viewport[3] / sub_scene_size[1].max(1.0);
                                WorldTransform::D2 {
                                    mat: Mat2D { a: sx, b: 0.0, c: 0.0, d: sy, tx: p[0], ty: p[1] },
                                    root_scale: [sx, sy],
                                }
                            }
                            (x, _) => x,
                        };
                        let compound_scope = parent_name.map(|pn| format!("{pn}/{}", cast.name));
                        let sub_scope = compound_scope.as_deref().unwrap_or(cast.name.as_str());
                        render_layer_inner(
                            fb,
                            tp,
                            sub_scene_size,
                            viewport,
                            sub_layer,
                            &sub_anims,
                            sub_xform,
                            world_color,
                            world_illum,
                            world_visible,
                            sibling_mask,
                            Some(sub_scope),
                            resolver,
                            overrides,
                            text_slots,
                            depth + 1,
                        );
                    }
                }
            }
            SrdCastData::Text(txt) => {
                let text = overrides
                    .texts
                    .get(&cast.name)
                    .cloned()
                    .unwrap_or_else(|| txt.default_text.clone());
                if !text.is_empty()
                    && let Some(p) = world_xform.project_local(0.0, 0.0)
                {
                    let (sx, sy) = match world_xform {
                        WorldTransform::D2 { mat: m, .. } => (m.a.abs(), m.d.abs()),
                        WorldTransform::D3 { .. } => (
                            viewport[2] / scene_size[0].max(1.0),
                            viewport[3] / scene_size[1].max(1.0),
                        ),
                    };
                    let (align, valign) = decode_text_flags(txt.flags);
                    let font_point_size = usize::try_from(txt.font_index)
                        .ok()
                        .and_then(|i| project.fonts.get(i))
                        .and_then(super::model::SrdFont::point_size);
                    text_slots.push(SurfRideTextSlot {
                        cast_name: cast.name.clone(),
                        text,
                        rect: [p[0], p[1], 320.0 * sx, 24.0 * sy],
                        color: world_color,
                        align,
                        valign,
                        font_point_size,
                        font_scale_x: txt.scale[0].max(0.1),
                        font_scale: txt.scale[1].max(0.1),
                        cast_scale: [sx, sy],
                        font_param: cast.font_param,
                        rendered_by_rfo: false,
                    });
                }
            }
        }
    }

    // Recurse into children with a fresh child-scoped mask initialized from the inherited mask.
    let next_slice = match &cast.data {
        SrdCastData::Slice(sl) => Some((sl, ev)),
        _ => None,
    };
    let mut child_mask = sibling_mask.clone();
    let mut child = cast.first_child;
    let mut guard = 0usize;
    while child >= 0 && (child as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let cidx = child as usize;
        walk_cast(
            fb,
            project,
            scene_size,
            viewport,
            layer,
            evals,
            cidx,
            world_xform,
            world_color,
            world_illum,
            world_visible,
            eff_crop0,
            eff_crop_lerp0,
            eff_crop1,
            eff_crop_lerp1,
            next_slice,
            &mut child_mask,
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

#[expect(clippy::too_many_arguments, reason = "SurfRide CIMG draw parameters")]
fn draw_image_cast(
    fb: &mut Framebuffer,
    project: &SrdProject,
    cast: &SrdCast,
    ev: &EvalCast,
    eff_crop0: Option<i32>,
    eff_crop_lerp0: Option<(i32, i32, f32)>,
    eff_crop1: Option<i32>,
    eff_crop_lerp1: Option<(i32, i32, f32)>,
    img: &SrdImageData,
    world_xform: WorldTransform,
    world_color: [f32; 4],
    world_illum: [f32; 4],
    mask: &MaskRegion,
    scope: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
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

    // Text-placeholder `CIMG`: emit a screen-space `SurfRideTextSlot` carrying `FontParamData`.
    if img.is_text_placeholder() {
        let maybe_text = overrides
            .texts
            .get(&cast.name)
            .cloned()
            .or_else(|| img.text.as_ref().map(|t| t.default_text.clone()));
        if let Some(text) = maybe_text
            && !text.is_empty()
            && let (Some(tl), Some(br)) = (
                world_xform.project_local(x0, y0),
                world_xform.project_local(x0 + w, y0 + h),
            )
        {
            let rx0 = tl[0].min(br[0]);
            let ry0 = tl[1].min(br[1]);
            let rw = (br[0] - tl[0]).abs();
            let rh = (br[1] - tl[1]).abs();
            // Decode H/V alignment directly from `TEXT.flags` (tag 120) matching `chusanApp.exe`
            // `SrTextCast` (`0xad7080..0xad7344`), falling back to `CIMG.pivot_type` only when
            // no `TEXT` sub-chunk is attached.
            let (align, valign) = if let Some(t) = img.text.as_ref() {
                decode_text_flags(t.flags)
            } else {
                match img.pivot_type {
                    0 => (TextSlotAlign::Left, TextSlotVAlign::Top),
                    1 => (TextSlotAlign::Center, TextSlotVAlign::Top),
                    2 => (TextSlotAlign::Right, TextSlotVAlign::Top),
                    4 => (TextSlotAlign::Center, TextSlotVAlign::Middle),
                    5 => (TextSlotAlign::Right, TextSlotVAlign::Middle),
                    6 => (TextSlotAlign::Left, TextSlotVAlign::Bottom),
                    7 => (TextSlotAlign::Center, TextSlotVAlign::Bottom),
                    8 => (TextSlotAlign::Right, TextSlotVAlign::Bottom),
                    _ => (TextSlotAlign::Left, TextSlotVAlign::Middle),
                }
            };
            let font_point_size = img
                .text
                .as_ref()
                .and_then(|t| usize::try_from(t.font_index).ok())
                .and_then(|i| project.fonts.get(i))
                .and_then(super::model::SrdFont::point_size);
            let font_scale_x = img.text.as_ref().map_or(1.0, |t| t.scale[0].max(0.1));
            let font_scale = img.text.as_ref().map_or(1.0, |t| t.scale[1].max(0.1));
            let cast_scale = [rw / w.max(1.0), rh / h.max(1.0)];
            text_slots.push(SurfRideTextSlot {
                cast_name: cast.name.clone(),
                text,
                rect: [rx0, ry0, rw, rh],
                color: world_color,
                align,
                valign,
                font_point_size,
                font_scale_x,
                font_scale,
                cast_scale,
                font_param: cast.font_param,
                rendered_by_rfo: false,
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

    let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
        world_xform.project_local(x0, y0),
        world_xform.project_local(x0 + eff_w, y0),
        world_xform.project_local(x0 + eff_w, y0 + h),
        world_xform.project_local(x0, y0 + h),
    ) else {
        return;
    };
    let pts = [p0, p1, p2, p3];
    let is_3d = world_xform.is_3d();

    let Some((blend, ext_mul)) = resolve_blend_and_ext(img.blend_mode(), cast.ext_param, &cast.name) else {
        return;
    };
    let raw_vcols = ev.vertex_colors.unwrap_or(img.vertex_colors);
    // SurfRide stores CIMG vertex colors in `[TL, BL, TR, BR]` order; map to clockwise `[TL, TR, BR, BL]`.
    let vcols = [raw_vcols[0], raw_vcols[2], raw_vcols[3], raw_vcols[1]];
    let colors: [[f32; 4]; 4] = std::array::from_fn(|i| {
        std::array::from_fn(|ch| (world_color[ch] * vcols[i][ch] * ext_mul[ch]).clamp(0.0, 1.0))
    });
    let flip_x = img.flip_x();
    let flip_y = img.flip_y();

    // Resolve optional secondary mask/combine crop (`crops1`), supporting continuous UV crop lerp.
    let mut active_c1: Option<(&str, [f32; 4])> = None;
    if !img.crops1.is_empty() {
        if let Some((i0, i1, t)) = eff_crop_lerp1 {
            if let (Ok(u0), Ok(u1)) = (usize::try_from(i0), usize::try_from(i1))
                && let (Some(&r0), Some(&r1)) = (img.crops1.get(u0), img.crops1.get(u1))
            {
                if r0.tex_idx < 0 || r0.crop_idx < 0 {
                    return;
                }
                active_c1 = resolve_lerped_crop(project, r0, r1, t);
            }
        } else {
            let c1i = eff_crop1.unwrap_or(img.crop_idx1);
            if c1i >= 0
                && let Some(c1_ref) = img.crops1.get(c1i as usize)
            {
                if c1_ref.tex_idx < 0 || c1_ref.crop_idx < 0 {
                    return;
                }
                active_c1 = project.resolve_crop(*c1_ref);
            }
        }
    }

    let illum_active = (world_illum[0] + world_illum[1] + world_illum[2]) > 0.005;
    let illum_col = [
        (world_illum[0] * ext_mul[0]).clamp(0.0, 1.0),
        (world_illum[1] * ext_mul[1]).clamp(0.0, 1.0),
        (world_illum[2] * ext_mul[2]).clamp(0.0, 1.0),
        (world_color[3] * ext_mul[3]).clamp(0.0, 1.0),
    ];

    // 1. Check scoped or global runtime texture override (Frame, Nameplate, Trophy, Character, Skill, Jacket).
    let tex_override = scope
        .and_then(|sc| get_scoped(&overrides.scoped_textures, sc, &cast.name))
        .or_else(|| overrides.textures.get(&cast.name));
    if let Some(ov) = tex_override {
        let crop_idx = eff_crop0.unwrap_or(img.crop_idx0);
        let (sx, sy, sw, sh) = ov
            .src
            .or_else(|| placeholder_crop_on(project, img, crop_idx, ov.tex))
            .unwrap_or((0.0, 0.0, ov.tex.width as f32, ov.tex.height as f32));
        emit_textured_quad(fb, pts, is_3d, ov.tex, (sx, sy, sw * fill_x, sh), colors, blend, flip_x, flip_y, mask);
        if illum_active {
            emit_textured_quad(
                fb,
                pts,
                is_3d,
                ov.tex,
                (sx, sy, sw * fill_x, sh),
                [illum_col; 4],
                BlendMode::Additive,
                flip_x,
                flip_y,
                mask,
            );
        }
        return;
    }

    // 2. Otherwise resolve crop from `CREF`, supporting continuous UV crop-rect interpolation.
    if img.crops0.is_empty() {
        emit_solid_quad(fb, pts, colors, blend, mask);
        return;
    }

    let max_c0 = img.crops0.len().saturating_sub(1) as i32;
    let resolved_c0 = if let Some((i0, i1, t)) = eff_crop_lerp0 {
        let r0 = img.crops0[i0.clamp(0, max_c0) as usize];
        let r1 = img.crops0[i1.clamp(0, max_c0) as usize];
        if r0.tex_idx < 0 || r0.crop_idx < 0 {
            emit_solid_quad(fb, pts, colors, blend, mask);
            return;
        }
        resolve_lerped_crop(project, r0, r1, t)
    } else {
        let ci = eff_crop0.unwrap_or(img.crop_idx0).clamp(0, max_c0) as usize;
        let crop_ref = img.crops0[ci];
        if crop_ref.tex_idx < 0 || crop_ref.crop_idx < 0 {
            emit_solid_quad(fb, pts, colors, blend, mask);
            return;
        }
        project.resolve_crop(crop_ref)
    };
    if let Some((tex_name, c0_rect)) = resolved_c0 {
        if let Some((t1_name, c1_rect)) = active_c1 {
            if let (Some(tex0), Some(tex1)) =
                (resolver.resolve_texture(tex_name), resolver.resolve_texture(t1_name))
            {
                let additive = blend == BlendMode::Additive;
                let shade = match img.crop1_blend {
                    2 => gpui::MeshShade::TexturedDualMultiply,
                    3 => {
                        let has_alpha = resolver.resolve_crop_has_alpha(t1_name, c1_rect).unwrap_or(true);
                        if has_alpha {
                            gpui::MeshShade::TexturedDualMultiply
                        } else {
                            gpui::MeshShade::TexturedDualTintLumaMask
                        }
                    }
                    _ => {
                        let has_alpha =
                            additive || resolver.resolve_crop_has_alpha(t1_name, c1_rect).unwrap_or(true);
                        if has_alpha {
                            gpui::MeshShade::TexturedDualMultiply
                        } else {
                            gpui::MeshShade::TexturedDualLumaMask
                        }
                    }
                };
                emit_dual_textured_quad(
                    fb,
                    pts,
                    is_3d,
                    tex0,
                    c0_rect,
                    tex1,
                    c1_rect,
                    fill_x,
                    colors,
                    blend,
                    shade,
                    flip_x,
                    flip_y,
                    mask,
                );
                if illum_active {
                    let illum_shade = match img.crop1_blend {
                        3 => shade,
                        _ => gpui::MeshShade::TexturedDualMultiply,
                    };
                    emit_dual_textured_quad(
                        fb,
                        pts,
                        is_3d,
                        tex0,
                        c0_rect,
                        tex1,
                        c1_rect,
                        fill_x,
                        [illum_col; 4],
                        BlendMode::Additive,
                        illum_shade,
                        flip_x,
                        flip_y,
                        mask,
                    );
                }
                return;
            }
            if let Some(masked) = resolver.resolve_masked_crop_mode(
                tex_name,
                c0_rect,
                t1_name,
                c1_rect,
                blend == BlendMode::Additive,
                img.crop1_blend,
            ) {
                let sw = masked.width as f32 * fill_x;
                let sh = masked.height as f32;
                emit_textured_quad(fb, pts, is_3d, &masked, (0.0, 0.0, sw, sh), colors, blend, flip_x, flip_y, mask);
                if illum_active {
                    emit_textured_quad(
                        fb,
                        pts,
                        is_3d,
                        &masked,
                        (0.0, 0.0, sw, sh),
                        [illum_col; 4],
                        BlendMode::Additive,
                        flip_x,
                        flip_y,
                        mask,
                    );
                }
                return;
            }
        }
        if let Some(tex) = resolver.resolve_texture(tex_name) {
            let [cx0, cy0, cx1, cy1] = c0_rect;
            let sw = (cx1 - cx0).max(0.0) * fill_x;
            let sh = (cy1 - cy0).max(0.0);
            if sw > 0.0 && sh > 0.0 {
                emit_textured_quad(fb, pts, is_3d, tex, (cx0, cy0, sw, sh), colors, blend, flip_x, flip_y, mask);
                if illum_active {
                    emit_textured_quad(
                        fb,
                        pts,
                        is_3d,
                        tex,
                        (cx0, cy0, sw, sh),
                        [illum_col; 4],
                        BlendMode::Additive,
                        flip_x,
                        flip_y,
                        mask,
                    );
                }
            }
        }
    }
}

/// Linearly interpolates the 4 UV crop-rect bounds between `r0` and `r1` at factor `t`
/// (`chusanApp.exe:0x12d8646..0x12d86af`), falling back to `r0` if `r1` cannot be resolved.
fn resolve_lerped_crop(
    project: &SrdProject,
    r0: SrdCropRef,
    r1: SrdCropRef,
    t: f32,
) -> Option<(&str, [f32; 4])> {
    let (tex0, rect0) = project.resolve_crop(r0)?;
    let Some((_, rect1)) = project.resolve_crop(r1) else {
        return Some((tex0, rect0));
    };
    let s = 1.0 - t;
    Some((tex0, std::array::from_fn(|i| rect0[i] * s + rect1[i] * t)))
}

/// The cast's own crop, as a fraction of its placeholder texture, mapped onto `tex`.
fn placeholder_crop_on(
    project: &SrdProject,
    img: &SrdImageData,
    crop_idx: i32,
    tex: &GpuTexture,
) -> Option<(f32, f32, f32, f32)> {
    let idx = crop_idx.clamp(0, img.crops0.len().saturating_sub(1) as i32) as usize;
    let crop_ref = *img.crops0.get(idx).or_else(|| img.crops0.first())?;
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

/// Computes `CSLI` column widths and row heights for `(w, h)`.
fn compute_slice_grid(sl: &SrdSliceData, w: f32, h: f32) -> (usize, usize, [f32; 3], [f32; 3]) {
    let hc = usize::from(sl.h_count).clamp(1, 3);
    let vc = usize::from(sl.v_count).clamp(1, 3);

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

    (hc, vc, col_w, row_h)
}

/// Computes the local offset of `CSLI` slice cell `cell_idx`'s center relative to the parent's pivot
/// (`chusanApp.exe:0xacf1a0..0xacf305`).
fn slice_cell_center(sl: &SrdSliceData, ev: &EvalCast, cell_idx: i32, is_3d: bool) -> Option<[f32; 2]> {
    let idx = usize::try_from(cell_idx).ok()?;
    let w = ev.width_override.unwrap_or(sl.width);
    let h = ev.height_override.unwrap_or(sl.height);
    let hc = usize::from(sl.h_count).clamp(1, 3);
    let vc = usize::from(sl.v_count).clamp(1, 3);
    if w <= 0.0 || h <= 0.0 || sl.cells.len() < hc * vc || idx >= hc * vc {
        return None;
    }
    let (hc, _vc, col_w, row_h) = compute_slice_grid(sl, w, h);
    let cx = idx % hc;
    let ry = idx / hc;
    let x0 = -sl.pivot[0] + col_w[..cx].iter().sum::<f32>();
    let y0 = -sl.pivot[1] + row_h[..ry].iter().sum::<f32>();
    let cx_mid = x0 + col_w[cx] * 0.5;
    let cy_mid = y0 + row_h[ry] * 0.5;
    Some([cx_mid, if is_3d { -cy_mid } else { cy_mid }])
}

#[expect(clippy::too_many_arguments, reason = "SurfRide CSLI draw parameters")]
fn draw_slice_cast(
    fb: &mut Framebuffer,
    project: &SrdProject,
    cast: &SrdCast,
    ev: &EvalCast,
    sl: &SrdSliceData,
    world_xform: WorldTransform,
    world_color: [f32; 4],
    world_illum: [f32; 4],
    mask: &MaskRegion,
    resolver: &dyn SurfRideTextureResolver,
) {
    let w = ev.width_override.unwrap_or(sl.width);
    let h = ev.height_override.unwrap_or(sl.height);
    let hc = usize::from(sl.h_count).clamp(1, 3);
    let vc = usize::from(sl.v_count).clamp(1, 3);
    if w <= 0.0 || h <= 0.0 || sl.cells.len() < hc * vc {
        return;
    }

    let (hc, vc, col_w, row_h) = compute_slice_grid(sl, w, h);

    let Some((blend, ext_mul)) = resolve_blend_and_ext(sl.blend_mode(), cast.ext_param, &cast.name) else {
        return;
    };
    let raw_vcols = ev.vertex_colors.unwrap_or(sl.vertex_colors);
    // Corner vertex colors in `[TL, TR, BR, BL]` order for bilinear sampling across cells.
    let c_tl = raw_vcols[0];
    let c_tr = raw_vcols[2];
    let c_br = raw_vcols[3];
    let c_bl = raw_vcols[1];
    let sample_vc = |u: f32, v: f32| -> [f32; 4] {
        std::array::from_fn(|k| {
            let top = c_tl[k] + (c_tr[k] - c_tl[k]) * u;
            let bot = c_bl[k] + (c_br[k] - c_bl[k]) * u;
            top + (bot - top) * v
        })
    };
    let illum_active = (world_illum[0] + world_illum[1] + world_illum[2]) > 0.005;
    let illum_col = [
        (world_illum[0] * ext_mul[0]).clamp(0.0, 1.0),
        (world_illum[1] * ext_mul[1]).clamp(0.0, 1.0),
        (world_illum[2] * ext_mul[2]).clamp(0.0, 1.0),
        (world_color[3] * ext_mul[3]).clamp(0.0, 1.0),
    ];
    let is_3d = world_xform.is_3d();

    let mut y_cur = -sl.pivot[1];
    let mut y_acc = 0.0f32;
    for (ry, &ch) in row_h.iter().enumerate().take(vc) {
        let v0 = (y_acc / h).clamp(0.0, 1.0);
        let v1 = ((y_acc + ch) / h).clamp(0.0, 1.0);
        let mut x_cur = -sl.pivot[0];
        let mut x_acc = 0.0f32;
        for (cx, &cw) in col_w.iter().enumerate().take(hc) {
            let u0 = (x_acc / w).clamp(0.0, 1.0);
            let u1 = ((x_acc + cw) / w).clamp(0.0, 1.0);
            let cell = &sl.cells[ry * hc + cx];
            if cw > 0.5 && ch > 0.5 {
                let ci = usize::try_from(cell.crop_idx).ok();
                if let Some(crop_ref) = ci.and_then(|i| sl.crops.get(i).copied())
                    && let Some((tex_name, [sx0, sy0, sx1, sy1])) = project.resolve_crop(crop_ref)
                    && let Some(tex) = resolver.resolve_texture(tex_name)
                    && let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
                        world_xform.project_local(x_cur, y_cur),
                        world_xform.project_local(x_cur + cw, y_cur),
                        world_xform.project_local(x_cur + cw, y_cur + ch),
                        world_xform.project_local(x_cur, y_cur + ch),
                    )
                {
                    let pts = [p0, p1, p2, p3];
                    let corners = [
                        sample_vc(u0, v0),
                        sample_vc(u1, v0),
                        sample_vc(u1, v1),
                        sample_vc(u0, v1),
                    ];
                    let cols: [[f32; 4]; 4] = std::array::from_fn(|i| {
                        std::array::from_fn(|k| {
                            (world_color[k] * cell.color[k] * corners[i][k] * ext_mul[k]).clamp(0.0, 1.0)
                        })
                    });
                    let src = (sx0, sy0, (sx1 - sx0).max(0.0), (sy1 - sy0).max(0.0));
                    emit_textured_quad(fb, pts, is_3d, tex, src, cols, blend, false, false, mask);
                    if illum_active {
                        emit_textured_quad(
                            fb,
                            pts,
                            is_3d,
                            tex,
                            src,
                            [illum_col; 4],
                            BlendMode::Additive,
                            false,
                            false,
                            mask,
                        );
                    }
                }
            }
            x_cur += cw;
            x_acc += cw;
        }
        y_cur += ch;
        y_acc += ch;
    }
}

#[expect(clippy::too_many_arguments, reason = "SurfRide CNUM draw parameters")]
fn draw_number_cast(
    fb: &mut Framebuffer,
    project: &SrdProject,
    cast: &SrdCast,
    ev: &EvalCast,
    num: &SrdNumberData,
    world_xform: WorldTransform,
    world_color: [f32; 4],
    world_illum: [f32; 4],
    mask: &MaskRegion,
    scope: Option<&str>,
    parent_name: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
) {
    if num.crops.len() < 10 {
        return;
    }
    let val = parent_name
        .and_then(|pn| get_scoped(&overrides.scoped_numbers, pn, &cast.name).copied())
        .or_else(|| scope.and_then(|sc| get_scoped(&overrides.scoped_numbers, sc, &cast.name).copied()))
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

    let zero_pad = (num.num_flags & 0x01) != 0;
    let comma_idx = if (num.num_flags & 0x02) != 0 && num.crops.len() >= 11 {
        usize::try_from(num.comma_crop).ok().map(|i| {
            if i < num.crops.len() { i } else { num.crops.len() - 1 }
        })
    } else {
        None
    };

    // Build glyph sequence: `(crop_ref, width, height, is_punct)`.
    let mut glyphs: Vec<(SrdCropRef, f32, f32, bool)> = Vec::with_capacity(14);
    let push_int_digits = |n: u64, with_comma: Option<usize>, pad_to: usize, out: &mut Vec<(SrdCropRef, f32, f32, bool)>| {
        let mut s = n.to_string();
        if pad_to > s.len() {
            s = format!("{n:0pad_to$}");
        }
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

    let pad_digits = if zero_pad { usize::from(num.max_digits) } else { 0 };
    match val {
        NumberOverride::Int(n) => {
            push_int_digits(n, comma_idx, pad_digits, &mut glyphs);
        }
        NumberOverride::SignedInt(n) => {
            let sign_crop = if n < 0 { num.minus_crop } else { num.plus_crop };
            if let Ok(si) = usize::try_from(sign_crop)
                && let Some(&cr) = num.crops.get(si)
            {
                glyphs.push((cr, num.punct_w, num.punct_h, true));
            }
            push_int_digits(n.unsigned_abs(), comma_idx, pad_digits, &mut glyphs);
        }
        NumberOverride::FixedDecimal { value, frac_digits } => {
            if value < 0.0
                && let Ok(si) = usize::try_from(num.minus_crop)
                && let Some(&cr) = num.crops.get(si)
            {
                glyphs.push((cr, num.punct_w, num.punct_h, true));
            }
            let scale = 10_f64.powi(i32::from(frac_digits));
            let scaled = (f64::from(value.abs()) * scale).round() as u64;
            let div = scale as u64;
            let int_part = scaled / div.max(1);
            let frac_part = scaled % div.max(1);
            push_int_digits(int_part, None, 0, &mut glyphs);
            if frac_digits > 0 {
                if let Ok(di) = usize::try_from(num.dot_crop)
                    && let Some(&cr) = num.crops.get(di)
                {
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

    let Some((blend, ext_mul)) = resolve_blend_and_ext(num.blend_mode(), cast.ext_param, &cast.name) else {
        return;
    };
    let raw_vcols = ev.vertex_colors.unwrap_or(num.vertex_colors);
    let vcols = [raw_vcols[0], raw_vcols[2], raw_vcols[3], raw_vcols[1]];
    let colors: [[f32; 4]; 4] = std::array::from_fn(|i| {
        std::array::from_fn(|ch| (world_color[ch] * vcols[i][ch] * ext_mul[ch]).clamp(0.0, 1.0))
    });
    let illum_active = (world_illum[0] + world_illum[1] + world_illum[2]) > 0.005;
    let illum_col = [
        (world_illum[0] * ext_mul[0]).clamp(0.0, 1.0),
        (world_illum[1] * ext_mul[1]).clamp(0.0, 1.0),
        (world_illum[2] * ext_mul[2]).clamp(0.0, 1.0),
        (world_color[3] * ext_mul[3]).clamp(0.0, 1.0),
    ];
    let is_3d = world_xform.is_3d();

    let mut cur_x = start_x;
    for (i, &(crop_ref, gw, gh, is_p)) in glyphs.iter().enumerate() {
        if let Some((tex_name, [sx0, sy0, sx1, sy1])) = project.resolve_crop(crop_ref)
            && let Some(tex) = resolver.resolve_texture(tex_name)
        {
            let gy = if is_p { y_box0 + (box_h - gh) } else { y_box0 + (box_h - gh) * 0.5 };
            if let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
                world_xform.project_local(cur_x, gy),
                world_xform.project_local(cur_x + gw, gy),
                world_xform.project_local(cur_x + gw, gy + gh),
                world_xform.project_local(cur_x, gy + gh),
            ) {
                let pts = [p0, p1, p2, p3];
                let src = (sx0, sy0, (sx1 - sx0).max(0.0), (sy1 - sy0).max(0.0));
                emit_textured_quad(fb, pts, is_3d, tex, src, colors, blend, false, false, mask);
                if illum_active {
                    emit_textured_quad(
                        fb,
                        pts,
                        is_3d,
                        tex,
                        src,
                        [illum_col; 4],
                        BlendMode::Additive,
                        false,
                        false,
                        mask,
                    );
                }
            }
        }
        let next_p = glyphs.get(i + 1).is_some_and(|g| g.3);
        cur_x += gw + if is_p || next_p { num.punct_spacing } else { num.digit_spacing };
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::raster::rasterize_mesh_rgba;
    use crate::surfride::model::{SrdMotion, SrdTexture, SrdTransform};
    use crate::surfride::preview::SrdCorpusPreviewer;

    struct DummyResolver {
        textures: HashMap<String, GpuTexture>,
    }

    impl SurfRideTextureResolver for DummyResolver {
        fn resolve_texture(&self, tex_name: &str) -> Option<&GpuTexture> {
            self.textures.get(tex_name)
        }

        fn resolve_project(&self, _scene_name: &str) -> Option<&SrdProject> {
            None
        }
    }

    fn make_solid_cast(name: &str, w: f32, h: f32, color: [f32; 4], node_flags: u32) -> SrdCast {
        SrdCast {
            name: name.to_owned(),
            node_flags,
            attach_slice_idx: -1,
            first_child: -1,
            next_sibling: -1,
            transform: SrdTransform { color, ..SrdTransform::default() },
            data: SrdCastData::Image(SrdImageData {
                flags: 0,
                width: w,
                height: h,
                pivot: [w * 0.5, h * 0.5],
                pivot_type: 0,
                crop_idx0: -1,
                crop_idx1: -1,
                crop1_blend: 0,
                vertex_colors: [[1.0; 4]; 4],
                crops0: Vec::new(),
                crops1: Vec::new(),
                text: None,
            }),
            ext_param: None,
            font_param: None,
        }
    }

    fn rasterize_fb(fb: &Framebuffer) -> Vec<u8> {
        let mut rgba = vec![0u8; (fb.width * fb.height * 4) as usize];
        let mut zbuf = vec![0.0f32; (fb.width * fb.height) as usize];
        let mut cache = Vec::new();
        rasterize_mesh_rgba(fb.mesh(), fb.width, fb.height, &mut rgba, &mut zbuf, &mut cache);
        rgba
    }

    fn count_lit_pixels(rgba: &[u8], w: u32, h: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
        let mut lit = 0usize;
        for y in y0..y1.min(h) {
            for x in x0..x1.min(w) {
                let idx = ((y * w + x) * 4) as usize;
                if rgba[idx] > 10 || rgba[idx + 1] > 10 || rgba[idx + 2] > 10 {
                    lit += 1;
                }
            }
        }
        lit
    }

    #[test]
    fn signed_track_frame_bounds_and_max_frame() {
        let anim = SrdAnimation {
            name: "A_test".to_owned(),
            end_frame: 0,
            next_anim: None,
            callback_name: None,
            callback_frame: None,
            motions: vec![SrdMotion {
                cast_idx: 0,
                tracks: vec![
                    SrdTrack {
                        kind: SrdTrackKind::PosX,
                        flags: 0,
                        start_frame: -10,
                        end_frame: 30,
                        keys: vec![
                            SrdKey {
                                frame: -10.0,
                                value: SrdKeyValue::Float(-100.0),
                                interp: SrdInterp::Linear,
                                in_slope: 0.0,
                                out_slope: 0.0,
                            },
                            SrdKey {
                                frame: 30.0,
                                value: SrdKeyValue::Float(100.0),
                                interp: SrdInterp::Linear,
                                in_slope: 0.0,
                                out_slope: 0.0,
                            },
                        ],
                    },
                    SrdTrack {
                        kind: SrdTrackKind::Visible,
                        flags: 0,
                        start_frame: -5,
                        end_frame: i32::MAX,
                        keys: vec![SrdKey {
                            frame: -5.0,
                            value: SrdKeyValue::Int(1),
                            interp: SrdInterp::Constant,
                            in_slope: 0.0,
                            out_slope: 0.0,
                        }],
                    },
                ],
            }],
        };

        assert!((anim.max_frame() - 30.0).abs() < 0.01);
        let pos_track = &anim.motions[0].tracks[0];
        let v_mid = match eval_track(pos_track, 10.0) {
            Some(SrdKeyValue::Float(v)) => v,
            other => panic!("expected Float, got {other:?}"),
        };
        assert!((v_mid - 0.0).abs() < 0.01, "expected midpoint 0.0, got {v_mid}");
        let v_neg = match eval_track(pos_track, -10.0) {
            Some(SrdKeyValue::Float(v)) => v,
            other => panic!("expected Float, got {other:?}"),
        };
        assert!((v_neg - (-100.0)).abs() < 0.01);
    }

    #[test]
    fn resolve_chained_anim_follows_next_anim() {
        let mut anim_index_by_name = HashMap::new();
        anim_index_by_name.insert("A_in".to_owned(), 0);
        anim_index_by_name.insert("A_loop".to_owned(), 1);
        let layer = SrdLayer {
            name: "L_chain".to_owned(),
            flags: 0,
            mask_bitset: Vec::new(),
            casts: Vec::new(),
            animations: vec![
                SrdAnimation {
                    name: "A_in".to_owned(),
                    end_frame: 30,
                    next_anim: Some("A_loop".to_owned()),
                    callback_name: None,
                    callback_frame: None,
                    motions: Vec::new(),
                },
                SrdAnimation {
                    name: "A_loop".to_owned(),
                    end_frame: 60,
                    next_anim: None,
                    callback_name: None,
                    callback_frame: None,
                    motions: Vec::new(),
                },
            ],
            cast_index_by_name: HashMap::new(),
            anim_index_by_name,
        };

        let (a1, f1) = resolve_chained_anim(&layer, Some("A_in"), 15.0);
        assert_eq!(a1.map(|a| a.name.as_str()), Some("A_in"));
        assert!((f1 - 15.0).abs() < 0.01);

        let (a2, f2) = resolve_chained_anim(&layer, Some("A_in"), 45.0);
        assert_eq!(a2.map(|a| a.name.as_str()), Some("A_loop"));
        assert!((f2 - 15.0).abs() < 0.01);
    }

    #[test]
    fn node_inheritance_flags_respect_color_illum_display() {
        let mut parent = make_solid_cast("parent", 0.0, 0.0, [0.5, 0.5, 0.5, 1.0], 0x700);
        parent.transform.visible = false;
        parent.first_child = 1;

        // Child 1 is display-enabled (0x100) and inherits material color (0x200) only, NOT display (0x400),
        // so it stays visible even when parent is hidden.
        let mut child_keep_vis = make_solid_cast("keep_vis", 40.0, 40.0, [1.0, 1.0, 1.0, 1.0], 0x300);
        child_keep_vis.transform.pos = [30.0, 30.0, 0.0];
        child_keep_vis.next_sibling = 2;

        // Child 2 inherits display (0x400), material color (0x200), and illum (0x80000),
        // so parent's visible=false hides it.
        let mut child_hide = make_solid_cast("hide_me", 40.0, 40.0, [1.0, 1.0, 1.0, 1.0], 0x80700);
        child_hide.transform.pos = [130.0, 30.0, 0.0];

        let layer = SrdLayer {
            name: "L_inherit".to_owned(),
            flags: 0,
            mask_bitset: Vec::new(),
            casts: vec![parent, child_keep_vis, child_hide],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            anim_index_by_name: HashMap::new(),
        };
        let proj = SrdProject {
            name: "P".to_owned(),
            scenes: vec![SrdScene {
                name: "S".to_owned(),
                width: 200.0,
                height: 100.0,
                cameras: Vec::new(),
                scene_anims: Vec::new(),
                layers: vec![layer],
            }],
            textures: Vec::new(),
            fonts: Vec::new(),
            tex_index_by_name: HashMap::new(),
        };
        let mut fb = Framebuffer::new(200, 100);
        fb.begin_frame();
        let resolver = DummyResolver { textures: HashMap::new() };
        let mut slots = Vec::new();
        render_layer(
            &mut fb,
            &proj,
            [200.0, 100.0],
            &proj.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 200.0, 100.0],
            &resolver,
            &SurfRideOverrides::default(),
            &mut slots,
        );
        let rgba = rasterize_fb(&fb);

        assert!(
            count_lit_pixels(&rgba, 200, 100, 10, 10, 50, 50) > 1000,
            "child without display-inherit must render"
        );
        assert_eq!(
            count_lit_pixels(&rgba, 200, 100, 110, 10, 150, 50),
            0,
            "child with display-inherit must stay hidden"
        );
    }

    #[test]
    fn mask_layer_clips_target_layer_and_respects_disable_masks() {
        let mut bg = make_solid_cast("bg", 100.0, 100.0, [1.0, 1.0, 1.0, 1.0], 0x700);
        bg.transform.pos = [50.0, 50.0, 0.0];
        let target_layer = SrdLayer {
            name: "L_target".to_owned(),
            flags: 0,
            mask_bitset: Vec::new(),
            casts: vec![bg],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            anim_index_by_name: HashMap::new(),
        };

        let mut mask_cast = make_solid_cast("mask_box", 50.0, 100.0, [1.0, 1.0, 1.0, 1.0], 0x700);
        mask_cast.transform.pos = [25.0, 50.0, 0.0];
        let mask_layer = SrdLayer {
            name: "L_mask".to_owned(),
            flags: 0x10,
            mask_bitset: vec![0x01],
            casts: vec![mask_cast],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            anim_index_by_name: HashMap::new(),
        };

        let scene = SrdScene {
            name: "S_mask".to_owned(),
            width: 100.0,
            height: 100.0,
            cameras: Vec::new(),
            scene_anims: Vec::new(),
            layers: vec![target_layer, mask_layer],
        };
        assert_eq!(scene.mask_layers_for(0), vec![1]);

        let proj = SrdProject {
            name: "P".to_owned(),
            scenes: vec![scene],
            textures: Vec::new(),
            fonts: Vec::new(),
            tex_index_by_name: HashMap::new(),
        };
        let resolver = DummyResolver { textures: HashMap::new() };
        let mut slots = Vec::new();

        // With masks enabled: only left half (x < 50) should be lit.
        let mut fb_masked = Framebuffer::new(100, 100);
        fb_masked.begin_frame();
        render_layer(
            &mut fb_masked,
            &proj,
            [100.0, 100.0],
            &proj.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 100.0, 100.0],
            &resolver,
            &SurfRideOverrides::default(),
            &mut slots,
        );
        let rgba_masked = rasterize_fb(&fb_masked);
        assert!(count_lit_pixels(&rgba_masked, 100, 100, 5, 10, 45, 90) > 2500);
        assert_eq!(count_lit_pixels(&rgba_masked, 100, 100, 55, 10, 95, 90), 0);

        // With disable_masks = true: both halves should be lit.
        let mut fb_unmasked = Framebuffer::new(100, 100);
        fb_unmasked.begin_frame();
        let ov = SurfRideOverrides { disable_masks: true, ..SurfRideOverrides::default() };
        render_layer(
            &mut fb_unmasked,
            &proj,
            [100.0, 100.0],
            &proj.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 100.0, 100.0],
            &resolver,
            &ov,
            &mut slots,
        );
        let rgba_unmasked = rasterize_fb(&fb_unmasked);
        assert!(count_lit_pixels(&rgba_unmasked, 100, 100, 55, 10, 95, 90) > 2500);
    }

    #[test]
    fn layer_3d_projects_with_scene_camera() {
        let mut card = make_solid_cast("card3d", 200.0, 200.0, [0.2, 0.8, 1.0, 1.0], 0x700);
        card.transform.rot = [0.25, 0.35, 0.0];
        let layer = SrdLayer {
            name: "L_3d".to_owned(),
            flags: 0x01,
            mask_bitset: Vec::new(),
            casts: vec![card],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            anim_index_by_name: HashMap::new(),
        };
        assert!(layer.is_3d());

        let proj = SrdProject {
            name: "P3D".to_owned(),
            scenes: vec![SrdScene {
                name: "S3D".to_owned(),
                width: 400.0,
                height: 400.0,
                cameras: vec![SrdCamera {
                    eye: [0.0, 0.0, 600.0],
                    target: [0.0, 0.0, 0.0],
                    fov_deg: 45.0,
                    near: 10.0,
                    far: 10_000.0,
                }],
                scene_anims: Vec::new(),
                layers: vec![layer],
            }],
            textures: Vec::new(),
            fonts: Vec::new(),
            tex_index_by_name: HashMap::new(),
        };
        let mut fb = Framebuffer::new(200, 200);
        fb.begin_frame();
        let resolver = DummyResolver { textures: HashMap::new() };
        let mut slots = Vec::new();
        render_layer(
            &mut fb,
            &proj,
            [400.0, 400.0],
            &proj.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 200.0, 200.0],
            &resolver,
            &SurfRideOverrides::default(),
            &mut slots,
        );
        let rgba = rasterize_fb(&fb);
        // Center of 200x200 viewport must have projected pixels from the 3D card.
        assert!(count_lit_pixels(&rgba, 200, 200, 60, 60, 140, 140) > 1500);
    }

    #[test]
    fn bake_masked_crop_handles_blend_modes() {
        let base = Texture { width: 4, height: 4, rgba: [200, 100, 50, 255].repeat(16), mips: Vec::new() };
        let mask = Texture { width: 4, height: 4, rgba: [128, 255, 0, 128].repeat(16), mips: Vec::new() };

        let sample_interior = |tex: GpuTexture| -> [u8; 4] {
            let mut fb = Framebuffer::new(8, 8);
            fb.begin_frame();
            fb.blit_2d_sprite(
                &tex,
                (0.0, 0.0, tex.width as f32, tex.height as f32),
                (0.0, 0.0, 8.0, 8.0),
                [1.0; 4],
                BlendMode::Alpha,
            );
            let rgba = rasterize_fb(&fb);
            // Sample off the main quad diagonal `(2, 5)` so only one triangle covers it.
            let i = (5 * 8 + 2) * 4;
            [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
        };

        // Mode 2: base RGBA modulated by mask RGBA (R=200*0.5=100, G=100*1.0=100, B=0, A=0.5 => over black ~50, 50, 0).
        let m2 = bake_masked_crop(&base, [0.0, 0.0, 4.0, 4.0], &mask, [0.0, 0.0, 4.0, 4.0], false, 2)
            .expect("mode 2 should bake");
        assert_eq!((m2.width, m2.height), (4, 4));
        let p2 = sample_interior(m2);
        assert!((i32::from(p2[0]) - 50).abs() <= 4, "mode 2 r={}", p2[0]);
        assert!((i32::from(p2[1]) - 50).abs() <= 4, "mode 2 g={}", p2[1]);
        assert!(p2[2] <= 2, "mode 2 b={}", p2[2]);

        // Mode 3 with opaque mask uses luminance alpha fallback.
        let opaque_mask = Texture { width: 4, height: 4, rgba: [128, 128, 128, 255].repeat(16), mips: Vec::new() };
        let m3 = bake_masked_crop(&base, [0.0, 0.0, 4.0, 4.0], &opaque_mask, [0.0, 0.0, 4.0, 4.0], false, 3)
            .expect("mode 3 should bake");
        let p3 = sample_interior(m3);
        // R = 200*0.5 = 100, alpha = luma(0.5) => over black ~50.
        assert!((i32::from(p3[0]) - 50).abs() <= 4, "mode 3 r={}", p3[0]);
        assert!((i32::from(p3[1]) - 25).abs() <= 4, "mode 3 g={}", p3[1]);

        // Mode 4 with opaque mask preserves base RGB and uses mask luminance as alpha.
        let m4 = bake_masked_crop(&base, [0.0, 0.0, 4.0, 4.0], &opaque_mask, [0.0, 0.0, 4.0, 4.0], false, 4)
            .expect("mode 4 should bake");
        let p4 = sample_interior(m4);
        // R = 200, alpha = luma(0.5) => over black ~100; G = 100 * 0.5 => ~50.
        assert!((i32::from(p4[0]) - 100).abs() <= 4, "mode 4 r={}", p4[0]);
        assert!((i32::from(p4[1]) - 50).abs() <= 4, "mode 4 g={}", p4[1]);

        // Smoke-check resolve_crop + RefFrame track kind mapping.
        let proj = SrdProject {
            name: "P".to_owned(),
            scenes: Vec::new(),
            textures: vec![SrdTexture {
                name: "t0".to_owned(),
                width: 4,
                height: 4,
                crops: vec![[0.0, 0.0, 4.0, 4.0]],
            }],
            fonts: Vec::new(),
            tex_index_by_name: HashMap::new(),
        };
        assert!(proj.resolve_crop(SrdCropRef { tex_idx: 0, crop_idx: 0 }).is_some());
    }

    #[test]
    fn corpus_all_93_srd_files_parse_and_render() {
        let data_root = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data");
        if !data_root.join("surfboard").is_dir() {
            eprintln!("skipping corpus test: {} not accessible", data_root.display());
            return;
        }
        let mut previewer = SrdCorpusPreviewer::scan_data_dir(data_root);
        assert_eq!(
            previewer.files.len(),
            93,
            "expected all 93 CHUNITHM .srd files in surfboard/"
        );

        let mut total_scenes = 0usize;
        let mut total_layers = 0usize;
        let mut cameras_found = 0usize;
        let mut mask_layers_found = 0usize;
        let mut ext_params_found = 0usize;
        let mut font_params_found = 0usize;
        let mut next_anims_found = 0usize;

        let mut fb = Framebuffer::new(320, 180);
        for fi in 0..previewer.files.len() {
            let rel = previewer.files[fi].rel_path.clone();
            let proj = previewer.load_file(fi).unwrap_or_else(|| {
                panic!("failed to load {rel}");
            });
            let scene_count = proj.scenes.len();
            assert!(scene_count > 0, "{rel} parsed with 0 scenes");
            for s in &proj.scenes {
                total_scenes += 1;
                cameras_found += s.cameras.len();
                for l in &s.layers {
                    total_layers += 1;
                    if l.is_mask() {
                        mask_layers_found += 1;
                    }
                    for c in &l.casts {
                        if c.ext_param.is_some() {
                            ext_params_found += 1;
                        }
                        if c.font_param.is_some() {
                            font_params_found += 1;
                        }
                    }
                    for a in &l.animations {
                        if a.next_anim.is_some() {
                            next_anims_found += 1;
                        }
                    }
                }
            }
            // Render every scene of every .srd file at t=0f and t=15f without panicking.
            for si in 0..scene_count {
                fb.begin_frame();
                let _ = previewer.render_preview(
                    &mut fb,
                    fi,
                    si,
                    None,
                    None,
                    0.0,
                    [0.0, 0.0, 320.0, 180.0],
                    false,
                    true,
                );
                fb.begin_frame();
                let _ = previewer.render_preview(
                    &mut fb,
                    fi,
                    si,
                    None,
                    None,
                    15.0,
                    [0.0, 0.0, 320.0, 180.0],
                    false,
                    true,
                );
            }
        }

        assert!(total_scenes >= 93);
        assert!(total_layers >= 300);
        assert!(cameras_found > 0, "expected 3D CAM blocks in corpus");
        assert!(mask_layers_found > 0, "expected stencil mask layers in corpus");
        assert!(ext_params_found > 0, "expected ExtParamData casts in corpus");
        assert!(font_params_found > 0, "expected FontParamData casts in corpus");
        eprintln!(
            "corpus OK: {} files, {total_scenes} scenes, {total_layers} layers, \
             {cameras_found} cameras, {mask_layers_found} mask layers, \
             {ext_params_found} ext_params, {font_params_found} font_params, \
             {next_anims_found} next_anims",
            previewer.files.len()
        );
        assert!(next_anims_found > 0, "expected AnimParamData nextAnim chains in corpus");
    }

    #[test]
    fn crop_track_interpolates_uv_rects_when_flags_low_bits_are_3() {
        let project = SrdProject {
            name: "test".into(),
            scenes: Vec::new(),
            textures: vec![super::super::model::SrdTexture {
                name: "atlas".into(),
                width: 2048,
                height: 1024,
                crops: vec![[1908.0, 335.0, 1922.0, 348.0], [1824.0, 335.0, 1838.0, 348.0]],
            }],
            fonts: Vec::new(),
            tex_index_by_name: HashMap::new(),
        };
        let lerp_trk = SrdTrack {
            kind: SrdTrackKind::CropIdx0,
            flags: 0x23,
            start_frame: 40,
            end_frame: 180,
            keys: vec![
                SrdKey { frame: 40.0, value: SrdKeyValue::Int(0), interp: SrdInterp::Linear, in_slope: 0.0, out_slope: 0.0 },
                SrdKey { frame: 180.0, value: SrdKeyValue::Int(1), interp: SrdInterp::Linear, in_slope: 0.0, out_slope: 0.0 },
            ],
        };
        match eval_crop_track(&lerp_trk, 110.0) {
            Some(CropEval::Lerp(0, 1, t)) => {
                assert!((t - 0.5).abs() < 1e-4);
                let (tname, rect) = resolve_lerped_crop(
                    &project,
                    SrdCropRef { tex_idx: 0, crop_idx: 0 },
                    SrdCropRef { tex_idx: 0, crop_idx: 1 },
                    t,
                )
                .unwrap();
                assert_eq!(tname, "atlas");
                assert!((rect[0] - 1866.0).abs() < 1e-3);
                assert!((rect[2] - 1880.0).abs() < 1e-3);
            }
            other => panic!("expected continuous crop lerp, got {other:?}"),
        }

        let const_trk = SrdTrack {
            flags: 0x20,
            ..lerp_trk
        };
        assert!(matches!(eval_crop_track(&const_trk, 110.0), Some(CropEval::Discrete(1))));
    }
}
