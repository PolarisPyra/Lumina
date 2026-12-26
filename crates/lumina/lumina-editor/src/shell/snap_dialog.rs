//! The three dialogs that ask for a fraction in two combo boxes.
//!
//! - Dialog 319, "Snap grid interval" (`CDialogCustomSnapTick`), which Custom in the Division
//!   list opens, asks for the snap as a fraction of a whole note: a numerator typed or picked
//!   from 1 to 16 over a denominator picked from a fixed list. Confirm sets the snap to
//!   numerator × 1920 / denominator (`FUN_1400e9fc0`).
//! - Dialog 317, "Insert time signature event" (`CDialogInsertBeatEvent`), which Insert > Time
//!   Signature Event opens, asks for a time signature; both combo boxes can be typed in. Confirm
//!   sets it from the bar of the cursor on (`FUN_1400df9f0`).
//! - Dialog 571, "AIR-CRUSH interval", which AIR-CRUSH interval in the attribute popup opens,
//!   asks for the interval of an AIR-CRUSH's judgments: the fraction of dialog 319 under the
//!   radio button Custom, or Head only, or No puts (`FUN_140004ed0`, `FUN_140005220`).
//!
//! Each is a modal in the main window; the fraction reads numerator / denominator on one
//! line. A time signature below 1 shows as an inline error under the fraction instead of a
//! message box.

// Rust guideline compliant 2026-11-28

use std::fmt;

use crate::button::Button;
use crate::input::{Input, InputEvent, InputState};
use crate::select::{Select, SelectState};
use crate::toggle::Toggle;
use gpui::{
    App, Entity, FocusHandle, Focusable, KeyDownEvent, SharedString, Subscription, WeakEntity,
    Window, div, prelude::*, px,
};
use lumina_editing::{NotePath, attributes, events};
use chunithm_fumen::model::{CRUSH_HEAD_ONLY, TICKS_PER_BAR, Tick, TimeSignature};

use super::Shell;
use crate::design::{DialogSpecification, TypeScale as _, radius, size, ui};
use crate::i18n::{self, dialog_id};

/// What Confirm in dialog 317 shows when either number is below 1: string 425 with its `%1`
/// filled with "1" (`FUN_14003a110`).
const BEAT_TOO_SMALL: u16 = 425;

/// The radio buttons of dialog 571 (1099, 1100, 1101) and their labels.
const RADIOS: [(Choice, i18n::Text); 3] = [
    (Choice::Custom, || i18n::dialog(dialog_id::AIR_CRUSH_INTERVAL, "&Custom")),
    (Choice::HeadOnly, || i18n::dialog(dialog_id::AIR_CRUSH_INTERVAL, "&Head only")),
    (Choice::NoPuts, || i18n::dialog(dialog_id::AIR_CRUSH_INTERVAL, "&No puts")),
];
/// Highest a combo box's drop-down list grows before it scrolls, in pixels.
const LIST_MAX_HEIGHT: f32 = 240.0;
/// Narrowest a combo box's drop-down list is, in pixels.
const LIST_MIN_WIDTH: f32 = 96.0;

/// Entries of the numerator's list, 1 to 16 (`FUN_1400399e0`, `FUN_140039f00`).
const NUMERATORS: [&str; 16] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];
/// Entries of dialog 317's numerator list, including `0` for CHUNITHM `.c2s` `MET ... 0`
/// barline suppression.
const BEAT_NUMERATORS: [&str; 17] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];
/// Entries of the denominator's list (`FUN_1400399e0`). Margrete marks some with an asterisk;
/// the number is read up to it.
const DENOMINATORS: [&str; 20] = [
    "1", "2", "3", "4", "8", "12", "16", "24", "32", "48", "64", "96", "128", "192", "240 *",
    "384", "480 *", "640 *", "960 *", "1920 *",
];
/// Entries of dialog 317's denominator list (`FUN_140039f00`).
const BEAT_DENOMINATORS: [&str; 16] = [
    "1", "2", "3", "4", "8", "12", "16", "24", "32", "48", "64", "96", "128", "192", "384", "480",
];
/// The numerators and the denominators the dialogs open with (`FUN_1400e9fc0`; dialog 317's
/// constructor `FUN_140039d40` sets 4/4, which `FUN_140039f00` selects in the lists).
const SNAP_FIRST: (&str, &str) = ("1", "4");
const BEAT_FIRST: (&str, &str) = ("4", "4");
/// Denominator shown beside the numerator 0 when there is no interval.
const EMPTY_DENOMINATOR: i32 = 4;
/// What a whole note is divided by to show it in quarters.
const QUARTERS_PER_WHOLE_NOTE: i32 = 4;

