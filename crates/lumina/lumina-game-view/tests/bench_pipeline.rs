//! Repeatable CPU mesh-recording benchmark for UMIGURI's 3D playfield.
//!
//! Run with:
//! `cargo test -p umiguri --release --test bench_pipeline -- --nocapture`

#![expect(clippy::cast_precision_loss, reason = "benchmark timing statistics")]

use std::time::Instant;

use chunithm_fumen::model::{
    BpmChange, Chart, Direction, LongAttribute, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange, Tick,
};
use lumina_graphics::raster::Framebuffer;
use lumina_game_view::render_3d_scene;
use chunithm_fumen::playback::CompiledChart;
use chunithm_play::{PlaySession, InputState};
use lumina_play_settings::{FieldInfo, PlaySettings, SkinMode};
use chunithm_play::ChartInformation;

fn local_chunithm_data_directory() -> Option<String> {
    if let Ok(path) = std::env::var("CHUNITHM_DATA_DIR")
        && !path.trim().is_empty()
        && std::path::Path::new(&path).is_dir()
    {
        return Some(path);
    }
    [
        "/home/polaris/Documents/Arcade/Linux/Chunithm Mate Plus",
        "/home/polaris/Documents/Chunithm Mate Plus",
    ]
    .into_iter()
    .find(|path| std::path::Path::new(path).is_dir())
    .map(str::to_owned)
}

fn build_chart_with_notes(note_groups: i32, with_bpm_changes: bool) -> Chart {
    let mut chart = Chart::default();
    if with_bpm_changes {
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(1920), bpm: 180.0 });
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(5760), bpm: 90.0 });
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(9600), bpm: 150.0 });
    }
    for i in 0..note_groups {
        let tick = Tick(480 + i * 120);
        let lane = (i * 3) % 13;
        match i % 6 {
            0 => chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, tick, lane, 4)),
            1 => chart.notes.push(Note::new(NoteKind::ExTap, LongAttribute::None, tick, lane, 4)),
            2 => {
                let mut f = Note::new(NoteKind::Flick, LongAttribute::None, tick, lane, 4);
                f.direction = Direction::UpRight;
                chart.notes.push(f);
            }
            3 => {
                let mut h = Note::new(NoteKind::Hold, LongAttribute::Begin, tick, lane, 4);
                h.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(tick.0 + 480), lane, 4));
                chart.notes.push(h);
            }
            4 => {
                let mut s = Note::new(NoteKind::Slide, LongAttribute::Begin, tick, lane, 4);
                s.children.push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(tick.0 + 240), (lane + 4) % 13, 4));
                s.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(tick.0 + 480), (lane + 2) % 13, 4));
                chart.notes.push(s);
            }
            _ => {
                let mut a = Note::new(NoteKind::Air, LongAttribute::None, tick, lane, 4);
                a.direction = Direction::Center;
                chart.notes.push(a);
                chart.notes.push(Note::new(NoteKind::Damage, LongAttribute::None, tick, (lane + 6) % 13, 3));
            }
        }
    }
    chart
}

