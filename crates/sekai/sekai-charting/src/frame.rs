//! Preview frames: the playfield at one moment as textured screen quads.
//!
//! [`build`] resolves the camera, stages, notes, slide connectors and simultaneous-note lines of
//! a [`Scene`] at a time and returns quads in Sonolus screen space (origin at the centre, y up,
//! 2 units high), in draw order. A renderer only has to map them to its own clip space.

// Rust guideline compliant 2026-10-09

use crate::ease::lerp;
use crate::kinds::{Action, Base, NoteType, Role, Style};
use crate::layout::{Camera, DEFAULT_STAGE_SIZE, Field, NOTE_EDGE_WIDTH, NOTE_SLIM_EDGE_WIDTH, Quad, TARGET_ASPECT, Vector2, View, preempt};
use crate::scene::{Mask, Note, Scene, StageState};
use crate::slide;

/// Linear RGBA color with straight alpha.
pub type Rgba = [f32; 4];

/// Note speed used when a group does not force one.
pub const DEFAULT_SPEED: f64 = 10.0;

/// Slices per connector; enough for smooth eases at preview sizes.
const CONNECTOR_SLICES: usize = 24;

/// Half-width of a lane divider, in lanes.
const DIVIDER_HALF_WIDTH: f64 = 0.015;

/// Room reserved for the shapes of a frame.
const SHAPE_CAPACITY: usize = 256;

/// Lane positions closer than this count as equal.
const LANE_TOLERANCE: f64 = 1e-6;
/// Slices of a connector closer in depth than this are not drawn.
const SMALLEST_SLICE_DEPTH: f64 = 1e-9;

/// The colors shapes are filled with, as `0xRRGGBB`.
mod palette {
    /// Leaves a texture's own colors.
    pub const WHITE: u32 = 0xff_ffff;

    pub const STYLE_NEUTRAL: u32 = 0xb8_bcc6;
    pub const STYLE_RED: u32 = 0xff_5a5f;
    pub const STYLE_GREEN: u32 = 0x4b_e38e;
    pub const STYLE_BLUE: u32 = 0x4f_8dff;
    pub const STYLE_YELLOW: u32 = 0xff_d84a;
    pub const STYLE_PURPLE: u32 = 0xb0_6bff;
    pub const STYLE_CYAN: u32 = 0x4f_d1ff;
    pub const STYLE_BLACK: u32 = 0x2a_2a30;

    pub const NOTE_DAMAGE: u32 = 0x8f_5bff;
    pub const NOTE_ANCHOR: u32 = 0x9a_a0ab;
    pub const NOTE_CRITICAL: u32 = 0xff_c94a;
    pub const NOTE_FLICK: u32 = 0xff_5a8a;
    pub const NOTE_TICK: u32 = 0x4b_e38e;
    /// Notes at the head or tail of a slide.
    pub const NOTE_SLIDE: u32 = 0x4b_e38e;
    pub const NOTE_TAP: u32 = 0x4f_d1ff;
    pub const FLICK_ARROW: u32 = 0xff_5a8a;

    pub const SEGMENT_NORMAL: u32 = 0x4b_e38e;
    pub const SEGMENT_CRITICAL: u32 = 0xff_c94a;
    pub const SEGMENT_DAMAGE: u32 = 0x8f_5bff;
    pub const SEGMENT_GUIDE: u32 = 0xb8_bcc6;
    /// The held part of a segment without a color of its own.
    pub const SUSTAIN_FALLBACK: u32 = 0x4b_e38e;

    pub const LANE: u32 = 0x12_1218;
    pub const JUDGE_LINE: u32 = 0xe8_ecf4;
}

/// The flash, ring and glow of a hit note.
mod hit_effect {
    /// Limits of the ring's half-width, in screen units.
    pub const SMALLEST_RADIUS: f64 = 0.12;
    pub const LARGEST_RADIUS: f64 = 0.48;
    pub const LANE_FLASH_ALPHA: f64 = 0.42;
    /// Frames of the ring animation.
    pub const RING_FRAMES: f64 = 16.0;
    pub const RING_LAST_FRAME: u8 = 15;
    /// Height of the ring over its width.
    pub const RING_FLATTENING: f64 = 0.62;
    /// Half-width of the glow over that of the ring.
    pub const GLOW_WIDTH_FACTOR: f64 = 1.8;
    /// Half-height of the glow at the hit, in screen units, and its growth until the effect ends.
    pub const GLOW_HEIGHT: f64 = 0.18;
    pub const GLOW_HEIGHT_GROWTH: f64 = 0.22;
}

