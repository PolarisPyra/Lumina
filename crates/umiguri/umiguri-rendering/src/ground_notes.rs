//! Ground notes: caps, HOLD/SLIDE bodies and idle effects.

use chunithm_charting::playback::{CompiledChart, CompiledNote, PlayNoteKind, split_path_segment_at_judge};
use chunithm_gameplay::GameEngine;
use crate::assets::UmiguriAssets;
use crate::long_state;
use crate::scroll_range::PROGRESS_MIN;
use lumina_graphics::camera::{FIELD_LANE_WIDTH, FIELD_Z_SPAN, lane_left_x, slant_j};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture, Vertex};
use std::f32::consts::PI;

/// Ground note Z thickness (`R0 = 108.56`, half = `54.28`).
pub(crate) const NOTE_HALF_Z: f32 = 54.28;

/// UMIGURI width bucket table (`ni`, line 177629): maps lane width `1..=16` to `{1,2,3,4,6,8,16}`.
pub(crate) const WIDTH_BUCKET: [u8; 17] = [0, 1, 2, 3, 4, 6, 6, 8, 8, 8, 8, 16, 16, 16, 16, 16, 16];

/// Widest note, in lanes.
pub(crate) const MAX_NOTE_LANES: i32 = 16;

// Size of `txTap.dds` and height of its sprites, in texels.
const TAP_ATLAS_WIDTH: f32 = 2048.0;
const TAP_ATLAS_HEIGHT: f32 = 1024.0;
const TAP_SPRITE_HEIGHT: f32 = 64.0;

/// Rows left out at the top of every `txTap.dds` sprite.
const TAP_SPRITE_SKIPPED_ROWS: f32 = 1.0;

/// Opacity of a HOLD or SLIDE body that is released or missed.
const MISSED_BODY_OPACITY: f32 = 0.375_f32;

/// Shortest duration used to spread the body texture over a long note.
const MIN_DURATION_SECONDS: f64 = 1e-4;

/// Path pieces up to this scroll progress in length are not drawn.
const MIN_SEGMENT_PROGRESS: f64 = 1e-6;

const CENTER_LINE_HALF_WIDTH: f32 = 34.0;

/// Brightness wave of a held HOLD or SLIDE body.
mod held_pulse {
    pub(super) const AMPLITUDE: f32 = 0.12;
    pub(super) const HALF_TURNS_PER_SECOND: f32 = 5.0;
    pub(super) const CENTER: f32 = 1.05;
    pub(super) const MIN: f32 = 0.92;
    pub(super) const MAX: f32 = 1.18;
}

/// Draw layers of the ground caps, from back to front (`k.$l()`). Layer 4 is not used here.
mod cap_layer {
    pub(super) const HOLD_END: u8 = 0;
    pub(super) const SLIDE_RELAY: u8 = 1;
    pub(super) const AIR_END: u8 = 2;
    pub(super) const LONG_START: u8 = 3;
    pub(super) const TAP_AND_FLICK: u8 = 5;
    pub(super) const EX_TAP: u8 = 6;
    pub(super) const DAMAGE: u8 = 7;
}

/// Draw order of caps with the same layer and width.
mod cap_order {
    pub(super) const FIRST: u8 = 0;
    pub(super) const SECOND: u8 = 1;
}

/// The glow that rises from the edge of an `ExTAP` cap.
mod ex_tap_aura {
    /// Texture heights the glow scrolls per second.
    pub(super) const ROLL_PER_SECOND: f32 = 1.25;
    pub(super) const HEIGHT: f32 = 36.0_f32;
    /// Vertices of the closed outline of the cap: the pill profile on the left and mirrored on the right.
    pub(super) const RING_VERTICES: usize = 24;
    pub(super) const RING_LAST_VERTEX: usize = 23;
    /// Z thickness of a ground note (`R0`).
    pub(super) const NOTE_DEPTH: f32 = 108.56;
    /// Width that the unit of the pill profile spans on the field.
    pub(super) const PROFILE_WIDTH: f32 = 64.0;
    pub(super) const TOP_V: f32 = 0.68;
    pub(super) const BOTTOM_V: f32 = 0.5;
}

