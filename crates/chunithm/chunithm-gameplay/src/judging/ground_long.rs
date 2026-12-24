//! The bodies of HOLD (`0xc666c0`) and SLIDE (`0xc4a950`).

use chunithm_charting::playback::{CompiledNote, LongTickKind, PlayNoteKind};
use chunithm_game_data::judge_timing::LANE_COUNT;

use super::evaluation::Grade;
use super::keep::KeepTracker;
use super::sensors::{Sensors, lane_sensors};
use super::slide_zone::{Zone, slide_zones};
use super::windows::covered_lanes;
use super::{Frame, Report, frames};
use crate::effects::HitEffectKind;
use crate::judgment::TimingDetail;
use crate::note_state::sustain_state;
use crate::note_judge::{JudgeCue, JudgeSound};

/// How a held HOLD or SLIDE is going.
#[derive(Debug, Clone)]
pub(super) struct GroundLong {
    keep: KeepTracker,
    /// The frame a HOLD came into play: only sensors let go since then may hold it.
    since: u64,
    /// The sensors that may hold a SLIDE, which only counts while their lane is part of it.
    allowed: u32,
    finished: bool,
}

/// What a frame did to the ticks of a long.
#[derive(Debug, Clone, Copy, Default)]
struct ClosedTick {
    grade: Option<Grade>,
    is_end: bool,
}

impl GroundLong {
    pub(super) fn new(frame: &Frame<'_>, sensors: &Sensors, index: usize, note: &CompiledNote, is_running: bool) -> Self {
        let keep = &frame.timing.keep;
        let opens = frame.plan.note(index).opens;
        let mut keep = KeepTracker::new(keep.release, keep.offset, opens, frames(note.end_time - note.time));
        if is_running {
            keep.resume(frame.current - frames(note.time) - frame.judge_offset);
        }
        Self { keep, since: if is_running { 0 } else { sensors.step() }, allowed: if is_running { u32::MAX } else { 0 }, finished: false }
    }

    pub(super) fn step(
        &mut self,
        frame: &Frame<'_>,
        sensors: &mut Sensors,
        index: usize,
        note: &CompiledNote,
        report: &mut Report<'_>,
    ) {
        if !self.finished {
            let time = frame.current - frames(note.time) - frame.judge_offset;
            if note.kind == PlayNoteKind::Hold {
                self.step_hold(frame, sensors, index, note, time, report);
            } else {
                self.step_slide(frame, sensors, index, note, time, report);
            }
        }
        let note_state = &mut report.engine.states[index];
        if self.finished && note_state.judgment.is_some() {
            note_state.long_state = sustain_state::DONE;
        }
    }

    fn step_hold(&mut self, frame: &Frame<'_>, sensors: &mut Sensors, index: usize, note: &CompiledNote, time: f32, report: &mut Report<'_>) {
        let mut held = frame.auto_play;
        if time >= 0.0 {
            let allowed = sensors.freed_since(self.since);
            for lane in covered_lanes(note.lane, note.width) {
                held |= sensors.hold_with(lane, allowed);
            }
        }
        let is_kept = self.keep.update(time, held);
        if time < 0.0 {
            return;
        }
        self.sound_steps_ahead(frame, index, note, report);
        let closed = self.close_tick(frame, index, note, report);
        if let Some(grade) = closed.grade
            && closed.is_end
            && grade != Grade::Miss
            && missed_step_sound(index, report)
        {
            report.sound(JudgeCue::HoldStep, grade);
        }
        self.finish_frame(index, note, is_kept, report);
    }

    fn step_slide(&mut self, frame: &Frame<'_>, sensors: &mut Sensors, index: usize, note: &CompiledNote, time: f32, report: &mut Report<'_>) {
        let Some(head) = note.path.first() else {
            self.finished = true;
            return;
        };
        if time < frame.timing.slide_area(head.width.round() as usize).trigger_fast {
            return;
        }
        let zones = slide_zones(note, frame.timing, frame.judge_offset, frame.current);
        let free = sensors.free_sensors();
        let mut held = frame.auto_play;
        for (lane, zone) in zones.into_iter().enumerate().take(LANE_COUNT) {
            let sensors_of_lane = lane_sensors(lane);
            if zone < Zone::TriggerFast {
                self.allowed &= !sensors_of_lane;
                continue;
            }
            self.allowed |= free & sensors_of_lane;
            if zone == Zone::Area {
                held |= sensors.hold_with(lane, self.allowed);
            }
        }
        let is_kept = self.keep.update(time, held);
        self.sound_steps_ahead(frame, index, note, report);
        let closed = self.close_tick(frame, index, note, report);
        self.sound_late_steps(frame, index, note, closed, report);
        if time >= 0.0 || self.is_exhausted(index, note, report) {
            self.finish_frame(index, note, is_kept, report);
        }
    }

