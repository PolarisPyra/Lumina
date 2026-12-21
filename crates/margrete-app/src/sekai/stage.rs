use std::ops::RangeInclusive;
use std::sync::Arc;

use super::skin::{self, SekaiSkin, Sprite};
use image::{Rgba, RgbaImage};

const DISTANCE: f32 = 10.0;
const TAN_HALF_FOV: f32 = 0.383_864;
const PLANE: f32 = DISTANCE * TAN_HALF_FOV;
const WINDOW_PPU: f32 = 108.0;
const BACKDROP_PPU: f32 = 87.771_43;
const RISE: f32 = 0.9;
const VIEW: [f32; 4] = [-1.0, 1.2, 1.0, -1.3];
const TEXELS_PER_VIEW: f32 = 512.0;
const FACING: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub(super) fn backdrop(sk: &SekaiSkin, jacket_bytes: Option<&[u8]>) -> Vec<(Arc<Sprite>, [f32; 4], [f32; 4])> {
    let backdrop = [2048.0 / BACKDROP_PPU * 0.75, 2048.0 / BACKDROP_PPU * 0.75];
    let floor = [2048.0 / BACKDROP_PPU * 0.75, 390.0 / BACKDROP_PPU * 0.75];
    let mut out = Vec::with_capacity(3);
    if let Some(bg) = sk.get(skin::BACKGROUND) {
        out.push((Arc::clone(bg), flat([0.0, 0.0], backdrop), [1.0; 4]));
    }
    if let Some(st) = sk.stage_for(jacket_bytes) {
        out.push((st, VIEW, [1.0; 4]));
    }
    if let Some(fl) = sk.get(skin::FLOOR) {
        out.push((Arc::clone(fl), flat([0.0, -3.91], floor), [1.0; 4]));
    }
    out
}

fn flat(centre: [f32; 2], size: [f32; 2]) -> [f32; 4] {
    let [x, y] = centre.map(|c| c / PLANE);
    let [w, h] = size.map(|s| s / PLANE / 2.0);
    [x - w, y + h, x + w, y - h]
}

#[expect(clippy::cast_precision_loss, reason = "texel indices are far below 2^24")]
pub(super) fn bake(sk: &SekaiSkin, jacket_override: Option<&Sprite>) -> Option<RgbaImage> {
    let masks = masks(sk)?;
    let layers = layers(sk, jacket_override)?;
    let [left, top, right, bottom] = VIEW;
    let (width, height) = ((right - left) * TEXELS_PER_VIEW, (top - bottom) * TEXELS_PER_VIEW);
    Some(RgbaImage::from_fn(width as u32, height as u32, |x, y| {
        let view = [left + (x as f32 + 0.5) / TEXELS_PER_VIEW, top - (y as f32 + 0.5) / TEXELS_PER_VIEW];
        let ray = [view[0] * TAN_HALF_FOV, view[1] * TAN_HALF_FOV, 1.0];
        let mut out = [0.0_f32; 4];
        for layer in &layers {
            let Some(texel) = layer.quad.sample(ray) else { continue };
            if layer.masked && !masks.iter().any(|mask| mask.orders.contains(&layer.order) && mask.covers(ray)) {
                continue;
            }
            let [r, g, b, a] = std::array::from_fn(|i| texel[i] * layer.tint[i]);
            let below = out[3] * (1.0 - a);
            let alpha = a + below;
            if alpha > 0.0 {
                for (channel, source) in out.iter_mut().zip([r, g, b]) {
                    *channel = (source * a + *channel * below) / alpha;
                }
            }
            out[3] = alpha;
        }
        Rgba(out.map(|c| (c * 255.0).round() as u8))
    }))
}

struct Quad<'a> {
    sprite: &'a Sprite,
    uv: [f32; 4],
    centre: [f32; 3],
    across: [f32; 3],
    up: [f32; 3],
    normal: [f32; 3],
}

