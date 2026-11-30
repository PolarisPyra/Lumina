//! The question Margrete asks after Open and Import when the chart is in compatibility mode:
//! whether to convert it to the UMIGURI NEXT format (`FUN_1400d3270`).
//!
//! Margrete builds the dialog itself, much like a task dialog: an instruction (string 565), its
//! content (566), a check box (524) and the buttons Yes (`IDYES`) and No (`IDNO`), with the file
//! name as the title and no close button. Yes sets the chart's `ex_version` to
//! [`EX_VERSION_NEXT`]; with the check box ticked, Yes and No are remembered in
//! `ConvertNextChart` and the question is not asked again. The question is a kit modal in the
//! main window, titled with the instruction; the file name heads its body.

// Rust guideline compliant 2026-11-28

use std::rc::Rc;

use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::checkbox::Checkbox;
use gpui::component::dialog::DialogFooter;
use gpui::component::{Sizable as _, v_flex};
use gpui::{App, FocusHandle, Focusable, KeyDownEvent, SharedString, WeakEntity, Window, div, prelude::*};
use margrete_model::EX_VERSION_NEXT;

use super::Shell;
use crate::i18n;
use crate::kit::{ActionButton as _, TypeScale as _, size, ui};

/// The instruction, its content and the label of the check box (string table).
const INSTRUCTION: u16 = 565;
const CONTENT: u16 = 566;
const DONT_ASK: u16 = 524;
/// Labels of the buttons, `IDYES` and `IDNO`, which Windows draws in its own language.
const YES: &str = "Yes";
const NO: &str = "No";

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

/// The question, a kit modal over the main window, which waits on it.
///
/// The check box and the buttons are gpui-kit's; the kit's [`Root`](gpui::component::Root) moves
/// the focus between them with Tab and Shift+Tab.
#[derive(Debug)]
pub(super) struct CompatDialog {
    shell: WeakEntity<Shell>,
    /// Name of the opened file, which Margrete shows as the title.
    file: SharedString,
    dont_ask: bool,
    focus: FocusHandle,
}

impl CompatDialog {
    fn new(shell: WeakEntity<Shell>, file: String, cx: &mut Context<Self>) -> Self {
        Self { shell, file: file.into(), dont_ask: false, focus: cx.focus_handle() }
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
        crate::kit::close_dialog(window, cx);
    }

    /// Esc closes the dialog without an answer from any control; Enter does while no control
    /// has the focus (a focused button or check box takes Enter itself).
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Enter closed the dialog without an answer under Wine too: the chart kept its
        // `ex_version`; whether Margrete takes it as No, which matters only with the check box
        // ticked, was not observed.
        match event.keystroke.key.as_str() {
            "escape" => {}
            "enter" if self.focus.is_focused(window) => {}
            _ => return,
        }
        cx.stop_propagation();
        self.finish(None, window, cx);
    }
}

impl Focusable for CompatDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for CompatDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let check =
            Checkbox::new("compat-check").small().label(i18n::string(DONT_ASK)).checked(self.dont_ask).on_click(
                cx.listener(|this, checked: &bool, _, cx| {
                    this.dont_ask = *checked;
                    cx.notify();
                }),
            );
        let body = v_flex()
            .gap_4()
            .child(
                v_flex()
                    .gap_1()
                    .child(div().type_meta().truncate().child(self.file.clone()))
                    .child(div().text_color(ui().text_secondary).child(i18n::string(CONTENT))),
            )
            .child(check);
        let answer = |id: &'static str, label: &'static str, yes: bool| {
            Button::new(id)
                .action()
                .label(label)
                .on_click(cx.listener(move |this, _, window, cx| this.finish(Some(yes), window, cx)))
        };
        let footer =
            DialogFooter::new().child(answer("compat-no", NO, false)).child(answer("compat-yes", YES, true).primary());
        v_flex()
            .id("compat-dialog")
            .gap_6()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::on_key_down))
            .child(body)
            .child(footer)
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

    /// Asks the question about the file named `file` as a modal over `window`, which then waits
    /// on it.
    pub(super) fn open_compat_dialog(&mut self, file: String, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let spec = crate::kit::DialogSpec::modal(i18n::string(INSTRUCTION), size::DIALOG_MD);
        self.open_dialog(spec, window, cx, |_, cx| cx.new(|cx| CompatDialog::new(shell, file, cx)));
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
