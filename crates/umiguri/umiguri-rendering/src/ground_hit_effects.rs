//! Hit effects of ground notes, sustains and the ones behind the playfield.

use chunithm_charting::model::Direction;
use chunithm_charting::playback::{CompiledChart, PlayNoteKind};
use chunithm_gameplay::{GameEngine, HitEffectKind, HitFlash};
use crate::air_hit_effects::{judge_tint, paint_air_action_hit_effect, paint_air_arrow_hit_effect, paint_air_crush_hit_effect, paint_air_hold_tick_effect};
use crate::assets::UmiguriAssets;
use crate::background::{hash_multiplier, hash01};
use lumina_graphics::camera::{AIR_BASE_Y, lane_center_x, slant_j};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture, Vertex};
use std::f32::consts::PI;

/// Frames per second that the effect timelines are counted in.
pub(crate) const EFFECT_FRAME_RATE: f64 = 60.0;

/// Precision of a lane position when it becomes the random seed of an effect: hundredths of a lane.
pub(crate) const LANE_SEED_SCALE: f64 = 100.0;

/// Distance an upright effect leans away from the player over [`STEEP_SLANT_HEIGHT`] units of height (see [`slant_o`]).
pub(crate) const STEEP_SLANT_DEPTH: f32 = 100.0;

/// Height over which an upright effect leans by [`STEEP_SLANT_DEPTH`].
pub(crate) const STEEP_SLANT_HEIGHT: f32 = 233.0;

/// Glow ball and `effect_slide_thunder` sprite sheet under a held SLIDE, in world units.
mod slide_keep {
    /// `NoteState::long_state` of a long note that is being held.
    pub const LONG_STATE_HELD: u8 = 1;
    pub const SHEET_FRAMES: usize = 30;
    pub const SHEET_COLUMNS: usize = 6;
    pub const SHEET_COLUMNS_F32: f32 = 6.0;
    pub const SHEET_ROWS: f32 = 5.0;
    /// Texture coordinates cut off each side of a cell, so that its neighbors do not show.
    pub const CELL_INSET: f32 = 0.001;
    pub const BALL_HALF_WIDTH: f32 = 360.0_f32;
    pub const BALL_HALF_DEPTH: f32 = 220.0_f32;
    pub const BALL_Y: f32 = 1.0;
    pub const BALL_COLOR: [f32; 4] = [0.098_04, 0.270_59, 0.541_18, 0.72];
    pub const THUNDER_HALF_WIDTH: f32 = 160.0_f32;
    pub const THUNDER_HALF_DEPTH: f32 = 108.8_f32;
    pub const THUNDER_Y: f32 = 2.0;
}

pub(crate) fn paint_slide_sustain_effect(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    engine: &GameEngine,
    visible: &[usize],
    visual_time: f64,
) {
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let frame = ((engine.animation_time * EFFECT_FRAME_RATE) as usize) % slide_keep::SHEET_FRAMES;
    let column = (frame % slide_keep::SHEET_COLUMNS) as f32;
    let row = (frame / slide_keep::SHEET_COLUMNS) as f32;
    let u0 = column / slide_keep::SHEET_COLUMNS_F32 + slide_keep::CELL_INSET;
    let u1 = (column + 1.0) / slide_keep::SHEET_COLUMNS_F32 - slide_keep::CELL_INSET;
    let v0 = 1.0 - (row + 1.0) / slide_keep::SHEET_ROWS + slide_keep::CELL_INSET;
    let v1 = 1.0 - row / slide_keep::SHEET_ROWS - slide_keep::CELL_INSET;

    for &index in visible {
        let note = &chart.notes[index];
        let note_state = &engine.states[index];
        // `NotesEffectTableRecord.bin` assigns `keep = 44` (`CHU_EF_Slide_Keep_v10.afb`) only to
        // Slide / SlideChain / SlideEnd; Hold / HoldEnd have `keep = 0` (no sustain keep VFX).
        if note.kind != PlayNoteKind::Slide || note_state.long_state != slide_keep::LONG_STATE_HELD {
            continue;
        }
        let Some((lane, width, _)) = note.sample_path_at(visual_time) else { continue };
        let cx = lane_center_x(lane, width) as f32;

        // Blue sustain glow ball (`fxBall.dds`, `[0.09804, 0.27059, 0.54118]`, `720x440` footprint).
        let ball_half_x = slide_keep::BALL_HALF_WIDTH;
        let ball_half_z = slide_keep::BALL_HALF_DEPTH;
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - ball_half_x, slide_keep::BALL_Y, -ball_half_z], [0.0, 0.0]),
                Vertex::new([cx + ball_half_x, slide_keep::BALL_Y, -ball_half_z], [1.0, 0.0]),
                Vertex::new([cx + ball_half_x, slide_keep::BALL_Y, ball_half_z], [1.0, 1.0]),
                Vertex::new([cx - ball_half_x, slide_keep::BALL_Y, ball_half_z], [0.0, 1.0]),
            ],
            &assets.effect_ball,
            clamp,
            BlendMode::Additive,
            slide_keep::BALL_COLOR,
        );

        let half_width = slide_keep::THUNDER_HALF_WIDTH;
        let hz = slide_keep::THUNDER_HALF_DEPTH;
        let quad = [
            Vertex::new([cx - half_width, slide_keep::THUNDER_Y, -hz], [u0, v0]),
            Vertex::new([cx + half_width, slide_keep::THUNDER_Y, -hz], [u1, v0]),
            Vertex::new([cx + half_width, slide_keep::THUNDER_Y, hz], [u1, v1]),
            Vertex::new([cx - half_width, slide_keep::THUNDER_Y, hz], [u0, v1]),
        ];
        framebuffer.draw_quad_textured(quad, &assets.effect_slide_thunder, clamp, BlendMode::Additive, [1.0; 4]);
    }
}

/// The four `fxStar` sparkles of a HOLD/SLIDE sustain tick, in world units.
mod sustain_tick {
    pub const FRAMES: f32 = 24.0;
    pub const ALPHA: f32 = 0.9;
    pub const SPREAD_PER_LANE: f32 = 24.0;
    pub const MINIMUM_SPREAD: f32 = 52.0;
    /// Sideways direction of each star, as a share of the spread.
    pub const DIRECTIONS: [f32; 4] = [-1.0_f32, -0.38, 0.38, 1.0];
    pub const SPREAD_START: f32 = 0.35;
    pub const SPREAD_GROWTH: f32 = 0.75;
    pub const RISE: f32 = 75.0;
    /// Extra rise of every second star.
    pub const ODD_STAR_RISE: f32 = 38.0;
    pub const HALF_SIZE: f32 = 18.0;
    pub const SHRINK: f32 = 0.45;
}

/// UMIGURI `case 6` (`179522`): HOLD/SLIDE sustain tick spawns only `fxStar` sparkles.
pub(crate) fn paint_hold_slide_tick_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32) {
    if frames >= sustain_tick::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [jr, jg, jb] = judge_tint(f.judgment);
    let progress = (frames / sustain_tick::FRAMES).clamp(0.0, 1.0);
    let sa = (1.0 - progress).powi(2) * sustain_tick::ALPHA;
    let spread = (f.width as f32 * sustain_tick::SPREAD_PER_LANE).max(sustain_tick::MINIMUM_SPREAD);
    for (i, direction) in sustain_tick::DIRECTIONS.iter().enumerate() {
        let sx = cx + direction * spread * (sustain_tick::SPREAD_START + sustain_tick::SPREAD_GROWTH * progress);
        let sy = (sustain_tick::RISE + (i % 2) as f32 * sustain_tick::ODD_STAR_RISE) * (1.0 - (1.0 - progress).powi(2));
        let slant_z = slant_j(f64::from(sy)) as f32;
        let r = sustain_tick::HALF_SIZE * (1.0 - sustain_tick::SHRINK * progress);
        framebuffer.draw_quad_textured(
            [
                Vertex::new([sx - r, sy + r, slant_z], [0.0, 0.0]),
                Vertex::new([sx + r, sy + r, slant_z], [1.0, 0.0]),
                Vertex::new([sx + r, sy - r, slant_z], [1.0, 1.0]),
                Vertex::new([sx - r, sy - r, slant_z], [0.0, 1.0]),
            ],
            &assets.effect_star,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, sa],
        );
    }
}

/// The behind-field ExTAP effect of every direction.
mod behind_ex_tap {
    pub const FRAMES: f32 = 30.0;
    pub const PALETTE_COLORS: usize = 5;
}

/// Streaks at both sides of the field for ExTAP up and down, in world units.
mod vertical_streak {
    /// Streaks on each side.
    pub const COUNT: u32 = 48_u32;
    /// The first streaks take a palette color, the others are white.
    pub const COLORED: u32 = 12;
    pub const LEFT_SEED: u32 = 1;
    pub const RIGHT_SEED: u32 = 2;
    /// Latest start of a streak as a share of the effect.
    pub const MAXIMUM_DELAY: f32 = 0.5;
    /// A streak runs this much faster than the effect: 15 of its 30 frames.
    pub const PLAYBACK_RATE: f32 = 2.0;
    pub const SIDE_X: f32 = 532.0;
    pub const SIDE_SPREAD: f32 = 200.0;
    pub const NEAREST_Z: f32 = 150.0;
    pub const DEPTH_SPREAD: f32 = 1920.0;
    pub const LENGTH: f32 = 700.0;
    pub const LENGTH_SPREAD: f32 = 200.0;
    pub const DOWN_START_Y: f32 = 1200.0;
    pub const UP_START_Y: f32 = -200.0;
    pub const TRAVEL: f32 = 1400.0;
    pub const ALPHA: f32 = 0.85;
    pub const HALF_WIDTH: f32 = 34.0;
}

