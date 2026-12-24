//! AIR CRUSH, whose steps are judged one by one (`0xc4e6f0`).

use chunithm_charting::playback::CompiledNote;
use chunithm_game_data::judge_timing::AirInputKind;

use super::air::AirAttempt;
use super::evaluation::{Evaluation, Grade};
use super::sensors::Sensors;
use super::{Frame, Report, frames};
use crate::effects::HitEffectKind;
use crate::judgment::Judgment;
use crate::note_state::sustain_state;
use crate::note_judge::JudgeCue;

#[derive(Debug, Clone)]
pub(super) struct Ladder {
    head: AirAttempt,
    /// One for each tick.
    steps: Vec<AirAttempt>,
}

impl Ladder {
    pub(super) fn new(note: &CompiledNote) -> Self {
        Self { head: AirAttempt::default(), steps: vec![AirAttempt::default(); note.ticks.len()] }
    }

    pub(super) fn step(
        &mut self,
        frame: &Frame<'_>,
        sensors: &mut Sensors,
        index: usize,
        note: &CompiledNote,
        head_judged: bool,
        report: &mut Report<'_>,
    ) {
        if report.engine.states[index].judgment.is_none() {
            if head_judged {
                if let Some(evaluation) = self.head.step(frame, sensors, AirInputKind::Ladder, note.time) {
                    let note_state = &mut report.engine.states[index];
                    note_state.judgment = Some(evaluation.grade().judgment());
                    note_state.long_state = sustain_state::HELD;
                    report.judge(note, evaluation, true, HitEffectKind::AirCrush);
                    sound(evaluation, report);
                }
            } else if frame.current >= frames(note.time) {
                // Without steps it is only drawn.
                let note_state = &mut report.engine.states[index];
                note_state.judgment = Some(Judgment::JusticeCritical);
                note_state.long_state = sustain_state::HELD;
            }
        }
        let opens = frame.plan.air(AirInputKind::Ladder).fast.miss;
        for (tick_index, tick) in note.ticks.iter().enumerate().skip(report.engine.states[index].next_tick) {
            if frame.current - frames(tick.time) <= opens {
                break;
            }
            if report.engine.states[index].is_tick_judged(tick_index) {
                continue;
            }
            if let Some(evaluation) = self.steps[tick_index].step(frame, sensors, AirInputKind::Ladder, tick.time) {
                report.engine.states[index].mark_tick_judged(tick_index);
                report.tick(note, tick, evaluation.grade(), evaluation.detail(), HitEffectKind::AirCrush);
                sound(evaluation, report);
            }
        }
        let note_state = &mut report.engine.states[index];
        if note_state.judgment.is_some() && note_state.next_tick >= note.ticks.len() && frame.current >= frames(note.end_time) {
            note_state.long_state = sustain_state::DONE;
        }
    }
}

fn sound(evaluation: Evaluation, report: &mut Report<'_>) {
    if evaluation.grade() != Grade::Miss {
        report.sound(JudgeCue::Ladder, evaluation.grade());
    }
}
