# Chart view rendering

How Margrete v1.9.3 draws the chart view, and how much of it `margrete-app` reproduces.
Addresses refer to `Margrete.exe`; the decompiled sources are the `research/out/decomp_view_*.c`
files, regenerated as described in `research/README.md` ("Chart view").

## Font

The port draws all its text, in every window and in the chart view, in Inter 4.1 (Regular and
Bold), built into the program from `crates/margrete-app/assets/fonts/` (`src/fonts.rs`; SIL Open
Font License in `Inter-LICENSE.txt`). Margrete uses Segoe UI (Tahoma under Wine) and MS Gothic
for the chart labels; the port picks one typeface so that it looks the same on every system.
To regenerate the files, download `Inter-4.1.zip` from
<https://github.com/rsms/inter/releases/tag/v4.1> and copy `extras/ttf/Inter-Regular.ttf`,
`extras/ttf/Inter-Bold.ttf` and `LICENSE.txt` (as `Inter-LICENSE.txt`).

## Icons

The toolbars, the menus and the Curved SLIDE symmetry boxes show Phosphor icons (regular
weight, `@phosphor-icons/core` 2.1.1, MIT) for the commands every editor has: New, Open, Save,
Export, Chart Property, Proofread, Undo, Redo, Cut, Copy, Paste, Play, Help Index, Pen,
Select, Eraser, Zoom In, Zoom Out, Flip Horizontally, Flip Vertically and New window. They are
drawn in the text color (`#d6d6d6` in toolbars, the entry's text color in menus) in the
16×15 image box, at half opacity when disabled. The images only Margrete has keep its
bitmaps: note types, events, note colors, the attribute tool and Play at Speed. The table and
how to regenerate `crates/margrete-app/assets/icons/` are in `src/icons.rs`.

## 1. Sources

| Function | Role | File |
|---|---|---|
| `FUN_14000d380` | Paints one frame: layout, then every layer in order | `decomp_view_render.c` |
| `FUN_140019af0` | Creates the Direct2D brushes and text formats | `decomp_view_render.c` |
| `FUN_14001b080` | Computes the layout of the view | `decomp_view_layers.c` |
| `FUN_1400189a0` | Draws one note or node | `decomp_view_note.c` |
| `FUN_140015130` | Draws the AIR arrows | `decomp_view_layers.c` |
| `FUN_140014f90`, `FUN_1400135e0` | Walk HOLD/SLIDE nodes and short notes | `decomp_view_layers.c` |
| `FUN_140015ab0`, `FUN_140015d10`, `FUN_140016760` | AIR-HOLD, AIR-SLIDE and AIR-CRUSH bodies | `decomp_view_layers.c` |
| `FUN_140016e10`, `FUN_140016f50`, `FUN_1400170f0` | Walk the nodes of the AIR long notes | `decomp_view_layers.c` |
| `FUN_1400191e0`, `FUN_140019440`, `FUN_140019920` | AIR long-note node, AIR-CRUSH node, side-view marker | `decomp_view_air_nodes.c` |
| `FUN_140011130`, `FUN_1400120e0`, `FUN_140012730` | Grid layer, bookmarks, event labels | `decomp_view_layers.c` |
| `FUN_1400024c0` | Relative luminance of a `COLORREF` | `decomp_view_luminance.c` |
| `FUN_1400e3060` | Mouse wheel handler | `decomp_view_input.c` |

The view is drawn with Direct2D through MFC's `CD2D*` classes. The clear color is black.

## 2. Layout (`FUN_14001b080`, `margrete_app::layout`)

All values are whole pixels and ticks.

- Base width is 400, or 800 for a chart with the extended field.
- When the view is at least `base + 264` wide, the laid-out block is centered and the field
  starts 328 pixels into it and is `base - 128` wide. The side view occupies the first 240
  pixels of the block (it ends 88 pixels left of the field).
- Otherwise there is no side view; the field is `max(min(width, base) - 128, 100)` wide and
  centered.
- With the extended field, lanes 0 to 16 are the middle third of the field.
- Zoom levels 0 to 9 give 1, 2, 3, 4, 5, 10, 20, 40, 80 and 160 pixels per ten ticks.
- The bottom edge shows tick `max(scroll, 0) - 480 / divisor`, so the scroll position sits
  48 pixels above the bottom. The view spans `max(height * 10 / divisor, 10)` ticks.
- A tick maps to `round(height * (1 - (tick - bottom) / span))`; a lane fraction `f` maps to
  `(1 - f) * left + f * right`.

## 3. Brushes (`FUN_140019af0`, `margrete_app::palette`)

Offsets are into the renderer object. Colors are `COLORREF` values (`0xBBGGRR`).

| Offset | Color | Used for |
|---|---|---|
| `+0xd8` | `0xcccccc` | Text, note outlines |
| `+0xe0` | `0x999999` | Bar lines |
| `+0xe8` | `0x555555` | Beat lines, even lane lines |
| `+0xf0` | `0x222222` | Odd lane lines |
| `+0xf8` | `0x0000ff` | Cursor line |
| `+0x100` | `0xffffff` | Outline drawn by `FUN_1400174d0` |
| `+0x108` | `0xcc803f` | Outline of selected items and of the drag rectangle |
| `+0x110` | `0xcc803f`, alpha `0x56` | Fill of selected items and of the drag rectangle |
| `+0x120` | `0x55aaff` | Time signatures, CLICK lines, L/R labels |
| `+0x128` | `0x22ee22` | BPM labels |
| `+0x130` | `0x6666ff` | Scroll speed labels |
| `+0x270` | `0xffffff` | Bookmark names on dark flags |
| `+0x278` | `0x000000` | Bookmark names on light flags, reference image handles |
| `+0x280` | `0xffffff`, alpha `0x40` | Highlight behind the selected event label and the reference image handle under the pointer |
| `+0x138` | `0x0000cc` | TAP |
| `+0x140` | `0x00cccc` | ExTAP |
| `+0x150` | `0x887777` | FLICK frame |
| `+0x158` | `0xeeee00` | FLICK center |
| `+0x160` | `0x770000` | DAMAGE |
| `+0x168` | `0xee3300` | SLIDE begin, step, end |
| `+0x170` | `0xffee00` | AIR-SLIDE line in the side view |
| `+0x178` | `0x000000` | Curve control diamond |
| `+0x180` | `0x0077ee` | HOLD begin, end |
| `+0x188` | `0xeeeeee` | Highlight bar |
| `+0x190` | gradient `0xd74fa5`, `0xffff00`, `0xffff00`, `0xaf4fd6` | SLIDE body |
| `+0x198` | gradient `0xad50d8`, `0x00e4ff`, `0x00e4ff`, `0xd64fa6` | HOLD body |
| `+0x1a8` | `0x00ff00` | AIR arrow, long note that carries an AIR |
| `+0x1b0` | `0xff00ff` | Inverted AIR arrow |
| `+0x1b8` | `0xffffff` | AIR outline |
| `+0x1c0` | `0xff00ff` | Step and end of AIR-HOLD and AIR-SLIDE |
| `+0x1c8` | `0xff005e` | AIR-CRUSH begin and judged points |
| `+0x1d0` | `0xbb00ff` | AIR-CRUSH without a color index |
| `+0x1d8` | `0xab57ff` | Inner outline of an AIR-CRUSH begin |
| `+0x1e0` | `0x00ff00` | AIR-HOLD bar |
| `+0x1e8` | `0x00ff00`, alpha `0x40` | AIR-SLIDE band |
| `+0x1f0` | `0xffee00` | AIR-SLIDE center |
| `+0x1f8` to `+0x268` | table `DAT_140348d20` | AIR-CRUSH colors 1 to 15 |

AIR-CRUSH colors 1 to 15: `0x0000e3`, `0x00b6e3`, `0x00fff6`, `0x04e300`, `0xe3db00`, `0xe02f3b`,
`0xe3007d`, `0xc400d9`, `0x000000`, `0xffffff`, `0x4d4846`, `0x00ff99`, `0xffb300`, `0xff8d00`,
`0xbb00ff`.

The body gradients have stops at 0, 0.375, 0.625 and 1 with alpha `0xac`, and run from the
end tick (top) to the begin tick (bottom). GPUI gradients have two stops, so
`margrete_app::timeline` paints each body as three bands.

Note layers that are not being edited are drawn at opacity 0.25 (`DAT_140398604`): notes of
another timeline, and notes of a kind the Visible Notes pane hides (§11). Long-note bodies do
not look at the timeline. `FUN_14000d380` sets the opacity of each body brush from the filter
alone: `+0x190` and `+0x170` from SLIDE, `+0x198` from HOLD, `+0x1e0` from AIR-HOLD, `+0x1e8`
and `+0x1f0` from AIR-SLIDE, and `+0x1d0` with the 15 colors at `+0x1f8` from AIR-CRUSH. The
AIR-SLIDE side-view line is in `+0x170`, so it follows the SLIDE row. Labels use
the "MS Gothic" text format; the port uses Inter (see "Font").

## 4. Draw order (`FUN_14000d380`)

1. Background layers, see "Background layers" in §5: `FUN_140010d80` (reference image
   cache, draws nothing), `FUN_140011130` (grid), `FUN_1400120e0` (bookmarks),
   `FUN_140012730` (event labels and reference image handles).
2. `FUN_1400137e0`: HOLD and SLIDE bodies.
3. `FUN_140015ab0` AIR-HOLD, `FUN_140015d10` AIR-SLIDE, `FUN_140016760` AIR-CRUSH.
4. Twice, first for the notes not being edited and then for the edited ones:
   `FUN_140015130` (AIR arrows), `FUN_140014f90` (HOLD/SLIDE nodes), `FUN_1400135e0` (short
   notes and CLICK), `FUN_140016e10`, `FUN_140016f50`, `FUN_1400170f0`. After the second
   pass, the floating objects of the document (`+0x200`), see "Curved SLIDE" in §5.
5. `FUN_140017ca0` (direction labels), then the editing overlays `FUN_1400174d0`,
   `FUN_1400176e0`, `FUN_140017930`, see "Editing overlays" in §5.
6. `FUN_1400182a0`, the scroll bar of the view, see "Scroll bar" in §5.

Only the functions listed in §1 have been read in full. The others are known by their
position in this order and the brushes they use.

## 5. Notes

### Background layers

`y` is the rounded row of a tick; "lanes" are the 16 regular lanes and "field" includes the
extended lanes. Labels use "MS Gothic" 12 (format `+0xc8`), right-aligned in their box, and
the box starts 16 pixels above the row.

Grid (`FUN_140011130`), in order:

1. Reference images, stretched over the lanes from their tick to tick + length, at opacity
   0.375 (`DAT_140398608`). The bitmaps are cached by path (`FUN_140010d80`); an image that
   cannot be loaded is not drawn. GPUI draws images without an opacity, so the port scales
   the alpha of each pixel when it decodes the file (`margrete_app::reference_images`).
2. With the extended field: `+0xe0` at opacity 0.25 over the field outside the lanes.
3. Lane lines; side-view lines every 40 heights from 0 (right edge) to 360, `+0xe8` at 0, 80
   and 360, `+0xf0` otherwise.
4. Per bar: a `+0xe0` line from the left edge of the side view to the right edge of the
   field; the bar number (`+0xd8`, box of 64 ending 4 pixels left of the lanes); a breaking
   marker as a `+0xd8` rectangle 64 wide and 4 high on the row, left of the lanes (the `mbkm`
   value is a bar index); the time signature `N/D` where it changes (`+0x120`, box of 64
   ending 36 pixels left of the lanes); `+0xe8` beat lines every 1920 / D ticks across the
   field and across the side view. When the chart has CLICK and no start offset, bar 0 is
   shaded with `+0xe0` at opacity 0.25 over the lanes and the side view (count-in).
5. The cursor, `+0xf8`, from the side view to the right edge of the field. Deviation: the
   port draws it after the direction labels, over the notes (`Painter::cursor_line`).

Bookmarks (`FUN_1400120e0`): a `+0xd8` line from the lanes 20 pixels to the left, then a flag
60 long and 16 high with a pointed tip of 8, filled with the bookmark color and outlined
`+0xd8`. The name is drawn 2 pixels into the flag, clipped to 48 by 16, vertically centered,
white when its WCAG contrast against the flag beats that of black, else black.

Event labels (`FUN_140012730`): three columns of 50 pixels right of the lanes. Each label is
right-aligned in a box of 46 at the left of its column, with a line of the same brush on
the row from the lanes to the right edge of the column.

| Column | Event | Text | Brush |
|---|---|---|---|
| 0 to 50 | BPM | `%.2f` | `+0x128` |
| 50 to 100 | Scroll speed of the timeline being edited | `%.3f` | `+0x130` |
| 100 to 150 | Note speed | `x%.3f` | `+0xd8` |

With the event tools (`0x8016`, `0x8018`) the selected label gets a `+0x280` rectangle of
the column width, 20 high, above the row.

Reference image handles (`FUN_140012730`), for each image from its row (bottom) to the row
of tick + length (top), with R the right edge of the field:

- Top handle: R + 10 to R + 20, from top + 10 to top + 20.
- Middle handle, when the image is more than 60 pixels high: R + 10 to R + 20, from top + 30
  to bottom - 30. When it is more than 80 high, a `+0xe8` line 1 wide runs down its center,
  as long as the handle minus 20 but at most 60, centered in it.
- Bottom handle: R + 10 to R + 20, from bottom - 20 to bottom - 10.

Each handle is filled `+0x278` and outlined `+0xe8` 1 wide. With the Pen or the Eraser, the
handle under the pointer is filled again with `+0x280`.

### Short notes and nodes (`FUN_1400189a0`)

- The rectangle runs from `round(x) + 1` to `round(x + w) - 1` and 3 pixels above and below
  the tick.
- Long-note nodes with attribute 3 or 4 (control points) are skipped unless "Visible Control
  Notes" is on and the chart is not playing.
- DAMAGE is a plain filled rectangle with an outline. All other kinds are rounded with
  radius 2 and outlined 1 pixel wide with `+0xd8`.
- Direct2D centers that outline on the rectangle's edge, half a pixel each side. GPUI
  antialiases a bordered quad at pixel centers, so an outline placed that way showed half at
  the top and left and nothing at the bottom and right, and the notes looked cut off. The port
  puts the outline (`Painter::outline`, also used by `Painter::framed`) on the whole pixels just
  before each edge, the pixels it fills for a lane line on that edge.
- HOLD and SLIDE nodes use `+0x1a8` instead of their own color when they have an AIR child.
- A curve control is a diamond reaching 6 pixels in each direction.
- The highlight bar is `int(fieldWidth * w / 16 * share[w])` wide (0.75 of that for FLICK)
  and is drawn for short notes and the begin node of a long note. `share` is the 17-entry
  table `DAT_140348d60`: 0, .4, .5, .63, .69, .7, .7, .73, .75, .765, .78, .795, .81, .825,
  .84, .855, .87.
- Nodes and notes are drawn from width 16 down to width 1, so narrow notes stay visible on
  top of wide ones.

### AIR arrows (`FUN_140015130`)

A six-point polygon above the note, as wide as the highlight bar. Heights above the tick:
base 8, notch 18, shoulder 32, tip 42. Diagonal arrows lean 18 pixels over 34 pixels of
height, and their tip moves sideways by `min(width / 8, lanes * 1.5)`. Down arrows are the
same shape upside down. The fill is `+0x1a8` when "points down" equals "is inverted",
otherwise `+0x1b0`; the outline is `+0x1b8`.

### AIR long notes

Bodies are drawn once, before the two note passes, at the opacity of their kind's filter row
(§3). AIR-HOLD and AIR-SLIDE are
found anywhere in the note tree; AIR-CRUSH only at the top level. Body coordinates use the
unrounded row of a tick.

- **AIR-HOLD** (`FUN_140015ab0`): a rectangle 2 pixels either side of the center of the begin
  node, from the begin tick to the tick of the last child, filled with `+0x1e0`.
- **AIR-SLIDE** (`FUN_140015d10`): along the sampled path, a band from `left + 1.5` to
  `right - 1.5` filled with `+0x1e8`, then a band 2 pixels either side of the center filled
  with `+0x1f0`. In the side view each path segment is a line 2 pixels wide in `+0x170`.
- **AIR-CRUSH** (`FUN_140016760`): the brush is the color table entry for color 1 to 15,
  otherwise `+0x1d0`. Color 35 ("none") is drawn at opacity 0.5, and only while control notes
  are visible and the chart is not playing. Each segment between two nodes is a line through
  the node centers: 2 pixels wide for the y axis attribute (4); otherwise 1 pixel wide plus a
  quad that extends 2 pixels above and below the ends for the z axis attribute (5), or 2
  pixels left and right of them for the others. The side view gets the same line as AIR-SLIDE
  in the crush's brush.

The side view maps an AIR height `h` to `round((1 - h / 360) * right + h / 360 * left)`, so the
ground is its right edge.

Nodes are drawn in each note pass after the short notes:

- **AIR-HOLD** (`FUN_140016e10`): every child node; the begin node is not drawn.
- **AIR-SLIDE** (`FUN_140016f50`): a side-view marker for the begin node, then node and
  marker for every child.
- **AIR-CRUSH** (`FUN_1400170f0`): node and marker for the begin node and every child. With an
  interval between 1 and `i32::MAX - 1`, a judged point is drawn every `interval` ticks after
  the begin, interpolated in position, width and tick between the surrounding nodes.
- Node of AIR-HOLD and AIR-SLIDE (`FUN_1400191e0`): rectangle from `round(x) + 1` to
  `round(x + w) - 1`, 2 pixels above and below the tick, outlined with `+0xd8`; step and end
  nodes are filled with `+0x1c0`. Control nodes follow "Visible Control Notes"; a curve
  control is the diamond of `FUN_1400189a0`.
- Node of AIR-CRUSH (`FUN_140019440`): same rectangle. A begin with an interval above 0 is
  filled with `+0x1c8`, outlined with `+0x1d8`, and outlined again one pixel further out with
  `+0xd8`. Other nodes are an outline in `+0xd8` and are only drawn while control notes are
  visible. Judged points are filled with `+0x1c8` without an outline.
- Side-view marker (`FUN_140019920`): a square 4 pixels either side of the node's height and
  tick, outlined with `+0xd8`.

Margrete's judged-point loop does not terminate for a negative interval; the port steps
through positive intervals only.

### Direction labels (`FUN_140017ca0`)

Root notes inside the view get a bold (weight 700) "MS Gothic" 12 label in `+0x120`, left
aligned at 6 pixels right of the left edge of the note and 16 pixels above its row. ExTAP
shows its effect: `D` (down), `C` (center), `L`, `R`, `RL`, `RR` (rotate), `IO`, `OI`, and
`U` for every other value. FLICK shows `L` or `R` and nothing for other directions.

### Curved SLIDE (`FUN_1400a1130`, `margrete_app::curved_slide`)

Insert > Curved SLIDE (R, `0x805c`) adds a floating object at the cursor, edited as
`docs/editing.md` §Curved SLIDE. Each is drawn after the notes, from its points (the
`curve` script's output, ticks absolute), with `x` of lane `l` being
`lanes left + (lanes right - lanes left) * l / 16`:

1. The body: the band through the points, inset 1.5 pixels on both sides, filled with the
   SLIDE body gradient (`+0x190`) at opacity `0xac`, the gradient spanning the rows
   of the begin and the end handle.
2. Its outline, closed, `+0x108` (width 1).
3. The center line: a band 2 pixels either side of the middle of the points, `+0x1f0`.
4. Handles, filled black and outlined with the foreground color: squares of 10 by 10
   centered on the begin (lane `x`, begin tick) and on the end (lane `x + bend`, tick
   `begin + length`), and a circle of radius 5 at the begin's right edge (lane `x + width`).
5. Two boxes of 24 by 24, from 9 to 33 pixels below the begin's row: `symmetryH` from 5
   left of the begin's left edge, `symmetryV` from 25 right of it. Each is filled with the
   scroll track color, then outlined with the scroll thumb color, or filled with the
   selection fill (`+0x110`) and outlined `+0x108` when its variable is on. The toolbar
   images of the commands `0x804b` and `0x804c` are drawn centered in them.

Handle rectangles include their left and top edge and exclude the right and bottom edge,
both for drawing and for the hit test.

Deviation: GPUI draws the toolbar images as elements over the canvas, so they lie above
the direction labels, the editing overlays and the scroll bar, where Margrete draws them
under those.

### Editing overlays

Offsets are into the view state object at renderer `+0x8`. The selection (`FUN_140017930`)
and the drag rectangle (`FUN_1400176e0`) are drawn; the first waits for the mouse tool that
sets its state.

- `FUN_1400174d0`: when `+0x4c` is set, a rectangle outline (`+0x100`, width 1, stroke style
  `+0x2c0`) from lane `min(+0x50, +0x58)` to lane `max + 1` and from tick `+0x54` to `+0x5c`.
- `FUN_1400176e0`: when `+0xd8` is set, the selection drag rectangle between the fractional
  lanes `+0xdc`, `+0xe4` and the ticks `+0xe0`, `+0xe8`: filled `+0x110`, outlined `+0x108`
  (width 1). The x of a lane is truncated to a whole pixel.
- `FUN_140017930`: every selected item (`+0xf0` to `+0xf8`) fully inside the view gets its
  rectangle (`FUN_14000f570`) inflated by 2 as a rounded rectangle of radius
  `DAT_1403986f0`, filled `+0x110` and outlined `+0x108`. The union of the rectangles is
  outlined `+0x278` (width `DAT_1403986f0`) and then `+0x270` (width 1), with an 8 by 8
  handle centered on its top and bottom edges unless the tool reports `0xe`.

Rectangle of an item (`FUN_14000f570`, `y` is the row of its tick):

| Item | Left | Top | Right | Bottom |
|---|---|---|---|---|
| Note | x of its first lane | `y - 3` | x of its last lane + 1 | `y + 3` |
| CLICK | lanes left | `y - 3` | lanes right | `y + 3` |
| BPM | lanes right | `y - 20` | lanes right + 50 | `y` |
| Scroll speed | lanes right + 50 | `y - 20` | lanes right + 100 | `y` |
| Note speed | lanes right + 100 | `y - 20` | lanes right + 150 | `y` |
| Time signature | lanes left - 86 | `y - 20` | lanes left - 32 | `y` |

While the selection is dragged (`+0x108`) the rectangles are drawn where the drag would put
the items: the tick becomes `(tick - first) * scale + ticks + first` with the first tick of the
selection `+0x10c`, the scale `+0x118` (1 for a move) and the dragged ticks `+0x114`; a note
is also shifted by the dragged lanes `+0x110`. Time signatures stay. Only the highlights
move; the notes are drawn in place until the button is released.

### Wheel (`FUN_1400e3060`)

The wheel delta is added to a running sum (view `+0x3e0`); bit 3 of the key flags is Ctrl,
bit 2 Shift, and Tab is read with `GetKeyState`.

- Without any of them the view scrolls `sum * 4 / divisor` ticks, which is 48 pixels per
  notch at every zoom level; what the division leaves stays in the sum. The scroll position
  stops at 0 and the scroll range grows as in "Scroll bar".
- Otherwise nothing happens until the sum reaches 120 either way; it is then cleared.
  - Ctrl alone: the zoom level goes up for a turn away from the user and down for one toward,
    within 0 to 9. If it changed and the pointer is within the height of the view, the scroll
    position becomes `tick - span * f + 480 / divisor` (new span and divisor), where `tick`
    is the unsnapped tick under the pointer before the change and `f` how far up the view
    the pointer is, so that tick stays under the pointer (`Layout::scroll_showing`).
  - Shift alone: the snap (`DAT_1404066d0`) moves through the table at `DAT_1403f2698`
    (480, 240, 160, 120, 80, 60, 40, 30, 20, 15, 10, 5, 4, 2, 1): away from the user to the
    next longer entry, toward to the next shorter, stopping at the ends.
  - Tab alone: the note type (`DAT_1404066c8`) moves through the 19 note commands in the order
    of the note toolbar, wrapping around: back for a turn away from the user, forward for one
    toward (`NoteType::stepped`). The tool stays as it is. The port sees Tab go down and up
    in its window and forgets it when the window is deactivated, where Margrete asks
    `GetKeyState`.
  - Ctrl while a mouse action holds a note runs a branch that has not been read.

The port's platform layer reports a notch as 3 lines, so the port turns a line into 40 wheel
units and a pixel of smooth scrolling into 2.5 (48 pixels per notch). Before 2026-11-22 a
line counted as a whole notch, so one notch scrolled three. The
platform layer also reports a wheel with Shift held as a sideways one, so with Shift the sideways
delta is used. Under X11 that layer reads the wheel from an XInput valuator and reports
the change from the last value, so the first notch after the program starts is lost; this is
the platform's, not Margrete's.

While the left button is held on anything but the scroll bar, a 150 ms timer (`0x6001`,
`FUN_1400ddf60`) scrolls the view when the pointer is outside it: by a line more than 20
pixels above or below, by a page more than 150 pixels. The drag itself only follows on the
next pointer move.

### Scroll bar (`margrete_app::scrollbar`)

The view draws its own scroll bar along its right edge and scrolls itself with `WM_VSCROLL`
messages (`FUN_1400dda10`).

Geometry (`FUN_14001b320`, whole pixels, `w` and `h` the size of the view): the bar is the
rightmost 18 pixels; the arrow buttons are its top and bottom 16 pixels; the track lies
between them, 4 pixels from each. With `span` the ticks the view shows and `range` the scroll
range (view state `+0x44`, at least `span * 1.5`, `DAT_140398688`):

- `total = span + range`, `pos = total - span - scroll` (ticks from the top of the range).
- Thumb length `max(15, trackHeight * span / total)`, thumb top
  `track.top + (trackHeight - length) * pos / (total - span)`; the thumb is 10 pixels wide,
  centered in the bar.

Hit test (`FUN_14001f8b0`): top button kind `0x14`, bottom button `0x15`; within the track
the thumb `0x11`, above it `0x12`, below it `0x13`; the rest of the bar `0x10`.

ScrollVert takes kinds `0x11` to `0x15`:

- Click (`FUN_1400aba80`) on a button scrolls a line, `240 / divisor` ticks; on the track a
  page, `span` ticks. `pos` stops at 0 at the top and is set to `total` when the step would
  reach it, which puts the scroll position below zero; the port keeps it at zero, where the
  layout shows it anyway.
- While the button is held, a 60 ms timer (`0x6002`, `FUN_1400ddf60`) clicks again from its
  sixth tick on. A click on the track first tests that the pointer is still on the same side
  of the thumb.
- Dragging the thumb (`FUN_1400abc90`):
  `pos = (total - span) * (y - grab - track.top) / (trackHeight - length)`, kept within
  `0..=total`, where `grab` is how far below the top of the thumb it was pressed. More than
  100 pixels (`DAT_1403987cc`) to the side of the press the view goes back to where the drag
  began.
- After every scroll but a thumb move (`FUN_1400dd3a0`; on release for the thumb, and after
  the wheel): when `range - span / 2 <= bottom tick`, `range` grows by `0x5a00` ticks.

Drawing (`FUN_1400182a0`). While the pointer is over the bar (hit kind `0x10` to `0x15`):
the bar filled `+0x288` (`0x2e2e2e`); each button filled `+0x2b0` (`0x2e2e2e`) with a
triangle 10 wide and 6 high in `+0x2a0` (`0x999999`), or filled `+0x2b8` (`0x999999`) with
the triangle in `+0x2a8` (`0x1f1f1f`) when the pointer is on it; the thumb as a rounded
rectangle of radius 2 in `+0x298` (`0x999999`) if the track is higher than 20 pixels.
Otherwise only a strip 2 pixels wide, 2 pixels right of the middle of the bar, as high as the
thumb, in `+0x298`. In both states the cursor is a `+0xd8` bar 2 pixels high across the
track (5 pixels shorter on the left in the thin state) at
`track.bottom - (tick + 480 / divisor) * trackHeight / total`. Every result of the chart
check (document `+0x1e8`) is marked the same way with a `+0x118` (`0x6262df`) rectangle 5
wide and 8 high at the right edge; the port has no chart check and draws none.

Not ported: the first value of `range` (the port starts at 0, which the `span * 1.5` floor
hides), the scroll bar cursor (`FUN_1400a0b10`), and ScrollVert's cancel handler
(`FUN_1400abfe0`), which restores the scroll position of the press.

### Mouse

The view handles `WM_LBUTTONDOWN` and `WM_LBUTTONDBLCLK` in `FUN_1400e5f60`, `WM_MOUSEMOVE`
in `FUN_1400e39b0` and `WM_LBUTTONUP` in `FUN_1400e3f50`. On button down it maps the pointer
(`FUN_140010460`), hit-tests the chart (`FUN_14000db10`) and asks its *mouse actions* in turn
whether they apply; the first that does receives the rest of the drag. The actions, in order
(view constructor near `1400db183`): ScrollVert, SelectNote2, MoveSelection2,
CurvedSlideHandle, Commit, NoteDblClk,
MoveAirCrushInterval, InsertNote, InsertLongChild, ResizeNote, MoveNote,
InsertLongChildSideView, MoveNoteSideView, EraseEvent, ReferenceImageErase, Select2,
EraseNotes2, ResizeSelection2, MoveEvent, ReferenceImageMove, ReferenceImageResize.

Cursors (`FUN_1400e39b0`, `margrete_app::shell::Shell::hover_cursor`): during a drag the
view shows the cursor of the action that holds it. Otherwise it asks the actions in the order
above whether they apply where the pointer is, and the first that applies with a cursor wins;
while playing every action but ScrollVert is skipped and the view shows `IDC_NO`.

| Action | Cursor |
|---|---|
| ScrollVert, Select2 (marquee), CurvedSlideHandle | arrow |
| SelectNote2 (Ctrl on a note) | Margrete's resource `0x23c` |
| MoveSelection2 (the selection frame), ReferenceImageMove | `IDC_SIZEALL` |
| ResizeSelection2 (frame top or bottom), ReferenceImageResize, MoveAirCrushInterval (Shift on an AIR-CRUSH) | `IDC_SIZENS` |
| ResizeNote (left or right quarter) | `IDC_SIZEWE` |
| InsertNote, InsertLongChild, MoveNote (`FUN_1400a5a50`) | `IDC_SIZENS` on a HOLD point after its begin, an AIR-HOLD or a CLICK, `IDC_SIZEALL` on another note, none on a body |
| MoveNoteSideView, InsertLongChildSideView (`FUN_1400a6fb0`) | see below |

With nothing applying, the view shows the tool's cursor: the arrow for Pen, and Margrete's
resources `0x215` for Select, `0x214` for Eraser and `0x216` for Attribute Editing Mode.
MoveEvent's `IDC_SIZENS` is left out, as MoveEvent is not ported.

The cursor is worked out again on every pointer move and when Shift or Ctrl is pressed or
released, as Windows asks for it on `WM_SETCURSOR`. Changing the tool by its key changes the
cursor at the next pointer move, as in the original. Each pane of a split view keeps the
cursor last worked out over it (`Pane::hover`), so the inactive pane shows its own.

The port shows these with `margrete_app::view_cursor`. The arrow and `IDC_NO` are the system
theme's. The others are cursor images given to the platform through
`gpui::register_cursor_image` (`vendor/gpui-cursor-image.patch`), so they are hardware cursors
that the compositor moves with the pointer. Margrete's resources are its own bitmaps
(`assets/cursors/cursor-*.png`, scaled to the display by whole pixels). The three arrows are
drawn for the port (`assets/cursors/size-*.svg`), 17 pixels long, because the 32-pixel Windows
arrows and the theme's cover most of a note. Where Windows swaps one cursor for the next, the
port fades between them over 110 ms (`FADE`, eased out, in 8 steps) on animation frames. A
drawn cursor coming in after the arrow fades in from 35% (`FADE_IN_FROM`); the arrow itself
comes back at once, as the theme's cursor cannot be blended.

The state they work with starts as: tool Pen (`DAT_1404066cc = 0x8016`; Select `0x8017`,
Eraser `0x8018`, Attribute Editing Mode `0x8045`), snap 240 ticks (`DAT_1404066d0`),
timeline 0 (`DAT_1404066d4`).

Pointer mapping (`FUN_140010460`, `Layout::lane_at`, `Layout::tick_at`, `Events::snap_tick`):

- Lane: `(x - lanes left) / (lanes right - lanes left) * 16`, kept within `0 ..= 15`, or
  `-16 ..= 31` with the extended field. The fraction is kept; notes use its floor.
- Tick: the inverse of the row mapping of §2, rounded, and 0 when that is not positive.
- Snapped tick: bars are `floor(1920 * numerator / denominator)` ticks long; the tick moves
  to the nearest multiple of the snap counted from the start of its bar.

Select2 (`margrete_app::shell`, `margrete_edit::ops::select_region`) applies with the Select
tool unless the pointer is on the frame of the selection or one of its handles:

- Down (`FUN_1400a7760`, `FUN_1400a7880`): the cursor moves to the snapped tick; the
  selection is cleared unless Ctrl is held; Shift is remembered for the release.
- Move (`FUN_1400a79d0`): the rectangle runs from the unclamped fractional lane (`FUN_140010460`
  `+0x0c`, `Layout::raw_lane_at`) and snapped tick of the press to those of the pointer. It
  exists once both differ from where the drag began.
- Up (`FUN_1400a7ae0`, `FUN_14000e680`): if the rectangle exists, the lanes from the
  truncated smaller lane to the truncated larger lane + 1 and the ticks between the two
  snapped ticks form the region. A root note is added to the selection with everything
  attached to it when the note filter shows all of them and their bounds (`FUN_1400108e0`)
  lie inside the region. With Shift (`FUN_14000f420`) every shown note inside the region is
  added on its own; a CLICK counts as lanes 0 to 16.
- Bounds of a note are the lanes and ticks it and its attached notes cover. For an
  AIR-CRUSH the steps do not count with their own lanes: each lies on the line between the
  points before and after it, `center ± width / 2` interpolated by tick, rounded outwards.
- With Events shown in the Visible Notes filter (`options + 0xd`), the BPM, scroll-speed
  (on the active timeline), note-speed and time-signature labels whose pixel rectangle
  (`FUN_14000f570`) lies inside the dragged pixel rectangle are added too (`hit::events_in_rect`).

EraseNotes2 (`margrete_app::shell`, `margrete_edit::ops::erase`) applies whenever the Eraser
is chosen (`FUN_1400aa9f0`) and shares the press and the drag of Select2. On release
(`FUN_1400aaa00`) it first selects like Select2. If anything is selected then, it sends the
Delete command (`0xe120`). Otherwise it hit-tests the pointer, and on a note (hit kind 1) it
deletes that note with `FUN_1400c5f30`; for the end of an AIR-HOLD or AIR-SLIDE whose begin
has no other point it deletes the begin instead, which takes the whole long note.

EraseEvent applies with the Eraser on an event label (hit kinds 10 to 13, `FUN_1400ab080`).
On release (`FUN_1400ab0b0`) it hit-tests again and deletes the event with `FUN_1400c9730`
if the pointer is still on the same one. ReferenceImageErase does the same for the middle of
a reference image bar (kind 14, `FUN_1400ab7b0`, `FUN_1400ab7d0`) and deletes the image.

ReferenceImageMove (`FUN_1400ab680`) applies with the Pen on the middle of a bar (kind 14) and
ReferenceImageResize (`FUN_1400ab520`) on one of its ends (kind 15). The press keeps the
distance from the pointer to the row of the image's tick, or to its top row for the top end.
Each drag (`FUN_1400ab6a0`, `FUN_1400ab540`) maps the pointer minus that distance to a
snapped tick (`FUN_140010460`). Move sets the image's tick. Resize from the top sets the
length to that tick minus the image's tick. Resize from the bottom moves the tick there and
changes the length the other way, so the top stays. Either way the length is then raised to
at least 120 ticks, which for the bottom end moves the top. These edits take no undo step and
do not mark the chart modified (`docs/editing.md`). Checked in the headless KWin: hovering
the bottom handle lit it, the middle handle moved the image up one snap step, and the bottom
handle stretched it down one step with the top in place, and an Eraser click on the middle
handle lit it and deleted the image (`research/README.md`, Reference images).

SelectNote2 (`FUN_1400a53d0`, `margrete_edit::ops::toggle`) applies while Ctrl is held with
the Pen or the Select tool and the pointer is on a note, a node or an event label. The
object is selected if it was not and deselected if it was (`FUN_1400dc970`). A note takes
along the root of its long note and every note below that root that sits at the same tick.

MoveSelection2 (`margrete_app::shell`, `margrete_edit::ops::move_selection`) applies when
something is selected and the pointer is inside the selection frame (`FUN_1400a7de0`):

- Down (`FUN_1400a7e90`): the lanes and the first tick of the selection are remembered
  (`FUN_140010320`). Each note counts with its own lanes only, a CLICK as lanes 0 to 16, and
  events with none.
- Move (`FUN_1400a7f50`): the lanes dragged are the fractional lane of the pointer minus
  that of the press, kept between `field left - selection left` and `field right - selection
  right` (the left limit first), and cut toward zero. The ticks dragged are the difference
  of the two snapped ticks, and no less than minus the first tick.
- Up (`FUN_1400a80b0`): every selected note moves by both amounts; BPM, scroll-speed and
  note-speed changes move in time; time signatures stay. Then two passes visit every note of
  the chart, parents before children:
  1. (`FUN_1400a8b70`) A moved HOLD or AIR-HOLD begin ties everything below it of kind HOLD,
     AIR, AIR-HOLD or AIR-SLIDE begin to the lane of the note it is attached to; a moved
     HOLD or AIR-HOLD node other than the begin returns to the lane of its parent.
  2. (`FUN_1400a8e40`) From the first moved note of a root on, every note has the list it
     sits in checked (for a root: its own children). The move fails when the last note of
     the list lies before the owner of the list, or at its tick while being of the same
     kind, or when another note of the list is not strictly between the two. Otherwise the
     list is sorted by tick unless its owner is an AIR, and the move fails when the visited
     note is a SLIDE, AIR-HOLD or AIR-SLIDE and two neighbors, counting the owner, share a
     tick.
  A failed move is undone and Margrete beeps (`MessageBeep(0x40)`).

Differences of the port in MoveSelection2: there is no beep; `std::sort` is replaced by a
stable sort, which only differs for more than 32 notes with equal ticks in one list; the
moved events are put back in tick order at once, where Margrete only changes their ticks
(the port names events by their position in tick order); and Margrete leaves the "check" flag set on the last note of every list it
sorted, so a later move checks those long notes again even if they are not touched. The
port checks only what the current move touches.

ResizeSelection2 (`margrete_app::shell`, `margrete_edit::ops::scale_selection`, vtable
`0x140394650`) applies on the top or bottom handle of the selection frame (hit kinds 7 and 8,
`FUN_1400a9230`). It checks no tool, but EraseNotes2 before it takes every Eraser press, so
it works with the Pen and the Select tool.

- Down (`FUN_1400a9250`): the first and last tick of the selection are remembered
  (`FUN_140010320`); if they are equal the action does not start. The top handle holds the
  first tick in place, the bottom handle the last (`+0x10c`); the scale `+0x118` starts at 1.
- Move (`FUN_1400a9340`): with `t` the snapped tick of the pointer, the top handle sets the
  scale to `(t - first) / (last - first)` and the bottom handle to `(t - last) / (first -
  last)`, both in single precision. The scale is left as it was while the top handle is not
  above the first tick, or the bottom handle not below the last.
- Up (`FUN_1400a9470`): every selected note and BPM, scroll-speed and note-speed change gets
  the tick `trunc((tick - anchor) * scale) + anchor` (`FUN_1400aa860`); time signatures stay.
  Before an event takes its new tick, the first other event of its list there (for scroll
  speeds: of the same timeline) is deleted. Then every note below the root of each touched
  long note (`FUN_140047d60` walks up to it) is kept after the root (`FUN_1400ad3a0`,
  `FUN_1400ad510`): an AIR, or the begin of an AIR-HOLD or AIR-SLIDE, before the root moves
  to the root's tick; any other note at or before the root moves to the tick after it. No
  list is sorted, and the SLIDE outline cache is rebuilt (`FUN_140048f50`).

Differences of the port in ResizeSelection2: as for MoveSelection2, the events are put back
in tick order at once, and a selected event that another one replaced leaves the selection.

MoveEvent (vtable `0x140393fa0`, `FUN_1400aad60`) applies with the Pen tool on an event
label (hit kinds 10 to 12). It is not traced further and not ported, so dragging a label
with the Pen does nothing.

InsertNote (`margrete_app::pen`, `margrete_edit::insert`) is the click of the Pen tool. The
note type (`DAT_1404066c8`) starts as TAP (`1400bcd25`) and is chosen on the note toolbar;
choosing one also takes up the Pen (`1400eaa50`). The width of a new note is a field of the
view state (`+0x120`), 4 lanes at first (`1400b0f48`); ResizeNote stores the last width there.

- It applies (`FUN_1400a5b60`) when the pointer is between the edges of the field (not asked
  for a hit on a side-view line) and
  - nothing is hit; or
  - the body of a long note is hit and the type is not the one of that long note (SLIDE types
    on a SLIDE, AIR-HOLD on an AIR-HOLD, AIR-SLIDE types on an AIR-SLIDE, AIR-CRUSH types on
    an AIR-CRUSH; those add a point, InsertLongChild); or
  - a note without an AIR is hit that is a TAP, ExTAP, FLICK, DAMAGE or the end of a HOLD or
    SLIDE, and the type is an AIR, AIR-HOLD or AIR-SLIDE; or
  - an AIR is hit and the type is AIR-HOLD or AIR-SLIDE.
- The click (`FUN_1400a5da0`) puts the left edge at `round(pointer lane - width * 0.5)`
  (`DAT_14039860c`), kept within the lanes of the field, at the snapped tick, on the current
  timeline, and creates:

  | Type | Note |
  |---|---|
  | TAP, DAMAGE, Click | the note, no direction |
  | ExTAP | ExTAP, direction Up |
  | FLICK | FLICK, direction Auto |
  | HOLD, SLIDE, SLIDE control | begin and an end one snap interval later |
  | AIR-UP … AIR-DR | AIR with that direction on the hit note |
  | AIR-HOLD, AIR-SLIDE, AIR-SLIDE control | begin and end on the AIR of the hit note; the AIR is created (Up) if missing and an existing one is turned Up (`FUN_1400c73c0`) |
  | AIR-CRUSH | begin and end, interval = snap |
  | AIR-CRUSH control | begin and end, interval 0 |

- The document command behind it (`FUN_1400c5250`) clamps the width to 1..16 and the left
  edge to the field, gives every note the height 80, refuses ends, and attaches AIR, AIR-HOLD,
  AIR-SLIDE and later SLIDE and AIR-CRUSH points to the hit note under the rules listed at
  `margrete_edit::insert::insert`. New top-level notes go to the end of the note list, new
  children are sorted into their siblings by tick.
- After the click the new note (the end, for a long note) is the one the rest of the drag
  moves, with MoveNote's handlers.

A double click walks the same list (`FUN_1400e5f60` with its last argument set): an action
that takes double clicks (slot 5) is asked through slot 9 and clicked through slot 13, the
others see an ordinary click. Only NoteDblClk takes them, and slot 20, called right after
the click, does its work.

NoteDblClk (`ops::switch`, `FUN_1400ac090`, `FUN_1400ac1f0`) applies with the Pen tool on
an event label or on a note that has another form:

| Note | Double click |
|---|---|
| AIR-CRUSH begin | interval `+0x44` becomes the snap (`DAT_1404066d0`) if it was 0, else 0 (`FUN_1400c7920`) |
| AIR-CRUSH end | the begin's interval becomes `0x7fffffff` (head only), or the snap if it was that |
| AIR-HOLD, AIR-SLIDE end | long attribute 5 (end) ↔ 6 (end without action) (`FUN_1400c7520`) |
| SLIDE, AIR-SLIDE step or control point | long attribute 2 (step) ↔ 3 (control point) |

On a BPM, beat, TIL or SPDMOD label it opens the event's insert dialog filled with the
event's values and stores the result (`FUN_1400c7d40`, `FUN_1400c80f0`, `FUN_1400c8780`,
`FUN_1400c8b40`) at the event's tick, or bar for a beat. A TIL keeps its own timeline, not the
current one. The port opens the same dialogs as the insert commands (`Shell::open_event_dialog`).
Confirm stores the value as one history step.

MoveAirCrushInterval (`pen::drag` with `Grip::Interval`) applies with the Pen tool and
Shift on the body of an AIR-CRUSH (`FUN_1400a7490`). Each move (`FUN_1400a75a0`) sets the
interval to the snapped tick under the pointer minus the begin's tick, at least 0
(`FUN_1400c7920`). The cursor is `IDC_SIZENS`.

InsertLongChild (`pen::add_point`) applies with the Pen tool on the body of a long note
(hit kind 2, `FUN_1400a6690`); InsertNote comes first and takes the body unless the note
type is the body's own. The click (`FUN_1400a66b0`) adds a point by the note type:

| Note type | Point |
|---|---|
| `0x801d` SLIDE | SLIDE control point; curve control point with Shift |
| `0x801e` SLIDE | SLIDE step |
| `0x8026` AIR-HOLD | AIR-HOLD step |
| `0x8027` AIR-SLIDE | AIR-SLIDE step |
| `0x8028` AIR-SLIDE | AIR-SLIDE control point; curve control point with Shift |
| `0x8029`, `0x802a` AIR-CRUSH | AIR-CRUSH control point |

Any other type does nothing, and the click is still used up. The width and height are those
of the last point at or before the snapped tick (the begin if there is none), the left lane
is the lane under the pointer minus half that width, rounded, and the point goes through
`FUN_1400c5250` with the begin as parent, which refuses it outside the long note, on the
tick of another point and on a long note of another kind. The drag that follows moves the
new point with MoveNote's handlers.

InsertLongChildSideView (`pen::add_side_point`) applies with the Pen tool on the line of a
long note in the side view (hit kind 4). The click (`FUN_1400a70f0`) adds an AIR-SLIDE step
for type `0x8027`, an AIR-SLIDE control point for `0x8028` and an AIR-CRUSH control point
for `0x8029` and `0x802a`; Shift is not read, and any other type does nothing. The point
lies on the straight line between its neighbors: with `t = (tick − before.tick) /
(after.tick − before.tick)` in single precision, where `after` is the first point later
than the snapped tick, the left lane, the width and the height are the rounded
(`FUN_1402a8ee4`) interpolations of the two neighbors. After the last point the begin's
values are used. The decompiler drops the arguments of the height interpolation; it is
taken to be the same as for the lane and the width. The new point is then dragged with
MoveNoteSideView's handlers, held at its center.

MoveNoteSideView (`pen::side_hold`, `pen::drag` with `Grip::Side`) applies with the Pen tool
on a marker in the side view (hit kind 3, `FUN_1400a6e00`). The drag start
(`FUN_1400a6e20`) keeps the pointer offset the hit test recorded: from the left edge of the
marker (its center minus 4 pixels) and from its row. Each move (`FUN_1400a6f00`) maps the
pointer minus that offset and calls `FUN_1400c48d0` with the snapped tick and the side-view
height, leaving lane and width alone; the notes below follow only for an AIR-HOLD. The
height (`FUN_140010460`, output `+0x10`) is `(x − right) / (left − right) · 360`
(`DAT_1403987f0`) between the side view's edges, clamped to 0..360, floored and cut down to
a multiple of 10 (`DAT_1403986d0`) — `Layout::height_at`. The cursor (`FUN_1400a6fb0`) is
`IDC_SIZEWE` on the begin of an AIR-HOLD or AIR-SLIDE, `IDC_SIZENS` on another AIR-HOLD
point and `IDC_SIZEALL` otherwise (`pen::side_cursor`).

ResizeNote (`margrete_app::pen::grip`, `pen::drag`) applies with the Pen tool on a note
(hit kind 1) when the pointer is in the left or right quarter of its width (`0.25` and
`0.75`, `DAT_140398604` and `DAT_140398614`, of the position across the note the hit test
records) and the note is a TAP, ExTAP, FLICK, DAMAGE, SLIDE, AIR-SLIDE, AIR-CRUSH or the
begin of a HOLD (`FUN_1400a6a30`). The right quarter holds the right edge (`FUN_1400a6b50`).

- Move (`FUN_1400a6b70`): with the left edge held the right edge stays, the width is the
  right edge minus the lane under the pointer; with the right edge held it is that lane minus
  the left edge plus one. It is kept within 1 to 16; if it differs from the note's width the
  note is moved with `FUN_1400c48d0` and the width becomes the default of the next note
  (view state `+0x120`), even when the move was refused.
- Cursor: `IDC_SIZEWE` (`FUN_1400a6df0`).

MoveNote (`pen::grip`, `pen::hold`, `pen::drag`) applies with the Pen tool on any other
note (`FUN_1400a5530`).

- Begin (`FUN_1400a5550`): the note is the one hit, or the one InsertNote just created. An
  AIR that an AIR-HOLD or AIR-SLIDE begins on cannot be dragged. The action remembers the
  pointer and how far it is from the top left corner of the note's rectangle
  (`FUN_14000f570`).
- Move, any note but an AIR (`FUN_1400a5770`): the pointer minus that distance is mapped to
  a lane and a snapped tick, and the note is moved there with `FUN_1400c48d0`
  (`margrete_edit::adjust::move_note`, rules in `docs/editing.md`).
- Move, AIR: nothing happens until the pointer is more than 16 pixels (`DAT_1403986e0`) left
  or right of the press, or above or below the top of the note. Then the angle of the pointer
  from that point picks the direction (`FUN_1400c73c0`): 0 up to 60 degrees up right, 60 to
  120 up, 120 to 180 up left, -180 to -120 down left, -120 to -60 down, -60 to 0 down right.
- Cursor (`FUN_1400a5a50`): `IDC_SIZENS` on a later point of a HOLD, an AIR-HOLD or a CLICK,
  `IDC_SIZEALL` otherwise.

Both pass `FUN_1400c48d0` a flag that makes the notes below the dragged one follow it. The
flag is off only for the begin (long attribute 1) of a SLIDE or AIR-CRUSH while Edit > Disable
SLIDE-BEGIN Linking (32829, F) is on. That command (`0x1400eaa90`) only flips the byte
`DAT_1404066da`, and its update handler (`0x1400eabc0`) checks the menu item by it. The byte
is in `.bss`, so it starts off, and nothing saves it. The port keeps it in
`Shell::unlink_begins` and passes it to `pen::drag` (`research/out/decomp_slide_link.c`).

Two other readers of the byte are in code the port does not have. The wheel turned while a
mouse action holds a note (`FUN_1400e3060`) resizes that note, unlinked under the same rule.
The `WM_MOUSEMOVE` handler `FUN_1400b0120` is the Front View pane's (message map at
`0x14038f980`, §11); it unlinks every note but an AIR-HOLD while the byte is set.

