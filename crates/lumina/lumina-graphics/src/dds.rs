//! Pure-Rust DDS decoder for UMIGURI's shipped playfield textures.
//!
//! Supports the exact four formats present in `UMIGURI_NEXT`:
//! - `DXT1` (BC1)
//! - `DXT5` (BC3)
//! - Uncompressed 24-bit BGR (`bpp = 24`, `R=0x00ff0000`)
//! - Uncompressed 32-bit BGRA (`bpp = 32`, `R=0x00ff0000, A=0xff000000`)

#![expect(clippy::cast_precision_loss, reason = "texture dimensions are <= 2048px")]

/// Mip levels built below the base level when the caller names no limit.
const DEFAULT_MIP_LEVELS: usize = 6;

/// Size of the `DDS ` magic and the `DDS_HEADER` before the pixel data.
const HEADER_SIZE: usize = 128;
/// Byte offsets of the header fields, counted from the magic.
mod header {
    pub const HEIGHT: usize = 12;
    pub const WIDTH: usize = 16;
    pub const PIXEL_FORMAT_FLAGS: usize = 80;
    pub const FOURCC: usize = 84;
    pub const BITS_PER_PIXEL: usize = 88;
    pub const RED_MASK: usize = 92;
    pub const GREEN_MASK: usize = 96;
    pub const BLUE_MASK: usize = 100;
    pub const ALPHA_MASK: usize = 104;
}
/// `DDPF_FOURCC`: the pixel format is named by its four character code.
const PIXEL_FORMAT_FOURCC: u32 = 0x4;
/// Bytes per pixel of the uncompressed 24-bit BGR format.
const BYTES_PER_BGR_PIXEL: usize = 3;

/// Uncompressed 16-bit `A4R4G4B4` pixels.
mod a4r4g4b4 {
    pub const RED_MASK: u32 = 0x0f00;
    pub const GREEN_MASK: u32 = 0x00f0;
    pub const BLUE_MASK: u32 = 0x000f;
    pub const ALPHA_MASK: u32 = 0xf000;
    /// The four bits of one channel after shifting it down.
    pub const CHANNEL_MASK: u16 = 0x0f;
    /// Scales a channel from `0..=15` to `0..=255`.
    pub const CHANNEL_TO_BYTE: u16 = 17;
}

/// 16-bit colour endpoints of the DXT blocks: 5 bits red, 6 bits green, 5 bits blue.
mod rgb565 {
    pub const RED_SHIFT: u16 = 11;
    pub const GREEN_SHIFT: u16 = 5;
    pub const RED_BLUE_MASK: u16 = 0x1f;
    pub const GREEN_MASK: u16 = 0x3f;
}

/// Width and height of a DXT block in pixels.
const BLOCK_EDGE: usize = 4;
/// Bytes per `DXT1` (BC1) block: two colour endpoints and the colour indices.
const DXT1_BLOCK_SIZE: usize = 8;
/// Bytes per `DXT5` (BC3) block: an alpha block followed by a colour block.
const DXT5_BLOCK_SIZE: usize = 16;
/// Bits per pixel that select one of the four palette colours.
const COLOR_INDEX_BITS: usize = 2;
const COLOR_INDEX_MASK: u32 = 3;
/// Bits per pixel that select one of the [`ALPHA_PALETTE_LENGTH`] alpha values.
const ALPHA_INDEX_BITS: usize = 3;
const ALPHA_INDEX_MASK: u64 = 7;
const ALPHA_PALETTE_LENGTH: usize = 8;
/// Interpolation steps between the alpha endpoints when all eight values come from them.
const EIGHT_ALPHA_STEPS: usize = 7;
/// Interpolation steps when only six values do and the last two are `0` and `255`.
const SIX_ALPHA_STEPS: usize = 5;
/// Texture coordinate wrap mode matching UMIGURI's WebGL presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapMode {
    Clamp,
    Repeat,
    MirroredRepeat,
}

