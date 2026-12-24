//! Playfield base, divider lines, measure lines, judgment line, lane glows and field wall.

use chunithm_charting::model::Difficulty;
use chunithm_charting::playback::CompiledChart;
use chunithm_gameplay::{GameEngine, LaneGlowKind};
use chunithm_gameplay::input::{InputState, LANE_COUNT};
use crate::assets::UmiguriAssets;
use lumina_graphics::camera::{FIELD_HALF_WIDTH, FIELD_LANE_WIDTH, FIELD_RAIL_HALF_WIDTH, FIELD_Z_FAR, FIELD_Z_NEAR, FIELD_Z_SPAN, lane_left_x, slant_j};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, Vertex};
use lumina_play_settings::PlaySettings;

/// Start value of the 64-bit FNV-1a hash.
pub(crate) const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325_u64;

/// Multiplier of the 64-bit FNV-1a hash.
pub(crate) const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// U of the edge between the left rail and the playfield in the field texture (`J.Ho`).
const LEFT_RAIL_END_U: f32 = 0.0625_f32;

/// U of the edge between the playfield and the right rail in the field texture (`J.Ho`).
const RIGHT_RAIL_START_U: f32 = 0.9375_f32;

/// The `fieldColor` overlay is not drawn at or below this opacity.
const VISIBLE_DARKNESS_MIN: f32 = 0.005;

/// Lanes across the playfield.
const FIELD_LANES: f64 = 16.0;

/// Distance in front of the judgment line where the divider lines end (`J.Uo`).
const DIVIDER_FAR_DISTANCE: f32 = 3840.0_f32;

/// Z where the divider lines end behind the judgment line (`J.Uo`).
const DIVIDER_NEAR_Z: f32 = 100.0;

/// Y of the top edge of the field wall.
const WALL_HEIGHT: f32 = 1158.0_f32;

/// Repeats of the wall texture over the wall, in U and in V.
const WALL_TEXTURE_REPEATS: f32 = 5.333_33;

/// Seconds a bar line may be outside the visible range and still be considered, in charts without scroll changes.
const VISIBLE_SECONDS_MARGIN: f64 = 0.05;

/// Bar lines at or below this scroll progress (at the judgment line) are not drawn.
const BAR_LINE_PROGRESS_MIN: f64 = 0.004;

const BAR_LINE_EDGE_COLOR: [f32; 4] = [0.68, 0.62, 0.92, 0.55];
const BAR_LINE_MIDDLE_COLOR: [f32; 4] = [0.92, 0.90, 1.0, 0.85];

/// Half the Z extent of the judgment line.
const JUDGMENT_LINE_HALF_DEPTH: f32 = 30.0;

/// Seconds a touch glow takes to reach its full opacity.
const TOUCH_GLOW_RAMP_SECONDS: f32 = 0.05;
const TOUCH_GLOW_ALPHA: f32 = 0.5;

/// Z where a touch glow ends behind the judgment line (`J.Oo`).
const TOUCH_GLOW_NEAR_Z: f32 = 90.0_f32;

/// Seconds a judgment glow takes to fade out.
const JUDGMENT_GLOW_FADE_SECONDS: f32 = 0.14;

/// Glows at or below this opacity are not drawn.
const VISIBLE_GLOW_ALPHA_MIN: f32 = 0.002;

/// Distance in front of the judgment line where the lane glows end (`J.Oo`, `J.Vo`).
const GLOW_FAR_DISTANCE: f32 = 960.0;

/// Lane glow of a JUSTICE CRITICAL judgment.
mod justice_critical_glow {
    pub(super) const RED: f32 = 1.0;
    pub(super) const GREEN: f32 = 0.88;
    pub(super) const BLUE: f32 = 0.35;
    pub(super) const ALPHA: f32 = 0.48;
}

/// Lane glow of a JUSTICE judgment.
mod justice_glow {
    pub(super) const RED: f32 = 1.0;
    pub(super) const GREEN: f32 = 0.58;
    pub(super) const BLUE: f32 = 0.16;
    pub(super) const ALPHA: f32 = 0.42;
}

/// Lane glow of an ATTACK judgment.
mod attack_glow {
    pub(super) const RED: f32 = 0.22;
    pub(super) const GREEN: f32 = 0.86;
    pub(super) const BLUE: f32 = 0.32;
    pub(super) const ALPHA: f32 = 0.38;
}

pub(crate) fn static_base_key(framebuffer: &Framebuffer, settings: &PlaySettings, difficulty: Difficulty) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    for v in [
        u64::from(framebuffer.width),
        u64::from(framebuffer.height),
        difficulty as u64,
        u64::from(settings.field_color),
        settings.field_lines as u64,
        settings.field_line_color as u64,
        settings.field_background_theme as u64,
        u64::from(settings.field_wall),
    ] {
        h ^= v;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h | 1
}

