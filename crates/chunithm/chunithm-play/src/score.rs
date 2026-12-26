//! Score, combo and rank.

/// The four judgment tiers, JUSTICE CRITICAL to MISS.
pub const JUDGMENT_COUNT: usize = 4;
/// The number of [`note_category`] values.
pub const NOTE_CATEGORY_COUNT: usize = 5;

/// The rows of [`ScoreSummary::by_note_type`].
pub mod note_category {
    /// TAP, ExTAP and DAMAGE.
    pub const TAP: u8 = 0;
    pub const HOLD: u8 = 1;
    pub const SLIDE: u8 = 2;
    /// AIR, AIR-HOLD, AIR-SLIDE and AIR-CRUSH.
    pub const AIR: u8 = 3;
    pub const FLICK: u8 = 4;
}

/// The score of an all JUSTICE CRITICAL play.
const MAX_SCORE: u32 = 1_010_000;
/// The score a play made of only this judgment ends with.
pub(crate) const ALL_JUSTICE_CRITICAL_SCORE: f64 = 1_010_000.0;
const ALL_JUSTICE_SCORE: f64 = 1_000_000.0;
const ALL_ATTACK_SCORE: f64 = 500_000.0;

/// What one note of each judgment adds to the accuracy of its category, in percent.
const JUSTICE_CRITICAL_ACCURACY: f64 = 101.0;
const JUSTICE_ACCURACY: f64 = 100.0;
const ATTACK_ACCURACY: f64 = 50.0;

/// Blocks of the UMIGURI Clear Gauge.
const UMIGURI_GAUGE_BLOCKS: u8 = 10;
/// Gauge points an all JUSTICE CRITICAL play collects over the whole song.
const UMIGURI_GAUGE_POINTS_PER_SONG: f64 = 180_000.0;
/// Gauge points of a JUSTICE, as a share of those of a JUSTICE CRITICAL.
const JUSTICE_GAUGE_RATE: f64 = 0.9;
/// Gauge points of an ATTACK, as a share of those of a JUSTICE CRITICAL.
const ATTACK_GAUGE_RATE: f64 = 0.45;
/// Gauge points a MISS takes away, as a multiple of those of a JUSTICE CRITICAL.
const MISS_GAUGE_RATE: f64 = 2.2;
/// Score rank (`D` through `SSS+`, `game_pretty.js` lines 389–406).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    D,
    C,
    B,
    BB,
    BBB,
    A,
    AA,
    AAA,
    S,
    SPlus,
    SS,
    SSPlus,
    SSS,
    SSSPlus,
}

impl Rank {
    /// Computes rank from a `0..=1_010_000` UMIGURI score.
    #[must_use]
    pub const fn from_score(score: u32) -> Self {
        match score {
            1_009_000.. => Self::SSSPlus,
            1_007_500..=1_008_999 => Self::SSS,
            1_005_000..=1_007_499 => Self::SSPlus,
            1_000_000..=1_004_999 => Self::SS,
            990_000..=999_999 => Self::SPlus,
            975_000..=989_999 => Self::S,
            950_000..=974_999 => Self::AAA,
            925_000..=949_999 => Self::AA,
            900_000..=924_999 => Self::A,
            800_000..=899_999 => Self::BBB,
            700_000..=799_999 => Self::BB,
            600_000..=699_999 => Self::B,
            500_000..=599_999 => Self::C,
            _ => Self::D,
        }
    }

    /// Display text for the rank badge.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::D => "D",
            Self::C => "C",
            Self::B => "B",
            Self::BB => "BB",
            Self::BBB => "BBB",
            Self::A => "A",
            Self::AA => "AA",
            Self::AAA => "AAA",
            Self::S => "S",
            Self::SPlus => "S+",
            Self::SS => "SS",
            Self::SSPlus => "SS+",
            Self::SSS => "SSS",
            Self::SSSPlus => "SSS+",
        }
    }

    /// RGB color for the rank badge in the play-mode HUD.
    #[must_use]
    pub const fn color(self) -> u32 {
        match self {
            Self::SSSPlus => 0xff_f5b8,
            Self::SSS => 0xff_df55,
            Self::SSPlus | Self::SS => 0xff_c440,
            Self::SPlus | Self::S => 0xff_9e38,
            Self::AAA | Self::AA | Self::A => 0x80_d8ff,
            Self::BBB | Self::BB | Self::B => 0x90_e890,
            Self::C | Self::D => 0xb0_b8c8,
        }
    }
}

