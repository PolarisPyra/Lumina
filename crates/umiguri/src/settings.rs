//! UMIGURI in-game settings matching `tables/settingTable.krtbl` and `ye.On.ae`.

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
    Div2 = 1,
    Div4 = 2,
    Div8 = 3,
    Div16 = 4,
}

impl FieldLines {
    /// All choices in UMIGURI menu order.
    pub const ALL: [Self; 5] = [Self::Off, Self::Div2, Self::Div4, Self::Div8, Self::Div16];

    /// Converts from UMIGURI's numeric table value.
    #[must_use]
    pub const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Off,
            2 => Self::Div4,
            3 => Self::Div8,
            4 => Self::Div16,
            _ => Self::Div2,
        }
    }

    /// Number of divisions across the 16-lane field, or `0` when off.
    #[must_use]
    pub const fn divisions(self) -> usize {
        match self {
            Self::Off => 0,
            Self::Div2 => 2,
            Self::Div4 => 4,
            Self::Div8 => 8,
            Self::Div16 => 16,
        }
    }

    /// Half-width of each divider line in world units (`J.Uo`).
    #[must_use]
    pub const fn half_width(self) -> f64 {
        match self {
            Self::Off => 0.0,
            Self::Div2 | Self::Div4 => 2.0,
            Self::Div8 => 1.75,
            Self::Div16 => 1.25,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Div2 => "2 Div",
            Self::Div4 => "4 Div",
            Self::Div8 => "8 Div",
            Self::Div16 => "16 Div",
        }
    }

    /// Cycles to the next option.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Div2,
            Self::Div2 => Self::Div4,
            Self::Div4 => Self::Div8,
            Self::Div8 => Self::Div16,
            Self::Div16 => Self::Off,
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
            Self::BorderS => Some(("S BORDER", 975_000)),
            Self::BorderSPlus => Some(("S+ BORDER", 990_000)),
            Self::BorderSS => Some(("SS BORDER", 1_000_000)),
            Self::BorderSSPlus => Some(("SS+ BORDER", 1_005_000)),
            Self::BorderSSS => Some(("SSS BORDER", 1_007_500)),
            Self::BorderSSSPlus => Some(("SSS+ BORDER", 1_009_000)),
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
pub enum JudgePos {
    #[default]
    Bottom = 0,
    Middle = 1,
    Top = 2,
    Sky = 3,
}

