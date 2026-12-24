//! Insert > Curved SLIDE: interactive multi-point Cubic Bézier SLIDE & AIR-SLIDE editor.
//!
//! Pressing `R` (`Insert > Curved SLIDE`) creates a live Cubic Bézier SLIDE at the cursor — or
//! lifts the selected `SLIDE`s and `AIR-SLIDE`s (or, with nothing selected, the one under the
//! pointer) into the Bézier editor for reshaping. The chart context menu's Edit Curve (Bézier)
//! and `Alt+Double-Click` with the Pen tool lift a slide too.
//!
//! Features:
//! - Multi-point cubic Bézier chains with linked smooth tangents (hold `Alt` while dragging a
//!   tangent handle to break into a sharp corner; `Shift+Click` or `+` to insert an anchor via
//!   exact De Casteljau subdivision; `Alt+Click` an interior anchor or `Backspace` to remove it).
//! - Dragging the ribbon itself bends its segment; `Shift` while dragging a tangent handle snaps
//!   it to the tick grid and to clean vertical or horizontal angles. Dragged anchors snap to the
//!   begins and ends of nearby slides unless `Alt` is held.
//! - Committed slides keep their recipe ([`Recipes`]), so lifting one again restores its exact
//!   anchors, handles, edge bows, step mode, symmetry and copies, offset by however far the
//!   slide was moved since. Saving writes the recipes to a sidecar next to the chart
//!   ([`sidecar_path`]), read back on open for the slides whose notes still match exactly.
//!   Slides without one are fitted to their notes, with regular `Step` notes read back as
//!   `StepMode::Snap`.
//! - Independent per-anchor widths (dragging the first anchor's width updates all anchors while
//!   linked; dragging any other anchor's width unlinks for smooth tapering/widening). Edge mode
//!   (`E`) drags each edge's own handles, so the two edges curve separately.
//! - Quick curve presets (`1` S-Curve, `2` Ease-In, `3` Ease-Out, `4` Linear, `5` adds a
//!   half-wave and `Shift+5` removes one); `H` flips the lanes, `V` reverses time, and `]`
//!   extends the slide from its end.
//! - Auto-placed `LongAttribute::Step` combo notes (`S` cycles Off / Anchors / Snap).
//! - Linked copies: `M` toggles the mirrored twin (`16 - x - width`), `C` adds a copy whose
//!   grips shift its begin (lanes and ticks) and end (lanes); `Alt+Click` a grip removes it.
//! - Several lifted slides move together when `Ctrl` drags one's begin anchor, and stretch from
//!   that begin when `Ctrl` drags its end anchor.
//! - Direct `AIR-SLIDE` lifting & editing preserving `NoteKind::AirSlide`, heights, and `End` attr.

// Rust guideline compliant 2026-10-09

use std::collections::HashMap;
use std::rc::Rc;

use lumina_editing::NotePath;
use chunithm_charting::model::{LongAttribute, Note, NoteKind, ObjectId};

use crate::command_id;
use crate::layout::Layout;

mod shape;
mod sidecar;

pub use shape::slide_span_at;
pub use sidecar::sidecar_path;

/// Ticks a new Curved SLIDE spans (`0x1e0`).
const DEFAULT_LENGTH: i32 = 480;
/// Lanes a new Curved SLIDE is wide (`4`).
const DEFAULT_WIDTH: i32 = 4;
/// Lanes the end of a new Curved SLIDE is moved right by (`0xc`).
const DEFAULT_BEND: i32 = 12;
/// Default note height (`200`).
const DEFAULT_HEIGHT: i32 = 200;
/// Lanes in the field (`16`).
const LANES: i32 = 16;
/// Half the side of a square handle, and the radius of round handles (`5`).
const HANDLE_REACH: i32 = 5;
/// Rows below the begin where the symmetry boxes start and end (`9` and `0x21`).
const BOX_ROWS: (i32, i32) = (9, 33);
/// Left and right edge of the horizontal symmetry box from the begin's lane edge.
const BOX_H: (i32, i32) = (-5, 19);
/// Left and right edge of the vertical symmetry box from the begin's lane edge.
const BOX_V: (i32, i32) = (25, 49);
/// What the raw lane is rounded with when dragging an anchor (`DAT_14039860c`).
const ROUNDING: f32 = 0.5;
/// Maximum horizontal reach (in lanes) of a Bézier control point from its anchor.
const CONTROL_LANE_LIMIT: f32 = 20.0;
/// Lanes an edge control may bow the width away from a straight taper.
const WIDTH_BOW_LIMIT: f32 = 16.0;
/// Number of fine parametric steps per segment used to locate exact integer-lane crossings.
const CURVE_SUBSTEPS: usize = 128;
/// Minimum tick gap before keeping a repeated `(x, width)` non-step sample (matching `chunithm_charting::model::path`).
const MIN_REPEAT_GAP: i32 = 240;
/// Lanes a fitted segment may miss a lifted note's center or width by before the fit splits it
/// at that note. Committed points are whole lanes, so a smooth curve misses by up to half a lane
/// from rounding alone; a tighter value turns rounding into extra anchors.
const FIT_TOLERANCE: f32 = 0.75;
/// Times a segment is fitted to a lifted slide's notes, each placing the notes along the curve
/// the last fit made.
const FIT_PASSES: usize = 3;
/// Most anchors a lifted slide is split into while fitting, so a jagged slide stays editable.
const MAX_FIT_ANCHORS: usize = 32;
/// Steps of a ribbon handle's curve parameter per unit, so the handle can stay `Eq`.
const RIBBON_SCALE: f32 = 1000.0;
/// Range of the curve parameter where the ribbon can be grabbed; nearer an anchor, the anchor's
/// own handles take the press.
const RIBBON_T: (f32, f32) = (0.02, 0.98);
/// Tangent of the angle (15°) within which a Shift-dragged tangent handle snaps to vertical or
/// horizontal, judged as the handle looks on screen.
const ANGLE_SNAP: f32 = 0.268;
/// Range the curve parameter of a fitted note is kept in, off the segment's ends.
const FIT_T_START: f32 = 0.01;
const FIT_T_END: f32 = 0.99;
/// Added to the diagonal of the fit's least-squares system, which keeps it solvable.
const FIT_REGULARIZATION: f32 = 1e-3;
/// Least determinant of the fit's least-squares system that is solved.
const FIT_LEAST_DETERMINANT: f32 = 1e-6;
/// Handles of the ease presets, as shares of the segment: the time reach of the handle on the slow
/// side, and the time and lane reach of the one on the fast side.
const EASE_SLOW_TIME: f32 = 0.65;
const EASE_FAST_TIME: f32 = 0.15;
const EASE_FAST_LANE: f32 = 0.35;
/// Range of the curve parameter where an anchor can be inserted.
const INSERT_T_START: f32 = 0.05;
const INSERT_T_END: f32 = 0.95;
/// Halvings of the binary search for the curve parameter of a tick.
const SOLVE_STEPS: usize = 16;
/// Handles reserved per anchor when they are listed.
const HANDLES_PER_ANCHOR: usize = 6;
/// Least weight the two tangents of a segment may have at the grabbed point for a bend.
const LEAST_BEND_WEIGHT: f32 = 1e-6;
/// Lanes a curve step must move by to have a direction, for finding the turning points.
const LEAST_TURN_STEP: f32 = 1e-4;
/// Lanes a curve step must move by to be searched for lane crossings.
const LEAST_CROSSING_STEP: f32 = 1e-5;
/// Samples reserved per anchor when the curve is sampled.
const SAMPLES_PER_ANCHOR: usize = 16;
/// First lane whose points the horizontal symmetry folds onto the left half.
const FOLD_START_LANE: i32 = 7;
/// Lanes in half the field.
const HALF_FIELD: i32 = 8;

/// Quick curve tangent presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurvePreset {
    /// Vertical entry and exit (classic smooth S-curve).
    SCurve,
    /// Starts vertical, sweeps sharply into the end.
    EaseIn,
    /// Sweeps out immediately, settles vertically into the end.
    EaseOut,
    /// Straight line between anchors.
    Linear,
}

/// Auto-placement mode for `LongAttribute::Step` combo notes along the sampled curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepMode {
    /// All interior sampled points are `LongAttribute::Control`.
    #[default]
    None,
    /// Place `LongAttribute::Step` at every intermediate anchor (`anchors[1..n-1]`).
    Anchors,
    /// Place `LongAttribute::Step` at regular snap-grid intervals along the curve.
    Snap,
}

impl StepMode {
    /// Cycles `None -> Anchors -> Snap -> None`.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::Anchors,
            Self::Anchors => Self::Snap,
            Self::Snap => Self::None,
        }
    }

    /// Short display label for the HUD bar.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Off",
            Self::Anchors => "Anchors",
            Self::Snap => "Snap",
        }
    }
}

/// One sampled point of a Curved SLIDE or AIR-SLIDE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampledPoint {
    /// Leftmost lane (`0..=15`).
    pub x: i32,
    /// Width in lanes (`1..=16`).
    pub width: i32,
    /// Absolute tick.
    pub tick: i32,
    /// Air height (for `AIR-SLIDE`; `200` for `SLIDE`).
    pub height: i32,
    /// Whether this interior point should be committed as `LongAttribute::Step` instead of `Control`.
    pub step: bool,
}

/// One anchor node along a piecewise cubic Bézier spline.
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    /// Absolute tick of this anchor.
    pub tick: i32,
    /// Leftmost lane of this anchor (`0..=15`).
    pub x: i32,
    /// Width in lanes (`1..=16`).
    pub width: i32,
    /// Air height (used for `AIR-SLIDE`).
    pub height: i32,
    /// Incoming tangent `(lane_offset, tick_offset)` relative to this anchor's center.
    pub handle_in: (f32, f32),
    /// Outgoing tangent `(lane_offset, tick_offset)` relative to this anchor's center.
    pub handle_out: (f32, f32),
    /// Whether `handle_in` and `handle_out` mirror each other smoothly when dragged.
    pub smooth: bool,
    /// Lanes the width's outgoing Bézier control is bowed from a straight taper; edge mode
    /// drags it so the left and right edges curve on their own.
    pub width_out: f32,
    /// Lanes the width's incoming Bézier control is bowed from a straight taper.
    pub width_in: f32,
}

impl Anchor {
    /// Center `(lane, tick)` of this anchor.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "lanes and ticks fit comfortably in f32"
    )]
    pub fn center(&self) -> (f32, f32) {
        (self.x as f32 + self.width as f32 * 0.5, self.tick as f32)
    }

    /// Absolute `(lane, tick)` of the incoming control point.
    #[must_use]
    pub fn control_in(&self) -> (f32, f32) {
        let (cx, cy) = self.center();
        (cx + self.handle_in.0, cy + self.handle_in.1)
    }

    /// Absolute `(lane, tick)` of the outgoing control point.
    #[must_use]
    pub fn control_out(&self) -> (f32, f32) {
        let (cx, cy) = self.center();
        (cx + self.handle_out.0, cy + self.handle_out.1)
    }
}

