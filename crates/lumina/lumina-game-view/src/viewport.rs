//! Placement of the 16:9 frame inside its pane.

use gpui::{Bounds, Pixels};

/// The playfield is 16:9.
const ASPECT_WIDTH: f32 = 16.0;
const ASPECT_HEIGHT: f32 = 9.0;

/// The centered 16:9 playfield inside the available panel bounds.
#[must_use]
pub fn fit_16_9(bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    let bw = f32::from(bounds.size.width).max(1.0);
    let bh = f32::from(bounds.size.height).max(1.0);
    let (w, h) = if bw * ASPECT_HEIGHT > bh * ASPECT_WIDTH { (bh * ASPECT_WIDTH / ASPECT_HEIGHT, bh) } else { (bw, bw * ASPECT_HEIGHT / ASPECT_WIDTH) };
    let origin = gpui::point(bounds.origin.x + gpui::px((bw - w) * 0.5), bounds.origin.y + gpui::px((bh - h) * 0.5));
    Bounds::new(origin, gpui::size(gpui::px(w), gpui::px(h)))
}

pub(crate) fn snap_to_device_pixels(fitted: Bounds<Pixels>, scale: f32, framebuffer_width: u32, framebuffer_height: u32) -> Bounds<Pixels> {
    let scale = scale.max(f32::EPSILON);
    let (w, h) = (framebuffer_width as f32, framebuffer_height as f32);
    let cx = (f32::from(fitted.origin.x) + f32::from(fitted.size.width) * 0.5) * scale;
    let cy = (f32::from(fitted.origin.y) + f32::from(fitted.size.height) * 0.5) * scale;
    let (x0, y0) = ((cx - w * 0.5).round(), (cy - h * 0.5).round());
    let origin = gpui::point(gpui::px(x0 / scale), gpui::px(y0 / scale));
    Bounds::new(origin, gpui::size(gpui::px(w / scale), gpui::px(h / scale)))
}
