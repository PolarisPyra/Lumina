//! FLICK: a press, then a slash (`0xc5cb20`, `0xc5cdc0`).

use chunithm_charting::playback::CompiledNote;
use chunithm_game_data::judge_timing::LANE_COUNT;

use super::evaluation::{Evaluation, Grade};
use super::sensors::Sensors;
use super::windows::covered_lanes;
use super::{Frame, Report, frames};
use crate::effects::HitEffectKind;
use crate::judgment::TimingDetail;
use crate::note_judge::JudgeCue;

/// The grade for the grades of the press and the slash added up (`0x1c6ddd0`).
const COMBINED: [Grade; 9] = [
    Grade::Miss,
    Grade::Attack,
    Grade::Attack,
    Grade::Justice,
    Grade::Justice,
    Grade::JusticeHeaven,
    Grade::JusticeHeaven,
    Grade::JusticeHeaven,
    Grade::JusticeHeaven,
];
/// The lowest sum of a completed slash. Anything below comes out late.
const LOWEST_SUM: usize = 3;

/// A side of the field a slash can leave by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldEdge {
    Left,
    Right,
}

/// The way of the fingers on some of the sensors.
#[derive(Debug, Clone, Copy, Default)]
struct Track {
    position: Option<f32>,
    leftmost: f32,
    rightmost: f32,
    /// The side of the field a finger touches, if the note reaches it.
    edge: Option<FieldEdge>,
}

impl Track {
    /// Takes in the mean position of the held lanes. Returns the way of a finished slash.
    fn follow(&mut self, held: Option<f32>, edge: Option<FieldEdge>, travel: f32) -> Option<FieldEdge> {
        let position = match (held, self.edge) {
            (Some(position), _) => {
                self.edge = edge;
                Some(position)
            }
            // A finger that leaves at a side of the field has slashed past it.
            (None, Some(left_by)) => {
                self.edge = None;
                Some(if left_by == FieldEdge::Left { -0.5 } else { LANE_COUNT as f32 + 0.5 })
            }
            (None, None) => self.position,
        }?;
        if self.position.replace(position).is_none() {
            self.leftmost = position;
            self.rightmost = position;
        }
        if position < self.leftmost {
            self.leftmost = position;
            if (self.rightmost - position).abs() >= travel {
                return Some(FieldEdge::Left);
            }
        } else if position > self.rightmost {
            self.rightmost = position;
            if (position - self.leftmost).abs() >= travel {
                return Some(FieldEdge::Right);
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Flick {
    pressed: Option<Evaluation>,
    /// Either sensor of a lane, then each row alone.
    tracks: [Track; 3],
}

impl Flick {
    pub(super) const fn is_pressed(&self) -> bool {
        self.pressed.is_some()
    }

    /// `slashes_left` is the way autoplay slashes next; it changes with every FLICK (`0x1c6dd74`).
    pub(super) fn step(&mut self, frame: &Frame<'_>, sensors: &Sensors, index: usize, note: &CompiledNote, slashes_left: &mut bool, report: &mut Report<'_>) {
        let time = frame.current - frames(note.time);
        if frame.auto_play {
            if time >= frame.autoplay_start() {
                let effect = if *slashes_left { HitEffectKind::FlickLeft } else { HitEffectKind::FlickRight };
                *slashes_left = !*slashes_left;
                report.sound(JudgeCue::Tap, Grade::JusticeHeaven);
                finish(index, note, Evaluation::JusticeHeaven, effect, report);
            }
            return;
        }
        let windows = frame.plan.note(index);
        if time < windows.opens {
            return;
        }
        if self.pressed.is_none() {
            if time >= windows.closes {
                finish(index, note, Evaluation::LateMiss, HitEffectKind::FlickLeft, report);
                return;
            }
            self.pressed = frame
                .plan
                .lanes(windows)
                .filter(|&(lane, _)| sensors.lane_pressed(lane))
                .map(|(_, window)| window.evaluate(time))
                .find(|evaluation| evaluation.is_hit());
            if let Some(pressed) = self.pressed {
                report.sound(JudgeCue::Tap, pressed.grade());
            }
        }
        let Some(pressed) = self.pressed else { return };
        if time >= windows.slash_closes {
            finish(index, note, Evaluation::LateAttack, HitEffectKind::FlickLeft, report);
            return;
        }
        if let Some(way) = self.slash(frame, sensors, note) {
            let slash = frame.plan.slash(windows).map_or(Grade::Miss, |window| window.evaluate(time).grade());
            let effect = if way == FieldEdge::Left { HitEffectKind::FlickLeft } else { HitEffectKind::FlickRight };
            finish(index, note, combine(pressed, slash), effect, report);
        }
    }

    fn slash(&mut self, frame: &Frame<'_>, sensors: &Sensors, note: &CompiledNote) -> Option<FieldEdge> {
        let area = frame.timing.flick_area(note.width as usize);
        let margin = (area.width - note.width + 1) / 2;
        let lanes = covered_lanes(note.lane - margin, note.width + 2 * margin);
        let last = LANE_COUNT - 1;
        let mut finished = None;
        for (track, row) in self.tracks.iter_mut().zip([None, Some(0), Some(1)]) {
            let is_held = |lane: usize| row.map_or_else(|| sensors.lane_held(lane), |row| sensors.sensor_held(lane, row));
            let (count, sum) = lanes.clone().filter(|&lane| is_held(lane)).fold((0, 0), |(count, sum), lane| (count + 1, sum + lane));
            let held = (count > 0).then(|| sum as f32 / count as f32 + 0.5);
            let edge = if note.lane == 0 && is_held(0) {
                Some(FieldEdge::Left)
            } else if note.lane + note.width == LANE_COUNT as i32 && is_held(last) {
                Some(FieldEdge::Right)
            } else {
                None
            };
            let way = track.follow(held, edge, area.travel);
            finished = finished.or(way);
        }
        finished
    }
}

/// The result of a completed slash from the press and the grade of the slash.
fn combine(pressed: Evaluation, slash: Grade) -> Evaluation {
    let sum = pressed.grade() as usize + slash as usize;
    let is_late = sum < LOWEST_SUM || pressed.detail() == TimingDetail::Late;
    let side = |fast, late| if is_late { late } else { fast };
    match COMBINED[sum.max(LOWEST_SUM)] {
        Grade::Miss => side(Evaluation::FastMiss, Evaluation::LateMiss),
        Grade::Attack => side(Evaluation::FastAttack, Evaluation::LateAttack),
        Grade::Justice => side(Evaluation::FastJustice, Evaluation::LateJustice),
        Grade::JusticeCritical => side(Evaluation::FastJusticeCritical, Evaluation::LateJusticeCritical),
        Grade::JusticeHeaven => Evaluation::JusticeHeaven,
    }
}

fn finish(index: usize, note: &CompiledNote, evaluation: Evaluation, effect: HitEffectKind, report: &mut Report<'_>) {
    let grade = evaluation.grade();
    report.engine.states[index].judgment = Some(grade.judgment());
    report.judge(note, evaluation, false, effect);
    if grade == Grade::Miss {
        report.sound(JudgeCue::Tap, grade);
    } else {
        report.sound(JudgeCue::Flick, grade);
        report.light(note.lane, note.width, grade.judgment());
    }
}
