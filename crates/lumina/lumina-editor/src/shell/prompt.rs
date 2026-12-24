//! Margrete's prompt for GPUI's `Window::prompt`: an alert dialog for the questions
//! that need a real answer, such as whether to save a modified chart.
//!
//! It replaces GPUI's plain fallback so prompts match the chrome: a scrim over the window, an
//! overlay panel with the message, its detail, an icon for the level and action buttons. It
//! answers clicks and the keyboard at once (`Enter` the highlighted button, `Esc` the cancel
//! answer, `Left`/`Right`/`Tab` move the highlight, and the `S`/`Y`/`N`/`C` mnemonics of the
//! three-button save question), and keeps pointer events from reaching the chart view
//! underneath. Notices that only need acknowledging are toasts (`crate::design::toast`) instead.

// Rust guideline compliant 2026-11-28

use crate::icons::IconName;
use gpui::{
    App, AppContext as _, EventEmitter, FocusHandle, Focusable, Hsla, KeyDownEvent, MouseButton,
    PromptButton, PromptHandle, PromptLevel, PromptResponse, RenderablePromptHandle, Window, div,
    prelude::*, px,
};

use crate::design::{TypeScale as _, radius, size, ui};
/// Buttons of the save question, the only one with letters as mnemonics.
const SAVE_QUESTION_BUTTONS: usize = 3;

/// Registers Margrete's prompt renderer with [`App::set_prompt_builder`].
pub(crate) fn build(
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    actions: &[PromptButton],
    handle: PromptHandle,
    window: &mut Window,
    context: &mut App,
) -> RenderablePromptHandle {
    let actions = actions.to_vec();
    let order = display_order(&actions);
    let selected = default_index(&actions);
    let view = context.new(|context| Prompt {
        level,
        message: message.to_owned(),
        detail: detail.map(ToOwned::to_owned),
        actions,
        order,
        selected,
        focus: context.focus_handle(),
    });
    handle.with_view(view, window, context)
}

/// The answer `Esc` gives: the cancel button, else the last one.
fn cancel_index(actions: &[PromptButton]) -> usize {
    actions
        .iter()
        .position(PromptButton::is_cancel)
        .unwrap_or(actions.len().saturating_sub(1))
}

/// The answer `Enter` gives at first: the first button that does not cancel, as the first
/// button of a Windows message box is its default, else the first.
fn default_index(actions: &[PromptButton]) -> usize {
    actions
        .iter()
        .position(|action| !action.is_cancel())
        .unwrap_or(0)
}

/// The buttons from left to right: the cancel answer first, then the others from the last to
/// the first, so the default answer sits at the right edge as other dialogs place the
/// primary button.
fn display_order(actions: &[PromptButton]) -> Vec<usize> {
    let cancel = cancel_index(actions);
    let others = (0..actions.len()).rev().filter(|&index| index != cancel);
    (!actions.is_empty())
        .then_some(cancel)
        .into_iter()
        .chain(others)
        .collect()
}

struct Prompt {
    level: PromptLevel,
    message: String,
    detail: Option<String>,
    actions: Vec<PromptButton>,
    /// Indices of `actions` from left to right.
    order: Vec<usize>,
    /// The answer Enter gives, drawn as the primary button.
    selected: usize,
    focus: FocusHandle,
}

impl Prompt {
    fn choose(&self, index: usize, context: &mut Context<Self>) {
        if index < self.actions.len() {
            context.emit(PromptResponse(index));
        }
    }

    /// Moves the highlight `by` buttons to the right along the footer, wrapping around.
    fn move_selection(&mut self, by: isize) {
        let count = self.order.len();
        let Some(at) = self.order.iter().position(|&index| index == self.selected) else {
            return;
        };
        let to = (at.cast_signed() + by)
            .rem_euclid(count.cast_signed())
            .cast_unsigned();
        self.selected = self.order[to];
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, context: &mut Context<Self>) {
        if self.actions.is_empty() {
            return;
        }
        let count = self.actions.len();
        // Tab and Shift+Tab move between the buttons like Right and Left.
        let key = match (
            event.keystroke.key.as_str(),
            event.keystroke.modifiers.shift,
        ) {
            ("tab", true) => "left",
            ("tab", false) => "right",
            (key, _) => key,
        };
        match key {
            "enter" | "space" => self.choose(self.selected, context),
            "escape" => self.choose(cancel_index(&self.actions), context),
            "right" => self.move_selection(1),
            "left" => self.move_selection(-1),
            "s" | "y" if count == SAVE_QUESTION_BUTTONS => self.choose(0, context),
            "n" if count == SAVE_QUESTION_BUTTONS => self.choose(1, context),
            "c" if count == SAVE_QUESTION_BUTTONS => self.choose(2, context),
            _ => return,
        }
        context.stop_propagation();
        context.notify();
    }

