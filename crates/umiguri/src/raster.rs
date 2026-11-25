//! Fast perspective-correct 3D textured triangle rasterizer for UMIGURI's playfield.
//!
//! Renders directly into a BGRA8 framebuffer and produces a [`gpui::RenderImage`] so GPUI can
//! composite the authentic textured 3D WebGL playfield at 60 FPS on Linux without external GPU
//! context plumbing.

#![expect(clippy::cast_precision_loss, reason = "viewport dimensions are small")]
#![expect(clippy::many_single_char_names, reason = "standard 3D rasterizer vertex/barycentric math")]

use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};

use crate::dds::{Texture, WrapMode};

/// Blend mode matching UMIGURI's WebGL states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    /// `gl.blendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`.
    Alpha,
    /// `gl.blendFunc(SRC_ALPHA, ONE)` (additive glow/FX/long-note body).
    Additive,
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

/// Internal clip-space vertex before perspective divide.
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
}

/// Reusable BGRA8 software framebuffer + UMIGURI 3D view-projection matrix.
#[derive(Debug)]
pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    /// BGRA8 pixel buffer (`width * height * 4` bytes, ready for `gpui::RenderImage`).
    pub bgra: Vec<u8>,
    /// Combined `Projection * View * Model(translate(0,0,-6))` matrix (row-major).
    mvp: [[f32; 4]; 4],
    /// Background 3D tile grid camera (`perspective(75°, aspect, 0.1, 5120) * lookAt((0,200,700),(0,0,470),(0,1,0))`).
    bg_mvp: [[f32; 4]; 4],
    /// When `true`, `to_clip` uses `bg_mvp` instead of `mvp`.
    use_bg_camera: bool,
    /// Cached static sky gradient (`width * height * 4` bytes).
    static_sky: Vec<u8>,
    /// Cached static field layer (field base + darkness + guide lines + judgment line).
    static_field: Vec<u8>,
    /// Per-row `[x_start_byte, x_end_byte]` non-transparent span of `static_field`.
    field_spans: Vec<(usize, usize)>,
    /// Cache key for `static_sky` and `static_field`.
    static_base_key: u64,
    /// Cached static top-header HUD layer (`width * hud_h * 4` bytes).
    hud_static: Vec<u8>,
    hud_static_key: u64,
    /// Cached full top-header HUD layer (static + dynamic digits/gauge).
    hud_cache: Vec<u8>,
    hud_cache_key: u64,
    hud_height: u32,
    /// Reusable scratch buffer for sorted ground note caps `(layer, width, sub_order, lane, w_f, pg, sprite_id)`.
    pub(crate) caps_scratch: Vec<(u8, i32, u8, f64, f64, f64, u8)>,
    /// Reusable scratch buffer for visible note indices in the current frame (zero per-frame allocation).
    pub(crate) visible_scratch: Vec<usize>,
    /// Reusable scratch buffer for back-to-front sorting of 3D elevated notes (zero per-frame allocation).
    pub(crate) sort_scratch: Vec<(f64, usize)>,
    /// Whether 3D draw calls are queued into `tri_queue` for parallel horizontal-band rasterization.
    batching: bool,
    /// Prepared screen-space triangles queued for parallel rasterization.
    tri_queue: Vec<PreparedTri>,
    /// Optional decoded custom song jacket image (falls back to `dummy_jacket` when `None`).
    pub(crate) custom_jacket: Option<Arc<Texture>>,
    /// Content/mtime fingerprint for `custom_jacket` (`0` when `None`).
    pub(crate) jacket_key: u64,
    /// Displayed track number in the play-mode HUD (`1..=99`, default `1`).
    pub(crate) track_number: u8,
}

/// Prepared screen-space triangle ready for band-parallel rasterization.
#[derive(Clone, Copy)]
struct PreparedTri {
    v0: ScreenVert,
    v1: ScreenVert,
    v2: ScreenVert,
    min_y: i32,
    max_y: i32,
    inv_det: f32,
    blend: BlendMode,
    kind: TriKind,
}

#[derive(Clone, Copy)]
enum TriKind {
    Solid,
    Textured { tex: &'static Texture, wrap: (WrapMode, WrapMode), tint: [f32; 4], bilinear: bool },
}

impl std::fmt::Debug for PreparedTri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedTri")
            .field("min_y", &self.min_y)
            .field("max_y", &self.max_y)
            .finish_non_exhaustive()
    }
}

impl Framebuffer {
    /// Creates a new framebuffer sized to `(width, height)`.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let mut fb = Self {
            width: w,
            height: h,
            bgra: vec![0u8; (w as usize) * (h as usize) * 4],
            mvp: [[0.0; 4]; 4],
            bg_mvp: [[0.0; 4]; 4],
            use_bg_camera: false,
            static_sky: Vec::new(),
            static_field: Vec::new(),
            field_spans: Vec::new(),
            static_base_key: 0,
            hud_static: Vec::new(),
            hud_static_key: 0,
            hud_cache: Vec::new(),
            hud_cache_key: 0,
            hud_height: 0,
            caps_scratch: Vec::with_capacity(128),
            visible_scratch: Vec::with_capacity(128),
            sort_scratch: Vec::with_capacity(64),
            batching: false,
            tri_queue: Vec::with_capacity(2048),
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
            self.custom_jacket = jacket;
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

    /// Begins queueing 3D triangles for parallel horizontal-band rasterization.
    pub(crate) fn begin_batch(&mut self) {
        self.tri_queue.clear();
        self.batching = true;
    }

    /// Rasterizes all queued 3D triangles in parallel across horizontal framebuffer bands.
    pub(crate) fn flush_batch(&mut self) {
        self.batching = false;
        if self.tri_queue.is_empty() {
            return;
        }
        let width = self.width;
        let height = self.height;
        let tris = &self.tri_queue;
        let num_threads = if height < 64 || tris.len() < 16 {
            1
        } else {
            std::thread::available_parallelism().map_or(4, |n| n.get().clamp(1, 8))
        };

        if num_threads <= 1 {
            let band_y1 = height as i32;
            for tri in tris {
                raster_prepared(&mut self.bgra, width, 0, band_y1, *tri);
            }
            return;
        }

        let rows_per_band = (height as usize).div_ceil(num_threads);
        let row_bytes = (width as usize) * 4;
        std::thread::scope(|s| {
            for (band_idx, band_bgra) in self.bgra.chunks_mut(rows_per_band * row_bytes).enumerate() {
                let band_y0 = (band_idx * rows_per_band) as i32;
                let band_rows = band_bgra.len() / row_bytes;
                let band_y1 = band_y0 + band_rows as i32;
                s.spawn(move || {
                    for tri in tris {
                        if tri.max_y < band_y0 || tri.min_y >= band_y1 {
                            continue;
                        }
                        raster_prepared(band_bgra, width, band_y0, band_y1, *tri);
                    }
                });
            }
        });
    }

    /// Resizes the framebuffer if needed and refreshes the 3D camera matrix.
    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.width != w || self.height != h {
            self.width = w;
            self.height = h;
            self.bgra.resize((w as usize) * (h as usize) * 4, 0);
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

    /// Renders (or reuses cached) top-header HUD sprites and composites them onto `bgra`.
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
        let hud_bytes = (self.width as usize) * (hud_h as usize) * 4;
        if self.hud_cache_key != full_key || self.hud_height != hud_h || self.hud_cache.len() != hud_bytes {
            let orig_h = self.height;
            let orig_bgra = std::mem::take(&mut self.bgra);
            self.height = hud_h;

            if self.hud_static_key != static_key || self.hud_height != hud_h || self.hud_static.len() != hud_bytes {
                self.hud_static.resize(hud_bytes, 0);
                self.hud_static.fill(0);
                self.bgra = std::mem::take(&mut self.hud_static);
                paint_static(self);
                self.hud_static = std::mem::take(&mut self.bgra);
                self.hud_static_key = static_key;
            }

            self.hud_cache.resize(hud_bytes, 0);
            self.hud_cache.copy_from_slice(&self.hud_static);
            self.bgra = std::mem::take(&mut self.hud_cache);
            paint_dynamic(self);
            self.hud_cache = std::mem::take(&mut self.bgra);
            self.hud_cache_key = full_key;
            self.hud_height = hud_h;

            self.bgra = orig_bgra;
            self.height = orig_h;
        }

        // Composite cached HUD layer over top `hud_h` rows of `bgra` with opaque fast-path.
        let dst_slice = &mut self.bgra[..hud_bytes];
        for (dst, src) in dst_slice.as_chunks_mut::<4>().0.iter_mut().zip(self.hud_cache.as_chunks::<4>().0) {
            let sa = src[3];
            if sa == 0 {
                continue;
            }
            if sa == 255 {
                *dst = *src;
            } else {
                let a = u32::from(sa);
                let inv_a = 255 - a;
                dst[0] = div255(u32::from(src[0]) * a + u32::from(dst[0]) * inv_a);
                dst[1] = div255(u32::from(src[1]) * a + u32::from(dst[1]) * inv_a);
                dst[2] = div255(u32::from(src[2]) * a + u32::from(dst[2]) * inv_a);
                dst[3] = 255;
            }
        }
    }

    /// Returns `true` if the static sky + field cache already matches `key`.
    #[inline]
    pub(crate) fn has_static_base(&self, key: u64) -> bool {
        key != 0 && self.static_base_key == key && self.static_sky.len() == self.bgra.len()
    }

