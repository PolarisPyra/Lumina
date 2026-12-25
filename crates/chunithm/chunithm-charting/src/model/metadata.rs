//! Chart properties (the Basic Info pane), stored in the `meta` block.

// Rust guideline compliant 2026-10-09

/// Chart difficulty.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Difficulty {
    /// BASIC.
    Basic,
    /// ADVANCED.
    Advanced,
    /// EXPERT.
    Expert,
    /// MASTER.
    #[default]
    Master,
    /// WORLD'S END.
    WorldsEnd,
    /// ULTIMA.
    Ultima,
}

impl Difficulty {
    /// Every difficulty in on-disk order.
    pub const ALL: [Self; 6] = [Self::Basic, Self::Advanced, Self::Expert, Self::Master, Self::WorldsEnd, Self::Ultima];

    /// The on-disk integer (`diff` / `@DIFF`).
    #[must_use]
    pub fn to_raw(self) -> i32 {
        Self::ALL.iter().position(|d| *d == self).unwrap_or(0) as i32
    }

    /// Parses the on-disk integer; `None` when out of range.
    #[must_use]
    pub fn from_raw(raw: i32) -> Option<Self> {
        usize::try_from(raw).ok().and_then(|i| Self::ALL.get(i).copied())
    }

    /// The label shown in the Basic Info pane.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Basic => "BASIC",
            Self::Advanced => "ADVANCED",
            Self::Expert => "EXPERT",
            Self::Master => "MASTER",
            Self::WorldsEnd => "WORLD'S END",
            Self::Ultima => "ULTIMA",
        }
    }
}

/// Chart properties in `.mgxc` `meta` write order.
#[expect(clippy::struct_excessive_bools, reason = "mirrors the independent on/off flags of the file format")]
#[derive(Debug, Clone, PartialEq)]
pub struct ChartMetadata {
    /// Song title (`titl`).
    pub title: String,
    /// Title reading used for sorting (`sort`).
    pub sort_key: String,
    /// Artist (`arts`).
    pub artist: String,
    /// Genre (`genr`).
    pub genre: String,
    /// Notes designer (`dsgn`).
    pub designer: String,
    /// Difficulty (`diff`).
    pub difficulty: Difficulty,
    /// Play level text, e.g. `13+` (`plvl`).
    pub play_level: String,
    /// WORLD'S END attribute character (`weat`).
    pub we_attribute: String,
    /// Chart constant (`cnst`).
    pub chart_constant: f64,
    /// Song id (`sgid`).
    pub song_id: String,
    /// BGM file name, relative to the chart (`wvfn`).
    pub bgm_file: String,
    /// BGM offset in seconds (`wvof`).
    pub bgm_offset: f64,
    /// Preview start in seconds (`wvp0`).
    pub bgm_preview_start: f64,
    /// Preview end in seconds (`wvp1`).
    pub bgm_preview_end: f64,
    /// Jacket image file (`jack`).
    pub jacket: String,
    /// Background image or video file (`bgfn`).
    pub background: String,
    /// Background 3D scene id (`bgsc`).
    pub background_scene: String,
    /// Synchronise the background video with playback (`bgsy`).
    pub background_sync: bool,
    /// Field divider colour name (`flcl`).
    pub field_color: String,
    /// Field divider colour index (`flcx`).
    pub field_color_index: i32,
    /// Field background image (`flbg`).
    pub field_background: String,
    /// Field 3D scene id (`flsc`).
    pub field_scene: String,
    /// Timeline used as the base timeline (`mtil`).
    pub main_timeline: i32,
    /// Representative BPM (`mbpm`).
    pub main_bpm: f64,
    /// Tutorial chart (`ttrl`).
    pub tutorial: bool,
    /// Insert a blank bar before the first measure (`sofs`).
    pub start_offset: bool,
    /// Play the click SE (`uclk`).
    pub use_click: bool,
    /// Join ExTAP onto SLIDE/HOLD begins (`xlng`).
    pub ex_long: bool,
    /// Wait until the BGM ends (`bgmw`).
    pub bgm_wait_end: bool,
    /// CHUNITHM `PROGJUDGE_BPM` threshold (default `240.0`).
    pub progress_judge_bpm: f64,
    /// CHUNITHM `PROGJUDGE_AER` cutoff ratio (default `0.999`; negative disables cutoff).
    pub progress_judge_aer: f64,
    /// Author list (`atls`).
    pub author_list: String,
    /// Author sites (`atst`).
    pub author_sites: String,
    /// Download URL (`durl`).
    pub download_url: String,
    /// Copyright notice (`lcpy`).
    pub copyright: String,
    /// License name (`ltyp`).
    pub license: String,
    /// License URL (`lurl`).
    pub license_url: String,
    /// Extended-format version (`xver`): 1 is the UMIGURI NEXT format; other values mean
    /// compatibility mode, which Margrete offers to turn off after Open and Import.
    pub ex_version: i32,
    /// Use the extended (wider) field (`xfld`).
    pub extended_field: bool,
    /// Free-form comments (`cmmt`, the Comments pane).
    pub comment: String,
    /// Cursor tick when the chart was saved (`CTCK`); opening the chart moves the cursor there.
    pub cursor_tick: i32,
    /// String stored under tag `LXFN`; meaning unknown, preserved verbatim.
    pub lxfn: String,
    /// Lossless `.c2s` `VERSION` pair `(tool_version, format_version)` when parsed from `.c2s`.
    pub c2s_version: Option<(String, String)>,
    /// Lossless `.c2s` `MUSIC` id when parsed from `.c2s`.
    pub c2s_music_id: Option<i32>,
    /// Lossless `.c2s` `SEQUENCEID` when parsed from `.c2s`.
    pub c2s_sequence_id: Option<i32>,
    /// Lossless `.c2s` `BPM_DEF` 4-column tuple `[main, min, max, initial]` when parsed from `.c2s`.
    pub c2s_bpm_def: Option<[f64; 4]>,
}