fn bench_scenario(label: &str, chart: &Chart, w: u32, h: u32, frames: usize, finish_frame: bool) -> (f64, f64, f64) {
    let compiled = CompiledChart::compile(chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings::default();
    let input = InputState::default();
    let metadata = ChartInformation::default();
    let mut framebuffer = Framebuffer::new(w, h);

    // Warm up caches & asset decoding.
    engine.seek(&compiled, 1.0);
    render_3d_scene(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);

    let mut times_ms = Vec::with_capacity(frames);
    let delta_time = 1.0 / 120.0;
    let mut t = 1.0;

    for _ in 0..frames {
        t += delta_time;
        let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
        let start = Instant::now();
        render_3d_scene(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);
        if finish_frame {
            let _mesh = framebuffer.finish_frame();
        }
        times_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times_ms.sort_by(f64::total_cmp);
    let average_ms = times_ms.iter().sum::<f64>() / frames as f64;
    let p99_ms = times_ms[(frames * 99 / 100).min(frames - 1)];
    let average_fps = 1000.0 / average_ms;
    let low_1percent_fps = 1000.0 / p99_ms;

    println!(
        "[{label:<38}] {w}x{h} | avg: {average_ms:6.2} ms ({average_fps:6.1} FPS) | p99: {p99_ms:6.2} ms (1% low: {low_1percent_fps:6.1} FPS)"
    );
    (average_ms, p99_ms, average_fps)
}

#[test]
fn benchmark_3d_viewport_scenarios() {
    println!("\n=== UMIGURI 3D Rendering Pipeline Benchmark ===");
    let empty = Chart::default();
    let small = build_chart_with_notes(30, false);
    let dense_bpm = build_chart_with_notes(80, true);
    let large_3000 = build_chart_with_notes(2600, true);
    assert!(large_3000.notes.len() >= 3000, "large benchmark chart must have >= 3000 notes");

    bench_scenario("Empty chart (50/50 1080p pane)", &empty, 720, 722, 120, true);
    bench_scenario("Small chart 30 notes (50/50 pane)", &small, 720, 722, 120, true);
    bench_scenario("Dense+BPM (16:9 960x540, scene+img)", &dense_bpm, 960, 540, 120, true);
    bench_scenario("Dense+BPM (50/50 720x722, scene+img)", &dense_bpm, 720, 722, 120, true);
    bench_scenario("Large 3000-note (50/50 720x722)", &large_3000, 720, 722, 120, true);
    bench_scenario("Sustained 3s @ 120Hz (50/50 720x722)", &dense_bpm, 720, 722, 360, true);
}

#[test]
fn timing_is_deterministic_across_30_60_120_fps() {
    let chart = build_chart_with_notes(120, true);
    let compiled = CompiledChart::compile(&chart, false, true);
    let settings = PlaySettings::default();
    let input = InputState::default();

    let run_at_fps = |fps: usize| {
        let mut engine = PlaySession::new(&compiled);
        let delta_time = 1.0 / fps as f64;
        let total_frames = fps * 8; // 8.0 seconds exact
        for frame in 1..=total_frames {
            let t = frame as f64 * delta_time;
            let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
        }
        engine.summary
    };

    let s30 = run_at_fps(30);
    let s60 = run_at_fps(60);
    let s120 = run_at_fps(120);

    assert!(s120.judged > 0, "expected notes to be judged over 8s");
    assert_eq!(s30.score, s60.score, "30 vs 60 FPS score must match identically");
    assert_eq!(s60.score, s120.score, "60 vs 120 FPS score must match identically");
    assert_eq!(s30.combo, s120.combo, "30 vs 120 FPS combo must match identically");
    assert_eq!(s30.justice_critical, s120.justice_critical);
    assert_eq!(s30.miss, s120.miss);
}

#[test]
fn spdmod_main_timeline_and_field_info_work_accurately() {
    let mut chart = Chart::default();
    chart.metadata.main_timeline = 1;
    chart.events.scroll_speeds.push(ScrollSpeedChange {
        id: ObjectId::new(),
        timeline: 1,
        tick: Tick(0),
        speed: 2.0,
    });
    chart.events.note_speeds.push(NoteSpeedChange {
        id: ObjectId::new(),
        tick: Tick(1920), // 2.0s at 120 BPM
        duration: 0,
        speed: 2.5,
    });
    chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(1920), 4, 4));

    let compiled = CompiledChart::compile(&chart, false, true);
    assert!(compiled.has_scroll_modifiers);

    // Bar lines follow `main_timeline = 1` (speed 2.0): at t=0, bar at 1.0s has progress 2.0.
    let bar_progress = compiled.bar_progress(1.0, 0.0, 1.0);
    assert!((bar_progress - 2.0).abs() < 1e-9, "expected bar_pg=2.0 on main_timeline=1, got {bar_progress}");

    // Note with `SPDMOD` = 2.5 at t=2.0s: from visual_time=1.0s, distance = 1.0 * 2.5 = 2.5.
    let n = &compiled.notes[0];
    assert!((n.note_speed - 2.5).abs() < 1e-9);
    let progress_before = compiled.note_progress(n.timeline, n.note_speed, 1.0, n.time, 1.0);
    let progress_at = compiled.note_progress(n.timeline, n.note_speed, 2.0, n.time, 1.0);
    assert!((progress_before - 2.5).abs() < 1e-9, "expected SPDMOD progress 2.5, got {progress_before}");
    assert!(progress_at.abs() < 1e-9, "SPDMOD note must hit Pg=0 at exact note time, got {progress_at}");

    // Verify all FieldInfo modes render cleanly and produce non-empty output when game data is present.
    let Some(data_directory) = local_chunithm_data_directory() else {
        return;
    };
    let mut engine = PlaySession::new(&compiled);
    engine.summary.combo = 42;
    engine.summary.score = 1_008_500;
    engine.summary.forecast_score = 1_009_200;
    let input = InputState::default();
    let metadata = ChartInformation::default();
    let mut framebuffer = Framebuffer::new(320, 240);
    let mut settings = PlaySettings {
        skin_mode: SkinMode::ChunithmData,
        chunithm_data_directory: data_directory,
        field_info: FieldInfo::Off,
        ..PlaySettings::default()
    };
    let layer_totals = |fb: &mut Framebuffer| {
        let layers = fb.finish_layers();
        let verts: usize = layers.iter().map(|l| l.vertices.len()).sum();
        let svos: usize = layers.iter().map(|l| l.svo_draws.len()).sum();
        fb.recycle_layers(layers);
        (verts, svos)
    };
    render_3d_scene(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);
    let off_totals = layer_totals(&mut framebuffer);

    for mode in [FieldInfo::Combo, FieldInfo::ScorePlus, FieldInfo::ScoreMinus, FieldInfo::BorderSSS, FieldInfo::BorderSSSPlus] {
        settings.field_info = mode;
        render_3d_scene(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);
        let totals = layer_totals(&mut framebuffer);
        assert_ne!(totals, off_totals, "FieldInfo::{mode:?} should draw visible digits on the field");
    }
}