/// A handle of a Curved SLIDE, by hit kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    /// Outgoing cubic Bézier tangent handle of `anchors[index]` (`index < len - 1`).
    ControlOut(usize),
    /// Incoming cubic Bézier tangent handle of `anchors[index]` (`index > 0`).
    ControlIn(usize),
    /// Position square of `anchors[index]`.
    Anchor(usize),
    /// Width circle on the right edge of `anchors[index]`.
    Width(usize),
    /// The box that toggles `symmetry_h`.
    SymmetryH,
    /// The box that toggles `symmetry_v`.
    SymmetryV,
    /// The ribbon of segment `.0`, grabbed at curve parameter `.1 / RIBBON_SCALE`; dragging it
    /// bends the segment so that point follows the pointer.
    Ribbon(usize, u16),
    /// Edge mode: outgoing tangent handle of the left (`false`) or right (`true`) edge of
    /// `anchors[.0]`; dragging it keeps the other edge where it is.
    EdgeOut(usize, bool),
    /// Edge mode: incoming tangent handle of the left (`false`) or right (`true`) edge of
    /// `anchors[.0]`.
    EdgeIn(usize, bool),
    /// Grip on the begin of linked copy `.0`: moves the copy in time and across lanes.
    CopyBegin(usize),
    /// Grip on the end of linked copy `.0`: shifts its end across lanes, fanning it out.
    CopyEnd(usize),
}

/// Where a linked copy of a Curved SLIDE sits relative to the slide it follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CopyOffset {
    /// Whether the copy is mirrored across the field (`16 - x - width`) before it is shifted.
    pub mirror: bool,
    /// Ticks the copy is later than the slide.
    pub delta_time: i32,
    /// Lanes the copy is shifted right at the slide's begin and at its end; points between
    /// shift by the amount their tick interpolates to.
    pub dx: (i32, i32),
}

impl CopyOffset {
    /// The mirrored twin: `16 - x - width`, at the same ticks.
    pub const TWIN: Self = Self {
        mirror: true,
        delta_time: 0,
        dx: (0, 0),
    };

    /// `points` (a slide from its begin to its end) as this copy places them.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "lanes and ticks are small")]
    pub fn apply(self, points: &[SampledPoint]) -> Vec<SampledPoint> {
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return Vec::new();
        };
        let span = (last.tick - first.tick) as f32;
        points
            .iter()
            .map(|p| {
                let x = if self.mirror {
                    LANES - p.x - p.width
                } else {
                    p.x
                };
                let along = if span.abs() < 1.0 {
                    0.0
                } else {
                    (p.tick - first.tick) as f32 / span
                };
                let shift =
                    (self.dx.0 as f32 + (self.dx.1 - self.dx.0) as f32 * along).round() as i32;
                SampledPoint {
                    x: (x + shift).clamp(0, LANES - p.width),
                    tick: p.tick + self.delta_time,
                    ..*p
                }
            })
            .collect()
    }

    /// The offset one more step along from `previous` to `self`, as the next copy of an array.
    fn stepped(self, previous: Self) -> Self {
        Self {
            mirror: self.mirror,
            delta_time: 2 * self.delta_time - previous.delta_time,
            dx: (2 * self.dx.0 - previous.dx.0, 2 * self.dx.1 - previous.dx.1),
        }
    }
}

/// A copy of a Curved SLIDE that follows its curve, committed as a `SLIDE` of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedCopy {
    /// Where the copy sits relative to the slide.
    pub offset: CopyOffset,
    /// The existing `SLIDE` this copy updates in place, if any; hidden while edited.
    pub replacing: Option<ObjectId>,
}

/// Where the pointer is while a handle of a Curved SLIDE is dragged.
#[derive(Debug, Clone, Copy)]
pub struct Pointer {
    /// Lane under the pointer, as `Layout::lane_at` gives it.
    pub lane: f32,
    /// Unclamped fractional lane under the pointer.
    pub raw_lane: f32,
    /// Tick under the pointer, snapped to the grid.
    pub tick: i32,
    /// Tick under the pointer, not snapped.
    pub raw_tick: f32,
    /// `Alt` breaks the smooth link of an interior anchor's tangents.
    pub alternate: bool,
    /// `Shift` snaps a tangent handle to the tick grid and to vertical or horizontal.
    pub shift: bool,
    /// Pixels per lane over pixels per tick, to judge angles as they look on screen.
    pub aspect: f32,
}

impl Pointer {
    /// The tangent from the anchor center `(cx, cy)` to the pointer; with `shift`, to the snapped
    /// tick, then straight down or across when it is within 15° of that on screen.
    #[expect(clippy::cast_precision_loss, reason = "ticks fit comfortably in f32")]
    fn tangent(self, (cx, cy): (f32, f32)) -> (f32, f32) {
        if !self.shift {
            return (self.raw_lane - cx, self.raw_tick - cy);
        }
        let (delta_x, delta_y) = (self.raw_lane - cx, self.tick as f32 - cy);
        let (across, along) = ((delta_x * self.aspect).abs(), delta_y.abs());
        if across <= along * ANGLE_SNAP {
            (0.0, delta_y)
        } else if along <= across * ANGLE_SNAP {
            (delta_x, 0.0)
        } else {
            (delta_x, delta_y)
        }
    }
}

impl Handle {
    /// Whether dragging the handle changes the object; the boxes toggle on the press instead.
    #[must_use]
    pub fn drags(self) -> bool {
        !matches!(self, Self::SymmetryH | Self::SymmetryV)
    }

    /// The command whose toolbar image is drawn in a symmetry box (`0x804b`, `0x804c`).
    #[must_use]
    pub fn icon(self) -> Option<u16> {
        match self {
            Self::SymmetryH => Some(command_id::FLIP_HORIZONTALLY),
            Self::SymmetryV => Some(command_id::FLIP_VERTICALLY),
            _ => None,
        }
    }
}

/// An interactive multi-point Cubic Bézier SLIDE or AIR-SLIDE before it is committed to the chart.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent editor toggle flags"
)]
pub struct CurvedSlide {
    /// Spline anchors (`len >= 2`), ordered from start (`0`) to end (`len - 1`).
    pub anchors: Vec<Anchor>,
    /// Whether dragging `Width(0)` updates all anchors together.
    widths_linked: bool,
    /// Horizontal symmetry across the 16-lane field center.
    pub symmetry_h: bool,
    /// Vertical symmetry in time (out and back).
    pub symmetry_v: bool,
    /// Copies that follow the curve, each committed as a `SLIDE` of its own; the mirrored twin
    /// (`M`) is the copy at [`CopyOffset::TWIN`].
    pub copies: Vec<LinkedCopy>,
    /// Edge mode (`E`): the anchor square moves the left edge alone, and edge handles shape
    /// the left and right edges as curves of their own.
    pub edge_mode: bool,
    /// Auto-placed `LongAttribute::Step` combo notes mode.
    pub step_mode: StepMode,
    /// Note kind (`NoteKind::Slide` or `NoteKind::AirSlide`).
    pub kind: NoteKind,
    /// End note attribute (`LongAttribute::End` or `LongAttribute::EndNoAction`).
    pub end_attribute: LongAttribute,
    /// The existing `SLIDE` or `AIR-SLIDE` being replaced in-place, if any; hidden while edited.
    pub replacing: Option<ObjectId>,
    /// Copies lifted with the slide and removed while editing; hidden while edited and deleted
    /// on commit.
    pub discarded: Vec<ObjectId>,
    /// Tick interval of `StepMode::Snap` kept from the lifted slide; `None` follows the editor's
    /// snap grid.
    pub step_interval: Option<i32>,
    /// Cached sampled points of the primary curve; `None` until built.
    elements: Option<Rc<[SampledPoint]>>,
    /// Cached sampled points of each of `copies`.
    copy_elements: Option<Rc<[Vec<SampledPoint>]>>,
    /// Snap tick interval used when last sampled (for `StepMode::Snap` invalidation).
    last_snap: i32,
}

impl CurvedSlide {
    /// A new Cubic Bézier SLIDE beginning at `tick`, initialized with smooth S-curve tangents.
    #[must_use]
    pub fn new(tick: i32) -> Self {
        #[expect(clippy::cast_precision_loss, reason = "DEFAULT_LENGTH is 480")]
        let half = DEFAULT_LENGTH as f32 * 0.5;
        Self {
            anchors: vec![
                Anchor {
                    tick,
                    x: 0,
                    width: DEFAULT_WIDTH,
                    height: DEFAULT_HEIGHT,
                    handle_in: (0.0, 0.0),
                    handle_out: (0.0, half),
                    smooth: true,
                    width_out: 0.0,
                    width_in: 0.0,
                },
                Anchor {
                    tick: tick + DEFAULT_LENGTH,
                    x: DEFAULT_BEND,
                    width: DEFAULT_WIDTH,
                    height: DEFAULT_HEIGHT,
                    handle_in: (0.0, -half),
                    handle_out: (0.0, 0.0),
                    smooth: true,
                    width_out: 0.0,
                    width_in: 0.0,
                },
            ],
            widths_linked: true,
            symmetry_h: false,
            symmetry_v: false,
            copies: Vec::new(),
            edge_mode: false,
            step_mode: StepMode::None,
            kind: NoteKind::Slide,
            end_attribute: LongAttribute::End,
            replacing: None,
            discarded: Vec::new(),
            step_interval: None,
            elements: None,
            copy_elements: None,
            last_snap: 0,
        }
    }

    /// Lifts an existing chart `SLIDE` or `AIR-SLIDE` into the Cubic Bézier editor.
    ///
    /// Keeps `kind`, heights and `end_attribute`. `Step` notes at the absolute multiples of one
    /// interval come back as `StepMode::Snap` with that interval; other `Step` notes become
    /// anchors (`StepMode::Anchors`). Each segment's handles are least-squares fitted to the notes
    /// it passes, and while the fit misses a note by more than `FIT_TOLERANCE` lanes the segment
    /// is split at that note, so a sharp corner gets an anchor of its own.
    #[must_use]
    pub fn from_note(note: &Note) -> Option<Self> {
        if !matches!(note.kind, NoteKind::Slide | NoteKind::AirSlide) {
            return None;
        }
        let (last, interior) = note.children.split_last()?;
        if last.tick.0 == note.tick.0 {
            return None;
        }
        let steps: Vec<i32> = interior
            .iter()
            .filter(|n| n.long_attribute == LongAttribute::Step)
            .map(|n| n.tick.0)
            .collect();
        let step_interval = snap_interval(note.tick.0, last.tick.0, &steps);
        let step_mode = match step_interval {
            Some(_) => StepMode::Snap,
            None if steps.is_empty() => StepMode::None,
            None => StepMode::Anchors,
        };
        let anchor_of = |n: &Note| Anchor {
            tick: n.tick.0,
            x: n.x.clamp(0, LANES - 1),
            width: n.width.clamp(1, LANES),
            height: n.height,
            handle_in: (0.0, 0.0),
            handle_out: (0.0, 0.0),
            smooth: false,
            width_out: 0.0,
            width_in: 0.0,
        };
        let mut anchors = vec![anchor_of(note)];
        if step_mode == StepMode::Anchors {
            anchors.extend(
                interior
                    .iter()
                    .filter(|n| n.long_attribute == LongAttribute::Step)
                    .map(anchor_of),
            );
        }
        anchors.push(anchor_of(last));

        let all_same_width = anchors.iter().all(|a| a.width == anchors[0].width);
        let mut slide = Self {
            anchors,
            widths_linked: all_same_width,
            symmetry_h: false,
            symmetry_v: false,
            copies: Vec::new(),
            edge_mode: false,
            step_mode,
            kind: note.kind,
            end_attribute: if matches!(last.long_attribute, LongAttribute::End | LongAttribute::EndNoAction) {
                last.long_attribute
            } else {
                LongAttribute::End
            },
            replacing: Some(note.id),
            discarded: Vec::new(),
            step_interval,
            elements: None,
            copy_elements: None,
            last_snap: 0,
        };

        // Fitting needs the notes in tick order; anything else keeps straight segments.
        let ascending = note
            .children
            .iter()
            .try_fold(note.tick.0, |previous, n| (n.tick.0 > previous).then_some(n.tick.0))
            .is_some();
        // Extra anchors would become extra `Step` notes in `StepMode::Anchors`.
        let split = step_mode != StepMode::Anchors;
        let mut segment = 0;
        while segment + 1 < slide.anchors.len() {
            slide.set_linear(segment);
            let points = if ascending {
                let (low, high) = (slide.anchors[segment].tick, slide.anchors[segment + 1].tick);
                &interior[interior.partition_point(|n| n.tick.0 <= low)
                    ..interior.partition_point(|n| n.tick.0 < high)]
            } else {
                &[]
            };
            slide.fit_segment(segment, points);
            match slide.worst_fit(segment, points) {
                Some(i) if split && slide.anchors.len() < MAX_FIT_ANCHORS => {
                    slide.anchors.insert(segment + 1, anchor_of(&points[i]));
                }
                _ => segment += 1,
            }
        }
        Some(slide)
    }

