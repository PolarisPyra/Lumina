//! Local CHUNITHM player score history, personal best tracking, and Rating (Best 30 + Recent 20).
//!
//! Persists per-chart records to `$XDG_DATA_HOME/lumina/chunithm_profile.tsv` (falling back to
//! `$HOME/.local/share/lumina/chunithm_profile.tsv`) without adding external dependencies.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::database::{ChunithmDatabase, HUNDREDTHS_PER_UNIT, MINIMUM_CHART_CONSTANT, overpower, rating_offset, rating_score};
/// Best plays that count towards the player rating.
const BEST_RATING_COUNT: usize = 30;
/// Recent plays that count towards the player rating, and the number kept.
const RECENT_RATING_COUNT: usize = 20;
/// Tab-separated fields of a saved chart record.
const SAVED_RECORD_FIELDS: usize = 8;
/// Chart constant assumed when none can be read.
const UNKNOWN_CHART_CONSTANT: f64 = 12.0;
/// Highest chart constant taken from a level text with an exact number.
const HIGHEST_EXACT_LEVEL: f64 = 17.0;
/// Highest whole level taken from a level text that is not a plain number.
const HIGHEST_WHOLE_LEVEL: f64 = 16.0;
/// Chart constant added for a level with a plus.
const PLUS_LEVEL_OFFSET: f64 = 0.5;

/// Scores from each rank to the next, and the rating gained over them.
mod rating_step {
    pub(super) const A_SCORES: f64 = 75_000.0;
    pub(super) const A_GAIN: f64 = 5.0_f64;
    pub(super) const S_SCORES: f64 = 15_000.0;
    pub(super) const S_GAIN: f64 = 0.6;
    pub(super) const S_PLUS_SCORES: f64 = 10_000.0;
    pub(super) const S_PLUS_GAIN: f64 = 0.4;
    pub(super) const SS_SCORES: f64 = 5000.0;
    pub(super) const SS_GAIN: f64 = 0.5;
    pub(super) const SS_PLUS_SCORES: f64 = 2500.0;
    pub(super) const SS_PLUS_GAIN: f64 = 0.5;
    pub(super) const SSS_SCORES: f64 = 1500.0;
    pub(super) const SSS_GAIN: f64 = 0.15;
}

/// One persisted best-score entry for a `(title, difficulty)` chart key.
#[derive(Debug, Clone)]
pub struct ChartScoreRecord {
    pub chart_key: String,
    pub best_score: u32,
    pub chart_constant: f64,
    pub best_rating: f64,
    pub cleared: bool,
    pub full_combo: bool,
    pub all_justice: bool,
    pub all_justice_critical: bool,
}

/// Result summary delta computed when a chart finishes.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlayResultDelta {
    pub previous_best: Option<u32>,
    pub is_new_record: bool,
    pub score_difference: i32,
    pub single_play_rating: f32,
    pub old_player_rating: f32,
    pub new_player_rating: f32,
    pub overpower: f32,
    pub overpower_percent: f32,
}

/// Persistent local CHUNITHM score & rating profile.
#[derive(Debug, Default)]
pub struct ChunithmProfile {
    pub records: HashMap<String, ChartScoreRecord>,
    /// Recent play ratings (capped at 20, matching CHUNITHM's Recent/New 20 window).
    pub recent_ratings: Vec<f64>,
    storage_path: Option<PathBuf>,
}

impl ChunithmProfile {
    /// Builds a normalized key for a chart from `(title, difficulty, level)`.
    #[must_use]
    pub fn chart_key(title: &str, difficulty: usize, level: &str) -> String {
        let clean_title: String = title
            .chars()
            .map(|c| if c == '\t' || c == '\n' || c == '\r' { ' ' } else { c })
            .collect();
        let clean_level: String = level
            .chars()
            .map(|c| if c == '\t' || c == '\n' || c == '\r' { ' ' } else { c })
            .collect();
        format!("{clean_title}|{difficulty}|{clean_level}")
    }

