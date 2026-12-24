//! Gameplay HUD: difficulty wings, gauge, song panel, player card, avatar, skill cut-in and intro movie.

use chunithm_avatar::motion::{AvatarPlayState, SongOutcome, finish_motion, play_motion, window_motion};
use chunithm_gameplay::{AwardTiming, PreChartIntroTimeline};
use chunithm_surfride::{ANIMATION_FRAMES_PER_SECOND, SurfRideTextSlot, animation_end_frame, looped_animation_frame};
use chunithm_surfride::player::{NumberOverride, SurfRideOverrides, TextureOverride, render_layer, render_layer_stacked, render_layer_with_overlay};
use crate::display_values::{map_difficulty_to_surfride_crop, parse_level_display, rating_tier, rating_to_aura_tier_frame, rating_to_color_frame, trophy_cast_scene_rectangle};
use crate::loading::ChunithmSurfRideHud;
use crate::play_state::{ChunithmHudState, MAXIMUM_GAUGE_BLOCKS};
use crate::{SCENE_HEIGHT, SCENE_WIDTH};
use lumina_graphics::raster::{Framebuffer, GpuTexture};

/// Last frame assumed for an animation that is missing from its layer or ends earlier.
mod minimum_end_frame {
    /// `L_Common_movie_00::A_in`.
    pub const MOVIE_ENTRANCE: f32 = 15.0;
    /// `A_skill_window_in` of the three layers of the skill cut-in.
    pub const SKILL_BACKGROUND: f32 = 200.0;
    pub const SKILL_BACKGROUND_3D: f32 = 190.0;
    pub const SKILL_CHARACTER: f32 = 200.0;
    /// The animations of `L_Playing_gauge` that show whether the song was cleared.
    pub const GAUGE_RESULT_SUCCESS: f32 = 65.0;
    pub const GAUGE_RESULT_FAILED: f32 = 20.0;
    pub const GAUGE_GAME_SUCCESS: f32 = 70.0;
    pub const GAUGE_GAME_FAILED: f32 = 40.0;
    pub const GAUGE_SUCCESS_DISPLAY: f32 = 26.0;
    /// `L_Playing_character::A_in_1`.
    pub const CHARACTER_ENTRANCE: f32 = 20.0;
    /// `A_in` and `A_out` of `L_Playing_start`.
    pub const START_BANNER_ENTRANCE: f32 = 20.0;
    pub const START_BANNER_EXIT: f32 = 20.0;
}

/// Last crop of `PAT_version`.
const HIGHEST_SKILL_VERSION_CROP: i32 = 6;

/// Above one block, a gauge this close over a whole block shows a full bar.
const WHOLE_BLOCK_TOLERANCE: f32 = 0.001;
/// Frames of `A_gauge_up` from the empty to the full bar.
const GAUGE_BAR_FRAMES: f32 = 1000.0;
/// Shares of the bar: the bar itself is hidden up to the first, its glowing tip is shown between the other two.
const MINIMUM_VISIBLE_BAR: f32 = 0.002;
const BAR_EFFECT_START: f32 = 0.01;
const BAR_EFFECT_END: f32 = 0.995;
/// Casts `C_gauge_stock_ref_00` to `C_gauge_stock_ref_11`.
const GAUGE_STOCK_BOXES: usize = 12usize;
/// How long a newly filled stock box plays its fill animation.
const FRESH_STOCK_SECONDS: f32 = 0.45;
/// Last frame of `A_gauge_stock_normal_in` and `A_gauge_stock_success_in`.
const STOCK_FILL_END_FRAME: f32 = 11.0;

/// Limits of the number in `NUM_speed`.
const MINIMUM_SHOWN_SPEED: f32 = 0.5;
const MAXIMUM_SHOWN_SPEED: f32 = 25.0;
/// [`ChunithmHudState::difficulty`] of World's End charts.
const WORLDS_END_DIFFICULTY: usize = 5;
const MAXIMUM_WORLDS_END_STARS: u32 = 5;
/// Star crops assumed when the cast is not found. With at least this many the crop is `stars * 2 - 1`, otherwise `stars - 1`.
const WORLDS_END_STAR_CROPS: i32 = 10;

/// Trophy banner in pixels. Dual-row `608x148` atlases hold the primary banner in the top `608x72`.
mod trophy_banner {
    pub const WIDTH: f32 = 608.0;
    pub const HEIGHT: f32 = 72.0;
    /// A texture higher than this and at least this wide is a dual-row atlas.
    pub const SINGLE_ROW_MAXIMUM_HEIGHT: u32 = 100;
    pub const DUAL_ROW_MINIMUM_WIDTH: u32 = 500;
}

/// Last rarity plate of `C_player_character_title_rank`.
const HIGHEST_TROPHY_RARITY: i32 = 10;

/// Lowest [`ChunithmHudState::trophy_rare_type`] that gets each overlay of `CHU_UI_Character_title_rank_00_v10`.
mod trophy_effect_rarity {
    /// `L_title_sp_effect_cmn`.
    pub const SHIMMER: u32 = 3;
    /// `L_title_sp_effect_00`.
    pub const FIRST_SPECIAL_EFFECT: u32 = 4;
    /// `L_title_sp_effect_01`.
    pub const SECOND_SPECIAL_EFFECT: u32 = 5;
}

