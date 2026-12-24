//! File > Chart Property (command 32776): the chart property dialog (`CDialogChartProperty`,
//! dialogs 106 "Basic Info" and 320 "Comments"), shown as a centred panel dialog with a tab bar, a
//! scrolling body and a footer that stays in view.
//!
//! - **Basic Info** (`CDialogChartProperty_General`, dialog 106, `FUN_140024370`): a form of six
//!   collapsible sections (Song, Chart, BGM, Display, Copyright and License, Internals). Live
//!   property changes mirror `FUN_14002a790` and `FUN_140023ea0`:
//!   - Difficulty `WORLD'S END` shows `WE attribute` and hides `Chart constant`; all other
//!     difficulties show `Chart constant` and hide `WE attribute`.
//!   - `EXVER < 1` shows `Join ExTAP to SLIDE or HOLD BEGIN`; toggling it prepends or strips
//!     `【Ex】` on `Designer`.
//!   - Enabling `Enable extended filed (use 48 lanes)` restricts `Difficulty` to `ULTIMA` and
//!     `WORLD'S END`, switching any other difficulty to `ULTIMA`.
//!   - Folder combos (`BGM filename`, `Jacket image`, `Background image / video`, `Field background
//!     image`) list matching files next to the chart, adding `.flac` for BGM (see Deviations).
//! - **Comments** (`CDialogChartProperty_Comment`, dialog 320, `FUN_14002aef0`/`FUN_14002af40`): a
//!   multi-line editor for `ChartMetadata::comment`.
//! - **OK** (`FUN_140028da0`, `FUN_1400d0090`): writes all properties, clamps `play_level` to `"16"`
//!   when `extended_field` is on with `ULTIMA` and its leading integer is below 16, and marks the
//!   chart modified without an undo step, reloading the waveform if the BGM changed. Margrete
//!   checks for notes outside the 16-lane field when `extended_field` is off (`FUN_1400675e0`)
//!   and keeps it on with warning string 591; here string 591 shows under the switch as soon as
//!   it is turned off, and OK stays in the dialog until it is turned back on.
//! - **Help** (`FUN_14002a730`): opens the manual page for chart properties.

// Rust guideline compliant 2026-11-28

use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::button::Button;
use crate::icons::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::select::{Select, SelectItem, SelectState, Selected};
use crate::toggle::Toggle;
use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, Focusable, KeyDownEvent, PathPromptOptions,
    SharedString, Subscription, WeakEntity, Window, div, prelude::*, px, svg,
};
use chunithm_charting::model::{Chart, ChartMetadata, Difficulty, FIELD_LANES, Note};

use super::playback::resolve_music_path;
use super::{Shell, apply_tags_to_metadata, stored_bgm_path, update_default_bpm_event};
use crate::design::{self, Section, TypeScale as _, radius, size, ui};
use crate::i18n::{self, dialog_id};
use crate::palette;

/// Dialog title (string 126, "Edit chart property").
const TITLE: u16 = 126;
/// OK button label (string 542).
const OK_LABEL: u16 = 542;
/// Boolean labels (strings 426 and 427).
const ENABLED: u16 = 426;
const DISABLED: u16 = 427;
/// Warning when disabling extended field while out-of-field notes exist (string 591).
const EXTENDED_FIELD_BLOCKED: u16 = 591;
/// String ids of the names of the groups.
mod group_string {
    pub const SONG: u16 = 428;
    pub const CHART: u16 = 429;
    pub const BGM: u16 = 430;
    pub const DISPLAY: u16 = 432;
    pub const COPYRIGHT: u16 = 433;
}
/// String ids of the names of the properties.
mod property_string {
    pub const SONG_ID: u16 = 434;
    pub const TITLE: u16 = 435;
    pub const SORT_KEY: u16 = 562;
    pub const ARTIST: u16 = 436;
    pub const GENRE: u16 = 550;
    pub const DESIGNER: u16 = 437;
    pub const DIFFICULTY: u16 = 438;
    pub const WORLDS_END_ATTRIBUTE: u16 = 439;
    pub const PLAY_LEVEL: u16 = 440;
    pub const CHART_CONSTANT: u16 = 441;
    pub const BASE_TIMELINE: u16 = 442;
    pub const TUTORIAL: u16 = 443;
    pub const CLICK_SOUND_EFFECT: u16 = 444;
    pub const START_OFFSET: u16 = 445;
    pub const EX_LONG: u16 = 511;
    pub const EXTENDED_FIELD: u16 = 587;
    pub const BASIC_BPM: u16 = 510;
    pub const BGM_FILE: u16 = 446;
    pub const BGM_OFFSET: u16 = 447;
    pub const BGM_PREVIEW_START: u16 = 448;
    pub const BGM_PREVIEW_END: u16 = 449;
    pub const BGM_WAIT_END: u16 = 513;
    pub const JACKET: u16 = 450;
    pub const BACKGROUND: u16 = 451;
    pub const BACKGROUND_SCENE: u16 = 518;
    pub const BACKGROUND_SYNC: u16 = 516;
    pub const FIELD_BACKGROUND: u16 = 452;
    pub const FIELD_SCENE: u16 = 520;
    pub const FIELD_LINE_COLOR: u16 = 453;
    pub const DOWNLOAD_URL: u16 = 454;
    pub const COPYRIGHT: u16 = 455;
    pub const LICENSE: u16 = 456;
    pub const LICENSE_URL: u16 = 457;
    pub const BGM_PREVIEW_RANGE: u16 = 431;
}
/// Designer prefix toggled by `Join ExTAP to SLIDE or HOLD BEGIN` (`DAT_1403496c8`).
const EX_PREFIX: &str = "【Ex】";
/// Help URL opened by the Help button (`FUN_14002a730`).
const HELP_URL: &str = "https://margrete.inonote.jp/#/basic-export?id=step1-譜面情報を設定する";

/// Preset genres in `FUN_140024370`.
const GENRES: [&str; 5] = [
    "POPS & ANIME",
    "niconico",
    "東方Project",
    "VARIETY",
    "ORIGINAL",
];
/// Preset play levels in `FUN_140024370`.
const PLAY_LEVELS: [&str; 25] = [
    "1", "2", "3", "4", "5", "6", "7", "7+", "8", "8+", "9", "9+", "10", "10+", "11", "11+", "12",
    "12+", "13", "13+", "14", "14+", "15", "15+", "16",
];
/// Field dividing line color names (`PTR_u_Auto_1403f2640`), mapping index `i` to `field_color_index = i - 1`.
const FIELD_COLORS: [&str; 10] = [
    "Auto", "White", "Red", "Orange", "Yellow", "Lime", "Green", "Teal", "Blue", "Purple",
];
/// Difficulties offered on a normal 16-lane field (`FUN_140023ea0`).
const NORMAL_DIFFICULTIES: [Difficulty; 6] = [
    Difficulty::Basic,
    Difficulty::Advanced,
    Difficulty::Expert,
    Difficulty::Master,
    Difficulty::Ultima,
    Difficulty::WorldsEnd,
];
/// Difficulties offered on an extended 48-lane field (`FUN_140023ea0`).
const EXTENDED_DIFFICULTIES: [Difficulty; 2] = [Difficulty::Ultima, Difficulty::WorldsEnd];