Differences of the port in the Pen tool: the AIR created for an AIR-HOLD, its turn upward and
the AIR-HOLD are one undo step, and so is a click together with its drag (Margrete opens one
undo transaction at the press, see §9 "Keys of the chart view"; where it closes it was not traced). The selection is dropped when the dragged point
of a long note passes another point, because the port names selected notes by their place.
The cursor shapes are not set.

The port keeps a drag alive over the whole window in place of `SetCapture`, and ends it on
the first move without the button if the release happened outside the window.

### Hit testing (`FUN_14000db10`, `margrete_app::hit`)

The hit test returns a kind and, for most kinds, an object. Tests run in this order and the
first that succeeds wins:

1. Scroll bar of the view (`FUN_14001f8b0`), see "Scroll bar"; `margrete_app::scrollbar`.
2. Selection frame (`FUN_14001fc10`), skipped while Ctrl is held or in Attribute Editing
   Mode: the 8 by 8 handles on its top (kind 7) and bottom edge (kind 8), then its inside
   (kind 6).
3. The floating objects of the document (`+0x200`) in the order they were added: the
   handles of a Curved SLIDE (`FUN_1400a2020`, kinds `0x16` to `0x1a`), see "Curved SLIDE".
4. Nine note tests in an order that depends on the note type being placed:

   | Note type | Order |
   |---|---|
   | AIR-HOLD (`0x8026`) | AH nodes, AH bodies, AC nodes, AS nodes, short, long nodes, AIR, AC bodies, AS bodies |
   | AIR-SLIDE (`0x8027`, `0x8028`) | AS nodes, AS bodies, AC nodes, AH nodes, short, long nodes, AIR, AC bodies, AH bodies |
   | AIR-CRUSH (`0x8029`, `0x802a`) | AC nodes, AC bodies, AS nodes, AH nodes, short, long nodes, AIR, AS bodies, AH bodies |
   | any other | AC nodes, AS nodes, AH nodes, short, long nodes, AIR, AC bodies, AS bodies, AH bodies |

