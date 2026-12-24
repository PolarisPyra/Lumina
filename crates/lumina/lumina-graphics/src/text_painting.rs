//! Shapes and paints single lines of interface text, with cached glyph layouts.

use gpui::{App, Font, FontWeight, Hsla, Pixels, Point, SharedString, TextRun, Window, font, point, px};
use crate::raster::HudTextCache;

/// Offset basis of the 64-bit FNV-1a hash.
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325_u64;
/// Prime of the 64-bit FNV-1a hash.
const FNV_PRIME: u64 = 0x0100_0000_01b3;
/// Steps per pixel a font size is rounded to in the cache key.
const FONT_SIZE_KEY_STEPS: f32 = 4.0;

/// Line height as a multiple of the font size.
const LINE_HEIGHT_FACTOR: f32 = 1.2;
/// Marquee speed in pixels per second at or below which the text stands still.
const MINIMUM_MARQUEE_SPEED: f32 = 0.1;
/// Space between two repetitions of a marquee text, as a multiple of the font size.
const MARQUEE_GAP_FACTOR: f32 = 2.5;
/// Seconds a marquee text rests at its start before it scrolls.
const MARQUEE_PAUSE_SECONDS: f32 = 1.5_f32;

#[inline]
/// Cache key of one shaped line.
#[must_use]
pub fn hud_text_key(text: &str, font_size: f32, color: Hsla, weight: FontWeight) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(FNV_PRIME);
    };
    mix(u64::from((font_size * FONT_SIZE_KEY_STEPS).round().to_bits()));
    mix(u64::from(color.h.to_bits()));
    mix(u64::from(color.s.to_bits()));
    mix(u64::from(color.l.to_bits()));
    mix(u64::from(color.a.to_bits()));
    mix(u64::from(weight.0.to_bits()));
    mix(text.len() as u64);
    for &b in text.as_bytes() {
        mix(u64::from(b));
    }
    h
}

/// The system interface font in `weight`.
#[must_use]
pub fn ui_font(weight: FontWeight) -> Font {
    Font { weight, ..font(".SystemUIFont") }
}

/// Paints left-aligned text, smoothly scrolling horizontally in a seamless marquee loop when wider than `max_width`.
pub fn paint_marquee_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    context: &mut App,
    position: Point<Pixels>,
    max_width: f32,
    speed_px_per_second: f32,
    animation_time: f32,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let text_width = f32::from(shaped.width);
    if text_width <= max_width || speed_px_per_second <= MINIMUM_MARQUEE_SPEED {
        let _ = shaped.paint(position, px(font_size * LINE_HEIGHT_FACTOR), gpui::TextAlign::Left, None, window, context);
        return;
    }
    let gap = font_size * MARQUEE_GAP_FACTOR;
    let cycle_distance = text_width + gap;
    let pause = MARQUEE_PAUSE_SECONDS;
    let scroll_duration = cycle_distance / speed_px_per_second;
    let t = animation_time.rem_euclid(pause + scroll_duration);
    let offset = if t < pause { 0.0 } else { (t - pause) * speed_px_per_second };
    let _ = shaped.paint(point(position.x - px(offset), position.y), px(font_size * LINE_HEIGHT_FACTOR), gpui::TextAlign::Left, None, window, context);
    let _ = shaped.paint(point(position.x - px(offset - cycle_distance), position.y), px(font_size * LINE_HEIGHT_FACTOR), gpui::TextAlign::Left, None, window, context);
}

/// Paints left-aligned text with its top-left corner at `position`.
pub fn paint_left_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    context: &mut App,
    position: Point<Pixels>,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let _ = shaped.paint(position, px(font_size * LINE_HEIGHT_FACTOR), gpui::TextAlign::Left, None, window, context);
}

/// Paints text centred on `center`.
pub fn paint_centered_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    context: &mut App,
    center: Point<Pixels>,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let origin = point(center.x - shaped.width * 0.5, center.y - px(font_size * 0.5));
    let _ = shaped.paint(origin, px(font_size * LINE_HEIGHT_FACTOR), gpui::TextAlign::Left, None, window, context);
}

/// Paints right-aligned text with its top-right corner at `right_top`.
pub fn paint_right_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    context: &mut App,
    right_top: Point<Pixels>,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let origin = point(right_top.x - shaped.width, right_top.y);
    let _ = shaped.paint(origin, px(font_size * LINE_HEIGHT_FACTOR), gpui::TextAlign::Left, None, window, context);
}
