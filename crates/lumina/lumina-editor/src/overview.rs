//! The Overview pane: the whole chart in columns of four measures, which Margrete does not have.
//!
//! Each column holds four measures stacked from the bottom, as the chart view stacks them, with
//! each measure as tall as the others whatever its time signature. Measure numbers are drawn
//! left of each measure, as the chart view numbers them. The chart view's visible range is
//! outlined and its cursor drawn red. A click asks for the measure under the pointer, and the
//! wheel scrolls the columns. See "Overview" in `docs/rendering.md`.

// Rust guideline compliant 2026-10-09

#![expect(
    clippy::cast_precision_loss,
    reason = "pixel coordinates and ticks are far below the 2^24 limit of f32"
)]

use gpui::{
    App, BorderStyle, Bounds, Hsla, PathBuilder, Pixels, Point, Window, fill, font, point, px, quad,
};
use chunithm_charting::model::{Chart, FIELD_LANES, LongAttribute, Note, NoteKind, Tick};

use crate::fonts::UI_FONT;
use crate::palette::{self, colorref};

/// Measures in a column.
pub const COLUMN_BARS: i32 = 4;
/// Width of a lane in pixels.
const LANE: f32 = 4.0;
/// Width left of a column for its measure numbers.
const NUMBERS: f32 = 22.0;
/// Space after a column.
const GAP: f32 = 8.0;
/// Space above and below the columns.
const MARGIN: f32 = 6.0;
/// Height of a measure number.
const NUMBER_HEIGHT: f32 = 10.0;
/// Height of a ground note's mark.
const MARK: f32 = 2.0;
/// Opacity of the bodies of long notes.
const BODY_OPACITY: f32 = 0.5;
/// Fill of a column.
const COLUMN_FILL: u32 = 0x1a_1a1a;
/// Wheel units of a notch (`WHEEL_DELTA`).
const WHEEL_NOTCH: i32 = 120;
/// Fields across a column of a chart with the extended field, the ordinary one in the middle.
const EXTENDED_FIELD_PARTS: i32 = 3;
/// Lanes between two lane lines.
const LANES_PER_LINE: usize = 4;
/// Space between a measure number and its column.
const NUMBER_GAP: f32 = 3.0;

/// Which column the Overview starts at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Overview {
    /// Index of the leftmost column shown.
    first: i32,
    /// Wheel units not acted on yet.
    wheel: i32,
}

/// What the Overview shows.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    pub chart: &'a Chart,
    /// Ticks at the bottom and the top of the chart view.
    pub view: (i32, i32),
    /// Tick of the chart view's cursor.
    pub cursor: i32,
}

/// The columns laid out in a pane of a size.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grid {
    /// Lanes across a column, and the lane at its left edge.
    lanes: (i32, i32),
    /// Height of a measure.
    bar_height: f32,
    /// Bottom of the columns.
    bottom: f32,
    first: i32,
}

impl Grid {
    fn new(scene: &Scene<'_>, height: f32, first: i32) -> Self {
        let lanes = if scene.chart.metadata.extended_field {
            (FIELD_LANES * EXTENDED_FIELD_PARTS, -FIELD_LANES)
        } else {
            (FIELD_LANES, 0)
        };
        let bar_height = ((height - 2.0 * MARGIN) / COLUMN_BARS as f32).max(1.0);
        Self {
            lanes,
            bar_height,
            bottom: height - MARGIN,
            first,
        }
    }

    fn column_width(&self) -> f32 {
        self.lanes.0 as f32 * LANE
    }

    /// Left edge of the lanes of `column`.
    fn left(&self, column: i32) -> f32 {
        (column - self.first) as f32 * (NUMBERS + self.column_width() + GAP) + NUMBERS
    }

    /// X of `lane` in `column`.
    fn x(&self, column: i32, lane: f32) -> f32 {
        self.left(column) + (lane - self.lanes.1 as f32) * LANE
    }

    /// Column and y of `tick`.
    fn at(&self, chart: &Chart, tick: i32) -> (i32, f32) {
        let events = &chart.events;
        let bar = events.bar_at(Tick(tick)).max(0);
        let (start, end) = (events.bar_tick(bar).0, events.bar_tick(bar + 1).0);
        let fraction = if end > start {
            (tick - start) as f32 / (end - start) as f32
        } else {
            0.0
        };
        let row = bar % COLUMN_BARS;
        (
            bar / COLUMN_BARS,
            self.bottom - (row as f32 + fraction) * self.bar_height,
        )
    }

