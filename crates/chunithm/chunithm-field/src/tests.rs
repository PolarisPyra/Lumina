//! Air note and AIR line behaviour.

use chunithm_fumen::c2s;
use chunithm_fumen::model::{Chart, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, Tick};
use chunithm_fumen::playback::{CompiledChart, PlayNoteKind};
use chunithm_play::{PlaySession, HitEffectKind, HitFlash, Judgment, sustain_state};
use crate::air_notes::{chunithm_air_arrow_scale_y, paint_air_long_post};
use crate::assets::note_models::ChunithmNoteModels;
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::ground_notes::{compute_hold_body_span, paint_ground_long_body, paint_ground_notes};
use crate::hit_effects::air_line_visibility;
use crate::scene::collect_visible_note_indices;
use lumina_graphics::dds::Texture;
use lumina_graphics::raster::{Framebuffer, GpuTexture};
use std::sync::Arc;

#[test]
fn chunithm_air_slide_emits_stem_and_dims_when_missed() {
    let mut chart = Chart::new_default();
    let mut air_slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 4, 4);
    air_slide.height = 80;
    let mut air_end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(1440), 8, 4);
    air_end.height = 100;
    air_slide.children.push(air_end);
    chart.notes.push(air_slide);

    let compiled = CompiledChart::compile(&chart, false, true);
    let note = compiled
        .notes
        .iter()
        .find(|n| matches!(n.kind, PlayNoteKind::AirSlide { .. }))
        .expect("compiled AirSlide");
    let mut playfield = ChunithmPlayfieldTexture::default();
    let white = GpuTexture::from_texture(Arc::new(
        Texture::from_rgba_2d(1, 1, vec![255; 4]),
    ));
    playfield.airhold_line = Some(white);

    let render_stem = |long_state: u8| -> Vec<f32> {
        let mut framebuffer = Framebuffer::new(960, 540);
        framebuffer.set_chunithm_playfield_mode(true);
        paint_air_long_post(&mut framebuffer, &playfield, &compiled, note, long_state, 0.25, 1.0, 1.0);
        framebuffer.mesh().vertices.iter().map(|v| v.color[3]).collect()
    };

    let active_alphas = render_stem(1);
    assert_eq!(active_alphas.len(), 6, "CHUNITHM AirSlide must emit the 2-triangle vertical stem quad");
    assert!(active_alphas.iter().all(|&a| (a - 1.0).abs() < 1e-6));

    let missed_alphas = render_stem(sustain_state::MISSED);
    assert_eq!(missed_alphas.len(), 6);
    assert!(missed_alphas.iter().all(|&a| (a - 128.0 / 255.0).abs() < 1e-6));

    // `NotesManager` writes `sustain_state::RELEASED` (2) when an AirSlide is unheld/missed;
    // `AirSlideNote::update` (`0x00c641b6..0x00c64212`) maps state 4 (released/missed) to dimmed.
    let released_alphas = render_stem(sustain_state::RELEASED);
    assert_eq!(released_alphas.len(), 6);
    assert!(released_alphas.iter().all(|&a| (a - 128.0 / 255.0).abs() < 1e-6));

    // Floor-starting AirSlide (`h0 = 1.0`, `height = 16`, `y_top = 0.0`) must not emit a degenerate stem.
    let mut floor_chart = Chart::new_default();
    let mut floor_slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 4, 4);
    floor_slide.height = 16;
    let mut floor_end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(1440), 8, 4);
    floor_end.height = 80;
    floor_slide.children.push(floor_end);
    floor_chart.notes.push(floor_slide);
    let floor_compiled = CompiledChart::compile(&floor_chart, false, true);
    let floor_note = &floor_compiled.notes[0];
    let mut framebuffer = Framebuffer::new(960, 540);
    framebuffer.set_chunithm_playfield_mode(true);
    paint_air_long_post(&mut framebuffer, &playfield, &floor_compiled, floor_note, 0, 0.25, 1.0, 1.0);
    assert!(framebuffer.mesh().vertices.is_empty(), "h0 = 1.0 AirSlide must skip zero-height stem quad");
}

