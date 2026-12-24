//! Scrollable GPUI surfaces with overlay thumbs and pointer dragging.

// Rust guideline compliant 2026-10-09

use std::rc::Rc;

use crate::design::{size::SCROLLBAR, ui};
use gpui::{
    App, Bounds, CursorStyle, Div, ElementId, HitboxBehavior, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollHandle, Stateful, Window, canvas, div, fill,
    point, prelude::*, px, size,
};

#[derive(Default)]
struct State {
    scroll: ScrollHandle,
    grab: Option<(bool, f32)>,
}

#[derive(Default)]
struct RailState {
    grab: Option<f32>,
}

/// Vertical inset at the top and bottom of a dedicated scrollbar rail so the rounded pill does
/// not kiss the rail border.
const RAIL_PAD_Y: f32 = 3.0;
/// Minimum thumb height in pixels so huge lists and long charts stay easy to grab.
const RAIL_MIN_THUMB: f32 = 28.0;
/// Largest share of the rail the thumb takes.
const RAIL_MAX_THUMB_SHARE: f32 = 0.9;

/// Looks of a rail's thumb.
mod rail_thumb {
    /// Width in pixels at rest.
    pub const WIDTH: f32 = 6.0;
    /// Width in pixels while dragged or under the pointer.
    pub const HOT_WIDTH: f32 = 8.0;
    pub const OPACITY: f32 = 0.55;
    pub const HOVER_OPACITY: f32 = 0.9;
}

/// The line across a rail at the marked position, in pixels.
mod rail_marker {
    /// Distance from the left side of the rail.
    pub const INSET: f32 = 2.0;
    /// What the line is shorter than the rail's width by.
    pub const INSET_BOTH_SIDES: f32 = 4.0;
    pub const THICKNESS: f32 = 2.0;
    pub const CORNER_RADIUS: f32 = 1.0;
    pub const OPACITY: f32 = 0.85;
}

/// The thumb of an overlay scrollbar.
mod overlay_thumb {
    /// Shortest thumb in pixels.
    pub const MIN_LENGTH: f32 = 24.;
    /// Largest share of the track the thumb takes.
    pub const MAX_SHARE: f32 = 0.9;
    /// Width in pixels at rest.
    pub const WIDTH: f32 = 4.;
    /// Width in pixels while dragged or under the pointer.
    pub const HOT_WIDTH: f32 = 6.;
}

#[derive(Clone, Copy)]
struct RailMetrics {
    bounds: Bounds<Pixels>,
    usable: f32,
    thumb: f32,
    travel: f32,
}

impl RailMetrics {
    fn new(bounds: Bounds<Pixels>, visible: f64, range: f64) -> Option<Self> {
        let track_height = f32::from(bounds.size.height);
        let usable = track_height - RAIL_PAD_Y * 2.0;
        if range <= 0.0 || usable <= 0.0 {
            return None;
        }
        let total = (visible.max(1.0) + range).max(1.0);
        let ratio = (visible.max(1.0) / total) as f32;
        let thumb = (usable * ratio)
            .max(RAIL_MIN_THUMB.min(usable))
            .min(usable * RAIL_MAX_THUMB_SHARE);
        let travel = (usable - thumb).max(0.0);
        Some(Self {
            bounds,
            usable,
            thumb,
            travel,
        })
    }

    fn thumb_y_from_fraction(self, fraction_from_top: f32) -> f32 {
        RAIL_PAD_Y + fraction_from_top.clamp(0.0, 1.0) * self.travel
    }

    fn fraction_from_thumb_y(self, thumb_y: f32) -> f32 {
        if self.travel <= 0.0 {
            0.0
        } else {
            ((thumb_y - RAIL_PAD_Y) / self.travel).clamp(0.0, 1.0)
        }
    }

