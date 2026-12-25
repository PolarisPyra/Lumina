//! First-class Chart Browser workspace (`Ctrl+Shift+O` or toolbar button):
//!
//! - **CHUNITHM**: searchable catalog of every song & difficulty in the configured game directory
//!   (`A000` + `options/A*`), with difficulty/level/genre filters, jacket thumbnails, BGM preview,
//!   and one-click **Fork to WIP**.
//! - **WIP Charts**: persistent workspace for work-in-progress charts saved as `.mgxc` (or tracked
//!   in-place) with workflow status (`Draft`, `Charting`, `Playtest`, `Ready`), pinning, quick
//!   duplication, and one-click **Save Current as WIP**.
//! - **Favorites & Recent**: unified across both CHUNITHM game charts and Local/WIP charts.
//! - **Local Library**: multi-folder scanner with background header metadata extraction (`.mgxc`,
//!   `.c2s` + `Music.xml`, `.sus`, `.ugc`, `.mgcf`, `.usc`, `.scp`), format filters, sibling jacket
//!   discovery, and **Save Copy to WIP** / **Track in WIP** actions.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    App, ClickEvent, Entity, FocusHandle, Focusable, KeyDownEvent, PathPromptOptions, RenderImage,
    ScrollStrategy, Subscription, UniformListScrollHandle, WeakEntity, Window, div, img,
    prelude::*, px, rgb, svg, uniform_list,
};
use image::{Frame, RgbaImage, imageops::FilterType};
use lumina_playback::{Engine, Volumes};
use umiguri_charting::mgxc;
use chunithm_charting::model::{Chart, Difficulty};
use serde_json::{Value, json};
use chunithm_game_data::{ChunithmCatalog, music::{FumenEntry, MusicEntry}};

use super::Shell;
use super::panes::decode_jacket_texture;
use crate::button::Button;
use crate::design::{DialogSpecification, Mode, TypeScale as _, empty_state, mode, radius, size, ui};
use crate::i18n;
use crate::icons::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::select::Select;

const DIALOG_WIDTH: f32 = 1280.0;
const SIDEBAR_WIDTH: f32 = 212.0;
const INSPECTOR_WIDTH: f32 = 332.0;
const ROW_HEIGHT: f32 = 64.0;
const DIFFICULTY_PILL_WIDTH: f32 = 40.0;
const DIFFICULTY_PILL_HEIGHT: f32 = 26.0;
const DIFFICULTY_PILL_GAP: f32 = 4.0;
const DIFFICULTY_GRID_WIDTH: f32 = DIFFICULTY_PILL_WIDTH * 5.0 + DIFFICULTY_PILL_GAP * 4.0;
const JACKET_DECODE_PX: u32 = 160;
const JACKET_ROW_PX: f32 = 46.0;
const JACKET_INSPECTOR_PX: f32 = 104.0;
/// Inner padding of the Material 3 Expressive inset sheets (`ui().base` with `radius::OVERLAY`).
const SHEET_PADDING: f32 = 16.0;
const JACKET_BATCH_SIZE: usize = 16;
const LOCAL_CHART_EXTENSIONS: &[&str] = &["mgxc", "c2s", "sus", "ugc", "usc", "scp", "mgcf"];
const JACKET_EXTENSIONS: &[&str] = &["dds", "png", "jpg", "jpeg", "webp"];
const MAX_LOCAL_RECENT: usize = 30;
const MAX_LOCAL_SCAN: usize = 5000;
const HEADER_READ_BYTES: usize = 8192;
/// Badge colour of a CHUNITHM song without a jacket image.
const CHUNITHM_BADGE_COLOR: u32 = 0x25_63eb;
/// Gold of a favourite's star.
const FAVORITE_COLOR: u32 = 0xff_cf33;
/// Opacity of a control that cannot be used now.
const DISABLED_OPACITY: f32 = 0.45;
/// How far the lightness of a tonal surface moves under the pointer, away from its own tone.
const TONAL_HOVER_LIGHTNESS_STEP: f32 = 0.035;
/// Colour channels of one pixel of a jacket image.
const RGBA_CHANNELS: usize = 4;

/// Chart constants are compared in hundredths.
const LEVEL_CONSTANT_SCALE: f64 = 100.0;
/// Hundredths in one whole level.
const HUNDREDTHS_PER_LEVEL: i32 = 100;
/// Hundredths from which a level counts as a plus level.
const PLUS_LEVEL_HUNDREDTHS: i32 = 50;
/// Highest level the level filter offers.
const HIGHEST_STANDARD_LEVEL: u8 = 15;
/// Lowest level that also has a plus level.
const FIRST_PLUS_LEVEL: u8 = 7;
/// Room reserved for the list of levels: 15 whole ones and 9 plus ones.
const STANDARD_LEVEL_CAPACITY: usize = 24;

/// Rows whose jackets are loaded as soon as the list is rebuilt.
const INITIAL_JACKET_ROWS: usize = 24;
/// Most pills one row can have; it keeps their element ids apart.
const PILL_IDS_PER_ROW: usize = 16;
/// How many directories deep the local library is scanned.
const MAX_LOCAL_SCAN_DEPTH: usize = 5;
/// Largest .mgxc file read for its metadata: 4 MiB.
const MAX_METADATA_FILE_BYTES: u64 = 4 * 1024 * 1024;
/// Longest file name made from a chart's title.
const MAX_SLUG_LENGTH: usize = 48;
/// First number not tried when a WIP file name is taken.
const WORK_IN_PROGRESS_NAME_NUMBER_END: i32 = 1000;

/// The linear congruential generator behind the Random button.
mod random {
    /// Factor of one step.
    pub const MULTIPLIER: u64 = 6_364_136_223_846_793_005;
    /// Added in one step.
    pub const INCREMENT: u64 = 1_442_695_040_888_963_407;
    /// Low bits of the state left out of a pick.
    pub const DISCARDED_BITS: u32 = 33;
}

/// The song preview, in seconds unless noted.
mod preview {
    /// Volume the song plays at.
    pub const MUSIC_VOLUME: f32 = 0.35;
    /// A song no longer than this plays from its beginning.
    pub const SHORT_SONG_SECONDS: f64 = 25.0;
    /// Where in a longer song the preview starts, as a fraction of its length.
    pub const START_FRACTION: f64 = 0.30;
    /// Latest point a preview starts at.
    pub const LATEST_START_SECONDS: f64 = 45.0;
}

/// Seconds in the units of a relative time.
mod seconds {
    pub const PER_MINUTE: u64 = 60;
    pub const PER_HOUR: u64 = 3600;
    pub const PER_DAY: u64 = 86_400;
}

/// Bytes in one kilobyte, for choosing the unit of a file size.
const BYTES_PER_KILOBYTE: u64 = 1024;
/// The same for the size shown.
const BYTES_PER_KILOBYTE_SHOWN: f64 = 1024.0;

/// Gaps between the parts of the whole browser, in pixels.
mod browser_layout {
    /// Between the panels and the footer.
    pub const FOOTER_GAP: f32 = 14.0;
    /// Between the navigation rail, workspace sheet, and detail sheet.
    pub const PANEL_GAP: f32 = 14.0;
    /// Between the header, search bar, filters, and list inside the center sheet.
    pub const CENTER_GAP: f32 = 12.0;
    /// Between the collection badge/title and the sort controls.
    pub const HEADER_GAP: f32 = 12.0;
    /// Between the sort field and the sort direction, two connected buttons.
    pub const SORT_GROUP_GAP: f32 = 2.0;
    /// Between the notice and the Close button.
    pub const FOOTER_CONTENT_GAP: f32 = 12.0;
    /// Beside the notice.
    pub const NOTICE_SIDE_PADDING: f32 = 4.0;
    /// Diameter of the collection header's tonal icon badge.
    pub const HEADER_BADGE_SIZE: f32 = 36.0;
}

/// The search bar, in pixels.
mod search_bar {
    pub const HEIGHT: f32 = 42.0;
    pub const SIDE_PADDING: f32 = 16.0;
}

/// The button that turns the sort direction around, in pixels.
mod sort_direction_button {
    pub const HEIGHT: f32 = 38.0;
    pub const SIDE_PADDING: f32 = 12.0;
    pub const GAP: f32 = 6.0;
}

/// The rows of the navigation rail, in pixels.
mod navigation_row {
    pub const HEIGHT: f32 = 44.0;
    pub const SIDE_PADDING: f32 = 16.0;
    pub const ICON_GAP: f32 = 12.0;
    /// Between two rows.
    pub const SPACING: f32 = 4.0;
}

/// The navigation rail's Extended FAB ("Save as WIP"), in pixels.
mod save_button {
    pub const HEIGHT: f32 = 52.0;
    pub const BOTTOM_MARGIN: f32 = 10.0;
    pub const SIDE_PADDING: f32 = 18.0;
    pub const ICON_GAP: f32 = 12.0;
}

/// Sizes of the dropdown menus, in pixels.
mod menu_size {
    pub const SOURCE_MIN_WIDTH: f32 = 156.0;
    pub const DIFFICULTY_MIN_WIDTH: f32 = 184.0;
    pub const LEVEL_MIN_WIDTH: f32 = 132.0;
    pub const LEVEL_MAX_HEIGHT: f32 = 320.0;
    pub const GENRE_MIN_WIDTH: f32 = 192.0;
    pub const STATUS_MIN_WIDTH: f32 = 156.0;
    pub const FOLDER_MIN_WIDTH: f32 = 192.0;
    pub const FORMAT_MIN_WIDTH: f32 = 148.0;
    pub const SORT_MIN_WIDTH: f32 = 148.0;
}

/// The chips of the filter bar, in pixels.
mod chip {
    pub const HEIGHT: f32 = 34.0;
    /// Width of a chip with only an icon: as wide as it is high.
    pub const ICON_ONLY_WIDTH: f32 = 34.0;
    pub const SIDE_PADDING: f32 = 14.0;
    pub const CONTENT_GAP: f32 = 6.0;
    /// Between two chips.
    pub const SPACING: f32 = 8.0;
}

/// Space above and below a list row, in pixels.
const ROW_CARD_MARGIN: f32 = 2.0;

/// The layout of a list row, in pixels.
mod row_card {
    pub const LEFT_PADDING: f32 = 8.0;
    pub const RIGHT_PADDING: f32 = 8.0;
    /// Between the jacket, the text, the level strip and the trailing star.
    pub const GAP: f32 = 12.0;
    /// Between the title and the line under it.
    pub const TEXT_GAP: f32 = 2.0;
    /// Between the pin indicator and the title.
    pub const TITLE_GAP: f32 = 6.0;
    /// Between the pills at the end of a WIP/local row.
    pub const PILL_GAP: f32 = 6.0;
    /// Diameter of the trailing favorite button.
    pub const STAR_BUTTON_SIZE: f32 = 32.0;
    /// Opacity of an unfavorited star until hovered.
    pub const IDLE_STAR_OPACITY: f32 = 0.35;
    /// Scrim opacity on the jacket hover/active preview overlay.
    pub const PREVIEW_SCRIM_OPACITY: f32 = 0.56;
}

/// Side padding of the pills in a row, in pixels; their height is DIFFICULTY_PILL_HEIGHT.
mod pill_padding {
    /// A World's End pill, which is as wide as its label.
    pub const WORLDS_END: f32 = 10.0;
    pub const LEVEL: f32 = 10.0;
    pub const STATUS: f32 = 10.0;
    pub const FORMAT: f32 = 10.0;
    pub const PINNED_SIDE: f32 = 6.0;
    pub const PINNED_VERTICAL: f32 = 2.0;
}

/// The cards and groups of the inspector, in pixels.
mod inspector {
    /// Between two groups.
    pub const GROUP_GAP: f32 = 14.0;
    pub const CARD_PADDING: f32 = 16.0;
    /// Between the cover and the text of the hero card.
    pub const COVER_GAP: f32 = 14.0;
    /// Between the lines beside the cover.
    pub const TEXT_GAP: f32 = 4.0;
    /// Between the Preview button and the round buttons beside it.
    pub const SONG_ACTIONS_GAP: f32 = 8.0;
    /// Between the buttons under Open, for a chart on disk.
    pub const FILE_ACTIONS_GAP: f32 = 8.0;
    /// Between the rows of the card with the chart's details.
    pub const DETAILS_GAP: f32 = 10.0;
    /// Between a detail's name and its value.
    pub const DETAIL_COLUMNS_GAP: f32 = 10.0;
    /// Beside and over the label of a group.
    pub const LABEL_SIDE_PADDING: f32 = 4.0;
    pub const LABEL_TOP_PADDING: f32 = 2.0;
    /// Between the badge, heading, and hint while no chart is selected.
    pub const EMPTY_GAP: f32 = 10.0;
    pub const EMPTY_BADGE_SIZE: f32 = 52.0;
}

/// A difficulty's tile in the inspector's segmented stack, in pixels.
mod difficulty_card {
    /// Tight Material 3 Expressive segmented list gap between tiles.
    pub const SPACING: f32 = 2.0;
    pub const LEFT_PADDING: f32 = 14.0;
    pub const RIGHT_PADDING: f32 = 10.0;
    pub const VERTICAL_PADDING: f32 = 10.0;
    /// Between the text and the WIP button.
    pub const BUTTON_GAP: f32 = 8.0;
    /// Between the colour bar and the text.
    pub const COLOR_BAR_GAP: f32 = 12.0;
    pub const COLOR_BAR_WIDTH: f32 = 4.0;
    pub const COLOR_BAR_HEIGHT: f32 = 34.0;
    pub const TEXT_GAP: f32 = 2.0;
}

/// The button on a difficulty's tile that copies the chart to WIP, in pixels.
mod fork_button {
    pub const HEIGHT: f32 = 32.0;
    pub const SIDE_PADDING: f32 = 12.0;
    pub const ICON_GAP: f32 = 6.0;
}

/// The connected buttons for a WIP chart's status, in pixels.
mod status_segment {
    /// Between the label "Status" and the buttons.
    pub const LABEL_GAP: f32 = 8.0;
    /// Between two buttons.
    pub const SPACING: f32 = 2.0;
    pub const HEIGHT: f32 = 36.0;
}

/// The "Remove from WIP" button, in pixels.
mod remove_button {
    pub const HEIGHT: f32 = 40.0;
    pub const SIDE_PADDING: f32 = 14.0;
    pub const ICON_GAP: f32 = 8.0;
}

/// The pill buttons and the round buttons, in pixels.
mod button {
    /// Height of primary Open/Preview pills.
    pub const HEIGHT: f32 = 42.0;
    /// Height of secondary file action pills.
    pub const FILE_ACTION_HEIGHT: f32 = 38.0;
    /// Height of "Track in WIP".
    pub const TRACK_HEIGHT: f32 = 36.0;
    /// Diameter of a round icon button.
    pub const CIRCLE_SIZE: f32 = 42.0;
    pub const SIDE_PADDING: f32 = 18.0;
    pub const ICON_GAP: f32 = 8.0;
}

/// The keyboard shortcuts in the empty inspector, in pixels.
mod shortcut {
    pub const COLUMNS_GAP: f32 = 8.0;
    pub const KEY_SIDE_PADDING: f32 = 8.0;
    pub const KEY_VERTICAL_PADDING: f32 = 2.0;
}

/// Badge colours of the WIP statuses.
mod status_color {
    pub const DRAFT: u32 = 0x52_5866;
    pub const CHARTING: u32 = 0x25_63eb;
    pub const PLAYTEST: u32 = 0xc4_6808;
    pub const READY: u32 = 0x1c_8c46;
}

