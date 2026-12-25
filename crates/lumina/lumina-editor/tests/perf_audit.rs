//! Workspace-wide CPU and heap memory benchmark suite for Margrete.
//!
//! Run in release mode with:
//! `cargo test -p lumina-editor --release --test perf_audit -- --ignored --nocapture --test-threads=1`

#![expect(
    clippy::cast_precision_loss,
    reason = "benchmark harness statistics and synthetic chart generation"
)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::Instant;

use lumina_audio::Waveform;
use lumina_playback::{Schedule, Session};
use chunithm_charting::combo;
use lumina_editing::{History, NotePath, Object, Selection, commands};
use umiguri_charting::ugc;
use lumina_chart_image::{NoteIcons, Options as ImageOptions, render as render_chart_image};
use chunithm_charting::model::{
    BpmChange, Chart, Direction, LongAttribute, Note, NoteKind, NoteSpeedChange, ObjectId,
    ScrollSpeedChange, Tick, slide_path,
};
use lumina_graphics::raster::Framebuffer;
use lumina_game_view::render_3d_scene;
use chunithm_charting::playback::CompiledChart;
use chunithm_gameplay::{GameEngine, InputState};
use lumina_play_settings::PlaySettings;
use chunithm_gameplay::ChartInformation;

struct CountingAlloc;

static ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);
static LIVE_BYTES: AtomicI64 = AtomicI64::new(0);
static PEAK_BYTES: AtomicI64 = AtomicI64::new(0);

#[inline]
fn record_alloc(size: usize) {
    ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
    ALLOC_BYTES.fetch_add(size as u64, Ordering::Relaxed);
    let live = LIVE_BYTES.fetch_add(size as i64, Ordering::Relaxed) + size as i64;
    let mut peak = PEAK_BYTES.load(Ordering::Relaxed);
    while live > peak {
        match PEAK_BYTES.compare_exchange_weak(peak, live, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break,
            Err(actual) => peak = actual,
        }
    }
}

#[inline]
fn record_dealloc(size: usize) {
    LIVE_BYTES.fetch_sub(size as i64, Ordering::Relaxed);
}

