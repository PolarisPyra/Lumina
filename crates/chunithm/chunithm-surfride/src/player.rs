//! SEGA SurfRide `.srd` runtime animation evaluator and 2D/3D renderer.
//!
//! Renders any [`SurfRideLayer`] onto a [`Framebuffer`] in scene virtual coordinates (typically
//! `1920x1080`) mapped to the framebuffer viewport, supporting:
//! - Full hierarchical 2D (`TRS2`) and 3D perspective (`TRS3` + `CAM `) transforms with `NODE`
//!   inheritance flags (`material`, `illum`, `display`), static & animated `illum` glow.
//! - Keyframe track evaluation (`Constant`, `Linear`, `Hermite`) across all SurfRide tracks
//!   including `ReferenceFrame` (kind 23), signed frame bounds, per-track looping, and `AnimParamData`
//!   `nextAnim` chaining.
//! - Real stencil/mask layer clipping (`LAYR` `flags & 0x10` + tag `35` bitset and sibling `CRFD`
//!   mask references) via exact Sutherland-Hodgman polygon clipping.
//! - `CIMG` image sprites (alpha/additive/subtract/multiply + `ExtParamData` custom blend/post-fx,
//!   4-corner vertex colors, dual-crop `CRE1` combining via `crop1_blend`, texel-clamped atlas
//!   crops, horizontal fill clipping, solid untextured rects, runtime texture swaps).
//! - `CSLI` / `SLIC` 3x1, 1x3, and 3x3 9-slice sprites with blend modes, vertex colors, and illum.
//! - `CRFD` instanced reference layers (resolving within the same or another [`SurfRideProject`]).
//! - `CNUM` bitmap digit rendering with alignment, thousands commas, +/- signs, zero-padding,
//!   fractional digits, blend modes, vertex colors, and illum.
//! - `TEXT` and text-placeholder `CIMG` boxes collected into [`SurfRideTextSlot`]s carrying full
//!   `FontParamData` styling (outline, shadow, point size, bold/italic, scroll speed).

use std::collections::HashMap;
use std::sync::Arc;

use lumina_graphics::dds::Texture;
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture};

use lumina_graphics::text_slot::{SurfRideTextSlot, TextSlotAlign, TextSlotVAlign};

use super::model::{
    MAXIMUM_FIELD_OF_VIEW_DEGREES, MINIMUM_FIELD_OF_VIEW_DEGREES, SurfRideAnimation, SurfRideBlendMode, SurfRideCamera, SurfRideCast, SurfRideCastData, SurfRideCropReference, SurfRideExtendedParameter,
    SurfRideImageData, SurfRideInterpolation, SurfRideKey, SurfRideKeyValue, SurfRideLayer, SurfRideNumberData, SurfRideProject, SurfRideScene,
    SurfRideSliceData, SurfRideTrack, SurfRideTrackKind,
};

/// Bytes of one pixel in [`Texture::rgba`].
pub const RGBA_BYTES_PER_PIXEL: usize = 4;
/// Offset of the alpha inside a pixel of [`Texture::rgba`].
pub const RGBA_ALPHA_CHANNEL: usize = 3;
/// A crop with any pixel below this alpha is masked by its alpha, otherwise by its luminance.
pub const OPAQUE_ALPHA_THRESHOLD: u8 = 250;

/// Values of [`SurfRideImageData::crop1_blend`], how `crop1` combines with `crop0`.
pub mod crop1_blend_mode {
    /// `crop1` masks by its alpha or its luminance.
    pub const MASK: i16 = 1;
    /// `crop0` shape filled or tinted by `crop1`.
    pub const MULTIPLY: i16 = 2;
    /// `crop0` coloured and masked by `crop1`.
    pub const TINT_AND_MASK: i16 = 3;
}

/// Largest side of a baked dual-crop texture.
const MAXIMUM_BAKED_SIZE_PIXELS: u32 = 1024;

/// Weights of the colour channels in the luminance of a mask.
mod luminance_weight {
    pub const RED: f32 = 0.299;
    pub const GREEN: f32 = 0.587;
    pub const BLUE: f32 = 0.114;
}

/// Alignment bits of `TEXT` tag 120; anything else is left and top.
mod text_flag {
    pub const HORIZONTAL_BITS: u32 = 0x0c;
    pub const CENTER: u32 = 4;
    pub const RIGHT: u32 = 8;
    pub const VERTICAL_BITS: u32 = 0x30;
    pub const MIDDLE: u32 = 0x10;
    pub const BOTTOM: u32 = 0x20;
}

/// Values of [`SurfRideImageData::pivot_type`]; anything else is taken as the middle of the left side.
mod pivot_type {
    pub const TOP_LEFT: u8 = 0;
    pub const TOP_CENTER: u8 = 1;
    pub const TOP_RIGHT: u8 = 2;
    pub const MIDDLE_CENTER: u8 = 4;
    pub const MIDDLE_RIGHT: u8 = 5;
    pub const BOTTOM_LEFT: u8 = 6;
    pub const BOTTOM_CENTER: u8 = 7;
    pub const BOTTOM_RIGHT: u8 = 8;
}

/// Matrices with a smaller determinant are treated as not invertible.
const MINIMUM_DETERMINANT: f32 = 1e-8;

const MINIMUM_ASPECT_RATIO: f32 = 0.1;
const MINIMUM_NEAR_PLANE: f32 = 0.1;
/// Least distance between the near and the far plane.
const MINIMUM_DEPTH_RANGE: f32 = 10.0;
/// Shortest eye to target distance the view direction is divided by.
const MINIMUM_FORWARD_LENGTH: f32 = 1e-6;
/// Below this the camera looks straight up or down and the right vector falls back to +X.
const MINIMUM_RIGHT_LENGTH: f32 = 1e-6;
/// Points with a smaller clip space `w` count as behind the camera.
const MINIMUM_CLIP_W: f32 = 0.1;

/// Mask quads with a smaller doubled area (square pixels) are dropped.
const MINIMUM_DOUBLED_MASK_AREA: f32 = 0.25;
/// Four corners and one more for each of the four clip edges.
const CLIPPED_QUAD_CAPACITY: usize = 8;
/// A corner this far outside a clip edge still counts as inside.
const CLIP_EDGE_TOLERANCE: f32 = 1e-4;
/// Smaller differences between two edge distances are not divided by.
const MINIMUM_CLIP_DENOMINATOR: f32 = 1e-6;
/// Clipped shapes with fewer corners have no area.
const MINIMUM_POLYGON_CORNERS: usize = 3;

/// `blendMode` codes of `ExtParamData`.
mod extended_blend_mode {
    /// Also stands for casts without `ExtParamData`.
    pub const NONE: u8 = 0;
    /// Drawn like [`NONE`]; what it means in the game is not known.
    pub const NONE_OTHER: u8 = 3;
    pub const LIGHTEN: u8 = 8;
    pub const SCREEN: u8 = 9;
    pub const OVERLAY: u8 = 10;
    pub const BACKDROP_DIM: u8 = 20;
    /// Drawn like [`BACKDROP_DIM`]; how the two differ is not known.
    pub const BACKDROP_DIM_OTHER: u8 = 21;
    pub const BLUR: u8 = 24;
    /// Drawn like [`BLUR`]; how the two differ is not known.
    pub const BLUR_OTHER: u8 = 25;
    pub const REFRACTION: u8 = 27;
}

/// Alpha of the additive layers that stand in for the game's extended blend shaders.
mod extended_blend_alpha {
    /// `EXT_blur` casts without `ExtParamData`.
    pub const BLUR_BY_NAME: f32 = 0.20;
    pub const LIGHTEN: f32 = 0.72;
    pub const SCREEN: f32 = 0.85;
    pub const OVERLAY: f32 = 0.55;
    pub const BLUR: f32 = 0.22;
}

/// Colour multiplier (RGBA) of a backdrop dim cast.
const BACKDROP_DIM_COLOR: [f32; 4] = [0.85, 0.85, 0.90, 0.65];

/// How many `nextAnim` links are followed for one frame.
const MAXIMUM_ANIMATION_CHAIN_LENGTH: u32 = 4;
/// Shortest time between two keys, in frames, that is divided by.
const MINIMUM_KEY_DISTANCE_FRAMES: f32 = 1e-6;
/// A crop track with both bits blends the bounds of two crops instead of switching between them.
const TRACK_FLAGS_CONTINUOUS_CROP: u32 = 0x03;
/// Closer than this to either key, a blended crop is just that key's crop.
const CROP_LERP_TOLERANCE: f32 = 1e-4;

/// Values of [`SurfRideCast::rotation_inherit_mode`] for 3D casts that are not billboards.
mod rotation_inherit_mode {
    /// The world matrix is multiplied by the inverse of the parent matrix.
    pub const PARENT_INVERSE: u8 = 2;
    /// First and last of the modes that leave the world matrix as it is.
    pub const UNCHANGED_FIRST: u8 = 3;
    pub const UNCHANGED_LAST: u8 = 5;
}

/// Smallest viewport scale the parent matrix is divided by.
const MINIMUM_ROOT_SCALE: f32 = 1e-6;
/// Smallest viewport scale a 2D parent matrix is divided by when it holds a 3D layer.
const MINIMUM_VIEWPORT_SCALE: f32 = 1e-4;
/// Smallest scale of a 3D layer inside a 2D parent.
const MINIMUM_EMBEDDED_LAYER_SCALE: f32 = 1e-3;

/// How deep `CRFD` casts may nest.
const MAXIMUM_REFERENCE_DEPTH: u8 = 6;
/// Animations that usually run at once on a referenced layer; only a reservation.
const EXPECTED_REFERENCE_ANIMATIONS: usize = 4;
/// Casts with a lower alpha are not drawn.
const MINIMUM_VISIBLE_ALPHA: f32 = 0.001;
/// Images filled to a smaller share of their width are not drawn.
const MINIMUM_FILL_RATIO: f32 = 0.0005;
/// The illumination pass is drawn when red, green and blue add up to more than this.
const MINIMUM_ILLUMINATION_SUM: f32 = 0.005;

/// Size of the box given to a standalone `TEXT` cast, which has none of its own, in scene units.
const STANDALONE_TEXT_WIDTH: f32 = 320.0;
const STANDALONE_TEXT_HEIGHT: f32 = 24.0;
const MINIMUM_FONT_SCALE: f32 = 0.1;

/// A slice cast has at most three columns and three rows.
const MAXIMUM_SLICES_PER_AXIS: usize = 3;
/// Slice cells that are not wider and higher than this are not drawn.
const MINIMUM_SLICE_CELL_SIZE: f32 = 0.5;

/// Bits of [`SurfRideNumberData::flag_count`].
mod number_flag {
    pub const ZERO_PAD: u32 = 0x01;
    pub const THOUSANDS_COMMA: u32 = 0x02;
    /// Either bit shows the default value with its fraction.
    pub const FRACTION_BITS: u32 = 0x18;
}

/// Values of [`SurfRideNumberData::align_flags`]; anything else is centred.
mod number_align {
    pub const HORIZONTAL_BITS: u32 = 0x0f;
    pub const LEFT: u32 = 0;
    pub const RIGHT: u32 = 8;
}

/// A number cast starts its crop list with the digits 0 to 9.
const DIGIT_CROP_COUNT: usize = 10;
/// Fewest crops with one left for the comma after the digits.
const CROP_COUNT_WITH_COMMA: usize = 11;
const DIGITS_PER_THOUSANDS_GROUP: usize = 3;
const HIGHEST_DIGIT: usize = 9;
const DECIMAL_BASE: f64 = 10_f64;
/// Glyphs reserved for one number; longer ones just grow the list.
const EXPECTED_NUMBER_GLYPHS: usize = 14;

/// Dynamic texture override for a `CIMG` cast (e.g. Frame, Nameplate, Trophy, Character, Skill).
#[derive(Debug, Clone, Copy)]
pub struct TextureOverride<'a> {
    pub texture: &'a GpuTexture,
    /// Optional source sub-rect `(sx, sy, sw, sh)` in texels; `None` uses the full texture.
    pub source: Option<(f32, f32, f32, f32)>,
}

/// Dynamic numeric value override for a `CNUM` cast.
#[derive(Debug, Clone, Copy)]
pub enum NumberOverride {
    Int(u64),
    SignedInt(i64),
    FixedDecimal { value: f32, fraction_digits: u16 },
}

/// Last frame of the named animation of `layer`, or 0 when the layer has no such animation.
#[must_use]
pub fn animation_end_frame(layer: &SurfRideLayer, animation_name: &str) -> f32 {
    layer
        .animation_index_by_name
        .get(animation_name)
        .and_then(|&index| layer.animations.get(index))
        .map_or(0.0, SurfRideAnimation::max_frame)
}

/// SurfRide animations run at 60 frames per second.
pub const ANIMATION_FRAMES_PER_SECOND: f32 = 60.0;

/// Frame of a looping animation `seconds` after it started.
#[must_use]
pub fn looped_animation_frame(layer: &SurfRideLayer, animation_name: &str, seconds: f32) -> f32 {
    let end_frame = animation_end_frame(layer, animation_name);
    if end_frame > 1.0 {
        (seconds * ANIMATION_FRAMES_PER_SECOND).rem_euclid(end_frame)
    } else {
        0.0
    }
}

/// Decodes H/V alignment from SurfRide `TEXT` tag 120 (`flags`), verified in `chusanApp.exe`
/// (`SrTextCast`: `0xad7080..0xad7344`):
/// - bits `0x0c`: `0` Left, `4` Center, `8` Right
/// - bits `0x30`: `0` Top, `0x10` Middle, `0x20` Bottom
#[inline]
const fn decode_text_flags(flags: u32) -> (TextSlotAlign, TextSlotVAlign) {
    let align = match flags & text_flag::HORIZONTAL_BITS {
        text_flag::CENTER => TextSlotAlign::Center,
        text_flag::RIGHT => TextSlotAlign::Right,
        _ => TextSlotAlign::Left,
    };
    let valign = match flags & text_flag::VERTICAL_BITS {
        text_flag::MIDDLE => TextSlotVAlign::Middle,
        text_flag::BOTTOM => TextSlotVAlign::Bottom,
        _ => TextSlotVAlign::Top,
    };
    (align, valign)
}

/// Runtime overrides applied while rendering a SurfRide layer (and its referenced sub-layers).
#[derive(Debug, Default)]
pub struct SurfRideOverrides<'a> {
    pub visible: HashMap<String, bool>,
    pub crop_index0: HashMap<String, i32>,
    pub crop_index1: HashMap<String, i32>,
    pub fill_ratio_x: HashMap<String, f32>,
    pub width: HashMap<String, f32>,
    pub color: HashMap<String, [f32; 4]>,
    pub textures: HashMap<String, TextureOverride<'a>>,
    pub numbers: HashMap<String, NumberOverride>,
    pub texts: HashMap<String, String>,
    pub reference_animations: HashMap<String, (String, f32)>,
    pub reference_overlay_animations: HashMap<String, (String, f32)>,
    /// Additional stacked animations applied in order on a `CRFD` reference cast
    /// (matching `chusanApp.exe:0xbb9910` concurrent animation slots).
    pub reference_extra_animations: HashMap<String, Vec<(String, f32)>>,
    pub position_offset: HashMap<String, [f32; 2]>,
    /// Optional per-reference-cast scoped overrides (keyed by parent `CRFD` cast name).
    pub scoped_visible: HashMap<(String, String), bool>,
    pub scoped_crop_index0: HashMap<(String, String), i32>,
    pub scoped_color: HashMap<(String, String), [f32; 4]>,
    pub scoped_numbers: HashMap<(String, String), NumberOverride>,
    pub scoped_textures: HashMap<(String, String), TextureOverride<'a>>,
    /// When `true`, skips automatic scene mask-layer clipping (useful in the SRD inspector).
    pub disable_masks: bool,
}

/// Texture lookup trait bridging SurfRide's texture names to uploaded [`GpuTexture`]s.
pub trait SurfRideTextureResolver {
    fn resolve_texture(&self, name: &str) -> Option<&GpuTexture>;
    fn resolve_project(&self, scene_name: &str) -> Option<&SurfRideProject>;
    fn resolve_masked_crop(
        &self,
        _texture0: &str,
        _crop0: [f32; 4],
        _texture1: &str,
        _crop1: [f32; 4],
        _additive: bool,
    ) -> Option<GpuTexture> {
        None
    }

    fn resolve_masked_crop_mode(
        &self,
        texture0: &str,
        crop0: [f32; 4],
        texture1: &str,
        crop1: [f32; 4],
        additive: bool,
        _crop1_blend: i16,
    ) -> Option<GpuTexture> {
        self.resolve_masked_crop(texture0, crop0, texture1, crop1, additive)
    }