#[test]
fn chunithm_air_arrow_scale_y_matches_exe_without_clamping() {
    assert!((chunithm_air_arrow_scale_y(0) - 16.0).abs() < 1e-4);
    assert!((chunithm_air_arrow_scale_y(80) - 16.0).abs() < 1e-4);
    assert_eq!(chunithm_air_arrow_scale_y(16), 0.0);
    assert!((chunithm_air_arrow_scale_y(32) - 4.0).abs() < 1e-4);
    assert!((chunithm_air_arrow_scale_y(238) - 55.5).abs() < 1e-3);
    assert!((chunithm_air_arrow_scale_y(784) - 192.0).abs() < 1e-3);
}

#[test]
fn air_line_visibility_ignores_standalone_air_up_down() {
    let chart = Chart::new_default();
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let make_flash = |kind: HitEffectKind| HitFlash {
        lane_center: 8.0,
        width: 4.0,
        height: 80,
        color: 0xFF_00FF00,
        judgment: Judgment::JusticeCritical,
        is_air: true,
        kind,
        age: 0.02,
    };

    // Standalone AirUp, AirDown, and AirCrush must NOT activate the air judge line
    // (`KeyBeamManager::update` @ `0xb59dd3`).
    engine.flashes = vec![
        make_flash(HitEffectKind::AirUp),
        make_flash(HitEffectKind::AirDown),
        make_flash(HitEffectKind::AirCrush),
    ];
    assert_eq!(air_line_visibility(&engine), 0.0);

    // AirAction / AirActionEnd / AirHoldEnd flashes and active air_hold_active DO show it.
    for kind in [
        HitEffectKind::AirAction,
        HitEffectKind::AirActionEnd,
        HitEffectKind::AirHoldEnd,
    ] {
        engine.flashes = vec![make_flash(kind)];
        assert!(air_line_visibility(&engine) > 0.9, "expected visible air line for {kind:?}");
    }
    engine.flashes.clear();
    engine.air_hold_active = true;
    engine.air_line_alpha = 1.0;
    assert_eq!(air_line_visibility(&engine), 1.0);
}

#[test]
fn slide_body_uv_uses_raw_time_span_invariant_to_sfl() {
    // Two equal-duration slide control segments inside a single relay span:
    // under a 10x SFL on the second segment, `JointSlide::update` (`0x00c46f10`)
    // still assigns V = [0.0, 0.5] and [0.5, 1.0] from raw durations.
    let mut chart = Chart::new_default();
    let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(480), 4, 4);
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Control, Tick(960), 4, 4));
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(1440), 4, 4));
    chart.notes.push(slide);
    chart.events.scroll_speeds.push(ScrollSpeedChange {
        id: ObjectId::new(),
        tick: Tick(960),
        timeline: 0,
        speed: 10.0,
    });
    let compiled = CompiledChart::compile(&chart, false, true);
    let note = &compiled.notes[0];

    let mut playfield = ChunithmPlayfieldTexture::default();
    let white = GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(1, 1, vec![255; 4])));
    playfield.slide_joint = Some(white);

    let mut framebuffer = Framebuffer::new(960, 540);
    framebuffer.set_chunithm_playfield_mode(true);
    // High division large enough that both segments sit strictly inside (0, 1.0) without Z-clipping.
    paint_ground_long_body(&mut framebuffer, &playfield, &compiled, note, 0, 0.0, 20.0, 1.0, 0.0);

    let vs: Vec<f32> = framebuffer.mesh().vertices.iter().map(|v| v.uv[1]).collect();
    assert_ne!(vs.len(), 0);
    assert!(
        vs.iter().any(|&v| (v - 0.5).abs() < 1e-4),
        "midpoint control vertex must sit at V=0.5 regardless of SFL, got {vs:?}"
    );
}

