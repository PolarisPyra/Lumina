//! The player's play options for both skins, and their form in the profile's ini file.
//!
//! The options and their values follow UMIGURI (`tables/settingTable.krtbl` and `ye.On.ae`); those for
//! CHUNITHM choose what to load from the game folder.

use std::fmt::Write as _;

/// Default 38-key UMIGURI keyboard layout:
/// 32 ground slider sensors (2 per lane across 16 lanes) + 6 AIR sensors (`0, O, L, P, ,, .`).
pub const DEFAULT_KEYMAP: &str = "1AQZ2SWX3DEC4FRV5GTB6HYN7JUM8KI90OLP,.";

/// Scroll speed value representing `"Sonic"` (`20.00` in `settingTable.krtbl` / `U.T1 >= 20`).
pub const SCROLL_SPEED_SONIC: u16 = 2000;

/// Minimum scroll speed (`1.00` -> `100`).
pub const SCROLL_SPEED_MIN: u16 = 100;

/// Maximum non-Sonic scroll speed (`16.00` -> `1600`).
pub const SCROLL_SPEED_MAX_NORMAL: u16 = 1600;

/// Scroll speed step (`0.25` -> `25`).
pub const SCROLL_SPEED_STEP: u16 = 25;

/// Timing offset range (`-2.0` .. `+2.0` frames at 60 FPS, stored as `-200..=200` in steps of `10`).
pub const TIMING_OFFSET_MIN: i16 = -200;
pub const TIMING_OFFSET_MAX: i16 = 200;
pub const TIMING_OFFSET_STEP: i16 = 10;
/// Scroll speeds, timing offsets and player values are stored in hundredths.
const HUNDREDTHS: f64 = 100.0;
/// Timing offsets are hundredths of a frame at 60 FPS, so this many make a second.
const TIMING_UNITS_PER_SECOND: f64 = 6000.0;
/// Without AutoPlay the offsets are one frame at this rate earlier.
const TIMING_FRAME_RATE: f64 = 60.0;
/// Keys of a keyboard layout: 32 ground sensors and 6 AIR sensors.
const KEYMAP_LENGTH: usize = 38;

/// Half-width of the divider lines in world units (`J.Uo`).
mod divider_half_width {
    pub const DIVISION_2_AND_4: f64 = 2.0;
    pub const DIVISION_8: f64 = 1.75;
    pub const DIVISION_16: f64 = 1.25;
}

/// Lowest score of the ranks that can be shown as a border.
mod border_score {
    pub const S: i64 = 975_000;
    pub const S_PLUS: i64 = 990_000;
    pub const SS: i64 = 1_000_000;
    pub const SS_PLUS: i64 = 1_005_000;
    pub const SSS: i64 = 1_007_500;
    pub const SSS_PLUS: i64 = 1_009_000;
}

/// World Z offsets of the judgment popup (`U.H1`).
mod judgment_z {
    pub const BOTTOM: f64 = -30.0;
    pub const MIDDLE: f64 = -450.0;
    pub const TOP: f64 = -860.0;
    pub const SKY: f64 = -1500.0;
}

/// The hi-speed divisor: `T1 <= 10 ? 7 / T1 : 7 / ((T1 - 10)^2 + 10)`.
mod high_speed {
    pub const SLOWEST: f64 = 1.0;
    /// "Sonic".
    pub const FASTEST: f64 = 20.0;
    /// The scroll speed above which the square is used.
    pub const LINEAR_LIMIT: f64 = 10.0;
    /// Seconds at scroll speed 1.
    pub const SECONDS: f64 = 7.0;
    /// Added to the square.
    pub const SQUARE_OFFSET: f64 = 10.0;
}

/// Field wall positions and the progress they give (`si()`).
mod field_wall {
    /// The highest position, which has a progress of its own.
    pub const HIGHEST: u8 = 16;
    pub const HIGHEST_PROGRESS: f64 = -0.02;
    /// The other positions divide the full progress evenly.
    pub const STEPS: u8 = 15;
    pub const STEP_COUNT: f64 = 15.0;
    /// Progress at position 0 in UMIGURI's skin.
    pub const FULL_PROGRESS: f64 = 0.8;
}

/// Field brightness: the overlay goes away at the brightest setting.
mod field_brightness {
    pub const BRIGHTEST: u8 = 5;
    pub const STEP_COUNT: f32 = 5.0;
}

/// Settings of a new profile.
mod default_setting {
    /// Hundredths.
    pub const SCROLL_SPEED: u16 = 700;
    pub const VOLUME: u8 = 5;
    pub const FIELD_COLOR: u8 = 4;
    pub const PLAYER_LEVEL: u16 = 71;
    /// Hundredths.
    pub const PLAYER_RATING: u16 = 989;
    /// The standard gauge of 3 blocks.
    pub const GAUGE_SET: u32 = 32;
}

/// Highest value read from the profile for each setting.
mod highest {
    pub const VOLUME: i32 = 10;
    pub const TAP_SOUND_EFFECT: i32 = 9;
    pub const FIELD_COLOR: i32 = 5;
    pub const FIELD_WALL: i32 = 16;
    pub const PLAYER_LEVEL: i32 = 999;
    /// Hundredths, as the next two.
    pub const PLAYER_RATING: i32 = 2500;
    pub const PLAYER_OVERPOWER: u32 = 99_999_999;
    pub const PLAYER_OVERPOWER_PERCENT: i32 = 10_000;
    pub const RESULT_PAGE: i32 = 2;
}


/// CHUNITHM playback frame rate mode matching official cabinet specs (60 FPS legacy / 120 FPS NEW+).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChunithmFps {
    Fps60 = 60,
    #[default]
    Fps120 = 120,
}

impl ChunithmFps {
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            60 => Self::Fps60,
            _ => Self::Fps120,
        }
    }

    #[must_use]
    pub const fn as_u32(self) -> u32 {
        self as u32
    }

    #[must_use]
    pub const fn as_f64(self) -> f64 {
        match self {
            Self::Fps60 => 60.0,
            Self::Fps120 => 120.0,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fps60 => "60 FPS",
            Self::Fps120 => "120 FPS",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Fps60 => Self::Fps120,
            Self::Fps120 => Self::Fps60,
        }
    }
}

/// Lane guide divider lines (`fieldLines`, `_list20`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldLines {
    Off = 0,
    #[default]
    Division2 = 1,
    Division4 = 2,
    Division8 = 3,
    Division16 = 4,
}

impl FieldLines {
    /// All choices in UMIGURI menu order.
    pub const ALL: [Self; 5] = [Self::Off, Self::Division2, Self::Division4, Self::Division8, Self::Division16];