/// Streaks around the field center for ExTAP center, in world units.
mod radial_streak {
    pub const COUNT: u32 = 80_u32;
    /// The first streaks take a palette color, the others are white.
    pub const COLORED: u32 = 20;
    /// Latest start of a streak as a share of the effect.
    pub const MAXIMUM_DELAY: f32 = 0.45;
    /// Life of a streak as a share of the effect.
    pub const LIFE: f32 = 0.55;
    pub const START_RADIUS: f32 = 2200.0;
    /// Share of the start radius a streak travels inward.
    pub const RADIUS_SHRINK: f32 = 0.75;
    pub const LENGTH: f32 = 520.0;
    pub const MINIMUM_RADIUS: f32 = 120.0;
    pub const CENTER_Y: f32 = 260.0;
    pub const VERTICAL_SQUASH: f32 = 0.65;
    pub const HALF_WIDTH: f32 = 40.0;
    /// Distance behind the judge line.
    pub const DEPTH: f32 = 1280.0;
    pub const ALPHA: f32 = 0.85;
}

/// Rotating ring for ExTAP rotate left and right, in world units.
mod ring {
    pub const ALPHA: f32 = 0.9;
    pub const TRAVEL_Z: f32 = -1400.0;
    /// Distance behind the judge line at the start.
    pub const START_DEPTH: f32 = 200.0;
    pub const SEGMENTS: u32 = 24_u32;
    pub const RADIUS: f32 = 980.0_f32;
    pub const CENTER_Y: f32 = 190.0;
    pub const VERTICAL_SQUASH: f32 = 0.65;
    pub const HALF_DEPTH: f32 = 160.0;
}

/// Streaks at both sides of the field for the remaining ExTAP directions, in world units.
mod horizontal_streak {
    /// Streaks on each side.
    pub const COUNT: u32 = 40_u32;
    /// The first streaks take a palette color, the others are white.
    pub const COLORED: u32 = 10;
    pub const LEFT_SEED: u32 = 3;
    pub const RIGHT_SEED: u32 = 4;
    /// Latest start of a streak as a share of the effect.
    pub const MAXIMUM_DELAY: f32 = 0.34;
    /// Life of a streak as a share of the effect: 20 of its 30 frames.
    pub const LIFE: f32 = 0.66;
    pub const LOWEST_Y: f32 = 40.0;
    pub const HEIGHT_SPREAD: f32 = 780.0;
    pub const NEAREST_Z: f32 = -200.0;
    pub const DEPTH_SPREAD: f32 = 1600.0;
    pub const LENGTH: f32 = 1800.0;
    pub const LENGTH_SPREAD: f32 = 600.0;
    pub const LENGTH_SCALE: f32 = 0.45;
    pub const INWARD_START_X: f32 = 2000.0;
    pub const INWARD_TRAVEL: f32 = 1500.0;
    pub const OUTWARD_START_X: f32 = 520.0;
    pub const OUTWARD_TRAVEL: f32 = 900.0;
    pub const HALF_HEIGHT: f32 = 45.0;
    pub const ALPHA: f32 = 0.85;
}

/// Pink glow and lightning bolts behind the field when a DAMAGE note is hit, in world units.
mod behind_damage {
    pub const FRAMES: f32 = 15.0;
    /// Distance behind the judge line.
    pub const DEPTH: f32 = 1280.0;
    pub const GLOW_HALF_WIDTH: f32 = 1800.0;
    pub const GLOW_HALF_HEIGHT: f32 = 1600.0;
    pub const GLOW_RED: f32 = 1.0;
    pub const GLOW_GREEN: f32 = 0.12;
    pub const GLOW_BLUE: f32 = 0.45;
    pub const GLOW_ALPHA: f32 = 0.65;
    pub const BOLT_COUNT: u32 = 2_u32;
    /// Cells of the sprite sheet between two bolts.
    pub const BOLT_CELL_STEP: u32 = 2;
    pub const SHEET_CELLS: u32 = 5;
    pub const SHEET_CELLS_F32: f32 = 5.0;
    /// Texture coordinates cut off each side of a cell, so that its neighbors do not show.
    pub const CELL_INSET: f32 = 0.002;
    pub const BOLT_RADIUS: f32 = 1600.0_f32;
    pub const CENTER_Y: f32 = 260.0;
    /// [`CENTER_Y`] for `slant_j`.
    pub const CENTER_Y_F64: f64 = 260.0;
    pub const VERTICAL_SQUASH: f32 = 0.7;
    pub const BOLT_HALF_WIDTH: f32 = 90.0;
    pub const BOLT_RED: f32 = 1.0;
    pub const BOLT_GREEN: f32 = 0.45;
    pub const BOLT_BLUE: f32 = 0.75;
}