5. Bodies of SLIDE, then of HOLD notes (`FUN_14001c200`, kind 2).
6. Reference image bars and event labels (`FUN_14001b550`).
7. Plugin-provided items; not ported.

Each note test skips the kinds the note filter (`DAT_1404067a8`) hides, except that HOLD
bodies are reached regardless. Rows reach 4 pixels above and below the tick of a note.

| Test | Function | Reach | Kind |
|---|---|---|---|
| Short notes | `FUN_14001bcf0` | Lanes of the note, both edges included; narrowest note first, then CLICK over the whole field | 1 |
| Long nodes | `FUN_14001c8c0` | Begins of HOLD and SLIDE, then their other nodes, narrowest first | 1 |
| AIR | `FUN_14001cfb0` | The arrow: the inner width of the note (§5), from 42 to 6 pixels above its row | 1 |
| AH nodes | `FUN_14001e2d0` | Nodes of an AIR-HOLD above its begin | 1 |
| AS nodes | `FUN_14001e7c0` | The side-view marker (4 pixels around height and tick, kind 3), then the node (kind 1) | 3, 1 |
| AC nodes | `FUN_14001ef70` | As AS nodes, begin included | 3, 1 |
| AH bodies | `FUN_14001d400` | 10 pixels either side of the center line, from 6 pixels above the begin | 2 |
| AS bodies | `FUN_14001d7e0` | Between the edges of the band at the row (kind 2), else 10 pixels either side of the side-view line (kind 4); nothing lower than 6 pixels above the begin | 2, 4 |
| AC bodies | `FUN_14001ddd0` | 10 pixels either side of the center line (kind 2), else of the side-view line (kind 4) | 2, 4 |

