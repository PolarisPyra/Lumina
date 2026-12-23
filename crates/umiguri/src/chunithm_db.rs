//! Runtime parser for CHUNITHM binary database tables (`App/data/db/*.bin`),
//! XML game tables (`A000/gameTable/gameTable*/GameTable.xml`), and gauge definitions
//! (`A000/gauge/gauge*/Gauge.xml`).
//!
//! All tables are loaded dynamically from the user's CHUNITHM data directory with
//! option-pack overrides (`A000`, `options/A*`). Every lookup method provides safe
//! fallback defaults matching the retail CHUNITHM VERSE / Mate Plus values so callers
//! work identically even when an installation omits optional tables.

#![expect(clippy::cast_precision_loss, reason = "table indices and counts are small")]

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use crate::chunithm_fs::ChunithmRoots;

// -----------------------------------------------------------------------------
// Low-level little-endian cursor for SEGA `App/data/db/*TableRecord.bin`
// -----------------------------------------------------------------------------

struct BinCursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> BinCursor<'a> {
    const fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn read_u32(&mut self) -> Option<u32> {
        let end = self.pos.checked_add(4)?;
        let slice = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    fn read_f64(&mut self) -> Option<f64> {
        let end = self.pos.checked_add(8)?;
        let slice = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(f64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]))
    }

    fn read_str(&mut self) -> Option<String> {
        let len = self.read_u32()? as usize;
        let end = self.pos.checked_add(len)?;
        let slice = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(String::from_utf8_lossy(slice).into_owned())
    }
}

// -----------------------------------------------------------------------------
// Typed `App/data/db/*.bin` Records
// -----------------------------------------------------------------------------

/// Row from `AcroartsTableRecord.bin` (AcroArts `.afb` scene/VFX/counter/filter manifest).
#[derive(Debug, Clone)]
pub struct AcroartsRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    pub file_name: String,
    pub layer_id: u32,
    pub flag: u32,
}

/// Row from `ModelTableRecord.bin` (3D `.svo` asset filename and authored base lane width).
#[derive(Debug, Clone)]
pub struct ModelRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    pub file_name: String,
    /// Authored base lane width of the `.svo` mesh (`0` for non-note models like `GoalLine`).
    /// `chusanApp.exe` (`0xb55490` / `0xb55500`) scales every note SVO horizontally by
    /// `note_width / base_width`.
    pub base_width: u32,
}

/// Row from `LayerTableRecord.bin` (draw layer name + priority).
#[derive(Debug, Clone)]
pub struct LayerRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    pub priority: u32,
}

/// Row from `NotesEffectTableRecord.bin` (14 AcroArts effect IDs per note event).
#[derive(Debug, Clone)]
pub struct NotesEffectRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    /// `0..=10`: hit/bomb/width variants, `11`: reaction, `12`: judgment text (`25` Tap / `26` AirAction), `13`: keep.
    pub effect_ids: [u32; 14],
}

impl NotesEffectRecord {
    #[must_use]
    pub const fn text_effect_id(&self) -> u32 {
        self.effect_ids[12]
    }

    #[must_use]
    pub const fn keep_effect_id(&self) -> u32 {
        self.effect_ids[13]
    }
}

/// Row from `FieldLineFileTableRecord.bin`.
#[derive(Debug, Clone)]
pub struct FieldLineFileRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    /// Model table IDs for `[barline, div02, div04, div08, div16]`.
    pub model_ids: [u32; 5],
}

/// Row from `PlayOptionJudgePosTableRecord.bin` (`Bottom`/`Middle`/`Top`/`Sky`).
#[derive(Debug, Clone)]
pub struct JudgePosRecord {
    pub id: u32,
    pub code: String,
    pub label: String,
    /// Cabinet-unit Z offset (`0.0`, `-40.0`, `-80.0`, `-100.0`).
    pub z_offset_cab: f64,
}

/// Row from `PlayOptionFieldWallPositionTableRecord.bin` (`0..=16`).
#[derive(Debug, Clone)]
pub struct FieldWallPosRecord {
    pub id: u32,
    pub code: String,
    pub label: String,
    /// Cabinet-unit Z coordinate (`-460.0` .. `-55.2`).
    pub z_cab: f64,
}

/// Row from `ScoreRankTableRecord.bin`.
#[derive(Debug, Clone)]
pub struct ScoreRankRecord {
    pub id: u32,
    pub code: String,
    pub label: String,
    pub min_score: u32,
}

/// Row from `ScoreGaugeNumTableRecord.bin`.
#[derive(Debug, Clone)]
pub struct ScoreGaugeBlockRecord {
    pub id: u32,
    pub code: String,
    pub label: String,
    pub points: u32,
}

/// Row from `RatingCalcTblTableRecord.bin` (score breakpoints for rating interpolation).
#[derive(Debug, Clone)]
pub struct RatingScorePoint {
    pub id: u32,
    pub score: u32,
    pub ratio: f64,
}

/// Row from `RatingCalcValueTableRecord.bin` (rating values at each score breakpoint for a base level).
#[derive(Debug, Clone)]
pub struct RatingLevelRow {
    pub id: u32,
    pub base_level: f64,
    /// Rating outputs corresponding to the 11 breakpoints in `RatingCalcTblTableRecord.bin`.
    pub values: [f64; 11],
}