#[test]
fn half_open_sla_hold_decoy_and_reverse_scroll_cap_render_cleanly() {
    // Global pattern used by half-open SLA + negative-SLP gimmicks:
    // a future Hold whose head sits inside `[start, end)` SLA (timeline 15) while its tail sits at
    // `end` (excluded by half-open SLA -> timeline 0), plus a reverse-scrolling Slide head on timeline 20.
    let raw = "\
VERSION\t1.13.00\t1.13.00
BPM_DEF\t195.000\t195.000\t195.000\t195.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t195.000
SLP\t67\t0\t24\t-915.929993\t15
SLP\t64\t0\t96\t1000.000000\t20
SLP\t64\t96\t1056\t-1.000000\t20
SLP\t67\t0\t1\t-1000.000000\t20
SLA\t65\t312\t0\t3\t48\t20
SLC\t65\t336\t0\t3\t504\t0\t3\tSLD
SLA\t67\t0\t0\t8\t242\t20
SLD\t67\t72\t0\t3\t24\t0\t3\tSLD
HLD\t123\t72\t0\t3\t24
SLA\t123\t72\t0\t4\t24\t15
";
    let chart = c2s::parse(raw).expect("parse c2s");
    let compiled = CompiledChart::compile(&chart, false, true);
    let hold = compiled.notes.iter().find(|n| n.kind == PlayNoteKind::Hold).expect("decoy hold");
    assert_eq!(hold.path[0].timeline, 15, "hold head must inherit SLA timeline 15");
    assert_eq!(hold.path[1].timeline, 0, "hold tail at SLA end must stay on timeline 0");

    let high_division = 400.0 / (90.0 * 10.0);
    let t_66_0 = chart.events.seconds_at(Tick(66 * 1920));
    let pg_head = compiled.note_progress(hold.path[0].timeline, 1.0, t_66_0, hold.path[0].time, high_division);
    let pg_tail = compiled.note_progress(hold.path[1].timeline, 1.0, t_66_0, hold.path[1].time, high_division);
    assert!(pg_head < 0.0 && pg_tail > 1.0, "at bar 66:0 decoy hold must span across the entire highway ({pg_head}..{pg_tail})");

    let mut playfield = ChunithmPlayfieldTexture::default();
    let white = GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(1, 1, vec![255; 4])));
    playfield.hold_joint = Some(white);

    let mut framebuffer = Framebuffer::new(960, 540);
    framebuffer.set_chunithm_playfield_mode(true);
    paint_ground_long_body(&mut framebuffer, &playfield, &compiled, hold, 0, t_66_0, high_division, 0.9875, 0.0);
    assert!(!framebuffer.mesh().vertices.is_empty(), "decoy hold body must render at bar 66:0");

    // Reverse-scrolling slide head cap just behind deck near edge (`pg = -0.04`, `Z = +256`) still
    // overlaps the deck (`Z - half_z < +240`) and must render under `0x00b53a00` near cull when
    // authentic 3D `.svo` note models are present.
    let slide_idx = compiled.notes.iter().position(|n| n.kind == PlayNoteKind::Slide).expect("slide");
    let slide = &compiled.notes[slide_idx];
    let t_before_slide = slide.time - 0.04 * high_division;
    let engine = PlaySession::new(&compiled);
    let data_dir = [
        "/home/polaris/Documents/Arcade/Linux/Chunithm Mate Plus/App/data",
        "/home/polaris/Documents/Chunithm Mate Plus/App/data",
    ]
    .into_iter()
    .map(std::path::Path::new)
    .find(|p| p.join("svo/ntt_slide_03.svo").is_file());
    if let Some(data_dir) = data_dir {
        let models = ChunithmNoteModels::load_from_data_directory(
            data_dir,
            Arc::new(chunithm_data::database::ChunithmDatabase::default()),
        );
        let mut cap_fb = Framebuffer::new(960, 540);
        cap_fb.set_chunithm_playfield_mode(true);
        paint_ground_notes(
            &mut cap_fb,
            &models,
            &compiled,
            &engine,
            &[slide_idx],
            t_before_slide,
            high_division,
            0.9875,
            -0.2625,
            false,
            0.0,
        );
        assert!(
            !cap_fb.mesh().svo_draws.is_empty(),
            "reverse-scrolling slide cap at pg=-0.04 must still render clipped to the deck near edge"
        );
    }

    // Past barline must not reverse onto the highway under negative SFL.
    let mut neg_chart = Chart::new_default();
    neg_chart.events.scroll_speeds.push(ScrollSpeedChange {
        id: ObjectId::new(),
        tick: Tick(0),
        timeline: 0,
        speed: -1.0,
    });
    let neg_compiled = CompiledChart::compile(&neg_chart, false, true);
    assert!(
        neg_compiled.bar_progress(1.0, 2.0, 1.0) < 0.0,
        "past barline must remain at negative progress under negative SFL"
    );
}

