//! Integer sliders keep the owning dialog's value as their only source of truth.

// Rust guideline compliant 2026-10-09

use crate::design::{radius, size as sizes, ui};
use gpui::{
    App, Bounds, Corners, ElementId, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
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
        Self {
            id: id.into(),
            label,
            range: Range {
                min: a.min(b),
                max: a.max(b),
            },
            value,
            change: Rc::new(change),
        }
    }
}

/// Paints a Material 3 Expressive slider over `bounds`: a thick track split by a bar handle at
/// `fraction` of the width past `left`, a gap on either side of it, outer ends fully round and
/// the ends at the gaps nearly square, and a stop dot at the end of the inactive track. The
/// handle narrows while `dragging`.
fn paint_track(
    bounds: Bounds<gpui::Pixels>,
    left: f32,
    fraction: f32,
    dragging: bool,
    window: &mut Window,
) {
    const TRACK: f32 = 12.;
    const GAP: f32 = 4.;
    const HANDLE_WIDTH: f32 = 4.;
    const HANDLE_WIDTH_DRAGGING: f32 = 2.;
    /// Corner radius of the track's ends at the gaps.
    const INNER_CORNER_RADIUS: f32 = 2.;
    /// Radius and diameter of the stop dot.
    const STOP_RADIUS: f32 = 2.;
    const STOP_SIZE: f32 = 4.;
    let handle = if dragging { HANDLE_WIDTH_DRAGGING } else { HANDLE_WIDTH };
    let width = (f32::from(bounds.size.width) - 2. * left).max(1.);
    let full = f32::from(bounds.size.height);
    let mid = full / 2.;
    let centre = left + width * fraction;
    let right = left + width;
    let (outer, inner) = (px(TRACK / 2.), px(INNER_CORNER_RADIUS));
    let quad = |x: f32, y: f32, w: f32, h: f32| {
        Bounds::new(
            bounds.origin + point(px(x), px(y)),
            size(px(w.max(0.)), px(h)),
        )
    };
    let active_end = centre - handle / 2. - GAP;
    if active_end > left {
        let corners = Corners {
            top_left: outer,
            bottom_left: outer,
            top_right: inner,
            bottom_right: inner,
        };
        window.paint_quad(
            fill(
                quad(left, mid - TRACK / 2., active_end - left, TRACK),
                ui().accent,
            )
            .corner_radii(corners),
        );
    }
    let rest_start = centre + handle / 2. + GAP;
    if rest_start < right {
        let corners = Corners {
            top_left: inner,
            bottom_left: inner,
            top_right: outer,
            bottom_right: outer,
        };
        window.paint_quad(
            fill(
                quad(rest_start, mid - TRACK / 2., right - rest_start, TRACK),
                ui().accent_container,
            )
            .corner_radii(corners),
        );
        if right - rest_start > TRACK {
            window.paint_quad(
                fill(quad(right - TRACK / 2. - STOP_RADIUS, mid - STOP_RADIUS, STOP_SIZE, STOP_SIZE), ui().accent)
                    .corner_radii(px(STOP_RADIUS)),
            );
        }
    }
    window.paint_quad(
        fill(quad(centre - handle / 2., 0., handle, full), ui().accent)
            .corner_radii(px(handle / 2.)),
    );
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, context: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            range,
            value,
            change,
        } = self;
        let state = window.use_keyed_state(id.clone(), context, |_, context| {
            (context.focus_handle().tab_stop(true), false)
        });
        let focus = state.read(context).0.clone();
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
            .rounded(px(radius::SMALL))
            .focus(|s| s.bg(ui().hover))
            .cursor_pointer()
            .on_key_down(move |event, window, context| {
                let next = match event.keystroke.key.as_str() {
                    "left" | "down" => value.saturating_sub(1),
                    "right" | "up" => value.saturating_add(1),
                    "home" => range.min,
                    "end" => range.max,
                    _ => return,
                };
                keys(&next.clamp(range.min, range.max), window, context);
                context.stop_propagation();
            })
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hit, window, context| {
                        let left = 2.;
                        let width = (f32::from(bounds.size.width) - 2. * left).max(1.);
                        paint_track(
                            bounds,
                            left,
                            range.fraction(value) as f32,
                            state.read(context).1,
                            window,
                        );
                        let position = move |x| {
                            range.at(f64::from((f32::from(x - bounds.origin.x) - left) / width))
                        };
                        let down = state.clone();
                        let start = Rc::clone(&change);
                        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, context| {
                            if phase.bubble()
                                && e.button == MouseButton::Left
                                && hit.is_hovered(window)
                            {
                                window.focus(&focus, context);
                                down.update(context, |s, _| s.1 = true);
                                start(&position(e.position.x), window, context);
                                context.stop_propagation();
                            }
                        });
                        let drag = state.clone();
                        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, context| {
                            if phase.capture() && drag.read(context).1 {
                                if e.pressed_button == Some(MouseButton::Left) {
                                    change(&position(e.position.x), window, context);
                                    context.stop_propagation();
                                } else {
                                    drag.update(context, |s, _| s.1 = false);
                                }
                            }
                        });
                        window.on_mouse_event(move |e: &MouseUpEvent, phase, _, context| {
                            if phase.capture() && e.button == MouseButton::Left && state.read(context).1
                            {
                                state.update(context, |s, _| s.1 = false);
                                context.stop_propagation();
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
        for range in [
            Range { min: -15, max: 20 },
            Range { min: 0, max: 10 },
            Range { min: 4, max: 4 },
        ] {
            for n in range.min..=range.max {
                assert_eq!(range.at(range.fraction(n)), n);
            }
            assert_eq!(range.at(-1.), range.min);
            assert_eq!(range.at(2.), range.max);
        }
    }
}