/// Row from `RatingColorTableRecord.bin`.
#[derive(Debug, Clone)]
pub struct RatingColorRecord {
    pub id: u32,
    pub name: String,
    pub min_rating_x100: u32,
}

/// Row from `RatingEffectColorTableRecord.bin`.
#[derive(Debug, Clone)]
pub struct RatingEffectColorRecord {
    pub id: u32,
    pub name: String,
    pub min_rating_x100: u32,
    pub aux_rating_x100: u32,
    pub param2: u32,
    pub param3: u32,
    pub effect_tier: u32,
}

/// Row from `SkillCategoryTableRecord.bin`.
#[derive(Debug, Clone)]
pub struct SkillCategoryRecord {
    pub id: u32,
    pub name: String,
    pub display_tag: String,
    pub sort_order: u32,
}

// -----------------------------------------------------------------------------
// XML `A000/gameTable` & `A000/gauge` Records
// -----------------------------------------------------------------------------

/// One row inside an `A000/gameTable/gameTable*/GameTable.xml` file.
#[derive(Debug, Clone)]
pub struct GameTableRecord {
    pub rec_type: i32,
    pub str0: String,
    pub values: [i64; 4],
}

/// Parsed `GameTable.xml` keyed by table numeric ID (`0..=32`).
#[derive(Debug, Clone)]
pub struct GameTable {
    pub id: u32,
    pub name: String,
    pub records: Vec<GameTableRecord>,
}

/// Per-difficulty gauge parameters from `A000/gauge/gauge*/Gauge.xml`.
#[derive(Debug, Clone, Copy)]
pub struct GaugeDifficultySpec {
    /// Required blocks to achieve CLEAR (e.g. `normGauge / 100` -> 2, 3, or 4).
    pub clear_blocks: u8,
    /// Maximum reachable gauge blocks (`maxGauge / 100` -> 9..=12).
    pub max_blocks: u8,
    /// Raw `normGauge` (`200`, `300`, `400`).
    pub norm_gauge: u32,
    /// Raw `maxGauge` (`900`, `1000`, `1100`, `1200`).
    pub max_gauge: u32,
    /// Raw `recoveryGauge` (`400`).
    pub recovery_gauge: u32,
}

impl Default for GaugeDifficultySpec {
    fn default() -> Self {
        Self {
            clear_blocks: 3,
            max_blocks: 10,
            norm_gauge: 300,
            max_gauge: 1000,
            recovery_gauge: 400,
        }
    }
}

/// Parsed `Gauge.xml` (`gauge000031`, `gauge000032`, `gauge000034`, ...).
#[derive(Debug, Clone)]
pub struct GaugeSet {
    pub id: u32,
    pub data_name: String,
    pub name: String,
    /// Indexed by difficulty (`0`=Basic, `1`=Advanced, `2`=Expert, `3`=Master, `4`=Ultima, `5`=World's End).
    pub per_difficulty: [GaugeDifficultySpec; 6],
}

// -----------------------------------------------------------------------------
// Unified Runtime Database Container
// -----------------------------------------------------------------------------

/// Complete dynamically loaded CHUNITHM runtime database (`db/*.bin` + `gameTable/*.xml` + `gauge/*.xml`).
#[derive(Debug, Default)]
pub struct ChunithmDatabase {
    pub acroarts: Vec<AcroartsRecord>,
    pub layers: Vec<LayerRecord>,
    pub models: Vec<ModelRecord>,
    /// Lowercase `.svo` stem (without `.svo`) -> `ModelRecord::base_width` from `ModelTableRecord.bin`.
    pub model_base_widths: HashMap<String, u32>,
    pub notes_effects: Vec<NotesEffectRecord>,
    pub field_line_files: Vec<FieldLineFileRecord>,
    pub judge_positions: Vec<JudgePosRecord>,
    pub field_wall_positions: Vec<FieldWallPosRecord>,
    pub score_ranks: Vec<ScoreRankRecord>,
    pub gauge_blocks: Vec<ScoreGaugeBlockRecord>,
    pub rating_score_points: Vec<RatingScorePoint>,
    pub rating_level_rows: Vec<RatingLevelRow>,
    pub rating_colors: Vec<RatingColorRecord>,
    pub rating_effect_colors: Vec<RatingEffectColorRecord>,
    pub skill_categories: Vec<SkillCategoryRecord>,
    pub game_tables: BTreeMap<u32, GameTable>,
    pub gauge_sets: BTreeMap<u32, GaugeSet>,
}

