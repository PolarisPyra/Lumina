//! The splitter of View > Split View: MFC's `CSplitterWnd` as Margrete creates it.
//!
//! `OnCreateClient` (`0x1400e9b20`) creates a dynamic splitter of one row and two columns
//! whose panes are at least 100 pixels wide. The rules here are MFC's own: `SplitColumn`,
//! `_AfxCanSplitRowCol`, `_AfxLayoutRowCol`, `TrackColumnSize` and `StartTracking`, with the
//! sizes MFC uses on current Windows. All x values are pixels from the left edge of the
//! splitter. See "Split View" in `docs/rendering.md`.

// Rust guideline compliant 2026-10-09

/// Narrowest pane (`CSize(100, 100)` given to `CSplitterWnd::Create`).
pub const MIN_PANE: i32 = 100;
/// Border drawn around each pane (`m_cxBorder`).
pub const BORDER: i32 = 2;
/// Space between the panes, their facing borders included (`m_cxSplitterGap`, also the width
/// of the bar, `m_cxSplitter`).
pub const GAP: i32 = 7;
/// Width of the tracker of a dragged bar, measured under Wine.
pub const TRACKER: i32 = 4;
/// How far into the bar the tracker starts, measured under Wine; the bar goes back this far
/// from the tracker when it is released.
const TRACKER_INSET: i32 = 1;
/// The border MFC gives back to the left pane when the right one does not fit
/// (`afxData.cxBorder2`).
const SHARED_BORDER: i32 = 2;

/// Width of the left pane when Split View divides a splitter `width` pixels wide, or `None`
/// when either pane would be narrower than [`MIN_PANE`].
///
/// Margrete asks for half the width of the frame's client area (`FUN_1400ead30`), which the
/// splitter fills, and `SplitColumn` takes a border off it.
#[must_use]
pub fn split_at(width: i32) -> Option<i32> {
    let before = width / 2 - BORDER;
    let after = inside(width) - before - GAP;
    (before >= MIN_PANE && after >= MIN_PANE).then_some(before)
}

/// Widths of the left and right panes of a splitter `width` pixels wide whose left pane asks
/// for `ideal` (`_AfxLayoutRowCol`). A width of 0 hides the pane.
///
/// The right pane takes what is left. When that is narrower than [`MIN_PANE`], it is hidden
/// and the left pane grows over it.
#[must_use]
pub fn columns(width: i32, ideal: i32) -> (i32, i32) {
    let mut size = inside(width);
    if size == 0 {
        return (0, 0);
    }
    let mut left = if ideal < MIN_PANE { 0 } else { ideal };
    if left != 0 {
        if size < left {
            left = size;
            size = 0;
        } else {
            size -= left;
        }
    }
    if size > GAP {
        size -= GAP;
    } else {
        left += size;
        if left > GAP - SHARED_BORDER {
            left -= GAP - SHARED_BORDER;
        }
        size = 0;
    }
    if size == 0 {
        (left, 0)
    } else if size < MIN_PANE {
        (left + size + SHARED_BORDER, 0)
    } else {
        (left, size)
    }
}

/// Where the bar between panes `left` wide starts.
#[must_use]
pub fn bar_x(left: i32) -> i32 {
    BORDER + left
}

/// Where the tracker is when the bar between panes `left` wide is pressed.
#[must_use]
pub fn tracker_start(left: i32) -> i32 {
    bar_x(left) + TRACKER_INSET
}

/// Where the tracker of a dragged bar goes for the pointer at `x`: centered on it, kept inside
/// the splitter's borders. Measured under Wine, as is that it does not depend on where in the
/// bar the button was pressed.
#[must_use]
pub fn tracker_x(x: i32, width: i32) -> i32 {
    (x - TRACKER / 2).min(width - BORDER - TRACKER).max(BORDER)
}

/// What releasing the bar with its tracker at `x` does to panes `left` and `right` wide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    /// The left pane asks for this width from now on.
    Resize(i32),
    /// The left pane is too narrow and goes away (`DeleteColumn(0)`).
    CloseLeft,
    /// The right pane is too narrow and goes away (`DeleteColumn(1)`).
    CloseRight,
}

/// The end of a drag of the bar (`TrackColumnSize`).
#[must_use]
pub fn track(x: i32, (left, right): (i32, i32)) -> Track {
    let ideal = x - TRACKER_INSET - BORDER;
    if ideal < MIN_PANE {
        Track::CloseLeft
    } else if left + right < ideal + MIN_PANE {
        Track::CloseRight
    } else {
        Track::Resize(ideal)
    }
}

/// Width inside the splitter's borders (`GetInsideRect`).
fn inside(width: i32) -> i32 {
    (width - 2 * BORDER).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_split_halves_the_splitter_as_measured_under_wine() {
        // The original's splitter, 792 pixels wide, split into panes of 394 and 387 pixels.
        let left = split_at(792).unwrap();
        assert_eq!(left, 394);
        assert_eq!(columns(792, left), (394, 387));
        assert_eq!(bar_x(394), 396);
    }

    #[test]
    fn no_split_leaves_a_pane_under_the_minimum() {
        // The right pane is the narrower: 217 leaves 106 and 100, 216 only 99 to the right.
        assert_eq!(split_at(217), Some(106));
        assert_eq!(split_at(216), None);
    }

    #[test]
    fn a_narrow_right_pane_is_hidden_and_the_left_one_takes_its_room() {
        // 4 border + 394 + 7 gap + 99 leaves 99 to the right pane.
        assert_eq!(columns(504, 394), (394 + 99 + 2, 0));
        assert_eq!(columns(505, 394), (394, 100));
    }

    #[test]
    fn a_left_pane_wider_than_the_splitter_shrinks_to_it() {
        // 300 inside: the left pane takes it all, less the gap but the shared border.
        assert_eq!(columns(304, 394), (295, 0));
    }

    #[test]
    fn the_tracker_follows_the_pointer_inside_the_borders() {
        // Measured under Wine on a splitter 792 pixels wide.
        assert_eq!(tracker_start(241), 244);
        assert_eq!(tracker_x(246, 792), 244);
        assert_eq!(tracker_x(-50, 792), 2);
        assert_eq!(tracker_x(1000, 792), 786);
    }

    #[test]
    fn releasing_the_bar_resizes_or_closes_a_pane() {
        // Measured under Wine: the tracker at 244 leaves a left pane of 241, at 103 one of 100,
        // and at 102 the left pane closes.
        let panes = (394, 387);
        assert_eq!(track(tracker_start(394), panes), Track::Resize(394));
        assert_eq!(track(244, panes), Track::Resize(241));
        assert_eq!(track(103, panes), Track::Resize(100));
        assert_eq!(track(102, panes), Track::CloseLeft);
        assert_eq!(track(684, panes), Track::Resize(681));
        assert_eq!(track(685, panes), Track::CloseRight);
    }
}
