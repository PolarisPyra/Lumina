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
//! does. The dialog is a modal in the main window; a rejected value shows
//! as an inline error under the field instead of a message box.

use std::fmt;

use crate::button::Button;
use crate::input::{Input, InputEvent, InputState, Step};
use gpui::{
    App, Entity, FocusHandle, Focusable, KeyDownEvent, SharedString, Subscription, WeakEntity,
    Window, div, prelude::*, px,
};
use lumina_editing::{events, transform};
use chunithm_fumen::model::Tick;

use super::Shell;
use crate::design::{TypeScale as _, radius, size, ui};
use crate::i18n::{self, dialog_id};

/// What Confirm shows when the field holds a character it does not accept (string 424).
const NOT_A_NUMBER: u16 = 424;
/// What Confirm in dialog 329 shows when the scale is below [`SCALE_MIN`] (string 425).
const TOO_SMALL: u16 = 425;
/// Lowest scale factor Transform > Scale Time accepts (`DAT_1403985f4`, `FUN_1400430d0`).
const SCALE_MIN: f32 = 0.125;
/// Highest value Confirm keeps (`DAT_140398778`), and the lowest for the speeds
/// (`DAT_140398848`); the lowest BPM is 0.
const VALUE_LIMIT: f64 = 10_000_000.0;
/// Ranges of the up-down controls (`UDM_SETRANGE32`): of the BPM, and of the speeds and the scale.
const BPM_STEPPER_RANGE: (i32, i32) = (1, 1000);
const RATIO_STEPPER_RANGE: (i32, i32) = (-1024, 1024);

/// The event a dialog sets: the cursor's for the Insert commands, the double-clicked one's
/// for NoteDblClk (`FUN_1400ac1f0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Target {
    /// Tick of the event.
    pub(super) tick: Tick,
    /// Timeline of a scroll-speed event; the others ignore it.
    pub(super) timeline: i32,
    /// Duration in model ticks for a note-speed (`DCM`) event (`0` = step change).
    pub(super) duration: i32,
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
            Self::Bpm => dialog_id::BPM_EVENT,
            Self::ScrollSpeed => dialog_id::SCROLL_SPEED_EVENT,
            Self::NoteSpeed => dialog_id::NOTE_SPEED_EVENT,
            Self::ScaleTime => dialog_id::SCALE_TIME,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Bpm => i18n::dialog(dialog_id::BPM_EVENT, "Insert BPM change event"),
            Self::ScrollSpeed => i18n::dialog(dialog_id::SCROLL_SPEED_EVENT, "Insert scroll speed change event"),
            Self::NoteSpeed => i18n::dialog(dialog_id::NOTE_SPEED_EVENT, "Insert note speed change event"),
            Self::ScaleTime => i18n::dialog(dialog_id::SCALE_TIME, "Scale time of notes"),
        }
    }

    /// The label of the field.
    fn prompt(self) -> &'static str {
        match self {
            Self::Bpm => i18n::dialog(dialog_id::BPM_EVENT, "BPM:"),
            Self::ScrollSpeed => i18n::dialog(dialog_id::SCROLL_SPEED_EVENT, "Speed ratio:"),
            Self::NoteSpeed => i18n::dialog(dialog_id::NOTE_SPEED_EVENT, "Speed ratio:"),
            Self::ScaleTime => i18n::dialog(dialog_id::SCALE_TIME, "Scale:"),
        }
    }

    /// The range of the up-down control (`UDM_SETRANGE32` in `FUN_14003ab80`, `FUN_14003cff0`,
    /// and `FUN_140043000`).
    fn range(self) -> (i32, i32) {
        match self {
            Self::Bpm => BPM_STEPPER_RANGE,
            _ => RATIO_STEPPER_RANGE,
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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the dialog stores the value as a float, as Margrete does"
    )]
    if kind == Kind::ScaleTime {
        let value = atof(text) as f32;
        return if value >= SCALE_MIN {
            Ok(value)
        } else {
            Err(ParseError::TooSmall)
        };
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the dialog stores the value as a float, as Margrete does"
    )]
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
    text.trim_start()
        .parse::<i32>()
        .ok()
        .filter(|value| (min..=max).contains(value))
}

