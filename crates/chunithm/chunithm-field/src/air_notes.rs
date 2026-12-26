//! AIR arrows, AIR HOLD and AIR SLIDE.

use chunithm_fumen::model::{DEFAULT_AIR_LONG_HEIGHT, Direction};
use chunithm_fumen::playback::{CompiledChart, CompiledNote, PlayNoteKind, split_path_segment_at_judge};
use chunithm_play::{NoteState, is_air_action_judged, sustain_state};
use chunithm_acroarts::paint_svo_model_at;
use crate::assets::note_models::{ChunithmNoteModels, WIDEST_NOTE_LANES};
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::field::{CHUNITHM_FIELD_Z_SPAN, PLAYFIELD_UNITS_PER_CABINET_UNIT, chunithm_note_z_clip};
use crate::ground_notes::chunithm_note_scale_x;
use crate::scroll_range::{CHUNITHM_PROGRESS_AIR_MIN, CHUNITHM_PROGRESS_MIN};
use lumina_graphics::camera::{chunithm_air_crush_bar_y, chunithm_air_height_to_y, lane_center_x};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, Vertex};
/// Ground shadow of an AIR SLIDE.
mod slide_shadow {
    /// Of 255.
    pub(super) const ALPHA: f32 = 64.0_f32;
    pub(super) const PLAYFIELD_UNITS_PER_CABINET_UNIT: f64 = 16.0;
    /// Share of [`WIDTH_RATIO_RANGE`] lost per cabinet unit of height, about `1 / 15.574`.
    pub(super) const NARROWING_PER_CABINET_UNIT: f32 = 0.064_209_6;
    /// What the ratio of shadow width to note width loses from the ground up.
    pub(super) const WIDTH_RATIO_RANGE: f32 = 0.1;
    pub(super) const SMALLEST_WIDTH_RATIO: f32 = 0.65;
}

/// Ribbon pieces spanning no more scroll progress than this are not drawn.
const SMALLEST_PIECE_PROGRESS: f64 = 1e-6;

/// Width of a lane in playfield units, [`lumina_graphics::camera::FIELD_LANE_WIDTH`] in `f32`.
const LANE_WIDTH: f32 = 64.0;

/// Half width of the centre line and of the ground post, `1.96` cabinet units.
const CENTRE_LINE_HALF_WIDTH: f32 = 31.36_f32;

/// Alpha of the ground post of a missed AIR SLIDE, of 255 (`0x00c40fb1`).
const MISSED_POST_ALPHA: f32 = 128.0_f32;

/// Ground posts no taller than this (playfield units) are not drawn.
const SHORTEST_POST_HEIGHT: f32 = 1e-4;

const MISSED_CENTRE_LINE_ALPHA: f32 = 0.5_f32;

/// Vertex alpha of the AIR HOLD and AIR SLIDE roof, of 255 (`chusanApp.exe:0x00c40f87..0x00c40fe7`).
mod roof_alpha {
    pub(super) const HELD: f32 = 80.0_f32;
    pub(super) const MISSED: f32 = 3.0_f32;
    /// Not judged yet.
    pub(super) const PENDING: f32 = 27.0_f32;
}

/// Roofs at or below this alpha are not drawn.
const SMALLEST_VISIBLE_ROOF_ALPHA: f32 = 0.01;

/// `chusanApp.exe:0x00c40f87`: AirHold/AirSlide roof width relative to the note.
const ROOF_WIDTH_RATIO: f32 = 0.75_f32;

/// Playfield height at which an AIR arrow model has Y scale 1.
const ARROW_MODEL_HEIGHT: f32 = 15.574;

/// AIR arrows at or below this Y scale are not drawn.
const SMALLEST_ARROW_SCALE: f32 = 1e-4;

/// Playfield height at which the `ntt_ahsdw` shadow walls have Y scale 1.
const SHADOW_MODEL_HEIGHT: f32 = 15.724;

const SMALLEST_SHADOW_SCALE: f32 = 0.01;

