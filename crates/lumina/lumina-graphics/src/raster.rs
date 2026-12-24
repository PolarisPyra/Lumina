//! Records UMIGURI's playfield as a GPU triangle mesh.
//!
//! [`Framebuffer`] keeps the drawing API of the former software rasterizer, but every call appends
//! clip-space vertices to a [`gpui::MeshData`] that GPUI's renderer draws directly (see
//! `vendor/README.md`, mesh patch). The shader reproduces the rasterizer's sampling rules: one mip
//! level chosen from the larger texel footprint, nearest or bilinear inside it, clamped vertex-color
//! modulation, and analytic anti-aliasing for field lines and measure lines. Nothing is rasterized
//! on the CPU, and decoded textures live only on the GPU.

#![expect(clippy::cast_precision_loss, reason = "viewport dimensions are small")]
#![expect(clippy::many_single_char_names, reason = "standard 3D vertex math")]

use std::fmt;
use std::collections::VecDeque;
use std::sync::Arc;

use gpui::{
    MeshBlend, MeshCommand, MeshData, MeshDraw, MeshMip, MeshShade, MeshTexture, MeshVertex,
    MeshWrap, ShapedLine, SvoBoneGpu, SvoCameraGpu, SvoDraw, SvoLightsGpu,
};

use crate::dds::{Texture, WrapMode};

/// Colour channels may exceed white by this much before they are clamped.
const MAXIMUM_LIT_COLOR: f32 = 2.5;
const MAXIMUM_ALPHA: f32 = 2.0;
/// Smallest length a normal or direction is divided by.
const MINIMUM_VECTOR_LENGTH: f32 = 1e-6;

/// Default [`StageMaterial::shininess`].
const DEFAULT_SHININESS: f32 = 24.0;
/// Default [`StageLights::ambient`].
const DEFAULT_AMBIENT: [f32; 3] = [0.55, 0.55, 0.55];
/// Lower limit of the specular exponent.
const MINIMUM_SHININESS: f32 = 2.0;
/// Distance between fog start and end below which the fog keeps its minimum alpha.
const MINIMUM_FOG_SPAN: f32 = 1e-3;
/// Lower limit of the distance over which a point light fades out.
const MINIMUM_ATTENUATION_SPAN: f32 = 1e-3;
/// Lower limit of the distance to a point light, to keep its direction finite.
const MINIMUM_LIGHT_DISTANCE: f32 = 1e-5;
/// Lower limit of the rim light exponent.
const MINIMUM_RIM_POWER: f32 = 0.5;

/// TeaGFX fog modes, as in `svo.wgsl`.
mod fog_mode {
    pub const LINEAR: u32 = 1;
    pub const DREAMCAST: u32 = 2;
}

/// Share of the light that reaches a surface of [`StageLightingModel::TwoSided`].
mod two_sided {
    /// Light from behind the surface.
    pub const BACK_FACTOR: f32 = 0.25;
    /// Light from in front of the surface.
    pub const FRONT_FACTOR: f32 = 0.75;
}

/// CHUNITHM's `nf_gamecamera.afb` scaled by `16.0`, with the judge line shifted from `Z = -65` to `Z = 0`.
mod chunithm_camera {
    pub const EYE: [f32; 3] = [0.0, 912.0, 1744.0];
    pub const TARGET: [f32; 3] = [0.0, 48.0, -1304.0];
    pub const FIELD_OF_VIEW_DEGREES: f32 = 27.5;
    pub const NEAR: f32 = 16.0;
    pub const FAR: f32 = 24_000.0;
}

/// UMIGURI's playfield camera, the `f32` twin of [`crate::camera`].
mod umiguri_camera {
    pub const EYE_Y: f32 = 850.0;
    pub const EYE_Z: f32 = 850.0;
    pub const TARGET_Y: f32 = -290.0;
    pub const TARGET_Z: f32 = -1536.0;
    pub const FIELD_OF_VIEW_DEGREES: f32 = 45.0_f32;
    pub const NEAR: f32 = 0.1_f32;
    pub const FAR: f32 = 5120.0_f32;
    /// Translation of the whole playfield along Z.
    pub const WORLD_OFFSET_Z: f32 = -6.0;
}

/// UMIGURI's camera for the background tiles.
mod background_camera {
    pub const EYE: [f32; 3] = [0.0, 200.0, 700.0];
    pub const TARGET: [f32; 3] = [0.0, 0.0, 470.0];
    pub const FIELD_OF_VIEW_DEGREES: f32 = 75.0;
    pub const NEAR: f32 = 0.1;
    pub const FAR: f32 = 5120.0;
}

/// Limits that keep a camera given to [`Framebuffer::set_custom_camera`] from degenerating.
mod custom_camera_limit {
    pub const MINIMUM_FIELD_OF_VIEW_DEGREES: f32 = 5.0;
    pub const MAXIMUM_FIELD_OF_VIEW_DEGREES: f32 = 140.0;
    pub const MINIMUM_NEAR: f32 = 1e-4;
    /// The far plane lies at least this many times the near distance away.
    pub const MINIMUM_FAR_TO_NEAR_RATIO: f32 = 1.001;
    /// Distance added on top of [`MINIMUM_FAR_TO_NEAR_RATIO`].
    pub const MINIMUM_FAR_MARGIN: f32 = 1e-3;
    /// Below this squared length the view direction is parallel to the up vector.
    pub const MINIMUM_SQUARED_RIGHT_LENGTH: f32 = 1e-8;
}

/// Element counts the recorder's buffers are created with.
mod initial_capacity {
    pub const LAYERS: usize = 8;
    pub const CAPS: usize = 128;
    pub const VISIBLE_NOTES: usize = 128;
    pub const SORTED_NOTES: usize = 64;
    pub const TRACE_SEGMENTS: usize = 32;
    pub const TRACE_BEVELS: usize = 16;
    pub const CLIPPED_VERTICES: usize = 256;
    /// Mesh of a separately recorded segment such as the HUD.
    pub const SEGMENT_VERTICES: usize = 512;
    pub const SEGMENT_DRAWS: usize = 64;
}
/// Dynamic layer buffers kept for reuse.
const MAXIMUM_POOLED_MESHES: usize = 8;
/// Highest track number the HUD card shows.
const MAXIMUM_TRACK_NUMBER: u8 = 99;
/// Shaped lines [`HudTextCache`] holds before it starts over.
const MAXIMUM_CACHED_TEXT_LINES: usize = 16;

/// Sky plates whose top and bottom alpha are both at or below this are skipped.
const MINIMUM_PLATE_ALPHA: f32 = 0.002;
/// Lower limit of the height share of one half of the vertical gradient.
const MINIMUM_GRADIENT_SPAN: f32 = 1e-4;
/// Sprites this narrow or low, in pixels, are skipped.
const MINIMUM_SPRITE_SIZE: f32 = 0.5;
/// Draws whose alpha is at or below this are skipped.
const MINIMUM_TINT_ALPHA: f32 = 0.001;
/// Lower limit of the clip-space `w` of points that arrive already projected.
const MINIMUM_PROJECTED_W: f32 = 1e-4;

/// Mip levels a cropped sprite may use before neighbouring cells of its sheet bleed in.
mod crop_mip {
    /// Shorter side in texels from which [`MAXIMUM_LEVELS`] are safe.
    pub const TWO_LEVELS_MINIMUM_SIZE: f32 = 32.0;
    pub const MAXIMUM_LEVELS: u32 = 2;
    /// Shorter side in texels from which one level is safe.
    pub const ONE_LEVEL_MINIMUM_SIZE: f32 = 12.0;
}

/// Highest mip level of a 3D textured draw.
mod mip_cap {
    pub const BILINEAR: u32 = 4;
    /// Keeps packed atlas cells from bleeding.
    pub const CLAMPED_ATLAS: u32 = 2;
    pub const TILED: u32 = 3;
}

/// Clip-space `w` of the near plane that triangles are clipped against.
const MINIMUM_CLIP_W: f32 = 1.0;
/// Most vertices a clipped triangle can have.
const MAXIMUM_CLIPPED_POLYGON_VERTICES: usize = 6;
/// Vertices of the triangle fan over [`MAXIMUM_CLIPPED_POLYGON_VERTICES`].
const MAXIMUM_CLIPPED_FAN_VERTICES: usize = 12;
/// Smallest Z distance between two vertices that a clip position is interpolated over.
const MINIMUM_CLIP_SPAN: f32 = 1e-6;
/// Bits of a vertex outcode: one per frustum plane the vertex lies outside of.
mod outcode {
    /// The six frustum planes.
    pub const FRUSTUM_MASK: u8 = 0x3F;
    /// Bit for vertices in front of [`super::MINIMUM_CLIP_W`].
    pub const NEAR_SHIFT: u8 = 6;
    pub const NEAR_MASK: u8 = 0x40;
}

/// Points and lines at or below this clip-space `w` are not projected.
const MINIMUM_VISIBLE_W: f32 = 0.1;
/// Height in view units below which a field line is skipped.
const MINIMUM_LINE_LENGTH: f32 = 1e-6;
/// Pixels the quad of an anti-aliased line extends beyond it on every side.
const LINE_PADDING_PIXELS: f32 = 2.0;
/// Vertical range, in view heights, in which a horizontal line is still drawn.
const HORIZONTAL_LINE_VISIBLE_START: f32 = -0.02;
const HORIZONTAL_LINE_VISIBLE_END: f32 = 1.02;

/// One vertex for a dual-textured stencil-masked 2D polygon: `(pos_px, uv0, uv1, rgba)`.
pub type DualMaskedVertex = ([f32; 2], [f32; 2], [f32; 2], [f32; 4]);

/// Reusable 3D ribbon segment for Air-Crush trace miter computation.
#[derive(Debug, Clone, Copy)]
pub struct TraceSegment {
    pub p0: [f32; 3],
    pub p1: [f32; 3],
    pub perpendicular: [f32; 3],
    pub offset0: [f32; 3],
    pub offset1: [f32; 3],
}

/// Depth-buffer mode for 3D geometry draws.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DepthMode {
    /// Painter's order only (2D sprites, HUD, playfield notes).
    #[default]
    None,
    /// Reverse-Z 3D depth test and depth write (opaque 3D stage geometry).
    TestWrite,
    /// Reverse-Z 3D depth test without depth write (translucent/additive 3D stage geometry).
    TestOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Alpha,
    Additive,
    Multiply,
    Subtract,
}

impl BlendMode {
    const fn mesh(self) -> MeshBlend {
        match self {
            Self::Alpha => MeshBlend::Alpha,
            Self::Additive => MeshBlend::Additive,
            Self::Multiply => MeshBlend::Multiply,
            Self::Subtract => MeshBlend::Subtract,
        }
    }

