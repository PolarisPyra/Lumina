//! The Front View pane (`CPaneFrontView`): a cross-section of the AIR heights at the cursor.
//!
//! The pane's render target (`CPaneFrontViewRenderTarget`, paint `FUN_1400affb0`) draws the
//! lanes across and the AIR heights up, and the AIR-SLIDE and AIR-CRUSH nodes of the timeline
//! being edited that lie within [`REACH`] ticks of the cursor, fading with their distance from
//! it. Time is not an axis. The wheel scrolls the heights and Ctrl+wheel zooms them
//! (`FUN_1400b0c20`). See "Front View" in `docs/rendering.md`.
//!
//! The port adds to it:
//!
//! - **Traces.** A line joins the points of each AIR-SLIDE and AIR-CRUSH within reach, brighter
//!   the nearer its ticks are to the cursor, in the colour the chart view draws its line in.
//! - **Reach.** Shift+wheel, which does nothing in Margrete, widens the reach from 60 ticks up
//!   to 1920 and back.
//! - **Linked highlight.** Nodes of the selected notes and of the note under the pointer in the
//!   chart view are framed; the shell frames in the chart view the note under the pointer here.
//! - **Adding points.** A click off the nodes adds a point at the cursor's tick, see
//!   [`add_point`].

// Rust guideline compliant 2026-10-09

#![expect(
    clippy::cast_precision_loss,
    reason = "pixel coordinates and heights are far below the 2^24 limit of f32"
)]

use gpui::{
    App, BorderStyle, Bounds, ContentMask, Hsla, PathBuilder, Pixels, Point, Window, fill, font,
    point, px, quad,
};
use lumina_editing::NotePath;
use chunithm_fumen::model::{Chart, FIELD_LANES, LongAttribute, MAX_AIR_HEIGHT, Note, NoteKind, Tick};

use crate::fonts::UI_FONT;
use crate::palette::{self, colorref};
use crate::timeline::NoteIndex;

/// Ticks either side of the cursor a node is drawn within (`0x1403987b8`, 60.0).
const REACH: i32 = 60;
/// Opacity of a node off the cursor's tick at no distance, falling linearly to 0 at
/// [`REACH`] (`0x140398658`).
const NEAR_OPACITY: f32 = 0.375;
/// Width the field leaves for the labels and margins (`FUN_1400212c0`).
const FIELD_MARGIN: i32 = 128;
/// Narrowest field (`FUN_1400212c0`).
const FIELD_MIN_WIDTH: i32 = 100;
/// Space above and below the field (`FUN_1400212c0`, `0x18`).
const FIELD_INSET: i32 = 24;
/// Lowest bottom of the field (`FUN_1400212c0`, `0x28`).
const FIELD_MIN_BOTTOM: i32 = 40;
/// Lanes of the field, and of the extended field (`FUN_140021800`).
const LANES: (u32, u32) = (16, 48);
/// Opacity of the extended field's outer thirds (`DAT_140398604`).
const OUTER_OPACITY: f32 = 0.25;
/// Height whose line is drawn bright: the default AIR height 8.0 (`FUN_140021800`).
const BRIGHT_HEIGHT: i32 = 80;
/// Distance of a label's right end from the field (`FUN_140021800`: a 64 pixel box `0x44`
/// left of the field).
const LABEL_GAP: f32 = 4.0;
/// Height of a label's box, with the label's row in the middle (`FUN_140021800`).
const LABEL_HEIGHT: f32 = 12.0;
/// Half the height of a node (`FUN_1400223c0`).
const NODE_HALF_HEIGHT: f32 = 2.0;
/// Highest zoom level: the heights are drawn `2^level` times as tall (`FUN_1400b0c20`).
const MAX_LEVEL: u32 = 4;
/// Wheel units of a notch (`WHEEL_DELTA`).
const WHEEL_NOTCH: i32 = 120;
/// Wheel units per height unit scrolled (`FUN_1400b0c20` adds `-(delta / 4)`).
const WHEEL_PER_HEIGHT: i32 = 4;
/// Widest reach level: the reach is [`REACH`] times `2^level`, up to 1920 ticks (port only).
const MAX_REACH_LEVEL: u32 = 5;
/// Opacity of a trace at the edge of the reach, rising linearly to 1 at the cursor (port only).
const TRACE_FAINT: f32 = 0.15;
/// Pieces a trace's line is cut into across the reach, each with its own opacity (port only).
const TRACE_PIECES: i32 = 8;
/// Lanes the inner field spans, for turning a lane into a fraction of it.
const LANE_COUNT: f64 = 16.0;
/// Equal parts of the extended field; the ordinary lanes are the middle one.
const EXTENDED_FIELD_PARTS: i32 = 3;
/// Width of the line of a freehand stroke being drawn, in pixels.
const STROKE_WIDTH: f32 = 2.0;
/// Width of the line of a trace, in pixels.
const TRACE_WIDTH: f32 = 2.0;
/// Pixels around a node that still hit it.
const HIT_PADDING: f32 = 3.0;
/// Highest AIR-CRUSH variation that has a colour of its own (`1..=14`).
const MAX_CRUSH_COLOR: u8 = 14;
/// When ranking the traces near a click, one lane counts as the whole height range divided by this.
const HEIGHT_PARTS_PER_LANE: i32 = 16;
/// Rank a trace to extend starts from, so that it comes behind every trace passing the tick.
const EXTENSION_RANK: f64 = 1e6;
/// Stored height units per unit of the height labels.
const HEIGHT_UNITS: f64 = 10.0;
/// Distance of the ring around a lit node from the node's left and top, and right and bottom.
const RING_OFFSET_BEFORE: f32 = 3.0;
const RING_OFFSET_AFTER: f32 = 2.0;

/// Height units between two height lines: `UNITS` times a unit that depends on the zoom level.
mod line_step {
    /// The unit at the two lowest zoom levels.
    pub const FAR_UNIT: i32 = 10;
    /// The unit at the zoom level after them.
    pub const NEAR_UNIT: i32 = 5;
    pub const UNITS: i32 = 4;
}

/// Scroll and zoom of the Front View's heights. Both start at 0, the whole height range.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrontView {
    /// Height at the bottom of the field, negated (renderer `+0x2d0`).
    scroll: i32,
    /// Zoom level (renderer `+0x2d4`).
    level: u32,
    /// Wheel units not acted on yet (`+0x3e0`).
    wheel: i32,
    /// Reach level, see [`MAX_REACH_LEVEL`] (port only).
    reach: u32,
}

