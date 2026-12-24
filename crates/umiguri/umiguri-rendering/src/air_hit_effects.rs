//! Hit effects of AIR notes.

use chunithm_gameplay::{HitFlash, Judgment};
use crate::assets::UmiguriAssets;
use crate::background::{hash_multiplier, hash01};
use crate::ground_hit_effects::{LANE_SEED_SCALE, STEEP_SLANT_DEPTH, STEEP_SLANT_HEIGHT};
use lumina_graphics::camera::{FIELD_Z_SPAN, air_height_to_y, slant_j};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, Vertex};
use std::f32::consts::PI;

/// Model height of a standard AIR note, used when an effect has no height of its own.
const STANDARD_AIR_HEIGHT: i32 = 80;

/// Tint of the effects that take the color of the judgment.
mod judgment_color {
    pub const JUSTICE_CRITICAL: [f32; 3] = [1.0, 1.0, 1.0];
    pub const JUSTICE: [f32; 3] = [228.0 / 255.0, 122.0 / 255.0, 0.0];
    pub const ATTACK: [f32; 3] = [32.0 / 255.0, 189.0 / 255.0, 27.0 / 255.0];
    pub const MISS: [f32; 3] = [0.6, 0.6, 0.6];
}

/// Tint of the AIR arrow and AIR sustain effects for each judgment.
mod aurora_color {
    pub const JUSTICE_CRITICAL: [f32; 3] = [1.0, 1.0, 0.125];
    pub const JUSTICE: [f32; 3] = [1.0, 0.55, 0.0];
    pub const ATTACK: [f32; 3] = [0.1, 0.85, 1.0];
    pub const MISS: [f32; 3] = [0.6, 0.6, 0.6];
}

pub(crate) fn judge_tint(j: Judgment) -> [f32; 3] {
    match j {
        Judgment::JusticeCritical => judgment_color::JUSTICE_CRITICAL,
        Judgment::Justice => judgment_color::JUSTICE,
        Judgment::Attack => judgment_color::ATTACK,
        Judgment::Miss => judgment_color::MISS,
    }
}

pub(crate) fn air_aurora_tint(j: Judgment) -> [f32; 3] {
    match j {
        Judgment::JusticeCritical => aurora_color::JUSTICE_CRITICAL,
        Judgment::Justice => aurora_color::JUSTICE,
        Judgment::Attack => aurora_color::ATTACK,
        Judgment::Miss => aurora_color::MISS,
    }
}

/// Shared numbers of the AIR arrow hit effect.
mod air_arrow {
    pub const FRAMES: f32 = 30.0;
    /// Length of the fade as a share of the effect.
    pub const FADE_SHARE: f32 = 0.6;
    /// Start of the fade, in units of [`FADE_SHARE`].
    pub const FADE_DELAY: f32 = 0.375;
    pub const MINIMUM_LANES: f64 = 1.0;
    pub const MAXIMUM_LANES: f64 = 16.0;
    /// World width of a lane.
    pub const LANE_WIDTH: f32 = 64.0;
    pub const WIDTH_SCALE: f32 = 0.95;
}

/// Curtain of light (`fxAirAurora.dds`), in world units.
mod aurora {
    /// Part of the tint that stays where the gradient texture is black.
    pub const GRADIENT_FLOOR: f32 = 0.45;
    /// Part of the tint that the gradient texture scales.
    pub const GRADIENT_RANGE: f32 = 0.55;
    pub const DOWN_HEIGHT: f32 = 466.0;
    pub const UP_HEIGHT: f32 = 233.0;
    pub const UP_HEIGHT_SCALE: f32 = 1.6;
    /// Bottom edge as a share of the height.
    pub const BOTTOM_SHARE: f32 = -0.375;
    /// Sideways shift of the texture over the whole effect.
    pub const SCROLL: f32 = 0.25;
    pub const LEFT_GRADIENT_U: f32 = 0.15;
    pub const RIGHT_GRADIENT_U: f32 = 0.85;
    pub const ALPHA: f32 = 0.45;
    /// Repeats of the texture per lane.
    pub const TILES_PER_LANE: f32 = 0.25;
}

/// Falling wave of an AIR down (`fxAir.dds` cell 0), in world units.
mod slam_wave {
    /// Start as a share of the effect.
    pub const START: f32 = 0.125;
    /// Rest of the effect after the start.
    pub const SPAN: f32 = 0.875;
    /// The wave is down after one part in this many of the effect.
    pub const FALL_RATE: f32 = 4.0;
    pub const TOP_Y: f32 = 291.25;
    /// Share of the height that the wave falls below the ground.
    pub const BELOW_GROUND_SHARE: f32 = 0.1875;
    pub const FADE_IN_SHARE: f32 = 0.125;
    pub const FADE_OUT_SHARE: f32 = 0.25;
    pub const ALPHA: f32 = 0.625;
    /// A wave at or below this opacity is not drawn.
    pub const MINIMUM_ALPHA: f32 = 0.005;
    pub const CELL_RIGHT_U: f32 = 0.248_046_88;
}

