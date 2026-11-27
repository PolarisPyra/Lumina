//! Drawing one column: lines, bar numbers and the note layers (`FUN_140051b20` to
//! `FUN_140054450`). `docs/chart-image.md` describes each layer.

// Rust guideline compliant 2026-10-09

use margrete_model::{
    CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Direction, ExAttr, LongAttr, Note, NoteKind, PathPoint, slide_path,
};
use tiny_skia::Pixmap;

use crate::canvas::{Area, Canvas, Fill};
use crate::layout::{COLUMN_TICKS, Column, FIELD_WIDTH, MARGIN};

const BAR_LINE: u32 = 0xff80_8080;
const LANE_LINE: u32 = 0xff40_4040;
const SLIDE_GRADIENT: [u32; 3] = [0xaca5_4fd7, 0xac00_ffff, 0xacd6_4faf];
const HOLD_GRADIENT: [u32; 3] = [0xacd8_50ad, 0xacff_e400, 0xaca6_4fd6];
const SLIDE_CENTER: u32 = 0xff00_ffff;
const AIR_SLIDE_BODY: u32 = 0x4000_ff00;
const AIR_CENTER: u32 = 0xac00_ff00;
const AIR_UP: u32 = 0xc000_ff00;
const AIR_DOWN: u32 = 0xc0ff_00ff;
const AIR_OUTLINE: u32 = 0xffff_ffff;
/// AIR-CRUSH colors for variations 1 to 15 (`DAT_140348da4`, stored as `0x00RRGGBB`).
const CRUSH_COLORS: [u32; 15] = [
    0x00e3_0000,
    0x00e3_b600,
    0x00f6_ff00,
    0x0000_e304,
    0x0000_dbe3,
    0x003b_2fe0,
    0x007d_00e3,
    0x00d9_00c4,
    0x0000_0000,
    0x00ff_ffff,
    0x0046_484d,
    0x0099_ff00,
    0x0000_b3ff,
    0x0000_8dff,
    0x00ff_00bb,
];
const CRUSH_OTHER: u32 = 0xffff_00bb;
/// AIR arrow width factor by note width 0 to 16 (`DAT_140348df0`).
const AIR_SCALE: [f32; 17] =
    [0.0, 0.4, 0.5, 0.63, 0.69, 0.7, 0.7, 0.73, 0.75, 0.765, 0.78, 0.795, 0.81, 0.825, 0.84, 0.855, 0.87];
/// Half the width of a center line and the inset of a body's edges (exporter field `+0x20`).
const INSET: f32 = 1.0;
/// Width of an AIR-HOLD bar (`+0x1c`).
const AIR_HOLD_WIDTH: f32 = 2.0;
/// Size of a note sprite in `note_icons.png`.
const SPRITE: (f32, f32) = (10.0, 4.0);
/// Source x and size of the bar number digits.
const DIGIT_X: f32 = 16.0;
const DIGIT_SIZE: i32 = 5;
/// Horizontal advance of a bar number digit.
const DIGIT_ADVANCE: i32 = 6;

/// Pre-bucketed per-column note references + once-per-note cached slide paths, preserving exact layer draw order.
pub(crate) struct ChartIndex<'a> {
    buckets: Vec<ColumnBucket<'a>>,
    slide_paths: Vec<Vec<PathPoint>>,
}

