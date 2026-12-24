//! Keyboard and pointer selection shared by form fields and editable drop-downs.

// Rust guideline compliant 2026-12-18

use crate::{
    design::{TypeScale as _, radius, size, ui},
    icons::IconName,
};
use gpui::{
    AnyElement, App, ElementId, Entity, EventEmitter, FocusHandle, Focusable, MouseButton, Pixels,
    ScrollHandle, SharedString, Window, anchored, deferred, div, prelude::*, px,
};
use std::rc::Rc;

/// Measures of the menu, in pixels unless noted.
mod menu {
    /// Least width and greatest height, unless the owner sets others.
    pub const DEFAULT_WIDTH: f32 = 144.;
    pub const DEFAULT_HEIGHT: f32 = 280.;
    pub const MAX_WIDTH: f32 = 480.;
    /// Largest share of the window's height.
    pub const MAX_WINDOW_SHARE: f32 = 0.7;
    pub const PADDING: f32 = 6.0;
    pub const ITEM_PADDING: f32 = 10.0;
    /// Distance from the trigger.
    pub const TRIGGER_GAP: f32 = 4.0;
    /// Order the menu is painted in, among the deferred elements.
    pub const PAINT_PRIORITY: usize = 10;
}

/// Space between a trigger's content and its arrow, in pixels.
const TRIGGER_GAP: f32 = 6.0;

/// The filter-chip trigger. Opacities are of the accent colour, on an active chip.
mod chip {
    pub const HEIGHT: f32 = 32.0;
    pub const PADDING: f32 = 12.0;
    pub const CONTENT_GAP: f32 = 5.0;
    pub const BACKGROUND_OPACITY: f32 = 0.18;
    pub const HOVER_OPACITY: f32 = 0.26;
    pub const BORDER_OPACITY: f32 = 0.56;
}

/// The trigger that is the left part of a button group, in pixels.
mod connected {
    pub const HEIGHT: f32 = 40.0;
    pub const PADDING: f32 = 16.0;
    pub const CONTENT_GAP: f32 = 5.0;
}

pub(crate) trait SelectItem: 'static {
    type Value: Clone + PartialEq;
    fn value(&self) -> &Self::Value;
    fn title(&self) -> SharedString;
    fn label(&self) -> AnyElement {
        div().truncate().child(self.title()).into_any_element()
    }
}

impl SelectItem for &'static str {
    type Value = Self;
    fn value(&self) -> &Self {
        self
    }
    fn title(&self) -> SharedString {
        (*self).into()
    }
}

pub(crate) struct Selected<T>(pub T);

pub(crate) struct SelectState<T> {
    items: Vec<T>,
    current: Option<usize>,
    focus: FocusHandle,
}

impl<T: SelectItem> EventEmitter<Selected<T::Value>> for SelectState<T> {}
impl<T: 'static> Focusable for SelectState<T> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl<T: SelectItem> SelectState<T> {
    pub(crate) fn new(items: Vec<T>, current: Option<usize>, context: &App) -> Self {
        Self {
            items,
            current,
            focus: context.focus_handle().tab_stop(true),
        }
    }
    pub(crate) fn selected_value(&self) -> Option<&T::Value> {
        self.items.get(self.current?).map(T::value)
    }
    pub(crate) fn set_items(&mut self, items: Vec<T>, context: &mut Context<Self>) {
        self.items = items;
        self.current = None;
        context.notify();
    }
    pub(crate) fn set_selected_value(&mut self, value: &T::Value, context: &mut Context<Self>) {
        self.current = self.items.iter().position(|item| item.value() == value);
        context.notify();
    }
}

struct Popup {
    focus: FocusHandle,
    scroll: ScrollHandle,
    cursor: Option<usize>,
    query: String,
}
type Pick = dyn Fn(usize, &mut Window, &mut App);

#[derive(Clone, Copy, PartialEq, Eq)]
enum TriggerStyle {
    Standard,
    ExpressiveChip,
    ConnectedLeft,
}

#[derive(IntoElement)]
pub(crate) struct Select {
    id: ElementId,
    focus: Option<FocusHandle>,
    labels: Vec<SharedString>,
    rows: Vec<AnyElement>,
    current: Option<usize>,
    trigger: Option<AnyElement>,
    trigger_style: TriggerStyle,
    compact_active: bool,
    pick: Rc<Pick>,
    disabled: bool,
    height: Pixels,
    width: Pixels,
}