/// The idle thunder of a DAMAGE note (`k.Ql()`, `fxDamageThunder.dds`): a wide bolt and sparks on each lane.
mod damage_thunder {
    pub(super) const FRAMES_PER_SECOND: f64 = 30.0;
    pub(super) const FRAMES: usize = 16;
    /// Bolt sprites in a row of the texture, for the frame index.
    pub(super) const BOLT_COLUMN_COUNT: usize = 8;
    /// Bolt sprites in a row of the texture, for the texture coordinates.
    pub(super) const BOLT_COLUMNS: f32 = 8.0;
    pub(super) const SPARK_COLUMNS: f32 = 16.0;
    /// U left out at both sides of a sprite.
    pub(super) const COLUMN_INSET_U: f32 = 0.001;
    /// Y of the top edge of the bolt and of the sparks.
    pub(super) const TOP_Y: f32 = 60.0;
    /// Distance of the top edge in front of the note center.
    pub(super) const TOP_Z_OFFSET: f32 = 20.0;
    pub(super) const BOLT_BOTTOM_Y: f32 = 2.0;
    pub(super) const BOLT_BOTTOM_Z_OFFSET: f32 = 92.0 / 3.0;
    pub(super) const BOLT_BOTTOM_V: f32 = 0.5;
    /// Frames the sparks of a lane are ahead of those of the lane to its left.
    pub(super) const SPARK_FRAMES_PER_LANE: usize = 3;
    /// Sparks are hidden in the frames after this one.
    pub(super) const LAST_SPARK_FRAME: usize = 7;
    pub(super) const SPARK_TOP_V: f32 = 0.75;
    pub(super) const SPARK_BOTTOM_Y: f32 = 20.0;
    pub(super) const SPARK_BOTTOM_Z_OFFSET: f32 = 10.0;
}

