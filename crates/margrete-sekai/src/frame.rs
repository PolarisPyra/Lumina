//! Preview frames: the playfield at one moment as textured screen quads.
//!
//! [`build`] resolves the camera, stages, notes, slide connectors and simultaneous-note lines of
//! a [`Scene`] at a time and returns quads in Sonolus screen space (origin at the centre, y up,
//! 2 units high), in draw order. A renderer only has to map them to its own clip space.

// Rust guideline compliant 2026-10-09

use crate::ease::lerp;
use crate::kinds::{Action, Base, NoteType, Role, Style};
use crate::layout::{Camera, Field, NOTE_EDGE_W, NOTE_SLIM_EDGE_W, Quad, Vec2, View, preempt};
use crate::scene::{Mask, Note, Scene, StageState};
use crate::slide;

/// Linear RGBA color with straight alpha.
pub type Rgba = [f32; 4];

/// Note speed used when a group does not force one.
pub const DEFAULT_SPEED: f64 = 10.0;

/// Slices per connector; enough for smooth eases at preview sizes.
const CONNECTOR_SLICES: usize = 24;

/// Half-width of a lane divider, in lanes.
const DIVIDER_HALF_W: f64 = 0.015;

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
    SimLine,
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
            aspect: 16.0 / 9.0,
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
        Style::Neutral => rgb(0xb8_bcc6),
        Style::Red => rgb(0xff_5a5f),
        Style::Green => rgb(0x4b_e38e),
        Style::Blue => rgb(0x4f_8dff),
        Style::Yellow => rgb(0xff_d84a),
        Style::Purple => rgb(0xb0_6bff),
        Style::Cyan => rgb(0x4f_d1ff),
        Style::Black => rgb(0x2a_2a30),
    })
}

/// The body color of a note type in its default style.
#[must_use]
pub const fn note_color(ty: NoteType) -> [f32; 3] {
    match ty.action {
        Action::Damage | Action::HiddenDamageTick => rgb(0x8f_5bff),
        Action::Anchor => rgb(0x9a_a0ab),
        _ if ty.critical => rgb(0xff_c94a),
        Action::Flick | Action::TraceFlick => rgb(0xff_5a8a),
        Action::Tick | Action::HiddenTick => rgb(0x4b_e38e),
        _ if !matches!(ty.role, Role::Single) => rgb(0x4b_e38e),
        _ => rgb(0x4f_d1ff),
    }
}

