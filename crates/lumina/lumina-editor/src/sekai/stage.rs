use std::ops::RangeInclusive;
use std::sync::Arc;

use super::skin::{self, SekaiSkin, Sprite};
use image::{Rgba, RgbaImage};

const DISTANCE: f32 = 10.0;
const TANGENT_HALF_FOV: f32 = 0.383_864;
const PLANE: f32 = DISTANCE * TANGENT_HALF_FOV;
const WINDOW_PIXELS_PER_UNIT: f32 = 108.0;
const BACKDROP_PIXELS_PER_UNIT: f32 = 87.771_43;
const RISE: f32 = 0.9;
const VIEW: [f32; 4] = [-1.0, 1.2, 1.0, -1.3];
const TEXELS_PER_VIEW: f32 = 512.0;
const FACING: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// Pieces [`backdrop`] draws at most: the background, the baked stage and the floor.
const BACKDROP_PIECES: usize = 3;
/// Layers [`layers`] makes at most: four side jackets, six windows and panels, two middle jackets
/// and two screens.
const LAYER_CAPACITY: usize = 14;
/// Side of a jacket before its scale, in world units.
const JACKET_SIZE: f32 = 7.4;

/// The background picture.
mod background {
    /// Side of the square texture in pixels.
    pub const PIXELS: f32 = 2048.0;
    pub const SCALE: f32 = 0.75;
}

/// The floor in front of the stage.
mod floor_layout {
    /// Size of the texture in pixels.
    pub const WIDTH_PIXELS: f32 = 2048.0;
    pub const HEIGHT_PIXELS: f32 = 390.0;
    pub const SCALE: f32 = 0.75;
    pub const CENTRE: [f32; 2] = [0.0, -3.91];
}

/// Drawing orders of the layers, back to front.
mod draw_order {
    pub const SIDE_JACKETS: u8 = 3;
    pub const PANELS: u8 = 4;
    pub const WINDOW_MIRROR: u8 = 8;
    pub const WINDOW: u8 = 9;
    pub const MIDDLE_JACKETS: u8 = 10;
    pub const SCREENS: u8 = 11;
}

/// Drawing orders each kind of mask uncovers.
mod mask_orders {
    use std::ops::RangeInclusive;

    pub const SCREEN: RangeInclusive<u8> = 2..=12;
    pub const REFLECTION: RangeInclusive<u8> = 10..=11;
    pub const PANELS: RangeInclusive<u8> = 3..=4;
}

/// The screen in the middle and the mask that cuts it out. Positions of this and the following
/// groups are in world units, turns are quaternions (x, y, z, w).
mod screen {
    pub const CENTRE: [f32; 3] = [0.002, 0.526, 0.0];
    pub const SCALE: [f32; 2] = [0.752, 0.752];
    pub const MASK_SCALE: [f32; 2] = [0.75, 0.75];
    pub const MASK_CUTOFF: f32 = 0.2;
}

/// The screen's reflection below it and the mask that cuts it out.
mod reflection {
    pub const CENTRE: [f32; 3] = [0.005, -3.192, 0.0];
    pub const SCALE: [f32; 2] = [0.757, 0.75];
    /// Brightness of all three colour channels.
    pub const GREY: f32 = 0.77;
    pub const MASK_CENTRE: [f32; 3] = [0.002, -3.201, 0.0];
    pub const MASK_SCALE: [f32; 2] = [0.753, 0.75];
    pub const MASK_CUTOFF: f32 = 0.2;
}

/// The panel left of the screen, which is also its own mask.
mod left_panel {
    pub const CENTRE: [f32; 3] = [-2.483, 0.13, 0.0];
    pub const SCALE: [f32; 2] = [0.75, 0.75];
    pub const ALPHA: f32 = 0.5;
    pub const MASK_CUTOFF: f32 = 0.145;
}

/// The reflection of the left panel, which is also its own mask.
mod left_panel_mirror {
    pub const CENTRE: [f32; 3] = [-2.403, -2.839, 0.0];
    pub const SCALE: [f32; 2] = [0.75, 0.75];
    pub const ALPHA: f32 = 0.42;
    pub const MASK_CUTOFF: f32 = 0.058;
}

