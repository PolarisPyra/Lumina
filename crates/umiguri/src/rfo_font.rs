//! SEGA Ruhuna (`RFO` / `.rfz`) bitmap font decoder and renderer for CHUNITHM HUD text.
//!
//! CHUNITHM ships `RFO_SEGAKAKUGOTHIC_DB_{14,18,24,32,60,240}pt.rfz` in `data/A000/font/`.
//! Each `.rfz` file is a `YS\x02\x00` 9..12-bit MSB-first LZW stream wrapping a standard
//! `YABX` database (`ruhuna::Database`, `ruhuna::Glyph`, `ruhuna::TextureResource`) followed
//! by embedded 16-bit `A4R4G4B4` `.dds` glyph atlas pages.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::acroarts::yabx::YabxDb;
use crate::dds::Texture;
use crate::raster::{BlendMode, Framebuffer, GpuTexture};
use crate::surfride::{SurfRideTextSlot, TextSlotAlign, TextSlotVAlign};

/// Single glyph metrics from `ruhuna::Glyph`.
#[derive(Debug, Clone, Copy)]
pub struct RfoGlyph {
    pub page: u16,
    pub cell_inc_x: i16,
    pub origin_x: i16,
    pub origin_y: i16,
    pub box_x1: u16,
    pub box_y1: u16,
    pub box_x2: u16,
    pub box_y2: u16,
}

impl RfoGlyph {
    #[inline]
    #[must_use]
    pub const fn has_bitmap(self) -> bool {
        self.page != u16::MAX
            && self.box_x1 != u16::MAX
            && self.box_x2 > self.box_x1
            && self.box_y2 > self.box_y1
    }
}

/// One decoded `.rfz` point-size font (metrics + glyph table + uploaded DDS atlas pages).
#[derive(Debug)]
pub struct RfoFont {
    pub db_flags: u32,
    pub nominal_pt: f32,
    pub point: f32,
    pub max_ascent: f32,
    pub max_descent: f32,
    pub glyph_margin: f32,
    pub glyphs: HashMap<u32, RfoGlyph>,
    pub pages: Vec<GpuTexture>,
}

/// Collection of CHUNITHM SEGA Kaku Gothic DB bitmap fonts at multiple native point sizes.
#[derive(Debug)]
pub struct RfoFontPack {
    /// Sorted ascending by `point` (`14`, `18`, `24`, `32`, `60`).
    fonts: Vec<RfoFont>,
}

/// Decompresses a SEGA `YS\x02\x00` LZW stream (9..12-bit MSB-first, early-change = 1,
/// no reserved CLEAR/EOI codes, dictionary frozen at 4096 entries).
#[must_use]
pub fn decompress_rfz(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 5 || &data[0..4] != b"YS\x02\x00" {
        return None;
    }
    let src = &data[4..];
    // Flat prefix-tree dictionary: indices 0..256 are literal bytes, 256..4096 are LZW strings.
    let mut parent = [u16::MAX; 4096];
    let mut suffix = [0u8; 4096];
    let mut first_byte = [0u8; 4096];
    for i in 0..256usize {
        suffix[i] = i as u8;
        first_byte[i] = i as u8;
    }

    let mut dict_len = 256usize;
    let mut width = 9u32;
    let mut bit_buf = 0u64;
    let mut bit_cnt = 0u32;
    let mut pos = 0usize;
    let mut prev_code: Option<usize> = None;

    let mut out = Vec::with_capacity(src.len().saturating_mul(3));
    let mut stack = Vec::with_capacity(256);

    loop {
        while bit_cnt < width && pos < src.len() {
            bit_buf = (bit_buf << 8) | u64::from(src[pos]);
            bit_cnt += 8;
            pos += 1;
        }
        if bit_cnt < width {
            break;
        }
        bit_cnt -= width;
        let code = ((bit_buf >> bit_cnt) & ((1u64 << width) - 1)) as usize;

        stack.clear();
        let entry_first = if code < dict_len {
            let mut cur = code;
            while cur != usize::from(u16::MAX) {
                stack.push(suffix[cur]);
                let p = parent[cur];
                if p == u16::MAX {
                    break;
                }
                cur = usize::from(p);
            }
            first_byte[code]
        } else if code == dict_len
            && let Some(prev) = prev_code
        {
            let fb = first_byte[prev];
            stack.push(fb);
            let mut cur = prev;
            while cur != usize::from(u16::MAX) {
                stack.push(suffix[cur]);
                let p = parent[cur];
                if p == u16::MAX {
                    break;
                }
                cur = usize::from(p);
            }
            fb
        } else {
            return None;
        };

        for &b in stack.iter().rev() {
            out.push(b);
        }

        if let Some(prev) = prev_code
            && dict_len < 4096
        {
            parent[dict_len] = prev as u16;
            suffix[dict_len] = entry_first;
            first_byte[dict_len] = first_byte[prev];
            dict_len += 1;
            if dict_len == 4095 {
                // Auto-reset dictionary when full (matches SEGA `YS\x02\x00` encoder).
                dict_len = 256;
                width = 9;
                prev_code = None;
                continue;
            }
            if dict_len + 1 == (1usize << width) && width < 12 {
                width += 1;
            }
        }
        prev_code = Some(code);
    }

    (out.len() >= 4 && &out[0..4] == b"YABX").then_some(out)
}

