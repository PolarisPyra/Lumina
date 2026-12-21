//! CHUNITHM game-folder skin rendering passes (SurfRide HUD, AcroArts stage/VFX, CHUNITHM notes).
//!
//! Used exclusively when [`crate::SkinMode::ChunithmData`] is active and a valid external
//! CHUNITHM folder is loaded via [`crate::chunithm_fs::ChunithmRuntimePack`]. When inactive or
//! unavailable, [`crate::render`] runs the built-in pure UMIGURI skin untouched.

#![expect(clippy::cast_precision_loss, reason = "viewport and lane indices are small")]

use std::f32::consts::PI;

use gpui::{App, Bounds, ContentMask, Font, FontWeight, Hsla, Pixels, Window, point, px, size};

use crate::acroarts::{
    paint_air_float_scene, paint_notefield_scene, paint_svo_model_at, paint_vfx_instance_on_lane,
    paint_vfx_instance_seeded, paint_vfx_instance_tagged,
};
use crate::camera::{
    FIELD_HALF_WIDTH, air_height_to_y, lane_center_x, lane_left_x, slant_j,
};
use crate::chunithm_fs::{
    ChunithmNoteModels, ChunithmPlayfieldTex, ChunithmRuntimePack, ChunithmVfxPack, LoadedStage,
};
use crate::dds::WrapMode;
use crate::engine::{GameEngine, HitEffectKind, Judgment, PopupEvent, TimingDetail};
use crate::raster::{BlendMode, Framebuffer, GpuTexture, HudTextCache, Vertex};
use crate::render::{ChartMeta, paint_centered_text, paint_left_text, paint_marquee_text};
use crate::settings::{FieldInfo, FieldLineColor, UmiguriSettings};
use crate::surfride::{ChunithmHudState, SurfRideTextSlot, TextSlotAlign};
use margrete_model::Direction;

/// CHUNITHM 1:1 track depth span under `nf_gamecamera.afb * 16.0` (`27.5°` FOV, `Z_judge = 0`).
pub(crate) const CHU_FIELD_Z_SPAN: f64 = 6400.0;
const FIELD_RAIL_HALF_WIDTH: f32 = 576.0;
const CHU_FIELD_Z_NEAR: f32 = 240.0;
const CHU_FIELD_Z_FAR: f32 = -6960.0;
const NOTE_HALF_Z: f32 = 54.0;
/// The tap bomb's spark spray runs along the lane (local -y, see
/// `paint_vfx_instance_on_lane`). The game's lane is deeper than its x scale, so stretch the
/// spray along the lane to reach the combo counter like on the cabinet (IRIS OUT capture).
const TAP_BOMB_LANE_STRETCH: f32 = 4.0;

/// Tap spark spray scale for a note `width` lanes wide: the bomb's 8-unit spawn box spans two
/// lanes at the standard 16x VFX scale, and the cabinet fills the note's width with sparks.
/// World depth of the CHUNITHM judgment text (see [`paint_chunithm_judge_popup`]).
const CHUNITHM_JUDGE_TEXT_Z: f32 = -1500.0;

fn tap_bomb_scale(width: f64) -> [f32; 3] {
    let x = 16.0 * (width as f32 * 0.5).clamp(0.5, 8.0);
    [x, 16.0 * TAP_BOMB_LANE_STRETCH, 16.0]
}

/// Draws the CHUNITHM playfield deck and stage-themed side rails directly from `nf_*.afb`
/// (falling back to the extracted `NoteFieldStyle` geometry if `nf_*.afb` has no 3D scene).
pub(crate) fn paint_chunithm_field_static(
    fb: &mut Framebuffer,
    stage: &LoadedStage,
    settings: &UmiguriSettings,
    anim_time: f32,
    fever: bool,
) {
    if let Some(nf_scene) = &stage.notefield_scene {
        paint_notefield_scene(fb, nf_scene, anim_time, settings.field_color);
        if fever {
            paint_fever_rail_pulse(fb, &stage.notefield, anim_time);
        }
        return;
    }

    let nf = &stage.notefield;
    let z_near = CHU_FIELD_Z_NEAR;
    let z_far = CHU_FIELD_Z_FAR;
    let half = FIELD_HALF_WIDTH as f32;
    let rail = FIELD_RAIL_HALF_WIDTH;

    // 1. Translucent stage-tinted deck (`[-512, 512]`), darkened further by `field_color` setting.
    let dark_extra = settings.field_darkness();
    let deck_alpha = (nf.deck_color[3] + dark_extra * (1.0 - nf.deck_color[3])).clamp(0.42, 0.96);
    let deck_dim = 1.0 - dark_extra * 0.65;
    let deck_col = [
        (nf.deck_color[0] * deck_dim).clamp(0.0, 1.0),
        (nf.deck_color[1] * deck_dim).clamp(0.0, 1.0),
        (nf.deck_color[2] * deck_dim).clamp(0.0, 1.0),
        deck_alpha,
    ];
    let deck_quad = [
        Vertex::with_color([-half, 0.0, z_far], [0.0, 1.0], deck_col),
        Vertex::with_color([half, 0.0, z_far], [1.0, 1.0], deck_col),
        Vertex::with_color([half, 0.0, z_near], [1.0, 0.0], deck_col),
        Vertex::with_color([-half, 0.0, z_near], [0.0, 0.0], deck_col),
    ];
    fb.draw_quad_solid(deck_quad, BlendMode::Alpha);

    // 2. Stage-themed side rails (`[-576, -512]` and `[512, 576]`).
    let rc = [nf.rail_color[0], nf.rail_color[1], nf.rail_color[2], 1.0];
    if let Some(rail_tex) = &nf.rail_texture {
        let clamp = (WrapMode::Clamp, WrapMode::Repeat);
        for (x0, x1, u0, u1) in [(-rail, -half, 0.0_f32, 1.0_f32), (half, rail, 1.0_f32, 0.0_f32)] {
            let q = [
                Vertex::new([x0, 0.0, z_far], [u0, 6.0]),
                Vertex::new([x1, 0.0, z_far], [u1, 6.0]),
                Vertex::new([x1, 0.0, z_near], [u1, 0.0]),
                Vertex::new([x0, 0.0, z_near], [u0, 0.0]),
            ];
            fb.draw_quad_textured_bilinear(q, rail_tex, clamp, BlendMode::Alpha, rc);
        }
    } else {
        let outer = [rc[0] * 0.55, rc[1] * 0.55, rc[2] * 0.55, 1.0];
        let mid_hi = [(rc[0] * 1.35 + 0.12).min(1.0), (rc[1] * 1.35 + 0.12).min(1.0), (rc[2] * 1.35 + 0.12).min(1.0), 1.0];
        let inner = [rc[0] * 0.72, rc[1] * 0.72, rc[2] * 0.72, 1.0];
        let mid_l = -half - (rail - half) * 0.42;
        let mid_r = half + (rail - half) * 0.42;

        for (xa, xb, ca, cb) in [
            (-rail, mid_l, outer, mid_hi),
            (mid_l, -half, mid_hi, inner),
            (half, mid_r, inner, mid_hi),
            (mid_r, rail, mid_hi, outer),
        ] {
            let q = [
                Vertex::with_color([xa, 0.0, z_far], [0.0, 1.0], ca),
                Vertex::with_color([xb, 0.0, z_far], [1.0, 1.0], cb),
                Vertex::with_color([xb, 0.0, z_near], [1.0, 0.0], cb),
                Vertex::with_color([xa, 0.0, z_near], [0.0, 0.0], ca),
            ];
            fb.draw_quad_solid(q, BlendMode::Alpha);
        }
    }
    if fever {
        paint_fever_rail_pulse(fb, nf, anim_time);
    }
}

