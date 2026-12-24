//! Focusable GPUI commands for the editor and its dialogs.

// Rust guideline compliant 2026-10-09

use gpui::{
    App, ClickEvent, Div, ElementId, FocusHandle, SharedString, Stateful, Window, prelude::*, px,
    svg,
};

use crate::chrome::{hint, row};
use crate::design::{TypeScale as _, radius, size, ui};
use crate::icons::IconName;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    Regular,
    Primary,
    Ghost,
}

#[derive(IntoElement)]
pub(crate) struct Button {
    body: Stateful<Div>,
    label: Option<SharedString>,
    icon: Option<IconName>,
    variant: Variant,
    selected: bool,
    disabled: bool,
    /// Whether a size already gave the button its side padding, as [`Button::action`] does.
    padded: bool,
    click: Option<Box<Handler>>,
}

type Handler = dyn Fn(&ClickEvent, &mut Window, &mut App);

impl Button {
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            body: row()
                .id(id)
                .focusable()
                .justify_center()
                .gap_2()
                .rounded_full()
                .min_w(px(size::CONTROL))
                .h(px(size::ROW))
                .type_body()
                .font_weight(gpui::FontWeight::MEDIUM),
            label: None,
            icon: None,
            variant: Variant::Regular,
            selected: false,
            disabled: false,
            padded: false,
            click: None,
        }
    }

    pub(crate) fn action(mut self) -> Self {
        self.body = self
            .body
            .h(px(size::FIELD))
            .min_w(px(size::ACTION_MIN_WIDTH))
            .px_4();
        self.padded = true;
        self
    }
    pub(crate) fn large(mut self) -> Self {
        self.body = self.body.h(px(size::FIELD));
        self
    }
    pub(crate) fn small(mut self) -> Self {
        self.body = self.body.h(px(size::ROW)).type_metadata();
        self
    }
    pub(crate) fn xsmall(mut self) -> Self {
        self.body = self.body.h(px(size::CONTROL)).type_metadata();
        self
    }
    pub(crate) fn flex_1(mut self) -> Self {
        self.body = self.body.flex_1();
        self
    }
    pub(crate) fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub(crate) fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub(crate) fn primary(mut self) -> Self {
        self.variant = Variant::Primary;
        self
    }
    pub(crate) fn ghost(mut self) -> Self {
        self.variant = Variant::Ghost;
        self
    }
    pub(crate) fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }
    pub(crate) fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    pub(crate) fn tooltip(mut self, label: &'static str) -> Self {
        self.body = self.body.tooltip(move |_, context| hint(label, context));
        self
    }
    pub(crate) fn tab_stop(mut self, value: bool) -> Self {
        self.body = self.body.tab_stop(value);
        self
    }
    pub(crate) fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.body = self.body.track_focus(handle);
        self
    }
    pub(crate) fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Box::new(click));
        self
    }
}

/// The Material 3 Expressive button: a pill (a circle with an icon alone) that keeps its shape
/// while pressed, so a click never squares it off. A selected toggle button takes the accent container
/// and squarer [`radius::CONTROL`] corners, so its state reads from its shape as well as its fill.
///
/// | Variant   | MD3 role | Fill                          |
/// |-----------|----------|-------------------------------|
/// | Primary   | filled   | the accent                    |
/// | Regular   | tonal    | a tonal surface off the sheet |
/// | Ghost     | text     | none until hovered            |
impl RenderOnce for Button {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let primary = self.variant == Variant::Primary;
        let selected = self.selected && !primary;
        let ink = if primary {
            ui().on_accent
        } else if selected {
            ui().on_accent_container
        } else {
            ui().text
        };
        let rest = if primary {
            Some(ui().accent)
        } else if selected {
            Some(ui().accent_container)
        } else if self.variant == Variant::Regular {
            Some(ui().focus)
        } else {
            None
        };
        let mut body = self
            .body
            .focus(move |s| {
                s.bg(if primary {
                    ui().accent_hover
                } else {
                    ui().pressed
                })
            })
            .text_color(ink)
            .when_some(rest, gpui::Styled::bg)
            .when(selected, |s| s.rounded(px(radius::CONTROL)))
            // A label never runs into the button's sides; an icon alone stays round.
            .when(self.label.is_some() && !self.padded, Styled::px_4)
            .when(self.label.is_none(), Styled::px_1)
            .children(self.icon.map(|icon| {
                svg()
                    .path(icon.path())
                    .text_color(ink)
                    .size(px(size::ICON))
                    .flex_none()
            }))
            .children(self.label);
        if self.disabled {
            return body.tab_stop(false).opacity(0.5).cursor_default();
        }
        if let Some(click) = self.click {
            body = body
                .cursor_pointer()
                .hover(move |s| {
                    s.bg(if primary {
                        ui().accent_hover
                    } else if selected {
                        ui().accent_container.blend(ui().hover)
                    } else {
                        ui().hover
                    })
                })
                .active(move |s| {
                    s.bg(if primary {
                        ui().accent_pressed
                    } else if selected {
                        ui().accent_container.blend(ui().pressed)
                    } else {
                        ui().pressed
                    })
                })
                .on_click(click);
        }
        body
    }
}
