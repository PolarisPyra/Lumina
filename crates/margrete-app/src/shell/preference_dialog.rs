//! Tools > Preference (command 32904): the preferences dialog, with the General (dialog 330),
//! Play (dialog 331, including the BGM, Note SE and Metronome volumes), UMIGURI and Updates tabs.
//! The Updates tab is Lumina's own: the running version and the button that checks for, downloads
//! and installs a newer release (see `crate::update`).
//!
//! Volume sliders update the audio engine live as they move (`Shell::apply_volumes`); Cancel,
//! Escape or closing the dialog puts the volumes back, and OK commits every change into
//! `Shell::settings` (persisted on exit to `Margrete2_<lang>.ini`). It is a centred panel
//! dialog: a tab bar, a scrolling body of grouped settings and a footer that stays in view.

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
    AnyElement, App, Div, Entity, FocusHandle, Focusable, KeyDownEvent, PathPromptOptions, SharedString, Subscription,
    WeakEntity, Window, div, prelude::*, px,
};
use umiguri::chunithm_fs::{self, ChunithmCatalog};
use umiguri::{FieldInfo, FieldLines, JudgeDetail, JudgePos, JudgeSeCond, SkinMode, UmiguriSettings};

use super::Shell;
use super::playback::{VOLUME_RANGE, volume_position};
use super::titlebar::Update;
use crate::design::{self, Section, TypeScale as _, size, ui};
use crate::i18n::{self, Language};
use crate::settings::Settings;

/// OK button string (542) and Convert options (strings 569..571).
const OK_LABEL: u16 = 542;
const CONVERT_OPTIONS: [u16; 3] = [569, 570, 571];
/// Width of the label column of a volume row.
const VOLUME_LABEL_WIDTH: f32 = 128.0;
/// Width of a select, and of a stepped value with its buttons.
const VALUE_WIDTH: f32 = 160.0;
/// Width of the field of a short number.
const NUMBER_WIDTH: f32 = 64.0;
/// Width of the field of a name.
const NAME_WIDTH: f32 = 240.0;
/// Most values a cyclic UMIGURI option is walked through before giving up.
const CYCLE_LIMIT: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Play,
    General,
    Chunithm,
    ProjectSekai,
    Updates,
}

impl Tab {
    /// The tabs in the order the tab bar shows them.
    const ORDER: [Self; 5] = [Self::General, Self::Play, Self::Chunithm, Self::ProjectSekai, Self::Updates];

