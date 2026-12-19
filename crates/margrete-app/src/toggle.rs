//! Native controls for independent and mutually exclusive settings.

// Rust guideline compliant 2026-10-09

use gpui::{App, Div, ElementId, Role, SharedString, Stateful, Toggled, Window, div, prelude::*, px, svg};

use crate::chrome::row;
use crate::design::{TypeScale as _, radius, size, ui};
use crate::icons::IconName;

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
                .type_meta(),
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
    pub(crate) fn tab_stop(mut self, value: bool) -> Self {
        self.body = self.body.tab_stop(value);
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

    fn mark(&self) -> Div {
        let mark = row()
            .flex_none()
            .justify_center()
            .size(px(16.))
            .border_1()
            .border_color(if self.checked { ui().accent } else { ui().border_strong })
            .bg(if self.checked { ui().accent } else { ui().interactive });
        match self.role {
            Role::Switch => mark
                .rounded_full()
                .w(px(32.))
                .px(px(2.))
                .when(self.checked, gpui::Styled::justify_end)
                .when(!self.checked, gpui::Styled::justify_start)
                .child(div().size(px(10.)).rounded_full().bg(if self.checked {
                    ui().on_accent
                } else {
                    ui().text_secondary
                })),
            Role::RadioButton => mark
                .rounded_full()
                .when(self.checked, |s| s.child(div().rounded_full().size(px(8.)).bg(ui().on_accent))),
            _ => mark.rounded(px(4.)).when(self.checked, |s| {
                s.child(svg().path(IconName::Check.path()).size(px(14.)).text_color(ui().on_accent))
            }),
        }
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mark = self.mark();
        let mut body = self
            .body
            .aria_toggled(if self.checked { Toggled::True } else { Toggled::False })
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
                .on_click(move |_, window, cx| click(&next, window, cx));
        }
        body
    }
}
