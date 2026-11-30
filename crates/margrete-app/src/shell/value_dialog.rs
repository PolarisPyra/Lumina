//! The dialogs that ask for one real number in an edit field with an up-down control.
//!
//! - Dialog 316, "Insert BPM change event" (`CDialogInsertBPMEvent`), which Insert > BPM Change
//!   Event opens.
//! - Dialog 318, "Insert scroll speed change event" (`CDialogInsertTimelineSpeedEvent`), which
//!   Insert > Scroll Speed Change Event opens, and dialog 515, "Insert note speed change event"
//!   (`CDialogInsertNoteSpeedEvent`), which Insert > Note Speed Change Event opens; the two
//!   behave the same.
//! - Dialog 329, "Scale time of notes" (`CDialogTransScale`), which Transform > Scale Time opens;
//!   it starts at `1.00`, accepts values from `0.125` up (`FUN_1400430d0`), and scales the
//!   selected notes in time.
//!
//! The field opens with the value at the cursor (or `1.00` for Scale Time) as `%.2f`. Confirm
//! accepts only digits and `.` (and `-` for the speeds and scale), reads the text as `atof` does,
//! clamps it (or rejects values below `0.125` for Scale Time) and stores it as an `f32`
//! (`FUN_14003ac50`, `FUN_14003d0c0`, `FUN_1400430d0`); the main window then sets the event at
//! the cursor (`FUN_1400df9f0`) or scales the selected notes (`FUN_1400e0ac0`). The up-down
//! control steps a whole-number position of its own, as `msctls_updown32` with `UDS_SETBUDDYINT`
//! does. The dialog is a kit modal in the main window; a rejected value shows
//! as an inline error under the field instead of a message box.

use std::fmt;

use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::dialog::DialogFooter;
use gpui::component::input::{InputEvent, InputState, NumberInput, NumberInputEvent, StepAction};
use gpui::component::{Sizable as _, v_flex};
use gpui::{
    App, Entity, FocusHandle, Focusable, KeyDownEvent, SharedString, Subscription, WeakEntity, Window, div, prelude::*,
};
use margrete_edit::{events, transform};
use margrete_model::Tick;

use super::Shell;
use crate::i18n;
use crate::kit::{ActionButton as _, TypeScale as _, size};

/// What Confirm shows when the field holds a character it does not accept (string 424).
const NOT_A_NUMBER: u16 = 424;
/// What Confirm in dialog 329 shows when the scale is below [`SCALE_MIN`] (string 425).
const TOO_SMALL: u16 = 425;
/// Lowest scale factor Transform > Scale Time accepts (`DAT_1403985f4`, `FUN_1400430d0`).
const SCALE_MIN: f32 = 0.125;
/// Highest value Confirm keeps (`DAT_140398778`), and the lowest for the speeds
/// (`DAT_140398848`); the lowest BPM is 0.
const VALUE_LIMIT: f64 = 10_000_000.0;

/// The event a dialog sets: the cursor's for the Insert commands, the double-clicked one's
/// for NoteDblClk (`FUN_1400ac1f0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Target {
    /// Tick of the event.
    pub(super) tick: Tick,
    /// Timeline of a scroll-speed event; the others ignore it.
    pub(super) timeline: i32,
}

/// Which of the four dialogs it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// Insert BPM change event (316).
    Bpm,
    /// Insert scroll speed change event (318), for the timeline of the view.
    ScrollSpeed,
    /// Insert note speed change event (515).
    NoteSpeed,
    /// Scale time of notes (329).
    ScaleTime,
}

impl Kind {
    /// The dialog template.
    fn template(self) -> u16 {
        match self {
            Self::Bpm => 316,
            Self::ScrollSpeed => 318,
            Self::NoteSpeed => 515,
            Self::ScaleTime => 329,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Bpm => i18n::dialog(316, "Insert BPM change event"),
            Self::ScrollSpeed => i18n::dialog(318, "Insert scroll speed change event"),
            Self::NoteSpeed => i18n::dialog(515, "Insert note speed change event"),
            Self::ScaleTime => i18n::dialog(329, "Scale time of notes"),
        }
    }

