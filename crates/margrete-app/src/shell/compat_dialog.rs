//! The question Margrete asks after Open and Import when the chart is in compatibility mode:
//! whether to convert it to the UMIGURI NEXT format (`FUN_1400d3270`).
//!
//! Margrete builds the dialog itself, much like a task dialog: an information icon, an
//! instruction (string 565), its content (566), a check box (524) and the buttons Yes (`IDYES`)
//! and No (`IDNO`), with the file name as the title and no close button. Yes sets the chart's
//! `ex_version` to [`EX_VERSION_NEXT`]; with the check box ticked, Yes and No are remembered in
//! `ConvertNextChart` and the question is not asked again. The layout and the colors were
//! measured on the original running under Wine (`docs/rendering.md` §8).

// Rust guideline compliant 2026-10-09

use std::rc::Rc;

use gpui::{
    App, Bounds, FocusHandle, Focusable, KeyDownEvent, MouseButton, Pixels, WeakEntity, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px, rgb, size,
};
use margrete_model::EX_VERSION_NEXT;

use super::Shell;
use super::menubar::{BAR, TEXT, runs};
use crate::i18n;

/// The instruction, its content and the label of the check box (string table).
const INSTRUCTION: u16 = 565;
const CONTENT: u16 = 566;
const DONT_ASK: u16 = 524;
/// Labels of the buttons, `IDYES` and `IDNO`, which Windows draws in its own language.
const YES: &str = "Yes";
const NO: &str = "No";

/// Size of the window in pixels, its caption included.
const WINDOW: (f32, f32) = (418.0, 169.0);
/// Height of the caption Margrete draws itself, and the space left of its title.
const CAPTION: (f32, f32) = (22.0, 4.0);
/// Left and top of the information icon, and its size.
const ICON_AT: (f32, f32) = (19.0, 36.0);
const ICON_SIZE: f32 = 29.0;
/// Left of the instruction and of the content, and where their text ends on the right.
const TEXT_LEFT: f32 = 63.0;
const TEXT_RIGHT: f32 = 402.0;
/// Top, font size and line spacing of the instruction and of the content. The tops are of the
/// line boxes, so that the glyphs start where they were measured (at 38 and 82). The instruction
/// is a point smaller than measured because the system UI font draws taller capitals than Wine's.
const INSTRUCTION_TEXT: (f32, f32, f32) = (36.0, 13.0, 16.0);
const CONTENT_TEXT: (f32, f32, f32) = (81.0, 12.0, 13.0);
/// Left and top of the check box, its size, and the left and top of its label's line box.
const CHECK_AT: (f32, f32) = (20.0, 136.0);
pub(super) const CHECK_SIZE: f32 = 13.0;
const CHECK_LABEL: (f32, f32) = (39.0, 135.0);
/// Left and top of the Yes and No buttons, and their size.
const YES_AT: (f32, f32) = (228.0, 132.0);
const NO_AT: (f32, f32) = (318.0, 132.0);
const BUTTON_SIZE: (f32, f32) = (84.0, 22.0);

/// Fill of the buttons.
const FIELD: u32 = 0x38_3838;
/// Frame of the check box and color of its mark.
pub(super) const CHECK_COLORS: (u32, u32) = (0x70_7070, 0xd6_d6d6);
/// Runs of the check mark, from the check box's top left corner.
pub(super) const CHECK_MARK: [(u8, u8, u8); 8] =
    [(9, 4, 1), (8, 5, 2), (3, 6, 1), (7, 6, 2), (3, 7, 2), (6, 7, 2), (4, 8, 3), (5, 9, 1)];
/// Fill and rim of the information icon, and the color of its "i".
const ICON_COLORS: (u32, u32, u32) = (0x34_65a4, 0x49_75ad, 0xff_ffff);
/// Runs of the "i" from the icon's top left corner: the dot, the top serif, the stem and the
/// bottom serif. Drawn after Wine's icon, which the port cannot ship.
const ICON_LETTER: [(u8, u8, u8); 15] = [
    (15, 6, 2),
    (15, 7, 2),
    (13, 11, 4),
    (15, 12, 2),
    (15, 13, 2),
    (15, 14, 2),
    (15, 15, 2),
    (15, 16, 2),
    (15, 17, 2),
    (15, 18, 2),
    (15, 19, 2),
    (15, 20, 2),
    (15, 21, 2),
    (15, 22, 4),
    (15, 23, 4),
];