/// The number at the start of `text`, as `_wtoi` reads it: after white space, an optional sign
/// and the digits up to the first other character, clamped to the range of an `i32`; 0 if
/// there are no digits.
pub(super) fn wtoi(text: &str) -> i32 {
    let text = text.trim_start();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let value = digits
        .chars()
        .map_while(|c| c.to_digit(10))
        .fold(0_i64, |value, digit| {
            (value * 10 + i64::from(digit)).min(i64::from(i32::MAX) + 1)
        });
    let value = if negative { -value } else { value };
    i32::try_from(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0)
}

/// The value Confirm stores for the text of a combo box: its number if that is at least 1,
/// else 0 (`FUN_140039c30`).
fn field_value(text: &str) -> i32 {
    wtoi(text).max(0)
}

/// The snap `numerator` × 1920 / `denominator` gives, in 32-bit arithmetic as Margrete computes
/// it (`FUN_1400e9fc0`). A numerator of 0 gives a snap of 0; the denominators are never 0.
pub(super) fn snap_of(numerator: &str, denominator: &str) -> i32 {
    field_value(numerator)
        .wrapping_mul(TICKS_PER_BAR)
        .checked_div(field_value(denominator))
        .unwrap_or(0)
}

/// The AIR-CRUSH interval dialog 571's numerator and denominator for `interval`, or for `snap`
/// when the interval is Head only or No puts (`FUN_140004ed0`).
///
/// The value is reduced to a fraction of a whole note with Euclid's algorithm in 32-bit
/// arithmetic; a whole note or a half note is shown in quarters. The numerator is set as text,
/// the denominator selects the first entry of the list that begins with it, and none if no entry
/// does: an interval of 384 gives 5, which shows an empty denominator.
fn crush_fraction(interval: i32, snap: i32) -> (Choice, String, String) {
    let (choice, value) = match interval {
        CRUSH_HEAD_ONLY => (Choice::HeadOnly, snap),
        0 => (Choice::NoPuts, snap),
        interval => (Choice::Custom, interval),
    };
    let whole = f64::from(TICKS_PER_BAR);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Margrete truncates the double it rounds the value through"
    )]
    let value = ((f64::from(value) / whole) * whole).floor() as i32;
    let (numerator, denominator) = if value == 0 {
        // Margrete leaves the numerator uninitialized here; the port shows 0.
        (0, EMPTY_DENOMINATOR)
    } else {
        let (mut a, mut b) = (value.max(TICKS_PER_BAR), value.min(TICKS_PER_BAR));
        let mut rest = a.wrapping_rem(b);
        while rest != 0 {
            let next = a.wrapping_rem(b);
            rest = b.wrapping_rem(next);
            a = b;
            b = next;
        }
        let divisor = match TICKS_PER_BAR.wrapping_div(b) {
            1 => b / QUARTERS_PER_WHOLE_NOTE,
            2 => b / 2,
            _ => b,
        };
        (
            value.wrapping_div(divisor),
            TICKS_PER_BAR.wrapping_div(divisor),
        )
    };
    let denominator = denominator.to_string();
    let shown = DENOMINATORS
        .iter()
        .find(|entry| entry.starts_with(&denominator))
        .copied()
        .unwrap_or_default();
    (choice, numerator.to_string(), shown.to_owned())
}

