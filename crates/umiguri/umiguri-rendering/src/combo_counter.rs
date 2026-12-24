//! Combo counter on the playfield.

use chunithm_gameplay::GameEngine;
use crate::assets::UmiguriAssets;
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture, Vertex};
use lumina_play_settings::{FieldInfo, PlaySettings};
use std::f32::consts::PI;

const HIGHEST_DIGIT: usize = 9;

const DECIMAL_BASE: u32 = 10;

/// Digits of the largest `u32`.
const MAXIMUM_DIGITS: usize = 10;

/// Index of the ones digit in a buffer of [`MAXIMUM_DIGITS`].
const LAST_DIGIT_INDEX: usize = 9;

/// Width of `txComboFont.dds` in texels.
const FONT_ATLAS_WIDTH: f32 = 1024.0;

/// Height of `txComboFont.dds` in texels.
const FONT_ATLAS_HEIGHT: f32 = 512.0;

/// World units of a horizontal glyph offset of 1.0 (half the width of the field).
const OFFSET_UNIT: f32 = 512.0;

/// A glyph lies on the field; its texel height is divided by this before the depth scale. The original meaning is not known.
const GLYPH_DEPTH_DIVISOR: f32 = 0.7;

/// The "combo" word above the number, in world units.
mod label {
    pub const WIDTH_SCALE: f32 = 1.45;
    pub const DEPTH_SCALE: f32 = 2.0;
    /// Edge of the word nearest to the player.
    pub const NEAR_Z: f32 = -920.0;
}

/// The combo or score number, in world units.
mod number {
    pub const WIDTH_SCALE: f32 = 1.98;
    pub const DEPTH_SCALE: f32 = 1.30;
    /// Edge of the number nearest to the player.
    pub const NEAR_Z: f32 = -600.0;
    /// Numbers of up to this many digits are drawn at full size.
    pub const FULL_SIZE_DIGITS: usize = 5;
    pub const SIX_DIGIT_SCALE: f32 = 0.76;
    /// Scale of numbers with more than six digits.
    pub const LONGER_SCALE: f32 = 0.66;
    /// Distance between the digits of a six digit number, in [`super::OFFSET_UNIT`].
    pub const SIX_DIGIT_STEP: f32 = 0.39_f32;
    /// Distance between the digits of a longer number, in [`super::OFFSET_UNIT`].
    pub const LONGER_STEP: f32 = 0.34_f32;
}

/// Pop of the number when the combo goes up: it grows and shrinks back.
mod pop {
    pub const SECONDS: f32 = 0.2;
    pub const GROW_SECONDS: f32 = 0.1;
    /// Phase of the pop per second: 1.0 at the end of the growth.
    pub const PHASE_RATE: f32 = 10.0;
    pub const WIDTH_GROWTH: f32 = 0.10;
    pub const DEPTH_GROWTH: f32 = 0.15;
    /// How far the number moves away from the player.
    pub const Z_SHIFT: f32 = 18.0;
}

/// Lowest combo that is shown.
const MINIMUM_COMBO: usize = 5;

/// Highest combo that is shown.
const MAXIMUM_COMBO: usize = 99_999;

/// Combo from which an All-Justice chain uses its own font.
const CHAIN_FONT_COMBO: usize = 50;

/// Colors of the number, one for each kind of field information.
mod tint {
    pub const COMBO: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    pub const SCORE_PLUS: [f32; 4] = [0.84, 0.96, 1.0, 0.92];
    pub const SCORE_MINUS: [f32; 4] = [1.0, 0.88, 0.62, 0.92];
    pub const BORDER_REACHED: [f32; 4] = [0.58, 1.0, 0.74, 0.92];
    pub const BORDER_MISSED: [f32; 4] = [1.0, 0.44, 0.44, 0.92];
}

/// Score each rank starts at.
mod border {
    pub const S: u32 = 975_000;
    pub const S_PLUS: u32 = 990_000;
    pub const SS: u32 = 1_000_000;
    pub const SS_PLUS: u32 = 1_005_000;
    pub const SSS: u32 = 1_007_500;
    pub const SSS_PLUS: u32 = 1_009_000;
}

