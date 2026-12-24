//! Judgment popups over the lanes.

use chunithm_gameplay::{GameEngine, Judgment, PopupEvent, TimingDetail};
use crate::assets::UmiguriAssets;
use crate::ground_hit_effects::{EFFECT_FRAME_RATE, STEEP_SLANT_DEPTH, STEEP_SLANT_HEIGHT};
use lumina_graphics::camera::lane_left_x;
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, Vertex};
use lumina_play_settings::PlaySettings;

/// Rectangles `[x, y, width, height]` of the AIR words in the judge answer atlas; `FAST` and `LATE` alone are the words without a judgment.
mod air_word {
    pub const JUSTICE_CRITICAL: [f32; 4] = [560.0, 272.0, 176.0, 146.0];
    pub const JUSTICE_CRITICAL_LATE: [f32; 4] = [392.0, 669.0, 176.0, 146.0];
    pub const JUSTICE_CRITICAL_FAST: [f32; 4] = [584.0, 596.0, 176.0, 146.0];
    pub const JUSTICE: [f32; 4] = [200.0, 831.0, 176.0, 146.0];
    pub const JUSTICE_LATE: [f32; 4] = [8.0, 669.0, 176.0, 146.0];
    pub const JUSTICE_FAST: [f32; 4] = [200.0, 669.0, 176.0, 146.0];
    pub const ATTACK: [f32; 4] = [836.0, 170.0, 176.0, 146.0];
    pub const ATTACK_LATE: [f32; 4] = [836.0, 8.0, 176.0, 146.0];
    pub const ATTACK_FAST: [f32; 4] = [560.0, 434.0, 176.0, 146.0];
    pub const MISS: [f32; 4] = [8.0, 831.0, 176.0, 146.0];
    pub const LATE: [f32; 4] = [392.0, 831.0, 176.0, 146.0];
    pub const FAST: [f32; 4] = [584.0, 758.0, 176.0, 146.0];
}

/// Rectangles `[x, y, width, height]` of the ground words in the judge answer atlas; `FAST` and `LATE` alone are the words without a judgment.
mod ground_word {
    pub const JUSTICE_CRITICAL: [f32; 4] = [8.0, 405.0, 260.0, 116.0];
    pub const JUSTICE_CRITICAL_LATE: [f32; 4] = [284.0, 140.0, 260.0, 116.0];
    pub const JUSTICE_CRITICAL_FAST: [f32; 4] = [284.0, 272.0, 260.0, 117.0];
    pub const JUSTICE: [f32; 4] = [284.0, 405.0, 260.0, 116.0];
    pub const JUSTICE_LATE: [f32; 4] = [8.0, 272.0, 260.0, 116.0];
    pub const JUSTICE_FAST: [f32; 4] = [284.0, 8.0, 260.0, 116.0];
    pub const ATTACK: [f32; 4] = [8.0, 8.0, 260.0, 116.0];
    pub const ATTACK_LATE: [f32; 4] = [560.0, 8.0, 260.0, 116.0];
    pub const ATTACK_FAST: [f32; 4] = [560.0, 140.0, 260.0, 116.0];
    pub const MISS: [f32; 4] = [8.0, 140.0, 260.0, 116.0];
    pub const LATE: [f32; 4] = [8.0, 537.0, 260.0, 116.0];
    pub const FAST: [f32; 4] = [284.0, 537.0, 260.0, 116.0];
}

