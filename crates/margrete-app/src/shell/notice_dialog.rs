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
    App, Bounds, FocusHandle, Focusable, KeyDownEvent, MouseButton, PathBuilder, Pixels, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, canvas, div, point, prelude::*, px,
    rgb, size,
};

use super::Shell;
use super::menubar::{BAR, TEXT, runs};
use super::playback::PlayFrom;
use crate::i18n;

/// The title, and the OK button's label, which Windows draws in its own language.
const TITLE: &str = "Margrete";
const OK: &str = "OK";
/// The instruction, its content and the check box's label (string table).
const INSTRUCTION: u16 = 526;
const CONTENT: u16 = 525;
const DONT_SHOW: u16 = 524;

/// Size of the window in pixels, its caption included.
const WINDOW: (f32, f32) = (394.0, 153.0);
/// Height of the caption Margrete draws itself, and the space left of its title.
const CAPTION: (f32, f32) = (22.0, 4.0);
/// Left and top of the close button's cross, and the side of the square around it that takes
/// the click (the caption's height; the original's button edge is not drawn).
const CLOSE_AT: (f32, f32) = (365.0, 6.0);
const CLOSE_BOX: f32 = 22.0;
/// Runs of the close button's cross from its top left corner.
const CLOSE_CROSS: [(u8, u8, u8); 16] = [
    (0, 0, 2),
    (8, 0, 2),
    (0, 1, 3),
    (7, 1, 3),
    (1, 2, 3),
    (6, 2, 3),
    (2, 3, 6),
    (3, 4, 4),
    (3, 5, 4),
    (2, 6, 6),
    (1, 7, 3),
    (6, 7, 3),
    (0, 8, 3),
    (7, 8, 3),
    (0, 9, 2),
    (8, 9, 2),
];
/// Left and top of the warning icon, and its size.
const ICON_AT: (f32, f32) = (19.0, 35.0);
const ICON_SIZE: (f32, f32) = (31.0, 30.0);
/// The icon's outer and inner triangles, from its top left corner: apex, right and left.
const ICON_OUTER: [(f32, f32); 3] = [(15.5, 0.0), (31.0, 30.0), (0.0, 30.0)];
const ICON_INNER: [(f32, f32); 3] = [(15.5, 9.5), (24.0, 24.0), (7.0, 24.0)];
/// The exclamation mark: its stem and its dot, as left, top, width and height in the icon.
const ICON_STEM: (f32, f32, f32, f32) = (14.0, 13.0, 2.0, 7.0);
const ICON_DOT: (f32, f32, f32, f32) = (14.0, 21.0, 2.0, 2.0);
/// Left of the instruction and of the content, and where their text ends on the right.
const TEXT_LEFT: f32 = 63.0;
const TEXT_RIGHT: f32 = 378.0;
/// Top, font size and line spacing of the instruction and of the content, as in the
/// compatibility question: the glyphs start where they were measured (at 38 and 66).
const INSTRUCTION_TEXT: (f32, f32, f32) = (36.0, 13.0, 16.0);
const CONTENT_TEXT: (f32, f32, f32) = (65.0, 12.0, 13.0);
/// Left and top of the check box, its size, and the left and top of its label's line box.
const CHECK_AT: (f32, f32) = (20.0, 120.0);
const CHECK_SIZE: f32 = 13.0;
const CHECK_LABEL: (f32, f32) = (39.0, 119.0);
/// Left and top of the OK button, and its size.
const OK_AT: (f32, f32) = (294.0, 116.0);
const BUTTON_SIZE: (f32, f32) = (84.0, 22.0);

