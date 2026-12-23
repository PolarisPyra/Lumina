//! CHUNITHM game-folder skin rendering passes (SurfRide HUD, AcroArts stage/VFX, CHUNITHM notes).
//!
//! Used exclusively when [`crate::SkinMode::ChunithmData`] is active and a valid external
//! CHUNITHM folder is loaded via [`crate::chunithm_fs::ChunithmRuntimePack`]. When inactive or
//! unavailable, [`crate::render`] runs the built-in pure UMIGURI skin untouched.

#![expect(clippy::cast_precision_loss, reason = "viewport and lane indices are small")]

use gpui::{
    App, Bounds, ContentMask, Font, FontWeight, Hsla, Pixels, SharedString, TextAlign, TextRun, Window, font, point,
    px, size,
};

use crate::acroarts::{
    paint_air_float_scene, paint_counter_scene, paint_notefield_scene, paint_svo_model_at,
    paint_vfx_instance_on_lane, paint_vfx_instance_seeded, paint_vfx_instance_tagged,
};
use crate::camera::{
    FIELD_HALF_WIDTH, chu_air_crush_bar_y, chu_air_height_to_y, lane_center_x, lane_left_x,
};
use crate::chunithm_fs::{
    ChunithmNoteModels, ChunithmPlayfieldTex, ChunithmRuntimePack, ChunithmVfxPack, LoadedStage,
};
use crate::dds::WrapMode;
use crate::engine::{GameEngine, HitEffectKind, Judgment, PopupEvent, TimingDetail};
use crate::raster::{BlendMode, Framebuffer, GpuTexture, HudTextCache, Vertex};
use crate::render::{ChartMeta, paint_centered_text, paint_left_text, paint_marquee_text, paint_right_text};
use crate::settings::{FieldInfo, FieldLineColor, UmiguriSettings};
use crate::surfride::{ChunithmHudState, SurfRideTextSlot, TextSlotAlign, TextSlotVAlign};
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
fn tap_bomb_scale(width: f64) -> [f32; 3] {
    let x = 16.0 * (width as f32 * 0.5).clamp(0.5, 8.0);
    [x, 16.0 * TAP_BOMB_LANE_STRETCH, 16.0]
}

/// Returns the exact pre-chart intro duration (in seconds) for the active CHUNITHM skin
/// (`PlayMusicInfoObject` State 1 skill cut-in + State 2 `L_Playing_start` track banner),
/// or `0.0` when the built-in UMIGURI skin is active or no CHUNITHM folder is loaded.
#[must_use]
pub fn pre_chart_intro_secs(settings: &UmiguriSettings) -> f64 {
    if settings.skip_entry_anim
        || settings.skin_mode != crate::settings::SkinMode::ChunithmData
        || settings.chunithm_data_dir.is_empty()
    {
        return 0.0;
    }
    let Some(pack) = crate::chunithm_fs::get_or_load_pack(&settings.chunithm_data_dir) else {
        return 0.0;
    };
    let Some(hud) = pack.hud() else {
        return 0.0;
    };
    let has_skill = pack
        .catalog
        .find_skill(&settings.skill_id)
        .and_then(|s| s.crop_idx)
        .is_some();
    f64::from(hud.pre_chart_intro_timeline(has_skill).total_dur)
}

/// Returns the exact chart time (negative seconds) when `PlayMusicInfoObject` State 2
/// (`chusanApp.exe:0x00d1cd13`) fires `se_skill_in` (`0x129`) alongside
/// `L_Playing_skill_character::A_skill_window_in`, or `None` when no skill cut-in plays.
#[must_use]
pub(crate) fn pre_chart_skill_se_time(settings: &UmiguriSettings) -> Option<f64> {
    if settings.skip_entry_anim
        || settings.skin_mode != crate::settings::SkinMode::ChunithmData
        || settings.chunithm_data_dir.is_empty()
    {
        return None;
    }
    let pack = crate::chunithm_fs::get_or_load_pack(&settings.chunithm_data_dir)?;
    let hud = pack.hud()?;
    let has_skill = pack
        .catalog
        .find_skill(&settings.skill_id)
        .and_then(|s| s.crop_idx)
        .is_some();
    if !has_skill {
        return None;
    }
    let intro = hud.pre_chart_intro_timeline(true);
    (intro.skill_dur > 0.0).then(|| f64::from(intro.skill_start - intro.total_dur))
}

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
    }
}

pub(crate) fn paint_fever_rail_pulse_public(fb: &mut Framebuffer, nf: &crate::acroarts::NoteFieldStyle, anim_time: f32) {
    paint_fever_rail_pulse(fb, nf, anim_time);
}

fn paint_fever_rail_pulse(fb: &mut Framebuffer, nf: &crate::acroarts::NoteFieldStyle, anim_time: f32) {
    let pulse = 0.5 + 0.5 * (anim_time * std::f32::consts::TAU).sin();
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

/// Draws CHUNITHM stage-colored lane divider lines (`chu_notesfield_line_*_{02,04,08,16}_v10.svo`),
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
    let Some(tex) = playfield.field_line_for(color_key, divs) else {
        return false;
    };
    let hw = settings.field_lines.half_width() as f32;
    let step = 16.0 / divs as f64;
    // The wall stands at every step (`0x00d810d0`), so the dividers always end at it.
    let z_far = CHU_FIELD_Z_FAR.max((-wall_pg * CHU_FIELD_Z_SPAN) as f32);
    for i in 0..=divs {
        let x = lane_left_x(i as f64 * step) as f32;
        fb.draw_field_line_aa(x, hw, z_far, CHU_FIELD_Z_NEAR, tex);
    }
    true
}

/// Returns the world-Z clip slab `(z_far, z_near)` for CHUNITHM 3D SVO notes & barlines,
/// keeping geometry strictly inside the deck (`[-wall_pg * CHU_FIELD_Z_SPAN, +240.0]`).
#[inline]
fn chu_note_z_clip(wall_pg: f64) -> (f32, f32) {
    let z_far = ((-wall_pg * CHU_FIELD_Z_SPAN) as f32).max(CHU_FIELD_Z_FAR);
    (z_far, CHU_FIELD_Z_NEAR)
}

/// Draws one CHUNITHM measure barline using `chu_barline_{color}_v10.svo`.
pub(crate) fn paint_chunithm_bar_line(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    stage_line_color: &str,
    settings: &UmiguriSettings,
    z: f32,
    wall_pg: f64,
    anim_time: f32,
) -> bool {
    let color_key = resolve_line_color_key(stage_line_color, settings);
    let Some(svo) = models.barline(color_key) else {
        return false;
    };
    paint_svo_model_at(
        fb,
        svo,
        None,
        [0.0, 0.3, z],
        [0.0; 3],
        [16.0, 16.0, 16.0],
        [1.0; 4],
        anim_time,
        Some(chu_note_z_clip(wall_pg)),
    );
    true
}

pub(crate) fn paint_chunithm_judge_line(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    anim_time: f32,
) -> bool {
    let Some(svo) = models.goalline() else {
        return false;
    };
    paint_svo_model_at(fb, svo, None, [0.0, 0.5, 0.0], [0.0; 3], [16.0, 16.0, 16.0], [1.0; 4], anim_time, None);
    true
}

/// Builds the exact `chusanApp.exe` (`0xd852c0`) tag-to-motion table for `chu_count_combo.afb`
/// / `chu_count_chain.afb` (up to 5 digits, `tag=100`, `101..=105`, `201..=205`, `301..=305`).
pub(crate) fn combo_counter_tag_motions(value: u32) -> [(i32, usize); 16] {
    let clamped = value.min(99_999);
    let digits = if clamped == 0 {
        1usize
    } else {
        (clamped.ilog10() as usize + 1).min(5)
    };
    let mut table = [(0_i32, 0_usize); 16];
    table[0] = (100, digits);
    let mut rem = clamped;
    for i in 0..5 {
        let tag_idx = i as i32;
        let active = i < digits;
        let digit = (rem % 10) as usize;
        rem /= 10;
        table[1 + i] = (101 + tag_idx, if active { digit } else { 10 });
        table[6 + i] = (201 + tag_idx, usize::from(active));
        table[11 + i] = (301 + tag_idx, digits);
    }
    table
}