/// The answer remembered in `ConvertNextChart` when the check box was ticked
/// (`DAT_140406704`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum ConvertNextChart {
    /// Ask after every Open and Import (0).
    #[default]
    Ask,
    /// Convert without asking (1): Yes with the check box ticked.
    Always,
    /// Never convert or ask (2): No with the check box ticked.
    Never,
}

impl ConvertNextChart {
    /// The answer a `ConvertNextChart` value stands for: 0 asks, 1 converts and any other value
    /// leaves the chart alone, as `FUN_1400d3270` tests it.
    pub(super) fn from_setting(value: i32) -> Self {
        match value {
            0 => Self::Ask,
            1 => Self::Always,
            _ => Self::Never,
        }
    }

    /// The `ConvertNextChart` value of the answer.
    pub(super) fn to_setting(self) -> i32 {
        match self {
            Self::Ask => 0,
            Self::Always => 1,
            Self::Never => 2,
        }
    }
}

/// What follows an Open or Import of a chart whose `ex_version` is `ex_version`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Conversion {
    /// Nothing: the chart is in the UMIGURI NEXT format, or the answer is No for good.
    Keep,
    /// Convert the chart without asking.
    Convert,
    /// Ask the question.
    Ask,
}

/// What `FUN_1400d3270` does for a chart with `ex_version`, given the remembered answer.
pub(super) fn conversion(ex_version: i32, remembered: ConvertNextChart) -> Conversion {
    match remembered {
        _ if ex_version == EX_VERSION_NEXT => Conversion::Keep,
        ConvertNextChart::Ask => Conversion::Ask,
        ConvertNextChart::Always => Conversion::Convert,
        ConvertNextChart::Never => Conversion::Keep,
    }
}

/// The question, in a window of its own that the main window waits on.
#[derive(Debug)]
pub(super) struct CompatDialog {
    shell: WeakEntity<Shell>,
    title: String,
    dont_ask: bool,
    focus: FocusHandle,
}

impl CompatDialog {
    fn new(shell: WeakEntity<Shell>, title: String, cx: &mut Context<Self>) -> Self {
        Self { shell, title, dont_ask: false, focus: cx.focus_handle() }
    }

    /// Options of the dialog's window, centered on `parent`. Like the Snap grid interval dialog,
    /// the window draws its own caption, as Margrete does.
    fn window_options(title: &str, parent: Bounds<Pixels>) -> WindowOptions {
        let size = size(px(WINDOW.0), px(WINDOW.1));
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(title.to_owned().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    /// Ends the dialog with Yes (`Some(true)`), No (`Some(false)`) or neither (`None`, as Esc
    /// does), which changes nothing.
    fn finish(&self, answer: Option<bool>, window: &mut Window, cx: &mut Context<Self>) {
        let dont_ask = self.dont_ask;
        if let Some(yes) = answer {
            self.shell
                .update(cx, |shell, cx| {
                    if yes {
                        shell.convert_to_next();
                    }
                    if dont_ask {
                        let answer = if yes { ConvertNextChart::Always } else { ConvertNextChart::Never };
                        shell.settings.convert_next_chart = answer.to_setting();
                    }
                    cx.notify();
                })
                .ok();
        }
        window.remove_window();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Esc closes the dialog without an answer. Enter did too under Wine: the chart kept its
        // `ex_version`; whether Margrete takes it as No, which matters only with the check box
        // ticked, was not observed.
        if matches!(event.keystroke.key.as_str(), "escape" | "enter") {
            self.finish(None, window, cx);
        }
    }

    /// A push button: the label centered on a flat fill, with no frame and no hover change, as
    /// measured.
    fn render_button(at: (f32, f32), label: &'static str, yes: bool, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(label)
            .absolute()
            .left(px(at.0))
            .top(px(at.1))
            .w(px(BUTTON_SIZE.0))
            .h(px(BUTTON_SIZE.1))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(FIELD))
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| this.finish(Some(yes), window, cx)))
    }

    /// The check box and its label; a click on either ticks or clears it.
    fn render_check(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mark = self.dont_ask.then(|| runs(&CHECK_MARK, rgb(CHECK_COLORS.1)));
        let check_box = div()
            .absolute()
            .left(px(CHECK_AT.0))
            .top(px(CHECK_AT.1))
            .size(px(CHECK_SIZE))
            .border_1()
            .border_color(rgb(CHECK_COLORS.0));
        div()
            .id("compat-check")
            .absolute()
            .inset_0()
            .child(check_box)
            .child(div().absolute().left(px(CHECK_AT.0)).top(px(CHECK_AT.1)).children(mark.into_iter().flatten()))
            .child(
                div().absolute().left(px(CHECK_LABEL.0)).top(px(CHECK_LABEL.1)).whitespace_nowrap().child(i18n::string(DONT_ASK)),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.dont_ask = !this.dont_ask;
                cx.notify();
            }))
    }
}

