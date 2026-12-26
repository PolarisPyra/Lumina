//! Ground notes: caps and HOLD/SLIDE bodies.

use chunithm_fumen::playback::{CompiledChart, CompiledNote, PlayNoteKind, split_path_segment_at_judge};
use chunithm_play::{PlaySession, sustain_state};
use chunithm_acroarts::paint_svo_model_at;
use crate::assets::note_models::{ChunithmNoteModels, WIDEST_NOTE_LANES, cap_sprite};
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::field::{CHUNITHM_FIELD_Z_NEAR, CHUNITHM_FIELD_Z_SPAN, PLAYFIELD_UNITS_PER_CABINET_UNIT, chunithm_note_z_clip};
use crate::scroll_range::CHUNITHM_PROGRESS_AIR_MIN;
use lumina_graphics::camera::{lane_center_x, lane_left_x};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture, Vertex};

pub(crate) const NOTE_HALF_Z: f32 = 54.0;
/// Height of a note cap over the field, in playfield units.
const CAP_HEIGHT: f32 = 0.8;

/// Smallest raw span duration (`1e-5` 60 fps frames in `0x00c46f10`) a relay span is divided by for its texture V.
const SMALLEST_SPAN_SECONDS: f64 = 1e-5 / 60.0;

/// Brightness of a missed HOLD/SLIDE body, of 255 (`0.4`).
const MISSED_BODY_BRIGHTNESS: f32 = 102.0_f32;

/// Brightness pulse of a held HOLD/SLIDE body (`1.25..1.75`).
mod held_body_pulse {
    pub(super) const PER_SECOND: f32 = 3.0;
    /// Middle of the pulse.
    pub(super) const BRIGHTNESS: f32 = 1.5;
    pub(super) const AMPLITUDE: f32 = 0.25;
}

/// `JointHold::update` (`0x00c468a0`) cabinet-space constants.
mod hold_joint {
    pub(super) const JUDGE_Z: f64 = -65.0;
    pub(super) const PROGRESS_Z_SPAN: f64 = 400.0;
    pub(super) const FAR_CLAMP_Z: f64 = -600.0;
    pub(super) const NEAR_CLAMP_Z: f64 = 50.0;
    pub(super) const EPSILON: f64 = 1e-6;
    pub(super) const FRAMES_PER_SECOND: f64 = 60.0;
}

/// Shortest path segment duration a texture V is divided by.
const SHORTEST_SEGMENT_SECONDS: f64 = 1e-9;

/// Body pieces spanning no more scroll progress than this are not drawn.
const SMALLEST_PIECE_PROGRESS: f64 = 1e-6;

/// The three strips across a SLIDE body.
mod slide_body {
    pub(super) const STRIP_COUNT: usize = 3;
    pub(super) const INNER_LEFT_U: f32 = 0.15;
    pub(super) const INNER_RIGHT_U: f32 = 0.85;
    /// Half width of the middle strip relative to the body.
    pub(super) const INNER_HALF_WIDTH_RATIO: f32 = 0.7;
}

/// Half width of the SLIDE centre line (`chu_notes_slide_line_v10.dds`), in playfield units.
const SLIDE_LINE_HALF_WIDTH: f32 = 32.0;

/// Alpha of `chu_notes_slidejoint_effect_v10.dds` on a held SLIDE, of 255.
const HELD_SLIDE_EFFECT_ALPHA: f32 = 32.0;

/// Drawing order of the note caps, lowest first.
mod cap_layer {
    pub(super) const HOLD_END: u8 = 0;
    pub(super) const SLIDE_RELAY: u8 = 1;
    /// End of a HOLD or SLIDE with an AIR note on it.
    pub(super) const AIR_END: u8 = 2;
    pub(super) const LONG_START: u8 = 3;
    pub(super) const TAP_AND_FLICK: u8 = 5;
    pub(super) const EXTAP: u8 = 6;
    pub(super) const DAMAGE: u8 = 7;
}

/// The flat three-slice cap drawn when a note model is missing.
mod fallback_cap {
    /// Width of each end slice relative to the note.
    pub(super) const END_WIDTH_RATIO: f32 = 0.25;
    /// Upper limit of an end slice, in playfield units.
    pub(super) const WIDEST_END: f32 = 48.0;
    pub(super) const LEFT_END_U: f32 = 0.25_f32;
    pub(super) const RIGHT_END_U: f32 = 0.75_f32;
    /// Slices no wider than this (playfield units) are not drawn.
    pub(super) const NARROWEST_SLICE: f32 = 0.1;
}