impl Default for ChartMetadata {
    fn default() -> Self {
        Self {
            title: String::new(),
            sort_key: String::new(),
            artist: String::new(),
            genre: String::new(),
            designer: String::new(),
            difficulty: Difficulty::default(),
            play_level: String::new(),
            we_attribute: String::new(),
            chart_constant: 0.0,
            song_id: String::new(),
            bgm_file: String::new(),
            bgm_offset: 0.0,
            bgm_preview_start: 0.0,
            bgm_preview_end: 0.0,
            jacket: String::new(),
            background: String::new(),
            background_scene: String::new(),
            background_sync: false,
            field_color: String::new(),
            field_color_index: 0,
            field_background: String::new(),
            field_scene: String::new(),
            main_timeline: 0,
            main_bpm: DEFAULT_BPM,
            tutorial: false,
            start_offset: false,
            use_click: false,
            ex_long: false,
            bgm_wait_end: false,
            progress_judge_bpm: DEFAULT_PROGRESS_JUDGE_BPM,
            progress_judge_aer: DEFAULT_PROGRESS_JUDGE_AER,
            author_list: String::new(),
            author_sites: String::new(),
            download_url: String::new(),
            copyright: String::new(),
            license: String::new(),
            license_url: String::new(),
            ex_version: 0,
            extended_field: false,
            comment: String::new(),
            cursor_tick: 0,
            lxfn: String::new(),
            c2s_version: None,
            c2s_music_id: None,
            c2s_sequence_id: None,
            c2s_bpm_def: None,
        }
    }
}

/// Tempo of a new chart.
pub const DEFAULT_BPM: f64 = 120.0;
/// `PROGJUDGE_BPM` of a chart that sets none.
const DEFAULT_PROGRESS_JUDGE_BPM: f64 = 240.0;

/// `PROGJUDGE_AER` of a chart that sets none.
const DEFAULT_PROGRESS_JUDGE_AER: f64 = 0.999;

/// `ex_version` of a chart in the UMIGURI NEXT format. Any other value means compatibility mode.
/// File > New sets it (`FUN_1400c3680`), and turning compatibility mode off after an open or
/// import sets it (`FUN_1400d3270`).
pub const EX_VERSION_NEXT: i32 = 1;

/// Title of a new chart (string 351 of the English resources).
pub const UNTITLED_TITLE: &str = "Untitled";

/// Prefix of the song id File > New makes; 32 hexadecimal digits of a new GUID follow it
/// (`FUN_1400c3680`, `FUN_140004050`).
pub const SONG_ID_PREFIX: &str = "MGC";