/// Estimates the byte size of an embedded `.dds` blob from its 128-byte header.
fn dds_blob_len(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 128 || &bytes[0..4] != b"DDS " {
        return None;
    }
    let height = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let width = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]) as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let pf_flags = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);
    let fourcc = &bytes[84..88];
    let bpp = u32::from_le_bytes([bytes[88], bytes[89], bytes[90], bytes[91]]) as usize;
    let payload = if (pf_flags & 0x4) != 0 {
        let block = match fourcc {
            b"DXT1" => 8usize,
            b"DXT5" => 16usize,
            _ => return None,
        };
        width.div_ceil(4) * height.div_ceil(4) * block
    } else if matches!(bpp, 16 | 24 | 32) {
        width * height * (bpp / 8)
    } else {
        return None;
    };
    Some(128 + payload)
}

impl RfoFont {
    /// Parses a compressed `.rfz` font file (or an already-decompressed `YABX` `.rfo` slice).
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let owned;
        let raw: &[u8] = if bytes.len() >= 4 && &bytes[0..4] == b"YS\x02\x00" {
            owned = decompress_rfz(bytes)?;
            &owned
        } else if bytes.len() >= 4 && &bytes[0..4] == b"YABX" {
            bytes
        } else {
            return None;
        };

        let db = YabxDb::parse(raw)?;
        let font_db = db.by_class("ruhuna::Database").next()?;
        let db_flags = font_db.u32_field("flags");
        let point = font_db.u32_field("point") as f32;
        let max_ascent = font_db.u32_field("max_ascent") as f32;
        let max_descent = font_db.u32_field("max_descent") as f32;
        let glyph_margin = font_db.u32_field("glyph_margin") as f32;
        let tex_page_count = font_db.u32_field("tex_page") as usize;

        let mut glyphs = HashMap::with_capacity(font_db.u32_field("glyph_cnt") as usize);
        for g in db.by_class("ruhuna::Glyph") {
            let code = g.u32_field("code");
            if code == 0 {
                continue;
            }
            glyphs.insert(
                code,
                RfoGlyph {
                    page: g.u16_field("page"),
                    cell_inc_x: g.u16_field("cell_inc_x") as i16,
                    origin_x: g.u16_field("origin_x") as i16,
                    origin_y: g.u16_field("origin_y") as i16,
                    box_x1: g.u16_field("box_x1"),
                    box_y1: g.u16_field("box_y1"),
                    box_x2: g.u16_field("box_x2"),
                    box_y2: g.u16_field("box_y2"),
                },
            );
        }