    /// Saves the current `bgra` contents as the cached static sky gradient.
    pub(crate) fn capture_static_sky(&mut self) {
        self.static_sky.resize(self.bgra.len(), 0);
        self.static_sky.copy_from_slice(&self.bgra);
    }

    /// Clears `bgra` to transparent black (`alpha = 0`) prior to rendering the static field layer.
    pub(crate) fn clear_transparent(&mut self) {
        self.bgra.fill(0);
    }

    /// Saves the current `bgra` contents as the cached static field layer and computes per-row spans.
    pub(crate) fn capture_static_field(&mut self, key: u64) {
        let w = self.width as usize;
        let h = self.height as usize;
        let row_bytes = w * 4;
        self.static_field.resize(self.bgra.len(), 0);
        self.static_field.copy_from_slice(&self.bgra);
        self.field_spans.clear();
        self.field_spans.reserve(h);
        for y in 0..h {
            let row = &self.static_field[y * row_bytes..(y + 1) * row_bytes];
            let mut first = None;
            let mut last = 0usize;
            for (x, px) in row.as_chunks::<4>().0.iter().enumerate() {
                if px[3] != 0 {
                    if first.is_none() {
                        first = Some(x);
                    }
                    last = x + 1;
                }
            }
            if let Some(x0) = first {
                self.field_spans.push((x0 * 4, last * 4));
            } else {
                self.field_spans.push((0, 0));
            }
        }
        self.static_base_key = key;
    }

    /// Restores the cached static sky gradient into `bgra` via a single `memcpy`.
    #[inline]
    pub(crate) fn blit_static_sky(&mut self) {
        self.bgra.copy_from_slice(&self.static_sky);
    }

    /// Copies only the pre-rendered static field spans onto `bgra` (preserving animated sky outside the field).
    #[inline]
    pub(crate) fn blit_static_field(&mut self) {
        let row_bytes = (self.width as usize) * 4;
        for (y, &(b0, b1)) in self.field_spans.iter().enumerate() {
            if b0 < b1 {
                let off = y * row_bytes;
                self.bgra[off + b0..off + b1].copy_from_slice(&self.static_field[off + b0..off + b1]);
            }
        }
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

    /// Fills the framebuffer with a bilinear 4-corner diagonal gradient (`_default_umiguri_new` sky).
    pub fn clear_corner_gradient(&mut self, tl: [u8; 3], tr: [u8; 3], bl: [u8; 3], br: [u8; 3]) {
        let w = self.width as usize;
        let h = self.height as usize;
        let inv_w = 1.0 / w.saturating_sub(1).max(1) as f32;
        let inv_h = 1.0 / h.saturating_sub(1).max(1) as f32;
        let row_bytes = w * 4;
        for (y, row) in self.bgra.chunks_exact_mut(row_bytes).enumerate() {
            let ty = y as f32 * inv_h;
            let s_y = 1.0 - ty;
            let lr = f32::from(tl[0]) * s_y + f32::from(bl[0]) * ty;
            let lg = f32::from(tl[1]) * s_y + f32::from(bl[1]) * ty;
            let lb = f32::from(tl[2]) * s_y + f32::from(bl[2]) * ty;
            let rr = f32::from(tr[0]) * s_y + f32::from(br[0]) * ty;
            let rg = f32::from(tr[1]) * s_y + f32::from(br[1]) * ty;
            let rb = f32::from(tr[2]) * s_y + f32::from(br[2]) * ty;
            for (x, dst) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let tx = x as f32 * inv_w;
                let s_x = 1.0 - tx;
                dst[0] = (lb * s_x + rb * tx) as u8;
                dst[1] = (lg * s_x + rg * tx) as u8;
                dst[2] = (lr * s_x + rr * tx) as u8;
                dst[3] = 255;
            }
        }
    }

    /// Draws one of UMIGURI's 8 pulsing `bg_plates` with a vertical alpha gradient, skipping static field pixels.
    pub fn fill_2d_plate_sky(&mut self, y0: i32, y1: i32, rgb: [u8; 3], top_alpha: f32, bot_alpha: f32) {
        let min_y = y0.clamp(0, self.height as i32) as usize;
        let max_y = y1.clamp(0, self.height as i32) as usize;
        if min_y >= max_y || (top_alpha <= 0.002 && bot_alpha <= 0.002) {
            return;
        }
        let row_bytes = (self.width as usize) * 4;
        let span_y = (y1 - y0).max(1) as f32;
        for y in min_y..max_y {
            let t = ((y as i32 - y0) as f32 / span_y).clamp(0.0, 1.0);
            let a = ((top_alpha + (bot_alpha - top_alpha) * t).clamp(0.0, 1.0) * 255.0) as u32;
            if a == 0 {
                continue;
            }
            let inv_a = 255 - a;
            let blue_a = u32::from(rgb[2]) * a;
            let green_a = u32::from(rgb[1]) * a;
            let red_a = u32::from(rgb[0]) * a;
            let off = y * row_bytes;
            let (b0, b1) = self.field_spans.get(y).copied().unwrap_or((0, 0));
            if b0 < b1 {
                for dst in self.bgra[off..off + b0].as_chunks_mut::<4>().0 {
                    dst[0] = div255(blue_a + u32::from(dst[0]) * inv_a);
                    dst[1] = div255(green_a + u32::from(dst[1]) * inv_a);
                    dst[2] = div255(red_a + u32::from(dst[2]) * inv_a);
                }
                for dst in self.bgra[off + b1..off + row_bytes].as_chunks_mut::<4>().0 {
                    dst[0] = div255(blue_a + u32::from(dst[0]) * inv_a);
                    dst[1] = div255(green_a + u32::from(dst[1]) * inv_a);
                    dst[2] = div255(red_a + u32::from(dst[2]) * inv_a);
                }
            } else {
                for dst in self.bgra[off..off + row_bytes].as_chunks_mut::<4>().0 {
                    dst[0] = div255(blue_a + u32::from(dst[0]) * inv_a);
                    dst[1] = div255(green_a + u32::from(dst[1]) * inv_a);
                    dst[2] = div255(red_a + u32::from(dst[2]) * inv_a);
                }
            }
        }
    }

    /// Fills the framebuffer with a vertical 2D RGBA gradient (used for UMIGURI's `_default_umiguri_new` sky).
    pub fn clear_vertical_gradient(&mut self, top: [u8; 3], mid: [u8; 3], bottom: [u8; 3], mid_y: f32) {
        let w = self.width as usize;
        let h = self.height as usize;
        let inv_h = 1.0 / h.max(1) as f32;
        let row_bytes = w * 4;
        for (y, row) in self.bgra.chunks_exact_mut(row_bytes).enumerate() {
            let t = y as f32 * inv_h;
            let (a, b, u) = if t < mid_y {
                (top, mid, (t / mid_y.max(1e-4)).clamp(0.0, 1.0))
            } else {
                (mid, bottom, ((t - mid_y) / (1.0 - mid_y).max(1e-4)).clamp(0.0, 1.0))
            };
            let r = (f32::from(a[0]) * (1.0 - u) + f32::from(b[0]) * u) as u8;
            let g = (f32::from(a[1]) * (1.0 - u) + f32::from(b[1]) * u) as u8;
            let bl = (f32::from(a[2]) * (1.0 - u) + f32::from(b[2]) * u) as u8;
            let px = [bl, g, r, 255];
            for dst in row.as_chunks_mut::<4>().0 {
                dst.copy_from_slice(&px);
            }
        }
    }

    /// Draws a 2D translucent horizontal band (used for `_default_umiguri_new` animated purple bands),
    /// skipping pixels that will be overwritten by the opaque static field.
    pub fn fill_2d_rect_sky(&mut self, y0: i32, y1: i32, rgba: [u8; 4]) {
        let min_y = y0.clamp(0, self.height as i32) as usize;
        let max_y = y1.clamp(0, self.height as i32) as usize;
        if min_y >= max_y || rgba[3] == 0 {
            return;
        }
        let row_bytes = (self.width as usize) * 4;
        let a = u32::from(rgba[3]);
        let inv_a = 255 - a;
        let blue_a = u32::from(rgba[2]) * a;
        let green_a = u32::from(rgba[1]) * a;
        let red_a = u32::from(rgba[0]) * a;
        for y in min_y..max_y {
            let off = y * row_bytes;
            let (b0, b1) = self.field_spans.get(y).copied().unwrap_or((0, 0));
            if b0 < b1 {
                for dst in self.bgra[off..off + b0].as_chunks_mut::<4>().0 {
                    dst[0] = div255(blue_a + u32::from(dst[0]) * inv_a);
                    dst[1] = div255(green_a + u32::from(dst[1]) * inv_a);
                    dst[2] = div255(red_a + u32::from(dst[2]) * inv_a);
                }
                for dst in self.bgra[off + b1..off + row_bytes].as_chunks_mut::<4>().0 {
                    dst[0] = div255(blue_a + u32::from(dst[0]) * inv_a);
                    dst[1] = div255(green_a + u32::from(dst[1]) * inv_a);
                    dst[2] = div255(red_a + u32::from(dst[2]) * inv_a);
                }
            } else {
                for dst in self.bgra[off..off + row_bytes].as_chunks_mut::<4>().0 {
                    dst[0] = div255(blue_a + u32::from(dst[0]) * inv_a);
                    dst[1] = div255(green_a + u32::from(dst[1]) * inv_a);
                    dst[2] = div255(red_a + u32::from(dst[2]) * inv_a);
                }
            }
        }
    }

