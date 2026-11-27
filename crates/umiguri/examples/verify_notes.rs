//! Headless visual verification harness and 120 FPS benchmark for `umiguri`.
//!
//! Usage:
//!   cargo run --release -p umiguri --example verify_notes -- [output_dir]
//!
//! Records deterministic 1280x720 meshes (vertex/draw stats per scene) across all note types and lifecycle stages,
//! then runs a 120-frame dense multi-Air stress benchmark at 1280x720.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use margrete_model::{
    CRUSH_COLOUR_NONE, Chart, Difficulty, Direction, ExAttr, LongAttr, Note, NoteKind, Tick,
};
use umiguri::raster::Framebuffer;
use umiguri::render::{ChartMeta, render_3d_scene};
use umiguri::{
    CompiledChart, FieldBgTheme, FieldLineColor, FieldLines, GameEngine, InputState, Texture,
    UmiguriSettings,
};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const DEFAULT_OUT_DIR: &str =
    "/home/polaris/.gemini/antigravity-cli/brain/0bfbabe8-128a-4fbd-867d-6a225002228d/baseline";

fn mk_note(kind: NoteKind, attr: LongAttr, tick: i32, x: i32, width: i32) -> Note {
    Note::new(kind, attr, Tick(tick), x, width)
}

fn push_section_a_ground_and_arrows(chart: &mut Chart) {
    // Tap + Air Up (Center)
    let mut tap_center = mk_note(NoteKind::Tap, LongAttr::None, 1200, 1, 3);
    let mut arrow_up = mk_note(NoteKind::Air, LongAttr::None, 1200, 1, 3);
    arrow_up.direction = Direction::Center;
    tap_center.children.push(arrow_up);
    chart.notes.push(tap_center);

    // ExTap (ExJudge) + Air UpRight
    let mut extap = mk_note(NoteKind::ExTap, LongAttr::None, 1320, 5, 3);
    extap.ex_attr = ExAttr::ExJudge;
    let mut arrow_up_right = mk_note(NoteKind::Air, LongAttr::None, 1320, 5, 3);
    arrow_up_right.direction = Direction::UpRight;
    extap.children.push(arrow_up_right);
    chart.notes.push(extap);

    // Flick (Right) + Air UpLeft (Inverted)
    let mut flick_right = mk_note(NoteKind::Flick, LongAttr::None, 1440, 9, 3);
    flick_right.direction = Direction::Right;
    let mut arrow_up_left_inv = mk_note(NoteKind::Air, LongAttr::None, 1440, 9, 3);
    arrow_up_left_inv.direction = Direction::UpLeft;
    arrow_up_left_inv.ex_attr = ExAttr::Invert;
    flick_right.children.push(arrow_up_left_inv);
    chart.notes.push(flick_right);

    // Flick (Left) + Air Down
    let mut flick_left = mk_note(NoteKind::Flick, LongAttr::None, 1560, 13, 3);
    flick_left.direction = Direction::Left;
    let mut arrow_down = mk_note(NoteKind::Air, LongAttr::None, 1560, 13, 3);
    arrow_down.direction = Direction::Down;
    flick_left.children.push(arrow_down);
    chart.notes.push(flick_left);

    // Damage notes
    chart.notes.push(mk_note(NoteKind::Damage, LongAttr::None, 1680, 0, 3));
    chart.notes.push(mk_note(NoteKind::Damage, LongAttr::None, 1800, 12, 4));

    // Tap + Air DownLeft & Tap + Air DownRight
    let mut tap_left = mk_note(NoteKind::Tap, LongAttr::None, 1740, 4, 3);
    let mut arrow_down_left = mk_note(NoteKind::Air, LongAttr::None, 1740, 4, 3);
    arrow_down_left.direction = Direction::DownLeft;
    tap_left.children.push(arrow_down_left);
    chart.notes.push(tap_left);

    let mut tap_right = mk_note(NoteKind::Tap, LongAttr::None, 1860, 8, 3);
    let mut arrow_down_right = mk_note(NoteKind::Air, LongAttr::None, 1860, 8, 3);
    arrow_down_right.direction = Direction::DownRight;
    tap_right.children.push(arrow_down_right);
    chart.notes.push(tap_right);

    // Early Hold + curved Slide approaching
    let mut hold_early = mk_note(NoteKind::Hold, LongAttr::Begin, 1440, 0, 3);
    hold_early.ex_attr = ExAttr::ExJudge;
    hold_early.children.push(mk_note(NoteKind::Hold, LongAttr::End, 2160, 0, 3));
    chart.notes.push(hold_early);

    let mut slide_early = mk_note(NoteKind::Slide, LongAttr::Begin, 1560, 4, 4);
    slide_early.children.push(mk_note(NoteKind::Slide, LongAttr::CurveControl, 1800, 10, 4));
    slide_early.children.push(mk_note(NoteKind::Slide, LongAttr::Step, 2040, 8, 4));
    slide_early.children.push(mk_note(NoteKind::Slide, LongAttr::CurveControl, 2220, 2, 3));
    slide_early.children.push(mk_note(NoteKind::Slide, LongAttr::End, 2400, 5, 4));
    chart.notes.push(slide_early);
}