    /// The icon of the level and its colour: a question mark for questions, an `i` for
    /// information, a triangle for warnings and a cross for errors.
    fn icon(&self) -> (IconName, Hsla) {
        match self.level {
            PromptLevel::Info if self.message.trim_end().ends_with('?') => {
                (IconName::CircleQuestionMark, ui().text_secondary)
            }
            PromptLevel::Info => (IconName::Info, ui().text_secondary),
            PromptLevel::Warning => (IconName::TriangleAlert, ui().warning),
            PromptLevel::Critical => (IconName::CircleX, ui().danger),
        }
    }
}

impl EventEmitter<PromptResponse> for Prompt {}

impl Focusable for Prompt {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Prompt {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let (icon, tint) = self.icon();
        let body = crate::chrome::row()
            .items_start()
            .gap_3()
            .child(
                div()
                    .flex_none()
                    .h_6()
                    .flex()
                    .items_center()
                    .text_color(tint)
                    .child(
                        gpui::svg()
                            .path(icon.path())
                            .text_color(tint)
                            .size(px(size::ICON)),
                    ),
            )
            .child(
                crate::chrome::column()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(div().type_title().child(self.message.clone()))
                    .children(
                        self.detail
                            .clone()
                            .map(|detail| div().type_metadata().child(detail)),
                    ),
            );
        let buttons = self.order.iter().map(|&index| {
            let primary = index == self.selected;
            crate::chrome::row()
                .id(("prompt-action", index))
                .justify_center()
                .h(px(size::FIELD))
                .min_w(px(size::ACTION_MIN_WIDTH))
                .px_4()
                .rounded(px(radius::CONTROL))
                .cursor_pointer()
                .text_color(if primary { ui().on_accent } else { ui().text })
                .bg(if primary {
                    ui().accent
                } else {
                    ui().interactive
                })
                .hover(move |style| {
                    style.bg(if primary {
                        ui().accent_hover
                    } else {
                        ui().hover
                    })
                })
                .active(move |style| {
                    style.bg(if primary {
                        ui().accent_pressed
                    } else {
                        ui().pressed
                    })
                })
                .child(self.actions[index].label().clone())
                .on_click(context.listener(move |this, _, _, context| this.choose(index, context)))
        });
        let panel = crate::chrome::column()
            .id("prompt")
            .track_focus(&self.focus)
            .on_key_down(context.listener(Self::on_key_down))
            .w(px(size::DIALOG_SM))
            .p_6()
            .gap_6()
            .bg(ui().overlay)
            .border_1()
            .border_color(ui().border_strong)
            .rounded(px(radius::OVERLAY))
            .shadow_xl()
            .font_family(crate::fonts::UI_FONT)
            .type_body()
            .cursor_default()
            .child(body)
            .child(crate::chrome::footer().children(buttons));
        div()
            .size_full()
            .absolute()
            .top_0()
            .left_0()
            .bg(ui().scrim)
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .cursor_default()
            .on_mouse_down(MouseButton::Left, |_, _, context| context.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, context| context.stop_propagation())
            .on_mouse_move(|_, _, context| context.stop_propagation())
            .on_scroll(|_, _, context| context.stop_propagation())
            .child(panel)
    }
}

#[cfg(test)]
mod tests {
    use gpui::PromptButton;

    use super::{cancel_index, default_index, display_order};

    fn buttons(labels: &[&str]) -> Vec<PromptButton> {
        labels
            .iter()
            .map(|&label| PromptButton::from(label))
            .collect()
    }

    #[test]
    fn the_save_question_puts_cancel_left_and_save_right() {
        let actions = buttons(&["Save", "Don't save", "Cancel"]);
        assert_eq!(cancel_index(&actions), 2);
        assert_eq!(default_index(&actions), 0);
        assert_eq!(display_order(&actions), [2, 1, 0]);
    }

    #[test]
    fn a_single_button_is_both_default_and_cancel() {
        let actions = buttons(&["OK"]);
        assert_eq!(cancel_index(&actions), 0);
        assert_eq!(default_index(&actions), 0);
        assert_eq!(display_order(&actions), [0]);
    }

    #[test]
    fn without_a_cancel_button_escape_gives_the_last() {
        let actions = buttons(&["Yes", "No"]);
        assert_eq!(cancel_index(&actions), 1);
        assert_eq!(display_order(&actions), [1, 0]);
    }
}
