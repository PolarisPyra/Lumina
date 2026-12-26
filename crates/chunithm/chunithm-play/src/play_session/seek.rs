//! Jumping to another time in the chart.

use chunithm_data::skills::assist_scene;
use chunithm_fumen::playback::{CompiledChart, PlayNoteKind};
use crate::effects::LaneGlow;
use crate::frame_timing::FRAMES_PER_SECOND;
use crate::input::LANE_COUNT;
use crate::judgment::Judgment;
use crate::note_judge::NoteJudge;
use crate::note_state::{NoteState, guide_length, head_counts, last_autoplay_judgment_time, sustain_state};
use crate::score::ScoreSummary;
use lumina_graphics::camera::air_height_to_y;
use super::{
    CHUNITHM_GAUGE_POINTS_PER_SONG, PlaySession, LONG_AGO_SECONDS, MAX_GAUGE_BLOCKS, UMIGURI_CLEAR_BLOCKS,
    UMIGURI_GAUGE_BLOCK_LIMIT, celebration_bit, result_frame,
};

/// Metronome clicks this little before the new time still sound.
const METRONOME_MARGIN_SECONDS: f64 = 0.005;
/// From this chart time on, the pre-chart skill sound counts as played.
const SKILL_SOUND_PASSED_SECONDS: f64 = -0.05;
/// Anything earlier than the new time must not sound again; the margin only absorbs rounding.
const CUTOFF_MARGIN_SECONDS: f64 = 0.001;
/// `celebration_sound_effect_mask` with only the `AWARD_VOICE` bit set.
const AWARD_VOICE_PLAYED: u32 = 1;
impl PlaySession {
    /// Resets all gameplay state and seeks cleanly to `time_seconds`, populating prior score/combo/gauge
    /// and immediately evaluating active Air-Hold / ground long-note state for seamless mid-song seeking.
    pub fn seek(&mut self, chart: &CompiledChart, time_seconds: f64) {
        self.states.clear();
        self.states.resize(chart.notes.len(), NoteState::default());
        self.summary = ScoreSummary { total_notes: chart.total_notes, ..ScoreSummary::default() };
        self.lane_glows = [LaneGlow::default(); LANE_COUNT];
        self.popups.clear();
        self.flashes.clear();
        self.current_time = time_seconds;
        self.guide_floor = 0;
        self.judge_floor = 0;
        self.next_metronome = chart.metronome_times.partition_point(|&t| t < time_seconds - METRONOME_MARGIN_SECONDS);
        self.skill_in_fired = time_seconds >= SKILL_SOUND_PASSED_SECONDS;

        // Mark notes strictly before `time_seconds` as already judged (JC) so score/combo/gauge and
        // active long-note sustain continuity match playing up to `time_seconds`.
        let cutoff = time_seconds - CUTOFF_MARGIN_SECONDS;
        let mut prior_judged = 0usize;
        for (note, note_state) in chart.notes.iter().zip(self.states.iter_mut()) {
            let head_counts = head_counts(&note.kind);
            if note.end_time < cutoff {
                note_state.judgment = Some(Judgment::JusticeCritical);
                note_state.long_state = sustain_state::DONE;
                note_state.next_tick = note.ticks.len();
                note_state.guide_fired = true;
                note_state.next_guide_tick = guide_length(note);
                note_state.next_step_sound_effect = note.step_times.len();
                note_state.next_step_end = note.step_times.len();
                note_state.next_uncounted = note.uncounted_ticks.len();
                if head_counts {
                    prior_judged += 1;
                }
                prior_judged += note.ticks.len();
            } else if note.time < cutoff {
                note_state.judgment = Some(Judgment::JusticeCritical);
                note_state.guide_fired = true;
                note_state.ever_held = true;
                note_state.long_state = sustain_state::HELD;
                if head_counts {
                    prior_judged += 1;
                }
                while note_state.next_tick < note.ticks.len() && note.ticks[note_state.next_tick].time < cutoff {
                    note_state.next_tick += 1;
                    prior_judged += 1;
                }
                note_state.next_step_sound_effect = note.step_times.partition_point(|&t| t < cutoff);
                note_state.next_step_end = note_state.next_step_sound_effect;
                note_state.next_uncounted = note.uncounted_ticks.partition_point(|&t| t < cutoff);
                note_state.next_guide_tick = if matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) {
                    note_state.next_step_sound_effect
                } else {
                    note.ticks.partition_point(|t| t.time < cutoff)
                };
            }
        }