Event labels are 20 pixels high and end at the row of their tick. From the right edge of the
field: BPM up to 50 pixels (kind 12), scroll speed of the timeline being edited up to 100
(kind 10), note speed up to 150 (kind 11). Time signatures lie 86 to 32 pixels left of the
field (kind 13). A reference image has a bar 10 to 20 pixels right of the field as long as
the image (`param` ticks): its two ends, 20 pixels each, are kind 15 and, if the bar is
longer than 40 pixels, the middle is kind 14.

Verified by unit tests on synthetic charts (`hit.rs`); the order of the tests and every
constant are from the decompile. Clicks with a real pointer have not been compared with the
original.

Verified so far: the mapping, the snapping and the region rules by unit tests, and the
rectangle, the cursor and the resulting selection by a screenshot of a seeded drag. A drag
with a real pointer has not been watched yet.

## 6. Provisional and missing

What `margrete-app` draws without a source in the executable yet, or does not draw at all.
Each item is tracked in `docs/parity-checklist.md`.

Provisional (drawn, details chosen by the port):

- The zoom level of a new view (2). The original disables Zoom Out in a new document, so its
  starting zoom is probably 0.
- The labels and bookmark names are in Inter, not "MS Gothic" and the system UI font.
- The stroke width of the side-view marker (1 pixel; the argument is not in the decompile).
- Vertical extent of the highlight bar and extent of the FLICK center rectangle.
- The SLIDE body gradient spans the whole slide.
- "Visible Control Notes" starts switched on.

