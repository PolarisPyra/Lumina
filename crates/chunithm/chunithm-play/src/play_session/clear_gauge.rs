//! The clear gauge and the equipped skill's effect on it.

use std::sync::Arc;

use chunithm_data::GameData;
use chunithm_data::database::{ChunithmDatabase, GaugeDifficultySpecification};
use chunithm_data::judge_timing::JudgeTiming;
use chunithm_data::skills::{SkillRules, assist_scene, judge_range, judge_tier};
use crate::judgment::Judgment;
use crate::sound_event::SoundEvent;
use lumina_play_settings::{PlaySettings, SkinMode};
use super::{CHUNITHM_GAUGE_POINTS_PER_SONG, GAUGE_BLOCK_COUNT, PlaySession, MAX_GAUGE_BLOCKS, UMIGURI_CLEAR_BLOCKS};

/// Gauge points of a JUSTICE, as a share of those of a JUSTICE CRITICAL.
const JUSTICE_GAUGE_RATE: f64 = 0.9;
/// Gauge points of an ATTACK, as a share of those of a JUSTICE CRITICAL.
const ATTACK_GAUGE_RATE: f64 = 0.45;
/// Gauge points a MISS takes away, as a multiple of those of a JUSTICE CRITICAL.
const MISS_GAUGE_RATE: f64 = 2.2;
impl PlaySession {
    /// Configures active CHUNITHM skill rules and gauge table parameters explicitly (for tests or runtime).
    pub fn configure_chunithm_rules(
        &mut self,
        skill_rules: Option<SkillRules>,
        gauge_specification: GaugeDifficultySpecification,
        block_caps: [f64; GAUGE_BLOCK_COUNT],
    ) {
        self.chunithm_gauge_active = true;
        self.gauge_specification = gauge_specification;
        self.gauge_block_caps = block_caps;
        self.skill_remaining_limit = skill_rules
            .as_ref()
            .and_then(|r| r.death_penalty.map(|skill_death_penalty_rule| skill_death_penalty_rule.max_count));
        self.skill_rules = skill_rules;
        self.gauge_points = 0.0;
        self.skill_bonus_gauge_points = 0.0;
        self.track_failed = false;
        self.skill_mid_cutin_age = None;
        self.skill_end_applied = false;
    }

    /// Synchronizes [`PlaySession::high_speed_divisor`] to match the active speed table:
    /// `PlayOptionSpeedTableRecord.bin` (`chusanApp.exe:0xdf267f`) in CHUNITHM mode, or
    /// UMIGURI's formula in UMIGURI mode.
    pub(super) fn sync_high_speed_divisor(&mut self, settings: &PlaySettings) {
        if self.uses_chunithm_judge(settings) {
            if self.cached_chunithm_speed_key.0 != settings.chunithm_data_directory
                || self.cached_chunithm_speed_key.1 != settings.scroll_speed
            {
                let divisor = if !settings.chunithm_data_directory.is_empty()
                    && let Some(game_data) = GameData::for_folder(&settings.chunithm_data_directory)
                {
                    game_data.database.high_speed_divisor(settings.scroll_speed)
                } else {
                    ChunithmDatabase::retail_high_speed_divisor(settings.scroll_speed)
                };
                self.cached_chunithm_speed_key = (settings.chunithm_data_directory.clone(), settings.scroll_speed);
                self.cached_chunithm_divisor = divisor;
            }
            self.high_speed_divisor = self.cached_chunithm_divisor;
        } else {
            self.high_speed_divisor = settings.high_speed_divisor();
        }
    }