/// The panel right of the screen and its mask.
mod right_panel {
    pub const CENTRE: [f32; 3] = [2.415, 1.985, 0.0];
    pub const SCALE: [f32; 2] = [0.75, 0.75];
    pub const MASK_CUTOFF: f32 = 0.2;
}

/// The reflection of the right panel and its mask.
mod right_panel_mirror {
    pub const CENTRE: [f32; 3] = [2.221, -4.462, 0.001];
    pub const SCALE: [f32; 2] = [0.75, 0.75];
    pub const ALPHA: f32 = 0.23;
    pub const MASK_CUTOFF: f32 = 0.2;
}

/// The window frame around the screen.
mod window_layout {
    pub const CENTRE: [f32; 3] = [0.0, 0.67, 0.0];
    pub const SCALE: [f32; 2] = [0.749, 0.748];
}

/// The reflection of the window frame.
mod window_mirror {
    pub const CENTRE: [f32; 3] = [0.0, -3.108, 0.0];
    pub const SCALE: [f32; 2] = [0.749, 0.748];
    pub const ALPHA: f32 = 0.4;
}

/// The jacket on the left panel.
mod left_jacket {
    pub const CENTRE: [f32; 3] = [-1.0, 0.34, -0.32];
    pub const SCALE: [f32; 2] = [0.65, 0.65];
    pub const TURN: [f32; 4] = [-0.035, -0.071, 0.033, 0.996];
    pub const ALPHA: f32 = 0.5;
}

/// The reflection of the left jacket.
mod left_jacket_mirror {
    pub const CENTRE: [f32; 3] = [-0.96, -2.8, 0.13];
    pub const SCALE: [f32; 2] = [0.66, 0.61];
    pub const TURN: [f32; 4] = [-0.034, -0.072, 0.014, 0.997];
    pub const ALPHA: f32 = 0.28;
}

/// The jacket on the right panel.
mod right_jacket {
    pub const CENTRE: [f32; 3] = [1.3, 1.44, -0.14];
    pub const SCALE: [f32; 2] = [0.478, 0.478];
    pub const TURN: [f32; 4] = [-0.115, 0.128, -0.003, 0.985];
    pub const ALPHA: f32 = 0.57;
}

/// The reflection of the right jacket.
mod right_jacket_mirror {
    pub const CENTRE: [f32; 3] = [1.15, -3.86, 0.31];
    pub const SCALE: [f32; 2] = [0.531, 0.531];
    pub const TURN: [f32; 4] = [0.11, 0.132, -0.032, 0.985];
    pub const ALPHA: f32 = 0.28;
}

/// The jacket on the screen.
mod middle_jacket {
    /// Side before the scale, in world units.
    pub const SIZE: f32 = 6.85;
    pub const CENTRE: [f32; 3] = [0.0, 0.49, 0.0];
    pub const SCALE: [f32; 2] = [0.455, 0.437];
    pub const TURN: [f32; 4] = [-0.083, 0.0, 0.0, 0.997];
}

/// The reflection of the jacket on the screen.
mod middle_jacket_mirror {
    pub const CENTRE: [f32; 3] = [0.0, -3.5, 1.46];
    pub const SCALE: [f32; 2] = [0.5, 0.474];
    pub const TURN: [f32; 4] = [0.997, 0.0, 0.0, 0.081];
    pub const ALPHA: f32 = 0.6;
}

