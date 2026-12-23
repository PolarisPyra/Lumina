//! Retained triangle meshes drawn by the GPU renderer (margrete patch, see `vendor/README.md`).
//!
//! A [`MeshData`] is a list of clip-space vertices plus draw ranges. Each draw picks a shading mode, a
//! blend mode, and optionally a [`MeshTexture`] whose pixels are produced lazily by a loader closure the
//! first time the renderer needs them. Paint one with [`crate::Window::paint_mesh`]; the clip space
//! `(-1, -1)..(1, 1)` maps onto the bounds passed there.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// One mesh vertex. Field meaning depends on the draw's [`MeshShade`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshVertex {
    /// Clip-space position `(x, y, z, w)`.
    pub pos: [f32; 4],
    /// Texture coordinates in `xy`; `zw` unused.
    pub uv: [f32; 4],
    /// Straight (non-premultiplied) RGBA color or tint.
    pub color: [f32; 4],
    /// Shade-specific flat data (field line / hline parameters).
    pub aa: [f32; 4],
    /// Shade-specific flat data (field line / hline parameters).
    pub extra: [f32; 4],
}

/// How fragments are combined with the target. Destination alpha is always preserved.
/// How fragments are combined with the target. Destination alpha is always preserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshBlend {
    /// Straight-alpha blending without depth testing.
    Alpha,
    /// Additive blending (`src * src.a + dst`) without depth testing.
    Additive,
    /// Multiplicative blending (`dst * src`) without depth testing.
    Multiply,
    /// Subtractive blending (`dst - src * src.a`) without depth testing.
    Subtract,
    /// Straight-alpha blending with 3D depth test and depth write.
    AlphaDepthWrite,
    /// Straight-alpha blending with 3D depth test only.
    AlphaDepthTest,
    /// Additive blending with 3D depth test only.
    AdditiveDepthTest,
    /// Multiplicative blending with 3D depth test only.
    MultiplyDepthTest,
    /// Subtractive blending with 3D depth test only.
    SubtractDepthTest,
}

impl MeshBlend {
    /// Returns whether this blend mode uses additive blending.
    pub const fn is_additive(self) -> bool {
        matches!(self, Self::Additive | Self::AdditiveDepthTest)
    }

    /// Returns whether this blend mode uses multiplicative blending.
    pub const fn is_multiply(self) -> bool {
        matches!(self, Self::Multiply | Self::MultiplyDepthTest)
    }

    /// Returns whether this blend mode uses subtractive blending.
    pub const fn is_subtract(self) -> bool {
        matches!(self, Self::Subtract | Self::SubtractDepthTest)
    }

    /// Returns whether this blend mode enables 3D depth testing.
    pub const fn uses_depth(self) -> bool {
        matches!(
            self,
            Self::AlphaDepthWrite
                | Self::AlphaDepthTest
                | Self::AdditiveDepthTest
                | Self::MultiplyDepthTest
                | Self::SubtractDepthTest
        )
    }

    /// Returns whether this blend mode writes to the 3D depth buffer.
    pub const fn writes_depth(self) -> bool {
        matches!(self, Self::AlphaDepthWrite)
    }
}

/// Fragment shading mode of a draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshShade {
    /// Vertex color.
    Solid,
    /// `min(texel * clamp(color, 0..2.5 rgb, 0..2 a), 1)`, nearest texel within one mip level.
    /// When `extra[0] > 0.5`, `uv` is clamped to the inclusive base-level texel rectangle in `aa`
    /// (`min_x, min_y, max_x, max_y`).
    Textured,
    /// Like [`MeshShade::Textured`] with bilinear filtering within the mip level.
    TexturedLinear,
    /// Single-pass dual-texture multiply: `min(tex0(uv) * tex1(extra.zw) * clamp(color, 0..2.5 rgb, 0..2 a), 1)`,
    /// bilinear within each mip level (matches Stevia `tsLayerBlendFunction = 2`).
    TexturedDualMultiply,
    /// Single-pass dual-texture luma mask: `rgb = tex0.rgb * color.rgb`,
    /// `a = tex0.a * dot(tex1.rgb, (0.299, 0.587, 0.114)) * color.a` (SurfRide crop mask).
    TexturedDualLumaMask,
    /// Single-pass dual-texture tinted luma mask: `rgb = tex0.rgb * tex1.rgb * color.rgb`,
    /// `a = tex0.a * dot(tex1.rgb, (0.299, 0.587, 0.114)) * color.a` (SurfRide blend mode 3 crop mask).
    TexturedDualTintLumaMask,
    /// Anti-aliased trapezoid field line (vertical strip textured by its `v` coordinate).
    /// `aa = (y_far, dy, far_left_x, far_right_x)`, `extra = (near_left_x, near_right_x, iw_far, iw_near)`
    /// in normalized `[0, 1]` bounds coordinates; `uv.xy` holds a device-pixel quad expansion.
    FieldLine,
    /// Anti-aliased horizontal line with a center-weighted color ramp.
    /// `color` = edge color, `extra` = middle color, `aa = (center_y, left_x, right_x, 0)` in normalized `[0, 1]` bounds; `uv.xy` expands the quad in device pixels.
    HLine,
}

