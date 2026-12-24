//! Cursors of the chart view, shown as cursor images of their own.
//!
//! Margrete sets Windows cursors from the mouse move handler (`FUN_1400e39b0`): the stock
//! arrows and `IDC_NO`, and four of its own (resources `0x214`, `0x215`, `0x216`, `0x23c`).
//! The system theme's arrows are too large over a note and the theme has no counterpart for
//! Margrete's own, so the view gives the platform images of its own
//! ([`gpui::register_cursor_image`], from `vendor/gpui-cursor-image.patch`). They are still
//! hardware cursors, so they follow the pointer as the compositor moves it. Only the arrow and
//! `IDC_NO` stay the theme's.
//!
//! Where Windows swaps one cursor for the next, the port fades from one image to the other over
//! [`FADE`]; a drawn cursor coming in after the arrow fades in from [`FADE_IN_FROM`].
//!
//! `crates/lumina/assets/cursors/cursor-*.png` are Margrete's resources, written by
//! `research/tools/cursor_png.py research/out/exe/raw crates/lumina/assets/cursors`. The `size-*.svg`
//! arrows are drawn for the port, 17 pixels long against the 32 of the Windows ones.

// Rust guideline compliant 2026-10-09

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{CursorImage, CursorStyle, register_cursor_image};
use resvg::{tiny_skia, usvg};

/// A cursor of the chart view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewCursor {
    /// The system arrow (`IDC_ARROW`).
    Arrow,
    /// The system "not allowed" cursor (`IDC_NO`), over the view while playing.
    NotAllowed,
    /// A left-right arrow (`IDC_SIZEWE`).
    SizeWe,
    /// An up-down arrow (`IDC_SIZENS`).
    SizeNs,
    /// A top-left to bottom-right diagonal arrow (`IDC_SIZENWSE`).
    SizeNwse,
    /// A top-right to bottom-left diagonal arrow (`IDC_SIZENESW`).
    SizeNesw,
    /// A four-way arrow (`IDC_SIZEALL`).
    SizeAll,
    /// The Eraser tool's cursor (resource `0x214`).
    Eraser,
    /// The Select tool's cursor (resource `0x215`).
    Select,
    /// The Attribute Editing Mode cursor (resource `0x216`).
    Attribute,
    /// SelectNote2's cursor over an object a Ctrl+click toggles (resource `0x23c`).
    SelectAdd,
}

/// How long one cursor takes to fade into the next.
const FADE: Duration = Duration::from_millis(110);

/// Opacity a drawn cursor starts from when it comes after a system cursor, which has no image
/// to fade from. Above zero, so that the pointer never vanishes.
const FADE_IN_FROM: f32 = 0.35;

/// Images a fade goes through, the last being the new cursor alone. Fading by these steps
/// rather than by frame bounds the images registered for each pair of cursors.
const FADE_STEPS: u8 = 8;

/// Bytes of a pixel, and the place of its alpha.
const CHANNELS: usize = 4;
const ALPHA: usize = 3;
/// [`CHANNELS`] in the type of an image's size.
const PIXEL_BYTES: u32 = 4;

/// Hotspots of the SVG cursors, `(x, y)` in the units of each image.
mod hotspot {
    pub const SIZE_WE: (f32, f32) = (8.5, 4.5);
    pub const SIZE_NS: (f32, f32) = (4.5, 8.5);
    pub const SIZE_NWSE: (f32, f32) = (7.5, 7.5);
    pub const SIZE_NESW: (f32, f32) = (7.5, 7.5);
    pub const SIZE_ALL: (f32, f32) = (8.5, 8.5);
}

