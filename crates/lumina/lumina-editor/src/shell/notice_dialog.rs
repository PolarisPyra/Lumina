//! The notice a play command gives for a chart that was never saved: its music cannot play
//! (`FUN_1400e1640`, shown by `FUN_1400c0360`).
//!
//! Margrete builds it like the compatibility question: an instruction (string 526), its content
//! (525), a check box (524) and an OK button. However it is closed, a ticked check box is
//! remembered under `DontShowMeThisDialogAgain` and the notice is not shown again; playback
//! starts once it is closed. The notice is a modal in the main window, titled with the
//! instruction.

// Rust guideline compliant 2026-11-28

use crate::button::Button;
use crate::toggle::Toggle;
use gpui::{App, FocusHandle, Focusable, KeyDownEvent, WeakEntity, Window, div, prelude::*, px};

use super::Shell;
use super::playback::PlayFrom;
use crate::design::{Section, TypeScale as _, size, ui};
use crate::i18n;

/// The OK button's label, which Windows draws in its own language.
const OK: &str = "OK";
/// The instruction, its content and the check box's label (string table).
const INSTRUCTION: u16 = 526;
const CONTENT: u16 = 525;
const DONT_SHOW: u16 = 524;

/// The notice, a modal over the main window, which waits on it.
///
/// The check box and the OK button are native; the overlay host
/// moves the focus between them with Tab and Shift+Tab.
#[derive(Debug)]
pub(super) struct NoticeDialog {
    shell: WeakEntity<Shell>,
    from: PlayFrom,
    dont_show: bool,
    focus: FocusHandle,
}

impl NoticeDialog {
    /// Closes the notice by OK, Enter or Esc, which all do the same, and starts playback.
    fn finish(&self, window: &mut Window, context: &mut Context<Self>) {
        let (dont_show, from) = (self.dont_show, self.from);
        self.shell
            .update(context, |shell, context| {
                shell.settings.hide_unsaved_notice |= dont_show;
                shell.dialog = None;
                shell.start_playback(from, context);
                context.notify();
            })
            .ok();
        crate::design::close_dialog(window, context);
    }

    /// Esc closes the notice from any control; Enter does while no control has the focus (a
    /// focused button or check box takes Enter itself).
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => {}
            "enter" if self.focus.is_focused(window) => {}
            _ => return,
        }
        context.stop_propagation();
        self.finish(window, context);
    }
}

impl Focusable for NoticeDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for NoticeDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let label = i18n::string(DONT_SHOW);
        let toggle_row = crate::chrome::row()
            .w_full()
            .min_h(px(size::FIELD))
            .justify_between()
            .gap_4()
            .child(div().type_body().child(label))
            .child(
                Toggle::switch("notice-check")
                    .accessibility_label(label.into())
                    .checked(self.dont_show)
                    .on_click(context.listener(|this, checked: &bool, _, context| {
                        this.dont_show = *checked;
                        context.notify();
                    })),
            );
        let body = Section::new(div())
            .child(
                div()
                    .text_color(ui().text_secondary)
                    .child(i18n::string(CONTENT)),
            )
            .child(toggle_row);
        let footer = crate::chrome::footer().child(
            Button::new("notice-ok")
                .primary()
                .action()
                .label(OK)
                .on_click(context.listener(|this, _, window, context| this.finish(window, context))),
        );
        crate::chrome::column()
            .id("notice-dialog")
            .gap_6()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(context.listener(Self::on_key_down))
            .child(body)
            .child(footer)
    }
}

impl Shell {
    /// Shows the notice before playing as `from` says, as a modal over `window`, which then
    /// waits on it.
    pub(super) fn open_notice_dialog(
        &mut self,
        from: PlayFrom,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let shell = context.entity().downgrade();
        let specification = crate::design::DialogSpecification::modal(i18n::string(INSTRUCTION), size::DIALOG_SM);
        self.open_dialog(specification, window, context, |_, context| {
            context.new(|context| NoticeDialog {
                shell,
                from,
                dont_show: false,
                focus: context.focus_handle(),
            })
        });
    }
}