/// Badge colours of the chart file formats.
mod format_color {
    pub const MGXC: u32 = 0x2f_71e3;
    pub const C2S: u32 = 0x9b_3be8;
    pub const SUS: u32 = 0x0d_9488;
    pub const UGC: u32 = 0xe0_8b1e;
    /// Both Project SEKAI formats, .usc and .scp.
    pub const USC_AND_SCP: u32 = 0xd9_3b55;
    pub const MGCF: u32 = 0x4f_46e5;
    pub const OTHER: u32 = 0x52_525b;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowserCollection {
    Catalog,
    WorkInProgress,
    Favorites,
    Local,
    Recent,
}

impl BrowserCollection {
    fn label(self) -> &'static str {
        match self {
            Self::Catalog => i18n::ui("Chunithm", "CHUNITHM"),
            Self::WorkInProgress => i18n::ui("WIP", "制作中 (WIP)"),
            Self::Favorites => i18n::ui("Favorites", "お気に入り"),
            Self::Local => i18n::ui("Local", "ローカル"),
            Self::Recent => i18n::ui("Recent", "最近"),
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Catalog => IconName::Music,
            Self::WorkInProgress => IconName::Pencil,
            Self::Favorites => IconName::Star,
            Self::Local => IconName::FolderOpen,
            Self::Recent => IconName::ClockCounterClockwise,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceFilter {
    All,
    Chunithm,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct LevelBucket {
    major: u8,
    plus: bool,
}

impl LevelBucket {
    fn from_constant(constant: f64) -> Option<Self> {
        if !constant.is_finite() || constant <= 0.0 {
            return None;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "chart constants are small positive numbers (0..100)"
        )]
        let scaled = (constant * LEVEL_CONSTANT_SCALE).round() as i32;
        if scaled <= 0 {
            return None;
        }
        let major = u8::try_from(scaled / HUNDREDTHS_PER_LEVEL).ok()?;
        if major == 0 {
            return None;
        }
        let plus = (scaled % HUNDREDTHS_PER_LEVEL) >= PLUS_LEVEL_HUNDREDTHS;
        Some(Self { major, plus })
    }

    fn label(self) -> String {
        if self.plus {
            format!("{}+", self.major)
        } else {
            self.major.to_string()
        }
    }

    fn matches(self, constant: f64) -> bool {
        Self::from_constant(constant) == Some(self)
    }

    fn standard_levels() -> Vec<Self> {
        let mut out = Vec::with_capacity(STANDARD_LEVEL_CAPACITY);
        for major in 1..=HIGHEST_STANDARD_LEVEL {
            out.push(Self { major, plus: false });
            if major >= FIRST_PLUS_LEVEL {
                out.push(Self { major, plus: true });
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    const fn toggle(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Ascending => "Asc",
            Self::Descending => "Desc",
        }
    }

    const fn icon(self) -> IconName {
        match self {
            Self::Ascending => IconName::ChevronUp,
            Self::Descending => IconName::ChevronDown,
        }
    }

    fn apply(self, ordering: std::cmp::Ordering) -> std::cmp::Ordering {
        match self {
            Self::Ascending => ordering,
            Self::Descending => ordering.reverse(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CatalogSortField {
    Id,
    Title,
    Artist,
    Level,
    Genre,
    Recent,
}

impl CatalogSortField {
    const CATALOG_OPTIONS: [Self; 5] = [
        Self::Id,
        Self::Title,
        Self::Artist,
        Self::Level,
        Self::Genre,
    ];
    const RECENT_OPTIONS: [Self; 6] = [
        Self::Recent,
        Self::Id,
        Self::Title,
        Self::Artist,
        Self::Level,
        Self::Genre,
    ];

    const fn options(is_recent: bool) -> &'static [Self] {
        if is_recent {
            &Self::RECENT_OPTIONS
        } else {
            &Self::CATALOG_OPTIONS
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Id => "ID",
            Self::Title => "Title",
            Self::Artist => "Artist",
            Self::Level => "Level",
            Self::Genre => "Genre",
            Self::Recent => "Recent",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocalSortField {
    Modified,
    Title,
    Artist,
    Designer,
    Level,
    Bpm,
    Format,
}

impl LocalSortField {
    const ALL: [Self; 7] = [
        Self::Modified,
        Self::Title,
        Self::Artist,
        Self::Designer,
        Self::Level,
        Self::Bpm,
        Self::Format,
    ];

    const fn label(self, is_work_in_progress: bool) -> &'static str {
        match self {
            Self::Modified => "Modified",
            Self::Title => "Title",
            Self::Artist => "Artist",
            Self::Designer => "Designer",
            Self::Level => "Level",
            Self::Bpm => "BPM",
            Self::Format if is_work_in_progress => "Status",
            Self::Format => "Format",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WorkInProgressStatus {
    Draft,
    Charting,
    Playtest,
    Ready,
}

impl WorkInProgressStatus {
    const ALL: [Self; 4] = [Self::Draft, Self::Charting, Self::Playtest, Self::Ready];

    const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Charting => "charting",
            Self::Playtest => "playtest",
            Self::Ready => "ready",
        }
    }

    fn from_str(s: &str) -> Self {
        match s {
            "charting" => Self::Charting,
            "playtest" => Self::Playtest,
            "ready" => Self::Ready,
            _ => Self::Draft,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Charting => "Charting",
            Self::Playtest => "Playtest",
            Self::Ready => "Ready",
        }
    }

    const fn color(self) -> u32 {
        match self {
            Self::Draft => status_color::DRAFT,
            Self::Charting => status_color::CHARTING,
            Self::Playtest => status_color::PLAYTEST,
            Self::Ready => status_color::READY,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct WorkInProgressChartEntry {
    path: String,
    title: String,
    artist: String,
    designer: String,
    difficulty: String,
    level: String,
    bpm: Option<f64>,
    jacket_path: Option<String>,
    status: WorkInProgressStatus,
    source_song_id: Option<u32>,
    updated_unix: u64,
    pinned: bool,
}

#[derive(Debug, Clone, Default)]
struct ChartBrowserLibrary {
    local_directories: Vec<String>,
    local_favorites: Vec<String>,
    local_recent: Vec<String>,
    work_in_progress_charts: Vec<WorkInProgressChartEntry>,
    hide_worlds_end: bool,
}

impl ChartBrowserLibrary {
    fn storage_path() -> PathBuf {
        crate::settings::data_directory().join("chart_browser_library.json")
    }

    fn load_default(legacy_local_directory: &str) -> Self {
        let mut library = Self::load_from(&Self::storage_path());
        if !legacy_local_directory.is_empty() && !library.local_directories.iter().any(|d| d == legacy_local_directory) {
            library.local_directories.push(legacy_local_directory.to_owned());
            let _ = library.save_default();
        }
        library
    }

    fn load_from(path: &Path) -> Self {
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(root) = serde_json::from_str::<Value>(&text) else {
            return Self::default();
        };
        let string_vector = |key: &str| -> Vec<String> {
            root.get(key)
                .and_then(Value::as_array)
                .map(|array| {
                    array.iter()
                        .filter_map(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        let work_in_progress_charts = root
            .get("wip_charts")
            .and_then(Value::as_array)
            .map(|array| {
                array.iter()
                    .filter_map(|item| {
                        let path = item.get("path")?.as_str()?.to_owned();
                        if path.is_empty() {
                            return None;
                        }
                        Some(WorkInProgressChartEntry {
                            path,
                            title: item
                                .get("title")
                                .and_then(Value::as_str)
                                .unwrap_or("Untitled")
                                .to_owned(),
                            artist: item
                                .get("artist")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                            designer: item
                                .get("designer")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                            difficulty: item
                                .get("difficulty")
                                .and_then(Value::as_str)
                                .unwrap_or("MAS")
                                .to_owned(),
                            level: item
                                .get("level")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                            bpm: item.get("bpm").and_then(Value::as_f64).filter(|v| *v > 0.0),
                            jacket_path: item
                                .get("jacket_path")
                                .and_then(Value::as_str)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned),
                            status: WorkInProgressStatus::from_str(
                                item.get("status")
                                    .and_then(Value::as_str)
                                    .unwrap_or("draft"),
                            ),
                            source_song_id: item
                                .get("source_song_id")
                                .and_then(Value::as_u64)
                                .and_then(|v| u32::try_from(v).ok()),
                            updated_unix: item
                                .get("updated_unix")
                                .and_then(Value::as_u64)
                                .unwrap_or(0),
                            pinned: item.get("pinned").and_then(Value::as_bool).unwrap_or(false),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        Self {
            local_directories: string_vector("local_dirs"),
            local_favorites: string_vector("local_favorites"),
            local_recent: string_vector("local_recent"),
            work_in_progress_charts,
            hide_worlds_end: root
                .get("hide_worlds_end")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }
    }

    fn save_default(&self) -> std::io::Result<()> {
        self.save_to(&Self::storage_path())
    }

    fn save_to(&self, path: &Path) -> std::io::Result<()> {
        let works_in_progress: Vec<Value> = self
            .work_in_progress_charts
            .iter()
            .map(|w| {
                json!({
                    "path": w.path,
                    "title": w.title,
                    "artist": w.artist,
                    "designer": w.designer,
                    "difficulty": w.difficulty,
                    "level": w.level,
                    "bpm": w.bpm,
                    "jacket_path": w.jacket_path,
                    "status": w.status.as_str(),
                    "source_song_id": w.source_song_id,
                    "updated_unix": w.updated_unix,
                    "pinned": w.pinned,
                })
            })
            .collect();
        let document = json!({
            "version": 1,
            "local_dirs": self.local_directories,
            "local_favorites": self.local_favorites,
            "local_recent": self.local_recent,
            "wip_charts": works_in_progress,
            "hide_worlds_end": self.hide_worlds_end,
        });
        let bytes = serde_json::to_vec_pretty(&document).map_err(std::io::Error::other)?;
        super::replace_file(path, &bytes)
    }

    fn is_local_favorite(&self, path: &str) -> bool {
        self.local_favorites.iter().any(|p| p == path)
    }

    fn toggle_local_favorite(&mut self, path: &str) -> bool {
        if let Some(position) = self.local_favorites.iter().position(|p| p == path) {
            self.local_favorites.remove(position);
            false
        } else {
            self.local_favorites.insert(0, path.to_owned());
            true
        }
    }

    fn record_local_recent(&mut self, path: &str) {
        self.local_recent.retain(|p| p != path);
        self.local_recent.insert(0, path.to_owned());
        self.local_recent.truncate(MAX_LOCAL_RECENT);
    }

    fn upsert_work_in_progress(&mut self, entry: WorkInProgressChartEntry) -> usize {
        if let Some(position) = self.work_in_progress_charts.iter().position(|w| w.path == entry.path) {
            let existing = &mut self.work_in_progress_charts[position];
            let keep_status = existing.status;
            let keep_pinned = existing.pinned;
            let keep_source = existing.source_song_id.or(entry.source_song_id);
            *existing = entry;
            existing.status = keep_status;
            existing.pinned = keep_pinned;
            existing.source_song_id = keep_source;
            return position;
        }
        self.work_in_progress_charts.insert(0, entry);
        0
    }
}

#[derive(Debug, Clone)]
struct LocalChartEntry {
    path_text: String,
    root_directory: String,
    folder: String,
    file_name: String,
    extension: String,
    title: String,
    artist: String,
    designer: String,
    difficulty: String,
    level: String,
    bpm: Option<f64>,
    jacket_path: Option<PathBuf>,
    modified_unix: u64,
    file_size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ListRow {
    Chunithm(usize),
    WorkInProgress(usize),
    Local(usize),
    PathFallback(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SelectedItem {
    Chunithm(u32),
    WorkInProgress(String),
    Local(String),
}

pub(super) struct ChartBrowserDialog {
    shell: WeakEntity<Shell>,
    data_directory: String,
    catalog: Option<Arc<ChunithmCatalog>>,
    genres: Vec<String>,
    levels: Vec<LevelBucket>,
    collection: BrowserCollection,
    source_filter: SourceFilter,
    catalog_sort: CatalogSortField,
    catalog_sort_direction: SortDirection,
    recent_sort: CatalogSortField,
    recent_sort_direction: SortDirection,
    local_sort: LocalSortField,
    local_sort_direction: SortDirection,
    difficulty_filter: Option<Difficulty>,
    hide_worlds_end: bool,
    level_filter: Option<LevelBucket>,
    genre_filter: Option<String>,
    work_in_progress_status_filter: Option<WorkInProgressStatus>,
    work_in_progress_pinned_only: bool,
    local_folder_filter: Option<String>,
    local_format_filter: Option<String>,
    favorites: HashSet<u32>,
    recent: Vec<u32>,
    library: ChartBrowserLibrary,
    local_charts: Vec<LocalChartEntry>,
    local_by_path: HashMap<String, usize>,
    scanning_local: bool,
    scan_generation: u64,
    rows: Vec<ListRow>,
    selected: Option<SelectedItem>,
    search: Entity<InputState>,
    _search_sub: Subscription,
    query: String,
    jackets: HashMap<PathBuf, Option<Arc<RenderImage>>>,
    loading_jackets: HashSet<PathBuf>,
    jacket_generation: u64,
    preview_song_id: Option<u32>,
    preview_loading_id: Option<u32>,
    preview_engine: Option<Engine>,
    status_notice: Option<String>,
    random_state: u64,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
}

impl ChartBrowserDialog {
    fn new(
        shell: WeakEntity<Shell>,
        data_directory: String,
        favorites: Vec<u32>,
        recent: Vec<u32>,
        legacy_local_directory: &str,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let catalog = chunithm_rendering::catalog_for_directory(&data_directory);
        let genres = catalog.as_deref().map_or_else(Vec::new, |catalog| {
            let mut set = BTreeSet::new();
            for m in &catalog.music {
                if !m.genre.is_empty() {
                    set.insert(m.genre.clone());
                }
            }
            set.into_iter().collect()
        });
        let levels = catalog
            .as_deref()
            .map_or_else(LevelBucket::standard_levels, |catalog| {
                let mut set = BTreeSet::new();
                for m in &catalog.music {
                    for f in &m.fumens {
                        if f.difficulty != Difficulty::WorldsEnd
                            && let Some(level_bucket) = LevelBucket::from_constant(f.chart_constant)
                        {
                            set.insert(level_bucket);
                        }
                    }
                }
                if set.is_empty() {
                    LevelBucket::standard_levels()
                } else {
                    set.into_iter().collect()
                }
            });
        let library = ChartBrowserLibrary::load_default(legacy_local_directory);
        let hide_worlds_end = library.hide_worlds_end;
        let initial_collection = if catalog.as_ref().is_some_and(|c| !c.music.is_empty()) {
            BrowserCollection::Catalog
        } else if !library.work_in_progress_charts.is_empty() {
            BrowserCollection::WorkInProgress
        } else if !library.local_directories.is_empty() {
            BrowserCollection::Local
        } else {
            BrowserCollection::Catalog
        };
        let search =
            context.new(|context| InputState::new(window, context).placeholder(i18n::ui("Search", "検索")));
        let search_sub = context.subscribe(&search, |this, state, event, context| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(context).value().to_string();
                this.rebuild_rows(context);
                context.notify();
            }
        });
        let focus = context.focus_handle();
        let seed = now_unix()
            .wrapping_mul(random::MULTIPLIER)
            .wrapping_add(random::INCREMENT);
        let mut dialog = Self {
            shell,
            data_directory,
            catalog,
            genres,
            levels,
            collection: initial_collection,
            source_filter: SourceFilter::All,
            catalog_sort: CatalogSortField::Id,
            catalog_sort_direction: SortDirection::Ascending,
            recent_sort: CatalogSortField::Recent,
            recent_sort_direction: SortDirection::Ascending,
            local_sort: LocalSortField::Modified,
            local_sort_direction: SortDirection::Descending,
            difficulty_filter: None,
            hide_worlds_end,
            level_filter: None,
            genre_filter: None,
            work_in_progress_status_filter: None,
            work_in_progress_pinned_only: false,
            local_folder_filter: None,
            local_format_filter: None,
            favorites: favorites.into_iter().collect(),
            recent,
            library,
            local_charts: Vec::new(),
            local_by_path: HashMap::new(),
            scanning_local: false,
            scan_generation: 0,
            rows: Vec::new(),
            selected: None,
            search,
            _search_sub: search_sub,
            query: String::new(),
            jackets: HashMap::new(),
            loading_jackets: HashSet::new(),
            jacket_generation: 0,
            preview_song_id: None,
            preview_loading_id: None,
            preview_engine: None,
            status_notice: None,
            random_state: seed.max(1),
            scroll: UniformListScrollHandle::new(),
            focus,
        };
        dialog.rebuild_rows(context);
        if !dialog.library.local_directories.is_empty() {
            dialog.start_local_scan(context);
        }
        dialog
    }

    fn persist_library(&self) {
        let _ = self.library.save_default();
    }

    fn start_local_scan(&mut self, context: &mut Context<Self>) {
        let directories = self.library.local_directories.clone();
        self.scan_generation += 1;
        let scan_generation = self.scan_generation;
        if directories.is_empty() {
            self.local_charts.clear();
            self.local_by_path.clear();
            self.scanning_local = false;
            self.rebuild_rows(context);
            context.notify();
            return;
        }
        self.scanning_local = true;
        context.notify();
        context.spawn(async move |this, cx| {
            let scanned = cx
                .background_executor()
                .spawn(async move { scan_local_folders(&directories) })
                .await;
            let _ = this.update(cx, |this, context| {
                if this.scan_generation != scan_generation {
                    return;
                }
                this.local_by_path.clear();
                for (index, entry) in scanned.iter().enumerate() {
                    this.local_by_path.insert(entry.path_text.clone(), index);
                }
                this.local_charts = scanned;
                this.scanning_local = false;
                this.rebuild_rows(context);
                context.notify();
            });
        })
        .detach();
    }

    fn has_active_filters(&self) -> bool {
        !self.query.trim().is_empty()
            || self.difficulty_filter.is_some()
            || self.hide_worlds_end
            || self.level_filter.is_some()
            || self.genre_filter.is_some()
            || self.work_in_progress_status_filter.is_some()
            || self.work_in_progress_pinned_only
            || self.local_folder_filter.is_some()
            || self.local_format_filter.is_some()
            || self.source_filter != SourceFilter::All
    }

    fn clear_filters(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.query.clear();
        self.search
            .update(context, |state, context| state.set_value("", window, context));
        self.difficulty_filter = None;
        if self.hide_worlds_end {
            self.hide_worlds_end = false;
            self.library.hide_worlds_end = false;
            self.persist_library();
        }
        self.level_filter = None;
        self.genre_filter = None;
        self.work_in_progress_status_filter = None;
        self.work_in_progress_pinned_only = false;
        self.local_folder_filter = None;
        self.local_format_filter = None;
        self.source_filter = SourceFilter::All;
        self.rebuild_rows(context);
        context.notify();
    }

    #[expect(
        clippy::too_many_lines,
        reason = "dispatches filtering and sorting across five collections"
    )]
    fn rebuild_rows(&mut self, context: &mut Context<Self>) {
        let mut rows = Vec::new();
        let q = self.query.trim().to_ascii_lowercase();

        match self.collection {
            BrowserCollection::Catalog => {
                if let Some(catalog) = self.catalog.as_deref() {
                    let mut list = self.filtered_catalog_indices(&catalog.music);
                    sort_catalog_indices(
                        &mut list,
                        &catalog.music,
                        self.catalog_sort,
                        self.catalog_sort_direction,
                        self.difficulty_filter,
                        None,
                    );
                    rows.extend(list.into_iter().map(ListRow::Chunithm));
                }
            }
            BrowserCollection::WorkInProgress => {
                let mut indices: Vec<usize> = self
                    .library
                    .work_in_progress_charts
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| {
                        if let Some(work_in_progress_status) = self.work_in_progress_status_filter
                            && w.status != work_in_progress_status
                        {
                            return false;
                        }
                        if self.work_in_progress_pinned_only && !w.pinned {
                            return false;
                        }
                        if self.hide_worlds_end && is_worlds_end_difficulty_label(&w.difficulty) {
                            return false;
                        }
                        matches_work_in_progress_query(w, &q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                sort_work_in_progress_indices(
                    &mut indices,
                    &self.library.work_in_progress_charts,
                    self.local_sort,
                    self.local_sort_direction,
                );
                rows.extend(indices.into_iter().map(ListRow::WorkInProgress));
            }
            BrowserCollection::Local => {
                let mut indices: Vec<usize> = self
                    .local_charts
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| {
                        if let Some(folder) = &self.local_folder_filter
                            && entry.root_directory != *folder
                        {
                            return false;
                        }
                        if let Some(fmt) = &self.local_format_filter
                            && entry.extension != *fmt
                        {
                            return false;
                        }
                        if self.hide_worlds_end && is_worlds_end_difficulty_label(&entry.difficulty) {
                            return false;
                        }
                        matches_local_query(entry, &q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                sort_local_indices(
                    &mut indices,
                    &self.local_charts,
                    self.local_sort,
                    self.local_sort_direction,
                );
                rows.extend(indices.into_iter().map(ListRow::Local));
            }
            BrowserCollection::Favorites => {
                if self.source_filter != SourceFilter::Local
                    && let Some(catalog) = self.catalog.as_deref()
                {
                    let mut list = self.filtered_catalog_indices(&catalog.music);
                    list.retain(|&index| self.favorites.contains(&catalog.music[index].number));
                    sort_catalog_indices(
                        &mut list,
                        &catalog.music,
                        self.catalog_sort,
                        self.catalog_sort_direction,
                        self.difficulty_filter,
                        None,
                    );
                    rows.extend(list.into_iter().map(ListRow::Chunithm));
                }
                if self.source_filter != SourceFilter::Chunithm {
                    for favorite_path in &self.library.local_favorites {
                        if let Some(row) = self.resolve_path_row(favorite_path, &q) {
                            rows.push(row);
                        }
                    }
                }
            }
            BrowserCollection::Recent => {
                if self.source_filter != SourceFilter::Local
                    && let Some(catalog) = self.catalog.as_deref()
                {
                    let order: HashMap<u32, usize> = self
                        .recent
                        .iter()
                        .enumerate()
                        .map(|(position, &id)| (id, position))
                        .collect();
                    let mut list = self.filtered_catalog_indices(&catalog.music);
                    list.retain(|&index| order.contains_key(&catalog.music[index].number));
                    sort_catalog_indices(
                        &mut list,
                        &catalog.music,
                        self.recent_sort,
                        self.recent_sort_direction,
                        self.difficulty_filter,
                        Some(&order),
                    );
                    rows.extend(list.into_iter().map(ListRow::Chunithm));
                }
                if self.source_filter != SourceFilter::Chunithm {
                    let mut local_record: Vec<ListRow> = self
                        .library
                        .local_recent
                        .iter()
                        .filter_map(|record_path| self.resolve_path_row(record_path, &q))
                        .collect();
                    if self.recent_sort == CatalogSortField::Recent
                        && self.recent_sort_direction == SortDirection::Descending
                    {
                        local_record.reverse();
                    }
                    rows.extend(local_record);
                }
            }
        }

        self.rows = rows;
        if !self.selected_still_visible() {
            self.selected = self
                .rows
                .first()
                .and_then(|row| self.selection_for_row(row));
        }
        self.queue_jackets_for_range(0..self.rows.len().min(INITIAL_JACKET_ROWS), context);
    }

    fn filtered_catalog_indices(&self, music: &[MusicEntry]) -> Vec<usize> {
        let mut list =
            filter_catalog_songs(music, &self.query, self.difficulty_filter, self.hide_worlds_end);
        if let Some(level) = self.level_filter {
            list.retain(|&index| {
                let song = &music[index];
                if let Some(difficulty) = self.difficulty_filter {
                    song.fumens.iter().any(|f| {
                        f.difficulty == difficulty
                            && f.difficulty != Difficulty::WorldsEnd
                            && level.matches(f.chart_constant)
                    })
                } else {
                    song.fumens.iter().any(|f| {
                        f.difficulty != Difficulty::WorldsEnd && level.matches(f.chart_constant)
                    })
                }
            });
        }
        if let Some(genre) = &self.genre_filter {
            list.retain(|&index| music[index].genre == *genre);
        }
        list
    }

    fn resolve_path_row(&self, path: &str, query: &str) -> Option<ListRow> {
        if let Some(work_in_progress_index) = self.library.work_in_progress_charts.iter().position(|w| w.path == path) {
            let w = &self.library.work_in_progress_charts[work_in_progress_index];
            if self.hide_worlds_end && is_worlds_end_difficulty_label(&w.difficulty) {
                return None;
            }
            return matches_work_in_progress_query(w, query).then_some(ListRow::WorkInProgress(work_in_progress_index));
        }
        if let Some(&local_index) = self.local_by_path.get(path) {
            let l = &self.local_charts[local_index];
            if self.hide_worlds_end && is_worlds_end_difficulty_label(&l.difficulty) {
                return None;
            }
            return matches_local_query(l, query).then_some(ListRow::Local(local_index));
        }
        (query.is_empty() || path.to_ascii_lowercase().contains(query))
            .then(|| ListRow::PathFallback(path.to_owned()))
    }

    fn selection_for_row(&self, row: &ListRow) -> Option<SelectedItem> {
        match row {
            ListRow::Chunithm(index) => self
                .catalog
                .as_ref()?
                .music
                .get(*index)
                .map(|m| SelectedItem::Chunithm(m.number)),
            ListRow::WorkInProgress(index) => self
                .library
                .work_in_progress_charts
                .get(*index)
                .map(|w| SelectedItem::WorkInProgress(w.path.clone())),
            ListRow::Local(index) => self
                .local_charts
                .get(*index)
                .map(|l| SelectedItem::Local(l.path_text.clone())),
            ListRow::PathFallback(path) => Some(SelectedItem::Local(path.clone())),
        }
    }

    fn selected_still_visible(&self) -> bool {
        let Some(selection) = &self.selected else {
            return false;
        };
        self.rows
            .iter()
            .any(|row| self.selection_for_row(row).as_ref() == Some(selection))
    }

    fn selected_row_index(&self) -> Option<usize> {
        let selection = self.selected.as_ref()?;
        self.rows
            .iter()
            .position(|row| self.selection_for_row(row).as_ref() == Some(selection))
    }

    fn jacket_path_for_row(&self, row: &ListRow) -> Option<PathBuf> {
        match row {
            ListRow::Chunithm(index) => self.catalog.as_ref()?.music.get(*index)?.jacket_path.clone(),
            ListRow::WorkInProgress(index) => self
                .library
                .work_in_progress_charts
                .get(*index)?
                .jacket_path
                .as_ref()
                .map(PathBuf::from),
            ListRow::Local(index) => self.local_charts.get(*index)?.jacket_path.clone(),
            ListRow::PathFallback(_) => None,
        }
    }

    fn queue_jackets_for_range(&mut self, range: std::ops::Range<usize>, context: &mut Context<Self>) {
        let end = range.end.min(self.rows.len());
        let start = range.start.min(end);
        let mut pending = Vec::new();
        for row in &self.rows[start..end] {
            if let Some(path) = self.jacket_path_for_row(row)
                && !self.jackets.contains_key(&path)
                && self.loading_jackets.insert(path.clone())
            {
                pending.push(path);
            }
        }
        if pending.is_empty() {
            return;
        }
        self.jacket_generation += 1;
        let load_generation = self.jacket_generation;
        context.spawn(async move |this, cx| {
            let mut remaining = pending.into_iter();
            loop {
                let batch: Vec<PathBuf> = remaining.by_ref().take(JACKET_BATCH_SIZE).collect();
                if batch.is_empty() {
                    break;
                }
                let decoded = cx
                    .background_executor()
                    .spawn(async move {
                        batch
                            .into_iter()
                            .map(|path| {
                                let thumb = decode_jacket_thumb(&path);
                                (path, thumb)
                            })
                            .collect::<Vec<_>>()
                    })
                    .await;
                let mut should_stop = false;
                let updated = this.update(cx, |this, context| {
                    for (path, thumb) in decoded {
                        this.loading_jackets.remove(&path);
                        this.jackets.insert(path, thumb);
                    }
                    if this.jacket_generation != load_generation {
                        should_stop = true;
                        for path in remaining.by_ref() {
                            this.loading_jackets.remove(&path);
                        }
                    }
                    context.notify();
                });
                if updated.is_err() || should_stop {
                    break;
                }
            }
        })
        .detach();
    }

    fn stop_preview(&mut self) {
        if let Some(engine) = &mut self.preview_engine {
            engine.stop_music();
        }
        self.preview_song_id = None;
        self.preview_loading_id = None;
    }

    fn toggle_preview(&mut self, song_id: u32, cue_id: u32, context: &mut Context<Self>) {
        if self.preview_song_id == Some(song_id) || self.preview_loading_id == Some(song_id) {
            self.stop_preview();
            context.notify();
            return;
        }
        self.stop_preview();
        self.preview_loading_id = Some(song_id);
        let data_directory = self.data_directory.clone();
        context.notify();
        context.spawn(async move |this, cx| {
            let wav_path = cx
                .background_executor()
                .spawn(async move {
                    let roots = chunithm_game_data::resolve_chunithm_roots(Path::new(&data_directory))?;
                    chunithm_game_data::installation::resolve_cue_awb(&roots, cue_id)
                })
                .await;
            this.update(cx, |this, context| {
                if this.preview_loading_id != Some(song_id) {
                    return;
                }
                this.preview_loading_id = None;
                let Some(wav) = wav_path else {
                    context.notify();
                    return;
                };
                let engine = this.preview_engine.get_or_insert_with(|| {
                    Engine::open(Volumes {
                        music: preview::MUSIC_VOLUME,
                        tap: 0.0,
                        metronome: 0.0,
                    })
                });
                if let Some(duration) = engine.load_music(Some(&wav)) {
                    let offset = if duration > preview::SHORT_SONG_SECONDS {
                        (duration * preview::START_FRACTION).min(preview::LATEST_START_SECONDS)
                    } else {
                        0.0
                    };
                    engine.prepare_music(offset, 1.0);
                    engine.play_music();
                    this.preview_song_id = Some(song_id);
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    fn toggle_chunithm_favorite(
        &mut self,
        song_id: u32,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if self.favorites.contains(&song_id) {
            self.favorites.remove(&song_id);
        } else {
            self.favorites.insert(song_id);
        }
        let shell = self.shell.clone();
        window.defer(context, move |_, context| {
            if let Some(shell) = shell.upgrade() {
                shell.update(context, |shell, _| {
                    shell.settings.toggle_chart_browser_favorite(song_id);
                });
            }
        });
        if self.collection == BrowserCollection::Favorites {
            self.rebuild_rows(context);
        }
        context.notify();
    }

    fn toggle_local_favorite(&mut self, path: &str, context: &mut Context<Self>) {
        self.library.toggle_local_favorite(path);
        self.persist_library();
        if self.collection == BrowserCollection::Favorites {
            self.rebuild_rows(context);
        }
        context.notify();
    }

    fn add_local_directory(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        };
        let chosen = context.prompt_for_paths(options);
        let shell = self.shell.clone();
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(directory) = paths.into_iter().next() else {
                return;
            };
            let directory_text = directory.to_string_lossy().into_owned();
            this.update_in(context, |this, window, context| {
                if !this.library.local_directories.iter().any(|d| d == &directory_text) {
                    this.library.local_directories.push(directory_text.clone());
                    this.persist_library();
                }
                let directory_for_shell = directory_text.clone();
                let shell = shell.clone();
                window.defer(context, move |_, context| {
                    if let Some(shell) = shell.upgrade() {
                        shell.update(context, |shell, _| {
                            shell.settings.chart_browser_local_directory = directory_for_shell;
                        });
                    }
                });
                this.local_folder_filter = Some(directory_text);
                this.collection = BrowserCollection::Local;
                this.start_local_scan(context);
            })
            .ok();
        })
        .detach();
    }

    fn remove_local_directory(&mut self, directory: &str, context: &mut Context<Self>) {
        self.library.local_directories.retain(|d| d != directory);
        if self.local_folder_filter.as_deref() == Some(directory) {
            self.local_folder_filter = None;
        }
        self.persist_library();
        self.start_local_scan(context);
    }

    fn set_work_in_progress_status(&mut self, path: &str, status: WorkInProgressStatus, context: &mut Context<Self>) {
        if let Some(work_in_progress) = self.library.work_in_progress_charts.iter_mut().find(|w| w.path == path) {
            work_in_progress.status = status;
            work_in_progress.updated_unix = now_unix();
            self.persist_library();
            self.rebuild_rows(context);
            context.notify();
        }
    }

    fn toggle_work_in_progress_pin(&mut self, path: &str, context: &mut Context<Self>) {
        if let Some(work_in_progress) = self.library.work_in_progress_charts.iter_mut().find(|w| w.path == path) {
            work_in_progress.pinned = !work_in_progress.pinned;
            self.persist_library();
            self.rebuild_rows(context);
            context.notify();
        }
    }

    fn remove_work_in_progress(&mut self, path: &str, context: &mut Context<Self>) {
        self.library.work_in_progress_charts.retain(|w| w.path != path);
        self.persist_library();
        self.status_notice = Some("Removed from WIP list (file kept on disk)".into());
        self.rebuild_rows(context);
        context.notify();
    }

    fn duplicate_work_in_progress(&mut self, path: &str, context: &mut Context<Self>) {
        let Some(source) = self
            .library
            .work_in_progress_charts
            .iter()
            .find(|w| w.path == path)
            .cloned()
        else {
            return;
        };
        let source_path = PathBuf::from(&source.path);
        let Ok(bytes) = fs::read(&source_path) else {
            self.status_notice = Some("Could not read source WIP file".into());
            context.notify();
            return;
        };
        let extension = source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("mgxc");
        let destination = unique_work_in_progress_path(&format!("{} copy", source.title), extension);
        if let Err(error) = super::replace_file(&destination, &bytes) {
            self.status_notice = Some(format!("Duplicate failed: {error}"));
            context.notify();
            return;
        }
        let destination_text = destination.to_string_lossy().into_owned();
        let copy = WorkInProgressChartEntry {
            path: destination_text.clone(),
            title: format!("{} (Copy)", source.title),
            updated_unix: now_unix(),
            pinned: false,
            ..source
        };
        self.library.upsert_work_in_progress(copy);
        self.persist_library();
        self.selected = Some(SelectedItem::WorkInProgress(destination_text));
        self.status_notice = Some("Duplicated WIP chart".into());
        self.rebuild_rows(context);
        context.notify();
    }

    fn track_local_in_work_in_progress(&mut self, path: &str, context: &mut Context<Self>) {
        let entry = if let Some(&index) = self.local_by_path.get(path) {
            let l = &self.local_charts[index];
            WorkInProgressChartEntry {
                path: l.path_text.clone(),
                title: l.title.clone(),
                artist: l.artist.clone(),
                designer: l.designer.clone(),
                difficulty: l.difficulty.clone(),
                level: l.level.clone(),
                bpm: l.bpm,
                jacket_path: l
                    .jacket_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().into_owned()),
                status: WorkInProgressStatus::Charting,
                source_song_id: None,
                updated_unix: now_unix(),
                pinned: false,
            }
        } else {
            let p = Path::new(path);
            let title = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled")
                .to_owned();
            WorkInProgressChartEntry {
                path: path.to_owned(),
                title,
                artist: String::new(),
                designer: String::new(),
                difficulty: String::new(),
                level: String::new(),
                bpm: None,
                jacket_path: None,
                status: WorkInProgressStatus::Charting,
                source_song_id: None,
                updated_unix: now_unix(),
                pinned: false,
            }
        };
        let work_in_progress_path = entry.path.clone();
        self.library.upsert_work_in_progress(entry);
        self.persist_library();
        self.collection = BrowserCollection::WorkInProgress;
        self.selected = Some(SelectedItem::WorkInProgress(work_in_progress_path));
        self.status_notice = Some("Added to WIP Charts".into());
        self.rebuild_rows(context);
        context.notify();
    }

    fn save_current_as_work_in_progress(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let result = shell.update(context, |shell, _| shell.save_current_chart_to_work_in_progress());
        match result {
            Ok(entry) => {
                let path = entry.path.clone();
                self.library.upsert_work_in_progress(entry);
                self.persist_library();
                self.collection = BrowserCollection::WorkInProgress;
                self.selected = Some(SelectedItem::WorkInProgress(path));
                self.status_notice = Some("Saved current chart to WIP Charts".into());
                self.rebuild_rows(context);
                context.notify();
            }
            Err(error) => {
                self.status_notice = Some(error);
                context.notify();
            }
        }
        let _ = window;
    }

    fn fork_chunithm_to_work_in_progress(
        &mut self,
        song: &MusicEntry,
        fumen: &FumenEntry,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        match load_chunithm_chart_entry(song, fumen, &self.data_directory) {
            Ok((chart, _)) => {
                let slug = format!("{}_{}", song.title, difficulty_short(fumen.difficulty));
                let destination = unique_work_in_progress_path(&slug, "mgxc");
                if let Err(error) = super::replace_file(&destination, &mgxc::write(&chart)) {
                    self.status_notice = Some(format!("Fork failed: {error}"));
                    context.notify();
                    return;
                }
                let entry = work_in_progress_entry_from_chart(&chart, &destination, Some(song.number));
                self.library.upsert_work_in_progress(entry);
                self.library.record_local_recent(&destination.to_string_lossy());
                self.persist_library();
                self.open_local_chart(destination, window, context);
            }
            Err(error) => {
                self.status_notice = Some(error);
                context.notify();
            }
        }
    }

    fn copy_local_to_work_in_progress(&mut self, path: &str, window: &mut Window, context: &mut Context<Self>) {
        let source = PathBuf::from(path);
        match super::read_chart(&source) {
            Ok((mut chart, imported)) => {
                let _ = super::hydrate_chart_assets(&mut chart, &source, imported, &self.data_directory);
                let title = if chart.metadata.title.trim().is_empty() {
                    source.file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("chart")
                        .to_owned()
                } else {
                    chart.metadata.title.clone()
                };
                let destination = unique_work_in_progress_path(&title, "mgxc");
                if let Err(error) = super::replace_file(&destination, &mgxc::write(&chart)) {
                    self.status_notice = Some(format!("Copy to WIP failed: {error}"));
                    context.notify();
                    return;
                }
                let entry = work_in_progress_entry_from_chart(&chart, &destination, None);
                self.library.upsert_work_in_progress(entry);
                self.library.record_local_recent(&destination.to_string_lossy());
                self.persist_library();
                self.open_local_chart(destination, window, context);
            }
            Err(error) => {
                self.status_notice = Some(format!("Cannot copy chart: {error}"));
                context.notify();
            }
        }
    }

    fn pick_random(&mut self, context: &mut Context<Self>) {
        if self.rows.is_empty() {
            return;
        }
        self.random_state = self
            .random_state
            .wrapping_mul(random::MULTIPLIER)
            .wrapping_add(random::INCREMENT);
        let index =
            usize::try_from((self.random_state >> random::DISCARDED_BITS) % u64::try_from(self.rows.len()).unwrap_or(1))
                .unwrap_or(0);
        if let Some(row) = self.rows.get(index) {
            self.selected = self.selection_for_row(row);
            self.scroll.scroll_to_item(index, ScrollStrategy::Center);
            context.notify();
        }
    }

    fn open_selected(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let Some(selection) = self.selected.clone() else {
            return;
        };
        match selection {
            SelectedItem::Chunithm(song_id) => {
                if let Some(catalog) = self.catalog.clone()
                    && let Some(song) = catalog.music.iter().find(|m| m.number == song_id)
                {
                    let fumen = self
                        .difficulty_filter
                        .and_then(|difficulty| song.fumens.iter().find(|f| f.difficulty == difficulty))
                        .or_else(|| {
                            song.fumens
                                .iter()
                                .find(|f| f.difficulty == Difficulty::Master)
                        })
                        .or_else(|| {
                            if self.hide_worlds_end {
                                song.fumens
                                    .iter()
                                    .rfind(|f| f.difficulty != Difficulty::WorldsEnd)
                            } else {
                                song.fumens.last()
                            }
                        })
                        .or_else(|| song.fumens.last());
                    if let Some(fumen) = fumen {
                        self.open_fumen(song, fumen, window, context);
                    }
                }
            }
            SelectedItem::WorkInProgress(path) | SelectedItem::Local(path) => {
                self.open_local_chart(PathBuf::from(path), window, context);
            }
        }
    }

    fn open_local_chart(&mut self, path: PathBuf, window: &mut Window, context: &mut Context<Self>) {
        self.stop_preview();
        let path_text = path.to_string_lossy().into_owned();
        self.library.record_local_recent(&path_text);
        if let Some(work_in_progress) = self
            .library
            .work_in_progress_charts
            .iter_mut()
            .find(|w| w.path == path_text)
        {
            work_in_progress.updated_unix = now_unix();
        }
        self.persist_library();
        let shell = self.shell.clone();
        crate::design::close_dialog(window, context);
        window.defer(context, move |window, context| {
            if let Some(shell) = shell.upgrade() {
                shell.update(context, |shell, context| {
                    shell.open_local_chart_path(path, window, context);
                });
            }
        });
    }

    fn open_fumen(
        &mut self,
        song: &MusicEntry,
        fumen: &FumenEntry,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.stop_preview();
        let song_clone = song.clone();
        let fumen_clone = fumen.clone();
        let shell = self.shell.clone();
        crate::design::close_dialog(window, context);
        window.defer(context, move |window, context| {
            if let Some(shell) = shell.upgrade() {
                shell.update(context, |shell, context| {
                    shell.settings.add_chart_browser_recent(song_clone.number);
                    shell.open_chunithm_music_chart(&song_clone, &fumen_clone, window, context);
                });
            }
        });
    }

    fn close(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.stop_preview();
        crate::design::close_dialog(window, context);
    }

    fn open_preferences(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.stop_preview();
        let shell = self.shell.clone();
        crate::design::close_dialog(window, context);
        window.defer(context, move |window, context| {
            if let Some(shell) = shell.upgrade() {
                shell.update(context, |shell, context| {
                    shell.open_preference_dialog(false, window, context);
                });
            }
        });
    }

    fn move_selection(&mut self, delta: isize, context: &mut Context<Self>) {
        if self.rows.is_empty() {
            return;
        }
        let current = self.selected_row_index().unwrap_or(0);
        let length = self.rows.len();
        let next = if delta < 0 {
            current.saturating_sub(delta.unsigned_abs())
        } else {
            (current + delta.unsigned_abs()).min(length - 1)
        };
        if let Some(row) = self.rows.get(next) {
            self.selected = self.selection_for_row(row);
            self.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
            context.notify();
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => {
                self.close(window, context);
                context.stop_propagation();
            }
            "down" => {
                self.move_selection(1, context);
                context.stop_propagation();
            }
            "up" => {
                self.move_selection(-1, context);
                context.stop_propagation();
            }
            "enter" => {
                self.open_selected(window, context);
                context.stop_propagation();
            }
            _ => {}
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "navigation rail holds M3 Expressive Extended FAB, pill destinations, and bottom utility actions"
    )]
    fn render_sidebar(&self, context: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let category_count = self.catalog.as_ref().map_or(0, |c| c.music.len());
        let work_in_progress_count = self.library.work_in_progress_charts.len();
        let favorite_count = self.favorites.len() + self.library.local_favorites.len();
        let local_count = self.local_charts.len();
        let recent_count = self.recent.len() + self.library.local_recent.len();
        let random_disabled = self.rows.is_empty();

        let navigation_items = [
            (BrowserCollection::Catalog, category_count),
            (BrowserCollection::WorkInProgress, work_in_progress_count),
            (BrowserCollection::Favorites, favorite_count),
            (BrowserCollection::Local, local_count),
            (BrowserCollection::Recent, recent_count),
        ];

        let navigation_row = |id: gpui::ElementId, icon: IconName, label: &'static str, active: bool| {
            div()
                .id(id)
                .h(px(navigation_row::HEIGHT))
                .px(px(navigation_row::SIDE_PADDING))
                .rounded_full()
                .flex()
                .items_center()
                .gap(px(navigation_row::ICON_GAP))
                .cursor_pointer()
                .bg(if active {
                    palette.accent_container
                } else {
                    gpui::transparent_black()
                })
                .hover(move |s| {
                    if active {
                        s.bg(m3_tonal_hover(palette.accent_container))
                    } else {
                        s.bg(palette.hover)
                    }
                })
                .child(
                    svg()
                        .path(icon.path())
                        .size(px(size::ICON_LG))
                        .flex_none()
                        .text_color(if active {
                            palette.on_accent_container
                        } else {
                            palette.text_secondary
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .type_body()
                        .font_weight(if active {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(if active {
                            palette.on_accent_container
                        } else {
                            palette.text_secondary
                        })
                        .truncate()
                        .child(label),
                )
        };

        div()
            .w(px(SIDEBAR_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .min_h_0()
            .gap(px(navigation_row::SPACING))
            .child(
                div()
                    .id("cb-save-wip")
                    .flex_none()
                    .h(px(save_button::HEIGHT))
                    .mb(px(save_button::BOTTOM_MARGIN))
                    .px(px(save_button::SIDE_PADDING))
                    .rounded(px(radius::CARD))
                    .bg(palette.accent)
                    .flex()
                    .items_center()
                    .gap(px(save_button::ICON_GAP))
                    .cursor_pointer()
                    .hover(|s| s.bg(palette.accent_hover))
                    .active(|s| s.bg(palette.accent_pressed))
                    .on_click(
                        context.listener(|this, _, window, context| this.save_current_as_work_in_progress(window, context)),
                    )
                    .child(
                        svg()
                            .path(IconName::Save.path())
                            .size(px(size::ICON_LG))
                            .flex_none()
                            .text_color(palette.on_accent),
                    )
                    .child(
                        div()
                            .type_body()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(palette.on_accent)
                            .truncate()
                            .child(i18n::ui("Save as WIP", "WIP保存")),
                    ),
            )
            .children(
                navigation_items
                    .into_iter()
                    .enumerate()
                    .map(|(index, (browser_collection, count))| {
                        let active = self.collection == browser_collection;
                        navigation_row(
                            ("cb-nav", index).into(),
                            browser_collection.icon(),
                            browser_collection.label(),
                            active,
                        )
                        .on_click(context.listener(move |this, _, _, context| {
                            this.collection = browser_collection;
                            this.status_notice = None;
                            this.rebuild_rows(context);
                            context.notify();
                        }))
                        .child(
                            div()
                                .flex_none()
                                .type_metadata()
                                .tabular()
                                .text_color(if active {
                                    palette.on_accent_container
                                } else {
                                    palette.text_muted
                                })
                                .child(count.to_string()),
                        )
                    }),
            )
            .child(div().flex_1())
            .child(
                navigation_row(
                    "cb-random".into(),
                    IconName::Shuffle,
                    i18n::ui("Random", "ランダム"),
                    false,
                )
                .when(random_disabled, |d| d.opacity(DISABLED_OPACITY))
                .when(!random_disabled, |d| {
                    d.on_click(context.listener(|this, _, _, context| this.pick_random(context)))
                }),
            )
            .child(
                navigation_row(
                    "cb-prefs-side".into(),
                    IconName::Settings,
                    i18n::ui("Game folder", "データフォルダ"),
                    false,
                )
                .on_click(context.listener(|this, _, window, context| this.open_preferences(window, context))),
            )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "renders M3 Expressive pill filter chip bar for all five collections"
    )]
    fn render_filters(&self, context: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let show_catalog_filters = matches!(self.collection, BrowserCollection::Catalog)
            || (matches!(
                self.collection,
                BrowserCollection::Favorites | BrowserCollection::Recent
            ) && self.source_filter != SourceFilter::Local);
        let entity = context.entity().downgrade();
        let has_filters = self.has_active_filters();

        let mut bar = div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(chip::SPACING));

        if matches!(
            self.collection,
            BrowserCollection::Favorites | BrowserCollection::Recent
        ) {
            let sources = [
                (SourceFilter::All, "All sources"),
                (SourceFilter::Chunithm, "Chunithm"),
                (SourceFilter::Local, "Local & WIP"),
            ];
            let labels: Vec<gpui::SharedString> =
                sources.iter().map(|(_, l)| (*l).into()).collect();
            let current = sources
                .iter()
                .find(|(s, _)| *s == self.source_filter)
                .map_or("All sources", |(_, l)| *l);
            let value_short = match self.source_filter {
                SourceFilter::All => "All",
                SourceFilter::Chunithm => "Chunithm",
                SourceFilter::Local => "Local & WIP",
            };
            let entity = entity.clone();
            bar = bar.child(
                Select::dropdown("cb-dd-source", labels, current, move |index, _, context| {
                    if let Some((source, _)) = sources.get(index).copied()
                        && let Some(this) = entity.upgrade()
                    {
                        this.update(context, |this, context| {
                            this.source_filter = source;
                            this.rebuild_rows(context);
                            context.notify();
                        });
                    }
                })
                .expressive_chip(
                    "Source",
                    value_short,
                    self.source_filter != SourceFilter::All,
                )
                .menu_min_w(px(menu_size::SOURCE_MIN_WIDTH)),
            );
        }

        if show_catalog_filters {
            let difficulties: [(Option<Difficulty>, &str, &str); 7] = [
                (None, "All difficulties", "All"),
                (Some(Difficulty::Basic), "Basic (BAS)", "BAS"),
                (Some(Difficulty::Advanced), "Advanced (ADV)", "ADV"),
                (Some(Difficulty::Expert), "Expert (EXP)", "EXP"),
                (Some(Difficulty::Master), "Master (MAS)", "MAS"),
                (Some(Difficulty::Ultima), "Ultima (ULT)", "ULT"),
                (Some(Difficulty::WorldsEnd), "World's End (WE)", "WE"),
            ];
            let difficulty_labels: Vec<gpui::SharedString> =
                difficulties.iter().map(|(_, full, _)| (*full).into()).collect();
            let current_difficulty = difficulties
                .iter()
                .find(|(d, _, _)| *d == self.difficulty_filter)
                .map_or(("All difficulties", "All"), |(_, full, short)| (*full, *short));
            let e_difficulty = entity.clone();
            bar = bar.child(
                Select::dropdown(
                    "cb-dd-diff",
                    difficulty_labels,
                    current_difficulty.0,
                    move |index, _, context| {
                        if let Some((difficulty, _, _)) = difficulties.get(index).copied()
                            && let Some(this) = e_difficulty.upgrade()
                        {
                            this.update(context, |this, context| {
                                this.difficulty_filter = difficulty;
                                if difficulty == Some(Difficulty::WorldsEnd) && this.hide_worlds_end {
                                    this.hide_worlds_end = false;
                                    this.library.hide_worlds_end = false;
                                    this.persist_library();
                                }
                                this.rebuild_rows(context);
                                context.notify();
                            });
                        }
                    },
                )
                .expressive_chip("Difficulty", current_difficulty.1, self.difficulty_filter.is_some())
                .menu_min_w(px(menu_size::DIFFICULTY_MIN_WIDTH)),
            );

            let level_options: Vec<Option<LevelBucket>> = std::iter::once(None)
                .chain(self.levels.iter().copied().map(Some))
                .collect();
            let level_labels: Vec<gpui::SharedString> = level_options
                .iter()
                .map(|level_bucket| {
                    level_bucket.map_or_else(|| "All levels".to_owned(), LevelBucket::label)
                        .into()
                })
                .collect();
            let current_level_full = self
                .level_filter
                .map_or_else(|| "All levels".to_owned(), LevelBucket::label);
            let current_level_short = self
                .level_filter
                .map_or_else(|| "All".to_owned(), |b| format!("Lv {}", b.label()));
            let e_level = entity.clone();
            bar = bar.child(
                Select::dropdown(
                    "cb-dd-level",
                    level_labels,
                    &current_level_full,
                    move |index, _, context| {
                        if let Some(&choice) = level_options.get(index)
                            && let Some(this) = e_level.upgrade()
                        {
                            this.update(context, |this, context| {
                                this.level_filter = choice;
                                this.rebuild_rows(context);
                                context.notify();
                            });
                        }
                    },
                )
                .expressive_chip("Level", current_level_short, self.level_filter.is_some())
                .menu_min_w(px(menu_size::LEVEL_MIN_WIDTH))
                .menu_max_h(px(menu_size::LEVEL_MAX_HEIGHT)),
            );

            if self.collection == BrowserCollection::Catalog && !self.genres.is_empty() {
                let genre_options: Vec<Option<String>> = std::iter::once(None)
                    .chain(self.genres.iter().cloned().map(Some))
                    .collect();
                let genre_labels: Vec<gpui::SharedString> = genre_options
                    .iter()
                    .map(|g| g.clone().unwrap_or_else(|| "All genres".into()).into())
                    .collect();
                let current_genre_full = self.genre_filter.as_deref().unwrap_or("All genres");
                let current_genre_short = self.genre_filter.as_deref().unwrap_or("All");
                let e_genre = entity.clone();
                bar = bar.child(
                    Select::dropdown(
                        "cb-dd-genre",
                        genre_labels,
                        current_genre_full,
                        move |index, _, context| {
                            if let Some(choice) = genre_options.get(index).cloned()
                                && let Some(this) = e_genre.upgrade()
                            {
                                this.update(context, |this, context| {
                                    this.genre_filter = choice;
                                    this.rebuild_rows(context);
                                    context.notify();
                                });
                            }
                        },
                    )
                    .expressive_chip("Genre", current_genre_short, self.genre_filter.is_some())
                    .menu_min_w(px(menu_size::GENRE_MIN_WIDTH)),
                );
            }
        }

        if self.collection == BrowserCollection::WorkInProgress {
            let statuses: [(Option<WorkInProgressStatus>, &str); 5] = [
                (None, "Any status"),
                (Some(WorkInProgressStatus::Draft), "Draft"),
                (Some(WorkInProgressStatus::Charting), "Charting"),
                (Some(WorkInProgressStatus::Playtest), "Playtest"),
                (Some(WorkInProgressStatus::Ready), "Ready"),
            ];
            let status_labels: Vec<gpui::SharedString> =
                statuses.iter().map(|(_, l)| (*l).into()).collect();
            let current_status_full = self
                .work_in_progress_status_filter
                .map_or("Any status", WorkInProgressStatus::label);
            let current_status_short = self.work_in_progress_status_filter.map_or("All", WorkInProgressStatus::label);
            let e_status = entity.clone();
            bar = bar
                .child(
                    Select::dropdown(
                        "cb-dd-wip-st",
                        status_labels,
                        current_status_full,
                        move |index, _, context| {
                            if let Some((work_in_progress_status, _)) = statuses.get(index).copied()
                                && let Some(this) = e_status.upgrade()
                            {
                                this.update(context, |this, context| {
                                    this.work_in_progress_status_filter = work_in_progress_status;
                                    this.rebuild_rows(context);
                                    context.notify();
                                });
                            }
                        },
                    )
                    .expressive_chip("Status", current_status_short, self.work_in_progress_status_filter.is_some())
                    .menu_min_w(px(menu_size::STATUS_MIN_WIDTH)),
                )
                .child(
                    m3_filter_chip("cb-wip-pin", "Pinned", self.work_in_progress_pinned_only).on_click(
                        context.listener(|this, _, _, context| {
                            this.work_in_progress_pinned_only = !this.work_in_progress_pinned_only;
                            this.rebuild_rows(context);
                            context.notify();
                        }),
                    ),
                );
        }

        if self.collection == BrowserCollection::Local {
            let folder_options: Vec<Option<String>> = std::iter::once(None)
                .chain(self.library.local_directories.iter().cloned().map(Some))
                .collect();
            let folder_labels: Vec<gpui::SharedString> = folder_options
                .iter()
                .map(|directory| {
                    directory.as_deref()
                        .map_or_else(
                            || "All folders".to_owned(),
                            |d| {
                                Path::new(d)
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or(d)
                                    .to_owned()
                            },
                        )
                        .into()
                })
                .collect();
            let current_folder_full =
                self.local_folder_filter
                    .as_deref()
                    .map_or("All folders", |d| {
                        Path::new(d)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or(d)
                    });
            let current_folder_short = self.local_folder_filter.as_deref().map_or("All", |d| {
                Path::new(d)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(d)
            });
            let e_directory = entity.clone();

            let format_options: Vec<Option<String>> = std::iter::once(None)
                .chain(LOCAL_CHART_EXTENSIONS.iter().map(|&e| Some(e.to_owned())))
                .collect();
            let format_labels: Vec<gpui::SharedString> = format_options
                .iter()
                .map(|extension| {
                    extension.as_deref()
                        .map_or_else(|| "All formats".to_owned(), str::to_ascii_uppercase)
                        .into()
                })
                .collect();
            let current_format_full = self
                .local_format_filter
                .as_deref()
                .map_or_else(|| "All formats".to_owned(), str::to_ascii_uppercase);
            let current_format_short = self
                .local_format_filter
                .as_deref()
                .map_or_else(|| "All".to_owned(), str::to_ascii_uppercase);
            let e_format = entity.clone();
            let selected_folder_to_remove = self.local_folder_filter.clone();
            let rescan_disabled = self.library.local_directories.is_empty() || self.scanning_local;

            bar = bar
                .child(
                    m3_action_chip(
                        "cb-add-dir",
                        IconName::Plus,
                        Some(i18n::ui("Add folder", "フォルダ追加")),
                        false,
                    )
                    .on_click(context.listener(|this, _, window, context| this.add_local_directory(window, context))),
                )
                .child(
                    m3_action_chip("cb-rescan", IconName::RotateCw, None, rescan_disabled)
                        .tooltip(|_, context| crate::chrome::hint("Rescan", context))
                        .when(!rescan_disabled, |d| {
                            d.on_click(context.listener(|this, _, _, context| this.start_local_scan(context)))
                        }),
                )
                .when(!self.library.local_directories.is_empty(), |d| {
                    d.child(
                        Select::dropdown(
                            "cb-dd-folder",
                            folder_labels,
                            current_folder_full,
                            move |index, _, context| {
                                if let Some(choice) = folder_options.get(index).cloned()
                                    && let Some(this) = e_directory.upgrade()
                                {
                                    this.update(context, |this, context| {
                                        this.local_folder_filter = choice;
                                        this.rebuild_rows(context);
                                        context.notify();
                                    });
                                }
                            },
                        )
                        .expressive_chip(
                            "Folder",
                            current_folder_short,
                            self.local_folder_filter.is_some(),
                        )
                        .menu_min_w(px(menu_size::FOLDER_MIN_WIDTH)),
                    )
                })
                .when_some(selected_folder_to_remove, |d, directory_remove| {
                    d.child(
                        m3_action_chip("cb-rm-dir", IconName::Trash, None, false)
                            .tooltip(|_, context| crate::chrome::hint("Remove folder", context))
                            .on_click(context.listener(move |this, _, _, context| {
                                this.remove_local_directory(&directory_remove, context);
                            })),
                    )
                })
                .child(
                    Select::dropdown(
                        "cb-dd-format",
                        format_labels,
                        &current_format_full,
                        move |index, _, context| {
                            if let Some(choice) = format_options.get(index).cloned()
                                && let Some(this) = e_format.upgrade()
                            {
                                this.update(context, |this, context| {
                                    this.local_format_filter = choice;
                                    this.rebuild_rows(context);
                                    context.notify();
                                });
                            }
                        },
                    )
                    .expressive_chip(
                        "Format",
                        current_format_short,
                        self.local_format_filter.is_some(),
                    )
                    .menu_min_w(px(menu_size::FORMAT_MIN_WIDTH)),
                );
        }

        bar = bar.child(
            m3_filter_chip(
                "cb-hide-we",
                i18n::ui("Hide World's End", "WORLD'S END非表示"),
                self.hide_worlds_end,
            )
            .on_click(context.listener(|this, _, _, context| {
                this.hide_worlds_end = !this.hide_worlds_end;
                if this.hide_worlds_end && this.difficulty_filter == Some(Difficulty::WorldsEnd) {
                    this.difficulty_filter = None;
                }
                this.library.hide_worlds_end = this.hide_worlds_end;
                this.persist_library();
                this.rebuild_rows(context);
                context.notify();
            })),
        );

        bar.when(has_filters, |d| {
            d.child(
                div()
                    .id("cb-reset-filters")
                    .h(px(chip::HEIGHT))
                    .px(px(chip::SIDE_PADDING))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .gap(px(chip::CONTENT_GAP))
                    .cursor_pointer()
                    .type_metadata()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(palette.text_secondary)
                    .hover(|s| s.bg(palette.hover).text_color(palette.text))
                    .on_click(context.listener(|this, _, window, context| this.clear_filters(window, context)))
                    .child(
                        svg()
                            .path(IconName::X.path())
                            .size(px(size::ICON_SM))
                            .text_color(palette.text_secondary),
                    )
                    .child(i18n::ui("Reset", "リセット")),
            )
        })
    }

    #[expect(
        clippy::too_many_lines,
        reason = "virtualized list renders M3 Expressive rounded cards for CHUNITHM, WIP, and Local charts"
    )]
    fn render_list(&self, context: &mut Context<Self>) -> impl IntoElement {
        let count = self.rows.len();

        if count == 0 {
            let (icon, title, description, call_to_action): (
                IconName,
                &str,
                &str,
                Option<(&str, BrowserCollection)>,
            ) = match self.collection {
                BrowserCollection::Catalog
                    if self.catalog.as_ref().is_none_or(|c| c.music.is_empty()) =>
                {
                    (
                        IconName::FolderOpen,
                        i18n::ui("No game folder set", "データフォルダが未設定"),
                        i18n::ui(
                            "Choose your CHUNITHM folder in Settings to browse official songs, covers, and audio previews.",
                            "環境設定でCHUNITHMデータフォルダを設定すると、全譜面を閲覧できます。",
                        ),
                        Some((
                            i18n::ui("Set game folder", "データフォルダを設定"),
                            BrowserCollection::Catalog,
                        )),
                    )
                }
                BrowserCollection::WorkInProgress if self.library.work_in_progress_charts.is_empty() => (
                    IconName::Pencil,
                    i18n::ui("No WIP charts yet", "WIP譜面はまだありません"),
                    i18n::ui(
                        "Save your current chart as a WIP or fork any CHUNITHM difficulty to start drafting.",
                        "編集中の譜面を保存するか、既存の譜面をWIPに複製してください。",
                    ),
                    Some((i18n::ui("Save as WIP", "WIP保存"), BrowserCollection::WorkInProgress)),
                ),
                BrowserCollection::Local if self.library.local_directories.is_empty() => (
                    IconName::FolderOpen,
                    i18n::ui("No folders added", "ローカルフォルダが未追加"),
                    i18n::ui(
                        "Add a folder to browse .mgxc, .c2s, .sus, .ugc, .usc, .scp, and .mgcf charts.",
                        "ローカル譜面フォルダを追加して .mgxc/.c2s/.sus/.ugc/.usc/.scp/.mgcf を閲覧できます。",
                    ),
                    Some((
                        i18n::ui("Add folder", "フォルダを追加"),
                        BrowserCollection::Local,
                    )),
                ),
                BrowserCollection::Local if self.scanning_local => (
                    IconName::CircleNotch,
                    i18n::ui("Scanning folders…", "スキャン中…"),
                    i18n::ui(
                        "Indexing chart headers and cover artwork in your local directories.",
                        "ローカルフォルダ内の譜面情報を読み込んでいます。",
                    ),
                    None,
                ),
                _ => (
                    IconName::MagnifyingGlass,
                    i18n::ui("No matching charts", "一致する譜面がありません"),
                    i18n::ui(
                        "Try adjusting your search query or clearing active filters.",
                        "検索キーワードやフィルタ条件を変更してみてください。",
                    ),
                    None,
                ),
            };
            let action = call_to_action.map(|(label, kind)| {
                Button::new("cb-empty-cta")
                    .primary()
                    .action()
                    .label(label)
                    .on_click(context.listener(move |this, _, window, context| match kind {
                        BrowserCollection::Catalog => this.open_preferences(window, context),
                        BrowserCollection::WorkInProgress => {
                            this.save_current_as_work_in_progress(window, context);
                        }
                        BrowserCollection::Local => this.add_local_directory(window, context),
                        _ => {}
                    }))
                    .into_any_element()
            });
            return div()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .flex_col()
                .child(empty_state(icon, title, description, action))
                .into_any_element();
        }

        let show_difficulty_columns = self.collection == BrowserCollection::Catalog;
        let list = uniform_list(
            "chart-browser-unified-list",
            count,
            context.processor(|this, range: std::ops::Range<usize>, _window, context| {
                this.queue_jackets_for_range(range.clone(), context);
                let palette = ui();
                let unselected_background = gpui::transparent_black();
                let unselected_hover = palette.hover;
                let selected_background = palette.selected;
                let selected_hover = m3_tonal_hover(palette.interactive);
                range
                    .map(|row_index| {
                        let row = this.rows[row_index].clone();
                        let is_selected = this.selection_for_row(&row) == this.selected;
                        let card_background = if is_selected {
                            selected_background
                        } else {
                            unselected_background
                        };
                        let row_group: gpui::SharedString = format!("cb-row-grp-{row_index}").into();

                        match row {
                            ListRow::Chunithm(song_index) => {
                                let Some(catalog) = this.catalog.as_ref() else {
                                    return div().h(px(ROW_HEIGHT)).into_any_element();
                                };
                                let song = catalog.music[song_index].clone();
                                let song_id = song.number;
                                let cue_id = song.cue_id;
                                let is_favorite = this.favorites.contains(&song_id);
                                let is_playing = this.preview_song_id == Some(song_id);
                                let is_loading_audio = this.preview_loading_id == Some(song_id);
                                let jacket = song
                                    .jacket_path
                                    .as_ref()
                                    .and_then(|p| this.jackets.get(p))
                                    .and_then(Option::as_ref)
                                    .cloned();

                                // Align standard difficulties into 5 compact tonal columns (`BAS`..`ULT`)
                                // so level numbers line up cleanly under the column header without repeating prefixes.
                                let is_we_only = song.fumens.iter().all(|f| f.difficulty == Difficulty::WorldsEnd);
                                let difficulty_row = if is_we_only {
                                    let pills: Vec<_> = song
                                        .fumens
                                        .iter()
                                        .enumerate()
                                        .map(|(fi, fumen)| {
                                            let s = song.clone();
                                            let f = fumen.clone();
                                            let label = if song.we_tag.is_empty() {
                                                format!("★{}", fumen.level_text)
                                            } else {
                                                format!("★{} {}", fumen.level_text, song.we_tag)
                                            };
                                            let tip: gpui::SharedString = if song.we_tag.is_empty() {
                                                format!("Open WORLD'S END ★{}", fumen.level_text).into()
                                            } else {
                                                format!("Open WORLD'S END ★{} {}", fumen.level_text, song.we_tag).into()
                                            };
                                            difficulty_pill_button(
                                                ("cb-fumen", row_index * PILL_IDS_PER_ROW + fi),
                                                fumen.difficulty,
                                                label,
                                                None,
                                            )
                                            .px(px(pill_padding::WORLDS_END))
                                            .tooltip(move |_, context| crate::chrome::hint(tip.clone(), context))
                                            .on_click(context.listener(
                                                move |this, _, window, context| {
                                                    context.stop_propagation();
                                                    this.open_fumen(&s, &f, window, context);
                                                },
                                            ))
                                        })
                                        .collect();
                                    div()
                                        .flex_none()
                                        .w(px(DIFFICULTY_GRID_WIDTH))
                                        .flex()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(DIFFICULTY_PILL_GAP))
                                        .children(pills)
                                } else {
                                    let slots = [
                                        Difficulty::Basic,
                                        Difficulty::Advanced,
                                        Difficulty::Expert,
                                        Difficulty::Master,
                                        Difficulty::Ultima,
                                    ];
                                    let cells: Vec<gpui::AnyElement> = slots
                                        .into_iter()
                                        .enumerate()
                                        .map(|(slot_index, target)| {
                                            if let Some(fumen) = song.fumens.iter().find(|f| f.difficulty == target) {
                                                let s = song.clone();
                                                let f = fumen.clone();
                                                let tip: gpui::SharedString = format!(
                                                    "Open {} {}",
                                                    difficulty_full(fumen.difficulty),
                                                    fumen.level_text
                                                )
                                                .into();
                                                difficulty_pill_button(
                                                    ("cb-fumen", row_index * PILL_IDS_PER_ROW + slot_index),
                                                    fumen.difficulty,
                                                    fumen.level_text.clone(),
                                                    Some(DIFFICULTY_PILL_WIDTH),
                                                )
                                                .tooltip(move |_, context| crate::chrome::hint(tip.clone(), context))
                                                .on_click(context.listener(move |this, _, window, context| {
                                                    context.stop_propagation();
                                                    this.open_fumen(&s, &f, window, context);
                                                }))
                                                .into_any_element()
                                            } else {
                                                div()
                                                    .flex_none()
                                                    .w(px(DIFFICULTY_PILL_WIDTH))
                                                    .h(px(DIFFICULTY_PILL_HEIGHT))
                                                    .into_any_element()
                                            }
                                        })
                                        .collect();
                                    div()
                                        .flex_none()
                                        .w(px(DIFFICULTY_GRID_WIDTH))
                                        .flex()
                                        .items_center()
                                        .gap(px(DIFFICULTY_PILL_GAP))
                                        .children(cells)
                                };

                                let subtitle = if song.genre.is_empty() {
                                    song.artist.clone()
                                } else {
                                    format!("{} · {}", song.artist, song.genre)
                                };

                                let preview_active = is_playing || is_loading_audio;
                                let preview_icon = if is_playing {
                                    IconName::Square
                                } else if is_loading_audio {
                                    IconName::CircleNotch
                                } else {
                                    IconName::Play
                                };
                                let preview_tip: &'static str = if is_playing {
                                    "Stop preview"
                                } else {
                                    "Preview audio"
                                };
                                let thumb_overlay_group = row_group.clone();
                                let star_hover_group = row_group.clone();

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .py(px(ROW_CARD_MARGIN))
                                    .child(
                                        div()
                                            .id(("cb-row", row_index))
                                            .group(row_group)
                                            .relative()
                                            .size_full()
                                            .pl(px(row_card::LEFT_PADDING))
                                            .pr(px(row_card::RIGHT_PADDING))
                                            .rounded(px(radius::CONTROL))
                                            .bg(card_background)
                                            .flex()
                                            .items_center()
                                            .gap(px(row_card::GAP))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(selected_hover)
                                                } else {
                                                    s.bg(unselected_hover)
                                                }
                                            })
                                            .on_click(context.listener(move |this, ev: &ClickEvent, window, context| {
                                                this.selected = Some(SelectedItem::Chunithm(song_id));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, context);
                                                } else {
                                                    context.notify();
                                                }
                                            }))
                                            .child(
                                                div()
                                                    .id(("cb-prev", row_index))
                                                    .relative()
                                                    .flex_none()
                                                    .w(px(JACKET_ROW_PX))
                                                    .h(px(JACKET_ROW_PX))
                                                    .rounded(px(radius::SMALL))
                                                    .overflow_hidden()
                                                    .when(preview_active, |d| {
                                                        d.border_2().border_color(palette.accent)
                                                    })
                                                    .cursor_pointer()
                                                    .tooltip(move |_, context| crate::chrome::hint(preview_tip, context))
                                                    .on_click(context.listener(move |this, _, _, context| {
                                                        context.stop_propagation();
                                                        this.toggle_preview(song_id, cue_id, context);
                                                    }))
                                                    .child(row_thumb(jacket, "CHU", CHUNITHM_BADGE_COLOR))
                                                    .child(
                                                        div()
                                                            .absolute()
                                                            .inset_0()
                                                            .bg(gpui::black().opacity(row_card::PREVIEW_SCRIM_OPACITY))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .when(!preview_active, |d| {
                                                                d.opacity(0.0)
                                                                    .group_hover(thumb_overlay_group, |s| s.opacity(1.0))
                                                            })
                                                            .child(
                                                                svg()
                                                                    .path(preview_icon.path())
                                                                    .size(px(size::ICON))
                                                                    .flex_none()
                                                                    .text_color(gpui::white()),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(row_card::TEXT_GAP))
                                                    .child(
                                                        div()
                                                            .type_body()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(if is_playing {
                                                                palette.accent
                                                            } else {
                                                                palette.text
                                                            })
                                                            .truncate()
                                                            .child(song.title),
                                                    )
                                                    .child(
                                                        div()
                                                            .type_metadata()
                                                            .text_color(palette.text_muted)
                                                            .truncate()
                                                            .child(subtitle),
                                                    ),
                                            )
                                            .child(difficulty_row)
                                            .child(
                                                favorite_star(("cb-fav", row_index), is_favorite, star_hover_group)
                                                    .on_click(context.listener(move |this, _, window, context| {
                                                        context.stop_propagation();
                                                        this.toggle_chunithm_favorite(song_id, window, context);
                                                    })),
                                            ),
                                    )
                                    .into_any_element()
                            }
                            ListRow::WorkInProgress(work_in_progress_index) => {
                                let work_in_progress = this.library.work_in_progress_charts[work_in_progress_index].clone();
                                let path_selection = work_in_progress.path.clone();
                                let path_favorite = work_in_progress.path.clone();
                                let is_favorite = this.library.is_local_favorite(&work_in_progress.path);
                                let jacket = work_in_progress
                                    .jacket_path
                                    .as_deref()
                                    .and_then(|p| this.jackets.get(Path::new(p)))
                                    .and_then(Option::as_ref)
                                    .cloned();
                                let subtitle = format_work_in_progress_subtitle(&work_in_progress);
                                let (status_bg, status_fg) = tonal_badge_colors(work_in_progress.status.color());
                                let star_hover_group = row_group.clone();

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .py(px(ROW_CARD_MARGIN))
                                    .child(
                                        div()
                                            .id(("cb-row", row_index))
                                            .group(row_group)
                                            .relative()
                                            .size_full()
                                            .pl(px(row_card::LEFT_PADDING))
                                            .pr(px(row_card::RIGHT_PADDING))
                                            .rounded(px(radius::CONTROL))
                                            .bg(card_background)
                                            .flex()
                                            .items_center()
                                            .gap(px(row_card::GAP))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(selected_hover)
                                                } else {
                                                    s.bg(unselected_hover)
                                                }
                                            })
                                            .on_click(context.listener(move |this, ev: &ClickEvent, window, context| {
                                                this.selected = Some(SelectedItem::WorkInProgress(path_selection.clone()));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, context);
                                                } else {
                                                    context.notify();
                                                }
                                            }))
                                            .child(row_thumb(jacket, "WIP", work_in_progress.status.color()))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(row_card::TEXT_GAP))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(row_card::TITLE_GAP))
                                                            .when(work_in_progress.pinned, |d| {
                                                                d.child(
                                                                    div()
                                                                        .px(px(pill_padding::PINNED_SIDE))
                                                                        .py(px(pill_padding::PINNED_VERTICAL))
                                                                        .rounded_full()
                                                                        .bg(palette.interactive)
                                                                        .flex()
                                                                        .items_center()
                                                                        .child(
                                                                            svg()
                                                                                .path(IconName::PushPin.path())
                                                                                .size(px(size::ICON_SM))
                                                                                .flex_none()
                                                                                .text_color(palette.text_secondary),
                                                                        ),
                                                                )
                                                            })
                                                            .child(
                                                                div()
                                                                    .type_body()
                                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                                    .text_color(palette.text)
                                                                    .truncate()
                                                                    .child(work_in_progress.title),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .type_metadata()
                                                            .text_color(palette.text_muted)
                                                            .truncate()
                                                            .child(subtitle),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_none()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(row_card::PILL_GAP))
                                                    .when(!work_in_progress.level.is_empty(), |d| {
                                                        d.child(
                                                            div()
                                                                .h(px(DIFFICULTY_PILL_HEIGHT))
                                                                .px(px(pill_padding::LEVEL))
                                                                .rounded(px(radius::SMALL))
                                                                .bg(palette.interactive)
                                                                .flex()
                                                                .items_center()
                                                                .type_caption()
                                                                .tabular()
                                                                .text_color(palette.text_secondary)
                                                                .child(
                                                                    format!("{} {}", work_in_progress.difficulty, work_in_progress.level)
                                                                        .trim()
                                                                        .to_owned(),
                                                                ),
                                                        )
                                                    })
                                                    .child(
                                                        div()
                                                            .h(px(DIFFICULTY_PILL_HEIGHT))
                                                            .px(px(pill_padding::STATUS))
                                                            .rounded(px(radius::SMALL))
                                                            .bg(status_bg)
                                                            .flex()
                                                            .items_center()
                                                            .type_caption()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(status_fg)
                                                            .child(work_in_progress.status.label()),
                                                    ),
                                            )
                                            .child(
                                                favorite_star(("cb-fav", row_index), is_favorite, star_hover_group)
                                                    .on_click(context.listener(move |this, _, _, context| {
                                                        context.stop_propagation();
                                                        this.toggle_local_favorite(&path_favorite, context);
                                                    })),
                                            ),
                                    )
                                    .into_any_element()
                            }
                            ListRow::Local(local_index) => {
                                let entry = this.local_charts[local_index].clone();
                                let path_selection = entry.path_text.clone();
                                let path_favorite = entry.path_text.clone();
                                let is_favorite = this.library.is_local_favorite(&entry.path_text);
                                let jacket = entry
                                    .jacket_path
                                    .as_ref()
                                    .and_then(|p| this.jackets.get(p))
                                    .and_then(Option::as_ref)
                                    .cloned();
                                let extension_upper = entry.extension.to_ascii_uppercase();
                                let subtitle = format_local_subtitle(&entry);
                                let (ext_bg, ext_fg) = tonal_badge_colors(extension_badge_color(&entry.extension));
                                let star_hover_group = row_group.clone();

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .py(px(ROW_CARD_MARGIN))
                                    .child(
                                        div()
                                            .id(("cb-row", row_index))
                                            .group(row_group)
                                            .relative()
                                            .size_full()
                                            .pl(px(row_card::LEFT_PADDING))
                                            .pr(px(row_card::RIGHT_PADDING))
                                            .rounded(px(radius::CONTROL))
                                            .bg(card_background)
                                            .flex()
                                            .items_center()
                                            .gap(px(row_card::GAP))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(selected_hover)
                                                } else {
                                                    s.bg(unselected_hover)
                                                }
                                            })
                                            .on_click(context.listener(move |this, ev: &ClickEvent, window, context| {
                                                this.selected = Some(SelectedItem::Local(path_selection.clone()));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, context);
                                                } else {
                                                    context.notify();
                                                }
                                            }))
                                            .child(row_thumb(jacket, &extension_upper, extension_badge_color(&entry.extension)))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(row_card::TEXT_GAP))
                                                    .child(
                                                        div()
                                                            .type_body()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(palette.text)
                                                            .truncate()
                                                            .child(entry.title),
                                                    )
                                                    .child(
                                                        div()
                                                            .type_metadata()
                                                            .text_color(palette.text_muted)
                                                            .truncate()
                                                            .child(subtitle),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_none()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(row_card::PILL_GAP))
                                                    .when(!entry.level.is_empty(), |d| {
                                                        d.child(
                                                            div()
                                                                .h(px(DIFFICULTY_PILL_HEIGHT))
                                                                .px(px(pill_padding::LEVEL))
                                                                .rounded(px(radius::SMALL))
                                                                .bg(palette.interactive)
                                                                .flex()
                                                                .items_center()
                                                                .type_caption()
                                                                .tabular()
                                                                .text_color(palette.text_secondary)
                                                                .child(
                                                                    format!("{} {}", entry.difficulty, entry.level)
                                                                        .trim()
                                                                        .to_owned(),
                                                                ),
                                                        )
                                                    })
                                                    .child(
                                                        div()
                                                            .h(px(DIFFICULTY_PILL_HEIGHT))
                                                            .px(px(pill_padding::FORMAT))
                                                            .rounded(px(radius::SMALL))
                                                            .bg(ext_bg)
                                                            .flex()
                                                            .items_center()
                                                            .type_caption()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(ext_fg)
                                                            .child(extension_upper),
                                                    ),
                                            )
                                            .child(
                                                favorite_star(("cb-fav", row_index), is_favorite, star_hover_group)
                                                    .on_click(context.listener(move |this, _, _, context| {
                                                        context.stop_propagation();
                                                        this.toggle_local_favorite(&path_favorite, context);
                                                    })),
                                            ),
                                    )
                                    .into_any_element()
                            }
                            ListRow::PathFallback(path) => {
                                let p = Path::new(&path);
                                let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or(&path).to_owned();
                                let extension = p.extension().and_then(|s| s.to_str()).unwrap_or("file").to_ascii_lowercase();
                                let path_selection = path.clone();
                                let path_favorite = path.clone();
                                let is_favorite = this.library.is_local_favorite(&path);
                                let star_hover_group = row_group.clone();

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .py(px(ROW_CARD_MARGIN))
                                    .child(
                                        div()
                                            .id(("cb-row", row_index))
                                            .group(row_group)
                                            .relative()
                                            .size_full()
                                            .pl(px(row_card::LEFT_PADDING))
                                            .pr(px(row_card::RIGHT_PADDING))
                                            .rounded(px(radius::CONTROL))
                                            .bg(card_background)
                                            .flex()
                                            .items_center()
                                            .gap(px(row_card::GAP))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(selected_hover)
                                                } else {
                                                    s.bg(unselected_hover)
                                                }
                                            })
                                            .on_click(context.listener(move |this, ev: &ClickEvent, window, context| {
                                                this.selected = Some(SelectedItem::Local(path_selection.clone()));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, context);
                                                } else {
                                                    context.notify();
                                                }
                                            }))
                                            .child(row_thumb(None, &extension.to_ascii_uppercase(), extension_badge_color(&extension)))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(row_card::TEXT_GAP))
                                                    .child(
                                                        div()
                                                            .type_body()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(palette.text)
                                                            .truncate()
                                                            .child(name),
                                                    )
                                                    .child(
                                                        div()
                                                            .type_metadata()
                                                            .text_color(palette.text_muted)
                                                            .truncate()
                                                            .child(path),
                                                    ),
                                            )
                                            .child(
                                                favorite_star(("cb-fav", row_index), is_favorite, star_hover_group)
                                                    .on_click(context.listener(move |this, _, _, context| {
                                                        context.stop_propagation();
                                                        this.toggle_local_favorite(&path_favorite, context);
                                                    })),
                                            ),
                                    )
                                    .into_any_element()
                            }
                        }
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();

        let palette = ui();
        let base_scroll = self.scroll.0.borrow().base_handle.clone();
        let column_header = show_difficulty_columns.then(|| {
            let columns = ["BAS", "ADV", "EXP", "MAS", "ULT"];
            div()
                .flex_none()
                .w_full()
                .pl(px(row_card::LEFT_PADDING))
                .pr(px(row_card::RIGHT_PADDING + size::SCROLLBAR + 4.0))
                .pb_1()
                .border_b_1()
                .border_color(palette.border)
                .flex()
                .items_center()
                .gap(px(row_card::GAP))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .type_caption()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(palette.text_muted)
                        .child(i18n::ui("Song", "楽曲")),
                )
                .child(
                    div()
                        .flex_none()
                        .w(px(DIFFICULTY_GRID_WIDTH))
                        .flex()
                        .items_center()
                        .gap(px(DIFFICULTY_PILL_GAP))
                        .children(columns.into_iter().map(|label| {
                            div()
                                .flex_none()
                                .w(px(DIFFICULTY_PILL_WIDTH))
                                .flex()
                                .justify_center()
                                .type_caption()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(palette.text_muted)
                                .child(label)
                        })),
                )
                .child(div().flex_none().w(px(row_card::STAR_BUTTON_SIZE)))
        });

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap_1()
            .children(column_header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .flex()
                    .flex_row()
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .child(list),
                    )
                    .child(
                        div()
                            .flex_none()
                            .h_full()
                            .py_1()
                            .child(crate::scroll_frame::VerticalScrollbar::new(
                                "cb-list-scrollbar",
                                base_scroll,
                            )),
                    ),
            )
            .into_any_element()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "inspector shows M3 Expressive hero sheet, segmented difficulty list, and actions for CHUNITHM, WIP, or Local selection"
    )]
    fn render_inspector(&self, context: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let container = div()
            .id("cb-inspector")
            .w(px(INSPECTOR_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(SHEET_PADDING))
            .gap(px(inspector::GROUP_GAP))
            .rounded(px(radius::OVERLAY))
            .bg(palette.base);

        match &self.selected {
            Some(SelectedItem::Chunithm(song_id)) => {
                let Some(song) = self
                    .catalog
                    .as_ref()
                    .and_then(|c| c.music.iter().find(|m| m.number == *song_id))
                    .cloned()
                else {
                    return Self::render_empty_inspector(container);
                };
                let is_favorite = self.favorites.contains(&song.number);
                let is_playing = self.preview_song_id == Some(song.number);
                let is_loading_audio = self.preview_loading_id == Some(song.number);
                let jacket = song
                    .jacket_path
                    .as_ref()
                    .and_then(|p| this_jacket(&self.jackets, p));
                let folder = song
                    .fumens
                    .first()
                    .and_then(|f| f.c2s_path.parent())
                    .map(Path::to_path_buf);

                let visible_fumens: Vec<&FumenEntry> = song
                    .fumens
                    .iter()
                    .filter(|f| !self.hide_worlds_end || f.difficulty != Difficulty::WorldsEnd)
                    .collect();
                let fumen_count = visible_fumens.len();
                let (outer_r, inner_r) = (px(radius::CARD), px(radius::XS));
                let fumen_cards = visible_fumens.into_iter().enumerate().map(|(fi, fumen)| {
                    let first = fi == 0;
                    let last = fi + 1 == fumen_count;
                    let s_open = song.clone();
                    let f_open = fumen.clone();
                    let s_fork = song.clone();
                    let f_fork = fumen.clone();
                    let color = difficulty_bar_color(fumen.difficulty);
                    let difficulty_title = if fumen.difficulty == Difficulty::WorldsEnd {
                        if song.we_tag.is_empty() {
                            format!("WORLD'S END ★{}", fumen.level_text)
                        } else {
                            format!("WORLD'S END ★{} {}", fumen.level_text, song.we_tag)
                        }
                    } else {
                        format!("{} {}", difficulty_full(fumen.difficulty), fumen.level_text)
                    };
                    let cc_label = if fumen.chart_constant > 0.0 {
                        format!("Const {:.1}", fumen.chart_constant)
                    } else {
                        fumen
                            .c2s_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("")
                            .to_owned()
                    };

                    div()
                        .id(("cb-insp-diff", fi))
                        .flex_none()
                        .w_full()
                        .pl(px(difficulty_card::LEFT_PADDING))
                        .pr(px(difficulty_card::RIGHT_PADDING))
                        .py(px(difficulty_card::VERTICAL_PADDING))
                        .rounded_t(if first { outer_r } else { inner_r })
                        .rounded_b(if last { outer_r } else { inner_r })
                        .bg(palette.interactive)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(difficulty_card::BUTTON_GAP))
                        .cursor_pointer()
                        .hover(move |s| s.bg(m3_tonal_hover(palette.interactive)))
                        .on_click(context.listener(move |this, _, window, context| {
                            this.open_fumen(&s_open, &f_open, window, context);
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(difficulty_card::COLOR_BAR_GAP))
                                .child(
                                    div()
                                        .flex_none()
                                        .w(px(difficulty_card::COLOR_BAR_WIDTH))
                                        .h(px(difficulty_card::COLOR_BAR_HEIGHT))
                                        .rounded_full()
                                        .bg(color),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(difficulty_card::TEXT_GAP))
                                        .child(
                                            div()
                                                .type_body()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .truncate()
                                                .child(difficulty_title),
                                        )
                                        .child(
                                            div()
                                                .type_metadata()
                                                .tabular()
                                                .truncate()
                                                .child(cc_label),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id(("cb-fork-wip", fi))
                                .flex_none()
                                .h(px(fork_button::HEIGHT))
                                .px(px(fork_button::SIDE_PADDING))
                                .rounded_full()
                                .bg(palette.focus)
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(fork_button::ICON_GAP))
                                .cursor_pointer()
                                .hover(|s| s.bg(palette.hover))
                                .active(|s| s.bg(palette.pressed))
                                .tooltip(|_, context| crate::chrome::hint("Fork to WIP", context))
                                .on_click(context.listener(move |this, _, window, context| {
                                    context.stop_propagation();
                                    this.fork_chunithm_to_work_in_progress(&s_fork, &f_fork, window, context);
                                }))
                                .child(
                                    svg()
                                        .path(IconName::Copy.path())
                                        .size(px(size::ICON_SM))
                                        .flex_none()
                                        .text_color(palette.text_secondary),
                                )
                                .child(
                                    div()
                                        .type_metadata()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(palette.text)
                                        .whitespace_nowrap()
                                        .child("WIP"),
                                ),
                        )
                });

                let sid = song.number;
                let cid = song.cue_id;
                let (bgm_icon, bgm_label) = if is_playing {
                    (IconName::Square, "Stop")
                } else if is_loading_audio {
                    (IconName::CircleNotch, "Loading…")
                } else {
                    (IconName::Play, "Preview")
                };
                let meta_line = if song.genre.is_empty() {
                    format!("#{:04}", song.number)
                } else {
                    format!("{} · #{:04}", song.genre, song.number)
                };

                container
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(inspector::CARD_PADDING))
                            .rounded(px(radius::CARD))
                            .bg(palette.interactive)
                            .flex()
                            .items_start()
                            .gap(px(inspector::COVER_GAP))
                            .child(inspector_cover(jacket, "CHU", CHUNITHM_BADGE_COLOR))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(inspector::TEXT_GAP))
                                    .child(
                                        div()
                                            .type_section()
                                            .text_color(palette.text)
                                            .child(song.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .type_metadata()
                                            .text_color(palette.text_secondary)
                                            .child(song.artist.clone()),
                                    )
                                    .child(
                                        div()
                                            .pt_1()
                                            .type_metadata()
                                            .tabular()
                                            .text_color(palette.text_muted)
                                            .child(meta_line),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(inspector::SONG_ACTIONS_GAP))
                            .child(
                                m3_tonal_pill_button(
                                    "cb-insp-bgm",
                                    Some(bgm_icon),
                                    bgm_label,
                                    is_playing,
                                    px(button::HEIGHT),
                                )
                                .flex_1()
                                .on_click(context.listener(
                                    move |this, _, _, context| this.toggle_preview(sid, cid, context),
                                )),
                            )
                            .child(
                                m3_favorite_circle_button("cb-insp-fav", is_favorite, px(button::CIRCLE_SIZE))
                                    .tooltip(|_, context| crate::chrome::hint("Favorite", context))
                                    .on_click(context.listener(move |this, _, window, context| {
                                        this.toggle_chunithm_favorite(sid, window, context);
                                    })),
                            )
                            .when_some(folder, |d, directory| {
                                d.child(
                                    m3_icon_circle_button(
                                        "cb-insp-dir",
                                        IconName::ExternalLink,
                                        px(button::CIRCLE_SIZE),
                                    )
                                    .tooltip(|_, context| crate::chrome::hint("Reveal folder", context))
                                    .on_click(move |_, _, _| reveal_in_file_manager(&directory)),
                                )
                            }),
                    )
                    .child(section_label(i18n::ui("Difficulties", "難易度")))
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(difficulty_card::SPACING))
                            .children(fumen_cards),
                    )
            }
            Some(SelectedItem::WorkInProgress(path)) => {
                let Some(work_in_progress) = self
                    .library
                    .work_in_progress_charts
                    .iter()
                    .find(|w| w.path == *path)
                    .cloned()
                else {
                    return Self::render_empty_inspector(container);
                };
                let is_favorite = self.library.is_local_favorite(&work_in_progress.path);
                let jacket = work_in_progress
                    .jacket_path
                    .as_deref()
                    .and_then(|p| self.jackets.get(Path::new(p)))
                    .and_then(Option::as_ref)
                    .cloned();
                let open_path = PathBuf::from(&work_in_progress.path);
                let reveal_path = open_path.clone();
                let p_favorite = work_in_progress.path.clone();
                let p_pin = work_in_progress.path.clone();
                let path_to_duplicate = work_in_progress.path.clone();
                let path_to_remove = work_in_progress.path.clone();

                let status_count = WorkInProgressStatus::ALL.len();
                let status_buttons = WorkInProgressStatus::ALL.into_iter().enumerate().map(|(i, work_in_progress_status)| {
                    let active = work_in_progress.status == work_in_progress_status;
                    let p_status = work_in_progress.path.clone();
                    let segment = div()
                        .id(("cb-insp-st", i))
                        .flex_1()
                        .h(px(status_segment::HEIGHT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .bg(if active {
                            tonal_badge_colors(work_in_progress_status.color()).0
                        } else {
                            palette.interactive
                        })
                        .type_caption()
                        .font_weight(if active {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(if active {
                            tonal_badge_colors(work_in_progress_status.color()).1
                        } else {
                            palette.text_secondary
                        })
                        .hover(move |s| {
                            if active {
                                s
                            } else {
                                s.bg(m3_tonal_hover(palette.interactive)).text_color(palette.text)
                            }
                        })
                        .on_click(
                            context.listener(move |this, _, _, context| this.set_work_in_progress_status(&p_status, work_in_progress_status, context)),
                        )
                        .child(work_in_progress_status.label());
                    if i == 0 {
                        segment.rounded_l_full().rounded_r(px(radius::XS))
                    } else if i + 1 == status_count {
                        segment.rounded_l(px(radius::XS)).rounded_r_full()
                    } else {
                        segment.rounded(px(radius::XS))
                    }
                });

                let mut meta_parts = Vec::new();
                if !work_in_progress.level.is_empty() {
                    meta_parts.push(
                        format!("{} {}", work_in_progress.difficulty, work_in_progress.level)
                            .trim()
                            .to_owned(),
                    );
                }
                if let Some(bpm) = work_in_progress.bpm {
                    meta_parts.push(format!("{bpm:.0} BPM"));
                }
                meta_parts.push(format_relative_time(work_in_progress.updated_unix));
                let meta_line = meta_parts.join(" · ");

                container
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(inspector::CARD_PADDING))
                            .rounded(px(radius::CARD))
                            .bg(palette.interactive)
                            .flex()
                            .items_start()
                            .gap(px(inspector::COVER_GAP))
                            .child(inspector_cover(
                                jacket,
                                work_in_progress.status.label(),
                                work_in_progress.status.color(),
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(inspector::TEXT_GAP))
                                    .child(
                                        div()
                                            .type_section()
                                            .text_color(palette.text)
                                            .child(work_in_progress.title.clone()),
                                    )
                                    .when(!work_in_progress.artist.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .type_metadata()
                                                .text_color(palette.text_secondary)
                                                .child(work_in_progress.artist.clone()),
                                        )
                                    })
                                    .child(
                                        div()
                                            .pt_1()
                                            .type_metadata()
                                            .tabular()
                                            .text_color(palette.text_muted)
                                            .child(meta_line),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(status_segment::LABEL_GAP))
                            .child(section_label(i18n::ui("Status", "ステータス")))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(status_segment::SPACING))
                                    .children(status_buttons),
                            ),
                    )
                    .child(
                        m3_filled_pill_button(
                            "cb-wip-open",
                            Some(IconName::Play),
                            i18n::ui("Open", "開く"),
                            px(button::HEIGHT),
                        )
                        .w_full()
                        .on_click(context.listener(
                            move |this, _, window, context| {
                                this.open_local_chart(open_path.clone(), window, context);
                            },
                        )),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(inspector::FILE_ACTIONS_GAP))
                            .child(
                                m3_tonal_pill_button(
                                    "cb-wip-pin-btn",
                                    Some(IconName::PushPin),
                                    if work_in_progress.pinned { "Pinned" } else { "Pin" },
                                    work_in_progress.pinned,
                                    px(button::FILE_ACTION_HEIGHT),
                                )
                                .flex_1()
                                .on_click(context.listener(
                                    move |this, _, _, context| this.toggle_work_in_progress_pin(&p_pin, context),
                                )),
                            )
                            .child(
                                m3_favorite_circle_button("cb-wip-fav-btn", is_favorite, px(button::CIRCLE_SIZE))
                                    .tooltip(|_, context| crate::chrome::hint("Favorite", context))
                                    .on_click(context.listener(move |this, _, _, context| {
                                        this.toggle_local_favorite(&p_favorite, context);
                                    })),
                            )
                            .child(
                                m3_icon_circle_button("cb-wip-dup", IconName::Copy, px(button::CIRCLE_SIZE))
                                    .tooltip(|_, context| crate::chrome::hint("Duplicate", context))
                                    .on_click(context.listener(move |this, _, _, context| {
                                        this.duplicate_work_in_progress(&path_to_duplicate, context);
                                    })),
                            )
                            .child(
                                m3_icon_circle_button("cb-wip-rev", IconName::ExternalLink, px(button::CIRCLE_SIZE))
                                    .tooltip(|_, context| crate::chrome::hint("Reveal file", context))
                                    .on_click(move |_, _, _| reveal_in_file_manager(&reveal_path)),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(inspector::CARD_PADDING))
                            .rounded(px(radius::CARD))
                            .bg(palette.interactive)
                            .flex()
                            .flex_col()
                            .gap(px(inspector::DETAILS_GAP))
                            .when(!work_in_progress.designer.is_empty(), |d| {
                                d.child(kv_row("Designer", &work_in_progress.designer))
                            })
                            .when_some(work_in_progress.source_song_id, |d, id| {
                                d.child(kv_row("Forked from", &format!("CHUNITHM #{id:04}")))
                            })
                            .child(kv_row(
                                "File",
                                Path::new(&work_in_progress.path)
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or(&work_in_progress.path),
                            )),
                    )
                    .child(
                        div()
                            .id("cb-wip-remove")
                            .flex_none()
                            .w_full()
                            .h(px(remove_button::HEIGHT))
                            .px(px(remove_button::SIDE_PADDING))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(remove_button::ICON_GAP))
                            .cursor_pointer()
                            .type_metadata()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(palette.text_secondary)
                            .hover(|s| s.bg(palette.hover).text_color(palette.text))
                            .on_click(context.listener(move |this, _, _, context| this.remove_work_in_progress(&path_to_remove, context)))
                            .child(
                                svg()
                                    .path(IconName::Trash.path())
                                    .size(px(size::ICON_SM))
                                    .flex_none()
                                    .text_color(palette.text_secondary),
                            )
                            .child(i18n::ui("Remove from WIP", "WIPから外す")),
                    )
            }
            Some(SelectedItem::Local(path)) => {
                let path_text = path.clone();
                let local = self
                    .local_by_path
                    .get(&path_text)
                    .and_then(|&i| self.local_charts.get(i))
                    .cloned();
                let is_favorite = self.library.is_local_favorite(&path_text);
                let is_work_in_progress = self.library.work_in_progress_charts.iter().any(|w| w.path == path_text);
                let open_path = PathBuf::from(&path_text);
                let reveal_path = open_path.clone();

                let (
                    title,
                    artist,
                    designer,
                    extension,
                    difficulty,
                    level,
                    bpm,
                    folder,
                    modified,
                    size_bytes,
                    jacket,
                ) = if let Some(l) = local {
                    let j = l
                        .jacket_path
                        .as_ref()
                        .and_then(|p| self.jackets.get(p))
                        .and_then(Option::as_ref)
                        .cloned();
                    (
                        l.title,
                        l.artist,
                        l.designer,
                        l.extension,
                        l.difficulty,
                        l.level,
                        l.bpm,
                        l.folder,
                        l.modified_unix,
                        l.file_size,
                        j,
                    )
                } else {
                    let p = Path::new(&path_text);
                    (
                        p.file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Chart")
                            .to_owned(),
                        String::new(),
                        String::new(),
                        p.extension()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_ascii_lowercase(),
                        String::new(),
                        String::new(),
                        None,
                        p.parent()
                            .map(|d| d.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        0,
                        0,
                        None,
                    )
                };

                let p_favorite = path_text.clone();
                let p_copy = path_text.clone();
                let p_track = path_text.clone();
                let mut meta_parts = Vec::new();
                if !extension.is_empty() {
                    meta_parts.push(extension.to_ascii_uppercase());
                }
                if !level.is_empty() {
                    meta_parts.push(format!("{difficulty} {level}").trim().to_owned());
                }
                if let Some(b) = bpm {
                    meta_parts.push(format!("{b:.0} BPM"));
                }
                let meta_line = meta_parts.join(" · ");

                container
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(inspector::CARD_PADDING))
                            .rounded(px(radius::CARD))
                            .bg(palette.interactive)
                            .flex()
                            .items_start()
                            .gap(px(inspector::COVER_GAP))
                            .child(inspector_cover(
                                jacket,
                                &extension.to_ascii_uppercase(),
                                extension_badge_color(&extension),
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(inspector::TEXT_GAP))
                                    .child(
                                        div()
                                            .type_section()
                                            .text_color(palette.text)
                                            .child(title),
                                    )
                                    .when(!artist.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .type_metadata()
                                                .text_color(palette.text_secondary)
                                                .child(artist),
                                        )
                                    })
                                    .when(!meta_line.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .pt_1()
                                                .type_metadata()
                                                .tabular()
                                                .text_color(palette.text_muted)
                                                .child(meta_line),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        m3_filled_pill_button(
                            "cb-loc-open",
                            Some(IconName::Play),
                            i18n::ui("Open", "開く"),
                            px(button::HEIGHT),
                        )
                        .w_full()
                        .on_click(context.listener(
                            move |this, _, window, context| {
                                this.open_local_chart(open_path.clone(), window, context);
                            },
                        )),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(inspector::FILE_ACTIONS_GAP))
                            .child(
                                m3_tonal_pill_button(
                                    "cb-loc-copy-wip",
                                    Some(IconName::Copy),
                                    i18n::ui("Copy to WIP", "WIPに複製"),
                                    false,
                                    px(button::FILE_ACTION_HEIGHT),
                                )
                                .flex_1()
                                .on_click(context.listener(
                                    move |this, _, window, context| {
                                        this.copy_local_to_work_in_progress(&p_copy, window, context);
                                    },
                                )),
                            )
                            .child(
                                m3_favorite_circle_button("cb-loc-fav", is_favorite, px(button::CIRCLE_SIZE))
                                    .tooltip(|_, context| crate::chrome::hint("Favorite", context))
                                    .on_click(context.listener(move |this, _, _, context| {
                                        this.toggle_local_favorite(&p_favorite, context);
                                    })),
                            )
                            .child(
                                m3_icon_circle_button("cb-loc-rev", IconName::ExternalLink, px(button::CIRCLE_SIZE))
                                    .tooltip(|_, context| crate::chrome::hint("Reveal file", context))
                                    .on_click(move |_, _, _| reveal_in_file_manager(&reveal_path)),
                            ),
                    )
                    .when(!is_work_in_progress, |d| {
                        d.child(
                            m3_tonal_pill_button(
                                "cb-loc-track-wip",
                                Some(IconName::Pencil),
                                i18n::ui("Track in WIP", "WIPに登録"),
                                false,
                                px(button::TRACK_HEIGHT),
                            )
                            .w_full()
                            .on_click(context.listener(
                                move |this, _, _, context| this.track_local_in_work_in_progress(&p_track, context),
                            )),
                        )
                    })
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(inspector::CARD_PADDING))
                            .rounded(px(radius::CARD))
                            .bg(palette.interactive)
                            .flex()
                            .flex_col()
                            .gap(px(inspector::DETAILS_GAP))
                            .when(!designer.is_empty(), |d| {
                                d.child(kv_row("Designer", &designer))
                            })
                            .when(!folder.is_empty(), |d| d.child(kv_row("Folder", &folder)))
                            .when(size_bytes > 0, |d| {
                                d.child(kv_row("Size", &format_size(size_bytes)))
                            })
                            .when(modified > 0, |d| {
                                d.child(kv_row("Modified", &format_relative_time(modified)))
                            }),
                    )
            }
            None => Self::render_empty_inspector(container),
        }
    }

    fn render_empty_inspector(container: gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div> {
        let palette = ui();
        container
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .text_center()
                    .px_3()
                    .gap(px(inspector::EMPTY_GAP))
                    .child(
                        div()
                            .size(px(inspector::EMPTY_BADGE_SIZE))
                            .rounded_full()
                            .bg(palette.interactive)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg()
                                    .path(IconName::Music.path())
                                    .size(px(size::ICON_LG))
                                    .text_color(palette.text_secondary),
                            ),
                    )
                    .child(
                        div()
                            .type_section()
                            .text_color(palette.text)
                            .child(i18n::ui("No chart selected", "譜面が未選択")),
                    )
                    .child(
                        div()
                            .type_metadata()
                            .text_color(palette.text_muted)
                            .child(i18n::ui(
                                "Pick a song or chart to inspect its artwork, difficulties, and actions.",
                                "一覧から譜面を選ぶと詳細と操作が表示されます。",
                            )),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .p(px(inspector::CARD_PADDING))
                    .rounded(px(radius::CARD))
                    .bg(palette.interactive)
                    .flex()
                    .flex_col()
                    .gap(px(inspector::DETAILS_GAP))
                    .child(shortcut_row("↑ ↓", i18n::ui("Move", "移動")))
                    .child(shortcut_row("Enter", i18n::ui("Open", "開く")))
                    .child(shortcut_row("Ctrl+Shift+O", i18n::ui("Close", "閉じる"))),
            )
    }
}