/// Behind-field VFX (`k.gc`, `179577..179706`) rendered BEFORE `framebuffer.blit_static_field()` so the
/// opaque playfield occludes them (matching UMIGURI's WebGL stencil `NOTEQUAL 1`).
pub(crate) fn paint_behind_field_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, engine: &GameEngine) {
    const PALETTE: [[f32; 3]; behind_ex_tap::PALETTE_COLORS] = [
        [0.5, 0.875, 1.0],
        [1.0, 0.5, 0.875],
        [0.25, 1.0, 0.25],
        [0.0, 0.0, 1.0],
        [1.0, 0.25, 1.0],
    ];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    for f in &engine.flashes {
        let frames = (f.age * EFFECT_FRAME_RATE) as f32;
        let seed = ((f.lane_center * LANE_SEED_SCALE) as u32).wrapping_mul(hash_multiplier::GOLDEN_RATIO) ^ (f.width as u32);
        match f.kind {
            HitEffectKind::ExTap(direction) => {
                if frames >= behind_ex_tap::FRAMES {
                    continue;
                }
                let progress = (frames / behind_ex_tap::FRAMES).clamp(0.0, 1.0);
                match direction {
                    Direction::Up | Direction::Down => {
                        let moving_down = direction == Direction::Down;
                        // Vertical side streaks on left (`x = -532 - v`) and right (`x = 532 + v`), 15f life in 30f.
                        for side in [-1.0_f32, 1.0] {
                            for i in 0..vertical_streak::COUNT {
                                let h0 = hash01(seed ^ i.wrapping_mul(hash_multiplier::WANG) ^ if side < 0.0 { vertical_streak::LEFT_SEED } else { vertical_streak::RIGHT_SEED });
                                let t0 = h0 * vertical_streak::MAXIMUM_DELAY;
                                let local = (progress - t0) * vertical_streak::PLAYBACK_RATE;
                                if !(0.0..=1.0).contains(&local) {
                                    continue;
                                }
                                let v_offset = hash01(seed ^ i.wrapping_mul(hash_multiplier::XXHASH_PRIME_FIVE)) * vertical_streak::SIDE_SPREAD;
                                let z0 = vertical_streak::NEAREST_Z - hash01(seed ^ i.wrapping_mul(hash_multiplier::GOLDEN_RATIO)) * vertical_streak::DEPTH_SPREAD;
                                let x = side * (vertical_streak::SIDE_X + v_offset);
                                let h_length = (vertical_streak::LENGTH + vertical_streak::LENGTH_SPREAD * hash01(seed ^ i)) * (1.0 - (1.0 - local).powi(2));
                                let y0 = if moving_down { vertical_streak::DOWN_START_Y - local * vertical_streak::TRAVEL } else { vertical_streak::UP_START_Y + local * vertical_streak::TRAVEL };
                                let y1 = y0 + h_length;
                                let z_bot = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y0 + z0;
                                let z_top = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y1 + z0;
                                let [r, g, b] = if i < vertical_streak::COLORED { PALETTE[(i as usize) % behind_ex_tap::PALETTE_COLORS] } else { [1.0, 1.0, 1.0] };
                                let a = (1.0 - (local * PI * 0.5).sin()).max(0.0) * vertical_streak::ALPHA;
                                framebuffer.draw_quad_textured(
                                    [
                                        Vertex::new([x - vertical_streak::HALF_WIDTH, y1, z_top], [0.0, 0.0]),
                                        Vertex::new([x + vertical_streak::HALF_WIDTH, y1, z_top], [1.0, 0.0]),
                                        Vertex::new([x + vertical_streak::HALF_WIDTH, y0, z_bot], [1.0, 1.0]),
                                        Vertex::new([x - vertical_streak::HALF_WIDTH, y0, z_bot], [0.0, 1.0]),
                                    ],
                                    &assets.effect_ex_tap_background_line,
                                    clamp,
                                    BlendMode::Additive,
                                    [r, g, b, a],
                                );
                            }
                        }
                    }
                    Direction::Center => {
                        // Radial streaks shooting inward from `r = 2200` at `z = slant_j(y) - 1280`.
                        for i in 0..radial_streak::COUNT {
                            let h0 = hash01(seed ^ i.wrapping_mul(hash_multiplier::WANG));
                            let t0 = h0 * radial_streak::MAXIMUM_DELAY;
                            let local = ((progress - t0) / radial_streak::LIFE).clamp(0.0, 1.0);
                            if progress < t0 || progress > t0 + radial_streak::LIFE {
                                continue;
                            }
                            let angle = hash01(seed ^ i.wrapping_mul(hash_multiplier::MURMUR_FIRST)) * PI * 2.0;
                            let (sa, ca) = angle.sin_cos();
                            let r_out = radial_streak::START_RADIUS * (1.0 - local * radial_streak::RADIUS_SHRINK);
                            let r_in = (r_out - radial_streak::LENGTH).max(radial_streak::MINIMUM_RADIUS);
                            let x0 = ca * r_in;
                            let y0 = radial_streak::CENTER_Y + sa * r_in * radial_streak::VERTICAL_SQUASH;
                            let x1 = ca * r_out;
                            let y1 = radial_streak::CENTER_Y + sa * r_out * radial_streak::VERTICAL_SQUASH;
                            let px = -sa * radial_streak::HALF_WIDTH;
                            let py = ca * radial_streak::HALF_WIDTH;
                            let z0 = slant_j(f64::from(y0)) as f32 - radial_streak::DEPTH;
                            let z1 = slant_j(f64::from(y1)) as f32 - radial_streak::DEPTH;
                            let [r, g, b] = if i < radial_streak::COLORED { PALETTE[(i as usize) % behind_ex_tap::PALETTE_COLORS] } else { [1.0, 1.0, 1.0] };
                            let a = (1.0 - local.powi(2)) * radial_streak::ALPHA;
                            framebuffer.draw_quad_textured(
                                [
                                    Vertex::new([x1 - px, y1 - py, z1], [0.0, 0.0]),
                                    Vertex::new([x1 + px, y1 + py, z1], [1.0, 0.0]),
                                    Vertex::new([x0 + px, y0 + py, z0], [1.0, 1.0]),
                                    Vertex::new([x0 - px, y0 - py, z0], [0.0, 1.0]),
                                ],
                                &assets.effect_ex_tap_background_line,
                                clamp,
                                BlendMode::Additive,
                                [r, g, b, a],
                            );
                        }
                    }
                    Direction::RotateLeft | Direction::RotateRight => {
                        // Rotating ring mesh (`±π * u`, `y = 190`, `z = -1400 * ease(u) - 400`, `a = 1 - u^3`).
                        let sign = if direction == Direction::RotateLeft { -1.0_f32 } else { 1.0_f32 };
                        let ease = 1.0 - (1.0 - progress).powi(3);
                        let a = (1.0 - progress.powi(3)).max(0.0) * ring::ALPHA;
                        let z_ring = ring::TRAVEL_Z * ease - ring::START_DEPTH;
                        let rotation = sign * PI * progress;
                        let segments = ring::SEGMENTS;
                        let radius = ring::RADIUS;
                        for s in 0..segments {
                            let angle0 = rotation + (s as f32 / segments as f32) * PI * 2.0;
                            let angle1 = rotation + ((s + 1) as f32 / segments as f32) * PI * 2.0;
                            let x0 = angle0.cos() * radius;
                            let y0 = ring::CENTER_Y + angle0.sin() * radius * ring::VERTICAL_SQUASH;
                            let x1 = angle1.cos() * radius;
                            let y1 = ring::CENTER_Y + angle1.sin() * radius * ring::VERTICAL_SQUASH;
                            let [r, g, b] = PALETTE[(s as usize) % behind_ex_tap::PALETTE_COLORS];
                            framebuffer.draw_quad_textured(
                                [
                                    Vertex::new([x0, y0, z_ring - ring::HALF_DEPTH], [0.0, 0.0]),
                                    Vertex::new([x1, y1, z_ring - ring::HALF_DEPTH], [1.0, 0.0]),
                                    Vertex::new([x1, y1, z_ring + ring::HALF_DEPTH], [1.0, 1.0]),
                                    Vertex::new([x0, y0, z_ring + ring::HALF_DEPTH], [0.0, 1.0]),
                                ],
                                &assets.effect_ex_tap_background_line,
                                clamp,
                                BlendMode::Additive,
                                [r, g, b, a],
                            );
                        }
                    }
                    _ => {
                        // `InOut` / `OutIn` / `Left` / `Right`: horizontal side streaks (20f life in 30f, `h = 90`).
                        let inward = matches!(direction, Direction::OutIn);
                        let only_left = direction == Direction::Left;
                        let only_right = direction == Direction::Right;
                        for side in [-1.0_f32, 1.0] {
                            if (only_left && side > 0.0) || (only_right && side < 0.0) {
                                continue;
                            }
                            for i in 0..horizontal_streak::COUNT {
                                let h0 = hash01(seed ^ i.wrapping_mul(hash_multiplier::WANG) ^ if side < 0.0 { horizontal_streak::LEFT_SEED } else { horizontal_streak::RIGHT_SEED });
                                let t0 = h0 * horizontal_streak::MAXIMUM_DELAY;
                                let local = (progress - t0) / horizontal_streak::LIFE;
                                if !(0.0..=1.0).contains(&local) {
                                    continue;
                                }
                                let y = horizontal_streak::LOWEST_Y + hash01(seed ^ i.wrapping_mul(hash_multiplier::XXHASH_PRIME_FIVE)) * horizontal_streak::HEIGHT_SPREAD;
                                let z = horizontal_streak::NEAREST_Z - hash01(seed ^ i.wrapping_mul(hash_multiplier::GOLDEN_RATIO)) * horizontal_streak::DEPTH_SPREAD;
                                let length = (horizontal_streak::LENGTH + horizontal_streak::LENGTH_SPREAD * hash01(seed ^ i)) * (1.0 - (1.0 - local).powi(2));
                                let x_start = if inward {
                                    side * (horizontal_streak::INWARD_START_X - local * horizontal_streak::INWARD_TRAVEL)
                                } else {
                                    side * (horizontal_streak::OUTWARD_START_X + local * horizontal_streak::OUTWARD_TRAVEL)
                                };
                                let x_end = x_start + side * length * if inward { -horizontal_streak::LENGTH_SCALE } else { horizontal_streak::LENGTH_SCALE };
                                let [r, g, b] = if i < horizontal_streak::COLORED { PALETTE[(i as usize) % behind_ex_tap::PALETTE_COLORS] } else { [1.0, 1.0, 1.0] };
                                let a = (1.0 - local.powi(2)) * horizontal_streak::ALPHA;
                                framebuffer.draw_quad_textured(
                                    [
                                        Vertex::new([x_start, y + horizontal_streak::HALF_HEIGHT, z], [0.0, 0.0]),
                                        Vertex::new([x_end, y + horizontal_streak::HALF_HEIGHT, z], [0.0, 1.0]),
                                        Vertex::new([x_end, y - horizontal_streak::HALF_HEIGHT, z], [1.0, 1.0]),
                                        Vertex::new([x_start, y - horizontal_streak::HALF_HEIGHT, z], [1.0, 0.0]),
                                    ],
                                    &assets.effect_ex_tap_background_line,
                                    clamp,
                                    BlendMode::Additive,
                                    [r, g, b, a],
                                );
                            }
                        }
                    }
                }
            }
            HitEffectKind::Damage => {
                // `k.gc(Rn)`: 5x1 behind-field `fxDamage.dds` radial lightning bolts + 3600x3200 pink `fxBall` (15f).
                if frames >= behind_damage::FRAMES {
                    continue;
                }
                let t = (frames / behind_damage::FRAMES).clamp(0.0, 1.0);
                let a = (1.0 - t.powi(2)).max(0.0);
                framebuffer.draw_quad_textured(
                    [
                        Vertex::new([-behind_damage::GLOW_HALF_WIDTH, behind_damage::GLOW_HALF_HEIGHT, -behind_damage::DEPTH], [0.0, 0.0]),
                        Vertex::new([behind_damage::GLOW_HALF_WIDTH, behind_damage::GLOW_HALF_HEIGHT, -behind_damage::DEPTH], [1.0, 0.0]),
                        Vertex::new([behind_damage::GLOW_HALF_WIDTH, -behind_damage::GLOW_HALF_HEIGHT, -behind_damage::DEPTH], [1.0, 1.0]),
                        Vertex::new([-behind_damage::GLOW_HALF_WIDTH, -behind_damage::GLOW_HALF_HEIGHT, -behind_damage::DEPTH], [0.0, 1.0]),
                    ],
                    &assets.effect_ball,
                    clamp,
                    BlendMode::Additive,
                    [behind_damage::GLOW_RED, behind_damage::GLOW_GREEN, behind_damage::GLOW_BLUE, a * behind_damage::GLOW_ALPHA],
                );
                let f_index = frames as u32;
                for b_i in 0..behind_damage::BOLT_COUNT {
                    let cell = ((f_index + b_i * behind_damage::BOLT_CELL_STEP) % behind_damage::SHEET_CELLS) as f32;
                    let u0 = cell / behind_damage::SHEET_CELLS_F32 + behind_damage::CELL_INSET;
                    let u1 = (cell + 1.0) / behind_damage::SHEET_CELLS_F32 - behind_damage::CELL_INSET;
                    let angle = hash01(seed ^ f_index.wrapping_mul(hash_multiplier::WANG) ^ b_i) * PI * 2.0;
                    let (sa, ca) = angle.sin_cos();
                    let r_out = behind_damage::BOLT_RADIUS;
                    let x1 = ca * r_out;
                    let y1 = behind_damage::CENTER_Y + sa * r_out * behind_damage::VERTICAL_SQUASH;
                    let px = -sa * behind_damage::BOLT_HALF_WIDTH;
                    let py = ca * behind_damage::BOLT_HALF_WIDTH;
                    let z0 = slant_j(behind_damage::CENTER_Y_F64) as f32 - behind_damage::DEPTH;
                    let z1 = slant_j(f64::from(y1)) as f32 - behind_damage::DEPTH;
                    framebuffer.draw_quad_textured(
                        [
                            Vertex::new([x1 - px, y1 - py, z1], [u0, 0.0]),
                            Vertex::new([x1 + px, y1 + py, z1], [u1, 0.0]),
                            Vertex::new([px, behind_damage::CENTER_Y + py, z0], [u1, 1.0]),
                            Vertex::new([-px, behind_damage::CENTER_Y - py, z0], [u0, 1.0]),
                        ],
                        &assets.effect_damage,
                        clamp,
                        BlendMode::Additive,
                        [behind_damage::BOLT_RED, behind_damage::BOLT_GREEN, behind_damage::BOLT_BLUE, a],
                    );
                }
            }
            _ => {}
        }
    }
}

