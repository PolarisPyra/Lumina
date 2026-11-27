//! The notice a play command gives for a chart that was never saved: its music cannot play
//! (`FUN_1400e1640`, shown by `FUN_1400c0360`).
//!
//! Margrete builds it like the compatibility question: a warning icon, an instruction (string
//! 526), its content (525), a check box (524) and an OK button, titled "Margrete", with a close
//! button. However it is closed, a ticked check box is remembered under
//! `DontShowMeThisDialogAgain` and the notice is not shown again; playback starts once it is
//! closed. The layout and the colors were measured on the original running under Wine
//! (`research/wine/shots/orig-play-notice-crop.png`, `docs/rendering.md` §8).

// Rust guideline compliant 2026-10-09

use gpui::{
    App, Bounds, FocusHandle, Focusable, FontWeight, KeyDownEvent, Pixels, WeakEntity, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px, rgb, size,
};

use super::Shell;
use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG,
    SURFACE, SURFACE_BORDER, TRAY_BG, runs,
};
use super::playback::PlayFrom;
use super::snap_dialog::{DIALOG_RADIUS, dialog_frame, render_caption};
use crate::i18n;

/// The title, and the OK button's label, which Windows draws in its own language.
const TITLE: &str = "Margrete";
const OK: &str = "OK";
/// The instruction, its content and the check box's label (string table).
const INSTRUCTION: u16 = 526;
const CONTENT: u16 = 525;
const DONT_SHOW: u16 = 524;

/// Size of the window in pixels, its caption included.
const WINDOW: (f32, f32) = (416.0, 186.0);
/// Size of the check box.
const CHECK_SIZE: f32 = 14.0;
/// Runs of the check mark, from the check box's top left corner.
const CHECK_MARK: [(u8, u8, u8); 8] = [(9, 4, 1), (8, 5, 2), (3, 6, 1), (7, 6, 2), (3, 7, 2), (6, 7, 2), (4, 8, 3), (5, 9, 1)];

/// The notice, in a window of its own that the main window waits on.
#[derive(Debug)]
pub(super) struct NoticeDialog {
    shell: WeakEntity<Shell>,
    from: PlayFrom,
    dont_show: bool,
    focus: FocusHandle,
}

impl NoticeDialog {
    /// Options of the dialog's window, centered on `parent`, with the caption drawn by the
    /// dialog.
    fn window_options(parent: Bounds<Pixels>) -> WindowOptions {
        let size = size(px(WINDOW.0), px(WINDOW.1));
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(TITLE.into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    /// Closes the notice by OK, the close button, Enter or Esc, which all do the same, and
    /// starts playback.
    fn finish(&self, window: &mut Window, cx: &mut Context<Self>) {
        let (dont_show, from) = (self.dont_show, self.from);
        self.shell
            .update(cx, |shell, cx| {
                shell.settings.hide_unsaved_notice |= dont_show;
                shell.dialog = None;
                shell.start_playback(from, cx);
                cx.notify();
            })
            .ok();
        window.remove_window();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event.keystroke.key.as_str(), "escape" | "enter") {
            self.finish(window, cx);
        }
    }

    /// The check box and its label; a click on either ticks or clears it.
    fn render_check(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mark = self.dont_show.then(|| runs(&CHECK_MARK, rgb(ACCENT_INK)));
        div()
            .id("notice-check")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.dont_show = !this.dont_show;
                cx.notify();
            }))
            .child(
                div()
                    .relative()
                    .size(px(CHECK_SIZE))
                    .rounded(px(4.0))
                    .bg(rgb(if self.dont_show { ACCENT_BG } else { TRAY_BG }))
                    .border_1()
                    .border_color(rgb(if self.dont_show { ACCENT_BORDER } else { SURFACE_BORDER }))
                    .children(mark.into_iter().flatten()),
            )
            .child(div().text_size(px(12.0)).text_color(rgb(INK_PRIMARY)).whitespace_nowrap().child(i18n::string(DONT_SHOW)))
    }
}

/// Modern warning badge matching [`super::prompt`].
fn render_icon() -> impl IntoElement {
    div()
        .flex_shrink_0()
        .size(px(32.0))
        .rounded_full()
        .bg(rgb(0x45_2d0f))
        .border_1()
        .border_color(rgb(0xf5_9e0b))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(16.0))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(0xfc_d34d))
        .child("!")
}

impl Focusable for NoticeDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for NoticeDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ok = div()
            .id("notice-ok")
            .min_w(px(86.0))
            .h(px(30.0))
            .px(px(14.0))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(PILL_BG))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .text_size(px(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(INK_PRIMARY))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|s| s.bg(rgb(PRESSED_BG)))
            .child(OK)
            .on_click(cx.listener(|this, _, window, cx| this.finish(window, cx)));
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
                    .gap(px(5.0))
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
            .child(ok);
        div()
            .id("notice-dialog")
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
            .child(render_caption(TITLE, |this: &mut Self, window, cx| this.finish(window, cx), cx))
            .child(body)
            .child(footer)
            .child(dialog_frame())
    }
}

impl Shell {
    /// Shows the notice before playing as `from` says, centered on `window`, which then waits
    /// on it.
    pub(super) fn open_notice_dialog(&mut self, from: PlayFrom, window: &Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let opened = cx.open_window(NoticeDialog::window_options(window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| NoticeDialog { shell, from, dont_show: false, focus: cx.focus_handle() });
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
