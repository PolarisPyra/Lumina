//! One UMIGURI frame: background, playfield, notes, hit effects and play header sprites.

use chunithm_charting::playback::{CompiledChart, CompiledNote, PlayNoteKind};
use chunithm_gameplay::input::InputState;
use chunithm_gameplay::{ChartInformation, GameEngine};
use lumina_graphics::raster::Framebuffer;
use lumina_play_settings::PlaySettings;

use crate::air_crush::{paint_air_crush_boxes, paint_air_crush_trace};
use crate::air_notes::{
    paint_air_action_boxes, paint_air_action_ground, paint_air_arrow, paint_air_hold_judge_line, paint_air_long_body,
    paint_air_long_post, paint_air_position_and_grid, paint_air_slide_shadows,
};
use crate::assets::UmiguriAssets;
use crate::background::{paint_background_plates, paint_background_sky, paint_background_tile_grid};
use crate::combo_counter::paint_field_combo;
use crate::field::{
    paint_bar_lines, paint_field_lines, paint_field_static, paint_field_wall, paint_judgment_line, paint_lane_glows,
    static_base_key,
};
use crate::ground_hit_effects::{paint_behind_field_effect, paint_hit_effects, paint_slide_sustain_effect};
use crate::ground_notes::{paint_ground_idle_effect, paint_ground_long_body, paint_ground_notes};
use crate::judgment_popups::paint_judge_popups;
use crate::play_interface::paint_hud_sprites;
use crate::scroll_range::{PROGRESS_AIR_MIN, PROGRESS_MAX};
use crate::long_state;

/// Scroll progress a note may be outside the visible range and still be drawn, in charts with scroll changes.
const VISIBLE_PROGRESS_MARGIN: f64 = 0.05;

/// Seconds a note may be outside the visible range and still be drawn, in charts without scroll changes.
const VISIBLE_SECONDS_MARGIN: f64 = 0.1;

/// Everything the note layers share for one frame.
struct NoteFrame<'a> {
    assets: &'static UmiguriAssets,
    chart: &'a CompiledChart,
    engine: &'a GameEngine,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
}

/// Renders UMIGURI's complete 3D playfield and play header sprites into `framebuffer`.
pub fn render_scene(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    information: &ChartInformation,
    engine: &GameEngine,
    input: &InputState,
    settings: &PlaySettings,
) {
    framebuffer.begin_frame();
    framebuffer.set_chunithm_playfield_mode(false);
    let assets = UmiguriAssets::get();
    let frame = NoteFrame {
        assets,
        chart,
        engine,
        visual_time: engine.current_time + settings.visual_offset_seconds(),
        high_division: settings.high_speed_divisor(),
        wall_progress: settings.field_wall_progress().min(PROGRESS_MAX),
    };

    paint_backdrop(framebuffer, &frame, information, settings);
    // UMIGURI playfield draw order (`6889-6895`): divider lines, measure lines (`k.Dl`), judgment
    // line (`k.Ul`), lane glows (`k.zl`), combo (`k.Ol`).
    paint_bar_lines(framebuffer, chart, frame.visual_time, frame.high_division, frame.wall_progress);
    paint_judgment_line(framebuffer, assets);
    paint_lane_glows(framebuffer, engine, input);
    paint_field_combo(framebuffer, assets, engine, settings);

    let mut visible = std::mem::take(&mut framebuffer.visible_scratch);
    collect_visible_notes(&frame, &mut visible);
    paint_ground_layers(framebuffer, &frame, &visible);
    paint_air_layers(framebuffer, &frame, &visible);
    paint_slide_sustain_effect(framebuffer, assets, chart, engine, &visible, frame.visual_time);
    framebuffer.visible_scratch = visible;

    paint_hit_effects(framebuffer, assets, engine);
    paint_judge_popups(framebuffer, assets, engine, settings);
    paint_air_position_and_grid(framebuffer, assets, engine);
    paint_hud_sprites(framebuffer, assets, information, engine, settings);
}

/// Sky, color plates, tile grid, the effects behind the playfield, then the playfield itself.
fn paint_backdrop(framebuffer: &mut Framebuffer, frame: &NoteFrame, information: &ChartInformation, settings: &PlaySettings) {
    let difficulty = information.difficulty;
    let animation_time = frame.engine.animation_time as f32;
    let base_key = static_base_key(framebuffer, settings, difficulty);
    if !framebuffer.has_static_base(base_key) {
        paint_background_sky(framebuffer, difficulty);
        framebuffer.capture_static_sky();

        framebuffer.clear_transparent();
        paint_field_static(framebuffer, settings, difficulty);
        paint_field_lines(framebuffer, settings, difficulty, frame.wall_progress);
        if settings.field_wall > 0 {
            paint_field_wall(framebuffer, frame.wall_progress);
        }
        framebuffer.capture_static_field(base_key);
    }
    framebuffer.blit_static_sky();
    paint_background_plates(framebuffer, difficulty, animation_time);

    // Drawn before the static field so the playfield hides it, matching UMIGURI's stencil
    // `NOTEQUAL 1` for the 24x24 3D background tile grid and the `k.gc` ExTAP/DAMAGE effects.
    framebuffer.set_background_camera(true);
    paint_background_tile_grid(framebuffer, difficulty, animation_time);
    framebuffer.set_background_camera(false);
    paint_behind_field_effect(framebuffer, frame.assets, frame.engine);

    framebuffer.blit_static_field();
}