#[test]
fn hold_body_span_matches_joint_hold_uv_orientation_and_clipping() {
    // 1. Normal upcoming hold: v0 = 1.0 at head (deep purple) down to v1 = 0.0 at tail (coral/pink).
    let (pg0, v0, pg1, v1) =
        compute_hold_body_span(0.2, 0.8, 0.2, 0.8, false, 1.0).expect("visible normal hold");
    assert!((pg0 - 0.2).abs() < 1e-6);
    assert!((pg1 - 0.8).abs() < 1e-6);
    assert!((v0 - 1.0).abs() < 1e-6, "head must start at V=1.0, got {v0}");
    assert!(v1.abs() < 1e-6, "tail must end at V=0.0, got {v1}");

    // 2. Split-timeline decoy with head near camera (`pg_head = -0.24`) and tail far away (`pg_tail = 114.0`):
    //    both visible endpoints sit near the head of the span -> deep purple (`v ≈ 1.0`).
    let (pg0, v0, pg1, v1) =
        compute_hold_body_span(-0.24, 114.0, 70.0, 70.1, false, 0.9875).expect("split decoy hold");
    assert!((pg0 - (-0.24)).abs() < 1e-6);
    assert!((pg1 - 0.9875).abs() < 1e-6);
    assert!(v0 > 0.99 && v1 > 0.98, "head-visible/tail-far split hold must sample near V=1.0 (purple), got {v0}..{v1}");

    // 3. Split-timeline hold with head pushed far past camera (`pg_head = -2.0`) and tail on highway (`pg_tail = 0.43`):
    //    visible segment sits near the tail of the span -> hot pink / coral-orange (`v` near 0.0).
    let (pg0, v0, pg1, v1) =
        compute_hold_body_span(-2.0, 0.43, 17.0, 17.15, false, 0.9875).expect("head-far tail-visible hold");
    assert!((pg0 - (-115.0 / 400.0)).abs() < 1e-6, "head must clamp to Z_cab=+50 (pg=-0.2875), got {pg0}");
    assert!((pg1 - 0.43).abs() < 1e-6);
    assert!(v1.abs() < 1e-6, "tail end must stay at V=0.0, got {v1}");
    assert!(v0 < 0.35, "visible portion near tail must stay in lower V (pink/coral), got {v0}");

    // 4. Straddling held hold (`head_raw < 0 < tail_raw`, active = true): pinned to judge line (`pg0 = 0.0`)
    //    with `v0 = tail_raw / (tail_raw - head_raw)`.
    let (pg0, v0, pg1, v1) =
        compute_hold_body_span(-0.25, 0.75, -0.25, 0.75, true, 1.0).expect("straddling held hold");
    assert!(pg0.abs() < 1e-6, "held straddling hold must pin head to pg=0.0, got {pg0}");
    assert!((v0 - 0.75).abs() < 1e-6, "v0 must equal tail_raw / duration (0.75), got {v0}");
    assert!((pg1 - 0.75).abs() < 1e-6);
    assert!(v1.abs() < 1e-6);

    // 5. Straddling missed hold with forward tail (`z_tail < -65`, active = false): NOT pinned to judge line.
    let (pg0, v0, pg1, v1) =
        compute_hold_body_span(-0.2, 0.6, -0.2, 0.6, false, 1.0).expect("straddling missed forward hold");
    assert!((pg0 - (-0.2)).abs() < 1e-6, "missed forward straddling hold must continue past judge line, got {pg0}");
    assert!((v0 - 1.0).abs() < 1e-6);
    assert!((pg1 - 0.6).abs() < 1e-6);
    assert!(v1.abs() < 1e-6);

    // 6. Straddling missed hold with reverse tail (`z_tail >= -65`, i.e. `pg_tail <= 0.0`):
    //    pinned to judge line even when unheld (`0x00c469b6` / `0x00c46b3d`).
    let (pg0, v0, pg1, v1) =
        compute_hold_body_span(-0.2, -0.25, -0.2, 0.8, false, 1.0).expect("straddling missed reverse hold");
    assert!(pg0.abs() < 1e-6, "reverse-tail straddling hold must pin head to judge line, got {pg0}");
    assert!((v0 - 0.8).abs() < 1e-6);
    assert!((pg1 - (-0.25)).abs() < 1e-6);
    assert!(v1.abs() < 1e-6);
}

