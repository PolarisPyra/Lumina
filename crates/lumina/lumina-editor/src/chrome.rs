//! Shared GPUI layout and transient labels for the editor.

// Rust guideline compliant 2026-10-09

use gpui::{AnyView, App, Div, SharedString, Window, div, prelude::*, px};

use crate::design::{TypeScale as _, radius, ui};

/// Opacity of the key shown after a hint's label.
const HINT_KEY_OPACITY: f32 = 0.7;

/// The pulsing dot of [`activity`].
mod activity_dot {
    /// Diameter in pixels.
    pub const SIZE: f32 = 8.;
    pub const PULSE_MILLISECONDS: u64 = 1200;
    /// The opacity swings by `OPACITY_SWING` either side of this.
    pub const MEAN_OPACITY: f32 = 0.6;
    pub const OPACITY_SWING: f32 = 0.4;
}

pub(crate) fn row() -> Div {
    div().flex().flex_row().items_center()
}

pub(crate) fn column() -> Div {
    div().flex().flex_col()
}

pub(crate) fn footer() -> Div {
    row().w_full().flex_none().justify_end().gap_2()
}

struct Hint(SharedString, Option<&'static str>);

impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .font_family(crate::fonts::UI_FONT)
            .type_metadata()
            .text_color(ui().on_inverse)
            .bg(ui().inverse)
            .rounded(px(radius::SMALL))
            .shadow_md()
            .px_2()
            .py_1()
            .flex()
            .gap_2()
            .child(self.0.clone())
            .children(
                self.1
                    .map(|key| div().text_color(ui().on_inverse.opacity(HINT_KEY_OPACITY)).child(key)),
            )
    }
}

pub(crate) fn hint(label: impl Into<SharedString>, context: &mut App) -> AnyView {
    let label = label.into();
    context.new(|_| Hint(label, None)).into()
}

pub(crate) fn key_hint(label: &'static str, key: Option<&'static str>, context: &mut App) -> AnyView {
    context.new(|_| Hint(label.into(), key)).into()
}

pub(crate) fn activity(id: &'static str) -> impl IntoElement {
    use gpui::{Animation, AnimationExt as _};
    div()
        .size(px(activity_dot::SIZE))
        .rounded_full()
        .bg(ui().accent)
        .with_animation(
            id,
            Animation::new(std::time::Duration::from_millis(activity_dot::PULSE_MILLISECONDS)).repeat(),
            |dot, t| dot.opacity(activity_dot::MEAN_OPACITY + activity_dot::OPACITY_SWING * (t * std::f32::consts::TAU).cos()),
        )
}
