//! A pixmap with the GDI+ calls the exporter makes, in GDI+ coordinates.
//!
//! The original leaves the pixel offset mode at its default, so a pixel's center is at integer
//! coordinates. tiny-skia puts it at `+0.5`; shapes are drawn with a half-pixel translation
//! to match. Lines and images are written pixel by pixel.

// Rust guideline compliant 2026-10-09

use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, PathBuilder, Pixmap, PremultipliedColorU8, Rect, Shader,
    SpreadMode, Stroke, Transform,
};

/// Converts a GDI+ `0xAARRGGBB` color.
pub(crate) fn argb(color: u32) -> Color {
    let [a, r, g, b] = color.to_be_bytes();
    Color::from_rgba8(r, g, b, a)
}

/// An integer rectangle of pixels, right and bottom exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Area {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Area {
    fn contains(self, x: i32, y: i32) -> bool {
        (self.x0..self.x1).contains(&x) && (self.y0..self.y1).contains(&y)
    }
}

/// Where a shape's fill comes from.
pub(crate) enum Fill {
    /// One color.
    Solid(u32),
    /// A vertical three-color gradient, repeating every `to − from` rows from row `from`.
    Gradient { colors: [u32; 3], from: f32, to: f32 },
}

/// The drawing surface.
pub(crate) struct Canvas {
    pixmap: Pixmap,
    clip: Option<(Area, Mask)>,
}

impl Canvas {
    /// A black canvas. `None` if a side is zero or too large.
    pub fn new(width: u32, height: u32) -> Option<Self> {
        let mut pixmap = Pixmap::new(width, height)?;
        pixmap.fill(Color::BLACK);
        Some(Self { pixmap, clip: None })
    }

    pub fn into_pixmap(self) -> Pixmap {
        self.pixmap
    }

    pub fn width(&self) -> i32 {
        self.pixmap.width() as i32
    }

    /// `GdipSetClipRectI`. `None` is `GdipResetClip`.
    pub fn set_clip(&mut self, area: Option<Area>) {
        self.clip = area.and_then(|area| {
            let mut mask = Mask::new(self.pixmap.width(), self.pixmap.height())?;
            let rect = Rect::from_ltrb(area.x0 as f32, area.y0 as f32, area.x1 as f32, area.y1 as f32)?;
            mask.fill_path(&PathBuilder::from_rect(rect), FillRule::Winding, false, Transform::identity());
            Some((area, mask))
        });
    }

    /// Blends one pixel, honoring the clip.
    fn blend(&mut self, x: i32, y: i32, source: PremultipliedColorU8) {
        if x < 0 || y < 0 || x >= self.pixmap.width() as i32 || y >= self.pixmap.height() as i32 {
            return;
        }
        if let Some((area, _)) = &self.clip
            && !area.contains(x, y)
        {
            return;
        }
        let width = self.pixmap.width() as usize;
        let pixel = &mut self.pixmap.pixels_mut()[y as usize * width + x as usize];
        *pixel = over(source, *pixel);
    }

