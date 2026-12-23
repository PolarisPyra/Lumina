//! Shared GPUI layout and transient labels for the editor.

// Rust guideline compliant 2026-10-09

use gpui::{AnyView, App, Div, Window, div, prelude::*, px};

use crate::design::{TypeScale as _, radius, ui};

pub(crate) fn row() -> Div {
    div().flex().flex_row().items_center()
}

pub(crate) fn column() -> Div {
    div().flex().flex_col()
}

pub(crate) fn footer() -> Div {
    row().w_full().flex_none().justify_end().gap_2()
}

struct Hint(&'static str, Option<&'static str>);

impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .font_family(crate::fonts::UI_FONT)
            .type_meta()
            .text_color(ui().on_inverse)
            .bg(ui().inverse)
            .rounded(px(radius::SMALL))
            .shadow_md()
            .px_2()
            .py_1()
            .flex()
            .gap_2()
            .child(self.0)
            .children(self.1.map(|key| div().text_color(ui().on_inverse.opacity(0.7)).child(key)))
    }
}

pub(crate) fn hint(label: &'static str, cx: &mut App) -> AnyView {
    cx.new(|_| Hint(label, None)).into()
}

pub(crate) fn key_hint(label: &'static str, key: Option<&'static str>, cx: &mut App) -> AnyView {
    cx.new(|_| Hint(label, key)).into()
}

pub(crate) fn tabs(
    id: &'static str,
    labels: &[&'static str],
    active: usize,
    select: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<Div> {
    let select = std::rc::Rc::new(select);
    row().id(id).role(gpui::Role::TabList).border_b_1().border_color(ui().border).children(
        labels.iter().enumerate().map(|(index, &label)| {
            let select = std::rc::Rc::clone(&select);
            let selected = index == active;
            row()
                .id((id, index))
                .role(gpui::Role::Tab)
                .aria_selected(selected)
                .aria_label(label)
                .focusable()
                .cursor_pointer()
                .relative()
                .h(px(crate::design::size::FIELD + 4.0))
                .px_4()
                .rounded_t(px(radius::CONTROL))
                .type_body()
                .font_weight(if selected { gpui::FontWeight::SEMIBOLD } else { gpui::FontWeight::MEDIUM })
                .hover(|s| s.bg(ui().hover))
                .focus(|s| s.bg(ui().hover))
                .text_color(if selected { ui().text } else { ui().text_secondary })
                .child(label)
                // MD3 primary tab indicator: a 3px accent bar, rounded on top, under the label.
                .when(selected, |tab| {
                    tab.child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left(px(12.0))
                            .right(px(12.0))
                            .h(px(3.0))
                            .rounded_t(px(3.0))
                            .bg(ui().accent),
                    )
                })
                .on_click(move |_, window, cx| select(&index, window, cx))
        }),
    )
}

pub(crate) fn activity(id: &'static str) -> impl IntoElement {
    use gpui::{Animation, AnimationExt as _};
    div().size(px(8.)).rounded_full().bg(ui().accent).with_animation(
        id,
        Animation::new(std::time::Duration::from_millis(1200)).repeat(),
        |dot, t| dot.opacity(0.6 + 0.4 * (t * std::f32::consts::TAU).cos()),
    )
}
