//! Feeds the SurfRide play interface from the engine state.

use chunithm_gameplay::{ChartInformation, GameEngine};
use chunithm_gameplay::score::{JUDGMENT_COUNT, NOTE_CATEGORY_COUNT};
use chunithm_interface::ChunithmHudState;
use chunithm_surfride::SurfRideTextSlot;
use crate::assets::runtime_pack::ChunithmRuntimePack;
use lumina_graphics::raster::{Framebuffer, GpuTexture};
use lumina_play_settings::PlaySettings;

/// With two trophies set, the nameplate swaps between them this often.
const TROPHY_SWAP_SECONDS: f64 = 5.0;

const MOST_GAUGE_BLOCKS: f32 = 12.0;

/// `rare_type` from which a trophy shimmers.
const LOWEST_SHIMMERING_TROPHY_RARITY: u32 = 3;

/// Rating times 100 from which the rating has an animated aura.
const LOWEST_RATING_WITH_AURA: u16 = 1325;

/// The interface is drawn again when the gauge moves by one of these steps.
const GAUGE_KEY_STEPS_PER_BLOCK: f32 = 1000.0;

/// How often the interface is drawn again while one of the events below plays.
const REDRAWS_PER_SECOND: f64 = 60.0;

/// How long the interface keeps being drawn again after a gauge block fills.
const GAUGE_STOCK_REDRAW_SECONDS: f64 = 0.5;

/// How long the interface keeps being drawn again after the gauge reaches the clear border.
const CLEAR_REACHED_REDRAW_SECONDS: f64 = 1.25;

