//! Result screen after the song.

use chunithm_surfride::{ANIMATION_FRAMES_PER_SECOND, SurfRideTextSlot, animation_end_frame, looped_animation_frame};
use chunithm_surfride::player::{NumberOverride, SurfRideOverrides, TextureOverride, render_layer, render_layer_stacked};
use crate::display_values::{RESULT_RATING_TIERS, rating_to_color_frame, rating_to_result_effect_frame, score_to_rank_animation, score_to_rank_loop_animation};
use crate::loading::ChunithmSurfRideHud;
use crate::play_state::{ChunithmHudState, MAXIMUM_GAUGE_BLOCKS};
use lumina_graphics::raster::Framebuffer;

/// Pages of the result screen ([`ChunithmHudState::result_page`]).
mod result_page {
    pub const SCORE: u8 = 0;
    /// Note types and the equipped skill.
    pub const DETAIL: u8 = 1;
    /// Map and clear bonus (`CHU_UI_Result_02_v10`).
    pub const MAP: u8 = 2;
}

/// Frames of the result screen at which its parts start. The steps of `PlayMusicResult`
/// (`chusanApp.exe:0xd068f0`) are at 170, 215, 275 and 315.
mod start_frame {
    /// `L_Result_chara`, right as `L_Result_BG` finishes expanding.
    pub const CHARACTER: f32 = 150.0;
    /// Step 0.
    pub const SCORE: f32 = 170.0;
    /// Step 1.
    pub const RANK: f32 = 215.0;
    /// Step 2.
    pub const AWARD: f32 = 275.0;
    /// Step 3.
    pub const DETAIL: f32 = 315.0;
    pub const MAP_PAGE: f32 = 170.0;
}

/// Last frames used of `L_Result_BG`.
const BACKGROUND_SUCCESS_END_FRAME: f32 = 150.0_f32;
const BACKGROUND_FAILED_END_FRAME: f32 = 130.0_f32;

/// Last frame assumed for an animation that ends earlier or is missing.
mod minimum_end_frame {
    /// `L_Result_chara::A_in_0`.
    pub const CHARACTER_ENTRANCE: f32 = 170.0;
    /// `A_score_in` and `A_score_new_record` of `L_Result_score`, also without that layer.
    pub const SCORE_COUNT: f32 = 40.0;
    pub const NEW_RECORD: f32 = 100.0;
    /// `A_score_in` of the cards.
    pub const SCORE_CARD: f32 = 5.0;
    pub const CLEAR_CARD: f32 = 30.0;
    pub const COMBO_CARD: f32 = 30.0;
    pub const SKILL_CARD: f32 = 25.0;
    pub const CHARACTER_RANK_CARD: f32 = 150.0;
    pub const RANK_CARD: f32 = 5.0;
    pub const RATING_CARD: f32 = 10.0;
    pub const OVERPOWER_CARD: f32 = 30.0;
    pub const DETAIL_CARD: f32 = 20.0;
    pub const JUDGMENT_CARD: f32 = 17.0;
    /// Entrance of the rank letters in `L_Result_rank`.
    pub const RANK: f32 = 60.0;
    /// `L_Result_sco_rating::A_rating_in_same`.
    pub const RATING_CHANGE: f32 = 15.0;
    /// `L_Result_sco_ver_overpower::A_rating_eff_change`.
    pub const OVERPOWER_EFFECT: f32 = 5.0;
    /// `L_Result_sco_award::A_in_clear`.
    pub const CLEAR_AWARD: f32 = 63.0;
    /// The full combo and all justice animations of `L_Result_sco_award`.
    pub const SECOND_AWARD: f32 = 73.0;
    /// `L_Result_gauge_eff::A_Block_inout`.
    pub const GAUGE_BURST: f32 = 175.0;
    /// `L_Result_success`.
    pub const OUTCOME_BANNER: f32 = 100.0;
}

/// Lowest score of each colour of the score digits.
mod score_color {
    pub const PLATINUM: u32 = 1_007_500;
    pub const GOLD: u32 = 1_000_000;
    pub const SILVER: u32 = 975_000;
    pub const BRONZE: u32 = 900_000;
}

/// Crop of `C_chara_flvgauge_body` on the character rank card.
const CHARACTER_RANK_GAUGE_CROP: i32 = 1;
/// The gauge of the character rank card shows the song's gauge blocks out of this many.
const CHARACTER_RANK_GAUGE_BLOCKS: f32 = 12.0;
const MINIMUM_CHARACTER_RANK_GAUGE: f32 = 0.15;
/// Frames of `A_flv_gauge_up` from the empty to the full gauge.
const CHARACTER_RANK_GAUGE_FRAMES: f32 = 1000.0;
/// The character rank card starts at this frame of its `A_score_in`.
const CHARACTER_RANK_CARD_FRAME_OFFSET: f32 = 135.0;

/// Length of the rank animations of a project without `L_Result_rank`.
const RANK_END_FRAME_WITHOUT_LAYER: f32 = 180.0;
const RANK_LOOP_FRAMES_WITHOUT_LAYER: f32 = 120.0;