fn paint_fever_rail_pulse(fb: &mut Framebuffer, nf: &crate::acroarts::NoteFieldStyle, anim_time: f32) {
    let pulse = 0.5 + 0.5 * (anim_time * std::f32::consts::TAU * 2.0).sin();
    let alpha = 0.08 + 0.14 * pulse;
    let glow = [
        (nf.rail_color[0] * 1.2 + 0.25).min(1.0),
        (nf.rail_color[1] * 1.2 + 0.25).min(1.0),
        (nf.rail_color[2] * 1.2 + 0.25).min(1.0),
        alpha,
    ];
    let half = FIELD_HALF_WIDTH as f32;
    let rail = FIELD_RAIL_HALF_WIDTH;
    for (x0, x1) in [(-rail, -half), (half, rail)] {
        let q = [
            Vertex::with_color([x0, 0.25, CHU_FIELD_Z_FAR], [0.0, 1.0], [glow[0], glow[1], glow[2], alpha * 0.3]),
            Vertex::with_color([x1, 0.25, CHU_FIELD_Z_FAR], [1.0, 1.0], [glow[0], glow[1], glow[2], alpha * 0.3]),
            Vertex::with_color([x1, 0.25, CHU_FIELD_Z_NEAR], [1.0, 0.0], glow),
            Vertex::with_color([x0, 0.25, CHU_FIELD_Z_NEAR], [0.0, 0.0], glow),
        ];
        fb.draw_quad_solid(q, BlendMode::Additive);
    }
}

/// Resolves the active CHUNITHM field/barline color key (`purple`, `white`, `yellow`, etc.).
fn resolve_line_color_key<'a>(stage_line_color: &'a str, settings: &UmiguriSettings) -> &'a str {
    let raw = match settings.field_line_color {
        FieldLineColor::Auto => stage_line_color,
        FieldLineColor::Purple => "purple",
        FieldLineColor::Blue => "blue",
        FieldLineColor::White => "white",
        FieldLineColor::Green => "green",
        FieldLineColor::Lime => "olive",
        FieldLineColor::Orange => "orange",
        FieldLineColor::Red => "red",
        FieldLineColor::Skyblue => "skyblue",
        FieldLineColor::Yellow => "yellow",
    };
    if raw.eq_ignore_ascii_case("lime") || raw.eq_ignore_ascii_case("olive") {
        "olive"
    } else if raw.eq_ignore_ascii_case("cyan") || raw.eq_ignore_ascii_case("aqua") || raw.eq_ignore_ascii_case("skyblue") {
        "skyblue"
    } else if raw.eq_ignore_ascii_case("violet") || raw.eq_ignore_ascii_case("purple") {
        "purple"
    } else if raw.eq_ignore_ascii_case("gold") || raw.eq_ignore_ascii_case("yellow") {
        "yellow"
    } else if raw.eq_ignore_ascii_case("blue") {
        "blue"
    } else if raw.eq_ignore_ascii_case("green") {
        "green"
    } else if raw.eq_ignore_ascii_case("orange") {
        "orange"
    } else if raw.eq_ignore_ascii_case("red") {
        "red"
    } else if raw.eq_ignore_ascii_case("navy") {
        "navy"
    } else {
        "white"
    }
}

/// Draws CHUNITHM stage-colored lane divider lines (`chu_notesfield_line_*_04_v10.svo`),
/// extending from the top HUD bar (`Z = -6960`) past the judge line to the bottom edge (`Z = +240`).
pub(crate) fn paint_chunithm_field_lines(
    fb: &mut Framebuffer,
    stage_line_color: &str,
    playfield: &ChunithmPlayfieldTex,
    settings: &UmiguriSettings,
    wall_pg: f64,
) -> bool {
    let divs = settings.field_lines.divisions();
    if divs <= 1 {
        return true;
    }
    let color_key = resolve_line_color_key(stage_line_color, settings);
    let Some(tex) = playfield.field_line_by_name(color_key) else {
        return false;
    };
    let hw = settings.field_lines.half_width() as f32;
    let step = 16.0 / divs as f64;
    let z_far = if settings.field_wall > 0 {
        CHU_FIELD_Z_FAR.max((-wall_pg * CHU_FIELD_Z_SPAN) as f32)
    } else {
        CHU_FIELD_Z_FAR
    };
    for i in 0..=divs {
        let x = lane_left_x(i as f64 * step) as f32;
        fb.draw_field_line_aa(x, hw, z_far, CHU_FIELD_Z_NEAR, tex);
    }
    true
}

/// Draws one CHUNITHM measure barline using `chu_barline_{color}_v10.svo`.
pub(crate) fn paint_chunithm_bar_line(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    stage_line_color: &str,
    settings: &UmiguriSettings,
    z: f32,
    anim_time: f32,
) -> bool {
    let color_key = resolve_line_color_key(stage_line_color, settings);
    let stem = format!("chu_barline_{color_key}_v10");
    let Some(svo) = models.get(&stem).or_else(|| models.get("chu_barline_white_v10")) else {
        return false;
    };
    paint_svo_model_at(fb, &svo, None, [0.0, 0.3, z], [0.0; 3], [16.0, 16.0, 16.0], [1.0; 4], anim_time);
    true
}

/// Draws CHUNITHM's golden judge line (`chu_goalline_v10.svo`, whose internal `stevia::Node`
/// already scales `X = [-8, +8]` by `4.0` -> `[-32, +32]`, so `16.0` world scale spans `[-512, +512]`).
pub(crate) fn paint_chunithm_judge_line(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    playfield: &ChunithmPlayfieldTex,
    anim_time: f32,
) -> bool {
    if let Some(svo) = models.get("chu_goalline_v10") {
        paint_svo_model_at(fb, &svo, None, [0.0, 0.5, 0.0], [0.0; 3], [16.0, 16.0, 16.0], [1.0; 4], anim_time);
        return true;
    }
    let Some(tex) = &playfield.judge_line else { return false };
    let half = FIELD_HALF_WIDTH as f32;
    let quad = [
        Vertex::new([-half, 0.5, -42.88], [0.0, 0.0]),
        Vertex::new([half, 0.5, -42.88], [1.0, 0.0]),
        Vertex::new([half, 0.5, 42.88], [1.0, 1.0]),
        Vertex::new([-half, 0.5, 42.88], [0.0, 1.0]),
    ];
    fb.draw_quad_textured(quad, tex, (WrapMode::Clamp, WrapMode::Clamp), BlendMode::Alpha, [1.0; 4]);
    true
}