/// Computes the horizontal world-space scale (`sx`) for a CHUNITHM note `.svo` mesh, matching
/// `chusanApp.exe:0xb55490` / `0xb55500`: `scale.x = note_width / ModelTableRecord.base_width`
/// multiplied by Lumina's `16.0` cabinet-to-world factor.
///
/// Retail CHUNITHM `.svo` note meshes are authored in bucketed widths (`05==06`, `07==08`,
/// `09..16==16`, and `ntt_slideend` in `{1..6, 8, 10, 12, 14, 16}`), so scaling by `base_width`
/// keeps every 1..16-lane note strictly inside its lane boundaries.
#[inline]
pub(crate) fn chunithm_note_scale_x(width: f64, base_width: u32) -> f32 {
    if base_width > 0 {
        PLAYFIELD_UNITS_PER_CABINET_UNIT * (width as f32 / base_width as f32)
    } else {
        PLAYFIELD_UNITS_PER_CABINET_UNIT
    }
}

#[derive(Clone, Copy)]
enum TapSprite {
    HoldEnd,
    SlideRelay,
    AirEnd,
    HoldStart,
    SlideStart,
    Tap,
    Flick,
    ExTap,
    Damage,
}

pub(crate) fn paint_ground_long_body(
    framebuffer: &mut Framebuffer,
    playfield: &ChunithmPlayfieldTexture,
    chart: &CompiledChart,
    note: &CompiledNote,
    long_state: u8,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    animation_time: f64,
) {
    if note.path.len() < 2 {
        return;
    }
    let is_slide = note.kind == PlayNoteKind::Slide;
    let active = long_state == sustain_state::HELD;
    let missed = long_state == sustain_state::RELEASED || long_state == sustain_state::MISSED;
    if !(active || long_state == sustain_state::PENDING || missed) {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Exact `chusanApp.exe` `JointHold` (`0x00c3fa35..0xc462c8`) & `JointSlide`
    // (`0x00c3fb78..0xc48660`):
    // - Mesh 0 (`chu_notes_{hold,slide}joint_v10.dds`): `BlendMode::Additive` (mode 4),
    //   `WrapMode::Clamp` U/V, per-relay-span `V ∈ [0.0, 1.0]` proportional to raw time
    //   `|t_b - t_a|` (`0x00c46f10`), normal/active RGBA `(1,1,1,1)` or missed `(0.4,0.4,0.4,1)`,
    //   active brightness pulse `1.5 + 0.25 * sin(2π * fract(animation_time * 3.0))`
    //   (`1.25..1.75`), and 3-strip X subdivision `[-hw, -0.7*hw, +0.7*hw, +hw]`
    //   (`U = 0, 0.15, 0.85, 1.0`) for Slide.
    // - Mesh 1 (`chu_notes_slide_line_v10.dds`, skipped if `note.no_line`): `BlendMode::Alpha`
    //   (mode 3), `hw = 32.0`, `U ∈ [0, 1]`, `V = span V`, `[1; 4]`.
    // - Mesh 2 (`chu_notes_slidejoint_effect_v10.dds`, active only): `BlendMode::Alpha`
    //   (mode 3), full width, `U ∈ [0, 1]`, `V = span V`, `[1, 1, 1, 32/255]`.
    let Some(background_texture) = (if is_slide { playfield.slide_joint.as_ref() } else { playfield.hold_joint.as_ref() }) else {
        return;
    };

    let base_rgb = if missed { MISSED_BODY_BRIGHTNESS / 255.0 } else { 1.0_f32 };
    let pulse = if active {
        let phase = (animation_time as f32 * held_body_pulse::PER_SECOND).fract();
        held_body_pulse::BRIGHTNESS + held_body_pulse::AMPLITUDE * (phase * std::f32::consts::TAU).sin()
    } else {
        1.0_f32
    };
    let background_tint = [base_rgb * pulse, base_rgb * pulse, base_rgb * pulse, 1.0];

    if !is_slide {
        paint_hold_body(
            framebuffer,
            background_texture,
            chart,
            note,
            active,
            visual_time,
            high_division,
            wall_progress,
            background_tint,
        );
        return;
    }

    let segment_count = note.path.len() - 1;
    let mut segment_uvs: Vec<(f64, f64)> = vec![(0.0, 1.0); segment_count];
    let mut span_start = 0usize;
    for segment_index in 0..segment_count {
        let is_span_end = segment_index + 1 == segment_count || note.path[segment_index + 1].is_action_or_relay;
        if is_span_end {
            let mut total_dt = 0.0_f64;
            for k in span_start..=segment_index {
                total_dt += (note.path[k + 1].time - note.path[k].time).abs();
            }
            let inverse_total = 1.0 / total_dt.max(SMALLEST_SPAN_SECONDS);
            let mut cumulative = 0.0_f64;
            for (offset, uv_slot) in segment_uvs[span_start..=segment_index].iter_mut().enumerate() {
                let k = span_start + offset;
                let v0 = (cumulative * inverse_total).clamp(0.0, 1.0);
                cumulative += (note.path[k + 1].time - note.path[k].time).abs();
                let v1 = (cumulative * inverse_total).clamp(0.0, 1.0);
                *uv_slot = (v0, v1);
            }
            span_start = segment_index + 1;
        }
    }

    // Near clip is the exe's joint Z clamp `Z_cab = +50.0` (`0x0195a93c`) in every state,
    // i.e. the same plane as air ribbons (`CHUNITHM_PROGRESS_AIR_MIN`), not the deck edge.
    let clip_low = CHUNITHM_PROGRESS_AIR_MIN;
    let clip_high = wall_progress;

    for (segment_index, segment) in note.path.windows(2).enumerate().rev() {
        let a = segment[0];
        let b = segment[1];
        let (segment_v0, segment_v1) = segment_uvs[segment_index];
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, 0.0, 0.0, visual_time, high_division);
        let delta_time_segment = (b.time - a.time).max(SHORTEST_SEGMENT_SECONDS);
        for piece in pieces[..count].iter().rev() {
            // `JointSlide::update` (`0x00c46f10`, `0x00c47481..0x00c474ab`): while held, only
            // pieces already in the raw past (`raw1 < 1e-6`) are hidden.
            if active && piece.t1 <= visual_time {
                continue;
            }
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= clip_low && pg1 <= clip_low) || (pg0 >= clip_high && pg1 >= clip_high) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut v0 = segment_v0 + (segment_v1 - segment_v0) * ((piece.t0 - a.time) / delta_time_segment).clamp(0.0, 1.0);
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut v1 = segment_v0 + (segment_v1 - segment_v0) * ((piece.t1 - a.time) / delta_time_segment).clamp(0.0, 1.0);

            if pg0 < clip_low && pg1 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                v0 += (v1 - v0) * t;
                pg0 = clip_low;
            } else if pg1 < clip_low && pg0 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                v1 = v0 + (v1 - v0) * t;
                pg1 = clip_low;
            }
            if pg1 > clip_high && pg0 < clip_high {
                let t = (clip_high - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                v1 = v0 + (v1 - v0) * t;
                pg1 = clip_high;
            } else if pg0 > clip_high && pg1 < clip_high {
                let t = (clip_high - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                v0 += (v1 - v0) * t;
                pg0 = clip_high;
            }
            if (pg1 - pg0).abs() <= SMALLEST_PIECE_PROGRESS {
                continue;
            }

            let z0 = (-pg0 * CHUNITHM_FIELD_Z_SPAN) as f32;
            let z1 = (-pg1 * CHUNITHM_FIELD_Z_SPAN) as f32;
            let x0_l = lane_left_x(l0) as f32;
            let x0_r = lane_left_x(l0 + w0) as f32;
            let x1_l = lane_left_x(l1) as f32;
            let x1_r = lane_left_x(l1 + w1) as f32;
            let bv0 = v0 as f32;
            let bv1 = v1 as f32;

            let us: [f32; 4] = [0.0, slide_body::INNER_LEFT_U, slide_body::INNER_RIGHT_U, 1.0];
            let c0 = f32::midpoint(x0_l, x0_r);
            let c1 = f32::midpoint(x1_l, x1_r);
            let half_width0 = (x0_r - x0_l) * 0.5;
            let half_width1 = (x1_r - x1_l) * 0.5;
            let x0_points = [x0_l, c0 - half_width0 * slide_body::INNER_HALF_WIDTH_RATIO, c0 + half_width0 * slide_body::INNER_HALF_WIDTH_RATIO, x0_r];
            let x1_points = [x1_l, c1 - half_width1 * slide_body::INNER_HALF_WIDTH_RATIO, c1 + half_width1 * slide_body::INNER_HALF_WIDTH_RATIO, x1_r];
            for s in 0..slide_body::STRIP_COUNT {
                let strip = [
                    Vertex::new([x1_points[s], 0.0, z1], [us[s], bv1]),
                    Vertex::new([x1_points[s + 1], 0.0, z1], [us[s + 1], bv1]),
                    Vertex::new([x0_points[s + 1], 0.0, z0], [us[s + 1], bv0]),
                    Vertex::new([x0_points[s], 0.0, z0], [us[s], bv0]),
                ];
                framebuffer.draw_quad_textured(strip, background_texture, clamp, BlendMode::Additive, background_tint);
            }
            if !note.no_line
                && let Some(line_texture) = playfield.slide_line.as_ref()
            {
                let lquad = [
                    Vertex::new([c1 - SLIDE_LINE_HALF_WIDTH, 0.0, z1], [0.0, bv1]),
                    Vertex::new([c1 + SLIDE_LINE_HALF_WIDTH, 0.0, z1], [1.0, bv1]),
                    Vertex::new([c0 + SLIDE_LINE_HALF_WIDTH, 0.0, z0], [1.0, bv0]),
                    Vertex::new([c0 - SLIDE_LINE_HALF_WIDTH, 0.0, z0], [0.0, bv0]),
                ];
                framebuffer.draw_quad_textured(lquad, line_texture, clamp, BlendMode::Alpha, [1.0; 4]);
            }
            if active
                && let Some(effect_texture) = playfield.slide_joint_effect.as_ref()
            {
                let ease_quad = [
                    Vertex::new([x1_l, 0.0, z1], [0.0, bv1]),
                    Vertex::new([x1_r, 0.0, z1], [1.0, bv1]),
                    Vertex::new([x0_r, 0.0, z0], [1.0, bv0]),
                    Vertex::new([x0_l, 0.0, z0], [0.0, bv0]),
                ];
                framebuffer.draw_quad_textured(
                    ease_quad,
                    effect_texture,
                    clamp,
                    BlendMode::Alpha,
                    [1.0, 1.0, 1.0, HELD_SLIDE_EFFECT_ALPHA / 255.0],
                );
            }
        }
    }
}

