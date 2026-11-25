# Margrete 1.9.3 — Chart to image (dialog 496)

File > Convert Chart to Image (menu command 32955) opens dialog 496. It shows a preview of the
whole chart drawn as an image and saves it as a PNG. The renderer is the class
`ChuniChartBitmapExporter`; its methods are in `research/out/decomp_chart_bitmap.c` (the drawing
slots) and `research/out/decomp_chart_bitmap_top.c` (columns, music info and the backing bitmap).
The dialog and command are in `research/out/decomp_chart_image*.c`. `research/README.md`, "Chart to
image", shows how to regenerate them. The port is the `margrete-image` crate.

## Dialog

The message map at `0x14034a760` handles `WM_SIZE` (it lays out the preview), button 1049
Save, check box 1051 "Display music info" and check box 1052 "Extended Field (48 lanes)".
Either check box redraws the preview. Save asks for a file with the filter
`Portable Network Graphics (*.png)|*.png||` and writes it with the GDI+ PNG encoder. If that
fails it shows string 352, "Export failed.", with an error icon. Otherwise it shows string 384,
"Export successfully.", with an information icon.

## Layout

The exporter's settings are fixed. A bar is 256 pixels tall and a column holds at most 4 bars
(7680 ticks, 1024 pixels). A field is 96 pixels wide, columns are 32 pixels apart, and the
margin above and below is 12 pixels. The image starts black (`0xff000000`) and is 32 bpp ARGB.

The exporter walks the bars from bar 0, starting with 4/4 (1920 ticks per bar). A time
signature on bar `i` changes the ticks per bar to `num × 1920 / den`. The walk ends at the
first bar that starts after the last tick, which is the largest tick of any note, children
included (`FUN_14004a930`), and never below 0. A bar joins the current column unless:

- the column would grow past 7680 ticks,
- a breaking marker is on the bar, or
- it is that final bar.

In those cases the column is drawn, a new one starts at that bar, and the bar is added to the
new column. After the final bar the walk stops.

A column with left edge `L` (32 for the first) has its field from `L` to `L + 96`. With the
extended field the field is `L + 96` to `L + 192`, so the 16 lanes sit in the middle third of
the 48-lane field. The field's bottom row is `12 + 1024 = 1036`. Its top row is
`max(12, int(1024 − len / 7680 × 1024 + 12))`, where `len` is the column's tick length. A
tick `t` maps to row `(1 − f) × bottom + f × top` with `f = (t − start) / len`. The image
grows to fit the column: width `right + 32` (extended: `right + 128`), height 1048. The next
column starts at `L + 128` (extended: `L + 320`).

The sample chart's references are 288×1048 (plain) and 672×1048 (extended).

## Column drawing

1. Nine lane lines at `x = left + 12k` (`k = 0..8`), from `top − 12` to `bottom + 12`, with a
   1-pixel pen `0xff404040`.
2. A bar line at the bottom (pen `0xff808080`) and the first bar's number at the bottom row.
3. For each bar, its beat lines (pen `0xff404040`) at `start + k × tpb / num` below the bar's
   end, then the bar's end line (pen `0xff808080`) and the next bar's number at that row.
4. The notes, clipped to the field. The clip is `left − 6` to `right + 7` across (extended:
   `left − 96` to `right + 97`) and `top − 12` to `bottom + 13` down. Notes are drawn only
   if they touch the column's ticks widened by 1440 on each side.

A bar number `n` is drawn as three digits (`%03d`, from `max(n, 0)`) from the 5×5 digit
column of `data/note_icons.png` (source x 16, digit `d` at y `5d`), right-aligned 3 pixels
left of the field. Each digit is 6 pixels apart, at rows `y − 6` to `y − 1`.

## Notes

The notes are drawn in layers, from the bottom:

1. HOLD and SLIDE bodies, anti-aliased.
2. AIR-HOLD bodies, not anti-aliased.
3. AIR-SLIDE bodies, then AIR-CRUSH bodies, anti-aliased.
4. AIR arrows, not anti-aliased.
5. HOLD and SLIDE nodes, from width 16 down to 1. For each head, first its Step and End
   children in range (an AIR on a child replaces the child's own sprite with the AIR's), then
   the head itself.
6. TAP, ExTAP, FLICK and DAMAGE, from width 16 down to 1.
7. AIR-HOLD and AIR-SLIDE nodes: every Step and End child of a head.
8. AIR-CRUSH judgment points: the head, then a point every `interval` ticks along the line
   between the nodes. Each point uses the last node's sprite. Only positive intervals are
   stepped. The original loops forever on a negative interval.

Positions use `lerp(L, R, x / 16)` across the field (`L` and `R` are its edges).

### Sprites

`note_icons.png` is 32×64. Each note sprite is 10×4 pixels at source x 0, in rows:

| Note | Row y |
|---|---|
| TAP | 0 |
| ExTAP | 4 |
| SLIDE head / other node | 8 / 12 |
| HOLD head / other node | 16 / 20 |
| AIR-HOLD and AIR-SLIDE node | 24 |
| AIR-CRUSH node / head | 28 / 32 |
| FLICK | 36 |
| DAMAGE | 40 |
| AIR (under its parent) | 44 |

A sprite spans `x0 = floor(lerp(x / 16)) + 1` to `x1 = ceil(lerp((x + w) / 16))`. It is
4 pixels tall from `round(row) − 2`, with nearest-neighbor scaling, and is drawn in five
pieces. With `d = (x1 − x0) / 8`, `a = floor(d) + x0` and `b = x1 − ceil(d)`:

| Piece | Destination x | Width | Source x | Source width |
|---|---|---|---|---|
| Left cap | `x0` | 2 | 0 | 2 |
| Left edge | `x0 + 2` | `a − x0` | 2 | 0.5 |
| Middle | `a + 2` | `b − a − 3` | 3 | 3 |
| Right edge | `b − 1` | `x1 − b − 1` | 7 | 0.5 |
| Right cap | `x1 − 2` | 2 | 8 | 2 |

### Bodies

- **HOLD**: from `floor(lerp(x / 16)) + 1` to `ceil(lerp((x + w) / 16)) − 1`, end row to begin
  row, filled with the HOLD gradient.
- **SLIDE**: the slide's path (`margrete_model::slide_path`), cut at every Step node. Each
  piece's outline runs 1 pixel inside the path's edges and is filled with the SLIDE gradient.
  Then, unless its variation is 35, a 2-pixel center line is filled `0xff00ffff`.
- **AIR-HOLD**: a 2-pixel bar at `floor(lerp((x + w / 2) / 16)) − 1`, filled `0xac00ff00`.
- **AIR-SLIDE**: the path's outline 1 pixel inside its edges, filled `0x4000ff00`, and a
  2-pixel center line, filled `0xac00ff00`.
- **AIR-CRUSH** heads with a path and variation ≠ 35. They are colored by variation 1 to 15:
  `e30000`, `e3b600`, `f6ff00`, `00e304`, `00dbe3`, `3b2fe0`, `7d00e3`, `d900c4`, `000000`,
  `ffffff`, `46484d`, `99ff00`, `00b3ff`, `008dff`, `ff00bb`, all opaque. Other variations are
  `0xffff00bb`. Ex-attribute 4 (AxisY) draws a 1-pixel line through the path's centers.
  Ex-attribute 5 (AxisZ) fills the center line 2 pixels tall. Any other value fills it
  2 pixels wide.

The gradients are line gradients with stops at 0, 0.375–0.625 (the middle color) and 1. The
brush is built from the points (0, 0)–(0, 1) and then transformed by rotate 90°, translate
`(c, 0)` and scale `(len, 1)` (prepended, so a point is scaled first). On Windows that makes
it vertical: a row `y` takes position `frac((y − c) / len + 0.5)`, tiling every `len` rows.

- **HOLD**: `len = row(begin) − row(end)` and `c = row(begin) + len / 2`, so position 0 is at
  the top and the gradient ends at 1 on the bottom row.
- **SLIDE**: every piece uses `len = row(piece start) − row(0)` and `c = row(0) + len / 2`.
  `row(0)` is the original reading the path's always-zero field `[4]` as a tick, so the period
  is the distance from the column row of tick 0, not the piece's own length. The port keeps it.

| Gradient | Position 0 | Middle | Position 1 |
|---|---|---|---|
| SLIDE | `0xaca54fd7` | `0xac00ffff` | `0xacd64faf` |
| HOLD | `0xacd850ad` | `0xacffe400` | `0xaca64fd6` |

The reference images in `research/wine/shots` come from Wine, whose `GdipRotateLineTransform` is a
stub that returns `NotImplemented`. Their gradients are therefore horizontal with period
`len`. Wine's GDI+ also does not anti-alias. The port follows Windows.

### AIR arrows

An AIR's center is `cx = int(lerp((x + w / 2) / 16))`. Its width is
`ww = int((R − L) × w / 16 × scale[w])`, with scale (width 0 to 16) 0, 0.4, 0.5, 0.63,
0.69, 0.7, 0.7, 0.73, 0.75, 0.765, 0.78, 0.795, 0.81, 0.825, 0.84, 0.855, 0.87. A width-1 AIR
whose direction is not Center gets 3 more pixels and moves 3 rows up. With
`x0 = cx − ww / 2`, `x1 = cx + ww / 2` and `r` its row, the arrow is a hexagon:

| Direction | Points |
|---|---|
| Up | `(x0, r−4) (x0, r−16) (cx, r−21) (x1, r−16) (x1, r−4) (cx, r−9)` |
| Down | `(x0, r−21) (x0, r−9) (cx, r−4) (x1, r−9) (x1, r−21) (cx, r−16)` |
| Up-left / up-right (`s` = −1 / +1, `k = 9s / 34`) | `(x0, r−4) (x0 + 24k, r−16) (cx + 9s + int(s·d), r−21) (x1 + 24k, r−16) (x1, r−4) (cx + 10k + int(s·d), r−9)` |
| Down-left / down-right (`s` = 9 / −9, `t` = −1 / +1, `k = s / 34`) | `(x0 + s, r−21) (x0 + 10k, r−9) (cx + int(t·d), r−4) (x1 + 10k, r−9) (x1 + s, r−21) (cx + 24k + int(t·d), r−16)` |

Here `d = min(1.5w, ww / 8)` (with `ww / 8` an integer division). `k` is a float division,
±0.265, so the diagonal points sit at fractional x. The points are floats. The
arrow is green `0xc000ff00`. It is magenta `0xc0ff00ff` if it points down (Down, Down-left,
Down-right) or is inverted (ex-attribute 1), but not both. It is outlined with a white 1-pixel
pen and then filled.

## Music info

With "Display music info" on, the image is 128 pixels taller, with the chart below the
header. The text uses Meiryo, in points (96 dpi):

| Text | Position | Size | Color |
|---|---|---|---|
| `■<difficulty> Lv.<level>` | (10, 5) | 10 pt | by difficulty |
| `TITLE: <title>` | (10, 30) | 12 pt | white |
| `ARTIST: <artist>` | (10, 55) | 12 pt | white |
| `DESIGNER: <designer>` | (10, 80) | 12 pt | white |

The difficulty colors are BASIC `0xff00cc00`, ADVANCED `0xffffcc00`, EXPERT `0xffff6666`,
MASTER `0xffe580ff`, WORLD'S END `0xffddddff` and ULTIMA `0xffff80bf`. Any other difficulty
is shown as `???` in white. WORLD'S END's level is `★` repeated as many times as the level's
leading integer.

Every image, with or without the header, has "Generated by Margrete" in 7 pt white,
right-aligned at (width − 2, 2) over a black box of its measured size.

## Port

The port draws lines, sprites and polygons with the geometry above. Its text uses the app's
bundled Inter instead of Meiryo, which the port does not ship, so the text's glyphs differ
from the original. Its position, size and color do not. Anti-aliased edges come from
tiny-skia and may differ from GDI+ by a shade.

`margrete_image::render` draws the image and `ChartImage::to_png` encodes it.
`tests/sample.rs` checks the sizes of the three references and that every bar, beat and lane
line pixel of `convert-plain.png` and `convert-wide.png` is in the port's image, except the 28
that an anti-aliased body edge covers.

### Dialog (`margrete_app::shell::image_dialog`)

The dialog is 505×292 dialog units, plus the caption. Save is at (12, 6), 48×14. The check
boxes are at (72, 6) and (72, 18), and Close is 50×14, 21 pixels from the right edge. The
preview fills the client area from y = 42 dialog units down. It shows the image at 1:1 on the
dialog's dark gray, with Windows scroll bars where it does not fit:

- The thumb is `floor(track × page / total)` long, where the track is the bar minus its two
  17-pixel arrows. Its top is at `17 + floor((track − length) × scroll / (total − page))`.
- An arrow click or a wheel notch scrolls 128 pixels. A click on the track scrolls a page.
- The dialog opens scrolled to the bottom, where the first bar is.

In the headless KWin the port's dialog was compared with the original's under Wine at the same
size (`research/wine/shots/convert-dialog.png` and `convert-dialog-wide.png`, the original's, with
`port-convert-dialog.png` and `port-convert-dialog-wide.png`). Buttons, check boxes, the
image's position and the vertical scroll bar match to the pixel, except for these
differences:

- The text uses Inter, not the original's font.
- The caption has no minimize or maximize button, and its icon differs.
- The image itself differs as described above.

The scroll-bar arrows are the anti-aliased glyphs Wine's theme draws, measured from the
screenshot. After one wheel notch the thumb moved from row 252 to 202, and after two notches
to 153, as in the original. The port's platform layer reports a notch as 3 lines; the
first notch after the program starts is lost (`docs/rendering.md` §Wheel).

These details are not checked against the original:

- The horizontal scroll bar's arrows are the vertical ones transposed.
- The square between the two bars is the track color.
- The shortest thumb is 8 pixels, as in Wine.
- Enter and Esc close the dialog.
- A check box keeps the scroll position, limited to the new image.
- The window can be resized from 4-pixel grips along its edges.
- Smooth scrolling moves the image pixel for pixel.

If `data/note_icons.png` cannot be read, the preview shows the error and Save reports "Export
failed.". Large images are split into 2048-pixel-wide textures. Save asks for a path with the
platform's file dialog, adds `.png` if the name has no extension, and reports "Export
successfully." or "Export failed." in a prompt. The file dialog has no type filter.