/// The "PERFECT" text after a hit.
mod judgement_text {
    /// Screen position of its centre.
    pub const CENTER_Y: f64 = -0.36;
    /// Half-width in screen units.
    pub const HALF_WIDTH: f64 = 0.34;
    /// Added to the half-width at the hit.
    pub const POP_WIDTH: f64 = 0.06;
    /// How many times faster than the hit effect the pop ends.
    pub const POP_RATE: f64 = 5.0;
    /// Size of the texture in pixels.
    pub const TEXTURE_WIDTH: f64 = 310.0;
    pub const TEXTURE_HEIGHT: f64 = 81.0;
}

/// The glow where a held slide crosses the judge line.
mod slide_sustain {
    /// Smallest half-width in lanes.
    pub const SMALLEST_SIZE: f64 = 0.25;
    /// The brightness swings around the first value by the second.
    pub const PULSE_CENTER: f64 = 0.85;
    pub const PULSE_AMPLITUDE: f64 = 0.15;
    /// Pulses per second.
    pub const PULSE_FREQUENCY: f64 = 5.0;
    pub const LANE_FLASH_ALPHA: f64 = 0.26;
    /// Limits of the glow's radius, in screen units.
    pub const SMALLEST_RADIUS: f64 = 0.14;
    pub const LARGEST_RADIUS: f64 = 0.44;
    /// Animation frames per second and in total.
    pub const FRAME_RATE: f64 = 16.0;
    pub const FRAMES: f64 = 4.0;
    /// Half-height of the animation over that of a note.
    pub const HEIGHT_FACTOR: f64 = 1.15;
    pub const ALPHA: f64 = 0.9;
    /// Half-width of the glow over its radius.
    pub const GLOW_WIDTH_FACTOR: f64 = 1.45;
    /// Half-height of the glow, in screen units, and what the pulse adds to it.
    pub const GLOW_HEIGHT: f64 = 0.14;
    pub const GLOW_HEIGHT_PULSE: f64 = 0.04;
    pub const GLOW_ALPHA: f64 = 0.65;
}

/// The lanes and the judge line.
mod stage_style {
    /// Half-width, in lanes, of the judge line of a stage drawn at full width.
    pub const FULL_WIDTH_JUDGE_LINE_HALF_WIDTH: f64 = 40.0;
    pub const FULL_WIDTH_JUDGE_LINE_ALPHA: f64 = 0.9;
    pub const LANE_ALPHA: f64 = 0.92;
    pub const EDGE_DIVIDER_ALPHA: f64 = 0.7;
    pub const INNER_DIVIDER_ALPHA: f64 = 0.22;
    pub const JUDGE_LINE_ALPHA: f64 = 0.85;
}

/// Slide connectors.
mod connector_style {
    /// Brightness added and removed by the pulse of a held slide.
    pub const PULSE_AMPLITUDE: f64 = 0.14;
    /// Pulses per second.
    pub const PULSE_FREQUENCY: f64 = 4.0;
    pub const HOLDING_ALPHA: f64 = 0.86;
    pub const ACTIVE_ALPHA: f64 = 0.72;
    /// Damage segments and guides.
    pub const INACTIVE_ALPHA: f64 = 0.48;
    pub const FAKE_ALPHA: f64 = 0.6;
}

const SIMULTANEOUS_LINE_ALPHA: f64 = 0.9;

/// Note bodies.
mod note_style {
    pub const FAKE_ALPHA: f64 = 0.55;
    /// Half-width of a tick in lanes, and its half-height over that of a note.
    pub const TICK_HALF_WIDTH: f64 = 0.35;
    pub const TICK_HEIGHT_FACTOR: f64 = 1.4;
    /// Half-height of a trace note over that of a note.
    pub const TRACE_HEIGHT_FACTOR: f64 = 0.55;
    /// Half-width in lanes of the diamond on a trace note, and its half-height over that of a note.
    pub const DIAMOND_HALF_WIDTH: f64 = 0.32;
    pub const DIAMOND_HEIGHT_FACTOR: f64 = 1.15;
    /// Middles narrower than this, in lanes, are not drawn.
    pub const SMALLEST_MIDDLE_WIDTH: f64 = 1e-6;
}

/// Flick arrows; heights are in note half-heights.
mod arrow_style {
    /// Swings per second of the arrow along the lane.
    pub const BOB_FREQUENCY: f64 = 2.5;
    pub const BOB_HEIGHT: f64 = 0.65;
    /// Limits of the note size, in lanes, that the arrow follows.
    pub const SMALLEST_SIZE: f64 = 0.45;
    pub const LARGEST_SIZE: f64 = 1.4;
    /// Half-width of the arrow over that size.
    pub const LEANING_WIDTH_FACTOR: f64 = 0.62;
    pub const STRAIGHT_WIDTH_FACTOR: f64 = 0.55;
    /// Sideways offset of a leaning arrow over its half-width.
    pub const LEAN_SHIFT: f64 = 0.28;
    /// Distance from the note's centre to the arrow's near and far end.
    pub const NEAR_END: f64 = 1.3;
    pub const FAR_END: f64 = 4.4;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteSlice {
    Full,
    Left,
    Middle,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Solid,
    Lane,
    Divisions,
    Judge,
    LaneFlash,
    Connector { critical: bool, tinted: bool },
    SimultaneousLine,
    HitRing(u8),
    HitFlash,
    SlideSustain { critical: bool, frame: u8 },
    Perfect,
    Note { ty: NoteType, slice: NoteSlice },
    Arrow { critical: bool, lean: i8, down: bool },
}

/// One filled shape of a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// Corners in screen space; drawn as the triangles `bl br tl` and `br tr tl`.
    pub quad: Quad,
    pub surface: Surface,
    /// Fill color.
    pub color: Rgba,
}

