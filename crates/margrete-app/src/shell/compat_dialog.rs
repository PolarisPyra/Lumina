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
    App, Bounds, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, Pixels, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px, rgb,
    size,
};
use margrete_model::EX_VERSION_NEXT;

use super::Shell;
use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG,
    SURFACE, SURFACE_BORDER, TRAY_BG, runs,
};
use super::snap_dialog::{CAPTION, DIALOG_RADIUS, dialog_frame};
use crate::i18n;

/// The instruction, its content and the label of the check box (string table).
const INSTRUCTION: u16 = 565;
const CONTENT: u16 = 566;
const DONT_ASK: u16 = 524;
/// Labels of the buttons, `IDYES` and `IDNO`, which Windows draws in its own language.
const YES: &str = "Yes";
const NO: &str = "No";

/// Size of the window in pixels, its caption included.
const WINDOW: (f32, f32) = (440.0, 202.0);
/// Size of the check box (shared with `image_dialog`).
pub(super) const CHECK_SIZE: f32 = 13.0;
/// Frame of the check box and color of its mark (shared with `image_dialog`).
pub(super) const CHECK_COLORS: (u32, u32) = (SURFACE_BORDER, ACCENT_INK);
/// Runs of the check mark, from the check box's top left corner.
pub(super) const CHECK_MARK: [(u8, u8, u8); 8] =
    [(9, 4, 1), (8, 5, 2), (3, 6, 1), (7, 6, 2), (3, 7, 2), (6, 7, 2), (4, 8, 3), (5, 9, 1)];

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

    /// A unified modern rounded action button.
    fn render_button(label: &'static str, yes: bool, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(label)
            .min_w(px(86.0))
            .h(px(30.0))
            .px(px(14.0))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .bg(rgb(PILL_BG))
            .border_color(rgb(SURFACE_BORDER))
            .text_size(px(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(INK_PRIMARY))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|s| s.bg(rgb(PRESSED_BG)))
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| this.finish(Some(yes), window, cx)))
    }

    /// The check box and its label; a click on either ticks or clears it.
    fn render_check(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mark = self.dont_ask.then(|| runs(&CHECK_MARK, rgb(CHECK_COLORS.1)));
        div()
            .id("compat-check")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.dont_ask = !this.dont_ask;
                cx.notify();
            }))
            .child(
                div()
                    .relative()
                    .size(px(CHECK_SIZE))
                    .rounded(px(4.0))
                    .bg(rgb(if self.dont_ask { ACCENT_BG } else { TRAY_BG }))
                    .border_1()
                    .border_color(rgb(if self.dont_ask { ACCENT_BORDER } else { CHECK_COLORS.0 }))
                    .children(mark.into_iter().flatten()),
            )
            .child(div().text_size(px(12.0)).text_color(rgb(INK_PRIMARY)).whitespace_nowrap().child(i18n::string(DONT_ASK)))
    }
}

/// Neutral grey information badge matching [`super::prompt`].
fn render_icon() -> impl IntoElement {
    div()
        .flex_shrink_0()
        .size(px(32.0))
        .rounded_full()
        .bg(rgb(ACCENT_BG))
        .border_1()
        .border_color(rgb(ACCENT_BORDER))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(16.0))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(ACCENT_INK))
        .child("i")
}

impl Focusable for CompatDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for CompatDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let caption = div()
            .w_full()
            .h(px(CAPTION.0))
            .px(px(CAPTION.1))
            .rounded_t(px(DIALOG_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_b_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .items_center()
            .text_size(px(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(INK_PRIMARY))
            .child(self.title.clone())
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move());
        let body = div()
            .flex_1()
            .px(px(18.0))
            .py(px(14.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(14.0))
            .child(render_icon())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(ACCENT_INK))
                            .child(i18n::string(INSTRUCTION)),
                    )
                    .child(div().text_size(px(12.0)).text_color(rgb(INK_MUTED)).child(i18n::string(CONTENT))),
            );
        let footer = div()
            .w_full()
            .px(px(16.0))
            .py(px(12.0))
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(self.render_check(cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(Self::render_button(YES, true, cx))
                    .child(Self::render_button(NO, false, cx)),
            );
        div()
            .id("compat-dialog")
            .relative()
            .size_full()
            .rounded(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .flex()
            .flex_col()
            .text_color(rgb(INK_PRIMARY))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(caption)
            .child(body)
            .child(footer)
            .child(dialog_frame())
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