impl Select {
    pub(crate) fn new<T: SelectItem>(state: &Entity<SelectState<T>>, context: &App) -> Self {
        let model = state.read(context);
        let entity = state.clone();
        Self {
            id: ElementId::View(state.entity_id()),
            focus: Some(model.focus.clone()),
            labels: model.items.iter().map(T::title).collect(),
            rows: model.items.iter().map(T::label).collect(),
            current: model.current,
            trigger: Some(
                model
                    .current
                    .and_then(|i| model.items.get(i))
                    .map_or_else(|| div().into_any_element(), T::label),
            ),
            trigger_style: TriggerStyle::Standard,
            compact_active: false,
            pick: Rc::new(move |index, _, context| {
                entity.update(context, |model, context| {
                    if let Some(item) = model.items.get(index) {
                        model.current = Some(index);
                        context.emit(Selected(item.value().clone()));
                        context.notify();
                    }
                });
            }),
            disabled: false,
            width: px(menu::DEFAULT_WIDTH),
            height: px(menu::DEFAULT_HEIGHT),
        }
    }

    pub(crate) fn dropdown(
        id: impl Into<ElementId>,
        labels: Vec<SharedString>,
        current: &str,
        pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            focus: None,
            current: labels.iter().position(|s| s.as_ref() == current),
            rows: labels
                .iter()
                .map(|s| div().truncate().child(s.clone()).into_any_element())
                .collect(),
            labels,
            pick: Rc::new(pick),
            trigger: None,
            trigger_style: TriggerStyle::Standard,
            compact_active: false,
            disabled: false,
            height: px(menu::DEFAULT_HEIGHT),
            width: px(menu::DEFAULT_WIDTH),
        }
    }
    /// Material 3 Expressive pill filter-chip trigger with a leading checkmark when active.
    pub(crate) fn expressive_chip(
        mut self,
        prefix: impl Into<SharedString>,
        value: impl Into<SharedString>,
        active: bool,
    ) -> Self {
        let palette = ui();
        let prefix = prefix.into();
        let value = value.into();
        self.trigger_style = TriggerStyle::ExpressiveChip;
        self.compact_active = active;
        self.trigger = Some(
            div()
                .flex()
                .items_center()
                .gap(px(chip::CONTENT_GAP))
                .min_w_0()
                .when(active, |d| {
                    d.child(
                        gpui::svg()
                            .path(IconName::Check.path())
                            .size(px(size::ICON_SM))
                            .flex_none()
                            .text_color(palette.text),
                    )
                })
                .when(!prefix.is_empty(), |d| {
                    d.child(
                        div()
                            .type_metadata()
                            .text_color(if active {
                                palette.text_secondary
                            } else {
                                palette.text_muted
                            })
                            .whitespace_nowrap()
                            .child(prefix),
                    )
                })
                .child(
                    div()
                        .type_metadata()
                        .font_weight(if active {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(palette.text)
                        .truncate()
                        .child(value),
                )
                .into_any_element(),
        );
        self
    }

    /// Material 3 Expressive connected-left button trigger (for split/connected button groups).
    pub(crate) fn connected_left(
        mut self,
        prefix: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        let palette = ui();
        let prefix = prefix.into();
        let value = value.into();
        self.trigger_style = TriggerStyle::ConnectedLeft;
        self.compact_active = false;
        self.trigger = Some(
            div()
                .flex()
                .items_center()
                .gap(px(connected::CONTENT_GAP))
                .min_w_0()
                .when(!prefix.is_empty(), |d| {
                    d.child(
                        div()
                            .type_body()
                            .text_color(palette.text_secondary)
                            .whitespace_nowrap()
                            .child(prefix),
                    )
                })
                .child(
                    div()
                        .type_body()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .truncate()
                        .child(value),
                )
                .into_any_element(),
        );
        self
    }
    pub(crate) fn with_rows(mut self, rows: Vec<AnyElement>) -> Self {
        self.rows = rows;
        self
    }
    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub(crate) fn menu_max_h(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }
    pub(crate) fn menu_min_w(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    pub(crate) fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl Popup {
    fn new(focus: Option<FocusHandle>, window: &mut Window, context: &mut Context<Self>) -> Self {
        let focus = focus.unwrap_or_else(|| context.focus_handle().tab_stop(true));
        context.on_blur(&focus, window, |popup: &mut Popup, _, context| popup.close(context))
            .detach();
        Popup {
            focus,
            cursor: None,
            scroll: ScrollHandle::new(),
            query: String::new(),
        }
    }

    fn close(&mut self, context: &mut Context<Self>) {
        self.cursor = None;
        self.query.clear();
        context.notify();
    }
    fn highlight(&mut self, index: usize, context: &mut Context<Self>) {
        self.cursor = Some(index);
        self.scroll.scroll_to_item(index);
        context.notify();
    }
    fn navigate(
        &mut self,
        key: &str,
        labels: &[SharedString],
        current: Option<usize>,
        context: &mut Context<Self>,
    ) -> Option<usize> {
        let count = labels.len();
        if count == 0 {
            return None;
        }
        let index = self.cursor.or(current).unwrap_or(0);
        match key {
            "escape" | "tab" => self.close(context),
            "enter" | "space" if self.cursor.is_some() => {
                self.close(context);
                return Some(index);
            }
            "enter" | "space" => self.highlight(index, context),
            "down" => self.highlight((index + 1) % count, context),
            "up" => self.highlight((index + count - 1) % count, context),
            "home" => self.highlight(0, context),
            "end" => self.highlight(count - 1, context),
            _ => {
                if key == "backspace" {
                    self.query.pop();
                } else if key.chars().count() == 1 {
                    self.query.push_str(&key.to_lowercase());
                } else {
                    return None;
                }
                if let Some(i) = labels
                    .iter()
                    .position(|s| s.to_lowercase().contains(&self.query))
                {
                    self.highlight(i, context);
                } else {
                    self.query.pop();
                }
            }
        }
        None
    }
}

fn choice_list(
    rows: Vec<AnyElement>,
    current: Option<usize>,
    cursor: usize,
    state: &Entity<Popup>,
    pick: &Rc<Pick>,
    (width, height, expressive): (Pixels, Pixels, bool),
    context: &App,
) -> impl IntoElement + use<> {
    let popup = state.read(context);
    // Every menu is a Material 3 Expressive menu; `expressive` only tints the check.
    let menu_radius = px(radius::CARD);
    let item_radius = px(radius::CONTROL);
    div()
        .id("choices")
        .occlude()
        .min_w(width)
        .max_w(px(menu::MAX_WIDTH))
        .max_h(height)
        .overflow_y_scroll()
        .track_scroll(&popup.scroll)
        .bg(ui().overlay)
        .border_1()
        .border_color(ui().border_strong)
        .rounded(menu_radius)
        .shadow_lg()
        .p(px(menu::PADDING))
        .on_mouse_down(MouseButton::Left, |_, window, context| {
            context.stop_propagation();
            window.prevent_default();
        })
        .children(rows.into_iter().enumerate().map(|(i, row)| {
            let handler = Rc::clone(pick);
            let popup = state.clone();
            div()
                .id(("choice", i))
                .flex()
                .items_center()
                .gap_2()
                .px(px(menu::ITEM_PADDING))
                .h(px(size::FIELD))
                .rounded(item_radius)
                .whitespace_nowrap()
                .when(Some(i) == current, |e| {
                    e.bg(ui().accent_container)
                        .text_color(ui().on_accent_container)
                })
                .when(i == cursor && Some(i) != current, |e| e.bg(ui().selected))
                .hover(|e| e.bg(ui().hover))
                .child(div().size_4().when(Some(i) == current, |e| {
                    e.child(
                        gpui::svg()
                            .path(IconName::Check.path())
                            .size_4()
                            .text_color(if expressive {
                                ui().accent_hover
                            } else {
                                ui().on_accent_container
                            }),
                    )
                }))
                .child(row)
                .on_click(move |_, window, context| {
                    context.stop_propagation();
                    popup.update(context, Popup::close);
                    handler(i, window, context);
                })
        }))
}

fn styled_trigger(
    id: ElementId,
    trigger: Option<AnyElement>,
    style: TriggerStyle,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    let full = trigger.is_some() && style == TriggerStyle::Standard;
    let chip_background = if active {
        gpui::Hsla {
            a: chip::BACKGROUND_OPACITY,
            ..palette.accent
        }
    } else {
        palette.interactive
    };
    let chip_hover = if active {
        gpui::Hsla {
            a: chip::HOVER_OPACITY,
            ..palette.accent
        }
    } else {
        palette.hover
    };
    let chip_border = if active {
        gpui::Hsla {
            a: chip::BORDER_OPACITY,
            ..palette.accent
        }
    } else {
        palette.border_strong
    };

    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(TRIGGER_GAP))
        .min_w_0()
        .type_body()
        .text_color(palette.text)
        .when(full, |element| {
            element.w_full()
                .h(px(size::FIELD))
                .rounded(px(radius::CONTROL))
                .bg(palette.interactive)
                .px_2()
                .border_1()
                .border_color(palette.border_strong)
        })
        .when(style == TriggerStyle::ExpressiveChip, |element| {
            element.h(px(chip::HEIGHT))
                .px(px(chip::PADDING))
                .rounded_full()
                .bg(chip_background)
                .border_1()
                .border_color(chip_border)
                .hover(move |s| s.bg(chip_hover))
        })
        .when(style == TriggerStyle::ConnectedLeft, |element| {
            element.h(px(connected::HEIGHT))
                .px(px(connected::PADDING))
                .rounded_l_full()
                .rounded_r(px(radius::SMALL))
                .bg(palette.interactive)
                .border_1()
                .border_color(palette.border_strong)
                .hover(move |s| s.bg(palette.hover))
        })
        .when(style == TriggerStyle::Standard && !full, |element| {
            element.rounded(px(radius::CONTROL))
        })
        .children(trigger)
        .child(
            gpui::svg()
                .path(IconName::ChevronDown.path())
                .text_color(if active {
                    palette.accent_hover
                } else {
                    palette.text_secondary
                })
                .size(px(if style == TriggerStyle::ExpressiveChip {
                    size::ICON_SM
                } else {
                    size::ICON
                }))
                .flex_none(),
        )
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, context: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), context, |window, context| {
            Popup::new(self.focus, window, context)
        });
        let popup = state.read(context);
        let focus = popup.focus.clone();
        let full = self.trigger.is_some() && self.trigger_style == TriggerStyle::Standard;
        let is_expressive = self.trigger_style != TriggerStyle::Standard;
        let disabled = self.disabled || self.labels.is_empty();
        let mut button = styled_trigger(
            self.id,
            self.trigger,
            self.trigger_style,
            self.compact_active,
        );
        if disabled {
            return button.opacity(0.5);
        }
        if let Some(cursor) = popup.cursor {
            let list = choice_list(
                self.rows,
                self.current,
                cursor,
                &state,
                &self.pick,
                (
                    self.width,
                    self.height.min(window.viewport_size().height * menu::MAX_WINDOW_SHARE),
                    is_expressive,
                ),
                context,
            );
            button = button.child(
                deferred(
                    div()
                        .absolute()
                        .top_full()
                        .mt(px(menu::TRIGGER_GAP))
                        .left_0()
                        .child(anchored().child(list)),
                )
                .with_priority(menu::PAINT_PRIORITY),
            );
        }
        let pointer = state.clone();
        let current = self.current;
        button
            .track_focus(&focus)
            .focus(move |s| {
                if full {
                    s.bg(ui().focus).border_color(ui().accent)
                } else {
                    s.bg(ui().hover)
                }
            })
            .cursor_pointer()
            .on_click(move |_, window, context| {
                window.focus(&focus, context);
                pointer.update(context, |p, context| {
                    if p.cursor.is_some() {
                        p.close(context);
                    } else {
                        p.highlight(current.unwrap_or(0), context);
                    }
                });
            })
            .on_key_down(move |event, window, context| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.alt
                    || key == "escape" && state.read(context).cursor.is_none()
                {
                    return;
                }
                if let Some(i) =
                    state.update(context, |p, context| p.navigate(key, &self.labels, current, context))
                {
                    (self.pick)(i, window, context);
                }
                if key != "tab" {
                    context.stop_propagation();
                }
            })
    }
}