    fn paint_thumb(self, thumb_y: f32, active: bool, hovered: bool, window: &mut Window) {
        let hot = active || hovered;
        let width = if hot { rail_thumb::HOT_WIDTH } else { rail_thumb::WIDTH };
        let inset = (f32::from(self.bounds.size.width) - width) * 0.5;
        let rectangle = Bounds::new(
            self.bounds.origin + point(px(inset), px(thumb_y)),
            size(px(width), px(self.thumb)),
        );
        let palette = ui();
        let color = if active {
            palette.text_secondary
        } else if hovered {
            palette.text_muted.opacity(rail_thumb::HOVER_OPACITY)
        } else {
            palette.text_muted.opacity(rail_thumb::OPACITY)
        };
        window.paint_quad(fill(rectangle, color).corner_radii(px(width * 0.5)));
    }
}

/// Dedicated, non-overlapping vertical scrollbar rail bound to any GPUI [`ScrollHandle`]
/// (including `UniformListScrollHandle`'s `base_handle`). Place as a sibling beside the
/// scrolling container in a horizontal flex row so the thumb never overlaps content.
#[derive(IntoElement)]
pub(crate) struct VerticalScrollbar {
    id: ElementId,
    handle: ScrollHandle,
}

impl VerticalScrollbar {
    pub(crate) fn new(id: impl Into<ElementId>, handle: ScrollHandle) -> Self {
        Self {
            id: id.into(),
            handle,
        }
    }
}

impl RenderOnce for VerticalScrollbar {
    fn render(self, window: &mut Window, context: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id, context, |_, _| RailState::default());
        let handle = self.handle;
        let probe = handle.clone();
        div()
            .flex_none()
            .w(px(SCROLLBAR))
            .h_full()
            .cursor(CursorStyle::Arrow)
            .child(
                canvas(
                    move |bounds, window, _| {
                        let max = f32::from(probe.max_offset().y);
                        let metrics = RailMetrics::new(
                            bounds,
                            f64::from(f32::from(bounds.size.height)),
                            f64::from(max),
                        )?;
                        let hit =
                            window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll);
                        Some((metrics, max, hit))
                    },
                    move |_, built, window, context| {
                        let Some((metrics, max, hit)) = built else {
                            if state.read(context).grab.is_some() {
                                state.update(context, |s, _| s.grab = None);
                            }
                            return;
                        };
                        let offset_y = f32::from(handle.offset().y);
                        let fraction = (-offset_y / max).clamp(0.0, 1.0);
                        let thumb_y = metrics.thumb_y_from_fraction(fraction);
                        let active = state.read(context).grab.is_some();
                        let hovered = hit.is_hovered(window);
                        metrics.paint_thumb(thumb_y, active, hovered, window);

                        let seek = move |handle: &ScrollHandle, target_thumb_y: f32| {
                            let f = metrics.fraction_from_thumb_y(target_thumb_y);
                            let mut current = handle.offset();
                            current.y = px(-f * max);
                            handle.set_offset(current);
                        };

                        let down_state = state.clone();
                        let down_handle = handle.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, context| {
                            if phase.bubble()
                                && event.button == MouseButton::Left
                                && hit.is_hovered(window)
                            {
                                let position = f32::from(event.position.y - metrics.bounds.origin.y);
                                let grab = if (thumb_y..=thumb_y + metrics.thumb).contains(&position) {
                                    position - thumb_y
                                } else {
                                    let half = metrics.thumb * 0.5;
                                    seek(&down_handle, position - half);
                                    half
                                };
                                down_state.update(context, |s, _| s.grab = Some(grab));
                                window.refresh();
                                context.stop_propagation();
                            }
                        });

                        let move_state = state.clone();
                        let move_handle = handle.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, context| {
                            if phase.capture()
                                && let Some(grab) = move_state.read(context).grab
                            {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    let position = f32::from(event.position.y - metrics.bounds.origin.y);
                                    seek(&move_handle, position - grab);
                                    context.stop_propagation();
                                } else {
                                    move_state.update(context, |s, _| s.grab = None);
                                }
                                window.refresh();
                            }
                        });

                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, context| {
                            if phase.capture()
                                && event.button == MouseButton::Left
                                && state.read(context).grab.is_some()
                            {
                                state.update(context, |s, _| s.grab = None);
                                window.refresh();
                                context.stop_propagation();
                            }
                        });
                    },
                )
                .size_full(),
            )
    }
}

type ScrollCallback = Rc<dyn Fn(f64, &mut Window, &mut App)>;