/// Parses a non-negative tick duration for [`Kind::NoteSpeed`] (`DCM`); empty text gives `0`.
fn parse_duration(text: &str) -> Result<i32, ParseError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(0);
    }
    if !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::NotANumber);
    }
    Ok(trimmed.parse::<i64>().map_or(i32::MAX, |v| i32::try_from(v).unwrap_or(i32::MAX)))
}

/// The text the field opens with (`%.2f`).
fn shown(value: f32) -> String {
    format!("{:.2}", f64::from(value))
}

/// The dialog, a modal over the main window.
///
/// The field is native numeric input: its stepper and the Up and Down keys step the
/// whole-number position of the up-down control (`UDS_SETBUDDYINT`), and Enter in it confirms.
/// The overlay host moves the focus with Tab and Shift+Tab.
pub(super) struct ValueDialog {
    shell: WeakEntity<Shell>,
    kind: Kind,
    target: Target,
    field: Entity<InputState>,
    /// Optional tick-duration field shown for [`Kind::NoteSpeed`] (`DCM` intervals).
    duration_field: Option<Entity<InputState>>,
    /// Position of the up-down control.
    position: i32,
    /// Position of the duration stepper.
    duration_position: i32,
    /// Why Confirm last rejected the field; shown under it until the text changes.
    error: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

impl fmt::Debug for ValueDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValueDialog")
            .field("kind", &self.kind)
            .field("target", &self.target)
            .finish_non_exhaustive()
    }
}

