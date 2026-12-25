//! Air note and AIR line behaviour.

use chunithm_charting::c2s;
use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, Tick};
use chunithm_charting::playback::{CompiledChart, PlayNoteKind};
use chunithm_gameplay::{GameEngine, HitEffectKind, HitFlash, Judgment};
use crate::air_notes::{chunithm_air_arrow_scale_y, paint_air_long_post};
use crate::assets::note_models::ChunithmNoteModels;
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::ground_notes::{paint_ground_long_body, paint_ground_notes};
use crate::hit_effects::air_line_visibility;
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

    let missed_alphas = render_stem(3);
    assert_eq!(missed_alphas.len(), 6);
    assert!(missed_alphas.iter().all(|&a| (a - 128.0 / 255.0).abs() < 1e-6));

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
    let mut engine = GameEngine::new(&compiled);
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
    playfield.hold_joint = Some(white.clone());
    playfield.slide = Some(white);

    let mut framebuffer = Framebuffer::new(960, 540);
    framebuffer.set_chunithm_playfield_mode(true);
    paint_ground_long_body(&mut framebuffer, &playfield, &compiled, hold, 0, t_66_0, high_division, 0.9875, 0.0);
    assert!(!framebuffer.mesh().vertices.is_empty(), "decoy hold body must render at bar 66:0");

    // Reverse-scrolling slide head cap just behind deck near edge (`pg = -0.04`, `Z = +256`) still
    // overlaps the deck (`Z - NOTE_HALF_Z = +202 < +240`) and must render under `0x00b53a00` near cull.
    let slide_idx = compiled.notes.iter().position(|n| n.kind == PlayNoteKind::Slide).expect("slide");
    let slide = &compiled.notes[slide_idx];
    let t_before_slide = slide.time - 0.04 * high_division;
    let engine = GameEngine::new(&compiled);
    let models = ChunithmNoteModels::load_from_data_directory(
        std::path::Path::new(""),
        Arc::new(chunithm_game_data::database::ChunithmDatabase::default()),
    );
    let mut cap_fb = Framebuffer::new(960, 540);
    cap_fb.set_chunithm_playfield_mode(true);
    paint_ground_notes(
        &mut cap_fb,
        &models,
        &playfield,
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
        !cap_fb.mesh().vertices.is_empty(),
        "reverse-scrolling slide cap at pg=-0.04 must still render clipped to the deck near edge"
    );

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
