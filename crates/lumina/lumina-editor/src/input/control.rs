//! Shaped text, selection geometry and controls for form fields.

// Rust guideline compliant 2026-12-18

use super::{InputState, Line, Step};
use crate::{
    design::{TypeScale as _, radius, size as sizes, ui},
    icons::IconName,
};
use gpui::{
    AnyElement, App, Bounds, Div, ElementId, ElementInputHandler, Entity, MouseButton, Pixels,
    Point, StyleRefinement, TextAlign, TextRun, Window, canvas, div, fill, point, prelude::*, px,
    size,
};

/// Height of a line of text, in pixels.
const LINE_HEIGHT: f32 = 20.;
/// Pixels kept free at the right of a field, so that a caret at the end stays inside it.
const CARET_ROOM: f32 = 2.;
/// Opacity of the accent colour behind selected text.
const SELECTION_OPACITY: f32 = 0.38;

pub(super) fn height() -> Pixels {
    px(LINE_HEIGHT)
}

impl InputState {
    pub(super) fn position(&self, i: usize) -> Option<Point<Pixels>> {
        let line = self.lines.iter().rev().find(|l| l.offset <= i)?;
        Some(line.origin + point(line.shaped.x_for_index(i - line.offset), px(0.)))
    }
    pub(super) fn index(&self, position: Point<Pixels>) -> usize {
        self.lines
            .iter()
            .rev()
            .find(|l| l.origin.y <= position.y)
            .or_else(|| self.lines.first())
            .map_or(0, |line| {
                (line.offset + line.shaped.closest_index_for_x(position.x - line.origin.x))
                    .min(self.edit.text.len())
            })
    }
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, context: &mut App) {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let empty = self.edit.text.is_empty();
        let text = if empty {
            &self.placeholder
        } else {
            &self.edit.text
        };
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
            let shaped =
                window
                    .text_system()
                    .shape_line(part.to_owned().into(), font_size, &[run], None);
            self.lines.push(Line {
                offset,
                origin,
                shaped,
            });
            origin.y += height();
            offset += part.len() + 1;
        }
        let focused = self.focus.is_focused(window);
        let Some(caret) = self.position(self.edit.cursor) else {
            return;
        };
        let relative = caret - bounds.origin;
        let scroll = |old: Pixels, position: Pixels, span: Pixels| {
            old.min(position).max(position - span.max(px(0.))).max(px(0.))
        };
        self.scroll.x = scroll(self.scroll.x, relative.x, bounds.size.width - px(CARET_ROOM));
        self.scroll.y = scroll(self.scroll.y, relative.y, bounds.size.height - height());
        let selection = self.edit.selection();
        for line in &mut self.lines {
            line.origin -= self.scroll;
            let origin = line.origin;
            if origin.y + height() < bounds.top() || origin.y > bounds.bottom() {
                continue;
            }
            let x = |i: usize| {
                origin.x
                    + line
                        .shaped
                        .x_for_index(i.saturating_sub(line.offset).min(line.shaped.len()))
            };
            if focused && !selection.is_empty() {
                let a = x(selection.start);
                let b = x(selection.end);
                if b > a {
                    window.paint_quad(fill(
                        Bounds::new(point(a, origin.y), size(b - a, height())),
                        ui().accent.opacity(SELECTION_OPACITY),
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
            let _ = line
                .shaped
                .paint(origin, height(), TextAlign::Left, None, window, context);
        }
        if focused && selection.is_empty() {
            window.paint_quad(fill(
                Bounds::new(caret - self.scroll, size(px(1.), height())),
                ui().text,
            ));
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
    prefix: Option<AnyElement>,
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
            prefix: None,
            suffix: None,
            access: Access::Edit,
            cleanable: false,
            number: false,
        }
    }
    pub(crate) fn number(state: &Entity<InputState>) -> Self {
        Self {
            number: true,
            ..Self::new(state)
        }
    }
    pub(crate) fn readonly(mut self, value: bool) -> Self {
        self.access = if value { Access::Read } else { Access::Edit };
        self
    }
    pub(crate) fn disabled(mut self, value: bool) -> Self {
        self.access = if value {
            Access::Disabled
        } else {
            Access::Edit
        };
        self
    }
    pub(crate) fn cleanable(mut self, value: bool) -> Self {
        self.cleanable = value;
        self
    }
    pub(crate) fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }
    pub(crate) fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }
}

