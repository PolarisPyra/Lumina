//! Tools > Preference (command 32904): the preferences dialog, with the General (dialog 330),
//! Play (dialog 331, including the BGM, Note SE and Metronome volumes) and UMIGURI tabs.
//!
//! Volume sliders update the audio engine live as they move (`Shell::apply_volumes`); Cancel,
//! Escape or closing the dialog puts the volumes back, and OK commits every change into
//! `Shell::settings` (persisted on exit to `Margrete2_<lang>.ini`). It is a centred kit panel
//! dialog: a tab bar, a scrolling body of grouped settings and a footer that stays in view.

// Rust guideline compliant 2026-11-28

use std::fmt;

use gpui::assets::IconName;
use gpui::base::actions::Cancel;
use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::dialog::DialogFooter;
use gpui::component::input::{Input, InputEvent, InputState};
use gpui::component::scroll::ScrollableElement as _;
use gpui::component::select::{Select, SelectEvent, SelectState};
use gpui::component::slider::{Slider, SliderEvent, SliderState};
use gpui::component::switch::Switch;
use gpui::component::tab::{Tab as TabItem, TabBar};
use gpui::component::{IndexPath, Sizable as _, h_flex, v_flex};
use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, Focusable, KeyDownEvent, SharedString, Subscription, WeakEntity, Window,
    div, prelude::*, px,
};
use umiguri::{FieldInfo, FieldLines, JudgeDetail, JudgePos, JudgeSeCond, UmiguriSettings};

use super::Shell;
use super::playback::{VOLUME_RANGE, volume_position};
use crate::i18n::{self, Language};
use crate::kit::{self, ActionButton as _, Section, TypeScale as _, size, ui};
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
    Umiguri,
}

impl Tab {
    /// The tabs in the order the tab bar shows them.
    const ORDER: [Self; 3] = [Self::General, Self::Play, Self::Umiguri];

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

impl VolumeKind {
    const ALL: [Self; 3] = [Self::Bgm, Self::Note, Self::Metronome];
}

/// A select's state over static labels.
type LabelSelect = Entity<SelectState<Vec<&'static str>>>;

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

/// The UMIGURI list options; the first two are field settings, the rest judge display.
fn umiguri_choices() -> [Choice; 7] {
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
    ]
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
    h_flex()
        .w_full()
        .min_h(px(size::FIELD))
        .gap_4()
        .justify_between()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(div().type_body().child(field_label(label)))
                .children(description.map(|text| div().type_meta().child(text))),
        )
        .child(div().flex_shrink_0().child(control))
}