    /// Converts from UMIGURI's numeric table value.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Off,
            2 => Self::Division4,
            3 => Self::Division8,
            4 => Self::Division16,
            _ => Self::Division2,
        }
    }

    /// Number of divisions across the 16-lane field, or `0` when off.
    #[must_use]
    pub const fn divisions(self) -> usize {
        match self {
            Self::Off => 0,
            Self::Division2 => 2,
            Self::Division4 => 4,
            Self::Division8 => 8,
            Self::Division16 => 16,
        }
    }

    /// Half-width of each divider line in world units (`J.Uo`).
    #[must_use]
    pub const fn half_width(self) -> f64 {
        match self {
            Self::Off => 0.0,
            Self::Division2 | Self::Division4 => divider_half_width::DIVISION_2_AND_4,
            Self::Division8 => divider_half_width::DIVISION_8,
            Self::Division16 => divider_half_width::DIVISION_16,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Division2 => "2 Div",
            Self::Division4 => "4 Div",
            Self::Division8 => "8 Div",
            Self::Division16 => "16 Div",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Division2,
            Self::Division2 => Self::Division4,
            Self::Division4 => Self::Division8,
            Self::Division8 => Self::Division16,
            Self::Division16 => Self::Off,
        }
    }
}

/// On-field secondary info display (`fieldInfo`, `_list23`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldInfo {
    Off = 0,
    #[default]
    Combo = 1,
    ScorePlus = 2,
    ScoreMinus = 3,
    BorderS = 10,
    BorderSPlus = 11,
    BorderSS = 12,
    BorderSSPlus = 13,
    BorderSSS = 14,
    BorderSSSPlus = 15,
}

impl FieldInfo {
    /// All choices in UMIGURI menu order.
    pub const ALL: [Self; 10] = [
        Self::Off,
        Self::Combo,
        Self::ScorePlus,
        Self::ScoreMinus,
        Self::BorderS,
        Self::BorderSPlus,
        Self::BorderSS,
        Self::BorderSSPlus,
        Self::BorderSSS,
        Self::BorderSSSPlus,
    ];

    /// Converts from UMIGURI's numeric table value.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Off,
            2 => Self::ScorePlus,
            3 => Self::ScoreMinus,
            10 => Self::BorderS,
            11 => Self::BorderSPlus,
            12 => Self::BorderSS,
            13 => Self::BorderSSPlus,
            14 => Self::BorderSSS,
            15 => Self::BorderSSSPlus,
            _ => Self::Combo,
        }
    }

    /// Target score for rank border modes, if applicable.
    #[must_use]
    pub const fn border_target(self) -> Option<(&'static str, i64)> {
        match self {
            Self::BorderS => Some(("S BORDER", border_score::S)),
            Self::BorderSPlus => Some(("S+ BORDER", border_score::S_PLUS)),
            Self::BorderSS => Some(("SS BORDER", border_score::SS)),
            Self::BorderSSPlus => Some(("SS+ BORDER", border_score::SS_PLUS)),
            Self::BorderSSS => Some(("SSS BORDER", border_score::SSS)),
            Self::BorderSSSPlus => Some(("SSS+ BORDER", border_score::SSS_PLUS)),
            _ => None,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Combo => "Combo",
            Self::ScorePlus => "Score (+)",
            Self::ScoreMinus => "Score (-)",
            Self::BorderS => "Border S",
            Self::BorderSPlus => "Border S+",
            Self::BorderSS => "Border SS",
            Self::BorderSSPlus => "Border SS+",
            Self::BorderSSS => "Border SSS",
            Self::BorderSSSPlus => "Border SSS+",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Combo,
            Self::Combo => Self::ScorePlus,
            Self::ScorePlus => Self::ScoreMinus,
            Self::ScoreMinus => Self::BorderS,
            Self::BorderS => Self::BorderSPlus,
            Self::BorderSPlus => Self::BorderSS,
            Self::BorderSS => Self::BorderSSPlus,
            Self::BorderSSPlus => Self::BorderSSS,
            Self::BorderSSS => Self::BorderSSSPlus,
            Self::BorderSSSPlus => Self::Off,
        }
    }
}

/// Judgment popup Z position (`judgeAnsPos`, `_list16`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JudgePosition {
    #[default]
    Bottom = 0,
    Middle = 1,
    Top = 2,
    Sky = 3,
}

impl JudgePosition {
    /// Converts from UMIGURI's numeric table value.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Middle,
            2 => Self::Top,
            3 => Self::Sky,
            _ => Self::Bottom,
        }
    }

    /// World Z offset added to judgment popups (`U.H1 = [-30, -450, -860, -1500]`).
    #[must_use]
    pub const fn world_z(self) -> f64 {
        match self {
            Self::Bottom => judgment_z::BOTTOM,
            Self::Middle => judgment_z::MIDDLE,
            Self::Top => judgment_z::TOP,
            Self::Sky => judgment_z::SKY,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Bottom => "Bottom",
            Self::Middle => "Middle",
            Self::Top => "Top",
            Self::Sky => "Sky",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Bottom => Self::Middle,
            Self::Middle => Self::Top,
            Self::Top => Self::Sky,
            Self::Sky => Self::Bottom,
        }
    }
}

/// FAST/LATE display mode per judgment tier (`judgeAns{Jc,J,A}Details`, `_list17..19`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JudgeDetail {
    /// Show judgment text only (no FAST/LATE tag).
    #[default]
    Standard = 0,
    /// Show judgment text + FAST/LATE.
    AllDetails = 1,
    /// Show FAST/LATE only (hides exact hits).
    FastLateOnly = 2,
    /// Hide this judgment tier completely.
    Off = 3,
}

impl JudgeDetail {
    /// Converts from UMIGURI's numeric table value.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::AllDetails,
            2 => Self::FastLateOnly,
            3 => Self::Off,
            _ => Self::Standard,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Judge Only",
            Self::AllDetails => "Judge + F/L",
            Self::FastLateOnly => "F/L Only",
            Self::Off => "Off",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Standard => Self::AllDetails,
            Self::AllDetails => Self::FastLateOnly,
            Self::FastLateOnly => Self::Off,
            Self::Off => Self::Standard,
        }
    }
}

/// Condition for playing the alert SE on non-JC judgments (`jTimingSeCond`, `_list15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JudgeSoundEffectCondition {
    #[default]
    Off = 0,
    BelowMiss = 1,
    BelowAttack = 2,
    BelowJustice = 3,
}