fn stepper(state: &Entity<InputState>, up: bool) -> impl IntoElement + use<> {
    let field = state.clone();
    let icon = if up {
        IconName::ChevronUp
    } else {
        IconName::ChevronDown
    };
    div()
        .id(if up { "increment" } else { "decrement" })
        .cursor_pointer()
        .hover(|element| element.bg(ui().hover))
        .child(
            gpui::svg()
                .path(icon.path())
                .size_3()
                .text_color(ui().text_secondary),
        )
        .on_mouse_down(MouseButton::Left, move |_, window, context| {
            field.update(context, |s, context| {
                s.focus(window, context);
                context.emit(if up { Step::Up } else { Step::Down });
            });
            context.stop_propagation();
        })
}

fn text_surface(
    state: &Entity<InputState>,
    access: Access,
    context: &mut App,
) -> impl IntoElement + use<> {
    let focus = state.read(context).focus.clone();
    let paint = state.clone();
    let down = state.clone();
    let drag = state.clone();
    let up = state.clone();

    state.update(context, |s, _| s.readonly = access != Access::Edit);
    let text = canvas(
        |_, _, _| (),
        move |bounds, (), window, context| {
            if access != Access::Disabled {
                window.handle_input(&focus, ElementInputHandler::new(bounds, paint.clone()), context);
            }
            paint.update(context, |s, context| s.paint(bounds, window, context));
        },
    )
    .size_full();
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_hidden()
        .child(text)
        .when(access != Access::Disabled, |field| {
            field
                .cursor_text()
                .on_mouse_down(MouseButton::Left, move |e, window, context| {
                    down.update(context, |s, context| {
                        s.focus(window, context);
                        s.dragging = true;
                        if e.click_count >= 2 {
                            s.select_all(window, context);
                        } else {
                            s.move_to(s.index(e.position), e.modifiers.shift, window, context);
                        }
                    });
                    context.stop_propagation();
                })
                .on_mouse_move(move |e, window, context| {
                    if e.dragging() && drag.read(context).dragging {
                        drag.update(context, |s, context| {
                            s.move_to(s.index(e.position), true, window, context);
                        });
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, context| {
                    up.update(context, |s, _| s.dragging = false);
                })
        })
}

impl RenderOnce for Input {
    fn render(self, _: &mut Window, context: &mut App) -> impl IntoElement {
        let state = self.state;
        let keys = state.clone();
        let clear = state.clone();
        let field = text_surface(&state, self.access, context);
        self.frame
            .id(ElementId::View(state.entity_id()))
            .children(self.prefix)
            .child(field)
            .when(self.access == Access::Disabled, |element| element.opacity(0.5))
            .when(self.access != Access::Disabled, |element| {
                element.track_focus(&state.read(context).focus)
                    .hover(|element| element.border_color(ui().text_muted))
                    .focus(|element| element.bg(ui().focus).border_color(ui().accent))
                    .on_key_down(move |event, window, context| {
                        keys.update(context, |s, context| {
                            let key = event.keystroke.key.as_str();
                            if self.number && matches!(key, "up" | "down") {
                                context.emit(if key == "up" { Step::Up } else { Step::Down });
                                context.stop_propagation();
                            } else {
                                s.key(event, window, context);
                            }
                        });
                    })
            })
            .when(self.number, |element| {
                element.child(
                    crate::chrome::column()
                        .child(stepper(&state, true))
                        .child(stepper(&state, false)),
                )
            })
            .when(
                self.cleanable && !state.read(context).edit.text.is_empty(),
                |element| {
                    element.child(
                        div()
                            .id("clear")
                            .cursor_pointer()
                            .child(
                                gpui::svg()
                                    .path(IconName::X.path())
                                    .size_4()
                                    .text_color(ui().text_muted),
                            )
                            .on_click(move |_, window, context| {
                                clear.update(context, |s, context| {
                                    s.select_all(window, context);
                                    gpui::EntityInputHandler::replace_text_in_range(
                                        s, None, "", window, context,
                                    );
                                });
                            }),
                    )
                },
            )
            .children(self.suffix)
    }
}