pub(crate) fn paint_air_slide_shadows(
    framebuffer: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTexture,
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
    let clip_low = CHUNITHM_PROGRESS_MIN;
    let Some(texture) = playfield.field_joint.as_ref() else {
        return;
    };
    let tint = [1.0, 1.0, 1.0, slide_shadow::ALPHA / 255.0];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    for segment in note.path.windows(2).rev() {
        let a = segment[0];
        let b = segment[1];
        let y_a = chunithm_air_height_to_y(a.height);
        let y_b = chunithm_air_height_to_y(b.height);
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
            if (pg1 - pg0).abs() <= SMALLEST_PIECE_PROGRESS {
                continue;
            }
            let c0 = lane_center_x(l0, w0) as f32;
            let c1 = lane_center_x(l1, w1) as f32;
            // Exact `chusanApp.exe:0x00c4139d..0x00c413ed` height-tapered ground shadow ratio:
            // `0.75` at `y_cab <= 0`, linearly down to `0.65` at `y_cab >= 15.574`.
            let ratio = |y_luminance: f64| -> f32 {
                let y_cabinet = (y_luminance / slide_shadow::PLAYFIELD_UNITS_PER_CABINET_UNIT) as f32;
                (1.0 - y_cabinet * slide_shadow::NARROWING_PER_CABINET_UNIT).clamp(0.0, 1.0) * slide_shadow::WIDTH_RATIO_RANGE + slide_shadow::SMALLEST_WIDTH_RATIO
            };
            let half_width0 = (w0 as f32 * LANE_WIDTH * ratio(y0)) * 0.5;
            let half_width1 = (w1 as f32 * LANE_WIDTH * ratio(y1)) * 0.5;
            let squared = [
                Vertex::new([c1 - half_width1, 0.0, (-pg1 * CHUNITHM_FIELD_Z_SPAN) as f32], [0.0, 0.0]),
                Vertex::new([c1 + half_width1, 0.0, (-pg1 * CHUNITHM_FIELD_Z_SPAN) as f32], [1.0, 0.0]),
                Vertex::new([c0 + half_width0, 0.0, (-pg0 * CHUNITHM_FIELD_Z_SPAN) as f32], [1.0, 1.0]),
                Vertex::new([c0 - half_width0, 0.0, (-pg0 * CHUNITHM_FIELD_Z_SPAN) as f32], [0.0, 1.0]),
            ];
            framebuffer.draw_quad_textured(squared, texture, clamp, BlendMode::Alpha, tint);
        }
    }
}

pub(crate) fn paint_air_action_ground(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    chart: &CompiledChart,
    note: &CompiledNote,
    note_state: &NoteState,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    near_progress: f64,
    animation_time: f64,
) {
    let progress_min = near_progress;

    for node in note.path.iter().skip(1).rev() {
        if !node.is_action_or_relay || node.hidden_tail || is_air_action_judged(note, note_state, node) {
            continue;
        }
        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, high_division);
        if pg <= progress_min || pg > wall_progress {
            continue;
        }
        draw_chunithm_air_action_shadow(
            framebuffer,
            models,
            node.lane,
            node.width,
            node.height,
            pg,
            wall_progress,
            animation_time as f32,
        );
    }
}

