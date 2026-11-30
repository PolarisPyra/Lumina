//! File > Chart Property (`P`, command 32776): the chart property dialog (`CDialogChartProperty`,
//! dialogs 106 "Basic Info" and 320 "Comments"), shown as a centred kit panel dialog with a tab bar, a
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
//!   multi-line editor for `ChartMeta::comment`.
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

use gpui::assets::IconName;
use gpui::base::actions::Cancel;
use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::dialog::DialogFooter;
use gpui::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui::component::scroll::ScrollableElement as _;
use gpui::component::searchable_list::SearchableListItem;
use gpui::component::select::{Select, SelectEvent, SelectState};
use gpui::component::switch::Switch;
use gpui::component::tab::{Tab as KitTab, TabBar};
use gpui::component::{Icon, IndexPath, Sizable as _, h_flex, v_flex};
use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, Focusable, KeyDownEvent, PathPromptOptions, SharedString, Subscription,
    WeakEntity, Window, div, prelude::*, px,
};
use margrete_model::{Chart, ChartMeta, Difficulty, FIELD_LANES, Note};

use super::playback::resolve_music_path;
use super::{Shell, apply_tags_to_meta, stored_bgm_path, update_default_bpm_event};
use crate::i18n;
use crate::kit::{self, ActionButton as _, ScrollGutter as _, TypeScale as _, radius, size, ui};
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
/// Designer prefix toggled by `Join ExTAP to SLIDE or HOLD BEGIN` (`DAT_1403496c8`).
const EX_PREFIX: &str = "【Ex】";
/// Help URL opened by the Help button (`FUN_14002a730`).
const HELP_URL: &str = "https://margrete.inonote.jp/#/basic-export?id=step1-譜面情報を設定する";

/// Preset genres in `FUN_140024370`.
const GENRES: [&str; 5] = ["POPS & ANIME", "niconico", "東方Project", "VARIETY", "ORIGINAL"];
/// Preset play levels in `FUN_140024370`.
const PLAY_LEVELS: [&str; 25] = [
    "1", "2", "3", "4", "5", "6", "7", "7+", "8", "8+", "9", "9+", "10", "10+", "11", "11+", "12", "12+", "13", "13+",
    "14", "14+", "15", "15+", "16",
];
/// Field dividing line color names (`PTR_u_Auto_1403f2640`), mapping index `i` to `field_color_index = i - 1`.
const FIELD_COLORS: [&str; 10] =
    ["Auto", "White", "Red", "Orange", "Yellow", "Lime", "Green", "Teal", "Blue", "Purple"];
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
const IMAGE_EXTS: [&str; 5] = ["png", "bmp", "jpg", "jpeg", "gif"];
const BG_EXTS: [&str; 7] = ["png", "bmp", "jpg", "jpeg", "gif", "mp4", "avi"];
const BGM_EXTS: [&str; 5] = ["wav", "mp3", "ogg", "m4a", "flac"];

/// Width of the label column of a property.
const LABEL_WIDTH: f32 = 176.0;
/// Tallest the choice menu of an editable combo or file field grows before it scrolls.
const DROPDOWN_MAX_HEIGHT: f32 = 240.0;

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
            Self::Internals => i18n::ui("Internals", "内部設定"),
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
        Self::ClickSe,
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
        match self {
            Self::BgmFile => i18n::ui("Select BGM audio file", "BGMファイルを選択"),
            Self::Jacket => i18n::ui("Select jacket image", "ジャケット画像を選択"),
            Self::Background => i18n::ui("Select background image or video", "背景画像・動画を選択"),
            Self::FieldBackground => i18n::ui("Select field background image", "フィールド背景画像を選択"),
            _ => i18n::ui("Select file", "ファイルを選択"),
        }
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
}

impl Draft {
    fn new(meta: ChartMeta) -> Self {
        let mut draft = Self { meta, collapsed: [false; 6] };
        // `FUN_140023ea0(this, 1)` on init: extended field forces ULTIMA if difficulty is normal.
        if draft.meta.extended_field && !EXTENDED_DIFFICULTIES.contains(&draft.meta.difficulty) {
            draft.meta.difficulty = Difficulty::Ultima;
        }
        draft
    }

