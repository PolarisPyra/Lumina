//! Combo, score and border counters on the notefield.

use chunithm_gameplay::GameEngine;
use chunithm_scenes::paint_counter_scene;
use crate::assets::note_models::ChunithmNoteModels;
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use lumina_graphics::raster::Framebuffer;
use lumina_play_settings::{FieldInfo, PlaySettings};

/// Combos below this are not shown.
const SMALLEST_SHOWN_COMBO: usize = 5;
const LARGEST_SHOWN_COMBO: u32 = 99_999;
/// [`LARGEST_SHOWN_COMBO`] as the engine counts combos.
const LARGEST_SHOWN_COMBO_COUNT: usize = 99_999;

/// Motion of the digit tags for a place the number does not reach.
const BLANK_DIGIT: usize = 10;

/// Table slot of the lowest digit, after the digit count.
const FIRST_DIGIT_SLOT: usize = 1;

/// Its motion is the number of digits.
const DIGIT_COUNT_TAG: i32 = 100;
/// `101..`, from the lowest digit up; the motion is the digit.
const FIRST_DIGIT_TAG: i32 = 101;
/// `201..`, from the lowest digit up; the motion is 1 for the digits in use.
const FIRST_DIGIT_VISIBILITY_TAG: i32 = 201;

/// The tag-to-motion table of `chu_count_combo.afb` and `chu_count_chain.afb` (`0xd852c0`).
mod combo_counter {
    pub(super) const DIGIT_COUNT: usize = 5;
    pub(super) const SLOT_COUNT: usize = 16;
    pub(super) const FIRST_VISIBILITY_SLOT: usize = 6;
    pub(super) const FIRST_LENGTH_SLOT: usize = 11;
    /// `301..=305`, each with the number of digits as its motion.
    pub(super) const FIRST_LENGTH_TAG: i32 = 301;
}

/// The tag-to-motion table of `chu_count_score.afb` and `chu_count_border.afb` (`0xd85420` / `0xd850d0`).
mod score_counter {
    pub(super) const LARGEST: u32 = 9_999_999;
    pub(super) const DIGIT_COUNT: usize = 7;
    pub(super) const SLOT_COUNT: usize = 20;
    pub(super) const FIRST_VISIBILITY_SLOT: usize = 8;

    pub(super) const DIGITS_FOR_FIRST_COMMA: usize = 4;
    pub(super) const FIRST_COMMA_SLOT: usize = 15;
    pub(super) const FIRST_COMMA_TAG: i32 = 108;
    pub(super) const FIRST_COMMA_VISIBILITY_SLOT: usize = 16;
    pub(super) const FIRST_COMMA_VISIBILITY_TAG: i32 = 208;

    pub(super) const DIGITS_FOR_SECOND_COMMA: usize = 7;
    pub(super) const SECOND_COMMA_SLOT: usize = 17;
    pub(super) const SECOND_COMMA_TAG: i32 = 109;
    pub(super) const SECOND_COMMA_VISIBILITY_SLOT: usize = 18;
    pub(super) const SECOND_COMMA_VISIBILITY_TAG: i32 = 209;

    pub(super) const BORDER_ROW_SLOT: usize = 19;
    /// Its motion is the [`border_row`](super::border_row).
    pub(super) const BORDER_ROW_TAG: i32 = 900;
}

/// Rows of `chu_count_border.dds`; row 0 is MY BEST.
mod border_row {
    pub(super) const S: usize = 1;
    pub(super) const SS: usize = 2;
    pub(super) const SSS: usize = 3;
    pub(super) const S_PLUS: usize = 4;
    pub(super) const SS_PLUS: usize = 5;
    pub(super) const SSS_PLUS: usize = 6;
}

/// Lowest score of the ranks the border counter counts to.
mod border_score {
    pub(super) const S: u32 = 975_000;
    pub(super) const S_PLUS: u32 = 990_000;
    pub(super) const SS: u32 = 1_000_000;
    pub(super) const SS_PLUS: u32 = 1_005_000;
    pub(super) const SSS: u32 = 1_007_500;
    pub(super) const SSS_PLUS: u32 = 1_009_000;
}

/// RGBA tint of the combo counter by the worst judgment so far.
mod combo_tint {
    /// Only JUSTICE CRITICAL: full red, green and blue shimmering once per second.
    pub(super) const JUSTICE_CRITICAL_GREEN: f32 = 0.94;
    pub(super) const JUSTICE_CRITICAL_GREEN_SHIMMER: f32 = 0.06;
    pub(super) const JUSTICE_CRITICAL_BLUE: f32 = 0.74;
    pub(super) const JUSTICE_CRITICAL_BLUE_SHIMMER: f32 = 0.20;
    pub(super) const JUSTICE_CRITICAL_ALPHA: f32 = 0.96;
    pub(super) const ALL_JUSTICE: [f32; 4] = [1.0, 0.92, 0.66, 0.95];
    pub(super) const FULL_COMBO: [f32; 4] = [0.84, 0.96, 1.0, 0.95];
    /// After a miss.
    pub(super) const PLAIN: [f32; 4] = [1.0, 1.0, 1.0, 0.94];
}