impl Focusable for ChartBrowserDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ChartBrowserDialog {
    #[expect(
        clippy::too_many_lines,
        reason = "top-level M3 Expressive 3-pane workspace modal with pill search bar and connected sort group"
    )]
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let is_work_in_progress = self.collection == BrowserCollection::WorkInProgress;
        let use_local_sort = matches!(
            self.collection,
            BrowserCollection::Local | BrowserCollection::WorkInProgress
        );
        let is_recent = self.collection == BrowserCollection::Recent;
        let sort_direction = if use_local_sort {
            self.local_sort_direction
        } else if is_recent {
            self.recent_sort_direction
        } else {
            self.catalog_sort_direction
        };
        let entity = context.entity().downgrade();
        let sort_dropdown = if use_local_sort {
            let labels: Vec<gpui::SharedString> = LocalSortField::ALL
                .iter()
                .map(|f| f.label(is_work_in_progress).into())
                .collect();
            let current = self.local_sort.label(is_work_in_progress);
            let e_sort = entity.clone();
            Select::dropdown("cb-dd-sort-local", labels, current, move |index, _, context| {
                if let Some(&field) = LocalSortField::ALL.get(index)
                    && let Some(this) = e_sort.upgrade()
                {
                    this.update(context, |this, context| {
                        this.local_sort = field;
                        this.rebuild_rows(context);
                        context.notify();
                    });
                }
            })
            .connected_left("Sort", current)
            .menu_min_w(px(menu_size::SORT_MIN_WIDTH))
        } else {
            let options = CatalogSortField::options(is_recent);
            let active_field = if is_recent {
                self.recent_sort
            } else {
                self.catalog_sort
            };
            let labels: Vec<gpui::SharedString> = options.iter().map(|f| f.label().into()).collect();
            let current = active_field.label();
            let e_sort = entity.clone();
            Select::dropdown(
                if is_recent {
                    "cb-dd-sort-recent"
                } else {
                    "cb-dd-sort-cat"
                },
                labels,
                current,
                move |index, _, context| {
                    if let Some(&field) = options.get(index)
                        && let Some(this) = e_sort.upgrade()
                    {
                        this.update(context, |this, context| {
                            if is_recent {
                                this.recent_sort = field;
                            } else {
                                this.catalog_sort = field;
                            }
                            this.rebuild_rows(context);
                            context.notify();
                        });
                    }
                },
            )
            .connected_left("Sort", current)
            .menu_min_w(px(menu_size::SORT_MIN_WIDTH))
        };

        let item_count_text = if self.collection == BrowserCollection::Catalog {
            format!("{} {}", self.rows.len(), if self.rows.len() == 1 { "song" } else { "songs" })
        } else {
            format!("{} {}", self.rows.len(), if self.rows.len() == 1 { "chart" } else { "charts" })
        };

        div()
            .track_focus(&self.focus)
            .on_key_down(context.listener(Self::on_key_down))
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(browser_layout::FOOTER_GAP))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .items_stretch()
                    .gap(px(browser_layout::PANEL_GAP))
                    .child(self.render_sidebar(context))
                    .child(
                        // Center Material 3 Expressive inset workspace sheet
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .p(px(SHEET_PADDING))
                            .rounded(px(radius::OVERLAY))
                            .bg(palette.base)
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .gap(px(browser_layout::CENTER_GAP))
                            .child(
                                // Expressive Collection Header + Connected Split Sort Group
                                div()
                                    .flex_none()
                                    .w_full()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(browser_layout::HEADER_GAP))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .items_center()
                                            .gap_3()
                                            .child(
                                                div()
                                                    .flex_none()
                                                    .size(px(browser_layout::HEADER_BADGE_SIZE))
                                                    .rounded_full()
                                                    .bg(palette.interactive)
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        svg()
                                                            .path(self.collection.icon().path())
                                                            .size(px(size::ICON))
                                                            .text_color(palette.text),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .items_baseline()
                                                    .gap_2()
                                                    .child(
                                                        div()
                                                            .type_section()
                                                            .text_color(palette.text)
                                                            .truncate()
                                                            .child(self.collection.label()),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex_none()
                                                            .type_metadata()
                                                            .tabular()
                                                            .text_color(palette.text_muted)
                                                            .child(item_count_text),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_none()
                                            .flex()
                                            .items_center()
                                            .gap(px(browser_layout::SORT_GROUP_GAP))
                                            .child(sort_dropdown)
                                            .child(
                                                div()
                                                    .id("cb-sort-dir")
                                                    .flex_none()
                                                    .h(px(sort_direction_button::HEIGHT))
                                                    .px(px(sort_direction_button::SIDE_PADDING))
                                                    .rounded_l(px(radius::XS))
                                                    .rounded_r_full()
                                                    .bg(palette.interactive)
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(sort_direction_button::GAP))
                                                    .cursor_pointer()
                                                    .hover(|s| s.bg(palette.focus))
                                                    .on_click(context.listener(move |this, _, _, context| {
                                                        if use_local_sort {
                                                            this.local_sort_direction =
                                                                this.local_sort_direction.toggle();
                                                        } else if is_recent {
                                                            this.recent_sort_direction =
                                                                this.recent_sort_direction.toggle();
                                                        } else {
                                                            this.catalog_sort_direction =
                                                                this.catalog_sort_direction.toggle();
                                                        }
                                                        this.rebuild_rows(context);
                                                        context.notify();
                                                    }))
                                                    .child(
                                                        svg()
                                                            .path(sort_direction.icon().path())
                                                            .size(px(size::ICON_SM))
                                                            .text_color(palette.text_secondary),
                                                    )
                                                    .child(
                                                        div()
                                                            .type_body()
                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                            .whitespace_nowrap()
                                                            .child(sort_direction.label()),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                // M3 Expressive borderless stadium search bar
                                Input::new(&self.search)
                                    .cleanable(true)
                                    .prefix(
                                        svg()
                                            .path(IconName::MagnifyingGlass.path())
                                            .size(px(size::ICON))
                                            .flex_none()
                                            .text_color(palette.text_secondary),
                                    )
                                    .h(px(search_bar::HEIGHT))
                                    .px(px(search_bar::SIDE_PADDING))
                                    .gap_2()
                                    .rounded_full()
                                    .bg(palette.interactive)
                                    .border_0(),
                            )
                            .child(self.render_filters(context))
                            .child(self.render_list(context)),
                    )
                    .child(self.render_inspector(context)),
            )
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(browser_layout::FOOTER_CONTENT_GAP))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px(px(browser_layout::NOTICE_SIDE_PADDING))
                            .type_metadata()
                            .truncate()
                            .when_some(
                                self.status_notice
                                    .clone()
                                    .or_else(|| self.scanning_local.then(|| "Scanning…".into())),
                                gpui::ParentElement::child,
                            ),
                    )
                    .child(
                        Button::new("cb-close")
                            .action()
                            .label(i18n::ui("Close", "閉じる"))
                            .on_click(context.listener(|this, _, window, context| this.close(window, context))),
                    ),
            )
    }
}

