//! AIR arrows, AIR HOLD, AIR SLIDE and the hand height guides.

use chunithm_charting::model::Direction;
use chunithm_charting::playback::{CompiledChart, CompiledNote, PathNode, PlayNoteKind, split_path_segment_at_judge};
use chunithm_gameplay::{GameEngine, NoteState, is_air_action_judged};
use crate::assets::UmiguriAssets;
use crate::ground_notes::{MAX_NOTE_LANES, WIDTH_BUCKET};
use crate::long_state;
use crate::scroll_range::{PROGRESS_AIR_MIN, PROGRESS_MIN};
use lumina_graphics::camera::{AIR_BASE_Y, FIELD_Z_SPAN, air_height_to_y, lane_center_x, lane_left_x, slant_j};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, Vertex};

/// UMIGURI air width ratio table (`Kt`, line 177548).
pub(crate) const AIR_WIDTH_RATIO: [f32; 17] = [
    0.0, 0.4, 0.5, 0.63, 0.69, 0.7, 0.7, 0.73, 0.75, 0.765, 0.78, 0.795, 0.81, 0.825, 0.84, 0.855, 0.87,
];

/// Width of a lane on the field.
const LANE_WIDTH: f32 = 64.0;

/// Path pieces up to this scroll progress in length are not drawn.
const MIN_SEGMENT_PROGRESS: f64 = 1e-6;

const CENTER_LINE_HALF_WIDTH: f32 = 34.0_f32;

/// Opacity of the center line of a missed AIR HOLD or AIR SLIDE (`k._c`).
const MISSED_CENTER_OPACITY: f32 = 0.5_f32;

/// Posts up to this height are not drawn.
const MIN_POST_HEIGHT: f32 = 1e-4;

/// Width of the AIR SLIDE cover, relative to the width of the note.
const AIR_SLIDE_WIDTH_RATIO: f32 = 0.734_375_f32;

/// Largest width of the AIR HOLD cover, relative to the width of the note.
const AIR_HOLD_WIDTH_RATIO_MAX: f32 = 0.734_375;

/// The air guides are hidden at or below this opacity.
const VISIBLE_AIR_LINE_MIN: f32 = 0.005;

/// Distance of the hand from the air judgment height at which the hand height is fully up or down.
const HAND_HEIGHT_RANGE: f64 = 100.0;

/// Ground shadow of an AIR SLIDE. It gets narrower the higher the slide is.
mod slide_shadow {
    pub(super) const OPACITY: f32 = 0.45;
    /// Part of the width the shadow loses at [`TAPER_HEIGHT`].
    pub(super) const TAPER: f64 = 0.25;
    pub(super) const TAPER_HEIGHT: f64 = 466.0;
    pub(super) const WIDTH_FACTOR_MIN: f64 = 0.5;
    /// Width of the shadow without the taper, relative to the width of the note.
    pub(super) const WIDTH_RATIO: f32 = 0.734_375;
}

/// Ground shadow of an AIR ACTION (`J.Yo`).
mod action_shadow {
    pub(super) const OPACITY: f32 = 0.75;
    pub(super) const HALF_DEPTH: f32 = 23.0;
}

/// Glow beam from an AIR ACTION box to the ground (`txAirActionEffectBottom.dds`, `J.ul`).
mod action_beam {
    /// Texture heights the beam scrolls per second.
    pub(super) const ROLL_PER_SECOND: f32 = 0.5;
    /// V at the box. It is 0 at the ground.
    pub(super) const TOP_V: f32 = 2.0;
    pub(super) const TOP_OPACITY: f32 = 0.375;
    pub(super) const GROUND_OPACITY: f32 = 0.0625;
}

/// AIR ACTION box (`J.io`).
mod action_box {
    // Size of `txAirActionBox.dds` and of the bevel in it, in texels.
    pub(super) const ATLAS_WIDTH: f32 = 1024.0;
    pub(super) const ATLAS_HEIGHT: f32 = 256.0;
    pub(super) const BEVEL_TEXELS: f32 = 6.0;
    /// Gap between the side of the box and the edge of the note.
    pub(super) const SIDE_INSET: f32 = 4.0;
    // Distances of the top and bottom faces from the height of the note.
    pub(super) const TOP_OFFSET: f32 = 12.0;
    pub(super) const BOTTOM_OFFSET: f32 = 6.0;
    pub(super) const HALF_DEPTH: f32 = 40.0;
}

/// Glow that rises from an AIR ACTION box (`txAirActionEffectTop.dds`, `J.cl`).
mod action_aura {
    pub(super) const INSET: f32 = 6.0;
    pub(super) const HEIGHT: f32 = 20.0;
    /// Texture heights the glow scrolls per second.
    pub(super) const ROLL_PER_SECOND: f32 = 2.5;
    pub(super) const HALF_DEPTH: f32 = 34.0;
    /// V at the box. It is 0 at the top of the glow.
    pub(super) const BOTTOM_V: f32 = 0.5;
}

/// Opacity of the AIR HOLD and AIR SLIDE cover (`k._c`).
mod cover_opacity {
    pub(super) const HELD: f32 = 0.35_f32;
    pub(super) const MISSED: f32 = 0.0;
    pub(super) const PENDING: f32 = 0.125;
    /// The cover is not drawn at or below this opacity.
    pub(super) const VISIBLE_MIN: f32 = 0.01;
}

/// Line at the air judgment height (`txAirHoldJudgeLine.dds`).
mod judge_line {
    pub(super) const HALF_WIDTH: f32 = 900.0;
    // Distances of the two edges in front of the ground judgment line.
    pub(super) const FAR_DISTANCE: f32 = 111.0;
    pub(super) const NEAR_DISTANCE: f32 = 39.0;
    pub(super) const OPACITY: f32 = 0.625;
}