#[test]
fn straddling_negative_soflan_long_note_remains_visible_when_missed() {
    // Reproduces the negative-SLP straddling Slide pattern (`0x00b542d0` keeps straddling long notes
    // alive while `tail_raw > -10` frames even when negative soflan puts both endpoints behind `near_edge`).
    let raw = "\
VERSION\t1.13.00\t1.13.00
BPM_DEF\t195.000\t195.000\t195.000\t195.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t195.000
SLP\t64\t0\t96\t1000.000000\t20
SLP\t64\t96\t1056\t-1.000000\t20
SLP\t67\t0\t1\t-1000.000000\t20
SLA\t65\t312\t0\t3\t600\t20
SLC\t65\t336\t0\t3\t504\t0\t3\tSLD
";
    let chart = c2s::parse(raw).expect("parse c2s");
    let compiled = CompiledChart::compile(&chart, false, true);
    let slide_idx = compiled.notes.iter().position(|n| n.kind == PlayNoteKind::Slide).expect("slide");
    let mut engine = PlaySession::new(&compiled);
    engine.states[slide_idx].long_state = sustain_state::RELEASED;

    let high_division = 400.0 / (90.0 * 9.0);
    let t_66_288 = chart.events.seconds_at(Tick(66 * 1920 + 288 * 5));
    let slide = &compiled.notes[slide_idx];
    let head_pg = compiled.note_progress(slide.timeline, slide.note_speed, t_66_288, slide.time, high_division);
    let tail_pg = compiled.note_progress(
        slide.path.last().unwrap().timeline,
        slide.path.last().unwrap().note_speed,
        t_66_288,
        slide.end_time,
        high_division,
    );
    assert!(head_pg < -1.0 && tail_pg < -1.0, "both endpoints must be pushed past near_edge ({head_pg}, {tail_pg})");

    let visible = collect_visible_note_indices(&compiled, &engine, t_66_288, high_division, 0.0);
    assert!(
        visible.contains(&slide_idx),
        "missed straddling negative-soflan Slide must stay visible through the judgment split"
    );
}

#[test]
fn bar_progress_ignores_dcm_matching_chusan_bar_line_update() {
    // `BarLineUpdate` (`chusanApp.exe:0x00dfa736..0x00dfa76b`) calls `calcZ(..., use_dcm = 0)`:
    // `DCM` modifies note progress when `soflan_dt > 0`, but NEVER modifies measure bar lines.
    let raw = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
DCM\t1\t0\t384\t5.000000
TAP\t1\t192\t0\t4
";
    let chart = c2s::parse(raw).expect("parse c2s");
    let compiled = CompiledChart::compile(&chart, false, true);
    let t_bar_1_5 = chart.events.seconds_at(Tick(1920 + 960)); // 3.0s, inside DCM [2.0s, 4.0s]
    let visual_time = 2.5;
    let note_pg = compiled.note_progress(0, 1.0, visual_time, t_bar_1_5, 1.0);
    let bar_pg = compiled.bar_progress(t_bar_1_5, visual_time, 1.0);
    assert!((note_pg - 2.5).abs() < 1e-6, "note_progress must apply DCM (5x), got {note_pg}");
    assert!((bar_pg - 0.5).abs() < 1e-6, "bar_progress must ignore DCM (use_dcm=0), got {bar_pg}");
}