/// Settings a frame is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Screen width over height.
    pub aspect: f64,
    /// Note speed, 1 to 12, for groups that do not force one.
    pub speed: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            aspect: TARGET_ASPECT,
            speed: DEFAULT_SPEED,
        }
    }
}

#[expect(clippy::cast_precision_loss, reason = "each channel is at most 255")]
const fn rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
    ]
}

/// The color of a [`Style`], or `None` for the note kind's own colors.
#[must_use]
pub const fn style_color(style: Style) -> Option<[f32; 3]> {
    Some(match style {
        Style::Default => return None,
        Style::Neutral => rgb(palette::STYLE_NEUTRAL),
        Style::Red => rgb(palette::STYLE_RED),
        Style::Green => rgb(palette::STYLE_GREEN),
        Style::Blue => rgb(palette::STYLE_BLUE),
        Style::Yellow => rgb(palette::STYLE_YELLOW),
        Style::Purple => rgb(palette::STYLE_PURPLE),
        Style::Cyan => rgb(palette::STYLE_CYAN),
        Style::Black => rgb(palette::STYLE_BLACK),
    })
}

/// The body color of a note type in its default style.
#[must_use]
pub const fn note_color(note_type: NoteType) -> [f32; 3] {
    match note_type.action {
        Action::Damage | Action::HiddenDamageTick => rgb(palette::NOTE_DAMAGE),
        Action::Anchor => rgb(palette::NOTE_ANCHOR),
        _ if note_type.critical => rgb(palette::NOTE_CRITICAL),
        Action::Flick | Action::TraceFlick => rgb(palette::NOTE_FLICK),
        Action::Tick | Action::HiddenTick => rgb(palette::NOTE_TICK),
        _ if !matches!(note_type.role, Role::Single) => rgb(palette::NOTE_SLIDE),
        _ => rgb(palette::NOTE_TAP),
    }
}

/// The color of a connector segment base, or `None` when nothing is drawn.
#[must_use]
pub const fn segment_color(base: Base) -> Option<[f32; 3]> {
    match base {
        Base::None => None,
        Base::Normal => Some(rgb(palette::SEGMENT_NORMAL)),
        Base::Critical => Some(rgb(palette::SEGMENT_CRITICAL)),
        Base::Damage => Some(rgb(palette::SEGMENT_DAMAGE)),
        Base::Guide => Some(rgb(palette::SEGMENT_GUIDE)),
    }
}

const fn with_alpha(c: [f32; 3], a: f64) -> Rgba {
    [c[0], c[1], c[2], a as f32]
}

/// The visible stages at `t`; a chart without stages plays on one full 12-lane stage.
fn stages(scene: &Scene, t: f64) -> Vec<StageState> {
    if scene.stages.is_empty() {
        return vec![StageState {
            visible: true,
            mask: Mask {
                lane: 0.0,
                size: DEFAULT_STAGE_SIZE,
            },
            pivot: 0.0,
            look: crate::scene::Look::default(),
        }];
    }
    scene.stages.iter().map(|s| s.at(t)).collect()
}

/// Approach progress of something at `time` in `note`'s group seen at `now`, or `None` when hidden.
fn progress(scene: &Scene, note: &Note, now: f64, time: f64, speed: f64) -> Option<f64> {
    let timeline = scene.timeline(note.group);
    if timeline.hides_notes(now) {
        return None;
    }
    let speed = note
        .group
        .and_then(|g| scene.groups.get(g))
        .map(|g| g.force_speed)
        .filter(|s| *s > 0.0)
        .unwrap_or(speed);
    Some(1.0 - timeline.distance(now, time) / preempt(speed))
}

/// Stage state a note plays on, or `None` when that stage is hidden.
fn note_stage<'a>(states: &'a [StageState], note: &Note) -> Option<&'a StageState> {
    let state = states.get(note.stage.unwrap_or(0))?;
    state.visible.then_some(state)
}