fn push_section_b_active_sustain(chart: &mut Chart) {
    // Ground Hold on center-left
    let mut hold_mid = mk_note(NoteKind::Hold, LongAttr::Begin, 2400, 4, 3);
    hold_mid.children.push(mk_note(NoteKind::Hold, LongAttr::End, 4560, 4, 3));
    chart.notes.push(hold_mid);

    // Ground Curved Slide on center-right
    let mut slide_mid = mk_note(NoteKind::Slide, LongAttr::Begin, 2520, 9, 3);
    slide_mid.children.push(mk_note(NoteKind::Slide, LongAttr::CurveControl, 3000, 13, 3));
    slide_mid.children.push(mk_note(NoteKind::Slide, LongAttr::Step, 3480, 9, 4));
    slide_mid.children.push(mk_note(NoteKind::Slide, LongAttr::CurveControl, 4080, 6, 3));
    slide_mid.children.push(mk_note(NoteKind::Slide, LongAttr::End, 4680, 10, 3));
    chart.notes.push(slide_mid);

    // Left Air Hold (normal green) with 2 intermediate Air Actions + End Action
    let mut left_tap = mk_note(NoteKind::Tap, LongAttr::None, 2400, 1, 3);
    let mut left_air = mk_note(NoteKind::Air, LongAttr::None, 2400, 1, 3);
    left_air.direction = Direction::Center;
    let mut left_hold = mk_note(NoteKind::AirHold, LongAttr::Begin, 2400, 1, 3);
    left_hold.height = 80;
    let mut left_step_first = mk_note(NoteKind::AirHold, LongAttr::Step, 3120, 1, 3);
    left_step_first.height = 80;
    let mut left_step_second = mk_note(NoteKind::AirHold, LongAttr::Step, 3840, 1, 3);
    left_step_second.height = 80;
    let mut left_tail = mk_note(NoteKind::AirHold, LongAttr::End, 4560, 1, 3);
    left_tail.height = 80;
    left_hold.children.push(left_step_first);
    left_hold.children.push(left_step_second);
    left_hold.children.push(left_tail);
    left_air.children.push(left_hold);
    left_tap.children.push(left_air);
    chart.notes.push(left_tap);

    // Right Air Hold (inverted) with Air Action + End
    let mut right_tap = mk_note(NoteKind::ExTap, LongAttr::None, 2400, 12, 3);
    let mut right_air = mk_note(NoteKind::Air, LongAttr::None, 2400, 12, 3);
    right_air.direction = Direction::Center;
    right_air.ex_attr = ExAttr::Invert;
    let mut right_hold = mk_note(NoteKind::AirHold, LongAttr::Begin, 2400, 12, 3);
    right_hold.height = 80;
    right_hold.ex_attr = ExAttr::Invert;
    let mut right_step = mk_note(NoteKind::AirHold, LongAttr::Step, 3360, 12, 3);
    right_step.height = 80;
    let mut right_tail = mk_note(NoteKind::AirHold, LongAttr::End, 4560, 12, 3);
    right_tail.height = 80;
    right_hold.children.push(right_step);
    right_hold.children.push(right_tail);
    right_air.children.push(right_hold);
    right_tap.children.push(right_air);
    chart.notes.push(right_tap);
}

fn push_section_c_transitions_and_crush(chart: &mut Chart) {
    // Multi-control Bezier Air Slide with height transitions + Air String boxes
    let mut anchor_tap = mk_note(NoteKind::Tap, LongAttr::None, 5280, 2, 4);
    let mut anchor_air = mk_note(NoteKind::Air, LongAttr::None, 5280, 2, 4);
    anchor_air.direction = Direction::UpRight;
    let mut slide_begin = mk_note(NoteKind::AirSlide, LongAttr::Begin, 5280, 2, 4);
    slide_begin.height = 60;
    let mut ctrl_first = mk_note(NoteKind::AirSlide, LongAttr::CurveControl, 5640, 11, 4);
    ctrl_first.height = 160;
    let mut ctrl_second = mk_note(NoteKind::AirSlide, LongAttr::CurveControl, 6000, 12, 3);
    ctrl_second.height = 140;
    let mut slide_step = mk_note(NoteKind::AirSlide, LongAttr::Step, 6360, 9, 4);
    slide_step.height = 110;
    let mut ctrl_third = mk_note(NoteKind::AirSlide, LongAttr::CurveControl, 6840, 1, 4);
    ctrl_third.height = 180;
    let mut slide_tail = mk_note(NoteKind::AirSlide, LongAttr::End, 7440, 4, 4);
    slide_tail.height = 80;
    slide_begin.children.push(ctrl_first);
    slide_begin.children.push(ctrl_second);
    slide_begin.children.push(slide_step);
    slide_begin.children.push(ctrl_third);
    slide_begin.children.push(slide_tail);
    anchor_air.children.push(slide_begin);
    anchor_tap.children.push(anchor_air);
    chart.notes.push(anchor_tap);

    // Air Trace at height=0 (trace-only, crush_interval = 0)
    let mut trace_zero = mk_note(NoteKind::AirCrush, LongAttr::Begin, 5400, 11, 4);
    trace_zero.height = 0;
    trace_zero.variation = 1;
    trace_zero.crush_interval = 0;
    let mut trace_zero_mid = mk_note(NoteKind::AirCrush, LongAttr::Control, 6120, 7, 4);
    trace_zero_mid.height = 0;
    let mut trace_zero_end = mk_note(NoteKind::AirCrush, LongAttr::End, 6960, 12, 4);
    trace_zero_end.height = 0;
    trace_zero.children.push(trace_zero_mid);
    trace_zero.children.push(trace_zero_end);
    chart.notes.push(trace_zero);

    // Elevated Air Crush (height 100 -> 180 -> 120, judged interval = 240 ticks)
    let mut crush_elev = mk_note(NoteKind::AirCrush, LongAttr::Begin, 5520, 1, 4);
    crush_elev.height = 100;
    crush_elev.variation = 2;
    crush_elev.crush_interval = 240;
    let mut crush_elev_mid = mk_note(NoteKind::AirCrush, LongAttr::Control, 6240, 6, 4);
    crush_elev_mid.height = 180;
    let mut crush_elev_end = mk_note(NoteKind::AirCrush, LongAttr::End, 7200, 11, 4);
    crush_elev_end.height = 120;
    crush_elev.children.push(crush_elev_mid);
    crush_elev.children.push(crush_elev_end);
    chart.notes.push(crush_elev);

    // Elevated Air Crush with CRUSH_COLOUR_NONE
    let mut crush_blank = mk_note(NoteKind::AirCrush, LongAttr::Begin, 6000, 12, 3);
    crush_blank.height = 90;
    crush_blank.variation = CRUSH_COLOUR_NONE;
    crush_blank.crush_interval = 0;
    let mut crush_blank_end = mk_note(NoteKind::AirCrush, LongAttr::End, 6720, 12, 3);
    crush_blank_end.height = 140;
    crush_blank.children.push(crush_blank_end);
    chart.notes.push(crush_blank);
}

