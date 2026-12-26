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

use crate::installation::ChunithmRoots;
use crate::judge_timing::{JudgeTiming, scan_judge_timing_variants};

// -----------------------------------------------------------------------------
// Low-level little-endian cursor for SEGA `App/data/db/*TableRecord.bin`
// -----------------------------------------------------------------------------

struct BinCursor<'a> {
    buffer: &'a [u8],
    position: usize,
}

impl<'a> BinCursor<'a> {
    const fn new(buffer: &'a [u8]) -> Self {
        Self { buffer, position: 0 }
    }

    fn read_u32(&mut self) -> Option<u32> {
        let end = self.position.checked_add(4)?;
        let slice = self.buffer.get(self.position..end)?;
        self.position = end;
        Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    fn read_f64(&mut self) -> Option<f64> {
        let end = self.position.checked_add(8)?;
        let slice = self.buffer.get(self.position..end)?;
        self.position = end;
        Some(f64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]))
    }

    fn read_string(&mut self) -> Option<String> {
        let length = self.read_u32()? as usize;
        let end = self.position.checked_add(length)?;
        let slice = self.buffer.get(self.position..end)?;
        self.position = end;
        Some(String::from_utf8_lossy(slice).into_owned())
    }
}

/// Cabinet units a note travels per frame at field speed `1.0` (`field + 0x35c`, set at `0xb550be`).
const CHUNITHM_UNITS_PER_FRAME: f64 = 1.5;
/// The game's fixed logic rate (`0x1954594 = 16.666666` ms a frame).
const CHUNITHM_FRAMES_PER_SECOND: f64 = 60.0;
/// Cabinet units in one `Pg` of Lumina's CHUNITHM field (`CHUNITHM_FIELD_Z_SPAN / 16`).
const CHUNITHM_FIELD_SPAN_CABINET: f64 = 400.0;
/// Cabinet `Z` of the judgment line (`chusanApp.exe:0x00b528f0`).
const CHUNITHM_JUDGE_Z_CABINET: f64 = -65.0;
/// Effect slots of one `NotesEffectTableRecord.bin` row.
const EFFECT_SLOT_COUNT: usize = 14;
/// Slot of the judgment text effect.
const TEXT_EFFECT_SLOT: usize = 12;
/// Slot of the keep effect.
const KEEP_EFFECT_SLOT: usize = 13;
/// Judgment text effect of the AIR-ACTION rows.
const AIR_ACTION_TEXT_EFFECT_ID: u32 = 26;
/// Models of one field line row: `[barline, div02, div04, div08, div16]`.
const BAR_LINE_MODEL_COUNT: usize = 5;

/// Difficulties a gauge set has parameters for, Basic to World's End.
const DIFFICULTY_COUNT: usize = 6;
/// Index of the Master difficulty, used when a gauge entry has no readable type.
const MASTER_DIFFICULTY: usize = 3;
/// Index of the World's End difficulty, the last one.
const WORLDS_END_DIFFICULTY: usize = 5;
/// Gauge set used for gauge ID `0` (`gauge000032`).
const DEFAULT_GAUGE_ID: u32 = 32;
/// `clear_blocks` when a gauge set has no entry for a difficulty.
const DEFAULT_CLEAR_BLOCKS: u8 = 3;
/// `max_blocks` when a gauge set has no entry for a difficulty.
const DEFAULT_MAX_BLOCKS: u8 = 10;
/// `normGauge` when `Gauge.xml` has none.
const DEFAULT_NORMALIZED_GAUGE: u32 = 300;
/// `maxGauge` when `Gauge.xml` has none.
const DEFAULT_MAX_GAUGE: u32 = 1000;
/// `recoveryGauge` when `Gauge.xml` has none.
const DEFAULT_RECOVERY_GAUGE: u32 = 400;
/// `normGauge` and `maxGauge` units in one gauge block.
const GAUGE_UNITS_PER_BLOCK: u32 = 100;
/// Most blocks a gauge can have.
const GAUGE_BLOCK_LIMIT: u32 = 12;

/// Lumina world units in one cabinet unit.
const WORLD_UNITS_PER_CABINET_UNIT: f64 = 16.0;
/// Index of the last judgment line position.
const LAST_JUDGE_POSITION: usize = 3;
/// Index of the last field wall position.
const LAST_FIELD_WALL_STEP: u8 = 16;
/// Slowest field speed the speed table can give.
const MINIMUM_FIELD_SPEED: f32 = 0.1_f32;

/// Values in one `GameTable.xml` row.
const GAME_TABLE_VALUE_COUNT: usize = 4;
/// Game table of the rating effects (`gameTable000028`).
const RATING_EFFECT_GAME_TABLE: u32 = 28;
/// Game table of the OVER POWER bonuses (`gameTable000031`).
const OVERPOWER_BONUS_GAME_TABLE: u32 = 31;

/// Rows of the OVER POWER bonus table.
mod overpower_bonus_record {
    pub(super) const ALL_JUSTICE: usize = 1;
    pub(super) const ALL_JUSTICE_CRITICAL: usize = 2;
    pub(super) const FULL_COMBO: usize = 3;
    /// Rows the table needs before it is used.
    pub(super) const COUNT: usize = 4;
}

/// Part of the ALL JUSTICE CRITICAL row that is added to the ALL JUSTICE bonus (one in four).
const ALL_JUSTICE_CRITICAL_BONUS_DIVISOR: i64 = 4;

/// OVER POWER of one chart: `rating * PER_RATING_POINT + bonus`, at most
/// `(chart constant + CHART_CONSTANT_OFFSET) * PER_RATING_POINT`.
pub(crate) mod overpower {
    pub(crate) const CHART_CONSTANT_OFFSET: f64 = 3.0;
    pub(crate) const PER_RATING_POINT: f64 = 5.0;
    /// Lowest score that gets a bonus (rank S).
    pub(crate) const BONUS_MINIMUM_SCORE: u32 = 975_000;
    pub(crate) const FULL_COMBO_BONUS: f64 = 0.5;
    pub(crate) const ALL_JUSTICE_BONUS: f64 = 1.0;
    pub(crate) const ALL_JUSTICE_CRITICAL_BONUS: f64 = 1.25;
}

/// Ratings, OVER POWER and speed labels are kept to two decimals: hundredths in `1.0`.
pub(crate) const HUNDREDTHS_PER_UNIT: f64 = 100.0;
/// [`HUNDREDTHS_PER_UNIT`] in single precision, for player ratings.
const HUNDREDTHS_PER_UNIT_SINGLE: f32 = 100.0;
/// Lowest chart constant used in a rating.
pub(crate) const MINIMUM_CHART_CONSTANT: f64 = 1.0;
/// Highest chart constant used in a rating.
const MAXIMUM_CHART_CONSTANT: f64 = 20.0;
/// Score breakpoints of the rating curve.
const RATING_BREAKPOINT_COUNT: usize = 11;
/// Rows `RatingCalcValueTableRecord.bin` needs before it is used.
const MINIMUM_RATING_LEVEL_ROWS: usize = 20;