        // Extract embedded DDS atlas pages sequentially after the YABX body.
        let mut pages = Vec::with_capacity(tex_page_count);
        let mut search = 0usize;
        while pages.len() < tex_page_count && search + 128 <= raw.len() {
            let Some(rel) = raw[search..].windows(4).position(|w| w == b"DDS ") else {
                break;
            };
            let off = search + rel;
            if let Some(blob_len) = dds_blob_len(&raw[off..])
                && off + blob_len <= raw.len()
            {
                let tex = Texture::from_dds_mips(&raw[off..off + blob_len], 2);
                if tex.width > 1 && tex.height > 1 {
                    pages.push(GpuTexture::from_texture(Arc::new(tex)));
                    search = off + blob_len;
                    continue;
                }
            }
            search = off + 4;
        }

        if point <= 0.0 || glyphs.is_empty() || pages.is_empty() {
            return None;
        }

        let nominal_pt = (point * (4.0 / 3.0) + 0.5).trunc().max(max_ascent + max_descent);
        Some(Self { db_flags, nominal_pt, point, max_ascent, max_descent, glyph_margin, glyphs, pages })
    }

    #[inline]
    #[must_use]
    pub fn line_height(&self) -> f32 {
        (self.max_ascent + self.max_descent).max(self.point)
    }

    /// Exact `fennel::FontGlyph` cell height from `chusanApp.exe` (`0x7cfb1b..0x7cfeaa`):
    /// `trunc(db.point * 4/3 + 0.5)`.
    #[inline]
    #[must_use]
    pub fn cell_height(&self) -> f32 {
        (self.point * (4.0 / 3.0) + 0.5).trunc().max(self.line_height())
    }

    /// Resolves a character to its glyph, falling back between ASCII and fullwidth equivalents
    /// when a font page only includes one form.
    #[must_use]
    pub fn lookup(&self, ch: char) -> Option<RfoGlyph> {
        let code = ch as u32;
        if let Some(&g) = self.glyphs.get(&code) {
            return Some(g);
        }
        // Space fallback (ASCII space <-> ideographic space).
        if ch == ' ' {
            return self.glyphs.get(&0x3000).copied();
        }
        if ch == '\u{3000}' {
            return self.glyphs.get(&u32::from(b' ')).copied();
        }
        // ASCII printable <-> fullwidth ASCII fallback (`0x21..=0x7E` <-> `0xFF01..=0xFF5E`).
        if (0x21..=0x7E).contains(&code) {
            return self.glyphs.get(&(code + 0xFEE0)).copied();
        }
        if (0xFF01..=0xFF5E).contains(&code) {
            return self.glyphs.get(&(code - 0xFEE0)).copied();
        }
        None
    }

    /// Measures advance width of `text` at `scale` (in framebuffer pixels).
    #[must_use]
    pub fn measure_width(&self, text: &str, scale: f32) -> f32 {
        let mut w = 0.0_f32;
        for ch in text.chars() {
            if let Some(g) = self.lookup(ch) {
                w += f32::from(g.cell_inc_x) * scale;
            } else if ch == ' ' {
                w += self.point * 0.35 * scale;
            }
        }
        w
    }

    /// Returns `true` if every printable character in `text` exists in this font.
    #[must_use]
    pub fn supports_text(&self, text: &str) -> bool {
        text.chars().all(|ch| ch.is_whitespace() || self.lookup(ch).is_some())
    }

    /// Draws a single line of text at `(pen_x, line_bottom_y)` scaled by `(scale_x, scale_y)`,
    /// matching `chusanApp.exe` `fennel::FontGlyph` (`0x7cfb1b..0x7cfeaa`) and `fennel::FontText::draw`
    /// (`0x7cc3de..0x7cc57a`).
    #[expect(clippy::too_many_arguments, reason = "glyph line draw parameters")]
    fn draw_line(
        &self,
        fb: &mut Framebuffer,
        text: &str,
        mut pen_x: f32,
        line_bottom_y: f32,
        scale_x: f32,
        scale_y: f32,
        color: [f32; 4],
        clip: [f32; 4],
    ) {
        let flag_pad = f32::from(((self.db_flags & 1) * 2) as u16);
        for ch in text.chars() {
            let Some(g) = self.lookup(ch) else {
                if ch == ' ' {
                    pen_x += self.point * 0.35 * scale_x;
                }
                continue;
            };
            if g.has_bitmap()
                && let Some(tex) = self.pages.get(usize::from(g.page))
            {
                // `chusanApp.exe` (`0x7cfd27..0x7cfd4d`): inclusive glyph box with a 1-px
                // bilinear atlas pad (`sx = box_x1 - 1`, `sw = (box_x2 - box_x1 + 1) + 2`).
                let tex_w = tex.width as f32;
                let tex_h = tex.height as f32;
                let bx1 = f32::from(g.box_x1);
                let by1 = f32::from(g.box_y1);
                let bx2 = f32::from(g.box_x2);
                let by2 = f32::from(g.box_y2);
                let sx = (bx1 - 1.0).max(0.0);
                let sy = (by1 - 1.0).max(0.0);
                let pad_l = bx1 - sx;
                let pad_t = by1 - sy;
                let sw = ((bx2 + 2.0).min(tex_w) - sx).max(0.0);
                let sh = ((by2 + 2.0).min(tex_h) - sy).max(0.0);

                // `0x7cc3de..0x7cc57a`:
                //   dx = pen_x + (origin_x - 1) * scale_x
                //   y_off = (max_ascent - origin_y + 4*f) - 2*f - (max_ascent + max_descent) + 3 - 1
                //         = -max_descent - origin_y + 2*f + 2
                let dx = pen_x + (f32::from(g.origin_x) - pad_l) * scale_x;
                let y_off = -self.max_descent - f32::from(g.origin_y) + flag_pad + (3.0 - pad_t);
                let dy = line_bottom_y + y_off * scale_y;
                let dw = sw * scale_x;
                let dh = sh * scale_y;

                blit_clipped(fb, tex, (sx, sy, sw, sh), (dx, dy, dw, dh), clip, color);
            }
            pen_x += f32::from(g.cell_inc_x) * scale_x;
        }
    }
}