    /// The label of the field.
    fn prompt(self) -> &'static str {
        match self {
            Self::Bpm => i18n::dialog(316, "BPM:"),
            Self::ScrollSpeed => i18n::dialog(318, "Speed ratio:"),
            Self::NoteSpeed => i18n::dialog(515, "Speed ratio:"),
            Self::ScaleTime => i18n::dialog(329, "Scale:"),
        }
    }

    /// The range of the up-down control (`UDM_SETRANGE32` in `FUN_14003ab80`, `FUN_14003cff0`,
    /// and `FUN_140043000`).
    fn range(self) -> (i32, i32) {
        match self {
            Self::Bpm => (1, 1000),
            _ => (-1024, 1024),
        }
    }

    /// The lowest value Confirm keeps for event dialogs.
    fn floor(self) -> f64 {
        match self {
            Self::Bpm => 0.0,
            _ => -VALUE_LIMIT,
        }
    }

    /// Whether Confirm accepts `c` in the field.
    fn accepts(self, c: char) -> bool {
        c.is_ascii_digit() || c == '.' || (c == '-' && self != Self::Bpm)
    }
}

/// Reason Confirm rejected the text in the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParseError {
    /// A character outside the allowed set appeared.
    NotANumber,
    /// Scale Time was given a factor below [`SCALE_MIN`].
    TooSmall,
}

/// The value Confirm takes from `text`, or the reason it rejected it.
fn parse_value(kind: Kind, text: &str) -> Result<f32, ParseError> {
    if !text.chars().all(|c| kind.accepts(c)) {
        return Err(ParseError::NotANumber);
    }
    #[expect(clippy::cast_possible_truncation, reason = "the dialog stores the value as a float, as Margrete does")]
    if kind == Kind::ScaleTime {
        let value = atof(text) as f32;
        return if value >= SCALE_MIN { Ok(value) } else { Err(ParseError::TooSmall) };
    }
    #[expect(clippy::cast_possible_truncation, reason = "the dialog stores the value as a float, as Margrete does")]
    Ok(atof(text).min(VALUE_LIMIT).max(kind.floor()) as f32)
}

/// The number at the start of `text` as the C runtime's `atof` reads it, for text of digits,
/// `.` and `-`: a sign, digits and a fraction, or 0 if there is no number.
fn atof(text: &str) -> f64 {
    let sign = usize::from(text.starts_with('-'));
    let digits = |from: usize| text[from..].bytes().take_while(u8::is_ascii_digit).count();
    let mut end = sign + digits(sign);
    if text[end..].starts_with('.') {
        end += 1 + digits(end + 1);
    }
    text[..end].parse().unwrap_or(0.0)
}

/// The position the up-down control reads from `text`: the number if the whole text is one and
/// it is within `range`.
pub(super) fn updown_value(text: &str, (min, max): (i32, i32)) -> Option<i32> {
    text.trim_start().parse::<i32>().ok().filter(|value| (min..=max).contains(value))
}

/// The text the field opens with (`%.2f`).
fn shown(value: f32) -> String {
    format!("{:.2}", f64::from(value))
}

/// The dialog, a kit modal over the main window.
///
/// The field is gpui-kit's [`NumberInput`]: its stepper and the Up and Down keys step the
/// whole-number position of the up-down control (`UDS_SETBUDDYINT`), and Enter in it confirms.
/// The kit's [`Root`](gpui::component::Root) moves the focus with Tab and Shift+Tab.
pub(super) struct ValueDialog {
    shell: WeakEntity<Shell>,
    kind: Kind,
    target: Target,
    field: Entity<InputState>,
    /// Position of the up-down control.
    position: i32,
    /// Why Confirm last rejected the field; shown under it until the text changes.
    error: Option<SharedString>,
    _subscriptions: [Subscription; 2],
}

impl fmt::Debug for ValueDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValueDialog").field("kind", &self.kind).field("target", &self.target).finish_non_exhaustive()
    }
}