/// Extensions scanned for file combos (`FUN_140024370`, plus `.flac` per Deviations).
const IMAGE_EXTENSIONS: [&str; 5] = ["png", "bmp", "jpg", "jpeg", "gif"];
const BACKGROUND_EXTENSIONS: [&str; 7] = ["png", "bmp", "jpg", "jpeg", "gif", "mp4", "avi"];
const BGM_EXTENSIONS: [&str; 5] = ["wav", "mp3", "ogg", "m4a", "flac"];

/// Width of the label column of a property.
const LABEL_WIDTH: f32 = 176.0;
/// Tallest the choice menu of an editable combo or file field grows before it scrolls.
const DROPDOWN_MAX_HEIGHT: f32 = 240.0;
/// Number of [`Group`]s.
const GROUP_COUNT: usize = 6;
/// Rows the list of properties has room for from the start.
const ROWS_CAPACITY: usize = 40;
/// Lowest play level of an ULTIMA chart on an extended field; OK raises a lower one to it.
const EXTENDED_ULTIMA_LEVEL: i32 = 16;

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
            Self::Song => i18n::string(group_string::SONG),
            Self::Chart => i18n::string(group_string::CHART),
            Self::Bgm => i18n::string(group_string::BGM),
            Self::Display => i18n::string(group_string::DISPLAY),
            Self::Copyright => i18n::string(group_string::COPYRIGHT),
            Self::Internals => i18n::ui("Internals", "内部設定"),
        }
    }
}

/// Every editable property in the Basic Info grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Property {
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
    ClickSoundEffect,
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
    Property(Property),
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

impl Property {
    /// Every property, in declaration order.
    const ALL: [Self; 34] = [
        Self::SongId,
        Self::Title,
        Self::SortKey,
        Self::Artist,
        Self::Genre,
        Self::Designer,
        Self::Difficulty,
        Self::WeAttribute,
        Self::PlayLevel,
        Self::ChartConstant,
        Self::BaseTimeline,
        Self::Tutorial,
        Self::ClickSoundEffect,
        Self::StartOffset,
        Self::ExLong,
        Self::ExtendedField,
        Self::BasicBpm,
        Self::BgmFile,
        Self::BgmOffset,
        Self::BgmPreviewStart,
        Self::BgmPreviewEnd,
        Self::BgmWaitEnd,
        Self::Jacket,
        Self::Background,
        Self::BackgroundScene,
        Self::BackgroundSync,
        Self::FieldBackground,
        Self::FieldScene,
        Self::FieldLineColor,
        Self::DownloadUrl,
        Self::Copyright,
        Self::License,
        Self::LicenseUrl,
        Self::ExVersion,
    ];

    /// Whether the property is edited in an edit box (everything but switches and selects).
    fn has_input(self) -> bool {
        !matches!(self.editor(), EditorKind::Bool | EditorKind::StrictCombo)
    }

    fn label(self) -> &'static str {
        match self {
            Self::SongId => i18n::string(property_string::SONG_ID),
            Self::Title => i18n::string(property_string::TITLE),
            Self::SortKey => i18n::string(property_string::SORT_KEY),
            Self::Artist => i18n::string(property_string::ARTIST),
            Self::Genre => i18n::string(property_string::GENRE),
            Self::Designer => i18n::string(property_string::DESIGNER),
            Self::Difficulty => i18n::string(property_string::DIFFICULTY),
            Self::WeAttribute => i18n::string(property_string::WORLDS_END_ATTRIBUTE),
            Self::PlayLevel => i18n::string(property_string::PLAY_LEVEL),
            Self::ChartConstant => i18n::string(property_string::CHART_CONSTANT),
            Self::BaseTimeline => i18n::string(property_string::BASE_TIMELINE),
            Self::Tutorial => i18n::string(property_string::TUTORIAL),
            Self::ClickSoundEffect => i18n::string(property_string::CLICK_SOUND_EFFECT),
            Self::StartOffset => i18n::string(property_string::START_OFFSET),
            Self::ExLong => i18n::string(property_string::EX_LONG),
            Self::ExtendedField => i18n::string(property_string::EXTENDED_FIELD),
            Self::BasicBpm => i18n::string(property_string::BASIC_BPM),
            Self::BgmFile => match i18n::language() {
                i18n::Language::English => "Audio Source",
                i18n::Language::Japanese => i18n::string(property_string::BGM_FILE),
            },
            Self::BgmOffset => i18n::string(property_string::BGM_OFFSET),
            Self::BgmPreviewStart => i18n::string(property_string::BGM_PREVIEW_START),
            Self::BgmPreviewEnd => i18n::string(property_string::BGM_PREVIEW_END),
            Self::BgmWaitEnd => i18n::string(property_string::BGM_WAIT_END),
            Self::Jacket => i18n::string(property_string::JACKET),
            Self::Background => i18n::string(property_string::BACKGROUND),
            Self::BackgroundScene => i18n::string(property_string::BACKGROUND_SCENE),
            Self::BackgroundSync => i18n::string(property_string::BACKGROUND_SYNC),
            Self::FieldBackground => i18n::string(property_string::FIELD_BACKGROUND),
            Self::FieldScene => i18n::string(property_string::FIELD_SCENE),
            Self::FieldLineColor => i18n::string(property_string::FIELD_LINE_COLOR),
            Self::DownloadUrl => i18n::string(property_string::DOWNLOAD_URL),
            Self::Copyright => i18n::string(property_string::COPYRIGHT),
            Self::License => i18n::string(property_string::LICENSE),
            Self::LicenseUrl => i18n::string(property_string::LICENSE_URL),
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
            Self::ChartConstant
            | Self::BasicBpm
            | Self::BgmOffset
            | Self::BgmPreviewStart
            | Self::BgmPreviewEnd => EditorKind::Float,
            Self::Tutorial
            | Self::ClickSoundEffect
            | Self::StartOffset
            | Self::ExLong
            | Self::ExtendedField
            | Self::BgmWaitEnd
            | Self::BackgroundSync => EditorKind::Bool,
            Self::Difficulty | Self::FieldLineColor => EditorKind::StrictCombo,
            Self::Genre | Self::PlayLevel => EditorKind::EditableCombo,
            Self::BgmFile | Self::Jacket | Self::Background | Self::FieldBackground => {
                EditorKind::File
            }
        }
    }

    fn file_prompt(self) -> &'static str {
        match self {
            Self::BgmFile => i18n::ui("Select BGM audio file", "BGMファイルを選択"),
            Self::Jacket => i18n::ui("Select jacket image", "ジャケット画像を選択"),
            Self::Background => {
                i18n::ui("Select background image or video", "背景画像・動画を選択")
            }
            Self::FieldBackground => {
                i18n::ui("Select field background image", "フィールド背景画像を選択")
            }
            _ => i18n::ui("Select file", "ファイルを選択"),
        }
    }
}

impl Row {
    fn label(self) -> &'static str {
        match self {
            Self::Group(group) => group.label(),
            Self::BgmPreviewRange => i18n::string(property_string::BGM_PREVIEW_RANGE),
            Self::Property(property) => property.label(),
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
    fn scan(directory: Option<&Path>) -> Self {
        let Some(directory) = directory else {
            return Self::default();
        };
        let Ok(entries) = fs::read_dir(directory) else {
            return Self::default();
        };
        let mut files = Self::default();
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let extension = Path::new(&name)
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase());
            let Some(extension) = extension.as_deref() else { continue };
            if BGM_EXTENSIONS.contains(&extension) {
                files.bgm.push(name.clone());
            }
            if IMAGE_EXTENSIONS.contains(&extension) {
                files.images.push(name.clone());
            }
            if BACKGROUND_EXTENSIONS.contains(&extension) {
                files.backgrounds.push(name);
            }
        }
        files.bgm.sort_unstable();
        files.images.sort_unstable();
        files.backgrounds.sort_unstable();
        files
    }
}

