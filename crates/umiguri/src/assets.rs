//! Lazily decoded UMIGURI playfield textures extracted from `UMIGURI_NEXT` (`natsukawa.una` & `core/textures`).

use std::sync::OnceLock;

use crate::dds::Texture;

/// All decoded playfield, note, judgment, combo, and hit-effect textures.
#[derive(Debug)]
pub struct UmiguriAssets {
    // Field & background
    pub field_bg_next: Texture,
    pub field_bg_blue: Texture,
    pub field_bg_dark: Texture,
    pub field_line_white: Texture,
    pub field_line_blue: Texture,
    pub field_line_purple: Texture,
    pub field_line_green: Texture,
    pub field_line_lime: Texture,
    pub field_line_orange: Texture,
    pub field_line_red: Texture,
    pub field_line_skyblue: Texture,
    pub field_line_yellow: Texture,
    pub judge_line: Texture,
    pub field_wall: Texture,

    // Ground notes & long bodies
    pub tap: Texture,
    pub hold_bg: Texture,
    pub slide_bg: Texture,
    pub slide_active: Texture,
    pub slide_center: Texture,
    pub ex_tap_effect: Texture,

    // Air arrows
    pub air_up: Texture,
    pub air_up_r: Texture,
    pub air_down: Texture,
    pub air_down_r: Texture,
    pub air_up_fx: Texture,
    pub air_up_fx_r: Texture,
    pub air_down_fx: Texture,
    pub air_down_fx_r: Texture,

    // Air hold / slide / action / crush
    pub air_hold_center: Texture,
    pub air_hold_center_r: Texture,
    pub air_hold_cover: Texture,
    pub air_hold_cover_r: Texture,
    pub air_hold_judge_line: Texture,
    pub air_hold_position_line: Texture,
    pub air_hold_grid: Texture,
    pub air_action_box: Texture,
    pub air_action_fx_top: Texture,
    pub air_action_fx_bottom: Texture,
    pub air_trace: Texture,
    pub air_crush_box: Texture,
    pub air_crush_top0: Texture,
    pub air_crush_top1: Texture,
    pub air_crush_effect: Texture,

    // Judgments & on-field combo
    pub judge_answer: Texture,
    pub combo_font: Texture,
    pub combo_chain_font: Texture,

    // Hit & sustain FX
    pub fx_tap_bg: Texture,
    pub fx_tap_core: Texture,
    pub fx_tap_glowing: Texture,
    pub fx_tap_ring: Texture,
    pub fx_tap_wave: Texture,
    pub fx_ex_tap_front: Texture,
    pub fx_ex_tap_bg_line: Texture,
    pub fx_flick: Texture,
    pub fx_slide_thunder: Texture,
    pub fx_air: Texture,
    pub fx_air_aurora: Texture,
    pub fx_air_aurora_color: Texture,
    pub fx_air_action_ring: Texture,
    pub fx_air_action_feedback: Texture,
    pub fx_air_action_end: Texture,
    pub fx_air_action_end_blur: Texture,
    pub fx_air_crush: Texture,
    pub fx_air_crush_break: Texture,
    pub fx_damage: Texture,
    pub fx_damage_front: Texture,
    pub fx_damage_thunder: Texture,
    pub fx_star: Texture,
    pub fx_ball: Texture,

    // Play-mode top header HUD (`sakuragi.una` + `hiiragi.una`)
    pub player_header: Texture,
    pub hud_frame: Texture,
    pub dummy_jacket: Texture,
}

static ASSETS: OnceLock<UmiguriAssets> = OnceLock::new();