/// Computes clipped `(pg0, v0, pg1, v1)` for a HOLD body using the exact `chusanApp.exe`
/// `JointHold::update` (`0x00c468a0`) rules:
/// - `v0 = 1.0` at head (deep purple in `chu_notes_holdjoint_v10.dds`) down to `v1 = 0.0` at tail
///   (hot pink/coral), opposite of `JointSlide`.
/// - Clamps cabinet Z to `[-600.0, +50.0]` first to match the exe's UV proportions, then applies
///   the straddle override (`z0 = -65.0`, `v0 = tail_raw / (tail_raw - head_raw)`) when straddling
///   and either held or with `z_tail >= -65.0 - 1e-6`, and finally clips against `wall_progress`.
pub(crate) fn compute_hold_body_span(
    pg_head: f64,
    pg_tail: f64,
    head_raw_seconds: f64,
    tail_raw_seconds: f64,
    active: bool,
    wall_progress: f64,
) -> Option<(f64, f64, f64, f64)> {
    let z_head = -pg_head * hold_joint::PROGRESS_Z_SPAN + hold_joint::JUDGE_Z;
    let z_tail = -pg_tail * hold_joint::PROGRESS_Z_SPAN + hold_joint::JUDGE_Z;
    let head_raw = head_raw_seconds * hold_joint::FRAMES_PER_SECOND;
    let tail_raw = tail_raw_seconds * hold_joint::FRAMES_PER_SECOND;
    let straddling = (head_raw * tail_raw) < hold_joint::EPSILON;
    let tail_at_or_behind_judge = (z_tail - hold_joint::JUDGE_Z) > -hold_joint::EPSILON;
    let z_head_eff = if straddling && tail_at_or_behind_judge { hold_joint::JUDGE_Z } else { z_head };

    if (z_head_eff < hold_joint::FAR_CLAMP_Z && z_tail < hold_joint::FAR_CLAMP_Z)
        || (z_head_eff > hold_joint::NEAR_CLAMP_Z && z_tail > hold_joint::NEAR_CLAMP_Z)
    {
        return None;
    }
    let span = (z_head_eff - z_tail).abs();
    if span < hold_joint::EPSILON {
        return None;
    }

    let mut z0 = z_head.clamp(hold_joint::FAR_CLAMP_Z, hold_joint::NEAR_CLAMP_Z);
    let z1 = z_tail.clamp(hold_joint::FAR_CLAMP_Z, hold_joint::NEAR_CLAMP_Z);
    let mut v0 = 1.0 - (z_head - z0).abs() / span;
    let mut v1 = (z1 - z_tail).abs() / span;

    if straddling && (tail_at_or_behind_judge || active) {
        z0 = hold_joint::JUDGE_Z;
        let duration_frames = tail_raw - head_raw;
        if duration_frames >= hold_joint::EPSILON {
            v0 = tail_raw / duration_frames;
        }
    }

    let mut pg0 = (hold_joint::JUDGE_Z - z0) / hold_joint::PROGRESS_Z_SPAN;
    let mut pg1 = (hold_joint::JUDGE_Z - z1) / hold_joint::PROGRESS_Z_SPAN;
    if pg0 >= wall_progress && pg1 >= wall_progress {
        return None;
    }
    if pg1 > wall_progress && pg0 < wall_progress {
        let t = (wall_progress - pg0) / (pg1 - pg0);
        v1 = v0 + (v1 - v0) * t;
        pg1 = wall_progress;
    } else if pg0 > wall_progress && pg1 < wall_progress {
        let t = (wall_progress - pg0) / (pg1 - pg0);
        v0 += (v1 - v0) * t;
        pg0 = wall_progress;
    }
    if (pg1 - pg0).abs() <= SMALLEST_PIECE_PROGRESS {
        return None;
    }
    Some((pg0, v0, pg1, v1))
}

