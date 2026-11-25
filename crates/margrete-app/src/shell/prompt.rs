//! Dark Margrete-styled prompt renderer for GPUI's `Window::prompt`.
//!
//! Replaces GPUI's default white `FallbackPromptRenderer` so save-confirmation and alert prompts
//! match Margrete's dark visual manager, respond immediately to clicks and keyboard navigation
//! (`Enter`, `Esc`, `Left`/`Right`/`Tab`, and `S`/`Y`/`N`/`C` mnemonics), and block pointer
//! events from leaking to the chart view underneath.

// Rust guideline compliant 2026-10-09

use gpui::{
    App, AppContext as _, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton, PromptButton, PromptHandle,
    PromptLevel, PromptResponse, RenderablePromptHandle, Window, div, prelude::*, px, rgb, rgba,
};

use super::menubar::{BAR, MENU_BORDER, TEXT, runs};

/// Dialog title matching `Margrete.exe`'s message boxes.
const TITLE: &str = "Margrete";
/// Button background, hover, and active colors.
const BUTTON_BG: u32 = 0x38_3838;
const BUTTON_HOVER: u32 = 0x4a_4a4a;
const BUTTON_ACTIVE: u32 = 0x2b_2b2b;
/// Focused button border color.
const BUTTON_FOCUS_BORDER: u32 = 0x70_7070;
/// Dimmed backdrop behind the prompt.
const BACKDROP: u32 = 0x0000_0070;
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
    _level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    actions: &[PromptButton],
    handle: PromptHandle,
    window: &mut Window,
    cx: &mut App,
) -> RenderablePromptHandle {
    let view = cx.new(|cx| DarkPrompt {
        message: message.to_owned(),
        detail: detail.map(ToOwned::to_owned),
        actions: actions.to_vec(),
        selected: 0,
        focus: cx.focus_handle(),
    });
    handle.with_view(view, window, cx)
}

struct DarkPrompt {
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
}

impl EventEmitter<PromptResponse> for DarkPrompt {}

impl Focusable for DarkPrompt {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for DarkPrompt {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel = self.cancel_index();
        let close = div()
            .id("prompt-close")
            .w(px(28.0))
            .h(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(BUTTON_BG)))
            .active(|s| s.bg(rgb(BUTTON_ACTIVE)))
            .child(div().relative().size(px(10.0)).children(runs(&CLOSE_CROSS, rgb(TEXT.0))))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.choose(cancel, cx);
                }),
            );

        let header = div()
            .w_full()
            .h(px(28.0))
            .pl(px(12.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .text_size(px(12.0))
            .text_color(rgb(TEXT.0))
            .child(TITLE)
            .child(close);

        let body = div()
            .w_full()
            .px(px(20.0))
            .pt(px(12.0))
            .pb(px(22.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(div().text_size(px(14.0)).text_color(rgb(TEXT.0)).child(self.message.clone()))
            .children(self.detail.clone().map(|detail| div().text_size(px(12.0)).text_color(rgb(TEXT.1)).child(detail)));

        let buttons = div().w_full().px(px(16.0)).pb(px(14.0)).flex().flex_row().justify_end().gap(px(8.0)).children(
            self.actions.iter().enumerate().map(|(ix, action)| {
                let focused = ix == self.selected;
                div()
                    .id(("prompt-action", ix))
                    .min_w(px(84.0))
                    .h(px(26.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(BUTTON_BG))
                    .border_1()
                    .border_color(rgb(if focused { BUTTON_FOCUS_BORDER } else { MENU_BORDER }))
                    .text_size(px(12.0))
                    .text_color(rgb(TEXT.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(BUTTON_HOVER)))
                    .active(|s| s.bg(rgb(BUTTON_ACTIVE)))
                    .child(action.label().clone())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.choose(ix, cx);
                        }),
                    )
            }),
        );

        let dialog = div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .min_w(px(330.0))
            .max_w(px(460.0))
            .bg(rgb(BAR))
            .border_1()
            .border_color(rgb(MENU_BORDER))
            .flex()
            .flex_col()
            .cursor_default()
            .child(header)
            .child(body)
            .child(buttons);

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