/// Scores where the rating curve bends, named after the rank that starts there.
pub(crate) mod rating_score {
    pub(crate) const C: u32 = 500_000;
    pub(crate) const BBB: u32 = 800_000;
    pub(crate) const A: u32 = 900_000;
    pub(crate) const S: u32 = 975_000;
    pub(crate) const S_PLUS: u32 = 990_000;
    pub(crate) const SS: u32 = 1_000_000;
    pub(crate) const SS_PLUS: u32 = 1_005_000;
    pub(crate) const SSS: u32 = 1_007_500;
    pub(crate) const SSS_PLUS: u32 = 1_009_000;
    /// Every note JUSTICE CRITICAL.
    pub(crate) const PERFECT: u32 = 1_010_000;
}

/// Rating above (or below) the chart constant at the breakpoints of [`rating_score`].
pub(crate) mod rating_offset {
    /// Rank A gives this much less than the chart constant, which rank S gives.
    pub(crate) const BELOW_S_AT_A: f64 = 5.0;
    pub(crate) const S_PLUS: f64 = 0.6;
    pub(crate) const SS: f64 = 1.0;
    pub(crate) const SS_PLUS: f64 = 1.5;
    pub(crate) const SSS: f64 = 2.0;
    pub(crate) const SSS_PLUS: f64 = 2.15;
}

/// Colour record of the green rating.
const GREEN_RATING_COLOR_ID: u32 = 1;
/// Lowest rating shown in green, in hundredths.
const GREEN_MINIMUM_RATING_HUNDREDTHS: u32 = 200;
/// Last frame of `A_rating_change_color`.
const LAST_RATING_COLOR: u32 = 10;
/// Lowest rating the rating effect table is used for, in hundredths.
const RATING_EFFECT_TABLE_MINIMUM_HUNDREDTHS: i64 = 1600;
/// Lowest rating whose effect follows the tier of the table, in hundredths.
const RATING_EFFECT_TIER_MINIMUM_HUNDREDTHS: i64 = 1700;
/// Last frame of `A_rating_eff_change`.
const LAST_RATING_EFFECT_TIER: i64 = 6;

/// Lowest player rating of each rating colour, for an install without the colour table.
mod rating_minimum {
    pub(super) const GREEN: f32 = 2.0;
    pub(super) const ORANGE: f32 = 4.0;
    pub(super) const RED: f32 = 7.0;
    pub(super) const PURPLE: f32 = 10.0;
    pub(super) const BRONZE: f32 = 12.0;
    pub(super) const SILVER: f32 = 13.25;
    pub(super) const GOLD: f32 = 14.5;
    pub(super) const PLATINUM: f32 = 15.25;
    pub(super) const RAINBOW: f32 = 16.0;
    pub(super) const KIWAMI: f32 = 17.0;
}

/// Frame of `A_rating_change_color` for each rating colour. Blue is frame `0`.
mod rating_color_frame {
    pub(super) const GREEN: f32 = 1.0;
    pub(super) const ORANGE: f32 = 2.0;
    pub(super) const RED: f32 = 3.0;
    pub(super) const PURPLE: f32 = 4.0;
    pub(super) const BRONZE: f32 = 5.0;
    pub(super) const SILVER: f32 = 6.0;
    pub(super) const GOLD: f32 = 7.0;
    pub(super) const PLATINUM: f32 = 8.0;
    pub(super) const RAINBOW: f32 = 9.0;
    pub(super) const KIWAMI: f32 = 10.0;
}

/// Frame of `A_rating_eff_change` for each rating colour that has an effect. Frame `0` has none.
mod rating_effect_frame {
    pub(super) const SILVER: f32 = 1.0;
    pub(super) const GOLD: f32 = 2.0;
    pub(super) const PLATINUM: f32 = 3.0;
    pub(super) const RAINBOW: f32 = 4.0;
    pub(super) const KIWAMI: f32 = 5.0;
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
    pub effect_ids: [u32; EFFECT_SLOT_COUNT],
}

impl NotesEffectRecord {
    #[must_use]
    pub const fn text_effect_id(&self) -> u32 {
        self.effect_ids[TEXT_EFFECT_SLOT]
    }

    #[must_use]
    pub const fn keep_effect_id(&self) -> u32 {
        self.effect_ids[KEEP_EFFECT_SLOT]
    }
}

/// Row from `FieldLineFileTableRecord.bin`.
#[derive(Debug, Clone)]
pub struct FieldLineFileRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    /// Model table IDs for `[barline, div02, div04, div08, div16]`.
    pub model_ids: [u32; BAR_LINE_MODEL_COUNT],
}

/// Row from `PlayOptionJudgePosTableRecord.bin` (`Bottom`/`Middle`/`Top`/`Sky`).
#[derive(Debug, Clone)]
pub struct JudgePositionRecord {
    pub id: u32,
    pub code: String,
    pub label: String,
    /// Cabinet-unit Z offset (`0.0`, `-40.0`, `-80.0`, `-100.0`).
    pub z_offset_cabinet: f64,
}

/// Row from `PlayOptionFieldWallPositionTableRecord.bin` (`0..=16`).
#[derive(Debug, Clone)]
pub struct FieldWallPositionRecord {
    pub id: u32,
    pub code: String,
    pub label: String,
    /// Cabinet-unit Z coordinate (`-460.0` .. `-55.2`).
    pub z_cabinet: f64,
}

