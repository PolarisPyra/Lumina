//! Colors of the chart view, from the brush table Margrete builds in `FUN_140019af0`.
//!
//! The values are written as the `COLORREF` literals (`0xBBGGRR`) found in the executable, so
//! they can be compared with `docs/rendering.md` §3.

// Rust guideline compliant 2026-10-09

use gpui::{Hsla, Rgba};

/// Opacity of the note layers that are not being edited (`DAT_140398604`).
pub const DIMMED_OPACITY: f32 = 0.25;

/// Alpha of the HOLD and SLIDE body gradients (`0xac`).
pub const BODY_ALPHA: f32 = 172.0 / 255.0;

/// Positions of the two middle stops of the body gradients.
pub const BODY_STOPS: (f32, f32) = (0.375, 0.625);

/// A `COLORREF` with an opacity.
#[must_use]
pub fn colorref(bgr: u32, alpha: f32) -> Hsla {
    let channel = |shift: u32| f32::from(((bgr >> shift) & 0xff) as u8) / 255.0;
    Rgba {
        r: channel(0),
        g: channel(8),
        b: channel(16),
        a: alpha,
    }
    .into()
}

/// The `COLORREF` (`0xBBGGRR`) of a color stored as `0xRRGGBB`, as bookmark colors are.
#[must_use]
pub fn from_rgb(rgb: u32) -> u32 {
    ((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
}

/// Background of the view (`DAT_140398920`).
pub const BACKGROUND: u32 = 0x00_0000;
/// Text, note outlines and the selection rectangle (brush `+0xd8`).
pub const FOREGROUND: u32 = 0xcc_cccc;
/// Bar lines (brush `+0xe0`).
pub const BAR_LINE: u32 = 0x99_9999;
/// Beat lines and even lane lines (brush `+0xe8`).
pub const GRID_MAJOR: u32 = 0x55_5555;
/// Odd lane lines (brush `+0xf0`).
pub const GRID_MINOR: u32 = 0x22_2222;
/// Cursor line (brush `+0xf8`).
pub const CURSOR: u32 = 0x00_00ff;
/// Time signature labels and CLICK lines (brush `+0x120`).
pub const SIGNATURE: u32 = 0x55_aaff;
/// BPM labels (brush `+0x128`).
pub const BPM: u32 = 0x22_ee22;
/// Scroll speed labels of the timeline being edited (brush `+0x130`).
pub const SCROLL_SPEED: u32 = 0x66_66ff;
/// Bookmark names on dark flags (brush `+0x270`).
pub const BOOKMARK_LIGHT: u32 = 0xff_ffff;
/// Bookmark names on light flags and the handles of reference images (brush `+0x278`).
pub const BOOKMARK_DARK: u32 = 0x00_0000;
/// Highlight of the handle under the pointer and of the selected event label (brush `+0x280`).
pub const HOT: u32 = 0xff_ffff;
/// Alpha of [`HOT`] (`0x40`).
pub const HOT_ALPHA: f32 = 64.0 / 255.0;
/// Opacity reference images are drawn with (`DAT_140398608`).
pub const REFERENCE_IMAGE_OPACITY: f32 = 0.375;
/// Outline of a selected object and of the selection drag rectangle (brush `+0x108`).
pub const SELECTION: u32 = 0xcc_803f;
/// Alpha of the fill of a selected object (brush `+0x110`, `0x56`).
pub const SELECTION_FILL_ALPHA: f32 = 86.0 / 255.0;
/// TAP (brush `+0x138`).
pub const TAP: u32 = 0x00_00cc;
/// ExTAP (brush `+0x140`).
pub const EX_TAP: u32 = 0x00_cccc;
/// FLICK frame (brush `+0x150`).
pub const FLICK: u32 = 0x88_7777;
/// FLICK center (brush `+0x158`).
pub const FLICK_CENTER: u32 = 0xee_ee00;
/// DAMAGE (brush `+0x160`).
pub const DAMAGE: u32 = 0x77_0000;
/// SLIDE begin, step and end (brush `+0x168`).
pub const SLIDE: u32 = 0xee_3300;
/// AIR-SLIDE (brush `+0x170`).
pub const AIR_SLIDE: u32 = 0xff_ee00;
/// Curve control diamond (brush `+0x178`).
pub const CURVE_CONTROL: u32 = 0x00_0000;
/// HOLD begin and end (brush `+0x180`).
pub const HOLD: u32 = 0x00_77ee;
/// Highlight across the middle of a note (brush `+0x188`).
pub const HIGHLIGHT: u32 = 0xee_eeee;
/// AIR going with the note, and long notes that carry an AIR (brush `+0x1a8`).
pub const AIR_UP: u32 = 0x00_ff00;
/// AIR going against the note (brush `+0x1b0`).
pub const AIR_DOWN: u32 = 0xff_00ff;
/// AIR outline (brush `+0x1b8`).
pub const AIR_OUTLINE: u32 = 0xff_ffff;
/// AIR-CRUSH (brush `+0x1d0`).
pub const AIR_CRUSH: u32 = 0xbb_00ff;
/// AIR-HOLD (brush `+0x1e0`).
pub const AIR_HOLD: u32 = 0x00_ff00;

/// Stops of the SLIDE body gradient, from the end of the slide to its begin (brush `+0x190`).
pub const SLIDE_BODY: [u32; 3] = [0xd7_4fa5, 0xff_ff00, 0xaf_4fd6];
/// Stops of the HOLD body gradient, from the end of the hold to its begin (brush `+0x198`).
pub const HOLD_BODY: [u32; 3] = [0xad_50d8, 0x00_e4ff, 0xd6_4fa6];

/// Step and end of an AIR-HOLD or AIR-SLIDE (brush `+0x1c0`).
pub const AIR_NODE: u32 = 0xff_00ff;
/// AIR-CRUSH begin and the points judged along it (brush `+0x1c8`).
pub const AIR_CRUSH_NODE: u32 = 0xff_005e;
/// Inner outline of an AIR-CRUSH begin (brush `+0x1d8`).
pub const AIR_CRUSH_OUTLINE: u32 = 0xab_57ff;
/// Band between the edges of an AIR-SLIDE (brush `+0x1e8`), drawn with [`AIR_SLIDE_BAND_ALPHA`].
pub const AIR_SLIDE_BAND: u32 = 0x00_ff00;
/// Alpha of [`AIR_SLIDE_BAND`] (`0x40`).
pub const AIR_SLIDE_BAND_ALPHA: f32 = 64.0 / 255.0;
/// Center of an AIR-SLIDE (brush `+0x1f0`).
pub const AIR_SLIDE_CENTER: u32 = 0xff_ee00;
/// Opacity of an AIR-CRUSH without a color (`DAT_14039860c`).
pub const AIR_CRUSH_COLORLESS: f32 = 0.5;
/// Scroll bar background and resting arrow buttons (brushes `+0x288`, `+0x2b0`).
pub const SCROLL_TRACK: u32 = 0x2e_2e2e;
/// Scroll bar thumb, resting arrows and the arrow button under the pointer (brushes `+0x298`,
/// `+0x2a0`, `+0x2b8`).
pub const SCROLL_THUMB: u32 = 0x99_9999;
/// CHUNITHM AIR-CRUSH / AIR-STRING colors 1 to 14 (`chusanApp.exe:0x01c75f20`,
/// sampled from retail `ntt_airlad_line.dds`, in BGR COLORREF order):
/// `1=RED, 2=ORN, 3=YEL, 4=LIM, 5=GRN, 6=AQA, 7=CYN, 8=DGR, 9=BLU, 10=PPL, 11=VLT, 12=PNK, 13=GRY, 14=BLK`.
/// Index `0` is default (`AIR_CRUSH`), and `15` (`AirCrushColor::None`) / `35` (`CRUSH_COLOUR_NONE`) are colorless.
pub const AIR_CRUSH_COLORS: [u32; 14] = [
    0x00_00d3, // 1: RED (211, 0, 0)
    0x00_8ed3, // 2: ORN (211, 142, 0)
    0x00_cfd3, // 3: YEL (211, 207, 0)
    0x00_d38e, // 4: LIM (142, 211, 0)
    0x00_d300, // 5: GRN (0, 211, 0)
    0xd3_d200, // 6: AQA (0, 210, 211)
    0xd3_9600, // 7: CYN (0, 150, 211)
    0xd3_6300, // 8: DGR (0, 99, 211)
    0xd3_0000, // 9: BLU (0, 0, 211)
    0xd3_0063, // 10: PPL (99, 0, 211)
    0xd3_00cb, // 11: VLT (203, 0, 211)
    0x7f_00d3, // 12: PNK (211, 0, 127)
    0xd3_d3d3, // 13: GRY (211, 211, 211)
    0x30_3030, // 14: BLK (48, 48, 48)
];

/// Returns the BGR COLORREF for an AIR-CRUSH / AIR-STRING `variation` byte, or `AIR_CRUSH`
/// for default (`0`) / colorless (`15`, `35`).
#[must_use]
pub const fn air_crush_color(variation: u8) -> u32 {
    if variation >= 1 && (variation as usize) <= AIR_CRUSH_COLORS.len() {
        AIR_CRUSH_COLORS[(variation - 1) as usize]
    } else {
        AIR_CRUSH
    }
}
