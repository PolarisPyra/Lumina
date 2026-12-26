//! End-to-end CHUNITHM parity verification tests & visual PNG dump harness.
//!
//! Run automated parity checks:
//! `cargo test -p umiguri --test parity_verify`
//!
//! Dump verification PNGs for visual inspection:
//! `cargo test -p umiguri --release --test parity_verify dump_visual_parity_pngs -- --ignored --nocapture`

#![expect(clippy::cast_possible_truncation, reason = "test pixel coordinates and PNG chunk lengths")]

use chunithm_avatar::AvatarCategory;
use std::io::Write as _;
use std::path::Path;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use chunithm_fumen::model::{
    Chart, Difficulty, Direction, LongAttribute, Note, NoteKind, ScrollSpeedChange, Tick,
};
use chunithm_fumen::playback::PlayNoteKind;
use lumina_graphics::raster::{Framebuffer, draw_text_slots_rgba, rasterize_mesh_rgba};
use lumina_game_view::render_3d_scene_with_text;
use chunithm_fumen::playback::CompiledChart;
use chunithm_play::{PlaySession, InputState, Rank, SoundEvent};
use lumina_play_settings::{FieldInfo, PlaySettings, SkinMode};
use chunithm_play::ChartInformation;

const DEFAULT_CHUNITHM_DATA_DIRECTORIES: &[&str] = &[
    "/home/polaris/Documents/Arcade/Chunithm Mate Plus/App/data",
    "/home/polaris/Documents/Chunithm Mate Plus/App/data",
];
const SCRATCH_DIRECTORY: &str =
    "/home/polaris/.gemini/antigravity-cli/brain/9df7b1cc-b2ff-486c-8244-9a7277ecaa01/scratch";

fn chunithm_data_directory() -> String {
    if let Ok(env_dir) = std::env::var("CHUNITHM_DATA_DIR") {
        let p = Path::new(&env_dir);
        let app_data = p.join("App/data");
        if app_data.exists() {
            return app_data.to_string_lossy().into_owned();
        }
        return env_dir;
    }
    for &candidate in DEFAULT_CHUNITHM_DATA_DIRECTORIES {
        if Path::new(candidate).exists() {
            return candidate.to_string();
        }
    }
    DEFAULT_CHUNITHM_DATA_DIRECTORIES[0].to_string()
}

fn chunithm_settings(stage_id: &str) -> PlaySettings {
    PlaySettings {
        skin_mode: SkinMode::ChunithmData,
        chunithm_data_directory: chunithm_data_directory(),
        stage_id: stage_id.to_string(),
        skip_entry_animation: true,
        scroll_speed: 1000, // 10.00
        auto_play: true,
        ..PlaySettings::default()
    }
}

fn load_c2s(relative_path: &str) -> Option<Chart> {
    let data_dir = chunithm_data_directory();
    let full = format!("{data_dir}/A000/music/{relative_path}");
    let text = std::fs::read_to_string(&full).ok()?;
    chunithm_fumen::c2s::parse(&text).ok()
}

fn render_rgba(
    w: u32,
    h: u32,
    compiled: &CompiledChart,
    metadata: &ChartInformation,
    engine: &PlaySession,
    input: &InputState,
    settings: &PlaySettings,
) -> Vec<u8> {
    let mut framebuffer = Framebuffer::new(w, h);
    let slots = render_3d_scene_with_text(&mut framebuffer, compiled, metadata, engine, input, settings);
    let mesh = framebuffer.finish_frame();
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut depth_buffer = vec![f32::INFINITY; (w * h) as usize];
    let mut cache = Vec::new();
    rasterize_mesh_rgba(&mesh, w, h, &mut rgba, &mut depth_buffer, &mut cache);
    draw_text_slots_rgba(&mut rgba, w, h, &slots);
    rgba
}

fn write_png(path: &str, w: u32, h: u32, rgba: &[u8]) {
    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xffff_ffff_u32;
        for &b in data {
            crc ^= u32::from(b);
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xedb8_8320 & mask);
            }
        }
        !crc
    }
    fn write_chunk(out: &mut Vec<u8>, tag: [u8; 4], payload: &[u8]) {
        out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        out.extend_from_slice(&tag);
        out.extend_from_slice(payload);
        let mut crc_buffer = Vec::with_capacity(4 + payload.len());
        crc_buffer.extend_from_slice(&tag);
        crc_buffer.extend_from_slice(payload);
        out.extend_from_slice(&crc32(&crc_buffer).to_be_bytes());
    }

    let mut raw = Vec::with_capacity(((w * 4 + 1) * h) as usize);
    let row_bytes = (w * 4) as usize;
    for y in 0..h as usize {
        raw.push(0); // filter type 0 (None)
        raw.extend_from_slice(&rgba[y * row_bytes..(y + 1) * row_bytes]);
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&raw).expect("zlib compress");
    let compressed = encoder.finish().expect("zlib finish");

    let mut png = Vec::with_capacity(64 + compressed.len());
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    write_chunk(&mut png, *b"IHDR", &ihdr);
    write_chunk(&mut png, *b"IDAT", &compressed);
    write_chunk(&mut png, *b"IEND", &[]);
    std::fs::write(path, png).expect("write PNG");
}

fn crop_rgba(rgba: &[u8], w: u32, x0: u32, y0: u32, cw: u32, ch: u32) -> Vec<u8> {
    let mut out = vec![0u8; (cw * ch * 4) as usize];
    for y in 0..ch {
        let source = (((y0 + y) * w + x0) * 4) as usize;
        let destination = (y * cw * 4) as usize;
        let length = (cw * 4) as usize;
        out[destination..destination + length].copy_from_slice(&rgba[source..source + length]);
    }
    out
}

fn build_all_types_test_chart() -> Chart {
    let mut chart = Chart::default();
    // Place outer-lane and center notes across every type around t = 1.0..1.5s (120 BPM => 960 ticks/sec).
    chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(960), 0, 4));
    chart.notes.push(Note::new(NoteKind::ExTap, LongAttribute::None, Tick(960), 12, 4));
    let mut a_left = Note::new(NoteKind::Air, LongAttribute::None, Tick(960), 0, 4);
    a_left.direction = Direction::Center;
    chart.notes.push(a_left);
    let mut a_right = Note::new(NoteKind::Air, LongAttribute::None, Tick(960), 12, 4);
    a_right.direction = Direction::UpRight;
    chart.notes.push(a_right);

    let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(960), 0, 3);
    hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1440), 0, 3));
    chart.notes.push(hold);

    let mut air_slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(960), 13, 3);
    air_slide.height = 80;
    let mut action = Note::new(NoteKind::AirSlide, LongAttribute::Step, Tick(1200), 13, 3);
    action.height = 80;
    air_slide.children.push(action);
    let mut air_end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(1440), 12, 4);
    air_end.height = 120;
    air_slide.children.push(air_end);
    chart.notes.push(air_slide);

    let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(960), 1, 3);
    crush.height = 80;
    crush.variation = 1;
    let mut crush_end = Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(1440), 2, 3);
    crush_end.height = 80;
    crush.children.push(crush_end);
    chart.notes.push(crush);
    chart
}

fn build_negative_sfl_chart() -> Chart {
    let mut chart = Chart::default();
    // Negative SFL from tick 960 (1.0s) to tick 1920 (2.0s): pushes notes backward smoothly.
    chart.events.scroll_speeds.push(ScrollSpeedChange {
        id: chunithm_fumen::model::ObjectId::new(),
        timeline: 0,
        tick: Tick(960),
        speed: -1.0,
    });
    chart.events.scroll_speeds.push(ScrollSpeedChange {
        id: chunithm_fumen::model::ObjectId::new(),
        timeline: 0,
        tick: Tick(1920),
        speed: 1.0,
    });
    let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(1100), 2, 4);
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(1700), 10, 4));
    chart.notes.push(slide);

    let mut air_slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(1100), 0, 4);
    air_slide.height = 80;
    let mut air_end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(1700), 12, 4);
    air_end.height = 80;
    air_slide.children.push(air_end);
    chart.notes.push(air_slide);
    chart
}

#[test]
fn native_acroarts_counters_combo_score_border() {
    if !Path::new(&chunithm_data_directory()).exists() {
        return;
    }
    let chart = Chart::default();
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    engine.summary.combo = 400;
    engine.summary.max_combo = 400;
    engine.summary.score = 1_008_750;
    engine.summary.forecast_score = 1_009_123;
    engine.animation_time = 2.0;

    let input = InputState::default();
    let metadata = ChartInformation::default();
    let mut settings = chunithm_settings("stage000001");
    settings.field_info = FieldInfo::Off;
    let offset_rgba = render_rgba(640, 360, &compiled, &metadata, &engine, &input, &settings);

    for mode in [FieldInfo::Combo, FieldInfo::ScorePlus, FieldInfo::BorderSSS] {
        settings.field_info = mode;
        let rgba = render_rgba(640, 360, &compiled, &metadata, &engine, &input, &settings);
        let difference_px = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .zip(offset_rgba.as_chunks::<4>().0.iter())
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            difference_px > 200,
            "native AcroArts counter FieldInfo::{mode:?} should draw visibly on the deck (got {difference_px} changed pixels)"
        );
    }
}

#[test]
fn hud_title_marquee_and_clip_no_bleed() {
    if !Path::new(&chunithm_data_directory()).exists() {
        return;
    }
    let chart = Chart::default();
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let input = InputState::default();
    let settings = chunithm_settings("stage000001");
    let metadata = ChartInformation {
        title: "このふざけた素晴らしき世界は、僕の為にある".to_string(),
        artist: "n.k".to_string(),
        difficulty: Difficulty::Master,
        level: "12".to_string(),
        we_attribute: String::new(),
    };

    engine.animation_time = 0.5;
    let f_early = render_rgba(1280, 720, &compiled, &metadata, &engine, &input, &settings);
    engine.animation_time = 4.5;
    let f_mid = render_rgba(1280, 720, &compiled, &metadata, &engine, &input, &settings);

    // Compare the top-right `L_Playing_music` title region (x in 980..1240, y in 40..110 at 1280x720)
    // to verify marquee scrolling actually moves the rendered `.rfz` glyphs.
    let mut changed_in_title_strip = 0usize;
    for y in 40..110 {
        for x in 980..1240 {
            let i = ((y * 1280 + x) * 4) as usize;
            if f_early[i..i + 3] != f_mid[i..i + 3] {
                changed_in_title_strip += 1;
            }
        }
    }
    assert!(
        changed_in_title_strip > 40,
        "long HUD title should scroll via noWrapPutMode==4 marquee (got {changed_in_title_strip} changed pixels)"
    );
}

