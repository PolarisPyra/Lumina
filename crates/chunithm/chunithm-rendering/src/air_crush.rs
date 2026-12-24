//! AIR CRUSH traces and bars.

use chunithm_charting::model::CRUSH_COLOUR_NONE;
use chunithm_charting::playback::{CompiledChart, CompiledNote, split_path_segment_at_judge};
use chunithm_gameplay::NoteState;
use chunithm_scenes::paint_svo_model_at;
use crate::assets::note_models::{ChunithmNoteModels, WIDEST_NOTE_LANES};
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::field::{CHUNITHM_FIELD_Z_SPAN, PLAYFIELD_UNITS_PER_CABINET_UNIT, chunithm_note_z_clip};
use crate::ground_notes::chunithm_note_scale_x;
use crate::scroll_range::{CHUNITHM_PROGRESS_AIR_MIN, CHUNITHM_PROGRESS_MIN};
use lumina_graphics::camera::{chunithm_air_crush_bar_y, chunithm_air_height_to_y, lane_center_x};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, TraceSegment, Vertex};
use lumina_graphics::ribbon::{air_trace_unit_perpendicular, apply_trace_miters, distance_squared3};
/// Rows of the `airlad_line` texture, one per crush colour.
mod trace_texture {
    pub(super) const ROW_COUNT: u8 = 16;
    pub(super) const ROWS: f32 = 16.0;
    /// Colours 1 to this one take the rows from the bottom up.
    pub(super) const LAST_REVERSED_COLOUR: u8 = 13;
    /// The colour of row 0.
    pub(super) const FIRST_ROW_COLOUR: u8 = 14;
    /// Row of every other colour, the default one among them.
    pub(super) const FALLBACK_ROW: u8 = 2;
}

/// Half widths of a trace ribbon in playfield units (`chusanApp.exe:0x00c415cd..0x00c41c30`).
mod trace_half_width {
    /// Thin camera-facing ribbon, `0.5` cabinet units (`0x00c41629`).
    pub(super) const CAMERA_FACING: f32 = 8.0_f32;
    /// `1.96` cabinet units.
    pub(super) const DEFAULT_COLOUR: f32 = 31.36_f32;
    /// `0.98` cabinet units.
    pub(super) const COLOURED: f32 = 15.68_f32;
}

/// `AxisZ` ribbons are this many times wider (`0x00c41aee`).
const DEPTH_AXIS_WIDTH_FACTOR: f32 = 3.0;

/// Trace pieces with a smaller squared length (playfield units) are skipped.
const SHORTEST_TRACE_SQUARED_LENGTH: f32 = 1e-4;

/// Height of a bar at ground level over the field, in playfield units.
const GROUND_BAR_HEIGHT: f32 = 1.0;