    /// Draws a 2D translucent rectangle.
    pub fn fill_2d_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rgba: [u8; 4], blend: BlendMode) {
        let min_x = x0.clamp(0, self.width as i32) as usize;
        let max_x = x1.clamp(0, self.width as i32) as usize;
        let min_y = y0.clamp(0, self.height as i32) as usize;
        let max_y = y1.clamp(0, self.height as i32) as usize;
        if min_x >= max_x || min_y >= max_y || rgba[3] == 0 {
            return;
        }
        let w = self.width as usize;
        let a = u32::from(rgba[3]);
        let inv_a = 255 - a;
        let blue_a = u32::from(rgba[2]) * a;
        let green_a = u32::from(rgba[1]) * a;
        let red_a = u32::from(rgba[0]) * a;
        match blend {
            BlendMode::Alpha if a == 255 => {
                let px = [rgba[2], rgba[1], rgba[0], 255];
                for y in min_y..max_y {
                    let start = (y * w + min_x) * 4;
                    let end = (y * w + max_x) * 4;
                    for dst in self.bgra[start..end].as_chunks_mut::<4>().0 {
                        *dst = px;
                    }
                }
            }
            BlendMode::Alpha => {
                for y in min_y..max_y {
                    let start = (y * w + min_x) * 4;
                    let end = (y * w + max_x) * 4;
                    for dst in self.bgra[start..end].as_chunks_mut::<4>().0 {
                        dst[0] = div255(blue_a + u32::from(dst[0]) * inv_a);
                        dst[1] = div255(green_a + u32::from(dst[1]) * inv_a);
                        dst[2] = div255(red_a + u32::from(dst[2]) * inv_a);
                        dst[3] = 255;
                    }
                }
            }
            BlendMode::Additive => {
                let ba = div255_u32(blue_a);
                let ga = div255_u32(green_a);
                let ra = div255_u32(red_a);
                for y in min_y..max_y {
                    let start = (y * w + min_x) * 4;
                    let end = (y * w + max_x) * 4;
                    for dst in self.bgra[start..end].as_chunks_mut::<4>().0 {
                        dst[0] = (u32::from(dst[0]) + ba).min(255) as u8;
                        dst[1] = (u32::from(dst[1]) + ga).min(255) as u8;
                        dst[2] = (u32::from(dst[2]) + ra).min(255) as u8;
                        dst[3] = 255;
                    }
                }
            }
        }
    }

    /// Blits a 2D texture sub-rectangle `src = (sx, sy, sw, sh)` (in texels) into destination
    /// rectangle `dst = (dx, dy, dw, dh)` (in framebuffer pixels) using fast fixed-point sampling.
    pub fn blit_2d_sprite(
        &mut self,
        tex: &Texture,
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
        let fb_w = self.width as i32;
        let fb_h = self.height as i32;
        let min_x = (dx.floor() as i32).clamp(0, fb_w);
        let max_x = ((dx + dw).ceil() as i32).clamp(0, fb_w);
        let min_y = (dy.floor() as i32).clamp(0, fb_h);
        let max_y = ((dy + dh).ceil() as i32).clamp(0, fb_h);
        if min_x >= max_x || min_y >= max_y {
            return;
        }

        let tex_w = tex.width as usize;
        let tex_pixels = tex.rgba.as_chunks::<4>().0;
        let x_min_i = (sx.floor() as i32).clamp(0, tex.width as i32 - 1);
        let x_max_i = ((sx + sw - 1.0).ceil() as i32).clamp(x_min_i, tex.width as i32 - 1);
        let y_min_i = (sy.floor() as i32).clamp(0, tex.height as i32 - 1);
        let y_max_i = ((sy + sh - 1.0).ceil() as i32).clamp(y_min_i, tex.height as i32 - 1);

        let step_col_fp = ((sw / dw) * 65536.0) as i32;
        let step_row_fp = ((sh / dh) * 65536.0) as i32;
        let start_col_fp = ((sx + (min_x as f32 + 0.5 - dx) * (sw / dw)) * 65536.0) as i32;
        let mut cur_row_fp = ((sy + (min_y as f32 + 0.5 - dy) * (sh / dh)) * 65536.0) as i32;

        let tr = (tint[0].clamp(0.0, 1.0) * 255.0).round() as u32;
        let tg = (tint[1].clamp(0.0, 1.0) * 255.0).round() as u32;
        let tb = (tint[2].clamp(0.0, 1.0) * 255.0).round() as u32;
        let ta = (tint[3].clamp(0.0, 1.0) * 255.0).round() as u32;
        let untinted = tr == 255 && tg == 255 && tb == 255 && ta == 255;

        let stride = self.width as usize;
        let dst_pixels = self.bgra.as_chunks_mut::<4>().0;
        for y in min_y..max_y {
            let ty = (cur_row_fp >> 16).clamp(y_min_i, y_max_i) as usize;
            cur_row_fp = cur_row_fp.wrapping_add(step_row_fp);
            let tex_row = &tex_pixels[ty * tex_w..];
            let dst_row = &mut dst_pixels[(y as usize) * stride + min_x as usize..(y as usize) * stride + max_x as usize];
            let mut cur_col_fp = start_col_fp;
            if untinted && blend == BlendMode::Alpha {
                for dst in dst_row {
                    let tx = (cur_col_fp >> 16).clamp(x_min_i, x_max_i) as usize;
                    cur_col_fp = cur_col_fp.wrapping_add(step_col_fp);
                    let px = tex_row[tx];
                    let sa = px[3];
                    if sa == 0 {
                        continue;
                    }
                    if sa == 255 {
                        *dst = [px[2], px[1], px[0], 255];
                    } else {
                        let a = u32::from(sa);
                        let inv_a = 255 - a;
                        dst[0] = div255(u32::from(px[2]) * a + u32::from(dst[0]) * inv_a);
                        dst[1] = div255(u32::from(px[1]) * a + u32::from(dst[1]) * inv_a);
                        dst[2] = div255(u32::from(px[0]) * a + u32::from(dst[2]) * inv_a);
                        dst[3] = 255;
                    }
                }
            } else {
                for dst in dst_row {
                    let tx = (cur_col_fp >> 16).clamp(x_min_i, x_max_i) as usize;
                    cur_col_fp = cur_col_fp.wrapping_add(step_col_fp);
                    let px = tex_row[tx];
                    let sa = if untinted {
                        u32::from(px[3])
                    } else {
                        div255_u32(u32::from(px[3]) * ta)
                    };
                    if sa == 0 {
                        continue;
                    }
                    let (sr, sg, sb) = if untinted {
                        (u32::from(px[0]), u32::from(px[1]), u32::from(px[2]))
                    } else {
                        (
                            div255_u32(u32::from(px[0]) * tr),
                            div255_u32(u32::from(px[1]) * tg),
                            div255_u32(u32::from(px[2]) * tb),
                        )
                    };
                    blend_fast(dst, sr, sg, sb, sa, blend);
                }
            }
        }
    }

    /// Draws a 3D textured quad (`[v0, v1, v2, v3]` in winding order `0-1-2`, `0-2-3`),
    /// transforming the 4 shared vertices once and skipping clipping when all 4 are in front of `NEAR_W`.
    pub fn draw_quad_textured(
        &mut self,
        quad: [Vertex; 4],
        tex: &'static Texture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        self.draw_quad_textured_inner(quad, tex, wrap, blend, tint, false);
    }

    /// Draws a 3D textured quad with mip-selected bilinear filtering (used for cached static field/wall passes).
    pub fn draw_quad_textured_bilinear(
        &mut self,
        quad: [Vertex; 4],
        tex: &'static Texture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        self.draw_quad_textured_inner(quad, tex, wrap, blend, tint, true);
    }

    fn draw_quad_textured_inner(
        &mut self,
        quad: [Vertex; 4],
        tex: &'static Texture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
        bilinear: bool,
    ) {
        if tint[3] <= 0.001 {
            return;
        }
        let c0 = self.to_clip(quad[0]);
        let c1 = self.to_clip(quad[1]);
        let c2 = self.to_clip(quad[2]);
        let c3 = self.to_clip(quad[3]);
        let kind = TriKind::Textured { tex, wrap, tint, bilinear };
        if c0.clip[3] >= 1.0 && c1.clip[3] >= 1.0 && c2.clip[3] >= 1.0 && c3.clip[3] >= 1.0 {
            self.submit_tri(c0, c1, c2, blend, kind);
            self.submit_tri(c0, c2, c3, blend, kind);
        } else {
            let mut clipped = [c0; 6];
            let n0 = clip_near_plane(&[c0, c1, c2], &mut clipped);
            for i in 1..n0.saturating_sub(1) {
                self.submit_tri(clipped[0], clipped[i], clipped[i + 1], blend, kind);
            }
            let n1 = clip_near_plane(&[c0, c2, c3], &mut clipped);
            for i in 1..n1.saturating_sub(1) {
                self.submit_tri(clipped[0], clipped[i], clipped[i + 1], blend, kind);
            }
        }
    }

    /// Draws a 3D untextured solid/vertex-colored quad (`[v0, v1, v2, v3]`).
    pub fn draw_quad_solid(&mut self, quad: [Vertex; 4], blend: BlendMode) {
        let c0 = self.to_clip(quad[0]);
        let c1 = self.to_clip(quad[1]);
        let c2 = self.to_clip(quad[2]);
        let c3 = self.to_clip(quad[3]);
        if c0.clip[3] >= 1.0 && c1.clip[3] >= 1.0 && c2.clip[3] >= 1.0 && c3.clip[3] >= 1.0 {
            self.submit_tri(c0, c1, c2, blend, TriKind::Solid);
            self.submit_tri(c0, c2, c3, blend, TriKind::Solid);
        } else {
            let mut clipped = [c0; 6];
            let n0 = clip_near_plane(&[c0, c1, c2], &mut clipped);
            for i in 1..n0.saturating_sub(1) {
                self.submit_tri(clipped[0], clipped[i], clipped[i + 1], blend, TriKind::Solid);
            }
            let n1 = clip_near_plane(&[c0, c2, c3], &mut clipped);
            for i in 1..n1.saturating_sub(1) {
                self.submit_tri(clipped[0], clipped[i], clipped[i + 1], blend, TriKind::Solid);
            }
        }
    }

    /// Draws a single 3D textured triangle with near-plane clipping and perspective-correct UVs.
    pub fn draw_tri_textured(
        &mut self,
        tri: [Vertex; 3],
        tex: &'static Texture,
        wrap: (WrapMode, WrapMode),
        blend: BlendMode,
        tint: [f32; 4],
    ) {
        if tint[3] <= 0.001 {
            return;
        }
        let cv = [
            self.to_clip(tri[0]),
            self.to_clip(tri[1]),
            self.to_clip(tri[2]),
        ];
        let mut clipped = [cv[0]; 6];
        let count = clip_near_plane(&cv, &mut clipped);
        for i in 1..count.saturating_sub(1) {
            self.submit_tri(
                clipped[0],
                clipped[i],
                clipped[i + 1],
                blend,
                TriKind::Textured { tex, wrap, tint, bilinear: false },
            );
        }
    }

    /// Draws a single 3D untextured triangle with near-plane clipping and vertex color interpolation.
    pub fn draw_tri_solid(&mut self, tri: [Vertex; 3], blend: BlendMode) {
        let cv = [
            self.to_clip(tri[0]),
            self.to_clip(tri[1]),
            self.to_clip(tri[2]),
        ];
        let mut clipped = [cv[0]; 6];
        let count = clip_near_plane(&cv, &mut clipped);
        for i in 1..count.saturating_sub(1) {
            self.submit_tri(clipped[0], clipped[i], clipped[i + 1], blend, TriKind::Solid);
        }
    }

    #[inline]
    fn submit_tri(&mut self, a: ClipVert, b: ClipVert, c: ClipVert, blend: BlendMode, kind: TriKind) {
        let wf = self.width as f32;
        let hf = self.height as f32;
        let mut verts = [
            project_vert(a, wf, hf),
            project_vert(b, wf, hf),
            project_vert(c, wf, hf),
        ];
        if verts[0].y > verts[1].y {
            verts.swap(0, 1);
        }
        if verts[1].y > verts[2].y {
            verts.swap(1, 2);
        }
        if verts[0].y > verts[1].y {
            verts.swap(0, 1);
        }
        let [v0, v1, v2] = verts;
        if v2.y < 0.0 || v0.y >= hf {
            return;
        }
        let tri_min_x = v0.x.min(v1.x).min(v2.x);
        let tri_max_x = v0.x.max(v1.x).max(v2.x);
        if tri_max_x < 0.0 || tri_min_x >= wf {
            return;
        }
        let det = (v1.x - v0.x) * (v2.y - v0.y) - (v2.x - v0.x) * (v1.y - v0.y);
        if det.abs() < 1e-4 {
            return;
        }
        let min_y = (v0.y - 0.5).ceil().max(0.0) as i32;
        let max_y = (v2.y - 0.5).floor().min(hf - 1.0) as i32;
        if min_y > max_y {
            return;
        }
        let tri = PreparedTri { v0, v1, v2, min_y, max_y, inv_det: 1.0 / det, blend, kind };
        if self.batching {
            self.tri_queue.push(tri);
        } else {
            raster_prepared(&mut self.bgra, self.width, 0, self.height as i32, tri);
        }
    }

    /// Draws an analytically anti-aliased perspective field divider line ribbon (`J.Uo`) from
    /// `z_far` (`v = 0.0`) to `z_near` (`v = 1.0`) along `x_world ± hw_world`, preventing sub-pixel
    /// dropout when the projected line width narrows below 1 px near the horizon.
    #[expect(clippy::similar_names, reason = "far/near left/right corner coordinates")]
    pub fn draw_field_line_aa(
        &mut self,
        x_world: f32,
        hw_world: f32,
        z_far: f32,
        z_near: f32,
        tex: &Texture,
    ) {
        let wf = self.width as f32;
        let hf = self.height as f32;
        let c_fl = self.mul_mvp([x_world - hw_world, 0.0, z_far]);
        let c_fr = self.mul_mvp([x_world + hw_world, 0.0, z_far]);
        let c_nl = self.mul_mvp([x_world - hw_world, 0.0, z_near]);
        let c_nr = self.mul_mvp([x_world + hw_world, 0.0, z_near]);
        if c_fl[3] <= 0.1 || c_fr[3] <= 0.1 || c_nl[3] <= 0.1 || c_nr[3] <= 0.1 {
            return;
        }
        let proj = |c: [f32; 4]| -> (f32, f32, f32) {
            let iw = 1.0 / c[3];
            ((c[0] * iw * 0.5 + 0.5) * wf, (0.5 - c[1] * iw * 0.5) * hf, iw)
        };
        let (x_fl, y_far, iw_far) = proj(c_fl);
        let (x_fr, _, _) = proj(c_fr);
        let (x_nl, y_near, iw_near) = proj(c_nl);
        let (x_nr, _, _) = proj(c_nr);

        let y_lo = y_far.min(y_near);
        let y_hi = y_far.max(y_near);
        let dy = y_near - y_far;
        if dy.abs() < 1e-4 {
            return;
        }
        let inv_dy = 1.0 / dy;
        let min_y = (y_lo.floor() as i32).clamp(0, self.height as i32 - 1);
        let max_y = (y_hi.ceil() as i32).clamp(0, self.height as i32 - 1);
        let max_x_i = self.width as i32 - 1;
        let stride = self.width as usize;

        for py in min_y..=max_y {
            let fy = py as f32 + 0.5;
            let t = ((fy - y_far) * inv_dy).clamp(0.0, 1.0);
            let xl = x_fl + (x_nl - x_fl) * t;
            let xr = x_fr + (x_nr - x_fr) * t;
            let (left, right) = if xl <= xr { (xl, xr) } else { (xr, xl) };
            let w_px = (right - left).max(0.0);
            let xc = f32::midpoint(left, right);
            let iw = iw_far + (iw_near - iw_far) * t;
            // Perspective-correct `v` (`v = 0` at `z_far`, `v = 1` at `z_near`).
            let v = if iw > 1e-7 { ((iw_near * t) / iw).clamp(0.0, 1.0) } else { t };

            let row_off = (py as usize) * stride;
            if w_px >= 1.5 {
                let x0 = (left.floor() as i32).clamp(0, max_x_i);
                let x1 = (right.ceil() as i32).clamp(0, max_x_i);
                for px in x0..=x1 {
                    let pxf = px as f32;
                    let cov = ((pxf + 1.0).min(right) - pxf.max(left)).clamp(0.0, 1.0);
                    if cov <= 0.001 {
                        continue;
                    }
                    let u = ((pxf + 0.5 - left) / w_px).clamp(0.0, 1.0);
                    let sample = tex.sample_bilinear(u, v, WrapMode::Clamp, WrapMode::Clamp);
                    let alpha = (f32::from(sample[3]) * cov).round() as u32;
                    if alpha == 0 {
                        continue;
                    }
                    let off = (row_off + px as usize) * 4;
                    blend_fast(
                        &mut self.bgra[off..off + 4],
                        u32::from(sample[0]),
                        u32::from(sample[1]),
                        u32::from(sample[2]),
                        alpha,
                        BlendMode::Alpha,
                    );
                }
            } else {
                // Sub-pixel AA footprint: preserves continuous symmetric coverage even when `xc` falls
                // on an exact integer pixel boundary (e.g., `xc = 480.0` at 960x540).
                let r = (0.5 * w_px).max(0.65);
                let scale = (w_px / (2.0 * r)).clamp(0.22, 1.0);
                let sample = tex.sample_bilinear(0.5, v, WrapMode::Clamp, WrapMode::Clamp);
                if sample[3] == 0 {
                    continue;
                }
                let x0 = ((xc - r).floor() as i32).clamp(0, max_x_i);
                let x1 = ((xc + r).ceil() as i32).clamp(0, max_x_i);
                for px in x0..=x1 {
                    let pxf = px as f32;
                    let cov = ((pxf + 1.0).min(xc + r) - pxf.max(xc - r)).clamp(0.0, 1.0) * scale;
                    let alpha = (f32::from(sample[3]) * cov).round() as u32;
                    if alpha == 0 {
                        continue;
                    }
                    let off = (row_off + px as usize) * 4;
                    blend_fast(
                        &mut self.bgra[off..off + 4],
                        u32::from(sample[0]),
                        u32::from(sample[1]),
                        u32::from(sample[2]),
                        alpha,
                        BlendMode::Alpha,
                    );
                }
            }
        }
    }

    /// Draws a crisp 1 px vertically anti-aliased 3D horizontal line across `[-half_x, +half_x]`
    /// at `(y = 0, z = z_world)` with symmetric `edge_c -> mid_c -> edge_c` color gradient (UMIGURI `k.Dl`).
    pub fn draw_3d_hline_aa(&mut self, half_x: f32, z_world: f32, edge_c: [f32; 4], mid_c: [f32; 4]) {
        let Some([x_left, sy]) = self.project_point([-half_x, 0.0, z_world]) else { return };
        let Some([x_right, _]) = self.project_point([half_x, 0.0, z_world]) else { return };
        let y_f = sy - 0.5;
        let y0 = y_f.floor() as i32;
        let frac = (y_f - y0 as f32).clamp(0.0, 1.0);
        let h_i = self.height as i32;
        let w_i = self.width as i32;
        let min_x = (x_left.floor() as i32).clamp(0, w_i - 1);
        let max_x = (x_right.ceil() as i32).clamp(0, w_i - 1);
        if min_x > max_x {
            return;
        }
        let span = (x_right - x_left).max(1.0);
        let center_x = f32::midpoint(x_left, x_right);
        let inv_half = 2.0 / span;
        let stride = self.width as usize;

        for (py, wy) in [(y0, 1.0 - frac), (y0 + 1, frac)] {
            if py < 0 || py >= h_i || wy <= 0.004 {
                continue;
            }
            let row_off = (py as usize) * stride;
            for px in min_x..=max_x {
                let pxf = px as f32;
                let wx = ((pxf + 1.0).min(x_right) - pxf.max(x_left)).clamp(0.0, 1.0);
                let cov = wx * wy;
                if cov <= 0.004 {
                    continue;
                }
                let t = (1.0 - (pxf + 0.5 - center_x).abs() * inv_half).clamp(0.0, 1.0);
                let r = ((edge_c[0] + (mid_c[0] - edge_c[0]) * t) * 255.0).clamp(0.0, 255.0) as u32;
                let g = ((edge_c[1] + (mid_c[1] - edge_c[1]) * t) * 255.0).clamp(0.0, 255.0) as u32;
                let b = ((edge_c[2] + (mid_c[2] - edge_c[2]) * t) * 255.0).clamp(0.0, 255.0) as u32;
                let a = ((edge_c[3] + (mid_c[3] - edge_c[3]) * t) * cov * 255.0).clamp(0.0, 255.0) as u32;
                if a == 0 {
                    continue;
                }
                let off = (row_off + px as usize) * 4;
                blend_fast(&mut self.bgra[off..off + 4], r, g, b, a, BlendMode::Alpha);
            }
        }
    }

    /// Projects a world-space point into framebuffer pixel coordinates `(x, y)` if in front of camera.
    #[must_use]
    pub fn project_point(&self, pos: [f32; 3]) -> Option<[f32; 2]> {
        let c = self.mul_mvp(pos);
        if c[3] <= 0.1 {
            return None;
        }
        let inv_w = 1.0 / c[3];
        let sx = (c[0] * inv_w * 0.5 + 0.5) * self.width as f32;
        let sy = (0.5 - c[1] * inv_w * 0.5) * self.height as f32;
        Some([sx, sy])
    }

    /// Converts the current BGRA8 framebuffer into a [`gpui::RenderImage`] ready for `window.paint_image`.
    ///
    /// # Panics
    ///
    /// Never panics in practice because `self.bgra` is always sized to `width * height * 4`.
    #[must_use]
    pub fn to_render_image(&self) -> Arc<RenderImage> {
        let img = RgbaImage::from_raw(self.width, self.height, self.bgra.clone())
            .expect("framebuffer byte length matches width * height * 4");
        Arc::new(RenderImage::new(vec![Frame::new(img)]))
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

#[inline]
fn raster_prepared(band_bgra: &mut [u8], width: u32, band_y0: i32, band_y1: i32, tri: PreparedTri) {
    match tri.kind {
        TriKind::Textured { tex, wrap, tint, bilinear } => {
            raster_prepared_textured(band_bgra, width, band_y0, band_y1, tri, tex, wrap, tint, bilinear);
        }
        TriKind::Solid => {
            raster_prepared_solid(band_bgra, width, band_y0, band_y1, tri);
        }
    }
}

/// Fast IEEE-754 `floor(log2(rho))` for mipmap LOD selection (`rho >= 1.0`).
#[inline]
fn fast_mip_lod(rho: f32, max_lod: usize) -> usize {
    if rho <= 1.5 || max_lod == 0 {
        0
    } else {
        let exp = (rho.to_bits() >> 23) & 0xff;
        (exp.saturating_sub(127) as usize).min(max_lod)
    }
}

#[expect(clippy::too_many_arguments, reason = "internal scanline triangle rasterizer")]
#[expect(clippy::too_many_lines, clippy::similar_names, reason = "specialized fast paths for scanline textured rasterization")]
fn raster_prepared_textured(
    band_bgra: &mut [u8],
    width: u32,
    band_y0: i32,
    band_y1: i32,
    tri: PreparedTri,
    tex: &Texture,
    wrap: (WrapMode, WrapMode),
    tint: [f32; 4],
    bilinear: bool,
) {
    let PreparedTri { v0, v1, v2, min_y, max_y, inv_det, blend, .. } = tri;
    let y_lo = min_y.max(band_y0);
    let y_hi = max_y.min(band_y1 - 1);
    if y_lo > y_hi {
        return;
    }

    // Plane gradients for perspective-correct attributes: iw, u*iw, v*iw.
    let (diw_dx, diw_dy) = plane_grads(v0, v1, v2, v0.iw, v1.iw, v2.iw, inv_det);
    let (duw_dx, duw_dy) = plane_grads(v0, v1, v2, v0.uw, v1.uw, v2.uw, inv_det);
    let (dvw_dx, dvw_dy) = plane_grads(v0, v1, v2, v0.vw, v1.vw, v2.vw, inv_det);

    let uniform_color = color_eq(v0.color, v1.color) && color_eq(v0.color, v2.color);
    let (dr_dx, dr_dy, dg_dx, dg_dy, db_dx, db_dy, da_dx, da_dy) = if uniform_color {
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
    } else {
        let (drx, dry) = plane_grads(v0, v1, v2, v0.color[0] * tint[0] * v0.iw, v1.color[0] * tint[0] * v1.iw, v2.color[0] * tint[0] * v2.iw, inv_det);
        let (dgx, dgy) = plane_grads(v0, v1, v2, v0.color[1] * tint[1] * v0.iw, v1.color[1] * tint[1] * v1.iw, v2.color[1] * tint[1] * v2.iw, inv_det);
        let (dbx, dby) = plane_grads(v0, v1, v2, v0.color[2] * tint[2] * v0.iw, v1.color[2] * tint[2] * v1.iw, v2.color[2] * tint[2] * v2.iw, inv_det);
        let (dax, day) = plane_grads(v0, v1, v2, v0.color[3] * tint[3] * v0.iw, v1.color[3] * tint[3] * v1.iw, v2.color[3] * tint[3] * v2.iw, inv_det);
        (drx, dry, dgx, dgy, dbx, dby, dax, day)
    };

    // Precompute fixed-point uniform color modulation (scale 256 = 1.0).
    let ur = ((v0.color[0] * tint[0]).clamp(0.0, 2.5) * 256.0) as u32;
    let ug = ((v0.color[1] * tint[1]).clamp(0.0, 2.5) * 256.0) as u32;
    let ub = ((v0.color[2] * tint[2]).clamp(0.0, 2.5) * 256.0) as u32;
    let ua = ((v0.color[3] * tint[3]).clamp(0.0, 2.0) * 256.0) as u32;
    if uniform_color && ua == 0 {
        return;
    }
    let unit_rgb = uniform_color && ur == 256 && ug == 256 && ub == 256;
    let unit_alpha = uniform_color && ua == 256;

    let stride = width as usize;
    let max_x_bound = width as i32 - 1;
    let base_wf = tex.width as f32;
    let base_hf = tex.height as f32;
    // Cap mip LOD at 2 for clamped atlas textures (prevents gutter bleed across packed cells) and 4 for tiled/field textures.
    let clamp_both = wrap.0 == WrapMode::Clamp && wrap.1 == WrapMode::Clamp;
    let max_lod = if bilinear {
        tex.mips.len().min(4)
    } else if clamp_both {
        tex.mips.len().min(2)
    } else {
        tex.mips.len().min(3)
    };
    let const_w = diw_dx.abs() < 1e-8;

    let inv_dy02 = if (v2.y - v0.y).abs() > 1e-6 { 1.0 / (v2.y - v0.y) } else { 0.0 };
    let inv_dy01 = if (v1.y - v0.y).abs() > 1e-6 { 1.0 / (v1.y - v0.y) } else { 0.0 };
    let inv_dy12 = if (v2.y - v1.y).abs() > 1e-6 { 1.0 / (v2.y - v1.y) } else { 0.0 };

    for py in y_lo..=y_hi {
        let fy = py as f32 + 0.5;
        let xa = v0.x + (v2.x - v0.x) * ((fy - v0.y) * inv_dy02);
        let xb = if fy < v1.y {
            v0.x + (v1.x - v0.x) * ((fy - v0.y) * inv_dy01)
        } else {
            v1.x + (v2.x - v1.x) * ((fy - v1.y) * inv_dy12)
        };
        let (xl, xr) = if xa < xb { (xa, xb) } else { (xb, xa) };
        let x_start = (xl - 0.5).ceil().max(0.0) as i32;
        let x_end = (xr - 0.5).floor().min(max_x_bound as f32) as i32;
        if x_start > x_end {
            continue;
        }

        let dx0 = (x_start as f32 + 0.5) - v0.x;
        let dy0 = fy - v0.y;
        let mut iw = v0.iw + diw_dx * dx0 + diw_dy * dy0;
        let mut uw = v0.uw + duw_dx * dx0 + duw_dy * dy0;
        let mut vw = v0.vw + dvw_dx * dx0 + dvw_dy * dy0;

        let local_y = (py - band_y0) as usize;
        let row_start = (local_y * stride + x_start as usize) * 4;
        let row_end = (local_y * stride + x_end as usize + 1) * 4;
        let span = &mut band_bgra[row_start..row_end];

            // Fast path A: horizontal constant-W scanline + uniform vertex color (95%+ of UMIGURI pixels).
            if const_w && uniform_color {
                if iw <= 1e-7 {
                    continue;
                }
                let w = 1.0 / iw;
                let mut u = uw * w;
                let mut v = vw * w;
                let du = duw_dx * w;
                let dv = dvw_dx * w;
                // Select precomputed mipmap level once per scanline from horizontal/vertical texel footprint.
                let rho_x = (du * base_wf).abs();
                let rho_y = ((dvw_dy - v * diw_dy) * w * base_hf).abs();
                let lod = fast_mip_lod(rho_x.max(rho_y), max_lod);
                let (mip_w_u32, mip_h_u32, mip_rgba) = tex.mip_level(lod);
                let tex_w = mip_w_u32 as usize;
                let tex_h = mip_h_u32 as usize;
                let tex_wf = mip_w_u32 as f32;
                let tex_hf = mip_h_u32 as f32;
                let tex_w_max = (tex_w - 1) as i32;
                let tex_h_max = (tex_h - 1) as i32;
                let tex_pixels = mip_rgba.as_chunks::<4>().0;
                let repeat_pot = wrap.0 == WrapMode::Repeat
                    && wrap.1 == WrapMode::Repeat
                    && tex_w.is_power_of_two()
                    && tex_h.is_power_of_two();

                if bilinear && clamp_both {
                    // Bilinear sampling on the selected mipmap level (used for cached static playfield/wall).
                    let w_f_max = (tex_w - 1) as f32;
                    let h_f_max = (tex_h - 1) as f32;
                    for dst in span.as_chunks_mut::<4>().0 {
                        let fx = (u.clamp(0.0, 1.0) * tex_wf - 0.5).clamp(0.0, w_f_max);
                        let fy = (v.clamp(0.0, 1.0) * tex_hf - 0.5).clamp(0.0, h_f_max);
                        let x0 = fx as usize;
                        let y0 = fy as usize;
                        let x1 = (x0 + 1).min(tex_w - 1);
                        let y1 = (y0 + 1).min(tex_h - 1);
                        let tx = ((fx - x0 as f32) * 256.0) as u32;
                        let ty = ((fy - y0 as f32) * 256.0) as u32;
                        let itx = 256 - tx;
                        let ity = 256 - ty;
                        let p00 = tex_pixels[y0 * tex_w + x0];
                        let p10 = tex_pixels[y0 * tex_w + x1];
                        let p01 = tex_pixels[y1 * tex_w + x0];
                        let p11 = tex_pixels[y1 * tex_w + x1];
                        let lerp_ch = |ch: usize| -> u32 {
                            let top = u32::from(p00[ch]) * itx + u32::from(p10[ch]) * tx;
                            let bot = u32::from(p01[ch]) * itx + u32::from(p11[ch]) * tx;
                            (top * ity + bot * ty + 32768) >> 16
                        };
                        let sa_raw = lerp_ch(3);
                        u += du;
                        v += dv;
                        if sa_raw == 0 {
                            continue;
                        }
                        let alpha = if unit_alpha { sa_raw } else { ((sa_raw * ua) >> 8).min(255) };
                        if alpha == 0 {
                            continue;
                        }
                        let (sr, sg, sb) = if unit_rgb {
                            (lerp_ch(0), lerp_ch(1), lerp_ch(2))
                        } else {
                            (
                                ((lerp_ch(0) * ur) >> 8).min(255),
                                ((lerp_ch(1) * ug) >> 8).min(255),
                                ((lerp_ch(2) * ub) >> 8).min(255),
                            )
                        };
                        blend_fast(dst, sr, sg, sb, alpha, blend);
                    }
                } else if clamp_both {
                    // 16.16 fixed-point texel stepping — zero float-to-int conversions inside pixel loop.
                    let mut u_fp = (u * tex_wf * 65536.0) as i32;
                    let mut v_fp = (v * tex_hf * 65536.0) as i32;
                    let du_fp = (du * tex_wf * 65536.0) as i32;
                    let dv_fp = (dv * tex_hf * 65536.0) as i32;
                    match (blend, unit_rgb, unit_alpha) {
                        (BlendMode::Alpha, true, true) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = (u_fp >> 16).clamp(0, tex_w_max) as usize;
                                let ty = (v_fp >> 16).clamp(0, tex_h_max) as usize;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa = px[3];
                                if sa == 0 {
                                    continue;
                                }
                                if sa == 255 {
                                    *dst = [px[2], px[1], px[0], 255];
                                } else {
                                    let a = u32::from(sa);
                                    let inv_a = 255 - a;
                                    dst[0] = div255(u32::from(px[2]) * a + u32::from(dst[0]) * inv_a);
                                    dst[1] = div255(u32::from(px[1]) * a + u32::from(dst[1]) * inv_a);
                                    dst[2] = div255(u32::from(px[0]) * a + u32::from(dst[2]) * inv_a);
                                    dst[3] = 255;
                                }
                            }
                        }
                        (BlendMode::Alpha, true, false) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = (u_fp >> 16).clamp(0, tex_w_max) as usize;
                                let ty = (v_fp >> 16).clamp(0, tex_h_max) as usize;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa_raw = px[3];
                                if sa_raw == 0 {
                                    continue;
                                }
                                let alpha = ((u32::from(sa_raw) * ua) >> 8).min(255);
                                if alpha == 0 {
                                    continue;
                                }
                                let inv_a = 255 - alpha;
                                dst[0] = div255(u32::from(px[2]) * alpha + u32::from(dst[0]) * inv_a);
                                dst[1] = div255(u32::from(px[1]) * alpha + u32::from(dst[1]) * inv_a);
                                dst[2] = div255(u32::from(px[0]) * alpha + u32::from(dst[2]) * inv_a);
                                dst[3] = 255;
                            }
                        }
                        (BlendMode::Alpha, false, _) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = (u_fp >> 16).clamp(0, tex_w_max) as usize;
                                let ty = (v_fp >> 16).clamp(0, tex_h_max) as usize;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa_raw = px[3];
                                if sa_raw == 0 {
                                    continue;
                                }
                                let alpha = if unit_alpha { u32::from(sa_raw) } else { ((u32::from(sa_raw) * ua) >> 8).min(255) };
                                if alpha == 0 {
                                    continue;
                                }
                                let sr = ((u32::from(px[0]) * ur) >> 8).min(255);
                                let sg = ((u32::from(px[1]) * ug) >> 8).min(255);
                                let sb = ((u32::from(px[2]) * ub) >> 8).min(255);
                                let inv_a = 255 - alpha;
                                dst[0] = div255(sb * alpha + u32::from(dst[0]) * inv_a);
                                dst[1] = div255(sg * alpha + u32::from(dst[1]) * inv_a);
                                dst[2] = div255(sr * alpha + u32::from(dst[2]) * inv_a);
                                dst[3] = 255;
                            }
                        }
                        (BlendMode::Additive, true, true) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = (u_fp >> 16).clamp(0, tex_w_max) as usize;
                                let ty = (v_fp >> 16).clamp(0, tex_h_max) as usize;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let a = u32::from(px[3]);
                                if a == 0 {
                                    continue;
                                }
                                dst[0] = (u32::from(dst[0]) + div255_u32(u32::from(px[2]) * a)).min(255) as u8;
                                dst[1] = (u32::from(dst[1]) + div255_u32(u32::from(px[1]) * a)).min(255) as u8;
                                dst[2] = (u32::from(dst[2]) + div255_u32(u32::from(px[0]) * a)).min(255) as u8;
                                dst[3] = 255;
                            }
                        }
                        (BlendMode::Additive, true, false) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = (u_fp >> 16).clamp(0, tex_w_max) as usize;
                                let ty = (v_fp >> 16).clamp(0, tex_h_max) as usize;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa_raw = px[3];
                                if sa_raw == 0 {
                                    continue;
                                }
                                let alpha = ((u32::from(sa_raw) * ua) >> 8).min(255);
                                if alpha == 0 {
                                    continue;
                                }
                                dst[0] = (u32::from(dst[0]) + div255_u32(u32::from(px[2]) * alpha)).min(255) as u8;
                                dst[1] = (u32::from(dst[1]) + div255_u32(u32::from(px[1]) * alpha)).min(255) as u8;
                                dst[2] = (u32::from(dst[2]) + div255_u32(u32::from(px[0]) * alpha)).min(255) as u8;
                                dst[3] = 255;
                            }
                        }
                        (BlendMode::Additive, false, _) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = (u_fp >> 16).clamp(0, tex_w_max) as usize;
                                let ty = (v_fp >> 16).clamp(0, tex_h_max) as usize;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa_raw = px[3];
                                if sa_raw == 0 {
                                    continue;
                                }
                                let alpha = if unit_alpha { u32::from(sa_raw) } else { ((u32::from(sa_raw) * ua) >> 8).min(255) };
                                if alpha == 0 {
                                    continue;
                                }
                                let sr = ((u32::from(px[0]) * ur) >> 8).min(255);
                                let sg = ((u32::from(px[1]) * ug) >> 8).min(255);
                                let sb = ((u32::from(px[2]) * ub) >> 8).min(255);
                                dst[0] = (u32::from(dst[0]) + div255_u32(sb * alpha)).min(255) as u8;
                                dst[1] = (u32::from(dst[1]) + div255_u32(sg * alpha)).min(255) as u8;
                                dst[2] = (u32::from(dst[2]) + div255_u32(sr * alpha)).min(255) as u8;
                                dst[3] = 255;
                            }
                        }
                    }
                } else if repeat_pot {
                    // Power-of-two Repeat fast path: bitmask wrap + hoisted BlendMode/tint.
                    let w_mask = tex_w - 1;
                    let h_mask = tex_h - 1;
                    let mut u_fp = ((u - u.floor()) * tex_wf * 65536.0) as i32;
                    let mut v_fp = ((v - v.floor()) * tex_hf * 65536.0) as i32;
                    let du_fp = (du * tex_wf * 65536.0) as i32;
                    let dv_fp = (dv * tex_hf * 65536.0) as i32;
                    match (blend, unit_rgb) {
                        (BlendMode::Alpha, true) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = ((u_fp >> 16) as usize) & w_mask;
                                let ty = ((v_fp >> 16) as usize) & h_mask;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa_raw = px[3];
                                if sa_raw == 0 {
                                    continue;
                                }
                                let alpha = if unit_alpha { u32::from(sa_raw) } else { ((u32::from(sa_raw) * ua) >> 8).min(255) };
                                if alpha == 0 {
                                    continue;
                                }
                                let inv_a = 255 - alpha;
                                dst[0] = div255(u32::from(px[2]) * alpha + u32::from(dst[0]) * inv_a);
                                dst[1] = div255(u32::from(px[1]) * alpha + u32::from(dst[1]) * inv_a);
                                dst[2] = div255(u32::from(px[0]) * alpha + u32::from(dst[2]) * inv_a);
                                dst[3] = 255;
                            }
                        }
                        (BlendMode::Alpha, false) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = ((u_fp >> 16) as usize) & w_mask;
                                let ty = ((v_fp >> 16) as usize) & h_mask;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa_raw = px[3];
                                if sa_raw == 0 {
                                    continue;
                                }
                                let alpha = if unit_alpha { u32::from(sa_raw) } else { ((u32::from(sa_raw) * ua) >> 8).min(255) };
                                if alpha == 0 {
                                    continue;
                                }
                                let sr = ((u32::from(px[0]) * ur) >> 8).min(255);
                                let sg = ((u32::from(px[1]) * ug) >> 8).min(255);
                                let sb = ((u32::from(px[2]) * ub) >> 8).min(255);
                                let inv_a = 255 - alpha;
                                dst[0] = div255(sb * alpha + u32::from(dst[0]) * inv_a);
                                dst[1] = div255(sg * alpha + u32::from(dst[1]) * inv_a);
                                dst[2] = div255(sr * alpha + u32::from(dst[2]) * inv_a);
                                dst[3] = 255;
                            }
                        }
                        (BlendMode::Additive, _) => {
                            for dst in span.as_chunks_mut::<4>().0 {
                                let tx = ((u_fp >> 16) as usize) & w_mask;
                                let ty = ((v_fp >> 16) as usize) & h_mask;
                                u_fp = u_fp.wrapping_add(du_fp);
                                v_fp = v_fp.wrapping_add(dv_fp);
                                let px = tex_pixels[ty * tex_w + tx];
                                let sa_raw = px[3];
                                if sa_raw == 0 {
                                    continue;
                                }
                                let alpha = if unit_alpha { u32::from(sa_raw) } else { ((u32::from(sa_raw) * ua) >> 8).min(255) };
                                if alpha == 0 {
                                    continue;
                                }
                                let (sr, sg, sb) = if unit_rgb {
                                    (u32::from(px[0]), u32::from(px[1]), u32::from(px[2]))
                                } else {
                                    (
                                        ((u32::from(px[0]) * ur) >> 8).min(255),
                                        ((u32::from(px[1]) * ug) >> 8).min(255),
                                        ((u32::from(px[2]) * ub) >> 8).min(255),
                                    )
                                };
                                dst[0] = (u32::from(dst[0]) + div255_u32(sb * alpha)).min(255) as u8;
                                dst[1] = (u32::from(dst[1]) + div255_u32(sg * alpha)).min(255) as u8;
                                dst[2] = (u32::from(dst[2]) + div255_u32(sr * alpha)).min(255) as u8;
                                dst[3] = 255;
                            }
                        }
                    }
                } else {
                    for dst in span.as_chunks_mut::<4>().0 {
                        let sample = tex.sample(u, v, wrap.0, wrap.1);
                        u += du;
                        v += dv;
                        if sample[3] == 0 {
                            continue;
                        }
                        let alpha = if unit_alpha { u32::from(sample[3]) } else { ((u32::from(sample[3]) * ua) >> 8).min(255) };
                        if alpha == 0 {
                            continue;
                        }
                        let (sr, sg, sb) = if unit_rgb {
                            (u32::from(sample[0]), u32::from(sample[1]), u32::from(sample[2]))
                        } else {
                            (
                                ((u32::from(sample[0]) * ur) >> 8).min(255),
                                ((u32::from(sample[1]) * ug) >> 8).min(255),
                                ((u32::from(sample[2]) * ub) >> 8).min(255),
                            )
                        };
                        blend_fast(dst, sr, sg, sb, alpha, blend);
                    }
                }
                continue;
            }

            // Fast path B: horizontal constant-W scanline + varying vertex color (Air Arrows, Air Action beams, ExTap aura).
            if const_w {
                if iw <= 1e-7 {
                    continue;
                }
                let w = 1.0 / iw;
                let mut u = uw * w;
                let mut v = vw * w;
                let du = duw_dx * w;
                let dv = dvw_dx * w;
                let mut r = (v0.color[0] * tint[0] * v0.iw + dr_dx * dx0 + dr_dy * dy0) * w;
                let mut g = (v0.color[1] * tint[1] * v0.iw + dg_dx * dx0 + dg_dy * dy0) * w;
                let mut b_ch = (v0.color[2] * tint[2] * v0.iw + db_dx * dx0 + db_dy * dy0) * w;
                let mut a_ch = (v0.color[3] * tint[3] * v0.iw + da_dx * dx0 + da_dy * dy0) * w;
                let dr = dr_dx * w;
                let dg = dg_dx * w;
                let db = db_dx * w;
                let da = da_dx * w;
                for dst in span.as_chunks_mut::<4>().0 {
                    let sample = tex.sample(u, v, wrap.0, wrap.1);
                    if sample[3] != 0 {
                        let ca = a_ch.clamp(0.0, 2.0);
                        let alpha = (f32::from(sample[3]) * ca).clamp(0.0, 255.0) as u32;
                        if alpha != 0 {
                            let sr = (f32::from(sample[0]) * r.clamp(0.0, 2.5)).clamp(0.0, 255.0) as u32;
                            let sg = (f32::from(sample[1]) * g.clamp(0.0, 2.5)).clamp(0.0, 255.0) as u32;
                            let sb = (f32::from(sample[2]) * b_ch.clamp(0.0, 2.5)).clamp(0.0, 255.0) as u32;
                            blend_fast(dst, sr, sg, sb, alpha, blend);
                        }
                    }
                    u += du;
                    v += dv;
                    r += dr;
                    g += dg;
                    b_ch += db;
                    a_ch += da;
                }
                continue;
            }

            // General perspective-correct path (varying W).
            let mut rw = if uniform_color { 0.0 } else { v0.color[0] * tint[0] * v0.iw + dr_dx * dx0 + dr_dy * dy0 };
            let mut gw = if uniform_color { 0.0 } else { v0.color[1] * tint[1] * v0.iw + dg_dx * dx0 + dg_dy * dy0 };
            let mut bw = if uniform_color { 0.0 } else { v0.color[2] * tint[2] * v0.iw + db_dx * dx0 + db_dy * dy0 };
            let mut aw = if uniform_color { 0.0 } else { v0.color[3] * tint[3] * v0.iw + da_dx * dx0 + da_dy * dy0 };

            for dst in span.as_chunks_mut::<4>().0 {
                if iw > 1e-7 {
                    let w = 1.0 / iw;
                    let u = uw * w;
                    let v = vw * w;
                    let sample = tex.sample(u, v, wrap.0, wrap.1);
                    if sample[3] != 0 {
                        if uniform_color {
                            let alpha = ((u32::from(sample[3]) * ua) >> 8).min(255);
                            if alpha != 0 {
                                let sr = ((u32::from(sample[0]) * ur) >> 8).min(255);
                                let sg = ((u32::from(sample[1]) * ug) >> 8).min(255);
                                let sb = ((u32::from(sample[2]) * ub) >> 8).min(255);
                                blend_fast(dst, sr, sg, sb, alpha, blend);
                            }
                        } else {
                            let ca = (aw * w).clamp(0.0, 2.0);
                            let alpha = (f32::from(sample[3]) * ca).clamp(0.0, 255.0) as u32;
                            if alpha != 0 {
                                let sr = (f32::from(sample[0]) * (rw * w).clamp(0.0, 2.5)).clamp(0.0, 255.0) as u32;
                                let sg = (f32::from(sample[1]) * (gw * w).clamp(0.0, 2.5)).clamp(0.0, 255.0) as u32;
                                let sb = (f32::from(sample[2]) * (bw * w).clamp(0.0, 2.5)).clamp(0.0, 255.0) as u32;
                                blend_fast(dst, sr, sg, sb, alpha, blend);
                            }
                        }
                    }
                }
                iw += diw_dx;
                uw += duw_dx;
                vw += dvw_dx;
                if !uniform_color {
                    rw += dr_dx;
                    gw += dg_dx;
                    bw += db_dx;
                    aw += da_dx;
                }
            }
        }
    }

    #[expect(clippy::similar_names, reason = "rasterizer plane gradients (x/y, r/g/b/a)")]
    fn raster_prepared_solid(band_bgra: &mut [u8], width: u32, band_y0: i32, band_y1: i32, tri: PreparedTri) {
        let PreparedTri { v0, v1, v2, min_y, max_y, inv_det, blend, .. } = tri;
        let y_lo = min_y.max(band_y0);
        let y_hi = max_y.min(band_y1 - 1);
        if y_lo > y_hi {
            return;
        }

        let uniform_color = color_eq(v0.color, v1.color) && color_eq(v0.color, v2.color);
        let (dr_dx, dr_dy) = plane_grads(v0, v1, v2, v0.color[0] * 255.0, v1.color[0] * 255.0, v2.color[0] * 255.0, inv_det);
        let (dg_dx, dg_dy) = plane_grads(v0, v1, v2, v0.color[1] * 255.0, v1.color[1] * 255.0, v2.color[1] * 255.0, inv_det);
        let (db_dx, db_dy) = plane_grads(v0, v1, v2, v0.color[2] * 255.0, v1.color[2] * 255.0, v2.color[2] * 255.0, inv_det);
        let (da_dx, da_dy) = plane_grads(v0, v1, v2, v0.color[3] * 255.0, v1.color[3] * 255.0, v2.color[3] * 255.0, inv_det);

        let ur = (v0.color[0] * 255.0).clamp(0.0, 255.0) as u32;
        let ug = (v0.color[1] * 255.0).clamp(0.0, 255.0) as u32;
        let ub = (v0.color[2] * 255.0).clamp(0.0, 255.0) as u32;
        let ua = (v0.color[3] * 255.0).clamp(0.0, 255.0) as u32;
        if uniform_color && ua == 0 {
            return;
        }

        let stride = width as usize;
        let max_x_bound = width as i32 - 1;
        let inv_dy02 = if (v2.y - v0.y).abs() > 1e-6 { 1.0 / (v2.y - v0.y) } else { 0.0 };
        let inv_dy01 = if (v1.y - v0.y).abs() > 1e-6 { 1.0 / (v1.y - v0.y) } else { 0.0 };
        let inv_dy12 = if (v2.y - v1.y).abs() > 1e-6 { 1.0 / (v2.y - v1.y) } else { 0.0 };

        for py in y_lo..=y_hi {
            let fy = py as f32 + 0.5;
            let xa = v0.x + (v2.x - v0.x) * ((fy - v0.y) * inv_dy02);
            let xb = if fy < v1.y {
                v0.x + (v1.x - v0.x) * ((fy - v0.y) * inv_dy01)
            } else {
                v1.x + (v2.x - v1.x) * ((fy - v1.y) * inv_dy12)
            };
            let (xl, xr) = if xa < xb { (xa, xb) } else { (xb, xa) };
            let x_start = (xl - 0.5).ceil().max(0.0) as i32;
            let x_end = (xr - 0.5).floor().min(max_x_bound as f32) as i32;
            if x_start > x_end {
                continue;
            }

            let local_y = (py - band_y0) as usize;
            let row_start = (local_y * stride + x_start as usize) * 4;
            let row_end = (local_y * stride + x_end as usize + 1) * 4;
            let span = &mut band_bgra[row_start..row_end];

            if uniform_color {
                for dst in span.as_chunks_mut::<4>().0 {
                    blend_fast(dst, ur, ug, ub, ua, blend);
                }
            } else {
                let dx0 = (x_start as f32 + 0.5) - v0.x;
                let dy0 = fy - v0.y;
                let mut r = v0.color[0] * 255.0 + dr_dx * dx0 + dr_dy * dy0;
                let mut g = v0.color[1] * 255.0 + dg_dx * dx0 + dg_dy * dy0;
                let mut b_ch = v0.color[2] * 255.0 + db_dx * dx0 + db_dy * dy0;
                let mut a_ch = v0.color[3] * 255.0 + da_dx * dx0 + da_dy * dy0;
                for dst in span.as_chunks_mut::<4>().0 {
                    let sa = a_ch.clamp(0.0, 255.0) as u32;
                    if sa != 0 {
                        blend_fast(dst, r.clamp(0.0, 255.0) as u32, g.clamp(0.0, 255.0) as u32, b_ch.clamp(0.0, 255.0) as u32, sa, blend);
                    }
                    r += dr_dx;
                    g += dg_dx;
                    b_ch += db_dx;
                    a_ch += da_dx;
                }
            }
        }
    }