/// Vertical streaks (`fxAir.dds` cell 2), in world units.
mod air_streak {
    pub const PER_LANE: u32 = 4;
    pub const MINIMUM_COUNT: u32 = 12;
    pub const MAXIMUM_COUNT: u32 = 32;
    pub const DOWN_TRAVEL: f32 = 360.0;
    pub const DOWN_Y_SPREAD: f32 = 80.0;
    pub const UP_START_Y: f32 = 30.0;
    pub const UP_TRAVEL: f32 = 280.0;
    pub const UP_Y_SPREAD: f32 = 60.0;
    pub const LENGTH: f32 = 95.0;
    pub const LENGTH_SPREAD: f32 = 70.0;
    pub const HALF_WIDTH: f32 = 6.0;
    pub const HALF_WIDTH_PER_LANE: f32 = 0.6;
    pub const DOWN_TOP_ALPHA: f32 = 0.25;
    pub const UP_TOP_ALPHA: f32 = 0.85;
    pub const DOWN_BOTTOM_ALPHA: f32 = 1.0;
    pub const UP_BOTTOM_ALPHA: f32 = 0.85;
    pub const CELL_LEFT_U: f32 = 0.501_953_1;
    pub const CELL_RIGHT_U: f32 = 0.748_046_9;
}

/// Soft orbs (`fxAir.dds` cell 1), in world units.
mod air_orb {
    pub const PER_LANE: u32 = 8;
    pub const MINIMUM_LANES: u32 = 3;
    pub const MAXIMUM_LANES: u32 = 14;
    pub const HEIGHT: f32 = 466.0;
    pub const HEIGHT_SCALE: f32 = 0.468_75;
    /// Share of the aurora tint in the orb color; the offset lifts it towards white.
    pub const RED_SCALE: f32 = 0.75;
    pub const RED_OFFSET: f32 = 0.25;
    pub const GREEN_SCALE: f32 = 0.82;
    pub const GREEN_OFFSET: f32 = 0.18;
    pub const BLUE_SCALE: f32 = 0.90;
    pub const BLUE_OFFSET: f32 = 0.10;
    /// Share of the effect width that the orbs cover.
    pub const X_SPREAD: f32 = 0.95;
    pub const LOWEST_SHARE: f32 = 0.12;
    pub const HEIGHT_SPREAD: f32 = 0.88;
    pub const HALF_WIDTH: f32 = 18.0;
    pub const HALF_WIDTH_SPREAD: f32 = 22.0;
    /// Height of an orb relative to its width.
    pub const ASPECT: f32 = 1.15;
    pub const ALPHA: f32 = 0.32;
    pub const CELL_LEFT_U: f32 = 0.251_953_12;
    pub const CELL_RIGHT_U: f32 = 0.498_046_88;
}

/// Sparkling stars (`fxAir.dds` cell 3), in world units.
mod air_star {
    /// Life as a share of the effect.
    pub const LIFE: f32 = 0.75;
    /// The stars are drawn after this frame.
    pub const FIRST_FRAME: f32 = 1.0;
    pub const PER_LANE: u32 = 2;
    pub const MINIMUM_COUNT: u32 = 4;
    pub const MAXIMUM_COUNT: u32 = 16;
    pub const LOWEST_Y: f32 = 40.0;
    pub const HEIGHT_SPREAD: f32 = 280.0;
    /// Distance a star rises (AIR up) or sinks (AIR down) over the whole effect.
    pub const DRIFT: f32 = 60.0;
    pub const HALF_WIDTH: f32 = 24.0;
    pub const HALF_HEIGHT: f32 = 28.0;
    pub const CELL_LEFT_U: f32 = 0.751_953_1;
}