impl<'a> Quad<'a> {
    fn new(
        sprite: &'a Sprite,
        uv: [f32; 4],
        size: [f32; 2],
        centre: [f32; 3],
        scale: [f32; 2],
        turn: [f32; 4],
    ) -> Self {
        let [x, y, z, w] = turn;
        let axes = [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
            [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
            [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
        ];
        let [width, height] = [size[0] * scale[0], size[1] * scale[1]];
        Self {
            sprite,
            uv,
            centre: [centre[0], centre[1] + RISE, centre[2]],
            across: axes[0].map(|c| c / width),
            up: axes[1].map(|c| c / height),
            normal: axes[2],
        }
    }

    #[expect(clippy::cast_precision_loss, reason = "texture sizes are far below 2^24")]
    fn window(sprite: &'a Sprite, centre: [f32; 3], scale: [f32; 2]) -> Self {
        let (width, height) = sprite.pixels().dimensions();
        let size = [width as f32 / WINDOW_PPU, height as f32 / WINDOW_PPU];
        Self::new(sprite, [0.0, 0.0, 1.0, 1.0], size, centre, scale, FACING)
    }

    #[expect(clippy::cast_precision_loss, reason = "texture sizes are far below 2^24")]
    fn jacket(art: &'a Sprite, size: f32, centre: [f32; 3], scale: [f32; 2], turn: [f32; 4], flip: bool) -> Self {
        let (width, height) = art.pixels().dimensions();
        let inset = if width > height { (width - height) as f32 / 2.0 / width as f32 } else { 0.0 };
        let (top, bottom) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
        Self::new(art, [inset, top, 1.0 - inset, bottom], [size, size], centre, scale, turn)
    }

    fn sample(&self, ray: [f32; 3]) -> Option<[f32; 4]> {
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let camera = [0.0, 0.0, -DISTANCE];
        let reach = dot(std::array::from_fn(|i| self.centre[i] - camera[i]), self.normal) / dot(ray, self.normal);
        let offset: [f32; 3] = std::array::from_fn(|i| camera[i] + reach * ray[i] - self.centre[i]);
        let (across, up) = (dot(offset, self.across) + 0.5, dot(offset, self.up) + 0.5);
        if !(0.0..1.0).contains(&across) || !(0.0..1.0).contains(&up) {
            return None;
        }
        let [left, top, right, bottom] = self.uv;
        Some(bilinear(self.sprite.pixels(), left + across * (right - left), top + (1.0 - up) * (bottom - top)))
    }
}

#[expect(clippy::cast_precision_loss, reason = "texture sizes are far below 2^24")]
fn bilinear(image: &RgbaImage, u: f32, v: f32) -> [f32; 4] {
    let (width, height) = image.dimensions();
    let x = (u * width as f32 - 0.5).clamp(0.0, (width - 1) as f32);
    let y = (v * height as f32 - 0.5).clamp(0.0, (height - 1) as f32);
    let (x0, y0) = (x as u32, y as u32);
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let (fx, fy) = (x.fract(), y.fract());
    let texel = |x, y| image.get_pixel(x, y).0.map(|c| f32::from(c) / 255.0);
    let [nw, ne, sw, se] = [texel(x0, y0), texel(x1, y0), texel(x0, y1), texel(x1, y1)];
    std::array::from_fn(|i| (nw[i] * (1.0 - fx) + ne[i] * fx) * (1.0 - fy) + (sw[i] * (1.0 - fx) + se[i] * fx) * fy)
}

struct Mask<'a> {
    quad: Quad<'a>,
    cutoff: f32,
    orders: RangeInclusive<u8>,
}

impl Mask<'_> {
    fn covers(&self, ray: [f32; 3]) -> bool {
        self.quad.sample(ray).is_some_and(|texel| texel[3] > self.cutoff)
    }
}

struct Layer<'a> {
    quad: Quad<'a>,
    tint: [f32; 4],
    order: u8,
    masked: bool,
}