impl UmiguriAssets {
    /// Returns the process-wide lazily decoded UMIGURI texture atlas set.
    #[must_use]
    pub fn get() -> &'static Self {
        ASSETS.get_or_init(Self::load)
    }

    fn load() -> Self {
        Self {
            field_bg_next: Texture::from_dds(include_bytes!("../assets/textures/fieldBgNext.dds")),
            field_bg_blue: Texture::from_dds(include_bytes!("../assets/textures/fieldBgBlue.dds")),
            field_bg_dark: Texture::from_dds(include_bytes!("../assets/textures/fieldBgDark.dds")),
            field_line_white: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineWhite.dds")),
            field_line_blue: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineBlue.dds")),
            field_line_purple: Texture::from_dds(include_bytes!("../assets/textures/txFieldLinePurple.dds")),
            field_line_green: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineGreen.dds")),
            field_line_lime: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineLime.dds")),
            field_line_orange: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineOrange.dds")),
            field_line_red: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineRed.dds")),
            field_line_skyblue: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineSkyblue.dds")),
            field_line_yellow: Texture::from_dds(include_bytes!("../assets/textures/txFieldLineYellow.dds")),
            judge_line: Texture::from_dds(include_bytes!("../assets/textures/txJudgeLine.dds")),
            field_wall: Texture::from_dds(include_bytes!("../assets/textures/txFieldWall.dds")),

            tap: Texture::from_dds(include_bytes!("../assets/textures/txTap.dds")),
            hold_bg: Texture::from_dds(include_bytes!("../assets/textures/txHoldBg.dds")),
            slide_bg: Texture::from_dds(include_bytes!("../assets/textures/txSlideBg.dds")),
            slide_active: Texture::from_dds(include_bytes!("../assets/textures/txSlideActive.dds")),
            slide_center: Texture::from_dds(include_bytes!("../assets/textures/txSlideCenter.dds")),
            ex_tap_effect: Texture::from_dds(include_bytes!("../assets/textures/txExTapEffect.dds")),

            air_up: Texture::from_dds(include_bytes!("../assets/textures/txAirUp.dds")),
            air_up_r: Texture::from_dds(include_bytes!("../assets/textures/txAirUpR.dds")),
            air_down: Texture::from_dds(include_bytes!("../assets/textures/txAirDown.dds")),
            air_down_r: Texture::from_dds(include_bytes!("../assets/textures/txAirDownR.dds")),
            air_up_fx: Texture::from_dds(include_bytes!("../assets/textures/txAirUpFx.dds")),
            air_up_fx_r: Texture::from_dds(include_bytes!("../assets/textures/txAirUpFxR.dds")),
            air_down_fx: Texture::from_dds(include_bytes!("../assets/textures/txAirDownFx.dds")),
            air_down_fx_r: Texture::from_dds(include_bytes!("../assets/textures/txAirDownFxR.dds")),

            air_hold_center: Texture::from_dds(include_bytes!("../assets/textures/txAirHoldCenter.dds")),
            air_hold_center_r: Texture::from_dds(include_bytes!("../assets/textures/txAirHoldCenterR.dds")),
            air_hold_cover: Texture::from_dds(include_bytes!("../assets/textures/txAirHoldCover.dds")),
            air_hold_cover_r: Texture::from_dds(include_bytes!("../assets/textures/txAirHoldCoverR.dds")),
            air_hold_judge_line: Texture::from_dds(include_bytes!("../assets/textures/txAirHoldJudgeLine.dds")),
            air_hold_position_line: Texture::from_dds(include_bytes!("../assets/textures/txAirHoldPositionLine.dds")),
            air_hold_grid: Texture::from_dds(include_bytes!("../assets/textures/txAirHoldGrid.dds")),
            air_action_box: Texture::from_dds(include_bytes!("../assets/textures/txAirActionBox.dds")),
            air_action_fx_top: Texture::from_dds(include_bytes!("../assets/textures/txAirActionEffectTop.dds")),
            air_action_fx_bottom: Texture::from_dds(include_bytes!("../assets/textures/txAirActionEffectBottom.dds")),
            air_trace: Texture::from_dds(include_bytes!("../assets/textures/txAirTrace.dds")),
            air_crush_box: Texture::from_dds(include_bytes!("../assets/textures/txAirCrushBox.dds")),
            air_crush_top0: Texture::from_dds(include_bytes!("../assets/textures/txAirCrushTop0.dds")),
            air_crush_top1: Texture::from_dds(include_bytes!("../assets/textures/txAirCrushTop1.dds")),
            air_crush_effect: Texture::from_dds(include_bytes!("../assets/textures/txAirCrushEffect.dds")),

            judge_answer: Texture::from_dds(include_bytes!("../assets/textures/txJudgeAnswer.dds")),
            combo_font: Texture::from_dds(include_bytes!("../assets/textures/txComboFont.dds")),
            combo_chain_font: Texture::from_dds(include_bytes!("../assets/textures/txComboChainFont.dds")),

            fx_tap_bg: Texture::from_dds(include_bytes!("../assets/textures/fxTapBg.dds")),
            fx_tap_core: Texture::from_dds(include_bytes!("../assets/textures/fxTapCore.dds")),
            fx_tap_glowing: Texture::from_dds(include_bytes!("../assets/textures/fxTapGlowing.dds")),
            fx_tap_ring: Texture::from_dds(include_bytes!("../assets/textures/fxTapRing.dds")),
            fx_tap_wave: Texture::from_dds(include_bytes!("../assets/textures/fxTapWave.dds")),
            fx_ex_tap_front: Texture::from_dds(include_bytes!("../assets/textures/fxExTapFront.dds")),
            fx_ex_tap_bg_line: Texture::from_dds(include_bytes!("../assets/textures/fxExTapBgLine.dds")),
            fx_flick: Texture::from_dds(include_bytes!("../assets/textures/fxFlick.dds")),
            fx_slide_thunder: Texture::from_dds(include_bytes!("../assets/textures/fxSlideThunder.dds")),
            fx_air: Texture::from_dds(include_bytes!("../assets/textures/fxAir.dds")),
            fx_air_aurora: Texture::from_dds(include_bytes!("../assets/textures/fxAirAurora.dds")),
            fx_air_aurora_color: Texture::from_dds(include_bytes!("../assets/textures/fxAirAuroraColor.dds")),
            fx_air_action_ring: Texture::from_dds(include_bytes!("../assets/textures/fxAirActionRing.dds")),
            fx_air_action_feedback: Texture::from_dds(include_bytes!("../assets/textures/fxAirActionFeedback.dds")),
            fx_air_action_end: Texture::from_dds(include_bytes!("../assets/textures/fxAirActionEnd.dds")),
            fx_air_action_end_blur: Texture::from_dds(include_bytes!("../assets/textures/fxAirActionEndBlur.dds")),
            fx_air_crush: Texture::from_dds(include_bytes!("../assets/textures/fxAirCrush.dds")),
            fx_air_crush_break: Texture::from_dds(include_bytes!("../assets/textures/fxAirCrushBreak.dds")),
            fx_damage: Texture::from_dds(include_bytes!("../assets/textures/fxDamage.dds")),
            fx_damage_front: Texture::from_dds(include_bytes!("../assets/textures/fxDamageFront.dds")),
            fx_damage_thunder: Texture::from_dds(include_bytes!("../assets/textures/fxDamageThunder.dds")),
            fx_star: Texture::from_dds(include_bytes!("../assets/textures/fxStar.dds")),
            fx_ball: Texture::from_dds(include_bytes!("../assets/textures/fxBall.dds")),

            player_header: Texture::from_dds(include_bytes!("../assets/textures/txPlayerHeader.dds")),
            hud_frame: Texture::from_dds(include_bytes!("../assets/textures/frame0000.dds")),
            dummy_jacket: Texture::from_dds(include_bytes!("../assets/textures/txDummyJacket.dds")),
        }
    }
}
