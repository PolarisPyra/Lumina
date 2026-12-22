//! Pure-Rust DDS decoder for UMIGURI's shipped playfield textures.
//!
//! Supports the exact four formats present in `UMIGURI_NEXT`:
//! - `DXT1` (BC1)
//! - `DXT5` (BC3)
//! - Uncompressed 24-bit BGR (`bpp = 24`, `R=0x00ff0000`)
//! - Uncompressed 32-bit BGRA (`bpp = 32`, `R=0x00ff0000, A=0xff000000`)

#![expect(clippy::cast_precision_loss, reason = "texture dimensions are <= 2048px")]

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
        let mips = build_mip_chain(width, height, &rgba, 6);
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
        Self::from_dds_mips(bytes, 6)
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
        if bytes.len() < 128 || &bytes[0..4] != b"DDS " {
            return None;
        }
        let height = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        let width = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        (width > 0 && height > 0).then_some((width, height))
    }

    /// Decodes a `.dds` byte slice into `(width, height, rgba)`, or `None` if malformed.
    pub(crate) fn decode_dds(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
        if bytes.len() < 128 || &bytes[0..4] != b"DDS " {
            return None;
        }
        let height = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        let width = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        if width == 0 || height == 0 {
            return None;
        }
        let pf_flags = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);
        let fourcc = &bytes[84..88];
        let bpp = u32::from_le_bytes([bytes[88], bytes[89], bytes[90], bytes[91]]);
        let r_mask = u32::from_le_bytes([bytes[92], bytes[93], bytes[94], bytes[95]]);
        let g_mask = u32::from_le_bytes([bytes[96], bytes[97], bytes[98], bytes[99]]);
        let b_mask = u32::from_le_bytes([bytes[100], bytes[101], bytes[102], bytes[103]]);
        let a_mask = u32::from_le_bytes([bytes[104], bytes[105], bytes[106], bytes[107]]);
        let data = &bytes[128..];

        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        if (pf_flags & 0x4) != 0 {
            match fourcc {
                b"DXT1" => decode_dxt1(data, width as usize, height as usize, &mut rgba),
                b"DXT5" => decode_dxt5(data, width as usize, height as usize, &mut rgba),
                _ => return None,
            }
        } else if bpp == 16 && r_mask == 0x0f00 && g_mask == 0x00f0 && b_mask == 0x000f && a_mask == 0xf000 {
            // Uncompressed 16-bit `A4R4G4B4` (used by CHUNITHM `.rfz` RFO bitmap font pages).
            let count = (width as usize) * (height as usize);
            for i in 0..count {
                let s = i * 2;
                if s + 2 > data.len() {
                    break;
                }
                let px = u16::from_le_bytes([data[s], data[s + 1]]);
                let d = i * 4;
                rgba[d] = (((px >> 8) & 0x0f) * 17) as u8;
                rgba[d + 1] = (((px >> 4) & 0x0f) * 17) as u8;
                rgba[d + 2] = ((px & 0x0f) * 17) as u8;
                rgba[d + 3] = (((px >> 12) & 0x0f) * 17) as u8;
            }
        } else if bpp == 24 {
            let count = (width as usize) * (height as usize);
            for i in 0..count {
                let s = i * 3;
                if s + 3 > data.len() {
                    break;
                }
                let d = i * 4;
                rgba[d] = data[s + 2];
                rgba[d + 1] = data[s + 1];
                rgba[d + 2] = data[s];
                rgba[d + 3] = 255;
            }
        } else if bpp == 32 {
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
        let tex_w = self.width as usize;
        let tex_h = self.height as usize;
        let tx = ((u * self.width as f32) as usize).min(tex_w - 1);
        let ty = ((v * self.height as f32) as usize).min(tex_h - 1);
        self.rgba.as_chunks::<4>().0[ty * tex_w + tx]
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
pub(crate) fn mip_chain_len(width: u32, height: u32, max_mips: usize) -> usize {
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
    let mut cur_w = width as usize;
    let mut cur_h = height as usize;
    if cur_w <= 1 && cur_h <= 1 {
        return mips;
    }
    let mut prev: &[u8] = base_rgba;
    for _ in 0..max_mips {
        let next_w = (cur_w / 2).max(1);
        let next_h = (cur_h / 2).max(1);
        if next_w == cur_w && next_h == cur_h {
            break;
        }
        let mut next = vec![0u8; next_w * next_h * 4];
        let prev_px = prev.as_chunks::<4>().0;
        let next_px = next.as_chunks_mut::<4>().0;
        for y in 0..next_h {
            let sy0 = (y * 2).min(cur_h - 1);
            let sy1 = (sy0 + 1).min(cur_h - 1);
            let row0 = &prev_px[sy0 * cur_w..];
            let row1 = &prev_px[sy1 * cur_w..];
            let dst_row = &mut next_px[y * next_w..(y + 1) * next_w];
            for (x, dst) in dst_row.iter_mut().enumerate() {
                let sx0 = (x * 2).min(cur_w - 1);
                let sx1 = (sx0 + 1).min(cur_w - 1);
                let p00 = row0[sx0];
                let p10 = row0[sx1];
                let p01 = row1[sx0];
                let p11 = row1[sx1];
                let a_sum = u32::from(p00[3]) + u32::from(p10[3]) + u32::from(p01[3]) + u32::from(p11[3]);
                dst[3] = ((a_sum + 2) >> 2) as u8;
                if a_sum == 0 {
                    dst[0] = 0;
                    dst[1] = 0;
                    dst[2] = 0;
                } else {
                    for ch in 0..3 {
                        let c_sum = u32::from(p00[ch]) * u32::from(p00[3])
                            + u32::from(p10[ch]) * u32::from(p10[3])
                            + u32::from(p01[ch]) * u32::from(p01[3])
                            + u32::from(p11[ch]) * u32::from(p11[3]);
                        dst[ch] = ((c_sum + (a_sum >> 1)).checked_div(a_sum).unwrap_or(0)).min(255) as u8;
                    }
                }
            }
        }
        mips.push(MipLevel { width: next_w as u32, height: next_h as u32, rgba: next });
        cur_w = next_w;
        cur_h = next_h;
        prev = &mips.last().expect("just pushed").rgba;
        if cur_w <= 2 && cur_h <= 2 {
            break;
        }
    }
    mips
}

#[inline]
fn rgb565_to_rgb8(c: u16) -> [u8; 3] {
    let r = ((c >> 11) & 0x1f) as u8;
    let g = ((c >> 5) & 0x3f) as u8;
    let b = (c & 0x1f) as u8;
    [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)]
}

