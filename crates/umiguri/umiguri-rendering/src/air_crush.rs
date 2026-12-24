//! AIR CRUSH traces and boxes.

use chunithm_charting::model::CRUSH_COLOUR_NONE;
use chunithm_charting::playback::{CompiledChart, CompiledNote, split_path_segment_at_judge};
use chunithm_gameplay::NoteState;
use crate::assets::UmiguriAssets;
use crate::scroll_range::{PROGRESS_AIR_MIN, PROGRESS_MIN};
use lumina_graphics::camera::{FIELD_Z_SPAN, air_height_to_y, lane_center_x, lane_left_x, slant_j};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, TraceSegment, Vertex};
use lumina_graphics::ribbon::{air_trace_unit_perpendicular, apply_trace_miters, distance_squared3};

/// Trace pieces shorter than the square root of this are not drawn.
const MIN_PIECE_LENGTH_SQUARED: f32 = 1e-4;

/// Rows of `txAirTrace.dds`, one for each colour, from the bottom to the top.
mod trace_texture {
    /// Colour index past the rows of the texture. It is drawn with the last row, which is also the row of colour 0.
    pub(super) const LAST_ROW_COLOR_INDEX: u8 = 34;
    pub(super) const LAST_ROW_V: f32 = 0.968_75_f32;
    pub(super) const ROWS: f32 = 16.0;
    /// V from the edge of a row to its middle.
    pub(super) const HALF_ROW: f32 = 0.031_25;
}

/// Half widths of the trace ribbon.
mod trace_half_width {
    /// The camera-facing `Trace` ribbon.
    pub(super) const THIN: f32 = 5.0_f32;
    pub(super) const DEFAULT_COLOR: f32 = 14.0_f32;
    pub(super) const OTHER_COLORS: f32 = 7.0_f32;
    /// Multiplier of the `AxisZ` ribbon (`0x00c41aee`).
    pub(super) const AXIS_Z_FACTOR: f32 = 3.0;
}

/// The chamfered AIR CRUSH box (`k.ac(1)`, `txAirCrushBox.dds`).
mod crush_box {
    /// Gap between the side of the box and the edge of the note.
    pub(super) const SIDE_INSET: f32 = 4.0;
    pub(super) const BEVEL_WIDTH: f32 = 5.0;
    // Distances of the top and bottom faces from the height of the note.
    pub(super) const TOP_OFFSET: f32 = 5.333_36;
    pub(super) const BOTTOM_OFFSET: f32 = 2.666_64;
    pub(super) const HALF_DEPTH: f32 = 40.0;
    /// Half the depth of the top face inside the bevels.
    pub(super) const INNER_HALF_DEPTH: f32 = 35.0;
    // Texture coordinates of the inner edges of the bevels.
    pub(super) const LEFT_BEVEL_U: f32 = 0.093_75;
    pub(super) const RIGHT_BEVEL_U: f32 = 0.906_25;
    pub(super) const INNER_BACK_V: f32 = 0.093_75;
    pub(super) const INNER_FRONT_V: f32 = 0.8125;
    /// V of the outer edge of the front bevel.
    pub(super) const OUTER_FRONT_V: f32 = 0.906_25;
    pub(super) const FRONT_FACE_TOP_V: f32 = 0.8125;
}

/// The overlay on the top face (`txAirCrushTop0.dds` for the head, `txAirCrushTop1.dds` for the ticks).
mod top_overlay {
    /// U the overlay reaches past the texture on each side, for each lane of width.
    pub(super) const U_PADDING_PER_LANE: f32 = 0.125;
    /// Distance above the top face.
    pub(super) const LIFT: f32 = 0.5;
    pub(super) const TICK_OPACITY: f32 = 0.75;
}

/// The glow around the head box (`k.oc`, `txAirCrushEffect.dds`): four walls that open upwards.
mod head_glow {
    // Distances of the upper and lower edges from the height of the note.
    pub(super) const TOP_OFFSET: f32 = 16.666_7;
    pub(super) const BOTTOM_OFFSET: f32 = 6.666_7;
    // Reach of the upper edge past the sides of the box and from its middle to the back and to the front.
    pub(super) const SIDE_OVERHANG: f32 = 10.0;
    pub(super) const BACK_EXTENT: f32 = 265.0;
    pub(super) const FRONT_EXTENT: f32 = 60.0;
    pub(super) const LEFT_U: f32 = 0.25;
    pub(super) const RIGHT_U: f32 = 0.75;
    /// V of the lower edge. It is 0 at the upper edge.
    pub(super) const BOTTOM_V: f32 = 0.75;
}