impl ChunithmDatabase {
    /// Loads all `App/data/db/*.bin` tables, `A000/gameTable/*.xml`, and `A000/gauge/*.xml`
    /// across `roots.packs` (later option packs override earlier ones).
    #[must_use]
    pub fn load(roots: &ChunithmRoots) -> Self {
        let db_dir = roots.data_dir.join("db");
        let models = parse_model_table(&db_dir.join("ModelTableRecord.bin")).unwrap_or_default();
        let mut model_base_widths = HashMap::with_capacity(models.len());
        for m in &models {
            if let Some(stem) = m.file_name.strip_suffix(".svo").or_else(|| m.file_name.strip_suffix(".SVO")) {
                model_base_widths.insert(stem.to_ascii_lowercase(), m.base_width);
            }
        }
        let mut db = Self {
            acroarts: parse_acroarts_table(&db_dir.join("AcroartsTableRecord.bin")).unwrap_or_default(),
            layers: parse_layer_table(&db_dir.join("LayerTableRecord.bin")).unwrap_or_default(),
            models,
            model_base_widths,
            notes_effects: parse_notes_effect_table(&db_dir.join("NotesEffectTableRecord.bin")).unwrap_or_default(),
            field_line_files: parse_field_line_file_table(&db_dir.join("FieldLineFileTableRecord.bin"))
                .unwrap_or_default(),
            judge_positions: parse_judge_pos_table(&db_dir.join("PlayOptionJudgePosTableRecord.bin"))
                .unwrap_or_default(),
            field_wall_positions: parse_field_wall_pos_table(&db_dir.join("PlayOptionFieldWallPositionTableRecord.bin"))
                .unwrap_or_default(),
            score_ranks: parse_score_rank_table(&db_dir.join("ScoreRankTableRecord.bin")).unwrap_or_default(),
            gauge_blocks: parse_score_gauge_table(&db_dir.join("ScoreGaugeNumTableRecord.bin")).unwrap_or_default(),
            rating_score_points: parse_rating_calc_tbl(&db_dir.join("RatingCalcTblTableRecord.bin"))
                .unwrap_or_default(),
            rating_level_rows: parse_rating_calc_value(&db_dir.join("RatingCalcValueTableRecord.bin"))
                .unwrap_or_default(),
            rating_colors: parse_rating_color_table(&db_dir.join("RatingColorTableRecord.bin")).unwrap_or_default(),
            rating_effect_colors: parse_rating_effect_color_table(&db_dir.join("RatingEffectColorTableRecord.bin"))
                .unwrap_or_default(),
            skill_categories: parse_skill_category_table(&db_dir.join("SkillCategoryTableRecord.bin"))
                .unwrap_or_default(),
            game_tables: BTreeMap::new(),
            gauge_sets: BTreeMap::new(),
        };

        for pack in &roots.packs {
            scan_game_tables(pack, &mut db.game_tables);
            scan_gauge_sets(pack, &mut db.gauge_sets);
        }
        db
    }

    /// Returns the cabinet-unit Z offset for `judge_pos_idx` (`0..=3`) from
    /// `PlayOptionJudgePosTableRecord.bin`, scaled by `16.0` into Lumina playfield world Z.
    #[must_use]
    pub fn judge_pos_world_z(&self, judge_pos_idx: usize) -> f32 {
        if let Some(rec) = self.judge_positions.get(judge_pos_idx) {
            (rec.z_offset_cab * 16.0) as f32
        } else {
            const FALLBACK: [f32; 4] = [0.0, -40.0 * 16.0, -80.0 * 16.0, -100.0 * 16.0];
            FALLBACK[judge_pos_idx.min(3)]
        }
    }

    /// Returns the CHUNITHM field wall progress (`Pg` in `CHU_FIELD_Z_SPAN = 6400.0`) for
    /// wall step `0..=16` using `PlayOptionFieldWallPositionTableRecord.bin`.
    ///
    /// In `chusanApp.exe`, `Z_judge = -65.0` cabinet and `Z_cab` runs from `-460.0` (step 0)
    /// to `-55.2` (step 16), so distance ahead of the judge line is `(-z_cab - 65.0) * 16.0`.
    #[must_use]
    pub fn field_wall_progress(&self, wall_step: u8) -> f64 {
        let step = usize::from(wall_step.min(16));
        if step == 0 {
            return 6960.0 / 6400.0;
        }
        if let Some(rec) = self.field_wall_positions.get(step) {
            // Map `-460.0` -> `1.0875` (`6960/6400`) and `-55.2` -> `0.0` proportionally.
            let dist_cab = (-rec.z_cab - 55.2).max(0.0);
            let max_dist_cab = 460.0 - 55.2;
            (dist_cab / max_dist_cab) * (6960.0 / 6400.0)
        } else {
            let wall = wall_step.min(16);
            if wall == 16 {
                -0.02
            } else {
                f64::from(15 - wall) / 15.0 * (6960.0 / 6400.0)
            }
        }
    }

    /// Returns whether note effect index `record_id` uses `EF_AirAction_text` (`26`) vs
    /// `EF_Tap_text` (`25`), driven dynamically by `NotesEffectTableRecord.bin`.
    #[must_use]
    pub fn notes_effect_uses_air_text(&self, record_id: u32) -> Option<bool> {
        self.notes_effects
            .iter()
            .find(|r| r.id == record_id)
            .map(|r| r.text_effect_id() == 26)
    }