/// The interval Confirm in dialog 571 stores for `choice` and the texts of the combo boxes,
/// numerator × 1920 / denominator for Custom (`FUN_140005220`). `None` for a denominator of 0,
/// where Margrete divides by zero and crashes.
fn crush_interval(choice: Choice, numerator: &str, denominator: &str) -> Option<i32> {
    match choice {
        Choice::Custom => field_value(numerator)
            .wrapping_mul(TICKS_PER_BAR)
            .checked_div(field_value(denominator)),
        Choice::HeadOnly => Some(CRUSH_HEAD_ONLY),
        Choice::NoPuts => Some(0),
    }
}

/// The entry a combo box's Up (`back`) or Down key shows after the one with `text`: the one
/// before or after it, or the first if no entry has the text.
fn stepped_entry(entries: &'static [&'static str], text: &str, back: bool) -> &'static str {
    let last = entries.len() - 1;
    let index = match entries.iter().position(|&entry| entry == text) {
        Some(index) if back => index.saturating_sub(1),
        Some(index) => (index + 1).min(last),
        None => 0,
    };
    entries[index]
}

/// Which of the three dialogs it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// Snap grid interval (319).
    Snap,
    /// Insert time signature event (317).
    TimeSignature,
    /// AIR-CRUSH interval (571).
    AirCrushInterval,
}

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Snap => i18n::dialog(dialog_id::SNAP_INTERVAL, "Snap grid interval"),
            Self::TimeSignature => i18n::dialog(dialog_id::TIME_SIGNATURE_EVENT, "Insert time signature event"),
            Self::AirCrushInterval => i18n::dialog(dialog_id::AIR_CRUSH_INTERVAL, "AIR-CRUSH interval"),
        }
    }

    /// The text of the static control; dialog 571 has none.
    fn prompt(self) -> Option<&'static str> {
        match self {
            Self::Snap => Some(i18n::dialog(
                dialog_id::SNAP_INTERVAL,
                "Fractions of the note value when the whole note is 1:",
            )),
            Self::TimeSignature => Some(i18n::dialog(dialog_id::TIME_SIGNATURE_EVENT, "Time signature:")),
            Self::AirCrushInterval => None,
        }
    }

    /// The labels of the Confirm (`IDOK`) and Cancel (`IDCANCEL`) buttons.
    fn button_labels(self) -> [&'static str; 2] {
        match self {
            Self::Snap => [i18n::dialog(dialog_id::SNAP_INTERVAL, "Confirm"), i18n::dialog(dialog_id::SNAP_INTERVAL, "Cancel")],
            Self::TimeSignature => [i18n::dialog(dialog_id::TIME_SIGNATURE_EVENT, "Confirm"), i18n::dialog(dialog_id::TIME_SIGNATURE_EVENT, "Cancel")],
            Self::AirCrushInterval => [i18n::dialog(dialog_id::AIR_CRUSH_INTERVAL, "Confirm"), i18n::dialog(dialog_id::AIR_CRUSH_INTERVAL, "Cancel")],
        }
    }

    /// The entries of the numerator's list.
    fn numerators(self) -> &'static [&'static str] {
        if self == Self::TimeSignature {
            &BEAT_NUMERATORS
        } else {
            &NUMERATORS
        }
    }

    /// The entries of the denominator's list.
    fn denominators(self) -> &'static [&'static str] {
        if self == Self::TimeSignature {
            &BEAT_DENOMINATORS
        } else {
            &DENOMINATORS
        }
    }

    /// Whether the denominator's combo box can be typed in: in Time Signature (317) and Snap
    /// (319), so that arbitrary N-division snaps can be entered, but not in dialog 571.
    fn denominator_editable(self) -> bool {
        self != Self::AirCrushInterval
    }
}