/// Shared numbers of the TAP hit effect, in world units.
mod tap {
    pub const FRAMES: f32 = 30.0;
    /// Half the width of `fxTapBg`; the parts of the burst scale it.
    pub const BASE_HALF_WIDTH: f32 = 176.0;
    /// Half the height of `fxTapBg`; the parts of the burst scale it.
    pub const BASE_HALF_DEPTH: f32 = 80.0;
}

/// `fxTapBg` glow on the floor.
mod tap_background {
    pub const FRAMES: f32 = 30.0;
    pub const FADE_IN_FRAMES: f32 = 4.0;
    pub const FADE_OUT_FRAMES: f32 = 26.0;
    pub const WIDTH_SCALE: f32 = 1.25;
    pub const DEPTH_SCALE: f32 = 0.875;
    pub const Y: f32 = 1.0;
}

/// `fxTapWave` ring on the floor in the judgment color.
mod tap_wave {
    pub const FRAMES: f32 = 26.0;
    pub const SCALE_START: f32 = 0.5;
    pub const SCALE_GROWTH: f32 = 0.6;
    /// Share of its life before it fades.
    pub const HOLD_SHARE: f32 = 0.4;
    /// Share of its life that it fades.
    pub const FADE_SHARE: f32 = 0.6;
    pub const WIDTH_SCALE: f32 = 0.55;
    pub const DEPTH_SCALE: f32 = 0.80;
    pub const Y: f32 = 4.0;
}

/// Rotating `fxTapRing` on the floor.
mod tap_ring {
    pub const FRAMES: f32 = 26.0;
    pub const HALF_SIZE: f32 = 95.0;
    pub const SCALE_START: f32 = 0.45;
    pub const SCALE_GROWTH: f32 = 0.75;
    pub const ALPHA: f32 = 0.85;
    pub const TURN_DEGREES: f32 = 120.0_f32;
    pub const DEPTH_SQUASH: f32 = 0.6;
    pub const Y: f32 = 3.0;
}

/// `fxTapCore` burst in the center.
mod tap_core {
    /// Share of its life before it fades.
    pub const HOLD_SHARE: f32 = 0.4;
    /// Share of its life that it fades.
    pub const FADE_SHARE: f32 = 0.6;
    pub const WIDTH_SCALE: f32 = 0.875;
    pub const DEPTH_SCALE: f32 = 1.25;
    pub const Y: f32 = 2.0;
}

/// Upright `fxTapGlowing` flash, 260x280 world units.
mod tap_glow {
    pub const FRAMES: f32 = 12.0;
    pub const GROW_FRAMES: f32 = 4.0;
    pub const HALF_WIDTH: f32 = 130.0;
    pub const HEIGHT: f32 = 280.0;
}

/// Rising `fxStar` sparkles.
mod tap_star {
    pub const COUNT: u32 = 8_u32;
    /// Turns the star numbers 0 to 7 into directions from -1 to 1.
    pub const DIRECTION_STEP_DIVISOR: f32 = 3.5;
    pub const ALPHA: f32 = 0.9;
    pub const SPREAD_PER_LANE: f32 = 24.0;
    pub const MINIMUM_SPREAD: f32 = 52.0;
    pub const SPREAD_START: f32 = 0.35;
    pub const SPREAD_GROWTH: f32 = 0.85;
    /// The stars take turns between this many rises and sizes.
    pub const VARIANTS: u32 = 3;
    pub const RISE: f32 = 65.0;
    /// Extra rise of each variant.
    pub const RISE_STEP: f32 = 34.0;
    pub const SMALL_HALF_SIZE: f32 = 10.0;
    pub const MEDIUM_HALF_SIZE: f32 = 15.0;
    pub const LARGE_HALF_SIZE: f32 = 22.0;
    pub const SHRINK: f32 = 0.4;
}

pub(crate) fn paint_tap_hit_effect(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    f: &HitFlash,
    cx: f32,
    frames: f32,
    include_stars: bool,
) {
    if frames >= tap::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [jr, jg, jb] = judge_tint(f.judgment);
    let t = (frames / tap::FRAMES).clamp(0.0, 1.0);
    let ease_out = 1.0 - (1.0 - t).powi(3);

    // `fxTapBg` (352x160 on XZ).
    let background_a = if frames < tap_background::FADE_IN_FRAMES { frames / tap_background::FADE_IN_FRAMES } else { (1.0 - (frames - tap_background::FADE_IN_FRAMES) / tap_background::FADE_OUT_FRAMES).max(0.0) };
    let background_half_x = tap::BASE_HALF_WIDTH * tap_background::WIDTH_SCALE * ease_out;
    let background_half_z = tap::BASE_HALF_DEPTH * tap_background::DEPTH_SCALE * ease_out;
    framebuffer.draw_quad_textured(
        [
            Vertex::new([cx - background_half_x, tap_background::Y, -background_half_z], [0.0, 0.0]),
            Vertex::new([cx + background_half_x, tap_background::Y, -background_half_z], [1.0, 0.0]),
            Vertex::new([cx + background_half_x, tap_background::Y, background_half_z], [1.0, 1.0]),
            Vertex::new([cx - background_half_x, tap_background::Y, background_half_z], [0.0, 1.0]),
        ],
        &assets.effect_tap_background,
        clamp,
        BlendMode::Additive,
        [1.0, 1.0, 1.0, background_a],
    );

    // `fxTapWave` (judge-tinted expanding ring on XZ).
    if frames < tap_wave::FRAMES {
        let wt = (frames / tap_wave::FRAMES).clamp(0.0, 1.0);
        let s = tap_wave::SCALE_GROWTH * (1.0 - (1.0 - wt).powi(2)) + tap_wave::SCALE_START;
        let wa = if wt < tap_wave::HOLD_SHARE { 1.0 } else { (1.0 - ((wt - tap_wave::HOLD_SHARE) / tap_wave::FADE_SHARE).powi(2)).max(0.0) };
        let half_width = tap::BASE_HALF_WIDTH * tap_wave::WIDTH_SCALE * s;
        let hz = tap::BASE_HALF_DEPTH * tap_wave::DEPTH_SCALE * s;
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - half_width, tap_wave::Y, -hz], [0.0, 0.0]),
                Vertex::new([cx + half_width, tap_wave::Y, -hz], [1.0, 0.0]),
                Vertex::new([cx + half_width, tap_wave::Y, hz], [1.0, 1.0]),
                Vertex::new([cx - half_width, tap_wave::Y, hz], [0.0, 1.0]),
            ],
            &assets.effect_tap_wave,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, wa],
        );
    }

    // `fxTapRing` (26f rotating inner ring `rotate(120° * t)` on XZ).
    if frames < tap_ring::FRAMES {
        let rt = (frames / tap_ring::FRAMES).clamp(0.0, 1.0);
        let radius = tap_ring::HALF_SIZE * (tap_ring::SCALE_START + tap_ring::SCALE_GROWTH * (1.0 - (1.0 - rt).powi(2)));
        let ra = (1.0 - rt.powi(2)).max(0.0) * tap_ring::ALPHA;
        let angle = rt * (tap_ring::TURN_DEGREES.to_radians());
        let (sa, ca) = angle.sin_cos();
        let rotation = |delta_x: f32, delta_z: f32| -> [f32; 3] { [cx + delta_x * ca - delta_z * sa, tap_ring::Y, (delta_x * sa + delta_z * ca) * tap_ring::DEPTH_SQUASH] };
        framebuffer.draw_quad_textured(
            [
                Vertex::new(rotation(-radius, -radius), [0.0, 0.0]),
                Vertex::new(rotation(radius, -radius), [1.0, 0.0]),
                Vertex::new(rotation(radius, radius), [1.0, 1.0]),
                Vertex::new(rotation(-radius, radius), [0.0, 1.0]),
            ],
            &assets.effect_tap_ring,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, ra],
        );
    }

    // `fxTapCore` (bright center burst).
    let core_a = if t < tap_core::HOLD_SHARE { 1.0 } else { (1.0 - ((t - tap_core::HOLD_SHARE) / tap_core::FADE_SHARE).powi(2)).max(0.0) };
    let core_half_x = tap::BASE_HALF_WIDTH * tap_core::WIDTH_SCALE;
    let core_half_z = tap::BASE_HALF_DEPTH * tap_core::DEPTH_SCALE;
    framebuffer.draw_quad_textured(
        [
            Vertex::new([cx - core_half_x, tap_core::Y, -core_half_z], [0.0, 0.0]),
            Vertex::new([cx + core_half_x, tap_core::Y, -core_half_z], [1.0, 0.0]),
            Vertex::new([cx + core_half_x, tap_core::Y, core_half_z], [1.0, 1.0]),
            Vertex::new([cx - core_half_x, tap_core::Y, core_half_z], [0.0, 1.0]),
        ],
        &assets.effect_tap_core,
        clamp,
        BlendMode::Additive,
        [1.0, 1.0, 1.0, core_a],
    );

    // `fxTapGlowing` (vertical tilted 260x280 flash for first 12 frames; uncompressed DDS -> V-flipped).
    if frames < tap_glow::FRAMES {
        let gt = (frames / tap_glow::FRAMES).clamp(0.0, 1.0);
        let gs = 1.0 - (1.0 - (frames / tap_glow::GROW_FRAMES).min(1.0)).powi(3);
        let ga = (1.0 - gt.powi(3)).max(0.0);
        let half_width = tap_glow::HALF_WIDTH * gs;
        let h_y = tap_glow::HEIGHT * gs;
        let z_top = -STEEP_SLANT_DEPTH / AIR_BASE_Y as f32 * h_y;
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - half_width, h_y, z_top], [0.0, 1.0]),
                Vertex::new([cx + half_width, h_y, z_top], [1.0, 1.0]),
                Vertex::new([cx + half_width, 0.0, 0.0], [1.0, 0.0]),
                Vertex::new([cx - half_width, 0.0, 0.0], [0.0, 0.0]),
            ],
            &assets.effect_tap_glowing,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, ga],
        );
    }

    // Rising `fxStar` sparkles (30f, skipped for ExTAP `k.vc(2)`).
    if include_stars {
        let progress = (frames / tap::FRAMES).clamp(0.0, 1.0);
        let sa = (1.0 - progress).powi(2) * tap_star::ALPHA;
        let spread = (f.width as f32 * tap_star::SPREAD_PER_LANE).max(tap_star::MINIMUM_SPREAD);
        for i in 0..tap_star::COUNT {
            let direction = (i as f32 / tap_star::DIRECTION_STEP_DIVISOR) - 1.0;
            let sx = cx + direction * spread * (tap_star::SPREAD_START + tap_star::SPREAD_GROWTH * progress);
            let sy = (tap_star::RISE + (i % tap_star::VARIANTS) as f32 * tap_star::RISE_STEP) * (1.0 - (1.0 - progress).powi(2));
            let slant_z = slant_j(f64::from(sy)) as f32;
            let r = match i % tap_star::VARIANTS {
                0 => tap_star::SMALL_HALF_SIZE,
                1 => tap_star::MEDIUM_HALF_SIZE,
                _ => tap_star::LARGE_HALF_SIZE,
            } * (1.0 - tap_star::SHRINK * progress);
            framebuffer.draw_quad_textured(
                [
                    Vertex::new([sx - r, sy + r, slant_z], [0.0, 0.0]),
                    Vertex::new([sx + r, sy + r, slant_z], [1.0, 0.0]),
                    Vertex::new([sx + r, sy - r, slant_z], [1.0, 1.0]),
                    Vertex::new([sx - r, sy - r, slant_z], [0.0, 1.0]),
                ],
                &assets.effect_star,
                clamp,
                BlendMode::Additive,
                [jr, jg, jb, sa],
            );
        }
    }
}