/// Where an image comes from.
enum Source {
    /// An SVG, with the hotspot in its own units.
    Svg(&'static [u8], (f32, f32)),
    /// A PNG of Margrete's, whose hotspots are all at the top left.
    Png(&'static [u8]),
}

impl ViewCursor {
    fn source(self) -> Option<Source> {
        Some(match self {
            Self::Arrow | Self::NotAllowed => return None,
            Self::SizeWe => {
                Source::Svg(include_bytes!("../../assets/cursors/size-we.svg"), hotspot::SIZE_WE)
            }
            Self::SizeNs => {
                Source::Svg(include_bytes!("../../assets/cursors/size-ns.svg"), hotspot::SIZE_NS)
            }
            Self::SizeNwse => Source::Svg(
                include_bytes!("../../assets/cursors/size-nwse.svg"),
                hotspot::SIZE_NWSE,
            ),
            Self::SizeNesw => Source::Svg(
                include_bytes!("../../assets/cursors/size-nesw.svg"),
                hotspot::SIZE_NESW,
            ),
            Self::SizeAll => {
                Source::Svg(include_bytes!("../../assets/cursors/size-all.svg"), hotspot::SIZE_ALL)
            }
            Self::Eraser => Source::Png(include_bytes!("../../assets/cursors/cursor-214.png")),
            Self::Select => Source::Png(include_bytes!("../../assets/cursors/cursor-215.png")),
            Self::Attribute => Source::Png(include_bytes!("../../assets/cursors/cursor-216.png")),
            Self::SelectAdd => Source::Png(include_bytes!("../../assets/cursors/cursor-23c.png")),
        })
    }

    /// The theme's cursor, for the cursors that have no image of their own.
    fn system(self) -> Option<CursorStyle> {
        match self {
            Self::Arrow => Some(CursorStyle::Arrow),
            Self::NotAllowed => Some(CursorStyle::OperationNotAllowed),
            _ => None,
        }
    }
}

/// Premultiplied RGBA pixels of a cursor.
#[derive(Debug, Clone)]
struct Raster {
    width: u32,
    height: u32,
    hotspot: (u32, u32),
    rgba: Vec<u8>,
}

impl Raster {
    /// `cursor` at `scale` pixels per logical pixel, if it has an image.
    ///
    /// # Panics
    ///
    /// If an embedded image does not decode, which the tests rule out.
    fn of(cursor: ViewCursor, scale: u32) -> Option<Self> {
        Some(match cursor.source()? {
            Source::Svg(data, (hot_x, hot_y)) => {
                let tree = usvg::Tree::from_data(data, &usvg::Options::default())
                    .expect("embedded cursor SVG parses");
                let size = tree.size().to_int_size();
                let (width, height) = (size.width() * scale, size.height() * scale);
                let mut pixmap =
                    tiny_skia::Pixmap::new(width, height).expect("cursor size is not zero");
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a display scale is a small whole number"
                )]
                let factor = scale as f32;
                resvg::render(
                    &tree,
                    tiny_skia::Transform::from_scale(factor, factor),
                    &mut pixmap.as_mut(),
                );
                let hotspot = ((hot_x * factor) as u32, (hot_y * factor) as u32);
                Self {
                    width,
                    height,
                    hotspot,
                    rgba: pixmap.take(),
                }
            }
            Source::Png(data) => {
                let image = image::load_from_memory(data)
                    .expect("embedded cursor PNG decodes")
                    .into_rgba8();
                let (width, height) = (image.width() * scale, image.height() * scale);
                // Windows scales a 32-pixel cursor up by whole pixels too.
                let image = image::imageops::resize(
                    &image,
                    width,
                    height,
                    image::imageops::FilterType::Nearest,
                );
                let mut rgba = image.into_raw();
                for pixel in rgba.as_chunks_mut::<CHANNELS>().0 {
                    let alpha = u16::from(pixel[ALPHA]);
                    for channel in &mut pixel[..ALPHA] {
                        *channel = (u16::from(*channel) * alpha / 255) as u8;
                    }
                }
                Self {
                    width,
                    height,
                    hotspot: (0, 0),
                    rgba,
                }
            }
        })
    }

    /// `from` faded into `to` by `amount` (0 to 1), both placed by their hotspots. Without
    /// `from`, `to` alone at that opacity.
    fn fade(from: Option<&Self>, to: &Self, amount: f32) -> Self {
        let reach = |image: &Self| {
            (
                image.hotspot.0,
                image.hotspot.1,
                image.width - image.hotspot.0,
                image.height - image.hotspot.1,
            )
        };
        let (mut left, mut top, mut right, mut bottom) = reach(to);
        if let Some(from) = from {
            let (l, t, r, b) = reach(from);
            (left, top, right, bottom) = (left.max(l), top.max(t), right.max(r), bottom.max(b));
        }
        let (width, height) = (left + right, top + bottom);
        let mut rgba = vec![0.0_f32; (width * height * PIXEL_BYTES) as usize];
        for (image, weight) in from
            .map(|from| (from, 1.0 - amount))
            .into_iter()
            .chain([(to, amount)])
        {
            let (dx, dy) = (left - image.hotspot.0, top - image.hotspot.1);
            for y in 0..image.height {
                let source = (y * image.width * PIXEL_BYTES) as usize;
                let target = (((y + dy) * width + dx) * PIXEL_BYTES) as usize;
                let row = (image.width * PIXEL_BYTES) as usize;
                for (out, value) in rgba[target..target + row]
                    .iter_mut()
                    .zip(&image.rgba[source..source + row])
                {
                    *out += f32::from(*value) * weight;
                }
            }
        }
        let rgba = rgba
            .into_iter()
            .map(|value| value.round().min(255.0) as u8)
            .collect();
        Self {
            width,
            height,
            hotspot: (left, top),
            rgba,
        }
    }