impl JudgeSoundEffectCondition {
    /// Converts from UMIGURI's numeric table value.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::BelowMiss,
            2 => Self::BelowAttack,
            3 => Self::BelowJustice,
            _ => Self::Off,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::BelowMiss => "Miss",
            Self::BelowAttack => "Attack & Below",
            Self::BelowJustice => "Justice & Below",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::BelowMiss,
            Self::BelowMiss => Self::BelowAttack,
            Self::BelowAttack => Self::BelowJustice,
            Self::BelowJustice => Self::Off,
        }
    }
}

/// Playfield lane divider line color (`chuFieldLine*.dds`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldLineColor {
    /// Default UMIGURI color (`Purple` for standard difficulties, `Blue` for World's End).
    #[default]
    Auto = 0,
    Purple = 1,
    Blue = 2,
    White = 3,
    Green = 4,
    Lime = 5,
    Orange = 6,
    Red = 7,
    Skyblue = 8,
    Yellow = 9,
}

impl FieldLineColor {
    /// Converts from numeric setting code.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Purple,
            2 => Self::Blue,
            3 => Self::White,
            4 => Self::Green,
            5 => Self::Lime,
            6 => Self::Orange,
            7 => Self::Red,
            8 => Self::Skyblue,
            9 => Self::Yellow,
            _ => Self::Auto,
        }
    }

    /// Parses a color name (e.g. from `#FLDCOL` / `#DIVLINECOLOR`).
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "purple" | "violet" => Self::Purple,
            "blue" => Self::Blue,
            "white" => Self::White,
            "green" => Self::Green,
            "lime" => Self::Lime,
            "orange" => Self::Orange,
            "red" => Self::Red,
            "skyblue" | "cyan" | "aqua" => Self::Skyblue,
            "yellow" | "gold" => Self::Yellow,
            _ => Self::Auto,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Purple => "Purple",
            Self::Blue => "Blue",
            Self::White => "White",
            Self::Green => "Green",
            Self::Lime => "Lime",
            Self::Orange => "Orange",
            Self::Red => "Red",
            Self::Skyblue => "Skyblue",
            Self::Yellow => "Yellow",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Purple,
            Self::Purple => Self::Blue,
            Self::Blue => Self::White,
            Self::White => Self::Green,
            Self::Green => Self::Lime,
            Self::Lime => Self::Orange,
            Self::Orange => Self::Red,
            Self::Red => Self::Skyblue,
            Self::Skyblue => Self::Yellow,
            Self::Yellow => Self::Auto,
        }
    }
}

/// Playfield surface texture theme (`fieldBgNext`, `fieldBgBlue`, `fieldBgDark`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldBackgroundTheme {
    /// Default UMIGURI surface (`Next` for standard difficulties, `Dark` for World's End).
    #[default]
    Auto = 0,
    Next = 1,
    Blue = 2,
    Dark = 3,
}

impl FieldBackgroundTheme {
    /// Converts from numeric setting code.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Next,
            2 => Self::Blue,
            3 => Self::Dark,
            _ => Self::Auto,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Next => "Next",
            Self::Blue => "Blue",
            Self::Dark => "Dark",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Next,
            Self::Next => Self::Blue,
            Self::Blue => Self::Dark,
            Self::Dark => Self::Auto,
        }
    }
}

/// Active gameplay preview visual skin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkinMode {
    /// Built-in original UMIGURI skin (default, zero external files required).
    #[default]
    Umiguri = 0,
    /// Load stages, SurfRide HUD, notes, and VFX directly from a local CHUNITHM game folder.
    ChunithmData = 1,
}

impl SkinMode {
    pub const ALL: [Self; 2] = [Self::Umiguri, Self::ChunithmData];

    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            1 => Self::ChunithmData,
            _ => Self::Umiguri,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Umiguri => "UMIGURI (Default)",
            Self::ChunithmData => "CHUNITHM (Game Folder)",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Umiguri => Self::ChunithmData,
            Self::ChunithmData => Self::Umiguri,
        }
    }
}

/// Playable CHUNITHM Tap SE instrument labels (`Options_Tap_Inst`, A..=J) matching
/// `PlayOptionJudgeSeTapTableRecord.bin` and `chu.acf` `SelectorTable`.
pub const TAP_SOUND_EFFECT_LABELS: [&str; 10] = [
    "A (Default)",
    "B (Clap)",
    "C (Pop)",
    "D (Woodblock)",
    "E (Bell)",
    "F (Kick)",
    "G (Slap)",
    "H (Taiko)",
    "I (maimai)",
    "J (Ongeki)",
];