    /// Returns the point capacity of gauge block `block_idx` (`0`-indexed) from
    /// `ScoreGaugeNumTableRecord.bin`.
    #[must_use]
    pub fn gauge_block_points(&self, block_idx: usize) -> f64 {
        const FALLBACK: [f64; 12] = [
            12_000.0, 12_000.0, 18_000.0, 18_000.0, 18_000.0, 18_000.0,
            18_000.0, 18_000.0, 24_000.0, 24_000.0, 30_000.0, 30_000.0,
        ];
        if let Some(rec) = self.gauge_blocks.get(block_idx) {
            return f64::from(rec.points.max(1));
        }
        if let Some(last) = self.gauge_blocks.last() {
            return f64::from(last.points.max(1));
        }
        FALLBACK[block_idx.min(FALLBACK.len() - 1)]
    }

    /// Resolves per-difficulty gauge parameters from `A000/gauge/gauge*/Gauge.xml`.
    /// Defaults to `gauge000032` (standard 3-block clear, 10-block master max) when `gauge_id == 0`.
    #[must_use]
    pub fn gauge_spec(&self, gauge_id: u32, difficulty: usize) -> GaugeDifficultySpec {
        let diff = difficulty.min(5);
        let target_id = if gauge_id == 0 { 32 } else { gauge_id };
        if let Some(set) = self.gauge_sets.get(&target_id).or_else(|| self.gauge_sets.values().next()) {
            return set.per_difficulty[diff];
        }
        GaugeDifficultySpec::default()
    }

    /// Returns the SurfRide `A_rating_change_color` frame index (`0.0..=10.0`) from
    /// `RatingColorTableRecord.bin`.
    #[must_use]
    pub fn rating_color_frame(&self, rating: f32) -> f32 {
        let r_x100 = (rating.max(0.0) * 100.0).floor() as u32;
        if !self.rating_colors.is_empty() {
            let mut best = 0u32;
            for rec in &self.rating_colors {
                if r_x100 >= rec.min_rating_x100 && (rec.id <= 1 || rec.min_rating_x100 > 0) {
                    // Blue (0) and Green (1) both have threshold 0; match arcade behavior
                    // where >= 2.00 shows Green and < 2.00 shows Blue.
                    if rec.id == 1 && r_x100 < 200 {
                        continue;
                    }
                    best = rec.id;
                }
            }
            return best.min(10) as f32;
        }
        if rating >= 17.0 {
            10.0
        } else if rating >= 16.0 {
            9.0
        } else if rating >= 15.25 {
            8.0
        } else if rating >= 14.5 {
            7.0
        } else if rating >= 13.25 {
            6.0
        } else if rating >= 12.0 {
            5.0
        } else if rating >= 10.0 {
            4.0
        } else if rating >= 7.0 {
            3.0
        } else if rating >= 4.0 {
            2.0
        } else if rating >= 2.0 {
            1.0
        } else {
            0.0
        }
    }

    /// Returns the SurfRide `A_rating_eff_change` tier frame (`0.0..=6.0`) using
    /// `gameTable000028` (Rating Effect Thresholds) and `RatingEffectColorTableRecord.bin`.
    #[must_use]
    pub fn rating_effect_frame(&self, rating: f32) -> f32 {
        if let Some(gt) = self.game_tables.get(&28)
            && !gt.records.is_empty()
        {
            let r_x100 = (rating.max(0.0) * 100.0).floor() as i64;
            // For ratings below the 16.00 rainbow-effect table, fall back to standard bronze/silver/gold/plat aura.
            if r_x100 >= 1600 {
                let mut tier = 0_i64;
                for rec in &gt.records {
                    let min_r = rec.values[0];
                    let eff_id = rec.values[3];
                    if eff_id > 0 && r_x100 >= min_r {
                        tier = eff_id;
                    }
                }
                if r_x100 >= 1700 {
                    return tier.min(6) as f32;
                }
                return 4.0;
            }
        }
        if rating >= 17.0 {
            5.0
        } else if rating >= 16.0 {
            4.0
        } else if rating >= 15.25 {
            3.0
        } else if rating >= 14.5 {
            2.0
        } else if rating >= 13.25 {
            1.0
        } else {
            0.0
        }
    }