/// The radio button checked in dialog 571.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    /// The fraction in the combo boxes.
    Custom,
    /// Only the head of the AIR-CRUSH is judged.
    HeadOnly,
    /// No judgments.
    NoPuts,
}

/// The select that holds dialog 571's denominator.
type DenominatorList = SelectState<&'static str>;

/// The denominator's combo box: an edit field with a drop-down list, or in dialog 571 a
/// drop-down list only.
enum Denominator {
    Edit(Entity<InputState>),
    List(Entity<DenominatorList>),
}

/// The dialog, a modal over the main window.
///
/// An editable combo box is native [`Input`] with a button that drops its list down as a
/// menu; Up and Down in it show the entry before or
/// after its text. Dialog 571's denominator is a [`Select`], its choices [`Radio`] buttons.
/// The overlay host moves the focus with Tab and Shift+Tab.
pub(super) struct FractionDialog {
    shell: WeakEntity<Shell>,
    pub(super) kind: Kind,
    /// Bar whose time signature Confirm sets; the cursor's when `None`.
    bar: Option<i32>,
    numerator: Entity<InputState>,
    denominator: Denominator,
    /// Dialog 571's checked radio button, and whether its combo boxes are enabled: only a click
    /// on a radio button disables them, so they start enabled whichever is checked.
    choice: Choice,
    combos: bool,
    /// Notes whose AIR-CRUSH interval Confirm in dialog 571 sets.
    targets: Vec<NotePath>,
    /// Why Confirm last rejected the fraction; shown under it until either field changes.
    error: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

impl fmt::Debug for FractionDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FractionDialog")
            .field("kind", &self.kind)
            .field("bar", &self.bar)
            .field("choice", &self.choice)
            .finish_non_exhaustive()
    }
}

impl FractionDialog {
    /// The dialog of `kind`; `event` is the double-clicked time signature it starts from.
    pub(super) fn new(
        shell: WeakEntity<Shell>,
        kind: Kind,
        event: Option<TimeSignature>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let (numerator, denominator) = match (kind, event) {
            (Kind::TimeSignature, Some(event)) => {
                (event.numerator.to_string(), event.denominator.to_string())
            }
            (Kind::Snap, _) => shell
                .read_with(context, |shell, _| {
                    (
                        shell.settings.custom_snap_numerator.clone(),
                        shell.settings.custom_snap_denominator.clone(),
                    )
                })
                .unwrap_or_else(|_| (SNAP_FIRST.0.to_owned(), SNAP_FIRST.1.to_owned())),
            (Kind::AirCrushInterval, _) => (SNAP_FIRST.0.to_owned(), SNAP_FIRST.1.to_owned()),
            (Kind::TimeSignature, None) => (BEAT_FIRST.0.to_owned(), BEAT_FIRST.1.to_owned()),
        };
        let fraction = (numerator.as_str(), denominator.as_str());
        Self::build(
            shell,
            kind,
            event.map(|event| event.bar),
            fraction,
            Choice::Custom,
            Vec::new(),
            window,
            context,
        )
    }

    /// Dialog 571 for the AIR-CRUSH `interval` of the clicked note, which Confirm sets on
    /// `targets`; `snap` fills the fraction when the interval is not Custom.
    fn crush_interval(
        shell: WeakEntity<Shell>,
        interval: i32,
        snap: i32,
        targets: Vec<NotePath>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let (choice, numerator, denominator) = crush_fraction(interval, snap);
        Self::build(
            shell,
            Kind::AirCrushInterval,
            None,
            (&numerator, &denominator),
            choice,
            targets,
            window,
            context,
        )
    }