/// Fill of the button.
const FIELD: u32 = 0x38_3838;
/// Frame of the check box and color of its mark.
const CHECK_COLORS: (u32, u32) = (0x70_7070, 0xd6_d6d6);
/// Runs of the check mark, from the check box's top left corner.
const CHECK_MARK: [(u8, u8, u8); 8] = [(9, 4, 1), (8, 5, 2), (3, 6, 1), (7, 6, 2), (3, 7, 2), (6, 7, 2), (4, 8, 3), (5, 9, 1)];
/// The icon's rim, its face and its mark, after Wine's icon, which the port cannot ship.
const ICON_COLORS: (u32, u32, u32) = (0xf5_7900, 0xfc_af3e, 0x1e_1b18);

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
        let mark = self.dont_show.then(|| runs(&CHECK_MARK, rgb(CHECK_COLORS.1)));
        let check_box = div()
            .absolute()
            .left(px(CHECK_AT.0))
            .top(px(CHECK_AT.1))
            .size(px(CHECK_SIZE))
            .border_1()
            .border_color(rgb(CHECK_COLORS.0));
        let label =
            div().absolute().left(px(CHECK_LABEL.0)).top(px(CHECK_LABEL.1)).whitespace_nowrap().child(i18n::string(DONT_SHOW));
        div()
            .id("notice-check")
            .absolute()
            .left(px(CHECK_AT.0))
            .top(px(CHECK_LABEL.1))
            .w(px(OK_AT.0 - CHECK_AT.0))
            .h(px(CHECK_SIZE + 2.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.dont_show = !this.dont_show;
                cx.notify();
            }))
            .child(
                div()
                    .absolute()
                    .left(px(-CHECK_AT.0))
                    .top(px(-CHECK_LABEL.1))
                    .child(check_box)
                    .child(label)
                    .child(div().absolute().left(px(CHECK_AT.0)).top(px(CHECK_AT.1)).children(mark.into_iter().flatten())),
            )
    }
}

/// The warning icon: an orange triangle with a lighter face and a dark exclamation mark.
fn render_icon() -> impl IntoElement {
    let (rim, face, mark) = ICON_COLORS;
    let triangles = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            for (points, color) in [(ICON_OUTER, rim), (ICON_INNER, face)] {
                let mut builder = PathBuilder::fill();
                builder.move_to(bounds.origin + point(px(points[0].0), px(points[0].1)));
                for &(x, y) in &points[1..] {
                    builder.line_to(bounds.origin + point(px(x), px(y)));
                }
                builder.close();
                if let Ok(path) = builder.build() {
                    window.paint_path(path, rgb(color));
                }
            }
        },
    );
    let part = |(left, top, width, height): (f32, f32, f32, f32)| {
        div().absolute().left(px(left)).top(px(top)).w(px(width)).h(px(height)).bg(rgb(mark))
    };
    div()
        .absolute()
        .left(px(ICON_AT.0))
        .top(px(ICON_AT.1))
        .w(px(ICON_SIZE.0))
        .h(px(ICON_SIZE.1))
        .child(triangles.size_full())
        .child(part(ICON_STEM))
        .child(part(ICON_DOT))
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

impl Focusable for NoticeDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for NoticeDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(TITLE)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move());
        let close = div()
            .id("notice-close")
            .absolute()
            .left(px(CLOSE_AT.0 - (CLOSE_BOX - 10.0) / 2.0))
            .top_0()
            .size(px(CLOSE_BOX))
            .child(
                div().absolute().left(px((CLOSE_BOX - 10.0) / 2.0)).top(px(CLOSE_AT.1)).children(runs(&CLOSE_CROSS, rgb(TEXT.1))),
            )
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| this.finish(window, cx)));
        let ok = div()
            .id("notice-ok")
            .absolute()
            .left(px(OK_AT.0))
            .top(px(OK_AT.1))
            .w(px(BUTTON_SIZE.0))
            .h(px(BUTTON_SIZE.1))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(FIELD))
            .child(OK)
            .on_click(cx.listener(|this, _, window, cx| this.finish(window, cx)));
        div()
            .id("notice-dialog")
            .relative()
            .size_full()
            .bg(rgb(BAR))
            .text_color(rgb(TEXT.0))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(caption)
            .child(close)
            .child(render_icon())
            .child(render_text(i18n::string(INSTRUCTION), INSTRUCTION_TEXT))
            .child(render_text(i18n::string(CONTENT), CONTENT_TEXT))
            .child(self.render_check(cx))
            .child(ok)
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