impl ValueDialog {
    fn new(
        shell: WeakEntity<Shell>,
        kind: Kind,
        target: Target,
        value: f32,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let (min, max) = kind.range();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "`UDM_SETPOS32` takes the value cast to an int"
        )]
        let position = (value as i32).clamp(min, max);
        let field = context.new(|context| {
            let mut field = InputState::new(window, context);
            field.set_value(shown(value), window, context);
            field
        });
        crate::design::select_all_on_open(&field, window);
        let mut subscriptions = vec![
            context.subscribe_in(&field, window, |this, _, action: &Step, window, context| {
                this.step(if matches!(action, Step::Up) { 1 } else { -1 }, window, context);
            }),
            context.subscribe_in(&field, window, |this, _, event: &InputEvent, window, context| {
                match event {
                    InputEvent::PressEnter => this.finish(true, window, context),
                    InputEvent::Change if this.error.is_some() => {
                        this.error = None;
                        context.notify();
                    }
                    _ => {}
                }
            }),
        ];
        let duration_position = target.duration.max(0);
        let duration_field = if kind == Kind::NoteSpeed {
            let df = context.new(|context| {
                let mut input = InputState::new(window, context);
                input.set_value(duration_position.to_string(), window, context);
                input
            });
            subscriptions.push(context.subscribe_in(&df, window, |this, _, action: &Step, window, context| {
                this.step_duration(if matches!(action, Step::Up) { 120 } else { -120 }, window, context);
            }));
            subscriptions.push(context.subscribe_in(&df, window, |this, _, event: &InputEvent, window, context| {
                match event {
                    InputEvent::PressEnter => this.finish(true, window, context),
                    InputEvent::Change if this.error.is_some() => {
                        this.error = None;
                        context.notify();
                    }
                    _ => {}
                }
            }));
            Some(df)
        } else {
            None
        };
        Self {
            shell,
            kind,
            target,
            field,
            duration_field,
            position,
            duration_position,
            error: None,
            _subscriptions: subscriptions,
        }
    }

    /// Steps the up-down control by `by` within its range and writes its position into the
    /// field. A field the control cannot read steps from its last position.
    fn step(&mut self, by: i32, window: &mut Window, context: &mut Context<Self>) {
        let (min, max) = self.kind.range();
        if let Some(value) = updown_value(&self.field.read(context).value(), (min, max)) {
            self.position = value;
        }
        self.position = (self.position + by).clamp(min, max);
        let text = self.position.to_string();
        self.field
            .update(context, |field, context| field.set_value(text, window, context));
    }

    /// Steps the `DCM` duration field in ticks (non-negative).
    fn step_duration(&mut self, by: i32, window: &mut Window, context: &mut Context<Self>) {
        let Some(df) = &self.duration_field else {
            return;
        };
        if let Some(value) = updown_value(&df.read(context).value(), (0, i32::MAX)) {
            self.duration_position = value;
        }
        self.duration_position = self.duration_position.saturating_add(by).max(0);
        let text = self.duration_position.to_string();
        df.update(context, |field, context| field.set_value(text, window, context));
    }

    /// Ends the dialog; with `confirm`, sets the event or scales the selection from the field
    /// first. An invalid or too-small value keeps the dialog open with an inline error.
    fn finish(&mut self, confirm: bool, window: &mut Window, context: &mut Context<Self>) {
        if confirm {
            let value = match parse_value(self.kind, &self.field.read(context).value()) {
                Ok(value) => value,
                Err(error) => {
                    self.error = Some(match error {
                        ParseError::NotANumber => i18n::string(NOT_A_NUMBER).into(),
                        ParseError::TooSmall => {
                            i18n::string(TOO_SMALL).replace("%1", "0.125").into()
                        }
                    });
                    context.notify();
                    return;
                }
            };
            let duration = if let Some(df) = &self.duration_field {
                match parse_duration(&df.read(context).value()) {
                    Ok(ticks) => ticks,
                    Err(_) => {
                        self.error = Some(i18n::string(NOT_A_NUMBER).into());
                        context.notify();
                        return;
                    }
                }
            } else {
                0
            };
            let (kind, mut target) = (self.kind, self.target);
            target.duration = duration;
            self.shell
                .update(context, |shell, context| {
                    if kind == Kind::ScaleTime {
                        shell.scale_selection_time(value);
                    } else {
                        shell.set_event_value(kind, target, value);
                    }
                    context.notify();
                })
                .ok();
        }
        crate::design::close_dialog(window, context);
    }
}

impl Focusable for ValueDialog {
    fn focus_handle(&self, context: &App) -> FocusHandle {
        self.field.focus_handle(context)
    }
}

impl Render for ValueDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let template = self.kind.template();
        let field = crate::chrome::column()
            .p_4()
            .gap_2p5()
            .rounded(px(radius::CARD))
            .bg(ui().raised)
            .child(div().type_metadata().child(self.kind.prompt()))
            .child(Input::number(&self.field).tabular())
            .children(self.duration_field.as_ref().map(|duration_field| {
                crate::chrome::column()
                    .pt_2()
                    .gap_2p5()
                    .child(div().type_metadata().child(i18n::ui(
                        "Duration (ticks, 0 = step):",
                        "長さ (tick, 0 = 即時):",
                    )))
                    .child(Input::number(duration_field).tabular())
            }))
            .children(self.error.clone().map(crate::design::field_error));
        let footer = crate::chrome::footer()
            .child(
                Button::new("value-cancel")
                    .action()
                    .label(i18n::dialog(template, "Cancel"))
                    .on_click(context.listener(|this, _, window, context| this.finish(false, window, context))),
            )
            .child(
                Button::new("value-confirm")
                    .primary()
                    .action()
                    .label(i18n::dialog(template, "Confirm"))
                    .on_click(context.listener(|this, _, window, context| this.finish(true, window, context))),
            );
        crate::chrome::column()
            .id("value-dialog")
            .gap_6()
            .type_body()
            .capture_key_down(context.listener(|this, event: &KeyDownEvent, window, context| {
                if event.keystroke.key == "escape" {
                    context.stop_propagation();
                    this.finish(false, window, context);
                }
            }))
            .child(field)
            .child(footer)
    }
}