/// Editable working copy of [`ChartMetadata`], applying Margrete's live property rules (`FUN_14002a790`,
/// `FUN_140023ea0`) and OK commit rules (`FUN_140028da0`).
#[derive(Debug, Clone)]
struct Draft {
    metadata: ChartMetadata,
    /// Collapsed state of the six top-level groups (all expanded at start).
    collapsed: [bool; GROUP_COUNT],
}

impl Draft {
    fn new(metadata: ChartMetadata) -> Self {
        let mut draft = Self {
            metadata,
            collapsed: [false; GROUP_COUNT],
        };
        // `FUN_140023ea0(this, 1)` on init: extended field forces ULTIMA if difficulty is normal.
        if draft.metadata.extended_field && !EXTENDED_DIFFICULTIES.contains(&draft.metadata.difficulty) {
            draft.metadata.difficulty = Difficulty::Ultima;
        }
        draft
    }

    /// Visible rows in exact `FUN_140024370` order. `BGM preview range` is one row holding the
    /// preview start and end.
    fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::with_capacity(ROWS_CAPACITY);
        let push_group = |rows: &mut Vec<Row>, group: Group| {
            rows.push(Row::Group(group));
            !self.collapsed[group.index()]
        };

        if push_group(&mut rows, Group::Song) {
            rows.extend([
                Row::Property(Property::SongId),
                Row::Property(Property::Title),
                Row::Property(Property::SortKey),
                Row::Property(Property::Artist),
                Row::Property(Property::Genre),
            ]);
        }
        if push_group(&mut rows, Group::Chart) {
            rows.push(Row::Property(Property::Designer));
            rows.push(Row::Property(Property::Difficulty));
            if self.metadata.difficulty == Difficulty::WorldsEnd {
                rows.push(Row::Property(Property::WeAttribute));
            }
            rows.push(Row::Property(Property::PlayLevel));
            if self.metadata.difficulty != Difficulty::WorldsEnd {
                rows.push(Row::Property(Property::ChartConstant));
            }
            rows.extend([
                Row::Property(Property::BaseTimeline),
                Row::Property(Property::Tutorial),
                Row::Property(Property::ClickSoundEffect),
                Row::Property(Property::StartOffset),
            ]);
            if self.metadata.ex_version < 1 {
                rows.push(Row::Property(Property::ExLong));
            }
            rows.extend([Row::Property(Property::ExtendedField), Row::Property(Property::BasicBpm)]);
        }
        if push_group(&mut rows, Group::Bgm) {
            rows.extend([
                Row::Property(Property::BgmFile),
                Row::Property(Property::BgmOffset),
                Row::BgmPreviewRange,
                Row::Property(Property::BgmWaitEnd),
            ]);
        }
        if push_group(&mut rows, Group::Display) {
            rows.extend([
                Row::Property(Property::Jacket),
                Row::Property(Property::Background),
                Row::Property(Property::BackgroundScene),
                Row::Property(Property::BackgroundSync),
                Row::Property(Property::FieldBackground),
                Row::Property(Property::FieldScene),
                Row::Property(Property::FieldLineColor),
            ]);
        }
        if push_group(&mut rows, Group::Copyright) {
            rows.extend([
                Row::Property(Property::DownloadUrl),
                Row::Property(Property::Copyright),
                Row::Property(Property::License),
                Row::Property(Property::LicenseUrl),
            ]);
        }
        if push_group(&mut rows, Group::Internals) {
            rows.push(Row::Property(Property::ExVersion));
        }
        rows
    }

    fn bool_label(value: bool) -> &'static str {
        i18n::string(if value { ENABLED } else { DISABLED })
    }

    fn property_value(&self, property: Property) -> String {
        let m = &self.metadata;
        match property {
            Property::SongId => m.song_id.clone(),
            Property::Title => m.title.clone(),
            Property::SortKey => m.sort_key.clone(),
            Property::Artist => m.artist.clone(),
            Property::Genre => m.genre.clone(),
            Property::Designer => m.designer.clone(),
            Property::Difficulty => m.difficulty.label().to_owned(),
            Property::WeAttribute => m.we_attribute.clone(),
            Property::PlayLevel => m.play_level.clone(),
            Property::ChartConstant => format_float(m.chart_constant),
            Property::BaseTimeline => m.main_timeline.to_string(),
            Property::Tutorial => Self::bool_label(m.tutorial).to_owned(),
            Property::ClickSoundEffect => Self::bool_label(m.use_click).to_owned(),
            Property::StartOffset => Self::bool_label(m.start_offset).to_owned(),
            Property::ExLong => Self::bool_label(m.ex_long).to_owned(),
            Property::ExtendedField => Self::bool_label(m.extended_field).to_owned(),
            Property::BasicBpm => format_float(m.main_bpm),
            Property::BgmFile => m.bgm_file.clone(),
            Property::BgmOffset => format_float(m.bgm_offset),
            Property::BgmPreviewStart => format_float(m.bgm_preview_start),
            Property::BgmPreviewEnd => format_float(m.bgm_preview_end),
            Property::BgmWaitEnd => Self::bool_label(m.bgm_wait_end).to_owned(),
            Property::Jacket => m.jacket.clone(),
            Property::Background => m.background.clone(),
            Property::BackgroundScene => m.background_scene.clone(),
            Property::BackgroundSync => Self::bool_label(m.background_sync).to_owned(),
            Property::FieldBackground => m.field_background.clone(),
            Property::FieldScene => m.field_scene.clone(),
            Property::FieldLineColor => field_color_name(m.field_color_index).to_owned(),
            Property::DownloadUrl => m.download_url.clone(),
            Property::Copyright => m.copyright.clone(),
            Property::License => m.license.clone(),
            Property::LicenseUrl => m.license_url.clone(),
            Property::ExVersion => m.ex_version.to_string(),
        }
    }

    fn bool_value(&self, property: Property) -> bool {
        let m = &self.metadata;
        match property {
            Property::Tutorial => m.tutorial,
            Property::ClickSoundEffect => m.use_click,
            Property::StartOffset => m.start_offset,
            Property::ExLong => m.ex_long,
            Property::ExtendedField => m.extended_field,
            Property::BgmWaitEnd => m.bgm_wait_end,
            Property::BackgroundSync => m.background_sync,
            _ => false,
        }
    }

    /// Choices shown in the drop-down list of an editable combo or a file field, if any.
    fn options(property: Property, files: &FolderFiles) -> Vec<String> {
        match property {
            Property::Genre => GENRES.iter().map(|&s| s.to_owned()).collect(),
            Property::PlayLevel => PLAY_LEVELS.iter().map(|&s| s.to_owned()).collect(),
            Property::BgmFile => files.bgm.clone(),
            Property::Jacket | Property::FieldBackground => files.images.clone(),
            Property::Background => files.backgrounds.clone(),
            _ => Vec::new(),
        }
    }

    /// Writes `value` into `property` and runs Margrete's live property reactions (`FUN_14002a790`).
    #[expect(clippy::too_many_lines, reason = "one live reaction per property")]
    fn set_property(&mut self, property: Property, value: &str) {
        let m = &mut self.metadata;
        match property {
            Property::SongId => value.clone_into(&mut m.song_id),
            Property::Title => value.clone_into(&mut m.title),
            Property::SortKey => value.clone_into(&mut m.sort_key),
            Property::Artist => value.clone_into(&mut m.artist),
            Property::Genre => value.clone_into(&mut m.genre),
            Property::Designer => value.clone_into(&mut m.designer),
            Property::Difficulty => {
                if let Some(difficulty) = parse_difficulty(value) {
                    m.difficulty = difficulty;
                }
            }
            Property::WeAttribute => value.clone_into(&mut m.we_attribute),
            Property::PlayLevel => value.clone_into(&mut m.play_level),
            Property::ChartConstant => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.chart_constant = parsed;
                }
            }
            Property::BaseTimeline => {
                if let Ok(parsed) = value.trim().parse::<i32>() {
                    m.main_timeline = parsed;
                }
            }
            Property::Tutorial => m.tutorial = parse_bool(value),
            Property::ClickSoundEffect => m.use_click = parse_bool(value),
            Property::StartOffset => m.start_offset = parse_bool(value),
            Property::ExLong => {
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
            Property::ExtendedField => {
                m.extended_field = parse_bool(value);
                if m.extended_field && !EXTENDED_DIFFICULTIES.contains(&m.difficulty) {
                    m.difficulty = Difficulty::Ultima;
                }
            }
            Property::BasicBpm => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.main_bpm = parsed;
                }
            }
            Property::BgmFile => value.clone_into(&mut m.bgm_file),
            Property::BgmOffset => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.bgm_offset = parsed;
                }
            }
            Property::BgmPreviewStart => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.bgm_preview_start = parsed;
                }
            }
            Property::BgmPreviewEnd => {
                if let Ok(parsed) = value.trim().parse::<f64>()
                    && parsed.is_finite()
                {
                    m.bgm_preview_end = parsed;
                }
            }
            Property::BgmWaitEnd => m.bgm_wait_end = parse_bool(value),
            Property::Jacket => value.clone_into(&mut m.jacket),
            Property::Background => value.clone_into(&mut m.background),
            Property::BackgroundScene => value.clone_into(&mut m.background_scene),
            Property::BackgroundSync => m.background_sync = parse_bool(value),
            Property::FieldBackground => value.clone_into(&mut m.field_background),
            Property::FieldScene => value.clone_into(&mut m.field_scene),
            Property::FieldLineColor => {
                if let Some(index) = FIELD_COLORS.iter().position(|&name| name == value) {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_possible_wrap,
                        reason = "FIELD_COLORS has 10 items"
                    )]
                    let raw = index as i32 - 1;
                    m.field_color_index = raw;
                }
            }
            Property::DownloadUrl => value.clone_into(&mut m.download_url),
            Property::Copyright => value.clone_into(&mut m.copyright),
            Property::License => value.clone_into(&mut m.license),
            Property::LicenseUrl => value.clone_into(&mut m.license_url),
            Property::ExVersion => {
                if let Ok(parsed) = value.trim().parse::<i32>() {
                    m.ex_version = parsed;
                }
            }
        }
    }

    /// Finalizes `meta` the way `CDialogChartProperty_General::OnOK` (`FUN_140028da0`) does.
    fn finish(mut self, comment: String) -> ChartMetadata {
        if self.metadata.extended_field {
            if self.metadata.difficulty != Difficulty::WorldsEnd {
                self.metadata.difficulty = Difficulty::Ultima;
            }
            if self.metadata.difficulty == Difficulty::Ultima && leading_int(&self.metadata.play_level) < EXTENDED_ULTIMA_LEVEL
            {
                "16".clone_into(&mut self.metadata.play_level);
            }
        }
        self.metadata.comment = comment;
        self.metadata
    }
}