/// What the Front View shows of the chart.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    pub chart: &'a Chart,
    /// The spatial index of the chart's notes, which finds the notes near the cursor without a
    /// walk of the whole chart at every frame.
    pub index: &'a NoteIndex,
    /// Tick of the cursor of the chart view.
    pub cursor: i32,
    /// Timeline being edited.
    pub timeline: i32,
    /// Whether control nodes are drawn (View > Visible Control Notes, and not playing).
    pub control_notes: bool,
    /// Notes whose nodes are framed: the selected notes and the note under the pointer in the
    /// chart view. A long note's begin frames all of its nodes.
    pub highlight: &'a [NotePath],
}

/// A node to draw.
#[derive(Debug, Clone, PartialEq)]
struct Node<'a> {
    path: NotePath,
    note: &'a Note,
    /// Whether the node is filled: the steps and ends of an AIR-SLIDE.
    filled: bool,
    opacity: f32,
    /// Whether the node is framed, see [`Scene::highlight`].
    lit: bool,
}

/// The field of the pane in whole pixels (`FUN_1400212c0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Field {
    /// Left and right of the lanes 0 to 16.
    inner: (i32, i32),
    /// Left and right of every lane drawn, the extended field's outer thirds included.
    outer: (i32, i32),
    top: i32,
    bottom: i32,
    extended: bool,
}

impl Field {
    fn new(width: i32, height: i32, extended: bool) -> Self {
        let field = (width - FIELD_MARGIN).max(FIELD_MIN_WIDTH);
        let (center, half) = (width / 2, field / 2);
        let outer = (center - half, center + half);
        let inner = if extended {
            (center - (half - field / EXTENDED_FIELD_PARTS), center + (half - field / EXTENDED_FIELD_PARTS))
        } else {
            outer
        };
        Self {
            inner,
            outer,
            top: FIELD_INSET,
            bottom: FIELD_MIN_BOTTOM.max(height - FIELD_INSET),
            extended,
        }
    }

    /// X of `fraction` of the way from the inner left to the inner right.
    fn x(&self, fraction: f64) -> f32 {
        lerp(self.inner, fraction)
    }

    /// Y of AIR `height` at `view`'s scroll and zoom.
    fn y(&self, view: FrontView, height: i32) -> f32 {
        self.y_at(view, f64::from(height))
    }

    /// Y of a fractional AIR `height`, as a point along a trace has.
    fn y_at(&self, view: FrontView, height: f64) -> f32 {
        let t = (f64::from(view.scroll) + height) * f64::from(view.magnification())
            / f64::from(MAX_AIR_HEIGHT);
        lerp((self.bottom, self.top), t)
    }

    fn holds(&self, y: f32) -> bool {
        (self.top as f32..=self.bottom as f32).contains(&y)
    }
}

/// The whole pixel `fraction` of the way from `from.0` to `from.1`.
fn lerp(from: (i32, i32), fraction: f64) -> f32 {
    ((1.0 - fraction) * f64::from(from.0) + fraction * f64::from(from.1)).round() as f32
}

impl FrontView {
    /// How many times the heights are magnified: 1, 2, 4, 8 or 16.
    fn magnification(self) -> i32 {
        1 << self.level
    }

    /// Height units between two height lines (`FUN_140021800`).
    fn line_step(self) -> i32 {
        let unit = match self.level {
            0 | 1 => line_step::FAR_UNIT,
            2 => line_step::NEAR_UNIT,
            _ => 1,
        };
        unit * line_step::UNITS
    }

    /// Ticks either side of the cursor the pane shows: [`REACH`] unless Shift+wheel widened it.
    #[must_use]
    pub fn reach(self) -> i32 {
        REACH << self.reach
    }

    /// Step a dragged or added node's height snaps to: the height lines' step.
    #[must_use]
    pub fn height_step(self) -> i32 {
        self.line_step()
    }

    /// Keeps the scroll inside the heights at this zoom (`FUN_140021240`).
    fn clamp_scroll(&mut self) {
        let lowest = -MAX_AIR_HEIGHT + MAX_AIR_HEIGHT / self.magnification();
        self.scroll = self.scroll.clamp(-MAX_AIR_HEIGHT, 0).max(lowest);
    }

    /// The wheel turned by `units` over the pane (`FUN_1400b0c20`); `true` when the view
    /// changed.
    ///
    /// Each whole notch scrolls 30 height units, up toward higher ones; with Ctrl it zooms in
    /// or out a level. With Shift held, which does nothing in Margrete, it doubles or halves the
    /// reach instead.
    pub fn wheel(&mut self, units: i32, control: bool, shift: bool) -> bool {
        self.wheel += units;
        if self.wheel.abs() < WHEEL_NOTCH {
            return false;
        }
        let turned = std::mem::take(&mut self.wheel);
        let before = *self;
        if shift {
            self.reach = if turned > 0 {
                (self.reach + 1).min(MAX_REACH_LEVEL)
            } else {
                self.reach.saturating_sub(1)
            };
            return self.reach != before.reach;
        }
        if control {
            self.level = if turned > 0 {
                (self.level + 1).min(MAX_LEVEL)
            } else {
                self.level.saturating_sub(1)
            };
        } else {
            self.scroll -= turned / WHEEL_PER_HEIGHT;
        }
        self.clamp_scroll();
        (self.scroll, self.level) != (before.scroll, before.level)
    }