    /// Synchronizes active skill & gauge definitions from the loaded CHUNITHM pack when settings change.
    pub(super) fn sync_chunithm_rules_if_needed(&mut self, settings: &PlaySettings) {
        if settings.skin_mode != SkinMode::ChunithmData || settings.chunithm_data_directory.is_empty() {
            if self.chunithm_gauge_active && self.active_rule_key.2 != usize::MAX {
                self.chunithm_gauge_active = false;
                self.skill_rules = None;
                self.skill_remaining_limit = None;
                self.judge_timing = Arc::new(JudgeTiming::default());
                self.active_rule_key = (String::new(), 0, usize::MAX);
            }
            return;
        }
        let key = (settings.skill_id.clone(), settings.gauge_set_id, self.chart_difficulty);
        if self.active_rule_key == key {
            return;
        }
        let Some(game_data) = GameData::for_folder(&settings.chunithm_data_directory) else {
            return;
        };
        let gauge_specification = game_data.database.gauge_specification(settings.gauge_set_id, self.chart_difficulty);
        let block_caps: [f64; GAUGE_BLOCK_COUNT] = std::array::from_fn(|i| game_data.database.gauge_block_points(i));
        let skill_rules = game_data.catalog.find_skill(&settings.skill_id).map(|s| s.rules.clone());
        let judge_timing = Arc::new(
            game_data
                .database
                .judge_timing(skill_rules.as_ref().and_then(|r| r.judge_timing))
                .clone(),
        );
        self.active_rule_key = key;
        self.chunithm_gauge_active = true;
        self.gauge_specification = gauge_specification;
        self.gauge_block_caps = block_caps;
        self.judge_timing = judge_timing;
        if self.summary.judged == 0 {
            self.skill_remaining_limit = skill_rules
                .as_ref()
                .and_then(|r| r.death_penalty.map(|skill_death_penalty_rule| skill_death_penalty_rule.max_count));
        }
        self.skill_rules = skill_rules;
    }

    /// Converts current `gauge_points` into `(filled_blocks, partial_fill)` capped at `gauge_specification.max_blocks`.
    #[must_use]
    pub fn chunithm_gauge_blocks(&self) -> (u8, f32) {
        let max_b = self.gauge_specification.max_blocks.clamp(1, MAX_GAUGE_BLOCKS) as usize;
        let mut remainder = self.gauge_points.max(0.0);
        for i in 0..max_b {
            let block_size = self.gauge_block_caps[i].max(1.0);
            if remainder < block_size {
                return (i as u8, (remainder / block_size).clamp(0.0, 1.0) as f32);
            }
            remainder -= block_size;
        }
        (max_b as u8, 1.0)
    }

    /// Returns whether the clear condition is currently satisfied (`!track_failed && blocks >= clear_blocks`).
    #[must_use]
    pub fn is_cleared(&self) -> bool {
        if self.track_failed {
            return false;
        }
        let (blocks, _) = if self.chunithm_gauge_active {
            self.chunithm_gauge_blocks()
        } else {
            self.summary.clear_gauge()
        };
        let required_blocks = if self.chunithm_gauge_active {
            self.gauge_specification.clear_blocks
        } else {
            UMIGURI_CLEAR_BLOCKS
        };
        blocks >= required_blocks
    }