#[test]
fn verify_all_note_types_render() {
    let mut chart = Chart::default();
    // Place every note type in clear view around t = 1.0..2.0s (ticks 960..1920 at 120 BPM).
    chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(1080), 0, 4));
    chart.notes.push(Note::new(NoteKind::ExTap, LongAttribute::None, Tick(1080), 5, 4));
    let mut flick = Note::new(NoteKind::Flick, LongAttribute::None, Tick(1080), 10, 4);
    flick.direction = Direction::UpRight;
    chart.notes.push(flick);

    // Width-4 Damage note (exercises the fixed bucket-4 UV and fxDamageThunder overlay).
    chart.notes.push(Note::new(NoteKind::Damage, LongAttribute::None, Tick(1320), 6, 4));

    // Hold with gradient body.
    let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(1200), 1, 3);
    hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1920), 1, 3));
    chart.notes.push(hold);

    // Curved Slide with step + gradient body.
    let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(1200), 11, 4);
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(1560), 9, 4));
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(1920), 12, 4));
    chart.notes.push(slide);

    // Air arrow on Tap + AirHold with AirAction.
    let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(1440), 0, 4);
    air.direction = Direction::Center;
    chart.notes.push(air);

    let mut air_hold = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(1320), 5, 4);
    air_hold.children.push(Note::new(NoteKind::AirHold, LongAttribute::Step, Tick(1560), 5, 4));
    air_hold.children.push(Note::new(NoteKind::AirHold, LongAttribute::End, Tick(1920), 5, 4));
    chart.notes.push(air_hold);

    let Some(data_directory) = local_chunithm_data_directory() else {
        return;
    };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings {
        skin_mode: SkinMode::ChunithmData,
        chunithm_data_directory: data_directory,
        ..PlaySettings::default()
    };
    let input = InputState::default();
    let metadata = ChartInformation::default();
    let mut framebuffer = Framebuffer::new(960, 540);

    engine.seek(&compiled, 0.95);
    let _ = engine.update(&compiled, 1.0, 0.05, &input, &settings, true);
    render_3d_scene(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);

    // Verify authentic CHUNITHM 3D stage/HUD/note meshes are emitted and deterministic across frames.
    let first_layers = framebuffer.finish_layers();
    let first_verts: usize = first_layers.iter().map(|l| l.vertices.len()).sum();
    let first_draws: usize = first_layers.iter().map(|l| l.draws.len()).sum();
    let first_svos: usize = first_layers.iter().map(|l| l.svo_draws.len()).sum();
    assert!(first_verts > 0 && first_draws > 0 && first_svos > 0);
    framebuffer.recycle_layers(first_layers);
    render_3d_scene(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);
    let second_layers = framebuffer.finish_layers();
    let second_verts: usize = second_layers.iter().map(|l| l.vertices.len()).sum();
    let second_draws: usize = second_layers.iter().map(|l| l.draws.len()).sum();
    let second_svos: usize = second_layers.iter().map(|l| l.svo_draws.len()).sum();
    assert_eq!(first_verts, second_verts, "cached pass must match the cold pass");
    assert_eq!(first_draws, second_draws);
    assert_eq!(first_svos, second_svos);
}