impl Shell {
    /// Opens the dialog of `kind` over `window` with the value in effect at the cursor
    /// (`FUN_1400df9f0`).
    pub(super) fn open_value_dialog(
        &mut self,
        kind: Kind,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let mut target = Target {
            tick: Tick(self.cursor),
            timeline: self.timeline,
            duration: 0,
        };
        let list = &self.chart.events;
        let value = match kind {
            Kind::Bpm => events::bpm_at(list, target.tick),
            Kind::ScrollSpeed => events::scroll_speed_at(list, target.tick, target.timeline),
            Kind::NoteSpeed => {
                let (speed, duration) = events::note_speed_event_at(list, target.tick);
                target.duration = duration;
                speed
            }
            Kind::ScaleTime => 1.0,
        };
        self.open_value_dialog_on(kind, target, value, window, context);
    }

    /// Opens the dialog of `kind` over `window` with `value` in its field; Confirm sets
    /// the event at `target` (or scales the selected notes for [`Kind::ScaleTime`]).
    pub(super) fn open_value_dialog_on(
        &mut self,
        kind: Kind,
        target: Target,
        value: f64,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the dialog holds the value as a float, as Margrete does"
        )]
        let value = value as f32;
        let shell = context.entity().downgrade();
        self.open_dialog(
            crate::design::DialogSpecification::modal(kind.title(), size::DIALOG_SM),
            window,
            context,
            |window, context| context.new(|context| ValueDialog::new(shell, kind, target, value, window, context)),
        );
    }

    /// Sets the event of `kind` at `target` to `value`, as one step of the history.
    fn set_event_value(&mut self, kind: Kind, target: Target, value: f32) {
        let (Target { tick, timeline, duration }, value) = (target, f64::from(value));
        super::record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| match kind {
                Kind::Bpm => events::set_bpm(chart, tick, value),
                Kind::ScrollSpeed => events::set_scroll_speed(chart, tick, timeline, value),
                Kind::NoteSpeed => events::set_note_speed_with_duration(chart, tick, duration, value),
                Kind::ScaleTime => {}
            },
        );
    }

    /// Transform > Scale Time (`FUN_1400e0ac0` case `0x8052`): scales the selected notes in
    /// time by `factor` as one step of the history.
    fn scale_selection_time(&mut self, factor: f32) {
        super::record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                transform::scale_time(chart, &self.selection, factor);
            },
        );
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
        assert_eq!(
            parse_value(Kind::ScrollSpeed, "-99999999"),
            Ok(-10_000_000.0)
        );
        assert_eq!(parse_value(Kind::Bpm, "0.1"), Ok(0.1_f32));
        assert_eq!(parse_value(Kind::ScaleTime, "0.125"), Ok(0.125_f32));
        assert_eq!(parse_value(Kind::ScaleTime, "2.5"), Ok(2.5_f32));
        assert_eq!(
            parse_value(Kind::ScaleTime, "0.124"),
            Err(ParseError::TooSmall)
        );
        assert_eq!(
            parse_value(Kind::ScaleTime, "-1"),
            Err(ParseError::TooSmall)
        );
        assert_eq!(
            parse_value(Kind::ScaleTime, "abc"),
            Err(ParseError::NotANumber)
        );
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

    #[test]
    fn duration_parses_non_negative_ticks() {
        use super::parse_duration;

        assert_eq!(parse_duration(""), Ok(0));
        assert_eq!(parse_duration("0"), Ok(0));
        assert_eq!(parse_duration(" 480 "), Ok(480));
        assert_eq!(parse_duration("-10"), Err(ParseError::NotANumber));
        assert_eq!(parse_duration("1.5"), Err(ParseError::NotANumber));
    }
}