pub(super) fn backdrop(
    skin: &SekaiSkin,
    jacket_bytes: Option<&[u8]>,
) -> Vec<(Arc<Sprite>, [f32; 4], [f32; 4])> {
    let backdrop = [background::PIXELS / BACKDROP_PIXELS_PER_UNIT * background::SCALE, background::PIXELS / BACKDROP_PIXELS_PER_UNIT * background::SCALE];
    let floor = [floor_layout::WIDTH_PIXELS / BACKDROP_PIXELS_PER_UNIT * floor_layout::SCALE, floor_layout::HEIGHT_PIXELS / BACKDROP_PIXELS_PER_UNIT * floor_layout::SCALE];
    let mut out = Vec::with_capacity(BACKDROP_PIECES);
    if let Some(background) = skin.get(skin::BACKGROUND) {
        out.push((Arc::clone(background), flat([0.0, 0.0], backdrop), [1.0; 4]));
    }
    if let Some(sprite) = skin.stage_for(jacket_bytes) {
        out.push((sprite, VIEW, [1.0; 4]));
    }
    if let Some(fl) = skin.get(skin::FLOOR) {
        out.push((Arc::clone(fl), flat(floor_layout::CENTRE, floor), [1.0; 4]));
    }
    out
}

fn flat(centre: [f32; 2], size: [f32; 2]) -> [f32; 4] {
    let [x, y] = centre.map(|c| c / PLANE);
    let [w, h] = size.map(|s| s / PLANE / 2.0);
    [x - w, y + h, x + w, y - h]
}

#[expect(
    clippy::cast_precision_loss,
    reason = "texel indices are far below 2^24"
)]
pub(super) fn bake(skin: &SekaiSkin, jacket_override: Option<&Sprite>) -> Option<RgbaImage> {
    let masks = masks(skin)?;
    let layers = layers(skin, jacket_override)?;
    let [left, top, right, bottom] = VIEW;
    let (width, height) = (
        (right - left) * TEXELS_PER_VIEW,
        (top - bottom) * TEXELS_PER_VIEW,
    );
    Some(RgbaImage::from_fn(width as u32, height as u32, |x, y| {
        let view = [
            left + (x as f32 + 0.5) / TEXELS_PER_VIEW,
            top - (y as f32 + 0.5) / TEXELS_PER_VIEW,
        ];
        let ray = [view[0] * TANGENT_HALF_FOV, view[1] * TANGENT_HALF_FOV, 1.0];
        let mut out = [0.0_f32; 4];
        for layer in &layers {
            let Some(texel) = layer.quad.sample(ray) else {
                continue;
            };
            if layer.masked
                && !masks
                    .iter()
                    .any(|mask| mask.orders.contains(&layer.order) && mask.covers(ray))
            {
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
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y + z * w),
                2.0 * (x * z - y * w),
            ],
            [
                2.0 * (x * y - z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z + x * w),
            ],
            [
                2.0 * (x * z + y * w),
                2.0 * (y * z - x * w),
                1.0 - 2.0 * (x * x + y * y),
            ],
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

    #[expect(
        clippy::cast_precision_loss,
        reason = "texture sizes are far below 2^24"
    )]
    fn window(sprite: &'a Sprite, centre: [f32; 3], scale: [f32; 2]) -> Self {
        let (width, height) = sprite.pixels().dimensions();
        let size = [width as f32 / WINDOW_PIXELS_PER_UNIT, height as f32 / WINDOW_PIXELS_PER_UNIT];
        Self::new(sprite, [0.0, 0.0, 1.0, 1.0], size, centre, scale, FACING)
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "texture sizes are far below 2^24"
    )]
    fn jacket(
        art: &'a Sprite,
        size: f32,
        centre: [f32; 3],
        scale: [f32; 2],
        turn: [f32; 4],
        flip: bool,
    ) -> Self {
        let (width, height) = art.pixels().dimensions();
        let inset = if width > height {
            (width - height) as f32 / 2.0 / width as f32
        } else {
            0.0
        };
        let (top, bottom) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
        Self::new(
            art,
            [inset, top, 1.0 - inset, bottom],
            [size, size],
            centre,
            scale,
            turn,
        )
    }

    fn sample(&self, ray: [f32; 3]) -> Option<[f32; 4]> {
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let camera = [0.0, 0.0, -DISTANCE];
        let reach = dot(
            std::array::from_fn(|i| self.centre[i] - camera[i]),
            self.normal,
        ) / dot(ray, self.normal);
        let offset: [f32; 3] = std::array::from_fn(|i| camera[i] + reach * ray[i] - self.centre[i]);
        let (across, up) = (dot(offset, self.across) + 0.5, dot(offset, self.up) + 0.5);
        if !(0.0..1.0).contains(&across) || !(0.0..1.0).contains(&up) {
            return None;
        }
        let [left, top, right, bottom] = self.uv;
        Some(bilinear(
            self.sprite.pixels(),
            left + across * (right - left),
            top + (1.0 - up) * (bottom - top),
        ))
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "texture sizes are far below 2^24"
)]
fn bilinear(image: &RgbaImage, u: f32, v: f32) -> [f32; 4] {
    let (width, height) = image.dimensions();
    let x = (u * width as f32 - 0.5).clamp(0.0, (width - 1) as f32);
    let y = (v * height as f32 - 0.5).clamp(0.0, (height - 1) as f32);
    let (x0, y0) = (x as u32, y as u32);
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let (fx, fy) = (x.fract(), y.fract());
    let texel = |x, y| image.get_pixel(x, y).0.map(|c| f32::from(c) / 255.0);
    let [north_west, north_east, south_west, south_east] = [texel(x0, y0), texel(x1, y0), texel(x0, y1), texel(x1, y1)];
    std::array::from_fn(|i| {
        (north_west[i] * (1.0 - fx) + north_east[i] * fx) * (1.0 - fy) + (south_west[i] * (1.0 - fx) + south_east[i] * fx) * fy
    })
}