pub(crate) fn paint_air_arrow_hit_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, flash: &HitFlash, cx: f32, frames: f32, down: bool) {
    if frames >= air_arrow::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [red, green, blue] = air_aurora_tint(flash.judgment);
    let i_progress = (frames / air_arrow::FRAMES).clamp(0.0, 1.0);
    let d_fade = (1.0 - (((i_progress / air_arrow::FADE_SHARE - air_arrow::FADE_DELAY).clamp(0.0, 1.0)) * PI * 0.5).sin()).max(0.0);
    let w_lanes = flash.width.clamp(air_arrow::MINIMUM_LANES, air_arrow::MAXIMUM_LANES) as f32;
    let half_width = air_arrow::LANE_WIDTH * w_lanes * air_arrow::WIDTH_SCALE * 0.5;
    let seed = ((flash.lane_center * LANE_SEED_SCALE) as u32).wrapping_mul(hash_multiplier::GOLDEN_RATIO);

    // 1. Tiled `fxAirAurora.dds` modulated with `fxAirAuroraColor.dds` horizontal gradient (`(Repeat, Clamp)`).
    let sample_aurora_gradient = |u: f32| -> [f32; 3] {
        let px = assets.effect_air_aurora_color.cpu().sample(u, 0.5, WrapMode::Clamp, WrapMode::Clamp);
        [
            red * (aurora::GRADIENT_FLOOR + aurora::GRADIENT_RANGE * f32::from(px[0]) / 255.0),
            green * (aurora::GRADIENT_FLOOR + aurora::GRADIENT_RANGE * f32::from(px[1]) / 255.0),
            blue * (aurora::GRADIENT_FLOOR + aurora::GRADIENT_RANGE * f32::from(px[2]) / 255.0),
        ]
    };
    let n_height = if down {
        aurora::DOWN_HEIGHT * (1.0 - (1.0 - i_progress).powi(2))
    } else {
        aurora::UP_HEIGHT * aurora::UP_HEIGHT_SCALE * (1.0 - (1.0 - i_progress).powi(3))
    };
    let y_bot = aurora::BOTTOM_SHARE * n_height;
    let y_top = n_height;
    let z_bot = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y_bot;
    let z_top = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y_top;
    let u_scroll = aurora::SCROLL * i_progress;
    let aurora_left = sample_aurora_gradient(aurora::LEFT_GRADIENT_U);
    let aurora_right = sample_aurora_gradient(aurora::RIGHT_GRADIENT_U);
    let aurora_alpha = aurora::ALPHA * d_fade;
    framebuffer.draw_quad_textured(
        [
            Vertex::with_color([cx - half_width, y_top, z_top], [u_scroll, 1.0], [aurora_left[0], aurora_left[1], aurora_left[2], aurora_alpha]),
            Vertex::with_color([cx + half_width, y_top, z_top], [w_lanes * aurora::TILES_PER_LANE + u_scroll, 1.0], [aurora_right[0], aurora_right[1], aurora_right[2], aurora_alpha]),
            Vertex::with_color([cx + half_width, y_bot, z_bot], [w_lanes * aurora::TILES_PER_LANE + u_scroll, 0.0], [aurora_right[0], aurora_right[1], aurora_right[2], aurora_alpha]),
            Vertex::with_color([cx - half_width, y_bot, z_bot], [u_scroll, 0.0], [aurora_left[0], aurora_left[1], aurora_left[2], aurora_alpha]),
        ],
        &assets.effect_air_aurora,
        (WrapMode::Repeat, WrapMode::Clamp),
        BlendMode::Additive,
        [1.0; 4],
    );

    // 2. Air Down (`case 8`, `i_progress >= 0.125`) Slam Wave — `fxAir.dds` Cell 0 (`u = [0.0..0.248046875]`).
    if down && i_progress >= slam_wave::START {
        let slam_y = (1.0 - (slam_wave::FALL_RATE * i_progress).min(1.0).powi(4)) * slam_wave::TOP_Y - slam_wave::BELOW_GROUND_SHARE * slam_wave::TOP_Y;
        let k = (i_progress - slam_wave::START) / slam_wave::SPAN;
        let slam_a = if k < slam_wave::FADE_IN_SHARE {
            slam_wave::ALPHA * ((k / slam_wave::FADE_IN_SHARE) * PI * 0.5).sin()
        } else {
            slam_wave::ALPHA * (1.0 - (((k - slam_wave::FADE_IN_SHARE) / slam_wave::FADE_OUT_SHARE).clamp(0.0, 1.0) * PI * 0.5).sin())
        };
        if slam_a > slam_wave::MINIMUM_ALPHA {
            let z_s0 = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * slam_y;
            let z_s1 = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * slam_wave::TOP_Y;
            framebuffer.draw_quad_textured(
                [
                    Vertex::new([cx - half_width, slam_wave::TOP_Y, z_s1], [0.0, 1.0]),
                    Vertex::new([cx + half_width, slam_wave::TOP_Y, z_s1], [slam_wave::CELL_RIGHT_U, 1.0]),
                    Vertex::new([cx + half_width, slam_y, z_s0], [slam_wave::CELL_RIGHT_U, 0.0]),
                    Vertex::new([cx - half_width, slam_y, z_s0], [0.0, 0.0]),
                ],
                &assets.effect_air,
                clamp,
                BlendMode::Additive,
                [red, green, blue, slam_a],
            );
        }
    }

    // 3. Vertical Streaks — `fxAir.dds` Cell 2 (`u = [0.501953125..0.748046875]`), streak color `_`.
    let streak_count = (w_lanes as u32 * air_streak::PER_LANE).clamp(air_streak::MINIMUM_COUNT, air_streak::MAXIMUM_COUNT);
    let e_fade = (1.0 - i_progress.powi(2)).max(0.0);
    for index in 0..streak_count {
        let h0 = hash01(seed ^ index.wrapping_mul(hash_multiplier::WANG));
        let h1 = hash01(seed ^ index.wrapping_mul(hash_multiplier::XXHASH_PRIME_FIVE));
        let ox = cx + (h0 * 2.0 - 1.0) * half_width;
        let gradient_color = sample_aurora_gradient(h0);
        let y_progress = if down { 1.0 - (1.0 - i_progress).powi(2) } else { 1.0 - (1.0 - i_progress).powi(3) };
        let y0 = if down { air_streak::DOWN_TRAVEL * (1.0 - y_progress) + h1 * air_streak::DOWN_Y_SPREAD } else { air_streak::UP_START_Y + y_progress * air_streak::UP_TRAVEL + h1 * air_streak::UP_Y_SPREAD };
        let y1 = y0 + air_streak::LENGTH + h1 * air_streak::LENGTH_SPREAD;
        let sw = air_streak::HALF_WIDTH + w_lanes * air_streak::HALF_WIDTH_PER_LANE;
        let z0 = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y0;
        let z1 = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y1;
        let top_a = if down { air_streak::DOWN_TOP_ALPHA * e_fade } else { air_streak::UP_TOP_ALPHA * e_fade };
        let bot_a = if down { air_streak::DOWN_BOTTOM_ALPHA * e_fade } else { air_streak::UP_BOTTOM_ALPHA * e_fade };
        framebuffer.draw_quad_textured(
            [
                Vertex::with_color([ox - sw, y1, z1], [air_streak::CELL_LEFT_U, 1.0], [gradient_color[0], gradient_color[1], gradient_color[2], top_a]),
                Vertex::with_color([ox + sw, y1, z1], [air_streak::CELL_RIGHT_U, 1.0], [gradient_color[0], gradient_color[1], gradient_color[2], top_a]),
                Vertex::with_color([ox + sw, y0, z0], [air_streak::CELL_RIGHT_U, 0.0], [gradient_color[0], gradient_color[1], gradient_color[2], bot_a]),
                Vertex::with_color([ox - sw, y0, z0], [air_streak::CELL_LEFT_U, 0.0], [gradient_color[0], gradient_color[1], gradient_color[2], bot_a]),
            ],
            &assets.effect_air,
            clamp,
            BlendMode::Additive,
            [1.0; 4],
        );
    }

    // 4. Radial Orbs — `fxAir.dds` Cell 1 (`u = [0.251953125..0.498046875]`), `8 * clamp(w, 3, 14)` randomized orbs
    // with separate softer orb color `f` modulated by `fxAirAuroraColor`.
    let orb_count = air_orb::PER_LANE * (w_lanes.round() as u32).clamp(air_orb::MINIMUM_LANES, air_orb::MAXIMUM_LANES);
    let orb_max_y = air_orb::HEIGHT * (1.0 - (1.0 - i_progress).powi(2)) * air_orb::HEIGHT_SCALE;
    let orb_tint = [
        (red * air_orb::RED_SCALE + air_orb::RED_OFFSET).min(1.0),
        (green * air_orb::GREEN_SCALE + air_orb::GREEN_OFFSET).min(1.0),
        (blue * air_orb::BLUE_SCALE + air_orb::BLUE_OFFSET).min(1.0),
    ];
    for index in 0..orb_count {
        let h0 = hash01(seed ^ index.wrapping_mul(hash_multiplier::MURMUR_FIRST));
        let h1 = hash01(seed ^ index.wrapping_mul(hash_multiplier::MURMUR_SECOND));
        let h2 = hash01(seed ^ index.wrapping_mul(hash_multiplier::XXHASH_PRIME_FOUR));
        let ox = cx + (h0 * 2.0 - 1.0) * half_width * air_orb::X_SPREAD;
        let py = (air_orb::LOWEST_SHARE + air_orb::HEIGHT_SPREAD * h1) * orb_max_y;
        let pz = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * py;
        let r_x = air_orb::HALF_WIDTH + h2 * air_orb::HALF_WIDTH_SPREAD;
        let r_y = r_x * air_orb::ASPECT;
        let oc = sample_aurora_gradient(h0);
        framebuffer.draw_quad_textured(
            [
                Vertex::new([ox - r_x, py + r_y, pz], [air_orb::CELL_LEFT_U, 1.0]),
                Vertex::new([ox + r_x, py + r_y, pz], [air_orb::CELL_RIGHT_U, 1.0]),
                Vertex::new([ox + r_x, py - r_y, pz], [air_orb::CELL_RIGHT_U, 0.0]),
                Vertex::new([ox - r_x, py - r_y, pz], [air_orb::CELL_LEFT_U, 0.0]),
            ],
            &assets.effect_air,
            clamp,
            BlendMode::Additive,
            [orb_tint[0] * oc[0], orb_tint[1] * oc[1], orb_tint[2] * oc[2], air_orb::ALPHA * d_fade],
        );
    }

    // 5. Sparkle Stars (`i_progress < 0.75 && frames > 1`) — `fxAir.dds` Cell 3 (`u = [0.751953125..1.0]`).
    if i_progress < air_star::LIFE && frames > air_star::FIRST_FRAME {
        let star_a = (1.0 - ((i_progress / air_star::LIFE) * PI * 0.5).sin()).max(0.0);
        let star_count = (w_lanes as u32 * air_star::PER_LANE).clamp(air_star::MINIMUM_COUNT, air_star::MAXIMUM_COUNT);
        for index in 0..star_count {
            let h0 = hash01(seed ^ index.wrapping_mul(hash_multiplier::FX_HASH));
            let h1 = hash01(seed ^ index.wrapping_mul(hash_multiplier::PI_FRACTION));
            let ox = cx + (h0 * 2.0 - 1.0) * half_width;
            let py = air_star::LOWEST_Y + h1 * air_star::HEIGHT_SPREAD + (if down { -air_star::DRIFT } else { air_star::DRIFT }) * i_progress;
            let pz = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * py;
            framebuffer.draw_quad_textured(
                [
                    Vertex::new([ox - air_star::HALF_WIDTH, py + air_star::HALF_HEIGHT, pz], [air_star::CELL_LEFT_U, 1.0]),
                    Vertex::new([ox + air_star::HALF_WIDTH, py + air_star::HALF_HEIGHT, pz], [1.0, 1.0]),
                    Vertex::new([ox + air_star::HALF_WIDTH, py - air_star::HALF_HEIGHT, pz], [1.0, 0.0]),
                    Vertex::new([ox - air_star::HALF_WIDTH, py - air_star::HALF_HEIGHT, pz], [air_star::CELL_LEFT_U, 0.0]),
                ],
                &assets.effect_air,
                clamp,
                BlendMode::Additive,
                [red, green, blue, star_a],
            );
        }
    }
}

