//! Sky, color plates and the 3D tile grid behind the playfield.

use chunithm_charting::model::Difficulty;
use lumina_graphics::raster::{BlendMode, Framebuffer, Vertex};
use std::f32::consts::PI;
use std::sync::OnceLock;

/// Corner colors of the sky gradient, exactly as `_default_umiguri_new` has them (`b.Ec` 179835..179875).
mod sky {
    pub const TOP_LEFT: [u8; 3] = [46, 24, 104];
    pub const TOP_RIGHT: [u8; 3] = [139, 22, 93];
    pub const BOTTOM_LEFT: [u8; 3] = [85, 43, 61];
    pub const BOTTOM_RIGHT: [u8; 3] = [248, 149, 49];
}

pub(crate) fn paint_background_sky(framebuffer: &mut Framebuffer, difficulty: Difficulty) {
    if difficulty == Difficulty::WorldsEnd {
        // `_default_we` (`b.le` 180040..180056): pure black background.
        framebuffer.clear_corner_gradient([0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]);
    } else {
        // Exact `_default_umiguri_new` 4-corner diagonal gradient.
        framebuffer.clear_corner_gradient(sky::TOP_LEFT, sky::TOP_RIGHT, sky::BOTTOM_LEFT, sky::BOTTOM_RIGHT);
    }
}

/// The pulsing horizontal bands (`bg_plates`).
mod plate {
    pub const COUNT: i32 = 8;
    /// [`COUNT`] for the band height and the fade from top to bottom.
    pub const COUNT_F32: f32 = 8.0;
    /// Seconds each band pulses after the one above it.
    pub const PULSE_DELAY: f32 = 0.5;
    /// Seconds between two pulses of a band.
    pub const PULSE_PERIOD: f32 = 4.0;
    /// Share of the pulse lost per second.
    pub const PULSE_DECAY: f32 = 0.5;
    pub const OPACITY: f32 = 0.75;
    /// Bands at or below this opacity are not drawn.
    pub const MINIMUM_OPACITY: f32 = 0.004;
    pub const COLOR: [u8; 3] = [138, 26, 176];
    /// Opacity of the top edge of a band relative to its bottom edge.
    pub const TOP_OPACITY: f32 = 0.25;
}

pub(crate) fn paint_background_plates(framebuffer: &mut Framebuffer, difficulty: Difficulty, animation_time: f32) {
    if difficulty == Difficulty::WorldsEnd {
        return;
    }
    // 8 static-position pulsing `bg_plates` (`b.Ec`): equal horizontal bands with downward sweeping pulse wave.
    let h = framebuffer.height as f32;
    let band_height = h / plate::COUNT_F32;
    for i in 0..plate::COUNT {
        let fi = i as f32;
        let phase = (animation_time - plate::PULSE_DELAY * fi).rem_euclid(plate::PULSE_PERIOD);
        let pulse = (1.0 - phase * plate::PULSE_DECAY).max(0.0);
        let opacity = pulse * (1.0 - fi / plate::COUNT_F32) * plate::OPACITY;
        if opacity <= plate::MINIMUM_OPACITY {
            continue;
        }
        let y0 = (fi * band_height).floor() as i32;
        let y1 = ((fi + 1.0) * band_height).ceil() as i32;
        framebuffer.fill_2d_plate_sky(y0, y1, plate::COLOR, plate::TOP_OPACITY * opacity, opacity);
    }
}

/// Multipliers that turn an index or a lane into the seed of [`hash01`]. Each random value of a
/// particle uses another one, so that the values do not depend on each other.
pub(crate) mod hash_multiplier {
    /// 2^32 divided by the golden ratio.
    pub(crate) const GOLDEN_RATIO: u32 = 0x9e37_79b9;
    /// Multiplier of Thomas Wang's integer hash.
    pub(crate) const WANG: u32 = 0x27d4_eb2d;
    /// First multiplier of the MurmurHash3 finalizer.
    pub(crate) const MURMUR_FIRST: u32 = 0x85eb_ca6b;
    /// Second multiplier of the MurmurHash3 finalizer.
    pub(crate) const MURMUR_SECOND: u32 = 0xc2b2_ae35;
    /// Fourth prime of xxHash32.
    pub(crate) const XXHASH_PRIME_FOUR: u32 = 0x27d4_eb2f;
    /// Fifth prime of xxHash32.
    pub(crate) const XXHASH_PRIME_FIVE: u32 = 0x1656_67b1;
    /// Upper half of the 64-bit FxHash multiplier.
    pub(crate) const FX_HASH: u32 = 0x517c_c1b7;
    /// First 32 bits of the fraction of pi.
    pub(crate) const PI_FRACTION: u32 = 0x243f_6a88;
}

