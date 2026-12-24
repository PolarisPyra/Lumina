//! Geometry of the chart view, ported from Margrete's `FUN_14001b080`.
//!
//! All values are whole pixels and ticks, as in the original. See `docs/rendering.md` §2.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::MAX_AIR_HEIGHT;

/// Highest zoom level; every level above 8 behaves like this one.
pub const MAX_ZOOM: i32 = 9;

/// Width of the view an ordinary chart is laid out for (`400`).
const BASE_WIDTH: i32 = 400;
/// Width of the view a chart with the extended field is laid out for (`800`).
const BASE_WIDTH_EXTENDED: i32 = 800;
/// Width the side view adds to the base width (`0x108`).
const SIDE_EXTRA: i32 = 0x108;
/// Distance from the left edge of the laid-out block to the field (`0x148`).
const FIELD_OFFSET: i32 = 0x148;
/// What the field is narrower than the base width by (`0x80`).
const FIELD_INSET: i32 = 0x80;
/// Distance from the right edge of the side view to the field (`0x58`).
const SIDE_GAP: i32 = 0x58;
/// Narrowest field of a view too small for the side view (`100`).
const MIN_FIELD_WIDTH: i32 = 100;
/// Ticks shown below the scroll position at zoom level 0; always 48 pixels.
const BOTTOM_MARGIN: i32 = 480;
/// Smallest tick span of the view.
const MIN_SPAN: i32 = 10;
/// AIR heights the pointer picks in the side view are multiples of this (`DAT_1403986d0`).
pub const HEIGHT_STEP: i32 = 10;
/// Number of lanes; the extended field adds as many on either side.
const LANES: f32 = 16.0;
/// Equal parts of the extended field; the ordinary lanes are the middle one.
const EXTENDED_FIELD_PARTS: i32 = 3;
/// Ticks that [`zoom_divisor`] gives the pixels of.
const ZOOM_DIVISOR_TICKS: i32 = 10;

/// What the view shows of a chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewState {
    /// Width of the view in pixels.
    pub width: i32,
    /// Height of the view in pixels.
    pub height: i32,
    /// Zoom level, `0..=MAX_ZOOM`.
    pub zoom: i32,
    /// Tick at the scroll position, 48 pixels above the bottom edge.
    pub scroll: i32,
    /// Whether the chart uses the extended field.
    pub extended_field: bool,
}

/// Pixels per ten ticks at a zoom level.
#[must_use]
pub fn zoom_divisor(zoom: i32) -> i32 {
    match zoom {
        ..=0 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => 10,
        6 => 20,
        7 => 40,
        8 => 80,
        _ => 160,
    }
}

/// Ticks the view shows below the scroll position at a zoom level; always 48 pixels.
#[must_use]
pub fn bottom_margin(zoom: i32) -> i32 {
    BOTTOM_MARGIN / zoom_divisor(zoom)
}

/// Where the parts of the chart view are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Left and right edge of lanes 0 and 16.
    pub lanes: (i32, i32),
    /// Left and right edge of the whole field; wider than `lanes` for the extended field.
    pub field: (i32, i32),
    /// Left and right edge of the side view, when the view is wide enough for one.
    pub side: Option<(i32, i32)>,
    /// Height of the view.
    pub height: i32,
    /// Tick at the bottom edge.
    pub bottom_tick: i32,
    /// Ticks between the bottom and the top edge.
    pub span: i32,
}

