//! Local CHUNITHM player score history, personal best tracking, and Rating (Best 30 + Recent 20).
//!
//! Persists per-chart records to `$XDG_DATA_HOME/lumina/chunithm_profile.tsv` (falling back to
//! `$HOME/.local/share/lumina/chunithm_profile.tsv`) without adding external dependencies.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::chunithm_db::ChunithmDatabase;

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
    pub score_diff: i32,
    pub single_play_rating: f32,
    pub old_player_rating: f32,
    pub new_player_rating: f32,
    pub overpower: f32,
    pub overpower_pct: f32,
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
            return exact.clamp(1.0, 17.0);
        }
        let has_plus = trimmed.ends_with('+');
        let base_str: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
        let base = base_str.parse::<f64>().unwrap_or(12.0).clamp(1.0, 16.0);
        if has_plus { base + 0.5 } else { base }
    }

    /// Loads the profile from `path` (or returns an empty profile if the file doesn't exist yet).
    #[must_use]
    pub fn load_from(path: &Path) -> Self {
        let mut prof = Self {
            records: HashMap::new(),
            recent_ratings: Vec::new(),
            storage_path: Some(path.to_path_buf()),
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return prof;
        };
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix("RECENT\t") {
                for tok in rest.split(',') {
                    if let Ok(v) = tok.trim().parse::<f64>()
                        && v.is_finite()
                    {
                        prof.recent_ratings.push(v);
                    }
                }
                continue;
            }
            let parts: Vec<&str> = trimmed.split('\t').collect();
            if parts.len() < 8 {
                continue;
            }
            let chart_key = parts[0].to_owned();
            let best_score = parts[1].parse::<u32>().unwrap_or(0);
            let chart_constant = parts[2].parse::<f64>().unwrap_or(12.0);
            let best_rating = parts[3].parse::<f64>().unwrap_or(0.0);
            let cleared = parts[4] == "1";
            let full_combo = parts[5] == "1";
            let all_justice = parts[6] == "1";
            let all_justice_critical = parts[7] == "1";
            prof.records.insert(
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
        prof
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
        best.truncate(30);
        let best_sum: f64 = best.iter().sum();

        let mut recent = self.recent_ratings.clone();
        recent.sort_by(|a, b| b.total_cmp(a));
        recent.truncate(20);
        let recent_sum: f64 = recent.iter().sum();

        // Standard CHUNITHM divisor is 50 (Best 30 + New/Recent 20), falling back to actual count
        // when the player has fewer than 50 plays so rating ramps sensibly on a fresh profile.
        let denom = (best.len() + recent.len()).max(1) as f64;
        let avg = (best_sum + recent_sum) / denom;
        ((avg * 100.0).floor() / 100.0) as f32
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
        db: Option<&ChunithmDatabase>,
        chart_key: &str,
        chart_constant: f64,
        score: u32,
        is_fc: bool,
        is_aj: bool,
        is_ajc: bool,
        fallback_rating: f32,
    ) -> PlayResultDelta {
        let single = db.map_or_else(
            || fallback_single_rating(chart_constant, score),
            |d| d.compute_single_play_rating(chart_constant, score),
        );
        let (op, op_pct) = db.map_or_else(
            || {
                let bonus = if is_ajc {
                    1.25
                } else if is_aj {
                    1.0
                } else if is_fc {
                    0.5
                } else {
                    0.0
                };
                let max_op = (chart_constant.max(1.0) + 3.0) * 5.0;
                let v = (single * 5.0 + if score >= 975_000 { bonus } else { 0.0 }).min(max_op);
                (v, (v / max_op * 100.0).clamp(0.0, 100.0))
            },
            |d| d.compute_overpower(chart_constant, score, is_fc, is_aj, is_ajc),
        );
        let prev = self.best_score(chart_key);
        let is_new_record = score > 0 && prev.is_none_or(|p| score > p);
        let score_diff = prev.map_or(score as i32, |p| score as i32 - p as i32);
        let old_rating = self.player_rating(fallback_rating);
        PlayResultDelta {
            previous_best: prev,
            is_new_record,
            score_diff,
            single_play_rating: single as f32,
            old_player_rating: old_rating,
            new_player_rating: old_rating.max(single as f32),
            overpower: op as f32,
            overpower_pct: op_pct as f32,
        }
    }

    /// Records a completed play, updates personal best & Best 30 + Recent 20, persists to disk,
    /// and returns the exact [`PlayResultDelta`].
    #[expect(clippy::too_many_arguments, clippy::fn_params_excessive_bools, reason = "records complete play outcome")]
    pub fn record_play(
        &mut self,
        db: Option<&ChunithmDatabase>,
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
        let prev = self.best_score(chart_key);
        let single = db.map_or_else(
            || fallback_single_rating(chart_constant, score),
            |d| d.compute_single_play_rating(chart_constant, score),
        );
        let (op, op_pct) = db.map_or_else(
            || {
                let bonus = if is_ajc {
                    1.25
                } else if is_aj {
                    1.0
                } else if is_fc {
                    0.5
                } else {
                    0.0
                };
                let max_op = (chart_constant.max(1.0) + 3.0) * 5.0;
                let v = (single * 5.0 + if score >= 975_000 { bonus } else { 0.0 }).min(max_op);
                (v, (v / max_op * 100.0).clamp(0.0, 100.0))
            },
            |d| d.compute_overpower(chart_constant, score, is_fc, is_aj, is_ajc),
        );

        let is_new_record = score > 0 && prev.is_none_or(|p| score > p);
        let score_diff = prev.map_or(score as i32, |p| score as i32 - p as i32);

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
            if self.recent_ratings.len() > 20 {
                let excess = self.recent_ratings.len() - 20;
                self.recent_ratings.drain(0..excess);
            }
        }
        let new_rating = self.player_rating(fallback_rating);
        self.save();

        PlayResultDelta {
            previous_best: prev,
            is_new_record,
            score_diff,
            single_play_rating: single as f32,
            old_player_rating: old_rating,
            new_player_rating: new_rating,
            overpower: op as f32,
            overpower_pct: op_pct as f32,
        }
    }
}

