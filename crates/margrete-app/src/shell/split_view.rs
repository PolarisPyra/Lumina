//! View > Split View: a second chart view beside the first, as MFC's splitter shows it.
//!
//! The shell's own view fields always belong to the active view; the other view's are kept
//! here and swapped in when it becomes active. See [`crate::split`] for the splitter's rules
//! and "Split View" in `docs/rendering.md`.

// Rust guideline compliant 2026-10-09

use std::cell::Cell;
use std::mem;
use std::rc::Rc;

use gpui::{Bounds, Pixels, Point, Window};
use margrete_edit::Selection;
use margrete_model::Chart;

use super::Shell;
use crate::hit::ImageEnd;
use crate::pen;
use crate::scrollbar::Part;
use crate::split::{self, Track};
use crate::view_cursor::ViewCursor;

/// The view state of the chart view that is not active.
#[derive(Debug)]
pub(super) struct Pane {
    pub(super) selection: Selection,
    pub(super) selection_by_toggle: bool,
    pub(super) zoom: i32,
    pub(super) scroll: i32,
    pub(super) scroll_range: i32,
    pub(super) cursor: i32,
    pub(super) note_width: i32,
    pub(super) wheel: i32,
    pub(super) view_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub(super) bar_part: Option<Part>,
    pub(super) hot_image: Option<(usize, Option<ImageEnd>)>,
    pub(super) hover: ViewCursor,
    /// The chart the selection names objects of. Every edit gives the shell a new chart while
    /// this one is held, so a different pointer tells that the selection must follow the edit.
    chart: Rc<Chart>,
}

/// The two views of a split window.
#[derive(Debug)]
pub(super) struct Split {
    /// Width the left view asks for (`m_pColInfo[0].nIdealSize`).
    pub(super) ideal: i32,
    /// The view that is not active.
    pub(super) other: Pane,
    /// Whether the right view is the active one.
    pub(super) right_active: bool,
    /// Whether the bar is being dragged.
    pub(super) drag: bool,
    /// Where the tracker of the dragged bar is.
    pub(super) tracker: i32,
}

impl Shell {
    /// View > Split View (`FUN_1400ead30`): splits the window into two views or closes the
    /// right one. Neither happens while playing.
    ///
    /// The new right view starts with the left view's cursor, scroll and zoom; its other
    /// state is a new view's.
    pub(super) fn toggle_split(&mut self, window: &Window) {
        if self.playing() {
            return;
        }
        if self.split.is_some() {
            self.close_pane(true);
            return;
        }
        let Some(ideal) = split::split_at(self.splitter_width(window)) else { return };
        self.split = Some(Split {
            ideal,
            other: Pane {
                selection: Selection::default(),
                selection_by_toggle: false,
                zoom: self.zoom,
                scroll: self.scroll,
                // Not among the fields Margrete copies; see the shell's first value.
                scroll_range: 0,
                cursor: self.cursor,
                note_width: pen::DEFAULT_WIDTH,
                wheel: 0,
                view_bounds: Rc::default(),
                bar_part: None,
                hot_image: None,
                hover: ViewCursor::Arrow,
                chart: Rc::clone(&self.chart),
            },
            right_active: false,
            drag: false,
            tracker: 0,
        });
    }

    /// Makes the other view the active one.
    pub(super) fn swap_panes(&mut self) {
        self.refresh_other_pane();
        let Some(split) = self.split.as_mut() else { return };
        let other = &mut split.other;
        mem::swap(&mut self.selection, &mut other.selection);
        mem::swap(&mut self.selection_by_toggle, &mut other.selection_by_toggle);
        mem::swap(&mut self.zoom, &mut other.zoom);
        mem::swap(&mut self.scroll, &mut other.scroll);
        mem::swap(&mut self.scroll_range, &mut other.scroll_range);
        mem::swap(&mut self.cursor, &mut other.cursor);
        mem::swap(&mut self.note_width, &mut other.note_width);
        mem::swap(&mut self.wheel, &mut other.wheel);
        mem::swap(&mut self.view_bounds, &mut other.view_bounds);
        mem::swap(&mut self.bar_part, &mut other.bar_part);
        mem::swap(&mut self.hot_image, &mut other.hot_image);
        mem::swap(&mut self.hover, &mut other.hover);
        other.chart = Rc::clone(&self.chart);
        split.right_active = !split.right_active;
    }