fn m3_tonal_hover(base: gpui::Hsla) -> gpui::Hsla {
    let delta = if base.l < 0.5 { TONAL_HOVER_LIGHTNESS_STEP } else { -TONAL_HOVER_LIGHTNESS_STEP };
    gpui::Hsla {
        l: (base.l + delta).clamp(0.0, 1.0),
        ..base
    }
}

fn m3_filled_pill_button(
    id: impl Into<gpui::ElementId>,
    icon: Option<IconName>,
    label: impl Into<gpui::SharedString>,
    height: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .h(height)
        .px(px(button::SIDE_PADDING))
        .rounded_full()
        .bg(palette.accent)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(button::ICON_GAP))
        .cursor_pointer()
        .hover(|s| s.bg(palette.accent_hover))
        .active(|s| s.bg(palette.accent_pressed))
        .when_some(icon, |d, icon_name| {
            d.child(
                svg()
                    .path(icon_name.path())
                    .size(px(size::ICON))
                    .flex_none()
                    .text_color(palette.on_accent),
            )
        })
        .child(
            div()
                .type_body()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(palette.on_accent)
                .whitespace_nowrap()
                .child(label.into()),
        )
}

fn m3_tonal_pill_button(
    id: impl Into<gpui::ElementId>,
    icon: Option<IconName>,
    label: impl Into<gpui::SharedString>,
    active: bool,
    height: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .h(height)
        .px(px(button::SIDE_PADDING))
        .rounded_full()
        .bg(if active {
            palette.accent
        } else {
            palette.interactive
        })
        .flex()
        .items_center()
        .justify_center()
        .gap(px(button::ICON_GAP))
        .cursor_pointer()
        .hover(move |s| {
            if active {
                s.bg(palette.accent_hover)
            } else {
                s.bg(m3_tonal_hover(palette.interactive))
            }
        })
        .active(move |s| {
            if active {
                s.bg(palette.accent_pressed)
            } else {
                s.bg(palette.pressed)
            }
        })
        .when_some(icon, |d, icon_name| {
            d.child(
                svg()
                    .path(icon_name.path())
                    .size(px(size::ICON))
                    .flex_none()
                    .text_color(if active {
                        palette.on_accent
                    } else {
                        palette.text_secondary
                    }),
            )
        })
        .child(
            div()
                .type_body()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if active {
                    palette.on_accent
                } else {
                    palette.text
                })
                .whitespace_nowrap()
                .child(label.into()),
        )
}