    /// Returns whether `crop` within `tex_name` contains any pixel with `alpha < 250`,
    /// used by the GPU dual-textured masked quad shader to pick alpha vs luminance masking.
    fn resolve_crop_has_alpha(&self, _texture_name: &str, _crop: [f32; 4]) -> Option<bool> {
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
    texture0: String,
    crop0: [i32; 4],
    texture1: String,
    crop1: [i32; 4],
    additive: bool,
    crop1_blend: i16,
}

impl MaskedCropKey {
    #[must_use]
    pub fn new(
        texture0: &str,
        crop0: [f32; 4],
        texture1: &str,
        crop1: [f32; 4],
        additive: bool,
        crop1_blend: i16,
    ) -> Self {
        Self {
            texture0: texture0.to_owned(),
            crop0: crop0.map(|v| v.round() as i32),
            texture1: texture1.to_owned(),
            crop1: crop1.map(|v| v.round() as i32),
            additive,
            crop1_blend,
        }
    }
}

fn sample_crop_bilinear(texture: &Texture, crop: [f32; 4], u: f32, v: f32) -> [f32; 4] {
    let tw = texture.width.max(1) as f32;
    let th = texture.height.max(1) as f32;
    let cx0 = crop[0].clamp(0.0, tw - 1.0);
    let cy0 = crop[1].clamp(0.0, th - 1.0);
    let cx1 = crop[2].clamp(cx0 + 1.0, tw);
    let cy1 = crop[3].clamp(cy0 + 1.0, th);
    let fx = (cx0 + u * (cx1 - cx0) - 0.5).clamp(cx0, cx1 - 1.0);
    let fy = (cy0 + v * (cy1 - cy0) - 0.5).clamp(cy0, cy1 - 1.0);
    let x0 = fx.floor() as u32;
    let y0 = fy.floor() as u32;
    let x1 = (x0 + 1).min((cx1.ceil() as u32).saturating_sub(1)).min(texture.width - 1);
    let y1 = (y0 + 1).min((cy1.ceil() as u32).saturating_sub(1)).min(texture.height - 1);
    let tx = (fx - x0 as f32).clamp(0.0, 1.0);
    let ty = (fy - y0 as f32).clamp(0.0, 1.0);
    let px = |x: u32, y: u32| -> [f32; 4] {
        let i = ((y as usize) * (texture.width as usize) + (x as usize)) * RGBA_BYTES_PER_PIXEL;
        [
            f32::from(texture.rgba[i]) / 255.0,
            f32::from(texture.rgba[i + 1]) / 255.0,
            f32::from(texture.rgba[i + 2]) / 255.0,
            f32::from(texture.rgba[i + 3]) / 255.0,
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
    texture0: &Texture,
    crop0: [f32; 4],
    texture1: &Texture,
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
    let out_width = w0.max(w1).min(MAXIMUM_BAKED_SIZE_PIXELS);
    let out_height = h0.max(h1).min(MAXIMUM_BAKED_SIZE_PIXELS);

    let x1_start = (crop1[0].floor().max(0.0) as u32).min(texture1.width.saturating_sub(1));
    let y1_start = (crop1[1].floor().max(0.0) as u32).min(texture1.height.saturating_sub(1));
    let x1_end = (crop1[2].ceil().max(0.0) as u32).min(texture1.width);
    let y1_end = (crop1[3].ceil().max(0.0) as u32).min(texture1.height);
    let mut c1_has_alpha = false;
    'scan: for y in y1_start..y1_end {
        let row = (y as usize) * (texture1.width as usize);
        for x in x1_start..x1_end {
            if texture1.rgba[(row + x as usize) * RGBA_BYTES_PER_PIXEL + RGBA_ALPHA_CHANNEL] < OPAQUE_ALPHA_THRESHOLD {
                c1_has_alpha = true;
                break 'scan;
            }
        }
    }

    let mut rgba = vec![0u8; (out_width as usize) * (out_height as usize) * RGBA_BYTES_PER_PIXEL];
    for y in 0..out_height {
        let v = (y as f32 + 0.5) / out_height as f32;
        for x in 0..out_width {
            let u = (x as f32 + 0.5) / out_width as f32;
            let p0 = sample_crop_bilinear(texture0, crop0, u, v);
            let p1 = sample_crop_bilinear(texture1, crop1, u, v);
            let (r, g, b, a) = match crop1_blend {
                // Mode 2: `crop0` shape filled/tinted by `crop1` gradient/color (e.g. `L_Playing_clear` banners).
                crop1_blend_mode::MULTIPLY => (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * p1[3]),
                // Mode 3: `crop0` swatch colored & masked by `crop1` aura/spark silhouette
                // (e.g. `L_Common_Avatar_Cover_Eff_00`).
                crop1_blend_mode::TINT_AND_MASK => {
                    if c1_has_alpha {
                        (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * p1[3])
                    } else {
                        let luma = (p1[0] * luminance_weight::RED + p1[1] * luminance_weight::GREEN + p1[2] * luminance_weight::BLUE).clamp(0.0, 1.0);
                        (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * luma)
                    }
                }
                // Mode 1 / 4 / default: alpha or luminance mask.
                _ => {
                    if additive || c1_has_alpha {
                        (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * p1[3])
                    } else {
                        let luma = (p1[0] * luminance_weight::RED + p1[1] * luminance_weight::GREEN + p1[2] * luminance_weight::BLUE).clamp(0.0, 1.0);
                        (p0[0], p0[1], p0[2], p0[3] * luma)
                    }
                }
            };
            let index = ((y as usize) * (out_width as usize) + (x as usize)) * RGBA_BYTES_PER_PIXEL;
            rgba[index] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[index + 1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[index + 2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[index + 3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }

    Some(GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(out_width, out_height, rgba))))
}

/// 2D affine matrix `[[a, c, tx], [b, d, ty]]` mapping local `(x, y)` to screen `(X, Y)`.
#[derive(Debug, Clone, Copy)]
struct Matrix2D {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    tx: f32,
    ty: f32,
}

impl Matrix2D {
    fn from_transform(tx: f32, ty: f32, rotation_z: f32, sx: f32, sy: f32) -> Self {
        let (sin, cos) = rotation_z.sin_cos();
        Self { a: cos * sx, b: sin * sx, c: -sin * sy, d: cos * sy, tx, ty }
    }

    fn multiply(self, rhs: Self) -> Self {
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
    fn transform_point(self, x: f32, y: f32) -> [f32; 2] {
        [self.a * x + self.c * y + self.tx, self.b * x + self.d * y + self.ty]
    }
}

/// Row-major 4x4 matrix for SurfRide 3D layers (`TRS3` + `CAM ` perspective projection).
#[derive(Debug, Clone, Copy)]
struct Matrix4([[f32; 4]; 4]);

impl Matrix4 {
    const fn identity() -> Self {
        Self([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    fn multiply(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|r| {
            std::array::from_fn(|c| {
                self.0[r][0] * rhs.0[0][c]
                    + self.0[r][1] * rhs.0[1][c]
                    + self.0[r][2] * rhs.0[2][c]
                    + self.0[r][3] * rhs.0[3][c]
            })
        }))
    }

    /// `T(position) * Rz(rotation[2]) * Ry(rotation[1]) * Rx(rotation[0]) * S(scale)`.
    fn from_transform(position: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) -> Self {
        let (sx, cx) = rotation[0].sin_cos();
        let (sy, cy) = rotation[1].sin_cos();
        let (sine_z, cz) = rotation[2].sin_cos();

        // R = Rz * Ry * Rx
        let r00 = cz * cy;
        let r01 = cz * sy * sx - sine_z * cx;
        let r02 = cz * sy * cx + sine_z * sx;
        let r10 = sine_z * cy;
        let r11 = sine_z * sy * sx + cz * cx;
        let r12 = sine_z * sy * cx - cz * sx;
        let r20 = -sy;
        let r21 = cy * sx;
        let r22 = cy * cx;

        Self([
            [r00 * scale[0], r01 * scale[1], r02 * scale[2], position[0]],
            [r10 * scale[0], r11 * scale[1], r12 * scale[2], position[1]],
            [r20 * scale[0], r21 * scale[1], r22 * scale[2], position[2]],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    #[inline]
    fn transform_vector4(self, v: [f32; 4]) -> [f32; 4] {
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
        let determinant = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
        if determinant.abs() < MINIMUM_DETERMINANT {
            return None;
        }
        let inverse_determinant = 1.0 / determinant;
        let i00 = c00 * inverse_determinant;
        let i01 = (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inverse_determinant;
        let i02 = (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inverse_determinant;
        let i10 = c01 * inverse_determinant;
        let i11 = (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inverse_determinant;
        let i12 = (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inverse_determinant;
        let i20 = c02 * inverse_determinant;
        let i21 = (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inverse_determinant;
        let i22 = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inverse_determinant;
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
    view_projection: Matrix4,
    /// Inverse of the camera view's 3x3 rotation (`scene + 0x88` in `chusanApp.exe`), used for
    /// 3D billboard casts (`NODE` flag `0x10000`).
    inverse_view_rotation: Matrix4,
    viewport: [f32; 4],
    /// Additional 2D screen offset/scale when a 3D layer is embedded inside a 2D `CRFD` parent.
    offset_px: [f32; 2],
    scale_2d: [f32; 2],
}

impl Camera3D {
    fn from_surfride(camera: SurfRideCamera, scene_size: [f32; 2], viewport: [f32; 4]) -> Self {
        let aspect = (scene_size[0] / scene_size[1].max(1.0)).max(MINIMUM_ASPECT_RATIO);
        let f = 1.0 / (camera.fov_degrees.clamp(MINIMUM_FIELD_OF_VIEW_DEGREES, MAXIMUM_FIELD_OF_VIEW_DEGREES).to_radians() * 0.5).tan();
        let near = camera.near.max(MINIMUM_NEAR_PLANE);
        let far = camera.far.max(near + MINIMUM_DEPTH_RANGE);
        let projection = Matrix4([
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ]);
        let forward_raw = [
            camera.target[0] - camera.eye[0],
            camera.target[1] - camera.eye[1],
            camera.target[2] - camera.eye[2],
        ];
        let forward_length = (forward_raw[0] * forward_raw[0] + forward_raw[1] * forward_raw[1] + forward_raw[2] * forward_raw[2]).sqrt().max(MINIMUM_FORWARD_LENGTH);
        let forward = [forward_raw[0] / forward_length, forward_raw[1] / forward_length, forward_raw[2] / forward_length];
        let up = [0.0f32, 1.0, 0.0];
        let rx_raw = [
            forward[1] * up[2] - forward[2] * up[1],
            forward[2] * up[0] - forward[0] * up[2],
            forward[0] * up[1] - forward[1] * up[0],
        ];
        let r_length = (rx_raw[0] * rx_raw[0] + rx_raw[1] * rx_raw[1] + rx_raw[2] * rx_raw[2]).sqrt();
        let right = if r_length < MINIMUM_RIGHT_LENGTH {
            [1.0, 0.0, 0.0]
        } else {
            [rx_raw[0] / r_length, rx_raw[1] / r_length, rx_raw[2] / r_length]
        };
        let camera_up = [
            right[1] * forward[2] - right[2] * forward[1],
            right[2] * forward[0] - right[0] * forward[2],
            right[0] * forward[1] - right[1] * forward[0],
        ];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let view = Matrix4([
            [right[0], right[1], right[2], -dot(right, camera.eye)],
            [camera_up[0], camera_up[1], camera_up[2], -dot(camera_up, camera.eye)],
            [-forward[0], -forward[1], -forward[2], dot(forward, camera.eye)],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        let inverse_view_rotation = Matrix4([
            [right[0], camera_up[0], -forward[0], 0.0],
            [right[1], camera_up[1], -forward[1], 0.0],
            [right[2], camera_up[2], -forward[2], 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        Self {
            view_projection: projection.multiply(view),
            inverse_view_rotation,
            viewport,
            offset_px: [0.0, 0.0],
            scale_2d: [1.0, 1.0],
        }
    }

    /// Projects a 3D world point to `(screen_x, screen_y, clip_w)`. Returns `None` if behind camera.
    fn project(&self, world_point: [f32; 3]) -> Option<[f32; 3]> {
        let clip = self.view_projection.transform_vector4([world_point[0], world_point[1], world_point[2], 1.0]);
        if clip[3] <= MINIMUM_CLIP_W {
            return None;
        }
        let inverse_w = 1.0 / clip[3];
        let ndc_x = clip[0] * inverse_w;
        let ndc_y = clip[1] * inverse_w;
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
    D2 { matrix: Matrix2D, root_scale: [f32; 2] },
    D3 { matrix: Matrix4, camera: Camera3D },
}

impl WorldTransform {
    /// Projects a cast-local `(lx, ly)` where `lx` is right and `ly` is down (standard 2D `CIMG`
    /// coordinates `[-px, w-px] x [-py, h-py]`) into `(screen_x, screen_y, clip_w)`.
    /// In 3D (`+Y` up), `ly` is negated (`-ly`) so top-of-cast (`ly = -pivot_y`) maps to `+pivot_y`.
    fn project_local(&self, lx: f32, ly: f32) -> Option<[f32; 3]> {
        match *self {
            Self::D2 { matrix: matrix_d, .. } => {
                let p = matrix_d.transform_point(lx, ly);
                Some([p[0], p[1], 1.0])
            }
            Self::D3 { matrix, camera } => {
                let w = matrix.transform_vector4([lx, -ly, 0.0, 1.0]);
                camera.project([w[0], w[1], w[2]])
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
        if area2.abs() < MINIMUM_DOUBLED_MASK_AREA {
            return None;
        }
        if area2 < 0.0 {
            q.reverse();
        }
        Some(q)
    }
}

#[derive(Debug, Clone, Copy)]
struct ClipPolygonVertex {
    position: [f32; 2],
    uv: [f32; 2],
    uv1: [f32; 2],
    color: [f32; 4],
}

/// Sutherland-Hodgman clips a 2D polygon against a clockwise convex clip quad in Y-down screen space.
fn clip_polygon_against_quad(subject: &[ClipPolygonVertex], clip: &[[f32; 2]; 4]) -> Vec<ClipPolygonVertex> {
    let mut input = subject.to_vec();
    let mut output = Vec::with_capacity(CLIPPED_QUAD_CAPACITY);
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
        let mut ds = inside(s.position);
        for &p in &input {
            let dp = inside(p.position);
            let s_in = ds >= -CLIP_EDGE_TOLERANCE;
            let p_in = dp >= -CLIP_EDGE_TOLERANCE;
            if p_in {
                if !s_in {
                    let denominator = ds - dp;
                    let t = if denominator.abs() > MINIMUM_CLIP_DENOMINATOR { (ds / denominator).clamp(0.0, 1.0) } else { 0.0 };
                    output.push(lerp_clip_vertex(s, p, t));
                }
                output.push(p);
            } else if s_in {
                let denominator = ds - dp;
                let t = if denominator.abs() > MINIMUM_CLIP_DENOMINATOR { (ds / denominator).clamp(0.0, 1.0) } else { 0.0 };
                output.push(lerp_clip_vertex(s, p, t));
            }
            s = p;
            ds = dp;
        }
        std::mem::swap(&mut input, &mut output);
    }
    input
}

#[inline]
fn lerp_clip_vertex(a: ClipPolygonVertex, b: ClipPolygonVertex, t: f32) -> ClipPolygonVertex {
    let s = 1.0 - t;
    ClipPolygonVertex {
        position: [a.position[0] * s + b.position[0] * t, a.position[1] * s + b.position[1] * t],
        uv: [a.uv[0] * s + b.uv[0] * t, a.uv[1] * s + b.uv[1] * t],
        uv1: [a.uv1[0] * s + b.uv1[0] * t, a.uv1[1] * s + b.uv1[1] * t],
        color: std::array::from_fn(|i| a.color[i] * s + b.color[i] * t),
    }
}

/// Emits a textured quad onto `framebuffer`, respecting both 3D perspective projection and optional stencil masks.
#[expect(clippy::too_many_arguments, reason = "quad submission with optional mask and 3D w")]
fn emit_textured_quad(
    framebuffer: &mut Framebuffer,
    points3: [[f32; 3]; 4],
    is_3d: bool,
    texture: &GpuTexture,
    source: (f32, f32, f32, f32),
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
        let (sx, sy, sw, sh) = source;
        if sw <= 0.0 || sh <= 0.0 {
            return;
        }
        let tw = texture.width as f32;
        let th = texture.height as f32;
        let (u0, u1) = if flip_x { ((sx + sw) / tw, sx / tw) } else { (sx / tw, (sx + sw) / tw) };
        let (v0, v1) = if flip_y { ((sy + sh) / th, sy / th) } else { (sy / th, (sy + sh) / th) };
        let uvs = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        let subject: [ClipPolygonVertex; 4] = std::array::from_fn(|i| ClipPolygonVertex {
            position: [points3[i][0], points3[i][1]],
            uv: uvs[i],
            uv1: [0.0, 0.0],
            color: colors[i],
        });
        for mq in &mask.quads {
            let clipped = clip_polygon_against_quad(&subject, mq);
            if clipped.len() >= MINIMUM_POLYGON_CORNERS {
                let vertices: Vec<([f32; 2], [f32; 2], [f32; 4])> =
                    clipped.into_iter().map(|v| (v.position, v.uv, v.color)).collect();
                framebuffer.blit_2d_polygon_clamped(&vertices, texture, source, blend);
            }
        }
        return;
    }

    if is_3d {
        framebuffer.blit_2d_quad_projected(points3, texture, source, colors, blend, flip_x, flip_y);
    } else {
        let points2 = std::array::from_fn(|i| [points3[i][0], points3[i][1]]);
        framebuffer.blit_2d_quad_clamped_flipped(points2, texture, source, colors, blend, flip_x, flip_y);
    }
}

/// Emits a GPU dual-textured (`crop0` + `crop1`) masked quad directly without CPU texture baking.
#[expect(clippy::too_many_arguments, reason = "dual-textured quad submission")]
fn emit_dual_textured_quad(
    framebuffer: &mut Framebuffer,
    points3: [[f32; 3]; 4],
    is_3d: bool,
    texture0: &GpuTexture,
    c0: [f32; 4],
    texture1: &GpuTexture,
    c1: [f32; 4],
    fill_x: f32,
    colors: [[f32; 4]; 4],
    blend: BlendMode,
    shade: gpui::MeshShade,
    flip_x: bool,
    flip_y: bool,
    mask: &MaskRegion,
) {
    let crop_uvs = |texture: &GpuTexture, rectangle: [f32; 4]| -> Option<[[f32; 2]; 4]> {
        let tw = texture.width.max(1) as f32;
        let th = texture.height.max(1) as f32;
        let sx = rectangle[0].clamp(0.0, tw);
        let sy = rectangle[1].clamp(0.0, th);
        let sw = (rectangle[2] - rectangle[0]).max(0.0) * fill_x;
        let sh = (rectangle[3] - rectangle[1]).max(0.0);
        if sw <= 0.0 || sh <= 0.0 {
            return None;
        }
        // Inset by 0.5 texels inside the crop bounds so bilinear sampling never bleeds across
        // neighboring atlas tiles (matches `sample_crop_bilinear` clamping).
        let (x_low, x_high) = if sw > 1.0 {
            ((sx + 0.5) / tw, (sx + sw - 0.5) / tw)
        } else {
            let c = (sx + sw * 0.5) / tw;
            (c, c)
        };
        let (y_low, y_high) = if sh > 1.0 {
            ((sy + 0.5) / th, (sy + sh - 0.5) / th)
        } else {
            let c = (sy + sh * 0.5) / th;
            (c, c)
        };
        let (u0, u1) = if flip_x { (x_high, x_low) } else { (x_low, x_high) };
        let (v0, v1) = if flip_y { (y_high, y_low) } else { (y_low, y_high) };
        Some([[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
    };
    let (Some(uv0), Some(uv1)) = (crop_uvs(texture0, c0), crop_uvs(texture1, c1)) else {
        return;
    };
    if mask.active {
        if mask.quads.is_empty() {
            return;
        }
        let subject: [ClipPolygonVertex; 4] = std::array::from_fn(|i| ClipPolygonVertex {
            position: [points3[i][0], points3[i][1]],
            uv: uv0[i],
            uv1: uv1[i],
            color: colors[i],
        });
        for mq in &mask.quads {
            let clipped = clip_polygon_against_quad(&subject, mq);
            if clipped.len() >= MINIMUM_POLYGON_CORNERS {
                let vertices: Vec<lumina_graphics::raster::DualMaskedVertex> =
                    clipped.into_iter().map(|v| (v.position, v.uv, v.uv1, v.color)).collect();
                framebuffer.blit_2d_polygon_dual_masked(&vertices, texture0, texture1, blend, shade);
            }
        }
        return;
    }
    framebuffer.blit_2d_quad_dual_masked(points3, is_3d, texture0, uv0, texture1, uv1, colors, blend, shade);
}

/// Emits a solid quad onto `framebuffer`, respecting optional stencil masks.
fn emit_solid_quad(
    framebuffer: &mut Framebuffer,
    points3: [[f32; 3]; 4],
    colors: [[f32; 4]; 4],
    blend: BlendMode,
    mask: &MaskRegion,
) {
    if mask.active {
        if mask.quads.is_empty() {
            return;
        }
        let subject: [ClipPolygonVertex; 4] = std::array::from_fn(|i| ClipPolygonVertex {
            position: [points3[i][0], points3[i][1]],
            uv: [0.0, 0.0],
            uv1: [0.0, 0.0],
            color: colors[i],
        });
        for mq in &mask.quads {
            let clipped = clip_polygon_against_quad(&subject, mq);
            if clipped.len() >= MINIMUM_POLYGON_CORNERS {
                let vertices: Vec<([f32; 2], [f32; 4])> = clipped.into_iter().map(|v| (v.position, v.color)).collect();
                framebuffer.draw_2d_solid_polygon(&vertices, blend);
            }
        }
        return;
    }

    let points2 = std::array::from_fn(|i| [points3[i][0], points3[i][1]]);
    framebuffer.draw_2d_solid_quad(points2, colors, blend);
}

/// Resolves effective `(BlendMode, color_mul_rgba)` from base SurfRide blend + `ExtParamData`
/// (`blendMode` codes `0..=27`). Returns `None` when the cast is a screen-space refraction /
/// distortion shader pass (`blendMode#27` -> `SSF_RefractionMap` in `chusanApp.exe:0x6d1a90`)
/// that must not be approximated as an opaque/additive white sprite.
fn resolve_blend_and_extended(
    base: SurfRideBlendMode,
    extended_parameter: Option<SurfRideExtendedParameter>,
    cast_name: &str,
) -> Option<(BlendMode, [f32; 4])> {
    let base_blend_mode = match base {
        SurfRideBlendMode::Alpha => BlendMode::Alpha,
        SurfRideBlendMode::Additive => BlendMode::Additive,
        SurfRideBlendMode::Subtract => BlendMode::Subtract,
        SurfRideBlendMode::Multiply => BlendMode::Multiply,
    };
    let extended_blend_mode = extended_parameter.map_or(0, |e| e.blend_mode);
    match extended_blend_mode {
        extended_blend_mode::NONE | extended_blend_mode::NONE_OTHER => {
            // Fallback name check for legacy casts that omit `ExtParamData`.
            if cast_name.starts_with("EXT_distortion")
                || cast_name.starts_with("EXP_distortion")
                || cast_name.starts_with("distortion_")
                || cast_name.starts_with("RefractionEff")
            {
                None
            } else if cast_name.starts_with("EXT_blur") {
                Some((BlendMode::Additive, [1.0, 1.0, 1.0, extended_blend_alpha::BLUR_BY_NAME]))
            } else {
                Some((base_blend_mode, [1.0; 4]))
            }
        }
        // Lighten / Cloud rays
        extended_blend_mode::LIGHTEN => Some((BlendMode::Additive, [1.0, 1.0, 1.0, extended_blend_alpha::LIGHTEN])),
        // Screen (`EXP_screen`)
        extended_blend_mode::SCREEN => Some((BlendMode::Additive, [1.0, 1.0, 1.0, extended_blend_alpha::SCREEN])),
        // Overlay (`EXT_OverRay`)
        extended_blend_mode::OVERLAY => Some((BlendMode::Additive, [1.0, 1.0, 1.0, extended_blend_alpha::OVERLAY])),
        // Backdrop dim / frosted veil (`C_device_hide`, `C_base`, `C_cover`)
        extended_blend_mode::BACKDROP_DIM | extended_blend_mode::BACKDROP_DIM_OTHER => Some((BlendMode::Alpha, BACKDROP_DIM_COLOR)),
        // Gaussian / bokeh blur (`EXT_blur_small`, `C_boke`)
        extended_blend_mode::BLUR | extended_blend_mode::BLUR_OTHER => Some((BlendMode::Additive, [1.0, 1.0, 1.0, extended_blend_alpha::BLUR])),
        // Screen refraction / shockwave distortion (`EXT_distortion*`, `C_Refraction_SSS`).
        // The arcade client renders these with `SSF_RefractionMap` (normal-map UV warp of the
        // scene behind), never as white additive rings.
        extended_blend_mode::REFRACTION => None,
        _ => Some((base_blend_mode, [1.0; 4])),
    }
}

/// Evaluated local cast state for a single frame (after applying animation tracks + overrides).
#[derive(Debug, Clone)]
struct EvaluatedCast {
    position: [f32; 3],
    rotation: [f32; 3],
    scale: [f32; 3],
    visible: bool,
    color: [f32; 4],
    illumination_color: [f32; 4],
    width_override: Option<f32>,
    height_override: Option<f32>,
    crop_index0: Option<i32>,
    crop_index1: Option<i32>,
    /// Continuous UV crop-rect interpolation `(idx0, idx1, t)` for tracks with `(flags & 3) == 3`
    /// (`chusanApp.exe:0xae3680` -> `0x12d84b0`).
    crop_lerp0: Option<(i32, i32, f32)>,
    crop_lerp1: Option<(i32, i32, f32)>,
    reference_frame: Option<f32>,
    vertex_colors: Option<[[f32; 4]; 4]>,
}

/// Resolves an animation name + frame, following `AnimParamData::next_animation` chains if `frame`
/// exceeds the initial animation's duration.
#[must_use]
pub fn resolve_chained_animation<'a>(
    layer: &'a SurfRideLayer,
    animation_name: Option<&str>,
    frame: f32,
) -> (Option<&'a SurfRideAnimation>, f32) {
    let Some(mut current_animation) = animation_name
        .and_then(|n| layer.animation_index_by_name.get(n).copied())
        .and_then(|i| layer.animations.get(i))
    else {
        return (None, frame);
    };
    let mut current_frame = frame;
    for _ in 0..MAXIMUM_ANIMATION_CHAIN_LENGTH {
        let max_f = current_animation.max_frame();
        let Some(next_name) = current_animation.next_animation.as_deref() else { break };
        if max_f <= 0.0 || current_frame <= max_f {
            break;
        }
        let Some(next_animation) = layer
            .animation_index_by_name
            .get(next_name)
            .copied()
            .and_then(|i| layer.animations.get(i))
        else {
            break;
        };
        current_frame -= max_f;
        current_animation = next_animation;
    }
    (Some(current_animation), current_frame)
}

/// Evaluates a single [`SurfRideTrack`] at `frame`.
#[must_use]
pub fn evaluate_track(track: &SurfRideTrack, frame: f32) -> Option<SurfRideKeyValue> {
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
    let index = track.keys.partition_point(|k| k.frame <= frame).saturating_sub(1);
    let k0 = &track.keys[index];
    let k1 = &track.keys[index + 1];
    let delta_time = (k1.frame - k0.frame).max(MINIMUM_KEY_DISTANCE_FRAMES);
    let t = ((frame - k0.frame) / delta_time).clamp(0.0, 1.0);

    match k0.interpolation {
        SurfRideInterpolation::Constant => Some(k0.value),
        SurfRideInterpolation::Linear => Some(lerp_key_value(k0.value, k1.value, t)),
        SurfRideInterpolation::Hermite => Some(hermite_key_value(k0, k1, t, delta_time)),
    }
}

#[derive(Debug, Clone, Copy)]
enum CropEvaluated {
    Discrete(i32),
    Lerp(i32, i32, f32),
}

/// Evaluates a SurfRide `CropIndex0` / `CropIndex1` track matching `chusanApp.exe:0xae3680 -> 0x12d84b0`.
/// When `(track.flags & 3) == 3` and the active keyframe uses non-constant interpolation, returns
/// continuous `(idx0, idx1, t)` so the renderer linearly interpolates the 4 UV crop bounds.
fn evaluate_crop_track(track: &SurfRideTrack, frame: f32) -> Option<CropEvaluated> {
    if track.keys.is_empty() {
        return None;
    }
    if (track.flags & TRACK_FLAGS_CONTINUOUS_CROP) != TRACK_FLAGS_CONTINUOUS_CROP {
        return match evaluate_track(track, frame)? {
            SurfRideKeyValue::Int(v) => Some(CropEvaluated::Discrete(v)),
            SurfRideKeyValue::Float(v) => Some(CropEvaluated::Discrete(v.round() as i32)),
            SurfRideKeyValue::Color(_) => None,
        };
    }
    let key_index = |v: SurfRideKeyValue| -> Option<i32> {
        match v {
            SurfRideKeyValue::Int(i) => Some(i),
            SurfRideKeyValue::Float(f) => Some(f.round() as i32),
            SurfRideKeyValue::Color(_) => None,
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
        return key_index(track.keys[0].value).map(CropEvaluated::Discrete);
    }
    let last = track.keys.last()?;
    if frame >= last.frame {
        return key_index(last.value).map(CropEvaluated::Discrete);
    }
    let index = track.keys.partition_point(|k| k.frame <= frame).saturating_sub(1);
    let k0 = &track.keys[index];
    let k1 = &track.keys[index + 1];
    let i0 = key_index(k0.value)?;
    if k0.interpolation == SurfRideInterpolation::Constant {
        return Some(CropEvaluated::Discrete(i0));
    }
    let i1 = key_index(k1.value)?;
    let delta_time = (k1.frame - k0.frame).max(MINIMUM_KEY_DISTANCE_FRAMES);
    let t = ((frame - k0.frame) / delta_time).clamp(0.0, 1.0);
    if i0 == i1 || t <= CROP_LERP_TOLERANCE {
        Some(CropEvaluated::Discrete(i0))
    } else if t >= 1.0 - CROP_LERP_TOLERANCE {
        Some(CropEvaluated::Discrete(i1))
    } else {
        Some(CropEvaluated::Lerp(i0, i1, t))
    }
}

fn lerp_key_value(a: SurfRideKeyValue, b: SurfRideKeyValue, t: f32) -> SurfRideKeyValue {
    match (a, b) {
        (SurfRideKeyValue::Float(v0), SurfRideKeyValue::Float(v1)) => SurfRideKeyValue::Float(v0 + (v1 - v0) * t),
        (SurfRideKeyValue::Int(v0), SurfRideKeyValue::Int(v1)) => {
            SurfRideKeyValue::Int((v0 as f32 + (v1 - v0) as f32 * t).round() as i32)
        }
        (SurfRideKeyValue::Color(c0), SurfRideKeyValue::Color(c1)) => {
            SurfRideKeyValue::Color(std::array::from_fn(|i| c0[i] + (c1[i] - c0[i]) * t))
        }
        _ => a,
    }
}

fn hermite_key_value(k0: &SurfRideKey, k1: &SurfRideKey, t: f32, delta_time: f32) -> SurfRideKeyValue {
    match (k0.value, k1.value) {
        (SurfRideKeyValue::Float(p0), SurfRideKeyValue::Float(p1)) => {
            let t2 = t * t;
            let t3 = t2 * t;
            let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
            let h10 = t3 - 2.0 * t2 + t;
            let h01 = -2.0 * t3 + 3.0 * t2;
            let h11 = t3 - t2;
            let value = h00 * p0 + h10 * (k0.out_slope * delta_time) + h01 * p1 + h11 * (k1.in_slope * delta_time);
            SurfRideKeyValue::Float(value)
        }
        _ => lerp_key_value(k0.value, k1.value, t),
    }
}

fn find_scene_for_layer<'a>(project: &'a SurfRideProject, layer: &SurfRideLayer) -> Option<(&'a SurfRideScene, usize)> {
    for scene in &project.scenes {
        for (i, candidate) in scene.layers.iter().enumerate() {
            if std::ptr::eq(candidate, layer) {
                return Some((scene, i));
            }
        }
    }
    None
}

/// Evaluates a SurfRide stencil mask layer (`is_mask() == true`) into screen-space convex clip quads.
fn collect_mask_layer_quads(
    layer: &SurfRideLayer,
    animation: Option<&SurfRideAnimation>,
    frame: f32,
    root_transform: WorldTransform,
    overrides: &SurfRideOverrides<'_>,
    scope: Option<&str>,
) -> MaskRegion {
    let has_geometry = layer
        .casts
        .iter()
        .any(|c| matches!(c.data, SurfRideCastData::Image(_) | SurfRideCastData::Slice(_)));
    if !has_geometry {
        return MaskRegion::default();
    }
    let animations: Vec<(&SurfRideAnimation, f32)> = animation.into_iter().map(|a| (a, frame)).collect();
    let evaluations = build_evaluations(layer, &animations, scope, overrides);
    let mut region = MaskRegion { active: true, quads: Vec::new() };
    let mut current = 0i32;
    let mut guard = 0usize;
    while current >= 0 && (current as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let index = current as usize;
        walk_mask_cast(layer, &evaluations, index, root_transform, true, None, &mut region);
        current = layer.casts[index].next_sibling;
    }
    region
}

fn walk_mask_cast(
    layer: &SurfRideLayer,
    evaluations: &[EvaluatedCast],
    index: usize,
    parent_transform: WorldTransform,
    parent_visible: bool,
    parent_slice: Option<(&SurfRideSliceData, &EvaluatedCast)>,
    out: &mut MaskRegion,
) {
    let cast = &layer.casts[index];
    let evaluated_cast = &evaluations[index];
    let world_visible = if cast.inherits_display() {
        parent_visible && evaluated_cast.visible
    } else {
        evaluated_cast.visible
    };
    let slice_offset = parent_slice
        .and_then(|(slice_data, parent_evaluated)| slice_cell_center(slice_data, parent_evaluated, cast.attach_slice_index, parent_transform.is_3d()))
        .unwrap_or([0.0, 0.0]);
    let world_transform = compose_world_transform(parent_transform, cast, evaluated_cast, slice_offset);

    if world_visible {
        let dimensions = match &cast.data {
            SurfRideCastData::Image(image) => Some((
                evaluated_cast.width_override.unwrap_or(image.width),
                evaluated_cast.height_override.unwrap_or(image.height),
                image.pivot,
                image.width,
                image.height,
            )),
            SurfRideCastData::Slice(slice_data) => Some((
                evaluated_cast.width_override.unwrap_or(slice_data.width),
                evaluated_cast.height_override.unwrap_or(slice_data.height),
                slice_data.pivot,
                slice_data.width,
                slice_data.height,
            )),
            _ => None,
        };
        if let Some((w, h, pivot, original_width, original_height)) = dimensions
            && w > 0.0
            && h > 0.0
        {
            let px = if original_width > 0.0 { pivot[0] * (w / original_width) } else { pivot[0] };
            let py = if original_height > 0.0 { pivot[1] * (h / original_height) } else { pivot[1] };
            let x0 = -px;
            let y0 = -py;
            if let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
                world_transform.project_local(x0, y0),
                world_transform.project_local(x0 + w, y0),
                world_transform.project_local(x0 + w, y0 + h),
                world_transform.project_local(x0, y0 + h),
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
        SurfRideCastData::Slice(slice_data) => Some((slice_data, evaluated_cast)),
        _ => None,
    };
    let mut child = cast.first_child;
    let mut guard = 0usize;
    while child >= 0 && (child as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let child_index = child as usize;
        walk_mask_cast(layer, evaluations, child_index, world_transform, world_visible, next_slice, out);
        child = layer.casts[child_index].next_sibling;
    }
}

fn root_transform_for_layer(
    layer: &SurfRideLayer,
    camera: SurfRideCamera,
    scene_size: [f32; 2],
    viewport: [f32; 4],
) -> WorldTransform {
    if layer.is_3d() {
        WorldTransform::D3 {
            matrix: Matrix4::identity(),
            camera: Camera3D::from_surfride(camera, scene_size, viewport),
        }
    } else {
        let scale_x = viewport[2] / scene_size[0].max(1.0);
        let scale_y = viewport[3] / scene_size[1].max(1.0);
        WorldTransform::D2 {
            matrix: Matrix2D {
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
    cast: &SurfRideCast,
    evaluated_cast: &EvaluatedCast,
    slice_offset: [f32; 2],
) -> WorldTransform {
    let position = [evaluated_cast.position[0] + slice_offset[0], evaluated_cast.position[1] + slice_offset[1], evaluated_cast.position[2]];
    let rotation_mode = cast.rotation_inherit_mode();
    match parent {
        WorldTransform::D2 { matrix: matrix_d, root_scale } => {
            let local = Matrix2D::from_transform(position[0], position[1], -evaluated_cast.rotation[2], evaluated_cast.scale[0], evaluated_cast.scale[1]);
            let mut world = matrix_d.multiply(local);
            if rotation_mode != 0 {
                // `chusanApp.exe` `SrLayer::CombineMatrix:0xacf4cc..0xacf5d8`:
                // Cancel parent rotation/scale while preserving child's world translation `(tx, ty)`.
                // In virtual space `inv(P_scene) * (P_scene * L) = L`; re-apply viewport `root_scale`
                // and optionally parent column scale lengths when bit 24 (`0x1000000`) is set.
                let (saved_tx, saved_ty) = (world.tx, world.ty);
                let (mut sx, mut sy) = (root_scale[0], root_scale[1]);
                if cast.preserve_parent_scale() {
                    let rx = root_scale[0].max(MINIMUM_ROOT_SCALE);
                    let ry = root_scale[1].max(MINIMUM_ROOT_SCALE);
                    let parent_scale_x = (matrix_d.a / rx).hypot(matrix_d.b / ry);
                    let parent_scale_y = (matrix_d.c / rx).hypot(matrix_d.d / ry);
                    sx *= parent_scale_x;
                    sy *= parent_scale_y;
                }
                world = Matrix2D {
                    a: sx * local.a,
                    b: sy * local.b,
                    c: sx * local.c,
                    d: sy * local.d,
                    tx: saved_tx,
                    ty: saved_ty,
                };
            }
            WorldTransform::D2 { matrix: world, root_scale }
        }
        WorldTransform::D3 { matrix, camera } => {
            let local = Matrix4::from_transform(position, evaluated_cast.rotation, evaluated_cast.scale);
            let mut world = matrix.multiply(local);
            if rotation_mode != 0 {
                // `chusanApp.exe` `SrLayer::CombineMatrix:0xacf5da..0xacf664`:
                let (tx, ty, tz) = (world.0[0][3], world.0[1][3], world.0[2][3]);
                match rotation_mode {
                    rotation_inherit_mode::PARENT_INVERSE => {
                        if let Some(inverse_p) = matrix.inverse_affine() {
                            world = world.multiply(inverse_p);
                        }
                    }
                    rotation_inherit_mode::UNCHANGED_FIRST..=rotation_inherit_mode::UNCHANGED_LAST => {}
                    _ => {
                        // Mode 1 (and default 6/7): camera-facing 3D billboard (`0x90701`).
                        // `inv(P) * (P * L) = L`, then `inverse_view_rotation * L`.
                        world = camera.inverse_view_rotation.multiply(local);
                    }
                }
                world.0[0][3] = tx;
                world.0[1][3] = ty;
                world.0[2][3] = tz;
            }
            WorldTransform::D3 { matrix: world, camera }
        }
    }
}

/// Renders one SurfRide layer onto `framebuffer` mapped from the scene's virtual resolution (`1920x1080`)
/// into `viewport = [vx, vy, vw, vh]` in framebuffer pixels.
#[expect(clippy::too_many_arguments, reason = "SurfRide render context")]
pub fn render_layer(
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    scene_size: [f32; 2],
    layer: &SurfRideLayer,
    animation_name: Option<&str>,
    frame: f32,
    viewport: [f32; 4],
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    render_layer_with_overlay(
        framebuffer,
        project,
        scene_size,
        layer,
        animation_name,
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
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    scene_size: [f32; 2],
    layer: &SurfRideLayer,
    animation_name: Option<&str>,
    frame: f32,
    overlay_animation: Option<(&str, f32)>,
    viewport: [f32; 4],
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    let mut stack: Vec<(&str, f32)> = Vec::with_capacity(2);
    if let Some(animation_name) = animation_name {
        stack.push((animation_name, frame));
    }
    if let Some((oname, oframe)) = overlay_animation {
        stack.push((oname, oframe));
    }
    render_layer_stacked(framebuffer, project, scene_size, layer, &stack, viewport, resolver, overrides, text_slots);
}

/// Renders one SurfRide layer evaluating an ordered stack of concurrent animations
/// (`chusanApp.exe:0xbb9910`), where later animations override tracks touched by earlier ones.
#[expect(clippy::too_many_arguments, reason = "SurfRide render context with stacked animations")]
pub fn render_layer_stacked(
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    scene_size: [f32; 2],
    layer: &SurfRideLayer,
    animations: &[(&str, f32)],
    viewport: [f32; 4],
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    let mut resolved: Vec<(&SurfRideAnimation, f32)> = Vec::with_capacity(animations.len());
    for &(aname, aframe) in animations {
        let (a, f) = resolve_chained_animation(layer, Some(aname), aframe);
        if let Some(animation) = a {
            resolved.push((animation, f));
        }
    }

    let scene_info = find_scene_for_layer(project, layer);
    let camera = scene_info.map_or_else(SurfRideCamera::default, |(scene, _)| scene.active_camera());
    let root_transform = root_transform_for_layer(layer, camera, scene_size, viewport);

    // Automatically evaluate any scene stencil mask layers (`LAYR` tag 35 bitset) targeting this layer.
    let primary_request = animations.first().copied();
    let mut mask = MaskRegion::default();
    if !overrides.disable_masks
        && let Some((scene, layer_index)) = scene_info
    {
        for mask_index in scene.mask_layers_for(layer_index) {
            let mlayer = &scene.layers[mask_index];
            let (material_animation, material_frame) = primary_request
                .and_then(|(n, fr)| {
                    let (a, f) = resolve_chained_animation(mlayer, Some(n), fr);
                    a.map(|animation| (Some(animation), f))
                })
                .unwrap_or_else(|| (mlayer.animations.first(), 0.0));
            let m_root = root_transform_for_layer(mlayer, camera, scene_size, viewport);
            let sub = collect_mask_layer_quads(mlayer, material_animation, material_frame, m_root, overrides, None);
            if sub.active {
                mask.active = true;
                mask.quads.extend(sub.quads);
            }
        }
    }

    render_layer_inner(
        framebuffer,
        project,
        scene_size,
        viewport,
        layer,
        &resolved,
        root_transform,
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

fn apply_animation_tracks(layer: &SurfRideLayer, evaluations: &mut [EvaluatedCast], animation: &SurfRideAnimation, frame: f32) {
    // SurfRide TRK vertex color tracks (13..=16) are `[TL, TR, BL, BR]`,
    // while static CIMG/CSLI/CNUM `vertex_colors` are stored in `[TL, BL, TR, BR]` order.
    const TRACK_VC_TO_COLOR_IMAGE: [usize; 4] = [0, 2, 1, 3];
    for motion in &animation.motions {
        let Ok(ci) = usize::try_from(motion.cast_index) else { continue };
        let Some(evaluated_cast) = evaluations.get_mut(ci) else { continue };
        let static_vertex_colors = match &layer.casts[ci].data {
            SurfRideCastData::Image(image) => image.vertex_colors,
            SurfRideCastData::Slice(slice_data) => slice_data.vertex_colors,
            SurfRideCastData::Number(number) => number.vertex_colors,
            _ => [[1.0; 4]; 4],
        };
        let mut alpha_override: Option<f32> = None;
        let mut illumination_alpha_override: Option<f32> = None;
        for track in &motion.tracks {
            if matches!(track.kind, SurfRideTrackKind::CropIndex0 | SurfRideTrackKind::CropIndex1) {
                let Some(crop_evaluated) = evaluate_crop_track(track, frame) else { continue };
                match (track.kind, crop_evaluated) {
                    (SurfRideTrackKind::CropIndex0, CropEvaluated::Discrete(v)) => {
                        evaluated_cast.crop_index0 = Some(v);
                        evaluated_cast.crop_lerp0 = None;
                    }
                    (SurfRideTrackKind::CropIndex0, CropEvaluated::Lerp(i0, i1, t)) => {
                        evaluated_cast.crop_index0 = Some(i0);
                        evaluated_cast.crop_lerp0 = Some((i0, i1, t));
                    }
                    (SurfRideTrackKind::CropIndex1, CropEvaluated::Discrete(v)) => {
                        evaluated_cast.crop_index1 = Some(v);
                        evaluated_cast.crop_lerp1 = None;
                    }
                    (SurfRideTrackKind::CropIndex1, CropEvaluated::Lerp(i0, i1, t)) => {
                        evaluated_cast.crop_index1 = Some(i0);
                        evaluated_cast.crop_lerp1 = Some((i0, i1, t));
                    }
                    _ => {}
                }
                continue;
            }
            let Some(value) = evaluate_track(track, frame) else { continue };
            match (track.kind, value) {
                (SurfRideTrackKind::PositionX, SurfRideKeyValue::Float(v)) => evaluated_cast.position[0] = v,
                (SurfRideTrackKind::PositionY, SurfRideKeyValue::Float(v)) => evaluated_cast.position[1] = v,
                (SurfRideTrackKind::PositionZ, SurfRideKeyValue::Float(v)) => evaluated_cast.position[2] = v,
                (SurfRideTrackKind::RotationX, SurfRideKeyValue::Float(v)) => evaluated_cast.rotation[0] = v,
                (SurfRideTrackKind::RotationY, SurfRideKeyValue::Float(v)) => evaluated_cast.rotation[1] = v,
                (SurfRideTrackKind::RotationZ, SurfRideKeyValue::Float(v)) => evaluated_cast.rotation[2] = v,
                (SurfRideTrackKind::ScaleX, SurfRideKeyValue::Float(v)) => evaluated_cast.scale[0] = v,
                (SurfRideTrackKind::ScaleY, SurfRideKeyValue::Float(v)) => evaluated_cast.scale[1] = v,
                (SurfRideTrackKind::ScaleZ, SurfRideKeyValue::Float(v)) => evaluated_cast.scale[2] = v,
                (SurfRideTrackKind::MaterialColor, SurfRideKeyValue::Color(c)) => evaluated_cast.color = c,
                (SurfRideTrackKind::IlluminationColor, SurfRideKeyValue::Color(c)) => evaluated_cast.illumination_color = c,
                (SurfRideTrackKind::Visible, SurfRideKeyValue::Int(v)) => evaluated_cast.visible = v != 0,
                (SurfRideTrackKind::Visible, SurfRideKeyValue::Float(v)) => evaluated_cast.visible = v >= 0.5,
                (SurfRideTrackKind::Width, SurfRideKeyValue::Float(v)) => evaluated_cast.width_override = Some(v),
                (SurfRideTrackKind::Height, SurfRideKeyValue::Float(v)) => evaluated_cast.height_override = Some(v),
                (SurfRideTrackKind::Alpha, SurfRideKeyValue::Float(v)) => alpha_override = Some(v.clamp(0.0, 1.0)),
                (SurfRideTrackKind::IlluminationAlpha, SurfRideKeyValue::Float(v)) => illumination_alpha_override = Some(v.clamp(0.0, 1.0)),
                (SurfRideTrackKind::ReferenceFrame, SurfRideKeyValue::Float(v)) => evaluated_cast.reference_frame = Some(v),
                (SurfRideTrackKind::ReferenceFrame, SurfRideKeyValue::Int(v)) => evaluated_cast.reference_frame = Some(v as f32),
                (SurfRideTrackKind::VertexColor(vi), SurfRideKeyValue::Color(c)) if vi < 4 => {
                    let vc = evaluated_cast.vertex_colors.get_or_insert(static_vertex_colors);
                    vc[TRACK_VC_TO_COLOR_IMAGE[vi as usize]] = c;
                }
                _ => {}
            }
        }
        if let Some(a) = alpha_override {
            evaluated_cast.color[3] = a;
        }
        if let Some(ia) = illumination_alpha_override {
            evaluated_cast.illumination_color[3] = ia;
        }
    }
}

fn build_evaluations(
    layer: &SurfRideLayer,
    animations: &[(&SurfRideAnimation, f32)],
    scope: Option<&str>,
    overrides: &SurfRideOverrides<'_>,
) -> Vec<EvaluatedCast> {
    let mut evaluations: Vec<EvaluatedCast> = layer
        .casts
        .iter()
        .map(|c| EvaluatedCast {
            position: c.transform.position,
            rotation: c.transform.rotation,
            scale: c.transform.scale,
            visible: c.transform.visible,
            color: c.transform.color,
            illumination_color: c.transform.illumination,
            width_override: None,
            height_override: None,
            crop_index0: None,
            crop_index1: None,
            crop_lerp0: None,
            crop_lerp1: None,
            reference_frame: None,
            vertex_colors: None,
        })
        .collect();

    for &(animation, frame) in animations {
        apply_animation_tracks(layer, &mut evaluations, animation, frame);
    }

    for (ci, cast) in layer.casts.iter().enumerate() {
        let evaluated_cast = &mut evaluations[ci];
        if let Some(scope_name) = scope {
            if let Some(&v) = get_scoped(&overrides.scoped_visible, scope_name, &cast.name) {
                evaluated_cast.visible = v;
            }
            if let Some(&c) = get_scoped(&overrides.scoped_crop_index0, scope_name, &cast.name) {
                evaluated_cast.crop_index0 = Some(c);
                evaluated_cast.crop_lerp0 = None;
            }
            if let Some(&color) = get_scoped(&overrides.scoped_color, scope_name, &cast.name) {
                evaluated_cast.color = color;
            }
        }
        if let Some(&v) = overrides.visible.get(&cast.name) {
            evaluated_cast.visible = v;
        }
        if let Some(&c) = overrides.crop_index0.get(&cast.name) {
            evaluated_cast.crop_index0 = Some(c);
            evaluated_cast.crop_lerp0 = None;
        }
        if let Some(&c) = overrides.crop_index1.get(&cast.name) {
            evaluated_cast.crop_index1 = Some(c);
            evaluated_cast.crop_lerp1 = None;
        }
        if let Some(&color) = overrides.color.get(&cast.name) {
            evaluated_cast.color = color;
        }
        if let Some(&offset) = overrides.position_offset.get(&cast.name) {
            evaluated_cast.position[0] += offset[0];
            evaluated_cast.position[1] += offset[1];
        }
        if let Some(&w) = overrides.width.get(&cast.name) {
            evaluated_cast.width_override = Some(w);
        }
    }

    evaluations
}

#[expect(clippy::too_many_arguments, reason = "recursive SurfRide layer render state")]
fn render_layer_inner(
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    scene_size: [f32; 2],
    viewport: [f32; 4],
    layer: &SurfRideLayer,
    animations: &[(&SurfRideAnimation, f32)],
    parent_transform: WorldTransform,
    parent_color: [f32; 4],
    parent_illumination: [f32; 4],
    parent_visible: bool,
    mask: &MaskRegion,
    scope: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
    depth: u8,
) {
    if depth > MAXIMUM_REFERENCE_DEPTH || layer.is_mask() || layer.casts.is_empty() {
        return;
    }

    let evaluations = build_evaluations(layer, animations, scope, overrides);
    let mut sibling_mask = mask.clone();

    let mut current = 0i32;
    let mut guard = 0usize;
    while current >= 0 && (current as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let index = current as usize;
        walk_cast(
            framebuffer,
            project,
            scene_size,
            viewport,
            layer,
            &evaluations,
            index,
            parent_transform,
            parent_color,
            parent_illumination,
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
        current = layer.casts[index].next_sibling;
    }
}

#[expect(clippy::too_many_arguments, reason = "recursive SurfRide cast traversal")]
fn walk_cast(
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    scene_size: [f32; 2],
    viewport: [f32; 4],
    layer: &SurfRideLayer,
    evaluations: &[EvaluatedCast],
    index: usize,
    parent_transform: WorldTransform,
    parent_color: [f32; 4],
    parent_illumination: [f32; 4],
    parent_visible: bool,
    parent_crop0: Option<i32>,
    parent_crop_lerp0: Option<(i32, i32, f32)>,
    parent_crop1: Option<i32>,
    parent_crop_lerp1: Option<(i32, i32, f32)>,
    parent_slice: Option<(&SurfRideSliceData, &EvaluatedCast)>,
    sibling_mask: &mut MaskRegion,
    scope: Option<&str>,
    parent_name: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
    depth: u8,
) {
    let cast = &layer.casts[index];
    let evaluated_cast = &evaluations[index];

    let world_visible = if cast.inherits_display() {
        parent_visible && evaluated_cast.visible
    } else {
        evaluated_cast.visible
    };

    let world_color = if cast.inherits_material_color() {
        std::array::from_fn(|i| (parent_color[i] * evaluated_cast.color[i]).clamp(0.0, 1.0))
    } else {
        evaluated_cast.color.map(|c| c.clamp(0.0, 1.0))
    };

    // Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf697 -> 0x602b80`):
    // saturating RGBA addition when `NODE` bit 19 (`0x80000`) is set.
    let world_illumination = if cast.inherits_illumination_color() {
        std::array::from_fn(|i| (parent_illumination[i] + evaluated_cast.illumination_color[i]).clamp(0.0, 1.0))
    } else {
        evaluated_cast.illumination_color.map(|c| c.clamp(0.0, 1.0))
    };

    // Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf6c9` / `0xacf6e1`):
    // `NODE` bit 20 (`0x100000`) inherits parent's crop index 0; bit 21 (`0x200000`) inherits crop index 1.
    let (effective_crop0, effective_crop_lerp0) = if cast.inherits_crop0() && parent_crop0.is_some() {
        (parent_crop0, parent_crop_lerp0)
    } else {
        let own = evaluated_cast.crop_index0.or(match &cast.data {
            SurfRideCastData::Image(image) => Some(image.crop_index0),
            _ => None,
        });
        (own, evaluated_cast.crop_lerp0)
    };
    let (effective_crop1, effective_crop_lerp1) = if cast.inherits_crop1() && parent_crop1.is_some() {
        (parent_crop1, parent_crop_lerp1)
    } else {
        let own = evaluated_cast.crop_index1.or(match &cast.data {
            SurfRideCastData::Image(image) => Some(image.crop_index1),
            _ => None,
        });
        (own, evaluated_cast.crop_lerp1)
    };

    let slice_offset = parent_slice
        .and_then(|(slice_data, parent_evaluated)| slice_cell_center(slice_data, parent_evaluated, cast.attach_slice_index, parent_transform.is_3d()))
        .unwrap_or([0.0, 0.0]);
    let world_transform = compose_world_transform(parent_transform, cast, evaluated_cast, slice_offset);

    if world_visible && world_color[3] > MINIMUM_VISIBLE_ALPHA && cast.is_display_enabled() {
        match &cast.data {
            SurfRideCastData::Null => {}
            SurfRideCastData::Image(image) => {
                draw_image_cast(
                    framebuffer,
                    project,
                    cast,
                    evaluated_cast,
                    effective_crop0,
                    effective_crop_lerp0,
                    effective_crop1,
                    effective_crop_lerp1,
                    image,
                    world_transform,
                    world_color,
                    world_illumination,
                    sibling_mask,
                    scope,
                    resolver,
                    overrides,
                    text_slots,
                );
            }
            SurfRideCastData::Slice(slice_data) => {
                draw_slice_cast(
                    framebuffer,
                    project,
                    cast,
                    evaluated_cast,
                    slice_data,
                    world_transform,
                    world_color,
                    world_illumination,
                    sibling_mask,
                    resolver,
                );
            }
            SurfRideCastData::Number(number) => {
                draw_number_cast(
                    framebuffer,
                    project,
                    cast,
                    evaluated_cast,
                    number,
                    world_transform,
                    world_color,
                    world_illumination,
                    sibling_mask,
                    scope,
                    parent_name,
                    resolver,
                    overrides,
                );
            }
            SurfRideCastData::Reference(reference_data) => {
                let target = if reference_data.scene_name.is_empty() || reference_data.scene_name == project.name {
                    Some(project)
                } else {
                    resolver.resolve_project(&reference_data.scene_name).or(Some(project))
                };
                if let Some(target_project) = target
                    && let Some((sub_scene, sub_layer)) = target_project.find_layer(&reference_data.layer_name)
                {
                    let (sub_animation, sub_frame) = if let Some((animation_name, fr)) = overrides.reference_animations.get(&cast.name) {
                        resolve_chained_animation(sub_layer, Some(animation_name.as_str()), *fr)
                    } else {
                        let base_animation = if reference_data.animation_name.is_empty() {
                            sub_layer.animations.get(usize::from(reference_data.animation_index)).map(|a| a.name.as_str())
                        } else {
                            Some(reference_data.animation_name.as_str())
                        };
                        resolve_chained_animation(sub_layer, base_animation, evaluated_cast.reference_frame.unwrap_or(reference_data.frame))
                    };

                    // Sibling mask `CRFD` (e.g. `REF_Avatar_Mask` -> `L_Mask_UpperBody`) updates
                    // `sibling_mask` so subsequent sibling casts under the same parent are clipped.
                    if sub_layer.is_mask() {
                        if !overrides.disable_masks {
                            let sub_mask = collect_mask_layer_quads(
                                sub_layer,
                                sub_animation,
                                sub_frame,
                                world_transform,
                                overrides,
                                Some(cast.name.as_str()),
                            );
                            if sub_mask.active {
                                sibling_mask.active = true;
                                sibling_mask.quads.extend(sub_mask.quads);
                            }
                        }
                    } else {
                        let mut sub_animations: Vec<(&SurfRideAnimation, f32)> = Vec::with_capacity(EXPECTED_REFERENCE_ANIMATIONS);
                        if let Some(a) = sub_animation {
                            sub_animations.push((a, sub_frame));
                        }
                        if let Some((animation_name, fr)) = overrides.reference_overlay_animations.get(&cast.name) {
                            let (animation, of) = resolve_chained_animation(sub_layer, Some(animation_name.as_str()), *fr);
                            if let Some(a) = animation {
                                sub_animations.push((a, of));
                            }
                        }
                        if let Some(extras) = overrides.reference_extra_animations.get(&cast.name) {
                            for (animation_name, fr) in extras {
                                let (animation, ef) = resolve_chained_animation(sub_layer, Some(animation_name.as_str()), *fr);
                                if let Some(a) = animation {
                                    sub_animations.push((a, ef));
                                }
                            }
                        }
                        let sub_scene_size = [sub_scene.width, sub_scene.height];
                        let sub_transform = match (world_transform, sub_layer.is_3d()) {
                            (WorldTransform::D2 { matrix: m2, .. }, true) => {
                                // Transition from 2D parent into a 3D referenced layer.
                                let mut camera = Camera3D::from_surfride(sub_scene.active_camera(), sub_scene_size, viewport);
                                let cx = viewport[0] + viewport[2] * 0.5;
                                let cy = viewport[1] + viewport[3] * 0.5;
                                let anchor = m2.transform_point(0.0, 0.0);
                                let sx = viewport[2] / scene_size[0].max(1.0);
                                let sy = viewport[3] / scene_size[1].max(1.0);
                                camera.offset_px = [anchor[0] - cx, anchor[1] - cy];
                                camera.scale_2d = [(m2.a / sx.max(MINIMUM_VIEWPORT_SCALE)).abs().max(MINIMUM_EMBEDDED_LAYER_SCALE), (m2.d / sy.max(MINIMUM_VIEWPORT_SCALE)).abs().max(MINIMUM_EMBEDDED_LAYER_SCALE)];
                                WorldTransform::D3 { matrix: Matrix4::identity(), camera }
                            }
                            (WorldTransform::D3 { matrix, camera }, false) => {
                                // Transition from 3D parent into a 2D referenced layer.
                                let w = matrix.transform_vector4([0.0, 0.0, 0.0, 1.0]);
                                let p = camera.project([w[0], w[1], w[2]]).unwrap_or([
                                    viewport[0] + viewport[2] * 0.5,
                                    viewport[1] + viewport[3] * 0.5,
                                    1.0,
                                ]);
                                let sx = viewport[2] / sub_scene_size[0].max(1.0);
                                let sy = viewport[3] / sub_scene_size[1].max(1.0);
                                WorldTransform::D2 {
                                    matrix: Matrix2D { a: sx, b: 0.0, c: 0.0, d: sy, tx: p[0], ty: p[1] },
                                    root_scale: [sx, sy],
                                }
                            }
                            (x, _) => x,
                        };
                        let compound_scope = parent_name.map(|pn| format!("{pn}/{}", cast.name));
                        let sub_scope = compound_scope.as_deref().unwrap_or(cast.name.as_str());
                        render_layer_inner(
                            framebuffer,
                            target_project,
                            sub_scene_size,
                            viewport,
                            sub_layer,
                            &sub_animations,
                            sub_transform,
                            world_color,
                            world_illumination,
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
            SurfRideCastData::Text(text_data) => {
                let text = overrides
                    .texts
                    .get(&cast.name)
                    .cloned()
                    .unwrap_or_else(|| text_data.default_text.clone());
                if !text.is_empty()
                    && let Some(p) = world_transform.project_local(0.0, 0.0)
                {
                    let (sx, sy) = match world_transform {
                        WorldTransform::D2 { matrix: m, .. } => (m.a.abs(), m.d.abs()),
                        WorldTransform::D3 { .. } => (
                            viewport[2] / scene_size[0].max(1.0),
                            viewport[3] / scene_size[1].max(1.0),
                        ),
                    };
                    let (align, valign) = decode_text_flags(text_data.flags);
                    let font_point_size = usize::try_from(text_data.font_index)
                        .ok()
                        .and_then(|i| project.fonts.get(i))
                        .and_then(super::model::SurfRideFont::point_size);
                    text_slots.push(SurfRideTextSlot {
                        cast_name: cast.name.clone(),
                        text,
                        rectangle: [p[0], p[1], STANDALONE_TEXT_WIDTH * sx, STANDALONE_TEXT_HEIGHT * sy],
                        color: world_color,
                        align,
                        valign,
                        font_point_size,
                        font_scale_x: text_data.scale[0].max(MINIMUM_FONT_SCALE),
                        font_scale: text_data.scale[1].max(MINIMUM_FONT_SCALE),
                        cast_scale: [sx, sy],
                        font_parameter: cast.font_parameter,
                        rendered_by_rfo: false,
                    });
                }
            }
        }
    }

    // Recurse into children with a fresh child-scoped mask initialized from the inherited mask.
    let next_slice = match &cast.data {
        SurfRideCastData::Slice(slice_data) => Some((slice_data, evaluated_cast)),
        _ => None,
    };
    let mut child_mask = sibling_mask.clone();
    let mut child = cast.first_child;
    let mut guard = 0usize;
    while child >= 0 && (child as usize) < layer.casts.len() && guard < layer.casts.len() {
        guard += 1;
        let child_index = child as usize;
        walk_cast(
            framebuffer,
            project,
            scene_size,
            viewport,
            layer,
            evaluations,
            child_index,
            world_transform,
            world_color,
            world_illumination,
            world_visible,
            effective_crop0,
            effective_crop_lerp0,
            effective_crop1,
            effective_crop_lerp1,
            next_slice,
            &mut child_mask,
            scope,
            Some(cast.name.as_str()),
            resolver,
            overrides,
            text_slots,
            depth,
        );
        child = layer.casts[child_index].next_sibling;
    }
}

#[expect(clippy::too_many_arguments, reason = "SurfRide CIMG draw parameters")]
fn draw_image_cast(
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    cast: &SurfRideCast,
    evaluated_cast: &EvaluatedCast,
    effective_crop0: Option<i32>,
    effective_crop_lerp0: Option<(i32, i32, f32)>,
    effective_crop1: Option<i32>,
    effective_crop_lerp1: Option<(i32, i32, f32)>,
    image: &SurfRideImageData,
    world_transform: WorldTransform,
    world_color: [f32; 4],
    world_illumination: [f32; 4],
    mask: &MaskRegion,
    scope: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
    text_slots: &mut Vec<SurfRideTextSlot>,
) {
    let w = evaluated_cast.width_override.unwrap_or(image.width);
    let h = evaluated_cast.height_override.unwrap_or(image.height);
    if w <= 0.0 || h <= 0.0 {
        return;
    }

    let pivot_x = match evaluated_cast.width_override {
        Some(ow) if image.width > 0.0 => image.pivot[0] * (ow / image.width),
        _ => image.pivot[0],
    };
    let pivot_y = match evaluated_cast.height_override {
        Some(oh) if image.height > 0.0 => image.pivot[1] * (oh / image.height),
        _ => image.pivot[1],
    };
    let x0 = -pivot_x;
    let y0 = -pivot_y;

    // Text-placeholder `CIMG`: emit a screen-space `SurfRideTextSlot` carrying `FontParamData`.
    if image.is_text_placeholder() {
        let maybe_text = overrides
            .texts
            .get(&cast.name)
            .cloned()
            .or_else(|| image.text.as_ref().map(|t| t.default_text.clone()));
        if let Some(text) = maybe_text
            && !text.is_empty()
            && let (Some(top_left), Some(bottom_right)) = (
                world_transform.project_local(x0, y0),
                world_transform.project_local(x0 + w, y0 + h),
            )
        {
            let rx0 = top_left[0].min(bottom_right[0]);
            let ry0 = top_left[1].min(bottom_right[1]);
            let rw = (bottom_right[0] - top_left[0]).abs();
            let rh = (bottom_right[1] - top_left[1]).abs();
            // Decode H/V alignment directly from `TEXT.flags` (tag 120) matching `chusanApp.exe`
            // `SrTextCast` (`0xad7080..0xad7344`), falling back to `CIMG.pivot_type` only when
            // no `TEXT` sub-chunk is attached.
            let (align, valign) = if let Some(t) = image.text.as_ref() {
                decode_text_flags(t.flags)
            } else {
                match image.pivot_type {
                    pivot_type::TOP_LEFT => (TextSlotAlign::Left, TextSlotVAlign::Top),
                    pivot_type::TOP_CENTER => (TextSlotAlign::Center, TextSlotVAlign::Top),
                    pivot_type::TOP_RIGHT => (TextSlotAlign::Right, TextSlotVAlign::Top),
                    pivot_type::MIDDLE_CENTER => (TextSlotAlign::Center, TextSlotVAlign::Middle),
                    pivot_type::MIDDLE_RIGHT => (TextSlotAlign::Right, TextSlotVAlign::Middle),
                    pivot_type::BOTTOM_LEFT => (TextSlotAlign::Left, TextSlotVAlign::Bottom),
                    pivot_type::BOTTOM_CENTER => (TextSlotAlign::Center, TextSlotVAlign::Bottom),
                    pivot_type::BOTTOM_RIGHT => (TextSlotAlign::Right, TextSlotVAlign::Bottom),
                    _ => (TextSlotAlign::Left, TextSlotVAlign::Middle),
                }
            };
            let font_point_size = image
                .text
                .as_ref()
                .and_then(|t| usize::try_from(t.font_index).ok())
                .and_then(|i| project.fonts.get(i))
                .and_then(super::model::SurfRideFont::point_size);
            let font_scale_x = image.text.as_ref().map_or(1.0, |t| t.scale[0].max(MINIMUM_FONT_SCALE));
            let font_scale = image.text.as_ref().map_or(1.0, |t| t.scale[1].max(MINIMUM_FONT_SCALE));
            let cast_scale = [rw / w.max(1.0), rh / h.max(1.0)];
            text_slots.push(SurfRideTextSlot {
                cast_name: cast.name.clone(),
                text,
                rectangle: [rx0, ry0, rw, rh],
                color: world_color,
                align,
                valign,
                font_point_size,
                font_scale_x,
                font_scale,
                cast_scale,
                font_parameter: cast.font_parameter,
                rendered_by_rfo: false,
            });
        }
        return;
    }

    // Optional horizontal fill clip (`0.0..=1.0`, used for `C_gauge_body_00`).
    let fill_x = overrides.fill_ratio_x.get(&cast.name).copied().unwrap_or(1.0).clamp(0.0, 1.0);
    if fill_x <= MINIMUM_FILL_RATIO {
        return;
    }
    let effective_width = w * fill_x;

    let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
        world_transform.project_local(x0, y0),
        world_transform.project_local(x0 + effective_width, y0),
        world_transform.project_local(x0 + effective_width, y0 + h),
        world_transform.project_local(x0, y0 + h),
    ) else {
        return;
    };
    let points = [p0, p1, p2, p3];
    let is_3d = world_transform.is_3d();

    let Some((blend, extended_multiplier)) = resolve_blend_and_extended(image.blend_mode(), cast.extended_parameter, &cast.name) else {
        return;
    };
    let raw_vertex_colors = evaluated_cast.vertex_colors.unwrap_or(image.vertex_colors);
    // SurfRide stores CIMG vertex colors in `[TL, BL, TR, BR]` order; map to clockwise `[TL, TR, BR, BL]`.
    let vertex_colors = [raw_vertex_colors[0], raw_vertex_colors[2], raw_vertex_colors[3], raw_vertex_colors[1]];
    let colors: [[f32; 4]; 4] = std::array::from_fn(|i| {
        std::array::from_fn(|ch| (world_color[ch] * vertex_colors[i][ch] * extended_multiplier[ch]).clamp(0.0, 1.0))
    });
    let flip_x = image.flip_x();
    let flip_y = image.flip_y();

    // Resolve optional secondary mask/combine crop (`crops1`), supporting continuous UV crop lerp.
    let mut active_c1: Option<(&str, [f32; 4])> = None;
    if !image.crops1.is_empty() {
        if let Some((i0, i1, t)) = effective_crop_lerp1 {
            if let (Ok(u0), Ok(u1)) = (usize::try_from(i0), usize::try_from(i1))
                && let (Some(&r0), Some(&r1)) = (image.crops1.get(u0), image.crops1.get(u1))
            {
                if r0.texture_index < 0 || r0.crop_index < 0 {
                    return;
                }
                active_c1 = resolve_lerped_crop(project, r0, r1, t);
            }
        } else {
            let c1i = effective_crop1.unwrap_or(image.crop_index1);
            if c1i >= 0
                && let Some(c1_reference) = image.crops1.get(c1i as usize)
            {
                if c1_reference.texture_index < 0 || c1_reference.crop_index < 0 {
                    return;
                }
                active_c1 = project.resolve_crop(*c1_reference);
            }
        }
    }

    let illumination_active = (world_illumination[0] + world_illumination[1] + world_illumination[2]) > MINIMUM_ILLUMINATION_SUM;
    let illumination_color = [
        (world_illumination[0] * extended_multiplier[0]).clamp(0.0, 1.0),
        (world_illumination[1] * extended_multiplier[1]).clamp(0.0, 1.0),
        (world_illumination[2] * extended_multiplier[2]).clamp(0.0, 1.0),
        (world_color[3] * extended_multiplier[3]).clamp(0.0, 1.0),
    ];

    // 1. Check scoped or global runtime texture override (Frame, Nameplate, Trophy, Character, Skill, Jacket).
    let texture_override = scope
        .and_then(|scope_name| get_scoped(&overrides.scoped_textures, scope_name, &cast.name))
        .or_else(|| overrides.textures.get(&cast.name));
    if let Some(texture_override) = texture_override {
        let crop_index = effective_crop0.unwrap_or(image.crop_index0);
        let (sx, sy, sw, sh) = texture_override
            .source
            .or_else(|| placeholder_crop_on(project, image, crop_index, texture_override.texture))
            .unwrap_or((0.0, 0.0, texture_override.texture.width as f32, texture_override.texture.height as f32));
        emit_textured_quad(framebuffer, points, is_3d, texture_override.texture, (sx, sy, sw * fill_x, sh), colors, blend, flip_x, flip_y, mask);
        if illumination_active {
            emit_textured_quad(
                framebuffer,
                points,
                is_3d,
                texture_override.texture,
                (sx, sy, sw * fill_x, sh),
                [illumination_color; 4],
                BlendMode::Additive,
                flip_x,
                flip_y,
                mask,
            );
        }
        return;
    }

    // 2. Otherwise resolve crop from `CREF`, supporting continuous UV crop-rect interpolation.
    if image.crops0.is_empty() {
        emit_solid_quad(framebuffer, points, colors, blend, mask);
        return;
    }

    let max_c0 = image.crops0.len().saturating_sub(1) as i32;
    let resolved_c0 = if let Some((i0, i1, t)) = effective_crop_lerp0 {
        let r0 = image.crops0[i0.clamp(0, max_c0) as usize];
        let r1 = image.crops0[i1.clamp(0, max_c0) as usize];
        if r0.texture_index < 0 || r0.crop_index < 0 {
            emit_solid_quad(framebuffer, points, colors, blend, mask);
            return;
        }
        resolve_lerped_crop(project, r0, r1, t)
    } else {
        let ci = effective_crop0.unwrap_or(image.crop_index0).clamp(0, max_c0) as usize;
        let crop_reference = image.crops0[ci];
        if crop_reference.texture_index < 0 || crop_reference.crop_index < 0 {
            emit_solid_quad(framebuffer, points, colors, blend, mask);
            return;
        }
        project.resolve_crop(crop_reference)
    };
    if let Some((texture_name, c0_rectangle)) = resolved_c0 {
        if let Some((t1_name, c1_rectangle)) = active_c1 {
            if let (Some(texture0), Some(texture1)) =
                (resolver.resolve_texture(texture_name), resolver.resolve_texture(t1_name))
            {
                let additive = blend == BlendMode::Additive;
                let shade = match image.crop1_blend {
                    crop1_blend_mode::MULTIPLY => gpui::MeshShade::TexturedDualMultiply,
                    crop1_blend_mode::TINT_AND_MASK => {
                        let has_alpha = resolver.resolve_crop_has_alpha(t1_name, c1_rectangle).unwrap_or(true);
                        if has_alpha {
                            gpui::MeshShade::TexturedDualMultiply
                        } else {
                            gpui::MeshShade::TexturedDualTintLumaMask
                        }
                    }
                    _ => {
                        let has_alpha =
                            additive || resolver.resolve_crop_has_alpha(t1_name, c1_rectangle).unwrap_or(true);
                        if has_alpha {
                            gpui::MeshShade::TexturedDualMultiply
                        } else {
                            gpui::MeshShade::TexturedDualLumaMask
                        }
                    }
                };
                emit_dual_textured_quad(
                    framebuffer,
                    points,
                    is_3d,
                    texture0,
                    c0_rectangle,
                    texture1,
                    c1_rectangle,
                    fill_x,
                    colors,
                    blend,
                    shade,
                    flip_x,
                    flip_y,
                    mask,
                );
                if illumination_active {
                    let illumination_shade = match image.crop1_blend {
                        crop1_blend_mode::TINT_AND_MASK => shade,
                        _ => gpui::MeshShade::TexturedDualMultiply,
                    };
                    emit_dual_textured_quad(
                        framebuffer,
                        points,
                        is_3d,
                        texture0,
                        c0_rectangle,
                        texture1,
                        c1_rectangle,
                        fill_x,
                        [illumination_color; 4],
                        BlendMode::Additive,
                        illumination_shade,
                        flip_x,
                        flip_y,
                        mask,
                    );
                }
                return;
            }
            if let Some(masked) = resolver.resolve_masked_crop_mode(
                texture_name,
                c0_rectangle,
                t1_name,
                c1_rectangle,
                blend == BlendMode::Additive,
                image.crop1_blend,
            ) {
                let sw = masked.width as f32 * fill_x;
                let sh = masked.height as f32;
                emit_textured_quad(framebuffer, points, is_3d, &masked, (0.0, 0.0, sw, sh), colors, blend, flip_x, flip_y, mask);
                if illumination_active {
                    emit_textured_quad(
                        framebuffer,
                        points,
                        is_3d,
                        &masked,
                        (0.0, 0.0, sw, sh),
                        [illumination_color; 4],
                        BlendMode::Additive,
                        flip_x,
                        flip_y,
                        mask,
                    );
                }
                return;
            }
        }
        if let Some(texture) = resolver.resolve_texture(texture_name) {
            let [cx0, cy0, cx1, cy1] = c0_rectangle;
            let sw = (cx1 - cx0).max(0.0) * fill_x;
            let sh = (cy1 - cy0).max(0.0);
            if sw > 0.0 && sh > 0.0 {
                emit_textured_quad(framebuffer, points, is_3d, texture, (cx0, cy0, sw, sh), colors, blend, flip_x, flip_y, mask);
                if illumination_active {
                    emit_textured_quad(
                        framebuffer,
                        points,
                        is_3d,
                        texture,
                        (cx0, cy0, sw, sh),
                        [illumination_color; 4],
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
    project: &SurfRideProject,
    r0: SurfRideCropReference,
    r1: SurfRideCropReference,
    t: f32,
) -> Option<(&str, [f32; 4])> {
    let (texture0, rectangle0) = project.resolve_crop(r0)?;
    let Some((_, rectangle1)) = project.resolve_crop(r1) else {
        return Some((texture0, rectangle0));
    };
    let s = 1.0 - t;
    Some((texture0, std::array::from_fn(|i| rectangle0[i] * s + rectangle1[i] * t)))
}

/// The cast's own crop, as a fraction of its placeholder texture, mapped onto `texture`.
fn placeholder_crop_on(
    project: &SurfRideProject,
    image: &SurfRideImageData,
    crop_index: i32,
    texture: &GpuTexture,
) -> Option<(f32, f32, f32, f32)> {
    let index = crop_index.clamp(0, image.crops0.len().saturating_sub(1) as i32) as usize;
    let crop_reference = *image.crops0.get(index).or_else(|| image.crops0.first())?;
    let ti = usize::try_from(crop_reference.texture_index).ok()?;
    let placeholder = project.textures.get(ti)?;
    let (_, [x0, y0, x1, y1]) = project.resolve_crop(crop_reference)?;
    let (pw, ph) = (placeholder.width as f32, placeholder.height as f32);
    if pw <= 0.0 || ph <= 0.0 || x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (tw, th) = (texture.width as f32, texture.height as f32);
    Some((x0 / pw * tw, y0 / ph * th, (x1 - x0) / pw * tw, (y1 - y0) / ph * th))
}

/// Computes `CSLI` column widths and row heights for `(w, h)`.
fn compute_slice_grid(slice_data: &SurfRideSliceData, w: f32, h: f32) -> (usize, usize, [f32; MAXIMUM_SLICES_PER_AXIS], [f32; MAXIMUM_SLICES_PER_AXIS]) {
    let hc = usize::from(slice_data.h_count).clamp(1, MAXIMUM_SLICES_PER_AXIS);
    let vc = usize::from(slice_data.v_count).clamp(1, MAXIMUM_SLICES_PER_AXIS);

    let mut color_w = [0.0f32; MAXIMUM_SLICES_PER_AXIS];
    let mut fixed_w_sum = 0.0f32;
    let mut flex_columns = 0usize;
    for (cx, destination) in color_w.iter_mut().enumerate().take(hc) {
        let fw = slice_data.cells[cx].fixed_width;
        if fw > 0.0 {
            *destination = fw;
            fixed_w_sum += fw;
        } else {
            flex_columns += 1;
        }
    }
    if flex_columns > 0 {
        let remainder = (w - fixed_w_sum).max(0.0) / flex_columns as f32;
        for cw in color_w.iter_mut().take(hc) {
            if *cw <= 0.0 {
                *cw = remainder;
            }
        }
    } else if fixed_w_sum > 0.0 {
        let s = w / fixed_w_sum;
        for cw in color_w.iter_mut().take(hc) {
            *cw *= s;
        }
    }

    let mut row_h = [0.0f32; MAXIMUM_SLICES_PER_AXIS];
    let mut fixed_h_sum = 0.0f32;
    let mut flex_rows = 0usize;
    for (ry, destination) in row_h.iter_mut().enumerate().take(vc) {
        let fh = slice_data.cells[ry * hc].fixed_height;
        if fh > 0.0 {
            *destination = fh;
            fixed_h_sum += fh;
        } else {
            flex_rows += 1;
        }
    }
    if flex_rows > 0 {
        let remainder = (h - fixed_h_sum).max(0.0) / flex_rows as f32;
        for rh in row_h.iter_mut().take(vc) {
            if *rh <= 0.0 {
                *rh = remainder;
            }
        }
    } else if fixed_h_sum > 0.0 {
        let s = h / fixed_h_sum;
        for rh in row_h.iter_mut().take(vc) {
            *rh *= s;
        }
    }

    (hc, vc, color_w, row_h)
}

/// Computes the local offset of `CSLI` slice cell `cell_index`'s center relative to the parent's pivot
/// (`chusanApp.exe:0xacf1a0..0xacf305`).
fn slice_cell_center(slice_data: &SurfRideSliceData, evaluated_cast: &EvaluatedCast, cell_index: i32, is_3d: bool) -> Option<[f32; 2]> {
    let index = usize::try_from(cell_index).ok()?;
    let w = evaluated_cast.width_override.unwrap_or(slice_data.width);
    let h = evaluated_cast.height_override.unwrap_or(slice_data.height);
    let hc = usize::from(slice_data.h_count).clamp(1, MAXIMUM_SLICES_PER_AXIS);
    let vc = usize::from(slice_data.v_count).clamp(1, MAXIMUM_SLICES_PER_AXIS);
    if w <= 0.0 || h <= 0.0 || slice_data.cells.len() < hc * vc || index >= hc * vc {
        return None;
    }
    let (hc, _vc, color_w, row_h) = compute_slice_grid(slice_data, w, h);
    let cx = index % hc;
    let ry = index / hc;
    let x0 = -slice_data.pivot[0] + color_w[..cx].iter().sum::<f32>();
    let y0 = -slice_data.pivot[1] + row_h[..ry].iter().sum::<f32>();
    let cx_mid = x0 + color_w[cx] * 0.5;
    let cy_mid = y0 + row_h[ry] * 0.5;
    Some([cx_mid, if is_3d { -cy_mid } else { cy_mid }])
}

#[expect(clippy::too_many_arguments, reason = "SurfRide CSLI draw parameters")]
fn draw_slice_cast(
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    cast: &SurfRideCast,
    evaluated_cast: &EvaluatedCast,
    slice_data: &SurfRideSliceData,
    world_transform: WorldTransform,
    world_color: [f32; 4],
    world_illumination: [f32; 4],
    mask: &MaskRegion,
    resolver: &dyn SurfRideTextureResolver,
) {
    let w = evaluated_cast.width_override.unwrap_or(slice_data.width);
    let h = evaluated_cast.height_override.unwrap_or(slice_data.height);
    let hc = usize::from(slice_data.h_count).clamp(1, MAXIMUM_SLICES_PER_AXIS);
    let vc = usize::from(slice_data.v_count).clamp(1, MAXIMUM_SLICES_PER_AXIS);
    if w <= 0.0 || h <= 0.0 || slice_data.cells.len() < hc * vc {
        return;
    }

    let (hc, vc, color_w, row_h) = compute_slice_grid(slice_data, w, h);

    let Some((blend, extended_multiplier)) = resolve_blend_and_extended(slice_data.blend_mode(), cast.extended_parameter, &cast.name) else {
        return;
    };
    let raw_vertex_colors = evaluated_cast.vertex_colors.unwrap_or(slice_data.vertex_colors);
    // Corner vertex colors in `[TL, TR, BR, BL]` order for bilinear sampling across cells.
    let c_top_left = raw_vertex_colors[0];
    let c_top_right = raw_vertex_colors[2];
    let c_bottom_right = raw_vertex_colors[3];
    let c_bottom_left = raw_vertex_colors[1];
    let sample_vc = |u: f32, v: f32| -> [f32; 4] {
        std::array::from_fn(|k| {
            let top = c_top_left[k] + (c_top_right[k] - c_top_left[k]) * u;
            let bot = c_bottom_left[k] + (c_bottom_right[k] - c_bottom_left[k]) * u;
            top + (bot - top) * v
        })
    };
    let illumination_active = (world_illumination[0] + world_illumination[1] + world_illumination[2]) > MINIMUM_ILLUMINATION_SUM;
    let illumination_color = [
        (world_illumination[0] * extended_multiplier[0]).clamp(0.0, 1.0),
        (world_illumination[1] * extended_multiplier[1]).clamp(0.0, 1.0),
        (world_illumination[2] * extended_multiplier[2]).clamp(0.0, 1.0),
        (world_color[3] * extended_multiplier[3]).clamp(0.0, 1.0),
    ];
    let is_3d = world_transform.is_3d();

    let mut y_current = -slice_data.pivot[1];
    let mut y_acc = 0.0f32;
    for (ry, &ch) in row_h.iter().enumerate().take(vc) {
        let v0 = (y_acc / h).clamp(0.0, 1.0);
        let v1 = ((y_acc + ch) / h).clamp(0.0, 1.0);
        let mut x_current = -slice_data.pivot[0];
        let mut x_acc = 0.0f32;
        for (cx, &cw) in color_w.iter().enumerate().take(hc) {
            let u0 = (x_acc / w).clamp(0.0, 1.0);
            let u1 = ((x_acc + cw) / w).clamp(0.0, 1.0);
            let cell = &slice_data.cells[ry * hc + cx];
            if cw > MINIMUM_SLICE_CELL_SIZE && ch > MINIMUM_SLICE_CELL_SIZE {
                let ci = usize::try_from(cell.crop_index).ok();
                if let Some(crop_reference) = ci.and_then(|i| slice_data.crops.get(i).copied())
                    && let Some((texture_name, [sx0, sy0, sx1, sy1])) = project.resolve_crop(crop_reference)
                    && let Some(texture) = resolver.resolve_texture(texture_name)
                    && let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
                        world_transform.project_local(x_current, y_current),
                        world_transform.project_local(x_current + cw, y_current),
                        world_transform.project_local(x_current + cw, y_current + ch),
                        world_transform.project_local(x_current, y_current + ch),
                    )
                {
                    let points = [p0, p1, p2, p3];
                    let corners = [
                        sample_vc(u0, v0),
                        sample_vc(u1, v0),
                        sample_vc(u1, v1),
                        sample_vc(u0, v1),
                    ];
                    let columns: [[f32; 4]; 4] = std::array::from_fn(|i| {
                        std::array::from_fn(|k| {
                            (world_color[k] * cell.color[k] * corners[i][k] * extended_multiplier[k]).clamp(0.0, 1.0)
                        })
                    });
                    let source = (sx0, sy0, (sx1 - sx0).max(0.0), (sy1 - sy0).max(0.0));
                    emit_textured_quad(framebuffer, points, is_3d, texture, source, columns, blend, false, false, mask);
                    if illumination_active {
                        emit_textured_quad(
                            framebuffer,
                            points,
                            is_3d,
                            texture,
                            source,
                            [illumination_color; 4],
                            BlendMode::Additive,
                            false,
                            false,
                            mask,
                        );
                    }
                }
            }
            x_current += cw;
            x_acc += cw;
        }
        y_current += ch;
        y_acc += ch;
    }
}

#[expect(clippy::too_many_arguments, reason = "SurfRide CNUM draw parameters")]
fn draw_number_cast(
    framebuffer: &mut Framebuffer,
    project: &SurfRideProject,
    cast: &SurfRideCast,
    evaluated_cast: &EvaluatedCast,
    number: &SurfRideNumberData,
    world_transform: WorldTransform,
    world_color: [f32; 4],
    world_illumination: [f32; 4],
    mask: &MaskRegion,
    scope: Option<&str>,
    parent_name: Option<&str>,
    resolver: &dyn SurfRideTextureResolver,
    overrides: &SurfRideOverrides<'_>,
) {
    if number.crops.len() < DIGIT_CROP_COUNT {
        return;
    }
    let value = parent_name
        .and_then(|pn| get_scoped(&overrides.scoped_numbers, pn, &cast.name).copied())
        .or_else(|| scope.and_then(|scope_name| get_scoped(&overrides.scoped_numbers, scope_name, &cast.name).copied()))
        .or_else(|| overrides.numbers.get(&cast.name).copied())
        .unwrap_or_else(|| {
            if (number.flag_count & number_flag::FRACTION_BITS) != 0 && number.fraction_digits > 0 {
                NumberOverride::FixedDecimal {
                    value: number.default_int as f32 + number.default_fraction,
                    fraction_digits: number.fraction_digits,
                }
            } else {
                NumberOverride::Int(u64::from(number.default_int))
            }
        });

    let zero_pad = (number.flag_count & number_flag::ZERO_PAD) != 0;
    let comma_index = if (number.flag_count & number_flag::THOUSANDS_COMMA) != 0 && number.crops.len() >= CROP_COUNT_WITH_COMMA {
        usize::try_from(number.comma_crop).ok().map(|i| {
            if i < number.crops.len() { i } else { number.crops.len() - 1 }
        })
    } else {
        None
    };

    // Build glyph sequence: `(crop_reference, width, height, is_punct)`.
    let mut glyphs: Vec<(SurfRideCropReference, f32, f32, bool)> = Vec::with_capacity(EXPECTED_NUMBER_GLYPHS);
    let push_int_digits = |n: u64, with_comma: Option<usize>, pad_to: usize, out: &mut Vec<(SurfRideCropReference, f32, f32, bool)>| {
        let mut s = n.to_string();
        if pad_to > s.len() {
            s = format!("{n:0pad_to$}");
        }
        let bytes = s.as_bytes();
        for (i, &b) in bytes.iter().enumerate() {
            if let Some(ci) = with_comma
                && i > 0
                && (bytes.len() - i).is_multiple_of(DIGITS_PER_THOUSANDS_GROUP)
                && let Some(&crop_reference) = number.crops.get(ci)
            {
                out.push((crop_reference, number.punctuation_width, number.punctuation_height, true));
            }
            let d = usize::from(b.saturating_sub(b'0')).min(HIGHEST_DIGIT);
            out.push((number.crops[d], number.digit_width, number.digit_height, false));
        }
    };

    let pad_digits = if zero_pad { usize::from(number.max_digits) } else { 0 };
    match value {
        NumberOverride::Int(n) => {
            push_int_digits(n, comma_index, pad_digits, &mut glyphs);
        }
        NumberOverride::SignedInt(n) => {
            let sign_crop = if n < 0 { number.minus_crop } else { number.plus_crop };
            if let Ok(si) = usize::try_from(sign_crop)
                && let Some(&crop_reference) = number.crops.get(si)
            {
                glyphs.push((crop_reference, number.punctuation_width, number.punctuation_height, true));
            }
            push_int_digits(n.unsigned_abs(), comma_index, pad_digits, &mut glyphs);
        }
        NumberOverride::FixedDecimal { value, fraction_digits } => {
            if value < 0.0
                && let Ok(si) = usize::try_from(number.minus_crop)
                && let Some(&crop_reference) = number.crops.get(si)
            {
                glyphs.push((crop_reference, number.punctuation_width, number.punctuation_height, true));
            }
            let scale = DECIMAL_BASE.powi(i32::from(fraction_digits));
            let scaled = (f64::from(value.abs()) * scale).round() as u64;
            let division = scale as u64;
            let int_part = scaled / division.max(1);
            let fraction_part = scaled % division.max(1);
            push_int_digits(int_part, None, 0, &mut glyphs);
            if fraction_digits > 0 {
                if let Ok(di) = usize::try_from(number.dot_crop)
                    && let Some(&crop_reference) = number.crops.get(di)
                {
                    glyphs.push((crop_reference, number.punctuation_width, number.punctuation_height, true));
                }
                let fraction_text = format!("{fraction_part:0width$}", width = usize::from(fraction_digits));
                for &b in fraction_text.as_bytes() {
                    let d = usize::from(b.saturating_sub(b'0')).min(HIGHEST_DIGIT);
                    glyphs.push((number.crops[d], number.digit_width, number.digit_height, false));
                }
            }
        }
    }

    if glyphs.is_empty() {
        return;
    }

    let mut total_width = 0.0f32;
    for (i, &(_, glyph_width, _, is_p)) in glyphs.iter().enumerate() {
        total_width += glyph_width;
        if i + 1 < glyphs.len() {
            let next_p = glyphs[i + 1].3;
            total_width += if is_p || next_p { number.punctuation_spacing } else { number.digit_spacing };
        }
    }

    let box_width = evaluated_cast.width_override.unwrap_or(number.width);
    let box_height = evaluated_cast.height_override.unwrap_or(number.height);
    let x_box0 = -number.pivot[0];
    let y_box0 = -number.pivot[1];

    // SurfRide `CNUM` alignment (`align_flags & 0x0f`): 0 = Left, 4 = Center, 8 = Right.
    let start_x = match number.align_flags & number_align::HORIZONTAL_BITS {
        number_align::LEFT => x_box0,
        number_align::RIGHT => x_box0 + box_width - total_width,
        _ => x_box0 + (box_width - total_width) * 0.5,
    };

    let Some((blend, extended_multiplier)) = resolve_blend_and_extended(number.blend_mode(), cast.extended_parameter, &cast.name) else {
        return;
    };
    let raw_vertex_colors = evaluated_cast.vertex_colors.unwrap_or(number.vertex_colors);
    let vertex_colors = [raw_vertex_colors[0], raw_vertex_colors[2], raw_vertex_colors[3], raw_vertex_colors[1]];
    let colors: [[f32; 4]; 4] = std::array::from_fn(|i| {
        std::array::from_fn(|ch| (world_color[ch] * vertex_colors[i][ch] * extended_multiplier[ch]).clamp(0.0, 1.0))
    });
    let illumination_active = (world_illumination[0] + world_illumination[1] + world_illumination[2]) > MINIMUM_ILLUMINATION_SUM;
    let illumination_color = [
        (world_illumination[0] * extended_multiplier[0]).clamp(0.0, 1.0),
        (world_illumination[1] * extended_multiplier[1]).clamp(0.0, 1.0),
        (world_illumination[2] * extended_multiplier[2]).clamp(0.0, 1.0),
        (world_color[3] * extended_multiplier[3]).clamp(0.0, 1.0),
    ];
    let is_3d = world_transform.is_3d();

    let mut current_x = start_x;
    for (i, &(crop_reference, glyph_width, glyph_height, is_p)) in glyphs.iter().enumerate() {
        if let Some((texture_name, [sx0, sy0, sx1, sy1])) = project.resolve_crop(crop_reference)
            && let Some(texture) = resolver.resolve_texture(texture_name)
        {
            let gy = if is_p { y_box0 + (box_height - glyph_height) } else { y_box0 + (box_height - glyph_height) * 0.5 };
            if let (Some(p0), Some(p1), Some(p2), Some(p3)) = (
                world_transform.project_local(current_x, gy),
                world_transform.project_local(current_x + glyph_width, gy),
                world_transform.project_local(current_x + glyph_width, gy + glyph_height),
                world_transform.project_local(current_x, gy + glyph_height),
            ) {
                let points = [p0, p1, p2, p3];
                let source = (sx0, sy0, (sx1 - sx0).max(0.0), (sy1 - sy0).max(0.0));
                emit_textured_quad(framebuffer, points, is_3d, texture, source, colors, blend, false, false, mask);
                if illumination_active {
                    emit_textured_quad(
                        framebuffer,
                        points,
                        is_3d,
                        texture,
                        source,
                        [illumination_color; 4],
                        BlendMode::Additive,
                        false,
                        false,
                        mask,
                    );
                }
            }
        }
        let next_p = glyphs.get(i + 1).is_some_and(|g| g.3);
        current_x += glyph_width + if is_p || next_p { number.punctuation_spacing } else { number.digit_spacing };
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use lumina_graphics::raster::rasterize_mesh_rgba;
    use crate::model::{SurfRideMotion, SurfRideTexture, SurfRideTransform};
    use crate::preview::SurfRideCorpusPreviewer;

    struct DummyResolver {
        textures: HashMap<String, GpuTexture>,
    }

    impl SurfRideTextureResolver for DummyResolver {
        fn resolve_texture(&self, texture_name: &str) -> Option<&GpuTexture> {
            self.textures.get(texture_name)
        }

        fn resolve_project(&self, _scene_name: &str) -> Option<&SurfRideProject> {
            None
        }
    }

    fn make_solid_cast(name: &str, w: f32, h: f32, color: [f32; 4], node_flags: u32) -> SurfRideCast {
        SurfRideCast {
            name: name.to_owned(),
            node_flags,
            attach_slice_index: -1,
            first_child: -1,
            next_sibling: -1,
            transform: SurfRideTransform { color, ..SurfRideTransform::default() },
            data: SurfRideCastData::Image(SurfRideImageData {
                flags: 0,
                width: w,
                height: h,
                pivot: [w * 0.5, h * 0.5],
                pivot_type: 0,
                crop_index0: -1,
                crop_index1: -1,
                crop1_blend: 0,
                vertex_colors: [[1.0; 4]; 4],
                crops0: Vec::new(),
                crops1: Vec::new(),
                text: None,
            }),
            extended_parameter: None,
            font_parameter: None,
        }
    }

    fn rasterize_framebuffer(framebuffer: &Framebuffer) -> Vec<u8> {
        let mut rgba = vec![0u8; (framebuffer.width * framebuffer.height * 4) as usize];
        let mut depth_buffer = vec![0.0f32; (framebuffer.width * framebuffer.height) as usize];
        let mut cache = Vec::new();
        rasterize_mesh_rgba(framebuffer.mesh(), framebuffer.width, framebuffer.height, &mut rgba, &mut depth_buffer, &mut cache);
        rgba
    }

    fn count_lit_pixels(rgba: &[u8], w: u32, h: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
        let mut lit = 0usize;
        for y in y0..y1.min(h) {
            for x in x0..x1.min(w) {
                let index = ((y * w + x) * 4) as usize;
                if rgba[index] > 10 || rgba[index + 1] > 10 || rgba[index + 2] > 10 {
                    lit += 1;
                }
            }
        }
        lit
    }

    #[test]
    fn signed_track_frame_bounds_and_max_frame() {
        let animation = SurfRideAnimation {
            name: "A_test".to_owned(),
            looping: false,
            end_frame: -1, // Unset: the length is the longest track.
            next_animation: None,
            callback_name: None,
            callback_frame: None,
            motions: vec![SurfRideMotion {
                cast_index: 0,
                tracks: vec![
                    SurfRideTrack {
                        kind: SurfRideTrackKind::PositionX,
                        flags: 0,
                        start_frame: -10,
                        end_frame: 30,
                        keys: vec![
                            SurfRideKey {
                                frame: -10.0,
                                value: SurfRideKeyValue::Float(-100.0),
                                interpolation: SurfRideInterpolation::Linear,
                                in_slope: 0.0,
                                out_slope: 0.0,
                            },
                            SurfRideKey {
                                frame: 30.0,
                                value: SurfRideKeyValue::Float(100.0),
                                interpolation: SurfRideInterpolation::Linear,
                                in_slope: 0.0,
                                out_slope: 0.0,
                            },
                        ],
                    },
                    SurfRideTrack {
                        kind: SurfRideTrackKind::Visible,
                        flags: 0,
                        start_frame: -5,
                        end_frame: 20,
                        keys: vec![SurfRideKey {
                            frame: -5.0,
                            value: SurfRideKeyValue::Int(1),
                            interpolation: SurfRideInterpolation::Constant,
                            in_slope: 0.0,
                            out_slope: 0.0,
                        }],
                    },
                ],
            }],
        };

        assert!((animation.max_frame() - 30.0).abs() < 0.01);
        let position_track = &animation.motions[0].tracks[0];
        let v_mid = match evaluate_track(position_track, 10.0) {
            Some(SurfRideKeyValue::Float(v)) => v,
            other => panic!("expected Float, got {other:?}"),
        };
        assert!((v_mid - 0.0).abs() < 0.01, "expected midpoint 0.0, got {v_mid}");
        let v_negative = match evaluate_track(position_track, -10.0) {
            Some(SurfRideKeyValue::Float(v)) => v,
            other => panic!("expected Float, got {other:?}"),
        };
        assert!((v_negative - (-100.0)).abs() < 0.01);
    }

    #[test]
    fn resolve_chained_animation_follows_next_animation() {
        let mut animation_index_by_name = HashMap::new();
        animation_index_by_name.insert("A_in".to_owned(), 0);
        animation_index_by_name.insert("A_loop".to_owned(), 1);
        let layer = SurfRideLayer {
            name: "L_chain".to_owned(),
            flags: 0,
            mask_bitset: Vec::new(),
            casts: Vec::new(),
            animations: vec![
                SurfRideAnimation {
                    name: "A_in".to_owned(),
                    looping: false,
                    end_frame: 30,
                    next_animation: Some("A_loop".to_owned()),
                    callback_name: None,
                    callback_frame: None,
                    motions: Vec::new(),
                },
                SurfRideAnimation {
                    name: "A_loop".to_owned(),
                    looping: false,
                    end_frame: 60,
                    next_animation: None,
                    callback_name: None,
                    callback_frame: None,
                    motions: Vec::new(),
                },
            ],
            cast_index_by_name: HashMap::new(),
            animation_index_by_name,
        };

        let (a1, f1) = resolve_chained_animation(&layer, Some("A_in"), 15.0);
        assert_eq!(a1.map(|a| a.name.as_str()), Some("A_in"));
        assert!((f1 - 15.0).abs() < 0.01);

        let (a2, f2) = resolve_chained_animation(&layer, Some("A_in"), 45.0);
        assert_eq!(a2.map(|a| a.name.as_str()), Some("A_loop"));
        assert!((f2 - 15.0).abs() < 0.01);
    }

    #[test]
    fn node_inheritance_flags_respect_color_illumination_display() {
        let mut parent = make_solid_cast("parent", 0.0, 0.0, [0.5, 0.5, 0.5, 1.0], 0x700);
        parent.transform.visible = false;
        parent.first_child = 1;

        // Child 1 is display-enabled (0x100) and inherits material color (0x200) only, NOT display (0x400),
        // so it stays visible even when parent is hidden.
        let mut child_keep_visibility = make_solid_cast("keep_vis", 40.0, 40.0, [1.0, 1.0, 1.0, 1.0], 0x300);
        child_keep_visibility.transform.position = [30.0, 30.0, 0.0];
        child_keep_visibility.next_sibling = 2;

        // Child 2 inherits display (0x400), material color (0x200), and illum (0x80000),
        // so parent's visible=false hides it.
        let mut child_hide = make_solid_cast("hide_me", 40.0, 40.0, [1.0, 1.0, 1.0, 1.0], 0x80700);
        child_hide.transform.position = [130.0, 30.0, 0.0];

        let layer = SurfRideLayer {
            name: "L_inherit".to_owned(),
            flags: 0,
            mask_bitset: Vec::new(),
            casts: vec![parent, child_keep_visibility, child_hide],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            animation_index_by_name: HashMap::new(),
        };
        let project = SurfRideProject {
            name: "P".to_owned(),
            scenes: vec![SurfRideScene {
                name: "S".to_owned(),
                width: 200.0,
                height: 100.0,
                cameras: Vec::new(),
                scene_animations: Vec::new(),
                layers: vec![layer],
            }],
            textures: Vec::new(),
            fonts: Vec::new(),
            texture_index_by_name: HashMap::new(),
        };
        let mut framebuffer = Framebuffer::new(200, 100);
        framebuffer.begin_frame();
        let resolver = DummyResolver { textures: HashMap::new() };
        let mut slots = Vec::new();
        render_layer(
            &mut framebuffer,
            &project,
            [200.0, 100.0],
            &project.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 200.0, 100.0],
            &resolver,
            &SurfRideOverrides::default(),
            &mut slots,
        );
        let rgba = rasterize_framebuffer(&framebuffer);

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
        let mut background = make_solid_cast("bg", 100.0, 100.0, [1.0, 1.0, 1.0, 1.0], 0x700);
        background.transform.position = [50.0, 50.0, 0.0];
        let target_layer = SurfRideLayer {
            name: "L_target".to_owned(),
            flags: 0,
            mask_bitset: Vec::new(),
            casts: vec![background],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            animation_index_by_name: HashMap::new(),
        };

        let mut mask_cast = make_solid_cast("mask_box", 50.0, 100.0, [1.0, 1.0, 1.0, 1.0], 0x700);
        mask_cast.transform.position = [25.0, 50.0, 0.0];
        let mask_layer = SurfRideLayer {
            name: "L_mask".to_owned(),
            flags: 0x10,
            mask_bitset: vec![0x01],
            casts: vec![mask_cast],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            animation_index_by_name: HashMap::new(),
        };

        let scene = SurfRideScene {
            name: "S_mask".to_owned(),
            width: 100.0,
            height: 100.0,
            cameras: Vec::new(),
            scene_animations: Vec::new(),
            layers: vec![target_layer, mask_layer],
        };
        assert_eq!(scene.mask_layers_for(0), vec![1]);

        let project = SurfRideProject {
            name: "P".to_owned(),
            scenes: vec![scene],
            textures: Vec::new(),
            fonts: Vec::new(),
            texture_index_by_name: HashMap::new(),
        };
        let resolver = DummyResolver { textures: HashMap::new() };
        let mut slots = Vec::new();

        // With masks enabled: only left half (x < 50) should be lit.
        let mut framebuffer_masked = Framebuffer::new(100, 100);
        framebuffer_masked.begin_frame();
        render_layer(
            &mut framebuffer_masked,
            &project,
            [100.0, 100.0],
            &project.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 100.0, 100.0],
            &resolver,
            &SurfRideOverrides::default(),
            &mut slots,
        );
        let rgba_masked = rasterize_framebuffer(&framebuffer_masked);
        assert!(count_lit_pixels(&rgba_masked, 100, 100, 5, 10, 45, 90) > 2500);
        assert_eq!(count_lit_pixels(&rgba_masked, 100, 100, 55, 10, 95, 90), 0);

        // With disable_masks = true: both halves should be lit.
        let mut framebuffer_unmasked = Framebuffer::new(100, 100);
        framebuffer_unmasked.begin_frame();
        let overrides = SurfRideOverrides { disable_masks: true, ..SurfRideOverrides::default() };
        render_layer(
            &mut framebuffer_unmasked,
            &project,
            [100.0, 100.0],
            &project.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 100.0, 100.0],
            &resolver,
            &overrides,
            &mut slots,
        );
        let rgba_unmasked = rasterize_framebuffer(&framebuffer_unmasked);
        assert!(count_lit_pixels(&rgba_unmasked, 100, 100, 55, 10, 95, 90) > 2500);
    }

    #[test]
    fn layer_3d_projects_with_scene_camera() {
        let mut card = make_solid_cast("card3d", 200.0, 200.0, [0.2, 0.8, 1.0, 1.0], 0x700);
        card.transform.rotation = [0.25, 0.35, 0.0];
        let layer = SurfRideLayer {
            name: "L_3d".to_owned(),
            flags: 0x01,
            mask_bitset: Vec::new(),
            casts: vec![card],
            animations: Vec::new(),
            cast_index_by_name: HashMap::new(),
            animation_index_by_name: HashMap::new(),
        };
        assert!(layer.is_3d());

        let project = SurfRideProject {
            name: "P3D".to_owned(),
            scenes: vec![SurfRideScene {
                name: "S3D".to_owned(),
                width: 400.0,
                height: 400.0,
                cameras: vec![SurfRideCamera {
                    eye: [0.0, 0.0, 600.0],
                    target: [0.0, 0.0, 0.0],
                    fov_degrees: 45.0,
                    near: 10.0,
                    far: 10_000.0,
                }],
                scene_animations: Vec::new(),
                layers: vec![layer],
            }],
            textures: Vec::new(),
            fonts: Vec::new(),
            texture_index_by_name: HashMap::new(),
        };
        let mut framebuffer = Framebuffer::new(200, 200);
        framebuffer.begin_frame();
        let resolver = DummyResolver { textures: HashMap::new() };
        let mut slots = Vec::new();
        render_layer(
            &mut framebuffer,
            &project,
            [400.0, 400.0],
            &project.scenes[0].layers[0],
            None,
            0.0,
            [0.0, 0.0, 200.0, 200.0],
            &resolver,
            &SurfRideOverrides::default(),
            &mut slots,
        );
        let rgba = rasterize_framebuffer(&framebuffer);
        // Center of 200x200 viewport must have projected pixels from the 3D card.
        assert!(count_lit_pixels(&rgba, 200, 200, 60, 60, 140, 140) > 1500);
    }

    #[test]
    fn bake_masked_crop_handles_blend_modes() {
        let base = Texture { width: 4, height: 4, rgba: [200, 100, 50, 255].repeat(16), mips: Vec::new() };
        let mask = Texture { width: 4, height: 4, rgba: [128, 255, 0, 128].repeat(16), mips: Vec::new() };

        let sample_interior = |texture: GpuTexture| -> [u8; 4] {
            let mut framebuffer = Framebuffer::new(8, 8);
            framebuffer.begin_frame();
            framebuffer.blit_2d_sprite(
                &texture,
                (0.0, 0.0, texture.width as f32, texture.height as f32),
                (0.0, 0.0, 8.0, 8.0),
                [1.0; 4],
                BlendMode::Alpha,
            );
            let rgba = rasterize_framebuffer(&framebuffer);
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
        let project = SurfRideProject {
            name: "P".to_owned(),
            scenes: Vec::new(),
            textures: vec![SurfRideTexture {
                name: "t0".to_owned(),
                width: 4,
                height: 4,
                crops: vec![[0.0, 0.0, 4.0, 4.0]],
            }],
            fonts: Vec::new(),
            texture_index_by_name: HashMap::new(),
        };
        assert!(project.resolve_crop(SurfRideCropReference { texture_index: 0, crop_index: 0 }).is_some());
    }

    #[test]
    fn corpus_all_93_surfride_files_parse_and_render() {
        let data_root = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data");
        if !data_root.join("surfboard").is_dir() {
            eprintln!("skipping corpus test: {} not accessible", data_root.display());
            return;
        }
        let mut previewer = SurfRideCorpusPreviewer::scan_data_directory(data_root);
        assert_eq!(
            previewer.files.len(),
            93,
            "expected all 93 CHUNITHM .srd files in surfboard/"
        );

        let mut total_scenes = 0usize;
        let mut total_layers = 0usize;
        let mut cameras_found = 0usize;
        let mut mask_layers_found = 0usize;
        let mut extended_parameters_found = 0usize;
        let mut font_parameters_found = 0usize;
        let mut next_animations_found = 0usize;

        let mut framebuffer = Framebuffer::new(320, 180);
        for fi in 0..previewer.files.len() {
            let relative = previewer.files[fi].relative_path.clone();
            let project = previewer.load_file(fi).unwrap_or_else(|| {
                panic!("failed to load {relative}");
            });
            let scene_count = project.scenes.len();
            assert!(scene_count > 0, "{relative} parsed with 0 scenes");
            for s in &project.scenes {
                total_scenes += 1;
                cameras_found += s.cameras.len();
                for l in &s.layers {
                    total_layers += 1;
                    if l.is_mask() {
                        mask_layers_found += 1;
                    }
                    for c in &l.casts {
                        if c.extended_parameter.is_some() {
                            extended_parameters_found += 1;
                        }
                        if c.font_parameter.is_some() {
                            font_parameters_found += 1;
                        }
                    }
                    for a in &l.animations {
                        if a.next_animation.is_some() {
                            next_animations_found += 1;
                        }
                    }
                }
            }
            // Render every scene of every .srd file at t=0f and t=15f without panicking.
            for si in 0..scene_count {
                framebuffer.begin_frame();
                let _ = previewer.render_preview(
                    &mut framebuffer,
                    fi,
                    si,
                    None,
                    None,
                    0.0,
                    [0.0, 0.0, 320.0, 180.0],
                    false,
                    true,
                );
                framebuffer.begin_frame();
                let _ = previewer.render_preview(
                    &mut framebuffer,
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
        assert!(extended_parameters_found > 0, "expected ExtParamData casts in corpus");
        assert!(font_parameters_found > 0, "expected FontParamData casts in corpus");
        eprintln!(
            "corpus OK: {} files, {total_scenes} scenes, {total_layers} layers, \
             {cameras_found} cameras, {mask_layers_found} mask layers, \
             {extended_parameters_found} ext_params, {font_parameters_found} font_params, \
             {next_animations_found} next_anims",
            previewer.files.len()
        );
        assert!(next_animations_found > 0, "expected AnimParamData nextAnim chains in corpus");
    }

    #[test]
    fn crop_track_interpolates_uv_rectangles_when_flags_low_bits_are_3() {
        let project = SurfRideProject {
            name: "test".into(),
            scenes: Vec::new(),
            textures: vec![crate::model::SurfRideTexture {
                name: "atlas".into(),
                width: 2048,
                height: 1024,
                crops: vec![[1908.0, 335.0, 1922.0, 348.0], [1824.0, 335.0, 1838.0, 348.0]],
            }],
            fonts: Vec::new(),
            texture_index_by_name: HashMap::new(),
        };
        let lerp_track = SurfRideTrack {
            kind: SurfRideTrackKind::CropIndex0,
            flags: 0x23,
            start_frame: 40,
            end_frame: 180,
            keys: vec![
                SurfRideKey { frame: 40.0, value: SurfRideKeyValue::Int(0), interpolation: SurfRideInterpolation::Linear, in_slope: 0.0, out_slope: 0.0 },
                SurfRideKey { frame: 180.0, value: SurfRideKeyValue::Int(1), interpolation: SurfRideInterpolation::Linear, in_slope: 0.0, out_slope: 0.0 },
            ],
        };
        match evaluate_crop_track(&lerp_track, 110.0) {
            Some(CropEvaluated::Lerp(0, 1, t)) => {
                assert!((t - 0.5).abs() < 1e-4);
                let (track_name, rectangle) = resolve_lerped_crop(
                    &project,
                    SurfRideCropReference { texture_index: 0, crop_index: 0 },
                    SurfRideCropReference { texture_index: 0, crop_index: 1 },
                    t,
                )
                .unwrap();
                assert_eq!(track_name, "atlas");
                assert!((rectangle[0] - 1866.0).abs() < 1e-3);
                assert!((rectangle[2] - 1880.0).abs() < 1e-3);
            }
            other => panic!("expected continuous crop lerp, got {other:?}"),
        }

        let constant_track = SurfRideTrack {
            flags: 0x20,
            ..lerp_track
        };
        assert!(matches!(evaluate_crop_track(&constant_track, 110.0), Some(CropEvaluated::Discrete(1))));
    }
}