/// Live score, combo, and judgment counters (`U.Ta`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ScoreSummary {
    pub total_notes: usize,
    pub judged: usize,
    pub justice_critical: usize,
    pub justice: usize,
    pub attack: usize,
    pub miss: usize,
    pub fast: usize,
    pub late: usize,
    /// Per-tier Fast/Late breakdown for `L_Result_sco_notes` timing distribution.
    pub fast_jc: usize,
    pub fast_j: usize,
    pub fast_a: usize,
    pub late_jc: usize,
    pub late_j: usize,
    pub late_a: usize,
    /// Per-note-category judgment counts `[Tap, Hold, Slide, Air, Flick] x [JC, J, Attack, Miss]`.
    pub by_note_type: [[usize; JUDGMENT_COUNT]; NOTE_CATEGORY_COUNT],
    pub combo: usize,
    pub max_combo: usize,
    pub score: u32,
    pub forecast_score: u32,
    pub combo_pop_age: f64,
}

impl ScoreSummary {
    /// Returns accuracy percentage (`0.0..=101.0`) for note category `category`
    /// (`0`=Tap, `1`=Hold, `2`=Slide, `3`=Air, `4`=Flick), or `None` when 0 notes of that type exist.
    #[must_use]
    pub fn note_type_accuracy(self, category: usize) -> Option<f32> {
        let row = *self.by_note_type.get(category)?;
        let total = row[0] + row[1] + row[2] + row[3];
        if total == 0 {
            return None;
        }
        let weighted = row[0] as f64 * JUSTICE_CRITICAL_ACCURACY + row[1] as f64 * JUSTICE_ACCURACY + row[2] as f64 * ATTACK_ACCURACY;
        // Rounded down to hundredths of a percent.
        Some(((weighted / total as f64) * 100.0).floor() as f32 / 100.0)
    }

    /// Recomputes `score` (`za`) and `forecast_score` (`Xa`) using UMIGURI's exact 1,010,000 formula.
    pub fn recompute(&mut self) {
        if self.total_notes == 0 {
            self.score = 0;
            self.forecast_score = MAX_SCORE;
            return;
        }
        let n = self.total_notes as f64;
        let jc = self.justice_critical as f64;
        let j = self.justice as f64;
        let a = self.attack as f64;
        let remaining = self.total_notes.saturating_sub(self.judged) as f64;
        self.score = (ALL_JUSTICE_CRITICAL_SCORE * jc / n + ALL_JUSTICE_SCORE * j / n + ALL_ATTACK_SCORE * a / n).floor() as u32;
        self.forecast_score = (ALL_JUSTICE_CRITICAL_SCORE * (jc + remaining) / n + ALL_JUSTICE_SCORE * j / n + ALL_ATTACK_SCORE * a / n).floor() as u32;
    }

    /// Current rank (`D..SSS+`).
    #[must_use]
    pub const fn rank(self) -> Rank {
        Rank::from_score(self.score)
    }

    /// Whether the play is currently Full Combo (`0` MISS, `> 0` judged).
    #[must_use]
    pub const fn is_full_combo(self) -> bool {
        self.total_notes > 0 && self.judged >= self.total_notes && self.miss == 0
    }

    /// Whether the play is currently All Justice (`0` MISS and `0` ATTACK).
    #[must_use]
    pub const fn is_all_justice(self) -> bool {
        self.is_full_combo() && self.attack == 0
    }

    /// Computes UMIGURI's 10-block Clear Gauge `(filled_blocks, partial_fill)` (`F0 = [12000..30000]`).
    /// Clear border is 4 blocks (`O1 = 3` zero-indexed -> `filled_blocks >= 4`).
    #[must_use]
    pub fn clear_gauge(self) -> (u8, f32) {
        const THRESHOLDS: [f64; 10] = [12_000.0, 14_000.0, 16_000.0, 18_000.0, 20_000.0, 22_000.0, 24_000.0, 26_000.0, 28_000.0, 30_000.0];
        if self.total_notes == 0 {
            return (0, 0.0);
        }
        // Standard gauge gain: scales across total notes so an all-JC play reaches ~8-10 blocks,
        // MISS deducts progress (clamped >= 0).
        let per_note = UMIGURI_GAUGE_POINTS_PER_SONG / self.total_notes as f64;
        let raw = (self.justice_critical as f64 * per_note
            + self.justice as f64 * per_note * JUSTICE_GAUGE_RATE
            + self.attack as f64 * per_note * ATTACK_GAUGE_RATE
            - self.miss as f64 * per_note * MISS_GAUGE_RATE)
            .max(0.0);
        let mut remainder = raw;
        for (i, &threshold) in THRESHOLDS.iter().enumerate() {
            if remainder < threshold {
                return (i as u8, (remainder / threshold).clamp(0.0, 1.0) as f32);
            }
            remainder -= threshold;
        }
        (UMIGURI_GAUGE_BLOCKS, 1.0)
    }
}