    /// Applies authentic CHUNITHM per-note gauge gain/loss plus equipped `Skill.xml`
    /// `gaugeAssist` and `deathPenalty` rules (including Track Fail when remaining limit hits 0).
    pub(super) fn apply_chunithm_hit_gauge_and_skill(&mut self, j: Judgment, sounds: &mut Vec<SoundEvent>) {
        // Retail CHUNITHM base gauge gain across an all-JC song is ~120,000 pts (~7 blocks without skill);
        // MISS subtracts proportional gauge points (clamped >= 0).
        let per_note = CHUNITHM_GAUGE_POINTS_PER_SONG / self.summary.total_notes.max(1) as f64;
        let base_delta = match j {
            Judgment::JusticeCritical => per_note,
            Judgment::Justice => per_note * JUSTICE_GAUGE_RATE,
            Judgment::Attack => per_note * ATTACK_GAUGE_RATE,
            Judgment::Miss => -per_note * MISS_GAUGE_RATE,
        };

        let tier = j as u8;
        let mut skill_delta = 0.0_f64;
        let mut triggered_milestone = false;
        let mut hit_death_penalty = false;

        if let Some(rules) = &self.skill_rules {
            for skill_gauge_assist_rule in &rules.gauge_assists {
                if skill_gauge_assist_rule.scene != assist_scene::GAMEPLAY {
                    continue;
                }
                // Combo milestone trigger (e.g. `skill104001` Combo Extend: every 100 combo -> +3500).
                if skill_gauge_assist_rule.combo_number > 0 {
                    if self.summary.combo > 0 && (self.summary.combo as u32).is_multiple_of(skill_gauge_assist_rule.combo_number) {
                        skill_delta += skill_gauge_assist_rule.value_add_gauge;
                        triggered_milestone = true;
                    }
                    continue;
                }
                let tier_matches = match skill_gauge_assist_rule.judge_range {
                    judge_range::AT_OR_ABOVE => skill_gauge_assist_rule.judge_tier == judge_tier::ANY || tier <= skill_gauge_assist_rule.judge_tier, // at-or-above (JC=1..Miss=4)
                    judge_range::AT_OR_BELOW => skill_gauge_assist_rule.judge_tier == judge_tier::ANY || tier >= skill_gauge_assist_rule.judge_tier, // at-or-below (e.g. Justice or worse)
                    _ => true,
                };
                if !tier_matches {
                    continue;
                }
                if skill_gauge_assist_rule.rate_add_percent > 0.0 && base_delta > 0.0 {
                    // `rateAddGauge = 175.0%` means total gain is `1.75x`, so skill adds `+0.75x`.
                    skill_delta += base_delta * ((skill_gauge_assist_rule.rate_add_percent / 100.0) - 1.0);
                }
                if skill_gauge_assist_rule.value_add_gauge.abs() > 0.0 {
                    skill_delta += skill_gauge_assist_rule.value_add_gauge;
                }
            }

            if let Some(skill_death_penalty_rule) = rules.death_penalty
                && tier >= skill_death_penalty_rule.min_bad_tier
                && let Some(remainder) = &mut self.skill_remaining_limit
            {
                *remainder = remainder.saturating_sub(1);
                if *remainder == 0 {
                    hit_death_penalty = true;
                }
            }
        }

        self.gauge_points = (self.gauge_points + base_delta + skill_delta).max(0.0);
        self.skill_bonus_gauge_points += skill_delta;

        if triggered_milestone {
            self.skill_mid_cutin_age = Some(0.0);
            sounds.push(SoundEvent::SkillIn);
        }
        if hit_death_penalty && !self.track_failed {
            self.track_failed = true;
            self.gauge_points = 0.0;
            self.display_gauge = 0.0;
            sounds.push(SoundEvent::ResultFailed);
        }
    }

    /// Applies `scene == 3` end-of-song `Skill.xml` bonuses (e.g. Campaign rank S/SS/SSS bonus,
    /// Limit Break 1,010,000 bonus).
    pub(super) fn apply_skill_end_bonuses(&mut self) {
        if !self.chunithm_gauge_active || self.track_failed {
            return;
        }
        let Some(rules) = &self.skill_rules else { return };
        let mut end_bonus = 0.0_f64;
        for skill_gauge_assist_rule in &rules.gauge_assists {
            if skill_gauge_assist_rule.scene != assist_scene::SONG_END {
                continue;
            }
            let condition_ok = match skill_gauge_assist_rule.score_condition {
                Some((target, true)) => self.summary.score == target,
                Some((target, false)) => self.summary.score >= target,
                None => true,
            };
            if condition_ok {
                end_bonus += skill_gauge_assist_rule.value_add_gauge;
            }
        }
        if end_bonus.abs() > 0.0 {
            self.gauge_points = (self.gauge_points + end_bonus).max(0.0);
            self.skill_bonus_gauge_points += end_bonus;
        }
    }
}