pub(crate) fn judge_answer_rectangle(j: Judgment, detail: TimingDetail, show_judge: bool, show_fl: bool, is_air: bool) -> Option<[f32; 4]> {
    let fl = if show_fl { detail } else { TimingDetail::Exact };
    if is_air {
        Some(match (show_judge, j, fl) {
            (true, Judgment::JusticeCritical, TimingDetail::Exact) => air_word::JUSTICE_CRITICAL,
            (true, Judgment::JusticeCritical, TimingDetail::Late) => air_word::JUSTICE_CRITICAL_LATE,
            (true, Judgment::JusticeCritical, TimingDetail::Fast) => air_word::JUSTICE_CRITICAL_FAST,
            (true, Judgment::Justice, TimingDetail::Exact) => air_word::JUSTICE,
            (true, Judgment::Justice, TimingDetail::Late) => air_word::JUSTICE_LATE,
            (true, Judgment::Justice, TimingDetail::Fast) => air_word::JUSTICE_FAST,
            (true, Judgment::Attack, TimingDetail::Exact) => air_word::ATTACK,
            (true, Judgment::Attack, TimingDetail::Late) => air_word::ATTACK_LATE,
            (true, Judgment::Attack, TimingDetail::Fast) => air_word::ATTACK_FAST,
            (true, Judgment::Miss, _) => air_word::MISS,
            (false, _, TimingDetail::Late) => air_word::LATE,
            (false, _, TimingDetail::Fast) => air_word::FAST,
            (false, _, TimingDetail::Exact) => return None,
        })
    } else {
        Some(match (show_judge, j, fl) {
            (true, Judgment::JusticeCritical, TimingDetail::Exact) => ground_word::JUSTICE_CRITICAL,
            (true, Judgment::JusticeCritical, TimingDetail::Late) => ground_word::JUSTICE_CRITICAL_LATE,
            (true, Judgment::JusticeCritical, TimingDetail::Fast) => ground_word::JUSTICE_CRITICAL_FAST,
            (true, Judgment::Justice, TimingDetail::Exact) => ground_word::JUSTICE,
            (true, Judgment::Justice, TimingDetail::Late) => ground_word::JUSTICE_LATE,
            (true, Judgment::Justice, TimingDetail::Fast) => ground_word::JUSTICE_FAST,
            (true, Judgment::Attack, TimingDetail::Exact) => ground_word::ATTACK,
            (true, Judgment::Attack, TimingDetail::Late) => ground_word::ATTACK_LATE,
            (true, Judgment::Attack, TimingDetail::Fast) => ground_word::ATTACK_FAST,
            (true, Judgment::Miss, _) => ground_word::MISS,
            (false, _, TimingDetail::Late) => ground_word::LATE,
            (false, _, TimingDetail::Fast) => ground_word::FAST,
            (false, _, TimingDetail::Exact) => return None,
        })
    }
}

pub(crate) fn ease_circ_out(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0) - 1.0;
    (1.0 - u * u).max(0.0).sqrt()
}

pub(crate) fn paint_judge_popups(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    engine: &GameEngine,
    settings: &PlaySettings,
) {
    for (air, behind) in [(true, true), (false, true), (true, false), (false, false)] {
        for p in engine.popups.iter().filter(|p| p.is_air == air && p.behind == behind) {
            paint_judge_popup(framebuffer, assets, p, settings);
        }
    }
}

/// Width and height of the judge answer atlas in texels.
const ANSWER_ATLAS_SIZE: f32 = 1024.0;

/// Life of a popup in frames.
const POPUP_FRAMES: f32 = 30.0;

/// World height of an AIR note at [`AIR_SCALE_MODEL_HEIGHT`] (`E0`).
const AIR_SCALE_HEIGHT: f32 = 466.0;

/// Model height that [`AIR_SCALE_HEIGHT`] belongs to (`G0 = 16`, and `G0 = height / 10`).
const AIR_SCALE_MODEL_HEIGHT: f32 = 160.0;

/// Size and motion of the popup of an AIR note, in world units and frames.
mod air_popup {
    pub const WIDTH: f32 = 158.4;
    pub const HEIGHT: f32 = 131.069;
    pub const HEIGHT_SCALE: f32 = 0.85;
    pub const START_Y: f32 = 123.0;
    pub const RISE_DISTANCE: f32 = 120.0;
    pub const RISE_FRAMES: f32 = 8.0;
    /// Height the popup rests at between the rise and the leave.
    pub const REST_Y: f32 = 243.0;
    /// Frame the popup starts to rise again.
    pub const LEAVE_START_FRAME: f32 = 19.0;
    pub const LEAVE_FRAMES: f32 = 10.0;
    pub const LEAVE_DISTANCE: f32 = 80.0;
    pub const FADE_IN_FRAMES: f32 = 10.0;
    pub const FADE_OUT_START_FRAME: f32 = 21.0;
    pub const FADE_OUT_FRAMES: f32 = 8.0;
    /// Distance behind the judge position.
    pub const DEPTH: f32 = 160.0;
    /// Extra distance of the popups drawn behind the regular ones.
    pub const BEHIND_DEPTH: f32 = 120.0;
}

/// Size and motion of the popup of a ground note, in world units and frames.
mod ground_popup {
    pub const WIDTH: f32 = 175.5;
    pub const HEIGHT: f32 = 78.3;
    pub const HEIGHT_SCALE: f32 = 0.85;
    pub const START_Y: f32 = 120.0;
    pub const RISE_DISTANCE: f32 = 113.0;
    pub const FADE_IN_FRAMES: f32 = 20.0;
    pub const FADE_OUT_FRAMES: f32 = 9.0;
    /// Extra distance of the popups drawn behind the regular ones.
    pub const BEHIND_DEPTH: f32 = 280.0;
}

