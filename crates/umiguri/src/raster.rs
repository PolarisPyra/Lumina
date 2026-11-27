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

/// Blend mode matching UMIGURI's WebGL states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    /// `gl.blendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`.
    Alpha,
    /// `gl.blendFunc(SRC_ALPHA, ONE)` (additive glow/FX/long-note body).
    Additive,
}

impl BlendMode {
    const fn mesh(self) -> MeshBlend {
        match self {
            Self::Alpha => MeshBlend::Alpha,
            Self::Additive => MeshBlend::Additive,
        }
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
}

impl GpuTexture {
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
        Self { width, height, mips: mips as u32, mesh: Arc::new(MeshTexture::new(width, height, Box::new(loader))) }
    }

    /// A texture uploaded from already decoded pixels (kept alive by the loader).
    #[must_use]
    pub fn from_texture(tex: Arc<Texture>) -> Self {
        let (width, height, mips) = (tex.width, tex.height, tex.mips.len() as u32);
        let loader = move || Texture::clone(&tex).into_mesh_mips();
        Self { width, height, mips, mesh: Arc::new(MeshTexture::new(width, height, Box::new(loader))) }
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

/// Internal clip-space vertex.
#[derive(Clone, Copy)]
struct ClipVert {
    clip: [f32; 4],
    uv: [f32; 2],
    color: [f32; 4],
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
            color: [
                a.color[0] * s + b.color[0] * t,
                a.color[1] * s + b.color[1] * t,
                a.color[2] * s + b.color[2] * t,
                a.color[3] * s + b.color[3] * t,
            ],
        }
    }

    #[inline]
    fn mesh(self) -> MeshVertex {
        MeshVertex { pos: self.clip, uv: [self.uv[0], self.uv[1], 0.0, 0.0], color: self.color, ..MeshVertex::default() }
    }
}