fn decode_dxt1(src: &[u8], width: usize, height: usize, dst: &mut [u8]) {
    let bw = width.div_ceil(4);
    let bh = height.div_ceil(4);
    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * 8;
            if off + 8 > src.len() {
                return;
            }
            let c0 = u16::from_le_bytes([src[off], src[off + 1]]);
            let c1 = u16::from_le_bytes([src[off + 2], src[off + 3]]);
            let bits = u32::from_le_bytes([src[off + 4], src[off + 5], src[off + 6], src[off + 7]]);

            let rgb0 = rgb565_to_rgb8(c0);
            let rgb1 = rgb565_to_rgb8(c1);
            let mut pal = [[0u8; 4]; 4];
            pal[0] = [rgb0[0], rgb0[1], rgb0[2], 255];
            pal[1] = [rgb1[0], rgb1[1], rgb1[2], 255];
            if c0 > c1 {
                pal[2] = [
                    ((2 * u16::from(rgb0[0]) + u16::from(rgb1[0])) / 3) as u8,
                    ((2 * u16::from(rgb0[1]) + u16::from(rgb1[1])) / 3) as u8,
                    ((2 * u16::from(rgb0[2]) + u16::from(rgb1[2])) / 3) as u8,
                    255,
                ];
                pal[3] = [
                    ((u16::from(rgb0[0]) + 2 * u16::from(rgb1[0])) / 3) as u8,
                    ((u16::from(rgb0[1]) + 2 * u16::from(rgb1[1])) / 3) as u8,
                    ((u16::from(rgb0[2]) + 2 * u16::from(rgb1[2])) / 3) as u8,
                    255,
                ];
            } else {
                pal[2] = [
                    u8::midpoint(rgb0[0], rgb1[0]),
                    u8::midpoint(rgb0[1], rgb1[1]),
                    u8::midpoint(rgb0[2], rgb1[2]),
                    255,
                ];
                pal[3] = [0, 0, 0, 0];
            }

            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        continue;
                    }
                    let idx = ((bits >> (2 * (py * 4 + px))) & 3) as usize;
                    let d = (y * width + x) * 4;
                    dst[d..d + 4].copy_from_slice(&pal[idx]);
                }
            }
        }
    }
}

