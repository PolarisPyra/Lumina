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

#[derive(IntoElement)]
pub(crate) struct Select {
    id: ElementId,
    focus: Option<FocusHandle>,
    labels: Vec<SharedString>,
    rows: Vec<AnyElement>,
    current: Option<usize>,
    trigger: Option<AnyElement>,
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
            disabled: false,
            height: px(280.),
            width: px(144.),
        }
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
    (width, height): (Pixels, Pixels),
    cx: &App,
) -> impl IntoElement + use<> {
    let popup = state.read(cx);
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
        .rounded_md()
        .shadow_lg()
        .p_1()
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
                .px_2()
                .h(px(size::ROW))
                .whitespace_nowrap()
                .when(i == cursor, |e| e.bg(ui().selected))
                .hover(|e| e.bg(ui().hover))
                .child(div().size_4().when(Some(i) == current, |e| {
                    e.child(gpui::svg().path(IconName::Check.path()).size_4().text_color(ui().text))
                }))
                .child(row)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    popup.update(cx, Popup::close);
                    handler(i, window, cx);
                })
        }))
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| Popup::new(self.focus, window, cx));
        let popup = state.read(cx);
        let focus = popup.focus.clone();
        let full = self.trigger.is_some();
        let disabled = self.disabled || self.labels.is_empty();
        let mut button = div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .min_w_0()
            .type_body()
            .text_color(ui().text)
            .rounded(px(radius::CONTROL))
            .when(full, |el| {
                el.w_full().h(px(size::FIELD)).bg(ui().interactive).px_2().border_1().border_color(ui().border_strong)
            })
            .children(self.trigger)
            .child(gpui::svg().path(IconName::ChevronDown.path()).text_color(ui().text_secondary).size_4().flex_none());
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
                (self.width, self.height.min(window.viewport_size().height * 0.7)),
                cx,
            );
            button = button
                .child(deferred(div().absolute().top_full().left_0().child(anchored().child(list))).with_priority(10));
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