/// The color of a connector segment base, or `None` when nothing is drawn.
#[must_use]
pub const fn segment_color(base: Base) -> Option<[f32; 3]> {
    match base {
        Base::None => None,
        Base::Normal => Some(rgb(0x4b_e38e)),
        Base::Critical => Some(rgb(0xff_c94a)),
        Base::Damage => Some(rgb(0x8f_5bff)),
        Base::Guide => Some(rgb(0xb8_bcc6)),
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
                size: 6.0,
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
    let mut out = Vec::with_capacity(256);
    for state in states.iter().filter(|s| s.visible) {
        push_stage(&mut out, &view, state);
    }
    push_connectors(&mut out, scene, &view, &states, t, options.speed);
    push_sim_lines(&mut out, scene, &view, &states, t, options.speed);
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
            let radius = (note.size * view.w_scale).clamp(0.12, 0.48);
            let color = style_color(note.style).unwrap_or_else(|| note_color(note.ty));
            let progress = age / HIT_DURATION;
            let alpha = stage.look.note_alpha * (1.0 - progress);
            if age < LANE_FLASH_DURATION {
                let flash_a = stage.look.note_alpha * 0.42 * (1.0 - age / LANE_FLASH_DURATION);
                out.push(Shape {
                    surface: Surface::LaneFlash,
                    quad: view.rect(lane - note.size, lane + note.size, view.lane_t, 1.0, 1.0),
                    color: with_alpha(color, flash_a),
                });
            }
            out.push(Shape {
                surface: Surface::HitRing(((progress * 16.0) as u8).min(15)),
                quad: billboard(center, radius, radius * 0.62),
                color: with_alpha(color, alpha),
            });
            out.push(Shape {
                surface: Surface::HitFlash,
                quad: billboard(center, radius * 1.8, 0.18 + progress * 0.22),
                color: with_alpha(color, alpha * (1.0 - progress).powi(3)),
            });
            latest = latest.min(age);
        }
    }
    push_active_slide_sustain(&mut out, scene, &view, &states, t);
    if latest < HIT_DURATION {
        let progress = latest / HIT_DURATION;
        let width = 0.34 + 0.06 * (1.0 - progress * 5.0).max(0.0);
        out.push(Shape {
            surface: Surface::Perfect,
            quad: billboard(Vec2::new(0.0, -0.36), width, width * 81.0 / 310.0),
            color: with_alpha(rgb(0xff_ffff), (1.0 - progress.powi(3)).max(0.0)),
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
        let Some(seg_note) = scene.note(c.segment_head) else {
            continue;
        };
        let segment = seg_note.segment;
        if !segment.is_active() || segment.is_fake() || c.active.is_none() {
            continue;
        }
        let Some(stage) = note_stage(states, head).filter(|s| s.look.note_alpha > 0.0) else {
            continue;
        };
        let (lane_h, lane_t) = (scene.lane_at(head, t), scene.lane_at(tail, t));
        let (_, interp) = slide::fractions(head.ease, (head.time, 0.0), (tail.time, 1.0), t);
        let lane = lerp(lane_h, lane_t, interp);
        let size = lerp(head.size, tail.size, interp).max(0.25);
        let critical = matches!(segment.base(), Base::Critical);
        let base_color = style_color(segment.style())
            .or(segment_color(segment.base()))
            .unwrap_or(rgb(0x4b_e38e));
        let pulse = 0.85 + 0.15 * (t * std::f64::consts::TAU * 5.0).sin();
        let alpha = stage.look.note_alpha * pulse;
        out.push(Shape {
            surface: Surface::LaneFlash,
            quad: view.rect(lane - size, lane + size, view.lane_t, 1.0, 1.0),
            color: with_alpha(base_color, alpha * 0.26),
        });
        let center = view.point(lane, 1.0);
        let radius = (size * view.w_scale).clamp(0.14, 0.44);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "modulo 4 frame index")]
        let frame = ((t * 16.0).rem_euclid(4.0)) as u8;
        out.push(Shape {
            surface: Surface::SlideSustain { critical, frame },
            quad: view.rect(lane - size, lane + size, 1.0 - view.note_h * 1.15, 1.0 + view.note_h * 1.15, 1.0),
            color: with_alpha(base_color, alpha * 0.9),
        });
        out.push(Shape {
            surface: Surface::HitFlash,
            quad: billboard(center, radius * 1.45, 0.14 + 0.04 * pulse),
            color: with_alpha(base_color, alpha * 0.65),
        });
    }
}

fn billboard(center: Vec2, w: f64, h: f64) -> Quad {
    let at = |x, y| Vec2::new(center.x + x, center.y + y);
    Quad {
        bl: at(-w, -h),
        br: at(w, -h),
        tl: at(-w, h),
        tr: at(w, h),
    }
}