/// The combo pop of `chu_mark_number_countup_v10.uvc`.
mod combo_pop {
    pub(super) const FRAMES_PER_SECOND: f32 = 60.0;
    pub(super) const FRAME_COUNT: usize = 11;
    pub(super) const LAST_FRAME: f32 = 10.0;
    /// Index of the interval between the last two frames.
    pub(super) const LAST_INTERVAL: usize = 9;
}
/// Builds the exact `chusanApp.exe` (`0xd852c0`) tag-to-motion table for `chu_count_combo.afb`
/// / `chu_count_chain.afb` (up to 5 digits, `tag=100`, `101..=105`, `201..=205`, `301..=305`).
pub(crate) fn combo_counter_tag_motions(value: u32) -> [(i32, usize); combo_counter::SLOT_COUNT] {
    let clamped = value.min(LARGEST_SHOWN_COMBO);
    let digits = if clamped == 0 {
        1usize
    } else {
        (clamped.ilog10() as usize + 1).min(combo_counter::DIGIT_COUNT)
    };
    let mut table = [(0_i32, 0_usize); combo_counter::SLOT_COUNT];
    table[0] = (DIGIT_COUNT_TAG, digits);
    let mut remainder = clamped;
    for i in 0..combo_counter::DIGIT_COUNT {
        let tag_index = i as i32;
        let active = i < digits;
        let digit = (remainder % 10) as usize;
        remainder /= 10;
        table[FIRST_DIGIT_SLOT + i] = (FIRST_DIGIT_TAG + tag_index, if active { digit } else { BLANK_DIGIT });
        table[combo_counter::FIRST_VISIBILITY_SLOT + i] = (FIRST_DIGIT_VISIBILITY_TAG + tag_index, usize::from(active));
        table[combo_counter::FIRST_LENGTH_SLOT + i] = (combo_counter::FIRST_LENGTH_TAG + tag_index, digits);
    }
    table
}

/// Builds the exact `chusanApp.exe` (`0xd85420` / `0xd850d0`) tag-to-motion table for
/// `chu_count_score.afb` and `chu_count_border.afb` (up to 7 digits + 2 commas + optional `tag=900`).
pub(crate) fn score_counter_tag_motions(value: u32, border_row: Option<usize>) -> [(i32, usize); score_counter::SLOT_COUNT] {
    let clamped = value.min(score_counter::LARGEST);
    let digits = if clamped == 0 {
        1usize
    } else {
        (clamped.ilog10() as usize + 1).min(score_counter::DIGIT_COUNT)
    };
    let mut table = [(0_i32, 0_usize); score_counter::SLOT_COUNT];
    table[0] = (DIGIT_COUNT_TAG, digits);
    let mut remainder = clamped;
    for i in 0..score_counter::DIGIT_COUNT {
        let tag_index = i as i32;
        let active = i < digits;
        let digit = (remainder % 10) as usize;
        remainder /= 10;
        table[FIRST_DIGIT_SLOT + i] = (FIRST_DIGIT_TAG + tag_index, if active { digit } else { BLANK_DIGIT });
        table[score_counter::FIRST_VISIBILITY_SLOT + i] = (FIRST_DIGIT_VISIBILITY_TAG + tag_index, usize::from(active));
    }
    let c1 = usize::from(digits >= score_counter::DIGITS_FOR_FIRST_COMMA);
    let c2 = usize::from(digits >= score_counter::DIGITS_FOR_SECOND_COMMA);
    table[score_counter::FIRST_COMMA_SLOT] = (score_counter::FIRST_COMMA_TAG, c1);
    table[score_counter::FIRST_COMMA_VISIBILITY_SLOT] = (score_counter::FIRST_COMMA_VISIBILITY_TAG, c1);
    table[score_counter::SECOND_COMMA_SLOT] = (score_counter::SECOND_COMMA_TAG, c2);
    table[score_counter::SECOND_COMMA_VISIBILITY_SLOT] = (score_counter::SECOND_COMMA_VISIBILITY_TAG, c2);
    table[score_counter::BORDER_ROW_SLOT] = (score_counter::BORDER_ROW_TAG, border_row.unwrap_or(0).min(border_row::SSS_PLUS));
    table
}