/// Draws CHUNITHM's on-field COMBO word + digit strip (`chu_count_combo.afb`).
/// Always uses the standard white COMBO textures (never red CHAIN during autoplay).
pub(crate) fn paint_chunithm_combo(
    fb: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTex,
    engine: &GameEngine,
    settings: &UmiguriSettings,
) -> bool {
    let Some(digits_tex) = &playfield.combo_digits else { return false };
    let word_tex = playfield.combo_word.as_ref();

    let (value, show_label, tint) = match settings.field_info {
        FieldInfo::Off => return true,
        FieldInfo::Combo => {
            if engine.summary.combo < 5 {
                return true;
            }
            let s = engine.summary;
            let shimmer = 0.5 + 0.5 * ((engine.anim_time as f32) * std::f32::consts::TAU * 1.5).sin();
            let combo_tint = if s.miss == 0 && s.attack == 0 && s.justice == 0 {
                [1.0, 0.94 + 0.06 * shimmer, 0.74 + 0.20 * shimmer, 0.96]
            } else if s.miss == 0 && s.attack == 0 {
                [1.0, 0.92, 0.66, 0.95]
            } else if s.miss == 0 {
                [0.84, 0.96, 1.0, 0.95]
            } else {
                [1.0, 1.0, 1.0, 0.94]
            };
            (s.combo.min(99_999) as u32, true, combo_tint)
        }
        FieldInfo::ScorePlus => {
            return paint_chunithm_score_counter(fb, playfield, engine.display_score_u32(), CounterLabel::Score);
        }
        FieldInfo::ScoreMinus => {
            return paint_chunithm_score_counter(fb, playfield, engine.summary.forecast_score, CounterLabel::Score);
        }
        FieldInfo::BorderS
        | FieldInfo::BorderSPlus
        | FieldInfo::BorderSS
        | FieldInfo::BorderSSPlus
        | FieldInfo::BorderSSS
        | FieldInfo::BorderSSSPlus => {
            // Rows of `chu_count_border.dds`: 0 MY BEST, 1 S, 2 SS, 3 SSS, 4 S+, 5 SS+, 6 SSS+.
            let (target, row) = match settings.field_info {
                FieldInfo::BorderS => (975_000, 1),
                FieldInfo::BorderSPlus => (990_000, 4),
                FieldInfo::BorderSS => (1_000_000, 2),
                FieldInfo::BorderSSPlus => (1_005_000, 5),
                FieldInfo::BorderSSS => (1_007_500, 3),
                _ => (1_009_000, 6),
            };
            let value = engine.summary.forecast_score.abs_diff(target);
            return paint_chunithm_score_counter(fb, playfield, value, CounterLabel::Border(row));
        }
    };

    let s = value.to_string();
    let bytes = s.as_bytes();
    let len = bytes.len();
    let digit_scale = match len {
        1..=4 => 1.0_f32,
        5 => 0.88,
        6 => 0.74,
        _ => 0.64,
    };

    let pop_t = (engine.summary.combo_pop_age as f32).clamp(0.0, 0.2);
    let pop = if pop_t < 0.1 {
        -((PI * 10.0 * pop_t).cos() - 1.0) * 0.5
    } else if pop_t < 0.2 {
        1.0 - (-((PI * (10.0 * pop_t - 1.0)).cos() - 1.0) * 0.5)
    } else {
        0.0
    };

    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Draw "COMBO" banner (`512x64` full quad) centered on the CHUNITHM playfield (`Z ≈ -1528`).
    if show_label
        && let Some(wtex) = word_tex {
            let hw = 285.0_f32;
            let z_near = -1395.0_f32;
            let z_far = z_near - 255.0;
            let q = [
                Vertex::new([-hw, 0.4, z_far], [0.0, 0.0]),
                Vertex::new([hw, 0.4, z_far], [1.0, 0.0]),
                Vertex::new([hw, 0.4, z_near], [1.0, 1.0]),
                Vertex::new([-hw, 0.4, z_near], [0.0, 1.0]),
            ];
            fb.draw_quad_textured(q, wtex, clamp, BlendMode::Alpha, tint);
        }

    // `chu_count_number_combo_v110.dds` is `2048x128`: 10 uniform cells (`u = d * 0.1 .. (d+1) * 0.1`).
    let step_x = 195.0 * digit_scale * (1.0 + 0.08 * pop);
    let hw = 142.0 * digit_scale * (1.0 + 0.10 * pop);
    let hz = 410.0 * digit_scale * (1.0 + 0.15 * pop);
    let z_near = -935.0 - 24.0 * pop;
    let z_far = z_near - hz;
    let half_span = (len.saturating_sub(1) as f32) * 0.5;

    for (idx, &b) in bytes.iter().enumerate() {
        let d = usize::from(b.saturating_sub(b'0')).min(9);
        let cx = (idx as f32 - half_span) * step_x;
        let u0 = d as f32 * 0.1 + 0.004;
        let u1 = (d + 1) as f32 * 0.1 - 0.004;
        let q = [
            Vertex::new([cx - hw, 0.4, z_far], [u0, 0.0]),
            Vertex::new([cx + hw, 0.4, z_far], [u1, 0.0]),
            Vertex::new([cx + hw, 0.4, z_near], [u1, 1.0]),
            Vertex::new([cx - hw, 0.4, z_near], [u0, 1.0]),
        ];
        fb.draw_quad_textured(q, digits_tex, clamp, BlendMode::Alpha, tint);
    }

    true
}

/// Label drawn above the SCORE / BORDER counter digits.
#[derive(Clone, Copy)]
enum CounterLabel {
    /// `chu_count_text_score_v110.dds`.
    Score,
    /// Row of `chu_count_border.dds`.
    Border(usize),
}

/// Pixel rows of the seven labels in the `512x256` `chu_count_border.dds`, and their shared columns.
const BORDER_LABEL_ROWS: [(f32, f32); 7] =
    [(2.0, 33.0), (38.0, 69.0), (74.0, 104.0), (109.0, 139.0), (145.0, 175.0), (181.0, 212.0), (217.0, 247.0)];
const BORDER_LABEL_COLS: (f32, f32) = (51.0, 461.0);

