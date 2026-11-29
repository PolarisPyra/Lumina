//! The typefaces of the whole program, built into it: Inter for the interface and the chart
//! labels, JetBrains Mono for values.
//!
//! Margrete draws with the Windows fonts (Segoe UI, Tahoma under Wine, MS Gothic for the chart
//! labels). The port uses Inter everywhere instead, so that it looks the same on every Linux
//! system whatever fonts are installed. The Inter files are Inter 4.1's `extras/ttf/Inter-*.ttf`
//! from <https://github.com/rsms/inter/releases/tag/v4.1>, and the mono file is
//! `fonts/ttf/JetBrainsMono-Regular.ttf` of JetBrains Mono 2.304 from
//! <https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304>, both under the SIL Open Font
//! License (`assets/fonts/Inter-LICENSE.txt`, `assets/fonts/JetBrainsMono-LICENSE.txt`).

// Rust guideline compliant 2026-11-28

use std::borrow::Cow;

use gpui::App;

/// The family every window and the chart view draw their text in.
pub const UI_FONT: &str = "Inter";

/// The family of values: ticks, BPM, measures, timing.
pub const MONO_FONT: &str = "JetBrains Mono";

/// The regular face, which also draws the text of the chart image.
pub const REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");

/// Every face; GPUI picks between them by family and weight. Each weight the type scale uses
/// has its own face, so none is synthesised.
const FACES: [&[u8]; 5] = [
    REGULAR,
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
];

/// Makes [`UI_FONT`] and [`MONO_FONT`] available to the windows of `cx`.
///
/// # Errors
///
/// Returns the text system's error when it cannot read the faces.
pub fn load(cx: &App) -> gpui::Result<()> {
    cx.text_system().add_fonts(FACES.iter().map(|&face| Cow::Borrowed(face)).collect())
}