fn decode_dxt5(src: &[u8], width: usize, height: usize, dst: &mut [u8]) {
    let bw = width.div_ceil(4);
    let bh = height.div_ceil(4);
    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * 16;
            if off + 16 > src.len() {
                return;
            }
            // Alpha block (bytes 0..8)
            let a0 = src[off];
            let a1 = src[off + 1];
            let mut apal = [0u8; 8];
            apal[0] = a0;
            apal[1] = a1;
            if a0 > a1 {
                for k in 1..7 {
                    apal[k + 1] = (((7 - k) as u16 * u16::from(a0) + k as u16 * u16::from(a1)) / 7) as u8;
                }
            } else {
                for k in 1..5 {
                    apal[k + 1] = (((5 - k) as u16 * u16::from(a0) + k as u16 * u16::from(a1)) / 5) as u8;
                }
                apal[6] = 0;
                apal[7] = 255;
            }
            let abits: u64 = u64::from(src[off + 2])
                | (u64::from(src[off + 3]) << 8)
                | (u64::from(src[off + 4]) << 16)
                | (u64::from(src[off + 5]) << 24)
                | (u64::from(src[off + 6]) << 32)
                | (u64::from(src[off + 7]) << 40);

            // Color block (bytes 8..16, always 4-color mode)
            let c0 = u16::from_le_bytes([src[off + 8], src[off + 9]]);
            let c1 = u16::from_le_bytes([src[off + 10], src[off + 11]]);
            let cbits = u32::from_le_bytes([src[off + 12], src[off + 13], src[off + 14], src[off + 15]]);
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

            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        continue;
                    }
                    let pi = py * 4 + px;
                    let ci = ((cbits >> (2 * pi)) & 3) as usize;
                    let ai = ((abits >> (3 * pi)) & 7) as usize;
                    let d = (y * width + x) * 4;
                    dst[d] = cpal[ci][0];
                    dst[d + 1] = cpal[ci][1];
                    dst[d + 2] = cpal[ci][2];
                    dst[d + 3] = apal[ai];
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
        let tap = Texture::from_dds(include_bytes!("../assets/textures/txTap.dds"));
        assert_eq!((tap.width, tap.height), (2048, 1024));
        let bg = Texture::from_dds(include_bytes!("../assets/textures/fieldBgNext.dds"));
        assert_eq!((bg.width, bg.height), (1024, 1024));
        let hold = Texture::from_dds(include_bytes!("../assets/textures/txHoldBg.dds"));
        assert!(hold.width > 0 && hold.height > 0);
        assert!(!tap.mips.is_empty(), "expected precomputed mipmap chain");
        let (mw, mh, _) = tap.mip_level(1);
        assert_eq!((mw, mh), (1024, 512));
    }

    #[test]
    fn from_rgba_validates_and_builds_mips() {
        let tex = Texture::from_rgba(4, 4, vec![255u8; 4 * 4 * 4]);
        assert_eq!((tex.width, tex.height), (4, 4));
        assert!(!tex.mips.is_empty());
        assert_eq!(tex.mip_level(1).0, 2);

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

        let tex = Texture::from_dds_2d(&dds);
        assert_eq!((tex.width, tex.height), (2, 1));
        assert_eq!(&tex.rgba[0..4], &[8 * 17, 4 * 17, 2 * 17, 15 * 17]);
        assert_eq!(&tex.rgba[4..8], &[255, 255, 255, 0]);
    }
}