#[derive(Clone, Copy)]
pub(crate) enum TapSprite {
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

/// Returns `[u0, v0, u1, v1]` in `txTap.dds` (`2048x1024`) from UMIGURI's exact `ri` pixel table (`177630..177694`).
pub(crate) fn tap_atlas_uv(sprite: TapSprite, lane_width: i32) -> [f32; 4] {
    let bucket = WIDTH_BUCKET[lane_width.clamp(1, MAX_NOTE_LANES) as usize];
    let (px, py, pw): (f32, f32, f32) = match (sprite, bucket) {
        (TapSprite::AirEnd, 16) => (8.0, 8.0, 1024.0),
        (TapSprite::AirEnd, 8) => (1048.0, 8.0, 512.0),
        (TapSprite::AirEnd, 6) => (1576.0, 8.0, 384.0),
        (TapSprite::AirEnd, 4) => (1336.0, 888.0, 256.0),
        (TapSprite::AirEnd, 3) => (1608.0, 728.0, 192.0),
        (TapSprite::AirEnd, 2) => (1880.0, 408.0, 128.0),
        (TapSprite::AirEnd, _) => (1976.0, 8.0, 64.0),

        (TapSprite::Damage, 16) => (8.0, 88.0, 1024.0),
        (TapSprite::Damage, 8) => (1048.0, 88.0, 512.0),
        (TapSprite::Damage, 6) => (1576.0, 88.0, 384.0),
        (TapSprite::Damage, 4) => (1608.0, 408.0, 256.0),
        (TapSprite::Damage, 3) => (1336.0, 808.0, 192.0),
        (TapSprite::Damage, 2) => (1608.0, 888.0, 128.0),
        (TapSprite::Damage, _) => (1976.0, 88.0, 64.0),

        (TapSprite::Flick, 16) => (8.0, 168.0, 1024.0),
        (TapSprite::Flick, 8) => (1048.0, 168.0, 512.0),
        (TapSprite::Flick, 6) => (1576.0, 168.0, 384.0),
        (TapSprite::Flick, 4) => (1336.0, 408.0, 256.0),
        (TapSprite::Flick, 3) => (1544.0, 808.0, 192.0),
        (TapSprite::Flick, 2) => (1320.0, 488.0, 128.0),
        (TapSprite::Flick, _) => (1976.0, 168.0, 64.0),

        (TapSprite::HoldEnd, 16) => (8.0, 248.0, 1024.0),
        (TapSprite::HoldEnd, 8) => (1048.0, 248.0, 512.0),
        (TapSprite::HoldEnd, 6) => (1576.0, 248.0, 384.0),
        (TapSprite::HoldEnd, 4) => (1064.0, 408.0, 256.0),
        (TapSprite::HoldEnd, 3) => (1816.0, 488.0, 192.0),
        (TapSprite::HoldEnd, 2) => (1320.0, 568.0, 128.0),
        (TapSprite::HoldEnd, _) => (1976.0, 248.0, 64.0),

        (TapSprite::HoldStart, 16) => (8.0, 328.0, 1024.0),
        (TapSprite::HoldStart, 8) => (1048.0, 328.0, 512.0),
        (TapSprite::HoldStart, 6) => (1576.0, 328.0, 384.0),
        (TapSprite::HoldStart, 4) => (1048.0, 488.0, 256.0),
        (TapSprite::HoldStart, 3) => (1816.0, 568.0, 192.0),
        (TapSprite::HoldStart, 2) => (1464.0, 488.0, 128.0),
        (TapSprite::HoldStart, _) => (1976.0, 328.0, 64.0),

        (TapSprite::SlideRelay, 16) => (8.0, 408.0, 1024.0),
        (TapSprite::SlideRelay, 8) => (8.0, 728.0, 512.0),
        (TapSprite::SlideRelay, 6) => (536.0, 808.0, 384.0),
        (TapSprite::SlideRelay, 4) => (1048.0, 568.0, 256.0),
        (TapSprite::SlideRelay, 3) => (1320.0, 648.0, 192.0),
        (TapSprite::SlideRelay, 2) => (1464.0, 568.0, 128.0),
        (TapSprite::SlideRelay, _) => (1944.0, 648.0, 64.0),

        (TapSprite::SlideStart, 16) => (8.0, 488.0, 1024.0),
        (TapSprite::SlideStart, 8) => (8.0, 808.0, 512.0),
        (TapSprite::SlideStart, 6) => (536.0, 888.0, 384.0),
        (TapSprite::SlideStart, 4) => (1048.0, 648.0, 256.0),
        (TapSprite::SlideStart, 3) => (1528.0, 648.0, 192.0),
        (TapSprite::SlideStart, 2) => (1608.0, 488.0, 128.0),
        (TapSprite::SlideStart, _) => (1752.0, 888.0, 64.0),

        (TapSprite::Tap, 16) => (8.0, 568.0, 1024.0),
        (TapSprite::Tap, 8) => (8.0, 888.0, 512.0),
        (TapSprite::Tap, 6) => (936.0, 808.0, 384.0),
        (TapSprite::Tap, 4) => (1064.0, 728.0, 256.0),
        (TapSprite::Tap, 3) => (1736.0, 648.0, 192.0),
        (TapSprite::Tap, 2) => (1608.0, 568.0, 128.0),
        (TapSprite::Tap, _) => (1832.0, 888.0, 64.0),

        (TapSprite::ExTap, 16) => (8.0, 648.0, 1024.0),
        (TapSprite::ExTap, 8) => (536.0, 728.0, 512.0),
        (TapSprite::ExTap, 6) => (936.0, 888.0, 384.0),
        (TapSprite::ExTap, 4) => (1336.0, 728.0, 256.0),
        (TapSprite::ExTap, 3) => (1816.0, 728.0, 192.0),
        (TapSprite::ExTap, 2) => (1752.0, 808.0, 128.0),
        (TapSprite::ExTap, _) => (1896.0, 808.0, 64.0),
    };
    [px / TAP_ATLAS_WIDTH, (py + TAP_SPRITE_SKIPPED_ROWS) / TAP_ATLAS_HEIGHT, (px + pw) / TAP_ATLAS_WIDTH, (py + TAP_SPRITE_HEIGHT) / TAP_ATLAS_HEIGHT]
}

pub(crate) fn draw_tap_cap(framebuffer: &mut Framebuffer, texture: &'static GpuTexture, lane: f64, width: f64, pg: f64, sprite: TapSprite) {
    let x0 = lane_left_x(lane) as f32;
    let x1 = lane_left_x(lane + width) as f32;
    let z = (-pg * FIELD_Z_SPAN) as f32;
    let [u0, v0, u1, v1] = tap_atlas_uv(sprite, width.round() as i32);
    let quad = [
        Vertex::new([x0, 0.0, z - NOTE_HALF_Z], [u0, v0]),
        Vertex::new([x1, 0.0, z - NOTE_HALF_Z], [u1, v0]),
        Vertex::new([x1, 0.0, z + NOTE_HALF_Z], [u1, v1]),
        Vertex::new([x0, 0.0, z + NOTE_HALF_Z], [u0, v1]),
    ];
    framebuffer.draw_quad_textured(quad, texture, (WrapMode::Clamp, WrapMode::Clamp), BlendMode::Alpha, [1.0; 4]);
}

pub(crate) fn paint_ground_long_body(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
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
    let active = long_state == long_state::HELD;
    let missed = long_state == long_state::RELEASED || long_state == long_state::MISSED;
    if !(active || long_state == long_state::PENDING || missed) {
        return;
    }
    let repeat = (WrapMode::Repeat, WrapMode::Repeat);
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);