    /// Gives segment `segment` straight tangents, a third of the way to the other anchor.
    fn set_linear(&mut self, segment: usize) {
        let (p0x, p0y) = self.anchors[segment].center();
        let (p3x, p3y) = self.anchors[segment + 1].center();
        let span = p3y - p0y;
        let (delta_x, delta_time) = ((p3x - p0x) / 3.0, span / 3.0);
        self.anchors[segment].handle_out = (
            delta_x.clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
            clamp_out_tick(delta_time, span),
        );
        self.anchors[segment + 1].handle_in = (
            (-delta_x).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
            clamp_in_tick(-delta_time, span),
        );
    }

    /// Least-squares fit of segment `segment`'s `handle_out` and `handle_in` to interior chart notes.
    ///
    /// The first pass places each note at the curve parameter its tick has along the segment;
    /// later passes place it where the fitted curve reaches its tick, and fit again.
    #[expect(
        clippy::cast_precision_loss,
        reason = "slide coordinates and ticks fit comfortably in f32"
    )]
    fn fit_segment(&mut self, segment: usize, interior: &[Note]) {
        let (p0x, p0y) = self.anchors[segment].center();
        let (p3x, p3y) = self.anchors[segment + 1].center();
        let span = p3y - p0y;
        if span.abs() < 1.0 || interior.is_empty() {
            return;
        }
        let (w0, w3) = (
            self.anchors[segment].width as f32,
            self.anchors[segment + 1].width as f32,
        );
        let third = (w3 - w0) / 3.0;
        let mut ts: Vec<f32> = interior
            .iter()
            .map(|n| (n.tick.0 as f32 - p0y) / span)
            .collect();
        for _ in 0..FIT_PASSES {
            let (mut a11, mut a12, mut a22) = (0.0f32, 0.0f32, 0.0f32);
            let (mut bx1, mut bx2, mut by1, mut by2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let (mut bw1, mut bw2) = (0.0f32, 0.0f32);
            for (child, &t) in interior.iter().zip(&ts) {
                let t = t.clamp(FIT_T_START, FIT_T_END);
                let u = 1.0 - t;
                let b0 = u * u * u;
                let b1 = 3.0 * u * u * t;
                let b2 = 3.0 * u * t * t;
                let b3 = t * t * t;
                let cx = child.x as f32 + child.width as f32 * 0.5;
                let cy = child.tick.0 as f32;
                let rx = cx - b0 * p0x - b3 * p3x;
                let ry = cy - b0 * p0y - b3 * p3y;
                let rw =
                    child.width as f32 - b0 * w0 - b3 * w3 - b1 * (w0 + third) - b2 * (w3 - third);
                a11 += b1 * b1;
                a12 += b1 * b2;
                a22 += b2 * b2;
                bx1 += b1 * rx;
                bx2 += b2 * rx;
                by1 += b1 * ry;
                by2 += b2 * ry;
                bw1 += b1 * rw;
                bw2 += b2 * rw;
            }
            let reg = FIT_REGULARIZATION;
            a11 += reg;
            a22 += reg;
            let determinant = a11 * a22 - a12 * a12;
            if determinant.abs() < FIT_LEAST_DETERMINANT {
                return;
            }
            let p1x = (a22 * bx1 - a12 * bx2) / determinant;
            let p2x = (a11 * bx2 - a12 * bx1) / determinant;
            let p1y = (a22 * by1 - a12 * by2) / determinant;
            let p2y = (a11 * by2 - a12 * by1) / determinant;
            if !(p1x.is_finite() && p2x.is_finite() && p1y.is_finite() && p2y.is_finite()) {
                return;
            }
            self.anchors[segment].handle_out = (
                (p1x - p0x).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
                clamp_out_tick(p1y - p0y, span),
            );
            self.anchors[segment + 1].handle_in = (
                (p2x - p3x).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
                clamp_in_tick(p2y - p3y, span),
            );
            let bow = |b: f32| {
                if b.is_finite() {
                    b.clamp(-WIDTH_BOW_LIMIT, WIDTH_BOW_LIMIT)
                } else {
                    0.0
                }
            };
            self.anchors[segment].width_out = bow((a22 * bw1 - a12 * bw2) / determinant);
            self.anchors[segment + 1].width_in = bow((a11 * bw2 - a12 * bw1) / determinant);
            ts = interior
                .iter()
                .map(|n| self.solve_t_for_tick(segment, n.tick.0 as f32))
                .collect();
        }
    }

    /// The note of `points` segment `segment` misses worst, if it misses one by more than
    /// `FIT_TOLERANCE` lanes in center or width.
    #[expect(
        clippy::cast_precision_loss,
        reason = "slide coordinates and ticks fit comfortably in f32"
    )]
    fn worst_fit(&self, segment: usize, points: &[Note]) -> Option<usize> {
        let mut worst = (FIT_TOLERANCE, None);
        for (i, n) in points.iter().enumerate() {
            let (left, width, _, _) =
                self.evaluate_segment(segment, self.solve_t_for_tick(segment, n.tick.0 as f32));
            let center = n.x as f32 + n.width as f32 * 0.5;
            let error = (left + width * 0.5 - center)
                .abs()
                .max((width - n.width as f32).abs());
            if error > worst.0 {
                worst = (error, Some(i));
            }
        }
        worst.1
    }

    /// Moves every anchor `delta_time` ticks later and `delta_x` lanes right.
    pub fn shift(&mut self, delta_time: i32, delta_x: i32) {
        for a in &mut self.anchors {
            a.tick += delta_time;
            a.x = (a.x + delta_x).clamp(0, LANES - a.width);
        }
        self.invalidate();
    }

    /// Invalidates cached sampled points.
    fn invalidate(&mut self) {
        self.elements = None;
        self.copy_elements = None;
    }

    /// The primary sampled points last built, empty until refreshed.
    #[must_use]
    pub fn elements(&self) -> &[SampledPoint] {
        self.elements.as_deref().unwrap_or_default()
    }

    /// The sampled points of each of `copies` last built, empty until refreshed.
    #[must_use]
    pub fn copy_elements(&self) -> &[Vec<SampledPoint>] {
        self.copy_elements.as_deref().unwrap_or_default()
    }

    /// The chart notes this slide replaces or deletes on commit, which stay hidden meanwhile.
    pub fn replaced(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.replacing
            .into_iter()
            .chain(self.copies.iter().filter_map(|c| c.replacing))
            .chain(self.discarded.iter().copied())
    }

    /// Whether the mirrored twin ([`CopyOffset::TWIN`]) is among the copies.
    #[must_use]
    pub fn has_twin(&self) -> bool {
        self.copies.iter().any(|c| c.offset == CopyOffset::TWIN)
    }

    /// Toggles the mirrored twin SLIDE (only supported for ground `SLIDE`).
    pub fn toggle_twin(&mut self) {
        if self.kind != NoteKind::Slide {
            return;
        }
        match self
            .copies
            .iter()
            .position(|c| c.offset == CopyOffset::TWIN)
        {
            Some(index) => self.remove_copy(index),
            None => self.copies.push(LinkedCopy {
                offset: CopyOffset::TWIN,
                replacing: None,
            }),
        }
        self.invalidate();
    }

    /// Toggles edge mode, in which the left and right edges are shaped on their own.
    pub fn toggle_edge_mode(&mut self) {
        self.edge_mode = !self.edge_mode;
    }

    /// Adds a linked copy (only for ground `SLIDE`): one more step of the array the last two
    /// copies make, else one slide width to the right.
    pub fn add_copy(&mut self) {
        if self.kind != NoteKind::Slide {
            return;
        }
        let beside = CopyOffset {
            mirror: false,
            delta_time: 0,
            dx: (self.anchors[0].width, self.anchors[0].width),
        };
        let next = match self.copies.as_slice() {
            [.., previous, last] if previous.offset.mirror == last.offset.mirror => {
                Some(last.offset.stepped(previous.offset))
            }
            [.., last] => Some(last.offset.stepped(CopyOffset {
                delta_time: 0,
                dx: (0, 0),
                ..last.offset
            })),
            [] => None,
        };
        let offset = next
            .filter(|&next| self.copies.iter().all(|c| c.offset != next))
            .unwrap_or(beside);
        self.copies.push(LinkedCopy {
            offset,
            replacing: None,
        });
        self.invalidate();
    }

    /// Removes copy `index`; the note it replaced is deleted on commit.
    pub fn remove_copy(&mut self, index: usize) {
        if index < self.copies.len() {
            self.discarded.extend(self.copies.remove(index).replacing);
            self.invalidate();
        }
    }

    /// The begin and end points the copies are placed from: the sampled points when built,
    /// else the first and last anchors.
    fn ends(&self) -> [SampledPoint; 2] {
        let point = |a: &Anchor| SampledPoint {
            x: a.x,
            width: a.width,
            tick: a.tick,
            height: a.height,
            step: false,
        };
        match self.elements() {
            [first, .., last] => [*first, *last],
            _ => [
                point(&self.anchors[0]),
                point(&self.anchors[self.anchors.len() - 1]),
            ],
        }
    }

    /// The tick of the first anchor.
    #[must_use]
    pub fn begin_tick(&self) -> i32 {
        self.anchors[0].tick
    }

    /// The tick of the last anchor.
    #[must_use]
    pub fn end_tick(&self) -> i32 {
        self.anchors[self.anchors.len() - 1].tick
    }

    /// Lowest tick spanned by the curve.
    #[must_use]
    pub fn min_tick(&self) -> i32 {
        self.begin_tick().min(self.end_tick())
    }

    /// Applies a quick curve tangent preset across all segments.
    pub fn apply_preset(&mut self, preset: CurvePreset) {
        for segment in 0..self.anchors.len() - 1 {
            let (p0x, p0y) = self.anchors[segment].center();
            let (p3x, p3y) = self.anchors[segment + 1].center();
            let delta_x = p3x - p0x;
            let delta_time = p3y - p0y;
            let (out_h, in_h) = match preset {
                CurvePreset::SCurve => ((0.0, delta_time * 0.5), (0.0, -delta_time * 0.5)),
                CurvePreset::EaseIn => ((0.0, delta_time * EASE_SLOW_TIME), (-delta_x * EASE_FAST_LANE, -delta_time * EASE_FAST_TIME)),
                CurvePreset::EaseOut => ((delta_x * EASE_FAST_LANE, delta_time * EASE_FAST_TIME), (0.0, -delta_time * EASE_SLOW_TIME)),
                CurvePreset::Linear => ((delta_x / 3.0, delta_time / 3.0), (-delta_x / 3.0, -delta_time / 3.0)),
            };
            self.anchors[segment].handle_out = (
                out_h.0.clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
                clamp_out_tick(out_h.1, delta_time),
            );
            self.anchors[segment + 1].handle_in = (
                in_h.0.clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
                clamp_in_tick(in_h.1, delta_time),
            );
        }
        self.invalidate();
    }

    /// Cycles `StepMode` (`Off -> Anchors -> Snap -> Off`).
    pub fn cycle_step_mode(&mut self) {
        self.step_mode = self.step_mode.next();
        self.step_interval = None;
        self.invalidate();
    }

    /// Inserts an intermediate anchor at `tick` using exact De Casteljau subdivision so the curve
    /// shape does not jump. Returns the new anchor index, or `None` if `tick` is outside the spline.
    #[expect(
        clippy::cast_precision_loss,
        reason = "ticks and lanes fit comfortably in f32"
    )]
    pub fn insert_anchor_at(&mut self, tick: i32) -> Option<usize> {
        let segment = self.segment_containing(tick)?;
        let a = &self.anchors[segment];
        let b = &self.anchors[segment + 1];
        let span = b.tick - a.tick;
        if span.abs() < 2 {
            return None;
        }
        // Solve for t where bezier_y(t) == tick via binary search (monotonic in t).
        let t = self.solve_t_for_tick(segment, tick as f32).clamp(INSERT_T_START, INSERT_T_END);
        Some(self.subdivide_segment(segment, t))
    }

    /// Inserts an intermediate anchor at the midpoint (`t = 0.5`) of the longest segment.
    pub fn insert_anchor_midpoint(&mut self) -> Option<usize> {
        let segment = (0..self.anchors.len() - 1)
            .max_by_key(|&i| (self.anchors[i + 1].tick - self.anchors[i].tick).abs())?;
        if (self.anchors[segment + 1].tick - self.anchors[segment].tick).abs() < 2 {
            return None;
        }
        Some(self.subdivide_segment(segment, 0.5))
    }

    /// Removes an interior anchor `index` (`0 < index < anchors.len() - 1`).
    pub fn remove_anchor(&mut self, index: usize) -> bool {
        if index == 0 || index + 1 >= self.anchors.len() || self.anchors.len() <= 2 {
            return false;
        }
        self.anchors.remove(index);
        self.clamp_segment_handles(index - 1);
        self.invalidate();
        true
    }

    /// Removes the last interior anchor, if there are more than 2 anchors.
    pub fn remove_last_interior_anchor(&mut self) -> bool {
        let length = self.anchors.len();
        if length <= 2 {
            return false;
        }
        self.remove_anchor(length - 2)
    }

    /// Exact De Casteljau subdivision of segment `segment` at parameter `t in (0, 1)`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "coordinates fit comfortably in f32"
    )]
    fn subdivide_segment(&mut self, segment: usize, t: f32) -> usize {
        let start = &self.anchors[segment];
        let end = &self.anchors[segment + 1];
        let p0 = start.center();
        let p1 = start.control_out();
        let p2 = end.control_in();
        let p3 = end.center();

        let lerp2 = |u: (f32, f32), v: (f32, f32)| (u.0 + (v.0 - u.0) * t, u.1 + (v.1 - u.1) * t);
        let q0 = lerp2(p0, p1);
        let q1 = lerp2(p1, p2);
        let q2 = lerp2(p2, p3);
        let r0 = lerp2(q0, q1);
        let r1 = lerp2(q1, q2);
        let mid_point = lerp2(r0, r1);

        let [w0, w1, w2, w3] = self.width_controls(segment);
        let lerp = |u: f32, v: f32| u + (v - u) * t;
        let (wq0, wq1, wq2) = (lerp(w0, w1), lerp(w1, w2), lerp(w2, w3));
        let (wr0, wr1) = (lerp(wq0, wq1), lerp(wq1, wq2));
        let width = lerp(wr0, wr1).round().clamp(1.0, LANES as f32) as i32;
        let (bow_out, bow_in_mid) = width_bows([w0, wq0, wr0, width as f32]);
        let (bow_out_mid, bow_in) = width_bows([width as f32, wr1, wq2, w3]);
        let left_x = ((mid_point.0 - width as f32 * 0.5).round() as i32).clamp(0, LANES - width);
        let mut tick = mid_point.1.round() as i32;
        if start.tick < end.tick {
            tick = tick.clamp(start.tick + 1, end.tick - 1);
        } else {
            tick = tick.clamp(end.tick + 1, start.tick - 1);
        }
        let height = (start.height as f32 + (end.height - start.height) as f32 * t).round() as i32;

        let mid_center = (left_x as f32 + width as f32 * 0.5, tick as f32);
        let span_left = (tick - start.tick) as f32;
        let span_right = (end.tick - tick) as f32;

        self.anchors[segment].handle_out = (
            (q0.0 - p0.0).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
            clamp_out_tick(q0.1 - p0.1, span_left),
        );
        self.anchors[segment + 1].handle_in = (
            (q2.0 - p3.0).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
            clamp_in_tick(q2.1 - p3.1, span_right),
        );
        self.anchors[segment].width_out = bow_out;
        self.anchors[segment + 1].width_in = bow_in;

        let mid = Anchor {
            tick,
            x: left_x,
            width,
            height,
            handle_in: (
                (r0.0 - mid_center.0).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
                clamp_in_tick(r0.1 - mid_center.1, span_left),
            ),
            handle_out: (
                (r1.0 - mid_center.0).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
                clamp_out_tick(r1.1 - mid_center.1, span_right),
            ),
            smooth: true,
            width_out: bow_out_mid,
            width_in: bow_in_mid,
        };
        self.anchors.insert(segment + 1, mid);
        self.invalidate();
        segment + 1
    }

    /// Finds which segment contains `tick` strictly between its endpoints.
    fn segment_containing(&self, tick: i32) -> Option<usize> {
        for segment in 0..self.anchors.len() - 1 {
            let a = self.anchors[segment].tick;
            let b = self.anchors[segment + 1].tick;
            let (low, high) = (a.min(b), a.max(b));
            if tick > low && tick < high {
                return Some(segment);
            }
        }
        None
    }

    /// Binary-searches `t in [0, 1]` on `segment` such that `bezier_y(t) == target_tick`.
    fn solve_t_for_tick(&self, segment: usize, target_tick: f32) -> f32 {
        let ascending = self.anchors[segment + 1].tick >= self.anchors[segment].tick;
        let (mut low, mut high) = (0.0f32, 1.0f32);
        for _ in 0..SOLVE_STEPS {
            let mid = f32::midpoint(low, high);
            let (_, _, y, _) = self.evaluate_segment(segment, mid);
            if (ascending && y < target_tick) || (!ascending && y > target_tick) {
                low = mid;
            } else {
                high = mid;
            }
        }
        f32::midpoint(low, high)
    }

    /// Clamps the tangent tick offsets of segment `segment` so `tick(t)` stays monotonic.
    #[expect(clippy::cast_precision_loss, reason = "segment span fits in f32")]
    fn clamp_segment_handles(&mut self, segment: usize) {
        if segment + 1 >= self.anchors.len() {
            return;
        }
        let span = (self.anchors[segment + 1].tick - self.anchors[segment].tick) as f32;
        self.anchors[segment].handle_out.1 = clamp_out_tick(self.anchors[segment].handle_out.1, span);
        self.anchors[segment + 1].handle_in.1 = clamp_in_tick(self.anchors[segment + 1].handle_in.1, span);
    }

    /// Pixel coordinates `(x, y)` of `(lane, tick)` in `layout`.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "pixel coordinates fit in f32")]
    pub fn point_px(layout: &Layout, (lane, tick): (f32, f32)) -> (f32, f32) {
        let (left, right) = layout.lanes;
        let x = left as f32 + (right - left) as f32 * lane / LANES as f32;
        let y = layout.y(tick.round() as i32) as f32;
        (x, y)
    }

    /// Iterates every interactive handle in hit-test order (Bézier controls first so they stay
    /// grabbable near anchors).
    pub fn handles(&self) -> Vec<Handle> {
        let n = self.anchors.len();
        let mut out = Vec::with_capacity(n * HANDLES_PER_ANCHOR + self.copies.len() * 2 + 2);
        for i in 0..n {
            match (self.edge_mode, i + 1 < n) {
                (false, true) => out.push(Handle::ControlOut(i)),
                (true, true) => out.extend([Handle::EdgeOut(i, false), Handle::EdgeOut(i, true)]),
                (_, false) => {}
            }
            match (self.edge_mode, i > 0) {
                (false, true) => out.push(Handle::ControlIn(i)),
                (true, true) => out.extend([Handle::EdgeIn(i, false), Handle::EdgeIn(i, true)]),
                (_, false) => {}
            }
        }
        for i in 0..n {
            out.push(Handle::Anchor(i));
            out.push(Handle::Width(i));
        }
        for k in 0..self.copies.len() {
            out.push(Handle::CopyBegin(k));
            out.push(Handle::CopyEnd(k));
        }
        out.push(Handle::SymmetryH);
        out.push(Handle::SymmetryV);
        out
    }

    /// The rectangle of `handle` in the view, left and top inclusive, right and bottom not.
    #[must_use]
    pub fn rectangle(&self, layout: &Layout, handle: Handle) -> (i32, i32, i32, i32) {
        let square = |lane: i32, tick: i32| {
            let (x, y) = (lane_x(layout, lane), layout.y(tick));
            (
                x - HANDLE_REACH,
                y - HANDLE_REACH,
                x + HANDLE_REACH,
                y + HANDLE_REACH,
            )
        };
        let point_box = |point: (f32, f32)| {
            let (fx, fy) = Self::point_px(layout, point);
            let (x, y) = (fx.round() as i32, fy.round() as i32);
            (
                x - HANDLE_REACH,
                y - HANDLE_REACH,
                x + HANDLE_REACH,
                y + HANDLE_REACH,
            )
        };
        let symmetry_box = |(left, right): (i32, i32)| {
            let a0 = &self.anchors[0];
            let (x, y) = (lane_x(layout, a0.x), layout.y(a0.tick));
            (x + left, y + BOX_ROWS.0, x + right, y + BOX_ROWS.1)
        };
        match handle {
            Handle::Anchor(i) => square(self.anchors[i].x, self.anchors[i].tick),
            Handle::Width(i) => square(
                self.anchors[i].x + self.anchors[i].width,
                self.anchors[i].tick,
            ),
            Handle::ControlOut(_)
            | Handle::ControlIn(_)
            | Handle::EdgeOut(..)
            | Handle::EdgeIn(..) => self
                .arm(handle)
                .map_or((0, 0, 0, 0), |(_, knob)| point_box(knob)),
            Handle::CopyBegin(k) | Handle::CopyEnd(k) => {
                let Some(copy) = self.copies.get(k) else {
                    return (0, 0, 0, 0);
                };
                let points = copy.offset.apply(&self.ends());
                let p = if matches!(handle, Handle::CopyBegin(_)) {
                    points[0]
                } else {
                    points[1]
                };
                square(p.x, p.tick)
            }
            Handle::SymmetryH => symmetry_box(BOX_H),
            Handle::SymmetryV => symmetry_box(BOX_V),
            // The pixel of the curve's center, so a press keeps its offset from the curve.
            Handle::Ribbon(segment, t) => {
                let (fx, fy) =
                    Self::point_px(layout, self.point_at(segment, f32::from(t) / RIBBON_SCALE));
                let (x, y) = (fx.round() as i32, fy.round() as i32);
                (x, y, x + 1, y + 1)
            }
        }
    }

    /// The `(lane, tick)` a tangent handle's arm starts from and the handle's own `(lane, tick)`;
    /// `None` for handles without an arm.
    #[must_use]
    pub fn arm(&self, handle: Handle) -> Option<((f32, f32), (f32, f32))> {
        let n = self.anchors.len();
        let edge = |(lane, tick): (f32, f32), width: f32, right: bool| {
            (
                if right {
                    lane + width * 0.5
                } else {
                    lane - width * 0.5
                },
                tick,
            )
        };
        match handle {
            Handle::ControlOut(i) if i + 1 < n => {
                Some((self.anchors[i].center(), self.anchors[i].control_out()))
            }
            Handle::ControlIn(i) if i > 0 && i < n => {
                Some((self.anchors[i].center(), self.anchors[i].control_in()))
            }
            Handle::EdgeOut(i, right) if i + 1 < n => {
                let [w0, w1, ..] = self.width_controls(i);
                Some((
                    edge(self.anchors[i].center(), w0, right),
                    edge(self.anchors[i].control_out(), w1, right),
                ))
            }
            Handle::EdgeIn(i, right) if i > 0 && i < n => {
                let [.., w2, w3] = self.width_controls(i - 1);
                Some((
                    edge(self.anchors[i].center(), w3, right),
                    edge(self.anchors[i].control_in(), w2, right),
                ))
            }
            _ => None,
        }
    }

    /// The cubic Bézier controls of the width along segment `segment`: a straight taper between
    /// the anchors' widths, bowed by `width_out` and `width_in`.
    #[expect(clippy::cast_precision_loss, reason = "widths are small")]
    fn width_controls(&self, segment: usize) -> [f32; 4] {
        let (a, b) = (&self.anchors[segment], &self.anchors[segment + 1]);
        let (w0, w3) = (a.width as f32, b.width as f32);
        let third = (w3 - w0) / 3.0;
        [w0, w0 + third + a.width_out, w3 - third + b.width_in, w3]
    }

    /// The handle under the view pixel `(x, y)` and how far right of and below its top left
    /// corner the pixel is; the ribbon between the anchors when no other handle is there.
    #[must_use]
    pub fn handle_at(&self, layout: &Layout, x: i32, y: i32) -> Option<(Handle, (i32, i32))> {
        self.handles()
            .into_iter()
            .find_map(|handle| {
                let (left, top, right, bottom) = self.rectangle(layout, handle);
                ((left..right).contains(&x) && (top..bottom).contains(&y))
                    .then_some((handle, (x - left, y - top)))
            })
            .or_else(|| self.ribbon_at(layout, x, y))
    }

    /// The ribbon handle under the view pixel `(x, y)`, judged on the Bézier curve itself.
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixels and ticks fit comfortably in f32"
    )]
    fn ribbon_at(&self, layout: &Layout, x: i32, y: i32) -> Option<(Handle, (i32, i32))> {
        let tick = layout.tick_at(y);
        let segment = self.segment_containing(tick)?;
        let t = self.solve_t_for_tick(segment, tick as f32);
        if !(RIBBON_T.0..=RIBBON_T.1).contains(&t) {
            return None;
        }
        let (left, width, _, _) = self.evaluate_segment(segment, t);
        let edge = |lane: f32| Self::point_px(layout, (lane, 0.0)).0;
        if !(edge(left)..edge(left + width)).contains(&(x as f32)) {
            return None;
        }
        let handle = Handle::Ribbon(segment, (t * RIBBON_SCALE).round() as u16);
        let (left, top, _, _) = self.rectangle(layout, handle);
        Some((handle, (x - left, y - top)))
    }

    /// Moves `handle` to the pointer `p`.
    ///
    /// `Alt` on a tangent handle of an interior anchor breaks its smooth link (`smooth = false`)
    /// so the anchor becomes a sharp corner. `Shift` on a tangent handle snaps it to the tick
    /// grid and to vertical or horizontal. A ribbon handle bends its segment through the pointer.
    /// In edge mode the anchor square moves the left edge alone and the width does not spread
    /// to the other anchors.
    pub fn drag(&mut self, handle: Handle, p: Pointer) {
        let n = self.anchors.len();
        match handle {
            Handle::Anchor(i) if i < n => {
                let right = self.anchors[i].x + self.anchors[i].width;
                self.drag_anchor(i, p);
                if self.edge_mode {
                    let a = &mut self.anchors[i];
                    a.x = a.x.min(right - 1);
                    a.width = (right - a.x).clamp(1, LANES - a.x);
                    self.widths_linked = false;
                }
            }
            Handle::Width(i) if i < n => {
                let w = (p.lane.floor() as i32 - self.anchors[i].x + 1)
                    .clamp(1, LANES - self.anchors[i].x);
                self.anchors[i].width = w;
                if i == 0 && self.widths_linked && !self.edge_mode {
                    for a in &mut self.anchors[1..] {
                        a.width = w.min(LANES - a.x).max(1);
                    }
                } else if i > 0 || self.edge_mode {
                    self.widths_linked = false;
                }
            }
            Handle::ControlOut(i) if i + 1 < n => {
                let (delta_x, delta_y) = p.tangent(self.anchors[i].center());
                self.set_out(i, delta_x, delta_y, p.alternate);
            }
            Handle::ControlIn(i) if i > 0 && i < n => {
                let (delta_x, delta_y) = p.tangent(self.anchors[i].center());
                self.set_in(i, delta_x, delta_y, p.alternate);
            }
            Handle::EdgeOut(i, right) if i + 1 < n => self.drag_edge(i, true, right, p),
            Handle::EdgeIn(i, right) if i > 0 && i < n => self.drag_edge(i, false, right, p),
            Handle::Ribbon(segment, t) if segment + 1 < n => {
                self.bend(
                    segment,
                    f32::from(t) / RIBBON_SCALE,
                    (p.raw_lane, p.raw_tick),
                    p.alternate,
                );
            }
            Handle::CopyBegin(k) | Handle::CopyEnd(k) if k < self.copies.len() => {
                self.drag_copy(handle, k, p);
            }
            _ => return,
        }
        self.invalidate();
    }

    /// Moves `anchors[i]` to the pointer; the begin of a 2-anchor slide outside edge mode moves
    /// the whole slide.
    fn drag_anchor(&mut self, i: usize, p: Pointer) {
        let Pointer {
            lane,
            raw_lane,
            tick,
            ..
        } = p;
        let n = self.anchors.len();
        let ascending = self.anchors[n - 1].tick >= self.anchors[0].tick;
        if i == 0 {
            let new_x = (lane.ceil() as i32).clamp(0, LANES - self.anchors[0].width);
            // Moving Begin on a 2-anchor slide translates the whole slide (matching Margrete).
            if n == 2 && !self.edge_mode {
                let (delta_time, delta_x) = (tick - self.anchors[0].tick, new_x - self.anchors[0].x);
                for a in &mut self.anchors {
                    a.tick += delta_time;
                    a.x = (a.x + delta_x).clamp(0, LANES - a.width);
                }
            } else {
                let next_t = self.anchors[1].tick;
                self.anchors[0].tick = if ascending {
                    tick.min(next_t - 1)
                } else {
                    tick.max(next_t + 1)
                };
                self.anchors[0].x = new_x;
                self.clamp_segment_handles(0);
            }
        } else if i == n - 1 {
            let previous_t = self.anchors[n - 2].tick;
            let new_tick = if n == 2 {
                if tick == previous_t { previous_t + 1 } else { tick }
            } else if ascending {
                tick.max(previous_t + 1)
            } else {
                tick.min(previous_t - 1)
            };
            self.anchors[i].tick = new_tick;
            self.anchors[i].x =
                ((raw_lane + ROUNDING) as i32).clamp(0, LANES - self.anchors[i].width);
            self.clamp_segment_handles(n - 2);
        } else {
            let previous_t = self.anchors[i - 1].tick;
            let next_t = self.anchors[i + 1].tick;
            let (low, high) = (previous_t.min(next_t) + 1, previous_t.max(next_t) - 1);
            if low <= high {
                self.anchors[i].tick = tick.clamp(low, high);
            }
            self.anchors[i].x =
                ((raw_lane + ROUNDING) as i32).clamp(0, LANES - self.anchors[i].width);
            self.clamp_segment_handles(i - 1);
            self.clamp_segment_handles(i);
        }
    }

    /// Moves the outgoing (`out`) or incoming tangent handle of the left or `right` edge of
    /// `anchors[i]` to the pointer, keeping the other edge's handle where it is.
    fn drag_edge(&mut self, i: usize, out: bool, right: bool, p: Pointer) {
        let handle = if out {
            Handle::EdgeOut(i, !right)
        } else {
            Handle::EdgeIn(i, !right)
        };
        let Some((_, (other, _))) = self.arm(handle) else {
            return;
        };
        let (cx, cy) = self.anchors[i].center();
        let (_, delta_y) = p.tangent((cx, cy));
        let (center, width) = (f32::midpoint(p.raw_lane, other), (p.raw_lane - other).abs());
        let bow = |taper: f32| (width - taper).clamp(-WIDTH_BOW_LIMIT, WIDTH_BOW_LIMIT);
        if out {
            let [_, w1, ..] = self.width_controls(i);
            self.set_out(i, center - cx, delta_y, p.alternate);
            self.anchors[i].width_out = bow(w1 - self.anchors[i].width_out);
        } else {
            let [.., w2, _] = self.width_controls(i - 1);
            self.set_in(i, center - cx, delta_y, p.alternate);
            self.anchors[i].width_in = bow(w2 - self.anchors[i].width_in);
        }
    }

    /// Moves copy `k` with its begin grip (in time and across lanes) or its end grip (its end
    /// across lanes).
    fn drag_copy(&mut self, handle: Handle, k: usize, p: Pointer) {
        let [begin, end] = self.ends();
        let offset = &mut self.copies[k].offset;
        let base = |q: SampledPoint| {
            if offset.mirror {
                LANES - q.x - q.width
            } else {
                q.x
            }
        };
        if matches!(handle, Handle::CopyBegin(_)) {
            let x = ((p.raw_lane + ROUNDING) as i32).clamp(0, LANES - begin.width);
            let by = x - base(begin) - offset.dx.0;
            offset.dx = (offset.dx.0 + by, offset.dx.1 + by);
            offset.delta_time = p.tick - begin.tick;
        } else {
            let x = ((p.raw_lane + ROUNDING) as i32).clamp(0, LANES - end.width);
            offset.dx.1 = x - base(end);
        }
    }

    /// Sets the outgoing tangent of `anchors[i]`, mirrored onto its incoming tangent while the
    /// anchor is smooth; `alternate` makes the anchor a corner instead.
    #[expect(
        clippy::cast_precision_loss,
        reason = "anchor ticks fit comfortably in f32"
    )]
    fn set_out(&mut self, i: usize, delta_x: f32, delta_y: f32, alternate: bool) {
        let span_next = (self.anchors[i + 1].tick - self.anchors[i].tick) as f32;
        let delta_x = delta_x.clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT);
        let delta_y = clamp_out_tick(delta_y, span_next);
        self.anchors[i].handle_out = (delta_x, delta_y);
        if i > 0 {
            if alternate {
                self.anchors[i].smooth = false;
            } else if self.anchors[i].smooth {
                let span_previous = (self.anchors[i].tick - self.anchors[i - 1].tick) as f32;
                self.anchors[i].handle_in = (-delta_x, clamp_in_tick(-delta_y, span_previous));
            }
        }
    }

    /// Sets the incoming tangent of `anchors[i]`, mirrored onto its outgoing tangent while the
    /// anchor is smooth; `alternate` makes the anchor a corner instead.
    #[expect(
        clippy::cast_precision_loss,
        reason = "anchor ticks fit comfortably in f32"
    )]
    fn set_in(&mut self, i: usize, delta_x: f32, delta_y: f32, alternate: bool) {
        let span_previous = (self.anchors[i].tick - self.anchors[i - 1].tick) as f32;
        let delta_x = delta_x.clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT);
        let delta_y = clamp_in_tick(delta_y, span_previous);
        self.anchors[i].handle_in = (delta_x, delta_y);
        if i + 1 < self.anchors.len() {
            if alternate {
                self.anchors[i].smooth = false;
            } else if self.anchors[i].smooth {
                let span_next = (self.anchors[i + 1].tick - self.anchors[i].tick) as f32;
                self.anchors[i].handle_out = (-delta_x, clamp_out_tick(-delta_y, span_next));
            }
        }
    }

    /// Bends segment `segment` so its point at curve parameter `t` moves to `target`, changing the
    /// segment's two tangents as little as possible.
    fn bend(&mut self, segment: usize, t: f32, target: (f32, f32), alternate: bool) {
        let (x, y) = self.point_at(segment, t);
        let u = 1.0 - t;
        let (b1, b2) = (3.0 * u * u * t, 3.0 * u * t * t);
        let normalized = b1 * b1 + b2 * b2;
        if normalized < LEAST_BEND_WEIGHT {
            return;
        }
        let (delta_x, delta_y) = ((target.0 - x) / normalized, (target.1 - y) / normalized);
        let (outgoing, incoming) = (
            self.anchors[segment].handle_out,
            self.anchors[segment + 1].handle_in,
        );
        self.set_out(segment, outgoing.0 + delta_x * b1, outgoing.1 + delta_y * b1, alternate);
        self.set_in(segment + 1, incoming.0 + delta_x * b2, incoming.1 + delta_y * b2, alternate);
    }

    /// Toggles the variable of a symmetry box; other handles do nothing.
    pub fn toggle(&mut self, handle: Handle) {
        match handle {
            Handle::SymmetryH => self.symmetry_h = !self.symmetry_h,
            Handle::SymmetryV => self.symmetry_v = !self.symmetry_v,
            _ => return,
        }
        self.invalidate();
    }

    /// The center `(lane, tick)` of segment `segment`'s Bézier curve at parameter `t in [0, 1]`.
    fn point_at(&self, segment: usize, t: f32) -> (f32, f32) {
        let (p0x, p0y) = self.anchors[segment].center();
        let (p1x, p1y) = self.anchors[segment].control_out();
        let (p2x, p2y) = self.anchors[segment + 1].control_in();
        let (p3x, p3y) = self.anchors[segment + 1].center();
        let inverse = 1.0 - t;
        let b0 = inverse * inverse * inverse;
        let b1 = 3.0 * inverse * inverse * t;
        let b2 = 3.0 * inverse * t * t;
        let b3 = t * t * t;
        (
            b0 * p0x + b1 * p1x + b2 * p2x + b3 * p3x,
            b0 * p0y + b1 * p1y + b2 * p2y + b3 * p3y,
        )
    }

    /// Evaluates segment `segment` at parameter `t in [0, 1]`, returning `(left_lane, width, tick, height)`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "slide coordinates fit comfortably in f32"
    )]
    fn evaluate_segment(&self, segment: usize, t: f32) -> (f32, f32, f32, f32) {
        let start = &self.anchors[segment];
        let end = &self.anchors[segment + 1];
        let (cx, cy) = self.point_at(segment, t);
        let inverse = 1.0 - t;
        let [w0, w1, w2, w3] = self.width_controls(segment);
        let width = (inverse * inverse * inverse * w0
            + 3.0 * inverse * inverse * t * w1
            + 3.0 * inverse * t * t * w2
            + t * t * t * w3)
            .clamp(1.0, LANES as f32);
        let left = (cx - width * 0.5).clamp(0.0, LANES as f32 - width);
        let height = start.height as f32 * inverse + end.height as f32 * t;
        (left, width, cy, height)
    }

    /// Evaluates the full spline at `target_tick` (strictly inside the spline), returning a `SampledPoint`.
    #[expect(clippy::cast_precision_loss, reason = "ticks and lanes fit in f32")]
    fn sample_at_tick(&self, target_tick: i32, step: bool) -> Option<SampledPoint> {
        let segment = self.segment_containing(target_tick)?;
        let t = self.solve_t_for_tick(segment, target_tick as f32);
        let (left, width, _, height) = self.evaluate_segment(segment, t);
        let w = width.round().clamp(1.0, LANES as f32) as i32;
        let x = (left.round() as i32).clamp(0, LANES - w);
        Some(SampledPoint {
            x,
            width: w,
            tick: target_tick,
            height: height.round() as i32,
            step,
        })
    }

    /// Samples one cubic Bézier segment at exact integer-lane crossings, horizontal extrema, and
    /// vertical width transitions, appending to `raw`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "slide coordinates and substep indices fit in f32"
    )]
    fn sample_segment(&self, segment: usize, raw: &mut Vec<SampledPoint>) {
        let mut previous = self.evaluate_segment(segment, 0.0);
        let mut previous_direction = 0i8;
        for i in 1..CURVE_SUBSTEPS {
            let t = i as f32 / CURVE_SUBSTEPS as f32;
            let current = self.evaluate_segment(segment, t);
            let delta_x = current.0 - previous.0;
            let direction = if delta_x > LEAST_TURN_STEP {
                1
            } else if delta_x < -LEAST_TURN_STEP {
                -1
            } else {
                0
            };
            if previous_direction != 0 && direction != 0 && direction != previous_direction {
                let w = previous.1.round().clamp(1.0, LANES as f32) as i32;
                let x = (previous.0.round() as i32).clamp(0, LANES - w);
                raw.push(SampledPoint {
                    x,
                    width: w,
                    tick: previous.2.round() as i32,
                    height: previous.3.round() as i32,
                    step: false,
                });
            }
            if direction != 0 {
                previous_direction = direction;
            }
            if delta_x.abs() > LEAST_CROSSING_STEP {
                let (low_lane, high_lane, step) = if delta_x > 0.0 {
                    (previous.0.floor() as i32 + 1, current.0.floor() as i32, 1)
                } else {
                    (previous.0.ceil() as i32 - 1, current.0.ceil() as i32, -1)
                };
                let mut lane = low_lane;
                while (step > 0 && lane <= high_lane) || (step < 0 && lane >= high_lane) {
                    let fraction = ((lane as f32 - previous.0) / delta_x).clamp(0.0, 1.0);
                    let w = (previous.1 + fraction * (current.1 - previous.1))
                        .round()
                        .clamp(1.0, LANES as f32) as i32;
                    let tick = (previous.2 + fraction * (current.2 - previous.2)).round() as i32;
                    let height = (previous.3 + fraction * (current.3 - previous.3)).round() as i32;
                    raw.push(SampledPoint {
                        x: lane.clamp(0, LANES - w),
                        width: w,
                        tick,
                        height,
                        step: false,
                    });
                    lane += step;
                }
            } else if previous.1.round() as i32 != current.1.round() as i32 {
                let w = current.1.round().clamp(1.0, LANES as f32) as i32;
                let x = (current.0.round() as i32).clamp(0, LANES - w);
                raw.push(SampledPoint {
                    x,
                    width: w,
                    tick: current.2.round() as i32,
                    height: current.3.round() as i32,
                    step: false,
                });
            }
            previous = current;
        }
        let end_a = &self.anchors[segment + 1];
        let end_width = end_a.width.clamp(1, LANES);
        let is_interior = segment + 1 < self.anchors.len() - 1;
        raw.push(SampledPoint {
            x: end_a.x.clamp(0, LANES - end_width),
            width: end_width,
            tick: end_a.tick,
            height: end_a.height,
            step: is_interior && self.step_mode == StepMode::Anchors,
        });
    }

    /// Samples every segment at exact integer-lane crossings (plus extrema, width tapers, and
    /// requested `Step` points), then applies two-pass thinning while preserving `step == true`.
    fn sample_elements(&self, snap_step: i32) -> Vec<SampledPoint> {
        let mut raw: Vec<SampledPoint> = Vec::with_capacity(self.anchors.len() * SAMPLES_PER_ANCHOR);
        let first = &self.anchors[0];
        let first_width = first.width.clamp(1, LANES);
        raw.push(SampledPoint {
            x: first.x.clamp(0, LANES - first_width),
            width: first_width,
            tick: first.tick,
            height: first.height,
            step: false,
        });

        for segment in 0..self.anchors.len() - 1 {
            self.sample_segment(segment, &mut raw);
        }

        // Inject Snap-grid Step notes when StepMode::Snap is enabled.
        if self.step_mode == StepMode::Snap {
            let interval = if snap_step > 1 {
                snap_step
            } else {
                DEFAULT_LENGTH
            };
            let (low, high) = (self.min_tick(), self.begin_tick().max(self.end_tick()));
            raw.extend(snap_ticks(low, high, interval).filter_map(|t| self.sample_at_tick(t, true)));
        }

        // Sort strictly in chronological order (handling reversed Begin > End too).
        raw.sort_by_key(|p| (p.tick, !p.step));

        let span = (self.end_tick() - self.begin_tick()).abs();
        if self.symmetry_v && span > 0 {
            let base = self.min_tick();
            let half: Vec<SampledPoint> = raw
                .iter()
                .map(|e| SampledPoint {
                    tick: base + (e.tick - base) / 2,
                    ..*e
                })
                .collect();
            let mut mirrored = half.clone();
            for e in half.iter().rev().skip(1) {
                mirrored.push(SampledPoint {
                    tick: base + span - (e.tick - base),
                    ..*e
                });
            }
            raw = mirrored;
        }
        if self.symmetry_h {
            for e in &mut raw {
                if e.x >= FOLD_START_LANE {
                    e.x = LANES - e.x - e.width.max(2);
                }
                e.width = (LANES - e.x * 2)
                    .max((e.x + e.width).min(HALF_FIELD) - e.x)
                    .clamp(1, LANES);
                e.x = e.x.clamp(0, LANES - e.width);
            }
        }

        thin_elements(&raw)
    }
}

