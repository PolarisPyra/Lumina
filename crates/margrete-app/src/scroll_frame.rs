//! Scrollable GPUI surfaces with overlay thumbs and pointer dragging.

// Rust guideline compliant 2026-10-09

use std::rc::Rc;

use crate::design::{size::SCROLLBAR, ui};
use gpui::{
    App, Bounds, CursorStyle, Div, ElementId, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ScrollHandle, Stateful, Window, canvas, div, fill, point, prelude::*, px, size,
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

#[derive(Clone, Copy)]
struct RailMetrics {
    bounds: Bounds<Pixels>,
    usable: f32,
    thumb: f32,
    travel: f32,
}

impl RailMetrics {
    fn new(bounds: Bounds<Pixels>, visible: f64, range: f64) -> Option<Self> {
        let track_h = f32::from(bounds.size.height);
        let usable = track_h - RAIL_PAD_Y * 2.0;
        if range <= 0.0 || usable <= 0.0 {
            return None;
        }
        let total = (visible.max(1.0) + range).max(1.0);
        let ratio = (visible.max(1.0) / total) as f32;
        let thumb = (usable * ratio).max(RAIL_MIN_THUMB.min(usable)).min(usable * 0.9);
        let travel = (usable - thumb).max(0.0);
        Some(Self { bounds, usable, thumb, travel })
    }

    fn thumb_y_from_frac(self, frac_from_top: f32) -> f32 {
        RAIL_PAD_Y + frac_from_top.clamp(0.0, 1.0) * self.travel
    }

    fn frac_from_thumb_y(self, thumb_y: f32) -> f32 {
        if self.travel <= 0.0 { 0.0 } else { ((thumb_y - RAIL_PAD_Y) / self.travel).clamp(0.0, 1.0) }
    }

    fn paint_thumb(self, thumb_y: f32, active: bool, hovered: bool, window: &mut Window) {
        let hot = active || hovered;
        let width = if hot { 8.0 } else { 6.0 };
        let inset = (f32::from(self.bounds.size.width) - width) * 0.5;
        let rect = Bounds::new(self.bounds.origin + point(px(inset), px(thumb_y)), size(px(width), px(self.thumb)));
        let palette = ui();
        let color = if active {
            palette.text_secondary
        } else if hovered {
            palette.text_muted.opacity(0.9)
        } else {
            palette.text_muted.opacity(0.55)
        };
        window.paint_quad(fill(rect, color).corner_radii(px(width * 0.5)));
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
        Self { id: id.into(), handle }
    }
}

impl RenderOnce for VerticalScrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id, cx, |_, _| RailState::default());
        let handle = self.handle;
        let probe = handle.clone();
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
                        let max = f32::from(probe.max_offset().y);
                        let metrics = RailMetrics::new(bounds, f64::from(f32::from(bounds.size.height)), f64::from(max))?;
                        let hit = window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll);
                        Some((metrics, max, hit))
                    },
                    move |_, built, window, cx| {
                        let Some((metrics, max, hit)) = built else {
                            if state.read(cx).grab.is_some() {
                                state.update(cx, |s, _| s.grab = None);
                            }
                            return;
                        };
                        let offset_y = f32::from(handle.offset().y);
                        let frac = (-offset_y / max).clamp(0.0, 1.0);
                        let thumb_y = metrics.thumb_y_from_frac(frac);
                        let active = state.read(cx).grab.is_some();
                        let hovered = hit.is_hovered(window);
                        metrics.paint_thumb(thumb_y, active, hovered, window);

                        let seek = move |handle: &ScrollHandle, target_thumb_y: f32| {
                            let f = metrics.frac_from_thumb_y(target_thumb_y);
                            let mut cur = handle.offset();
                            cur.y = px(-f * max);
                            handle.set_offset(cur);
                        };

                        let down_state = state.clone();
                        let down_handle = handle.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            if phase.bubble() && event.button == MouseButton::Left && hit.is_hovered(window) {
                                let pos = f32::from(event.position.y - metrics.bounds.origin.y);
                                let grab = if (thumb_y..=thumb_y + metrics.thumb).contains(&pos) {
                                    pos - thumb_y
                                } else {
                                    let half = metrics.thumb * 0.5;
                                    seek(&down_handle, pos - half);
                                    half
                                };
                                down_state.update(cx, |s, _| s.grab = Some(grab));
                                window.refresh();
                                cx.stop_propagation();
                            }
                        });

                        let move_state = state.clone();
                        let move_handle = handle.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase.capture()
                                && let Some(grab) = move_state.read(cx).grab
                            {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    let pos = f32::from(event.position.y - metrics.bounds.origin.y);
                                    seek(&move_handle, pos - grab);
                                    cx.stop_propagation();
                                } else {
                                    move_state.update(cx, |s, _| s.grab = None);
                                }
                                window.refresh();
                            }
                        });

                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                            if phase.capture() && event.button == MouseButton::Left && state.read(cx).grab.is_some() {
                                state.update(cx, |s, _| s.grab = None);
                                window.refresh();
                                cx.stop_propagation();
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id, cx, |_, _| RailState::default());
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
                        let hit = window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll);
                        Some((metrics, hit))
                    },
                    move |_, built, window, cx| {
                        let Some((metrics, hit)) = built else {
                            if state.read(cx).grab.is_some() {
                                state.update(cx, |s, _| s.grab = None);
                            }
                            return;
                        };
                        if let Some(pos) = marker {
                            let total = (range + span).max(1.0);
                            let m_frac = ((pos - min) / total).clamp(0.0, 1.0) as f32;
                            let my = RAIL_PAD_Y + (1.0 - m_frac) * metrics.usable;
                            let marker_rect = Bounds::new(
                                metrics.bounds.origin + point(px(2.0), px((my - 1.0).clamp(0.0, f32::from(metrics.bounds.size.height) - 2.0))),
                                size(metrics.bounds.size.width - px(4.0), px(2.0)),
                            );
                            window.paint_quad(fill(marker_rect, ui().danger.opacity(0.85)).corner_radii(px(1.0)));
                        }

                        let frac_from_bottom = if range > 0.0 { ((value - min) / range).clamp(0.0, 1.0) as f32 } else { 0.0 };
                        let thumb_y = metrics.thumb_y_from_frac(1.0 - frac_from_bottom);
                        let active = state.read(cx).grab.is_some();
                        let hovered = hit.is_hovered(window);
                        metrics.paint_thumb(thumb_y, active, hovered, window);

                        let value_at = move |target_thumb_y: f32| -> f64 {
                            let frac_from_top = metrics.frac_from_thumb_y(target_thumb_y);
                            min + f64::from(1.0 - frac_from_top) * range
                        };

                        let down_state = state.clone();
                        let down_cb = Rc::clone(&on_scroll);
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            if phase.bubble() && event.button == MouseButton::Left && hit.is_hovered(window) {
                                let pos = f32::from(event.position.y - metrics.bounds.origin.y);
                                let grab = if (thumb_y..=thumb_y + metrics.thumb).contains(&pos) {
                                    pos - thumb_y
                                } else {
                                    let half = metrics.thumb * 0.5;
                                    down_cb(value_at(pos - half), window, cx);
                                    half
                                };
                                down_state.update(cx, |s, _| s.grab = Some(grab));
                                window.refresh();
                                cx.stop_propagation();
                            }
                        });

                        let move_state = state.clone();
                        let move_cb = Rc::clone(&on_scroll);
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase.capture()
                                && let Some(grab) = move_state.read(cx).grab
                            {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    let pos = f32::from(event.position.y - metrics.bounds.origin.y);
                                    move_cb(value_at(pos - grab), window, cx);
                                    cx.stop_propagation();
                                } else {
                                    move_state.update(cx, |s, _| s.grab = None);
                                }
                                window.refresh();
                            }
                        });

                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                            if phase.capture() && event.button == MouseButton::Left && state.read(cx).grab.is_some() {
                                state.update(cx, |s, _| s.grab = None);
                                window.refresh();
                                cx.stop_propagation();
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
        Self { id: id.into(), body, handle: None, horizontal: false }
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
        let thumb = (length * span / (span + max)).max(24.).min(length * 0.9);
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

    fn seek(self, scroll: &ScrollHandle, pos: f32) {
        let mut offset = scroll.offset();
        let value = px(self.offset(pos));
        if self.horizontal {
            offset.x = value;
        } else {
            offset.y = value;
        }
        scroll.set_offset(offset);
    }

    fn paint(self, scroll: ScrollHandle, state: gpui::Entity<State>, hit: gpui::Hitbox, window: &mut Window, cx: &App) {
        let start = self.start(self.axis(scroll.offset()));
        let active = state.read(cx).grab.is_some_and(|(axis, _)| axis == self.horizontal);
        let hot = active || hit.is_hovered(window);
        let width = if hot { 6. } else { 4. };
        let inset = (SCROLLBAR - width) * 0.5;
        let (x, y, w, h) =
            if self.horizontal { (start, inset, self.thumb, width) } else { (inset, start, width, self.thumb) };
        let rect = Bounds::new(self.bounds.origin + point(px(x), px(y)), size(px(w), px(h)));
        window.paint_quad(
            fill(rect, if hot { ui().text_muted } else { ui().border_strong }).corner_radii(px(width * 0.5)),
        );
        let down = state.clone();
        let handle = scroll.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase.bubble() && event.button == MouseButton::Left && hit.is_hovered(window) {
                let pos = self.axis(event.position - self.bounds.origin);
                let grab = if (start..=start + self.thumb).contains(&pos) { pos - start } else { self.thumb * 0.5 };
                self.seek(&handle, pos - grab);
                down.update(cx, |s, _| s.grab = Some((self.horizontal, grab)));
                window.refresh();
                cx.stop_propagation();
            }
        });
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase.capture()
                && let Some((axis, grab)) = state.read(cx).grab
                && axis == self.horizontal
            {
                if event.pressed_button == Some(MouseButton::Left) {
                    self.seek(&scroll, self.axis(event.position - self.bounds.origin) - grab);
                    cx.stop_propagation();
                } else {
                    state.update(cx, |s, _| s.grab = None);
                }
                window.refresh();
            }
        });
    }
}