    /// This image padded with transparent pixels so that its size and hotspot are multiples of
    /// `scale`, which a Wayland buffer scale requires. The hotspot moves less than a logical
    /// pixel within the image.
    fn aligned(self, scale: u32) -> Self {
        let up = |value: u32| value.div_ceil(scale) * scale;
        let (left, top) = (up(self.hotspot.0), up(self.hotspot.1));
        let (dx, dy) = (left - self.hotspot.0, top - self.hotspot.1);
        let (width, height) = (up(self.width + dx), up(self.height + dy));
        if (width, height, dx, dy) == (self.width, self.height, 0, 0) {
            return self;
        }
        let mut rgba = vec![0; (width * height * PIXEL_BYTES) as usize];
        let row = (self.width * PIXEL_BYTES) as usize;
        for y in 0..self.height {
            let source = (y * self.width * PIXEL_BYTES) as usize;
            let target = (((y + dy) * width + dx) * PIXEL_BYTES) as usize;
            rgba[target..target + row].copy_from_slice(&self.rgba[source..source + row]);
        }
        Self {
            width,
            height,
            hotspot: (left, top),
            rgba,
        }
    }

    fn register(self, scale: u32) -> CursorStyle {
        let Self {
            width,
            height,
            hotspot,
            rgba,
        } = self.aligned(scale);
        let mut bgra = rgba;
        for pixel in bgra.as_chunks_mut::<CHANNELS>().0 {
            pixel.swap(0, 2);
        }
        register_cursor_image(CursorImage {
            width,
            height,
            hotspot,
            scale,
            bgra,
        })
    }
}

/// One image of a fade: from one cursor to another, at a step, at a scale.
type FadeKey = (ViewCursor, ViewCursor, u8, u32);

/// The cursor shown under the pointer and the fade into it.
#[derive(Debug)]
pub struct CursorFade {
    shown: ViewCursor,
    from: ViewCursor,
    start: Option<Instant>,
    rasters: HashMap<(ViewCursor, u32), Raster>,
    styles: HashMap<FadeKey, CursorStyle>,
}

impl Default for CursorFade {
    fn default() -> Self {
        Self {
            shown: ViewCursor::Arrow,
            from: ViewCursor::Arrow,
            start: None,
            rasters: HashMap::new(),
            styles: HashMap::new(),
        }
    }
}

impl CursorFade {
    /// The style to show for `cursor` under the pointer at `now`, on a window of
    /// `scale_factor`, and whether the fade goes on and needs another frame.
    pub fn style(
        &mut self,
        cursor: ViewCursor,
        scale_factor: f32,
        now: Instant,
    ) -> (CursorStyle, bool) {
        if cursor != self.shown {
            self.from = self.shown;
            self.shown = cursor;
            self.start = Some(now);
        }
        if let Some(style) = cursor.system() {
            self.start = None;
            return (style, false);
        }
        let progress = self
            .start
            .map_or(1.0, |start| {
                (now - start).as_secs_f32() / FADE.as_secs_f32()
            })
            .min(1.0);
        if progress >= 1.0 {
            self.start = None;
        }
        // Ease out (cubic): quick at first, settling into the new cursor.
        let eased = 1.0 - (1.0 - progress).powi(3);
        let step = (eased * f32::from(FADE_STEPS)).round() as u8;
        (
            self.image(self.from, cursor, step, pixel_scale(scale_factor)),
            self.start.is_some(),
        )
    }

    /// The style of `cursor` without a fade, for a view the pointer is not over.
    pub fn still(&mut self, cursor: ViewCursor, scale_factor: f32) -> CursorStyle {
        cursor
            .system()
            .unwrap_or_else(|| self.image(cursor, cursor, FADE_STEPS, pixel_scale(scale_factor)))
    }

