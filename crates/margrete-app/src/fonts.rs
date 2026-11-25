//! The typeface of the whole program: Inter, built into it.
//!
//! Margrete draws with the Windows fonts (Segoe UI, Tahoma under Wine, MS Gothic for the chart
//! labels). The port uses Inter everywhere instead, so that it looks the same on every Linux
//! system whatever fonts are installed. The files are Inter 4.1's `extras/ttf/Inter-Regular.ttf`
//! and `Inter-Bold.ttf` from <https://github.com/rsms/inter/releases/tag/v4.1>, under the SIL
//! Open Font License (`assets/fonts/Inter-LICENSE.txt`).

// Rust guideline compliant 2026-10-09

use std::borrow::Cow;

use gpui::App;

/// The family every window and the chart view draw their text in.
pub const UI_FONT: &str = "Inter";

/// The regular face, which also draws the text of the chart image.
pub const REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");

/// The regular and bold faces; GPUI picks between them by weight.
const FACES: [&[u8]; 2] = [REGULAR, include_bytes!("../assets/fonts/Inter-Bold.ttf")];

/// Makes [`UI_FONT`] available to the windows of `cx`.
///
/// # Errors
///
/// Returns the text system's error when it cannot read the faces.
pub fn load(cx: &App) -> gpui::Result<()> {
    cx.text_system().add_fonts(FACES.iter().map(|&face| Cow::Borrowed(face)).collect())
}