/// Expanding ring and green ball of an AIR-ACTION hit, in world units and frames.
mod air_action_ring {
    pub const FRAMES: f32 = 30.0;
    pub const HALF_WIDTH_PER_LANE: f32 = 40.0;
    pub const MINIMUM_HALF_WIDTH: f32 = 96.0;
    pub const HALF_DEPTH: f32 = 100.0;
    pub const ALPHA: f32 = 0.9;
    pub const FADE_IN_FRAMES: f32 = 5.0;
    pub const FADE_OUT_START_FRAME: f32 = 6.0;
    pub const FADE_OUT_FRAMES: f32 = 24.0;
    pub const BALL_HALF_WIDTH: f32 = 120.0;
    pub const BALL_SCALE_START: f32 = 0.5;
    pub const BALL_SCALE_GROWTH: f32 = 0.65;
    /// Depth of the ball relative to its width.
    pub const BALL_DEPTH_RATIO: f32 = 0.7;
    pub const BALL_RED: f32 = 0.105_88;
    pub const BALL_GREEN: f32 = 1.0;
    pub const BALL_BLUE: f32 = 0.137_25;
    pub const BALL_ALPHA: f32 = 0.72;
}

/// `fxAirActionFeedback` beam that runs down the track, in world units.
mod air_action_beam {
    /// Life of the beam, which is also the life of the whole effect.
    pub const FRAMES: f32 = 60.0;
    pub const ALPHA: f32 = 0.85;
    pub const HALF_WIDTH: f32 = 64.0;
    pub const HALF_LENGTH: f32 = 500.0;
    pub const RED: f32 = 0.45;
    pub const GREEN: f32 = 1.0;
    pub const BLUE: f32 = 0.55;
}