/// Lowest and highest scroll progress any part of `note` reaches.
fn progress_span(frame: &NoteFrame, note: &CompiledNote) -> (f64, f64) {
    let progress = |timeline, note_speed, time| {
        frame.chart.note_progress(timeline, note_speed, frame.visual_time, time, frame.high_division)
    };
    let head = progress(note.timeline, note.note_speed, note.time);
    let mut lowest = head;
    let mut highest = head;
    if note.path.is_empty() {
        if note.end_time > note.time {
            let end = progress(note.timeline, note.note_speed, note.end_time);
            lowest = lowest.min(end);
            highest = highest.max(end);
        }
    } else {
        for node in &note.path {
            let at_node = progress(node.timeline, node.note_speed, node.time);
            lowest = lowest.min(at_node);
            highest = highest.max(at_node);
        }
    }
    (lowest, highest)
}

/// Collects the indices of the notes to draw.
///
/// Charts without scroll changes use the sorted time range; charts with them check the progress
/// span of every note and always keep long notes being held.
fn collect_visible_notes(frame: &NoteFrame, visible: &mut Vec<usize>) {
    let NoteFrame { chart, engine, visual_time, high_division, wall_progress, .. } = *frame;
    visible.clear();
    if chart.has_scroll_modifiers {
        let (near_edge, far_edge) = (PROGRESS_AIR_MIN - VISIBLE_PROGRESS_MARGIN, wall_progress + VISIBLE_PROGRESS_MARGIN);
        for (index, note) in chart.notes.iter().enumerate() {
            if engine.states[index].long_state == long_state::HELD {
                visible.push(index);
                continue;
            }
            let (lowest, highest) = progress_span(frame, note);
            if highest >= near_edge && lowest <= far_edge {
                visible.push(index);
            }
        }
    } else {
        let earliest = visual_time + PROGRESS_AIR_MIN * high_division - VISIBLE_SECONDS_MARGIN;
        let latest = visual_time + wall_progress * high_division + VISIBLE_SECONDS_MARGIN;
        let near_edge = PROGRESS_AIR_MIN - VISIBLE_SECONDS_MARGIN / high_division;
        for index in chart.active_note_range(earliest, latest) {
            if chart.notes[index].end_time >= visual_time + near_edge * high_division {
                visible.push(index);
            }
        }
    }
}

/// HOLD bodies, SLIDE bodies (`k.ec`), note caps, then the ExTAP aura (`txExTapEffect.dds`) and
/// DAMAGE sparks (`fxDamageThunder.dds`).
fn paint_ground_layers(framebuffer: &mut Framebuffer, frame: &NoteFrame, visible: &[usize]) {
    let NoteFrame { assets, chart, engine, visual_time, high_division, wall_progress } = *frame;
    for body_kind in [PlayNoteKind::Hold, PlayNoteKind::Slide] {
        for &index in visible {
            let note = &chart.notes[index];
            if note.kind == body_kind {
                let long_state = engine.states[index].long_state;
                paint_ground_long_body(
                    framebuffer, assets, chart, note, long_state, visual_time, high_division, wall_progress, engine.animation_time,
                );
            }
        }
    }
    paint_ground_notes(framebuffer, assets, chart, engine, visible, visual_time, high_division, wall_progress);
    paint_ground_idle_effect(framebuffer, assets, chart, engine, visible, visual_time, high_division, wall_progress);
}