fn paint_hold_body(
    framebuffer: &mut Framebuffer,
    background_texture: &GpuTexture,
    chart: &CompiledChart,
    note: &CompiledNote,
    active: bool,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    background_tint: [f32; 4],
) {
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    for segment in note.path.windows(2).rev() {
        let a = segment[0];
        let b = segment[1];
        let pg_head = chart.note_progress(a.timeline, a.note_speed, visual_time, a.time, high_division);
        let pg_tail = chart.note_progress(b.timeline, b.note_speed, visual_time, b.time, high_division);
        let Some((pg0, v0, pg1, v1)) = compute_hold_body_span(
            pg_head,
            pg_tail,
            a.time - visual_time,
            b.time - visual_time,
            active,
            wall_progress,
        ) else {
            continue;
        };
        let z0 = (-pg0 * CHUNITHM_FIELD_Z_SPAN) as f32;
        let z1 = (-pg1 * CHUNITHM_FIELD_Z_SPAN) as f32;
        let x0_l = lane_left_x(a.lane) as f32;
        let x0_r = lane_left_x(a.lane + a.width) as f32;
        let x1_l = lane_left_x(b.lane) as f32;
        let x1_r = lane_left_x(b.lane + b.width) as f32;
        let bv0 = v0 as f32;
        let bv1 = v1 as f32;
        let background_quad = [
            Vertex::new([x1_l, 0.0, z1], [0.0, bv1]),
            Vertex::new([x1_r, 0.0, z1], [1.0, bv1]),
            Vertex::new([x0_r, 0.0, z0], [1.0, bv0]),
            Vertex::new([x0_l, 0.0, z0], [0.0, bv0]),
        ];
        framebuffer.draw_quad_textured(background_quad, background_texture, clamp, BlendMode::Additive, background_tint);
    }
}