pub(crate) fn combo_digit_rectangle(d: u8) -> [f32; 4] {
    const RECTANGLES: [[f32; 4]; 10] = [
        [8.0, 8.0, 177.0, 133.0],
        [201.0, 8.0, 177.0, 133.0],
        [394.0, 8.0, 177.0, 133.0],
        [587.0, 8.0, 177.0, 133.0],
        [780.0, 8.0, 177.0, 133.0],
        [8.0, 157.0, 177.0, 133.0],
        [201.0, 157.0, 177.0, 133.0],
        [394.0, 157.0, 177.0, 133.0],
        [587.0, 157.0, 177.0, 133.0],
        [780.0, 157.0, 177.0, 133.0],
    ];
    RECTANGLES[(d as usize).min(HIGHEST_DIGIT)]
}

/// Formats an unsigned integer into a stack-allocated ASCII digit buffer (zero allocation).
pub(crate) fn format_u32_stack(mut v: u32, buffer: &mut [u8; MAXIMUM_DIGITS]) -> &[u8] {
    if v == 0 {
        buffer[LAST_DIGIT_INDEX] = b'0';
        return &buffer[LAST_DIGIT_INDEX..MAXIMUM_DIGITS];
    }
    let mut position = MAXIMUM_DIGITS;
    while v > 0 && position > 0 {
        position -= 1;
        buffer[position] = b'0' + (v % DECIMAL_BASE) as u8;
        v /= DECIMAL_BASE;
    }
    &buffer[position..MAXIMUM_DIGITS]
}