/// Dedicated, non-overlapping vertical scrollbar rail for bottom-to-top rhythm-game timelines
/// (`min` at the bottom of the rail, `max` at the top).
#[derive(IntoElement)]
pub(crate) struct TimelineScrollbar {
    id: ElementId,
    min: f64,
    max: f64,
    span: f64,
    value: f64,
    marker: Option<f64>,
    on_scroll: ScrollCallback,
}

impl TimelineScrollbar {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        min: f64,
        max: f64,
        span: f64,
        value: f64,
        on_scroll: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            min,
            max: max.max(min),
            span: span.max(1.0),
            value,
            marker: None,
            on_scroll: Rc::new(on_scroll),
        }
    }

    pub(crate) fn marker(mut self, position: f64) -> Self {
        self.marker = Some(position);
        self
    }
}

impl RenderOnce for TimelineScrollbar {
    fn render(self, window: &mut Window, context: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id, context, |_, _| RailState::default());
        let min = self.min;
        let max = self.max;
        let range = (max - min).max(0.0);
        let span = self.span;
        let value = self.value;
        let marker = self.marker;
        let on_scroll = self.on_scroll;
        let palette = ui();

        div()
            .flex_none()
            .w(px(SCROLLBAR))
            .h_full()
            .bg(palette.raised)
            .border_l_1()
            .border_color(palette.border)
            .cursor(CursorStyle::Arrow)
            .child(
                canvas(
                    move |bounds, window, _| {
                        let metrics = RailMetrics::new(bounds, span, range)?;
                        let hit =
                            window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll);
                        Some((metrics, hit))
                    },
                    move |_, built, window, context| {
                        let Some((metrics, hit)) = built else {
                            if state.read(context).grab.is_some() {
                                state.update(context, |s, _| s.grab = None);
                            }
                            return;
                        };
                        if let Some(position) = marker {
                            let total = (range + span).max(1.0);
                            let m_fraction = ((position - min) / total).clamp(0.0, 1.0) as f32;
                            let my = RAIL_PAD_Y + (1.0 - m_fraction) * metrics.usable;
                            let marker_rectangle = Bounds::new(
                                metrics.bounds.origin
                                    + point(
                                        px(rail_marker::INSET),
                                        px((my - 1.0).clamp(
                                            0.0,
                                            f32::from(metrics.bounds.size.height) - rail_marker::THICKNESS,
                                        )),
                                    ),
                                size(metrics.bounds.size.width - px(rail_marker::INSET_BOTH_SIDES), px(rail_marker::THICKNESS)),
                            );
                            window.paint_quad(
                                fill(marker_rectangle, ui().danger.opacity(rail_marker::OPACITY)).corner_radii(px(rail_marker::CORNER_RADIUS)),
                            );
                        }

                        let fraction_from_bottom = if range > 0.0 {
                            ((value - min) / range).clamp(0.0, 1.0) as f32
                        } else {
                            0.0
                        };
                        let thumb_y = metrics.thumb_y_from_fraction(1.0 - fraction_from_bottom);
                        let active = state.read(context).grab.is_some();
                        let hovered = hit.is_hovered(window);
                        metrics.paint_thumb(thumb_y, active, hovered, window);

                        let value_at = move |target_thumb_y: f32| -> f64 {
                            let fraction_from_top = metrics.fraction_from_thumb_y(target_thumb_y);
                            min + f64::from(1.0 - fraction_from_top) * range
                        };

                        let down_state = state.clone();
                        let down_callback = Rc::clone(&on_scroll);
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, context| {
                            if phase.bubble()
                                && event.button == MouseButton::Left
                                && hit.is_hovered(window)
                            {
                                let position = f32::from(event.position.y - metrics.bounds.origin.y);
                                let grab = if (thumb_y..=thumb_y + metrics.thumb).contains(&position) {
                                    position - thumb_y
                                } else {
                                    let half = metrics.thumb * 0.5;
                                    down_callback(value_at(position - half), window, context);
                                    half
                                };
                                down_state.update(context, |s, _| s.grab = Some(grab));
                                window.refresh();
                                context.stop_propagation();
                            }
                        });

                        let move_state = state.clone();
                        let move_callback = Rc::clone(&on_scroll);
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, context| {
                            if phase.capture()
                                && let Some(grab) = move_state.read(context).grab
                            {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    let position = f32::from(event.position.y - metrics.bounds.origin.y);
                                    move_callback(value_at(position - grab), window, context);
                                    context.stop_propagation();
                                } else {
                                    move_state.update(context, |s, _| s.grab = None);
                                }
                                window.refresh();
                            }
                        });

                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, context| {
                            if phase.capture()
                                && event.button == MouseButton::Left
                                && state.read(context).grab.is_some()
                            {
                                state.update(context, |s, _| s.grab = None);
                                window.refresh();
                                context.stop_propagation();
                            }
                        });
                    },
                )
                .size_full(),
            )
    }
}

