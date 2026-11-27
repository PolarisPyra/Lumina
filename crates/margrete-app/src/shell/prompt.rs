//! Dark Margrete-styled prompt renderer for GPUI's `Window::prompt`.
//!
//! Replaces GPUI's default white `FallbackPromptRenderer` so save-confirmation and alert prompts
//! match Margrete's dark visual manager, respond immediately to clicks and keyboard navigation
//! (`Enter`, `Esc`, `Left`/`Right`/`Tab`, and `S`/`Y`/`N`/`C` mnemonics), and block pointer
//! events from leaking to the chart view underneath.

// Rust guideline compliant 2026-10-09

use gpui::{
    App, AppContext as _, BoxShadow, EventEmitter, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, PromptButton,
    PromptHandle, PromptLevel, PromptResponse, RenderablePromptHandle, Window, div, hsla, point, prelude::*, px, rgb, rgba,
};

use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG,
    SURFACE, SURFACE_BORDER, runs,
};
use super::snap_dialog::{CLOSE_ACTIVE, CLOSE_HOVER, DIALOG_INNER_RADIUS, DIALOG_RADIUS};

/// Dialog title matching `Margrete.exe`'s message boxes.
const TITLE: &str = "Margrete";
/// Dimmed modal scrim behind the popup.
const BACKDROP: u32 = 0x0000_00a8;
/// Runs of the 10x10 close cross, matching `notice_dialog`.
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

/// Registers Margrete's dark prompt renderer with [`App::set_prompt_builder`].
pub(crate) fn build(
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    actions: &[PromptButton],
    handle: PromptHandle,
    window: &mut Window,
    cx: &mut App,
) -> RenderablePromptHandle {
    let view = cx.new(|cx| DarkPrompt {
        level,
        message: message.to_owned(),
        detail: detail.map(ToOwned::to_owned),
        actions: actions.to_vec(),
        selected: 0,
        focus: cx.focus_handle(),
    });
    handle.with_view(view, window, cx)
}

struct DarkPrompt {
    level: PromptLevel,
    message: String,
    detail: Option<String>,
    actions: Vec<PromptButton>,
    selected: usize,
    focus: FocusHandle,
}

impl DarkPrompt {
    /// Index emitted when dismissing via `Esc` or the titlebar close button.
    fn cancel_index(&self) -> usize {
        self.actions.len().saturating_sub(1)
    }

    fn choose(&self, index: usize, cx: &mut Context<Self>) {
        if index < self.actions.len() {
            cx.emit(PromptResponse(index));
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.actions.is_empty() {
            return;
        }
        let count = self.actions.len();
        match event.keystroke.key.as_str() {
            "enter" | "space" => self.choose(self.selected, cx),
            "escape" => self.choose(self.cancel_index(), cx),
            "right" => {
                self.selected = (self.selected + 1) % count;
                cx.notify();
            }
            "left" => {
                self.selected = (self.selected + count - 1) % count;
                cx.notify();
            }
            "tab" => {
                self.selected = if event.keystroke.modifiers.shift {
                    (self.selected + count - 1) % count
                } else {
                    (self.selected + 1) % count
                };
                cx.notify();
            }
            "s" | "y" if count == 3 => self.choose(0, cx),
            "n" if count == 3 => self.choose(1, cx),
            "c" if count == 3 => self.choose(2, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel = self.cancel_index();
        let close = div()
            .id("prompt-close")
            .w(px(36.0))
            .h_full()
            .rounded_tr(px(DIALOG_INNER_RADIUS))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(CLOSE_HOVER)))
            .active(|s| s.bg(rgb(CLOSE_ACTIVE)))
            .child(div().relative().size(px(10.0)).children(runs(&CLOSE_CROSS, rgb(INK_PRIMARY))))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.choose(cancel, cx);
                }),
            );

        div()
            .w_full()
            .h(px(34.0))
            .pl(px(14.0))
            .rounded_t(px(DIALOG_INNER_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_b_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .text_size(px(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(INK_PRIMARY))
            .child(TITLE)
            .child(close)
    }

    fn render_body(&self) -> impl IntoElement {
        let (fill_color, rim_color, ink_color, glyph) = match self.level {
            PromptLevel::Info if self.message.trim_end().ends_with('?') => (ACCENT_BG, ACCENT_BORDER, ACCENT_INK, "?"),
            PromptLevel::Info => (ACCENT_BG, ACCENT_BORDER, ACCENT_INK, "i"),
            PromptLevel::Warning => (0x45_2d0f, 0xf5_9e0b, 0xfc_d34d, "!"),
            PromptLevel::Critical => (0x4a_1820, 0xef_4444, 0xfc_a5a5, "!"),
        };
        let badge = div()
            .flex_shrink_0()
            .size(px(32.0))
            .rounded(px(16.0))
            .bg(rgb(fill_color))
            .border_1()
            .border_color(rgb(rim_color))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(16.0))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(ink_color))
            .child(glyph);

        let text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(ACCENT_INK))
                    .child(self.message.clone()),
            )
            .children(
                self.detail
                    .clone()
                    .map(|detail| div().text_size(px(12.5)).text_color(rgb(INK_MUTED)).child(detail)),
            );

        div()
            .w_full()
            .px(px(20.0))
            .py(px(20.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(14.0))
            .child(badge)
            .child(text)
    }

    fn render_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .px(px(16.0))
            .py(px(12.0))
            .rounded_b(px(DIALOG_INNER_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .flex_row()
            .justify_end()
            .gap(px(8.0))
            .children(self.actions.iter().enumerate().map(|(ix, action)| {
                div()
                    .id(("prompt-action", ix))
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
                    .child(action.label().clone())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.choose(ix, cx);
                        }),
                    )
            }))
    }
}

impl EventEmitter<PromptResponse> for DarkPrompt {}

impl Focusable for DarkPrompt {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for DarkPrompt {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .min_w(px(360.0))
            .max_w(px(480.0))
            .rounded(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .shadow(vec![
                BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.65),
                    offset: point(px(0.0), px(18.0)),
                    blur_radius: px(42.0),
                    spread_radius: px(4.0),
                },
                BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.45),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(12.0),
                    spread_radius: px(0.0),
                },
            ])
            .flex()
            .flex_col()
            .cursor_default()
            .child(self.render_header(cx))
            .child(self.render_body())
            .child(self.render_buttons(cx));

        div()
            .size_full()
            .absolute()
            .top_0()
            .left_0()
            .bg(rgba(BACKDROP))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .cursor_default()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(|_, _, cx| cx.stop_propagation())
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .child(dialog)
    }
}