/// Air Grid (`txAirHoldGrid.dds`, `k.Wl`). Hand heights are relative to [`HAND_HEIGHT_RANGE`].
mod air_grid {
    pub(super) const PLANES: i32 = 5_i32;
    /// Index of the plane at the air judgment height.
    pub(super) const CENTER_PLANE: i32 = 2;
    /// The center plane is shown while the hand height is within this distance of the center.
    pub(super) const CENTER_PLANE_REACH: f32 = 0.25;
    pub(super) const HAND_HEIGHT_PER_PLANE: f32 = 0.5;
    /// Distance between the hand height and a plane at which the plane is invisible.
    pub(super) const FADE_REACH: f32 = 0.6;
    pub(super) const OPACITY_GAIN: f32 = 1.25;
    /// Planes at or below this opacity are not drawn.
    pub(super) const VISIBLE_OPACITY_MIN: f32 = 0.01;
    /// Y distance between two planes.
    pub(super) const PLANE_SPACING: f32 = 50.0;
    pub(super) const LOWER_COLOR: [f32; 3] = [1.0_f32, 0.0, 0.25];
    pub(super) const CENTER_COLOR: [f32; 3] = [0.0, 1.0, 0.25];
    pub(super) const UPPER_COLOR: [f32; 3] = [0.12, 0.5, 1.0];
    pub(super) const HALF_WIDTH: f32 = 640.0;
    pub(super) const HALF_DEPTH: f32 = 35.0;
}

/// Air Position Line, which follows the hand (`txAirHoldPositionLine.dds`).
mod position_line {
    /// Y distance of the line from the air judgment height when the hand is fully up or down.
    pub(super) const HEIGHT_RANGE: f32 = 100.0;
    pub(super) const LOWER_COLOR: [f32; 3] = [0.75_f32, 0.16, 0.0];
    pub(super) const UPPER_COLOR: [f32; 3] = [0.16, 0.75, 0.35];
    pub(super) const HALF_WIDTH: f32 = 512.0;
    pub(super) const HALF_DEPTH: f32 = 28.0;
}

/// AIR arrow (`k.lc`).
mod arrow {
    /// Half the width of the arrow of a 16 lane note (`16 * 64 * 0.87 / 2`), which spans U 0 to 1.
    pub(super) const WIDEST_HALF_WIDTH: f32 = 445.44;
    /// X distance between the bottom and the top of a diagonal arrow.
    pub(super) const SLANT: f32 = 150.0;
    /// An arrow with more slant than this counts as diagonal.
    pub(super) const DIAGONAL_SLANT_MIN: f32 = 1.0;
    /// Note height at which the arrow has its normal height.
    pub(super) const UNSCALED_NOTE_HEIGHT: f32 = 80.0;
    /// Y of the bottom of a diagonal arrow, before scaling.
    pub(super) const DIAGONAL_BASE_Y: f32 = 16.0;
    /// Height of the arrow, before scaling.
    pub(super) const HEIGHT: f32 = 233.0;
    // The texture scrolls by `ROLL_TIME_SCALE * seconds / divisor` texture heights.
    pub(super) const ROLL_TIME_SCALE: f32 = 2.0;
    pub(super) const DOWN_ROLL_DIVISOR: f32 = 1.9;
    pub(super) const UP_ROLL_DIVISOR: f32 = 0.8;
    /// The tip of the chevron moves sideways by `slant / this` of the half width. The original meaning is not known.
    pub(super) const CENTER_SHIFT_DIVISOR: f32 = 900.0;
    /// Widest arrow with the steepest chevron, in lanes.
    pub(super) const STEEP_LANES: usize = 8;
    /// Lanes above [`STEEP_LANES`] over which the chevron flattens.
    pub(super) const FLATTENING_LANES: f32 = 8.0;
    /// Sine of the steepest chevron angle, 36 degrees.
    pub(super) const STEEP_SINE: f32 = 0.587_785_25;
    /// Sine of the flattest chevron angle, 18 degrees.
    pub(super) const FLAT_SINE: f32 = 0.309_017;
    // Parts of the height where the fade at the bottom ends and the fade at the top starts.
    pub(super) const BOTTOM_FADE_END: f32 = 0.20;
    pub(super) const TOP_FADE_START: f32 = 0.72;
}

