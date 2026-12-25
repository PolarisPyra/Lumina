//! Tools > Preference (command 32904): the preferences dialog, with the General (dialog 330),
//! Play (dialog 331, including the BGM, Note SE and Metronome volumes), UMIGURI and Updates tabs.
//! The Updates tab is Lumina's own: the running version and the button that checks for, downloads
//! and installs a newer release (see `crate::update`).
//!
//! Volume sliders update the audio engine live as they move (`Shell::apply_volumes`); Cancel,
//! Escape or closing the dialog puts the volumes back, and OK commits every change into
//! `Shell::settings` and saves `config.ini` immediately. It is a centred panel
//! dialog: a navigation rail, a scrolling body of grouped settings and a footer that stays in view.

// Rust guideline compliant 2026-11-28

use std::fmt;
use std::sync::Arc;

use crate::button::Button;
use crate::icons::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::select::{Select, SelectItem, SelectState, Selected};
use crate::slider::Slider;
use crate::toggle::Toggle;
use crate::update;
use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, Focusable, FontWeight, KeyDownEvent,
    PathPromptOptions, SharedString, Subscription, WeakEntity, Window, div, prelude::*, px, svg,
};
use chunithm_avatar::{AvatarCatalog, AvatarCategory};
use chunithm_game_data::{ChunithmCatalog, GameData, catalog::ImageEntry};
use lumina_play_settings::{
    ChunithmFps, FieldInfo, FieldLines, JudgeDetail, JudgePosition, JudgeSoundEffectCondition,
    PlaySettings, TIMING_OFFSET_MAX, TIMING_OFFSET_MIN, TIMING_OFFSET_STEP,
};

use super::Shell;
use super::playback::{VOLUME_RANGE, volume_position};
use super::titlebar::Update;
use crate::design::{Section, TypeScale as _, radius, size, ui};
use crate::i18n::{self, Language, dialog_id};
use crate::settings::Settings;

/// OK button string (542) and Convert options (strings 569..571).
const OK_LABEL: u16 = 542;
const CONVERT_OPTIONS: [u16; 3] = [569, 570, 571];
/// Width of the left Material 3 Expressive navigation rail.
const NAV_RAIL_WIDTH: f32 = 196.0;
/// Height of each pill in the navigation rail.
const NAV_PILL_HEIGHT: f32 = 42.0;
/// Size of the icon inside the category header badge.
const HEADER_ICON_SIZE: f32 = 22.0;
/// Gap between segments of a connected segmented button group.
const SEGMENT_GAP: f32 = 2.0;
/// Width of the label column of a volume row.
const VOLUME_LABEL_WIDTH: f32 = 128.0;
/// Width of a select, and of a stepped value with its buttons.
const VALUE_WIDTH: f32 = 160.0;
/// Minimum width of a tabular value pill badge beside a slider.
const VALUE_PILL_MIN_WIDTH: f32 = 38.0;
/// Width of the field of a short number.
const NUMBER_WIDTH: f32 = 64.0;
/// Width of the field of a name.
const NAME_WIDTH: f32 = 240.0;
/// Most values a cyclic UMIGURI option is walked through before giving up.
const CYCLE_LIMIT: usize = 64;
/// Widths of the fields of the player's values: the level and the rating, the Over Power and its
/// percentage.
const PLAYER_VALUE_WIDTH: f32 = 96.0;
const OVERPOWER_WIDTH: f32 = 120.0;
const OVERPOWER_PERCENT_WIDTH: f32 = 84.0;

/// Most recent files the File menu can be set to list.
const MOST_RECENT_FILES: i32 = 16;
/// The player's rating and Over Power, and the timing offsets, are stored in hundredths.
const HUNDREDTHS: f64 = 100.0;
const TIMING_HUNDREDTHS: f32 = 100.0;
/// Highest positions of the play settings with steps.
const HIGHEST_FIELD_WALL: u8 = 16;
const HIGHEST_FIELD_BRIGHTNESS: u8 = 5;
const HIGHEST_VOLUME: u8 = 10;

/// Highest values the player's fields keep.
mod highest_player_value {
    pub const LEVEL: u16 = 999;
    /// Hundredths, as the next two.
    pub const RATING: f64 = 2500.0;
    pub const OVERPOWER: f64 = 99_999_999.0;
    pub const OVERPOWER_PERCENT: f64 = 10_000.0;
}

/// Ids of the gauge rule sets the dialog offers (`PlaySettings::gauge_set_id`).
mod gauge_set {
    pub const EASY: u32 = 31;
    pub const NORMAL: u32 = 32;
    pub const HARD: u32 = 34;
}

/// Kinds of the tap sound, A to J.
mod tap_sound_kind {
    pub const COUNT: u8 = 10;
    /// Added, modulo the count, to go one kind back.
    pub const BACK: u8 = 9;
}

/// Where the groups of [`umiguri_choices`] start and end.
mod choice_index {
    pub const FIELD_END: usize = 2;
    pub const JUDGE_DISPLAY_START: usize = 2;
    pub const JUDGE_DISPLAY_END: usize = 7;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Play,
    General,
    Chunithm,
    ProjectSekai,
    Updates,
}

impl Tab {
    /// The tabs in the order the navigation rail shows them.
    const ORDER: [Self; 5] = [
        Self::General,
        Self::Play,
        Self::Chunithm,
        Self::ProjectSekai,
        Self::Updates,
    ];

    /// Position of the tab in the navigation rail.
    fn index(self) -> usize {
        Self::ORDER.iter().position(|&tab| tab == self).unwrap_or(0)
    }

