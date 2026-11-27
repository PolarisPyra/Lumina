//! File > Chart Property (`P`, command 32776): the two-tab property sheet (`CDialogChartProperty`,
//! dialogs 106 "Basic Info" and 320 "Comments").
//!
//! - **Basic Info** (`CDialogChartProperty_General`, dialog 106, `FUN_140024370`): a property grid
//!   with six groups (Song, Chart, BGM, Display, Copyright and License, Internals) and a
//!   description box below it. Live property changes mirror `FUN_14002a790` and `FUN_140023ea0`:
//!   - Difficulty `WORLD'S END` shows `WE attribute` and hides `Chart constant`; all other
//!     difficulties show `Chart constant` and hide `WE attribute`.
//!   - `EXVER < 1` shows `Join ExTAP to SLIDE or HOLD BEGIN`; toggling it prepends or strips
//!     `【Ex】` on `Designer`.
//!   - Enabling `Enable extended filed (use 48 lanes)` restricts `Difficulty` to `ULTIMA` and
//!     `WORLD'S END`, switching any other difficulty to `ULTIMA`.
//!   - Folder combos (`BGM filename`, `Jacket image`, `Background image / video`, `Field background
//!     image`) list matching files next to the chart, adding `.flac` for BGM (see Deviations).
//! - **Comments** (`CDialogChartProperty_Comment`, dialog 320, `FUN_14002aef0`/`FUN_14002af40`): a
//!   multi-line editor for `ChartMeta::comment`.
//! - **OK** (`FUN_140028da0`, `FUN_1400d0090`): writes all properties, clamps `play_level` to `"16"`
//!   when `extended_field` is on with `ULTIMA` and its leading integer is below 16, checks for
//!   notes outside the 16-lane field when `extended_field` is off (`FUN_1400675e0`, keeping it on
//!   with warning string 591 if any exist), marks the chart modified without an undo step, and
//!   reloads the waveform if the BGM changed.
//! - **Help** (`FUN_14002a730`): opens the manual page for chart properties.

// Rust guideline compliant 2026-10-09

use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Div, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseDownEvent,
    PathPromptOptions, Pixels, PromptLevel, ScrollDelta, ScrollWheelEvent, Stateful, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px, rgb,
    size,
};
use margrete_model::{Chart, ChartMeta, Difficulty, FIELD_LANES, Note};

use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_DISABLED, INK_MUTED, INK_PRIMARY, PILL_BG,
    PRESSED_BG, SUBBAR_BG, SURFACE, SURFACE_BORDER, TRAY_BG, TRAY_BORDER, popup_shadow, runs,
};
use super::playback::resolve_music_path;
use super::snap_dialog::{
    ARROW, CAPTION, DIALOG_RADIUS, Edit, LIST_COLORS, LIST_HOT, dialog_frame, edit_line, render_caption,
};
use super::{Shell, apply_tags_to_meta, stored_bgm_path, update_default_bpm_event};
use crate::i18n::{self, Language};

/// Window title (string 126, "Edit chart property").
const TITLE: u16 = 126;
/// OK button label (string 542).
const OK_LABEL: u16 = 542;
/// Boolean labels (strings 426 and 427).
const ENABLED: u16 = 426;
const DISABLED: u16 = 427;
/// Warning when disabling extended field while out-of-field notes exist (string 591).
const EXTENDED_FIELD_BLOCKED: u16 = 591;
/// Designer prefix toggled by `Join ExTAP to SLIDE or HOLD BEGIN` (`DAT_1403496c8`).
const EX_PREFIX: &str = "【Ex】";
/// Help URL opened by the Help button (`FUN_14002a730`).
const HELP_URL: &str = "https://margrete.inonote.jp/#/basic-export?id=step1-譜面情報を設定する";

/// Preset genres in `FUN_140024370`.
const GENRES: [&str; 5] = ["POPS & ANIME", "niconico", "東方Project", "VARIETY", "ORIGINAL"];
/// Preset play levels in `FUN_140024370`.
const PLAY_LEVELS: [&str; 25] = [
    "1", "2", "3", "4", "5", "6", "7", "7+", "8", "8+", "9", "9+", "10", "10+", "11", "11+", "12", "12+", "13", "13+", "14",
    "14+", "15", "15+", "16",
];
/// Field dividing line color names (`PTR_u_Auto_1403f2640`), mapping index `i` to `field_color_index = i - 1`.
const FIELD_COLORS: [&str; 10] = ["Auto", "White", "Red", "Orange", "Yellow", "Lime", "Green", "Teal", "Blue", "Purple"];
/// Difficulties offered on a normal 16-lane field (`FUN_140023ea0`).
const NORMAL_DIFFICULTIES: [Difficulty; 6] =
    [Difficulty::Basic, Difficulty::Advanced, Difficulty::Expert, Difficulty::Master, Difficulty::Ultima, Difficulty::WorldsEnd];
/// Difficulties offered on an extended 48-lane field (`FUN_140023ea0`).
const EXTENDED_DIFFICULTIES: [Difficulty; 2] = [Difficulty::Ultima, Difficulty::WorldsEnd];

/// Extensions scanned for file combos (`FUN_140024370`, plus `.flac` per Deviations).
const IMAGE_EXTS: [&str; 5] = ["png", "bmp", "jpg", "jpeg", "gif"];
const BG_EXTS: [&str; 7] = ["png", "bmp", "jpg", "jpeg", "gif", "mp4", "avi"];
const BGM_EXTS: [&str; 5] = ["wav", "mp3", "ogg", "m4a", "flac"];

/// Modern dialog layout dimensions (in pixels).
const CLIENT_WIDTH: f32 = 680.0;
const CLIENT_HEIGHT: f32 = 560.0;
const OUTER_PAD: f32 = 12.0;
const TAB_HEIGHT: f32 = 30.0;
const TAB_GAP: f32 = 10.0;
const PAGE_INSET: f32 = 10.0;
const GRID_HEIGHT: f32 = 422.0;
const ROW_HEIGHT: f32 = 32.0;
const ROW_PAD_X: f32 = 12.0;
const NAME_WIDTH: f32 = 236.0;
const COL_GAP: f32 = 12.0;
const CONTROL_HEIGHT: f32 = 24.0;
const SCROLLBAR_WIDTH: f32 = 12.0;
const BUTTON_ROW_HEIGHT: f32 = 52.0;
const BUTTON_GAP: f32 = 8.0;
const DROPDOWN_MAX_ROWS: usize = 8;
const DROPDOWN_ROW_HEIGHT: f32 = 24.0;
const COMMENT_LINE_HEIGHT: f32 = 18.0;

/// Pixel runs for a crisp 7x4 downward chevron (expanded disclosure).
const CHEVRON_DOWN: [(u8, u8, u8); 4] = [(0, 0, 7), (1, 1, 5), (2, 2, 3), (3, 3, 1)];
/// Pixel runs for a crisp 4x7 rightward chevron (collapsed disclosure).
const CHEVRON_RIGHT: [(u8, u8, u8); 7] = [(0, 0, 1), (0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 3), (0, 5, 2), (0, 6, 1)];
/// Subtle tinted fill for the currently selected property row.
const SELECTED_ROW_BG: u32 = 0x1c_1d24;
/// On-state track fill and border for boolean toggle switches.
const SWITCH_ON_BG: u32 = 0x4c_5061;
const SWITCH_ON_BORDER: u32 = 0x67_6c82;

/// Which tab is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    BasicInfo,
    Comments,
}

/// Top-level collapsible groups in Basic Info (`FUN_140024370`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    Song,
    Chart,
    Bgm,
    Display,
    Copyright,
    Internals,
}

impl Group {
    fn index(self) -> usize {
        self as usize
    }

    fn label(self) -> &'static str {
        match self {
            Self::Song => i18n::string(428),
            Self::Chart => i18n::string(429),
            Self::Bgm => i18n::string(430),
            Self::Display => i18n::string(432),
            Self::Copyright => i18n::string(433),
            Self::Internals => "Internals",
        }
    }
}

/// Every editable property in the Basic Info grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Prop {
    SongId,
    Title,
    SortKey,
    Artist,
    Genre,
    Designer,
    Difficulty,
    WeAttribute,
    PlayLevel,
    ChartConstant,
    BaseTimeline,
    Tutorial,
    ClickSe,
    StartOffset,
    ExLong,
    ExtendedField,
    BasicBpm,
    BgmFile,
    BgmOffset,
    BgmPreviewStart,
    BgmPreviewEnd,
    BgmWaitEnd,
    Jacket,
    Background,
    BackgroundScene,
    BackgroundSync,
    FieldBackground,
    FieldScene,
    FieldLineColor,
    DownloadUrl,
    Copyright,
    License,
    LicenseUrl,
    ExVersion,
}

/// A visible row in the Basic Info grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Group(Group),
    BgmPreviewRange,
    Prop(Prop),
}

/// How a property's value is edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorKind {
    Text,
    Int,
    Float,
    Bool,
    StrictCombo,
    EditableCombo,
    File,
}