fn push_section_d_staggered_air_holds(chart: &mut Chart) {
    // 3 staggered Tap + AirUp + AirHold columns (matching reference editor screenshot)
    for &(lane, end_tick, end_no_action) in &[(1, 9120, false), (6, 9840, false), (11, 10560, true)] {
        let mut tap = mk_note(NoteKind::Tap, LongAttr::None, 8400, lane, 4);
        let mut air = mk_note(NoteKind::Air, LongAttr::None, 8400, lane, 4);
        air.direction = Direction::Center;
        let mut hold = mk_note(NoteKind::AirHold, LongAttr::Begin, 8400, lane, 4);
        hold.height = 80;
        let end_attr = if end_no_action { LongAttr::EndNoAction } else { LongAttr::End };
        let mut hold_tail = mk_note(NoteKind::AirHold, end_attr, end_tick, lane, 4);
        hold_tail.height = 80;
        hold.children.push(hold_tail);
        air.children.push(hold);
        tap.children.push(air);
        chart.notes.push(tap);
    }
}

/// Builds a comprehensive deterministic test chart at 120 BPM (480 ticks = 0.5s, 1920 ticks = 2.0s).
fn build_showcase_chart() -> Chart {
    let mut chart = Chart::default();
    chart.meta.difficulty = Difficulty::Master;
    chart.meta.title = String::from("UMIGURI Visual Verification");
    chart.meta.artist = String::from("verify_notes");

    push_section_a_ground_and_arrows(&mut chart);
    push_section_b_active_sustain(&mut chart);
    push_section_c_transitions_and_crush(&mut chart);
    push_section_d_staggered_air_holds(&mut chart);

    chart
}