/// Blits a sprite clipped tightly to `clip = [x0, y0, x1, y1]` in framebuffer pixels.
fn blit_clipped(
    fb: &mut Framebuffer,
    tex: &GpuTexture,
    src: (f32, f32, f32, f32),
    dst: (f32, f32, f32, f32),
    clip: [f32; 4],
    tint: [f32; 4],
) {
    let (sx, sy, sw, sh) = src;
    let (dx, dy, dw, dh) = dst;
    if dw <= 0.1 || dh <= 0.1 || sw <= 0.0 || sh <= 0.0 {
        return;
    }
    let cx0 = dx.max(clip[0]);
    let cy0 = dy.max(clip[1]);
    let cx1 = (dx + dw).min(clip[2]);
    let cy1 = (dy + dh).min(clip[3]);
    if cx1 <= cx0 + 0.1 || cy1 <= cy0 + 0.1 {
        return;
    }
    let u_scale = sw / dw;
    let v_scale = sh / dh;
    let csx = sx + (cx0 - dx) * u_scale;
    let csy = sy + (cy0 - dy) * v_scale;
    let csw = (cx1 - cx0) * u_scale;
    let csh = (cy1 - cy0) * v_scale;
    fb.blit_2d_sprite(tex, (csx, csy, csw, csh), (cx0, cy0, cx1 - cx0, cy1 - cy0), tint, BlendMode::Alpha);
}

impl RfoFontPack {
    /// Loads the standard HUD point sizes (`14, 18, 24, 32, 60`) from `<data_dir>/A000/font/`.
    #[must_use]
    pub fn load_from_data_dir(data_dir: &Path) -> Option<Self> {
        let font_dir = data_dir.join("A000/font");
        if !font_dir.is_dir() {
            return None;
        }
        let mut fonts = Vec::new();
        for pt in [14u32, 18, 24, 32, 60] {
            let path = font_dir.join(format!("RFO_SEGAKAKUGOTHIC_DB_{pt}pt.rfz"));
            if let Ok(bytes) = std::fs::read(&path)
                && let Some(mut font) = RfoFont::parse(&bytes)
            {
                font.nominal_pt = pt as f32;
                fonts.push(font);
            }
        }
        if fonts.is_empty() {
            return None;
        }
        fonts.sort_by(|a, b| a.point.total_cmp(&b.point));
        Some(Self { fonts })
    }

