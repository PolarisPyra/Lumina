//! The scroll bar Margrete draws along the right edge of the chart view.
//!
//! Geometry is from `FUN_14001b320`, the hit test from `FUN_14001f8b0` and the scrolling from
//! the `WM_VSCROLL` handler `FUN_1400dda10` and `CMouseActionScrollVert`. All values are whole
//! pixels and ticks, as in the original. See "Scroll bar" in `docs/rendering.md` §5.

// Rust guideline compliant 2026-10-09

use crate::layout::Layout;

/// Width of the bar (`0x12`).
const BAR_WIDTH: i32 = 18;
/// Height of the arrow buttons (`0x10`).
const BUTTON_HEIGHT: i32 = 16;
/// Gap between an arrow button and the track.
const TRACK_GAP: i32 = 4;
/// Shortest thumb (`0xf`).
const MIN_THUMB: i32 = 15;
/// Half the width of the thumb.
const THUMB_HALF_WIDTH: i32 = 5;
/// Ticks above the scroll position the bar always covers, in view spans (`DAT_140398688`).
const SPARE_SPANS: f64 = 1.5;
/// Ticks the scroll range is rounded up to and reaches past the chart (Margrete grows its range
/// by this step, `0x5a00`).
const RANGE_STEP: i32 = 0x5a00;
/// How far sideways the pointer may leave the press before the thumb jumps back
/// (`DAT_1403987cc`).
const SNAP_BACK: i32 = 100;

/// Left, top, right and bottom of a rectangle in the view; the right and bottom edges are outside.
pub type Rect = (i32, i32, i32, i32);

/// A part of the scroll bar, by the hit kind Margrete gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The bar outside its buttons and its track (kind `0x10`).
    Bar,
    /// The thumb (kind `0x11`).
    Thumb,
    /// The track above the thumb (kind `0x12`).
    Above,
    /// The track below the thumb (kind `0x13`).
    Below,
    /// The arrow button at the top (kind `0x14`).
    Up,
    /// The arrow button at the bottom (kind `0x15`).
    Down,
}

/// Where the parts of the scroll bar are and what it scrolls over.
///
/// Positions count ticks down from the top of the scroll range, so the thumb is at the bottom
/// of the track when the view shows the start of the chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollBar {
    /// The whole bar.
    pub bar: Rect,
    /// The arrow button at the top.
    pub up: Rect,
    /// The arrow button at the bottom.
    pub down: Rect,
    /// What the thumb moves in.
    pub track: Rect,
    /// The thumb.
    pub thumb: Rect,
    /// Ticks the bar covers: the view span and the scroll range.
    total: i32,
    /// Ticks the view shows.
    span: i32,
    /// Scroll position of the view, never negative.
    scroll: i32,
    /// Ticks the view shows below the scroll position.
    margin: i32,
}

impl ScrollBar {
    /// Lays the bar out for a view `width` wide scrolled to `scroll` with the scroll range `range`.
    #[must_use]
    pub fn new(width: i32, layout: &Layout, scroll: i32, range: i32) -> Self {
        let left = width - BAR_WIDTH;
        let up = (left, 0, width, BUTTON_HEIGHT);
        let down = (left, layout.height - BUTTON_HEIGHT, width, layout.height);
        let track = (left, up.3 + TRACK_GAP, width, down.1 - TRACK_GAP);
        let span = layout.span;
        let scroll = scroll.max(0);
        let total = (f64::from(span) + f64::from(range).max(f64::from(span) * SPARE_SPANS)) as i32;
        let track_height = track.3 - track.1;
        let length = (i64::from(track_height) * i64::from(span) / i64::from(total)).max(i64::from(MIN_THUMB));
        let position = i64::from(total - span - scroll);
        let top = (i64::from(track_height) - length) * position / i64::from(total - span) + i64::from(track.1);
        let center = i32::midpoint(track.0, track.2);
        // Margrete computes these in 32 bits; the wider steps only keep long charts from overflowing.
        let thumb = (center - THUMB_HALF_WIDTH, top as i32, center + THUMB_HALF_WIDTH, (top + length) as i32);
        Self {
            bar: (left, 0, width, layout.height),
            up,
            down,
            track,
            thumb,
            total,
            span,
            scroll,
            margin: scroll - layout.bottom_tick,
        }
    }