fn push_stage(out: &mut Vec<Shape>, view: &View, state: &StageState) {
    let look = state.look;
    let (l, r) = (
        state.mask.lane - state.mask.size,
        state.mask.lane + state.mask.size,
    );
    let tint = style_color(Style::from_f64(f64::from(look.lane_color))).unwrap_or(rgb(0x12_1218));
    if look.full_width {
        out.push(Shape {
            surface: Surface::Solid,
            quad: view.judge_line(-40.0, 40.0),
            color: with_alpha(rgb(0xe8_ecf4), 0.9 * look.judge_alpha),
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
        color: with_alpha(tint, 0.92 * look.lane_alpha),
    });
    let standard = (l + 6.0).abs() < 1e-6 && (r - 6.0).abs() < 1e-6;
    if standard {
        out.push(Shape {
            surface: Surface::Divisions,
            quad: view.lanes(l, r),
            color: with_alpha(rgb(0xff_ffff), look.division_alpha),
        });
    } else {
        let first = l.ceil() as i64;
        let last = r.floor() as i64;
        for x in first..=last {
            #[expect(clippy::cast_precision_loss, reason = "lane indices are small")]
            let x = x as f64;
            let edge = (x - l).abs() < 1e-6 || (x - r).abs() < 1e-6;
            let alpha = if edge { 0.7 } else { 0.22 } * look.division_alpha;
            out.push(Shape {
                surface: Surface::Solid,
                quad: view.rect(
                    x - DIVIDER_HALF_W,
                    x + DIVIDER_HALF_W,
                    view.lane_t,
                    view.lane_b,
                    1.0,
                ),
                color: with_alpha(rgb(0xff_ffff), alpha),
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
        color: with_alpha(rgb(0xe8_ecf4), 0.85 * look.judge_alpha),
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
        let Some(seg_note) = scene.note(c.segment_head) else {
            continue;
        };
        let segment = seg_note.segment;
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
            1.0 + 0.14 * (t * std::f64::consts::TAU * 4.0).sin()
        } else {
            1.0
        };
        let alpha = (seg_note.segment_alpha
            * stage.look.note_alpha
            * if is_holding {
                0.86
            } else if active {
                0.72
            } else {
                0.48
            }
            * if segment.is_fake() { 0.6 } else { 1.0 }
            * pulse)
            .clamp(0.0, 1.0);
        let critical = matches!(segment.base(), Base::Critical);
        let tinted = segment.style() != Style::Default
            || !matches!(segment.base(), Base::Normal | Base::Critical);
        let color = if tinted {
            with_alpha(base_color, alpha)
        } else {
            with_alpha(rgb(0xff_ffff), alpha)
        };
        let start = head.time.max(t);
        let (lane_h, lane_t) = (scene.lane_at(head, t), scene.lane_at(tail, t));
        let span = |time: f64| {
            let (_, interp) = slide::fractions(head.ease, (head.time, 0.0), (tail.time, 1.0), time);
            (
                lerp(lane_h, lane_t, interp),
                lerp(head.size, tail.size, interp).max(0.0),
            )
        };
        let mut prev: Option<(f64, f64, f64)> = None;
        for i in 0..=CONNECTOR_SLICES {
            #[expect(clippy::cast_precision_loss, reason = "slice counts are small")]
            let time = lerp(start, tail.time, i as f64 / CONNECTOR_SLICES as f64);
            let Some(p) = progress(scene, head, t, time, speed) else {
                prev = None;
                continue;
            };
            let p = p.clamp(view.progress_start, 1.0);
            let (lane, size) = span(time);
            let point = (lane, size, view.travel(p));
            if let Some(a) = prev
                && (a.2 - point.2).abs() > 1e-9
            {
                out.push(Shape {
                    surface: Surface::Connector { critical, tinted },
                    quad: view.connector(a, point),
                    color,
                });
            }
            prev = Some(point);
        }
    }
}

fn push_sim_lines(
    out: &mut Vec<Shape>,
    scene: &Scene,
    view: &View,
    states: &[StageState],
    t: f64,
    speed: f64,
) {
    for &(a, b) in &scene.slides.sim_lines {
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
                surface: Surface::SimLine,
                quad: view.sim_line(pa, pb),
                color: with_alpha(rgb(0xff_ffff), 0.9 * alpha),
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
        * if note.ty.fake { 0.55 } else { 1.0 };
    let travel = view.travel(p);
    let lane = scene.lane_at(note, t);
    let base = style_color(note.style).unwrap_or_else(|| note_color(note.ty));
    let color = with_alpha(base, alpha);
    match note.ty.action {
        Action::Tick => {
            let h = view.note_h * 1.4;
            let at = |dx: f64, line: f64| {
                let depth = view.depth(line, travel);
                view.transform(Vec2::new((lane + dx) * view.width(depth), depth))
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
                    view.rect(lane - 0.35, lane + 0.35, 1.0 - h, 1.0 + h, travel)
                } else {
                    Quad {
                        bl: at(0.0, 1.0 + h),
                        br: at(0.35, 1.0),
                        tl: at(-0.35, 1.0),
                        tr: at(0.0, 1.0 - h),
                    }
                },
                color,
            });
        }
        action => {
            let slim = action.is_trace();
            let h = if slim {
                view.note_h * 0.55
            } else {
                view.note_h
            };
            let left = lane - note.size;
            let right = lane + note.size;
            if note.style == Style::Default {
                push_sliced_note(out, view, note.ty, (left, right, travel, h), color, slim);
            } else {
                out.push(Shape {
                    surface: Surface::Solid,
                    quad: view.rect(left, right, 1.0 - h, 1.0 + h, travel),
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
    ty: NoteType,
    (left, right, travel, h): (f64, f64, f64, f64),
    color: Rgba,
    slim: bool,
) {
    let half = (right - left) * 0.5;
    let lane = f64::midpoint(left, right);
    let edge = (if slim { NOTE_SLIM_EDGE_W } else { NOTE_EDGE_W }).min(half);
    out.push(Shape {
        surface: Surface::Note { ty, slice: NoteSlice::Left },
        quad: view.rect(left, left + edge, 1.0 - h, 1.0 + h, travel),
        color,
    });
    if right - left > edge * 2.0 + 1e-6 {
        out.push(Shape {
            surface: Surface::Note { ty, slice: NoteSlice::Middle },
            quad: view.rect(left + edge, right - edge, 1.0 - h, 1.0 + h, travel),
            color,
        });
    }
    out.push(Shape {
        surface: Surface::Note { ty, slice: NoteSlice::Right },
        quad: view.rect(right - edge, right, 1.0 - h, 1.0 + h, travel),
        color,
    });
    if slim {
        let th = view.note_h * 1.15;
        let diamond_action = if ty.action == Action::TraceFlick { Action::TraceFlick } else { Action::Tick };
        out.push(Shape {
            surface: Surface::Note {
                ty: NoteType { action: diamond_action, ..ty },
                slice: NoteSlice::Full,
            },
            quad: view.rect(lane - 0.32, lane + 0.32, 1.0 - th, 1.0 + th, travel),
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
    let bob = ((t * std::f64::consts::TAU * 2.5).sin() * 0.5 + 0.5) * h * 0.65;
    let half = note.size.clamp(0.45, 1.4) * if lean != 0 { 0.62 } else { 0.55 };
    let shift = f64::from(lean) * half * 0.28;
    let (base_line, tip_line) = if down {
        (1.0 - h * 4.4 - bob, 1.0 - h * 1.3 - bob)
    } else {
        (1.0 - h * 1.3 - bob, 1.0 - h * 4.4 - bob)
    };
    let at = |x: f64, line: f64| {
        let depth = view.depth(line, travel);
        view.transform(Vec2::new(x * view.width(depth), depth))
    };

    out.push(Shape {
        surface: Surface::Arrow {
            critical: note.ty.critical,
            lean,
            down,
        },
        quad: Quad {
            bl: at(lane + shift - half, base_line),
            br: at(lane + shift + half, base_line),
            tl: at(lane + shift - half, tip_line),
            tr: at(lane + shift + half, tip_line),
        },
        color: with_alpha(rgb(0xff_5a8a), alpha),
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
            "/testdata/ghost-train-30101.json"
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
                    [q.bl, q.br, q.tl, q.tr]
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
        let mid = f64::midpoint(note.quad.bl.y, note.quad.tl.y);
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