#[test]
fn music0228_bar17_converging_slide_has_green_air_end_cap() {
    let Some(chart) = load_c2s("music0228/0228_03.c2s") else {
        return;
    };
    let compiled = CompiledChart::compile(&chart, false, true);
    let converging_slides: Vec<_> = compiled
        .notes
        .iter()
        .filter(|n| {
            n.kind == PlayNoteKind::Slide
                && n.path.last().is_some_and(|p| p.has_air_child && (p.lane - 6.0).abs() < 0.1)
        })
        .collect();
    assert!(
        converging_slides.len() >= 2,
        "expected >= 2 converging SLD+AIR notes in music0228/0228_03.c2s, found {}",
        converging_slides.len()
    );
    for s in &converging_slides {
        let last = s.path.last().expect("slide path non-empty");
        assert!(last.is_end && last.is_action_or_relay && last.has_air_child);
    }

    // Verify rendering right before the bar-17 slide end draws the green `AirEnd` SVO cap.
    let t_end = converging_slides[0].end_time;
    let t_view = (t_end - 0.16).max(0.0);
    let mut engine = PlaySession::new(&compiled);
    engine.seek(&compiled, t_view);
    let settings = chunithm_settings("stage000001");
    let input = InputState::default();
    let metadata = ChartInformation::default();
    let mut framebuffer = Framebuffer::new(1280, 720);
    let _ = render_3d_scene_with_text(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);
    let mesh = framebuffer.finish_frame();
    assert!(
        mesh.svo_draws.len() >= 4,
        "expected CHUNITHM 3D SVO draws including AirEnd cap and Air arrow"
    );
}

#[test]
fn playfield_bounds_missed_notes_negative_sfl_and_field_wall() {
    if !Path::new(&chunithm_data_directory()).exists() {
        return;
    }
    let input = InputState::default();
    let metadata = ChartInformation::default();

    // 1. Compare empty deck vs manual-play missed notes at `t = 1.07s` (`pg ≈ -0.05..-0.10`,
    //    past deck near edge `CHUNITHM_PROGRESS_MIN = -0.0375`): ALL missed notes past Z=+240 must be clipped,
    //    and any note still near Z=+240 must NEVER draw outside the bottom left/right deck rails!
    let empty_chart = Chart::default();
    let empty_compiled = CompiledChart::compile(&empty_chart, false, true);
    let mut empty_engine = PlaySession::new(&empty_compiled);
    empty_engine.seek(&empty_compiled, 1.08);

    let test_chart = build_all_types_test_chart();
    let test_compiled = CompiledChart::compile(&test_chart, false, true);
    let mut test_engine = PlaySession::new(&test_compiled);
    let mut settings = chunithm_settings("stage000001");
    settings.auto_play = false;
    // Step through t=0..1.08 with zero input so the t=1.0s notes pass the judge line unjudged.
    let delta_time = 1.0 / 120.0;
    let mut t = 0.0;
    while t < 1.08 {
        t += delta_time;
        let _ = test_engine.update(&test_compiled, t, delta_time, &input, &settings, false);
    }
    empty_engine.animation_time = test_engine.animation_time;

    let base_rgba = render_rgba(640, 360, &empty_compiled, &metadata, &empty_engine, &input, &settings);
    let test_rgba = render_rgba(640, 360, &test_compiled, &metadata, &test_engine, &input, &settings);

    // At y in 300..360 (bottom 1/6 of 640x360), the CHUNITHM deck rails sit well inside x ∈ [60, 580].
    // Any note leaking past Z=+240 previously flew into x ∈ [0..45] and [595..640] over the yellow stage!
    let mut leaked_px = 0usize;
    for y in 300..360 {
        for x in (0..45).chain(595..640) {
            let i = ((y * 640 + x) * 4) as usize;
            let difference = u32::from(base_rgba[i].abs_diff(test_rgba[i]))
                + u32::from(base_rgba[i + 1].abs_diff(test_rgba[i + 1]))
                + u32::from(base_rgba[i + 2].abs_diff(test_rgba[i + 2]));
            if difference > 12 {
                leaked_px += 1;
            }
        }
    }
    assert_eq!(
        leaked_px, 0,
        "missed/past-judge notes leaked {leaked_px} pixels outside the bottom playfield rails!"
    );

    // 2. Negative SFL chart must render cleanly without dropping reversed ribbons or leaking outside.
    let negative_chart = build_negative_sfl_chart();
    let negative_compiled = CompiledChart::compile(&negative_chart, false, true);
    let mut negative_engine = PlaySession::new(&negative_compiled);
    negative_engine.seek(&negative_compiled, 1.35);
    settings.auto_play = true;
    let negative_rgba = render_rgba(640, 360, &negative_compiled, &metadata, &negative_engine, &input, &settings);
    assert!(negative_rgba.iter().any(|&b| b != 0));

    // 3. Field wall (`field_wall = 5` out of `0..=15`): every SVO note draw must have z_clip enabled
    //    (`alpha_clip_fog[2] > 0.5`) with `z_clip_min == -wall_progress * 6400.0` (from `PlayOptionFieldWallPositionTableRecord.bin`).
    settings.field_wall = 5;
    let wall_progress = chunithm_field::get_or_load_pack(&chunithm_data_directory()).map_or_else(
        || settings.field_wall_progress_with_max(6960.0 / 6400.0),
        |p| p.game_data.database.field_wall_progress(settings.field_wall),
    );
    let expected_z_far = (-wall_progress * 6400.0) as f32;
    let mut wall_engine = PlaySession::new(&test_compiled);
    wall_engine.seek(&test_compiled, 0.75);
    let mut framebuffer = Framebuffer::new(640, 360);
    let _ = render_3d_scene_with_text(&mut framebuffer, &test_compiled, &metadata, &wall_engine, &input, &settings);
    let mesh = framebuffer.finish_frame();
    let clipped_note_svos = mesh
        .svo_draws
        .iter()
        .filter(|d| d.alpha_clip_fog[2] > 0.5 && (d.alpha_clip_fog[1] - expected_z_far).abs() < 2.0)
        .count();
    assert!(
        clipped_note_svos > 0,
        "expected CHUNITHM note SVO draws to be Z-clipped at field_wall z_far={expected_z_far:.1}"
    );
}

#[test]
fn celebration_and_result_screen_render_and_audio_cues() {
    if !Path::new(&chunithm_data_directory()).exists() {
        return;
    }
    let mut chart = Chart::default();
    chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4));
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let mut settings = chunithm_settings("stage000001");
    settings.show_result_overlay = true;
    let input = InputState::default();
    let metadata = ChartInformation {
        title: "Test Song".to_string(),
        artist: "Test Artist".to_string(),
        difficulty: Difficulty::Master,
        level: "12".to_string(),
        we_attribute: String::new(),
    };

    let mut events = Vec::new();
    let delta_time = 1.0 / 60.0;
    let mut t = 0.0;
    while t < 13.0 {
        t += delta_time;
        events.extend(engine.update(&compiled, t, delta_time, &input, &settings, true));
    }

    assert!(events.contains(&SoundEvent::ResultPerfect), "missing ResultPerfect cue: {events:?}");
    assert!(events.contains(&SoundEvent::VoiceAllJustice), "missing VoiceAllJustice cue: {events:?}");
    assert!(events.contains(&SoundEvent::ResultBgmStart), "missing ResultBgmStart cue: {events:?}");
    assert!(events.contains(&SoundEvent::ResultScore), "missing ResultScore cue: {events:?}");
    assert!(events.contains(&SoundEvent::ResultRankSSSPlus), "missing ResultRankSSSPlus cue: {events:?}");
    assert!(events.contains(&SoundEvent::VoiceRank(Rank::SSSPlus)), "missing VoiceRank(SSSPlus) cue: {events:?}");
    assert!(engine.result_ready_age.is_some());

    let result_rgba = render_rgba(640, 360, &compiled, &metadata, &engine, &input, &settings);
    assert!(result_rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 200), "result screen should render opaque pixels");
}