Missing:

- The highlight behind a selected event label;
  SLIDE center and edge lines;
  the editing overlays of §5; the chart check marks in the scroll bar.
- Ctrl+wheel during a drag.
- Mouse actions other than ScrollVert, SelectNote2, MoveSelection2, InsertNote, InsertLongChild,
  ResizeNote, MoveNote, InsertLongChildSideView, MoveNoteSideView, NoteDblClk,
  MoveAirCrushInterval, EraseEvent, ReferenceImageMove, ReferenceImageResize,
  ReferenceImageErase, Select2, EraseNotes2 and ResizeSelection2: MoveEvent does nothing.
  Events are never selected by a drag.
- Toolbar buttons run the commands that are implemented; the others are disabled. Only the
  play speed control's thumb can be dragged (§8).
- Menu commands other than New, Open, Import, Exit, Undo, Redo, Delete, Select All, Zoom In,
  Zoom Out, Visible Control Notes, Status Bar, Pen and Select are shown disabled, and so are
  Open Recent, DEBUG and the entries of the Toolbars and Language submenus. The accelerators
  of those commands do nothing. There are no mnemonic underlines or keyboard navigation of the
  menus (§7, §9).

## 7. Menu bar

`margrete_app::shell::menubar` draws the menu bar and its popups the way the original's
`MargreteVisualManagerDarkMode` (a `CMFCVisualManager` subclass) does. The colors come from
its decompile (commands in `research/README.md`, "Menu bar"); the sizes were measured pixel by
pixel on screenshots of the original under Wine (`research/wine/shots/`, taken with
`research/wine/run-original.sh`) and of the port (`research/wine/shot-port.sh`).

Colors:

| Part | Color |
|---|---|
| Bar | `#1f1f1f` |
| Popup fill / border | `#2e2e2e` / `#424242` |
| Text / hot text / disabled text | `#d6d6d6` / `#fafafa` / `#5c5c5c` |
| Hot item frame / fill | `#707070` / `#3d3d3d` |
| Separator line, bar grip | `#3d3d3d` |
| Popup shadow (right and bottom, outward) | black at alpha `5a`, `45`, `31`, `1d` |

Sizes, in pixels:

- Bar: 23 high; the first title starts 10 from the left. The grip is 2-pixel dashes in
  columns 3–5, rows 4–16, every second row.
- Titles: top 1, height 19, 7 of padding on each side. An open title is drawn as a tab joined
  to its popup (frame without the bottom edge, over the popup's top border).
- Popup entries: 21 high; separators 8 high with the line on row 3, inset 22 on the left and
  2 on the right. Text starts 30 from the left. The right tail is 8 for plain entries, 30
  after a shortcut and 46 after a submenu arrow; shortcuts are right-aligned 13 before it.
- Check and bullet marks sit in a 20×18 box at (2, 1); icons (the toolbar image of the same
  command) at (4, 2); the submenu arrow 3+4 from the right edge, 6 from the top.

Behavior: a click on a title opens it, and moving over another title switches the open menu.
Moving over an entry with a submenu opens the submenu beside it and keeps the parent row hot.
An entry runs its command on mouse up when enabled. A click anywhere outside the menus closes
them and is not passed on to the view. Shortcut texts are the ones in the menu resource
(`menus.rs`, generated by `research/tools/menu_table.py`). The Toolbars submenu lists the original's
toolbar and pane names, with Standard, Edit, Notes and Play at Speed checked; the Language submenu lists
the display languages, the current one with the bullet (`docs/editing.md`, Display language). The
menus are those of the display language (`research/wine/shots/lang-ja-langmenu.png`,
`lang-en-langmenu.png`).

Differences from the original:

- The font is Inter, not Segoe UI 9 (Windows) or Tahoma (Wine), so text widths and baselines
  differ by a pixel or two.
- Unimplemented commands are disabled (the original enables nearly all of them); see §6.
- No mnemonic underlines (the original shows them with Alt held) and no keyboard navigation;
  Esc closes all open menus at once.
- Disabled icons are the image at half opacity, as in the original.
- The original disables Zoom Out in a new document, which suggests a starting zoom of 0; the
  port's provisional starting zoom is 2 (§6).

## 8. Toolbars and status bar

`margrete_app::shell::toolbar` draws the docked toolbars and the status bar with the same
visual manager as the menu bar (§7). The button order comes from the `RT_TOOLBAR` resources
(`research/README.md`, "Toolbars and status bar"), the colors from the decompile of
`MargreteVisualManagerDarkMode` (`research/out/decomp_visual_manager_dark.c`), and the sizes from
screenshots of the original under Wine (`research/wine/shots/start.png` and the `h-*.png` hover
shots). Compared with `research/wine/shot-port.sh`, the port's toolbars, grips, separators,
customize buttons, combo frames, play speed control, view frame and status bar match the
original pixel for pixel. The differences are text (font), icon alpha rounding of at most 2,
and the buttons the port disables.

The toolbars, by row:

| Row (client y) | Toolbars, left to right |
|---|---|
| 23–49 | Standard (128), Edit (127) |
| 50–75 | Notes (312), Play at Speed (539) |

Bitmap 326, which the original's resources describe as a toolbar, is not docked; its images
only appear in the menus.

| Element | Draw |
|---|---|
| Dock background | `#1f1f1f` |
| Grip | `#3d3d3d` dashes, columns 3–5, rows 4–20 of the row, every second row; first button at 10 |
| Button | 24×23, 1 below the row top, image at (4, 4) |
| Hot or checked button | frame `#707070`, fill `#3d3d3d` (`FUN_1400ec550`) |
| Pressed button | frame `#707070`, fill `#2e2e2e` |
| Disabled button | image at half opacity, no highlight |
| Separator | 8 wide, `#3d3d3d` line in column 3 over the button rows (`FUN_1400ec090`) |
| Customize button | 12 wide, hot like a button, `#d6d6d6` arrow (rows of 5, 3, 1) at (4, 15); 3 of padding after it |
| Combo box (`0x802d`, `0x802e`) | 60 wide; `#424242` frame at (1, 3), 58×20, no bottom edge; `#383838` field at (3, 5), 54×17; drop-down button the last 14 of the field, framed `#424242` with the arrow at (5, 7) (`FUN_1400ec800`); text `#d6d6d6` from 2 into the field |
| Play speed (`0x80fd`) | 100 wide; track bar 80×23, black under Wine, the toolbar's `BAR` in the port; channel at (8, 9), 64×4, frame `#424242`, fill `#383838`; thumb at (35, 2), 9×21, frame `#707070`, fill `#4d4d4d`; drop-down button at (82, 2), 16×19, with the arrow at (6, 8) |
| Chart view frame | 2 pixels of `#424242` on every side |
| Status bar | 21 high, `#424242` (`FUN_1400ebfb0`), text `#d6d6d6` from 4; no pane borders |
| Size grip | `#d6d6d6` dots at 2+2j from the right and 10−2k from the bottom, for k in 0..4, j in 0..=k |

The snap combo box shows string 346 of `en_US.dll`, "%1 Division", with %1 = 1920 / snap
(8 Division at the default snap of 240). The timeline combo box shows TIL 0.

The combo boxes are filled by the toolbar setup `FUN_1400e8ad0` (`research/out/decomp_toolbar_combos.c`;
`research/README.md`, "Toolbars and status bar"). The Division list has one "%1 Division" entry for
each snap of `DAT_1403f2698` (480 down to 1, so 4 Division first and 1920 Division last), then
string 345, "Custom". The timeline list has TIL 0 to TIL 15. Choosing a Division sets the snap
(`FUN_1400e9fc0`), and choosing a timeline sets the timeline being edited (`FUN_1400ea1c0`,
`DAT_1404066d4`), which the Pen puts notes on, the hit test picks from and the scroll speed
labels show. A snap that is not in the list, such as one set with Custom, shows "Custom".

The list is drawn by Windows, not by the visual manager, so its look was measured on the
original under Wine:

| Part | Look |
|---|---|
| List | as wide as the combo box, from its left edge (1 into the button) and 24 below the button's top, one pixel below the frame; 1 pixel border `#9e9e9e`, fill `#ffffff` |
| Entry | 13 high, text `#000000` from 2; the entry under the pointer is `#3096fa` with `#ffffff` text |

A press on the combo box opens or closes the list with the current entry highlighted. The
highlight follows the pointer; releasing over an entry chooses it. Up and Down move the
highlight, Enter chooses it and Escape closes the list. A press anywhere else closes the list
and does nothing else.

The status bar's other panes are set by `FUN_1400dd6b0` (`research/out/decomp_status_panes.c`;
`research/README.md`, "Toolbars and status bar"): while nothing is playing it sets them to the empty
string, so a new or opened chart shows only the message. During playback they show `COMBO %d`,
`BPM %.2f` and the bar and beat `%d : %d` (`docs/editing.md`, "Playback").

The play speed control's thumb shows `PlaybackRate` from 50 to 150 over its track; dragging it
sets `PlaybackRate`.

Differences from the original:

- The list's colors are Wine's; on Windows they follow the system colors.
- Clicks on the play speed control's track and its drop-down button (dialog 546) do nothing.
- Buttons for unimplemented commands are disabled; the original enables them.
- No tooltips. No Add or Remove Buttons menu behind the customize button. Toolbars cannot be
  dragged, floated or hidden, and the Toolbars submenu does nothing.

### Snap grid interval dialog (319)

Custom in the Division list opens dialog 319, "Snap grid interval" (`CDialogCustomSnapTick`,
`margrete_app::shell::snap_dialog`; `research/out/decomp_snap_dialog.c` and
`research/out/decomp_snap_dialog_vfuncs.c`). The opener `FUN_1400e9fc0` fills it with 1 over 4. Its
`OnInitDialog`, `FUN_1400399e0`, fills the numerator's list with 1 to 16 and the denominator's
with 1, 2, 3, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, "240 \*", 384, "480 \*", "640 \*",
"960 \*" and "1920 \*". Its `OnOK`, `FUN_140039c30`, reads each field with `_wtoi` and turns a
value below 1 into 0. Confirm then sets the snap to numerator × 1920 / denominator, with 32-bit
wrapping, and the Division combo box shows "Custom" unless the snap is in its list. A snap of 0
snaps every tick to 0 in the port; the original converts the resulting NaN to `i32::MIN`.