/// Frame of `A_level_disp` drawn for players without a rating aura.
const LEVEL_DISPLAY_FRAME: f32 = 1.0;
/// Last crop of `C_start_tracks_num`, which starts at track 1.
const HIGHEST_TRACK_NUMBER_CROP: u32 = 8;

/// Selects which subset of gameplay HUD layers [`ChunithmHud::render_pass`] draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudRenderPass {
    /// All HUD layers in one pass (used for intro, clear celebration, result screen, and tests).
    All,
    /// Event-driven gameplay HUD layers cached on the GPU (`difficulty`, `gauge`, `music`,
    /// `character`, and non-aura `player`).
    StaticGameplay,
    /// Per-frame animated gameplay HUD layers (`L_Playing_Avatar`, rating aura `L_Playing_player`,
    /// and trophy shimmer overlays).
    LiveGameplay,
}

impl ChunithmSurfRideHud {
    #[must_use]
    pub const fn has_result_surfride(&self) -> bool {
        self.result_00.is_some() && self.result_01.is_some()
    }

    /// Renders a decoded BGA video frame through official `CHU_UI_Common_movie_00.srd`
    /// (`L_Common_movie_00::C_movie_dummy`), falling back to a full-viewport quad if absent.
    pub fn render_bga_movie(
        &self,
        framebuffer: &mut Framebuffer,
        viewport: [f32; 4],
        frame_texture: &GpuTexture,
        song_time: f32,
    ) {
        if let Some(common_movie_project) = &self.common_movie
            && let Some((scene, layer)) = common_movie_project.find_layer("L_Common_movie_00")
        {
            let mut overrides = SurfRideOverrides::default();
            overrides.textures
                .insert("C_movie_dummy".into(), TextureOverride { texture: frame_texture, source: None });
            let in_max = animation_end_frame(layer, "A_in").max(minimum_end_frame::MOVIE_ENTRANCE);
            let f = (song_time * ANIMATION_FRAMES_PER_SECOND).clamp(0.0, in_max);
            let mut dummy_slots = Vec::new();
            render_layer(
                framebuffer,
                common_movie_project,
                [scene.width, scene.height],
                layer,
                Some("A_in"),
                f,
                viewport,
                self,
                &overrides,
                &mut dummy_slots,
            );
            return;
        }
        let [x, y, w, h] = viewport;
        framebuffer.blit_2d_quad_clamped_flipped(
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
            frame_texture,
            (0.0, 0.0, frame_texture.width as f32, frame_texture.height as f32),
            [[1.0; 4]; 4],
            lumina_graphics::raster::BlendMode::Alpha,
            false,
            false,
        );
    }