/// Pink burst and central pillar of the ExTAP hit effect, in world units.
mod ex_tap {
    pub const FRAMES: f32 = 30.0;
    /// Life of the ball and of the pillar.
    pub const BURST_FRAMES: f32 = 15.0;
    pub const BALL_FADE_IN_FRAMES: f32 = 3.0;
    pub const BALL_FADE_OUT_FRAMES: f32 = 12.0;
    pub const BALL_HALF_WIDTH: f32 = 256.0;
    pub const BALL_HALF_DEPTH: f32 = 192.0;
    pub const BALL_Y: f32 = 3.0;
    pub const BALL_RED: f32 = 0.717_65;
    pub const BALL_GREEN: f32 = 0.105_88;
    pub const BALL_BLUE: f32 = 0.560_78;
    /// Width at the start.
    pub const PILLAR_WIDTH: f32 = 60.0;
    pub const PILLAR_WIDTH_GROWTH: f32 = 80.0;
    pub const PILLAR_HEIGHT: f32 = 700.0_f32;
    /// Right edge of the pillar in `fxExTapFront`.
    pub const PILLAR_RIGHT_U: f32 = 0.5;
}

/// Thin rising lines of the ExTAP hit effect, in world units.
mod ex_tap_line {
    pub const COUNT: u32 = 45_u32;
    /// Latest start of a line as a share of the effect.
    pub const MAXIMUM_DELAY: f32 = 0.5;
    /// A line runs this much faster than the effect.
    pub const PLAYBACK_RATE: f32 = 2.0;
    pub const X_SPREAD: f32 = 140.0;
    pub const X_HALF_SPREAD: f32 = 70.0;
    pub const START_Y_SPREAD: f32 = 60.0;
    pub const RISE: f32 = 800.0;
    pub const LENGTH: f32 = 350.0;
    pub const HALF_WIDTH: f32 = 3.5;
    /// Left edge of the line in `fxExTapFront`.
    pub const LEFT_U: f32 = 0.9375;
}

/// Floating hollow circles of the ExTAP hit effect, in world units.
mod ex_tap_circle {
    pub const COUNT: u32 = 8_u32;
    pub const ALPHA: f32 = 0.1875;
    pub const X_SPREAD: f32 = 80.0;
    pub const X_HALF_SPREAD: f32 = 40.0;
    pub const LOWEST_Y: f32 = 30.0;
    pub const HEIGHT_SPREAD: f32 = 480.0;
    pub const RISE: f32 = 20.0;
    /// Distance in front of the slanted plane.
    pub const Z_OFFSET: f32 = 8.0;
    pub const HALF_SIZE: f32 = 16.0;
    /// Left edge of the circle in `fxExTapFront`.
    pub const LEFT_U: f32 = 0.625;
    /// Right edge of the circle in `fxExTapFront`.
    pub const RIGHT_U: f32 = 0.75;
    /// Top edge of the circle in `fxExTapFront`.
    pub const TOP_V: f32 = 0.875;
}

