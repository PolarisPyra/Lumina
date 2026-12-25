//! Drawing one column: lines, bar numbers and the note layers (`FUN_140051b20` to
//! `FUN_140054450`). `docs/chart-image.md` describes each layer.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{
    CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Direction, ExAttribute, LongAttribute, Note, NoteKind, PathPoint, slide_path,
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
/// Digits a bar number has at least (`%03d`), and the room for its digits.
const BAR_NUMBER_DIGITS: usize = 3;
const BAR_NUMBER_CAPACITY: usize = 12;
/// Space between a bar number and the field, and from its top row down to its line.
const BAR_NUMBER_GAP: i32 = 3;
const BAR_NUMBER_RISE: i32 = 6;
/// Spaces between the lane lines of the field.
const LANE_LINE_SPACES: i32 = 8;
/// Alpha byte of an opaque `0xAARRGGBB` color.
const OPAQUE: u32 = 0xff00_0000;
/// Widest note drawn, in lanes; notes are drawn by width, from this one down to 1.
const WIDEST_NOTE: i32 = 16;
const WIDEST_BUCKET: usize = 16;
/// One bucket per note width from 0.
const WIDTH_BUCKETS: usize = 17;

/// Lanes of the field, in the types the original's expressions use.
mod field_lanes {
    pub const WHOLE: i32 = 16;
    pub const SINGLE: f32 = 16.0;
    pub const DOUBLE: f64 = 16.0;
}

/// First row of each note's sprite in `note_icons.png`.
mod sprite_row {
    pub const TAP: f32 = 0.0;
    pub const EX_TAP: f32 = 4.0;
    pub const SLIDE_HEAD: f32 = 8.0;
    pub const SLIDE_NODE: f32 = 12.0;
    pub const HOLD_HEAD: f32 = 16.0;
    pub const HOLD_NODE: f32 = 20.0;
    pub const AIR_NODE: f32 = 24.0;
    pub const AIR_CRUSH_NODE: f32 = 28.0;
    pub const AIR_CRUSH_HEAD: f32 = 32.0;
    pub const FLICK: f32 = 36.0;
    pub const DAMAGE: f32 = 40.0;
    pub const AIR: f32 = 44.0;
}

/// The five pieces a note sprite is drawn in (`docs/chart-image.md`, Sprites).
mod sprite_piece {
    /// Width of a cap in the image.
    pub const CAP: i32 = 2;
    /// What the middle piece is narrower than the space between the inner ends of the edges.
    pub const MIDDLE_INSET: i32 = 3;
    /// Share of the note's width where an edge ends and the middle begins.
    pub const EDGE_SHARE: f64 = 0.125;
    /// Rows from the sprite's top to the note's row.
    pub const RISE: i32 = 2;
    /// Left ends and widths in the sprite sheet.
    pub const LEFT_CAP_SOURCE: f32 = 0.0;
    pub const LEFT_EDGE_SOURCE: f32 = 2.0;
    pub const MIDDLE_SOURCE: f32 = 3.0;
    pub const RIGHT_EDGE_SOURCE: f32 = 7.0;
    pub const RIGHT_CAP_SOURCE: f32 = 8.0;
    pub const CAP_SOURCE_WIDTH: f32 = 2.0;
    pub const EDGE_SOURCE_WIDTH: f32 = 0.5;
    pub const MIDDLE_SOURCE_WIDTH: f32 = 3.0;
}