    #[must_use]
    pub const fn mesh_with_depth(self, depth: DepthMode) -> MeshBlend {
        match (self, depth) {
            (Self::Alpha, DepthMode::None) => MeshBlend::Alpha,
            (Self::Additive, DepthMode::None) => MeshBlend::Additive,
            (Self::Multiply, DepthMode::None) => MeshBlend::Multiply,
            (Self::Subtract, DepthMode::None) => MeshBlend::Subtract,
            (Self::Alpha, DepthMode::TestWrite) => MeshBlend::AlphaDepthWrite,
            (Self::Alpha, DepthMode::TestOnly) => MeshBlend::AlphaDepthTest,
            (Self::Additive, DepthMode::TestWrite | DepthMode::TestOnly) => MeshBlend::AdditiveDepthTest,
            (Self::Multiply, DepthMode::TestWrite | DepthMode::TestOnly) => MeshBlend::MultiplyDepthTest,
            (Self::Subtract, DepthMode::TestWrite | DepthMode::TestOnly) => MeshBlend::SubtractDepthTest,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StageLightParallel {
    pub direction_to_light: [f32; 3],
    pub color: [f32; 3],
    pub mask: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct StageLightPoint {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub start_radius: f32,
    pub end_radius: f32,
    pub mask: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct StageLightHemisphere {
    pub up_direction: [f32; 3],
    pub sky_color: [f32; 3],
    pub ground_color: [f32; 3],
    pub mask: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct StageLightRim {
    pub color: [f32; 3],
    pub power: f32,
    pub intensity: f32,
    pub mask: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct StageLightFog {
    pub mode: u32,
    pub start: f32,
    pub end: f32,
    pub min_alpha: f32,
    pub max_alpha: f32,
    pub color: [f32; 3],
    pub mask: u32,
}

/// Lighting model for a 3D `.svo` material (`stevia::State._lighting`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageLightingModel {
    Constant,
    Lambert,
    Phong,
    HalfLambert,
    TwoSided,
}

/// Material parameters for 3D `.svo` vertex lighting.
#[derive(Debug, Clone, Copy)]
pub struct StageMaterial {
    pub model: StageLightingModel,
    pub diffuse: [f32; 4],
    pub ambient: [f32; 3],
    pub emissive: [f32; 3],
    /// Phong specular color (`specular` user parameter); black disables highlights.
    pub specular: [f32; 3],
    pub shininess: f32,
    /// Additive (`SRC_ALPHA, ONE`) pass: lit by the direct lights only, without the
    /// scene ambient term.
    pub additive: bool,
}

impl Default for StageMaterial {
    fn default() -> Self {
        Self {
            model: StageLightingModel::Constant,
            diffuse: [1.0, 1.0, 1.0, 1.0],
            ambient: [0.0, 0.0, 0.0],
            emissive: [0.0, 0.0, 0.0],
            specular: [0.0, 0.0, 0.0],
            shininess: DEFAULT_SHININESS,
            additive: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StageLights {
    pub ambient: [f32; 3],
    pub ambient_lights: Vec<([f32; 3], u32)>,
    pub parallel: Vec<StageLightParallel>,
    pub point: Vec<StageLightPoint>,
    pub hemisphere: Vec<StageLightHemisphere>,
    pub rim: Vec<StageLightRim>,
    pub fog: Vec<StageLightFog>,
}

impl Default for StageLights {
    fn default() -> Self {
        Self {
            ambient: DEFAULT_AMBIENT,
            ambient_lights: Vec::new(),
            parallel: Vec::new(),
            point: Vec::new(),
            hemisphere: Vec::new(),
            rim: Vec::new(),
            fog: Vec::new(),
        }
    }
}

impl StageLights {
    #[must_use]
    pub fn active_fog(&self, light_group: u32) -> Option<StageLightFog> {
        self.fog.iter().copied().find(|f| (f.mask & light_group) != 0)
    }

    #[must_use]
    pub fn evaluate_fog_factor(fog: StageLightFog, world_position: [f32; 3], eye_position: [f32; 3]) -> f32 {
        let delta_x = world_position[0] - eye_position[0];
        let delta_y = world_position[1] - eye_position[1];
        let delta_z = world_position[2] - eye_position[2];
        let distance = (delta_x * delta_x + delta_y * delta_y + delta_z * delta_z).sqrt();
        let span = fog.end - fog.start;
        if span.abs() < MINIMUM_FOG_SPAN {
            return fog.min_alpha.clamp(0.0, 1.0);
        }
        let t = ((distance - fog.start) / span).clamp(0.0, 1.0);
        let curve = if fog.mode == fog_mode::DREAMCAST { t * t } else { t };
        (fog.min_alpha + (fog.max_alpha - fog.min_alpha) * curve).clamp(0.0, 1.0)
    }

    /// Computes pre-summed ambient RGB for `light_group` (hoistable outside per-vertex loops).
    #[must_use]
    pub fn ambient_for_group(&self, light_group: u32, additive: bool) -> [f32; 3] {
        if additive {
            return [0.0, 0.0, 0.0];
        }
        if self.ambient_lights.is_empty() {
            return self.ambient;
        }
        let mut r = 0.0_f32;
        let mut g = 0.0_f32;
        let mut b = 0.0_f32;
        for &(c, mask) in &self.ambient_lights {
            if (mask & light_group) != 0 {
                r += c[0];
                g += c[1];
                b += c[2];
            }
        }
        [r, g, b]
    }

    #[must_use]
    pub fn shade_vertex(
        &self,
        world_position: [f32; 3],
        world_normal: [f32; 3],
        eye_position: [f32; 3],
        base_color: [f32; 4],
        stage_material: &StageMaterial,
        light_group: u32,
    ) -> [f32; 4] {
        let ambient = self.ambient_for_group(light_group, stage_material.additive);
        self.shade_vertex_unit_normal(world_position, normalize(world_normal), eye_position, base_color, stage_material, light_group, ambient)
    }

    /// Fast per-vertex lighting given an already-normalized `world_normal` and pre-summed `ambient_rgb`.
    #[inline]
    #[must_use]
    pub fn shade_vertex_unit_normal(
        &self,
        world_position: [f32; 3],
        n: [f32; 3],
        eye_position: [f32; 3],
        base_color: [f32; 4],
        stage_material: &StageMaterial,
        light_group: u32,
        ambient_rgb: [f32; 3],
    ) -> [f32; 4] {
        let a = (base_color[3] * stage_material.diffuse[3]).clamp(0.0, MAXIMUM_ALPHA);
        if stage_material.model == StageLightingModel::Constant {
            return [
                (base_color[0] * stage_material.diffuse[0] + stage_material.emissive[0]).clamp(0.0, MAXIMUM_LIT_COLOR),
                (base_color[1] * stage_material.diffuse[1] + stage_material.emissive[1]).clamp(0.0, MAXIMUM_LIT_COLOR),
                (base_color[2] * stage_material.diffuse[2] + stage_material.emissive[2]).clamp(0.0, MAXIMUM_LIT_COLOR),
                a,
            ];
        }
        let is_phong = stage_material.model == StageLightingModel::Phong;
        let has_rim = !self.rim.is_empty();
        let v = if is_phong || has_rim {
            normalize([eye_position[0] - world_position[0], eye_position[1] - world_position[1], eye_position[2] - world_position[2]])
        } else {
            [0.0, 0.0, 1.0]
        };
        let mut r = ambient_rgb[0];
        let mut g = ambient_rgb[1];
        let mut b = ambient_rgb[2];
        if !stage_material.additive {
            for hemi in &self.hemisphere {
                if (hemi.mask & light_group) == 0 {
                    continue;
                }
                let t = (dot(n, hemi.up_direction) * 0.5 + 0.5).clamp(0.0, 1.0);
                r += hemi.ground_color[0] + (hemi.sky_color[0] - hemi.ground_color[0]) * t;
                g += hemi.ground_color[1] + (hemi.sky_color[1] - hemi.ground_color[1]) * t;
                b += hemi.ground_color[2] + (hemi.sky_color[2] - hemi.ground_color[2]) * t;
            }
        }
        let mut sr = 0.0_f32;
        let mut sg = 0.0_f32;
        let mut sb = 0.0_f32;

        for light in &self.parallel {
            if (light.mask & light_group) == 0 {
                continue;
            }
            let raw_normal_dot_light = dot(n, light.direction_to_light);
            let normal_dot_light = match stage_material.model {
                StageLightingModel::HalfLambert => {
                    let hl = raw_normal_dot_light * 0.5 + 0.5;
                    hl * hl
                }
                StageLightingModel::TwoSided => {
                    if raw_normal_dot_light < 0.0 { -raw_normal_dot_light * two_sided::BACK_FACTOR } else { raw_normal_dot_light * two_sided::FRONT_FACTOR }
                }
                _ => raw_normal_dot_light.max(0.0),
            };
            r += light.color[0] * normal_dot_light;
            g += light.color[1] * normal_dot_light;
            b += light.color[2] * normal_dot_light;
            if is_phong && normal_dot_light > 0.0 {
                let h = normalize([
                    light.direction_to_light[0] + v[0],
                    light.direction_to_light[1] + v[1],
                    light.direction_to_light[2] + v[2],
                ]);
                let specular = dot(n, h).max(0.0).powf(stage_material.shininess.max(MINIMUM_SHININESS));
                sr += light.color[0] * specular * stage_material.specular[0];
                sg += light.color[1] * specular * stage_material.specular[1];
                sb += light.color[2] * specular * stage_material.specular[2];
            }
        }
        for light in &self.point {
            if (light.mask & light_group) == 0 {
                continue;
            }
            let lx = light.position[0] - world_position[0];
            let ly = light.position[1] - world_position[1];
            let lz = light.position[2] - world_position[2];
            let distance_squared = lx * lx + ly * ly + lz * lz;
            if distance_squared >= light.end_radius * light.end_radius {
                continue;
            }
            let distance = distance_squared.sqrt();
            let atten = if distance <= light.start_radius {
                1.0
            } else {
                (1.0 - (distance - light.start_radius) / (light.end_radius - light.start_radius).max(MINIMUM_ATTENUATION_SPAN)).clamp(0.0, 1.0)
            };
            let inverse_d = distance.max(MINIMUM_LIGHT_DISTANCE).recip();
            let light_direction = [lx * inverse_d, ly * inverse_d, lz * inverse_d];
            let normal_dot_light = dot(n, light_direction).max(0.0) * atten;
            r += light.color[0] * normal_dot_light;
            g += light.color[1] * normal_dot_light;
            b += light.color[2] * normal_dot_light;
            if is_phong && normal_dot_light > 0.0 {
                let h = normalize([light_direction[0] + v[0], light_direction[1] + v[1], light_direction[2] + v[2]]);
                let specular = dot(n, h).max(0.0).powf(stage_material.shininess.max(MINIMUM_SHININESS)) * atten;
                sr += light.color[0] * specular * stage_material.specular[0];
                sg += light.color[1] * specular * stage_material.specular[1];
                sb += light.color[2] * specular * stage_material.specular[2];
            }
        }
        if has_rim {
            let normal_dot_view = dot(n, v).abs().clamp(0.0, 1.0);
            for rim in &self.rim {
                if (rim.mask & light_group) == 0 {
                    continue;
                }
                let factor = (1.0 - normal_dot_view).powf(rim.power.max(MINIMUM_RIM_POWER)) * rim.intensity;
                sr += rim.color[0] * factor;
                sg += rim.color[1] * factor;
                sb += rim.color[2] * factor;
            }
        }
        [
            (base_color[0] * (stage_material.diffuse[0] * r + stage_material.ambient[0] + stage_material.emissive[0]).clamp(0.0, 1.0) + sr).clamp(0.0, MAXIMUM_LIT_COLOR),
            (base_color[1] * (stage_material.diffuse[1] * g + stage_material.ambient[1] + stage_material.emissive[1]).clamp(0.0, 1.0) + sg).clamp(0.0, MAXIMUM_LIT_COLOR),
            (base_color[2] * (stage_material.diffuse[2] * b + stage_material.ambient[2] + stage_material.emissive[2]).clamp(0.0, 1.0) + sb).clamp(0.0, MAXIMUM_LIT_COLOR),
            a,
        ]
    }
}

const fn mesh_wrap(w: WrapMode) -> MeshWrap {
    match w {
        WrapMode::Clamp => MeshWrap::Clamp,
        WrapMode::Repeat => MeshWrap::Repeat,
        WrapMode::MirroredRepeat => MeshWrap::Mirror,
    }
}

/// 3D vertex with world position, texture coordinates, and RGBA vertex color.
#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub uv1: [f32; 2],
    pub color: [f32; 4],
}

impl Vertex {
    #[inline]
    #[must_use]
    pub const fn new(position: [f32; 3], uv: [f32; 2]) -> Self {
        Self { position, uv, uv1: [0.0, 0.0], color: [1.0, 1.0, 1.0, 1.0] }
    }

    #[inline]
    #[must_use]
    pub const fn with_color(position: [f32; 3], uv: [f32; 2], color: [f32; 4]) -> Self {
        Self { position, uv, uv1: [0.0, 0.0], color }
    }

    #[inline]
    #[must_use]
    pub const fn with_color_uv1(position: [f32; 3], uv: [f32; 2], uv1: [f32; 2], color: [f32; 4]) -> Self {
        Self { position, uv, uv1, color }
    }
}

/// A texture the GPU uploads on first use. Holds no pixels itself: the loader decodes them when
/// the renderer needs them, and the renderer frees the upload once meshes stop drawing it.
#[derive(Clone)]
pub struct GpuTexture {
    /// Base width in texels.
    pub width: u32,
    /// Base height in texels.
    pub height: u32,
    /// Number of mip levels below the base.
    mips: u32,
    mesh: Arc<MeshTexture>,
    predecode: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl GpuTexture {
    /// Use the peak tint since analytic coverage already supplies the line edges.
    #[must_use]
    pub fn lane_profile(&self) -> Option<Self> {
        let base = self.mesh.load().into_iter().next()?;
        let stride = self.width.max(1) as usize * 4;
        let row = base.rgba.chunks_exact(stride).max_by_key(|row| {
            row.as_chunks::<4>().0.iter().map(|pixel| u64::from(pixel[3])).sum::<u64>()
        })?;
        let peak = row.as_chunks::<4>().0.iter().max_by_key(|pixel| pixel[3])?;
        Some(Self::from_texture(Arc::new(Texture::from_rgba_2d(1, 1, peak.to_vec()))))
    }

    /// A texture decoded from embedded DDS bytes with at most `max_mips` mip levels below the base.
    #[must_use]
    pub fn from_static_dds(bytes: &'static [u8], max_mips: usize) -> Self {
        let (width, height) = Texture::dds_dimensions(bytes).unwrap_or((1, 1));
        let mips = if max_mips == 0 { 0 } else { crate::dds::mip_chain_length(width, height, max_mips) };
        let loader = move || {
            let texture = Texture::from_dds_mips(bytes, max_mips);
            if texture.width == width && texture.height == height {
                texture.into_mesh_mips()
            } else {
                vec![MeshMip { width, height, rgba: vec![0; (width as usize) * (height as usize) * 4] }]
            }
        };
        Self {
            width,
            height,
            mips: mips as u32,
            mesh: Arc::new(MeshTexture::new(width, height, Box::new(loader))),
            predecode: None,
        }
    }

    #[must_use]
    pub fn mesh_texture(&self) -> Arc<MeshTexture> {
        Arc::clone(&self.mesh)
    }

    #[must_use]
    pub const fn mips(&self) -> u32 {
        self.mips
    }

    pub fn predecode(&self) {
        if let Some(f) = &self.predecode {
            f();
        }
    }

    #[must_use]
    pub fn from_owned_dds(bytes: Arc<[u8]>, max_mips: usize) -> Self {
        let (width, height) = Texture::dds_dimensions(&bytes).unwrap_or((1, 1));
        let mips = if max_mips == 0 { 0 } else { crate::dds::mip_chain_length(width, height, max_mips) };
        let decode_mips = move |raw: &[u8]| {
            let texture = Texture::from_dds_mips(raw, max_mips);
            if texture.width == width && texture.height == height {
                texture.into_mesh_mips()
            } else {
                vec![MeshMip { width, height, rgba: vec![0; (width as usize) * (height as usize) * 4] }]
            }
        };
        let slot: Arc<std::sync::Mutex<Option<Vec<MeshMip>>>> = Arc::new(std::sync::Mutex::new(None));
        let loader_slot = Arc::clone(&slot);
        let loader_bytes = Arc::clone(&bytes);
        let loader = move || {
            if let Some(cached) = loader_slot.lock().ok().and_then(|mut g| g.take()) {
                return cached;
            }
            decode_mips(&loader_bytes)
        };
        let predecode_slot = Arc::clone(&slot);
        let predecode_bytes = bytes;
        let predecode: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            if predecode_slot.lock().is_ok_and(|g| g.is_some()) {
                return;
            }
            let decoded = decode_mips(&predecode_bytes);
            if let Ok(mut g) = predecode_slot.lock()
                && g.is_none()
            {
                *g = Some(decoded);
            }
        });
        Self {
            width,
            height,
            mips: mips as u32,
            mesh: Arc::new(MeshTexture::new(width, height, Box::new(loader))),
            predecode: Some(predecode),
        }
    }

    #[must_use]
    pub fn from_texture(texture: Arc<Texture>) -> Self {
        let (width, height, mips) = (texture.width, texture.height, texture.mips.len() as u32);
        let loader = move || Texture::clone(&texture).into_mesh_mips();
        Self {
            width,
            height,
            mips,
            mesh: Arc::new(MeshTexture::new(width, height, Box::new(loader))),
            predecode: None,
        }
    }
}

impl fmt::Debug for GpuTexture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuTexture")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("mips", &self.mips)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Copy)]
struct ClipVertex {
    clip: [f32; 4],
    uv: [f32; 2],
    uv1: [f32; 2],
    fog: f32,
    color: [f32; 4],
    aa: [f32; 4],
}

impl ClipVertex {
    #[inline]
    fn lerp(a: Self, b: Self, t: f32) -> Self {
        let s = 1.0 - t;
        Self {
            clip: [
                a.clip[0] * s + b.clip[0] * t,
                a.clip[1] * s + b.clip[1] * t,
                a.clip[2] * s + b.clip[2] * t,
                a.clip[3] * s + b.clip[3] * t,
            ],
            uv: [a.uv[0] * s + b.uv[0] * t, a.uv[1] * s + b.uv[1] * t],
            uv1: [a.uv1[0] * s + b.uv1[0] * t, a.uv1[1] * s + b.uv1[1] * t],
            fog: a.fog * s + b.fog * t,
            color: [
                a.color[0] * s + b.color[0] * t,
                a.color[1] * s + b.color[1] * t,
                a.color[2] * s + b.color[2] * t,
                a.color[3] * s + b.color[3] * t,
            ],
            aa: a.aa,
        }
    }

    #[inline]
    fn mesh(self) -> MeshVertex {
        MeshVertex {
            pos: self.clip,
            uv: [self.uv[0], self.uv[1], self.fog, 0.0],
            color: self.color,
            aa: self.aa,
            extra: [0.0, 0.0, self.uv1[0], self.uv1[1]],
        }
    }
}

/// Appends `segment` to `destination`, preserving interleaved `Tri` and `Svo` command order.
fn append_mesh(destination: &mut MeshData, segment: &MeshData) {
    let v_offset = destination.vertices.len() as u32;
    let camera_offset = destination.svo_cameras.len() as u32;
    let light_offset = destination.svo_lights.len() as u32;
    let bone_offset = destination.svo_bones.len() as u32;

    destination.vertices.extend_from_slice(&segment.vertices);
    destination.svo_cameras.extend_from_slice(&segment.svo_cameras);
    destination.svo_lights.extend_from_slice(&segment.svo_lights);
    destination.svo_bones.extend_from_slice(&segment.svo_bones);

    if segment.commands.is_empty() {
        for d in &segment.draws {
            let mut d = d.clone();
            d.first += v_offset;
            push_draw(destination, d);
        }
        for s in &segment.svo_draws {
            let mut s = s.clone();
            s.camera_idx += camera_offset;
            s.lights_idx += light_offset;
            if s.bone_count > 0 {
                s.bone_offset += bone_offset;
            }
            let index = destination.svo_draws.len() as u32;
            destination.svo_draws.push(s);
            destination.commands.push(MeshCommand::Svo(index));
        }
        return;
    }

    for &command in &segment.commands {
        match command {
            MeshCommand::Tri(i) => {
                if let Some(d) = segment.draws.get(i as usize) {
                    let mut d = d.clone();
                    d.first += v_offset;
                    push_draw(destination, d);
                }
            }
            MeshCommand::Svo(i) => {
                if let Some(s) = segment.svo_draws.get(i as usize) {
                    let mut s = s.clone();
                    s.camera_idx += camera_offset;
                    s.lights_idx += light_offset;
                    if s.bone_count > 0 {
                        s.bone_offset += bone_offset;
                    }
                    let index = destination.svo_draws.len() as u32;
                    destination.svo_draws.push(s);
                    destination.commands.push(MeshCommand::Svo(index));
                }
            }
        }
    }
}

fn push_draw(destination: &mut MeshData, d: MeshDraw) {
    let can_merge = match destination.commands.last() {
        Some(&MeshCommand::Tri(index)) => destination.draws.get(index as usize).is_some_and(|last| last.merges_with(&d)),
        None => destination.draws.last().is_some_and(|last| last.merges_with(&d)),
        Some(MeshCommand::Svo(_)) => false,
    };
    if can_merge
        && let Some(last) = destination.draws.last_mut()
    {
        last.count += d.count;
        return;
    }
    let index = destination.draws.len() as u32;
    destination.draws.push(d);
    destination.commands.push(MeshCommand::Tri(index));
}

/// Reusable scratch buffers for AcroArts SVO model rendering (zero per-note allocations).
#[derive(Debug, Default)]
pub struct SvoScratch {
    pub resolved: Vec<Option<([[f32; 4]; 4], bool)>>,
    pub world_matrices: Vec<[[f32; 4]; 4]>,
    pub visible_flags: Vec<bool>,
    pub bone_gpu: Vec<SvoBoneGpu>,
}

/// UMIGURI view recorder + 3D view-projection matrices. The pixel grid is `width × height`; the
/// recorded mesh is drawn stretched over whatever bounds it is painted into.
#[derive(Debug)]
pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    /// Height of the whole view (`height` shrinks to the HUD band while the HUD records).
    view_height: u32,
    /// Combined `Projection * View * Model(translate(0,0,-6))` matrix (row-major).
    mvp: [[f32; 4]; 4],
    /// View matrix (row-major) for view-space sphere env mapping on GPU SVO draws.
    view_matrix: [[f32; 4]; 4],
    /// World-space camera eye position for GPU SVO lighting/fresnel/fog.
    eye_position: [f32; 3],
    /// Whether the active playfield camera is CHUNITHM's `nf_gamecamera` (`* 16.0`) rather than UMIGURI's 45° camera.
    chunithm_camera: bool,
    /// Mesh of the frame being recorded (or of the segment being captured).
    mesh: MeshData,
    /// Ordered mesh layers emitted for the current frame (retained static layers + dynamic chunks).
    layers: Vec<Arc<MeshData>>,
    /// Recycled dynamic layer buffers (already-faulted RAM pages) to eliminate per-frame mmap/munmap.
    dynamic_pool: VecDeque<MeshData>,
    /// The frame mesh, parked while a static segment records into `mesh`.
    outer: Option<MeshData>,
    /// Cached static sky segment (retained as `Arc<MeshData>` so GPUI caches its GPU vertex buffer).
    sky: Arc<MeshData>,
    /// Cached static field segment (field base + darkness + guide lines + wall).
    field: Arc<MeshData>,
    /// Cache key for `sky` and `field`.
    static_base_key: u64,
    /// Cached top-header HUD segments: the static layer and the dynamic digits/gauge over it.
    hud_static: MeshData,
    hud_static_key: u64,
    hud_dynamic: MeshData,
    hud_cache_key: u64,
    hud_height: u32,
    surfride_hud_mesh: Arc<MeshData>,
    surfride_hud_slots: Vec<crate::text_slot::SurfRideTextSlot>,
    surfride_hud_key: u64,
    surfride_hud_static_mesh: Arc<MeshData>,
    surfride_hud_static_slots: Vec<crate::text_slot::SurfRideTextSlot>,
    surfride_hud_static_key: u64,
    surfride_hud_live_mesh: Arc<MeshData>,
    surfride_hud_live_slots: Vec<crate::text_slot::SurfRideTextSlot>,
    surfride_hud_live_key: u64,
    /// Vertex and draw counts of the last finished frame, to presize the next one.
    last_length: (usize, usize),
    /// Reusable scratch buffer for sorted ground note caps `(layer, width, sub_order, lane, w_f, pg, sprite_id)`.
    pub caps_scratch: Vec<(u8, i32, u8, f64, f64, f64, u8)>,
    /// Reusable scratch buffer for visible note indices in the current frame (zero per-frame allocation).
    pub visible_scratch: Vec<usize>,
    /// Reusable scratch buffer for back-to-front sorting of 3D elevated notes (zero per-frame allocation).
    pub sort_scratch: Vec<(f64, usize)>,
    /// Reusable scratch buffers for Air-Crush trace ribbon miter computation.
    pub trace_segments_scratch: Vec<TraceSegment>,
    pub trace_bevels_scratch: Vec<([f32; 3], [f32; 3], [f32; 3])>,
    pub svo_scratch: SvoScratch,
    clip_scratch: Vec<ClipVertex>,
    clip_outcodes: Vec<u8>,
    clip_mesh_vertices: Vec<MeshVertex>,
    /// Optional decoded custom song jacket image (falls back to `dummy_jacket` when `None`).
    pub custom_jacket: Option<GpuTexture>,
    /// Content/mtime fingerprint for `custom_jacket` (`0` when `None`).
    pub jacket_key: u64,
    /// Displayed track number in the play-mode HUD (`1..=99`, default `1`).
    pub track_number: u8,
}

impl Framebuffer {
    /// Creates a new recorder for a `(width, height)` view.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let mut framebuffer = Self {
            width: w,
            height: h,
            view_height: h,
            mvp: [[0.0; 4]; 4],
            view_matrix: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            eye_position: [0.0, 0.0, 0.0],
            chunithm_camera: false,
            mesh: MeshData::default(),
            layers: Vec::with_capacity(initial_capacity::LAYERS),
            dynamic_pool: VecDeque::with_capacity(MAXIMUM_POOLED_MESHES),
            outer: None,
            sky: Arc::new(MeshData::default()),
            field: Arc::new(MeshData::default()),
            static_base_key: 0,
            hud_static: MeshData::default(),
            hud_static_key: 0,
            hud_dynamic: MeshData::default(),
            hud_cache_key: 0,
            hud_height: 0,
            surfride_hud_mesh: Arc::new(MeshData::default()),
            surfride_hud_slots: Vec::new(),
            surfride_hud_key: 0,
            surfride_hud_static_mesh: Arc::new(MeshData::default()),
            surfride_hud_static_slots: Vec::new(),
            surfride_hud_static_key: 0,
            surfride_hud_live_mesh: Arc::new(MeshData::default()),
            surfride_hud_live_slots: Vec::new(),
            surfride_hud_live_key: 0,
            last_length: (0, 0),
            caps_scratch: Vec::with_capacity(initial_capacity::CAPS),
            visible_scratch: Vec::with_capacity(initial_capacity::VISIBLE_NOTES),
            sort_scratch: Vec::with_capacity(initial_capacity::SORTED_NOTES),
            trace_segments_scratch: Vec::with_capacity(initial_capacity::TRACE_SEGMENTS),
            trace_bevels_scratch: Vec::with_capacity(initial_capacity::TRACE_BEVELS),
            svo_scratch: SvoScratch::default(),
            clip_scratch: Vec::with_capacity(initial_capacity::CLIPPED_VERTICES),
            clip_outcodes: Vec::with_capacity(initial_capacity::CLIPPED_VERTICES),
            clip_mesh_vertices: Vec::with_capacity(initial_capacity::CLIPPED_VERTICES),
            custom_jacket: None,
            jacket_key: 0,
            track_number: 1,
        };
        framebuffer.update_camera();
        framebuffer
    }

    /// Sets or clears the custom decoded song jacket texture (with `key` for HUD cache invalidation).
    pub fn set_jacket(&mut self, jacket: Option<Arc<Texture>>, key: u64) {
        let effective_key = if jacket.is_some() { key.max(1) } else { 0 };
        if self.jacket_key != effective_key {
            self.custom_jacket = jacket.map(GpuTexture::from_texture);
            self.jacket_key = effective_key;
            self.hud_static_key = 0;
            self.hud_cache_key = 0;
            self.surfride_hud_key = 0;
            self.surfride_hud_static_key = 0;
            self.surfride_hud_live_key = 0;
        }
    }

    /// Sets the track number displayed in the top-right HUD card (`1..=99`).
    pub fn set_track_number(&mut self, track_number: u8) {
        let clamped = track_number.clamp(1, MAXIMUM_TRACK_NUMBER);
        if self.track_number != clamped {
            self.track_number = clamped;
            self.hud_static_key = 0;
            self.hud_cache_key = 0;
            self.surfride_hud_key = 0;
            self.surfride_hud_static_key = 0;
            self.surfride_hud_live_key = 0;
        }
    }

    /// Returns dynamic mesh buffers from a completed frame back to this recorder's pool so their
    /// backing allocations can be reused on the next frame without `mmap`/`munmap` page-fault churn.
    pub fn recycle_layers(&mut self, layers: Vec<Arc<MeshData>>) {
        for layer in layers {
            if layer.cacheable || self.dynamic_pool.len() >= MAXIMUM_POOLED_MESHES {
                continue;
            }
            if let Ok(mut data) = Arc::try_unwrap(layer) {
                data.clear();
                self.dynamic_pool.push_back(data);
            }
        }
    }

    fn take_pooled_mesh(&mut self, fallback_v: usize, fallback_d: usize) -> MeshData {
        if let Some(mut pooled) = self.dynamic_pool.pop_front() {
            pooled.clear();
            pooled.cacheable = false;
            pooled
        } else {
            MeshData {
                vertices: Vec::with_capacity(fallback_v),
                draws: Vec::with_capacity(fallback_d),
                commands: Vec::with_capacity(fallback_d),
                svo_cameras: Vec::new(),
                svo_lights: Vec::new(),
                svo_bones: Vec::new(),
                svo_draws: Vec::new(),
                cacheable: false,
            }
        }
    }

    /// Starts recording a new frame.
    pub fn begin_frame(&mut self) {
        let (v, d) = self.last_length;
        self.mesh = self.take_pooled_mesh(v, d);
        self.layers.clear();
        self.outer = None;
        self.height = self.view_height;
    }

    fn flush_dynamic_layer(&mut self) {
        if self.mesh.has_draws() {
            let next = self.take_pooled_mesh(0, 0);
            let chunk = std::mem::replace(&mut self.mesh, next);
            self.layers.push(Arc::new(chunk));
        }
    }

    /// Finishes the frame and returns its ordered mesh layers, preserving `Arc` identity on
    /// cached static layers (`sky`, `field`, `surfride_hud_mesh`, `surfride_hud_static_mesh`) for zero-copy GPU vertex reuse.
    pub fn finish_layers(&mut self) -> Vec<Arc<MeshData>> {
        self.flush_dynamic_layer();
        let is_cached = |m: &&Arc<MeshData>| {
            Arc::ptr_eq(m, &self.sky)
                || Arc::ptr_eq(m, &self.field)
                || Arc::ptr_eq(m, &self.surfride_hud_mesh)
                || Arc::ptr_eq(m, &self.surfride_hud_static_mesh)
        };
        let dynamic_v: usize = self
            .layers
            .iter()
            .filter(|m| !is_cached(m))
            .map(|m| m.vertices.len())
            .sum();
        let dynamic_d: usize = self
            .layers
            .iter()
            .filter(|m| !is_cached(m))
            .map(|m| m.draws.len())
            .sum();
        self.last_length = (dynamic_v, dynamic_d);
        std::mem::take(&mut self.layers)
    }

    /// Finishes the frame and returns a single merged mesh (for tests and offscreen callers).
    pub fn finish_frame(&mut self) -> Arc<MeshData> {
        let layers = self.finish_layers();
        if let [only] = layers.as_slice() {
            return Arc::clone(only);
        }
        let total_v: usize = layers.iter().map(|m| m.vertices.len()).sum();
        let total_d: usize = layers.iter().map(|m| m.draws.len()).sum();
        let total_c: usize = layers.iter().map(|m| m.commands.len().max(m.draws.len())).sum();
        let total_s: usize = layers.iter().map(|m| m.svo_draws.len()).sum();
        let mut merged = MeshData {
            vertices: Vec::with_capacity(total_v),
            draws: Vec::with_capacity(total_d),
            commands: Vec::with_capacity(total_c),
            svo_cameras: Vec::new(),
            svo_lights: Vec::new(),
            svo_bones: Vec::new(),
            svo_draws: Vec::with_capacity(total_s),
            cacheable: false,
        };
        for layer in &layers {
            append_mesh(&mut merged, layer);
        }
        Arc::new(merged)
    }

    /// The mesh recorded so far in the current frame.
    #[must_use]
    pub fn mesh(&self) -> &MeshData {
        &self.mesh
    }

    /// Resizes the view if needed and refreshes the 3D camera matrix.
    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.width != w || self.view_height != h {
            self.width = w;
            self.height = h;
            self.view_height = h;
            self.static_base_key = 0;
            self.hud_static_key = 0;
            self.hud_cache_key = 0;
            self.surfride_hud_key = 0;
            self.surfride_hud_static_key = 0;
            self.surfride_hud_live_key = 0;
            self.update_camera();
        }
    }

    /// Records `paint` into a separate mesh (with `height` limited to `height`) and returns it.
    fn record_segment(&mut self, height: u32, paint: impl FnOnce(&mut Self)) -> MeshData {
        let pooled = self.take_pooled_mesh(initial_capacity::SEGMENT_VERTICES, initial_capacity::SEGMENT_DRAWS);
        let outer = std::mem::replace(&mut self.mesh, pooled);
        let original_height = self.height;
        self.height = height;
        paint(self);
        self.height = original_height;
        std::mem::replace(&mut self.mesh, outer)
    }

    /// Records (or reuses cached) full-viewport HUD sprites and alpha-composites them over the frame.
    pub fn render_and_composite_hud<Fs, Fd>(
        &mut self,
        static_key: u64,
        full_key: u64,
        paint_static: Fs,
        paint_dynamic: Fd,
    ) where
        Fs: FnOnce(&mut Self),
        Fd: FnOnce(&mut Self),
    {
        let hud_height = self.height;
        let static_rebuilt = self.hud_static_key != static_key || self.hud_height != hud_height;
        if static_rebuilt {
            self.hud_static = self.record_segment(hud_height, paint_static);
            self.hud_static_key = static_key;
        }
        if static_rebuilt || self.hud_cache_key != full_key {
            self.hud_dynamic = self.record_segment(hud_height, paint_dynamic);
            self.hud_cache_key = full_key;
        }
        self.hud_height = hud_height;
        append_mesh(&mut self.mesh, &self.hud_static);
        append_mesh(&mut self.mesh, &self.hud_dynamic);
    }

    pub fn render_and_composite_surfride_hud(
        &mut self,
        key: u64,
        paint: impl FnOnce(&mut Self) -> Vec<crate::text_slot::SurfRideTextSlot>,
    ) -> Vec<crate::text_slot::SurfRideTextSlot> {
        let hud_height = self.height;
        if self.surfride_hud_key != key || self.hud_height != hud_height {
            let mut slots = Vec::new();
            let mut recorded = self.record_segment(hud_height, |framebuffer| {
                slots = paint(framebuffer);
            });
            recorded.cacheable = true;
            self.surfride_hud_mesh = Arc::new(recorded);
            self.surfride_hud_slots = slots;
            self.surfride_hud_key = key;
            self.hud_height = hud_height;
        }
        if self.surfride_hud_mesh.has_draws() {
            self.flush_dynamic_layer();
            self.layers.push(Arc::clone(&self.surfride_hud_mesh));
        }
        self.surfride_hud_slots.clone()
    }

    /// Caches event-driven SurfRide HUD layers (`cacheable = true`) separately from live per-frame
    /// animated layers (`L_Playing_Avatar`, rating/trophy shimmer, stock pop, clear flash).
    pub fn render_and_composite_surfride_hud_split(
        &mut self,
        static_key: u64,
        live_key: u64,
        paint_static: impl FnOnce(&mut Self) -> Vec<crate::text_slot::SurfRideTextSlot>,
        paint_live: impl FnOnce(&mut Self) -> Vec<crate::text_slot::SurfRideTextSlot>,
    ) -> Vec<crate::text_slot::SurfRideTextSlot> {
        let hud_height = self.height;
        if self.surfride_hud_static_key != static_key || self.hud_height != hud_height {
            let mut slots = Vec::new();
            let mut recorded = self.record_segment(hud_height, |framebuffer| {
                slots = paint_static(framebuffer);
            });
            recorded.cacheable = true;
            self.surfride_hud_static_mesh = Arc::new(recorded);
            self.surfride_hud_static_slots = slots;
            self.surfride_hud_static_key = static_key;
        }
        if self.surfride_hud_live_key != live_key || self.hud_height != hud_height {
            let mut slots = Vec::new();
            let recorded = self.record_segment(hud_height, |framebuffer| {
                slots = paint_live(framebuffer);
            });
            // Live animated HUD updates every frame: keep in dynamic VB (`cacheable = false`).
            self.surfride_hud_live_mesh = Arc::new(recorded);
            self.surfride_hud_live_slots = slots;
            self.surfride_hud_live_key = live_key;
        }
        self.hud_height = hud_height;
        if self.surfride_hud_static_mesh.has_draws() {
            self.flush_dynamic_layer();
            self.layers.push(Arc::clone(&self.surfride_hud_static_mesh));
        }
        if self.surfride_hud_live_mesh.has_draws() {
            self.flush_dynamic_layer();
            self.layers.push(Arc::clone(&self.surfride_hud_live_mesh));
        }
        if self.surfride_hud_live_slots.is_empty() {
            self.surfride_hud_static_slots.clone()
        } else {
            let mut merged = Vec::with_capacity(self.surfride_hud_static_slots.len() + self.surfride_hud_live_slots.len());
            merged.extend_from_slice(&self.surfride_hud_static_slots);
            merged.extend_from_slice(&self.surfride_hud_live_slots);
            merged
        }
    }

    /// Returns `true` if the static sky + field cache already matches `key`.
    #[inline]
    #[must_use]
    pub fn has_static_base(&self, key: u64) -> bool {
        key != 0 && self.static_base_key == key
    }

    /// Moves everything recorded so far this frame (the sky) into the static sky cache.
    pub fn capture_static_sky(&mut self) {
        let mut sky = std::mem::take(&mut self.mesh);
        sky.cacheable = true;
        self.sky = Arc::new(sky);
    }

    /// Starts recording the static field layer.
    pub fn clear_transparent(&mut self) {
        self.outer = Some(std::mem::take(&mut self.mesh));
    }

    /// Ends the static field layer started by [`Self::clear_transparent`] and caches it under `key`.
    pub fn capture_static_field(&mut self, key: u64) {
        let outer = self.outer.take().unwrap_or_default();
        let mut field = std::mem::replace(&mut self.mesh, outer);
        field.cacheable = true;
        self.field = Arc::new(field);
        self.static_base_key = key;
    }

    /// Emits the cached static sky layer without copying vertices.
    #[inline]
    pub fn blit_static_sky(&mut self) {
        if self.sky.has_draws() {
            self.flush_dynamic_layer();
            self.layers.push(Arc::clone(&self.sky));
        }
    }

    /// Emits the cached static field layer without copying vertices.
    #[inline]
    pub fn blit_static_field(&mut self) {
        if self.field.has_draws() {
            self.flush_dynamic_layer();
            self.layers.push(Arc::clone(&self.field));
        }
    }

    /// Switches the playfield camera between UMIGURI (`false`: 45° FOV) and CHUNITHM (`true`:
    /// `nf_gamecamera.afb` scaled by `16.0` with judge line shifted to `Z = 0`).
    pub fn set_chunithm_playfield_mode(&mut self, enabled: bool) {
        if self.chunithm_camera != enabled {
            self.chunithm_camera = enabled;
            self.static_base_key = 0;
        }
        self.update_camera();
    }

    /// Returns whether the active playfield camera is CHUNITHM's `nf_gamecamera`.
    #[must_use]
    pub const fn is_chunithm_playfield_mode(&self) -> bool {
        self.chunithm_camera
    }

    /// Returns `(eye, target)` for the currently active playfield camera (for 3D VFX billboards/lighting).
    #[must_use]
    pub const fn active_camera_eye_target(&self) -> ([f32; 3], [f32; 3]) {
        if self.chunithm_camera {
            (chunithm_camera::EYE, chunithm_camera::TARGET)
        } else {
            ([0.0, umiguri_camera::EYE_Y, umiguri_camera::EYE_Z], [0.0, umiguri_camera::TARGET_Y, umiguri_camera::TARGET_Z])
        }
    }

    /// Computes the active playfield 3D camera matrix:
    /// - CHUNITHM mode: `nf_gamecamera.afb` scaled ×16 with judge line shifted from `Z=-65` to `Z=0`:
    ///   `perspective(27.5°, aspect, 16, 24000) * lookAt((0, 912, 1744), (0, 48, -1304), (0, 1, 0))`
    /// - UMIGURI mode:
    ///   `perspective(45°, aspect, 0.1, 5120) * lookAt((0, 850, 850), (0, -290, -1536), (0, 1, 0)) * translate(0, 0, -6)`.
    fn update_camera(&mut self) {
        if self.chunithm_camera {
            self.set_custom_camera(
                chunithm_camera::EYE,
                chunithm_camera::TARGET,
                [0.0, 1.0, 0.0],
                chunithm_camera::FIELD_OF_VIEW_DEGREES,
                chunithm_camera::NEAR,
                chunithm_camera::FAR,
            );
            return;
        }

        let aspect = self.width as f32 / self.view_height.max(1) as f32;
        let f = 1.0 / (umiguri_camera::FIELD_OF_VIEW_DEGREES.to_radians() * 0.5).tan();
        let near = umiguri_camera::NEAR;
        let far = umiguri_camera::FAR;

        let projection = [
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];

        // lookAt((0, 850, 850), (0, -290, -1536), (0, 1, 0))
        let eye = [0.0_f32, umiguri_camera::EYE_Y, umiguri_camera::EYE_Z];
        let target = [0.0_f32, umiguri_camera::TARGET_Y, umiguri_camera::TARGET_Z];
        let forward = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
        let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);

        let view = [
            [right[0], right[1], right[2], -dot(right, eye)],
            [up[0], up[1], up[2], -dot(up, eye)],
            [-forward[0], -forward[1], -forward[2], dot(forward, eye)],
            [0.0, 0.0, 0.0, 1.0],
        ];

        // Model translate(0, 0, -6) (`Fi()` line 181195)
        let model = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, umiguri_camera::WORLD_OFFSET_Z],
            [0.0, 0.0, 0.0, 1.0],
        ];

        let view_model = matrix4_multiply(view, model);
        self.view_matrix = view_model;
        self.eye_position = eye;
        self.mvp = matrix4_multiply(projection, view_model);
    }