    fn label(self) -> &'static str {
        match self {
            Self::General => i18n::dialog(dialog_id::PREFERENCE_GENERAL, "General"),
            Self::Play => i18n::dialog(dialog_id::PREFERENCE_PLAY, "Play"),
            Self::Chunithm => i18n::ui("Chunithm", "CHUNITHM"),
            Self::ProjectSekai => i18n::ui("Project Sekai", "プロジェクトセカイ"),
            Self::Updates => i18n::ui("Updates", "アップデート"),
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::General => i18n::ui(
                "Chart files, defaults, and editor presentation",
                "チャートファイル、既定値、エディタ表示",
            ),
            Self::Play => i18n::ui(
                "Playback audio mix and timing engine options",
                "再生音量とタイミングエンジンの設定",
            ),
            Self::Chunithm => i18n::ui(
                "Game data assets, scene, profile, gameplay, and keymap",
                "ゲームデータ、ステージ、プロフィール、プレイ設定とキーマップ",
            ),
            Self::ProjectSekai => i18n::ui(
                "Extracted game package assets and folder",
                "ゲームパッケージ抽出アセットとフォルダ",
            ),
            Self::Updates => i18n::ui(
                "Version status, release channel, and changelogs",
                "バージョン状況、更新チャンネル、リリースノート",
            ),
        }
    }

    const fn icon(self) -> IconName {
        match self {
            Self::General => IconName::Settings,
            Self::Play => IconName::Volume2,
            Self::Chunithm => IconName::Sparkles,
            Self::ProjectSekai => IconName::Music,
            Self::Updates => IconName::DownloadSimple,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VolumeKind {
    Bgm,
    Note,
    Metronome,
}

/// Maximum number of items displayed inside any dynamic CHUNITHM catalog dropdown.
/// Prevents GPUI from building thousands of elements per render for huge catalogs (e.g., 8,000+ trophies).
const MAX_CATALOG_ITEMS: usize = 120;

/// One dynamic CHUNITHM catalog dropdown entry.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CatalogOption {
    id: String,
    label: SharedString,
}

impl CatalogOption {
    #[allow(
        clippy::too_many_lines,
        reason = "initializes all preference dialog inputs and subscriptions in one place"
    )]
    fn new(id: impl Into<String>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

impl SelectItem for CatalogOption {
    type Value = String;

    fn value(&self) -> &Self::Value {
        &self.id
    }

    fn title(&self) -> SharedString {
        self.label.clone()
    }
}

/// A select's state over dynamic CHUNITHM catalog entries.
type CatalogSelect = Entity<SelectState<CatalogOption>>;

/// A select's state over static labels.
type LabelSelect = Entity<SelectState<&'static str>>;

/// A UMIGURI option picked from a list of labelled values.
#[derive(Clone, Copy)]
struct Choice {
    /// Element id of the select.
    id: &'static str,
    /// Row label.
    label: &'static str,
    /// Labels of every value, in list order.
    labels: fn() -> Vec<&'static str>,
    /// Label of the current value.
    get: fn(&PlaySettings) -> &'static str,
    /// Sets the value whose label is given.
    set: fn(&mut PlaySettings, &str),
}

/// The UMIGURI / CHUNITHM list options: `0..2` field settings, `2..7` judge display.
fn umiguri_choices() -> [Choice; 7] {
    [
        Choice {
            id: "umi-pref-lines",
            label: "Guide Lines:",
            labels: || FieldLines::ALL.map(FieldLines::label).to_vec(),
            get: |s| s.field_lines.label(),
            set: |s, l| {
                s.field_lines = FieldLines::ALL
                    .into_iter()
                    .find(|v| v.label() == l)
                    .unwrap_or_default();
            },
        },
        Choice {
            id: "umi-pref-info",
            label: "Field Info:",
            labels: || FieldInfo::ALL.map(FieldInfo::label).to_vec(),
            get: |s| s.field_info.label(),
            set: |s, l| {
                s.field_info = FieldInfo::ALL
                    .into_iter()
                    .find(|v| v.label() == l)
                    .unwrap_or_default();
            },
        },
        Choice {
            id: "umi-pref-jpos",
            label: "Judge Pos:",
            labels: || cycle_labels(JudgePosition::next, JudgePosition::label),
            get: |s| s.judge_position.label(),
            set: |s, l| s.judge_position = cycle_value(JudgePosition::next, JudgePosition::label, l),
        },
        Choice {
            id: "umi-pref-jc",
            label: "JC Detail:",
            labels: || cycle_labels(JudgeDetail::next, JudgeDetail::label),
            get: |s| s.judge_jc_details.label(),
            set: |s, l| s.judge_jc_details = cycle_value(JudgeDetail::next, JudgeDetail::label, l),
        },
        Choice {
            id: "umi-pref-j",
            label: "J Detail:",
            labels: || cycle_labels(JudgeDetail::next, JudgeDetail::label),
            get: |s| s.judge_j_details.label(),
            set: |s, l| s.judge_j_details = cycle_value(JudgeDetail::next, JudgeDetail::label, l),
        },
        Choice {
            id: "umi-pref-a",
            label: "A Detail:",
            labels: || cycle_labels(JudgeDetail::next, JudgeDetail::label),
            get: |s| s.judge_a_details.label(),
            set: |s, l| s.judge_a_details = cycle_value(JudgeDetail::next, JudgeDetail::label, l),
        },
        Choice {
            id: "umi-pref-jse",
            label: "Judge Alert SE:",
            labels: || cycle_labels(JudgeSoundEffectCondition::next, JudgeSoundEffectCondition::label),
            get: |s| s.judge_sound_effect_condition.label(),
            set: |s, l| s.judge_sound_effect_condition = cycle_value(JudgeSoundEffectCondition::next, JudgeSoundEffectCondition::label, l),
        },
    ]
}

fn format_catalog_label(id: &str, name: &str) -> SharedString {
    if name.is_empty() || name == id {
        id.to_owned().into()
    } else {
        format!("{name} ({id})").into()
    }
}

fn matches_catalog_filter(filter: &str, id: &str, name: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    id.to_ascii_lowercase().contains(filter) || name.to_lowercase().contains(filter)
}

fn build_stage_options(
    catalog: Option<&ChunithmCatalog>,
    filter: &str,
    current: &str,
) -> Vec<CatalogOption> {
    let Some(catalog) = catalog else {
        return vec![CatalogOption::new(
            current,
            if current.is_empty() {
                "(No CHUNITHM folder)"
            } else {
                current
            },
        )];
    };
    let mut out = Vec::new();
    for entry in &catalog.stages {
        if entry.id == current
            || matches_catalog_filter(filter, &entry.id, &entry.name)
                && out.len() < MAX_CATALOG_ITEMS
        {
            out.push(CatalogOption::new(
                entry.id.clone(),
                format_catalog_label(&entry.id, &entry.name),
            ));
        }
    }
    if out.is_empty() {
        out.push(CatalogOption::new("", "(No matching stages)"));
    }
    out
}

fn build_image_options(
    entries: &[ImageEntry],
    filter: &str,
    current: &str,
    include_none: bool,
) -> Vec<CatalogOption> {
    let mut out = Vec::new();
    if include_none {
        out.push(CatalogOption::new("", "None"));
    }
    for entry in entries {
        if entry.id == current
            || matches_catalog_filter(filter, &entry.id, &entry.name)
                && out.len() < MAX_CATALOG_ITEMS
        {
            out.push(CatalogOption::new(
                entry.id.clone(),
                format_catalog_label(&entry.id, &entry.name),
            ));
        }
    }
    if out.is_empty() {
        out.push(CatalogOption::new("", "(None available)"));
    }
    out
}

fn build_trophy_options(
    catalog: Option<&ChunithmCatalog>,
    filter: &str,
    current: &str,
) -> Vec<CatalogOption> {
    let mut out = vec![CatalogOption::new("", "None")];
    let Some(catalog) = catalog else { return out };
    // Always preserve current selection even if it lies past the dropdown cap.
    if !current.is_empty()
        && let Some(selected) = catalog.trophies.iter().find(|e| e.id == current)
    {
        out.push(CatalogOption::new(
            selected.id.clone(),
            format_catalog_label(&selected.id, &selected.name),
        ));
    }
    // When unfiltered, prioritize custom-art image trophies first so visual trophies are easy to pick.
    let mut push_matching = |want_image: bool| {
        for entry in &catalog.trophies {
            if out.len() >= MAX_CATALOG_ITEMS {
                break;
            }
            if entry.id == current {
                continue;
            }
            if filter.is_empty() && entry.image_path.is_some() != want_image {
                continue;
            }
            if matches_catalog_filter(filter, &entry.id, &entry.name) {
                out.push(CatalogOption::new(
                    entry.id.clone(),
                    format_catalog_label(&entry.id, &entry.name),
                ));
            }
        }
    };
    if filter.is_empty() {
        push_matching(true);
        push_matching(false);
    } else {
        push_matching(true);
    }
    out
}

fn build_character_options(
    catalog: Option<&ChunithmCatalog>,
    filter: &str,
    current: &str,
) -> Vec<CatalogOption> {
    let mut out = vec![CatalogOption::new("", "None")];
    let Some(catalog) = catalog else { return out };
    if !current.is_empty()
        && let Some(selected) = catalog.characters.iter().find(|e| e.id == current)
    {
        out.push(CatalogOption::new(
            selected.id.clone(),
            format_catalog_label(&selected.id, &selected.name),
        ));
    }
    for entry in &catalog.characters {
        if out.len() >= MAX_CATALOG_ITEMS {
            break;
        }
        if entry.id == current {
            continue;
        }
        if matches_catalog_filter(filter, &entry.id, &entry.name) {
            out.push(CatalogOption::new(
                entry.id.clone(),
                format_catalog_label(&entry.id, &entry.name),
            ));
        }
    }
    out
}

fn build_avatar_options(
    catalog: Option<&AvatarCatalog>,
    category: AvatarCategory,
    filter: &str,
    current: &str,
) -> Vec<CatalogOption> {
    let mut out = vec![CatalogOption::new("", "Default (Normal)")];
    let Some(catalog) = catalog else { return out };
    let list = catalog.accessories(category);
    if !current.is_empty()
        && let Some(selected) = list.iter().find(|e| e.id == current)
    {
        out.push(CatalogOption::new(
            selected.id.clone(),
            format_catalog_label(&selected.id, &selected.name),
        ));
    }
    for entry in list {
        if out.len() >= MAX_CATALOG_ITEMS {
            break;
        }
        if entry.id == current {
            continue;
        }
        if matches_catalog_filter(filter, &entry.id, &entry.name) {
            out.push(CatalogOption::new(
                entry.id.clone(),
                format_catalog_label(&entry.id, &entry.name),
            ));
        }
    }
    out
}

fn build_skill_options(
    catalog: Option<&ChunithmCatalog>,
    filter: &str,
    current: &str,
) -> Vec<CatalogOption> {
    let Some(catalog) = catalog else {
        return vec![CatalogOption::new("skill000000", "スキルなし")];
    };
    let resolved_id = catalog.find_skill(current).map_or(current, |s| s.id.as_str());
    let mut out = Vec::new();
    for s in &catalog.skills {
        if s.id == resolved_id || matches_catalog_filter(filter, &s.id, &s.name) {
            out.push(CatalogOption::new(s.id.clone(), s.name.clone()));
        }
    }
    if out.is_empty() {
        out.push(CatalogOption::new("skill000000", "スキルなし"));
    }
    out
}

fn select_index_for(options: &[CatalogOption], current: &str) -> Option<usize> {
    options
        .iter()
        .position(|option| option.id == current)
        .or_else(|| (!options.is_empty()).then_some(0))
}

/// Labels of a cyclic option in the order `next` visits its values from the default.
fn cycle_labels<T: Copy + PartialEq + Default>(
    next: fn(T) -> T,
    label: fn(T) -> &'static str,
) -> Vec<&'static str> {
    let first = T::default();
    let mut labels = vec![label(first)];
    let mut value = next(first);
    while value != first && labels.len() < CYCLE_LIMIT {
        labels.push(label(value));
        value = next(value);
    }
    labels
}

/// The value of a cyclic option whose label is `wanted`, or the default when none has it.
fn cycle_value<T: Copy + PartialEq + Default>(
    next: fn(T) -> T,
    label: fn(T) -> &'static str,
    wanted: &str,
) -> T {
    let first = T::default();
    let mut value = first;
    for _ in 0..CYCLE_LIMIT {
        if label(value) == wanted {
            return value;
        }
        value = next(value);
        if value == first {
            break;
        }
    }
    first
}

/// `label` as a setting shows it: without the `&` that marks its mnemonic and the colon that
/// ended it in front of its control.
fn field_label(label: &str) -> SharedString {
    let label = label.replace('&', "");
    label
        .trim_end()
        .trim_end_matches([':', '\u{ff1a}'])
        .to_owned()
        .into()
}

/// The MRU count, designer and keymap the dialog commits on OK, given the fields' text.
///
/// An MRU count that does not parse and a keymap without exactly
/// [`chunithm_gameplay::TOTAL_SENSORS`] keys leave the draft's values as they are.
fn commit_fields(draft: &mut Settings, recent_file_count: &str, designer: &str, keymap: &str) {
    if let Ok(recent_file_count) = recent_file_count.trim().parse::<i32>() {
        draft.mru_files = recent_file_count.clamp(1, MOST_RECENT_FILES);
    }
    designer.clone_into(&mut draft.default_notes_designer);
    let keymap = keymap.trim();
    if keymap.chars().count() == chunithm_gameplay::TOTAL_SENSORS {
        draft.umiguri.keymap = keymap.to_ascii_uppercase();
    }
}

/// The title of the dialog.
fn title() -> &'static str {
    i18n::ui("Preferences", "環境設定")
}

/// A group of settings: `title` over a card of rows.
fn section(title: &'static str) -> Section {
    Section::new(div().type_section().child(title))
}

/// A setting: its label, and optionally a description, on the left and its control on the right.
/// Every row is at least a field tall ([`size::FIELD`]) with its control centred, so a switch
/// sits on the same line as the fields in the rows around it.
fn setting_row(label: &str, description: Option<&'static str>, control: impl IntoElement) -> Div {
    labeled_row(
        field_label(label),
        description.map(SharedString::from),
        control,
    )
}

/// A setting row whose label and description are given as they show.
fn labeled_row(
    label: SharedString,
    description: Option<SharedString>,
    control: impl IntoElement,
) -> Div {
    crate::chrome::row()
        .w_full()
        .min_h(px(size::FIELD))
        .gap_4()
        .justify_between()
        .child(
            crate::chrome::column()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(div().type_body().child(label))
                .children(description.map(|text| div().type_metadata().child(text))),
        )
        .child(div().flex_shrink_0().child(control))
}

/// Compact tabular pill badge showing a slider's current numeric value.
fn value_pill(text: impl Into<SharedString>) -> Div {
    div()
        .min_w(px(VALUE_PILL_MIN_WIDTH))
        .h(px(size::CONTROL))
        .px_2()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .rounded_full()
        .bg(ui().interactive)
        .border_1()
        .border_color(ui().border)
        .type_metadata()
        .text_color(ui().text)
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .child(text.into())
}

/// Understated neutral status label (no bright or neon pill accents).
fn quiet_status(ready: bool, label: impl Into<SharedString>) -> Div {
    let color = if ready {
        ui().text_secondary
    } else {
        ui().text_muted
    };
    crate::chrome::row()
        .flex_shrink_0()
        .gap_1p5()
        .when(ready, |row| {
            row.child(
                svg()
                    .path(IconName::Check.path())
                    .size(px(size::ICON_SM))
                    .flex_none()
                    .text_color(color),
            )
        })
        .child(
            div()
                .type_metadata()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(label.into()),
        )
}

/// One cell of an even Material 3 Expressive stat grid.
fn stat_cell(count: usize, label: &'static str) -> Div {
    crate::chrome::column()
        .flex_1()
        .min_w_0()
        .px_3()
        .py_2p5()
        .gap_0p5()
        .rounded(px(radius::CONTROL))
        .bg(ui().interactive)
        .child(
            div()
                .type_section()
                .tabular()
                .child(count.to_string()),
        )
        .child(div().type_caption().child(label))
}

/// Material 3 Expressive connected segmented button group: outer corners fully rounded,
/// inner corners extra-small, selected segment highlighted with the accent fill.
fn segmented_group<T: Copy + PartialEq + 'static>(
    id: &'static str,
    options: &[(&'static str, T)],
    current: T,
    on_select: fn(&mut PlaySettings, T),
    context: &mut Context<PreferenceDialog>,
) -> Div {
    let count = options.len();
    crate::chrome::row()
        .gap(px(SEGMENT_GAP))
        .children(options.iter().enumerate().map(|(index, &(label, value))| {
            let selected = value == current;
            let first = index == 0;
            let last = index + 1 == count;
            let outer = px(size::FIELD / 2.0);
            let inner = px(radius::XS);
            crate::chrome::row()
                .id((id, index))
                .focusable()
                .cursor_pointer()
                .h(px(size::FIELD))
                .px_3()
                .gap_1p5()
                .justify_center()
                .rounded_tl(if first { outer } else { inner })
                .rounded_bl(if first { outer } else { inner })
                .rounded_tr(if last { outer } else { inner })
                .rounded_br(if last { outer } else { inner })
                .type_metadata()
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .when(selected, |seg| {
                    seg.bg(ui().accent)
                        .text_color(ui().on_accent)
                        .hover(|s| s.bg(ui().accent_hover))
                })
                .when(!selected, |seg| {
                    seg.bg(ui().interactive)
                        .text_color(ui().text_secondary)
                        .hover(|s| s.bg(ui().hover).text_color(ui().text))
                })
                .when(selected, |seg| {
                    seg.child(
                        svg()
                            .path(IconName::Check.path())
                            .size(px(size::ICON_SM))
                            .flex_none()
                            .text_color(ui().on_accent),
                    )
                })
                .child(label)
                .on_click(context.listener(move |this, _, _, context| {
                    on_select(&mut this.draft.umiguri, value);
                    context.notify();
                }))
        }))
}

/// The name Preferences shows for `channel`.
fn channel_label(channel: update::Channel) -> &'static str {
    match channel {
        update::Channel::Stable => i18n::ui("Stable", "安定版"),
        update::Channel::Preview => i18n::ui("Preview", "プレビュー"),
        update::Channel::Nightly => i18n::ui("Nightly", "ナイトリー"),
    }
}

