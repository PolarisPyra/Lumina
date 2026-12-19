//! The 2D stage behind the playfield, laid out as the game's `Background2DView` prefab lays it
//! out: the jacket in tilted windows, each cut to its frame by a sprite mask and seen through the
//! prefab's perspective camera, composited once into one image.

// Rust guideline compliant 2026-12-19

use std::ops::RangeInclusive;

use super::skin::{self, Sprite};
use image::{Rgba, RgbaImage};

/// How far the camera sits in front of the sprites' plane, in world units.
const DISTANCE: f32 = 10.0;
/// The tangent of half the camera's 42° vertical field of view.
const TAN_HALF_FOV: f32 = 0.383_864;
/// World units per view unit on the sprites' plane: the view spans -1 to 1 high, as the
/// playfield's does.
const PLANE: f32 = DISTANCE * TAN_HALF_FOV;
/// Pixels per world unit of the 2D-mode window sprites.
const WINDOW_PPU: f32 = 108.0;
/// Pixels per world unit of the backdrop and the floor.
const BACKDROP_PPU: f32 = 87.75;
/// The height every window sits above the prefab's origin.
const RISE: f32 = 0.9;
/// The view rectangle the windows cover, as left, top, right and bottom.
const VIEW: [f32; 4] = [-1.0, 1.2, 1.0, -1.3];
/// Texels of the composited windows per view unit.
const TEXELS_PER_VIEW: f32 = 512.0;
/// The rotation that leaves a sprite facing the camera.
const FACING: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The stage's layers back to front, as each sprite, its view rectangle (left, top, right,
/// bottom) and its tint.
pub(super) fn backdrop() -> [(&'static Sprite, [f32; 4], [f32; 4]); 3] {
    let backdrop = [2048.0 / BACKDROP_PPU * 0.75, 1170.0 / BACKDROP_PPU * 0.75];
    let floor = [2048.0 / BACKDROP_PPU * 0.75, 390.0 / BACKDROP_PPU * 0.75];
    [
        // The game shows each song's own backdrop here, which the stock one, darkened to the
        // game's night tones, stands in for.
        (&skin::BACKGROUND, flat([0.0, 0.0], backdrop), [0.038, 0.066, 0.23, 1.0]),
        (&skin::STAGE, VIEW, [1.0; 4]),
        (&skin::FLOOR, flat([0.0, -3.91], floor), [1.0; 4]),
    ]
}

/// The view rectangle of a sprite facing the camera on the sprites' plane.
fn flat(centre: [f32; 2], size: [f32; 2]) -> [f32; 4] {
    let [x, y] = centre.map(|c| c / PLANE);
    let [w, h] = size.map(|s| s / PLANE / 2.0);
    [x - w, y + h, x + w, y - h]
}

/// The windows over a clear background: each texel is the camera ray through it, met with every
/// layer and mask the way the game's sprite renderer draws them.
#[expect(clippy::cast_precision_loss, reason = "texel indices are far below 2^24")]
pub(super) fn bake() -> RgbaImage {
    let (masks, layers) = (masks(), layers());
    let [left, top, right, bottom] = VIEW;
    let (width, height) = ((right - left) * TEXELS_PER_VIEW, (top - bottom) * TEXELS_PER_VIEW);
    RgbaImage::from_fn(width as u32, height as u32, |x, y| {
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
    })
}

/// A sprite placed in the world: its texture region over a rectangle, moved, scaled and turned.
struct Quad {
    sprite: &'static Sprite,
    /// The texture region drawn, as left, top, right and bottom in 0 to 1.
    uv: [f32; 4],
    centre: [f32; 3],
    /// The quad's right and up edges, each divided by the squared length of the quad along it,
    /// so a point's dot product with one is its offset from the centre in quad widths or heights.
    across: [f32; 3],
    up: [f32; 3],
    normal: [f32; 3],
}

impl Quad {
    fn new(
        sprite: &'static Sprite,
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

    /// A 2D-mode window sprite facing the camera, at its own size.
    #[expect(clippy::cast_precision_loss, reason = "texture sizes are far below 2^24")]
    fn window(sprite: &'static Sprite, centre: [f32; 3], scale: [f32; 2]) -> Self {
        let (width, height) = sprite.pixels().dimensions();
        let size = [width as f32 / WINDOW_PPU, height as f32 / WINDOW_PPU];
        Self::new(sprite, [0.0, 0.0, 1.0, 1.0], size, centre, scale, FACING)
    }

    /// The jacket `size` units square, turned by `turn`, upside down when `flip`.
    #[expect(clippy::cast_precision_loss, reason = "texture sizes are far below 2^24")]
    fn jacket(size: f32, centre: [f32; 3], scale: [f32; 2], turn: [f32; 4], flip: bool) -> Self {
        let (width, height) = skin::ART.pixels().dimensions();
        let inset = (width - height) as f32 / 2.0 / width as f32;
        let (top, bottom) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
        Self::new(&skin::ART, [inset, top, 1.0 - inset, bottom], [size, size], centre, scale, turn)
    }

    /// The texel the camera ray `ray` meets, if it meets the quad.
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

/// The texel of `image` at (`u`, `v`), from the top left, blended from its four nearest.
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

/// A sprite mask: renderers in `orders` that draw inside masks show only where its alpha
/// passes `cutoff`.
struct Mask {
    quad: Quad,
    cutoff: f32,
    orders: RangeInclusive<u8>,
}

impl Mask {
    fn covers(&self, ray: [f32; 3]) -> bool {
        self.quad.sample(ray).is_some_and(|texel| texel[3] > self.cutoff)
    }
}

/// A drawn sprite, in its sorting order, tinted and perhaps cut by the masks over that order.
struct Layer {
    quad: Quad,
    tint: [f32; 4],
    order: u8,
    masked: bool,
}

fn masks() -> [Mask; 6] {
    let mask = |sprite: &'static Sprite, centre, scale, cutoff, orders| Mask {
        quad: Quad::window(sprite, centre, scale),
        cutoff,
        orders,
    };
    [
        mask(&skin::SCREEN_MASK, [0.002, 0.526, 0.0], [0.75, 0.75], 0.2, 2..=12),
        mask(&skin::REFLECTION_MASK, [0.002, -3.201, 0.0], [0.753, 0.75], 0.2, 10..=11),
        mask(&skin::LEFT, [-2.483, 0.13, 0.0], [0.75, 0.75], 0.145, 3..=4),
        mask(&skin::LEFT_MIRROR, [-2.403, -2.839, 0.0], [0.75, 0.75], 0.058, 3..=4),
        mask(&skin::RIGHT_MASK, [2.415, 1.985, 0.0], [0.75, 0.75], 0.2, 3..=4),
        mask(&skin::RIGHT_MIRROR_MASK, [2.221, -4.462, 0.001], [0.75, 0.75], 0.2, 3..=4),
    ]
}

fn layers() -> [Layer; 14] {
    let layer = |quad, alpha, order, masked| Layer { quad, tint: [1.0, 1.0, 1.0, alpha], order, masked };
    let grey = 0.77;
    [
        layer(
            Quad::jacket(7.4, [-1.0, 0.34, -0.32], [0.65, 0.65], [-0.035, -0.071, 0.033, 0.996], false),
            0.5,
            3,
            true,
        ),
        layer(
            Quad::jacket(7.4, [-0.96, -2.8, 0.13], [0.66, 0.61], [-0.034, -0.072, 0.014, 0.997], true),
            0.28,
            3,
            true,
        ),
        layer(
            Quad::jacket(7.4, [1.3, 1.44, -0.14], [0.478, 0.478], [-0.115, 0.128, -0.003, 0.985], false),
            0.57,
            3,
            true,
        ),
        layer(
            Quad::jacket(7.4, [1.15, -3.86, 0.31], [0.531, 0.531], [0.11, 0.132, -0.032, 0.985], true),
            0.28,
            3,
            true,
        ),
        layer(Quad::window(&skin::LEFT, [-2.483, 0.13, 0.0], [0.75, 0.75]), 0.5, 4, false),
        layer(Quad::window(&skin::LEFT_MIRROR, [-2.403, -2.839, 0.0], [0.75, 0.75]), 0.42, 4, false),
        layer(Quad::window(&skin::RIGHT, [2.415, 1.985, 0.0], [0.75, 0.75]), 1.0, 4, false),
        layer(Quad::window(&skin::RIGHT_MIRROR, [2.221, -4.462, 0.001], [0.75, 0.75]), 0.23, 4, false),
        layer(Quad::window(&skin::WINDOW_MIRROR, [0.0, -3.108, 0.0], [0.749, 0.748]), 0.4, 8, false),
        layer(Quad::window(&skin::WINDOW, [0.0, 0.67, 0.0], [0.749, 0.748]), 1.0, 9, false),
        layer(Quad::jacket(7.4, [0.0, -3.5, 1.46], [0.5, 0.474], [0.997, 0.0, 0.0, 0.081], false), 0.6, 10, true),
        layer(Quad::jacket(6.85, [0.0, 0.49, 0.0], [0.455, 0.437], [-0.083, 0.0, 0.0, 0.997], false), 1.0, 10, true),
        Layer {
            quad: Quad::window(&skin::REFLECTION, [0.005, -3.192, 0.0], [0.757, 0.75]),
            tint: [grey, grey, grey, 1.0],
            order: 11,
            masked: false,
        },
        layer(Quad::window(&skin::SCREEN, [0.002, 0.526, 0.0], [0.752, 0.752]), 1.0, 11, true),
    ]
}