/// Row from `PlayOptionSpeedTableRecord.bin` (`62` rows in Mate Plus: `1.00..15.00` step `0.25`,
/// then `16`, `17`, `18`, `19` and `SONIC`).
#[derive(Debug, Clone)]
pub struct PlayOptionSpeedRecord {
    pub id: u32,
    pub code: String,
    /// Label the option screen shows (`"7.25"`, `"SONIC"`).
    pub label: String,
    /// Field speed the game stores at `field + 0x358` (`chusanApp.exe:0xdf267f` -> `0xb556f0`).
    pub multiplier: f64,
    /// The label in hundredths (`725`; `2000` for `SONIC`), the same unit as `ScrollSpeed` in settings.
    pub label_x100: u32,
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
    pub values: [f64; RATING_BREAKPOINT_COUNT],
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
    pub auxiliary_rating_x100: u32,
    pub parameter2: u32,
    pub parameter3: u32,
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
    pub record_type: i32,
    pub text0: String,
    pub values: [i64; GAME_TABLE_VALUE_COUNT],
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
pub struct GaugeDifficultySpecification {
    /// Required blocks to achieve CLEAR (e.g. `normGauge / 100` -> 2, 3, or 4).
    pub clear_blocks: u8,
    /// Maximum reachable gauge blocks (`maxGauge / 100` -> 9..=12).
    pub max_blocks: u8,
    /// Raw `normGauge` (`200`, `300`, `400`).
    pub normalized_gauge: u32,
    /// Raw `maxGauge` (`900`, `1000`, `1100`, `1200`).
    pub max_gauge: u32,
    /// Raw `recoveryGauge` (`400`).
    pub recovery_gauge: u32,
}

impl Default for GaugeDifficultySpecification {
    fn default() -> Self {
        Self {
            clear_blocks: DEFAULT_CLEAR_BLOCKS,
            max_blocks: DEFAULT_MAX_BLOCKS,
            normalized_gauge: DEFAULT_NORMALIZED_GAUGE,
            max_gauge: DEFAULT_MAX_GAUGE,
            recovery_gauge: DEFAULT_RECOVERY_GAUGE,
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
    pub per_difficulty: [GaugeDifficultySpecification; DIFFICULTY_COUNT],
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
    pub judge_positions: Vec<JudgePositionRecord>,
    pub field_wall_positions: Vec<FieldWallPositionRecord>,
    pub play_option_speeds: Vec<PlayOptionSpeedRecord>,
    /// `App/bin/JudgeTiming.ini`; [`Self::judge_timing`] picks between it and the variants.
    pub default_judge_timing: JudgeTiming,
    /// The timings of `A000/iniFile` by ID, for skills that change the judgment.
    pub judge_timing_variants: BTreeMap<u32, JudgeTiming>,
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
    /// Loads all `App/data/database/*.bin` tables, `A000/gameTable/*.xml`, and `A000/gauge/*.xml`
    /// across `roots.packs` (later option packs override earlier ones).
    #[must_use]
    pub fn load(roots: &ChunithmRoots) -> Self {
        let database_directory = roots.data_directory.join("db");
        let models = parse_model_table(&database_directory.join("ModelTableRecord.bin")).unwrap_or_default();
        let mut model_base_widths = HashMap::with_capacity(models.len());
        for m in &models {
            if let Some(stem) = m.file_name.strip_suffix(".svo").or_else(|| m.file_name.strip_suffix(".SVO")) {
                model_base_widths.insert(stem.to_ascii_lowercase(), m.base_width);
            }
        }
        let mut database = Self {
            acroarts: parse_acroarts_table(&database_directory.join("AcroartsTableRecord.bin")).unwrap_or_default(),
            layers: parse_layer_table(&database_directory.join("LayerTableRecord.bin")).unwrap_or_default(),
            models,
            model_base_widths,
            notes_effects: parse_notes_effect_table(&database_directory.join("NotesEffectTableRecord.bin")).unwrap_or_default(),
            field_line_files: parse_field_line_file_table(&database_directory.join("FieldLineFileTableRecord.bin"))
                .unwrap_or_default(),
            judge_positions: parse_judge_position_table(&database_directory.join("PlayOptionJudgePosTableRecord.bin"))
                .unwrap_or_default(),
            field_wall_positions: parse_field_wall_position_table(&database_directory.join("PlayOptionFieldWallPositionTableRecord.bin"))
                .filter(|rows| !rows.is_empty())
                .unwrap_or_else(retail_field_wall_positions),
            play_option_speeds: parse_play_option_speed_table(&database_directory.join("PlayOptionSpeedTableRecord.bin"))
                .filter(|rows| !rows.is_empty())
                .unwrap_or_else(retail_play_option_speeds),
            default_judge_timing: roots
                .data_directory
                .parent()
                .and_then(|app| JudgeTiming::read(&app.join("bin/JudgeTiming.ini")))
                .unwrap_or_default(),
            judge_timing_variants: BTreeMap::new(),
            score_ranks: parse_score_rank_table(&database_directory.join("ScoreRankTableRecord.bin")).unwrap_or_default(),
            gauge_blocks: parse_score_gauge_table(&database_directory.join("ScoreGaugeNumTableRecord.bin")).unwrap_or_default(),
            rating_score_points: parse_rating_calculation_table(&database_directory.join("RatingCalcTblTableRecord.bin"))
                .unwrap_or_default(),
            rating_level_rows: parse_rating_calculation_value(&database_directory.join("RatingCalcValueTableRecord.bin"))
                .unwrap_or_default(),
            rating_colors: parse_rating_color_table(&database_directory.join("RatingColorTableRecord.bin")).unwrap_or_default(),
            rating_effect_colors: parse_rating_effect_color_table(&database_directory.join("RatingEffectColorTableRecord.bin"))
                .unwrap_or_default(),
            skill_categories: parse_skill_category_table(&database_directory.join("SkillCategoryTableRecord.bin"))
                .unwrap_or_default(),
            game_tables: BTreeMap::new(),
            gauge_sets: BTreeMap::new(),
        };

        for pack in &roots.packs {
            scan_game_tables(pack, &mut database.game_tables);
            scan_gauge_sets(pack, &mut database.gauge_sets);
            scan_judge_timing_variants(pack, &mut database.judge_timing_variants);
        }
        database
    }

    /// Returns the cabinet-unit Z offset for `judge_position_index` (`0..=3`) from
    /// `PlayOptionJudgePosTableRecord.bin`, scaled by `16.0` into Lumina playfield world Z.
    #[must_use]
    pub fn judge_position_world_z(&self, judge_position_index: usize) -> f32 {
        if let Some(record) = self.judge_positions.get(judge_position_index) {
            (record.z_offset_cabinet * WORLD_UNITS_PER_CABINET_UNIT) as f32
        } else {
            /// [`WORLD_UNITS_PER_CABINET_UNIT`] in the precision of the table.
            const FALLBACK_SCALE: f32 = 16.0;
            const FALLBACK: [f32; 4] = [0.0, -40.0 * FALLBACK_SCALE, -80.0 * FALLBACK_SCALE, -100.0 * FALLBACK_SCALE];
            FALLBACK[judge_position_index.min(LAST_JUDGE_POSITION)]
        }
    }

    /// The `PlayOptionSpeedTableRecord.bin` row for a `ScrollSpeed` setting in hundredths: the row
    /// with that label, or else the fastest row below it (a setting left over from UMIGURI's finer
    /// `15.25..15.75` steps lands on the game's `15.00`).
    #[must_use]
    pub fn play_option_speed(&self, label_x100: u16) -> Option<&PlayOptionSpeedRecord> {
        let want = u32::from(label_x100);
        self.play_option_speeds
            .iter()
            .filter(|r| r.label_x100 <= want)
            .max_by_key(|r| r.label_x100)
            .or_else(|| self.play_option_speeds.iter().min_by_key(|r| r.label_x100))
    }

    /// Field speed for a `ScrollSpeed` setting, as `chusanApp.exe:0xdf267f` computes it:
    /// `max((float)table_value, 0.1)`. [`Self::load`] always fills the table (from the file, or the
    /// built-in retail rows), so the `1.0` here, the value the field's constructor writes
    /// (`0xb550b4`), is only reached by a database that was never loaded.
    #[must_use]
    pub fn field_speed(&self, label_x100: u16) -> f64 {
        self.play_option_speed(label_x100).map_or(1.0, |r| f64::from(r.multiplier as f32).max(f64::from(MINIMUM_FIELD_SPEED)))
    }

    /// Seconds a note takes to cross one `Pg` of the CHUNITHM field (`CHUNITHM_FIELD_Z_SPAN`, `400`
    /// cabinet units). The game places a note at `Z_cab = -65 - 1.5 * frames * speed`
    /// (`0xb52aa0`, `0xb53d00`; `1.5` is `field + 0x35c`), which is `90 * speed` cabinet units a
    /// second at its `60` frames a second.
    #[must_use]
    pub fn high_speed_divisor(&self, label_x100: u16) -> f64 {
        CHUNITHM_FIELD_SPAN_CABINET / (CHUNITHM_UNITS_PER_FRAME * CHUNITHM_FRAMES_PER_SECOND * self.field_speed(label_x100))
    }

    /// Retail Mate Plus `PlayOptionSpeedTableRecord.bin` hi-speed divisor without requiring a
    /// loaded [`ChunithmDatabase`] instance (exact match to [`Self::high_speed_divisor`] on the
    /// built-in retail speed rows).
    #[must_use]
    pub fn retail_high_speed_divisor(label_x100: u16) -> f64 {
        let want = u32::from(label_x100);
        let multiplier = if want >= 2000 {
            60.0
        } else if want >= 1900 {
            20.0
        } else if want >= 1800 {
            18.0
        } else if want >= 1700 {
            16.0
        } else if want >= 1600 {
            14.0
        } else if want >= 1500 {
            12.0
        } else {
            let clamped = want.max(100);
            let snapped = ((clamped - 100) / 25) * 25 + 100;
            f64::from(snapped) * 0.8 / HUNDREDTHS_PER_UNIT
        };
        let field_speed = f64::from(multiplier as f32).max(f64::from(MINIMUM_FIELD_SPEED));
        CHUNITHM_FIELD_SPAN_CABINET / (CHUNITHM_UNITS_PER_FRAME * CHUNITHM_FRAMES_PER_SECOND * field_speed)
    }

    /// The next `ScrollSpeed` setting `delta` rows away in the game's speed list, clamped to its
    /// ends. `None` when the table is not loaded.
    #[must_use]
    pub fn step_play_option_speed(&self, label_x100: u16, delta: i32) -> Option<u16> {
        let mut labels: Vec<u32> = self.play_option_speeds.iter().map(|r| r.label_x100).collect();
        labels.sort_unstable();
        labels.dedup();
        let current = self.play_option_speed(label_x100)?.label_x100;
        let at = labels.iter().position(|&l| l == current)?;
        let next = (at as i64 + i64::from(delta)).clamp(0, labels.len() as i64 - 1) as usize;
        u16::try_from(labels[next]).ok()
    }

    /// Returns the field wall position as scroll progress `Pg` for wall step `0..=16`, from
    /// `PlayOptionFieldWallPositionTableRecord.bin`.
    ///
    /// `chusanApp.exe:0x00d810d0` builds the wall as a quad at the table's `Z_cab` for every step,
    /// step `0` (`-460`) included. Notes sit at `Z_cab = -65 - 400 * Pg` (`0x00b528f0`), so the
    /// wall is at `Pg = (-Z_cab - 65) / 400`: `0.9875` at step `0`, slightly in front of the
    /// judgment line at steps `15` and `16`.
    #[must_use]
    pub fn field_wall_progress(&self, wall_step: u8) -> f64 {
        let step = usize::from(wall_step.min(LAST_FIELD_WALL_STEP));
        let z_cabinet = self.field_wall_positions.get(step).map_or(RETAIL_FIELD_WALL_Z_CABINET[step], |record| record.z_cabinet);
        (CHUNITHM_JUDGE_Z_CABINET - z_cabinet) / CHUNITHM_FIELD_SPAN_CABINET
    }

    /// The judgment timing in force: the `iniFile` a skill switches to, or `JudgeTiming.ini`.
    #[must_use]
    pub fn judge_timing(&self, variant: Option<u32>) -> &JudgeTiming {
        variant.and_then(|id| self.judge_timing_variants.get(&id)).unwrap_or(&self.default_judge_timing)
    }

    /// Seconds to subtract from the visual clock for `[OFFSET] DRAW` of `JudgeTiming.ini`: the game
    /// adds it to every note's remaining time before placing the note (`chusanApp.exe:0xb53d00`).
    #[must_use]
    pub fn draw_offset_seconds(&self) -> f64 {
        f64::from(self.default_judge_timing.offsets.draw) / CHUNITHM_FRAMES_PER_SECOND
    }

    /// Returns whether note effect index `record_id` uses `EF_AirAction_text` (`26`) vs
    /// `EF_Tap_text` (`25`), driven dynamically by `NotesEffectTableRecord.bin`.
    #[must_use]
    pub fn notes_effect_uses_air_text(&self, record_id: u32) -> Option<bool> {
        self.notes_effects
            .iter()
            .find(|r| r.id == record_id)
            .map(|r| r.text_effect_id() == AIR_ACTION_TEXT_EFFECT_ID)
    }

    /// Returns the point capacity of gauge block `block_index` (`0`-indexed) from
    /// `ScoreGaugeNumTableRecord.bin`.
    #[must_use]
    pub fn gauge_block_points(&self, block_index: usize) -> f64 {
        const FALLBACK: [f64; 12] = [
            12_000.0, 12_000.0, 18_000.0, 18_000.0, 18_000.0, 18_000.0,
            18_000.0, 18_000.0, 24_000.0, 24_000.0, 30_000.0, 30_000.0,
        ];
        if let Some(record) = self.gauge_blocks.get(block_index) {
            return f64::from(record.points.max(1));
        }
        if let Some(last) = self.gauge_blocks.last() {
            return f64::from(last.points.max(1));
        }
        FALLBACK[block_index.min(FALLBACK.len() - 1)]
    }

    /// Resolves per-difficulty gauge parameters from `A000/gauge/gauge*/Gauge.xml`.
    /// Defaults to `gauge000032` (standard 3-block clear, 10-block master max) when `gauge_id == 0`.
    #[must_use]
    pub fn gauge_specification(&self, gauge_id: u32, difficulty: usize) -> GaugeDifficultySpecification {
        let difference = difficulty.min(WORLDS_END_DIFFICULTY);
        let target_id = if gauge_id == 0 { DEFAULT_GAUGE_ID } else { gauge_id };
        if let Some(set) = self.gauge_sets.get(&target_id).or_else(|| self.gauge_sets.values().next()) {
            return set.per_difficulty[difference];
        }
        GaugeDifficultySpecification::default()
    }

    /// Returns the SurfRide `A_rating_change_color` frame index (`0.0..=10.0`) from
    /// `RatingColorTableRecord.bin`.
    #[must_use]
    pub fn rating_color_frame(&self, rating: f32) -> f32 {
        let r_x100 = (rating.max(0.0) * HUNDREDTHS_PER_UNIT_SINGLE).floor() as u32;
        if !self.rating_colors.is_empty() {
            let mut best = 0u32;
            for record in &self.rating_colors {
                if r_x100 >= record.min_rating_x100 && (record.id <= 1 || record.min_rating_x100 > 0) {
                    // Blue (0) and Green (1) both have threshold 0; match arcade behavior
                    // where >= 2.00 shows Green and < 2.00 shows Blue.
                    if record.id == GREEN_RATING_COLOR_ID && r_x100 < GREEN_MINIMUM_RATING_HUNDREDTHS {
                        continue;
                    }
                    best = record.id;
                }
            }
            return best.min(LAST_RATING_COLOR) as f32;
        }
        if rating >= rating_minimum::KIWAMI {
            rating_color_frame::KIWAMI
        } else if rating >= rating_minimum::RAINBOW {
            rating_color_frame::RAINBOW
        } else if rating >= rating_minimum::PLATINUM {
            rating_color_frame::PLATINUM
        } else if rating >= rating_minimum::GOLD {
            rating_color_frame::GOLD
        } else if rating >= rating_minimum::SILVER {
            rating_color_frame::SILVER
        } else if rating >= rating_minimum::BRONZE {
            rating_color_frame::BRONZE
        } else if rating >= rating_minimum::PURPLE {
            rating_color_frame::PURPLE
        } else if rating >= rating_minimum::RED {
            rating_color_frame::RED
        } else if rating >= rating_minimum::ORANGE {
            rating_color_frame::ORANGE
        } else if rating >= rating_minimum::GREEN {
            rating_color_frame::GREEN
        } else {
            0.0
        }
    }

    /// Returns the SurfRide `A_rating_eff_change` tier frame (`0.0..=6.0`) using
    /// `gameTable000028` (Rating Effect Thresholds) and `RatingEffectColorTableRecord.bin`.
    #[must_use]
    pub fn rating_effect_frame(&self, rating: f32) -> f32 {
        if let Some(game_table) = self.game_tables.get(&RATING_EFFECT_GAME_TABLE)
            && !game_table.records.is_empty()
        {
            let r_x100 = (rating.max(0.0) * HUNDREDTHS_PER_UNIT_SINGLE).floor() as i64;
            // For ratings below the 16.00 rainbow-effect table, fall back to standard bronze/silver/gold/plat aura.
            if r_x100 >= RATING_EFFECT_TABLE_MINIMUM_HUNDREDTHS {
                let mut tier = 0_i64;
                for record in &game_table.records {
                    let min_r = record.values[0];
                    let effect_id = record.values[3];
                    if effect_id > 0 && r_x100 >= min_r {
                        tier = effect_id;
                    }
                }
                if r_x100 >= RATING_EFFECT_TIER_MINIMUM_HUNDREDTHS {
                    return tier.min(LAST_RATING_EFFECT_TIER) as f32;
                }
                return rating_effect_frame::RAINBOW;
            }
        }
        if rating >= rating_minimum::KIWAMI {
            rating_effect_frame::KIWAMI
        } else if rating >= rating_minimum::RAINBOW {
            rating_effect_frame::RAINBOW
        } else if rating >= rating_minimum::PLATINUM {
            rating_effect_frame::PLATINUM
        } else if rating >= rating_minimum::GOLD {
            rating_effect_frame::GOLD
        } else if rating >= rating_minimum::SILVER {
            rating_effect_frame::SILVER
        } else {
            0.0
        }
    }

    /// Computes authentic CHUNITHM single-play Rating from `chart_constant` (e.g. `15.4`) and
    /// `score` (`0..=1_010_000`) using `RatingCalcTblTableRecord.bin` and `RatingCalcValueTableRecord.bin`.
    #[must_use]
    pub fn compute_single_play_rating(&self, chart_constant: f64, score: u32) -> f64 {
        let cc = chart_constant.clamp(0.0, MAXIMUM_CHART_CONSTANT);
        if score == 0 {
            return 0.0;
        }
        // Use the exact CHUNITHM piecewise linear interpolation over `RatingCalcTblTableRecord.bin`
        // (`[0, 500k, 800k, 900k, 975k, 990k, 1000k, 1005k, 1007500, 1009k, 1010k]`) and the
        // level-row offsets from `RatingCalcValueTableRecord.bin`.
        let scores: Vec<u32> = if self.rating_score_points.len() == RATING_BREAKPOINT_COUNT {
            self.rating_score_points.iter().map(|p| p.score).collect()
        } else {
            vec![
                0,
                rating_score::C,
                rating_score::BBB,
                rating_score::A,
                rating_score::S,
                rating_score::S_PLUS,
                rating_score::SS,
                rating_score::SS_PLUS,
                rating_score::SSS,
                rating_score::SSS_PLUS,
                rating_score::PERFECT
            ]
        };

        // Evaluate rating at a given breakpoint index `k` for continuous `cc`:
        // `RatingCalcValueTableRecord` stores integer base levels `0..=26`; interpolate linearly between
        // `floor(cc)` and `ceil(cc)` when available, else use standard CHUNITHM VERSE offsets.
        let value_at = |k: usize| -> f64 {
            if self.rating_level_rows.len() >= MINIMUM_RATING_LEVEL_ROWS {
                let low = (cc.floor() as usize).min(self.rating_level_rows.len() - 1);
                let high = (low + 1).min(self.rating_level_rows.len() - 1);
                let fraction = cc - cc.floor();
                let v0 = self.rating_level_rows[low].values[k];
                let v1 = self.rating_level_rows[high].values[k];
                v0 + (v1 - v0) * fraction
            } else {
                match k {
                    0..=1 => 0.0,
                    2 => (cc - rating_offset::BELOW_S_AT_A).max(0.0) * 0.5,
                    3 => (cc - rating_offset::BELOW_S_AT_A).max(0.0),
                    4 => cc,
                    5 => cc + rating_offset::S_PLUS,
                    6 => cc + rating_offset::SS,
                    7 => cc + rating_offset::SS_PLUS,
                    8 => cc + rating_offset::SSS,
                    _ => cc + rating_offset::SSS_PLUS,
                }
            }
        };

        if score >= *scores.last().unwrap_or(&rating_score::PERFECT) {
            return (value_at(scores.len() - 1) * HUNDREDTHS_PER_UNIT).floor() / HUNDREDTHS_PER_UNIT;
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
                let raw = value_at(i) + (value_at(i + 1) - value_at(i)) * t;
                return (raw.max(0.0) * HUNDREDTHS_PER_UNIT).floor() / HUNDREDTHS_PER_UNIT;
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
        let cc = chart_constant.max(MINIMUM_CHART_CONSTANT);
        let max_overpower = (cc + overpower::CHART_CONSTANT_OFFSET) * overpower::PER_RATING_POINT;
        let single_rating = self.compute_single_play_rating(cc, score);
        // Bonus from `gameTable000031` (values in hundredths: FC=+50 (+0.50), AJ=+100 (+1.00), AJC=+125 (+1.25)).
        let (fc_bonus, aj_bonus, ajc_bonus) = if let Some(game_table) = self.game_tables.get(&OVERPOWER_BONUS_GAME_TABLE)
            && game_table.records.len() >= overpower_bonus_record::COUNT
        {
            let b_fc = game_table.records[overpower_bonus_record::FULL_COMBO].values[0] as f64 / HUNDREDTHS_PER_UNIT;
            let b_aj = game_table.records[overpower_bonus_record::ALL_JUSTICE].values[0] as f64 / HUNDREDTHS_PER_UNIT;
            let b_ajc = (game_table.records[overpower_bonus_record::ALL_JUSTICE].values[0] + game_table.records[overpower_bonus_record::ALL_JUSTICE_CRITICAL].values[0] / ALL_JUSTICE_CRITICAL_BONUS_DIVISOR) as f64 / HUNDREDTHS_PER_UNIT;
            (b_fc, b_aj, b_ajc)
        } else {
            (overpower::FULL_COMBO_BONUS, overpower::ALL_JUSTICE_BONUS, overpower::ALL_JUSTICE_CRITICAL_BONUS)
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
        let overpower = if score >= overpower::BONUS_MINIMUM_SCORE {
            (single_rating * overpower::PER_RATING_POINT + bonus).min(max_overpower)
        } else {
            (single_rating * overpower::PER_RATING_POINT).max(0.0)
        };
        let percent = if max_overpower > 0.0 {
            (overpower / max_overpower * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        ((overpower * HUNDREDTHS_PER_UNIT).floor() / HUNDREDTHS_PER_UNIT, (percent * HUNDREDTHS_PER_UNIT).floor() / HUNDREDTHS_PER_UNIT)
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
pub fn default_model_base_width(stem: &str, requested_width: usize) -> u32 {
    /// Lanes of the widest note.
    const WIDEST_NOTE_LANES: usize = 16;
    /// Width of the two models that exist in one size only.
    const FIXED_MODEL_BASE_WIDTH: u32 = 4;
    const NOTE_MODEL_WIDTHS: [u32; 17] = [0, 1, 2, 3, 4, 6, 6, 8, 8, 16, 16, 16, 16, 16, 16, 16, 16];
    const SLIDE_END_MODEL_WIDTHS: [u32; 17] = [0, 1, 2, 3, 4, 5, 6, 8, 8, 10, 10, 12, 12, 14, 14, 16, 16];
    if stem.eq_ignore_ascii_case("ntt_airladgrd_04") || stem.eq_ignore_ascii_case("ntt_airarch_bar") {
        return FIXED_MODEL_BASE_WIDTH;
    }
    let w = requested_width.clamp(1, WIDEST_NOTE_LANES);
    if stem.starts_with("ntt_slideend_") {
        SLIDE_END_MODEL_WIDTHS[w]
    } else if stem.starts_with("ntt_") {
        NOTE_MODEL_WIDTHS[w]
    } else {
        0
    }
}

// -----------------------------------------------------------------------------
// Binary Parsers
// -----------------------------------------------------------------------------

fn parse_acroarts_table(path: &Path) -> Option<Vec<AcroartsRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(AcroartsRecord {
            id: current.read_u32()?,
            name: current.read_string()?,
            label: current.read_string()?,
            file_name: current.read_string()?,
            layer_id: current.read_u32()?,
            flag: current.read_u32()?,
        });
    }
    Some(out)
}

fn parse_model_table(path: &Path) -> Option<Vec<ModelRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(ModelRecord {
            id: current.read_u32()?,
            name: current.read_string()?,
            label: current.read_string()?,
            file_name: current.read_string()?,
            base_width: current.read_u32()?,
        });
    }
    Some(out)
}

fn parse_layer_table(path: &Path) -> Option<Vec<LayerRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(LayerRecord {
            id: current.read_u32()?,
            name: current.read_string()?,
            label: current.read_string()?,
            priority: current.read_u32()?,
        });
    }
    Some(out)
}

fn parse_notes_effect_table(path: &Path) -> Option<Vec<NotesEffectRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let name = current.read_string()?;
        let label = current.read_string()?;
        let mut effect_ids = [0u32; EFFECT_SLOT_COUNT];
        for slot in &mut effect_ids {
            *slot = current.read_u32()?;
        }
        out.push(NotesEffectRecord { id, name, label, effect_ids });
    }
    Some(out)
}

fn parse_field_line_file_table(path: &Path) -> Option<Vec<FieldLineFileRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let name = current.read_string()?;
        let label = current.read_string()?;
        let mut model_ids = [0u32; BAR_LINE_MODEL_COUNT];
        for slot in &mut model_ids {
            *slot = current.read_u32()?;
        }
        out.push(FieldLineFileRecord { id, name, label, model_ids });
    }
    Some(out)
}