/// Texture addressing per axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshWrap {
    /// Clamp to edge.
    Clamp,
    /// Repeat.
    Repeat,
    /// Mirrored repeat.
    Mirror,
}

/// A run of triangles sharing state.
#[derive(Clone, Debug)]
pub struct MeshDraw {
    /// First vertex index.
    pub first: u32,
    /// Vertex count (multiple of 3).
    pub count: u32,
    /// Texture, if the shade samples one.
    pub texture: Option<Arc<MeshTexture>>,
    /// Optional second texture for [`MeshShade::TexturedDualMultiply`].
    pub texture1: Option<Arc<MeshTexture>>,
    /// Blend mode.
    pub blend: MeshBlend,
    /// Shading mode.
    pub shade: MeshShade,
    /// When set, writes opaque black wherever the shaded alpha is visible and discards elsewhere.
    pub cover: bool,
    /// Wrap mode for `u` and `v`.
    pub wrap: [MeshWrap; 2],
    /// Wrap mode for `texture1` `u` and `v`.
    pub wrap1: [MeshWrap; 2],
    /// Highest mip level the shader may select.
    pub max_lod: u32,
    /// Highest mip level the shader may select for `texture1`.
    pub max_lod1: u32,
}

impl MeshDraw {
    /// Whether `next` can be appended to this draw (same state, contiguous vertices).
    pub fn merges_with(&self, next: &MeshDraw) -> bool {
        self.first + self.count == next.first
            && self.blend == next.blend
            && self.shade == next.shade
            && self.cover == next.cover
            && self.wrap == next.wrap
            && self.wrap1 == next.wrap1
            && self.max_lod == next.max_lod
            && self.max_lod1 == next.max_lod1
            && match (&self.texture, &next.texture) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
            && match (&self.texture1, &next.texture1) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
    }
}

/// Interleaved draw command inside a [`MeshData`] preserving exact painter's order between
/// dynamic clip-space triangle runs (`draws`) and GPU-resident TeaGFX `.svo` draws (`svo_draws`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshCommand {
    /// Index into [`MeshData::draws`].
    Tri(u32),
    /// Index into [`MeshData::svo_draws`].
    Svo(u32),
}

/// Static GPU vertex for a TeaGFX `.svo` 3D mesh (92 bytes, uploaded once to VRAM).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SvoVertexGpu {
    /// Model-space position `(x, y, z)`.
    pub pos: [f32; 3],
    /// Model-space normal `(x, y, z)`.
    pub normal: [f32; 3],
    /// Model-space tangent `(x, y, z)` and handedness `w` (`0` when absent).
    pub tangent: [f32; 4],
    /// Primary UV coordinates `(u, v)`.
    pub uv0: [f32; 2],
    /// Secondary UV coordinates `(u, v)`.
    pub uv1: [f32; 2],
    /// Straight RGBA vertex color.
    pub color: [f32; 4],
    /// 4-bone linear-blend skinning weights.
    pub blend_weights: [f32; 4],
    /// 4-bone palette indices (`u8` matching Stevia `kVIS_BLENDWEIGHT`/`kVIS_BLENDINDICES`).
    pub blend_indices: [u8; 4],
}

/// Immutable static `.svo` submesh uploaded once into GPU vertex & index buffers and cached by `id`.
#[derive(Debug)]
pub struct SvoMesh {
    id: u64,
    /// Static model-space vertices.
    pub vertices: Vec<SvoVertexGpu>,
    /// Triangle list indices (`indices.len() % 3 == 0`).
    pub indices: Vec<u32>,
    /// Whether vertices carry skeletal blend weights/indices.
    pub is_skinned: bool,
}

impl SvoMesh {
    /// Creates an immutable GPU-cacheable `.svo` mesh with a unique cache id.
    pub fn new(vertices: Vec<SvoVertexGpu>, indices: Vec<u32>, is_skinned: bool) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            vertices,
            indices,
            is_skinned,
        }
    }

    /// Unique id used as the renderer VRAM cache key.
    pub fn id(&self) -> u64 {
        self.id
    }
}