impl Prop {
    fn label(self) -> &'static str {
        match self {
            Self::SongId => i18n::string(434),
            Self::Title => i18n::string(435),
            Self::SortKey => i18n::string(562),
            Self::Artist => i18n::string(436),
            Self::Genre => i18n::string(550),
            Self::Designer => i18n::string(437),
            Self::Difficulty => i18n::string(438),
            Self::WeAttribute => i18n::string(439),
            Self::PlayLevel => i18n::string(440),
            Self::ChartConstant => i18n::string(441),
            Self::BaseTimeline => i18n::string(442),
            Self::Tutorial => i18n::string(443),
            Self::ClickSe => i18n::string(444),
            Self::StartOffset => i18n::string(445),
            Self::ExLong => i18n::string(511),
            Self::ExtendedField => i18n::string(587),
            Self::BasicBpm => i18n::string(510),
            Self::BgmFile => match i18n::language() {
                i18n::Language::English => "Audio Source",
                i18n::Language::Japanese => i18n::string(446),
            },
            Self::BgmOffset => i18n::string(447),
            Self::BgmPreviewStart => i18n::string(448),
            Self::BgmPreviewEnd => i18n::string(449),
            Self::BgmWaitEnd => i18n::string(513),
            Self::Jacket => i18n::string(450),
            Self::Background => i18n::string(451),
            Self::BackgroundScene => i18n::string(518),
            Self::BackgroundSync => i18n::string(516),
            Self::FieldBackground => i18n::string(452),
            Self::FieldScene => i18n::string(520),
            Self::FieldLineColor => i18n::string(453),
            Self::DownloadUrl => i18n::string(454),
            Self::Copyright => i18n::string(455),
            Self::License => i18n::string(456),
            Self::LicenseUrl => i18n::string(457),
            Self::ExVersion => "EXVER",
        }
    }

    fn editor(self) -> EditorKind {
        match self {
            Self::SongId
            | Self::Title
            | Self::SortKey
            | Self::Artist
            | Self::Designer
            | Self::WeAttribute
            | Self::BackgroundScene
            | Self::FieldScene
            | Self::DownloadUrl
            | Self::Copyright
            | Self::License
            | Self::LicenseUrl => EditorKind::Text,
            Self::BaseTimeline | Self::ExVersion => EditorKind::Int,
            Self::ChartConstant | Self::BasicBpm | Self::BgmOffset | Self::BgmPreviewStart | Self::BgmPreviewEnd => {
                EditorKind::Float
            }
            Self::Tutorial
            | Self::ClickSe
            | Self::StartOffset
            | Self::ExLong
            | Self::ExtendedField
            | Self::BgmWaitEnd
            | Self::BackgroundSync => EditorKind::Bool,
            Self::Difficulty | Self::FieldLineColor => EditorKind::StrictCombo,
            Self::Genre | Self::PlayLevel => EditorKind::EditableCombo,
            Self::BgmFile | Self::Jacket | Self::Background | Self::FieldBackground => EditorKind::File,
        }
    }

    fn file_prompt(self) -> &'static str {
        match (i18n::language(), self) {
            (Language::English, Self::BgmFile) => "Select BGM audio file",
            (Language::English, Self::Jacket) => "Select jacket image",
            (Language::English, Self::Background) => "Select background image or video",
            (Language::English, Self::FieldBackground) => "Select field background image",
            (Language::Japanese, Self::BgmFile) => "BGMファイルを選択",
            (Language::Japanese, Self::Jacket) => "ジャケット画像を選択",
            (Language::Japanese, Self::Background) => "背景画像・動画を選択",
            (Language::Japanese, Self::FieldBackground) => "フィールド背景画像を選択",
            _ => "Select file",
        }
    }

    fn indent_level(self) -> usize {
        usize::from(matches!(self, Self::BgmPreviewStart | Self::BgmPreviewEnd))
    }
}

impl Row {
    fn label(self) -> &'static str {
        match self {
            Self::Group(group) => group.label(),
            Self::BgmPreviewRange => i18n::string(431),
            Self::Prop(prop) => prop.label(),
        }
    }
}

/// Files in the chart's directory matching each combo's extension filter.
#[derive(Debug, Default)]
struct FolderFiles {
    bgm: Vec<String>,
    images: Vec<String>,
    backgrounds: Vec<String>,
}

impl FolderFiles {
    fn scan(dir: Option<&Path>) -> Self {
        let Some(dir) = dir else { return Self::default() };
        let Ok(entries) = fs::read_dir(dir) else { return Self::default() };
        let mut files = Self::default();
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let ext = Path::new(&name).extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
            let Some(ext) = ext.as_deref() else { continue };
            if BGM_EXTS.contains(&ext) {
                files.bgm.push(name.clone());
            }
            if IMAGE_EXTS.contains(&ext) {
                files.images.push(name.clone());
            }
            if BG_EXTS.contains(&ext) {
                files.backgrounds.push(name);
            }
        }
        files.bgm.sort_unstable();
        files.images.sort_unstable();
        files.backgrounds.sort_unstable();
        files
    }
}

/// Editable working copy of [`ChartMeta`], applying Margrete's live property rules (`FUN_14002a790`,
/// `FUN_140023ea0`) and OK commit rules (`FUN_140028da0`).
#[derive(Debug, Clone)]
struct Draft {
    meta: ChartMeta,
    /// Collapsed state of the six top-level groups (all expanded at start).
    collapsed: [bool; 6],
    /// Whether `BGM preview range` is expanded (collapsed at start, as in `cp45.png`).
    preview_expanded: bool,
}

impl Draft {
    fn new(meta: ChartMeta) -> Self {
        let mut draft = Self { meta, collapsed: [false; 6], preview_expanded: false };
        // `FUN_140023ea0(this, 1)` on init: extended field forces ULTIMA if difficulty is normal.
        if draft.meta.extended_field && !EXTENDED_DIFFICULTIES.contains(&draft.meta.difficulty) {
            draft.meta.difficulty = Difficulty::Ultima;
        }
        draft
    }

    /// Visible rows in exact `FUN_140024370` order.
    fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::with_capacity(40);
        let push_group = |rows: &mut Vec<Row>, group: Group| {
            rows.push(Row::Group(group));
            !self.collapsed[group.index()]
        };

