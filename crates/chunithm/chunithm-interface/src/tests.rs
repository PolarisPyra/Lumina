//! Renders the real HUD and result screen from the game data.

use super::*;
use chunithm_avatar::AvatarCategory;
use chunithm_gameplay::PreChartIntroTimeline;
use lumina_graphics::raster::Framebuffer;
use std::path::Path;

fn test_hud_state<'a>(song_time: f32, clear_reached_age: Option<f32>) -> ChunithmHudState<'a> {
    ChunithmHudState {
        difficulty: 3,
        level_text: "14",
        we_attribute: "",
        track_number: 1,
        title: "Test Track",
        artist: "Test Artist",
        scroll_speed: 10.0,
        is_sonic: false,
        mirror: false,
        current_combo: 10,
        max_combo: 10,
        total_notes: 100,
        score: 500_000,
        justice_critical: 10,
        justice: 0,
        attack: 0,
        miss: 0,
        gauge_blocks: 3.5,
        gauge_clear_blocks: 3,
        gauge_max_blocks: 10,
        track_failed: false,
        skill_bonus_gauge_points: 0.0,
        database: None,
        result_delta: None,
        result_page: 0,
        fast_late_detail: [0; 6],
        note_type_accuracy: [Some(101.0), None, None, None, None],
        note_type_counts: [[10, 0, 0, 0], [0; 4], [0; 4], [0; 4], [0; 4]],
        avatar_accessories: [None; 7],
        player_name: "Polaris",
        player_team: "",
        player_level: 71,
        player_rating: 9.89,
        player_overpower: 0.0,
        player_overpower_percent: 0.0,
        trophy_text: "",
        trophy_rare_type: 0,
        skill_crop_index: Some(6),
        skill_name: "【HARD】オーバージャッジ",
        skill_detail: "ゲージ上昇UP $c[0000FFFF](230.00%)$c$nMISS判定10回で強制終了",
        skill_version: 5,
        skill_use_limit: true,
        skill_use_number: 10,
        frame_texture: None,
        nameplate_texture: None,
        trophy_texture: None,
        character_bust_texture: None,
        character_icon_texture: None,
        skill_texture: None,
        jacket_texture: None,
        show_avatar: true,
        show_result_overlay: false,
        animation_time: 1.0,
        song_time,
        playing: true,
        fast: 0,
        late: 0,
        is_full_combo: false,
        is_all_justice: false,
        is_all_justice_critical: false,
        last_gauge_stock_index: None,
        last_gauge_stock_age: 10.0,
        clear_reached_age,
        song_finish_age: None,
        result_ready_age: None,
        last_hit_age: 10.0,
        last_miss_age: 10.0,
    }
}