    /// Visible rows in exact `FUN_140024370` order. `BGM preview range` is one row holding the
    /// preview start and end.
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
            rows.extend([
                Row::Prop(Prop::BgmFile),
                Row::Prop(Prop::BgmOffset),
                Row::BgmPreviewRange,
                Row::Prop(Prop::BgmWaitEnd),
            ]);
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

    /// Choices shown in the drop-down list of an editable combo or a file field, if any.
    fn options(prop: Prop, files: &FolderFiles) -> Vec<String> {
        match prop {
            Prop::Genre => GENRES.iter().map(|&s| s.to_owned()).collect(),
            Prop::PlayLevel => PLAY_LEVELS.iter().map(|&s| s.to_owned()).collect(),
            Prop::BgmFile => files.bgm.clone(),
            Prop::Jacket | Prop::FieldBackground => files.images.clone(),
            Prop::Background => files.backgrounds.clone(),
            _ => Vec::new(),
        }
    }

    /// Writes `value` into `prop` and runs Margrete's live property reactions (`FUN_14002a790`).
    #[expect(clippy::too_many_lines, reason = "one live reaction per property")]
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
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_possible_wrap,
                        reason = "FIELD_COLORS has 10 items"
                    )]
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

/// A field line color in the `Field dividing line color` select, drawn with its swatch.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ColorOption(&'static str);

impl SearchableListItem for ColorOption {
    type Value = &'static str;

    fn title(&self) -> SharedString {
        self.0.into()
    }

    fn display_title(&self) -> Option<AnyElement> {
        Some(color_label(self.0).into_any_element())
    }

    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        color_label(self.0)
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}

/// The name of a field line color after its swatch (none for `"Auto"`).
fn color_label(name: &'static str) -> Div {
    h_flex()
        .gap_2()
        .when_some(field_color_swatch(name), |d, color| {
            d.child(div().size_2().rounded_full().flex_shrink_0().bg(palette::colorref(palette::from_rgb(color), 1.0)))
        })
        .child(name)
}

/// The choices of the `Difficulty` select: the extended field offers only `ULTIMA` and
/// `WORLD'S END` (`FUN_140023ea0`).
fn difficulty_options(extended: bool) -> Vec<&'static str> {
    let list: &[Difficulty] = if extended { &EXTENDED_DIFFICULTIES } else { &NORMAL_DIFFICULTIES };
    list.iter().map(|d| d.label()).collect()
}

/// The choices of the `Field dividing line color` select.
fn color_options() -> Vec<ColorOption> {
    FIELD_COLORS.iter().map(|&name| ColorOption(name)).collect()
}