/// Formats a float cleanly without noisy trailing zeros (e.g. `120.0` -> `"120"`, `14.5` -> `"14.5"`).
fn format_float(value: f64) -> String {
    let normalized = if value == 0.0 { 0.0 } else { value };
    let formatted = format!("{normalized:.6}");
    formatted
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

/// Swatch of a [`FIELD_COLORS`] name as `0xRRGGBB` (`"Auto"` has none): the colours of the
/// field lines in the game, which are data rather than chrome colours.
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
    usize::try_from(index + 1)
        .ok()
        .and_then(|i| FIELD_COLORS.get(i).copied())
        .unwrap_or("Auto")
}

fn parse_difficulty(label: &str) -> Option<Difficulty> {
    Difficulty::ALL.iter().copied().find(|d| d.label() == label)
}

fn parse_bool(text: &str) -> bool {
    text == i18n::string(ENABLED)
        || text.eq_ignore_ascii_case("enabled")
        || text.eq_ignore_ascii_case("true")
}

/// Leading base-10 integer of `text`, as `wcstol(text, nullptr, 10)` reads it (`FUN_1402a8f4c`).
fn leading_int(text: &str) -> i32 {
    let trimmed = text.trim_start();
    let mut chars = trimmed.chars().peekable();
    let negative = match chars.peek().copied() {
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
    let value = digits.parse::<i32>().unwrap_or(i32::MAX);
    if negative { value.saturating_neg() } else { value }
}

/// Whether `chart` has any note extending outside the normal 16-lane field (`FUN_1400675e0`).
pub(super) fn has_notes_outside_field(chart: &Chart) -> bool {
    fn any_outside(notes: &[Note]) -> bool {
        notes.iter().any(|note| {
            note.x < 0 || note.x + note.width > FIELD_LANES || any_outside(&note.children)
        })
    }
    any_outside(&chart.notes)
}

/// A field line color in the `Field dividing line color` select, drawn with its swatch.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ColorOption(&'static str);

impl SelectItem for ColorOption {
    type Value = &'static str;

    fn title(&self) -> SharedString {
        self.0.into()
    }

    fn label(&self) -> AnyElement {
        color_label(self.0).into_any_element()
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}

/// The name of a field line color after its swatch (none for `"Auto"`).
fn color_label(name: &'static str) -> Div {
    crate::chrome::row()
        .gap_2()
        .when_some(field_color_swatch(name), |d, color| {
            d.child(
                div()
                    .size_2()
                    .rounded_full()
                    .flex_shrink_0()
                    .bg(palette::colorref(palette::from_rgb(color), 1.0)),
            )
        })
        .child(name)
}

/// The choices of the `Difficulty` select: the extended field offers only `ULTIMA` and
/// `WORLD'S END` (`FUN_140023ea0`).
fn difficulty_options(extended: bool) -> Vec<&'static str> {
    let list: &[Difficulty] = if extended {
        &EXTENDED_DIFFICULTIES
    } else {
        &NORMAL_DIFFICULTIES
    };
    list.iter().map(|d| d.label()).collect()
}

/// The choices of the `Field dividing line color` select.
fn color_options() -> Vec<ColorOption> {
    FIELD_COLORS.iter().map(|&name| ColorOption(name)).collect()
}

/// The select of the `Difficulty` property.
type DifficultySelect = SelectState<&'static str>;
/// The select of the `Field dividing line color` property.
type ColorSelect = SelectState<ColorOption>;

/// The Chart Property dialog.
///
/// Edit boxes write the draft as they change, so there is no separate commit step; leaving a
/// field re-shows the value the draft kept.
pub(super) struct PropertyDialog {
    shell: WeakEntity<Shell>,
    chart_path: Option<PathBuf>,
    /// Whether the chart has notes outside the 16-lane field (`FUN_1400675e0`), which keeps
    /// `extended_field` from being turned off.
    outside_field: bool,
    tab: Tab,
    draft: Draft,
    files: FolderFiles,
    /// The edit box of every property edited as text (see [`Property::has_input`]).
    inputs: Vec<(Property, Entity<InputState>)>,
    difficulty: Entity<DifficultySelect>,
    /// Whether the difficulty select holds the extended field's choices.
    difficulty_extended: bool,
    field_color: Entity<ColorSelect>,
    comment: Entity<InputState>,
    /// The field being edited and its text when it got the focus, which Escape restores.
    editing: Option<(Property, SharedString)>,
    scanned_bpm: Option<f64>,
    scan_status: Option<String>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl PropertyDialog {
    fn new(
        shell: WeakEntity<Shell>,
        metadata: ChartMetadata,
        chart_path: Option<PathBuf>,
        outside_field: bool,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let draft = Draft::new(metadata);
        let chart_directory = chart_path.as_deref().and_then(Path::parent);
        let mut subscriptions = Vec::new();

        let inputs = Property::ALL
            .into_iter()
            .filter(|property| property.has_input())
            .map(|property| {
                let text = draft.property_value(property);
                let state = context.new(|context| {
                    let mut state = InputState::new(window, context);
                    if property.editor() == EditorKind::File {
                        state = state.placeholder(i18n::ui("No file selected", "未選択"));
                    }
                    state.set_value(text, window, context);
                    state
                });
                subscriptions.push(context.subscribe_in(
                    &state,
                    window,
                    move |this, state, event: &InputEvent, window, context| {
                        this.on_input_event(property, state, event, window, context);
                    },
                ));
                (property, state)
            })
            .collect();

        let extended = draft.metadata.extended_field;
        let options = difficulty_options(extended);
        let selected = options
            .iter()
            .position(|&label| label == draft.metadata.difficulty.label());
        let difficulty = context.new(|context| SelectState::new(options, selected, context));
        subscriptions.push(context.subscribe_in(
            &difficulty,
            window,
            |this, _, event: &Selected<&'static str>, window, context| {
                let Selected(label) = event;
                this.draft.set_property(Property::Difficulty, label);
                this.after_change(window, context);
            },
        ));

        let color = field_color_name(draft.metadata.field_color_index);
        let selected = FIELD_COLORS.iter().position(|&name| name == color);
        let field_color = context.new(|context| SelectState::new(color_options(), selected, context));
        subscriptions.push(context.subscribe_in(
            &field_color,
            window,
            |this, _, event: &Selected<&'static str>, window, context| {
                let Selected(name) = event;
                this.draft.set_property(Property::FieldLineColor, name);
                this.after_change(window, context);
            },
        ));

        let comment_text = draft.metadata.comment.replace("\r\n", "\n");
        let comment = context.new(|context| {
            let mut state = InputState::new(window, context)
                .multiline()
                .placeholder(i18n::ui(
                    "Add chart comments or notes...",
                    "譜面のコメントを入力...",
                ));
            state.set_value(comment_text, window, context);
            state
        });

        Self {
            shell,
            files: FolderFiles::scan(chart_directory),
            chart_path,
            outside_field,
            tab: Tab::BasicInfo,
            draft,
            inputs,
            difficulty,
            difficulty_extended: extended,
            field_color,
            comment,
            editing: None,
            scanned_bpm: None,
            scan_status: None,
            focus: context.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// The edit box of `property`, if it is edited as text.
    fn input(&self, property: Property) -> Option<&Entity<InputState>> {
        self.inputs
            .iter()
            .find(|(p, _)| *p == property)
            .map(|(_, state)| state)
    }

    /// Whether `extended_field` is off although notes lie outside the 16-lane field, the case
    /// Margrete warns about with string 591 (`FUN_1400675e0`).
    fn extended_field_blocked(&self) -> bool {
        self.outside_field && !self.draft.metadata.extended_field
    }

    /// Mirrors a field's edits into the draft (`FUN_14002a790`), remembers its text when it gets
    /// the focus, and re-shows the kept value when it loses it.
    fn on_input_event(
        &mut self,
        property: Property,
        state: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = state.read(context).value();
                self.draft.set_property(property, &text);
            }
            InputEvent::Focus => {
                self.editing = Some((property, state.read(context).value()));
            }
            InputEvent::Blur => {
                if self.editing.as_ref().is_some_and(|(p, _)| *p == property) {
                    self.editing = None;
                }
                // A number the draft could not read shows the value it kept.
                let shown = self.draft.property_value(property);
                if *state.read(context).value() != *shown {
                    state.update(context, |state, context| state.set_value(shown, window, context));
                }
            }
            InputEvent::PressEnter => {}
        }
        context.notify();
    }

    /// Shows the draft in every control after a change that did not come from its own field (a
    /// change can rewrite others, e.g. `Designer` or `Difficulty`).
    fn after_change(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.sync_controls(window, context);
        context.notify();
    }

    /// Writes the draft into the fields that do not already hold an equivalent text, and into
    /// the two selects.
    fn sync_controls(&mut self, window: &mut Window, context: &mut Context<Self>) {
        for (property, state) in &self.inputs {
            let shown = self.draft.property_value(*property);
            let mut probe = self.draft.clone();
            probe.set_property(*property, &state.read(context).value());
            if probe.property_value(*property) != shown {
                state.update(context, |state, context| state.set_value(shown, window, context));
            }
        }

        let extended = self.draft.metadata.extended_field;
        let label = self.draft.metadata.difficulty.label();
        self.difficulty.update(context, |select, context| {
            if extended != self.difficulty_extended {
                select.set_items(difficulty_options(extended), context);
            }
            if select.selected_value() != Some(&label) {
                select.set_selected_value(&label, context);
            }
        });
        self.difficulty_extended = extended;

        let color = field_color_name(self.draft.metadata.field_color_index);
        self.field_color.update(context, |select, context| {
            if select.selected_value() != Some(&color) {
                select.set_selected_value(&color, context);
            }
        });
    }

    /// Sets `property` to one of its listed choices.
    fn pick_option(
        &mut self,
        property: Property,
        value: &str,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.draft.set_property(property, value);
        self.after_change(window, context);
    }

    /// Folds or unfolds `group`.
    fn toggle_group(&mut self, group: Group, context: &mut Context<Self>) {
        let index = group.index();
        self.draft.collapsed[index] = !self.draft.collapsed[index];
        context.notify();
    }

    /// Picks a file for `property` with the system file dialog, storing it relative to the chart
    /// when it lies next to it.
    fn browse_file(property: Property, window: &Window, context: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(property.file_prompt().into()),
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update_in(context, |this, window, context| {
                let stored = stored_bgm_path(this.chart_path.as_deref(), &path);
                this.pick_option(property, &stored, window, context);
            })
            .ok();
        })
        .detach();
    }

    /// Ends the dialog: OK commits the draft to the shell (`FUN_140028da0`), Cancel drops it. OK
    /// with `extended_field` blocked brings the switch and its error into view instead.
    fn finish(&mut self, confirm: bool, window: &mut Window, context: &mut Context<Self>) {
        if confirm {
            if self.extended_field_blocked() {
                self.tab = Tab::BasicInfo;
                self.draft.collapsed[Group::Chart.index()] = false;
                context.notify();
                return;
            }
            let comment = self.comment.read(context).value().to_string();
            let metadata = self.draft.clone().finish(comment);
            let scanned_bpm = self.scanned_bpm;
            self.shell
                .update(context, |shell, context| {
                    shell.apply_chart_property(metadata, scanned_bpm, context);
                    context.notify();
                })
                .ok();
        }
        design::close_dialog(window, context);
    }

    /// Scans MusicBrainz Picard / audio tags from the currently configured BGM file (if it
    /// resolves to an existing file), or opens a file picker to choose an audio file to scan.
    fn scan_metadata(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if let Some(path) =
            resolve_music_path(self.chart_path.as_deref(), &self.draft.metadata.bgm_file)
            && path.is_file()
        {
            self.apply_scanned_audio(&path, false, window, context);
            return;
        }
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update_in(context, |this, window, context| {
                this.apply_scanned_audio(&path, true, window, context);
            })
            .ok();
        })
        .detach();
    }

    /// Reads tags from `audio_path` and populates the draft fields and Comments editor.
    fn apply_scanned_audio(
        &mut self,
        audio_path: &Path,
        set_bgm_path: bool,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if set_bgm_path {
            self.draft.metadata.bgm_file = stored_bgm_path(self.chart_path.as_deref(), audio_path);
        }
        let tags = lumina_audio::read_tags(audio_path);
        let updated =
            apply_tags_to_metadata(&mut self.draft.metadata, Some(audio_path), &tags, set_bgm_path);
        if tags.comment.is_some() {
            let text = self.draft.metadata.comment.replace("\r\n", "\n");
            self.comment
                .update(context, |state, context| state.set_value(text, window, context));
        }
        if tags.bpm.is_some() {
            self.scanned_bpm = tags.bpm;
        }
        self.scan_status = Some(match updated {
            0 => i18n::ui("No metadata tags found", "メタデータが見つかりません").to_owned(),
            1 => i18n::ui("Loaded 1 tag", "1件のタグを読み込みました").to_owned(),
            n => i18n::ui("Loaded {n} tags", "{n}件のタグを読み込みました")
                .replace("{n}", &n.to_string()),
        });
        self.sync_controls(window, context);
        context.notify();
    }

    /// Escape (the dialog's Cancel action): restores the field being edited, or cancels.
    fn on_cancel(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if let Some((property, original)) = self.editing.take() {
            if let Some(state) = self.input(property).cloned() {
                state.update(context, |state, context| {
                    state.set_value(original.clone(), window, context);
                });
            }
            self.draft.set_property(property, &original);
            self.sync_controls(window, context);
            window.focus(&self.focus, context);
            context.notify();
        } else {
            self.finish(false, window, context);
        }
    }

    /// Enter ends the edit of a field, or confirms when no control holds the focus.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            self.on_cancel(window, context);
            context.stop_propagation();
            return;
        }
        if event.keystroke.key != "enter" {
            return;
        }
        if self.editing.is_some() {
            context.stop_propagation();
            self.editing = None;
            window.focus(&self.focus, context);
            context.notify();
        } else if self.focus.is_focused(window) {
            context.stop_propagation();
            self.finish(true, window, context);
        }
    }

    /// Left Material 3 Expressive pill navigation rail.
    fn render_nav_rail(&self, context: &mut Context<Self>) -> gpui::Stateful<Div> {
        let items = [
            (
                Tab::BasicInfo,
                IconName::SlidersHorizontal,
                i18n::dialog(dialog_id::CHART_BASIC_INFO, "Basic Info"),
            ),
            (
                Tab::Comments,
                IconName::ScrollText,
                i18n::dialog(dialog_id::CHART_COMMENTS, "Comments"),
            ),
        ];
        crate::chrome::column()
            .id("prop-tabs")
            .role(gpui::Role::TabList)
            .w(px(188.0))
            .flex_shrink_0()
            .gap_1()
            .children(items.into_iter().map(|(tab, icon, label)| {
                let selected = tab == self.tab;
                let ink = if selected {
                    ui().on_accent_container
                } else {
                    ui().text_secondary
                };
                crate::chrome::row()
                    .id(("prop-nav", tab as usize))
                    .role(gpui::Role::Tab)
                    .aria_selected(selected)
                    .aria_label(label)
                    .focusable()
                    .cursor_pointer()
                    .w_full()
                    .h(px(42.0))
                    .px_4()
                    .gap_3()
                    .rounded_full()
                    .type_body()
                    .font_weight(if selected {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .when(selected, |pill| {
                        pill.bg(ui().accent_container)
                            .text_color(ui().on_accent_container)
                    })
                    .when(!selected, |pill| {
                        pill.text_color(ui().text_secondary)
                            .hover(|s| s.bg(ui().hover).text_color(ui().text))
                            .focus(|s| s.bg(ui().hover))
                    })
                    .child(
                        svg()
                            .path(icon.path())
                            .size(px(size::ICON_LG))
                            .flex_none()
                            .text_color(ink),
                    )
                    .child(div().flex_1().truncate().child(label))
                    .on_click(context.listener(move |this, _, window, context| {
                        this.tab = tab;
                        let handle = match tab {
                            Tab::BasicInfo => this.focus.clone(),
                            Tab::Comments => this.comment.focus_handle(context),
                        };
                        window.focus(&handle, context);
                        context.notify();
                    }))
            }))
    }

    fn render_page_header(&self) -> Div {
        let (icon, title, subtitle) = match self.tab {
            Tab::BasicInfo => (
                IconName::SlidersHorizontal,
                i18n::dialog(dialog_id::CHART_BASIC_INFO, "Basic Info"),
                i18n::ui(
                    "Title, artist, difficulty, timing, and audio assets",
                    "曲名、アーティスト、難易度、タイミング、音声設定",
                ),
            ),
            Tab::Comments => (
                IconName::ScrollText,
                i18n::dialog(dialog_id::CHART_COMMENTS, "Comments"),
                i18n::ui(
                    "Notes and metadata saved alongside the chart",
                    "チャートと一緒に保存されるコメントとメモ",
                ),
            ),
        };
        crate::chrome::row()
            .gap_3()
            .pb_1()
            .child(
                div()
                    .size_11()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(ui().accent_container)
                    .child(
                        svg()
                            .path(icon.path())
                            .size(px(22.0))
                            .text_color(ui().on_accent_container),
                    ),
            )
            .child(
                crate::chrome::column()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(div().type_title().child(title))
                    .child(div().type_metadata().child(subtitle)),
            )
    }

    /// The Basic Info form: one section per group, its header folding it.
    fn render_basic_info(&self, context: &mut Context<Self>) -> Div {
        let mut sections: Vec<Section> = Vec::new();
        for row in self.draft.rows() {
            match row {
                Row::Group(group) => {
                    sections.push(Section::new(self.render_group_header(group, context)));
                }
                Row::BgmPreviewRange | Row::Property(_) => {
                    if let Some(section) = sections.pop() {
                        sections.push(section.child(self.render_row(row, context)));
                    }
                }
            }
        }
        crate::chrome::column().gap_6().children(sections)
    }

    /// A section header: a fold chevron and the group's name.
    fn render_group_header(&self, group: Group, context: &mut Context<Self>) -> impl IntoElement {
        let expanded = !self.draft.collapsed[group.index()];
        crate::chrome::row()
            .id(("prop-group", group.index()))
            .gap_2()
            .mx_neg_2()
            .px_2()
            .rounded(px(radius::CONTROL))
            .cursor_pointer()
            .hover(|s| s.bg(ui().hover))
            .active(|s| s.bg(ui().pressed))
            .child(
                gpui::svg()
                    .path(
                        if expanded {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        }
                        .path(),
                    )
                    .size(px(size::ICON_SM))
                    .text_color(ui().text_muted),
            )
            .child(div().type_section().child(group.label()))
            .on_click(context.listener(move |this, _, _, context| this.toggle_group(group, context)))
    }

    /// A labelled row of the form: the name on the left, the control filling the rest.
    ///
    /// The label is centred on the row's first line, a field's height ([`size::FIELD`]), and
    /// wraps inside its column instead of running under the control; a shorter control, such as a
    /// switch, is centred on that line too.
    fn field_row(label: &'static str, control: impl IntoElement) -> Div {
        let line = px(size::FIELD);
        crate::chrome::row()
            .w_full()
            .gap_4()
            .items_start()
            .child(
                div()
                    .w(px(LABEL_WIDTH))
                    .flex_shrink_0()
                    .min_h(line)
                    .flex()
                    .items_center()
                    .type_body()
                    .text_color(ui().text_secondary)
                    .child(div().flex_1().min_w_0().child(label)),
            )
            .child(
                crate::chrome::column()
                    .flex_1()
                    .min_w_0()
                    .min_h(line)
                    .justify_center()
                    .gap_1()
                    .child(control),
            )
    }

    fn render_row(&self, row: Row, context: &mut Context<Self>) -> AnyElement {
        match row {
            Row::Group(_) => div().into_any_element(),
            Row::BgmPreviewRange => self.render_range_row().into_any_element(),
            Row::Property(property) => {
                let mut field = crate::chrome::column()
                    .w_full()
                    .gap_1()
                    .child(self.render_control(property, context));
                if property.editor() == EditorKind::File {
                    let resolved = resolve_music_path(
                        self.chart_path.as_deref(),
                        &self.draft.property_value(property),
                    );
                    field = field.children(resolved.map(|path| {
                        div()
                            .type_metadata()
                            .text_color(ui().text_muted)
                            .child(path.display().to_string())
                    }));
                }
                if property == Property::ExtendedField && self.extended_field_blocked() {
                    let message = i18n::string(EXTENDED_FIELD_BLOCKED).replace('\n', " ");
                    field = field.child(design::field_error(message));
                }
                Self::field_row(property.label(), field).into_any_element()
            }
        }
    }

    /// `BGM preview range`: the start and end side by side.
    fn render_range_row(&self) -> Div {
        let part = |property: Property| {
            crate::chrome::row()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(div().type_metadata().child(property.label()))
                .children(self.input(property).map(|state| Input::new(state).flex_1()))
        };
        Self::field_row(
            Row::BgmPreviewRange.label(),
            crate::chrome::row()
                .w_full()
                .gap_4()
                .child(part(Property::BgmPreviewStart))
                .child(part(Property::BgmPreviewEnd)),
        )
    }

    /// The list of choices of an editable combo or a file field, as a menu on a button.
    fn render_options_button(
        &self,
        property: Property,
        context: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let options = Draft::options(property, &self.files);
        if options.is_empty() {
            return None;
        }
        let current = self.draft.property_value(property);
        let this = context.entity().downgrade();
        let labels = options.iter().cloned().map(Into::into).collect();
        let button = Select::dropdown(
            ("prop-drop", property as usize),
            labels,
            &current,
            move |index, window, context| {
                let _ = this.update(context, |this, context| {
                    this.pick_option(property, &options[index], window, context);
                });
            },
        )
        .menu_max_h(px(DROPDOWN_MAX_HEIGHT));
        Some(button)
    }

    fn render_control(&self, property: Property, context: &mut Context<Self>) -> AnyElement {
        match property.editor() {
            EditorKind::Bool => Toggle::switch(("prop-bool", property as usize))
                .checked(self.draft.bool_value(property))
                .on_click(context.listener(move |this, checked: &bool, window, context| {
                    this.draft.set_property(property, Draft::bool_label(*checked));
                    this.after_change(window, context);
                }))
                .into_any_element(),
            EditorKind::StrictCombo if property == Property::Difficulty => {
                Select::new(&self.difficulty, context).into_any_element()
            }
            EditorKind::StrictCombo => Select::new(&self.field_color, context).into_any_element(),
            EditorKind::Text
            | EditorKind::Int
            | EditorKind::Float
            | EditorKind::EditableCombo
            | EditorKind::File => {
                let Some(state) = self.input(property) else {
                    return div().into_any_element();
                };
                let is_file = property.editor() == EditorKind::File;
                let input = Input::new(state)
                    .flex_1()
                    .cleanable(is_file)
                    .when_some(self.render_options_button(property, context), Input::suffix);
                crate::chrome::row()
                    .w_full()
                    .gap_2()
                    .child(input)
                    .when(is_file, |d| {
                        d.child(
                            Button::new(("prop-browse", property as usize))
                                .action()
                                .icon(IconName::FolderOpen)
                                .label(i18n::ui("Browse...", "参照..."))
                                .on_click(context.listener(move |_, _, window, context| {
                                    Self::browse_file(property, window, context);
                                })),
                        )
                    })
                    .into_any_element()
            }
        }
    }

    fn render_footer(&self, context: &mut Context<Self>) -> gpui::Div {
        crate::chrome::footer()
            .flex_shrink_0()
            .pt_4()
            .child(
                crate::chrome::row()
                    .mr_auto()
                    .min_w_0()
                    .gap_2()
                    .child(
                        Button::new("prop-scan-meta")
                            .action()
                            .label(i18n::ui("Fetch Metadata", "メタデータ読込"))
                            .on_click(
                                context.listener(|this, _, window, context| this.scan_metadata(window, context)),
                            ),
                    )
                    .when_some(self.scan_status.clone(), |d, status| {
                        d.child(div().type_metadata().child(status))
                    }),
            )
            .child(
                Button::new("prop-help")
                    .ghost()
                    .action()
                    .label(i18n::ui("Help", "ヘルプ"))
                    .on_click(|_, _, context| context.open_url(HELP_URL)),
            )
            .child(
                Button::new("prop-cancel")
                    .action()
                    .label(i18n::dialog(dialog_id::SCALE_TIME, "Cancel"))
                    .on_click(context.listener(|this, _, window, context| this.finish(false, window, context))),
            )
            .child(
                Button::new("prop-ok")
                    .primary()
                    .action()
                    .label(i18n::string(OK_LABEL))
                    .on_click(context.listener(|this, _, window, context| this.finish(true, window, context))),
            )
    }
}

impl Focusable for PropertyDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PropertyDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let sheet_content: AnyElement = match self.tab {
            Tab::BasicInfo => crate::scroll_frame::ScrollFrame::new(
                "prop-body-scroll",
                crate::chrome::column()
                    .id("prop-body")
                    .flex_1()
                    .min_h_0()
                    .p_5()
                    .pr(px(size::DIALOG_PADDING))
                    .gap_5()
                    .child(self.render_page_header())
                    .child(self.render_basic_info(context)),
            )
            .into_any_element(),
            Tab::Comments => crate::chrome::column()
                .flex_1()
                .min_h_0()
                .p_5()
                .gap_4()
                .child(self.render_page_header())
                .child(div().flex_1().min_h_0().child(Input::new(&self.comment).h_full()))
                .into_any_element(),
        };
        let sheet = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(ui().base)
            .rounded(px(radius::OVERLAY))
            .overflow_hidden()
            .child(sheet_content);
        crate::chrome::column()
            .id("property-dialog")
            .flex_1()
            .h_full()
            .min_h_0()
            .type_body()
            .track_focus(&self.focus)
            .on_key_down(context.listener(Self::on_key_down))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .gap_4()
                    .child(self.render_nav_rail(context))
                    .child(sheet),
            )
            .child(self.render_footer(context))
    }
}

