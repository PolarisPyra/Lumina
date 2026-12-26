//! Fingerprint of everything a frame depends on, so unchanged frames are not recorded again.

use chunithm_fumen::playback::CompiledChart;
use chunithm_play::input::InputState;
use chunithm_play::{ChartInformation, PlaySession, LaneGlowKind};
use lumina_play_settings::PlaySettings;

/// The 64-bit FNV-1a hash.
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325_u64;
const FNV_PRIME: u64 = 0x0100_0000_01b3;
/// Mixed in after each text, so texts cannot run into each other.
const TEXT_END: u64 = 0xff;
/// Lanes of the ground slider; bit `lane` of the lane mask is set while the lane is lit.
const LANES: usize = 16;
/// The bits of the lane mask after those of the lanes.
const AIR_INPUT_HELD_BIT: u32 = 16;
const AIR_HOLD_ACTIVE_BIT: u32 = 17;

pub(crate) fn frame_cache_key(
    framebuffer_width: u32,
    framebuffer_height: u32,
    chart: &CompiledChart,
    metadata: &ChartInformation,
    engine: &PlaySession,
    input: &InputState,
    settings: &PlaySettings,
    jacket_key: u64,
    track_number: u8,
) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(FNV_PRIME);
    };
    mix(u64::from(framebuffer_width));
    mix(u64::from(framebuffer_height));
    mix(std::ptr::from_ref(chart) as u64);
    mix(metadata.difficulty as u64);
    mix(jacket_key);
    mix(u64::from(track_number));
    for b in metadata.level.bytes() {
        mix(u64::from(b));
    }
    mix((engine.current_time + settings.visual_offset_seconds()).to_bits());
    mix(engine.animation_time.to_bits());
    mix(u64::from(engine.playing));
    mix(engine.clear_reached_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.song_finish_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.result_ready_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.skill_mid_cutin_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.summary.combo as u64);
    mix(engine.summary.max_combo as u64);
    mix(u64::from(engine.display_score_u32()));
    mix(engine.summary.justice_critical as u64);
    mix(engine.summary.justice as u64);
    mix(engine.summary.attack as u64);
    mix(engine.summary.miss as u64);
    let (g_blocks, g_partial) = engine.display_gauge_parts();
    mix(u64::from(g_blocks));
    mix(u64::from(g_partial.to_bits()));
    mix(engine.flashes.len() as u64);
    mix(engine.popups.len() as u64);
    mix(u64::from(settings.scroll_speed));
    mix(u64::from(settings.field_wall));
    mix(u64::from(settings.field_color));
    mix(settings.field_lines as u64);
    mix(settings.field_line_color as u64);
    mix(settings.field_background_theme as u64);
    mix(settings.field_info as u64);
    mix(settings.judge_position as u64);
    mix(u64::from(settings.mirror));
    mix(u64::from(settings.auto_play));
    mix(settings.skin_mode as u64);
    mix(u64::from(settings.acroarts_effect_enabled));
    mix(u64::from(settings.skip_entry_animation));
    mix(u64::from(settings.extap_effect_off));
    mix(u64::from(settings.small_field_counter));
    mix(u64::from(settings.bga_movie_enabled));
    mix(u64::from(settings.gauge_set_id));
    mix(u64::from(settings.result_page));
    mix(u64::from(settings.player_level));
    mix(u64::from(settings.player_rating_x100));
    mix(u64::from(settings.player_overpower_x100));
    mix(u64::from(settings.player_overpower_percent_x100));
    for s in [
        settings.chunithm_data_directory.as_str(),
        settings.stage_id.as_str(),
        settings.frame_id.as_str(),
        settings.nameplate_id.as_str(),
        settings.field_wall_id.as_str(),
        settings.trophy_primary_id.as_str(),
        settings.trophy_secondary_id.as_str(),
        settings.character_id.as_str(),
        settings.skill_id.as_str(),
        settings.avatar_wear_id.as_str(),
        settings.avatar_head_id.as_str(),
        settings.avatar_face_id.as_str(),
        settings.avatar_skin_id.as_str(),
        settings.avatar_item_id.as_str(),
        settings.avatar_front_id.as_str(),
        settings.avatar_back_id.as_str(),
        settings.player_team.as_str(),
        settings.player_name.as_str(),
        metadata.title.as_str(),
        metadata.artist.as_str(),
    ] {
        for b in s.bytes() {
            mix(u64::from(b));
        }
        mix(TEXT_END);
    }
    mix(u64::from(engine.active_ground_long_lanes));
    let mut lane_mask = 0u32;
    for lane in 0..LANES {
        if input.lane_held(lane) || engine.lane_glows[lane].kind != LaneGlowKind::None {
            lane_mask |= 1 << lane;
        }
    }
    if input.air_held() {
        lane_mask |= 1 << AIR_INPUT_HELD_BIT;
    }
    if engine.air_hold_active {
        lane_mask |= 1 << AIR_HOLD_ACTIVE_BIT;
    }
    mix(u64::from(lane_mask));
    mix(engine.air_hand_y.map_or(0, f64::to_bits));
    mix(u64::from(engine.air_hand_height.map_or(0, f32::to_bits)));
    mix(u64::from(engine.air_ir_height_mm.map_or(0, |mm| mm.cast_unsigned())));
    mix(u64::from(engine.air_hold_height_ratio.to_bits()));
    mix(u64::from(engine.air_hold_bar_elapsed.to_bits()));
    mix(u64::from(engine.air_line_alpha.to_bits()));
    h | 1
}