/// Appends `seg` to `dst`, optionally as cover draws (opaque black wherever a draw is visible).
fn append_mesh(dst: &mut MeshData, seg: &MeshData, cover: bool) {
    let offset = dst.vertices.len() as u32;
    dst.vertices.extend_from_slice(&seg.vertices);
    for d in &seg.draws {
        let mut d = d.clone();
        d.first += offset;
        d.cover = cover;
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
    /// Background 3D tile grid camera (`perspective(75°, aspect, 0.1, 5120) * lookAt((0,200,700),(0,0,470),(0,1,0))`).
    bg_mvp: [[f32; 4]; 4],
    /// When `true`, `to_clip` uses `bg_mvp` instead of `mvp`.
    use_bg_camera: bool,
    /// Mesh of the frame being recorded (or of the segment being captured).
    mesh: MeshData,
    /// The frame mesh, parked while a static segment records into `mesh`.
    outer: Option<MeshData>,
    /// Cached static sky segment.
    sky: MeshData,
    /// Cached static field segment (field base + darkness + guide lines + wall).
    field: MeshData,
    /// Cache key for `sky` and `field`.
    static_base_key: u64,
    /// Cached top-header HUD segments: the static layer and the dynamic digits/gauge over it.
    hud_static: MeshData,
    hud_static_key: u64,
    hud_dynamic: MeshData,
    hud_cache_key: u64,
    hud_height: u32,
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
            bg_mvp: [[0.0; 4]; 4],
            use_bg_camera: false,
            mesh: MeshData::default(),
            outer: None,
            sky: MeshData::default(),
            field: MeshData::default(),
            static_base_key: 0,
            hud_static: MeshData::default(),
            hud_static_key: 0,
            hud_dynamic: MeshData::default(),
            hud_cache_key: 0,
            hud_height: 0,
            last_len: (0, 0),
            caps_scratch: Vec::with_capacity(128),
            visible_scratch: Vec::with_capacity(128),
            sort_scratch: Vec::with_capacity(64),
            trace_segs_scratch: Vec::with_capacity(32),
            trace_bevels_scratch: Vec::with_capacity(16),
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
        }
    }

    /// Sets the track number displayed in the top-right HUD card (`1..=99`).
    pub fn set_track_number(&mut self, track_number: u8) {
        let clamped = track_number.clamp(1, 99);
        if self.track_number != clamped {
            self.track_number = clamped;
            self.hud_static_key = 0;
            self.hud_cache_key = 0;
        }
    }

    /// Switches between the main playfield camera (`false`) and UMIGURI's 75° background tile camera (`true`).
    #[inline]
    pub(crate) fn set_bg_camera(&mut self, enabled: bool) {
        self.use_bg_camera = enabled;
    }

    /// Starts recording a new frame.
    pub fn begin_frame(&mut self) {
        let (v, d) = self.last_len;
        self.mesh = MeshData { vertices: Vec::with_capacity(v), draws: Vec::with_capacity(d) };
        self.outer = None;
        self.height = self.view_height;
    }

    /// Finishes the frame and returns its mesh, ready for `window.paint_mesh`.
    pub fn finish_frame(&mut self) -> Arc<MeshData> {
        let mesh = std::mem::take(&mut self.mesh);
        self.last_len = (mesh.vertices.len(), mesh.draws.len());
        Arc::new(mesh)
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
            self.update_camera();
        }
    }

    /// Height in pixels of the top HUD band (`200 / 1920 * width`).
    #[inline]
    pub(crate) fn hud_band_height(&self) -> u32 {
        ((200.0 * self.width as f32 / 1920.0).ceil() as u32).clamp(1, self.height)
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

    /// Records (or reuses cached) top-header HUD sprites and draws them over the frame. Like the
    /// cached layer of the software rasterizer, the sprites composite over black wherever any of
    /// them is visible.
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
        let hud_h = self.hud_band_height();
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
        append_mesh(&mut self.mesh, &self.hud_static, true);
        append_mesh(&mut self.mesh, &self.hud_dynamic, true);
        append_mesh(&mut self.mesh, &self.hud_static, false);
        append_mesh(&mut self.mesh, &self.hud_dynamic, false);
    }

    /// Returns `true` if the static sky + field cache already matches `key`.
    #[inline]
    pub(crate) fn has_static_base(&self, key: u64) -> bool {
        key != 0 && self.static_base_key == key
    }

    /// Moves everything recorded so far this frame (the sky) into the static sky cache.
    pub(crate) fn capture_static_sky(&mut self) {
        self.sky = std::mem::take(&mut self.mesh);
    }

    /// Starts recording the static field layer.
    pub(crate) fn clear_transparent(&mut self) {
        self.outer = Some(std::mem::take(&mut self.mesh));
    }

    /// Ends the static field layer started by [`Self::clear_transparent`] and caches it under `key`.
    pub(crate) fn capture_static_field(&mut self, key: u64) {
        let outer = self.outer.take().unwrap_or_default();
        self.field = std::mem::replace(&mut self.mesh, outer);
        self.static_base_key = key;
    }

    /// Draws the cached static sky.
    #[inline]
    pub(crate) fn blit_static_sky(&mut self) {
        append_mesh(&mut self.mesh, &self.sky, false);
    }

    /// Draws the cached static field over black, hiding whatever lies behind it.
    #[inline]
    pub(crate) fn blit_static_field(&mut self) {
        append_mesh(&mut self.mesh, &self.field, true);
        append_mesh(&mut self.mesh, &self.field, false);
    }

    /// Computes UMIGURI's exact 3D camera matrix:
    /// `perspective(45°, aspect, 0.1, 5120) * lookAt((0, 850, 850), (0, -290, -1536), (0, 1, 0)) * translate(0, 0, -6)`.
    fn update_camera(&mut self) {
        let aspect = self.width as f32 / self.height as f32;
        let f = 1.0 / (45.0_f32.to_radians() * 0.5).tan();
        let near = 0.1_f32;
        let far = 5120.0_f32;

        // OpenGL perspective matrix (row-major).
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

        // Background 3D tile grid camera (`b.Ec` 179835..179960):
        // perspective(75°, aspect, 0.1, 5120) * lookAt((0, 200, 700), (0, 0, 470), (0, 1, 0)).
        let bg_f = 1.0 / (75.0_f32.to_radians() * 0.5).tan();
        let bg_proj = [
            [bg_f / aspect, 0.0, 0.0, 0.0],
            [0.0, bg_f, 0.0, 0.0],
            [0.0, 0.0, (far + near) / (near - far), (2.0 * far * near) / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];
        let bg_eye = [0.0_f32, 200.0, 700.0];
        let bg_target = [0.0_f32, 0.0, 470.0];
        let bg_fwd = normalize([bg_target[0] - bg_eye[0], bg_target[1] - bg_eye[1], bg_target[2] - bg_eye[2]]);
        let bg_right = normalize(cross(bg_fwd, [0.0, 1.0, 0.0]));
        let bg_up = cross(bg_right, bg_fwd);
        let bg_view = [
            [bg_right[0], bg_right[1], bg_right[2], -dot(bg_right, bg_eye)],
            [bg_up[0], bg_up[1], bg_up[2], -dot(bg_up, bg_eye)],
            [-bg_fwd[0], -bg_fwd[1], -bg_fwd[2], dot(bg_fwd, bg_eye)],
            [0.0, 0.0, 0.0, 1.0],
        ];
        self.bg_mvp = mat4_mul(bg_proj, bg_view);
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
    /// rectangle `dst = (dx, dy, dw, dh)` (in view pixels), nearest-sampled within `src`.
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
        // Every pixel the destination touches is drawn; its texel comes from the pixel center
        // and is clamped to the source rectangle.
        let Some((x0, y0, x1, y1)) = self.clip_rect(dx.floor(), dy.floor(), (dx + dw).ceil(), (dy + dh).ceil()) else {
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
        self.push_quad(&q, Self::state(Some(tex), blend.mesh(), MeshShade::Textured, [MeshWrap::Clamp; 2], 0));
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
        let m = if self.use_bg_camera { &self.bg_mvp } else { &self.mvp };
        [
            m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
            m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
            m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
            m[3][0] * p[0] + m[3][1] * p[1] + m[3][2] * p[2] + m[3][3],
        ]
    }

    #[inline]
    fn to_clip(&self, v: Vertex) -> ClipVert {
        ClipVert { clip: self.mul_mvp(v.pos), uv: v.uv, color: v.color }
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
    pub last_mesh: Option<Arc<MeshData>>,
    /// Fingerprint of the last recorded scene so unchanged/idle frames reuse `last_mesh`.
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
}

impl Default for RendererCache {
    fn default() -> Self {
        Self {
            fb: None,
            last_mesh: None,
            last_frame_key: 0,
            custom_jacket: None,
            jacket_key: 0,
            track_number: 1,
            freeze_size: false,
            last_fb: (0, 0),
            hud_text_cache: HudTextCache::default(),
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