/// Builds the frame of `scene` at time `t` in seconds.
#[must_use]
pub fn build(scene: &Scene, t: f64, options: Options) -> Vec<Shape> {
    let field = Field::new(options.aspect);
    let view = View::new(Camera::at(&scene.cameras, t, field), field);
    let states = stages(scene, t);
    let mut out = Vec::with_capacity(SHAPE_CAPACITY);
    for state in states.iter().filter(|s| s.visible) {
        push_stage(&mut out, &view, state);
    }
    push_connectors(&mut out, scene, &view, &states, t, options.speed);
    push_simultaneous_lines(&mut out, scene, &view, &states, t, options.speed);
    let mut latest = HIT_DURATION;
    for note in &scene.notes {
        if t < note.time {
            push_note(&mut out, scene, &view, &states, note, t, options.speed);
            continue;
        }
        let age = t - note.time;
        if age >= HIT_DURATION
            || note.ty.fake
            || !note.ty.is_visible()
            || note.ty.action == Action::Damage
        {
            if age == 0.0 {
                push_note(&mut out, scene, &view, &states, note, t, options.speed);
            }
            continue;
        }
        if let Some(stage) = note_stage(&states, note).filter(|stage| stage.look.note_alpha > 0.0) {
            let lane = scene.lane_at(note, t);
            let center = view.point(lane, 1.0);
            let radius = (note.size * view.w_scale).clamp(hit_effect::SMALLEST_RADIUS, hit_effect::LARGEST_RADIUS);
            let color = style_color(note.style).unwrap_or_else(|| note_color(note.ty));
            let progress = age / HIT_DURATION;
            let alpha = stage.look.note_alpha * (1.0 - progress);
            if age < LANE_FLASH_DURATION {
                let flash_a = stage.look.note_alpha * hit_effect::LANE_FLASH_ALPHA * (1.0 - age / LANE_FLASH_DURATION);
                out.push(Shape {
                    surface: Surface::LaneFlash,
                    quad: view.rectangle(lane - note.size, lane + note.size, view.lane_t, 1.0, 1.0),
                    color: with_alpha(color, flash_a),
                });
            }
            out.push(Shape {
                surface: Surface::HitRing(((progress * hit_effect::RING_FRAMES) as u8).min(hit_effect::RING_LAST_FRAME)),
                quad: billboard(center, radius, radius * hit_effect::RING_FLATTENING),
                color: with_alpha(color, alpha),
            });
            out.push(Shape {
                surface: Surface::HitFlash,
                quad: billboard(center, radius * hit_effect::GLOW_WIDTH_FACTOR, hit_effect::GLOW_HEIGHT + progress * hit_effect::GLOW_HEIGHT_GROWTH),
                color: with_alpha(color, alpha * (1.0 - progress).powi(3)),
            });
            latest = latest.min(age);
        }
    }
    push_active_slide_sustain(&mut out, scene, &view, &states, t);
    if latest < HIT_DURATION {
        let progress = latest / HIT_DURATION;
        let width = judgement_text::HALF_WIDTH + judgement_text::POP_WIDTH * (1.0 - progress * judgement_text::POP_RATE).max(0.0);
        out.push(Shape {
            surface: Surface::Perfect,
            quad: billboard(Vector2::new(0.0, judgement_text::CENTER_Y), width, width * judgement_text::TEXTURE_HEIGHT / judgement_text::TEXTURE_WIDTH),
            color: with_alpha(rgb(palette::WHITE), (1.0 - progress.powi(3)).max(0.0)),
        });
    }
    out
}

const HIT_DURATION: f64 = 0.32;
const LANE_FLASH_DURATION: f64 = 0.22;

