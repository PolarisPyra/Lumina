//! SEGA Ruhuna (`RFO` / `.rfz`) bitmap font decoder and renderer for CHUNITHM HUD text.
//!
//! CHUNITHM ships `RFO_SEGAKAKUGOTHIC_DB_{14,18,24,32,60,240}pt.rfz` in `data/A000/font/`.
//! Each `.rfz` file is a `YS\x02\x00` 9..12-bit MSB-first LZW stream wrapping a standard
//! `YABX` database (`ruhuna::Database`, `ruhuna::Glyph`, `ruhuna::TextureResource`) followed
//! by embedded 16-bit `A4R4G4B4` `.dds` glyph atlas pages.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use chunithm_yabukita::YabxDatabase;
use lumina_graphics::dds::Texture;
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture};
use chunithm_surfride::{SurfRideTextSlot, TextSlotAlign, TextSlotVAlign};
use crate::text_slots::{
    COLOR_TAG_START_LENGTH, DEFAULT_SCROLL_SPEED, DEFAULT_SHADOW_ALPHA, DEFAULT_SHADOW_OFFSET, HEX_RADIX, MARKUP_TAG_LENGTH, MAXIMUM_OUTLINE_RADIUS,
    MAXIMUM_SCENE_FONT_SCALE, MINIMUM_CAST_SCALE, MINIMUM_OUTLINE, MINIMUM_OUTLINE_RADIUS, MINIMUM_SCENE_FONT_SCALE, MINIMUM_SCROLL_SPEED,
    MINIMUM_SHADOW_OFFSET, NO_WRAP_MODE_MARQUEE, REPLACED_SHADOW_OFFSET, RGB_HEX_LENGTH, RGBA_HEX_LENGTH,
};
use crate::{SCENE_HEIGHT, SCENE_WIDTH};

/// Bytes of the magic at the start of a `.rfz` stream, a `YABX` database and a `.dds` file.
const MAGIC_LENGTH: usize = 4;
const RFZ_MAGIC: &[u8; 4] = b"YS\x02\x00";
const YABX_MAGIC: &[u8; 4] = b"YABX";
const DDS_MAGIC: &[u8; 4] = b"DDS ";
/// The magic and at least one byte of compressed data.
const MINIMUM_RFZ_LENGTH: usize = 5;

/// The LZW variant of `YS\x02\x00` streams.
mod lzw {
    pub const DICTIONARY_SIZE: usize = 4096;
    /// The dictionary starts over once it has this many entries.
    pub const RESET_LENGTH: usize = 4095;
    /// The first codes stand for the single bytes.
    pub const LITERAL_CODES: usize = 256usize;
    pub const INITIAL_CODE_BITS: u32 = 9u32;
    pub const MAXIMUM_CODE_BITS: u32 = 12;
}

/// Guess of how much a stream grows when it is decompressed; only a reservation.
const EXPECTED_EXPANSION: usize = 3;
/// Bytes reserved for the string of one code.
const EXPECTED_STRING_LENGTH: usize = 256;

/// Field offsets of a `.dds` header, the magic included.
mod dds_header {
    use std::ops::Range;

    pub const SIZE: usize = 128;
    pub const HEIGHT: usize = 12;
    pub const WIDTH: usize = 16;
    pub const PIXEL_FORMAT_FLAGS: usize = 80;
    pub const FOURCC: Range<usize> = 84..88;
    pub const BITS_PER_PIXEL: usize = 88;
}

/// Pixel format flag of block compressed files, whose format is in the four character code.
const DDS_FLAG_FOURCC: u32 = 0x4;
/// Width and height of a compressed block in pixels.
const DXT_BLOCK_EDGE: usize = 4;
const DXT1_BLOCK_BYTES: usize = 8usize;
const DXT5_BLOCK_BYTES: usize = 16usize;
const GLYPH_PAGE_MIP_LEVELS: usize = 2;

/// Point sizes of the fonts the HUD uses.
const HUD_POINT_SIZES: [u32; 5] = [14u32, 18, 24, 32, 60];
/// `fennel::FontGlyph` cell height from `chusanApp.exe` (`0x7cfb1b..0x7cfeaa`): `trunc(db.point * 4/3 + 0.5)`.
const PIXELS_PER_POINT: f32 = 4.0 / 3.0;

/// U+3000, the fullwidth space.
const IDEOGRAPHIC_SPACE: u32 = 0x3000;
const ASCII_PRINTABLE_FIRST: u32 = 0x21;
const ASCII_PRINTABLE_LAST: u32 = 0x7E;
const FULLWIDTH_PRINTABLE_FIRST: u32 = 0xFF01;
const FULLWIDTH_PRINTABLE_LAST: u32 = 0xFF5E;
/// Distance from a printable ASCII character to its fullwidth form.
const ASCII_TO_FULLWIDTH: u32 = 0xFEE0;

/// Advance of a space the font has no glyph for, as a share of the point size.
const MISSING_SPACE_ADVANCE: f32 = 0.35;
/// Flag of `ruhuna::Database` that moves the glyphs down by two pixels (the `f` of `0x7cc3de..0x7cc57a`).
const DATABASE_FLAG_VERTICAL_PAD: u32 = 1;
/// The glyph box includes its last pixel, and the atlas pad adds one more.
const GLYPH_BOX_END_PAD: f32 = 2.0;
/// The `+ 3` in the vertical glyph offset of `0x7cc3de..0x7cc57a`.
const GLYPH_VERTICAL_OFFSET: f32 = 3.0;
/// Sprites that are not larger than this, in pixels, are not drawn.
const MINIMUM_DRAWN_SIZE: f32 = 0.1;

/// The smallest font with at least this share of the wanted height is used.
const SMALLEST_FONT_SHARE_OF_TARGET: f32 = 0.92;
/// How far a font may be from the wanted point size, by its nominal size and by its cell height.
const NOMINAL_POINT_TOLERANCE: f32 = 0.5;
const CELL_HEIGHT_TOLERANCE: f32 = 1.5;