/// Constants of [`hash01`]: two rounds of xor-shift and multiply, then the low bits as a fraction.
mod hash_step {
    pub const MIDDLE_SHIFT: u32 = 15;
    pub const FIRST_MULTIPLIER: u32 = 0x7feb_352d;
    pub const SECOND_MULTIPLIER: u32 = 0x846c_a68b;
    /// The low 24 bits, which fit an `f32` exactly.
    pub const FRACTION_MASK: u32 = 0x00ff_ffff;
    /// 2^24.
    pub const FRACTION_RANGE: f32 = 16_777_216.0;
}

/// Deterministic fast hash in `[0, 1)` for procedural UMIGURI background tiles and VFX particles.
#[inline]
pub(crate) fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(hash_step::FIRST_MULTIPLIER);
    x ^= x >> hash_step::MIDDLE_SHIFT;
    x = x.wrapping_mul(hash_step::SECOND_MULTIPLIER);
    x ^= x >> 16;
    (x & hash_step::FRACTION_MASK) as f32 / hash_step::FRACTION_RANGE
}

#[derive(Clone, Copy)]
pub(crate) struct BackgroundTile {
    x_center: f32,
    h0: f32,
    offset_t: f32,
    bob_frequency: f32,
    offset_y: f32,
    normal_alpha: f32,
}

/// The 24x24 grid of background tiles, in world units and seconds.
mod tile {
    pub const COUNT: usize = 576;
    pub const ROWS: u32 = 24_u32;
    pub const COLUMNS: u32 = 24;
    /// [`COLUMNS`] for indexing the table.
    pub const COLUMNS_USIZE: usize = 24_usize;
    /// Distance between the centers of two tiles.
    pub const PITCH: f32 = 60.0;
    /// Column number of the middle of the grid.
    pub const CENTER_COLUMN: f32 = 11.5;
    /// Columns from the edge of the grid, where tiles are invisible, to the middle.
    pub const HALF_COLUMNS: f32 = 12.0;
    pub const TIME_OFFSET_SPREAD: f32 = 4.0;
    pub const MINIMUM_SPEED: f32 = 0.8;
    pub const SPEED_SPREAD: f32 = 1.4;
    pub const HEIGHT_SPREAD: f32 = 12.0;
    pub const BOB_HEIGHT: f32 = 4.0;
    /// Share of the tiles that bob; the others stay at height 0.
    pub const BOBBING_SHARE: f32 = 0.75;
    /// Opacity of the tiles in the middle columns.
    pub const ALPHA: f32 = 0.125;
    /// Tiles at or below this opacity are not drawn.
    pub const MINIMUM_ALPHA: f32 = 0.004;
    pub const RED: f32 = 111.0 / 255.0;
    pub const GREEN: f32 = 38.0 / 255.0;
    pub const BLUE: f32 = 158.0 / 255.0;
    /// World units per second towards the player.
    pub const SCROLL_SPEED: f32 = 25.0;
    /// Distance of the far end of the grid.
    pub const FAR_Z: f32 = 600.0;
    /// Rows nearer than this are not drawn.
    pub const NEAREST_Z: f32 = 650.0;
}

/// Bit patterns that give each random property of a tile its own seed.
mod tile_seed {
    /// Decides whether the tile bobs and whether WORLD'S END shows it.
    pub const SELECTION: u32 = 0x1234_5678;
    pub const TIME_OFFSET: u32 = 0x517c_c1b7;
    pub const SPEED: u32 = 0x243f_6a88;
    pub const HEIGHT: u32 = 0x85a3_08d3;
}

/// Flicker of the tiles behind a WORLD'S END chart.
mod glitch {
    /// Changes per second.
    pub const RATE: f32 = 12.0;
    /// Share of the tiles that are drawn.
    pub const VISIBLE_SHARE: f32 = 0.75;
    pub const MINIMUM_ALPHA: f32 = 0.18;
    pub const ALPHA_SPREAD: f32 = 0.32;
    pub const MAXIMUM_ALPHA: f32 = 0.5;
    /// Share of the tiles that take a random hue.
    pub const COLORED_SHARE: f32 = 0.25;
    /// Sectors of the color wheel.
    pub const HUE_SECTORS: f32 = 6.0;
    /// Red of the tiles without a random hue.
    pub const PLAIN_RED: f32 = 0.35;
    pub const PLAIN_GREEN: f32 = 0.28;
    pub const PLAIN_BLUE: f32 = 0.45;
    pub const PLAIN_ALPHA_SCALE: f32 = 0.5;
}