/// Complete UMIGURI in-game settings persisted by the chart editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaySettings {
    /// Active visual skin (`Umiguri` default, or `ChunithmData` loaded from `chunithm_data_directory`).
    pub skin_mode: SkinMode,
    /// Path to a local CHUNITHM game folder (e.g. `<root>` or `<root>/App/data`).
    pub chunithm_data_directory: String,
    /// Hi-speed in hundredths (`100..=1600` in 25 steps, or `2000` for Sonic).
    pub scroll_speed: u16,
    /// Horizontal mirror of lanes and directional notes (`mirror`).
    pub mirror: bool,
    /// Automatic perfect play (`autoPlay`).
    pub auto_play: bool,
    /// Timing offset A (`jdgTimingA`): shifts visual notes + judgment together (`-200..=200`, step 10).
    pub judgment_timing_a: i16,
    /// Timing offset B (`jdgTimingB`): shifts judgment only relative to visual notes (`-200..=200`, step 10).
    pub judgment_timing_b: i16,
    /// Air timing offset (`jdgTimingAir`): shifts AIR judgment only (`-200..=200`, step 10).
    pub judgment_timing_air: i16,
    /// Guide sound volume (`volGuide`, `0..=10`).
    pub volume_guide: u8,
    /// Tap SE volume (`volTap`, `0..=10`).
    pub volume_tap: u8,
    /// ExTap SE volume (`volExTap`, `0..=10`).
    pub volume_extap: u8,
    /// Slide SE volume (`volSlide`, `0..=10`).
    pub volume_slide: u8,
    /// Air SE volume (`volAir`, `0..=10`).
    pub volume_air: u8,
    /// Flick SE volume (`volFlick`, `0..=10`).
    pub volume_flick: u8,
    /// Skill activation SE volume (`PlayOptionSkillSoundTableRecord`, `0..=10`).
    pub volume_skill: u8,
    /// CHUNITHM Tap SE instrument selector (`PlayOptionJudgeSeTapTableRecord`, `0..=9` = A..=J).
    pub tap_sound_effect_kind: u8,
    /// Level the CHUNITHM cues by perceived loudness for desktop listening instead of the arcade mix.
    pub pc_sound_effect_balance: bool,
    /// Judgment alert SE condition (`jTimingSeCond`).
    pub judge_sound_effect_condition: JudgeSoundEffectCondition,
    /// Judgment popup position (`judgeAnsPos`).
    pub judge_position: JudgePosition,
    /// FAST/LATE detail for JUSTICE CRITICAL (`judgeAnsJcDetails`).
    pub judge_jc_details: JudgeDetail,
    /// FAST/LATE detail for JUSTICE (`judgeAnsJDetails`).
    pub judge_j_details: JudgeDetail,
    /// FAST/LATE detail for ATTACK (`judgeAnsADetails`).
    pub judge_a_details: JudgeDetail,
    /// Field lane divider lines (`fieldLines`).
    pub field_lines: FieldLines,
    /// Field brightness (`fieldColor`, `0..=5` representing `-5..=0`; `0` is darkest, `5` is brightest).
    pub field_color: u8,
    /// Field wall curtain position (`fieldWall`, `0..=16`).
    pub field_wall: u8,
    /// On-field secondary info display (`fieldInfo`).
    pub field_info: FieldInfo,
    /// Lane divider line color (`chuFieldLine*.dds`).
    pub field_line_color: FieldLineColor,
    /// Playfield surface texture theme (`fieldBgNext/Blue/Dark`).
    pub field_background_theme: FieldBackgroundTheme,
    /// 38-key keyboard layout (`keymap.current`).
    pub keymap: String,
    /// Active CHUNITHM stage ID (e.g. `"stage027001"`, `"stage000012"`, or external stage dir).
    pub stage_id: String,
    /// Active CHUNITHM HUD header frame ID (e.g. `"frame00000005"`).
    pub frame_id: String,
    /// Active CHUNITHM nameplate ID (e.g. `"namePlate00010338"`).
    pub nameplate_id: String,
    /// Primary trophy ID displayed on the nameplate (cycles with secondary trophy).
    pub trophy_primary_id: String,
    /// Secondary trophy ID displayed on the nameplate.
    pub trophy_secondary_id: String,
    /// Active character ID for the SELECT CHARACTER card & nameplate icon.
    pub character_id: String,
    /// Active skill emblem ID next to the character card (`"unlimited"`, `"none"`, etc.).
    pub skill_id: String,
    /// Player team name shown in the top-left team bar.
    pub player_team: String,
    /// Player display name shown on the nameplate.
    pub player_name: String,
    /// Player level shown on the nameplate (`1..=999`).
    pub player_level: u16,
    /// Player rating in hundredths (`989` = `9.89`, `1650` = `16.50`).
    pub player_rating_x100: u16,
    /// Player Over Power value in hundredths (`1234567` = `12345.67`).
    pub player_overpower_x100: u32,
    /// Player Over Power percentage in hundredths (`8550` = `85.50%`, `0..=10000`).
    pub player_overpower_percent_x100: u16,
    /// Enable authentic AcroArts gameplay hit/hold VFX (`CHU_EF_*.afb`).
    pub acroarts_effect_enabled: bool,
    /// Show the CHUNITHM Penguin Avatar layer (`L_Playing_Avatar`) in the gameplay HUD.
    pub show_avatar: bool,
    /// Show the post-song Result Screen overlay (rank, AJ/FC badge, judgment breakdown) when playback completes.
    pub show_result_overlay: bool,
    /// Skip the pre-chart CHUNITHM skill cut-in and `ARE YOU READY?` entry animation.
    pub skip_entry_animation: bool,
    /// Target playback frame rate (`60 FPS` legacy cabinet or `120 FPS` NEW+ cabinet).
    pub chunithm_fps: ChunithmFps,
    /// Official CHUNITHM Field Wall skin ID (`ddsFieldWall0001..0003`, empty = default wall).
    pub field_wall_id: String,
    /// ExTAP Effect OFF option: uses `ntt_extap_noeff_{01..16}.svo` and suppresses ExTAP bursts.
    pub extap_effect_off: bool,
    /// Compact on-field counter option: uses `chu_count_{combo,score,border}_s.afb`.
    pub small_field_counter: bool,
    /// Non-arcade override: play a song's pre-song intro movie (`A000/movie/*.enc`) behind the highway
    /// instead of its 3D stage. Off by default to match `chusanApp.exe` (which stops `CommonMovieObject`
    /// in `GameSetup` before gameplay begins).
    pub bga_movie_enabled: bool,
    /// CHUNITHM Gauge set ID (`31` = 2-block clear, `32` = standard 3-block, `34` = 4-block/12-max).
    pub gauge_set_id: u32,
    /// 7-slot CHUNITHM Penguin Avatar accessory IDs (`""` = official default `01{cat}00001`).
    /// Order: `[Wear, Head, Face, Skin, Item, Front, Back]` (categories 1..=7).
    pub avatar_wear_id: String,
    pub avatar_head_id: String,
    pub avatar_face_id: String,
    pub avatar_skin_id: String,
    pub avatar_item_id: String,
    pub avatar_front_id: String,
    pub avatar_back_id: String,
    /// Active result screen page (`0` = Score & Rank, `1` = Note-Type Detail, `2` = Map/Bonus `Result_02`).
    pub result_page: u8,
}

impl Default for PlaySettings {
    fn default() -> Self {
        Self {
            skin_mode: SkinMode::Umiguri,
            chunithm_data_directory: String::new(),
            scroll_speed: default_setting::SCROLL_SPEED,
            mirror: false,
            auto_play: true,
            judgment_timing_a: 0,
            judgment_timing_b: 0,
            judgment_timing_air: 0,
            volume_guide: default_setting::VOLUME,
            volume_tap: default_setting::VOLUME,
            volume_extap: default_setting::VOLUME,
            volume_slide: default_setting::VOLUME,
            volume_air: default_setting::VOLUME,
            volume_flick: default_setting::VOLUME,
            volume_skill: default_setting::VOLUME,
            tap_sound_effect_kind: 0,
            pc_sound_effect_balance: false,
            judge_sound_effect_condition: JudgeSoundEffectCondition::Off,
            judge_position: JudgePosition::Bottom,
            judge_jc_details: JudgeDetail::Standard,
            judge_j_details: JudgeDetail::AllDetails,
            judge_a_details: JudgeDetail::AllDetails,
            field_lines: FieldLines::Division4,
            field_color: default_setting::FIELD_COLOR,
            field_wall: 0,
            field_info: FieldInfo::Combo,
            field_line_color: FieldLineColor::Auto,
            field_background_theme: FieldBackgroundTheme::Auto,
            keymap: DEFAULT_KEYMAP.to_owned(),
            stage_id: "stage000012".to_owned(),
            frame_id: "frame00000005".to_owned(),
            nameplate_id: "namePlate00010338".to_owned(),
            trophy_primary_id: String::new(),
            trophy_secondary_id: String::new(),
            character_id: "chara000000".to_owned(),
            skill_id: "unlimited".to_owned(),
            player_team: String::new(),
            player_name: "Polaris".to_owned(),
            player_level: default_setting::PLAYER_LEVEL,
            player_rating_x100: default_setting::PLAYER_RATING,
            player_overpower_x100: 0,
            player_overpower_percent_x100: 0,
            acroarts_effect_enabled: true,
            show_avatar: true,
            show_result_overlay: true,
            skip_entry_animation: false,
            chunithm_fps: ChunithmFps::Fps120,
            field_wall_id: "ddsFieldWall0001".to_owned(),
            extap_effect_off: false,
            small_field_counter: false,
            bga_movie_enabled: false,
            gauge_set_id: default_setting::GAUGE_SET,
            avatar_wear_id: String::new(),
            avatar_head_id: String::new(),
            avatar_face_id: String::new(),
            avatar_skin_id: String::new(),
            avatar_item_id: String::new(),
            avatar_front_id: String::new(),
            avatar_back_id: String::new(),
            result_page: 0,
        }
    }
}