/// Text with a lower alpha is not drawn.
const MINIMUM_VISIBLE_ALPHA: f32 = 0.005;
/// Smallest size given to a text box, in pixels.
const MINIMUM_BOX_WIDTH: f32 = 4.0;
const MINIMUM_BOX_HEIGHT: f32 = 6.0;
const MINIMUM_FONT_SCALE: f32 = 0.1;
/// Smallest viewport scale the replaced and the default shadow offsets are multiplied by.
const MINIMUM_SHADOW_SCALE: f32 = 0.5;

/// The scissor rectangle starts this far above the box and ends this far below its top, in box
/// heights (`FontText::draw`, `0x7c55b6..0x7c564d`).
const CLIP_TOP_PAD: f32 = 0.5;
const CLIP_BOTTOM: f32 = 1.5;

/// Distance between two lines of rich text, in font sizes, when the font size is fitted to the box.
const RICH_LINE_HEIGHT: f32 = 1.18;
const MINIMUM_RICH_FONT_SIZE: f32 = 7.0;
/// Largest font size taken from the box height and the number of lines.
const MAXIMUM_FITTED_RICH_FONT_SIZE: f32 = 24.0;
/// Largest font size taken from the scene's font.
const MAXIMUM_SCENE_RICH_FONT_SIZE: f32 = 24.0;

/// Smallest gap between two copies of a scrolling text, in cells of the font.
const MARQUEE_GAP_CELLS: f32 = 3.0;
/// `scrollWait` of the marquee.
const DEFAULT_SCROLL_WAIT_SECONDS: f32 = 1.0;

/// Font size (a share of the box height, limited in pixels) and colour of the `TEXT` casts when
/// the bitmap fonts draw them.
mod slot_style {
    /// `T_music_title`.
    pub mod music_title {
        pub const HEIGHT_SHARE: f32 = 0.96;
        pub const MINIMUM_SIZE: f32 = 10.0;
        pub const MAXIMUM_SIZE: f32 = 32.0;
        pub const RED: f32 = 0.08;
        pub const GREEN: f32 = 0.08;
        pub const BLUE: f32 = 0.12;
    }
    /// `T_music_artist`.
    pub mod music_artist {
        pub const HEIGHT_SHARE: f32 = 0.95;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 22.0;
        pub const RED: f32 = 0.24;
        pub const GREEN: f32 = 0.26;
        pub const BLUE: f32 = 0.32;
    }
    /// `T_player_name`.
    pub mod player_name {
        pub const HEIGHT_SHARE: f32 = 0.64;
        pub const MINIMUM_SIZE: f32 = 12.0;
        pub const MAXIMUM_SIZE: f32 = 36.0;
        pub const RED: f32 = 0.09;
        pub const GREEN: f32 = 0.10;
        pub const BLUE: f32 = 0.14;
    }
    /// `T_team_name`.
    pub mod team_name {
        pub const HEIGHT_SHARE: f32 = 0.78;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 22.0;
        pub const RED: f32 = 0.98;
        pub const GREEN: f32 = 0.98;
        pub const BLUE: f32 = 1.0;
    }
    /// `T_player_title`.
    pub mod player_title {
        pub const HEIGHT_SHARE: f32 = 0.72;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 22.0;
        pub const RED: f32 = 0.10;
        pub const GREEN: f32 = 0.11;
        pub const BLUE: f32 = 0.15;
    }
    /// `T_music_box_jacket_level_world_end`.
    pub mod worlds_end_attribute {
        pub const HEIGHT_SHARE: f32 = 0.92;
        pub const MINIMUM_SIZE: f32 = 14.0;
        pub const MAXIMUM_SIZE: f32 = 56.0;
        pub const RED: f32 = 0.10;
        pub const GREEN: f32 = 0.12;
        pub const BLUE: f32 = 0.20;
    }
    /// `TXT_skill_name`.
    pub mod skill_name {
        pub const HEIGHT_SHARE: f32 = 0.78;
        pub const MINIMUM_SIZE: f32 = 10.0;
        pub const MAXIMUM_SIZE: f32 = 26.0;
        pub const RED: f32 = 1.0;
        pub const GREEN: f32 = 0.984;
        pub const BLUE: f32 = 0.902;
    }
    /// `TXT_skill_detail`.
    pub mod skill_detail {
        pub const HEIGHT_SHARE: f32 = 0.40;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 20.0;
        pub const RED: f32 = 0.173;
        pub const GREEN: f32 = 0.251;
        pub const BLUE: f32 = 0.337;
    }
    /// Every other cast, which takes its colour from the scene.
    pub mod other {
        pub const HEIGHT_SHARE: f32 = 0.78;
        pub const MINIMUM_SIZE: f32 = 8.0;
        pub const MAXIMUM_SIZE: f32 = 32.0;
    }
}

/// Single glyph metrics from `ruhuna::Glyph`.
#[derive(Debug, Clone, Copy)]
pub struct RfoGlyph {
    pub page: u16,
    pub cell_increment_x: i16,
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

/// A single embedded `.dds` glyph atlas page decoded lazily on first draw.
///
/// The raw `.dds` bytes are dropped immediately after decoding so memory stays bounded.
#[derive(Debug)]
struct LazyGlyphPage {
    raw_dds: Mutex<Option<Vec<u8>>>,
    texture: OnceLock<Option<GpuTexture>>,
}

impl LazyGlyphPage {
    fn new(bytes: Vec<u8>) -> Self {
        Self { raw_dds: Mutex::new(Some(bytes)), texture: OnceLock::new() }
    }