impl RenderOnce for ScrollFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id, cx, |_, _| State::default());
        let handle = self.handle.unwrap_or_else(|| state.read(cx).scroll.clone());
        let body = self.body.size_full().track_scroll(&handle);
        let body = if self.horizontal { body.overflow_scroll() } else { body.overflow_y_scroll() };
        let probe = handle.clone();
        div().relative().flex_1().min_h_0().size_full().child(body).child(
            canvas(
                move |bounds, window, _| {
                    let max = probe.max_offset();
                    let x = if self.horizontal { f32::from(max.x) } else { 0. };
                    let y = f32::from(max.y);
                    [Track::new(bounds, y, false, x > 0.), Track::new(bounds, x, true, y > 0.)].map(|track| {
                        track.map(|t| (t, window.insert_hitbox(t.bounds, HitboxBehavior::BlockMouseExceptScroll)))
                    })
                },
                move |_, tracks, window, cx| {
                    for (track, hit) in tracks.into_iter().flatten() {
                        track.paint(handle.clone(), state.clone(), hit, window, cx);
                    }
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if phase.capture() && event.button == MouseButton::Left && state.read(cx).grab.is_some() {
                            state.update(cx, |s, _| s.grab = None);
                            window.refresh();
                            cx.stop_propagation();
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
            for frac in [0.0_f32, 0.25, 0.63, 1.0] {
                let y = m.thumb_y_from_frac(frac);
                assert!((m.frac_from_thumb_y(y) - frac).abs() < 0.001);
            }
            // Bottom-up timeline mapping: min sits at bottom (frac_from_top = 1.0), max sits at top (0.0).
            let y_bottom = m.thumb_y_from_frac(1.0);
            let y_top = m.thumb_y_from_frac(0.0);
            assert!(y_bottom > y_top);
            assert!((1.0 - m.frac_from_thumb_y(y_bottom)).abs() < 0.001);
            assert!((1.0 - m.frac_from_thumb_y(y_top) - 1.0).abs() < 0.001);
        }
    }
}