pub(crate) fn paint_air_crush_trace(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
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
        let v = if color_index == trace_texture::LAST_ROW_COLOR_INDEX {
            trace_texture::LAST_ROW_V
        } else {
            (1.0 - f32::from(color_index) / trace_texture::ROWS - trace_texture::HALF_ROW).clamp(0.0, 1.0)
        };
        (&*assets.air_trace, v)
    };
    // `chusanApp.exe:0x00c415cd..0x00c41c30` (`AirLadderLine`):
    // - `DEF` (`0`): ±X ribbon, `hw = 1.96` (`DEF`) / `0.98` (colored) cabinet units (* 16.0 = 31.36 / 15.68).
    // - `AxisY` (`1`): ±Y ribbon, same `hw`.
    // - `AxisZ` (`2`): ±Z ribbon with `3.0x` multiplier (`0x00c41aee`).
    // - `Trace` (`3`): thin camera-facing ribbon, `hw = 0.5` cabinet units (`8.0` Lumina units, `0x00c41629`).
    let half_width = if axis == chunithm_charting::playback::AirCrushAxis::Trace {
        trace_half_width::THIN
    } else if color_index == 0 {
        trace_half_width::DEFAULT_COLOR
    } else {
        trace_half_width::OTHER_COLORS
    };
    let fixed_axis_offset: Option<[f32; 3]> = match axis {
        chunithm_charting::playback::AirCrushAxis::AxisY => Some([0.0, half_width, 0.0]),
        chunithm_charting::playback::AirCrushAxis::AxisZ => Some([0.0, 0.0, half_width * trace_half_width::AXIS_Z_FACTOR]),
        _ => None,
    };
    let clip_high = wall_progress;

    // Exact `chusanApp.exe:0x00c42da2..0x00c42f96` (`AirLadder::update`): splits straddling trace
    // segments at `Z_judge = -65.0` (`pg = 0.0`) and keeps both pieces clipped to `Z_cab = +50.0`
    // (`CHUNITHM_PROGRESS_AIR_MIN`).
    let air_min = PROGRESS_AIR_MIN;
    let (eye, _) = framebuffer.active_camera_eye_target();
    let mut segments = std::mem::take(&mut framebuffer.trace_segments_scratch);
    segments.clear();
    for segment in note.path.windows(2) {
        let a = segment[0];
        let b = segment[1];
        let y_a = air_height_to_y(a.height);
        let y_b = air_height_to_y(b.height);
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
                (-pg0 * FIELD_Z_SPAN + slant_j(y0)) as f32,
            ];
            let p1 = [
                lane_center_x(l1, w1) as f32,
                y1 as f32,
                (-pg1 * FIELD_Z_SPAN + slant_j(y1)) as f32,
            ];
            if distance_squared3(p0, p1) < MIN_PIECE_LENGTH_SQUARED {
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
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    note: &CompiledNote,
    note_state: &NoteState,
    head_judged: bool,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    // Draw interval ticks back-to-front, then head box (`note.path[0]`).
    let progress_min = PROGRESS_MIN;
    for (ti, tick) in note.ticks.iter().enumerate().rev() {
        if ti < note_state.next_tick {
            continue;
        }
        let pg = chart.note_progress(tick.timeline, tick.note_speed, visual_time, tick.time, high_division);
        if pg <= progress_min || pg > wall_progress {
            continue;
        }
        paint_air_crush_box(framebuffer, assets, tick.lane, tick.width, tick.height, pg, false);
    }
    if head_judged
        && note_state.judgment.is_none()
        && let Some(head) = note.path.first()
    {
        let pg = chart.note_progress(head.timeline, head.note_speed, visual_time, head.time, high_division);
        if pg > progress_min && pg <= wall_progress {
            paint_air_crush_box(framebuffer, assets, head.lane, head.width, head.height, pg, true);
        }
    }
}