/// Draws the on-field SCORE / BORDER counter (`chu_count_score.afb` / `chu_count_border.afb`):
/// the label, then the white digits grouped by commas, lying on the deck where COMBO sits.
fn paint_chunithm_score_counter(
    fb: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTex,
    value: u32,
    label: CounterLabel,
) -> bool {
    let Some(digits_tex) = playfield.score_digits.as_ref() else { return false };
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let white = [1.0_f32; 4];
    let floor_quad = |x0: f32, x1: f32, z_far: f32, z_near: f32, u: (f32, f32), v: (f32, f32)| {
        [
            Vertex::new([x0, 0.4, z_far], [u.0, v.0]),
            Vertex::new([x1, 0.4, z_far], [u.1, v.0]),
            Vertex::new([x1, 0.4, z_near], [u.1, v.1]),
            Vertex::new([x0, 0.4, z_near], [u.0, v.1]),
        ]
    };

    match label {
        CounterLabel::Score => {
            if let Some(tex) = playfield.score_word.as_ref() {
                let (hw, z_near) = (190.0_f32, -1440.0_f32);
                let q = floor_quad(-hw, hw, z_near - 175.0, z_near, (0.0, 1.0), (0.0, 1.0));
                fb.draw_quad_textured(q, tex, clamp, BlendMode::Alpha, white);
            }
        }
        CounterLabel::Border(row) => {
            if let Some(tex) = playfield.border_labels.as_ref() {
                let (r0, r1) = BORDER_LABEL_ROWS[row.min(6)];
                let (c0, c1) = BORDER_LABEL_COLS;
                let (hw, z_near) = (300.0_f32, -1440.0_f32);
                let u = (c0 / 512.0, c1 / 512.0);
                let v = (r0 / 256.0, r1 / 256.0);
                let q = floor_quad(-hw, hw, z_near - 175.0, z_near, u, v);
                fb.draw_quad_textured(q, tex, clamp, BlendMode::Alpha, white);
            }
        }
    }

    // Digits grouped in threes with `chu_count_number_comma_v110.dds` between groups.
    let text = value.min(9_999_999).to_string();
    let len = text.len();
    let (digit_step, digit_hw, comma_step, comma_hw) = (118.0_f32, 80.0_f32, 44.0_f32, 28.0_f32);
    let mut glyphs: Vec<Option<usize>> = Vec::with_capacity(len + 2);
    for (idx, b) in text.bytes().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            glyphs.push(None);
        }
        glyphs.push(Some(usize::from(b - b'0').min(9)));
    }
    let total: f32 = glyphs.iter().map(|g| if g.is_some() { digit_step } else { comma_step }).sum();
    let (z_near, z_far) = (-935.0_f32, -935.0 - 300.0);
    let mut pen_x = -total * 0.5;
    for g in glyphs {
        if let Some(d) = g {
            let cx = pen_x + digit_step * 0.5;
            let u = (d as f32 * 0.1 + 0.004, (d + 1) as f32 * 0.1 - 0.004);
            let q = floor_quad(cx - digit_hw, cx + digit_hw, z_far, z_near, u, (0.0, 1.0));
            fb.draw_quad_textured(q, digits_tex, clamp, BlendMode::Alpha, white);
            pen_x += digit_step;
        } else {
            if let Some(comma) = playfield.score_comma.as_ref() {
                let cx = pen_x + comma_step * 0.5;
                // The scene's comma sprite is 2x4 against 9x13 digits: a short glyph on the baseline.
                let q = floor_quad(cx - comma_hw, cx + comma_hw, z_near - 100.0, z_near + 10.0, (0.0, 1.0), (0.0, 1.0));
                fb.draw_quad_textured(q, comma, clamp, BlendMode::Alpha, white);
            }
            pen_x += comma_step;
        }
    }
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` ground note cap (`ntt_*_{01..16}.svo`) with `.uvc`
/// animation for ExTap shine and Damage electric sparks, falling back to 3-slice DDS if missing.
#[expect(clippy::too_many_arguments, reason = "ground note placement and asset handles")]
pub(crate) fn draw_chunithm_tap_cap(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    playfield: &ChunithmPlayfieldTex,
    lane: f64,
    width: f64,
    pg: f64,
    sprite_id: u8,
    anim_time: f32,
) -> bool {
    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN) as f32;
    let iw = (width.round() as u32).clamp(1, 16);
    let sx = 16.0 * (width as f32 / iw as f32);

    let (stem, uvc) = match sprite_id {
        0 => ("ntt_holdend", None),
        1 => ("ntt_slideend", None),
        2 => ("ntt_ahtapend", None),
        3 => ("ntt_hold", None),
        4 => ("ntt_slide", None),
        5 => ("ntt_tap", None),
        6 => ("ntt_flick", None),
        7 => ("ntt_extap", models.uvc_extap.as_deref()),
        _ => ("ntt_dmg", models.uvc_damage.as_deref()),
    };

    let svo_name = format!("{stem}_{iw:02}");
    let svo = models.get(&svo_name).or_else(|| {
        match sprite_id {
            1 => models.get(&format!("ntt_slide_{iw:02}")),
            2 => models.get(&format!("ntt_holdend_{iw:02}")),
            _ => None,
        }
    });
    if let Some(svo) = svo {
        paint_svo_model_at(fb, &svo, uvc, [cx, 0.8, z], [0.0; 3], [sx, 16.0, 16.0], [1.0; 4], anim_time);
        return true;
    }

    let tex: Option<&GpuTexture> = match sprite_id {
        0 => playfield.hold_end.as_ref().or(playfield.hold.as_ref()),
        1 | 4 => playfield.slide.as_ref(),
        2 => playfield.slide_end.as_ref().or(playfield.hold_end.as_ref()),
        3 => playfield.hold.as_ref(),
        5 => playfield.tap.as_ref(),
        6 => playfield.flick.as_ref(),
        7 => playfield.extap.as_ref(),
        _ => playfield.damage.as_ref(),
    };
    let Some(tex) = tex else { return false };

    let x0 = lane_left_x(lane) as f32;
    let x1 = lane_left_x(lane + width) as f32;
    let total_w = (x1 - x0).max(1.0);
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    let cap_w = (total_w * 0.25).min(48.0);
    let slices = [
        (x0, x0 + cap_w, 0.0_f32, 0.25_f32),
        (x0 + cap_w, x1 - cap_w, 0.25_f32, 0.75_f32),
        (x1 - cap_w, x1, 0.75_f32, 1.0_f32),
    ];
    for (xa, xb, u0, u1) in slices {
        if xb <= xa + 0.1 {
            continue;
        }
        let quad = [
            Vertex::new([xa, 0.8, z - NOTE_HALF_Z], [u0, 0.0]),
            Vertex::new([xb, 0.8, z - NOTE_HALF_Z], [u1, 0.0]),
            Vertex::new([xb, 0.8, z + NOTE_HALF_Z], [u1, 1.0]),
            Vertex::new([xa, 0.8, z + NOTE_HALF_Z], [u0, 1.0]),
        ];
        fb.draw_quad_textured(quad, tex, clamp, BlendMode::Alpha, [1.0; 4]);
    }
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` Air arrow (`ntt_airup/airdw/airuptilt/airdwtilt_{01..16}.svo`)
/// with `.uvc` animated glow.
#[expect(clippy::too_many_arguments, reason = "3D air arrow placement parameters")]
pub(crate) fn draw_chunithm_air_arrow(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    down: bool,
    dir: Direction,
    inverted: bool,
    anim_time: f32,
) -> bool {
    let iw = (width.round() as u32).clamp(1, 16);
    let is_tilt = matches!(
        dir,
        Direction::Left
            | Direction::Right
            | Direction::UpLeft
            | Direction::UpRight
            | Direction::DownLeft
            | Direction::DownRight
    );
    let suffix = match (down, inverted) {
        (false, true) => "_pnk",
        (true, true) => "_grn",
        _ => "",
    };
    let stem = match (down, is_tilt) {
        (false, false) => format!("ntt_airup_{iw:02}{suffix}"),
        (false, true) => format!("ntt_airuptilt_{iw:02}{suffix}"),
        (true, false) => format!("ntt_airdw_{iw:02}{suffix}"),
        (true, true) => format!("ntt_airdwtilt_{iw:02}{suffix}"),
    };
    let Some(svo) = models.get(&stem) else {
        return false;
    };

    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN) as f32;
    // `ntt_airuptilt` leans toward `+X` (right); mirror X for left-leaning arrows.
    let mirror_x = matches!(dir, Direction::Left | Direction::UpLeft | Direction::DownRight);
    let sx = 16.0 * (width as f32 / iw as f32) * if mirror_x { -1.0 } else { 1.0 };
    let air_y = air_height_to_y(if height > 0 { height } else { 80 }) as f32;
    let sy = (air_y / 15.57).clamp(8.0, 48.0);
    paint_svo_model_at(
        fb,
        &svo,
        models.uvc_airup.as_deref(),
        [cx, 0.0, z],
        [0.0; 3],
        [sx, sy, 16.0],
        [1.0; 4],
        anim_time,
    );
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` AirAction step (`ntt_ahact_{01..16}.svo`).
pub(crate) fn draw_chunithm_air_action(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    anim_time: f32,
) -> bool {
    let iw = (width.round() as u32).clamp(1, 16);
    let Some(svo) = models.get(&format!("ntt_ahact_{iw:02}")) else {
        return false;
    };
    let cx = lane_center_x(lane, width) as f32;
    let y = air_height_to_y(height) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN + slant_j(f64::from(y))) as f32;
    let sx = 16.0 * (width as f32 / iw as f32);
    paint_svo_model_at(
        fb,
        &svo,
        models.uvc_ahact.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, 16.0, 16.0],
        [1.0; 4],
        anim_time,
    );
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` AirCrush ladder step (`ntt_airladtop_{01..16}.svo` for head,
/// `ntt_airlad_{01..16}.svo` for interval bars).
#[expect(clippy::too_many_arguments, reason = "3D air crush bar placement parameters")]
pub(crate) fn draw_chunithm_air_crush_bar(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    is_head: bool,
    anim_time: f32,
) -> bool {
    let iw = (width.round() as u32).clamp(1, 16);
    let svo = if is_head {
        models
            .get(&format!("ntt_airladtop_{iw:02}"))
            .or_else(|| models.get(&format!("ntt_airlad_{iw:02}")))
    } else {
        models.get(&format!("ntt_airlad_{iw:02}"))
    };
    let Some(svo) = svo else {
        return false;
    };
    let cx = lane_center_x(lane, width) as f32;
    let y = air_height_to_y(height) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN + slant_j(f64::from(y))) as f32;
    let sx = 16.0 * (width as f32 / iw as f32);
    paint_svo_model_at(
        fb,
        &svo,
        models.uvc_airlad.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, 16.0, 16.0],
        [1.0; 4],
        anim_time,
    );
    true
}