/// Blur and rotating rays of the last AIR-ACTION of a note, in world units, frames and radians.
mod air_action_end {
    pub const FRAMES: f32 = 28.0;
    pub const ALPHA: f32 = 0.9;
    pub const BLUR_HALF_WIDTH: f32 = 160.0;
    pub const BLUR_SCALE_START: f32 = 0.4;
    pub const BLUR_SCALE_GROWTH: f32 = 0.9;
    /// Height of the blur relative to its width.
    pub const BLUR_ASPECT: f32 = 0.5;
    pub const BLUR_RED: f32 = 0.5;
    pub const BLUR_GREEN: f32 = 0.87;
    pub const BLUR_BLUE: f32 = 0.4;
    pub const BLUR_ALPHA: f32 = 0.8;
    pub const RAYS: u32 = 50_u32;
    pub const RAYS_F32: f32 = 50.0;
    pub const ANGLE_SPREAD: f32 = 0.14;
    pub const TURN_PER_FRAME: f32 = 0.015;
    pub const TURN_SPREAD: f32 = 0.02;
    pub const INNER_RADIUS: f32 = 18.0;
    pub const INNER_RADIUS_GROWTH: f32 = 36.0;
    pub const OUTER_RADIUS: f32 = 110.0;
    pub const OUTER_RADIUS_SPREAD: f32 = 130.0;
    pub const OUTER_SCALE_START: f32 = 0.35;
    pub const OUTER_SCALE_GROWTH: f32 = 0.75;
    pub const RAY_HALF_WIDTH: f32 = 6.0;
    pub const RAY_HALF_WIDTH_SPREAD: f32 = 6.0;
    pub const VERTICAL_SQUASH: f32 = 0.55;
    pub const RAY_RED: f32 = 0.75;
    pub const RAY_GREEN: f32 = 1.0;
    pub const RAY_BLUE: f32 = 0.65;
    pub const RAY_ALPHA: f32 = 0.45;
}