impl Shell {
    /// File > Chart Property (`FUN_1400de6f0` / `FUN_1400d0090`): opens the chart property
    /// dialog over `window`.
    pub(super) fn open_chart_property(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let metadata = self.chart.metadata.clone();
        let chart_path = self.path.clone();
        let outside_field = has_notes_outside_field(&self.chart);
        let shell = context.entity().downgrade();
        let specification = design::DialogSpecification::panel(i18n::string(TITLE), size::DIALOG_SETTINGS);
        self.open_dialog(specification, window, context, |window, context| {
            context.new(|context| PropertyDialog::new(shell, metadata, chart_path, outside_field, window, context))
        });
    }

    /// Commits edited chart properties from [`PropertyDialog`] (`FUN_1400d0090`).
    ///
    /// `extended_field` stays on while notes lie outside the normal 16-lane field; the dialog
    /// already refuses OK in that case, so this only guards against a chart changed meanwhile.
    pub(super) fn apply_chart_property(
        &mut self,
        mut metadata: ChartMetadata,
        scanned_bpm: Option<f64>,
        context: &mut Context<Self>,
    ) {
        if !metadata.extended_field && has_notes_outside_field(&self.chart) {
            metadata.extended_field = true;
        }
        let chart = Rc::make_mut(&mut self.chart);
        chart.metadata = metadata;
        if let Some(bpm) = scanned_bpm {
            update_default_bpm_event(chart, bpm);
        }
        // `FUN_1400d0090` marks the document modified without adding an undo step.
        self.history.mark_modified();
        self.load_waveform(context);
    }
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::{Chart, ChartMetadata, Difficulty, LongAttribute, Note, NoteKind, Tick};