/// The `(width_out, width_in)` bows that give a segment the width controls `[w0, w1, w2, w3]`.
fn width_bows([w0, w1, w2, w3]: [f32; 4]) -> (f32, f32) {
    let third = (w3 - w0) / 3.0;
    let clamp = |bow: f32| bow.clamp(-WIDTH_BOW_LIMIT, WIDTH_BOW_LIMIT);
    (clamp(w1 - w0 - third), clamp(w2 - w3 + third))
}

/// Clamps an outgoing tangent's tick offset inside `[0, span]` (or `[span, 0]` when `span < 0`).
fn clamp_out_tick(delta_time: f32, span: f32) -> f32 {
    if span >= 0.0 {
        delta_time.clamp(0.0, span)
    } else {
        delta_time.clamp(span, 0.0)
    }
}

/// Clamps an incoming tangent's tick offset inside `[-span, 0]` (or `[0, -span]` when `span < 0`).
fn clamp_in_tick(delta_time: f32, span: f32) -> f32 {
    if span >= 0.0 {
        delta_time.clamp(-span, 0.0)
    } else {
        delta_time.clamp(0.0, -span)
    }
}

/// The absolute multiples of `interval` strictly between `low` and `high`, where
/// `StepMode::Snap` places `Step` notes.
fn snap_ticks(low: i32, high: i32, interval: i32) -> impl Iterator<Item = i32> {
    std::iter::successors(Some((low / interval + 1) * interval), move |t| {
        Some(t + interval)
    })
    .take_while(move |&t| t < high)
}

