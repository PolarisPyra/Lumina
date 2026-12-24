//! Native controls for independent and mutually exclusive settings.

// Rust guideline compliant 2026-10-09

use gpui::{
    App, Div, ElementId, Role, SharedString, Stateful, Toggled, Window, div, prelude::*, px, svg,
};

use crate::chrome::row;
use crate::design::{TypeScale as _, radius, size, ui};
use crate::icons::IconName;

/// Measures of the switch, in pixels.
mod switch {
    pub const WIDTH: f32 = 40.;
    pub const HEIGHT: f32 = 24.;
    /// Space between the track's side and the thumb.
    pub const PADDING_ON: f32 = 1.;
    pub const PADDING_OFF: f32 = 4.;
    pub const THUMB_SIZE_ON: f32 = 18.;
    pub const THUMB_SIZE_OFF: f32 = 12.;
    pub const CHECK_SIZE: f32 = 12.;
}

/// Measures of the radio button, in pixels.
mod radio {
    pub const SIZE: f32 = 18.;
    pub const DOT_SIZE: f32 = 8.;
}

/// Measures of the check box, in pixels.
mod checkbox {
    pub const SIZE: f32 = 18.;
    pub const CHECK_SIZE: f32 = 14.;
}

#[derive(IntoElement)]
pub(crate) struct Toggle {
    body: Stateful<Div>,
    role: Role,
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    click: Option<Box<Handler>>,
}

type Handler = dyn Fn(&bool, &mut Window, &mut App);

impl Toggle {
    fn new(id: impl Into<ElementId>, role: Role) -> Self {
        Self {
            body: row()
                .id(id)
                .role(role)
                .focusable()
                .gap_2()
                .min_h(px(size::CONTROL))
                .rounded(px(radius::CONTROL))
                .type_metadata(),
            role,
            checked: false,
            disabled: false,
            label: None,
            click: None,
        }
    }

    pub(crate) fn checkbox(id: impl Into<ElementId>) -> Self {
        Self::new(id, Role::CheckBox)
    }
    pub(crate) fn radio(id: impl Into<ElementId>) -> Self {
        Self::new(id, Role::RadioButton)
    }
    pub(crate) fn switch(id: impl Into<ElementId>) -> Self {
        Self::new(id, Role::Switch)
    }
    pub(crate) fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub(crate) fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.body = self.body.aria_label(label.clone());
        self.label = Some(label);
        self
    }
    pub(crate) fn accessibility_label(mut self, label: SharedString) -> Self {
        self.body = self.body.aria_label(label);
        self
    }
    pub(crate) fn on_click(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Box::new(f));
        self
    }

    /// The control itself, after Material 3 Expressive at desktop density.
    ///
    /// - Switch: a 40 by 24 track. Off, it is outlined with a small muted thumb; on, it fills
    ///   with the accent and the thumb grows and carries a check.
    /// - Radio: an outlined ring that turns accent with a centre dot.
    /// - Checkbox: an outlined square that fills with the accent and shows a check.
    fn mark(&self) -> Div {
        let on = self.checked;
        let outline = ui().text_secondary;
        let mark = row().flex_none().justify_center().border_2();
        match self.role {
            Role::Switch => mark
                .w(px(switch::WIDTH))
                .h(px(switch::HEIGHT))
                .rounded_full()
                .border_color(if on { ui().accent } else { outline })
                .bg(if on { ui().accent } else { ui().interactive })
                .px(px(if on { switch::PADDING_ON } else { switch::PADDING_OFF }))
                .when(on, gpui::Styled::justify_end)
                .when(!on, gpui::Styled::justify_start)
                .child(
                    row()
                        .justify_center()
                        .rounded_full()
                        .size(px(if on { switch::THUMB_SIZE_ON } else { switch::THUMB_SIZE_OFF }))
                        .bg(if on { ui().on_accent } else { outline })
                        .when(on, |thumb| {
                            thumb.child(
                                svg()
                                    .path(IconName::Check.path())
                                    .size(px(switch::CHECK_SIZE))
                                    .text_color(ui().accent),
                            )
                        }),
                ),
            Role::RadioButton => mark
                .size(px(radio::SIZE))
                .rounded_full()
                .border_color(if on { ui().accent } else { outline })
                .when(on, |s| {
                    s.child(div().rounded_full().size(px(radio::DOT_SIZE)).bg(ui().accent))
                }),
            _ => mark
                .size(px(checkbox::SIZE))
                .rounded(px(radius::XS))
                .border_color(if on { ui().accent } else { outline })
                .when(on, |s| {
                    s.bg(ui().accent).child(
                        svg()
                            .path(IconName::Check.path())
                            .size(px(checkbox::CHECK_SIZE))
                            .text_color(ui().on_accent),
                    )
                }),
        }
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mark = self.mark();
        let mut body = self
            .body
            .aria_toggled(if self.checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .focus(|s| s.bg(ui().hover))
            .child(mark)
            .children(self.label);
        if self.disabled {
            return body.tab_stop(false).opacity(0.5);
        }
        if let Some(click) = self.click {
            let next = self.role == Role::RadioButton || !self.checked;
            body = body
                .cursor_pointer()
                .hover(|s| s.bg(ui().hover))
                .on_click(move |_, window, context| click(&next, window, context));
        }
        body
    }
}
