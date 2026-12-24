//! DAMAGE: a note not to touch (`0xc5b8a0`).

use chunithm_charting::playback::CompiledNote;

use super::evaluation::Evaluation;
use super::sensors::Sensors;
use super::windows::covered_lanes;
use super::{Frame, Report, frames};
use crate::effects::HitEffectKind;
use crate::judgment::Judgment;
use crate::score::note_category;
use crate::note_judge::{JudgeCue, JudgeSound};

/// How long a DAMAGE note has been touched, in frames.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Mine {
    touched: f32,
}

impl Mine {
    pub(super) fn step(&mut self, frame: &Frame<'_>, sensors: &Sensors, index: usize, note: &CompiledNote, report: &mut Report<'_>) {
        let rules = &frame.timing.mine;
        let start = frames(note.time) + rules.offset + frame.judge_offset;
        let time = frame.current - start;
        if frame.auto_play {
            if time >= frame.timing.offsets.autoplay {
                avoid(index, note, report);
            }
            return;
        }
        if time < rules.begin {
            return;
        }
        let held = || covered_lanes(note.lane, note.width).filter(|&lane| sensors.lane_held(lane));
        let overlap = time.min(rules.end) - (frame.previous - start).max(rules.begin);
        if overlap > 0.0 && held().next().is_some() {
            self.touched += overlap;
        }
        if time < 0.0 {
            return;
        }
        if (rules.end - time).max(0.0) + self.touched < rules.touch_limit {
            avoid(index, note, report);
        } else if self.touched >= rules.touch_limit {
            let (count, sum) = held().fold((0, 0), |(count, sum), lane| (count + 1, sum + lane));
            let lane = if count > 0 {
                sum as f64 / f64::from(count) + 0.5
            } else {
                f64::from(note.width).mul_add(0.5, f64::from(note.lane))
            };
            report.engine.states[index].judgment = Some(Judgment::Miss);
            report.hit_at(note, lane, note_category::TAP, HitEffectKind::Damage, Judgment::Miss);
            report.sounds.push(JudgeSound::Damage);
        }
    }
}

fn avoid(index: usize, note: &CompiledNote, report: &mut Report<'_>) {
    report.engine.states[index].judgment = Some(Judgment::JusticeCritical);
    report.judge(note, Evaluation::JusticeHeaven, false, HitEffectKind::Tap);
    report.sound(JudgeCue::Tap, Evaluation::JusticeHeaven.grade());
}