/// Crop of `PAT_sco_award_clear` with the gold `CLEAR` lamp.
const CLEAR_AWARD_CROP: i32 = 2;
/// Last frame used of `L_Result_sco_award::A_score_in`.
const AWARD_CARD_END_FRAME: f32 = 30.0;
/// Frames between the `CLEAR` lamp and the full combo or all justice lamp.
const SECOND_AWARD_DELAY_FRAMES: f32 = 20.0;

/// Frames of a timing distribution bar from empty to full.
const DISTRIBUTION_BAR_FRAMES: f32 = 100.0;

/// Steps shown on the map page. A cleared song adds one of the combo bonuses and the score bonus.
mod map_steps {
    pub const FAILED: u64 = 1;
    pub const CLEAR: u64 = 2u64;
    pub const ALL_JUSTICE: u64 = 2;
    pub const FULL_COMBO: u64 = 1;
    pub const HIGH_SCORE: u64 = 1;
    /// Lowest score that gets [`HIGH_SCORE`].
    pub const HIGH_SCORE_THRESHOLD: u32 = 1_000_000;
}
/// Last frame used on the map page of a layer without animations.
const MAP_PAGE_END_FRAME_WITHOUT_ANIMATION: f32 = 30.0;

impl ChunithmSurfRideHud {
    pub(crate) fn render_result_screen(
        &self,
        framebuffer: &mut Framebuffer,
        viewport: [f32; 4],
        state: &ChunithmHudState<'_>,
        result_age: f32,
        text_slots: &mut Vec<SurfRideTextSlot>,
    ) {
        let clear_requirement = state.gauge_clear_blocks.clamp(1, MAXIMUM_GAUGE_BLOCKS);
        let cleared = !state.track_failed && state.gauge_blocks >= f32::from(clear_requirement);
        let result_frame = (result_age * ANIMATION_FRAMES_PER_SECOND).max(0.0);
        let result = self.result_hud();

        // Full-screen authentic CHUNITHM common background (`L_Background_Default`) replacing
        // the 3D gameplay stage across both Phase 2 (CLEAR celebration) and Phase 3 (result cards).
        if let Some(common_background) = &result.common_background
            && let Some((scene, layer)) = common_background.find_layer("L_Background_Default")
        {
            let overrides = SurfRideOverrides::default();
            let background_loop = looped_animation_frame(layer, "A_loop", state.animation_time);
            render_layer(
                framebuffer,
                common_background,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                background_loop,
                viewport,
                self,
                &overrides,
                text_slots,
            );
        }

        // Phase 2 & 3 backdrop: `L_Result_BG` plays from frame 0 (narrow horizontal band during
        // `C L E A R` -> white flash at 60..80 -> expands to full 650px result backdrop at 100..150).
        if let Some(r00) = &result.result_00 {
            if let Some((scene, layer)) = r00.find_layer("L_Result_BG") {
                let overrides = SurfRideOverrides::default();
                let (animation, background_end) = if cleared {
                    ("A_success_00_in", BACKGROUND_SUCCESS_END_FRAME)
                } else {
                    ("A_failed_in", BACKGROUND_FAILED_END_FRAME)
                };
                render_layer(
                    framebuffer,
                    r00,
                    [scene.width, scene.height],
                    layer,
                    Some(animation),
                    result_frame.min(background_end),
                    viewport,
                    self,
                    &overrides,
                    text_slots,
                );
            }

            // Phase 3 right-side character (`L_Result_chara`) uses its native 60fps timeline
            // (`A_in_0` keyframes at `[0, 150, 170]`), sliding in cleanly right as `L_Result_BG`
            // finishes expanding at frame 150 (hidden on Page 2 `Result_02` map screen).
            if state.result_page != result_page::MAP
                && result_frame >= start_frame::CHARACTER
                && let Some((scene, layer)) = r00.find_layer("L_Result_chara")
            {
                let mut overrides = SurfRideOverrides::default();
                if let Some(bust) = state.character_bust_texture {
                    overrides.textures.insert("C_chara_body".into(), TextureOverride { texture: bust, source: None });
                }
                overrides.visible.insert("C_emote_body".into(), false);
                let max_f = animation_end_frame(layer, "A_in_0").max(minimum_end_frame::CHARACTER_ENTRANCE);
                render_layer(
                    framebuffer,
                    r00,
                    [scene.width, scene.height],
                    layer,
                    Some("A_in_0"),
                    result_frame.min(max_f),
                    viewport,
                    self,
                    &overrides,
                    text_slots,
                );
            }
        }

        // Phase 3 staggered result cards (`CHU_UI_Result_01_v10`), matching `PlayMusicResult`
        // (`chusanApp.exe:0xd068f0`) Step 0 (170f), Step 1 (215f), Step 2 (275f), Step 3 (315f).
        // Skipped completely on Page 2 (`CHU_UI_Result_02_v10` Map / Clear Bonus screen).
        if state.result_page != result_page::MAP
            && let Some(r01) = &result.result_01
        {
            // Step 0 (`result_frame >= 170`): Page 0 draws SCORE + CLEAR + MAX COMBO + CHARACTER RANK;
            // Page 1 draws `L_Result_player_info` (equipped skill card) cleanly without Page 0 overlap.
            if result_frame >= start_frame::SCORE {
                let step0_f = result_frame - start_frame::SCORE;

                if state.result_page == result_page::SCORE
                    && let Some((scene, layer)) = r01.find_layer("L_Result_sco_score")
                {
                    let mut overrides = SurfRideOverrides::default();
                    let delta = state.result_delta;
                    let show_new_record = delta.map_or(state.score > 0, |d| d.is_new_record);
                    let high_score = delta.map_or(state.score, |d| {
                        d.previous_best.map_or(state.score, |pb| pb.max(state.score))
                    });
                    let has_previous = delta.and_then(|d| d.previous_best).is_some();
                    let score_difference = delta.map_or(0, |d| d.score_difference);
                    overrides.visible.insert("C_new_base_v250".into(), show_new_record);
                    let score_number = NumberOverride::Int(u64::from(state.score));
                    let score_tier = if state.score >= score_color::PLATINUM {
                        "NUM_Score_Platinum"
                    } else if state.score >= score_color::GOLD {
                        "NUM_Score_Gold"
                    } else if state.score >= score_color::SILVER {
                        "NUM_Score_Silver"
                    } else if state.score >= score_color::BRONZE {
                        "NUM_Score_Broze"
                    } else {
                        "NUM_Score_Normal"
                    };
                    for n in [
                        "NUM_Score_Normal",
                        "NUM_Score_Broze",
                        "NUM_Score_Silver",
                        "NUM_Score_Gold",
                        "NUM_Score_Platinum",
                    ] {
                        overrides.scoped_visible.insert(("LINK_ref_Result_socre".into(), n.into()), n == score_tier);
                        overrides.scoped_numbers.insert(("LINK_ref_Result_socre".into(), n.into()), score_number);
                    }
                    overrides.scoped_visible
                        .insert(("LINK_ref_Result_socre".into(), "C_high_score_head".into()), has_previous || show_new_record);
                    overrides.scoped_numbers.insert(
                        ("LINK_ref_Result_socre".into(), "C_high_score_num".into()),
                        NumberOverride::Int(u64::from(high_score)),
                    );
                    overrides.scoped_visible.insert(
                        ("LINK_ref_Result_socre".into(), "C_high_socre_num_difference".into()),
                        has_previous && score_difference != 0,
                    );
                    if has_previous && score_difference != 0 {
                        overrides.scoped_numbers.insert(
                            ("LINK_ref_Result_socre".into(), "C_high_socre_num_difference".into()),
                            NumberOverride::SignedInt(i64::from(score_difference)),
                        );
                    }
                    overrides.scoped_visible.insert(
                        ("LINK_ref_Result_socre".into(), "C_high_socre_same_plate1".into()),
                        has_previous && score_difference == 0,
                    );
                    overrides.scoped_visible
                        .insert(("LINK_ref_Result_socre".into(), "C_score_new_record".into()), show_new_record);
                    let score_end_frame = r01
                        .find_layer("L_Result_score")
                        .map_or(minimum_end_frame::SCORE_COUNT, |(_, l)| animation_end_frame(l, "A_score_in").max(minimum_end_frame::SCORE_COUNT));
                    overrides.reference_animations
                        .insert("LINK_ref_Result_socre".into(), ("A_score_in".into(), step0_f.min(score_end_frame)));
                    if show_new_record && step0_f >= score_end_frame {
                        let nr_max = r01
                            .find_layer("L_Result_score")
                            .map_or(minimum_end_frame::NEW_RECORD, |(_, l)| animation_end_frame(l, "A_score_new_record").max(minimum_end_frame::NEW_RECORD));
                        overrides.reference_overlay_animations.insert(
                            "LINK_ref_Result_socre".into(),
                            ("A_score_new_record".into(), (step0_f - score_end_frame).min(nr_max)),
                        );
                    }
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::SCORE_CARD);
                    render_layer(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        step0_f.min(max_f),
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }

                let filled_stocks = if state.track_failed {
                    0
                } else {
                    (state.gauge_blocks.floor() as u64).min(u64::from(state.gauge_max_blocks.clamp(1, MAXIMUM_GAUGE_BLOCKS)))
                };
                let clear_requirement_u64 = u64::from(clear_requirement);
                if state.result_page == result_page::SCORE
                    && let Some((scene, layer)) = r01.find_layer("L_Result_sco_clear")
                {
                    let mut overrides = SurfRideOverrides::default();
                    overrides.numbers.insert("C_score_max_clear_num_top".into(), NumberOverride::Int(filled_stocks));
                    overrides.numbers.insert("C_score_max_clear_num_bottom".into(), NumberOverride::Int(clear_requirement_u64));
                    overrides.visible.insert("DIS_clear_hyphen".into(), false);
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::CLEAR_CARD);
                    let position_switch_f = if clear_requirement_u64 >= 100 {
                        2.0
                    } else if clear_requirement_u64 >= 10 {
                        1.0
                    } else {
                        0.0
                    };
                    render_layer_stacked(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        &[("A_score_in", step0_f.min(max_f)), ("A_num_pos_switch", position_switch_f)],
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }

                if state.result_page == result_page::SCORE
                    && let Some((scene, layer)) = r01.find_layer("L_Result_sco_combo")
                {
                    let mut overrides = SurfRideOverrides::default();
                    overrides.numbers
                        .insert("C_score_max_combo_num".into(), NumberOverride::Int(u64::from(state.max_combo)));
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::COMBO_CARD);
                    render_layer(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        step0_f.min(max_f),
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }

                // Page 0 bottom-left card: `L_Result_chara_flv` (character rank & gauge).
                // Page 1 bottom-left card: `L_Result_player_info` (equipped skill + net gauge bonus).
                if state.result_page == result_page::DETAIL {
                    if let Some((scene, layer)) = r01.find_layer("L_Result_player_info") {
                        let mut overrides = SurfRideOverrides::default();
                        Self::apply_skill_data_overrides(&mut overrides, "LINK_ref_skillData", state);
                        overrides.texts.insert("TXT_skill_name".into(), state.skill_name.to_owned());
                        overrides.texts.insert("TXT_skill_detail".into(), state.skill_detail.to_owned());
                        let bonus_points = state.skill_bonus_gauge_points.round() as i64;
                        overrides.scoped_visible
                            .insert(("C_SkillResult_ref".into(), "C_death".into()), state.track_failed);
                        overrides.scoped_visible.insert(
                            ("C_SkillResult_ref".into(), "C_skill_num_plus".into()),
                            !state.track_failed && bonus_points >= 0,
                        );
                        overrides.scoped_visible.insert(
                            ("C_SkillResult_ref".into(), "C_skill_num_minus".into()),
                            !state.track_failed && bonus_points < 0,
                        );
                        overrides.scoped_numbers.insert(
                            ("C_SkillResult_ref".into(), "C_skill_num_plus".into()),
                            NumberOverride::Int(bonus_points.unsigned_abs()),
                        );
                        overrides.scoped_numbers.insert(
                            ("C_SkillResult_ref".into(), "C_skill_num_minus".into()),
                            NumberOverride::Int(bonus_points.unsigned_abs()),
                        );
                        let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::SKILL_CARD);
                        render_layer(
                            framebuffer,
                            r01,
                            [scene.width, scene.height],
                            layer,
                            Some("A_score_in"),
                            step0_f.min(max_f),
                            viewport,
                            self,
                            &overrides,
                            text_slots,
                        );
                    }
                } else if let Some((scene, layer)) = r01.find_layer("L_Result_chara_flv") {
                    let mut overrides = SurfRideOverrides::default();
                    overrides.visible.insert("DIS_max".into(), false);
                    overrides.visible.insert("C_arrow".into(), false);
                    overrides.visible.insert("NUM_chara_flvgauge_up".into(), false);
                    overrides.numbers
                        .insert("NUM_chara_flvgauge".into(), NumberOverride::Int(u64::from(state.player_level.max(1))));
                    overrides.crop_index0.insert("C_chara_flvgauge_body".into(), CHARACTER_RANK_GAUGE_CROP);
                    overrides.texts.insert("TXT_charal_name".into(), String::new());
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::CHARACTER_RANK_CARD);
                    let gauge_f = (state.gauge_blocks / CHARACTER_RANK_GAUGE_BLOCKS).clamp(MINIMUM_CHARACTER_RANK_GAUGE, 1.0) * CHARACTER_RANK_GAUGE_FRAMES;
                    render_layer_stacked(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        &[
                            ("A_score_in", (step0_f + CHARACTER_RANK_CARD_FRAME_OFFSET).min(max_f)),
                            ("A_switch_status", 0.0),
                            ("A_flv_gauge_up", gauge_f),
                        ],
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }
            }

            // Step 1 (`result_frame >= 215`): RANK (Page 0 only) + RATING + VERSION OVER POWER.
            if result_frame >= start_frame::RANK {
                let step1_f = result_frame - start_frame::RANK;

                if state.result_page == result_page::SCORE
                    && let Some((scene, layer)) = r01.find_layer("L_Result_sco_rank")
                {
                    let mut overrides = SurfRideOverrides::default();
                    overrides.visible.insert("new_base".into(), false);
                    overrides.scoped_visible.insert(("LINK_ref_Result_rank".into(), "C_BG_control_00".into()), false);
                    overrides.scoped_visible.insert(("LINK_ref_Result_rank".into(), "Cast_17211".into()), false);
                    let rank_animation = score_to_rank_animation(state.score);
                    let rank_end = r01
                        .find_layer("L_Result_rank")
                        .map_or(RANK_END_FRAME_WITHOUT_LAYER, |(_, l)| animation_end_frame(l, rank_animation).max(minimum_end_frame::RANK));
                    // Stack `A_loop_0` (positions `C_sco_rank_control` at `(0,0,-316)`) underneath
                    // `A_in_<rank>`, then stack `A_loop_sss`/`aaa`/`bbb` once entrance completes so
                    // the rank letters remain visible while their glow loops.
                    overrides.reference_animations.insert("LINK_ref_Result_rank".into(), ("A_loop_0".into(), 0.0));
                    let mut extra = vec![(rank_animation.to_owned(), step1_f.min(rank_end))];
                    if step1_f > rank_end {
                        let loop_animation = score_to_rank_loop_animation(state.score);
                        let lp_max = r01
                            .find_layer("L_Result_rank")
                            .map_or(RANK_LOOP_FRAMES_WITHOUT_LAYER, |(_, l)| animation_end_frame(l, loop_animation).max(1.0));
                        extra.push((loop_animation.to_owned(), (step1_f - rank_end).rem_euclid(lp_max)));
                    }
                    overrides.reference_extra_animations.insert("LINK_ref_Result_rank".into(), extra);
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::RANK_CARD);
                    render_layer(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        step1_f.min(max_f),
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }

                let effect_rating = state.player_rating.max(0.0);
                let color_f = state
                    .database
                    .map_or_else(|| rating_to_color_frame(effect_rating), |d| d.rating_color_frame(effect_rating));
                let effect_f = state
                    .database
                    .map_or_else(|| rating_to_result_effect_frame(effect_rating), |d| d.rating_effect_frame(effect_rating));

                if let Some((scene, layer)) = r01.find_layer("L_Result_sco_rating") {
                    let mut overrides = SurfRideOverrides::default();
                    let r_ov = NumberOverride::FixedDecimal { value: effect_rating, fraction_digits: 2 };
                    for cast_name in RESULT_RATING_TIERS {
                        overrides.numbers.insert(cast_name.into(), r_ov);
                    }
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::RATING_CARD);
                    let ef_loop_f = looped_animation_frame(layer, "A_rating_color_ef_loop", state.animation_time);
                    let rating_change_animation = "A_rating_in_same";
                    let change_max = animation_end_frame(layer, rating_change_animation).max(minimum_end_frame::RATING_CHANGE);
                    render_layer_stacked(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        &[
                            ("A_score_in", step1_f.min(max_f)),
                            ("A_rating_color_change", color_f),
                            ("A_rating_eff_change", effect_f),
                            ("A_rating_color_ef_loop", ef_loop_f),
                            (rating_change_animation, step1_f.min(change_max)),
                        ],
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }

                if let Some((scene, layer)) = r01.find_layer("L_Result_sco_ver_overpower") {
                    let mut overrides = SurfRideOverrides::default();
                    let (overpower_value, percent_value) =
                        (state.player_overpower.max(0.0), state.player_overpower_percent.clamp(0.0, 100.0));
                    let overpower_override = NumberOverride::FixedDecimal { value: overpower_value, fraction_digits: 2 };
                    let percent_override = NumberOverride::FixedDecimal { value: percent_value, fraction_digits: 2 };
                    for cast_name in RESULT_RATING_TIERS {
                        overrides.scoped_numbers
                            .insert(("L_Result_sco_overpower_font_head".into(), cast_name.into()), overpower_override);
                        overrides.scoped_numbers
                            .insert(("C_overpower_num_pos_digit_head".into(), cast_name.into()), percent_override);
                    }
                    overrides.visible.insert("L_Result_sco_percent_font_head".into(), true);
                    overrides.visible.insert("Small_base_v250".into(), false);
                    overrides.visible.insert("L_Result_sco_rating_small_num".into(), false);
                    overrides.visible.insert("C_rating_arrow".into(), false);
                    overrides.visible.insert("C_hide".into(), false);
                    overrides.visible.insert("L_verop_logo".into(), self.version_logo.is_some());
                    let overpower_integer_digits = if overpower_value >= 100_000.0 {
                        5.0
                    } else if overpower_value >= 10_000.0 {
                        4.0
                    } else if overpower_value >= 1_000.0 {
                        3.0
                    } else if overpower_value >= 100.0 {
                        2.0
                    } else if overpower_value >= 10.0 {
                        1.0
                    } else {
                        0.0
                    };
                    let percent_digits = if percent_value >= 100.0 {
                        2.0
                    } else if percent_value >= 10.0 {
                        1.0
                    } else {
                        0.0
                    };
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::OVERPOWER_CARD);
                    let effect_max = animation_end_frame(layer, "A_rating_eff_change").max(minimum_end_frame::OVERPOWER_EFFECT);
                    let ef_loop_f = looped_animation_frame(layer, "A_rating_color_ef_loop", state.animation_time);
                    render_layer_stacked(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        &[
                            ("A_score_in", step1_f.min(max_f)),
                            ("A_rating_color_change", color_f),
                            ("A_rating_eff_change", effect_f.min(effect_max)),
                            ("A_rating_color_ef_loop", ef_loop_f),
                            ("A_overpower_num_pos_digit", overpower_integer_digits),
                            ("A_overpower_percent_pos_digit", percent_digits),
                        ],
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }
            }

            // Step 2 (`res_frame >= 275`): AWARD lamps (`CLEAR` + `FULL COMBO` / `ALL JUSTICE` / `AJC`)
            // on Page 0 only.
            if state.result_page == result_page::SCORE
                && result_frame >= start_frame::AWARD
                && let Some((scene, layer)) = r01.find_layer("L_Result_sco_award")
            {
                let step2_f = result_frame - start_frame::AWARD;
                let right_award = if state.is_all_justice_critical {
                    Some(("A_in_AJC", "C_sco_award_all_AJC_pos"))
                } else if state.is_all_justice {
                    Some(("A_in_perfect", "C_sco_award_all_perfect_pos"))
                } else if state.is_full_combo {
                    Some(("A_in_fullcombo", "C_sco_award_all_full_combo_pos"))
                } else {
                    None
                };
                if cleared || right_award.is_some() {
                    let mut overrides = SurfRideOverrides::default();
                    overrides.visible.insert("C_sco_new".into(), false);
                    overrides.visible.insert("C_sco_full_chain_head".into(), false);
                    overrides.visible.insert("C_sco_full_chain_OM_head".into(), false);
                    if cleared {
                        // `PAT_sco_award_clear` defaults to `c0=1` (transparent slot); index `2`
                        // selects `CHU_UI_Result_score_batch` crop 6 (vivid gold `CLEAR`).
                        overrides.crop_index0.insert("PAT_sco_award_clear".into(), CLEAR_AWARD_CROP);
                        overrides.crop_index0.insert("PAT_sco_award_clear_eff_00".into(), CLEAR_AWARD_CROP);
                    } else {
                        overrides.visible.insert("C_sco_clear_head".into(), false);
                    }
                    let active_right_head = right_award.map(|(_, h)| h);
                    for head in [
                        "C_sco_award_all_AJC_pos",
                        "C_sco_award_all_perfect_pos",
                        "C_sco_award_all_full_combo_pos",
                    ] {
                        if active_right_head != Some(head) {
                            overrides.visible.insert(head.into(), false);
                        }
                    }

                    let mut award_animations: Vec<(&str, f32)> = vec![("A_score_in", step2_f.min(AWARD_CARD_END_FRAME))];
                    if cleared {
                        let max_f = animation_end_frame(layer, "A_in_clear").max(minimum_end_frame::CLEAR_AWARD);
                        award_animations.push(("A_in_clear", step2_f.min(max_f)));
                    }
                    if let Some((award_animation, right_head)) = right_award {
                        let stagger = if cleared { SECOND_AWARD_DELAY_FRAMES } else { 0.0 };
                        if step2_f >= stagger {
                            let max_f = animation_end_frame(layer, award_animation).max(minimum_end_frame::SECOND_AWARD);
                            award_animations.push((award_animation, (step2_f - stagger).min(max_f)));
                        } else {
                            overrides.visible.insert(right_head.into(), false);
                        }
                    }
                    render_layer_stacked(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        &award_animations,
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }
            }

            // Step 3 (`res_frame >= 315`):
            // - Page 0: `L_Result_sco_judge` (`J-CRITICAL`/`JUSTICE`/`ATTACK`/`MISS`/`FAST`/`LATE`).
            // - Page 1: `L_Result_sco_notes` (Fast/Late detail distribution + TAP/HOLD/SLIDE/AIR/FLICK accuracy).
            if result_frame >= start_frame::DETAIL {
                let step3_f = result_frame - start_frame::DETAIL;
                if state.result_page == result_page::DETAIL {
                    if let Some((scene, layer)) = r01.find_layer("L_Result_sco_notes") {
                        let mut overrides = SurfRideOverrides::default();
                        overrides.numbers.insert("NUM_Fast".into(), NumberOverride::Int(u64::from(state.fast)));
                        overrides.numbers.insert("NUM_Late".into(), NumberOverride::Int(u64::from(state.late)));
                        overrides.numbers
                            .insert("NUM_Fast_Attack".into(), NumberOverride::Int(u64::from(state.fast_late_detail[0])));
                        overrides.numbers
                            .insert("NUM_Fast_Justice".into(), NumberOverride::Int(u64::from(state.fast_late_detail[1])));
                        overrides.numbers
                            .insert("NUM_Fast_JC".into(), NumberOverride::Int(u64::from(state.fast_late_detail[2])));
                        overrides.numbers
                            .insert("NUM_Late_JC".into(), NumberOverride::Int(u64::from(state.fast_late_detail[3])));
                        overrides.numbers
                            .insert("NUM_Late_Juctice".into(), NumberOverride::Int(u64::from(state.fast_late_detail[4])));
                        overrides.numbers
                            .insert("NUM_Late_Attack".into(), NumberOverride::Int(u64::from(state.fast_late_detail[5])));

                        let percent_references = [
                            "REF_num_Percent_Tap",
                            "REF_num_Percent_Hold",
                            "REF_num_Percent_Slide",
                            "REF_num_Percent_Air",
                            "REF_num_Percent_Flick",
                        ];
                        for (category_index, reference_name) in percent_references.iter().enumerate() {
                            if let Some(percent) = state.note_type_accuracy[category_index] {
                                overrides.scoped_visible
                                    .insert(((*reference_name).to_owned(), "C_notes_ref_hide_line".into()), false);
                                overrides.scoped_visible
                                    .insert(((*reference_name).to_owned(), "C_notes_percent_num".into()), true);
                                overrides.scoped_numbers.insert(
                                    ((*reference_name).to_owned(), "C_notes_percent_num".into()),
                                    NumberOverride::FixedDecimal { value: percent, fraction_digits: 2 },
                                );
                            } else {
                                overrides.scoped_visible
                                    .insert(((*reference_name).to_owned(), "C_notes_ref_hide_line".into()), true);
                                overrides.scoped_visible
                                    .insert(((*reference_name).to_owned(), "C_notes_percent_num".into()), false);
                            }
                        }

                        // Populate all 20 note-type x judgment cells (`notes_num_{Jc,Justice,Attack,Miss}/REF_num_*`).
                        let judge_groups = [
                            "notes_num_Jc",
                            "notes_num_Justice",
                            "notes_num_Attack",
                            "notes_num_Miss",
                        ];
                        let category_references = [
                            "REF_num_Tap",
                            "REF_num_Hold",
                            "REF_num_Slide",
                            "REF_num_Air",
                            "REF_num_Flick",
                        ];
                        for (category_index, category_reference) in category_references.iter().enumerate() {
                            let category_has_notes = state.note_type_accuracy[category_index].is_some();
                            for (j_index, j_group) in judge_groups.iter().enumerate() {
                                let scope_key = format!("{j_group}/{category_reference}");
                                let count = u64::from(state.note_type_counts[category_index][j_index]);
                                overrides.scoped_visible
                                    .insert((scope_key.clone(), "C_notes_ref_hide_line_score".into()), !category_has_notes);
                                overrides.scoped_visible
                                    .insert((scope_key.clone(), "C_notes_score_num".into()), category_has_notes);
                                overrides.scoped_numbers.insert(
                                    (scope_key, "C_notes_score_num".into()),
                                    NumberOverride::Int(count),
                                );
                            }
                        }

                        // Compute normalized bar heights (`0..=100` frames) for the 7 timing distribution bars.
                        let total_judged = state.total_notes.max(1) as f32;
                        let bar_f = |n: u32| -> f32 { ((n as f32 / total_judged) * DISTRIBUTION_BAR_FRAMES).clamp(0.0, DISTRIBUTION_BAR_FRAMES) };
                        let exact_jc = state
                            .justice_critical
                            .saturating_sub(state.fast_late_detail[2] + state.fast_late_detail[3]);
                        let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::DETAIL_CARD);
                        render_layer_stacked(
                            framebuffer,
                            r01,
                            [scene.width, scene.height],
                            layer,
                            &[
                                ("A_score_in", step3_f.min(max_f)),
                                ("A_FAST_Graf_01_Filled", bar_f(state.fast_late_detail[0])),
                                ("A_FAST_Graf_00_Filled", bar_f(state.fast_late_detail[1])),
                                ("A_JS_Graf_00_Filled", bar_f(state.fast_late_detail[2])),
                                ("A_JS_Graf_01_Filled", bar_f(exact_jc)),
                                ("A_JS_Graf_02_Filled", bar_f(state.fast_late_detail[3])),
                                ("A_LATE_Graf_00_Filled", bar_f(state.fast_late_detail[4])),
                                ("A_LATE_Graf_01_Filled", bar_f(state.fast_late_detail[5])),
                            ],
                            viewport,
                            self,
                            &overrides,
                            text_slots,
                        );
                    }
                } else if let Some((scene, layer)) = r01.find_layer("L_Result_sco_judge") {
                    let mut overrides = SurfRideOverrides::default();
                    overrides.scoped_numbers.insert(
                        ("C_judge_00".into(), "C_judge_00_num".into()),
                        NumberOverride::Int(u64::from(state.justice_critical)),
                    );
                    overrides.scoped_numbers.insert(
                        ("C_judge_01".into(), "C_judge_01_num".into()),
                        NumberOverride::Int(u64::from(state.justice)),
                    );
                    overrides.scoped_numbers.insert(
                        ("C_judge_02".into(), "C_judge_01_num".into()),
                        NumberOverride::Int(u64::from(state.attack)),
                    );
                    overrides.scoped_numbers.insert(
                        ("C_judge_03".into(), "C_judge_01_num".into()),
                        NumberOverride::Int(u64::from(state.miss)),
                    );
                    overrides.numbers.insert("NUM_Fast".into(), NumberOverride::Int(u64::from(state.fast)));
                    overrides.numbers.insert("NUM_Late".into(), NumberOverride::Int(u64::from(state.late)));
                    let max_f = animation_end_frame(layer, "A_score_in").max(minimum_end_frame::JUDGMENT_CARD);
                    render_layer(
                        framebuffer,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        step3_f.min(max_f),
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }
            }
        }

        // Page 2 (`state.result_page == 2` and `res_frame >= 170`): `CHU_UI_Result_02_v10.srd`
        // (Map / Clear Bonus / Block Stock summary page).
        if state.result_page == result_page::MAP
            && result_frame >= start_frame::MAP_PAGE
            && let Some(r02) = &result.result_02
        {
            let page2_f = result_frame - start_frame::MAP_PAGE;
            let clear_steps = if cleared {
                let mut s = map_steps::CLEAR;
                if state.is_all_justice {
                    s += map_steps::ALL_JUSTICE;
                } else if state.is_full_combo {
                    s += map_steps::FULL_COMBO;
                }
                if state.score >= map_steps::HIGH_SCORE_THRESHOLD {
                    s += map_steps::HIGH_SCORE;
                }
                s
            } else {
                map_steps::FAILED
            };
            let filled_stocks = if state.track_failed {
                0u64
            } else {
                (state.gauge_blocks.floor() as u64).min(u64::from(state.gauge_max_blocks.clamp(1, MAXIMUM_GAUGE_BLOCKS)))
            };
            for (lname, animation) in [
                ("L_Result_base", "A_in"),
                ("L_Result_map_common", "A_in_1"),
                ("L_Result_BlockStock", "A_in"),
                ("L_Result_clear_bonus", "A_in"),
                ("L_Result_step", "A_in"),
            ] {
                if let Some((scene, layer)) = r02.find_layer(lname) {
                    let mut overrides = SurfRideOverrides::default();
                    match lname {
                        "L_Result_clear_bonus" => {
                            overrides.numbers.insert("C_bonus_num".into(), NumberOverride::Int(clear_steps));
                        }
                        "L_Result_BlockStock" => {
                            overrides.numbers.insert("NUM_BlockStock".into(), NumberOverride::Int(filled_stocks));
                        }
                        "L_Result_step" => {
                            overrides.numbers.insert("C_step_num_suc".into(), NumberOverride::Int(clear_steps));
                        }
                        "L_Result_map_common" => {
                            if let Some(icon) = state.character_icon_texture {
                                overrides.textures.insert("C_mapicon_dummy".into(), TextureOverride { texture: icon, source: None });
                            } else {
                                overrides.visible.insert("C_mapicon_dummy".into(), false);
                            }
                        }
                        _ => {}
                    }
                    let effect_animation = if layer.animation_index_by_name.contains_key(animation) {
                        Some(animation)
                    } else {
                        layer.animations.first().map(|a| a.name.as_str())
                    };
                    let max_f = effect_animation.map_or(MAP_PAGE_END_FRAME_WITHOUT_ANIMATION, |a| animation_end_frame(layer, a).max(1.0));
                    render_layer(
                        framebuffer,
                        r02,
                        [scene.width, scene.height],
                        layer,
                        effect_animation,
                        page2_f.min(max_f),
                        viewport,
                        self,
                        &overrides,
                        text_slots,
                    );
                }
            }
        }

        // Phase 2 clear gauge burst effect (`L_Result_gauge_eff` in `CHU_UI_Result_05_v10.srd`).
        if cleared
            && let Some(r05) = &result.result_05
            && let Some((scene, layer)) = r05.find_layer("L_Result_gauge_eff")
        {
            let max_f = animation_end_frame(layer, "A_Block_inout").max(minimum_end_frame::GAUGE_BURST);
            if result_frame < max_f {
                let overrides = SurfRideOverrides::default();
                render_layer(
                    framebuffer,
                    r05,
                    [scene.width, scene.height],
                    layer,
                    Some("A_Block_inout"),
                    result_frame,
                    viewport,
                    self,
                    &overrides,
                    text_slots,
                );
            }
        }

        // Phase 2 clear/fail banner (`L_Result_success`): plays on its own from frame 0 and exits
        // completely once `A_success_00_in` (121f) / `A_failed_in` (100f) finishes.
        if let Some(r00) = &result.result_00
            && let Some((scene, layer)) = r00.find_layer("L_Result_success")
        {
            let animation = if cleared { "A_success_00_in" } else { "A_failed_in" };
            let max_f = animation_end_frame(layer, animation).max(minimum_end_frame::OUTCOME_BANNER);
            if result_frame < max_f {
                let mut overrides = SurfRideOverrides::default();
                overrides.visible.insert("C_Tournament".into(), false);
                render_layer(
                    framebuffer,
                    r00,
                    [scene.width, scene.height],
                    layer,
                    Some(animation),
                    result_frame,
                    viewport,
                    self,
                    &overrides,
                    text_slots,
                );
            }
        }
    }
}