fn push_active_slide_sustain(
    out: &mut Vec<Shape>,
    scene: &Scene,
    view: &View,
    states: &[StageState],
    t: f64,
) {
    for c in &scene.slides.connectors {
        let (Some(head), Some(tail)) = (scene.note(c.head), scene.note(c.tail)) else {
            continue;
        };
        if t < head.time || t >= tail.time || head.time >= tail.time {
            continue;
        }
        let Some(segment_note) = scene.note(c.segment_head) else {
            continue;
        };
        let segment = segment_note.segment;
        if !segment.is_active() || segment.is_fake() || c.active.is_none() {
            continue;
        }
        let Some(stage) = note_stage(states, head).filter(|s| s.look.note_alpha > 0.0) else {
            continue;
        };
        let (head_lane, tail_lane) = (scene.lane_at(head, t), scene.lane_at(tail, t));
        let (_, interpolation) = slide::fractions(head.ease, (head.time, 0.0), (tail.time, 1.0), t);
        let lane = lerp(head_lane, tail_lane, interpolation);
        let size = lerp(head.size, tail.size, interpolation).max(slide_sustain::SMALLEST_SIZE);
        let critical = matches!(segment.base(), Base::Critical);
        let base_color = style_color(segment.style())
            .or(segment_color(segment.base()))
            .unwrap_or(rgb(palette::SUSTAIN_FALLBACK));
        let pulse = slide_sustain::PULSE_CENTER + slide_sustain::PULSE_AMPLITUDE * (t * std::f64::consts::TAU * slide_sustain::PULSE_FREQUENCY).sin();
        let alpha = stage.look.note_alpha * pulse;
        out.push(Shape {
            surface: Surface::LaneFlash,
            quad: view.rectangle(lane - size, lane + size, view.lane_t, 1.0, 1.0),
            color: with_alpha(base_color, alpha * slide_sustain::LANE_FLASH_ALPHA),
        });
        let center = view.point(lane, 1.0);
        let radius = (size * view.w_scale).clamp(slide_sustain::SMALLEST_RADIUS, slide_sustain::LARGEST_RADIUS);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "modulo 4 frame index")]
        let frame = ((t * slide_sustain::FRAME_RATE).rem_euclid(slide_sustain::FRAMES)) as u8;
        out.push(Shape {
            surface: Surface::SlideSustain { critical, frame },
            quad: view.rectangle(lane - size, lane + size, 1.0 - view.note_height * slide_sustain::HEIGHT_FACTOR, 1.0 + view.note_height * slide_sustain::HEIGHT_FACTOR, 1.0),
            color: with_alpha(base_color, alpha * slide_sustain::ALPHA),
        });
        out.push(Shape {
            surface: Surface::HitFlash,
            quad: billboard(center, radius * slide_sustain::GLOW_WIDTH_FACTOR, slide_sustain::GLOW_HEIGHT + slide_sustain::GLOW_HEIGHT_PULSE * pulse),
            color: with_alpha(base_color, alpha * slide_sustain::GLOW_ALPHA),
        });
    }
}

fn billboard(center: Vector2, w: f64, h: f64) -> Quad {
    let at = |x, y| Vector2::new(center.x + x, center.y + y);
    Quad {
        bottom_left: at(-w, -h),
        bottom_right: at(w, -h),
        top_left: at(-w, h),
        top_right: at(w, h),
    }
}

fn push_stage(out: &mut Vec<Shape>, view: &View, state: &StageState) {
    let look = state.look;
    let (l, r) = (
        state.mask.lane - state.mask.size,
        state.mask.lane + state.mask.size,
    );
    let tint = style_color(Style::from_f64(f64::from(look.lane_color))).unwrap_or(rgb(palette::LANE));
    if look.full_width {
        out.push(Shape {
            surface: Surface::Solid,
            quad: view.judge_line(-stage_style::FULL_WIDTH_JUDGE_LINE_HALF_WIDTH, stage_style::FULL_WIDTH_JUDGE_LINE_HALF_WIDTH),
            color: with_alpha(rgb(palette::JUDGE_LINE), stage_style::FULL_WIDTH_JUDGE_LINE_ALPHA * look.judge_alpha),
        });
        return;
    }
    out.push(Shape {
        surface: if look.lane_color == 0 {
            Surface::Lane
        } else {
            Surface::Solid
        },
        quad: view.lanes(l, r),
        color: with_alpha(tint, stage_style::LANE_ALPHA * look.lane_alpha),
    });
    let standard = (l + DEFAULT_STAGE_SIZE).abs() < LANE_TOLERANCE && (r - DEFAULT_STAGE_SIZE).abs() < LANE_TOLERANCE;
    if standard {
        out.push(Shape {
            surface: Surface::Divisions,
            quad: view.lanes(l, r),
            color: with_alpha(rgb(palette::WHITE), look.division_alpha),
        });
    } else {
        let first = l.ceil() as i64;
        let last = r.floor() as i64;
        for x in first..=last {
            #[expect(clippy::cast_precision_loss, reason = "lane indices are small")]
            let x = x as f64;
            let edge = (x - l).abs() < LANE_TOLERANCE || (x - r).abs() < LANE_TOLERANCE;
            let alpha = if edge { stage_style::EDGE_DIVIDER_ALPHA } else { stage_style::INNER_DIVIDER_ALPHA } * look.division_alpha;
            out.push(Shape {
                surface: Surface::Solid,
                quad: view.rectangle(
                    x - DIVIDER_HALF_WIDTH,
                    x + DIVIDER_HALF_WIDTH,
                    view.lane_t,
                    view.lane_b,
                    1.0,
                ),
                color: with_alpha(rgb(palette::WHITE), alpha),
            });
        }
    }
    out.push(Shape {
        surface: if standard {
            Surface::Judge
        } else {
            Surface::Solid
        },
        quad: view.judge_line(l, r),
        color: with_alpha(rgb(palette::JUDGE_LINE), stage_style::JUDGE_LINE_ALPHA * look.judge_alpha),
    });
}