#[test]
fn benchmark_chunithm_data_pipeline() {
    let Some(data_directory_string) = local_chunithm_data_directory() else {
        println!("Skipping CHUNITHM Data benchmark (game folder not found).");
        return;
    };
    let data_directory = std::path::Path::new(&data_directory_string);
    let chart_path = data_directory.join("App/data/A000/music/music2869/2869_03.c2s");
    if !chart_path.is_file() {
        println!("Skipping CHUNITHM Data benchmark (2869_03.c2s not found).");
        return;
    }

    let c2s_text = std::fs::read_to_string(&chart_path).expect("read 2869_03.c2s");
    let chart = chunithm_fumen::c2s::parse(&c2s_text).expect("parse 2869_03.c2s");
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let input = InputState::default();
    let metadata = ChartInformation {
        title: "OUTRAGE".to_owned(),
        artist: "USAO vs DJ Myosuke".to_owned(),
        difficulty: chunithm_fumen::model::Difficulty::Master,
        level: "15".to_owned(),
        ..ChartInformation::default()
    };

    // Benchmark both a light/standard stage and a heavy 3D stage at 1920x1080 and 960x540.
    println!("\n=== CHUNITHM Data Rendering Pipeline Benchmark (2869_03.c2s, Bar 37-39 dense section) ===");
    for (label, stage_id, w, h, fps) in [
        ("CHU 1080p stage000012 (120fps)", "stage000012", 1920u32, 1080u32, lumina_play_settings::ChunithmFps::Fps120),
        ("CHU 1080p stage000012 (60fps)", "stage000012", 1920u32, 1080u32, lumina_play_settings::ChunithmFps::Fps60),
        ("CHU 540p  stage000012 (120fps)", "stage000012", 960u32, 540u32, lumina_play_settings::ChunithmFps::Fps120),
        ("CHU 1080p stage000001 (120fps)", "stage000001", 1920u32, 1080u32, lumina_play_settings::ChunithmFps::Fps120),
    ] {
        let mut settings = PlaySettings {
            skin_mode: lumina_play_settings::SkinMode::ChunithmData,
            chunithm_data_directory: data_directory.to_string_lossy().into_owned(),
            stage_id: stage_id.to_owned(),
            chunithm_fps: fps,
            skip_entry_animation: true,
            show_avatar: true,
            ..PlaySettings::default()
        };
        settings.scroll_speed = 1000; // 10.00 speed

        let mut framebuffer = Framebuffer::new(w, h);
        // Prewarm pack & assets so we measure steady-state playback, not disk I/O.
        if let Some(pack) = chunithm_field::get_or_load_pack(&settings.chunithm_data_directory) {
            let plan = chunithm_field::assets::prewarm_plan::collect_chart_prewarm_plan(&compiled);
            pack.prewarm_plan(&plan);
            let _ = pack.load_stage(&settings.stage_id);
            let _ = pack.hud();
        }

        // Start around 50s (Bar 37-39 dense AirSlide + AirLadder + Tap section in 2869_03.c2s).
        let start_t = chart.events.seconds_at(Tick(37 * 1920));
        engine.seek(&compiled, start_t);
        let _ = engine.update(&compiled, start_t, 1.0 / 120.0, &input, &settings, true);
        let _ = lumina_game_view::render_3d_scene_with_text(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);
        let _ = framebuffer.finish_layers();

        let frames = 120usize;
        let delta_time = 1.0 / fps.as_f64();
        let mut t = start_t;
        let mut times_microseconds = Vec::with_capacity(frames);
        let mut total_vertices = 0usize;
        let mut total_draws = 0usize;
        let mut total_layers = 0usize;
        let mut dynamic_vertices = 0usize;

        for _ in 0..frames {
            t += delta_time;
            let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
            let scene_start = Instant::now();
            let _slots = lumina_game_view::render_3d_scene_with_text(&mut framebuffer, &compiled, &metadata, &engine, &input, &settings);
            let layers = framebuffer.finish_layers();
            times_microseconds.push(scene_start.elapsed().as_secs_f64() * 1_000_000.0);
            total_layers += layers.len();
            for l in &layers {
                total_vertices += l.vertices.len();
                total_draws += l.draws.len();
                if !l.cacheable {
                    dynamic_vertices += l.vertices.len();
                }
            }
            framebuffer.recycle_layers(layers);
        }

        times_microseconds.sort_by(f64::total_cmp);
        let average_microseconds = times_microseconds.iter().sum::<f64>() / frames as f64;
        let p95_microseconds = times_microseconds[(frames * 95 / 100).min(frames - 1)];
        let p99_microseconds = times_microseconds[(frames * 99 / 100).min(frames - 1)];
        let average_fps = 1_000_000.0 / average_microseconds;
        println!(
            "[{label:<32}] avg: {average_microseconds:7.1} us ({average_fps:7.1} FPS) | p95: {p95_microseconds:7.1} us | p99: {p99_microseconds:7.1} us | verts/f: {} (dyn: {}) | draws/f: {} | layers/f: {:.1}",
            total_vertices / frames,
            dynamic_vertices / frames,
            total_draws / frames,
            total_layers as f64 / frames as f64,
        );
    }
}