/// The interval of the `Step` ticks `steps` of a slide from `begin` to `end`, when they are
/// exactly the `snap_ticks` of one interval (at least two of them).
fn snap_interval(begin: i32, end: i32, steps: &[i32]) -> Option<i32> {
    let [first, second, ..] = *steps else {
        return None;
    };
    let interval = second - first;
    (interval > 1 && snap_ticks(begin.min(end), begin.max(end), interval).eq(steps.iter().copied()))
        .then_some(interval)
}

/// Deduplicates identical ticks (preserving `step = true` on collisions) and applies Margrete's
/// two-pass thinning so curves never stair-step while preserving all `step = true` points.
fn thin_elements(raw: &[SampledPoint]) -> Vec<SampledPoint> {
    let mut out: Vec<SampledPoint> = Vec::with_capacity(raw.len());
    for (index, element) in raw.iter().enumerate() {
        let is_last = index + 1 == raw.len();
        if let Some(previous) = out.last_mut()
            && previous.tick == element.tick
        {
            if is_last {
                *previous = *element;
            } else if element.step {
                previous.step = true;
            }
            continue;
        }
        out.push(*element);
    }
    if let Some(first) = out.first_mut() {
        first.step = false;
    }
    if let Some(last) = out.last_mut() {
        last.step = false;
    }
    let mut i = 1;
    while i + 1 < out.len() {
        let same_previous = (out[i].x, out[i].width) == (out[i - 1].x, out[i - 1].width);
        let same_next = (out[i].x, out[i].width) == (out[i + 1].x, out[i + 1].width);
        if !out[i].step && same_previous && same_next {
            out.remove(i);
        } else {
            i += 1;
        }
    }
    let mut i = 1;
    while i + 1 < out.len() {
        if !out[i].step
            && (out[i].x, out[i].width) == (out[i - 1].x, out[i - 1].width)
            && out[i].tick - out[i - 1].tick < MIN_REPEAT_GAP
        {
            out.remove(i);
        } else {
            i += 1;
        }
    }
    out
}