    /// Tick at `(x, y)`, or `None` off the columns.
    fn tick_at(&self, chart: &Chart, x: f32, y: f32) -> Option<i32> {
        let stride = NUMBERS + self.column_width() + GAP;
        let column = self.first + (x / stride).floor() as i32;
        let rows = (self.bottom - y) / self.bar_height;
        if column < 0 || !(0.0..COLUMN_BARS as f32).contains(&rows) {
            return None;
        }
        let bar = column * COLUMN_BARS + rows.floor() as i32;
        let (start, end) = (
            chart.events.bar_tick(bar).0,
            chart.events.bar_tick(bar + 1).0,
        );
        Some(start + ((end - start) as f32 * rows.fract()) as i32)
    }
}

/// The last tick of any note in `notes`.
pub(crate) fn last_tick(notes: &[Note]) -> i32 {
    notes
        .iter()
        .map(|note| note.tick.0.max(last_tick(&note.children)))
        .max()
        .unwrap_or(0)
}

/// The color of a note of `kind`, or `None` for a kind not drawn.
pub(crate) fn kind_color(kind: NoteKind) -> Option<u32> {
    Some(match kind {
        NoteKind::Tap => palette::TAP,
        NoteKind::ExTap => palette::EX_TAP,
        NoteKind::Flick => palette::FLICK,
        NoteKind::Damage => palette::DAMAGE,
        NoteKind::Hold | NoteKind::HeavenHold => palette::HOLD,
        NoteKind::Slide => palette::SLIDE,
        NoteKind::AirHold => palette::AIR_HOLD,
        NoteKind::AirSlide => palette::AIR_SLIDE,
        NoteKind::AirCrush | NoteKind::AirString => palette::AIR_CRUSH,
        NoteKind::Air => palette::AIR_UP,
        NoteKind::Click | NoteKind::Reserved12 | NoteKind::Reserved13 => return None,
    })
}

impl Overview {
    /// Scrolls the columns by a wheel turn of `units`; `true` if they moved.
    pub fn wheel(&mut self, units: i32) -> bool {
        self.wheel += units;
        let notches = self.wheel / WHEEL_NOTCH;
        self.wheel %= WHEEL_NOTCH;
        let first = (self.first - notches).max(0);
        let moved = first != self.first;
        self.first = first;
        moved
    }

    /// The start of the measure under `position`, in window coordinates.
    pub fn bar_at(
        self,
        bounds: Bounds<Pixels>,
        scene: &Scene<'_>,
        position: Point<Pixels>,
    ) -> Option<i32> {
        let grid = Grid::new(scene, f32::from(bounds.size.height), self.first);
        let local = position - bounds.origin;
        let tick = grid.tick_at(scene.chart, f32::from(local.x), f32::from(local.y))?;
        let events = &scene.chart.events;
        Some(events.bar_tick(events.bar_at(Tick(tick))).0)
    }

    /// Paints the pane in `bounds`.
    pub fn paint(
        self,
        bounds: Bounds<Pixels>,
        scene: &Scene<'_>,
        note_index: Option<&crate::timeline::NoteIndex>,
        window: &mut Window,
        context: &mut App,
    ) {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let grid = Grid::new(scene, height, self.first);
        let mut painter = Painter {
            origin: bounds.origin,
            width,
            window,
            context,
        };
        painter
            .window
            .paint_quad(fill(bounds, colorref(palette::BACKGROUND, 1.0)));
        let max_note = note_index.map_or_else(
            || last_tick(&scene.chart.notes),
            crate::timeline::NoteIndex::max_tick,
        );
        let end = max_note.max(scene.view.1).max(scene.cursor);
        let columns = grid.at(scene.chart, end).0 + 1;
        let mut column = self.first;
        while column < columns && grid.left(column) - NUMBERS < width {
            painter.column(&grid, column);
            column += 1;
        }
        let visible_end_column = column;
        if let Some(index) = note_index {
            let first_tick = scene.chart.events.bar_tick(self.first * COLUMN_BARS).0;
            let last_tick = scene.chart.events.bar_tick(visible_end_column * COLUMN_BARS).0;
            for entry in index.query(first_tick, last_tick) {
                painter.note_tree(scene.chart, &grid, visible_end_column, &scene.chart.notes[entry]);
            }
        } else {
            for note in &scene.chart.notes {
                painter.note_tree(scene.chart, &grid, visible_end_column, note);
            }
        }
        painter.range(scene, &grid, columns);
        let (column, y) = grid.at(scene.chart, scene.cursor);
        if column >= self.first {
            let right = grid.left(column) + grid.column_width();
            painter.rectangle(
                (grid.left(column), y - 0.5, right, y + 0.5),
                colorref(palette::CURSOR, 1.0),
            );
        }
    }
}

struct Painter<'a> {
    origin: Point<Pixels>,
    width: f32,
    window: &'a mut Window,
    context: &'a mut App,
}