/// The hexagon of an AIR arrow (`docs/chart-image.md`, AIR arrows).
mod air_arrow {
    /// Pixels a one lane wide AIR is wider and higher than its width gives.
    pub const NARROW_WIDENING: i32 = 3;
    pub const NARROW_RISE: i32 = 3;
    /// The rows of the points, in pixels above the note's row.
    pub const LOWEST: f32 = 4.0;
    pub const LOWER: f32 = 9.0;
    pub const UPPER: f32 = 16.0;
    pub const HIGHEST: f32 = 21.0;
    /// A diagonal arrow's far end is shifted sideways by this many pixels.
    pub const SHIFT: i32 = 9;
    /// The points between are shifted by `SHORT_SHARE` or `LONG_SHARE` parts of the
    /// `SHIFT_PARTS` parts of the shift.
    pub const SHIFT_PARTS: f32 = 34.0;
    pub const SHORT_SHARE: f32 = 10.0;
    pub const LONG_SHARE: f32 = 24.0;
    /// The middle points lean by the smaller of pixels per lane of width and a part of the
    /// arrow's width.
    pub const LEAN_PER_LANE: f32 = 1.5;
    pub const LEAN_WIDTH_DIVISOR: i32 = 8;
}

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
    polygon: Vec<(f32, f32)>,
    centers: Vec<(f32, f32)>,
    long_by_width: [Vec<usize>; WIDTH_BUCKETS],
    short_by_width: [Vec<usize>; WIDTH_BUCKETS],
}