/// Maps a judgment to CHUNITHM AcroArts container tag (`110` JC, `120` Justice, `130` Attack, `140` Miss).
#[inline]
const fn judgment_tag(j: Judgment) -> i32 {
    match j {
        Judgment::JusticeCritical => 110,
        Judgment::Justice => 120,
        Judgment::Attack => 130,
        Judgment::Miss => 140,
    }
}

/// Draws the DAMAGE note's backdrop lightning flash behind the deck.
pub(crate) fn paint_chunithm_damage_bg(fb: &mut Framebuffer, vfx: &ChunithmVfxPack, age_sec: f32) {
    if let Some(sc) = &vfx.damage_lightning_bg {
        paint_vfx_instance_tagged(fb, sc, [0.0, 0.0, 0.0], [16.0; 3], age_sec, [1.0; 4], false, None, None);
    }
}

/// Scale of the ExTap background scenes: the usual VFX root scale (one lane = 4 units).
///
/// Checked against cabinet footage: the `nml` walls stand about `±62 × 16` from the field center,
/// reach about half way up the lane and grow (`+4` scale per frame from 2 units) to full-screen
/// streaks within ~6 frames.
const EXBG_SCALE: f32 = 16.0;

/// Sideways scale of the ExTap background: the cabinet's `nml` walls rise about 1.55 deck
/// half-widths from the field center (`62 × 12.8 ≈ 795` world units, the deck half-width being 512).
const EXBG_WALL_SPREAD: f32 = 12.8;

/// ExTap background (`chu_ef_exbg_*`), painted after the stage and before the deck covers it.
///
/// The scenes are centered on the field at the judgment line, not at the note: `nml`/`down`
/// are two dotted walls (`±62`, tilted `∓3°`) whose height grows every frame so their dots
/// stretch into the rising streaks seen on both sides of the deck; `horizontal*` sit up the
/// lane (`Z = -300`), and `center`/`rot*` are a radial sweep or swirl behind the field.
/// They only play for JUSTICE CRITICAL (their tag-110 group). `seed` is unique per hit.
pub(crate) fn paint_chunithm_extap_bg(
    fb: &mut Framebuffer,
    vfx: &ChunithmVfxPack,
    dir: Direction,
    judgment: Judgment,
    age_sec: f32,
    seed: u32,
) {
    if let Some(sc) = vfx.extap_bg_for(dir) {
        paint_vfx_instance_seeded(fb, sc, [0.0; 3], [EXBG_WALL_SPREAD, EXBG_SCALE, EXBG_SCALE], age_sec, [1.0; 4], Some(judgment_tag(judgment)), seed);
    }
}