fn parse_judge_position_table(path: &Path) -> Option<Vec<JudgePositionRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let code = current.read_string()?;
        let label = current.read_string()?;
        let z_offset_cabinet = current.read_f64()?;
        for _ in 0..5 {
            let _ = current.read_u32()?;
        }
        out.push(JudgePositionRecord { id, code, label, z_offset_cabinet });
    }
    Some(out)
}

fn parse_field_wall_position_table(path: &Path) -> Option<Vec<FieldWallPositionRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let code = current.read_string()?;
        let label = current.read_string()?;
        let z_cabinet = current.read_f64()?;
        for _ in 0..5 {
            let _ = current.read_u32()?;
        }
        out.push(FieldWallPositionRecord { id, code, label, z_cabinet });
    }
    Some(out)
}

/// `Z_cab` of the `17` rows of the retail (Mate Plus) `PlayOptionFieldWallPositionTableRecord.bin`.
const RETAIL_FIELD_WALL_Z_CABINET: [f64; 17] = [
    -460.0, -437.0, -414.0, -391.0, -368.0, -345.0, -322.0, -299.0, -276.0, -253.0, -230.0, -207.0, -179.4, -151.8,
    -110.4, -64.4, -55.2,
];

/// The retail field wall rows, for an install whose copy is missing or unreadable.
fn retail_field_wall_positions() -> Vec<FieldWallPositionRecord> {
    RETAIL_FIELD_WALL_Z_CABINET
        .iter()
        .zip(0u32..)
        .map(|(&z_cabinet, id)| FieldWallPositionRecord { id, code: format!("ID_{id:02}"), label: format!("{z_cabinet}"), z_cabinet })
        .collect()
}

