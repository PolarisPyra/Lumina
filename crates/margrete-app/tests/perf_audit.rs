//! Workspace-wide CPU and heap memory benchmark suite for Margrete.
//!
//! Run in release mode with:
//! `cargo test -p margrete-app --release --test perf_audit -- --ignored --nocapture --test-threads=1`

#![expect(clippy::cast_precision_loss, reason = "benchmark harness statistics and synthetic chart generation")]

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::Instant;

use margrete_audio::{Schedule, Session, Waveform};
use margrete_edit::{History, NotePath, Object, Selection, combo, ops};
use margrete_format::ugc;
use margrete_image::{NoteIcons, Options as ImageOptions, render as render_chart_image};
use margrete_model::{
    BpmChange, Chart, Direction, LongAttr, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange, Tick,
    slide_path,
};
use umiguri::raster::Framebuffer;
use umiguri::render::render_3d_scene;
use umiguri::{ChartMeta, CompiledChart, GameEngine, InputState, UmiguriSettings};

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
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            record_alloc(layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Caller upholds `GlobalAlloc::alloc_zeroed` preconditions for `layout`.
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            record_alloc(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Caller upholds `GlobalAlloc::dealloc` preconditions for `ptr` and `layout`.
        unsafe { System.dealloc(ptr, layout) };
        record_dealloc(layout.size());
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: Caller upholds `GlobalAlloc::realloc` preconditions for `ptr`, `layout`, and `new_size`.
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            ALLOC_BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
            let delta = new_size as i64 - layout.size() as i64;
            let live = LIVE_BYTES.fetch_add(delta, Ordering::Relaxed) + delta;
            let mut peak = PEAK_BYTES.load(Ordering::Relaxed);
            while live > peak {
                match PEAK_BYTES.compare_exchange_weak(peak, live, Ordering::Relaxed, Ordering::Relaxed) {
                    Ok(_) => break,
                    Err(actual) => peak = actual,
                }
            }
        }
        new_ptr
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

struct ScopeStats {
    elapsed_ms: f64,
    allocs: u64,
    alloc_mb: f64,
    live_delta_mb: f64,
    peak_delta_mb: f64,
}

fn measure<T>(f: impl FnOnce() -> T) -> (T, ScopeStats) {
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
        ScopeStats {
            elapsed_ms,
            allocs: end_allocs.saturating_sub(start_allocs),
            alloc_mb: end_bytes.saturating_sub(start_bytes) as f64 / mb,
            live_delta_mb: (end_live - start_live) as f64 / mb,
            peak_delta_mb: (peak - start_live).max(0) as f64 / mb,
        },
    )
}

fn print_row(name: &str, s: &ScopeStats, note: &str) {
    println!(
        "{name:<36} | {:8.2} ms | {:9} allocs | {:7.2} MB alloc | {:+7.2} MB live | {:7.2} MB peak | {note}",
        s.elapsed_ms, s.allocs, s.alloc_mb, s.live_delta_mb, s.peak_delta_mb
    );
}

fn build_rich_chart(note_groups: i32, with_bpm: bool, with_scroll_mods: bool) -> Chart {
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
    if with_scroll_mods {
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
            speed: 1.25,
        });
    }
    for i in 0..note_groups {
        let tick = Tick(480 + i * 120);
        let lane = (i * 3) % 13;
        match i % 8 {
            0 => chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, tick, lane, 4)),
            1 => {
                chart.notes.push(Note::new(NoteKind::ExTap, LongAttr::None, tick, lane, 4));
                let mut air = Note::new(NoteKind::Air, LongAttr::None, tick, lane, 4);
                air.direction = Direction::Center;
                chart.notes.push(air);
            }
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
                s.children.push(Note::new(
                    NoteKind::Slide,
                    LongAttr::CurveControl,
                    Tick(tick.0 + 160),
                    (lane + 4) % 13,
                    4,
                ));
                s.children.push(Note::new(NoteKind::Slide, LongAttr::End, Tick(tick.0 + 480), (lane + 2) % 13, 4));
                chart.notes.push(s);
            }
            5 => {
                let mut ah = Note::new(NoteKind::AirHold, LongAttr::Begin, tick, lane, 4);
                ah.children.push(Note::new(NoteKind::AirHold, LongAttr::Step, Tick(tick.0 + 240), lane, 4));
                ah.children.push(Note::new(NoteKind::AirHold, LongAttr::End, Tick(tick.0 + 480), lane, 4));
                chart.notes.push(ah);
            }
            6 => {
                let mut ac = Note::new(NoteKind::AirCrush, LongAttr::Begin, tick, lane, 4);
                ac.height = 160;
                let mut end = Note::new(NoteKind::AirCrush, LongAttr::End, Tick(tick.0 + 360), (lane + 3) % 13, 4);
                end.height = 240;
                ac.children.push(end);
                chart.notes.push(ac);
            }
            _ => {
                chart.notes.push(Note::new(NoteKind::Damage, LongAttr::None, tick, (lane + 5) % 13, 4));
            }
        }
    }
    chart
}

