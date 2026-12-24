//! The typefaces of the whole program, built into it: Inter for the interface and the chart
//! labels, JetBrains Mono for values.
//!
//! Margrete draws with the Windows fonts (Segoe UI, Tahoma under Wine, MS Gothic for the chart
//! labels). The port uses Inter everywhere instead, so that it looks the same on every Linux
//! system whatever fonts are installed. The Inter files are Inter 4.1's `extras/ttf/Inter-*.ttf`
//! from <https://github.com/rsms/inter/releases/tag/v4.1>, and the mono file is
//! `fonts/ttf/JetBrainsMono-Regular.ttf` of JetBrains Mono 2.304 from
//! <https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304>, both under the SIL Open Font
//! License (`crates/lumina/assets/fonts/Inter-LICENSE.txt`, `crates/lumina/assets/fonts/JetBrainsMono-LICENSE.txt`).

// Rust guideline compliant 2026-11-28

use std::borrow::Cow;

use gpui::App;

/// The family every window and the chart view draw their text in.
pub const UI_FONT: &str = "Inter";

/// The family of values: ticks, BPM, measures, timing.
pub const MONO_FONT: &str = "JetBrains Mono";

/// The regular face, which also draws the text of the chart image.
pub const REGULAR: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");

/// Every face; GPUI picks between them by family and weight. Each weight the type scale uses
/// has its own face, so none is synthesised.
const FACES: [&[u8]; 5] = [
    REGULAR,
    include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
];

/// Makes [`UI_FONT`] and [`MONO_FONT`] available to the windows of `context`.
///
/// # Errors
///
/// Returns the text system's error when it cannot read the faces.
pub fn load(context: &App) -> gpui::Result<()> {
    context.text_system()
        .add_fonts(FACES.iter().map(|&face| Cow::Borrowed(face)).collect())
}

/// The font the chart image is drawn in.
///
/// Margrete draws the labels of a converted chart in Meiryo (`docs/chart-image.md`), which only
/// Windows ships, so the port reads a Japanese face from the program's `data` folder or from the
/// system when it can find one, and keeps Inter when it cannot:
///
/// 1. the file `$LUMINA_CHART_FONT` names;
/// 2. `data/chart-font.ttf`, `.otf` or `.ttc` under the program's folder, which is where the
///    original's Meiryo can be put on a machine that has it;
/// 3. Meiryo, Yu Gothic or Noto Sans CJK among the system's fonts;
/// 4. otherwise [`REGULAR`], Inter.
pub fn chart_font() -> Cow<'static, [u8]> {
    let from_environment = std::env::var_os("LUMINA_CHART_FONT")
        .filter(|path| !path.is_empty())
        .map(std::path::PathBuf::from);
    let candidates = from_environment
        .into_iter()
        .chain(["ttf", "otf", "ttc"].into_iter().map(|extension| {
            crate::settings::app_directory()
                .join("data")
                .join(format!("chart-font.{extension}"))
        }));
    let system = [
        // Windows: Meiryo, then Yu Gothic.
        r"C:\Windows\Fonts\meiryo.ttc",
        r"C:\Windows\Fonts\YuGothM.ttc",
        // Linux and macOS: Noto Sans CJK, IPA and Takao Gothic, Hiragino.
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/ipafont-gothic/ipag.ttf",
        "/usr/share/fonts/truetype/takao-gothic/TakaoPGothic.ttf",
        "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
    ];
    for path in candidates.chain(system.into_iter().map(std::path::PathBuf::from)) {
        if let Ok(bytes) = std::fs::read(&path) {
            return Cow::Owned(bytes);
        }
    }
    Cow::Borrowed(REGULAR)
}