pub(crate) fn paint_field_static(
    framebuffer: &mut Framebuffer,
    settings: &PlaySettings,
    difficulty: Difficulty,
) {
    let background_texture = UmiguriAssets::decode_field_background(settings.field_background_theme, difficulty);
    let z_near = FIELD_Z_NEAR as f32;
    let z_far = FIELD_Z_FAR as f32;
    let half = FIELD_HALF_WIDTH as f32;
    let rail = FIELD_RAIL_HALF_WIDTH as f32;
    let white = [1.0, 1.0, 1.0, 1.0];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Exact 3-slice field quad `J.Ho` (`177904..177953`):
    // Left rail `[-579, -512]` U `[0, 0.0625]`, Center `[-512, 512]` U `[0.0625, 0.9375]`, Right `[512, 579]` U `[0.9375, 1]`.
    // V = 1.0 at `Z = -5120` (far), V = 0.0 at `Z = +200` (near).
    // Rendered with mip-selected bilinear filtering (baked once into `static_field` at 0 ms/frame).
    let slices = [
        (-rail, -half, 0.0_f32, LEFT_RAIL_END_U),
        (-half, half, LEFT_RAIL_END_U, RIGHT_RAIL_START_U),
        (half, rail, RIGHT_RAIL_START_U, 1.0_f32),
    ];
    for (x0, x1, u0, u1) in slices {
        let quad = [
            Vertex::new([x0, 0.0, z_far], [u0, 1.0]),
            Vertex::new([x1, 0.0, z_far], [u1, 1.0]),
            Vertex::new([x1, 0.0, z_near], [u1, 0.0]),
            Vertex::new([x0, 0.0, z_near], [u0, 0.0]),
        ];
        framebuffer.draw_quad_textured_bilinear(quad, background_texture, clamp, BlendMode::Alpha, white);
    }

    // `fieldColor` darkness overlay (`J.No`, `177889..177904`).
    let dark_a = settings.field_darkness();
    if dark_a > VISIBLE_DARKNESS_MIN {
        let c = [0.0, 0.0, 0.0, dark_a];
        let quad = [
            Vertex::with_color([-half, 0.0, z_far], [0.0, 0.0], c),
            Vertex::with_color([half, 0.0, z_far], [1.0, 0.0], c),
            Vertex::with_color([half, 0.0, z_near], [1.0, 1.0], c),
            Vertex::with_color([-half, 0.0, z_near], [0.0, 1.0], c),
        ];
        framebuffer.draw_quad_solid(quad, BlendMode::Alpha);
    }
}

pub(crate) fn paint_field_lines(
    framebuffer: &mut Framebuffer,
    settings: &PlaySettings,
    difficulty: Difficulty,
    wall_progress: f64,
) {
    let divisions = settings.field_lines.divisions();
    if divisions <= 1 {
        return;
    }
    let texture = UmiguriAssets::decode_field_line(settings.field_line_color, difficulty);
    let half_width = settings.field_lines.half_width() as f32;
    let step = FIELD_LANES / divisions as f64;
    // Clip far extent to `field_wall` when lane cover is active (`k.Hl` depth-occludes `k.Pl`).
    let z_far = if settings.field_wall > 0 {
        (-DIVIDER_FAR_DISTANCE).max((-wall_progress * FIELD_Z_SPAN) as f32)
    } else {
        -DIVIDER_FAR_DISTANCE
    };
    // Exact `J.Uo` (`6250`): `0..=divisions` including outer `-512`/`+512` edges, `Z = [z_far, +100]`,
    // rendered with analytical sub-pixel AA so center & diagonal lines never vanish in the distance.
    for i in 0..=divisions {
        let x = lane_left_x(i as f64 * step) as f32;
        framebuffer.draw_field_line_aa(x, half_width, z_far, DIVIDER_NEAR_Z, texture);
    }
}

pub(crate) fn paint_field_wall(
    framebuffer: &mut Framebuffer,
    wall_progress: f64,
) {
    let rail = FIELD_RAIL_HALF_WIDTH as f32;
    let z_wall = (-wall_progress * FIELD_Z_SPAN) as f32;
    let y_top = WALL_HEIGHT;
    let z_top = z_wall + slant_j(f64::from(y_top)) as f32;
    let field_wall = UmiguriAssets::decode_field_wall();
    let quad = [
        Vertex::new([-rail, y_top, z_top], [0.0, 0.0]),
        Vertex::new([rail, y_top, z_top], [WALL_TEXTURE_REPEATS, 0.0]),
        Vertex::new([rail, 0.0, z_wall], [WALL_TEXTURE_REPEATS, WALL_TEXTURE_REPEATS]),
        Vertex::new([-rail, 0.0, z_wall], [0.0, WALL_TEXTURE_REPEATS]),
    ];
    framebuffer.draw_quad_textured_bilinear(quad, field_wall, (WrapMode::Repeat, WrapMode::Repeat), BlendMode::Alpha, [1.0; 4]);
}