    /// Parses an approximate chart constant from a level string like `"14+"`, `"15"`, `"13.7"`.
    #[must_use]
    pub fn estimate_chart_constant(level_text: &str) -> f64 {
        let trimmed = level_text.trim();
        if let Ok(exact) = trimmed.parse::<f64>() {
            return exact.clamp(MINIMUM_CHART_CONSTANT, HIGHEST_EXACT_LEVEL);
        }
        let has_plus = trimmed.ends_with('+');
        let base_text: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
        let base = base_text.parse::<f64>().unwrap_or(UNKNOWN_CHART_CONSTANT).clamp(MINIMUM_CHART_CONSTANT, HIGHEST_WHOLE_LEVEL);
        if has_plus { base + PLUS_LEVEL_OFFSET } else { base }
    }

    /// Loads the profile from `path` (or returns an empty profile if the file doesn't exist yet).
    #[must_use]
    pub fn load_from(path: &Path) -> Self {
        let mut profile = Self {
            records: HashMap::new(),
            recent_ratings: Vec::new(),
            storage_path: Some(path.to_path_buf()),
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return profile;
        };
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix("RECENT\t") {
                for token in rest.split(',') {
                    if let Ok(v) = token.trim().parse::<f64>()
                        && v.is_finite()
                    {
                        profile.recent_ratings.push(v);
                    }
                }
                continue;
            }
            let parts: Vec<&str> = trimmed.split('\t').collect();
            if parts.len() < SAVED_RECORD_FIELDS {
                continue;
            }
            let chart_key = parts[0].to_owned();
            let best_score = parts[1].parse::<u32>().unwrap_or(0);
            let chart_constant = parts[2].parse::<f64>().unwrap_or(UNKNOWN_CHART_CONSTANT);
            let best_rating = parts[3].parse::<f64>().unwrap_or(0.0);
            let cleared = parts[4] == "1";
            let full_combo = parts[5] == "1";
            let all_justice = parts[6] == "1";
            let all_justice_critical = parts[7] == "1";
            profile.records.insert(
                chart_key.clone(),
                ChartScoreRecord {
                    chart_key,
                    best_score,
                    chart_constant,
                    best_rating,
                    cleared,
                    full_combo,
                    all_justice,
                    all_justice_critical,
                },
            );
        }
        profile
    }

    /// Persists the profile to disk (best-effort; ignores I/O errors in read-only environments).
    pub fn save(&self) {
        let Some(path) = &self.storage_path else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut out = String::from("# Lumina CHUNITHM Profile v1\n");
        if !self.recent_ratings.is_empty() {
            out.push_str("RECENT\t");
            for (i, r) in self.recent_ratings.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{r:.2}");
            }
            out.push('\n');
        }
        let mut keys: Vec<&String> = self.records.keys().collect();
        keys.sort();
        for k in keys {
            let r = &self.records[k];
            let _ = writeln!(
                out,
                "{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}",
                r.chart_key,
                r.best_score,
                r.chart_constant,
                r.best_rating,
                u8::from(r.cleared),
                u8::from(r.full_combo),
                u8::from(r.all_justice),
                u8::from(r.all_justice_critical),
            );
        }
        let _ = std::fs::write(path, out);
    }

    /// Computes CHUNITHM player rating (average of Best 30 + Recent 20, truncated to 2 decimals).
    #[must_use]
    pub fn player_rating(&self, fallback_rating: f32) -> f32 {
        if self.records.is_empty() && self.recent_ratings.is_empty() {
            return fallback_rating;
        }
        let mut best: Vec<f64> = self.records.values().map(|r| r.best_rating).collect();
        best.sort_by(|a, b| b.total_cmp(a));
        best.truncate(BEST_RATING_COUNT);
        let best_sum: f64 = best.iter().sum();

        let mut recent = self.recent_ratings.clone();
        recent.sort_by(|a, b| b.total_cmp(a));
        recent.truncate(RECENT_RATING_COUNT);
        let recent_sum: f64 = recent.iter().sum();

        // Standard CHUNITHM divisor is 50 (Best 30 + New/Recent 20), falling back to actual count
        // when the player has fewer than 50 plays so rating ramps sensibly on a fresh profile.
        let denominator = (best.len() + recent.len()).max(1) as f64;
        let average = (best_sum + recent_sum) / denominator;
        ((average * HUNDREDTHS_PER_UNIT).floor() / HUNDREDTHS_PER_UNIT) as f32
    }

    /// Looks up the stored personal best score for `chart_key`, if any.
    #[must_use]
    pub fn best_score(&self, chart_key: &str) -> Option<u32> {
        self.records.get(chart_key).map(|r| r.best_score)
    }

    /// Evaluates the result delta without mutating storage (used for live result rendering).
    #[must_use]
    pub fn preview_result(
        &self,
        database: Option<&ChunithmDatabase>,
        chart_key: &str,
        chart_constant: f64,
        score: u32,
        is_fc: bool,
        is_aj: bool,
        is_ajc: bool,
        fallback_rating: f32,
    ) -> PlayResultDelta {
        let single = database.map_or_else(
            || fallback_single_rating(chart_constant, score),
            |d| d.compute_single_play_rating(chart_constant, score),
        );
        let (overpower, overpower_percent) = database.map_or_else(
            || {
                let bonus = if is_ajc {
                    overpower::ALL_JUSTICE_CRITICAL_BONUS
                } else if is_aj {
                    overpower::ALL_JUSTICE_BONUS
                } else if is_fc {
                    overpower::FULL_COMBO_BONUS
                } else {
                    0.0
                };
                let max_overpower = (chart_constant.max(MINIMUM_CHART_CONSTANT) + overpower::CHART_CONSTANT_OFFSET) * overpower::PER_RATING_POINT;
                let v = (single * overpower::PER_RATING_POINT + if score >= overpower::BONUS_MINIMUM_SCORE { bonus } else { 0.0 }).min(max_overpower);
                (v, (v / max_overpower * 100.0).clamp(0.0, 100.0))
            },
            |d| d.compute_overpower(chart_constant, score, is_fc, is_aj, is_ajc),
        );
        let previous = self.best_score(chart_key);
        let is_new_record = score > 0 && previous.is_none_or(|p| score > p);
        let score_difference = previous.map_or(score as i32, |p| score as i32 - p as i32);
        let old_rating = self.player_rating(fallback_rating);
        PlayResultDelta {
            previous_best: previous,
            is_new_record,
            score_difference,
            single_play_rating: single as f32,
            old_player_rating: old_rating,
            new_player_rating: old_rating.max(single as f32),
            overpower: overpower as f32,
            overpower_percent: overpower_percent as f32,
        }
    }

    /// Records a completed play, updates personal best & Best 30 + Recent 20, persists to disk,
    /// and returns the exact [`PlayResultDelta`].
    #[expect(clippy::too_many_arguments, clippy::fn_params_excessive_bools, reason = "records complete play outcome")]
    pub fn record_play(
        &mut self,
        database: Option<&ChunithmDatabase>,
        chart_key: &str,
        chart_constant: f64,
        score: u32,
        cleared: bool,
        is_fc: bool,
        is_aj: bool,
        is_ajc: bool,
        fallback_rating: f32,
    ) -> PlayResultDelta {
        let old_rating = self.player_rating(fallback_rating);
        let previous = self.best_score(chart_key);
        let single = database.map_or_else(
            || fallback_single_rating(chart_constant, score),
            |d| d.compute_single_play_rating(chart_constant, score),
        );
        let (overpower, overpower_percent) = database.map_or_else(
            || {
                let bonus = if is_ajc {
                    overpower::ALL_JUSTICE_CRITICAL_BONUS
                } else if is_aj {
                    overpower::ALL_JUSTICE_BONUS
                } else if is_fc {
                    overpower::FULL_COMBO_BONUS
                } else {
                    0.0
                };
                let max_overpower = (chart_constant.max(MINIMUM_CHART_CONSTANT) + overpower::CHART_CONSTANT_OFFSET) * overpower::PER_RATING_POINT;
                let v = (single * overpower::PER_RATING_POINT + if score >= overpower::BONUS_MINIMUM_SCORE { bonus } else { 0.0 }).min(max_overpower);
                (v, (v / max_overpower * 100.0).clamp(0.0, 100.0))
            },
            |d| d.compute_overpower(chart_constant, score, is_fc, is_aj, is_ajc),
        );

        let is_new_record = score > 0 && previous.is_none_or(|p| score > p);
        let score_difference = previous.map_or(score as i32, |p| score as i32 - p as i32);

        let entry = self.records.entry(chart_key.to_owned()).or_insert_with(|| ChartScoreRecord {
            chart_key: chart_key.to_owned(),
            best_score: 0,
            chart_constant,
            best_rating: 0.0,
            cleared: false,
            full_combo: false,
            all_justice: false,
            all_justice_critical: false,
        });
        if score > entry.best_score {
            entry.best_score = score;
        }
        if single > entry.best_rating {
            entry.best_rating = single;
        }
        entry.chart_constant = chart_constant;
        entry.cleared |= cleared;
        entry.full_combo |= is_fc;
        entry.all_justice |= is_aj;
        entry.all_justice_critical |= is_ajc;

        if score > 0 {
            self.recent_ratings.push(single);
            if self.recent_ratings.len() > RECENT_RATING_COUNT {
                let excess = self.recent_ratings.len() - RECENT_RATING_COUNT;
                self.recent_ratings.drain(0..excess);
            }
        }
        let new_rating = self.player_rating(fallback_rating);
        self.save();

        PlayResultDelta {
            previous_best: previous,
            is_new_record,
            score_difference,
            single_play_rating: single as f32,
            old_player_rating: old_rating,
            new_player_rating: new_rating,
            overpower: overpower as f32,
            overpower_percent: overpower_percent as f32,
        }
    }
}