    /// The dialog of `kind` with `numerator` over `denominator` in its combo boxes and the
    /// numerator's text selected, as the dialog manager leaves the field that gets the focus.
    #[expect(
        clippy::too_many_arguments,
        reason = "the parts of the dialog both constructors set"
    )]
    fn build(
        shell: WeakEntity<Shell>,
        kind: Kind,
        bar: Option<i32>,
        (numerator, denominator): (&str, &str),
        choice: Choice,
        targets: Vec<NotePath>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let field = |text: &str, window: &mut Window, context: &mut Context<Self>| {
            context.new(|context| {
                let mut field = InputState::new(window, context);
                field.set_value(text.to_owned(), window, context);
                field
            })
        };
        let numerator_field = field(numerator, window, context);
        crate::design::select_all_on_open(&numerator_field, window);
        let mut subscriptions = vec![Self::subscribe_field(&numerator_field, window, context)];
        let denominator = if kind.denominator_editable() {
            let edit = field(denominator, window, context);
            subscriptions.push(Self::subscribe_field(&edit, window, context));
            Denominator::Edit(edit)
        } else {
            let entries = kind.denominators();
            let selected = entries.iter().position(|&entry| entry == denominator);
            Denominator::List(context.new(|context| SelectState::new(entries.to_vec(), selected, context)))
        };
        Self {
            shell,
            kind,
            bar,
            numerator: numerator_field,
            denominator,
            choice,
            combos: true,
            targets,
            error: None,
            _subscriptions: subscriptions,
        }
    }

    /// Makes Enter in `field` press Confirm, and a change in it clear the error.
    fn subscribe_field(
        field: &Entity<InputState>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Subscription {
        context.subscribe_in(
            field,
            window,
            |this, _, event: &InputEvent, window, context| match event {
                InputEvent::PressEnter => this.finish(true, window, context),
                InputEvent::Change if this.error.is_some() => {
                    this.error = None;
                    context.notify();
                }
                _ => {}
            },
        )
    }

    /// The text of the denominator's combo box.
    fn denominator_text(&self, context: &App) -> String {
        match &self.denominator {
            Denominator::Edit(field) => field.read(context).value().to_string(),
            Denominator::List(list) => list
                .read(context)
                .selected_value()
                .map_or_else(String::new, |&entry| entry.to_owned()),
        }
    }

    /// Ends the dialog; with `confirm`, sets the snap, the time signature or the AIR-CRUSH
    /// interval from the fields first. Dialog 317 stays open with an inline error if either
    /// number is below 1. In dialog 571 a denominator of 0, which crashes Margrete, changes
    /// nothing.
    fn finish(&mut self, confirm: bool, window: &mut Window, context: &mut Context<Self>) {
        if confirm {
            let numerator = self.numerator.read(context).value().to_string();
            let denominator = self.denominator_text(context);
            match self.kind {
                Kind::Snap => {
                    let snap = snap_of(&numerator, &denominator);
                    self.shell
                        .update(context, |shell, context| {
                            shell.snap = snap;
                            shell.settings.custom_snap_numerator = numerator;
                            shell.settings.custom_snap_denominator = denominator;
                            shell.settings.snap_tick = snap;
                            shell.save_settings();
                            context.notify();
                        })
                        .ok();
                }
                Kind::TimeSignature => {
                    let (numerator, denominator) = (wtoi(&numerator), wtoi(&denominator));
                    if numerator < 0 {
                        self.error = Some(i18n::string(BEAT_TOO_SMALL).replace("%1", "0").into());
                        context.notify();
                        return;
                    }
                    if denominator < 1 {
                        self.error = Some(i18n::string(BEAT_TOO_SMALL).replace("%1", "1").into());
                        context.notify();
                        return;
                    }
                    let bar = self.bar;
                    self.shell
                        .update(context, |shell, context| {
                            shell.insert_time_signature(bar, numerator, denominator);
                            context.notify();
                        })
                        .ok();
                }
                Kind::AirCrushInterval => {
                    if let Some(interval) = crush_interval(self.choice, &numerator, &denominator) {
                        let targets = std::mem::take(&mut self.targets);
                        self.shell
                            .update(context, |shell, context| {
                                shell.set_crush_interval(&targets, interval);
                                context.notify();
                            })
                            .ok();
                    }
                }
            }
        }
        crate::design::close_dialog(window, context);
    }

    /// Shows `entry` in `field`, all selected, as picking it from the list does.
    fn show_entry(field: &Entity<InputState>, entry: &str, window: &mut Window, context: &mut App) {
        field.update(context, |field, context| {
            field.set_value(entry.to_owned(), window, context);
            field.select_all(window, context);
        });
    }

    /// An editable combo box: `field` with a button that drops down the list of `entries`.
    /// Up and Down in the field show the entry before or after its text.
    fn render_combo(
        &self,
        id: &'static str,
        field: &Entity<InputState>,
        entries: &'static [&'static str],
        context: &App,
    ) -> impl IntoElement + use<> {
        let enabled = self.combos;
        let menu_field = field.clone();
        let labels = entries.iter().copied().map(Into::into).collect();
        let drop_down =
            Select::dropdown(id, labels, &field.read(context).value(), move |i, window, context| {
                menu_field.update(context, |field, context| field.focus(window, context));
                Self::show_entry(&menu_field, entries[i], window, context);
            })
            .menu_min_w(px(LIST_MIN_WIDTH))
            .menu_max_h(px(LIST_MAX_HEIGHT))
            .disabled(!enabled);
        let edit = field.clone();
        div()
            .flex_1()
            .min_w_0()
            .on_key_down(move |event, window, context| {
                let key = event.keystroke.key.as_str();
                if enabled && matches!(key, "up" | "down") {
                    let entry = stepped_entry(entries, &edit.read(context).value(), key == "up");
                    Self::show_entry(&edit, entry, window, context);
                    context.stop_propagation();
                }
            })
            .child(Input::new(field).disabled(!enabled).suffix(drop_down))
    }

    /// The numerator and the denominator on one line, with a slash between them.
    fn render_fraction(&self, context: &App) -> impl IntoElement + use<> {
        let numerator = self.render_combo("snap-numerator-list", &self.numerator, self.kind.numerators(), context);
        let denominator = match &self.denominator {
            Denominator::Edit(field) => self
                .render_combo("snap-denominator-list", field, self.kind.denominators(), context)
                .into_any_element(),
            Denominator::List(list) => div()
                .flex_1()
                .min_w_0()
                .child(
                    Select::new(list, context)
                        .menu_max_h(px(LIST_MAX_HEIGHT))
                        .disabled(!self.combos),
                )
                .into_any_element(),
        };
        crate::chrome::row()
            .w_full()
            .gap_2()
            .tabular()
            .child(numerator)
            .child(
                div()
                    .flex_none()
                    .type_body()
                    .text_color(ui().text_muted)
                    .child("/"),
            )
            .child(denominator)
    }

    /// A radio button of dialog 571. A click checks it and enables the combo boxes only for
    /// Custom (`FUN_140004e70`).
    fn render_radio(&self, choice: Choice, label: &'static str, context: &mut Context<Self>) -> Toggle {
        Toggle::radio(("crush-radio", choice as usize))
            .label(label.replace('&', ""))
            .checked(self.choice == choice)
            .on_click(context.listener(move |this, _: &bool, _, context| {
                this.choice = choice;
                this.combos = choice == Choice::Custom;
                context.notify();
            }))
    }

    /// The controls above the footer: the prompt over the fraction and the space its error
    /// takes, or in dialog 571 the radio button Custom over the fraction and the other two
    /// under them.
    fn render_body(&self, context: &mut Context<Self>) -> impl IntoElement + use<> {
        let fraction = self.render_fraction(context);
        let card = crate::chrome::column()
            .p_4()
            .rounded(px(radius::CARD))
            .bg(ui().raised);
        if let Some(prompt) = self.kind.prompt() {
            card.gap_2p5()
                .child(div().type_metadata().child(prompt))
                .child(fraction)
                .when(self.kind == Kind::TimeSignature, |body| {
                    body.child(div().min_h_4().child(if let Some(error) = self.error.clone() {
                        crate::design::field_error(error).into_any_element()
                    } else {
                        div()
                            .type_metadata()
                            .text_color(ui().text_muted)
                            .child(i18n::ui(
                                "Numerator 0 suppresses barlines (MET 0)",
                                "分子 0 で小節線を非表示 (MET 0)",
                            ))
                            .into_any_element()
                    }))
                })
        } else {
            let [custom, head_only, no_puts] =
                RADIOS.map(|(choice, label)| self.render_radio(choice, label(), context));
            card.gap_3()
                .child(custom)
                .child(div().pl_6().child(fraction))
                .child(head_only)
                .child(no_puts)
        }
    }
}