pub(crate) fn paint_bar_lines(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    let half = FIELD_HALF_WIDTH as f32;
    let bars = if chart.has_scroll_modifiers {
        chart.bar_lines.as_slice()
    } else {
        let min_t = visual_time - VISIBLE_SECONDS_MARGIN;
        let max_t = visual_time + wall_progress * high_division + VISIBLE_SECONDS_MARGIN;
        let start = chart.bar_lines.partition_point(|b| b.time < min_t);
        let end = chart.bar_lines.partition_point(|b| b.time <= max_t);
        &chart.bar_lines[start..end]
    };
    let edge_c = BAR_LINE_EDGE_COLOR;
    let mid_c = BAR_LINE_MIDDLE_COLOR;
    for bar in bars {
        let pg = chart.bar_progress(bar.time, visual_time, high_division);
        if pg <= BAR_LINE_PROGRESS_MIN || pg > wall_progress {
            continue;
        }
        let z = (-pg * FIELD_Z_SPAN) as f32;
        framebuffer.draw_3d_hline_aa(half, z, edge_c, mid_c);
    }
}

pub(crate) fn paint_judgment_line(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets) {
    let half = FIELD_HALF_WIDTH as f32;
    let quad = [
        Vertex::new([-half, 0.0, -JUDGMENT_LINE_HALF_DEPTH], [0.0, 0.0]),
        Vertex::new([half, 0.0, -JUDGMENT_LINE_HALF_DEPTH], [1.0, 0.0]),
        Vertex::new([half, 0.0, JUDGMENT_LINE_HALF_DEPTH], [1.0, 1.0]),
        Vertex::new([-half, 0.0, JUDGMENT_LINE_HALF_DEPTH], [0.0, 1.0]),
    ];
    framebuffer.draw_quad_textured(quad, &assets.judge_line, (WrapMode::Clamp, WrapMode::Clamp), BlendMode::Alpha, [1.0; 4]);
}

pub(crate) fn paint_lane_glows(framebuffer: &mut Framebuffer, engine: &GameEngine, input: &InputState) {
    // Active key touch & judgment lane glow beams (`k.zl`, `J.Oo`/`J.Vo`: Z `[-960, +90]` touch, `[-960, 0]` judge).
    // Suppressed on lanes covered by an active ground HOLD/SLIDE sustain (`active_ground_long_lanes`),
    // as in UMIGURI.
    for lane in 0..LANE_COUNT {
        if (engine.active_ground_long_lanes & (1u16 << lane)) != 0 {
            continue;
        }
        let x0 = lane_left_x(lane as f64) as f32;
        let x1 = x0 + FIELD_LANE_WIDTH as f32;
        let held = input.lane_held(lane);
        let glow = engine.lane_glows[lane];
        let (r, g, b, alpha, z_near) = match glow.kind {
            LaneGlowKind::Touch => {
                // 50ms ramp-in, pure white `[1.0, 1.0, 1.0, 0.5]` held while finger is pressed.
                let ramp = (glow.age as f32 / TOUCH_GLOW_RAMP_SECONDS).clamp(0.0, 1.0);
                (1.0, 1.0, 1.0, TOUCH_GLOW_ALPHA * ramp, TOUCH_GLOW_NEAR_Z)
            }
            LaneGlowKind::JusticeCritical => {
                let fade = (1.0 - glow.age as f32 / JUDGMENT_GLOW_FADE_SECONDS).clamp(0.0, 1.0);
                (justice_critical_glow::RED, justice_critical_glow::GREEN, justice_critical_glow::BLUE, justice_critical_glow::ALPHA * fade, 0.0)
            }
            LaneGlowKind::Justice => {
                let fade = (1.0 - glow.age as f32 / JUDGMENT_GLOW_FADE_SECONDS).clamp(0.0, 1.0);
                (justice_glow::RED, justice_glow::GREEN, justice_glow::BLUE, justice_glow::ALPHA * fade, 0.0)
            }
            LaneGlowKind::Attack => {
                let fade = (1.0 - glow.age as f32 / JUDGMENT_GLOW_FADE_SECONDS).clamp(0.0, 1.0);
                (attack_glow::RED, attack_glow::GREEN, attack_glow::BLUE, attack_glow::ALPHA * fade, 0.0)
            }
            _ if held => (1.0, 1.0, 1.0, TOUCH_GLOW_ALPHA, TOUCH_GLOW_NEAR_Z),
            _ => continue,
        };
        if alpha <= VISIBLE_GLOW_ALPHA_MIN {
            continue;
        }
        let near_c = [r, g, b, alpha];
        let far_c = [r, g, b, 0.0];
        let quad = [
            Vertex::with_color([x0, 0.0, -GLOW_FAR_DISTANCE], [0.0, 0.0], far_c),
            Vertex::with_color([x1, 0.0, -GLOW_FAR_DISTANCE], [1.0, 0.0], far_c),
            Vertex::with_color([x1, 0.0, z_near], [1.0, 1.0], near_c),
            Vertex::with_color([x0, 0.0, z_near], [0.0, 1.0], near_c),
        ];
        framebuffer.draw_quad_solid(quad, BlendMode::Additive);
    }
}