    /// Overrides the 3D view-projection matrix for an AcroArts 3D stage camera (`SglBasicCamera2`).
    /// Call [`Self::restore_playfield_camera`] when returning to playfield/note rendering.
    pub fn set_custom_camera(
        &mut self,
        eye: [f32; 3],
        target: [f32; 3],
        up: [f32; 3],
        fov_degrees: f32,
        near: f32,
        far: f32,
    ) {
        let aspect = self.width as f32 / self.view_height.max(1) as f32;
        let fov = fov_degrees.clamp(custom_camera_limit::MINIMUM_FIELD_OF_VIEW_DEGREES, custom_camera_limit::MAXIMUM_FIELD_OF_VIEW_DEGREES);
        let f = 1.0 / (fov.to_radians() * 0.5).tan();
        // Stage cameras go down to near 0.01; only guard against a degenerate frustum.
        let near = near.max(custom_camera_limit::MINIMUM_NEAR);
        let far = far.max(near * custom_camera_limit::MINIMUM_FAR_TO_NEAR_RATIO + custom_camera_limit::MINIMUM_FAR_MARGIN);
        let projection = [
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];
        let forward = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
        let mut right = cross(forward, up);
        if dot(right, right) < custom_camera_limit::MINIMUM_SQUARED_RIGHT_LENGTH {
            right = [1.0, 0.0, 0.0];
        } else {
            right = normalize(right);
        }
        let camera_up = cross(right, forward);
        let view = [
            [right[0], right[1], right[2], -dot(right, eye)],
            [camera_up[0], camera_up[1], camera_up[2], -dot(camera_up, eye)],
            [-forward[0], -forward[1], -forward[2], dot(forward, eye)],
            [0.0, 0.0, 0.0, 1.0],
        ];
        self.view_matrix = view;
        self.eye_position = eye;
        self.mvp = matrix4_multiply(projection, view);
    }

    #[must_use]
    pub fn current_svo_camera(&self) -> SvoCameraGpu {
        SvoCameraGpu {
            view_proj: self.mvp,
            view_rows: [self.view_matrix[0], self.view_matrix[1], self.view_matrix[2]],
            eye_pos: [self.eye_position[0], self.eye_position[1], self.eye_position[2], 1.0],
        }
    }

    #[expect(clippy::float_cmp, reason = "exact deduplication of identical per-pass GPU camera uniforms")]
    pub fn push_svo_camera(&mut self) -> u32 {
        let camera = self.current_svo_camera();
        if let Some(last) = self.mesh.svo_cameras.last()
            && last.view_proj == camera.view_proj
            && last.view_rows == camera.view_rows
            && last.eye_pos == camera.eye_pos
        {
            return (self.mesh.svo_cameras.len() - 1) as u32;
        }
        let index = self.mesh.svo_cameras.len() as u32;
        self.mesh.svo_cameras.push(camera);
        index
    }

    #[expect(clippy::float_cmp, reason = "exact deduplication of identical per-pass GPU light uniforms")]
    pub fn push_svo_lights(&mut self, lights: SvoLightsGpu) -> u32 {
        if let Some(last) = self.mesh.svo_lights.last()
            && last.ambient == lights.ambient
            && last.hemi_dir == lights.hemi_dir
            && last.hemi_sky == lights.hemi_sky
            && last.hemi_ground == lights.hemi_ground
            && last.parallel_dir == lights.parallel_dir
            && last.parallel_color == lights.parallel_color
            && last.point_pos_end == lights.point_pos_end
            && last.point_color_invspan == lights.point_color_invspan
            && last.rim_color_bias == lights.rim_color_bias
            && last.rim_power_enable == lights.rim_power_enable
            && last.fog_color == lights.fog_color
            && last.fog_range == lights.fog_range
            && last.fog_height == lights.fog_height
            && last.counts == lights.counts
            && last.parallel_masks == lights.parallel_masks
            && last.point_masks == lights.point_masks
        {
            return (self.mesh.svo_lights.len() - 1) as u32;
        }
        let index = self.mesh.svo_lights.len() as u32;
        self.mesh.svo_lights.push(lights);
        index
    }

    pub fn push_svo_bones(&mut self, bones: &[SvoBoneGpu]) -> (u32, u32) {
        if bones.is_empty() {
            return (0, 0);
        }
        let offset = self.mesh.svo_bones.len() as u32;
        self.mesh.svo_bones.extend_from_slice(bones);
        (offset, bones.len() as u32)
    }

    pub fn push_svo_draw(&mut self, draw: SvoDraw) {
        let index = self.mesh.svo_draws.len() as u32;
        self.mesh.svo_draws.push(draw);
        self.mesh.commands.push(MeshCommand::Svo(index));
    }

    /// Restores the default UMIGURI playfield 3D camera.
    pub fn restore_playfield_camera(&mut self) {
        self.update_camera();
    }

    /// Switches between the main playfield camera (`false`) and UMIGURI's 75° background tile camera (`true`).
    pub fn set_background_camera(&mut self, enabled: bool) {
        if enabled {
            self.set_custom_camera(background_camera::EYE, background_camera::TARGET, [0.0, 1.0, 0.0], background_camera::FIELD_OF_VIEW_DEGREES, background_camera::NEAR, background_camera::FAR);
        } else {
            self.restore_playfield_camera();
        }
    }

    /// Framebuffer pixel `(x, y)` as a clip-space position of the whole view.
    #[inline]
    fn px_clip(&self, x: f32, y: f32) -> [f32; 4] {
        [2.0 * x / self.width as f32 - 1.0, 1.0 - 2.0 * y / self.view_height as f32, 0.0, 1.0]
    }

    /// The draw state shared by a run of triangles.
    fn state(texture: Option<&GpuTexture>, blend: MeshBlend, shade: MeshShade, wrap: [MeshWrap; 2], max_lod: u32) -> MeshDraw {
        MeshDraw {
            first: 0,
            count: 0,
            texture: texture.map(|t| Arc::clone(&t.mesh)),
            texture1: None,
            blend,
            shade,
            cover: false,
            wrap,
            wrap1: [MeshWrap::Clamp; 2],
            max_lod,
            max_lod1: 0,
        }
    }

    /// Appends triangles (`vertices.len()` a multiple of 3) with state `d`.
    fn push(&mut self, vertices: &[MeshVertex], mut d: MeshDraw) {
        if vertices.is_empty() {
            return;
        }
        d.first = self.mesh.vertices.len() as u32;
        d.count = vertices.len() as u32;
        self.mesh.vertices.extend_from_slice(vertices);
        push_draw(&mut self.mesh, d);
    }

    /// Appends a 2D quad `[top_left, top_right, bottom_right, bottom_left]` as two triangles.
    fn push_quad(&mut self, q: &[MeshVertex; 4], d: MeshDraw) {
        self.push(&[q[0], q[1], q[2], q[0], q[2], q[3]], d);
    }