pub(crate) fn paint_ground_notes(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    playfield: &ChunithmPlayfieldTexture,
    chart: &CompiledChart,
    engine: &PlaySession,
    visible: &[usize],
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    near_progress: f64,
    extap_effect_off: bool,
    animation_time: f32,
) {
    // Collect visible ground caps with exact `k.$l()` layer priority (0..7), width (16..1), and sub-order.
    // Near cull uses the `chusanApp.exe:0x00b53a00` tail (`near_progress`) while `chunithm_note_z_clip`
    // smoothly clips 3D `.svo` cap meshes at the deck near edge (`Z = +240`), preventing premature pop-out
    // and allowing reverse-scrolling caps to approach cleanly from behind the judgment line.
    let progress_min = near_progress;
    let mut caps = std::mem::take(&mut framebuffer.caps_scratch);
    caps.clear();
    for &index in visible {
        let note = &chart.notes[index];
        let note_state = &engine.states[index];
        match note.kind {
            PlayNoteKind::Hold => {
                if note_state.long_state < sustain_state::DONE
                    && let Some(last) = note.path.last()
                {
                    let pg = chart.note_progress(last.timeline, last.note_speed, visual_time, last.time, high_division);
                    if last.has_air_child {
                        if visual_time <= last.time && pg > progress_min && pg <= wall_progress {
                            caps.push((cap_layer::AIR_END, last.width.round() as i32, 0, last.lane, last.width, pg, TapSprite::AirEnd as u8));
                        }
                    } else if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::HOLD_END, last.width.round() as i32, 0, last.lane, last.width, pg, TapSprite::HoldEnd as u8));
                    }
                }
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        let (layer, sub, tap_sprite) = if note.ex_head { (cap_layer::EXTAP, 0, TapSprite::ExTap) } else { (cap_layer::LONG_START, 0, TapSprite::HoldStart) };
                        caps.push((layer, note.width, sub, f64::from(note.lane), f64::from(note.width), pg, tap_sprite as u8));
                    }
                }
            }
            PlayNoteKind::Slide => {
                if note_state.long_state < sustain_state::DONE {
                    for node in note.path.iter().skip(1) {
                        if !node.is_action_or_relay {
                            continue;
                        }
                        // Intermediate relay caps (`!node.is_end`) disappear once passed at the
                        // judgment line; end caps stay visible until `note_state.long_state == 5` (or
                        // `visual_time > node.time` when `has_air_child`), matching `chusanApp.exe`
                        // `SlideNote::update` (`0x00c4b9e0`).
                        if !node.is_end && visual_time > node.time {
                            continue;
                        }
                        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, high_division);
                        if node.has_air_child {
                            if visual_time <= node.time && pg > progress_min && pg <= wall_progress {
                                caps.push((cap_layer::AIR_END, node.width.round() as i32, 0, node.lane, node.width, pg, TapSprite::AirEnd as u8));
                            }
                        } else if pg > progress_min && pg <= wall_progress {
                            caps.push((cap_layer::SLIDE_RELAY, node.width.round() as i32, 0, node.lane, node.width, pg, TapSprite::SlideRelay as u8));
                        }
                    }
                }
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        let (layer, sub, tap_sprite) = if note.ex_head { (cap_layer::EXTAP, 0, TapSprite::ExTap) } else { (cap_layer::LONG_START, 1, TapSprite::SlideStart) };
                        caps.push((layer, note.width, sub, f64::from(note.lane), f64::from(note.width), pg, tap_sprite as u8));
                    }
                }
            }
            PlayNoteKind::Tap => {
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::TAP_AND_FLICK, note.width, 0, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Tap as u8));
                    }
                }
            }
            PlayNoteKind::Flick(_) => {
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::TAP_AND_FLICK, note.width, 1, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Flick as u8));
                    }
                }
            }
            PlayNoteKind::ExTap(_) => {
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::EXTAP, note.width, 0, f64::from(note.lane), f64::from(note.width), pg, TapSprite::ExTap as u8));
                    }
                }
            }
            PlayNoteKind::Damage if note_state.judgment.is_none() => {
                let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                if pg > progress_min && pg <= wall_progress {
                    caps.push((cap_layer::DAMAGE, note.width, 0, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Damage as u8));
                }
            }
            _ => {}
        }
    }

    caps.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)).then_with(|| a.2.cmp(&b.2)));
    for &(_, _, _, lane, width, pg, sp_id) in &caps {
        draw_chunithm_tap_cap(
            framebuffer,
            models,
            playfield,
            lane,
            width,
            pg,
            wall_progress,
            sp_id,
            extap_effect_off,
            animation_time,
        );
    }
    framebuffer.caps_scratch = caps;
}

