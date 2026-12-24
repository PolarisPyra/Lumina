//! Judging the player's own input.

use chunithm_charting::model::FIELD_LANES;
use chunithm_charting::playback::{CompiledChart, LongTickKind, PlayNoteKind};
use crate::effects::{HitEffectKind, LaneGlowKind, flick_effect_kind, glow_for_judge};
use crate::frame_timing::STEP_SOUND_EFFECT_LEAD;
use crate::input::{GROUND_SENSOR_COUNT, InputState};
use crate::judgment::{Judgment, TimingDetail, evaluate_tier, hold_grade};
use crate::judgment_windows::{JudgeWindows, NOTE_WIDTH_COUNT};
use crate::note_state::{step_sound, sustain_state};
use crate::sound_event::SoundEvent;
use lumina_play_settings::PlaySettings;
use super::{FIELD_RIGHT_EDGE, GameEngine};

/// Added to the widest early window when picking the notes a frame has to look at.
const LOOKAHEAD_MARGIN_SECONDS: f64 = 0.05;
/// Ground sensors side by side in one lane.
const SENSORS_PER_LANE: i32 = 2;
/// The same as a factor from lanes to sensor positions, and back.
const SENSOR_POSITIONS_PER_LANE: f64 = 2.0;
const LANES_PER_SENSOR: f64 = 0.5;
/// The end of the last ground sensor, in sensor positions.
const LAST_SENSOR_END: f64 = 32.0;
/// The two sensors of the rightmost lane.
const LAST_LANE_LEFT_SENSOR: usize = 30;
const LAST_LANE_RIGHT_SENSOR: usize = 31;
/// A finger that moves less than this along the field does not count as moving.
const MIN_FLICK_MOVEMENT_LANES: f64 = 1e-6;
impl GameEngine {
    #[expect(clippy::too_many_arguments, reason = "manual gameplay tick requires chart, clocks, input, windows, settings")]
    #[expect(clippy::too_many_lines, reason = "exact UMIGURI Ci() priority pass across all note types")]
    pub(super) fn step_manual(
        &mut self,
        chart: &CompiledChart,
        judge_time: f64,
        air_offset: f64,
        delta_time: f64,
        input: &InputState,
        windows: &JudgeWindows,
        settings: &PlaySettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        // Mutable rising-edge buffer (`h[0..32]`), consumed by ground notes in UMIGURI's priority order.
        let mut rising = [false; GROUND_SENSOR_COUNT];
        for (i, slot) in rising.iter_mut().enumerate() {
            *slot = input.rising(i);
        }

        let air_edge = input.air_edge();
        let air_held = input.air_held();

        let max_fast = windows
            .air_up
            .fast_attack
            .max(windows.air_down.fast_attack)
            .max(windows.air_up_flick.fast_attack)
            .max(windows.air_down_flick.fast_attack)
            .max(windows.tap.fast_attack)
            .max(windows.flick.tap_fast)
            .max(windows.air_crush.fast_attack)
            .max(windows.damage.bad)
            + LOOKAHEAD_MARGIN_SECONDS;
        let max_t = judge_time.max(judge_time - air_offset) + max_fast;
        let high = chart.notes.partition_point(|n| n.time <= max_t).min(self.states.len());
        let low = self.judge_floor.min(high);

        // Pass 1: AIR, AIR-CRUSH, AIR-HOLD, AIR-SLIDE (lines 8701–8787).
        for index in low..high {
            let note = &chart.notes[index];
            match note.kind {
                PlayNoteKind::Air { down, on_flick, .. } => {
                    if self.states[index].judgment.is_some() {
                        continue;
                    }
                    let w = match (down, on_flick) {
                        (false, false) => &windows.air_up,
                        (true, false) => &windows.air_down,
                        (false, true) => &windows.air_up_flick,
                        (true, true) => &windows.air_down_flick,
                    };
                    let delta = note.time - judge_time + air_offset;
                    let effect = if down { HitEffectKind::AirDown } else { HitEffectKind::AirUp };
                    if delta < w.late_attack {
                        self.states[index].judgment = Some(Judgment::Miss);
                        self.record_judge(note, Judgment::Miss, TimingDetail::Late, true, effect, settings, sounds);
                        sounds.push(SoundEvent::Miss);
                    } else if air_edge && delta <= w.fast_attack {
                        let (j, detail) = evaluate_tier(delta, w);
                        self.states[index].judgment = Some(j);
                        self.record_judge(note, j, detail, true, effect, settings, sounds);
                        if j <= Judgment::Justice {
                            sounds.push(if down { SoundEvent::AirDown } else { SoundEvent::AirUp });
                        } else if j == Judgment::Attack {
                            sounds.push(SoundEvent::Attack);
                        }
                    }
                }
                PlayNoteKind::AirCrush { head_judged, .. } => {
                    let delta = note.time - judge_time + air_offset;
                    if self.states[index].judgment.is_none() {
                        if !head_judged {
                            if delta <= 0.0 {
                                self.states[index].judgment = Some(Judgment::JusticeCritical);
                                self.states[index].long_state = sustain_state::HELD;
                            }
                        } else if delta < windows.air_crush.late_attack {
                            self.states[index].judgment = Some(Judgment::Miss);
                            self.record_judge(
                                note,
                                Judgment::Miss,
                                TimingDetail::Late,
                                true,
                                HitEffectKind::AirCrush,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Miss);
                        } else if (air_edge || air_held) && delta <= windows.air_crush.fast_attack {
                            let (j, detail) = evaluate_tier(delta, &windows.air_crush);
                            self.states[index].judgment = Some(j);
                            self.states[index].long_state = sustain_state::HELD;
                            self.record_judge(note, j, detail, true, HitEffectKind::AirCrush, settings, sounds);
                            if j <= Judgment::Justice {
                                sounds.push(SoundEvent::AirCrush);
                            }
                        }
                    }
                    // AirCrush interval ticks (`l0`).
                    while self.states[index].next_tick < note.ticks.len() {
                        let ti = self.states[index].next_tick;
                        let tick = note.ticks[ti];
                        let td = tick.time - judge_time + air_offset;
                        if td < windows.air_crush.late_attack {
                            self.states[index].next_tick = ti + 1;
                            self.record_tick_judge(
                                tick.lane + tick.width * 0.5,
                                tick.width,
                                tick.height,
                                true,
                                false,
                                Judgment::Miss,
                                TimingDetail::Late,
                                HitEffectKind::AirCrush,
                                settings,
                                sounds,
                            );
                        } else if (air_edge || air_held) && td <= windows.air_crush.fast_attack {
                            self.states[index].next_tick = ti + 1;
                            let (j, detail) = evaluate_tier(td, &windows.air_crush);
                            self.record_tick_judge(
                                tick.lane + tick.width * 0.5,
                                tick.width,
                                tick.height,
                                true,
                                false,
                                j,
                                detail,
                                HitEffectKind::AirCrush,
                                settings,
                                sounds,
                            );
                            if j <= Judgment::Justice {
                                sounds.push(SoundEvent::AirCrush);
                            }
                        } else {
                            break;
                        }
                    }
                    if judge_time - air_offset >= note.end_time && self.states[index].next_tick >= note.ticks.len() {
                        self.states[index].long_state = sustain_state::DONE;
                    }
                }
                PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => {
                    let delta = note.time - judge_time + air_offset;
                    if self.states[index].judgment.is_none() {
                        if delta < windows.air_up.late_attack {
                            self.states[index].judgment = Some(Judgment::Miss);
                            self.states[index].long_state = sustain_state::MISSED;
                        } else if (air_edge || air_held) && delta <= windows.air_up.fast_attack {
                            self.states[index].judgment = Some(Judgment::JusticeCritical);
                            self.states[index].long_state = sustain_state::HELD;
                            self.states[index].ever_held = true;
                            self.states[index].re_held = true;
                            sounds.push(SoundEvent::AirHold);
                        }
                    }
                    if self.states[index].long_state > sustain_state::PENDING && self.states[index].long_state < sustain_state::DONE {
                        if self.states[index].long_state == sustain_state::MISSED {
                            if air_edge {
                                self.states[index].long_state = sustain_state::HELD;
                            }
                        } else {
                            self.states[index].long_state = if air_held { sustain_state::HELD } else { sustain_state::RELEASED };
                        }
                        if self.states[index].long_state == sustain_state::HELD {
                            self.states[index].ever_held = true;
                            self.states[index].re_held = true;
                        } else {
                            self.states[index].drop_timer += delta_time;
                        }

                        // Advance past any ticks already judged out-of-order.
                        while self.states[index].next_tick < note.ticks.len()
                            && self.states[index].is_tick_judged(self.states[index].next_tick)
                        {
                            self.states[index].next_tick += 1;
                        }

                        // Scan SustainTicks and AirAction/AirActionEnd independently so an unjudged
                        // SustainTick ahead (`td > 0`) does not block an early hit on a following AirAction.
                        let total_ticks = note.ticks.len();
                        let mut air_action_consumed = false;
                        for ti in self.states[index].next_tick..total_ticks {
                            if self.states[index].is_tick_judged(ti) {
                                continue;
                            }
                            let tick = note.ticks[ti];
                            let td = tick.time - judge_time + air_offset;
                            if td > windows.air_action.fast_attack {
                                break;
                            }
                            match tick.kind {
                                LongTickKind::SustainTick => {
                                    if td <= 0.0 {
                                        self.states[index].mark_tick_judged(ti, total_ticks);
                                        let note_state = &mut self.states[index];
                                        let j = if !note_state.ever_held || note_state.drop_timer > windows.air_long.limit_attack {
                                            Judgment::Miss
                                        } else if note_state.drop_timer <= windows.air_long.limit_justice_critical {
                                            Judgment::JusticeCritical
                                        } else if note_state.drop_timer <= windows.air_long.limit_justice {
                                            Judgment::Justice
                                        } else {
                                            Judgment::Attack
                                        };
                                        if note_state.re_held {
                                            note_state.drop_timer = 0.0;
                                            note_state.re_held = false;
                                        }
                                        let sustain_effect = if matches!(note.kind, PlayNoteKind::AirSlide { .. }) {
                                            HitEffectKind::AirSlideTick
                                        } else {
                                            HitEffectKind::AirHoldTick
                                        };
                                        self.record_tick_judge(
                                            tick.lane + tick.width * 0.5,
                                            tick.width,
                                            tick.height,
                                            true,
                                            false,
                                            j,
                                            TimingDetail::Exact,
                                            sustain_effect,
                                            settings,
                                            sounds,
                                        );
                                    }
                                }
                                LongTickKind::AirAction | LongTickKind::AirActionEnd => {
                                    let effect = if tick.kind == LongTickKind::AirActionEnd {
                                        HitEffectKind::AirActionEnd
                                    } else {
                                        HitEffectKind::AirAction
                                    };
                                    if td < windows.air_action.late_attack {
                                        self.states[index].mark_tick_judged(ti, total_ticks);
                                        self.record_tick_judge(
                                            tick.lane + tick.width * 0.5,
                                            tick.width,
                                            tick.height,
                                            true,
                                            false,
                                            Judgment::Miss,
                                            TimingDetail::Late,
                                            effect,
                                            settings,
                                            sounds,
                                        );
                                    } else if !air_action_consumed
                                        && self.states[index].long_state != sustain_state::MISSED
                                        && air_edge
                                        && td <= windows.air_action.fast_attack
                                    {
                                        air_action_consumed = true;
                                        self.states[index].mark_tick_judged(ti, total_ticks);
                                        let (j, detail) = evaluate_tier(td, &windows.air_action);
                                        self.record_tick_judge(
                                            tick.lane + tick.width * 0.5,
                                            tick.width,
                                            tick.height,
                                            true,
                                            false,
                                            j,
                                            detail,
                                            effect,
                                            settings,
                                            sounds,
                                        );
                                        if j <= Judgment::Justice {
                                            sounds.push(SoundEvent::AirAction);
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        if judge_time - air_offset > note.end_time + windows.air_action.fast_attack
                            && self.states[index].next_tick >= note.ticks.len()
                        {
                            self.states[index].long_state = sustain_state::DONE;
                        }
                    }
                }
                _ => {}
            }
        }

        // Pass 2: HOLD & SLIDE heads & sustains (processed before ExTAP/TAP/FLICK; head does not consume `rising`).
        for index in low..high {
            let note = &chart.notes[index];
            if !matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) {
                continue;
            }
            let is_slide = note.kind == PlayNoteKind::Slide;
            let delta = note.time - judge_time;

            if self.states[index].judgment.is_none() {
                let effect = if note.ex_head { HitEffectKind::ExTap(note.ex_direction) } else { HitEffectKind::Tap };
                if delta < windows.tap.late_attack {
                    self.states[index].judgment = Some(Judgment::Miss);
                    self.states[index].long_state = sustain_state::MISSED;
                    self.record_judge(note, Judgment::Miss, TimingDetail::Late, false, effect, settings, sounds);
                    sounds.push(SoundEvent::Miss);
                } else if delta <= windows.tap.fast_attack && any_rising_in_span(&rising, note.lane, note.width) {
                    let (j, detail) = if note.ex_head {
                        (Judgment::JusticeCritical, TimingDetail::Exact)
                    } else {
                        evaluate_tier(delta, &windows.tap)
                    };
                    self.states[index].judgment = Some(j);
                    self.states[index].long_state = sustain_state::HELD;
                    self.states[index].ever_held = true;
                    self.states[index].re_held = true;
                    self.record_judge(note, j, detail, false, effect, settings, sounds);
                    self.emit_ground_hit_sound_effect(j, note.ex_head, sounds);
                    self.set_lane_glow(note.lane, note.width, glow_for_judge(j));
                }
            }

            if self.states[index].long_state > sustain_state::PENDING && self.states[index].long_state < sustain_state::DONE {
                let (current_lane, current_width, _) = CompiledChart::sample_long_at(&note.path, judge_time)
                    .unwrap_or((f64::from(note.lane), f64::from(note.width), 0.0));
                let effective_width = if is_slide {
                    let w_index = (current_width.round() as usize).clamp(1, NOTE_WIDTH_COUNT) - 1;
                    windows.slide.widths[w_index]
                } else {
                    current_width
                };
                let center = current_lane + current_width * 0.5;
                let span_left = (center - effective_width * 0.5).floor().max(0.0) as i32;
                let span_right = (center + effective_width * 0.5).ceil().min(FIELD_RIGHT_EDGE) as i32;
                let span_width = (span_right - span_left).max(1);

                let held = any_held_in_span(input, span_left, span_width);
                let pressed = any_rising_in_span(&rising, span_left, span_width);
                let note_state = &mut self.states[index];
                if note_state.long_state == sustain_state::MISSED || note_state.long_state == sustain_state::RELEASED {
                    note_state.long_state = if pressed { sustain_state::HELD } else { sustain_state::MISSED };
                } else {
                    note_state.long_state = if held { sustain_state::HELD } else { sustain_state::RELEASED };
                }
                if note_state.long_state == sustain_state::HELD {
                    note_state.ever_held = true;
                    note_state.re_held = true;
                } else {
                    note_state.drop_timer += delta_time;
                }

                // Early step SE: sounds if the hold's grade right now is not a MISS (`0xc66904`).
                while note.step_times.get(note_state.next_step_sound_effect).is_some_and(|t| t - STEP_SOUND_EFFECT_LEAD <= judge_time) {
                    if hold_grade(note_state.ever_held, note_state.drop_timer, &windows.long) != Judgment::Miss {
                        note_state.step_sound_effect_sounded |= 1u64.checked_shl((note_state.next_step_sound_effect - note_state.next_step_end) as u32).unwrap_or(0);
                        sounds.push(step_sound(note));
                    }
                    note_state.next_step_sound_effect += 1;
                }

                let due = |time: f64| time - judge_time + windows.long.offset_judge <= 0.0;
                loop {
                    let ti = self.states[index].next_tick;
                    let next_tick_time = note.ticks.get(ti).map_or(f64::INFINITY, |t| t.time);
                    let note_state = &mut self.states[index];
                    // Silent early stage, but the hold was regrabbed in time (`0xc66a9d`). This looks at
                    // the grade before the tick at the same time closes the release period.
                    let uncounted = note.uncounted_ticks.get(note_state.next_uncounted).copied().unwrap_or(f64::INFINITY);
                    if let Some(&step) = note.step_times.get(note_state.next_step_end)
                        && step <= next_tick_time.min(uncounted)
                        && due(step)
                    {
                        let sounded = note_state.step_sound_effect_sounded & 1 != 0;
                        note_state.step_sound_effect_sounded >>= 1;
                        note_state.next_step_end += 1;
                        note_state.next_step_sound_effect = note_state.next_step_sound_effect.max(note_state.next_step_end);
                        let is_tail = note_state.next_step_end == note.step_times.len();
                        let dropped =
                            if is_tail { (note_state.drop_timer - windows.long.offset_sound_effect).max(0.0) } else { note_state.drop_timer };
                        if !sounded && hold_grade(note_state.ever_held, dropped, &windows.long) != Judgment::Miss {
                            sounds.push(step_sound(note));
                        }
                        continue;
                    }
                    if uncounted < next_tick_time && due(uncounted) {
                        note_state.next_uncounted += 1;
                        if note_state.re_held {
                            note_state.drop_timer = 0.0;
                            note_state.re_held = false;
                        }
                        continue;
                    }
                    let Some(&tick) = note.ticks.get(ti) else { break };
                    let is_step = matches!(tick.kind, LongTickKind::SlideRelay | LongTickKind::GroundTail);
                    if tick.time - judge_time + windows.long.offset_judge <= 0.0 {
                        self.states[index].next_tick = ti + 1;
                        let note_state = &mut self.states[index];
                        if tick.kind == LongTickKind::GroundTail {
                            note_state.drop_timer = (note_state.drop_timer - windows.long.offset_sound_effect).max(0.0);
                        }
                        let j = hold_grade(note_state.ever_held, note_state.drop_timer, &windows.long);
                        if note_state.re_held {
                            note_state.drop_timer = 0.0;
                            note_state.re_held = false;
                        }
                        self.record_tick_judge(
                            tick.lane + tick.width * 0.5,
                            tick.width,
                            0,
                            false,
                            is_slide,
                            j,
                            TimingDetail::Exact,
                            HitEffectKind::HoldSlideTick,
                            settings,
                            sounds,
                        );
                        if is_step && j <= Judgment::Justice {
                            self.set_lane_glow(tick.lane.round() as i32, tick.width.round() as i32, glow_for_judge(j));
                        }
                    } else {
                        break;
                    }
                }
                let note_state = &mut self.states[index];
                if note_state.next_tick >= note.ticks.len() && note_state.next_step_end >= note.step_times.len() && due(note.end_time) {
                    note_state.long_state = sustain_state::DONE;
                }
            }
        }

        // Pass 3: ExTAPs processed narrower-first (`width = 1..=16`, line 8853).
        let mut extaps = std::mem::take(&mut self.extap_scratch);
        extaps.clear();
        for index in low..high {
            let note = &chart.notes[index];
            if matches!(note.kind, PlayNoteKind::ExTap(_)) && self.states[index].judgment.is_none() {
                extaps.push((note.width, index));
            }
        }
        extaps.sort_unstable();
        for &(_, index) in &extaps {
            let note = &chart.notes[index];
            let PlayNoteKind::ExTap(direction) = note.kind else {
                continue;
            };
            let delta = note.time - judge_time;
            if delta < windows.tap.late_attack {
                self.states[index].judgment = Some(Judgment::Miss);
                self.record_judge(
                    note,
                    Judgment::Miss,
                    TimingDetail::Late,
                    false,
                    HitEffectKind::ExTap(direction),
                    settings,
                    sounds,
                );
                sounds.push(SoundEvent::Miss);
            } else if delta <= windows.tap.fast_attack && any_rising_in_span(&rising, note.lane, note.width) {
                consume_rising_in_span(&mut rising, note.lane, note.width);
                self.states[index].judgment = Some(Judgment::JusticeCritical);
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
        }
        self.extap_scratch = extaps;

        // Pass 4: TAP, FLICK, DAMAGE (lines 8865–8913).
        for index in low..high {
            let note = &chart.notes[index];
            if self.states[index].judgment.is_some() {
                continue;
            }
            let delta = note.time - judge_time;
            match note.kind {
                PlayNoteKind::Tap => {
                    if delta < windows.tap.late_attack {
                        self.states[index].judgment = Some(Judgment::Miss);
                        self.record_judge(
                            note,
                            Judgment::Miss,
                            TimingDetail::Late,
                            false,
                            HitEffectKind::Tap,
                            settings,
                            sounds,
                        );
                        sounds.push(SoundEvent::Miss);
                    } else if delta <= windows.tap.fast_attack && any_rising_in_span(&rising, note.lane, note.width) {
                        consume_rising_in_span(&mut rising, note.lane, note.width);
                        let (j, detail) = evaluate_tier(delta, &windows.tap);
                        self.states[index].judgment = Some(j);
                        self.record_judge(note, j, detail, false, HitEffectKind::Tap, settings, sounds);
                        self.emit_ground_hit_sound_effect(j, false, sounds);
                        self.set_lane_glow(note.lane, note.width, glow_for_judge(j));
                    }
                }
                PlayNoteKind::Flick(direction) => {
                    let flick_window = &windows.flick;
                    let mut effect = flick_effect_kind(direction, note.lane, note.width);
                    // Stage 1: initial tap.
                    if !self.states[index].flick_tapped {
                        if delta < flick_window.tap_late {
                            self.states[index].judgment = Some(Judgment::Miss);
                            self.record_judge(note, Judgment::Miss, TimingDetail::Late, false, effect, settings, sounds);
                            sounds.push(SoundEvent::Miss);
                            continue;
                        } else if delta <= flick_window.tap_fast && any_rising_in_span(&rising, note.lane, note.width) {
                            consume_rising_in_span(&mut rising, note.lane, note.width);
                            self.states[index].flick_tapped = true;
                            sounds.push(SoundEvent::Tap);
                        }
                    }
                    // Stage 2: slash travel or edge-release fallback.
                    if self.states[index].flick_tapped {
                        let w_index = (note.width as usize).clamp(1, NOTE_WIDTH_COUNT) - 1;
                        let wide = flick_window.widths[w_index];
                        let center = f64::from(note.lane) + f64::from(note.width) * 0.5;
                        let low = ((center - wide * 0.5) * SENSOR_POSITIONS_PER_LANE).floor().max(0.0) as usize;
                        let high = ((center + wide * 0.5) * SENSOR_POSITIONS_PER_LANE).ceil().min(LAST_SENSOR_END) as usize;
                        let mut sum = 0.0;
                        let mut count = 0usize;
                        for s in low..high {
                            if input.held(s) {
                                sum += (s as f64) * LANES_PER_SENSOR;
                                count += 1;
                            }
                        }
                        let mut slashed = false;
                        if count > 0 {
                            let centroid = sum / (count as f64);
                            let origin = *self.states[index].flick_origin.get_or_insert(centroid);
                            if let Some(previous) = self.states[index].flick_last_position
                                && (centroid - previous).abs() > MIN_FLICK_MOVEMENT_LANES
                            {
                                self.states[index].flick_travel += (centroid - previous).abs();
                                if self.states[index].flick_travel >= flick_window.slashes[w_index] {
                                    slashed = true;
                                    // UMIGURI picks the burst direction from the swipe (`GI = B < Aw`).
                                    effect = if centroid < origin {
                                        HitEffectKind::FlickLeft
                                    } else {
                                        HitEffectKind::FlickRight
                                    };
                                }
                            }
                            self.states[index].flick_last_position = Some(centroid);
                        } else {
                            // Edge release fallback (`line 8901`).
                            let left_edge = note.lane == 0 && (input.falling(0) || input.falling(1));
                            let right_edge = note.lane + note.width == FIELD_LANES && (input.falling(LAST_LANE_LEFT_SENSOR) || input.falling(LAST_LANE_RIGHT_SENSOR));
                            if left_edge || right_edge {
                                slashed = true;
                                effect = HitEffectKind::FlickRight;
                            }
                        }

                        if slashed && delta <= flick_window.fast_justice {
                            let (j, detail) = if delta > flick_window.fast_justice_critical {
                                (Judgment::Justice, TimingDetail::Fast)
                            } else if delta > flick_window.fast_exact_justice_critical {
                                (Judgment::JusticeCritical, TimingDetail::Fast)
                            } else if delta >= flick_window.late_exact_justice_critical {
                                (Judgment::JusticeCritical, TimingDetail::Exact)
                            } else if delta >= flick_window.late_justice_critical {
                                (Judgment::JusticeCritical, TimingDetail::Late)
                            } else {
                                (Judgment::Justice, TimingDetail::Late)
                            };
                            self.states[index].judgment = Some(j);
                            self.record_judge(note, j, detail, false, effect, settings, sounds);
                            if j <= Judgment::Justice {
                                sounds.push(SoundEvent::Flick);
                            }
                            self.set_lane_glow(note.lane, note.width, glow_for_judge(j));
                        } else if delta < flick_window.late_justice {
                            // Tapped but not slashed -> LATE ATTACK (no late MISS once tapped!).
                            self.states[index].judgment = Some(Judgment::Attack);
                            self.record_judge(note, Judgment::Attack, TimingDetail::Late, false, effect, settings, sounds);
                            sounds.push(SoundEvent::Attack);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::Attack);
                        }
                    }
                }
                PlayNoteKind::Damage => {
                    if delta < windows.damage.ok {
                        self.states[index].judgment = Some(Judgment::JusticeCritical);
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
                    } else if delta <= windows.damage.bad && any_held_in_span(input, note.lane, note.width) {
                        self.states[index].judgment = Some(Judgment::Miss);
                        self.record_judge(
                            note,
                            Judgment::Miss,
                            TimingDetail::Exact,
                            false,
                            HitEffectKind::Damage,
                            settings,
                            sounds,
                        );
                        sounds.push(SoundEvent::Damage);
                    }
                }
                _ => {}
            }
        }
        self.advance_judge_floor(chart);
    }
}

pub(super) fn any_rising_in_span(rising: &[bool; GROUND_SENSOR_COUNT], lane: i32, width: i32) -> bool {
    let start = (lane.clamp(0, FIELD_LANES) * SENSORS_PER_LANE) as usize;
    let end = ((lane + width).clamp(0, FIELD_LANES) * SENSORS_PER_LANE) as usize;
    start < end && rising[start..end].iter().any(|&b| b)
}

fn consume_rising_in_span(rising: &mut [bool; GROUND_SENSOR_COUNT], lane: i32, width: i32) {
    let start = (lane.clamp(0, FIELD_LANES) * SENSORS_PER_LANE) as usize;
    let end = ((lane + width).clamp(0, FIELD_LANES) * SENSORS_PER_LANE) as usize;
    if start < end {
        for slot in &mut rising[start..end] {
            *slot = false;
        }
    }
}

fn any_held_in_span(input: &InputState, lane: i32, width: i32) -> bool {
    let start = lane.clamp(0, FIELD_LANES) as usize;
    let end = (lane + width).clamp(0, FIELD_LANES) as usize;
    (start..end).any(|l| input.lane_held(l))
}