/// Single downsampled mipmap level (`width × height` RGBA8).
#[derive(Debug, Clone)]
pub struct MipLevel {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Decoded RGBA8 texture (`row 0` = top of image, matching `UNPACK_FLIP_Y_WEBGL = false`).
#[derive(Debug, Clone)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    /// Tightly packed `[R, G, B, A]` bytes, length `width * height * 4`.
    pub rgba: Vec<u8>,
    /// Precomputed 2×2 box-filtered mipmap chain for levels `1..`.
    pub mips: Vec<MipLevel>,
}

impl Texture {
    /// Creates a texture from straight RGBA8 bytes (`width * height * 4`), precomputing mipmaps.
    /// Returns a 1×1 transparent fallback if dimensions or byte length are invalid.
    #[must_use]
    pub fn from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        let Some(expected) = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4)) else {
            return Self::fallback();
        };
        if width == 0 || height == 0 || rgba.len() != expected {
            return Self::fallback();
        }
        let mips = build_mip_chain(width, height, &rgba, DEFAULT_MIP_LEVELS);
        Self { width, height, rgba, mips }
    }

    /// As [`Self::from_rgba`] without a mipmap chain, for 2D sprites such as the HUD jacket.
    #[must_use]
    pub fn from_rgba_2d(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        let Some(expected) = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4)) else {
            return Self::fallback();
        };
        if width == 0 || height == 0 || rgba.len() != expected {
            return Self::fallback();
        }
        Self { width, height, rgba, mips: Vec::new() }
    }

    /// Decodes a `.dds` byte slice into straight RGBA8 with up to 6 mip levels.
    /// Returns a 1×1 transparent fallback if malformed.
    #[must_use]
    pub fn from_dds(bytes: &[u8]) -> Self {
        Self::from_dds_mips(bytes, DEFAULT_MIP_LEVELS)
    }

    /// Decodes a `.dds` byte slice into straight RGBA8 with at most `max_mips` mip levels.
    /// Returns a 1×1 transparent fallback if malformed.
    #[must_use]
    pub fn from_dds_mips(bytes: &[u8], max_mips: usize) -> Self {
        let Some((width, height, rgba)) = Self::decode_dds(bytes) else {
            return Self::fallback();
        };
        let mips = if max_mips == 0 {
            Vec::new()
        } else {
            build_mip_chain(width, height, &rgba, max_mips)
        };
        Self { width, height, rgba, mips }
    }

    /// As [`Self::from_dds`] without the mipmap chain, for textures only drawn by 2D sprite blits,
    /// which never sample mip levels (saves a third of the decoded size).
    #[must_use]
    pub fn from_dds_2d(bytes: &[u8]) -> Self {
        Self::from_dds_mips(bytes, 0)
    }

    /// Reads `(width, height)` directly from a `.dds` header without decoding pixel data.
    #[must_use]
    pub fn dds_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
        if bytes.len() < HEADER_SIZE || &bytes[0..4] != b"DDS " {
            return None;
        }
        let height = u32::from_le_bytes([bytes[header::HEIGHT], bytes[header::HEIGHT + 1], bytes[header::HEIGHT + 2], bytes[header::HEIGHT + 3]]);
        let width = u32::from_le_bytes([bytes[header::WIDTH], bytes[header::WIDTH + 1], bytes[header::WIDTH + 2], bytes[header::WIDTH + 3]]);
        (width > 0 && height > 0).then_some((width, height))
    }

    /// Decodes a `.dds` byte slice into `(width, height, rgba)`, or `None` if malformed.
    #[must_use]
    pub fn decode_dds(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
        if bytes.len() < HEADER_SIZE || &bytes[0..4] != b"DDS " {
            return None;
        }
        let height = u32::from_le_bytes([bytes[header::HEIGHT], bytes[header::HEIGHT + 1], bytes[header::HEIGHT + 2], bytes[header::HEIGHT + 3]]);
        let width = u32::from_le_bytes([bytes[header::WIDTH], bytes[header::WIDTH + 1], bytes[header::WIDTH + 2], bytes[header::WIDTH + 3]]);
        if width == 0 || height == 0 {
            return None;
        }
        let playfield_flags = u32::from_le_bytes([bytes[header::PIXEL_FORMAT_FLAGS], bytes[header::PIXEL_FORMAT_FLAGS + 1], bytes[header::PIXEL_FORMAT_FLAGS + 2], bytes[header::PIXEL_FORMAT_FLAGS + 3]]);
        let fourcc = &bytes[header::FOURCC..header::FOURCC + 4];
        let bits_per_pixel = u32::from_le_bytes([bytes[header::BITS_PER_PIXEL], bytes[header::BITS_PER_PIXEL + 1], bytes[header::BITS_PER_PIXEL + 2], bytes[header::BITS_PER_PIXEL + 3]]);
        let r_mask = u32::from_le_bytes([bytes[header::RED_MASK], bytes[header::RED_MASK + 1], bytes[header::RED_MASK + 2], bytes[header::RED_MASK + 3]]);
        let g_mask = u32::from_le_bytes([bytes[header::GREEN_MASK], bytes[header::GREEN_MASK + 1], bytes[header::GREEN_MASK + 2], bytes[header::GREEN_MASK + 3]]);
        let b_mask = u32::from_le_bytes([bytes[header::BLUE_MASK], bytes[header::BLUE_MASK + 1], bytes[header::BLUE_MASK + 2], bytes[header::BLUE_MASK + 3]]);
        let a_mask = u32::from_le_bytes([bytes[header::ALPHA_MASK], bytes[header::ALPHA_MASK + 1], bytes[header::ALPHA_MASK + 2], bytes[header::ALPHA_MASK + 3]]);
        let data = &bytes[HEADER_SIZE..];

        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        if (playfield_flags & PIXEL_FORMAT_FOURCC) != 0 {
            match fourcc {
                b"DXT1" => decode_dxt1(data, width as usize, height as usize, &mut rgba),
                b"DXT5" => decode_dxt5(data, width as usize, height as usize, &mut rgba),
                _ => return None,
            }
        } else if bits_per_pixel == 16 && r_mask == a4r4g4b4::RED_MASK && g_mask == a4r4g4b4::GREEN_MASK && b_mask == a4r4g4b4::BLUE_MASK && a_mask == a4r4g4b4::ALPHA_MASK {
            // Uncompressed 16-bit `A4R4G4B4` (used by CHUNITHM `.rfz` RFO bitmap font pages).
            let count = (width as usize) * (height as usize);
            for i in 0..count {
                let s = i * 2;
                if s + 2 > data.len() {
                    break;
                }
                let px = u16::from_le_bytes([data[s], data[s + 1]]);
                let d = i * 4;
                rgba[d] = (((px >> 8) & a4r4g4b4::CHANNEL_MASK) * a4r4g4b4::CHANNEL_TO_BYTE) as u8;
                rgba[d + 1] = (((px >> 4) & a4r4g4b4::CHANNEL_MASK) * a4r4g4b4::CHANNEL_TO_BYTE) as u8;
                rgba[d + 2] = ((px & a4r4g4b4::CHANNEL_MASK) * a4r4g4b4::CHANNEL_TO_BYTE) as u8;
                rgba[d + 3] = (((px >> 12) & a4r4g4b4::CHANNEL_MASK) * a4r4g4b4::CHANNEL_TO_BYTE) as u8;
            }
        } else if bits_per_pixel == 24 {
            let count = (width as usize) * (height as usize);
            for i in 0..count {
                let s = i * BYTES_PER_BGR_PIXEL;
                if s + BYTES_PER_BGR_PIXEL > data.len() {
                    break;
                }
                let d = i * 4;
                rgba[d] = data[s + 2];
                rgba[d + 1] = data[s + 1];
                rgba[d + 2] = data[s];
                rgba[d + 3] = 255;
            }
        } else if bits_per_pixel == 32 {
            let count = (width as usize) * (height as usize);
            for i in 0..count {
                let s = i * 4;
                if s + 4 > data.len() {
                    break;
                }
                let d = i * 4;
                rgba[d] = data[s + 2];
                rgba[d + 1] = data[s + 1];
                rgba[d + 2] = data[s];
                rgba[d + 3] = data[s + 3];
            }
        } else {
            return None;
        }

        Some((width, height, rgba))
    }

    #[must_use]
    fn fallback() -> Self {
        Self { width: 1, height: 1, rgba: vec![0, 0, 0, 0], mips: Vec::new() }
    }

    /// Returns `(width, height, rgba)` for the requested mipmap `lod` (`0` = full resolution).
    #[inline]
    #[must_use]
    pub fn mip_level(&self, lod: usize) -> (u32, u32, &[u8]) {
        if lod == 0 || self.mips.is_empty() {
            (self.width, self.height, &self.rgba)
        } else {
            let m = &self.mips[(lod - 1).min(self.mips.len() - 1)];
            (m.width, m.height, &m.rgba)
        }
    }

    /// Samples the texture at normalized `(u, v)` using fast nearest-neighbor lookup.
    #[inline]
    #[must_use]
    pub fn sample(&self, u: f32, v: f32, wrap_u: WrapMode, wrap_v: WrapMode) -> [u8; 4] {
        let u = apply_wrap(u, wrap_u);
        let v = apply_wrap(v, wrap_v);
        let texture_width = self.width as usize;
        let texture_height = self.height as usize;
        let tx = ((u * self.width as f32) as usize).min(texture_width - 1);
        let ty = ((v * self.height as f32) as usize).min(texture_height - 1);
        self.rgba.as_chunks::<4>().0[ty * texture_width + tx]
    }

    /// Bilinearly samples the texture at normalized `(u, v)`.
    #[inline]
    #[must_use]
    pub fn sample_bilinear(&self, u: f32, v: f32, wrap_u: WrapMode, wrap_v: WrapMode) -> [u8; 4] {
        let uu = apply_wrap(u, wrap_u);
        let vv = apply_wrap(v, wrap_v);
        let width = self.width as usize;
        let height = self.height as usize;
        let fx = (uu * width as f32 - 0.5).clamp(0.0, (width - 1) as f32);
        let fy = (vv * height as f32 - 0.5).clamp(0.0, (height - 1) as f32);
        let x0 = fx as usize;
        let y0 = fy as usize;
        let x1 = (x0 + 1).min(width - 1);
        let y1 = (y0 + 1).min(height - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;

        let i00 = (y0 * width + x0) * 4;
        let i10 = (y0 * width + x1) * 4;
        let i01 = (y1 * width + x0) * 4;
        let i11 = (y1 * width + x1) * 4;

        let mut out = [0u8; 4];
        for (ch, slot) in out.iter_mut().enumerate() {
            let top = f32::from(self.rgba[i00 + ch]) * (1.0 - tx) + f32::from(self.rgba[i10 + ch]) * tx;
            let bot = f32::from(self.rgba[i01 + ch]) * (1.0 - tx) + f32::from(self.rgba[i11 + ch]) * tx;
            *slot = (top * (1.0 - ty) + bot * ty).clamp(0.0, 255.0) as u8;
        }
        out
    }
}