        if push_group(&mut rows, Group::Song) {
            rows.extend([
                Row::Prop(Prop::SongId),
                Row::Prop(Prop::Title),
                Row::Prop(Prop::SortKey),
                Row::Prop(Prop::Artist),
                Row::Prop(Prop::Genre),
            ]);
        }
        if push_group(&mut rows, Group::Chart) {
            rows.push(Row::Prop(Prop::Designer));
            rows.push(Row::Prop(Prop::Difficulty));
            if self.meta.difficulty == Difficulty::WorldsEnd {
                rows.push(Row::Prop(Prop::WeAttribute));
            }
            rows.push(Row::Prop(Prop::PlayLevel));
            if self.meta.difficulty != Difficulty::WorldsEnd {
                rows.push(Row::Prop(Prop::ChartConstant));
            }
            rows.extend([
                Row::Prop(Prop::BaseTimeline),
                Row::Prop(Prop::Tutorial),
                Row::Prop(Prop::ClickSe),
                Row::Prop(Prop::StartOffset),
            ]);
            if self.meta.ex_version < 1 {
                rows.push(Row::Prop(Prop::ExLong));
            }
            rows.extend([Row::Prop(Prop::ExtendedField), Row::Prop(Prop::BasicBpm)]);
        }
        if push_group(&mut rows, Group::Bgm) {
            rows.extend([Row::Prop(Prop::BgmFile), Row::Prop(Prop::BgmOffset), Row::BgmPreviewRange]);
            if self.preview_expanded {
                rows.extend([Row::Prop(Prop::BgmPreviewStart), Row::Prop(Prop::BgmPreviewEnd)]);
            }
            rows.push(Row::Prop(Prop::BgmWaitEnd));
        }
        if push_group(&mut rows, Group::Display) {
            rows.extend([
                Row::Prop(Prop::Jacket),
                Row::Prop(Prop::Background),
                Row::Prop(Prop::BackgroundScene),
                Row::Prop(Prop::BackgroundSync),
                Row::Prop(Prop::FieldBackground),
                Row::Prop(Prop::FieldScene),
                Row::Prop(Prop::FieldLineColor),
            ]);
        }
        if push_group(&mut rows, Group::Copyright) {
            rows.extend([
                Row::Prop(Prop::DownloadUrl),
                Row::Prop(Prop::Copyright),
                Row::Prop(Prop::License),
                Row::Prop(Prop::LicenseUrl),
            ]);
        }
        if push_group(&mut rows, Group::Internals) {
            rows.push(Row::Prop(Prop::ExVersion));
        }
        rows
    }

    fn bool_label(value: bool) -> &'static str {
        i18n::string(if value { ENABLED } else { DISABLED })
    }

    /// Display text for `row`'s value column.
    fn display_value(&self, row: Row) -> String {
        match row {
            Row::Group(_) => String::new(),
            Row::BgmPreviewRange => {
                format!("{} – {} s", format_float(self.meta.bgm_preview_start), format_float(self.meta.bgm_preview_end))
            }
            Row::Prop(prop) => self.prop_value(prop),
        }
    }

    fn prop_value(&self, prop: Prop) -> String {
        let m = &self.meta;
        match prop {
            Prop::SongId => m.song_id.clone(),
            Prop::Title => m.title.clone(),
            Prop::SortKey => m.sort_key.clone(),
            Prop::Artist => m.artist.clone(),
            Prop::Genre => m.genre.clone(),
            Prop::Designer => m.designer.clone(),
            Prop::Difficulty => m.difficulty.label().to_owned(),
            Prop::WeAttribute => m.we_attribute.clone(),
            Prop::PlayLevel => m.play_level.clone(),
            Prop::ChartConstant => format_float(m.chart_constant),
            Prop::BaseTimeline => m.main_timeline.to_string(),
            Prop::Tutorial => Self::bool_label(m.tutorial).to_owned(),
            Prop::ClickSe => Self::bool_label(m.use_click).to_owned(),
            Prop::StartOffset => Self::bool_label(m.start_offset).to_owned(),
            Prop::ExLong => Self::bool_label(m.ex_long).to_owned(),
            Prop::ExtendedField => Self::bool_label(m.extended_field).to_owned(),
            Prop::BasicBpm => format_float(m.main_bpm),
            Prop::BgmFile => m.bgm_file.clone(),
            Prop::BgmOffset => format_float(m.bgm_offset),
            Prop::BgmPreviewStart => format_float(m.bgm_preview_start),
            Prop::BgmPreviewEnd => format_float(m.bgm_preview_end),
            Prop::BgmWaitEnd => Self::bool_label(m.bgm_wait_end).to_owned(),
            Prop::Jacket => m.jacket.clone(),
            Prop::Background => m.background.clone(),
            Prop::BackgroundScene => m.background_scene.clone(),
            Prop::BackgroundSync => Self::bool_label(m.background_sync).to_owned(),
            Prop::FieldBackground => m.field_background.clone(),
            Prop::FieldScene => m.field_scene.clone(),
            Prop::FieldLineColor => field_color_name(m.field_color_index).to_owned(),
            Prop::DownloadUrl => m.download_url.clone(),
            Prop::Copyright => m.copyright.clone(),
            Prop::License => m.license.clone(),
            Prop::LicenseUrl => m.license_url.clone(),
            Prop::ExVersion => m.ex_version.to_string(),
        }
    }

    fn bool_value(&self, prop: Prop) -> bool {
        let m = &self.meta;
        match prop {
            Prop::Tutorial => m.tutorial,
            Prop::ClickSe => m.use_click,
            Prop::StartOffset => m.start_offset,
            Prop::ExLong => m.ex_long,
            Prop::ExtendedField => m.extended_field,
            Prop::BgmWaitEnd => m.bgm_wait_end,
            Prop::BackgroundSync => m.background_sync,
            _ => false,
        }
    }

    /// Choices shown in the drop-down list of `prop`, if any.
    fn options(&self, prop: Prop, files: &FolderFiles) -> Vec<String> {
        match prop {
            Prop::Genre => GENRES.iter().map(|&s| s.to_owned()).collect(),
            Prop::PlayLevel => PLAY_LEVELS.iter().map(|&s| s.to_owned()).collect(),
            Prop::Difficulty => {
                let list: &[Difficulty] = if self.meta.extended_field { &EXTENDED_DIFFICULTIES } else { &NORMAL_DIFFICULTIES };
                list.iter().map(|d| d.label().to_owned()).collect()
            }
            Prop::FieldLineColor => FIELD_COLORS.iter().map(|&s| s.to_owned()).collect(),
            Prop::Tutorial
            | Prop::ClickSe
            | Prop::StartOffset
            | Prop::ExLong
            | Prop::ExtendedField
            | Prop::BgmWaitEnd
            | Prop::BackgroundSync => vec![i18n::string(ENABLED).to_owned(), i18n::string(DISABLED).to_owned()],
            Prop::BgmFile => files.bgm.clone(),
            Prop::Jacket | Prop::FieldBackground => files.images.clone(),
            Prop::Background => files.backgrounds.clone(),
            _ => Vec::new(),
        }
    }

    /// Writes `value` into `prop` and runs Margrete's live property reactions (`FUN_14002a790`).
    fn set_prop(&mut self, prop: Prop, value: &str) {
        let m = &mut self.meta;
        match prop {
            Prop::SongId => value.clone_into(&mut m.song_id),
            Prop::Title => value.clone_into(&mut m.title),
            Prop::SortKey => value.clone_into(&mut m.sort_key),
            Prop::Artist => value.clone_into(&mut m.artist),
            Prop::Genre => value.clone_into(&mut m.genre),
            Prop::Designer => value.clone_into(&mut m.designer),
            Prop::Difficulty => {
                if let Some(diff) = parse_difficulty(value) {
                    m.difficulty = diff;
                }
            }
            Prop::WeAttribute => value.clone_into(&mut m.we_attribute),
            Prop::PlayLevel => value.clone_into(&mut m.play_level),
            Prop::ChartConstant => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.chart_constant = parsed;
                }
            }
            Prop::BaseTimeline => {
                if let Ok(parsed) = value.trim().parse::<i32>() {
                    m.main_timeline = parsed;
                }
            }
            Prop::Tutorial => m.tutorial = parse_bool(value),
            Prop::ClickSe => m.use_click = parse_bool(value),
            Prop::StartOffset => m.start_offset = parse_bool(value),
            Prop::ExLong => {
                let on = parse_bool(value);
                m.ex_long = on;
                // `FUN_14002a790`: turning on prepends `【Ex】` to Designer if absent; turning
                // off strips a leading `【Ex】`.
                if on {
                    if !m.designer.starts_with(EX_PREFIX) {
                        m.designer = format!("{EX_PREFIX}{}", m.designer);
                    }
                } else if let Some(rest) = m.designer.strip_prefix(EX_PREFIX) {
                    m.designer = rest.to_owned();
                }
            }
            Prop::ExtendedField => {
                m.extended_field = parse_bool(value);
                if m.extended_field && !EXTENDED_DIFFICULTIES.contains(&m.difficulty) {
                    m.difficulty = Difficulty::Ultima;
                }
            }
            Prop::BasicBpm => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.main_bpm = parsed;
                }
            }
            Prop::BgmFile => value.clone_into(&mut m.bgm_file),
            Prop::BgmOffset => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.bgm_offset = parsed;
                }
            }
            Prop::BgmPreviewStart => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.bgm_preview_start = parsed;
                }
            }
            Prop::BgmPreviewEnd => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.bgm_preview_end = parsed;
                }
            }
            Prop::BgmWaitEnd => m.bgm_wait_end = parse_bool(value),
            Prop::Jacket => value.clone_into(&mut m.jacket),
            Prop::Background => value.clone_into(&mut m.background),
            Prop::BackgroundScene => value.clone_into(&mut m.background_scene),
            Prop::BackgroundSync => m.background_sync = parse_bool(value),
            Prop::FieldBackground => value.clone_into(&mut m.field_background),
            Prop::FieldScene => value.clone_into(&mut m.field_scene),
            Prop::FieldLineColor => {
                if let Some(index) = FIELD_COLORS.iter().position(|&name| name == value) {
                    #[expect(clippy::cast_possible_truncation, clippy::cast_possible_wrap, reason = "FIELD_COLORS has 10 items")]
                    let raw = index as i32 - 1;
                    m.field_color_index = raw;
                }
            }
            Prop::DownloadUrl => value.clone_into(&mut m.download_url),
            Prop::Copyright => value.clone_into(&mut m.copyright),
            Prop::License => value.clone_into(&mut m.license),
            Prop::LicenseUrl => value.clone_into(&mut m.license_url),
            Prop::ExVersion => {
                if let Ok(parsed) = value.trim().parse::<i32>() {
                    m.ex_version = parsed;
                }
            }
        }
    }

    /// Toggles a boolean property or cycles a strict combo on double-click.
    fn cycle_prop(&mut self, prop: Prop) {
        match prop.editor() {
            EditorKind::Bool => {
                let current = parse_bool(&self.prop_value(prop));
                self.set_prop(prop, Self::bool_label(!current));
            }
            EditorKind::StrictCombo => {
                let options = self.options(prop, &FolderFiles::default());
                if options.is_empty() {
                    return;
                }
                let current = self.prop_value(prop);
                let next = options.iter().position(|o| *o == current).map_or(0, |i| (i + 1) % options.len());
                self.set_prop(prop, &options[next]);
            }
            _ => {}
        }
    }

    /// Finalizes `meta` the way `CDialogChartProperty_General::OnOK` (`FUN_140028da0`) does.
    fn finish(mut self, comment: String) -> ChartMeta {
        if self.meta.extended_field {
            if self.meta.difficulty != Difficulty::WorldsEnd {
                self.meta.difficulty = Difficulty::Ultima;
            }
            if self.meta.difficulty == Difficulty::Ultima && leading_int(&self.meta.play_level) < 16 {
                "16".clone_into(&mut self.meta.play_level);
            }
        }
        self.meta.comment = comment;
        self.meta
    }
}

/// Formats a float cleanly without noisy trailing zeros (e.g. `120.0` -> `"120"`, `14.5` -> `"14.5"`).
fn format_float(value: f64) -> String {
    let normalized = if value == 0.0 { 0.0 } else { value };
    let formatted = format!("{normalized:.6}");
    formatted.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Optional swatch color for [`FIELD_COLORS`] names (`"Auto"` has no fixed color).
fn field_color_swatch(name: &str) -> Option<u32> {
    match name {
        "White" => Some(0xe8_e9ef),
        "Red" => Some(0xef_4444),
        "Orange" => Some(0xf9_7316),
        "Yellow" => Some(0xea_b308),
        "Lime" => Some(0x84_cc16),
        "Green" => Some(0x22_c55e),
        "Teal" => Some(0x14_b8a6),
        "Blue" => Some(0x3b_82f6),
        "Purple" => Some(0xa8_55f7),
        _ => None,
    }
}

/// Name in [`FIELD_COLORS`] for `field_color_index` (`-1` => `"Auto"`, `0` => `"White"`, ...).
fn field_color_name(index: i32) -> &'static str {
    usize::try_from(index + 1).ok().and_then(|i| FIELD_COLORS.get(i).copied()).unwrap_or("Auto")
}

fn parse_difficulty(label: &str) -> Option<Difficulty> {
    Difficulty::ALL.iter().copied().find(|d| d.label() == label)
}

fn parse_bool(text: &str) -> bool {
    text == i18n::string(ENABLED) || text.eq_ignore_ascii_case("enabled") || text.eq_ignore_ascii_case("true")
}

/// Leading base-10 integer of `text`, as `wcstol(text, nullptr, 10)` reads it (`FUN_1402a8f4c`).
fn leading_int(text: &str) -> i32 {
    let trimmed = text.trim_start();
    let mut chars = trimmed.chars().peekable();
    let neg = match chars.peek().copied() {
        Some('-') => {
            chars.next();
            true
        }
        Some('+') => {
            chars.next();
            false
        }
        _ => false,
    };
    let digits: String = chars.take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return 0;
    }
    let val = digits.parse::<i32>().unwrap_or(i32::MAX);
    if neg { val.saturating_neg() } else { val }
}

/// Whether `chart` has any note extending outside the normal 16-lane field (`FUN_1400675e0`).
pub(super) fn has_notes_outside_field(chart: &Chart) -> bool {
    fn any_outside(notes: &[Note]) -> bool {
        notes.iter().any(|note| note.x < 0 || note.x + note.width > FIELD_LANES || any_outside(&note.children))
    }
    any_outside(&chart.notes)
}

/// Multi-line plain-text buffer for the Comments tab (dialog 320).
#[derive(Debug, Clone)]
struct MultiEdit {
    /// Stored with `\n` line endings.
    text: String,
    /// Caret position in characters.
    caret: usize,
    /// Selection anchor in characters (equals `caret` when nothing is selected).
    anchor: usize,
    /// First visible line index.
    scroll_line: usize,
}