impl Focusable for FractionDialog {
    fn focus_handle(&self, context: &App) -> FocusHandle {
        self.numerator.focus_handle(context)
    }
}

impl Render for FractionDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let [confirm, cancel] = self.kind.button_labels();
        let footer = crate::chrome::footer()
            .child(
                Button::new("snap-cancel")
                    .action()
                    .label(cancel)
                    .on_click(context.listener(|this, _, window, context| this.finish(false, window, context))),
            )
            .child(
                Button::new("snap-confirm")
                    .primary()
                    .action()
                    .label(confirm)
                    .on_click(context.listener(|this, _, window, context| this.finish(true, window, context))),
            );
        crate::chrome::column()
            .id("snap-dialog")
            .gap_6()
            .type_body()
            // Escape reaches the dialog only when no open list took it.
            .on_key_down(context.listener(|this, event: &KeyDownEvent, window, context| {
                if event.keystroke.key == "escape" {
                    context.stop_propagation();
                    this.finish(false, window, context);
                }
            }))
            .child(self.render_body(context))
            .child(footer)
    }
}

impl Shell {
    /// Opens the Snap grid interval or the Insert time signature event dialog over `window`.
    /// `event` is the time signature a double click opens it on (`FUN_1400ac1f0`).
    pub(super) fn open_fraction_dialog(
        &mut self,
        kind: Kind,
        event: Option<TimeSignature>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.show_fraction_dialog(kind, window, context, move |shell, window, context| {
            FractionDialog::new(shell, kind, event, window, context)
        });
    }