    /// Position of the tab in the tab bar.
    fn index(self) -> usize {
        Self::ORDER.iter().position(|&tab| tab == self).unwrap_or(0)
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
    #[allow(clippy::too_many_lines, reason = "initializes all preference dialog inputs and subscriptions in one place")]
    fn new(id: impl Into<String>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into() }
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
    get: fn(&UmiguriSettings) -> &'static str,
    /// Sets the value whose label is given.
    set: fn(&mut UmiguriSettings, &str),
}

/// The UMIGURI list options: `0..2` field settings, `2..7` judge display, `7` skin selector.
fn umiguri_choices() -> [Choice; 8] {
    [
        Choice {
            id: "umi-pref-lines",
            label: "Guide Lines:",
            labels: || FieldLines::ALL.map(FieldLines::label).to_vec(),
            get: |s| s.field_lines.label(),
            set: |s, l| s.field_lines = FieldLines::ALL.into_iter().find(|v| v.label() == l).unwrap_or_default(),
        },
        Choice {
            id: "umi-pref-info",
            label: "Field Info:",
            labels: || FieldInfo::ALL.map(FieldInfo::label).to_vec(),
            get: |s| s.field_info.label(),
            set: |s, l| s.field_info = FieldInfo::ALL.into_iter().find(|v| v.label() == l).unwrap_or_default(),
        },
        Choice {
            id: "umi-pref-jpos",
            label: "Judge Pos:",
            labels: || cycle_labels(JudgePos::next, JudgePos::label),
            get: |s| s.judge_pos.label(),
            set: |s, l| s.judge_pos = cycle_value(JudgePos::next, JudgePos::label, l),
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
            labels: || cycle_labels(JudgeSeCond::next, JudgeSeCond::label),
            get: |s| s.judge_se_cond.label(),
            set: |s, l| s.judge_se_cond = cycle_value(JudgeSeCond::next, JudgeSeCond::label, l),
        },
        Choice {
            id: "umi-skin-mode",
            label: "Playfield Skin:",
            labels: || SkinMode::ALL.map(SkinMode::label).to_vec(),
            get: |s| s.skin_mode.label(),
            set: |s, l| s.skin_mode = SkinMode::ALL.into_iter().find(|v| v.label() == l).unwrap_or_default(),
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

fn build_stage_options(catalog: Option<&ChunithmCatalog>, filter: &str, current: &str) -> Vec<CatalogOption> {
    let Some(cat) = catalog else {
        return vec![CatalogOption::new(current, if current.is_empty() { "(No CHUNITHM folder)" } else { current })];
    };
    let mut out = Vec::new();
    for entry in &cat.stages {
        if entry.id == current || matches_catalog_filter(filter, &entry.id, &entry.name) && out.len() < MAX_CATALOG_ITEMS {
            out.push(CatalogOption::new(entry.id.clone(), format_catalog_label(&entry.id, &entry.name)));
        }
    }
    if out.is_empty() {
        out.push(CatalogOption::new("", "(No matching stages)"));
    }
    out
}

fn build_image_options(
    entries: &[chunithm_fs::ImageEntry],
    filter: &str,
    current: &str,
    include_none: bool,
) -> Vec<CatalogOption> {
    let mut out = Vec::new();
    if include_none {
        out.push(CatalogOption::new("", "None"));
    }
    for entry in entries {
        if entry.id == current || matches_catalog_filter(filter, &entry.id, &entry.name) && out.len() < MAX_CATALOG_ITEMS {
            out.push(CatalogOption::new(entry.id.clone(), format_catalog_label(&entry.id, &entry.name)));
        }
    }
    if out.is_empty() {
        out.push(CatalogOption::new("", "(None available)"));
    }
    out
}

fn build_trophy_options(catalog: Option<&ChunithmCatalog>, filter: &str, current: &str) -> Vec<CatalogOption> {
    let mut out = vec![CatalogOption::new("", "None")];
    let Some(cat) = catalog else { return out };
    // Always preserve current selection even if it lies past the dropdown cap.
    if !current.is_empty()
        && let Some(cur) = cat.trophies.iter().find(|e| e.id == current)
    {
        out.push(CatalogOption::new(cur.id.clone(), format_catalog_label(&cur.id, &cur.name)));
    }
    // When unfiltered, prioritize custom-art image trophies first so visual trophies are easy to pick.
    let mut push_matching = |want_image: bool| {
        for entry in &cat.trophies {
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
                out.push(CatalogOption::new(entry.id.clone(), format_catalog_label(&entry.id, &entry.name)));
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

fn build_chara_options(catalog: Option<&ChunithmCatalog>, filter: &str, current: &str) -> Vec<CatalogOption> {
    let mut out = vec![CatalogOption::new("", "None")];
    let Some(cat) = catalog else { return out };
    if !current.is_empty()
        && let Some(cur) = cat.characters.iter().find(|e| e.id == current)
    {
        out.push(CatalogOption::new(cur.id.clone(), format_catalog_label(&cur.id, &cur.name)));
    }
    for entry in &cat.characters {
        if out.len() >= MAX_CATALOG_ITEMS {
            break;
        }
        if entry.id == current {
            continue;
        }
        if matches_catalog_filter(filter, &entry.id, &entry.name) {
            out.push(CatalogOption::new(entry.id.clone(), format_catalog_label(&entry.id, &entry.name)));
        }
    }
    out
}

fn build_avatar_options(
    catalog: Option<&ChunithmCatalog>,
    cat_idx: usize,
    filter: &str,
    current: &str,
) -> Vec<CatalogOption> {
    let mut out = vec![CatalogOption::new("", "Default (Normal)")];
    let Some(cat) = catalog else { return out };
    let list = &cat.avatar_accessories[cat_idx];
    if !current.is_empty()
        && let Some(cur) = list.iter().find(|e| e.id == current)
    {
        out.push(CatalogOption::new(cur.id.clone(), format_catalog_label(&cur.id, &cur.name)));
    }
    for entry in list {
        if out.len() >= MAX_CATALOG_ITEMS {
            break;
        }
        if entry.id == current {
            continue;
        }
        if matches_catalog_filter(filter, &entry.id, &entry.name) {
            out.push(CatalogOption::new(entry.id.clone(), format_catalog_label(&entry.id, &entry.name)));
        }
    }
    out
}

fn build_skill_options(catalog: Option<&ChunithmCatalog>, filter: &str, current: &str) -> Vec<CatalogOption> {
    let Some(cat) = catalog else {
        return vec![CatalogOption::new("skill000000", "スキルなし")];
    };
    let resolved_id = cat.find_skill(current).map_or(current, |s| s.id.as_str());
    let mut out = Vec::new();
    for s in &cat.skills {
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
        .position(|opt| opt.id == current)
        .or_else(|| (!options.is_empty()).then_some(0))
}

/// Labels of a cyclic option in the order `next` visits its values from the default.
fn cycle_labels<T: Copy + PartialEq + Default>(next: fn(T) -> T, label: fn(T) -> &'static str) -> Vec<&'static str> {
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
fn cycle_value<T: Copy + PartialEq + Default>(next: fn(T) -> T, label: fn(T) -> &'static str, wanted: &str) -> T {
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
    label.trim_end().trim_end_matches([':', '\u{ff1a}']).to_owned().into()
}

/// The MRU count, designer and keymap the dialog commits on OK, given the fields' text.
///
/// An MRU count that does not parse and a keymap without exactly
/// [`umiguri::TOTAL_SENSORS`] keys leave the draft's values as they are.
fn commit_fields(draft: &mut Settings, mru: &str, designer: &str, keymap: &str) {
    if let Ok(mru) = mru.trim().parse::<i32>() {
        draft.mru_files = mru.clamp(1, 16);
    }
    designer.clone_into(&mut draft.default_notes_designer);
    let keymap = keymap.trim();
    if keymap.chars().count() == umiguri::TOTAL_SENSORS {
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
    labeled_row(field_label(label), description.map(SharedString::from), control)
}

/// A setting row whose label and description are given as they show.
fn labeled_row(label: SharedString, description: Option<SharedString>, control: impl IntoElement) -> Div {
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
                .children(description.map(|text| div().type_meta().child(text))),
        )
        .child(div().flex_shrink_0().child(control))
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
        update::Channel::Stable => {
            i18n::ui("Releases that were out as a preview first.", "プレビューを経てから公開されるリリース。")
        }
        update::Channel::Preview => {
            i18n::ui("Early builds of the next release, to try what is coming.", "次のリリースを先に試せるビルド。")
        }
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
    chunithm_dir_input: Entity<InputState>,
    sekai_package_input: Entity<InputState>,
    sekai_skin_select: LabelSelect,
    sekai_extracting: bool,
    sekai_extract_message: Option<(SharedString, bool)>,
    catalog_filter_input: Entity<InputState>,
    team_input: Entity<InputState>,
    player_name_input: Entity<InputState>,
    player_level_input: Entity<InputState>,
    player_rating_input: Entity<InputState>,
    player_overpower_input: Entity<InputState>,
    player_overpower_pct_input: Entity<InputState>,
    convert_select: LabelSelect,
    /// The update channel, which applies as soon as it is picked.
    channel_select: LabelSelect,
    /// Selects for [`umiguri_choices`], in that order.
    choice_selects: Vec<(Choice, LabelSelect)>,
    /// Scanned external CHUNITHM catalog (when `chunithm_data_dir` points to a valid game folder).
    catalog: Option<Arc<ChunithmCatalog>>,
    stage_select: CatalogSelect,
    frame_select: CatalogSelect,
    nameplate_select: CatalogSelect,
    field_wall_select: CatalogSelect,
    trophy1_select: CatalogSelect,
    trophy2_select: CatalogSelect,
    chara_select: CatalogSelect,
    skill_select: CatalogSelect,
    avatar_selects: [CatalogSelect; 7],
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
    #[allow(clippy::too_many_lines, reason = "initializes all preference dialog inputs and subscriptions in one place")]
    fn new(
        shell: WeakEntity<Shell>,
        settings: Settings,
        update_channel: update::Channel,
        tab: Tab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let original_volumes = (settings.play_volume_bgm, settings.play_volume_note, settings.play_volume_met);
        let text_input = |text: &str, window: &mut Window, cx: &mut Context<Self>| {
            let text = text.to_owned();
            cx.new(|cx| {
                let mut input = InputState::new(window, cx);
                input.set_value(text, window, cx);
                input
            })
        };
        let mru_input = text_input(&settings.mru_files.to_string(), window, cx);
        let designer_input = text_input(&settings.default_notes_designer, window, cx);
        let keymap_input = text_input(&settings.umiguri.keymap, window, cx);
        let chunithm_dir_input = text_input(&settings.umiguri.chunithm_data_dir, window, cx);
        let sekai_package_input = text_input("", window, cx);
        let sekai_skin_labels: Vec<&'static str> =
            crate::sekai::skin::SekaiSkinMode::ALL.iter().map(|m| m.label()).collect();
        let sekai_skin_ix = usize::try_from(settings.sekai_skin_mode)
            .unwrap_or(0)
            .min(sekai_skin_labels.len() - 1);
        let sekai_skin_select = cx.new(|cx| SelectState::new(sekai_skin_labels.clone(), Some(sekai_skin_ix), cx));
        let catalog_filter_input = text_input("", window, cx);
        let team_input = text_input(&settings.umiguri.player_team, window, cx);
        let player_name_input = text_input(&settings.umiguri.player_name, window, cx);
        let player_level_input = text_input(&settings.umiguri.player_level.to_string(), window, cx);
        let player_rating_input = text_input(
            &format!("{:.2}", f64::from(settings.umiguri.player_rating_x100) / 100.0),
            window,
            cx,
        );
        let player_overpower_input = text_input(
            &format!("{:.2}", f64::from(settings.umiguri.player_overpower_x100) / 100.0),
            window,
            cx,
        );
        let player_overpower_pct_input = text_input(
            &format!("{:.2}", f64::from(settings.umiguri.player_overpower_pct_x100) / 100.0),
            window,
            cx,
        );
        let mut subscriptions = vec![
            cx.subscribe_in(&keymap_input, window, |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.subscribe_in(&catalog_filter_input, window, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.refresh_catalog_selects(cx);
                }
            }),
        ];
        // The Updates tab follows the shell's updater as it checks and downloads.
        if let Some(entity) = shell.upgrade() {
            subscriptions.push(cx.observe(&entity, |_, _, cx| cx.notify()));
        }

        let convert_labels: Vec<&'static str> = CONVERT_OPTIONS.iter().map(|&id| i18n::string(id)).collect();
        let convert_ix = usize::try_from(settings.convert_next_chart).unwrap_or(0).min(CONVERT_OPTIONS.len() - 1);
        let convert_select = cx.new(|cx| SelectState::new(convert_labels.clone(), Some(convert_ix), cx));
        subscriptions.push(cx.subscribe_in(
            &sekai_skin_select,
            window,
            move |this, _, event: &Selected<&'static str>, _, cx| {
                let Selected(label) = event;
                if let Some(ix) = sekai_skin_labels.iter().position(|l| l == label) {
                    this.draft.sekai_skin_mode = i32::try_from(ix).unwrap_or(0);
                    cx.notify();
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &convert_select,
            window,
            move |this, _, event: &Selected<&'static str>, _, cx| {
                let Selected(label) = event;
                if let Some(ix) = convert_labels.iter().position(|l| l == label) {
                    this.draft.convert_next_chart = i32::try_from(ix).unwrap_or(0);
                    cx.notify();
                }
            },
        ));

        let channel_labels: Vec<&'static str> = update::Channel::ALL.into_iter().map(channel_label).collect();
        let channel_ix = update::Channel::ALL.iter().position(|&channel| channel == update_channel);
        let channel_select = cx.new(|cx| SelectState::new(channel_labels, channel_ix, cx));
        subscriptions.push(cx.subscribe_in(
            &channel_select,
            window,
            |this, _, event: &Selected<&'static str>, _, cx| {
                let Selected(label) = event;
                if let Some(channel) =
                    update::Channel::ALL.into_iter().find(|&channel| channel_label(channel) == *label)
                {
                    this.shell.update(cx, |shell, cx| shell.set_update_channel(channel, cx)).ok();
                }
            },
        ));

        let choice_selects = umiguri_choices()
            .into_iter()
            .map(|choice| {
                let labels = (choice.labels)();
                let current = (choice.get)(&settings.umiguri);
                let selected = labels.iter().position(|&l| l == current);
                let select = cx.new(|cx| SelectState::new(labels, selected, cx));
                subscriptions.push(cx.subscribe_in(
                    &select,
                    window,
                    move |this, _, event: &Selected<&'static str>, _, cx| {
                        let Selected(label) = event;
                        (choice.set)(&mut this.draft.umiguri, label);
                        cx.notify();
                    },
                ));
                (choice, select)
            })
            .collect();

        let catalog = chunithm_fs::catalog_for_dir(&settings.umiguri.chunithm_data_dir);
        let cat_ref = catalog.as_deref();
        let make_catalog_select = |options: Vec<CatalogOption>,
                                   current: &str,
                                   assign: fn(&mut UmiguriSettings, String),
                                   subscriptions: &mut Vec<Subscription>,
                                   window: &mut Window,
                                   cx: &mut Context<Self>|
         -> CatalogSelect {
            let ix = select_index_for(&options, current);
            let select = cx.new(|cx| SelectState::new(options, ix, cx));
            subscriptions.push(cx.subscribe_in(
                &select,
                window,
                move |this, _, event: &Selected<String>, _, cx| {
                    assign(&mut this.draft.umiguri, event.0.clone());
                    cx.notify();
                },
            ));
            select
        };

        let stage_select = make_catalog_select(
            build_stage_options(cat_ref, "", &settings.umiguri.stage_id),
            &settings.umiguri.stage_id,
            |s, id| s.stage_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let frame_select = make_catalog_select(
            build_image_options(cat_ref.map_or(&[], |c| c.frames.as_slice()), "", &settings.umiguri.frame_id, false),
            &settings.umiguri.frame_id,
            |s, id| s.frame_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let nameplate_select = make_catalog_select(
            build_image_options(
                cat_ref.map_or(&[], |c| c.nameplates.as_slice()),
                "",
                &settings.umiguri.nameplate_id,
                true,
            ),
            &settings.umiguri.nameplate_id,
            |s, id| s.nameplate_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let field_wall_select = make_catalog_select(
            build_image_options(
                cat_ref.map_or(&[], |c| c.field_walls.as_slice()),
                "",
                &settings.umiguri.field_wall_id,
                false,
            ),
            &settings.umiguri.field_wall_id,
            |s, id| s.field_wall_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let trophy1_select = make_catalog_select(
            build_trophy_options(cat_ref, "", &settings.umiguri.trophy_primary_id),
            &settings.umiguri.trophy_primary_id,
            |s, id| s.trophy_primary_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let trophy2_select = make_catalog_select(
            build_trophy_options(cat_ref, "", &settings.umiguri.trophy_secondary_id),
            &settings.umiguri.trophy_secondary_id,
            |s, id| s.trophy_secondary_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let chara_select = make_catalog_select(
            build_chara_options(cat_ref, "", &settings.umiguri.character_id),
            &settings.umiguri.character_id,
            |s, id| s.character_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let resolved_skill_id = cat_ref
            .and_then(|c| c.find_skill(&settings.umiguri.skill_id))
            .map_or(settings.umiguri.skill_id.as_str(), |s| s.id.as_str());
        let skill_select = make_catalog_select(
            build_skill_options(cat_ref, "", resolved_skill_id),
            resolved_skill_id,
            |s, id| s.skill_id = id,
            &mut subscriptions,
            window,
            cx,
        );
        let avatar_setters: [fn(&mut UmiguriSettings, String); 7] = [
            |s, id| s.avatar_wear_id = id,
            |s, id| s.avatar_head_id = id,
            |s, id| s.avatar_face_id = id,
            |s, id| s.avatar_skin_id = id,
            |s, id| s.avatar_item_id = id,
            |s, id| s.avatar_front_id = id,
            |s, id| s.avatar_back_id = id,
        ];
        let avatar_cur = settings.umiguri.avatar_accessory_ids();
        let avatar_selects: [CatalogSelect; 7] = std::array::from_fn(|cat_idx| {
            make_catalog_select(
                build_avatar_options(cat_ref, cat_idx, "", avatar_cur[cat_idx]),
                avatar_cur[cat_idx],
                avatar_setters[cat_idx],
                &mut subscriptions,
                window,
                cx,
            )
        });

        // Closing the dialog any other way than OK or Cancel (its close button) still puts the
        // previewed volumes back.
        cx.on_release(|this, cx| {
            if !this.finished {
                let orig = this.original_volumes;
                this.shell.update(cx, |shell, _| shell.set_volumes_live(orig)).ok();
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
            chunithm_dir_input,
            sekai_package_input,
            sekai_skin_select,
            sekai_extracting: false,
            sekai_extract_message: None,
            catalog_filter_input,
            team_input,
            player_name_input,
            player_level_input,
            player_rating_input,
            player_overpower_input,
            player_overpower_pct_input,
            convert_select,
            channel_select,
            choice_selects,
            catalog,
            stage_select,
            frame_select,
            nameplate_select,
            field_wall_select,
            trophy1_select,
            trophy2_select,
            chara_select,
            skill_select,
            avatar_selects,
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    fn refresh_catalog_selects(&mut self, cx: &mut Context<Self>) {
        let filter = self.catalog_filter_input.read(cx).value().trim().to_lowercase();
        let cat = self.catalog.as_deref();
        let u = &self.draft.umiguri;

        let update_select = |select: &CatalogSelect, options: Vec<CatalogOption>, current: &str, cx: &mut Context<Self>| {
            let target = current.to_owned();
            select.update(cx, |state, cx| {
                state.set_items(options, cx);
                state.set_selected_value(&target, cx);
            });
        };

        update_select(&self.stage_select, build_stage_options(cat, &filter, &u.stage_id), &u.stage_id, cx);
        update_select(
            &self.frame_select,
            build_image_options(cat.map_or(&[], |c| c.frames.as_slice()), &filter, &u.frame_id, false),
            &u.frame_id,
            cx,
        );
        update_select(
            &self.nameplate_select,
            build_image_options(cat.map_or(&[], |c| c.nameplates.as_slice()), &filter, &u.nameplate_id, true),
            &u.nameplate_id,
            cx,
        );
        update_select(
            &self.field_wall_select,
            build_image_options(cat.map_or(&[], |c| c.field_walls.as_slice()), &filter, &u.field_wall_id, false),
            &u.field_wall_id,
            cx,
        );
        update_select(
            &self.trophy1_select,
            build_trophy_options(cat, &filter, &u.trophy_primary_id),
            &u.trophy_primary_id,
            cx,
        );
        update_select(
            &self.trophy2_select,
            build_trophy_options(cat, &filter, &u.trophy_secondary_id),
            &u.trophy_secondary_id,
            cx,
        );
        update_select(&self.chara_select, build_chara_options(cat, &filter, &u.character_id), &u.character_id, cx);
        let resolved_skill_id = cat
            .and_then(|c| c.find_skill(&u.skill_id))
            .map_or(u.skill_id.as_str(), |s| s.id.as_str());
        update_select(
            &self.skill_select,
            build_skill_options(cat, &filter, resolved_skill_id),
            resolved_skill_id,
            cx,
        );
        let avatar_cur = u.avatar_accessory_ids();
        for (cat_idx, sel) in self.avatar_selects.iter().enumerate() {
            update_select(
                sel,
                build_avatar_options(cat, cat_idx, &filter, avatar_cur[cat_idx]),
                avatar_cur[cat_idx],
                cx,
            );
        }
        cx.notify();
    }

    fn rescan_chunithm_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self.chunithm_dir_input.read(cx).value().trim().to_owned();
        self.draft.umiguri.chunithm_data_dir.clone_from(&dir);
        self.catalog = chunithm_fs::rescan_pack(&dir).map(|pack| Arc::clone(&pack.catalog));
        if let Some(cat) = self.catalog.as_deref() {
            if (self.draft.umiguri.stage_id.is_empty() || !cat.stages.iter().any(|s| s.id == self.draft.umiguri.stage_id))
                && let Some(first) = cat.stages.first()
            {
                self.draft.umiguri.stage_id.clone_from(&first.id);
            }
            if (self.draft.umiguri.frame_id.is_empty() || !cat.frames.iter().any(|f| f.id == self.draft.umiguri.frame_id))
                && let Some(first) = cat.frames.first()
            {
                self.draft.umiguri.frame_id.clone_from(&first.id);
            }
        }
        self.refresh_catalog_selects(cx);
    }

    fn volume(&self, kind: VolumeKind) -> i32 {
        match kind {
            VolumeKind::Bgm => volume_position(self.draft.play_volume_bgm),
            VolumeKind::Note => volume_position(self.draft.play_volume_note),
            VolumeKind::Metronome => volume_position(self.draft.play_volume_met),
        }
    }

    fn set_volume(&mut self, kind: VolumeKind, value: i32, cx: &mut Context<Self>) {
        let clamped = volume_position(value);
        match kind {
            VolumeKind::Bgm => self.draft.play_volume_bgm = clamped,
            VolumeKind::Note => self.draft.play_volume_note = clamped,
            VolumeKind::Metronome => self.draft.play_volume_met = clamped,
        }
        // Preview volume live in the audio engine immediately (and audition Note SE / Metronome).
        let vols = (self.draft.play_volume_bgm, self.draft.play_volume_note, self.draft.play_volume_met);
        self.shell
            .update(cx, |shell, cx| {
                shell.set_volumes_live(vols);
                match kind {
                    VolumeKind::Bgm => {}
                    VolumeKind::Note => shell.preview_tap(),
                    VolumeKind::Metronome => shell.preview_metronome(),
                }
                cx.notify();
            })
            .ok();
    }

    /// Steps the volume of `kind` by `delta` and moves its slider to match.
    fn step_volume(&mut self, kind: VolumeKind, delta: i32, cx: &mut Context<Self>) {
        self.set_volume(kind, self.volume(kind) + delta, cx);
        cx.notify();
    }

    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm {
            commit_fields(
                &mut self.draft,
                &self.mru_input.read(cx).value(),
                &self.designer_input.read(cx).value(),
                &self.keymap_input.read(cx).value(),
            );
            self.chunithm_dir_input
                .read(cx)
                .value()
                .trim()
                .clone_into(&mut self.draft.umiguri.chunithm_data_dir);
            self.team_input
                .read(cx)
                .value()
                .trim()
                .clone_into(&mut self.draft.umiguri.player_team);
            let pname = self.player_name_input.read(cx).value().trim().to_owned();
            if !pname.is_empty() {
                self.draft.umiguri.player_name = pname;
            }
            if let Ok(level) = self.player_level_input.read(cx).value().trim().parse::<u16>() {
                self.draft.umiguri.player_level = level.clamp(1, 999);
            }
            if let Ok(rating) = self.player_rating_input.read(cx).value().trim().parse::<f64>()
                && rating.is_finite()
            {
                self.draft.umiguri.player_rating_x100 = (rating * 100.0).round().clamp(0.0, 2500.0) as u16;
            }
            if let Ok(op) = self.player_overpower_input.read(cx).value().trim().parse::<f64>()
                && op.is_finite()
            {
                self.draft.umiguri.player_overpower_x100 = (op * 100.0).round().clamp(0.0, 99_999_999.0) as u32;
            }
            if let Ok(pct) = self
                .player_overpower_pct_input
                .read(cx)
                .value()
                .trim()
                .trim_end_matches('%')
                .trim()
                .parse::<f64>()
                && pct.is_finite()
            {
                self.draft.umiguri.player_overpower_pct_x100 = (pct * 100.0).round().clamp(0.0, 10_000.0) as u16;
            }
            let settings = self.draft.clone();
            self.shell
                .update(cx, |shell, cx| {
                    shell.apply_preferences(settings, cx);
                    cx.notify();
                })
                .ok();
        } else {
            let orig = self.original_volumes;
            self.shell
                .update(cx, |shell, cx| {
                    shell.set_volumes_live(orig);
                    cx.notify();
                })
                .ok();
        }
        self.finished = true;
        crate::design::close_dialog(window, cx);
    }

    /// Enter confirms, unless a control such as an open select used the key.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            self.finish(false, window, cx);
            cx.stop_propagation();
            return;
        }
        if event.keystroke.key == "enter" {
            cx.stop_propagation();
            self.finish(true, window, cx);
        }
    }

    fn browse_sekai_package(window: &Window, cx: &mut Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select Project SEKAI .xapk or .apk".into()),
        };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            let text = path.to_string_lossy().into_owned();
            this.update_in(cx, |this, window, cx| {
                this.sekai_package_input.update(cx, |input, cx| input.set_value(text, window, cx));
                this.sekai_extract_message = None;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn extract_sekai_package(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.sekai_extracting {
            return;
        }
        let src_str = self.sekai_package_input.read(cx).value().trim().to_owned();
        if src_str.is_empty() {
            self.sekai_extract_message = Some(("Select an .xapk or .apk file first.".into(), true));
            cx.notify();
            return;
        }
        let src = std::path::PathBuf::from(src_str);
        let dst = crate::sekai::skin::default_data_dir();
        self.sekai_extracting = true;
        self.sekai_extract_message = Some((format!("Extracting to {}...", dst.display()).into(), false));
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let result = crate::sekai::skin::extract_xapk(&src, &dst);
            (dst, result)
        });
        cx.spawn_in(window, async move |this, cx| {
            let (dst, result) = task.await;
            this.update_in(cx, |this, _, cx| {
                this.sekai_extracting = false;
                match result {
                    Ok((found, total)) => {
                        let dst_str = dst.to_string_lossy().into_owned();
                        this.draft.sekai_data_dir.clone_from(&dst_str);
                        this.draft.sekai_skin_mode = 1;
                        let label = crate::sekai::skin::SekaiSkinMode::GameData.label();
                        this.sekai_skin_select.update(cx, |select, cx| select.set_selected_value(&label, cx));
                        crate::sekai::skin::configure(crate::sekai::skin::SekaiSkinMode::GameData, &dst_str);
                        this.sekai_extract_message = Some((
                            format!("Extracted {found}/{total} textures to {dst_str}").into(),
                            false,
                        ));
                    }
                    Err(err) => {
                        this.sekai_extract_message = Some((err.into(), true));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        crate::chrome::tabs(
            "pref-tabs",
            &[
                i18n::dialog(330, "General"),
                i18n::dialog(331, "Play"),
                i18n::ui("Chunithm", "CHUNITHM"),
                i18n::ui("Project Sekai", "プロジェクトセカイ"),
                i18n::ui("Updates", "アップデート"),
            ],
            self.tab.index(),
            cx.listener(|this, ix: &usize, _, cx| {
                if let Some(&tab) = Tab::ORDER.get(*ix) {
                    this.tab = tab;
                    cx.notify();
                }
            }),
        )
    }

    /// A switch that flips the setting `toggle` flips.
    fn render_switch(
        id: &'static str,
        checked: bool,
        label: &str,
        toggle: fn(&mut Self),
        cx: &mut Context<Self>,
    ) -> Toggle {
        Toggle::switch(id).checked(checked).accessibility_label(field_label(label)).on_click(cx.listener(
            move |this, _: &bool, _, cx| {
                toggle(this);
                cx.notify();
            },
        ))
    }

    /// A setting with a switch on the right.
    fn switch_row(
        id: &'static str,
        checked: bool,
        label: &'static str,
        description: Option<&'static str>,
        toggle: fn(&mut Self),
        cx: &mut Context<Self>,
    ) -> Div {
        setting_row(label, description, Self::render_switch(id, checked, label, toggle, cx))
    }

    /// A small square button showing `icon`.
    fn icon_button(id: impl Into<gpui::ElementId>, icon: IconName) -> Button {
        Button::new(id).ghost().xsmall().icon(icon)
    }

    fn render_volume_row(&self, kind: VolumeKind, label: &'static str, cx: &mut Context<Self>) -> Div {
        let step = |suffix: &'static str, icon: IconName, delta: i32, cx: &mut Context<Self>| {
            Self::icon_button(SharedString::from(format!("pref-vol-{suffix}-{}", kind as usize)), icon)
                .on_click(cx.listener(move |this, _, _, cx| this.step_volume(kind, delta, cx)))
        };
        crate::chrome::row()
            .w_full()
            .min_h(px(size::FIELD))
            .gap_2()
            .child(div().w(px(VOLUME_LABEL_WIDTH)).flex_shrink_0().type_body().child(field_label(label)))
            .child(step("dec", IconName::Minus, -1, cx))
            .child(div().flex_1().min_w_0().px_1().child(Slider::new(
                ("volume", kind as usize),
                field_label(label),
                VOLUME_RANGE,
                self.volume(kind),
                cx.listener(move |this, value: &i32, _, cx| {
                    if *value != this.volume(kind) {
                        this.set_volume(kind, *value, cx);
                        cx.notify();
                    }
                }),
            )))
            .child(step("inc", IconName::Plus, 1, cx))
            .child(div().w_6().flex_shrink_0().text_right().type_body().tabular().child(self.volume(kind).to_string()))
    }

    fn render_play_tab(&self, cx: &mut Context<Self>) -> Div {
        crate::chrome::column()
            .gap_6()
            .child(
                section(i18n::dialog(331, "Volume"))
                    .child(self.render_volume_row(VolumeKind::Bgm, i18n::dialog(331, "&BGM:"), cx))
                    .child(self.render_volume_row(VolumeKind::Note, i18n::dialog(331, "&Note SE:"), cx))
                    .child(self.render_volume_row(VolumeKind::Metronome, i18n::dialog(331, "&Metronome:"), cx)),
            )
            .child(
                section(i18n::ui("Performance", "パフォーマンス"))
                    .child(Self::switch_row(
                        "pref-hiperf",
                        self.draft.play_high_performance,
                        i18n::dialog(331, "&Prioritize SE playback over rendering"),
                        Some(i18n::dialog(
                            331,
                            "When it's enabled, refresh rate will be 30 times per sec during playing.",
                        )),
                        |this| this.draft.play_high_performance = !this.draft.play_high_performance,
                        cx,
                    ))
                    .child(Self::switch_row(
                        "pref-hires",
                        self.draft.play_high_res_timer,
                        i18n::dialog(331, "Try using &high precision timer [Require restart]"),
                        None,
                        |this| this.draft.play_high_res_timer = !this.draft.play_high_res_timer,
                        cx,
                    )),
            )
    }

    fn render_general_tab(&self, cx: &mut Context<Self>) -> Div {
        crate::chrome::column()
            .gap_6()
            .child(
                section(i18n::ui("Files", "ファイル"))
                    .child(setting_row(
                        i18n::dialog(330, "Show the number of &recent files:"),
                        None,
                        Input::new(&self.mru_input).w(px(NUMBER_WIDTH)).tabular(),
                    ))
                    .child(setting_row(
                        i18n::dialog(330, "&Convert to UMIGURI NEXT format:"),
                        None,
                        div().w(px(VALUE_WIDTH)).child(Select::new(&self.convert_select, cx)),
                    ))
                    .child(Self::switch_row(
                        "pref-pretty",
                        self.draft.pretty_ugc,
                        i18n::dialog(330, "&Export human readable chart"),
                        None,
                        |this| this.draft.pretty_ugc = !this.draft.pretty_ugc,
                        cx,
                    )),
            )
            .child(
                section(i18n::ui("Editor", "エディタ"))
                    .child(setting_row(
                        i18n::dialog(330, "&Default chart designer name:"),
                        None,
                        Input::new(&self.designer_input).w(px(NAME_WIDTH)),
                    ))
                    .child(Self::switch_row(
                        "pref-ghost",
                        self.draft.ghost_note,
                        i18n::dialog(330, "Show a &ghost object where you will put notes"),
                        None,
                        |this| this.draft.ghost_note = !this.draft.ghost_note,
                        cx,
                    ))
                    .child(Self::switch_row(
                        "pref-aa",
                        self.draft.enable_antialias,
                        i18n::dialog(330, "High quality rendering using &antialiasing [Require restart]"),
                        None,
                        |this| this.draft.enable_antialias = !this.draft.enable_antialias,
                        cx,
                    ))
                    .child(Self::switch_row(
                        "pref-fixed",
                        self.draft.force_fixed_judgment,
                        i18n::dialog(330, "&Force fixed judgement system"),
                        None,
                        |this| this.draft.force_fixed_judgment = !this.draft.force_fixed_judgment,
                        cx,
                    )),
            )
    }

    /// A UMIGURI value stepped by `-` and `+` buttons.
    fn step_row(
        id: &'static str,
        label: &'static str,
        value: String,
        dec: fn(&mut UmiguriSettings),
        inc: fn(&mut UmiguriSettings),
        cx: &mut Context<Self>,
    ) -> Div {
        let button = |suffix: usize, icon: IconName, action: fn(&mut UmiguriSettings), cx: &mut Context<Self>| {
            Self::icon_button((id, suffix), icon).on_click(cx.listener(move |this, _, _, cx| {
                action(&mut this.draft.umiguri);
                cx.notify();
            }))
        };
        let control = crate::chrome::row()
            .w(px(VALUE_WIDTH))
            .justify_between()
            .child(button(0, IconName::Minus, dec, cx))
            .child(div().type_body().tabular().child(value))
            .child(button(1, IconName::Plus, inc, cx));
        setting_row(label, None, control)
    }

    /// The UMIGURI list option at `ix` of [`umiguri_choices`] as a select row.
    fn choice_row(&self, ix: usize, width: f32, cx: &App) -> Option<Div> {
        let (choice, select) = self.choice_selects.get(ix)?;
        Some(setting_row(
            choice.label,
            None,
            div().w(px(width)).child(Select::new(select, cx).id(choice.id).menu_min_w(px(width))),
        ))
    }

    fn catalog_row(id: &'static str, label: &'static str, select: &CatalogSelect, cx: &App) -> Div {
        setting_row(
            label,
            None,
            div().w(px(NAME_WIDTH)).child(Select::new(select, cx).id(id).menu_min_w(px(NAME_WIDTH))),
        )
    }

    #[expect(clippy::too_many_lines, reason = "lays out every CHUNITHM preference row")]
    fn render_chunithm_tab(&self, cx: &mut Context<Self>) -> Div {
        let u = &self.draft.umiguri;
        let fmt_timing = |v: i16| format!("{:+.1}f", f32::from(v) / 100.0);
        let volume =
            |id: &'static str,
             label: &'static str,
             value: u8,
             dec: fn(&mut UmiguriSettings),
             inc: fn(&mut UmiguriSettings),
             cx: &mut Context<Self>| { Self::step_row(id, label, format!("{value}"), dec, inc, cx) };

        let catalog_status: SharedString = match self.catalog.as_deref() {
            Some(cat) => format!(
                "Loaded: {} stages, {} frames, {} nameplates, {} trophies, {} characters, {} skills",
                cat.stages.len(),
                cat.frames.len(),
                cat.nameplates.len(),
                cat.trophies.len(),
                cat.characters.len(),
                cat.skills.len(),
            )
            .into(),
            None => "Point to a local CHUNITHM folder (containing App/data).".into(),
        };

        let rescan_btn = Button::new("umi-chu-rescan").action().label("Rescan").on_click(
            cx.listener(|this, _, _, cx| {
                this.rescan_chunithm_folder(cx);
            }),
        );

        let skin_section = section("Skin & Game Assets")
            .children(self.choice_row(7, NAME_WIDTH, cx))
            .child(labeled_row(
                "CHUNITHM Folder".into(),
                Some(catalog_status),
                crate::chrome::row()
                    .w(px(NAME_WIDTH + 88.0))
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.chunithm_dir_input)))
                    .child(rescan_btn),
            ));

        let chunithm_scene = (u.skin_mode == SkinMode::ChunithmData).then(|| {
            section("CHUNITHM Scene & Profile")
                .child(setting_row(
                    "Filter Catalog:",
                    Some("Filter stages, nameplates, trophies, and characters by name or ID."),
                    div().w(px(NAME_WIDTH)).child(Input::new(&self.catalog_filter_input)),
                ))
                .child(Self::catalog_row("umi-scene-stage", "Stage:", &self.stage_select, cx))
                .child(Self::catalog_row("umi-scene-frame", "HUD Art Version:", &self.frame_select, cx))
                .child(Self::catalog_row("umi-scene-plate", "Nameplate:", &self.nameplate_select, cx))
                .child(Self::catalog_row("umi-scene-wall", "Field Wall Art:", &self.field_wall_select, cx))
                .child(Self::catalog_row("umi-scene-trophy1", "Trophy (Primary):", &self.trophy1_select, cx))
                .child(Self::catalog_row("umi-scene-trophy2", "Trophy (Secondary):", &self.trophy2_select, cx))
                .child(Self::catalog_row("umi-scene-chara", "Character:", &self.chara_select, cx))
                .child(Self::catalog_row("umi-scene-skill", "Skill:", &self.skill_select, cx))
                .child(Self::catalog_row("umi-av-wear", "Avatar Wear:", &self.avatar_selects[0], cx))
                .child(Self::catalog_row("umi-av-head", "Avatar Head:", &self.avatar_selects[1], cx))
                .child(Self::catalog_row("umi-av-face", "Avatar Face:", &self.avatar_selects[2], cx))
                .child(Self::catalog_row("umi-av-skin", "Avatar Skin:", &self.avatar_selects[3], cx))
                .child(Self::catalog_row("umi-av-item", "Avatar Item:", &self.avatar_selects[4], cx))
                .child(Self::catalog_row("umi-av-front", "Avatar Front:", &self.avatar_selects[5], cx))
                .child(Self::catalog_row("umi-av-back", "Avatar Back:", &self.avatar_selects[6], cx))
                .child(Self::step_row(
                    "umi-scene-gauge",
                    "Gauge Rule Set:",
                    match u.gauge_set_id {
                        31 => "Easy (2-Block Clear)".to_owned(),
                        34 => "Hard (4-Block / 12 Max)".to_owned(),
                        _ => "Normal (3-Block / 10 Max)".to_owned(),
                    },
                    |s| {
                        s.gauge_set_id = match s.gauge_set_id {
                            34 => 32,
                            32 => 31,
                            _ => 34,
                        };
                    },
                    |s| {
                        s.gauge_set_id = match s.gauge_set_id {
                            31 => 32,
                            32 => 34,
                            _ => 31,
                        };
                    },
                    cx,
                ))
                .child(Self::step_row(
                    "umi-scene-res-page",
                    "Result Screen Page:",
                    match u.result_page {
                        1 => "Page 2: Note Detail & Skill".to_owned(),
                        2 => "Page 3: Map & Bonus (Result_02)".to_owned(),
                        _ => "Page 1: Score & Rank".to_owned(),
                    },
                    |s| s.result_page = (s.result_page + 2) % 3,
                    |s| s.result_page = (s.result_page + 1) % 3,
                    cx,
                ))
                .child(Self::switch_row(
                    "umi-scene-extap-off",
                    u.extap_effect_off,
                    "ExTAP Effect OFF",
                    Some("Use no-effect ExTAP models (ntt_extap_noeff) and disable ExTAP background bursts."),
                    |this| this.draft.umiguri.extap_effect_off = !this.draft.umiguri.extap_effect_off,
                    cx,
                ))
                .child(Self::switch_row(
                    "umi-scene-small-cnt",
                    u.small_field_counter,
                    "Compact Playfield Counters",
                    Some("Use small on-field combo/score/border counters (chu_count_*_s.afb)."),
                    |this| this.draft.umiguri.small_field_counter = !this.draft.umiguri.small_field_counter,
                    cx,
                ))
                .child(Self::switch_row(
                    "umi-scene-bga",
                    u.bga_movie_enabled,
                    "Intro Movie as Stage Backdrop (Non-Arcade)",
                    Some("Override the 3D stage during gameplay with a song's pre-song intro movie (A000/movie/*.enc). Off by default to match the arcade."),
                    |this| this.draft.umiguri.bga_movie_enabled = !this.draft.umiguri.bga_movie_enabled,
                    cx,
                ))
                .child(Self::switch_row(
                    "umi-scene-skip-entry",
                    u.skip_entry_anim,
                    "Skip Entry Animation",
                    Some("Skip the pre-chart skill cut-in and ARE YOU READY? intro and start immediately."),
                    |this| this.draft.umiguri.skip_entry_anim = !this.draft.umiguri.skip_entry_anim,
                    cx,
                ))
                .child(Self::switch_row(
                    "umi-scene-vfx",
                    u.acro_vfx_enabled,
                    "CHUNITHM Hit & Hold Animations",
                    Some("Render authentic per-note CHUNITHM hit explosions, flick sweeps, and hold auras."),
                    |this| this.draft.umiguri.acro_vfx_enabled = !this.draft.umiguri.acro_vfx_enabled,
                    cx,
                ))
                .child(Self::switch_row(
                    "umi-scene-avatar",
                    u.show_avatar,
                    "Penguin Avatar",
                    Some("Show the CHUNITHM Penguin Avatar layer in the gameplay HUD."),
                    |this| this.draft.umiguri.show_avatar = !this.draft.umiguri.show_avatar,
                    cx,
                ))
                .child(Self::switch_row(
                    "umi-scene-result",
                    u.show_result_overlay,
                    "Post-Song Result Overlay",
                    Some("Show rank (SSS+..D), AJ/FC badge, and judgment breakdown when playback finishes."),
                    |this| this.draft.umiguri.show_result_overlay = !this.draft.umiguri.show_result_overlay,
                    cx,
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
                    div().w(px(96.0)).child(Input::new(&self.player_level_input)),
                ))
                .child(setting_row(
                    "Player Rating:",
                    None,
                    div().w(px(96.0)).child(Input::new(&self.player_rating_input)),
                ))
                .child(setting_row(
                    "Over Power:",
                    Some("Value and completion percentage shown on the result screen."),
                    crate::chrome::row()
                        .gap_2()
                        .child(div().w(px(120.0)).child(Input::new(&self.player_overpower_input)))
                        .child(div().type_meta().child("("))
                        .child(div().w(px(84.0)).child(Input::new(&self.player_overpower_pct_input)))
                        .child(div().type_meta().child("% )")),
                ))
        });

        let gameplay = section("Gameplay & Timing")
            .child(Self::step_row(
                "umi-pref-fps",
                "Frame Rate:",
                u.chunithm_fps.label().to_owned(),
                |s| s.chunithm_fps = s.chunithm_fps.toggle(),
                |s| s.chunithm_fps = s.chunithm_fps.toggle(),
                cx,
            ))
            .child(Self::step_row(
                "umi-pref-spd",
                "Note Speed:",
                u.scroll_speed_label(),
                |s| s.step_scroll_speed(-1),
                |s| s.step_scroll_speed(1),
                cx,
            ))
            .child(Self::switch_row(
                "umi-pref-mir",
                u.mirror,
                "Mirror",
                None,
                |this| this.draft.umiguri.mirror = !this.draft.umiguri.mirror,
                cx,
            ))
            .child(Self::switch_row(
                "umi-pref-auto",
                u.auto_play,
                "Auto-Play",
                None,
                |this| this.draft.umiguri.auto_play = !this.draft.umiguri.auto_play,
                cx,
            ))
            .child(Self::step_row(
                "umi-pref-ta",
                "Timing A (Visual):",
                fmt_timing(u.jdg_timing_a),
                |s| s.jdg_timing_a = (s.jdg_timing_a - 10).max(-200),
                |s| s.jdg_timing_a = (s.jdg_timing_a + 10).min(200),
                cx,
            ))
            .child(Self::step_row(
                "umi-pref-tb",
                "Timing B (Judge):",
                fmt_timing(u.jdg_timing_b),
                |s| s.jdg_timing_b = (s.jdg_timing_b - 10).max(-200),
                |s| s.jdg_timing_b = (s.jdg_timing_b + 10).min(200),
                cx,
            ))
            .child(Self::step_row(
                "umi-pref-tair",
                "Timing Air:",
                fmt_timing(u.jdg_timing_air),
                |s| s.jdg_timing_air = (s.jdg_timing_air - 10).max(-200),
                |s| s.jdg_timing_air = (s.jdg_timing_air + 10).min(200),
                cx,
            ));

        let field = section("Field & Display")
            .child(volume(
                "umi-pref-wall",
                "Field Wall:",
                u.field_wall,
                |s| s.field_wall = s.field_wall.saturating_sub(1),
                |s| s.field_wall = (s.field_wall + 1).min(16),
                cx,
            ))
            .child(volume(
                "umi-pref-bright",
                "Field Brightness:",
                u.field_color,
                |s| s.field_color = s.field_color.saturating_sub(1),
                |s| s.field_color = (s.field_color + 1).min(5),
                cx,
            ))
            .children((0..2).filter_map(|ix| self.choice_row(ix, VALUE_WIDTH, cx)));

        let judge = section("Judge Display").children((2..7).filter_map(|ix| self.choice_row(ix, VALUE_WIDTH, cx)));

        let volumes = section("SE Volumes (0..10)")
            .child(Self::switch_row(
                "umi-vol-pc-balance",
                u.pc_se_balance,
                "Balanced SE Levels",
                Some("Even out the CHUNITHM sounds by perceived loudness for desktop headphones and speakers. Off plays the arcade headphone mix unchanged."),
                |this| this.draft.umiguri.pc_se_balance = !this.draft.umiguri.pc_se_balance,
                cx,
            ))
            .child(volume(
                "umi-vol-guide",
                "Guide SE:",
                u.vol_guide,
                |s| s.vol_guide = s.vol_guide.saturating_sub(1),
                |s| s.vol_guide = (s.vol_guide + 1).min(10),
                cx,
            ))
            .child(volume(
                "umi-vol-tap",
                "Tap SE:",
                u.vol_tap,
                |s| s.vol_tap = s.vol_tap.saturating_sub(1),
                |s| s.vol_tap = (s.vol_tap + 1).min(10),
                cx,
            ))
            .child(volume(
                "umi-vol-extap",
                "ExTap SE:",
                u.vol_extap,
                |s| s.vol_extap = s.vol_extap.saturating_sub(1),
                |s| s.vol_extap = (s.vol_extap + 1).min(10),
                cx,
            ))
            .child(volume(
                "umi-vol-slide",
                "Slide SE:",
                u.vol_slide,
                |s| s.vol_slide = s.vol_slide.saturating_sub(1),
                |s| s.vol_slide = (s.vol_slide + 1).min(10),
                cx,
            ))
            .child(volume(
                "umi-vol-air",
                "Air SE:",
                u.vol_air,
                |s| s.vol_air = s.vol_air.saturating_sub(1),
                |s| s.vol_air = (s.vol_air + 1).min(10),
                cx,
            ))
            .child(volume(
                "umi-vol-flick",
                "Flick SE:",
                u.vol_flick,
                |s| s.vol_flick = s.vol_flick.saturating_sub(1),
                |s| s.vol_flick = (s.vol_flick + 1).min(10),
                cx,
            ))
            .child(volume(
                "umi-vol-skill",
                "Skill SE:",
                u.vol_skill,
                |s| s.vol_skill = s.vol_skill.saturating_sub(1),
                |s| s.vol_skill = (s.vol_skill + 1).min(10),
                cx,
            ))
            .child(setting_row(
                "Tap SE Type:",
                Some("CHUNITHM Options_Tap_Inst instrument selector (A..J)."),
                crate::chrome::row()
                    .w(px(VALUE_WIDTH))
                    .justify_between()
                    .child(Self::icon_button(("umi-tap-se-kind", 0usize), IconName::Minus).on_click(
                        cx.listener(|this, _, _, cx| {
                            let next = (this.draft.umiguri.tap_se_kind + 9) % 10;
                            this.draft.umiguri.tap_se_kind = next;
                            let vol_tap = this.draft.umiguri.vol_tap;
                            this.shell.update(cx, |shell, _| shell.preview_chunithm_tap_se(next, vol_tap)).ok();
                            cx.notify();
                        }),
                    ))
                    .child(div().type_body().child(u.tap_se_label()))
                    .child(Self::icon_button(("umi-tap-se-kind", 1usize), IconName::Plus).on_click(
                        cx.listener(|this, _, _, cx| {
                            let next = (this.draft.umiguri.tap_se_kind + 1) % 10;
                            this.draft.umiguri.tap_se_kind = next;
                            let vol_tap = this.draft.umiguri.vol_tap;
                            this.shell.update(cx, |shell, _| shell.preview_chunithm_tap_se(next, vol_tap)).ok();
                            cx.notify();
                        }),
                    )),
            ));

        crate::chrome::column()
            .gap_6()
            .child(skin_section)
            .children(chunithm_scene)
            .child(gameplay)
            .child(field)
            .child(judge)
            .child(volumes)
            .child(self.render_keymap(cx))
    }

    /// The 38-key keymap: the whole map in one field, Reset, and why OK will keep the old map
    /// while the field does not hold exactly [`umiguri::TOTAL_SENSORS`] keys.
    fn render_keymap(&self, cx: &mut Context<Self>) -> Section {
        let keys = self.keymap_input.read(cx).value().trim().chars().count();
        let reset_keymap = Button::new("umi-pref-km-reset").action().label(i18n::ui("Reset", "リセット")).on_click(
            cx.listener(|this, _, window, cx| {
                this.keymap_input.update(cx, |input, cx| input.set_value(umiguri::DEFAULT_KEYMAP, window, cx));
                umiguri::DEFAULT_KEYMAP.clone_into(&mut this.draft.umiguri.keymap);
                cx.notify();
            }),
        );
        let error = (keys != umiguri::TOTAL_SENSORS).then(|| match i18n::language() {
            Language::English => {
                format!("The keymap needs {} keys ({keys} now); OK keeps the current one.", umiguri::TOTAL_SENSORS)
            }
            Language::Japanese => {
                format!(
                    "キーマップには{}キーが必要です（現在{keys}）。OKでは現在のキーマップを保持します。",
                    umiguri::TOTAL_SENSORS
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

    fn render_sekai_tab(&self, cx: &mut Context<Self>) -> Div {
        let data_dir = crate::sekai::skin::effective_data_dir(&self.draft.sekai_data_dir);
        let data_dir_str = data_dir.to_string_lossy().into_owned();
        let (found, total) = crate::sekai::skin::scan_dir(&self.draft.sekai_data_dir);
        let status: SharedString = if found > 0 {
            format!("{found}/{total} textures installed in {data_dir_str}").into()
        } else {
            format!("No extracted assets yet (extracts to {data_dir_str}).").into()
        };

        let browse_btn = Button::new("sekai-pkg-browse")
            .action()
            .label("Browse")
            .disabled(self.sekai_extracting)
            .on_click(cx.listener(|_, _, window, cx| {
                Self::browse_sekai_package(window, cx);
            }));

        let extract_btn = Button::new("sekai-pkg-extract")
            .primary()
            .action()
            .label(if self.sekai_extracting { "Extracting..." } else { "Extract" })
            .disabled(self.sekai_extracting)
            .on_click(cx.listener(|this, _, window, cx| {
                this.extract_sekai_package(window, cx);
            }));

        let reload_btn = Button::new("sekai-assets-reload")
            .action()
            .label("Reload")
            .disabled(self.sekai_extracting)
            .on_click(cx.listener(|this, _, _, cx| {
                let dir = crate::sekai::skin::effective_data_dir(&this.draft.sekai_data_dir);
                let dir_str = dir.to_string_lossy().into_owned();
                this.draft.sekai_data_dir.clone_from(&dir_str);
                crate::sekai::skin::configure(
                    crate::sekai::skin::SekaiSkinMode::from_i32(this.draft.sekai_skin_mode),
                    &dir_str,
                );
                cx.notify();
            }));

        let extract_feedback = self.sekai_extract_message.as_ref().map(|(msg, is_err)| {
            if *is_err {
                crate::design::field_error(msg.clone()).into_any_element()
            } else {
                div().type_meta().child(msg.clone()).into_any_element()
            }
        });

        crate::chrome::column().gap_6().child(
            section("Project SEKAI Skin & Game Assets")
                .child(setting_row(
                    "Playfield Skin:",
                    Some("Switch between Lumina's custom playfield textures and extracted Project SEKAI assets."),
                    div().w(px(NAME_WIDTH)).child(Select::new(&self.sekai_skin_select, cx)),
                ))
                .child(
                    crate::chrome::column()
                        .gap_2()
                        .child(labeled_row(
                            "Game Package (.xapk / .apk)".into(),
                            Some("Select the official Project SEKAI .xapk or .apk and click Extract.".into()),
                            crate::chrome::row()
                                .w(px(NAME_WIDTH + 168.0))
                                .gap_2()
                                .child(div().flex_1().min_w_0().child(Input::new(&self.sekai_package_input)))
                                .child(browse_btn)
                                .child(extract_btn),
                        ))
                        .children(extract_feedback),
                )
                .child(labeled_row(
                    "Extracted Assets".into(),
                    Some(status),
                    reload_btn,
                )),
        )
    }

    /// The running version with the button that checks for, installs or restarts into a newer
    /// release, and the link to every release's notes.
    fn render_updates_tab(&self, cx: &mut Context<Self>) -> Div {
        let english = matches!(i18n::language(), Language::English);
        let check: SharedString = i18n::ui("Check for updates", "アップデートを確認").into();
        let (status, label, enabled): (SharedString, SharedString, bool) = if update::is_development() {
            (
                i18n::ui("Updates are disabled in development builds.", "開発ビルドではアップデートは無効です。")
                    .into(),
                check,
                false,
            )
        } else {
            let Some(shell) = self.shell.upgrade() else { return crate::chrome::column() };
            let state = &shell.read(cx).update;
            match state {
                Update::Idle => (
                    i18n::ui("Lumina looks for updates as it starts.", "Lumina は起動時にアップデートを確認します。")
                        .into(),
                    check,
                    true,
                ),
                Update::Checking => (
                    i18n::ui("Checking for updates…", "アップデートを確認中…").into(),
                    i18n::ui("Checking…", "確認中…").into(),
                    false,
                ),
                Update::UpToDate => (i18n::ui("Lumina is up to date.", "Lumina は最新です。").into(), check, true),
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
                    i18n::ui("The update is installed.", "アップデートはインストールされました。").into(),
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
            .on_click(cx.listener(|this, _, window, cx| {
                this.shell.update(cx, |shell, cx| shell.run_update_action(window, cx)).ok();
            }));
        let (channel, busy) = self.shell.upgrade().map_or((update::channel(), false), |entity| {
            let shell = entity.read(cx);
            (shell.update_channel, matches!(shell.update, Update::Installing(_) | Update::Installed(_)))
        });
        let channel_row = labeled_row(
            i18n::ui("Update channel", "アップデートチャンネル").into(),
            Some(channel_description(channel).into()),
            div()
                .w(px(VALUE_WIDTH))
                .child(Select::new(&self.channel_select, cx).id("pref-update-channel").disabled(busy)),
        );
        let notes = Button::new("pref-release-notes")
            .icon(IconName::ExternalLink)
            .label(i18n::ui("Open", "開く"))
            .on_click(|_, _, cx| cx.open_url(update::RELEASES));
        crate::chrome::column().gap_6().child(
            section(i18n::ui("Updates", "アップデート"))
                .child(labeled_row(version, Some(status), action))
                .child(channel_row)
                .child(labeled_row(
                    i18n::ui("Release notes", "リリースノート").into(),
                    Some(i18n::ui("Every version and what changed in it", "各バージョンと変更点").into()),
                    notes,
                )),
        )
    }

    fn render_footer(cx: &mut Context<Self>) -> gpui::Div {
        crate::chrome::footer()
            .flex_shrink_0()
            .py_4()
            .border_t_1()
            .border_color(ui().border)
            .child(
                Button::new("pref-cancel")
                    .action()
                    .label(i18n::dialog(329, "Cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(false, window, cx))),
            )
            .child(
                Button::new("pref-ok")
                    .primary()
                    .action()
                    .label(i18n::string(OK_LABEL))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(true, window, cx))),
            )
    }
}

impl Focusable for PreferenceDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PreferenceDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content: AnyElement = match self.tab {
            Tab::Play => self.render_play_tab(cx).into_any_element(),
            Tab::General => self.render_general_tab(cx).into_any_element(),
            Tab::Chunithm => self.render_chunithm_tab(cx).into_any_element(),
            Tab::ProjectSekai => self.render_sekai_tab(cx).into_any_element(),
            Tab::Updates => self.render_updates_tab(cx).into_any_element(),
        };
        let body = design::dialog_scroll(crate::scroll_frame::ScrollFrame::new(
            "pref-body-scroll",
            crate::chrome::column()
                .id("pref-body")
                .flex_1()
                .min_h_0()
                .py_6()
                .pr(px(size::DIALOG_PADDING))
                .child(content),
        ));
        crate::chrome::column()
            .id("preference-dialog")
            .flex_1()
            .h_full()
            .min_h_0()
            .type_body()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(div().flex_shrink_0().border_b_1().border_color(ui().border).child(self.render_tabs(cx)))
            .child(body)
            .child(Self::render_footer(cx))
    }
}

impl Shell {
    /// Tools > Preference (32904): opens the General / Play / UMIGURI preferences dialog over
    /// `window`.
    pub(super) fn open_preference_dialog(&mut self, play_tab: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open_preference_tab(if play_tab { Tab::Play } else { Tab::General }, window, cx);
    }

    /// Opens the Preferences dialog directly on the CHUNITHM settings tab.
    pub(super) fn open_umiguri_preferences(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_preference_tab(Tab::Chunithm, window, cx);
    }

    fn open_preference_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let settings = self.settings.clone();
        let update_channel = self.update_channel;
        let shell = cx.entity().downgrade();
        self.open_dialog(crate::design::DialogSpec::panel(title(), size::DIALOG_LG), window, cx, |window, cx| {
            cx.new(|cx| PreferenceDialog::new(shell, settings, update_channel, tab, window, cx))
        });
    }

    /// Updates all three volume channels live (for Preferences preview or revert).
    pub(super) fn set_volumes_live(&mut self, (bgm, note, met): (i32, i32, i32)) {
        self.settings.play_volume_bgm = volume_position(bgm);
        self.settings.play_volume_note = volume_position(note);
        self.settings.play_volume_met = volume_position(met);
        self.apply_volumes();
    }

    /// Commits edited preferences and updates live playback volumes.
    pub(super) fn apply_preferences(&mut self, settings: Settings, cx: &mut Context<Self>) {
        self.settings = settings;
        crate::sekai::skin::configure(
            crate::sekai::skin::SekaiSkinMode::from_i32(self.settings.sekai_skin_mode),
            &self.settings.sekai_data_dir,
        );
        self.apply_volumes();
        self.ensure_chunithm_se(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{Tab, commit_fields, cycle_labels, cycle_value, field_label, umiguri_choices};
    use crate::settings::Settings;
    use umiguri::{JudgeDetail, UmiguriSettings};

    #[test]
    fn the_tab_bar_lists_general_play_chunithm_sekai_and_updates() {
        assert_eq!(Tab::ORDER.map(Tab::index), [0, 1, 2, 3, 4]);
        assert_eq!(Tab::Play.index(), 1);
        assert_eq!(Tab::Chunithm.index(), 2);
        assert_eq!(Tab::ProjectSekai.index(), 3);
    }

    #[test]
    fn labels_drop_the_mnemonic_and_the_colon() {
        assert_eq!(field_label("Show the number of &recent files:"), "Show the number of recent files");
        assert_eq!(field_label("Note Speed:"), "Note Speed");
        assert_eq!(field_label("\u{30ce}\u{30fc}\u{30c4}\u{ff1a}"), "\u{30ce}\u{30fc}\u{30c4}");
        assert_eq!(field_label("Mirror"), "Mirror");
    }

    #[test]
    fn a_cyclic_option_lists_each_value_once_and_maps_labels_back() {
        let labels = cycle_labels(JudgeDetail::next, JudgeDetail::label);
        assert_eq!(labels.first().copied(), Some(JudgeDetail::default().label()));
        for (ix, label) in labels.iter().enumerate() {
            assert!(!labels[..ix].contains(label));
            assert_eq!(cycle_value(JudgeDetail::next, JudgeDetail::label, label).label(), *label);
        }
        assert_eq!(cycle_value(JudgeDetail::next, JudgeDetail::label, "?"), JudgeDetail::default());
    }

    #[test]
    fn every_choice_round_trips_its_current_value() {
        let mut settings = UmiguriSettings::default();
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
        let full = "a".repeat(umiguri::TOTAL_SENSORS);
        commit_fields(&mut draft, "x", "me", &full);
        assert_eq!(draft.mru_files, 16);
        assert_eq!(draft.umiguri.keymap, full.to_ascii_uppercase());
    }
}