pub(crate) fn paint_air_action_hit_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32, is_end: bool) {
    if frames >= air_action_beam::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let y = air_height_to_y(if f.height == 0 { STANDARD_AIR_HEIGHT } else { f.height }) as f32;
    let z = slant_j(f64::from(y)) as f32;
    let seed = ((f.lane_center * LANE_SEED_SCALE) as u32).wrapping_mul(hash_multiplier::GOLDEN_RATIO);

    // Expanding pure white `fxAirActionRing` + green `fxBall` (`[0.10588, 1.0, 0.13725]`).
    if frames < air_action_ring::FRAMES {
        let t = (frames / air_action_ring::FRAMES).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t).powi(3);
        let r_x = (f.width as f32 * air_action_ring::HALF_WIDTH_PER_LANE).max(air_action_ring::MINIMUM_HALF_WIDTH) * ease;
        let r_z = air_action_ring::HALF_DEPTH * ease;
        let alpha = if frames < air_action_ring::FADE_OUT_START_FRAME { air_action_ring::ALPHA * (frames / air_action_ring::FADE_IN_FRAMES).min(1.0) } else { air_action_ring::ALPHA * (1.0 - (frames - air_action_ring::FADE_OUT_START_FRAME) / air_action_ring::FADE_OUT_FRAMES).powi(2) };
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - r_x, y, z - r_z], [0.0, 0.0]),
                Vertex::new([cx + r_x, y, z - r_z], [1.0, 0.0]),
                Vertex::new([cx + r_x, y, z + r_z], [1.0, 1.0]),
                Vertex::new([cx - r_x, y, z + r_z], [0.0, 1.0]),
            ],
            &assets.effect_air_action_ring,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, alpha],
        );
        let br = air_action_ring::BALL_HALF_WIDTH * (air_action_ring::BALL_SCALE_START + air_action_ring::BALL_SCALE_GROWTH * ease);
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - br, y, z - br * air_action_ring::BALL_DEPTH_RATIO], [0.0, 0.0]),
                Vertex::new([cx + br, y, z - br * air_action_ring::BALL_DEPTH_RATIO], [1.0, 0.0]),
                Vertex::new([cx + br, y, z + br * air_action_ring::BALL_DEPTH_RATIO], [1.0, 1.0]),
                Vertex::new([cx - br, y, z + br * air_action_ring::BALL_DEPTH_RATIO], [0.0, 1.0]),
            ],
            &assets.effect_ball,
            clamp,
            BlendMode::Additive,
            [air_action_ring::BALL_RED, air_action_ring::BALL_GREEN, air_action_ring::BALL_BLUE, alpha * air_action_ring::BALL_ALPHA],
        );
    }

    // `fxAirActionFeedback` beam shooting down track (Normal/Alpha blend, 128x1000, full 60f).
    let ft = (frames / air_action_beam::FRAMES).clamp(0.0, 1.0);
    let framebuffer_z = z - ft * FIELD_Z_SPAN as f32;
    let framebuffer_a = (1.0 - ft).powi(2) * air_action_beam::ALPHA;
    framebuffer.draw_quad_textured(
        [
            Vertex::new([cx - air_action_beam::HALF_WIDTH, y, framebuffer_z - air_action_beam::HALF_LENGTH], [0.0, 0.0]),
            Vertex::new([cx + air_action_beam::HALF_WIDTH, y, framebuffer_z - air_action_beam::HALF_LENGTH], [1.0, 0.0]),
            Vertex::new([cx + air_action_beam::HALF_WIDTH, y, framebuffer_z + air_action_beam::HALF_LENGTH], [1.0, 1.0]),
            Vertex::new([cx - air_action_beam::HALF_WIDTH, y, framebuffer_z + air_action_beam::HALF_LENGTH], [0.0, 1.0]),
        ],
        &assets.effect_air_action_feedback,
        clamp,
        BlendMode::Alpha,
        [air_action_beam::RED, air_action_beam::GREEN, air_action_beam::BLUE, framebuffer_a],
    );

    // Final AIR-ACTION end radial burst (`fxAirActionEndBlur` + 50 rotating radial `fxAirActionEnd` rays).
    if is_end && frames < air_action_end::FRAMES {
        let et = (frames / air_action_end::FRAMES).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - et).powi(3);
        let ea = (1.0 - et.powi(2)).max(0.0) * air_action_end::ALPHA;
        let br = air_action_end::BLUR_HALF_WIDTH * (air_action_end::BLUR_SCALE_START + air_action_end::BLUR_SCALE_GROWTH * ease);
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - br, y + br * air_action_end::BLUR_ASPECT, z], [0.0, 0.0]),
                Vertex::new([cx + br, y + br * air_action_end::BLUR_ASPECT, z], [1.0, 0.0]),
                Vertex::new([cx + br, y - br * air_action_end::BLUR_ASPECT, z], [1.0, 1.0]),
                Vertex::new([cx - br, y - br * air_action_end::BLUR_ASPECT, z], [0.0, 1.0]),
            ],
            &assets.effect_air_action_end_blur,
            clamp,
            BlendMode::Additive,
            [air_action_end::BLUR_RED, air_action_end::BLUR_GREEN, air_action_end::BLUR_BLUE, ea * air_action_end::BLUR_ALPHA],
        );
        for index in 0..air_action_end::RAYS {
            let h0 = hash01(seed ^ index.wrapping_mul(hash_multiplier::WANG));
            let h1 = hash01(seed ^ index.wrapping_mul(hash_multiplier::XXHASH_PRIME_FIVE));
            let theta = (index as f32 / air_action_end::RAYS_F32) * 2.0 * PI + (h0 - 0.5) * air_action_end::ANGLE_SPREAD + frames * (air_action_end::TURN_PER_FRAME + air_action_end::TURN_SPREAD * h1);
            let (sin_t, cos_t) = theta.sin_cos();
            let r_in = air_action_end::INNER_RADIUS + air_action_end::INNER_RADIUS_GROWTH * ease;
            let r_out = (air_action_end::OUTER_RADIUS + air_action_end::OUTER_RADIUS_SPREAD * h1) * (air_action_end::OUTER_SCALE_START + air_action_end::OUTER_SCALE_GROWTH * ease);
            let rw = air_action_end::RAY_HALF_WIDTH + air_action_end::RAY_HALF_WIDTH_SPREAD * h0;
            let px = -sin_t * rw;
            let py = cos_t * rw * air_action_end::VERTICAL_SQUASH;
            let x0 = cx + cos_t * r_in;
            let y0 = y + sin_t * r_in * air_action_end::VERTICAL_SQUASH;
            let x1 = cx + cos_t * r_out;
            let y1 = y + sin_t * r_out * air_action_end::VERTICAL_SQUASH;
            framebuffer.draw_quad_textured(
                [
                    Vertex::new([x1 - px, y1 - py, z], [0.0, 1.0]),
                    Vertex::new([x1 + px, y1 + py, z], [1.0, 1.0]),
                    Vertex::new([x0 + px, y0 + py, z], [1.0, 0.0]),
                    Vertex::new([x0 - px, y0 - py, z], [0.0, 0.0]),
                ],
                &assets.effect_air_action_end,
                clamp,
                BlendMode::Additive,
                [air_action_end::RAY_RED, air_action_end::RAY_GREEN, air_action_end::RAY_BLUE, ea * air_action_end::RAY_ALPHA],
            );
        }
    }
}

/// Burst of `fxStar` particles at an AIR sustain tick, in world units, frames and radians.
mod air_hold_tick {
    pub const FRAMES: f32 = 30.0;
    pub const HALF_WIDTH_PER_LANE: f32 = 32.0;
    pub const MINIMUM_HALF_WIDTH: f32 = 64.0;
    pub const STARS: u32 = 40_u32;
    pub const SPREAD_START: f32 = 0.15;
    pub const SPREAD_GROWTH: f32 = 1.05;
    pub const X_SPREAD: f32 = 32.0;
    pub const RISE: f32 = 12.0;
    pub const RISE_SPREAD: f32 = 88.0;
    pub const Y_SPREAD: f32 = 24.0;
    pub const HALF_SIZE: f32 = 10.0;
    pub const HALF_SIZE_SPREAD: f32 = 16.0;
    pub const SHRINK: f32 = 0.45;
    pub const TURN_PER_FRAME: f32 = 0.12;
    pub const TURN_SPREAD: f32 = 0.14;
    pub const ALPHA: f32 = 0.45;
    pub const ALPHA_SPREAD: f32 = 0.45;
}