pub(crate) fn paint_air_long_post(
    framebuffer: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTexture,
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
    let Some(center_texture) = (if inverted { playfield.airhold_line_pink.as_ref() } else { playfield.airhold_line.as_ref() }) else {
        return;
    };
    let line_half_width = CENTRE_LINE_HALF_WIDTH;
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Ground post (`k.uc`, `J.$o`, `txAirHoldCenter/R` or CHUNITHM `ntt_ahline*.dds`, Alpha only):
    // ALWAYS at head `(first.lane, first.width, transZ = -(Pg|Og)*CHUNITHM_FIELD_Z_SPAN)`.
    // - CHUNITHM AirHold (`0x00c5f4fe`) draws the standalone `ntt_ahline` SVO model at alpha `1.0`.
    // - CHUNITHM AirSlide (`JointAirSlide::update`, `0x00c40131..0x00c402bc`, `type == 8` Segment 0)
    //   prepends a vertical Layer 2 (`ntt_ahline*.dds`) quad of half-width `1.96` (`31.36` Lumina
    //   units) from `y0 = 0.0` (ground; `NoteBase::offset_y` `+0xa0` is only ever non-zero under
    //   unused `HeavenHoldNote`/`HHD`) to the head height, using alpha `0xff` when unjudged/active
    //   and `0x80` when missed (`0x00c40fb1`, `long_state == 3`).
    // - In CHUNITHM (`JointAirSlide` `0x00c4076e`), near clip is `Z_cab = +50.0` (`CHUNITHM_PROGRESS_AIR_MIN`).
    let missed = long_state == sustain_state::RELEASED || long_state == sustain_state::MISSED;
    let post_alpha = if is_slide && missed {
        MISSED_POST_ALPHA / 255.0
    } else {
        1.0_f32
    };
    let post_min = CHUNITHM_PROGRESS_AIR_MIN;
    let pg = chart.note_progress(first.timeline, first.note_speed, visual_time, first.time, high_division);
    if pg > post_min && pg <= wall_progress {
        let y_top = chunithm_air_height_to_y(first.height) as f32;
        if y_top <= SHORTEST_POST_HEIGHT {
            return;
        }
        let cx = lane_center_x(first.lane, first.width) as f32;
        let z = (-pg * CHUNITHM_FIELD_Z_SPAN) as f32;
        let z_top = z;
        let post = [
            Vertex::new([cx - line_half_width, y_top, z_top], [0.0, 0.0]),
            Vertex::new([cx + line_half_width, y_top, z_top], [1.0, 0.0]),
            Vertex::new([cx + line_half_width, 0.0, z], [1.0, 1.0]),
            Vertex::new([cx - line_half_width, 0.0, z], [0.0, 1.0]),
        ];
        framebuffer.draw_quad_textured(post, center_texture, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, post_alpha]);
    }
}

pub(crate) fn paint_air_long_body(
    framebuffer: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTexture,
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
    // Exact `chusanApp.exe` `AirSlideNote::update` (`0x00c641b6..0x00c641d9`) & `AirHoldNote`:
    // `HELD` -> active (`roof_alpha = 80/255`), `RELEASED | MISSED` -> missed (`roof_alpha = 3/255`,
    // center line `0.5`, post `128/255`), `PENDING` -> unjudged (`roof_alpha = 27/255`).
    let active = long_state == sustain_state::HELD;
    let missed = long_state == sustain_state::RELEASED || long_state == sustain_state::MISSED;
    let center_a = if missed { MISSED_CENTRE_LINE_ALPHA } else { 1.0 };

    let Some(cover_texture) = (if inverted { playfield.airhold_roof_pink.as_ref() } else { playfield.airhold_roof.as_ref() }) else {
        return;
    };
    let Some(center_texture) = (if inverted { playfield.airhold_line_pink.as_ref() } else { playfield.airhold_line.as_ref() }) else {
        return;
    };
    let line_half_width = CENTRE_LINE_HALF_WIDTH;
    let cover_blend = BlendMode::Alpha;
    // Exact `chusanApp.exe:0x00c40f87..0x00c40fe7` AirHold/AirSlide roof vertex alpha:
    // active `0x50/255`, unjudged `0x1b/255`, missed `0x03/255`.
    let cover_alpha = if active {
        roof_alpha::HELD / 255.0
    } else if missed {
        roof_alpha::MISSED / 255.0
    } else {
        roof_alpha::PENDING / 255.0
    };
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let repeat = (WrapMode::Repeat, WrapMode::Repeat);
    let clip_high = wall_progress;
    // Exact `chusanApp.exe:0x00c4076e..0x00c409d5` (`JointAirSlide::update`): splits straddling
    // segments at `Z_judge = -65.0` (`pg = 0.0`) and KEEPS BOTH PIECES clipped to `[-600.0, +50.0]`
    // cabinet (`[CHUNITHM_PROGRESS_AIR_MIN, wall_progress]`), so active AirHold/AirSlide ribbons continue seamlessly
    // past the green Air Judgment Line down toward the gold ground judge line & camera near plane.
    let clip_low = CHUNITHM_PROGRESS_AIR_MIN;

    // 3D ribbon segments (`k._c` / `chusanApp.exe:0x00c3ffa0`), split at `t = visual_time` (`pg = 0`)
    // and iterated far-to-near so `SFL` speed discontinuities bend cleanly at the judgment plane.
    for (segment_index, segment) in note.path.windows(2).enumerate().rev() {
        let a = segment[0];
        let b = segment[1];
        let y_a = chunithm_air_height_to_y(a.height);
        let y_b = chunithm_air_height_to_y(b.height);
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
            if (pg1 - pg0).abs() <= SMALLEST_PIECE_PROGRESS {
                continue;
            }

            let z0 = (-pg0 * CHUNITHM_FIELD_Z_SPAN) as f32;
            let z1 = (-pg1 * CHUNITHM_FIELD_Z_SPAN) as f32;
            let c0 = lane_center_x(l0, w0) as f32;
            let c1 = lane_center_x(l1, w1) as f32;

            let draw_cover = |framebuffer: &mut Framebuffer| {
                if cover_alpha <= SMALLEST_VISIBLE_ROOF_ALPHA {
                    return;
                }
                let cover_half_width = |w: f64| -> f32 { (w as f32 * LANE_WIDTH * ROOF_WIDTH_RATIO) * 0.5 };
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

            // Cover first, then center, so the glowing center beam stays crisp on top.
            draw_cover(framebuffer);
            draw_center(framebuffer);
        }
    }
}