#[test]
fn gameplay_avatar_and_pre_chart_skill_cut_in_match_arcade_parity() {
    let data_directory = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data");
    if !data_directory.join("surfboard/play/musicInfo/CHU_UI_Playing_00_v10.srd").is_file() {
        return;
    }
    let hud = ChunithmSurfRideHud::load_from_data_directory(data_directory).expect("HUD loads from CHUNITHM data dir");

    // 1. Default avatar accessories (Wear=0, Head=1, Skin=3) loaded from A000/avatarAccessory/.
    assert!(hud.default_accessories.texture(AvatarCategory::Wear).is_some(), "default Wear texture should load");
    assert!(hud.default_accessories.texture(AvatarCategory::Head).is_some(), "default Head texture should load");
    assert!(hud.default_accessories.texture(AvatarCategory::Skin).is_some(), "default Skin texture should load");

    // 2. Gameplay `L_Playing_Avatar::LINK_ref_Avatar` uses its own `CHU_UI_Common_Avatar_01`
    //    (not `CHU_UI_Common_Avatar_00` with the lobby cover aura).
    let p01 = hud.playing_01.as_ref().expect("CHU_UI_Playing_01_v10 loaded");
    let (_, av_layer) = p01.find_layer("L_Playing_Avatar").expect("L_Playing_Avatar exists");
    let reference_cast = av_layer.casts.iter().find(|c| c.name == "LINK_ref_Avatar").expect("LINK_ref_Avatar exists");
    let chunithm_surfride::model::SurfRideCastData::Reference(ref r) = reference_cast.data else {
        panic!("LINK_ref_Avatar must be a Reference cast");
    };
    assert_ne!(r.scene_name, "CHU_UI_Common_Avatar_00", "gameplay avatar must not rewrite to lobby cover-aura scene");

    // 3. Pre-chart timeline runs State 1 (skill cut-in) -> State 2 (L_Playing_start) -> t = 0.0.
    let with_skill = PreChartIntroTimeline::new(&hud.playing_00, true).expect("the layout has the intro");
    let no_skill = PreChartIntroTimeline::new(&hud.playing_00, false).expect("the layout has the banner");
    assert!(with_skill.skill_duration > 1.0, "skill cut-in duration should come from A_skill_window_in");
    assert!(with_skill.banner_start > with_skill.skill_start + with_skill.skill_duration);
    assert!(with_skill.total_duration > no_skill.total_duration);
    assert_eq!(no_skill.skill_duration, 0.0);

    // 4. Skill cut-in emits `TXT_skill_name` during pre-chart State 1, NEVER mid-song at CLEAR.
    let mut framebuffer = Framebuffer::new(960, 540);
    let viewport = [0.0, 0.0, 960.0, 540.0];

    framebuffer.begin_frame();
    let mid_song = test_hud_state(12.0, Some(0.5));
    let mid_slots = hud.render(&mut framebuffer, viewport, &mid_song);
    assert!(
        !mid_slots.iter().any(|s| s.cast_name == "TXT_skill_name"),
        "skill cut-in must not trigger mid-song when CLEAR is reached"
    );
    let _ = framebuffer.finish_frame();

    framebuffer.begin_frame();
    let pre_chart_t = -with_skill.total_duration + with_skill.skill_start + 1.5;
    let pre_state = test_hud_state(pre_chart_t, None);
    let pre_slots = hud.render(&mut framebuffer, viewport, &pre_state);
    assert!(
        pre_slots.iter().any(|s| s.cast_name == "TXT_skill_name"),
        "skill cut-in must trigger during pre-chart State 1 before notes begin"
    );
    assert!(
        pre_slots.iter().any(|s| s.cast_name == "TXT_skill_detail" && s.text.contains("MISS")),
        "skill cut-in must emit real TXT_skill_detail during State 1"
    );
    let _ = framebuffer.finish_frame();

    // 5. Avatar and character card stay hidden during State 1 and appear in State 2.
    let mut framebuffer_state1 = Framebuffer::new(960, 540);
    framebuffer_state1.begin_frame();
    let mut s1 = test_hud_state(-with_skill.total_duration + 0.1, None);
    s1.show_avatar = true;
    let _ = hud.render(&mut framebuffer_state1, viewport, &s1);
    let s1_mesh = framebuffer_state1.finish_frame();
    let mut rgba = vec![0u8; 960 * 540 * 4];
    let mut depth_buffer = vec![0.0f32; 960 * 540];
    let mut tcache = Vec::new();
    lumina_graphics::raster::rasterize_mesh_rgba(&s1_mesh, 960, 540, &mut rgba, &mut depth_buffer, &mut tcache);
    let avatar_luma_state1 = sample_rectangle_max_luma(&rgba, 960, 540, 20, 360, 140, 520);
    assert_eq!(avatar_luma_state1, 0, "avatar must remain hidden during State 1 before State 2");

    let mut framebuffer_state2 = Framebuffer::new(960, 540);
    framebuffer_state2.begin_frame();
    let s2 = test_hud_state(-with_skill.total_duration + with_skill.banner_start + 0.6, None);
    let _ = hud.render(&mut framebuffer_state2, viewport, &s2);
    let s2_mesh = framebuffer_state2.finish_frame();
    lumina_graphics::raster::rasterize_mesh_rgba(&s2_mesh, 960, 540, &mut rgba, &mut depth_buffer, &mut tcache);
    let avatar_luma_state2 = sample_rectangle_max_luma(&rgba, 960, 540, 20, 360, 140, 520);
    assert!(avatar_luma_state2 > 128, "avatar must appear during State 2 ARE YOU READY?");
}

#[test]
fn result_screen_cards_render_cleanly() {
    let data_directory = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data");
    if !data_directory.is_dir() {
        return;
    }
    let hud = ChunithmSurfRideHud::load_from_data_directory(data_directory).expect("HUD loads from CHUNITHM data dir");
    let viewport = [0.0, 0.0, 960.0, 540.0];
    let mut rgba = vec![0u8; 960 * 540 * 4];
    let mut depth_buffer = vec![0.0f32; 960 * 540];
    let mut tcache = Vec::new();

    // Render full result screen (Phase 3 after all reveal steps settle).
    let mut resolution = test_hud_state(120.0, Some(30.0));
    resolution.score = 1_010_000;
    resolution.max_combo = 1234;
    resolution.justice_critical = 1234;
    resolution.gauge_blocks = 6.0;
    resolution.is_all_justice = true;
    resolution.is_all_justice_critical = true;
    resolution.show_result_overlay = true;
    resolution.song_finish_age = Some(207.0 / 60.0 + 2.0 + 468.0 / 60.0);
    resolution.result_ready_age = Some(468.0 / 60.0);

    let mut framebuffer = Framebuffer::new(960, 540);
    framebuffer.begin_frame();
    let _ = hud.render(&mut framebuffer, viewport, &resolution);
    let mesh = framebuffer.finish_frame();
    lumina_graphics::raster::rasterize_mesh_rgba(&mesh, 960, 540, &mut rgba, &mut depth_buffer, &mut tcache);

    // Verify vivid gold CLEAR badge rendered in the left award slot (high red/green, low blue).
    let mut gold_pixels = 0usize;
    for y in 270..305 {
        for x in 168..305 {
            let i = (y * 960 + x) * 4;
            if rgba[i] > 200 && rgba[i + 1] > 160 && rgba[i + 2] < 80 {
                gold_pixels += 1;
            }
        }
    }
    assert!(gold_pixels > 200, "gold CLEAR badge must render in left award slot (found {gold_pixels} px)");
}

fn sample_rectangle_max_luma(rgba: &[u8], w: u32, h: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> u8 {
    let mut max_v = 0u8;
    for y in y0.min(h)..y1.min(h) {
        for x in x0.min(w)..x1.min(w) {
            let index = ((y * w + x) * 4) as usize;
            if index + 2 < rgba.len() {
                max_v = max_v.max(rgba[index]).max(rgba[index + 1]).max(rgba[index + 2]);
            }
        }
    }
    max_v
}