/// Draws CHUNITHM's on-field COMBO / SCORE / BORDER counter using the native `chu_count_*.afb`
/// AcroArts scenes (`chusanApp.exe` `AcroCounterCombo` / `AcroCounterScore` / `AcroCounterBorder`).
pub(crate) fn paint_chunithm_combo(
    framebuffer: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTexture,
    models: Option<&ChunithmNoteModels>,
    engine: &GameEngine,
    settings: &PlaySettings,
) -> bool {
    let (value, tint) = match settings.field_info {
        FieldInfo::Off => return true,
        FieldInfo::Combo => {
            if engine.summary.combo < SMALLEST_SHOWN_COMBO {
                return true;
            }
            let s = engine.summary;
            let shimmer = 0.5 + 0.5 * ((engine.animation_time as f32) * std::f32::consts::TAU).sin();
            let combo_tint = if s.miss == 0 && s.attack == 0 && s.justice == 0 {
                [1.0, combo_tint::JUSTICE_CRITICAL_GREEN + combo_tint::JUSTICE_CRITICAL_GREEN_SHIMMER * shimmer, combo_tint::JUSTICE_CRITICAL_BLUE + combo_tint::JUSTICE_CRITICAL_BLUE_SHIMMER * shimmer, combo_tint::JUSTICE_CRITICAL_ALPHA]
            } else if s.miss == 0 && s.attack == 0 {
                combo_tint::ALL_JUSTICE
            } else if s.miss == 0 {
                combo_tint::FULL_COMBO
            } else {
                combo_tint::PLAIN
            };
            (s.combo.min(LARGEST_SHOWN_COMBO_COUNT) as u32, combo_tint)
        }
        FieldInfo::ScorePlus => {
            return paint_chunithm_score_counter(
                framebuffer,
                playfield,
                engine.display_score_u32(),
                CounterLabel::Score,
                settings.small_field_counter,
            );
        }
        FieldInfo::ScoreMinus => {
            return paint_chunithm_score_counter(
                framebuffer,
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
            let (target, row) = match settings.field_info {
                FieldInfo::BorderS => (border_score::S, border_row::S),
                FieldInfo::BorderSPlus => (border_score::S_PLUS, border_row::S_PLUS),
                FieldInfo::BorderSS => (border_score::SS, border_row::SS),
                FieldInfo::BorderSSPlus => (border_score::SS_PLUS, border_row::SS_PLUS),
                FieldInfo::BorderSSS => (border_score::SSS, border_row::SSS),
                _ => (border_score::SSS_PLUS, border_row::SSS_PLUS),
            };
            let value = engine.summary.forecast_score.abs_diff(target);
            return paint_chunithm_score_counter(
                framebuffer,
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
    let (pop_scale_x, pop_scale_z, pop_translation_z) = if let Some(uvc) = models.and_then(|m| m.uvc_combo_countup.as_deref()) {
        if pop_age < (uvc.frame_count - 1.0).max(1.0) / combo_pop::FRAMES_PER_SECOND {
            if let Some(sample) = uvc.sample_node_transform_clamped("chu_mark_number_v10", pop_age) {
                let scale = sample.scale.unwrap_or([1.0, 1.0, 1.0]);
                let translation = sample.translation.unwrap_or([0.0, 0.0, 0.0]);
                (scale[0], scale[2], translation[2])
            } else {
                (1.0, 1.0, 0.0)
            }
        } else {
            (1.0, 1.0, 0.0)
        }
    } else if pop_age < combo_pop::LAST_FRAME / combo_pop::FRAMES_PER_SECOND {
        const TRANSLATION_Z: [f32; combo_pop::FRAME_COUNT] = [0.0, -0.416, -1.408, -2.592, -3.584, -4.0, -3.584, -2.592, -1.408, -0.416, 0.0];
        const SCALE_X: [f32; combo_pop::FRAME_COUNT] = [1.0, 1.0104, 1.0352, 1.0648, 1.0896, 1.1, 1.0896, 1.0648, 1.0352, 1.0104, 1.0];
        const SIZE: [f32; combo_pop::FRAME_COUNT] = [1.0, 1.0156, 1.0528, 1.0972, 1.1344, 1.15, 1.1344, 1.0972, 1.0528, 1.0156, 1.0];
        let f = (pop_age * combo_pop::FRAMES_PER_SECOND).clamp(0.0, combo_pop::LAST_FRAME);
        let i0 = (f.floor() as usize).min(combo_pop::LAST_INTERVAL);
        let u = f - i0 as f32;
        (
            SCALE_X[i0] + (SCALE_X[i0 + 1] - SCALE_X[i0]) * u,
            SIZE[i0] + (SIZE[i0 + 1] - SIZE[i0]) * u,
            TRANSLATION_Z[i0] + (TRANSLATION_Z[i0 + 1] - TRANSLATION_Z[i0]) * u,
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
    paint_counter_scene(framebuffer, scene, &tag_motions, Some((pop_scale_x, pop_scale_z, pop_translation_z)), tint, 0.0);
    true
}

/// Label drawn above the SCORE / BORDER counter digits.
#[derive(Clone, Copy)]
pub(crate) enum CounterLabel {
    /// `chu_count_score.afb` ("SCORE").
    Score,
    /// `chu_count_border.afb` row (`tag=900` motion `0..=6`).
    Border(usize),
}

/// Draws the on-field SCORE / BORDER counter via the native `chu_count_score[_s].afb` /
/// `chu_count_border[_s].afb` AcroArts scenes.
pub(crate) fn paint_chunithm_score_counter(
    framebuffer: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTexture,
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
    paint_counter_scene(framebuffer, scene, &tag_motions, None, [1.0; 4], 0.0);
    true
}