impl PlaySettings {
    /// Human-readable label for the selected CHUNITHM Tap SE instrument (`A (Default)`..`J (Ongeki)`).
    #[must_use]
    pub const fn tap_sound_effect_label(&self) -> &'static str {
        let index = if (self.tap_sound_effect_kind as usize) < TAP_SOUND_EFFECT_LABELS.len() {
            self.tap_sound_effect_kind as usize
        } else {
            0
        };
        TAP_SOUND_EFFECT_LABELS[index]
    }

    /// Returns the 7 configured avatar accessory IDs ordered by category `1..=7`
    /// (`[Wear, Head, Face, Skin, Item, Front, Back]`).
    #[must_use]
    pub fn avatar_accessory_ids(&self) -> [&str; 7] {
        [
            self.avatar_wear_id.as_str(),
            self.avatar_head_id.as_str(),
            self.avatar_face_id.as_str(),
            self.avatar_skin_id.as_str(),
            self.avatar_item_id.as_str(),
            self.avatar_front_id.as_str(),
            self.avatar_back_id.as_str(),
        ]
    }
    /// Effective scroll speed `T1` (`1.00..=20.00`).
    #[must_use]
    pub fn scroll_speed_f64(&self) -> f64 {
        f64::from(self.scroll_speed) / HUNDREDTHS
    }

    /// Whether scroll speed is set to Sonic (`>= 20.00`).
    #[must_use]
    pub const fn is_sonic(&self) -> bool {
        self.scroll_speed >= SCROLL_SPEED_SONIC
    }

    /// Formatted scroll speed display string (e.g. `"7.00"` or `"SONIC"`).
    #[must_use]
    pub fn scroll_speed_label(&self) -> String {
        if self.is_sonic() {
            "SONIC".to_owned()
        } else {
            format!("{:.2}", self.scroll_speed_f64())
        }
    }

    /// Steps scroll speed by `delta` notches (`-1` or `+1`) through UMIGURI's `_list1` table.
    pub fn step_scroll_speed(&mut self, delta: i32) {
        if delta > 0 {
            if self.scroll_speed >= SCROLL_SPEED_MAX_NORMAL {
                self.scroll_speed = SCROLL_SPEED_SONIC;
            } else {
                self.scroll_speed = (self.scroll_speed + SCROLL_SPEED_STEP).min(SCROLL_SPEED_MAX_NORMAL);
            }
        } else if delta < 0 {
            if self.is_sonic() {
                self.scroll_speed = SCROLL_SPEED_MAX_NORMAL;
            } else {
                self.scroll_speed = self.scroll_speed.saturating_sub(SCROLL_SPEED_STEP).max(SCROLL_SPEED_MIN);
            }
        }
    }

    /// Clamps a raw scroll speed to a valid UMIGURI step.
    #[must_use]
    pub const fn clamp_scroll_speed(raw: u16) -> u16 {
        if raw >= SCROLL_SPEED_SONIC {
            SCROLL_SPEED_SONIC
        } else if raw <= SCROLL_SPEED_MIN {
            SCROLL_SPEED_MIN
        } else {
            let snapped = ((raw + SCROLL_SPEED_STEP / 2) / SCROLL_SPEED_STEP) * SCROLL_SPEED_STEP;
            if snapped > SCROLL_SPEED_MAX_NORMAL {
                SCROLL_SPEED_MAX_NORMAL
            } else {
                snapped
            }
        }
    }

    /// UMIGURI's exact hi-speed divisor `i` (seconds per `Pg = 1.0`, i.e., `Z = -5120`, line 9445):
    /// `T1 <= 10 ? 7 / T1 : 7 / ((T1 - 10)^2 + 10)`.
    #[must_use]
    pub fn high_speed_divisor(&self) -> f64 {
        let t1 = self.scroll_speed_f64().clamp(high_speed::SLOWEST, high_speed::FASTEST);
        if t1 <= high_speed::LINEAR_LIMIT {
            high_speed::SECONDS / t1
        } else {
            high_speed::SECONDS / ((t1 - high_speed::LINEAR_LIMIT) * (t1 - high_speed::LINEAR_LIMIT) + high_speed::SQUARE_OFFSET)
        }
    }

    /// Visual offset `U.E1` in seconds (`-jdgTimingA / 6000 - 1/60`, or `0` in AutoPlay).
    #[must_use]
    pub fn visual_offset_seconds(&self) -> f64 {
        if self.auto_play {
            0.0
        } else {
            -f64::from(self.judgment_timing_a) / TIMING_UNITS_PER_SECOND - 1.0 / TIMING_FRAME_RATE
        }
    }

    /// Play timing offset A (`jdgTimingA`) in 60 FPS frames (`-2.0..=+2.0`, or `0.0` in AutoPlay).
    /// Matches `chusanApp.exe:0xb55890`, which subtracts offset A from the 60 FPS chart clock.
    #[must_use]
    pub fn play_timing_offset_frames(&self) -> f32 {
        if self.auto_play {
            0.0
        } else {
            f32::from(self.judgment_timing_a) / HUNDREDTHS as f32
        }
    }

    /// Judge timing offset B (`jdgTimingB`) in 60 FPS frames (`-2.0..=+2.0`, or `0.0` in AutoPlay).
    /// Shifts judgment windows relative to visuals (`chusanApp.exe:0xb55890`).
    #[must_use]
    pub fn judge_timing_offset_frames(&self) -> f32 {
        if self.auto_play {
            0.0
        } else {
            f32::from(self.judgment_timing_b) / HUNDREDTHS as f32
        }
    }

    /// Ground judgment offset `U.I1` in seconds (`-(jdgTimingA + jdgTimingB) / 6000 - 1/60`, or `0` in AutoPlay).
    #[must_use]
    pub fn judge_offset_seconds(&self) -> f64 {
        if self.auto_play {
            0.0
        } else {
            -f64::from(self.judgment_timing_a) / TIMING_UNITS_PER_SECOND - f64::from(self.judgment_timing_b) / TIMING_UNITS_PER_SECOND - 1.0 / TIMING_FRAME_RATE
        }
    }

    /// Additional AIR judgment offset `U.dI` in seconds (`-jdgTimingAir / 6000`, or `0` in AutoPlay).
    #[must_use]
    pub fn air_judge_offset_seconds(&self) -> f64 {
        if self.auto_play {
            0.0
        } else {
            -f64::from(self.judgment_timing_air) / TIMING_UNITS_PER_SECOND
        }
    }

    /// Field wall normalized progress `U.M1` (`si()`, line 6014):
    /// `wall == 16 ? -0.02 : (15 - wall) / 15 * 0.8`.
    #[must_use]
    pub fn field_wall_progress(&self) -> f64 {
        self.field_wall_progress_with_max(field_wall::FULL_PROGRESS)
    }

    /// Field wall normalized progress scaled to a skin-specific full lane extent `full_progress`
    /// (`0.8` for UMIGURI's `Z = -3840`, `6960 / 6400 = 1.0875` for CHUNITHM's `Z = -6960`).
    #[must_use]
    pub fn field_wall_progress_with_max(&self, full_progress: f64) -> f64 {
        let wall = self.field_wall.min(field_wall::HIGHEST);
        if wall == field_wall::HIGHEST {
            field_wall::HIGHEST_PROGRESS
        } else {
            f64::from(field_wall::STEPS - wall) / field_wall::STEP_COUNT * full_progress
        }
    }

    /// Field darkness overlay opacity `U.P1 = 1.0 - fieldColor / 5.0` (line 10029).
    #[must_use]
    pub fn field_darkness(&self) -> f32 {
        1.0 - f32::from(self.field_color.min(field_brightness::BRIGHTEST)) / field_brightness::STEP_COUNT
    }

    /// Formats a timing offset (`-200..=200`) as `"-2.0"` .. `"+2.0"`.
    #[must_use]
    pub fn format_timing(raw: i16) -> String {
        let frames = f64::from(raw) / HUNDREDTHS;
        if raw > 0 {
            format!("+{frames:.1}")
        } else {
            format!("{frames:.1}")
        }
    }

    /// Serializes settings into `[Umiguri]` INI key-value lines.
    #[must_use]
    pub fn to_ini_section(&self) -> String {
        let mut out = String::from("[Umiguri]\n");
        let _ = writeln!(out, "SkinMode={}", self.skin_mode as i32);
        let _ = writeln!(out, "ChunithmDataDir={}", self.chunithm_data_directory);
        let _ = writeln!(out, "ScrollSpeed={}", self.scroll_speed);
        let _ = writeln!(out, "Mirror={}", i32::from(self.mirror));
        let _ = writeln!(out, "AutoPlay={}", i32::from(self.auto_play));
        let _ = writeln!(out, "JdgTimingA={}", self.judgment_timing_a);
        let _ = writeln!(out, "JdgTimingB={}", self.judgment_timing_b);
        let _ = writeln!(out, "JdgTimingAir={}", self.judgment_timing_air);
        let _ = writeln!(out, "VolGuide={}", self.volume_guide);
        let _ = writeln!(out, "VolTap={}", self.volume_tap);
        let _ = writeln!(out, "VolExTap={}", self.volume_extap);
        let _ = writeln!(out, "VolSlide={}", self.volume_slide);
        let _ = writeln!(out, "VolAir={}", self.volume_air);
        let _ = writeln!(out, "VolFlick={}", self.volume_flick);
        let _ = writeln!(out, "VolSkill={}", self.volume_skill);
        let _ = writeln!(out, "TapSeKind={}", self.tap_sound_effect_kind);
        let _ = writeln!(out, "PcSeBalance={}", i32::from(self.pc_sound_effect_balance));
        let _ = writeln!(out, "JudgeSeCond={}", self.judge_sound_effect_condition as i32);
        let _ = writeln!(out, "JudgePos={}", self.judge_position as i32);
        let _ = writeln!(out, "JudgeJcDetails={}", self.judge_jc_details as i32);
        let _ = writeln!(out, "JudgeJDetails={}", self.judge_j_details as i32);
        let _ = writeln!(out, "JudgeADetails={}", self.judge_a_details as i32);
        let _ = writeln!(out, "FieldLines={}", self.field_lines as i32);
        let _ = writeln!(out, "FieldColor={}", self.field_color);
        let _ = writeln!(out, "FieldWall={}", self.field_wall);
        let _ = writeln!(out, "FieldInfo={}", self.field_info as i32);
        let _ = writeln!(out, "FieldLineColor={}", self.field_line_color as i32);
        let _ = writeln!(out, "FieldBgTheme={}", self.field_background_theme as i32);
        let _ = writeln!(out, "Keymap={}", self.keymap);
        let _ = writeln!(out, "StageId={}", self.stage_id);
        let _ = writeln!(out, "FrameId={}", self.frame_id);
        let _ = writeln!(out, "NameplateId={}", self.nameplate_id);
        let _ = writeln!(out, "TrophyPrimaryId={}", self.trophy_primary_id);
        let _ = writeln!(out, "TrophySecondaryId={}", self.trophy_secondary_id);
        let _ = writeln!(out, "CharacterId={}", self.character_id);
        let _ = writeln!(out, "SkillId={}", self.skill_id);
        let _ = writeln!(out, "PlayerTeam={}", self.player_team);
        let _ = writeln!(out, "PlayerName={}", self.player_name);
        let _ = writeln!(out, "PlayerLevel={}", self.player_level);
        let _ = writeln!(out, "PlayerRatingX100={}", self.player_rating_x100);
        let _ = writeln!(out, "PlayerOverPowerX100={}", self.player_overpower_x100);
        let _ = writeln!(out, "PlayerOverPowerPctX100={}", self.player_overpower_percent_x100);
        let _ = writeln!(out, "AcroVfxEnabled={}", i32::from(self.acroarts_effect_enabled));
        let _ = writeln!(out, "ShowAvatar={}", i32::from(self.show_avatar));
        let _ = writeln!(out, "ShowResultOverlay={}", i32::from(self.show_result_overlay));
        let _ = writeln!(out, "SkipEntryAnim={}", i32::from(self.skip_entry_animation));
        let _ = writeln!(out, "ChunithmFps={}", self.chunithm_fps.as_u32());
        let _ = writeln!(out, "FieldWallId={}", self.field_wall_id);
        let _ = writeln!(out, "ExTapEffectOff={}", i32::from(self.extap_effect_off));
        let _ = writeln!(out, "SmallFieldCounter={}", i32::from(self.small_field_counter));
        let _ = writeln!(out, "BgaMovieEnabled={}", i32::from(self.bga_movie_enabled));
        let _ = writeln!(out, "GaugeSetId={}", self.gauge_set_id);
        let _ = writeln!(out, "AvatarWearId={}", self.avatar_wear_id);
        let _ = writeln!(out, "AvatarHeadId={}", self.avatar_head_id);
        let _ = writeln!(out, "AvatarFaceId={}", self.avatar_face_id);
        let _ = writeln!(out, "AvatarSkinId={}", self.avatar_skin_id);
        let _ = writeln!(out, "AvatarItemId={}", self.avatar_item_id);
        let _ = writeln!(out, "AvatarFrontId={}", self.avatar_front_id);
        let _ = writeln!(out, "AvatarBackId={}", self.avatar_back_id);
        let _ = writeln!(out, "ResultPage={}", self.result_page);
        out
    }

    /// Parses settings from a key-lookup closure (e.g. from `[Umiguri]` section in Margrete's INI).
    #[must_use]
    pub fn parse_from<'a, F>(get: F) -> Self
    where
        F: Fn(&str) -> Option<&'a str>,
    {
        let defaults = Self::default();
        let integer = |key: &str, fallback: i32| get(key).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(fallback);
        let flag = |key: &str, fallback: bool| integer(key, i32::from(fallback)) != 0;
        let volume = |key: &str, fallback: u8| integer(key, i32::from(fallback)).clamp(0, highest::VOLUME) as u8;
        let text_or = |key: &str, fallback: &str| {
            get(key)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map_or_else(|| fallback.to_owned(), str::to_owned)
        };
        let timing = |key: &str, fallback: i16| {
            let clamped = integer(key, i32::from(fallback)).clamp(i32::from(TIMING_OFFSET_MIN), i32::from(TIMING_OFFSET_MAX));
            ((clamped / i32::from(TIMING_OFFSET_STEP)) * i32::from(TIMING_OFFSET_STEP)) as i16
        };
        let keymap = get("Keymap")
            .map(str::trim)
            .filter(|s| s.chars().count() == KEYMAP_LENGTH)
            .map_or_else(|| defaults.keymap.clone(), str::to_owned);
        Self {
            skin_mode: SkinMode::from_code(integer("SkinMode", defaults.skin_mode as i32)),
            chunithm_data_directory: get("ChunithmDataDir")
                .map(str::trim)
                .map_or_else(|| defaults.chunithm_data_directory.clone(), str::to_owned),
            scroll_speed: Self::clamp_scroll_speed(integer("ScrollSpeed", i32::from(defaults.scroll_speed)).max(0) as u16),
            mirror: flag("Mirror", defaults.mirror),
            auto_play: flag("AutoPlay", defaults.auto_play),
            judgment_timing_a: timing("JdgTimingA", defaults.judgment_timing_a),
            judgment_timing_b: timing("JdgTimingB", defaults.judgment_timing_b),
            judgment_timing_air: timing("JdgTimingAir", defaults.judgment_timing_air),
            volume_guide: volume("VolGuide", defaults.volume_guide),
            volume_tap: volume("VolTap", defaults.volume_tap),
            volume_extap: volume("VolExTap", defaults.volume_extap),
            volume_slide: volume("VolSlide", defaults.volume_slide),
            volume_air: volume("VolAir", defaults.volume_air),
            volume_flick: volume("VolFlick", defaults.volume_flick),
            volume_skill: volume("VolSkill", defaults.volume_skill),
            tap_sound_effect_kind: integer("TapSeKind", i32::from(defaults.tap_sound_effect_kind)).clamp(0, highest::TAP_SOUND_EFFECT) as u8,
            pc_sound_effect_balance: flag("PcSeBalance", defaults.pc_sound_effect_balance),
            judge_sound_effect_condition: JudgeSoundEffectCondition::from_code(integer("JudgeSeCond", defaults.judge_sound_effect_condition as i32)),
            judge_position: JudgePosition::from_code(integer("JudgePos", defaults.judge_position as i32)),
            judge_jc_details: JudgeDetail::from_code(integer("JudgeJcDetails", defaults.judge_jc_details as i32)),
            judge_j_details: JudgeDetail::from_code(integer("JudgeJDetails", defaults.judge_j_details as i32)),
            judge_a_details: JudgeDetail::from_code(integer("JudgeADetails", defaults.judge_a_details as i32)),
            field_lines: FieldLines::from_code(integer("FieldLines", defaults.field_lines as i32)),
            field_color: integer("FieldColor", i32::from(defaults.field_color)).clamp(0, highest::FIELD_COLOR) as u8,
            field_wall: integer("FieldWall", i32::from(defaults.field_wall)).clamp(0, highest::FIELD_WALL) as u8,
            field_info: FieldInfo::from_code(integer("FieldInfo", defaults.field_info as i32)),
            field_line_color: FieldLineColor::from_code(integer("FieldLineColor", defaults.field_line_color as i32)),
            field_background_theme: FieldBackgroundTheme::from_code(integer("FieldBgTheme", defaults.field_background_theme as i32)),
            keymap,
            stage_id: text_or("StageId", &defaults.stage_id),
            frame_id: text_or("FrameId", &defaults.frame_id),
            nameplate_id: text_or("NameplateId", &defaults.nameplate_id),
            trophy_primary_id: get("TrophyPrimaryId")
                .map(str::trim)
                .map_or_else(|| defaults.trophy_primary_id.clone(), str::to_owned),
            trophy_secondary_id: get("TrophySecondaryId")
                .map(str::trim)
                .map_or_else(|| defaults.trophy_secondary_id.clone(), str::to_owned),
            character_id: text_or("CharacterId", &defaults.character_id),
            skill_id: text_or("SkillId", &defaults.skill_id),
            player_team: get("PlayerTeam").map(str::trim).map_or_else(|| defaults.player_team.clone(), str::to_owned),
            player_name: text_or("PlayerName", &defaults.player_name),
            player_level: integer("PlayerLevel", i32::from(defaults.player_level)).clamp(1, highest::PLAYER_LEVEL) as u16,
            player_rating_x100: integer("PlayerRatingX100", i32::from(defaults.player_rating_x100)).clamp(0, highest::PLAYER_RATING) as u16,
            player_overpower_x100: get("PlayerOverPowerX100")
                .and_then(|v| v.trim().parse::<u32>().ok())
                .unwrap_or(defaults.player_overpower_x100)
                .min(highest::PLAYER_OVERPOWER),
            player_overpower_percent_x100: integer("PlayerOverPowerPctX100", i32::from(defaults.player_overpower_percent_x100))
                .clamp(0, highest::PLAYER_OVERPOWER_PERCENT) as u16,
            acroarts_effect_enabled: flag("AcroVfxEnabled", defaults.acroarts_effect_enabled),
            show_avatar: flag("ShowAvatar", defaults.show_avatar),
            show_result_overlay: flag("ShowResultOverlay", defaults.show_result_overlay),
            skip_entry_animation: flag("SkipEntryAnim", defaults.skip_entry_animation),
            chunithm_fps: ChunithmFps::from_code(integer("ChunithmFps", defaults.chunithm_fps as i32)),
            field_wall_id: text_or("FieldWallId", &defaults.field_wall_id),
            extap_effect_off: flag("ExTapEffectOff", defaults.extap_effect_off),
            small_field_counter: flag("SmallFieldCounter", defaults.small_field_counter),
            bga_movie_enabled: flag("BgaMovieEnabled", defaults.bga_movie_enabled),
            gauge_set_id: integer("GaugeSetId", defaults.gauge_set_id as i32).max(0) as u32,
            avatar_wear_id: get("AvatarWearId").map_or("", str::trim).to_owned(),
            avatar_head_id: get("AvatarHeadId").map_or("", str::trim).to_owned(),
            avatar_face_id: get("AvatarFaceId").map_or("", str::trim).to_owned(),
            avatar_skin_id: get("AvatarSkinId").map_or("", str::trim).to_owned(),
            avatar_item_id: get("AvatarItemId").map_or("", str::trim).to_owned(),
            avatar_front_id: get("AvatarFrontId").map_or("", str::trim).to_owned(),
            avatar_back_id: get("AvatarBackId").map_or("", str::trim).to_owned(),
            result_page: integer("ResultPage", i32::from(defaults.result_page)).clamp(0, highest::RESULT_PAGE) as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_speed_divisor_matches_umiguri_formula() {
        let mut s = PlaySettings { scroll_speed: 100, ..PlaySettings::default() };
        assert!((s.high_speed_divisor() - 7.0).abs() < 1e-9);
        s.scroll_speed = 700;
        assert!((s.high_speed_divisor() - 1.0).abs() < 1e-9);
        s.scroll_speed = 1000;
        assert!((s.high_speed_divisor() - 0.7).abs() < 1e-9);
        s.scroll_speed = SCROLL_SPEED_SONIC;
        assert!((s.high_speed_divisor() - 7.0 / 110.0).abs() < 1e-9);
    }

    #[test]
    fn field_wall_progress_matches_umiguri_si() {
        let mut s = PlaySettings { field_wall: 0, ..PlaySettings::default() };
        assert!((s.field_wall_progress() - 0.8).abs() < 1e-9);
        assert!((s.field_wall_progress_with_max(6960.0 / 6400.0) - 1.0875).abs() < 1e-9);
        s.field_wall = 15;
        assert!((s.field_wall_progress() - 0.0).abs() < 1e-9);
        assert!((s.field_wall_progress_with_max(6960.0 / 6400.0) - 0.0).abs() < 1e-9);
        s.field_wall = 16;
        assert!((s.field_wall_progress() - (-0.02)).abs() < 1e-9);
        assert!((s.field_wall_progress_with_max(6960.0 / 6400.0) - (-0.02)).abs() < 1e-9);
    }

    #[test]
    fn ini_round_trip_preserves_all_fields() {
        let original = PlaySettings {
            skin_mode: SkinMode::ChunithmData,
            chunithm_data_directory: "/opt/chunithm".to_owned(),
            scroll_speed: SCROLL_SPEED_SONIC,
            mirror: true,
            auto_play: false,
            judgment_timing_a: -50,
            judgment_timing_b: 120,
            judgment_timing_air: -10,
            volume_guide: 8,
            volume_tap: 9,
            volume_extap: 7,
            volume_slide: 6,
            volume_air: 4,
            volume_flick: 3,
            volume_skill: 7,
            tap_sound_effect_kind: 8,
            pc_sound_effect_balance: true,
            judge_sound_effect_condition: JudgeSoundEffectCondition::BelowAttack,
            judge_position: JudgePosition::Top,
            judge_jc_details: JudgeDetail::AllDetails,
            judge_j_details: JudgeDetail::FastLateOnly,
            judge_a_details: JudgeDetail::Off,
            field_lines: FieldLines::Division16,
            field_color: 2,
            field_wall: 9,
            field_info: FieldInfo::BorderSSS,
            field_line_color: FieldLineColor::Skyblue,
            field_background_theme: FieldBackgroundTheme::Blue,
            keymap: DEFAULT_KEYMAP.to_owned(),
            stage_id: "stage000012".to_owned(),
            frame_id: "frame00000004".to_owned(),
            nameplate_id: "namePlate00030007".to_owned(),
            trophy_primary_id: "trophy009715".to_owned(),
            trophy_secondary_id: "trophy010510".to_owned(),
            character_id: "chara000000".to_owned(),
            skill_id: "brave".to_owned(),
            player_team: "TestTeam".to_owned(),
            player_name: "Alice".to_owned(),
            player_level: 99,
            player_rating_x100: 1650,
            player_overpower_x100: 123_456,
            player_overpower_percent_x100: 8750,
            acroarts_effect_enabled: false,
            show_avatar: false,
            show_result_overlay: false,
            skip_entry_animation: true,
            chunithm_fps: ChunithmFps::Fps60,
            field_wall_id: "ddsFieldWall0002".to_owned(),
            extap_effect_off: true,
            small_field_counter: true,
            bga_movie_enabled: true,
            gauge_set_id: 34,
            avatar_wear_id: "avatarAccessory02100001".to_owned(),
            avatar_head_id: "avatarAccessory02200001".to_owned(),
            avatar_face_id: "avatarAccessory02300001".to_owned(),
            avatar_skin_id: "avatarAccessory02400001".to_owned(),
            avatar_item_id: "avatarAccessory02500001".to_owned(),
            avatar_front_id: "avatarAccessory02600001".to_owned(),
            avatar_back_id: "avatarAccessory02700001".to_owned(),
            result_page: 2,
        };
        let ini = original.to_ini_section();
        let parsed = PlaySettings::parse_from(|key| {
            ini.lines().find_map(|line| {
                let (k, v) = line.split_once('=')?;
                (k.trim() == key).then_some(v)
            })
        });
        assert_eq!(parsed, original);
    }
}
