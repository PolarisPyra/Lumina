//! Keyboard and pointer selection shared by form fields and editable drop-downs.

// Rust guideline compliant 2026-12-18

use crate::{
    design::{TypeScale as _, radius, size, ui},
    icons::IconName,
};
use gpui::{
    AnyElement, App, ElementId, Entity, EventEmitter, FocusHandle, Focusable, MouseButton, Pixels, ScrollHandle,
    SharedString, Window, anchored, deferred, div, prelude::*, px,
};
use std::rc::Rc;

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
    pub(crate) fn new(items: Vec<T>, current: Option<usize>, cx: &App) -> Self {
        Self { items, current, focus: cx.focus_handle().tab_stop(true) }
    }
    pub(crate) fn selected_value(&self) -> Option<&T::Value> {
        self.items.get(self.current?).map(T::value)
    }
    pub(crate) fn set_items(&mut self, items: Vec<T>, cx: &mut Context<Self>) {
        self.items = items;
        self.current = None;
        cx.notify();
    }
    pub(crate) fn set_selected_value(&mut self, value: &T::Value, cx: &mut Context<Self>) {
        self.current = self.items.iter().position(|item| item.value() == value);
        cx.notify();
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
    pub(crate) fn new<T: SelectItem>(state: &Entity<SelectState<T>>, cx: &App) -> Self {
        let model = state.read(cx);
        let entity = state.clone();
        Self {
            id: ElementId::View(state.entity_id()),
            focus: Some(model.focus.clone()),
            labels: model.items.iter().map(T::title).collect(),
            rows: model.items.iter().map(T::label).collect(),
            current: model.current,
            trigger: Some(
                model.current.and_then(|i| model.items.get(i)).map_or_else(|| div().into_any_element(), T::label),
            ),
            trigger_style: TriggerStyle::Standard,
            compact_active: false,
            pick: Rc::new(move |index, _, cx| {
                entity.update(cx, |model, cx| {
                    if let Some(item) = model.items.get(index) {
                        model.current = Some(index);
                        cx.emit(Selected(item.value().clone()));
                        cx.notify();
                    }
                });
            }),
            disabled: false,
            width: px(144.),
            height: px(280.),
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
            rows: labels.iter().map(|s| div().truncate().child(s.clone()).into_any_element()).collect(),
            labels,
            pick: Rc::new(pick),
            trigger: None,
            trigger_style: TriggerStyle::Standard,
            compact_active: false,
            disabled: false,
            height: px(280.),
            width: px(144.),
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
                .gap(px(5.0))
                .min_w_0()
                .when(active, |d| {
                    d.child(
                        gpui::svg()
                            .path(IconName::Check.path())
                            .size(px(13.0))
                            .flex_none()
                            .text_color(palette.accent_hover),
                    )
                })
                .when(!prefix.is_empty(), |d| {
                    d.child(
                        div()
                            .type_caption()
                            .text_color(if active { palette.text_secondary } else { palette.text_muted })
                            .whitespace_nowrap()
                            .child(prefix),
                    )
                })
                .child(
                    div()
                        .type_caption()
                        .font_weight(if active { gpui::FontWeight::SEMIBOLD } else { gpui::FontWeight::MEDIUM })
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
                .gap(px(5.0))
                .min_w_0()
                .when(!prefix.is_empty(), |d| {
                    d.child(
                        div()
                            .type_caption()
                            .text_color(palette.text_muted)
                            .whitespace_nowrap()
                            .child(prefix),
                    )
                })
                .child(
                    div()
                        .type_meta()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(palette.text)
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
    fn new(focus: Option<FocusHandle>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = focus.unwrap_or_else(|| cx.focus_handle().tab_stop(true));
        cx.on_blur(&focus, window, |popup: &mut Popup, _, cx| popup.close(cx)).detach();
        Popup { focus, cursor: None, scroll: ScrollHandle::new(), query: String::new() }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.cursor = None;
        self.query.clear();
        cx.notify();
    }
    fn highlight(&mut self, index: usize, cx: &mut Context<Self>) {
        self.cursor = Some(index);
        self.scroll.scroll_to_item(index);
        cx.notify();
    }
    fn navigate(
        &mut self,
        key: &str,
        labels: &[SharedString],
        current: Option<usize>,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let count = labels.len();
        if count == 0 {
            return None;
        }
        let index = self.cursor.or(current).unwrap_or(0);
        match key {
            "escape" | "tab" => self.close(cx),
            "enter" | "space" if self.cursor.is_some() => {
                self.close(cx);
                return Some(index);
            }
            "enter" | "space" => self.highlight(index, cx),
            "down" => self.highlight((index + 1) % count, cx),
            "up" => self.highlight((index + count - 1) % count, cx),
            "home" => self.highlight(0, cx),
            "end" => self.highlight(count - 1, cx),
            _ => {
                if key == "backspace" {
                    self.query.pop();
                } else if key.chars().count() == 1 {
                    self.query.push_str(&key.to_lowercase());
                } else {
                    return None;
                }
                if let Some(i) = labels.iter().position(|s| s.to_lowercase().contains(&self.query)) {
                    self.highlight(i, cx);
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
    cx: &App,
) -> impl IntoElement + use<> {
    let popup = state.read(cx);
    let menu_radius = if expressive { px(16.0) } else { px(radius::CONTROL) };
    let item_radius = if expressive { px(10.0) } else { px(4.0) };
    div()
        .id("choices")
        .occlude()
        .min_w(width)
        .max_w(px(480.))
        .max_h(height)
        .overflow_y_scroll()
        .track_scroll(&popup.scroll)
        .bg(ui().overlay)
        .border_1()
        .border_color(ui().border_strong)
        .rounded(menu_radius)
        .shadow_lg()
        .p(if expressive { px(6.0) } else { px(4.0) })
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            cx.stop_propagation();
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
                .px(if expressive { px(10.0) } else { px(8.0) })
                .h(px(if expressive { 32.0 } else { size::ROW }))
                .rounded(item_radius)
                .whitespace_nowrap()
                .when(i == cursor, |e| e.bg(ui().selected))
                .hover(|e| e.bg(ui().hover))
                .child(div().size_4().when(Some(i) == current, |e| {
                    e.child(gpui::svg().path(IconName::Check.path()).size_4().text_color(if expressive {
                        ui().accent_hover
                    } else {
                        ui().text
                    }))
                }))
                .child(row)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    popup.update(cx, Popup::close);
                    handler(i, window, cx);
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
    let chip_bg = if active { gpui::Hsla { a: 0.18, ..palette.accent } } else { palette.interactive };
    let chip_hover = if active { gpui::Hsla { a: 0.26, ..palette.accent } } else { palette.hover };
    let chip_border = if active { gpui::Hsla { a: 0.56, ..palette.accent } } else { palette.border_strong };

    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .min_w_0()
        .type_body()
        .text_color(palette.text)
        .when(full, |el| {
            el.w_full()
                .h(px(size::FIELD))
                .rounded(px(radius::CONTROL))
                .bg(palette.interactive)
                .px_2()
                .border_1()
                .border_color(palette.border_strong)
        })
        .when(style == TriggerStyle::ExpressiveChip, |el| {
            el.h(px(30.0))
                .px(px(12.0))
                .rounded_full()
                .bg(chip_bg)
                .border_1()
                .border_color(chip_border)
                .hover(move |s| s.bg(chip_hover))
        })
        .when(style == TriggerStyle::ConnectedLeft, |el| {
            el.h(px(36.0))
                .px(px(13.0))
                .rounded_l_full()
                .rounded_r(px(6.0))
                .bg(palette.interactive)
                .border_1()
                .border_color(palette.border_strong)
                .hover(move |s| s.bg(palette.hover))
        })
        .when(style == TriggerStyle::Standard && !full, |el| el.rounded(px(radius::CONTROL)))
        .children(trigger)
        .child(
            gpui::svg()
                .path(IconName::ChevronDown.path())
                .text_color(if active { palette.accent_hover } else { palette.text_secondary })
                .size(px(if style == TriggerStyle::ExpressiveChip { 13.0 } else { 15.0 }))
                .flex_none(),
        )
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| Popup::new(self.focus, window, cx));
        let popup = state.read(cx);
        let focus = popup.focus.clone();
        let full = self.trigger.is_some() && self.trigger_style == TriggerStyle::Standard;
        let is_expressive = self.trigger_style != TriggerStyle::Standard;
        let disabled = self.disabled || self.labels.is_empty();
        let mut button = styled_trigger(self.id, self.trigger, self.trigger_style, self.compact_active);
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
                (self.width, self.height.min(window.viewport_size().height * 0.7), is_expressive),
                cx,
            );
            button = button
                .child(deferred(div().absolute().top_full().mt(px(4.0)).left_0().child(anchored().child(list))).with_priority(10));
        }
        let pointer = state.clone();
        let current = self.current;
        button
            .track_focus(&focus)
            .focus(move |s| if full { s.bg(ui().focus) } else { s.bg(ui().hover) })
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                window.focus(&focus, cx);
                pointer.update(cx, |p, cx| {
                    if p.cursor.is_some() {
                        p.close(cx);
                    } else {
                        p.highlight(current.unwrap_or(0), cx);
                    }
                });
            })
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.alt || key == "escape" && state.read(cx).cursor.is_none() {
                    return;
                }
                if let Some(i) = state.update(cx, |p, cx| p.navigate(key, &self.labels, current, cx)) {
                    (self.pick)(i, window, cx);
                }
                if key != "tab" {
                    cx.stop_propagation();
                }
            })
    }
}
