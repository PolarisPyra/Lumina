//! Curved scroll-speed changes: Insert > Curved Scroll Speed Change Event (dialog 585).
//!
//! The dialog (`CDialogInsertCurvedTimelineSpeedEvent`) shapes the speed over one 4/4 bar with a
//! cubic Bézier curve from (0, 0) to (1, 1) through the control points A and B. X is the time
//! across the bar and Y blends the begin value into the end value. Confirm samples the curve at
//! `division + 2` evenly spaced parameters (`FUN_14003c200`) and sets one scroll-speed change at
//! each sample; see `docs/editing.md`.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Chart, Tick};

use crate::events;
use crate::{Object, Selection};

/// Ticks the curve's X spans from 0 to 1 (`DAT_140398750`), one 4/4 bar.
pub const CURVE_TICKS: f64 = 1920.0;
/// Lowest and highest division the dialog keeps (`FUN_14003c6a0`, and the up-down control's
/// range in `FUN_14003c130`).
pub const DIVISION_RANGE: (i32, i32) = (1, 30);
/// What the dialog opens with (`FUN_14003add0`): the time of the control points A and B, and
/// the division.
const DEFAULT_A_TIME: f64 = 0.42;
const DEFAULT_B_TIME: f64 = 0.58;
const DEFAULT_DIVISION: i32 = 10;


/// A point of the curve's unit square; X is time and Y the blend from begin to end value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    /// Time across the bar, 0 at the cursor and 1 one bar later.
    pub x: f64,
    /// Blend of the speed, 0 for the begin value and 1 for the end value.
    pub y: f64,
}

impl CurvePoint {
    /// The point at (`x`, `y`).
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn lerp(self, to: Self, t: f64) -> Self {
        // The order of the terms is Margrete's (`FUN_140008fe0`), which keeps the rounding.
        Self::new(t * to.x + (1.0 - t) * self.x, t * to.y + (1.0 - t) * self.y)
    }
}

/// An easing the Template list offers, with its two control points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Template {
    /// The name in the list.
    pub name: &'static str,
    /// Control point A.
    pub a: CurvePoint,
    /// Control point B.
    pub b: CurvePoint,
}

const fn template(name: &'static str, a: (f64, f64), b: (f64, f64)) -> Template {
    Template { name, a: CurvePoint::new(a.0, a.1), b: CurvePoint::new(b.0, b.1) }
}

/// The Template list after its empty first entry (the table at `0x1403f2820`, 40 bytes per
/// entry: name, A.x, A.y, B.x, B.y).
pub const TEMPLATES: [Template; 12] = [
    template("InSine", (0.12, 0.0), (0.39, 0.0)),
    template("OutSine", (0.61, 1.0), (0.88, 1.0)),
    template("InOutSine", (0.37, 0.0), (0.63, 1.0)),
    template("InCubic", (0.32, 0.0), (0.67, 0.0)),
    template("OutCubic", (0.33, 1.0), (0.68, 1.0)),
    template("InOutCubic", (0.65, 0.0), (0.35, 1.0)),
    template("InQuint", (0.64, 0.0), (0.78, 0.0)),
    template("OutQuint", (0.22, 1.0), (0.36, 1.0)),
    template("InOutQuint", (0.83, 0.0), (0.17, 1.0)),
    template("InCirc", (0.55, 0.0), (1.0, 0.45)),
    template("OutCirc", (0.0, 0.55), (0.45, 1.0)),
    template("InOutCirc", (0.85, 0.0), (0.15, 1.0)),
];

/// The values of dialog 585.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedCurve {
    /// Speed at the start of the curve.
    pub begin: f64,
    /// Control point A.
    pub a: CurvePoint,
    /// Control point B.
    pub b: CurvePoint,
    /// Speed at the end of the curve.
    pub end: f64,
    /// Number of changes between the first and the last; the dialog keeps it within
    /// [`DIVISION_RANGE`].
    pub division: i32,
}

impl Default for SpeedCurve {
    /// The values the dialog opens with (`FUN_14003add0`): the speed falls from 1 to 0.
    fn default() -> Self {
        Self { begin: 1.0, a: CurvePoint::new(DEFAULT_A_TIME, 0.0), b: CurvePoint::new(DEFAULT_B_TIME, 1.0), end: 0.0, division: DEFAULT_DIVISION }
    }
}

impl SpeedCurve {
    /// The point of the curve at parameter `t` in 0..=1 (`FUN_140008fe0`, de Casteljau).
    #[must_use]
    pub fn at(&self, t: f64) -> CurvePoint {
        let mut points = vec![CurvePoint::new(0.0, 0.0), self.a, self.b, CurvePoint::new(1.0, 1.0)];
        while points.len() > 1 {
            points = points.windows(2).map(|pair| pair[0].lerp(pair[1], t)).collect();
        }
        points[0]
    }

    /// The curve's points at the `division + 2` parameters `i / (division + 1)`.
    #[must_use]
    pub fn samples(&self) -> Vec<CurvePoint> {
        let steps = self.division + 1;
        (0..=steps).map(|i| self.at(f64::from(i) / f64::from(steps))).collect()
    }

    /// The scroll-speed changes Confirm sets, as tick offsets from the cursor and speeds
    /// (`FUN_14003c200`).
    ///
    /// # Examples
    ///
    /// ```
    /// use lumina_editing::curve::SpeedCurve;
    ///
    /// let curve = SpeedCurve { begin: 1.0, end: 2.0, division: 1, ..SpeedCurve::default() };
    /// assert_eq!(curve.changes(), [(0, 1.0), (960, 1.5), (1920, 2.0)]);
    /// ```
    #[must_use]
    pub fn changes(&self) -> Vec<(i32, f64)> {
        self.samples()
            .into_iter()
            .map(|point| {
                #[expect(clippy::cast_possible_truncation, reason = "Margrete truncates the tick to an int")]
                let offset = (point.x * CURVE_TICKS) as i32;
                (offset, (1.0 - point.y) * self.begin + point.y * self.end)
            })
            .collect()
    }
}

/// Sets the changes of `curve` on `timeline` from `cursor` on and returns them as a selection
/// (`FUN_1400df9f0` case 0x8122).
///
/// Each change goes through [`events::set_scroll_speed`], so one already at a tick takes the new
/// speed. The selection lists each change once, in the order of the samples.
pub fn insert(chart: &mut Chart, cursor: Tick, timeline: i32, curve: &SpeedCurve) -> Selection {
    let ticks: Vec<Tick> = curve
        .changes()
        .into_iter()
        .map(|(offset, speed)| {
            let tick = Tick(cursor.0 + offset);
            events::set_scroll_speed(chart, tick, timeline, speed);
            tick
        })
        .collect();
    let list = &chart.events.scroll_speeds;
    ticks
        .into_iter()
        .filter_map(|tick| list.iter().position(|e| e.tick == tick && e.timeline == timeline).map(Object::ScrollSpeed))
        .collect()
}