    let opacity = if active || long_state == long_state::PENDING { 1.0_f32 } else { MISSED_BODY_OPACITY };
    let pulse = if active {
        (held_pulse::AMPLITUDE * (animation_time as f32 * PI * held_pulse::HALF_TURNS_PER_SECOND - PI * 0.5).sin() + held_pulse::CENTER).clamp(held_pulse::MIN, held_pulse::MAX)
    } else {
        1.0
    };
    let background_texture = if is_slide { &*assets.slide_background } else { &*assets.hold_background };
    let active_texture = &*assets.slide_active;
    let center_texture = &*assets.slide_center;
    let t_start = note.path.first().map_or(0.0, |p| p.time);
    let t_end = note.path.last().map_or(t_start + 1.0, |p| p.time);
    let total_duration = (t_end - t_start).max(MIN_DURATION_SECONDS);

    let clip_low = if active { 0.0 } else { PROGRESS_MIN };
    let clip_high = wall_progress;

    for segment in note.path.windows(2).rev() {
        let a = segment[0];
        let b = segment[1];
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, 0.0, 0.0, visual_time, high_division);
        for piece in pieces[..count].iter().rev() {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= clip_low && pg1 <= clip_low) || (pg0 >= clip_high && pg1 >= clip_high) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut t0 = piece.t0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut t1 = piece.t1;