fn push_connectors(
    out: &mut Vec<Shape>,
    scene: &Scene,
    view: &View,
    states: &[StageState],
    t: f64,
    speed: f64,
) {
    for c in &scene.slides.connectors {
        let (Some(head), Some(tail)) = (scene.note(c.head), scene.note(c.tail)) else {
            continue;
        };
        if tail.time <= t {
            continue;
        }
        let Some(segment_note) = scene.note(c.segment_head) else {
            continue;
        };
        let segment = segment_note.segment;
        let Some(base_color) = style_color(segment.style()).or(segment_color(segment.base()))
        else {
            continue;
        };
        let Some(stage) = note_stage(states, head) else {
            continue;
        };
        let active = segment.is_active() && c.active.is_some();
        let is_holding = active && t >= head.time && t < tail.time;
        let pulse = if is_holding {
            1.0 + connector_style::PULSE_AMPLITUDE * (t * std::f64::consts::TAU * connector_style::PULSE_FREQUENCY).sin()
        } else {
            1.0
        };
        let alpha = (segment_note.segment_alpha
            * stage.look.note_alpha
            * if is_holding {
                connector_style::HOLDING_ALPHA
            } else if active {
                connector_style::ACTIVE_ALPHA
            } else {
                connector_style::INACTIVE_ALPHA
            }
            * if segment.is_fake() { connector_style::FAKE_ALPHA } else { 1.0 }
            * pulse)
            .clamp(0.0, 1.0);
        let critical = matches!(segment.base(), Base::Critical);
        let tinted = segment.style() != Style::Default
            || !matches!(segment.base(), Base::Normal | Base::Critical);
        let color = if tinted {
            with_alpha(base_color, alpha)
        } else {
            with_alpha(rgb(palette::WHITE), alpha)
        };
        let start = head.time.max(t);
        let (head_lane, tail_lane) = (scene.lane_at(head, t), scene.lane_at(tail, t));
        let span = |time: f64| {
            let (_, interpolation) = slide::fractions(head.ease, (head.time, 0.0), (tail.time, 1.0), time);
            (
                lerp(head_lane, tail_lane, interpolation),
                lerp(head.size, tail.size, interpolation).max(0.0),
            )
        };
        let mut previous: Option<(f64, f64, f64)> = None;
        for i in 0..=CONNECTOR_SLICES {
            #[expect(clippy::cast_precision_loss, reason = "slice counts are small")]
            let time = lerp(start, tail.time, i as f64 / CONNECTOR_SLICES as f64);
            let Some(p) = progress(scene, head, t, time, speed) else {
                previous = None;
                continue;
            };
            let p = p.clamp(view.progress_start, 1.0);
            let (lane, size) = span(time);
            let point = (lane, size, view.travel(p));
            if let Some(a) = previous
                && (a.2 - point.2).abs() > SMALLEST_SLICE_DEPTH
            {
                out.push(Shape {
                    surface: Surface::Connector { critical, tinted },
                    quad: view.connector(a, point),
                    color,
                });
            }
            previous = Some(point);
        }
    }
}

fn push_simultaneous_lines(
    out: &mut Vec<Shape>,
    scene: &Scene,
    view: &View,
    states: &[StageState],
    t: f64,
    speed: f64,
) {
    for &(a, b) in &scene.slides.simultaneous_lines {
        let (Some(a), Some(b)) = (scene.note(a), scene.note(b)) else {
            continue;
        };
        let place = |n: &Note| {
            let p = visible_progress(scene, view, states, n, t, speed)?;
            Some((scene.lane_at(n, t), view.travel(p)))
        };
        if let (Some(pa), Some(pb)) = (place(a), place(b)) {
            let alpha = note_stage(states, a).map_or(1.0, |s| s.look.note_alpha);
            out.push(Shape {
                surface: Surface::SimultaneousLine,
                quad: view.simultaneous_line(pa, pb),
                color: with_alpha(rgb(palette::WHITE), SIMULTANEOUS_LINE_ALPHA * alpha),
            });
        }
    }
}

/// Progress of a note's own body when it is on screen at `t`.
fn visible_progress(
    scene: &Scene,
    view: &View,
    states: &[StageState],
    note: &Note,
    t: f64,
    speed: f64,
) -> Option<f64> {
    if !note.ty.is_visible() || note.time < t {
        return None;
    }
    note_stage(states, note)?;
    let p = progress(scene, note, t, note.time, speed)?;
    (p >= view.progress_start && p <= view.progress_cutoff).then_some(p)
}