#[derive(Default)]
struct ColumnBucket<'a> {
    /// `(slide_path_idx_or_max, head)` for Hold/Slide ground bodies.
    ground_long: Vec<(usize, &'a Note)>,
    air_holds: Vec<&'a Note>,
    /// `(slide_path_idx, head)` for AirSlide bodies.
    air_slides: Vec<(usize, &'a Note)>,
    /// `(slide_path_idx, head)` for AirCrush bodies.
    air_crushes: Vec<(usize, &'a Note)>,
    air_arrows: Vec<&'a Note>,
    /// Hold/Slide Begin heads with width in `1..=16`.
    long_heads: Vec<&'a Note>,
    /// Short notes (Tap/ExTap/Flick/Damage) with width in `1..=16`.
    short_notes: Vec<&'a Note>,
    /// AirHold/AirSlide Step & End sprites touching this column.
    air_node_sprites: Vec<&'a Note>,
    crush_heads: Vec<&'a Note>,
}

/// Reusable scratch buffers shared across all columns in one [`crate::render`] call.
#[derive(Default)]
pub(crate) struct DrawScratch {
    left: Vec<(f32, f32)>,
    right: Vec<(f32, f32)>,
    plus: Vec<(f32, f32)>,
    minus: Vec<(f32, f32)>,
    poly: Vec<(f32, f32)>,
    centers: Vec<(f32, f32)>,
    long_by_width: [Vec<usize>; 17],
    short_by_width: [Vec<usize>; 17],
}

impl<'a> ChartIndex<'a> {
    /// Pre-buckets all notes into the columns they touch and caches slide paths once per curved/long note.
    pub fn new(notes: &'a [Note], columns: &[Column], extended: bool) -> Self {
        let margin = note_margin();
        let mut buckets: Vec<ColumnBucket<'a>> = (0..columns.len()).map(|_| ColumnBucket::default()).collect();
        let mut slide_paths: Vec<Vec<PathPoint>> = Vec::new();

        // Collect column [low, high] spans for non-empty columns (`col.end > col.start`); monotonically ordered.
        let col_spans: Vec<(i32, i32)> = columns.iter().map(|c| (c.start - margin, c.end + margin)).collect();
        let span_cols = |t0: i32, t1: i32| -> std::ops::Range<usize> {
            let first = col_spans.partition_point(|&(_, high)| high < t0);
            let mut end = first;
            while end < col_spans.len() && col_spans[end].0 <= t1 {
                end += 1;
            }
            first..end
        };
        let note_end = |n: &Note| n.children.last().map_or(n.tick.0, |c| c.tick.0);

        for head in notes {
            let t0 = head.tick.0;
            let t1 = note_end(head);
            if matches!(head.kind, NoteKind::Hold | NoteKind::Slide) {
                let cols = span_cols(t0, t1);
                if !cols.is_empty() {
                    let path_idx = if head.kind == NoteKind::Slide {
                        let idx = slide_paths.len();
                        slide_paths.push(slide_path(head, extended));
                        idx
                    } else {
                        usize::MAX
                    };
                    let is_begin_w = head.long_attr == LongAttr::Begin && (1..=16).contains(&head.width);
                    for c in cols {
                        if columns[c].end != columns[c].start {
                            buckets[c].ground_long.push((path_idx, head));
                            if is_begin_w {
                                buckets[c].long_heads.push(head);
                            }
                        }
                    }
                }
            } else if matches!(head.kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage)
                && (1..=16).contains(&head.width)
            {
                for c in span_cols(t0, t0) {
                    if columns[c].end != columns[c].start {
                        buckets[c].short_notes.push(head);
                    }
                }
            } else if head.kind == NoteKind::AirCrush && head.long_attr == LongAttr::Begin {
                let cols = span_cols(t0, t1);
                if !cols.is_empty() {
                    let path_idx = (head.variation != CRUSH_COLOUR_NONE).then(|| {
                        let idx = slide_paths.len();
                        slide_paths.push(slide_path(head, extended));
                        idx
                    });
                    for c in cols {
                        if columns[c].end != columns[c].start {
                            if let Some(pidx) = path_idx {
                                buckets[c].air_crushes.push((pidx, head));
                            }
                            if head.crush_interval != 0 {
                                buckets[c].crush_heads.push(head);
                            }
                        }
                    }
                }
            }
        }

        // Recursive walks matching the original exact pre-order traversal for AirHold, AirSlide, Air arrows, Air nodes.
        Self::collect_air_holds(notes, columns, &col_spans, &mut buckets);
        Self::collect_air_slides(notes, columns, &col_spans, extended, &mut slide_paths, &mut buckets);
        Self::collect_air_arrows(notes, columns, &col_spans, &mut buckets);
        Self::collect_air_nodes(notes, columns, &col_spans, &mut buckets);

        Self { buckets, slide_paths }
    }

    fn cols_for_span(col_spans: &[(i32, i32)], t0: i32, t1: i32) -> std::ops::Range<usize> {
        let first = col_spans.partition_point(|&(_, high)| high < t0);
        let mut end = first;
        while end < col_spans.len() && col_spans[end].0 <= t1 {
            end += 1;
        }
        first..end
    }

    fn collect_air_holds(
        notes: &'a [Note],
        columns: &[Column],
        col_spans: &[(i32, i32)],
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if note.kind == NoteKind::AirHold && note.long_attr == LongAttr::Begin {
                let t1 = note.children.last().map_or(note.tick.0, |c| c.tick.0);
                for c in Self::cols_for_span(col_spans, note.tick.0, t1) {
                    if columns[c].end != columns[c].start {
                        buckets[c].air_holds.push(note);
                    }
                }
            } else {
                Self::collect_air_holds(&note.children, columns, col_spans, buckets);
            }
        }
    }

    fn collect_air_slides(
        notes: &'a [Note],
        columns: &[Column],
        col_spans: &[(i32, i32)],
        extended: bool,
        slide_paths: &mut Vec<Vec<PathPoint>>,
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if note.kind == NoteKind::AirSlide && note.long_attr == LongAttr::Begin {
                let t1 = note.children.last().map_or(note.tick.0, |c| c.tick.0);
                let cols = Self::cols_for_span(col_spans, note.tick.0, t1);
                if !cols.is_empty() {
                    let idx = slide_paths.len();
                    slide_paths.push(slide_path(note, extended));
                    for c in cols {
                        if columns[c].end != columns[c].start {
                            buckets[c].air_slides.push((idx, note));
                        }
                    }
                }
            } else {
                Self::collect_air_slides(&note.children, columns, col_spans, extended, slide_paths, buckets);
            }
        }
    }

    fn collect_air_arrows(
        notes: &'a [Note],
        columns: &[Column],
        col_spans: &[(i32, i32)],
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if note.kind == NoteKind::Air {
                for c in Self::cols_for_span(col_spans, note.tick.0, note.tick.0) {
                    if columns[c].end != columns[c].start {
                        buckets[c].air_arrows.push(note);
                    }
                }
            }
            Self::collect_air_arrows(&note.children, columns, col_spans, buckets);
        }
    }

    fn collect_air_nodes(
        notes: &'a [Note],
        columns: &[Column],
        col_spans: &[(i32, i32)],
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide) && note.long_attr == LongAttr::Begin {
                for child in &note.children {
                    if matches!(child.long_attr, LongAttr::Step | LongAttr::End) {
                        for c in Self::cols_for_span(col_spans, child.tick.0, child.tick.0) {
                            if columns[c].end != columns[c].start {
                                buckets[c].air_node_sprites.push(child);
                            }
                        }
                    }
                }
            } else {
                Self::collect_air_nodes(&note.children, columns, col_spans, buckets);
            }
        }
    }
}