    use super::{
        Draft, EX_PREFIX, EditorKind, Group, Property, Row, field_color_name, format_float,
        has_notes_outside_field, leading_int,
    };

    #[test]
    fn difficulty_and_exver_control_conditional_rows() {
        let mut draft = Draft::new(ChartMetadata {
            ex_version: 1,
            difficulty: Difficulty::Master,
            ..ChartMetadata::default()
        });
        let rows = draft.rows();
        assert!(rows.contains(&Row::Property(Property::ChartConstant)));
        assert!(!rows.contains(&Row::Property(Property::WeAttribute)));
        assert!(!rows.contains(&Row::Property(Property::ExLong)));

        draft.set_property(Property::Difficulty, "WORLD'S END");
        let rows = draft.rows();
        assert!(!rows.contains(&Row::Property(Property::ChartConstant)));
        assert!(rows.contains(&Row::Property(Property::WeAttribute)));

        draft.set_property(Property::ExVersion, "0");
        assert!(draft.rows().contains(&Row::Property(Property::ExLong)));
    }

    #[test]
    fn ex_long_toggles_designer_prefix() {
        let mut draft = Draft::new(ChartMetadata {
            designer: "Alice".into(),
            ..ChartMetadata::default()
        });
        draft.set_property(Property::ExLong, "Enabled");
        assert_eq!(draft.metadata.designer, format!("{EX_PREFIX}Alice"));
        draft.set_property(Property::ExLong, "Enabled");
        assert_eq!(draft.metadata.designer, format!("{EX_PREFIX}Alice"));
        draft.set_property(Property::ExLong, "Disabled");
        assert_eq!(draft.metadata.designer, "Alice");
    }