fn push_note(
    out: &mut Vec<Shape>,
    scene: &Scene,
    view: &View,
    states: &[StageState],
    note: &Note,
    t: f64,
    speed: f64,
) {
    let Some(p) = visible_progress(scene, view, states, note, t, speed) else {
        return;
    };
    let alpha = note_stage(states, note).map_or(1.0, |s| s.look.note_alpha)
        * if note.ty.fake { note_style::FAKE_ALPHA } else { 1.0 };
    let travel = view.travel(p);
    let lane = scene.lane_at(note, t);
    let base = style_color(note.style).unwrap_or_else(|| note_color(note.ty));
    let color = with_alpha(base, alpha);
    match note.ty.action {
        Action::Tick => {
            let h = view.note_height * note_style::TICK_HEIGHT_FACTOR;
            let at = |delta_x: f64, line: f64| {
                let depth = view.depth(line, travel);
                view.transform(Vector2::new((lane + delta_x) * view.width(depth), depth))
            };
            out.push(Shape {
                surface: if note.style == Style::Default {
                    Surface::Note {
                        ty: note.ty,
                        slice: NoteSlice::Full,
                    }
                } else {
                    Surface::Solid
                },
                quad: if note.style == Style::Default {
                    view.rectangle(lane - note_style::TICK_HALF_WIDTH, lane + note_style::TICK_HALF_WIDTH, 1.0 - h, 1.0 + h, travel)
                } else {
                    Quad {
                        bottom_left: at(0.0, 1.0 + h),
                        bottom_right: at(note_style::TICK_HALF_WIDTH, 1.0),
                        top_left: at(-note_style::TICK_HALF_WIDTH, 1.0),
                        top_right: at(0.0, 1.0 - h),
                    }
                },
                color,
            });
        }
        action => {
            let slim = action.is_trace();
            let h = if slim {
                view.note_height * note_style::TRACE_HEIGHT_FACTOR
            } else {
                view.note_height
            };
            let left = lane - note.size;
            let right = lane + note.size;
            if note.style == Style::Default {
                push_sliced_note(out, view, note.ty, (left, right, travel, h), color, slim);
            } else {
                out.push(Shape {
                    surface: Surface::Solid,
                    quad: view.rectangle(left, right, 1.0 - h, 1.0 + h, travel),
                    color,
                });
            }
            if action.is_flick() {
                push_arrow(out, view, note, (lane, travel, h), alpha, t);
            }
        }
    }
}

fn push_sliced_note(
    out: &mut Vec<Shape>,
    view: &View,
    note_type: NoteType,
    (left, right, travel, h): (f64, f64, f64, f64),
    color: Rgba,
    slim: bool,
) {
    let half = (right - left) * 0.5;
    let lane = f64::midpoint(left, right);
    let edge = (if slim { NOTE_SLIM_EDGE_WIDTH } else { NOTE_EDGE_WIDTH }).min(half);
    out.push(Shape {
        surface: Surface::Note { ty: note_type, slice: NoteSlice::Left },
        quad: view.rectangle(left, left + edge, 1.0 - h, 1.0 + h, travel),
        color,
    });
    if right - left > edge * 2.0 + note_style::SMALLEST_MIDDLE_WIDTH {
        out.push(Shape {
            surface: Surface::Note { ty: note_type, slice: NoteSlice::Middle },
            quad: view.rectangle(left + edge, right - edge, 1.0 - h, 1.0 + h, travel),
            color,
        });
    }
    out.push(Shape {
        surface: Surface::Note { ty: note_type, slice: NoteSlice::Right },
        quad: view.rectangle(right - edge, right, 1.0 - h, 1.0 + h, travel),
        color,
    });
    if slim {
        let th = view.note_height * note_style::DIAMOND_HEIGHT_FACTOR;
        let diamond_action = if note_type.action == Action::TraceFlick { Action::TraceFlick } else { Action::Tick };
        out.push(Shape {
            surface: Surface::Note {
                ty: NoteType { action: diamond_action, ..note_type },
                slice: NoteSlice::Full,
            },
            quad: view.rectangle(lane - note_style::DIAMOND_HALF_WIDTH, lane + note_style::DIAMOND_HALF_WIDTH, 1.0 - th, 1.0 + th, travel),
            color,
        });
    }
}