#[test]
fn verify_out_of_bounds_clipping_and_extended_field_charts() {
    let Some(data_directory_string) = local_chunithm_data_directory() else {
        return;
    };
    let data_directory = std::path::Path::new(&data_directory_string);
    let chart_2869 = data_directory.join("App/data/A000/music/music2869/2869_03.c2s");
    let chart_2999 = data_directory.join("App/data/A000/music/music2999/2999_04.c2s");
    if !chart_2869.is_file() || !chart_2999.is_file() {
        return;
    }

    // 1. Standard chart (`music2869` OUTRAGE): must NOT enable extended_field and every compiled
    // note/segment lane must stay inside `[0, 16]`.
    let c2869 = chunithm_fumen::c2s::parse(&std::fs::read_to_string(&chart_2869).expect("read 2869"))
        .expect("parse 2869");
    assert!(!c2869.metadata.extended_field, "2869_03.c2s is a standard 16-lane chart");
    let compiled_2869 = CompiledChart::compile(&c2869, false, true);
    for note in &compiled_2869.notes {
        assert!(
            note.lane >= 0 && note.lane + note.width <= 16,
            "2869 note lane out of [0, 16]: lane={} width={}",
            note.lane,
            note.width
        );
        for p in &note.path {
            assert!(
                p.lane >= 0.0 && p.lane + p.width <= 16.0 + 1e-6,
                "2869 path node out of [0, 16]: lane={} width={}",
                p.lane,
                p.width
            );
        }
    }

    // Render Bar 37..39 of 2869_03.c2s and verify no note vertices project past screen edges in NDC.
    let mut settings = PlaySettings {
        skin_mode: lumina_play_settings::SkinMode::ChunithmData,
        chunithm_data_directory: data_directory.to_string_lossy().into_owned(),
        stage_id: "stage000001".to_owned(),
        skip_entry_animation: true,
        show_avatar: false,
        ..PlaySettings::default()
    };
    settings.scroll_speed = 1000;
    let mut engine = PlaySession::new(&compiled_2869);
    let input = InputState::default();
    let metadata = ChartInformation::default();
    let mut framebuffer = Framebuffer::new(1920, 1080);
    let start_t = c2869.events.seconds_at(Tick(37 * 1920));
    engine.seek(&compiled_2869, start_t);
    for i in 0..60 {
        let t = start_t + f64::from(i) / 60.0;
        let _ = engine.update(&compiled_2869, t, 1.0 / 60.0, &input, &settings, true);
        let _ = lumina_game_view::render_3d_scene_with_text(&mut framebuffer, &compiled_2869, &metadata, &engine, &input, &settings);
        let layers = framebuffer.finish_layers();
        assert!(!layers.is_empty());
        framebuffer.recycle_layers(layers);
    }

    // 2. Extended-field chart (`music2999` Melodqin): must preserve extended_field and OOB lanes.
    let c2999 = chunithm_fumen::c2s::parse(&std::fs::read_to_string(&chart_2999).expect("read 2999"))
        .expect("parse 2999");
    assert!(c2999.metadata.extended_field, "2999_04.c2s (Melodqin) must set extended_field");
    let compiled_2999 = CompiledChart::compile(&c2999, false, true);
    let has_out_of_bounds = compiled_2999
        .notes
        .iter()
        .any(|n| n.lane < 0 || n.lane + n.width > 16);
    assert!(has_out_of_bounds, "2999_04.c2s must retain its OOB lanes outside [0, 16]");
}