/// The geometry of the column being drawn (`ChuniChartBitmapExporterContext`).
struct Frame {
    /// Left and right edges of the 16-lane field.
    left: i32,
    right: i32,
    bottom: i32,
    top: i32,
    /// Vertical offset for the optional music info header (`0` or `HEADER_HEIGHT`).
    y_offset: i32,
    start: i32,
    end: i32,
    /// Notes are drawn if they touch `low..=high`.
    low: i32,
    high: i32,
}

impl Frame {
    /// Row of a tick, interpolated between the bottom and top in the original's precision.
    fn row(&self, tick: i32) -> f64 {
        let f = f64::from((tick as f32 - self.start as f32) / (self.end as f32 - self.start as f32));
        ((1.0 - f) * f64::from(self.bottom) + f64::from(self.top) * f) + f64::from(self.y_offset)
    }

    /// Row of a bar or beat line. The reference images match a double division here, not the
    /// float division the decompiler shows: `1/7` of a column lands on row 972, not 971.
    fn line_row(&self, tick: i32) -> i32 {
        let f = f64::from(tick - self.start) / f64::from(self.end - self.start);
        ((1.0 - f) * f64::from(self.bottom) + f64::from(self.top) * f) as i32 + self.y_offset
    }

    /// X of a position in lanes, `lerp(left, right, lanes / 16)`.
    fn lane_x(&self, lanes: f32) -> f64 {
        let p = f64::from((f64::from(lanes) * (1.0 / 16.0)) as f32);
        (1.0 - p) * f64::from(self.left) + f64::from(self.right) * p
    }