/// The information icon: a blue disc with a lighter rim and a white "i", drawn after Wine's.
fn render_icon() -> impl IntoElement {
    let (fill, rim, letter) = ICON_COLORS;
    div()
        .absolute()
        .left(px(ICON_AT.0))
        .top(px(ICON_AT.1))
        .size(px(ICON_SIZE))
        .rounded_full()
        .border_1()
        .border_color(rgb(rim))
        .bg(rgb(fill))
        .children(runs(&ICON_LETTER, rgb(letter)))
}

/// A block of wrapped text at the left of the text column.
fn render_text(text: &'static str, (top, font, line): (f32, f32, f32)) -> impl IntoElement {
    div()
        .absolute()
        .left(px(TEXT_LEFT))
        .top(px(top))
        .w(px(TEXT_RIGHT - TEXT_LEFT))
        .text_size(px(font))
        .line_height(px(line))
        .child(text)
}

impl Focusable for CompatDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for CompatDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Everything is placed in window coordinates, the caption included.
        let caption = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(CAPTION.0))
            .pl(px(CAPTION.1))
            .flex()
            .items_center()
            .text_color(rgb(TEXT.1))
            .child(self.title.clone())
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move());
        div()
            .id("compat-dialog")
            .relative()
            .size_full()
            .bg(rgb(BAR))
            .text_color(rgb(TEXT.0))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(caption)
            .child(render_icon())
            .child(render_text(i18n::string(INSTRUCTION), INSTRUCTION_TEXT))
            .child(render_text(i18n::string(CONTENT), CONTENT_TEXT))
            .child(self.render_check(cx))
            .child(Self::render_button(YES_AT, YES, true, cx))
            .child(Self::render_button(NO_AT, NO, false, cx))
    }
}

impl Shell {
    /// After Open or Import of a chart from a file named `name`: converts the chart, asks
    /// whether to, or does nothing, as the remembered answer says (`FUN_1400d3270`). The
    /// question is asked once the window is drawn, as it may not exist yet.
    pub(super) fn offer_conversion(&mut self, name: String) {
        match conversion(self.chart.meta.ex_version, ConvertNextChart::from_setting(self.settings.convert_next_chart)) {
            Conversion::Keep => {}
            Conversion::Convert => self.convert_to_next(),
            Conversion::Ask => self.question = Some(name),
        }
    }

    /// Turns compatibility mode off. Margrete sets the field without an undo step and without
    /// marking the document modified.
    fn convert_to_next(&mut self) {
        Rc::make_mut(&mut self.chart).meta.ex_version = EX_VERSION_NEXT;
    }

    /// Opens the question titled `title` centered on `window`, which then waits on it.
    pub(super) fn open_compat_dialog(&mut self, title: String, window: &Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let opened = cx.open_window(CompatDialog::window_options(&title, window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| CompatDialog::new(shell, title, cx));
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
}

#[cfg(test)]
mod tests {
    use super::{Conversion, ConvertNextChart, conversion};

    #[test]
    fn a_chart_in_compatibility_mode_gets_the_question_until_an_answer_is_remembered() {
        assert_eq!(conversion(0, ConvertNextChart::Ask), Conversion::Ask);
        assert_eq!(conversion(0, ConvertNextChart::Always), Conversion::Convert);
        assert_eq!(conversion(0, ConvertNextChart::Never), Conversion::Keep);
        // Any value but 1 is compatibility mode.
        assert_eq!(conversion(2, ConvertNextChart::Ask), Conversion::Ask);
    }

    #[test]
    fn a_chart_in_the_next_format_is_left_alone() {
        for remembered in [ConvertNextChart::Ask, ConvertNextChart::Always, ConvertNextChart::Never] {
            assert_eq!(conversion(1, remembered), Conversion::Keep);
        }
    }
}