/// The `62` rows of the retail (Mate Plus) `PlayOptionSpeedTableRecord.bin`, for an install whose
/// copy is missing or unreadable, so the scroll rate is still the game's.
fn retail_play_option_speeds() -> Vec<PlayOptionSpeedRecord> {
    /// Speed label `1.00`, in hundredths, where the quarter steps start.
    const LABEL_HUNDREDTHS: u32 = 100;
    /// Distance between two labels, in hundredths.
    const QUARTER_STEP_HUNDREDTHS: u32 = 25;
    /// Index of the last quarter step (label `15.00`).
    const LAST_QUARTER_STEP: u32 = 56u32;
    /// Field speed for each `1.0` of the label.
    const SPEED_PER_LABEL: f64 = 0.8;
    let quarter_steps = (0..=LAST_QUARTER_STEP).map(|i| {
        let label_x100 = LABEL_HUNDREDTHS + i * QUARTER_STEP_HUNDREDTHS;
        #[expect(clippy::manual_is_multiple_of, reason = "the remainder pairs with the quotient below")]
        let label = if label_x100 % LABEL_HUNDREDTHS == 0 {
            format!("{}", label_x100 / LABEL_HUNDREDTHS)
        } else {
            format!("{}", f64::from(label_x100) / HUNDREDTHS_PER_UNIT)
        };
        (label, f64::from(label_x100) * SPEED_PER_LABEL / HUNDREDTHS_PER_UNIT, label_x100)
    });
    let top = [("16", 14.0, 1600), ("17", 16.0, 1700), ("18", 18.0, 1800), ("19", 20.0, 1900), ("SONIC", 60.0, 2000)]
        .into_iter()
        .map(|(label, multiplier, label_x100)| (label.to_owned(), multiplier, label_x100));
    quarter_steps
        .chain(top)
        .enumerate()
        .map(|(id, (label, multiplier, label_x100))| PlayOptionSpeedRecord {
            id: id as u32,
            code: format!("ID_{id:02}"),
            label,
            multiplier,
            label_x100,
        })
        .collect()
}

