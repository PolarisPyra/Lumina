//! Everything a hand in the air hits: AIR, AIR ACTION and the steps of AIR CRUSH (`0xc577c0`,
//! `0xc547b0`).

use chunithm_charting::playback::{AirSeat, CompiledNote};
use chunithm_game_data::judge_timing::AirInputKind;

use super::evaluation::{Evaluation, Grade};
use super::sensors::Sensors;
use super::windows::air_input_kind;
use super::{Frame, Report, frames};
use crate::effects::HitEffectKind;
use crate::note_judge::{JudgeCue, LoopCue, JudgeSound};

/// The best movement so far for something hit in the air. It is not judged before its time, and
/// waits for as long as another movement could still be better.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct AirAttempt {
    best: Evaluation,
}

impl AirAttempt {
    /// Takes in one frame for something at `note_time`. Returns how it is judged once it is.
    pub(super) fn step(&mut self, frame: &Frame<'_>, sensors: &mut Sensors, kind: AirInputKind, note_time: f64) -> Option<Evaluation> {
        let window = frame.plan.air(kind);
        let time = frame.current - frames(note_time);
        if time <= window.fast.miss {
            return None;
        }
        sensors.use_air();
        if frame.auto_play {
            return (time >= window.centre).then_some(Evaluation::JusticeHeaven);
        }
        let now = window.evaluate(time);
        let result = if self.best.priority() > now.priority() {
            Some(self.best)
        } else if sensors.air_fired(kind) {
            self.best = now;
            Some(now)
        } else {
            None
        };
        if time < window.centre {
            None
        } else if self.best == Evaluation::JusticeHeaven {
            Some(self.best)
        } else if time >= window.late.miss {
            Some(Evaluation::Expired)
        } else {
            result.filter(|evaluation| evaluation.is_hit())
        }
    }
}

/// Judges an AIR note, which is also the head of an AIR HOLD or AIR SLIDE.
pub(super) fn step(
    attempt: &mut AirAttempt,
    frame: &Frame<'_>,
    sensors: &mut Sensors,
    index: usize,
    note: &CompiledNote,
    (down, seat, starts_long): (bool, AirSeat, bool),
    report: &mut Report<'_>,
) {
    let Some(evaluation) = attempt.step(frame, sensors, air_input_kind(down, seat), note.time) else { return };
    let grade = evaluation.grade();
    report.engine.states[index].judgment = Some(grade.judgment());
    report.judge(note, evaluation, true, if down { HitEffectKind::AirDown } else { HitEffectKind::AirUp });
    if !starts_long {
        report.sound(if down { JudgeCue::AirDown } else { JudgeCue::AirUp }, grade);
        return;
    }
    if grade != Grade::Miss {
        report.sound(JudgeCue::AirHoldIn, grade);
    }
    // The long is the note right behind. It sounds from here on, whatever the grade (`0xc602f0`).
    report.sounds.push(JudgeSound::LongStart { note: index as u32 + 1, cue: LoopCue::AirHold, judgment: grade.judgment() });
}
