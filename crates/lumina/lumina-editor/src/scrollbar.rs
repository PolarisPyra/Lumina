//! How the chart view scrolls: by a line, by a view and past its edges during a drag.
//!
//! Margrete draws a scroll bar along the right edge of the chart view. The port draws none, as
//! the wheel, the keys and the drags already scroll the view, but it keeps the bar's steps: the
//! scrolling from the `WM_VSCROLL` handler `FUN_1400dda10` and `CMouseActionScrollVert`. All
//! values are whole ticks, as in the original. See "Scroll bar" in `docs/rendering.md` §5.

// Rust guideline compliant 2026-10-09

use crate::layout::Layout;

/// Ticks above the scroll position the scroll range always covers, in view spans
/// (`DAT_140398688`).
const SPARE_SPANS: f64 = 1.5;
/// Ticks the scroll range is rounded up to and reaches past the chart (Margrete grows its range
/// by this step, `0x5a00`).
const RANGE_STEP: i32 = 0x5a00;

/// A step of Margrete's scroll bar, by the hit kind Margrete gives the part clicked for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A page up, a click on the track above the thumb (kind `0x12`).
    Above,
    /// A page down, a click on the track below the thumb (kind `0x13`).
    Below,
    /// A line up, the arrow button at the top (kind `0x14`).
    Up,
    /// A line down, the arrow button at the bottom (kind `0x15`).
    Down,
}

/// What the view scrolls over, for stepping it.
///
/// Positions count ticks down from the top of the scroll range, as the original's bar does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollSteps {
    /// Ticks the bar covers: the view span and the scroll range.
    total: i32,
    /// Ticks the view shows.
    span: i32,
    /// Scroll position of the view, never negative.
    scroll: i32,
    /// Ticks the view shows below the scroll position.
    margin: i32,
}

impl ScrollSteps {
    /// The steps of a view laid out as `layout`, scrolled to `scroll` with the scroll range `range`.
    #[must_use]
    pub fn new(layout: &Layout, scroll: i32, range: i32) -> Self {
        let span = layout.span;
        let scroll = scroll.max(0);
        let total = (f64::from(span) + f64::from(range).max(f64::from(span) * SPARE_SPANS)) as i32;
        Self {
            total,
            span,
            scroll,
            margin: scroll - layout.bottom_tick,
        }
    }

    /// Scroll position after a step `part`.
    ///
    /// A line is half of what the view shows below the scroll position and a page what the view
    /// shows. The result is below zero when the view would pass the start of the chart.
    #[must_use]
    pub fn stepped(&self, part: Part) -> i32 {
        let line = self.margin / 2;
        let position = self.total - self.span - self.scroll;
        let position = match part {
            Part::Up => (position - line).max(0),
            Part::Above => (position - self.span).max(0),
            Part::Down if position + line < self.total => position + line,
            Part::Below if position + self.span < self.total => position + self.span,
            Part::Down | Part::Below => self.total,
        };
        self.total - self.span - position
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

/// The furthest scroll position the view reaches with the scroll range `range`.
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
        Layout::new(ViewState {
            width: 600,
            height: 500,
            zoom: 0,
            scroll,
            extended_field: false,
        })
    }

    #[test]
    fn lines_and_pages_step_by_half_the_margin_and_by_a_view() {
        let steps = ScrollSteps::new(&layout(9600), 9600, 23040);
        assert_eq!(steps.stepped(Part::Up), 9840);
        assert_eq!(steps.stepped(Part::Down), 9360);
        assert_eq!(steps.stepped(Part::Above), 14600);
        assert_eq!(steps.stepped(Part::Below), 4600);
        // Up stops at the end of the range, down runs a view past the start of the chart.
        assert_eq!(
            ScrollSteps::new(&layout(23000), 23000, 23040).stepped(Part::Up),
            23040
        );
        assert_eq!(
            ScrollSteps::new(&layout(0), 0, 0).stepped(Part::Below),
            -5000
        );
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
    fn a_drag_scrolls_faster_the_further_it_leaves_the_view() {
        assert_eq!(edge_part(-20, 500), None);
        assert_eq!(edge_part(-21, 500), Some(Part::Up));
        assert_eq!(edge_part(-151, 500), Some(Part::Above));
        assert_eq!(edge_part(520, 500), None);
        assert_eq!(edge_part(521, 500), Some(Part::Down));
        assert_eq!(edge_part(651, 500), Some(Part::Below));
    }
}