        let prior = prior_judged.min(chart.total_notes);
        self.summary.judged = prior;
        self.summary.justice_critical = prior;
        self.summary.combo = prior;
        self.summary.max_combo = prior;
        self.summary.recompute();
        self.display_score = f64::from(self.summary.score);
        self.track_failed = false;
        self.skill_mid_cutin_age = None;
        self.skill_end_applied = false;
        self.skill_bonus_gauge_points = 0.0;
        self.skill_remaining_limit = self
            .skill_rules
            .as_ref()
            .and_then(|r| r.death_penalty.map(|skill_death_penalty_rule| skill_death_penalty_rule.max_count));
        if self.chunithm_gauge_active && chart.total_notes > 0 {
            let per_note_base = CHUNITHM_GAUGE_POINTS_PER_SONG / chart.total_notes as f64;
            let boost_multiplier = self
                .skill_rules
                .as_ref()
                .map_or(1.0, |r| {
                    let rate: f64 = r
                        .gauge_assists
                        .iter()
                        .filter(|g| g.scene == assist_scene::GAMEPLAY && g.combo_number == 0 && g.rate_add_percent > 0.0)
                        .map(|g| g.rate_add_percent / 100.0)
                        .sum();
                    if rate > 0.0 { rate } else { 1.0 }
                });
            let base_points = prior as f64 * per_note_base;
            self.gauge_points = base_points * boost_multiplier;
            self.skill_bonus_gauge_points = self.gauge_points - base_points;
        } else {
            self.gauge_points = 0.0;
        }
        let (gb, gp) = if self.chunithm_gauge_active {
            self.chunithm_gauge_blocks()
        } else {
            self.summary.clear_gauge()
        };
        let max_b = if self.chunithm_gauge_active {
            f64::from(self.gauge_specification.max_blocks.clamp(1, MAX_GAUGE_BLOCKS))
        } else {
            UMIGURI_GAUGE_BLOCK_LIMIT
        };
        let required_blocks = if self.chunithm_gauge_active {
            self.gauge_specification.clear_blocks
        } else {
            UMIGURI_CLEAR_BLOCKS
        };
        self.display_gauge = (f64::from(gb) + f64::from(gp)).min(max_b);
        self.previous_gauge_blocks = gb;
        self.last_gauge_stock_index = None;
        self.last_gauge_stock_age = LONG_AGO_SECONDS;
        self.clear_reached_age = (gb >= required_blocks).then_some(LONG_AGO_SECONDS);
        let all_judged = self.summary.total_notes > 0
            && self.summary.judged >= self.summary.total_notes;
        let last_judgment = if self.force_chunithm_judge || self.chunithm_gauge_active {
            self.chunithm_judge.last_autoplay_judgment(self, chart)
        } else {
            last_autoplay_judgment_time(chart)
        };
        let mut judge = std::mem::take(&mut self.chunithm_judge);
        judge.seek(self, chart);
        self.chunithm_judge = judge;
        self.last_judge_sounds.clear();
        self.song_finish_age = all_judged.then_some((time_seconds - last_judgment).max(0.0));
        let award_end = last_judgment + self.award_timing().result_start;
        let result_start = self.bgm_end_seconds.map_or(award_end, |end| end.max(award_end));
        self.result_ready_age = (all_judged && time_seconds >= result_start).then_some(time_seconds - result_start);
        // Suppress only one-shot cues already passed. The looping result BGM can restart.
        self.celebration_sound_effect_mask = 0;
        if all_judged {
            self.celebration_sound_effect_mask = AWARD_VOICE_PLAYED;
            if let Some(age) = self.result_ready_age {
                let stamp = if self.is_cleared() { result_frame::AWARD_STAMP_CLEARED } else { result_frame::AWARD_STAMP_FAILED };
                for (bit, frame) in [
                    (celebration_bit::OUTCOME, 0.0),
                    (celebration_bit::SCORE, result_frame::SCORE),
                    (celebration_bit::RANK, result_frame::RANK),
                    (celebration_bit::RANK_VOICE, result_frame::RANK_VOICE),
                    (celebration_bit::AWARD_STAMP, stamp),
                    (celebration_bit::DETAIL, result_frame::DETAIL)
                ] {
                    if age * FRAMES_PER_SECOND >= frame {
                        self.celebration_sound_effect_mask |= 1 << bit;
                    }
                }
            }
        }
        self.last_hit_age = LONG_AGO_SECONDS;
        self.last_miss_age = LONG_AGO_SECONDS;

        self.advance_guide_floor(chart);
        self.advance_judge_floor(chart);
        let high = self.active_upper(chart, time_seconds);
        let low = self.judge_floor.min(high);

        self.air_hold_active = self.any_air_hold_active(chart);
        let mut sum_y = 0.0_f64;
        let mut sum_height = 0.0_f64;
        let mut count = 0usize;
        for (note, note_state) in chart.notes[low..high].iter().zip(&self.states[low..high]) {
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. })
                && note_state.long_state == sustain_state::HELD
                && let Some((_, _, h)) = CompiledChart::sample_long_at(&note.path, time_seconds)
            {
                sum_y += air_height_to_y(h.round() as i32);
                sum_height += h;
                count += 1;
            }
        }
        self.air_hand_y = (count > 0).then(|| sum_y / count as f64);
        self.air_hand_height = (count > 0).then(|| (sum_height / count as f64) as f32);
        self.air_ir_height_mm = None;
        self.air_hold_height_ratio = 1.0;
        self.air_hold_bar_elapsed = super::AIR_HOLD_BAR_SETTLED_SECONDS;
        self.air_line_alpha = if self.air_hold_active { 1.0 } else { 0.0 };
        self.active_ground_long_lanes = self.compute_active_ground_long_lanes(chart, time_seconds);
    }
}