fn fallback_single_rating(cc: f64, score: u32) -> f64 {
    let raw = if score >= 1_009_000 {
        cc + 2.15
    } else if score >= 1_007_500 {
        cc + 2.0 + (f64::from(score - 1_007_500) / 1500.0) * 0.15
    } else if score >= 1_005_000 {
        cc + 1.5 + (f64::from(score - 1_005_000) / 2500.0) * 0.5
    } else if score >= 1_000_000 {
        cc + 1.0 + (f64::from(score - 1_000_000) / 5000.0) * 0.5
    } else if score >= 990_000 {
        cc + 0.6 + (f64::from(score - 990_000) / 10_000.0) * 0.4
    } else if score >= 975_000 {
        cc + (f64::from(score - 975_000) / 15_000.0) * 0.6
    } else if score >= 900_000 {
        (cc - 5.0).max(0.0) + (f64::from(score - 900_000) / 75_000.0) * 5.0_f64.min(cc)
    } else {
        0.0
    };
    (raw.max(0.0) * 100.0).floor() / 100.0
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
    fn records_personal_best_diff_and_best30_rating() {
        let mut prof = ChunithmProfile::default();
        let key = ChunithmProfile::chart_key("Melodiniq", 4, "16");
        assert_eq!(prof.best_score(&key), None);

        let d1 = prof.record_play(None, &key, 15.5, 1_005_000, true, false, false, false, 10.0);
        assert!(d1.is_new_record);
        assert_eq!(d1.previous_best, None);
        assert!((d1.single_play_rating - 17.0).abs() < 0.02);

        let d2 = prof.record_play(None, &key, 15.5, 1_009_000, true, true, true, false, 10.0);
        assert!(d2.is_new_record);
        assert_eq!(d2.previous_best, Some(1_005_000));
        assert_eq!(d2.score_diff, 4_000);
        assert!((d2.single_play_rating - 17.65).abs() < 0.02);

        let d3 = prof.record_play(None, &key, 15.5, 1_000_000, true, false, false, false, 10.0);
        assert!(!d3.is_new_record);
        assert_eq!(d3.previous_best, Some(1_009_000));
        assert_eq!(d3.score_diff, -9_000);
    }
}
