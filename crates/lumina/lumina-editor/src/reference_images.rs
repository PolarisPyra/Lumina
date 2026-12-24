//! Bitmaps of the chart's reference images, kept by path like Margrete's cache (`FUN_140010d80`).
//!
//! Before each paint the original counts the uses of every path, loads the paths it has not seen
//! and frees the bitmaps no image uses any more. [`Cache::images`] does the same.

// Rust guideline compliant 2026-10-09

use std::collections::HashMap;
use std::sync::Arc;

use gpui::RenderImage;
use image::Frame;
use chunithm_charting::model::Chart;

use crate::palette;

/// Decoded reference images by path; `None` remembers a path that could not be loaded.
#[derive(Debug, Default)]
pub struct Cache {
    bitmaps: HashMap<String, Option<Arc<RenderImage>>>,
}

impl Cache {
    /// The bitmap of each reference image of `chart`, in order.
    ///
    /// Paths not seen before are loaded and paths no image uses any more are forgotten. An
    /// image whose file cannot be read or decoded gets `None` and is not drawn, as Margrete
    /// skips images without a bitmap.
    pub fn images(&mut self, chart: &Chart) -> Vec<Option<Arc<RenderImage>>> {
        let images = &chart.events.reference_images;
        self.bitmaps
            .retain(|path, _| images.iter().any(|image| &image.path == path));
        images
            .iter()
            .map(|image| {
                self.bitmaps
                    .entry(image.path.clone())
                    .or_insert_with(|| load(&image.path))
                    .clone()
            })
            .collect()
    }
}

/// Reads and decodes the image at `path`, already at the opacity it is drawn with.
///
/// GPUI paints images without an opacity, so the alpha of every pixel is scaled by
/// [`palette::REFERENCE_IMAGE_OPACITY`] here. GPUI expects straight alpha in BGRA order.
fn load(path: &str) -> Option<Arc<RenderImage>> {
    let mut pixels = image::open(path).ok()?.into_rgba8();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the product stays within 0..=255"
        )]
        let alpha = (f32::from(pixel[3]) * palette::REFERENCE_IMAGE_OPACITY).round() as u8;
        pixel[3] = alpha;
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
}