pub(crate) fn paint_air_slide_shadows(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    note: &CompiledNote,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    if note.path.len() < 2 {
        return;
    }
    let clip_high = wall_progress;
    let clip_low = PROGRESS_MIN;
    let shadow_color = [0.0, 0.0, 0.0, slide_shadow::OPACITY];
    for segment in note.path.windows(2).rev() {
        let a = segment[0];
        let b = segment[1];
        let y_a = air_height_to_y(a.height);
        let y_b = air_height_to_y(b.height);
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, y_a, y_b, visual_time, high_division);
        for piece in pieces[..count].iter().rev() {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= clip_low && pg1 <= clip_low) || (pg0 >= clip_high && pg1 >= clip_high) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut y0 = piece.y0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut y1 = piece.y1;
            if pg0 < clip_low && pg1 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_low;
            } else if pg1 < clip_low && pg0 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_low;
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
            if (pg1 - pg0).abs() <= MIN_SEGMENT_PROGRESS {
                continue;
            }
            let c0 = lane_center_x(l0, w0) as f32;
            let c1 = lane_center_x(l1, w1) as f32;
            let taper0 = (-slide_shadow::TAPER * (y0 / slide_shadow::TAPER_HEIGHT) + 1.0).clamp(slide_shadow::WIDTH_FACTOR_MIN, 1.0) as f32;
            let taper1 = (-slide_shadow::TAPER * (y1 / slide_shadow::TAPER_HEIGHT) + 1.0).clamp(slide_shadow::WIDTH_FACTOR_MIN, 1.0) as f32;
            let half_width0 = (w0 as f32 * LANE_WIDTH * slide_shadow::WIDTH_RATIO * taper0) * 0.5;
            let half_width1 = (w1 as f32 * LANE_WIDTH * slide_shadow::WIDTH_RATIO * taper1) * 0.5;
            let squared = [
                Vertex::with_color([c1 - half_width1, 0.0, (-pg1 * FIELD_Z_SPAN) as f32], [0.0, 0.0], shadow_color),
                Vertex::with_color([c1 + half_width1, 0.0, (-pg1 * FIELD_Z_SPAN) as f32], [1.0, 0.0], shadow_color),
                Vertex::with_color([c0 + half_width0, 0.0, (-pg0 * FIELD_Z_SPAN) as f32], [1.0, 1.0], shadow_color),
                Vertex::with_color([c0 - half_width0, 0.0, (-pg0 * FIELD_Z_SPAN) as f32], [0.0, 1.0], shadow_color),
            ];
            framebuffer.draw_quad_solid(squared, BlendMode::Alpha);
        }
    }
}

pub(crate) fn paint_air_action_ground(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    note: &CompiledNote,
    note_state: &NoteState,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    animation_time: f64,
) {
    let progress_min = PROGRESS_MIN;
    let roll = -(animation_time as f32 * action_beam::ROLL_PER_SECOND).rem_euclid(1.0);
    let wrap_bot = (WrapMode::Clamp, WrapMode::Repeat);

    for node in note.path.iter().skip(1).rev() {
        if !node.is_action_or_relay || node.hidden_tail || is_air_action_judged(note, note_state, node) {
            continue;
        }
        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, high_division);
        if pg <= progress_min || pg > wall_progress {
            continue;
        }
        let w_lanes = node.width.round() as i32;
        let cx = lane_center_x(node.lane, node.width) as f32;
        let x0 = lane_left_x(node.lane) as f32 + action_box::SIDE_INSET;
        let x1 = lane_left_x(node.lane + node.width) as f32 - action_box::SIDE_INSET;
        let y_mid = air_height_to_y(node.height) as f32;
        let y_bot = y_mid - action_box::BOTTOM_OFFSET;
        let z_base = (-pg * FIELD_Z_SPAN) as f32;
        let z_bot = z_base + slant_j(f64::from(y_bot)) as f32;

        // Ground shadow (`J.Yo`: width `64 * Le * Kt[Le]`, `Z ∈ [-23, +23]`, `[0, 0, 0, 0.75]`).
        let ratio = AIR_WIDTH_RATIO[w_lanes.clamp(1, MAX_NOTE_LANES) as usize];
        let shadow_half_width = (LANE_WIDTH * node.width as f32 * ratio) * 0.5;
        let shadow_color = [0.0, 0.0, 0.0, action_shadow::OPACITY];
        framebuffer.draw_quad_solid(
            [
                Vertex::with_color([cx - shadow_half_width, 0.0, z_base - action_shadow::HALF_DEPTH], [0.0, 0.0], shadow_color),
                Vertex::with_color([cx + shadow_half_width, 0.0, z_base - action_shadow::HALF_DEPTH], [1.0, 0.0], shadow_color),
                Vertex::with_color([cx + shadow_half_width, 0.0, z_base + action_shadow::HALF_DEPTH], [1.0, 1.0], shadow_color),
                Vertex::with_color([cx - shadow_half_width, 0.0, z_base + action_shadow::HALF_DEPTH], [0.0, 1.0], shadow_color),
            ],
            BlendMode::Alpha,
        );

        // Scrolling bottom glow beam (`txAirActionEffectBottom.dds`, `J.ul`, additive):
        // top at box bottom (`x0..x1`, `α = 0.375`, `v = 2.0 + roll`) to ground (`(64*Le-8)*Kt`, `α = 0.0625`, `v = 0.0 + roll`).
        let bot_half_width = ((x1 - x0) * ratio) * 0.5;
        framebuffer.draw_quad_textured(
            [
                Vertex::with_color([x0, y_bot, z_bot], [0.0, action_beam::TOP_V + roll], [1.0, 1.0, 1.0, action_beam::TOP_OPACITY]),
                Vertex::with_color([x1, y_bot, z_bot], [1.0, action_beam::TOP_V + roll], [1.0, 1.0, 1.0, action_beam::TOP_OPACITY]),
                Vertex::with_color([cx + bot_half_width, 0.0, z_base], [1.0, roll], [1.0, 1.0, 1.0, action_beam::GROUND_OPACITY]),
                Vertex::with_color([cx - bot_half_width, 0.0, z_base], [0.0, roll], [1.0, 1.0, 1.0, action_beam::GROUND_OPACITY]),
            ],
            &assets.air_action_effect_bottom,
            wrap_bot,
            BlendMode::Additive,
            [1.0; 4],
        );
    }
}

