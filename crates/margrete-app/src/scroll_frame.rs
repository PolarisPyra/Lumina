//! Scrollable GPUI surfaces with overlay thumbs and pointer dragging.

// Rust guideline compliant 2026-10-09

use crate::design::{size::SCROLLBAR, ui};
use gpui::{
    App, Bounds, Div, ElementId, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollHandle, Stateful, Window, canvas, div, fill, point, prelude::*, px, size,
};

#[derive(Default)]
struct State {
    scroll: ScrollHandle,
    grab: Option<(bool, f32)>,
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
}