fn parse_play_option_speed_table(path: &Path) -> Option<Vec<PlayOptionSpeedRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let code = current.read_string()?;
        let label = current.read_string()?;
        let multiplier = current.read_f64()?;
        for _ in 0..5 {
            let _ = current.read_u32()?;
        }
        let label_x100 = current.read_u32()?;
        let _ = current.read_u32()?;
        out.push(PlayOptionSpeedRecord { id, code, label, multiplier, label_x100 });
    }
    Some(out)
}

fn parse_score_rank_table(path: &Path) -> Option<Vec<ScoreRankRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(ScoreRankRecord {
            id: current.read_u32()?,
            code: current.read_string()?,
            label: current.read_string()?,
            min_score: current.read_u32()?,
        });
    }
    Some(out)
}

fn parse_score_gauge_table(path: &Path) -> Option<Vec<ScoreGaugeBlockRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(ScoreGaugeBlockRecord {
            id: current.read_u32()?,
            code: current.read_string()?,
            label: current.read_string()?,
            points: current.read_u32()?,
        });
    }
    Some(out)
}

fn parse_rating_calculation_table(path: &Path) -> Option<Vec<RatingScorePoint>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let _code = current.read_string()?;
        let score_text = current.read_string()?;
        let ratio = current.read_f64()?;
        let score = score_text.trim().parse::<u32>().unwrap_or(0);
        out.push(RatingScorePoint { id, score, ratio });
    }
    Some(out)
}