#[derive(IntoElement)]
pub(crate) struct ScrollFrame {
    id: ElementId,
    body: Stateful<Div>,
    handle: Option<ScrollHandle>,
    horizontal: bool,
}

impl ScrollFrame {
    pub(crate) fn new(id: impl Into<ElementId>, body: Stateful<Div>) -> Self {
        Self {
            id: id.into(),
            body,
            handle: None,
            horizontal: false,
        }
    }

    pub(crate) fn track(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    pub(crate) fn both(mut self) -> Self {
        self.horizontal = true;
        self
    }
}

#[derive(Clone, Copy)]
struct Track {
    horizontal: bool,
    bounds: Bounds<Pixels>,
    length: f32,
    max: f32,
    thumb: f32,
}

impl Track {
    fn new(bounds: Bounds<Pixels>, max: f32, horizontal: bool, corner: bool) -> Option<Self> {
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        let span = if horizontal { width } else { height };
        let length = span - if corner { SCROLLBAR } else { 0. };
        if max <= 0. || length <= 0. {
            return None;
        }
        let thumb = (length * span / (span + max)).max(overlay_thumb::MIN_LENGTH).min(length * overlay_thumb::MAX_SHARE);
        let (x, y, w, h) = if horizontal {
            (0., height - SCROLLBAR, length, SCROLLBAR)
        } else {
            (width - SCROLLBAR, 0., SCROLLBAR, length)
        };
        Some(Self {
            horizontal,
            bounds: Bounds::new(bounds.origin + point(px(x), px(y)), size(px(w), px(h))),
            length,
            max,
            thumb,
        })
    }

    fn axis(self, p: Point<Pixels>) -> f32 {
        f32::from(if self.horizontal { p.x } else { p.y })
    }

    fn start(self, offset: f32) -> f32 {
        (-offset / self.max).clamp(0., 1.) * (self.length - self.thumb)
    }

    fn offset(self, start: f32) -> f32 {
        -(start / (self.length - self.thumb)).clamp(0., 1.) * self.max
    }

    fn seek(self, scroll: &ScrollHandle, position: f32) {
        let mut offset = scroll.offset();
        let value = px(self.offset(position));
        if self.horizontal {
            offset.x = value;
        } else {
            offset.y = value;
        }
        scroll.set_offset(offset);
    }

    fn paint(
        self,
        scroll: ScrollHandle,
        state: gpui::Entity<State>,
        hit: gpui::Hitbox,
        window: &mut Window,
        context: &App,
    ) {
        let start = self.start(self.axis(scroll.offset()));
        let active = state
            .read(context)
            .grab
            .is_some_and(|(axis, _)| axis == self.horizontal);
        let hot = active || hit.is_hovered(window);
        let width = if hot { overlay_thumb::HOT_WIDTH } else { overlay_thumb::WIDTH };
        let inset = (SCROLLBAR - width) * 0.5;
        let (x, y, w, h) = if self.horizontal {
            (start, inset, self.thumb, width)
        } else {
            (inset, start, width, self.thumb)
        };
        let rectangle = Bounds::new(self.bounds.origin + point(px(x), px(y)), size(px(w), px(h)));
        window.paint_quad(
            fill(
                rectangle,
                if hot {
                    ui().text_muted
                } else {
                    ui().border_strong
                },
            )
            .corner_radii(px(width * 0.5)),
        );
        let down = state.clone();
        let handle = scroll.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, context| {
            if phase.bubble() && event.button == MouseButton::Left && hit.is_hovered(window) {
                let position = self.axis(event.position - self.bounds.origin);
                let grab = if (start..=start + self.thumb).contains(&position) {
                    position - start
                } else {
                    self.thumb * 0.5
                };
                self.seek(&handle, position - grab);
                down.update(context, |s, _| s.grab = Some((self.horizontal, grab)));
                window.refresh();
                context.stop_propagation();
            }
        });
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, context| {
            if phase.capture()
                && let Some((axis, grab)) = state.read(context).grab
                && axis == self.horizontal
            {
                if event.pressed_button == Some(MouseButton::Left) {
                    self.seek(
                        &scroll,
                        self.axis(event.position - self.bounds.origin) - grab,
                    );
                    context.stop_propagation();
                } else {
                    state.update(context, |s, _| s.grab = None);
                }
                window.refresh();
            }
        });
    }
}