/// Number of levels [`build_mip_chain`] produces for a `width × height` base and `max_mips` cap.
#[must_use]
pub fn mip_chain_length(width: u32, height: u32, max_mips: usize) -> usize {
    let (mut w, mut h) = (width.max(1), height.max(1));
    if w <= 1 && h <= 1 {
        return 0;
    }
    let mut n = 0;
    while n < max_mips {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        if nw == w && nh == h {
            break;
        }
        n += 1;
        (w, h) = (nw, nh);
        if w <= 2 && h <= 2 {
            break;
        }
    }
    n
}

impl Texture {
    /// The base level followed by the mip chain, as GPU upload levels.
    #[must_use]
    pub fn into_mesh_mips(self) -> Vec<gpui::MeshMip> {
        let mut out = Vec::with_capacity(1 + self.mips.len());
        out.push(gpui::MeshMip { width: self.width, height: self.height, rgba: self.rgba });
        out.extend(self.mips.into_iter().map(|m| gpui::MeshMip { width: m.width, height: m.height, rgba: m.rgba }));
        out
    }
}

#[inline]
fn apply_wrap(t: f32, mode: WrapMode) -> f32 {
    match mode {
        WrapMode::Clamp => t.clamp(0.0, 1.0),
        WrapMode::Repeat => t - t.floor(),
        WrapMode::MirroredRepeat => {
            let m = t - (t * 0.5).floor() * 2.0;
            if m > 1.0 { 2.0 - m } else { m }
        }
    }
}

