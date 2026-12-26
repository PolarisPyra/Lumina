//! Monitor color compensation from `ColorFilter120FPS.afb`.

use std::path::Path;

const FILE_TAG: &[u8; FILE_TAG_LENGTH] = b"FILS";
const FILE_TAG_LENGTH: usize = 4;

/// End of the three parameters in `ColorFilter120FPS.afb`, which are at `0x184`, `0x188` and `0x18c`.
const SMALLEST_FILE_SIZE: usize = 0x190;

/// Parameters used without the file.
mod default_filter {
    pub(super) const GAMMA_SCALE: f32 = 0.90;
    pub(super) const BRIGHTNESS: f32 = 0.05;
    pub(super) const CONTRAST: f32 = 1.06;
}

/// Limits for the parameters read from the file.
mod filter_limit {
    /// Of the gamma scale and the contrast.
    pub(super) const LOWEST_SCALE: f32 = 0.5;
    pub(super) const HIGHEST_SCALE: f32 = 2.0;
    pub(super) const LOWEST_BRIGHTNESS: f32 = -0.5;
    pub(super) const HIGHEST_BRIGHTNESS: f32 = 0.5;
}
/// Parsed `ColorFilter120FPS.afb` (`FilterColor2`) monitor color-compensation parameters.
#[derive(Debug, Clone, Copy)]
pub struct ColorFilter120Parameters {
    pub gamma_scale: f32,
    pub brightness: f32,
    pub contrast: f32,
}

impl Default for ColorFilter120Parameters {
    fn default() -> Self {
        Self { gamma_scale: default_filter::GAMMA_SCALE, brightness: default_filter::BRIGHTNESS, contrast: default_filter::CONTRAST }
    }
}

pub(crate) fn parse_color_filter_120fps(path: &Path) -> Option<ColorFilter120Parameters> {
    let raw = std::fs::read(path).ok()?;
    if raw.len() < SMALLEST_FILE_SIZE || &raw[..FILE_TAG_LENGTH] != FILE_TAG {
        return None;
    }
    let gamma_scale = f32::from_le_bytes([raw[0x184], raw[0x185], raw[0x186], raw[0x187]]);
    let brightness = f32::from_le_bytes([raw[0x188], raw[0x189], raw[0x18a], raw[0x18b]]);
    let contrast = f32::from_le_bytes([raw[0x18c], raw[0x18d], raw[0x18e], raw[0x18f]]);
    if !gamma_scale.is_finite() || !brightness.is_finite() || !contrast.is_finite() {
        return None;
    }
    Some(ColorFilter120Parameters {
        gamma_scale: gamma_scale.clamp(filter_limit::LOWEST_SCALE, filter_limit::HIGHEST_SCALE),
        brightness: brightness.clamp(filter_limit::LOWEST_BRIGHTNESS, filter_limit::HIGHEST_BRIGHTNESS),
        contrast: contrast.clamp(filter_limit::LOWEST_SCALE, filter_limit::HIGHEST_SCALE),
    })
}
