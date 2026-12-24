//! The column walk of `FUN_140050f20`: which bars go in which column and where it sits.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::Chart;

/// Height of one bar in pixels (exporter field `+0x08`).
pub(crate) const BAR_HEIGHT: i32 = 256;
/// Bars a column holds at most (`+0x0c`).
pub(crate) const BARS_PER_COLUMN: i32 = 4;
/// Width of the 16-lane field in pixels (`+0x10`).
pub(crate) const FIELD_WIDTH: i32 = 96;
/// Margin above and below the field in pixels (`+0x18`).
pub(crate) const MARGIN: i32 = 12;
/// Space between columns, and the left edge of the first (`+0x14`).
pub(crate) const COLUMN_GAP: i32 = 32;
/// Ticks in a 4/4 bar.
pub(crate) const TICKS_PER_WHOLE_BAR: i32 = 1920;
/// Ticks a column holds at most.
pub(crate) const COLUMN_TICKS: i32 = BARS_PER_COLUMN * TICKS_PER_WHOLE_BAR;
/// Height of the column area of the image.
pub(crate) const IMAGE_HEIGHT: i32 = BAR_HEIGHT * BARS_PER_COLUMN + 2 * MARGIN;
/// Width of the extended field, which has the 16 lanes in its middle, in widths of the field.
const EXTENDED_FIELD_WIDTHS: i32 = 3;
/// Beats of a bar before the first time signature.
const DEFAULT_NUMERATOR: i32 = 4;

/// One bar of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bar {
    /// First tick.
    pub start: i32,
    /// Bar index from 0.
    pub index: i32,
    /// Time signature numerator, the number of beat lines.
    pub numerator: i32,
    /// Ticks in the bar.
    pub ticks: i32,
}

/// A column of bars and its place in the image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Column {
    /// Left edge of the column; the 16-lane field starts here, or a field width later with the
    /// extended field.
    pub left: i32,
    /// First tick.
    pub start: i32,
    /// Tick after the last.
    pub end: i32,
    /// The bars, in order. Empty when the column is empty.
    pub bars: Vec<Bar>,
}

impl Column {
    /// Left and right edges of the 16-lane field.
    pub fn field(&self, extended: bool) -> (i32, i32) {
        let left = if extended { self.left + FIELD_WIDTH } else { self.left };
        (left, left + FIELD_WIDTH)
    }

    /// Row of the column's last tick: `max(margin, column height − share of the column + margin)`.
    pub fn top(&self) -> i32 {
        let column_height = (BAR_HEIGHT * BARS_PER_COLUMN) as f32;
        let share = (self.end - self.start) as f32 / COLUMN_TICKS as f32 * BAR_HEIGHT as f32 * BARS_PER_COLUMN as f32;
        ((column_height - share + MARGIN as f32) as i32).max(MARGIN)
    }

    /// Row of the column's first tick.
    pub fn bottom() -> i32 {
        MARGIN + BAR_HEIGHT * BARS_PER_COLUMN
    }

    /// Right edge of the image when this column is the last one.
    pub fn image_width(&self, extended: bool) -> i32 {
        let right = if extended { self.left + EXTENDED_FIELD_WIDTHS * FIELD_WIDTH } else { self.left + FIELD_WIDTH };
        right + COLUMN_GAP
    }
}

/// Splits the chart into columns the way `FUN_140050f20` walks it.
///
/// Bars start at 4/4. A time signature on the current bar changes the bar length; the events
/// are read in order and the cursor only moves when the next one is on the current bar, as in
/// the original. A column ends before a bar that would make it longer than [`COLUMN_TICKS`],
/// before a breaking marker and at the first bar that starts after the last note.
pub(crate) fn columns(chart: &Chart, extended: bool) -> Vec<Column> {
    let last_tick = last_tick(chart);
    let signatures = &chart.events.time_signatures;
    let markers = &chart.events.breaking_markers;
    let (mut next_signature, mut next_marker) = (0, 0);
    let (mut numerator, mut bar_ticks) = (DEFAULT_NUMERATOR, TICKS_PER_WHOLE_BAR);
    let step = if extended { COLUMN_GAP + EXTENDED_FIELD_WIDTHS * FIELD_WIDTH } else { COLUMN_GAP + FIELD_WIDTH };
    let mut columns = Vec::new();
    let mut current = Column { left: COLUMN_GAP, start: 0, end: 0, bars: Vec::new() };
    let (mut tick, mut index) = (0, 0);
    loop {
        let after_last = last_tick < tick;
        if let Some(signature) = signatures.get(next_signature)
            && signature.bar == index
        {
            numerator = signature.numerator;
            bar_ticks =
                (i64::from(signature.numerator) * i64::from(TICKS_PER_WHOLE_BAR) / i64::from(signature.denominator)) as i32;
            next_signature += 1;
        }
        let breaking = markers.get(next_marker) == Some(&index);
        if breaking {
            next_marker += 1;
        }
        if after_last || bar_ticks - current.start + tick > COLUMN_TICKS || breaking {
            current.end = tick;
            let left = current.left + step;
            columns.push(std::mem::replace(&mut current, Column { left, start: tick, end: tick, bars: Vec::new() }));
            if after_last {
                return columns;
            }
        }
        current.bars.push(Bar { start: tick, index, numerator, ticks: bar_ticks });
        index += 1;
        tick += bar_ticks;
    }
}

/// The largest tick of any note, children included, and never below 0 (`FUN_14004a930`).
fn last_tick(chart: &Chart) -> i32 {
    let mut last = 0;
    for note in &chart.notes {
        note.walk(&mut |n| last = last.max(n.tick.0));
    }
    last
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::{LongAttribute, Note, NoteKind, ObjectId, Tick, TimeSignature};

    use super::*;

    fn chart_until(tick: i32) -> Chart {
        let mut chart = Chart::new_default();
        chart.events.time_signatures.clear();
        chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::Begin, Tick(tick), 0, 4));
        chart
    }

    #[test]
    fn four_bars_fill_a_column() {
        let columns = columns(&chart_until(1920 * 5), false);
        let spans: Vec<_> = columns.iter().map(|c| (c.left, c.start, c.end, c.bars.len())).collect();
        assert_eq!(spans, [(32, 0, 7680, 4), (160, 7680, 11520, 2)]);
        assert_eq!(columns[0].top(), 12);
        assert_eq!(columns[1].top(), 524);
    }

    #[test]
    fn breaking_marker_and_signature_split() {
        let mut chart = chart_until(1920 * 3);
        chart.events.breaking_markers.push(2);
        chart.events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 1, numerator: 3, denominator: 4 });
        let columns = columns(&chart, true);
        let spans: Vec<_> = columns.iter().map(|c| (c.left, c.start, c.end)).collect();
        assert_eq!(spans, [(32, 0, 3360), (352, 3360, 6240)]);
        assert_eq!(columns[1].bars[0], Bar { start: 3360, index: 2, numerator: 3, ticks: 1440 });
        assert_eq!(columns[0].field(true), (128, 224));
    }
}