#[test]
#[ignore = "writes visual verification PNGs to conversation scratch directory"]
#[expect(clippy::too_many_lines, reason = "visual snapshot suite dumping all verification PNGs")]
fn dump_visual_parity_pngs() {
    assert!(Path::new(&chunithm_data_directory()).exists(), "CHUNITHM data folder not found");
    std::fs::create_dir_all(SCRATCH_DIRECTORY).expect("create scratch dir");

    let input = InputState::default();
    let w = 1280;
    let h = 720;

    // 1. music0228 bar 17 converging SLD+AIR + HUD marquee + highway
    if let Some(chart) = load_c2s("music0228/0228_03.c2s") {
        let compiled = CompiledChart::compile(&chart, false, true);
        let metadata = ChartInformation {
            title: "このふざけた素晴らしき世界は、僕の為にある".to_string(),
            artist: "n.k".to_string(),
            difficulty: Difficulty::Master,
            level: "12".to_string(),
            we_attribute: String::new(),
        };
        let settings = chunithm_settings("stage000001");
        let compiled_note = compiled
            .notes
            .iter()
            .find(|n| {
                n.kind == PlayNoteKind::Slide
                    && n.path.last().is_some_and(|p| p.has_air_child && (p.lane - 6.0).abs() < 0.1)
            })
            .expect("bar 17 slide in music0228");
        let t_view = (compiled_note.end_time - 0.18).max(0.0);
        let mut engine = PlaySession::new(&compiled);
        engine.seek(&compiled, t_view);
        engine.animation_time = 2.6;
        let rgba = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_music0228_bar17.png"), w, h, &rgba);
        // Zoomed crop of converging SLD+AIR green cap (mid-scroll anim_time=2.6)
        let cap_crop = crop_rgba(&rgba, w, 460, 120, 360, 300);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_music0228_bar17_crop.png"), 360, 300, &cap_crop);
        // Also dump anim_time=0.0 crop to inspect UP AIR chevron at cycle start
        engine.animation_time = 0.0;
        let rgba_t0 = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
        let cap_crop_t0 = crop_rgba(&rgba_t0, w, 460, 120, 360, 300);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_music0228_bar17_t0_crop.png"), 360, 300, &cap_crop_t0);
        engine.animation_time = 2.6;
        // Cropped top-right HUD L_Playing_music marquee
        let hud_crop = crop_rgba(&rgba, w, 900, 0, 380, 120);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_hud_marquee.png"), 380, 120, &hud_crop);

        // 2. COMBO 400 native AcroArts counter
        engine.summary.combo = 400;
        engine.summary.max_combo = 400;
        engine.summary.miss = 0;
        engine.summary.attack = 0;
        engine.summary.justice = 0;
        engine.summary.combo_pop_age = 1.0;
        let rgba400 = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_combo400.png"), w, h, &rgba400);
        let combo_crop = crop_rgba(&rgba400, w, 420, 260, 440, 220);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_combo400_crop.png"), 440, 220, &combo_crop);

        // 3. Field wall (`field_wall = 5`) lane cover clipping SVO notes cleanly
        let mut wall_settings = settings.clone();
        wall_settings.field_wall = 5;
        let rgba_wall = render_rgba(w, h, &compiled, &metadata, &engine, &input, &wall_settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_field_wall.png"), w, h, &rgba_wall);
    }

    // 4. Manual-play missed notes right at/past judge line (verify ZERO notes outside rails!)
    {
        let test_chart = build_all_types_test_chart();
        let compiled = CompiledChart::compile(&test_chart, false, true);
        let mut engine = PlaySession::new(&compiled);
        let mut settings = chunithm_settings("stage000001");
        settings.auto_play = false;
        let delta_time = 1.0 / 120.0;
        let mut t = 0.0;
        while t < 1.06 {
            t += delta_time;
            let _ = engine.update(&compiled, t, delta_time, &input, &settings, false);
        }
        let rgba = render_rgba(w, h, &compiled, &ChartInformation::default(), &engine, &input, &settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_missed_notes.png"), w, h, &rgba);
    }

    // 5. Negative SFL real chart (`music0106/0106_03.c2s` bar 132)
    if let Some(chart) = load_c2s("music0106/0106_03.c2s") {
        let compiled = CompiledChart::compile(&chart, false, true);
        let t_bar132 = compiled
            .bar_lines
            .get(132)
            .map_or(100.0, |b| b.time);
        let mut engine = PlaySession::new(&compiled);
        engine.seek(&compiled, t_bar132 + 0.1);
        let settings = chunithm_settings("stage000001");
        let rgba = render_rgba(w, h, &compiled, &ChartInformation::default(), &engine, &input, &settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_neg_sfl_0106.png"), w, h, &rgba);
    }

    // 6. High ALD real chart (`music2202/2202_03.c2s` bar 65)
    if let Some(chart) = load_c2s("music2202/2202_03.c2s") {
        let compiled = CompiledChart::compile(&chart, false, true);
        let t_bar65 = compiled
            .bar_lines
            .get(65)
            .map_or(60.0, |b| b.time);
        let mut engine = PlaySession::new(&compiled);
        engine.seek(&compiled, t_bar65);
        let settings = chunithm_settings("stage000001");
        let rgba = render_rgba(w, h, &compiled, &ChartInformation::default(), &engine, &input, &settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_high_ald_2202.png"), w, h, &rgba);
    }

    // 7 & 8. Celebration (`L_Playing_clear` All Justice) & Result Screen
    {
        let mut chart = Chart::default();
        chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4));
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = PlaySession::new(&compiled);
        let mut settings = chunithm_settings("stage000001");
        settings.show_result_overlay = true;
        let metadata = ChartInformation {
            title: "このふざけた素晴らしき世界は、僕の為にある".to_string(),
            artist: "n.k".to_string(),
            difficulty: Difficulty::Master,
            level: "12".to_string(),
            we_attribute: String::new(),
        };
        let delta_time = 1.0 / 60.0;
        let mut t = 0.0;
        // Stop during All Justice celebration banner (before result_ready_age triggers)
        while t < 2.2 {
            t += delta_time;
            let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
        }
        let rgba_aj = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_celebration_aj.png"), w, h, &rgba_aj);

        // Advance into Result Screen Phase 2/3
        while t < 13.0 {
            t += delta_time;
            let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
        }
        let rgba_result = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
        write_png(&format!("{SCRATCH_DIRECTORY}/verify_result_screen.png"), w, h, &rgba_result);
    }

    // 9 & 10. Melodiniq ULTIMA (`music2999/2999_04.c2s`) Bar 64 (cabinet ref) & Bar 72 (user screenshot)
    if let Some(chart) = load_c2s("music2999/2999_04.c2s") {
        let compiled = CompiledChart::compile(&chart, false, true);
        let metadata = ChartInformation {
            title: "Melodiniq".to_string(),
            artist: "onoken a.k.a. owl*tree".to_string(),
            difficulty: Difficulty::Ultima,
            level: "16".to_string(),
            we_attribute: String::new(),
        };
        let settings = chunithm_settings("stage000012");
        for (label, bar_index, fraction) in [("bar64", 64_usize, 0.56_f64), ("bar72", 72_usize, 0.56_f64)] {
            let t0 = compiled.bar_lines.get(bar_index).map_or(80.0, |b| b.time);
            let t1 = compiled.bar_lines.get(bar_index + 1).map_or(t0 + 1.5, |b| b.time);
            let t_view = t0 + (t1 - t0) * fraction;
            let mut engine = PlaySession::new(&compiled);
            engine.seek(&compiled, (t_view - 0.15).max(0.0));
            let delta_time = 1.0 / 120.0;
            let mut t = (t_view - 0.15).max(0.0);
            while t < t_view {
                t += delta_time;
                let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
            }
            let rgba = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
            write_png(&format!("{SCRATCH_DIRECTORY}/verify_melodiniq_{label}.png"), w, h, &rgba);
        }
    }
}

#[test]
fn uvc_triplet_tracks_and_dense_i16_spark_flipbook() {
    let uvc_directory = std::path::Path::new(&chunithm_data_directory()).join("uvc");
    if !uvc_directory.is_dir() {
        return;
    }

    // 1. `ntt_airup.uvc`: 3 triplets -> `up_00` (UV0), `up_00` (Others), `upa_00` (UV0)
    let airup_bytes = std::fs::read(uvc_directory.join("ntt_airup.uvc")).expect("read ntt_airup.uvc");
    let airup = chunithm_acroarts::uvc::UvcAnimation::parse(&airup_bytes).expect("parse ntt_airup.uvc");
    assert_eq!(airup.uv_tracks.len(), 3);
    assert_eq!(airup.uv_tracks[0].target_name, "up_00");
    assert_eq!(airup.uv_tracks[0].slot_name, "UV0");
    assert_eq!(airup.uv_tracks[2].target_name, "upa_00");
    assert_eq!(airup.uv_tracks[2].slot_name, "UV0");
    let [_, delta_v0] = airup.sample_uv_offset("up_00", "ntt_airup_00", 0.0);
    let [_, dv_half] = airup.sample_uv_offset("up_00", "ntt_airup_00", 1.0);
    let [_, additive_dv_half] = airup.sample_uv_offset("upa_00", "ntt_airupadd_04", 1.0);
    assert!((delta_v0 - 1.0).abs() < 0.05, "t=0 dv should start near 1.0, got {delta_v0}");
    assert!((dv_half - 3.5).abs() < 0.1, "t=1s dv should be ~3.5, got {dv_half}");
    assert!(
        (additive_dv_half - dv_half).abs() < 0.05,
        "additive pass upa_00 must scroll in lockstep with up_00"
    );

    // 2. `ntt_dmg.uvc`: 8 triplets across 4 materials, including `ct == 3` dense i16 spark flipbook
    let damage_bytes = std::fs::read(uvc_directory.join("ntt_dmg.uvc")).expect("read ntt_dmg.uvc");
    let damage = chunithm_acroarts::uvc::UvcAnimation::parse(&damage_bytes).expect("parse ntt_dmg.uvc");
    assert_eq!(damage.uv_tracks.len(), 8);
    assert_eq!(damage.uv_tracks[0].target_name, "dm_biri");
    assert_eq!(damage.uv_tracks[2].target_name, "dm_biri_add");
    assert_eq!(damage.uv_tracks[4].target_name, "dmg_spark");
    assert_eq!(damage.uv_tracks[6].target_name, "dmg_sp_add");
    let [biri_u0, _] = damage.sample_uv_offset("dm_biri", "", 0.0);
    let [biri_u_mid, _] = damage.sample_uv_offset("dm_biri", "", 0.4);
    assert!(biri_u_mid > biri_u0 + 0.3, "dm_biri q16 U scroll should advance: {biri_u0} -> {biri_u_mid}");
    let [sp_f0, _] = damage.sample_uv_offset("dmg_spark", "", 0.0);
    let [sp_f3, _] = damage.sample_uv_offset("dmg_spark", "", 3.5 / 60.0);
    let [sp_f6, _] = damage.sample_uv_offset("dmg_spark", "", 6.5 / 60.0);
    assert!(sp_f0.abs() < 1e-3, "dmg_spark frame 0 should be 0.0, got {sp_f0}");
    assert!((sp_f3 - 0.125).abs() < 0.005, "dmg_spark frame 3 should step to 0.125, got {sp_f3}");
    assert!((sp_f6 - 0.25).abs() < 0.005, "dmg_spark frame 6 should step to 0.25, got {sp_f6}");
    let [add_spark_f3, _] = damage.sample_uv_offset("dmg_sp_add", "", 3.5 / 60.0);
    assert!((add_spark_f3 - 0.125).abs() < 0.005, "dmg_sp_add frame 3 should step to 0.125, got {add_spark_f3}");

    // 3. `ntt_ahsdw.uvc` & `ntt_extap_nml.uvc`: 2 triplets each (Others + UV0)
    let extap_bytes = std::fs::read(uvc_directory.join("ntt_extap_nml.uvc")).expect("read ntt_extap_nml.uvc");
    let extap = chunithm_acroarts::uvc::UvcAnimation::parse(&extap_bytes).expect("parse ntt_extap_nml.uvc");
    assert_eq!(extap.uv_tracks.len(), 2);
    assert_eq!(extap.uv_tracks[1].target_name, "cha_eff");
    assert_eq!(extap.uv_tracks[1].slot_name, "UV0");
    let [_, ex_dv] = extap.sample_uv_offset("cha_eff", "", 0.5);
    assert!(ex_dv.abs() > 1e-3, "cha_eff UV0 scroll should animate, got {ex_dv}");
}

#[test]
fn metronome_clock_definition_explicit_clock_and_skill_in_timing() {
    // 1. Default `CLK_DEF 384` in 4/4 @ 120 BPM produces exactly 4 clicks in bar 0 (0.0, 0.5, 1.0, 1.5s),
    //    matching `chusanApp.exe:0x0122a6b0` (`Fumen::createClick`).
    let c2s_default = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4

TAP\t2\t0\t4\t4
";
    let chart_definition = chunithm_fumen::c2s::parse(c2s_default).expect("parse c2s_default");
    let compiled_definition = CompiledChart::compile(&chart_definition, false, true);
    assert_eq!(compiled_definition.metronome_times.len(), 4);
    for (i, &expected) in [0.0, 0.5, 1.0, 1.5].iter().enumerate() {
        assert!(
            (compiled_definition.metronome_times[i] - expected).abs() < 1e-6,
            "tick {i}: expected {expected}s, got {}",
            compiled_definition.metronome_times[i]
        );
    }

    // 2. `CLK_DEF 0` suppresses bar-0 clicks, while explicit `CLK` records are still emitted.
    let c2s_explicit = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
CLK\t1\t96
CLK\t1\t288

TAP\t2\t0\t4\t4
";
    let chart_expected = chunithm_fumen::c2s::parse(c2s_explicit).expect("parse c2s_explicit");
    let compiled_expected = CompiledChart::compile(&chart_expected, false, true);
    assert_eq!(compiled_expected.metronome_times.len(), 2);
    assert!((compiled_expected.metronome_times[0] - 2.5).abs() < 1e-6);
    assert!((compiled_expected.metronome_times[1] - 3.5).abs() < 1e-6);

    // 3. `PlaySession` fires `SoundEvent::SkillIn` once during pre-chart intro (`-pre_roll + 0.5s`)
    //    and `SoundEvent::Metronome` 4 times across bar 0; `skip_entry_animation` suppresses `SkillIn`.
    let input = InputState::default();
    let mut settings = chunithm_settings("000001");
    settings.skip_entry_animation = false;
    let pre_roll = chunithm_play::pre_chart_intro_seconds(&settings);
    let mut engine = PlaySession::new(&compiled_definition);
    engine.seek(&compiled_definition, -pre_roll);
    let delta_time = 1.0 / 120.0;
    let mut t = -pre_roll;
    let mut skill_times = Vec::new();
    let mut metro_times = Vec::new();
    while t < 2.0 {
        t += delta_time;
        for sound_event in engine.update(&compiled_definition, t, delta_time, &input, &settings, true) {
            if sound_event == chunithm_play::SoundEvent::SkillIn {
                skill_times.push(t);
            } else if sound_event == chunithm_play::SoundEvent::Metronome {
                metro_times.push(t);
            }
        }
    }
    if pre_roll > 0.0 {
        assert_eq!(skill_times.len(), 1);
        assert!((skill_times[0] - (-pre_roll + 0.5)).abs() < 0.05);
    }
    assert_eq!(metro_times.len(), 4);
    for (i, &expected) in [0.0, 0.5, 1.0, 1.5].iter().enumerate() {
        assert!((metro_times[i] - expected).abs() < 0.02);
    }

    settings.skip_entry_animation = true;
    let mut skipped_engine = PlaySession::new(&compiled_definition);
    skipped_engine.seek(&compiled_definition, -1.0);
    let mut t2 = -1.0;
    let mut skipped_skill = 0_usize;
    while t2 < 0.5 {
        t2 += delta_time;
        for sound_event in skipped_engine.update(&compiled_definition, t2, delta_time, &input, &settings, true) {
            if sound_event == chunithm_play::SoundEvent::SkillIn {
                skipped_skill += 1;
            }
        }
    }
    assert_eq!(skipped_skill, 0, "skip_entry_anim must not emit SkillIn SFX");
}

#[test]
fn air_slide_sustain_tick_distinct_from_air_hold_tick() {
    // `NotesEffectTableRecord.bin`: AirHold [10] has EF_Tap_Bomb (23) on sustain ticks, whereas
    // AirSlide [11] has bomb ID 0 (no bomb, only EF_Tap_text popup). Verify the engine emits
    // `HitEffectKind::AirHoldTick` for AirHold and `HitEffectKind::AirSlideTick` for AirSlide.
    let c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4

TAP\t1\t0\t0\t4
AHD\t1\t0\t0\t4\tTAP\t384
TAP\t3\t0\t8\t4
ASC\t3\t0\t8\t4\tTAP\t5.0\t384\t10\t4\t5.0\tDEF
";
    let chart = chunithm_fumen::c2s::parse(c2s).expect("parse air hold + air slide");
    let compiled = CompiledChart::compile(&chart, false, true);
    let input = InputState::default();
    let settings = chunithm_settings("000001");
    let mut engine = PlaySession::new(&compiled);
    let delta_time = 1.0 / 120.0;
    let mut t = 0.0;
    let mut saw_hold_tick = false;
    let mut saw_slide_tick = false;
    while t < 8.5 {
        t += delta_time;
        let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
        for f in &engine.flashes {
            if f.kind == chunithm_play::HitEffectKind::AirHoldTick {
                saw_hold_tick = true;
            }
            if f.kind == chunithm_play::HitEffectKind::AirSlideTick {
                saw_slide_tick = true;
            }
        }
    }
    assert!(saw_hold_tick, "AirHold sustain ticks must emit HitEffectKind::AirHoldTick");
    assert!(saw_slide_tick, "AirSlide sustain ticks must emit HitEffectKind::AirSlideTick");
}

#[test]
fn ir_sensor_height_table_matches_chusanapp() {
    use chunithm_acroarts::ir_sensor_bar_flags;

    assert_eq!(ir_sensor_bar_flags(0), [false, false, false, false, false]);
    assert_eq!(ir_sensor_bar_flags(50), [false, false, false, false, false]);
    assert_eq!(ir_sensor_bar_flags(51), [true, false, false, false, false]);
    assert_eq!(ir_sensor_bar_flags(70), [true, false, false, false, false]);
    assert_eq!(ir_sensor_bar_flags(90), [true, true, false, false, false]);
    assert_eq!(ir_sensor_bar_flags(110), [false, true, false, false, false]);
    assert_eq!(ir_sensor_bar_flags(130), [false, true, true, false, false]);
    assert_eq!(ir_sensor_bar_flags(150), [false, false, true, false, false]);
    assert_eq!(ir_sensor_bar_flags(170), [false, false, true, true, false]);
    assert_eq!(ir_sensor_bar_flags(190), [false, false, false, true, false]);
    assert_eq!(ir_sensor_bar_flags(210), [false, false, false, true, true]);
    assert_eq!(ir_sensor_bar_flags(230), [false, false, false, false, true]);
    assert_eq!(ir_sensor_bar_flags(231), [false, false, false, false, false]);
}

#[test]
fn melodiniq_air_slide_continuity_ir_bar_and_cyan_slide_parity() {
    let Some(chart) = load_c2s("music2999/2999_04.c2s") else {
        return;
    };
    let compiled = CompiledChart::compile(&chart, false, true);
    let metadata = ChartInformation {
        title: "Melodiniq".to_string(),
        artist: "onoken a.k.a. owl*tree".to_string(),
        difficulty: Difficulty::Ultima,
        level: "16".to_string(),
        we_attribute: String::new(),
    };
    let settings = chunithm_settings("stage000012");
    let input = InputState::default();

    let t0 = compiled.bar_lines.get(64).map_or(80.0, |b| b.time);
    let t1 = compiled.bar_lines.get(65).map_or(t0 + 1.5, |b| b.time);
    let t_view = t0 + (t1 - t0) * 0.56;
    let mut engine = PlaySession::new(&compiled);
    engine.seek(&compiled, (t_view - 0.15).max(0.0));
    let delta_time = 1.0 / 120.0;
    let mut current_t = (t_view - 0.15).max(0.0);
    while current_t < t_view {
        current_t += delta_time;
        let _ = engine.update(&compiled, current_t, delta_time, &input, &settings, true);
    }
    assert!(engine.air_hold_active, "Bar 64 AirSlide must be active");
    assert!(engine.air_hand_height.is_some(), "Bar 64 must report live air_hand_height");

    let (width, height) = (640_u32, 360_u32);
    let rgba = render_rgba(width, height, &compiled, &metadata, &engine, &input, &settings);

    // 1. Active green AirSlide on the left lanes must continue smoothly BELOW the green Air
    //    Judgment Line (`y ≈ 245` on 360p) all the way down to the gold ground judge line (`y ≈ 325`).
    let mut green_below_air_line = 0usize;
    for py in 265..315 {
        for px in 140..250 {
            let offset = ((py * width + px) * 4) as usize;
            let (red, green, blu) = (rgba[offset], rgba[offset + 1], rgba[offset + 2]);
            if green > 140 && green > red.saturating_add(40) && green > blu.saturating_add(40) {
                green_below_air_line += 1;
            }
        }
    }
    assert!(
        green_below_air_line > 150,
        "active AirSlide must continue below the green Air Judgment Line (got {green_below_air_line} green pixels)"
    );

    // 2. Active zigzag Slide mid-span at/above the judge line must be electric cyan/white,
    //    never bright pink/magenta (`red > green + 40 && blu > green + 30`).
    let mut cyan_px = 0usize;
    let mut pink_px = 0usize;
    for py in 240..315 {
        for px in 270..430 {
            let offset = ((py * width + px) * 4) as usize;
            let (red, green, blu) = (rgba[offset], rgba[offset + 1], rgba[offset + 2]);
            if green > 200 && blu > 220 {
                cyan_px += 1;
            }
            if red > 180 && blu > 140 && red > green.saturating_add(40) {
                pink_px += 1;
            }
        }
    }
    assert!(cyan_px > 400, "active mid-span Slide must be bright cyan/white (got {cyan_px})");
    assert!(pink_px < 40, "active mid-span Slide must not turn pink/magenta (got {pink_px})");

    // 3. Red IR sensor height bar (`tag 2000`, `y ≈ 804/1080 = 268..288` on 360p) must be visible
    //    across the right empty lane region (`px = 420..500`, where no note covers it).
    let mut ir_red_px = 0usize;
    for py in 272..286 {
        for px in 420..500 {
            let offset = ((py * width + px) * 4) as usize;
            let (red, green, blu) = (rgba[offset], rgba[offset + 1], rgba[offset + 2]);
            if red > 110 && red > green.saturating_add(50) && red > blu.saturating_add(50) {
                ir_red_px += 1;
            }
        }
    }
    assert!(ir_red_px > 60, "red IR sensor height bar (tag 2000) must render below Air Judgment Line (got {ir_red_px})");
}

#[test]
fn remaining_visual_parity_assets_load_and_render() {
    let Some(pack) = chunithm_field::get_or_load_pack(&chunithm_data_directory()) else {
        return;
    };
    let playfield = pack.playfield_texture();
    let models = pack.note_models();

    // 1. Division-specific lane-line SVOs (`02`, `04`, `08`, `16`)
    for division in [2usize, 4, 8, 16] {
        assert!(playfield.field_line_for("white", division).is_some(), "missing white field line for div {division}");
    }
    // 2. Small counter scenes (`chu_count_*_s.afb`)
    assert!(playfield.combo_scene_s.is_some(), "chu_count_combo_s.afb must load");
    assert!(playfield.score_scene_s.is_some(), "chu_count_score_s.afb must load");
    assert!(playfield.border_scene_s.is_some(), "chu_count_border_s.afb must load");
    // 3. Remaining DDS variants + ColorFilter120FPS.afb
    assert!(playfield.field_joint_white.is_some(), "chu_notes_fieldjoint_v10_white_BC1.dds must load");
    assert!(playfield.airhold_line_sky.is_some(), "ntt_ahline_sky.dds must load");
    assert!(playfield.airhold_roof_sky.is_some(), "ntt_ahroof_sky.dds must load");
    assert!(playfield.airtrain.is_some(), "ntt_airtrain_04.dds must load");
    let cf = playfield.color_filter_120fps.expect("ColorFilter120FPS.afb must parse");
    assert!((cf.gamma_scale - 0.90).abs() < 1e-3);
    assert!((cf.brightness - 0.05).abs() < 1e-3);
    assert!((cf.contrast - 1.06).abs() < 1e-3);
    // 4. Remaining SVO meshes
    assert!(models.extap_noeff(4).is_some(), "ntt_extap_noeff_04.svo must load");
    assert!(models.air_hold_line_top(false).is_some(), "ntt_ahlinetop.svo must load");
    assert!(models.air_hold_line_top(true).is_some(), "ntt_ahlinetop_pink.svo must load");
    assert!(models.air_hold_roof_pink(4).is_some(), "ntt_ahroof_04_pink.svo must load");
    assert!(models.air_crush_ground_bar().is_some(), "ntt_airladgrd_04.svo must load");
    assert!(models.air_arch_bar().is_some(), "ntt_airarch_bar.svo must load");
    // 5. Official ddsFieldWall catalog & texture loading
    assert!(pack.game_data.catalog.field_walls.len() >= 3, "expected >= 3 ddsFieldWall skins");
    assert!(pack.load_field_wall_texture("ddsFieldWall0001").is_some(), "ddsFieldWall0001 must load");
}

#[test]
fn avatar_7slot_accessory_compositing_changes_rendered_pixels() {
    let Some(pack) = chunithm_field::get_or_load_pack(&chunithm_data_directory()) else {
        return;
    };
    for category in AvatarCategory::ALL {
        assert!(
            !pack.avatar_catalog.accessories(category).is_empty(),
            "category {category:?} must have scanned avatar accessories"
        );
    }

    let c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4

TAP\t2\t0\t0\t4
";
    let chart = chunithm_fumen::c2s::parse(c2s).expect("parse chart");
    let compiled = CompiledChart::compile(&chart, false, true);
    let metadata = ChartInformation::default();
    let input = InputState::default();
    let mut engine = PlaySession::new(&compiled);
    engine.seek(&compiled, 0.5);

    let default_settings = chunithm_settings("stage000012");
    let mut dressed_settings = default_settings.clone();
    // Pick a non-default accessory for every category that has more than 1 item.
    let pick_alternate = |category: AvatarCategory| -> String {
        let default_number = category.default_accessory_number();
        pack.avatar_catalog.accessories(category)
            .iter()
            .find(|a| a.number != default_number)
            .map_or_else(String::new, |a| a.id.clone())
    };
    dressed_settings.avatar_wear_id = pick_alternate(AvatarCategory::Wear);
    dressed_settings.avatar_head_id = pick_alternate(AvatarCategory::Head);
    dressed_settings.avatar_face_id = pick_alternate(AvatarCategory::Face);
    dressed_settings.avatar_skin_id = pick_alternate(AvatarCategory::Skin);
    dressed_settings.avatar_item_id = pick_alternate(AvatarCategory::Item);
    dressed_settings.avatar_front_id = pick_alternate(AvatarCategory::Front);
    dressed_settings.avatar_back_id = pick_alternate(AvatarCategory::Back);

    let (w, h) = (960_u32, 540_u32);
    let image_default = render_rgba(w, h, &compiled, &metadata, &engine, &input, &default_settings);
    let image_dressed = render_rgba(w, h, &compiled, &metadata, &engine, &input, &dressed_settings);

    // Compare the bottom-left avatar region (`x: 0..220, y: 260..540`).
    let mut difference_px = 0usize;
    for py in 260..540 {
        for px in 0..220 {
            let offset = ((py * w + px) * 4) as usize;
            let delta_red = image_default[offset].abs_diff(image_dressed[offset]);
            let delta_green = image_default[offset + 1].abs_diff(image_dressed[offset + 1]);
            let delta_blue = image_default[offset + 2].abs_diff(image_dressed[offset + 2]);
            if u16::from(delta_red) + u16::from(delta_green) + u16::from(delta_blue) > 30 {
                difference_px += 1;
            }
        }
    }
    assert!(
        difference_px > 1500,
        "7-slot dressed avatar must visibly differ from default penguin in bottom-left HUD (diff_px={difference_px})"
    );

    if std::env::var_os("VERIFY_DUMP_PNG").is_some() {
        write_png(
            "/home/polaris/.gemini/antigravity-cli/brain/9df7b1cc-b2ff-486c-8244-9a7277ecaa01/scratch/verify_avatar_7slot.png",
            w,
            h,
            &image_dressed,
        );
    }
}

#[test]
fn skill_boost_death_penalty_track_fail_and_custom_gauge_rules() {
    let Some(pack) = chunithm_field::get_or_load_pack(&chunithm_data_directory()) else {
        return;
    };
    let hard = pack.game_data.catalog.find_skill("skill104003").expect("HARD skill104003 must load");
    assert_eq!(hard.rules.death_penalty.map(|d| (d.min_bad_tier, d.max_count)), Some((4, 10)));
    assert!(
        hard.rules.gauge_assists.iter().any(|g| (g.rate_add_percent - 230.0).abs() < 0.1),
        "skill104003 must parse 230% gauge boost from Skill.xml"
    );

    // Build a 15-note chart at 120 BPM (1 note every 0.5s).
    let mut c2s = String::from(
        "VERSION\t1.13.00\t1.13.00\nMUSIC\t0\nBPM_DEF\t120.000\t120.000\t120.000\t120.000\nMET_DEF\t4\t4\nRESOLUTION\t384\nCLK_DEF\t0\nBPM\t0\t0\t120.000\nMET\t0\t0\t4\t4\n",
    );
    for i in 0..15 {
        use std::fmt::Write as _;
        let bar = 1 + i / 4;
        let tick = (i % 4) * 96;
        let _ = writeln!(c2s, "TAP\t{bar}\t{tick}\t0\t4");
    }
    let chart = chunithm_fumen::c2s::parse(&c2s).expect("parse 15-tap chart");
    let compiled = CompiledChart::compile(&chart, false, true);

    // 1. AutoPlay with HARD (230%) fills dramatically more gauge points than None (skill000000).
    let input = InputState::default();
    let mut s_none = chunithm_settings("stage000012");
    s_none.skill_id = "skill000000".to_owned();
    let mut s_hard = chunithm_settings("stage000012");
    s_hard.skill_id = "skill104003".to_owned();

    let mut engine_none = PlaySession::new(&compiled);
    let mut engine_hard = PlaySession::new(&compiled);
    for step in 0..700 {
        let t = f64::from(step) / 60.0;
        let _ = engine_none.update(&compiled, t, 1.0 / 60.0, &input, &s_none, true);
        let _ = engine_hard.update(&compiled, t, 1.0 / 60.0, &input, &s_hard, true);
    }
    assert!(
        engine_hard.gauge_points > engine_none.gauge_points * 2.0,
        "HARD 230% must gain >2x gauge points vs no skill ({} vs {})",
        engine_hard.gauge_points,
        engine_none.gauge_points
    );
    assert!(engine_hard.skill_bonus_gauge_points > 100_000.0);

    // 2. Manual mode with 0 inputs triggers 10 MISS -> HARD Track Fail (`track_failed == true`).
    s_hard.auto_play = false;
    let mut engine_fail = PlaySession::new(&compiled);
    let mut saw_fail_sound_effect = false;
    for step in 0..600 {
        let t = f64::from(step) / 60.0;
        for sound_event in engine_fail.update(&compiled, t, 1.0 / 60.0, &input, &s_hard, true) {
            if sound_event == chunithm_play::SoundEvent::ResultFailed {
                saw_fail_sound_effect = true;
            }
        }
    }
    assert!(engine_fail.track_failed, "10 MISS on HARD must force Track Fail");
    assert_eq!(engine_fail.skill_remaining_limit, Some(0));
    assert!(!engine_fail.is_cleared(), "Track Fail must never report cleared");
    assert!(saw_fail_sound_effect, "Track Fail must emit ResultFailed sound event");
}

#[test]
#[expect(clippy::too_many_lines, reason = "verifies all 3 result pages and BGA decoding end-to-end")]
fn result_pages_0_1_2_and_bga_movie_render_cleanly() {
    let Some(pack) = chunithm_field::get_or_load_pack(&chunithm_data_directory()) else {
        return;
    };
    let c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4

TAP\t1\t0\t0\t4
FLK\t1\t96\t4\t4
HLD\t1\t192\t8\t4\t192
";
    let chart = chunithm_fumen::c2s::parse(c2s).expect("parse result test chart");
    let compiled = CompiledChart::compile(&chart, false, true);
    let metadata = ChartInformation {
        title: "Melodiniq".to_string(),
        artist: "onoken a.k.a. owl*tree".to_string(),
        difficulty: Difficulty::Ultima,
        level: "16".to_string(),
        we_attribute: String::new(),
    };
    let input = InputState::default();
    let mut settings = chunithm_settings("stage000012");
    settings.show_result_overlay = true;
    settings.field_wall = 6;
    settings.field_wall_id = "ddsFieldWall0001".to_owned();

    let mut engine = PlaySession::new(&compiled);
    for step in 0..900 {
        let t = f64::from(step) / 60.0;
        let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
    }
    assert!(engine.result_ready_age.is_some(), "result screen must be active");

    let (w, h) = (960_u32, 540_u32);
    settings.result_page = 0;
    let image_p0 = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
    settings.result_page = 1;
    let image_p1 = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
    settings.result_page = 2;
    let image_p2 = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);

    let count_difference = |a: &[u8], b: &[u8]| -> usize {
        a.as_chunks::<4>()
            .0
            .iter()
            .zip(b.as_chunks::<4>().0.iter())
            .filter(|(pa, pb)| {
                u16::from(pa[0].abs_diff(pb[0]))
                    + u16::from(pa[1].abs_diff(pb[1]))
                    + u16::from(pa[2].abs_diff(pb[2]))
                    > 24
            })
            .count()
    };
    assert!(count_difference(&image_p0, &image_p1) > 5000, "Result Page 1 (Note Detail & Skill) must differ from Page 0");
    assert!(count_difference(&image_p0, &image_p2) > 5000, "Result Page 2 (Result_02 Map/Bonus) must differ from Page 0");

    // Verify BGA movie decoding (`MOVIE_Melodiniq.enc` -> real non-black frame via ffmpeg).
    let movie = pack.game_data.catalog.find_movie_for_title("Melodiniq").expect("MOVIE_Melodiniq catalog entry");
    let bga = chunithm_movie::background_movie::BgaMoviePlayer::open(&movie.usm_path).expect("BGA movie opens");
    let mut bga_frame = None;
    for _ in 0..40 {
        if let Some(f) = bga.frame_at(1.0) {
            bga_frame = Some(f);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    let frame_texture = bga_frame.expect("BGA movie must decode frames from MOVIE_Melodiniq.enc");
    assert_eq!((frame_texture.width, frame_texture.height), (640, 360));

    // Verify Melodiniq gameplay defaults to its 3D stage (`stage000510`), NOT `MOVIE_Melodiniq.enc`:
    // in `chusanApp.exe`, `PartyMovie` (`0xdf1e90`) stops `CommonMovieObject` in `GameSetup`
    // (`0xdf20e1`) before `Play` begins.
    if let Some(melodiniq_chart) = load_c2s("music2999/2999_04.c2s") {
        let melodiniq_compiled = CompiledChart::compile(&melodiniq_chart, false, true);
        let melodiniq_settings = chunithm_settings("stage000510");
        assert!(
            !melodiniq_settings.bga_movie_enabled,
            "bga_movie_enabled must default to false so Melodiniq renders stage000510"
        );
        let stage510 = pack.load_stage("stage000510").expect("stage000510 loads");
        assert!(stage510.stage_vertex_count > 0, "stage000510 must have 3D stage geometry");
        let mut melodiniq_engine = PlaySession::new(&melodiniq_compiled);
        melodiniq_engine.seek(&melodiniq_compiled, 12.0);
        melodiniq_engine.playing = true;
        assert!(melodiniq_engine.result_ready_age.is_none(), "must be in active gameplay, not result screen");
        let image_stage_default = render_rgba(w, h, &melodiniq_compiled, &metadata, &melodiniq_engine, &input, &melodiniq_settings);
        if let Ok(dump_path) = std::env::var("VERIFY_STAGE510_PNG") {
            write_png(&dump_path, w, h, &image_stage_default);
        }
        // Comparing against a title with no matching `.enc` movie proves `stage000510` itself
        // renders behind the highway without `MOVIE_Melodiniq.enc` composited over it.
        let mut other_metadata = metadata.clone();
        other_metadata.title = "NoMovieTitle".to_string();
        let image_stage_other_title = render_rgba(w, h, &melodiniq_compiled, &other_metadata, &melodiniq_engine, &input, &melodiniq_settings);
        // Check the stage backdrop strip below the top HUD (y = 140..h): title text is only in the top header.
        let row_start = (140 * w * 4) as usize;
        assert_eq!(
            image_stage_default[row_start..],
            image_stage_other_title[row_start..],
            "Melodiniq playback with default settings must render stage000510 without compositing MOVIE_Melodiniq.enc"
        );
    }

    if std::env::var_os("VERIFY_DUMP_PNG").is_some() {
        write_png(
            "/home/polaris/.gemini/antigravity-cli/brain/9df7b1cc-b2ff-486c-8244-9a7277ecaa01/scratch/verify_result_page1_detail.png",
            w,
            h,
            &image_p1,
        );
        write_png(
            "/home/polaris/.gemini/antigravity-cli/brain/9df7b1cc-b2ff-486c-8244-9a7277ecaa01/scratch/verify_result_page2_map.png",
            w,
            h,
            &image_p2,
        );
        // Also dump gameplay frame with ddsFieldWall + BGA movie composited behind highway
        // (sample at t = 12.0s, past MOVIE_Melodiniq's black intro fade-in).
        let mut play_engine = PlaySession::new(&compiled);
        play_engine.seek(&compiled, 12.0);
        play_engine.playing = true;
        let mut wall_settings = chunithm_settings("stage000012");
        wall_settings.field_wall = 6;
        wall_settings.field_wall_id = "ddsFieldWall0001".to_owned();
        wall_settings.bga_movie_enabled = true;
        let _ = chunithm_movie::background_movie::sample_global_bga_frame(&movie.usm_path, 0.1);
        for _ in 0..80 {
            if let Some(texture) = chunithm_movie::background_movie::sample_global_bga_frame(&movie.usm_path, 12.0) {
                let _ = texture;
                // Wait until stream catches up to ~12s or has non-black pixels.
                std::thread::sleep(std::time::Duration::from_millis(30));
            } else {
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
        }
        let image_bga = render_rgba(w, h, &compiled, &metadata, &play_engine, &input, &wall_settings);
        write_png(
            "/home/polaris/.gemini/antigravity-cli/brain/9df7b1cc-b2ff-486c-8244-9a7277ecaa01/scratch/verify_bga_and_wall.png",
            w,
            h,
            &image_bga,
        );
        chunithm_movie::background_movie::stop_global_bga();
    }
}

#[test]
fn note_svo_geometry_stays_within_lane_span() {
    let Some(pack) = chunithm_field::get_or_load_pack(&chunithm_data_directory()) else {
        return;
    };
    let models = pack.note_models();

    // For every bucketed width 1..=16 across all ground & air note SVOs, the opaque note body's
    // transformed `vertex.x * (16.0 * w / base_width)` around `lane_center_x` must stay strictly
    // within `[lane_left_x(lane), lane_left_x(lane + w)]`.
    let max_body_abs_x = |svo: &chunithm_acroarts::svo::SvoModel| -> f32 {
        let mut best = 0.0_f32;
        for node in &svo.nodes {
            let mut sx = node.scale[0];
            let mut tx = node.translation[0];
            let mut p = node.parent;
            while let Some(pi) = p {
                let parent_node = &svo.nodes[pi];
                tx = tx * parent_node.scale[0] + parent_node.translation[0];
                sx *= parent_node.scale[0];
                p = parent_node.parent;
            }
            for &bi in &node.batches {
                let b = &svo.batches[bi];
                if svo.materials.get(b.material_index).is_some_and(|m| m.is_translucent) {
                    continue;
                }
                for v in &b.gpu_mesh.vertices {
                    best = best.max((v.pos[0] * sx + tx).abs());
                }
            }
        }
        best
    };

    for w in 1_u16..=16 {
        let wi = usize::from(w);
        let wf = f32::from(w);
        let half_lane_span = 32.0 * wf;
        let check = |label: &str, svo: &chunithm_acroarts::svo::SvoModel, bw: u32| {
            let bw_f = f32::from(u16::try_from(bw).expect("base_width fits u16"));
            assert!(bw > 0, "{label} must have positive base_width");
            let scaled_half = max_body_abs_x(svo) * (16.0 * wf / bw_f);
            assert!(
                scaled_half <= half_lane_span + 4.0,
                "{label} (w={w}, bw={bw}) overflows lane span: half={scaled_half:.2} vs {half_lane_span:.2}"
            );
        };
        for sprite_id in 0..=8u8 {
            if let Some((svo, bw)) = models.ground_cap(sprite_id, wi) {
                check(&format!("ground_cap({sprite_id})"), svo, bw);
            }
        }
        for down in [false, true] {
            for inverted in [false, true] {
                if let Some((svo, bw)) = models.air_arrow(down, false, inverted, wi) {
                    check(&format!("air_arrow(down={down}, inv={inverted})"), svo, bw);
                }
            }
        }
        if let Some((svo, bw)) = models.air_action(wi) {
            check("air_action", svo, bw);
        }
        for is_head in [false, true] {
            if let Some((svo, bw)) = models.air_crush_bar(is_head, wi) {
                check(&format!("air_crush_bar(head={is_head})"), svo, bw);
            }
        }
    }
}

#[test]
fn note_svos_stay_within_playfield_boundaries() {
    if chunithm_field::get_or_load_pack(&chunithm_data_directory()).is_none() {
        return;
    }

    // Pixel-level boundary regression reproducing Screenshot_20261222_191707.png:
    // width-5 notes on lanes 0..5 (left edge) & 11..16 (right edge), width-7 on 0..7 & 9..16,
    // and a width-12 ExTAP + AirUp on lanes 4..16 (touching right edge).
    let bare_c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
";
    let edge_c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4

CHR\t2\t0\t0\t5\tUP
TAP\t2\t20\t4\t5
TAP\t2\t40\t11\t5
CHR\t2\t60\t4\t12\tUP
AIR\t2\t60\t4\t12
TAP\t2\t80\t0\t7
TAP\t2\t100\t9\t7
";
    let bare_compiled = CompiledChart::compile(&chunithm_fumen::c2s::parse(bare_c2s).expect("bare"), false, true);
    let edge_compiled = CompiledChart::compile(&chunithm_fumen::c2s::parse(edge_c2s).expect("edge"), false, true);
    let metadata = ChartInformation::default();
    let input = InputState::default();
    let mut settings = chunithm_settings("stage000012");
    settings.auto_play = false;
    settings.field_info = FieldInfo::Off;

    let mut bare_engine = PlaySession::new(&bare_compiled);
    let mut edge_engine = PlaySession::new(&edge_compiled);
    bare_engine.seek(&bare_compiled, 3.98);
    edge_engine.seek(&edge_compiled, 3.98);

    let (w, h) = (960_u16, 540_u16);
    let bare_rgba = render_rgba(u32::from(w), u32::from(h), &bare_compiled, &metadata, &bare_engine, &input, &settings);
    let edge_rgba = render_rgba(u32::from(w), u32::from(h), &edge_compiled, &metadata, &edge_engine, &input, &settings);

    // Project playfield edge X at every scanline using the exact CHUNITHM camera.
    let mut framebuffer_camera = Framebuffer::new(u32::from(w), u32::from(h));
    framebuffer_camera.set_custom_camera([0.0, 912.0, 1744.0], [0.0, 48.0, -1304.0], [0.0, 1.0, 0.0], 27.5, 16.0, 24_000.0);
    let mut min_x_by_y = vec![f32::from(w); usize::from(h)];
    let mut max_x_by_y = vec![0.0_f32; usize::from(h)];
    for step in 0_u16..=2000 {
        let z = 240.0 - (f32::from(step) / 2000.0) * 7200.0;
        let Some([lx, ly]) = framebuffer_camera.project_point([-528.0, 0.8, z]) else { continue };
        let Some([rx, ry]) = framebuffer_camera.project_point([528.0, 0.8, z]) else { continue };
        for (px, py) in [(lx, ly), (rx, ry)] {
            let yi = py.round() as i32;
            if yi >= 0 && yi < i32::from(h) {
                let y = yi as usize;
                min_x_by_y[y] = min_x_by_y[y].min(px);
                max_x_by_y[y] = max_x_by_y[y].max(px);
            }
        }
    }
    for y in 1..usize::from(h) {
        if min_x_by_y[y] > max_x_by_y[y] && min_x_by_y[y - 1] <= max_x_by_y[y - 1] {
            min_x_by_y[y] = min_x_by_y[y - 1];
            max_x_by_y[y] = max_x_by_y[y - 1];
        }
    }

    let mut leaked_px = 0usize;
    for y in 150..500usize {
        if min_x_by_y[y] > max_x_by_y[y] {
            continue;
        }
        let lx = (min_x_by_y[y].floor() as i32 - 3).max(0) as usize;
        let rx = (max_x_by_y[y].ceil() as i32 + 3).clamp(0, i32::from(w) - 1) as usize;
        for x in 0..usize::from(w) {
            if x >= lx && x <= rx {
                continue;
            }
            let offset = (y * usize::from(w) + x) * 4;
            let difference = u16::from(edge_rgba[offset].abs_diff(bare_rgba[offset]))
                + u16::from(edge_rgba[offset + 1].abs_diff(bare_rgba[offset + 1]))
                + u16::from(edge_rgba[offset + 2].abs_diff(bare_rgba[offset + 2]));
            if difference > 40 {
                leaked_px += 1;
            }
        }
    }
    assert_eq!(
        leaked_px, 0,
        "notes must stay strictly inside the playfield borders (found {leaked_px} leaked pixels outside highway)"
    );

    if std::env::var_os("VERIFY_DUMP_PNG").is_some() {
        write_png(
            "/home/polaris/.gemini/antigravity-cli/brain/9df7b1cc-b2ff-486c-8244-9a7277ecaa01/scratch/verify_note_boundaries.png",
            u32::from(w),
            u32::from(h),
            &edge_rgba,
        );
    }
}

#[test]
fn hold_sustain_has_no_grey_bar_below_judge_line() {
    if chunithm_field::get_or_load_pack(&chunithm_data_directory()).is_none() {
        return;
    }

    // Bare chart vs active Hold on lanes 8..12 (reproducing the user's screenshots).
    let bare_c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
";
    let hold_c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4

HLD\t2\t0\t8\t4\t768
";
    let bare_compiled = CompiledChart::compile(&chunithm_fumen::c2s::parse(bare_c2s).expect("bare"), false, true);
    let hold_compiled = CompiledChart::compile(&chunithm_fumen::c2s::parse(hold_c2s).expect("hold"), false, true);
    let metadata = ChartInformation::default();
    let input = InputState::default();
    let mut settings = chunithm_settings("stage000012");
    settings.auto_play = true;
    settings.field_info = FieldInfo::Off;

    let mut bare_engine = PlaySession::new(&bare_compiled);
    let mut hold_engine = PlaySession::new(&hold_compiled);
    let mut t = 3.90;
    while t < 4.27 {
        t += 1.0 / 60.0;
        bare_engine.update(&bare_compiled, t, 1.0 / 60.0, &input, &settings, true);
        hold_engine.update(&hold_compiled, t, 1.0 / 60.0, &input, &settings, true);
    }
    assert_eq!(
        hold_engine.active_ground_long_lanes,
        0b0000_1111_0000_0000,
        "lanes 8..12 should be active ground Hold sustain"
    );

    let (w, h) = (1280_u32, 720_u32);
    let bare_rgba = render_rgba(w, h, &bare_compiled, &metadata, &bare_engine, &input, &settings);
    let hold_rgba = render_rgba(w, h, &hold_compiled, &metadata, &hold_engine, &input, &settings);

    if std::env::var_os("VERIFY_DUMP_PNG").is_some() {
        write_png(
            "/home/polaris/.gemini/antigravity-cli/brain/9df7b1cc-b2ff-486c-8244-9a7277ecaa01/scratch/after_grey_bar.png",
            w,
            h,
            &hold_rgba,
        );
    }

    // Check the region below the judgment line inside lanes 8..12 where the synthetic Z=+75 quad
    // used to draw a flat translucent grey rectangle (`y = 684..696`, `x = 655..820` at 1280x720).
    // Clear hold flashes first so only the Hold body + keybeam pass is measured cleanly.
    hold_engine.flashes.clear();
    hold_engine.popups.clear();
    let hold_clean = render_rgba(w, h, &hold_compiled, &metadata, &hold_engine, &input, &settings);

    let mut difference_px = 0usize;
    for y in 684..700u32 {
        for x in 655..820u32 {
            let offset = ((y * w + x) * 4) as usize;
            let difference = u16::from(hold_clean[offset].abs_diff(bare_rgba[offset]))
                + u16::from(hold_clean[offset + 1].abs_diff(bare_rgba[offset + 1]))
                + u16::from(hold_clean[offset + 2].abs_diff(bare_rgba[offset + 2]));
            if difference > 15 {
                difference_px += 1;
            }
        }
    }
    assert_eq!(
        difference_px, 0,
        "active Hold sustain must not paint a grey bar below the judgment line (found {difference_px} altered pixels)"
    );
}

#[test]
fn small_counters_and_stage_effect_use_list_parity() {
    let Some(pack) = chunithm_field::get_or_load_pack(&chunithm_data_directory()) else {
        return;
    };

    // 1. Verify `st_effect_use_list.afb` (`AcroartsTableRecord[57]` `FLT_ST_Use`) loads all 15
    //    AcroArts stage light, wind, and post-process filter classes.
    let playfield = pack.playfield_texture();
    let use_list = playfield
        .stage_effect_use_list
        .as_ref()
        .expect("st_effect_use_list.afb must load via AcroartsTableRecord");
    for expected_type in [
        6_001_019_u32, // Wind
        6_001_100,     // LightAmbient
        6_001_101,     // LightParallel
        6_001_102,     // LightPoint
        6_001_104,     // LightFog
        6_001_106,     // LightHemiSphere
        6_001_107,     // LightReflectionMap
        6_001_109,     // LightRim
        6_001_112,     // LightSphereEnvMap
        6_001_114,     // LightShadowParallel
        6_001_203,     // FilterBloom
        6_001_205,     // FilterColor2
        6_001_208,     // FilterDof
        6_001_211,     // FilterMlaa
        6_001_213,     // FilterBloom2
    ] {
        assert!(
            use_list.supports_node_type(expected_type),
            "st_effect_use_list.afb missing registered node type {expected_type}"
        );
    }
    assert_eq!(use_list.default_lights.len(), 9, "expected 9 default stage lights");
    assert_eq!(use_list.default_filters.len(), 5, "expected 5 default stage filters");

    // 2. Verify all three small counter scenes (`chu_count_{combo,score,border}_s.afb`) load.
    assert!(playfield.combo_scene_s.is_some(), "chu_count_combo_s.afb must load");
    assert!(playfield.score_scene_s.is_some(), "chu_count_score_s.afb must load");
    assert!(playfield.border_scene_s.is_some(), "chu_count_border_s.afb must load");

    // 3. Render bare deck vs normal vs small counters for Combo, ScorePlus, and BorderSSSPlus
    //    and verify every small counter paints visible pixels distinct from bare & normal!
    let bare_c2s = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t0
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t0

BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
";
    let compiled = CompiledChart::compile(&chunithm_fumen::c2s::parse(bare_c2s).expect("bare"), false, true);
    let metadata = ChartInformation::default();
    let input = InputState::default();
    let mut engine = PlaySession::new(&compiled);
    engine.summary.combo = 1234;
    engine.summary.max_combo = 1234;
    engine.summary.total_notes = 1500;
    engine.summary.justice_critical = 1234;
    engine.summary.score = 834_567;
    engine.summary.forecast_score = 1_009_456;

    let (w, h) = (640_u32, 360_u32);
    let mut off_settings = chunithm_settings("stage000012");
    off_settings.field_info = FieldInfo::Off;
    let bare_rgba = render_rgba(w, h, &compiled, &metadata, &engine, &input, &off_settings);

    let count_difference = |a: &[u8], b: &[u8]| -> usize {
        let mut changed = 0usize;
        for y in 120..300u32 {
            for x in 180..460u32 {
                let offset = ((y * w + x) * 4) as usize;
                let d = u16::from(a[offset].abs_diff(b[offset]))
                    + u16::from(a[offset + 1].abs_diff(b[offset + 1]))
                    + u16::from(a[offset + 2].abs_diff(b[offset + 2]));
                if d > 20 {
                    changed += 1;
                }
            }
        }
        changed
    };

    for mode in [FieldInfo::Combo, FieldInfo::ScorePlus, FieldInfo::BorderS, FieldInfo::BorderSSSPlus] {
        let mut normal_s = chunithm_settings("stage000012");
        normal_s.field_info = mode;
        normal_s.small_field_counter = false;
        let normal_rgba = render_rgba(w, h, &compiled, &metadata, &engine, &input, &normal_s);

        let mut small_s = chunithm_settings("stage000012");
        small_s.field_info = mode;
        small_s.small_field_counter = true;
        let small_rgba = render_rgba(w, h, &compiled, &metadata, &engine, &input, &small_s);

        let normal_visibility = count_difference(&normal_rgba, &bare_rgba);
        let small_visibility = count_difference(&small_rgba, &bare_rgba);
        let vs_normal = count_difference(&small_rgba, &normal_rgba);
        assert!(
            small_visibility > 150,
            "small counter {mode:?} must paint visible pixels on the deck (got {small_visibility}, normal={normal_visibility})"
        );
        assert!(
            small_visibility < normal_visibility,
            "small counter {mode:?} should occupy fewer pixels than full counter (small={small_visibility}, normal={normal_visibility})"
        );
        assert!(
            vs_normal > 150,
            "small counter {mode:?} must visually differ from full counter (diff={vs_normal})"
        );
    }
}

#[test]
fn alter_ego_slp_spike_and_gimmicks_match_chusan_frame_by_frame() {
    let Some(chart) = load_c2s("music2978/2978_03.c2s") else {
        return;
    };
    let compiled = CompiledChart::compile(&chart, false, false);
    let settings = chunithm_settings("stage000012");
    let input = InputState::default();

    // Locate the timeline-20 Slide spanning bars 65:336..67:288 on lanes 0..3 (`L1496`).
    let tick_65_336 = 65 * 1920 + 336 * 5;
    let slide_idx = compiled
        .notes
        .iter()
        .position(|n| n.kind == PlayNoteKind::Slide && n.timeline == 20 && n.tick == tick_65_336)
        .expect("ALTER EGO bar 65:336 tl=20 Slide");

    let t_64_80 = chart.events.seconds_at(Tick(64 * 1920 + 80 * 5));
    let t_65_20 = chart.events.seconds_at(Tick(65 * 1920 + 20 * 5));
    let t_67_120 = chart.events.seconds_at(Tick(67 * 1920 + 120 * 5));
    let t_68_0 = chart.events.seconds_at(Tick(68 * 1920));

    // Verify zero unintended single-frame flash of `slide_idx` across every phase of 60Hz & 120Hz.
    for fps in [60.0_f64, 120.0_f64] {
        let dt = 1.0 / fps;
        for phase in 0..16 {
            let mut engine = PlaySession::new(&compiled);
            engine.seek(&compiled, t_64_80 - dt);
            engine.update(&compiled, t_64_80 - dt, dt, &input, &settings, true);
            let mut visible = Vec::new();
            let mut t = t_64_80 + (f64::from(phase) / 16.0) * dt;
            while t <= t_65_20 {
                engine.update(&compiled, t, dt, &input, &settings, true);
                assert!(engine.chunithm_active_visual_notes(&mut visible));
                if visible.contains(&slide_idx) {
                    let note = &compiled.notes[slide_idx];
                    let high_div = engine.high_speed_divisor();
                    let min_z = note
                        .path
                        .iter()
                        .map(|p| {
                            let pg = compiled.note_progress(p.timeline, p.note_speed, t, p.time, high_div);
                            pg.mul_add(-400.0, -65.0)
                        })
                        .fold(f64::INFINITY, f64::min);
                    assert!(
                        min_z > 50.0,
                        "ALTER EGO fps={fps} phase={phase} t={t:.6}: slide updated with Z_cab={min_z:.2} <= +50"
                    );
                }
                t += dt;
            }
            while t <= t_67_120 {
                engine.update(&compiled, t, dt, &input, &settings, true);
                t += dt;
            }
            assert!(engine.chunithm_active_visual_notes(&mut visible));
            assert!(visible.contains(&slide_idx), "ALTER EGO bar 65:336 slide must be active at bar 67:120");
            while t <= t_68_0 {
                engine.update(&compiled, t, dt, &input, &settings, true);
                t += dt;
            }
            assert_eq!(engine.summary.miss, 0);
        }
    }

    // Optional visual frame dump when `LUMINA_DUMP_ALTER_EGO_DIR` is set.
    if let Ok(out_dir) = std::env::var("LUMINA_DUMP_ALTER_EGO_DIR") {
        let _ = std::fs::create_dir_all(&out_dir);
        let metadata = ChartInformation {
            title: "ALTER EGO".to_string(),
            artist: "Yuta Imai vs Qlarabelle".to_string(),
            difficulty: Difficulty::Master,
            level: "15".to_string(),
            ..ChartInformation::default()
        };
        let (w, h) = (960_u32, 540_u32);
        let dt = 1.0 / 60.0;
        let t_64_96 = chart.events.seconds_at(Tick(64 * 1920 + 96 * 5));

        // 1. Continuous 60Hz playback across the exact `64:96` spike (`64:96 - 3f .. + 8f`)
        //    landing directly on the exact millisecond `t_64_96` where the flash previously occurred!
        let mut engine = PlaySession::new(&compiled);
        let t_prime = t_64_96 - 10.0 * dt;
        engine.seek(&compiled, t_prime);
        for k in 0..=18 {
            let t = t_prime + f64::from(k) * dt;
            engine.update(&compiled, t, dt, &input, &settings, true);
            if (7..=16).contains(&k) {
                let rgba = render_rgba(w, h, &compiled, &metadata, &engine, &input, &settings);
                write_png(&format!("{out_dir}/spike_60hz_k{k:02}_dt{:+04}ms.png", ((t - t_64_96) * 1000.0).round() as i32), w, h, &rgba);
            }
        }

        // 2. Also capture the 3 main ALTER EGO gimmick moments (gimmick 1 ~bar 13, gimmick 2 ~bar 66:0 decoy & 67:120 slide, gimmick 3 ~bar 88).
        for (label, tick) in [
            ("g1_bar13_192", 13 * 1920 + 192 * 5),
            ("g2_bar66_000", 66 * 1920),
            ("g2_bar67_120", 67 * 1920 + 120 * 5),
            ("g3_bar88_192", 88 * 1920 + 192 * 5),
        ] {
            let t_target = chart.events.seconds_at(Tick(tick));
            let mut g_engine = PlaySession::new(&compiled);
            let t0 = (t_target - 30.0 * dt).max(0.0);
            g_engine.seek(&compiled, t0);
            let mut t = t0;
            while t <= t_target + 1e-6 {
                g_engine.update(&compiled, t, dt, &input, &settings, true);
                t += dt;
            }
            let rgba = render_rgba(w, h, &compiled, &metadata, &g_engine, &input, &settings);
            write_png(&format!("{out_dir}/{label}.png"), w, h, &rgba);
        }
    }
}