    fn get(&self) -> Option<&GpuTexture> {
        self.texture
            .get_or_init(|| {
                let bytes = self.raw_dds.lock().ok()?.take()?;
                let texture = Texture::from_dds_mips(&bytes, GLYPH_PAGE_MIP_LEVELS);
                (texture.width > 1 && texture.height > 1).then(|| GpuTexture::from_texture(Arc::new(texture)))
            })
            .as_ref()
    }
}

/// One decoded `.rfz` point-size font (metrics + glyph table + lazily decoded DDS atlas pages).
#[derive(Debug)]
pub struct RfoFont {
    pub database_flags: u32,
    pub nominal_point: f32,
    pub point: f32,
    pub max_ascent: f32,
    pub max_descent: f32,
    pub glyph_margin: f32,
    pub glyphs: HashMap<u32, RfoGlyph>,
    pages: Vec<LazyGlyphPage>,
}

/// Lazily decompressed `.rfz` font entry for one native point size.
#[derive(Debug)]
struct LazyRfoFont {
    nominal_point: f32,
    path: PathBuf,
    font: OnceLock<Option<RfoFont>>,
}

impl LazyRfoFont {
    #[inline]
    fn expected_line_height(&self) -> f32 {
        self.nominal_point
    }

    #[inline]
    fn expected_cell_height(&self) -> f32 {
        (self.nominal_point * PIXELS_PER_POINT + 0.5).trunc().max(self.nominal_point)
    }

    fn get(&self) -> Option<&RfoFont> {
        self.font
            .get_or_init(|| {
                let bytes = std::fs::read(&self.path).ok()?;
                let mut font = RfoFont::parse(&bytes)?;
                font.nominal_point = self.nominal_point;
                Some(font)
            })
            .as_ref()
    }
}

/// Collection of CHUNITHM SEGA Kaku Gothic DB bitmap fonts at multiple native point sizes.
#[derive(Debug)]
pub struct RfoFontPack {
    /// Sorted ascending by `nominal_point` (`14`, `18`, `24`, `32`, `60`), decompressed lazily.
    fonts: Vec<LazyRfoFont>,
}

/// Decompresses a SEGA `YS\x02\x00` LZW stream (9..12-bit MSB-first, early-change = 1,
/// no reserved CLEAR/EOI codes, dictionary frozen at 4096 entries).
#[must_use]
pub fn decompress_rfz(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < MINIMUM_RFZ_LENGTH || &data[0..MAGIC_LENGTH] != RFZ_MAGIC {
        return None;
    }
    let source = &data[MAGIC_LENGTH..];
    // Flat prefix-tree dictionary: indices 0..256 are literal bytes, 256..4096 are LZW strings.
    let mut parent = [u16::MAX; lzw::DICTIONARY_SIZE];
    let mut suffix = [0u8; lzw::DICTIONARY_SIZE];
    let mut first_byte = [0u8; lzw::DICTIONARY_SIZE];
    for i in 0..lzw::LITERAL_CODES {
        suffix[i] = i as u8;
        first_byte[i] = i as u8;
    }

    let mut dict_length = lzw::LITERAL_CODES;
    let mut width = lzw::INITIAL_CODE_BITS;
    let mut bit_buffer = 0u64;
    let mut bit_count = 0u32;
    let mut position = 0usize;
    let mut previous_code: Option<usize> = None;

    let mut out = Vec::with_capacity(source.len().saturating_mul(EXPECTED_EXPANSION));
    let mut stack = Vec::with_capacity(EXPECTED_STRING_LENGTH);

    loop {
        while bit_count < width && position < source.len() {
            bit_buffer = (bit_buffer << 8) | u64::from(source[position]);
            bit_count += 8;
            position += 1;
        }
        if bit_count < width {
            break;
        }
        bit_count -= width;
        let code = ((bit_buffer >> bit_count) & ((1u64 << width) - 1)) as usize;

        stack.clear();
        let entry_first = if code < dict_length {
            let mut current = code;
            while current != usize::from(u16::MAX) {
                stack.push(suffix[current]);
                let p = parent[current];
                if p == u16::MAX {
                    break;
                }
                current = usize::from(p);
            }
            first_byte[code]
        } else if code == dict_length
            && let Some(previous) = previous_code
        {
            let framebuffer = first_byte[previous];
            stack.push(framebuffer);
            let mut current = previous;
            while current != usize::from(u16::MAX) {
                stack.push(suffix[current]);
                let p = parent[current];
                if p == u16::MAX {
                    break;
                }
                current = usize::from(p);
            }
            framebuffer
        } else {
            return None;
        };

        for &b in stack.iter().rev() {
            out.push(b);
        }

        if let Some(previous) = previous_code
            && dict_length < lzw::DICTIONARY_SIZE
        {
            parent[dict_length] = previous as u16;
            suffix[dict_length] = entry_first;
            first_byte[dict_length] = first_byte[previous];
            dict_length += 1;
            if dict_length == lzw::RESET_LENGTH {
                // Auto-reset dictionary when full (matches SEGA `YS\x02\x00` encoder).
                dict_length = lzw::LITERAL_CODES;
                width = lzw::INITIAL_CODE_BITS;
                previous_code = None;
                continue;
            }
            if dict_length + 1 == (1usize << width) && width < lzw::MAXIMUM_CODE_BITS {
                width += 1;
            }
        }
        previous_code = Some(code);
    }

    (out.len() >= MAGIC_LENGTH && &out[0..MAGIC_LENGTH] == YABX_MAGIC).then_some(out)
}

/// Estimates the byte size of an embedded `.dds` blob from its 128-byte header.
fn dds_blob_length(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < dds_header::SIZE || &bytes[0..MAGIC_LENGTH] != DDS_MAGIC {
        return None;
    }
    let height = u32::from_le_bytes([bytes[dds_header::HEIGHT], bytes[dds_header::HEIGHT + 1], bytes[dds_header::HEIGHT + 2], bytes[dds_header::HEIGHT + 3]]) as usize;
    let width = u32::from_le_bytes([bytes[dds_header::WIDTH], bytes[dds_header::WIDTH + 1], bytes[dds_header::WIDTH + 2], bytes[dds_header::WIDTH + 3]]) as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let playfield_flags = u32::from_le_bytes([bytes[dds_header::PIXEL_FORMAT_FLAGS], bytes[dds_header::PIXEL_FORMAT_FLAGS + 1], bytes[dds_header::PIXEL_FORMAT_FLAGS + 2], bytes[dds_header::PIXEL_FORMAT_FLAGS + 3]]);
    let fourcc = &bytes[dds_header::FOURCC];
    let bits_per_pixel = u32::from_le_bytes([bytes[dds_header::BITS_PER_PIXEL], bytes[dds_header::BITS_PER_PIXEL + 1], bytes[dds_header::BITS_PER_PIXEL + 2], bytes[dds_header::BITS_PER_PIXEL + 3]]) as usize;
    let payload = if (playfield_flags & DDS_FLAG_FOURCC) != 0 {
        let block = match fourcc {
            b"DXT1" => DXT1_BLOCK_BYTES,
            b"DXT5" => DXT5_BLOCK_BYTES,
            _ => return None,
        };
        width.div_ceil(DXT_BLOCK_EDGE) * height.div_ceil(DXT_BLOCK_EDGE) * block
    } else if matches!(bits_per_pixel, 16 | 24 | 32) {
        width * height * (bits_per_pixel / 8)
    } else {
        return None;
    };
    Some(dds_header::SIZE + payload)
}

impl RfoFont {
    /// Parses a compressed `.rfz` font file (or an already-decompressed `YABX` `.rfo` slice).
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let owned;
        let raw: &[u8] = if bytes.len() >= MAGIC_LENGTH && &bytes[0..MAGIC_LENGTH] == RFZ_MAGIC {
            owned = decompress_rfz(bytes)?;
            &owned
        } else if bytes.len() >= MAGIC_LENGTH && &bytes[0..MAGIC_LENGTH] == YABX_MAGIC {
            bytes
        } else {
            return None;
        };