    /// `GdipDrawLineI` with a 1-pixel pen, axis-aligned only: both ends are drawn.
    pub fn line(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), color: u32) {
        let source = premultiply(color, 255);
        for y in y0.min(y1)..=y0.max(y1) {
            for x in x0.min(x1)..=x0.max(x1) {
                self.blend(x, y, source);
            }
        }
    }

    /// `GdipDrawImageRectRect` with nearest-neighbor interpolation. A destination pixel takes
    /// the source pixel under its center.
    pub fn image(&mut self, source: &Pixmap, (dx, dy, dw, dh): (i32, i32, i32, i32), (sx, sy, sw, sh): (f32, f32, f32, f32)) {
        if dw <= 0 || dh <= 0 {
            return;
        }
        for row in 0..dh {
            let v = (sy + (row as f32 + 0.5) * sh / dh as f32).floor() as i32;
            for column in 0..dw {
                let u = (sx + (column as f32 + 0.5) * sw / dw as f32).floor() as i32;
                let Some(texel) = source.pixel(u as u32, v as u32) else { continue };
                self.blend(dx + column, dy + row, texel);
            }
        }
    }

    /// `GdipFillPolygon` with the alternate (even-odd) fill.
    pub fn fill_polygon(&mut self, points: &[(f32, f32)], fill: &Fill, anti_alias: bool) {
        let mut builder = PathBuilder::new();
        let Some((&(x, y), rest)) = points.split_first() else { return };
        builder.move_to(x, y);
        for &(x, y) in rest {
            builder.line_to(x, y);
        }
        builder.close();
        let Some(path) = builder.finish() else { return };
        let Some(paint) = paint(fill, anti_alias) else { return };
        let mask = self.clip.as_ref().map(|(_, mask)| mask);
        self.pixmap.fill_path(&path, &paint, FillRule::EvenOdd, half_pixel(), mask);
    }

    /// `GdipFillRectangle`.
    pub fn fill_rect(&mut self, (x, y, w, h): (f32, f32, f32, f32), fill: &Fill, anti_alias: bool) {
        self.fill_polygon(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], fill, anti_alias);
    }

    /// `GdipDrawPolygon` or `GdipDrawPath` with a 1-pixel pen.
    pub fn stroke(&mut self, points: &[(f32, f32)], closed: bool, color: u32, anti_alias: bool) {
        let mut builder = PathBuilder::new();
        let Some((&(x, y), rest)) = points.split_first() else { return };
        builder.move_to(x, y);
        for &(x, y) in rest {
            builder.line_to(x, y);
        }
        if closed {
            builder.close();
        }
        let Some(path) = builder.finish() else { return };
        let Some(paint) = paint(&Fill::Solid(color), anti_alias) else { return };
        let stroke = Stroke { width: 1.0, ..Stroke::default() };
        let mask = self.clip.as_ref().map(|(_, mask)| mask);
        self.pixmap.stroke_path(&path, &paint, &stroke, half_pixel(), mask);
    }

    /// Blends a glyph's coverage mask in one color.
    pub fn coverage(&mut self, (left, top): (i32, i32), (width, height): (u32, u32), alpha: &[u8], color: u32) {
        for (i, &coverage) in alpha.iter().enumerate().take((width * height) as usize) {
            if coverage == 0 {
                continue;
            }
            let (x, y) = ((i as u32 % width) as i32, (i as u32 / width) as i32);
            self.blend(left + x, top + y, premultiply(color, coverage));
        }
    }

    /// Copies `other` with its top-left corner at `(0, y)`.
    pub fn paste(&mut self, other: &Pixmap, y: i32) {
        self.pixmap.draw_pixmap(0, y, other.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
    }
}

/// Moves GDI+ coordinates onto tiny-skia pixel centers. The extra 1/256 pixel makes an edge
/// that falls exactly on a pixel center follow the top-left rule of GDI+: the pixel is inside on
/// the left and top edges and outside on the right and bottom.
fn half_pixel() -> Transform {
    const TIE_BREAK: f32 = 1.0 / 256.0;
    Transform::from_translate(0.5 - TIE_BREAK, 0.5 - TIE_BREAK)
}

fn paint(fill: &Fill, anti_alias: bool) -> Option<Paint<'static>> {
    let shader = match *fill {
        Fill::Solid(color) => Shader::SolidColor(argb(color)),
        Fill::Gradient { colors: [first, middle, last], from, to } => LinearGradient::new(
            (0.0, from).into(),
            (0.0, to).into(),
            vec![
                GradientStop::new(0.0, argb(first)),
                GradientStop::new(0.375, argb(middle)),
                GradientStop::new(0.625, argb(middle)),
                GradientStop::new(1.0, argb(last)),
            ],
            SpreadMode::Repeat,
            Transform::identity(),
        )?,
    };
    Some(Paint { shader, anti_alias, ..Paint::default() })
}

/// A `0xAARRGGBB` color scaled by a coverage, premultiplied.
fn premultiply(color: u32, coverage: u8) -> PremultipliedColorU8 {
    let [a, r, g, b] = color.to_be_bytes();
    let a = mul(a, coverage);
    PremultipliedColorU8::from_rgba(mul(r, a), mul(g, a), mul(b, a), a).unwrap_or(PremultipliedColorU8::TRANSPARENT)
}

/// Source over destination, premultiplied.
fn over(source: PremultipliedColorU8, destination: PremultipliedColorU8) -> PremultipliedColorU8 {
    let keep = 255 - source.alpha();
    let channel = |s: u8, d: u8| s.saturating_add(mul(d, keep));
    PremultipliedColorU8::from_rgba(
        channel(source.red(), destination.red()),
        channel(source.green(), destination.green()),
        channel(source.blue(), destination.blue()),
        channel(source.alpha(), destination.alpha()),
    )
    .unwrap_or(destination)
}

/// `a × b / 255`, rounded.
fn mul(a: u8, b: u8) -> u8 {
    let product = u32::from(a) * u32::from(b) + 128;
    ((product + (product >> 8)) >> 8) as u8
}