#[derive(Clone, Copy)]
struct ScreenVert {
    x: f32,
    y: f32,
    iw: f32,
    uw: f32,
    vw: f32,
    color: [f32; 4],
}

#[inline]
fn project_vert(v: ClipVert, wf: f32, hf: f32) -> ScreenVert {
    let iw = 1.0 / v.clip[3];
    ScreenVert {
        x: (v.clip[0] * iw * 0.5 + 0.5) * wf,
        y: (0.5 - v.clip[1] * iw * 0.5) * hf,
        iw,
        uw: v.uv[0] * iw,
        vw: v.uv[1] * iw,
        color: v.color,
    }
}

#[inline]
fn plane_grads(v0: ScreenVert, v1: ScreenVert, v2: ScreenVert, f0: f32, f1: f32, f2: f32, inv_det: f32) -> (f32, f32) {
    let df1 = f1 - f0;
    let df2 = f2 - f0;
    let dx = (df1 * (v2.y - v0.y) - df2 * (v1.y - v0.y)) * inv_det;
    let dy = (df2 * (v1.x - v0.x) - df1 * (v2.x - v0.x)) * inv_det;
    (dx, dy)
}

#[inline]
fn color_eq(a: [f32; 4], b: [f32; 4]) -> bool {
    (a[0] - b[0]).abs() < 1e-5
        && (a[1] - b[1]).abs() < 1e-5
        && (a[2] - b[2]).abs() < 1e-5
        && (a[3] - b[3]).abs() < 1e-5
}