/// Draws an authentic CHUNITHM 3D `.svo` ground note cap (`ntt_*_{01..16}.svo`) with `.uvc`
/// animation for ExTap shine and Damage electric sparks, falling back to 3-slice DDS if missing.
pub(crate) fn draw_chunithm_tap_cap(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    playfield: &ChunithmPlayfieldTexture,
    lane: f64,
    width: f64,
    pg: f64,
    wall_progress: f64,
    sprite_id: u8,
    extap_effect_off: bool,
    animation_time: f32,
) -> bool {
    let cx = lane_center_x(lane, width) as f32;
    let z = (-pg * CHUNITHM_FIELD_Z_SPAN) as f32;
    let iw = (width.round() as usize).clamp(1, WIDEST_NOTE_LANES);

    let uvc = match sprite_id {
        cap_sprite::EXTAP if !extap_effect_off => models.uvc_extap.as_deref(),
        cap_sprite::DAMAGE.. => models.uvc_damage.as_deref(),
        _ => None,
    };

    let svo_option = if sprite_id == cap_sprite::EXTAP && extap_effect_off {
        models.extap_noeff(iw).or_else(|| models.ground_cap(sprite_id, iw))
    } else {
        models.ground_cap(sprite_id, iw)
    };
    if let Some((svo, base_width)) = svo_option {
        let sx = chunithm_note_scale_x(width, base_width);
        paint_svo_model_at(
            framebuffer,
            svo,
            uvc,
            [cx, CAP_HEIGHT, z],
            [0.0; 3],
            [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT],
            [1.0; 4],
            animation_time,
            Some(chunithm_note_z_clip(wall_progress)),
        );
        return true;
    }

    let texture: Option<&GpuTexture> = match sprite_id {
        cap_sprite::HOLD_END => playfield.hold_end.as_ref().or(playfield.hold.as_ref()),
        cap_sprite::SLIDE_RELAY | cap_sprite::SLIDE_START => playfield.slide.as_ref(),
        cap_sprite::AIR_END => playfield.slide_end.as_ref().or(playfield.hold_end.as_ref()),
        cap_sprite::HOLD_START => playfield.hold.as_ref(),
        cap_sprite::TAP => playfield.tap.as_ref(),
        cap_sprite::FLICK => playfield.flick.as_ref(),
        cap_sprite::EXTAP => playfield.extap.as_ref(),
        _ => playfield.damage.as_ref(),
    };
    let Some(texture) = texture else { return false };
    let z_far_edge = z - NOTE_HALF_Z;
    let z_near_edge = (z + NOTE_HALF_Z).min(CHUNITHM_FIELD_Z_NEAR);
    if z_far_edge >= z_near_edge {
        return false;
    }
    let v_near = ((z_near_edge - z_far_edge) / (2.0 * NOTE_HALF_Z)).clamp(0.0, 1.0);

    let x0 = lane_left_x(lane) as f32;
    let x1 = lane_left_x(lane + width) as f32;
    let total_width = (x1 - x0).max(1.0);
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    let cap_width = (total_width * fallback_cap::END_WIDTH_RATIO).min(fallback_cap::WIDEST_END);
    let slices = [
        (x0, x0 + cap_width, 0.0_f32, fallback_cap::LEFT_END_U),
        (x0 + cap_width, x1 - cap_width, fallback_cap::LEFT_END_U, fallback_cap::RIGHT_END_U),
        (x1 - cap_width, x1, fallback_cap::RIGHT_END_U, 1.0_f32),
    ];
    for (xa, xb, u0, u1) in slices {
        if xb <= xa + fallback_cap::NARROWEST_SLICE {
            continue;
        }
        let quad = [
            Vertex::new([xa, CAP_HEIGHT, z_far_edge], [u0, 0.0]),
            Vertex::new([xb, CAP_HEIGHT, z_far_edge], [u1, 0.0]),
            Vertex::new([xb, CAP_HEIGHT, z_near_edge], [u1, v_near]),
            Vertex::new([xa, CAP_HEIGHT, z_near_edge], [u0, v_near]),
        ];
        framebuffer.draw_quad_textured(quad, texture, clamp, BlendMode::Alpha, [1.0; 4]);
    }
    true
}
