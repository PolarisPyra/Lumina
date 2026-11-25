//! Repeatable CPU rendering pipeline benchmark for UMIGURI's 3D playfield.
//!
//! Run with:
//! `cargo test -p umiguri --release --test bench_pipeline -- --nocapture`

#![expect(clippy::cast_precision_loss, reason = "benchmark timing statistics")]

use std::time::Instant;

use margrete_model::{
    BpmChange, Chart, Direction, LongAttr, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange, Tick,
};
use umiguri::raster::Framebuffer;
use umiguri::render::render_3d_scene;
use umiguri::{ChartMeta, CompiledChart, FieldInfo, GameEngine, InputState, UmiguriSettings};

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
            0 => chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, tick, lane, 4)),
            1 => chart.notes.push(Note::new(NoteKind::ExTap, LongAttr::None, tick, lane, 4)),
            2 => {
                let mut f = Note::new(NoteKind::Flick, LongAttr::None, tick, lane, 4);
                f.direction = Direction::UpRight;
                chart.notes.push(f);
            }
            3 => {
                let mut h = Note::new(NoteKind::Hold, LongAttr::Begin, tick, lane, 4);
                h.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(tick.0 + 480), lane, 4));
                chart.notes.push(h);
            }
            4 => {
                let mut s = Note::new(NoteKind::Slide, LongAttr::Begin, tick, lane, 4);
                s.children.push(Note::new(NoteKind::Slide, LongAttr::Step, Tick(tick.0 + 240), (lane + 4) % 13, 4));
                s.children.push(Note::new(NoteKind::Slide, LongAttr::End, Tick(tick.0 + 480), (lane + 2) % 13, 4));
                chart.notes.push(s);
            }
            _ => {
                let mut a = Note::new(NoteKind::Air, LongAttr::None, tick, lane, 4);
                a.direction = Direction::Center;
                chart.notes.push(a);
                chart.notes.push(Note::new(NoteKind::Damage, LongAttr::None, tick, (lane + 6) % 13, 3));
            }
        }
    }
    chart
}