The layout is the template's, 205×76 dialog units, mapped with the base units (7, 14) that
every control lands on under Wine, so the client area is 359×133. The look was measured on
the original under Wine (`research/wine/shots/snap-dialog.png`, the client area, and
`snap-dialog-list.png`, with the denominator's list open):

| Part | Look |
|---|---|
| Caption | Margrete's own (`CMargreteCustomWndFrame`): 22 high, `#1f1f1f`, title `#fafafa` from 4; a 12×12 close cross 18 from the right and 5 from the top, solid `#fafafa` with a `#787878` edge |
| Client area | `#1f1f1f` (the menu bar's color); text `#d6d6d6` |
| Static text | (12, 15), 72×33 dialog units, three lines 14 apart |
| Etched line | (96, 27), 73 dialog units wide, 2 high, `#6a6a6a` |
| Combo boxes | numerator (1004) at (109, 12), denominator (1005) at (109, 33), 48 dialog units wide, 22 high; fill `#383838`, frame `#424242`; the denominator with the focus has a 2-pixel `#707070` frame and `#4d4d4d` fill; arrow `#d6d6d6` (rows of 5, 3, 1) at (71, 10); text from 6 in the numerator and 3 in the denominator |
| Numerator's edit field | selection `#3096fa` with `#ffffff` text, 13 high from 3; caret `#c7c7c7` |
| Buttons | Confirm at (90, 54), Cancel at (144, 54), 50×14 dialog units; fill `#383838`; the default button (the focused button, otherwise Confirm) has a 2-pixel `#707070` frame and `#4d4d4d` fill; `#4d4d4d` under the pointer |
| Lists | combo-box wide, below it; 1-pixel border `#9e9e9e`, fill `#383838`, entries 14 high with text from 1; the entry under the pointer `#3096fa` with `#ffffff` text |

The keys are those of a Windows dialog: Tab and Shift+Tab move the focus, Enter presses the
default button, Escape cancels, Space presses a focused button, and F4, Alt+Down or Alt+Up open
or close the focused combo box's list. Up and Down step the focused combo box. The numerator
takes typed text, Backspace, Delete, Left, Right, Home and End, with Shift to select; a key on
the denominator picks the next entry starting with it. While the dialog is open, the main
window takes no keys, and a press on it brings the dialog back to the front.

Differences from the original:

- gpui cannot place a window on Wayland and KWin ignores the position of X11 pop-up windows, so
  the lists are not separate windows: the dialog's window is transparent, and grows downward
  while a list is open. The dialog draws its own caption (drag it to move the window), as
  Margrete does; the look of the close button under the pointer and while pressed, and the
  size of the area that takes clicks, were not measured.
- Wine substitutes a serif font for Segoe UI; the port uses its own font with Wine's line spacing.
- The caret does not blink, and a click in the numerator puts it at the end. The numerator's
  length is not limited to its width (`CBS_AUTOHSCROLL`).
- The look of a pressed button was not measured.
- Under Wine the client area measures 357×131, two pixels less than the template; the port uses
  the template's size.

Dialog 317, "Insert time signature event" (`CDialogInsertBeatEvent`, Insert > Time Signature
Event), is the same layout with its own title, the prompt "Time signature:" (21 dialog units
high, one line), both combo boxes editable and the denominator list of `docs/editing.md`
"Timing events". It opens with 4/4 (`research/wine/shots/beat-dialog.png`). Both fields are
editable, so both draw their text from 6, as dialog 319's numerator does.

### Value dialogs (316, 318, 515, `margrete_app::shell::value_dialog`)

Insert > BPM Change Event, Scroll Speed Change Event and Note Speed Change Event open dialogs
316, 318 and 515 (behavior in `docs/editing.md` "Timing events"). They share one template,
205×58 dialog units, so the client area is 359×102 under the same base units as dialog 319.
The caption, client area, text, buttons and keys are dialog 319's. Shots of the original:
`research/wine/shots/bpm-dialog.png` and `scroll-speed-dialog.png`.

| Part | Look |
|---|---|
| Static text | (12, 15) dialog units; "BPM:" 17×8, one line; "Speed ratio:" 30×21, which wraps to two lines |
| Edit field (1001) | template (48, 12), 144×12 dialog units: x 84, 21 high. Outer frame `#424242`, `#707070` with the focus; inner frame `#1f1f1f`; fill `#383838`; text from 6, selection 14 high from 3. It opens with the whole text selected |
| Up-down (1005) | `UDS_AUTOBUDDY \| UDS_ALIGNRIGHT`: 16 wide at the right end of the edit field, reaching 2 back over its border (x 318); frame `#424242`; two halves `#383838` split by a 2-row `#1f1f1f` line at 9; arrows `#d6d6d6`, rows of 1, 3, 5 up and 5, 3, 1 down |
| Buttons | Confirm at (90, 36), Cancel at (144, 36) |

Up and Down step the up-down while the edit field has the focus. A step reads the text as a
whole integer (else it keeps its last position), adds 1 or subtracts 1 within the range, and
replaces the text with the integer, caret at the start (`UDS_SETBUDDYINT`). The control drawn
last is the one with the focus, so its frame lies over the column it shares with another.

Differences from the original:

- The up-down does not repeat while held, and the look of a pressed half was not measured.
- A click on the up-down gives the edit field the focus, and a click in the edit field puts the
  caret at the end; neither was measured.
- The warnings use gpui's prompt rather than a Windows message box.
- The note speed dialog (515) was not shot; it shares the scroll speed dialog's code path.

### Compatibility question (`FUN_1400d3270`, `margrete_app::shell::compat_dialog`)

After Open and Import, a chart whose `xver` is not 1 gets a task dialog (strings 565, 566 and
524) titled with the file name. Measured under Wine (`research/wine/shots/orig-compat.png`, cropped
with a 1-pixel border; the port is `port-compat.png`), in window pixels:

| Part | Look |
|---|---|
| Window | 418×169, `#1f1f1f`; caption 22 high, title from 4; no close button |
| Icon | information circle at (19, 36), 29 across, `#3465a4` with a `#4975ad` rim and a white "i" |
| Instruction | from 63, glyphs from 38, about 14 px, lines 16 apart, wrapped at 402 |
| Content | from 63, glyphs from 82, about 12 px, lines 13 apart |
| Check box | 13×13 at (20, 136), frame `#707070`, mark `#d6d6d6`; label from 39 |
| Buttons | Yes at (228, 132), No at (318, 132), 84×22, fill `#383838`; no change under the pointer |

Yes sets `xver` to 1 without an undo step and without marking the chart modified; with the check
box, Yes and No are remembered. Escape and Enter close the dialog and leave the chart as it is.
Clicking the check box or its label toggles it.

Differences from the original:

- The text is in Inter, a point smaller for the instruction so that its capitals
  match Wine's height; lines therefore wrap at other words.
- The icon is drawn from rectangles: the "i" is upright, without the original's slant and
  shading.
- What Enter does in the original was not checked (no button looks like the default).
- The remembered answer lasts for the session only, until preferences exist (checklist P5).

### Script SLIDE dialog (514, `margrete_app::shell::script_dialog`)

Insert > Script SLIDE (32990) opens dialog 514 on the first script; Zigzag SLIDE (Z, 32944)
opens it on the script keyed `zigzag`. With no scripts the dialog does not open and a message
box says "No scripts loaded" (`FUN_14003df50`). The dialog's `OnInitDialog` (`FUN_14003d230`)
fills the script combo box (1073), builds the variables panel (1074, `FUN_1400948d0`) and runs
the script; choosing another script (`FUN_14003e330`) builds a new panel and a new Lua state, and
every control change runs it again (`docs/formats.md` §6). Insert adds the SLIDE
(`docs/editing.md` §Script SLIDE) and closes the dialog; Close and Escape only close it.

The template is 463×214 dialog units; Wine shows a client area of 808×373
(`research/wine/shots/script-dialog.png` for the zigzag script and `script-dialog-curve.png` for the
curve script, both 808×395 with the caption). The caption, buttons and lists are those of the
Snap grid interval dialog above. Measured under Wine:

| Part | Look |
|---|---|
| Labels | "Script:" at (12, 6) and "Preview:" at (270, 6) dialog units |
| Script combo box | (12, 18), 246 dialog units wide; with the focus after a selection change, the shown entry is on `#3096fa` from (3, 3), 16 high, to 20 from the right, with white text and a dotted focus rectangle (`#cf6905` where x + y is odd) |
| Panel | (12, 36), 246×144 dialog units, `#1f1f1f`; one row per variable, 34 high for `track` and `check` and 38 for `beat`; labels at the left, controls from 155 |
| Trackbar | 229 wide, `#000000`; channel (8, 9) 213×4 with a `#424242` border and `#383838` fill; one tick per position at x = 13 + MulDiv(203, i, range), 23 down, 3 high, `#707070`; thumb 9×21 at (8 + MulDiv(203, position, range), 2), `#707070` border and `#4d4d4d` fill; the value text at 384 |
| Beat row | measures field at 155 (78 wide) `:` numerator at 265 (58 wide) `/` division combo box at 335 (60 wide); the fields are 24 high from 5 with a two-pixel `#424242`/`#1f1f1f` border and an up-down control in their last 16 pixels |
| Check box | 13×13 at (2, 10), `#707070` border, `#1f1f1f` fill; label from 21 |
| Scroll bar | Wine's light theme, 17 wide, when the rows are taller than the panel: buttons and thumb `#fefefe` with an `#aeaeae` border, track `#f5f5f5`, arrows `#444444`; arrows move 20 pixels (`FUN_140094d60`) and the track a panel's height |
| Preview | (270, 18), 180×162 dialog units, `#000000` (`FUN_1400b8320`); 16 lanes from 64 to 251, lane lines alternating `#555555` and `#222222`; tick 0 of the first point at row 264 (a `#ff0000` line) and tick 480 at row 20 (`#555555`) |
| SLIDE body | the polygon through the points' edges, filled without smoothing with a linear gradient from the last point's row to the first's: stops 0, 0.375, 0.625, 1 of `#a54fd7`, `#00ffff`, `#00ffff`, `#d64faf`, alpha `0xac` |
| Center line | 4 wide around the points' centers, `#00eeff` |
| Point boxes | the first and last points: 7 high from 3 above the point's row, corner radius 1.5, `#cccccc` border, `#0033ee` fill; the first has a `#eeeeee` mark 1 above its row covering a share of the box that grows with its width (`FUN_1400b7ca0`) |

The keys: Tab and Shift+Tab go through the script combo box, the panel's controls in row order
(measures, numerator, division for a beat) and the buttons; Alt+S focuses the script combo box;
Enter inserts unless Close has the focus; Space toggles a check box or presses a button. On a
combo box, Up, Down, Left, Right, Home, End, Page Up and Page Down change the entry, a typed
character picks the next entry starting with it, and F4 or Alt+Down opens the list. On a
trackbar, the arrows move one position, Page Up and Page Down a fifth of the range, Home and End
to the ends; a click on the channel pages toward the pointer and the thumb can be dragged. The
measures and numerator fields take digits, and Up and Down or their up-down controls step them.
The wheel scrolls the panel by 20 pixels.

Differences from the original:

- The windowing and font differences of the Snap grid interval dialog apply here too.
- Wine paints the trackbar thumb of an untouched slider at position 0 one pixel to the right of
  where MulDiv puts it (the curve script's "横移動"); every other measured thumb sits at the
  MulDiv position, so the port does not reproduce it.
- The combo box highlight appears after the first selection change, as under Wine, and then
  stays when the focus leaves and comes back; the look without the focus was not measured.
- The tab order follows the creation order of the controls; it was not checked under Wine.
- Keys and buttons do not repeat while held, and a click on a trackbar's channel pages once.
- The open lists show all entries, so Page Up and Page Down go to the first and last.
- The check mark was not measured: no capture shows a checked box.
- A spin field's initial text is clamped to its range.
- The wheel scrolls the panel wherever the pointer is in the dialog.
- The gradient colors match Wine's to within two levels per channel; GDI+'s rounding was not
  reproduced exactly. The fills are sampled at integer pixel coordinates, which matched Wine's
  shots better than pixel centers.
- `MARGRETE_APP_DIR` replaces the folder of the executable, so a build can use the original's
  `scripts/slide`.

### Curved scroll speed dialog (585, `margrete_app::shell::curve_dialog`)

Insert > Curved Scroll Speed Change Event (33058) opens dialog 585
(`CDialogInsertCurvedTimelineSpeedEvent`); what Insert does is in `docs/editing.md`, Timing
events. The template is 409×166 dialog units in Segoe UI, a 716×291 client area; Wine shows
714×289 (`research/wine/shots/curve-dialog.png`, 714×311 with the caption). The controls look like
those measured in the dialogs above: the caption and buttons of the Snap grid interval dialog
(319), the drop-down list of its combo boxes, and the edit fields and up-down control of the
value dialogs.

| Part | Template (dialog units) and look |
|---|---|
| Canvas (button 1132) | (12, 12), 192×138, so 336×242 pixels: a 1-pixel `#424242` frame, then the area GDI+ paints with anti-aliasing (`FUN_14003b550`), 2 pixels in from each edge, so 332×238 (measured under Wine) |
| "> TIME >" | (12, 150), 192 wide, centered |
| Labels | at x 216, 84×8: "&Template:" y 6, "&Begin value:" 36, "&A(X, Y):" 54, "&B(X, Y):" 72, "&End value:" 90, "&Division:" 108 |
| Template (1032) | (216, 18), 180 wide, `CBS_DROPDOWNLIST`; an empty entry, then InSine … InOutCirc |
| Edit fields | 42×12: begin 1135 at (306, 36); A 1136 and 1137 at (306, 54) and (354, 54); B 1099 and 1100 at (306, 72) and (354, 72); end 1101 at (306, 90); division 1102 at (306, 108), `ES_NUMBER` |
| Up-down (1134) | buddy of the division field, `UDS_SETBUDDYINT`, `UDS_ALIGNRIGHT`, `UDS_AUTOBUDDY`, `UDS_ARROWKEYS`, range 1..30 |
| Buttons | Insert (`IDOK`, default) at (288, 144), Cancel at (348, 144), 50×14 |

The values show with `%.4f` and the division with `%d` (`FUN_14003bea0`). The canvas, with
`w` × `h` its size and the margin `m` = 30 (`DAT_140398794`):

| Part | Look |
|---|---|
| Background | `#1f1f1f` |
| Unit square | 2-pixel lines (`DAT_140398690`) in white at alpha `0x20`, the full width or height of the canvas, at x = m, x = w − m, y = m and y = h − m |
| Guides | 2-pixel lines in white at alpha `0x3f` from (m, h − m) to A and from (w − m, m) to B |
| Control points | circles in the 10×10 square around the point (`DAT_140398758` = 5), filled white at alpha `0xa0` with a 1-pixel white outline; A, then B |
| Curve | a 2-pixel white polyline through the `division + 2` samples |

A point (X, Y) is drawn at x = (w − m)·X + (1 − X)·m and y = (1 − Y)·(h − m) + Y·m. A press
on a control point's square, A tested before B, drags it (`FUN_14003c400`); the pointer gives
X = (x − m) / ((w − m) − m) and Y = (y − (h − m)) / (m − (h − m)), neither clamped. The curve
follows the pointer, and the edit fields show the new values when the button is released.

The keys: Tab and Shift+Tab go through the Template list, the seven fields, Insert, Cancel and
the canvas; Alt with a label's mnemonic focuses its control; Enter inserts unless Cancel or the
canvas has the focus; Escape cancels. On the Template list, Up and Down change the entry, a typed
character picks the next entry starting with it, and F4 or Alt+Down opens the list. Up and Down
in the division field, or its up-down control, step it within 1..30.

Differences from the original:

- The windowing and font differences of the Snap grid interval dialog apply here too.
- The canvas's focus look was not reverse engineered; the port shows none.
- The control points are rounded quads, not GDI+ ellipses, and GPUI's anti-aliasing differs
  from GDI+'s: of the canvas's 81,312 pixels in the opening state, 405 differ from Wine's by more
  than 6 %, all along the curve and the control points.
- A drag follows the pointer only while it is over the dialog's window; Margrete captures the
  mouse.
- `_wtof` also reads hexadecimal numbers; the port reads them as 0.
- Rust's `{:.4}` rounds exact ties to even; whether Margrete's C runtime does was not checked.
- The tab order follows the creation order of the controls; it was not checked under Wine.

### Bookmark dialogs (535, 536, `margrete_app::shell::bookmarks_dialog`, `bookmark_dialog`)

Both dialogs are laid out from their templates in dialog units, like the Snap grid interval
dialog, and use its caption, edit fields and buttons. The rest was measured on the Wine shots
`insert-bookmark-dialog.png`, `bookmark-color-popup.png`, `edit-bookmarks-dialog.png` and
`edit-bookmarks-selected.png` (`research/README.md` §Bookmarks).

**Insert Bookmark (536).** The client is 411×165. The Tag color button (`CMFCColorButton`) sits
at (126, 84) and is 105×21. It shows an 84×17 swatch of the color at (2, 2) with a `0x6a6a6a`
frame one pixel inside it, and a five-row drop-down arrow at x 92–96. The arrow opens a 78×86
color bar one pixel under the button, at its left. The bar has four columns of 12×11 swatches
at x 7, 24, 41 and 58 and three rows at y 7, 23 and 39, each with a `0xa6a6a6` border. The
chosen color gets a 17×16 box in the menu's hot colors, starting 2 pixels up and to the left of
its swatch. A 52-pixel line at (23, 57) separates "Other colors" at (9, 65), which Margrete
draws in black on the dark bar.

**Edit Bookmark (535).** The client is 653×207 and the list sits at (21, 21), 504 wide. The
columns are 120 and 300 wide. The header is 18 high under the list's border, with column
separators from 2 to 17 under its top and its bottom line after it. Rows are 15 high. The
selected row is filled with the hot fill from 3 pixels inside the list to 421, and it gets the
hot border only while the list has the focus. A disabled button has the menu border, the bar
fill and gray text. The default button has the thick focus border.

The port's shot `port-edit-bookmarks-selected.png` matches the Wine shot in the list border
(x 21–524), the header separators (x 142 and 442), the header's bottom line (x 23–442) and the
selected row (x 25–442, y 63–77). Only the glyphs differ.

Differences from the original:

- The fonts and windowing differences of the Snap grid interval dialog apply here too.
- How Margrete marks the focused color button was not measured; the port gives its frame the
  focus color, as it does the Name field's.
- How Margrete draws the selected row while the list does not have the focus was not measured;
  the port keeps the fill and leaves out the frame.
- "Other colors" opens `CMFCColorDialog` in Margrete; the port does not have it, and the line
  does nothing.
- The color bar has no drop shadow.
- The list's columns cannot be resized, and the list shows no scroll bar; it scrolls with the
  wheel and follows the selection.
- The delete question is GPUI's prompt, with `\n` between the name and the question where
  Margrete has `\r\n` in a message box.

## 9. Keyboard accelerators

`margrete_app::menus::ACCELERATORS` is accelerator table 128 of `en_US.dll`
(`research/out/en_US/accelerators.txt`), generated with the menus by `research/tools/menu_table.py`.
The shell takes the window's keys (`Shell::on_key_down`) and, like `TranslateAccelerator`,
runs the command of the first entry whose virtual key matches with exactly the modifiers held
(Super held matches nothing). The one character entry, `/`, matches the typed character
whatever keys typed it, as long as neither Ctrl nor Alt is held. Keys repeat while held, as
`WM_KEYDOWN` does.

A command runs only when it is implemented and enabled; MFC drops the command of a disabled
entry too (`CWnd::OnCommand` asks the update handler first). While a menu is open, Windows
translates no accelerators; the port ignores them there as well, and Esc closes the menus.

Verified with `research/wine/shot-port.sh` (its `key:` step): W, S and E choose the tools, 1–0 the
note types, Ctrl+Z and Ctrl+Y undo and redo an inserted note, Ctrl+A selects it and Delete
removes it.

### Keys of the chart view

Keys that are not accelerators go to the view's `WM_KEYDOWN` handler `FUN_1400de170` (the
`0x0100` entry of the view message map at `0x140395400`; `research/out/decomp_view_keydown.c`),
ported as `Shell::view_key`. It reads Shift, Ctrl and Alt with `GetAsyncKeyState`:

- Up and Down without modifiers post `WM_VSCROLL` `SB_LINEUP` / `SB_LINEDOWN`, the same line
  step as the scroll bar arrows.
- Ctrl+Up and Ctrl+Down move the cursor (`+0xf8` → `+0x28`, the tick Split SLIDE works at)
  480 ticks up or down, not below 0. If the moved cursor is within the bottom margin
  (`480 / divisor` ticks) of either edge of the view as it was before, the scroll position
  becomes `cursor - margin`. Ctrl+Up then grows the scroll range as scrolling does
  (`range - span / 2 <= bottom` adds `0x5a00`).
- Up and Down with any other modifiers do nothing.
- Esc calls `FUN_1400e63f0`, which acts only while a mouse action is in progress. It calls the
  action's cancel handler (vtable slot 19: only ScrollVert has one, `FUN_1400abfe0`, which puts
  the scroll position back), drops the action, kills the drag timer, and rolls back the
  document's open undo transaction (`FUN_1400cff60`: every record is undone in reverse and the
  transaction closed without a step). The press opens that transaction (`FUN_1400e5f60`,
  `research/out/decomp_view_mouse_down.c`), so the chart returns to how it was before the press.