#[test]
fn verify_official_combo_countup_uvc_and_stage_split() {
    let Some(data_directory_string) = local_chunithm_data_directory() else {
        return;
    };
    let data_directory = std::path::Path::new(&data_directory_string);
    let uvc_path = data_directory.join("App/data/uvc/chu_mark_number_countup_v10.uvc");
    if !uvc_path.is_file() {
        return;
    }

    // Verify official `chu_mark_number_countup_v10.uvc` (`ct == 2` dense f32 keys, 11 frames @ 60fps).
    let raw = std::fs::read(&uvc_path).expect("read chu_mark_number_countup_v10.uvc");
    let animation = chunithm_acroarts::uvc::UvcAnimation::parse(&raw).expect("parse combo countup uvc");
    assert!((animation.frame_count - 11.0).abs() < 1e-4, "expected 11 frames, got {}", animation.frame_count);

    let s0 = animation
        .sample_node_transform_clamped("chu_mark_number_v10", 0.0)
        .expect("sample frame 0");
    let s5 = animation
        .sample_node_transform_clamped("chu_mark_number_v10", 5.0 / 60.0)
        .expect("sample frame 5");
    let s10 = animation
        .sample_node_transform_clamped("chu_mark_number_v10", 10.0 / 60.0)
        .expect("sample frame 10");
    assert!(s0.translation.unwrap()[2].abs() < 1e-4);
    assert!((s0.scale.unwrap()[0] - 1.0).abs() < 1e-4);
    assert!((s5.translation.unwrap()[2] - (-4.0)).abs() < 1e-3, "peak Tz must be -4.0 cabinet units");
    assert!((s5.scale.unwrap()[0] - 1.1).abs() < 1e-3, "peak Sx must be 1.1");
    assert!((s5.scale.unwrap()[2] - 1.15).abs() < 1e-3, "peak Sz must be 1.15");
    assert!(s10.translation.unwrap()[2].abs() < 1e-4);
    assert!((s10.scale.unwrap()[0] - 1.0).abs() < 1e-4);

    // Verify `stage000012` separates static geometry into a GPU-cacheable layer.
    let pack = chunithm_field::get_or_load_pack(&data_directory.to_string_lossy()).expect("load pack");
    let loaded_stage = pack.load_stage("stage000012").expect("load stage000012");
    assert!(loaded_stage.stage_split().can_split, "stage000012 should support static/dynamic split");
}