// SAFETY: Delegates directly to `System` and only updates lock-free atomic counters.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Caller upholds `GlobalAlloc::alloc` preconditions for `layout`.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            record_alloc(layout.size());
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Caller upholds `GlobalAlloc::alloc_zeroed` preconditions for `layout`.
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            record_alloc(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: Caller upholds `GlobalAlloc::dealloc` preconditions for `pointer` and `layout`.
        unsafe { System.dealloc(pointer, layout) };
        record_dealloc(layout.size());
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: Caller upholds `GlobalAlloc::realloc` preconditions for `pointer`, `layout`, and `new_size`.
        let new_pointer = unsafe { System.realloc(pointer, layout, new_size) };
        if !new_pointer.is_null() {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            ALLOC_BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
            let delta = new_size as i64 - layout.size() as i64;
            let live = LIVE_BYTES.fetch_add(delta, Ordering::Relaxed) + delta;
            let mut peak = PEAK_BYTES.load(Ordering::Relaxed);
            while live > peak {
                match PEAK_BYTES.compare_exchange_weak(
                    peak,
                    live,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(actual) => peak = actual,
                }
            }
        }
        new_pointer
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

struct ScopeStatistics {
    elapsed_ms: f64,
    allocs: u64,
    alloc_mb: f64,
    live_delta_mb: f64,
    peak_delta_mb: f64,
}

fn measure<T>(f: impl FnOnce() -> T) -> (T, ScopeStatistics) {
    let start_live = LIVE_BYTES.load(Ordering::SeqCst);
    PEAK_BYTES.store(start_live, Ordering::SeqCst);
    let start_allocs = ALLOC_COUNT.load(Ordering::SeqCst);
    let start_bytes = ALLOC_BYTES.load(Ordering::SeqCst);
    let t0 = Instant::now();
    let out = f();
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let end_allocs = ALLOC_COUNT.load(Ordering::SeqCst);
    let end_bytes = ALLOC_BYTES.load(Ordering::SeqCst);
    let end_live = LIVE_BYTES.load(Ordering::SeqCst);
    let peak = PEAK_BYTES.load(Ordering::SeqCst);
    let mb = 1024.0 * 1024.0;
    (
        out,
        ScopeStatistics {
            elapsed_ms,
            allocs: end_allocs.saturating_sub(start_allocs),
            alloc_mb: end_bytes.saturating_sub(start_bytes) as f64 / mb,
            live_delta_mb: (end_live - start_live) as f64 / mb,
            peak_delta_mb: (peak - start_live).max(0) as f64 / mb,
        },
    )
}

fn print_row(name: &str, s: &ScopeStatistics, note: &str) {
    println!(
        "{name:<36} | {:8.2} ms | {:9} allocs | {:7.2} MB alloc | {:+7.2} MB live | {:7.2} MB peak | {note}",
        s.elapsed_ms, s.allocs, s.alloc_mb, s.live_delta_mb, s.peak_delta_mb
    );
}

fn build_rich_chart(note_groups: i32, with_bpm: bool, with_scroll_modifiers: bool) -> Chart {
    let mut chart = Chart::new_default();
    if with_bpm {
        for b in 1..=20 {
            chart.events.bpm_changes.push(BpmChange {
                id: ObjectId::new(),
                tick: Tick(b * 3840),
                bpm: 120.0 + f64::from((b * 17) % 80),
            });
        }
    }
    if with_scroll_modifiers {
        chart.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: 0,
            tick: Tick(3840),
            speed: 1.5,
        });
        chart.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: 0,
            tick: Tick(7680),
            speed: 1.0,
        });
        chart.events.note_speeds.push(NoteSpeedChange {
            id: ObjectId::new(),
            tick: Tick(1920),
            duration: 0,
            speed: 1.25,
        });
    }
    for i in 0..note_groups {
        let tick = Tick(480 + i * 120);
        let lane = (i * 3) % 13;
        match i % 8 {
            0 => chart
                .notes
                .push(Note::new(NoteKind::Tap, LongAttribute::None, tick, lane, 4)),
            1 => {
                chart
                    .notes
                    .push(Note::new(NoteKind::ExTap, LongAttribute::None, tick, lane, 4));
                let mut air = Note::new(NoteKind::Air, LongAttribute::None, tick, lane, 4);
                air.direction = Direction::Center;
                chart.notes.push(air);
            }
            2 => {
                let mut f = Note::new(NoteKind::Flick, LongAttribute::None, tick, lane, 4);
                f.direction = Direction::UpRight;
                chart.notes.push(f);
            }
            3 => {
                let mut h = Note::new(NoteKind::Hold, LongAttribute::Begin, tick, lane, 4);
                h.children.push(Note::new(
                    NoteKind::Hold,
                    LongAttribute::End,
                    Tick(tick.0 + 480),
                    lane,
                    4,
                ));
                chart.notes.push(h);
            }
            4 => {
                let mut s = Note::new(NoteKind::Slide, LongAttribute::Begin, tick, lane, 4);
                s.children.push(Note::new(
                    NoteKind::Slide,
                    LongAttribute::CurveControl,
                    Tick(tick.0 + 160),
                    (lane + 4) % 13,
                    4,
                ));
                s.children.push(Note::new(
                    NoteKind::Slide,
                    LongAttribute::End,
                    Tick(tick.0 + 480),
                    (lane + 2) % 13,
                    4,
                ));
                chart.notes.push(s);
            }
            5 => {
                let mut note = Note::new(NoteKind::AirHold, LongAttribute::Begin, tick, lane, 4);
                note.children.push(Note::new(
                    NoteKind::AirHold,
                    LongAttribute::Step,
                    Tick(tick.0 + 240),
                    lane,
                    4,
                ));
                note.children.push(Note::new(
                    NoteKind::AirHold,
                    LongAttribute::End,
                    Tick(tick.0 + 480),
                    lane,
                    4,
                ));
                chart.notes.push(note);
            }
            6 => {
                let mut note = Note::new(NoteKind::AirCrush, LongAttribute::Begin, tick, lane, 4);
                note.height = 160;
                let mut end = Note::new(
                    NoteKind::AirCrush,
                    LongAttribute::End,
                    Tick(tick.0 + 360),
                    (lane + 3) % 13,
                    4,
                );
                end.height = 240;
                note.children.push(end);
                chart.notes.push(note);
            }
            _ => {
                chart.notes.push(Note::new(
                    NoteKind::Damage,
                    LongAttribute::None,
                    tick,
                    (lane + 5) % 13,
                    4,
                ));
            }
        }
    }
    chart
}