/// The select of the `Difficulty` property.
type DifficultySelect = SelectState<Vec<&'static str>>;
/// The select of the `Field dividing line color` property.
type ColorSelect = SelectState<Vec<ColorOption>>;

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
    /// The edit box of every property edited as text (see [`Prop::has_input`]).
    inputs: Vec<(Prop, Entity<InputState>)>,
    difficulty: Entity<DifficultySelect>,
    /// Whether the difficulty select holds the extended field's choices.
    difficulty_extended: bool,
    field_color: Entity<ColorSelect>,
    comment: Entity<TextareaState>,
    /// The field being edited and its text when it got the focus, which Escape restores.
    editing: Option<(Prop, SharedString)>,
    scanned_bpm: Option<f64>,
    scan_status: Option<String>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl PropertyDialog {
    fn new(
        shell: WeakEntity<Shell>,
        meta: ChartMeta,
        chart_path: Option<PathBuf>,
        outside_field: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let draft = Draft::new(meta);
        let chart_dir = chart_path.as_deref().and_then(Path::parent);
        let mut subscriptions = Vec::new();

        let inputs = Prop::ALL
            .into_iter()
            .filter(|prop| prop.has_input())
            .map(|prop| {
                let text = draft.prop_value(prop);
                let state = cx.new(|cx| {
                    let mut state = InputState::new(window, cx);
                    if prop.editor() == EditorKind::File {
                        state = state.placeholder(i18n::ui("No file selected", "未選択"));
                    }
                    state.set_value(text, window, cx);
                    state
                });
                subscriptions.push(cx.subscribe_in(
                    &state,
                    window,
                    move |this, state, event: &InputEvent, window, cx| {
                        this.on_input_event(prop, state, event, window, cx);
                    },
                ));
                (prop, state)
            })
            .collect();

        let extended = draft.meta.extended_field;
        let options = difficulty_options(extended);
        let selected = options.iter().position(|&label| label == draft.meta.difficulty.label()).map(IndexPath::new);
        let difficulty = cx.new(|cx| SelectState::new(options, selected, window, cx));
        subscriptions.push(cx.subscribe_in(
            &difficulty,
            window,
            |this, _, event: &SelectEvent<Vec<&'static str>>, window, cx| {
                let SelectEvent::Confirm(Some(label)) = event else { return };
                this.draft.set_prop(Prop::Difficulty, label);
                this.after_change(window, cx);
            },
        ));

        let color = field_color_name(draft.meta.field_color_index);
        let selected = FIELD_COLORS.iter().position(|&name| name == color).map(IndexPath::new);
        let field_color = cx.new(|cx| SelectState::new(color_options(), selected, window, cx));
        subscriptions.push(cx.subscribe_in(
            &field_color,
            window,
            |this, _, event: &SelectEvent<Vec<ColorOption>>, window, cx| {
                let SelectEvent::Confirm(Some(name)) = event else { return };
                this.draft.set_prop(Prop::FieldLineColor, name);
                this.after_change(window, cx);
            },
        ));

        let comment_text = draft.meta.comment.replace("\r\n", "\n");
        let comment = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx)
                .placeholder(i18n::ui("Add chart comments or notes...", "譜面のコメントを入力..."));
            state.set_value(comment_text, window, cx);
            state
        });

        Self {
            shell,
            files: FolderFiles::scan(chart_dir),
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
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// The edit box of `prop`, if it is edited as text.
    fn input(&self, prop: Prop) -> Option<&Entity<InputState>> {
        self.inputs.iter().find(|(p, _)| *p == prop).map(|(_, state)| state)
    }

    /// Whether `extended_field` is off although notes lie outside the 16-lane field, the case
    /// Margrete warns about with string 591 (`FUN_1400675e0`).
    fn extended_field_blocked(&self) -> bool {
        self.outside_field && !self.draft.meta.extended_field
    }

    /// Mirrors a field's edits into the draft (`FUN_14002a790`), remembers its text when it gets
    /// the focus, and re-shows the kept value when it loses it.
    fn on_input_event(
        &mut self,
        prop: Prop,
        state: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = state.read(cx).value();
                self.draft.set_prop(prop, &text);
            }
            InputEvent::Focus => {
                self.editing = Some((prop, state.read(cx).value()));
            }
            InputEvent::Blur => {
                if self.editing.as_ref().is_some_and(|(p, _)| *p == prop) {
                    self.editing = None;
                }
                // A number the draft could not read shows the value it kept.
                let shown = self.draft.prop_value(prop);
                if *state.read(cx).value() != *shown {
                    state.update(cx, |state, cx| state.set_value(shown, window, cx));
                }
            }
            InputEvent::PressEnter { .. } => {}
        }
        cx.notify();
    }

    /// Shows the draft in every control after a change that did not come from its own field (a
    /// change can rewrite others, e.g. `Designer` or `Difficulty`).
    fn after_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_controls(window, cx);
        cx.notify();
    }

    /// Writes the draft into the fields that do not already hold an equivalent text, and into
    /// the two selects.
    fn sync_controls(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (prop, state) in &self.inputs {
            let shown = self.draft.prop_value(*prop);
            let mut probe = self.draft.clone();
            probe.set_prop(*prop, &state.read(cx).value());
            if probe.prop_value(*prop) != shown {
                state.update(cx, |state, cx| state.set_value(shown, window, cx));
            }
        }

        let extended = self.draft.meta.extended_field;
        let label = self.draft.meta.difficulty.label();
        self.difficulty.update(cx, |select, cx| {
            if extended != self.difficulty_extended {
                select.set_items(difficulty_options(extended), window, cx);
            }
            if select.selected_value() != Some(&label) {
                select.set_selected_value(&label, window, cx);
            }
        });
        self.difficulty_extended = extended;

        let color = field_color_name(self.draft.meta.field_color_index);
        self.field_color.update(cx, |select, cx| {
            if select.selected_value() != Some(&color) {
                select.set_selected_value(&color, window, cx);
            }
        });
    }

    /// Sets `prop` to one of its listed choices.
    fn pick_option(&mut self, prop: Prop, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.draft.set_prop(prop, value);
        self.after_change(window, cx);
    }

    /// Folds or unfolds `group`.
    fn toggle_group(&mut self, group: Group, cx: &mut Context<Self>) {
        let index = group.index();
        self.draft.collapsed[index] = !self.draft.collapsed[index];
        cx.notify();
    }

    /// Picks a file for `prop` with the system file dialog, storing it relative to the chart
    /// when it lies next to it.
    fn browse_file(prop: Prop, window: &Window, cx: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prop.file_prompt().into()),
        };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            this.update_in(cx, |this, window, cx| {
                let stored = stored_bgm_path(this.chart_path.as_deref(), &path);
                this.pick_option(prop, &stored, window, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Ends the dialog: OK commits the draft to the shell (`FUN_140028da0`), Cancel drops it. OK
    /// with `extended_field` blocked brings the switch and its error into view instead.
    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm {
            if self.extended_field_blocked() {
                self.tab = Tab::BasicInfo;
                self.draft.collapsed[Group::Chart.index()] = false;
                cx.notify();
                return;
            }
            let comment = self.comment.read(cx).value().to_string();
            let meta = self.draft.clone().finish(comment);
            let scanned_bpm = self.scanned_bpm;
            self.shell
                .update(cx, |shell, cx| {
                    shell.apply_chart_property(meta, scanned_bpm, cx);
                    cx.notify();
                })
                .ok();
        }
        kit::close_dialog(window, cx);
    }

    /// Scans MusicBrainz Picard / audio tags from the currently configured BGM file (if it
    /// resolves to an existing file), or opens a file picker to choose an audio file to scan.
    fn scan_metadata(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = resolve_music_path(self.chart_path.as_deref(), &self.draft.meta.bgm_file)
            && path.is_file()
        {
            self.apply_scanned_audio(&path, false, window, cx);
            return;
        }
        let options = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            this.update_in(cx, |this, window, cx| this.apply_scanned_audio(&path, true, window, cx)).ok();
        })
        .detach();
    }

    /// Reads tags from `audio_path` and populates the draft fields and Comments editor.
    fn apply_scanned_audio(
        &mut self,
        audio_path: &Path,
        set_bgm_path: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if set_bgm_path {
            self.draft.meta.bgm_file = stored_bgm_path(self.chart_path.as_deref(), audio_path);
        }
        let tags = margrete_audio::read_tags(audio_path);
        let updated = apply_tags_to_meta(&mut self.draft.meta, Some(audio_path), &tags, set_bgm_path);
        if tags.comment.is_some() {
            let text = self.draft.meta.comment.replace("\r\n", "\n");
            self.comment.update(cx, |state, cx| state.set_value(text, window, cx));
        }
        if tags.bpm.is_some() {
            self.scanned_bpm = tags.bpm;
        }
        self.scan_status = Some(match updated {
            0 => i18n::ui("No metadata tags found", "メタデータが見つかりません").to_owned(),
            1 => i18n::ui("Loaded 1 tag", "1件のタグを読み込みました").to_owned(),
            n => i18n::ui("Loaded {n} tags", "{n}件のタグを読み込みました").replace("{n}", &n.to_string()),
        });
        self.sync_controls(window, cx);
        cx.notify();
    }

    /// Escape (the dialog's Cancel action): restores the field being edited, or cancels.
    fn on_cancel(&mut self, _: &Cancel, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((prop, original)) = self.editing.take() {
            if let Some(state) = self.input(prop).cloned() {
                state.update(cx, |state, cx| state.set_value(original.clone(), window, cx));
            }
            self.draft.set_prop(prop, &original);
            self.sync_controls(window, cx);
            window.focus(&self.focus, cx);
            cx.notify();
        } else {
            self.finish(false, window, cx);
        }
    }

    /// Enter ends the edit of a field, or confirms when no control holds the focus.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key != "enter" {
            return;
        }
        if self.editing.is_some() {
            cx.stop_propagation();
            self.editing = None;
            window.focus(&self.focus, cx);
            cx.notify();
        } else if self.focus.is_focused(window) {
            cx.stop_propagation();
            self.finish(true, window, cx);
        }
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> TabBar {
        TabBar::new("prop-tabs")
            .underline()
            .small()
            .selected_index(self.tab as usize)
            .child(KitTab::new().label(i18n::dialog(106, "Basic Info")).cursor_pointer())
            .child(KitTab::new().label(i18n::dialog(320, "Comments")).cursor_pointer())
            .on_click(cx.listener(|this, index: &usize, window, cx| {
                this.tab = if *index == 0 { Tab::BasicInfo } else { Tab::Comments };
                let handle = match this.tab {
                    Tab::BasicInfo => this.focus.clone(),
                    Tab::Comments => this.comment.focus_handle(cx),
                };
                window.focus(&handle, cx);
                cx.notify();
            }))
    }

    /// The Basic Info form: one section per group, its header folding it.
    fn render_basic_info(&self, cx: &mut Context<Self>) -> Div {
        let mut sections: Vec<Div> = Vec::new();
        for row in self.draft.rows() {
            match row {
                Row::Group(group) => sections.push(v_flex().gap_4().child(self.render_group_header(group, cx))),
                Row::BgmPreviewRange | Row::Prop(_) => {
                    if let Some(section) = sections.pop() {
                        sections.push(section.child(self.render_row(row, cx)));
                    }
                }
            }
        }
        v_flex().gap_6().children(sections)
    }

    /// A section header: a fold chevron and the group's name.
    fn render_group_header(&self, group: Group, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = !self.draft.collapsed[group.index()];
        h_flex()
            .id(("prop-group", group.index()))
            .gap_2()
            .mx_neg_2()
            .px_2()
            .rounded(px(radius::CONTROL))
            .cursor_pointer()
            .hover(|s| s.bg(ui().hover))
            .active(|s| s.bg(ui().pressed))
            .child(
                Icon::new(if expanded { IconName::ChevronDown } else { IconName::ChevronRight })
                    .size(px(size::ICON_SM))
                    .text_color(ui().text_muted),
            )
            .child(div().type_section().child(group.label()))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_group(group, cx)))
    }

    /// A labelled row of the form: the name on the left, the control filling the rest.
    ///
    /// The label is centred on the row's first line, a field's height ([`size::FIELD`]), and
    /// wraps inside its column instead of running under the control; a shorter control, such as a
    /// switch, is centred on that line too.
    fn field_row(label: &'static str, control: impl IntoElement) -> Div {
        let line = px(size::FIELD);
        h_flex()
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
            .child(v_flex().flex_1().min_w_0().min_h(line).justify_center().gap_1().child(control))
    }

    fn render_row(&self, row: Row, cx: &mut Context<Self>) -> AnyElement {
        match row {
            Row::Group(_) => div().into_any_element(),
            Row::BgmPreviewRange => self.render_range_row().into_any_element(),
            Row::Prop(prop) => {
                let mut field = v_flex().w_full().gap_1().child(self.render_control(prop, cx));
                if prop.editor() == EditorKind::File {
                    let resolved = resolve_music_path(self.chart_path.as_deref(), &self.draft.prop_value(prop));
                    field =
                        field.children(resolved.map(|path| {
                            div().type_meta().text_color(ui().text_muted).child(path.display().to_string())
                        }));
                }
                if prop == Prop::ExtendedField && self.extended_field_blocked() {
                    let message = i18n::string(EXTENDED_FIELD_BLOCKED).replace('\n', " ");
                    field = field.child(kit::field_error(message));
                }
                Self::field_row(prop.label(), field).into_any_element()
            }
        }
    }

    /// `BGM preview range`: the start and end side by side.
    fn render_range_row(&self) -> Div {
        let part = |prop: Prop| {
            h_flex()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(div().type_meta().child(prop.label()))
                .children(self.input(prop).map(|state| Input::new(state).flex_1()))
        };
        Self::field_row(
            Row::BgmPreviewRange.label(),
            h_flex().w_full().gap_4().child(part(Prop::BgmPreviewStart)).child(part(Prop::BgmPreviewEnd)),
        )
    }

    /// The list of choices of an editable combo or a file field, as a menu on a button.
    fn render_options_button(&self, prop: Prop, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let options = Draft::options(prop, &self.files);
        if options.is_empty() {
            return None;
        }
        let current = self.draft.prop_value(prop);
        let this = cx.entity().downgrade();
        let button =
            Button::new(("prop-drop", prop as usize)).ghost().xsmall().icon(IconName::ChevronDown).dropdown_menu(
                move |menu, _, _| {
                    options.iter().fold(menu.scrollable(true).max_h(px(DROPDOWN_MAX_HEIGHT)), |menu, option| {
                        let (this, value) = (this.clone(), option.clone());
                        menu.item(PopupMenuItem::new(option.clone()).checked(*option == current).on_click(
                            move |_, window, cx| {
                                this.update(cx, |this, cx| this.pick_option(prop, &value, window, cx)).ok();
                            },
                        ))
                    })
                },
            );
        Some(button)
    }

    fn render_control(&self, prop: Prop, cx: &mut Context<Self>) -> AnyElement {
        match prop.editor() {
            EditorKind::Bool => Switch::new(("prop-bool", prop as usize))
                .small()
                .checked(self.draft.bool_value(prop))
                .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                    this.draft.set_prop(prop, Draft::bool_label(*checked));
                    this.after_change(window, cx);
                }))
                .into_any_element(),
            EditorKind::StrictCombo if prop == Prop::Difficulty => {
                Select::new(&self.difficulty).w_full().into_any_element()
            }
            EditorKind::StrictCombo => Select::new(&self.field_color).w_full().into_any_element(),
            EditorKind::Text | EditorKind::Int | EditorKind::Float | EditorKind::EditableCombo | EditorKind::File => {
                let Some(state) = self.input(prop) else { return div().into_any_element() };
                let is_file = prop.editor() == EditorKind::File;
                let input = Input::new(state)
                    .flex_1()
                    .cleanable(is_file)
                    .when_some(self.render_options_button(prop, cx), Input::suffix);
                h_flex()
                    .w_full()
                    .gap_2()
                    .child(input)
                    .when(is_file, |d| {
                        d.child(
                            Button::new(("prop-browse", prop as usize))
                                .action()
                                .icon(IconName::FolderOpen)
                                .label(i18n::ui("Browse...", "参照..."))
                                .on_click(cx.listener(move |_, _, window, cx| Self::browse_file(prop, window, cx))),
                        )
                    })
                    .into_any_element()
            }
        }
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> DialogFooter {
        DialogFooter::new()
            .flex_shrink_0()
            .py_4()
            .border_t_1()
            .border_color(ui().border)
            .child(
                h_flex()
                    .mr_auto()
                    .min_w_0()
                    .gap_2()
                    .child(
                        Button::new("prop-scan-meta")
                            .action()
                            .label(i18n::ui("Fetch Metadata", "メタデータ読込"))
                            .on_click(cx.listener(|this, _, window, cx| this.scan_metadata(window, cx))),
                    )
                    .when_some(self.scan_status.clone(), |d, status| d.child(div().type_meta().child(status))),
            )
            .child(
                Button::new("prop-help")
                    .ghost()
                    .action()
                    .label(i18n::ui("Help", "ヘルプ"))
                    .on_click(|_, _, cx| cx.open_url(HELP_URL)),
            )
            .child(
                Button::new("prop-cancel")
                    .action()
                    .label(i18n::dialog(329, "Cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(false, window, cx))),
            )
            .child(
                Button::new("prop-ok")
                    .primary()
                    .action()
                    .label(i18n::string(OK_LABEL))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(true, window, cx))),
            )
    }
}

