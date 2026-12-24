//! A pixmap with the GDI+ calls the exporter makes, in GDI+ coordinates.
//!
//! The original leaves the pixel offset mode at its default, so a pixel's center is at integer
//! coordinates. tiny-skia puts it at `+0.5`; shapes are drawn with a half-pixel translation
//! to match. Lines and images are written pixel by pixel.

// Rust guideline compliant 2026-10-09

use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, PathBuilder, Pixmap, PremultipliedColorU8, Shader,
    SpreadMode, Stroke, Transform,
};

/// Where a gradient's middle color starts and ends (`docs/chart-image.md`, Bodies).
const GRADIENT_MIDDLE_START: f32 = 0.375;
const GRADIENT_MIDDLE_END: f32 = 0.625;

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

    fn clamp_to(self, width: i32, height: i32) -> (usize, usize, usize, usize) {
        let x0 = self.x0.clamp(0, width) as usize;
        let y0 = self.y0.clamp(0, height) as usize;
        let x1 = self.x1.clamp(0, width) as usize;
        let y1 = self.y1.clamp(0, height) as usize;
        (x0, y0, x1, y1)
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
    clip_area: Option<Area>,
    /// Reusable full-image clip mask updated in-place across columns (avoids per-column allocation).
    clip_mask: Option<Mask>,
}

impl Canvas {
    /// A black canvas. `None` if a side is zero or too large.
    pub fn new(width: u32, height: u32) -> Option<Self> {
        let mut pixmap = Pixmap::new(width, height)?;
        pixmap.fill(Color::BLACK);
        Some(Self { pixmap, clip_area: None, clip_mask: None })
    }

    pub fn into_pixmap(self) -> Pixmap {
        self.pixmap
    }

    pub fn width(&self) -> i32 {
        self.pixmap.width() as i32
    }

    /// `GdipSetClipRectI`. `None` is `GdipResetClip`.
    pub fn set_clip(&mut self, area: Option<Area>) {
        let width = self.pixmap.width() as i32;
        let height = self.pixmap.height() as i32;
        let stride = self.pixmap.width() as usize;
        if let (Some(old), Some(mask)) = (self.clip_area.take(), self.clip_mask.as_mut()) {
            let (x0, y0, x1, y1) = old.clamp_to(width, height);
            if x0 < x1 && y0 < y1 {
                let data = mask.data_mut();
                for y in y0..y1 {
                    let row = y * stride;
                    data[row + x0..row + x1].fill(0);
                }
            }
        }
        let Some(area) = area else { return };
        if area.x1 <= area.x0 || area.y1 <= area.y0 {
            return;
        }
        let mask = if let Some(m) = self.clip_mask.as_mut() {
            m
        } else {
            let Some(m) = Mask::new(self.pixmap.width(), self.pixmap.height()) else { return };
            self.clip_mask.insert(m)
        };
        let (x0, y0, x1, y1) = area.clamp_to(width, height);
        if x0 < x1 && y0 < y1 {
            let data = mask.data_mut();
            for y in y0..y1 {
                let row = y * stride;
                data[row + x0..row + x1].fill(255);
            }
        }
        self.clip_area = Some(area);
    }

    /// Active clip bounds intersected with the canvas rectangle.
    fn bounds(&self) -> Area {
        let full = Area { x0: 0, y0: 0, x1: self.pixmap.width() as i32, y1: self.pixmap.height() as i32 };
        match self.clip_area {
            Some(c) => Area {
                x0: full.x0.max(c.x0),
                y0: full.y0.max(c.y0),
                x1: full.x1.min(c.x1),
                y1: full.y1.min(c.y1),
            },
            None => full,
        }
    }