    /// Paints the pane's content in `bounds` (`FUN_1400affb0`).
    pub fn paint(
        self,
        bounds: Bounds<Pixels>,
        scene: &Scene<'_>,
        window: &mut Window,
        context: &mut App,
    ) {
        let width = f32::from(bounds.size.width) as i32;
        let height = f32::from(bounds.size.height) as i32;
        let field = Field::new(width, height, scene.chart.metadata.extended_field);
        let mut painter = Painter {
            origin: bounds.origin,
            window,
            context,
        };
        painter
            .window
            .paint_quad(fill(bounds, colorref(palette::BACKGROUND, 1.0)));
        painter.grid(&field, self);
        let (top, bottom) = (
            bounds.origin.y + px(field.top as f32),
            bounds.origin.y + px(field.bottom as f32),
        );
        let mask = Bounds::from_corners(
            point(bounds.origin.x, top),
            point(bounds.origin.x + bounds.size.width, bottom),
        );
        painter
            .window
            .with_content_mask(Some(ContentMask { bounds: mask }), |window| {
                let mut painter = Painter {
                    origin: bounds.origin,
                    window,
                    context: &mut *painter.context,
                };
                for piece in traces(scene, self.reach()) {
                    painter.piece(&field, self, &piece);
                }
            });
        for crossing in crossings(scene) {
            painter.crossing(&field, self, &crossing);
        }
        for node in nodes(scene, self.reach()) {
            painter.node(&field, self, &node);
        }
    }

    /// Paints the freehand `stroke` `(lane, height)` being drawn, over what [`Self::paint`] drew.
    pub fn paint_stroke(
        self,
        bounds: Bounds<Pixels>,
        extended: bool,
        stroke: &[(f64, f64)],
        window: &mut Window,
    ) {
        let field = Field::new(
            f32::from(bounds.size.width) as i32,
            f32::from(bounds.size.height) as i32,
            extended,
        );
        let at = |&(lane, height): &(f64, f64)| {
            point(
                bounds.origin.x + px(field.x(lane / LANE_COUNT)),
                bounds.origin.y + px(field.y_at(self, height)),
            )
        };
        let Some((first, rest)) = stroke.split_first() else {
            return;
        };
        let mut builder = PathBuilder::stroke(px(STROKE_WIDTH));
        builder.move_to(at(first));
        for p in rest {
            builder.line_to(at(p));
        }
        if let Ok(path) = builder.build() {
            window.paint_path(path, colorref(palette::SELECTION, 1.0));
        }
    }

    /// The fractional lane and the height under a window pointer position, for a freehand
    /// stroke.
    pub fn stroke_point(
        self,
        bounds: Bounds<Pixels>,
        extended: bool,
        position: Point<Pixels>,
    ) -> (f64, f64) {
        let (lane, height) = self.point_at(bounds, extended, position);
        (lane, f64::from(height))
    }

    /// Converts a window pointer position into `(lane, height)` in the Front View.
    pub fn lane_height_at(
        self,
        bounds: Bounds<Pixels>,
        extended: bool,
        position: Point<Pixels>,
    ) -> (i32, i32) {
        let (lane, height) = self.point_at(bounds, extended, position);
        (lane.floor() as i32, height)
    }

    /// The fractional lane and the height under a window pointer position.
    fn point_at(self, bounds: Bounds<Pixels>, extended: bool, position: Point<Pixels>) -> (f64, i32) {
        let width = f32::from(bounds.size.width) as i32;
        let height = f32::from(bounds.size.height) as i32;
        let field = Field::new(width, height, extended);
        let local_x = f32::from(position.x - bounds.origin.x);
        let local_y = f32::from(position.y - bounds.origin.y);
        let span_x = f64::from((field.inner.1 - field.inner.0).max(1));
        let lane = (f64::from(local_x) - f64::from(field.inner.0)) / span_x * LANE_COUNT;
        let span_y = f64::from((field.bottom - field.top).max(1));
        let t = (f64::from(field.bottom) - f64::from(local_y)) / span_y;
        let raw_height = (t * f64::from(MAX_AIR_HEIGHT) / f64::from(self.magnification())
            - f64::from(self.scroll))
        .round() as i32;
        (lane, raw_height.clamp(0, MAX_AIR_HEIGHT))
    }

    /// Adds a point under window `position` with [`add_point`], its height snapped to
    /// [`Self::height_step`] unless `free`; returns where the point is.
    pub fn add_at(
        self,
        bounds: Bounds<Pixels>,
        chart: &mut Chart,
        index: &NoteIndex,
        at: (i32, i32),
        position: Point<Pixels>,
        free: bool,
    ) -> Option<NotePath> {
        let (lane, height) = self.point_at(bounds, chart.metadata.extended_field, position);
        let height = if free {
            height
        } else {
            snap_height(height, self.height_step())
        };
        add_point(chart, index, at, self.reach(), lane, height)
    }

    /// Hit-tests Front View nodes at window `position`, returning the topmost hit node's path and
    /// grab offsets `(lane_offset, height_offset)` relative to `(note.x, note.height)`.
    pub fn hit(
        self,
        bounds: Bounds<Pixels>,
        scene: &Scene<'_>,
        position: Point<Pixels>,
    ) -> Option<(NotePath, i32, i32)> {
        let width = f32::from(bounds.size.width) as i32;
        let height = f32::from(bounds.size.height) as i32;
        let field = Field::new(width, height, scene.chart.metadata.extended_field);
        let local_x = f32::from(position.x - bounds.origin.x);
        let local_y = f32::from(position.y - bounds.origin.y);
        let hit_pad = HIT_PADDING;
        let list = nodes(scene, self.reach());
        // Check topmost-drawn nodes first, preferring nodes directly on the cursor tick.
        let mut best: Option<&Node<'_>> = None;
        for node in list.iter().rev() {
            let y = field.y(self, node.note.height);
            if !field.holds(y) {
                continue;
            }
            let left = field.x(f64::from(node.note.x) / LANE_COUNT);
            let right = field.x(f64::from(node.note.x + node.note.width) / LANE_COUNT);
            if local_x >= left - hit_pad
                && local_x <= right + hit_pad
                && local_y >= y - NODE_HALF_HEIGHT - hit_pad
                && local_y <= y + NODE_HALF_HEIGHT + hit_pad
                && best.is_none_or(|previous| node.opacity > previous.opacity)
            {
                best = Some(node);
            }
        }
        let node = best?;
        let (lane, h) = self.lane_height_at(bounds, scene.chart.metadata.extended_field, position);
        Some((node.path.clone(), lane - node.note.x, h - node.note.height))
    }
}