/// Builds a dedicated close-up chart for all 6 Air Arrow directions (normal & inverted),
/// ExTAP idle/hit animations across subtypes, and background animation motion.
fn build_air_extap_vfx_chart() -> Chart {
    let mut chart = Chart::default();
    chart.meta.difficulty = Difficulty::Master;
    chart.meta.title = String::from("Air Arrows + ExTAP + VFX");
    chart.meta.artist = String::from("verify_notes");

    // Row 1 (tick 1080 = 1.125s): Air UpLeft, Up (Center), UpRight
    for &(lane, width, dir) in &[
        (1, 3, Direction::UpLeft),
        (6, 4, Direction::Center),
        (12, 3, Direction::UpRight),
    ] {
        let mut tap = mk_note(NoteKind::Tap, LongAttr::None, 1080, lane, width);
        let mut air = mk_note(NoteKind::Air, LongAttr::None, 1080, lane, width);
        air.direction = dir;
        tap.children.push(air);
        chart.notes.push(tap);
    }

    // Row 2 (tick 1260 = 1.3125s): Air DownLeft, Down, DownRight
    for &(lane, width, dir) in &[
        (1, 3, Direction::DownLeft),
        (6, 4, Direction::Down),
        (12, 3, Direction::DownRight),
    ] {
        let mut tap = mk_note(NoteKind::Tap, LongAttr::None, 1260, lane, width);
        let mut air = mk_note(NoteKind::Air, LongAttr::None, 1260, lane, width);
        air.direction = dir;
        tap.children.push(air);
        chart.notes.push(tap);
    }

    // Row 3 (tick 1440 = 1.50s): Inverted Air Up (Center) & Inverted Air Down
    for &(lane, dir) in &[(2, Direction::Center), (10, Direction::Down)] {
        let mut tap = mk_note(NoteKind::Tap, LongAttr::None, 1440, lane, 4);
        let mut air = mk_note(NoteKind::Air, LongAttr::None, 1440, lane, 4);
        air.direction = dir;
        air.ex_attr = ExAttr::Invert;
        tap.children.push(air);
        chart.notes.push(tap);
    }

    // ExTAP idle showcase + mid-hit VFX batch 1 (tick 2400 = 2.50s)
    for &(lane, width, dir) in &[
        (1, 3, Direction::Left),
        (6, 4, Direction::Center),
        (12, 3, Direction::Right),
    ] {
        let mut extap = mk_note(NoteKind::ExTap, LongAttr::None, 2400, lane, width);
        extap.direction = dir;
        extap.ex_attr = ExAttr::ExJudge;
        chart.notes.push(extap);
    }

    // ExTAP approaching in mid-field behind batch 1 (tick 2640 = 2.75s)
    for &(lane, width, dir) in &[
        (0, 2, Direction::Up),
        (5, 6, Direction::InOut),
        (13, 3, Direction::RotateRight),
    ] {
        let mut extap = mk_note(NoteKind::ExTap, LongAttr::None, 2640, lane, width);
        extap.direction = dir;
        extap.ex_attr = ExAttr::ExJudge;
        chart.notes.push(extap);
    }

    // ExTAP mid-hit VFX batch 2 (tick 2880 = 3.00s): RotateLeft + OutIn + Flick + Air Up
    let mut extap_rot = mk_note(NoteKind::ExTap, LongAttr::None, 2880, 1, 4);
    extap_rot.direction = Direction::RotateLeft;
    extap_rot.ex_attr = ExAttr::ExJudge;
    chart.notes.push(extap_rot);

    let mut extap_out = mk_note(NoteKind::ExTap, LongAttr::None, 2880, 6, 4);
    extap_out.direction = Direction::OutIn;
    extap_out.ex_attr = ExAttr::ExJudge;
    chart.notes.push(extap_out);

    let mut flick_air = mk_note(NoteKind::Flick, LongAttr::None, 2880, 11, 4);
    flick_air.direction = Direction::Right;
    let mut air_hit = mk_note(NoteKind::Air, LongAttr::None, 2880, 11, 4);
    air_hit.direction = Direction::UpRight;
    flick_air.children.push(air_hit);
    chart.notes.push(flick_air);

    chart
}

/// Builds a dense multi-Air stress chart for the 120 FPS benchmark.
fn build_stress_chart() -> Chart {
    let mut chart = Chart::default();
    chart.meta.difficulty = Difficulty::Master;
    chart.meta.title = String::from("120 FPS Dense Multi-Air Stress");

    for i in 0..4 {
        let base_lane = i * 4;
        let mut hold = mk_note(NoteKind::Hold, LongAttr::Begin, 480 + i * 60, base_lane, 3);
        hold.children.push(mk_note(NoteKind::Hold, LongAttr::End, 3840, base_lane, 3));
        chart.notes.push(hold);

        let mut slide = mk_note(NoteKind::Slide, LongAttr::Begin, 600 + i * 60, base_lane, 3);
        slide.children.push(mk_note(NoteKind::Slide, LongAttr::CurveControl, 1440, (base_lane + 6) % 13, 3));
        slide.children.push(mk_note(NoteKind::Slide, LongAttr::Step, 2280, (base_lane + 2) % 13, 3));
        slide.children.push(mk_note(NoteKind::Slide, LongAttr::CurveControl, 3000, (base_lane + 8) % 13, 3));
        slide.children.push(mk_note(NoteKind::Slide, LongAttr::End, 3960, base_lane, 3));
        chart.notes.push(slide);

        let mut tap = mk_note(NoteKind::Tap, LongAttr::None, 480 + i * 120, base_lane, 3);
        let mut air = mk_note(NoteKind::Air, LongAttr::None, 480 + i * 120, base_lane, 3);
        air.direction = if i % 2 == 0 { Direction::UpRight } else { Direction::UpLeft };
        let mut aslide = mk_note(NoteKind::AirSlide, LongAttr::Begin, 480 + i * 120, base_lane, 3);
        aslide.height = 60 + i * 25;
        let mut ctrl_one = mk_note(NoteKind::AirSlide, LongAttr::CurveControl, 1320, (base_lane + 7) % 13, 3);
        ctrl_one.height = 160;
        let mut step_mid = mk_note(NoteKind::AirSlide, LongAttr::Step, 2040, (base_lane + 3) % 13, 3);
        step_mid.height = 90 + i * 15;
        let mut ctrl_two = mk_note(NoteKind::AirSlide, LongAttr::CurveControl, 2880, (base_lane + 9) % 13, 3);
        ctrl_two.height = 170;
        let mut end = mk_note(NoteKind::AirSlide, LongAttr::End, 3840, base_lane, 3);
        end.height = 80;
        aslide.children.push(ctrl_one);
        aslide.children.push(step_mid);
        aslide.children.push(ctrl_two);
        aslide.children.push(end);
        air.children.push(aslide);
        tap.children.push(air);
        chart.notes.push(tap);
    }

    for j in 0..2 {
        let mut crush = mk_note(NoteKind::AirCrush, LongAttr::Begin, 600 + j * 120, j * 8, 4);
        crush.height = 80 + j * 50;
        crush.variation = u8::try_from(j + 1).unwrap_or(1);
        crush.crush_interval = 120;
        let mut mid = mk_note(NoteKind::AirCrush, LongAttr::Control, 2160, (j * 8 + 4) % 12, 4);
        mid.height = 160 - j * 40;
        let mut end = mk_note(NoteKind::AirCrush, LongAttr::End, 3720, j * 8, 4);
        end.height = 100;
        crush.children.push(mid);
        crush.children.push(end);
        chart.notes.push(crush);
    }

    for k in 0..32 {
        let tick = 600 + k * 90;
        let lane = (k * 3) % 13;
        let kind = match k % 4 {
            0 => NoteKind::Tap,
            1 => NoteKind::ExTap,
            2 => NoteKind::Flick,
            _ => NoteKind::Damage,
        };
        let mut note = mk_note(kind, LongAttr::None, tick, lane, 3);
        if kind == NoteKind::Flick {
            note.direction = Direction::UpRight;
        }
        if k % 3 == 0 && kind != NoteKind::Damage {
            let mut air = mk_note(NoteKind::Air, LongAttr::None, tick, lane, 3);
            air.direction = if k % 2 == 0 { Direction::Center } else { Direction::Down };
            note.children.push(air);
        }
        chart.notes.push(note);
    }

    chart
}

