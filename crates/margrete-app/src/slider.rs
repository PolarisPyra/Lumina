//! Integer sliders keep the owning dialog's value as their only source of truth.

// Rust guideline compliant 2026-10-09

use crate::design::{radius, size as sizes, ui};
use gpui::{
    App, Bounds, ElementId, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, SharedString,
    Window, canvas, div, fill, point, prelude::*, px, size,
};
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Range {
    min: i32,
    max: i32,
}

impl Range {
    fn at(self, fraction: f64) -> i32 {
        let span = f64::from(self.max) - f64::from(self.min);
        (f64::from(self.min) + fraction.clamp(0., 1.) * span).round() as i32
    }
    fn fraction(self, value: i32) -> f64 {
        let span = f64::from(self.max) - f64::from(self.min);
        (f64::from(value.clamp(self.min, self.max)) - f64::from(self.min)) / span.max(1.)
    }
}

#[derive(IntoElement)]
pub(crate) struct Slider {
    id: ElementId,
    label: SharedString,
    range: Range,
    value: i32,
    change: Rc<Change>,
}

type Change = dyn Fn(&i32, &mut Window, &mut App);

impl Slider {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        label: SharedString,
        (a, b): (i32, i32),
        value: i32,
        change: impl Fn(&i32, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self { id: id.into(), label, range: Range { min: a.min(b), max: a.max(b) }, value, change: Rc::new(change) }
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, label, range, value, change } = self;
        let state = window.use_keyed_state(id.clone(), cx, |_, cx| (cx.focus_handle().tab_stop(true), false));
        let focus = state.read(cx).0.clone();
        let keys = Rc::clone(&change);
        div()
            .id(id)
            .track_focus(&focus)
            .role(gpui::Role::Slider)
            .aria_label(label)
            .aria_min_numeric_value(f64::from(range.min))
            .aria_max_numeric_value(f64::from(range.max))
            .aria_numeric_value(f64::from(value))
            .aria_numeric_value_step(1.)
            .flex_1()
            .min_w_0()
            .h(px(sizes::CONTROL))
            .rounded(px(radius::CONTROL))
            .focus(|s| s.bg(ui().hover))
            .cursor_pointer()
            .on_key_down(move |event, window, cx| {
                let next = match event.keystroke.key.as_str() {
                    "left" | "down" => value.saturating_sub(1),
                    "right" | "up" => value.saturating_add(1),
                    "home" => range.min,
                    "end" => range.max,
                    _ => return,
                };
                keys(&next.clamp(range.min, range.max), window, cx);
                cx.stop_propagation();
            })
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hit, window, _| {
                        let width = (f32::from(bounds.size.width) - 12.).max(1.);
                        let mid = f32::from(bounds.size.height) / 2.;
                        let left = 6.;
                        let length = width * range.fraction(value) as f32;
                        for (x, y, w, h, color) in [
                            (left, mid - 2., width, 4., ui().border_strong),
                            (left, mid - 2., length, 4., ui().accent),
                            (length, mid - 6., 12., 12., ui().text),
                        ] {
                            let rect = Bounds::new(bounds.origin + point(px(x), px(y)), size(px(w), px(h)));
                            window.paint_quad(fill(rect, color).corner_radii(px(h / 2.)));
                        }
                        let position = move |x| range.at(f64::from((f32::from(x - bounds.origin.x) - left) / width));
                        let down = state.clone();
                        let start = Rc::clone(&change);
                        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                            if phase.bubble() && e.button == MouseButton::Left && hit.is_hovered(window) {
                                window.focus(&focus, cx);
                                down.update(cx, |s, _| s.1 = true);
                                start(&position(e.position.x), window, cx);
                                cx.stop_propagation();
                            }
                        });
                        let drag = state.clone();
                        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                            if phase.capture() && drag.read(cx).1 {
                                if e.pressed_button == Some(MouseButton::Left) {
                                    change(&position(e.position.x), window, cx);
                                    cx.stop_propagation();
                                } else {
                                    drag.update(cx, |s, _| s.1 = false);
                                }
                            }
                        });
                        window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                            if phase.capture() && e.button == MouseButton::Left && state.read(cx).1 {
                                state.update(cx, |s, _| s.1 = false);
                                cx.stop_propagation();
                            }
                        });
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::Range;
    #[test]
    fn positions_round_trip() {
        for range in [Range { min: -15, max: 20 }, Range { min: 0, max: 10 }, Range { min: 4, max: 4 }] {
            for n in range.min..=range.max {
                assert_eq!(range.at(range.fraction(n)), n);
            }
            assert_eq!(range.at(-1.), range.min);
            assert_eq!(range.at(2.), range.max);
        }
    }
}