            // Clip symmetrically against `[clip_low, clip_high]` so reversed segments under negative
            // `SFL` stay cleanly inside the playfield rather than leaking past the wall/deck edge.
            if pg0 < clip_low && pg1 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                t0 += (t1 - t0) * t;
                pg0 = clip_low;
            } else if pg1 < clip_low && pg0 > clip_low {
                let t = (clip_low - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                t1 = t0 + (t1 - t0) * t;
                pg1 = clip_low;
            }
            if pg1 > clip_high && pg0 < clip_high {
                let t = (clip_high - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                t1 = t0 + (t1 - t0) * t;
                pg1 = clip_high;
            } else if pg0 > clip_high && pg1 < clip_high {
                let t = (clip_high - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                t0 += (t1 - t0) * t;
                pg0 = clip_high;
            }
            if (pg1 - pg0).abs() <= MIN_SEGMENT_PROGRESS {
                continue;
            }

            let z0 = (-pg0 * FIELD_Z_SPAN) as f32;
            let z1 = (-pg1 * FIELD_Z_SPAN) as f32;
            let x0_l = lane_left_x(l0) as f32;
            let x0_r = lane_left_x(l0 + w0) as f32;
            let x1_l = lane_left_x(l1) as f32;
            let x1_r = lane_left_x(l1 + w1) as f32;
            let v0 = (1.0 - (t0 - t_start) / total_duration).clamp(0.0, 1.0) as f32;
            let v1 = (1.0 - (t1 - t_start) / total_duration).clamp(0.0, 1.0) as f32;
            let background_quad = [
                Vertex::new([x1_l, 0.0, z1], [0.0, 1.0 - v1]),
                Vertex::new([x1_r, 0.0, z1], [1.0, 1.0 - v1]),
                Vertex::new([x0_r, 0.0, z0], [1.0, 1.0 - v0]),
                Vertex::new([x0_l, 0.0, z0], [0.0, 1.0 - v0]),
            ];

            framebuffer.draw_quad_textured(background_quad, background_texture, repeat, BlendMode::Alpha, [pulse, pulse, pulse, opacity]);

            if is_slide && active {
                let action_quad = [
                    Vertex::new([x1_l, 0.0, z1], [0.0, v1]),
                    Vertex::new([x1_r, 0.0, z1], [1.0, v1]),
                    Vertex::new([x0_r, 0.0, z0], [1.0, v0]),
                    Vertex::new([x0_l, 0.0, z0], [0.0, v0]),
                ];
                framebuffer.draw_quad_textured(action_quad, active_texture, clamp, BlendMode::Alpha, [1.0; 4]);
            }

            if is_slide && !note.no_line {
                let c0 = f32::midpoint(x0_l, x0_r);
                let c1 = f32::midpoint(x1_l, x1_r);
                let cquad = [
                    Vertex::new([c1 - CENTER_LINE_HALF_WIDTH, 0.0, z1], [0.0, 0.0]),
                    Vertex::new([c1 + CENTER_LINE_HALF_WIDTH, 0.0, z1], [1.0, 0.0]),
                    Vertex::new([c0 + CENTER_LINE_HALF_WIDTH, 0.0, z0], [1.0, 1.0]),
                    Vertex::new([c0 - CENTER_LINE_HALF_WIDTH, 0.0, z0], [0.0, 1.0]),
                ];
                framebuffer.draw_quad_textured(cquad, center_texture, clamp, BlendMode::Alpha, [1.0; 4]);
            }
        }
    }
}