/// The begins of the AIR-SLIDEs, then of the AIR-CRUSHes, of the edited timeline in the notes
/// spanning any of the ticks `low` to `high`, with where they are.
fn heads<'a>(scene: &Scene<'a>, (low, high): (i32, i32)) -> Vec<(NotePath, &'a Note)> {
    fn air_slides<'a>(note: &'a Note, path: NotePath, heads: &mut Vec<(NotePath, &'a Note)>) {
        if note.kind == NoteKind::AirSlide && note.long_attribute == LongAttribute::Begin {
            heads.push((path, note));
        } else {
            for (i, child) in note.children.iter().enumerate() {
                air_slides(child, path.child(i), heads);
            }
        }
    }
    let roots = scene.index.query(low, high);
    let mut heads = Vec::new();
    for &index in &roots {
        air_slides(&scene.chart.notes[index], NotePath::root(index), &mut heads);
    }
    // Margrete looks for AIR-CRUSHes / AIR-STRINGs among the top-level notes only, where they all are.
    for &index in &roots {
        let note = &scene.chart.notes[index];
        if matches!(note.kind, NoteKind::AirCrush | NoteKind::AirString)
            && note.long_attribute == LongAttribute::Begin
        {
            heads.push((NotePath::root(index), note));
        }
    }
    heads.retain(|(_, head)| head.timeline == scene.timeline);
    heads
}

/// The points of the long note `head`, the begin first, with where they are.
fn points<'a>(head: &'a Note, head_path: &NotePath) -> impl Iterator<Item = (NotePath, &'a Note)> {
    std::iter::once((head_path.clone(), head)).chain(
        head.children
            .iter()
            .enumerate()
            .map(|(i, child)| (head_path.child(i), child)),
    )
}

/// The nodes the pane draws for `scene` within `reach` ticks of the cursor, AIR-SLIDE nodes
/// first (`FUN_140021fe0`), then AIR-CRUSH nodes (`FUN_140022160`).
///
/// A long note's nodes are drawn when the note spans past the cursor's reach.
fn nodes<'a>(scene: &Scene<'a>, reach: i32) -> Vec<Node<'a>> {
    let mut nodes = Vec::new();
    for (head_path, head) in heads(scene, (scene.cursor - reach, scene.cursor + reach)) {
        let last = head.children.last().unwrap_or(head);
        if !(head.tick.0 < scene.cursor + reach && scene.cursor - reach < last.tick.0) {
            continue;
        }
        let lit_note = scene.highlight.contains(&head_path);
        for (path, note) in points(head, &head_path) {
            if note.timeline != scene.timeline || (note.tick.0 - scene.cursor).abs() >= reach {
                continue;
            }
            if matches!(note.long_attribute, LongAttribute::Control | LongAttribute::CurveControl)
                && !scene.control_notes
            {
                continue;
            }
            let filled = matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide)
                && matches!(note.long_attribute, LongAttribute::Step | LongAttribute::End);
            let lit = lit_note || scene.highlight.contains(&path);
            nodes.push(Node {
                path,
                note,
                filled,
                opacity: opacity(note.tick.0 - scene.cursor, reach),
                lit,
            });
        }
    }
    nodes
}

/// Opacity of a node `distance` ticks from the cursor (`FUN_1400223c0`).
fn opacity(distance: i32, reach: i32) -> f32 {
    if distance == 0 {
        1.0
    } else {
        (1.0 - distance.abs() as f32 / reach as f32) * NEAR_OPACITY
    }
}

/// A piece of the line of a trace, from one `(lane, height)` to another, with the lane at the
/// centre of the notes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Piece {
    from: (f64, f64),
    to: (f64, f64),
    opacity: f32,
    /// The colour the chart view draws the line in, as a COLORREF.
    color: u32,
    lit: bool,
}

/// The pieces of the lines joining the points of each trace within `reach` ticks of the
/// cursor, a line cut into pieces up to [`TRACE_PIECES`] to a reach, each as bright as its middle
/// is near the cursor. CURVE-CONTROL points, which the trace does not pass through, are left out.
fn traces(scene: &Scene<'_>, reach: i32) -> Vec<Piece> {
    let (low, high) = (scene.cursor - reach, scene.cursor + reach);
    let mut pieces = Vec::new();
    for (head_path, head) in heads(scene, (low, high)) {
        let color = trace_color(head);
        let lit = scene.highlight.contains(&head_path);
        let at = |note: &Note| {
            (
                f64::from(note.x) + f64::from(note.width) * 0.5,
                f64::from(note.height),
            )
        };
        let shown: Vec<&Note> = points(head, &head_path)
            .map(|(_, n)| n)
            .filter(|n| n.long_attribute != LongAttribute::CurveControl)
            .collect();
        for pair in shown.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (start, end) = (a.tick.0.max(low), b.tick.0.min(high));
            if b.tick.0 <= a.tick.0 || start >= end {
                continue;
            }
            let along = |tick: f64| {
                let t = (tick - f64::from(a.tick.0)) / f64::from(b.tick.0 - a.tick.0);
                let ((ax, ah), (bx, bh)) = (at(a), at(b));
                (ax + (bx - ax) * t, ah + (bh - ah) * t)
            };
            let count = (((end - start) * TRACE_PIECES + reach - 1) / reach).max(1);
            for k in 0..count {
                let from =
                    f64::from(start) + f64::from(end - start) * f64::from(k) / f64::from(count);
                let to =
                    f64::from(start) + f64::from(end - start) * f64::from(k + 1) / f64::from(count);
                let distance =
                    (f64::midpoint(from, to) - f64::from(scene.cursor)).abs() / f64::from(reach);
                let opacity = TRACE_FAINT + (1.0 - TRACE_FAINT) * (1.0 - distance as f32).max(0.0);
                pieces.push(Piece {
                    from: along(from),
                    to: along(to),
                    opacity,
                    color,
                    lit,
                });
            }
        }
    }
    pieces
}

/// The colour the chart view draws the line of the long note `head` in, as a COLORREF.
fn trace_color(head: &Note) -> u32 {
    match (head.kind, head.variation) {
        (NoteKind::AirCrush | NoteKind::AirString, 1..=MAX_CRUSH_COLOR) => {
            palette::AIR_CRUSH_COLORS[usize::from(head.variation) - 1]
        }
        (NoteKind::AirCrush | NoteKind::AirString, _) => palette::AIR_CRUSH,
        _ => palette::AIR_SLIDE_CENTER,
    }
}

/// Where a trace passes the cursor between two of its points: its lanes and height there.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Crossing {
    lanes: (f64, f64),
    height: f64,
    color: u32,
    lit: bool,
}