pub(crate) fn paint_judge_popup(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, popup: &PopupEvent, settings: &PlaySettings) {
    let frame = (popup.age * EFFECT_FRAME_RATE) as f32;
    if frame >= POPUP_FRAMES {
        return;
    }
    let Some([px, py, pw, ph]) =
        judge_answer_rectangle(popup.judgment, popup.detail, popup.show_judge, popup.show_fast_late, popup.is_air)
    else {
        return;
    };
    let base_z = settings.judge_position.world_z() as f32;
    let x = lane_left_x(popup.lane_center) as f32;
    // `(E0 * G0 / 16) * 0.5`, with `G0 = height / 10`.
    let h_offset = AIR_SCALE_HEIGHT * (popup.height as f32 / AIR_SCALE_MODEL_HEIGHT) * 0.5;
    let (w_half, h_half, y_center, alpha, z_offset) = if popup.is_air {
        let y_position = if frame <= air_popup::RISE_FRAMES {
            air_popup::START_Y + air_popup::RISE_DISTANCE * ease_circ_out(frame / air_popup::RISE_FRAMES)
        } else if frame >= air_popup::LEAVE_START_FRAME {
            let u = ((frame - air_popup::LEAVE_START_FRAME) / air_popup::LEAVE_FRAMES).clamp(0.0, 1.0);
            air_popup::REST_Y + air_popup::LEAVE_DISTANCE * (1.0 - (1.0 - u).powi(2))
        } else {
            air_popup::REST_Y
        } + h_offset;
        let fade = if frame <= air_popup::FADE_IN_FRAMES {
            ease_circ_out(frame / air_popup::FADE_IN_FRAMES)
        } else if frame >= air_popup::FADE_OUT_START_FRAME {
            let u = (frame - air_popup::FADE_OUT_START_FRAME) / air_popup::FADE_OUT_FRAMES;
            1.0 - (1.0 - (1.0 - u).powi(3))
        } else {
            1.0
        };
        let behind = if popup.behind { air_popup::BEHIND_DEPTH } else { 0.0 };
        let depth = -air_popup::DEPTH - behind + base_z;
        (air_popup::WIDTH * 0.5, air_popup::HEIGHT * air_popup::HEIGHT_SCALE * 0.5, y_position, fade, depth)
    } else {
        let y_position = ground_popup::RISE_DISTANCE * ease_circ_out(frame / POPUP_FRAMES) + ground_popup::START_Y + h_offset;
        let fade = if frame <= ground_popup::FADE_IN_FRAMES {
            ease_circ_out(frame / ground_popup::FADE_IN_FRAMES)
        } else {
            // `1 - Ql((r - 20) / 9)`; `Ql` is unclamped, so the last frame keeps a sliver of alpha.
            let u = (frame - ground_popup::FADE_IN_FRAMES) / ground_popup::FADE_OUT_FRAMES - 1.0;
            1.0 - (1.0 - u * u).max(0.0).sqrt()
        };
        let behind = if popup.behind { ground_popup::BEHIND_DEPTH } else { 0.0 };
        let depth = base_z - behind;
        (ground_popup::WIDTH * 0.5, ground_popup::HEIGHT * ground_popup::HEIGHT_SCALE * 0.5, y_position, fade, depth)
    };

    let y_top = y_center + h_half;
    let y_bot = y_center - h_half;
    let z_top = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y_top + z_offset;
    let z_bot = (-STEEP_SLANT_DEPTH / STEEP_SLANT_HEIGHT) * y_bot + z_offset;
    let u0 = px / ANSWER_ATLAS_SIZE;
    let u1 = (px + pw) / ANSWER_ATLAS_SIZE;
    let v0 = py / ANSWER_ATLAS_SIZE;
    let v1 = (py + ph) / ANSWER_ATLAS_SIZE;

    let quad = [
        Vertex::new([x - w_half, y_top, z_top], [u0, v0]),
        Vertex::new([x + w_half, y_top, z_top], [u1, v0]),
        Vertex::new([x + w_half, y_bot, z_bot], [u1, v1]),
        Vertex::new([x - w_half, y_bot, z_bot], [u0, v1]),
    ];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    framebuffer.draw_quad_textured(quad, &assets.judge_answer, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, alpha.clamp(0.0, 1.0)]);
}