impl RenderOnce for ScrollFrame {
    fn render(self, window: &mut Window, context: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id, context, |_, _| State::default());
        let handle = self.handle.unwrap_or_else(|| state.read(context).scroll.clone());
        let body = self.body.size_full().track_scroll(&handle);
        let body = if self.horizontal {
            body.overflow_scroll()
        } else {
            body.overflow_y_scroll()
        };
        let probe = handle.clone();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .size_full()
            .child(body)
            .child(
                canvas(
                    move |bounds, window, _| {
                        let max = probe.max_offset();
                        let x = if self.horizontal {
                            f32::from(max.x)
                        } else {
                            0.
                        };
                        let y = f32::from(max.y);
                        [
                            Track::new(bounds, y, false, x > 0.),
                            Track::new(bounds, x, true, y > 0.),
                        ]
                        .map(|track| {
                            track.map(|t| {
                                (
                                    t,
                                    window.insert_hitbox(
                                        t.bounds,
                                        HitboxBehavior::BlockMouseExceptScroll,
                                    ),
                                )
                            })
                        })
                    },
                    move |_, tracks, window, context| {
                        for (track, hit) in tracks.into_iter().flatten() {
                            track.paint(handle.clone(), state.clone(), hit, window, context);
                        }
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, context| {
                            if phase.capture()
                                && event.button == MouseButton::Left
                                && state.read(context).grab.is_some()
                            {
                                state.update(context, |s, _| s.grab = None);
                                window.refresh();
                                context.stop_propagation();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thumb_and_scroll_offsets_round_trip() {
        let bounds = Bounds::new(point(px(20.), px(50.)), size(px(400.), px(220.)));
        for axis in [false, true] {
            assert!(Track::new(bounds, 0., axis, false).is_none());
            for max in [1., 120., 8000.] {
                let t = Track::new(bounds, max, axis, true).unwrap();
                for offset in [0., -max * 0.37, -max] {
                    assert!((t.offset(t.start(offset)) - offset).abs() < 0.001);
                }
                assert!((t.offset(999.) + max).abs() < 0.001);
            }
        }
    }

    #[test]
    fn rail_metrics_round_trip_top_down_and_bottom_up() {
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(SCROLLBAR), px(400.)));
        assert!(RailMetrics::new(bounds, 400.0, 0.0).is_none());
        for range in [100.0, 2000.0, 120_000.0] {
            let m = RailMetrics::new(bounds, 400.0, range).unwrap();
            assert!(m.thumb >= RAIL_MIN_THUMB);
            assert!(m.thumb <= m.usable * 0.9 + 0.01);
            for fraction in [0.0_f32, 0.25, 0.63, 1.0] {
                let y = m.thumb_y_from_fraction(fraction);
                assert!((m.fraction_from_thumb_y(y) - fraction).abs() < 0.001);
            }
            // Bottom-up timeline mapping: min sits at bottom (frac_from_top = 1.0), max sits at top (0.0).
            let y_bottom = m.thumb_y_from_fraction(1.0);
            let y_top = m.thumb_y_from_fraction(0.0);
            assert!(y_bottom > y_top);
            assert!((1.0 - m.fraction_from_thumb_y(y_bottom)).abs() < 0.001);
            assert!((1.0 - m.fraction_from_thumb_y(y_top) - 1.0).abs() < 0.001);
        }
    }
}