The port keeps the chart from before the press (`Shell::pressed`) and commits the edits of
the press and its drag as one undo step on release; Esc puts that chart back instead. The
selection is not part of the transaction and stays as it is.

Verified with `research/wine/shot-port.sh`: Up, Down and Ctrl+Up scroll and move the cursor line; a
Pen press that inserts a note, a drag, Esc and the release leave a view identical to the one
before the press, while the same press without Esc keeps the note and Ctrl+Z removes it.

Differences from the original:

- Only the accelerators of implemented commands do anything (§6).
- Accelerator table 30997 (print preview: Page Up, Page Down, Esc) is not used, as there is no
  print preview.

## 10. Split View (`FUN_1400ead30`, `margrete_app::split`)

View > Split View (command 32933, `/`) splits the window into two chart views side by side.
`OnCreateClient` (`0x1400e9b20`) puts the view in a dynamic `CSplitterWnd` of one row and two
columns (`Create(this, 1, 2, CSize(100, 100), ctx, WS_CHILD | WS_VISIBLE | SPLS_DYNAMIC_SPLIT,
0xe900)`), so each view is at least 100 pixels wide. The command handler does nothing while
playing. Otherwise, with one column it calls `SplitColumn(client width / 2)` and copies the
cursor tick (`+0x28`), scroll (`+0x40`) and zoom (`+0x48`) of the left view to the new one,
together with the playing flag (`+0x30`), which is always clear there since the command does
nothing while playing. With two columns it calls `DeleteColumn(1)`. The update handler `0x1400eabe0` checks the entry while there are
two columns and never greys it.

The rest is MFC's splitter. `margrete_app::split` ports `SplitColumn`, `_AfxCanSplitRowCol`,
`_AfxLayoutRowCol` and `TrackColumnSize` with the sizes MFC uses on current Windows: a 2 pixel
border around each view (`m_cxBorder`) and 7 pixels between the views, their facing borders
included (`m_cxSplitterGap`, `m_cxSplitter`). Measured under Wine on a splitter 792 pixels
wide, the views are 394 and 387 pixels wide; the tracker below was measured there too. Their borders are `0x424242`, and the 3 pixels
between the borders show the frame's `0x1F1F1F`. The port gives the same pixels at 1280
pixels: views of 638 and 631 pixels.

- The right view takes what the left one leaves. If that is under 100 pixels, the right view
  is hidden and the left one grows over it.
- Pressing the bar puts a tracker 4 pixels wide 1 pixel into it, from 2 pixels below the
  splitter's top to 2 above its bottom. Once the pointer moves, the tracker is centered on it
  (its left edge 2 pixels left of the pointer, wherever in the bar the button was pressed),
  kept between x = 2 and 2 pixels from the right edge.
- On release the bar goes 1 pixel left of the tracker: the left view asks for the tracker's x
  less 3. If that is under 100 pixels, the left view closes. If there would be no room for the
  right view, the right view closes.
- The tracker is MFC's halftone brush inverted over the splitter (`PatBlt` with `PATINVERT`):
  the pixels whose x + y in the splitter is odd. The port inverts the same pixels with
  `gpui::invert_background()`, which the vendored GPUI adds (`vendor/README.md`); in a shot
  mid-drag over notes every tracker pixel is `255 - value` of the shot before the press.
- Double-clicking the bar closes the view that is not active.
- Pressing any button in a view makes it active, and the press goes on to it
  (`MA_ACTIVATE`). Windows gives the wheel to the window under the pointer, so it scrolls that
  view without activating it. Each view follows the pointer over its own scroll bar and
  reference images, since each gets its own mouse moves.

Each view keeps its own selection (view state `+0xf0` to `+0xf8`), zoom, scroll, cursor, Pen
note width, pending wheel units and hover. The shell's fields belong to the active view, and
the other view's are swapped in when it becomes active (`shell/split_view.rs`). Opening or
starting a chart resets both views.

F6 and Shift+F6 (MFC's `ID_NEXT_PANE` 57680 and `ID_PREV_PANE` 57681) go to
`CView::OnNextPaneCmd` (`0x14016f1a0`), which has the view's splitter
(`GetParentSplitter(this, FALSE)`) activate its next or previous pane
(`ActivateNext(id == ID_PREV_PANE)`). Of two columns each is the other's next and previous
pane, so both keys make the other view active; an unsplit view has no splitter and the keys do
nothing. The port's `Command::NextPane` swaps the views. In shots of the port, Zoom In after
`/` zooms the left view, and after `/` and F6, or `/` and Shift+F6, it zooms the right one.

The player tells every view of the document what it does (`FUN_1400eb150` calls
`FUN_1400dce10` for each `CMargreteView`). So while playing both views draw the play line and
follow it, each with its own zoom, and both scroll back to their own cursor when playback stops
or ends.

An edit in one view leaves the other view's selection alone, and the selection follows the
objects themselves. It is a vector of `shared_ptr<ChuniChartObject>` (view state `+0xf0` to
`+0xf8`), and the painter (`FUN_140017930`) draws each selected object's rectangle from that
object's own fields. Edits change objects in place (releasing a move, `FUN_1400a80b0`, sets
the tick field), so an edited object stays highlighted where it now is. Delete
(`FUN_1400c5f30`) takes objects out of the chart and clears only the active view's selection;
its undo records (`UndoActionNoteDelete`, `UndoActionEventDelete<…>`) hold the same pointers.
So a deleted object stays highlighted in the other view where it last was, and an undo puts
the very object back. No code walks the views to clear their selections: the functions that
reach every `CMargreteView` (`FUN_1400bfba0`, `FUN_1400bd390`, `FUN_1400eb150`,
`FUN_1400b2170`, `FUN_1400db0f0`) do not touch it. Opening or starting a chart resets it.

The port gives each note and event an `ObjectId` that clones keep and copies do not
(`margrete_model::ObjectId`), and `Selection::follow` carries the other view's selection
over each edit by id: objects still there are selected where they now are, objects gone are
kept as `Detached` copies and drawn where they were, and they come back when an undo restores
them. The commands leave detached objects out; what Margrete does when a command runs on a
selection holding a deleted object was not traced. Under Wine the views draw nothing, so this
was read from the code, not watched.

## 11. Docking panes (`margrete_app::shell::panes`)

View > Toolbars and Docking Windows lists the four toolbars (Standard, Edit, Notes, Play at
Speed, all checked), four docking panes and Customize…. Every pane is hidden in a new
profile. Opened one after another in a 792 × 796 window under Wine
(`research/wine/shots/panes-original.png`), they dock like this:

| Pane | Docked | Content |
|---|---|---|
| Proofread | bottom, full width, 182 px with its caption | list with the columns Beat, Type, X, Width and Problem |
| Front View | bottom, above Proofread, full width | Direct2D drawing; blank under Wine |
| Visible Notes | right of the chart view | list of ALL, TAP, ExTAP, FLICK, SLIDE, HOLD, AIR, AIR-HOLD, AIR-SLIDE, AIR-CRUSH / AIR-TRACE, DAMAGE…, each with its toolbar icon, and both scroll bars |
| Waveform | right of Visible Notes | Direct2D drawing; blank under Wine |

Under Wine, the Direct2D panes show stale pixels of other windows in place of their content,
so the Front View and the Waveform are ported from the code alone (`research/out/decomp_panes.c`,
`decomp_pane_waveform.c` and the files named below).

### Frame

`FUN_1400e9370` creates the panes in the order of the table and docks each one, so the earlier
ones sit nearer the frame's edge. Each pane has a 20 px caption with its name in 0xb2b2b2 and
three white glyphs: the pane menu ▼, the auto-hide pin and close (glyphs measured on the
original). Each pane has a 4 px divider toward the chart view. The initial sizes are those
`FUN_1400e9370` passes to `CreateEx`: 200 px for Proofread, Front View and Waveform.

### Visible Notes (`margrete_app::note_filter`)

The rows are `DAT_1403f26e0`; their flags are the global bytes `DAT_1404067a8`, indexed by the
note kind, with slot 0 for ALL and slot 13 for the events. Each one is set by the program's
constructor (`FUN_1400bcd00`) and never saved. A row is 21 px high; its toolbar icon is
centered in a 23 px square and followed by its text 5 px later (`FUN_1400b1840`). A checked
row is filled 0x3d3d3d, an unchecked one 0x1f1f1f; text is 0xd6d6d6. A note of a hidden kind
is drawn dimmed, like the notes of another timeline, and the hit test, the region selection
and Select All pass over it.

### Proofread

The header has the columns of `FUN_1400b1dd0`: Beat 60, Type 80, X 40, Width 40 and Problem
500 px (strings 388–392), 16 px high, with separators and a bottom line in 0x424242.

### Front View (`margrete_app::front_view`)

The pane (`CPaneFrontView`, paint `FUN_1400affb0`) is a cross-section of the AIR heights at
the cursor: lanes run across and heights 0 to 360 run up. Time is not an axis
(`research/out/decomp_front_view_draw.c`, `decomp_front_view_nodes.c`).

- Field (`FUN_1400212c0`): W = max(width − 128, 100), centered; top 24, bottom
  max(40, height − 24). On the extended field the inner lanes are the middle third and the
  outer thirds are shaded 0x999999 at 0.25 opacity.
- Heights: with Z = 2^level, t = (scroll + h)·Z / 360 and y = round((1 − t)·bottom + t·top).
- Grid (`FUN_140021800`): 16 lane lines, or 48 on the extended field, even ones 0x555555,
  odd ones 0x222222. Height lines every 40, 40, 20, 4 and 4 for levels 0 to 4, height 80
  bright, each labeled in green with `%.1f` ending 4 px left of the inner field. The red line
  of height 0 is drawn last.
- Nodes (`FUN_140021fe0`, `FUN_140022160`, `FUN_140022a30`, `FUN_140023160`): the AIR-SLIDE
  nodes found by recursing the note tree, and the top-level AIR-CRUSH begins, of the current
  timeline within ±60 ticks of the cursor. Opacity is 1 at the cursor and
  (1 − |d| / 60)·0.375 elsewhere. AIR-SLIDE step and end nodes are filled magenta; every
  node has a 0xcccccc outline. Control nodes show only when Visible Control Notes is on and
  the chart is not playing.
- Wheel (`FUN_1400b0c20`): acts on each ±120 units. Shift+wheel does nothing, Ctrl+wheel
  changes the level by 1 within 0 to 4, and the plain wheel subtracts a quarter of the turn
  from the scroll. The scroll stays within −360 and 0, and then at least −360 + 360 / Z.

The mouse handlers `FUN_1400b07f0`, `FUN_1400b0120` and `FUN_1400b0b20` (the window of the
message map at `0x14038f980`) drag nodes to new heights. The port drags a node in lane and
height, the height snapped to the nearest height line (40 at level 0), or freely with Shift.

The port adds to the pane:

- Traces: the line joining the points of each AIR-SLIDE and AIR-CRUSH within the reach,
  2 px, cut into up to 8 pieces per reach, each at opacity 0.15 + 0.85·(1 − d) for d the
  distance of its middle from the cursor over the reach. It is drawn in the colour the chart
  view draws the line in: the AIR-SLIDE centre colour, or the AIR-CRUSH's variation colour.
  CURVE-CONTROL points are skipped.
- Crossings: where a trace passes the cursor between two of its points, an unfilled
  rectangle in the trace's colour at the lanes and height interpolated there, so an AIR-CRUSH
  that holds still (the same lanes and height at both points) still shows away from its points.
- Wheel stops: with the pane open, a plain wheel turn over the chart view that would carry
  the cursor past an AIR-SLIDE or AIR-CRUSH point of the edited timeline stops on it, since a
  notch can move the cursor further than the ±60 ticks a node shows within.
- Reach: Shift+wheel doubles or halves the ±60 ticks the pane shows, up to ±1920. GPUI on
  Linux turns a Shift+wheel sideways, so the pane reads the sideways delta then.
- Adding points: a press off the nodes adds a point at the cursor tick to the trace passing
  it nearest the pointer (lanes plus heights / 22), or else extends the nearest trace ending
  within the reach before it, and drags the new point. It takes the width of the point before.
- Linked views: a note hovered in the chart view, or selected, has its nodes and trace drawn
  in the selection colour; a node hovered here is framed in the chart view.

The chart view labels each AIR-SLIDE and AIR-CRUSH point `h<height>` where the height changes
from the point before, heights 80 and 360 in the AIR colour. The labels are painted after all
notes, each on a box of the background colour, so notes in the next lanes do not cover them.
Alt+drag of such a point with the Pen changes its height only, snapped to 40 (Shift for free).

### Waveform (`margrete_app::waveform`, `margrete_audio::Waveform`)

The pane (`CPaneWaveform`, paint `FUN_1400b4bb0`) shares the chart view's zoom and scroll, so
y = H·(1 − t) as in the chart view. Its brushes come from `FUN_1400b6c00`.

- Music (`FUN_14000b2e0`, `research/out/decomp_waveform_decode.c`): decoded once, mono, as floats.
  The vector holds as many entries as the 16-bit stream has bytes, masked with 0x3ffffff, so
  it is twice the sample count and its second half is 0. The entry at T seconds is
  (int)(2·(float)(rate >> 1)·(T − offset)), where the offset is the chart's music offset.
- Bars: a time signature applies at its bar; a bar is numerator·1920 / denominator ticks.
  Bar lines are 0x999999, with the bar number (from 1) at (5, y − 16) in 0xcccccc, 12 px.
  Lines every half beat follow, 0x222222 for odd ones and 0x555555 for even ones. Bars end
  past the top tick and are skipped wholly below the bottom tick.
- Center line: vertical at W / 2 in 0x555555.
- Outline: the music is cut at each tempo change (seconds as `FUN_140048b30`, from 120 BPM
  at tick 0) and each stretch into buckets of trunc(samples / pixel rows) samples, read
  every bucket / 1024 + 1 samples. Only samples within the view are summed. A bucket's point
  is at the tick of its end, interpolated within the stretch, and x = W/2·value + W/2.
  - Zoom below 8: the clamped double means of the positive and the negative samples form
    one polygon filled 0xe65c07; their RMS values form a second one filled 0xedaa6f on top.
  - Zoom 8 and above: the plain mean, stroked 1 px in 0xe65c07.
- Play line: red at the cursor, or at the playback position while playing.
- Pointer line: 0xffdec9 at the pointer (`FUN_1400b7390`), hidden while playing and when the
  pointer leaves (`FUN_1400b7a00`) (`research/out/decomp_pane_waveform_input.c`).

### Overview (`margrete_app::overview`)

The port's own pane; Margrete has none. It is listed after Visible Notes in View > Toolbars
and Docking Windows and docks at the bottom, next to the chart view.

- Columns of four measures, left to right, each measure stacked from the bottom as in the
  chart view and as tall as the others whatever its time signature. A lane is 4 px; a column
  is 16 lanes, or 48 on the extended field, filled 0x1a1a1a with a 0x222222 line every four
  lanes. The measure lines are 0x999999, with the measure number (from 1) left of each.
- Notes: a 2 px mark across the lanes of each ground note and each head of a HOLD or SLIDE,
  in its chart-view color; bodies of HOLD, SLIDE, AIR-HOLD, AIR-SLIDE and AIR-CRUSH as bands
  at half opacity, straight from point to point and cut at each measure.
- The chart view's visible ticks are outlined white in each column they fall in, and its
  cursor is a red line.
- A click on a measure moves the cursor to its start and scrolls the chart view to it if it
  is near an edge, as a bookmark jump does (`Shell::jump_to`). The wheel scrolls the columns
  a column a notch.

### 3D Preview (`margrete_app::preview_3d`)

The port's own pane; Margrete has none. It is listed after Overview in View > Toolbars and
Docking Windows, docks at the right of the chart view, and starts 320 px wide. It is read
only: it shows the chart in perspective, roughly as the game does, around the play line, so
it moves with the music while the chart plays and with the cursor otherwise.

- The field lies flat, filled 0x181818, with lane lines (0x555555 and 0x222222 alternately),
  the measure lines of the current timeline in 0x999999, and the judgment line in red. A lane
  is 1 world unit. The field reaches 2 seconds ahead at scroll speed 1 (16 units a second)
  and 1 unit behind the judgment line.
- Depth: a tick is placed at its time from the play line on the note's own timeline, each
  stretch multiplied by that timeline's scroll speed at the time, so a speed change squeezes
  or stretches what follows. A timeline without scroll-speed changes moves at speed 1.
- Ground notes are 0.4-unit marks across their lanes in their chart-view colors; HOLD and
  SLIDE bodies are strips at half opacity, straight from point to point. AIR arrows stand
  1.2 units tall, in the chart view's up or down colour.
- AIR-SLIDE, AIR-HOLD and AIR-CRUSH paths are ribbons at 70 % opacity across their notes'
  lanes at their heights (360 = 8 units up), in the AIR-SLIDE line colour, the AIR-HOLD
  colour, or the AIR-CRUSH's colour; colorless AIR-CRUSHes are left out.
- Shapes fade with depth to 40 % at the far end and are painted far to near.
- Dragging turns the view: sideways up to ±0.6 rad, and its angle above the field between
  0.15 and 1.1 rad (0.45 at first), 0.005 rad a pixel. The turn lasts for the session.

### AIR Shapes and freehand AIR-CRUSH (`margrete_app::air_shapes`)

The port's own tools; Margrete has none. Each adds AIR-CRUSHes (Begin, Control points, End)
on the current timeline, as one undo step, with the Pen width as the note width, and reports
"<shape>: n AIR-CRUSH, m points" in the status bar.

- **AIR Shapes** submenu of the chart context menu, after Slide Presets. The shape is centred
  on the right-clicked lane (moved inward so it stays on the field, the extended one when the
  chart uses it) at height 180, 4 lanes in radius, a lane counting as 30 heights.
  - Circle (24 sides), Hexagon, Star (five points), Heart: one closed AIR-CRUSH in the
    lane–height plane at the right-clicked tick, its points one tick apart, so it reads as a
    flat figure in the Front View and the 3D Preview.
  - Helix: one AIR-CRUSH turning twice around the centre through the measure at the click,
    16 points a turn. Spiral: the same with the radius shrinking to a tenth.
  - Rings: one 16-sided ring every snap step (at least an eighth of the measure), growing
    from a quarter to the full radius through the measure.
- **Import Outline...** (last entry of the submenu) asks for a file. An `.svg` is drawn with
  resvg, anything else is read with `image`; either is traced at most 128 px on its longer
  side. Pixels are inside where opaque if the picture has any transparent pixel, else where
  dark (luma < 128). Outlines (marching squares, holes included, specks under 6 px around
  dropped) are scaled to fit 12 lanes by 300 heights with the aspect kept, centred on the
  right-clicked lane, each an AIR-CRUSH from the right-clicked tick. They are thinned
  (Ramer–Douglas–Peucker from 0.5 px, doubled up to 16 px) until the points fit 128; past
  that the shortest outlines are dropped.
- **Freehand**: Ctrl+drag in the Front View draws a stroke (a 2 px line in the selection
  colour). On release it becomes one AIR-CRUSH at the cursor tick, points one tick apart,
  thinned (Ramer–Douglas–Peucker, 0.5 lane with a lane counting as 30 heights). A stroke that
  thins to a single point adds nothing.

Lanes are whole, as notes are. The existing Simplify is not used for these: it fits curves
in tick and lane and leaves alone AIR paths whose heights vary.

### Differences of the port

- No Windows scroll bars on the panes; the dividers resize live as they are dragged.
- The pin and ▼ buttons are drawn but do nothing; the layout of the panes is not saved.
- The close button's hit box is a 14 px square, the port's choice.
- The Proofread list stays empty until Proofread (P1) is ported.
- Front View: the port's node drag snaps to the height lines; the traces, reach, adding
  points and linked views are the port's own.
- Waveform: Shift-drag of the music offset, its tooltip (strings 528–530) and the 100 ms
  timer are not ported. Margrete decodes the music when the chart loads it
  (`FUN_1400c4310`, `research/out/decomp_waveform_music.c`) and blocks meanwhile; the port decodes
  it on a background task when the pane is shown and draws it once ready. A bucket of fewer
  than one sample would loop forever in Margrete; the port reads at least one.