/// AIR notes back to front, one layer at a time.
fn paint_air_layers(framebuffer: &mut Framebuffer, frame: &NoteFrame, visible: &[usize]) {
    let NoteFrame { assets, chart, engine, visual_time, high_division, wall_progress } = *frame;
    let mut air_order = std::mem::take(&mut framebuffer.sort_scratch);
    air_order.clear();
    for &index in visible {
        let note = &chart.notes[index];
        if matches!(
            note.kind,
            PlayNoteKind::Air { .. }
                | PlayNoteKind::AirHold { .. }
                | PlayNoteKind::AirSlide { .. }
                | PlayNoteKind::AirCrush { .. }
        ) {
            let progress = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
            air_order.push((progress, index));
        }
    }
    air_order.sort_by(|a, b| b.0.total_cmp(&a.0));

    let notes = || air_order.iter().map(|&(_, index)| (&chart.notes[index], &engine.states[index]));
    let slides = || {
        notes().filter(|(note, state)| matches!(note.kind, PlayNoteKind::AirSlide { .. }) && state.long_state < long_state::DONE)
    };
    let holds = || {
        notes().filter(|(note, state)| matches!(note.kind, PlayNoteKind::AirHold { .. }) && state.long_state < long_state::DONE)
    };
    let long_notes = || {
        notes().filter(|(note, state)| {
            matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) && state.long_state < long_state::DONE
        })
    };

    for (note, _) in slides() {
        paint_air_slide_shadows(framebuffer, chart, note, visual_time, high_division, wall_progress);
    }
    for (note, state) in long_notes() {
        paint_air_action_ground(framebuffer, assets, chart, note, state, visual_time, high_division, wall_progress, engine.animation_time);
    }
    for (note, state) in slides() {
        paint_air_long_body(framebuffer, assets, chart, note, state.long_state, visual_time, high_division, wall_progress);
    }
    for (note, state) in long_notes() {
        paint_air_long_post(framebuffer, assets, chart, note, state.long_state, visual_time, high_division, wall_progress);
    }
    // Judge line of a held AIR HOLD (`txAirHoldJudgeLine.dds`, `k.Jl`).
    if engine.air_hold_active {
        paint_air_hold_judge_line(framebuffer, assets);
    }
    for (note, _) in notes() {
        if let PlayNoteKind::AirCrush { color, axis, .. } = note.kind {
            paint_air_crush_trace(framebuffer, assets, chart, note, color, axis, visual_time, high_division, wall_progress);
        }
    }
    for (note, state) in notes() {
        if let PlayNoteKind::Air { down, direction, inverted, .. } = note.kind
            && state.judgment.is_none()
        {
            paint_air_arrow(
                framebuffer, assets, chart, note, down, direction, inverted, visual_time, high_division, wall_progress, engine.animation_time,
            );
        }
    }
    for (note, state) in holds() {
        paint_air_long_body(framebuffer, assets, chart, note, state.long_state, visual_time, high_division, wall_progress);
    }
    for (note, state) in long_notes() {
        paint_air_action_boxes(framebuffer, assets, chart, note, state, visual_time, high_division, wall_progress, engine.animation_time);
    }
    for (note, state) in notes() {
        if let PlayNoteKind::AirCrush { head_judged, .. } = note.kind {
            paint_air_crush_boxes(
                framebuffer, assets, chart, note, state, head_judged, visual_time, high_division, wall_progress,
            );
        }
    }
    framebuffer.sort_scratch = air_order;
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::{Chart, Direction, LongAttribute, Note, NoteKind, Tick};
    use lumina_graphics::camera::AIR_BASE_Y;

    use super::*;

    #[test]
    fn renders_playfield_scene_at_standard_and_docked_aspects() {
        let mut chart = Chart::default();
        chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4));
        chart.notes.push(Note::new(NoteKind::ExTap, LongAttribute::None, Tick(720), 6, 4));
        let mut flick = Note::new(NoteKind::Flick, LongAttribute::None, Tick(960), 12, 4);
        flick.direction = Direction::UpRight;
        chart.notes.push(flick);
        chart.notes.push(Note::new(NoteKind::Damage, LongAttribute::None, Tick(1200), 4, 4));
        let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(480), 4, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1440), 4, 4));
        chart.notes.push(hold);
        let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(480), 10, 4);
        slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(960), 6, 4));
        slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(1440), 12, 4));
        chart.notes.push(slide);
        let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(720), 6, 4);
        air.direction = Direction::Center;
        chart.notes.push(air);
        let mut air_slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 2, 4);
        air_slide.height = 80;
        let mut air_end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(1440), 10, 4);
        air_end.height = 100;
        air_slide.children.push(air_end);
        chart.notes.push(air_slide);

        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = PlaySettings::default();
        let input = InputState::default();
        engine.seek(&compiled, 0.45);
        engine.air_hold_active = true;
        engine.air_hand_y = Some(AIR_BASE_Y);
        engine.air_line_alpha = 1.0;
        engine.summary.combo = 128;
        engine.animation_time = 1.2;
        let information = ChartInformation::default();

        for (w, h) in [(960, 540), (720, 720), (460, 720)] {
            let mut framebuffer = Framebuffer::new(w, h);
            render_scene(&mut framebuffer, &compiled, &information, &engine, &input, &settings);
            assert!(!framebuffer.mesh().vertices.is_empty(), "framebuffer {w}x{h} should have recorded a mesh");
        }
    }
}
