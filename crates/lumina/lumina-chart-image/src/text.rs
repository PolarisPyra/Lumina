//! `GdipDrawString` and `GdipMeasureString` with one font, in points at 96 dpi.
//!
//! GDI+ pads a string by a sixth of the em on each side and puts the first baseline one ascent
//! below the layout point.

// Rust guideline compliant 2026-10-09

use swash::FontRef;
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Format, Vector};

use crate::canvas::Canvas;

/// Pixels per point at 96 dpi.
const PIXELS_PER_POINT: f32 = 96.0 / 72.0;
/// GDI+ string padding, as a share of the em, on each side.
const PADDING: f32 = 1.0 / 6.0;

/// Where a string is placed relative to its layout point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Align {
    /// The point is the string's left edge.
    Near,
    /// The point is the string's right edge (`StringAlignmentFar`).
    Far,
}

/// A font that draws strings onto a [`Canvas`].
pub(crate) struct Text<'a> {
    font: FontRef<'a>,
    context: ScaleContext,
}

impl<'a> Text<'a> {
    /// `None` if `data` is not a font.
    pub fn new(data: &'a [u8]) -> Option<Self> {
        Some(Self { font: FontRef::from_index(data, 0)?, context: ScaleContext::new() })
    }

    /// The box `GdipMeasureString` reports for `text` at `point`: `(x, y, width, height)`.
    pub fn measure(&self, text: &str, points: f32, (x, y): (f32, f32), align: Align) -> (f32, f32, f32, f32) {
        let size = points * PIXELS_PER_POINT;
        let metrics = self.font.metrics(&[]).scale(size);
        let glyphs = self.font.glyph_metrics(&[]).scale(size);
        let charmap = self.font.charmap();
        let advance: f32 = text.chars().map(|c| glyphs.advance_width(charmap.map(c))).sum();
        let width = advance + 2.0 * PADDING * size;
        let height = metrics.ascent + metrics.descent + metrics.leading;
        let left = match align {
            Align::Near => x,
            Align::Far => x - width,
        };
        (left, y, width, height)
    }

    /// Draws `text` in `color` at `point`.
    pub fn draw(&mut self, canvas: &mut Canvas, text: &str, points: f32, point: (f32, f32), align: Align, color: u32) {
        let size = points * PIXELS_PER_POINT;
        let (left, top, _, _) = self.measure(text, points, point, align);
        let ascent = self.font.metrics(&[]).scale(size).ascent;
        let glyphs = self.font.glyph_metrics(&[]).scale(size);
        let charmap = self.font.charmap();
        let mut scaler = self.context.builder(self.font).size(size).build();
        let (mut pen, baseline) = (left + PADDING * size, top + ascent);
        for c in text.chars() {
            let glyph = charmap.map(c);
            let offset = Vector::new(pen.fract(), baseline.fract());
            if let Some(image) = Render::new(&[Source::Outline]).format(Format::Alpha).offset(offset).render(&mut scaler, glyph) {
                let placement = image.placement;
                let origin = (pen.floor() as i32 + placement.left, baseline.floor() as i32 - placement.top);
                canvas.coverage(origin, (placement.width, placement.height), &image.data, color);
            }
            pen += glyphs.advance_width(glyph);
        }
    }
}