pub(crate) fn paint_air_long_post(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    note: &CompiledNote,
    long_state: u8,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    let Some(first) = note.path.first() else {
        return;
    };
    let inverted = matches!(note.kind, PlayNoteKind::AirHold { inverted: true } | PlayNoteKind::AirSlide { inverted: true });
    let is_slide = matches!(note.kind, PlayNoteKind::AirSlide { .. });
    let active = if is_slide { long_state == long_state::HELD || long_state == long_state::RELEASED } else { long_state == long_state::HELD };
    let center_texture = if inverted { &*assets.air_hold_center_r } else { &*assets.air_hold_center };
    let line_half_width = CENTER_LINE_HALF_WIDTH;
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Ground post (`k.uc`, `J.$o`, `txAirHoldCenter/R`, Alpha only):
    // ALWAYS at head `(first.lane, first.width, transZ = -(Pg|Og)*FIELD_Z_SPAN)`.
    let post_min = if active {
        0.0
    } else {
        PROGRESS_AIR_MIN
    };
    let pg = chart.note_progress(first.timeline, first.note_speed, visual_time, first.time, high_division);
    if pg > post_min && pg <= wall_progress {
        let y_top = air_height_to_y(first.height) as f32;
        if y_top <= MIN_POST_HEIGHT {
            return;
        }
        let cx = lane_center_x(first.lane, first.width) as f32;
        let z = (-pg * FIELD_Z_SPAN) as f32;
        let z_top = z + slant_j(f64::from(y_top)) as f32;
        let post = [
            Vertex::new([cx - line_half_width, y_top, z_top], [0.0, 0.0]),
            Vertex::new([cx + line_half_width, y_top, z_top], [1.0, 0.0]),
            Vertex::new([cx + line_half_width, 0.0, z], [1.0, 1.0]),
            Vertex::new([cx - line_half_width, 0.0, z], [0.0, 1.0]),
        ];
        framebuffer.draw_quad_textured(post, center_texture, clamp, BlendMode::Alpha, [1.0; 4]);
    }
}

pub(crate) fn paint_air_long_body(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    note: &CompiledNote,
    long_state: u8,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    if note.path.len() < 2 {
        return;
    }
    let inverted = matches!(note.kind, PlayNoteKind::AirHold { inverted: true } | PlayNoteKind::AirSlide { inverted: true });
    let is_slide = matches!(note.kind, PlayNoteKind::AirSlide { .. });
    // Exact UMIGURI `k._c` opacities (Alpha only, NO additive/pulse):
    // Active: (0.35, 1.0), Unjudged: (0.125, 1.0), Missed/Released: (0.0, 0.5).
    // For AirSlide (`t0`), BOTH `long_state == 1` and `long_state == 2` are active; only `3` is missed!
    let active = if is_slide { long_state == long_state::HELD || long_state == long_state::RELEASED } else { long_state == long_state::HELD };
    let missed = if is_slide { long_state == long_state::MISSED } else { long_state == long_state::RELEASED || long_state == long_state::MISSED };
    let cover_alpha = if active { cover_opacity::HELD } else if missed { cover_opacity::MISSED } else { cover_opacity::PENDING };
    let center_a = if missed { MISSED_CENTER_OPACITY } else { 1.0 };

    let (cover_texture, center_texture) = if inverted {
        (&*assets.air_hold_cover_r, &*assets.air_hold_center_r)
    } else {
        (&*assets.air_hold_cover, &*assets.air_hold_center)
    };
    let line_half_width = CENTER_LINE_HALF_WIDTH;
    let cover_blend = BlendMode::Alpha;
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let repeat = (WrapMode::Repeat, WrapMode::Repeat);
    let clip_high = wall_progress;
    let clip_low = if active {
        0.0
    } else {
        PROGRESS_AIR_MIN
    };

    // 3D ribbon segments (`k._c`), split at `t = visual_time` (`pg = 0`)
    // and iterated far-to-near so `SFL` speed discontinuities bend cleanly at the judgment plane.
    for (segment_index, segment) in note.path.windows(2).enumerate().rev() {
        let a = segment[0];
        let b = segment[1];
        let y_a = air_height_to_y(a.height);
        let y_b = air_height_to_y(b.height);
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, y_a, y_b, visual_time, high_division);
        for piece in pieces[..count].iter().rev() {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= clip_low && pg1 <= clip_low) || (pg0 >= clip_high && pg1 >= clip_high) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut y0 = piece.y0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut y1 = piece.y1;

            if pg0 < clip_low && pg1 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_low;
            } else if pg1 < clip_low && pg0 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_low;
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
            if (pg1 - pg0).abs() <= MIN_SEGMENT_PROGRESS {
                continue;
            }

            let z0 = (-pg0 * FIELD_Z_SPAN + slant_j(y0)) as f32;
            let z1 = (-pg1 * FIELD_Z_SPAN + slant_j(y1)) as f32;
            let c0 = lane_center_x(l0, w0) as f32;
            let c1 = lane_center_x(l1, w1) as f32;

            let draw_cover = |framebuffer: &mut Framebuffer| {
                if cover_alpha <= cover_opacity::VISIBLE_MIN {
                    return;
                }
                let cover_half_width = |w: f64| -> f32 {
                    let ratio = if is_slide {
                        AIR_SLIDE_WIDTH_RATIO
                    } else {
                        AIR_WIDTH_RATIO[(w.round() as i32).clamp(1, MAX_NOTE_LANES) as usize].min(AIR_HOLD_WIDTH_RATIO_MAX)
                    };
                    (w as f32 * LANE_WIDTH * ratio) * 0.5
                };
                let half_width0 = cover_half_width(w0);
                let half_width1 = cover_half_width(w1);
                // UMIGURI `J.wl.colors`: AirHold start-segment cover tapers alpha from `0.0` at the head edge.
                if !is_slide && segment_index == 0 && piece.starts_at_a {
                    let far_c = [1.0, 1.0, 1.0, cover_alpha];
                    let near_c = [1.0, 1.0, 1.0, 0.0];
                    let quad = [
                        Vertex::with_color([c1 - half_width1, y1 as f32, z1], [0.0, 0.0], far_c),
                        Vertex::with_color([c1 + half_width1, y1 as f32, z1], [1.0, 0.0], far_c),
                        Vertex::with_color([c0 + half_width0, y0 as f32, z0], [1.0, 1.0], near_c),
                        Vertex::with_color([c0 - half_width0, y0 as f32, z0], [0.0, 1.0], near_c),
                    ];
                    framebuffer.draw_quad_textured(quad, cover_texture, repeat, cover_blend, [1.0; 4]);
                } else {
                    let quad = [
                        Vertex::new([c1 - half_width1, y1 as f32, z1], [0.0, 0.0]),
                        Vertex::new([c1 + half_width1, y1 as f32, z1], [1.0, 0.0]),
                        Vertex::new([c0 + half_width0, y0 as f32, z0], [1.0, 1.0]),
                        Vertex::new([c0 - half_width0, y0 as f32, z0], [0.0, 1.0]),
                    ];
                    framebuffer.draw_quad_textured(quad, cover_texture, repeat, cover_blend, [1.0, 1.0, 1.0, cover_alpha]);
                }
            };

            let draw_center = |framebuffer: &mut Framebuffer| {
                let cquad = [
                    Vertex::new([c1 - line_half_width, y1 as f32, z1], [0.0, 0.0]),
                    Vertex::new([c1 + line_half_width, y1 as f32, z1], [1.0, 0.0]),
                    Vertex::new([c0 + line_half_width, y0 as f32, z0], [1.0, 1.0]),
                    Vertex::new([c0 - line_half_width, y0 as f32, z0], [0.0, 1.0]),
                ];
                framebuffer.draw_quad_textured(cquad, center_texture, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, center_a]);
            };

            // AirSlide draws Cover then Center so the glowing center beam stays crisp on top;
            // AirHold (`ue`) draws Center then Cover.
            if is_slide {
                draw_cover(framebuffer);
                draw_center(framebuffer);
            } else {
                draw_center(framebuffer);
                draw_cover(framebuffer);
            }
        }
    }
}