fn m3_icon_circle_button(
    id: impl Into<gpui::ElementId>,
    icon: IconName,
    diameter: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .size(diameter)
        .rounded_full()
        .bg(palette.interactive)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(m3_tonal_hover(palette.interactive)))
        .active(|s| s.bg(palette.pressed))
        .child(
            svg()
                .path(icon.path())
                .size(px(size::ICON))
                .text_color(palette.text_secondary),
        )
}

fn m3_favorite_circle_button(
    id: impl Into<gpui::ElementId>,
    is_favorite: bool,
    diameter: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    let gold: gpui::Hsla = rgb(FAVORITE_COLOR).into();
    let base_bg = if is_favorite {
        palette.accent_container
    } else {
        palette.interactive
    };
    div()
        .id(id)
        .flex_none()
        .size(diameter)
        .rounded_full()
        .bg(base_bg)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(m3_tonal_hover(base_bg)))
        .active(|s| s.bg(palette.pressed))
        .child(
            svg()
                .path(
                    if is_favorite {
                        IconName::StarFill
                    } else {
                        IconName::Star
                    }
                    .path(),
                )
                .size(px(size::ICON))
                .text_color(if is_favorite {
                    gold
                } else {
                    palette.text_secondary
                }),
        )
}

fn m3_filter_chip(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    let active_hover = m3_tonal_hover(palette.accent_container);
    div()
        .id(id)
        .h(px(chip::HEIGHT))
        .px(px(chip::SIDE_PADDING))
        .rounded_full()
        .bg(if active {
            palette.accent_container
        } else {
            palette.interactive
        })
        .flex()
        .items_center()
        .gap(px(chip::CONTENT_GAP))
        .cursor_pointer()
        .type_metadata()
        .font_weight(if active {
            gpui::FontWeight::SEMIBOLD
        } else {
            gpui::FontWeight::MEDIUM
        })
        .text_color(if active {
            palette.on_accent_container
        } else {
            palette.text_secondary
        })
        .hover(move |s| {
            if active {
                s.bg(active_hover)
            } else {
                s.bg(palette.focus).text_color(palette.text)
            }
        })
        .when(active, |d| {
            d.child(
                svg()
                    .path(IconName::Check.path())
                    .size(px(size::ICON_SM))
                    .flex_none()
                    .text_color(palette.on_accent_container),
            )
        })
        .child(label.into())
}