#[test]
#[ignore = "manual performance & memory benchmark suite"]
#[expect(
    clippy::too_many_lines,
    reason = "sequential workspace benchmark suite printing a single summary table"
)]
fn run_performance_audit() {
    println!("\n=== MARGRETE WORKSPACE CPU & MEMORY AUDIT ===");
    println!(
        "{:<36} | {:>11} | {:>16} | {:>16} | {:>15} | {:>15} | notes",
        "Benchmark", "Wall Time", "Allocations", "Total Alloc", "Live Delta", "Peak Delta"
    );
    println!("{}", "-".repeat(132));

    let chart_3000 = build_rich_chart(2600, true, false);
    let chart_3000_modified = build_rich_chart(2600, true, true);
    let chart_1500 = build_rich_chart(1200, true, false);

    // 1. Umiguri cold asset footprint (including Damage + AirCrush prewarm)
    let (compiled_3000, compile_statistics) =
        measure(|| CompiledChart::compile(&chart_3000, false, true));
    print_row(
        "playback::compile (3000 notes)",
        &compile_statistics,
        &format!("{} notes", compiled_3000.notes.len()),
    );

    let ((), assets_statistics) = measure(|| {
        let mut framebuffer = Framebuffer::new(720, 722);
        let mut engine = GameEngine::new(&compiled_3000);
        let settings = PlaySettings::default();
        let input = InputState::default();
        let metadata = ChartInformation::default();
        engine.seek(&compiled_3000, 1.0);
        render_3d_scene(&mut framebuffer, &compiled_3000, &metadata, &engine, &input, &settings);
        std::hint::black_box(framebuffer.mesh().vertices.len());
    });
    print_row(
        "playback::cold_assets+fb (720x722)",
        &assets_statistics,
        "static OnceLock assets",
    );

    // 2. Umiguri GameEngine::update (600 frames @ 120 Hz: autoplay & manual)
    let mut engine_auto = GameEngine::new(&compiled_3000);
    let settings = PlaySettings::default();
    let mut input = InputState::default();
    input.set_sensor(0, true);
    input.set_sensor(4, true);
    input.set_sensor(8, true);
    input.set_sensor(32, true);
    let (_, auto_statistics) = measure(|| {
        let mut t = 1.0;
        let delta_time = 1.0 / 120.0;
        let mut total_sounds = 0usize;
        for _ in 0..600 {
            t += delta_time;
            total_sounds += engine_auto
                .update(&compiled_3000, t, delta_time, &input, &settings, true)
                .len();
        }
        std::hint::black_box(total_sounds)
    });
    print_row(
        "playback::engine_auto (600f, 3k)",
        &auto_statistics,
        &format!("{:.3} ms/f", auto_statistics.elapsed_ms / 600.0),
    );

    let mut engine_manual = GameEngine::new(&compiled_3000);
    let (_, manual_statistics) = measure(|| {
        let mut t = 1.0;
        let delta_time = 1.0 / 120.0;
        let mut total_sounds = 0usize;
        for f in 0..600 {
            t += delta_time;
            input.set_sensor((f * 3) % 32, (f % 2) == 0);
            input.step_frame();
            total_sounds += engine_manual
                .update(&compiled_3000, t, delta_time, &input, &settings, false)
                .len();
        }
        std::hint::black_box(total_sounds)
    });
    print_row(
        "playback::engine_manual (600f, 3k)",
        &manual_statistics,
        &format!("{:.3} ms/f", manual_statistics.elapsed_ms / 600.0),
    );

    // 3. Umiguri render_3d_scene + finish_frame (120 frames, normal & scroll-mod)
    let mut framebuffer = Framebuffer::new(720, 722);
    let metadata = ChartInformation::default();
    let input_idle = InputState::default();
    engine_auto.seek(&compiled_3000, 2.0);
    render_3d_scene(
        &mut framebuffer,
        &compiled_3000,
        &metadata,
        &engine_auto,
        &input_idle,
        &settings,
    );

    let ((), render_3k_statistics) = measure(|| {
        let mut t = 2.0;
        let delta_time = 1.0 / 120.0;
        for _ in 0..120 {
            t += delta_time;
            let _ = engine_auto.update(&compiled_3000, t, delta_time, &input_idle, &settings, true);
            render_3d_scene(
                &mut framebuffer,
                &compiled_3000,
                &metadata,
                &engine_auto,
                &input_idle,
                &settings,
            );
            let mesh = framebuffer.finish_frame();
            std::hint::black_box(mesh);
        }
    });
    print_row(
        "playback::render+mesh (120f, 3k)",
        &render_3k_statistics,
        &format!("{:.2} ms/f", render_3k_statistics.elapsed_ms / 120.0),
    );

    let compiled_modified = CompiledChart::compile(&chart_3000_modified, false, true);
    let mut engine_modified = GameEngine::new(&compiled_modified);
    engine_modified.seek(&compiled_modified, 2.0);
    render_3d_scene(
        &mut framebuffer,
        &compiled_modified,
        &metadata,
        &engine_modified,
        &input_idle,
        &settings,
    );
    let ((), render_modified_statistics) = measure(|| {
        let mut t = 2.0;
        let delta_time = 1.0 / 120.0;
        for _ in 0..120 {
            t += delta_time;
            let _ = engine_modified.update(&compiled_modified, t, delta_time, &input_idle, &settings, true);
            render_3d_scene(
                &mut framebuffer,
                &compiled_modified,
                &metadata,
                &engine_modified,
                &input_idle,
                &settings,
            );
            let mesh = framebuffer.finish_frame();
            std::hint::black_box(mesh);
        }
    });
    print_row(
        "playback::render_scrollmod (120f)",
        &render_modified_statistics,
        &format!("{:.2} ms/f", render_modified_statistics.elapsed_ms / 120.0),
    );

    // 4. chunithm_charting::model::slide_path (200 curved slides)
    let curved_slides: Vec<&Note> = chart_3000
        .notes
        .iter()
        .filter(|n| n.kind == NoteKind::Slide)
        .take(200)
        .collect();
    let (_, slide_statistics) = measure(|| {
        let mut total_point_count = 0usize;
        for note in &curved_slides {
            total_point_count += slide_path(note, false).len();
        }
        std::hint::black_box(total_point_count)
    });
    print_row(
        "model::slide_path (200 curved)",
        &slide_statistics,
        &format!("{} slides", curved_slides.len()),
    );

    // 5. lumina_editing::Selection (select_all + contains + follow on 3000 notes)
    let (_, selection_statistics) = measure(|| {
        let mut selection = commands::select_all(&chart_3000, |_| true, true);
        let mut hits = 0usize;
        for i in 0..chart_3000.notes.len() {
            if selection.contains(&Object::Note(NotePath::root(i))) {
                hits += 1;
            }
        }
        selection.follow(&chart_3000, &chart_3000);
        std::hint::black_box((hits, selection.iter().count()))
    });
    print_row("edit::selection (all+has+follow)", &selection_statistics, "3000 notes");

    // 6. chunithm_charting::combo::combo_points (3000 notes)
    let (_, combo_statistics) =
        measure(|| std::hint::black_box(combo::combo_points(&chart_3000, combo::Rules::Current)));
    print_row(
        "edit::combo_points (3000 notes)",
        &combo_statistics,
        "with ExTaps+Holds+Slides",
    );

    // 7. lumina_editing::commands::move_selection (50x 1 note) + delete (500 notes)
    let mut edit_chart = chart_3000.clone();
    let one_selection: Selection = [Object::Note(NotePath::root(10))].into_iter().collect();
    let (_, move_statistics) = measure(|| {
        let mut current = one_selection;
        for step in 0..50 {
            let delta = if step % 2 == 0 { 1 } else { -1 };
            current = commands::move_selection(&mut edit_chart, &current, delta, 0).expect("valid move");
        }
        std::hint::black_box(current)
    });
    print_row(
        "edit::move_selection (50x 1 note)",
        &move_statistics,
        "in 3000-note chart",
    );

    let mut delete_chart = chart_3000.clone();
    let delete_selection: Selection = (0..500)
        .map(|i| Object::Note(NotePath::root(i * 4)))
        .collect();
    let (_, delete_statistics) = measure(|| {
        commands::delete(&mut delete_chart, &delete_selection);
        std::hint::black_box(delete_chart.notes.len())
    });
    print_row("edit::delete (500 of 3000 notes)", &delete_statistics, "");

    // 8. lumina_editing::History (200 edits on 3000-note chart)
    let mut history_chart = chart_3000.clone();
    let (_history, history_statistics) = measure(|| {
        let mut history = History::default();
        for i in 0..200 {
            let index = (i * 13) % history_chart.notes.len();
            history.record(&mut history_chart, |c| {
                c.notes[index].x = (c.notes[index].x + 1) % 12;
            });
        }
        history
    });
    print_row(
        "edit::history (200 edits, 3k)",
        &history_statistics,
        "live RAM retained",
    );

    // 9. lumina-audio::Waveform (5 min @ 48 kHz mono = 14.4M samples) + 2000 queries
    let sample_count = 48_000 * 300;
    let raw_mono: Vec<f32> = (0..sample_count)
        .map(|i| ((i as f32) * 0.013).sin() * 0.8)
        .collect();
    let (wave, wave_statistics) = measure(|| Waveform::from_mono(raw_mono, 48_000));
    print_row(
        "audio::waveform (5m @ 48kHz)",
        &wave_statistics,
        &format!("len={}", wave.len()),
    );

    let (_, wave_q_statistics) = measure(|| {
        let mut accumulated = 0.0_f64;
        for i in 0..2000 {
            let s = i * 6000;
            let b = wave.query_range(s, s + 12_000);
            accumulated += b.positive_sum - b.negative_sum;
        }
        std::hint::black_box(accumulated)
    });
    print_row(
        "audio::waveform_query (2000x)",
        &wave_q_statistics,
        "12k-sample ranges",
    );
    drop(wave);

    // 10. lumina-playback::Schedule + Session::advance (7500 ticks)
    let (schedule, schedule_statistics) =
        measure(|| Schedule::new(&chart_3000, Tick(0), combo::Rules::Current, None));
    print_row(
        "audio::schedule::new (3000 notes)",
        &schedule_statistics,
        &format!("{} cues", schedule.cues.len()),
    );

    let (_, session_statistics) = measure(|| {
        let mut session = Session::new(schedule, 1.0, false);
        let mut fired_taps = 0usize;
        for tick in 0..7500 {
            let step = session.advance(tick * 16, true, true);
            if step.tap {
                fired_taps += 1;
            }
        }
        std::hint::black_box(fired_taps)
    });
    print_row(
        "audio::session::advance (7500x)",
        &session_statistics,
        "120s @ 16ms",
    );

    // 11. umiguri_charting::ugc write + read (3000 notes with AIRs)
    let (ugc_text, ugc_write_statistics) = measure(|| ugc::write(&chart_3000, false));
    print_row(
        "format::ugc::write (3000 notes)",
        &ugc_write_statistics,
        &format!("{} KB", ugc_text.len() / 1024),
    );

    let (_, ugc_read_statistics) = measure(|| ugc::read(ugc_text.as_bytes()).expect("valid ugc"));
    print_row(
        "format::ugc::read (3000 notes)",
        &ugc_read_statistics,
        "includes AIR attach",
    );

    // 12. lumina-chart-image::render (1500 notes + music_info)
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let font_path = root.join("crates/lumina/assets/fonts/Inter-Regular.ttf");
    if font_path.exists() {
        let icons = NoteIcons::built_in().expect("icons");
        let font = std::fs::read(&font_path).expect("font");
        let (image, image_statistics) = measure(|| {
            render_chart_image(
                &chart_1500,
                ImageOptions {
                    music_info: true,
                    extended_field: false,
                },
                &icons,
                &font,
            )
            .expect("render")
        });
        print_row(
            "image::render (1500n + header)",
            &image_statistics,
            &format!("{}x{}", image.width(), image.height()),
        );
    }
}