/// The active Cubic Bézier SLIDEs of a view.
#[derive(Debug, Default)]
pub struct CurvedSlides {
    slides: Vec<CurvedSlide>,
}

impl CurvedSlides {
    /// The objects, in the order they were added.
    #[must_use]
    pub fn slides(&self) -> &[CurvedSlide] {
        &self.slides
    }

    /// Mutable access to every active Curved SLIDE.
    pub fn slides_mut(&mut self) -> &mut [CurvedSlide] {
        &mut self.slides
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slides.is_empty()
    }

    /// Adds `slide` after the others.
    pub fn push(&mut self, slide: CurvedSlide) {
        self.slides.push(slide);
    }

    /// The object at `index`.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut CurvedSlide> {
        self.slides.get_mut(index)
    }

    /// Removes every object and returns them.
    pub fn take(&mut self) -> Vec<CurvedSlide> {
        std::mem::take(&mut self.slides)
    }

    /// Rebuilds the sampled cubic Bézier points of every object whose handles or snap changed.
    ///
    /// `StepMode::Snap` places steps every `snap_step` ticks unless the slide kept the interval
    /// it was lifted with.
    pub fn refresh(&mut self, snap_step: i32) {
        for slide in &mut self.slides {
            let interval = slide.step_interval.unwrap_or(snap_step);
            let snap_changed = slide.step_mode == StepMode::Snap && slide.last_snap != interval;
            if slide.elements.is_some() && !snap_changed {
                continue;
            }
            let primary = slide.sample_elements(interval);
            slide.copy_elements = Some(
                slide
                    .copies
                    .iter()
                    .map(|c| c.offset.apply(&primary))
                    .collect(),
            );
            slide.elements = Some(primary.into());
            slide.last_snap = interval;
        }
    }

    /// The chart notes being re-edited, which the view hides until they are committed.
    #[must_use]
    pub fn hidden(&self) -> Vec<ObjectId> {
        self.slides.iter().flat_map(CurvedSlide::replaced).collect()
    }
}