/// Camera matrices for GPU `.svo` rendering (128 bytes, row-major).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SvoCameraGpu {
    /// Row-major `proj * view` matrix.
    pub view_proj: [[f32; 4]; 4],
    /// Row-major top 3 rows of `view` matrix (`mtxView` for TeaGFX sphere envmap).
    pub view_rows: [[f32; 4]; 3],
    /// World-space camera eye position in `xyz`, `0.0` in `w`.
    pub eye_pos: [f32; 4],
}

/// TeaGFX scene lighting & fog state for GPU `.svo` rendering (384 bytes, 16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SvoLightsGpu {
    /// Ambient RGB in `xyz`.
    pub ambient: [f32; 4],
    /// Hemisphere up direction in `xyz`, enabled (> 0.5) in `w`.
    pub hemi_dir: [f32; 4],
    /// Hemisphere sky RGB in `xyz`.
    pub hemi_sky: [f32; 4],
    /// Hemisphere ground RGB in `xyz`.
    pub hemi_ground: [f32; 4],
    /// Up to 3 directional lights: unit vector toward light in `xyz`.
    pub parallel_dir: [[f32; 4]; 3],
    /// Up to 3 directional lights: color RGB in `xyz`.
    pub parallel_color: [[f32; 4]; 3],
    /// Up to 3 point lights: world position in `xyz`, `end_radius` in `w`.
    pub point_pos_end: [[f32; 4]; 3],
    /// Up to 3 point lights: color RGB in `xyz`, `1.0 / (end - start)` in `w`.
    pub point_color_invspan: [[f32; 4]; 3],
    /// Rim light color RGB in `xyz`, bias in `w`.
    pub rim_color_bias: [f32; 4],
    /// Rim light power in `x`, enabled (> 0.5) in `y`.
    pub rim_power_enable: [f32; 4],
    /// Fog color RGB in `xyz`.
    pub fog_color: [f32; 4],
    /// Fog range: `[end, inv_span, min_density, max_density]`.
    pub fog_range: [f32; 4],
    /// Height fog: `[top, inv_span, min_density, max_density]`.
    pub fog_height: [f32; 4],
    /// `[parallel_count, point_count, fog_mode, hemi_mask]`.
    pub counts: [u32; 4],
    /// `[parallel_mask0, parallel_mask1, parallel_mask2, rim_mask]`.
    pub parallel_masks: [u32; 4],
    /// `[point_mask0, point_mask1, point_mask2, fog_mask]`.
    pub point_masks: [u32; 4],
}

/// One 3x4 row-major skinning bone matrix (48 bytes), matching TeaGFX `float3x4 vertexBlend[64]`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SvoBoneGpu {
    /// Row-major 3x4 affine matrix (`world_bone * inv_bind`).
    pub rows: [[f32; 4]; 3],
}

/// One texture slot on an [`SvoDraw`].
#[derive(Clone, Debug)]
pub struct SvoTexSlot {
    /// Texture handle (`None` binds 1x1 white).
    pub texture: Option<Arc<MeshTexture>>,
    /// U and V wrap modes.
    pub wrap: [MeshWrap; 2],
    /// Highest mip level to sample.
    pub max_lod: u32,
}

impl Default for SvoTexSlot {
    fn default() -> Self {
        Self {
            texture: None,
            wrap: [MeshWrap::Repeat, MeshWrap::Repeat],
            max_lod: 4,
        }
    }
}

/// Hardware face culling mode for an [`SvoDraw`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SvoCullMode {
    /// Draw both front and back faces.
    #[default]
    None,
    /// Cull back faces (CCW front).
    Back,
    /// Cull front faces (used when a world matrix mirrors handedness with `det < 0`).
    Front,
}