pub(crate) fn paint_field_combo(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, engine: &GameEngine, settings: &PlaySettings) {
    // "combo" label glyphs (`c, o, m, b, o`) at [`label::NEAR_Z`].
    const LABEL_RECTANGLES: [[f32; 4]; 5] = [
        [113.0, 306.0, 89.0, 67.0], // c
        [323.0, 306.0, 89.0, 67.0], // o
        [218.0, 306.0, 89.0, 67.0], // m
        [8.0, 306.0, 89.0, 67.0],   // b
        [323.0, 306.0, 89.0, 67.0], // o
    ];
    const LABEL_X: [f32; 5] = [-0.468_75, -0.242_187_5, 0.0, 0.226_562_5, 0.4375];
    // Exact UMIGURI `ii` digit offsets for 1..5 digit combo numbers.
    const OX_1: [f32; 1] = [0.0];
    const OX_2: [f32; 2] = [-0.273_437_5, 0.273_437_5];
    const OX_3: [f32; 3] = [-0.53, 0.0, 0.53];
    const OX_4: [f32; 4] = [-0.75, -0.25, 0.25, 0.75];
    const OX_5: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];

    let (value, show_combo_label, tint) = match settings.field_info {
        FieldInfo::Off => return,
        FieldInfo::Combo => {
            if engine.summary.combo < MINIMUM_COMBO {
                return;
            }
            (engine.summary.combo.min(MAXIMUM_COMBO) as u32, true, tint::COMBO)
        }
        FieldInfo::ScorePlus => (engine.summary.score, false, tint::SCORE_PLUS),
        FieldInfo::ScoreMinus => (engine.summary.forecast_score, false, tint::SCORE_MINUS),
        FieldInfo::BorderS
        | FieldInfo::BorderSPlus
        | FieldInfo::BorderSS
        | FieldInfo::BorderSSPlus
        | FieldInfo::BorderSSS
        | FieldInfo::BorderSSSPlus => {
            let target = match settings.field_info {
                FieldInfo::BorderS => border::S,
                FieldInfo::BorderSPlus => border::S_PLUS,
                FieldInfo::BorderSS => border::SS,
                FieldInfo::BorderSSPlus => border::SS_PLUS,
                FieldInfo::BorderSSS => border::SSS,
                _ => border::SSS_PLUS,
            };
            if engine.summary.forecast_score >= target {
                (engine.summary.forecast_score - target, false, tint::BORDER_REACHED)
            } else {
                (target - engine.summary.forecast_score, false, tint::BORDER_MISSED)
            }
        }
    };

    let mut digit_buffer = [0u8; MAXIMUM_DIGITS];
    let digits = format_u32_stack(value, &mut digit_buffer);
    let length = digits.len();
    let digit_scale = match length {
        1..=number::FULL_SIZE_DIGITS => 1.0_f32,
        6 => number::SIX_DIGIT_SCALE,
        _ => number::LONGER_SCALE,
    };

    // 200ms pop-in animation (`178642..178647`).
    let pop_t = (engine.summary.combo_pop_age as f32).clamp(0.0, pop::SECONDS);
    let pop = if pop_t < pop::SECONDS {
        if pop_t < pop::GROW_SECONDS {
            -((PI * pop::PHASE_RATE * pop_t).cos() - 1.0) * 0.5
        } else {
            1.0 - (-((PI * (pop::PHASE_RATE * pop_t - 1.0)).cos() - 1.0) * 0.5)
        }
    } else {
        0.0
    };

    let sx = number::WIDTH_SCALE * digit_scale * (1.0 + pop::WIDTH_GROWTH * pop);
    let scale_z = number::DEPTH_SCALE * digit_scale * (1.0 + pop::DEPTH_GROWTH * pop);
    let z_base = number::NEAR_Z - pop::Z_SHIFT * pop;
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    // Use `txComboChainFont.dds` when showing an All-Justice combo chain (>= 50) if its atlas matches `txComboFont`.
    let combo_texture: &'static GpuTexture = if show_combo_label
        && engine.summary.miss == 0
        && engine.summary.attack == 0
        && engine.summary.combo >= CHAIN_FONT_COMBO
        && assets.combo_chain_font.dimensions() == assets.combo_font.dimensions()
    {
        &assets.combo_chain_font
    } else {
        &assets.combo_font
    };

    // Note: `txComboFont.dds` is stored bottom-up (vertically flipped), so V is `1.0 - y / height`.
    if show_combo_label {
        for (rectangle, &lx) in LABEL_RECTANGLES.iter().zip(&LABEL_X) {
            let cx = lx * OFFSET_UNIT;
            let half_width = rectangle[2] * 0.5 * label::WIDTH_SCALE;
            let h_z = (rectangle[3] / GLYPH_DEPTH_DIVISOR) * label::DEPTH_SCALE;
            let u0 = rectangle[0] / FONT_ATLAS_WIDTH;
            let u1 = (rectangle[0] + rectangle[2] - 1.0) / FONT_ATLAS_WIDTH;
            let v_far = 1.0 - rectangle[1] / FONT_ATLAS_HEIGHT;
            let v_near = 1.0 - (rectangle[1] + rectangle[3] - 1.0) / FONT_ATLAS_HEIGHT;
            let quad = [
                Vertex::new([cx - half_width, 0.0, label::NEAR_Z - h_z], [u0, v_far]),
                Vertex::new([cx + half_width, 0.0, label::NEAR_Z - h_z], [u1, v_far]),
                Vertex::new([cx + half_width, 0.0, label::NEAR_Z], [u1, v_near]),
                Vertex::new([cx - half_width, 0.0, label::NEAR_Z], [u0, v_near]),
            ];
            framebuffer.draw_quad_textured(quad, combo_texture, clamp, BlendMode::Alpha, tint);
        }
    }

    let half_span = (length.saturating_sub(1) as f32) * 0.5;
    let fallback_step = if length == 6 { number::SIX_DIGIT_STEP } else { number::LONGER_STEP };
    for (index, &ch) in digits.iter().enumerate() {
        let rectangle = combo_digit_rectangle(ch.saturating_sub(b'0'));
        let ox = match length {
            1 => OX_1[index],
            2 => OX_2[index],
            3 => OX_3[index],
            4 => OX_4[index],
            5 => OX_5[index],
            _ => (index as f32 - half_span) * fallback_step,
        };
        let cx = ox * OFFSET_UNIT;
        let half_width = rectangle[2] * 0.5 * sx;
        let h_z = (rectangle[3] / GLYPH_DEPTH_DIVISOR) * scale_z;
        let u0 = rectangle[0] / FONT_ATLAS_WIDTH;
        let u1 = (rectangle[0] + rectangle[2] - 1.0) / FONT_ATLAS_WIDTH;
        let v_far = 1.0 - rectangle[1] / FONT_ATLAS_HEIGHT;
        let v_near = 1.0 - (rectangle[1] + rectangle[3] - 1.0) / FONT_ATLAS_HEIGHT;
        let quad = [
            Vertex::new([cx - half_width, 0.0, z_base - h_z], [u0, v_far]),
            Vertex::new([cx + half_width, 0.0, z_base - h_z], [u1, v_far]),
            Vertex::new([cx + half_width, 0.0, z_base], [u1, v_near]),
            Vertex::new([cx - half_width, 0.0, z_base], [u0, v_near]),
        ];
        framebuffer.draw_quad_textured(quad, combo_texture, clamp, BlendMode::Alpha, tint);
    }
}