pub(crate) fn paint_chunithm_flash_vfx(
    fb: &mut Framebuffer,
    vfx: &ChunithmVfxPack,
    kind: HitEffectKind,
    judgment: Judgment,
    lane_center: f64,
    width: f64,
    height: i32,
    age_sec: f32,
) -> bool {
    let cx = lane_center_x(lane_center - width * 0.5, width) as f32;
    let tag = judgment_tag(judgment);
    let s16 = [16.0_f32, 16.0, 16.0];
    let keybeam_scale = [width.clamp(1.0, 16.0) as f32 * 16.0, 16.0, 16.0];
    // The bomb's per-judgment colors come from its particle variant (`tap_variant`);
    // only dim the (variant-less) miss case.
    let tint = match judgment {
        Judgment::Miss => [1.0, 1.0, 1.0, 0.6],
        _ => [1.0; 4],
    };

    match kind {
        HitEffectKind::Tap => {
            let mut drew = false;
            if let Some(sc) = &vfx.tap_keybeam {
                paint_vfx_instance_tagged(fb, sc, [cx, 1.5, 0.0], keybeam_scale, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.tap_reaction {
                paint_vfx_instance_tagged(fb, sc, [cx, 3.0, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.tap_bomb {
                paint_vfx_instance_on_lane(fb, sc, [cx, 4.0, 0.0], tap_bomb_scale(width), age_sec, tint, Some(tag));
                drew = true;
            }
            drew
        }
        HitEffectKind::ExTap(_) => {
            let mut drew = false;
            if let Some(sc) = &vfx.tap_keybeam {
                paint_vfx_instance_tagged(fb, sc, [cx, 1.5, 0.0], keybeam_scale, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.extap_note {
                // `exnt_nml` is authored for a 4-lane note (its bubble columns are 15 units wide)
                // and only has a JUSTICE CRITICAL group. Wider notes repeat it every ~4 lanes, as on
                // the cabinet, so the bubbles keep their shape instead of stretching across the deck.
                let lanes = width.clamp(1.0, 16.0) as f32;
                let copies = (lanes / 4.0).round().max(1.0);
                let copy_lanes = lanes / copies;
                let exnt_scale = [copy_lanes * 4.0, 16.0, 16.0];
                for i in 0..copies as u32 {
                    let x = cx + (i as f32 + 0.5 - copies * 0.5) * copy_lanes * crate::camera::FIELD_LANE_WIDTH as f32;
                    paint_vfx_instance_tagged(fb, sc, [x, 6.0, 0.0], exnt_scale, age_sec, [1.0; 4], false, Some(tag), None);
                }
                drew = true;
            }
            drew
        }
        HitEffectKind::FlickLeft | HitEffectKind::FlickRight => {
            let mut drew = false;
            if let Some(sc) = &vfx.tap_keybeam {
                paint_vfx_instance_tagged(fb, sc, [cx, 1.5, 0.0], keybeam_scale, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.flick_reaction {
                paint_vfx_instance_tagged(fb, sc, [cx, 3.0, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.flick_bomb {
                paint_vfx_instance_tagged(fb, sc, [cx, 5.0, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            drew
        }
        HitEffectKind::HoldSlideTick => {
            // Each hold/slide tick replays the tap spark spray across the held width, which is
            // what builds the rising gold columns over held notes on the cabinet (IRIS OUT capture).
            if let Some(sc) = &vfx.tap_bomb {
                paint_vfx_instance_on_lane(fb, sc, [cx, 4.0, 0.0], tap_bomb_scale(width), age_sec, tint, Some(tag));
            }
            true
        }
        HitEffectKind::AirUp => {
            if let Some(sc) = vfx.air_up_bomb_for(width) {
                paint_vfx_instance_tagged(fb, sc, [cx, 120.0, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                true
            } else {
                false
            }
        }
        HitEffectKind::AirDown => {
            if let Some(sc) = vfx.air_down_bomb_for(width) {
                paint_vfx_instance_tagged(fb, sc, [cx, 120.0, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                true
            } else {
                false
            }
        }
        HitEffectKind::AirAction => {
            // A mid-hold AIR-ACTION is the game's AIR-BOUNCE: its own text, rising beam, green
            // burst and sonic wave, all anchored on the action's AIR height.
            let y = air_height_to_y(if height > 0 { height } else { 80 }) as f32;
            let mut drew = false;
            if let Some(sc) = &vfx.air_sonicwave {
                const AUTHORED_Y: f32 = 31.148 * 16.0;
                paint_vfx_instance_tagged(fb, sc, [cx, y - AUTHORED_Y, 0.0], s16, age_sec, [1.0; 4], false, None, None);
                drew = true;
            }
            if let Some(sc) = &vfx.air_bounce_keybeam {
                // A flat beam that starts 30 units under the deck and rises 12 units a frame, so it
                // crosses the AIR line about 5 frames in. Nothing in the scene stops it, so it ends
                // there; otherwise it sweeps up through the camera. It is 8 units (two lanes at 16x)
                // wide; fit it to the action's width.
                const RISE_FRAMES: f32 = 5.0;
                let frames = age_sec * 60.0;
                if frames < RISE_FRAMES {
                    let lanes = width.clamp(1.0, 16.0) as f32;
                    let sx = lanes * crate::camera::FIELD_LANE_WIDTH as f32 / 8.0;
                    let fade = 1.0 - frames / RISE_FRAMES;
                    paint_vfx_instance_tagged(fb, sc, [cx, 0.0, 0.0], [sx, 16.0, 16.0], age_sec, [1.0, 1.0, 1.0, fade], false, None, None);
                }
                drew = true;
            }
            if let Some(sc) = &vfx.air_bounce_fin {
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.air_bounce_text {
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            drew
        }
        HitEffectKind::AirActionEnd => {
            let y_end = air_height_to_y(if height > 0 { height } else { 80 }) as f32;
            if let Some(sc) = &vfx.air_hold_goalline {
                paint_vfx_instance_tagged(fb, sc, [cx, y_end, 0.0], s16, age_sec, [1.0; 4], false, Some(1000), None);
            }
            if let Some(sc) = &vfx.air_hold_success {
                paint_vfx_instance_tagged(fb, sc, [cx, y_end, 0.0], s16, age_sec, [1.0; 4], false, Some(1000), None);
            }
            if let Some(sc) = &vfx.air_action_end {
                // The scene lifts its splash/glow group by `27.149` units (`434` world units at
                // the standard `16x` VFX scale), i.e. it is authored for an AIR end at the default
                // AIR height; shift it so the anchor lands on this action's actual height.
                const AUTHORED_Y: f32 = 27.149 * 16.0;
                let y = if height > 0 { air_height_to_y(height) as f32 - AUTHORED_Y } else { 0.0 };
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                true
            } else {
                false
            }
        }
        HitEffectKind::AirHoldEnd => {
            const AUTHORED_Y: f32 = 27.149 * 16.0;
            // Same layout as the AIR-ACTION end scene: lifted `27.149` units for the default AIR height.
            let Some(sc) = &vfx.air_hold_end else { return false };
            let y = if height > 0 { air_height_to_y(height) as f32 - AUTHORED_Y } else { 0.0 };
            paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
            true
        }
        HitEffectKind::AirHoldTick => {
            // The full-width `CHU_EF_Airhold_Keep_v10.afb` bar is drawn once per frame by
            // `paint_chunithm_air_hold_bar`; each held section adds the width-matched section flash
            // at the AIR sensor height used by the AIR bombs.
            if let Some(sc) = vfx.air_hold_section_for(width) {
                paint_vfx_instance_tagged(fb, sc, [cx, 120.0, 0.0], s16, age_sec, [1.0; 4], false, None, None);
            }
            true
        }
        HitEffectKind::AirCrush => {
            // The scene raises itself by `6` units (`96` world units); anchor it on the bar's height.
            const AUTHORED_Y: f32 = 6.0 * 16.0;
            let Some(sc) = &vfx.air_crush_fin else { return false };
            let y = air_height_to_y(if height > 0 { height } else { 80 }) as f32 - AUTHORED_Y;
            let sx = 16.0 * (width as f32 * 0.5).clamp(0.5, 8.0);
            paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], [sx, 16.0, 16.0], age_sec, [1.0; 4], false, Some(tag), None);
            true
        }
        HitEffectKind::Damage => {
            let Some(sc) = &vfx.damage_lightning else { return false };
            let sx = 16.0 * (width as f32 * 0.25).clamp(0.25, 4.0);
            paint_vfx_instance_tagged(fb, sc, [cx, 0.0, 0.0], [sx, 16.0, 16.0], age_sec, [1.0; 4], false, None, None);
            true
        }
    }
}

/// Renders CHUNITHM's full-width AirHold active judge-line bar (`CHU_EF_Airhold_Keep_v10.afb`)
/// once centered at `X = 0` while any AirHold/AirSlide is active.
pub(crate) fn paint_chunithm_air_hold_bar(fb: &mut Framebuffer, vfx: &ChunithmVfxPack, anim_time: f32) {
    if let Some(sc) = &vfx.air_hold_keep {
        paint_vfx_instance_tagged(
            fb,
            sc,
            [0.0, 2.0, 0.0],
            [16.0, 16.0, 16.0],
            anim_time,
            [1.0, 1.0, 1.0, 0.72],
            true,
            None,
            None,
        );
    }
}

pub(crate) fn paint_chunithm_air_line(
    fb: &mut Framebuffer,
    vfx: &ChunithmVfxPack,
    visibility: f32,
) {
    if visibility <= 0.001 {
        return;
    }
    let Some(sc) = &vfx.air_float else { return };
    paint_air_float_scene(fb, sc, visibility);
}

/// Renders one CHUNITHM floating judgment popup using `CHU_EF_Tap_text_v10.afb` /
/// `CHU_EF_Tap_textAirAction_v10.afb` at exact `16.0` scale.
pub(crate) fn paint_chunithm_judge_popup(
    fb: &mut Framebuffer,
    vfx: &ChunithmVfxPack,
    popup: &PopupEvent,
    settings: &UmiguriSettings,
) -> bool {
    if popup.air_action && vfx.air_action_end.is_some() {
        // The AIR-ACTION hit scene shows the judgment text itself (see `PopupEvent::air_action`).
        return true;
    }
    if !popup.show_judge {
        return false;
    }
    let scene = if popup.is_air {
        vfx.air_action_text.as_ref().or(vfx.tap_text.as_ref())
    } else {
        vfx.tap_text.as_ref()
    };
    let Some(scene) = scene else { return false };

    let base_tag = judgment_tag(popup.judgment);
    let tag = if popup.show_fast_late && popup.judgment != Judgment::Miss {
        match popup.detail {
            TimingDetail::Fast => base_tag + 1,
            TimingDetail::Late => base_tag + 2,
            TimingDetail::Exact => base_tag,
        }
    } else {
        base_tag
    };

    let x = lane_left_x(popup.lane_center) as f32;
    let y = if popup.is_air {
        air_height_to_y(if popup.height > 0 { popup.height } else { 80 }) as f32 * 0.5
    } else {
        0.0
    };
    // The cabinet shows judgment text a third of the way down from the far end of the
    // deck (measured from gameplay footage: ~0.27-0.30 of the deck's screen height), which
    // lands on UMIGURI's `Sky` depth. The player's judge-position setting then pushes it
    // further out but never closer than that.
    let z = (settings.judge_pos.world_z() as f32).min(CHUNITHM_JUDGE_TEXT_Z)
        - if popup.behind { 180.0 } else { 0.0 };    paint_vfx_instance_tagged(
        fb,
        scene,
        [x, y, z],
        [16.0, 16.0, 16.0],
        popup.age as f32,
        [1.0; 4],
        false,
        Some(tag),
        None,
    );
    true
}

/// Renders the official CHUNITHM SurfRide gameplay HUD into `fb` and returns screen-space text slots.
pub(crate) fn paint_chunithm_hud(
    fb: &mut Framebuffer,
    pack: &ChunithmRuntimePack,
    meta: &ChartMeta,
    engine: &GameEngine,
    settings: &UmiguriSettings,
    custom_jacket: Option<&GpuTexture>,
    track_number: u8,
) -> Option<Vec<SurfRideTextSlot>> {
    let hud = pack.hud()?;
    let active_trophy_id = if !settings.trophy_primary_id.is_empty() && !settings.trophy_secondary_id.is_empty() {
        if ((engine.anim_time / 5.0).floor() as u64).is_multiple_of(2) {
            settings.trophy_primary_id.as_str()
        } else {
            settings.trophy_secondary_id.as_str()
        }
    } else if !settings.trophy_primary_id.is_empty() {
        settings.trophy_primary_id.as_str()
    } else {
        settings.trophy_secondary_id.as_str()
    };

    let (g_blocks, g_partial) = engine.display_gauge_parts();
    let gauge_blocks = (f32::from(g_blocks) + g_partial).clamp(0.0, 12.0);
    let title = if meta.title.is_empty() { "Untitled" } else { meta.title.as_str() };
    let score = engine.display_score_u32();

    let hud_key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        fb.width.hash(&mut h);
        fb.height.hash(&mut h);
        (meta.difficulty as u8).hash(&mut h);
        meta.level.hash(&mut h);
        meta.we_attribute.hash(&mut h);
        track_number.max(1).hash(&mut h);
        title.hash(&mut h);
        meta.artist.hash(&mut h);
        (settings.scroll_speed_f64() as f32).to_bits().hash(&mut h);
        settings.is_sonic().hash(&mut h);
        settings.mirror.hash(&mut h);
        engine.summary.max_combo.hash(&mut h);
        score.hash(&mut h);
        engine.summary.justice_critical.hash(&mut h);
        engine.summary.justice.hash(&mut h);
        engine.summary.attack.hash(&mut h);
        engine.summary.miss.hash(&mut h);
        ((gauge_blocks * 1000.0).round() as u32).hash(&mut h);
        settings.player_name.hash(&mut h);
        settings.player_team.hash(&mut h);
        settings.player_level.hash(&mut h);
        settings.player_rating_x100.hash(&mut h);
        active_trophy_id.hash(&mut h);
        settings.frame_id.hash(&mut h);
        settings.nameplate_id.hash(&mut h);
        settings.character_id.hash(&mut h);
        settings.skill_id.hash(&mut h);
        settings.show_avatar.hash(&mut h);
        settings.show_result_overlay.hash(&mut h);
        engine.playing.hash(&mut h);
        let anim_tick = (engine.anim_time * 60.0).floor() as u64;
        let has_live_anim = settings.show_avatar
            || settings.player_rating_x100 >= 1600
            || engine.last_gauge_stock_age < 0.5
            || engine.clear_reached_age.is_some_and(|a| a < 1.6)
            || engine.last_skill_age.is_some_and(|a| a < 1.3)
            || engine.song_finish_age.is_some_and(|a| a < 6.5)
            || (engine.playing && engine.current_time >= 0.0 && engine.current_time < 2.3);
        if has_live_anim {
            anim_tick.hash(&mut h);
        }
        if engine.playing && engine.current_time >= 0.0 && engine.current_time < 2.3 {
            ((engine.current_time * 60.0).floor() as i64).hash(&mut h);
        }
        engine.song_finish_age.map(|a| (a * 60.0).floor() as u64).hash(&mut h);
        fb.jacket_key.hash(&mut h);
        h.finish().max(1)
    };

    let slots = fb.render_and_composite_surfride_hud(hud_key, |fb| {
        let playfield = pack.playfield_tex();
        let frame_tex = pack.load_frame_tex(&settings.frame_id);
        let nameplate_tex = pack.load_nameplate_tex(&settings.nameplate_id);
        let chara = pack.load_character_tex(&settings.character_id);
        let (trophy_tex, trophy_text, trophy_rare_type) = pack.load_trophy(active_trophy_id);
        let skill_crop_idx = pack.catalog.find_skill(&settings.skill_id).and_then(|s| s.crop_idx);
        let hud_difficulty = match meta.difficulty {
            margrete_model::Difficulty::Basic => 0,
            margrete_model::Difficulty::Advanced => 1,
            margrete_model::Difficulty::Expert => 2,
            margrete_model::Difficulty::Master => 3,
            margrete_model::Difficulty::Ultima => 4,
            margrete_model::Difficulty::WorldsEnd => 5,
        };
        let state = ChunithmHudState {
            difficulty: hud_difficulty,
            level_text: &meta.level,
            we_attribute: &meta.we_attribute,
            track_number: u32::from(track_number.max(1)),
            title,
            artist: &meta.artist,
            scroll_speed: settings.scroll_speed_f64() as f32,
            is_sonic: settings.is_sonic(),
            mirror: settings.mirror,
            max_combo: engine.summary.max_combo as u32,
            score,
            justice_critical: engine.summary.justice_critical as u32,
            justice: engine.summary.justice as u32,
            attack: engine.summary.attack as u32,
            miss: engine.summary.miss as u32,
            gauge_blocks,
            player_name: &settings.player_name,
            player_team: &settings.player_team,
            player_level: u32::from(settings.player_level),
            player_rating: f32::from(settings.player_rating_x100) / 100.0,
            trophy_text: &trophy_text,
            trophy_rare_type,
            skill_crop_idx,
            frame_tex: frame_tex.as_ref(),
            nameplate_tex: nameplate_tex.as_ref(),
            trophy_tex: trophy_tex.as_ref(),
            chara_bust_tex: chara.bust.as_ref(),
            chara_icon_tex: chara.icon.as_ref(),
            skill_tex: None,
            jacket_tex: custom_jacket.or(playfield.dummy_jacket.as_ref()),
            show_avatar: settings.show_avatar,
            show_result_overlay: settings.show_result_overlay,
            anim_time: engine.anim_time as f32,
            song_time: engine.current_time as f32,
            playing: engine.playing,
            fast: engine.summary.fast as u32,
            late: engine.summary.late as u32,
            is_full_combo: engine.summary.is_full_combo(),
            is_all_justice: engine.summary.is_all_justice(),
            is_all_justice_critical: engine.summary.is_all_justice() && engine.summary.justice == 0,
            last_gauge_stock_idx: engine.last_gauge_stock_idx,
            last_gauge_stock_age: engine.last_gauge_stock_age as f32,
            clear_reached_age: engine.clear_reached_age.map(|a| a as f32),
            song_finish_age: engine.song_finish_age.map(|a| a as f32),
            last_skill_age: engine.last_skill_age.map(|a| a as f32),
        };

        let viewport = [0.0, 0.0, fb.width as f32, fb.height as f32];
        hud.render(fb, viewport, &state)
    });
    Some(slots)
}

/// Paints all [`SurfRideTextSlot`]s emitted by [`paint_chunithm_hud`] onto the GPUI `window`.
#[expect(clippy::too_many_arguments, reason = "GPUI text painting context")]
pub(crate) fn paint_surfride_text_slots(
    bounds: Bounds<Pixels>,
    fb_w: u32,
    fb_h: u32,
    slots: &[SurfRideTextSlot],
    anim_time: f32,
    text_cache: &mut HudTextCache,
    window: &mut Window,
    cx: &mut App,
) {
    if slots.is_empty() || fb_w == 0 || fb_h == 0 {
        return;
    }
    let sx = f32::from(bounds.size.width) / fb_w as f32;
    let sy = f32::from(bounds.size.height) / fb_h as f32;
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);

    for slot in slots {
        if slot.text.is_empty() {
            continue;
        }
        let x = ox + slot.rect[0] * sx;
        let y = oy + slot.rect[1] * sy;
        let w = (slot.rect[2] * sx).max(8.0);
        let h = (slot.rect[3] * sy).max(8.0);

        // Pick authentic per-slot styling (music title/artist, player name, team, trophy, credits).
        let (font_size, color, weight, use_marquee, shadow) = match slot.cast_name.as_str() {
            "T_music_title" => (
                (h * 0.78).clamp(9.0, 28.0),
                rgba_to_hsla([0.08, 0.08, 0.12, slot.color[3]]),
                FontWeight::BOLD,
                true,
                false,
            ),
            "T_music_artist" => (
                (h * 0.72).clamp(8.0, 20.0),
                rgba_to_hsla([0.32, 0.34, 0.40, slot.color[3]]),
                FontWeight::MEDIUM,
                true,
                false,
            ),
            "T_player_name" => (
                (h * 0.78).clamp(11.0, 34.0),
                rgba_to_hsla([0.09, 0.10, 0.14, slot.color[3]]),
                FontWeight::BOLD,
                false,
                false,
            ),
            "T_team_name" => (
                (h * 0.72).clamp(8.0, 20.0),
                rgba_to_hsla([0.98, 0.98, 1.0, slot.color[3]]),
                FontWeight::BOLD,
                false,
                true,
            ),
            "T_player_title" => (
                (h * 0.68).clamp(8.0, 20.0),
                rgba_to_hsla([0.10, 0.11, 0.15, slot.color[3]]),
                FontWeight::BOLD,
                true,
                false,
            ),
            "T_music_box_jacket_level_world_end" => (
                (h * 1.15).clamp(14.0, 44.0),
                rgba_to_hsla([0.10, 0.12, 0.20, slot.color[3]]),
                FontWeight::BOLD,
                false,
                false,
            ),
            _ => (
                (h * 0.74).clamp(8.0, 28.0),
                rgba_to_hsla(slot.color),
                FontWeight::BOLD,
                false,
                false,
            ),
        };

        let clip = Bounds::new(point(px(x - 2.0), px(y - 2.0)), size(px(w + 4.0), px(h + 4.0)));
        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
            let text_y = y + (h - font_size * 1.05).max(0.0) * 0.5;
            if use_marquee {
                paint_marquee_text(
                    text_cache,
                    window,
                    cx,
                    point(px(x), px(text_y)),
                    w,
                    (w * 0.15).max(20.0),
                    anim_time,
                    &slot.text,
                    font_size,
                    color,
                    weight,
                );
            } else {
                if shadow {
                    let sh = rgba_to_hsla([0.0, 0.0, 0.0, slot.color[3] * 0.78]);
                    match slot.align {
                        TextSlotAlign::Center => paint_centered_text(
                            text_cache,
                            window,
                            cx,
                            point(px(x + w * 0.5 + 1.0), px(y + h * 0.5 + 1.0)),
                            &slot.text,
                            font_size,
                            sh,
                            weight,
                        ),
                        TextSlotAlign::Left | TextSlotAlign::Right => paint_left_text(
                            text_cache,
                            window,
                            cx,
                            point(px(x + 1.0), px(text_y + 1.0)),
                            &slot.text,
                            font_size,
                            sh,
                            weight,
                        ),
                    }
                }
                match slot.align {
                    TextSlotAlign::Center => paint_centered_text(
                        text_cache,
                        window,
                        cx,
                        point(px(x + w * 0.5), px(y + h * 0.5)),
                        &slot.text,
                        font_size,
                        color,
                        weight,
                    ),
                    TextSlotAlign::Left | TextSlotAlign::Right => paint_left_text(
                        text_cache,
                        window,
                        cx,
                        point(px(x), px(text_y)),
                        &slot.text,
                        font_size,
                        color,
                        weight,
                    ),
                }
            }
        });
    }
}

fn rgba_to_hsla(c: [f32; 4]) -> Hsla {
    gpui::Rgba { r: c[0].clamp(0.0, 1.0), g: c[1].clamp(0.0, 1.0), b: c[2].clamp(0.0, 1.0), a: c[3].clamp(0.0, 1.0) }
        .into()
}

#[allow(dead_code, reason = "helper reserved for HUD text font weight overrides")]
fn _ui_font(weight: FontWeight) -> Font {
    Font { weight, ..Font::default() }
}
