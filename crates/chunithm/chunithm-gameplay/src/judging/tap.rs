//! TAP, EXTAP and the heads of HOLD and SLIDE (`0xc579e0`), and which note a lane belongs to.

use chunithm_charting::playback::{CompiledNote, PlayNoteKind};
use chunithm_game_data::judge_timing::LANE_COUNT;

use super::evaluation::{Evaluation, Grade};
use super::sensors::Sensors;
use super::{Frame, Report, frames};
use crate::effects::HitEffectKind;
use crate::note_judge::{JudgeCue, LoopCue, JudgeSound};

/// HOLDs and SLIDEs up to this long only make the sound of a TAP.
pub(super) const SHORT_LONG_FRAMES: f32 = 6.0;

/// The note each lane belongs to, by the whole frame it is in (`0xc57560`).
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct LaneOwners([Option<i32>; LANE_COUNT]);

impl LaneOwners {
    /// Gives `note` the lanes it is open in, unless an earlier note has them.
    pub(super) fn claim(&mut self, frame: &Frame<'_>, index: usize, note: &CompiledNote) {
        let windows = frame.plan.note(index);
        let time = frame.current - frames(note.time);
        if time < windows.opens || time >= windows.closes {
            return;
        }
        let claim = whole_frame(note);
        for (lane, window) in frame.plan.lanes(windows) {
            if window.is_open(time) && self.0[lane].is_none_or(|owner| claim < owner) {
                self.0[lane] = Some(claim);
            }
        }
    }

    fn belongs_to(&self, lane: usize, note: &CompiledNote) -> bool {
        self.0[lane] == Some(whole_frame(note))
    }
}

fn whole_frame(note: &CompiledNote) -> i32 {
    frames(note.time) as i32
}

/// What becomes of the press of `note` in this frame, `None` while it is still open.
fn press(frame: &Frame<'_>, sensors: &Sensors, owners: &LaneOwners, index: usize, note: &CompiledNote) -> Option<Evaluation> {
    let time = frame.current - frames(note.time);
    if frame.auto_play {
        return (time >= frame.autoplay_start()).then_some(Evaluation::JusticeHeaven);
    }
    let windows = frame.plan.note(index);
    if time < windows.opens {
        return None;
    }
    frame
        .plan
        .lanes(windows)
        .filter(|&(lane, window)| sensors.lane_pressed(lane) && window.is_open(time) && owners.belongs_to(lane, note))
        .map(|(_, window)| window.evaluate(time))
        .find(|evaluation| evaluation.is_hit())
        .or_else(|| (time >= windows.closes).then_some(Evaluation::Expired))
}

/// Judges a TAP, EXTAP or the head of a HOLD or SLIDE.
pub(super) fn step(
    frame: &Frame<'_>,
    sensors: &Sensors,
    owners: &LaneOwners,
    index: usize,
    note: &CompiledNote,
    report: &mut Report<'_>,
) {
    let Some(evaluation) = press(frame, sensors, owners, index, note) else { return };
    let judgment = evaluation.grade().judgment();
    let (effect, is_extended) = match note.kind {
        PlayNoteKind::ExTap(direction) => (HitEffectKind::ExTap(direction), true),
        _ if note.ex_head => (HitEffectKind::ExTap(note.ex_direction), true),
        _ => (HitEffectKind::Tap, false),
    };
    report.engine.states[index].judgment = Some(judgment);
    report.judge(note, evaluation, false, effect);
    // A long that is not over right away sounds for as long as it is held (`0xc67d50`, `0xc4d6e0`).
    let looping = long_cue(note.kind).filter(|_| frames(note.end_time - note.time) > SHORT_LONG_FRAMES);
    if let Some(cue) = looping {
        report.sounds.push(JudgeSound::LongStart { note: index as u32, cue, judgment });
    }
    let is_hit = evaluation.grade() != Grade::Miss;
    if looping.is_none() || !is_hit {
        report.sound(JudgeCue::Tap, evaluation.grade());
    }
    if is_hit {
        if is_extended {
            report.sounds.push(JudgeSound::ExTap);
        }
        report.light(note.lane, note.width, judgment);
    }
}

/// The looping sound of a ground long.
pub(super) const fn long_cue(kind: PlayNoteKind) -> Option<LoopCue> {
    match kind {
        PlayNoteKind::Hold => Some(LoopCue::Hold),
        PlayNoteKind::Slide => Some(LoopCue::Slide),
        _ => None,
    }
}