/// Where each trace passes the cursor between two points, its lanes and height interpolated,
/// so a trace that holds still between its points still shows (port only).
/// CURVE-CONTROL points are left out, as in [`traces`].
fn crossings(scene: &Scene<'_>) -> Vec<Crossing> {
    let mut crossings = Vec::new();
    for (head_path, head) in heads(scene, (scene.cursor, scene.cursor)) {
        let shown: Vec<&Note> = points(head, &head_path)
            .map(|(_, n)| n)
            .filter(|n| n.long_attribute != LongAttribute::CurveControl)
            .collect();
        let Some(pair) = shown
            .windows(2)
            .find(|w| w[0].tick.0 < scene.cursor && scene.cursor < w[1].tick.0)
        else {
            continue;
        };
        let (a, b) = (pair[0], pair[1]);
        let t = f64::from(scene.cursor - a.tick.0) / f64::from(b.tick.0 - a.tick.0);
        let mix = |from: i32, to: i32| f64::from(from) + f64::from(to - from) * t;
        let left = mix(a.x, b.x);
        crossings.push(Crossing {
            lanes: (left, left + mix(a.width, b.width)),
            height: mix(a.height, b.height),
            color: trace_color(head),
            lit: scene.highlight.contains(&head_path),
        });
    }
    crossings
}

/// `height` rounded to the nearest multiple of `step`, within the AIR heights.
#[must_use]
pub fn snap_height(height: i32, step: i32) -> i32 {
    let step = step.max(1);
    ((height + step / 2).div_euclid(step) * step).clamp(0, MAX_AIR_HEIGHT)
}

/// Adds a point at the tick `at.0` to an AIR-SLIDE or AIR-CRUSH of the timeline `at.1`, centred
/// on `lane` at `height`, and returns where it is (port only). `index` is the [`NoteIndex`] of
/// `chart`'s notes as they are.
///
/// The point goes into the trace passing the tick whose position there is nearest
/// `(lane, height)`, as a STEP of an AIR-SLIDE or a CONTROL of an AIR-CRUSH, with the width of
/// the point before it. With no trace passing the tick, the nearest trace ending within `reach`
/// ticks before it is extended: its end becomes a STEP or CONTROL and the new point its end.
/// A tick a trace already has a point on is left alone.
pub fn add_point(
    chart: &mut Chart,
    index: &NoteIndex,
    (tick, timeline): (i32, i32),
    reach: i32,
    lane: f64,
    height: i32,
) -> Option<NotePath> {
    let scene = Scene {
        chart,
        index,
        cursor: tick,
        timeline,
        control_notes: true,
        highlight: &[],
    };
    let mut best: Option<(f64, NotePath, bool)> = None;
    for (path, head) in heads(&scene, (tick - reach, tick + reach)) {
        let last = head.children.last().unwrap_or(head);
        if points(head, &path).any(|(_, n)| n.tick.0 == tick) {
            continue;
        }
        let ranked = if head.tick.0 < tick && tick < last.tick.0 {
            let shown: Vec<&Note> = points(head, &path)
                .map(|(_, n)| n)
                .filter(|n| n.long_attribute != LongAttribute::CurveControl)
                .collect();
            shown
                .windows(2)
                .find(|w| w[0].tick.0 < tick && tick < w[1].tick.0)
                .map(|w| {
                    let (before, after) = (w[0], w[1]);
                    let along =
                        f64::from(tick - before.tick.0) / f64::from(after.tick.0 - before.tick.0);
                    let center = |n: &Note| f64::from(n.x) + f64::from(n.width) * 0.5;
                    let center_at = center(before) + (center(after) - center(before)) * along;
                    let height_at =
                        f64::from(before.height) + f64::from(after.height - before.height) * along;
                    // A lane counts as much as a sixteenth of the heights.
                    (center_at - lane).abs()
                        + (height_at - f64::from(height)).abs() / f64::from(MAX_AIR_HEIGHT / HEIGHT_PARTS_PER_LANE)
                })
        } else if last.tick.0 < tick && tick - last.tick.0 <= reach {
            // A trace to extend ranks behind every trace passing the tick.
            Some(EXTENSION_RANK + f64::from(tick - last.tick.0))
        } else {
            None
        };
        if let Some(rank) = ranked
            && best.as_ref().is_none_or(|(r, ..)| rank < *r)
        {
            best = Some((rank, path, last.tick.0 < tick));
        }
    }
    let (_, path, extend) = best?;
    let head = path.get_mut(&mut chart.notes)?;
    let mid = if head.kind == NoteKind::AirCrush {
        LongAttribute::Control
    } else {
        LongAttribute::Step
    };
    let index = head.children.partition_point(|n| n.tick.0 < tick);
    let before = if index == 0 {
        &*head
    } else {
        &head.children[index - 1]
    };
    let width = before.width;
    #[expect(clippy::cast_possible_truncation, reason = "lanes are small")]
    let x = (lane - f64::from(width) * 0.5).round() as i32;
    let (min, max) = if chart.metadata.extended_field {
        (-FIELD_LANES, 2 * FIELD_LANES)
    } else {
        (0, FIELD_LANES)
    };
    let mut point = Note::new(
        head.kind,
        if extend { LongAttribute::End } else { mid },
        Tick(tick),
        x.clamp(min, max - width),
        width,
    );
    (point.height, point.timeline, point.variation) = (height, before.timeline, before.variation);
    if extend && let Some(end) = head.children.last_mut() {
        end.long_attribute = mid;
    }
    head.children.insert(index, point);
    Some(path.child(index))
}

struct Painter<'a> {
    origin: Point<Pixels>,
    window: &'a mut Window,
    context: &'a mut App,
}