/// A committed Curved SLIDE, kept to lift its notes again exactly.
#[derive(Debug, Clone)]
struct Recipe {
    /// The editor state as committed, without the notes it replaced.
    slide: CurvedSlide,
    /// The `SLIDE` committed for each of its linked copies, if one was.
    copies: Vec<Option<ObjectId>>,
}

/// The [`Recipe`]s of the Curved SLIDEs committed, by the id of the note each made.
///
/// Note ids are not saved with a chart; [`sidecar`] keeps recipes across sessions. A recipe
/// only applies while its notes keep the shape they were committed with, give or take a move, so
/// undo and edits made elsewhere fall back to fitting the notes.
#[derive(Debug, Default)]
pub struct Recipes {
    /// Recipes by the id of the primary note, newest first.
    by_note: HashMap<ObjectId, Vec<Recipe>>,
    /// The primary note's id by the id of one of its copies.
    by_copy: HashMap<ObjectId, ObjectId>,
}

impl Recipes {
    /// Keeps `slide` as committed to the note `primary`, with the note made for each copy.
    pub fn record(&mut self, slide: &CurvedSlide, primary: ObjectId, copies: &[Option<ObjectId>]) {
        let mut slide = slide.clone();
        slide.replacing = None;
        slide.discarded.clear();
        for copy in &mut slide.copies {
            copy.replacing = None;
        }
        for &id in copies.iter().flatten() {
            self.by_copy.insert(id, primary);
        }
        self.by_note.entry(primary).or_default().insert(
            0,
            Recipe {
                slide,
                copies: copies.to_vec(),
            },
        );
    }

    /// Forgets every recipe, as for another chart.
    pub fn clear(&mut self) {
        self.by_note.clear();
        self.by_copy.clear();
    }

    /// The Curved SLIDE that made the note `id` (or its copy `id`), moved to where it is now in
    /// `notes`, or `None` when no recipe still matches it.
    #[must_use]
    pub fn lift(&self, notes: &[Note], id: ObjectId) -> Option<CurvedSlide> {
        self.lift_primary(notes, id, None)
            .or_else(|| self.lift_primary(notes, *self.by_copy.get(&id)?, Some(id)))
    }

    /// The newest recipe of the note `primary` that still matches it, and its copy `object_id` if given.
    ///
    /// Copies whose notes no longer match are left out of the lifted slide.
    fn lift_primary(
        &self,
        notes: &[Note],
        primary: ObjectId,
        object_id: Option<ObjectId>,
    ) -> Option<CurvedSlide> {
        let note = find_note(notes, primary)?;
        self.by_note.get(&primary)?.iter().find_map(|recipe| {
            if note.kind != recipe.slide.kind {
                return None;
            }
            let (delta_time, delta_x) = offset(note, recipe.slide.elements())?;
            // The horizontal symmetry folds lanes, so its notes do not move with the anchors.
            if delta_x != 0 && recipe.slide.symmetry_h {
                return None;
            }
            let mut copies = Vec::new();
            for ((copy, id), points) in recipe
                .slide
                .copies
                .iter()
                .zip(&recipe.copies)
                .zip(recipe.slide.copy_elements())
            {
                let moved = (delta_time, if copy.offset.mirror { -delta_x } else { delta_x });
                if let Some(id) = id.filter(|&id| {
                    find_note(notes, id).and_then(|n| offset(n, points)) == Some(moved)
                }) {
                    copies.push(LinkedCopy {
                        offset: copy.offset,
                        replacing: Some(id),
                    });
                }
            }
            if object_id.is_some_and(|object_id| !copies.iter().any(|c| c.replacing == Some(object_id))) {
                return None;
            }
            let mut slide = recipe.slide.clone();
            slide.shift(delta_time, delta_x);
            slide.copies = copies;
            if slide.step_mode == StepMode::Snap && slide.last_snap > 1 {
                slide.step_interval = Some(slide.last_snap);
            }
            if let Some(end) = note.children.last()
                && matches!(end.long_attribute, LongAttribute::End | LongAttribute::EndNoAction)
            {
                slide.end_attribute = end.long_attribute;
            }
            slide.replacing = Some(primary);
            Some(slide)
        })
    }
}

/// How far `(ticks, lanes)` the slide `note` is moved from the committed `points`, or `None` if
/// it differs from them otherwise.
fn offset(note: &Note, points: &[SampledPoint]) -> Option<(i32, i32)> {
    let first = points.first()?;
    if note.children.len() + 1 != points.len() {
        return None;
    }
    let (delta_time, delta_x) = (note.tick.0 - first.tick, note.x - first.x);
    std::iter::once(note)
        .chain(&note.children)
        .zip(points)
        .all(|(n, p)| {
            (
                n.tick.0 - delta_time,
                n.x - delta_x,
                n.width,
                n.height,
                n.long_attribute == LongAttribute::Step,
            ) == (p.tick, p.x, p.width, p.height, p.step)
        })
        .then_some((delta_time, delta_x))
}

/// The note `id` among `notes` and their children.
#[must_use]
pub fn find_note(notes: &[Note], id: ObjectId) -> Option<&Note> {
    notes.iter().find_map(|n| {
        if n.id == id {
            Some(n)
        } else {
            find_note(&n.children, id)
        }
    })
}

/// The path of the note `id` among `notes` and their children.
#[must_use]
pub fn find_path(notes: &[Note], id: ObjectId) -> Option<NotePath> {
    notes.iter().enumerate().find_map(|(i, n)| {
        if n.id == id {
            return Some(NotePath(vec![i]));
        }
        let mut path = find_path(&n.children, id)?;
        path.0.insert(0, i);
        Some(path)
    })
}