fn parse_rating_calculation_value(path: &Path) -> Option<Vec<RatingLevelRow>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let _code = current.read_string()?;
        let _label = current.read_string()?;
        let base_level = current.read_f64()?;
        let mut values = [0.0_f64; RATING_BREAKPOINT_COUNT];
        for slot in &mut values {
            *slot = current.read_f64()?;
        }
        out.push(RatingLevelRow { id, base_level, values });
    }
    Some(out)
}

fn parse_rating_color_table(path: &Path) -> Option<Vec<RatingColorRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let name = current.read_string()?;
        let _label = current.read_string()?;
        let min_rating_x100 = current.read_u32()?;
        out.push(RatingColorRecord { id, name, min_rating_x100 });
    }
    Some(out)
}

fn parse_rating_effect_color_table(path: &Path) -> Option<Vec<RatingEffectColorRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let name = current.read_string()?;
        let _label = current.read_string()?;
        let min_rating_x100 = current.read_u32()?;
        let auxiliary_rating_x100 = current.read_u32()?;
        let parameter2 = current.read_u32()?;
        let parameter3 = current.read_u32()?;
        let effect_tier = current.read_u32()?;
        out.push(RatingEffectColorRecord {
            id,
            name,
            min_rating_x100,
            auxiliary_rating_x100,
            parameter2,
            parameter3,
            effect_tier,
        });
    }
    Some(out)
}

fn parse_skill_category_table(path: &Path) -> Option<Vec<SkillCategoryRecord>> {
    let raw = std::fs::read(path).ok()?;
    let mut current = BinCursor::new(&raw);
    let count = current.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = current.read_u32()?;
        let name = current.read_string()?;
        let _code = current.read_string()?;
        let display_tag = current.read_string()?;
        let sort_order = current.read_u32()?;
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
    let directory = pack.join("gameTable");
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(item_directory.join("GameTable.xml")) else {
            continue;
        };
        let id = xml_nested(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| {
                item_directory
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|s| s.trim_start_matches("gameTable").parse::<u32>().ok())
                    .unwrap_or(0)
            });
        let name = xml_nested(&xml, "name", "str").unwrap_or("").to_owned();
        let mut records = Vec::new();
        if let Some(record_block) = xml_tag(&xml, "records") {
            let mut rest = record_block;
            while let Some(open) = rest.find("<GameTableRecordData>") {
                let after = &rest[open + "<GameTableRecordData>".len()..];
                let Some(close) = after.find("</GameTableRecordData>") else { break };
                let block = &after[..close];
                rest = &after[close + "</GameTableRecordData>".len()..];
                let record_type = xml_tag(block, "type").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                let vs = xml_tag(block, "valueSet").unwrap_or(block);
                let text0 = xml_tag(vs, "str0").unwrap_or("").to_owned();
                let v0 = xml_tag(vs, "value0").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                let v1 = xml_tag(vs, "value1").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                let v2 = xml_tag(vs, "value2").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                let v3 = xml_tag(vs, "value3").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                records.push(GameTableRecord { record_type, text0, values: [v0, v1, v2, v3] });
            }
        }
        out.insert(id, GameTable { id, name, records });
    }
}