    #[test]
    fn extended_field_restricts_difficulty_and_clamps_play_level() {
        let mut draft = Draft::new(ChartMetadata {
            difficulty: Difficulty::Master,
            play_level: "14+".into(),
            ..ChartMetadata::default()
        });
        draft.set_property(Property::ExtendedField, "Enabled");
        assert_eq!(draft.metadata.difficulty, Difficulty::Ultima);
        let done = draft.finish("hello".into());
        assert_eq!(done.play_level, "16");
        assert_eq!(done.comment, "hello");

        let mut high = Draft::new(ChartMetadata {
            difficulty: Difficulty::Ultima,
            extended_field: true,
            play_level: "17+".into(),
            ..ChartMetadata::default()
        });
        high.set_property(Property::FieldLineColor, "Purple");
        let done = high.finish(String::new());
        assert_eq!(done.play_level, "17+");
        assert_eq!(done.field_color_index, 8);
        assert_eq!(field_color_name(8), "Purple");
        assert_eq!(field_color_name(-1), "Auto");
    }

    #[test]
    fn collapsing_groups_and_preview_range_changes_visible_rows() {
        let mut draft = Draft::new(ChartMetadata::default());
        // The preview range is one row holding both the start and the end.
        assert!(draft.rows().contains(&Row::BgmPreviewRange));
        assert!(!draft.rows().contains(&Row::Property(Property::BgmPreviewStart)));
        assert!(!draft.rows().contains(&Row::Property(Property::BgmPreviewEnd)));

        draft.collapsed[Group::Song.index()] = true;
        assert!(!draft.rows().contains(&Row::Property(Property::Title)));
    }