    /// X of a path position, which is in units of the field width.
    fn path_x(&self, fraction: f32) -> f32 {
        fraction * (self.right - self.left) as f32 + self.left as f32
    }

    fn touches(&self, tick: i32) -> bool {
        self.low <= tick && tick <= self.high
    }
}

/// Draws a column's lines, bar numbers and notes.
#[expect(clippy::too_many_arguments, reason = "internal column renderer receiving shared index and scratch buffers")]
pub(crate) fn draw_column(
    canvas: &mut Canvas,
    icons: &Pixmap,
    index: &ChartIndex<'_>,
    col_idx: usize,
    column: &Column,
    y_offset: i32,
    extended: bool,
    scratch: &mut DrawScratch,
) {
    let (left, right) = column.field(extended);
    let (bottom, top) = (Column::bottom(), column.top());
    for k in 0..=8 {
        let x = left + FIELD_WIDTH / 8 * k;
        canvas.line((x, top - MARGIN + y_offset), (x, bottom + MARGIN + y_offset), LANE_LINE);
    }
    let frame = Frame {
        left,
        right,
        bottom,
        top,
        y_offset,
        start: column.start,
        end: column.end,
        low: column.start - note_margin(),
        high: column.end + note_margin(),
    };
    if let Some(first) = column.bars.first() {
        canvas.line((left, bottom + y_offset), (right, bottom + y_offset), BAR_LINE);
        bar_number(canvas, icons, &frame, bottom + y_offset, first.index);
        for bar in &column.bars {
            let end = bar.start + bar.ticks;
            let mut beat = bar.start + bar.ticks / bar.numerator;
            while beat < end {
                let y = frame.line_row(beat);
                canvas.line((left, y), (right, y), LANE_LINE);
                beat += bar.ticks / bar.numerator;
            }
            let y = frame.line_row(end);
            canvas.line((left, y), (right, y), BAR_LINE);
            bar_number(canvas, icons, &frame, y, bar.index + 1);
        }
    }
    if column.end == column.start {
        // Every row would be NaN; the original's note calls draw nothing visible.
        return;
    }
    let reach = if extended { FIELD_WIDTH } else { FIELD_WIDTH / 16 };
    canvas.set_clip(Some(Area {
        x0: left - reach,
        y0: top - MARGIN + y_offset,
        x1: right + 1 + reach,
        y1: bottom + MARGIN + 1 + y_offset,
    }));
    Notes { canvas, icons, frame: &frame, slide_paths: &index.slide_paths, scratch }.draw(&index.buckets[col_idx]);
    canvas.set_clip(None);
}

/// Ticks around a column whose notes are still drawn: the margin in rows, as ticks of a
/// full column (`local_188`).
fn note_margin() -> i32 {
    use crate::layout::{BAR_HEIGHT, BARS_PER_COLUMN};
    (COLUMN_TICKS as f32 / BAR_HEIGHT as f32 * BARS_PER_COLUMN as f32 * MARGIN as f32) as i32
}

/// `FUN_140051b20`: `%03d` of `number + 1`, right-aligned 3 pixels left of the field.
fn bar_number(canvas: &mut Canvas, icons: &Pixmap, frame: &Frame, y: i32, index: i32) {
    let mut n = (index + 1).max(0) as u32;
    let mut buf = [b'0'; 12];
    let mut pos = buf.len();
    loop {
        pos -= 1;
        buf[pos] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 && buf.len() - pos >= 3 {
            break;
        }
    }
    let digits = &buf[pos..];
    let mut x = frame.left - DIGIT_ADVANCE * digits.len() as i32 - 3;
    for &digit in digits {
        let source_y = f32::from(digit - b'0') * DIGIT_SIZE as f32;
        let size = DIGIT_SIZE as f32;
        canvas.image(icons, (x, y - 6, DIGIT_SIZE, DIGIT_SIZE), (DIGIT_X, source_y, size, size));
        x += DIGIT_ADVANCE;
    }
}