    /// Runs `f` for the active view, then for the other one if the window is split. Margrete
    /// tells every view of the document what the player does (`FUN_1400eb150`), and Windows
    /// tells each view of the pointer moving over it.
    pub(super) fn each_view(&mut self, mut f: impl FnMut(&mut Self)) {
        f(self);
        if self.split.is_some() {
            self.swap_panes();
            f(self);
            self.swap_panes();
        }
    }

    /// Carries the other view's selection over the edits made since it was last looked at.
    ///
    /// Margrete's selection points to the objects themselves (`docs/rendering.md` §10), so the
    /// view goes on highlighting an object that an edit moved and, where it last was, one that
    /// an edit deleted, until an undo puts it back.
    pub(super) fn refresh_other_pane(&mut self) {
        let Some(split) = self.split.as_mut() else { return };
        let other = &mut split.other;
        if !Rc::ptr_eq(&other.chart, &self.chart) {
            other.selection.follow(&other.chart, &self.chart);
            other.chart = Rc::clone(&self.chart);
        }
    }

    /// Closes a view (`DeleteColumn`); the remaining one becomes active.
    fn close_pane(&mut self, right: bool) {
        if self.split.as_ref().is_some_and(|split| split.right_active == right) {
            self.swap_panes();
        }
        self.split = None;
    }

    /// Widths of the left and right views in the window as it is now.
    pub(super) fn columns(&self, window: &Window) -> Option<(i32, i32)> {
        self.split.as_ref().map(|split| split::columns(self.splitter_width(window), split.ideal))
    }

    /// Left button pressed on the bar between the views: starts dragging it, or on a double
    /// click closes the view that is not active (`CSplitterWnd::OnLButtonDblClk`).
    pub(super) fn on_bar_down(&mut self, clicks: usize, window: &Window) {
        let Some((left, _)) = self.columns(window) else { return };
        let Some(split) = self.split.as_mut() else { return };
        if clicks >= 2 {
            let right = !split.right_active;
            split.drag = false;
            self.close_pane(right);
            return;
        }
        split.tracker = split::tracker_start(left);
        split.drag = true;
    }

    /// Moves the tracker of the dragged bar; `false` if no bar is dragged.
    pub(super) fn drag_bar(&mut self, position: Point<Pixels>, window: &Window) -> bool {
        let width = self.splitter_width(window);
        let Some(split) = self.split.as_mut() else { return false };
        if !split.drag {
            return false;
        }
        split.tracker = split::tracker_x(f32::from(position.x) as i32, width);
        true
    }

    /// Ends a drag of the bar where its tracker is (`StopTracking`); `false` if no bar was
    /// dragged.
    pub(super) fn finish_bar(&mut self, window: &Window) -> bool {
        let Some(panes) = self.columns(window) else { return false };
        let Some(split) = self.split.as_mut() else { return false };
        if !mem::take(&mut split.drag) {
            return false;
        }
        match split::track(split.tracker, panes) {
            Track::Resize(ideal) => split.ideal = ideal,
            Track::CloseLeft => self.close_pane(false),
            Track::CloseRight => self.close_pane(true),
        }
        true
    }

    /// Width of the splitter, which fills the frame's client area left of the right panes.
    fn splitter_width(&self, window: &Window) -> i32 {
        (f32::from(window.viewport_size().width) - self.panes.right_width() - 2.0 * super::panes::DOCK_PAD) as i32
    }

    /// Whether `position` is in the active view.
    pub(super) fn in_active_view(&self, position: Point<Pixels>) -> bool {
        self.split.is_none() || self.view_bounds.get().contains(&position)
    }
}
