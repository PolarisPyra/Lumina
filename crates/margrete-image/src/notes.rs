//! Drawing one column: lines, bar numbers and the note layers (`FUN_140051b20` to
//! `FUN_140054450`). `docs/chart-image.md` describes each layer.

// Rust guideline compliant 2026-10-09

use margrete_model::{
    CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Chart, Direction, ExAttr, LongAttr, Note, NoteKind, PathPoint, slide_path,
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

/// The geometry of the column being drawn (`ChuniChartBitmapExporterContext`).
struct Frame {
    /// Left and right edges of the 16-lane field.
    left: i32,
    right: i32,
    bottom: i32,
    top: i32,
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
        (1.0 - f) * f64::from(self.bottom) + f64::from(self.top) * f
    }

    /// Row of a bar or beat line. The reference images match a double division here, not the
    /// float division the decompiler shows: `1/7` of a column lands on row 972, not 971.
    fn line_row(&self, tick: i32) -> i32 {
        let f = f64::from(tick - self.start) / f64::from(self.end - self.start);
        ((1.0 - f) * f64::from(self.bottom) + f64::from(self.top) * f) as i32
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

    /// Whether a long note's span, head to last child, touches the column.
    fn spans(&self, head: &Note) -> bool {
        let last = head.children.last().map_or(head.tick.0, |child| child.tick.0);
        self.low <= last && head.tick.0 <= self.high
    }
}

/// Draws a column's lines, bar numbers and notes.
pub(crate) fn draw_column(canvas: &mut Canvas, icons: &Pixmap, chart: &Chart, column: &Column, extended: bool) {
    let (left, right) = column.field(extended);
    let (bottom, top) = (Column::bottom(), column.top());
    for k in 0..=8 {
        let x = left + FIELD_WIDTH / 8 * k;
        canvas.line((x, top - MARGIN), (x, bottom + MARGIN), LANE_LINE);
    }
    let frame = Frame {
        left,
        right,
        bottom,
        top,
        start: column.start,
        end: column.end,
        low: column.start - note_margin(),
        high: column.end + note_margin(),
    };
    if let Some(first) = column.bars.first() {
        canvas.line((left, bottom), (right, bottom), BAR_LINE);
        bar_number(canvas, icons, &frame, bottom, first.index);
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
    canvas.set_clip(Some(Area { x0: left - reach, y0: top - MARGIN, x1: right + 1 + reach, y1: bottom + MARGIN + 1 }));
    Notes { canvas, icons, frame: &frame, extended: chart.meta.extended_field }.draw(&chart.notes);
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
    let text = format!("{:03}", (index + 1).max(0));
    let mut x = frame.left - DIGIT_ADVANCE * text.len() as i32 - 3;
    for digit in text.bytes() {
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
    /// The chart's own field setting, which the slide path cache is built with.
    extended: bool,
}

impl Notes<'_> {
    /// `FUN_140051d00`: the layers from the bottom.
    fn draw(&mut self, notes: &[Note]) {
        for head in notes {
            if matches!(head.kind, NoteKind::Hold | NoteKind::Slide) && self.frame.spans(head) {
                self.ground_body(head);
            }
        }
        self.air_hold_bodies(notes);
        self.air_slide_bodies(notes);
        for head in notes {
            self.air_crush_body(head);
        }
        self.air_arrows(notes);
        for width in (1..=16).rev() {
            for head in notes {
                let long = matches!(head.kind, NoteKind::Hold | NoteKind::Slide) && head.long_attr == LongAttr::Begin;
                if head.width != width || !long || !self.frame.spans(head) {
                    continue;
                }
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
            for note in notes {
                let short = matches!(note.kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage);
                if note.width == width && short && self.frame.touches(note.tick.0) {
                    self.sprite(note);
                }
            }
        }
        self.air_nodes(notes);
        for head in notes {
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
    fn ground_body(&mut self, head: &Note) {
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
        let path = slide_path(head, self.extended);
        let Some(first) = path.first() else { return };
        let row = |tick: i32| self.frame.row(tick) as f32;
        let zero_row = row(0);
        let mut piece_row = row(first.tick.0);
        let (mut left, mut right, mut plus, mut minus) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for pair in path.windows(2) {
            let (previous, current) = (&pair[0], &pair[1]);
            self.push_edges(previous, row(previous.tick.0), [&mut left, &mut right, &mut plus, &mut minus]);
            if !current.step {
                continue;
            }
            let current_row = row(current.tick.0);
            self.push_edges(current, current_row, [&mut left, &mut right, &mut plus, &mut minus]);
            // The original spans the gradient from the row of tick 0 (it reads a zero field as
            // a tick), so its period is the piece's start row less that row.
            let length = piece_row - zero_row;
            if length != 0.0 {
                let fill = Fill::Gradient { colors: SLIDE_GRADIENT, from: zero_row, to: zero_row + length };
                self.canvas.fill_polygon(&outline(&right, &left), &fill, true);
            }
            if head.variation != CRUSH_COLOUR_NONE {
                self.canvas.fill_polygon(&outline(&minus, &plus), &Fill::Solid(SLIDE_CENTER), true);
            }
            for list in [&mut left, &mut right, &mut plus, &mut minus] {
                list.clear();
            }
            piece_row = current_row;
        }
    }

    /// The inset edges and the center line's sides of a path point at a row.
    fn push_edges(&self, point: &PathPoint, row: f32, [left, right, plus, minus]: [&mut Vec<(f32, f32)>; 4]) {
        let center = self.frame.path_x((point.right - point.left) * 0.5 + point.left);
        left.push((self.frame.path_x(point.left) + INSET, row));
        right.push((self.frame.path_x(point.right) - INSET, row));
        plus.push((center + INSET, row));
        minus.push((center - INSET, row));
    }

    /// `FUN_140052f00`: AIR-HOLD bars, searched through the children of other notes.
    fn air_hold_bodies(&mut self, notes: &[Note]) {
        for note in notes {
            if note.kind == NoteKind::AirHold && note.long_attr == LongAttr::Begin && self.frame.spans(note) {
                let center = f64::from((f64::from(note.width) * 0.5 + f64::from(note.x)) as f32 * (1.0 / 16.0));
                let center = (f64::from(self.frame.left) * (1.0 - center) + f64::from(self.frame.right) * center) as f32;
                let begin = self.frame.row(note.tick.0).round() as i32;
                let last = note.children.last().map_or(note.tick.0, |c| c.tick.0);
                let end = self.frame.row(last).round() as i32;
                let x = (center.floor() as i32 - INSET as i32) as f32;
                self.canvas.fill_rect((x, end as f32, AIR_HOLD_WIDTH, (begin - end) as f32), &Fill::Solid(AIR_CENTER), false);
            } else {
                self.air_hold_bodies(&note.children);
            }
        }
    }

    /// `FUN_1400531b0`: AIR-SLIDE bodies and center lines, searched through children.
    fn air_slide_bodies(&mut self, notes: &[Note]) {
        for note in notes {
            if !(note.kind == NoteKind::AirSlide && note.long_attr == LongAttr::Begin && self.frame.spans(note)) {
                self.air_slide_bodies(&note.children);
                continue;
            }
            let path = slide_path(note, self.extended);
            let (mut left, mut right, mut plus, mut minus) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for point in &path {
                self.push_edges(point, self.frame.row(point.tick.0) as f32, [&mut left, &mut right, &mut plus, &mut minus]);
            }
            self.canvas.fill_polygon(&outline(&right, &left), &Fill::Solid(AIR_SLIDE_BODY), true);
            self.canvas.fill_polygon(&outline(&minus, &plus), &Fill::Solid(AIR_CENTER), true);
        }
    }

    /// `FUN_140053790`: an AIR-CRUSH's line in its color.
    fn air_crush_body(&mut self, head: &Note) {
        if head.kind != NoteKind::AirCrush
            || head.long_attr != LongAttr::Begin
            || !self.frame.spans(head)
            || head.variation == CRUSH_COLOUR_NONE
        {
            return;
        }
        let color = match head.variation {
            v @ 1..=15 => 0xff00_0000 | CRUSH_COLORS[usize::from(v) - 1],
            _ => CRUSH_OTHER,
        };
        let centers: Vec<(f32, f32)> = slide_path(head, self.extended)
            .iter()
            .map(|p| (self.frame.path_x((p.right - p.left) * 0.5 + p.left), self.frame.row(p.tick.0) as f32))
            .collect();
        if head.ex_attr == ExAttr::AxisY {
            self.canvas.stroke(&centers, false, color, true);
            return;
        }
        let (a, b): (Vec<_>, Vec<_>) = if head.ex_attr == ExAttr::AxisZ {
            centers.iter().map(|&(x, y)| ((x, y + INSET), (x, y - INSET))).unzip()
        } else {
            centers.iter().map(|&(x, y)| ((x + INSET, y), (x - INSET, y))).unzip()
        };
        self.canvas.fill_polygon(&outline(&b, &a), &Fill::Solid(color), true);
    }

    /// `FUN_140052330`: AIR arrows, searched through children.
    fn air_arrows(&mut self, notes: &[Note]) {
        for note in notes {
            if note.kind == NoteKind::Air && self.frame.touches(note.tick.0) {
                self.air_arrow(note);
            }
            self.air_arrows(&note.children);
        }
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
        let points = match note.direction {
            Direction::Up => vec![(x0, r - 4.0), (x0, r - 16.0), (cxf, r - 21.0), (x1, r - 16.0), (x1, r - 4.0), (cxf, r - 9.0)],
            Direction::Down => {
                vec![(x0, r - 21.0), (x0, r - 9.0), (cxf, r - 4.0), (x1, r - 9.0), (x1, r - 21.0), (cxf, r - 16.0)]
            }
            Direction::UpLeft | Direction::UpRight => {
                let s = if note.direction == Direction::UpLeft { -1 } else { 1 };
                let k = (9 * s) as f32 / 34.0;
                let d = lean(s);
                vec![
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
                vec![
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

    /// `FUN_140053dd0`: every in-range Step and End of an AIR-HOLD or AIR-SLIDE.
    fn air_nodes(&mut self, notes: &[Note]) {
        for note in notes {
            if matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide) && note.long_attr == LongAttr::Begin {
                for child in &note.children {
                    if self.frame.touches(child.tick.0) && matches!(child.long_attr, LongAttr::Step | LongAttr::End) {
                        self.sprite(child);
                    }
                }
            } else {
                self.air_nodes(&note.children);
            }
        }
    }

    /// The AIR-CRUSH judgment points of `FUN_140051d00`: the head, then every `interval`
    /// ticks along the nodes, each with the last node's sprite.
    fn crush_points(&mut self, head: &Note) {
        let interval = head.crush_interval;
        if head.kind != NoteKind::AirCrush || head.long_attr != LongAttr::Begin || !self.frame.spans(head) || interval == 0 {
            return;
        }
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

/// A closed outline: one side forward and the other back (`FUN_140055c80`).
fn outline(forward: &[(f32, f32)], back: &[(f32, f32)]) -> Vec<(f32, f32)> {
    forward.iter().chain(back.iter().rev()).copied().collect()
}
