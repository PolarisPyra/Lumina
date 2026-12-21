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
use std::sync::Arc;

use gpui::{MeshBlend, MeshData, MeshDraw, MeshMip, MeshShade, MeshTexture, MeshVertex, MeshWrap, ShapedLine};

use crate::dds::{Texture, WrapMode};

/// Reusable 3D ribbon segment for Air-Crush trace miter computation.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TraceSeg {
    pub p0: [f32; 3],
    pub p1: [f32; 3],
    pub perp: [f32; 3],
    pub off0: [f32; 3],
    pub off1: [f32; 3],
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
    pub dir_to_light: [f32; 3],
    pub color: [f32; 3],
    pub mask: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct StageLightPoint {
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub start_radius: f32,
    pub end_radius: f32,
    pub mask: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct StageLightHemisphere {
    pub up_dir: [f32; 3],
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
            shininess: 24.0,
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
            ambient: [0.55, 0.55, 0.55],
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
    pub fn eval_fog_factor(fog: StageLightFog, world_pos: [f32; 3], eye_pos: [f32; 3]) -> f32 {
        let dx = world_pos[0] - eye_pos[0];
        let dy = world_pos[1] - eye_pos[1];
        let dz = world_pos[2] - eye_pos[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt();
        let span = fog.end - fog.start;
        if span.abs() < 1e-3 {
            return fog.min_alpha.clamp(0.0, 1.0);
        }
        let t = ((dist - fog.start) / span).clamp(0.0, 1.0);
        let curve = if fog.mode == 2 { t * t } else { t };
        (fog.min_alpha + (fog.max_alpha - fog.min_alpha) * curve).clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn shade_vertex(
        &self,
        world_pos: [f32; 3],
        world_normal: [f32; 3],
        eye_pos: [f32; 3],
        base_color: [f32; 4],
        mat: &StageMaterial,
        light_group: u32,
    ) -> [f32; 4] {
        let a = (base_color[3] * mat.diffuse[3]).clamp(0.0, 2.0);
        if mat.model == StageLightingModel::Constant {
            return [
                (base_color[0] * mat.diffuse[0] + mat.emissive[0]).clamp(0.0, 2.5),
                (base_color[1] * mat.diffuse[1] + mat.emissive[1]).clamp(0.0, 2.5),
                (base_color[2] * mat.diffuse[2] + mat.emissive[2]).clamp(0.0, 2.5),
                a,
            ];
        }
        let n = normalize(world_normal);
        let v = normalize([eye_pos[0] - world_pos[0], eye_pos[1] - world_pos[1], eye_pos[2] - world_pos[2]]);
        let mut r = 0.0_f32;
        let mut g = 0.0_f32;
        let mut b = 0.0_f32;
        if !mat.additive {
            if self.ambient_lights.is_empty() {
                r = self.ambient[0];
                g = self.ambient[1];
                b = self.ambient[2];
            } else {
                for &(c, mask) in &self.ambient_lights {
                    if (mask & light_group) != 0 {
                        r += c[0];
                        g += c[1];
                        b += c[2];
                    }
                }
            }
            for hemi in &self.hemisphere {
                if (hemi.mask & light_group) == 0 {
                    continue;
                }
                let t = (dot(n, hemi.up_dir) * 0.5 + 0.5).clamp(0.0, 1.0);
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
            let ndotl = dot(n, light.dir_to_light).max(0.0);
            r += light.color[0] * ndotl;
            g += light.color[1] * ndotl;
            b += light.color[2] * ndotl;
            if mat.model == StageLightingModel::Phong && ndotl > 0.0 {
                let h = normalize([
                    light.dir_to_light[0] + v[0],
                    light.dir_to_light[1] + v[1],
                    light.dir_to_light[2] + v[2],
                ]);
                let spec = dot(n, h).max(0.0).powf(mat.shininess.max(2.0));
                sr += light.color[0] * spec * mat.specular[0];
                sg += light.color[1] * spec * mat.specular[1];
                sb += light.color[2] * spec * mat.specular[2];
            }
        }
        for light in &self.point {
            if (light.mask & light_group) == 0 {
                continue;
            }
            let lx = light.pos[0] - world_pos[0];
            let ly = light.pos[1] - world_pos[1];
            let lz = light.pos[2] - world_pos[2];
            let dist = (lx * lx + ly * ly + lz * lz).sqrt();
            if dist >= light.end_radius {
                continue;
            }
            let atten = if dist <= light.start_radius {
                1.0
            } else {
                (1.0 - (dist - light.start_radius) / (light.end_radius - light.start_radius).max(1e-3)).clamp(0.0, 1.0)
            };
            let inv_d = dist.max(1e-5).recip();
            let ldir = [lx * inv_d, ly * inv_d, lz * inv_d];
            let ndotl = dot(n, ldir).max(0.0) * atten;
            r += light.color[0] * ndotl;
            g += light.color[1] * ndotl;
            b += light.color[2] * ndotl;
            if mat.model == StageLightingModel::Phong && ndotl > 0.0 {
                let h = normalize([ldir[0] + v[0], ldir[1] + v[1], ldir[2] + v[2]]);
                let spec = dot(n, h).max(0.0).powf(mat.shininess.max(2.0)) * atten;
                sr += light.color[0] * spec * mat.specular[0];
                sg += light.color[1] * spec * mat.specular[1];
                sb += light.color[2] * spec * mat.specular[2];
            }
        }
        if !self.rim.is_empty() {
            let ndotv = dot(n, v).abs().clamp(0.0, 1.0);
            for rim in &self.rim {
                if (rim.mask & light_group) == 0 {
                    continue;
                }
                let factor = (1.0 - ndotv).powf(rim.power.max(0.5)) * rim.intensity;
                sr += rim.color[0] * factor;
                sg += rim.color[1] * factor;
                sb += rim.color[2] * factor;
            }
        }
        [
            (base_color[0] * (mat.diffuse[0] * r + mat.ambient[0] + mat.emissive[0]).clamp(0.0, 1.0) + sr).clamp(0.0, 2.5),
            (base_color[1] * (mat.diffuse[1] * g + mat.ambient[1] + mat.emissive[1]).clamp(0.0, 1.0) + sg).clamp(0.0, 2.5),
            (base_color[2] * (mat.diffuse[2] * b + mat.ambient[2] + mat.emissive[2]).clamp(0.0, 1.0) + sb).clamp(0.0, 2.5),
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
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

impl Vertex {
    #[inline]
    #[must_use]
    pub const fn new(pos: [f32; 3], uv: [f32; 2]) -> Self {
        Self { pos, uv, color: [1.0, 1.0, 1.0, 1.0] }
    }

    #[inline]
    #[must_use]
    pub const fn with_color(pos: [f32; 3], uv: [f32; 2], color: [f32; 4]) -> Self {
        Self { pos, uv, color }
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
    pub(crate) fn lane_profile(&self) -> Option<Self> {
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
        let mips = if max_mips == 0 { 0 } else { crate::dds::mip_chain_len(width, height, max_mips) };
        let loader = move || {
            let tex = Texture::from_dds_mips(bytes, max_mips);
            if tex.width == width && tex.height == height {
                tex.into_mesh_mips()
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

    pub fn predecode(&self) {
        if let Some(f) = &self.predecode {
            f();
        }
    }

    #[must_use]
    pub fn from_owned_dds(bytes: Arc<[u8]>, max_mips: usize) -> Self {
        let (width, height) = Texture::dds_dimensions(&bytes).unwrap_or((1, 1));
        let mips = if max_mips == 0 { 0 } else { crate::dds::mip_chain_len(width, height, max_mips) };
        let decode_mips = move |raw: &[u8]| {
            let tex = Texture::from_dds_mips(raw, max_mips);
            if tex.width == width && tex.height == height {
                tex.into_mesh_mips()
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
    pub fn from_texture(tex: Arc<Texture>) -> Self {
        let (width, height, mips) = (tex.width, tex.height, tex.mips.len() as u32);
        let loader = move || Texture::clone(&tex).into_mesh_mips();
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
struct ClipVert {
    clip: [f32; 4],
    uv: [f32; 2],
    fog: f32,
    color: [f32; 4],
    aa: [f32; 4],
}

impl ClipVert {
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
            extra: [0.0; 4],
        }
    }
}

/// Appends `seg` to `dst`.
fn append_mesh(dst: &mut MeshData, seg: &MeshData) {
    let offset = dst.vertices.len() as u32;
    dst.vertices.extend_from_slice(&seg.vertices);
    for d in &seg.draws {
        let mut d = d.clone();
        d.first += offset;
        push_draw(dst, d);
    }
}

fn push_draw(dst: &mut MeshData, d: MeshDraw) {
    if let Some(last) = dst.draws.last_mut()
        && last.merges_with(&d)
    {
        last.count += d.count;
    } else {
        dst.draws.push(d);
    }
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
    /// Whether the active playfield camera is CHUNITHM's `nf_gamecamera` (`* 16.0`) rather than UMIGURI's 45° camera.
    chunithm_camera: bool,
    /// Mesh of the frame being recorded (or of the segment being captured).
    mesh: MeshData,
    /// Ordered mesh layers emitted for the current frame (retained static layers + dynamic chunks).
    layers: Vec<Arc<MeshData>>,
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
    srd_hud_mesh: Arc<MeshData>,
    srd_hud_slots: Vec<crate::surfride::SurfRideTextSlot>,
    srd_hud_key: u64,
    /// Vertex and draw counts of the last finished frame, to presize the next one.
    last_len: (usize, usize),
    /// Reusable scratch buffer for sorted ground note caps `(layer, width, sub_order, lane, w_f, pg, sprite_id)`.
    pub(crate) caps_scratch: Vec<(u8, i32, u8, f64, f64, f64, u8)>,
    /// Reusable scratch buffer for visible note indices in the current frame (zero per-frame allocation).
    pub(crate) visible_scratch: Vec<usize>,
    /// Reusable scratch buffer for back-to-front sorting of 3D elevated notes (zero per-frame allocation).
    pub(crate) sort_scratch: Vec<(f64, usize)>,
    /// Reusable scratch buffers for Air-Crush trace ribbon miter computation.
    pub(crate) trace_segs_scratch: Vec<TraceSeg>,
    pub(crate) trace_bevels_scratch: Vec<([f32; 3], [f32; 3], [f32; 3])>,
    clip_scratch: Vec<ClipVert>,
    /// Optional decoded custom song jacket image (falls back to `dummy_jacket` when `None`).
    pub(crate) custom_jacket: Option<GpuTexture>,
    /// Content/mtime fingerprint for `custom_jacket` (`0` when `None`).
    pub(crate) jacket_key: u64,
    /// Displayed track number in the play-mode HUD (`1..=99`, default `1`).
    pub(crate) track_number: u8,
}

impl Framebuffer {
    /// Creates a new recorder for a `(width, height)` view.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let mut fb = Self {
            width: w,
            height: h,
            view_height: h,
            mvp: [[0.0; 4]; 4],
            chunithm_camera: false,
            mesh: MeshData::default(),
            layers: Vec::with_capacity(8),
            outer: None,
            sky: Arc::new(MeshData::default()),
            field: Arc::new(MeshData::default()),
            static_base_key: 0,
            hud_static: MeshData::default(),
            hud_static_key: 0,
            hud_dynamic: MeshData::default(),
            hud_cache_key: 0,
            hud_height: 0,
            srd_hud_mesh: Arc::new(MeshData::default()),
            srd_hud_slots: Vec::new(),
            srd_hud_key: 0,
            last_len: (0, 0),
            caps_scratch: Vec::with_capacity(128),
            visible_scratch: Vec::with_capacity(128),
            sort_scratch: Vec::with_capacity(64),
            trace_segs_scratch: Vec::with_capacity(32),
            trace_bevels_scratch: Vec::with_capacity(16),
            clip_scratch: Vec::with_capacity(256),
            custom_jacket: None,
            jacket_key: 0,
            track_number: 1,
        };
        fb.update_camera();
        fb
    }

    /// Sets or clears the custom decoded song jacket texture (with `key` for HUD cache invalidation).
    pub fn set_jacket(&mut self, jacket: Option<Arc<Texture>>, key: u64) {
        let effective_key = if jacket.is_some() { key.max(1) } else { 0 };
        if self.jacket_key != effective_key {
            self.custom_jacket = jacket.map(GpuTexture::from_texture);
            self.jacket_key = effective_key;
            self.hud_static_key = 0;
            self.hud_cache_key = 0;
            self.srd_hud_key = 0;
        }
    }

    /// Sets the track number displayed in the top-right HUD card (`1..=99`).
    pub fn set_track_number(&mut self, track_number: u8) {
        let clamped = track_number.clamp(1, 99);
        if self.track_number != clamped {
            self.track_number = clamped;
            self.hud_static_key = 0;
            self.hud_cache_key = 0;
            self.srd_hud_key = 0;
        }
    }

    /// Starts recording a new frame.
    pub fn begin_frame(&mut self) {
        let (v, d) = self.last_len;
        self.mesh = MeshData { vertices: Vec::with_capacity(v), draws: Vec::with_capacity(d) };
        self.layers.clear();
        self.outer = None;
        self.height = self.view_height;
    }

    fn flush_dynamic_layer(&mut self) {
        if !self.mesh.draws.is_empty() {
            let chunk = std::mem::take(&mut self.mesh);
            self.layers.push(Arc::new(chunk));
        }
    }

    /// Finishes the frame and returns its ordered mesh layers, preserving `Arc` identity on
    /// cached static layers (`sky`, `field`, `srd_hud_mesh`) for zero-copy GPU vertex reuse.
    pub fn finish_layers(&mut self) -> Vec<Arc<MeshData>> {
        self.flush_dynamic_layer();
        let dyn_v: usize = self
            .layers
            .iter()
            .filter(|m| !Arc::ptr_eq(m, &self.sky) && !Arc::ptr_eq(m, &self.field) && !Arc::ptr_eq(m, &self.srd_hud_mesh))
            .map(|m| m.vertices.len())
            .sum();
        let dyn_d: usize = self
            .layers
            .iter()
            .filter(|m| !Arc::ptr_eq(m, &self.sky) && !Arc::ptr_eq(m, &self.field) && !Arc::ptr_eq(m, &self.srd_hud_mesh))
            .map(|m| m.draws.len())
            .sum();
        self.last_len = (dyn_v, dyn_d);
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
        let mut merged = MeshData {
            vertices: Vec::with_capacity(total_v),
            draws: Vec::with_capacity(total_d),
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
            self.srd_hud_key = 0;
            self.update_camera();
        }
    }

    /// Records `paint` into a separate mesh (with `height` limited to `height`) and returns it.
    fn record_segment(&mut self, height: u32, paint: impl FnOnce(&mut Self)) -> MeshData {
        let outer = std::mem::take(&mut self.mesh);
        let orig_h = self.height;
        self.height = height;
        paint(self);
        self.height = orig_h;
        std::mem::replace(&mut self.mesh, outer)
    }

    /// Records (or reuses cached) full-viewport HUD sprites and alpha-composites them over the frame.
    pub(crate) fn render_and_composite_hud<Fs, Fd>(
        &mut self,
        static_key: u64,
        full_key: u64,
        paint_static: Fs,
        paint_dynamic: Fd,
    ) where
        Fs: FnOnce(&mut Self),
        Fd: FnOnce(&mut Self),
    {
        let hud_h = self.height;
        let static_rebuilt = self.hud_static_key != static_key || self.hud_height != hud_h;
        if static_rebuilt {
            self.hud_static = self.record_segment(hud_h, paint_static);
            self.hud_static_key = static_key;
        }
        if static_rebuilt || self.hud_cache_key != full_key {
            self.hud_dynamic = self.record_segment(hud_h, paint_dynamic);
            self.hud_cache_key = full_key;
        }
        self.hud_height = hud_h;
        append_mesh(&mut self.mesh, &self.hud_static);
        append_mesh(&mut self.mesh, &self.hud_dynamic);
    }

    pub(crate) fn render_and_composite_surfride_hud(
        &mut self,
        key: u64,
        paint: impl FnOnce(&mut Self) -> Vec<crate::surfride::SurfRideTextSlot>,
    ) -> Vec<crate::surfride::SurfRideTextSlot> {
        let hud_h = self.height;
        if self.srd_hud_key != key || self.hud_height != hud_h {
            let mut slots = Vec::new();
            let recorded = self.record_segment(hud_h, |fb| {
                slots = paint(fb);
            });
            self.srd_hud_mesh = Arc::new(recorded);
            self.srd_hud_slots = slots;
            self.srd_hud_key = key;
            self.hud_height = hud_h;
        }
        if !self.srd_hud_mesh.draws.is_empty() {
            self.flush_dynamic_layer();
            self.layers.push(Arc::clone(&self.srd_hud_mesh));
        }
        self.srd_hud_slots.clone()
    }

    /// Returns `true` if the static sky + field cache already matches `key`.
    #[inline]
    pub(crate) fn has_static_base(&self, key: u64) -> bool {
        key != 0 && self.static_base_key == key
    }

    /// Moves everything recorded so far this frame (the sky) into the static sky cache.
    pub(crate) fn capture_static_sky(&mut self) {
        self.sky = Arc::new(std::mem::take(&mut self.mesh));
    }

    /// Starts recording the static field layer.
    pub(crate) fn clear_transparent(&mut self) {
        self.outer = Some(std::mem::take(&mut self.mesh));
    }

    /// Ends the static field layer started by [`Self::clear_transparent`] and caches it under `key`.
    pub(crate) fn capture_static_field(&mut self, key: u64) {
        let outer = self.outer.take().unwrap_or_default();
        self.field = Arc::new(std::mem::replace(&mut self.mesh, outer));
        self.static_base_key = key;
    }

    /// Emits the cached static sky layer without copying vertices.
    #[inline]
    pub(crate) fn blit_static_sky(&mut self) {
        if !self.sky.draws.is_empty() {
            self.flush_dynamic_layer();
            self.layers.push(Arc::clone(&self.sky));
        }
    }

    /// Emits the cached static field layer without copying vertices.
    #[inline]
    pub(crate) fn blit_static_field(&mut self) {
        if !self.field.draws.is_empty() {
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

    /// Returns `(eye, target)` for the currently active playfield camera (for 3D VFX billboards/lighting).
    #[must_use]
    pub const fn active_camera_eye_target(&self) -> ([f32; 3], [f32; 3]) {
        if self.chunithm_camera {
            ([0.0, 912.0, 1744.0], [0.0, 48.0, -1304.0])
        } else {
            ([0.0, 850.0, 850.0], [0.0, -290.0, -1536.0])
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
                [0.0, 912.0, 1744.0],
                [0.0, 48.0, -1304.0],
                [0.0, 1.0, 0.0],
                27.5,
                16.0,
                24_000.0,
            );
            return;
        }

        let aspect = self.width as f32 / self.view_height.max(1) as f32;
        let f = 1.0 / (45.0_f32.to_radians() * 0.5).tan();
        let near = 0.1_f32;
        let far = 5120.0_f32;

        let proj = [
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];

        // lookAt((0, 850, 850), (0, -290, -1536), (0, 1, 0))
        let eye = [0.0_f32, 850.0, 850.0];
        let target = [0.0_f32, -290.0, -1536.0];
        let fwd = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
        let right = normalize(cross(fwd, [0.0, 1.0, 0.0]));
        let up = cross(right, fwd);

        let view = [
            [right[0], right[1], right[2], -dot(right, eye)],
            [up[0], up[1], up[2], -dot(up, eye)],
            [-fwd[0], -fwd[1], -fwd[2], dot(fwd, eye)],
            [0.0, 0.0, 0.0, 1.0],
        ];

        // Model translate(0, 0, -6) (`Fi()` line 181195)
        let model = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, -6.0],
            [0.0, 0.0, 0.0, 1.0],
        ];

        self.mvp = mat4_mul(proj, mat4_mul(view, model));
    }

    /// Overrides the 3D view-projection matrix for an AcroArts 3D stage camera (`SglBasicCamera2`).
    /// Call [`Self::restore_playfield_camera`] when returning to playfield/note rendering.
    pub fn set_custom_camera(
        &mut self,
        eye: [f32; 3],
        target: [f32; 3],
        up: [f32; 3],
        fov_deg: f32,
        near: f32,
        far: f32,
    ) {
        let aspect = self.width as f32 / self.view_height.max(1) as f32;
        let fov = fov_deg.clamp(5.0, 140.0);
        let f = 1.0 / (fov.to_radians() * 0.5).tan();
        let near = near.max(0.1);
        let far = far.max(near + 10.0);
        let proj = [
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];
        let fwd = normalize([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
        let mut right = cross(fwd, up);
        if dot(right, right) < 1e-8 {
            right = [1.0, 0.0, 0.0];
        } else {
            right = normalize(right);
        }
        let cam_up = cross(right, fwd);
        let view = [
            [right[0], right[1], right[2], -dot(right, eye)],
            [cam_up[0], cam_up[1], cam_up[2], -dot(cam_up, eye)],
            [-fwd[0], -fwd[1], -fwd[2], dot(fwd, eye)],
            [0.0, 0.0, 0.0, 1.0],
        ];
        self.mvp = mat4_mul(proj, view);
    }

    /// Restores the default UMIGURI playfield 3D camera.
    pub fn restore_playfield_camera(&mut self) {
        self.update_camera();
    }

    /// Switches between the main playfield camera (`false`) and UMIGURI's 75° background tile camera (`true`).
    pub(crate) fn set_bg_camera(&mut self, enabled: bool) {
        if enabled {
            self.set_custom_camera([0.0, 200.0, 700.0], [0.0, 0.0, 470.0], [0.0, 1.0, 0.0], 75.0, 0.1, 5120.0);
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
    fn state(tex: Option<&GpuTexture>, blend: MeshBlend, shade: MeshShade, wrap: [MeshWrap; 2], max_lod: u32) -> MeshDraw {
        MeshDraw {
            first: 0,
            count: 0,
            texture: tex.map(|t| Arc::clone(&t.mesh)),
            blend,
            shade,
            cover: false,
            wrap,
            max_lod,
        }
    }

    /// Appends triangles (`verts.len()` a multiple of 3) with state `d`.
    fn push(&mut self, verts: &[MeshVertex], mut d: MeshDraw) {
        if verts.is_empty() {
            return;
        }
        d.first = self.mesh.vertices.len() as u32;
        d.count = verts.len() as u32;
        self.mesh.vertices.extend_from_slice(verts);
        push_draw(&mut self.mesh, d);
    }

    /// Appends a 2D quad `[tl, tr, br, bl]` as two triangles.
    fn push_quad(&mut self, q: &[MeshVertex; 4], d: MeshDraw) {
        self.push(&[q[0], q[1], q[2], q[0], q[2], q[3]], d);
    }

    /// Clips `rect` (pixels) to the current target rows `0..height` and columns `0..width`.
    fn clip_rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Option<(f32, f32, f32, f32)> {
        let x0 = x0.max(0.0);
        let y0 = y0.max(0.0);
        let x1 = x1.min(self.width as f32);
        let y1 = y1.min(self.height as f32);
        (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
    }

    /// A 2D quad over `(x0, y0)..(x1, y1)` with per-corner colors `[tl, tr, br, bl]`.
    fn quad_2d(&self, x0: f32, y0: f32, x1: f32, y1: f32, colors: [[f32; 4]; 4]) -> [MeshVertex; 4] {
        let v = |x: f32, y: f32, c: [f32; 4]| MeshVertex { pos: self.px_clip(x, y), color: c, ..MeshVertex::default() };
        [v(x0, y0, colors[0]), v(x1, y0, colors[1]), v(x1, y1, colors[2]), v(x0, y1, colors[3])]
    }

    fn solid_2d(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, colors: [[f32; 4]; 4], blend: BlendMode) {
        let q = self.quad_2d(x0, y0, x1, y1, colors);
        self.push_quad(&q, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Fills the view with a bilinear 4-corner diagonal gradient (`_default_umiguri_new` sky).
    pub fn clear_corner_gradient(&mut self, tl: [u8; 3], tr: [u8; 3], bl: [u8; 3], br: [u8; 3]) {
        // Pixel `(x, y)` takes `tx = x / (w - 1)`, `ty = y / (h - 1)`; a grid of quads keeps the
        // bilinear blend close to exact (each triangle interpolates linearly).
        const CELLS: usize = 8;
        let w = self.width as f32;
        let h = self.height as f32;
        let inv_w = 1.0 / (w - 1.0).max(1.0);
        let inv_h = 1.0 / (h - 1.0).max(1.0);
        let color = |x: f32, y: f32| -> [f32; 4] {
            let tx = (x - 0.5) * inv_w;
            let ty = (y - 0.5) * inv_h;
            let mut c = [1.0; 4];
            for (ch, slot) in c.iter_mut().take(3).enumerate() {
                let l = f32::from(tl[ch]) * (1.0 - ty) + f32::from(bl[ch]) * ty;
                let r = f32::from(tr[ch]) * (1.0 - ty) + f32::from(br[ch]) * ty;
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
        if min_y >= max_y || (top_alpha <= 0.002 && bot_alpha <= 0.002) {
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
        let upper = |y: f32| lerp(top_c, mid_c, t_at(y) / mid_y.max(1e-4));
        let lower = |y: f32| lerp(mid_c, bot_c, (t_at(y) - mid_y) / (1.0 - mid_y).max(1e-4));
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
    pub fn fill_2d_rect_sky(&mut self, y0: i32, y1: i32, rgba: [u8; 4]) {
        self.fill_2d_rect(0, y0, self.width as i32, y1, rgba, BlendMode::Alpha);
    }

    /// Draws a 2D translucent rectangle.
    pub fn fill_2d_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rgba: [u8; 4], blend: BlendMode) {
        if rgba[3] == 0 {
            return;
        }
        let Some((x0, y0, x1, y1)) = self.clip_rect(x0 as f32, y0 as f32, x1 as f32, y1 as f32) else { return };
        let c = rgba.map(|v| f32::from(v) / 255.0);
        self.solid_2d(x0, y0, x1, y1, [c; 4], blend);
    }

    /// Blits a 2D texture sub-rectangle `src = (sx, sy, sw, sh)` (in texels) into destination
    /// rectangle `dst = (dx, dy, dw, dh)` (in view pixels), trilinearly filtered and clamped to `src`.
    pub fn blit_2d_sprite(
        &mut self,
        tex: &GpuTexture,
        src: (f32, f32, f32, f32),
        dst: (f32, f32, f32, f32),
        tint: [f32; 4],
        blend: BlendMode,
    ) {
        let (sx, sy, sw, sh) = src;
        let (dx, dy, dw, dh) = dst;
        if sw <= 0.0 || sh <= 0.0 || dw <= 0.5 || dh <= 0.5 || tint[3] <= 0.001 {
            return;
        }
        // Use exact destination bounds so fractional offsets never expand outward and smear
        // opaque border texels above/below tight sprite-sheet glyphs.
        let Some((x0, y0, x1, y1)) = self.clip_rect(dx, dy, dx + dw, dy + dh) else {
            return;
        };
        let tw = tex.width as f32;
        let th = tex.height as f32;
        let u = |x: f32| (sx + (x - dx) * (sw / dw)) / tw;
        let v = |y: f32| (sy + (y - dy) * (sh / dh)) / th;
        let x_min = sx.floor().clamp(0.0, tw - 1.0);
        let x_max = (sx + sw - 1.0).ceil().clamp(x_min, tw - 1.0);
        let y_min = sy.floor().clamp(0.0, th - 1.0);
        let y_max = (sy + sh - 1.0).ceil().clamp(y_min, th - 1.0);
        let color = tint.map(|c| c.clamp(0.0, 1.0));
        let vert = |x: f32, y: f32| MeshVertex {
            pos: self.px_clip(x, y),
            uv: [u(x), v(y), 0.0, 0.0],
            color,
            aa: [x_min, y_min, x_max, y_max],
            extra: [1.0, 0.0, 0.0, 0.0],
        };
        let q = [vert(x0, y0), vert(x1, y0), vert(x1, y1), vert(x0, y1)];
        let full_tex = sw >= tw - 1.0 && sh >= th - 1.0;
        let min_dim = sw.min(sh);
        let safe_crop_lod = if min_dim >= 32.0 { 2 } else { u32::from(min_dim >= 12.0) };
        let max_lod = if full_tex { tex.mips } else { tex.mips.min(safe_crop_lod) };
        self.push_quad(&q, Self::state(Some(tex), blend.mesh(), MeshShade::TexturedLinear, [MeshWrap::Clamp; 2], max_lod));
    }

    /// Draws an arbitrary 2D textured quad `[tl, tr, br, bl]` in pixel coordinates with UV wrapping.
    pub(crate) fn blit_2d_quad(
        &mut self,
        pts: [[f32; 2]; 4],
        uvs: [[f32; 2]; 4],
        tex: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        tint: [f32; 4],
        blend: BlendMode,
    ) {
        if tint[3] <= 0.001 {
            return;
        }
        let color = tint.map(|c| c.clamp(0.0, 1.0));
        let q: [MeshVertex; 4] = std::array::from_fn(|i| MeshVertex {
            pos: self.px_clip(pts[i][0], pts[i][1]),
            uv: [uvs[i][0], uvs[i][1], 0.0, 0.0],
            color,
            ..MeshVertex::default()
        });
        self.push_quad(&q, Self::state(Some(tex), blend.mesh(), MeshShade::TexturedLinear, [mesh_wrap(wrap.0), mesh_wrap(wrap.1)], tex.mips));
    }

    /// Draws an arbitrary 2D textured quad `[tl, tr, br, bl]` in pixel coordinates with per-corner
    /// colors and texel clamping to `src = (sx, sy, sw, sh)` (used by SurfRide `CIMG`/`CSLI`).
    pub fn blit_2d_quad_clamped(
        &mut self,
        pts: [[f32; 2]; 4],
        tex: &GpuTexture,
        src: (f32, f32, f32, f32),
        colors: [[f32; 4]; 4],
        blend: BlendMode,
    ) {
        self.blit_2d_quad_clamped_flipped(pts, tex, src, colors, blend, false, false);
    }

    pub fn blit_2d_quad_clamped_flipped(
        &mut self,
        pts: [[f32; 2]; 4],
        tex: &GpuTexture,
        src: (f32, f32, f32, f32),
        colors: [[f32; 4]; 4],
        blend: BlendMode,
        flip_x: bool,
        flip_y: bool,
    ) {
        let (sx, sy, sw, sh) = src;
        if sw <= 0.0 || sh <= 0.0 || colors.iter().all(|c| c[3] <= 0.001) {
            return;
        }
        let tw = tex.width as f32;
        let th = tex.height as f32;
        let (u0, u1) = if flip_x { ((sx + sw) / tw, sx / tw) } else { (sx / tw, (sx + sw) / tw) };
        let (v0, v1) = if flip_y { ((sy + sh) / th, sy / th) } else { (sy / th, (sy + sh) / th) };
        let uvs = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        let x_min = sx.floor().clamp(0.0, tw - 1.0);
        let x_max = (sx + sw - 1.0).ceil().clamp(x_min, tw - 1.0);
        let y_min = sy.floor().clamp(0.0, th - 1.0);
        let y_max = (sy + sh - 1.0).ceil().clamp(y_min, th - 1.0);
        let q: [MeshVertex; 4] = std::array::from_fn(|i| MeshVertex {
            pos: self.px_clip(pts[i][0], pts[i][1]),
            uv: [uvs[i][0], uvs[i][1], 0.0, 0.0],
            color: colors[i].map(|c| c.clamp(0.0, 1.0)),
            aa: [x_min, y_min, x_max, y_max],
            extra: [1.0, 0.0, 0.0, 0.0],
        });
        let full_tex = sw >= tw - 1.0 && sh >= th - 1.0;
        let min_dim = sw.min(sh);
        let safe_crop_lod = if min_dim >= 32.0 { 2 } else { u32::from(min_dim >= 12.0) };
        let max_lod = if full_tex { tex.mips } else { tex.mips.min(safe_crop_lod) };
        self.push_quad(&q, Self::state(Some(tex), blend.mesh(), MeshShade::TexturedLinear, [MeshWrap::Clamp; 2], max_lod));
    }

    /// Draws an arbitrary 2D solid/vertex-colored quad `[p0, p1, p2, p3]` in pixel coordinates.
    pub(crate) fn draw_2d_solid_quad(&mut self, pts: [[f32; 2]; 4], colors: [[f32; 4]; 4], blend: BlendMode) {
        let q: [MeshVertex; 4] = std::array::from_fn(|i| MeshVertex {
            pos: self.px_clip(pts[i][0], pts[i][1]),
            color: colors[i],
            ..MeshVertex::default()
        });
        self.push_quad(&q, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a 3D textured quad (`[v0, v1, v2, v3]` in winding order `0-1-2`, `0-2-3`).
    pub fn draw_quad_textured(
        &mut self,
        quad: [Vertex; 4],
        tex: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        self.draw_quad_textured_inner(quad, tex, wrap, blend, tint, false);
    }

    /// Draws a 3D textured quad with mip-selected bilinear filtering (static field/wall passes).
    pub fn draw_quad_textured_bilinear(
        &mut self,
        quad: [Vertex; 4],
        tex: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        self.draw_quad_textured_inner(quad, tex, wrap, blend, tint, true);
    }

    /// Draw state of a 3D textured draw, with the rasterizer's mip caps: 4 for bilinear, 2 for
    /// clamped atlases (keeps packed cells from bleeding), 3 for tiled textures.
    fn textured_state(tex: &GpuTexture, wrap: (WrapMode, WrapMode), blend: BlendMode, bilinear: bool) -> MeshDraw {
        let clamp_both = wrap.0 == WrapMode::Clamp && wrap.1 == WrapMode::Clamp;
        let max_lod = if bilinear {
            tex.mips.min(4)
        } else if clamp_both {
            tex.mips.min(2)
        } else {
            tex.mips.min(3)
        };
        // The rasterizer filtered bilinearly only when both axes clamp.
        let shade = if bilinear && clamp_both { MeshShade::TexturedLinear } else { MeshShade::Textured };
        Self::state(Some(tex), blend.mesh(), shade, [mesh_wrap(wrap.0), mesh_wrap(wrap.1)], max_lod)
    }

    fn draw_quad_textured_inner(
        &mut self,
        quad: [Vertex; 4],
        tex: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
        bilinear: bool,
    ) {
        if tint[3] <= 0.001 {
            return;
        }
        let tinted = quad.map(|v| Vertex { color: std::array::from_fn(|i| v.color[i] * tint[i]), ..v });
        let d = Self::textured_state(tex, wrap, blend, bilinear);
        self.quad_3d(tinted, d);
    }

    /// Draws a 3D untextured solid/vertex-colored quad (`[v0, v1, v2, v3]`).
    pub fn draw_quad_solid(&mut self, quad: [Vertex; 4], blend: BlendMode) {
        self.quad_3d(quad, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a single 3D textured triangle with near-plane clipping and perspective-correct UVs.
    pub fn draw_tri_textured(
        &mut self,
        tri: [Vertex; 3],
        tex: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        if tint[3] <= 0.001 {
            return;
        }
        let tinted = tri.map(|v| Vertex { color: std::array::from_fn(|i| v.color[i] * tint[i]), ..v });
        let d = Self::textured_state(tex, wrap, blend, false);
        self.tri_3d(tinted, d);
    }

    /// Draws a single 3D untextured triangle with near-plane clipping and vertex color interpolation.
    pub fn draw_tri_solid(&mut self, tri: [Vertex; 3], blend: BlendMode) {
        self.tri_3d(tri, Self::state(None, blend.mesh(), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a 3D textured triangle with explicit depth-buffer mode and bilinear filtering.
    pub fn draw_tri_textured_depth(
        &mut self,
        tri: [Vertex; 3],
        tex: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
    ) {
        let max_lod = if bilinear { tex.mips.min(4) } else { tex.mips.min(3) };
        let shade = if bilinear { MeshShade::TexturedLinear } else { MeshShade::Textured };
        let d = Self::state(
            Some(tex),
            blend.mesh_with_depth(depth),
            shade,
            [mesh_wrap(wrap.0), mesh_wrap(wrap.1)],
            max_lod,
        );
        self.tri_3d(tri, d);
    }

    /// Draws a 3D untextured triangle with explicit depth-buffer mode.
    pub fn draw_tri_solid_depth(&mut self, tri: [Vertex; 3], blend: BlendMode, depth: DepthMode) {
        self.tri_3d(tri, Self::state(None, blend.mesh_with_depth(depth), MeshShade::Solid, [MeshWrap::Clamp; 2], 0));
    }

    #[expect(clippy::too_many_arguments, reason = "batched 3D mesh submission")]
    pub fn draw_indexed_mesh_3d(
        &mut self,
        verts: &[Vertex],
        indices: &[u32],
        tex: Option<&GpuTexture>,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
        cull_back: bool,
        eye_pos: [f32; 3],
        z_clip: Option<(f32, f32)>,
    ) {
        self.draw_indexed_mesh_3d_ex(
            verts,
            indices,
            tex,
            wrap,
            blend,
            depth,
            bilinear,
            cull_back,
            eye_pos,
            z_clip,
            None,
            [0.0; 3],
            0.0,
        );
    }

    #[expect(clippy::too_many_arguments, reason = "batched 3D mesh submission with fog and alpha test")]
    pub fn draw_indexed_mesh_3d_ex(
        &mut self,
        verts: &[Vertex],
        indices: &[u32],
        tex: Option<&GpuTexture>,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
        cull_back: bool,
        eye_pos: [f32; 3],
        z_clip: Option<(f32, f32)>,
        fog_factors: Option<&[f32]>,
        fog_color: [f32; 3],
        alpha_cutoff: f32,
    ) {
        if verts.is_empty() || indices.len() < 3 {
            return;
        }
        let aa = [fog_color[0], fog_color[1], fog_color[2], alpha_cutoff];
        let mut clip_buf = std::mem::take(&mut self.clip_scratch);
        clip_buf.clear();
        clip_buf.reserve(verts.len());
        for (i, &v) in verts.iter().enumerate() {
            let mut cv = self.to_clip(v);
            cv.fog = fog_factors.and_then(|fs| fs.get(i).copied()).unwrap_or(0.0);
            cv.aa = aa;
            clip_buf.push(cv);
        }

        let d = match tex {
            Some(tex) => {
                let max_lod = if bilinear { tex.mips.min(4) } else { tex.mips.min(3) };
                let shade = if bilinear { MeshShade::TexturedLinear } else { MeshShade::Textured };
                Self::state(
                    Some(tex),
                    blend.mesh_with_depth(depth),
                    shade,
                    [mesh_wrap(wrap.0), mesh_wrap(wrap.1)],
                    max_lod,
                )
            }
            None => Self::state(None, blend.mesh_with_depth(depth), MeshShade::Solid, [MeshWrap::Clamp; 2], 0),
        };

        let start_vert = self.mesh.vertices.len();
        self.mesh.vertices.reserve(indices.len());
        let vlen = verts.len();
        for tri in indices.as_chunks::<3>().0 {
            let i0 = tri[0] as usize;
            let i1 = tri[1] as usize;
            let i2 = tri[2] as usize;
            if i0 >= vlen || i1 >= vlen || i2 >= vlen {
                continue;
            }
            let a = &verts[i0];
            let b = &verts[i1];
            let c = &verts[i2];
            if let Some((z_min, z_max)) = z_clip
                && (a.pos[2] < z_min
                    || a.pos[2] > z_max
                    || b.pos[2] < z_min
                    || b.pos[2] > z_max
                    || c.pos[2] < z_min
                    || c.pos[2] > z_max)
            {
                continue;
            }
            if cull_back {
                let e1 = [b.pos[0] - a.pos[0], b.pos[1] - a.pos[1], b.pos[2] - a.pos[2]];
                let e2 = [c.pos[0] - a.pos[0], c.pos[1] - a.pos[1], c.pos[2] - a.pos[2]];
                let n = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                let to_eye = [eye_pos[0] - a.pos[0], eye_pos[1] - a.pos[1], eye_pos[2] - a.pos[2]];
                if dot(n, to_eye) < 0.0 {
                    continue;
                }
            }
            let c0 = clip_buf[i0];
            let c1 = clip_buf[i1];
            let c2 = clip_buf[i2];
            if (c0.clip[0] < -c0.clip[3] && c1.clip[0] < -c1.clip[3] && c2.clip[0] < -c2.clip[3])
                || (c0.clip[0] > c0.clip[3] && c1.clip[0] > c1.clip[3] && c2.clip[0] > c2.clip[3])
                || (c0.clip[1] < -c0.clip[3] && c1.clip[1] < -c1.clip[3] && c2.clip[1] < -c2.clip[3])
                || (c0.clip[1] > c0.clip[3] && c1.clip[1] > c1.clip[3] && c2.clip[1] > c2.clip[3])
                || (c0.clip[2] < 0.0 && c1.clip[2] < 0.0 && c2.clip[2] < 0.0)
                || (c0.clip[2] > c0.clip[3] && c1.clip[2] > c1.clip[3] && c2.clip[2] > c2.clip[3])
            {
                continue;
            }
            if c0.clip[3] >= 1.0 && c1.clip[3] >= 1.0 && c2.clip[3] >= 1.0 {
                self.mesh.vertices.push(c0.mesh());
                self.mesh.vertices.push(c1.mesh());
                self.mesh.vertices.push(c2.mesh());
            } else {
                let mut clipped = [c0; 6];
                let n = clip_near_plane(&[c0, c1, c2], &mut clipped);
                for i in 1..n.saturating_sub(1) {
                    self.mesh.vertices.push(clipped[0].mesh());
                    self.mesh.vertices.push(clipped[i].mesh());
                    self.mesh.vertices.push(clipped[i + 1].mesh());
                }
            }
        }
        self.clip_scratch = clip_buf;

        let added = self.mesh.vertices.len() - start_vert;
        if added > 0 {
            let mut draw = d;
            draw.first = start_vert as u32;
            draw.count = added as u32;
            push_draw(&mut self.mesh, draw);
        }
    }

    /// Draws a 3D textured quad with explicit depth-buffer mode and bilinear filtering.
    pub fn draw_quad_textured_depth(
        &mut self,
        quad: [Vertex; 4],
        tex: &GpuTexture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        depth: DepthMode,
        bilinear: bool,
    ) {
        let max_lod = if bilinear { tex.mips.min(4) } else { tex.mips.min(3) };
        let shade = if bilinear { MeshShade::TexturedLinear } else { MeshShade::Textured };
        let d = Self::state(
            Some(tex),
            blend.mesh_with_depth(depth),
            shade,
            [mesh_wrap(wrap.0), mesh_wrap(wrap.1)],
            max_lod,
        );
        self.quad_3d(quad, d);
    }

    fn quad_3d(&mut self, quad: [Vertex; 4], d: MeshDraw) {
        let c = quad.map(|v| self.to_clip(v));
        if c.iter().all(|v| v.clip[3] >= 1.0) {
            let v = c.map(ClipVert::mesh);
            self.push(&[v[0], v[1], v[2], v[0], v[2], v[3]], d);
        } else {
            self.clipped_tri([c[0], c[1], c[2]], d.clone());
            self.clipped_tri([c[0], c[2], c[3]], d);
        }
    }

    fn tri_3d(&mut self, tri: [Vertex; 3], d: MeshDraw) {
        let c = tri.map(|v| self.to_clip(v));
        self.clipped_tri(c, d);
    }

    /// Clips against the near plane `w >= 1` and appends the resulting fan.
    fn clipped_tri(&mut self, tri: [ClipVert; 3], d: MeshDraw) {
        let mut clipped = [tri[0]; 6];
        let n = clip_near_plane(&tri, &mut clipped);
        let mut verts = [MeshVertex::default(); 12];
        let mut len = 0;
        for i in 1..n.saturating_sub(1) {
            verts[len] = clipped[0].mesh();
            verts[len + 1] = clipped[i].mesh();
            verts[len + 2] = clipped[i + 1].mesh();
            len += 3;
        }
        self.push(&verts[..len], d);
    }

    /// Draws an analytically anti-aliased perspective field divider line ribbon (`J.Uo`) from
    /// `z_far` (`v = 0.0`) to `z_near` (`v = 1.0`) along `x_world ± hw_world`, preventing sub-pixel
    /// dropout when the projected line width narrows below 1 px near the horizon.
    #[expect(clippy::similar_names, reason = "far/near left/right corner coordinates")]
    pub fn draw_field_line_aa(&mut self, x_world: f32, hw_world: f32, z_far: f32, z_near: f32, tex: &GpuTexture) {
        let c_fl = self.mul_mvp([x_world - hw_world, 0.0, z_far]);
        let c_fr = self.mul_mvp([x_world + hw_world, 0.0, z_far]);
        let c_nl = self.mul_mvp([x_world - hw_world, 0.0, z_near]);
        let c_nr = self.mul_mvp([x_world + hw_world, 0.0, z_near]);
        if c_fl[3] <= 0.1 || c_fr[3] <= 0.1 || c_nl[3] <= 0.1 || c_nr[3] <= 0.1 {
            return;
        }
        // Store normalized `[0, 1]` view coordinates so the shader evaluates against live bounds
        // even when a cached mesh is stretched during a pane splitter drag.
        let proj = |c: [f32; 4]| -> (f32, f32, f32) {
            let iw = 1.0 / c[3];
            (c[0] * iw * 0.5 + 0.5, 0.5 - c[1] * iw * 0.5, iw)
        };
        let (x_fl, y_far, iw_far) = proj(c_fl);
        let (x_fr, _, _) = proj(c_fr);
        let (x_nl, y_near, iw_near) = proj(c_nl);
        let (x_nr, _, _) = proj(c_nr);
        let dy = y_near - y_far;
        if dy.abs() < 1e-6 {
            return;
        }
        let x_lo = x_fl.min(x_fr).min(x_nl).min(x_nr);
        let x_hi = x_fl.max(x_fr).max(x_nl).max(x_nr);
        let y_lo = y_far.min(y_near);
        let y_hi = y_far.max(y_near);
        if x_hi < 0.0 || x_lo > 1.0 || y_hi < 0.0 || y_lo > 1.0 {
            return;
        }
        let x0 = x_lo.clamp(0.0, 1.0);
        let x1 = x_hi.clamp(0.0, 1.0);
        let y0 = y_lo.clamp(0.0, 1.0);
        let y1 = y_hi.clamp(0.0, 1.0);
        let aa = [y_far, dy, x_fl, x_fr];
        let extra = [x_nl, x_nr, iw_far, iw_near];
        let vert = |nx: f32, ny: f32, px_pad: f32, py_pad: f32| MeshVertex {
            pos: [2.0 * nx - 1.0, 1.0 - 2.0 * ny, 0.0, 1.0],
            uv: [px_pad, py_pad, 0.0, 0.0],
            aa,
            extra,
            ..MeshVertex::default()
        };
        let q = [
            vert(x0, y0, -2.0, -2.0),
            vert(x1, y0, 2.0, -2.0),
            vert(x1, y1, 2.0, 2.0),
            vert(x0, y1, -2.0, 2.0),
        ];
        self.push_quad(&q, Self::state(Some(tex), MeshBlend::Alpha, MeshShade::FieldLine, [MeshWrap::Clamp; 2], 0));
    }

    /// Draws a crisp 1 px vertically anti-aliased 3D horizontal line across `[-half_x, +half_x]`
    /// at `(y = 0, z = z_world)` with symmetric `edge_c -> mid_c -> edge_c` color gradient (UMIGURI `k.Dl`).
    pub fn draw_3d_hline_aa(&mut self, half_x: f32, z_world: f32, edge_c: [f32; 4], mid_c: [f32; 4]) {
        let c_left = self.mul_mvp([-half_x, 0.0, z_world]);
        let c_right = self.mul_mvp([half_x, 0.0, z_world]);
        if c_left[3] <= 0.1 || c_right[3] <= 0.1 {
            return;
        }
        let iw_l = 1.0 / c_left[3];
        let iw_r = 1.0 / c_right[3];
        let x_left = c_left[0] * iw_l * 0.5 + 0.5;
        let sy = 0.5 - c_left[1] * iw_l * 0.5;
        let x_right = c_right[0] * iw_r * 0.5 + 0.5;
        let x_lo = x_left.min(x_right);
        let x_hi = x_left.max(x_right);
        if x_hi < 0.0 || x_lo > 1.0 || !(-0.02..=1.02).contains(&sy) {
            return;
        }
        let x0 = x_lo.clamp(0.0, 1.0);
        let x1 = x_hi.clamp(0.0, 1.0);
        let y = sy.clamp(0.0, 1.0);
        let aa = [sy, x_left, x_right, 0.0];
        let vert = |nx: f32, ny: f32, px_pad: f32, py_pad: f32| MeshVertex {
            pos: [2.0 * nx - 1.0, 1.0 - 2.0 * ny, 0.0, 1.0],
            uv: [px_pad, py_pad, 0.0, 0.0],
            color: edge_c,
            aa,
            extra: mid_c,
        };
        let q = [
            vert(x0, y, -2.0, -2.0),
            vert(x1, y, 2.0, -2.0),
            vert(x1, y, 2.0, 2.0),
            vert(x0, y, -2.0, 2.0),
        ];
        self.push_quad(&q, Self::state(None, MeshBlend::Alpha, MeshShade::HLine, [MeshWrap::Clamp; 2], 0));
    }

    /// Projects a world-space point into view pixel coordinates `(x, y)` if in front of camera.
    #[must_use]
    pub fn project_point(&self, pos: [f32; 3]) -> Option<[f32; 2]> {
        let c = self.mul_mvp(pos);
        if c[3] <= 0.1 {
            return None;
        }
        let inv_w = 1.0 / c[3];
        let sx = (c[0] * inv_w * 0.5 + 0.5) * self.width as f32;
        let sy = (0.5 - c[1] * inv_w * 0.5) * self.view_height as f32;
        Some([sx, sy])
    }

    #[inline]
    fn mul_mvp(&self, p: [f32; 3]) -> [f32; 4] {
        let m = &self.mvp;
        [
            m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
            m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
            m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
            m[3][0] * p[0] + m[3][1] * p[1] + m[3][2] * p[2] + m[3][3],
        ]
    }

    #[inline]
    fn to_clip(&self, v: Vertex) -> ClipVert {
        ClipVert { clip: self.mul_mvp(v.pos), uv: v.uv, fog: 0.0, color: v.color, aa: [0.0; 4] }
    }
}

/// Clips a triangle against the near plane `clip.w >= 1.0` (prevents behind-camera inversion).
fn clip_near_plane(input: &[ClipVert; 3], out: &mut [ClipVert; 6]) -> usize {
    const NEAR_W: f32 = 1.0;
    let mut count = 0usize;
    for i in 0..3 {
        let cur = input[i];
        let next = input[(i + 1) % 3];
        let cur_in = cur.clip[3] >= NEAR_W;
        let next_in = next.clip[3] >= NEAR_W;
        if cur_in {
            out[count] = cur;
            count += 1;
        }
        if cur_in != next_in {
            let t = (NEAR_W - cur.clip[3]) / (next.clip[3] - cur.clip[3]);
            out[count] = ClipVert::lerp(cur, next, t);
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
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

#[inline]
fn mat4_mul(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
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
pub(crate) struct HudTextCache {
    pub(crate) entries: Vec<(u64, ShapedLine)>,
}

impl HudTextCache {
    pub(crate) fn get_or_shape(
        &mut self,
        key: u64,
        shape: impl FnOnce() -> ShapedLine,
    ) -> &ShapedLine {
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            return &self.entries[pos].1;
        }
        if self.entries.len() >= 16 {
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
    pub fb: Option<Framebuffer>,
    pub last_meshes: Vec<Arc<MeshData>>,
    /// Fingerprint of the last recorded scene so unchanged/idle frames reuse `last_meshes`.
    pub last_frame_key: u64,
    pub(crate) custom_jacket: Option<Arc<Texture>>,
    pub(crate) jacket_key: u64,
    pub(crate) track_number: u8,
    /// While `true` (a pane drag in progress), the next frames keep the view size of the last
    /// recorded one and are only scaled to their bounds, so resizing never re-records.
    pub freeze_size: bool,
    /// Framebuffer size of the last rendered frame.
    last_fb: (u32, u32),
    /// Cached shaped HUD text lines (title, artist, rank, badge, nameplate).
    pub(crate) hud_text_cache: HudTextCache,
    /// Last SurfRide HUD text slots produced when rendering in `SkinMode::ChunithmData`.
    pub(crate) last_surfride_text: Vec<crate::surfride::SurfRideTextSlot>,
}

impl Default for RendererCache {
    fn default() -> Self {
        Self {
            fb: None,
            last_meshes: Vec::new(),
            last_frame_key: 0,
            custom_jacket: None,
            jacket_key: 0,
            track_number: 1,
            freeze_size: false,
            last_fb: (0, 0),
            hud_text_cache: HudTextCache::default(),
            last_surfride_text: Vec::new(),
        }
    }
}

impl RendererCache {
    /// Framebuffer size of the last rendered frame.
    pub(crate) const fn last_fb(&self) -> (u32, u32) {
        self.last_fb
    }

    pub(crate) const fn set_last_fb(&mut self, size: (u32, u32)) {
        self.last_fb = size;
    }

    /// Sets or clears the decoded song jacket image (`key` = path/mtime/size hash; `0` when `None`).
    /// Invalidates cached HUD & frame keys immediately on change.
    pub fn set_jacket(&mut self, jacket: Option<Arc<Texture>>, key: u64) {
        let effective_key = if jacket.is_some() { key.max(1) } else { 0 };
        if self.jacket_key != effective_key {
            self.custom_jacket = jacket;
            self.jacket_key = effective_key;
            self.last_frame_key = 0;
            if let Some(fb) = self.fb.as_mut() {
                fb.set_jacket(self.custom_jacket.clone(), effective_key);
            }
        }
    }

    /// Sets the track number displayed in the top-right HUD card (`1..=99`, default `1`).
    pub fn set_track_number(&mut self, track_number: u8) {
        let clamped = track_number.clamp(1, 99);
        if self.track_number != clamped {
            self.track_number = clamped;
            self.last_frame_key = 0;
            if let Some(fb) = self.fb.as_mut() {
                fb.set_track_number(clamped);
            }
        }
    }
}

/// Software-rasterizes a finished [`MeshData`] into a tightly packed RGBA8 buffer (`width * height * 4`)
/// for offline gameplay video/GIF clip export.
pub fn rasterize_mesh_rgba(
    mesh: &gpui::MeshData,
    width: u32,
    height: u32,
    buf: &mut [u8],
    zbuf: &mut [f32],
    tex_cache: &mut Vec<(u64, usize, usize, Vec<[u8; 4]>)>,
) {
    let w = width as usize;
    let h = height as usize;
    buf.fill(0);
    for px in buf.as_chunks_mut::<4>().0 {
        px[3] = 255;
    }
    zbuf.fill(0.0);

    for d in &mesh.draws {
        let tex_info = d.texture.as_ref().map(|tex| {
            let key = tex.id();
            if let Some(i) = tex_cache.iter().position(|(k, _, _, _)| *k == key) {
                i
            } else {
                let mips = tex.load();
                let m = &mips[0];
                let px: Vec<[u8; 4]> =
                    m.rgba.as_chunks::<4>().0.iter().map(|c| [c[0], c[1], c[2], c[3]]).collect();
                tex_cache.push((key, tex.width as usize, tex.height as usize, px));
                tex_cache.len() - 1
            }
        });
        let additive = d.blend.is_additive();
        let multiply = d.blend.is_multiply();
        let depth_test = d.blend.uses_depth();
        let depth_write = d.blend.writes_depth();
        let rep_u = matches!(d.wrap[0], gpui::MeshWrap::Repeat);
        let rep_v = matches!(d.wrap[1], gpui::MeshWrap::Repeat);
        let end = (d.first + d.count) as usize;
        let mut vi = d.first as usize;

        if d.shade == gpui::MeshShade::FieldLine
            && let Some(index) = tex_info
        {
            let (_, tw, th, pixels) = &tex_cache[index];
            for quad in mesh.vertices[vi..end].as_chunks::<6>().0 {
                let [top, dy, fl, fr] = quad[0].aa;
                let [nl, nr, far, near] = quad[0].extra;
                for y in 0..h {
                    let t = ((y as f32 + 0.5) / height as f32 - top) / dy;
                    if !(0.0..=1.0).contains(&t) {
                        continue;
                    }
                    let v = near * t / (far * (1.0 - t) + near * t);
                    let row = ((v * *th as f32) as usize).min(th - 1);
                    let l = (fl + (nl - fl) * t) * width as f32;
                    let r = (fr + (nr - fr) * t) * width as f32;
                    let center = f32::midpoint(l, r);
                    let span = (r - l).abs();
                    let radius = (span * 0.5).max(0.65);
                    let weight = (span / (2.0 * radius)).clamp(0.22, 1.0);
                    for x in ((center - radius).max(0.0) as usize)..w.min((center + radius).ceil().max(0.0) as usize) {
                        let px_f = x as f32;
                        let coverage = (px_f + 1.0).min(center + radius) - px_f.max(center - radius);
                        let u = if span < 1.5 { 0.5 } else { (px_f + 0.5 - l) / span };
                        let color = pixels[row * tw + ((u * *tw as f32) as usize).min(tw - 1)];
                        let alpha = (coverage * weight * f32::from(color[3]) / 255.0).clamp(0.0, 1.0);
                        let i = (y * w + x) * 4;
                        for c in 0..3 {
                            buf[i + c] = (f32::from(buf[i + c]) * (1.0 - alpha) + f32::from(color[c]) * alpha) as u8;
                        }
                    }
                }
            }
            continue;
        }

        while vi + 2 < end {
            type TriCorner = ([f32; 2], [f32; 2], [f32; 4], f32, f32);
            let tri = [vi, vi + 1, vi + 2];
            vi += 3;
            let mut corners: Option<[TriCorner; 3]> = None;
            for slot in 0..3_usize {
                let v = &mesh.vertices[tri[slot]];
                let ww = v.pos[3];
                if ww <= 0.0 {
                    corners = None;
                    break;
                }
                let inv_w = 1.0 / ww;
                let sx = (v.pos[0] * inv_w * 0.5 + 0.5) * width as f32;
                let sy = (1.0 - (v.pos[1] * inv_w * 0.5 + 0.5)) * height as f32;
                let rz = (0.5 - 0.499 * (v.pos[2] * inv_w)).clamp(0.001, 0.999);
                let corner = ([sx, sy], [v.uv[0], v.uv[1]], v.color, inv_w, rz);
                if let Some(c) = &mut corners {
                    c[slot] = corner;
                } else {
                    corners = Some([corner, corner, corner]);
                }
            }
            let Some(c) = corners else { continue };
            let min_x = c.iter().map(|p| p.0[0]).fold(f32::MAX, f32::min).floor().max(0.0) as usize;
            let max_x = c.iter().map(|p| p.0[0]).fold(f32::MIN, f32::max).ceil().min(width as f32).max(0.0) as usize;
            let min_y = c.iter().map(|p| p.0[1]).fold(f32::MAX, f32::min).floor().max(0.0) as usize;
            let max_y = c.iter().map(|p| p.0[1]).fold(f32::MIN, f32::max).ceil().min(height as f32).max(0.0) as usize;
            let edge = |a: [f32; 2], b: [f32; 2], p: [f32; 2]| {
                (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
            };
            let denom = edge(c[0].0, c[1].0, c[2].0);
            if denom.abs() < 1e-9 {
                continue;
            }
            for py in min_y..max_y {
                for pxx in min_x..max_x {
                    let center = [pxx as f32 + 0.5, py as f32 + 0.5];
                    let d0 = edge(c[0].0, c[1].0, center);
                    let d1 = edge(c[1].0, c[2].0, center);
                    let d2 = edge(c[2].0, c[0].0, center);
                    let inside = (d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0);
                    if !inside {
                        continue;
                    }
                    let l0 = edge(c[1].0, c[2].0, center) / denom;
                    let l1 = edge(c[2].0, c[0].0, center) / denom;
                    let l2 = 1.0 - l0 - l1;
                    let w_sum = l0 * c[0].3 + l1 * c[1].3 + l2 * c[2].3;
                    let (b0, b1, b2) = if w_sum > 1e-8 {
                        (l0 * c[0].3 / w_sum, l1 * c[1].3 / w_sum, l2 * c[2].3 / w_sum)
                    } else {
                        (l0, l1, l2)
                    };
                    let rz = l0 * c[0].4 + l1 * c[1].4 + l2 * c[2].4;
                    let z_idx = py * w + pxx;
                    if depth_test && rz <= zbuf[z_idx] {
                        continue;
                    }
                    let vr = (b0 * c[0].2[0] + b1 * c[1].2[0] + b2 * c[2].2[0]).clamp(0.0, 2.5);
                    let vg = (b0 * c[0].2[1] + b1 * c[1].2[1] + b2 * c[2].2[1]).clamp(0.0, 2.5);
                    let vb = (b0 * c[0].2[2] + b1 * c[1].2[2] + b2 * c[2].2[2]).clamp(0.0, 2.5);
                    let va = (b0 * c[0].2[3] + b1 * c[1].2[3] + b2 * c[2].2[3]).clamp(0.0, 2.0);
                    let (sr, sg, sb, alpha) = if let Some(idx) = tex_info {
                        let (_, tw, th, ref px) = tex_cache[idx];
                        let mut u = b0 * c[0].1[0] + b1 * c[1].1[0] + b2 * c[2].1[0];
                        let mut v = b0 * c[0].1[1] + b1 * c[1].1[1] + b2 * c[2].1[1];
                        if rep_u {
                            u = u.rem_euclid(1.0);
                        }
                        if rep_v {
                            v = v.rem_euclid(1.0);
                        }
                        let tx = (u * tw as f32).floor().clamp(0.0, tw as f32 - 1.0) as usize;
                        let ty = (v * th as f32).floor().clamp(0.0, th as f32 - 1.0) as usize;
                        let [r, g, b, a] = px[ty * tw + tx];
                        (
                            (f32::from(r) * vr).min(255.0),
                            (f32::from(g) * vg).min(255.0),
                            (f32::from(b) * vb).min(255.0),
                            ((f32::from(a) / 255.0) * va).min(1.0),
                        )
                    } else {
                        ((vr * 255.0).min(255.0), (vg * 255.0).min(255.0), (vb * 255.0).min(255.0), va.min(1.0))
                    };
                    if alpha <= 0.003 {
                        continue;
                    }
                    if depth_write {
                        zbuf[z_idx] = rz;
                    }
                    let o = (py * w + pxx) * 4;
                    if multiply {
                        let mr = 1.0 - alpha + (sr / 255.0) * alpha;
                        let mg = 1.0 - alpha + (sg / 255.0) * alpha;
                        let mb = 1.0 - alpha + (sb / 255.0) * alpha;
                        buf[o] = (f32::from(buf[o]) * mr).clamp(0.0, 255.0).round() as u8;
                        buf[o + 1] = (f32::from(buf[o + 1]) * mg).clamp(0.0, 255.0).round() as u8;
                        buf[o + 2] = (f32::from(buf[o + 2]) * mb).clamp(0.0, 255.0).round() as u8;
                    } else if additive {
                        buf[o] = (f32::from(buf[o]) + sr * alpha).clamp(0.0, 255.0).round() as u8;
                        buf[o + 1] = (f32::from(buf[o + 1]) + sg * alpha).clamp(0.0, 255.0).round() as u8;
                        buf[o + 2] = (f32::from(buf[o + 2]) + sb * alpha).clamp(0.0, 255.0).round() as u8;
                    } else {
                        let inv = 1.0 - alpha;
                        buf[o] = (f32::from(buf[o]) * inv + sr * alpha).clamp(0.0, 255.0).round() as u8;
                        buf[o + 1] = (f32::from(buf[o + 1]) * inv + sg * alpha).clamp(0.0, 255.0).round() as u8;
                        buf[o + 2] = (f32::from(buf[o + 2]) * inv + sb * alpha).clamp(0.0, 255.0).round() as u8;
                    }
                }
            }
        }
    }
}

pub fn apply_bloom_rgba(rgba: &mut [u8], width: u32, height: u32, strength: f32) {
    if strength <= 1e-3 || width < 8 || height < 8 {
        return;
    }
    let w = width as usize;
    let h = height as usize;
    let bw = (w / 4).max(1);
    let bh = (h / 4).max(1);
    let mut hi = vec![[0.0_f32; 3]; bw * bh];
    for by in 0..bh {
        let sy = (by * 4 + 2).min(h - 1);
        for bx in 0..bw {
            let sx = (bx * 4 + 2).min(w - 1);
            let o = (sy * w + sx) * 4;
            let r = f32::from(rgba[o]) / 255.0;
            let g = f32::from(rgba[o + 1]) / 255.0;
            let b = f32::from(rgba[o + 2]) / 255.0;
            let luma = 0.299 * r + 0.587 * g + 0.114 * b;
            if luma > 0.72 {
                let k = (luma - 0.72) / 0.28;
                hi[by * bw + bx] = [r * k, g * k, b * k];
            }
        }
    }
    let weights = [0.12_f32, 0.22, 0.32, 0.22, 0.12];
    let mut tmp = vec![[0.0_f32; 3]; bw * bh];
    for by in 0..bh {
        for bx in 0..bw {
            let mut acc = [0.0_f32; 3];
            for (k, &wt) in weights.iter().enumerate() {
                let nx = (bx as isize + k as isize - 2).clamp(0, (bw - 1) as isize) as usize;
                let p = hi[by * bw + nx];
                acc[0] += p[0] * wt;
                acc[1] += p[1] * wt;
                acc[2] += p[2] * wt;
            }
            tmp[by * bw + bx] = acc;
        }
    }
    for by in 0..bh {
        for bx in 0..bw {
            let mut acc = [0.0_f32; 3];
            for (k, &wt) in weights.iter().enumerate() {
                let ny = (by as isize + k as isize - 2).clamp(0, (bh - 1) as isize) as usize;
                let p = tmp[ny * bw + bx];
                acc[0] += p[0] * wt;
                acc[1] += p[1] * wt;
                acc[2] += p[2] * wt;
            }
            hi[by * bw + bx] = acc;
        }
    }
    let scale = strength * 255.0;
    for y in 0..h {
        let by = (y / 4).min(bh - 1);
        for x in 0..w {
            let bx = (x / 4).min(bw - 1);
            let b = hi[by * bw + bx];
            if b[0] + b[1] + b[2] > 1e-4 {
                let o = (y * w + x) * 4;
                rgba[o] = (f32::from(rgba[o]) + b[0] * scale).clamp(0.0, 255.0).round() as u8;
                rgba[o + 1] = (f32::from(rgba[o + 1]) + b[1] * scale).clamp(0.0, 255.0).round() as u8;
                rgba[o + 2] = (f32::from(rgba[o + 2]) + b[2] * scale).clamp(0.0, 255.0).round() as u8;
            }
        }
    }
}

pub fn draw_text_slots_rgba(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    slots: &[crate::surfride::SurfRideTextSlot],
) {
    let w = width as i32;
    let h = height as i32;
    for slot in slots {
        if slot.text.is_empty() {
            continue;
        }
        let scale = ((slot.rect[3] / 10.0).round() as i32).clamp(1, 5);
        let cw = 6 * scale;
        let ch = 7 * scale;
        let chars: Vec<char> = slot.text.chars().collect();
        let text_w = (chars.len() as i32 * cw).min(slot.rect[2].max(8.0) as i32);
        let start_x = match slot.align {
            crate::surfride::TextSlotAlign::Left => slot.rect[0] as i32,
            crate::surfride::TextSlotAlign::Center => (slot.rect[0] + (slot.rect[2] - text_w as f32) * 0.5) as i32,
            crate::surfride::TextSlotAlign::Right => (slot.rect[0] + slot.rect[2] - text_w as f32) as i32,
        };
        let start_y = (slot.rect[1] + (slot.rect[3] - ch as f32) * 0.5) as i32;
        let col = [
            (slot.color[0] * 255.0).clamp(0.0, 255.0) as u8,
            (slot.color[1] * 255.0).clamp(0.0, 255.0) as u8,
            (slot.color[2] * 255.0).clamp(0.0, 255.0) as u8,
            (slot.color[3] * 255.0).clamp(0.0, 255.0) as u8,
        ];
        let max_x = (slot.rect[0] + slot.rect[2]) as i32;
        for (idx, ch_val) in chars.into_iter().enumerate() {
            let gx = start_x + idx as i32 * cw;
            if gx + 5 * scale > max_x {
                break;
            }
            let bits = glyph_5x7(ch_val);
            for (row, &row_bits) in bits.iter().enumerate() {
                for bit in 0..5 {
                    if (row_bits >> (4 - bit)) & 1 == 0 {
                        continue;
                    }
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let sx = gx + bit * scale + dx + 1;
                            let sy = start_y + row as i32 * scale + dy + 1;
                            if sx >= 0 && sx < w && sy >= 0 && sy < h {
                                let o = (sy as usize * width as usize + sx as usize) * 4;
                                rgba[o] /= 3;
                                rgba[o + 1] /= 3;
                                rgba[o + 2] /= 3;
                            }
                            let px = gx + bit * scale + dx;
                            let py = start_y + row as i32 * scale + dy;
                            if px >= 0 && px < w && py >= 0 && py < h {
                                let o = (py as usize * width as usize + px as usize) * 4;
                                let a = f32::from(col[3]) / 255.0;
                                let inv = 1.0 - a;
                                rgba[o] = (f32::from(rgba[o]) * inv + f32::from(col[0]) * a).round() as u8;
                                rgba[o + 1] = (f32::from(rgba[o + 1]) * inv + f32::from(col[1]) * a).round() as u8;
                                rgba[o + 2] = (f32::from(rgba[o + 2]) * inv + f32::from(col[2]) * a).round() as u8;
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
        let tex = GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(1, 1, vec![255; 4])));

        let mut small = Framebuffer::new(640, 360);
        small.begin_frame();
        small.draw_field_line_aa(-256.0, 4.0, -3840.0, 100.0, &tex);
        small.draw_3d_hline_aa(512.0, -1000.0, [0.5, 0.5, 0.8, 0.6], [1.0; 4]);
        let small_mesh = small.finish_frame();

        let mut large = Framebuffer::new(1920, 1080);
        large.begin_frame();
        large.draw_field_line_aa(-256.0, 4.0, -3840.0, 100.0, &tex);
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
}