/// Bitflags for [`SvoDraw::flags`].
pub mod svo_flags {
    /// Multiply diffuse by vertex color RGB (otherwise vertex color RGB is white).
    pub const USE_VERTEX_COLOR: u32 = 1 << 0;
    /// Apply 4-bone GPU skinning using `bone_offset..bone_offset + bone_count`.
    pub const IS_SKINNED: u32 = 1 << 1;
    /// Vertex alpha is still used even when `USE_VERTEX_COLOR` is off (translucent vertex alpha).
    pub const USE_VERTEX_ALPHA: u32 = 1 << 2;
    /// Base texture slot is bound.
    pub const HAS_TEX_BASE: u32 = 1 << 3;
    /// Secondary multi-texture slot (`textureMultiTex0`) is bound.
    pub const HAS_TEX_MULTI0: u32 = 1 << 4;
    /// Normal map texture slot is bound.
    pub const HAS_TEX_NORMAL: u32 = 1 << 5;
    /// Normal map is DXT5nm (`wy` encoded, `z = sqrt(1 - x^2 - y^2)`).
    pub const NORMAL_DXT5NM: u32 = 1 << 6;
    /// Specular map texture slot is bound.
    pub const HAS_TEX_SPECULAR: u32 = 1 << 7;
    /// Sphere environment map texture slot is bound.
    pub const HAS_TEX_ENV: u32 = 1 << 8;
    /// Incandescence/emissive map texture slot is bound.
    pub const HAS_TEX_INCAND: u32 = 1 << 9;
    /// Evaluate TeaGFX Fresnel term (`pow(1 - N·V, p) * scale + bias`).
    pub const USE_FRESNEL: u32 = 1 << 10;
    /// Force final output alpha to 1.0 (Direct3D opaque pass with `ALPHABLENDENABLE = FALSE`).
    pub const OPAQUE_ALPHA_ONE: u32 = 1 << 11;
    /// Apply stage post-grade (tint / contrast / brightness / saturation / bloom lift).
    pub const HAS_POST_GRADE: u32 = 1 << 12;
    /// Apply TeaGFX `seaEdgeAlpha` grazing-angle fade.
    pub const USE_EDGE_ALPHA: u32 = 1 << 13;
    /// Apply TeaGFX rim lighting (`seaRimLightRate > 0`).
    pub const USE_RIM_LIGHT: u32 = 1 << 14;
    /// Bit shift for 2-bit TeaGFX `seaSpecularMapType` (`0=default, 1=gloss, 2=envMask, 3=colorMask`).
    pub const SPEC_MAP_TYPE_SHIFT: u32 = 15;
    /// Bitmask for 2-bit TeaGFX `seaSpecularMapType`.
    pub const SPEC_MAP_TYPE_MASK: u32 = 3 << 15;
}

/// One GPU-resident TeaGFX `.svo` draw command.
#[derive(Clone, Debug)]
pub struct SvoDraw {
    /// Static VRAM-cached vertex & index buffers.
    pub mesh: Arc<SvoMesh>,
    /// Index into [`MeshData::svo_cameras`].
    pub camera_idx: u32,
    /// Index into [`MeshData::svo_lights`].
    pub lights_idx: u32,
    /// Start index into [`MeshData::svo_bones`].
    pub bone_offset: u32,
    /// Number of bones in this draw's palette (`0` if unskinned).
    pub bone_count: u32,
    /// Row-major 4x4 world matrix.
    pub model: [[f32; 4]; 4],
    /// UV0 transform `[scale_u, scale_v, offset_u, offset_v]`.
    pub uv0_xform: [f32; 4],
    /// UV1 transform `[scale_u, scale_v, offset_u, offset_v]`.
    pub uv1_xform: [f32; 4],
    /// Material diffuse * node color RGBA.
    pub diffuse_color: [f32; 4],
    /// Material specular RGB in `xyz`, shininess in `w`.
    pub specular_shininess: [f32; 4],
    /// Material emissive/incandescence RGB in `xyz`, `seaRimLightRate` in `w`.
    pub emissive_rim: [f32; 4],
    /// Material ambient RGB in `xyz`, `tsNormalMapScale` in `w`.
    pub mat_ambient_normal: [f32; 4],
    /// Fresnel `[scale, bias, power, env_strength]`.
    pub fresnel: [f32; 4],
    /// `[alpha_ref_or_neg1, z_clip, z_clip_enabled, fog_enabled]`.
    pub alpha_clip_fog: [f32; 4],
    /// Post-grade `DefaultPEColor2.cg` `shaderParam0`: `[tint_r, tint_g, tint_b, saturation]`.
    pub post_grade_tint: [f32; 4],
    /// Post-grade `DefaultPEColor2.cg` `shaderParam1`: `[brightness - 0.5, contrast, gamma, power]`.
    pub post_grade_adj: [f32; 4],
    /// Edge-alpha & clip: `[scale, bias, z_clip_max, edge_alpha_power]`.
    pub edge_alpha_sb: [f32; 4],
    /// Stage bloom highlight lift (`0.0` when disabled).
    pub bloom_lift: f32,
    /// Blend & depth mode.
    pub blend: MeshBlend,
    /// Face culling mode.
    pub cull: SvoCullMode,
    /// Feature bitflags (see [`svo_flags`]).
    pub flags: u32,
    /// TeaGFX lighting model (`0=Constant, 1=Lambert, 2=Phong, 3=HalfLambert, 4=TwoSided`).
    pub lighting_model: u32,
    /// TeaGFX `tsLayerBlendFunction` (`0=ADD, 1=SUB, 2=MUL`).
    pub layer_blend_fn: u8,
    /// TeaGFX `tsLayerBlendFactorSrc` (`0..5`).
    pub layer_blend_src: u8,
    /// TeaGFX `tsLayerBlendFactorDst` (`0..5`).
    pub layer_blend_dst: u8,
    /// AcroArts light group id.
    pub light_group: u8,
    /// Node light bitmask (`1 << light_group`, or `0` = all lights).
    pub light_mask: u32,
    /// Base color texture (`textureBase`).
    pub tex_base: SvoTexSlot,
    /// Secondary multi-texture (`textureMultiTex0`).
    pub tex_multi0: SvoTexSlot,
    /// Normal map texture (`textureNormal`).
    pub tex_normal: SvoTexSlot,
    /// Specular map texture (`textureSpecular`).
    pub tex_specular: SvoTexSlot,
    /// Sphere environment map texture (`textureEnvSphere`).
    pub tex_env: SvoTexSlot,
    /// Incandescence map texture (`textureIncandescence`).
    pub tex_incand: SvoTexSlot,
}