    /// Applies the official `L_SkillData` icon overrides (`chusanApp.exe:0xc750f0`) onto a
    /// referenced skill icon cast (`LINK_ref_skill` or `LINK_ref_skillData`):
    /// - switches between `DIS_skill` and `DIS_PAT_skill_limit` based on `skill_use_limit`
    /// - populates `DIS_NUM_limit` or `DIS_infinity` when `skill_use_limit` is enabled
    /// - sets `PAT_version` when `skill_version > 0`
    /// - hides `C_SkillSeedData_control` (seed-only sub-tree).
    pub(crate) fn apply_skill_data_overrides<'a>(
        overrides: &mut SurfRideOverrides<'a>,
        reference_cast: &str,
        state: &ChunithmHudState<'a>,
    ) {
        let scope = |cast: &str| (reference_cast.to_owned(), cast.to_owned());
        overrides.scoped_visible.insert(scope("C_SkillSeedData_control"), false);

        if let Some(skill) = state.skill_texture {
            overrides.scoped_textures.insert(scope("DIS_skill"), TextureOverride { texture: skill, source: None });
            overrides.scoped_visible.insert(scope("DIS_skill"), true);
            overrides.scoped_visible.insert(scope("DIS_PAT_skill_limit"), false);
            overrides.scoped_visible.insert(scope("DIS_NUM_limit"), false);
            overrides.scoped_visible.insert(scope("DIS_infinity"), false);
        } else if let Some(crop_index) = state.skill_crop_index {
            if state.skill_use_limit {
                overrides.scoped_visible.insert(scope("DIS_skill"), false);
                overrides.scoped_visible.insert(scope("DIS_PAT_skill_limit"), true);
                overrides.scoped_crop_index0.insert(scope("DIS_PAT_skill_limit"), crop_index);
                if state.skill_use_number > 0 {
                    overrides.scoped_visible.insert(scope("DIS_NUM_limit"), true);
                    overrides.scoped_numbers
                        .insert(scope("DIS_NUM_limit"), NumberOverride::Int(u64::from(state.skill_use_number)));
                    overrides.scoped_visible.insert(scope("DIS_infinity"), false);
                } else {
                    overrides.scoped_visible.insert(scope("DIS_NUM_limit"), false);
                    overrides.scoped_visible.insert(scope("DIS_infinity"), true);
                }
            } else {
                overrides.scoped_visible.insert(scope("DIS_skill"), true);
                overrides.scoped_crop_index0.insert(scope("DIS_skill"), crop_index);
                overrides.scoped_visible.insert(scope("DIS_PAT_skill_limit"), false);
                overrides.scoped_visible.insert(scope("DIS_NUM_limit"), false);
                overrides.scoped_visible.insert(scope("DIS_infinity"), false);
            }
        } else {
            overrides.scoped_visible.insert(scope("DIS_skill"), false);
            overrides.scoped_visible.insert(scope("DIS_PAT_skill_limit"), false);
            overrides.scoped_visible.insert(scope("DIS_NUM_limit"), false);
            overrides.scoped_visible.insert(scope("DIS_infinity"), false);
        }

        let has_skill = state.skill_texture.is_some() || state.skill_crop_index.is_some();
        if has_skill && state.skill_version > 0 {
            overrides.scoped_visible.insert(scope("PAT_version"), true);
            overrides.scoped_crop_index0.insert(scope("PAT_version"), state.skill_version.clamp(0, HIGHEST_SKILL_VERSION_CROP));
        } else {
            overrides.scoped_visible.insert(scope("PAT_version"), false);
        }
    }

    /// Renders all gameplay HUD layers onto `framebuffer` and returns screen-space text slots for GPUI.
    pub fn render(
        &self,
        framebuffer: &mut Framebuffer,
        viewport: [f32; 4],
        state: &ChunithmHudState<'_>,
    ) -> Vec<SurfRideTextSlot> {
        self.render_pass(framebuffer, viewport, state, HudRenderPass::All)
    }

    /// Renders either all HUD layers or the static/live split for GPU vertex caching.
    pub fn render_pass(
        &self,
        framebuffer: &mut Framebuffer,
        viewport: [f32; 4],
        state: &ChunithmHudState<'_>,
        pass: HudRenderPass,
    ) -> Vec<SurfRideTextSlot> {
        let draw_static = matches!(pass, HudRenderPass::All | HudRenderPass::StaticGameplay);
        let draw_live = matches!(pass, HudRenderPass::All | HudRenderPass::LiveGameplay);
        let mut text_slots = Vec::new();
        let difficulty_crop = map_difficulty_to_surfride_crop(state.difficulty);
        let award = AwardTiming::new(state.track_failed, state.is_all_justice, state.is_full_combo);
        let has_banner = award.banner > 0.0;
        // Age of the gauge's end-of-song animation: it waits for the banner and a further 2000 ms.
        let gauge_end_age = state.song_finish_age.map(|a| a - award.gauge_start as f32).filter(|&a| a >= 0.0);
        let in_result = state.show_result_overlay && state.result_ready_age.is_some();
        let has_skill = state.skill_crop_index.is_some() || state.skill_texture.is_some();
        // The running intro and the seconds since it started.
        let intro = (state.playing && state.song_time < 0.0)
            .then(|| PreChartIntroTimeline::new(&self.playing_00, has_skill))
            .flatten()
            .map(|timeline| (timeline, state.song_time + timeline.total_duration))
            .filter(|&(_, elapsed)| elapsed >= 0.0);
        // In `PlayMusicInfoObject`, `L_Playing_character` and `L_Playing_Avatar` stay hidden
        // during State 1 (the skill cut-in) and animate in starting at State 2 (`L_Playing_start`).
        let in_skill_cutin = intro.is_some_and(|(timeline, elapsed)| elapsed < timeline.banner_start);

        if pass == HudRenderPass::All && in_result && let Some(result_age) = state.result_ready_age {
            self.render_result_screen(framebuffer, viewport, state, result_age, &mut text_slots);
        }

        // 0. Pre-chart skill activation cut-in (`PlayMusicInfoObject` State 1 in `chusanApp.exe`:
        //    `L_Playing_skill_background` + `_3D` + `_character` with `A_skill_window_in`).
        //    Drawn BEFORE the top HUD (`L_Playing_difficulty`, `L_Playing_gauge`, `L_Playing_music`,
        //    `L_Playing_player`) matching the `.srd` layer order so the top HUD always sits on top.
        if pass == HudRenderPass::All
            && !in_result
            && has_skill
            && let Some((timeline, elapsed)) = intro
            && elapsed >= timeline.skill_start
            && elapsed < timeline.skill_start + timeline.skill_duration
        {
            let skill_f = (elapsed - timeline.skill_start) * ANIMATION_FRAMES_PER_SECOND;
            if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_skill_background") {
                let overrides = SurfRideOverrides::default();
                let max_f = animation_end_frame(layer, "A_skill_window_in").max(minimum_end_frame::SKILL_BACKGROUND);
                if skill_f < max_f {
                    render_layer(
                        framebuffer,
                        &self.playing_00,
                        [scene.width, scene.height],
                        layer,
                        Some("A_skill_window_in"),
                        skill_f,
                        viewport,
                        self,
                        &overrides,
                        &mut text_slots,
                    );
                }
            }
            if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_skill_background_3D") {
                let overrides = SurfRideOverrides::default();
                let max_f = animation_end_frame(layer, "A_skill_window_in").max(minimum_end_frame::SKILL_BACKGROUND_3D);
                if skill_f < max_f {
                    render_layer(
                        framebuffer,
                        &self.playing_00,
                        [scene.width, scene.height],
                        layer,
                        Some("A_skill_window_in"),
                        skill_f,
                        viewport,
                        self,
                        &overrides,
                        &mut text_slots,
                    );
                }
            }
            if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_skill_character") {
                let mut overrides = SurfRideOverrides::default();
                if let Some(bust) = state.character_bust_texture {
                    overrides.textures.insert("DMY_character_main".into(), TextureOverride { texture: bust, source: None });
                }
                Self::apply_skill_data_overrides(&mut overrides, "LINK_ref_skillData", state);
                overrides.texts.insert("TXT_skill_name".into(), state.skill_name.to_owned());
                overrides.texts.insert("TXT_skill_detail".into(), state.skill_detail.to_owned());
                let max_f = animation_end_frame(layer, "A_skill_window_in").max(minimum_end_frame::SKILL_CHARACTER);
                if skill_f < max_f {
                    render_layer(
                        framebuffer,
                        &self.playing_00,
                        [scene.width, scene.height],
                        layer,
                        Some("A_skill_window_in"),
                        skill_f,
                        viewport,
                        self,
                        &overrides,
                        &mut text_slots,
                    );
                }
            }
        }

        // 1. `L_Playing_difficulty`: top wing banners, judgment header bar, shadow, zero covers.
        if draw_static
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_difficulty")
        {
            let mut overrides = SurfRideOverrides::default();
            overrides.crop_index0.insert("PAT_base_left".into(), difficulty_crop);
            overrides.crop_index0.insert("PAT_base_right".into(), difficulty_crop);
            overrides.numbers.insert("NUM_jctirical".into(), NumberOverride::Int(u64::from(state.justice_critical)));
            overrides.numbers.insert("NUM_ctirical".into(), NumberOverride::Int(u64::from(state.justice)));
            overrides.numbers.insert("NUM_attack".into(), NumberOverride::Int(u64::from(state.attack)));
            overrides.numbers.insert("NUM_miss".into(), NumberOverride::Int(u64::from(state.miss)));
            // `DIS_*_zero` black rects hide zero judgment counts just like the real arcade client.
            overrides.visible.insert("DIS_jctirical_zero".into(), state.justice_critical == 0);
            overrides.visible.insert("DIS_ctirical_zero".into(), state.justice == 0);
            overrides.visible.insert("DIS_attack_zero".into(), state.attack == 0);
            overrides.visible.insert("DIS_miss_zero".into(), state.miss == 0);
            let loop_frame = looped_animation_frame(layer, "A_loop", state.animation_time);
            render_layer(
                framebuffer,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                loop_frame,
                viewport,
                self,
                &overrides,
                &mut text_slots,
            );
        }

        // 2. `L_Playing_gauge`: back-meter (`GrayBase`), animated gauge bar (`C_gauge_body_00` +
        //    `C_gauge_eff_00`), `DMY_Frame` art overlay, 12 stock blocks, MAX COMBO & SCORE `CNUM`.
        if draw_static
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_gauge")
        {
            let mut overrides = SurfRideOverrides::default();
            let max_blocks = usize::from(state.gauge_max_blocks.clamp(1, MAXIMUM_GAUGE_BLOCKS));
            let clear_threshold = usize::from(state.gauge_clear_blocks.clamp(1, MAXIMUM_GAUGE_BLOCKS));
            let total_blocks = if state.track_failed {
                0.0
            } else {
                state.gauge_blocks.clamp(0.0, max_blocks as f32)
            };
            let filled_stocks = (total_blocks.floor() as usize).min(max_blocks);
            let cleared = !state.track_failed && filled_stocks >= clear_threshold;
            let bar_fraction = if filled_stocks >= max_blocks || (total_blocks >= 1.0 && total_blocks.fract() < WHOLE_BLOCK_TOLERANCE) {
                1.0
            } else {
                total_blocks.fract().clamp(0.0, 1.0)
            };
            let gauge_frame = bar_fraction * GAUGE_BAR_FRAMES;

            overrides.crop_index0.insert("C_gauge_body_00".into(), i32::from(cleared));
            overrides.fill_ratio_x.insert("C_gauge_body_00".into(), bar_fraction);
            overrides.visible.insert("C_gauge_body_00".into(), bar_fraction > MINIMUM_VISIBLE_BAR);
            overrides.visible.insert("C_gauge_eff_00".into(), bar_fraction > BAR_EFFECT_START && bar_fraction < BAR_EFFECT_END);
            overrides.crop_index0.insert("C_gauge_body_effect".into(), i32::from(cleared));
            overrides.fill_ratio_x.insert("C_gauge_body_effect".into(), bar_fraction);

            let mut gauge_animations: Vec<(&str, f32)> = vec![("A_gauge_up", gauge_frame)];
            if in_result && let Some(result_age) = state.result_ready_age {
                let result_f = (result_age * ANIMATION_FRAMES_PER_SECOND).max(0.0);
                if cleared {
                    let max_f = animation_end_frame(layer, "A_result_success").max(minimum_end_frame::GAUGE_RESULT_SUCCESS);
                    gauge_animations.push(("A_result_success", result_f.min(max_f)));
                } else {
                    let max_f = animation_end_frame(layer, "A_result_failed").max(minimum_end_frame::GAUGE_RESULT_FAILED);
                    gauge_animations.push(("A_result_failed", result_f.min(max_f)));
                }
            } else if let Some(end_age) = gauge_end_age {
                let fin_f = end_age * ANIMATION_FRAMES_PER_SECOND;
                if cleared {
                    let max_f = animation_end_frame(layer, "A_game_success").max(minimum_end_frame::GAUGE_GAME_SUCCESS);
                    gauge_animations.push(("A_game_success", fin_f.min(max_f)));
                } else {
                    let max_f = animation_end_frame(layer, "A_game_failed").max(minimum_end_frame::GAUGE_GAME_FAILED);
                    gauge_animations.push(("A_game_failed", fin_f.min(max_f)));
                }
            } else if cleared {
                let max_f = animation_end_frame(layer, "A_success_disp").max(minimum_end_frame::GAUGE_SUCCESS_DISPLAY);
                let display_f = state.clear_reached_age.map_or(max_f, |a| (a * ANIMATION_FRAMES_PER_SECOND).clamp(0.0, max_f));
                gauge_animations.push(("A_success_disp", display_f));
                overrides.visible.insert("C_gauge_result_txt_head".into(), false);
                overrides.visible.insert("C_result_max_flash_head".into(), false);
            } else {
                overrides.visible.insert("C_gauge_body_effect".into(), false);
                overrides.visible.insert("C_gauge_result_txt_head".into(), false);
                overrides.visible.insert("C_gauge_box_success_action_head".into(), false);
                overrides.visible.insert("C_result_max_flash_head".into(), false);
            }

            if let Some(frame) = state.frame_texture {
                overrides.textures.insert("DMY_Frame".into(), TextureOverride { texture: frame, source: None });
            }

            // Configure all 12 visible stock boxes (`C_gauge_stock_ref_00..11`).
            // `C_gauge_stock_box` starts at scale 0 in `A_loop`; playing the official fill-in
            // animation at its end frame (`11.0`) scales filled blocks to `(1, 1)` cleanly.
            for i in 0..GAUGE_STOCK_BOXES {
                let record_name = format!("C_gauge_stock_ref_{i:02}");
                let is_clear_zone = i >= clear_threshold;
                let is_filled = i < filled_stocks;
                let is_fresh = state.last_gauge_stock_index == Some(i as u8) && state.last_gauge_stock_age < FRESH_STOCK_SECONDS;
                if is_filled {
                    let animation_name = if is_clear_zone {
                        "A_gauge_stock_success_in"
                    } else {
                        "A_gauge_stock_normal_in"
                    };
                    let stock_frame = if is_fresh {
                        (state.last_gauge_stock_age * ANIMATION_FRAMES_PER_SECOND).clamp(0.0, STOCK_FILL_END_FRAME)
                    } else {
                        STOCK_FILL_END_FRAME
                    };
                    overrides.reference_animations.insert(record_name.clone(), (animation_name.into(), stock_frame));
                }
                overrides.scoped_visible.insert((record_name.clone(), "C_gauge_empty".into()), false);
                overrides.scoped_visible.insert((record_name.clone(), "C_gauge_stock_frame".into()), true);
                overrides.scoped_crop_index0
                    .insert((record_name.clone(), "C_gauge_stock_frame".into()), i32::from(is_clear_zone));
                overrides.scoped_visible.insert((record_name.clone(), "C_gauge_stock_box".into()), is_filled);
                overrides.scoped_crop_index0
                    .insert((record_name.clone(), "C_gauge_stock_box".into()), i32::from(is_clear_zone));
                overrides.scoped_visible.insert((record_name.clone(), "C_gauge_stock_box1".into()), false);
                overrides.scoped_visible
                    .insert((record_name.clone(), "DIS_clear_flag".into()), i == clear_threshold);
                overrides.scoped_visible.insert((record_name.clone(), "C_eff".into()), is_filled && is_fresh);
                overrides.scoped_visible.insert((record_name.clone(), "NUM_Block_normal".into()), false);
                overrides.scoped_visible.insert((record_name.clone(), "NUM_Block_success".into()), false);
            }

            overrides.numbers.insert("C_combo_num".into(), NumberOverride::Int(u64::from(state.max_combo)));
            overrides.numbers.insert("C_score_num".into(), NumberOverride::Int(u64::from(state.score)));

            render_layer_stacked(
                framebuffer,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                &gauge_animations,
                viewport,
                self,
                &overrides,
                &mut text_slots,
            );
        }

        // 3. `L_Playing_music`: speed/mirror, jacket, title/artist, level + plus, track number.
        if draw_static
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_music")
        {
            let mut overrides = SurfRideOverrides::default();
            overrides.visible.insert("DIS_sonic".into(), state.is_sonic);
            overrides.visible.insert("NUM_speed".into(), !state.is_sonic);
            overrides.numbers.insert(
                "NUM_speed".into(),
                NumberOverride::FixedDecimal { value: state.scroll_speed.clamp(MINIMUM_SHOWN_SPEED, MAXIMUM_SHOWN_SPEED), fraction_digits: 2 },
            );
            overrides.crop_index0.insert("PAT_mirror".into(), i32::from(state.mirror));

            if let Some(jacket) = state.jacket_texture {
                overrides.textures.insert("C_music_jacket_body".into(), TextureOverride { texture: jacket, source: None });
            }
            overrides.texts.insert("T_music_title".into(), state.title.to_owned());
            overrides.texts.insert("T_music_artist".into(), state.artist.to_owned());

            let (level_number, has_plus) = parse_level_display(state.level_text);
            let is_we = state.difficulty == WORLDS_END_DIFFICULTY;
            overrides.visible.insert("C_level_nomal".into(), !is_we);
            overrides.visible.insert("C_level_we".into(), is_we);
            overrides.visible.insert("DIS_level_LV".into(), false);
            overrides.numbers.insert("C_music_level_normal_num".into(), NumberOverride::Int(level_number));
            overrides.visible.insert("C_plus".into(), has_plus && !is_we);
            if is_we {
                let stars = state
                    .level_text
                    .chars()
                    .find(char::is_ascii_digit)
                    .and_then(|c| c.to_digit(10))
                    .unwrap_or(1)
                    .clamp(1, MAXIMUM_WORLDS_END_STARS) as i32;
                let crop_count = layer
                    .casts
                    .iter()
                    .find(|c| c.name == "C_music_box_jacket_level_box_WE_level")
                    .and_then(|c| match &c.data {
                        chunithm_surfride::model::SurfRideCastData::Image(image) => Some(image.crops0.len() as i32),
                        _ => None,
                    })
                    .unwrap_or(WORLDS_END_STAR_CROPS);
                let we_crop = if crop_count >= WORLDS_END_STAR_CROPS {
                    (stars * 2 - 1).clamp(0, crop_count - 1)
                } else {
                    (stars - 1).clamp(0, (crop_count - 1).max(0))
                };
                overrides.crop_index0.insert("C_music_box_jacket_level_box_WE_level".into(), we_crop);
                overrides.texts.insert("T_music_box_jacket_level_world_end".into(), state.we_attribute.to_owned());
            }
            overrides.numbers.insert("C_track_num".into(), NumberOverride::Int(u64::from(state.track_number.max(1))));

            let loop_frame = looped_animation_frame(layer, "A_loop", state.animation_time);
            render_layer(
                framebuffer,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                loop_frame,
                viewport,
                self,
                &overrides,
                &mut text_slots,
            );
        }

        // 4. `L_Playing_character` + `L_SkillData` (hidden during State 1 skill cut-in and on the
        //    result screen; animates in with `A_in_1` starting at State 2 `L_Playing_start`).
        if draw_static
            && !in_result
            && !in_skill_cutin
            && let Some(p01) = &self.playing_01
            && let Some((scene, layer)) = p01.find_layer("L_Playing_character")
        {
            let mut overrides = SurfRideOverrides::default();
            if let Some(bust) = state.character_bust_texture {
                overrides.textures.insert("C_character_bust".into(), TextureOverride { texture: bust, source: None });
            }
            Self::apply_skill_data_overrides(&mut overrides, "LINK_ref_skill", state);
            let in_max = animation_end_frame(layer, "A_in_1").max(minimum_end_frame::CHARACTER_ENTRANCE);
            let character_frame = if let Some((timeline, elapsed)) = intro {
                ((elapsed - timeline.banner_start) * ANIMATION_FRAMES_PER_SECOND).clamp(0.0, in_max)
            } else {
                in_max
            };
            render_layer(
                framebuffer,
                p01,
                [scene.width, scene.height],
                layer,
                Some("A_in_1"),
                character_frame,
                viewport,
                self,
                &overrides,
                &mut text_slots,
            );
        }

        let in_clear_celebration = state.song_finish_age.is_some() && has_banner;

        if draw_live
            && !in_result
            && !in_skill_cutin
            && !in_clear_celebration
            && state.show_avatar
            && let Some(p01) = &self.playing_01
            && let Some((scene, layer)) = p01.find_layer("L_Playing_Avatar")
        {
            let mut overrides = SurfRideOverrides::default();
            let av_layer = p01.find_layer("L_Common_Avatar_00").map(|(_, l)| l);
            let play_state = AvatarPlayState {
                animation_time: state.animation_time,
                playing: state.playing,
                start_banner_time: intro.map(|(timeline, elapsed)| elapsed - timeline.banner_start),
                last_miss_age: (state.miss > 0).then_some(state.last_miss_age),
                combo: state.current_combo,
                total_notes: state.total_notes,
                finish: state.song_finish_age.map(|age| (age, state.song_outcome())),
            };
            let motion = play_motion(&play_state, av_layer);
            overrides.reference_animations.insert("LINK_ref_Avatar".into(), (motion.name.into(), motion.frame));
            self.default_accessories.dress(&mut overrides, "LINK_ref_Avatar", &state.avatar_accessories);
            let window = window_motion(&play_state, layer);
            render_layer(
                framebuffer,
                p01,
                [scene.width, scene.height],
                layer,
                Some(window.name),
                window.frame,
                viewport,
                self,
                &overrides,
                &mut text_slots,
            );
        }

        // 5. `L_Playing_player` + `L_CHU_UI_Common_Rating_00`.
        let has_rating_aura_top = state.player_rating >= rating_tier::BRONZE;
        let player_in_this_pass = match pass {
            HudRenderPass::All => true,
            HudRenderPass::StaticGameplay => !has_rating_aura_top,
            HudRenderPass::LiveGameplay => has_rating_aura_top,
        };
        if let Some(player_data_project) = &self.player_data
            && let Some((scene, layer)) = player_data_project.find_layer("L_Playing_player")
        {
            if player_in_this_pass {
                let mut overrides = SurfRideOverrides::default();
                if let Some(gpu_texture) = state.nameplate_texture {
                    overrides.textures.insert("C_nameplate_dummy".into(), TextureOverride { texture: gpu_texture, source: None });
                }
                if let Some(trophy) = state.trophy_texture {
                    // Dual-row `608x148` trophy atlases pack the primary banner in the top `608x72`.
                    let source = (trophy.height > trophy_banner::SINGLE_ROW_MAXIMUM_HEIGHT && trophy.width >= trophy_banner::DUAL_ROW_MINIMUM_WIDTH).then_some((0.0, 0.0, trophy.width as f32, trophy_banner::HEIGHT));
                    overrides.textures.insert(
                        "C_player_character_title_rank".into(),
                        TextureOverride { texture: trophy, source },
                    );
                    overrides.visible.insert("C_player_character_title_rank".into(), true);
                } else if !state.trophy_text.trim().is_empty() {
                    // Use the built-in rarity plate crop on `C_player_character_title_rank` for text trophies.
                    overrides.visible.insert("C_player_character_title_rank".into(), true);
                    overrides.crop_index0.insert(
                        "C_player_character_title_rank".into(),
                        (state.trophy_rare_type as i32).clamp(0, HIGHEST_TROPHY_RARITY),
                    );
                } else {
                    overrides.visible.insert("C_player_character_title_rank".into(), false);
                }
                if let Some(icon) = state.character_icon_texture {
                    overrides.textures.insert("C_character_dmy".into(), TextureOverride { texture: icon, source: None });
                }

                overrides.texts.insert("T_player_name".into(), state.player_name.to_owned());
                let team_trimmed = state.player_team.trim();
                overrides.visible.insert("C_teamemblem".into(), !team_trimmed.is_empty());
                overrides.texts.insert("T_team_name".into(), team_trimmed.to_owned());
                // Hide ticket/emblem overlays for a clean chart preview, while driving authentic
                // rating aura & sparkle casts (`C_rating_eff`, `C_rainbow_eff`, `C_rating_eff_top`).
                overrides.visible.insert("C_ticket".into(), false);
                overrides.visible.insert("C_emblem".into(), false);
                overrides.visible.insert("C_OM_emblem".into(), false);
                overrides.visible.insert("C_star".into(), false);
                overrides.visible.insert("C_no_disp".into(), false);
                overrides.visible.insert("C_player_level_num".into(), true);
                overrides.numbers.insert("C_player_level_num".into(), NumberOverride::Int(u64::from(state.player_level)));

                let has_rating_aura = state.player_rating >= rating_tier::BRONZE;
                overrides.visible.insert("C_rating_eff".into(), has_rating_aura);
                overrides.visible.insert("C_rainbow_eff".into(), state.player_rating >= rating_tier::RAINBOW);
                overrides.visible.insert("C_rating_eff_top".into(), state.player_rating >= rating_tier::GOLD);
                overrides.visible.insert("C_rating_eff_top_up".into(), state.player_rating >= rating_tier::RAINBOW);

                // Drive `L_CHU_UI_Common_Rating_00` color tier via `A_rating_change_color`
                // using dynamic `RatingColorTableRecord.bin` when loaded.
                let tier_frame = state
                    .database
                    .map_or_else(|| rating_to_color_frame(state.player_rating), |d| d.rating_color_frame(state.player_rating));
                overrides.reference_animations
                    .insert("LINK_Ref_player_rating".into(), ("A_rating_change_color".into(), tier_frame));
                let r_ov = NumberOverride::FixedDecimal { value: state.player_rating.max(0.0), fraction_digits: 2 };
                for number_name in [
                    "C_player_rating_num_co",
                    "C_player_rating_num_br",
                    "C_player_rating_num_si",
                    "C_player_rating_num_go",
                    "C_player_rating_num_pl",
                    "C_player_rating_num_rainbow",
                    "C_player_rating_num_kiwami",
                ] {
                    overrides.scoped_numbers.insert(("LINK_Ref_player_rating".into(), number_name.into()), r_ov);
                }

                if has_rating_aura {
                    let effect_tier_frame = rating_to_aura_tier_frame(state.player_rating);
                    let loop_frame = looped_animation_frame(layer, "A_rating_color_ef_loop", state.animation_time);
                    render_layer_with_overlay(
                        framebuffer,
                        player_data_project,
                        [scene.width, scene.height],
                        layer,
                        Some("A_rating_change_eff"),
                        effect_tier_frame,
                        Some(("A_rating_color_ef_loop", loop_frame)),
                        viewport,
                        self,
                        &overrides,
                        &mut text_slots,
                    );
                } else {
                    render_layer(
                        framebuffer,
                        player_data_project,
                        [scene.width, scene.height],
                        layer,
                        Some("A_level_disp"),
                        LEVEL_DISPLAY_FRAME,
                        viewport,
                        self,
                        &overrides,
                        &mut text_slots,
                    );
                }

                // Trophy special shimmer & rotating star overlays (`CHU_UI_Character_title_rank_00_v10`).
            }
            let has_trophy = state.trophy_texture.is_some() || !state.trophy_text.trim().is_empty();
            if draw_live
                && has_trophy
                && state.trophy_rare_type >= trophy_effect_rarity::SHIMMER
                && let Some(project) = &self.trophy_rank
                && let Some((tx, ty, tw, th)) = trophy_cast_scene_rectangle(layer)
            {
                    let viewport_scale_x = viewport[2] / scene.width.max(1.0);
                    let viewport_scale_y = viewport[3] / scene.height.max(1.0);
                    let screen_cx = viewport[0] + tx * viewport_scale_x;
                    let screen_cy = viewport[1] + ty * viewport_scale_y;
                    let screen_width = tw * viewport_scale_x;
                    let screen_height = th * viewport_scale_y;
                    let trophy_viewport = [
                        screen_cx,
                        screen_cy,
                        screen_width * (SCENE_WIDTH / trophy_banner::WIDTH),
                        screen_height * (SCENE_HEIGHT / trophy_banner::HEIGHT),
                    ];
                    if let Some((scene, layer)) = project.find_layer("L_title_sp_effect_cmn") {
                        let mut overrides = SurfRideOverrides::default();
                        overrides.visible.insert("C_effect_sp_head".into(), false);
                        overrides.visible.insert("C_effect_cmn_head".into(), true);
                        let lf = looped_animation_frame(layer, "A_loop", state.animation_time);
                        render_layer(
                            framebuffer,
                            project,
                            [scene.width, scene.height],
                            layer,
                            Some("A_loop"),
                            lf,
                            trophy_viewport,
                            self,
                            &overrides,
                            &mut text_slots,
                        );
                    }
                    if state.trophy_rare_type >= trophy_effect_rarity::FIRST_SPECIAL_EFFECT
                        && let Some((scene, layer)) = project.find_layer("L_title_sp_effect_00")
                    {
                        let overrides = SurfRideOverrides::default();
                        let lf = looped_animation_frame(layer, "A_loop", state.animation_time);
                        render_layer(
                            framebuffer,
                            project,
                            [scene.width, scene.height],
                            layer,
                            Some("A_loop"),
                            lf,
                            trophy_viewport,
                            self,
                            &overrides,
                            &mut text_slots,
                        );
                    }
                    if state.trophy_rare_type >= trophy_effect_rarity::SECOND_SPECIAL_EFFECT
                        && let Some((scene, layer)) = project.find_layer("L_title_sp_effect_01")
                    {
                        let overrides = SurfRideOverrides::default();
                        let lf = looped_animation_frame(layer, "A_loop", state.animation_time);
                        render_layer(
                            framebuffer,
                            project,
                            [scene.width, scene.height],
                            layer,
                            Some("A_loop"),
                            lf,
                            trophy_viewport,
                            self,
                            &overrides,
                            &mut text_slots,
                        );
                    }
                }
            }

        // 5b. Pre-chart track start banner (`PlayMusicInfoObject` State 2 in `chusanApp.exe`:
        //     `L_Playing_start::A_in` -> 500 ms hold -> `A_out`).
        if pass == HudRenderPass::All
            && !in_result
            && let Some((timeline, elapsed)) = intro
            && elapsed >= timeline.banner_start
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_start")
        {
            let banner_t = elapsed - timeline.banner_start;
            let hold_end = timeline.banner_entrance_duration + timeline.banner_hold_duration;
            if banner_t < hold_end + timeline.banner_exit_duration {
                let mut overrides = SurfRideOverrides::default();
                overrides.crop_index0.insert("PAT_difficulty".into(), difficulty_crop);
                overrides.crop_index0.insert("C_start_tracks_num".into(), (state.track_number.saturating_sub(1).min(HIGHEST_TRACK_NUMBER_CROP)) as i32);
                overrides.numbers.insert(
                    "NUM_ClearBlock".into(),
                    NumberOverride::Int(u64::from(state.gauge_clear_blocks.clamp(1, MAXIMUM_GAUGE_BLOCKS))),
                );
                overrides.visible.insert("C_start_course_condition_head".into(), false);
                let (animation, frame) = if banner_t < hold_end {
                    let max_f = animation_end_frame(layer, "A_in").max(minimum_end_frame::START_BANNER_ENTRANCE);
                    ("A_in", (banner_t * ANIMATION_FRAMES_PER_SECOND).min(max_f))
                } else {
                    let max_f = animation_end_frame(layer, "A_out").max(minimum_end_frame::START_BANNER_EXIT);
                    ("A_out", ((banner_t - hold_end) * ANIMATION_FRAMES_PER_SECOND).min(max_f))
                };
                render_layer(
                    framebuffer,
                    &self.playing_00,
                    [scene.width, scene.height],
                    layer,
                    Some(animation),
                    frame,
                    viewport,
                    self,
                    &overrides,
                    &mut text_slots,
                );
            }
        }

        if pass == HudRenderPass::All
            && !in_result
            && let Some(finish_age) = state.song_finish_age
            && has_banner
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_clear")
        {
            let mut overrides = SurfRideOverrides::default();
            let (animation, outcome) = if state.is_all_justice {
                ("A_perfect_action", SongOutcome::AllJustice)
            } else {
                ("A_fullcombo_action", SongOutcome::FullCombo)
            };
            let motion = finish_motion(finish_age, outcome, None);
            let clear_frame = (finish_age * ANIMATION_FRAMES_PER_SECOND).min(animation_end_frame(layer, animation));
            overrides.reference_animations.insert("LINK_ref_Avatar_00".into(), (motion.name.into(), motion.frame));
            self.default_accessories.dress(&mut overrides, "LINK_ref_Avatar_00", &state.avatar_accessories);
            if !state.show_avatar {
                overrides.visible.insert("Avatar_POS_head".into(), false);
            }
            render_layer(
                framebuffer,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some(animation),
                clear_frame,
                viewport,
                self,
                &overrides,
                &mut text_slots,
            );
        }

        if let Some(fonts) = &self.rfo_fonts {
            for slot in &mut text_slots {
                if fonts.draw_text_slot(framebuffer, viewport, slot, state.animation_time) {
                    slot.rendered_by_rfo = true;
                }
            }
        }

        text_slots
    }
}