    /// Part of the bar at the pixel `(x, y)` of the view.
    #[must_use]
    pub fn part_at(&self, x: i32, y: i32) -> Option<Part> {
        let inside = |(left, top, right, bottom): Rect| (left..right).contains(&x) && (top..bottom).contains(&y);
        if inside(self.up) {
            Some(Part::Up)
        } else if inside(self.down) {
            Some(Part::Down)
        } else if (self.track.0..self.track.2).contains(&x) && (self.thumb.1..self.thumb.3).contains(&y) {
            Some(Part::Thumb)
        } else if (self.track.0..self.track.2).contains(&x) && (self.track.1..self.thumb.1).contains(&y) {
            Some(Part::Above)
        } else if (self.track.0..self.track.2).contains(&x) && (self.thumb.3..self.track.3).contains(&y) {
            Some(Part::Below)
        } else {
            inside(self.bar).then_some(Part::Bar)
        }
    }

    /// Scroll position after a click on `part`, or `None` for a part a click does not scroll by.
    ///
    /// The arrows scroll by a line, half of what the view shows below the scroll position, and
    /// the track by what the view shows. The result is below zero when the view would pass the
    /// start of the chart.
    #[must_use]
    pub fn stepped(&self, part: Part) -> Option<i32> {
        let line = self.margin / 2;
        let position = self.total - self.span - self.scroll;
        let position = match part {
            Part::Up => (position - line).max(0),
            Part::Above => (position - self.span).max(0),
            Part::Down if position + line < self.total => position + line,
            Part::Below if position + self.span < self.total => position + self.span,
            Part::Down | Part::Below => self.total,
            Part::Bar | Part::Thumb => return None,
        };
        Some(self.total - self.span - position)
    }

    /// Scroll position while the thumb is dragged to `(x, y)`, or `None` to put it back.
    ///
    /// `press_x` is where the thumb was pressed and `grab` how far below its top. The thumb goes
    /// back to where it was while the pointer is too far to either side of the press.
    #[must_use]
    pub fn dragged(&self, press_x: i32, grab: i32, x: i32, y: i32) -> Option<i32> {
        let room = (self.track.3 - self.track.1) - (self.thumb.3 - self.thumb.1);
        if (press_x - x).abs() > SNAP_BACK || room <= 0 {
            return None;
        }
        let position = i64::from(self.total - self.span) * i64::from(y - grab - self.track.1) / i64::from(room);
        Some(self.total - position.clamp(0, i64::from(self.total)) as i32 - self.span)
    }

    /// Vertical pixel in the track of the marker for `tick`.
    #[must_use]
    pub fn tick_y(&self, tick: i32) -> i32 {
        let height = i64::from(self.track.3 - self.track.1);
        self.track.3 - (i64::from(tick + self.margin) * height / i64::from(self.total)) as i32
    }
}

/// Distance from the view at which a drag scrolls it by lines (`0x14`).
const EDGE_LINE: i32 = 20;
/// Distance from the view at which a drag scrolls it by pages (`0x96`).
const EDGE_PAGE: i32 = 150;

/// What a drag at the vertical pixel `y` outside a view `height` high scrolls like a click on
/// (`FUN_1400ddf60`).
#[must_use]
pub fn edge_part(y: i32, height: i32) -> Option<Part> {
    if y < -EDGE_PAGE {
        Some(Part::Above)
    } else if y < -EDGE_LINE {
        Some(Part::Up)
    } else if y > height + EDGE_PAGE {
        Some(Part::Below)
    } else if y > height + EDGE_LINE {
        Some(Part::Down)
    } else {
        None
    }
}

/// The scroll range for a chart whose last note or cursor is at `end`.
///
/// Margrete grows its range by a step whenever the view nears its end (`FUN_1400dd3a0`), which
/// shrinks the thumb and moves the cursor mark mid-scroll. This range depends only on the chart:
/// a step past `end`, rounded to whole steps so small edits leave it alone.
#[must_use]
pub fn range(end: i32) -> i32 {
    (end.max(0) / RANGE_STEP + 1) * RANGE_STEP
}

