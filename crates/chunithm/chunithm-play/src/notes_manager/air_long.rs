//! The bodies of AIR HOLD (`0xc5ec40`) and AIR SLIDE (`0xc62c50`).

use chunithm_fumen::playback::{CompiledNote, LongTick, LongTickKind, PlayNoteKind};
use chunithm_data::judge_timing::AirInputKind;

use super::air::AirAttempt;
use super::evaluation::Grade;
use super::keep::KeepTracker;
use super::sensors::Sensors;
use super::windows::air_input_kind;
use super::{Frame, Report, frames};
use crate::effects::HitEffectKind;
use crate::judgment::{Judgment, TimingDetail};
use crate::note_state::sustain_state;
use crate::note_judge::{JudgeCue, LoopCue, JudgeSound};

#[derive(Debug, Clone)]
pub(super) struct AirLong {
    keep: KeepTracker,
    /// Where the window of the AIR at its start opens.
    opens: f32,
    /// Whether the hand was away, or moved, since then. Only a hand that comes to the note holds it.
    arrived: bool,
    action: AirAttempt,
    /// Whether an AIR starts it, which also starts its sound.
    has_head: bool,
}

const fn is_action(tick: &LongTick) -> bool {
    matches!(tick.kind, LongTickKind::AirAction | LongTickKind::AirActionEnd)
}

impl AirLong {
    pub(super) fn new(frame: &Frame<'_>, index: usize, note: &CompiledNote, is_running: bool) -> Self {
        // An AIR HOLD follows right behind the AIR it starts with.
        let head = index.checked_sub(1).and_then(|before| match frame.chart.notes[before].kind {
            PlayNoteKind::Air { down, seat, chains_air_long: true, .. } => Some(air_input_kind(down, seat)),
            _ => None,
        });
        let kind = head.unwrap_or(AirInputKind::Action);
        let opens = frame.plan.air(kind).fast.miss;
        let rules = &frame.timing.air_hold;
        let mut keep = KeepTracker::new(rules.release, rules.offset, opens, frames(note.end_time - note.time));
        if is_running {
            keep.resume(frame.current - frames(note.time) - rules.offset);
        }
        Self { keep, opens, arrived: is_running, action: AirAttempt::default(), has_head: head.is_some() }
    }

    pub(super) fn step(&mut self, frame: &Frame<'_>, sensors: &mut Sensors, index: usize, note: &CompiledNote, report: &mut Report<'_>) {
        let time = frame.current - frame.timing.air_hold.offset - frames(note.time);
        if time < self.opens {
            return;
        }
        let is_raised = sensors.hand_raised();
        self.arrived |= !is_raised || sensors.air_fired(AirInputKind::Action);
        let held = frame.auto_play || (time >= 0.0 && self.arrived && is_raised);
        let is_kept = self.keep.update(time, held);
        if time < 0.0 {
            return;
        }
        sensors.use_air();
        let note_state = &mut report.engine.states[index];
        if note_state.judgment.is_none() {
            note_state.judgment = Some(Judgment::JusticeCritical);
            if !self.has_head {
                report.sounds.push(JudgeSound::LongStart { note: index as u32, cue: LoopCue::AirHold, judgment: Judgment::JusticeCritical });
            }
        }
        let state = if is_kept { sustain_state::HELD } else { sustain_state::RELEASED };
        if std::mem::replace(&mut report.engine.states[index].long_state, state) != state {
            report.sounds.push(JudgeSound::LongHeld { note: index as u32, held: is_kept });
        }
        self.close_tick(frame, index, note, report);
        self.judge_action(frame, sensors, index, note, report);

        let note_state = &mut report.engine.states[index];
        if note_state.next_tick >= note.ticks.len() && frame.current >= frames(note.end_time) {
            note_state.long_state = sustain_state::DONE;
            report.sounds.push(JudgeSound::LongEnd { note: index as u32 });
            if is_kept {
                report.engine.push_air_hold_end_flash(note);
            }
        }
    }

    /// The first tick not judged yet that is, or is not, an AIR ACTION.
    fn next_tick<'a>(index: usize, note: &'a CompiledNote, action: bool, report: &Report<'_>) -> Option<(usize, &'a LongTick)> {
        let note_state = &report.engine.states[index];
        note.ticks
            .iter()
            .enumerate()
            .skip(note_state.next_tick)
            .find(|&(tick_index, tick)| is_action(tick) == action && !note_state.is_tick_judged(tick_index))
    }

    fn close_tick(&mut self, frame: &Frame<'_>, index: usize, note: &CompiledNote, report: &mut Report<'_>) {
        let Some((tick_index, tick)) = Self::next_tick(index, note, false, report) else { return };
        if frames(tick.time) + frame.judge_offset + frame.timing.air_hold.offset > frame.current {
            return;
        }
        let grade = self.keep.grade();
        self.keep.close_stretch();
        report.engine.states[index].mark_tick_judged(tick_index);
        let is_slide = matches!(note.kind, PlayNoteKind::AirSlide { .. });
        report.tick(note, tick, grade, TimingDetail::Exact, if is_slide { HitEffectKind::AirSlideTick } else { HitEffectKind::AirHoldTick });
    }

    fn judge_action(&mut self, frame: &Frame<'_>, sensors: &mut Sensors, index: usize, note: &CompiledNote, report: &mut Report<'_>) {
        let Some((tick_index, tick)) = Self::next_tick(index, note, true, report) else { return };
        let Some(evaluation) = self.action.step(frame, sensors, AirInputKind::Action, tick.time) else { return };
        self.action = AirAttempt::default();
        report.engine.states[index].mark_tick_judged(tick_index);
        let effect = if tick.kind == LongTickKind::AirActionEnd { HitEffectKind::AirActionEnd } else { HitEffectKind::AirAction };
        report.tick(note, tick, evaluation.grade(), evaluation.detail(), effect);
        if evaluation.grade() != Grade::Miss {
            report.sound(JudgeCue::AirAction, evaluation.grade());
        }
    }
}