impl JudgePos {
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
            Self::Bottom => -30.0,
            Self::Middle => -450.0,
            Self::Top => -860.0,
            Self::Sky => -1500.0,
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
pub enum JudgeSeCond {
    #[default]
    Off = 0,
    BelowMiss = 1,
    BelowAttack = 2,
    BelowJustice = 3,
}

impl JudgeSeCond {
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
pub enum FieldBgTheme {
    /// Default UMIGURI surface (`Next` for standard difficulties, `Dark` for World's End).
    #[default]
    Auto = 0,
    Next = 1,
    Blue = 2,
    Dark = 3,
}

impl FieldBgTheme {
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
pub const TAP_SE_LABELS: [&str; 10] = [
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
pub struct UmiguriSettings {
    /// Active visual skin (`Umiguri` default, or `ChunithmData` loaded from `chunithm_data_dir`).
    pub skin_mode: SkinMode,
    /// Path to a local CHUNITHM game folder (e.g. `<root>` or `<root>/App/data`).
    pub chunithm_data_dir: String,
    /// Hi-speed in hundredths (`100..=1600` in 25 steps, or `2000` for Sonic).
    pub scroll_speed: u16,
    /// Horizontal mirror of lanes and directional notes (`mirror`).
    pub mirror: bool,
    /// Automatic perfect play (`autoPlay`).
    pub auto_play: bool,
    /// Timing offset A (`jdgTimingA`): shifts visual notes + judgment together (`-200..=200`, step 10).
    pub jdg_timing_a: i16,
    /// Timing offset B (`jdgTimingB`): shifts judgment only relative to visual notes (`-200..=200`, step 10).
    pub jdg_timing_b: i16,
    /// Air timing offset (`jdgTimingAir`): shifts AIR judgment only (`-200..=200`, step 10).
    pub jdg_timing_air: i16,
    /// Guide sound volume (`volGuide`, `0..=10`).
    pub vol_guide: u8,
    /// Tap SE volume (`volTap`, `0..=10`).
    pub vol_tap: u8,
    /// ExTap SE volume (`volExTap`, `0..=10`).
    pub vol_extap: u8,
    /// Slide SE volume (`volSlide`, `0..=10`).
    pub vol_slide: u8,
    /// Air SE volume (`volAir`, `0..=10`).
    pub vol_air: u8,
    /// Flick SE volume (`volFlick`, `0..=10`).
    pub vol_flick: u8,
    /// Skill activation SE volume (`PlayOptionSkillSoundTableRecord`, `0..=10`).
    pub vol_skill: u8,
    /// CHUNITHM Tap SE instrument selector (`PlayOptionJudgeSeTapTableRecord`, `0..=9` = A..=J).
    pub tap_se_kind: u8,
    /// Level the CHUNITHM cues by perceived loudness for desktop listening instead of the arcade mix.
    pub pc_se_balance: bool,
    /// Judgment alert SE condition (`jTimingSeCond`).
    pub judge_se_cond: JudgeSeCond,
    /// Judgment popup position (`judgeAnsPos`).
    pub judge_pos: JudgePos,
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
    pub field_bg_theme: FieldBgTheme,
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
    pub player_overpower_pct_x100: u16,
    /// Enable authentic AcroArts gameplay hit/hold VFX (`CHU_EF_*.afb`).
    pub acro_vfx_enabled: bool,
    /// Show the CHUNITHM Penguin Avatar layer (`L_Playing_Avatar`) in the gameplay HUD.
    pub show_avatar: bool,
    /// Show the post-song Result Screen overlay (rank, AJ/FC badge, judgment breakdown) when playback completes.
    pub show_result_overlay: bool,
    /// Skip the pre-chart CHUNITHM skill cut-in and `ARE YOU READY?` entry animation.
    pub skip_entry_anim: bool,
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

impl Default for UmiguriSettings {
    fn default() -> Self {
        Self {
            skin_mode: SkinMode::Umiguri,
            chunithm_data_dir: String::new(),
            scroll_speed: 700,
            mirror: false,
            auto_play: true,
            jdg_timing_a: 0,
            jdg_timing_b: 0,
            jdg_timing_air: 0,
            vol_guide: 5,
            vol_tap: 5,
            vol_extap: 5,
            vol_slide: 5,
            vol_air: 5,
            vol_flick: 5,
            vol_skill: 5,
            tap_se_kind: 0,
            pc_se_balance: true,
            judge_se_cond: JudgeSeCond::Off,
            judge_pos: JudgePos::Bottom,
            judge_jc_details: JudgeDetail::Standard,
            judge_j_details: JudgeDetail::AllDetails,
            judge_a_details: JudgeDetail::AllDetails,
            field_lines: FieldLines::Div4,
            field_color: 4,
            field_wall: 0,
            field_info: FieldInfo::Combo,
            field_line_color: FieldLineColor::Auto,
            field_bg_theme: FieldBgTheme::Auto,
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
            player_level: 71,
            player_rating_x100: 989,
            player_overpower_x100: 0,
            player_overpower_pct_x100: 0,
            acro_vfx_enabled: true,
            show_avatar: true,
            show_result_overlay: true,
            skip_entry_anim: false,
            chunithm_fps: ChunithmFps::Fps120,
            field_wall_id: "ddsFieldWall0001".to_owned(),
            extap_effect_off: false,
            small_field_counter: false,
            bga_movie_enabled: false,
            gauge_set_id: 32,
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

impl UmiguriSettings {
    /// Human-readable label for the selected CHUNITHM Tap SE instrument (`A (Default)`..`J (Ongeki)`).
    #[must_use]
    pub const fn tap_se_label(&self) -> &'static str {
        let idx = if (self.tap_se_kind as usize) < TAP_SE_LABELS.len() {
            self.tap_se_kind as usize
        } else {
            0
        };
        TAP_SE_LABELS[idx]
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
        f64::from(self.scroll_speed) / 100.0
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

    /// Steps scroll speed by `delta` notches (`-1` or `+1`): through the game's
    /// `PlayOptionSpeedTableRecord.bin` rows in CHUNITHM mode, else through UMIGURI's `_list1` table.
    pub fn step_scroll_speed(&mut self, delta: i32) {
        if self.skin_mode == SkinMode::ChunithmData
            && let Some(pack) = crate::chunithm_fs::get_or_load_pack(&self.chunithm_data_dir)
            && let Some(next) = pack.db.step_play_option_speed(self.scroll_speed, delta)
        {
            self.scroll_speed = next;
            return;
        }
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
    pub fn hi_speed_divisor(&self) -> f64 {
        let t1 = self.scroll_speed_f64().clamp(1.0, 20.0);
        if t1 <= 10.0 {
            7.0 / t1
        } else {
            7.0 / ((t1 - 10.0) * (t1 - 10.0) + 10.0)
        }
    }

    /// Visual offset `U.E1` in seconds (`-jdgTimingA / 6000 - 1/60`, or `0` in AutoPlay).
    #[must_use]
    pub fn visual_offset_secs(&self) -> f64 {
        if self.auto_play {
            0.0
        } else {
            -f64::from(self.jdg_timing_a) / 6000.0 - 1.0 / 60.0
        }
    }

    /// Ground judgment offset `U.I1` in seconds (`-(jdgTimingA + jdgTimingB) / 6000 - 1/60`, or `0` in AutoPlay).
    #[must_use]
    pub fn judge_offset_secs(&self) -> f64 {
        if self.auto_play {
            0.0
        } else {
            -f64::from(self.jdg_timing_a) / 6000.0 - f64::from(self.jdg_timing_b) / 6000.0 - 1.0 / 60.0
        }
    }

    /// Additional AIR judgment offset `U.dI` in seconds (`-jdgTimingAir / 6000`, or `0` in AutoPlay).
    #[must_use]
    pub fn air_judge_offset_secs(&self) -> f64 {
        if self.auto_play {
            0.0
        } else {
            -f64::from(self.jdg_timing_air) / 6000.0
        }
    }

    /// Field wall normalized progress `U.M1` (`si()`, line 6014):
    /// `wall == 16 ? -0.02 : (15 - wall) / 15 * 0.8`.
    #[must_use]
    pub fn field_wall_progress(&self) -> f64 {
        self.field_wall_progress_with_max(0.8)
    }

    /// Field wall normalized progress scaled to a skin-specific full lane extent `full_pg`
    /// (`0.8` for UMIGURI's `Z = -3840`, `6960 / 6400 = 1.0875` for CHUNITHM's `Z = -6960`).
    #[must_use]
    pub fn field_wall_progress_with_max(&self, full_pg: f64) -> f64 {
        let wall = self.field_wall.min(16);
        if wall == 16 {
            -0.02
        } else {
            f64::from(15 - wall) / 15.0 * full_pg
        }
    }

    /// Field darkness overlay opacity `U.P1 = 1.0 - fieldColor / 5.0` (line 10029).
    #[must_use]
    pub fn field_darkness(&self) -> f32 {
        1.0 - f32::from(self.field_color.min(5)) / 5.0
    }

    /// Formats a timing offset (`-200..=200`) as `"-2.0"` .. `"+2.0"`.
    #[must_use]
    pub fn format_timing(raw: i16) -> String {
        let frames = f64::from(raw) / 100.0;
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
        let _ = writeln!(out, "ChunithmDataDir={}", self.chunithm_data_dir);
        let _ = writeln!(out, "ScrollSpeed={}", self.scroll_speed);
        let _ = writeln!(out, "Mirror={}", i32::from(self.mirror));
        let _ = writeln!(out, "AutoPlay={}", i32::from(self.auto_play));
        let _ = writeln!(out, "JdgTimingA={}", self.jdg_timing_a);
        let _ = writeln!(out, "JdgTimingB={}", self.jdg_timing_b);
        let _ = writeln!(out, "JdgTimingAir={}", self.jdg_timing_air);
        let _ = writeln!(out, "VolGuide={}", self.vol_guide);
        let _ = writeln!(out, "VolTap={}", self.vol_tap);
        let _ = writeln!(out, "VolExTap={}", self.vol_extap);
        let _ = writeln!(out, "VolSlide={}", self.vol_slide);
        let _ = writeln!(out, "VolAir={}", self.vol_air);
        let _ = writeln!(out, "VolFlick={}", self.vol_flick);
        let _ = writeln!(out, "VolSkill={}", self.vol_skill);
        let _ = writeln!(out, "TapSeKind={}", self.tap_se_kind);
        let _ = writeln!(out, "PcSeBalance={}", i32::from(self.pc_se_balance));
        let _ = writeln!(out, "JudgeSeCond={}", self.judge_se_cond as i32);
        let _ = writeln!(out, "JudgePos={}", self.judge_pos as i32);
        let _ = writeln!(out, "JudgeJcDetails={}", self.judge_jc_details as i32);
        let _ = writeln!(out, "JudgeJDetails={}", self.judge_j_details as i32);
        let _ = writeln!(out, "JudgeADetails={}", self.judge_a_details as i32);
        let _ = writeln!(out, "FieldLines={}", self.field_lines as i32);
        let _ = writeln!(out, "FieldColor={}", self.field_color);
        let _ = writeln!(out, "FieldWall={}", self.field_wall);
        let _ = writeln!(out, "FieldInfo={}", self.field_info as i32);
        let _ = writeln!(out, "FieldLineColor={}", self.field_line_color as i32);
        let _ = writeln!(out, "FieldBgTheme={}", self.field_bg_theme as i32);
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
        let _ = writeln!(out, "PlayerOverPowerPctX100={}", self.player_overpower_pct_x100);
        let _ = writeln!(out, "AcroVfxEnabled={}", i32::from(self.acro_vfx_enabled));
        let _ = writeln!(out, "ShowAvatar={}", i32::from(self.show_avatar));
        let _ = writeln!(out, "ShowResultOverlay={}", i32::from(self.show_result_overlay));
        let _ = writeln!(out, "SkipEntryAnim={}", i32::from(self.skip_entry_anim));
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
        let int = |key: &str, def: i32| get(key).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(def);
        let flag = |key: &str, def: bool| int(key, i32::from(def)) != 0;
        let vol = |key: &str, def: u8| int(key, i32::from(def)).clamp(0, 10) as u8;
        let str_or = |key: &str, def: &str| {
            get(key)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map_or_else(|| def.to_owned(), str::to_owned)
        };
        let timing = |key: &str, def: i16| {
            let clamped = int(key, i32::from(def)).clamp(i32::from(TIMING_OFFSET_MIN), i32::from(TIMING_OFFSET_MAX));
            ((clamped / i32::from(TIMING_OFFSET_STEP)) * i32::from(TIMING_OFFSET_STEP)) as i16
        };
        let keymap = get("Keymap")
            .map(str::trim)
            .filter(|s| s.chars().count() == 38)
            .map_or_else(|| defaults.keymap.clone(), str::to_owned);
        Self {
            skin_mode: SkinMode::from_code(int("SkinMode", defaults.skin_mode as i32)),
            chunithm_data_dir: get("ChunithmDataDir")
                .map(str::trim)
                .map_or_else(|| defaults.chunithm_data_dir.clone(), str::to_owned),
            scroll_speed: Self::clamp_scroll_speed(int("ScrollSpeed", i32::from(defaults.scroll_speed)).max(0) as u16),
            mirror: flag("Mirror", defaults.mirror),
            auto_play: flag("AutoPlay", defaults.auto_play),
            jdg_timing_a: timing("JdgTimingA", defaults.jdg_timing_a),
            jdg_timing_b: timing("JdgTimingB", defaults.jdg_timing_b),
            jdg_timing_air: timing("JdgTimingAir", defaults.jdg_timing_air),
            vol_guide: vol("VolGuide", defaults.vol_guide),
            vol_tap: vol("VolTap", defaults.vol_tap),
            vol_extap: vol("VolExTap", defaults.vol_extap),
            vol_slide: vol("VolSlide", defaults.vol_slide),
            vol_air: vol("VolAir", defaults.vol_air),
            vol_flick: vol("VolFlick", defaults.vol_flick),
            vol_skill: vol("VolSkill", defaults.vol_skill),
            tap_se_kind: int("TapSeKind", i32::from(defaults.tap_se_kind)).clamp(0, 9) as u8,
            pc_se_balance: flag("PcSeBalance", defaults.pc_se_balance),
            judge_se_cond: JudgeSeCond::from_code(int("JudgeSeCond", defaults.judge_se_cond as i32)),
            judge_pos: JudgePos::from_code(int("JudgePos", defaults.judge_pos as i32)),
            judge_jc_details: JudgeDetail::from_code(int("JudgeJcDetails", defaults.judge_jc_details as i32)),
            judge_j_details: JudgeDetail::from_code(int("JudgeJDetails", defaults.judge_j_details as i32)),
            judge_a_details: JudgeDetail::from_code(int("JudgeADetails", defaults.judge_a_details as i32)),
            field_lines: FieldLines::from_code(int("FieldLines", defaults.field_lines as i32)),
            field_color: int("FieldColor", i32::from(defaults.field_color)).clamp(0, 5) as u8,
            field_wall: int("FieldWall", i32::from(defaults.field_wall)).clamp(0, 16) as u8,
            field_info: FieldInfo::from_code(int("FieldInfo", defaults.field_info as i32)),
            field_line_color: FieldLineColor::from_code(int("FieldLineColor", defaults.field_line_color as i32)),
            field_bg_theme: FieldBgTheme::from_code(int("FieldBgTheme", defaults.field_bg_theme as i32)),
            keymap,
            stage_id: str_or("StageId", &defaults.stage_id),
            frame_id: str_or("FrameId", &defaults.frame_id),
            nameplate_id: str_or("NameplateId", &defaults.nameplate_id),
            trophy_primary_id: get("TrophyPrimaryId")
                .map(str::trim)
                .map_or_else(|| defaults.trophy_primary_id.clone(), str::to_owned),
            trophy_secondary_id: get("TrophySecondaryId")
                .map(str::trim)
                .map_or_else(|| defaults.trophy_secondary_id.clone(), str::to_owned),
            character_id: str_or("CharacterId", &defaults.character_id),
            skill_id: str_or("SkillId", &defaults.skill_id),
            player_team: get("PlayerTeam").map(str::trim).map_or_else(|| defaults.player_team.clone(), str::to_owned),
            player_name: str_or("PlayerName", &defaults.player_name),
            player_level: int("PlayerLevel", i32::from(defaults.player_level)).clamp(1, 999) as u16,
            player_rating_x100: int("PlayerRatingX100", i32::from(defaults.player_rating_x100)).clamp(0, 2500) as u16,
            player_overpower_x100: get("PlayerOverPowerX100")
                .and_then(|v| v.trim().parse::<u32>().ok())
                .unwrap_or(defaults.player_overpower_x100)
                .min(99_999_999),
            player_overpower_pct_x100: int("PlayerOverPowerPctX100", i32::from(defaults.player_overpower_pct_x100))
                .clamp(0, 10_000) as u16,
            acro_vfx_enabled: flag("AcroVfxEnabled", defaults.acro_vfx_enabled),
            show_avatar: flag("ShowAvatar", defaults.show_avatar),
            show_result_overlay: flag("ShowResultOverlay", defaults.show_result_overlay),
            skip_entry_anim: flag("SkipEntryAnim", defaults.skip_entry_anim),
            chunithm_fps: ChunithmFps::from_code(int("ChunithmFps", defaults.chunithm_fps as i32)),
            field_wall_id: str_or("FieldWallId", &defaults.field_wall_id),
            extap_effect_off: flag("ExTapEffectOff", defaults.extap_effect_off),
            small_field_counter: flag("SmallFieldCounter", defaults.small_field_counter),
            bga_movie_enabled: flag("BgaMovieEnabled", defaults.bga_movie_enabled),
            gauge_set_id: int("GaugeSetId", defaults.gauge_set_id as i32).max(0) as u32,
            avatar_wear_id: get("AvatarWearId").map_or("", str::trim).to_owned(),
            avatar_head_id: get("AvatarHeadId").map_or("", str::trim).to_owned(),
            avatar_face_id: get("AvatarFaceId").map_or("", str::trim).to_owned(),
            avatar_skin_id: get("AvatarSkinId").map_or("", str::trim).to_owned(),
            avatar_item_id: get("AvatarItemId").map_or("", str::trim).to_owned(),
            avatar_front_id: get("AvatarFrontId").map_or("", str::trim).to_owned(),
            avatar_back_id: get("AvatarBackId").map_or("", str::trim).to_owned(),
            result_page: int("ResultPage", i32::from(defaults.result_page)).clamp(0, 2) as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hi_speed_divisor_matches_umiguri_formula() {
        let mut s = UmiguriSettings { scroll_speed: 100, ..UmiguriSettings::default() };
        assert!((s.hi_speed_divisor() - 7.0).abs() < 1e-9);
        s.scroll_speed = 700;
        assert!((s.hi_speed_divisor() - 1.0).abs() < 1e-9);
        s.scroll_speed = 1000;
        assert!((s.hi_speed_divisor() - 0.7).abs() < 1e-9);
        s.scroll_speed = SCROLL_SPEED_SONIC;
        assert!((s.hi_speed_divisor() - 7.0 / 110.0).abs() < 1e-9);
    }

    #[test]
    fn field_wall_progress_matches_umiguri_si() {
        let mut s = UmiguriSettings { field_wall: 0, ..UmiguriSettings::default() };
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
        let orig = UmiguriSettings {
            skin_mode: SkinMode::ChunithmData,
            chunithm_data_dir: "/opt/chunithm".to_owned(),
            scroll_speed: SCROLL_SPEED_SONIC,
            mirror: true,
            auto_play: false,
            jdg_timing_a: -50,
            jdg_timing_b: 120,
            jdg_timing_air: -10,
            vol_guide: 8,
            vol_tap: 9,
            vol_extap: 7,
            vol_slide: 6,
            vol_air: 4,
            vol_flick: 3,
            vol_skill: 7,
            tap_se_kind: 8,
            pc_se_balance: false,
            judge_se_cond: JudgeSeCond::BelowAttack,
            judge_pos: JudgePos::Top,
            judge_jc_details: JudgeDetail::AllDetails,
            judge_j_details: JudgeDetail::FastLateOnly,
            judge_a_details: JudgeDetail::Off,
            field_lines: FieldLines::Div16,
            field_color: 2,
            field_wall: 9,
            field_info: FieldInfo::BorderSSS,
            field_line_color: FieldLineColor::Skyblue,
            field_bg_theme: FieldBgTheme::Blue,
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
            player_overpower_pct_x100: 8750,
            acro_vfx_enabled: false,
            show_avatar: false,
            show_result_overlay: false,
            skip_entry_anim: true,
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
        let ini = orig.to_ini_section();
        let parsed = UmiguriSettings::parse_from(|key| {
            ini.lines().find_map(|line| {
                let (k, v) = line.split_once('=')?;
                (k.trim() == key).then_some(v)
            })
        });
        assert_eq!(parsed, orig);
    }
}