fn m3_action_chip(
    id: impl Into<gpui::ElementId>,
    icon: IconName,
    label: Option<&'static str>,
    disabled: bool,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    let has_label = label.is_some();
    div()
        .id(id)
        .h(px(chip::HEIGHT))
        .when(has_label, |d| d.px(px(chip::SIDE_PADDING)))
        .when(!has_label, |d| d.w(px(chip::ICON_ONLY_WIDTH)))
        .rounded_full()
        .bg(palette.interactive)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(chip::CONTENT_GAP))
        .when(disabled, |d| d.opacity(DISABLED_OPACITY))
        .when(!disabled, |d| {
            d.cursor_pointer().hover(|s| s.bg(palette.focus))
        })
        .child(
            svg()
                .path(icon.path())
                .size(px(size::ICON_SM))
                .flex_none()
                .text_color(palette.text_secondary),
        )
        .when_some(label, |d, text| {
            d.child(
                div()
                    .type_metadata()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(palette.text)
                    .whitespace_nowrap()
                    .child(text),
            )
        })
}

fn shortcut_row(keys: &str, action: &str) -> gpui::Div {
    let palette = ui();
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(shortcut::COLUMNS_GAP))
        .child(div().type_metadata().child(action.to_owned()))
        .child(
            div()
                .px(px(shortcut::KEY_SIDE_PADDING))
                .py(px(shortcut::KEY_VERTICAL_PADDING))
                .rounded(px(radius::SMALL))
                .bg(palette.focus)
                .type_caption()
                .text_color(palette.text)
                .child(keys.to_owned()),
        )
}

/// The label over a group in the inspector.
fn section_label(text: &'static str) -> gpui::Div {
    div()
        .flex_none()
        .px(px(inspector::LABEL_SIDE_PADDING))
        .pt(px(inspector::LABEL_TOP_PADDING))
        .type_metadata()
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(text)
}

fn favorite_star(
    id: impl Into<gpui::ElementId>,
    is_favorite: bool,
    row_group: gpui::SharedString,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .size(px(row_card::STAR_BUTTON_SIZE))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(!is_favorite, |d| {
            d.opacity(row_card::IDLE_STAR_OPACITY)
                .group_hover(row_group, |s| s.opacity(1.0))
        })
        .hover(|s| s.bg(palette.hover).opacity(1.0))
        .child(
            svg()
                .path(
                    if is_favorite {
                        IconName::StarFill
                    } else {
                        IconName::Star
                    }
                    .path(),
                )
                .size(px(size::ICON))
                .flex_none()
                .text_color(if is_favorite {
                    rgb(FAVORITE_COLOR).into()
                } else {
                    palette.text_secondary
                }),
        )
}

fn difficulty_pill_button(
    id: impl Into<gpui::ElementId>,
    difficulty: Difficulty,
    label: String,
    fixed_width: Option<f32>,
) -> gpui::Stateful<gpui::Div> {
    let (bg, bg_hover, fg, border) = difficulty_tonal_palette(difficulty);
    div()
        .id(id)
        .flex_none()
        .when_some(fixed_width, |d, w| d.w(px(w)))
        .h(px(DIFFICULTY_PILL_HEIGHT))
        .rounded(px(radius::SMALL))
        .bg(bg)
        .when_some(border, |d, b| d.border_1().border_color(b))
        .flex()
        .items_center()
        .justify_center()
        .type_caption()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .tabular()
        .whitespace_nowrap()
        .text_color(fg)
        .cursor_pointer()
        .hover(move |style| style.bg(bg_hover))
        .child(label)
}

fn this_jacket(
    cache: &HashMap<PathBuf, Option<Arc<RenderImage>>>,
    path: &Path,
) -> Option<Arc<RenderImage>> {
    cache.get(path).and_then(Option::as_ref).cloned()
}

fn row_thumb(jacket: Option<Arc<RenderImage>>, fallback: &str, fallback_color: u32) -> gpui::Div {
    let palette = ui();
    let (badge_bg, badge_fg) = tonal_badge_colors(fallback_color);
    let mut box_element = div()
        .flex_none()
        .w(px(JACKET_ROW_PX))
        .h(px(JACKET_ROW_PX))
        .rounded(px(radius::SMALL))
        .overflow_hidden()
        .bg(palette.interactive)
        .flex()
        .items_center()
        .justify_center();
    if let Some(image) = jacket {
        box_element = box_element.child(img(image).size_full());
    } else {
        box_element = box_element.bg(badge_bg).child(
            div()
                .type_caption()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(badge_fg)
                .child(fallback.to_owned()),
        );
    }
    box_element
}

fn inspector_cover(jacket: Option<Arc<RenderImage>>, badge: &str, badge_color: u32) -> gpui::Div {
    let palette = ui();
    let (badge_bg, badge_fg) = tonal_badge_colors(badge_color);
    let mut frame = div()
        .flex_none()
        .w(px(JACKET_INSPECTOR_PX))
        .h(px(JACKET_INSPECTOR_PX))
        .rounded(px(radius::CARD))
        .overflow_hidden()
        .bg(palette.focus)
        .flex()
        .items_center()
        .justify_center();
    if let Some(image) = jacket {
        frame = frame.child(img(image).size_full());
    } else {
        frame = frame.bg(badge_bg).child(
            div()
                .type_section()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(badge_fg)
                .child(badge.to_owned()),
        );
    }
    frame
}

fn kv_row(key: &str, value: &str) -> gpui::Div {
    let palette = ui();
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(inspector::DETAIL_COLUMNS_GAP))
        .child(div().type_metadata().flex_none().child(key.to_owned()))
        .child(
            div()
                .type_metadata()
                .text_color(palette.text)
                .truncate()
                .child(value.to_owned()),
        )
}