    fn image(&mut self, from: ViewCursor, to: ViewCursor, step: u8, scale: u32) -> CursorStyle {
        let from = if step == FADE_STEPS { to } else { from };
        if let Some(style) = self.styles.get(&(from, to, step, scale)) {
            return *style;
        }
        for cursor in [from, to] {
            if !self.rasters.contains_key(&(cursor, scale))
                && let Some(raster) = Raster::of(cursor, scale)
            {
                self.rasters.insert((cursor, scale), raster);
            }
        }
        let to_raster = &self.rasters[&(to, scale)];
        let amount = f32::from(step) / f32::from(FADE_STEPS);
        let raster = match self.rasters.get(&(from, scale)) {
            _ if from == to => to_raster.clone(),
            Some(from_raster) => Raster::fade(Some(from_raster), to_raster, amount),
            None => Raster::fade(
                None,
                to_raster,
                FADE_IN_FROM + (1.0 - FADE_IN_FROM) * amount,
            ),
        };
        let style = raster.register(scale);
        self.styles.insert((from, to, step, scale), style);
        style
    }
}

/// Whole pixels per logical pixel for the images: a Wayland buffer scale is whole, and the
/// compositor scales the image down to a fractional scale.
fn pixel_scale(scale_factor: f32) -> u32 {
    scale_factor.ceil().max(1.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAWN: [ViewCursor; 9] = [
        ViewCursor::SizeWe,
        ViewCursor::SizeNs,
        ViewCursor::SizeNwse,
        ViewCursor::SizeNesw,
        ViewCursor::SizeAll,
        ViewCursor::Eraser,
        ViewCursor::Select,
        ViewCursor::Attribute,
        ViewCursor::SelectAdd,
    ];

    #[test]
    fn every_image_decodes_at_each_scale() {
        for cursor in DRAWN {
            assert!(cursor.system().is_none());
            let one = Raster::of(cursor, 1).unwrap();
            let two = Raster::of(cursor, 2).unwrap();
            assert_eq!(
                (two.width, two.height),
                (one.width * 2, one.height * 2),
                "{cursor:?}"
            );
            assert!(
                one.hotspot.0 < one.width && one.hotspot.1 < one.height,
                "{cursor:?}"
            );
            assert!(
                one.rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|pixel| pixel[3] == 255),
                "{cursor:?} has opaque pixels"
            );
        }
        assert!(Raster::of(ViewCursor::Arrow, 1).is_none());
        assert!(Raster::of(ViewCursor::NotAllowed, 1).is_none());
    }

    #[test]
    fn a_fade_keeps_both_hotspots_on_the_pointer() {
        let raster = Raster::of(ViewCursor::SizeNs, 1).unwrap();
        let select = Raster::of(ViewCursor::Select, 1).unwrap();
        let half = Raster::fade(Some(&raster), &select, 0.5);
        assert_eq!(half.hotspot, raster.hotspot);
        assert_eq!(
            (half.width, half.height),
            (raster.hotspot.0 + select.width, raster.hotspot.1 + select.height)
        );
        // Select's top left pixel sits on the hotspot at about half its strength.
        let at = ((half.hotspot.1 * half.width + half.hotspot.0) * 4) as usize;
        assert!(u16::from(half.rgba[at + 3]) + 1 >= u16::from(select.rgba[3]) / 2);
    }

    #[test]
    fn registered_images_fit_a_buffer_scale() {
        for cursor in DRAWN {
            for scale in [1, 2, 3] {
                let raster = Raster::of(cursor, scale).unwrap();
                let fade = Raster::fade(
                    Some(&Raster::of(ViewCursor::SizeNs, scale).unwrap()),
                    &raster,
                    0.5,
                );
                for image in [raster, fade] {
                    let (hotspot, size) = (image.hotspot, (image.width, image.height));
                    let aligned = image.aligned(scale);
                    for value in [
                        aligned.width,
                        aligned.height,
                        aligned.hotspot.0,
                        aligned.hotspot.1,
                    ] {
                        assert_eq!(value % scale, 0, "{cursor:?} at {scale}");
                    }
                    assert!(
                        aligned.hotspot.0 - hotspot.0 < scale
                            && aligned.hotspot.1 - hotspot.1 < scale
                    );
                    assert!(aligned.width >= size.0 && aligned.height >= size.1);
                }
            }
        }
    }

    #[test]
    fn a_fade_ends_on_the_new_cursor() {
        let mut fade = CursorFade::default();
        let start = Instant::now();
        let (style, going) = fade.style(ViewCursor::SizeNs, 1.0, start);
        assert!(going, "coming after the arrow, it fades in");
        assert_ne!(style, fade.still(ViewCursor::SizeNs, 1.0));
        let (style, going) = fade.style(ViewCursor::SizeNs, 1.0, start + FADE);
        assert!(!going);
        assert_eq!(style, fade.still(ViewCursor::SizeNs, 1.0));
        assert_eq!(
            fade.style(ViewCursor::Arrow, 1.0, start + FADE),
            (CursorStyle::Arrow, false)
        );
    }
}