pub(crate) fn paint_ground_notes(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    engine: &GameEngine,
    visible: &[usize],
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    // Collect visible ground caps with exact `k.$l()` layer priority (0..7), width (16..1), and sub-order.
    let progress_min = PROGRESS_MIN;
    let mut caps = std::mem::take(&mut framebuffer.caps_scratch);
    caps.clear();
    for &index in visible {
        let note = &chart.notes[index];
        let note_state = &engine.states[index];
        match note.kind {
            PlayNoteKind::Hold => {
                if note_state.long_state < long_state::DONE
                    && let Some(last) = note.path.last()
                {
                    let pg = chart.note_progress(last.timeline, last.note_speed, visual_time, last.time, high_division);
                    if last.has_air_child {
                        if (0.0..=wall_progress).contains(&pg) {
                            caps.push((cap_layer::AIR_END, last.width.round() as i32, cap_order::FIRST, last.lane, last.width, pg, TapSprite::AirEnd as u8));
                        }
                    } else if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::HOLD_END, last.width.round() as i32, cap_order::FIRST, last.lane, last.width, pg, TapSprite::HoldEnd as u8));
                    }
                }
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        let (layer, sub, tap_sprite) = if note.ex_head { (cap_layer::EX_TAP, cap_order::FIRST, TapSprite::ExTap) } else { (cap_layer::LONG_START, cap_order::FIRST, TapSprite::HoldStart) };
                        caps.push((layer, note.width, sub, f64::from(note.lane), f64::from(note.width), pg, tap_sprite as u8));
                    }
                }
            }
            PlayNoteKind::Slide => {
                if note_state.long_state < long_state::DONE {
                    for node in note.path.iter().skip(1) {
                        if !node.is_action_or_relay {
                            continue;
                        }
                        // Intermediate relay caps (`!node.is_end`) disappear once passed at the
                        // judgment line; end caps stay visible until `note_state.long_state == 5` (or
                        // `pg < 0` when `has_air_child`), matching `chusanApp.exe` `SlideNote::v[8]`
                        // (`0xc4b0b0..0xc4b195`) even when `note.ticks` is empty or stripped near
                        // an AIR child (`chart.rs`).
                        if !node.is_end && visual_time > node.time {
                            continue;
                        }
                        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, high_division);
                        if node.has_air_child {
                            if (0.0..=wall_progress).contains(&pg) {
                                caps.push((cap_layer::AIR_END, node.width.round() as i32, cap_order::FIRST, node.lane, node.width, pg, TapSprite::AirEnd as u8));
                            }
                        } else if (node.is_end && pg > progress_min && pg <= wall_progress)
                            || (!node.is_end && (0.0..=wall_progress).contains(&pg))
                        {
                            caps.push((cap_layer::SLIDE_RELAY, node.width.round() as i32, cap_order::FIRST, node.lane, node.width, pg, TapSprite::SlideRelay as u8));
                        }
                    }
                }
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        let (layer, sub, tap_sprite) = if note.ex_head { (cap_layer::EX_TAP, cap_order::FIRST, TapSprite::ExTap) } else { (cap_layer::LONG_START, cap_order::SECOND, TapSprite::SlideStart) };
                        caps.push((layer, note.width, sub, f64::from(note.lane), f64::from(note.width), pg, tap_sprite as u8));
                    }
                }
            }
            PlayNoteKind::Tap => {
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::TAP_AND_FLICK, note.width, cap_order::FIRST, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Tap as u8));
                    }
                }
            }
            PlayNoteKind::Flick(_) => {
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::TAP_AND_FLICK, note.width, cap_order::SECOND, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Flick as u8));
                    }
                }
            }
            PlayNoteKind::ExTap(_) => {
                if note_state.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                    if pg > progress_min && pg <= wall_progress {
                        caps.push((cap_layer::EX_TAP, note.width, cap_order::FIRST, f64::from(note.lane), f64::from(note.width), pg, TapSprite::ExTap as u8));
                    }
                }
            }
            PlayNoteKind::Damage if note_state.judgment.is_none() => {
                let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
                if pg > progress_min && pg <= wall_progress {
                    caps.push((cap_layer::DAMAGE, note.width, cap_order::FIRST, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Damage as u8));
                }
            }
            _ => {}
        }
    }

    caps.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)).then_with(|| a.2.cmp(&b.2)));
    for &(_, _, _, lane, width, pg, sp_id) in &caps {
        let sprite = match sp_id {
            0 => TapSprite::HoldEnd,
            1 => TapSprite::SlideRelay,
            2 => TapSprite::AirEnd,
            3 => TapSprite::HoldStart,
            4 => TapSprite::SlideStart,
            5 => TapSprite::Tap,
            6 => TapSprite::Flick,
            7 => TapSprite::ExTap,
            _ => TapSprite::Damage,
        };
        draw_tap_cap(framebuffer, &assets.tap, lane, width, pg, sprite);
    }
    framebuffer.caps_scratch = caps;
}

