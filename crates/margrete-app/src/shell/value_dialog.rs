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
//! does. The layout is the template's, in dialog units; the colors and the up-down control were
//! measured on the original running under Wine (`docs/rendering.md` §8).

// Rust guideline compliant 2026-10-09


use gpui::{
    App, Bounds, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, Pixels, PromptLevel, Size, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px, rgb,
    size,
};
use margrete_edit::{events, transform};
use margrete_model::Tick;

use super::Shell;
use super::menubar::{
    ACCENT_BORDER, CHROME_BG, CHROME_BORDER, DIVIDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG, SURFACE,
    SURFACE_BORDER, TRAY_BG, runs,
};
use super::snap_dialog::{
    BUTTON_SIZE, CAPTION, DIALOG_RADIUS, Edit, LINE_SPACING, dlu_x, dlu_y, dialog_frame, edit_line, render_caption,
};
use crate::i18n;

/// What Confirm shows when the field holds a character it does not accept (string 424).
const NOT_A_NUMBER: u16 = 424;
/// What Confirm in dialog 329 shows when the scale is below [`SCALE_MIN`] (string 425).
const TOO_SMALL: u16 = 425;
/// Lowest scale factor Transform > Scale Time accepts (`DAT_1403985f4`, `FUN_1400430d0`).
const SCALE_MIN: f32 = 0.125;
/// Highest value Confirm keeps (`DAT_140398778`), and the lowest for the speeds
/// (`DAT_140398848`); the lowest BPM is 0.
const VALUE_LIMIT: f64 = 10_000_000.0;

/// Size of the dialog's client area in dialog units (templates 316, 318 and 515).
const CLIENT: (i32, i32) = (205, 58);
/// Left and top in dialog units of the static text.
const PROMPT_AT: (i32, i32) = (12, 15);
/// Left, top, width and height in dialog units of the edit field (1001) as the template places
/// it, before the up-down control takes the right end of it.
const EDIT_AT: (i32, i32, i32, i32) = (48, 12, 144, 12);
/// Left and top in dialog units of the Confirm (`IDOK`) and Cancel (`IDCANCEL`) buttons.
const CONFIRM_AT: (i32, i32) = (90, 36);
const CANCEL_AT: (i32, i32) = (144, 36);