    /// Computes authentic CHUNITHM single-play Rating from `chart_constant` (e.g. `15.4`) and
    /// `score` (`0..=1_010_000`) using `RatingCalcTblTableRecord.bin` and `RatingCalcValueTableRecord.bin`.
    #[must_use]
    pub fn compute_single_play_rating(&self, chart_constant: f64, score: u32) -> f64 {
        let cc = chart_constant.clamp(0.0, 20.0);
        if score == 0 {
            return 0.0;
        }
        // Use the exact CHUNITHM piecewise linear interpolation over `RatingCalcTblTableRecord.bin`
        // (`[0, 500k, 800k, 900k, 975k, 990k, 1000k, 1005k, 1007500, 1009k, 1010k]`) and the
        // level-row offsets from `RatingCalcValueTableRecord.bin`.
        let scores: Vec<u32> = if self.rating_score_points.len() == 11 {
            self.rating_score_points.iter().map(|p| p.score).collect()
        } else {
            vec![0, 500_000, 800_000, 900_000, 975_000, 990_000, 1_000_000, 1_005_000, 1_007_500, 1_009_000, 1_010_000]
        };

        // Evaluate rating at a given breakpoint index `k` for continuous `cc`:
        // `RatingCalcValueTableRecord` stores integer base levels `0..=26`; interpolate linearly between
        // `floor(cc)` and `ceil(cc)` when available, else use standard CHUNITHM VERSE offsets.
        let val_at = |k: usize| -> f64 {
            if self.rating_level_rows.len() >= 20 {
                let lo = (cc.floor() as usize).min(self.rating_level_rows.len() - 1);
                let hi = (lo + 1).min(self.rating_level_rows.len() - 1);
                let frac = cc - cc.floor();
                let v0 = self.rating_level_rows[lo].values[k];
                let v1 = self.rating_level_rows[hi].values[k];
                v0 + (v1 - v0) * frac
            } else {
                match k {
                    0..=1 => 0.0,
                    2 => (cc - 5.0).max(0.0) * 0.5,
                    3 => (cc - 5.0).max(0.0),
                    4 => cc,
                    5 => cc + 0.6,
                    6 => cc + 1.0,
                    7 => cc + 1.5,
                    8 => cc + 2.0,
                    _ => cc + 2.15,
                }
            }
        };

        if score >= *scores.last().unwrap_or(&1_010_000) {
            return (val_at(scores.len() - 1) * 100.0).floor() / 100.0;
        }
        for i in 0..scores.len().saturating_sub(1) {
            let s0 = scores[i];
            let s1 = scores[i + 1];
            if score >= s0 && score <= s1 {
                let t = if s1 > s0 {
                    f64::from(score - s0) / f64::from(s1 - s0)
                } else {
                    0.0
                };
                let raw = val_at(i) + (val_at(i + 1) - val_at(i)) * t;
                return (raw.max(0.0) * 100.0).floor() / 100.0;
            }
        }
        0.0
    }

    /// Computes CHUNITHM single-chart OverPower `(op_value, op_percent)` using
    /// `gameTable000030` (OverPower section table) and `gameTable000031` (OverPower bonus table).
    #[must_use]
    pub fn compute_overpower(
        &self,
        chart_constant: f64,
        score: u32,
        is_full_combo: bool,
        is_all_justice: bool,
        is_all_justice_critical: bool,
    ) -> (f64, f64) {
        let cc = chart_constant.max(1.0);
        let max_op = (cc + 3.0) * 5.0;
        let single_rating = self.compute_single_play_rating(cc, score);
        // Bonus from `gameTable000031` (values in hundredths: FC=+50 (+0.50), AJ=+100 (+1.00), AJC=+125 (+1.25)).
        let (fc_bonus, aj_bonus, ajc_bonus) = if let Some(gt) = self.game_tables.get(&31)
            && gt.records.len() >= 4
        {
            let b_fc = gt.records[3].values[0] as f64 / 100.0;
            let b_aj = gt.records[1].values[0] as f64 / 100.0;
            let b_ajc = (gt.records[1].values[0] + gt.records[2].values[0] / 4) as f64 / 100.0;
            (b_fc, b_aj, b_ajc)
        } else {
            (0.5, 1.0, 1.25)
        };
        let bonus = if is_all_justice_critical {
            ajc_bonus
        } else if is_all_justice {
            aj_bonus
        } else if is_full_combo {
            fc_bonus
        } else {
            0.0
        };
        let op = if score >= 975_000 {
            (single_rating * 5.0 + bonus).min(max_op)
        } else {
            (single_rating * 5.0).max(0.0)
        };
        let pct = if max_op > 0.0 {
            (op / max_op * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        ((op * 100.0).floor() / 100.0, (pct * 100.0).floor() / 100.0)
    }

    /// Returns the `.afb` filename for an AcroArts manifest entry by `name` (e.g. `"CountComboS"`,
    /// `"CountScoreS"`, `"CountBorderS"`, `"FLT_ST_Use"`, `"ColorFilter"`), case-insensitively.
    #[must_use]
    pub fn acroarts_file(&self, name: &str) -> Option<&str> {
        self.acroarts
            .iter()
            .find(|r| r.name.eq_ignore_ascii_case(name) && !r.file_name.is_empty())
            .map(|r| r.file_name.as_str())
    }

    /// Returns the `AcroartsRecord` for numeric `id` (`0..=63`).
    #[must_use]
    pub fn acroarts_by_id(&self, id: u32) -> Option<&AcroartsRecord> {
        self.acroarts.iter().find(|r| r.id == id)
    }

    /// Returns layer priority from `LayerTableRecord.bin` by layer name (case-insensitive).
    #[must_use]
    pub fn layer_priority(&self, name: &str) -> Option<u32> {
        self.layers
            .iter()
            .find(|l| l.name.eq_ignore_ascii_case(name))
            .map(|l| l.priority)
    }

    /// Returns the authored base lane width of a note `.svo` stem from `ModelTableRecord.bin`
    /// (`chusanApp.exe:0xb55490` / `0xb55500`), falling back to the retail CHUNITHM bucket
    /// tables (`{1,2,3,4,6,8,16}` for standard notes, `{1,2,3,4,5,6,8,10,12,14,16}` for
    /// `ntt_slideend`, `4` for `ntt_airladgrd_04` / `ntt_airarch_bar`) when the DB table is absent.
    #[must_use]
    pub fn model_base_width(&self, stem: &str, requested_width: usize) -> u32 {
        if let Some(&w) = self.model_base_widths.get(&stem.to_ascii_lowercase()) {
            return w;
        }
        default_model_base_width(stem, requested_width)
    }
}

/// Retail CHUNITHM `ModelTableRecord.bin` fallback bucket width for a note `.svo` stem.
#[must_use]
pub(crate) fn default_model_base_width(stem: &str, requested_width: usize) -> u32 {
    const STD_BUCKET: [u32; 17] = [0, 1, 2, 3, 4, 6, 6, 8, 8, 16, 16, 16, 16, 16, 16, 16, 16];
    const SLIDEEND_BUCKET: [u32; 17] = [0, 1, 2, 3, 4, 5, 6, 8, 8, 10, 10, 12, 12, 14, 14, 16, 16];
    if stem.eq_ignore_ascii_case("ntt_airladgrd_04") || stem.eq_ignore_ascii_case("ntt_airarch_bar") {
        return 4;
    }
    let w = requested_width.clamp(1, 16);
    if stem.starts_with("ntt_slideend_") {
        SLIDEEND_BUCKET[w]
    } else if stem.starts_with("ntt_") {
        STD_BUCKET[w]
    } else {
        0
    }
}

// -----------------------------------------------------------------------------
// Binary Parsers
// -----------------------------------------------------------------------------

fn parse_acroarts_table(path: &Path) -> Option<Vec<AcroartsRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(AcroartsRecord {
            id: cur.read_u32()?,
            name: cur.read_str()?,
            label: cur.read_str()?,
            file_name: cur.read_str()?,
            layer_id: cur.read_u32()?,
            flag: cur.read_u32()?,
        });
    }
    Some(out)
}