impl Focusable for PropertyDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PropertyDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.tab {
            Tab::BasicInfo => kit::dialog_scroll(
                v_flex()
                    .id("prop-body")
                    .flex_1()
                    .min_h_0()
                    .py_6()
                    .scroll_gutter()
                    .child(self.render_basic_info(cx))
                    .overflow_y_scrollbar(),
            )
            .into_any_element(),
            Tab::Comments => {
                v_flex().flex_1().min_h_0().py_6().child(Textarea::new(&self.comment).h_full()).into_any_element()
            }
        };
        v_flex()
            .id("property-dialog")
            .flex_1()
            .h_full()
            .min_h_0()
            .type_body()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_cancel))
            .on_key_down(cx.listener(Self::on_key_down))
            .child(div().flex_shrink_0().border_b_1().border_color(ui().border).child(self.render_tabs(cx)))
            .child(body)
            .child(self.render_footer(cx))
    }
}

impl Shell {
    /// File > Chart Property (`P`, `FUN_1400de6f0` / `FUN_1400d0090`): opens the chart property
    /// dialog over `window`.
    pub(super) fn open_chart_property(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let meta = self.chart.meta.clone();
        let chart_path = self.path.clone();
        let outside_field = has_notes_outside_field(&self.chart);
        let shell = cx.entity().downgrade();
        let spec = kit::DialogSpec::panel(i18n::string(TITLE), size::DIALOG_LG);
        self.open_dialog(spec, window, cx, |window, cx| {
            cx.new(|cx| PropertyDialog::new(shell, meta, chart_path, outside_field, window, cx))
        });
    }