/// Calm tonal palette for a difficulty badge: `(bg, bg_hover, text, optional_border)`.
/// Avoids saturated neon fills while keeping each CHUNITHM difficulty immediately distinguishable
/// in both dark and light themes.
fn difficulty_tonal_palette(
    difficulty: Difficulty,
) -> (gpui::Hsla, gpui::Hsla, gpui::Hsla, Option<gpui::Hsla>) {
    let is_light = mode() == Mode::Light;
    match difficulty {
        Difficulty::Basic => {
            let tint: gpui::Hsla = rgb(if is_light { 0x16_a34a } else { 0x34_d399 }).into();
            let fg: gpui::Hsla = rgb(if is_light { 0x15_803d } else { 0x6e_e7b7 }).into();
            (tint.opacity(if is_light { 0.11 } else { 0.13 }), tint.opacity(if is_light { 0.20 } else { 0.24 }), fg, None)
        }
        Difficulty::Advanced => {
            let tint: gpui::Hsla = rgb(if is_light { 0xd9_7706 } else { 0xfb_bf24 }).into();
            let fg: gpui::Hsla = rgb(if is_light { 0xb4_5309 } else { 0xfc_d34d }).into();
            (tint.opacity(if is_light { 0.11 } else { 0.13 }), tint.opacity(if is_light { 0.20 } else { 0.24 }), fg, None)
        }
        Difficulty::Expert => {
            let tint: gpui::Hsla = rgb(if is_light { 0xe1_1d48 } else { 0xfb_7185 }).into();
            let fg: gpui::Hsla = rgb(if is_light { 0xbe_123c } else { 0xfd_a4af }).into();
            (tint.opacity(if is_light { 0.11 } else { 0.14 }), tint.opacity(if is_light { 0.20 } else { 0.25 }), fg, None)
        }
        Difficulty::Master => {
            let tint: gpui::Hsla = rgb(if is_light { 0x93_33ea } else { 0xc0_84fc }).into();
            let fg: gpui::Hsla = rgb(if is_light { 0x7e_22ce } else { 0xd8_b4fe }).into();
            (tint.opacity(if is_light { 0.11 } else { 0.15 }), tint.opacity(if is_light { 0.20 } else { 0.26 }), fg, None)
        }
        Difficulty::Ultima => {
            let bg: gpui::Hsla = rgb(if is_light { 0x23_2329 } else { 0x11_1116 }).into();
            let bg_hover: gpui::Hsla = rgb(if is_light { 0x32_323b } else { 0x1e_1e26 }).into();
            let fg: gpui::Hsla = rgb(0xf4_f4f5).into();
            let border: gpui::Hsla = rgb(0xf4_3f5e).into();
            (bg, bg_hover, fg, Some(border.opacity(if is_light { 0.45 } else { 0.35 })))
        }
        Difficulty::WorldsEnd => {
            let tint: gpui::Hsla = rgb(if is_light { 0x25_63eb } else { 0x60_a5fa }).into();
            let fg: gpui::Hsla = rgb(if is_light { 0x1d_4ed8 } else { 0x93_c5fd }).into();
            (tint.opacity(if is_light { 0.11 } else { 0.14 }), tint.opacity(if is_light { 0.20 } else { 0.25 }), fg, None)
        }
    }
}

/// Calm accent bar colour for the inspector's difficulty tiles.
fn difficulty_bar_color(difficulty: Difficulty) -> gpui::Hsla {
    let is_light = mode() == Mode::Light;
    let hex = match difficulty {
        Difficulty::Basic => if is_light { 0x16_a34a } else { 0x4a_de80 },
        Difficulty::Advanced => if is_light { 0xd9_7706 } else { 0xfb_bf24 },
        Difficulty::Expert => if is_light { 0xe1_1d48 } else { 0xfb_7185 },
        Difficulty::Master => if is_light { 0x93_33ea } else { 0xc0_84fc },
        Difficulty::Ultima => if is_light { 0xbe_123c } else { 0xf4_3f5e },
        Difficulty::WorldsEnd => if is_light { 0x25_63eb } else { 0x60_a5fa },
    };
    rgb(hex).into()
}

/// Soft tonal `(bg, fg)` pair derived from a semantic hex colour for status and format chips.
fn tonal_badge_colors(hex: u32) -> (gpui::Hsla, gpui::Hsla) {
    let base: gpui::Hsla = rgb(hex).into();
    if mode() == Mode::Light {
        let fg = gpui::Hsla {
            l: base.l.min(0.36),
            ..base
        };
        (base.opacity(0.12), fg)
    } else {
        let fg = gpui::Hsla {
            s: (base.s * 0.85).min(0.85),
            l: base.l.max(0.76),
            ..base
        };
        (base.opacity(0.16), fg)
    }
}

fn difficulty_short(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Basic => "BAS",
        Difficulty::Advanced => "ADV",
        Difficulty::Expert => "EXP",
        Difficulty::Master => "MAS",
        Difficulty::Ultima => "ULT",
        Difficulty::WorldsEnd => "WE",
    }
}

fn difficulty_full(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Basic => "BASIC",
        Difficulty::Advanced => "ADVANCED",
        Difficulty::Expert => "EXPERT",
        Difficulty::Master => "MASTER",
        Difficulty::Ultima => "ULTIMA",
        Difficulty::WorldsEnd => "WORLD'S END",
    }
}

fn extension_badge_color(extension: &str) -> u32 {
    match extension {
        "mgxc" => format_color::MGXC,
        "c2s" => format_color::C2S,
        "sus" => format_color::SUS,
        "ugc" => format_color::UGC,
        "usc" | "scp" => format_color::USC_AND_SCP,
        "mgcf" => format_color::MGCF,
        _ => format_color::OTHER,
    }
}

fn matches_work_in_progress_query(work_in_progress: &WorkInProgressChartEntry, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    work_in_progress.title.to_ascii_lowercase().contains(q)
        || work_in_progress.artist.to_ascii_lowercase().contains(q)
        || work_in_progress.designer.to_ascii_lowercase().contains(q)
        || work_in_progress.status.label().to_ascii_lowercase().contains(q)
        || work_in_progress.path.to_ascii_lowercase().contains(q)
}

fn matches_local_query(entry: &LocalChartEntry, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    entry.title.to_ascii_lowercase().contains(q)
        || entry.artist.to_ascii_lowercase().contains(q)
        || entry.designer.to_ascii_lowercase().contains(q)
        || entry.file_name.to_ascii_lowercase().contains(q)
        || entry.folder.to_ascii_lowercase().contains(q)
        || entry.extension.contains(q)
}

fn format_work_in_progress_subtitle(work_in_progress: &WorkInProgressChartEntry) -> String {
    let mut parts = Vec::new();
    if !work_in_progress.artist.is_empty() {
        parts.push(work_in_progress.artist.clone());
    }
    if !work_in_progress.designer.is_empty() {
        parts.push(format!("by {}", work_in_progress.designer));
    }
    if let Some(bpm) = work_in_progress.bpm {
        parts.push(format!("{bpm:.0} BPM"));
    }
    parts.push(format_relative_time(work_in_progress.updated_unix));
    parts.join("  •  ")
}

fn format_local_subtitle(entry: &LocalChartEntry) -> String {
    let mut parts = Vec::new();
    if !entry.artist.is_empty() {
        parts.push(entry.artist.clone());
    }
    if !entry.designer.is_empty() {
        parts.push(format!("by {}", entry.designer));
    }
    if !entry.folder.is_empty() && entry.folder != "." {
        parts.push(entry.folder.clone());
    }
    if let Some(bpm) = entry.bpm {
        parts.push(format!("{bpm:.0} BPM"));
    }
    if parts.is_empty() {
        entry.file_name.clone()
    } else {
        parts.join("  •  ")
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn format_relative_time(unix: u64) -> String {
    if unix == 0 {
        return "Unknown".into();
    }
    let delta = now_unix().saturating_sub(unix);
    if delta < seconds::PER_MINUTE {
        "Just now".into()
    } else if delta < seconds::PER_HOUR {
        format!("{}m ago", delta / seconds::PER_MINUTE)
    } else if delta < seconds::PER_DAY {
        format!("{}h ago", delta / seconds::PER_HOUR)
    } else {
        format!("{}d ago", delta / seconds::PER_DAY)
    }
}

fn format_size(bytes: u64) -> String {
    if bytes < BYTES_PER_KILOBYTE {
        format!("{bytes} B")
    } else if bytes < BYTES_PER_KILOBYTE * BYTES_PER_KILOBYTE {
        format!("{:.1} KB", bytes as f64 / BYTES_PER_KILOBYTE_SHOWN)
    } else {
        format!("{:.2} MB", bytes as f64 / (BYTES_PER_KILOBYTE_SHOWN * BYTES_PER_KILOBYTE_SHOWN))
    }
}

fn work_in_progress_charts_directory() -> PathBuf {
    crate::settings::data_directory().join("wip_charts")
}

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::new();
    let mut previous_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            previous_dash = false;
        } else if !previous_dash && !out.is_empty() {
            out.push('-');
            previous_dash = true;
        }
        if out.len() >= MAX_SLUG_LENGTH {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_owned();
    if trimmed.is_empty() {
        "wip-chart".into()
    } else {
        trimmed
    }
}

fn unique_work_in_progress_path(title: &str, extension: &str) -> PathBuf {
    let directory = work_in_progress_charts_directory();
    let slug = sanitize_slug(title);
    let candidate = directory.join(format!("{slug}.{extension}"));
    if !candidate.exists() {
        return candidate;
    }
    for n in 2..WORK_IN_PROGRESS_NAME_NUMBER_END {
        let numbered = directory.join(format!("{slug}-{n}.{extension}"));
        if !numbered.exists() {
            return numbered;
        }
    }
    directory.join(format!("{slug}-{}.{extension}", now_unix()))
}

fn work_in_progress_entry_from_chart(chart: &Chart, path: &Path, source_song_id: Option<u32>) -> WorkInProgressChartEntry {
    let title = if chart.metadata.title.trim().is_empty() {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_owned()
    } else {
        chart.metadata.title.clone()
    };
    let bpm = if chart.metadata.main_bpm > 0.0 {
        Some(chart.metadata.main_bpm)
    } else {
        chart
            .events
            .bpm_changes
            .first()
            .map(|b| b.bpm)
            .filter(|v| *v > 0.0)
    };
    let jacket_path =
        resolve_jacket_path(path, &chart.metadata.jacket).map(|p| p.to_string_lossy().into_owned());
    WorkInProgressChartEntry {
        path: path.to_string_lossy().into_owned(),
        title,
        artist: chart.metadata.artist.clone(),
        designer: chart.metadata.designer.clone(),
        difficulty: difficulty_short(chart.metadata.difficulty).to_owned(),
        level: chart.metadata.play_level.clone(),
        bpm,
        jacket_path,
        status: WorkInProgressStatus::Charting,
        source_song_id,
        updated_unix: now_unix(),
        pinned: false,
    }
}

fn reveal_in_file_manager(path: &Path) {
    let target = if path.is_dir() {
        path
    } else {
        path.parent().unwrap_or(path)
    };
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(target).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(target).spawn();
}

fn decode_jacket_thumb(path: &Path) -> Option<Arc<RenderImage>> {
    let texture = decode_jacket_texture(path)?;
    let rgba = match Arc::try_unwrap(texture) {
        Ok(t) => RgbaImage::from_raw(t.width, t.height, t.rgba)?,
        Err(t) => RgbaImage::from_raw(t.width, t.height, t.rgba.clone())?,
    };
    let mut resized = if rgba.width() != JACKET_DECODE_PX || rgba.height() != JACKET_DECODE_PX {
        image::imageops::resize(
            &rgba,
            JACKET_DECODE_PX,
            JACKET_DECODE_PX,
            FilterType::Triangle,
        )
    } else {
        rgba
    };
    for pixel in resized.as_chunks_mut::<RGBA_CHANNELS>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(resized)])))
}

fn parse_level_sort_key(raw: &str) -> f64 {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return -1.0;
    }
    let has_plus = trimmed.ends_with('+');
    let number_text: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let base = number_text.parse::<f64>().unwrap_or(-1.0);
    if base < 0.0 {
        -1.0
    } else if has_plus {
        base + 0.5
    } else {
        base
    }
}

fn sort_catalog_indices(
    indices: &mut [usize],
    music: &[MusicEntry],
    field: CatalogSortField,
    direction: SortDirection,
    difficulty_filter: Option<Difficulty>,
    recent_order: Option<&HashMap<u32, usize>>,
) {
    let song_level = |song: &MusicEntry| -> f64 {
        if let Some(difficulty) = difficulty_filter
            && let Some(f) = song.fumens.iter().find(|f| f.difficulty == difficulty)
        {
            return f.chart_constant;
        }
        song.fumens
            .iter()
            .map(|f| f.chart_constant)
            .fold(0.0_f64, f64::max)
    };
    indices.sort_by(|&a, &b| {
        let left_entry = &music[a];
        let right_entry = &music[b];
        let primary = match field {
            CatalogSortField::Id => left_entry.number.cmp(&right_entry.number),
            CatalogSortField::Title => left_entry.title.to_lowercase().cmp(&right_entry.title.to_lowercase()),
            CatalogSortField::Artist => left_entry
                .artist
                .to_lowercase()
                .cmp(&right_entry.artist.to_lowercase())
                .then_with(|| left_entry.title.to_lowercase().cmp(&right_entry.title.to_lowercase())),
            CatalogSortField::Level => song_level(left_entry).total_cmp(&song_level(right_entry)),
            CatalogSortField::Genre => left_entry
                .genre
                .to_lowercase()
                .cmp(&right_entry.genre.to_lowercase())
                .then_with(|| left_entry.title.to_lowercase().cmp(&right_entry.title.to_lowercase())),
            CatalogSortField::Recent => {
                let ra = recent_order
                    .and_then(|m| m.get(&left_entry.number).copied())
                    .unwrap_or(usize::MAX);
                let rb = recent_order
                    .and_then(|m| m.get(&right_entry.number).copied())
                    .unwrap_or(usize::MAX);
                ra.cmp(&rb)
            }
        };
        direction.apply(primary).then_with(|| left_entry.number.cmp(&right_entry.number))
    });
}

fn sort_local_indices(
    indices: &mut [usize],
    entries: &[LocalChartEntry],
    field: LocalSortField,
    direction: SortDirection,
) {
    indices.sort_by(|&a, &b| {
        let left_entry = &entries[a];
        let right_entry = &entries[b];
        let primary = match field {
            LocalSortField::Modified => left_entry.modified_unix.cmp(&right_entry.modified_unix),
            LocalSortField::Title => left_entry.title.to_lowercase().cmp(&right_entry.title.to_lowercase()),
            LocalSortField::Artist => left_entry.artist.to_lowercase().cmp(&right_entry.artist.to_lowercase()),
            LocalSortField::Designer => left_entry.designer.to_lowercase().cmp(&right_entry.designer.to_lowercase()),
            LocalSortField::Level => {
                parse_level_sort_key(&left_entry.level).total_cmp(&parse_level_sort_key(&right_entry.level))
            }
            LocalSortField::Bpm => left_entry.bpm.unwrap_or(0.0).total_cmp(&right_entry.bpm.unwrap_or(0.0)),
            LocalSortField::Format => left_entry.extension.cmp(&right_entry.extension),
        };
        direction.apply(primary)
            .then_with(|| left_entry.title.to_lowercase().cmp(&right_entry.title.to_lowercase()))
    });
}

fn sort_work_in_progress_indices(
    indices: &mut [usize],
    works_in_progress: &[WorkInProgressChartEntry],
    field: LocalSortField,
    direction: SortDirection,
) {
    indices.sort_by(|&a, &b| {
        let left_entry = &works_in_progress[a];
        let right_entry = &works_in_progress[b];
        right_entry.pinned.cmp(&left_entry.pinned).then_with(|| {
            let primary = match field {
                LocalSortField::Modified => left_entry.updated_unix.cmp(&right_entry.updated_unix),
                LocalSortField::Title => left_entry.title.to_lowercase().cmp(&right_entry.title.to_lowercase()),
                LocalSortField::Artist => left_entry.artist.to_lowercase().cmp(&right_entry.artist.to_lowercase()),
                LocalSortField::Designer => {
                    left_entry.designer.to_lowercase().cmp(&right_entry.designer.to_lowercase())
                }
                LocalSortField::Level => {
                    parse_level_sort_key(&left_entry.level).total_cmp(&parse_level_sort_key(&right_entry.level))
                }
                LocalSortField::Bpm => left_entry.bpm.unwrap_or(0.0).total_cmp(&right_entry.bpm.unwrap_or(0.0)),
                LocalSortField::Format => left_entry.status.as_str().cmp(right_entry.status.as_str()),
            };
            direction.apply(primary)
                .then_with(|| left_entry.title.to_lowercase().cmp(&right_entry.title.to_lowercase()))
        })
    });
}

fn scan_local_folders(directories: &[String]) -> Vec<LocalChartEntry> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut xml_cache: HashMap<PathBuf, Option<MusicEntry>> = HashMap::new();
    for directory in directories {
        let root = Path::new(directory);
        scan_local_charts_recursive(root, directory, root, 0, &mut seen, &mut xml_cache, &mut out);
    }
    out.sort_by_key(|entry| std::cmp::Reverse(entry.modified_unix));
    out
}

fn scan_local_charts_recursive(
    root: &Path,
    root_text: &str,
    directory: &Path,
    depth: usize,
    seen: &mut HashSet<PathBuf>,
    xml_cache: &mut HashMap<PathBuf, Option<MusicEntry>>,
    out: &mut Vec<LocalChartEntry>,
) {
    if depth > MAX_LOCAL_SCAN_DEPTH || out.len() >= MAX_LOCAL_SCAN {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_local_charts_recursive(root, root_text, &path, depth + 1, seen, xml_cache, out);
            continue;
        }
        let Some(extension) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let extension_lower = extension.to_ascii_lowercase();
        if !LOCAL_CHART_EXTENSIONS.contains(&extension_lower.as_str()) {
            continue;
        }
        let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen.insert(canon) {
            continue;
        }
        out.push(parse_local_chart_entry(
            root, root_text, &path, &extension_lower, xml_cache,
        ));
    }
}

#[derive(Default)]
struct LocalMetadata {
    title: String,
    artist: String,
    designer: String,
    difficulty: String,
    level: String,
    bpm: Option<f64>,
    jacket: Option<PathBuf>,
}

fn parse_local_chart_entry(
    root: &Path,
    root_text: &str,
    path: &Path,
    extension: &str,
    xml_cache: &mut HashMap<PathBuf, Option<MusicEntry>>,
) -> LocalChartEntry {
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("chart")
        .to_owned();
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("chart")
        .to_owned();
    let folder = path
        .parent()
        .and_then(|p| p.strip_prefix(root).ok())
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| ".".into());
    let (modified_unix, file_size) = fs::metadata(path).map_or((0, 0), |m| {
        let ts = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        (ts, m.len())
    });

    let mut metadata = parse_local_chart_metadata(path, extension, file_size, xml_cache);
    if metadata.title.trim().is_empty() {
        metadata.title = stem;
    }
    if metadata.jacket.is_none() {
        metadata.jacket = find_sibling_jacket(path);
    }

    LocalChartEntry {
        path_text: path.to_string_lossy().into_owned(),
        root_directory: root_text.to_owned(),
        folder,
        file_name,
        extension: extension.to_owned(),
        title: metadata.title,
        artist: metadata.artist,
        designer: metadata.designer,
        difficulty: metadata.difficulty,
        level: metadata.level,
        bpm: metadata.bpm,
        jacket_path: metadata.jacket,
        modified_unix,
        file_size,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "extracts header metadata across mgxc, c2s, sus, ugc, and mgcf"
)]
fn parse_local_chart_metadata(
    path: &Path,
    extension: &str,
    file_size: u64,
    xml_cache: &mut HashMap<PathBuf, Option<MusicEntry>>,
) -> LocalMetadata {
    let mut metadata = LocalMetadata::default();
    match extension {
        "mgxc" => {
            if file_size <= MAX_METADATA_FILE_BYTES
                && let Ok(bytes) = fs::read(path)
                && let Ok(chart) = mgxc::read(&bytes)
            {
                metadata.title = chart.metadata.title;
                metadata.artist = chart.metadata.artist;
                metadata.designer = chart.metadata.designer;
                difficulty_short(chart.metadata.difficulty).clone_into(&mut metadata.difficulty);
                metadata.level = chart.metadata.play_level;
                metadata.bpm = (chart.metadata.main_bpm > 0.0)
                    .then_some(chart.metadata.main_bpm)
                    .or_else(|| {
                        chart
                            .events
                            .bpm_changes
                            .first()
                            .map(|b| b.bpm)
                            .filter(|v| *v > 0.0)
                    });
                metadata.jacket = resolve_jacket_path(path, &chart.metadata.jacket);
            }
        }
        "c2s" => {
            if let Some(directory) = path.parent() {
                let song = xml_cache
                    .entry(directory.to_path_buf())
                    .or_insert_with(|| chunithm_game_data::music::parse_music_xml_directory(directory));
                if let Some(song) = song {
                    metadata.title.clone_from(&song.title);
                    metadata.artist.clone_from(&song.artist);
                    metadata.jacket.clone_from(&song.jacket_path);
                    if let Some(fumen) = song
                        .fumens
                        .iter()
                        .find(|f| f.c2s_path.file_name() == path.file_name())
                        .or_else(|| song.fumens.first())
                    {
                        difficulty_short(fumen.difficulty).clone_into(&mut metadata.difficulty);
                        metadata.level.clone_from(&fumen.level_text);
                    }
                }
            }
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let mut columns = line.split('\t');
                    let Some(tag) = columns.next() else { continue };
                    match tag {
                        "CREATOR" => {
                            if let Some(v) = columns.next() {
                                v.trim().clone_into(&mut metadata.designer);
                            }
                        }
                        "BPM_DEF" => {
                            if let Some(v) = columns.next().and_then(|s| s.trim().parse::<f64>().ok())
                                && v > 0.0
                            {
                                metadata.bpm = Some(v);
                            }
                        }
                        "DIFFICULT" if metadata.difficulty.is_empty() => {
                            if let Some(v) = columns.next() {
                                match v.trim() {
                                    "00" | "0" => "BAS",
                                    "01" | "1" => "ADV",
                                    "02" | "2" => "EXP",
                                    "03" | "3" => "MAS",
                                    "04" | "4" => "ULT",
                                    "05" | "5" => "WE",
                                    _ => "",
                                }
                                .clone_into(&mut metadata.difficulty);
                            }
                        }
                        "LEVEL" if metadata.level.is_empty() => {
                            if let Some(v) = columns.next() {
                                v.trim().clone_into(&mut metadata.level);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        "sus" => {
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let trimmed = line.trim();
                    if let Some(v) = strip_quoted_header(trimmed, "#TITLE") {
                        metadata.title = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#ARTIST") {
                        metadata.artist = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#DESIGNER") {
                        metadata.designer = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#PLAYLEVEL") {
                        metadata.level = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#JACKET") {
                        metadata.jacket = resolve_jacket_path(path, &v);
                    } else if metadata.bpm.is_none()
                        && let Some(rest) = trimmed.strip_prefix("#BPM01:")
                        && let Ok(v) = rest.trim().parse::<f64>()
                        && v > 0.0
                    {
                        metadata.bpm = Some(v);
                    }
                }
            }
        }
        "ugc" => {
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let trimmed = line.trim();
                    if let Some(v) = strip_tab_header(trimmed, "@TITLE") {
                        metadata.title = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@ARTIST") {
                        metadata.artist = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@DESIGN") {
                        metadata.designer = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@DIFF") {
                        match v.as_str() {
                            "0" => "BAS",
                            "1" => "ADV",
                            "2" => "EXP",
                            "3" => "MAS",
                            "4" => "ULT",
                            "5" => "WE",
                            other => other,
                        }
                        .clone_into(&mut metadata.difficulty);
                    } else if let Some(v) = strip_tab_header(trimmed, "@LEVEL") {
                        metadata.level = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@JACKET") {
                        metadata.jacket = resolve_jacket_path(path, &v);
                    } else if metadata.bpm.is_none()
                        && let Some(rest) = trimmed.strip_prefix("@BPM")
                    {
                        let last = rest
                            .split_whitespace()
                            .last()
                            .and_then(|s| s.parse::<f64>().ok());
                        if let Some(v) = last
                            && v > 0.0
                        {
                            metadata.bpm = Some(v);
                        }
                    }
                }
            }
        }
        "mgcf" => {
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let trimmed = line.trim();
                    if let Some(v) = strip_tab_header(trimmed, "TITLE") {
                        metadata.title = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "ARTIST") {
                        metadata.artist = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "DESIGNER") {
                        metadata.designer = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "LEVEL") {
                        metadata.level = v;
                    }
                }
            }
        }
        _ => {}
    }
    metadata
}