fn parse_model_table(path: &Path) -> Option<Vec<ModelRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(ModelRecord {
            id: cur.read_u32()?,
            name: cur.read_str()?,
            label: cur.read_str()?,
            file_name: cur.read_str()?,
            base_width: cur.read_u32()?,
        });
    }
    Some(out)
}

fn parse_layer_table(path: &Path) -> Option<Vec<LayerRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(LayerRecord {
            id: cur.read_u32()?,
            name: cur.read_str()?,
            label: cur.read_str()?,
            priority: cur.read_u32()?,
        });
    }
    Some(out)
}

fn parse_notes_effect_table(path: &Path) -> Option<Vec<NotesEffectRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let name = cur.read_str()?;
        let label = cur.read_str()?;
        let mut effect_ids = [0u32; 14];
        for slot in &mut effect_ids {
            *slot = cur.read_u32()?;
        }
        out.push(NotesEffectRecord { id, name, label, effect_ids });
    }
    Some(out)
}

fn parse_field_line_file_table(path: &Path) -> Option<Vec<FieldLineFileRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let name = cur.read_str()?;
        let label = cur.read_str()?;
        let mut model_ids = [0u32; 5];
        for slot in &mut model_ids {
            *slot = cur.read_u32()?;
        }
        out.push(FieldLineFileRecord { id, name, label, model_ids });
    }
    Some(out)
}

fn parse_judge_pos_table(path: &Path) -> Option<Vec<JudgePosRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let code = cur.read_str()?;
        let label = cur.read_str()?;
        let z_offset_cab = cur.read_f64()?;
        for _ in 0..5 {
            let _ = cur.read_u32()?;
        }
        out.push(JudgePosRecord { id, code, label, z_offset_cab });
    }
    Some(out)
}

fn parse_field_wall_pos_table(path: &Path) -> Option<Vec<FieldWallPosRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let code = cur.read_str()?;
        let label = cur.read_str()?;
        let z_cab = cur.read_f64()?;
        for _ in 0..5 {
            let _ = cur.read_u32()?;
        }
        out.push(FieldWallPosRecord { id, code, label, z_cab });
    }
    Some(out)
}

fn parse_score_rank_table(path: &Path) -> Option<Vec<ScoreRankRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(ScoreRankRecord {
            id: cur.read_u32()?,
            code: cur.read_str()?,
            label: cur.read_str()?,
            min_score: cur.read_u32()?,
        });
    }
    Some(out)
}

fn parse_score_gauge_table(path: &Path) -> Option<Vec<ScoreGaugeBlockRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(ScoreGaugeBlockRecord {
            id: cur.read_u32()?,
            code: cur.read_str()?,
            label: cur.read_str()?,
            points: cur.read_u32()?,
        });
    }
    Some(out)
}

fn parse_rating_calc_tbl(path: &Path) -> Option<Vec<RatingScorePoint>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let _code = cur.read_str()?;
        let score_str = cur.read_str()?;
        let ratio = cur.read_f64()?;
        let score = score_str.trim().parse::<u32>().unwrap_or(0);
        out.push(RatingScorePoint { id, score, ratio });
    }
    Some(out)
}