/// Writes the recorded mesh's vertex and draw counts next to `path` (the scene is drawn by the GPU,
/// so there are no CPU pixels to save).
fn save_fb_png(fb: &Framebuffer, path: &Path) {
    let mesh = fb.mesh();
    let textured = mesh.draws.iter().filter(|d| d.texture.is_some()).count();
    let stats = format!(
        "{}x{}: {} vertices, {} draws ({textured} textured)\n",
        fb.width,
        fb.height,
        mesh.vertices.len(),
        mesh.draws.len()
    );
    std::fs::write(path.with_extension("txt"), stats).expect("failed to write mesh stats");
}

fn step_engine_to(
    engine: &mut GameEngine,
    chart: &CompiledChart,
    target_time: f64,
    input: &InputState,
    settings: &UmiguriSettings,
) {
    const DT: f64 = 1.0 / 120.0;
    let mut t = engine.current_time;
    while t + DT < target_time {
        t += DT;
        let _ = engine.update(chart, t, DT, input, settings, true);
    }
    let rem = (target_time - t).max(0.0);
    let _ = engine.update(chart, target_time, rem, input, settings, true);
}

fn run_benchmark(
    label: &str,
    width: u32,
    height: u32,
    chart: &CompiledChart,
    meta: &ChartMeta,
    settings: &UmiguriSettings,
) {
    const FRAMES: usize = 120;
    const FRAMES_F64: f64 = 120.0;
    const DT: f64 = 1.0 / 120.0;

    let mut engine = GameEngine::new(chart);
    let input = InputState::default();
    step_engine_to(&mut engine, chart, 1.60, &input, settings);

    let mut fb = Framebuffer::new(width, height);
    for _ in 0..5 {
        render_3d_scene(&mut fb, chart, meta, &engine, &input, settings);
    }

    let mut times_ms = Vec::with_capacity(FRAMES);
    let mut t = engine.current_time;

    for _ in 0..FRAMES {
        t += DT;
        let _ = engine.update(chart, t, DT, &input, settings, true);
        let t0 = Instant::now();
        render_3d_scene(&mut fb, chart, meta, &engine, &input, settings);
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        times_ms.push(elapsed_ms);
    }

    times_ms.sort_by(f64::total_cmp);
    let sum: f64 = times_ms.iter().sum();
    let mean = sum / FRAMES_F64;
    let p50 = times_ms[FRAMES / 2];
    let p95 = times_ms[(FRAMES * 95) / 100];
    let p99 = times_ms[(FRAMES * 99) / 100];
    let max = *times_ms.last().unwrap_or(&0.0);
    let fps = 1000.0 / mean;
    let status = if mean <= 8.33 && p95 <= 8.33 { "PASS (<= 8.33ms)" } else { "OVER BUDGET (> 8.33ms)" };

    println!(
        "[BENCH {label} {width}x{height}] frames={FRAMES} mean={mean:.2}ms p50={p50:.2}ms p95={p95:.2}ms p99={p99:.2}ms max={max:.2}ms (~{fps:.1} FPS) -> {status}"
    );
}

fn capture_vfx_scenes(fb: &mut Framebuffer, input: &InputState, settings: &UmiguriSettings, out_dir: &Path) {
    let vfx_raw = build_air_extap_vfx_chart();
    let vfx_chart = CompiledChart::compile(&vfx_raw, false, true);
    let vfx_meta = ChartMeta {
        title: vfx_raw.meta.title.clone(),
        artist: vfx_raw.meta.artist.clone(),
        difficulty: vfx_raw.meta.difficulty,
        level: String::from("14"),
    };
    let mut vfx_engine = GameEngine::new(&vfx_chart);

    let vfx_captures: &[(&str, f64, &str)] = &[
        (
            "06_air_arrows_all6_t0.png",
            0.72,
            "All 6 Air Arrow directions + inverted at t=0.72s",
        ),
        (
            "07_air_arrows_all6_t1.png",
            0.92,
            "All 6 Air Arrow directions + inverted at t=0.92s",
        ),
        (
            "08_extap_idle_t0.png",
            2.05,
            "ExTAP idle approaching & background motion at t=2.05s",
        ),
        (
            "09_extap_idle_t1.png",
            2.30,
            "ExTAP idle approaching & background motion at t=2.30s",
        ),
        (
            "10_extap_hit_vfx_lr_center.png",
            2.58,
            "ExTAP mid-hit VFX (Left, Center, Right subtypes)",
        ),
        (
            "11_extap_hit_vfx_rot_flick_air.png",
            3.08,
            "ExTAP RotateLeft/OutIn + Flick + AirUpRight hit VFX",
        ),
    ];

    for &(filename, ts, desc) in vfx_captures {
        step_engine_to(&mut vfx_engine, &vfx_chart, ts, input, settings);
        render_3d_scene(fb, &vfx_chart, &vfx_meta, &vfx_engine, input, settings);
        let path = out_dir.join(filename);
        save_fb_png(fb, &path);
        println!("Screenshot: {} | {}", path.display(), desc);
    }
}