impl ValueDialog {
    fn new(
        shell: WeakEntity<Shell>,
        kind: Kind,
        target: Target,
        value: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (min, max) = kind.range();
        #[expect(clippy::cast_possible_truncation, reason = "`UDM_SETPOS32` takes the value cast to an int")]
        let position = (value as i32).clamp(min, max);
        let field = cx.new(|cx| {
            let mut field = InputState::new(window, cx);
            field.set_value(shown(value), window, cx);
            field
        });
        crate::kit::select_all_on_open(&field, window);
        let subscriptions = [
            cx.subscribe_in(&field, window, |this, _, event: &NumberInputEvent, window, cx| {
                let NumberInputEvent::Step(action) = event;
                this.step(if *action == StepAction::Increment { 1 } else { -1 }, window, cx);
            }),
            cx.subscribe_in(&field, window, |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => this.finish(true, window, cx),
                InputEvent::Change if this.error.is_some() => {
                    this.error = None;
                    cx.notify();
                }
                _ => {}
            }),
        ];
        Self { shell, kind, target, field, position, error: None, _subscriptions: subscriptions }
    }

    /// Steps the up-down control by `by` within its range and writes its position into the
    /// field. A field the control cannot read steps from its last position.
    fn step(&mut self, by: i32, window: &mut Window, cx: &mut Context<Self>) {
        let (min, max) = self.kind.range();
        if let Some(value) = updown_value(&self.field.read(cx).value(), (min, max)) {
            self.position = value;
        }
        self.position = (self.position + by).clamp(min, max);
        let text = self.position.to_string();
        self.field.update(cx, |field, cx| field.set_value(text, window, cx));
    }

    /// Ends the dialog; with `confirm`, sets the event or scales the selection from the field
    /// first. An invalid or too-small value keeps the dialog open with an inline error.
    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm {
            let value = match parse_value(self.kind, &self.field.read(cx).value()) {
                Ok(value) => value,
                Err(error) => {
                    self.error = Some(match error {
                        ParseError::NotANumber => i18n::string(NOT_A_NUMBER).into(),
                        ParseError::TooSmall => i18n::string(TOO_SMALL).replace("%1", "0.125").into(),
                    });
                    cx.notify();
                    return;
                }
            };
            let (kind, target) = (self.kind, self.target);
            self.shell
                .update(cx, |shell, cx| {
                    if kind == Kind::ScaleTime {
                        shell.scale_selection_time(value);
                    } else {
                        shell.set_event_value(kind, target, value);
                    }
                    cx.notify();
                })
                .ok();
        }
        crate::kit::close_dialog(window, cx);
    }
}

impl Focusable for ValueDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.field.focus_handle(cx)
    }
}

impl Render for ValueDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let template = self.kind.template();
        let field = v_flex()
            .gap_2()
            .child(div().type_meta().child(self.kind.prompt()))
            .child(NumberInput::new(&self.field).small().tabular())
            .children(self.error.clone().map(crate::kit::field_error));
        let footer = DialogFooter::new()
            .child(
                Button::new("value-cancel")
                    .action()
                    .label(i18n::dialog(template, "Cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(false, window, cx))),
            )
            .child(
                Button::new("value-confirm")
                    .primary()
                    .action()
                    .label(i18n::dialog(template, "Confirm"))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(true, window, cx))),
            );
        v_flex()
            .id("value-dialog")
            .gap_6()
            .type_body()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.finish(false, window, cx);
                }
            }))
            .child(field)
            .child(footer)
    }
}

impl Shell {
    /// Opens the dialog of `kind` over `window` with the value in effect at the cursor
    /// (`FUN_1400df9f0`).
    pub(super) fn open_value_dialog(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        let target = Target { tick: Tick(self.cursor), timeline: self.timeline };
        let list = &self.chart.events;
        let value = match kind {
            Kind::Bpm => events::bpm_at(list, target.tick),
            Kind::ScrollSpeed => events::scroll_speed_at(list, target.tick, target.timeline),
            Kind::NoteSpeed => events::note_speed_at(list, target.tick),
            Kind::ScaleTime => 1.0,
        };
        self.open_value_dialog_on(kind, target, value, window, cx);
    }

    /// Opens the dialog of `kind` over `window` with `value` in its field; Confirm sets
    /// the event at `target` (or scales the selected notes for [`Kind::ScaleTime`]).
    pub(super) fn open_value_dialog_on(
        &mut self,
        kind: Kind,
        target: Target,
        value: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[expect(clippy::cast_possible_truncation, reason = "the dialog holds the value as a float, as Margrete does")]
        let value = value as f32;
        let shell = cx.entity().downgrade();
        self.open_dialog(crate::kit::DialogSpec::modal(kind.title(), size::DIALOG_SM), window, cx, |window, cx| {
            cx.new(|cx| ValueDialog::new(shell, kind, target, value, window, cx))
        });
    }