        let yabx_database = YabxDatabase::parse(raw)?;
        let font_database = yabx_database.by_class("ruhuna::Database").next()?;
        let database_flags = font_database.u32_field("flags");
        let point = font_database.u32_field("point") as f32;
        let max_ascent = font_database.u32_field("max_ascent") as f32;
        let max_descent = font_database.u32_field("max_descent") as f32;
        let glyph_margin = font_database.u32_field("glyph_margin") as f32;
        let texture_page_count = font_database.u32_field("tex_page") as usize;

        let mut glyphs = HashMap::with_capacity(font_database.u32_field("glyph_cnt") as usize);
        for g in yabx_database.by_class("ruhuna::Glyph") {
            let code = g.u32_field("code");
            if code == 0 {
                continue;
            }
            glyphs.insert(
                code,
                RfoGlyph {
                    page: g.u16_field("page"),
                    cell_increment_x: g.u16_field("cell_inc_x") as i16,
                    origin_x: g.u16_field("origin_x") as i16,
                    origin_y: g.u16_field("origin_y") as i16,
                    box_x1: g.u16_field("box_x1"),
                    box_y1: g.u16_field("box_y1"),
                    box_x2: g.u16_field("box_x2"),
                    box_y2: g.u16_field("box_y2"),
                },
            );
        }

        // Index embedded DDS atlas pages sequentially after the YABX body (decoded lazily on draw).
        let mut pages = Vec::with_capacity(texture_page_count);
        let mut search = 0usize;
        while pages.len() < texture_page_count && search + dds_header::SIZE <= raw.len() {
            let Some(relative) = raw[search..].windows(MAGIC_LENGTH).position(|w| w == DDS_MAGIC) else {
                break;
            };
            let offset = search + relative;
            if let Some(blob_length) = dds_blob_length(&raw[offset..])
                && offset + blob_length <= raw.len()
            {
                pages.push(LazyGlyphPage::new(raw[offset..offset + blob_length].to_vec()));
                search = offset + blob_length;
                continue;
            }
            search = offset + MAGIC_LENGTH;
        }

        if point <= 0.0 || glyphs.is_empty() || pages.is_empty() {
            return None;
        }

        let nominal_point = (point * PIXELS_PER_POINT + 0.5).trunc().max(max_ascent + max_descent);
        Some(Self { database_flags, nominal_point, point, max_ascent, max_descent, glyph_margin, glyphs, pages })
    }