fn fallback_single_rating(cc: f64, score: u32) -> f64 {
    let raw = if score >= rating_score::SSS_PLUS {
        cc + rating_offset::SSS_PLUS
    } else if score >= rating_score::SSS {
        cc + rating_offset::SSS + (f64::from(score - rating_score::SSS) / rating_step::SSS_SCORES) * rating_step::SSS_GAIN
    } else if score >= rating_score::SS_PLUS {
        cc + rating_offset::SS_PLUS + (f64::from(score - rating_score::SS_PLUS) / rating_step::SS_PLUS_SCORES) * rating_step::SS_PLUS_GAIN
    } else if score >= rating_score::SS {
        cc + rating_offset::SS + (f64::from(score - rating_score::SS) / rating_step::SS_SCORES) * rating_step::SS_GAIN
    } else if score >= rating_score::S_PLUS {
        cc + rating_offset::S_PLUS + (f64::from(score - rating_score::S_PLUS) / rating_step::S_PLUS_SCORES) * rating_step::S_PLUS_GAIN
    } else if score >= rating_score::S {
        cc + (f64::from(score - rating_score::S) / rating_step::S_SCORES) * rating_step::S_GAIN
    } else if score >= rating_score::A {
        (cc - rating_offset::BELOW_S_AT_A).max(0.0) + (f64::from(score - rating_score::A) / rating_step::A_SCORES) * rating_step::A_GAIN.min(cc)
    } else {
        0.0
    };
    (raw.max(0.0) * HUNDREDTHS_PER_UNIT).floor() / HUNDREDTHS_PER_UNIT
}