fn capture_playfield_scenes(input: &InputState, out_dir: &Path) {
    let mut chart = Chart::default();
    chart.meta.difficulty = Difficulty::Master;
    chart.meta.title = String::from("Playfield & Lane Lines");
    chart.meta.artist = String::from("verify_notes");
    // Place 3 taps in the distance like the user's screenshot so measure lines & dividers are unobstructed.
    for &lane in &[1, 6, 11] {
        chart.notes.push(mk_note(NoteKind::Tap, LongAttr::None, 1920, lane, 4));
    }
    let compiled = CompiledChart::compile(&chart, false, true);
    let meta = ChartMeta {
        title: chart.meta.title.clone(),
        artist: chart.meta.artist.clone(),
        difficulty: chart.meta.difficulty,
        level: String::from("14"),
    };

    let configs: &[(&str, u32, u32, FieldLines, &str)] = &[
        (
            "12_playfield_1280x720_div4.png",
            1280,
            720,
            FieldLines::Div4,
            "Unobstructed 1280x720 playfield (Div4) judge line to horizon",
        ),
        (
            "13_playfield_960x540_div4.png",
            960,
            540,
            FieldLines::Div4,
            "Unobstructed 960x540 playfield (Div4) stressing center line x=480",
        ),
        (
            "14_playfield_960x540_div16.png",
            960,
            540,
            FieldLines::Div16,
            "Unobstructed 960x540 playfield (Div16) thinnest divider lines",
        ),
    ];

    for &(filename, w, h, field_lines, desc) in configs {
        let settings = UmiguriSettings {
            auto_play: true,
            scroll_speed: 900,
            field_lines,
            ..UmiguriSettings::default()
        };
        let mut engine = GameEngine::new(&compiled);
        step_engine_to(&mut engine, &compiled, 1.50, input, &settings);
        let mut fb = Framebuffer::new(w, h);
        render_3d_scene(&mut fb, &compiled, &meta, &engine, input, &settings);
        let path = out_dir.join(filename);
        save_fb_png(&fb, &path);
        println!("Screenshot: {} | {}", path.display(), desc);
    }
}