    /// Number of embedded DDS glyph atlas pages in this font.
    #[inline]
    #[must_use]
    pub const fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Returns the lazily decoded atlas page `index`.
    #[inline]
    #[must_use]
    pub fn page(&self, index: usize) -> Option<&GpuTexture> {
        self.pages.get(index)?.get()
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
        (self.point * PIXELS_PER_POINT + 0.5).trunc().max(self.line_height())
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
            return self.glyphs.get(&IDEOGRAPHIC_SPACE).copied();
        }
        if ch == '\u{3000}' {
            return self.glyphs.get(&u32::from(b' ')).copied();
        }
        // ASCII printable <-> fullwidth ASCII fallback (`0x21..=0x7E` <-> `0xFF01..=0xFF5E`).
        if (ASCII_PRINTABLE_FIRST..=ASCII_PRINTABLE_LAST).contains(&code) {
            return self.glyphs.get(&(code + ASCII_TO_FULLWIDTH)).copied();
        }
        if (FULLWIDTH_PRINTABLE_FIRST..=FULLWIDTH_PRINTABLE_LAST).contains(&code) {
            return self.glyphs.get(&(code - ASCII_TO_FULLWIDTH)).copied();
        }
        None
    }

    /// Measures advance width of `text` at `scale` (in framebuffer pixels).
    #[must_use]
    pub fn measure_width(&self, text: &str, scale: f32) -> f32 {
        let mut w = 0.0_f32;
        for ch in text.chars() {
            if let Some(g) = self.lookup(ch) {
                w += f32::from(g.cell_increment_x) * scale;
            } else if ch == ' ' {
                w += self.point * MISSING_SPACE_ADVANCE * scale;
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
        framebuffer: &mut Framebuffer,
        text: &str,
        mut pen_x: f32,
        line_bottom_y: f32,
        scale_x: f32,
        scale_y: f32,
        color: [f32; 4],
        clip: [f32; 4],
    ) {
        let flag_pad = f32::from(((self.database_flags & DATABASE_FLAG_VERTICAL_PAD) * 2) as u16);
        for ch in text.chars() {
            let Some(g) = self.lookup(ch) else {
                if ch == ' ' {
                    pen_x += self.point * MISSING_SPACE_ADVANCE * scale_x;
                }
                continue;
            };
            if g.has_bitmap()
                && let Some(texture) = self.page(usize::from(g.page))
            {
                // `chusanApp.exe` (`0x7cfd27..0x7cfd4d`): inclusive glyph box with a 1-px
                // bilinear atlas pad (`sx = box_x1 - 1`, `sw = (box_x2 - box_x1 + 1) + 2`).
                let texture_width = texture.width as f32;
                let texture_height = texture.height as f32;
                let bx1 = f32::from(g.box_x1);
                let by1 = f32::from(g.box_y1);
                let bx2 = f32::from(g.box_x2);
                let by2 = f32::from(g.box_y2);
                let sx = (bx1 - 1.0).max(0.0);
                let sy = (by1 - 1.0).max(0.0);
                let pad_l = bx1 - sx;
                let pad_t = by1 - sy;
                let sw = ((bx2 + GLYPH_BOX_END_PAD).min(texture_width) - sx).max(0.0);
                let sh = ((by2 + GLYPH_BOX_END_PAD).min(texture_height) - sy).max(0.0);

                // `0x7cc3de..0x7cc57a`:
                //   dx = pen_x + (origin_x - 1) * scale_x
                //   y_off = (max_ascent - origin_y + 4*f) - 2*f - (max_ascent + max_descent) + 3 - 1
                //         = -max_descent - origin_y + 2*f + 2
                let delta_x = pen_x + (f32::from(g.origin_x) - pad_l) * scale_x;
                let y_offset = -self.max_descent - f32::from(g.origin_y) + flag_pad + (GLYPH_VERTICAL_OFFSET - pad_t);
                let delta_y = line_bottom_y + y_offset * scale_y;
                let dw = sw * scale_x;
                let dh = sh * scale_y;

                blit_clipped(framebuffer, texture, (sx, sy, sw, sh), (delta_x, delta_y, dw, dh), clip, color);
            }
            pen_x += f32::from(g.cell_increment_x) * scale_x;
        }
    }
}

/// Blits a sprite clipped tightly to `clip = [x0, y0, x1, y1]` in framebuffer pixels.
fn blit_clipped(
    framebuffer: &mut Framebuffer,
    texture: &GpuTexture,
    source: (f32, f32, f32, f32),
    destination: (f32, f32, f32, f32),
    clip: [f32; 4],
    tint: [f32; 4],
) {
    let (sx, sy, sw, sh) = source;
    let (delta_x, delta_y, dw, dh) = destination;
    if dw <= MINIMUM_DRAWN_SIZE || dh <= MINIMUM_DRAWN_SIZE || sw <= 0.0 || sh <= 0.0 {
        return;
    }
    let cx0 = delta_x.max(clip[0]);
    let cy0 = delta_y.max(clip[1]);
    let cx1 = (delta_x + dw).min(clip[2]);
    let cy1 = (delta_y + dh).min(clip[3]);
    if cx1 <= cx0 + MINIMUM_DRAWN_SIZE || cy1 <= cy0 + MINIMUM_DRAWN_SIZE {
        return;
    }
    let u_scale = sw / dw;
    let v_scale = sh / dh;
    let clipped_source_x = sx + (cx0 - delta_x) * u_scale;
    let clipped_source_y = sy + (cy0 - delta_y) * v_scale;
    let clipped_source_width = (cx1 - cx0) * u_scale;
    let clipped_source_height = (cy1 - cy0) * v_scale;
    framebuffer.blit_2d_sprite(texture, (clipped_source_x, clipped_source_y, clipped_source_width, clipped_source_height), (cx0, cy0, cx1 - cx0, cy1 - cy0), tint, BlendMode::Alpha);
}

impl RfoFontPack {
    /// Registers the standard HUD point sizes (`14, 18, 24, 32, 60`) from `<data_directory>/A000/font/`.
    ///
    /// Each `.rfz` stream is decompressed and its DDS glyph pages decoded lazily on first draw.
    #[must_use]
    pub fn load_from_data_directory(data_directory: &Path) -> Option<Self> {
        let font_directory = data_directory.join("A000/font");
        if !font_directory.is_dir() {
            return None;
        }
        let mut fonts = Vec::new();
        for point in HUD_POINT_SIZES {
            let path = font_directory.join(format!("RFO_SEGAKAKUGOTHIC_DB_{point}pt.rfz"));
            if path.is_file() {
                fonts.push(LazyRfoFont { nominal_point: point as f32, path, font: OnceLock::new() });
            }
        }
        if fonts.is_empty() {
            return None;
        }
        fonts.sort_by(|a, b| a.nominal_point.total_cmp(&b.nominal_point));
        Some(Self { fonts })
    }

    /// Picks the best native pixel-height font for `target_px` (smallest font `>= target_px * 0.92`,
    /// or the largest loaded font).
    #[must_use]
    pub fn pick_font(&self, target_px: f32) -> Option<&RfoFont> {
        let entry = self
            .fonts
            .iter()
            .find(|f| f.expected_line_height() >= target_px * SMALLEST_FONT_SHARE_OF_TARGET)
            .or_else(|| self.fonts.last())?;
        entry.get()
    }

    /// Picks the exact `.rfz` font matching a SurfRide `FONT` chunk's nominal point size
    /// (e.g. `14`, `18`, `24`, `32`, `60`).
    #[must_use]
    pub fn pick_font_for_point(&self, point: f32) -> Option<&RfoFont> {
        let entry = self
            .fonts
            .iter()
            .find(|f| (f.nominal_point - point).abs() < NOMINAL_POINT_TOLERANCE || (f.expected_cell_height() - point).abs() <= CELL_HEIGHT_TOLERANCE);
        if let Some(found) = entry {
            return found.get();
        }
        self.pick_font(point)
    }

    /// Renders a [`SurfRideTextSlot`] directly into `framebuffer` using the authentic SEGA Kaku Gothic DB
    /// bitmap fonts. Returns `true` if the slot was rendered; returns `false` if any required
    /// glyph is missing (allowing the caller to keep the slot for fallback rendering).
    pub fn draw_text_slot(
        &self,
        framebuffer: &mut Framebuffer,
        viewport: [f32; 4],
        slot: &SurfRideTextSlot,
        animation_time: f32,
    ) -> bool {
        if slot.text.is_empty() || slot.color[3] <= MINIMUM_VISIBLE_ALPHA {
            return true;
        }

        let x = slot.rectangle[0];
        let y = slot.rectangle[1];
        let w = slot.rectangle[2].max(MINIMUM_BOX_WIDTH);
        let raw_height = slot.rectangle[3];
        let h = raw_height.max(MINIMUM_BOX_HEIGHT);
        let scene_to_px_x = viewport[2] / SCENE_WIDTH;
        let scene_to_px_y = viewport[3] / SCENE_HEIGHT;
        let font_parameter = slot.font_parameter.as_ref();

        let (fallback_font_size, base_color, use_marquee, default_shadow) = match slot.cast_name.as_str() {
            "T_music_title" => (
                (raw_height * slot_style::music_title::HEIGHT_SHARE).clamp(slot_style::music_title::MINIMUM_SIZE, slot_style::music_title::MAXIMUM_SIZE),
                [slot_style::music_title::RED, slot_style::music_title::GREEN, slot_style::music_title::BLUE, slot.color[3]],
                true,
                false,
            ),
            "T_music_artist" => (
                (raw_height * slot_style::music_artist::HEIGHT_SHARE).clamp(slot_style::music_artist::MINIMUM_SIZE, slot_style::music_artist::MAXIMUM_SIZE),
                [slot_style::music_artist::RED, slot_style::music_artist::GREEN, slot_style::music_artist::BLUE, slot.color[3]],
                true,
                false,
            ),
            "T_player_name" => (
                (h * slot_style::player_name::HEIGHT_SHARE).clamp(slot_style::player_name::MINIMUM_SIZE, slot_style::player_name::MAXIMUM_SIZE),
                [slot_style::player_name::RED, slot_style::player_name::GREEN, slot_style::player_name::BLUE, slot.color[3]],
                false,
                false,
            ),
            "T_team_name" => (
                (h * slot_style::team_name::HEIGHT_SHARE).clamp(slot_style::team_name::MINIMUM_SIZE, slot_style::team_name::MAXIMUM_SIZE),
                [slot_style::team_name::RED, slot_style::team_name::GREEN, slot_style::team_name::BLUE, slot.color[3]],
                false,
                true,
            ),
            "T_player_title" => (
                (h * slot_style::player_title::HEIGHT_SHARE).clamp(slot_style::player_title::MINIMUM_SIZE, slot_style::player_title::MAXIMUM_SIZE),
                [slot_style::player_title::RED, slot_style::player_title::GREEN, slot_style::player_title::BLUE, slot.color[3]],
                true,
                false,
            ),
            "T_music_box_jacket_level_world_end" => (
                (h * slot_style::worlds_end_attribute::HEIGHT_SHARE).clamp(slot_style::worlds_end_attribute::MINIMUM_SIZE, slot_style::worlds_end_attribute::MAXIMUM_SIZE),
                [slot_style::worlds_end_attribute::RED, slot_style::worlds_end_attribute::GREEN, slot_style::worlds_end_attribute::BLUE, slot.color[3]],
                false,
                false,
            ),
            "TXT_skill_name" => (
                (h * slot_style::skill_name::HEIGHT_SHARE).clamp(slot_style::skill_name::MINIMUM_SIZE, slot_style::skill_name::MAXIMUM_SIZE),
                [slot_style::skill_name::RED, slot_style::skill_name::GREEN, slot_style::skill_name::BLUE, slot.color[3]],
                true,
                true,
            ),
            "TXT_skill_detail" => (
                (h * slot_style::skill_detail::HEIGHT_SHARE).clamp(slot_style::skill_detail::MINIMUM_SIZE, slot_style::skill_detail::MAXIMUM_SIZE),
                [slot_style::skill_detail::RED, slot_style::skill_detail::GREEN, slot_style::skill_detail::BLUE, slot.color[3]],
                false,
                false,
            ),
            _ => {
                let fp_size = font_parameter
                    .filter(|p| p.point_size[1] > 1.0)
                    .map_or((h * slot_style::other::HEIGHT_SHARE).clamp(slot_style::other::MINIMUM_SIZE, slot_style::other::MAXIMUM_SIZE), |p| {
                        (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(MINIMUM_SCENE_FONT_SCALE, MAXIMUM_SCENE_FONT_SCALE)).clamp(slot_style::other::MINIMUM_SIZE, h.max(slot_style::other::MAXIMUM_SIZE))
                    });
                (fp_size, slot.color, false, false)
            }
        };

        let shadow_specification = if let Some(p) = font_parameter.filter(|p| p.display_shadow) {
            let mut delta_x = p.shadow_offset[0] * scene_to_px_x;
            let mut delta_y = p.shadow_offset[1] * scene_to_px_y;
            if delta_x.abs() < MINIMUM_SHADOW_OFFSET && delta_y.abs() < MINIMUM_SHADOW_OFFSET {
                delta_x = REPLACED_SHADOW_OFFSET * scene_to_px_x.max(MINIMUM_SHADOW_SCALE);
                delta_y = REPLACED_SHADOW_OFFSET * scene_to_px_y.max(MINIMUM_SHADOW_SCALE);
            }
            Some((
                delta_x,
                delta_y,
                [p.shadow_color[0], p.shadow_color[1], p.shadow_color[2], p.shadow_color[3] * slot.color[3]],
            ))
        } else if default_shadow {
            Some((
                DEFAULT_SHADOW_OFFSET * scene_to_px_x.max(MINIMUM_SHADOW_SCALE),
                DEFAULT_SHADOW_OFFSET * scene_to_px_y.max(MINIMUM_SHADOW_SCALE),
                [0.0, 0.0, 0.0, slot.color[3] * DEFAULT_SHADOW_ALPHA],
            ))
        } else {
            None
        };

        let outline_specification = font_parameter.filter(|p| p.outline > MINIMUM_OUTLINE).map(|p| {
            let r = (p.outline * scene_to_px_y).clamp(MINIMUM_OUTLINE_RADIUS, MAXIMUM_OUTLINE_RADIUS);
            (
                r,
                [p.outline_color[0], p.outline_color[1], p.outline_color[2], p.outline_color[3] * slot.color[3]],
            )
        });

        // Exact `chusanApp.exe` `FontText::draw` scissor (`0x7c55b6..0x7c564d`):
        // strict horizontal `[x, x + w]` clip (zero horizontal bleed) with `±0.5*h` vertical pad
        // so ascenders/descenders and shadows aren't clipped at the top/bottom of the cast box.
        let clip = [x, y - CLIP_TOP_PAD * h, x + w, y + CLIP_BOTTOM * h];
        let is_rich = slot.cast_name == "TXT_skill_detail" || slot.text.contains("$n") || slot.text.contains("$c");

        let resolve_font_and_scale = |fallback_px: f32| -> Option<(&RfoFont, f32, f32)> {
            if let Some(point) = slot.font_point_size {
                let font = self.pick_font_for_point(point)?;
                let sx = slot.cast_scale[0].max(MINIMUM_CAST_SCALE) * slot.font_scale_x.max(MINIMUM_FONT_SCALE);
                let sy = slot.cast_scale[1].max(MINIMUM_CAST_SCALE) * slot.font_scale.max(MINIMUM_FONT_SCALE);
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
            let max_line_font = (h / (line_count * RICH_LINE_HEIGHT)).clamp(MINIMUM_RICH_FONT_SIZE, MAXIMUM_FITTED_RICH_FONT_SIZE);
            let rich_fallback = font_parameter
                .filter(|p| p.point_size[1] > 1.0)
                .map_or(fallback_font_size, |p| {
                    (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(MINIMUM_SCENE_FONT_SCALE, MAXIMUM_SCENE_FONT_SCALE)).clamp(MINIMUM_RICH_FONT_SIZE, MAXIMUM_SCENE_RICH_FONT_SIZE)
                })
                .min(max_line_font);

            let Some((font, scale_x, scale_y)) = resolve_font_and_scale(rich_fallback) else {
                return false;
            };
            let line_height = font.cell_height() * scale_y;
            let total_height = line_height * lines.len() as f32;
            let valign_y = match slot.valign {
                TextSlotVAlign::Top => 0.0,
                TextSlotVAlign::Middle => ((h - total_height) * 0.5).trunc(),
                TextSlotVAlign::Bottom => h - total_height,
            };
            let draw_rich_pass = |framebuffer: &mut Framebuffer, delta_x: f32, delta_y: f32, override_color: Option<[f32; 4]>| {
                for (li, spans) in lines.iter().enumerate() {
                    let line_width: f32 = spans.iter().map(|(s, _)| font.measure_width(s, scale_x)).sum();
                    let mut pen_x = match slot.align {
                        TextSlotAlign::Left => x,
                        TextSlotAlign::Center => x + (w - line_width) * 0.5,
                        TextSlotAlign::Right => x + w - line_width,
                    } + delta_x;
                    let line_bottom_y = y + valign_y + (li as f32 + 1.0) * line_height + delta_y;
                    for (segment, color) in spans {
                        font.draw_line(
                            framebuffer,
                            segment,
                            pen_x,
                            line_bottom_y,
                            scale_x,
                            scale_y,
                            override_color.unwrap_or(*color),
                            clip,
                        );
                        pen_x += font.measure_width(segment, scale_x);
                    }
                }
            };
            if let Some((delta_x, delta_y, sh)) = shadow_specification {
                draw_rich_pass(framebuffer, delta_x, delta_y, Some(sh));
            }
            if let Some((r, oc)) = outline_specification {
                for (ox, oy) in OUTLINE_DIRECTIONS {
                    draw_rich_pass(framebuffer, ox * r, oy * r, Some(oc));
                }
            }
            draw_rich_pass(framebuffer, 0.0, 0.0, None);
            return true;
        }

        let Some((font, scale_x, scale_y)) = resolve_font_and_scale(fallback_font_size) else {
            return false;
        };
        let text_width = font.measure_width(&slot.text, scale_x);
        let line_height = font.cell_height() * scale_y;
        let box_height = if raw_height > 0.0 { raw_height } else { h };

        // Exact `chusanApp.exe` `FontText::layout` vertical placement (`0x7c72e7..0x7c731c`, `0x7c6f64`):
        // `line_bottom_y = y + valign_y + line_height`.
        let valign_y = match slot.valign {
            TextSlotVAlign::Top => 0.0,
            TextSlotVAlign::Middle => ((box_height - line_height) * 0.5).trunc(),
            TextSlotVAlign::Bottom => box_height - line_height,
        };
        let line_bottom_y = y + valign_y + line_height;

        // Exact `chusanApp.exe` `noWrapPutMode == 4` marquee (`0x7c45c2..0x7c484b`, `0x7bb0c4`):
        // triggers whenever `text_width > w`, loops with a 3-ideographic-space gap, default
        // `scrollSpeed = 40` scene px/s and `scrollWait = 1` s.
        let scrolling = (use_marquee || font_parameter.is_some_and(|p| p.no_wrap_put_mode == NO_WRAP_MODE_MARQUEE)) && text_width > w;
        let marquee_speed = font_parameter
            .filter(|p| p.scroll_speed > MINIMUM_SCROLL_SPEED)
            .map_or(DEFAULT_SCROLL_SPEED, |p| p.scroll_speed)
            * slot.cast_scale[0].max(MINIMUM_CAST_SCALE);

        let draw_pass = |framebuffer: &mut Framebuffer, delta_x: f32, delta_y: f32, color: [f32; 4]| {
            if scrolling {
                let gap = font
                    .measure_width("\u{3000}\u{3000}\u{3000}", scale_x)
                    .max(font.cell_height() * MARQUEE_GAP_CELLS * scale_x);
                let cycle = text_width + gap;
                let wait = font_parameter.map_or(DEFAULT_SCROLL_WAIT_SECONDS, |p| p.scroll_wait.max(0.0));
                let scroll_duration = cycle / marquee_speed.max(1.0);
                let period = wait + scroll_duration;
                let phase = animation_time.rem_euclid(period);
                let offset = if phase < wait { 0.0 } else { (phase - wait) * marquee_speed };
                let x0 = x - offset + delta_x;
                font.draw_line(framebuffer, &slot.text, x0, line_bottom_y + delta_y, scale_x, scale_y, color, clip);
                if x0 + text_width < x + w {
                    font.draw_line(framebuffer, &slot.text, x0 + cycle, line_bottom_y + delta_y, scale_x, scale_y, color, clip);
                }
            } else {
                let start_x = match slot.align {
                    TextSlotAlign::Left => x,
                    TextSlotAlign::Center => x + (w - text_width) * 0.5,
                    TextSlotAlign::Right => x + w - text_width,
                } + delta_x;
                font.draw_line(framebuffer, &slot.text, start_x, line_bottom_y + delta_y, scale_x, scale_y, color, clip);
            }
        };

        if let Some((delta_x, delta_y, sh)) = shadow_specification {
            draw_pass(framebuffer, delta_x, delta_y, sh);
        }
        if let Some((r, oc)) = outline_specification {
            for (ox, oy) in OUTLINE_DIRECTIONS {
                draw_pass(framebuffer, ox * r, oy * r, oc);
            }
        }
        draw_pass(framebuffer, 0.0, 0.0, base_color);
        true
    }
}

const OUTLINE_DIRECTIONS: [(f32, f32); 8] = [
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
    let mut current_color = base_color;
    let mut current_buffer = String::new();
    let bytes = normalized.as_bytes();
    let mut i = 0usize;

    let flush = |buffer: &mut String, color: [f32; 4], lines: &mut Vec<Vec<(String, [f32; 4])>>| {
        if !buffer.is_empty()
            && let Some(last) = lines.last_mut()
        {
            last.push((std::mem::take(buffer), color));
        }
    };

    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'n' | b'N' => {
                    flush(&mut current_buffer, current_color, &mut lines);
                    lines.push(Vec::new());
                    i += MARKUP_TAG_LENGTH;
                    continue;
                }
                b'c' | b'C' => {
                    flush(&mut current_buffer, current_color, &mut lines);
                    if i + MARKUP_TAG_LENGTH < bytes.len() && bytes[i + MARKUP_TAG_LENGTH] == b'['
                        && let Some(close) = normalized[i + COLOR_TAG_START_LENGTH..].find(']')
                    {
                        let hex = &normalized[i + COLOR_TAG_START_LENGTH..i + COLOR_TAG_START_LENGTH + close];
                        if let Some(c) = parse_hex_color(hex, base_color[3]) {
                            current_color = c;
                        }
                        i = i + COLOR_TAG_START_LENGTH + close + 1;
                        continue;
                    }
                    current_color = base_color;
                    i += MARKUP_TAG_LENGTH;
                    continue;
                }
                _ => {}
            }
        }
        if let Some(ch) = normalized[i..].chars().next() {
            current_buffer.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    flush(&mut current_buffer, current_color, &mut lines);
    lines
}

fn parse_hex_color(hex: &str, alpha_multiplier: f32) -> Option<[f32; 4]> {
    let h = hex.trim();
    if h.len() != RGB_HEX_LENGTH && h.len() != RGBA_HEX_LENGTH {
        return None;
    }
    let r = f32::from(u8::from_str_radix(&h[0..2], HEX_RADIX).ok()?) / 255.0;
    let g = f32::from(u8::from_str_radix(&h[2..4], HEX_RADIX).ok()?) / 255.0;
    let b = f32::from(u8::from_str_radix(&h[4..6], HEX_RADIX).ok()?) / 255.0;
    let a = if h.len() == RGBA_HEX_LENGTH {
        f32::from(u8::from_str_radix(&h[6..8], HEX_RADIX).ok()?) / 255.0
    } else {
        1.0
    };
    Some([r, g, b, a * alpha_multiplier])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_chunithm_rfz_fonts_if_present() {
        let font_directory = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data/A000/font");
        if !font_directory.is_dir() {
            return;
        }
        for (point, expected_line_height) in [(14u32, 13.0), (18, 19.0), (24, 24.0), (32, 32.0), (60, 60.0)] {
            let path = font_directory.join(format!("RFO_SEGAKAKUGOTHIC_DB_{point}pt.rfz"));
            let bytes = std::fs::read(&path).expect("read .rfz");
            let font = RfoFont::parse(&bytes).unwrap_or_else(|| panic!("failed to parse {path:?}"));
            assert!(font.point > 0.0);
            assert!((font.line_height() - expected_line_height).abs() <= 1.0, "{point}pt line_height");
            assert!(font.page_count() > 0, "{point}pt must have DDS pages");
            assert!(font.page(0).is_some(), "{point}pt page 0 must decode");
            assert!(font.lookup('P').is_some(), "{point}pt missing 'P'");
            assert!(font.lookup('あ').is_some(), "{point}pt missing 'あ'");
            assert!(font.supports_text("Polaris"), "{point}pt must support 'Polaris'");
            assert!(font.supports_text("千本桜 / 黒うさP"), "{point}pt must support Japanese title");
        }
    }
}