pub(crate) fn paint_air_crush_box(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    is_head: bool,
) {
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let x0 = lane_left_x(lane) as f32 + crush_box::SIDE_INSET;
    let x1 = lane_left_x(lane + width) as f32 - crush_box::SIDE_INSET;
    let inner_x0 = x0 + crush_box::BEVEL_WIDTH;
    let inner_x1 = x1 - crush_box::BEVEL_WIDTH;
    let y_mid = air_height_to_y(height) as f32;
    let y_top = y_mid + crush_box::TOP_OFFSET;
    let y_bot = y_mid - crush_box::BOTTOM_OFFSET;
    let z_base = (-pg * FIELD_Z_SPAN) as f32;
    let z_top = z_base + slant_j(f64::from(y_top)) as f32;
    let z_bot = z_base + slant_j(f64::from(y_bot)) as f32;

    // Exact `k.ac(1)` chamfered box (`txAirCrushBox` 64x64): Left, Right, Front + 4 top bevel quads.
    // Left side face
    framebuffer.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top - crush_box::HALF_DEPTH], [0.0, 0.0]),
            Vertex::new([x0, y_top, z_top + crush_box::HALF_DEPTH], [crush_box::LEFT_BEVEL_U, 0.0]),
            Vertex::new([x0, y_bot, z_bot + crush_box::HALF_DEPTH], [crush_box::LEFT_BEVEL_U, 1.0]),
            Vertex::new([x0, y_bot, z_bot - crush_box::HALF_DEPTH], [0.0, 1.0]),
        ],
        &assets.air_crush_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Right side face
    framebuffer.draw_quad_textured(
        [
            Vertex::new([x1, y_top, z_top + crush_box::HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, 0.0]),
            Vertex::new([x1, y_top, z_top - crush_box::HALF_DEPTH], [1.0, 0.0]),
            Vertex::new([x1, y_bot, z_bot - crush_box::HALF_DEPTH], [1.0, 1.0]),
            Vertex::new([x1, y_bot, z_bot + crush_box::HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, 1.0]),
        ],
        &assets.air_crush_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // 4 top bevel quads (back, front, left, right) around inner `[inner_x0..ix1] x [±35]`.
    let bevels = [
        [
            Vertex::new([x0, y_top, z_top - crush_box::HALF_DEPTH], [0.0, 0.0]),
            Vertex::new([x1, y_top, z_top - crush_box::HALF_DEPTH], [1.0, 0.0]),
            Vertex::new([inner_x1, y_top, z_top - crush_box::INNER_HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, crush_box::INNER_BACK_V]),
            Vertex::new([inner_x0, y_top, z_top - crush_box::INNER_HALF_DEPTH], [crush_box::LEFT_BEVEL_U, crush_box::INNER_BACK_V]),
        ],
        [
            Vertex::new([inner_x0, y_top, z_top + crush_box::INNER_HALF_DEPTH], [crush_box::LEFT_BEVEL_U, crush_box::INNER_FRONT_V]),
            Vertex::new([inner_x1, y_top, z_top + crush_box::INNER_HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, crush_box::INNER_FRONT_V]),
            Vertex::new([x1, y_top, z_top + crush_box::HALF_DEPTH], [1.0, crush_box::OUTER_FRONT_V]),
            Vertex::new([x0, y_top, z_top + crush_box::HALF_DEPTH], [0.0, crush_box::OUTER_FRONT_V]),
        ],
        [
            Vertex::new([x0, y_top, z_top - crush_box::HALF_DEPTH], [0.0, 0.0]),
            Vertex::new([inner_x0, y_top, z_top - crush_box::INNER_HALF_DEPTH], [crush_box::LEFT_BEVEL_U, crush_box::INNER_BACK_V]),
            Vertex::new([inner_x0, y_top, z_top + crush_box::INNER_HALF_DEPTH], [crush_box::LEFT_BEVEL_U, crush_box::INNER_FRONT_V]),
            Vertex::new([x0, y_top, z_top + crush_box::HALF_DEPTH], [0.0, crush_box::OUTER_FRONT_V]),
        ],
        [
            Vertex::new([inner_x1, y_top, z_top - crush_box::INNER_HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, crush_box::INNER_BACK_V]),
            Vertex::new([x1, y_top, z_top - crush_box::HALF_DEPTH], [1.0, 0.0]),
            Vertex::new([x1, y_top, z_top + crush_box::HALF_DEPTH], [1.0, crush_box::OUTER_FRONT_V]),
            Vertex::new([inner_x1, y_top, z_top + crush_box::INNER_HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, crush_box::INNER_FRONT_V]),
        ],
    ];
    for q in bevels {
        framebuffer.draw_quad_textured(q, &assets.air_crush_box, clamp, BlendMode::Alpha, [1.0; 4]);
    }
    // Front face
    framebuffer.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top + crush_box::HALF_DEPTH], [crush_box::LEFT_BEVEL_U, crush_box::FRONT_FACE_TOP_V]),
            Vertex::new([x1, y_top, z_top + crush_box::HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, crush_box::FRONT_FACE_TOP_V]),
            Vertex::new([x1, y_bot, z_bot + crush_box::HALF_DEPTH], [crush_box::RIGHT_BEVEL_U, 1.0]),
            Vertex::new([x0, y_bot, z_bot + crush_box::HALF_DEPTH], [crush_box::LEFT_BEVEL_U, 1.0]),
        ],
        &assets.air_crush_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );

    // Inner top overlay (`txAirCrushTop0` α=1.0 for head, `txAirCrushTop1` α=0.75 for ticks):
    // BOTH use `U: [-0.125*Le, 1+0.125*Le]`, `V: [0.09375, crush_box::INNER_FRONT_V]`, wrap `(Clamp, Clamp)`.
    let u_pad = top_overlay::U_PADDING_PER_LANE * width as f32;
    let top_quad = [
        Vertex::new([inner_x0, y_top + top_overlay::LIFT, z_top - crush_box::INNER_HALF_DEPTH], [-u_pad, crush_box::INNER_BACK_V]),
        Vertex::new([inner_x1, y_top + top_overlay::LIFT, z_top - crush_box::INNER_HALF_DEPTH], [1.0 + u_pad, crush_box::INNER_BACK_V]),
        Vertex::new([inner_x1, y_top + top_overlay::LIFT, z_top + crush_box::INNER_HALF_DEPTH], [1.0 + u_pad, crush_box::INNER_FRONT_V]),
        Vertex::new([inner_x0, y_top + top_overlay::LIFT, z_top + crush_box::INNER_HALF_DEPTH], [-u_pad, crush_box::INNER_FRONT_V]),
    ];
    if is_head {
        framebuffer.draw_quad_textured(top_quad, &assets.air_crush_top0, clamp, BlendMode::Alpha, [1.0; 4]);

        // Exact `k.oc` 4-wall frustum (`txAirCrushEffect`, Additive, α=1.0):
        // outer ring `(Y = y_mid + 16.6667, X = [x0-10..x1+10], Z = [z_outer-265..z_outer+60], V = 0.0)`
        // down to inner top `(Y = y_mid + 6.6667, X = [inner_x0..ix1], Z = [z_inner-35..z_inner+35], V = 0.75)`, `U = [0.25, 0.75]`.
        let y_out = y_mid + head_glow::TOP_OFFSET;
        let y_in = y_mid + head_glow::BOTTOM_OFFSET;
        let z_out = z_base + slant_j(f64::from(y_out)) as f32;
        let z_in = z_base + slant_j(f64::from(y_in)) as f32;
        let ox0 = x0 - head_glow::SIDE_OVERHANG;
        let ox1 = x1 + head_glow::SIDE_OVERHANG;
        let frustum = [
            // Back wall
            [
                Vertex::new([ox0, y_out, z_out - head_glow::BACK_EXTENT], [head_glow::LEFT_U, 0.0]),
                Vertex::new([ox1, y_out, z_out - head_glow::BACK_EXTENT], [head_glow::RIGHT_U, 0.0]),
                Vertex::new([inner_x1, y_in, z_in - crush_box::INNER_HALF_DEPTH], [head_glow::RIGHT_U, head_glow::BOTTOM_V]),
                Vertex::new([inner_x0, y_in, z_in - crush_box::INNER_HALF_DEPTH], [head_glow::LEFT_U, head_glow::BOTTOM_V]),
            ],
            // Front wall
            [
                Vertex::new([ox0, y_out, z_out + head_glow::FRONT_EXTENT], [head_glow::LEFT_U, 0.0]),
                Vertex::new([ox1, y_out, z_out + head_glow::FRONT_EXTENT], [head_glow::RIGHT_U, 0.0]),
                Vertex::new([inner_x1, y_in, z_in + crush_box::INNER_HALF_DEPTH], [head_glow::RIGHT_U, head_glow::BOTTOM_V]),
                Vertex::new([inner_x0, y_in, z_in + crush_box::INNER_HALF_DEPTH], [head_glow::LEFT_U, head_glow::BOTTOM_V]),
            ],
            // Left wall
            [
                Vertex::new([ox0, y_out, z_out - head_glow::BACK_EXTENT], [head_glow::LEFT_U, 0.0]),
                Vertex::new([ox0, y_out, z_out + head_glow::FRONT_EXTENT], [head_glow::RIGHT_U, 0.0]),
                Vertex::new([inner_x0, y_in, z_in + crush_box::INNER_HALF_DEPTH], [head_glow::RIGHT_U, head_glow::BOTTOM_V]),
                Vertex::new([inner_x0, y_in, z_in - crush_box::INNER_HALF_DEPTH], [head_glow::LEFT_U, head_glow::BOTTOM_V]),
            ],
            // Right wall
            [
                Vertex::new([ox1, y_out, z_out + head_glow::FRONT_EXTENT], [head_glow::LEFT_U, 0.0]),
                Vertex::new([ox1, y_out, z_out - head_glow::BACK_EXTENT], [head_glow::RIGHT_U, 0.0]),
                Vertex::new([inner_x1, y_in, z_in - crush_box::INNER_HALF_DEPTH], [head_glow::RIGHT_U, head_glow::BOTTOM_V]),
                Vertex::new([inner_x1, y_in, z_in + crush_box::INNER_HALF_DEPTH], [head_glow::LEFT_U, head_glow::BOTTOM_V]),
            ],
        ];
        for wall in frustum {
            framebuffer.draw_quad_textured(wall, &assets.air_crush_effect, clamp, BlendMode::Additive, [1.0; 4]);
        }
    } else {
        framebuffer.draw_quad_textured(top_quad, &assets.air_crush_top1, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, top_overlay::TICK_OPACITY]);
    }
}