fn make_test_jacket() -> Arc<Texture> {
    const SIZE: u16 = 128;
    let mut rgba = Vec::with_capacity(usize::from(SIZE) * usize::from(SIZE) * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let fx = f32::from(x) / f32::from(SIZE);
            let fy = f32::from(y) / f32::from(SIZE);
            let dx = fx - 0.5;
            let dy = fy - 0.5;
            let dist = dx.hypot(dy);
            let ring = (dist - 0.28).abs() < 0.045;
            let (r, g, b) = if ring {
                (255u8, 240u8, 120u8)
            } else {
                (
                    u8::try_from(40 + x * 210 / SIZE).unwrap_or(255),
                    u8::try_from(60 + (SIZE - y) * 170 / SIZE).unwrap_or(255),
                    u8::try_from(180 + y * 70 / SIZE).unwrap_or(255),
                )
            };
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    Arc::new(Texture::from_rgba(u32::from(SIZE), u32::from(SIZE), rgba))
}

fn capture_parity_scenes(showcase: &CompiledChart, input: &InputState, out_dir: &Path) {
    // 15: Mid-song paused seek continuity + custom jacket + dynamic track #3 + Blue field theme + Skyblue lines
    let seek_settings = UmiguriSettings {
        auto_play: true,
        scroll_speed: 600,
        field_lines: FieldLines::Div4,
        field_line_color: FieldLineColor::Skyblue,
        field_bg_theme: FieldBgTheme::Blue,
        ..UmiguriSettings::default()
    };
    let seek_meta = ChartMeta {
        title: String::from("Long Song Title For UMIGURI Marquee Verification — Full Parity Port"),
        artist: String::from("verify_notes"),
        difficulty: Difficulty::Master,
        level: String::from("15"),
    };
    let mut seek_engine = GameEngine::new(showcase);
    seek_engine.seek(showcase, 3.20);
    let mut seek_fb = Framebuffer::new(WIDTH, HEIGHT);
    seek_fb.set_jacket(Some(make_test_jacket()), 0x1234_5678);
    seek_fb.set_track_number(3);
    render_3d_scene(&mut seek_fb, showcase, &seek_meta, &seek_engine, input, &seek_settings);
    let seek_path = out_dir.join("15_hud_custom_jacket_seek_paused.png");
    save_fb_png(&seek_fb, &seek_path);
    println!(
        "Screenshot: {} | Custom jacket, Track 3, Blue/Skyblue field, mid-song paused seek",
        seek_path.display()
    );

    // 16: Upgraded Air Hit VFX showcase (AirUp aurora/orbs + AirAction feedback/end rays + AirCrush shards)
    let mut vfx_chart = Chart::default();
    vfx_chart.meta.difficulty = Difficulty::Master;
    vfx_chart.meta.title = String::from("Upgraded Air Hit VFX");

    // Left: AirHold ending with AirActionEnd at tick 960 (1.00s)
    let mut tap_l = mk_note(NoteKind::Tap, LongAttr::None, 480, 1, 4);
    let mut air_l = mk_note(NoteKind::Air, LongAttr::None, 480, 1, 4);
    air_l.direction = Direction::Center;
    let mut ah_l = mk_note(NoteKind::AirHold, LongAttr::Begin, 480, 1, 4);
    ah_l.height = 80;
    let mut ah_l_end = mk_note(NoteKind::AirHold, LongAttr::End, 960, 1, 4);
    ah_l_end.height = 80;
    ah_l.children.push(ah_l_end);
    air_l.children.push(ah_l);
    tap_l.children.push(air_l);
    vfx_chart.notes.push(tap_l);

    // Center: Tap + AirUp hit at tick 960 (1.00s)
    let mut tap_c = mk_note(NoteKind::Tap, LongAttr::None, 960, 6, 4);
    let mut air_c = mk_note(NoteKind::Air, LongAttr::None, 960, 6, 4);
    air_c.direction = Direction::Center;
    tap_c.children.push(air_c);
    vfx_chart.notes.push(tap_c);

    // Right: Elevated AirCrush hit at tick 960 (1.00s)
    let mut crush_r = mk_note(NoteKind::AirCrush, LongAttr::Begin, 960, 11, 4);
    crush_r.height = 100;
    crush_r.variation = 2;
    crush_r.crush_interval = 240;
    let mut crush_r_end = mk_note(NoteKind::AirCrush, LongAttr::End, 1440, 11, 4);
    crush_r_end.height = 120;
    crush_r.children.push(crush_r_end);
    vfx_chart.notes.push(crush_r);

    let compiled_vfx = CompiledChart::compile(&vfx_chart, false, true);
    let vfx_meta = ChartMeta {
        title: vfx_chart.meta.title.clone(),
        artist: String::from("verify_notes"),
        difficulty: Difficulty::Master,
        level: String::from("14+"),
    };
    let vfx_settings = UmiguriSettings { auto_play: true, scroll_speed: 600, ..UmiguriSettings::default() };
    let mut vfx_engine = GameEngine::new(&compiled_vfx);
    step_engine_to(&mut vfx_engine, &compiled_vfx, 1.07, input, &vfx_settings);
    let mut vfx_fb = Framebuffer::new(WIDTH, HEIGHT);
    render_3d_scene(&mut vfx_fb, &compiled_vfx, &vfx_meta, &vfx_engine, input, &vfx_settings);
    let vfx_path = out_dir.join("16_air_hit_vfx_upgraded.png");
    save_fb_png(&vfx_fb, &vfx_path);
    println!(
        "Screenshot: {} | Upgraded AirActionEnd rays, AirUp aurora/orbs, AirCrush shards",
        vfx_path.display()
    );
}

fn push_symmetric_air_shape(chart: &mut Chart, right_half: &[[f64; 2]], anchor_lane: f64, tick: i32, variation: u8) {
    const RADIUS: f64 = 4.0;
    const HEIGHT_PER_LANE: f64 = 20.0;
    const CENTER_HEIGHT: f64 = 100.0;

    #[expect(clippy::cast_possible_truncation, reason = "small lane/height/tick coordinates")]
    let make_half = |sign: i32| -> Note {
        let anchor_twice = (anchor_lane * 2.0).round() as i32;
        let to_node = |idx: usize, attr: LongAttr| -> Note {
            let [dx, y] = right_half[idx];
            let qdx = (dx * RADIUS * 2.0).round() as i32;
            let clamped = (anchor_twice + sign * qdx).clamp(1, 31);
            let (x, width) = if clamped.rem_euclid(2) == 0 {
                (clamped.div_euclid(2) - 1, 2)
            } else {
                (clamped.div_euclid(2), 1)
            };
            let height = (CENTER_HEIGHT + y * RADIUS * HEIGHT_PER_LANE).round() as i32;
            let mut n = mk_note(NoteKind::AirCrush, attr, tick + i32::try_from(idx).unwrap_or(0), x, width);
            n.height = height.clamp(0, 360);
            n.variation = variation;
            n.crush_interval = 0;
            n
        };

        let mut head = to_node(0, LongAttr::Begin);
        for i in 1..right_half.len() {
            let attr = if i + 1 == right_half.len() { LongAttr::End } else { LongAttr::Control };
            head.children.push(to_node(i, attr));
        }
        head
    };

    chart.notes.push(make_half(1));
    chart.notes.push(make_half(-1));
}

fn capture_air_shape_presets(input: &InputState, out_dir: &Path) {
    const RIGHT_HEART: [[f64; 2]; 10] = [
        [0.00, 0.42],
        [0.25, 0.74],
        [0.55, 0.90],
        [0.83, 0.80],
        [0.99, 0.52],
        [0.96, 0.18],
        [0.76, -0.18],
        [0.50, -0.50],
        [0.24, -0.76],
        [0.00, -1.00],
    ];
    let right_star: Vec<[f64; 2]> = (0..=5)
        .map(|i| {
            let r = if i % 2 == 0 { 1.0 } else { 0.4 };
            let angle = std::f64::consts::FRAC_PI_2 - std::f64::consts::PI * f64::from(i) / 5.0;
            let (sin, cos) = angle.sin_cos();
            [(r * cos).max(0.0), r * sin]
        })
        .collect();

    let shapes: &[(&str, &[[f64; 2]], u8, &str)] = &[
        (
            "17_air_shape_heart.png",
            &RIGHT_HEART,
            0,
            "Symmetric mitered Heart Air-Trace preset centered on field",
        ),
        (
            "18_air_shape_star.png",
            &right_star,
            5,
            "Symmetric mitered 5-point Star Air-Trace preset centered on field",
        ),
    ];

    let settings = UmiguriSettings {
        auto_play: true,
        scroll_speed: 1000,
        field_lines: FieldLines::Div4,
        ..UmiguriSettings::default()
    };

    for &(filename, pts, variation, desc) in shapes {
        let mut chart = Chart::default();
        chart.meta.difficulty = Difficulty::Master;
        chart.meta.title = String::from("Air-Trace Shape Preset");
        chart.meta.artist = String::from("verify_notes");
        push_symmetric_air_shape(&mut chart, pts, 8.0, 960, variation);

        let compiled = CompiledChart::compile(&chart, false, true);
        let meta = ChartMeta {
            title: chart.meta.title.clone(),
            artist: chart.meta.artist.clone(),
            difficulty: chart.meta.difficulty,
            level: String::from("14"),
        };
        let mut engine = GameEngine::new(&compiled);
        // Position shape cleanly mid-foreground below top HUD (~0.10s before tick 960 = 1.00s).
        step_engine_to(&mut engine, &compiled, 0.90, input, &settings);
        let mut fb = Framebuffer::new(WIDTH, HEIGHT);
        render_3d_scene(&mut fb, &compiled, &meta, &engine, input, &settings);
        let path = out_dir.join(filename);
        save_fb_png(&fb, &path);
        println!("Screenshot: {} | {}", path.display(), desc);
    }
}

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from(DEFAULT_OUT_DIR), PathBuf::from);
    std::fs::create_dir_all(&out_dir).expect("failed to create output directory");

    let showcase_raw = build_showcase_chart();
    let showcase = CompiledChart::compile(&showcase_raw, false, true);
    let meta = ChartMeta {
        title: showcase_raw.meta.title.clone(),
        artist: showcase_raw.meta.artist.clone(),
        difficulty: showcase_raw.meta.difficulty,
        level: String::from("14+"),
    };
    let settings = UmiguriSettings { auto_play: true, scroll_speed: 600, ..UmiguriSettings::default() };

    let mut engine = GameEngine::new(&showcase);
    let input = InputState::default();
    let mut fb = Framebuffer::new(WIDTH, HEIGHT);

    let captures: &[(&str, f64, &str)] = &[
        (
            "01_ground_and_air_approach.png",
            1.12,
            "Ground notes, curved Slide, Hold, and Air arrows approaching",
        ),
        (
            "02_active_sustain_combo.png",
            3.20,
            "Active dual Air Holds, Hold, curved Slide, Air grid",
        ),
        (
            "03_air_transitions_crush.png",
            6.15,
            "Curved Air Slide height transition, Air Trace, Air Crush",
        ),
        (
            "04_completion_and_end_fx.png",
            7.78,
            "Air Slide and Air Crush completion with end FX",
        ),
        (
            "05_staggered_air_holds.png",
            8.95,
            "Three staggered Tap+AirUp+AirHold columns active",
        ),
    ];

    for &(filename, ts, desc) in captures {
        step_engine_to(&mut engine, &showcase, ts, &input, &settings);
        render_3d_scene(&mut fb, &showcase, &meta, &engine, &input, &settings);
        let path = out_dir.join(filename);
        save_fb_png(&fb, &path);
        println!("Screenshot: {} | {}", path.display(), desc);
    }

    // Dedicated close-up captures for all 6 Air Arrow directions, ExTAP idle/hit VFX, and BG animation
    capture_vfx_scenes(&mut fb, &input, &settings, &out_dir);

    // Dedicated unobstructed playfield & lane-line captures at 1280x720 and 960x540
    capture_playfield_scenes(&input, &out_dir);

    // Dedicated parity captures: custom jacket + paused seek continuity + upgraded Air Hit VFX
    capture_parity_scenes(&showcase, &input, &out_dir);

    // Dedicated Air-Trace shape preset captures: symmetric mitered Heart & Star
    capture_air_shape_presets(&input, &out_dir);

    let stress_raw = build_stress_chart();
    let stress = CompiledChart::compile(&stress_raw, false, true);
    let stress_meta = ChartMeta {
        title: stress_raw.meta.title.clone(),
        artist: String::from("bench"),
        difficulty: Difficulty::Master,
        level: String::from("15"),
    };

    run_benchmark("stress", WIDTH, HEIGHT, &stress, &stress_meta, &settings);
    run_benchmark("stress", 960, 540, &stress, &stress_meta, &settings);
}
