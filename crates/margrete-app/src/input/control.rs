//! Shaped text, selection geometry and controls for form fields.

// Rust guideline compliant 2026-12-18

use super::{InputState, Line, Step};
use crate::{
    design::{TypeScale as _, radius, size as sizes, ui},
    icons::IconName,
};
use gpui::{
    AnyElement, App, Bounds, Div, ElementId, ElementInputHandler, Entity, MouseButton, Pixels, Point, StyleRefinement,
    TextAlign, TextRun, Window, canvas, div, fill, point, prelude::*, px, size,
};

pub(super) fn height() -> Pixels {
    px(20.)
}

impl InputState {
    pub(super) fn position(&self, i: usize) -> Option<Point<Pixels>> {
        let line = self.lines.iter().rev().find(|l| l.offset <= i)?;
        Some(line.origin + point(line.shaped.x_for_index(i - line.offset), px(0.)))
    }
    pub(super) fn index(&self, pos: Point<Pixels>) -> usize {
        self.lines.iter().rev().find(|l| l.origin.y <= pos.y).or_else(|| self.lines.first()).map_or(0, |line| {
            (line.offset + line.shaped.closest_index_for_x(pos.x - line.origin.x)).min(self.edit.text.len())
        })
    }
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let empty = self.edit.text.is_empty();
        let text = if empty { &self.placeholder } else { &self.edit.text };
        let mut origin = bounds.origin;
        if !self.multiline {
            origin.y += (bounds.size.height - height()) / 2.;
        }
        self.lines.clear();
        let mut offset = 0;
        for part in text.split('\n') {
            let run = TextRun {
                len: part.len(),
                font: style.font(),
                color: if empty { ui().text_muted } else { ui().text },
                underline: None,
                background_color: None,
                strikethrough: None,
            };
            let shaped = window.text_system().shape_line(part.to_owned().into(), font_size, &[run], None);
            self.lines.push(Line { offset, origin, shaped });
            origin.y += height();
            offset += part.len() + 1;
        }
        let focused = self.focus.is_focused(window);
        let Some(caret) = self.position(self.edit.cursor) else {
            return;
        };
        let relative = caret - bounds.origin;
        let scroll = |old: Pixels, pos: Pixels, span: Pixels| old.min(pos).max(pos - span.max(px(0.))).max(px(0.));
        self.scroll.x = scroll(self.scroll.x, relative.x, bounds.size.width - px(2.));
        self.scroll.y = scroll(self.scroll.y, relative.y, bounds.size.height - height());
        let selection = self.edit.selection();
        for line in &mut self.lines {
            line.origin -= self.scroll;
            let origin = line.origin;
            if origin.y + height() < bounds.top() || origin.y > bounds.bottom() {
                continue;
            }
            let x = |i: usize| origin.x + line.shaped.x_for_index(i.saturating_sub(line.offset).min(line.shaped.len()));
            if focused && !selection.is_empty() {
                let a = x(selection.start);
                let b = x(selection.end);
                if b > a {
                    window.paint_quad(fill(
                        Bounds::new(point(a, origin.y), size(b - a, height())),
                        ui().accent.opacity(0.38),
                    ));
                }
            }
            if let Some(mark) = &self.marked {
                let a = x(mark.start);
                let b = x(mark.end);
                if b > a {
                    window.paint_quad(fill(
                        Bounds::new(point(a, origin.y + height() - px(1.)), size(b - a, px(1.))),
                        ui().accent,
                    ));
                }
            }
            let _ = line.shaped.paint(origin, height(), TextAlign::Left, None, window, cx);
        }
        if focused && selection.is_empty() {
            window.paint_quad(fill(Bounds::new(caret - self.scroll, size(px(1.), height())), ui().text));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Access {
    Edit,
    Read,
    Disabled,
}

#[derive(IntoElement)]
pub(crate) struct Input {
    state: Entity<InputState>,
    frame: Div,
    suffix: Option<AnyElement>,
    cleanable: bool,
    access: Access,
    number: bool,
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        self.frame.style()
    }
}
impl Input {
    pub(crate) fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            frame: div()
                .flex()
                .items_center()
                .min_w_0()
                .w_full()
                .h(px(sizes::FIELD))
                .bg(ui().interactive)
                .border_1()
                .border_color(ui().border_strong)
                .rounded(px(radius::CONTROL))
                .px_2()
                .gap_1()
                .type_body(),
            suffix: None,
            access: Access::Edit,
            cleanable: false,
            number: false,
        }
    }
    pub(crate) fn number(state: &Entity<InputState>) -> Self {
        Self { number: true, ..Self::new(state) }
    }
    pub(crate) fn readonly(mut self, value: bool) -> Self {
        self.access = if value { Access::Read } else { Access::Edit };
        self
    }
    pub(crate) fn disabled(mut self, value: bool) -> Self {
        self.access = if value { Access::Disabled } else { Access::Edit };
        self
    }
    pub(crate) fn cleanable(mut self, value: bool) -> Self {
        self.cleanable = value;
        self
    }
    pub(crate) fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }
}