fn parse_rating_calc_value(path: &Path) -> Option<Vec<RatingLevelRow>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let _code = cur.read_str()?;
        let _label = cur.read_str()?;
        let base_level = cur.read_f64()?;
        let mut values = [0.0_f64; 11];
        for slot in &mut values {
            *slot = cur.read_f64()?;
        }
        out.push(RatingLevelRow { id, base_level, values });
    }
    Some(out)
}

fn parse_rating_color_table(path: &Path) -> Option<Vec<RatingColorRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let name = cur.read_str()?;
        let _label = cur.read_str()?;
        let min_rating_x100 = cur.read_u32()?;
        out.push(RatingColorRecord { id, name, min_rating_x100 });
    }
    Some(out)
}

fn parse_rating_effect_color_table(path: &Path) -> Option<Vec<RatingEffectColorRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let name = cur.read_str()?;
        let _label = cur.read_str()?;
        let min_rating_x100 = cur.read_u32()?;
        let aux_rating_x100 = cur.read_u32()?;
        let param2 = cur.read_u32()?;
        let param3 = cur.read_u32()?;
        let effect_tier = cur.read_u32()?;
        out.push(RatingEffectColorRecord {
            id,
            name,
            min_rating_x100,
            aux_rating_x100,
            param2,
            param3,
            effect_tier,
        });
    }
    Some(out)
}

fn parse_skill_category_table(path: &Path) -> Option<Vec<SkillCategoryRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut cur = BinCursor::new(&raw);
    let count = cur.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = cur.read_u32()?;
        let name = cur.read_str()?;
        let _code = cur.read_str()?;
        let display_tag = cur.read_str()?;
        let sort_order = cur.read_u32()?;
        out.push(SkillCategoryRecord { id, name, display_tag, sort_order });
    }
    Some(out)
}

// -----------------------------------------------------------------------------
// XML Scanners (`A000/gameTable` & `A000/gauge`)
// -----------------------------------------------------------------------------

fn xml_tag<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = start + xml[start..].find(&close)?;
    Some(xml[start..end].trim())
}

fn xml_nested<'a>(xml: &'a str, outer: &str, inner: &str) -> Option<&'a str> {
    xml_tag(xml_tag(xml, outer)?, inner)
}

fn scan_game_tables(pack: &Path, out: &mut BTreeMap<u32, GameTable>) {
    let dir = pack.join("gameTable");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(item_dir.join("GameTable.xml")) else {
            continue;
        };
        let id = xml_nested(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| {
                item_dir
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|s| s.trim_start_matches("gameTable").parse::<u32>().ok())
                    .unwrap_or(0)
            });
        let name = xml_nested(&xml, "name", "str").unwrap_or("").to_owned();
        let mut records = Vec::new();
        if let Some(rec_block) = xml_tag(&xml, "records") {
            let mut rest = rec_block;
            while let Some(open) = rest.find("<GameTableRecordData>") {
                let after = &rest[open + "<GameTableRecordData>".len()..];
                let Some(close) = after.find("</GameTableRecordData>") else { break };
                let block = &after[..close];
                rest = &after[close + "</GameTableRecordData>".len()..];
                let rec_type = xml_tag(block, "type").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                let vs = xml_tag(block, "valueSet").unwrap_or(block);
                let str0 = xml_tag(vs, "str0").unwrap_or("").to_owned();
                let v0 = xml_tag(vs, "value0").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                let v1 = xml_tag(vs, "value1").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                let v2 = xml_tag(vs, "value2").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                let v3 = xml_tag(vs, "value3").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                records.push(GameTableRecord { rec_type, str0, values: [v0, v1, v2, v3] });
            }
        }
        out.insert(id, GameTable { id, name, records });
    }
}