    #[test]
    fn out_of_field_check_inspects_roots_and_children() {
        let mut chart = Chart::new_default();
        chart
            .notes
            .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 16));
        assert!(!has_notes_outside_field(&chart));

        let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 4, 4);
        slide
            .children
            .push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(480), -2, 4));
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
    fn scan_metadata_helper_updates_present_tags_and_preserves_missing_ones() {
        let mut draft = Draft::new(ChartMetadata {
            title: "Existing Title".into(),
            designer: "Mapper".into(),
            genre: "ORIGINAL".into(),
            ..ChartMetadata::default()
        });
        let tags = lumina_audio::MusicTags {
            title: Some("Scanned Title".into()),
            artist: Some("Scanned Artist".into()),
            bpm: Some(192.0),
            comment: Some("Picard".into()),
            ..lumina_audio::MusicTags::default()
        };
        let updated = super::apply_tags_to_metadata(&mut draft.metadata, None, &tags, false);
        assert_eq!(updated, 4);
        assert_eq!(draft.metadata.title, "Scanned Title");
        assert_eq!(draft.metadata.artist, "Scanned Artist");
        assert_eq!(draft.metadata.main_bpm, 192.0);
        assert_eq!(draft.metadata.comment, "Picard");
        assert_eq!(draft.metadata.genre, "ORIGINAL");
        assert_eq!(draft.metadata.designer, "Mapper");
    }

    #[test]
    fn file_properties_use_file_picker_editor_and_format_floats_cleanly() {
        for property in [
            Property::BgmFile,
            Property::Jacket,
            Property::Background,
            Property::FieldBackground,
        ] {
            assert_eq!(property.editor(), EditorKind::File);
            assert_ne!(property.file_prompt(), "");
        }
        assert_eq!(Property::Genre.editor(), EditorKind::EditableCombo);
        assert_eq!(Property::Difficulty.editor(), EditorKind::StrictCombo);

        assert_eq!(format_float(0.0), "0");
        assert_eq!(format_float(-0.0), "0");
        assert_eq!(format_float(120.0), "120");
        assert_eq!(format_float(14.5), "14.5");
        assert_eq!(format_float(-0.025), "-0.025");
        assert_eq!(format_float(100.0), "100");
    }
}