pub(crate) fn paint_air_action_boxes(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    chart: &CompiledChart,
    note: &CompiledNote,
    note_state: &NoteState,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    animation_time: f64,
) {
    let progress_min = CHUNITHM_PROGRESS_AIR_MIN;
    for node in note.path.iter().skip(1).rev() {
        if !node.is_action_or_relay || node.hidden_tail || is_air_action_judged(note, note_state, node) {
            continue;
        }
        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, high_division);
        if pg <= progress_min || pg > wall_progress {
            continue;
        }
        draw_chunithm_air_action(
            framebuffer,
            models,
            node.lane,
            node.width,
            node.height,
            pg,
            wall_progress,
            animation_time as f32,
        );
    }
}

pub(crate) fn paint_air_arrow(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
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
    let air_min = CHUNITHM_PROGRESS_AIR_MIN;
    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
    if pg <= air_min || pg > wall_progress {
        return;
    }
    draw_chunithm_air_arrow(
        framebuffer,
        models,
        f64::from(note.lane),
        f64::from(note.width),
        note.height,
        pg,
        wall_progress,
        down,
        direction,
        inverted,
        animation_time as f32,
    );
}

/// Exact `chusanApp.exe` AIR arrow Y scale at Lumina's `16x` playfield scale:
/// - Standalone `AirNote` (`0x00c5b573`) and `AirHoldNote` (`0x00c61073`): `1.0` (`16.0`).
/// - `AirSlideNote` (`0x00c6515c..0x00c65185`): `height_to_y(h0) * 0.06420958` (`1 / 15.574`) with no clamp.
pub(crate) fn chunithm_air_arrow_scale_y(height: i32) -> f32 {
    let air_y = chunithm_air_height_to_y(if height > 0 { height } else { DEFAULT_AIR_LONG_HEIGHT }) as f32;
    (air_y / ARROW_MODEL_HEIGHT).max(0.0)
}