struct Mask<'a> {
    quad: Quad<'a>,
    cutoff: f32,
    orders: RangeInclusive<u8>,
}

impl Mask<'_> {
    fn covers(&self, ray: [f32; 3]) -> bool {
        self.quad
            .sample(ray)
            .is_some_and(|texel| texel[3] > self.cutoff)
    }
}

struct Layer<'a> {
    quad: Quad<'a>,
    tint: [f32; 4],
    order: u8,
    masked: bool,
}

fn masks<'a>(skin: &'a SekaiSkin) -> Option<[Mask<'a>; 6]> {
    let mask = |sprite: &'a Sprite, centre, scale, cutoff, orders| Mask {
        quad: Quad::window(sprite, centre, scale),
        cutoff,
        orders,
    };
    Some([
        mask(
            skin.get(skin::SCREEN_MASK)?,
            screen::CENTRE,
            screen::MASK_SCALE,
            screen::MASK_CUTOFF,
            mask_orders::SCREEN,
        ),
        mask(
            skin.get(skin::REFLECTION_MASK)?,
            reflection::MASK_CENTRE,
            reflection::MASK_SCALE,
            reflection::MASK_CUTOFF,
            mask_orders::REFLECTION,
        ),
        mask(
            skin.get(skin::LEFT)?,
            left_panel::CENTRE,
            left_panel::SCALE,
            left_panel::MASK_CUTOFF,
            mask_orders::PANELS,
        ),
        mask(
            skin.get(skin::LEFT_MIRROR)?,
            left_panel_mirror::CENTRE,
            left_panel_mirror::SCALE,
            left_panel_mirror::MASK_CUTOFF,
            mask_orders::PANELS,
        ),
        mask(
            skin.get(skin::RIGHT_MASK)?,
            right_panel::CENTRE,
            right_panel::SCALE,
            right_panel::MASK_CUTOFF,
            mask_orders::PANELS,
        ),
        mask(
            skin.get(skin::RIGHT_MIRROR_MASK)?,
            right_panel_mirror::CENTRE,
            right_panel_mirror::SCALE,
            right_panel_mirror::MASK_CUTOFF,
            mask_orders::PANELS,
        ),
    ])
}