/// How long the interface keeps being drawn again after a miss.
const MISS_REDRAW_SECONDS: f64 = 1.5;
/// Renders the official CHUNITHM SurfRide gameplay HUD into `framebuffer` and returns screen-space text slots.
pub(crate) fn paint_chunithm_hud(
    framebuffer: &mut Framebuffer,
    pack: &ChunithmRuntimePack,
    metadata: &ChartInformation,
    engine: &GameEngine,
    settings: &PlaySettings,
    custom_jacket: Option<&GpuTexture>,
    track_number: u8,
) -> Option<Vec<SurfRideTextSlot>> {
    let hud = pack.hud()?;
    let active_trophy_id = if !settings.trophy_primary_id.is_empty() && !settings.trophy_secondary_id.is_empty() {
        if ((engine.animation_time / TROPHY_SWAP_SECONDS).floor() as u64).is_multiple_of(2) {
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
    let gauge_blocks = (f32::from(g_blocks) + g_partial).clamp(0.0, MOST_GAUGE_BLOCKS);
    let title = if metadata.title.is_empty() { "Untitled" } else { metadata.title.as_str() };
    let score = engine.display_score_u32();

    let hud_fps = settings.chunithm_fps.as_f64();
    let animation_tick = (engine.animation_time * hud_fps).floor() as u64;
    let trophy_has_shimmer = pack
        .game_data
        .catalog
        .find_trophy(active_trophy_id)
        .is_some_and(|t| t.rare_type >= LOWEST_SHIMMERING_TROPHY_RARITY);
    let in_intro = engine.playing && engine.current_time < 0.0;
    let in_finish = engine.song_finish_age.is_some();

    let render_pass = |framebuffer: &mut Framebuffer, pass: chunithm_interface::HudRenderPass| -> Vec<SurfRideTextSlot> {
        let playfield = pack.playfield_texture();
        let frame_texture = pack.load_frame_texture(&settings.frame_id);
        let nameplate_texture = pack.load_nameplate_texture(&settings.nameplate_id);
        let character = pack.load_character_texture(&settings.character_id);
        let avatar_acc_owned = pack.load_avatar_accessories(settings.avatar_accessory_ids());
        let avatar_accessories = avatar_acc_owned.each_ref().map(Option::as_ref);
        let (trophy_texture, trophy_text, trophy_rare_type) = pack.load_trophy(active_trophy_id);
        let skill_entry = pack.game_data.catalog.find_skill(&settings.skill_id);
        let skill_crop_index = skill_entry.and_then(|s| s.crop_index);
        let skill_name = skill_entry.map_or("", |s| s.name.as_str());
        let skill_detail = skill_entry.map_or("", |s| s.detail_text.as_str());
        let skill_version = skill_entry.map_or(0, |s| s.skill_version);
        let skill_use_limit = skill_entry.is_some_and(|s| s.use_limit);
        let skill_use_number = engine
            .skill_remaining_limit
            .unwrap_or_else(|| skill_entry.map_or(0, |s| s.use_number));
        let hud_difficulty = match metadata.difficulty {
            chunithm_charting::model::Difficulty::Basic => 0,
            chunithm_charting::model::Difficulty::Advanced => 1,
            chunithm_charting::model::Difficulty::Expert => 2,
            chunithm_charting::model::Difficulty::Master => 3,
            chunithm_charting::model::Difficulty::Ultima => 4,
            chunithm_charting::model::Difficulty::WorldsEnd => 5,
        };
        let gauge_specification = pack.game_data.database.gauge_specification(settings.gauge_set_id, hud_difficulty);
        let chart_key = chunithm_game_data::profile::ChunithmProfile::chart_key(title, hud_difficulty, &metadata.level);
        let chart_constant = pack
            .game_data
            .catalog
            .music
            .iter()
            .find(|m| m.title.eq_ignore_ascii_case(title))
            .and_then(|m| m.fumens.iter().find(|f| f.difficulty == metadata.difficulty))
            .map_or_else(
                || chunithm_game_data::profile::ChunithmProfile::estimate_chart_constant(&metadata.level),
                |f| f.chart_constant,
            );
        let fallback_rating = f32::from(settings.player_rating_x100) / 100.0;
        let result_delta = if engine.result_ready_age.is_some() {
            chunithm_game_data::profile::global_profile().lock().ok().map(|profile| {
                profile.preview_result(
                    Some(pack.game_data.database.as_ref()),
                    &chart_key,
                    chart_constant,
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
        let note_type_accuracy: [Option<f32>; NOTE_CATEGORY_COUNT] = std::array::from_fn(|i| engine.summary.note_type_accuracy(i));
        let note_type_counts: [[u32; JUDGMENT_COUNT]; NOTE_CATEGORY_COUNT] = std::array::from_fn(|i| {
            [
                engine.summary.by_note_type[i][0] as u32,
                engine.summary.by_note_type[i][1] as u32,
                engine.summary.by_note_type[i][2] as u32,
                engine.summary.by_note_type[i][3] as u32,
            ]
        });
        let state = ChunithmHudState {
            difficulty: hud_difficulty,
            level_text: &metadata.level,
            we_attribute: &metadata.we_attribute,
            track_number: u32::from(track_number.max(1)),
            title,
            artist: &metadata.artist,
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
            gauge_clear_blocks: gauge_specification.clear_blocks,
            gauge_max_blocks: gauge_specification.max_blocks,
            track_failed: engine.track_failed,
            skill_bonus_gauge_points: engine.skill_bonus_gauge_points as f32,
            database: Some(pack.game_data.database.as_ref()),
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
            player_overpower_percent: f32::from(settings.player_overpower_percent_x100) / 100.0,
            trophy_text: &trophy_text,
            trophy_rare_type,
            skill_crop_index,
            skill_name,
            skill_detail,
            skill_version,
            skill_use_limit,
            skill_use_number,
            frame_texture: frame_texture.as_ref(),
            nameplate_texture: nameplate_texture.as_ref(),
            trophy_texture: trophy_texture.as_ref(),
            character_bust_texture: character.bust.as_ref(),
            character_icon_texture: character.icon.as_ref(),
            skill_texture: None,
            jacket_texture: custom_jacket.or(playfield.dummy_jacket.as_ref()),
            show_avatar: settings.show_avatar,
            show_result_overlay: settings.show_result_overlay,
            animation_time: engine.animation_time as f32,
            song_time: engine.current_time as f32,
            playing: engine.playing,
            fast: engine.summary.fast as u32,
            late: engine.summary.late as u32,
            is_full_combo: engine.summary.is_full_combo(),
            is_all_justice: engine.summary.is_all_justice(),
            is_all_justice_critical: engine.summary.is_all_justice() && engine.summary.justice == 0,
            last_gauge_stock_index: engine.last_gauge_stock_index,
            last_gauge_stock_age: engine.last_gauge_stock_age as f32,
            clear_reached_age: engine.clear_reached_age.map(|a| a as f32),
            song_finish_age: engine.song_finish_age.map(|a| a as f32),
            result_ready_age: engine.result_ready_age.map(|a| a as f32),
            last_hit_age: engine.last_hit_age as f32,
            last_miss_age: engine.last_miss_age as f32,
        };

        let viewport = [0.0, 0.0, framebuffer.width as f32, framebuffer.height as f32];
        hud.render_pass(framebuffer, viewport, &state, pass)
    };

    if in_intro || in_finish {
        let hud_key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            framebuffer.width.hash(&mut h);
            framebuffer.height.hash(&mut h);
            (metadata.difficulty as u8).hash(&mut h);
            metadata.level.hash(&mut h);
            metadata.we_attribute.hash(&mut h);
            track_number.max(1).hash(&mut h);
            title.hash(&mut h);
            metadata.artist.hash(&mut h);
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
            ((gauge_blocks * GAUGE_KEY_STEPS_PER_BLOCK).round() as u32).hash(&mut h);
            settings.player_name.hash(&mut h);
            settings.player_team.hash(&mut h);
            settings.player_level.hash(&mut h);
            settings.player_rating_x100.hash(&mut h);
            settings.player_overpower_x100.hash(&mut h);
            settings.player_overpower_percent_x100.hash(&mut h);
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
            settings.skip_entry_animation.hash(&mut h);
            settings.show_avatar.hash(&mut h);
            settings.show_result_overlay.hash(&mut h);
            settings.chunithm_fps.as_u32().hash(&mut h);
            engine.playing.hash(&mut h);
            animation_tick.hash(&mut h);
            if in_intro {
                ((engine.current_time * hud_fps).floor() as i64).hash(&mut h);
            }
            engine.song_finish_age.map(|a| (a * hud_fps).floor() as u64).hash(&mut h);
            engine.result_ready_age.map(|a| (a * hud_fps).floor() as u64).hash(&mut h);
            framebuffer.jacket_key.hash(&mut h);
            h.finish().max(1)
        };
        let slots = framebuffer.render_and_composite_surfride_hud(hud_key, |framebuffer| {
            render_pass(framebuffer, chunithm_interface::HudRenderPass::All)
        });
        return Some(slots);
    }

    // Normal gameplay: split event-driven top/character HUD (`cacheable = true` in GPU VRAM) from
    // per-frame animated layers (`L_Playing_Avatar`, rating aura shimmer, trophy shimmer).
    let static_key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        framebuffer.width.hash(&mut h);
        framebuffer.height.hash(&mut h);
        (metadata.difficulty as u8).hash(&mut h);
        metadata.level.hash(&mut h);
        metadata.we_attribute.hash(&mut h);
        track_number.max(1).hash(&mut h);
        title.hash(&mut h);
        metadata.artist.hash(&mut h);
        (settings.scroll_speed_f64() as f32).to_bits().hash(&mut h);
        settings.is_sonic().hash(&mut h);
        settings.mirror.hash(&mut h);
        engine.summary.max_combo.hash(&mut h);
        score.hash(&mut h);
        engine.summary.justice_critical.hash(&mut h);
        engine.summary.justice.hash(&mut h);
        engine.summary.attack.hash(&mut h);
        engine.summary.miss.hash(&mut h);
        ((gauge_blocks * GAUGE_KEY_STEPS_PER_BLOCK).round() as u32).hash(&mut h);
        settings.player_name.hash(&mut h);
        settings.player_team.hash(&mut h);
        settings.player_level.hash(&mut h);
        settings.player_rating_x100.hash(&mut h);
        settings.player_overpower_x100.hash(&mut h);
        settings.player_overpower_percent_x100.hash(&mut h);
        active_trophy_id.hash(&mut h);
        settings.frame_id.hash(&mut h);
        settings.nameplate_id.hash(&mut h);
        settings.character_id.hash(&mut h);
        settings.skill_id.hash(&mut h);
        settings.gauge_set_id.hash(&mut h);
        engine.skill_remaining_limit.hash(&mut h);
        engine.track_failed.hash(&mut h);
        if engine.last_gauge_stock_age < GAUGE_STOCK_REDRAW_SECONDS {
            engine.last_gauge_stock_index.hash(&mut h);
            ((engine.last_gauge_stock_age * REDRAWS_PER_SECOND).floor() as u32).hash(&mut h);
        }
        if let Some(a) = engine.clear_reached_age
            && a < CLEAR_REACHED_REDRAW_SECONDS
        {
            ((a * REDRAWS_PER_SECOND).floor() as u32).hash(&mut h);
        }
        framebuffer.jacket_key.hash(&mut h);
        h.finish().max(1)
    };

    let has_live_layer =
        settings.show_avatar || settings.player_rating_x100 >= LOWEST_RATING_WITH_AURA || trophy_has_shimmer;
    let live_key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        framebuffer.width.hash(&mut h);
        framebuffer.height.hash(&mut h);
        settings.show_avatar.hash(&mut h);
        for acc_id in settings.avatar_accessory_ids() {
            acc_id.hash(&mut h);
        }
        settings.player_rating_x100.hash(&mut h);
        trophy_has_shimmer.hash(&mut h);
        if has_live_layer {
            animation_tick.hash(&mut h);
            engine.playing.hash(&mut h);
            engine.summary.combo.hash(&mut h);
            engine.summary.total_notes.hash(&mut h);
            engine.summary.miss.hash(&mut h);
            if engine.summary.miss > 0 && engine.last_miss_age < MISS_REDRAW_SECONDS {
                ((engine.last_miss_age * REDRAWS_PER_SECOND).floor() as u32).hash(&mut h);
            }
            if settings.player_rating_x100 >= LOWEST_RATING_WITH_AURA {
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

    let slots = framebuffer.render_and_composite_surfride_hud_split(
        static_key,
        live_key,
        |framebuffer| render_pass(framebuffer, chunithm_interface::HudRenderPass::StaticGameplay),
        |framebuffer| {
            if has_live_layer {
                render_pass(framebuffer, chunithm_interface::HudRenderPass::LiveGameplay)
            } else {
                Vec::new()
            }
        },
    );
    Some(slots)
}