    /// Commits edited chart properties from [`PropertyDialog`] (`FUN_1400d0090`).
    ///
    /// `extended_field` stays on while notes lie outside the normal 16-lane field; the dialog
    /// already refuses OK in that case, so this only guards against a chart changed meanwhile.
    pub(super) fn apply_chart_property(
        &mut self,
        mut meta: ChartMeta,
        scanned_bpm: Option<f64>,
        cx: &mut Context<Self>,
    ) {
        if !meta.extended_field && has_notes_outside_field(&self.chart) {
            meta.extended_field = true;
        }
        let chart = Rc::make_mut(&mut self.chart);
        chart.meta = meta;
        if let Some(bpm) = scanned_bpm {
            update_default_bpm_event(chart, bpm);
        }
        // `FUN_1400d0090` marks the document modified without adding an undo step.
        self.history.mark_modified();
        self.load_waveform(cx);
    }
}

#[cfg(test)]
mod tests {
    use margrete_model::{Chart, ChartMeta, Difficulty, LongAttr, Note, NoteKind, Tick};

    use super::{
        Draft, EX_PREFIX, EditorKind, Group, Prop, Row, field_color_name, format_float, has_notes_outside_field,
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
        // The preview range is one row holding both the start and the end.
        assert!(draft.rows().contains(&Row::BgmPreviewRange));
        assert!(!draft.rows().contains(&Row::Prop(Prop::BgmPreviewStart)));
        assert!(!draft.rows().contains(&Row::Prop(Prop::BgmPreviewEnd)));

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