fn masks<'a>(sk: &'a SekaiSkin) -> Option<[Mask<'a>; 6]> {
    let mask = |sprite: &'a Sprite, centre, scale, cutoff, orders| Mask {
        quad: Quad::window(sprite, centre, scale),
        cutoff,
        orders,
    };
    Some([
        mask(sk.get(skin::SCREEN_MASK)?, [0.002, 0.526, 0.0], [0.75, 0.75], 0.2, 2..=12),
        mask(sk.get(skin::REFLECTION_MASK)?, [0.002, -3.201, 0.0], [0.753, 0.75], 0.2, 10..=11),
        mask(sk.get(skin::LEFT)?, [-2.483, 0.13, 0.0], [0.75, 0.75], 0.145, 3..=4),
        mask(sk.get(skin::LEFT_MIRROR)?, [-2.403, -2.839, 0.0], [0.75, 0.75], 0.058, 3..=4),
        mask(sk.get(skin::RIGHT_MASK)?, [2.415, 1.985, 0.0], [0.75, 0.75], 0.2, 3..=4),
        mask(sk.get(skin::RIGHT_MIRROR_MASK)?, [2.221, -4.462, 0.001], [0.75, 0.75], 0.2, 3..=4),
    ])
}

fn layers<'a>(sk: &'a SekaiSkin, jacket_override: Option<&'a Sprite>) -> Option<Vec<Layer<'a>>> {
    let art = jacket_override.or_else(|| sk.get(skin::ART).map(Arc::as_ref));
    let layer = |quad, alpha, order, masked| Layer { quad, tint: [1.0, 1.0, 1.0, alpha], order, masked };
    let grey = 0.77;
    let mut out = Vec::with_capacity(14);
    if let Some(art) = art {
        out.extend([
            layer(
                Quad::jacket(art, 7.4, [-1.0, 0.34, -0.32], [0.65, 0.65], [-0.035, -0.071, 0.033, 0.996], false),
                0.5,
                3,
                true,
            ),
            layer(
                Quad::jacket(art, 7.4, [-0.96, -2.8, 0.13], [0.66, 0.61], [-0.034, -0.072, 0.014, 0.997], true),
                0.28,
                3,
                true,
            ),
            layer(
                Quad::jacket(art, 7.4, [1.3, 1.44, -0.14], [0.478, 0.478], [-0.115, 0.128, -0.003, 0.985], false),
                0.57,
                3,
                true,
            ),
            layer(
                Quad::jacket(art, 7.4, [1.15, -3.86, 0.31], [0.531, 0.531], [0.11, 0.132, -0.032, 0.985], true),
                0.28,
                3,
                true,
            ),
        ]);
    }
    out.extend([
        layer(Quad::window(sk.get(skin::LEFT)?, [-2.483, 0.13, 0.0], [0.75, 0.75]), 0.5, 4, false),
        layer(Quad::window(sk.get(skin::LEFT_MIRROR)?, [-2.403, -2.839, 0.0], [0.75, 0.75]), 0.42, 4, false),
        layer(Quad::window(sk.get(skin::RIGHT)?, [2.415, 1.985, 0.0], [0.75, 0.75]), 1.0, 4, false),
        layer(Quad::window(sk.get(skin::RIGHT_MIRROR)?, [2.221, -4.462, 0.001], [0.75, 0.75]), 0.23, 4, false),
        layer(Quad::window(sk.get(skin::WINDOW_MIRROR)?, [0.0, -3.108, 0.0], [0.749, 0.748]), 0.4, 8, false),
        layer(Quad::window(sk.get(skin::WINDOW)?, [0.0, 0.67, 0.0], [0.749, 0.748]), 1.0, 9, false),
    ]);
    if let Some(art) = art {
        out.extend([
            layer(Quad::jacket(art, 7.4, [0.0, -3.5, 1.46], [0.5, 0.474], [0.997, 0.0, 0.0, 0.081], false), 0.6, 10, true),
            layer(Quad::jacket(art, 6.85, [0.0, 0.49, 0.0], [0.455, 0.437], [-0.083, 0.0, 0.0, 0.997], false), 1.0, 10, true),
        ]);
    }
    out.extend([
        Layer {
            quad: Quad::window(sk.get(skin::REFLECTION)?, [0.005, -3.192, 0.0], [0.757, 0.75]),
            tint: [grey, grey, grey, 1.0],
            order: 11,
            masked: false,
        },
        layer(Quad::window(sk.get(skin::SCREEN)?, [0.002, 0.526, 0.0], [0.752, 0.752]), 1.0, 11, true),
    ]);
    Some(out)
}
