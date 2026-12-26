//! Shared GPUI layout and transient labels for the editor.

// Rust guideline compliant 2026-10-09

use gpui::{
    AnyView, App, BoxShadow, Div, FontWeight, Hsla, SharedString, Window, div, point, prelude::*,
    px, rgb,
};

use crate::design::{Mode, TypeScale as _, mode, ui};

/// Visual styling tokens for hover tooltips ([`Hint`]).
mod hint_style {
    pub const DARK_SURFACE: u32 = 0x1f_2025;
    pub const LIGHT_SURFACE: u32 = 0x22_2328;
    pub const TEXT_COLOR: u32 = 0xf4_f4f6;
    pub const BORDER_ALPHA: f32 = 0.14;
    pub const KEY_BG_ALPHA: f32 = 0.08;
    pub const KEY_BORDER_ALPHA: f32 = 0.13;
    pub const KEY_TEXT_ALPHA: f32 = 0.82;
    pub const RADIUS: f32 = 6.0;
    pub const KEY_RADIUS: f32 = 4.0;
    pub const PAD_X: f32 = 8.0;
    pub const PAD_Y: f32 = 4.0;
    pub const GAP: f32 = 6.0;
    pub const LABEL_SIZE: f32 = 11.5;
    pub const LABEL_LINE_HEIGHT: f32 = 15.0;
    pub const KEY_SIZE: f32 = 10.5;
    pub const KEY_LINE_HEIGHT: f32 = 12.0;
    pub const KEY_PAD_X: f32 = 5.0;
    pub const KEY_HEIGHT: f32 = 16.0;
}

const fn white(alpha: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 1.0,
        a: alpha,
    }
}

const fn black(alpha: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: alpha,
    }
}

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
        let surface = match mode() {
            Mode::Dark => rgb(hint_style::DARK_SURFACE),
            Mode::Light => rgb(hint_style::LIGHT_SURFACE),
        };
        div()
            .font_family(crate::fonts::UI_FONT)
            .text_size(px(hint_style::LABEL_SIZE))
            .line_height(px(hint_style::LABEL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(hint_style::TEXT_COLOR))
            .bg(surface)
            .border_1()
            .border_color(white(hint_style::BORDER_ALPHA))
            .rounded(px(hint_style::RADIUS))
            .shadow(vec![
                BoxShadow {
                    color: black(0.32),
                    offset: point(px(0.0), px(2.0)),
                    blur_radius: px(6.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
                BoxShadow {
                    color: black(0.42),
                    offset: point(px(0.0), px(6.0)),
                    blur_radius: px(16.0),
                    spread_radius: px(-2.0),
                    inset: false,
                },
            ])
            .px(px(hint_style::PAD_X))
            .py(px(hint_style::PAD_Y))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(hint_style::GAP))
            .whitespace_nowrap()
            .child(self.0.clone())
            .children(self.1.map(|key| {
                div()
                    .h(px(hint_style::KEY_HEIGHT))
                    .px(px(hint_style::KEY_PAD_X))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(hint_style::KEY_RADIUS))
                    .bg(white(hint_style::KEY_BG_ALPHA))
                    .border_1()
                    .border_color(white(hint_style::KEY_BORDER_ALPHA))
                    .text_size(px(hint_style::KEY_SIZE))
                    .line_height(px(hint_style::KEY_LINE_HEIGHT))
                    .font_weight(FontWeight::MEDIUM)
                    .tabular()
                    .text_color(white(hint_style::KEY_TEXT_ALPHA))
                    .child(key)
            }))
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