/// Draws an authentic CHUNITHM 3D `.svo` Air arrow (`ntt_airup/airdw/airuptilt/airdwtilt_{01..16}.svo`)
/// with `.uvc` animated glow.
pub(crate) fn draw_chunithm_air_arrow(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    wall_progress: f64,
    down: bool,
    direction: Direction,
    inverted: bool,
    animation_time: f32,
) -> bool {
    let sy = chunithm_air_arrow_scale_y(height);
    if sy <= SMALLEST_ARROW_SCALE {
        // `h0 <= 1.0` (`height <= 16`) produces `scale_y = 0` in `chusanApp.exe:0x00c6515c..0x00c65185`.
        return true;
    }
    let iw = (width.round() as usize).clamp(1, WIDEST_NOTE_LANES);
    let is_tilt = matches!(
        direction,
        Direction::Left
            | Direction::Right
            | Direction::UpLeft
            | Direction::UpRight
            | Direction::DownLeft
            | Direction::DownRight
    );
    let Some((svo, base_width)) = models.air_arrow(down, is_tilt, inverted, iw) else {
        return false;
    };

    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHUNITHM_FIELD_Z_SPAN) as f32;
    // `ntt_airuptilt` leans toward `+X` (right); mirror X for left-leaning arrows.
    let mirror_x = matches!(direction, Direction::Left | Direction::UpLeft | Direction::DownRight);
    let sx = chunithm_note_scale_x(width, base_width) * if mirror_x { -1.0 } else { 1.0 };
    paint_svo_model_at(
        framebuffer,
        svo,
        models.uvc_airup.as_deref(),
        [cx, 0.0, z],
        [0.0; 3],
        [sx, sy, PLAYFIELD_UNITS_PER_CABINET_UNIT],
        [1.0; 4],
        animation_time,
        Some(chunithm_note_z_clip(wall_progress)),
    );
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` AirAction ground shadow & vertical purple ladder
/// (`ntt_ahsdw_{01..16}.svo` + `ntt_ahsdw.uvc`).
pub(crate) fn draw_chunithm_air_action_shadow(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    wall_progress: f64,
    animation_time: f32,
) -> bool {
    let iw = (width.round() as usize).clamp(1, WIDEST_NOTE_LANES);
    let Some((svo, base_width)) = models.air_action_shadow(iw) else {
        return false;
    };
    let cx = lane_center_x(lane, width) as f32;
    // AirSlide node models (`chusanApp.exe:0x00c6572a`, `0x00c65789`): both sit at
    // `y = (h - 1) * 3.8935 + 0.15`, and the shadow walls are scaled by `y * 0.063597` (`1 / 15.724`).
    let y = chunithm_air_crush_bar_y(height) as f32;
    let z = (-pg * CHUNITHM_FIELD_Z_SPAN) as f32;
    let sx = chunithm_note_scale_x(width, base_width);
    let sy = (y / SHADOW_MODEL_HEIGHT).max(SMALLEST_SHADOW_SCALE);
    paint_svo_model_at(
        framebuffer,
        svo,
        models.uvc_ahsdw.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, sy, PLAYFIELD_UNITS_PER_CABINET_UNIT],
        [1.0; 4],
        animation_time,
        Some(chunithm_note_z_clip(wall_progress)),
    );
    true
}

/// Draws an authentic CHUNITHM 3D `.svo` AirAction step (`ntt_ahact_{01..16}.svo`).
pub(crate) fn draw_chunithm_air_action(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    wall_progress: f64,
    animation_time: f32,
) -> bool {
    let iw = (width.round() as usize).clamp(1, WIDEST_NOTE_LANES);
    let Some((svo, base_width)) = models.air_action(iw) else {
        return false;
    };
    let cx = lane_center_x(lane, width) as f32;
    let y = chunithm_air_crush_bar_y(height) as f32;
    let z = (-pg * CHUNITHM_FIELD_Z_SPAN) as f32;
    let sx = chunithm_note_scale_x(width, base_width);
    paint_svo_model_at(
        framebuffer,
        svo,
        models.uvc_ahact.as_deref(),
        [cx, y, z],
        [0.0; 3],
        [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT],
        [1.0; 4],
        animation_time,
        Some(chunithm_note_z_clip(wall_progress)),
    );
    true
}