#[test]
#[ignore = "manual performance & memory benchmark suite"]
#[expect(clippy::too_many_lines, reason = "sequential workspace benchmark suite printing a single summary table")]
fn run_perf_audit() {
    println!("\n=== MARGRETE WORKSPACE CPU & MEMORY AUDIT ===");
    println!(
        "{:<36} | {:>11} | {:>16} | {:>16} | {:>15} | {:>15} | notes",
        "Benchmark", "Wall Time", "Allocations", "Total Alloc", "Live Delta", "Peak Delta"
    );
    println!("{}", "-".repeat(132));

    let chart_3000 = build_rich_chart(2600, true, false);
    let chart_3000_mod = build_rich_chart(2600, true, true);
    let chart_1500 = build_rich_chart(1200, true, false);

    // 1. Umiguri cold asset footprint (including Damage + AirCrush prewarm)
    let (compiled_3000, compile_stats) = measure(|| CompiledChart::compile(&chart_3000, false, true));
    print_row("umiguri::compile (3000 notes)", &compile_stats, &format!("{} notes", compiled_3000.notes.len()));

    let ((), assets_stats) = measure(|| {
        let mut fb = Framebuffer::new(720, 722);
        let mut engine = GameEngine::new(&compiled_3000);
        let settings = UmiguriSettings::default();
        let input = InputState::default();
        let meta = ChartMeta::default();
        engine.seek(&compiled_3000, 1.0);
        render_3d_scene(&mut fb, &compiled_3000, &meta, &engine, &input, &settings);
        std::hint::black_box(fb.mesh().vertices.len());
    });
    print_row("umiguri::cold_assets+fb (720x722)", &assets_stats, "static OnceLock assets");

    // 2. Umiguri GameEngine::update (600 frames @ 120 Hz: autoplay & manual)
    let mut engine_auto = GameEngine::new(&compiled_3000);
    let settings = UmiguriSettings::default();
    let mut input = InputState::default();
    input.set_sensor(0, true);
    input.set_sensor(4, true);
    input.set_sensor(8, true);
    input.set_sensor(32, true);
    let (_, auto_stats) = measure(|| {
        let mut t = 1.0;
        let dt = 1.0 / 120.0;
        let mut total_sounds = 0usize;
        for _ in 0..600 {
            t += dt;
            total_sounds += engine_auto.update(&compiled_3000, t, dt, &input, &settings, true).len();
        }
        std::hint::black_box(total_sounds)
    });
    print_row("umiguri::engine_auto (600f, 3k)", &auto_stats, &format!("{:.3} ms/f", auto_stats.elapsed_ms / 600.0));

    let mut engine_man = GameEngine::new(&compiled_3000);
    let (_, man_stats) = measure(|| {
        let mut t = 1.0;
        let dt = 1.0 / 120.0;
        let mut total_sounds = 0usize;
        for f in 0..600 {
            t += dt;
            input.set_sensor((f * 3) % 32, (f % 2) == 0);
            input.step_frame();
            total_sounds += engine_man.update(&compiled_3000, t, dt, &input, &settings, false).len();
        }
        std::hint::black_box(total_sounds)
    });
    print_row("umiguri::engine_manual (600f, 3k)", &man_stats, &format!("{:.3} ms/f", man_stats.elapsed_ms / 600.0));

    // 3. Umiguri render_3d_scene + finish_frame (120 frames, normal & scroll-mod)
    let mut fb = Framebuffer::new(720, 722);
    let meta = ChartMeta::default();
    let input_idle = InputState::default();
    engine_auto.seek(&compiled_3000, 2.0);
    render_3d_scene(&mut fb, &compiled_3000, &meta, &engine_auto, &input_idle, &settings);

    let ((), render_3k_stats) = measure(|| {
        let mut t = 2.0;
        let dt = 1.0 / 120.0;
        for _ in 0..120 {
            t += dt;
            let _ = engine_auto.update(&compiled_3000, t, dt, &input_idle, &settings, true);
            render_3d_scene(&mut fb, &compiled_3000, &meta, &engine_auto, &input_idle, &settings);
            let mesh = fb.finish_frame();
            std::hint::black_box(mesh);
        }
    });
    print_row(
        "umiguri::render+mesh (120f, 3k)",
        &render_3k_stats,
        &format!("{:.2} ms/f", render_3k_stats.elapsed_ms / 120.0),
    );

    let compiled_mod = CompiledChart::compile(&chart_3000_mod, false, true);
    let mut engine_mod = GameEngine::new(&compiled_mod);
    engine_mod.seek(&compiled_mod, 2.0);
    render_3d_scene(&mut fb, &compiled_mod, &meta, &engine_mod, &input_idle, &settings);
    let ((), render_mod_stats) = measure(|| {
        let mut t = 2.0;
        let dt = 1.0 / 120.0;
        for _ in 0..120 {
            t += dt;
            let _ = engine_mod.update(&compiled_mod, t, dt, &input_idle, &settings, true);
            render_3d_scene(&mut fb, &compiled_mod, &meta, &engine_mod, &input_idle, &settings);
            let mesh = fb.finish_frame();
            std::hint::black_box(mesh);
        }
    });
    print_row(
        "umiguri::render_scrollmod (120f)",
        &render_mod_stats,
        &format!("{:.2} ms/f", render_mod_stats.elapsed_ms / 120.0),
    );

    // 4. margrete-model::slide_path (200 curved slides)
    let curved_slides: Vec<&Note> =
        chart_3000.notes.iter().filter(|n| n.kind == NoteKind::Slide).take(200).collect();
    let (_, slide_stats) = measure(|| {
        let mut total_pts = 0usize;
        for note in &curved_slides {
            total_pts += slide_path(note, false).len();
        }
        std::hint::black_box(total_pts)
    });
    print_row("model::slide_path (200 curved)", &slide_stats, &format!("{} slides", curved_slides.len()));

    // 5. margrete-edit::Selection (select_all + contains + follow on 3000 notes)
    let (_, sel_stats) = measure(|| {
        let mut sel = ops::select_all(&chart_3000, |_| true, true);
        let mut hits = 0usize;
        for i in 0..chart_3000.notes.len() {
            if sel.contains(&Object::Note(NotePath::root(i))) {
                hits += 1;
            }
        }
        sel.follow(&chart_3000, &chart_3000);
        std::hint::black_box((hits, sel.iter().count()))
    });
    print_row("edit::selection (all+has+follow)", &sel_stats, "3000 notes");

    // 6. margrete-edit::combo::combo_points (3000 notes)
    let (_, combo_stats) = measure(|| std::hint::black_box(combo::combo_points(&chart_3000, combo::Rules::Current)));
    print_row("edit::combo_points (3000 notes)", &combo_stats, "with ExTaps+Holds+Slides");

    // 7. margrete-edit::ops::move_selection (50x 1 note) + delete (500 notes)
    let mut edit_chart = chart_3000.clone();
    let one_sel: Selection = [Object::Note(NotePath::root(10))].into_iter().collect();
    let (_, move_stats) = measure(|| {
        let mut cur = one_sel;
        for step in 0..50 {
            let delta = if step % 2 == 0 { 1 } else { -1 };
            cur = ops::move_selection(&mut edit_chart, &cur, delta, 0).expect("valid move");
        }
        std::hint::black_box(cur)
    });
    print_row("edit::move_selection (50x 1 note)", &move_stats, "in 3000-note chart");

    let mut del_chart = chart_3000.clone();
    let del_sel: Selection = (0..500).map(|i| Object::Note(NotePath::root(i * 4))).collect();
    let (_, del_stats) = measure(|| {
        ops::delete(&mut del_chart, &del_sel);
        std::hint::black_box(del_chart.notes.len())
    });
    print_row("edit::delete (500 of 3000 notes)", &del_stats, "");

    // 8. margrete-edit::History (200 edits on 3000-note chart)
    let mut hist_chart = chart_3000.clone();
    let (_hist, hist_stats) = measure(|| {
        let mut history = History::default();
        for i in 0..200 {
            let idx = (i * 13) % hist_chart.notes.len();
            history.record(&mut hist_chart, |c| {
                c.notes[idx].x = (c.notes[idx].x + 1) % 12;
            });
        }
        history
    });
    print_row("edit::history (200 edits, 3k)", &hist_stats, "live RAM retained");

    // 9. margrete-audio::Waveform (5 min @ 48 kHz mono = 14.4M samples) + 2000 queries
    let sample_count = 48_000 * 300;
    let raw_mono: Vec<f32> = (0..sample_count).map(|i| ((i as f32) * 0.013).sin() * 0.8).collect();
    let (wave, wave_stats) = measure(|| Waveform::from_mono(raw_mono, 48_000));
    print_row("audio::waveform (5m @ 48kHz)", &wave_stats, &format!("len={}", wave.len()));

    let (_, wave_q_stats) = measure(|| {
        let mut acc = 0.0_f64;
        for i in 0..2000 {
            let s = i * 6000;
            let b = wave.query_range(s, s + 12_000);
            acc += b.pos_sum - b.neg_sum;
        }
        std::hint::black_box(acc)
    });
    print_row("audio::waveform_query (2000x)", &wave_q_stats, "12k-sample ranges");
    drop(wave);

    // 10. margrete-audio::Schedule + Session::advance (7500 ticks)
    let (sched, sched_stats) = measure(|| Schedule::new(&chart_3000, Tick(0), combo::Rules::Current, None));
    print_row("audio::schedule::new (3000 notes)", &sched_stats, &format!("{} cues", sched.cues.len()));

    let (_, sess_stats) = measure(|| {
        let mut session = Session::new(sched, 1.0, false);
        let mut fired_taps = 0usize;
        for tick in 0..7500 {
            let step = session.advance(tick * 16, true, true);
            if step.tap {
                fired_taps += 1;
            }
        }
        std::hint::black_box(fired_taps)
    });
    print_row("audio::session::advance (7500x)", &sess_stats, "120s @ 16ms");

    // 11. margrete-format::ugc write + read (3000 notes with AIRs)
    let (ugc_text, ugc_write_stats) = measure(|| ugc::write(&chart_3000, false));
    print_row("format::ugc::write (3000 notes)", &ugc_write_stats, &format!("{} KB", ugc_text.len() / 1024));

    let (_, ugc_read_stats) = measure(|| ugc::read(ugc_text.as_bytes()).expect("valid ugc"));
    print_row("format::ugc::read (3000 notes)", &ugc_read_stats, "includes AIR attach");

    // 12. margrete-image::render (1500 notes + music_info)
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let icons_dir = root.join("research/margrete");
    let font_path = root.join("crates/margrete-app/assets/fonts/Inter-Regular.ttf");
    if icons_dir.join("data/note_icons.png").exists() && font_path.exists() {
        let icons = NoteIcons::load(&icons_dir).expect("icons");
        let font = std::fs::read(&font_path).expect("font");
        let (img, img_stats) = measure(|| {
            render_chart_image(&chart_1500, ImageOptions { music_info: true, extended_field: false }, &icons, &font)
                .expect("render")
        });
        print_row(
            "image::render (1500n + header)",
            &img_stats,
            &format!("{}x{}", img.width(), img.height()),
        );
    }
}