    /// Opens the AIR-CRUSH interval dialog for the `interval` of the clicked note over
    /// `window`; Confirm sets the interval on `targets` (`FUN_1400e4090`).
    pub(super) fn open_crush_interval_dialog(
        &mut self,
        interval: i32,
        targets: Vec<NotePath>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let snap = self.snap;
        self.show_fraction_dialog(
            Kind::AirCrushInterval,
            window,
            context,
            move |shell, window, context| {
                FractionDialog::crush_interval(shell, interval, snap, targets, window, context)
            },
        );
    }

    /// Opens the dialog of `kind` that `build` makes, which the main window then waits on.
    fn show_fraction_dialog(
        &mut self,
        kind: Kind,
        window: &mut Window,
        context: &mut Context<Self>,
        build: impl FnOnce(
            WeakEntity<Self>,
            &mut Window,
            &mut Context<FractionDialog>,
        ) -> FractionDialog
        + 'static,
    ) {
        let shell = context.entity().downgrade();
        self.open_dialog(
            DialogSpecification::modal(kind.title(), size::DIALOG_SM),
            window,
            context,
            |window, context| context.new(|context| build(shell, window, context)),
        );
    }

    /// Sets the time signature from `bar` on, the bar of the cursor when `None`, as one step
    /// of the history (`FUN_1400df9f0`, `FUN_1400ac1f0`). A numerator of `0` inserts a raw
    /// CHUNITHM `.c2s` `MET ... 0` barline-suppression event at the cursor (or `bar`).
    fn insert_time_signature(&mut self, bar: Option<i32>, numerator: i32, denominator: i32) {
        let cursor = Tick(self.cursor);
        let resolved_bar = bar.unwrap_or_else(|| self.chart.events.bar_at(cursor));
        super::record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                if bar.is_none() && numerator == 0 {
                    events::set_c2s_meter(chart, cursor, 0, denominator);
                } else {
                    events::set_time_signature(chart, resolved_bar, numerator, denominator);
                }
            },
        );
    }

    /// Sets the AIR-CRUSH interval of `targets` to `interval` as one step of the history
    /// (`FUN_1400e4090`).
    fn set_crush_interval(&mut self, targets: &[NotePath], interval: i32) {
        super::record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                attributes::set_crush_interval(chart, targets, interval);
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, crush_fraction, crush_interval, snap_of, wtoi};

    #[test]
    fn the_crush_interval_opens_as_a_reduced_fraction() {
        let custom = |numerator: &str, denominator: &str| {
            (Choice::Custom, numerator.to_owned(), denominator.to_owned())
        };
        // Measured under Wine: the sample's interval of 60 shows 1 over 32.
        assert_eq!(crush_fraction(60, 480), custom("1", "32"));
        assert_eq!(crush_fraction(1440, 480), custom("3", "4"));
        // A whole note and a half note are shown in quarters.
        assert_eq!(crush_fraction(1920, 480), custom("4", "4"));
        assert_eq!(crush_fraction(960, 480), custom("2", "4"));
        // 1920 / 384 is 5, which no entry begins with; 1920 / 320 is 6, which selects 64.
        assert_eq!(crush_fraction(384, 480), custom("1", ""));
        assert_eq!(crush_fraction(320, 480), custom("1", "64"));
        // Head only and No puts start from the snap.
        assert_eq!(
            crush_fraction(i32::MAX, 240),
            (Choice::HeadOnly, "1".to_owned(), "8".to_owned())
        );
        assert_eq!(
            crush_fraction(0, 0),
            (Choice::NoPuts, "0".to_owned(), "4".to_owned())
        );
    }

    #[test]
    fn confirm_turns_the_choice_into_an_interval() {
        assert_eq!(crush_interval(Choice::Custom, "1", "32"), Some(60));
        assert_eq!(crush_interval(Choice::Custom, "3", "240 *"), Some(24));
        assert_eq!(crush_interval(Choice::Custom, "1", ""), None);
        assert_eq!(crush_interval(Choice::HeadOnly, "1", ""), Some(i32::MAX));
        assert_eq!(crush_interval(Choice::NoPuts, "1", "4"), Some(0));
    }

    #[test]
    fn confirm_turns_the_fraction_into_ticks() {
        assert_eq!(snap_of("1", "4"), 480);
        assert_eq!(snap_of("3", "16"), 360);
        assert_eq!(snap_of("1", "1920 *"), 1);
        // Integer division, as in Margrete.
        assert_eq!(snap_of("1", "384"), 5);
        assert_eq!(snap_of("16", "1"), 30720);
    }

    #[test]
    fn a_numerator_that_is_not_a_positive_number_gives_a_snap_of_0() {
        assert_eq!(snap_of("", "4"), 0);
        assert_eq!(snap_of("abc", "4"), 0);
        assert_eq!(snap_of("-3", "4"), 0);
        assert_eq!(snap_of(" 2x", "4"), 960);
    }

    #[test]
    fn wtoi_reads_the_leading_number_and_clamps() {
        assert_eq!(wtoi("  +12ab"), 12);
        assert_eq!(wtoi("-7"), -7);
        assert_eq!(wtoi("99999999999"), i32::MAX);
        assert_eq!(wtoi("-99999999999"), i32::MIN);
        assert_eq!(wtoi("x1"), 0);
    }
}