    /// Blends one pixel, honoring the clip.
    fn blend(&mut self, x: i32, y: i32, source: PremultipliedColorU8) {
        if x < 0 || y < 0 || x >= self.pixmap.width() as i32 || y >= self.pixmap.height() as i32 {
            return;
        }
        if let Some(area) = self.clip_area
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
        let bounds = self.bounds();
        let xa = x0.min(x1).max(bounds.x0);
        let xb = x0.max(x1).min(bounds.x1 - 1);
        let ya = y0.min(y1).max(bounds.y0);
        let yb = y0.max(y1).min(bounds.y1 - 1);
        if xa > xb || ya > yb {
            return;
        }
        let width = self.pixmap.width() as usize;
        let opaque = source.alpha() == 255;
        let pixels = self.pixmap.pixels_mut();
        for y in ya..=yb {
            let row = y as usize * width;
            if opaque {
                pixels[row + xa as usize..=row + xb as usize].fill(source);
            } else {
                for px in &mut pixels[row + xa as usize..=row + xb as usize] {
                    *px = over(source, *px);
                }
            }
        }
    }

    /// `GdipDrawImageRectRect` with nearest-neighbor interpolation. A destination pixel takes
    /// the source pixel under its center.
    pub fn image(&mut self, source: &Pixmap, (delta_x, delta_y, dw, dh): (i32, i32, i32, i32), (sx, sy, sw, sh): (f32, f32, f32, f32)) {
        if dw <= 0 || dh <= 0 {
            return;
        }
        let bounds = self.bounds();
        let row_low = (bounds.y0 - delta_y).max(0);
        let row_high = (bounds.y1 - delta_y).min(dh);
        let column_low = (bounds.x0 - delta_x).max(0);
        let column_high = (bounds.x1 - delta_x).min(dw);
        if row_low >= row_high || column_low >= column_high {
            return;
        }
        let source_width = source.width() as i32;
        let source_height = source.height() as i32;
        let source_pixels = source.pixels();
        let destination_width = self.pixmap.width() as usize;
        let destination_pixels = self.pixmap.pixels_mut();
        let step_v = sh / dh as f32;
        let step_u = sw / dw as f32;
        for row in row_low..row_high {
            let v = (sy + (row as f32 + 0.5) * step_v).floor() as i32;
            if v < 0 || v >= source_height {
                continue;
            }
            let source_row = v as usize * source_width as usize;
            let destination_row = (delta_y + row) as usize * destination_width;
            for column in column_low..column_high {
                let u = (sx + (column as f32 + 0.5) * step_u).floor() as i32;
                if u < 0 || u >= source_width {
                    continue;
                }
                let texel = source_pixels[source_row + u as usize];
                let a = texel.alpha();
                if a == 0 {
                    continue;
                }
                let destination = &mut destination_pixels[destination_row + (delta_x + column) as usize];
                *destination = if a == 255 { texel } else { over(texel, *destination) };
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
        let mask = self.clip_area.as_ref().and(self.clip_mask.as_ref());
        self.pixmap.fill_path(&path, &paint, FillRule::EvenOdd, half_pixel(), mask);
    }

    /// `GdipFillRectangle`.
    pub fn fill_rectangle(&mut self, (x, y, w, h): (f32, f32, f32, f32), fill: &Fill, anti_alias: bool) {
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
        let mask = self.clip_area.as_ref().and(self.clip_mask.as_ref());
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
                GradientStop::new(GRADIENT_MIDDLE_START, argb(middle)),
                GradientStop::new(GRADIENT_MIDDLE_END, argb(middle)),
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
    let a = multiply(a, coverage);
    PremultipliedColorU8::from_rgba(multiply(r, a), multiply(g, a), multiply(b, a), a).unwrap_or(PremultipliedColorU8::TRANSPARENT)
}

/// Source over destination, premultiplied.
fn over(source: PremultipliedColorU8, destination: PremultipliedColorU8) -> PremultipliedColorU8 {
    let keep = 255 - source.alpha();
    let channel = |s: u8, d: u8| s.saturating_add(multiply(d, keep));
    PremultipliedColorU8::from_rgba(
        channel(source.red(), destination.red()),
        channel(source.green(), destination.green()),
        channel(source.blue(), destination.blue()),
        channel(source.alpha(), destination.alpha()),
    )
    .unwrap_or(destination)
}

/// `a × b / 255`, rounded.
fn multiply(a: u8, b: u8) -> u8 {
    let product = u32::from(a) * u32::from(b) + 128;
    ((product + (product >> 8)) >> 8) as u8
}