/// Builds the exact `chusanApp.exe` (`0xd85420` / `0xd850d0`) tag-to-motion table for
/// `chu_count_score.afb` and `chu_count_border.afb` (up to 7 digits + 2 commas + optional `tag=900`).
pub(crate) fn score_counter_tag_motions(value: u32, border_row: Option<usize>) -> [(i32, usize); 20] {
    let clamped = value.min(9_999_999);
    let digits = if clamped == 0 {
        1usize
    } else {
        (clamped.ilog10() as usize + 1).min(7)
    };
    let mut table = [(0_i32, 0_usize); 20];
    table[0] = (100, digits);
    let mut rem = clamped;
    for i in 0..7 {
        let tag_idx = i as i32;
        let active = i < digits;
        let digit = (rem % 10) as usize;
        rem /= 10;
        table[1 + i] = (101 + tag_idx, if active { digit } else { 10 });
        table[8 + i] = (201 + tag_idx, usize::from(active));
    }
    let c1 = usize::from(digits >= 4);
    let c2 = usize::from(digits >= 7);
    table[15] = (108, c1);
    table[16] = (208, c1);
    table[17] = (109, c2);
    table[18] = (209, c2);
    table[19] = (900, border_row.unwrap_or(0).min(6));
    table
}

/// Draws CHUNITHM's on-field COMBO / SCORE / BORDER counter using the native `chu_count_*.afb`
/// AcroArts scenes (`chusanApp.exe` `AcroCounterCombo` / `AcroCounterScore` / `AcroCounterBorder`).
pub(crate) fn paint_chunithm_combo(
    fb: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTex,
    models: Option<&ChunithmNoteModels>,
    engine: &GameEngine,
    settings: &UmiguriSettings,
) -> bool {
    let (value, tint) = match settings.field_info {
        FieldInfo::Off => return true,
        FieldInfo::Combo => {
            if engine.summary.combo < 5 {
                return true;
            }
            let s = engine.summary;
            let shimmer = 0.5 + 0.5 * ((engine.anim_time as f32) * std::f32::consts::TAU).sin();
            let combo_tint = if s.miss == 0 && s.attack == 0 && s.justice == 0 {
                [1.0, 0.94 + 0.06 * shimmer, 0.74 + 0.20 * shimmer, 0.96]
            } else if s.miss == 0 && s.attack == 0 {
                [1.0, 0.92, 0.66, 0.95]
            } else if s.miss == 0 {
                [0.84, 0.96, 1.0, 0.95]
            } else {
                [1.0, 1.0, 1.0, 0.94]
            };
            (s.combo.min(99_999) as u32, combo_tint)
        }
        FieldInfo::ScorePlus => {
            return paint_chunithm_score_counter(
                fb,
                playfield,
                engine.display_score_u32(),
                CounterLabel::Score,
                settings.small_field_counter,
            );
        }
        FieldInfo::ScoreMinus => {
            return paint_chunithm_score_counter(
                fb,
                playfield,
                engine.summary.forecast_score,
                CounterLabel::Score,
                settings.small_field_counter,
            );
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
            return paint_chunithm_score_counter(
                fb,
                playfield,
                value,
                CounterLabel::Border(row),
                settings.small_field_counter,
            );
        }
    };

    // Official combo pop curve from `App/data/uvc/chu_mark_number_countup_v10.uvc`
    // (`chu_mark_number_v10`, `_frameNumber = 11` -> 10 frames @ 60fps = 0.1667s;
    // peak at frame 5: `Tz = -4.0` cabinet units, `Sx = 1.1`, `Sz = 1.15`).
    let pop_age = engine.summary.combo_pop_age.max(0.0) as f32;
    let (pop_sx, pop_sz, pop_tz_cab) = if let Some(uvc) = models.and_then(|m| m.uvc_combo_countup.as_deref()) {
        if pop_age < (uvc.frame_count - 1.0).max(1.0) / 60.0 {
            if let Some(sample) = uvc.sample_node_trs_clamped("chu_mark_number_v10", pop_age) {
                let sc = sample.scale.unwrap_or([1.0, 1.0, 1.0]);
                let tr = sample.translation.unwrap_or([0.0, 0.0, 0.0]);
                (sc[0], sc[2], tr[2])
            } else {
                (1.0, 1.0, 0.0)
            }
        } else {
            (1.0, 1.0, 0.0)
        }
    } else if pop_age < 10.0 / 60.0 {
        const TZ: [f32; 11] = [0.0, -0.416, -1.408, -2.592, -3.584, -4.0, -3.584, -2.592, -1.408, -0.416, 0.0];
        const SX: [f32; 11] = [1.0, 1.0104, 1.0352, 1.0648, 1.0896, 1.1, 1.0896, 1.0648, 1.0352, 1.0104, 1.0];
        const SZ: [f32; 11] = [1.0, 1.0156, 1.0528, 1.0972, 1.1344, 1.15, 1.1344, 1.0972, 1.0528, 1.0156, 1.0];
        let f = (pop_age * 60.0).clamp(0.0, 10.0);
        let i0 = (f.floor() as usize).min(9);
        let u = f - i0 as f32;
        (
            SX[i0] + (SX[i0 + 1] - SX[i0]) * u,
            SZ[i0] + (SZ[i0 + 1] - SZ[i0]) * u,
            TZ[i0] + (TZ[i0 + 1] - TZ[i0]) * u,
        )
    } else {
        (1.0, 1.0, 0.0)
    };

    let scene = if settings.small_field_counter {
        playfield.combo_scene_s.as_deref().or(playfield.combo_scene.as_deref())
    } else {
        playfield.combo_scene.as_deref()
    };
    let Some(scene) = scene else {
        return false;
    };
    let tag_motions = combo_counter_tag_motions(value);
    paint_counter_scene(fb, scene, &tag_motions, Some((pop_sx, pop_sz, pop_tz_cab)), tint, 0.0);
    true
}

/// Label drawn above the SCORE / BORDER counter digits.
#[derive(Clone, Copy)]
enum CounterLabel {
    /// `chu_count_score.afb` ("SCORE").
    Score,
    /// `chu_count_border.afb` row (`tag=900` motion `0..=6`).
    Border(usize),
}

/// Draws the on-field SCORE / BORDER counter via the native `chu_count_score[_s].afb` /
/// `chu_count_border[_s].afb` AcroArts scenes.
fn paint_chunithm_score_counter(
    fb: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTex,
    value: u32,
    label: CounterLabel,
    small: bool,
) -> bool {
    let (scene, border_row) = match label {
        CounterLabel::Score => (
            if small {
                playfield.score_scene_s.as_deref().or(playfield.score_scene.as_deref())
            } else {
                playfield.score_scene.as_deref()
            },
            None,
        ),
        CounterLabel::Border(row) => (
            if small {
                playfield.border_scene_s.as_deref().or(playfield.border_scene.as_deref())
            } else {
                playfield.border_scene.as_deref()
            },
            Some(row),
        ),
    };
    let Some(scene) = scene else {
        return false;
    };
    let tag_motions = score_counter_tag_motions(value, border_row);
    paint_counter_scene(fb, scene, &tag_motions, None, [1.0; 4], 0.0);
    true
}