impl MultiEdit {
    fn new(text: &str) -> Self {
        let normalized = text.replace("\r\n", "\n");
        let len = normalized.chars().count();
        Self { text: normalized, caret: len, anchor: len, scroll_line: 0 }
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    fn byte_at(&self, char_idx: usize) -> usize {
        self.text.char_indices().nth(char_idx).map_or(self.text.len(), |(b, _)| b)
    }

    fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    fn selected_text(&self) -> &str {
        let (a, b) = self.selection();
        &self.text[self.byte_at(a)..self.byte_at(b)]
    }

    fn delete_selection(&mut self) -> bool {
        let (a, b) = self.selection();
        if a == b {
            return false;
        }
        self.text.replace_range(self.byte_at(a)..self.byte_at(b), "");
        self.caret = a;
        self.anchor = a;
        true
    }

    fn insert(&mut self, s: &str) {
        let clean = s.replace("\r\n", "\n").replace('\r', "\n");
        self.delete_selection();
        let at = self.byte_at(self.caret);
        self.text.insert_str(at, &clean);
        self.caret += clean.chars().count();
        self.anchor = self.caret;
    }

    fn move_to(&mut self, pos: usize, extend: bool) {
        self.caret = pos.min(self.len());
        if !extend {
            self.anchor = self.caret;
        }
    }

    /// `(line_index, column_in_chars)` of `char_idx`.
    fn line_col(&self, char_idx: usize) -> (usize, usize) {
        let mut line = 0;
        let mut col = 0;
        for (i, ch) in self.text.chars().enumerate() {
            if i == char_idx {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }
        (line, col)
    }

    /// Character index at `(target_line, target_col)`, clamping `target_col` to that line's length.
    fn index_of(&self, target_line: usize, target_col: usize) -> usize {
        let mut line = 0;
        let mut col = 0;
        for (i, ch) in self.text.chars().enumerate() {
            if line == target_line && (col == target_col || ch == '\n') {
                return i;
            }
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }
        self.len()
    }

    fn move_vertical(&mut self, delta: isize, extend: bool) {
        let (line, col) = self.line_col(self.caret);
        let line_count = self.text.split('\n').count();
        let next_line = line.saturating_add_signed(delta).min(line_count.saturating_sub(1));
        self.move_to(self.index_of(next_line, col), extend);
    }

    fn line_bounds(&self, char_idx: usize) -> (usize, usize) {
        let (line, _) = self.line_col(char_idx);
        let start = self.index_of(line, 0);
        let end = self.text[self.byte_at(start)..]
            .find('\n')
            .map_or(self.len(), |off| start + self.text[self.byte_at(start)..self.byte_at(start) + off].chars().count());
        (start, end)
    }

    fn ensure_visible(&mut self, visible_lines: usize) {
        let (line, _) = self.line_col(self.caret);
        if line < self.scroll_line {
            self.scroll_line = line;
        } else if visible_lines > 0 && line >= self.scroll_line + visible_lines {
            self.scroll_line = line + 1 - visible_lines;
        }
    }

    fn key(&mut self, key: &str, shift: bool, visible_lines: usize) -> bool {
        match key {
            "left" => {
                let next = if !shift && self.caret != self.anchor { self.selection().0 } else { self.caret.saturating_sub(1) };
                self.move_to(next, shift);
            }
            "right" => {
                let next =
                    if !shift && self.caret != self.anchor { self.selection().1 } else { (self.caret + 1).min(self.len()) };
                self.move_to(next, shift);
            }
            "up" => self.move_vertical(-1, shift),
            "down" => self.move_vertical(1, shift),
            "home" => {
                let (start, _) = self.line_bounds(self.caret);
                self.move_to(start, shift);
            }
            "end" => {
                let (_, end) = self.line_bounds(self.caret);
                self.move_to(end, shift);
            }
            "backspace" => {
                if !self.delete_selection() && self.caret > 0 {
                    let from = self.byte_at(self.caret - 1);
                    let to = self.byte_at(self.caret);
                    self.text.replace_range(from..to, "");
                    self.caret -= 1;
                    self.anchor = self.caret;
                }
            }
            "delete" => {
                if !self.delete_selection() && self.caret < self.len() {
                    let from = self.byte_at(self.caret);
                    let to = self.byte_at(self.caret + 1);
                    self.text.replace_range(from..to, "");
                }
            }
            "enter" => self.insert("\n"),
            _ => return false,
        }
        self.ensure_visible(visible_lines);
        true
    }
}

/// Active inline edit state for the currently selected property row.
#[derive(Debug)]
struct ActiveEdit {
    prop: Prop,
    edit: Edit,
}

/// Open drop-down list for a combo or boolean property.
#[derive(Debug)]
struct OpenDropdown {
    prop: Prop,
    options: Vec<String>,
    hot: usize,
    scroll: usize,
}

/// The two-tab Chart Property dialog window.
pub(super) struct PropertyDialog {
    shell: WeakEntity<Shell>,
    chart_path: Option<PathBuf>,
    tab: Tab,
    draft: Draft,
    files: FolderFiles,
    selected: usize,
    scroll: usize,
    active_edit: Option<ActiveEdit>,
    dropdown: Option<OpenDropdown>,
    comment: MultiEdit,
    scanned_bpm: Option<f64>,
    scan_status: Option<String>,
    focus: FocusHandle,
}

impl PropertyDialog {
    fn new(shell: WeakEntity<Shell>, meta: ChartMeta, chart_path: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let comment = MultiEdit::new(&meta.comment);
        let chart_dir = chart_path.as_deref().and_then(Path::parent);
        Self {
            shell,
            files: FolderFiles::scan(chart_dir),
            chart_path,
            tab: Tab::BasicInfo,
            draft: Draft::new(meta),
            selected: 1, // First property row (Song ID)
            scroll: 0,
            active_edit: None,
            dropdown: None,
            comment,
            scanned_bpm: None,
            scan_status: None,
            focus: cx.focus_handle(),
        }
    }

    fn window_options(parent: Bounds<Pixels>) -> WindowOptions {
        let size = size(px(CLIENT_WIDTH), px(CAPTION.0 + CLIENT_HEIGHT));
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(i18n::string(TITLE).into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    fn visible_grid_rows() -> usize {
        ((GRID_HEIGHT - 2.0) / ROW_HEIGHT) as usize
    }

    fn visible_comment_lines() -> usize {
        ((GRID_HEIGHT - 20.0) / COMMENT_LINE_HEIGHT) as usize
    }

    fn commit_edit(&mut self) {
        if let Some(active) = self.active_edit.take() {
            self.draft.set_prop(active.prop, &active.edit.text);
        }
    }

    fn clamp_scroll(&mut self, row_count: usize) {
        let visible = Self::visible_grid_rows();
        let max_scroll = row_count.saturating_sub(visible);
        self.scroll = self.scroll.min(max_scroll);
        if self.selected >= row_count {
            self.selected = row_count.saturating_sub(1);
        }
    }

    fn ensure_selected_visible(&mut self, row_count: usize) {
        let visible = Self::visible_grid_rows();
        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if visible > 0 && self.selected >= self.scroll + visible {
            self.scroll = self.selected + 1 - visible;
        }
        self.clamp_scroll(row_count);
    }

    fn select_row(&mut self, index: usize, begin_edit: bool) {
        self.commit_edit();
        self.dropdown = None;
        let rows = self.draft.rows();
        if rows.is_empty() {
            return;
        }
        self.selected = index.min(rows.len() - 1);
        self.ensure_selected_visible(rows.len());
        if begin_edit && let Row::Prop(prop) = rows[self.selected] {
            match prop.editor() {
                EditorKind::Text | EditorKind::Int | EditorKind::Float | EditorKind::EditableCombo | EditorKind::File => {
                    self.active_edit = Some(ActiveEdit { prop, edit: Edit::selected(&self.draft.prop_value(prop)) });
                }
                EditorKind::Bool | EditorKind::StrictCombo => {}
            }
        }
    }

    fn toggle_bool_prop(&mut self, prop: Prop) {
        self.commit_edit();
        self.dropdown = None;
        self.draft.cycle_prop(prop);
        let rows = self.draft.rows();
        if let Some(pos) = rows.iter().position(|&r| r == Row::Prop(prop)) {
            self.selected = pos;
        }
        self.ensure_selected_visible(rows.len());
    }

    fn browse_file(&mut self, prop: Prop, row_index: usize, window: &Window, cx: &mut Context<Self>) {
        self.select_row(row_index, false);
        let options =
            PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some(prop.file_prompt().into()) };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            this.update(cx, |this, cx| {
                this.commit_edit();
                this.dropdown = None;
                let stored = stored_bgm_path(this.chart_path.as_deref(), &path);
                this.draft.set_prop(prop, &stored);
                let rows = this.draft.rows();
                if let Some(pos) = rows.iter().position(|&r| r == Row::Prop(prop)) {
                    this.selected = pos;
                }
                this.ensure_selected_visible(rows.len());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn clear_file(&mut self, prop: Prop, row_index: usize) {
        self.select_row(row_index, false);
        self.draft.set_prop(prop, "");
    }

    fn toggle_group_or_range(&mut self, row: Row) {
        self.commit_edit();
        self.dropdown = None;
        match row {
            Row::Group(group) => {
                let idx = group.index();
                self.draft.collapsed[idx] = !self.draft.collapsed[idx];
            }
            Row::BgmPreviewRange => {
                self.draft.preview_expanded = !self.draft.preview_expanded;
            }
            Row::Prop(_) => return,
        }
        let rows = self.draft.rows();
        self.clamp_scroll(rows.len());
    }

    fn toggle_dropdown(&mut self, prop: Prop) {
        if self.dropdown.as_ref().is_some_and(|d| d.prop == prop) {
            self.dropdown = None;
            return;
        }
        self.commit_edit();
        let options = self.draft.options(prop, &self.files);
        if options.is_empty() {
            return;
        }
        let current = self.draft.prop_value(prop);
        let hot = options.iter().position(|o| *o == current).unwrap_or(0);
        let scroll = hot.saturating_sub(DROPDOWN_MAX_ROWS / 2).min(options.len().saturating_sub(DROPDOWN_MAX_ROWS));
        self.dropdown = Some(OpenDropdown { prop, options, hot, scroll });
    }

    fn pick_dropdown(&mut self, index: usize) {
        let Some(dropdown) = self.dropdown.take() else { return };
        if let Some(value) = dropdown.options.get(index) {
            self.draft.set_prop(dropdown.prop, value);
            let rows = self.draft.rows();
            // Re-anchor selection on the same property if visibility above it changed.
            if let Some(pos) = rows.iter().position(|&r| r == Row::Prop(dropdown.prop)) {
                self.selected = pos;
            }
            self.ensure_selected_visible(rows.len());
        }
    }

    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_edit();
        self.dropdown = None;
        if confirm {
            let meta = self.draft.clone().finish(self.comment.text.clone());
            let scanned_bpm = self.scanned_bpm;
            let blocked = self
                .shell
                .update(cx, |shell, cx| {
                    let blocked = shell.apply_chart_property(meta, scanned_bpm, cx);
                    cx.notify();
                    blocked
                })
                .unwrap_or(false);
            if blocked {
                let message = i18n::string(EXTENDED_FIELD_BLOCKED);
                let (title, detail) = message.split_once('\n').map_or((message, None), |(a, b)| (a, Some(b)));
                drop(window.prompt(PromptLevel::Warning, title, detail, &["OK"], cx));
            }
        }
        window.remove_window();
    }

    fn browse_label() -> &'static str {
        match i18n::language() {
            Language::English => "Browse...",
            Language::Japanese => "参照...",
        }
    }

    fn empty_file_placeholder() -> &'static str {
        match i18n::language() {
            Language::English => "No file selected",
            Language::Japanese => "未選択",
        }
    }

    fn empty_comment_placeholder() -> &'static str {
        match i18n::language() {
            Language::English => "Add chart comments or notes...",
            Language::Japanese => "譜面のコメントを入力...",
        }
    }

    fn help_label() -> &'static str {
        match i18n::language() {
            Language::English => "Help",
            Language::Japanese => "ヘルプ",
        }
    }

    fn scan_metadata_label() -> &'static str {
        match i18n::language() {
            Language::English => "Fetch Metadata",
            Language::Japanese => "メタデータ読込",
        }
    }