    /// Clips `rect` (pixels) to the current target rows `0..height` and columns `0..width`.
    fn clip_rectangle(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Option<(f32, f32, f32, f32)> {
        let x0 = x0.max(0.0);
        let y0 = y0.max(0.0);
        let x1 = x1.min(self.width as f32);
        let y1 = y1.min(self.height as f32);
        (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
    }

    /// A 2D quad over `(x0, y0)..(x1, y1)` with per-corner colors `[top_left, top_right, bottom_right, bottom_left]`.
    fn quad_2d(&self, x0: f32, y0: f32, x1: f32, y1: f32, colors: [[f32; 4]; 4]) -> [MeshVertex; 4] {
        let v = |x: f32, y: f32, c: [f32; 4]| MeshVertex { pos: self.px_clip(x, y), color: c, ..MeshVertex::default() };
        [v(x0, y0, colors[0]), v(x1, y0, colors[1]), v(x1, y1, colors[2]), v(x0, y1, colors[3])]
    }

    fn solid_2d(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, colors: [[f32; 4]; 4], blend: BlendMode) {
        let q = self.quad_2d(x0, y0, x1, y1, colors);
        self.push_quad(&q, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Fills the view with a bilinear 4-corner diagonal gradient (`_default_umiguri_new` sky).
    pub fn clear_corner_gradient(&mut self, top_left: [u8; 3], top_right: [u8; 3], bottom_left: [u8; 3], bottom_right: [u8; 3]) {
        // Pixel `(x, y)` takes `tx = x / (w - 1)`, `ty = y / (h - 1)`; a grid of quads keeps the
        // bilinear blend close to exact (each triangle interpolates linearly).
        const CELLS: usize = 8;
        let w = self.width as f32;
        let h = self.height as f32;
        let inverse_w = 1.0 / (w - 1.0).max(1.0);
        let inverse_height = 1.0 / (h - 1.0).max(1.0);
        let color = |x: f32, y: f32| -> [f32; 4] {
            let tx = (x - 0.5) * inverse_w;
            let ty = (y - 0.5) * inverse_height;
            let mut c = [1.0; 4];
            for (ch, slot) in c.iter_mut().take(3).enumerate() {
                let l = f32::from(top_left[ch]) * (1.0 - ty) + f32::from(bottom_left[ch]) * ty;
                let r = f32::from(top_right[ch]) * (1.0 - ty) + f32::from(bottom_right[ch]) * ty;
                *slot = (l * (1.0 - tx) + r * tx) / 255.0;
            }
            c
        };
        for j in 0..CELLS {
            let y0 = h * j as f32 / CELLS as f32;
            let y1 = h * (j + 1) as f32 / CELLS as f32;
            for i in 0..CELLS {
                let x0 = w * i as f32 / CELLS as f32;
                let x1 = w * (i + 1) as f32 / CELLS as f32;
                let colors = [color(x0, y0), color(x1, y0), color(x1, y1), color(x0, y1)];
                self.solid_2d(x0, y0, x1, y1, colors, BlendMode::Alpha);
            }
        }
    }

    /// Draws one of UMIGURI's 8 pulsing `bg_plates` with a vertical alpha gradient.
    pub fn fill_2d_plate_sky(&mut self, y0: i32, y1: i32, rgb: [u8; 3], top_alpha: f32, bot_alpha: f32) {
        let min_y = y0.clamp(0, self.height as i32);
        let max_y = y1.clamp(0, self.height as i32);
        if min_y >= max_y || (top_alpha <= MINIMUM_PLATE_ALPHA && bot_alpha <= MINIMUM_PLATE_ALPHA) {
            return;
        }
        let span_y = (y1 - y0).max(1) as f32;
        let c = |y: f32| -> [f32; 4] {
            let t = (y - 0.5 - y0 as f32) / span_y;
            let a = top_alpha + (bot_alpha - top_alpha) * t;
            [f32::from(rgb[0]) / 255.0, f32::from(rgb[1]) / 255.0, f32::from(rgb[2]) / 255.0, a]
        };
        let (top, bot) = (c(min_y as f32), c(max_y as f32));
        self.solid_2d(0.0, min_y as f32, self.width as f32, max_y as f32, [top, top, bot, bot], BlendMode::Alpha);
    }

    /// Fills the view with a vertical gradient `top -> mid -> bottom`, `mid` at `mid_y` (`0..1`).
    pub fn clear_vertical_gradient(&mut self, top: [u8; 3], mid: [u8; 3], bottom: [u8; 3], mid_y: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let rgb = |c: [u8; 3]| [f32::from(c[0]) / 255.0, f32::from(c[1]) / 255.0, f32::from(c[2]) / 255.0, 1.0];
        let lerp = |a: [f32; 4], b: [f32; 4], u: f32| -> [f32; 4] {
            [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u, 1.0]
        };
        // Row `y` takes `t = y / h`.
        let t_at = |y: f32| (y - 0.5) / h;
        let y_mid = (mid_y * h + 0.5).clamp(0.0, h);
        let (top_c, mid_c, bot_c) = (rgb(top), rgb(mid), rgb(bottom));
        let upper = |y: f32| lerp(top_c, mid_c, t_at(y) / mid_y.max(MINIMUM_GRADIENT_SPAN));
        let lower = |y: f32| lerp(mid_c, bot_c, (t_at(y) - mid_y) / (1.0 - mid_y).max(MINIMUM_GRADIENT_SPAN));
        if y_mid > 0.0 {
            let (a, b) = (upper(0.0), upper(y_mid));
            self.solid_2d(0.0, 0.0, w, y_mid, [a, a, b, b], BlendMode::Alpha);
        }
        if y_mid < h {
            let (a, b) = (lower(y_mid), lower(h));
            self.solid_2d(0.0, y_mid, w, h, [a, a, b, b], BlendMode::Alpha);
        }
    }

    /// Draws a 2D translucent full-width band (`_default_umiguri_new` animated purple bands).
    pub fn fill_2d_rectangle_sky(&mut self, y0: i32, y1: i32, rgba: [u8; 4]) {
        self.fill_2d_rectangle(0, y0, self.width as i32, y1, rgba, BlendMode::Alpha);
    }

    /// Draws a 2D translucent rectangle.
    pub fn fill_2d_rectangle(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rgba: [u8; 4], blend: BlendMode) {
        if rgba[3] == 0 {
            return;
        }
        let Some((x0, y0, x1, y1)) = self.clip_rectangle(x0 as f32, y0 as f32, x1 as f32, y1 as f32) else { return };
        let c = rgba.map(|v| f32::from(v) / 255.0);
        self.solid_2d(x0, y0, x1, y1, [c; 4], blend);
    }

    /// Blits a 2D texture sub-rectangle `source = (sx, sy, sw, sh)` (in texels) into destination
    /// rectangle `destination = (delta_x, delta_y, dw, dh)` (in view pixels), trilinearly filtered and clamped to `source`.
    pub fn blit_2d_sprite(
        &mut self,
        texture: &GpuTexture,
        source: (f32, f32, f32, f32),
        destination: (f32, f32, f32, f32),
        tint: [f32; 4],
        blend: BlendMode,
    ) {
        let (sx, sy, sw, sh) = source;
        let (delta_x, delta_y, dw, dh) = destination;
        if sw <= 0.0 || sh <= 0.0 || dw <= MINIMUM_SPRITE_SIZE || dh <= MINIMUM_SPRITE_SIZE || tint[3] <= MINIMUM_TINT_ALPHA {
            return;
        }
        // Use exact destination bounds so fractional offsets never expand outward and smear
        // opaque border texels above/below tight sprite-sheet glyphs.
        let Some((x0, y0, x1, y1)) = self.clip_rectangle(delta_x, delta_y, delta_x + dw, delta_y + dh) else {
            return;
        };
        let tw = texture.width as f32;
        let th = texture.height as f32;
        let u = |x: f32| (sx + (x - delta_x) * (sw / dw)) / tw;
        let v = |y: f32| (sy + (y - delta_y) * (sh / dh)) / th;
        let x_min = sx.floor().clamp(0.0, tw - 1.0);
        let x_max = (sx + sw - 1.0).ceil().clamp(x_min, tw - 1.0);
        let y_min = sy.floor().clamp(0.0, th - 1.0);
        let y_max = (sy + sh - 1.0).ceil().clamp(y_min, th - 1.0);
        let color = tint.map(|c| c.clamp(0.0, 1.0));
        let vertex = |x: f32, y: f32| MeshVertex {
            pos: self.px_clip(x, y),
            uv: [u(x), v(y), 0.0, 0.0],
            color,
            aa: [x_min, y_min, x_max, y_max],
            extra: [1.0, 0.0, 0.0, 0.0],
        };
        let q = [vertex(x0, y0), vertex(x1, y0), vertex(x1, y1), vertex(x0, y1)];
        let full_texture = sw >= tw - 1.0 && sh >= th - 1.0;
        let min_dimension = sw.min(sh);
        let safe_crop_lod = if min_dimension >= crop_mip::TWO_LEVELS_MINIMUM_SIZE { crop_mip::MAXIMUM_LEVELS } else { u32::from(min_dimension >= crop_mip::ONE_LEVEL_MINIMUM_SIZE) };
        let max_lod = if full_texture { texture.mips } else { texture.mips.min(safe_crop_lod) };
        self.push_quad(&q, Self::state(Some(texture), blend.mesh(), MeshShade::TexturedLinear, [MeshWrap::Clamp; 2], max_lod));
    }

    /// Draws an arbitrary 2D textured quad `[tl, tr, br, bl]` in pixel coordinates with UV wrapping.
    pub fn blit_2d_quad(
        &mut self,
        points: [[f32; 2]; 4],
        uvs: [[f32; 2]; 4],
        texture: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        tint: [f32; 4],
        blend: BlendMode,
    ) {
        if tint[3] <= MINIMUM_TINT_ALPHA {
            return;
        }
        let color = tint.map(|c| c.clamp(0.0, 1.0));
        let q: [MeshVertex; 4] = std::array::from_fn(|i| MeshVertex {
            pos: self.px_clip(points[i][0], points[i][1]),
            uv: [uvs[i][0], uvs[i][1], 0.0, 0.0],
            color,
            ..MeshVertex::default()
        });
        self.push_quad(&q, Self::state(Some(texture), blend.mesh(), MeshShade::TexturedLinear, [mesh_wrap(wrap.0), mesh_wrap(wrap.1)], texture.mips));
    }

    /// Draws an arbitrary 2D textured quad `[tl, tr, br, bl]` in pixel coordinates with per-corner
    /// colors and texel clamping to `source = (sx, sy, sw, sh)` (used by SurfRide `CIMG`/`CSLI`).
    pub fn blit_2d_quad_clamped(
        &mut self,
        points: [[f32; 2]; 4],
        texture: &GpuTexture,
        source: (f32, f32, f32, f32),
        colors: [[f32; 4]; 4],
        blend: BlendMode,
    ) {
        self.blit_2d_quad_clamped_flipped(points, texture, source, colors, blend, false, false);
    }

    pub fn blit_2d_quad_clamped_flipped(
        &mut self,
        points: [[f32; 2]; 4],
        texture: &GpuTexture,
        source: (f32, f32, f32, f32),
        colors: [[f32; 4]; 4],
        blend: BlendMode,
        flip_x: bool,
        flip_y: bool,
    ) {
        let (sx, sy, sw, sh) = source;
        if sw <= 0.0 || sh <= 0.0 || colors.iter().all(|c| c[3] <= MINIMUM_TINT_ALPHA) {
            return;
        }
        let tw = texture.width as f32;
        let th = texture.height as f32;
        let (u0, u1) = if flip_x { ((sx + sw) / tw, sx / tw) } else { (sx / tw, (sx + sw) / tw) };
        let (v0, v1) = if flip_y { ((sy + sh) / th, sy / th) } else { (sy / th, (sy + sh) / th) };
        let uvs = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        let x_min = sx.floor().clamp(0.0, tw - 1.0);
        let x_max = (sx + sw - 1.0).ceil().clamp(x_min, tw - 1.0);
        let y_min = sy.floor().clamp(0.0, th - 1.0);
        let y_max = (sy + sh - 1.0).ceil().clamp(y_min, th - 1.0);
        let q: [MeshVertex; 4] = std::array::from_fn(|i| MeshVertex {
            pos: self.px_clip(points[i][0], points[i][1]),
            uv: [uvs[i][0], uvs[i][1], 0.0, 0.0],
            color: colors[i].map(|c| c.clamp(0.0, 1.0)),
            aa: [x_min, y_min, x_max, y_max],
            extra: [1.0, 0.0, 0.0, 0.0],
        });
        let full_texture = sw >= tw - 1.0 && sh >= th - 1.0;
        let min_dimension = sw.min(sh);
        let safe_crop_lod = if min_dimension >= crop_mip::TWO_LEVELS_MINIMUM_SIZE { crop_mip::MAXIMUM_LEVELS } else { u32::from(min_dimension >= crop_mip::ONE_LEVEL_MINIMUM_SIZE) };
        let max_lod = if full_texture { texture.mips } else { texture.mips.min(safe_crop_lod) };
        self.push_quad(&q, Self::state(Some(texture), blend.mesh(), MeshShade::TexturedLinear, [MeshWrap::Clamp; 2], max_lod));
    }

    /// Draws a 2D or 3D-projected dual-textured quad (`texture0` base + `texture1` mask) on the GPU
    /// without CPU crop baking.
    #[expect(clippy::too_many_arguments, reason = "dual-textured quad with per-texture crops and colors")]
    pub fn blit_2d_quad_dual_masked(
        &mut self,
        points3: [[f32; 3]; 4],
        is_3d: bool,
        texture0: &GpuTexture,
        uv0: [[f32; 2]; 4],
        texture1: &GpuTexture,
        uv1: [[f32; 2]; 4],
        colors: [[f32; 4]; 4],
        blend: BlendMode,
        shade: MeshShade,
    ) {
        if colors.iter().all(|c| c[3] <= MINIMUM_TINT_ALPHA) {
            return;
        }
        let q: [MeshVertex; 4] = std::array::from_fn(|i| {
            let mut position = self.px_clip(points3[i][0], points3[i][1]);
            if is_3d {
                let w = points3[i][2].max(MINIMUM_PROJECTED_W);
                position = [position[0] * w, position[1] * w, 0.0, w];
            }
            MeshVertex {
                pos: position,
                uv: [uv0[i][0], uv0[i][1], 0.0, 0.0],
                color: colors[i].map(|c| c.clamp(0.0, 1.0)),
                aa: [0.0; 4],
                extra: [0.0, 0.0, uv1[i][0], uv1[i][1]],
            }
        });
        let mut d = Self::state(Some(texture0), blend.mesh(), shade, [MeshWrap::Clamp; 2], 0);
        d.texture1 = Some(Arc::clone(&texture1.mesh));
        d.wrap1 = [MeshWrap::Clamp; 2];
        d.max_lod1 = 0;
        self.push_quad(&q, d);
    }

    /// Draws a clipped convex 2D dual-textured polygon (fan-triangulated) for stencil-masked
    /// SurfRide `crop0` + `crop1` casts without CPU texture baking.
    pub fn blit_2d_polygon_dual_masked(
        &mut self,
        vertices: &[DualMaskedVertex],
        texture0: &GpuTexture,
        texture1: &GpuTexture,
        blend: BlendMode,
        shade: MeshShade,
    ) {
        if vertices.len() < 3 || vertices.iter().all(|v| v.3[3] <= MINIMUM_TINT_ALPHA) {
            return;
        }
        let to_mv = |v: DualMaskedVertex| MeshVertex {
            pos: self.px_clip(v.0[0], v.0[1]),
            uv: [v.1[0], v.1[1], 0.0, 0.0],
            color: v.3.map(|c| c.clamp(0.0, 1.0)),
            aa: [0.0; 4],
            extra: [0.0, 0.0, v.2[0], v.2[1]],
        };
        let mut triangles = Vec::with_capacity((vertices.len() - 2) * 3);
        let v0 = to_mv(vertices[0]);
        for i in 1..(vertices.len() - 1) {
            triangles.push(v0);
            triangles.push(to_mv(vertices[i]));
            triangles.push(to_mv(vertices[i + 1]));
        }
        let mut d = Self::state(Some(texture0), blend.mesh(), shade, [MeshWrap::Clamp; 2], 0);
        d.texture1 = Some(Arc::clone(&texture1.mesh));
        d.wrap1 = [MeshWrap::Clamp; 2];
        d.max_lod1 = 0;
        self.push(&triangles, d);
    }

    /// Draws an arbitrary 2D solid/vertex-colored quad `[p0, p1, p2, p3]` in pixel coordinates.
    pub fn draw_2d_solid_quad(&mut self, points: [[f32; 2]; 4], colors: [[f32; 4]; 4], blend: BlendMode) {
        let q: [MeshVertex; 4] = std::array::from_fn(|i| MeshVertex {
            pos: self.px_clip(points[i][0], points[i][1]),
            color: colors[i],
            ..MeshVertex::default()
        });
        self.push_quad(&q, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a perspective-projected textured quad `[tl, tr, br, bl]` where each point carries
    /// `(screen_x, screen_y, clip_w)` so the GPU performs perspective-correct UV/color interpolation.
    pub fn blit_2d_quad_projected(
        &mut self,
        points: [[f32; 3]; 4],
        texture: &GpuTexture,
        source: (f32, f32, f32, f32),
        colors: [[f32; 4]; 4],
        blend: BlendMode,
        flip_x: bool,
        flip_y: bool,
    ) {
        let (sx, sy, sw, sh) = source;
        if sw <= 0.0 || sh <= 0.0 || colors.iter().all(|c| c[3] <= MINIMUM_TINT_ALPHA) {
            return;
        }
        let tw = texture.width as f32;
        let th = texture.height as f32;
        let (u0, u1) = if flip_x { ((sx + sw) / tw, sx / tw) } else { (sx / tw, (sx + sw) / tw) };
        let (v0, v1) = if flip_y { ((sy + sh) / th, sy / th) } else { (sy / th, (sy + sh) / th) };
        let uvs = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        let x_min = sx.floor().clamp(0.0, tw - 1.0);
        let x_max = (sx + sw - 1.0).ceil().clamp(x_min, tw - 1.0);
        let y_min = sy.floor().clamp(0.0, th - 1.0);
        let y_max = (sy + sh - 1.0).ceil().clamp(y_min, th - 1.0);
        let q: [MeshVertex; 4] = std::array::from_fn(|i| {
            let w = points[i][2].max(MINIMUM_PROJECTED_W);
            let clip = self.px_clip(points[i][0], points[i][1]);
            MeshVertex {
                pos: [clip[0] * w, clip[1] * w, 0.0, w],
                uv: [uvs[i][0], uvs[i][1], 0.0, 0.0],
                color: colors[i].map(|c| c.clamp(0.0, 1.0)),
                aa: [x_min, y_min, x_max, y_max],
                extra: [1.0, 0.0, 0.0, 0.0],
            }
        });
        let full_texture = sw >= tw - 1.0 && sh >= th - 1.0;
        let min_dimension = sw.min(sh);
        let safe_crop_lod = if min_dimension >= crop_mip::TWO_LEVELS_MINIMUM_SIZE { crop_mip::MAXIMUM_LEVELS } else { u32::from(min_dimension >= crop_mip::ONE_LEVEL_MINIMUM_SIZE) };
        let max_lod = if full_texture { texture.mips } else { texture.mips.min(safe_crop_lod) };
        self.push_quad(&q, Self::state(Some(texture), blend.mesh(), MeshShade::TexturedLinear, [MeshWrap::Clamp; 2], max_lod));
    }

    /// Draws a clipped convex 2D textured polygon (fan-triangulated) with texel clamping to `source`.
    /// Each vertex is `(screen_x, screen_y, u, v, color)`.
    pub fn blit_2d_polygon_clamped(
        &mut self,
        vertices: &[([f32; 2], [f32; 2], [f32; 4])],
        texture: &GpuTexture,
        source: (f32, f32, f32, f32),
        blend: BlendMode,
    ) {
        let (sx, sy, sw, sh) = source;
        if vertices.len() < 3 || sw <= 0.0 || sh <= 0.0 || vertices.iter().all(|v| v.2[3] <= MINIMUM_TINT_ALPHA) {
            return;
        }
        let tw = texture.width as f32;
        let th = texture.height as f32;
        let x_min = sx.floor().clamp(0.0, tw - 1.0);
        let x_max = (sx + sw - 1.0).ceil().clamp(x_min, tw - 1.0);
        let y_min = sy.floor().clamp(0.0, th - 1.0);
        let y_max = (sy + sh - 1.0).ceil().clamp(y_min, th - 1.0);
        let to_mv = |v: ([f32; 2], [f32; 2], [f32; 4])| MeshVertex {
            pos: self.px_clip(v.0[0], v.0[1]),
            uv: [v.1[0], v.1[1], 0.0, 0.0],
            color: v.2.map(|c| c.clamp(0.0, 1.0)),
            aa: [x_min, y_min, x_max, y_max],
            extra: [1.0, 0.0, 0.0, 0.0],
        };
        let mut triangles = Vec::with_capacity((vertices.len() - 2) * 3);
        let v0 = to_mv(vertices[0]);
        for i in 1..(vertices.len() - 1) {
            triangles.push(v0);
            triangles.push(to_mv(vertices[i]));
            triangles.push(to_mv(vertices[i + 1]));
        }
        let full_texture = sw >= tw - 1.0 && sh >= th - 1.0;
        let min_dimension = sw.min(sh);
        let safe_crop_lod = if min_dimension >= crop_mip::TWO_LEVELS_MINIMUM_SIZE { crop_mip::MAXIMUM_LEVELS } else { u32::from(min_dimension >= crop_mip::ONE_LEVEL_MINIMUM_SIZE) };
        let max_lod = if full_texture { texture.mips } else { texture.mips.min(safe_crop_lod) };
        self.push(&triangles, Self::state(Some(texture), blend.mesh(), MeshShade::TexturedLinear, [MeshWrap::Clamp; 2], max_lod));
    }

    /// Draws a clipped convex 2D solid/vertex-colored polygon (fan-triangulated).
    pub fn draw_2d_solid_polygon(&mut self, vertices: &[([f32; 2], [f32; 4])], blend: BlendMode) {
        if vertices.len() < 3 || vertices.iter().all(|v| v.1[3] <= MINIMUM_TINT_ALPHA) {
            return;
        }
        let to_mv = |v: ([f32; 2], [f32; 4])| MeshVertex {
            pos: self.px_clip(v.0[0], v.0[1]),
            color: v.1.map(|c| c.clamp(0.0, 1.0)),
            ..MeshVertex::default()
        };
        let mut triangles = Vec::with_capacity((vertices.len() - 2) * 3);
        let v0 = to_mv(vertices[0]);
        for i in 1..(vertices.len() - 1) {
            triangles.push(v0);
            triangles.push(to_mv(vertices[i]));
            triangles.push(to_mv(vertices[i + 1]));
        }
        self.push(&triangles, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a 3D textured quad (`[v0, v1, v2, v3]` in winding order `0-1-2`, `0-2-3`).
    pub fn draw_quad_textured(
        &mut self,
        quad: [Vertex; 4],
        texture: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        self.draw_quad_textured_inner(quad, texture, wrap, blend, tint, false);
    }

    /// Draws a 3D textured quad with mip-selected bilinear filtering (static field/wall passes).
    pub fn draw_quad_textured_bilinear(
        &mut self,
        quad: [Vertex; 4],
        texture: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        self.draw_quad_textured_inner(quad, texture, wrap, blend, tint, true);
    }

    /// Draw state of a 3D textured draw, with the rasterizer's mip caps: 4 for bilinear, 2 for
    /// clamped atlases (keeps packed cells from bleeding), 3 for tiled textures.
    fn textured_state(texture: &GpuTexture, wrap: (WrapMode, WrapMode), blend: BlendMode, bilinear: bool) -> MeshDraw {
        let clamp_both = wrap.0 == WrapMode::Clamp && wrap.1 == WrapMode::Clamp;
        let max_lod = if bilinear {
            texture.mips.min(mip_cap::BILINEAR)
        } else if clamp_both {
            texture.mips.min(mip_cap::CLAMPED_ATLAS)
        } else {
            texture.mips.min(mip_cap::TILED)
        };
        // The rasterizer filtered bilinearly only when both axes clamp.
        let shade = if bilinear && clamp_both { MeshShade::TexturedLinear } else { MeshShade::Textured };
        Self::state(Some(texture), blend.mesh(), shade, [mesh_wrap(wrap.0), mesh_wrap(wrap.1)], max_lod)
    }

    fn draw_quad_textured_inner(
        &mut self,
        quad: [Vertex; 4],
        texture: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
        bilinear: bool,
    ) {
        if tint[3] <= MINIMUM_TINT_ALPHA {
            return;
        }
        let tinted = quad.map(|v| Vertex { color: std::array::from_fn(|i| v.color[i] * tint[i]), ..v });
        let d = Self::textured_state(texture, wrap, blend, bilinear);
        self.quad_3d(tinted, d);
    }

    /// Draws a 3D untextured solid/vertex-colored quad (`[v0, v1, v2, v3]`).
    pub fn draw_quad_solid(&mut self, quad: [Vertex; 4], blend: BlendMode) {
        self.quad_3d(quad, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a single 3D textured triangle with near-plane clipping and perspective-correct UVs.
    pub fn draw_triangle_textured(
        &mut self,
        triangle: [Vertex; 3],
        texture: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        if tint[3] <= MINIMUM_TINT_ALPHA {
            return;
        }
        let tinted = triangle.map(|v| Vertex { color: std::array::from_fn(|i| v.color[i] * tint[i]), ..v });
        let d = Self::textured_state(texture, wrap, blend, false);
        self.triangle_3d(tinted, d);
    }

    /// Draws a single 3D untextured triangle with near-plane clipping and vertex color interpolation.
    pub fn draw_triangle_solid(&mut self, triangle: [Vertex; 3], blend: BlendMode) {
        self.triangle_3d(triangle, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a 3D textured triangle with explicit depth-buffer mode and bilinear filtering.
    pub fn draw_triangle_textured_depth(
        &mut self,
        triangle: [Vertex; 3],
        texture: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
    ) {
        let max_lod = if bilinear { texture.mips.min(mip_cap::BILINEAR) } else { texture.mips.min(mip_cap::TILED) };
        let shade = if bilinear { MeshShade::TexturedLinear } else { MeshShade::Textured };
        let d = Self::state(
            Some(texture),
            blend.mesh_with_depth(depth),
            shade,
            [mesh_wrap(wrap.0), mesh_wrap(wrap.1)],
            max_lod,
        );
        self.triangle_3d(triangle, d);
    }

    /// Draws a 3D untextured triangle with explicit depth-buffer mode.
    pub fn draw_triangle_solid_depth(&mut self, triangle: [Vertex; 3], blend: BlendMode, depth: DepthMode) {
        self.triangle_3d(triangle, Self::state(None, blend.mesh_with_depth(depth), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    #[expect(clippy::too_many_arguments, reason = "batched 3D mesh submission")]
    pub fn draw_indexed_mesh_3d(
        &mut self,
        vertices: &[Vertex],
        indices: &[u32],
        texture: Option<&GpuTexture>,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
        cull_back: bool,
        eye_position: [f32; 3],
        z_clip: Option<(f32, f32)>,
    ) {
        self.draw_indexed_mesh_3d_with_options(
            vertices,
            indices,
            texture,
            wrap,
            blend,
            depth,
            bilinear,
            cull_back,
            eye_position,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
    }

    #[expect(clippy::too_many_arguments, reason = "batched 3D mesh submission with fog and alpha test")]
    pub fn draw_indexed_mesh_3d_with_options(
        &mut self,
        vertices: &[Vertex],
        indices: &[u32],
        texture: Option<&GpuTexture>,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
        cull_back: bool,
        eye_position: [f32; 3],
        z_clip: Option<(f32, f32)>,
        fog_factors: Option<&[f32]>,
        fog_color: [f32; 3],
        alpha_cutoff: f32,
    ) {
        self.draw_indexed_mesh_3d_inner(
            vertices,
            indices,
            texture,
            wrap,
            None,
            blend,
            depth,
            bilinear,
            cull_back,
            eye_position,
            z_clip,
            fog_factors,
            fog_color,
            alpha_cutoff,
        );
    }

    /// Submits a 3D indexed mesh using single-pass dual-texture multiply (`texture0 * texture1 * vcol`).
    #[expect(clippy::too_many_arguments, reason = "batched dual-textured 3D mesh submission")]
    pub fn draw_indexed_mesh_3d_dual_multiply(
        &mut self,
        vertices: &[Vertex],
        indices: &[u32],
        texture0: &GpuTexture,
        wrap0: (WrapMode, WrapMode),
        texture1: &GpuTexture,
        wrap1: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        cull_back: bool,
        eye_position: [f32; 3],
        z_clip: Option<(f32, f32)>,
        fog_factors: Option<&[f32]>,
        fog_color: [f32; 3],
        alpha_cutoff: f32,
    ) {
        self.draw_indexed_mesh_3d_inner(
            vertices,
            indices,
            Some(texture0),
            wrap0,
            Some((texture1, wrap1)),
            blend,
            depth,
            true,
            cull_back,
            eye_position,
            z_clip,
            fog_factors,
            fog_color,
            alpha_cutoff,
        );
    }

    #[expect(clippy::too_many_arguments, reason = "shared indexed 3D mesh emitter for single and dual textures")]
    fn draw_indexed_mesh_3d_inner(
        &mut self,
        vertices: &[Vertex],
        indices: &[u32],
        texture: Option<&GpuTexture>,
        wrap: (WrapMode, WrapMode),
        dual_multiply_texture1: Option<(&GpuTexture, (WrapMode, WrapMode))>,
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
        cull_back: bool,
        eye_position: [f32; 3],
        z_clip: Option<(f32, f32)>,
        fog_factors: Option<&[f32]>,
        fog_color: [f32; 3],
        alpha_cutoff: f32,
    ) {
        if vertices.is_empty() || indices.len() < 3 {
            return;
        }
        let aa = [fog_color[0], fog_color[1], fog_color[2], alpha_cutoff];
        let mut clip_buffer = std::mem::take(&mut self.clip_scratch);
        let mut outcodes = std::mem::take(&mut self.clip_outcodes);
        let mut mesh_vertices = std::mem::take(&mut self.clip_mesh_vertices);
        clip_buffer.clear();
        clip_buffer.reserve(vertices.len());
        outcodes.clear();
        outcodes.reserve(vertices.len());
        mesh_vertices.clear();
        mesh_vertices.reserve(vertices.len());
        for (i, &v) in vertices.iter().enumerate() {
            let mut clip_vertex = self.to_clip(v);
            clip_vertex.fog = fog_factors.and_then(|fs| fs.get(i).copied()).unwrap_or(0.0);
            clip_vertex.aa = aa;
            let [cx, cy, cz, cw] = clip_vertex.clip;
            let oc = u8::from(cx < -cw)
                | (u8::from(cx > cw) << 1)
                | (u8::from(cy < -cw) << 2)
                | (u8::from(cy > cw) << 3)
                | (u8::from(cz < 0.0) << 4)
                | (u8::from(cz > cw) << 5)
                | (u8::from(cw < MINIMUM_CLIP_W) << outcode::NEAR_SHIFT);
            outcodes.push(oc);
            mesh_vertices.push(clip_vertex.mesh());
            clip_buffer.push(clip_vertex);
        }

        let d = match (texture, dual_multiply_texture1) {
            (Some(texture0), Some((texture1, wrap1))) => {
                let mut draw = Self::state(
                    Some(texture0),
                    blend.mesh_with_depth(depth),
                    MeshShade::TexturedDualMultiply,
                    [mesh_wrap(wrap.0), mesh_wrap(wrap.1)],
                    texture0.mips.min(mip_cap::BILINEAR),
                );
                draw.texture1 = Some(Arc::clone(&texture1.mesh));
                draw.wrap1 = [mesh_wrap(wrap1.0), mesh_wrap(wrap1.1)];
                draw.max_lod1 = texture1.mips.min(mip_cap::BILINEAR);
                draw
            }
            (Some(texture), None) => {
                let max_lod = if bilinear { texture.mips.min(mip_cap::BILINEAR) } else { texture.mips.min(mip_cap::TILED) };
                let shade = if bilinear { MeshShade::TexturedLinear } else { MeshShade::Textured };
                Self::state(
                    Some(texture),
                    blend.mesh_with_depth(depth),
                    shade,
                    [mesh_wrap(wrap.0), mesh_wrap(wrap.1)],
                    max_lod,
                )
            }
            (None, _) => Self::state(None, blend.mesh_with_depth(depth), MeshShade::Solid, [MeshWrap::Clamp; 2], 0),
        };

        let start_vertex = self.mesh.vertices.len();
        self.mesh.vertices.reserve(indices.len());
        let vertex_count = vertices.len();
        for triangle in indices.as_chunks::<3>().0 {
            let i0 = triangle[0] as usize;
            let i1 = triangle[1] as usize;
            let i2 = triangle[2] as usize;
            if i0 >= vertex_count || i1 >= vertex_count || i2 >= vertex_count {
                continue;
            }
            let oc0 = outcodes[i0];
            let oc1 = outcodes[i1];
            let oc2 = outcodes[i2];
            if ((oc0 & oc1 & oc2) & outcode::FRUSTUM_MASK) != 0 {
                continue;
            }
            let a = &vertices[i0];
            let b = &vertices[i1];
            let c = &vertices[i2];
            if cull_back {
                let e1 = [b.position[0] - a.position[0], b.position[1] - a.position[1], b.position[2] - a.position[2]];
                let e2 = [c.position[0] - a.position[0], c.position[1] - a.position[1], c.position[2] - a.position[2]];
                let n = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                let to_eye = [eye_position[0] - a.position[0], eye_position[1] - a.position[1], eye_position[2] - a.position[2]];
                if dot(n, to_eye) < 0.0 {
                    continue;
                }
            }

            if let Some((z_min, z_max)) = z_clip {
                let za = a.position[2];
                let zb = b.position[2];
                let zc = c.position[2];
                if (za < z_min && zb < z_min && zc < z_min) || (za > z_max && zb > z_max && zc > z_max) {
                    continue;
                }
                if za < z_min || za > z_max || zb < z_min || zb > z_max || zc < z_min || zc > z_max {
                    let f0 = fog_factors.and_then(|fs| fs.get(i0).copied()).unwrap_or(0.0);
                    let f1 = fog_factors.and_then(|fs| fs.get(i1).copied()).unwrap_or(0.0);
                    let f2 = fog_factors.and_then(|fs| fs.get(i2).copied()).unwrap_or(0.0);
                    let mut polygon = [(*a, f0); MAXIMUM_CLIPPED_POLYGON_VERTICES];
                    let n = clip_world_z_slab([(*a, f0), (*b, f1), (*c, f2)], z_min, z_max, &mut polygon);
                    if n < 3 {
                        continue;
                    }
                    let mut projection = [clip_buffer[i0]; MAXIMUM_CLIPPED_POLYGON_VERTICES];
                    for k in 0..n {
                        let (vertex, playfield) = polygon[k];
                        let mut clip_vertex = self.to_clip(vertex);
                        clip_vertex.fog = playfield;
                        clip_vertex.aa = aa;
                        projection[k] = clip_vertex;
                    }
                    for k in 1..n - 1 {
                        emit_clipped_triangle(&mut self.mesh.vertices, projection[0], projection[k], projection[k + 1]);
                    }
                    continue;
                }
            }

            if ((oc0 | oc1 | oc2) & outcode::NEAR_MASK) == 0 {
                self.mesh.vertices.push(mesh_vertices[i0]);
                self.mesh.vertices.push(mesh_vertices[i1]);
                self.mesh.vertices.push(mesh_vertices[i2]);
            } else {
                emit_clipped_triangle(&mut self.mesh.vertices, clip_buffer[i0], clip_buffer[i1], clip_buffer[i2]);
            }
        }
        self.clip_scratch = clip_buffer;
        self.clip_outcodes = outcodes;
        self.clip_mesh_vertices = mesh_vertices;

        let added = self.mesh.vertices.len() - start_vertex;
        if added > 0 {
            let mut draw = d;
            draw.first = start_vertex as u32;
            draw.count = added as u32;
            push_draw(&mut self.mesh, draw);
        }
    }

    /// Draws a 3D textured quad with explicit depth-buffer mode and bilinear filtering.
    pub fn draw_quad_textured_depth(
        &mut self,
        quad: [Vertex; 4],
        texture: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
    ) {
        let max_lod = if bilinear { texture.mips.min(mip_cap::BILINEAR) } else { texture.mips.min(mip_cap::TILED) };
        let shade = if bilinear { MeshShade::TexturedLinear } else { MeshShade::Textured };
        let d = Self::state(
            Some(texture),
            blend.mesh_with_depth(depth),
            shade,
            [mesh_wrap(wrap.0), mesh_wrap(wrap.1)],
            max_lod,
        );
        self.quad_3d(quad, d);
    }

    fn quad_3d(&mut self, quad: [Vertex; 4], d: MeshDraw) {
        let c = quad.map(|v| self.to_clip(v));
        if c.iter().all(|v| v.clip[3] >= MINIMUM_CLIP_W) {
            let v = c.map(ClipVertex::mesh);
            self.push(&[v[0], v[1], v[2], v[0], v[2], v[3]], d);
        } else {
            self.clipped_triangle([c[0], c[1], c[2]], d.clone());
            self.clipped_triangle([c[0], c[2], c[3]], d);
        }
    }

    fn triangle_3d(&mut self, triangle: [Vertex; 3], d: MeshDraw) {
        let c = triangle.map(|v| self.to_clip(v));
        self.clipped_triangle(c, d);
    }

    /// Clips against the near plane `w >= 1` and appends the resulting fan.
    fn clipped_triangle(&mut self, triangle: [ClipVertex; 3], d: MeshDraw) {
        let mut clipped = [triangle[0]; MAXIMUM_CLIPPED_POLYGON_VERTICES];
        let n = clip_near_plane(&triangle, &mut clipped);
        let mut vertices = [MeshVertex::default(); MAXIMUM_CLIPPED_FAN_VERTICES];
        let mut length = 0;
        for i in 1..n.saturating_sub(1) {
            vertices[length] = clipped[0].mesh();
            vertices[length + 1] = clipped[i].mesh();
            vertices[length + 2] = clipped[i + 1].mesh();
            length += 3;
        }
        self.push(&vertices[..length], d);
    }

    /// Draws an analytically anti-aliased perspective field divider line ribbon (`J.Uo`) from
    /// `z_far` (`v = 0.0`) to `z_near` (`v = 1.0`) along `x_world ± half_width_world`, preventing sub-pixel
    /// dropout when the projected line width narrows below 1 px near the horizon.
    #[expect(clippy::similar_names, reason = "far/near left/right corner coordinates")]
    pub fn draw_field_line_aa(&mut self, x_world: f32, half_width_world: f32, z_far: f32, z_near: f32, texture: &GpuTexture) {
        let c_fl = self.multiply_mvp([x_world - half_width_world, 0.0, z_far]);
        let c_fr = self.multiply_mvp([x_world + half_width_world, 0.0, z_far]);
        let c_nl = self.multiply_mvp([x_world - half_width_world, 0.0, z_near]);
        let c_nr = self.multiply_mvp([x_world + half_width_world, 0.0, z_near]);
        if c_fl[3] <= MINIMUM_VISIBLE_W || c_fr[3] <= MINIMUM_VISIBLE_W || c_nl[3] <= MINIMUM_VISIBLE_W || c_nr[3] <= MINIMUM_VISIBLE_W {
            return;
        }
        // Store normalized `[0, 1]` view coordinates so the shader evaluates against live bounds
        // even when a cached mesh is stretched during a pane splitter drag.
        let projection = |c: [f32; 4]| -> (f32, f32, f32) {
            let iw = 1.0 / c[3];
            (c[0] * iw * 0.5 + 0.5, 0.5 - c[1] * iw * 0.5, iw)
        };
        let (x_fl, y_far, iw_far) = projection(c_fl);
        let (x_fr, _, _) = projection(c_fr);
        let (x_nl, y_near, iw_near) = projection(c_nl);
        let (x_nr, _, _) = projection(c_nr);
        let delta_y = y_near - y_far;
        if delta_y.abs() < MINIMUM_LINE_LENGTH {
            return;
        }
        let x_low = x_fl.min(x_fr).min(x_nl).min(x_nr);
        let x_high = x_fl.max(x_fr).max(x_nl).max(x_nr);
        let y_low = y_far.min(y_near);
        let y_high = y_far.max(y_near);
        if x_high < 0.0 || x_low > 1.0 || y_high < 0.0 || y_low > 1.0 {
            return;
        }
        let x0 = x_low.clamp(0.0, 1.0);
        let x1 = x_high.clamp(0.0, 1.0);
        let y0 = y_low.clamp(0.0, 1.0);
        let y1 = y_high.clamp(0.0, 1.0);
        let aa = [y_far, delta_y, x_fl, x_fr];
        let extra = [x_nl, x_nr, iw_far, iw_near];
        let vertex = |nx: f32, ny: f32, px_pad: f32, py_pad: f32| MeshVertex {
            pos: [2.0 * nx - 1.0, 1.0 - 2.0 * ny, 0.0, 1.0],
            uv: [px_pad, py_pad, 0.0, 0.0],
            aa,
            extra,
            ..MeshVertex::default()
        };
        let q = [
            vertex(x0, y0, -LINE_PADDING_PIXELS, -LINE_PADDING_PIXELS),
            vertex(x1, y0, LINE_PADDING_PIXELS, -LINE_PADDING_PIXELS),
            vertex(x1, y1, LINE_PADDING_PIXELS, LINE_PADDING_PIXELS),
            vertex(x0, y1, -LINE_PADDING_PIXELS, LINE_PADDING_PIXELS),
        ];
        self.push_quad(&q, Self::state(Some(texture), MeshBlend::Alpha, MeshShade::FieldLine, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a crisp 1 px vertically anti-aliased 3D horizontal line across `[-half_x, +half_x]`
    /// at `(y = 0, z = z_world)` with symmetric `edge_c -> mid_c -> edge_c` color gradient (UMIGURI `k.Dl`).
    pub fn draw_3d_hline_aa(&mut self, half_x: f32, z_world: f32, edge_c: [f32; 4], mid_c: [f32; 4]) {
        let c_left = self.multiply_mvp([-half_x, 0.0, z_world]);
        let c_right = self.multiply_mvp([half_x, 0.0, z_world]);
        if c_left[3] <= MINIMUM_VISIBLE_W || c_right[3] <= MINIMUM_VISIBLE_W {
            return;
        }
        let iw_l = 1.0 / c_left[3];
        let iw_r = 1.0 / c_right[3];
        let x_left = c_left[0] * iw_l * 0.5 + 0.5;
        let sy = 0.5 - c_left[1] * iw_l * 0.5;
        let x_right = c_right[0] * iw_r * 0.5 + 0.5;
        let x_low = x_left.min(x_right);
        let x_high = x_left.max(x_right);
        if x_high < 0.0 || x_low > 1.0 || !(HORIZONTAL_LINE_VISIBLE_START..=HORIZONTAL_LINE_VISIBLE_END).contains(&sy) {
            return;
        }
        let x0 = x_low.clamp(0.0, 1.0);
        let x1 = x_high.clamp(0.0, 1.0);
        let y = sy.clamp(0.0, 1.0);
        let aa = [sy, x_left, x_right, 0.0];
        let vertex = |nx: f32, ny: f32, px_pad: f32, py_pad: f32| MeshVertex {
            pos: [2.0 * nx - 1.0, 1.0 - 2.0 * ny, 0.0, 1.0],
            uv: [px_pad, py_pad, 0.0, 0.0],
            color: edge_c,
            aa,
            extra: mid_c,
        };
        let q = [
            vertex(x0, y, -LINE_PADDING_PIXELS, -LINE_PADDING_PIXELS),
            vertex(x1, y, LINE_PADDING_PIXELS, -LINE_PADDING_PIXELS),
            vertex(x1, y, LINE_PADDING_PIXELS, LINE_PADDING_PIXELS),
            vertex(x0, y, -LINE_PADDING_PIXELS, LINE_PADDING_PIXELS),
        ];
        self.push_quad(&q, Self::state(None, MeshBlend::Alpha, MeshShade::HLine, [MeshWrap::Clamp; 2], 0));
    }

    /// Projects a world-space point into view pixel coordinates `(x, y)` if in front of camera.
    #[must_use]
    pub fn project_point(&self, position: [f32; 3]) -> Option<[f32; 2]> {
        let c = self.multiply_mvp(position);
        if c[3] <= MINIMUM_VISIBLE_W {
            return None;
        }
        let inverse_w = 1.0 / c[3];
        let sx = (c[0] * inverse_w * 0.5 + 0.5) * self.width as f32;
        let sy = (0.5 - c[1] * inverse_w * 0.5) * self.view_height as f32;
        Some([sx, sy])
    }

    #[inline]
    fn multiply_mvp(&self, p: [f32; 3]) -> [f32; 4] {
        let m = &self.mvp;
        [
            m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
            m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
            m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
            m[3][0] * p[0] + m[3][1] * p[1] + m[3][2] * p[2] + m[3][3],
        ]
    }

    #[inline]
    fn to_clip(&self, v: Vertex) -> ClipVertex {
        ClipVertex { clip: self.multiply_mvp(v.position), uv: v.uv, uv1: v.uv1, fog: 0.0, color: v.color, aa: [0.0; 4] }
    }
}

/// Clips a triangle against the near plane `clip.w >= 1.0` (prevents behind-camera inversion).
#[inline]
fn emit_clipped_triangle(out: &mut Vec<MeshVertex>, c0: ClipVertex, c1: ClipVertex, c2: ClipVertex) {
    if (c0.clip[0] < -c0.clip[3] && c1.clip[0] < -c1.clip[3] && c2.clip[0] < -c2.clip[3])
        || (c0.clip[0] > c0.clip[3] && c1.clip[0] > c1.clip[3] && c2.clip[0] > c2.clip[3])
        || (c0.clip[1] < -c0.clip[3] && c1.clip[1] < -c1.clip[3] && c2.clip[1] < -c2.clip[3])
        || (c0.clip[1] > c0.clip[3] && c1.clip[1] > c1.clip[3] && c2.clip[1] > c2.clip[3])
        || (c0.clip[2] < 0.0 && c1.clip[2] < 0.0 && c2.clip[2] < 0.0)
        || (c0.clip[2] > c0.clip[3] && c1.clip[2] > c1.clip[3] && c2.clip[2] > c2.clip[3])
    {
        return;
    }
    if c0.clip[3] >= MINIMUM_CLIP_W && c1.clip[3] >= MINIMUM_CLIP_W && c2.clip[3] >= MINIMUM_CLIP_W {
        out.push(c0.mesh());
        out.push(c1.mesh());
        out.push(c2.mesh());
    } else {
        let mut clipped = [c0; MAXIMUM_CLIPPED_POLYGON_VERTICES];
        let n = clip_near_plane(&[c0, c1, c2], &mut clipped);
        for i in 1..n.saturating_sub(1) {
            out.push(clipped[0].mesh());
            out.push(clipped[i].mesh());
            out.push(clipped[i + 1].mesh());
        }
    }
}

fn lerp_world_vertex(a: (Vertex, f32), b: (Vertex, f32), t: f32) -> (Vertex, f32) {
    let (vertex_a, fa) = a;
    let (vertex_b, framebuffer) = b;
    (
        Vertex {
            position: [
                vertex_a.position[0] + (vertex_b.position[0] - vertex_a.position[0]) * t,
                vertex_a.position[1] + (vertex_b.position[1] - vertex_a.position[1]) * t,
                vertex_a.position[2] + (vertex_b.position[2] - vertex_a.position[2]) * t,
            ],
            uv: [vertex_a.uv[0] + (vertex_b.uv[0] - vertex_a.uv[0]) * t, vertex_a.uv[1] + (vertex_b.uv[1] - vertex_a.uv[1]) * t],
            uv1: [vertex_a.uv1[0] + (vertex_b.uv1[0] - vertex_a.uv1[0]) * t, vertex_a.uv1[1] + (vertex_b.uv1[1] - vertex_a.uv1[1]) * t],
            color: [
                vertex_a.color[0] + (vertex_b.color[0] - vertex_a.color[0]) * t,
                vertex_a.color[1] + (vertex_b.color[1] - vertex_a.color[1]) * t,
                vertex_a.color[2] + (vertex_b.color[2] - vertex_a.color[2]) * t,
                vertex_a.color[3] + (vertex_b.color[3] - vertex_a.color[3]) * t,
            ],
        },
        fa + (framebuffer - fa) * t,
    )
}

fn clip_world_z_plane(
    input: &[(Vertex, f32)],
    plane_z: f32,
    keep_ge: bool,
    out: &mut [(Vertex, f32); MAXIMUM_CLIPPED_POLYGON_VERTICES],
) -> usize {
    let n = input.len();
    if n == 0 {
        return 0;
    }
    let mut count = 0usize;
    for i in 0..n {
        let current = input[i];
        let next = input[(i + 1) % n];
        let current_in = if keep_ge { current.0.position[2] >= plane_z } else { current.0.position[2] <= plane_z };
        let next_in = if keep_ge { next.0.position[2] >= plane_z } else { next.0.position[2] <= plane_z };
        if current_in && count < out.len() {
            out[count] = current;
            count += 1;
        }
        if current_in != next_in && count < out.len() {
            let delta_z = next.0.position[2] - current.0.position[2];
            let t = if delta_z.abs() > MINIMUM_CLIP_SPAN { ((plane_z - current.0.position[2]) / delta_z).clamp(0.0, 1.0) } else { 0.0 };
            let mut v = lerp_world_vertex(current, next, t);
            v.0.position[2] = plane_z;
            out[count] = v;
            count += 1;
        }
    }
    count
}

fn clip_world_z_slab(
    triangle: [(Vertex, f32); 3],
    z_min: f32,
    z_max: f32,
    out: &mut [(Vertex, f32); MAXIMUM_CLIPPED_POLYGON_VERTICES],
) -> usize {
    let mut temporary = [triangle[0]; MAXIMUM_CLIPPED_POLYGON_VERTICES];
    let n1 = clip_world_z_plane(&triangle, z_min, true, &mut temporary);
    if n1 < 3 {
        return 0;
    }
    clip_world_z_plane(&temporary[..n1], z_max, false, out)
}

fn clip_near_plane(input: &[ClipVertex; 3], out: &mut [ClipVertex; MAXIMUM_CLIPPED_POLYGON_VERTICES]) -> usize {
    const NEAR_W: f32 = MINIMUM_CLIP_W;
    let mut count = 0usize;
    for i in 0..3 {
        let current = input[i];
        let next = input[(i + 1) % 3];
        let current_in = current.clip[3] >= NEAR_W;
        let next_in = next.clip[3] >= NEAR_W;
        if current_in {
            out[count] = current;
            count += 1;
        }
        if current_in != next_in {
            let t = (NEAR_W - current.clip[3]) / (next.clip[3] - current.clip[3]);
            out[count] = ClipVertex::lerp(current, next, t);
            count += 1;
        }
    }
    count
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
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(MINIMUM_VECTOR_LENGTH);
    [v[0] / length, v[1] / length, v[2] / length]
}

#[inline]
fn matrix4_multiply(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0_f32; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + a[r][3] * b[3][c];
        }
    }
    out
}

/// Cached shaped text lines for the play-mode top HUD so unchanged strings skip GPUI text shaping.
#[derive(Debug, Default)]
pub struct HudTextCache {
    pub entries: Vec<(u64, ShapedLine)>,
}

impl HudTextCache {
    pub fn get_or_shape(
        &mut self,
        key: u64,
        shape: impl FnOnce() -> ShapedLine,
    ) -> &ShapedLine {
        if let Some(position) = self.entries.iter().position(|(k, _)| *k == key) {
            return &self.entries[position].1;
        }
        if self.entries.len() >= MAXIMUM_CACHED_TEXT_LINES {
            self.entries.clear();
        }
        let line = shape();
        self.entries.push((key, line));
        &self.entries.last().expect("just pushed").1
    }
}

/// Per-pane UMIGURI view state: the recorder plus the last recorded frame mesh.
#[derive(Debug)]
pub struct RendererCache {
    pub framebuffer: Option<Framebuffer>,
    /// Previous frame's meshes (frame `N - 2`), guaranteed released by GPUI's `rendered_frame`
    /// before frame `N` paints so `Arc::try_unwrap` recycles dynamic vertex buffers cleanly.
    pub previous_meshes: Vec<Arc<MeshData>>,
    pub last_meshes: Vec<Arc<MeshData>>,
    /// Fingerprint of the last recorded scene so unchanged/idle frames reuse `last_meshes`.
    pub last_frame_key: u64,
    pub custom_jacket: Option<Arc<Texture>>,
    pub jacket_key: u64,
    pub track_number: u8,
    /// While `true` (a pane drag in progress), the next frames keep the view size of the last
    /// recorded one and are only scaled to their bounds, so resizing never re-records.
    pub freeze_size: bool,
    /// Framebuffer size of the last rendered frame.
    last_framebuffer: (u32, u32),
    /// Cached shaped HUD text lines (title, artist, rank, badge, nameplate).
    pub hud_text_cache: HudTextCache,
    /// Last SurfRide HUD text slots produced when rendering in `SkinMode::ChunithmData`.
    pub last_surfride_text: Vec<crate::text_slot::SurfRideTextSlot>,
}

impl Default for RendererCache {
    fn default() -> Self {
        Self {
            framebuffer: None,
            previous_meshes: Vec::new(),
            last_meshes: Vec::new(),
            last_frame_key: 0,
            custom_jacket: None,
            jacket_key: 0,
            track_number: 1,
            freeze_size: false,
            last_framebuffer: (0, 0),
            hud_text_cache: HudTextCache::default(),
            last_surfride_text: Vec::new(),
        }
    }
}

impl RendererCache {
    /// Framebuffer size of the last rendered frame.
    #[must_use]
    pub const fn last_framebuffer(&self) -> (u32, u32) {
        self.last_framebuffer
    }

    pub const fn set_last_framebuffer(&mut self, size: (u32, u32)) {
        self.last_framebuffer = size;
    }

    /// Sets or clears the decoded song jacket image (`key` = path/mtime/size hash; `0` when `None`).
    /// Invalidates cached HUD & frame keys immediately on change.
    pub fn set_jacket(&mut self, jacket: Option<Arc<Texture>>, key: u64) {
        let effective_key = if jacket.is_some() { key.max(1) } else { 0 };
        if self.jacket_key != effective_key {
            self.custom_jacket = jacket;
            self.jacket_key = effective_key;
            self.last_frame_key = 0;
            if let Some(framebuffer) = self.framebuffer.as_mut() {
                framebuffer.set_jacket(self.custom_jacket.clone(), effective_key);
            }
        }
    }

    /// Sets the track number displayed in the top-right HUD card (`1..=99`, default `1`).
    pub fn set_track_number(&mut self, track_number: u8) {
        let clamped = track_number.clamp(1, MAXIMUM_TRACK_NUMBER);
        if self.track_number != clamped {
            self.track_number = clamped;
            self.last_frame_key = 0;
            if let Some(framebuffer) = self.framebuffer.as_mut() {
                framebuffer.set_track_number(clamped);
            }
        }
    }
}

/// Room for new textures when the texture table is rebuilt.
const EXTRA_TEXTURE_CAPACITY: usize = 16;
/// Two triangles.
const VERTICES_PER_QUAD: usize = 6;
/// Twice the area in pixels below which a triangle is skipped.
const MINIMUM_TRIANGLE_AREA: f32 = 1e-6;
/// How far outside a triangle edge a pixel centre still counts as covered.
const BARYCENTRIC_TOLERANCE: f32 = 1e-6;
/// Below this sum of `1 / w` the attributes are interpolated without perspective.
const MINIMUM_INVERSE_W_SUM: f32 = 1e-8;
/// Half of the smallest 8-bit alpha step; pixels at or below it are discarded.
const MINIMUM_VISIBLE_ALPHA: f32 = 0.5 / 255.0;
/// Separates the `0.0` and `1.0` of switches stored in float vectors.
const FLAG_THRESHOLD: f32 = 0.5;

/// Maps clip-space depth to the reverse-Z depth buffer, as in `mesh.wgsl` and `svo.wgsl`.
mod reverse_depth {
    pub const SCALE: f32 = 0.499;
    pub const MINIMUM: f32 = 0.001;
    pub const MAXIMUM: f32 = 0.999;
}

/// Brightness weights of ITU-R BT.601.
mod luma_weight {
    pub const RED: f32 = 0.299;
    pub const GREEN: f32 = 0.587;
    pub const BLUE: f32 = 0.114;
}

/// Field divider lines ([`gpui::MeshShade::FieldLine`]).
mod field_line {
    /// Height in view units below which the line is skipped.
    pub const MINIMUM_LENGTH: f32 = 1e-7;
    pub const MINIMUM_INVERSE_W: f32 = 1e-7;
    /// Below this width in pixels the line is widened and dimmed instead of dropping out.
    pub const NARROW_WIDTH: f32 = 1.5;
    /// Half width in pixels a narrow line is drawn with at least.
    pub const MINIMUM_NARROW_RADIUS: f32 = 0.65;
    /// Lower limit of the dimming of a narrow line.
    pub const MINIMUM_NARROW_SCALE: f32 = 0.22;
    pub const MINIMUM_COVERAGE: f32 = 0.002;
    pub const MINIMUM_ALPHA: f32 = 0.002;
}

/// Measure lines ([`gpui::MeshShade::HLine`]).
mod horizontal_line {
    /// Pixels above and below the line in which rows are visited.
    pub const HALF_HEIGHT: f32 = 1.5;
    pub const MINIMUM_COVERAGE: f32 = 0.004;
}

/// Decoded texture table shared across offline software-rasterization frames/threads.
pub type RasterTextureMap = std::collections::HashMap<u64, Arc<(usize, usize, Vec<[u8; 4]>)>>;

/// Pre-loads all textures referenced by `mesh` into `texture_map` so worker threads can rasterize in parallel.
pub fn populate_raster_texture_map(mesh: &gpui::MeshData, texture_map: &mut RasterTextureMap) {
    let mut insert_texture = |texture: &Arc<MeshTexture>| {
        let key = texture.id();
        texture_map.entry(key).or_insert_with(|| {
            let mips = texture.load();
            if let Some(m) = mips.first()
                && m.width > 0
                && m.height > 0
            {
                let px: Vec<[u8; 4]> =
                    m.rgba.as_chunks::<4>().0.iter().map(|c| [c[0], c[1], c[2], c[3]]).collect();
                let expected = (m.width as usize).saturating_mul(m.height as usize);
                if px.len() >= expected {
                    return Arc::new((m.width as usize, m.height as usize, px));
                }
            }
            Arc::new((1, 1, vec![[0, 0, 0, 0]]))
        });
    };
    for d in &mesh.draws {
        for texture in [d.texture.as_ref(), d.texture1.as_ref()].into_iter().flatten() {
            insert_texture(texture);
        }
    }
    for s in &mesh.svo_draws {
        for slot in [
            &s.tex_base,
            &s.tex_multi0,
            &s.tex_env,
            &s.tex_specular,
            &s.tex_incand,
            &s.tex_normal,
        ] {
            if let Some(texture) = slot.texture.as_ref() {
                insert_texture(texture);
            }
        }
    }
}

/// Software-rasterizes a finished [`MeshData`] into a tightly packed RGBA8 buffer (`width * height * 4`)
/// for offline gameplay video export.
pub fn rasterize_mesh_rgba(
    mesh: &gpui::MeshData,
    width: u32,
    height: u32,
    buffer: &mut [u8],
    depth_buffer: &mut [f32],
    texture_cache: &mut Vec<(u64, usize, usize, Vec<[u8; 4]>)>,
) {
    let mut map: RasterTextureMap = std::collections::HashMap::with_capacity(texture_cache.len() + EXTRA_TEXTURE_CAPACITY);
    for (k, tw, th, px) in texture_cache.iter() {
        map.insert(*k, Arc::new((*tw, *th, px.clone())));
    }
    let before = map.len();
    populate_raster_texture_map(mesh, &mut map);
    if map.len() > before {
        for (k, v) in &map {
            if !texture_cache.iter().any(|(ck, _, _, _)| ck == k) {
                texture_cache.push((*k, v.0, v.1, v.2.clone()));
            }
        }
    }
    rasterize_mesh_rgba_with_map(mesh, width, height, buffer, depth_buffer, &map);
}

#[inline]
fn wrap_uv(v: f32, wrap: gpui::MeshWrap) -> f32 {
    match wrap {
        gpui::MeshWrap::Clamp => v.clamp(0.0, 1.0),
        gpui::MeshWrap::Repeat => v.rem_euclid(1.0),
        gpui::MeshWrap::Mirror => {
            let p = v.rem_euclid(2.0);
            if p <= 1.0 { p } else { 2.0 - p }
        }
    }
}

#[inline]
fn sample_texture(pixels: &[[u8; 4]], tw: usize, th: usize, u: f32, v: f32, wrap: [gpui::MeshWrap; 2], linear: bool) -> [f32; 4] {
    let uu = wrap_uv(u, wrap[0]);
    let vv = wrap_uv(v, wrap[1]);
    if !linear || (tw <= 1 && th <= 1) {
        let tx = ((uu * tw as f32).floor() as isize).clamp(0, tw as isize - 1) as usize;
        let ty = ((vv * th as f32).floor() as isize).clamp(0, th as isize - 1) as usize;
        let c = pixels[ty * tw + tx];
        return [f32::from(c[0]), f32::from(c[1]), f32::from(c[2]), f32::from(c[3]) / 255.0];
    }
    let fx = uu * tw as f32 - 0.5;
    let fy = vv * th as f32 - 0.5;
    let x0 = fx.floor() as isize;
    let y0 = fy.floor() as isize;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let index = |coordinate: isize, size: usize, w: gpui::MeshWrap| -> usize {
        let s = size as isize;
        match w {
            gpui::MeshWrap::Clamp => coordinate.clamp(0, s - 1) as usize,
            gpui::MeshWrap::Repeat => coordinate.rem_euclid(s) as usize,
            gpui::MeshWrap::Mirror => {
                let p = coordinate.rem_euclid(s * 2);
                (if p < s { p } else { s * 2 - 1 - p }) as usize
            }
        }
    };
    let index0 = index(x0, tw, wrap[0]);
    let index1 = index(x0 + 1, tw, wrap[0]);
    let iy0 = index(y0, th, wrap[1]);
    let iy1 = index(y0 + 1, th, wrap[1]);
    let c00 = pixels[iy0 * tw + index0];
    let c10 = pixels[iy0 * tw + index1];
    let c01 = pixels[iy1 * tw + index0];
    let c11 = pixels[iy1 * tw + index1];
    let w00 = (1.0 - tx) * (1.0 - ty);
    let w10 = tx * (1.0 - ty);
    let w01 = (1.0 - tx) * ty;
    let w11 = tx * ty;
    [
        f32::from(c00[0]) * w00 + f32::from(c10[0]) * w10 + f32::from(c01[0]) * w01 + f32::from(c11[0]) * w11,
        f32::from(c00[1]) * w00 + f32::from(c10[1]) * w10 + f32::from(c01[1]) * w01 + f32::from(c11[1]) * w11,
        f32::from(c00[2]) * w00 + f32::from(c10[2]) * w10 + f32::from(c01[2]) * w01 + f32::from(c11[2]) * w11,
        (f32::from(c00[3]) * w00 + f32::from(c10[3]) * w10 + f32::from(c01[3]) * w01 + f32::from(c11[3]) * w11) / 255.0,
    ]
}

/// Thread-safe, GPU-parity software rasterizer using a pre-populated [`RasterTextureMap`].
#[expect(clippy::too_many_lines, reason = "hot-path triangle rasterizer matching mesh.wgsl shading and blend modes")]
pub fn rasterize_mesh_rgba_with_map(
    mesh: &gpui::MeshData,
    width: u32,
    height: u32,
    buffer: &mut [u8],
    depth_buffer: &mut [f32],
    texture_map: &RasterTextureMap,
) {
    let w = width as usize;
    let h = height as usize;
    let wf = width as f32;
    let hf = height as f32;
    buffer.fill(0);
    for px in buffer.as_chunks_mut::<4>().0 {
        px[3] = 255;
    }
    depth_buffer.fill(0.0);

    let use_commands = !mesh.commands.is_empty()
        && mesh.commands.len() >= mesh.draws.len() + mesh.svo_draws.len();
    let command_count = if use_commands {
        mesh.commands.len()
    } else {
        mesh.draws.len() + mesh.svo_draws.len()
    };

    for ci in 0..command_count {
        let command = if use_commands {
            mesh.commands[ci]
        } else if ci < mesh.draws.len() {
            MeshCommand::Tri(ci as u32)
        } else {
            MeshCommand::Svo((ci - mesh.draws.len()) as u32)
        };

        let d = match command {
            MeshCommand::Tri(index) => {
                let Some(d) = mesh.draws.get(index as usize) else { continue };
                d
            }
            MeshCommand::Svo(index) => {
                if let Some(sd) = mesh.svo_draws.get(index as usize) {
                    rasterize_svo_draw(mesh, sd, width, height, buffer, depth_buffer, texture_map);
                }
                continue;
            }
        };
        let texture_reference = d.texture.as_ref().and_then(|texture| texture_map.get(&texture.id()));
        let texture1_reference = d.texture1.as_ref().and_then(|texture| texture_map.get(&texture.id()));
        let additive = d.blend.is_additive();
        let multiply = d.blend.is_multiply();
        let subtract = d.blend.is_subtract();
        let depth_test = d.blend.uses_depth();
        let depth_write = d.blend.writes_depth();
        let linear = matches!(
            d.shade,
            gpui::MeshShade::TexturedLinear
                | gpui::MeshShade::TexturedDualMultiply
                | gpui::MeshShade::TexturedDualLumaMask
                | gpui::MeshShade::TexturedDualTintLumaMask
                | gpui::MeshShade::FieldLine
        );
        let end = (d.first + d.count) as usize;
        let mut vi = d.first as usize;

        if d.shade == gpui::MeshShade::FieldLine
            && let Some(texture) = texture_reference
        {
            let (tw, th, pixels) = &**texture;
            for quad in mesh.vertices[vi..end].as_chunks::<VERTICES_PER_QUAD>().0 {
                let [top, delta_y, fl, fr] = quad[0].aa;
                let [nl, nr, far, near] = quad[0].extra;
                if delta_y.abs() < field_line::MINIMUM_LENGTH {
                    continue;
                }
                let y_far = top * hf;
                let dy_px = delta_y * hf;
                let y_low = (y_far.min(y_far + dy_px).floor().max(0.0) as usize).min(h);
                let y_high = (y_far.max(y_far + dy_px).ceil().max(0.0) as usize).min(h);
                for y in y_low..y_high {
                    let t = ((y as f32 + 0.5 - y_far) / dy_px).clamp(0.0, 1.0);
                    let xl = (fl + (nl - fl) * t) * wf;
                    let xr = (fr + (nr - fr) * t) * wf;
                    let left = xl.min(xr);
                    let right = xl.max(xr);
                    let w_px = (right - left).max(0.0);
                    let iw = far + (near - far) * t;
                    let v = if iw > field_line::MINIMUM_INVERSE_W { (near * t / iw).clamp(0.0, 1.0) } else { t };
                    let (x0, x1, radius, scale) = if w_px >= field_line::NARROW_WIDTH {
                        (left.floor().max(0.0) as usize, (right.ceil().max(0.0) as usize).min(w), 0.0_f32, 1.0_f32)
                    } else {
                        let xc = f32::midpoint(left, right);
                        let r = (0.5 * w_px).max(field_line::MINIMUM_NARROW_RADIUS);
                        let narrow_scale = (w_px / (2.0 * r)).clamp(field_line::MINIMUM_NARROW_SCALE, 1.0);
                        (((xc - r).floor().max(0.0)) as usize, ((xc + r).ceil().max(0.0) as usize).min(w), r, narrow_scale)
                    };
                    let xc = f32::midpoint(left, right);
                    for x in x0..x1 {
                        let px_f = x as f32;
                        let (coverage, u) = if w_px >= field_line::NARROW_WIDTH {
                            (
                                ((px_f + 1.0).min(right) - px_f.max(left)).clamp(0.0, 1.0),
                                ((px_f + 0.5 - left) / w_px).clamp(0.0, 1.0),
                            )
                        } else {
                            (
                                (((px_f + 1.0).min(xc + radius) - px_f.max(xc - radius)).clamp(0.0, 1.0)) * scale,
                                0.5,
                            )
                        };
                        if coverage <= field_line::MINIMUM_COVERAGE {
                            continue;
                        }
                        let s = sample_texture(pixels, *tw, *th, u, v, [gpui::MeshWrap::Clamp; 2], true);
                        let alpha = (s[3] * coverage).clamp(0.0, 1.0);
                        if alpha <= field_line::MINIMUM_ALPHA {
                            continue;
                        }
                        let i = (y * w + x) * 4;
                        let inverse = 1.0 - alpha;
                        buffer[i] = (f32::from(buffer[i]) * inverse + s[0] * alpha) as u8;
                        buffer[i + 1] = (f32::from(buffer[i + 1]) * inverse + s[1] * alpha) as u8;
                        buffer[i + 2] = (f32::from(buffer[i + 2]) * inverse + s[2] * alpha) as u8;
                    }
                }
            }
            continue;
        }

        if d.shade == gpui::MeshShade::HLine {
            for quad in mesh.vertices[vi..end].as_chunks::<VERTICES_PER_QUAD>().0 {
                let sy = quad[0].aa[0] * hf;
                let x_left = quad[0].aa[1] * wf;
                let x_right = quad[0].aa[2] * wf;
                let c_edge = quad[0].color;
                let c_mid = quad[0].extra;
                let span = (x_right - x_left).max(1.0);
                let center = f32::midpoint(x_left, x_right);
                let y0 = ((sy - horizontal_line::HALF_HEIGHT).floor().max(0.0) as usize).min(h);
                let y1 = ((sy + horizontal_line::HALF_HEIGHT).ceil().max(0.0) as usize).min(h);
                let x0 = (x_left.floor().max(0.0) as usize).min(w);
                let x1 = (x_right.ceil().max(0.0) as usize).min(w);
                for y in y0..y1 {
                    let wy = (1.0 - (y as f32 + 0.5 - sy).abs()).max(0.0);
                    if wy <= horizontal_line::MINIMUM_COVERAGE {
                        continue;
                    }
                    for x in x0..x1 {
                        let px_f = x as f32;
                        let coverage = ((px_f + 1.0).min(x_right) - px_f.max(x_left)).clamp(0.0, 1.0) * wy;
                        if coverage <= horizontal_line::MINIMUM_COVERAGE {
                            continue;
                        }
                        let t = (1.0 - (px_f + 0.5 - center).abs() * 2.0 / span).clamp(0.0, 1.0);
                        let sr = (c_edge[0] + (c_mid[0] - c_edge[0]) * t).clamp(0.0, 1.0) * 255.0;
                        let sg = (c_edge[1] + (c_mid[1] - c_edge[1]) * t).clamp(0.0, 1.0) * 255.0;
                        let sb = (c_edge[2] + (c_mid[2] - c_edge[2]) * t).clamp(0.0, 1.0) * 255.0;
                        let alpha = ((c_edge[3] + (c_mid[3] - c_edge[3]) * t) * coverage).clamp(0.0, 1.0);
                        let i = (y * w + x) * 4;
                        if additive {
                            buffer[i] = (f32::from(buffer[i]) + sr * alpha).min(255.0) as u8;
                            buffer[i + 1] = (f32::from(buffer[i + 1]) + sg * alpha).min(255.0) as u8;
                            buffer[i + 2] = (f32::from(buffer[i + 2]) + sb * alpha).min(255.0) as u8;
                        } else {
                            let inverse = 1.0 - alpha;
                            buffer[i] = (f32::from(buffer[i]) * inverse + sr * alpha) as u8;
                            buffer[i + 1] = (f32::from(buffer[i + 1]) * inverse + sg * alpha) as u8;
                            buffer[i + 2] = (f32::from(buffer[i + 2]) * inverse + sb * alpha) as u8;
                        }
                    }
                }
            }
            continue;
        }

        let is_dual = matches!(
            d.shade,
            gpui::MeshShade::TexturedDualMultiply
                | gpui::MeshShade::TexturedDualLumaMask
                | gpui::MeshShade::TexturedDualTintLumaMask
        );
        let is_textured = matches!(
            d.shade,
            gpui::MeshShade::Textured
                | gpui::MeshShade::TexturedLinear
                | gpui::MeshShade::TexturedDualMultiply
                | gpui::MeshShade::TexturedDualLumaMask
                | gpui::MeshShade::TexturedDualTintLumaMask
        );
        while vi + 2 < end {
            let v0 = &mesh.vertices[vi];
            let v1 = &mesh.vertices[vi + 1];
            let v2 = &mesh.vertices[vi + 2];
            vi += 3;
            if v0.pos[3] <= 0.0 || v1.pos[3] <= 0.0 || v2.pos[3] <= 0.0 {
                continue;
            }
            let iw0 = 1.0 / v0.pos[3];
            let iw1 = 1.0 / v1.pos[3];
            let iw2 = 1.0 / v2.pos[3];
            let x0 = (v0.pos[0] * iw0 * 0.5 + 0.5) * wf;
            let y0 = (1.0 - (v0.pos[1] * iw0 * 0.5 + 0.5)) * hf;
            let x1 = (v1.pos[0] * iw1 * 0.5 + 0.5) * wf;
            let y1 = (1.0 - (v1.pos[1] * iw1 * 0.5 + 0.5)) * hf;
            let x2 = (v2.pos[0] * iw2 * 0.5 + 0.5) * wf;
            let y2 = (1.0 - (v2.pos[1] * iw2 * 0.5 + 0.5)) * hf;

            let denominator = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
            if denominator.abs() < MINIMUM_TRIANGLE_AREA {
                continue;
            }
            let inverse_denominator = 1.0 / denominator;
            let min_x = x0.min(x1).min(x2).floor().max(0.0) as usize;
            let max_x = (x0.max(x1).max(x2).ceil().max(0.0) as usize).min(w);
            let min_y = y0.min(y1).min(y2).floor().max(0.0) as usize;
            let max_y = (y0.max(y1).max(y2).ceil().max(0.0) as usize).min(h);
            if min_x >= max_x || min_y >= max_y {
                continue;
            }

            let rz0 = (0.5 - reverse_depth::SCALE * (v0.pos[2] * iw0)).clamp(reverse_depth::MINIMUM, reverse_depth::MAXIMUM);
            let rz1 = (0.5 - reverse_depth::SCALE * (v1.pos[2] * iw1)).clamp(reverse_depth::MINIMUM, reverse_depth::MAXIMUM);
            let rz2 = (0.5 - reverse_depth::SCALE * (v2.pos[2] * iw2)).clamp(reverse_depth::MINIMUM, reverse_depth::MAXIMUM);

            let flat_aa = v0.aa;
            let has_texture_clamp = is_textured && !is_dual && v0.extra[0] > FLAG_THRESHOLD;
            let alpha_cutoff = if !has_texture_clamp && flat_aa[3] > 0.0 { flat_aa[3] } else { MINIMUM_VISIBLE_ALPHA };
            let fog_enabled = !has_texture_clamp && (v0.uv[2] > 0.0 || v1.uv[2] > 0.0 || v2.uv[2] > 0.0);

            // Incremental barycentric edge weights:
            // l0 = edge(v1, v2, p) * inv_denom, l1 = edge(v2, v0, p) * inv_denom, l2 = 1 - l0 - l1.
            let dl0_dx = -(y2 - y1) * inverse_denominator;
            let dl0_dy = (x2 - x1) * inverse_denominator;
            let dl1_dx = -(y0 - y2) * inverse_denominator;
            let dl1_dy = (x0 - x2) * inverse_denominator;

            let start_px = min_x as f32 + 0.5;
            let start_py = min_y as f32 + 0.5;
            let mut row_l0 = ((x2 - x1) * (start_py - y1) - (y2 - y1) * (start_px - x1)) * inverse_denominator;
            let mut row_l1 = ((x0 - x2) * (start_py - y2) - (y0 - y2) * (start_px - x2)) * inverse_denominator;

            let texture_clamp_uv = if has_texture_clamp
                && let Some(texture) = texture_reference
            {
                let inverse_tw = 1.0 / texture.0 as f32;
                let inverse_th = 1.0 / texture.1 as f32;
                let half_u = 0.5_f32.min(f32::midpoint(flat_aa[2] - flat_aa[0], 1.0));
                let half_v = 0.5_f32.min(f32::midpoint(flat_aa[3] - flat_aa[1], 1.0));
                Some((
                    (flat_aa[0] + half_u) * inverse_tw,
                    (flat_aa[1] + half_v) * inverse_th,
                    (flat_aa[2] + 1.0 - half_u) * inverse_tw,
                    (flat_aa[3] + 1.0 - half_v) * inverse_th,
                ))
            } else {
                None
            };

            for py in min_y..max_y {
                let mut l0 = row_l0;
                let mut l1 = row_l1;
                let row_z_offset = py * w;
                let mut hit_row = false;
                for pixel_x in min_x..max_x {
                    let l2 = 1.0 - l0 - l1;
                    if l0 >= -BARYCENTRIC_TOLERANCE && l1 >= -BARYCENTRIC_TOLERANCE && l2 >= -BARYCENTRIC_TOLERANCE {
                        hit_row = true;
                        let z_index = row_z_offset + pixel_x;
                        let rz = l0 * rz0 + l1 * rz1 + l2 * rz2;
                        if !depth_test || rz >= depth_buffer[z_index] {
                            let p0 = l0 * iw0;
                            let p1 = l1 * iw1;
                            let p2 = l2 * iw2;
                            let w_sum = p0 + p1 + p2;
                            let (b0, b1, b2) = if w_sum > MINIMUM_INVERSE_W_SUM {
                                let inverse_ws = 1.0 / w_sum;
                                (p0 * inverse_ws, p1 * inverse_ws, p2 * inverse_ws)
                            } else {
                                (l0, l1, l2)
                            };
                            let vr = (b0 * v0.color[0] + b1 * v1.color[0] + b2 * v2.color[0]).clamp(0.0, MAXIMUM_LIT_COLOR);
                            let vg = (b0 * v0.color[1] + b1 * v1.color[1] + b2 * v2.color[1]).clamp(0.0, MAXIMUM_LIT_COLOR);
                            let vertex_blue = (b0 * v0.color[2] + b1 * v1.color[2] + b2 * v2.color[2]).clamp(0.0, MAXIMUM_LIT_COLOR);
                            let vertex_alpha = (b0 * v0.color[3] + b1 * v1.color[3] + b2 * v2.color[3]).clamp(0.0, MAXIMUM_ALPHA);
                            let (mut sr, mut sg, mut sb, alpha) = if is_dual
                                && let (Some(texture0), Some(texture1)) = (texture_reference, texture1_reference)
                            {
                                let (tw0, th0, px0) = &**texture0;
                                let (tw1, th1, px1) = &**texture1;
                                let u0 = b0 * v0.uv[0] + b1 * v1.uv[0] + b2 * v2.uv[0];
                                let v0_uv = b0 * v0.uv[1] + b1 * v1.uv[1] + b2 * v2.uv[1];
                                let u1 = b0 * v0.extra[2] + b1 * v1.extra[2] + b2 * v2.extra[2];
                                let v1_uv = b0 * v0.extra[3] + b1 * v1.extra[3] + b2 * v2.extra[3];
                                let t0 = sample_texture(px0, *tw0, *th0, u0, v0_uv, d.wrap, true);
                                let t1 = sample_texture(px1, *tw1, *th1, u1, v1_uv, d.wrap1, true);
                                match d.shade {
                                    gpui::MeshShade::TexturedDualLumaMask => {
                                        let m_luma = (luma_weight::RED * t1[0] + luma_weight::GREEN * t1[1] + luma_weight::BLUE * t1[2]) / 255.0;
                                        let ma = m_luma.min(t1[3]);
                                        (
                                            (t0[0] * vr).min(255.0),
                                            (t0[1] * vg).min(255.0),
                                            (t0[2] * vertex_blue).min(255.0),
                                            (t0[3] * ma * vertex_alpha).min(1.0),
                                        )
                                    }
                                    gpui::MeshShade::TexturedDualTintLumaMask => {
                                        let m_luma = (luma_weight::RED * t1[0] + luma_weight::GREEN * t1[1] + luma_weight::BLUE * t1[2]) / 255.0;
                                        let ma = m_luma.min(t1[3]);
                                        (
                                            (t0[0] * (t1[0] / 255.0) * vr).min(255.0),
                                            (t0[1] * (t1[1] / 255.0) * vg).min(255.0),
                                            (t0[2] * (t1[2] / 255.0) * vertex_blue).min(255.0),
                                            (t0[3] * ma * vertex_alpha).min(1.0),
                                        )
                                    }
                                    _ => (
                                        (t0[0] * (t1[0] / 255.0) * vr).min(255.0),
                                        (t0[1] * (t1[1] / 255.0) * vg).min(255.0),
                                        (t0[2] * (t1[2] / 255.0) * vertex_blue).min(255.0),
                                        (t0[3] * t1[3] * vertex_alpha).min(1.0),
                                    ),
                                }
                            } else if is_textured
                                && let Some(texture) = texture_reference
                            {
                                let (tw, th, pixels) = &**texture;
                                let mut u = b0 * v0.uv[0] + b1 * v1.uv[0] + b2 * v2.uv[0];
                                let mut v = b0 * v0.uv[1] + b1 * v1.uv[1] + b2 * v2.uv[1];
                                if let Some((u_low, v_low, u_high, v_high)) = texture_clamp_uv {
                                    u = u.clamp(u_low, u_high);
                                    v = v.clamp(v_low, v_high);
                                }
                                let t = sample_texture(pixels, *tw, *th, u, v, d.wrap, linear);
                                (
                                    (t[0] * vr).min(255.0),
                                    (t[1] * vg).min(255.0),
                                    (t[2] * vertex_blue).min(255.0),
                                    (t[3] * vertex_alpha).min(1.0),
                                )
                            } else {
                                (
                                    (vr * 255.0).min(255.0),
                                    (vg * 255.0).min(255.0),
                                    (vertex_blue * 255.0).min(255.0),
                                    vertex_alpha.min(1.0),
                                )
                            };
                            if alpha > alpha_cutoff {
                                if fog_enabled {
                                    let fog = (b0 * v0.uv[2] + b1 * v1.uv[2] + b2 * v2.uv[2]).clamp(0.0, 1.0);
                                    if fog > 0.0 {
                                        let inverse_f = 1.0 - fog;
                                        sr = sr * inverse_f + flat_aa[0] * 255.0 * fog;
                                        sg = sg * inverse_f + flat_aa[1] * 255.0 * fog;
                                        sb = sb * inverse_f + flat_aa[2] * 255.0 * fog;
                                    }
                                }
                                if depth_write {
                                    depth_buffer[z_index] = rz;
                                }
                                let o = z_index * 4;
                                if d.cover {
                                    buffer[o] = 0;
                                    buffer[o + 1] = 0;
                                    buffer[o + 2] = 0;
                                } else if multiply {
                                    let mr = 1.0 - alpha + (sr / 255.0) * alpha;
                                    let blended_green = 1.0 - alpha + (sg / 255.0) * alpha;
                                    let mb = 1.0 - alpha + (sb / 255.0) * alpha;
                                    buffer[o] = (f32::from(buffer[o]) * mr).clamp(0.0, 255.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) * blended_green).clamp(0.0, 255.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) * mb).clamp(0.0, 255.0) as u8;
                                } else if additive {
                                    buffer[o] = (f32::from(buffer[o]) + sr * alpha).min(255.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) + sg * alpha).min(255.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) + sb * alpha).min(255.0) as u8;
                                } else if subtract {
                                    buffer[o] = (f32::from(buffer[o]) - sr * alpha).max(0.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) - sg * alpha).max(0.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) - sb * alpha).max(0.0) as u8;
                                } else {
                                    let inverse = 1.0 - alpha;
                                    buffer[o] = (f32::from(buffer[o]) * inverse + sr * alpha).clamp(0.0, 255.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) * inverse + sg * alpha).clamp(0.0, 255.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) * inverse + sb * alpha).clamp(0.0, 255.0) as u8;
                                }
                            }
                        }
                    } else if hit_row {
                        break;
                    }
                    l0 += dl0_dx;
                    l1 += dl1_dx;
                }
                row_l0 += dl0_dy;
                row_l1 += dl1_dy;
            }
        }
    }
}

/// TeaGFX factors for combining the second texture layer (`getAlpha` in `DefaultPSFuncTex.h`). Every other value is `1`.
mod layer_blend_factor {
    pub const ZERO: u8 = 0;
    pub const SOURCE_ALPHA: u8 = 2;
    pub const INVERSE_SOURCE_ALPHA: u8 = 3;
    pub const DESTINATION_ALPHA: u8 = 4;
    pub const INVERSE_DESTINATION_ALPHA: u8 = 5;
}

/// TeaGFX functions for combining the second texture layer (`combineTexture` in `DefaultPSFuncTex.h`). Every other value adds.
mod layer_blend_function {
    pub const SUBTRACT: u8 = 1;
    pub const MULTIPLY: u8 = 2;
}

/// `SvoDraw::lighting_model`. Lambert (`1`) is the default.
mod lighting_model {
    pub const CONSTANT: u32 = 0;
    /// This model and all above it have a specular term.
    pub const PHONG: u32 = 2;
    pub const HALF_LAMBERT: u32 = 3;
    pub const TWO_SIDED: u32 = 4;
}

/// What the alpha channel of the specular texture holds.
mod specular_map {
    pub const TYPE_MASK: u32 = 3;
    pub const ALPHA_IS_SHININESS: u32 = 1;
    pub const ALPHA_IS_ENVIRONMENT_MASK: u32 = 2;
    /// Alpha blends from the texture colour alone to the colour times the material's specular colour.
    pub const ALPHA_BLENDS_COLOR: u32 = 3;
    /// Specular exponent at full alpha.
    pub const ALPHA_TO_SHININESS: f32 = 256.0;
}

/// Boost of bright pixels after colour grading, as in `svo.wgsl`.
mod bloom_lift {
    pub const MINIMUM_STRENGTH: f32 = 1e-3;
    pub const LUMA_THRESHOLD: f32 = 0.65;
}

/// Parallel lights and point lights a draw evaluates, each.
const MAXIMUM_LIGHTS: u32 = 3;
/// Bone weights at or below this are ignored.
const MINIMUM_BONE_WEIGHT: f32 = 1e-4;
/// Lower limit of the exponents of the fresnel and edge alpha terms.
const MINIMUM_FALLOFF_POWER: f32 = 0.01;
/// A specular colour at or below this brightness does not dim the environment map.
const MINIMUM_ENVIRONMENT_MASK: f32 = 1e-4;
/// Fog at or below this is not blended.
const MINIMUM_FOG: f32 = 1e-4;

#[derive(Clone, Copy)]
struct SvoClipVertex {
    clip: [f32; 4],
    world_position: [f32; 3],
    world_normal: [f32; 3],
    uv0: [f32; 2],
    uv1: [f32; 2],
    color: [f32; 4],
}

impl SvoClipVertex {
    #[inline]
    fn lerp(a: Self, b: Self, t: f32) -> Self {
        let s = 1.0 - t;
        Self {
            clip: std::array::from_fn(|i| a.clip[i] * s + b.clip[i] * t),
            world_position: std::array::from_fn(|i| a.world_position[i] * s + b.world_position[i] * t),
            world_normal: std::array::from_fn(|i| a.world_normal[i] * s + b.world_normal[i] * t),
            uv0: [a.uv0[0] * s + b.uv0[0] * t, a.uv0[1] * s + b.uv0[1] * t],
            uv1: [a.uv1[0] * s + b.uv1[0] * t, a.uv1[1] * s + b.uv1[1] * t],
            color: std::array::from_fn(|i| a.color[i] * s + b.color[i] * t),
        }
    }
}

#[inline]
fn svo_multiply_row4(m: [[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2] + m[0][3] * v[3],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2] + m[1][3] * v[3],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2] + m[2][3] * v[3],
        m[3][0] * v[0] + m[3][1] * v[1] + m[3][2] * v[2] + m[3][3] * v[3],
    ]
}

#[inline]
fn svo_teagfx_alpha(factor: u8, destination_a: f32, source_a: f32) -> f32 {
    match factor {
        layer_blend_factor::ZERO => 0.0,
        layer_blend_factor::SOURCE_ALPHA => source_a,
        layer_blend_factor::INVERSE_SOURCE_ALPHA => 1.0 - source_a,
        layer_blend_factor::DESTINATION_ALPHA => destination_a,
        layer_blend_factor::INVERSE_DESTINATION_ALPHA => 1.0 - destination_a,
        _ => 1.0,
    }
}

#[inline]
fn svo_light_mask_matches(lane_mask: u32, node_mask: u32) -> bool {
    lane_mask == 0 || node_mask == 0 || (lane_mask & node_mask) != 0
}

#[expect(clippy::too_many_lines, reason = "software rasterizer parity path for GPU SvoDraw")]
fn rasterize_svo_draw(
    mesh: &gpui::MeshData,
    draw: &SvoDraw,
    width: u32,
    height: u32,
    buffer: &mut [u8],
    depth_buffer: &mut [f32],
    texture_map: &RasterTextureMap,
) {
    let Some(camera) = mesh.svo_cameras.get(draw.camera_idx as usize) else { return };
    let lights = mesh
        .svo_lights
        .get(draw.lights_idx as usize)
        .copied()
        .unwrap_or_default();
    let svo_vertices = &draw.mesh.vertices;
    let svo_indices = &draw.mesh.indices;
    if svo_vertices.is_empty() || svo_indices.len() < 3 {
        return;
    }

    let flags = draw.flags;
    let use_skin = draw.bone_count > 0 && (draw.bone_offset as usize) < mesh.svo_bones.len();
    let bones = if use_skin {
        let start = draw.bone_offset as usize;
        let end = (start + draw.bone_count as usize).min(mesh.svo_bones.len());
        &mesh.svo_bones[start..end]
    } else {
        &[]
    };

    let m = draw.model;
    let m0 = [m[0][0], m[0][1], m[0][2]];
    let m1 = [m[1][0], m[1][1], m[1][2]];
    let m2 = [m[2][0], m[2][1], m[2][2]];
    let c0 = cross(m1, m2);
    let c1 = cross(m2, m0);
    let c2 = cross(m0, m1);
    let determinant = dot(m0, c0);
    let determinant_sign = if determinant < 0.0 { -1.0_f32 } else { 1.0_f32 };

    let mut transformed: Vec<SvoClipVertex> = Vec::with_capacity(svo_vertices.len());
    for v in svo_vertices {
        let (mut lp, mut ln) = (v.pos, v.normal);
        if !bones.is_empty() {
            let mut sp = [0.0_f32; 3];
            let mut sn = [0.0_f32; 3];
            let mut weight_sum = 0.0_f32;
            for k in 0..4 {
                let w = v.blend_weights[k];
                let bi = usize::from(v.blend_indices[k]);
                if w > MINIMUM_BONE_WEIGHT && bi < bones.len() {
                    let b = bones[bi].rows;
                    sp[0] += (b[0][0] * v.pos[0] + b[0][1] * v.pos[1] + b[0][2] * v.pos[2] + b[0][3]) * w;
                    sp[1] += (b[1][0] * v.pos[0] + b[1][1] * v.pos[1] + b[1][2] * v.pos[2] + b[1][3]) * w;
                    sp[2] += (b[2][0] * v.pos[0] + b[2][1] * v.pos[1] + b[2][2] * v.pos[2] + b[2][3]) * w;
                    sn[0] += (b[0][0] * v.normal[0] + b[0][1] * v.normal[1] + b[0][2] * v.normal[2]) * w;
                    sn[1] += (b[1][0] * v.normal[0] + b[1][1] * v.normal[1] + b[1][2] * v.normal[2]) * w;
                    sn[2] += (b[2][0] * v.normal[0] + b[2][1] * v.normal[1] + b[2][2] * v.normal[2]) * w;
                    weight_sum += w;
                }
            }
            if weight_sum > MINIMUM_BONE_WEIGHT {
                let inverse = weight_sum.recip();
                lp = [sp[0] * inverse, sp[1] * inverse, sp[2] * inverse];
                ln = [sn[0] * inverse, sn[1] * inverse, sn[2] * inverse];
            }
        }
        let wp4 = svo_multiply_row4(m, [lp[0], lp[1], lp[2], 1.0]);
        let world_position = [wp4[0], wp4[1], wp4[2]];
        let wn_raw = [dot(c0, ln) * determinant_sign, dot(c1, ln) * determinant_sign, dot(c2, ln) * determinant_sign];
        let wn_length = (wn_raw[0] * wn_raw[0] + wn_raw[1] * wn_raw[1] + wn_raw[2] * wn_raw[2]).sqrt();
        let world_normal = if wn_length > MINIMUM_VECTOR_LENGTH {
            [wn_raw[0] / wn_length, wn_raw[1] / wn_length, wn_raw[2] / wn_length]
        } else {
            [0.0, 1.0, 0.0]
        };
        let clip = svo_multiply_row4(camera.view_proj, [world_position[0], world_position[1], world_position[2], 1.0]);
        let color = if (flags & gpui::svo_flags::USE_VERTEX_COLOR) != 0 {
            v.color
        } else if (flags & gpui::svo_flags::USE_VERTEX_ALPHA) != 0 {
            [1.0, 1.0, 1.0, v.color[3]]
        } else {
            [1.0; 4]
        };
        transformed.push(SvoClipVertex {
            clip,
            world_position,
            world_normal,
            uv0: [
                v.uv0[0] * draw.uv0_xform[0] + draw.uv0_xform[2],
                v.uv0[1] * draw.uv0_xform[1] + draw.uv0_xform[3],
            ],
            uv1: [
                v.uv1[0] * draw.uv1_xform[0] + draw.uv1_xform[2],
                v.uv1[1] * draw.uv1_xform[1] + draw.uv1_xform[3],
            ],
            color,
        });
    }

    let lookup_slot = |slot: &gpui::SvoTexSlot| {
        slot.texture
            .as_ref()
            .and_then(|texture| texture_map.get(&texture.id()).map(|t| (t, slot.wrap)))
    };
    let texture_base = if (flags & gpui::svo_flags::HAS_TEX_BASE) != 0 { lookup_slot(&draw.tex_base) } else { None };
    let texture_multi0 = if (flags & gpui::svo_flags::HAS_TEX_MULTI0) != 0 { lookup_slot(&draw.tex_multi0) } else { None };
    let texture_environment = if (flags & gpui::svo_flags::HAS_TEX_ENV) != 0 { lookup_slot(&draw.tex_env) } else { None };
    let texture_specular = if (flags & gpui::svo_flags::HAS_TEX_SPECULAR) != 0 { lookup_slot(&draw.tex_specular) } else { None };
    let texture_incandescence = if (flags & gpui::svo_flags::HAS_TEX_INCAND) != 0 { lookup_slot(&draw.tex_incand) } else { None };

    let alpha_reference = draw.alpha_clip_fog[0];
    let z_clip_min = draw.alpha_clip_fog[1];
    let z_clip_max = draw.edge_alpha_sb[2];
    let z_clip_enabled = draw.alpha_clip_fog[2] > FLAG_THRESHOLD;
    let fog_enabled = draw.alpha_clip_fog[3] > FLAG_THRESHOLD;

    let w = width as usize;
    let h = height as usize;
    let wf = width as f32;
    let hf = height as f32;
    let additive = draw.blend.is_additive();
    let multiply = draw.blend.is_multiply();
    let subtract = draw.blend.is_subtract();
    let depth_test = draw.blend.uses_depth();
    let depth_write = draw.blend.writes_depth();
    let eye_position = [camera.eye_pos[0], camera.eye_pos[1], camera.eye_pos[2]];

    for triangle in svo_indices.as_chunks::<3>().0 {
        let (i0, i1, i2) = (triangle[0] as usize, triangle[1] as usize, triangle[2] as usize);
        if i0 >= transformed.len() || i1 >= transformed.len() || i2 >= transformed.len() {
            continue;
        }
        let c0 = transformed[i0];
        let c1 = transformed[i1];
        let c2 = transformed[i2];
        if z_clip_enabled {
            let z0 = c0.world_position[2];
            let z1 = c1.world_position[2];
            let z2 = c2.world_position[2];
            if (z0 < z_clip_min && z1 < z_clip_min && z2 < z_clip_min)
                || (z0 > z_clip_max && z1 > z_clip_max && z2 > z_clip_max)
            {
                continue;
            }
        }
        if (c0.clip[0] < -c0.clip[3] && c1.clip[0] < -c1.clip[3] && c2.clip[0] < -c2.clip[3])
            || (c0.clip[0] > c0.clip[3] && c1.clip[0] > c1.clip[3] && c2.clip[0] > c2.clip[3])
            || (c0.clip[1] < -c0.clip[3] && c1.clip[1] < -c1.clip[3] && c2.clip[1] < -c2.clip[3])
            || (c0.clip[1] > c0.clip[3] && c1.clip[1] > c1.clip[3] && c2.clip[1] > c2.clip[3])
        {
            continue;
        }

        // Near-plane clip against `w >= 1.0`.
        let mut polygon = [c0; MAXIMUM_CLIPPED_POLYGON_VERTICES];
        let polygon_length = if c0.clip[3] >= MINIMUM_CLIP_W && c1.clip[3] >= MINIMUM_CLIP_W && c2.clip[3] >= MINIMUM_CLIP_W {
            polygon[0] = c0;
            polygon[1] = c1;
            polygon[2] = c2;
            3
        } else {
            let input = [c0, c1, c2];
            let mut n = 0usize;
            for k in 0..3 {
                let a = input[k];
                let b = input[(k + 1) % 3];
                let a_in = a.clip[3] >= MINIMUM_CLIP_W;
                let b_in = b.clip[3] >= MINIMUM_CLIP_W;
                if a_in {
                    polygon[n] = a;
                    n += 1;
                }
                if a_in != b_in {
                    let t = (MINIMUM_CLIP_W - a.clip[3]) / (b.clip[3] - a.clip[3]);
                    polygon[n] = SvoClipVertex::lerp(a, b, t);
                    n += 1;
                }
            }
            n
        };
        if polygon_length < 3 {
            continue;
        }

        for k in 1..(polygon_length - 1) {
            let v0 = polygon[0];
            let v1 = polygon[k];
            let v2 = polygon[k + 1];
            let iw0 = 1.0 / v0.clip[3];
            let iw1 = 1.0 / v1.clip[3];
            let iw2 = 1.0 / v2.clip[3];
            let x0 = (v0.clip[0] * iw0 * 0.5 + 0.5) * wf;
            let y0 = (1.0 - (v0.clip[1] * iw0 * 0.5 + 0.5)) * hf;
            let x1 = (v1.clip[0] * iw1 * 0.5 + 0.5) * wf;
            let y1 = (1.0 - (v1.clip[1] * iw1 * 0.5 + 0.5)) * hf;
            let x2 = (v2.clip[0] * iw2 * 0.5 + 0.5) * wf;
            let y2 = (1.0 - (v2.clip[1] * iw2 * 0.5 + 0.5)) * hf;

            let denominator = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
            if denominator.abs() < MINIMUM_TRIANGLE_AREA {
                continue;
            }
            match draw.cull {
                gpui::SvoCullMode::Back if denominator > 0.0 => continue,
                gpui::SvoCullMode::Front if denominator < 0.0 => continue,
                _ => {}
            }
            let inverse_denominator = 1.0 / denominator;
            let min_x = x0.min(x1).min(x2).floor().max(0.0) as usize;
            let max_x = (x0.max(x1).max(x2).ceil().max(0.0) as usize).min(w);
            let min_y = y0.min(y1).min(y2).floor().max(0.0) as usize;
            let max_y = (y0.max(y1).max(y2).ceil().max(0.0) as usize).min(h);
            if min_x >= max_x || min_y >= max_y {
                continue;
            }

            let rz0 = (0.5 - reverse_depth::SCALE * (v0.clip[2] * iw0)).clamp(reverse_depth::MINIMUM, reverse_depth::MAXIMUM);
            let rz1 = (0.5 - reverse_depth::SCALE * (v1.clip[2] * iw1)).clamp(reverse_depth::MINIMUM, reverse_depth::MAXIMUM);
            let rz2 = (0.5 - reverse_depth::SCALE * (v2.clip[2] * iw2)).clamp(reverse_depth::MINIMUM, reverse_depth::MAXIMUM);

            let dl0_dx = -(y2 - y1) * inverse_denominator;
            let dl0_dy = (x2 - x1) * inverse_denominator;
            let dl1_dx = -(y0 - y2) * inverse_denominator;
            let dl1_dy = (x0 - x2) * inverse_denominator;
            let start_px = min_x as f32 + 0.5;
            let start_py = min_y as f32 + 0.5;
            let mut row_l0 = ((x2 - x1) * (start_py - y1) - (y2 - y1) * (start_px - x1)) * inverse_denominator;
            let mut row_l1 = ((x0 - x2) * (start_py - y2) - (y0 - y2) * (start_px - x2)) * inverse_denominator;

            for py in min_y..max_y {
                let mut l0 = row_l0;
                let mut l1 = row_l1;
                let row_z_offset = py * w;
                let mut hit_row = false;
                for pixel_x in min_x..max_x {
                    let l2 = 1.0 - l0 - l1;
                    if l0 >= -BARYCENTRIC_TOLERANCE && l1 >= -BARYCENTRIC_TOLERANCE && l2 >= -BARYCENTRIC_TOLERANCE {
                        hit_row = true;
                        let z_index = row_z_offset + pixel_x;
                        let rz = l0 * rz0 + l1 * rz1 + l2 * rz2;
                        if !depth_test || rz >= depth_buffer[z_index] {
                            let p0 = l0 * iw0;
                            let p1 = l1 * iw1;
                            let p2 = l2 * iw2;
                            let w_sum = p0 + p1 + p2;
                            let (b0, b1, b2) = if w_sum > MINIMUM_INVERSE_W_SUM {
                                let inverse_ws = 1.0 / w_sum;
                                (p0 * inverse_ws, p1 * inverse_ws, p2 * inverse_ws)
                            } else {
                                (l0, l1, l2)
                            };
                            let wp = [
                                b0 * v0.world_position[0] + b1 * v1.world_position[0] + b2 * v2.world_position[0],
                                b0 * v0.world_position[1] + b1 * v1.world_position[1] + b2 * v2.world_position[1],
                                b0 * v0.world_position[2] + b1 * v1.world_position[2] + b2 * v2.world_position[2],
                            ];
                            if z_clip_enabled && (wp[2] < z_clip_min || wp[2] > z_clip_max) {
                                l0 += dl0_dx;
                                l1 += dl1_dx;
                                continue;
                            }
                            let u0 = b0 * v0.uv0[0] + b1 * v1.uv0[0] + b2 * v2.uv0[0];
                            let v0_uv = b0 * v0.uv0[1] + b1 * v1.uv0[1] + b2 * v2.uv0[1];
                            let mut base = if let Some((texture, wrap)) = texture_base {
                                let s = sample_texture(&texture.2, texture.0, texture.1, u0, v0_uv, wrap, true);
                                [s[0] / 255.0, s[1] / 255.0, s[2] / 255.0, s[3]]
                            } else {
                                [1.0; 4]
                            };
                            if let Some((texture1, wrap1)) = texture_multi0 {
                                let u1 = b0 * v0.uv1[0] + b1 * v1.uv1[0] + b2 * v2.uv1[0];
                                let v1_uv = b0 * v0.uv1[1] + b1 * v1.uv1[1] + b2 * v2.uv1[1];
                                let s1 = sample_texture(&texture1.2, texture1.0, texture1.1, u1, v1_uv, wrap1, true);
                                let source = [s1[0] / 255.0, s1[1] / 255.0, s1[2] / 255.0, s1[3]];
                                match draw.layer_blend_fn {
                                    layer_blend_function::SUBTRACT => {
                                        let sa = svo_teagfx_alpha(draw.layer_blend_src, base[3], source[3]);
                                        let da = svo_teagfx_alpha(draw.layer_blend_dst, base[3], source[3]);
                                        for c in 0..3 {
                                            base[c] = (base[c] * da - source[c] * sa).max(0.0);
                                        }
                                    }
                                    layer_blend_function::MULTIPLY => {
                                        for c in 0..4 {
                                            base[c] *= source[c];
                                        }
                                    }
                                    _ => {
                                        let sa = svo_teagfx_alpha(draw.layer_blend_src, base[3], source[3]);
                                        let da = svo_teagfx_alpha(draw.layer_blend_dst, base[3], source[3]);
                                        for c in 0..3 {
                                            base[c] = source[c] * sa + base[c] * da;
                                        }
                                    }
                                }
                            }
                            let vc = [
                                b0 * v0.color[0] + b1 * v1.color[0] + b2 * v2.color[0],
                                b0 * v0.color[1] + b1 * v1.color[1] + b2 * v2.color[1],
                                b0 * v0.color[2] + b1 * v1.color[2] + b2 * v2.color[2],
                                b0 * v0.color[3] + b1 * v1.color[3] + b2 * v2.color[3],
                            ];
                            let mut out_a = (base[3] * vc[3] * draw.diffuse_color[3]).clamp(0.0, MAXIMUM_ALPHA);
                            if alpha_reference >= 0.0 && out_a < alpha_reference {
                                l0 += dl0_dx;
                                l1 += dl1_dx;
                                continue;
                            }
                            let n = normalize([
                                b0 * v0.world_normal[0] + b1 * v1.world_normal[0] + b2 * v2.world_normal[0],
                                b0 * v0.world_normal[1] + b1 * v1.world_normal[1] + b2 * v2.world_normal[1],
                                b0 * v0.world_normal[2] + b1 * v1.world_normal[2] + b2 * v2.world_normal[2],
                            ]);
                            let view_v = normalize([eye_position[0] - wp[0], eye_position[1] - wp[1], eye_position[2] - wp[2]]);
                            let normal_dot_view = dot(n, view_v).clamp(0.0, 1.0);
                            let fn_value = if (flags & gpui::svo_flags::USE_FRESNEL) != 0 {
                                ((1.0 - normal_dot_view).powf(draw.fresnel[2].max(MINIMUM_FALLOFF_POWER)) * draw.fresnel[0] + draw.fresnel[1]).clamp(0.0, 1.0)
                            } else {
                                1.0
                            };
                            let albedo = [
                                base[0] * vc[0] * draw.diffuse_color[0],
                                base[1] * vc[1] * draw.diffuse_color[1],
                                base[2] * vc[2] * draw.diffuse_color[2],
                            ];
                            let specular_type = (flags >> gpui::svo_flags::SPEC_MAP_TYPE_SHIFT) & specular_map::TYPE_MASK;
                            let mut specular_mask_rgb = [
                                draw.specular_shininess[0],
                                draw.specular_shininess[1],
                                draw.specular_shininess[2],
                            ];
                            let mut shin = draw.specular_shininess[3].max(1.0);
                            let mut environment_mask = luma_weight::RED * specular_mask_rgb[0] + luma_weight::GREEN * specular_mask_rgb[1] + luma_weight::BLUE * specular_mask_rgb[2];
                            if let Some((specular_texture, specular_wrap)) = texture_specular {
                                let s = sample_texture(&specular_texture.2, specular_texture.0, specular_texture.1, u0, v0_uv, specular_wrap, true);
                                let sr = [s[0] / 255.0, s[1] / 255.0, s[2] / 255.0];
                                let sa = s[3];
                                specular_mask_rgb = [
                                    sr[0] * draw.specular_shininess[0],
                                    sr[1] * draw.specular_shininess[1],
                                    sr[2] * draw.specular_shininess[2],
                                ];
                                environment_mask = luma_weight::RED * specular_mask_rgb[0] + luma_weight::GREEN * specular_mask_rgb[1] + luma_weight::BLUE * specular_mask_rgb[2];
                                match specular_type {
                                    specular_map::ALPHA_IS_SHININESS => shin = (sa * specular_map::ALPHA_TO_SHININESS).max(1.0),
                                    specular_map::ALPHA_IS_ENVIRONMENT_MASK => environment_mask = sa,
                                    specular_map::ALPHA_BLENDS_COLOR => {
                                        specular_mask_rgb = [
                                            sr[0] * (1.0 + (draw.specular_shininess[0] - 1.0) * sa),
                                            sr[1] * (1.0 + (draw.specular_shininess[1] - 1.0) * sa),
                                            sr[2] * (1.0 + (draw.specular_shininess[2] - 1.0) * sa),
                                        ];
                                        environment_mask = luma_weight::RED * specular_mask_rgb[0] + luma_weight::GREEN * specular_mask_rgb[1] + luma_weight::BLUE * specular_mask_rgb[2];
                                    }
                                    _ => {}
                                }
                            } else if environment_mask <= MINIMUM_ENVIRONMENT_MASK {
                                environment_mask = 1.0;
                            }
                            let mut rgb = if draw.lighting_model == lighting_model::CONSTANT {
                                albedo
                            } else {
                                let mut difference = [
                                    lights.ambient[0] + draw.mat_ambient_normal[0],
                                    lights.ambient[1] + draw.mat_ambient_normal[1],
                                    lights.ambient[2] + draw.mat_ambient_normal[2],
                                ];
                                if !additive
                                    && lights.hemi_dir[3] > FLAG_THRESHOLD
                                    && svo_light_mask_matches(lights.counts[3], draw.light_mask)
                                {
                                    let t = (dot(n, [lights.hemi_dir[0], lights.hemi_dir[1], lights.hemi_dir[2]]) * 0.5 + 0.5).clamp(0.0, 1.0);
                                    for (c, d) in difference.iter_mut().enumerate() {
                                        *d += lights.hemi_ground[c] + (lights.hemi_sky[c] - lights.hemi_ground[c]) * t;
                                    }
                                }
                                let do_specular = draw.lighting_model >= lighting_model::PHONG;
                                let mut specular = [0.0_f32; 3];
                                let evaluate_diffuse = |normal_dot_light: f32| match draw.lighting_model {
                                    lighting_model::HALF_LAMBERT => {
                                        let hl = normal_dot_light * 0.5 + 0.5;
                                        hl * hl
                                    }
                                    lighting_model::TWO_SIDED => if normal_dot_light < 0.0 { -normal_dot_light * two_sided::BACK_FACTOR } else { normal_dot_light * two_sided::FRONT_FACTOR },
                                    _ => normal_dot_light.max(0.0),
                                };
                                for i in 0..(lights.counts[0].min(MAXIMUM_LIGHTS) as usize) {
                                    if !svo_light_mask_matches(lights.parallel_masks[i], draw.light_mask) {
                                        continue;
                                    }
                                    let light_direction = [lights.parallel_dir[i][0], lights.parallel_dir[i][1], lights.parallel_dir[i][2]];
                                    let lc = lights.parallel_color[i];
                                    let normal_dot_light = dot(n, light_direction);
                                    let dterm = evaluate_diffuse(normal_dot_light);
                                    for (c, d) in difference.iter_mut().enumerate() {
                                        *d += lc[c] * dterm;
                                    }
                                    if do_specular && normal_dot_light > 0.0 {
                                        let half_direction = normalize([light_direction[0] + view_v[0], light_direction[1] + view_v[1], light_direction[2] + view_v[2]]);
                                        let sp = dot(n, half_direction).max(0.0).powf(shin);
                                        for (c, s) in specular.iter_mut().enumerate() {
                                            *s += lc[c] * sp;
                                        }
                                    }
                                }
                                for i in 0..(lights.counts[1].min(MAXIMUM_LIGHTS) as usize) {
                                    if !svo_light_mask_matches(lights.point_masks[i], draw.light_mask) {
                                        continue;
                                    }
                                    let to_l = [
                                        lights.point_pos_end[i][0] - wp[0],
                                        lights.point_pos_end[i][1] - wp[1],
                                        lights.point_pos_end[i][2] - wp[2],
                                    ];
                                    let distance = (to_l[0] * to_l[0] + to_l[1] * to_l[1] + to_l[2] * to_l[2]).sqrt().max(MINIMUM_LIGHT_DISTANCE);
                                    let attenuation = ((lights.point_pos_end[i][3] - distance) * lights.point_color_invspan[i][3]).clamp(0.0, 1.0);
                                    if attenuation <= 0.0 {
                                        continue;
                                    }
                                    let light_direction = [to_l[0] / distance, to_l[1] / distance, to_l[2] / distance];
                                    let normal_dot_light = dot(n, light_direction);
                                    let dterm = evaluate_diffuse(normal_dot_light) * attenuation;
                                    for (c, d) in difference.iter_mut().enumerate() {
                                        *d += lights.point_color_invspan[i][c] * dterm;
                                    }
                                    if do_specular && normal_dot_light > 0.0 {
                                        let half_direction = normalize([light_direction[0] + view_v[0], light_direction[1] + view_v[1], light_direction[2] + view_v[2]]);
                                        let sp = dot(n, half_direction).max(0.0).powf(shin) * attenuation;
                                        for (c, s) in specular.iter_mut().enumerate() {
                                            *s += lights.point_color_invspan[i][c] * sp;
                                        }
                                    }
                                }
                                let mut out = [
                                    albedo[0] * difference[0] + specular[0] * specular_mask_rgb[0] * fn_value,
                                    albedo[1] * difference[1] + specular[1] * specular_mask_rgb[1] * fn_value,
                                    albedo[2] * difference[2] + specular[2] * specular_mask_rgb[2] * fn_value,
                                ];
                                if (flags & gpui::svo_flags::USE_RIM_LIGHT) != 0
                                    && lights.rim_power_enable[1] > FLAG_THRESHOLD
                                    && svo_light_mask_matches(lights.parallel_masks[3], draw.light_mask)
                                {
                                    let rim = (1.0 - dot(n, view_v).abs().clamp(0.0, 1.0)).powf(lights.rim_power_enable[0].max(MINIMUM_RIM_POWER));
                                    let k = lights.rim_color_bias[3] * draw.emissive_rim[3] * rim;
                                    for (c, o) in out.iter_mut().enumerate() {
                                        *o += lights.rim_color_bias[c] * k;
                                    }
                                }
                                out
                            };
                            if let Some((environment_texture, environment_wrap)) = texture_environment {
                                let vn_x = camera.view_rows[0][0] * n[0] + camera.view_rows[0][1] * n[1] + camera.view_rows[0][2] * n[2];
                                let vn_y = camera.view_rows[1][0] * n[0] + camera.view_rows[1][1] * n[1] + camera.view_rows[1][2] * n[2];
                                let s = sample_texture(&environment_texture.2, environment_texture.0, environment_texture.1, vn_x * 0.5 + 0.5, 0.5 - vn_y * 0.5, environment_wrap, true);
                                let k = draw.fresnel[3] * environment_mask * fn_value / 255.0;
                                rgb[0] += s[0] * k;
                                rgb[1] += s[1] * k;
                                rgb[2] += s[2] * k;
                            }
                            if let Some((incandescence_texture, incandescence_wrap)) = texture_incandescence {
                                let s = sample_texture(&incandescence_texture.2, incandescence_texture.0, incandescence_texture.1, u0, v0_uv, incandescence_wrap, true);
                                rgb[0] += s[0] / 255.0 + draw.emissive_rim[0];
                                rgb[1] += s[1] / 255.0 + draw.emissive_rim[1];
                                rgb[2] += s[2] / 255.0 + draw.emissive_rim[2];
                            } else {
                                rgb[0] += draw.emissive_rim[0];
                                rgb[1] += draw.emissive_rim[1];
                                rgb[2] += draw.emissive_rim[2];
                            }
                            if (flags & gpui::svo_flags::USE_EDGE_ALPHA) != 0 {
                                let ea = (1.0 - dot(view_v, n).abs()).powf(draw.edge_alpha_sb[3].max(MINIMUM_FALLOFF_POWER))
                                    * draw.edge_alpha_sb[0]
                                    + draw.edge_alpha_sb[1];
                                out_a = (out_a - ea).clamp(0.0, 1.0);
                            }
                            if fog_enabled && lights.counts[2] != 0 && svo_light_mask_matches(lights.point_masks[3], draw.light_mask) {
                                let delta_x = wp[0] - eye_position[0];
                                let delta_y = wp[1] - eye_position[1];
                                let delta_z = wp[2] - eye_position[2];
                                let distance = (delta_x * delta_x + delta_y * delta_y + delta_z * delta_z).sqrt();
                                let min_a = lights.fog_range[2].clamp(0.0, 1.0);
                                let max_a = lights.fog_range[3].clamp(min_a, 1.0);
                                let fog = if lights.counts[2] == fog_mode::LINEAR {
                                    let visibility = ((lights.fog_range[0] - distance) * lights.fog_range[1]).clamp(0.0, 1.0);
                                    (1.0 - visibility).clamp(min_a, max_a)
                                } else {
                                    let min_visibility = 1.0 - max_a;
                                    let max_visibility = 1.0 - min_a;
                                    let visibility = ((lights.fog_range[0] - distance) * lights.fog_range[1] + min_visibility).clamp(min_visibility, max_visibility);
                                    (1.0 - visibility).clamp(0.0, 1.0)
                                };
                                if fog > MINIMUM_FOG {
                                    let fc = if additive {
                                        [0.0; 3]
                                    } else if multiply {
                                        [1.0; 3]
                                    } else {
                                        [lights.fog_color[0], lights.fog_color[1], lights.fog_color[2]]
                                    };
                                    for (c, ch) in rgb.iter_mut().enumerate() {
                                        *ch = *ch * (1.0 - fog) + fc[c] * fog;
                                    }
                                }
                            }
                            if (flags & gpui::svo_flags::HAS_POST_GRADE) != 0 && !multiply {
                                let evaluate_pe = |source: [f32; 3]| -> [f32; 3] {
                                    let p0 = draw.post_grade_tint;
                                    let p1 = draw.post_grade_adj;
                                    let mut c = [
                                        ((source[0].max(0.0) + 1.0).powf(p1[3]) - 1.0).max(0.0).powf(p1[2]) + p1[0],
                                        ((source[1].max(0.0) + 1.0).powf(p1[3]) - 1.0).max(0.0).powf(p1[2]) + p1[0],
                                        ((source[2].max(0.0) + 1.0).powf(p1[3]) - 1.0).max(0.0).powf(p1[2]) + p1[0],
                                    ];
                                    for ch in &mut c {
                                        *ch = (*ch * p1[1] + 0.5).max(0.0);
                                    }
                                    let luma = luma_weight::RED * c[0] + luma_weight::GREEN * c[1] + luma_weight::BLUE * c[2];
                                    [
                                        luma * p0[0] + (c[0] - luma * p0[0]) * p0[3],
                                        luma * p0[1] + (c[1] - luma * p0[1]) * p0[3],
                                        luma * p0[2] + (c[2] - luma * p0[2]) * p0[3],
                                    ]
                                };
                                rgb = if additive {
                                    let a = evaluate_pe(rgb);
                                    let z = evaluate_pe([0.0; 3]);
                                    [(a[0] - z[0]).max(0.0), (a[1] - z[1]).max(0.0), (a[2] - z[2]).max(0.0)]
                                } else {
                                    evaluate_pe(rgb)
                                };
                                if draw.bloom_lift > bloom_lift::MINIMUM_STRENGTH {
                                    let luma = luma_weight::RED * rgb[0] + luma_weight::GREEN * rgb[1] + luma_weight::BLUE * rgb[2];
                                    if luma > bloom_lift::LUMA_THRESHOLD {
                                        let boost = (luma - bloom_lift::LUMA_THRESHOLD) * draw.bloom_lift;
                                        for ch in &mut rgb {
                                            *ch += boost;
                                        }
                                    }
                                }
                            }
                            if (flags & gpui::svo_flags::OPAQUE_ALPHA_ONE) != 0 {
                                out_a = 1.0;
                            }
                            let sr = rgb[0].clamp(0.0, 1.0) * 255.0;
                            let sg = rgb[1].clamp(0.0, 1.0) * 255.0;
                            let sb = rgb[2].clamp(0.0, 1.0) * 255.0;
                            let alpha = out_a.clamp(0.0, 1.0);
                            if alpha > MINIMUM_VISIBLE_ALPHA {
                                if depth_write {
                                    depth_buffer[z_index] = rz;
                                }
                                let o = z_index * 4;
                                if multiply {
                                    let mr = 1.0 - alpha + (sr / 255.0) * alpha;
                                    let blended_green = 1.0 - alpha + (sg / 255.0) * alpha;
                                    let mb = 1.0 - alpha + (sb / 255.0) * alpha;
                                    buffer[o] = (f32::from(buffer[o]) * mr).clamp(0.0, 255.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) * blended_green).clamp(0.0, 255.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) * mb).clamp(0.0, 255.0) as u8;
                                } else if additive {
                                    buffer[o] = (f32::from(buffer[o]) + sr * alpha).min(255.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) + sg * alpha).min(255.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) + sb * alpha).min(255.0) as u8;
                                } else if subtract {
                                    buffer[o] = (f32::from(buffer[o]) - sr * alpha).max(0.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) - sg * alpha).max(0.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) - sb * alpha).max(0.0) as u8;
                                } else {
                                    let inverse = 1.0 - alpha;
                                    buffer[o] = (f32::from(buffer[o]) * inverse + sr * alpha).clamp(0.0, 255.0) as u8;
                                    buffer[o + 1] = (f32::from(buffer[o + 1]) * inverse + sg * alpha).clamp(0.0, 255.0) as u8;
                                    buffer[o + 2] = (f32::from(buffer[o + 2]) * inverse + sb * alpha).clamp(0.0, 255.0) as u8;
                                }
                            }
                        }
                    } else if hit_row {
                        break;
                    }
                    l0 += dl0_dx;
                    l1 += dl1_dx;
                }
                row_l0 += dl0_dy;
                row_l1 += dl1_dy;
            }
        }
    }
}

/// Glow around bright areas in [`apply_bloom_rgba`].
mod bloom {
    pub const MINIMUM_STRENGTH: f32 = 1e-3;
    /// Images narrower or lower than this many pixels are left alone.
    pub const MINIMUM_IMAGE_SIZE: u32 = 8;
    /// Image pixels per pixel of the glow buffer, on each axis.
    pub const DOWNSAMPLE: usize = 4;
    /// Offset of the image pixel that is read for a glow pixel.
    pub const SAMPLE_CENTER: usize = 2;
    /// Brightness from which a pixel glows.
    pub const LUMA_THRESHOLD: f32 = 0.72;
    /// Brightness from [`LUMA_THRESHOLD`] up to white.
    pub const LUMA_RANGE: f32 = 0.28;
    /// Blur weights, applied once along each axis.
    pub const KERNEL: [f32; 5] = [0.12_f32, 0.22, 0.32, 0.22, 0.12];
    pub const KERNEL_RADIUS: isize = 2;
    /// Glow pixels whose channels add up to this or less are skipped.
    pub const MINIMUM_SUM: f32 = 1e-4;
}

pub fn apply_bloom_rgba(rgba: &mut [u8], width: u32, height: u32, strength: f32) {
    if strength <= bloom::MINIMUM_STRENGTH || width < bloom::MINIMUM_IMAGE_SIZE || height < bloom::MINIMUM_IMAGE_SIZE {
        return;
    }
    let w = width as usize;
    let h = height as usize;
    let bw = (w / bloom::DOWNSAMPLE).max(1);
    let bh = (h / bloom::DOWNSAMPLE).max(1);
    let mut high = vec![[0.0_f32; 3]; bw * bh];
    for by in 0..bh {
        let sy = (by * bloom::DOWNSAMPLE + bloom::SAMPLE_CENTER).min(h - 1);
        for bx in 0..bw {
            let sx = (bx * bloom::DOWNSAMPLE + bloom::SAMPLE_CENTER).min(w - 1);
            let o = (sy * w + sx) * 4;
            let r = f32::from(rgba[o]) / 255.0;
            let g = f32::from(rgba[o + 1]) / 255.0;
            let b = f32::from(rgba[o + 2]) / 255.0;
            let luma = luma_weight::RED * r + luma_weight::GREEN * g + luma_weight::BLUE * b;
            if luma > bloom::LUMA_THRESHOLD {
                let k = (luma - bloom::LUMA_THRESHOLD) / bloom::LUMA_RANGE;
                high[by * bw + bx] = [r * k, g * k, b * k];
            }
        }
    }
    let weights = bloom::KERNEL;
    let mut temporary = vec![[0.0_f32; 3]; bw * bh];
    for by in 0..bh {
        for bx in 0..bw {
            let mut accumulated = [0.0_f32; 3];
            for (k, &wt) in weights.iter().enumerate() {
                let nx = (bx as isize + k as isize - bloom::KERNEL_RADIUS).clamp(0, (bw - 1) as isize) as usize;
                let p = high[by * bw + nx];
                accumulated[0] += p[0] * wt;
                accumulated[1] += p[1] * wt;
                accumulated[2] += p[2] * wt;
            }
            temporary[by * bw + bx] = accumulated;
        }
    }
    for by in 0..bh {
        for bx in 0..bw {
            let mut accumulated = [0.0_f32; 3];
            for (k, &wt) in weights.iter().enumerate() {
                let ny = (by as isize + k as isize - bloom::KERNEL_RADIUS).clamp(0, (bh - 1) as isize) as usize;
                let p = temporary[ny * bw + bx];
                accumulated[0] += p[0] * wt;
                accumulated[1] += p[1] * wt;
                accumulated[2] += p[2] * wt;
            }
            high[by * bw + bx] = accumulated;
        }
    }
    let scale = strength * 255.0;
    for y in 0..h {
        let by = (y / bloom::DOWNSAMPLE).min(bh - 1);
        for x in 0..w {
            let bx = (x / bloom::DOWNSAMPLE).min(bw - 1);
            let b = high[by * bw + bx];
            if b[0] + b[1] + b[2] > bloom::MINIMUM_SUM {
                let o = (y * w + x) * 4;
                rgba[o] = (f32::from(rgba[o]) + b[0] * scale).clamp(0.0, 255.0).round() as u8;
                rgba[o + 1] = (f32::from(rgba[o + 1]) + b[1] * scale).clamp(0.0, 255.0).round() as u8;
                rgba[o + 2] = (f32::from(rgba[o + 2]) + b[2] * scale).clamp(0.0, 255.0).round() as u8;
            }
        }
    }
}

/// The bitmap font of [`draw_text_slots_rgba`], in font pixels unless noted.
mod text_glyph {
    pub const WIDTH: i32 = 5;
    pub const HEIGHT: i32 = 7;
    /// Distance from one glyph to the next.
    pub const ADVANCE: i32 = 6;
    /// Bit of a glyph row that holds the leftmost pixel.
    pub const LEFTMOST_COLUMN_BIT: i32 = 4;
    /// Slot height in image pixels that enlarges the font by one step.
    pub const SLOT_HEIGHT_PER_SCALE: f32 = 10.0;
    pub const MAXIMUM_SCALE: i32 = 5;
    /// Lower limit of the slot width in image pixels.
    pub const MINIMUM_SLOT_WIDTH: f32 = 8.0;
    /// Shadow distance to the right and down in image pixels.
    pub const SHADOW_OFFSET: i32 = 1;
    /// The image under the shadow is darkened by this divisor.
    pub const SHADOW_DIVISOR: u8 = 3;
}

pub fn draw_text_slots_rgba(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    slots: &[crate::text_slot::SurfRideTextSlot],
) {
    let w = width as i32;
    let h = height as i32;
    for slot in slots {
        if slot.text.is_empty() || slot.rendered_by_rfo {
            continue;
        }
        let scale = ((slot.rectangle[3] / text_glyph::SLOT_HEIGHT_PER_SCALE).round() as i32).clamp(1, text_glyph::MAXIMUM_SCALE);
        let cw = text_glyph::ADVANCE * scale;
        let ch = text_glyph::HEIGHT * scale;
        let chars: Vec<char> = slot.text.chars().collect();
        let text_width = (chars.len() as i32 * cw).min(slot.rectangle[2].max(text_glyph::MINIMUM_SLOT_WIDTH) as i32);
        let start_x = match slot.align {
            crate::text_slot::TextSlotAlign::Left => slot.rectangle[0] as i32,
            crate::text_slot::TextSlotAlign::Center => (slot.rectangle[0] + (slot.rectangle[2] - text_width as f32) * 0.5) as i32,
            crate::text_slot::TextSlotAlign::Right => (slot.rectangle[0] + slot.rectangle[2] - text_width as f32) as i32,
        };
        let start_y = match slot.valign {
            crate::text_slot::TextSlotVAlign::Top => slot.rectangle[1] as i32,
            crate::text_slot::TextSlotVAlign::Middle => (slot.rectangle[1] + (slot.rectangle[3] - ch as f32) * 0.5) as i32,
            crate::text_slot::TextSlotVAlign::Bottom => (slot.rectangle[1] + (slot.rectangle[3] - ch as f32).max(0.0)) as i32,
        };
        let color = [
            (slot.color[0] * 255.0).clamp(0.0, 255.0) as u8,
            (slot.color[1] * 255.0).clamp(0.0, 255.0) as u8,
            (slot.color[2] * 255.0).clamp(0.0, 255.0) as u8,
            (slot.color[3] * 255.0).clamp(0.0, 255.0) as u8,
        ];
        let max_x = (slot.rectangle[0] + slot.rectangle[2]) as i32;
        for (index, ch_value) in chars.into_iter().enumerate() {
            let gx = start_x + index as i32 * cw;
            if gx + text_glyph::WIDTH * scale > max_x {
                break;
            }
            let bits = glyph_5x7(ch_value);
            for (row, &row_bits) in bits.iter().enumerate() {
                for bit in 0..text_glyph::WIDTH {
                    if (row_bits >> (text_glyph::LEFTMOST_COLUMN_BIT - bit)) & 1 == 0 {
                        continue;
                    }
                    for delta_y in 0..scale {
                        for delta_x in 0..scale {
                            let sx = gx + bit * scale + delta_x + text_glyph::SHADOW_OFFSET;
                            let sy = start_y + row as i32 * scale + delta_y + text_glyph::SHADOW_OFFSET;
                            if sx >= 0 && sx < w && sy >= 0 && sy < h {
                                let o = (sy as usize * width as usize + sx as usize) * 4;
                                rgba[o] /= text_glyph::SHADOW_DIVISOR;
                                rgba[o + 1] /= text_glyph::SHADOW_DIVISOR;
                                rgba[o + 2] /= text_glyph::SHADOW_DIVISOR;
                            }
                            let px = gx + bit * scale + delta_x;
                            let py = start_y + row as i32 * scale + delta_y;
                            if px >= 0 && px < w && py >= 0 && py < h {
                                let o = (py as usize * width as usize + px as usize) * 4;
                                let a = f32::from(color[3]) / 255.0;
                                let inverse = 1.0 - a;
                                rgba[o] = (f32::from(rgba[o]) * inverse + f32::from(color[0]) * a).round() as u8;
                                rgba[o + 1] = (f32::from(rgba[o + 1]) * inverse + f32::from(color[1]) * a).round() as u8;
                                rgba[o + 2] = (f32::from(rgba[o + 2]) * inverse + f32::from(color[2]) * a).round() as u8;
                            }
                        }
                    }
                }
            }
        }
    }
}

const fn glyph_5x7(c: char) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x0E, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x01, 0x0E],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x04, 0x04, 0x08],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        '?' => [0x0E, 0x11, 0x01, 0x06, 0x04, 0x00, 0x04],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        ' ' => [0x00; 7],
        _ => [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_line_and_hline_vertices_are_resolution_independent() {
        let texture = GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(1, 1, vec![255; 4])));

        let mut small = Framebuffer::new(640, 360);
        small.begin_frame();
        small.draw_field_line_aa(-256.0, 4.0, -3840.0, 100.0, &texture);
        small.draw_3d_hline_aa(512.0, -1000.0, [0.5, 0.5, 0.8, 0.6], [1.0; 4]);
        let small_mesh = small.finish_frame();

        let mut large = Framebuffer::new(1920, 1080);
        large.begin_frame();
        large.draw_field_line_aa(-256.0, 4.0, -3840.0, 100.0, &texture);
        large.draw_3d_hline_aa(512.0, -1000.0, [0.5, 0.5, 0.8, 0.6], [1.0; 4]);
        let large_mesh = large.finish_frame();

        assert_eq!(small_mesh.vertices.len(), 12);
        assert_eq!(small_mesh.vertices.len(), large_mesh.vertices.len());
        for (a, b) in small_mesh.vertices.iter().zip(&large_mesh.vertices) {
            for i in 0..4 {
                assert!((a.pos[i] - b.pos[i]).abs() < 1e-5, "pos[{i}] mismatch: {} vs {}", a.pos[i], b.pos[i]);
                assert!((a.aa[i] - b.aa[i]).abs() < 1e-5, "aa[{i}] mismatch: {} vs {}", a.aa[i], b.aa[i]);
                assert!((a.extra[i] - b.extra[i]).abs() < 1e-5, "extra[{i}] mismatch: {} vs {}", a.extra[i], b.extra[i]);
            }
        }
        // Normalized AA endpoints lie in [0, 1.5] rather than raw framebuffer pixel coordinates.
        let fl_v = small_mesh.vertices[0];
        assert!(fl_v.aa[0] > 0.0 && fl_v.aa[0] < 1.0, "y_far should be normalized: {}", fl_v.aa[0]);
        assert!(fl_v.aa[2] > 0.0 && fl_v.aa[2] < 1.0, "x_fl should be normalized: {}", fl_v.aa[2]);
        let hl_v = small_mesh.vertices[6];
        assert!(hl_v.aa[0] > 0.0 && hl_v.aa[0] < 1.0, "sy should be normalized: {}", hl_v.aa[0]);
    }

    #[test]
    fn world_z_slab_clips_straddling_triangles_and_rejects_outside_ones() {
        let z_clip = Some((-6961.0_f32, 241.0_f32));
        let mut framebuffer = Framebuffer::new(1920, 1080);
        framebuffer.begin_frame();
        framebuffer.set_chunithm_playfield_mode(true);
        let (eye, _) = framebuffer.active_camera_eye_target();

        // 1. Straddling near bound (stage000001 yellowring: Z = -6480..+1040) must clip and emit.
        let yellowring_quad = [
            Vertex::with_color([-512.0, 0.0, -6480.0], [0.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, -6480.0], [1.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, 1040.0], [1.0, 1.0], [1.0; 4]),
            Vertex::with_color([-512.0, 0.0, 1040.0], [0.0, 1.0], [1.0; 4]),
        ];
        framebuffer.draw_indexed_mesh_3d_with_options(
            &yellowring_quad,
            &[0, 1, 2, 0, 2, 3],
            None,
            (WrapMode::Clamp, WrapMode::Clamp),
            BlendMode::Alpha,
            DepthMode::None,
            false,
            false,
            eye,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
        let mesh1 = framebuffer.finish_frame();
        assert!(mesh1.vertices.len() >= 6, "straddling deck must clip rather than drop, got {}", mesh1.vertices.len());

        // 2. Straddling both near & far bounds (e.g. Z = -8608..+1040) must clip both ends.
        framebuffer.begin_frame();
        framebuffer.set_chunithm_playfield_mode(true);
        let both_quad = [
            Vertex::with_color([-512.0, 0.0, -8608.0], [0.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, -8608.0], [1.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, 1040.0], [1.0, 1.0], [1.0; 4]),
            Vertex::with_color([-512.0, 0.0, 1040.0], [0.0, 1.0], [1.0; 4]),
        ];
        framebuffer.draw_indexed_mesh_3d_with_options(
            &both_quad,
            &[0, 1, 2, 0, 2, 3],
            None,
            (WrapMode::Clamp, WrapMode::Clamp),
            BlendMode::Alpha,
            DepthMode::None,
            false,
            false,
            eye,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
        let mesh2 = framebuffer.finish_frame();
        assert!(mesh2.vertices.len() >= 6, "double-straddling deck must clip, got {}", mesh2.vertices.len());

        // 3. Inactive stacked planes fully outside [-6961, +241] must emit zero vertices.
        framebuffer.begin_frame();
        framebuffer.set_chunithm_playfield_mode(true);
        let outside_quads = [
            Vertex::with_color([-512.0, 0.0, -14960.0], [0.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, -14960.0], [1.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, -7760.0], [1.0, 1.0], [1.0; 4]),
            Vertex::with_color([-512.0, 0.0, -7760.0], [0.0, 1.0], [1.0; 4]),
            Vertex::with_color([-512.0, 0.0, 1040.0], [0.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, 1040.0], [1.0, 0.0], [1.0; 4]),
            Vertex::with_color([512.0, 0.0, 8240.0], [1.0, 1.0], [1.0; 4]),
            Vertex::with_color([-512.0, 0.0, 8240.0], [0.0, 1.0], [1.0; 4]),
        ];
        framebuffer.draw_indexed_mesh_3d_with_options(
            &outside_quads,
            &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
            None,
            (WrapMode::Clamp, WrapMode::Clamp),
            BlendMode::Alpha,
            DepthMode::None,
            false,
            false,
            eye,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
        let mesh3 = framebuffer.finish_frame();
        assert_eq!(mesh3.vertices.len(), 0, "fully outside planes must be culled");
    }

    #[test]
    fn dual_texture_multiply_additive_preserves_backdrop_where_mask_is_black() {
        // Reproduces `ntt_airlad*.svo` `add_`: TEX0 is bright purple (`effEx`), TEX1 (`add`) is
        // white on the left half and black on the right half, blended additively over a gray backdrop.
        let texture0 = Arc::new(MeshTexture::new(
            2,
            1,
            Box::new(|| vec![MeshMip { width: 2, height: 1, rgba: vec![200, 100, 255, 255, 200, 100, 255, 255] }]),
        ));
        let texture1 = Arc::new(MeshTexture::new(
            2,
            1,
            Box::new(|| vec![MeshMip { width: 2, height: 1, rgba: vec![255, 255, 255, 255, 0, 0, 0, 255] }]),
        ));
        let mut framebuffer = Framebuffer::new(16, 16);
        framebuffer.begin_frame();
        // Gray backdrop (100, 100, 100).
        framebuffer.fill_2d_rectangle(0, 0, 16, 16, [100, 100, 100, 255], BlendMode::Alpha);
        // Full-screen dual-textured additive quad in clip space via MeshData.
        let mut mesh = (*framebuffer.finish_frame()).clone();
        let first = mesh.vertices.len() as u32;
        let q = [
            MeshVertex { pos: [-1.0, 1.0, 0.0, 1.0], uv: [0.0, 0.0, 0.0, 0.0], color: [1.0; 4], aa: [0.0; 4], extra: [0.0, 0.0, 0.0, 0.0] },
            MeshVertex { pos: [1.0, 1.0, 0.0, 1.0], uv: [1.0, 0.0, 0.0, 0.0], color: [1.0; 4], aa: [0.0; 4], extra: [0.0, 0.0, 1.0, 0.0] },
            MeshVertex { pos: [1.0, -1.0, 0.0, 1.0], uv: [1.0, 1.0, 0.0, 0.0], color: [1.0; 4], aa: [0.0; 4], extra: [0.0, 0.0, 1.0, 1.0] },
            MeshVertex { pos: [-1.0, -1.0, 0.0, 1.0], uv: [0.0, 1.0, 0.0, 0.0], color: [1.0; 4], aa: [0.0; 4], extra: [0.0, 0.0, 0.0, 1.0] },
        ];
        mesh.vertices.extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
        mesh.draws.push(MeshDraw {
            first,
            count: 6,
            texture: Some(texture0),
            texture1: Some(texture1),
            blend: MeshBlend::Additive,
            shade: MeshShade::TexturedDualMultiply,
            cover: false,
            wrap: [MeshWrap::Clamp; 2],
            wrap1: [MeshWrap::Clamp; 2],
            max_lod: 0,
            max_lod1: 0,
        });
        let mut rgba = vec![0u8; 16 * 16 * 4];
        let mut depth_buffer = vec![0.0_f32; 16 * 16];
        let mut cache = Vec::new();
        rasterize_mesh_rgba(&mesh, 16, 16, &mut rgba, &mut depth_buffer, &mut cache);
        // Far left pixel (u1 ≈ 0 -> white mask): additive glow added onto 100 -> bright purple.
        let left = (8 * 16 + 1) * 4;
        assert!(rgba[left] > 240 && rgba[left + 2] > 240, "unmasked side must glow additively, got {:?}", &rgba[left..left + 4]);
        // Far right pixel (u1 ≈ 1 -> black mask): additive 0 leaves backdrop 100 intact (never darkened!).
        let right = (8 * 16 + 14) * 4;
        assert!(
            rgba[right].abs_diff(100) <= 2 && rgba[right + 1].abs_diff(100) <= 2 && rgba[right + 2].abs_diff(100) <= 2,
            "black mask side must preserve backdrop (100,100,100), got {:?}",
            &rgba[right..right + 4]
        );
    }
}