/// The furthest scroll position the bar reaches with the scroll range `range`.
#[must_use]
pub fn furthest(range: i32, layout: &Layout) -> i32 {
    let span = layout.span;
    (f64::from(span) + f64::from(range).max(f64::from(span) * SPARE_SPANS)) as i32 - span
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::ViewState;

    fn layout(scroll: i32) -> Layout {
        Layout::new(ViewState { width: 600, height: 500, zoom: 0, scroll, extended_field: false })
    }

    #[test]
    fn the_thumb_rests_at_the_bottom_of_the_track_at_the_start_of_the_chart() {
        let bar = ScrollBar::new(600, &layout(0), 0, 0);
        assert_eq!(bar.up, (582, 0, 600, 16));
        assert_eq!(bar.down, (582, 484, 600, 500));
        assert_eq!(bar.track, (582, 20, 600, 480));
        // The view shows 5000 of 12500 ticks, so the thumb is two fifths of the 460 pixel track.
        assert_eq!(bar.thumb, (586, 296, 596, 480));
    }

    #[test]
    fn every_part_of_the_bar_is_told_apart() {
        let bar = ScrollBar::new(600, &layout(0), 0, 23040);
        assert_eq!(bar.part_at(590, 8), Some(Part::Up));
        assert_eq!(bar.part_at(590, 490), Some(Part::Down));
        assert_eq!(bar.part_at(583, bar.thumb.1), Some(Part::Thumb));
        assert_eq!(bar.part_at(590, bar.thumb.1 - 1), Some(Part::Above));
        assert_eq!(bar.part_at(590, 18), Some(Part::Bar));
        assert_eq!(bar.part_at(581, 100), None);
        let scrolled = ScrollBar::new(600, &layout(9600), 9600, 23040);
        assert_eq!(scrolled.part_at(590, scrolled.thumb.3), Some(Part::Below));
    }

    #[test]
    fn arrows_scroll_by_a_line_and_the_track_by_a_view() {
        let bar = ScrollBar::new(600, &layout(9600), 9600, 23040);
        assert_eq!(bar.stepped(Part::Up), Some(9840));
        assert_eq!(bar.stepped(Part::Down), Some(9360));
        assert_eq!(bar.stepped(Part::Above), Some(14600));
        assert_eq!(bar.stepped(Part::Below), Some(4600));
        assert_eq!(bar.stepped(Part::Thumb), None);
        // Up stops at the end of the range, down runs a view past the start of the chart.
        assert_eq!(ScrollBar::new(600, &layout(23000), 23000, 23040).stepped(Part::Up), Some(23040));
        assert_eq!(ScrollBar::new(600, &layout(0), 0, 0).stepped(Part::Below), Some(-5000));
    }

    #[test]
    fn the_thumb_follows_the_pointer_and_jumps_back_from_too_far_aside() {
        let bar = ScrollBar::new(600, &layout(0), 0, 0);
        assert_eq!(bar.dragged(590, 4, 590, 300), Some(0));
        assert_eq!(bar.dragged(590, 4, 590, 162), Some(3750));
        assert_eq!(bar.dragged(590, 4, 490, 0), Some(7500));
        assert_eq!(bar.dragged(590, 4, 489, 162), None);
    }

    #[test]
    fn the_range_reaches_a_step_past_the_chart_in_whole_steps() {
        assert_eq!(range(0), 23040);
        assert_eq!(range(23039), 23040);
        assert_eq!(range(23040), 46080);
        assert_eq!(furthest(0, &layout(0)), 7500);
        assert_eq!(furthest(23040, &layout(0)), 23040);
    }

    #[test]
    fn the_thumb_and_cursor_mark_hold_still_while_the_view_scrolls() {
        let at = |scroll| ScrollBar::new(600, &layout(scroll), scroll, 46080);
        let (start, end) = (at(0), at(46080));
        assert_eq!(start.thumb.3 - start.thumb.1, end.thumb.3 - end.thumb.1);
        for scroll in [0, 9600, 21020, 30000, 46080] {
            assert_eq!(at(scroll).tick_y(5770), start.tick_y(5770));
        }
    }

    #[test]
    fn a_drag_scrolls_faster_the_further_it_leaves_the_view() {
        assert_eq!(edge_part(-20, 500), None);
        assert_eq!(edge_part(-21, 500), Some(Part::Up));
        assert_eq!(edge_part(-151, 500), Some(Part::Above));
        assert_eq!(edge_part(520, 500), None);
        assert_eq!(edge_part(521, 500), Some(Part::Down));
        assert_eq!(edge_part(651, 500), Some(Part::Below));
    }

    #[test]
    fn a_tick_is_marked_where_the_thumb_would_show_it() {
        let bar = ScrollBar::new(600, &layout(0), 0, 0);
        assert_eq!(bar.tick_y(-480), 480);
        assert_eq!(bar.tick_y(5770), 250);
    }
}