fn push_arrow(
    out: &mut Vec<Shape>,
    view: &View,
    note: &Note,
    (lane, travel, h): (f64, f64, f64),
    alpha: f64,
    t: f64,
) {
    let lean = note.direction.lean();
    let down = note.direction.is_down();
    let bob = ((t * std::f64::consts::TAU * arrow_style::BOB_FREQUENCY).sin() * 0.5 + 0.5) * h * arrow_style::BOB_HEIGHT;
    let half = note.size.clamp(arrow_style::SMALLEST_SIZE, arrow_style::LARGEST_SIZE) * if lean != 0 { arrow_style::LEANING_WIDTH_FACTOR } else { arrow_style::STRAIGHT_WIDTH_FACTOR };
    let shift = f64::from(lean) * half * arrow_style::LEAN_SHIFT;
    let (base_line, tip_line) = if down {
        (1.0 - h * arrow_style::FAR_END - bob, 1.0 - h * arrow_style::NEAR_END - bob)
    } else {
        (1.0 - h * arrow_style::NEAR_END - bob, 1.0 - h * arrow_style::FAR_END - bob)
    };
    let at = |x: f64, line: f64| {
        let depth = view.depth(line, travel);
        view.transform(Vector2::new(x * view.width(depth), depth))
    };

    out.push(Shape {
        surface: Surface::Arrow {
            critical: note.ty.critical,
            lean,
            down,
        },
        quad: Quad {
            bottom_left: at(lane + shift - half, base_line),
            bottom_right: at(lane + shift + half, base_line),
            top_left: at(lane + shift - half, tip_line),
            top_right: at(lane + shift + half, tip_line),
        },
        color: with_alpha(rgb(palette::FLICK_ARROW), alpha),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::Chart;

    fn level(notes: &str) -> Chart {
        let text = format!(
            r##"{{"bgmOffset":0,"entities":[
            {{"archetype":"Initialization","data":[{{"name":"initialLife","value":1000}}]}},
            {{"archetype":"#BPM_CHANGE","data":[{{"name":"#BEAT","value":0}},{{"name":"#BPM","value":120}}]}}
            {notes}]}}"##
        );
        Chart::parse(&text).expect("test level parses")
    }

    #[test]
    #[ignore = "needs the local Ghost Train fixture"]
    fn draws_local_chart_through_the_song() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../test-data/ghost-train-30101.json"
        );
        let text = std::fs::read_to_string(path).expect("read local Ghost Train fixture");
        let scene = Scene::new(&Chart::parse(&text).expect("fixture parses"));
        let (mut busiest, mut slowest) = (0, std::time::Duration::ZERO);
        let mut time = 0.0;
        while time < scene.end_time() {
            let started = std::time::Instant::now();
            let shapes = build(&scene, time, Options::default());
            slowest = slowest.max(started.elapsed());
            busiest = busiest.max(shapes.len());
            for shape in &shapes {
                let q = shape.quad;
                assert!(
                    [q.bottom_left, q.bottom_right, q.top_left, q.top_right]
                        .iter()
                        .all(|v| v.x.is_finite() && v.y.is_finite()),
                    "at {time}"
                );
            }
            time += 0.25;
        }
        assert!(busiest > 3, "notes appear during the song");
        eprintln!("busiest frame {busiest} shapes, slowest build {slowest:?}");
    }

    #[test]
    fn empty_level_draws_the_stage() {
        let scene = Scene::new(&level(""));
        let shapes = build(&scene, 0.0, Options::default());
        assert_eq!(
            shapes.iter().map(|shape| shape.surface).collect::<Vec<_>>(),
            [Surface::Lane, Surface::Divisions, Surface::Judge]
        );
    }

    #[test]
    fn approaching_note_is_drawn_and_hit_note_is_not() {
        let scene = Scene::new(&level(
            r##",{"archetype":"NormalTapNote","data":[{"name":"#BEAT","value":2},{"name":"lane","value":0},{"name":"size","value":1.5}]}"##,
        ));
        let before = build(&scene, 0.5, Options::default()).len();
        let hit = build(&scene, 1.0, Options::default());
        assert!(hit.iter().any(|shape| shape.surface == Surface::HitRing(0)));
        assert_eq!(hit.last().unwrap().surface, Surface::Perfect);
        let mid = build(&scene, 1.16, Options::default());
        assert!(
            mid.iter()
                .any(|shape| matches!(shape.surface, Surface::HitRing(7 | 8)))
        );
        let after = build(&scene, 1.5, Options::default()).len();
        assert!(before > after, "note should be drawn before its hit time");
        assert_eq!(after, 3);
    }

    #[test]
    fn note_reaches_judge_line_at_hit_time() {
        let scene = Scene::new(&level(
            r##",{"archetype":"NormalTraceNote","data":[{"name":"#BEAT","value":2},{"name":"lane","value":0},{"name":"size","value":1}]}"##,
        ));
        let field = Field::new(16.0 / 9.0);
        let view = View::new(Camera::default(), field);
        let judge = view.point(0.0, 1.0).y;
        let shapes = build(&scene, 1.0 - 1e-6, Options::default());
        let note = shapes.last().expect("note drawn");
        let mid = f64::midpoint(note.quad.bottom_left.y, note.quad.top_left.y);
        assert!((mid - judge).abs() < 1e-3, "{mid} vs {judge}");
    }

    #[test]
    fn colors_follow_kind() {
        let critical = NoteType::parse("CriticalFlickNote").unwrap();
        assert_eq!(note_color(critical), rgb(0xff_c94a));
        let flick = NoteType::parse("NormalFlickNote").unwrap();
        assert_eq!(note_color(flick), rgb(0xff_5a8a));
        assert_eq!(segment_color(Base::None), None);
    }
}