impl Layout {
    /// Lays the view out.
    #[must_use]
    pub fn new(state: ViewState) -> Self {
        let base = if state.extended_field {
            BASE_WIDTH_EXTENDED
        } else {
            BASE_WIDTH
        };
        let (left, right, side) = if state.width >= base + SIDE_EXTRA {
            #[expect(
                clippy::manual_midpoint,
                reason = "half the laid-out width, written as Margrete computes it"
            )]
            let left = state.width / 2 - (base + SIDE_EXTRA) / 2 + FIELD_OFFSET;
            (
                left,
                left + base - FIELD_INSET,
                Some((left - FIELD_OFFSET, left - SIDE_GAP)),
            )
        } else {
            let width = (state.width.min(base) - FIELD_INSET).max(MIN_FIELD_WIDTH);
            let left = state.width / 2 - width / 2;
            (left, left + width, None)
        };
        let lanes = if state.extended_field {
            let third = (right - left) / EXTENDED_FIELD_PARTS;
            (left + third, right - third)
        } else {
            (left, right)
        };
        let divisor = zoom_divisor(state.zoom);
        let bottom_tick = state.scroll.max(0) - bottom_margin(state.zoom);
        Self {
            lanes,
            field: (left, right),
            side,
            height: state.height,
            bottom_tick,
            span: (state.height * ZOOM_DIVISOR_TICKS / divisor).max(MIN_SPAN),
        }
    }

    /// Tick at the top edge.
    #[must_use]
    pub fn top_tick(&self) -> i32 {
        self.bottom_tick + self.span
    }

    /// Whether `tick` is inside the view.
    #[must_use]
    pub fn shows(&self, tick: i32) -> bool {
        (self.bottom_tick..=self.top_tick()).contains(&tick)
    }

    /// Vertical pixel of `tick`, rounded as Margrete does.
    #[must_use]
    pub fn y(&self, tick: i32) -> i32 {
        let t = f64::from(tick - self.bottom_tick) / f64::from(self.span);
        (f64::from(self.height) * (1.0 - t)).round() as i32
    }

    /// Vertical position of a tick that may lie between two whole ticks, before rounding.
    #[must_use]
    pub fn y_exact(&self, tick: f64) -> f64 {
        let t = (tick - f64::from(self.bottom_tick)) / f64::from(self.span);
        f64::from(self.height) * (1.0 - t)
    }

    /// Horizontal pixel of an AIR height in the side view, where `0.0` is the ground.
    ///
    /// The ground is the right edge of the side view, next to the field.
    #[must_use]
    pub fn side_x(&self, fraction: f64) -> Option<i32> {
        let (left, right) = self.side?;
        Some(((1.0 - fraction) * f64::from(right) + f64::from(left) * fraction).round() as i32)
    }

    /// AIR height at the horizontal pixel `x` of the side view (`FUN_140010460`).
    ///
    /// The height is kept within the range and cut to a multiple of [`HEIGHT_STEP`].
    #[must_use]
    pub fn height_at(&self, x: i32) -> Option<i32> {
        let (left, right) = self.side?;
        #[expect(
            clippy::cast_precision_loss,
            reason = "pixels are far below the 2^24 limit of f32"
        )]
        let share = (x - right) as f32 / (left - right) as f32;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the share is clamped to the height range"
        )]
        let height = (f64::from(share) * f64::from(MAX_AIR_HEIGHT))
            .clamp(0.0, f64::from(MAX_AIR_HEIGHT))
            .floor() as i32;
        Some(height / HEIGHT_STEP * HEIGHT_STEP)
    }

    /// Horizontal position of a lane fraction, where `0.0` is lane 0 and `1.0` is lane 16.
    #[must_use]
    pub fn x(&self, fraction: f64) -> f64 {
        (1.0 - fraction) * f64::from(self.lanes.0) + f64::from(self.lanes.1) * fraction
    }

    /// Lane under the horizontal pixel `x`, kept inside the field (`FUN_140010460`).
    ///
    /// The result is fractional. The last lane the pointer reaches is one short of the right
    /// edge, so that a note one lane wide placed there stays inside the field.
    #[must_use]
    pub fn lane_at(&self, x: i32) -> f32 {
        let (min, max) = if self.field == self.lanes {
            (0.0, LANES)
        } else {
            (-LANES, LANES * 2.0)
        };
        self.raw_lane_at(x).max(min).min(max - 1.0)
    }

    /// Lane under the horizontal pixel `x`, fractional and anywhere, even outside the field
    /// (`FUN_140010460`, its field `+0xc`).
    #[must_use]
    pub fn raw_lane_at(&self, x: i32) -> f32 {
        (f64::from(x - self.lanes.0) / f64::from(self.lanes.1 - self.lanes.0) * f64::from(LANES))
            as f32
    }

    /// Tick at the vertical pixel `y`, never below tick 0 (`FUN_140010460`).
    #[must_use]
    pub fn tick_at(&self, y: i32) -> i32 {
        let t = 1.0 - f64::from(y) / f64::from(self.height);
        ((f64::from(self.bottom_tick) + f64::from(self.span) * t).round() as i32).max(0)
    }

    /// Scroll position that puts `tick` at the vertical pixel `y`, or `None` outside the view.
    ///
    /// `divisor` is the zoom divisor the view is laid out with. Ctrl+wheel uses it to keep the
    /// tick under the pointer in place (`FUN_1400e3060`).
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "single precision, as Margrete computes it"
    )]
    pub fn scroll_showing(&self, tick: i32, y: i32, divisor: i32) -> Option<i32> {
        let height = self.height as f32;
        let above = (y as f32 - height) / (0.0 - height);
        let scroll = f64::from(tick as f32 - self.span as f32 * above)
            + f64::from(BOTTOM_MARGIN) / f64::from(divisor);
        (0.0..=1.0).contains(&above).then_some(scroll as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(width: i32, zoom: i32, scroll: i32) -> ViewState {
        ViewState {
            width,
            height: 600,
            zoom,
            scroll,
            extended_field: false,
        }
    }

    #[test]
    fn wide_view_has_a_272_pixel_field_and_a_side_view() {
        let layout = Layout::new(state(1000, 0, 0));
        // 1000 / 2 - 664 / 2 + 328
        assert_eq!(layout.field, (496, 768));
        assert_eq!(layout.lanes, layout.field);
        assert_eq!(layout.side, Some((168, 408)));
    }

    #[test]
    fn a_tick_stays_under_the_pointer_when_the_zoom_changes() {
        let state = ViewState {
            width: 600,
            height: 500,
            zoom: 0,
            scroll: 0,
            extended_field: false,
        };
        let tick = Layout::new(state).tick_at(250);
        assert_eq!(tick, 2020);
        let closer = Layout::new(ViewState { zoom: 1, ..state });
        let scroll = closer.scroll_showing(tick, 250, zoom_divisor(1));
        assert_eq!(scroll, Some(1010));
        assert_eq!(
            Layout::new(ViewState {
                zoom: 1,
                scroll: 1010,
                ..state
            })
            .tick_at(250),
            tick
        );
        assert_eq!(closer.scroll_showing(tick, 501, zoom_divisor(1)), None);
    }

    #[test]
    fn side_view_heights_come_in_steps_of_ten() {
        let layout = Layout::new(state(1000, 0, 0));
        // 240 pixels show 360 heights, so a pixel is one and a half.
        assert_eq!(layout.height_at(408), Some(0));
        assert_eq!(layout.height_at(401), Some(10));
        assert_eq!(layout.height_at(288), Some(180));
        assert_eq!(layout.height_at(100), Some(360));
        assert_eq!(layout.height_at(500), Some(0));
        assert_eq!(Layout::new(state(300, 0, 0)).height_at(100), None);
    }

    #[test]
    fn side_view_runs_from_its_right_edge_to_its_left_edge() {
        let layout = Layout::new(state(1000, 0, 0));
        assert_eq!(layout.side_x(0.0), Some(408));
        assert_eq!(layout.side_x(0.5), Some(288));
        assert_eq!(layout.side_x(1.0), Some(168));
        assert_eq!(Layout::new(state(300, 0, 0)).side_x(0.5), None);
    }

    #[test]
    fn exact_row_agrees_with_the_rounded_row() {
        let layout = Layout::new(state(1000, 3, 960));
        for tick in [layout.bottom_tick, 960, 1003, layout.top_tick()] {
            assert_eq!(
                layout.y_exact(f64::from(tick)).round() as i32,
                layout.y(tick)
            );
        }
    }

    #[test]
    fn pointer_maps_back_to_lanes_and_ticks() {
        let layout = Layout::new(state(1000, 0, 0));
        assert_eq!(layout.lane_at(496), 0.0);
        assert_eq!(layout.lane_at(496 + 17 * 5), 5.0);
        assert_eq!(layout.lane_at(0), 0.0);
        assert_eq!(layout.lane_at(999), 15.0);
        let extended = Layout::new(ViewState {
            extended_field: true,
            ..state(1200, 0, 0)
        });
        assert_eq!(extended.lane_at(0), -16.0);
        assert_eq!(extended.lane_at(1199), 31.0);
        // Without the limits, a pixel left of the field is left of lane 0.
        assert_eq!(layout.raw_lane_at(496 - 17), -1.0);
        assert_eq!(layout.raw_lane_at(768 + 17), 17.0);
        // A pixel is ten ticks at zoom level 0.
        for tick in [0, 240, 1000] {
            assert_eq!(layout.tick_at(layout.y(tick)), tick);
        }
        // Below tick 0, which is 48 pixels above the bottom edge.
        assert_eq!(layout.tick_at(599), 0);
    }

    #[test]
    fn narrow_view_centers_a_smaller_field() {
        let layout = Layout::new(state(300, 0, 0));
        // 300 / 2 - (300 - 128) / 2
        assert_eq!(layout.field, (64, 236));
        assert_eq!(layout.side, None);
        assert_eq!(Layout::new(state(120, 0, 0)).field, (10, 110));
    }

    #[test]
    fn extended_field_puts_the_lanes_in_the_middle_third() {
        let layout = Layout::new(ViewState {
            extended_field: true,
            ..state(1200, 0, 0)
        });
        assert_eq!(layout.field, (396, 1068));
        assert_eq!(layout.lanes, (620, 844));
    }

    #[test]
    fn scroll_position_sits_48_pixels_above_the_bottom() {
        // At the highest level the whole-tick span no longer divides the height evenly.
        for zoom in 0..MAX_ZOOM {
            let layout = Layout::new(state(1000, zoom, 1920));
            assert_eq!(layout.y(1920), 600 - 48, "zoom {zoom}");
        }
    }

    #[test]
    fn span_follows_the_zoom_level() {
        assert_eq!(Layout::new(state(1000, 0, 0)).span, 6000);
        assert_eq!(Layout::new(state(1000, 5, 0)).span, 600);
        assert_eq!(Layout::new(state(1000, 12, 0)).span, 37);
        assert_eq!(Layout::new(state(1000, -3, -50)).bottom_tick, -480);
    }
}