pub(crate) fn paint_extap_hit_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32) {
    if frames >= ex_tap::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let seed = ((f.lane_center * LANE_SEED_SCALE) as u32).wrapping_mul(hash_multiplier::GOLDEN_RATIO) ^ (f.width as u32);

    // 1. Pink `fxBall` burst (`g < 15`, fixed 512x384, `[0.71765, 0.10588, 0.56078]`).
    // 2. `fxExTapFront` Central Pillar (`g < 15`, `w = lerp(60, 140, g/15)`, `h = 700`, `z_top = O(700) = -300.4`).
    if frames < ex_tap::BURST_FRAMES {
        let t = (frames / ex_tap::BURST_FRAMES).clamp(0.0, 1.0);
        let ba = if frames < ex_tap::BALL_FADE_IN_FRAMES { frames / ex_tap::BALL_FADE_IN_FRAMES } else { (1.0 - (frames - ex_tap::BALL_FADE_IN_FRAMES) / ex_tap::BALL_FADE_OUT_FRAMES).max(0.0) };
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - ex_tap::BALL_HALF_WIDTH, ex_tap::BALL_Y, -ex_tap::BALL_HALF_DEPTH], [0.0, 0.0]),
                Vertex::new([cx + ex_tap::BALL_HALF_WIDTH, ex_tap::BALL_Y, -ex_tap::BALL_HALF_DEPTH], [1.0, 0.0]),
                Vertex::new([cx + ex_tap::BALL_HALF_WIDTH, ex_tap::BALL_Y, ex_tap::BALL_HALF_DEPTH], [1.0, 1.0]),
                Vertex::new([cx - ex_tap::BALL_HALF_WIDTH, ex_tap::BALL_Y, ex_tap::BALL_HALF_DEPTH], [0.0, 1.0]),
            ],
            &assets.effect_ball,
            clamp,
            BlendMode::Additive,
            [ex_tap::BALL_RED, ex_tap::BALL_GREEN, ex_tap::BALL_BLUE, ba],
        );

        let p_half_width = f32::midpoint(ex_tap::PILLAR_WIDTH, ex_tap::PILLAR_WIDTH_GROWTH * t);
        let p_height = ex_tap::PILLAR_HEIGHT;
        let z_top = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * p_height;
        let pa = (1.0 - ((1.0 - t) * PI * 0.5).cos()).clamp(0.0, 1.0);
        framebuffer.draw_quad_textured(
            [
                Vertex::new([cx - p_half_width, p_height, z_top], [0.0, 0.0]),
                Vertex::new([cx + p_half_width, p_height, z_top], [ex_tap::PILLAR_RIGHT_U, 0.0]),
                Vertex::new([cx + p_half_width, 0.0, 0.0], [ex_tap::PILLAR_RIGHT_U, 1.0]),
                Vertex::new([cx - p_half_width, 0.0, 0.0], [0.0, 1.0]),
            ],
            &assets.effect_ex_tap_front,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, pa],
        );
    }

    // 3. 45 rising thin lines (`fxExTapFront`, `g < 30`, `u = [0.9375..1.0], v = [0..1]`).
    let progress = (frames / ex_tap::FRAMES).clamp(0.0, 1.0);
    for i in 0..ex_tap_line::COUNT {
        let t0 = hash01(seed ^ i.wrapping_mul(hash_multiplier::WANG)) * ex_tap_line::MAXIMUM_DELAY;
        let local = (progress - t0) * ex_tap_line::PLAYBACK_RATE;
        if !(0.0..=1.0).contains(&local) {
            continue;
        }
        let x = cx + (hash01(seed ^ i.wrapping_mul(hash_multiplier::XXHASH_PRIME_FIVE)) * ex_tap_line::X_SPREAD - ex_tap_line::X_HALF_SPREAD);
        let sy = hash01(seed ^ i.wrapping_mul(hash_multiplier::MURMUR_FIRST)) * ex_tap_line::START_Y_SPREAD;
        let y0 = sy + local * ex_tap_line::RISE;
        let y1 = y0 + ex_tap_line::LENGTH;
        let z0 = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y0;
        let z1 = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y1;
        let a = (1.0 - (local * PI * 0.5).sin()).max(0.0);
        framebuffer.draw_quad_textured(
            [
                Vertex::new([x - ex_tap_line::HALF_WIDTH, y1, z1], [ex_tap_line::LEFT_U, 0.0]),
                Vertex::new([x + ex_tap_line::HALF_WIDTH, y1, z1], [1.0, 0.0]),
                Vertex::new([x + ex_tap_line::HALF_WIDTH, y0, z0], [1.0, 1.0]),
                Vertex::new([x - ex_tap_line::HALF_WIDTH, y0, z0], [ex_tap_line::LEFT_U, 1.0]),
            ],
            &assets.effect_ex_tap_front,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, a],
        );
    }

    // 4. Full Tap burst `G(g, d)` WITHOUT `fxStar`.
    paint_tap_hit_effect(framebuffer, assets, f, cx, frames, false);

    // 5. 8 floating hollow-circle particles (`fxExTapFront`, `g < 30`, `u = [0.625..0.75], v = [0.875..1.0]`).
    let ca = ex_tap_circle::ALPHA * (1.0 - progress.powi(3)).max(0.0);
    for i in 0..ex_tap_circle::COUNT {
        let x = cx + (hash01(seed ^ i.wrapping_mul(hash_multiplier::FX_HASH)) * ex_tap_circle::X_SPREAD - ex_tap_circle::X_HALF_SPREAD);
        let y = ex_tap_circle::LOWEST_Y + hash01(seed ^ i.wrapping_mul(hash_multiplier::PI_FRACTION)) * ex_tap_circle::HEIGHT_SPREAD + ex_tap_circle::RISE * progress;
        let z = slant_j(f64::from(y)) as f32 + ex_tap_circle::Z_OFFSET;
        framebuffer.draw_quad_textured(
            [
                Vertex::new([x - ex_tap_circle::HALF_SIZE, y + ex_tap_circle::HALF_SIZE, z], [ex_tap_circle::LEFT_U, ex_tap_circle::TOP_V]),
                Vertex::new([x + ex_tap_circle::HALF_SIZE, y + ex_tap_circle::HALF_SIZE, z], [ex_tap_circle::RIGHT_U, ex_tap_circle::TOP_V]),
                Vertex::new([x + ex_tap_circle::HALF_SIZE, y - ex_tap_circle::HALF_SIZE, z], [ex_tap_circle::RIGHT_U, 1.0]),
                Vertex::new([x - ex_tap_circle::HALF_SIZE, y - ex_tap_circle::HALF_SIZE, z], [ex_tap_circle::LEFT_U, 1.0]),
            ],
            &assets.effect_ex_tap_front,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, ca],
        );
    }
}