pub(crate) fn paint_air_hold_tick_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, flash: &HitFlash, cx: f32, frames: f32) {
    if frames >= air_hold_tick::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [red, green, blue] = air_aurora_tint(flash.judgment);
    let progress = (frames / air_hold_tick::FRAMES).clamp(0.0, 1.0);
    let alpha = (1.0 - progress.powi(2)).max(0.0);
    let half_width = (flash.width as f32 * air_hold_tick::HALF_WIDTH_PER_LANE).max(air_hold_tick::MINIMUM_HALF_WIDTH);
    let base_y = air_height_to_y(if flash.height == 0 { STANDARD_AIR_HEIGHT } else { flash.height }) as f32;
    let seed = ((flash.lane_center * LANE_SEED_SCALE) as u32).wrapping_mul(hash_multiplier::MURMUR_FIRST);
    // UMIGURI `z(11)`: 30f burst of 40 rotating multi-size `fxStar` particles at `air_y`.
    for index in 0..air_hold_tick::STARS {
        let h0 = hash01(seed ^ index.wrapping_mul(hash_multiplier::WANG));
        let h1 = hash01(seed ^ index.wrapping_mul(hash_multiplier::XXHASH_PRIME_FIVE));
        let h2 = hash01(seed ^ index.wrapping_mul(hash_multiplier::MURMUR_SECOND));
        let direction = h0 * 2.0 - 1.0;
        let sx = cx + direction * half_width * (air_hold_tick::SPREAD_START + air_hold_tick::SPREAD_GROWTH * progress) + (h1 - 0.5) * air_hold_tick::X_SPREAD;
        let sy = base_y + (air_hold_tick::RISE + h1 * air_hold_tick::RISE_SPREAD) * progress + (h2 - 0.5) * air_hold_tick::Y_SPREAD;
        let slant_z = slant_j(f64::from(sy.max(0.0))) as f32;
        let sr = (air_hold_tick::HALF_SIZE + h2 * air_hold_tick::HALF_SIZE_SPREAD) * (1.0 - air_hold_tick::SHRINK * progress);
        let rotation = h0 * 2.0 * PI + (if index % 2 == 0 { 1.0 } else { -1.0 }) * frames * (air_hold_tick::TURN_PER_FRAME + air_hold_tick::TURN_SPREAD * h1);
        let (s, c) = rotation.sin_cos();
        let rx = |lx: f32, ly: f32| -> [f32; 3] { [sx + lx * c - ly * s, sy + lx * s + ly * c, slant_z] };
        framebuffer.draw_quad_textured(
            [
                Vertex::new(rx(-sr, sr), [0.0, 0.0]),
                Vertex::new(rx(sr, sr), [1.0, 0.0]),
                Vertex::new(rx(sr, -sr), [1.0, 1.0]),
                Vertex::new(rx(-sr, -sr), [0.0, 1.0]),
            ],
            &assets.effect_star,
            clamp,
            BlendMode::Additive,
            [red, green, blue, alpha * (air_hold_tick::ALPHA + air_hold_tick::ALPHA_SPREAD * h2)],
        );
    }
}

/// `fxAirCrush` sprite sheet of an AIR-CRUSH hit, in world units and frames.
mod air_crush {
    /// Life of the whole effect.
    pub const FRAMES: f32 = 24.0;
    /// Distance behind the slanted plane.
    pub const DEPTH: f32 = 500.0;
    pub const HALF_WIDTH_PER_LANE: f32 = 38.0;
    pub const MINIMUM_HALF_WIDTH: f32 = 96.0;
    pub const SHEET_FRAMES: f32 = 15.0;
    pub const CELLS_PER_FRAME: f32 = 2.666_67;
    pub const LAST_CELL: usize = 39;
    pub const SHEET_COLUMNS: usize = 8;
    pub const SHEET_COLUMNS_F32: f32 = 8.0;
    pub const SHEET_ROWS: f32 = 5.0;
    /// Texture coordinates cut off each side of a cell, so that its neighbors do not show.
    pub const CELL_INSET: f32 = 0.001;
    pub const HEIGHT_ABOVE: f32 = 128.0_f32;
    /// Part below the note relative to the part above it.
    pub const HEIGHT_BELOW_RATIO: f32 = 0.4;
    pub const ALPHA: f32 = 0.95;
}

/// Rotating `fxAirCrushBreak` shards, in world units, frames and radians.
mod crush_shard {
    pub const FRAMES: f32 = 15.0;
    pub const ALPHA: f32 = 0.95;
    /// Distance to the side as a share of the half width.
    pub const SIDE_TRAVEL: f32 = 0.78;
    pub const RISE: f32 = 85.0;
    /// Grows with the square of the time, against the rise.
    pub const FALL: f32 = 48.0;
    pub const HALF_SIZE: f32 = 26.0;
    pub const SHRINK: f32 = 0.30;
    pub const TURN_PER_FRAME: f32 = 0.24;
    pub const CELL_RIGHT_U: f32 = 0.25;
    pub const CELL_TOP_V: f32 = 0.75;
    pub const RED: f32 = 1.0;
    pub const GREEN: f32 = 0.92;
    pub const BLUE: f32 = 0.72;
}

/// Vertical `fxAirCrushBreak` streaks, in world units.
mod crush_streak {
    pub const ALPHA: f32 = 0.9;
    /// Distance to the side as a share of the half width.
    pub const SIDE_OFFSET: f32 = 0.35;
    pub const HALF_WIDTH: f32 = 14.0;
    pub const TOP_RISE: f32 = 120.0;
    pub const HEIGHT_ABOVE: f32 = 40.0;
    pub const HEIGHT_BELOW: f32 = 20.0;
    pub const CELL_RIGHT_U: f32 = 0.125;
    pub const CELL_BOTTOM_V: f32 = 0.75;
    pub const RED: f32 = 1.0;
    pub const GREEN: f32 = 0.92;
    pub const BLUE: f32 = 0.72;
}