    /// Scans MusicBrainz Picard / audio tags from the currently configured BGM file (if it
    /// resolves to an existing file), or opens a file picker to choose an audio file to scan.
    fn scan_metadata(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.commit_edit();
        self.dropdown = None;
        if let Some(path) = resolve_music_path(self.chart_path.as_deref(), &self.draft.meta.bgm_file)
            && path.is_file()
        {
            self.apply_scanned_audio(&path, false);
            cx.notify();
            return;
        }
        let options = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            this.update(cx, |this, cx| {
                this.apply_scanned_audio(&path, true);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Reads tags from `audio_path` and populates the draft fields and Comments editor.
    fn apply_scanned_audio(&mut self, audio_path: &Path, set_bgm_path: bool) {
        if set_bgm_path {
            self.draft.meta.bgm_file = stored_bgm_path(self.chart_path.as_deref(), audio_path);
        }
        let tags = margrete_audio::read_tags(audio_path);
        let updated = apply_tags_to_meta(&mut self.draft.meta, Some(audio_path), &tags, set_bgm_path);
        if tags.comment.is_some() {
            self.comment = MultiEdit::new(&self.draft.meta.comment);
        }
        if tags.bpm.is_some() {
            self.scanned_bpm = tags.bpm;
        }
        self.scan_status = Some(match (i18n::language(), updated) {
            (Language::English, 0) => "No metadata tags found".to_owned(),
            (Language::English, 1) => "Loaded 1 tag".to_owned(),
            (Language::English, n) => format!("Loaded {n} tags"),
            (Language::Japanese, 0) => "メタデータが見つかりません".to_owned(),
            (Language::Japanese, n) => format!("{n}件のタグを読み込みました"),
        });
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let (key, shift, ctrl) = (ks.key.as_str(), ks.modifiers.shift, ks.modifiers.control);
        if self.tab == Tab::Comments {
            self.on_comment_key(key, shift, ctrl, ks.key_char.as_deref(), ks.modifiers.alt, window, cx);
            cx.notify();
            return;
        }
        if let Some(dropdown) = self.dropdown.as_mut() {
            match key {
                "escape" => self.dropdown = None,
                "enter" => {
                    let hot = dropdown.hot;
                    self.pick_dropdown(hot);
                }
                "up" => {
                    dropdown.hot = dropdown.hot.saturating_sub(1);
                    if dropdown.hot < dropdown.scroll {
                        dropdown.scroll = dropdown.hot;
                    }
                }
                "down" => {
                    dropdown.hot = (dropdown.hot + 1).min(dropdown.options.len().saturating_sub(1));
                    if dropdown.hot >= dropdown.scroll + DROPDOWN_MAX_ROWS {
                        dropdown.scroll = dropdown.hot + 1 - DROPDOWN_MAX_ROWS;
                    }
                }
                _ => return,
            }
            cx.notify();
            return;
        }
        if let Some(active) = self.active_edit.as_mut() {
            match key {
                "escape" => self.active_edit = None,
                "enter" => {
                    self.commit_edit();
                    let rows = self.draft.rows();
                    self.clamp_scroll(rows.len());
                }
                "up" => self.select_row(self.selected.saturating_sub(1), false),
                "down" => self.select_row(self.selected + 1, false),
                "a" if ctrl => active.edit = Edit::selected(&active.edit.text),
                "c" if ctrl => {
                    if !active.edit.text.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(active.edit.text.clone()));
                    }
                }
                "v" if ctrl => {
                    if let Some(clip) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        active.edit.insert(&clip.replace(['\r', '\n'], ""));
                    }
                }
                _ => {
                    if !active.edit.key(key, shift)
                        && let Some(typed) = ks.key_char.as_deref().filter(|_| !ctrl && !ks.modifiers.alt)
                    {
                        active.edit.insert(typed);
                    }
                }
            }
            cx.notify();
            return;
        }
        let rows = self.draft.rows();
        match key {
            "escape" => self.finish(false, window, cx),
            "enter" => self.finish(true, window, cx),
            "up" => self.select_row(self.selected.saturating_sub(1), false),
            "down" => self.select_row(self.selected + 1, false),
            "home" => self.select_row(0, false),
            "end" => self.select_row(rows.len().saturating_sub(1), false),
            "pageup" => self.select_row(self.selected.saturating_sub(Self::visible_grid_rows()), false),
            "pagedown" => self.select_row(self.selected + Self::visible_grid_rows(), false),
            "space" => {
                if let Some(&row) = rows.get(self.selected) {
                    match row {
                        Row::Group(_) | Row::BgmPreviewRange => self.toggle_group_or_range(row),
                        Row::Prop(prop) => match prop.editor() {
                            EditorKind::Bool => self.toggle_bool_prop(prop),
                            EditorKind::StrictCombo => self.toggle_dropdown(prop),
                            _ => self.select_row(self.selected, true),
                        },
                    }
                }
            }
            "left" | "right" => {
                if let Some(&row) = rows.get(self.selected) {
                    let expand = key == "right";
                    match row {
                        Row::Group(group) if self.draft.collapsed[group.index()] == expand => self.toggle_group_or_range(row),
                        Row::BgmPreviewRange if self.draft.preview_expanded != expand => self.toggle_group_or_range(row),
                        _ => return,
                    }
                }
            }
            _ => return,
        }
        cx.notify();
    }