/// What following `channel` brings, shown beside its picker.
fn channel_description(channel: update::Channel) -> &'static str {
    match channel {
        update::Channel::Stable => i18n::ui(
            "Releases that were out as a preview first.",
            "プレビューを経てから公開されるリリース。",
        ),
        update::Channel::Preview => i18n::ui(
            "Early builds of the next release, to try what is coming.",
            "次のリリースを先に試せるビルド。",
        ),
        update::Channel::Nightly => i18n::ui(
            "A build of the newest changes each day; it may break.",
            "毎日の最新ビルド。不安定な場合があります。",
        ),
    }
}

/// Five-tab Preferences dialog (General / Play / Chunithm / Project Sekai / Updates).
pub(super) struct PreferenceDialog {
    shell: WeakEntity<Shell>,
    tab: Tab,
    original_volumes: (i32, i32, i32),
    /// Whether OK or Cancel already ended the dialog; otherwise its release puts the volumes back.
    finished: bool,
    draft: Settings,
    mru_input: Entity<InputState>,
    designer_input: Entity<InputState>,
    keymap_input: Entity<InputState>,
    chunithm_directory_input: Entity<InputState>,
    sekai_directory_input: Entity<InputState>,
    sekai_package_input: Entity<InputState>,
    sekai_extracting: bool,
    sekai_extract_message: Option<(SharedString, bool)>,
    catalog_filter_input: Entity<InputState>,
    team_input: Entity<InputState>,
    player_name_input: Entity<InputState>,
    player_level_input: Entity<InputState>,
    player_rating_input: Entity<InputState>,
    player_overpower_input: Entity<InputState>,
    player_overpower_percent_input: Entity<InputState>,
    convert_select: LabelSelect,
    /// The update channel, which applies as soon as it is picked.
    channel_select: LabelSelect,
    /// Selects for [`umiguri_choices`], in that order.
    choice_selects: Vec<(Choice, LabelSelect)>,
    /// Scanned external CHUNITHM catalog (when `chunithm_data_directory` points to a valid game folder).
    catalog: Option<Arc<ChunithmCatalog>>,
    avatar_catalog: Option<Arc<AvatarCatalog>>,
    stage_select: CatalogSelect,
    frame_select: CatalogSelect,
    nameplate_select: CatalogSelect,
    field_wall_select: CatalogSelect,
    trophy1_select: CatalogSelect,
    trophy2_select: CatalogSelect,
    character_select: CatalogSelect,
    skill_select: CatalogSelect,
    avatar_selects: [CatalogSelect; AvatarCategory::COUNT],
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl fmt::Debug for PreferenceDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreferenceDialog")
            .field("tab", &self.tab)
            .field("original_volumes", &self.original_volumes)
            .field("draft", &self.draft)
            .finish_non_exhaustive()
    }
}