fn read_header_text(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut buffer = vec![0u8; HEADER_READ_BYTES];
    let n = file.read(&mut buffer).ok()?;
    buffer.truncate(n);
    Some(String::from_utf8_lossy(&buffer).into_owned())
}

fn strip_quoted_header(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let value = rest.trim().trim_matches('"').trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn strip_tab_header(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?;
    if !rest.starts_with('\t') && !rest.starts_with(' ') {
        return None;
    }
    let value = rest.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn resolve_jacket_path(chart_path: &Path, raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = PathBuf::from(trimmed);
    if candidate.is_absolute() && candidate.is_file() {
        return Some(candidate);
    }
    let relative = chart_path.parent()?.join(trimmed);
    relative.is_file().then_some(relative)
}

fn find_sibling_jacket(chart_path: &Path) -> Option<PathBuf> {
    let directory = chart_path.parent()?;
    let stem = chart_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let entries: Vec<PathBuf> = fs::read_dir(directory)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| JACKET_EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
        })
        .collect();
    if entries.is_empty() {
        return None;
    }
    for name in [stem, "jacket", "cover", "thumb"] {
        if !name.is_empty()
            && let Some(hit) = entries.iter().find(|p| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case(name))
            })
        {
            return Some(hit.clone());
        }
    }
    (entries.len() == 1).then(|| entries[0].clone())
}

impl Shell {
    /// Opens the first-class Chart Browser workspace (`Ctrl+Shift+O` or toolbar button).
    pub(super) fn open_chart_browser(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let shell = context.entity().downgrade();
        let data_directory = self.settings.umiguri.chunithm_data_directory.clone();
        let favorites = self.settings.chart_browser_favorites.clone();
        let recent = self.settings.chart_browser_recent.clone();
        let local_directory = self.settings.chart_browser_local_directory.clone();
        let title = i18n::ui("Chart Browser", "譜面ブラウザ");
        self.open_dialog(
            DialogSpecification::panel(title, DIALOG_WIDTH),
            window,
            context,
            move |window, context| {
                let shell = shell.clone();
                let data_directory = data_directory.clone();
                let favorites = favorites.clone();
                let recent = recent.clone();
                let local_directory = local_directory.clone();
                context.new(|context| {
                    ChartBrowserDialog::new(
                        shell, data_directory, favorites, recent, &local_directory, window, context,
                    )
                })
            },
        );
    }

    fn save_current_chart_to_work_in_progress(&mut self) -> Result<WorkInProgressChartEntry, String> {
        let work_in_progress_directory = work_in_progress_charts_directory();
        let target = if let Some(existing) = &self.path
            && existing.starts_with(&work_in_progress_directory)
        {
            existing.clone()
        } else {
            let title = if self.chart.metadata.title.trim().is_empty() {
                self.document_name()
            } else {
                self.chart.metadata.title.clone()
            };
            unique_work_in_progress_path(&title, "mgxc")
        };
        self.write(&target)
            .map_err(|error| format!("Failed to save WIP: {error}"))?;
        let entry = work_in_progress_entry_from_chart(&self.chart, &target, None);
        self.message = format!("Saved WIP chart: {}", entry.title).into();
        Ok(entry)
    }

    pub(super) fn open_local_chart_path(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if crate::sekai::is_level(&path) {
            self.open_level(path, window, context);
            return;
        }
        let entity = context.entity().downgrade();
        context.spawn_in(window, async move |_, context| {
            Self::close_and_load(entity, context, false, &path).await;
        })
        .detach();
    }

    /// Parses a CHUNITHM game chart from [`MusicEntry`] + [`FumenEntry`], decodes its BGM `.awb`
    /// to cached `.wav`, selects its matching stage, and loads it into the editor & player.
    pub(super) fn open_chunithm_music_chart(
        &mut self,
        song: &MusicEntry,
        fumen: &FumenEntry,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let (chart, matched_stage) = match load_chunithm_chart_entry(
            song,
            fumen,
            &self.settings.umiguri.chunithm_data_directory,
        ) {
            Ok(loaded) => loaded,
            Err(error) => {
                self.message = error.into();
                context.notify();
                return;
            }
        };

        if let Some(stage_id) = matched_stage
            && self.settings.umiguri.stage_id != stage_id
        {
            self.settings.umiguri.stage_id = stage_id;
        }

        self.set_game(super::Game::Chunithm, window, context);
        self.show(chart, None);
        self.load_waveform(context);
        self.message = format!(
            "Loaded {} [{} {}]",
            song.title,
            difficulty_short(fumen.difficulty),
            fumen.level_text
        )
        .into();
        context.notify();
    }
}

fn is_worlds_end_difficulty_label(difficulty: &str) -> bool {
    let trimmed = difficulty.trim();
    trimmed.eq_ignore_ascii_case("WE")
        || trimmed.eq_ignore_ascii_case("WORLD'S END")
        || trimmed.eq_ignore_ascii_case("WORLDS END")
}

fn filter_catalog_songs(
    music: &[MusicEntry],
    query: &str,
    difficulty_filter: Option<Difficulty>,
    hide_worlds_end: bool,
) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    let mut out = Vec::new();
    for (index, song) in music.iter().enumerate() {
        if hide_worlds_end
            && !song
                .fumens
                .iter()
                .any(|f| f.difficulty != Difficulty::WorldsEnd)
        {
            continue;
        }
        if let Some(difficulty) = difficulty_filter
            && !song.fumens.iter().any(|f| {
                f.difficulty == difficulty && (!hide_worlds_end || f.difficulty != Difficulty::WorldsEnd)
            })
        {
            continue;
        }
        if !q.is_empty() {
            let id_text = song.number.to_string();
            let matched = song.title.to_ascii_lowercase().contains(&q)
                || song.artist.to_ascii_lowercase().contains(&q)
                || song.genre.to_ascii_lowercase().contains(&q)
                || song.sort_name.to_ascii_lowercase().contains(&q)
                || id_text.contains(&q);
            if !matched {
                continue;
            }
        }
        out.push(index);
    }
    out
}

fn load_chunithm_chart_entry(
    song: &MusicEntry,
    fumen: &FumenEntry,
    data_directory: &str,
) -> Result<(Chart, Option<String>), String> {
    let bytes = fs::read(&fumen.c2s_path)
        .map_err(|error| format!("Cannot read {}: {error}", fumen.c2s_path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut chart = chunithm_charting::c2s::parse(&text)
        .map_err(|error| format!("{}: {error}", fumen.c2s_path.display()))?;

    chart.metadata.title.clone_from(&song.title);
    chart.metadata.sort_key.clone_from(&song.sort_name);
    chart.metadata.artist.clone_from(&song.artist);
    chart.metadata.genre.clone_from(&song.genre);
    chart.metadata.difficulty = fumen.difficulty;
    chart.metadata.play_level.clone_from(&fumen.level_text);
    chart.metadata.chart_constant = fumen.chart_constant;
    chart.metadata.song_id = format!("{:04}", song.number);
    chart.metadata.we_attribute.clone_from(&song.we_tag);
    if let Some(jacket) = &song.jacket_path {
        chart.metadata.jacket = jacket.to_string_lossy().into_owned();
    }

    let matched_stage = chunithm_rendering::catalog_for_directory(data_directory).and_then(|catalog| {
        catalog
            .find_stage_by_number_id(song.stage_number_id)
            .map(|s| s.id.clone())
    });

    if let Some(roots) = chunithm_game_data::resolve_chunithm_roots(Path::new(data_directory))
        && let Some(awb_path) = chunithm_game_data::installation::resolve_cue_awb(&roots, song.cue_id)
    {
        chart.metadata.bgm_file = awb_path.to_string_lossy().into_owned();
    }

    Ok((chart, matched_stage))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chunithm_charting::playback::CompiledChart;
    use chunithm_gameplay::{GameEngine, InputState};
    use lumina_play_settings::PlaySettings;

    #[test]
    fn chart_browser_filters_by_query_and_difficulty_and_loads_playable_chart() {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../target/test_chart_browser");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();

        let c2s_path = directory.join("0003_03.c2s");
        fs::write(
            &c2s_path,
            "VERSION\t1.13.00\t1.13.00\nCLK_DEF\t384\nBPM_DEF\t170.000\nMET_DEF\t4\t4\nDIFFICULT\t03\nLEVEL\t14.5\nCREATOR\tTestDesigner\nTAP\t1\t0\t4\t4\nHLD\t2\t0\t8\t4\t384\n",
        )
        .unwrap();

        let songs = vec![
            MusicEntry {
                id: "music0003".into(),
                number: 3,
                title: "B.B.K.K.B.K.K.".into(),
                sort_name: "BBKKBKK".into(),
                artist: "nora2r".into(),
                genre: "VARIETY".into(),
                stage_number_id: 1,
                cue_id: 3,
                jacket_path: Some(directory.join("jacket.dds")),
                we_tag: String::new(),
                star_difficulty_type: 0,
                fumens: vec![FumenEntry {
                    difficulty: Difficulty::Master,
                    level_text: "14+".into(),
                    chart_constant: 14.5,
                    c2s_path: c2s_path.clone(),
                }],
            },
            MusicEntry {
                id: "music0042".into(),
                number: 42,
                title: "Grievous Lady".into(),
                sort_name: "GRIEVOUSLADY".into(),
                artist: "Team Grimoire vs Laur".into(),
                genre: "GEKIMAI".into(),
                stage_number_id: 2,
                cue_id: 42,
                jacket_path: None,
                we_tag: String::new(),
                star_difficulty_type: 0,
                fumens: vec![FumenEntry {
                    difficulty: Difficulty::Expert,
                    level_text: "13".into(),
                    chart_constant: 13.0,
                    c2s_path: c2s_path.clone(),
                }],
            },
            MusicEntry {
                id: "music8001".into(),
                number: 8001,
                title: "World's End Chaos".into(),
                sort_name: "WORLDSENDCHAOS".into(),
                artist: "SEGA".into(),
                genre: "VARIETY".into(),
                stage_number_id: 1,
                cue_id: 8001,
                jacket_path: None,
                we_tag: "狂".into(),
                star_difficulty_type: 9,
                fumens: vec![FumenEntry {
                    difficulty: Difficulty::WorldsEnd,
                    level_text: "5".into(),
                    chart_constant: 0.0,
                    c2s_path: c2s_path.clone(),
                }],
            },
        ];

        assert_eq!(filter_catalog_songs(&songs, "", None, false), vec![0, 1, 2]);
        assert_eq!(filter_catalog_songs(&songs, "", None, true), vec![0, 1]);
        assert_eq!(
            filter_catalog_songs(&songs, "", Some(Difficulty::WorldsEnd), false),
            vec![2]
        );
        assert_eq!(
            filter_catalog_songs(&songs, "", Some(Difficulty::WorldsEnd), true),
            Vec::<usize>::new()
        );
        assert_eq!(filter_catalog_songs(&songs, "nora2r", None, false), vec![0]);
        assert_eq!(filter_catalog_songs(&songs, "42", None, true), vec![1]);
        assert_eq!(
            filter_catalog_songs(&songs, "", Some(Difficulty::Master), true),
            vec![0]
        );
        assert_eq!(
            filter_catalog_songs(&songs, "BBKK", Some(Difficulty::Expert), false),
            Vec::<usize>::new()
        );
        assert!(is_worlds_end_difficulty_label("WE"));
        assert!(is_worlds_end_difficulty_label("world's end"));
        assert!(!is_worlds_end_difficulty_label("MAS"));

        let (chart, _stage) =
            load_chunithm_chart_entry(&songs[0], &songs[0].fumens[0], "").unwrap();
        assert_eq!(chart.metadata.title, "B.B.K.K.B.K.K.");
        assert_eq!(chart.metadata.artist, "nora2r");
        assert_eq!(chart.metadata.difficulty, Difficulty::Master);
        assert_eq!(chart.metadata.play_level, "14+");
        assert_eq!(chart.metadata.song_id, "0003");
        assert_eq!(chart.notes.len(), 2);

        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = PlaySettings::default();
        let input = InputState::default();
        let end_time = compiled.prefix_max_end_time.last().copied().unwrap_or(0.0) + 1.0;
        let mut t = -0.1;
        while t <= end_time {
            let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
            t += 1.0 / 60.0;
        }
        assert_eq!(engine.summary.miss, 0);
        assert_eq!(engine.summary.score, 1_010_000);

        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn chart_browser_library_persists_work_in_progress_favorites_recents_and_folders() {
        let directory =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../target/test_chart_browser_lib");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let json_path = directory.join("library.json");

        let mut library = ChartBrowserLibrary::default();
        library.local_directories.push("/charts/custom".into());
        assert!(library.toggle_local_favorite("/charts/custom/test.mgxc"));
        library.record_local_recent("/charts/custom/test.mgxc");
        library.upsert_work_in_progress(WorkInProgressChartEntry {
            path: "/wip/jingle.mgxc".into(),
            title: "Jingle Bells Remix".into(),
            artist: "SEGA".into(),
            designer: "Polaris".into(),
            difficulty: "ULT".into(),
            level: "15".into(),
            bpm: Some(210.0),
            jacket_path: Some("/wip/jacket.png".into()),
            status: WorkInProgressStatus::Playtest,
            source_song_id: Some(159),
            updated_unix: 1_700_000_000,
            pinned: true,
        });
        library.hide_worlds_end = true;
        library.save_to(&json_path).unwrap();

        let loaded = ChartBrowserLibrary::load_from(&json_path);
        assert!(loaded.hide_worlds_end);
        assert_eq!(loaded.local_directories, vec!["/charts/custom"]);
        assert!(loaded.is_local_favorite("/charts/custom/test.mgxc"));
        assert_eq!(loaded.local_recent, vec!["/charts/custom/test.mgxc"]);
        assert_eq!(loaded.work_in_progress_charts.len(), 1);
        let work_in_progress = &loaded.work_in_progress_charts[0];
        assert_eq!(work_in_progress.title, "Jingle Bells Remix");
        assert_eq!(work_in_progress.status, WorkInProgressStatus::Playtest);
        assert_eq!(work_in_progress.source_song_id, Some(159));
        assert!(work_in_progress.pinned);

        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn local_chart_header_parser_extracts_c2s_sus_ugc_and_mgxc_metadata() {
        let directory =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../target/test_chart_browser_scan");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(directory.join("pack_a")).unwrap();

        fs::write(
            directory.join("pack_a/sample.sus"),
            "#TITLE \"Starlight\"\n#ARTIST \"Lumina Artist\"\n#DESIGNER \"Mapper\"\n#PLAYLEVEL \"13+\"\n#BPM01: 185\n",
        )
        .unwrap();
        fs::write(
            directory.join("pack_a/sample.ugc"),
            "@TITLE\tCosmic Drift\n@ARTIST\tSynth\n@DESIGN\tAuthor\n@DIFF\t3\n@LEVEL\t14\n@BPM\t0\t192.5\n",
        )
        .unwrap();
        let mut chart = Chart::default();
        chart.metadata.title = "Native WIP".into();
        chart.metadata.artist = "Composer".into();
        chart.metadata.designer = "Self".into();
        chart.metadata.difficulty = Difficulty::Ultima;
        chart.metadata.play_level = "15".into();
        chart.metadata.main_bpm = 200.0;
        fs::write(directory.join("pack_a/native.mgxc"), mgxc::write(&chart)).unwrap();

        let scanned = scan_local_folders(&[directory.to_string_lossy().into_owned()]);
        assert_eq!(scanned.len(), 3);

        let sus = scanned.iter().find(|e| e.extension == "sus").unwrap();
        assert_eq!(sus.title, "Starlight");
        assert_eq!(sus.artist, "Lumina Artist");
        assert_eq!(sus.designer, "Mapper");
        assert_eq!(sus.level, "13+");
        assert_eq!(sus.bpm, Some(185.0));

        let ugc = scanned.iter().find(|e| e.extension == "ugc").unwrap();
        assert_eq!(ugc.title, "Cosmic Drift");
        assert_eq!(ugc.difficulty, "MAS");
        assert_eq!(ugc.level, "14");
        assert_eq!(ugc.bpm, Some(192.5));

        let mgxc_entry = scanned.iter().find(|e| e.extension == "mgxc").unwrap();
        assert_eq!(mgxc_entry.title, "Native WIP");
        assert_eq!(mgxc_entry.difficulty, "ULT");
        assert_eq!(mgxc_entry.level, "15");
        assert_eq!(mgxc_entry.bpm, Some(200.0));

        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn level_bucket_filter_matches_individual_levels() {
        let level10 = LevelBucket {
            major: 10,
            plus: false,
        };
        let level10_plus = LevelBucket {
            major: 10,
            plus: true,
        };
        let level13_plus = LevelBucket {
            major: 13,
            plus: true,
        };
        let level14 = LevelBucket {
            major: 14,
            plus: false,
        };
        let level14_plus = LevelBucket {
            major: 14,
            plus: true,
        };
        let level15 = LevelBucket {
            major: 15,
            plus: false,
        };
        let level15_plus = LevelBucket {
            major: 15,
            plus: true,
        };

        assert_eq!(LevelBucket::from_constant(0.0), None);
        assert!(level10.matches(10.0));
        assert!(level10.matches(10.4));
        assert!(!level10.matches(10.5));
        assert!(level10_plus.matches(10.5));
        assert!(level10_plus.matches(10.9));
        assert!(!level10_plus.matches(11.0));
        assert!(level13_plus.matches(13.5));
        assert!(!level14.matches(14.5));
        assert!(level14_plus.matches(14.5));
        assert!(level14_plus.matches(14.9));
        assert!(level15.matches(15.0));
        assert!(!level15.matches(15.5));
        assert!(level15_plus.matches(15.5));

        assert_eq!(level10.label(), "10");
        assert_eq!(level14_plus.label(), "14+");
        assert!(level10 < level10_plus);
        assert!(level10_plus < level13_plus);
        assert!(level14 < level14_plus);
        assert!(level14_plus < level15);
        assert!(level15 < level15_plus);
    }

    #[test]
    fn catalog_sorting_supports_all_fields_in_ascending_and_descending() {
        let make_song = |number: u32, title: &str, artist: &str, genre: &str, cc: f64| MusicEntry {
            id: format!("music{number:04}"),
            number,
            title: title.into(),
            sort_name: title.into(),
            artist: artist.into(),
            genre: genre.into(),
            stage_number_id: 1,
            cue_id: number,
            jacket_path: None,
            we_tag: String::new(),
            star_difficulty_type: 0,
            fumens: vec![FumenEntry {
                difficulty: Difficulty::Master,
                level_text: format!("{cc:.1}"),
                chart_constant: cc,
                c2s_path: PathBuf::new(),
            }],
        };
        let songs = vec![
            make_song(20, "Zenith", "Alpha", "VARIETY", 13.5),
            make_song(5, "Aegis", "Zeta", "ORIGINAL", 15.0),
            make_song(10, "Midday", "Beta", "GEKIMAI", 14.2),
        ];

        let mut index = vec![0, 1, 2];
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Id,
            SortDirection::Ascending,
            None,
            None,
        );
        assert_eq!(index, vec![1, 2, 0]);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Id,
            SortDirection::Descending,
            None,
            None,
        );
        assert_eq!(index, vec![0, 2, 1]);

        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Title,
            SortDirection::Ascending,
            None,
            None,
        );
        assert_eq!(index, vec![1, 2, 0]);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Artist,
            SortDirection::Ascending,
            None,
            None,
        );
        assert_eq!(index, vec![0, 2, 1]);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Artist,
            SortDirection::Descending,
            None,
            None,
        );
        assert_eq!(index, vec![1, 2, 0]);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Level,
            SortDirection::Descending,
            None,
            None,
        );
        assert_eq!(index, vec![1, 2, 0]);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Level,
            SortDirection::Ascending,
            None,
            None,
        );
        assert_eq!(index, vec![0, 2, 1]);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Genre,
            SortDirection::Ascending,
            None,
            None,
        );
        assert_eq!(index, vec![2, 1, 0]);

        let mut recent_order = HashMap::new();
        recent_order.insert(10, 0);
        recent_order.insert(20, 1);
        recent_order.insert(5, 2);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Recent,
            SortDirection::Ascending,
            None,
            Some(&recent_order),
        );
        assert_eq!(index, vec![2, 0, 1]);
        sort_catalog_indices(
            &mut index,
            &songs,
            CatalogSortField::Recent,
            SortDirection::Descending,
            None,
            Some(&recent_order),
        );
        assert_eq!(index, vec![1, 0, 2]);
    }

    #[test]
    fn local_sorting_supports_all_fields_in_ascending_and_descending() {
        let local = vec![
            LocalChartEntry {
                path_text: "a.sus".into(),
                root_directory: "/".into(),
                folder: ".".into(),
                file_name: "a.sus".into(),
                extension: "sus".into(),
                title: "Beta".into(),
                artist: "Zed".into(),
                designer: "Charlie".into(),
                difficulty: "MAS".into(),
                level: "9+".into(),
                bpm: Some(150.0),
                jacket_path: None,
                modified_unix: 100,
                file_size: 10,
            },
            LocalChartEntry {
                path_text: "b.mgxc".into(),
                root_directory: "/".into(),
                folder: ".".into(),
                file_name: "b.mgxc".into(),
                extension: "mgxc".into(),
                title: "Alpha".into(),
                artist: "Amy".into(),
                designer: "Bob".into(),
                difficulty: "ULT".into(),
                level: "14+".into(),
                bpm: Some(210.0),
                jacket_path: None,
                modified_unix: 200,
                file_size: 20,
            },
        ];
        let mut order = vec![0, 1];
        sort_local_indices(
            &mut order,
            &local,
            LocalSortField::Level,
            SortDirection::Descending,
        );
        assert_eq!(order, vec![1, 0]);
        sort_local_indices(
            &mut order,
            &local,
            LocalSortField::Level,
            SortDirection::Ascending,
        );
        assert_eq!(order, vec![0, 1]);
        sort_local_indices(
            &mut order,
            &local,
            LocalSortField::Designer,
            SortDirection::Ascending,
        );
        assert_eq!(order, vec![1, 0]);
        sort_local_indices(&mut order, &local, LocalSortField::Bpm, SortDirection::Descending);
        assert_eq!(order, vec![1, 0]);
    }
}