fn bench_scenario(label: &str, chart: &Chart, w: u32, h: u32, frames: usize, include_render_image: bool) -> (f64, f64, f64) {
    let compiled = CompiledChart::compile(chart, false, true);
    let mut engine = GameEngine::new(&compiled);
    let settings = UmiguriSettings::default();
    let input = InputState::default();
    let meta = ChartMeta::default();
    let mut fb = Framebuffer::new(w, h);

    // Warm up caches & asset decoding.
    engine.seek(&compiled, 1.0);
    render_3d_scene(&mut fb, &compiled, &meta, &engine, &input, &settings);

    let mut times_ms = Vec::with_capacity(frames);
    let dt = 1.0 / 120.0;
    let mut t = 1.0;

    for _ in 0..frames {
        t += dt;
        let _ = engine.update(&compiled, t, dt, &input, &settings, true);
        let start = Instant::now();
        render_3d_scene(&mut fb, &compiled, &meta, &engine, &input, &settings);
        if include_render_image {
            let _img = fb.to_render_image();
        }
        times_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    times_ms.sort_by(f64::total_cmp);
    let avg_ms = times_ms.iter().sum::<f64>() / frames as f64;
    let p99_ms = times_ms[(frames * 99 / 100).min(frames - 1)];
    let avg_fps = 1000.0 / avg_ms;
    let low_1pct_fps = 1000.0 / p99_ms;

    println!(
        "[{label:<38}] {w}x{h} | avg: {avg_ms:6.2} ms ({avg_fps:6.1} FPS) | p99: {p99_ms:6.2} ms (1% low: {low_1pct_fps:6.1} FPS)"
    );
    (avg_ms, p99_ms, avg_fps)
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
    let settings = UmiguriSettings::default();
    let input = InputState::default();

    let run_at_fps = |fps: usize| {
        let mut engine = GameEngine::new(&compiled);
        let dt = 1.0 / fps as f64;
        let total_frames = fps * 8; // 8.0 seconds exact
        for frame in 1..=total_frames {
            let t = frame as f64 * dt;
            let _ = engine.update(&compiled, t, dt, &input, &settings, true);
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
    chart.meta.main_timeline = 1;
    chart.events.scroll_speeds.push(ScrollSpeedChange {
        id: ObjectId::new(),
        timeline: 1,
        tick: Tick(0),
        speed: 2.0,
    });
    chart.events.note_speeds.push(NoteSpeedChange {
        id: ObjectId::new(),
        tick: Tick(1920), // 2.0s at 120 BPM
        speed: 2.5,
    });
    chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(1920), 4, 4));

    let compiled = CompiledChart::compile(&chart, false, true);
    assert!(compiled.has_scroll_mods);

    // Bar lines follow `main_timeline = 1` (speed 2.0): at t=0, bar at 1.0s has progress 2.0.
    let bar_pg = compiled.bar_progress(1.0, 0.0, 1.0);
    assert!((bar_pg - 2.0).abs() < 1e-9, "expected bar_pg=2.0 on main_timeline=1, got {bar_pg}");

    // Note with `SPDMOD` = 2.5 at t=2.0s: from visual_time=1.0s, distance = 1.0 * 2.5 = 2.5.
    let n = &compiled.notes[0];
    assert!((n.note_speed - 2.5).abs() < 1e-9);
    let pg_before = compiled.note_progress(n.timeline, n.note_speed, 1.0, n.time, 1.0);
    let pg_at = compiled.note_progress(n.timeline, n.note_speed, 2.0, n.time, 1.0);
    assert!((pg_before - 2.5).abs() < 1e-9, "expected SPDMOD progress 2.5, got {pg_before}");
    assert!(pg_at.abs() < 1e-9, "SPDMOD note must hit Pg=0 at exact note time, got {pg_at}");

    // Verify all FieldInfo modes render cleanly and produce non-empty output.
    let mut engine = GameEngine::new(&compiled);
    engine.summary.combo = 42;
    engine.summary.score = 1_008_500;
    engine.summary.forecast_score = 1_009_200;
    let input = InputState::default();
    let meta = ChartMeta::default();
    let mut fb = Framebuffer::new(320, 240);
    let mut settings = UmiguriSettings { field_info: FieldInfo::Off, ..UmiguriSettings::default() };
    render_3d_scene(&mut fb, &compiled, &meta, &engine, &input, &settings);
    let off_frame = fb.bgra.clone();

    for mode in [FieldInfo::Combo, FieldInfo::ScorePlus, FieldInfo::ScoreMinus, FieldInfo::BorderSSS, FieldInfo::BorderSSSPlus] {
        settings.field_info = mode;
        render_3d_scene(&mut fb, &compiled, &meta, &engine, &input, &settings);
        assert_ne!(fb.bgra, off_frame, "FieldInfo::{mode:?} should draw visible digits on the field");
    }
}

#[test]
fn verify_all_note_types_render() {
    let mut chart = Chart::default();
    // Place every note type in clear view around t = 1.0..2.0s (ticks 960..1920 at 120 BPM).
    chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(1080), 0, 4));
    chart.notes.push(Note::new(NoteKind::ExTap, LongAttr::None, Tick(1080), 5, 4));
    let mut flick = Note::new(NoteKind::Flick, LongAttr::None, Tick(1080), 10, 4);
    flick.direction = Direction::UpRight;
    chart.notes.push(flick);

    // Width-4 Damage note (exercises the fixed bucket-4 UV and fxDamageThunder overlay).
    chart.notes.push(Note::new(NoteKind::Damage, LongAttr::None, Tick(1320), 6, 4));

    // Hold with gradient body.
    let mut hold = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(1200), 1, 3);
    hold.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(1920), 1, 3));
    chart.notes.push(hold);

    // Curved Slide with step + gradient body.
    let mut slide = Note::new(NoteKind::Slide, LongAttr::Begin, Tick(1200), 11, 4);
    slide.children.push(Note::new(NoteKind::Slide, LongAttr::Step, Tick(1560), 9, 4));
    slide.children.push(Note::new(NoteKind::Slide, LongAttr::End, Tick(1920), 12, 4));
    chart.notes.push(slide);

    // Air arrow on Tap + AirHold with AirAction.
    let mut air = Note::new(NoteKind::Air, LongAttr::None, Tick(1440), 0, 4);
    air.direction = Direction::Center;
    chart.notes.push(air);

    let mut air_hold = Note::new(NoteKind::AirHold, LongAttr::Begin, Tick(1320), 5, 4);
    air_hold.children.push(Note::new(NoteKind::AirHold, LongAttr::Step, Tick(1560), 5, 4));
    air_hold.children.push(Note::new(NoteKind::AirHold, LongAttr::End, Tick(1920), 5, 4));
    chart.notes.push(air_hold);

    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = GameEngine::new(&compiled);
    let settings = UmiguriSettings::default();
    let input = InputState::default();
    let meta = ChartMeta::default();
    let mut fb = Framebuffer::new(960, 540);

    engine.seek(&compiled, 0.95);
    let _ = engine.update(&compiled, 1.0, 0.05, &input, &settings, true);
    render_3d_scene(&mut fb, &compiled, &meta, &engine, &input, &settings);

    // Verify framebuffer is non-trivial and static field cache matches a fresh render.
    let first_frame = fb.bgra.clone();
    assert!(first_frame.iter().any(|&b| b != 0));
    render_3d_scene(&mut fb, &compiled, &meta, &engine, &input, &settings);
    assert_eq!(first_frame, fb.bgra, "cached static sky/field pass must be pixel-identical to cold pass");

    if let Ok(path) = std::env::var("UMIGURI_DUMP_PNG") {
        let mut rgba = Vec::with_capacity(fb.bgra.len());
        for px in fb.bgra.as_chunks::<4>().0 {
            rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
        let img = image::RgbaImage::from_raw(fb.width, fb.height, rgba).expect("valid RGBA image");
        img.save(&path).expect("save verification PNG");
    }
}