/// Width of the up-down control (1005) and how far it reaches back over the edit field's right
/// border. `UDS_AUTOBUDDY | UDS_ALIGNRIGHT` narrows the edit field by the width and puts the
/// control at its new right end; measured under Wine.
pub(super) const UPDOWN_WIDTH: f32 = 16.0;
pub(super) const UPDOWN_OVERLAP: f32 = 2.0;
/// Rows of the line between the up-down control's halves, as top and height; a press above
/// its top steps up.
pub(super) const UPDOWN_LINE: (f32, f32) = (9.0, 2.0);
/// Runs of the arrows of the up-down control, within it.
pub(super) const UP_ARROW: [(u8, u8, u8); 3] = [(8, 3, 1), (7, 4, 3), (6, 5, 5)];
pub(super) const DOWN_ARROW: [(u8, u8, u8); 3] = [(6, 14, 5), (7, 15, 3), (8, 16, 1)];
/// Space left of the edit field's text, and the top and height of its selection.
pub(super) const EDIT_TEXT: f32 = 6.0;
pub(super) const EDIT_LINE: (f32, f32) = (3.0, 14.0);
/// Border of the edit field with the focus and without it.
pub(super) const EDIT_FRAME: (u32, u32) = (ACCENT_BORDER, SURFACE_BORDER);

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

    /// The text of the static control and its width and height in dialog units.
    fn prompt(self) -> (&'static str, i32, i32) {
        match self {
            Self::Bpm => (i18n::dialog(316, "BPM:"), 17, 8),
            Self::ScrollSpeed => (i18n::dialog(318, "Speed ratio:"), 30, 21),
            Self::NoteSpeed => (i18n::dialog(515, "Speed ratio:"), 30, 21),
            Self::ScaleTime => (i18n::dialog(329, "Scale:"), 24, 8),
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

/// Size of the dialog's client area in pixels.
fn client_size() -> Size<Pixels> {
    size(px(dlu_x(CLIENT.0)), px(dlu_y(CLIENT.1)))
}

/// The controls of the dialog that take the focus, in tab order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Edit,
    Confirm,
    Cancel,
}

impl Field {
    const ORDER: [Self; 3] = [Self::Edit, Self::Confirm, Self::Cancel];

    /// The next control in tab order, or the previous one if `back`.
    fn step(self, back: bool) -> Self {
        let index = Self::ORDER.iter().position(|&field| field == self).unwrap_or(0);
        let count = Self::ORDER.len();
        Self::ORDER[if back { (index + count - 1) % count } else { (index + 1) % count }]
    }
}

/// The dialog, in a window of its own that the main window waits on.
#[derive(Debug)]
pub(super) struct ValueDialog {
    shell: WeakEntity<Shell>,
    kind: Kind,
    target: Target,
    edit: Edit,
    /// Position of the up-down control.
    position: i32,
    focused: Field,
    focus: FocusHandle,
}

impl ValueDialog {
    fn new(shell: WeakEntity<Shell>, kind: Kind, target: Target, value: f32, cx: &mut Context<Self>) -> Self {
        let (min, max) = kind.range();
        #[expect(clippy::cast_possible_truncation, reason = "`UDM_SETPOS32` takes the value cast to an int")]
        let position = (value as i32).clamp(min, max);
        Self {
            shell,
            kind,
            target,
            edit: Edit::selected(&shown(value)),
            position,
            focused: Field::Edit,
            focus: cx.focus_handle(),
        }
    }

    fn window_options(kind: Kind, parent: Bounds<Pixels>) -> WindowOptions {
        let client = client_size();
        let size = size(client.width, px(CAPTION.0) + client.height);
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(kind.title().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    /// Steps the up-down control by `by` within its range and writes its position into the
    /// field, caret first. A field the control cannot read steps from its last position.
    fn step(&mut self, by: i32) {
        let (min, max) = self.kind.range();
        if let Some(value) = updown_value(&self.edit.text, (min, max)) {
            self.position = value;
        }
        self.position = (self.position + by).clamp(min, max);
        self.edit = Edit::selected(&self.position.to_string());
        self.edit.move_to(0, false);
    }

    /// Ends the dialog; with `confirm`, sets the event or scales the selection from the field
    /// first. An invalid or too-small value keeps the dialog open with a warning.
    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm {
            let value = match parse_value(self.kind, &self.edit.text) {
                Ok(value) => value,
                Err(ParseError::NotANumber) => {
                    drop(window.prompt(PromptLevel::Warning, i18n::string(NOT_A_NUMBER), None, &["OK"], cx));
                    return;
                }
                Err(ParseError::TooSmall) => {
                    let message = i18n::string(TOO_SMALL).replace("%1", "0.125");
                    drop(window.prompt(PromptLevel::Warning, &message, None, &["OK"], cx));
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
        window.remove_window();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let (key, shift) = (keystroke.key.as_str(), keystroke.modifiers.shift);
        let editing = self.focused == Field::Edit;
        match key {
            "tab" => {
                self.focused = self.focused.step(shift);
                if self.focused == Field::Edit {
                    self.edit = Edit::selected(&self.edit.text);
                }
            }
            "enter" => self.finish(self.focused != Field::Cancel, window, cx),
            "escape" => self.finish(false, window, cx),
            "space" if !editing => self.finish(self.focused == Field::Confirm, window, cx),
            // `UDS_ARROWKEYS`: the up-down control takes Up and Down from its buddy.
            "up" if editing => self.step(1),
            "down" if editing => self.step(-1),
            _ if editing => {
                if !self.edit.key(key, shift)
                    && let Some(typed) =
                        keystroke.key_char.as_deref().filter(|_| !keystroke.modifiers.control && !keystroke.modifiers.alt)
                {
                    self.edit.insert(typed);
                }
            }
            _ => return,
        }
        cx.notify();
    }

    /// The edit field with a modern recessed dark well and subtle border lift on focus.
    fn render_edit(&self, width: f32, height: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focused == Field::Edit;
        let outer = if focused { EDIT_FRAME.0 } else { EDIT_FRAME.1 };
        div()
            .id("value-edit")
            .absolute()
            .left(px(dlu_x(EDIT_AT.0)))
            .top(px(dlu_y(EDIT_AT.1)))
            .w(px(width))
            .h(px(height))
            .rounded_l(px(5.0))
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(outer))
            .cursor_text()
            .child(div().absolute().left(px(EDIT_TEXT)).top(px(EDIT_LINE.0)).child(edit_line(&self.edit, focused, EDIT_LINE.1)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.focused = Field::Edit;
                    let end = this.edit.text.chars().count();
                    this.edit.move_to(end, false);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// The up-down stepper control at the right end of the edit field.
    fn render_updown(left: f32, height: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let top = dlu_y(EDIT_AT.1);
        let half = |top: f32, bottom: f32| div().absolute().left(px(1.0)).right(px(1.0)).top(px(top)).bottom(px(bottom));
        div()
            .id("value-updown")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(UPDOWN_WIDTH))
            .h(px(height))
            .rounded_r(px(5.0))
            .overflow_hidden()
            .bg(rgb(SURFACE_BORDER))
            .cursor_pointer()
            .child(half(1.0, height - UPDOWN_LINE.0).bg(rgb(PILL_BG)).hover(|h| h.bg(rgb(HOVER_BG))))
            .child(half(UPDOWN_LINE.0, height - UPDOWN_LINE.0 - UPDOWN_LINE.1).bg(rgb(DIVIDER)))
            .child(half(UPDOWN_LINE.0 + UPDOWN_LINE.1, 1.0).bg(rgb(PILL_BG)).hover(|h| h.bg(rgb(HOVER_BG))))
            .children(runs(&UP_ARROW, rgb(INK_MUTED)))
            .children(runs(&DOWN_ARROW, rgb(INK_MUTED)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    let up = f32::from(event.position.y) - CAPTION.0 - top < UPDOWN_LINE.0 + 1.0;
                    this.step(if up { 1 } else { -1 });
                    this.focused = Field::Edit;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// A push button with the unified modern dialog style.
    fn render_button(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let ((left, top), label) = match field {
            Field::Confirm => (CONFIRM_AT, i18n::dialog(self.kind.template(), "Confirm")),
            _ => (CANCEL_AT, i18n::dialog(self.kind.template(), "Cancel")),
        };
        div()
            .id(("value-button", field as usize))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(BUTTON_SIZE.0)))
            .h(px(dlu_y(BUTTON_SIZE.1)))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .border_1()
            .bg(rgb(PILL_BG))
            .border_color(rgb(SURFACE_BORDER))
            .text_color(rgb(INK_PRIMARY))
            .font_weight(FontWeight::MEDIUM)
            .hover(|button| button.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|button| button.bg(rgb(PRESSED_BG)))
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.focused = field;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.finish(field == Field::Confirm, window, cx)))
    }
}

impl Focusable for ValueDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ValueDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (text, width, height) = self.kind.prompt();
        let prompt = div()
            .absolute()
            .left(px(dlu_x(PROMPT_AT.0)))
            .top(px(dlu_y(PROMPT_AT.1)))
            .w(px(dlu_x(width)))
            .h(px(dlu_y(height)))
            .line_height(px(LINE_SPACING))
            .text_color(rgb(INK_MUTED))
            .child(text);
        let edit_width = dlu_x(EDIT_AT.2) - UPDOWN_WIDTH;
        let edit_height = dlu_y(EDIT_AT.3);
        let edit = self.render_edit(edit_width, edit_height, cx).into_any_element();
        let updown = Self::render_updown(dlu_x(EDIT_AT.0) + edit_width - UPDOWN_OVERLAP, edit_height, cx).into_any_element();
        // Whichever has the focus paints last over the columns they share.
        let (under, over) = if self.focused == Field::Edit { (edit, updown) } else { (updown, edit) };
        let footer = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(dlu_y(CONFIRM_AT.1) - 10.0))
            .bottom_0()
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER));
        let client = div()
            .relative()
            .w(client_size().width)
            .h(client_size().height)
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .child(prompt)
            .child(under)
            .child(over)
            .child(footer)
            .child(self.render_button(Field::Confirm, cx))
            .child(self.render_button(Field::Cancel, cx));
        div()
            .id("value-dialog")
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
            .child(render_caption(self.kind.title(), |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .child(dialog_frame())
    }
}

impl Shell {
    /// Opens the dialog of `kind` centered on `window`, which then waits on it, with the value
    /// in effect at the cursor (`FUN_1400df9f0`).
    pub(super) fn open_value_dialog(&mut self, kind: Kind, window: &Window, cx: &mut Context<Self>) {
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

    /// Opens the dialog of `kind` centered on `window` with `value` in its field; Confirm sets
    /// the event at `target` (or scales the selected notes for [`Kind::ScaleTime`]).
    pub(super) fn open_value_dialog_on(
        &mut self,
        kind: Kind,
        target: Target,
        value: f64,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        #[expect(clippy::cast_possible_truncation, reason = "the dialog holds the value as a float, as Margrete does")]
        let value = value as f32;
        let shell = cx.entity().downgrade();
        let opened = cx.open_window(ValueDialog::window_options(kind, window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| ValueDialog::new(shell, kind, target, value, cx));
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
    use super::{Kind, ParseError, atof, client_size, dlu_x, parse_value, shown, updown_value};
    use gpui::{px, size};

    #[test]
    fn the_template_maps_to_the_pixels_measured_under_wine() {
        assert_eq!(client_size(), size(px(359.0), px(102.0)));
        // The edit field starts at 84 and the up-down control at 318.
        assert_eq!(dlu_x(48), 84.0);
        assert_eq!(dlu_x(48) + dlu_x(144) - 16.0 - 2.0, 318.0);
    }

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