impl Painter<'_> {
    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        point(self.origin.x + px(x), self.origin.y + px(y))
    }

    fn rectangle(&mut self, (left, top, right, bottom): (f32, f32, f32, f32), color: Hsla) {
        self.window.paint_quad(fill(
            Bounds::from_corners(self.at(left, top), self.at(right, bottom)),
            color,
        ));
    }

    /// The lanes, the height lines and their labels, and the line of height 0
    /// (`FUN_140021800`). Lines are one pixel wide and centered, as the chart view's are.
    fn grid(&mut self, field: &Field, view: FrontView) {
        let (top, bottom) = (field.top as f32, field.bottom as f32);
        let (outer_left, outer_right) = (field.outer.0 as f32, field.outer.1 as f32);
        if field.extended {
            let shade = colorref(palette::BAR_LINE, OUTER_OPACITY);
            self.rectangle((outer_left, top, field.inner.0 as f32, bottom), shade);
            self.rectangle((field.inner.1 as f32, top, outer_right, bottom), shade);
        }
        let lanes = if field.extended { LANES.1 } else { LANES.0 };
        for lane in 0..=lanes {
            let x = lerp(field.outer, f64::from(lane) / f64::from(lanes));
            let color = if lane % 2 == 0 {
                palette::GRID_MAJOR
            } else {
                palette::GRID_MINOR
            };
            self.rectangle((x - 0.5, top, x + 0.5, bottom), colorref(color, 1.0));
        }
        let heights = (0..=MAX_AIR_HEIGHT).step_by(view.line_step().unsigned_abs() as usize);
        for height in heights.clone() {
            let y = field.y(view, height);
            if height > 0 && field.holds(y) {
                let color = if height == BRIGHT_HEIGHT {
                    palette::GRID_MAJOR
                } else {
                    palette::GRID_MINOR
                };
                self.rectangle(
                    (outer_left, y - 0.5, outer_right, y + 0.5),
                    colorref(color, 1.0),
                );
            }
        }
        for height in heights {
            let y = field.y(view, height);
            if field.holds(y) {
                self.label(
                    format!("{:.1}", f64::from(height) / HEIGHT_UNITS),
                    field.inner.0 as f32 - LABEL_GAP,
                    y,
                );
            }
        }
        // Drawn last and wherever it falls.
        let y = field.y(view, 0);
        self.rectangle(
            (outer_left, y - 0.5, outer_right, y + 0.5),
            colorref(palette::CURSOR, 1.0),
        );
    }

    /// A height label ending at `right`, centered on the row `y`.
    fn label(&mut self, text: String, right: f32, y: f32) {
        let color = colorref(palette::AIR_UP, 1.0);
        let run = gpui::TextRun {
            len: text.len(),
            font: font(UI_FONT),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            self.window
                .text_system()
                .shape_line(text.into(), px(LABEL_HEIGHT), &[run], None);
        let origin = self.at(right - f32::from(line.width), y - LABEL_HEIGHT / 2.0);
        // A label that cannot be rasterized is left out; the grid stays readable without it.
        line.paint(
            origin,
            px(LABEL_HEIGHT),
            gpui::TextAlign::Left,
            None,
            self.window,
            self.context,
        )
        .ok();
    }

    /// A piece of the line of a trace, in the colour of its line in the chart view, or the
    /// selection colour when lit.
    fn piece(&mut self, field: &Field, view: FrontView, piece: &Piece) {
        let at =
            |(lane, height): (f64, f64)| self.at(field.x(lane / LANE_COUNT), field.y_at(view, height));
        let mut builder = PathBuilder::stroke(px(TRACE_WIDTH));
        builder.move_to(at(piece.from));
        builder.line_to(at(piece.to));
        let color = if piece.lit {
            palette::SELECTION
        } else {
            piece.color
        };
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, colorref(color, piece.opacity));
        }
    }

    /// A crossing: an unfilled rectangle across its lanes at its height, in its trace's colour.
    fn crossing(&mut self, field: &Field, view: FrontView, crossing: &Crossing) {
        let y = field.y_at(view, crossing.height);
        if !field.holds(y) {
            return;
        }
        let left = field.x(crossing.lanes.0 / LANE_COUNT) + 1.0;
        let right = field.x(crossing.lanes.1 / LANE_COUNT) - 1.0;
        let frame = Bounds::from_corners(
            self.at(left - 1.0, y - NODE_HALF_HEIGHT - 1.0),
            self.at(right, y + NODE_HALF_HEIGHT),
        );
        let color = colorref(
            if crossing.lit {
                palette::SELECTION
            } else {
                crossing.color
            },
            1.0,
        );
        self.window.paint_quad(quad(
            frame,
            px(0.0),
            gpui::transparent_black(),
            px(1.0),
            color,
            BorderStyle::default(),
        ));
    }

    /// A node: a rectangle across its lanes at its height (`FUN_1400223c0`, `FUN_1400226f0`).
    fn node(&mut self, field: &Field, view: FrontView, node: &Node<'_>) {
        let y = field.y(view, node.note.height);
        if !field.holds(y) {
            return;
        }
        let left = field.x(f64::from(node.note.x) / LANE_COUNT) + 1.0;
        let right = field.x(f64::from(node.note.x + node.note.width) / LANE_COUNT) - 1.0;
        let (top, bottom) = (y - NODE_HALF_HEIGHT, y + NODE_HALF_HEIGHT);
        // The outline lies on the pixels just inside each edge, as the chart view's do.
        let frame = Bounds::from_corners(self.at(left - 1.0, top - 1.0), self.at(right, bottom));
        let background = if node.filled {
            colorref(palette::AIR_NODE, node.opacity)
        } else {
            gpui::transparent_black()
        };
        let border = colorref(palette::FOREGROUND, node.opacity);
        self.window.paint_quad(quad(
            frame,
            px(0.0),
            background,
            px(1.0),
            border,
            BorderStyle::default(),
        ));
        if node.lit {
            let ring = Bounds::from_corners(
                self.at(left - RING_OFFSET_BEFORE, top - RING_OFFSET_BEFORE),
                self.at(right + RING_OFFSET_AFTER, bottom + RING_OFFSET_AFTER),
            );
            let clear = gpui::transparent_black();
            self.window.paint_quad(quad(
                ring,
                px(0.0),
                clear,
                px(1.0),
                colorref(palette::SELECTION, 1.0),
                BorderStyle::default(),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(kind: NoteKind, long_attribute: LongAttribute, tick: i32, height: i32) -> Note {
        let mut note = Note::new(kind, long_attribute, Tick(tick), 4, 8);
        note.height = height;
        note
    }

    fn air_slide(ticks: &[i32]) -> Note {
        let mut ground = note(NoteKind::Tap, LongAttribute::None, ticks[0], 0);
        let mut air = note(NoteKind::Air, LongAttribute::None, ticks[0], 0);
        let mut head = note(NoteKind::AirSlide, LongAttribute::Begin, ticks[0], 80);
        for (i, &tick) in ticks.iter().enumerate().skip(1) {
            let attribute = if i + 1 == ticks.len() {
                LongAttribute::End
            } else {
                LongAttribute::Step
            };
            head.children
                .push(note(NoteKind::AirSlide, attribute, tick, 120));
        }
        air.children.push(head);
        ground.children.push(air);
        ground
    }

    fn scene<'a>(chart: &'a Chart, index: &'a NoteIndex, cursor: i32) -> Scene<'a> {
        Scene {
            chart,
            index,
            cursor,
            timeline: 0,
            control_notes: true,
            highlight: &[],
        }
    }

    /// Adds a point with [`add_point`] at the default reach, the chart indexed as it is.
    fn add(chart: &mut Chart, at: (i32, i32), lane: f64, height: i32) -> Option<NotePath> {
        let index = NoteIndex::build(&chart.notes);
        add_point(chart, &index, at, REACH, lane, height)
    }

    #[test]
    fn field_centers_the_lanes_and_keeps_the_extended_thirds_outside() {
        let field = Field::new(400, 300, false);
        assert_eq!(
            (field.inner, field.outer, field.top, field.bottom),
            ((64, 336), (64, 336), 24, 276)
        );
        let field = Field::new(400, 30, true);
        assert_eq!(
            (field.inner, field.outer, field.bottom),
            ((154, 246), (64, 336), 40)
        );
        assert_eq!(Field::new(150, 300, false).outer, (25, 125));
    }

    #[test]
    fn heights_map_from_the_bottom_up_by_scroll_and_zoom() {
        let field = Field::new(400, 384, false);
        let view = FrontView::default();
        assert_eq!(
            (field.y(view, 0), field.y(view, MAX_AIR_HEIGHT)),
            (360.0, 24.0)
        );
        let view = FrontView {
            scroll: -180,
            level: 1,
            ..FrontView::default()
        };
        assert_eq!(
            (field.y(view, 180), field.y(view, MAX_AIR_HEIGHT)),
            (360.0, 24.0)
        );
    }

    #[test]
    fn the_wheel_scrolls_and_zooms_within_the_heights() {
        let mut view = FrontView::default();
        assert!(
            !view.wheel(WHEEL_NOTCH, false, false),
            "the whole range is in view at level 0"
        );
        assert!(view.wheel(WHEEL_NOTCH, true, false));
        assert_eq!(view.level, 1);
        assert!(!view.wheel(60, false, false));
        assert!(view.wheel(60, false, false));
        assert_eq!(view.scroll, -30);
        for _ in 0..10 {
            view.wheel(WHEEL_NOTCH, false, false);
        }
        assert_eq!(view.scroll, -180);
        assert!(view.wheel(-WHEEL_NOTCH, true, false));
        assert_eq!((view.level, view.scroll), (0, 0));
        assert!(
            view.wheel(WHEEL_NOTCH, true, true),
            "Shift+wheel widens the reach"
        );
        assert_eq!((view.level, view.reach()), (0, 120));
        for _ in 0..9 {
            view.wheel(WHEEL_NOTCH, true, false);
        }
        assert_eq!(view.level, MAX_LEVEL);
    }

    #[test]
    fn height_lines_step_closer_when_zoomed() {
        let steps: Vec<i32> = (0..=MAX_LEVEL)
            .map(|level| {
                FrontView {
                    level,
                    ..FrontView::default()
                }
                .line_step()
            })
            .collect();
        assert_eq!(steps, [40, 40, 20, 4, 4]);
    }

    #[test]
    fn only_nodes_near_the_cursor_are_drawn_and_they_fade() {
        let chart = Chart {
            notes: vec![air_slide(&[0, 30, 200])],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        let drawn = nodes(&scene(&chart, &index, 30), REACH);
        let ticks: Vec<(i32, bool)> = drawn
            .iter()
            .map(|node| (node.note.tick.0, node.filled))
            .collect();
        assert_eq!(ticks, [(0, false), (30, true)]);
        assert!((drawn[0].opacity - 0.5 * NEAR_OPACITY).abs() < 1e-6);
        assert!((drawn[1].opacity - 1.0).abs() < f32::EPSILON);
        assert_eq!(nodes(&scene(&chart, &index, 300), REACH).len(), 0);
        // The slide spans the cursor, but none of its nodes is within reach.
        assert_eq!(nodes(&scene(&chart, &index, 115), REACH).len(), 0);
        assert_eq!(
            nodes(
                &Scene {
                    timeline: 1,
                    ..scene(&chart, &index, 30)
                },
                REACH
            )
            .len(),
            0
        );
    }

    #[test]
    fn air_crushes_are_outlined_and_control_nodes_follow_the_view_option() {
        let mut crush = note(NoteKind::AirCrush, LongAttribute::Begin, 0, 40);
        crush
            .children
            .push(note(NoteKind::AirCrush, LongAttribute::Control, 10, 40));
        crush
            .children
            .push(note(NoteKind::AirCrush, LongAttribute::End, 20, 40));
        let chart = Chart {
            notes: vec![crush],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        let drawn = nodes(&scene(&chart, &index, 10), REACH);
        assert_eq!(drawn.len(), 3);
        assert!(drawn.iter().all(|node| !node.filled));
        let hidden = nodes(
            &Scene {
                control_notes: false,
                ..scene(&chart, &index, 10)
            },
            REACH,
        );
        assert_eq!(hidden.len(), 2);
    }

    #[test]
    fn shift_wheel_widens_the_reach_and_nodes_follow_it() {
        let chart = Chart {
            notes: vec![air_slide(&[0, 30, 200])],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        let mut view = FrontView::default();
        for _ in 0..10 {
            view.wheel(WHEEL_NOTCH, false, true);
        }
        assert_eq!(view.reach(), 1920);
        assert_eq!(nodes(&scene(&chart, &index, 115), view.reach()).len(), 3);
        view.wheel(-WHEEL_NOTCH, false, true);
        assert_eq!(view.reach(), 960);
    }

    #[test]
    fn traces_fade_away_from_the_cursor_and_stop_at_the_reach() {
        let chart = Chart {
            notes: vec![air_slide(&[0, 240])],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        let pieces = traces(&scene(&chart, &index, 120), REACH);
        assert_eq!(pieces.len(), 16, "two reaches of eight pieces");
        // Lane centre 8, heights 80 to 120 over 240 ticks: the window is ticks 60 to 180.
        assert_eq!(pieces[0].from, (8.0, 90.0));
        assert_eq!(pieces[15].to, (8.0, 110.0));
        let brightest = pieces.iter().map(|p| p.opacity).fold(0.0, f32::max);
        assert!(
            pieces[0].opacity < brightest && (pieces[7].opacity - brightest).abs() < f32::EPSILON
        );
        let head = [NotePath::root(0).child(0).child(0)];
        let lit = Scene {
            highlight: &head,
            ..scene(&chart, &index, 120)
        };
        assert!(
            traces(&lit, REACH)
                .iter()
                .all(|p| p.lit && p.color == palette::AIR_SLIDE_CENTER)
        );
        assert_eq!(traces(&scene(&chart, &index, 400), REACH).len(), 0);
    }

    #[test]
    fn nodes_of_a_highlighted_note_are_lit() {
        let chart = Chart {
            notes: vec![air_slide(&[0, 30, 200])],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        let head = NotePath::root(0).child(0).child(0);
        let lit = Scene {
            highlight: std::slice::from_ref(&head),
            ..scene(&chart, &index, 30)
        };
        assert!(nodes(&lit, REACH).iter().all(|n| n.lit));
        let one = [head.child(0)];
        let lit = Scene {
            highlight: &one,
            ..scene(&chart, &index, 30)
        };
        assert_eq!(
            nodes(&lit, REACH).iter().map(|n| n.lit).collect::<Vec<_>>(),
            [false, true]
        );
    }

    #[test]
    fn a_point_goes_into_the_trace_passing_the_cursor() {
        let mut chart = Chart {
            notes: vec![air_slide(&[0, 240])],
            ..Chart::default()
        };
        let head = NotePath::root(0).child(0).child(0);
        let added = add(&mut chart, (120, 0), 3.0, 200);
        assert_eq!(added, Some(head.child(0)));
        let point = head.child(0).get(&chart.notes).unwrap();
        assert_eq!(
            (
                point.long_attribute,
                point.tick.0,
                point.x,
                point.width,
                point.height
            ),
            (LongAttribute::Step, 120, 0, 8, 200)
        );
        assert_eq!(
            head.child(1).get(&chart.notes).unwrap().long_attribute,
            LongAttribute::End
        );
        assert_eq!(
            add(&mut chart, (120, 0), 3.0, 200),
            None,
            "the tick is taken"
        );
        assert_eq!(add(&mut chart, (60, 1), 3.0, 200), None, "another timeline");
    }

    #[test]
    fn a_point_past_the_end_extends_the_trace() {
        let mut crush = note(NoteKind::AirCrush, LongAttribute::Begin, 0, 40);
        crush
            .children
            .push(note(NoteKind::AirCrush, LongAttribute::End, 100, 40));
        let mut chart = Chart {
            notes: vec![crush],
            ..Chart::default()
        };
        assert_eq!(
            add(&mut chart, (140, 0), 8.0, 120),
            Some(NotePath::root(0).child(1))
        );
        let attributes: Vec<(LongAttribute, i32)> = chart.notes[0]
            .children
            .iter()
            .map(|n| (n.long_attribute, n.height))
            .collect();
        assert_eq!(attributes, [(LongAttribute::Control, 40), (LongAttribute::End, 120)]);
        assert_eq!(
            add(&mut chart, (300, 0), 8.0, 120),
            None,
            "beyond the reach"
        );
    }

    #[test]
    fn heights_snap_to_the_nearest_step() {
        assert_eq!(
            (
                snap_height(59, 40),
                snap_height(60, 40),
                snap_height(355, 40)
            ),
            (40, 80, MAX_AIR_HEIGHT)
        );
    }

    #[test]
    fn front_view_hit_and_lane_height_mapping() {
        let chart = Chart {
            notes: vec![air_slide(&[0, 30, 200])],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        let view = FrontView::default();
        let bounds = Bounds::new(point(px(0.0), px(0.0)), gpui::size(px(400.0), px(384.0)));
        let field = Field::new(400, 384, false);
        // Node at tick 30 has x=4, width=8, height=120.
        let center_x = field.x(8.0 / 16.0);
        let center_y = field.y(view, 120);
        let hit = view.hit(
            bounds,
            &scene(&chart, &index, 30),
            point(px(center_x), px(center_y)),
        );
        assert_eq!(
            hit,
            Some((NotePath::root(0).child(0).child(0).child(0), 4, 0))
        );
        let (lane, h) = view.lane_height_at(bounds, false, point(px(center_x), px(center_y)));
        assert_eq!((lane, h), (8, 120));
    }

    #[test]
    fn a_crush_holding_still_shows_where_it_passes_the_cursor() {
        let mut head = note(NoteKind::AirCrush, LongAttribute::Begin, 960, 100);
        head.children
            .push(note(NoteKind::AirCrush, LongAttribute::End, 1440, 100));
        let chart = Chart {
            notes: vec![head],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        // Far from both points no node shows, and the trace has no length across the pane.
        assert_eq!(nodes(&scene(&chart, &index, 1120), REACH), vec![]);
        let crossing = Crossing {
            lanes: (4.0, 12.0),
            height: 100.0,
            color: palette::AIR_CRUSH,
            lit: false,
        };
        assert_eq!(crossings(&scene(&chart, &index, 1120)), vec![crossing]);
        // On a point its node shows instead, and outside the note nothing does.
        assert_eq!(crossings(&scene(&chart, &index, 960)), vec![]);
        assert_eq!(crossings(&scene(&chart, &index, 1500)), vec![]);
    }

    #[test]
    fn a_crossing_takes_the_lanes_and_height_between_the_points() {
        let mut head = note(NoteKind::AirCrush, LongAttribute::Begin, 960, 80);
        let mut end = note(NoteKind::AirCrush, LongAttribute::End, 1440, 100);
        (end.x, end.width) = (8, 4);
        head.children.push(end);
        let chart = Chart {
            notes: vec![head],
            ..Chart::default()
        };
        let index = NoteIndex::build(&chart.notes);
        let crossing = crossings(&scene(&chart, &index, 1080))[0];
        assert_eq!((crossing.lanes, crossing.height), ((5.0, 12.0), 85.0));
    }
}