fn scan_gauge_sets(pack: &Path, out: &mut BTreeMap<u32, GaugeSet>) {
    let dir = pack.join("gauge");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(item_dir.join("Gauge.xml")) else {
            continue;
        };
        let data_name = xml_tag(&xml, "dataName").unwrap_or("").to_owned();
        let id = xml_nested(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let name = xml_nested(&xml, "name", "str").unwrap_or(&data_name).to_owned();
        let mut per_difficulty = [GaugeDifficultySpec::default(); 6];
        if let Some(fumens_block) = xml_tag(&xml, "fumens") {
            let mut rest = fumens_block;
            while let Some(open) = rest.find("<GaugeFumenData>") {
                let after = &rest[open + "<GaugeFumenData>".len()..];
                let Some(close) = after.find("</GaugeFumenData>") else { break };
                let block = &after[..close];
                rest = &after[close + "</GaugeFumenData>".len()..];
                let diff_id = xml_nested(block, "type", "id")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(3);
                if diff_id < 6 {
                    let norm_gauge = xml_tag(block, "normGauge").and_then(|s| s.parse::<u32>().ok()).unwrap_or(300);
                    let max_gauge = xml_tag(block, "maxGauge").and_then(|s| s.parse::<u32>().ok()).unwrap_or(1000);
                    let recovery_gauge =
                        xml_tag(block, "recoveryGauge").and_then(|s| s.parse::<u32>().ok()).unwrap_or(400);
                    per_difficulty[diff_id] = GaugeDifficultySpec {
                        clear_blocks: (norm_gauge / 100).clamp(1, 12) as u8,
                        max_blocks: (max_gauge / 100).clamp(1, 12) as u8,
                        norm_gauge,
                        max_gauge,
                        recovery_gauge,
                    };
                }
            }
        }
        out.insert(id, GaugeSet { id, data_name, name, per_difficulty });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunithm_fs::resolve_chunithm_roots;

    #[test]
    fn loads_real_chunithm_db_game_tables_and_gauge_sets() {
        let root = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        let Some(roots) = resolve_chunithm_roots(root) else {
            return;
        };
        let db = ChunithmDatabase::load(&roots);
        assert_eq!(db.acroarts.len(), 64);
        assert_eq!(db.acroarts_file("CountScoreS"), Some("chu_count_score_s.afb"));
        assert_eq!(db.acroarts_file("CountComboS"), Some("chu_count_combo_s.afb"));
        assert_eq!(db.acroarts_file("CountBorderS"), Some("chu_count_border_s.afb"));
        assert_eq!(db.acroarts_file("FLT_ST_Use"), Some("st_effect_use_list.afb"));
        assert_eq!(db.acroarts_file("ColorFilter"), Some("ColorFilter120FPS.afb"));
        assert_eq!(db.layers.len(), 31);
        assert_eq!(db.notes_effects.len(), 19);
        assert_eq!(db.field_line_files.len(), 10);
        assert_eq!(db.judge_positions.len(), 4);
        assert_eq!(db.field_wall_positions.len(), 17);
        assert_eq!(db.score_ranks.len(), 14);
        assert_eq!(db.gauge_blocks.len(), 20);
        assert_eq!(db.rating_score_points.len(), 11);
        assert_eq!(db.rating_level_rows.len(), 27);
        assert_eq!(db.rating_colors.len(), 11);
        assert_eq!(db.skill_categories.len(), 17);
        assert!(db.game_tables.len() >= 25, "expected >= 25 gameTable XMLs, got {}", db.game_tables.len());
        assert!(db.gauge_sets.len() >= 3, "expected >= 3 Gauge.xml sets, got {}", db.gauge_sets.len());

        // Exact PlayOptionJudgePosTableRecord values (0, -40, -80, -100 * 16).
        assert!((db.judge_pos_world_z(0) - 0.0).abs() < 1e-4);
        assert!((db.judge_pos_world_z(1) - (-640.0)).abs() < 1e-4);
        assert!((db.judge_pos_world_z(2) - (-1280.0)).abs() < 1e-4);
        assert!((db.judge_pos_world_z(3) - (-1600.0)).abs() < 1e-4);

        // Exact Rating calculation: CC 15.0 at SSS+ (1,009,000) -> 17.15; at SSS (1,007,500) -> 17.00; at S (975,000) -> 15.00.
        assert!((db.compute_single_play_rating(15.0, 1_009_000) - 17.15).abs() < 0.01);
        assert!((db.compute_single_play_rating(15.0, 1_007_500) - 17.00).abs() < 0.01);
        assert!((db.compute_single_play_rating(15.0, 975_000) - 15.00).abs() < 0.01);

        // Exact Gauge.xml specs: gauge000032 Master = 3 clear / 10 max; gauge000034 Master = 4 clear / 12 max.
        let g32 = db.gauge_spec(32, 3);
        assert_eq!((g32.clear_blocks, g32.max_blocks), (3, 10));
        let g34 = db.gauge_spec(34, 3);
        assert_eq!((g34.clear_blocks, g34.max_blocks), (4, 12));

        // Exact ModelTableRecord.bin base widths (`chusanApp.exe:0xb55490` / `0xb55500`):
        // standard notes use bucketed widths {1,2,3,4,6,8,16}; `ntt_slideend` uses {1..6,8,10,12,14,16}.
        assert_eq!(db.models.len(), 458);
        let expected_std = [0u32, 1, 2, 3, 4, 6, 6, 8, 8, 16, 16, 16, 16, 16, 16, 16, 16];
        let expected_slideend = [0u32, 1, 2, 3, 4, 5, 6, 8, 8, 10, 10, 12, 12, 14, 14, 16, 16];
        for w in 1..=16usize {
            assert_eq!(db.model_base_width(&format!("ntt_tap_{w:02}"), w), expected_std[w]);
            assert_eq!(db.model_base_width(&format!("ntt_extap_{w:02}"), w), expected_std[w]);
            assert_eq!(db.model_base_width(&format!("ntt_airup_{w:02}"), w), expected_std[w]);
            assert_eq!(db.model_base_width(&format!("ntt_ahact_{w:02}"), w), expected_std[w]);
            assert_eq!(db.model_base_width(&format!("ntt_airlad_{w:02}"), w), expected_std[w]);
            assert_eq!(db.model_base_width(&format!("ntt_slideend_{w:02}"), w), expected_slideend[w]);
        }
        assert_eq!(db.model_base_width("ntt_airladgrd_04", 4), 4);
        assert_eq!(db.model_base_width("ntt_airarch_bar", 4), 4);
    }
}