pub(crate) fn paint_air_action_boxes(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    note: &CompiledNote,
    note_state: &NoteState,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    animation_time: f64,
) {
    let progress_min = PROGRESS_MIN;
    for node in note.path.iter().skip(1).rev() {
        if !node.is_action_or_relay || node.hidden_tail || is_air_action_judged(note, note_state, node) {
            continue;
        }
        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, high_division);
        if pg <= progress_min || pg > wall_progress {
            continue;
        }
        paint_air_action_box(framebuffer, assets, node, pg, animation_time);
    }
}

pub(crate) fn paint_air_action_box(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, node: &PathNode, pg: f64, animation_time: f64) {
    let w_lanes = node.width.round() as i32;
    let bucket = WIDTH_BUCKET[w_lanes.clamp(1, MAX_NOTE_LANES) as usize];
    let (px0, py0, px1, py1): (f32, f32, f32, f32) = match bucket {
        1 => (712.0, 68.0, 776.0, 132.0),
        2 => (648.0, 136.0, 776.0, 200.0),
        3 => (516.0, 68.0, 708.0, 132.0),
        4 => (388.0, 136.0, 644.0, 200.0),
        6 => (0.0, 136.0, 384.0, 200.0),
        8 => (0.0, 68.0, 512.0, 132.0),
        _ => (0.0, 0.0, 1024.0, 64.0),
    };
    let u0 = px0 / action_box::ATLAS_WIDTH;
    let u1 = px1 / action_box::ATLAS_WIDTH;
    let v0 = py0 / action_box::ATLAS_HEIGHT;
    let v1 = py1 / action_box::ATLAS_HEIGHT;
    let delta_u = action_box::BEVEL_TEXELS / action_box::ATLAS_WIDTH;
    let delta_v = action_box::BEVEL_TEXELS / action_box::ATLAS_HEIGHT;

    let x0 = lane_left_x(node.lane) as f32 + action_box::SIDE_INSET;
    let x1 = lane_left_x(node.lane + node.width) as f32 - action_box::SIDE_INSET;
    let y_mid = air_height_to_y(node.height) as f32;
    let y_top = y_mid + action_box::TOP_OFFSET;
    let y_bot = y_mid - action_box::BOTTOM_OFFSET;
    let z_base = (-pg * FIELD_Z_SPAN) as f32;
    let z_top = z_base + slant_j(f64::from(y_top)) as f32;
    let z_bot = z_base + slant_j(f64::from(y_bot)) as f32;
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Exact `J.io` Left 3D side face (`X = x0`, `Z = ±40`, V runs along Z).
    framebuffer.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top - action_box::HALF_DEPTH], [u0 + delta_u, v0]),
            Vertex::new([x0, y_top, z_top + action_box::HALF_DEPTH], [u0 + delta_u, v1 - delta_v]),
            Vertex::new([x0, y_bot, z_bot + action_box::HALF_DEPTH], [u0, v1 - delta_v]),
            Vertex::new([x0, y_bot, z_bot - action_box::HALF_DEPTH], [u0, v0]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Exact `J.io` Right 3D side face (`X = x1`, `Z = ±40`, V runs along Z).
    framebuffer.draw_quad_textured(
        [
            Vertex::new([x1, y_top, z_top + action_box::HALF_DEPTH], [u1 - delta_u, v1 - delta_v]),
            Vertex::new([x1, y_top, z_top - action_box::HALF_DEPTH], [u1 - delta_u, v0]),
            Vertex::new([x1, y_bot, z_bot - action_box::HALF_DEPTH], [u1, v0]),
            Vertex::new([x1, y_bot, z_bot + action_box::HALF_DEPTH], [u1, v1 - delta_v]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Top face (`Y = y_top`, `Z = ±40`).
    framebuffer.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top - action_box::HALF_DEPTH], [u0 + delta_u, v0]),
            Vertex::new([x1, y_top, z_top - action_box::HALF_DEPTH], [u1 - delta_u, v0]),
            Vertex::new([x1, y_top, z_top + action_box::HALF_DEPTH], [u1 - delta_u, v1 - delta_v]),
            Vertex::new([x0, y_top, z_top + action_box::HALF_DEPTH], [u0 + delta_u, v1 - delta_v]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Front face (`Z = +40`).
    framebuffer.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top + action_box::HALF_DEPTH], [u0 + delta_u, v1 - delta_v]),
            Vertex::new([x1, y_top, z_top + action_box::HALF_DEPTH], [u1 - delta_u, v1 - delta_v]),
            Vertex::new([x1, y_bot, z_bot + action_box::HALF_DEPTH], [u1 - delta_u, v1]),
            Vertex::new([x0, y_bot, z_bot + action_box::HALF_DEPTH], [u0 + delta_u, v1]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );

    // Exact `J.cl` 4-wall rising additive glow aura (`txAirActionEffectTop.dds`, inset 6 units, height +20, V [0..0.5], alpha 0->1).
    let ax0 = x0 + action_aura::INSET;
    let ax1 = x1 - action_aura::INSET;
    let y_aura = y_top + action_aura::HEIGHT;
    let z_aura = z_base + slant_j(f64::from(y_aura)) as f32;
    let roll = (animation_time as f32 * action_aura::ROLL_PER_SECOND).rem_euclid(1.0);
    let wrap_top = (WrapMode::Clamp, WrapMode::Repeat);
    let c_top = [1.0, 1.0, 1.0, 0.0];
    let c_bot = [1.0, 1.0, 1.0, 1.0];
    let walls = [
        // Back wall
        [
            Vertex::with_color([ax0, y_aura, z_aura - action_aura::HALF_DEPTH], [0.0, roll], c_top),
            Vertex::with_color([ax1, y_aura, z_aura - action_aura::HALF_DEPTH], [1.0, roll], c_top),
            Vertex::with_color([ax1, y_top, z_top - action_aura::HALF_DEPTH], [1.0, action_aura::BOTTOM_V + roll], c_bot),
            Vertex::with_color([ax0, y_top, z_top - action_aura::HALF_DEPTH], [0.0, action_aura::BOTTOM_V + roll], c_bot),
        ],
        // Left wall
        [
            Vertex::with_color([ax0, y_aura, z_aura - action_aura::HALF_DEPTH], [0.0, roll], c_top),
            Vertex::with_color([ax0, y_aura, z_aura + action_aura::HALF_DEPTH], [1.0, roll], c_top),
            Vertex::with_color([ax0, y_top, z_top + action_aura::HALF_DEPTH], [1.0, action_aura::BOTTOM_V + roll], c_bot),
            Vertex::with_color([ax0, y_top, z_top - action_aura::HALF_DEPTH], [0.0, action_aura::BOTTOM_V + roll], c_bot),
        ],
        // Right wall
        [
            Vertex::with_color([ax1, y_aura, z_aura + action_aura::HALF_DEPTH], [0.0, roll], c_top),
            Vertex::with_color([ax1, y_aura, z_aura - action_aura::HALF_DEPTH], [1.0, roll], c_top),
            Vertex::with_color([ax1, y_top, z_top - action_aura::HALF_DEPTH], [1.0, action_aura::BOTTOM_V + roll], c_bot),
            Vertex::with_color([ax1, y_top, z_top + action_aura::HALF_DEPTH], [0.0, action_aura::BOTTOM_V + roll], c_bot),
        ],
        // Front wall
        [
            Vertex::with_color([ax0, y_aura, z_aura + action_aura::HALF_DEPTH], [0.0, roll], c_top),
            Vertex::with_color([ax1, y_aura, z_aura + action_aura::HALF_DEPTH], [1.0, roll], c_top),
            Vertex::with_color([ax1, y_top, z_top + action_aura::HALF_DEPTH], [1.0, action_aura::BOTTOM_V + roll], c_bot),
            Vertex::with_color([ax0, y_top, z_top + action_aura::HALF_DEPTH], [0.0, action_aura::BOTTOM_V + roll], c_bot),
        ],
    ];
    for wall in walls {
        framebuffer.draw_quad_textured(wall, &assets.air_action_effect_top, wrap_top, BlendMode::Additive, [1.0; 4]);
    }
}