/// Builds a 2×2 box-filtered mipmap chain (levels `1..=max_mips`) down to `min(w, h) == 1`.
fn build_mip_chain(width: u32, height: u32, base_rgba: &[u8], max_mips: usize) -> Vec<MipLevel> {
    let mut mips = Vec::with_capacity(max_mips);
    let mut current_width = width as usize;
    let mut current_height = height as usize;
    if current_width <= 1 && current_height <= 1 {
        return mips;
    }
    let mut previous: &[u8] = base_rgba;
    for _ in 0..max_mips {
        let next_width = (current_width / 2).max(1);
        let next_height = (current_height / 2).max(1);
        if next_width == current_width && next_height == current_height {
            break;
        }
        let mut next = vec![0u8; next_width * next_height * 4];
        let previous_px = previous.as_chunks::<4>().0;
        let next_px = next.as_chunks_mut::<4>().0;
        for y in 0..next_height {
            let sy0 = (y * 2).min(current_height - 1);
            let sy1 = (sy0 + 1).min(current_height - 1);
            let row0 = &previous_px[sy0 * current_width..];
            let row1 = &previous_px[sy1 * current_width..];
            let destination_row = &mut next_px[y * next_width..(y + 1) * next_width];
            for (x, destination) in destination_row.iter_mut().enumerate() {
                let sx0 = (x * 2).min(current_width - 1);
                let sx1 = (sx0 + 1).min(current_width - 1);
                let p00 = row0[sx0];
                let p10 = row0[sx1];
                let p01 = row1[sx0];
                let p11 = row1[sx1];
                let a_sum = u32::from(p00[3]) + u32::from(p10[3]) + u32::from(p01[3]) + u32::from(p11[3]);
                destination[3] = ((a_sum + 2) >> 2) as u8;
                if a_sum == 0 {
                    destination[0] = 0;
                    destination[1] = 0;
                    destination[2] = 0;
                } else {
                    for ch in 0..3 {
                        let c_sum = u32::from(p00[ch]) * u32::from(p00[3])
                            + u32::from(p10[ch]) * u32::from(p10[3])
                            + u32::from(p01[ch]) * u32::from(p01[3])
                            + u32::from(p11[ch]) * u32::from(p11[3]);
                        destination[ch] = ((c_sum + (a_sum >> 1)).checked_div(a_sum).unwrap_or(0)).min(255) as u8;
                    }
                }
            }
        }
        mips.push(MipLevel { width: next_width as u32, height: next_height as u32, rgba: next });
        current_width = next_width;
        current_height = next_height;
        previous = &mips.last().expect("just pushed").rgba;
        if current_width <= 2 && current_height <= 2 {
            break;
        }
    }
    mips
}