    #[expect(clippy::too_many_arguments, reason = "forwards keystroke parts directly from KeyDownEvent")]
    fn on_comment_key(
        &mut self,
        key: &str,
        shift: bool,
        ctrl: bool,
        key_char: Option<&str>,
        alt: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let visible = Self::visible_comment_lines();
        match key {
            "escape" => self.finish(false, window, cx),
            "a" if ctrl => {
                self.comment.anchor = 0;
                self.comment.caret = self.comment.len();
            }
            "c" if ctrl => {
                let s = self.comment.selected_text().to_owned();
                if !s.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(s));
                }
            }
            "x" if ctrl => {
                let s = self.comment.selected_text().to_owned();
                if !s.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(s));
                    self.comment.delete_selection();
                }
            }
            "v" if ctrl => {
                if let Some(clip) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.comment.insert(&clip);
                    self.comment.ensure_visible(visible);
                }
            }
            _ => {
                if !self.comment.key(key, shift, visible)
                    && let Some(typed) = key_char.filter(|_| !ctrl && !alt)
                {
                    self.comment.insert(typed);
                    self.comment.ensure_visible(visible);
                }
            }
        }
    }

    fn on_wheel(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let lines = match event.delta {
            ScrollDelta::Lines(delta) => delta.y,
            ScrollDelta::Pixels(delta) => f32::from(delta.y) / ROW_HEIGHT,
        };
        #[expect(clippy::cast_possible_truncation, reason = "small scroll step in rows")]
        let step = if lines > 0.0 { -(lines.ceil() as isize).max(1) } else { (-lines.floor() as isize).max(1) };
        if self.tab == Tab::Comments {
            let total = self.comment.text.split('\n').count();
            let max_scroll = total.saturating_sub(Self::visible_comment_lines());
            self.comment.scroll_line = self.comment.scroll_line.saturating_add_signed(step).min(max_scroll);
        } else if let Some(dropdown) = self.dropdown.as_mut() {
            let max_scroll = dropdown.options.len().saturating_sub(DROPDOWN_MAX_ROWS);
            dropdown.scroll = dropdown.scroll.saturating_add_signed(step).min(max_scroll);
        } else {
            let rows = self.draft.rows();
            let max_scroll = rows.len().saturating_sub(Self::visible_grid_rows());
            self.scroll = self.scroll.saturating_add_signed(step).min(max_scroll);
        }
        cx.notify();
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> Div {
        let tab = |which: Tab, label: &'static str| {
            let active = self.tab == which;
            div()
                .id(("prop-tab", which as usize))
                .h(px(TAB_HEIGHT - 6.0))
                .px(px(14.0))
                .rounded(px(5.0))
                .border_1()
                .flex()
                .items_center()
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(rgb(ACCENT_BG))
                        .border_color(rgb(ACCENT_BORDER))
                        .text_color(rgb(ACCENT_INK))
                        .font_weight(gpui::FontWeight::MEDIUM)
                })
                .when(!active, |d| {
                    d.border_color(rgb(TRAY_BG))
                        .text_color(rgb(INK_MUTED))
                        .hover(|h| h.bg(rgb(HOVER_BG)).text_color(rgb(INK_PRIMARY)))
                })
                .child(label)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.commit_edit();
                        this.dropdown = None;
                        this.tab = which;
                        cx.notify();
                    }),
                )
        };
        div().mb(px(TAB_GAP)).flex().child(
            div()
                .h(px(TAB_HEIGHT))
                .p(px(2.0))
                .rounded(px(7.0))
                .bg(rgb(TRAY_BG))
                .border_1()
                .border_color(rgb(TRAY_BORDER))
                .flex()
                .items_center()
                .gap(px(2.0))
                .child(tab(Tab::BasicInfo, i18n::dialog(106, "Basic Info")))
                .child(tab(Tab::Comments, i18n::dialog(320, "Comments"))),
        )
    }

    fn render_disclosure(expanded: bool, tint: u32) -> Div {
        div()
            .relative()
            .w(px(12.0))
            .h(px(12.0))
            .flex_shrink_0()
            .child(if expanded {
                div().absolute().left(px(2.0)).top(px(4.0)).children(runs(&CHEVRON_DOWN, rgb(tint)))
            } else {
                div().absolute().left(px(4.0)).top(px(2.0)).children(runs(&CHEVRON_RIGHT, rgb(tint)))
            })
    }

    fn render_basic_info(&self, cx: &mut Context<Self>) -> Div {
        let rows = self.draft.rows();
        let visible = Self::visible_grid_rows();
        let grid_width = CLIENT_WIDTH - OUTER_PAD * 2.0 - PAGE_INSET * 2.0 - 2.0;
        let list_width = grid_width - SCROLLBAR_WIDTH - 2.0;
        let value_width = list_width - ROW_PAD_X * 2.0 - NAME_WIDTH - COL_GAP;
        let mut list = div()
            .flex()
            .flex_col()
            .w(px(list_width))
            .h(px(GRID_HEIGHT - 2.0))
            .rounded_l(px(6.0))
            .overflow_hidden();

        for (offset, &row) in rows.iter().skip(self.scroll).take(visible).enumerate() {
            let row_index = self.scroll + offset;
            let selected = row_index == self.selected;
            list = list.child(self.render_row(row_index, row, selected, value_width, cx));
        }

        let scrollbar = self.render_grid_scrollbar(rows.len(), visible, cx);
        let grid_box = div()
            .id("prop-grid")
            .relative()
            .w(px(grid_width))
            .h(px(GRID_HEIGHT))
            .rounded(px(7.0))
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(TRAY_BORDER))
            .flex()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.commit_edit();
                    this.dropdown = None;
                    cx.notify();
                }),
            )
            .child(list)
            .child(scrollbar)
            .when_some(self.render_dropdown(&rows, value_width, cx), Stateful::child);

        div().flex().flex_col().child(grid_box)
    }

    fn render_row(&self, row_index: usize, row: Row, selected: bool, value_width: f32, cx: &mut Context<Self>) -> AnyElement {
        match row {
            Row::Group(group) => self.render_group_row(row_index, group, selected, cx),
            Row::BgmPreviewRange => self.render_range_row(row_index, selected, value_width, cx),
            Row::Prop(prop) => self.render_prop_row(row_index, prop, selected, value_width, cx),
        }
    }

    fn render_group_row(&self, row_index: usize, group: Group, selected: bool, cx: &mut Context<Self>) -> AnyElement {
        let expanded = !self.draft.collapsed[group.index()];
        let row = Row::Group(group);
        div()
            .id(("prop-row", row_index))
            .relative()
            .h(px(ROW_HEIGHT))
            .w_full()
            .px(px(ROW_PAD_X))
            .flex()
            .items_center()
            .gap(px(7.0))
            .bg(rgb(if selected { ACCENT_BG } else { CHROME_BG }))
            .border_b_1()
            .border_color(rgb(CHROME_BORDER))
            .hover(|d| d.bg(rgb(if selected { ACCENT_BG } else { HOVER_BG })))
            .cursor_pointer()
            .child(Self::render_disclosure(expanded, if selected { ACCENT_INK } else { INK_MUTED }))
            .child(
                div()
                    .text_size(px(11.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(if selected { ACCENT_INK } else { INK_PRIMARY }))
                    .child(group.label()),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.select_row(row_index, false);
                    this.toggle_group_or_range(row);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    fn render_range_row(&self, row_index: usize, selected: bool, value_width: f32, cx: &mut Context<Self>) -> AnyElement {
        let expanded = self.draft.preview_expanded;
        let row = Row::BgmPreviewRange;
        let value = self.draft.display_value(row);
        div()
            .id(("prop-row", row_index))
            .relative()
            .h(px(ROW_HEIGHT))
            .w_full()
            .px(px(ROW_PAD_X))
            .flex()
            .items_center()
            .gap(px(COL_GAP))
            .bg(rgb(if selected { SELECTED_ROW_BG } else { SUBBAR_BG }))
            .border_b_1()
            .border_color(rgb(TRAY_BORDER))
            .hover(|d| d.bg(rgb(HOVER_BG)))
            .cursor_pointer()
            .when(selected, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.0)).bg(rgb(ACCENT_BORDER))))
            .child(
                div()
                    .w(px(NAME_WIDTH))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .overflow_hidden()
                    .text_color(rgb(if selected { INK_PRIMARY } else { INK_MUTED }))
                    .child(Self::render_disclosure(expanded, if selected { INK_PRIMARY } else { INK_MUTED }))
                    .child(row.label()),
            )
            .child(
                div()
                    .w(px(value_width))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .h(px(CONTROL_HEIGHT))
                            .px(px(9.0))
                            .rounded(px(5.0))
                            .bg(rgb(TRAY_BG))
                            .border_1()
                            .border_color(rgb(TRAY_BORDER))
                            .text_size(px(11.5))
                            .text_color(rgb(INK_MUTED))
                            .flex()
                            .items_center()
                            .child(value),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.select_row(row_index, false);
                    this.toggle_group_or_range(row);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    fn render_bool_control(&self, row_index: usize, prop: Prop, cx: &mut Context<Self>) -> AnyElement {
        let on = self.draft.bool_value(prop);
        let label = Draft::bool_label(on);
        div()
            .id(("prop-bool", row_index))
            .h(px(CONTROL_HEIGHT))
            .flex()
            .items_center()
            .gap(px(9.0))
            .cursor_pointer()
            .child(
                div()
                    .w(px(30.0))
                    .h(px(16.0))
                    .px(px(2.0))
                    .rounded_full()
                    .border_1()
                    .flex()
                    .items_center()
                    .when(on, |d| d.justify_end().bg(rgb(SWITCH_ON_BG)).border_color(rgb(SWITCH_ON_BORDER)))
                    .when(!on, |d| d.justify_start().bg(rgb(TRAY_BG)).border_color(rgb(SURFACE_BORDER)))
                    .child(
                        div()
                            .w(px(10.0))
                            .h(px(10.0))
                            .rounded_full()
                            .bg(rgb(if on { ACCENT_INK } else { INK_MUTED })),
                    ),
            )
            .child(div().text_size(px(11.5)).text_color(rgb(if on { INK_PRIMARY } else { INK_MUTED })).child(label))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.toggle_bool_prop(prop);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    fn render_strict_combo_control(&self, row_index: usize, prop: Prop, cx: &mut Context<Self>) -> AnyElement {
        let value = self.draft.prop_value(prop);
        let open = self.dropdown.as_ref().is_some_and(|d| d.prop == prop);
        let swatch = (prop == Prop::FieldLineColor).then(|| field_color_swatch(&value)).flatten();
        div()
            .id(("prop-select", row_index))
            .w_full()
            .h(px(CONTROL_HEIGHT))
            .px(px(8.0))
            .rounded(px(5.0))
            .bg(rgb(PILL_BG))
            .border_1()
            .border_color(rgb(if open { ACCENT_BORDER } else { SURFACE_BORDER }))
            .hover(|d| d.bg(rgb(HOVER_BG)))
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .overflow_hidden()
                    .when_some(swatch, |d, color| {
                        d.child(div().w(px(8.0)).h(px(8.0)).rounded_full().flex_shrink_0().bg(rgb(color)))
                    })
                    .child(div().text_size(px(11.5)).text_color(rgb(INK_PRIMARY)).child(value)),
            )
            .child(
                div()
                    .relative()
                    .w(px(10.0))
                    .h(px(10.0))
                    .flex_shrink_0()
                    .child(div().absolute().left(px(1.0)).top(px(3.0)).children(runs(&ARROW, rgb(INK_MUTED)))),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.select_row(row_index, false);
                    this.toggle_dropdown(prop);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    fn render_text_input(&self, row_index: usize, prop: Prop, placeholder: Option<&'static str>, cx: &mut Context<Self>) -> Stateful<Div> {
        let editing = self.active_edit.as_ref().filter(|active| active.prop == prop);
        let value = self.draft.prop_value(prop);
        let is_empty = value.is_empty();
        div()
            .id(("prop-input", row_index))
            .flex_1()
            .h(px(CONTROL_HEIGHT))
            .px(px(8.0))
            .rounded(px(5.0))
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(if editing.is_some() { ACCENT_BORDER } else { TRAY_BORDER }))
            .hover(|d| d.border_color(rgb(if editing.is_some() { ACCENT_BORDER } else { SURFACE_BORDER })))
            .cursor_text()
            .flex()
            .items_center()
            .overflow_hidden()
            .child(if let Some(active) = editing {
                edit_line(&active.edit, true, 14.0).into_any_element()
            } else if is_empty && let Some(hint) = placeholder {
                div().text_size(px(11.5)).text_color(rgb(INK_DISABLED)).child(hint).into_any_element()
            } else {
                div().text_size(px(11.5)).text_color(rgb(INK_PRIMARY)).child(value).into_any_element()
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.select_row(row_index, true);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    fn render_editable_combo_control(&self, row_index: usize, prop: Prop, cx: &mut Context<Self>) -> AnyElement {
        let open = self.dropdown.as_ref().is_some_and(|d| d.prop == prop);
        let input = self.render_text_input(row_index, prop, None, cx);
        let trigger = div()
            .id(("prop-drop", row_index))
            .relative()
            .w(px(24.0))
            .h(px(CONTROL_HEIGHT))
            .rounded(px(5.0))
            .bg(rgb(if open { ACCENT_BG } else { PILL_BG }))
            .border_1()
            .border_color(rgb(if open { ACCENT_BORDER } else { SURFACE_BORDER }))
            .hover(|d| d.bg(rgb(HOVER_BG)))
            .cursor_pointer()
            .flex_shrink_0()
            .child(div().absolute().left(px(8.0)).top(px(9.0)).children(runs(&ARROW, rgb(INK_MUTED))))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.select_row(row_index, false);
                    this.toggle_dropdown(prop);
                    cx.stop_propagation();
                    cx.notify();
                }),
            );
        div().w_full().flex().items_center().gap(px(4.0)).child(input).child(trigger).into_any_element()
    }

    fn render_file_control(&self, row_index: usize, prop: Prop, cx: &mut Context<Self>) -> AnyElement {
        let open = self.dropdown.as_ref().is_some_and(|d| d.prop == prop);
        let has_value = !self.draft.prop_value(prop).is_empty();
        let editing = self.active_edit.as_ref().is_some_and(|active| active.prop == prop);
        let has_folder_options = !self.draft.options(prop, &self.files).is_empty();
        let input = self.render_text_input(row_index, prop, Some(Self::empty_file_placeholder()), cx);

        let clear_btn = (has_value && !editing).then(|| {
            div()
                .id(("prop-clear", row_index))
                .w(px(22.0))
                .h(px(CONTROL_HEIGHT))
                .rounded(px(5.0))
                .bg(rgb(TRAY_BG))
                .border_1()
                .border_color(rgb(TRAY_BORDER))
                .text_size(px(12.0))
                .text_color(rgb(INK_MUTED))
                .hover(|d| d.bg(rgb(HOVER_BG)).border_color(rgb(SURFACE_BORDER)).text_color(rgb(INK_PRIMARY)))
                .active(|d| d.bg(rgb(PRESSED_BG)))
                .cursor_pointer()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child("×")
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.clear_file(prop, row_index);
                    cx.notify();
                }))
        });

        let folder_dropdown_btn = has_folder_options.then(|| {
            div()
                .id(("prop-drop", row_index))
                .relative()
                .w(px(22.0))
                .h(px(CONTROL_HEIGHT))
                .rounded(px(5.0))
                .bg(rgb(if open { ACCENT_BG } else { PILL_BG }))
                .border_1()
                .border_color(rgb(if open { ACCENT_BORDER } else { SURFACE_BORDER }))
                .hover(|d| d.bg(rgb(HOVER_BG)))
                .cursor_pointer()
                .flex_shrink_0()
                .child(div().absolute().left(px(7.0)).top(px(9.0)).children(runs(&ARROW, rgb(INK_MUTED))))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.select_row(row_index, false);
                        this.toggle_dropdown(prop);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
        });

        let browse_btn = div()
            .id(("prop-browse", row_index))
            .h(px(CONTROL_HEIGHT))
            .px(px(9.0))
            .rounded(px(5.0))
            .bg(rgb(PILL_BG))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(rgb(INK_PRIMARY))
            .hover(|d| d.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|d| d.bg(rgb(PRESSED_BG)))
            .cursor_pointer()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(Self::browse_label())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.browse_file(prop, row_index, window, cx);
            }));

        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(input)
            .when_some(clear_btn, Div::child)
            .when_some(folder_dropdown_btn, Div::child)
            .child(browse_btn)
            .into_any_element()
    }

    fn render_prop_row(
        &self,
        row_index: usize,
        prop: Prop,
        selected: bool,
        value_width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let indent = if prop.indent_level() > 0 { 16.0 } else { 0.0 };
        let control = match prop.editor() {
            EditorKind::Bool => self.render_bool_control(row_index, prop, cx),
            EditorKind::StrictCombo => self.render_strict_combo_control(row_index, prop, cx),
            EditorKind::EditableCombo => self.render_editable_combo_control(row_index, prop, cx),
            EditorKind::File => self.render_file_control(row_index, prop, cx),
            EditorKind::Text | EditorKind::Int | EditorKind::Float => {
                self.render_text_input(row_index, prop, None, cx).into_any_element()
            }
        };
        div()
            .id(("prop-row", row_index))
            .relative()
            .h(px(ROW_HEIGHT))
            .w_full()
            .px(px(ROW_PAD_X))
            .flex()
            .items_center()
            .gap(px(COL_GAP))
            .bg(rgb(if selected { SELECTED_ROW_BG } else { SUBBAR_BG }))
            .border_b_1()
            .border_color(rgb(TRAY_BORDER))
            .when(!selected, |d| d.hover(|h| h.bg(rgb(0x19_1a21))))
            .when(selected, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.0)).bg(rgb(ACCENT_BORDER))))
            .child(
                div()
                    .w(px(NAME_WIDTH))
                    .pl(px(indent))
                    .h_full()
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .cursor_pointer()
                    .text_size(px(12.0))
                    .text_color(rgb(if selected { INK_PRIMARY } else { INK_MUTED }))
                    .child(prop.label())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.select_row(row_index, false);
                            if event.click_count >= 2 {
                                this.draft.cycle_prop(prop);
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    ),
            )
            .child(div().w(px(value_width)).h_full().flex().items_center().child(control))
            .into_any_element()
    }

    fn render_dropdown(&self, rows: &[Row], value_width: f32, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let dropdown = self.dropdown.as_ref()?;
        let row_index = rows.iter().position(|&r| r == Row::Prop(dropdown.prop))?;
        let offset = row_index.checked_sub(self.scroll)?;
        let shown = dropdown.options.len().min(DROPDOWN_MAX_ROWS);
        let height = shown as f32 * DROPDOWN_ROW_HEIGHT + 8.0;
        let row_bottom = (offset + 1) as f32 * ROW_HEIGHT - 2.0;
        let top = if row_bottom + height <= GRID_HEIGHT {
            row_bottom
        } else {
            (offset as f32 * ROW_HEIGHT - height + 2.0).max(0.0)
        };
        let is_field_color = dropdown.prop == Prop::FieldLineColor;
        let mut popup = div()
            .id("prop-dropdown")
            .absolute()
            .left(px(ROW_PAD_X + NAME_WIDTH + COL_GAP))
            .top(px(top))
            .w(px(value_width))
            .h(px(height))
            .py(px(3.0))
            .rounded(px(6.0))
            .bg(rgb(LIST_COLORS.1))
            .border_1()
            .border_color(rgb(LIST_COLORS.0))
            .shadow(popup_shadow())
            .flex()
            .flex_col()
            .overflow_hidden();
        for (i, option) in dropdown.options.iter().enumerate().skip(dropdown.scroll).take(DROPDOWN_MAX_ROWS) {
            let hot = i == dropdown.hot;
            let swatch = is_field_color.then(|| field_color_swatch(option)).flatten();
            popup = popup.child(
                div()
                    .id(("prop-opt", i))
                    .h(px(DROPDOWN_ROW_HEIGHT))
                    .px(px(10.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .text_size(px(11.5))
                    .bg(rgb(if hot { LIST_HOT.0 } else { LIST_COLORS.1 }))
                    .text_color(rgb(if hot { LIST_HOT.1 } else { LIST_COLORS.2 }))
                    .hover(|d| d.bg(rgb(LIST_HOT.0)).text_color(rgb(LIST_HOT.1)))
                    .when_some(swatch, |d, color| {
                        d.child(div().w(px(8.0)).h(px(8.0)).rounded_full().flex_shrink_0().bg(rgb(color)))
                    })
                    .child(option.clone())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.pick_dropdown(i);
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    ),
            );
        }
        Some(popup)
    }

    fn render_grid_scrollbar(&self, total: usize, visible: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let max_scroll = total.saturating_sub(visible);
        let track_h = GRID_HEIGHT - 2.0;
        let thumb_h = if total <= visible { track_h } else { (track_h * (visible as f32 / total as f32)).max(24.0) };
        let thumb_top = if max_scroll == 0 { 0.0 } else { (track_h - thumb_h) * (self.scroll as f32 / max_scroll as f32) };
        div()
            .id("prop-scroll")
            .relative()
            .w(px(SCROLLBAR_WIDTH))
            .h_full()
            .rounded_r(px(6.0))
            .bg(rgb(TRAY_BG))
            .border_l_1()
            .border_color(rgb(TRAY_BORDER))
            .cursor_pointer()
            .child(
                div()
                    .absolute()
                    .left(px(3.0))
                    .right(px(3.0))
                    .top(px(thumb_top + 3.0))
                    .h(px((thumb_h - 6.0).max(16.0)))
                    .rounded_full()
                    .bg(rgb(ACCENT_BG))
                    .border_1()
                    .border_color(rgb(SURFACE_BORDER)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if max_scroll == 0 {
                        return;
                    }
                    let y = f32::from(event.position.y) - CAPTION.0 - OUTER_PAD - TAB_HEIGHT - TAB_GAP - PAGE_INSET - 2.0;
                    let ratio = (y / track_h).clamp(0.0, 1.0);
                    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to 0..=max_scroll")]
                    let next = (ratio * max_scroll as f32).round() as usize;
                    this.scroll = next.min(max_scroll);
                    cx.notify();
                }),
            )
    }

    fn render_comments(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let width = CLIENT_WIDTH - OUTER_PAD * 2.0 - PAGE_INSET * 2.0 - 2.0;
        let height = GRID_HEIGHT;
        let visible = Self::visible_comment_lines();
        let (caret_line, caret_col) = self.comment.line_col(self.comment.caret);
        let lines: Vec<&str> = self.comment.text.split('\n').collect();
        let is_empty = self.comment.text.is_empty();
        let mut body = div().flex().flex_col().size_full().p(px(10.0)).overflow_hidden();
        if is_empty {
            body = body.child(
                div()
                    .h(px(COMMENT_LINE_HEIGHT))
                    .flex()
                    .items_center()
                    .child(div().w(px(1.0)).h(px(14.0)).bg(rgb(INK_PRIMARY)))
                    .child(div().ml(px(2.0)).text_color(rgb(INK_DISABLED)).child(Self::empty_comment_placeholder())),
            );
        } else {
            for (idx, line) in lines.iter().enumerate().skip(self.comment.scroll_line).take(visible) {
                if idx == caret_line {
                    let mut before = String::new();
                    let mut after = String::new();
                    for (c_idx, ch) in line.chars().enumerate() {
                        if c_idx < caret_col {
                            before.push(ch);
                        } else {
                            after.push(ch);
                        }
                    }
                    body = body.child(
                        div()
                            .h(px(COMMENT_LINE_HEIGHT))
                            .flex()
                            .items_center()
                            .child(before)
                            .child(div().w(px(1.0)).h(px(14.0)).bg(rgb(INK_PRIMARY)))
                            .child(after),
                    );
                } else {
                    body = body.child(div().h(px(COMMENT_LINE_HEIGHT)).flex().items_center().child((*line).to_owned()));
                }
            }
        }
        div()
            .id("prop-comments")
            .w(px(width))
            .h(px(height))
            .rounded(px(7.0))
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .cursor_text()
            .child(body)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    let end = this.comment.len();
                    this.comment.move_to(end, false);
                    cx.notify();
                }),
            )
    }

    fn render_buttons(&self, cx: &mut Context<Self>) -> Div {
        let bh = 30.0;
        let button = |id: &'static str, label: &'static str, action: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            div()
                .id(id)
                .min_w(px(82.0))
                .h(px(bh))
                .px(px(14.0))
                .rounded(px(6.0))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::MEDIUM)
                .bg(rgb(PILL_BG))
                .border_color(rgb(SURFACE_BORDER))
                .text_color(rgb(INK_PRIMARY))
                .hover(|h| h.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
                .active(|d| d.bg(rgb(PRESSED_BG)))
                .child(label)
                .on_click(cx.listener(move |this, _, window, cx| action(this, window, cx)))
        };
        let scan_button = div()
            .id("prop-scan-meta")
            .h(px(bh))
            .px(px(12.0))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(PILL_BG))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .text_size(px(12.5))
            .text_color(rgb(INK_PRIMARY))
            .font_weight(gpui::FontWeight::MEDIUM)
            .hover(|d| d.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|d| d.bg(rgb(PRESSED_BG)))
            .cursor_pointer()
            .child(Self::scan_metadata_label())
            .on_click(cx.listener(|this, _, window, cx| this.scan_metadata(window, cx)));
        let left = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .overflow_hidden()
            .child(scan_button)
            .when_some(self.scan_status.as_ref(), |d, status| {
                d.child(div().text_size(px(11.0)).text_color(rgb(INK_MUTED)).child(status.clone()))
            });
        let right = div()
            .flex()
            .items_center()
            .gap(px(BUTTON_GAP))
            .child(button("prop-help", Self::help_label(), |_, _, cx| cx.open_url(HELP_URL)))
            .child(button("prop-cancel", i18n::dialog(329, "Cancel"), |this, window, cx| this.finish(false, window, cx)))
            .child(button("prop-ok", i18n::string(OK_LABEL), |this, window, cx| this.finish(true, window, cx)));
        div()
            .h(px(BUTTON_ROW_HEIGHT))
            .w_full()
            .px(px(16.0))
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .items_center()
            .justify_between()
            .child(left)
            .child(right)
    }
}