pub(crate) fn paint_air_crush_hit_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32) {
    if frames >= air_crush::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [jr, jg, jb] = judge_tint(f.judgment);
    let y = air_height_to_y(f.height) as f32;
    // UMIGURI AirCrush hit VFX Z offset (`slant_j(y) - 500.0`).
    let z = slant_j(f64::from(y)) as f32 - air_crush::DEPTH;
    let half_width = (f.width as f32 * air_crush::HALF_WIDTH_PER_LANE).max(air_crush::MINIMUM_HALF_WIDTH);

    // 15f 8x5 `fxAirCrush` spritesheet (`frame = floor(2.66667 * g)`, bottom-row-first `v1 = 1 - floor(k/8)/5`).
    if frames < air_crush::SHEET_FRAMES {
        let index = ((frames * air_crush::CELLS_PER_FRAME) as usize).min(air_crush::LAST_CELL);
        let column = (index % air_crush::SHEET_COLUMNS) as f32;
        let row = (index / air_crush::SHEET_COLUMNS) as f32;
        let u0 = column / air_crush::SHEET_COLUMNS_F32 + air_crush::CELL_INSET;
        let u1 = (column + 1.0) / air_crush::SHEET_COLUMNS_F32 - air_crush::CELL_INSET;
        let v0 = 1.0 - (row + 1.0) / air_crush::SHEET_ROWS + air_crush::CELL_INSET;
        let v1 = 1.0 - row / air_crush::SHEET_ROWS - air_crush::CELL_INSET;
        let hh = air_crush::HEIGHT_ABOVE;
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - half_width, y + hh, z], [u0, v0]),
                Vertex::new([cx + half_width, y + hh, z], [u1, v0]),
                Vertex::new([cx + half_width, y - hh * air_crush::HEIGHT_BELOW_RATIO, z], [u1, v1]),
                Vertex::new([cx - half_width, y - hh * air_crush::HEIGHT_BELOW_RATIO, z], [u0, v1]),
            ],
            &assets.effect_air_crush,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, air_crush::ALPHA],
        );

        // 15f rotating `fxAirCrushBreak` shards (`v = [0.75..1.0]`, Alpha).
        let progress = (frames / crush_shard::FRAMES).clamp(0.0, 1.0);
        let sa = (1.0 - progress).powi(2) * crush_shard::ALPHA;
        for direction in [-1.0_f32, 1.0] {
            let sx = cx + direction * (half_width * crush_shard::SIDE_TRAVEL) * progress;
            let sy = y + crush_shard::RISE * progress - crush_shard::FALL * progress * progress;
            let slant_z = slant_j(f64::from(sy.max(0.0))) as f32 - air_crush::DEPTH;
            let sr = crush_shard::HALF_SIZE * (1.0 - crush_shard::SHRINK * progress);
            let rotation = direction * frames * crush_shard::TURN_PER_FRAME;
            let (sin_r, cos_r) = rotation.sin_cos();
            let rx = |lx: f32, ly: f32| -> [f32; 3] { [sx + lx * cos_r - ly * sin_r, sy + lx * sin_r + ly * cos_r, slant_z] };
            framebuffer.draw_quad_textured(
                [
                    Vertex::new(rx(-sr, sr), [0.0, crush_shard::CELL_TOP_V]),
                    Vertex::new(rx(sr, sr), [crush_shard::CELL_RIGHT_U, crush_shard::CELL_TOP_V]),
                    Vertex::new(rx(sr, -sr), [crush_shard::CELL_RIGHT_U, 1.0]),
                    Vertex::new(rx(-sr, -sr), [0.0, 1.0]),
                ],
                &assets.effect_air_crush_break,
                clamp,
                BlendMode::Alpha,
                [crush_shard::RED, crush_shard::GREEN, crush_shard::BLUE, sa],
            );
        }
    }

    // `fxAirCrushBreak` vertical streaks (`u = [0..0.125]`, Additive).
    let bt = (frames / air_crush::FRAMES).clamp(0.0, 1.0);
    let ba = (1.0 - bt).powi(2) * crush_streak::ALPHA;
    for direction in [-1.0_f32, 1.0] {
        let kx = cx + direction * (half_width * crush_streak::SIDE_OFFSET);
        framebuffer.draw_quad_textured(
            [
                Vertex::new([kx - crush_streak::HALF_WIDTH, y + crush_streak::TOP_RISE * bt + crush_streak::HEIGHT_ABOVE, z], [0.0, 0.0]),
                Vertex::new([kx + crush_streak::HALF_WIDTH, y + crush_streak::TOP_RISE * bt + crush_streak::HEIGHT_ABOVE, z], [crush_streak::CELL_RIGHT_U, 0.0]),
                Vertex::new([kx + crush_streak::HALF_WIDTH, y - crush_streak::HEIGHT_BELOW, z], [crush_streak::CELL_RIGHT_U, crush_streak::CELL_BOTTOM_V]),
                Vertex::new([kx - crush_streak::HALF_WIDTH, y - crush_streak::HEIGHT_BELOW, z], [0.0, crush_streak::CELL_BOTTOM_V]),
            ],
            &assets.effect_air_crush_break,
            clamp,
            BlendMode::Additive,
            [crush_streak::RED, crush_streak::GREEN, crush_streak::BLUE, ba],
        );
    }
}