/// Three-tab Preferences dialog (General / Play / UMIGURI).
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
    /// Sliders for [`VolumeKind::ALL`], in that order.
    volume_sliders: [Entity<SliderState>; 3],
    convert_select: LabelSelect,
    /// Selects for [`umiguri_choices`], in that order.
    choice_selects: Vec<(Choice, LabelSelect)>,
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
    fn new(
        shell: WeakEntity<Shell>,
        settings: Settings,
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
        let mut subscriptions = vec![cx.subscribe_in(&keymap_input, window, |_, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })];

        #[expect(clippy::cast_precision_loss, reason = "volume is 0..=10")]
        let volume_sliders = VolumeKind::ALL.map(|kind| {
            let value = match kind {
                VolumeKind::Bgm => settings.play_volume_bgm,
                VolumeKind::Note => settings.play_volume_note,
                VolumeKind::Metronome => settings.play_volume_met,
            };
            let slider = cx.new(|_| {
                SliderState::new()
                    .min(VOLUME_RANGE.0 as f32)
                    .max(VOLUME_RANGE.1 as f32)
                    .step(1.0)
                    .default_value(volume_position(value) as f32)
            });
            subscriptions.push(cx.subscribe_in(&slider, window, move |this, _, event: &SliderEvent, _, cx| {
                if let SliderEvent::Change(value) = event {
                    #[expect(clippy::cast_possible_truncation, reason = "volume is 0..=10")]
                    let position = value.start().round() as i32;
                    if position != this.volume(kind) {
                        this.set_volume(kind, position, cx);
                        cx.notify();
                    }
                }
            }));
            slider
        });

        let convert_labels: Vec<&'static str> = CONVERT_OPTIONS.iter().map(|&id| i18n::string(id)).collect();
        let convert_ix = usize::try_from(settings.convert_next_chart).unwrap_or(0).min(CONVERT_OPTIONS.len() - 1);
        let convert_select =
            cx.new(|cx| SelectState::new(convert_labels.clone(), Some(IndexPath::new(convert_ix)), window, cx));
        subscriptions.push(cx.subscribe_in(
            &convert_select,
            window,
            move |this, _, event: &SelectEvent<Vec<&'static str>>, _, cx| {
                let SelectEvent::Confirm(Some(label)) = event else { return };
                if let Some(ix) = convert_labels.iter().position(|l| l == label) {
                    this.draft.convert_next_chart = i32::try_from(ix).unwrap_or(0);
                    cx.notify();
                }
            },
        ));

        let choice_selects = umiguri_choices()
            .into_iter()
            .map(|choice| {
                let labels = (choice.labels)();
                let current = (choice.get)(&settings.umiguri);
                let selected = labels.iter().position(|&l| l == current).map(IndexPath::new);
                let select = cx.new(|cx| SelectState::new(labels, selected, window, cx));
                subscriptions.push(cx.subscribe_in(
                    &select,
                    window,
                    move |this, _, event: &SelectEvent<Vec<&'static str>>, _, cx| {
                        if let SelectEvent::Confirm(Some(label)) = event {
                            (choice.set)(&mut this.draft.umiguri, label);
                            cx.notify();
                        }
                    },
                ));
                (choice, select)
            })
            .collect();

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
            volume_sliders,
            convert_select,
            choice_selects,
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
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
    fn step_volume(&mut self, kind: VolumeKind, delta: i32, window: &mut Window, cx: &mut Context<Self>) {
        self.set_volume(kind, self.volume(kind) + delta, cx);
        #[expect(clippy::cast_precision_loss, reason = "volume is 0..=10")]
        let value = self.volume(kind) as f32;
        self.volume_sliders[kind as usize].update(cx, |slider, cx| slider.set_value(value, window, cx));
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
            let settings = self.draft.clone();
            self.shell
                .update(cx, |shell, cx| {
                    shell.apply_preferences(settings);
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
        crate::kit::close_dialog(window, cx);
    }

    /// Enter confirms, unless a control such as an open select used the key.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "enter" {
            cx.stop_propagation();
            self.finish(true, window, cx);
        }
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> TabBar {
        TabBar::new("pref-tabs")
            .underline()
            .small()
            .selected_index(self.tab.index())
            .children([
                TabItem::new().label(i18n::dialog(330, "General")).cursor_pointer(),
                TabItem::new().label(i18n::dialog(331, "Play")).cursor_pointer(),
                TabItem::new().label("UMIGURI").cursor_pointer(),
            ])
            .on_click(cx.listener(|this, ix: &usize, _, cx| {
                if let Some(&tab) = Tab::ORDER.get(*ix) {
                    this.tab = tab;
                    cx.notify();
                }
            }))
    }

    /// A switch that flips the setting `toggle` flips.
    fn render_switch(
        id: &'static str,
        checked: bool,
        label: &str,
        toggle: fn(&mut Self),
        cx: &mut Context<Self>,
    ) -> Switch {
        Switch::new(id).small().checked(checked).accessibility_label(field_label(label)).on_click(cx.listener(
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
                .on_click(cx.listener(move |this, _, window, cx| this.step_volume(kind, delta, window, cx)))
        };
        h_flex()
            .w_full()
            .min_h(px(size::FIELD))
            .gap_2()
            .child(div().w(px(VOLUME_LABEL_WIDTH)).flex_shrink_0().type_body().child(field_label(label)))
            .child(step("dec", IconName::Minus, -1, cx))
            .child(div().flex_1().min_w_0().px_1().child(Slider::new(&self.volume_sliders[kind as usize])))
            .child(step("inc", IconName::Plus, 1, cx))
            .child(div().w_6().flex_shrink_0().text_right().type_body().tabular().child(self.volume(kind).to_string()))
    }

    fn render_play_tab(&self, cx: &mut Context<Self>) -> Div {
        v_flex()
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
        v_flex()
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
                        Select::new(&self.convert_select).w(px(VALUE_WIDTH)),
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
        let control = h_flex()
            .w(px(VALUE_WIDTH))
            .justify_between()
            .child(button(0, IconName::Minus, dec, cx))
            .child(div().type_body().tabular().child(value))
            .child(button(1, IconName::Plus, inc, cx));
        setting_row(label, None, control)
    }

    /// The UMIGURI list option at `ix` of [`umiguri_choices`] as a select row.
    fn choice_row(&self, ix: usize) -> Option<Div> {
        let (choice, select) = self.choice_selects.get(ix)?;
        Some(setting_row(choice.label, None, Select::new(select).id(choice.id).w(px(VALUE_WIDTH))))
    }

    #[expect(clippy::too_many_lines, reason = "lays out every UMIGURI preference row")]
    fn render_umiguri_tab(&self, cx: &mut Context<Self>) -> Div {
        let u = &self.draft.umiguri;
        let fmt_timing = |v: i16| format!("{:+.1}f", f32::from(v) / 100.0);
        let volume =
            |id: &'static str,
             label: &'static str,
             value: u8,
             dec: fn(&mut UmiguriSettings),
             inc: fn(&mut UmiguriSettings),
             cx: &mut Context<Self>| { Self::step_row(id, label, format!("{value}"), dec, inc, cx) };

        let gameplay = section("Gameplay & Timing")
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
            .children((0..2).filter_map(|ix| self.choice_row(ix)));

        let judge = section("Judge Display").children((2..7).filter_map(|ix| self.choice_row(ix)));

        let volumes = section("SE Volumes (0..10)")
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
            ));

        v_flex().gap_6().child(gameplay).child(field).child(judge).child(volumes).child(self.render_keymap(cx))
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
            v_flex()
                .gap_2()
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .child(Input::new(&self.keymap_input).flex_1().type_mono())
                        .child(reset_keymap),
                )
                .children(error.map(crate::kit::field_error)),
        )
    }

    fn render_footer(cx: &mut Context<Self>) -> DialogFooter {
        DialogFooter::new()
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
            Tab::Umiguri => self.render_umiguri_tab(cx).into_any_element(),
        };
        let body = kit::dialog_scroll(
            v_flex()
                .id("pref-body")
                .flex_1()
                .min_h_0()
                .py_6()
                .pr(px(size::DIALOG_PADDING))
                .child(content)
                .overflow_y_scrollbar(),
        );
        v_flex()
            .id("preference-dialog")
            .flex_1()
            .h_full()
            .min_h_0()
            .type_body()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Cancel, window, cx| this.finish(false, window, cx)))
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

    /// Opens the Preferences dialog directly on the UMIGURI in-game settings tab.
    pub(super) fn open_umiguri_preferences(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_preference_tab(Tab::Umiguri, window, cx);
    }

    fn open_preference_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let settings = self.settings.clone();
        let shell = cx.entity().downgrade();
        self.open_dialog(crate::kit::DialogSpec::panel(title(), size::DIALOG_LG), window, cx, |window, cx| {
            cx.new(|cx| PreferenceDialog::new(shell, settings, tab, window, cx))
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
    pub(super) fn apply_preferences(&mut self, settings: Settings) {
        self.settings = settings;
        self.apply_volumes();
    }
}

#[cfg(test)]
mod tests {
    use super::{Tab, commit_fields, cycle_labels, cycle_value, field_label, umiguri_choices};
    use crate::settings::Settings;
    use umiguri::{JudgeDetail, UmiguriSettings};

    #[test]
    fn the_tab_bar_lists_general_play_and_umiguri() {
        assert_eq!(Tab::ORDER.map(Tab::index), [0, 1, 2]);
        assert_eq!(Tab::Play.index(), 1);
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