impl Focusable for PropertyDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PropertyDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page_content = match self.tab {
            Tab::BasicInfo => self.render_basic_info(cx).into_any_element(),
            Tab::Comments => self.render_comments(cx).into_any_element(),
        };
        let page = div()
            .w_full()
            .flex_1()
            .rounded(px(8.0))
            .bg(rgb(SUBBAR_BG))
            .border_1()
            .border_color(rgb(CHROME_BORDER))
            .p(px(PAGE_INSET))
            .child(page_content);
        let body = div()
            .w_full()
            .flex_1()
            .px(px(OUTER_PAD))
            .py(px(OUTER_PAD))
            .flex()
            .flex_col()
            .child(self.render_tabs(cx))
            .child(page);
        let client = div()
            .w(px(CLIENT_WIDTH))
            .h(px(CLIENT_HEIGHT))
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .flex()
            .flex_col()
            .child(body)
            .child(self.render_buttons(cx));
        div()
            .id("property-dialog")
            .relative()
            .size_full()
            .rounded(px(DIALOG_RADIUS))
            .flex()
            .flex_col()
            .bg(rgb(SURFACE))
            .text_color(rgb(INK_PRIMARY))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| this.on_wheel(event, cx)))
            .child(render_caption(i18n::string(TITLE), |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .child(dialog_frame())
    }
}