impl PreferenceDialog {
    #[allow(
        clippy::too_many_lines,
        reason = "initializes all preference dialog inputs and subscriptions in one place"
    )]
    fn new(
        shell: WeakEntity<Shell>,
        settings: Settings,
        update_channel: update::Channel,
        tab: Tab,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let original_volumes = (
            settings.play_volume_bgm,
            settings.play_volume_note,
            settings.play_volume_met,
        );
        let text_input = |text: &str, window: &mut Window, context: &mut Context<Self>| {
            let text = text.to_owned();
            context.new(|context| {
                let mut input = InputState::new(window, context);
                input.set_value(text, window, context);
                input
            })
        };
        let mru_input = text_input(&settings.mru_files.to_string(), window, context);
        let designer_input = text_input(&settings.default_notes_designer, window, context);
        let keymap_input = text_input(&settings.umiguri.keymap, window, context);
        let chunithm_directory_input = text_input(&settings.umiguri.chunithm_data_directory, window, context);
        let sekai_directory_input = text_input(&settings.sekai_data_directory, window, context);
        let sekai_package_input = text_input("", window, context);
        let catalog_filter_input = text_input("", window, context);
        let team_input = text_input(&settings.umiguri.player_team, window, context);
        let player_name_input = text_input(&settings.umiguri.player_name, window, context);
        let player_level_input = text_input(&settings.umiguri.player_level.to_string(), window, context);
        let player_rating_input = text_input(
            &format!(
                "{:.2}",
                f64::from(settings.umiguri.player_rating_x100) / HUNDREDTHS
            ),
            window,
            context,
        );
        let player_overpower_input = text_input(
            &format!(
                "{:.2}",
                f64::from(settings.umiguri.player_overpower_x100) / HUNDREDTHS
            ),
            window,
            context,
        );
        let player_overpower_percent_input = text_input(
            &format!(
                "{:.2}",
                f64::from(settings.umiguri.player_overpower_percent_x100) / HUNDREDTHS
            ),
            window,
            context,
        );
        let mut subscriptions = vec![
            context.subscribe_in(&keymap_input, window, |_, _, event: &InputEvent, _, context| {
                if matches!(event, InputEvent::Change) {
                    context.notify();
                }
            }),
            context.subscribe_in(
                &catalog_filter_input,
                window,
                |this, _, event: &InputEvent, _, context| {
                    if matches!(event, InputEvent::Change) {
                        this.refresh_catalog_selects(context);
                    }
                },
            ),
        ];
        // The Updates tab follows the shell's updater as it checks and downloads.
        if let Some(entity) = shell.upgrade() {
            subscriptions.push(context.observe(&entity, |_, _, context| context.notify()));
        }

        let convert_labels: Vec<&'static str> =
            CONVERT_OPTIONS.iter().map(|&id| i18n::string(id)).collect();
        let convert_index = usize::try_from(settings.convert_next_chart)
            .unwrap_or(0)
            .min(CONVERT_OPTIONS.len() - 1);
        let convert_select =
            context.new(|context| SelectState::new(convert_labels.clone(), Some(convert_index), context));
        subscriptions.push(context.subscribe_in(
            &convert_select,
            window,
            move |this, _, event: &Selected<&'static str>, _, context| {
                let Selected(label) = event;
                if let Some(index) = convert_labels.iter().position(|l| l == label) {
                    this.draft.convert_next_chart = i32::try_from(index).unwrap_or(0);
                    context.notify();
                }
            },
        ));

        let channel_labels: Vec<&'static str> = update::Channel::ALL
            .into_iter()
            .map(channel_label)
            .collect();
        let channel_index = update::Channel::ALL
            .iter()
            .position(|&channel| channel == update_channel);
        let channel_select = context.new(|context| SelectState::new(channel_labels, channel_index, context));
        subscriptions.push(context.subscribe_in(
            &channel_select,
            window,
            |this, _, event: &Selected<&'static str>, _, context| {
                let Selected(label) = event;
                if let Some(channel) = update::Channel::ALL
                    .into_iter()
                    .find(|&channel| channel_label(channel) == *label)
                {
                    this.shell
                        .update(context, |shell, context| shell.set_update_channel(channel, context))
                        .ok();
                }
            },
        ));

        let choice_selects = umiguri_choices()
            .into_iter()
            .map(|choice| {
                let labels = (choice.labels)();
                let current = (choice.get)(&settings.umiguri);
                let selected = labels.iter().position(|&l| l == current);
                let select = context.new(|context| SelectState::new(labels, selected, context));
                subscriptions.push(context.subscribe_in(
                    &select,
                    window,
                    move |this, _, event: &Selected<&'static str>, _, context| {
                        let Selected(label) = event;
                        (choice.set)(&mut this.draft.umiguri, label);
                        context.notify();
                    },
                ));
                (choice, select)
            })
            .collect();

        let game_folder = settings.umiguri.chunithm_data_directory.as_str();
        let catalog = GameData::for_folder(game_folder).map(|data| Arc::clone(&data.catalog));
        let avatar_catalog = chunithm_rendering::get_or_load_pack(game_folder)
            .map(|pack| Arc::clone(&pack.avatar_catalog));
        let catalog_reference = catalog.as_deref();
        let make_catalog_select = |options: Vec<CatalogOption>,
                                   current: &str,
                                   assign: fn(&mut PlaySettings, String),
                                   subscriptions: &mut Vec<Subscription>,
                                   window: &mut Window,
                                   context: &mut Context<Self>|
         -> CatalogSelect {
            let index = select_index_for(&options, current);
            let select = context.new(|context| SelectState::new(options, index, context));
            subscriptions.push(context.subscribe_in(
                &select,
                window,
                move |this, _, event: &Selected<String>, _, context| {
                    assign(&mut this.draft.umiguri, event.0.clone());
                    context.notify();
                },
            ));
            select
        };

        let stage_select = make_catalog_select(
            build_stage_options(catalog_reference, "", &settings.umiguri.stage_id),
            &settings.umiguri.stage_id,
            |s, id| s.stage_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let frame_select = make_catalog_select(
            build_image_options(
                catalog_reference.map_or(&[], |c| c.frames.as_slice()),
                "",
                &settings.umiguri.frame_id,
                false,
            ),
            &settings.umiguri.frame_id,
            |s, id| s.frame_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let nameplate_select = make_catalog_select(
            build_image_options(
                catalog_reference.map_or(&[], |c| c.nameplates.as_slice()),
                "",
                &settings.umiguri.nameplate_id,
                true,
            ),
            &settings.umiguri.nameplate_id,
            |s, id| s.nameplate_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let field_wall_select = make_catalog_select(
            build_image_options(
                catalog_reference.map_or(&[], |c| c.field_walls.as_slice()),
                "",
                &settings.umiguri.field_wall_id,
                false,
            ),
            &settings.umiguri.field_wall_id,
            |s, id| s.field_wall_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let trophy1_select = make_catalog_select(
            build_trophy_options(catalog_reference, "", &settings.umiguri.trophy_primary_id),
            &settings.umiguri.trophy_primary_id,
            |s, id| s.trophy_primary_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let trophy2_select = make_catalog_select(
            build_trophy_options(catalog_reference, "", &settings.umiguri.trophy_secondary_id),
            &settings.umiguri.trophy_secondary_id,
            |s, id| s.trophy_secondary_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let character_select = make_catalog_select(
            build_character_options(catalog_reference, "", &settings.umiguri.character_id),
            &settings.umiguri.character_id,
            |s, id| s.character_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let resolved_skill_id = catalog_reference
            .and_then(|c| c.find_skill(&settings.umiguri.skill_id))
            .map_or(settings.umiguri.skill_id.as_str(), |s| s.id.as_str());
        let skill_select = make_catalog_select(
            build_skill_options(catalog_reference, "", resolved_skill_id),
            resolved_skill_id,
            |s, id| s.skill_id = id,
            &mut subscriptions,
            window,
            context,
        );
        let avatar_setters: [fn(&mut PlaySettings, String); AvatarCategory::COUNT] = [
            |s, id| s.avatar_wear_id = id,
            |s, id| s.avatar_head_id = id,
            |s, id| s.avatar_face_id = id,
            |s, id| s.avatar_skin_id = id,
            |s, id| s.avatar_item_id = id,
            |s, id| s.avatar_front_id = id,
            |s, id| s.avatar_back_id = id,
        ];
        let avatar_current = settings.umiguri.avatar_accessory_ids();
        let avatar_selects: [CatalogSelect; AvatarCategory::COUNT] = AvatarCategory::ALL.map(|category| {
            let current = avatar_current[category.index()];
            make_catalog_select(
                build_avatar_options(avatar_catalog.as_deref(), category, "", current),
                current,
                avatar_setters[category.index()],
                &mut subscriptions,
                window,
                context,
            )
        });

        // Closing the dialog any other way than OK or Cancel (its close button) still puts the
        // previewed volumes and active skin back.
        context.on_release(|this, context| {
            if !this.finished {
                let original = this.original_volumes;
                this.shell
                    .update(context, |shell, _| {
                        shell.set_volumes_live(original);
                        shell.game.apply_skin(&mut shell.settings);
                    })
                    .ok();
            }
        })
        .detach();

        Self {
            shell,
            tab,
            original_volumes,
            finished: false,
            draft: settings,
            mru_input,
            designer_input,
            keymap_input,
            chunithm_directory_input,
            sekai_directory_input,
            sekai_package_input,
            sekai_extracting: false,
            sekai_extract_message: None,
            catalog_filter_input,
            team_input,
            player_name_input,
            player_level_input,
            player_rating_input,
            player_overpower_input,
            player_overpower_percent_input,
            convert_select,
            channel_select,
            choice_selects,
            catalog,
            avatar_catalog,
            stage_select,
            frame_select,
            nameplate_select,
            field_wall_select,
            trophy1_select,
            trophy2_select,
            character_select,
            skill_select,
            avatar_selects,
            focus: context.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    fn refresh_catalog_selects(&mut self, context: &mut Context<Self>) {
        let filter = self
            .catalog_filter_input
            .read(context)
            .value()
            .trim()
            .to_lowercase();
        let catalog = self.catalog.as_deref();
        let u = &self.draft.umiguri;

        let update_select = |select: &CatalogSelect,
                             options: Vec<CatalogOption>,
                             current: &str,
                             context: &mut Context<Self>| {
            let target = current.to_owned();
            select.update(context, |state, context| {
                state.set_items(options, context);
                state.set_selected_value(&target, context);
            });
        };

        update_select(
            &self.stage_select,
            build_stage_options(catalog, &filter, &u.stage_id),
            &u.stage_id,
            context,
        );
        update_select(
            &self.frame_select,
            build_image_options(
                catalog.map_or(&[], |c| c.frames.as_slice()),
                &filter,
                &u.frame_id,
                false,
            ),
            &u.frame_id,
            context,
        );
        update_select(
            &self.nameplate_select,
            build_image_options(
                catalog.map_or(&[], |c| c.nameplates.as_slice()),
                &filter,
                &u.nameplate_id,
                true,
            ),
            &u.nameplate_id,
            context,
        );
        update_select(
            &self.field_wall_select,
            build_image_options(
                catalog.map_or(&[], |c| c.field_walls.as_slice()),
                &filter,
                &u.field_wall_id,
                false,
            ),
            &u.field_wall_id,
            context,
        );
        update_select(
            &self.trophy1_select,
            build_trophy_options(catalog, &filter, &u.trophy_primary_id),
            &u.trophy_primary_id,
            context,
        );
        update_select(
            &self.trophy2_select,
            build_trophy_options(catalog, &filter, &u.trophy_secondary_id),
            &u.trophy_secondary_id,
            context,
        );
        update_select(
            &self.character_select,
            build_character_options(catalog, &filter, &u.character_id),
            &u.character_id,
            context,
        );
        let resolved_skill_id = catalog
            .and_then(|c| c.find_skill(&u.skill_id))
            .map_or(u.skill_id.as_str(), |s| s.id.as_str());
        update_select(
            &self.skill_select,
            build_skill_options(catalog, &filter, resolved_skill_id),
            resolved_skill_id,
            context,
        );
        let avatar_current = u.avatar_accessory_ids();
        for category in AvatarCategory::ALL {
            let current = avatar_current[category.index()];
            update_select(
                &self.avatar_selects[category.index()],
                build_avatar_options(self.avatar_catalog.as_deref(), category, &filter, current),
                current,
                context,
            );
        }
        context.notify();
    }

    fn rescan_chunithm_folder(&mut self, context: &mut Context<Self>) {
        let directory = self.chunithm_directory_input.read(context).value().trim().to_owned();
        self.draft.umiguri.chunithm_data_directory.clone_from(&directory);
        let pack = chunithm_rendering::rescan_pack(&directory);
        self.catalog = pack.as_ref().map(|pack| Arc::clone(&pack.game_data.catalog));
        self.avatar_catalog = pack.map(|pack| Arc::clone(&pack.avatar_catalog));
        if let Some(catalog) = self.catalog.as_deref() {
            if (self.draft.umiguri.stage_id.is_empty()
                || !catalog
                    .stages
                    .iter()
                    .any(|s| s.id == self.draft.umiguri.stage_id))
                && let Some(first) = catalog.stages.first()
            {
                self.draft.umiguri.stage_id.clone_from(&first.id);
            }
            if (self.draft.umiguri.frame_id.is_empty()
                || !catalog
                    .frames
                    .iter()
                    .any(|f| f.id == self.draft.umiguri.frame_id))
                && let Some(first) = catalog.frames.first()
            {
                self.draft.umiguri.frame_id.clone_from(&first.id);
            }
        }
        self.refresh_catalog_selects(context);
    }

    fn volume(&self, kind: VolumeKind) -> i32 {
        match kind {
            VolumeKind::Bgm => volume_position(self.draft.play_volume_bgm),
            VolumeKind::Note => volume_position(self.draft.play_volume_note),
            VolumeKind::Metronome => volume_position(self.draft.play_volume_met),
        }
    }

    fn set_volume(&mut self, kind: VolumeKind, value: i32, context: &mut Context<Self>) {
        let clamped = volume_position(value);
        match kind {
            VolumeKind::Bgm => self.draft.play_volume_bgm = clamped,
            VolumeKind::Note => self.draft.play_volume_note = clamped,
            VolumeKind::Metronome => self.draft.play_volume_met = clamped,
        }
        // Preview volume live in the audio engine immediately (and audition Note SE / Metronome).
        let volumes = (
            self.draft.play_volume_bgm,
            self.draft.play_volume_note,
            self.draft.play_volume_met,
        );
        self.shell
            .update(context, |shell, context| {
                shell.set_volumes_live(volumes);
                match kind {
                    VolumeKind::Bgm => {}
                    VolumeKind::Note => shell.preview_tap(),
                    VolumeKind::Metronome => shell.preview_metronome(),
                }
                context.notify();
            })
            .ok();
    }

    /// Steps the volume of `kind` by `delta` and moves its slider to match.
    fn step_volume(&mut self, kind: VolumeKind, delta: i32, context: &mut Context<Self>) {
        self.set_volume(kind, self.volume(kind) + delta, context);
        context.notify();
    }

    fn finish(&mut self, confirm: bool, window: &mut Window, context: &mut Context<Self>) {
        if confirm {
            commit_fields(
                &mut self.draft,
                &self.mru_input.read(context).value(),
                &self.designer_input.read(context).value(),
                &self.keymap_input.read(context).value(),
            );
            self.chunithm_directory_input
                .read(context)
                .value()
                .trim()
                .clone_into(&mut self.draft.umiguri.chunithm_data_directory);
            self.sekai_directory_input
                .read(context)
                .value()
                .trim()
                .clone_into(&mut self.draft.sekai_data_directory);
            self.team_input
                .read(context)
                .value()
                .trim()
                .clone_into(&mut self.draft.umiguri.player_team);
            let pname = self.player_name_input.read(context).value().trim().to_owned();
            if !pname.is_empty() {
                self.draft.umiguri.player_name = pname;
            }
            if let Ok(level) = self
                .player_level_input
                .read(context)
                .value()
                .trim()
                .parse::<u16>()
            {
                self.draft.umiguri.player_level = level.clamp(1, highest_player_value::LEVEL);
            }
            if let Ok(rating) = self
                .player_rating_input
                .read(context)
                .value()
                .trim()
                .parse::<f64>()
                && rating.is_finite()
            {
                self.draft.umiguri.player_rating_x100 =
                    (rating * HUNDREDTHS).round().clamp(0.0, highest_player_value::RATING) as u16;
            }
            if let Ok(overpower) = self
                .player_overpower_input
                .read(context)
                .value()
                .trim()
                .parse::<f64>()
                && overpower.is_finite()
            {
                self.draft.umiguri.player_overpower_x100 =
                    (overpower * HUNDREDTHS).round().clamp(0.0, highest_player_value::OVERPOWER) as u32;
            }
            if let Ok(percent) = self
                .player_overpower_percent_input
                .read(context)
                .value()
                .trim()
                .trim_end_matches('%')
                .trim()
                .parse::<f64>()
                && percent.is_finite()
            {
                self.draft.umiguri.player_overpower_percent_x100 =
                    (percent * HUNDREDTHS).round().clamp(0.0, highest_player_value::OVERPOWER_PERCENT) as u16;
            }
            let settings = self.draft.clone();
            self.shell
                .update(context, |shell, context| {
                    shell.apply_preferences(settings, context);
                    context.notify();
                })
                .ok();
        } else {
            let original = self.original_volumes;
            self.shell
                .update(context, |shell, context| {
                    shell.set_volumes_live(original);
                    shell.game.apply_skin(&mut shell.settings);
                    context.notify();
                })
                .ok();
        }
        self.finished = true;
        crate::design::close_dialog(window, context);
    }

    /// Enter confirms, unless a control such as an open select used the key.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            self.finish(false, window, context);
            context.stop_propagation();
            return;
        }
        if event.keystroke.key == "enter" {
            context.stop_propagation();
            self.finish(true, window, context);
        }
    }

    fn browse_chunithm_folder(window: &Window, context: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select CHUNITHM folder (containing App/data)".into()),
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let text = path.to_string_lossy().into_owned();
            this.update_in(context, |this, window, context| {
                this.chunithm_directory_input
                    .update(context, |input, context| input.set_value(text, window, context));
                this.rescan_chunithm_folder(context);
            })
            .ok();
        })
        .detach();
    }

    fn reload_sekai_skin_if_active(&self, directory: &str, context: &App) {
        if self
            .shell
            .upgrade()
            .is_some_and(|shell| shell.read(context).game == super::Game::Sekai)
        {
            crate::sekai::skin::reload(crate::sekai::skin::SekaiSkinMode::GameData, directory);
        }
    }

    fn browse_sekai_folder(window: &Window, context: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select Project SEKAI extracted assets folder".into()),
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let text = path.to_string_lossy().into_owned();
            this.update_in(context, |this, window, context| {
                this.sekai_directory_input
                    .update(context, |input, context| input.set_value(text.clone(), window, context));
                this.draft.sekai_data_directory.clone_from(&text);
                this.reload_sekai_skin_if_active(&text, context);
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    fn reload_sekai_folder(&mut self, context: &mut Context<Self>) {
        let directory = self.sekai_directory_input.read(context).value().trim().to_owned();
        self.draft.sekai_data_directory.clone_from(&directory);
        self.reload_sekai_skin_if_active(&directory, context);
        context.notify();
    }

    fn browse_sekai_package(window: &Window, context: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select Project SEKAI .xapk or .apk".into()),
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let text = path.to_string_lossy().into_owned();
            this.update_in(context, |this, window, context| {
                this.sekai_package_input
                    .update(context, |input, context| input.set_value(text, window, context));
                this.sekai_extract_message = None;
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    fn extract_sekai_package(&mut self, window: &Window, context: &mut Context<Self>) {
        if self.sekai_extracting {
            return;
        }
        let source_text = self.sekai_package_input.read(context).value().trim().to_owned();
        if source_text.is_empty() {
            self.sekai_extract_message = Some(("Select an .xapk or .apk file first.".into(), true));
            context.notify();
            return;
        }
        let source = std::path::PathBuf::from(source_text);
        let configured_directory = self.sekai_directory_input.read(context).value();
        let destination = crate::sekai::skin::effective_data_directory(&configured_directory);
        self.sekai_extracting = true;
        self.sekai_extract_message =
            Some((format!("Extracting to {}...", destination.display()).into(), false));
        context.notify();

        let task = context.background_executor().spawn(async move {
            let result = crate::sekai::skin::extract_xapk(&source, &destination);
            (destination, result)
        });
        context.spawn_in(window, async move |this, context| {
            let (destination, result) = task.await;
            this.update_in(context, |this, window, context| {
                this.sekai_extracting = false;
                match result {
                    Ok((found, total)) => {
                        let destination_text = destination.to_string_lossy().into_owned();
                        this.draft.sekai_data_directory.clone_from(&destination_text);
                        this.sekai_directory_input.update(context, |input, context| {
                            input.set_value(destination_text.clone(), window, context);
                        });
                        this.reload_sekai_skin_if_active(&destination_text, context);
                        this.sekai_extract_message = Some((
                            format!("Extracted {found}/{total} textures to {destination_text}").into(),
                            false,
                        ));
                    }
                    Err(error) => {
                        this.sekai_extract_message = Some((error.into(), true));
                    }
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Left Material 3 Expressive pill navigation rail (no underlines, no divider lines).
    fn render_nav_rail(&self, context: &mut Context<Self>) -> gpui::Stateful<Div> {
        crate::chrome::column()
            .id("pref-tabs")
            .role(gpui::Role::TabList)
            .w(px(NAV_RAIL_WIDTH))
            .flex_shrink_0()
            .gap_1()
            .children(Tab::ORDER.into_iter().map(|tab| {
                let selected = tab == self.tab;
                let ink = if selected {
                    ui().on_accent_container
                } else {
                    ui().text_secondary
                };
                crate::chrome::row()
                    .id(("pref-nav", tab.index()))
                    .role(gpui::Role::Tab)
                    .aria_selected(selected)
                    .aria_label(tab.label())
                    .focusable()
                    .cursor_pointer()
                    .w_full()
                    .h(px(NAV_PILL_HEIGHT))
                    .px_4()
                    .gap_3()
                    .rounded_full()
                    .type_body()
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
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
                            .path(tab.icon().path())
                            .size(px(size::ICON_LG))
                            .flex_none()
                            .text_color(ink),
                    )
                    .child(div().flex_1().truncate().child(tab.label()))
                    .on_click(context.listener(move |this, _, _, context| {
                        this.tab = tab;
                        context.notify();
                    }))
            }))
    }

    /// Emphasized Material 3 Expressive category header at the top of each settings page.
    fn render_page_header(&self) -> Div {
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
                            .path(self.tab.icon().path())
                            .size(px(HEADER_ICON_SIZE))
                            .text_color(ui().on_accent_container),
                    ),
            )
            .child(
                crate::chrome::column()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(div().type_title().child(self.tab.label()))
                    .child(div().type_metadata().child(self.tab.subtitle())),
            )
    }

    /// A switch that flips the setting `toggle` flips.
    fn render_switch(
        id: &'static str,
        checked: bool,
        label: &str,
        toggle: fn(&mut Self),
        context: &mut Context<Self>,
    ) -> Toggle {
        Toggle::switch(id)
            .checked(checked)
            .accessibility_label(field_label(label))
            .on_click(context.listener(move |this, _: &bool, _, context| {
                toggle(this);
                context.notify();
            }))
    }

    /// A setting with a switch on the right.
    fn switch_row(
        id: &'static str,
        checked: bool,
        label: &'static str,
        description: Option<&'static str>,
        toggle: fn(&mut Self),
        context: &mut Context<Self>,
    ) -> Div {
        setting_row(
            label,
            description,
            Self::render_switch(id, checked, label, toggle, context),
        )
    }

    /// A small square button showing `icon`.
    fn icon_button(id: impl Into<gpui::ElementId>, icon: IconName) -> Button {
        Button::new(id).ghost().xsmall().icon(icon)
    }

    fn render_volume_row(
        &self,
        kind: VolumeKind,
        label: &'static str,
        context: &mut Context<Self>,
    ) -> Div {
        let step = |suffix: &'static str, icon: IconName, delta: i32, context: &mut Context<Self>| {
            Self::icon_button(
                SharedString::from(format!("pref-vol-{suffix}-{}", kind as usize)),
                icon,
            )
            .on_click(context.listener(move |this, _, _, context| this.step_volume(kind, delta, context)))
        };
        crate::chrome::row()
            .w_full()
            .min_h(px(size::FIELD))
            .gap_2()
            .child(
                div()
                    .w(px(VOLUME_LABEL_WIDTH))
                    .flex_shrink_0()
                    .type_body()
                    .child(field_label(label)),
            )
            .child(step("dec", IconName::Minus, -1, context))
            .child(div().flex_1().min_w_0().px_1().child(Slider::new(
                ("volume", kind as usize),
                field_label(label),
                VOLUME_RANGE,
                self.volume(kind),
                context.listener(move |this, value: &i32, _, context| {
                    if *value != this.volume(kind) {
                        this.set_volume(kind, *value, context);
                        context.notify();
                    }
                }),
            )))
            .child(step("inc", IconName::Plus, 1, context))
            .child(value_pill(self.volume(kind).to_string()))
    }

    fn render_play_tab(&self, context: &mut Context<Self>) -> Div {
        crate::chrome::column()
            .gap_6()
            .child(
                section(i18n::dialog(dialog_id::PREFERENCE_PLAY, "Volume"))
                    .child(self.render_volume_row(VolumeKind::Bgm, i18n::dialog(dialog_id::PREFERENCE_PLAY, "&BGM:"), context))
                    .child(self.render_volume_row(VolumeKind::Note, i18n::dialog(dialog_id::PREFERENCE_PLAY, "&Note SE:"), context))
                    .child(self.render_volume_row(VolumeKind::Metronome, i18n::dialog(dialog_id::PREFERENCE_PLAY, "&Metronome:"), context)),
            )
            .child(
                section(i18n::ui("Performance", "パフォーマンス"))
                    .child(Self::switch_row(
                        "pref-hiperf",
                        self.draft.play_high_performance,
                        i18n::dialog(dialog_id::PREFERENCE_PLAY, "&Prioritize SE playback over rendering"),
                        Some(i18n::dialog(
                            dialog_id::PREFERENCE_PLAY,
                            "When it's enabled, refresh rate will be 30 times per sec during playing.",
                        )),
                        |this| this.draft.play_high_performance = !this.draft.play_high_performance,
                        context,
                    ))
                    .child(Self::switch_row(
                        "pref-hires",
                        self.draft.play_high_resolution_timer,
                        i18n::dialog(dialog_id::PREFERENCE_PLAY, "Try using &high precision timer [Require restart]"),
                        None,
                        |this| this.draft.play_high_resolution_timer = !this.draft.play_high_resolution_timer,
                        context,
                    )),
            )
    }

    fn render_general_tab(&self, context: &mut Context<Self>) -> Div {
        crate::chrome::column()
            .gap_6()
            .child(
                section(i18n::ui("Files", "ファイル"))
                    .child(setting_row(
                        i18n::dialog(dialog_id::PREFERENCE_GENERAL, "Show the number of &recent files:"),
                        None,
                        Input::new(&self.mru_input).w(px(NUMBER_WIDTH)).tabular(),
                    ))
                    .child(setting_row(
                        i18n::dialog(dialog_id::PREFERENCE_GENERAL, "&Convert to UMIGURI NEXT format:"),
                        None,
                        div()
                            .w(px(VALUE_WIDTH))
                            .child(Select::new(&self.convert_select, context)),
                    ))
                    .child(Self::switch_row(
                        "pref-pretty",
                        self.draft.pretty_ugc,
                        i18n::dialog(dialog_id::PREFERENCE_GENERAL, "&Export human readable chart"),
                        None,
                        |this| this.draft.pretty_ugc = !this.draft.pretty_ugc,
                        context,
                    )),
            )
            .child(
                section(i18n::ui("Editor", "エディタ"))
                    .child(setting_row(
                        i18n::dialog(dialog_id::PREFERENCE_GENERAL, "&Default chart designer name:"),
                        None,
                        Input::new(&self.designer_input).w(px(NAME_WIDTH)),
                    ))
                    .child(Self::switch_row(
                        "pref-ghost",
                        self.draft.ghost_note,
                        i18n::dialog(dialog_id::PREFERENCE_GENERAL, "Show a &ghost object where you will put notes"),
                        None,
                        |this| this.draft.ghost_note = !this.draft.ghost_note,
                        context,
                    ))
                    .child(Self::switch_row(
                        "pref-aa",
                        self.draft.enable_antialias,
                        i18n::dialog(
                            dialog_id::PREFERENCE_GENERAL,
                            "High quality rendering using &antialiasing [Require restart]",
                        ),
                        None,
                        |this| this.draft.enable_antialias = !this.draft.enable_antialias,
                        context,
                    ))
                    .child(Self::switch_row(
                        "pref-fixed",
                        self.draft.force_fixed_judgment,
                        i18n::dialog(dialog_id::PREFERENCE_GENERAL, "&Force fixed judgement system"),
                        None,
                        |this| this.draft.force_fixed_judgment = !this.draft.force_fixed_judgment,
                        context,
                    )),
            )
    }

    /// A UMIGURI / CHUNITHM value stepped by `-` and `+` buttons inside a tonal pill capsule.
    fn step_row(
        id: &'static str,
        label: &'static str,
        value: String,
        decrease: fn(&mut PlaySettings),
        increment: fn(&mut PlaySettings),
        context: &mut Context<Self>,
    ) -> Div {
        let button = |suffix: usize,
                      icon: IconName,
                      action: fn(&mut PlaySettings),
                      context: &mut Context<Self>| {
            Self::icon_button((id, suffix), icon).on_click(context.listener(move |this, _, _, context| {
                action(&mut this.draft.umiguri);
                context.notify();
            }))
        };
        let control = crate::chrome::row()
            .w(px(VALUE_WIDTH))
            .h(px(size::FIELD))
            .px_1()
            .rounded_full()
            .bg(ui().interactive)
            .border_1()
            .border_color(ui().border)
            .justify_between()
            .child(button(0, IconName::Minus, decrease, context))
            .child(div().type_body().font_weight(FontWeight::MEDIUM).tabular().child(value))
            .child(button(1, IconName::Plus, increment, context));
        setting_row(label, None, control)
    }

    /// A CHUNITHM integer setting rendered with a Material 3 Expressive slider and value pill.
    fn slider_row(
        id: &'static str,
        label: &'static str,
        range: (u8, u8),
        value: u8,
        set: fn(&mut PlaySettings, u8),
        context: &mut Context<Self>,
    ) -> Div {
        let min = i32::from(range.0);
        let max = i32::from(range.1);
        let current = i32::from(value);
        let title = field_label(label);
        crate::chrome::row()
            .w_full()
            .min_h(px(size::FIELD))
            .gap_3()
            .child(
                div()
                    .w(px(VOLUME_LABEL_WIDTH))
                    .flex_shrink_0()
                    .type_body()
                    .child(title.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px_1()
                    .child(Slider::new(
                        id,
                        title,
                        (min, max),
                        current,
                        context.listener(move |this, next: &i32, _, context| {
                            let clamped = (*next).clamp(min, max) as u8;
                            set(&mut this.draft.umiguri, clamped);
                            context.notify();
                        }),
                    )),
            )
            .child(value_pill(value.to_string()))
    }

    /// The UMIGURI list option at `index` of [`umiguri_choices`] as a select row.
    fn choice_row(&self, index: usize, width: f32, context: &App) -> Option<Div> {
        let (choice, select) = self.choice_selects.get(index)?;
        Some(setting_row(
            choice.label,
            None,
            div()
                .w(px(width))
                .child(Select::new(select, context).id(choice.id).menu_min_w(px(width))),
        ))
    }

    fn catalog_row(id: &'static str, label: &'static str, select: &CatalogSelect, context: &App) -> Div {
        setting_row(
            label,
            None,
            div()
                .w(px(NAME_WIDTH))
                .child(Select::new(select, context).id(id).menu_min_w(px(NAME_WIDTH))),
        )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "lays out every CHUNITHM preference row"
    )]
    fn render_chunithm_tab(&self, context: &mut Context<Self>) -> Div {
        let u = &self.draft.umiguri;
        let format_timing = |v: i16| format!("{:+.1}f", f32::from(v) / TIMING_HUNDREDTHS);

        let configured_directory = self.chunithm_directory_input.read(context).value();
        let status_label = match self.catalog.as_deref() {
            Some(_) => quiet_status(true, "Loaded"),
            None if configured_directory.trim().is_empty() => quiet_status(false, "Folder not set"),
            None => quiet_status(false, "App/data not found"),
        };
        let catalog_grid = self.catalog.as_deref().map(|catalog| {
            crate::chrome::column()
                .w_full()
                .gap_2()
                .child(
                    crate::chrome::row()
                        .w_full()
                        .gap_2()
                        .child(stat_cell(catalog.stages.len(), "Stages"))
                        .child(stat_cell(catalog.frames.len(), "Frames"))
                        .child(stat_cell(catalog.nameplates.len(), "Nameplates")),
                )
                .child(
                    crate::chrome::row()
                        .w_full()
                        .gap_2()
                        .child(stat_cell(catalog.trophies.len(), "Trophies"))
                        .child(stat_cell(catalog.characters.len(), "Characters"))
                        .child(stat_cell(catalog.skills.len(), "Skills")),
                )
        });

        let browse_button = Button::new("umi-chu-browse")
            .action()
            .icon(IconName::FolderOpen)
            .label("Browse")
            .on_click(context.listener(|_, _, window, context| {
                Self::browse_chunithm_folder(window, context);
            }));

        let rescan_button = Button::new("umi-chu-rescan")
            .action()
            .icon(IconName::RotateCw)
            .label("Rescan")
            .on_click(context.listener(|this, _, _, context| {
                this.rescan_chunithm_folder(context);
            }));

        let assets_section = section("Game Data & Assets")
            .child(
                crate::chrome::column()
                    .w_full()
                    .gap_3()
                    .child(
                        crate::chrome::row()
                            .w_full()
                            .justify_between()
                            .items_start()
                            .gap_3()
                            .child(
                                crate::chrome::column()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(div().type_body().child("CHUNITHM Data Folder"))
                                    .child(div().type_metadata().child(
                                        "Used in Chunithm mode for stages, HUD, art, and audio. UMIGURI mode stays on the built-in skin.",
                                    )),
                            )
                            .child(status_label),
                    )
                    .child(
                        crate::chrome::row()
                            .w_full()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(Input::new(&self.chunithm_directory_input)),
                            )
                            .child(browse_button)
                            .child(rescan_button),
                    ),
            )
            .children(catalog_grid);

        let chunithm_scene = section("CHUNITHM Scene & Profile")
            .child(setting_row(
                "Filter Catalog:",
                Some("Filter stages, nameplates, trophies, and characters by name or ID."),
                div().w(px(NAME_WIDTH)).child(Input::new(&self.catalog_filter_input)),
            ))
            .child(Self::catalog_row("umi-scene-stage", "Stage:", &self.stage_select, context))
            .child(Self::catalog_row("umi-scene-frame", "HUD Art Version:", &self.frame_select, context))
            .child(Self::catalog_row("umi-scene-plate", "Nameplate:", &self.nameplate_select, context))
            .child(Self::catalog_row("umi-scene-wall", "Field Wall Art:", &self.field_wall_select, context))
            .child(Self::catalog_row("umi-scene-trophy1", "Trophy (Primary):", &self.trophy1_select, context))
            .child(Self::catalog_row("umi-scene-trophy2", "Trophy (Secondary):", &self.trophy2_select, context))
            .child(Self::catalog_row("umi-scene-chara", "Character:", &self.character_select, context))
            .child(Self::catalog_row("umi-scene-skill", "Skill:", &self.skill_select, context))
            .child(Self::catalog_row("umi-av-wear", "Avatar Wear:", &self.avatar_selects[0], context))
            .child(Self::catalog_row("umi-av-head", "Avatar Head:", &self.avatar_selects[1], context))
            .child(Self::catalog_row("umi-av-face", "Avatar Face:", &self.avatar_selects[2], context))
            .child(Self::catalog_row("umi-av-skin", "Avatar Skin:", &self.avatar_selects[3], context))
            .child(Self::catalog_row("umi-av-item", "Avatar Item:", &self.avatar_selects[4], context))
            .child(Self::catalog_row("umi-av-front", "Avatar Front:", &self.avatar_selects[5], context))
            .child(Self::catalog_row("umi-av-back", "Avatar Back:", &self.avatar_selects[6], context))
            .child(setting_row(
                "Gauge Rule Set:",
                Some("Easy (2-block), Normal (3-block), or Hard (4-block / 12 max)."),
                segmented_group(
                    "umi-scene-gauge",
                    &[
                        ("Easy", gauge_set::EASY),
                        ("Normal", gauge_set::NORMAL),
                        ("Hard", gauge_set::HARD),
                    ],
                    match u.gauge_set_id {
                        gauge_set::EASY => gauge_set::EASY,
                        gauge_set::HARD => gauge_set::HARD,
                        _ => gauge_set::NORMAL,
                    },
                    |s, value| s.gauge_set_id = value,
                    context,
                ),
            ))
            .child(setting_row(
                "Result Screen Page:",
                Some("Initial tab shown on the post-song result overlay."),
                segmented_group(
                    "umi-scene-res-page",
                    &[("Score", 0u8), ("Details", 1u8), ("Map", 2u8)],
                    u.result_page.min(2),
                    |s, value| s.result_page = value,
                    context,
                ),
            ))
            .child(Self::switch_row(
                "umi-scene-extap-off",
                u.extap_effect_off,
                "ExTAP Effect OFF",
                Some("Use no-effect ExTAP models (ntt_extap_noeff) and disable ExTAP background bursts."),
                |this| this.draft.umiguri.extap_effect_off = !this.draft.umiguri.extap_effect_off,
                context,
            ))
            .child(Self::switch_row(
                "umi-scene-small-cnt",
                u.small_field_counter,
                "Compact Playfield Counters",
                Some("Use small on-field combo/score/border counters (chu_count_*_s.afb)."),
                |this| this.draft.umiguri.small_field_counter = !this.draft.umiguri.small_field_counter,
                context,
            ))
            .child(Self::switch_row(
                "umi-scene-bga",
                u.bga_movie_enabled,
                "Intro Movie as Stage Backdrop (Non-Arcade)",
                Some("Override the 3D stage during gameplay with a song's pre-song intro movie (A000/movie/*.enc). Off by default to match the arcade."),
                |this| this.draft.umiguri.bga_movie_enabled = !this.draft.umiguri.bga_movie_enabled,
                context,
            ))
            .child(Self::switch_row(
                "umi-scene-skip-entry",
                u.skip_entry_animation,
                "Skip Entry Animation",
                Some("Skip the pre-chart skill cut-in and ARE YOU READY? intro and start immediately."),
                |this| this.draft.umiguri.skip_entry_animation = !this.draft.umiguri.skip_entry_animation,
                context,
            ))
            .child(Self::switch_row(
                "umi-scene-vfx",
                u.acroarts_effect_enabled,
                "CHUNITHM Hit & Hold Animations",
                Some("Render authentic per-note CHUNITHM hit explosions, flick sweeps, and hold auras."),
                |this| this.draft.umiguri.acroarts_effect_enabled = !this.draft.umiguri.acroarts_effect_enabled,
                context,
            ))
            .child(Self::switch_row(
                "umi-scene-avatar",
                u.show_avatar,
                "Penguin Avatar",
                Some("Show the CHUNITHM Penguin Avatar layer in the gameplay HUD."),
                |this| this.draft.umiguri.show_avatar = !this.draft.umiguri.show_avatar,
                context,
            ))
            .child(Self::switch_row(
                "umi-scene-result",
                u.show_result_overlay,
                "Post-Song Result Overlay",
                Some("Show rank (SSS+..D), AJ/FC badge, and judgment breakdown when playback finishes."),
                |this| this.draft.umiguri.show_result_overlay = !this.draft.umiguri.show_result_overlay,
                context,
            ))
            .child(setting_row("Team Name:", None, div().w(px(NAME_WIDTH)).child(Input::new(&self.team_input))))
            .child(setting_row(
                "Player Name:",
                None,
                div().w(px(NAME_WIDTH)).child(Input::new(&self.player_name_input)),
            ))
            .child(setting_row(
                "Player Level:",
                None,
                div().w(px(PLAYER_VALUE_WIDTH)).child(Input::new(&self.player_level_input)),
            ))
            .child(setting_row(
                "Player Rating:",
                None,
                div().w(px(PLAYER_VALUE_WIDTH)).child(Input::new(&self.player_rating_input)),
            ))
            .child(setting_row(
                "Over Power:",
                Some("Value and completion percentage shown on the result screen."),
                crate::chrome::row()
                    .gap_2()
                    .child(div().w(px(OVERPOWER_WIDTH)).child(Input::new(&self.player_overpower_input)))
                    .child(div().type_metadata().child("("))
                    .child(div().w(px(OVERPOWER_PERCENT_WIDTH)).child(Input::new(&self.player_overpower_percent_input)))
                    .child(div().type_metadata().child("% )")),
            ));

        let gameplay = section("Gameplay & Timing")
            .child(setting_row(
                "Frame Rate:",
                None,
                segmented_group(
                    "umi-pref-fps",
                    &[
                        ("60 FPS", ChunithmFps::Fps60),
                        ("120 FPS", ChunithmFps::Fps120),
                    ],
                    u.chunithm_fps,
                    |s, value| s.chunithm_fps = value,
                    context,
                ),
            ))
            .child(Self::step_row(
                "umi-pref-spd",
                "Note Speed:",
                u.scroll_speed_label(),
                |s| chunithm_gameplay::step_scroll_speed(s, -1),
                |s| chunithm_gameplay::step_scroll_speed(s, 1),
                context,
            ))
            .child(Self::switch_row(
                "umi-pref-mir",
                u.mirror,
                "Mirror",
                None,
                |this| this.draft.umiguri.mirror = !this.draft.umiguri.mirror,
                context,
            ))
            .child(Self::switch_row(
                "umi-pref-auto",
                u.auto_play,
                "Auto-Play",
                None,
                |this| this.draft.umiguri.auto_play = !this.draft.umiguri.auto_play,
                context,
            ))
            .child(Self::step_row(
                "umi-pref-ta",
                "Timing A (Visual):",
                format_timing(u.judgment_timing_a),
                |s| s.judgment_timing_a = (s.judgment_timing_a - TIMING_OFFSET_STEP).max(TIMING_OFFSET_MIN),
                |s| s.judgment_timing_a = (s.judgment_timing_a + TIMING_OFFSET_STEP).min(TIMING_OFFSET_MAX),
                context,
            ))
            .child(Self::step_row(
                "umi-pref-tb",
                "Timing B (Judge):",
                format_timing(u.judgment_timing_b),
                |s| s.judgment_timing_b = (s.judgment_timing_b - TIMING_OFFSET_STEP).max(TIMING_OFFSET_MIN),
                |s| s.judgment_timing_b = (s.judgment_timing_b + TIMING_OFFSET_STEP).min(TIMING_OFFSET_MAX),
                context,
            ))
            .child(Self::step_row(
                "umi-pref-tair",
                "Timing Air:",
                format_timing(u.judgment_timing_air),
                |s| s.judgment_timing_air = (s.judgment_timing_air - TIMING_OFFSET_STEP).max(TIMING_OFFSET_MIN),
                |s| s.judgment_timing_air = (s.judgment_timing_air + TIMING_OFFSET_STEP).min(TIMING_OFFSET_MAX),
                context,
            ));

        let field = section("Field & Display")
            .child(Self::slider_row(
                "umi-pref-wall",
                "Field Wall:",
                (0, HIGHEST_FIELD_WALL),
                u.field_wall,
                |s, v| s.field_wall = v,
                context,
            ))
            .child(Self::slider_row(
                "umi-pref-bright",
                "Field Brightness:",
                (0, HIGHEST_FIELD_BRIGHTNESS),
                u.field_color,
                |s, v| s.field_color = v,
                context,
            ))
            .children((0..choice_index::FIELD_END).filter_map(|index| self.choice_row(index, VALUE_WIDTH, context)));

        let judge = section("Judge Display")
            .children((choice_index::JUDGE_DISPLAY_START..choice_index::JUDGE_DISPLAY_END).filter_map(|index| self.choice_row(index, VALUE_WIDTH, context)));

        let volumes = section("SE Volumes (0..10)")
            .child(Self::switch_row(
                "umi-vol-pc-balance",
                u.pc_sound_effect_balance,
                "Balanced SE Levels",
                Some("Even out the CHUNITHM sounds by perceived loudness for desktop headphones and speakers. Off plays the arcade headphone mix unchanged."),
                |this| this.draft.umiguri.pc_sound_effect_balance = !this.draft.umiguri.pc_sound_effect_balance,
                context,
            ))
            .child(Self::slider_row(
                "umi-vol-guide",
                "Guide SE:",
                (0, HIGHEST_VOLUME),
                u.volume_guide,
                |s, v| s.volume_guide = v,
                context,
            ))
            .child(Self::slider_row(
                "umi-vol-tap",
                "Tap SE:",
                (0, HIGHEST_VOLUME),
                u.volume_tap,
                |s, v| s.volume_tap = v,
                context,
            ))
            .child(Self::slider_row(
                "umi-vol-extap",
                "ExTap SE:",
                (0, HIGHEST_VOLUME),
                u.volume_extap,
                |s, v| s.volume_extap = v,
                context,
            ))
            .child(Self::slider_row(
                "umi-vol-slide",
                "Slide SE:",
                (0, HIGHEST_VOLUME),
                u.volume_slide,
                |s, v| s.volume_slide = v,
                context,
            ))
            .child(Self::slider_row(
                "umi-vol-air",
                "Air SE:",
                (0, HIGHEST_VOLUME),
                u.volume_air,
                |s, v| s.volume_air = v,
                context,
            ))
            .child(Self::slider_row(
                "umi-vol-flick",
                "Flick SE:",
                (0, HIGHEST_VOLUME),
                u.volume_flick,
                |s, v| s.volume_flick = v,
                context,
            ))
            .child(Self::slider_row(
                "umi-vol-skill",
                "Skill SE:",
                (0, HIGHEST_VOLUME),
                u.volume_skill,
                |s, v| s.volume_skill = v,
                context,
            ))
            .child(setting_row(
                "Tap SE Type:",
                Some("CHUNITHM Options_Tap_Inst instrument selector (A..J)."),
                crate::chrome::row()
                    .w(px(VALUE_WIDTH))
                    .h(px(size::FIELD))
                    .px_1()
                    .rounded_full()
                    .bg(ui().interactive)
                    .border_1()
                    .border_color(ui().border)
                    .justify_between()
                    .child(Self::icon_button(("umi-tap-se-kind", 0usize), IconName::Minus).on_click(
                        context.listener(|this, _, _, context| {
                            let next = (this.draft.umiguri.tap_sound_effect_kind + tap_sound_kind::BACK) % tap_sound_kind::COUNT;
                            this.draft.umiguri.tap_sound_effect_kind = next;
                            let volume_tap = this.draft.umiguri.volume_tap;
                            this.shell.update(context, |shell, _| shell.preview_chunithm_tap_sound(next, volume_tap)).ok();
                            context.notify();
                        }),
                    ))
                    .child(div().type_body().font_weight(FontWeight::MEDIUM).child(u.tap_sound_effect_label()))
                    .child(Self::icon_button(("umi-tap-se-kind", 1usize), IconName::Plus).on_click(
                        context.listener(|this, _, _, context| {
                            let next = (this.draft.umiguri.tap_sound_effect_kind + 1) % tap_sound_kind::COUNT;
                            this.draft.umiguri.tap_sound_effect_kind = next;
                            let volume_tap = this.draft.umiguri.volume_tap;
                            this.shell.update(context, |shell, _| shell.preview_chunithm_tap_sound(next, volume_tap)).ok();
                            context.notify();
                        }),
                    )),
            ));

        crate::chrome::column()
            .gap_6()
            .child(assets_section)
            .child(chunithm_scene)
            .child(gameplay)
            .child(field)
            .child(judge)
            .child(volumes)
            .child(self.render_keymap(context))
    }

    /// The 38-key keymap: the whole map in one field, Reset, and why OK will keep the old map
    /// while the field does not hold exactly [`chunithm_gameplay::TOTAL_SENSORS`] keys.
    fn render_keymap(&self, context: &mut Context<Self>) -> Section {
        let keys = self.keymap_input.read(context).value().trim().chars().count();
        let reset_keymap = Button::new("umi-pref-km-reset")
            .action()
            .label(i18n::ui("Reset", "リセット"))
            .on_click(context.listener(|this, _, window, context| {
                this.keymap_input.update(context, |input, context| {
                    input.set_value(lumina_play_settings::DEFAULT_KEYMAP, window, context);
                });
                lumina_play_settings::DEFAULT_KEYMAP.clone_into(&mut this.draft.umiguri.keymap);
                context.notify();
            }));
        let error = (keys != chunithm_gameplay::TOTAL_SENSORS).then(|| match i18n::language() {
            Language::English => {
                format!("The keymap needs {} keys ({keys} now); OK keeps the current one.", chunithm_gameplay::TOTAL_SENSORS)
            }
            Language::Japanese => {
                format!(
                    "キーマップには{}キーが必要です（現在{keys}）。OKでは現在のキーマップを保持します。",
                    chunithm_gameplay::TOTAL_SENSORS
                )
            }
        });
        section("38-Key Keymap").child(
            crate::chrome::column()
                .gap_2()
                .child(
                    crate::chrome::row()
                        .w_full()
                        .gap_2()
                        .child(Input::new(&self.keymap_input).flex_1().type_mono())
                        .child(reset_keymap),
                )
                .children(error.map(crate::design::field_error)),
        )
    }

    fn render_sekai_tab(&self, context: &mut Context<Self>) -> Div {
        let configured_directory = self.sekai_directory_input.read(context).value();
        let default_directory = crate::sekai::skin::default_data_directory();
        let (found, total) = crate::sekai::skin::scan_directory(&configured_directory);
        let status = if found > 0 {
            quiet_status(true, format!("{found}/{total} textures ready"))
        } else if configured_directory.trim().is_empty() {
            quiet_status(false, "No extracted assets yet")
        } else {
            quiet_status(false, "Textures not found")
        };

        let browse_folder_button = Button::new("sekai-assets-browse")
            .action()
            .icon(IconName::FolderOpen)
            .label("Browse")
            .disabled(self.sekai_extracting)
            .on_click(context.listener(|_, _, window, context| {
                Self::browse_sekai_folder(window, context);
            }));

        let reload_button = Button::new("sekai-assets-reload")
            .action()
            .icon(IconName::RotateCw)
            .label("Reload")
            .disabled(self.sekai_extracting)
            .on_click(context.listener(|this, _, _, context| {
                this.reload_sekai_folder(context);
            }));

        let browse_package_button = Button::new("sekai-pkg-browse")
            .action()
            .icon(IconName::FolderOpen)
            .label("Browse")
            .disabled(self.sekai_extracting)
            .on_click(context.listener(|_, _, window, context| {
                Self::browse_sekai_package(window, context);
            }));

        let extract_button = Button::new("sekai-pkg-extract")
            .primary()
            .action()
            .icon(IconName::DownloadSimple)
            .label(if self.sekai_extracting {
                "Extracting..."
            } else {
                "Extract"
            })
            .disabled(self.sekai_extracting)
            .on_click(context.listener(|this, _, window, context| {
                this.extract_sekai_package(window, context);
            }));

        let default_hint = configured_directory.trim().is_empty().then(|| {
            div()
                .type_metadata()
                .child(format!("Default folder: {}", default_directory.display()))
        });

        let extract_feedback = self.sekai_extract_message.as_ref().map(|(message, is_error)| {
            if *is_error {
                crate::design::field_error(message.clone()).into_any_element()
            } else {
                div().type_metadata().child(message.clone()).into_any_element()
            }
        });

        crate::chrome::column().gap_6().child(
            section("Game Data & Assets")
                .child(
                    crate::chrome::column()
                        .w_full()
                        .gap_3()
                        .child(
                            crate::chrome::row()
                                .w_full()
                                .justify_between()
                                .items_start()
                                .gap_3()
                                .child(
                                    crate::chrome::column()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_0p5()
                                        .child(div().type_body().child("Project SEKAI Assets Folder"))
                                        .child(div().type_metadata().child(
                                            "Used in Project Sekai mode for playfield textures and HUD. Sonolus mode stays on the built-in skin.",
                                        )),
                                )
                                .child(status),
                        )
                        .child(
                            crate::chrome::row()
                                .w_full()
                                .gap_2()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(Input::new(&self.sekai_directory_input).type_mono()),
                                )
                                .child(browse_folder_button)
                                .child(reload_button),
                        )
                        .children(default_hint),
                )
                .child(
                    crate::chrome::column()
                        .w_full()
                        .gap_3()
                        .child(
                            crate::chrome::column()
                                .w_full()
                                .gap_0p5()
                                .child(div().type_body().child("Extract from Game Package (.xapk / .apk)"))
                                .child(div().type_metadata().child(
                                    "Select the official Project SEKAI .xapk or .apk and click Extract to unpack textures into the folder above.",
                                )),
                        )
                        .child(
                            crate::chrome::row()
                                .w_full()
                                .gap_2()
                                .child(div().flex_1().min_w_0().child(Input::new(&self.sekai_package_input)))
                                .child(browse_package_button)
                                .child(extract_button),
                        )
                        .children(extract_feedback),
                ),
        )
    }

    /// The running version with the button that checks for, installs or restarts into a newer
    /// release, and the link to every release's notes.
    fn render_updates_tab(&self, context: &mut Context<Self>) -> Div {
        let english = matches!(i18n::language(), Language::English);
        let check: SharedString = i18n::ui("Check for updates", "アップデートを確認").into();
        let (status, label, enabled): (SharedString, SharedString, bool) = if update::is_development(
        ) {
            (
                i18n::ui(
                    "Updates are disabled in development builds.",
                    "開発ビルドではアップデートは無効です。",
                )
                .into(),
                check,
                false,
            )
        } else {
            let Some(shell) = self.shell.upgrade() else {
                return crate::chrome::column();
            };
            let state = &shell.read(context).update;
            match state {
                Update::Idle => (
                    i18n::ui(
                        "Lumina looks for updates as it starts.",
                        "Lumina は起動時にアップデートを確認します。",
                    )
                    .into(),
                    check,
                    true,
                ),
                Update::Checking => (
                    i18n::ui("Checking for updates…", "アップデートを確認中…").into(),
                    i18n::ui("Checking…", "確認中…").into(),
                    false,
                ),
                Update::UpToDate => (
                    i18n::ui("Lumina is up to date.", "Lumina は最新です。").into(),
                    check,
                    true,
                ),
                Update::Failed(message) => (message.clone(), check, true),
                Update::Available(release) => (
                    if english {
                        format!("Lumina {} is available.", release.version)
                    } else {
                        format!("Lumina {} が利用できます。", release.version)
                    }
                    .into(),
                    i18n::ui("Download and install", "ダウンロードしてインストール").into(),
                    true,
                ),
                Update::Installing(_) => {
                    let percent = state.progress().unwrap_or(0);
                    (
                        i18n::ui(
                            "Downloading the update; Lumina restarts once it is installed.",
                            "アップデートをダウンロード中です。インストール後に Lumina が再起動します。",
                        )
                        .into(),
                        if english {
                            format!("Downloading {percent}%")
                        } else {
                            format!("ダウンロード中 {percent}%")
                        }
                        .into(),
                        false,
                    )
                }
                Update::Installed(_) => (
                    i18n::ui(
                        "The update is installed.",
                        "アップデートはインストールされました。",
                    )
                    .into(),
                    i18n::ui("Restart to update", "再起動して更新").into(),
                    true,
                ),
            }
        };
        let version: SharedString = if update::is_development() {
            i18n::ui("Development build", "開発ビルド").into()
        } else {
            format!("Lumina {}", update::VERSION).into()
        };
        let action = Button::new("pref-update-action")
            .primary()
            .icon(IconName::DownloadSimple)
            .label(label)
            .disabled(!enabled)
            .on_click(context.listener(|this, _, window, context| {
                this.shell
                    .update(context, |shell, context| shell.run_update_action(window, context))
                    .ok();
            }));
        let (channel, busy) = self
            .shell
            .upgrade()
            .map_or((update::channel(), false), |entity| {
                let shell = entity.read(context);
                (
                    shell.update_channel,
                    matches!(shell.update, Update::Installing(_) | Update::Installed(_)),
                )
            });
        let channel_row = labeled_row(
            i18n::ui("Update channel", "アップデートチャンネル").into(),
            Some(channel_description(channel).into()),
            div().w(px(VALUE_WIDTH)).child(
                Select::new(&self.channel_select, context)
                    .id("pref-update-channel")
                    .disabled(busy),
            ),
        );
        let notes = Button::new("pref-release-notes")
            .icon(IconName::ExternalLink)
            .label(i18n::ui("Open", "開く"))
            .on_click(|_, _, context| context.open_url(update::RELEASES));
        crate::chrome::column().gap_6().child(
            section(i18n::ui("Updates", "アップデート"))
                .child(labeled_row(version, Some(status), action))
                .child(channel_row)
                .child(labeled_row(
                    i18n::ui("Release notes", "リリースノート").into(),
                    Some(
                        i18n::ui(
                            "Every version and what changed in it",
                            "各バージョンと変更点",
                        )
                        .into(),
                    ),
                    notes,
                )),
        )
    }

    fn render_footer(context: &mut Context<Self>) -> gpui::Div {
        crate::chrome::footer()
            .flex_shrink_0()
            .pt_4()
            .child(
                Button::new("pref-cancel")
                    .action()
                    .label(i18n::dialog(dialog_id::SCALE_TIME, "Cancel"))
                    .on_click(context.listener(|this, _, window, context| this.finish(false, window, context))),
            )
            .child(
                Button::new("pref-ok")
                    .primary()
                    .action()
                    .label(i18n::string(OK_LABEL))
                    .on_click(context.listener(|this, _, window, context| this.finish(true, window, context))),
            )
    }
}

impl Focusable for PreferenceDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PreferenceDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let content: AnyElement = match self.tab {
            Tab::Play => self.render_play_tab(context).into_any_element(),
            Tab::General => self.render_general_tab(context).into_any_element(),
            Tab::Chunithm => self.render_chunithm_tab(context).into_any_element(),
            Tab::ProjectSekai => self.render_sekai_tab(context).into_any_element(),
            Tab::Updates => self.render_updates_tab(context).into_any_element(),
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
            .child(crate::scroll_frame::ScrollFrame::new(
                "pref-body-scroll",
                crate::chrome::column()
                    .id("pref-body")
                    .flex_1()
                    .min_h_0()
                    .p_5()
                    .pr(px(size::DIALOG_PADDING))
                    .gap_5()
                    .child(self.render_page_header())
                    .child(content),
            ));
        crate::chrome::column()
            .id("preference-dialog")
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
            .child(Self::render_footer(context))
    }
}

impl Shell {
    /// Tools > Preference (32904): opens the General / Play / UMIGURI preferences dialog over
    /// `window`.
    pub(super) fn open_preference_dialog(
        &mut self,
        play_tab: bool,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.open_preference_tab(if play_tab { Tab::Play } else { Tab::General }, window, context);
    }

    /// Opens the Preferences dialog directly on the CHUNITHM settings tab.
    pub(super) fn open_umiguri_preferences(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.open_preference_tab(Tab::Chunithm, window, context);
    }

    /// Opens the Preferences dialog directly on the Project SEKAI settings tab.
    pub(super) fn open_sekai_preferences(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.open_preference_tab(Tab::ProjectSekai, window, context);
    }

    fn open_preference_tab(&mut self, tab: Tab, window: &mut Window, context: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let settings = self.settings.clone();
        let update_channel = self.update_channel;
        let shell = context.entity().downgrade();
        self.open_dialog(
            crate::design::DialogSpecification::panel(title(), size::DIALOG_SETTINGS),
            window,
            context,
            |window, context| {
                context.new(|context| PreferenceDialog::new(shell, settings, update_channel, tab, window, context))
            },
        );
    }

    /// Updates all three volume channels live (for Preferences preview or revert).
    pub(super) fn set_volumes_live(&mut self, (bgm, note, met): (i32, i32, i32)) {
        self.settings.play_volume_bgm = volume_position(bgm);
        self.settings.play_volume_note = volume_position(note);
        self.settings.play_volume_met = volume_position(met);
        self.apply_volumes();
    }

    /// Commits edited preferences, persists them to `config.ini`, and updates live playback volumes.
    pub(super) fn apply_preferences(&mut self, settings: Settings, context: &mut Context<Self>) {
        self.settings = settings;
        self.game.reload_skin(&mut self.settings);
        self.apply_volumes();
        self.ensure_chunithm_sounds(context);
        self.save_settings();
    }
}

#[cfg(test)]
mod tests {
    use super::{Tab, commit_fields, cycle_labels, cycle_value, field_label, umiguri_choices};
    use crate::settings::Settings;
    use lumina_play_settings::{JudgeDetail, PlaySettings};

    #[test]
    fn the_tab_bar_lists_general_play_chunithm_sekai_and_updates() {
        assert_eq!(Tab::ORDER.map(Tab::index), [0, 1, 2, 3, 4]);
        assert_eq!(Tab::Play.index(), 1);
        assert_eq!(Tab::Chunithm.index(), 2);
        assert_eq!(Tab::ProjectSekai.index(), 3);
    }

    #[test]
    fn labels_drop_the_mnemonic_and_the_colon() {
        assert_eq!(
            field_label("Show the number of &recent files:"),
            "Show the number of recent files"
        );
        assert_eq!(field_label("Note Speed:"), "Note Speed");
        assert_eq!(
            field_label("\u{30ce}\u{30fc}\u{30c4}\u{ff1a}"),
            "\u{30ce}\u{30fc}\u{30c4}"
        );
        assert_eq!(field_label("Mirror"), "Mirror");
    }

    #[test]
    fn a_cyclic_option_lists_each_value_once_and_maps_labels_back() {
        let labels = cycle_labels(JudgeDetail::next, JudgeDetail::label);
        assert_eq!(
            labels.first().copied(),
            Some(JudgeDetail::default().label())
        );
        for (index, label) in labels.iter().enumerate() {
            assert!(!labels[..index].contains(label));
            assert_eq!(
                cycle_value(JudgeDetail::next, JudgeDetail::label, label).label(),
                *label
            );
        }
        assert_eq!(
            cycle_value(JudgeDetail::next, JudgeDetail::label, "?"),
            JudgeDetail::default()
        );
    }

    #[test]
    fn every_choice_round_trips_its_current_value() {
        let mut settings = PlaySettings::default();
        for choice in umiguri_choices() {
            let labels = (choice.labels)();
            let current = (choice.get)(&settings);
            assert!(labels.contains(&current), "{}", choice.id);
            for label in labels {
                (choice.set)(&mut settings, label);
                assert_eq!((choice.get)(&settings), label, "{}", choice.id);
            }
        }
    }

    #[test]
    fn ok_clamps_the_mru_count_and_keeps_only_full_keymaps() {
        let mut draft = Settings::default();
        let keymap = draft.umiguri.keymap.clone();
        commit_fields(&mut draft, " 40 ", "me", "abc");
        assert_eq!(draft.mru_files, 16);
        assert_eq!(draft.default_notes_designer, "me");
        assert_eq!(draft.umiguri.keymap, keymap);
        let full = "a".repeat(chunithm_gameplay::TOTAL_SENSORS);
        commit_fields(&mut draft, "x", "me", &full);
        assert_eq!(draft.mru_files, 16);
        assert_eq!(draft.umiguri.keymap, full.to_ascii_uppercase());
    }
}