#[inline]
fn rgb565_to_rgb8(c: u16) -> [u8; 3] {
    let r = ((c >> rgb565::RED_SHIFT) & rgb565::RED_BLUE_MASK) as u8;
    let g = ((c >> rgb565::GREEN_SHIFT) & rgb565::GREEN_MASK) as u8;
    let b = (c & rgb565::RED_BLUE_MASK) as u8;
    [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)]
}

fn decode_dxt1(source: &[u8], width: usize, height: usize, destination: &mut [u8]) {
    let bw = width.div_ceil(BLOCK_EDGE);
    let bh = height.div_ceil(BLOCK_EDGE);
    for by in 0..bh {
        for bx in 0..bw {
            let offset = (by * bw + bx) * DXT1_BLOCK_SIZE;
            if offset + DXT1_BLOCK_SIZE > source.len() {
                return;
            }
            let c0 = u16::from_le_bytes([source[offset], source[offset + 1]]);
            let c1 = u16::from_le_bytes([source[offset + 2], source[offset + 3]]);
            let bits = u32::from_le_bytes([source[offset + 4], source[offset + 5], source[offset + 6], source[offset + 7]]);

            let rgb0 = rgb565_to_rgb8(c0);
            let rgb1 = rgb565_to_rgb8(c1);
            let mut palette = [[0u8; 4]; 4];
            palette[0] = [rgb0[0], rgb0[1], rgb0[2], 255];
            palette[1] = [rgb1[0], rgb1[1], rgb1[2], 255];
            if c0 > c1 {
                palette[2] = [
                    ((2 * u16::from(rgb0[0]) + u16::from(rgb1[0])) / 3) as u8,
                    ((2 * u16::from(rgb0[1]) + u16::from(rgb1[1])) / 3) as u8,
                    ((2 * u16::from(rgb0[2]) + u16::from(rgb1[2])) / 3) as u8,
                    255,
                ];
                palette[3] = [
                    ((u16::from(rgb0[0]) + 2 * u16::from(rgb1[0])) / 3) as u8,
                    ((u16::from(rgb0[1]) + 2 * u16::from(rgb1[1])) / 3) as u8,
                    ((u16::from(rgb0[2]) + 2 * u16::from(rgb1[2])) / 3) as u8,
                    255,
                ];
            } else {
                palette[2] = [
                    u8::midpoint(rgb0[0], rgb1[0]),
                    u8::midpoint(rgb0[1], rgb1[1]),
                    u8::midpoint(rgb0[2], rgb1[2]),
                    255,
                ];
                palette[3] = [0, 0, 0, 0];
            }

            for py in 0..BLOCK_EDGE {
                let y = by * BLOCK_EDGE + py;
                if y >= height {
                    continue;
                }
                for px in 0..BLOCK_EDGE {
                    let x = bx * BLOCK_EDGE + px;
                    if x >= width {
                        continue;
                    }
                    let index = ((bits >> (COLOR_INDEX_BITS * (py * BLOCK_EDGE + px))) & COLOR_INDEX_MASK) as usize;
                    let d = (y * width + x) * 4;
                    destination[d..d + 4].copy_from_slice(&palette[index]);
                }
            }
        }
    }
}