/// UMIGURI's flick-FX slant (`O(y) = -100/233 * y`), steeper than [`slant_j`].
pub(crate) fn slant_o(y: f32) -> f32 {
    (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y
}

/// Draws a UMIGURI-ordered quad (`v0` TL, `v1` TR, `v2` BL, `v3` BR; triangles `0,1,2` / `2,1,3`).
pub(crate) fn draw_umiguri_quad(framebuffer: &mut Framebuffer, texture: &'static GpuTexture, q: [Vertex; 4], tint: [f32; 4]) {
    framebuffer.draw_quad_textured(
        [q[0], q[1], q[3], q[2]],
        texture,
        (WrapMode::Clamp, WrapMode::Clamp),
        BlendMode::Additive,
        tint,
    );
}

/// One `fxStar` particle of UMIGURI's flick burst.
#[derive(Clone, Copy)]
pub(crate) struct FlickStar {
    begin: f32,
    x: f32,
    y: f32,
    speed: f32,
}

/// Pillars and timing of the FLICK hit effect, in world units and frames.
mod flick {
    pub const FRAMES: f32 = 60.0;
    pub const PILLARS: usize = 4;
    /// Position of the first pillar relative to the note center, against the flick direction.
    pub const FIRST_PILLAR_X: f32 = -60.0;
    pub const PILLAR_SPACING: f32 = 40.0;
    /// Frames each pillar starts after the one before.
    pub const PILLAR_DELAY: f32 = 3.0;
    /// Life of a pillar.
    pub const PILLAR_FRAMES: f32 = 30.0;
    pub const PILLAR_HEIGHT: f32 = 160.0;
    /// Height a pillar loses over its life.
    pub const PILLAR_SHRINK: f32 = 40.0;
    pub const PILLAR_HALF_WIDTH: f32 = 40.0;
    pub const PILLAR_TOP_V: f32 = 0.757_812_5;
}

/// Falling `fxStar` particles of the FLICK hit effect, in world units and frames.
mod flick_star {
    pub const COUNT: usize = 60;
    /// One group for each pillar.
    pub const GROUPS: i32 = 4;
    pub const LAST_GROUP: i32 = 3;
    pub const PER_GROUP: i32 = 12;
    /// Start difference between two groups, before the doubling.
    pub const GROUP_START_STEP: i32 = 3;
    /// Start of the last group, before the doubling.
    pub const GROUP_START: i32 = 9;
    pub const START_SPREAD: f32 = 12.0;
    pub const X_SPREAD: f32 = 80.0;
    pub const X_HALF_SPREAD: f32 = 40.0;
    pub const Y_SPREAD: f32 = 12.0;
    pub const SPEED_SPREAD: f32 = 0.5;
    pub const MINIMUM_SPEED: f32 = 0.5;
    /// Stars of the additional, faster group at the first pillar.
    pub const EXTRA_COUNT: i32 = 12;
    pub const EXTRA_START: f32 = 18.0;
    pub const EXTRA_X_SPREAD: f32 = 40.0;
    pub const EXTRA_X_HALF_SPREAD: f32 = 20.0;
    pub const EXTRA_MINIMUM_SPEED: f32 = 1.0;
    /// Added to the seed before each random number.
    pub const RANDOM_STEP: u32 = 0x6d2b_79f5;
    /// Life of a star.
    pub const FRAMES: f32 = 30.0;
    pub const FALL: f32 = -80.0;
    pub const START_Y: f32 = 30.0;
    pub const HALF_SIZE: f32 = 10.0;
    pub const RED: f32 = 0.25;
    pub const GREEN: f32 = 0.75;
    pub const BLUE: f32 = 1.0;
    pub const ALPHA: f32 = 0.75;
}

/// Front sweep and horizontal streaks of the FLICK hit effect, in world units and frames. The texture coordinates are rows of `fxFlick`.
mod flick_streak {
    pub const FRAMES: f32 = 30.0;
    pub const FADE_FRAMES: f32 = 25.0;
    /// How far a streak reaches past both of its ends.
    pub const MARGIN: f32 = 90.0;
    /// Extra margin at the start, as a share of the distance covered.
    pub const TAIL_GROWTH: f32 = 0.125;
    pub const TOP_V: f32 = 0.507_812_5;
    pub const BOTTOM_V: f32 = 0.75;
    pub const SWEEP_HEIGHT: f32 = 50.0_f32;
    /// Height scale of the second pass, below the judge line.
    pub const SWEEP_MIRROR: f32 = -0.5;
    pub const SWEEP_FRAMES: f32 = 15.0;
    pub const SWEEP_START_OFFSET: f32 = 10.0;
    pub const SWEEP_END_OFFSET: f32 = 40.0;
    /// Sideways shift of the top edge.
    pub const SWEEP_LEAN: f32 = 30.0;
    pub const SWEEP_TOP_V: f32 = 0.257_812_5;
    /// Half height of the first white streak.
    pub const INNER_HEIGHT: f32 = 40.0;
    pub const INNER_HEIGHT_STEP: f32 = 40.0;
    pub const INNER_ALPHA: f32 = 0.5;
    /// Half height of the blue streak.
    pub const OUTER_HEIGHT: f32 = 110.0;
    pub const OUTER_ALPHA: f32 = 0.75;
    /// Share of its life before it fades.
    pub const OUTER_HOLD_SHARE: f32 = 0.75;
    /// Share of its life that it fades.
    pub const OUTER_FADE_SHARE: f32 = 0.25;
}

/// `fxTapWave` rings on the floor at each pillar, in world units and frames.
mod flick_ring {
    pub const PER_PILLAR: i32 = 4;
    /// Frames between two rings of a pillar.
    pub const DELAY: f32 = 4.0;
    /// Life of a ring.
    pub const FRAMES: f32 = 30.0;
    pub const SCALE: f32 = 1.5;
    pub const HALF_SIZE: f32 = 45.0;
    pub const ALPHA_GAIN: f32 = 2.0;
    pub const Y: f32 = 1.0;
}

/// Life of the `fxTapGlowing` fan of the FLICK hit effect.
const FLICK_FAN_FRAMES: f32 = 15.0;

/// Exact port of UMIGURI's FLICK hit effect (effect kinds 3 = left, 4 = right; 60 frames).
///
/// UVs are converted with `v = 1 - v_js` because `dds.rs` keeps rows in file order.
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::similar_names,
    reason = "transcribes UMIGURI's 5-batch FLICK hit effect verbatim, keeping its variable names"
)]
pub(crate) fn paint_flick_hit_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32, left: bool) {
    let g = frames;
    if !(0.0..flick::FRAMES).contains(&g) {
        return;
    }
    let d = cx;
    let direction = if left { -1.0_f32 } else { 1.0_f32 };
    let u: [f32; flick::PILLARS] = std::array::from_fn(|i| d + direction * (flick::FIRST_PILLAR_X + flick::PILLAR_SPACING * i as f32));
    let white = |a: f32| [1.0, 1.0, 1.0, a];
    let flick = &assets.effect_flick;

    // Seeded particle table (UMIGURI rolls `Math.random()` once when the effect spawns).
    let mut seed = ((f.lane_center * LANE_SEED_SCALE) as u32).wrapping_mul(hash_multiplier::GOLDEN_RATIO)
        ^ (f.width as u32).wrapping_mul(hash_multiplier::MURMUR_FIRST);
    let mut random = || {
        seed = seed.wrapping_add(flick_star::RANDOM_STEP);
        hash01(seed)
    };
    let mut stars = [FlickStar { begin: 0.0, x: 0.0, y: 0.0, speed: 0.0 }; flick_star::COUNT];
    let mut si = 0usize;
    for i in 0..flick_star::GROUPS {
        let n = (2 * (flick_star::GROUP_START_STEP * (flick_star::LAST_GROUP - i) + flick_star::GROUP_START)) as f32;
        for _ in 0..flick_star::PER_GROUP {
            let begin = n + (flick_star::START_SPREAD * random()).floor();
            let x = u[i as usize] + random() * flick_star::X_SPREAD - flick_star::X_HALF_SPREAD;
            let y = flick_star::Y_SPREAD * random();
            let speed = flick_star::SPEED_SPREAD * random() + flick_star::MINIMUM_SPEED;
            stars[si] = FlickStar { begin, x, y, speed };
            si += 1;
        }
    }
    for _ in 0..flick_star::EXTRA_COUNT {
        let begin = flick_star::EXTRA_START + (flick_star::START_SPREAD * random()).floor();
        let x = u[0] + random() * flick_star::EXTRA_X_SPREAD - flick_star::EXTRA_X_HALF_SPREAD;
        let y = flick_star::Y_SPREAD * random();
        let speed = flick_star::SPEED_SPREAD * random() + flick_star::EXTRA_MINIMUM_SPEED;
        stars[si] = FlickStar { begin, x, y, speed };
        si += 1;
    }

    // Batch 1: `fxFlick` pillars (`v_js 0..0.2421875`), front sweep and horizontal streaks.
    let mut e = 0.0_f32;
    for (t, &x) in u.iter().enumerate() {
        let n = flick::PILLAR_DELAY * t as f32;
        if g < n || g >= n + flick::PILLAR_FRAMES {
            continue;
        }
        e = (g - n) / flick::PILLAR_FRAMES;
        let i = flick::PILLAR_HEIGHT - flick::PILLAR_SHRINK * e.powi(5);
        let a = slant_o(i);
        draw_umiguri_quad(
            framebuffer,
            flick,
            [
                Vertex::new([x - flick::PILLAR_HALF_WIDTH, i, a], [1.0, flick::PILLAR_TOP_V]),
                Vertex::new([x + flick::PILLAR_HALF_WIDTH, i, a], [0.0, flick::PILLAR_TOP_V]),
                Vertex::new([x - flick::PILLAR_HALF_WIDTH, 0.0, 0.0], [1.0, 1.0]),
                Vertex::new([x + flick::PILLAR_HALF_WIDTH, 0.0, 0.0], [0.0, 1.0]),
            ],
            white(1.0 - e),
        );
    }
    if g < flick_streak::FRAMES {
        let mut i = flick_streak::SWEEP_HEIGHT;
        let mut a = slant_o(i);
        let l = (1.0 - (g / flick_streak::FADE_FRAMES).powi(5)).max(0.0);
        let mut s = u[0];
        let streak = |framebuffer: &mut Framebuffer, i: f32, a: f32, s: f32, color: [f32; 4]| {
            let o = flick_streak::TAIL_GROWTH * (s - u[0]).abs();
            let (x0, x1) = if left {
                (s - flick_streak::MARGIN, u[0] + flick_streak::MARGIN + o)
            } else {
                (u[0] - flick_streak::MARGIN - o, s + flick_streak::MARGIN)
            };
            draw_umiguri_quad(
                framebuffer,
                flick,
                [
                    Vertex::with_color([x0, i, a], [0.0, flick_streak::TOP_V], color),
                    Vertex::with_color([x1, i, a], [1.0, flick_streak::TOP_V], color),
                    Vertex::with_color([x0, -i, -a], [0.0, flick_streak::BOTTOM_V], color),
                    Vertex::with_color([x1, -i, -a], [1.0, flick_streak::BOTTOM_V], color),
                ],
                [1.0; 4],
            );
        };
        for pass in 0..2 {
            // Front sweep (`v_js 0.7421875..1`); the second pass mirrors it below the judge line
            // using the `i`/`a` left over from the streak loop, as UMIGURI does.
            let (top_y, top_z) = if pass == 0 {
                (i, a)
            } else {
                (flick_streak::SWEEP_MIRROR * i, flick_streak::SWEEP_MIRROR * a)
            };
            let k = (g / flick_streak::SWEEP_FRAMES).min(1.0);
            let (xs, us) = if left {
                let s = (u[0] - flick_streak::SWEEP_START_OFFSET) + ((u[3] - flick_streak::SWEEP_END_OFFSET) - (u[0] - flick_streak::SWEEP_START_OFFSET)) * k;
                ([s + flick_streak::SWEEP_LEAN, u[0] + flick_streak::SWEEP_LEAN, s, u[0]], [0.0, 1.0])
            } else {
                let s = (u[0] + flick_streak::SWEEP_START_OFFSET) + ((u[3] + flick_streak::SWEEP_END_OFFSET) - (u[0] + flick_streak::SWEEP_START_OFFSET)) * k;
                ([u[0] - flick_streak::SWEEP_LEAN, s - flick_streak::SWEEP_LEAN, u[0], s], [1.0, 0.0])
            };
            draw_umiguri_quad(
                framebuffer,
                flick,
                [
                    Vertex::with_color([xs[0], top_y, top_z], [us[0], flick_streak::SWEEP_TOP_V], white(0.0)),
                    Vertex::with_color([xs[1], top_y, top_z], [us[1], flick_streak::SWEEP_TOP_V], white(0.0)),
                    Vertex::with_color([xs[2], 0.0, 0.0], [us[0], 0.0], white(l)),
                    Vertex::with_color([xs[3], 0.0, 0.0], [us[1], 0.0], white(l)),
                ],
                [1.0; 4],
            );
            // Horizontal streaks (`v_js 0.25..0.4921875`) at +-40 and +-80.
            for k in 0..2 {
                i = flick_streak::INNER_HEIGHT + flick_streak::INNER_HEIGHT_STEP * k as f32;
                a = slant_o(i);
                s = u[0] + (u[3] - u[0]) * e.min(1.0);
                streak(framebuffer, i, a, s, white(flick_streak::INNER_ALPHA * l));
            }
        }
        // Blue outer streak at +-110.
        let l2 = if e <= flick_streak::OUTER_HOLD_SHARE {
            flick_streak::OUTER_ALPHA
        } else {
            flick_streak::OUTER_ALPHA * (1.0 - (e - flick_streak::OUTER_HOLD_SHARE) / flick_streak::OUTER_FADE_SHARE)
        };
        streak(framebuffer, flick_streak::OUTER_HEIGHT, slant_o(flick_streak::OUTER_HEIGHT), s, [0.0, 0.0, 1.0, l2]);
    }

    // Batch 2: `fxTapWave` rings, 4 per pillar.
    for (pi, &x) in u.iter().enumerate() {
        let n = flick::PILLAR_DELAY * pi as f32;
        for t in 0..flick_ring::PER_PILLAR {
            let e = ((g - n - flick_ring::DELAY * t as f32) / flick_ring::FRAMES).clamp(0.0, 1.0);
            if e <= 0.0 || e >= 1.0 {
                continue;
            }
            let o = flick_ring::SCALE * (1.0 - (1.0 - e).powi(3));
            let l = (1.0 - e).powi(2);
            let r = flick_ring::HALF_SIZE * o;
            draw_umiguri_quad(
                framebuffer,
                &assets.effect_tap_wave,
                [
                    Vertex::new([x - r, flick_ring::Y, -r], [0.0, 1.0]),
                    Vertex::new([x + r, flick_ring::Y, -r], [1.0, 1.0]),
                    Vertex::new([x - r, flick_ring::Y, r], [0.0, 0.0]),
                    Vertex::new([x + r, flick_ring::Y, r], [1.0, 0.0]),
                ],
                white((flick_ring::ALPHA_GAIN * l).min(1.0)),
            );
        }
    }

    // Batch 3: `fxTapBg` floor glow.
    if g < tap_background::FRAMES {
        let k = 1.0 - (1.0 - g / tap_background::FRAMES).powi(3);
        let hx = tap::BASE_HALF_WIDTH * tap_background::WIDTH_SCALE * k;
        let hz = tap::BASE_HALF_DEPTH * tap_background::DEPTH_SCALE * k;
        let opacity = if g < tap_background::FADE_IN_FRAMES {
            g / tap_background::FADE_IN_FRAMES
        } else {
            (1.0 - (g - tap_background::FADE_IN_FRAMES) / tap_background::FADE_OUT_FRAMES).max(0.0)
        };
        draw_umiguri_quad(
            framebuffer,
            &assets.effect_tap_background,
            [
                Vertex::new([d - hx, tap_background::Y, -hz], [0.0, 1.0]),
                Vertex::new([d + hx, tap_background::Y, -hz], [1.0, 1.0]),
                Vertex::new([d - hx, tap_background::Y, hz], [0.0, 0.0]),
                Vertex::new([d + hx, tap_background::Y, hz], [1.0, 0.0]),
            ],
            white(opacity),
        );
    }

    // Batch 4: `fxTapGlowing` fan.
    if g < FLICK_FAN_FRAMES {
        let opacity = (std::f32::consts::FRAC_PI_2 * (g / FLICK_FAN_FRAMES)).cos();
        let top_z = slant_o(tap_glow::HEIGHT);
        draw_umiguri_quad(
            framebuffer,
            &assets.effect_tap_glowing,
            [
                Vertex::new([d - tap_glow::HALF_WIDTH, tap_glow::HEIGHT, top_z], [0.0, 0.0]),
                Vertex::new([d + tap_glow::HALF_WIDTH, tap_glow::HEIGHT, top_z], [1.0, 0.0]),
                Vertex::new([d - tap_glow::HALF_WIDTH, 0.0, 0.0], [0.0, 1.0]),
                Vertex::new([d + tap_glow::HALF_WIDTH, 0.0, 0.0], [1.0, 1.0]),
            ],
            white(opacity),
        );
    }

    // Batch 5: falling cyan `fxStar` particles.
    for p in &stars {
        if g < p.begin || g >= p.begin + flick_star::FRAMES {
            continue;
        }
        let e = (g - p.begin) / flick_star::FRAMES;
        let y = flick_star::FALL * e * p.speed + flick_star::START_Y - p.y;
        let (y_top, y_bot) = (flick_star::HALF_SIZE + y, y - flick_star::HALF_SIZE);
        let (z_top, z_bot) = (
            slant_j(f64::from(y_top)) as f32,
            slant_j(f64::from(y_bot)) as f32,
        );
        draw_umiguri_quad(
            framebuffer,
            &assets.effect_star,
            [
                Vertex::new([p.x - flick_star::HALF_SIZE, y_top, z_top], [0.0, 0.0]),
                Vertex::new([p.x + flick_star::HALF_SIZE, y_top, z_top], [1.0, 0.0]),
                Vertex::new([p.x - flick_star::HALF_SIZE, y_bot, z_bot], [0.0, 1.0]),
                Vertex::new([p.x + flick_star::HALF_SIZE, y_bot, z_bot], [1.0, 1.0]),
            ],
            [flick_star::RED, flick_star::GREEN, flick_star::BLUE, flick_star::ALPHA * (1.0 - e.powi(3))],
        );
    }
}