fn layers<'a>(skin: &'a SekaiSkin, jacket_override: Option<&'a Sprite>) -> Option<Vec<Layer<'a>>> {
    let art = jacket_override.or_else(|| skin.get(skin::ART).map(Arc::as_ref));
    let layer = |quad, alpha, order, masked| Layer {
        quad,
        tint: [1.0, 1.0, 1.0, alpha],
        order,
        masked,
    };
    let grey = reflection::GREY;
    let mut out = Vec::with_capacity(LAYER_CAPACITY);
    if let Some(art) = art {
        out.extend([
            layer(
                Quad::jacket(
                    art,
                    JACKET_SIZE,
                    left_jacket::CENTRE,
                    left_jacket::SCALE,
                    left_jacket::TURN,
                    false,
                ),
                left_jacket::ALPHA,
                draw_order::SIDE_JACKETS,
                true,
            ),
            layer(
                Quad::jacket(
                    art,
                    JACKET_SIZE,
                    left_jacket_mirror::CENTRE,
                    left_jacket_mirror::SCALE,
                    left_jacket_mirror::TURN,
                    true,
                ),
                left_jacket_mirror::ALPHA,
                draw_order::SIDE_JACKETS,
                true,
            ),
            layer(
                Quad::jacket(
                    art,
                    JACKET_SIZE,
                    right_jacket::CENTRE,
                    right_jacket::SCALE,
                    right_jacket::TURN,
                    false,
                ),
                right_jacket::ALPHA,
                draw_order::SIDE_JACKETS,
                true,
            ),
            layer(
                Quad::jacket(
                    art,
                    JACKET_SIZE,
                    right_jacket_mirror::CENTRE,
                    right_jacket_mirror::SCALE,
                    right_jacket_mirror::TURN,
                    true,
                ),
                right_jacket_mirror::ALPHA,
                draw_order::SIDE_JACKETS,
                true,
            ),
        ]);
    }
    out.extend([
        layer(
            Quad::window(skin.get(skin::LEFT)?, left_panel::CENTRE, left_panel::SCALE),
            left_panel::ALPHA,
            draw_order::PANELS,
            false,
        ),
        layer(
            Quad::window(
                skin.get(skin::LEFT_MIRROR)?,
                left_panel_mirror::CENTRE,
                left_panel_mirror::SCALE,
            ),
            left_panel_mirror::ALPHA,
            draw_order::PANELS,
            false,
        ),
        layer(
            Quad::window(skin.get(skin::RIGHT)?, right_panel::CENTRE, right_panel::SCALE),
            1.0,
            draw_order::PANELS,
            false,
        ),
        layer(
            Quad::window(
                skin.get(skin::RIGHT_MIRROR)?,
                right_panel_mirror::CENTRE,
                right_panel_mirror::SCALE,
            ),
            right_panel_mirror::ALPHA,
            draw_order::PANELS,
            false,
        ),
        layer(
            Quad::window(
                skin.get(skin::WINDOW_MIRROR)?,
                window_mirror::CENTRE,
                window_mirror::SCALE,
            ),
            window_mirror::ALPHA,
            draw_order::WINDOW_MIRROR,
            false,
        ),
        layer(
            Quad::window(skin.get(skin::WINDOW)?, window_layout::CENTRE, window_layout::SCALE),
            1.0,
            draw_order::WINDOW,
            false,
        ),
    ]);
    if let Some(art) = art {
        out.extend([
            layer(
                Quad::jacket(
                    art,
                    JACKET_SIZE,
                    middle_jacket_mirror::CENTRE,
                    middle_jacket_mirror::SCALE,
                    middle_jacket_mirror::TURN,
                    false,
                ),
                middle_jacket_mirror::ALPHA,
                draw_order::MIDDLE_JACKETS,
                true,
            ),
            layer(
                Quad::jacket(
                    art,
                    middle_jacket::SIZE,
                    middle_jacket::CENTRE,
                    middle_jacket::SCALE,
                    middle_jacket::TURN,
                    false,
                ),
                1.0,
                draw_order::MIDDLE_JACKETS,
                true,
            ),
        ]);
    }
    out.extend([
        Layer {
            quad: Quad::window(
                skin.get(skin::REFLECTION)?,
                reflection::CENTRE,
                reflection::SCALE,
            ),
            tint: [grey, grey, grey, 1.0],
            order: draw_order::SCREENS,
            masked: false,
        },
        layer(
            Quad::window(skin.get(skin::SCREEN)?, screen::CENTRE, screen::SCALE),
            1.0,
            draw_order::SCREENS,
            true,
        ),
    ]);
    Some(out)
}