/// Exact division by 255 for all `x` in `0..=65025` without hardware integer divide.
#[inline]
const fn div255_u32(x: u32) -> u32 {
    let t = x + 128;
    (t + (t >> 8)) >> 8
}

#[inline]
const fn div255(x: u32) -> u8 {
    div255_u32(x) as u8
}

#[inline]
fn blend_fast(dst: &mut [u8], sr: u32, sg: u32, sb: u32, a: u32, blend: BlendMode) {
    match blend {
        BlendMode::Alpha => {
            if a == 255 {
                dst[0] = sb as u8;
                dst[1] = sg as u8;
                dst[2] = sr as u8;
                dst[3] = 255;
            } else {
                let inv_a = 255 - a;
                dst[0] = div255(sb * a + u32::from(dst[0]) * inv_a);
                dst[1] = div255(sg * a + u32::from(dst[1]) * inv_a);
                dst[2] = div255(sr * a + u32::from(dst[2]) * inv_a);
                dst[3] = 255;
            }
        }
        BlendMode::Additive => {
            dst[0] = (u32::from(dst[0]) + div255_u32(sb * a)).min(255) as u8;
            dst[1] = (u32::from(dst[1]) + div255_u32(sg * a)).min(255) as u8;
            dst[2] = (u32::from(dst[2]) + div255_u32(sr * a)).min(255) as u8;
            dst[3] = 255;
        }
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

/// Persistent GPU image slot holder for `umiguri` so previous frames are cleanly dropped from GPUI's atlas.
#[derive(Debug)]
pub struct RendererCache {
    pub fb: Option<Framebuffer>,
    pub last_image: Option<Arc<RenderImage>>,
    /// Fingerprint of the last rendered scene so unchanged/idle frames skip rasterization and GPU upload.
    pub last_frame_key: u64,
    pub(crate) custom_jacket: Option<Arc<Texture>>,
    pub(crate) jacket_key: u64,
    pub(crate) track_number: u8,
    /// While `true` (a pane drag in progress), the next frames keep the framebuffer size of the
    /// last rendered one and are only scaled to their bounds, so resizing never re-rasterizes.
    pub freeze_size: bool,
    /// Framebuffer size of the last rendered frame.
    last_fb: (u32, u32),
}

impl Default for RendererCache {
    fn default() -> Self {
        Self {
            fb: None,
            last_image: None,
            last_frame_key: 0,
            custom_jacket: None,
            jacket_key: 0,
            track_number: 1,
            freeze_size: false,
            last_fb: (0, 0),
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