/// `fxDamageFront` sprite sheet of a hit DAMAGE note, in world units.
mod damage {
    pub const FRAMES: f32 = 30.0;
    pub const LAST_CELL: usize = 29;
    pub const SHEET_COLUMNS: usize = 15;
    pub const SHEET_COLUMNS_F32: f32 = 15.0;
    /// Texture coordinates cut off the left and right of a cell, so that its neighbors do not show.
    pub const CELL_INSET: f32 = 0.0005;
    /// Cell edges with the same inset; the first row is the lower half of the texture.
    pub const FIRST_ROW_TOP_V: f32 = 0.5005;
    pub const SECOND_ROW_TOP_V: f32 = 0.0005;
    pub const FIRST_ROW_BOTTOM_V: f32 = 0.9995;
    pub const SECOND_ROW_BOTTOM_V: f32 = 0.4995;
    pub const BOTTOM_Y: f32 = -20.0_f32;
    pub const HEIGHT: f32 = 700.0;
    pub const HALF_WIDTH: f32 = 97.5;
}

pub(crate) fn paint_damage_hit_effect(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, _f: &HitFlash, cx: f32, frames: f32) {
    if frames >= damage::FRAMES {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let t = (frames / damage::FRAMES).clamp(0.0, 1.0);
    let a = (1.0 - t.powi(2)).max(0.0);

    // 30-frame 15x2 `fxDamageFront` spritesheet (`195x700` at `y = -20`, bottom-row-first: `r=0 -> [0.5..1.0]`, `r=1 -> [0..0.5]`).
    let index = (frames as usize).min(damage::LAST_CELL);
    let column = (index % damage::SHEET_COLUMNS) as f32;
    let row = (index / damage::SHEET_COLUMNS) as f32;
    let u0 = column / damage::SHEET_COLUMNS_F32 + damage::CELL_INSET;
    let u1 = (column + 1.0) / damage::SHEET_COLUMNS_F32 - damage::CELL_INSET;
    let v0 = if row < 0.5 { damage::FIRST_ROW_TOP_V } else { damage::SECOND_ROW_TOP_V };
    let v1 = if row < 0.5 { damage::FIRST_ROW_BOTTOM_V } else { damage::SECOND_ROW_BOTTOM_V };
    let y0 = damage::BOTTOM_Y;
    let y1 = y0 + damage::HEIGHT;
    let z0 = slant_j(f64::from(y0)) as f32;
    let z1 = slant_j(f64::from(y1)) as f32;
    framebuffer.draw_quad_textured(
        [
            Vertex::new([cx - damage::HALF_WIDTH, y1, z1], [u0, v0]),
            Vertex::new([cx + damage::HALF_WIDTH, y1, z1], [u1, v0]),
            Vertex::new([cx + damage::HALF_WIDTH, y0, z0], [u1, v1]),
            Vertex::new([cx - damage::HALF_WIDTH, y0, z0], [u0, v1]),
        ],
        &assets.effect_damage_front,
        clamp,
        BlendMode::Additive,
        [1.0, 1.0, 1.0, a],
    );
}

pub(crate) fn paint_hit_effects(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    engine: &GameEngine,
) {
    for f in &engine.flashes {
        let frames = (f.age * EFFECT_FRAME_RATE) as f32;
        let cx = lane_center_x(f.lane_center - f.width * 0.5, f.width) as f32;
        match f.kind {
            HitEffectKind::Tap => paint_tap_hit_effect(framebuffer, assets, f, cx, frames, true),
            HitEffectKind::HoldSlideTick => paint_hold_slide_tick_effect(framebuffer, assets, f, cx, frames),
            HitEffectKind::ExTap(_) => paint_extap_hit_effect(framebuffer, assets, f, cx, frames),
            HitEffectKind::FlickLeft => paint_flick_hit_effect(framebuffer, assets, f, cx, frames, true),
            HitEffectKind::FlickRight => paint_flick_hit_effect(framebuffer, assets, f, cx, frames, false),
            HitEffectKind::AirUp => paint_air_arrow_hit_effect(framebuffer, assets, f, cx, frames, false),
            HitEffectKind::AirDown => paint_air_arrow_hit_effect(framebuffer, assets, f, cx, frames, true),
            HitEffectKind::AirAction => paint_air_action_hit_effect(framebuffer, assets, f, cx, frames, false),
            HitEffectKind::AirActionEnd => paint_air_action_hit_effect(framebuffer, assets, f, cx, frames, true),
            // UMIGURI draws nothing when an AIR long ends without an AIR-ACTION.
            HitEffectKind::AirHoldEnd => {}
            HitEffectKind::AirHoldTick | HitEffectKind::AirSlideTick => {
                paint_air_hold_tick_effect(framebuffer, assets, f, cx, frames);
            }
            HitEffectKind::AirCrush => paint_air_crush_hit_effect(framebuffer, assets, f, cx, frames),
            HitEffectKind::Damage => paint_damage_hit_effect(framebuffer, assets, f, cx, frames),
        }
    }
}