/// The pixel of the left edge of `lane` in whole pixels, truncated as Margrete divides.
fn lane_x(layout: &Layout, lane: i32) -> i32 {
    let (left, right) = layout.lanes;
    left + (right - left) * lane / LANES
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::Tick;

    use super::*;
    use crate::layout::ViewState;

    /// Lanes from 496 to 768 (17 pixels each), 10 ticks per pixel, tick 0 at row 552.
    fn layout() -> Layout {
        Layout::new(ViewState {
            width: 1000,
            height: 600,
            zoom: 0,
            scroll: 0,
            extended_field: false,
        })
    }

    #[test]
    fn handles_sit_at_begin_end_widths_and_bezier_controls() {
        let slide = CurvedSlide::new(1000);
        let layout = layout();
        assert_eq!(slide.rectangle(&layout, Handle::Anchor(0)), (491, 447, 501, 457));
        assert_eq!(slide.rectangle(&layout, Handle::Width(0)), (559, 447, 569, 457));
        assert_eq!(slide.rectangle(&layout, Handle::Anchor(1)), (695, 399, 705, 409));
        assert_eq!(slide.rectangle(&layout, Handle::Width(1)), (763, 399, 773, 409));
        assert_eq!(slide.rectangle(&layout, Handle::SymmetryH), (491, 461, 515, 485));
        assert_eq!(slide.rectangle(&layout, Handle::SymmetryV), (521, 461, 545, 485));
        assert_eq!(slide.anchors[0].control_out(), (2.0, 1240.0));
        assert_eq!(slide.anchors[1].control_in(), (14.0, 1240.0));
    }

    #[test]
    fn multi_point_subdivision_and_linked_tangents_and_alternate_break() {
        let mut slide = CurvedSlide::new(1000);
        let mid = slide.insert_anchor_midpoint().expect("subdivided");
        assert_eq!(mid, 1);
        assert_eq!(slide.anchors.len(), 3);
        assert!(slide.anchors[1].smooth);

        // Dragging ControlOut(1) without Alt mirrors ControlIn(1).
        let (cx, cy) = slide.anchors[1].center();
        slide.drag(Handle::ControlOut(1), pointer(cx + 4.0, cy + 80.0, false));
        assert!((slide.anchors[1].handle_out.0 - 4.0).abs() < 1e-3);
        assert!((slide.anchors[1].handle_in.0 + 4.0).abs() < 1e-3);

        // Dragging ControlOut(1) with Alt breaks smooth linking into a sharp corner.
        let old_in = slide.anchors[1].handle_in;
        slide.drag(
            Handle::ControlOut(1),
            Pointer {
                alternate: true,
                ..pointer(cx - 3.0, cy + 40.0, false)
            },
        );
        assert!(!slide.anchors[1].smooth);
        assert_eq!(slide.anchors[1].handle_in, old_in);

        // Removing the interior anchor returns to 2 anchors.
        assert!(slide.remove_anchor(1));
        assert_eq!(slide.anchors.len(), 2);
    }

    #[test]
    fn presets_step_modes_and_twin_mirror_work() {
        let mut slides = CurvedSlides::default();
        let mut slide = CurvedSlide::new(1000);
        slide.apply_preset(CurvePreset::EaseIn);
        slide.insert_anchor_midpoint();
        slide.step_mode = StepMode::Anchors;
        slide.toggle_twin();
        slides.push(slide);
        slides.refresh(120);

        let s = &slides.slides()[0];
        let elements = s.elements();
        let twin = &s.copy_elements()[0];
        assert_eq!(elements.len(), twin.len());
        assert!(elements.windows(2).all(|w| w[0].tick < w[1].tick));
        assert!(
            elements.iter().any(|p| p.step),
            "expected Step point at interior anchor"
        );
        for (a, b) in elements.iter().zip(twin.iter()) {
            assert_eq!(a.tick, b.tick);
            assert_eq!(a.width, b.width);
            assert_eq!(b.x, LANES - a.x - a.width);
        }

        // Snap step mode places steps at 120-tick multiples strictly inside (1000, 1480).
        let s_mut = slides.get_mut(0).expect("slide");
        s_mut.cycle_step_mode();
        assert_eq!(s_mut.step_mode, StepMode::Snap);
        slides.refresh(120);
        let step_ticks: Vec<i32> = slides.slides()[0]
            .elements()
            .iter()
            .filter(|p| p.step)
            .map(|p| p.tick)
            .collect();
        assert_eq!(step_ticks, vec![1080, 1200, 1320, 1440]);
    }

    #[test]
    fn from_note_lifts_air_slide_with_heights_and_steps() {
        let mut begin = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 2, 4);
        begin.height = 200;
        let mut step = Note::new(NoteKind::AirSlide, LongAttribute::Step, Tick(720), 10, 4);
        step.height = 300;
        let mut end = Note::new(NoteKind::AirSlide, LongAttribute::EndNoAction, Tick(960), 6, 2);
        end.height = 400;
        begin.children.push(step);
        begin.children.push(end);

        let slide = CurvedSlide::from_note(&begin).expect("valid air slide");
        assert_eq!(slide.kind, NoteKind::AirSlide);
        assert_eq!(slide.end_attribute, LongAttribute::EndNoAction);
        assert_eq!(slide.replacing, Some(begin.id));
        assert_eq!(slide.anchors.len(), 3);
        assert_eq!(slide.step_mode, StepMode::Anchors);
        let elements = slide.sample_elements(120);
        assert_eq!(
            elements.first().map(|e| (e.tick, e.x, e.height)),
            Some((480, 2, 200))
        );
        assert_eq!(
            elements.last().map(|e| (e.tick, e.x, e.width, e.height)),
            Some((960, 6, 2, 400))
        );
        assert!(
            elements
                .iter()
                .any(|e| e.tick == 720 && e.step && e.height == 300)
        );
    }

    /// The `SLIDE` notes `points` commit to.
    fn slide_note(points: &[SampledPoint]) -> Note {
        let make = |p: &SampledPoint, attribute| {
            let mut n = Note::new(NoteKind::Slide, attribute, Tick(p.tick), p.x, p.width);
            n.height = p.height;
            n
        };
        let (first, rest) = points.split_first().expect("a begin");
        let (last, rest) = rest.split_last().expect("an end");
        let mut begin = make(first, LongAttribute::Begin);
        begin.children.extend(rest.iter().map(|p| {
            make(
                p,
                if p.step {
                    LongAttribute::Step
                } else {
                    LongAttribute::Control
                },
            )
        }));
        begin.children.push(make(last, LongAttribute::End));
        begin
    }

    /// `points` moved `delta_time` ticks later and `delta_x` lanes right.
    fn moved(points: &[SampledPoint], delta_time: i32, delta_x: i32) -> Vec<SampledPoint> {
        points
            .iter()
            .map(|p| SampledPoint {
                tick: p.tick + delta_time,
                x: p.x + delta_x,
                ..*p
            })
            .collect()
    }

    /// A pointer at `(lane, tick)`, with the tick snapped to 120 and one lane as wide as a tick.
    fn pointer(lane: f32, tick: f32, shift: bool) -> Pointer {
        #[expect(clippy::cast_possible_truncation, reason = "test ticks are small")]
        let snapped = (tick / 120.0).round() as i32 * 120;
        Pointer {
            lane,
            raw_lane: lane,
            tick: snapped,
            raw_tick: tick,
            alternate: false,
            shift,
            aspect: 1.0,
        }
    }

    #[test]
    fn recipes_restore_the_exact_curve_after_a_move_and_link_the_twin() {
        let mut slide = CurvedSlide::new(1000);
        slide.anchors[1].x = 8;
        slide.apply_preset(CurvePreset::EaseIn);
        slide.insert_anchor_midpoint();
        slide.step_mode = StepMode::Snap;
        slide.toggle_twin();
        let mut slides = CurvedSlides::default();
        slides.push(slide);
        slides.refresh(120);
        let committed = slides.take().remove(0);

        // The chart notes, moved 480 ticks later and 2 lanes right (the twin 2 lanes left).
        let primary = slide_note(&moved(committed.elements(), 480, 2));
        let twin = slide_note(&moved(&committed.copy_elements()[0], 480, -2));
        let (primary_id, twin_id) = (primary.id, twin.id);
        let mut notes = vec![primary, twin];
        let mut recipes = Recipes::default();
        recipes.record(&committed, primary_id, &[Some(twin_id)]);

        let lifted = recipes.lift(&notes, primary_id).expect("recipe matches");
        assert_eq!(
            (lifted.replacing, lifted.copies[0].replacing),
            (Some(primary_id), Some(twin_id))
        );
        assert!(lifted.has_twin());
        assert_eq!(
            (lifted.step_mode, lifted.step_interval),
            (StepMode::Snap, Some(120))
        );
        for (a, b) in lifted.anchors.iter().zip(&committed.anchors) {
            assert_eq!(
                (a.tick, a.x, a.handle_in, a.handle_out),
                (b.tick + 480, b.x + 2, b.handle_in, b.handle_out)
            );
        }
        // Resampled on another snap grid, the steps stay where they were.
        let mut again = CurvedSlides::default();
        again.push(lifted);
        again.refresh(240);
        assert_eq!(
            again.slides()[0].elements(),
            moved(committed.elements(), 480, 2).as_slice()
        );
        assert_eq!(again.hidden(), vec![primary_id, twin_id]);

        // The twin lifts the same recipe.
        assert_eq!(
            recipes.lift(&notes, twin_id).and_then(|s| s.replacing),
            Some(primary_id)
        );

        // A twin moved on its own drops out of the link; a primary edited elsewhere has no recipe.
        notes[1].x += 1;
        let lifted = recipes
            .lift(&notes, primary_id)
            .expect("primary still matches");
        assert_eq!(lifted.copies.len(), 0);
        assert!(recipes.lift(&notes, twin_id).is_none());
        notes[0].children[0].x += 1;
        assert!(recipes.lift(&notes, primary_id).is_none());
    }

    #[test]
    fn from_note_reads_regular_steps_as_snap_and_splits_corners() {
        let mut begin = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 4, 4);
        for tick in [240, 480, 720] {
            begin
                .children
                .push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(tick), 4, 4));
        }
        begin
            .children
            .push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(960), 4, 4));
        let slide = CurvedSlide::from_note(&begin).expect("valid slide");
        assert_eq!(
            (slide.step_mode, slide.step_interval, slide.anchors.len()),
            (StepMode::Snap, Some(240), 2)
        );
        let mut slides = CurvedSlides::default();
        slides.push(slide);
        slides.refresh(120);
        let steps: Vec<i32> = slides.slides()[0]
            .elements()
            .iter()
            .filter(|p| p.step)
            .map(|p| p.tick)
            .collect();
        assert_eq!(steps, vec![240, 480, 720]);

        // Irregular steps stay anchors.
        begin.children[1].tick = Tick(600);
        let slide = CurvedSlide::from_note(&begin).expect("valid slide");
        assert_eq!(
            (slide.step_mode, slide.anchors.len()),
            (StepMode::Anchors, 5)
        );

        // A V-shaped slide gets an anchor at its corner and nowhere else.
        let mut v = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 0, 2);
        for k in 1..16 {
            let x = if k <= 8 { k } else { 16 - k };
            v.children.push(Note::new(
                NoteKind::Slide,
                LongAttribute::Control,
                Tick(60 * k),
                x,
                2,
            ));
        }
        v.children
            .push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(960), 0, 2));
        let slide = CurvedSlide::from_note(&v).expect("valid slide");
        let anchors: Vec<(i32, i32)> = slide.anchors.iter().map(|a| (a.tick, a.x)).collect();
        assert_eq!(anchors, vec![(0, 0), (480, 8), (960, 0)]);

        // A committed smooth curve fits back into one segment.
        let mut slides = CurvedSlides::default();
        slides.push(CurvedSlide::new(0));
        slides.refresh(120);
        let slide = CurvedSlide::from_note(&slide_note(slides.slides()[0].elements()))
            .expect("valid slide");
        assert_eq!(slide.anchors.len(), 2);
    }

    #[test]
    fn ribbon_drag_bends_the_segment_and_shift_snaps_tangents() {
        let layout = layout();
        let mut slide = CurvedSlide::new(1000);
        assert_eq!(slide.point_at(0, 0.5), (8.0, 1240.0));
        let (x, y) = CurvedSlide::point_px(&layout, (8.0, 1240.0));
        #[expect(clippy::cast_possible_truncation, reason = "pixels are small")]
        let (x, y) = (x.round() as i32, y.round() as i32);
        let (handle, offset) = slide.handle_at(&layout, x, y).expect("on the ribbon");
        assert_eq!((handle, offset), (Handle::Ribbon(0, 500), (0, 0)));

        slide.drag(handle, pointer(10.0, 1240.0, false));
        let (lane, tick) = slide.point_at(0, 0.5);
        assert!((lane - 10.0).abs() < 1e-3 && (tick - 1240.0).abs() < 1e-2);

        // Shift snaps a nearly vertical tangent to vertical on the tick grid.
        slide.drag(Handle::ControlOut(0), pointer(2.3, 1203.0, true));
        assert_eq!(slide.anchors[0].handle_out, (0.0, 200.0));
        // ...and a nearly horizontal one (as it looks on screen) to horizontal.
        let flat = Pointer {
            aspect: 170.0,
            ..pointer(4.0, 1060.0, true)
        };
        slide.drag(Handle::ControlOut(0), flat);
        assert_eq!(slide.anchors[0].handle_out, (2.0, 0.0));
    }
}