pub(crate) fn paint_air_hold_judge_line(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets) {
    let y = AIR_BASE_Y as f32;
    let quad = [
        Vertex::new([-judge_line::HALF_WIDTH, y, -judge_line::FAR_DISTANCE], [0.0, 1.0]),
        Vertex::new([judge_line::HALF_WIDTH, y, -judge_line::FAR_DISTANCE], [1.0, 1.0]),
        Vertex::new([judge_line::HALF_WIDTH, y, -judge_line::NEAR_DISTANCE], [1.0, 0.0]),
        Vertex::new([-judge_line::HALF_WIDTH, y, -judge_line::NEAR_DISTANCE], [0.0, 0.0]),
    ];
    framebuffer.draw_quad_textured(
        quad,
        &assets.air_hold_judge_line,
        (WrapMode::Clamp, WrapMode::Clamp),
        BlendMode::Additive,
        [1.0, 1.0, 1.0, judge_line::OPACITY],
    );
}

/// Renders UMIGURI's horizontal Air Position Line (`txAirHoldPositionLine.dds`) and 5-plane
/// height-responsive Air Grid (`txAirHoldGrid.dds`), matching `k.Wl` (`game_pretty.js` 178705..178717).
pub(crate) fn paint_air_position_and_grid(framebuffer: &mut Framebuffer, assets: &'static UmiguriAssets, engine: &GameEngine) {
    let visibility = engine.air_line_alpha;
    if visibility <= VISIBLE_AIR_LINE_MIN && !engine.air_hold_active {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let hand_y = engine.air_hand_y.unwrap_or(AIR_BASE_Y);
    let normalized_height = ((hand_y - AIR_BASE_Y) / HAND_HEIGHT_RANGE).clamp(-1.0, 1.0) as f32;

    // 5 horizontal `txAirHoldGrid` planes (`plane = 0..5`, `step = plane - 2`, Y = 50*step + 233):
    // ONLY drawn when `engine.air_hold_active` is `true`, gated by UMIGURI's `r[0..5]` intervals.
    if engine.air_hold_active {
        for plane in 0..air_grid::PLANES {
            let visible = match plane {
                0 | 1 => (-1.0..0.0).contains(&normalized_height),
                air_grid::CENTER_PLANE => (-air_grid::CENTER_PLANE_REACH..air_grid::CENTER_PLANE_REACH).contains(&normalized_height),
                _ => normalized_height > 0.0 && normalized_height <= 1.0,
            };
            if !visible {
                continue;
            }
            let step = (plane - air_grid::CENTER_PLANE) as f32;
            let alpha = (air_grid::OPACITY_GAIN * (1.0 - (normalized_height - step * air_grid::HAND_HEIGHT_PER_PLANE).abs() / air_grid::FADE_REACH).max(0.0)).clamp(0.0, 1.0);
            if alpha <= air_grid::VISIBLE_OPACITY_MIN {
                continue;
            }
            let plane_y = air_grid::PLANE_SPACING * step + AIR_BASE_Y as f32;
            let z_c = slant_j(f64::from(plane_y)) as f32;
            let [red, green, blue] = match plane {
                0 | 1 => air_grid::LOWER_COLOR,
                air_grid::CENTER_PLANE => air_grid::CENTER_COLOR,
                _ => air_grid::UPPER_COLOR,
            };
            let quad = [
                Vertex::new([-air_grid::HALF_WIDTH, plane_y, z_c - air_grid::HALF_DEPTH], [0.0, 1.0]),
                Vertex::new([air_grid::HALF_WIDTH, plane_y, z_c - air_grid::HALF_DEPTH], [1.0, 1.0]),
                Vertex::new([air_grid::HALF_WIDTH, plane_y, z_c + air_grid::HALF_DEPTH], [1.0, 0.0]),
                Vertex::new([-air_grid::HALF_WIDTH, plane_y, z_c + air_grid::HALF_DEPTH], [0.0, 0.0]),
            ];
            framebuffer.draw_quad_textured(quad, &assets.air_hold_grid, clamp, BlendMode::Additive, [red, green, blue, alpha]);
        }
    }

    // Active `txAirHoldPositionLine` horizontal laser clamped to grid height `AIR_BASE_Y + 100 * normalized_height`, full `visibility`.
    if visibility > VISIBLE_AIR_LINE_MIN {
        let y_position = AIR_BASE_Y as f32 + position_line::HEIGHT_RANGE * normalized_height;
        let z_position = slant_j(f64::from(y_position)) as f32;
        let [pr, pg, pb] = if normalized_height < 0.0 { position_line::LOWER_COLOR } else { position_line::UPPER_COLOR };
        let position_quad = [
            Vertex::new([-position_line::HALF_WIDTH, y_position, z_position - position_line::HALF_DEPTH], [0.0, 1.0]),
            Vertex::new([position_line::HALF_WIDTH, y_position, z_position - position_line::HALF_DEPTH], [1.0, 1.0]),
            Vertex::new([position_line::HALF_WIDTH, y_position, z_position + position_line::HALF_DEPTH], [1.0, 0.0]),
            Vertex::new([-position_line::HALF_WIDTH, y_position, z_position + position_line::HALF_DEPTH], [0.0, 0.0]),
        ];
        framebuffer.draw_quad_textured(
            position_quad,
            &assets.air_hold_position_line,
            clamp,
            BlendMode::Additive,
            [pr, pg, pb, visibility.clamp(0.0, 1.0)],
        );
    }
}

pub(crate) fn paint_air_arrow(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    note: &CompiledNote,
    down: bool,
    direction: Direction,
    inverted: bool,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    animation_time: f64,
) {
    // Exact past-judge clip: `-0.25 < Pg < 0.84` in UMIGURI (`game_pretty.js:9465`),
    // `-0.125 < Pg <= wall_progress` in CHUNITHM (`+50.0` cabinet units in `chusanApp.exe`).
    let air_min = PROGRESS_AIR_MIN;
    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
    if pg <= air_min || pg > wall_progress {
        return;
    }
    let w_lanes = note.width.clamp(1, MAX_NOTE_LANES) as usize;
    let half_width = LANE_WIDTH * w_lanes as f32 * AIR_WIDTH_RATIO[w_lanes] * 0.5;
    let cx = lane_center_x(f64::from(note.lane), f64::from(note.width)) as f32;
    let base_z = (-pg * FIELD_Z_SPAN) as f32;

    // Exact UMIGURI diagonal slant (`177783..177839`):
    // UpRight | DownLeft => +150, UpLeft | DownRight => -150 (DownLeft leans top-right so bottom points down-left).
    let slant_x: f32 = match direction {
        Direction::Left | Direction::UpLeft | Direction::DownRight => -arrow::SLANT,
        Direction::Right | Direction::UpRight | Direction::DownLeft => arrow::SLANT,
        _ => 0.0,
    };
    let is_diag = slant_x.abs() > arrow::DIAGONAL_SLANT_MIN;
    let h_scale = if note.height > 0 { note.height as f32 / arrow::UNSCALED_NOTE_HEIGHT } else { 1.0 };
    let y0 = if is_diag { arrow::DIAGONAL_BASE_Y * h_scale } else { 0.0_f32 };
    let y_span = AIR_BASE_Y as f32 * h_scale;

    // Exact UMIGURI scroll speed (`k.lc` 179036/179045): `o = 2 * t`, `roll = o / (down ? +1.9 : -0.8)`.
    let roll = if down {
        (arrow::ROLL_TIME_SCALE * animation_time as f32 / arrow::DOWN_ROLL_DIVISOR).rem_euclid(1.0)
    } else {
        -(arrow::ROLL_TIME_SCALE * animation_time as f32 / arrow::UP_ROLL_DIVISOR).rem_euclid(1.0)
    };
    // Exact UMIGURI inverted (`Jg === 1`) texture swap (`179045`):
    // (down=false, inv=true) -> air_down_r + air_down_fx_r; (down=true, inv=true) -> air_up_r + air_up_fx_r.
    let (body_texture, effect_texture) = match (down, inverted) {
        (true, false) => (&assets.air_down, &assets.air_down_effect),
        (true, true) => (&assets.air_up_r, &assets.air_up_effect_r),
        (false, false) => (&assets.air_up, &assets.air_up_effect),
        (false, true) => (&assets.air_down_r, &assets.air_down_effect_r),
    };
    let wrap = (WrapMode::MirroredRepeat, WrapMode::Repeat);

    // Exact UMIGURI flat-top/flat-bottom sheared parallelogram (`177783..177839`):
    // Left half `[x_left..x_mid]` and Right half `[x_mid..x_right]`, with UV V-shear creating the 36°->18° chevron (`^`/`v`).
    let x_left = -half_width;
    let x_right = half_width;
    let x_mid = (slant_x / arrow::CENTER_SHIFT_DIVISOR) * x_right * if down && is_diag { -1.0 } else { 1.0 };
    let u_left_center = (x_mid - x_left) / arrow::WIDEST_HALF_WIDTH;
    let u_right_center = (x_right - x_mid) / arrow::WIDEST_HALF_WIDTH;

    let sin_angle = if w_lanes > arrow::STEEP_LANES {
        arrow::STEEP_SINE + (arrow::FLAT_SINE - arrow::STEEP_SINE) * ((w_lanes - arrow::STEEP_LANES) as f32 / arrow::FLATTENING_LANES)
    } else {
        arrow::STEEP_SINE
    };
    let t_shear = sin_angle * x_right / arrow::HEIGHT;
    let b_center = if down { 0.0_f32 } else { 1.0_f32 };
    let b_outer = 1.0 - b_center;

    let bot_opacity = if is_diag { 0.0_f32 } else { 1.0_f32 };
    // 3 vertical strips for smooth `$e` top/bottom alpha fade: [0..0.20], [0.20..0.72], [0.72..1.0].
    let strips: [(f32, f32, f32, f32); 3] = [
        (0.0, arrow::BOTTOM_FADE_END, bot_opacity, 1.0),
        (arrow::BOTTOM_FADE_END, arrow::TOP_FADE_START, 1.0, 1.0),
        (arrow::TOP_FADE_START, 1.0, 1.0, 0.0),
    ];

    let point = |x_relative: f32, v_mesh: f32| -> [f32; 3] {
        let py = y0 + y_span * v_mesh;
        [cx + x_relative + slant_x * v_mesh, py, base_z + slant_j(f64::from(py)) as f32]
    };

    // Pass 1 (Alpha): scrolling `body_texture` chevron + pinstripe tail.
    // Pass 2 (Additive): `effect_texture` colored glow on the exact same mesh, UVs, and `roll`.
    for (texture, blend) in [(body_texture, BlendMode::Alpha), (effect_texture, BlendMode::Additive)] {
        for &(vm0, vm1, a0, a1) in &strips {
            let c0 = [1.0, 1.0, 1.0, a0];
            let c1 = [1.0, 1.0, 1.0, a1];
            let v_out_0 = vm0 - t_shear * b_outer + roll;
            let v_out_1 = vm1 - t_shear * b_outer + roll;
            let v_center_0 = vm0 - t_shear * b_center + roll;
            let v_center_1 = vm1 - t_shear * b_center + roll;

            let left_quad = [
                Vertex::with_color(point(x_left, vm1), [0.0, v_out_1], c1),
                Vertex::with_color(point(x_mid, vm1), [u_left_center, v_center_1], c1),
                Vertex::with_color(point(x_mid, vm0), [u_left_center, v_center_0], c0),
                Vertex::with_color(point(x_left, vm0), [0.0, v_out_0], c0),
            ];
            let right_quad = [
                Vertex::with_color(point(x_mid, vm1), [u_right_center, v_center_1], c1),
                Vertex::with_color(point(x_right, vm1), [0.0, v_out_1], c1),
                Vertex::with_color(point(x_right, vm0), [0.0, v_out_0], c0),
                Vertex::with_color(point(x_mid, vm0), [u_right_center, v_center_0], c0),
            ];
            framebuffer.draw_quad_textured(left_quad, texture, wrap, blend, [1.0; 4]);
            framebuffer.draw_quad_textured(right_quad, texture, wrap, blend, [1.0; 4]);
        }
    }
}