pub(crate) fn paint_air_crush_trace(
    framebuffer: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTexture,
    chart: &CompiledChart,
    note: &CompiledNote,
    color_index: u8,
    axis: chunithm_charting::playback::AirCrushAxis,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    if color_index == CRUSH_COLOUR_NONE || note.path.len() < 2 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let (trace_texture, v_row) = {
        let Some(texture) = playfield.airlad_line.as_ref() else {
            return;
        };
        let row: u8 = match color_index {
            1..=trace_texture::LAST_REVERSED_COLOUR => trace_texture::ROW_COUNT - color_index,
            trace_texture::FIRST_ROW_COLOUR => 0,
            _ => trace_texture::FALLBACK_ROW,
        };
        (texture, (f32::from(row) + 0.5) / trace_texture::ROWS)
    };
    // `chusanApp.exe:0x00c415cd..0x00c41c30` (`AirLadderLine`):
    // - `DEF` (`0`): ±X ribbon, `hw = 1.96` (`DEF`) / `0.98` (colored) cabinet units (* 16.0 = 31.36 / 15.68).
    // - `AxisY` (`1`): ±Y ribbon, same `hw`.
    // - `AxisZ` (`2`): ±Z ribbon with `3.0x` multiplier (`0x00c41aee`).
    // - `Trace` (`3`): thin camera-facing ribbon, `hw = 0.5` cabinet units (`8.0` Lumina units, `0x00c41629`).
    let half_width = if axis == chunithm_charting::playback::AirCrushAxis::Trace {
        trace_half_width::CAMERA_FACING
    } else if color_index == 0 {
        trace_half_width::DEFAULT_COLOUR
    } else {
        trace_half_width::COLOURED
    };
    let fixed_axis_offset: Option<[f32; 3]> = match axis {
        chunithm_charting::playback::AirCrushAxis::AxisY => Some([0.0, half_width, 0.0]),
        chunithm_charting::playback::AirCrushAxis::AxisZ => Some([0.0, 0.0, half_width * DEPTH_AXIS_WIDTH_FACTOR]),
        chunithm_charting::playback::AirCrushAxis::Default => Some([half_width, 0.0, 0.0]),
        chunithm_charting::playback::AirCrushAxis::Trace => None,
    };
    let clip_high = wall_progress;

    // Exact `chusanApp.exe:0x00c42da2..0x00c42f96` (`AirLadder::update`): splits straddling trace
    // segments at `Z_judge = -65.0` (`pg = 0.0`) and keeps both pieces clipped to `Z_cab = +50.0`
    // (`CHUNITHM_PROGRESS_AIR_MIN`).
    let air_min = CHUNITHM_PROGRESS_AIR_MIN;
    let (eye, _) = framebuffer.active_camera_eye_target();
    let mut segments = std::mem::take(&mut framebuffer.trace_segments_scratch);
    segments.clear();
    for segment in note.path.windows(2) {
        let a = segment[0];
        let b = segment[1];
        let y_a = chunithm_air_height_to_y(a.height);
        let y_b = chunithm_air_height_to_y(b.height);
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, y_a, y_b, visual_time, high_division);
        for piece in &pieces[..count] {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= air_min && pg1 <= air_min) || (pg0 >= clip_high && pg1 >= clip_high) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut y0 = piece.y0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut y1 = piece.y1;
            if pg0 < air_min && pg1 > air_min {
                let t = (air_min - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = air_min;
            } else if pg1 < air_min && pg0 > air_min {
                let t = (air_min - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = air_min;
            }
            if pg1 > clip_high && pg0 < clip_high {
                let t = (clip_high - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_high;
            } else if pg0 > clip_high && pg1 < clip_high {
                let t = (clip_high - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_high;
            }
            let p0 = [
                lane_center_x(l0, w0) as f32,
                y0 as f32,
                (-pg0 * CHUNITHM_FIELD_Z_SPAN) as f32,
            ];
            let p1 = [
                lane_center_x(l1, w1) as f32,
                y1 as f32,
                (-pg1 * CHUNITHM_FIELD_Z_SPAN) as f32,
            ];
            if distance_squared3(p0, p1) < SHORTEST_TRACE_SQUARED_LENGTH {
                continue;
            }
            if let Some(offset) = fixed_axis_offset {
                segments.push(TraceSegment { p0, p1, perpendicular: [0.0, 0.0, 0.0], offset0: offset, offset1: offset });
            } else {
                let perpendicular = air_trace_unit_perpendicular(p0, p1, eye);
                let offset = [perpendicular[0] * half_width, perpendicular[1] * half_width, perpendicular[2] * half_width];
                segments.push(TraceSegment { p0, p1, perpendicular, offset0: offset, offset1: offset });
            }
        }
    }
    if segments.is_empty() {
        framebuffer.trace_segments_scratch = segments;
        return;
    }

    let mut bevels = std::mem::take(&mut framebuffer.trace_bevels_scratch);
    bevels.clear();
    if fixed_axis_offset.is_none() {
        apply_trace_miters(&mut segments, half_width, &mut bevels);
    }
    for &(a, b, c) in &bevels {
        let triangle = [
            Vertex::new(a, [0.5, v_row]),
            Vertex::new(b, [0.5, v_row]),
            Vertex::new(c, [0.5, v_row]),
        ];
        framebuffer.draw_triangle_textured(triangle, trace_texture, clamp, BlendMode::Alpha, [1.0; 4]);
    }

    // Draw far-to-near with seamless mitered shared corner vertices.
    for s in segments.iter().rev() {
        let quad = [
            Vertex::new([s.p1[0] - s.offset1[0], s.p1[1] - s.offset1[1], s.p1[2] - s.offset1[2]], [0.0, v_row]),
            Vertex::new([s.p1[0] + s.offset1[0], s.p1[1] + s.offset1[1], s.p1[2] + s.offset1[2]], [1.0, v_row]),
            Vertex::new([s.p0[0] + s.offset0[0], s.p0[1] + s.offset0[1], s.p0[2] + s.offset0[2]], [1.0, v_row]),
            Vertex::new([s.p0[0] - s.offset0[0], s.p0[1] - s.offset0[1], s.p0[2] - s.offset0[2]], [0.0, v_row]),
        ];
        framebuffer.draw_quad_textured(quad, trace_texture, clamp, BlendMode::Alpha, [1.0; 4]);
    }
    framebuffer.trace_bevels_scratch = bevels;
    framebuffer.trace_segments_scratch = segments;
}

pub(crate) fn paint_air_crush_boxes(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    chart: &CompiledChart,
    note: &CompiledNote,
    note_state: &NoteState,
    head_judged: bool,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    animation_time: f32,
) {
    // Draw interval ticks back-to-front, then head box (`note.path[0]`).
    let progress_min = CHUNITHM_PROGRESS_MIN;
    for (ti, tick) in note.ticks.iter().enumerate().rev() {
        if ti < note_state.next_tick {
            continue;
        }
        let pg = chart.note_progress(tick.timeline, tick.note_speed, visual_time, tick.time, high_division);
        if pg <= progress_min || pg > wall_progress {
            continue;
        }
        draw_chunithm_air_crush_bar(framebuffer, models, tick.lane, tick.width, tick.height, pg, wall_progress, false, animation_time);
    }
    if head_judged
        && note_state.judgment.is_none()
        && let Some(head) = note.path.first()
    {
        let pg = chart.note_progress(head.timeline, head.note_speed, visual_time, head.time, high_division);
        if pg > progress_min && pg <= wall_progress {
            draw_chunithm_air_crush_bar(framebuffer, models, head.lane, head.width, head.height, pg, wall_progress, true, animation_time);
        }
    }
}

/// Draws an authentic CHUNITHM 3D `.svo` AirCrush ladder step (`ntt_airladtop_{01..16}.svo` for head,
/// `ntt_airlad_{01..16}.svo` for interval bars, and `ntt_airladgrd_04.svo` for ground-level `height <= 0`).
pub(crate) fn draw_chunithm_air_crush_bar(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    wall_progress: f64,
    is_head: bool,
    animation_time: f32,
) -> bool {
    let iw = (width.round() as usize).clamp(1, WIDEST_NOTE_LANES);
    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHUNITHM_FIELD_Z_SPAN) as f32;
    if height <= 0
        && let Some((ground_svo, base_width)) = models.air_crush_ground_bar()
    {
        let sx = chunithm_note_scale_x(width, base_width);
        paint_svo_model_at(
            framebuffer,
            ground_svo,
            models.uvc_airlad.as_deref(),
            [cx, GROUND_BAR_HEIGHT, z],
            [0.0; 3],
            [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT],
            [1.0; 4],
            animation_time,
            Some(chunithm_note_z_clip(wall_progress)),
        );
        return true;
    }
    let Some((svo, base_width)) = models.air_crush_bar(is_head, iw) else {
        return false;
    };
    let y = chunithm_air_crush_bar_y(height) as f32;
    let sx = chunithm_note_scale_x(width, base_width);
    paint_svo_model_at(
        framebuffer,
        svo,
        models.uvc_airlad.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT],
        [1.0; 4],
        animation_time,
        Some(chunithm_note_z_clip(wall_progress)),
    );
    true
}