    /// Picks the best native pixel-height font for `target_px` (smallest font `>= target_px * 0.92`,
    /// or the largest loaded font).
    #[must_use]
    pub fn pick_font(&self, target_px: f32) -> Option<&RfoFont> {
        self.fonts
            .iter()
            .find(|f| f.line_height() >= target_px * 0.92)
            .or_else(|| self.fonts.last())
    }

    /// Picks the exact `.rfz` font matching a SurfRide `FONT` chunk's nominal point size
    /// (e.g. `14`, `18`, `24`, `32`, `60`), falling back to [`Self::pick_font`].
    #[must_use]
    pub fn pick_font_for_pt(&self, pt: f32) -> Option<&RfoFont> {
        self.fonts
            .iter()
            .find(|f| (f.nominal_pt - pt).abs() < 0.5 || (f.cell_height() - pt).abs() <= 1.5)
            .or_else(|| self.pick_font(pt))
    }

    /// Renders a [`SurfRideTextSlot`] directly into `fb` using the authentic SEGA Kaku Gothic DB
    /// bitmap fonts. Returns `true` if the slot was rendered; returns `false` if any required
    /// glyph is missing (allowing the caller to keep the slot for fallback rendering).
    pub fn draw_text_slot(
        &self,
        fb: &mut Framebuffer,
        viewport: [f32; 4],
        slot: &SurfRideTextSlot,
        anim_time: f32,
    ) -> bool {
        if slot.text.is_empty() || slot.color[3] <= 0.005 {
            return true;
        }

        let x = slot.rect[0];
        let y = slot.rect[1];
        let w = slot.rect[2].max(4.0);
        let raw_h = slot.rect[3];
        let h = raw_h.max(6.0);
        let scene_to_px_x = viewport[2] / 1920.0;
        let scene_to_px_y = viewport[3] / 1080.0;
        let fp = slot.font_param.as_ref();

        let (fallback_font_size, base_color, use_marquee, default_shadow) = match slot.cast_name.as_str() {
            "T_music_title" => (
                (raw_h * 0.96).clamp(10.0, 32.0),
                [0.08, 0.08, 0.12, slot.color[3]],
                true,
                false,
            ),
            "T_music_artist" => (
                (raw_h * 0.95).clamp(8.0, 22.0),
                [0.24, 0.26, 0.32, slot.color[3]],
                true,
                false,
            ),
            "T_player_name" => (
                (h * 0.64).clamp(12.0, 36.0),
                [0.09, 0.10, 0.14, slot.color[3]],
                false,
                false,
            ),
            "T_team_name" => (
                (h * 0.78).clamp(8.0, 22.0),
                [0.98, 0.98, 1.0, slot.color[3]],
                false,
                true,
            ),
            "T_player_title" => (
                (h * 0.72).clamp(8.0, 22.0),
                [0.10, 0.11, 0.15, slot.color[3]],
                true,
                false,
            ),
            "T_music_box_jacket_level_world_end" => (
                (h * 0.92).clamp(14.0, 56.0),
                [0.10, 0.12, 0.20, slot.color[3]],
                false,
                false,
            ),
            "TXT_skill_name" => (
                (h * 0.78).clamp(10.0, 26.0),
                [1.0, 0.984, 0.902, slot.color[3]],
                true,
                true,
            ),
            "TXT_skill_detail" => (
                (h * 0.40).clamp(8.0, 20.0),
                [0.173, 0.251, 0.337, slot.color[3]],
                false,
                false,
            ),
            _ => {
                let fp_size = fp
                    .filter(|p| p.point_size[1] > 1.0)
                    .map_or((h * 0.78).clamp(8.0, 32.0), |p| {
                        (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(0.5, 2.0)).clamp(8.0, h.max(32.0))
                    });
                (fp_size, slot.color, false, false)
            }
        };

        let shadow_spec = if let Some(p) = fp.filter(|p| p.display_shadow) {
            let mut dx = p.shadow_offset[0] * scene_to_px_x;
            let mut dy = p.shadow_offset[1] * scene_to_px_y;
            if dx.abs() < 0.25 && dy.abs() < 0.25 {
                dx = 1.25 * scene_to_px_x.max(0.5);
                dy = 1.25 * scene_to_px_y.max(0.5);
            }
            Some((
                dx,
                dy,
                [p.shadow_color[0], p.shadow_color[1], p.shadow_color[2], p.shadow_color[3] * slot.color[3]],
            ))
        } else if default_shadow {
            Some((
                1.0 * scene_to_px_x.max(0.5),
                1.0 * scene_to_px_y.max(0.5),
                [0.0, 0.0, 0.0, slot.color[3] * 0.78],
            ))
        } else {
            None
        };

        let outline_spec = fp.filter(|p| p.outline > 0.05).map(|p| {
            let r = (p.outline * scene_to_px_y).clamp(0.75, 4.0);
            (
                r,
                [p.outline_color[0], p.outline_color[1], p.outline_color[2], p.outline_color[3] * slot.color[3]],
            )
        });

        // Exact `chusanApp.exe` `FontText::draw` scissor (`0x7c55b6..0x7c564d`):
        // strict horizontal `[x, x + w]` clip (zero horizontal bleed) with `±0.5*h` vertical pad
        // so ascenders/descenders and shadows aren't clipped at the top/bottom of the cast box.
        let clip = [x, y - 0.5 * h, x + w, y + 1.5 * h];
        let is_rich = slot.cast_name == "TXT_skill_detail" || slot.text.contains("$n") || slot.text.contains("$c");

        let resolve_font_and_scale = |fallback_px: f32| -> Option<(&RfoFont, f32, f32)> {
            if let Some(pt) = slot.font_point_size {
                let font = self.pick_font_for_pt(pt)?;
                let sx = slot.cast_scale[0].max(0.05) * slot.font_scale_x.max(0.1);
                let sy = slot.cast_scale[1].max(0.05) * slot.font_scale.max(0.1);
                Some((font, sx, sy))
            } else {
                let font = self.pick_font(fallback_px)?;
                let s = fallback_px / font.cell_height().max(1.0);
                Some((font, s, s))
            }
        };

        if is_rich {
            let lines = parse_rich_lines(&slot.text, base_color);
            if lines.is_empty() {
                return true;
            }
            let line_count = lines.len().max(1) as f32;
            let max_line_font = (h / (line_count * 1.18)).clamp(7.0, 24.0);
            let rich_fallback = fp
                .filter(|p| p.point_size[1] > 1.0)
                .map_or(fallback_font_size, |p| {
                    (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(0.5, 2.0)).clamp(7.0, 24.0)
                })
                .min(max_line_font);

            let Some((font, scale_x, scale_y)) = resolve_font_and_scale(rich_fallback) else {
                return false;
            };
            if !lines.iter().all(|l| l.iter().all(|(s, _)| font.supports_text(s))) {
                return false;
            }
            let line_h = font.cell_height() * scale_y;
            let total_h = line_h * lines.len() as f32;
            let valign_y = match slot.valign {
                TextSlotVAlign::Top => 0.0,
                TextSlotVAlign::Middle => ((h - total_h) * 0.5).trunc(),
                TextSlotVAlign::Bottom => h - total_h,
            };
            let draw_rich_pass = |fb: &mut Framebuffer, dx: f32, dy: f32, override_col: Option<[f32; 4]>| {
                for (li, spans) in lines.iter().enumerate() {
                    let line_w: f32 = spans.iter().map(|(s, _)| font.measure_width(s, scale_x)).sum();
                    let mut pen_x = match slot.align {
                        TextSlotAlign::Left => x,
                        TextSlotAlign::Center => x + (w - line_w) * 0.5,
                        TextSlotAlign::Right => x + w - line_w,
                    } + dx;
                    let line_bottom_y = y + valign_y + (li as f32 + 1.0) * line_h + dy;
                    for (seg, col) in spans {
                        font.draw_line(
                            fb,
                            seg,
                            pen_x,
                            line_bottom_y,
                            scale_x,
                            scale_y,
                            override_col.unwrap_or(*col),
                            clip,
                        );
                        pen_x += font.measure_width(seg, scale_x);
                    }
                }
            };
            if let Some((dx, dy, sh)) = shadow_spec {
                draw_rich_pass(fb, dx, dy, Some(sh));
            }
            if let Some((r, oc)) = outline_spec {
                for (ox, oy) in OUTLINE_DIRS {
                    draw_rich_pass(fb, ox * r, oy * r, Some(oc));
                }
            }
            draw_rich_pass(fb, 0.0, 0.0, None);
            return true;
        }

        let Some((font, scale_x, scale_y)) = resolve_font_and_scale(fallback_font_size) else {
            return false;
        };
        if !font.supports_text(&slot.text) {
            return false;
        }
        let text_w = font.measure_width(&slot.text, scale_x);
        let line_h = font.cell_height() * scale_y;
        let box_h = if raw_h > 0.0 { raw_h } else { h };

        // Exact `chusanApp.exe` `FontText::layout` vertical placement (`0x7c72e7..0x7c731c`, `0x7c6f64`):
        // `line_bottom_y = y + valign_y + line_h`.
        let valign_y = match slot.valign {
            TextSlotVAlign::Top => 0.0,
            TextSlotVAlign::Middle => ((box_h - line_h) * 0.5).trunc(),
            TextSlotVAlign::Bottom => box_h - line_h,
        };
        let line_bottom_y = y + valign_y + line_h;

        // Exact `chusanApp.exe` `noWrapPutMode == 4` marquee (`0x7c45c2..0x7c484b`, `0x7bb0c4`):
        // triggers whenever `text_w > w`, loops with a 3-ideographic-space gap, default
        // `scrollSpeed = 40` scene px/s and `scrollWait = 1` s.
        let scrolling = (use_marquee || fp.is_some_and(|p| p.no_wrap_put_mode == 4)) && text_w > w;
        let marquee_speed = fp
            .filter(|p| p.scroll_speed > 0.5)
            .map_or(40.0, |p| p.scroll_speed)
            * slot.cast_scale[0].max(0.05);

        let draw_pass = |fb: &mut Framebuffer, dx: f32, dy: f32, col: [f32; 4]| {
            if scrolling {
                let gap = font
                    .measure_width("\u{3000}\u{3000}\u{3000}", scale_x)
                    .max(font.cell_height() * 3.0 * scale_x);
                let cycle = text_w + gap;
                let wait = fp.map_or(1.0, |p| p.scroll_wait.max(0.0));
                let scroll_dur = cycle / marquee_speed.max(1.0);
                let period = wait + scroll_dur;
                let phase = anim_time.rem_euclid(period);
                let offset = if phase < wait { 0.0 } else { (phase - wait) * marquee_speed };
                let x0 = x - offset + dx;
                font.draw_line(fb, &slot.text, x0, line_bottom_y + dy, scale_x, scale_y, col, clip);
                if x0 + text_w < x + w {
                    font.draw_line(fb, &slot.text, x0 + cycle, line_bottom_y + dy, scale_x, scale_y, col, clip);
                }
            } else {
                let start_x = match slot.align {
                    TextSlotAlign::Left => x,
                    TextSlotAlign::Center => x + (w - text_w) * 0.5,
                    TextSlotAlign::Right => x + w - text_w,
                } + dx;
                font.draw_line(fb, &slot.text, start_x, line_bottom_y + dy, scale_x, scale_y, col, clip);
            }
        };

        if let Some((dx, dy, sh)) = shadow_spec {
            draw_pass(fb, dx, dy, sh);
        }
        if let Some((r, oc)) = outline_spec {
            for (ox, oy) in OUTLINE_DIRS {
                draw_pass(fb, ox * r, oy * r, oc);
            }
        }
        draw_pass(fb, 0.0, 0.0, base_color);
        true
    }
}