fn decode_dxt5(source: &[u8], width: usize, height: usize, destination: &mut [u8]) {
    let bw = width.div_ceil(BLOCK_EDGE);
    let bh = height.div_ceil(BLOCK_EDGE);
    for by in 0..bh {
        for bx in 0..bw {
            let offset = (by * bw + bx) * DXT5_BLOCK_SIZE;
            if offset + DXT5_BLOCK_SIZE > source.len() {
                return;
            }
            // Alpha block (bytes 0..8)
            let a0 = source[offset];
            let a1 = source[offset + 1];
            let mut alpha_palette = [0u8; ALPHA_PALETTE_LENGTH];
            alpha_palette[0] = a0;
            alpha_palette[1] = a1;
            if a0 > a1 {
                for k in 1..EIGHT_ALPHA_STEPS {
                    alpha_palette[k + 1] = (((EIGHT_ALPHA_STEPS - k) as u16 * u16::from(a0) + k as u16 * u16::from(a1)) / 7) as u8;
                }
            } else {
                for k in 1..SIX_ALPHA_STEPS {
                    alpha_palette[k + 1] = (((SIX_ALPHA_STEPS - k) as u16 * u16::from(a0) + k as u16 * u16::from(a1)) / 5) as u8;
                }
                alpha_palette[6] = 0;
                alpha_palette[7] = 255;
            }
            let abits: u64 = u64::from(source[offset + 2])
                | (u64::from(source[offset + 3]) << 8)
                | (u64::from(source[offset + 4]) << 16)
                | (u64::from(source[offset + 5]) << 24)
                | (u64::from(source[offset + 6]) << 32)
                | (u64::from(source[offset + 7]) << 40);

            // Color block (bytes 8..16, always 4-color mode)
            let c0 = u16::from_le_bytes([source[offset + 8], source[offset + 9]]);
            let c1 = u16::from_le_bytes([source[offset + 10], source[offset + 11]]);
            let cbits = u32::from_le_bytes([source[offset + 12], source[offset + 13], source[offset + 14], source[offset + 15]]);
            let rgb0 = rgb565_to_rgb8(c0);
            let rgb1 = rgb565_to_rgb8(c1);
            let cpal = [
                rgb0,
                rgb1,
                [
                    ((2 * u16::from(rgb0[0]) + u16::from(rgb1[0])) / 3) as u8,
                    ((2 * u16::from(rgb0[1]) + u16::from(rgb1[1])) / 3) as u8,
                    ((2 * u16::from(rgb0[2]) + u16::from(rgb1[2])) / 3) as u8,
                ],
                [
                    ((u16::from(rgb0[0]) + 2 * u16::from(rgb1[0])) / 3) as u8,
                    ((u16::from(rgb0[1]) + 2 * u16::from(rgb1[1])) / 3) as u8,
                    ((u16::from(rgb0[2]) + 2 * u16::from(rgb1[2])) / 3) as u8,
                ],
            ];

            for py in 0..BLOCK_EDGE {
                let y = by * BLOCK_EDGE + py;
                if y >= height {
                    continue;
                }
                for px in 0..BLOCK_EDGE {
                    let x = bx * BLOCK_EDGE + px;
                    if x >= width {
                        continue;
                    }
                    let pi = py * BLOCK_EDGE + px;
                    let ci = ((cbits >> (COLOR_INDEX_BITS * pi)) & COLOR_INDEX_MASK) as usize;
                    let ai = ((abits >> (ALPHA_INDEX_BITS * pi)) & ALPHA_INDEX_MASK) as usize;
                    let d = (y * width + x) * 4;
                    destination[d] = cpal[ci][0];
                    destination[d + 1] = cpal[ci][1];
                    destination[d + 2] = cpal[ci][2];
                    destination[d + 3] = alpha_palette[ai];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_shipped_tap_and_field_dds() {
        let tap = Texture::from_dds(include_bytes!("../../../umiguri/assets/textures/txTap.dds"));
        assert_eq!((tap.width, tap.height), (2048, 1024));
        let background = Texture::from_dds(include_bytes!("../../../umiguri/assets/textures/fieldBgNext.dds"));
        assert_eq!((background.width, background.height), (1024, 1024));
        let hold = Texture::from_dds(include_bytes!("../../../umiguri/assets/textures/txHoldBg.dds"));
        assert!(hold.width > 0 && hold.height > 0);
        assert!(!tap.mips.is_empty(), "expected precomputed mipmap chain");
        let (mw, mh, _) = tap.mip_level(1);
        assert_eq!((mw, mh), (1024, 512));
    }

    #[test]
    fn from_rgba_validates_and_builds_mips() {
        let texture = Texture::from_rgba(4, 4, vec![255u8; 4 * 4 * 4]);
        assert_eq!((texture.width, texture.height), (4, 4));
        assert!(!texture.mips.is_empty());
        assert_eq!(texture.mip_level(1).0, 2);

        let bad = Texture::from_rgba(4, 4, vec![0u8; 3]);
        assert_eq!((bad.width, bad.height), (1, 1));
    }

    #[test]
    fn decodes_a4r4g4b4_dds() {
        let mut dds = vec![0u8; 128 + 4];
        dds[0..4].copy_from_slice(b"DDS ");
        dds[12..16].copy_from_slice(&1u32.to_le_bytes()); // height
        dds[16..20].copy_from_slice(&2u32.to_le_bytes()); // width
        dds[80..84].copy_from_slice(&0x41u32.to_le_bytes()); // DDPF_RGB | DDPF_ALPHAPIXELS
        dds[88..92].copy_from_slice(&16u32.to_le_bytes()); // bpp
        dds[92..96].copy_from_slice(&0x0f00u32.to_le_bytes());
        dds[96..100].copy_from_slice(&0x00f0u32.to_le_bytes());
        dds[100..104].copy_from_slice(&0x000fu32.to_le_bytes());
        dds[104..108].copy_from_slice(&0xf000u32.to_le_bytes());
        dds[128..130].copy_from_slice(&0xf842u16.to_le_bytes()); // A=15, R=8, G=4, B=2
        dds[130..132].copy_from_slice(&0x0fffu16.to_le_bytes()); // A=0, R=15, G=15, B=15

        let texture = Texture::from_dds_2d(&dds);
        assert_eq!((texture.width, texture.height), (2, 1));
        assert_eq!(&texture.rgba[0..4], &[8 * 17, 4 * 17, 2 * 17, 15 * 17]);
        assert_eq!(&texture.rgba[4..8], &[255, 255, 255, 0]);
    }
}