impl Shell {
    /// File > Chart Property (`P`, `FUN_1400de6f0` / `FUN_1400d0090`): opens the two-tab property
    /// sheet centered on `window`.
    pub(super) fn open_chart_property(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let meta = self.chart.meta.clone();
        let chart_path = self.path.clone();
        let shell = cx.entity().downgrade();
        let opened = cx.open_window(PropertyDialog::window_options(window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| PropertyDialog::new(shell, meta, chart_path, cx));
            window.focus(&dialog.focus_handle(cx));
            dialog
        });
        let Ok(handle) = opened else { return };
        if let Ok(dialog) = handle.entity(cx) {
            cx.observe_release(&dialog, |this, _, cx| {
                this.dialog = None;
                cx.notify();
            })
            .detach();
        }
        self.dialog = Some(super::DialogWindow(handle.into()));
    }

    /// Commits edited chart properties from [`PropertyDialog`] (`FUN_1400d0090`).
    ///
    /// Returns `true` when disabling extended field was blocked because notes lie outside the
    /// normal 16-lane field (the flag is kept on, and the caller warns with string 591).
    pub(super) fn apply_chart_property(&mut self, mut meta: ChartMeta, scanned_bpm: Option<f64>, cx: &mut Context<Self>) -> bool {
        let mut blocked = false;
        if !meta.extended_field && has_notes_outside_field(&self.chart) {
            meta.extended_field = true;
            blocked = true;
        }
        let chart = Rc::make_mut(&mut self.chart);
        chart.meta = meta;
        if let Some(bpm) = scanned_bpm {
            update_default_bpm_event(chart, bpm);
        }
        // `FUN_1400d0090` marks the document modified without adding an undo step.
        self.history.mark_modified();
        self.load_waveform(cx);
        blocked
    }
}

#[cfg(test)]
mod tests {
    use margrete_model::{Chart, ChartMeta, Difficulty, LongAttr, Note, NoteKind, Tick};

    use super::{
        Draft, EX_PREFIX, EditorKind, Group, MultiEdit, Prop, Row, field_color_name, format_float, has_notes_outside_field,
        leading_int,
    };

    #[test]
    fn difficulty_and_exver_control_conditional_rows() {
        let mut draft = Draft::new(ChartMeta { ex_version: 1, difficulty: Difficulty::Master, ..ChartMeta::default() });
        let rows = draft.rows();
        assert!(rows.contains(&Row::Prop(Prop::ChartConstant)));
        assert!(!rows.contains(&Row::Prop(Prop::WeAttribute)));
        assert!(!rows.contains(&Row::Prop(Prop::ExLong)));

        draft.set_prop(Prop::Difficulty, "WORLD'S END");
        let rows = draft.rows();
        assert!(!rows.contains(&Row::Prop(Prop::ChartConstant)));
        assert!(rows.contains(&Row::Prop(Prop::WeAttribute)));

        draft.set_prop(Prop::ExVersion, "0");
        assert!(draft.rows().contains(&Row::Prop(Prop::ExLong)));
    }

    #[test]
    fn ex_long_toggles_designer_prefix() {
        let mut draft = Draft::new(ChartMeta { designer: "Alice".into(), ..ChartMeta::default() });
        draft.set_prop(Prop::ExLong, "Enabled");
        assert_eq!(draft.meta.designer, format!("{EX_PREFIX}Alice"));
        draft.set_prop(Prop::ExLong, "Enabled");
        assert_eq!(draft.meta.designer, format!("{EX_PREFIX}Alice"));
        draft.set_prop(Prop::ExLong, "Disabled");
        assert_eq!(draft.meta.designer, "Alice");
    }

    #[test]
    fn extended_field_restricts_difficulty_and_clamps_play_level() {
        let mut draft =
            Draft::new(ChartMeta { difficulty: Difficulty::Master, play_level: "14+".into(), ..ChartMeta::default() });
        draft.set_prop(Prop::ExtendedField, "Enabled");
        assert_eq!(draft.meta.difficulty, Difficulty::Ultima);
        let done = draft.finish("hello".into());
        assert_eq!(done.play_level, "16");
        assert_eq!(done.comment, "hello");

        let mut high = Draft::new(ChartMeta {
            difficulty: Difficulty::Ultima,
            extended_field: true,
            play_level: "17+".into(),
            ..ChartMeta::default()
        });
        high.set_prop(Prop::FieldLineColor, "Purple");
        let done = high.finish(String::new());
        assert_eq!(done.play_level, "17+");
        assert_eq!(done.field_color_index, 8);
        assert_eq!(field_color_name(8), "Purple");
        assert_eq!(field_color_name(-1), "Auto");
    }

    #[test]
    fn collapsing_groups_and_preview_range_changes_visible_rows() {
        let mut draft = Draft::new(ChartMeta::default());
        assert!(!draft.rows().contains(&Row::Prop(Prop::BgmPreviewStart)));
        draft.preview_expanded = true;
        assert!(draft.rows().contains(&Row::Prop(Prop::BgmPreviewStart)));
        assert!(draft.rows().contains(&Row::Prop(Prop::BgmPreviewEnd)));

        draft.collapsed[Group::Song.index()] = true;
        assert!(!draft.rows().contains(&Row::Prop(Prop::Title)));
    }

    #[test]
    fn out_of_field_check_inspects_roots_and_children() {
        let mut chart = Chart::new_default();
        chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(0), 0, 16));
        assert!(!has_notes_outside_field(&chart));

        let mut slide = Note::new(NoteKind::Slide, LongAttr::Begin, Tick(0), 4, 4);
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::End, Tick(480), -2, 4));
        chart.notes.push(slide);
        assert!(has_notes_outside_field(&chart));
    }

    #[test]
    fn leading_int_matches_wcstol() {
        assert_eq!(leading_int("16"), 16);
        assert_eq!(leading_int("15+"), 15);
        assert_eq!(leading_int("  17+"), 17);
        assert_eq!(leading_int("???"), 0);
        assert_eq!(leading_int(""), 0);
    }

    #[test]
    fn multi_edit_handles_lines_and_navigation() {
        let mut ed = MultiEdit::new("a\r\nb");
        assert_eq!(ed.text, "a\nb");
        ed.key("enter", false, 10);
        ed.insert("c");
        assert_eq!(ed.text, "a\nb\nc");
        ed.key("up", false, 10);
        ed.key("home", false, 10);
        ed.insert("X");
        assert_eq!(ed.text, "a\nXb\nc");
    }

    #[test]
    fn scan_metadata_helper_updates_present_tags_and_preserves_missing_ones() {
        let mut draft = Draft::new(ChartMeta {
            title: "Existing Title".into(),
            designer: "Mapper".into(),
            genre: "ORIGINAL".into(),
            ..ChartMeta::default()
        });
        let tags = margrete_audio::MusicTags {
            title: Some("Scanned Title".into()),
            artist: Some("Scanned Artist".into()),
            bpm: Some(192.0),
            comment: Some("Picard".into()),
            ..margrete_audio::MusicTags::default()
        };
        let updated = super::apply_tags_to_meta(&mut draft.meta, None, &tags, false);
        assert_eq!(updated, 4);
        assert_eq!(draft.meta.title, "Scanned Title");
        assert_eq!(draft.meta.artist, "Scanned Artist");
        assert_eq!(draft.meta.main_bpm, 192.0);
        assert_eq!(draft.meta.comment, "Picard");
        assert_eq!(draft.meta.genre, "ORIGINAL");
        assert_eq!(draft.meta.designer, "Mapper");
    }

    #[test]
    fn file_properties_use_file_picker_editor_and_format_floats_cleanly() {
        for prop in [Prop::BgmFile, Prop::Jacket, Prop::Background, Prop::FieldBackground] {
            assert_eq!(prop.editor(), EditorKind::File);
            assert_ne!(prop.file_prompt(), "");
        }
        assert_eq!(Prop::Genre.editor(), EditorKind::EditableCombo);
        assert_eq!(Prop::Difficulty.editor(), EditorKind::StrictCombo);

        assert_eq!(format_float(0.0), "0");
        assert_eq!(format_float(-0.0), "0");
        assert_eq!(format_float(120.0), "120");
        assert_eq!(format_float(14.5), "14.5");
        assert_eq!(format_float(-0.025), "-0.025");
        assert_eq!(format_float(100.0), "100");
    }
}