    /// Sets the event of `kind` at `target` to `value`, as one step of the history.
    fn set_event_value(&mut self, kind: Kind, target: Target, value: f32) {
        let (Target { tick, timeline }, value) = (target, f64::from(value));
        super::record(&mut self.history, &mut self.chart, &mut self.links, |chart| match kind {
            Kind::Bpm => events::set_bpm(chart, tick, value),
            Kind::ScrollSpeed => events::set_scroll_speed(chart, tick, timeline, value),
            Kind::NoteSpeed => events::set_note_speed(chart, tick, value),
            Kind::ScaleTime => {}
        });
    }

    /// Transform > Scale Time (`FUN_1400e0ac0` case `0x8052`): scales the selected notes in
    /// time by `factor` as one step of the history.
    fn scale_selection_time(&mut self, factor: f32) {
        super::record(&mut self.history, &mut self.chart, &mut self.links, |chart| {
            transform::scale_time(chart, &self.selection, factor);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, ParseError, atof, parse_value, shown, updown_value};

    #[test]
    fn atof_reads_the_leading_number() {
        assert_eq!(atof("120.50"), 120.5);
        assert_eq!(atof("1.2.3"), 1.2);
        assert_eq!(atof("-.5"), -0.5);
        assert_eq!(atof("5-3"), 5.0);
        assert_eq!(atof(""), 0.0);
        assert_eq!(atof("-"), 0.0);
        assert_eq!(atof("."), 0.0);
    }

    #[test]
    fn confirm_rejects_other_characters_and_clamps() {
        assert_eq!(parse_value(Kind::Bpm, "150"), Ok(150.0));
        assert_eq!(parse_value(Kind::Bpm, "-1"), Err(ParseError::NotANumber));
        assert_eq!(parse_value(Kind::Bpm, "1e3"), Err(ParseError::NotANumber));
        assert_eq!(parse_value(Kind::Bpm, "1 "), Err(ParseError::NotANumber));
        assert_eq!(parse_value(Kind::Bpm, ""), Ok(0.0));
        assert_eq!(parse_value(Kind::Bpm, "99999999"), Ok(10_000_000.0));
        assert_eq!(parse_value(Kind::NoteSpeed, "-2.5"), Ok(-2.5));
        assert_eq!(parse_value(Kind::ScrollSpeed, "-99999999"), Ok(-10_000_000.0));
        assert_eq!(parse_value(Kind::Bpm, "0.1"), Ok(0.1_f32));
        assert_eq!(parse_value(Kind::ScaleTime, "0.125"), Ok(0.125_f32));
        assert_eq!(parse_value(Kind::ScaleTime, "2.5"), Ok(2.5_f32));
        assert_eq!(parse_value(Kind::ScaleTime, "0.124"), Err(ParseError::TooSmall));
        assert_eq!(parse_value(Kind::ScaleTime, "-1"), Err(ParseError::TooSmall));
        assert_eq!(parse_value(Kind::ScaleTime, "abc"), Err(ParseError::NotANumber));
    }

    #[test]
    fn the_updown_control_reads_only_whole_numbers_in_range() {
        assert_eq!(updown_value("120", (1, 1000)), Some(120));
        assert_eq!(updown_value(" 7", (1, 1000)), Some(7));
        assert_eq!(updown_value("120.00", (1, 1000)), None);
        assert_eq!(updown_value("0", (1, 1000)), None);
        assert_eq!(updown_value("-1024", (-1024, 1024)), Some(-1024));
    }

    #[test]
    fn the_field_shows_two_decimals() {
        assert_eq!(shown(120.0), "120.00");
        assert_eq!(shown(0.1), "0.10");
        assert_eq!(shown(-1.5), "-1.50");
        // An exact tie rounds to even, as the current C runtime does; an older one, which
        // Margrete may have linked statically, rounds it away from zero (not checked).
        assert_eq!(shown(0.125), "0.12");
    }
}