fn stepper(state: &Entity<InputState>, up: bool) -> impl IntoElement + use<> {
    let field = state.clone();
    let icon = if up { IconName::ChevronUp } else { IconName::ChevronDown };
    div()
        .id(if up { "increment" } else { "decrement" })
        .cursor_pointer()
        .hover(|el| el.bg(ui().hover))
        .child(gpui::svg().path(icon.path()).size_3().text_color(ui().text_secondary))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            field.update(cx, |s, cx| {
                s.focus(window, cx);
                cx.emit(if up { Step::Up } else { Step::Down });
            });
            cx.stop_propagation();
        })
}

fn text_surface(state: &Entity<InputState>, access: Access, cx: &mut App) -> impl IntoElement + use<> {
    let focus = state.read(cx).focus.clone();
    let paint = state.clone();
    let down = state.clone();
    let drag = state.clone();
    let up = state.clone();

    state.update(cx, |s, _| s.readonly = access != Access::Edit);
    let text = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            if access != Access::Disabled {
                window.handle_input(&focus, ElementInputHandler::new(bounds, paint.clone()), cx);
            }
            paint.update(cx, |s, cx| s.paint(bounds, window, cx));
        },
    )
    .size_full();
    div().flex_1().min_w_0().h_full().overflow_hidden().child(text).when(access != Access::Disabled, |field| {
        field
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |e, window, cx| {
                down.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.dragging = true;
                    if e.click_count >= 2 {
                        s.select_all(window, cx);
                    } else {
                        s.move_to(s.index(e.position), e.modifiers.shift, window, cx);
                    }
                });
                cx.stop_propagation();
            })
            .on_mouse_move(move |e, window, cx| {
                if e.dragging() && drag.read(cx).dragging {
                    drag.update(cx, |s, cx| {
                        s.move_to(s.index(e.position), true, window, cx);
                    });
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up.update(cx, |s, _| s.dragging = false);
            })
    })
}

impl RenderOnce for Input {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let keys = state.clone();
        let clear = state.clone();
        let field = text_surface(&state, self.access, cx);
        self.frame
            .id(ElementId::View(state.entity_id()))
            .child(field)
            .when(self.access == Access::Disabled, |el| el.opacity(0.5))
            .when(self.access != Access::Disabled, |el| {
                el.track_focus(&state.read(cx).focus)
                    .hover(|el| el.border_color(ui().text_muted))
                    .focus(|el| el.bg(ui().focus).border_color(ui().accent))
                    .on_key_down(move |event, window, cx| {
                        keys.update(cx, |s, cx| {
                            let key = event.keystroke.key.as_str();
                            if self.number && matches!(key, "up" | "down") {
                                cx.emit(if key == "up" { Step::Up } else { Step::Down });
                                cx.stop_propagation();
                            } else {
                                s.key(event, window, cx);
                            }
                        });
                    })
            })
            .when(self.number, |el| {
                el.child(crate::chrome::column().child(stepper(&state, true)).child(stepper(&state, false)))
            })
            .when(self.cleanable && !state.read(cx).edit.text.is_empty(), |el| {
                el.child(
                    div()
                        .id("clear")
                        .cursor_pointer()
                        .child(gpui::svg().path(IconName::X.path()).size_4().text_color(ui().text_muted))
                        .on_click(move |_, window, cx| {
                            clear.update(cx, |s, cx| {
                                s.select_all(window, cx);
                                gpui::EntityInputHandler::replace_text_in_range(s, None, "", window, cx);
                            });
                        }),
                )
            })
            .children(self.suffix)
    }
}