struct Notes<'a> {
    canvas: &'a mut Canvas,
    icons: &'a Pixmap,
    frame: &'a Frame,
    slide_paths: &'a [Vec<PathPoint>],
    scratch: &'a mut DrawScratch,
}

impl Notes<'_> {
    /// `FUN_140051d00`: the layers from the bottom.
    fn draw(&mut self, bucket: &ColumnBucket<'_>) {
        for &(path_idx, head) in &bucket.ground_long {
            self.ground_body(head, path_idx);
        }
        for &note in &bucket.air_holds {
            self.air_hold_body(note);
        }
        for &(path_idx, _) in &bucket.air_slides {
            self.air_slide_body(path_idx);
        }
        for &(path_idx, head) in &bucket.air_crushes {
            self.air_crush_body(head, path_idx);
        }
        for &note in &bucket.air_arrows {
            self.air_arrow(note);
        }

        // Bucket this column's long heads and short notes by width 1..=16 once (O(K) instead of O(16 * N)).
        for w in 1..=16 {
            self.scratch.long_by_width[w].clear();
            self.scratch.short_by_width[w].clear();
        }
        for (i, &head) in bucket.long_heads.iter().enumerate() {
            self.scratch.long_by_width[head.width as usize].push(i);
        }
        for (i, &note) in bucket.short_notes.iter().enumerate() {
            self.scratch.short_by_width[note.width as usize].push(i);
        }

        for width in (1..=16).rev() {
            let count = self.scratch.long_by_width[width].len();
            for j in 0..count {
                let head = bucket.long_heads[self.scratch.long_by_width[width][j]];
                for child in &head.children {
                    if self.frame.touches(child.tick.0) && matches!(child.long_attr, LongAttr::Step | LongAttr::End) {
                        // An AIR on the node replaces the node's sprite with its first child's.
                        let air = child.children.iter().any(|c| c.kind == NoteKind::Air);
                        self.sprite(if air { &child.children[0] } else { child });
                    }
                }
                self.sprite(head);
            }
        }
        for width in (1..=16).rev() {
            let count = self.scratch.short_by_width[width].len();
            for j in 0..count {
                let note = bucket.short_notes[self.scratch.short_by_width[width][j]];
                self.sprite(note);
            }
        }
        for &child in &bucket.air_node_sprites {
            self.sprite(child);
        }
        for &head in &bucket.crush_heads {
            self.crush_points(head);
        }
    }

    /// `FUN_140053ec0` for a note at its own place.
    fn sprite(&mut self, note: &Note) {
        self.sprite_at(note, note.x as f32, (note.x + note.width) as f32, note.tick.0);
    }

    /// `FUN_140053ec0`: the note's sprite in five pieces between its edges.
    #[expect(clippy::many_single_char_names, reason = "the names are those of docs/chart-image.md")]
    fn sprite_at(&mut self, note: &Note, x: f32, right: f32, tick: i32) {
        let begin = note.long_attr == LongAttr::Begin;
        let source_y = match note.kind {
            NoteKind::Tap => 0.0,
            NoteKind::ExTap => 4.0,
            NoteKind::Slide => {
                if begin {
                    8.0
                } else {
                    12.0
                }
            }
            NoteKind::Hold => {
                if begin {
                    16.0
                } else {
                    20.0
                }
            }
            NoteKind::AirHold | NoteKind::AirSlide => 24.0,
            NoteKind::AirCrush => {
                if begin {
                    32.0
                } else {
                    28.0
                }
            }
            NoteKind::Flick => 36.0,
            NoteKind::Damage => 40.0,
            NoteKind::Air => 44.0,
            NoteKind::Click | NoteKind::Reserved12 | NoteKind::Reserved13 => return,
        };
        let x0 = (self.frame.lane_x(x) as f32).floor() as i32 + 1;
        let x1 = (self.frame.lane_x(right) as f32).ceil() as i32;
        let d = f64::from(x1 - x0) * 0.125;
        let (a, b) = (d.floor() as i32 + x0, x1 - d.ceil() as i32);
        let y = self.frame.row(tick).round() as i32 - 2;
        let h = SPRITE.1 as i32;
        for (dx, dw, sx, sw) in [
            (x0, 2, 0.0, 2.0),
            (x0 + 2, a - x0, 2.0, 0.5),
            (a + 2, b - a - 3, 3.0, 3.0),
            (b - 1, x1 - b - 1, 7.0, 0.5),
            (x1 - 2, 2, 8.0, 2.0),
        ] {
            self.canvas.image(self.icons, (dx, y, dw, h), (sx, source_y, sw, SPRITE.1));
        }
    }

    /// `FUN_140054450`: a HOLD's or SLIDE's body.
    fn ground_body(&mut self, head: &Note, path_idx: usize) {
        if head.kind == NoteKind::Hold {
            let x0 = (self.frame.lane_x(head.x as f32) as f32).floor() + 1.0;
            let x1 = (self.frame.lane_x((head.x + head.width) as f32) as f32).ceil();
            let begin = self.frame.row(head.tick.0).round() as i32;
            let last = head.children.last().map_or(head.tick.0, |c| c.tick.0);
            let end = self.frame.row(last).round() as i32;
            let length = begin - end;
            let width = (x1 - 1.0) as i32 - x0 as i32;
            let fill = Fill::Gradient { colors: HOLD_GRADIENT, from: begin as f32, to: (begin + length) as f32 };
            if length != 0 {
                self.canvas.fill_rect(((x0 as i32) as f32, end as f32, width as f32, length as f32), &fill, true);
            }
            return;
        }
        let path = &self.slide_paths[path_idx];
        let Some(first) = path.first() else { return };
        let frame = self.frame;
        let zero_row = frame.row(0) as f32;
        let mut piece_row = frame.row(first.tick.0) as f32;
        self.scratch.left.clear();
        self.scratch.right.clear();
        self.scratch.plus.clear();
        self.scratch.minus.clear();
        for pair in path.windows(2) {
            let (previous, current) = (&pair[0], &pair[1]);
            push_edges(
                frame,
                previous,
                frame.row(previous.tick.0) as f32,
                [&mut self.scratch.left, &mut self.scratch.right, &mut self.scratch.plus, &mut self.scratch.minus],
            );
            if !current.step {
                continue;
            }
            let current_row = frame.row(current.tick.0) as f32;
            push_edges(
                frame,
                current,
                current_row,
                [&mut self.scratch.left, &mut self.scratch.right, &mut self.scratch.plus, &mut self.scratch.minus],
            );
            // The original spans the gradient from the row of tick 0 (it reads a zero field as
            // a tick), so its period is the piece's start row less that row.
            let length = piece_row - zero_row;
            if length != 0.0 {
                let fill = Fill::Gradient { colors: SLIDE_GRADIENT, from: zero_row, to: zero_row + length };
                fill_outline(&self.scratch.right, &self.scratch.left, &mut self.scratch.poly);
                self.canvas.fill_polygon(&self.scratch.poly, &fill, true);
            }
            if head.variation != CRUSH_COLOUR_NONE {
                fill_outline(&self.scratch.minus, &self.scratch.plus, &mut self.scratch.poly);
                self.canvas.fill_polygon(&self.scratch.poly, &Fill::Solid(SLIDE_CENTER), true);
            }
            self.scratch.left.clear();
            self.scratch.right.clear();
            self.scratch.plus.clear();
            self.scratch.minus.clear();
            piece_row = current_row;
        }
    }

    /// `FUN_140052f00`: one AIR-HOLD bar.
    fn air_hold_body(&mut self, note: &Note) {
        let center = f64::from((f64::from(note.width) * 0.5 + f64::from(note.x)) as f32 * (1.0 / 16.0));
        let center = (f64::from(self.frame.left) * (1.0 - center) + f64::from(self.frame.right) * center) as f32;
        let begin = self.frame.row(note.tick.0).round() as i32;
        let last = note.children.last().map_or(note.tick.0, |c| c.tick.0);
        let end = self.frame.row(last).round() as i32;
        let x = (center.floor() as i32 - INSET as i32) as f32;
        self.canvas.fill_rect((x, end as f32, AIR_HOLD_WIDTH, (begin - end) as f32), &Fill::Solid(AIR_CENTER), false);
    }

    /// `FUN_1400531b0`: one AIR-SLIDE body and center line.
    fn air_slide_body(&mut self, path_idx: usize) {
        let path = &self.slide_paths[path_idx];
        let frame = self.frame;
        self.scratch.left.clear();
        self.scratch.right.clear();
        self.scratch.plus.clear();
        self.scratch.minus.clear();
        for point in path {
            push_edges(
                frame,
                point,
                frame.row(point.tick.0) as f32,
                [&mut self.scratch.left, &mut self.scratch.right, &mut self.scratch.plus, &mut self.scratch.minus],
            );
        }
        fill_outline(&self.scratch.right, &self.scratch.left, &mut self.scratch.poly);
        self.canvas.fill_polygon(&self.scratch.poly, &Fill::Solid(AIR_SLIDE_BODY), true);
        fill_outline(&self.scratch.minus, &self.scratch.plus, &mut self.scratch.poly);
        self.canvas.fill_polygon(&self.scratch.poly, &Fill::Solid(AIR_CENTER), true);
    }

    /// `FUN_140053790`: an AIR-CRUSH's line in its color.
    fn air_crush_body(&mut self, head: &Note, path_idx: usize) {
        let color = match head.variation {
            v @ 1..=15 => 0xff00_0000 | CRUSH_COLORS[usize::from(v) - 1],
            _ => CRUSH_OTHER,
        };
        let path = &self.slide_paths[path_idx];
        self.scratch.centers.clear();
        for p in path {
            self.scratch
                .centers
                .push((self.frame.path_x((p.right - p.left) * 0.5 + p.left), self.frame.row(p.tick.0) as f32));
        }
        if head.ex_attr == ExAttr::AxisY {
            self.canvas.stroke(&self.scratch.centers, false, color, true);
            return;
        }
        self.scratch.left.clear();
        self.scratch.right.clear();
        if head.ex_attr == ExAttr::AxisZ {
            for &(x, y) in &self.scratch.centers {
                self.scratch.left.push((x, y + INSET));
                self.scratch.right.push((x, y - INSET));
            }
        } else {
            for &(x, y) in &self.scratch.centers {
                self.scratch.left.push((x + INSET, y));
                self.scratch.right.push((x - INSET, y));
            }
        }
        fill_outline(&self.scratch.right, &self.scratch.left, &mut self.scratch.poly);
        self.canvas.fill_polygon(&self.scratch.poly, &Fill::Solid(color), true);
    }

    #[expect(clippy::many_single_char_names, reason = "the names are those of docs/chart-image.md")]
    fn air_arrow(&mut self, note: &Note) {
        let frame = self.frame;
        let mut row = frame.row(note.tick.0).round() as i32;
        let center = f64::from((note.x as f32 + note.width as f32 * 0.5) * (1.0 / 16.0));
        let cx = ((1.0 - center) * f64::from(frame.left) + f64::from(frame.right) * center) as i32;
        let scale = AIR_SCALE[note.width.clamp(0, 16) as usize];
        let mut width = (((frame.right - frame.left) * note.width) as f32 * (1.0 / 16.0) * scale) as i32;
        let arrow = matches!(
            note.direction,
            Direction::Up | Direction::Down | Direction::UpLeft | Direction::UpRight | Direction::DownLeft | Direction::DownRight
        );
        if note.width == 1 && arrow {
            width += 3;
            row -= 3;
        }
        let (x0, x1) = ((cx - width / 2) as f32, (cx + width / 2) as f32);
        let (cxf, r) = (cx as f32, row as f32);
        let lean = |sign: i32| ((sign as f32) * (note.width as f32 * 1.5).min((width / 8) as f32)) as i32;
        let points: [(f32, f32); 6] = match note.direction {
            Direction::Up => [(x0, r - 4.0), (x0, r - 16.0), (cxf, r - 21.0), (x1, r - 16.0), (x1, r - 4.0), (cxf, r - 9.0)],
            Direction::Down => {
                [(x0, r - 21.0), (x0, r - 9.0), (cxf, r - 4.0), (x1, r - 9.0), (x1, r - 21.0), (cxf, r - 16.0)]
            }
            Direction::UpLeft | Direction::UpRight => {
                let s = if note.direction == Direction::UpLeft { -1 } else { 1 };
                let k = (9 * s) as f32 / 34.0;
                let d = lean(s);
                [
                    (x0, r - 4.0),
                    (k * 24.0 + x0, r - 16.0),
                    ((9 * s + d + cx) as f32, r - 21.0),
                    (k * 24.0 + x1, r - 16.0),
                    (x1, r - 4.0),
                    (k * 10.0 + (cx + d) as f32, r - 9.0),
                ]
            }
            Direction::DownLeft | Direction::DownRight => {
                let (s, t) = if note.direction == Direction::DownLeft { (9, -1) } else { (-9, 1) };
                let k = s as f32 / 34.0;
                let d = lean(t);
                [
                    ((s + cx - width / 2) as f32, r - 21.0),
                    (k * 10.0 + x0, r - 9.0),
                    ((cx + d) as f32, r - 4.0),
                    (k * 10.0 + x1, r - 9.0),
                    ((s + cx + width / 2) as f32, r - 21.0),
                    (k * 24.0 + (cx + d) as f32, r - 16.0),
                ]
            }
            _ => return,
        };
        let down = matches!(note.direction, Direction::Down | Direction::DownLeft | Direction::DownRight);
        let color = if down == (note.ex_attr == ExAttr::Invert) { AIR_UP } else { AIR_DOWN };
        self.canvas.stroke(&points, true, AIR_OUTLINE, false);
        self.canvas.fill_polygon(&points, &Fill::Solid(color), false);
    }

    /// The AIR-CRUSH judgment points of `FUN_140051d00`: the head, then every `interval`
    /// ticks along the nodes, each with the last node's sprite.
    fn crush_points(&mut self, head: &Note) {
        let interval = head.crush_interval;
        self.sprite_at(head, head.x as f32, (head.x + head.width) as f32, head.tick.0);
        // The original loops forever on a negative interval.
        if interval == CRUSH_HEAD_ONLY || interval < 0 {
            return;
        }
        let Some(last) = head.children.last() else { return };
        let mut tick = head.tick.0 + interval;
        let mut previous = head;
        for node in &head.children {
            while tick <= node.tick.0 {
                let f = f64::from((tick as f32 - previous.tick.0 as f32) / (node.tick.0 as f32 - previous.tick.0 as f32));
                let lerp = |a: i32, b: i32| (f64::from(b) * f + f64::from(a) * (1.0 - f)) as f32;
                let x = lerp(previous.x, node.x);
                let right = lerp(previous.x + previous.width, node.x + node.width);
                self.sprite_at(last, x, right, tick);
                tick += interval;
            }
            previous = node;
        }
    }
}

/// The inset edges and the center line's sides of a path point at a row.
fn push_edges(frame: &Frame, point: &PathPoint, row: f32, [left, right, plus, minus]: [&mut Vec<(f32, f32)>; 4]) {
    let center = frame.path_x((point.right - point.left) * 0.5 + point.left);
    left.push((frame.path_x(point.left) + INSET, row));
    right.push((frame.path_x(point.right) - INSET, row));
    plus.push((center + INSET, row));
    minus.push((center - INSET, row));
}

/// A closed outline written into `out`: one side forward and the other back (`FUN_140055c80`).
fn fill_outline(forward: &[(f32, f32)], back: &[(f32, f32)], out: &mut Vec<(f32, f32)>) {
    out.clear();
    out.reserve(forward.len() + back.len());
    out.extend_from_slice(forward);
    out.extend(back.iter().rev().copied());
}