impl Painter<'_> {
    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        point(self.origin.x + px(x), self.origin.y + px(y))
    }

    fn rectangle(&mut self, (left, top, right, bottom): (f32, f32, f32, f32), color: Hsla) {
        if right < 0.0 || left > self.width {
            return;
        }
        self.window.paint_quad(fill(
            Bounds::from_corners(self.at(left, top), self.at(right, bottom)),
            color,
        ));
    }

    /// A column's fill, its lane lines every four lanes, its measure lines and numbers.
    fn column(&mut self, grid: &Grid, column: i32) {
        let (left, right) = (grid.left(column), grid.left(column) + grid.column_width());
        let top = grid.bottom - COLUMN_BARS as f32 * grid.bar_height;
        self.rectangle((left, top, right, grid.bottom), colorref(COLUMN_FILL, 1.0));
        for lane in (0..=grid.lanes.0).step_by(LANES_PER_LINE) {
            let x = left + lane as f32 * LANE;
            self.rectangle(
                (x - 0.5, top, x + 0.5, grid.bottom),
                colorref(palette::GRID_MINOR, 1.0),
            );
        }
        for row in 0..COLUMN_BARS {
            let bar = column * COLUMN_BARS + row;
            let y = grid.bottom - row as f32 * grid.bar_height;
            self.rectangle(
                (left, y - 0.5, right, y + 0.5),
                colorref(palette::BAR_LINE, 1.0),
            );
            self.number((bar + 1).to_string(), left - NUMBER_GAP, y);
        }
    }

    /// A measure number ending at `right` with its bottom on `y`.
    fn number(&mut self, text: String, right: f32, y: f32) {
        let run = gpui::TextRun {
            len: text.len(),
            font: font(UI_FONT),
            color: colorref(palette::FOREGROUND, 1.0),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            self.window
                .text_system()
                .shape_line(text.into(), px(NUMBER_HEIGHT), &[run], None);
        let origin = self.at(right - f32::from(line.width), y - NUMBER_HEIGHT - 1.0);
        // A number that cannot be rasterized is left out.
        line.paint(
            origin,
            px(NUMBER_HEIGHT),
            gpui::TextAlign::Left,
            None,
            self.window,
            self.context,
        )
        .ok();
    }

    /// One note and its children: a mark for each ground note and each head of a long note,
    /// and a band for each visible part of a long note's body.
    fn note_tree(&mut self, chart: &Chart, grid: &Grid, visible_end_column: i32, note: &Note) {
        let Some(bgr) = kind_color(note.kind) else {
            return;
        };
        let long = matches!(
            note.kind,
            NoteKind::Hold
                | NoteKind::Slide
                | NoteKind::AirHold
                | NoteKind::AirSlide
                | NoteKind::AirCrush
        );
        if long && note.long_attribute == LongAttribute::Begin {
            let body_color = colorref(bgr, BODY_OPACITY);
            let mut previous = note;
            for child in &note.children {
                if child.kind == note.kind
                    && !matches!(child.long_attribute, LongAttribute::CurveControl | LongAttribute::None)
                {
                    self.body(chart, grid, visible_end_column, (previous, child), body_color);
                    previous = child;
                }
            }
        }
        if !matches!(
            note.kind,
            NoteKind::AirSlide | NoteKind::AirCrush | NoteKind::AirHold
        ) && matches!(note.long_attribute, LongAttribute::None | LongAttribute::Begin)
        {
            let (column, y) = grid.at(chart, note.tick.0);
            if column >= grid.first && column < visible_end_column {
                let (left, right) = (
                    grid.x(column, note.x as f32),
                    grid.x(column, (note.x + note.width) as f32),
                );
                self.rectangle((left, y - MARK, right, y), colorref(bgr, 1.0));
            }
        }
        for child in &note.children {
            self.note_tree(chart, grid, visible_end_column, child);
        }
    }

    /// The band of a long note's body from `from` to `to`, cut at every measure so each piece
    /// lies in one column.
    fn body(
        &mut self,
        chart: &Chart,
        grid: &Grid,
        visible_end_column: i32,
        (from, to): (&Note, &Note),
        color: Hsla,
    ) {
        let (start, end) = (from.tick.0, to.tick.0);
        if end <= start {
            return;
        }
        let edges = |tick: i32| {
            let t = (tick - start) as f32 / (end - start) as f32;
            let left = from.x as f32 + (to.x - from.x) as f32 * t;
            let width = from.width as f32 + (to.width - from.width) as f32 * t;
            (left, left + width)
        };
        let events = &chart.events;
        let first_bar = grid.first * COLUMN_BARS;
        let end_bar = visible_end_column * COLUMN_BARS;
        let mut bar = events.bar_at(Tick(start)).max(first_bar);
        while bar < end_bar {
            let bar_start = events.bar_tick(bar).0;
            if bar_start >= end {
                break;
            }
            let bar_end = events.bar_tick(bar + 1).0;
            let piece = (start.max(bar_start), end.min(bar_end));
            if piece.0 < piece.1 {
                let (column, low) = grid.at(chart, piece.0);
                if column >= grid.first && column < visible_end_column {
                    let high = low
                        - (piece.1 - piece.0) as f32 / (bar_end - bar_start) as f32
                            * grid.bar_height;
                    let (a, b) = (edges(piece.0), edges(piece.1));
                    let corners = [
                        (grid.x(column, a.0), low),
                        (grid.x(column, a.1), low),
                        (grid.x(column, b.1), high),
                        (grid.x(column, b.0), high),
                    ];
                    self.polygon(&corners, color);
                }
            }
            if bar_end >= end {
                break;
            }
            bar += 1;
        }
    }

    fn polygon(&mut self, corners: &[(f32, f32)], color: Hsla) {
        let mut builder = PathBuilder::fill();
        for (index, &(x, y)) in corners.iter().enumerate() {
            let at = self.at(x, y);
            if index == 0 {
                builder.move_to(at);
            } else {
                builder.line_to(at);
            }
        }
        builder.close();
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, color);
        }
    }

    /// An outline around the ticks the chart view shows, in each column they fall in.
    fn range(&mut self, scene: &Scene<'_>, grid: &Grid, columns: i32) {
        let (bottom, top) = (scene.view.0.max(0), scene.view.1);
        let events = &scene.chart.events;
        let (first, last) = (
            grid.at(scene.chart, bottom).0,
            grid.at(scene.chart, top).0.min(columns - 1),
        );
        for column in first.max(grid.first)..=last {
            let column_start = events.bar_tick(column * COLUMN_BARS).0;
            let column_end = events.bar_tick((column + 1) * COLUMN_BARS).0;
            let low = if bottom > column_start {
                grid.at(scene.chart, bottom).1
            } else {
                grid.bottom
            };
            let high = if top < column_end {
                grid.at(scene.chart, top).1
            } else {
                grid.bottom - COLUMN_BARS as f32 * grid.bar_height
            };
            let (left, right) = (
                grid.left(column) - 1.0,
                grid.left(column) + grid.column_width() + 1.0,
            );
            let frame = Bounds::from_corners(self.at(left, high), self.at(right, low));
            let fill = colorref(palette::HOT, palette::HOT_ALPHA / 2.0);
            self.window.paint_quad(quad(
                frame,
                px(0.0),
                fill,
                px(1.0),
                colorref(palette::HOT, 1.0),
                BorderStyle::default(),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(chart: &Chart) -> Scene<'_> {
        Scene {
            chart,
            view: (0, 960),
            cursor: 0,
        }
    }

    #[test]
    fn ticks_map_to_columns_of_four_measures_and_back() {
        let chart = Chart::new_default();
        let grid = Grid::new(&scene(&chart), 4.0 * 40.0 + 2.0 * MARGIN, 0);
        assert_eq!(grid.at(&chart, 0), (0, grid.bottom));
        assert_eq!(grid.at(&chart, 1920 * 4).0, 1);
        let (column, y) = grid.at(&chart, 1920 * 5 + 960);
        assert_eq!(column, 1);
        assert!((y - (grid.bottom - 60.0)).abs() < 0.01);
        let x = grid.left(1) + 1.0;
        assert_eq!(grid.tick_at(&chart, x, y), Some(1920 * 5 + 960));
    }

    #[test]
    fn a_click_gives_the_start_of_its_measure() {
        let chart = Chart::new_default();
        let overview = Overview::default();
        let bounds = Bounds::new(
            point(px(10.0), px(20.0)),
            gpui::size(px(400.0), px(4.0 * 40.0 + 2.0 * MARGIN)),
        );
        let grid = Grid::new(&scene(&chart), f32::from(bounds.size.height), 0);
        let at = point(px(10.0 + grid.left(0) + 2.0), px(20.0 + grid.bottom - 50.0));
        assert_eq!(overview.bar_at(bounds, &scene(&chart), at), Some(1920));
    }

    #[test]
    fn the_wheel_scrolls_whole_columns_and_stops_at_the_first() {
        let mut overview = Overview::default();
        assert!(!overview.wheel(WHEEL_NOTCH));
        assert!(overview.wheel(-2 * WHEEL_NOTCH));
        assert_eq!(overview.first, 2);
    }
}
