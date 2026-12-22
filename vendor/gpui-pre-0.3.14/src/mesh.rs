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

/// Vertices plus draw ranges painted together.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    /// All vertices.
    pub vertices: Vec<MeshVertex>,
    /// Draws in painter's order.
    pub draws: Vec<MeshDraw>,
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
