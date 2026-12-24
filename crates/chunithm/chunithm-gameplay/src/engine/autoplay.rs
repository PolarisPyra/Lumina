//! Autoplay: judges every note at its own time.

use chunithm_charting::playback::{CompiledChart, CompiledNote, LongTickKind, PlayNoteKind};
use crate::effects::{HitEffectKind, HitFlash, LaneGlowKind, flick_effect_kind};
use crate::frame_timing::{AUTOPLAY_LEAD, STEP_SOUND_EFFECT_LEAD};
use crate::judgment::{Judgment, TimingDetail};
use crate::note_state::{step_sound, sustain_state};
use crate::sound_event::SoundEvent;
use lumina_play_settings::PlaySettings;
use super::{GameEngine, JUSTICE_CRITICAL_FLASH_COLOR, MAX_FLASHES};

/// Added to the time notes are picked up to, to absorb rounding.
const SAME_TIME_TOLERANCE_SECONDS: f64 = 1e-6;
impl GameEngine {
    #[expect(clippy::too_many_lines, reason = "handles autoplay for all note kinds in one pass")]
    pub(super) fn step_autoplay(
        &mut self,
        chart: &CompiledChart,
        judge_time: f64,
        air_offset: f64,
        settings: &PlaySettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let max_t = judge_time.max(judge_time - air_offset) + AUTOPLAY_LEAD + SAME_TIME_TOLERANCE_SECONDS;
        let high = chart.notes.partition_point(|n| n.time <= max_t).min(self.states.len());
        let low = self.judge_floor.min(high);

        let mut events = std::mem::take(&mut self.autoplay_events);
        events.clear();
        for index in low..high {
            let note = &chart.notes[index];
            let note_state = &self.states[index];
            let is_air = matches!(
                note.kind,
                PlayNoteKind::Air { .. }
                    | PlayNoteKind::AirHold { .. }
                    | PlayNoteKind::AirSlide { .. }
                    | PlayNoteKind::AirCrush { .. }
            );
            let head_t = if is_air { judge_time - air_offset } else { judge_time } + AUTOPLAY_LEAD;
            let tick_t = if is_air { head_t } else { judge_time };
            if note_state.judgment.is_none() && note.time <= head_t {
                events.push((index, None));
            }
            let mut ti = note_state.next_tick;
            while ti < note.ticks.len() && note.ticks[ti].time <= tick_t {
                events.push((index, Some(ti)));
                ti += 1;
            }
        }

        for &(index, tick_index) in &events {
            let note = &chart.notes[index];
            match tick_index {
                None => {
                    self.states[index].judgment = Some(Judgment::JusticeCritical);
                    match note.kind {
                        PlayNoteKind::Tap => {
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                HitEffectKind::Tap,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::ExTap(direction) => {
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                HitEffectKind::ExTap(direction),
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            sounds.push(SoundEvent::ExTap);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::Flick(direction) => {
                            let effect = flick_effect_kind(direction, note.lane, note.width);
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                effect,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            sounds.push(SoundEvent::Flick);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::Damage => {
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                HitEffectKind::Tap,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                        }
                        PlayNoteKind::Hold | PlayNoteKind::Slide => {
                            self.states[index].long_state = sustain_state::HELD;
                            self.states[index].ever_held = true;
                            let effect = if note.ex_head { HitEffectKind::ExTap(note.ex_direction) } else { HitEffectKind::Tap };
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                effect,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            if note.ex_head {
                                sounds.push(SoundEvent::ExTap);
                            }
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::Air { down, .. } => {
                            let effect = if down { HitEffectKind::AirDown } else { HitEffectKind::AirUp };
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                true,
                                effect,
                                settings,
                                sounds,
                            );
                            sounds.push(if down { SoundEvent::AirDown } else { SoundEvent::AirUp });
                        }
                        PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => {
                            self.states[index].long_state = sustain_state::HELD;
                            self.states[index].ever_held = true;
                            sounds.push(SoundEvent::AirHold);
                        }
                        PlayNoteKind::AirCrush { head_judged, .. } => {
                            self.states[index].long_state = sustain_state::HELD;
                            if head_judged {
                                self.record_judge(
                                    note,
                                    Judgment::JusticeCritical,
                                    TimingDetail::Exact,
                                    true,
                                    HitEffectKind::AirCrush,
                                    settings,
                                    sounds,
                                );
                                sounds.push(SoundEvent::AirCrush);
                            }
                        }
                    }
                }
                Some(ti) => {
                    self.states[index].next_tick = ti + 1;
                    let tick = note.ticks[ti];
                    let is_air = matches!(
                        tick.kind,
                        LongTickKind::AirAction | LongTickKind::AirActionEnd | LongTickKind::AirCrushTick
                    ) || matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. });
                    let effect = match tick.kind {
                        LongTickKind::SustainTick => {
                            if matches!(note.kind, PlayNoteKind::AirSlide { .. }) {
                                HitEffectKind::AirSlideTick
                            } else if is_air {
                                HitEffectKind::AirHoldTick
                            } else {
                                HitEffectKind::HoldSlideTick
                            }
                        }
                        LongTickKind::SlideRelay | LongTickKind::GroundTail => HitEffectKind::HoldSlideTick,
                        LongTickKind::AirAction => HitEffectKind::AirAction,
                        LongTickKind::AirActionEnd => HitEffectKind::AirActionEnd,
                        LongTickKind::AirCrushTick => HitEffectKind::AirCrush,
                    };
                    self.record_tick_judge(
                        tick.lane + tick.width * 0.5,
                        tick.width,
                        tick.height,
                        is_air,
                        matches!(note.kind, PlayNoteKind::Slide),
                        Judgment::JusticeCritical,
                        TimingDetail::Exact,
                        effect,
                        settings,
                        sounds,
                    );
                    match tick.kind {
                        LongTickKind::SustainTick => {}
                        // The step SE already played `STEP_SOUND_EFFECT_LEAD` before this judgment.
                        LongTickKind::SlideRelay | LongTickKind::GroundTail => {
                            self.set_lane_glow(tick.lane.round() as i32, tick.width.round() as i32, LaneGlowKind::JusticeCritical);
                        }
                        LongTickKind::AirAction | LongTickKind::AirActionEnd => sounds.push(SoundEvent::AirAction),
                        LongTickKind::AirCrushTick => sounds.push(SoundEvent::AirCrush),
                    }
                }
            }
        }
        self.autoplay_events = events;

        // HOLD / SLIDE step SEs play ahead of their judgment; autoplay always sounds them.
        for index in low..high {
            let note = &chart.notes[index];
            if !matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) || self.states[index].judgment.is_none() {
                continue;
            }
            let note_state = &mut self.states[index];
            while note.step_times.get(note_state.next_step_sound_effect).is_some_and(|t| t - STEP_SOUND_EFFECT_LEAD <= judge_time) {
                note_state.next_step_sound_effect += 1;
                sounds.push(step_sound(note));
            }
        }

        // Complete finished long notes at `end_time` (handles `EndNoAction` & 0-tick longs).
        // Ground touch/judge lane glows are suppressed during active HOLD / SLIDE sustain.
        for index in low..high {
            if self.states[index].long_state != sustain_state::HELD {
                continue;
            }
            let note = &chart.notes[index];
            let is_air = matches!(
                note.kind,
                PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } | PlayNoteKind::AirCrush { .. }
            );
            let t = if is_air { judge_time - air_offset } else { judge_time };
            if t >= note.end_time && self.states[index].next_tick >= note.ticks.len() {
                self.states[index].long_state = sustain_state::DONE;
                self.push_air_hold_end_flash(note);
            }
        }
        self.advance_judge_floor(chart);
    }

    /// An AIR-HOLD / AIR-SLIDE that ends without an AIR-ACTION still closes with the
    /// cabinet's end splash; it adds no judgment, only the visual at the path's last node.
    pub(super) fn push_air_hold_end_flash(&mut self, note: &CompiledNote) {
        if !matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) {
            return;
        }
        if note.ticks.last().is_some_and(|t| t.kind == LongTickKind::AirActionEnd) {
            return;
        }
        let Some(end) = note.path.last() else { return };
        self.flashes.push(HitFlash {
            lane_center: end.lane + end.width * 0.5,
            width: end.width,
            height: end.height,
            color: JUSTICE_CRITICAL_FLASH_COLOR,
            judgment: Judgment::JusticeCritical,
            is_air: true,
            kind: HitEffectKind::AirHoldEnd,
            age: 0.0,
        });
        if self.flashes.len() > MAX_FLASHES {
            self.flashes.remove(0);
        }
    }
}