    /// The sounds of relays and the end come a little before their time, if the long is held then.
    fn sound_steps_ahead(&self, frame: &Frame<'_>, index: usize, note: &CompiledNote, report: &mut Report<'_>) {
        let due = frame.current - frame.timing.keep.sound_effect_offset - frame.judge_offset;
        let grade = self.keep.grade();
        loop {
            let note_state = &mut report.engine.states[index];
            let step = note_state.next_step_sound_effect;
            if note.step_times.get(step).is_none_or(|&time| frames(time) > due) {
                break;
            }
            note_state.next_step_sound_effect += 1;
            if grade != Grade::Miss {
                note_state.step_sound_effect_sounded |= 1 << (step - note_state.next_step_end);
                report.sound(step_cue(note), grade);
            }
        }
    }

    /// Passes the relays and the end of a SLIDE whose time has come. One that made no sound ahead
    /// of time makes it now, if this very frame judged a tick as held.
    fn sound_late_steps(&self, frame: &Frame<'_>, index: usize, note: &CompiledNote, closed: ClosedTick, report: &mut Report<'_>) {
        loop {
            let note_state = &mut report.engine.states[index];
            let step = note_state.next_step_end;
            if step >= note_state.next_step_sound_effect
                || note.step_times.get(step).is_none_or(|&time| frames(time) + frame.judge_offset > frame.current)
            {
                break;
            }
            note_state.next_step_end += 1;
            let has_sounded = note_state.step_sound_effect_sounded & 1 != 0;
            note_state.step_sound_effect_sounded >>= 1;
            if let Some(grade) = closed.grade
                && grade != Grade::Miss
                && !has_sounded
            {
                report.sound(JudgeCue::SlideStep, grade);
            }
        }
    }

    /// Judges the next tick if its time has come. The game judges no more than one a frame.
    fn close_tick(&mut self, frame: &Frame<'_>, index: usize, note: &CompiledNote, report: &mut Report<'_>) -> ClosedTick {
        let note_state = &mut report.engine.states[index];
        let counted = note.ticks.get(note_state.next_tick);
        let uncounted = note.uncounted_ticks.get(note_state.next_uncounted).copied();
        let time = match (counted, uncounted) {
            (Some(tick), Some(other)) => tick.time.min(other),
            (Some(tick), None) => tick.time,
            (None, Some(other)) => other,
            (None, None) => return ClosedTick::default(),
        };
        if frames(time) + frame.judge_offset > frame.current {
            return ClosedTick::default();
        }
        let grade = self.keep.grade();
        self.keep.close_stretch();
        let closed = ClosedTick { grade: Some(grade), is_end: time >= note.end_time };
        match counted {
            Some(tick) if uncounted.is_none_or(|other| tick.time <= other) => {
                note_state.next_tick += 1;
                report.tick(note, tick, grade, TimingDetail::Exact, HitEffectKind::HoldSlideTick);
                if tick.kind != LongTickKind::SustainTick && grade != Grade::Miss {
                    report.light(tick.lane.round() as i32, tick.width.round() as i32, grade.judgment());
                }
            }
            _ => note_state.next_uncounted += 1,
        }
        closed
    }

    fn is_exhausted(&self, index: usize, note: &CompiledNote, report: &Report<'_>) -> bool {
        let note_state = &report.engine.states[index];
        note_state.next_tick >= note.ticks.len() && note_state.next_uncounted >= note.uncounted_ticks.len()
    }

    fn finish_frame(&mut self, index: usize, note: &CompiledNote, is_kept: bool, report: &mut Report<'_>) {
        let state = if is_kept { sustain_state::HELD } else { sustain_state::RELEASED };
        let changed = std::mem::replace(&mut report.engine.states[index].long_state, state) != state;
        if self.is_exhausted(index, note, report) {
            self.finished = true;
            report.sounds.push(JudgeSound::LongEnd { note: index as u32 });
        } else if changed {
            report.sounds.push(JudgeSound::LongHeld { note: index as u32, held: is_kept });
        }
    }}

/// Whether the sound of a HOLD's end was due but the HOLD was not held then.
fn missed_step_sound(index: usize, report: &Report<'_>) -> bool {
    let note_state = &report.engine.states[index];
    note_state.next_step_sound_effect > 0 && note_state.step_sound_effect_sounded == 0
}

const fn step_cue(note: &CompiledNote) -> JudgeCue {
    if matches!(note.kind, PlayNoteKind::Hold) { JudgeCue::HoldStep } else { JudgeCue::SlideStep }
}