pub(crate) fn background_tile_table() -> &'static [BackgroundTile; tile::COUNT] {
    static TABLE: OnceLock<[BackgroundTile; tile::COUNT]> = OnceLock::new();
    TABLE.get_or_init(|| {
        std::array::from_fn(|i| {
            let index = i as u32;
            let color = index % tile::COLUMNS;
            let h0 = hash01(index.wrapping_mul(hash_multiplier::GOLDEN_RATIO) ^ tile_seed::SELECTION);
            let offset_t = hash01(index ^ tile_seed::TIME_OFFSET) * tile::TIME_OFFSET_SPREAD;
            let speed = tile::MINIMUM_SPEED + hash01(index ^ tile_seed::SPEED) * tile::SPEED_SPREAD;
            let offset_y = (hash01(index ^ tile_seed::HEIGHT) - 0.5) * tile::HEIGHT_SPREAD;
            let edge_fade = (1.0 - ((color as f32 / tile::HALF_COLUMNS) - 1.0).abs()).clamp(0.0, 1.0);
            BackgroundTile {
                x_center: (color as f32 - tile::CENTER_COLUMN) * tile::PITCH,
                h0,
                offset_t,
                bob_frequency: (PI * 0.5) / speed,
                offset_y,
                normal_alpha: tile::ALPHA * edge_fade,
            }
        })
    })
}

pub(crate) fn paint_background_tile_grid(framebuffer: &mut Framebuffer, difficulty: Difficulty, animation_time: f32) {
    // Exact `b.Ec` / `b.le` 24x24 scrolling & bobbing 3D tile grid (`fov=75°`, `eye=(0,200,700)`, `target=(0,0,470)`).
    const AREA: f32 = 1440.0;
    const HALF_TILE: f32 = 27.5;
    let tiles = background_tile_table();
    let is_we = difficulty == Difficulty::WorldsEnd;
    let glitch_t = (animation_time * glitch::RATE) as u32;
    let base_z_shift = animation_time * tile::SCROLL_SPEED;

    for row in 0..tile::ROWS {
        let z_center = (base_z_shift + row as f32 * tile::PITCH).rem_euclid(AREA) - tile::FAR_Z;
        if z_center > tile::NEAREST_Z {
            continue;
        }
        let row_base = (row * tile::COLUMNS) as usize;
        for column in 0..tile::COLUMNS_USIZE {
            let index = (row_base + column) as u32;
            let tile = tiles[row_base + column];
            if is_we {
                if tile.h0 > glitch::VISIBLE_SHARE {
                    continue;
                }
            } else if tile.normal_alpha <= tile::MINIMUM_ALPHA {
                continue;
            }
            let bob = if tile.h0 < tile::BOBBING_SHARE {
                tile::BOB_HEIGHT * ((animation_time + tile.offset_t) * tile.bob_frequency).sin() + tile.offset_y
            } else {
                0.0
            };
            let color = if is_we {
                let glitch_hash = hash01(index ^ glitch_t.wrapping_mul(hash_multiplier::WANG));
                let a = (glitch::MINIMUM_ALPHA + glitch::ALPHA_SPREAD * glitch_hash).clamp(0.0, glitch::MAXIMUM_ALPHA);
                if glitch_hash < glitch::COLORED_SHARE {
                    let hue = hash01(index.wrapping_add(glitch_t)) * glitch::HUE_SECTORS;
                    let r = ((hue - 3.0).abs() - 1.0).clamp(0.0, 1.0);
                    let g = (2.0 - (hue - 2.0).abs()).clamp(0.0, 1.0);
                    let b = (2.0 - (hue - 4.0).abs()).clamp(0.0, 1.0);
                    [r, g, b, a]
                } else {
                    [glitch::PLAIN_RED, glitch::PLAIN_GREEN, glitch::PLAIN_BLUE, a * glitch::PLAIN_ALPHA_SCALE]
                }
            } else {
                [tile::RED, tile::GREEN, tile::BLUE, tile.normal_alpha]
            };
            let quad = [
                Vertex::with_color([tile.x_center - HALF_TILE, bob, z_center - HALF_TILE], [0.0, 0.0], color),
                Vertex::with_color([tile.x_center + HALF_TILE, bob, z_center - HALF_TILE], [1.0, 0.0], color),
                Vertex::with_color([tile.x_center + HALF_TILE, bob, z_center + HALF_TILE], [1.0, 1.0], color),
                Vertex::with_color([tile.x_center - HALF_TILE, bob, z_center + HALF_TILE], [0.0, 1.0], color),
            ];
            framebuffer.draw_quad_solid(quad, BlendMode::Alpha);
        }
    }
}