fn default_profile_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.trim().is_empty()
    {
        return Path::new(&xdg).join("lumina/chunithm_profile.tsv");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return Path::new(&home).join(".local/share/lumina/chunithm_profile.tsv");
    }
    PathBuf::from("chunithm_profile.tsv")
}

/// Global singleton profile shared by gameplay HUD & Result screen.
pub fn global_profile() -> &'static Mutex<ChunithmProfile> {
    static PROFILE: OnceLock<Mutex<ChunithmProfile>> = OnceLock::new();
    PROFILE.get_or_init(|| Mutex::new(ChunithmProfile::load_from(&default_profile_path())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_personal_best_difference_and_best30_rating() {
        let mut profile = ChunithmProfile::default();
        let key = ChunithmProfile::chart_key("Melodiniq", 4, "16");
        assert_eq!(profile.best_score(&key), None);

        let d1 = profile.record_play(None, &key, 15.5, 1_005_000, true, false, false, false, 10.0);
        assert!(d1.is_new_record);
        assert_eq!(d1.previous_best, None);
        assert!((d1.single_play_rating - 17.0).abs() < 0.02);

        let d2 = profile.record_play(None, &key, 15.5, 1_009_000, true, true, true, false, 10.0);
        assert!(d2.is_new_record);
        assert_eq!(d2.previous_best, Some(1_005_000));
        assert_eq!(d2.score_difference, 4_000);
        assert!((d2.single_play_rating - 17.65).abs() < 0.02);

        let d3 = profile.record_play(None, &key, 15.5, 1_000_000, true, false, false, false, 10.0);
        assert!(!d3.is_new_record);
        assert_eq!(d3.previous_best, Some(1_009_000));
        assert_eq!(d3.score_difference, -9_000);
    }
}