fn scan_gauge_sets(pack: &Path, out: &mut BTreeMap<u32, GaugeSet>) {
    let directory = pack.join("gauge");
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(item_directory.join("Gauge.xml")) else {
            continue;
        };
        let data_name = xml_tag(&xml, "dataName").unwrap_or("").to_owned();
        let id = xml_nested(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let name = xml_nested(&xml, "name", "str").unwrap_or(&data_name).to_owned();
        let mut per_difficulty = [GaugeDifficultySpecification::default(); DIFFICULTY_COUNT];
        if let Some(fumens_block) = xml_tag(&xml, "fumens") {
            let mut rest = fumens_block;
            while let Some(open) = rest.find("<GaugeFumenData>") {
                let after = &rest[open + "<GaugeFumenData>".len()..];
                let Some(close) = after.find("</GaugeFumenData>") else { break };
                let block = &after[..close];
                rest = &after[close + "</GaugeFumenData>".len()..];
                let difficulty_id = xml_nested(block, "type", "id")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(MASTER_DIFFICULTY);
                if difficulty_id < DIFFICULTY_COUNT {
                    let normalized_gauge = xml_tag(block, "normGauge").and_then(|s| s.parse::<u32>().ok()).unwrap_or(DEFAULT_NORMALIZED_GAUGE);
                    let max_gauge = xml_tag(block, "maxGauge").and_then(|s| s.parse::<u32>().ok()).unwrap_or(DEFAULT_MAX_GAUGE);
                    let recovery_gauge =
                        xml_tag(block, "recoveryGauge").and_then(|s| s.parse::<u32>().ok()).unwrap_or(DEFAULT_RECOVERY_GAUGE);
                    per_difficulty[difficulty_id] = GaugeDifficultySpecification {
                        clear_blocks: (normalized_gauge / GAUGE_UNITS_PER_BLOCK).clamp(1, GAUGE_BLOCK_LIMIT) as u8,
                        max_blocks: (max_gauge / GAUGE_UNITS_PER_BLOCK).clamp(1, GAUGE_BLOCK_LIMIT) as u8,
                        normalized_gauge,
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
    use crate::installation::resolve_chunithm_roots;
    use crate::test_support::game_folder;

    #[test]
    fn loads_real_chunithm_database_game_tables_and_gauge_sets() {
        let Some(folder) = game_folder() else { return };
        let roots = resolve_chunithm_roots(&folder).expect("a CHUNITHM folder");
        let database = ChunithmDatabase::load(&roots);
        assert_eq!(database.acroarts.len(), 64);
        assert_eq!(database.acroarts_file("CountScoreS"), Some("chu_count_score_s.afb"));
        assert_eq!(database.acroarts_file("CountComboS"), Some("chu_count_combo_s.afb"));
        assert_eq!(database.acroarts_file("CountBorderS"), Some("chu_count_border_s.afb"));
        assert_eq!(database.acroarts_file("FLT_ST_Use"), Some("st_effect_use_list.afb"));
        assert_eq!(database.acroarts_file("ColorFilter"), Some("ColorFilter120FPS.afb"));
        assert_eq!(database.layers.len(), 31);
        assert_eq!(database.notes_effects.len(), 19);
        assert_eq!(database.field_line_files.len(), 10);
        assert_eq!(database.judge_positions.len(), 4);
        assert_eq!(database.field_wall_positions.len(), 17);
        // The built-in wall rows are the file's rows, and each step maps to `(-65 - Z_cab) / 400`.
        let retail_walls = retail_field_wall_positions();
        assert_eq!(retail_walls.len(), database.field_wall_positions.len());
        for (a, b) in retail_walls.iter().zip(&database.field_wall_positions) {
            assert_eq!((a.id, a.code.as_str(), a.label.as_str()), (b.id, b.code.as_str(), b.label.as_str()));
            assert!((a.z_cabinet - b.z_cabinet).abs() < 1e-9, "wall row {}", a.id);
        }
        assert!((database.field_wall_progress(0) - 395.0 / 400.0).abs() < 1e-12);
        assert!((database.field_wall_progress(1) - 372.0 / 400.0).abs() < 1e-12);
        assert!((database.field_wall_progress(12) - 114.4 / 400.0).abs() < 1e-12);
        assert!((database.field_wall_progress(16) - (-9.8 / 400.0)).abs() < 1e-12);
        assert!((ChunithmDatabase::default().field_wall_progress(0) - 0.9875).abs() < 1e-12);
        // `App/bin/JudgeTiming.ini` `[OFFSET] DRAW = 0.0`.
        assert_eq!(database.draw_offset_seconds(), 0.0);
        assert_eq!(database.score_ranks.len(), 14);
        assert_eq!(database.gauge_blocks.len(), 20);
        assert_eq!(database.rating_score_points.len(), 11);
        assert_eq!(database.rating_level_rows.len(), 27);
        assert_eq!(database.rating_colors.len(), 11);
        assert_eq!(database.skill_categories.len(), 17);
        assert!(database.game_tables.len() >= 25, "expected >= 25 gameTable XMLs, got {}", database.game_tables.len());
        assert!(database.gauge_sets.len() >= 3, "expected >= 3 Gauge.xml sets, got {}", database.gauge_sets.len());

        // PlayOptionSpeedTableRecord: 62 rows, 0.8 x label through 15.00, then 14/16/18/20 and SONIC = 60.
        assert_eq!(database.play_option_speeds.len(), 62);
        // The built-in copy used when the file is missing is the same table, row for row.
        let retail = retail_play_option_speeds();
        assert_eq!(retail.len(), database.play_option_speeds.len());
        for (a, b) in retail.iter().zip(&database.play_option_speeds) {
            assert_eq!((a.id, a.code.as_str(), a.label.as_str(), a.label_x100), (b.id, b.code.as_str(), b.label.as_str(), b.label_x100));
            assert!((a.multiplier - b.multiplier).abs() < 1e-9, "row {}", a.id);
        }
        for (label, speed) in [(100, 0.8), (700, 5.6), (725, 5.8), (1500, 12.0), (1600, 14.0), (1700, 16.0), (1800, 18.0), (1900, 20.0), (2000, 60.0)] {
            assert!((database.field_speed(label) - speed).abs() < 1e-6, "label {label}");
        }
        assert_eq!(database.play_option_speed(2000).map(|r| r.label.as_str()), Some("SONIC"));
        // 90 * 5.6 = 504 cabinet units a second over a 400 unit field.
        assert!((database.high_speed_divisor(700) - 400.0 / 504.0).abs() < 1e-6);
        assert!((database.field_speed(1550) - 12.0).abs() < 1e-6, "between rows snaps down");
        assert_eq!(database.step_play_option_speed(1500, 1), Some(1600));
        assert_eq!(database.step_play_option_speed(1900, 1), Some(2000));
        assert_eq!(database.step_play_option_speed(2000, 1), Some(2000));
        assert_eq!(database.step_play_option_speed(2000, -1), Some(1900));
        assert_eq!(database.step_play_option_speed(725, -1), Some(700));
        assert_eq!(database.step_play_option_speed(100, -1), Some(100));

        // Exact PlayOptionJudgePosTableRecord values (0, -40, -80, -100 * 16).
        assert!((database.judge_position_world_z(0) - 0.0).abs() < 1e-4);
        assert!((database.judge_position_world_z(1) - (-640.0)).abs() < 1e-4);
        assert!((database.judge_position_world_z(2) - (-1280.0)).abs() < 1e-4);
        assert!((database.judge_position_world_z(3) - (-1600.0)).abs() < 1e-4);

        // Exact Rating calculation: CC 15.0 at SSS+ (1,009,000) -> 17.15; at SSS (1,007,500) -> 17.00; at S (975,000) -> 15.00.
        assert!((database.compute_single_play_rating(15.0, 1_009_000) - 17.15).abs() < 0.01);
        assert!((database.compute_single_play_rating(15.0, 1_007_500) - 17.00).abs() < 0.01);
        assert!((database.compute_single_play_rating(15.0, 975_000) - 15.00).abs() < 0.01);

        // Exact Gauge.xml specs: gauge000032 Master = 3 clear / 10 max; gauge000034 Master = 4 clear / 12 max.
        let g32 = database.gauge_specification(32, 3);
        assert_eq!((g32.clear_blocks, g32.max_blocks), (3, 10));
        let g34 = database.gauge_specification(34, 3);
        assert_eq!((g34.clear_blocks, g34.max_blocks), (4, 12));

        // Exact ModelTableRecord.bin base widths (`chusanApp.exe:0xb55490` / `0xb55500`):
        // standard notes use bucketed widths {1,2,3,4,6,8,16}; `ntt_slideend` uses {1..6,8,10,12,14,16}.
        assert_eq!(database.models.len(), 458);
        let expected_std = [0u32, 1, 2, 3, 4, 6, 6, 8, 8, 16, 16, 16, 16, 16, 16, 16, 16];
        let expected_slideend = [0u32, 1, 2, 3, 4, 5, 6, 8, 8, 10, 10, 12, 12, 14, 14, 16, 16];
        for w in 1..=16usize {
            assert_eq!(database.model_base_width(&format!("ntt_tap_{w:02}"), w), expected_std[w]);
            assert_eq!(database.model_base_width(&format!("ntt_extap_{w:02}"), w), expected_std[w]);
            assert_eq!(database.model_base_width(&format!("ntt_airup_{w:02}"), w), expected_std[w]);
            assert_eq!(database.model_base_width(&format!("ntt_ahact_{w:02}"), w), expected_std[w]);
            assert_eq!(database.model_base_width(&format!("ntt_airlad_{w:02}"), w), expected_std[w]);
            assert_eq!(database.model_base_width(&format!("ntt_slideend_{w:02}"), w), expected_slideend[w]);
        }
        assert_eq!(database.model_base_width("ntt_airladgrd_04", 4), 4);
        assert_eq!(database.model_base_width("ntt_airarch_bar", 4), 4);
    }

    #[test]
    fn retail_high_speed_divisor_matches_retail_speed_table_everywhere() {
        let mut db = ChunithmDatabase::default();
        db.play_option_speeds = retail_play_option_speeds();
        for label in 0..=2500u16 {
            let expected = db.high_speed_divisor(label);
            let actual = ChunithmDatabase::retail_high_speed_divisor(label);
            assert!(
                (actual - expected).abs() < 1e-12,
                "label {label}: retail_high_speed_divisor ({actual}) != high_speed_divisor ({expected})"
            );
        }
    }
}