/// Vertices plus draw ranges painted together.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    /// All dynamic clip-space vertices.
    pub vertices: Vec<MeshVertex>,
    /// Clip-space draws in painter's order.
    pub draws: Vec<MeshDraw>,
    /// GPU-resident `.svo` 3D draws.
    pub svo_draws: Vec<SvoDraw>,
    /// Camera blocks referenced by [`Self::svo_draws`].
    pub svo_cameras: Vec<SvoCameraGpu>,
    /// Lighting blocks referenced by [`Self::svo_draws`].
    pub svo_lights: Vec<SvoLightsGpu>,
    /// Flattened 3x4 skinning bone palettes referenced by [`Self::svo_draws`].
    pub svo_bones: Vec<SvoBoneGpu>,
    /// Exact interleaved order of [`Self::draws`] and [`Self::svo_draws`].
    /// When empty, all [`Self::draws`] are executed in slice order (backwards-compatible default).
    pub commands: Vec<MeshCommand>,
    /// When `true`, the renderer caches this mesh's GPU vertex buffer keyed by `Arc` identity
    /// for zero-upload reuse across frames. Leave `false` for per-frame dynamic meshes.
    pub cacheable: bool,
}

impl MeshData {
    /// Returns `true` when this layer contains at least one triangle draw or `.svo` draw.
    pub fn has_draws(&self) -> bool {
        !self.draws.is_empty() || !self.svo_draws.is_empty()
    }

    /// Clears all recorded vertices, draws, and SVO buffers while retaining heap capacity.
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.draws.clear();
        self.svo_draws.clear();
        self.svo_cameras.clear();
        self.svo_lights.clear();
        self.svo_bones.clear();
        self.commands.clear();
        self.cacheable = false;
    }
}

/// One RGBA8 level of a [`MeshTexture`].
#[derive(Clone, Debug)]
pub struct MeshMip {
    /// Width in texels.
    pub width: u32,
    /// Height in texels.
    pub height: u32,
    /// Tightly packed straight RGBA8.
    pub rgba: Vec<u8>,
}

/// Loader producing every mip level (level 0 first) when the renderer uploads the texture.
pub type MeshTextureLoader = Box<dyn Fn() -> Vec<MeshMip> + Send + Sync>;

/// A texture uploaded on first use and cached by [`MeshTexture::id`] until meshes stop being drawn.
pub struct MeshTexture {
    id: u64,
    /// Base width in texels.
    pub width: u32,
    /// Base height in texels.
    pub height: u32,
    loader: MeshTextureLoader,
}

impl MeshTexture {
    /// Creates a texture whose levels come from `loader`. Level sizes must halve (min 1) from `width`/`height`.
    pub fn new(width: u32, height: u32, loader: MeshTextureLoader) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self { id: NEXT.fetch_add(1, Ordering::Relaxed), width, height, loader }
    }

    /// Unique id used as the renderer cache key.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Runs the loader.
    pub fn load(&self) -> Vec<MeshMip> {
        (self.loader)()
    }
}

impl std::fmt::Debug for MeshTexture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MeshTexture").field("id", &self.id).field("width", &self.width).field("height", &self.height).finish()
    }
}