#[test]
fn slp_spike_emits_zero_slide_vertices_across_60hz_and_120hz_phases() {
    // End-to-end rendering verification of the ALTER EGO MAS 15 (`2978_03.c2s`) bar 64:96
    // `SLP +1000x` spike: across every phase of both 60Hz and 120Hz continuous playback,
    // `L1496` emits 0 triangles during bars `64:85..65:15` and renders normally at bar `67:120`.
    let raw = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t195.000\t195.000\t195.000\t195.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t195.000
MET\t0\t0\t4\t4
SLP\t64\t0\t96\t1000.000000\t20
SLP\t64\t96\t1056\t-1.000000\t20
SLP\t67\t0\t1\t-1000.000000\t20
SLA\t65\t312\t0\t3\t768\t20
SLC\t65\t336\t0\t3\t48\t0\t3\tSLD
SLD\t66\t0\t0\t3\t384\t0\t3\tSLD
SLD\t67\t0\t0\t3\t288\t0\t3\tSLD
";
    let chart = c2s::parse(raw).expect("parse c2s");
    let compiled = CompiledChart::compile(&chart, false, true);
    let slide_idx = compiled.notes.iter().position(|n| n.kind == PlayNoteKind::Slide).expect("slide");

    let mut playfield = ChunithmPlayfieldTexture::default();
    let white = GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(1, 1, vec![255; 4])));
    playfield.slide_joint = Some(white);

    let settings = lumina_play_settings::PlaySettings {
        skin_mode: lumina_play_settings::SkinMode::ChunithmData,
        scroll_speed: 1000,
        auto_play: true,
        ..lumina_play_settings::PlaySettings::default()
    };
    let input = chunithm_play::input::InputState::default();
    let high_division = chunithm_data::database::ChunithmDatabase::retail_high_speed_divisor(1000);

    let t_start = chart.events.seconds_at(Tick(64 * 1920 + 85 * 5));
    let t_end = chart.events.seconds_at(Tick(65 * 1920 + 15 * 5));
    let t_visible = chart.events.seconds_at(Tick(67 * 1920 + 120 * 5));

    for fps in [60.0_f64, 120.0_f64] {
        let dt = 1.0 / fps;
        for phase in 0..16 {
            let phase_offset = (f64::from(phase) / 16.0) * dt;
            let mut engine = PlaySession::new_chunithm(&compiled);
            engine.seek(&compiled, t_start - dt);
            engine.update(&compiled, t_start - dt, dt, &input, &settings, true);

            let mut t = t_start + phase_offset;
            while t <= t_end {
                engine.update(&compiled, t, dt, &input, &settings, true);
                let visible = collect_visible_note_indices(&compiled, &engine, t, high_division, 0.0);
                if visible.contains(&slide_idx) {
                    let mut fb = Framebuffer::new(960, 540);
                    fb.set_chunithm_playfield_mode(true);
                    paint_ground_long_body(
                        &mut fb,
                        &playfield,
                        &compiled,
                        &compiled.notes[slide_idx],
                        engine.states[slide_idx].long_state,
                        t,
                        high_division,
                        0.9875,
                        t,
                    );
                    assert!(
                        fb.mesh().vertices.is_empty(),
                        "fps={fps} phase={phase} t={t:.6}: unexpected slide flash vertices ({})",
                        fb.mesh().vertices.len()
                    );
                }
                t += dt;
            }
            // Advance to bar 67:120 and confirm the real slide DOES render normally.
            while t <= t_visible {
                engine.update(&compiled, t, dt, &input, &settings, true);
                t += dt;
            }
            let visible = collect_visible_note_indices(&compiled, &engine, t, high_division, 0.0);
            assert!(visible.contains(&slide_idx), "slide must be active at bar 67:120");
            let mut fb = Framebuffer::new(960, 540);
            fb.set_chunithm_playfield_mode(true);
            paint_ground_long_body(
                &mut fb,
                &playfield,
                &compiled,
                &compiled.notes[slide_idx],
                engine.states[slide_idx].long_state,
                t,
                high_division,
                0.9875,
                t,
            );
            assert!(!fb.mesh().vertices.is_empty(), "slide must emit vertices at bar 67:120");
        }
    }
}