pub(crate) fn paint_ground_idle_effect(
    framebuffer: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    engine: &GameEngine,
    visible: &[usize],
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
) {
    // Exact `J.ol` / `J.ll` 12-point left rounded-pill perimeter profile (`178484..178516`).
    const PILL_PROFILE: [[f32; 2]; 12] = [
        [27.0 / 64.0, 59.0 / 64.0],
        [22.0 / 64.0, 58.0 / 64.0],
        [18.0 / 64.0, 57.0 / 64.0],
        [13.0 / 64.0, 55.0 / 64.0],
        [8.0 / 64.0, 52.0 / 64.0],
        [4.5 / 64.0, 48.0 / 64.0],
        [4.5 / 64.0, 16.0 / 64.0],
        [8.0 / 64.0, 12.0 / 64.0],
        [13.0 / 64.0, 9.0 / 64.0],
        [18.0 / 64.0, 7.0 / 64.0],
        [22.0 / 64.0, 6.0 / 64.0],
        [27.0 / 64.0, 5.0 / 64.0],
    ];
    let roll = -(engine.animation_time as f32 * ex_tap_aura::ROLL_PER_SECOND).rem_euclid(1.0);
    let wrap_ex = (WrapMode::Clamp, WrapMode::Repeat);
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    // `k.Ql()` DAMAGE idle thunder (`fxDamageThunder.dds` DXT5 at 30 FPS, Alpha blend).
    let damage_frame = ((engine.animation_time * damage_thunder::FRAMES_PER_SECOND) as usize) % damage_thunder::FRAMES;
    let bolt_column = (damage_frame % damage_thunder::BOLT_COLUMN_COUNT) as f32;
    let bolt_u0 = bolt_column / damage_thunder::BOLT_COLUMNS + damage_thunder::COLUMN_INSET_U;
    let bolt_u1 = (bolt_column + 1.0) / damage_thunder::BOLT_COLUMNS - damage_thunder::COLUMN_INSET_U;
    let top_y_ex = ex_tap_aura::HEIGHT;
    let top_dz_ex = slant_j(f64::from(top_y_ex)) as f32;

    for &index in visible {
        let note = &chart.notes[index];
        let note_state = &engine.states[index];
        if note_state.judgment.is_some() {
            continue;
        }
        let is_ex = matches!(note.kind, PlayNoteKind::ExTap(_))
            || (matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) && note.ex_head);
        if is_ex {
            let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
            if pg > PROGRESS_MIN && pg <= wall_progress {
                let x0 = lane_left_x(f64::from(note.lane)) as f32;
                let x1 = lane_left_x(f64::from(note.lane + note.width)) as f32;
                let z_center = (-pg * FIELD_Z_SPAN) as f32;
                // Build 24 closed perimeter vertices around the rounded note cap.
                let mut ring = [[0.0_f32; 2]; ex_tap_aura::RING_VERTICES];
                for (k, &[x_fraction, z_fraction]) in PILL_PROFILE.iter().enumerate() {
                    let pz = z_center + (z_fraction - 0.5) * -ex_tap_aura::NOTE_DEPTH;
                    ring[k] = [x0 + ex_tap_aura::PROFILE_WIDTH * x_fraction, pz];
                    ring[ex_tap_aura::RING_LAST_VERTEX - k] = [x1 - ex_tap_aura::PROFILE_WIDTH * x_fraction, pz];
                }
                let c_top = [1.0, 1.0, 1.0, 0.0];
                let c_bot = [1.0, 1.0, 1.0, 1.0];
                for k in 0..ex_tap_aura::RING_VERTICES {
                    let a = ring[k];
                    let b = ring[(k + 1) % ex_tap_aura::RING_VERTICES];
                    let quad = [
                        Vertex::with_color([a[0], top_y_ex, a[1] + top_dz_ex], [0.5, ex_tap_aura::TOP_V + roll], c_top),
                        Vertex::with_color([b[0], top_y_ex, b[1] + top_dz_ex], [0.5, ex_tap_aura::TOP_V + roll], c_top),
                        Vertex::with_color([b[0], 0.0, b[1]], [0.5, ex_tap_aura::BOTTOM_V + roll], c_bot),
                        Vertex::with_color([a[0], 0.0, a[1]], [0.5, ex_tap_aura::BOTTOM_V + roll], c_bot),
                    ];
                    framebuffer.draw_quad_textured(quad, &assets.ex_tap_effect, wrap_ex, BlendMode::Additive, [1.0; 4]);
                }
            }
        } else if note.kind == PlayNoteKind::Damage {
            let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
            if pg > PROGRESS_MIN && pg <= wall_progress {
                let x0 = lane_left_x(f64::from(note.lane)) as f32;
                let x1 = lane_left_x(f64::from(note.lane + note.width)) as f32;
                let z_center = (-pg * FIELD_Z_SPAN) as f32;
                let z_bot = z_center + damage_thunder::BOLT_BOTTOM_Z_OFFSET;
                let z_top = z_center - damage_thunder::TOP_Z_OFFSET;
                // Pass 1: full-width vertical tilted blue bolt (`8-col`, `v = [0.0..0.5]`, Alpha).
                let bolt_quad = [
                    Vertex::new([x0, damage_thunder::TOP_Y, z_top], [bolt_u0, 0.0]),
                    Vertex::new([x1, damage_thunder::TOP_Y, z_top], [bolt_u1, 0.0]),
                    Vertex::new([x1, damage_thunder::BOLT_BOTTOM_Y, z_bot], [bolt_u1, damage_thunder::BOLT_BOTTOM_V]),
                    Vertex::new([x0, damage_thunder::BOLT_BOTTOM_Y, z_bot], [bolt_u0, damage_thunder::BOLT_BOTTOM_V]),
                ];
                framebuffer.draw_quad_textured(bolt_quad, &assets.effect_damage_thunder, clamp, BlendMode::Alpha, [1.0; 4]);

                // Pass 2: per-lane cyan sparks (`16-col`, skip `f > 7`, `y = 20..60`, `v = [0.75..1.0]`, Alpha).
                for l_offset in 0..note.width {
                    let f = (damage_frame + (note.lane + l_offset) as usize * damage_thunder::SPARK_FRAMES_PER_LANE) % damage_thunder::FRAMES;
                    if f > damage_thunder::LAST_SPARK_FRAME {
                        continue;
                    }
                    let su0 = f as f32 / damage_thunder::SPARK_COLUMNS + damage_thunder::COLUMN_INSET_U;
                    let su1 = (f + 1) as f32 / damage_thunder::SPARK_COLUMNS - damage_thunder::COLUMN_INSET_U;
                    let lx0 = lane_left_x(f64::from(note.lane + l_offset)) as f32;
                    let lx1 = lx0 + FIELD_LANE_WIDTH as f32;
                    let spark_quad = [
                        Vertex::new([lx0, damage_thunder::TOP_Y, z_top], [su0, damage_thunder::SPARK_TOP_V]),
                        Vertex::new([lx1, damage_thunder::TOP_Y, z_top], [su1, damage_thunder::SPARK_TOP_V]),
                        Vertex::new([lx1, damage_thunder::SPARK_BOTTOM_Y, z_center + damage_thunder::SPARK_BOTTOM_Z_OFFSET], [su1, 1.0]),
                        Vertex::new([lx0, damage_thunder::SPARK_BOTTOM_Y, z_center + damage_thunder::SPARK_BOTTOM_Z_OFFSET], [su0, 1.0]),
                    ];
                    framebuffer.draw_quad_textured(spark_quad, &assets.effect_damage_thunder, clamp, BlendMode::Alpha, [1.0; 4]);
                }
            }
        }
    }
}