const OUTLINE_DIRS: [(f32, f32); 8] = [
    (-1.0, 0.0),
    (1.0, 0.0),
    (0.0, -1.0),
    (0.0, 1.0),
    (-0.707, -0.707),
    (0.707, -0.707),
    (-0.707, 0.707),
    (0.707, 0.707),
];

/// Parses CHUNITHM `$c[RRGGBBAA]...$c` color tags and `$n`/`\n` line breaks into colored spans.
fn parse_rich_lines(raw: &str, base_color: [f32; 4]) -> Vec<Vec<(String, [f32; 4])>> {
    let normalized = raw.replace("\r\n", "$n").replace('\n', "$n");
    let mut lines: Vec<Vec<(String, [f32; 4])>> = vec![Vec::new()];
    let mut cur_color = base_color;
    let mut cur_buf = String::new();
    let bytes = normalized.as_bytes();
    let mut i = 0usize;

    let flush = |buf: &mut String, col: [f32; 4], lines: &mut Vec<Vec<(String, [f32; 4])>>| {
        if !buf.is_empty()
            && let Some(last) = lines.last_mut()
        {
            last.push((std::mem::take(buf), col));
        }
    };

    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'n' | b'N' => {
                    flush(&mut cur_buf, cur_color, &mut lines);
                    lines.push(Vec::new());
                    i += 2;
                    continue;
                }
                b'c' | b'C' => {
                    flush(&mut cur_buf, cur_color, &mut lines);
                    if i + 2 < bytes.len() && bytes[i + 2] == b'['
                        && let Some(close) = normalized[i + 3..].find(']')
                    {
                        let hex = &normalized[i + 3..i + 3 + close];
                        if let Some(c) = parse_hex_color(hex, base_color[3]) {
                            cur_color = c;
                        }
                        i = i + 3 + close + 1;
                        continue;
                    }
                    cur_color = base_color;
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        if let Some(ch) = normalized[i..].chars().next() {
            cur_buf.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    flush(&mut cur_buf, cur_color, &mut lines);
    lines
}

fn parse_hex_color(hex: &str, alpha_mul: f32) -> Option<[f32; 4]> {
    let h = hex.trim();
    if h.len() != 6 && h.len() != 8 {
        return None;
    }
    let r = f32::from(u8::from_str_radix(&h[0..2], 16).ok()?) / 255.0;
    let g = f32::from(u8::from_str_radix(&h[2..4], 16).ok()?) / 255.0;
    let b = f32::from(u8::from_str_radix(&h[4..6], 16).ok()?) / 255.0;
    let a = if h.len() == 8 {
        f32::from(u8::from_str_radix(&h[6..8], 16).ok()?) / 255.0
    } else {
        1.0
    };
    Some([r, g, b, a * alpha_mul])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_chunithm_rfz_fonts_if_present() {
        let font_dir = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data/A000/font");
        if !font_dir.is_dir() {
            return;
        }
        for (pt, expected_line_h) in [(14u32, 13.0), (18, 19.0), (24, 24.0), (32, 32.0), (60, 60.0)] {
            let path = font_dir.join(format!("RFO_SEGAKAKUGOTHIC_DB_{pt}pt.rfz"));
            let bytes = std::fs::read(&path).expect("read .rfz");
            let font = RfoFont::parse(&bytes).unwrap_or_else(|| panic!("failed to parse {path:?}"));
            assert!(font.point > 0.0);
            assert!((font.line_height() - expected_line_h).abs() <= 1.0, "{pt}pt line_height");
            assert!(!font.pages.is_empty(), "{pt}pt must have DDS pages");
            assert!(font.lookup('P').is_some(), "{pt}pt missing 'P'");
            assert!(font.lookup('あ').is_some(), "{pt}pt missing 'あ'");
            assert!(font.supports_text("Polaris"), "{pt}pt must support 'Polaris'");
            assert!(font.supports_text("千本桜 / 黒うさP"), "{pt}pt must support Japanese title");
        }
    }
}