impl<'a> ChartIndex<'a> {
    /// Pre-buckets all notes into the columns they touch and caches slide paths once per curved/long note.
    pub fn new(notes: &'a [Note], columns: &[Column], extended: bool) -> Self {
        let margin = note_margin();
        let mut buckets: Vec<ColumnBucket<'a>> = (0..columns.len()).map(|_| ColumnBucket::default()).collect();
        let mut slide_paths: Vec<Vec<PathPoint>> = Vec::new();

        // Collect column [low, high] spans for non-empty columns (`col.end > col.start`); monotonically ordered.
        let column_spans: Vec<(i32, i32)> = columns.iter().map(|c| (c.start - margin, c.end + margin)).collect();
        let span_columns = |t0: i32, t1: i32| -> std::ops::Range<usize> {
            let first = column_spans.partition_point(|&(_, high)| high < t0);
            let mut end = first;
            while end < column_spans.len() && column_spans[end].0 <= t1 {
                end += 1;
            }
            first..end
        };
        let note_end = |n: &Note| n.children.last().map_or(n.tick.0, |c| c.tick.0);

        for head in notes {
            let t0 = head.tick.0;
            let t1 = note_end(head);
            if matches!(head.kind, NoteKind::Hold | NoteKind::Slide) {
                let note_columns = span_columns(t0, t1);
                if !note_columns.is_empty() {
                    let path_index = if head.kind == NoteKind::Slide {
                        let index = slide_paths.len();
                        slide_paths.push(slide_path(head, extended));
                        index
                    } else {
                        usize::MAX
                    };
                    let is_begin_w = head.long_attribute == LongAttribute::Begin && (1..=WIDEST_NOTE).contains(&head.width);
                    for c in note_columns {
                        if columns[c].end != columns[c].start {
                            buckets[c].ground_long.push((path_index, head));
                            if is_begin_w {
                                buckets[c].long_heads.push(head);
                            }
                        }
                    }
                }
            } else if matches!(head.kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage)
                && (1..=WIDEST_NOTE).contains(&head.width)
            {
                for c in span_columns(t0, t0) {
                    if columns[c].end != columns[c].start {
                        buckets[c].short_notes.push(head);
                    }
                }
            } else if head.kind == NoteKind::AirCrush && head.long_attribute == LongAttribute::Begin {
                let note_columns = span_columns(t0, t1);
                if !note_columns.is_empty() {
                    let path_index = (head.variation != CRUSH_COLOUR_NONE).then(|| {
                        let index = slide_paths.len();
                        slide_paths.push(slide_path(head, extended));
                        index
                    });
                    for c in note_columns {
                        if columns[c].end != columns[c].start {
                            if let Some(crush_path_index) = path_index {
                                buckets[c].air_crushes.push((crush_path_index, head));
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
        Self::collect_air_holds(notes, columns, &column_spans, &mut buckets);
        Self::collect_air_slides(notes, columns, &column_spans, extended, &mut slide_paths, &mut buckets);
        Self::collect_air_arrows(notes, columns, &column_spans, &mut buckets);
        Self::collect_air_nodes(notes, columns, &column_spans, &mut buckets);

        Self { buckets, slide_paths }
    }

    fn columns_for_span(column_spans: &[(i32, i32)], t0: i32, t1: i32) -> std::ops::Range<usize> {
        let first = column_spans.partition_point(|&(_, high)| high < t0);
        let mut end = first;
        while end < column_spans.len() && column_spans[end].0 <= t1 {
            end += 1;
        }
        first..end
    }

    fn collect_air_holds(
        notes: &'a [Note],
        columns: &[Column],
        column_spans: &[(i32, i32)],
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if note.kind == NoteKind::AirHold && note.long_attribute == LongAttribute::Begin {
                let t1 = note.children.last().map_or(note.tick.0, |c| c.tick.0);
                for c in Self::columns_for_span(column_spans, note.tick.0, t1) {
                    if columns[c].end != columns[c].start {
                        buckets[c].air_holds.push(note);
                    }
                }
            } else {
                Self::collect_air_holds(&note.children, columns, column_spans, buckets);
            }
        }
    }

    fn collect_air_slides(
        notes: &'a [Note],
        columns: &[Column],
        column_spans: &[(i32, i32)],
        extended: bool,
        slide_paths: &mut Vec<Vec<PathPoint>>,
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if note.kind == NoteKind::AirSlide && note.long_attribute == LongAttribute::Begin {
                let t1 = note.children.last().map_or(note.tick.0, |c| c.tick.0);
                let note_columns = Self::columns_for_span(column_spans, note.tick.0, t1);
                if !note_columns.is_empty() {
                    let index = slide_paths.len();
                    slide_paths.push(slide_path(note, extended));
                    for c in note_columns {
                        if columns[c].end != columns[c].start {
                            buckets[c].air_slides.push((index, note));
                        }
                    }
                }
            } else {
                Self::collect_air_slides(&note.children, columns, column_spans, extended, slide_paths, buckets);
            }
        }
    }

    fn collect_air_arrows(
        notes: &'a [Note],
        columns: &[Column],
        column_spans: &[(i32, i32)],
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if note.kind == NoteKind::Air {
                for c in Self::columns_for_span(column_spans, note.tick.0, note.tick.0) {
                    if columns[c].end != columns[c].start {
                        buckets[c].air_arrows.push(note);
                    }
                }
            }
            Self::collect_air_arrows(&note.children, columns, column_spans, buckets);
        }
    }

    fn collect_air_nodes(
        notes: &'a [Note],
        columns: &[Column],
        column_spans: &[(i32, i32)],
        buckets: &mut [ColumnBucket<'a>],
    ) {
        for note in notes {
            if matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide) && note.long_attribute == LongAttribute::Begin {
                for child in &note.children {
                    if matches!(child.long_attribute, LongAttribute::Step | LongAttribute::End) {
                        for c in Self::columns_for_span(column_spans, child.tick.0, child.tick.0) {
                            if columns[c].end != columns[c].start {
                                buckets[c].air_node_sprites.push(child);
                            }
                        }
                    }
                }
            } else {
                Self::collect_air_nodes(&note.children, columns, column_spans, buckets);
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
        let p = f64::from((f64::from(lanes) * (1.0 / field_lanes::DOUBLE)) as f32);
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
    column_index: usize,
    column: &Column,
    y_offset: i32,
    extended: bool,
    scratch: &mut DrawScratch,
) {
    let (left, right) = column.field(extended);
    let (bottom, top) = (Column::bottom(), column.top());
    for k in 0..=LANE_LINE_SPACES {
        let x = left + FIELD_WIDTH / LANE_LINE_SPACES * k;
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
    let reach = if extended { FIELD_WIDTH } else { FIELD_WIDTH / field_lanes::WHOLE };
    canvas.set_clip(Some(Area {
        x0: left - reach,
        y0: top - MARGIN + y_offset,
        x1: right + 1 + reach,
        y1: bottom + MARGIN + 1 + y_offset,
    }));
    Notes { canvas, icons, frame: &frame, slide_paths: &index.slide_paths, scratch }.draw(&index.buckets[column_index]);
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
    let mut buffer = [b'0'; BAR_NUMBER_CAPACITY];
    let mut position = buffer.len();
    loop {
        position -= 1;
        buffer[position] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 && buffer.len() - position >= BAR_NUMBER_DIGITS {
            break;
        }
    }
    let digits = &buffer[position..];
    let mut x = frame.left - DIGIT_ADVANCE * digits.len() as i32 - BAR_NUMBER_GAP;
    for &digit in digits {
        let source_y = f32::from(digit - b'0') * DIGIT_SIZE as f32;
        let size = DIGIT_SIZE as f32;
        canvas.image(icons, (x, y - BAR_NUMBER_RISE, DIGIT_SIZE, DIGIT_SIZE), (DIGIT_X, source_y, size, size));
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
        for &(path_index, head) in &bucket.ground_long {
            self.ground_body(head, path_index);
        }
        for &note in &bucket.air_holds {
            self.air_hold_body(note);
        }
        for &(path_index, _) in &bucket.air_slides {
            self.air_slide_body(path_index);
        }
        for &(path_index, head) in &bucket.air_crushes {
            self.air_crush_body(head, path_index);
        }
        for &note in &bucket.air_arrows {
            self.air_arrow(note);
        }

        // Bucket this column's long heads and short notes by width 1..=16 once (O(K) instead of O(16 * N)).
        for w in 1..=WIDEST_BUCKET {
            self.scratch.long_by_width[w].clear();
            self.scratch.short_by_width[w].clear();
        }
        for (i, &head) in bucket.long_heads.iter().enumerate() {
            self.scratch.long_by_width[head.width as usize].push(i);
        }
        for (i, &note) in bucket.short_notes.iter().enumerate() {
            self.scratch.short_by_width[note.width as usize].push(i);
        }

        for width in (1..=WIDEST_BUCKET).rev() {
            let count = self.scratch.long_by_width[width].len();
            for j in 0..count {
                let head = bucket.long_heads[self.scratch.long_by_width[width][j]];
                for child in &head.children {
                    if self.frame.touches(child.tick.0) && matches!(child.long_attribute, LongAttribute::Step | LongAttribute::End) {
                        // An AIR on the node replaces the node's sprite with its first child's.
                        let air = child.children.iter().any(|c| c.kind == NoteKind::Air);
                        self.sprite(if air { &child.children[0] } else { child });
                    }
                }
                self.sprite(head);
            }
        }
        for width in (1..=WIDEST_BUCKET).rev() {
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
        let begin = note.long_attribute == LongAttribute::Begin;
        let source_y = match note.kind {
            NoteKind::Tap => sprite_row::TAP,
            NoteKind::ExTap => sprite_row::EX_TAP,
            NoteKind::Slide => {
                if begin {
                    sprite_row::SLIDE_HEAD
                } else {
                    sprite_row::SLIDE_NODE
                }
            }
            NoteKind::Hold | NoteKind::HeavenHold => {
                if begin {
                    sprite_row::HOLD_HEAD
                } else {
                    sprite_row::HOLD_NODE
                }
            }
            NoteKind::AirHold | NoteKind::AirSlide => sprite_row::AIR_NODE,
            NoteKind::AirCrush | NoteKind::AirString => {
                if begin {
                    sprite_row::AIR_CRUSH_HEAD
                } else {
                    sprite_row::AIR_CRUSH_NODE
                }
            }
            NoteKind::Flick => sprite_row::FLICK,
            NoteKind::Damage => sprite_row::DAMAGE,
            NoteKind::Air => sprite_row::AIR,
            NoteKind::Click | NoteKind::Reserved12 | NoteKind::Reserved13 => return,
        };
        let x0 = (self.frame.lane_x(x) as f32).floor() as i32 + 1;
        let x1 = (self.frame.lane_x(right) as f32).ceil() as i32;
        let d = f64::from(x1 - x0) * sprite_piece::EDGE_SHARE;
        let (a, b) = (d.floor() as i32 + x0, x1 - d.ceil() as i32);
        let y = self.frame.row(tick).round() as i32 - sprite_piece::RISE;
        let h = SPRITE.1 as i32;
        for (delta_x, dw, sx, sw) in [
            (x0, sprite_piece::CAP, sprite_piece::LEFT_CAP_SOURCE, sprite_piece::CAP_SOURCE_WIDTH),
            (x0 + sprite_piece::CAP, a - x0, sprite_piece::LEFT_EDGE_SOURCE, sprite_piece::EDGE_SOURCE_WIDTH),
            (a + sprite_piece::CAP, b - a - sprite_piece::MIDDLE_INSET, sprite_piece::MIDDLE_SOURCE, sprite_piece::MIDDLE_SOURCE_WIDTH),
            (b - 1, x1 - b - 1, sprite_piece::RIGHT_EDGE_SOURCE, sprite_piece::EDGE_SOURCE_WIDTH),
            (x1 - sprite_piece::CAP, sprite_piece::CAP, sprite_piece::RIGHT_CAP_SOURCE, sprite_piece::CAP_SOURCE_WIDTH),
        ] {
            self.canvas.image(self.icons, (delta_x, y, dw, h), (sx, source_y, sw, SPRITE.1));
        }
    }

    /// `FUN_140054450`: a HOLD's or SLIDE's body.
    fn ground_body(&mut self, head: &Note, path_index: usize) {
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
                self.canvas.fill_rectangle(((x0 as i32) as f32, end as f32, width as f32, length as f32), &fill, true);
            }
            return;
        }
        let path = &self.slide_paths[path_index];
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
                fill_outline(&self.scratch.right, &self.scratch.left, &mut self.scratch.polygon);
                self.canvas.fill_polygon(&self.scratch.polygon, &fill, true);
            }
            if head.variation != CRUSH_COLOUR_NONE {
                fill_outline(&self.scratch.minus, &self.scratch.plus, &mut self.scratch.polygon);
                self.canvas.fill_polygon(&self.scratch.polygon, &Fill::Solid(SLIDE_CENTER), true);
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
        let center = f64::from((f64::from(note.width) * 0.5 + f64::from(note.x)) as f32 * (1.0 / field_lanes::SINGLE));
        let center = (f64::from(self.frame.left) * (1.0 - center) + f64::from(self.frame.right) * center) as f32;
        let begin = self.frame.row(note.tick.0).round() as i32;
        let last = note.children.last().map_or(note.tick.0, |c| c.tick.0);
        let end = self.frame.row(last).round() as i32;
        let x = (center.floor() as i32 - INSET as i32) as f32;
        self.canvas.fill_rectangle((x, end as f32, AIR_HOLD_WIDTH, (begin - end) as f32), &Fill::Solid(AIR_CENTER), false);
    }

    /// `FUN_1400531b0`: one AIR-SLIDE body and center line.
    fn air_slide_body(&mut self, path_index: usize) {
        let path = &self.slide_paths[path_index];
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
        fill_outline(&self.scratch.right, &self.scratch.left, &mut self.scratch.polygon);
        self.canvas.fill_polygon(&self.scratch.polygon, &Fill::Solid(AIR_SLIDE_BODY), true);
        fill_outline(&self.scratch.minus, &self.scratch.plus, &mut self.scratch.polygon);
        self.canvas.fill_polygon(&self.scratch.polygon, &Fill::Solid(AIR_CENTER), true);
    }

    /// `FUN_140053790`: an AIR-CRUSH's line in its color.
    fn air_crush_body(&mut self, head: &Note, path_index: usize) {
        let color = match head.variation {
            v @ 1..=15 => OPAQUE | CRUSH_COLORS[usize::from(v) - 1],
            _ => CRUSH_OTHER,
        };
        let path = &self.slide_paths[path_index];
        self.scratch.centers.clear();
        for p in path {
            self.scratch
                .centers
                .push((self.frame.path_x((p.right - p.left) * 0.5 + p.left), self.frame.row(p.tick.0) as f32));
        }
        if head.ex_attribute == ExAttribute::AxisY {
            self.canvas.stroke(&self.scratch.centers, false, color, true);
            return;
        }
        self.scratch.left.clear();
        self.scratch.right.clear();
        if head.ex_attribute == ExAttribute::AxisZ {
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
        fill_outline(&self.scratch.right, &self.scratch.left, &mut self.scratch.polygon);
        self.canvas.fill_polygon(&self.scratch.polygon, &Fill::Solid(color), true);
    }

    #[expect(clippy::many_single_char_names, reason = "the names are those of docs/chart-image.md")]
    fn air_arrow(&mut self, note: &Note) {
        let frame = self.frame;
        let mut row = frame.row(note.tick.0).round() as i32;
        let center = f64::from((note.x as f32 + note.width as f32 * 0.5) * (1.0 / field_lanes::SINGLE));
        let cx = ((1.0 - center) * f64::from(frame.left) + f64::from(frame.right) * center) as i32;
        let scale = AIR_SCALE[note.width.clamp(0, WIDEST_NOTE) as usize];
        let mut width = (((frame.right - frame.left) * note.width) as f32 * (1.0 / field_lanes::SINGLE) * scale) as i32;
        let arrow = matches!(
            note.direction,
            Direction::Up | Direction::Down | Direction::UpLeft | Direction::UpRight | Direction::DownLeft | Direction::DownRight
        );
        if note.width == 1 && arrow {
            width += air_arrow::NARROW_WIDENING;
            row -= air_arrow::NARROW_RISE;
        }
        let (x0, x1) = ((cx - width / 2) as f32, (cx + width / 2) as f32);
        let (center_x, r) = (cx as f32, row as f32);
        let lean = |sign: i32| ((sign as f32) * (note.width as f32 * air_arrow::LEAN_PER_LANE).min((width / air_arrow::LEAN_WIDTH_DIVISOR) as f32)) as i32;
        let points: [(f32, f32); 6] = match note.direction {
            Direction::Up => [(x0, r - air_arrow::LOWEST), (x0, r - air_arrow::UPPER), (center_x, r - air_arrow::HIGHEST), (x1, r - air_arrow::UPPER), (x1, r - air_arrow::LOWEST), (center_x, r - air_arrow::LOWER)],
            Direction::Down => {
                [(x0, r - air_arrow::HIGHEST), (x0, r - air_arrow::LOWER), (center_x, r - air_arrow::LOWEST), (x1, r - air_arrow::LOWER), (x1, r - air_arrow::HIGHEST), (center_x, r - air_arrow::UPPER)]
            }
            Direction::UpLeft | Direction::UpRight => {
                let s = if note.direction == Direction::UpLeft { -1 } else { 1 };
                let k = (air_arrow::SHIFT * s) as f32 / air_arrow::SHIFT_PARTS;
                let d = lean(s);
                [
                    (x0, r - air_arrow::LOWEST),
                    (k * air_arrow::LONG_SHARE + x0, r - air_arrow::UPPER),
                    ((air_arrow::SHIFT * s + d + cx) as f32, r - air_arrow::HIGHEST),
                    (k * air_arrow::LONG_SHARE + x1, r - air_arrow::UPPER),
                    (x1, r - air_arrow::LOWEST),
                    (k * air_arrow::SHORT_SHARE + (cx + d) as f32, r - air_arrow::LOWER),
                ]
            }
            Direction::DownLeft | Direction::DownRight => {
                let (s, t) = if note.direction == Direction::DownLeft { (air_arrow::SHIFT, -1) } else { (-air_arrow::SHIFT, 1) };
                let k = s as f32 / air_arrow::SHIFT_PARTS;
                let d = lean(t);
                [
                    ((s + cx - width / 2) as f32, r - air_arrow::HIGHEST),
                    (k * air_arrow::SHORT_SHARE + x0, r - air_arrow::LOWER),
                    ((cx + d) as f32, r - air_arrow::LOWEST),
                    (k * air_arrow::SHORT_SHARE + x1, r - air_arrow::LOWER),
                    ((s + cx + width / 2) as f32, r - air_arrow::HIGHEST),
                    (k * air_arrow::LONG_SHARE + (cx + d) as f32, r - air_arrow::UPPER),
                ]
            }
            _ => return,
        };
        let down = matches!(note.direction, Direction::Down | Direction::DownLeft | Direction::DownRight);
        let color = if down == (note.ex_attribute == ExAttribute::Invert) { AIR_UP } else { AIR_DOWN };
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
