//! Air note and AIR line behaviour.

use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
use chunithm_charting::playback::{CompiledChart, PlayNoteKind};
use chunithm_gameplay::{GameEngine, HitEffectKind, HitFlash, Judgment};
use crate::air_notes::{chunithm_air_arrow_scale_y, paint_air_long_post};
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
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