/// Computes the horizontal world-space scale (`sx`) for a CHUNITHM note `.svo` mesh, matching
/// `chusanApp.exe:0xb55490` / `0xb55500`: `scale.x = note_width / ModelTableRecord.base_width`
/// multiplied by Lumina's `16.0` cabinet-to-world factor.
///
/// Retail CHUNITHM `.svo` note meshes are authored in bucketed widths (`05==06`, `07==08`,
/// `09..16==16`, and `ntt_slideend` in `{1..6, 8, 10, 12, 14, 16}`), so scaling by `base_width`
/// keeps every 1..16-lane note strictly inside its lane boundaries.
#[inline]
pub(crate) fn chu_note_scale_x(width: f64, base_width: u32) -> f32 {
    if base_width > 0 {
        16.0 * (width as f32 / base_width as f32)
    } else {
        16.0
    }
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
    wall_pg: f64,
    sprite_id: u8,
    extap_effect_off: bool,
    anim_time: f32,
) -> bool {
    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN) as f32;
    let iw = (width.round() as usize).clamp(1, 16);

    let uvc = match sprite_id {
        7 if !extap_effect_off => models.uvc_extap.as_deref(),
        8.. => models.uvc_damage.as_deref(),
        _ => None,
    };

    let svo_opt = if sprite_id == 7 && extap_effect_off {
        models.extap_noeff(iw).or_else(|| models.ground_cap(sprite_id, iw))
    } else {
        models.ground_cap(sprite_id, iw)
    };
    if let Some((svo, base_width)) = svo_opt {
        let sx = chu_note_scale_x(width, base_width);
        paint_svo_model_at(
            fb,
            svo,
            uvc,
            [cx, 0.8, z],
            [0.0; 3],
            [sx, 16.0, 16.0],
            [1.0; 4],
            anim_time,
            Some(chu_note_z_clip(wall_pg)),
        );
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

/// Exact `chusanApp.exe` AIR arrow Y scale at Lumina's `16x` playfield scale:
/// - Standalone `AirNote` (`0x00c5b573`) and `AirHoldNote` (`0x00c61073`): `1.0` (`16.0`).
/// - `AirSlideNote` (`0x00c6515c..0x00c65185`): `height_to_y(h0) * 0.06420958` (`1 / 15.574`) with no clamp.
fn chunithm_air_arrow_scale_y(height: i32) -> f32 {
    let air_y = chu_air_height_to_y(if height > 0 { height } else { 80 }) as f32;
    (air_y / 15.574).max(0.0)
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
    wall_pg: f64,
    down: bool,
    dir: Direction,
    inverted: bool,
    anim_time: f32,
) -> bool {
    let sy = chunithm_air_arrow_scale_y(height);
    if sy <= 1e-4 {
        // `h0 <= 1.0` (`height <= 16`) produces `scale_y = 0` in `chusanApp.exe:0x00c6515c..0x00c65185`.
        return true;
    }
    let iw = (width.round() as usize).clamp(1, 16);
    let is_tilt = matches!(
        dir,
        Direction::Left
            | Direction::Right
            | Direction::UpLeft
            | Direction::UpRight
            | Direction::DownLeft
            | Direction::DownRight
    );
    let Some((svo, base_width)) = models.air_arrow(down, is_tilt, inverted, iw) else {
        return false;
    };

    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN) as f32;
    // `ntt_airuptilt` leans toward `+X` (right); mirror X for left-leaning arrows.
    let mirror_x = matches!(dir, Direction::Left | Direction::UpLeft | Direction::DownRight);
    let sx = chu_note_scale_x(width, base_width) * if mirror_x { -1.0 } else { 1.0 };
    paint_svo_model_at(
        fb,
        svo,
        models.uvc_airup.as_deref(),
        [cx, 0.0, z],
        [0.0; 3],
        [sx, sy, 16.0],
        [1.0; 4],
        anim_time,
        Some(chu_note_z_clip(wall_pg)),
    );
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` AirAction ground shadow & vertical purple ladder
/// (`ntt_ahsdw_{01..16}.svo` + `ntt_ahsdw.uvc`).
#[expect(clippy::too_many_arguments, reason = "3D air action shadow placement parameters")]
pub(crate) fn draw_chunithm_air_action_shadow(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    wall_pg: f64,
    anim_time: f32,
) -> bool {
    let iw = (width.round() as usize).clamp(1, 16);
    let Some((svo, base_width)) = models.air_action_shadow(iw) else {
        return false;
    };
    let cx = lane_center_x(lane, width) as f32;
    // AirSlide node models (`chusanApp.exe:0x00c6572a`, `0x00c65789`): both sit at
    // `y = (h - 1) * 3.8935 + 0.15`, and the shadow walls are scaled by `y * 0.063597` (`1 / 15.724`).
    let y = chu_air_crush_bar_y(height) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN) as f32;
    let sx = chu_note_scale_x(width, base_width);
    let sy = (y / 15.724).max(0.01);
    paint_svo_model_at(
        fb,
        svo,
        models.uvc_ahsdw.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, sy, 16.0],
        [1.0; 4],
        anim_time,
        Some(chu_note_z_clip(wall_pg)),
    );
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` AirAction step (`ntt_ahact_{01..16}.svo`).
#[expect(clippy::too_many_arguments, reason = "3D air action step placement parameters")]
pub(crate) fn draw_chunithm_air_action(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    wall_pg: f64,
    anim_time: f32,
) -> bool {
    let iw = (width.round() as usize).clamp(1, 16);
    let Some((svo, base_width)) = models.air_action(iw) else {
        return false;
    };
    let cx = lane_center_x(lane, width) as f32;
    let y = chu_air_crush_bar_y(height) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN) as f32;
    let sx = chu_note_scale_x(width, base_width);
    paint_svo_model_at(
        fb,
        svo,
        models.uvc_ahact.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, 16.0, 16.0],
        [1.0; 4],
        anim_time,
        Some(chu_note_z_clip(wall_pg)),
    );
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` AirCrush ladder step (`ntt_airladtop_{01..16}.svo` for head,
/// `ntt_airlad_{01..16}.svo` for interval bars, and `ntt_airladgrd_04.svo` for ground-level `height <= 0`).
#[expect(clippy::too_many_arguments, reason = "3D air crush bar placement parameters")]
pub(crate) fn draw_chunithm_air_crush_bar(
    fb: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    wall_pg: f64,
    is_head: bool,
    anim_time: f32,
) -> bool {
    let iw = (width.round() as usize).clamp(1, 16);
    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHU_FIELD_Z_SPAN) as f32;
    if height <= 0
        && let Some((grd_svo, base_width)) = models.air_crush_ground_bar()
    {
        let sx = chu_note_scale_x(width, base_width);
        paint_svo_model_at(
            fb,
            grd_svo,
            models.uvc_airlad.as_deref(),
            [cx, 1.0, z],
            [0.0; 3],
            [sx, 16.0, 16.0],
            [1.0; 4],
            anim_time,
            Some(chu_note_z_clip(wall_pg)),
        );
        return true;
    }
    let Some((svo, base_width)) = models.air_crush_bar(is_head, iw) else {
        return false;
    };
    let y = chu_air_crush_bar_y(height) as f32;
    let sx = chu_note_scale_x(width, base_width);
    paint_svo_model_at(
        fb,
        svo,
        models.uvc_airlad.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, 16.0, 16.0],
        [1.0; 4],
        anim_time,
        Some(chu_note_z_clip(wall_pg)),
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

/// Renders retail CHUNITHM manual-touch lane keybeams (`KeyBeamManager::update` @ `chusanApp.exe:0x00b5a4d0..0x00b5a647`):
/// `CHU_EF_Tap_KeyBeam_v10.afb` `node[5]` (`tag = 140`, white touch beam) per held lane, suppressed
/// on lanes covered by an active ground HOLD/SLIDE sustain (`0x00b5a610..0x00b5a632`).
pub(crate) fn paint_chunithm_touch_keybeams(
    fb: &mut Framebuffer,
    vfx: &ChunithmVfxPack,
    engine: &GameEngine,
    input: &crate::input::InputState,
) {
    let Some(sc) = &vfx.tap_keybeam else {
        return;
    };
    for lane in 0..16 {
        if (engine.active_ground_long_lanes & (1u16 << lane)) != 0 {
            continue;
        }
        let glow = engine.lane_glows[lane];
        let ramp = if glow.kind == crate::engine::LaneGlowKind::Touch {
            (glow.age as f32 / 0.05).clamp(0.0, 1.0)
        } else if input.lane_held(lane) {
            1.0
        } else {
            continue;
        };
        if ramp <= 0.002 {
            continue;
        }
        let cx = lane_center_x(lane as f64, 1.0) as f32;
        // `CHU_EF_Tap_KeyBeam_v10.afb` `tag=140` has a 3-frame (`0.05s`) fade-in `0 -> 0.588`.
        // Pass `elapsed = 0.0499` (just below the 3-frame wrap boundary) with `looping = true`
        // and modulate alpha via `tint` so it ramps smoothly and stays solid while held.
        paint_vfx_instance_tagged(
            fb,
            sc,
            [cx, 1.5, 0.0],
            [16.0, 16.0, 16.0],
            0.0499,
            [1.0, 1.0, 1.0, ramp],
            true,
            Some(140),
            None,
        );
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
            // `NotesEffectTableRecord[1]` (`Chara`) spawns `EF_Tap_reaction` (`24`) alongside
            // `EF_Chara_Notes` (`22`).
            if let Some(sc) = &vfx.tap_reaction {
                paint_vfx_instance_tagged(fb, sc, [cx, 3.0, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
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
            // `chusanApp.exe:0x00b45339` / `0x00b454e0` / `0x00b47698`: `FlickRight` (`0x0f`)
            // mirrors the flick reaction and bomb horizontally (`scale.x *= -1.0`).
            let flick_scale = if kind == HitEffectKind::FlickRight { [-16.0_f32, 16.0, 16.0] } else { s16 };
            let mut drew = false;
            if let Some(sc) = &vfx.tap_keybeam {
                paint_vfx_instance_tagged(fb, sc, [cx, 1.5, 0.0], keybeam_scale, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.flick_reaction {
                paint_vfx_instance_tagged(fb, sc, [cx, 3.0, 0.0], flick_scale, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(sc) = &vfx.flick_bomb {
                paint_vfx_instance_tagged(fb, sc, [cx, 5.0, 0.0], flick_scale, age_sec, [1.0; 4], false, Some(tag), None);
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
            // `chusanApp.exe:0x00b45202..0x00b45324`: pick smallest bucket `bw >= width` and scale
            // horizontally by `width / bw`.
            if let Some((bw, sc)) = vfx.air_up_bomb_for(width) {
                let sx = 16.0 * (width.clamp(1.0, 16.0) as f32 / f32::from(bw));
                paint_vfx_instance_tagged(fb, sc, [cx, 120.0, 0.0], [sx, 16.0, 16.0], age_sec, [1.0; 4], false, Some(tag), None);
                true
            } else {
                false
            }
        }
        HitEffectKind::AirDown => {
            if let Some((bw, sc)) = vfx.air_down_bomb_for(width) {
                let sx = 16.0 * (width.clamp(1.0, 16.0) as f32 / f32::from(bw));
                paint_vfx_instance_tagged(fb, sc, [cx, 120.0, 0.0], [sx, 16.0, 16.0], age_sec, [1.0; 4], false, Some(tag), None);
                true
            } else {
                false
            }
        }
        HitEffectKind::AirAction => {
            // Exact `chusanApp.exe` (`AirHoldNote:0xc5ef9f..0xc5f01c`, `AirSlideNote:0xc63279..0xc6334c`,
            // `NotesEffectTableRecord[12]`):
            // 1. `EF_Tap_Bomb` (`23`) at `(cx, y_action, 0)` with uniform `16x` scale.
            // 2. `EffectManager::0xb44b80` (`EF_AirHold_Section_*`, tag `100`) at `(cx, y_action, 0)`
            //    with X scale `16 * (width / bw)` (`0x1954210`).
            // 3. `EffectManager::0xb44cb0` (`EF_AirBounce_KeyBeam`, tag `400`) at
            //    `(cx, -15.574 * 16, 0)` with uniform `16x` scale (`0xc1792f1b = -15.574`).
            let y = chu_air_height_to_y(if height > 0 { height } else { 80 }) as f32;
            let mut drew = false;
            if let Some(sc) = &vfx.tap_bomb {
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some((bw, sc)) = vfx.air_hold_section_for(width) {
                let sx = 16.0 * (width.clamp(1.0, 16.0) as f32 / f32::from(bw));
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], [sx, 16.0, 16.0], age_sec, [1.0; 4], false, Some(100), None);
                drew = true;
            }
            if let Some(sc) = &vfx.air_bounce_keybeam
                && age_sec <= sc.duration_sec.max(0.05)
            {
                paint_vfx_instance_tagged(
                    fb,
                    sc,
                    [cx, -15.574 * 16.0, 0.0],
                    s16,
                    age_sec,
                    [1.0; 4],
                    false,
                    Some(400),
                    None,
                );
                drew = true;
            }
            drew
        }
        HitEffectKind::AirActionEnd => {
            // Exact `chusanApp.exe` (`NotesEffectTableRecord[13]` + `0xb44b80` + `0xb44cb0`):
            // `EF_AirBounce_BombFin` (`45`), `EF_AirHold_Section_*` (tag `100`), and
            // `EF_AirBounce_KeyBeam` (tag `400` at `Y = -15.574 * 16`).
            let y = chu_air_height_to_y(if height > 0 { height } else { 80 }) as f32;
            let mut drew = false;
            if let Some(sc) = &vfx.air_bounce_fin {
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some((bw, sc)) = vfx.air_hold_section_for(width) {
                let sx = 16.0 * (width.clamp(1.0, 16.0) as f32 / f32::from(bw));
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], [sx, 16.0, 16.0], age_sec, [1.0; 4], false, Some(100), None);
                drew = true;
            }
            if let Some(sc) = &vfx.air_bounce_keybeam
                && age_sec <= sc.duration_sec.max(0.05)
            {
                paint_vfx_instance_tagged(
                    fb,
                    sc,
                    [cx, -15.574 * 16.0, 0.0],
                    s16,
                    age_sec,
                    [1.0; 4],
                    false,
                    Some(400),
                    None,
                );
                drew = true;
            }
            drew
        }
        HitEffectKind::AirHoldEnd | HitEffectKind::AirSlideTick => {
            // `chusanApp.exe`: `EndNoAction` spawns no end bomb, and `AirSlideNote:0xc6312c`
            // (`NotesEffectTableRecord[11]`) has bomb ID `0` (only `EF_Tap_text` popup).
            true
        }
        HitEffectKind::AirHoldTick => {
            // Exact `chusanApp.exe` (`AirHoldNote:0xc5eebb`, `NotesEffectTableRecord[10]`):
            // `EF_Tap_Bomb` (`23`) at `(cx, y_hold, 0)` with uniform `16x` scale.
            let y = chu_air_height_to_y(if height > 0 { height } else { 80 }) as f32;
            if let Some(sc) = &vfx.tap_bomb {
                paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
            }
            true
        }
        HitEffectKind::AirCrush => {
            // Exact `chusanApp.exe` (`AirLadderNote:0xc4e95f`, `NotesEffectTableRecord[18]` = `60`,
            // `EffectManager::0xb451c0`): `CHU_EF_AirLad_Bombfin_v10.afb` at the step's
            // `(cx, bar_y, 0)` with uniform `[16, 16, 16]` scale (no horizontal width stretch).
            let Some(sc) = &vfx.air_crush_fin else { return false };
            let y = chu_air_crush_bar_y(if height > 0 { height } else { 80 }) as f32;
            paint_vfx_instance_tagged(fb, sc, [cx, y, 0.0], s16, age_sec, [1.0; 4], false, Some(tag), None);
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
/// at the exact `KeyBeamManager::update` (`chusanApp.exe:0x00b59c36..0x00b59d64`) transform:
/// `(0.0, 15.574 * 16.0, 0.0)`, scale `[16, 16, 16]`, `tag = 1000`, `loop = true`.
pub(crate) fn paint_chunithm_air_hold_bar(fb: &mut Framebuffer, vfx: &ChunithmVfxPack, anim_time: f32) {
    if let Some(sc) = &vfx.air_hold_keep {
        paint_vfx_instance_tagged(
            fb,
            sc,
            [0.0, 15.574 * 16.0, 0.0],
            [16.0, 16.0, 16.0],
            anim_time,
            [1.0; 4],
            true,
            Some(1000),
            None,
        );
    }
}

pub(crate) fn paint_chunithm_air_line(
    fb: &mut Framebuffer,
    vfx: &ChunithmVfxPack,
    visibility: f32,
    active: bool,
    air_hand_height: Option<f32>,
    anim_time: f32,
) {
    if visibility <= 0.001 {
        return;
    }
    let Some(sc) = &vfx.air_float else { return };
    // Map standard `c2s` Air height (`80` = `5.0`) to `70 mm` (lowest red IR bar `tag 2000`),
    // scaling proportionally across higher `AirSlide` heights (`55..=230 mm`).
    let ir_height_mm = air_hand_height
        .map(|h| (h * 0.875).round().clamp(55.0, 230.0) as i32)
        .or_else(|| active.then_some(70));
    paint_air_float_scene(fb, sc, visibility, active, ir_height_mm, anim_time);
}

/// Renders one CHUNITHM floating judgment popup using `CHU_EF_Tap_text_v10.afb` /
/// `CHU_EF_Tap_textAirAction_v10.afb` at exact `16.0` scale, driven dynamically by
/// `NotesEffectTableRecord.bin` and `PlayOptionJudgePosTableRecord.bin`.
pub(crate) fn paint_chunithm_judge_popup(
    fb: &mut Framebuffer,
    vfx: &ChunithmVfxPack,
    db: Option<&crate::chunithm_db::ChunithmDatabase>,
    popup: &PopupEvent,
    settings: &UmiguriSettings,
) -> bool {
    if !popup.show_judge {
        return false;
    }
    // Dynamically look up `NotesEffectTableRecord.bin` record ID for this note event (`26` = AirAction text).
    let effect_rec_id: u32 = match popup.effect_kind {
        HitEffectKind::Tap => 0,
        HitEffectKind::ExTap(_) => 1,
        HitEffectKind::HoldSlideTick => 4,
        HitEffectKind::FlickLeft | HitEffectKind::FlickRight => 6,
        HitEffectKind::AirUp => 7,
        HitEffectKind::AirDown => 8,
        HitEffectKind::AirHoldTick => 10,
        HitEffectKind::AirSlideTick => 11,
        HitEffectKind::AirAction => 12,
        HitEffectKind::AirActionEnd => 13,
        HitEffectKind::AirHoldEnd => 14,
        HitEffectKind::Damage => 15,
        HitEffectKind::AirCrush => 18,
    };
    let use_air_text = db
        .and_then(|d| d.notes_effect_uses_air_text(effect_rec_id))
        .unwrap_or(matches!(
            popup.effect_kind,
            HitEffectKind::AirUp | HitEffectKind::AirDown | HitEffectKind::AirAction | HitEffectKind::AirActionEnd
        ));
    let scene = if use_air_text {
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
        chu_air_height_to_y(if popup.height > 0 { popup.height } else { 80 }) as f32 * 0.5
    } else {
        0.0
    };
    let effect_z_off = match popup.effect_kind {
        HitEffectKind::AirUp | HitEffectKind::AirDown => -30.0 * 16.0,
        HitEffectKind::AirHoldTick
        | HitEffectKind::AirSlideTick
        | HitEffectKind::AirAction
        | HitEffectKind::Damage => -40.0 * 16.0,
        _ => 0.0,
    };
    let option_z_off = db.map_or_else(
        || match settings.judge_pos {
            crate::settings::JudgePos::Bottom => 0.0,
            crate::settings::JudgePos::Middle => -40.0 * 16.0,
            crate::settings::JudgePos::Top => -80.0 * 16.0,
            crate::settings::JudgePos::Sky => -100.0 * 16.0,
        },
        |d| d.judge_pos_world_z(settings.judge_pos as usize),
    );
    let z = effect_z_off + option_z_off;
    paint_vfx_instance_tagged(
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

    let hud_fps = settings.chunithm_fps.as_f64();
    let anim_tick = (engine.anim_time * hud_fps).floor() as u64;
    let trophy_has_shimmer = pack
        .catalog
        .find_trophy(active_trophy_id)
        .is_some_and(|t| t.rare_type >= 3);
    let in_intro = engine.playing && engine.current_time < 0.0;
    let in_finish = engine.song_finish_age.is_some();

    let render_pass = |fb: &mut Framebuffer, pass: crate::surfride::hud::HudRenderPass| -> Vec<SurfRideTextSlot> {
        let playfield = pack.playfield_tex();
        let frame_tex = pack.load_frame_tex(&settings.frame_id);
        let nameplate_tex = pack.load_nameplate_tex(&settings.nameplate_id);
        let chara = pack.load_character_tex(&settings.character_id);
        let avatar_acc_owned = pack.load_avatar_accessories(settings.avatar_accessory_ids());
        let avatar_accessories: [Option<(&GpuTexture, bool)>; 7] =
            std::array::from_fn(|i| avatar_acc_owned[i].as_ref().map(|(t, empty)| (t, *empty)));
        let (trophy_tex, trophy_text, trophy_rare_type) = pack.load_trophy(active_trophy_id);
        let skill_entry = pack.catalog.find_skill(&settings.skill_id);
        let skill_crop_idx = skill_entry.and_then(|s| s.crop_idx);
        let skill_name = skill_entry.map_or("", |s| s.name.as_str());
        let skill_detail = skill_entry.map_or("", |s| s.detail_text.as_str());
        let skill_version = skill_entry.map_or(0, |s| s.skill_version);
        let skill_use_limit = skill_entry.is_some_and(|s| s.use_limit);
        let skill_use_num = engine
            .skill_remaining_limit
            .unwrap_or_else(|| skill_entry.map_or(0, |s| s.use_num));
        let hud_difficulty = match meta.difficulty {
            margrete_model::Difficulty::Basic => 0,
            margrete_model::Difficulty::Advanced => 1,
            margrete_model::Difficulty::Expert => 2,
            margrete_model::Difficulty::Master => 3,
            margrete_model::Difficulty::Ultima => 4,
            margrete_model::Difficulty::WorldsEnd => 5,
        };
        let gauge_spec = pack.db.gauge_spec(settings.gauge_set_id, hud_difficulty);
        let chart_key = crate::profile::ChunithmProfile::chart_key(title, hud_difficulty, &meta.level);
        let chart_const = pack
            .catalog
            .music
            .iter()
            .find(|m| m.title.eq_ignore_ascii_case(title))
            .and_then(|m| m.fumens.iter().find(|f| f.difficulty == meta.difficulty))
            .map_or_else(
                || crate::profile::ChunithmProfile::estimate_chart_constant(&meta.level),
                |f| f.chart_constant,
            );
        let fallback_rating = f32::from(settings.player_rating_x100) / 100.0;
        let result_delta = if engine.result_ready_age.is_some() {
            crate::profile::global_profile().lock().ok().map(|prof| {
                prof.preview_result(
                    Some(pack.db.as_ref()),
                    &chart_key,
                    chart_const,
                    score,
                    engine.summary.is_full_combo(),
                    engine.summary.is_all_justice(),
                    engine.summary.is_all_justice() && engine.summary.justice == 0,
                    fallback_rating,
                )
            })
        } else {
            None
        };
        let fast_late_detail = [
            engine.summary.fast_a as u32,
            engine.summary.fast_j as u32,
            engine.summary.fast_jc as u32,
            engine.summary.late_jc as u32,
            engine.summary.late_j as u32,
            engine.summary.late_a as u32,
        ];
        let note_type_accuracy: [Option<f32>; 5] = std::array::from_fn(|i| engine.summary.note_type_accuracy(i));
        let note_type_counts: [[u32; 4]; 5] = std::array::from_fn(|i| {
            [
                engine.summary.by_note_type[i][0] as u32,
                engine.summary.by_note_type[i][1] as u32,
                engine.summary.by_note_type[i][2] as u32,
                engine.summary.by_note_type[i][3] as u32,
            ]
        });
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
            current_combo: engine.summary.combo as u32,
            max_combo: engine.summary.max_combo as u32,
            total_notes: engine.summary.total_notes as u32,
            score,
            justice_critical: engine.summary.justice_critical as u32,
            justice: engine.summary.justice as u32,
            attack: engine.summary.attack as u32,
            miss: engine.summary.miss as u32,
            gauge_blocks,
            gauge_clear_blocks: gauge_spec.clear_blocks,
            gauge_max_blocks: gauge_spec.max_blocks,
            track_failed: engine.track_failed,
            skill_bonus_gauge_points: engine.skill_bonus_gauge_points as f32,
            db: Some(pack.db.as_ref()),
            result_delta,
            result_page: settings.result_page,
            fast_late_detail,
            note_type_accuracy,
            note_type_counts,
            avatar_accessories,
            player_name: &settings.player_name,
            player_team: &settings.player_team,
            player_level: u32::from(settings.player_level),
            player_rating: fallback_rating,
            player_overpower: (f64::from(settings.player_overpower_x100) / 100.0) as f32,
            player_overpower_pct: f32::from(settings.player_overpower_pct_x100) / 100.0,
            trophy_text: &trophy_text,
            trophy_rare_type,
            skill_crop_idx,
            skill_name,
            skill_detail,
            skill_version,
            skill_use_limit,
            skill_use_num,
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
            result_ready_age: engine.result_ready_age.map(|a| a as f32),
            last_hit_age: engine.last_hit_age as f32,
            last_miss_age: engine.last_miss_age as f32,
        };

        let viewport = [0.0, 0.0, fb.width as f32, fb.height as f32];
        hud.render_pass(fb, viewport, &state, pass)
    };

    if in_intro || in_finish {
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
            engine.summary.combo.hash(&mut h);
            engine.summary.max_combo.hash(&mut h);
            engine.summary.total_notes.hash(&mut h);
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
            settings.player_overpower_x100.hash(&mut h);
            settings.player_overpower_pct_x100.hash(&mut h);
            active_trophy_id.hash(&mut h);
            settings.frame_id.hash(&mut h);
            settings.nameplate_id.hash(&mut h);
            settings.character_id.hash(&mut h);
            settings.skill_id.hash(&mut h);
            settings.gauge_set_id.hash(&mut h);
            settings.result_page.hash(&mut h);
            engine.skill_remaining_limit.hash(&mut h);
            engine.track_failed.hash(&mut h);
            for acc_id in settings.avatar_accessory_ids() {
                acc_id.hash(&mut h);
            }
            settings.skip_entry_anim.hash(&mut h);
            settings.show_avatar.hash(&mut h);
            settings.show_result_overlay.hash(&mut h);
            settings.chunithm_fps.as_u32().hash(&mut h);
            engine.playing.hash(&mut h);
            anim_tick.hash(&mut h);
            if in_intro {
                ((engine.current_time * hud_fps).floor() as i64).hash(&mut h);
            }
            engine.song_finish_age.map(|a| (a * hud_fps).floor() as u64).hash(&mut h);
            engine.result_ready_age.map(|a| (a * hud_fps).floor() as u64).hash(&mut h);
            fb.jacket_key.hash(&mut h);
            h.finish().max(1)
        };
        let slots = fb.render_and_composite_surfride_hud(hud_key, |fb| {
            render_pass(fb, crate::surfride::hud::HudRenderPass::All)
        });
        return Some(slots);
    }

    // Normal gameplay: split event-driven top/character HUD (`cacheable = true` in GPU VRAM) from
    // per-frame animated layers (`L_Playing_Avatar`, rating aura shimmer, trophy shimmer).
    let static_key = {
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
        settings.player_overpower_x100.hash(&mut h);
        settings.player_overpower_pct_x100.hash(&mut h);
        active_trophy_id.hash(&mut h);
        settings.frame_id.hash(&mut h);
        settings.nameplate_id.hash(&mut h);
        settings.character_id.hash(&mut h);
        settings.skill_id.hash(&mut h);
        settings.gauge_set_id.hash(&mut h);
        engine.skill_remaining_limit.hash(&mut h);
        engine.track_failed.hash(&mut h);
        if engine.last_gauge_stock_age < 0.5 {
            engine.last_gauge_stock_idx.hash(&mut h);
            ((engine.last_gauge_stock_age * 60.0).floor() as u32).hash(&mut h);
        }
        if let Some(a) = engine.clear_reached_age
            && a < 1.25
        {
            ((a * 60.0).floor() as u32).hash(&mut h);
        }
        fb.jacket_key.hash(&mut h);
        h.finish().max(1)
    };

    let has_live_layer =
        settings.show_avatar || settings.player_rating_x100 >= 1325 || trophy_has_shimmer;
    let live_key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        fb.width.hash(&mut h);
        fb.height.hash(&mut h);
        settings.show_avatar.hash(&mut h);
        for acc_id in settings.avatar_accessory_ids() {
            acc_id.hash(&mut h);
        }
        settings.player_rating_x100.hash(&mut h);
        trophy_has_shimmer.hash(&mut h);
        if has_live_layer {
            anim_tick.hash(&mut h);
            engine.playing.hash(&mut h);
            engine.summary.combo.hash(&mut h);
            engine.summary.total_notes.hash(&mut h);
            engine.summary.miss.hash(&mut h);
            if engine.summary.miss > 0 && engine.last_miss_age < 1.5 {
                ((engine.last_miss_age * 60.0).floor() as u32).hash(&mut h);
            }
            if settings.player_rating_x100 >= 1325 {
                settings.player_name.hash(&mut h);
                settings.player_team.hash(&mut h);
                settings.player_level.hash(&mut h);
                active_trophy_id.hash(&mut h);
                settings.nameplate_id.hash(&mut h);
                settings.character_id.hash(&mut h);
            }
        }
        h.finish().max(1)
    };

    let slots = fb.render_and_composite_surfride_hud_split(
        static_key,
        live_key,
        |fb| render_pass(fb, crate::surfride::hud::HudRenderPass::StaticGameplay),
        |fb| {
            if has_live_layer {
                render_pass(fb, crate::surfride::hud::HudRenderPass::LiveGameplay)
            } else {
                Vec::new()
            }
        },
    );
    Some(slots)
}

/// Paints all [`SurfRideTextSlot`]s emitted by SurfRide layers onto the GPUI `window`, honoring
/// [`crate::surfride::SrdFontParam`] outlines, drop shadows, weights, point sizes, and scroll speeds.
#[expect(clippy::too_many_arguments, reason = "GPUI text painting context")]
pub fn paint_surfride_text_slots(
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
    let scene_to_px_x = f32::from(bounds.size.width) / 1920.0;
    let scene_to_px_y = f32::from(bounds.size.height) / 1080.0;

    for slot in slots {
        if slot.text.is_empty() || slot.rendered_by_rfo {
            continue;
        }
        let x = ox + slot.rect[0] * sx;
        let y = oy + slot.rect[1] * sy;
        let w = (slot.rect[2] * sx).max(8.0);
        let raw_h = slot.rect[3] * sy;
        let h = raw_h.max(8.0);
        let fp = slot.font_param.as_ref();

        // Pick authentic per-slot styling (music title/artist, player name, team, trophy, skills)
        // while honoring `FontParamData` point size, weight, outline, shadow, and marquee speed.
        let (base_font_size, color, base_weight, use_marquee, default_shadow) = match slot.cast_name.as_str() {
            "T_music_title" => (
                (raw_h * 0.78).clamp(8.0, 28.0),
                rgba_to_hsla([0.08, 0.08, 0.12, slot.color[3]]),
                FontWeight::BOLD,
                true,
                false,
            ),
            "T_music_artist" => (
                (raw_h * 0.78).clamp(6.0, 20.0),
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
            "TXT_skill_name" => (
                (h * 0.72).clamp(10.0, 24.0),
                rgba_to_hsla([1.0, 0.984, 0.902, slot.color[3]]),
                FontWeight::BOLD,
                true,
                true,
            ),
            "TXT_skill_detail" => (
                (h * 0.40).clamp(8.0, 18.0),
                rgba_to_hsla([0.173, 0.251, 0.337, slot.color[3]]),
                FontWeight::BOLD,
                false,
                false,
            ),
            _ => {
                let fp_size = fp
                    .filter(|p| p.point_size[1] > 1.0)
                    .map_or((h * 0.74).clamp(8.0, 28.0), |p| {
                        (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(0.5, 2.0)).clamp(8.0, h.max(28.0))
                    });
                (fp_size, rgba_to_hsla(slot.color), FontWeight::BOLD, false, false)
            }
        };

        let weight = if fp.is_some_and(|p| p.bold) {
            FontWeight::EXTRA_BOLD
        } else {
            base_weight
        };
        let font_size = base_font_size;

        let shadow_spec = if let Some(p) = fp.filter(|p| p.display_shadow) {
            let mut dx = p.shadow_offset[0] * scene_to_px_x;
            let mut dy = p.shadow_offset[1] * scene_to_px_y;
            if dx.abs() < 0.25 && dy.abs() < 0.25 {
                dx = 1.25;
                dy = 1.25;
            }
            let sc = [
                p.shadow_color[0],
                p.shadow_color[1],
                p.shadow_color[2],
                p.shadow_color[3] * slot.color[3],
            ];
            Some((dx, dy, rgba_to_hsla(sc)))
        } else if default_shadow {
            Some((1.0, 1.0, rgba_to_hsla([0.0, 0.0, 0.0, slot.color[3] * 0.78])))
        } else {
            None
        };

        let outline_spec = fp.filter(|p| p.outline > 0.05).map(|p| {
            let r = (p.outline * scene_to_px_y).clamp(0.75, 4.0);
            let oc = [
                p.outline_color[0],
                p.outline_color[1],
                p.outline_color[2],
                p.outline_color[3] * slot.color[3],
            ];
            (r, rgba_to_hsla(oc))
        });

        let marquee_speed = fp
            .filter(|p| p.scroll_speed > 0.5)
            .map_or(40.0, |p| p.scroll_speed)
            * slot.cast_scale[0].max(0.05);
        let use_marquee = use_marquee || fp.is_some_and(|p| p.no_wrap_put_mode == 4);

        let clip = Bounds::new(point(px(x), px(y - 0.5 * h)), size(px(w), px(h * 2.0)));
        let is_rich = slot.cast_name == "TXT_skill_detail" || slot.text.contains("$n") || slot.text.contains("$c");
        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
            if is_rich {
                let base_rgba = if slot.cast_name == "TXT_skill_detail" {
                    [0.173, 0.251, 0.337, slot.color[3]]
                } else {
                    slot.color
                };
                let parsed = parse_chunithm_rich_text(&slot.text, base_rgba);
                if parsed.is_empty() {
                    return;
                }
                let line_count = parsed.len().max(1) as f32;
                let max_line_font = (h / (line_count * 1.22)).clamp(6.5, 22.0);
                let rich_font_size = fp
                    .filter(|p| p.point_size[1] > 1.0)
                    .map_or(font_size, |p| (p.point_size[1] * scene_to_px_y * slot.font_scale.clamp(0.5, 2.0)).clamp(6.5, 24.0))
                    .min(max_line_font);
                let paint_rich = |dx: f32, dy: f32, override_col: Option<Hsla>, window: &mut Window, cx: &mut App| {
                    paint_rich_surfride_text(
                        window,
                        cx,
                        x + dx,
                        y + dy,
                        w,
                        h,
                        slot.align,
                        &parsed,
                        rich_font_size,
                        weight,
                        override_col,
                    );
                };
                if let Some((dx, dy, sh)) = shadow_spec {
                    paint_rich(dx, dy, Some(sh), window, cx);
                }
                if let Some((r, oc)) = outline_spec {
                    const DIRS: [(f32, f32); 8] = [
                        (-1.0, 0.0),
                        (1.0, 0.0),
                        (0.0, -1.0),
                        (0.0, 1.0),
                        (-0.707, -0.707),
                        (0.707, -0.707),
                        (-0.707, 0.707),
                        (0.707, 0.707),
                    ];
                    for (ox_dir, oy_dir) in DIRS {
                        paint_rich(ox_dir * r, oy_dir * r, Some(oc), window, cx);
                    }
                }
                paint_rich(0.0, 0.0, None, window, cx);
                return;
            }
            let box_h = if slot.cast_name == "T_music_artist" { raw_h } else { h };
            let text_y = match slot.valign {
                TextSlotVAlign::Top => y,
                TextSlotVAlign::Middle => y + (box_h - font_size * 1.05).max(0.0) * 0.5,
                TextSlotVAlign::Bottom => y + (box_h - font_size * 1.12).max(0.0),
            };
            let paint_one = |dx: f32, dy: f32, c: Hsla, text_cache: &mut HudTextCache, window: &mut Window, cx: &mut App| {
                if use_marquee {
                    paint_marquee_text(
                        text_cache,
                        window,
                        cx,
                        point(px(x + dx), px(text_y + dy)),
                        w,
                        marquee_speed,
                        anim_time,
                        &slot.text,
                        font_size,
                        c,
                        weight,
                    );
                } else {
                    match slot.align {
                        TextSlotAlign::Center => paint_centered_text(
                            text_cache,
                            window,
                            cx,
                            point(px(x + w * 0.5 + dx), px(y + h * 0.5 + dy)),
                            &slot.text,
                            font_size,
                            c,
                            weight,
                        ),
                        TextSlotAlign::Right => paint_right_text(
                            text_cache,
                            window,
                            cx,
                            point(px(x + w + dx), px(text_y + dy)),
                            &slot.text,
                            font_size,
                            c,
                            weight,
                        ),
                        TextSlotAlign::Left => paint_left_text(
                            text_cache,
                            window,
                            cx,
                            point(px(x + dx), px(text_y + dy)),
                            &slot.text,
                            font_size,
                            c,
                            weight,
                        ),
                    }
                }
            };

            if let Some((dx, dy, sh)) = shadow_spec {
                paint_one(dx, dy, sh, text_cache, window, cx);
            }
            if let Some((r, oc)) = outline_spec {
                const DIRS: [(f32, f32); 8] = [
                    (-1.0, 0.0),
                    (1.0, 0.0),
                    (0.0, -1.0),
                    (0.0, 1.0),
                    (-0.707, -0.707),
                    (0.707, -0.707),
                    (-0.707, 0.707),
                    (0.707, 0.707),
                ];
                for (ox_dir, oy_dir) in DIRS {
                    paint_one(ox_dir * r, oy_dir * r, oc, text_cache, window, cx);
                }
            }
            paint_one(0.0, 0.0, color, text_cache, window, cx);
        });
    }
}

fn rgba_to_hsla(c: [f32; 4]) -> Hsla {
    gpui::Rgba { r: c[0].clamp(0.0, 1.0), g: c[1].clamp(0.0, 1.0), b: c[2].clamp(0.0, 1.0), a: c[3].clamp(0.0, 1.0) }
        .into()
}

fn ui_rich_font(weight: FontWeight) -> Font {
    Font { weight, ..font(".SystemUIFont") }
}

/// One parsed line of CHUNITHM rich text (`$n` line breaks + `$c[RRGGBBAA]...$c` inline colors).
#[derive(Debug, Clone, PartialEq)]
struct RichTextLine {
    text: String,
    /// `(byte_len, rgba)` runs covering `text.len()`.
    runs: Vec<(usize, [f32; 4])>,
}

/// Parses CHUNITHM rich markup (`$n` newline, `$c[RRGGBBAA]` or `$c[RRGGBB]` color push, `$c`
/// color reset) into lines of colored spans.
fn parse_chunithm_rich_text(raw: &str, base_color: [f32; 4]) -> Vec<RichTextLine> {
    let mut lines: Vec<RichTextLine> = Vec::new();
    let mut cur_text = String::new();
    let mut cur_runs: Vec<(usize, [f32; 4])> = Vec::new();
    let mut active_color = base_color;
    let bytes = raw.as_bytes();
    let mut i = 0usize;

    let push_chunk = |text: &mut String, runs: &mut Vec<(usize, [f32; 4])>, chunk: &str, col: [f32; 4]| {
        if chunk.is_empty() {
            return;
        }
        text.push_str(chunk);
        if let Some((last_len, last_col)) = runs.last_mut()
            && last_col.map(f32::to_bits) == col.map(f32::to_bits)
        {
            *last_len += chunk.len();
        } else {
            runs.push((chunk.len(), col));
        }
    };

    let flush_line = |lines: &mut Vec<RichTextLine>, text: &mut String, runs: &mut Vec<(usize, [f32; 4])>| {
        lines.push(RichTextLine { text: std::mem::take(text), runs: std::mem::take(runs) });
    };

    let mut plain_start = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            push_chunk(&mut cur_text, &mut cur_runs, &raw[plain_start..i], active_color);
            flush_line(&mut lines, &mut cur_text, &mut cur_runs);
            i += 1;
            plain_start = i;
        } else if bytes[i] == b'$' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'n' | b'N' => {
                    push_chunk(&mut cur_text, &mut cur_runs, &raw[plain_start..i], active_color);
                    flush_line(&mut lines, &mut cur_text, &mut cur_runs);
                    i += 2;
                    plain_start = i;
                }
                b'c' | b'C' => {
                    push_chunk(&mut cur_text, &mut cur_runs, &raw[plain_start..i], active_color);
                    if i + 2 < bytes.len()
                        && bytes[i + 2] == b'['
                        && let Some(close_rel) = raw[i + 3..].find(']')
                    {
                        let hex = &raw[i + 3..i + 3 + close_rel];
                        if let Some(parsed_col) = parse_hex_color(hex, base_color[3]) {
                            active_color = parsed_col;
                        }
                        i = i + 3 + close_rel + 1;
                        plain_start = i;
                        continue;
                    }
                    active_color = base_color;
                    i += 2;
                    plain_start = i;
                }
                _ => {
                    i += 1;
                }
            }
        } else {
            i += 1;
        }
    }
    if plain_start < bytes.len() {
        push_chunk(&mut cur_text, &mut cur_runs, &raw[plain_start..], active_color);
    }
    if !cur_text.is_empty() || !lines.is_empty() {
        flush_line(&mut lines, &mut cur_text, &mut cur_runs);
    }
    lines.retain(|l| !l.text.is_empty());
    lines
}

fn parse_hex_color(hex: &str, parent_alpha: f32) -> Option<[f32; 4]> {
    let h = hex.trim();
    if h.len() != 6 && h.len() != 8 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    let a = if h.len() == 8 { u8::from_str_radix(&h[6..8], 16).ok()? } else { 255 };
    Some([
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        (f32::from(a) / 255.0) * parent_alpha.clamp(0.0, 1.0),
    ])
}

#[expect(clippy::too_many_arguments, reason = "multi-run GPUI rich text painter")]
fn paint_rich_surfride_text(
    window: &mut Window,
    cx: &mut App,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    align: TextSlotAlign,
    lines: &[RichTextLine],
    font_size: f32,
    weight: FontWeight,
    override_color: Option<Hsla>,
) {
    let fnt = ui_rich_font(weight);
    let shape_all = |sz: f32, window: &mut Window| {
        lines
            .iter()
            .map(|line| {
                let runs: Vec<TextRun> = line
                    .runs
                    .iter()
                    .map(|&(len, col)| TextRun {
                        len,
                        font: fnt.clone(),
                        color: override_color.unwrap_or_else(|| rgba_to_hsla(col)),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    })
                    .collect();
                window.text_system().shape_line(SharedString::from(line.text.clone()), px(sz), &runs, None)
            })
            .collect::<Vec<_>>()
    };

    let mut effective_size = font_size;
    let mut shaped_lines = shape_all(effective_size, window);
    let max_line_w = shaped_lines
        .iter()
        .map(|s| f32::from(s.width))
        .fold(0.0_f32, f32::max);
    if max_line_w > w && w > 1.0 {
        effective_size = (effective_size * (w / max_line_w)).clamp(6.0, effective_size);
        shaped_lines = shape_all(effective_size, window);
    }

    let line_h = effective_size * 1.22;
    let total_h = line_h * shaped_lines.len() as f32;
    let start_y = y + (h - total_h).max(0.0) * 0.5;
    for (idx, shaped) in shaped_lines.iter().enumerate() {
        let line_x = match align {
            TextSlotAlign::Center => x + (w - f32::from(shaped.width)) * 0.5,
            TextSlotAlign::Right => x + w - f32::from(shaped.width),
            TextSlotAlign::Left => x,
        };
        let line_y = start_y + idx as f32 * line_h;
        let _ = shaped.paint(point(px(line_x), px(line_y)), px(line_h), TextAlign::Left, None, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_chunithm_skill_rich_text_colors_and_newlines() {
        let base = [0.2, 0.3, 0.4, 0.5];
        let raw = "ゲージ上昇UP $c[0000FFFF](230.00%)$c$nMISS判定10回で強制終了";
        let lines = parse_chunithm_rich_text(raw, base);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "ゲージ上昇UP (230.00%)");
        assert_eq!(lines[0].runs.len(), 2);
        assert_eq!(lines[0].runs[0].1, base);
        assert_eq!(lines[0].runs[1].1, [0.0, 0.0, 1.0, 0.5]);
        assert_eq!(lines[1].text, "MISS判定10回で強制終了");
        assert_eq!(lines[1].runs.len(), 1);
        assert_eq!(lines[1].runs[0].1, base);
    }

    #[test]
    fn skip_entry_anim_disables_pre_chart_intro() {
        let mut settings = UmiguriSettings::default();
        settings.skin_mode = crate::settings::SkinMode::ChunithmData;
        settings.chunithm_data_dir = "/home/polaris/Documents/Chunithm Mate Plus".into();
        settings.skip_entry_anim = true;
        assert_eq!(pre_chart_intro_secs(&settings), 0.0);
    }

    #[test]
    fn chunithm_air_arrow_scale_y_matches_exe_without_clamping() {
        assert!((chunithm_air_arrow_scale_y(0) - 16.0).abs() < 1e-4);
        assert!((chunithm_air_arrow_scale_y(80) - 16.0).abs() < 1e-4);
        assert_eq!(chunithm_air_arrow_scale_y(16), 0.0);
        assert!((chunithm_air_arrow_scale_y(32) - 4.0).abs() < 1e-4);
        assert!((chunithm_air_arrow_scale_y(238) - 55.5).abs() < 1e-3);
        assert!((chunithm_air_arrow_scale_y(784) - 192.0).abs() < 1e-3);
    }
}
