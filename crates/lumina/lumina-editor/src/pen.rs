//! The Pen tool: the note a click creates and how a drag moves or resizes a note
//! (`CMouseActionInsertNote`, `CMouseActionResizeNote`, `CMouseActionMoveNote`).
//!
//! See `docs/rendering.md` (Mouse) for the Margrete behavior this reproduces.

// Rust guideline compliant 2026-10-09

use std::f64::consts::FRAC_PI_3;

use lumina_editing::adjust::{self, Target};
use lumina_editing::insert::{self, NewNote};
use lumina_editing::{NotePath, Object};
use chunithm_fumen::model::{
    Chart, Direction, FIELD_LANES, LongAttribute, MAX_AIR_HEIGHT, Note, NoteKind, Tick,
};

use crate::command_id;
use crate::hit::{Group, Hit};
use crate::layout::Layout;
use crate::timeline::{Drag, GhostNote, object_rectangle};
use crate::view_cursor::ViewCursor;

/// Width in lanes of the notes a new view creates (view state constructor near `1400b0f48`).
pub const DEFAULT_WIDTH: i32 = 4;
/// Part of a note's width, from either edge, where a drag resizes it (`DAT_140398604`).
const EDGE: f32 = 0.25;
/// Pixels from the center of a side-view marker to its left edge (`FUN_14001e7c0`).
const MARKER_REACH: i32 = 4;
/// Pixels the pointer must leave the press by before an AIR turns (`DAT_1403986e0`).
const TURN_REACH: i32 = 16;
/// Step an Alt+drag snaps a height to (port only).
pub const HEIGHT_SNAP: i32 = 40;

/// The note the Pen tool creates, chosen on the note toolbar (`DAT_1404066c8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteType {
    /// TAP; the type of a new session.
    Tap,
    /// ExTAP.
    ExTap,
    /// FLICK.
    Flick,
    /// SLIDE; a click on a SLIDE adds a control point.
    Slide,
    /// SLIDE; a click on a SLIDE adds a judged step.
    SlideStep,
    /// HOLD.
    Hold,
    /// AIR pointing up.
    AirUp,
    /// AIR pointing up and left.
    AirUpLeft,
    /// AIR pointing up and right.
    AirUpRight,
    /// AIR pointing down.
    AirDown,
    /// AIR pointing down and left.
    AirDownLeft,
    /// AIR pointing down and right.
    AirDownRight,
    /// AIR-HOLD.
    AirHold,
    /// AIR-SLIDE; a click on an AIR-SLIDE adds a judged step.
    AirSlide,
    /// AIR-SLIDE; a click on an AIR-SLIDE adds a control point.
    AirSlideControl,
    /// AIR-CRUSH judged at every snap interval.
    AirCrush,
    /// AIR-CRUSH judged like a trace.
    AirCrushControl,
    /// DAMAGE.
    Damage,
    /// CLICK (`CLK`, unjudged metronome click sound).
    Click,
}

impl NoteType {
    /// Every type next to its command identifier, in the order of the note toolbar (toolbar 312).
    pub const COMMANDS: [(u16, Self); 19] = [
        (command_id::NOTE_TAP, Self::Tap),
        (command_id::NOTE_EX_TAP, Self::ExTap),
        (command_id::NOTE_FLICK, Self::Flick),
        (command_id::NOTE_SLIDE_CONTROL, Self::Slide),
        (command_id::NOTE_SLIDE_STEP, Self::SlideStep),
        (command_id::NOTE_HOLD, Self::Hold),
        (command_id::NOTE_AIR_UP, Self::AirUp),
        (command_id::NOTE_AIR_UP_LEFT, Self::AirUpLeft),
        (command_id::NOTE_AIR_UP_RIGHT, Self::AirUpRight),
        (command_id::NOTE_AIR_DOWN, Self::AirDown),
        (command_id::NOTE_AIR_DOWN_LEFT, Self::AirDownLeft),
        (command_id::NOTE_AIR_DOWN_RIGHT, Self::AirDownRight),
        (command_id::NOTE_AIR_HOLD, Self::AirHold),
        (command_id::NOTE_AIR_SLIDE_STEP, Self::AirSlide),
        (command_id::NOTE_AIR_SLIDE_CONTROL, Self::AirSlideControl),
        (command_id::NOTE_AIR_CRUSH_INTERVAL, Self::AirCrush),
        (command_id::NOTE_AIR_CRUSH_CONTROL, Self::AirCrushControl),
        (command_id::NOTE_DAMAGE, Self::Damage),
        (command_id::NOTE_CLICK, Self::Click),
    ];

    /// The type a Margrete command identifier selects.
    pub fn from_id(id: u16) -> Option<Self> {
        Self::COMMANDS
            .iter()
            .find(|(command, _)| *command == id)
            .map(|&(_, note_type)| note_type)
    }

    /// The type before (`back`) or after this one in [`Self::COMMANDS`], wrapping around.
    ///
    /// Tab+wheel steps through the types so (`FUN_1400e3060`): a turn away from the user goes
    /// back, one toward the user forward.
    pub fn stepped(self, back: bool) -> Self {
        let count = Self::COMMANDS.len();
        let index = Self::COMMANDS
            .iter()
            .position(|&(_, note_type)| note_type == self)
            .unwrap_or(0);
        Self::COMMANDS[(index + if back { count - 1 } else { 1 }) % count].1
    }

    /// Whether the type is one of the six AIR arrows.
    fn is_air(self) -> bool {
        self.air_direction().is_some()
    }

    fn air_direction(self) -> Option<Direction> {
        match self {
            Self::AirUp => Some(Direction::Up),
            Self::AirUpLeft => Some(Direction::UpLeft),
            Self::AirUpRight => Some(Direction::UpRight),
            Self::AirDown => Some(Direction::Down),
            Self::AirDownLeft => Some(Direction::DownLeft),
            Self::AirDownRight => Some(Direction::DownRight),
            _ => None,
        }
    }

    /// The long AIR note the type attaches to an AIR, if it is one.
    fn air_long(self) -> Option<NoteKind> {
        match self {
            Self::AirHold => Some(NoteKind::AirHold),
            Self::AirSlide | Self::AirSlideControl => Some(NoteKind::AirSlide),
            _ => None,
        }
    }

    /// Which AIR notes the hit test looks at first while this type is chosen (`FUN_14000db10`).
    pub fn hit_group(self) -> Group {
        match self {
            Self::AirHold => Group::AirHold,
            Self::AirSlide | Self::AirSlideControl => Group::AirSlide,
            Self::AirCrush | Self::AirCrushControl => Group::AirCrush,
            _ => Group::Default,
        }
    }

    /// The long note whose body the type does not draw over.
    fn body(self) -> Option<NoteKind> {
        match self {
            Self::Slide | Self::SlideStep => Some(NoteKind::Slide),
            Self::AirCrush | Self::AirCrushControl => Some(NoteKind::AirCrush),
            _ => self.air_long(),
        }
    }
}

/// The settings a click of the Pen tool works with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pen {
    /// The note to create.
    pub note_type: NoteType,
    /// Width in lanes of the note.
    pub width: i32,
    /// Snap interval in ticks; the length of a new long note.
    pub snap: i32,
    /// Timeline the note goes to.
    pub timeline: i32,
}

/// The note a hit names, for the hits that name one.
fn hit_note(hit: &Hit) -> Option<&NotePath> {
    match hit {
        Hit::Note(path) | Hit::Body(path) | Hit::SideNode(path) | Hit::SideBody(path) => Some(path),
        Hit::Frame
        | Hit::FrameTop
        | Hit::FrameBottom
        | Hit::FrameLeft
        | Hit::FrameRight
        | Hit::FrameTopLeft
        | Hit::FrameTopRight
        | Hit::FrameBottomLeft
        | Hit::FrameBottomRight
        | Hit::Event(_)
        | Hit::ImageEdge(..)
        | Hit::ImageBody(_)
        | Hit::CurvedSlide { .. } => None,
    }
}

/// Whether `note` can carry an AIR: a TAP, ExTAP, FLICK, DAMAGE or the end of a HOLD,
/// HEAVEN-HOLD, or SLIDE.
fn is_ground(note: &Note) -> bool {
    matches!(
        note.kind,
        NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage
    ) || (matches!(note.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide)
        && matches!(note.long_attribute, LongAttribute::End | LongAttribute::EndNoAction))
}

/// Whether a click with the Pen tool on `hit` creates a note (`FUN_1400a5b60`).
///
/// `in_field` tells whether the pointer is between the left and right edge of the field.
/// Empty space takes every type. The body of a long note takes every type but its own, which
/// adds a point to it instead. A ground note without an AIR takes an AIR, AIR-HOLD or
/// AIR-SLIDE, an AIR takes an AIR-HOLD or AIR-SLIDE, and no other note takes anything.
pub fn applies(note_type: NoteType, chart: &Chart, hit: Option<&Hit>, in_field: bool) -> bool {
    if !in_field && !matches!(hit, Some(Hit::SideBody(_))) {
        return false;
    }
    let Some(hit) = hit else { return true };
    let Some(note) = hit_note(hit).and_then(|path| path.get(&chart.notes)) else {
        return false;
    };
    if matches!(hit, Hit::Body(_)) {
        let same_body = note_type.body() == Some(note.kind)
            || (note_type.body() == Some(NoteKind::AirCrush) && note.kind == NoteKind::AirString);
        return !same_body;
    }
    if note
        .children
        .iter()
        .any(|child| child.kind == NoteKind::Air)
    {
        return false;
    }
    let long = note_type.air_long().is_some();
    if is_ground(note) {
        note_type.is_air() || long
    } else {
        note.kind == NoteKind::Air && long
    }
}

/// Creates the note of a Pen click and returns where it is (`FUN_1400a5da0`).
///
/// `lane` is the lane under the pointer and `tick` the snapped tick; the note is centered on
/// the pointer. An AIR-HOLD or AIR-SLIDE goes onto the AIR of the note under the pointer,
/// which is created if the note has none and always turned upward. For a long note the path
/// names its end.
///
/// Returns `None` when the note cannot be created; an AIR created or turned on the way stays.
pub fn place(
    chart: &mut Chart,
    pen: &Pen,
    hit: Option<&Hit>,
    lane: f32,
    tick: i32,
) -> Option<NotePath> {
    let parent = hit.and_then(hit_note);
    if let Some(kind) = pen.note_type.air_long() {
        let Some(parent) = parent else {
            return insert::insert(chart, &air_long_note(chart, pen, kind, lane, tick), None);
        };
        let under = parent.get(&chart.notes)?;
        let air = if under.kind == NoteKind::Air {
            parent.clone()
        } else if let Some(index) = under
            .children
            .iter()
            .position(|child| child.kind == NoteKind::Air)
        {
            parent.child(index)
        } else {
            insert::insert(chart, &carried_air(pen), Some(parent))?
        };
        air.get_mut(&mut chart.notes)?.direction = Direction::Up;
        return insert::insert(
            chart,
            &air_long_note(chart, pen, kind, lane, tick),
            Some(&air),
        );
    }
    let note = pen_note(chart, pen, lane, tick)?;
    insert::insert(chart, &note, parent)
}

/// What a Pen click with `hit` under the pointer would create, without changing `chart`.
///
/// This is [`place`] dry: the same note at the same lanes and tick, so the ghost under the
/// pointer shows exactly what a click leaves. An AIR-HOLD or AIR-SLIDE shows as its begin on
/// the AIR it would hang from. `None` when [`place`] would create nothing.
#[must_use]
pub fn preview(
    chart: &Chart,
    pen: &Pen,
    hit: Option<&Hit>,
    lane: f32,
    tick: i32,
) -> Option<GhostNote> {
    let parent = hit.and_then(hit_note);
    if let Some(kind) = pen.note_type.air_long() {
        let new = air_long_note(chart, pen, kind, lane, tick);
        let fit = if let Some(parent) = parent {
            let under = parent.get(&chart.notes)?;
            let air = if under.kind == NoteKind::Air {
                Some(parent.clone())
            } else {
                under
                    .children
                    .iter()
                    .position(|child| child.kind == NoteKind::Air)
                    .map(|index| parent.child(index))
            };
            match &air {
                Some(air) => insert::footprint(chart, &new, Some(air))?,
                // The AIR the click creates first sits on `parent` and has no long note yet.
                None => insert::footprint(chart, &carried_air(pen), Some(parent))?,
            }
        } else {
            insert::footprint(chart, &new, None)?
        };
        return Some(GhostNote {
            kind,
            direction: Direction::None,
            x: fit.x,
            width: fit.width,
            tick: fit.tick.0,
        });
    }
    let new = pen_note(chart, pen, lane, tick)?;
    let fit = insert::footprint(chart, &new, parent)?;
    Some(GhostNote {
        kind: new.kind,
        direction: new.direction,
        x: fit.x,
        width: fit.width,
        tick: fit.tick.0,
    })
}

/// Leftmost lane of a note of the Pen's width centered on `lane`, kept in the field.
fn left_lane(chart: &Chart, pen: &Pen, lane: f32) -> i32 {
    let (min, max) = if chart.metadata.extended_field {
        (-FIELD_LANES, 2 * FIELD_LANES)
    } else {
        (0, FIELD_LANES)
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "lanes and widths are small numbers"
    )]
    let x = (lane - pen.width as f32 * 0.5).round() as i32;
    x.clamp(min, max - 1)
}

/// The note a Pen click creates centered on `lane` at `tick`, for every type that stands on
/// its own or on a ground note; `None` for a type with no such note.
fn pen_note(chart: &Chart, pen: &Pen, lane: f32, tick: i32) -> Option<NewNote> {
    let new = |kind, long_attribute, direction, crush_interval| NewNote {
        kind,
        long_attribute,
        direction,
        x: left_lane(chart, pen, lane),
        width: pen.width,
        tick: Tick(tick),
        timeline: pen.timeline,
        length: pen.snap,
        crush_interval,
        height: insert::DEFAULT_HEIGHT,
    };
    Some(match pen.note_type {
        NoteType::Tap => new(NoteKind::Tap, LongAttribute::None, Direction::None, 0),
        NoteType::ExTap => new(NoteKind::ExTap, LongAttribute::None, Direction::Up, 0),
        NoteType::Flick => new(NoteKind::Flick, LongAttribute::None, Direction::Auto, 0),
        NoteType::Damage => new(NoteKind::Damage, LongAttribute::None, Direction::None, 0),
        NoteType::Click => new(NoteKind::Click, LongAttribute::None, Direction::None, 0),
        NoteType::Slide | NoteType::SlideStep => {
            new(NoteKind::Slide, LongAttribute::Begin, Direction::None, 0)
        }
        NoteType::Hold => new(NoteKind::Hold, LongAttribute::Begin, Direction::None, 0),
        NoteType::AirCrush => new(
            NoteKind::AirCrush,
            LongAttribute::Begin,
            Direction::None,
            pen.snap,
        ),
        NoteType::AirCrushControl => new(NoteKind::AirCrush, LongAttribute::Begin, Direction::None, 0),
        air => new(NoteKind::Air, LongAttribute::None, air.air_direction()?, 0),
    })
}

/// The begin of the AIR-HOLD or AIR-SLIDE of `kind` a Pen click hangs from an AIR.
fn air_long_note(chart: &Chart, pen: &Pen, kind: NoteKind, lane: f32, tick: i32) -> NewNote {
    NewNote {
        kind,
        long_attribute: LongAttribute::Begin,
        direction: Direction::None,
        x: left_lane(chart, pen, lane),
        width: pen.width,
        tick: Tick(tick),
        timeline: pen.timeline,
        length: pen.snap,
        crush_interval: 0,
        height: insert::DEFAULT_HEIGHT,
    }
}

/// The upward AIR a Pen click creates under an AIR-HOLD or AIR-SLIDE; it takes its place from
/// the note it sits on.
fn carried_air(pen: &Pen) -> NewNote {
    NewNote {
        kind: NoteKind::Air,
        long_attribute: LongAttribute::None,
        direction: Direction::Up,
        x: 0,
        width: 0,
        tick: Tick(0),
        timeline: pen.timeline,
        length: 0,
        crush_interval: 0,
        height: insert::DEFAULT_HEIGHT,
    }
}

/// Adds a point to the long note that begins at `begin` and returns where it is (`FUN_1400a66b0`).
///
/// This is the click of the Pen tool on the body of a long note of the chosen type. A SLIDE
/// or AIR-SLIDE gets a step or a control point depending on the type, and with `curve` (Shift
/// held) the control point is a curve control point; an AIR-HOLD gets a step and an AIR-CRUSH
/// a control point. The point is centered on `lane` at the snapped `tick` and takes its width
/// and height from the last point at or before `tick`.
///
/// Returns `None` for any other type, and when `tick` is not strictly inside the long note,
/// another point is on it, or the long note is of another kind than the type.
pub fn add_point(
    chart: &mut Chart,
    pen: &Pen,
    begin: &NotePath,
    curve: bool,
    lane: f32,
    tick: i32,
) -> Option<NotePath> {
    let control = if curve {
        LongAttribute::CurveControl
    } else {
        LongAttribute::Control
    };
    let long = begin.get(&chart.notes)?;
    let (kind, long_attribute) = match pen.note_type {
        NoteType::Slide => (NoteKind::Slide, control),
        NoteType::SlideStep => (NoteKind::Slide, LongAttribute::Step),
        NoteType::AirHold => (NoteKind::AirHold, LongAttribute::Step),
        NoteType::AirSlide => (NoteKind::AirSlide, LongAttribute::Step),
        NoteType::AirSlideControl => (NoteKind::AirSlide, control),
        NoteType::AirCrush | NoteType::AirCrushControl => {
            let kind = if long.kind == NoteKind::AirString {
                NoteKind::AirString
            } else {
                NoteKind::AirCrush
            };
            (kind, LongAttribute::Control)
        }
        _ => return None,
    };
    let before = long
        .children
        .iter()
        .take_while(|point| point.tick.0 <= tick)
        .last()
        .unwrap_or(long);
    let (width, height) = (before.width, before.height);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "lanes and widths are small numbers"
    )]
    let x = (lane - width as f32 * 0.5).round() as i32;
    let point = NewNote {
        kind,
        long_attribute,
        direction: Direction::None,
        x,
        width,
        tick: Tick(tick),
        timeline: pen.timeline,
        length: pen.snap,
        crush_interval: 0,
        height,
    };
    insert::insert(chart, &point, Some(begin))
}

/// Adds a point to the AIR-SLIDE or AIR-CRUSH that begins at `begin` (`FUN_1400a70f0`).
///
/// This is the click of the Pen tool on the line of the long note in the side view. An
/// AIR-SLIDE gets a step or a control point depending on the type, an AIR-CRUSH a control
/// point. The point lies at the snapped `tick` on the straight line between the points before
/// and after it: its lanes, width and height are interpolated and rounded.
///
/// Returns `None` for any other type, and when the point cannot be created there.
pub fn add_side_point(
    chart: &mut Chart,
    pen: &Pen,
    begin: &NotePath,
    tick: i32,
) -> Option<NotePath> {
    let long = begin.get(&chart.notes)?;
    let (kind, long_attribute) = match pen.note_type {
        NoteType::AirSlide => (NoteKind::AirSlide, LongAttribute::Step),
        NoteType::AirSlideControl => (NoteKind::AirSlide, LongAttribute::Control),
        NoteType::AirCrush | NoteType::AirCrushControl => {
            let kind = if long.kind == NoteKind::AirString {
                NoteKind::AirString
            } else {
                NoteKind::AirCrush
            };
            (kind, LongAttribute::Control)
        }
        _ => return None,
    };
    // After the last point there is no line, and the point takes after the begin.
    let mut shape = (long.x, long.width, long.height);
    let mut before = long;
    for after in &long.children {
        if tick < after.tick.0 {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Margrete divides the ticks in single precision"
            )]
            let t =
                f64::from((tick - before.tick.0) as f32 / (after.tick.0 - before.tick.0) as f32);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "lanes and heights are small numbers"
            )]
            let between = |from: i32, to: i32| {
                ((1.0 - t) * f64::from(from) + f64::from(to) * t).round() as i32
            };
            shape = (
                between(before.x, after.x),
                between(before.width, after.width),
                between(before.height, after.height),
            );
            break;
        }
        before = after;
    }
    let point = NewNote {
        kind,
        long_attribute,
        direction: Direction::None,
        x: shape.0,
        width: shape.1,
        tick: Tick(tick),
        timeline: pen.timeline,
        length: pen.snap,
        crush_interval: 0,
        height: shape.2,
    };
    insert::insert(chart, &point, Some(begin))
}

/// How a drag with the Pen tool holds a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grip {
    /// By its left edge: the right edge stays and the width follows the pointer.
    Left,
    /// By its right edge: the left edge stays and the width follows the pointer.
    Right,
    /// By its body; the pointer was pressed this many pixels right of and below the top left
    /// corner of the note.
    Body((i32, i32)),
    /// An AIR, which turns toward the pointer; the pointer was pressed at this horizontal pixel.
    Air(i32),
    /// By its marker in the side view; the pointer was pressed this many pixels right of the
    /// left edge of the marker and below its center.
    Side((i32, i32)),
    /// An AIR-CRUSH by its body with Shift, which sets how often it is judged.
    Interval,
    /// An AIR-SLIDE or AIR-CRUSH node with Alt (port only): its height follows the pointer up
    /// and down from the press at `from`, `(y, height)`, a unit a pixel, snapped to
    /// [`HEIGHT_SNAP`] unless `free` (Shift held at the press).
    Height {
        /// Row of the press and the height then.
        from: (i32, i32),
        /// Whether the height is left unsnapped.
        free: bool,
    },
}

impl Grip {
    /// The grip on a point just added in the side view, which follows the pointer itself.
    pub const SIDE_POINT: Self = Self::Side((0, 0));
}

/// How a press of the Pen tool at pixel `(x, y)` on `hit` holds the note there.
///
/// ResizeNote (`FUN_1400a6a30`, `FUN_1400a6b50`) takes the outer quarters of a TAP, ExTAP,
/// FLICK, DAMAGE, SLIDE, AIR-SLIDE or AIR-CRUSH note and of the begin of a HOLD; MoveNote
/// (`FUN_1400a5530`) takes the rest. Returns `None` when `hit` is no note or the note cannot
/// be dragged.
pub fn grip(
    chart: &Chart,
    layout: &Layout,
    hit: Option<&Hit>,
    x: i32,
    y: i32,
) -> Option<(NotePath, Grip)> {
    let Some(Hit::Note(path)) = hit else {
        return None;
    };
    let note = path.get(&chart.notes)?;
    let standalone = path.0.len() == 1;
    let sizable = matches!(
        note.kind,
        NoteKind::Tap
            | NoteKind::ExTap
            | NoteKind::Flick
            | NoteKind::Damage
            | NoteKind::Slide
            | NoteKind::AirSlide
            | NoteKind::AirCrush
            | NoteKind::AirString
            | NoteKind::HeavenHold
    ) || (note.kind == NoteKind::Hold && note.long_attribute == LongAttribute::Begin)
        || (standalone && matches!(note.kind, NoteKind::Air | NoteKind::AirHold));
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixels and lanes are far below the 2^24 limit of f32"
    )]
    let across = {
        let lane = (x - layout.lanes.0) as f32 / (layout.lanes.1 - layout.lanes.0) as f32
            * FIELD_LANES as f32;
        (lane - note.x as f32) / note.width as f32
    };
    let grip = if sizable && across <= EDGE {
        Grip::Left
    } else if sizable && across >= 1.0 - EDGE {
        Grip::Right
    } else {
        hold(chart, layout, path, x, y)?
    };
    Some((path.clone(), grip))
}

/// Cursor over a note that InsertNote, InsertLongChild or MoveNote would drag (`FUN_1400a5a50`).
///
/// A later point of a HOLD, an AIR-HOLD and a CLICK only move in time, so they show the up-down
/// arrow; every other note shows the four-way arrow.
pub fn move_cursor(note: &Note) -> ViewCursor {
    let later_hold = note.kind == NoteKind::Hold && note.long_attribute != LongAttribute::Begin;
    if later_hold || matches!(note.kind, NoteKind::AirHold | NoteKind::Click) {
        ViewCursor::SizeNs
    } else {
        ViewCursor::SizeAll
    }
}

/// Cursor over a side-view marker that MoveNoteSideView would drag (`FUN_1400a6fb0`).
///
/// The begin of an AIR-HOLD or AIR-SLIDE shows the left-right arrow, another AIR-HOLD point the
/// up-down arrow and every other marker the four-way arrow.
pub fn side_cursor(note: &Note) -> ViewCursor {
    match (note.kind, note.long_attribute) {
        (NoteKind::AirHold | NoteKind::AirSlide, LongAttribute::Begin) => ViewCursor::SizeWe,
        (NoteKind::AirHold, _) => ViewCursor::SizeNs,
        _ => ViewCursor::SizeAll,
    }
}

/// How a drag moves the note at `path` when the pointer is at pixel `(x, y)` (`FUN_1400a5550`).
///
/// This is also how the note a click just created is held. Returns `None` for an AIR that an
/// AIR-HOLD or AIR-SLIDE starts from, which stays as it is.
pub fn hold(chart: &Chart, layout: &Layout, path: &NotePath, x: i32, y: i32) -> Option<Grip> {
    let note = path.get(&chart.notes)?;
    if note.kind == NoteKind::Air {
        let starts_long = |child: &Note| {
            matches!(child.kind, NoteKind::AirHold | NoteKind::AirSlide)
                && child.long_attribute == LongAttribute::Begin
        };
        return (!note.children.iter().any(starts_long)).then_some(Grip::Air(x));
    }
    let (left, top) = corner(chart, layout, path)?;
    Some(Grip::Body((x - left, y - top)))
}

/// How a press at pixel `(x, y)` holds the side-view marker of the note at `path`
/// (`FUN_1400a6e20`, MoveNoteSideView).
///
/// Returns `None` when `path` names no note or the view has no side view.
pub fn side_hold(chart: &Chart, layout: &Layout, path: &NotePath, x: i32, y: i32) -> Option<Grip> {
    let note = path.get(&chart.notes)?;
    let center = layout.side_x(f64::from(note.height) / f64::from(MAX_AIR_HEIGHT))?;
    Some(Grip::Side((
        x - (center - MARKER_REACH),
        y - layout.y(note.tick.0),
    )))
}

/// Top left pixel of the rectangle of the note at `path`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the rectangle is made of whole pixels"
)]
fn corner(chart: &Chart, layout: &Layout, path: &NotePath) -> Option<(i32, i32)> {
    let (left, top, ..) = object_rectangle(chart, layout, &Object::Note(path.clone()), Drag::default())?;
    Some((left as i32, top as i32))
}

/// What a step of a drag did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dragged {
    /// Where the dragged note is now; a point of a long note may pass its neighbors.
    pub path: NotePath,
    /// The width a resize asked for, which the next created note takes over.
    pub width: Option<i32>,
}

/// Continues a drag of the note at `path` with the pointer at pixel `(x, y)`.
///
/// - [`Grip::Left`] and [`Grip::Right`] (`FUN_1400a6b70`) put the edge held on the lane under
///   the pointer, with a width of 1 to 16 lanes.
/// - [`Grip::Body`] (`FUN_1400a5770`) puts the top left corner of the note where it was
///   under the pointer at the press: on the lane and the tick, snapped to `snap`, found there.
/// - [`Grip::Air`] turns the AIR toward the pointer once it is more than 16 pixels left or
///   right of the press or above or below the top of the note. Each sixth of the circle is
///   one direction: up right, up, up left, down left, down, down right.
///
/// - [`Grip::Side`] (`FUN_1400a6f00`) gives the note the height and the snapped tick found
///   where the marker was under the pointer at the press.
///
/// - [`Grip::Interval`] (`FUN_1400a75a0`, MoveAirCrushInterval) makes the AIR-CRUSH judged
///   every as many ticks as the snapped pointer is past its begin, never fewer than 0.
///
/// - [`Grip::Height`] sets the height alone; the other points stay where they are.
///
/// The move itself is `adjust::move_note`, which drops what the note cannot do. The notes
/// below the dragged one follow it, except in the side view, where only those of an AIR-HOLD
/// do, and except below the begin of a SLIDE or AIR-CRUSH while `unlink_begins` is set (Edit
/// > Disable SLIDE-BEGIN Linking, `DAT_1404066da`).
#[expect(
    clippy::too_many_arguments,
    reason = "the pointer, the snap and the option Margrete reads from globals"
)]
pub fn drag(
    chart: &mut Chart,
    layout: &Layout,
    path: &NotePath,
    grip: Grip,
    snap: i32,
    unlink_begins: bool,
    x: i32,
    y: i32,
) -> Option<Dragged> {
    let note = path.get(&chart.notes)?;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the lane is inside the field"
    )]
    let lane_at = |x: i32| layout.lane_at(x).floor() as i32;
    let mut linked = !(unlink_begins
        && matches!(note.kind, NoteKind::Slide | NoteKind::AirCrush)
        && note.long_attribute == LongAttribute::Begin);
    let (target, width) = match grip {
        Grip::Left | Grip::Right => {
            let right = note.x + note.width;
            let width = if grip == Grip::Left {
                right - lane_at(x)
            } else {
                lane_at(x) - note.x + 1
            }
            .clamp(1, FIELD_LANES);
            if width == note.width {
                return Some(Dragged {
                    path: path.clone(),
                    width: None,
                });
            }
            let x = (grip == Grip::Left).then_some(right - width);
            (
                Target {
                    x,
                    width: Some(width),
                    ..Target::default()
                },
                Some(width),
            )
        }
        Grip::Body((right, below)) => {
            let tick = chart
                .events
                .snap_tick(Tick(layout.tick_at(y - below)), snap)
                .0;
            (
                Target {
                    x: Some(lane_at(x - right)),
                    tick: Some(tick),
                    ..Target::default()
                },
                None,
            )
        }
        Grip::Side((right, below)) => {
            let tick = chart
                .events
                .snap_tick(Tick(layout.tick_at(y - below)), snap)
                .0;
            linked = note.kind == NoteKind::AirHold;
            (
                Target {
                    tick: Some(tick),
                    height: Some(layout.height_at(x - right)?),
                    ..Target::default()
                },
                None,
            )
        }
        Grip::Height {
            from: (row, height),
            free,
        } => {
            if y == row {
                return Some(Dragged {
                    path: path.clone(),
                    width: None,
                });
            }
            let raw = (height + row - y).clamp(0, MAX_AIR_HEIGHT);
            linked = false;
            (
                Target {
                    height: Some(if free {
                        raw
                    } else {
                        crate::front_view::snap_height(raw, HEIGHT_SNAP)
                    }),
                    ..Target::default()
                },
                None,
            )
        }
        Grip::Interval => {
            let tick = chart.events.snap_tick(Tick(layout.tick_at(y)), snap).0;
            let note = path.get_mut(&mut chart.notes)?;
            note.crush_interval = (tick - note.tick.0).max(0);
            return Some(Dragged {
                path: path.clone(),
                width: None,
            });
        }
        Grip::Air(start) => {
            let (across, up) = (x - start, corner(chart, layout, path)?.1 - y);
            if across.abs() > TURN_REACH || up.abs() > TURN_REACH {
                let angle = f64::from(up).atan2(f64::from(across));
                path.get_mut(&mut chart.notes)?.direction = if angle >= 0.0 {
                    if angle < FRAC_PI_3 {
                        Direction::UpRight
                    } else if angle <= 2.0 * FRAC_PI_3 {
                        Direction::Up
                    } else {
                        Direction::UpLeft
                    }
                } else if angle <= -2.0 * FRAC_PI_3 {
                    Direction::DownLeft
                } else if angle <= -FRAC_PI_3 {
                    Direction::Down
                } else {
                    Direction::DownRight
                };
            }
            return Some(Dragged {
                path: path.clone(),
                width: None,
            });
        }
    };
    Some(Dragged {
        path: adjust::move_note(chart, path, target, linked)?,
        width,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::ViewState;

    fn pen(note_type: NoteType) -> Pen {
        Pen {
            note_type,
            width: DEFAULT_WIDTH,
            snap: 240,
            timeline: 0,
        }
    }

    fn chart() -> Chart {
        let mut chart = Chart::new_default();
        chart
            .notes
            .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 6, 4));
        let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 0, 4);
        slide
            .children
            .push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(960), 0, 4));
        chart.notes.push(slide);
        chart
    }

    /// Every note in `notes` and their children, as kind, role, lanes and tick.
    fn flat(notes: &[Note], out: &mut Vec<(NoteKind, LongAttribute, i32, i32, i32)>) {
        for note in notes {
            out.push((note.kind, note.long_attribute, note.x, note.width, note.tick.0));
            flat(&note.children, out);
        }
    }

    #[test]
    fn preview_is_exactly_what_place_creates() {
        let types = [
            NoteType::Tap,
            NoteType::ExTap,
            NoteType::Flick,
            NoteType::Slide,
            NoteType::SlideStep,
            NoteType::Hold,
            NoteType::AirUp,
            NoteType::AirDownRight,
            NoteType::AirHold,
            NoteType::AirSlide,
            NoteType::AirSlideControl,
            NoteType::AirCrush,
            NoteType::AirCrushControl,
            NoteType::Damage,
            NoteType::Click,
        ];
        let hits = [
            None,
            Some(Hit::Note(NotePath::root(0))),
            Some(Hit::Body(NotePath::root(1))),
        ];
        for extended in [false, true] {
            for note_type in types {
                for width in [1, 3, 4, 16] {
                    for lane in [-20.0, -0.4, 0.2, 5.6, 8.0, 14.5, 15.9, 40.0] {
                        for hit in &hits {
                            let mut chart = chart();
                            chart.metadata.extended_field = extended;
                            let pen = Pen {
                                width,
                                ..pen(note_type)
                            };
                            let shown = preview(&chart, &pen, hit.as_ref(), lane, 720);
                            let mut before = Vec::new();
                            flat(&chart.notes, &mut before);
                            let placed = place(&mut chart, &pen, hit.as_ref(), lane, 720);
                            let mut after = Vec::new();
                            flat(&chart.notes, &mut after);
                            let case = format!(
                                "{note_type:?} width {width} lane {lane} {hit:?} extended {extended}"
                            );
                            assert_eq!(shown.is_some(), placed.is_some(), "{case}");
                            let Some(shown) = shown else { continue };
                            let created = after.iter().any(|&(kind, long_attribute, x, width, tick)| {
                                !before.contains(&(kind, long_attribute, x, width, tick))
                                    && matches!(long_attribute, LongAttribute::None | LongAttribute::Begin)
                                    && (kind, x, width, tick)
                                        == (shown.kind, shown.x, shown.width, shown.tick)
                            });
                            assert!(created, "{case}: preview {shown:?} not among {after:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn notes_that_only_move_in_time_show_the_up_down_arrow() {
        let note = |kind, long_attribute| Note::new(kind, long_attribute, Tick(0), 0, 4);
        assert_eq!(
            move_cursor(&note(NoteKind::Tap, LongAttribute::None)),
            ViewCursor::SizeAll
        );
        assert_eq!(
            move_cursor(&note(NoteKind::Hold, LongAttribute::Begin)),
            ViewCursor::SizeAll
        );
        assert_eq!(
            move_cursor(&note(NoteKind::Hold, LongAttribute::End)),
            ViewCursor::SizeNs
        );
        assert_eq!(
            move_cursor(&note(NoteKind::Slide, LongAttribute::End)),
            ViewCursor::SizeAll
        );
        assert_eq!(
            move_cursor(&note(NoteKind::AirHold, LongAttribute::Begin)),
            ViewCursor::SizeNs
        );
        assert_eq!(
            move_cursor(&note(NoteKind::Click, LongAttribute::None)),
            ViewCursor::SizeNs
        );

        assert_eq!(
            side_cursor(&note(NoteKind::AirHold, LongAttribute::Begin)),
            ViewCursor::SizeWe
        );
        assert_eq!(
            side_cursor(&note(NoteKind::AirSlide, LongAttribute::Begin)),
            ViewCursor::SizeWe
        );
        assert_eq!(
            side_cursor(&note(NoteKind::AirHold, LongAttribute::End)),
            ViewCursor::SizeNs
        );
        assert_eq!(
            side_cursor(&note(NoteKind::AirSlide, LongAttribute::Control)),
            ViewCursor::SizeAll
        );
    }

    #[test]
    fn tab_wheel_steps_through_the_toolbar_order_and_wraps() {
        assert_eq!(NoteType::Tap.stepped(false), NoteType::ExTap);
        assert_eq!(NoteType::Slide.stepped(false), NoteType::SlideStep);
        assert_eq!(NoteType::Damage.stepped(false), NoteType::Click);
        assert_eq!(NoteType::Click.stepped(false), NoteType::Tap);
        assert_eq!(NoteType::Tap.stepped(true), NoteType::Click);
        assert_eq!(NoteType::Hold.stepped(true), NoteType::SlideStep);
    }

    #[test]
    fn the_note_under_the_pointer_decides_what_a_click_creates() {
        let chart = chart();
        let tap = Hit::Note(NotePath::root(0));
        let begin = Hit::Note(NotePath::root(1));
        let end = Hit::Note(NotePath::root(1).child(0));
        let body = Hit::Body(NotePath::root(1));
        let on = |note_type, hit: &Hit| applies(note_type, &chart, Some(hit), true);

        assert!(applies(NoteType::Tap, &chart, None, true));
        assert!(!applies(NoteType::Tap, &chart, None, false));
        assert!(!on(NoteType::Tap, &tap));
        assert!(on(NoteType::AirDown, &tap) && on(NoteType::AirHold, &tap));
        assert!(on(NoteType::AirUp, &end) && on(NoteType::AirSlide, &end));
        assert!(!on(NoteType::AirUp, &begin) && !on(NoteType::AirHold, &begin));
        assert!(on(NoteType::Tap, &body) && on(NoteType::AirCrush, &body));
        assert!(!on(NoteType::Slide, &body) && !on(NoteType::SlideStep, &body));
        assert!(!on(NoteType::Tap, &Hit::Frame));
    }

    #[test]
    fn a_click_on_a_body_adds_a_point_shaped_like_the_one_before() {
        let mut chart = chart();
        let slide = NotePath::root(1);
        // A step two lanes wide at 480 is what later points take after.
        let mut step = Note::new(NoteKind::Slide, LongAttribute::Step, Tick(480), 8, 2);
        step.height = 30;
        chart.notes[1].children.insert(0, step);

        assert_eq!(
            add_point(&mut chart, &pen(NoteType::Slide), &slide, false, 5.4, 240),
            Some(slide.child(0))
        );
        assert_eq!(
            add_point(&mut chart, &pen(NoteType::Slide), &slide, true, 5.4, 720),
            Some(slide.child(2))
        );
        assert_eq!(
            add_point(
                &mut chart,
                &pen(NoteType::SlideStep),
                &slide,
                false,
                5.4,
                480
            ),
            None
        );
        assert_eq!(
            add_point(
                &mut chart,
                &pen(NoteType::SlideStep),
                &slide,
                false,
                5.4,
                960
            ),
            None
        );
        assert_eq!(
            add_point(
                &mut chart,
                &pen(NoteType::AirSlide),
                &slide,
                false,
                5.4,
                600
            ),
            None
        );
        assert_eq!(
            add_point(&mut chart, &pen(NoteType::Tap), &slide, false, 5.4, 600),
            None
        );

        let points: Vec<_> = chart.notes[1]
            .children
            .iter()
            .map(|p| (p.long_attribute, p.tick.0, p.x, p.width, p.height))
            .collect();
        assert_eq!(
            points,
            [
                (LongAttribute::Control, 240, 3, 4, 0),
                (LongAttribute::Step, 480, 8, 2, 30),
                (LongAttribute::CurveControl, 720, 4, 2, 30),
                (LongAttribute::End, 960, 0, 4, 0),
            ]
        );
    }

    #[test]
    fn a_click_centers_the_note_on_the_pointer_inside_the_field() {
        let mut chart = Chart::new_default();
        // 7.6 - 2 rounds to 6; the right edge keeps the whole note inside the 16 lanes.
        assert_eq!(
            place(&mut chart, &pen(NoteType::Tap), None, 7.6, 480),
            Some(NotePath::root(0))
        );
        assert_eq!(
            place(&mut chart, &pen(NoteType::ExTap), None, 15.9, 0),
            Some(NotePath::root(1))
        );
        assert_eq!(
            place(&mut chart, &pen(NoteType::AirCrush), None, 0.2, 0),
            Some(NotePath::root(2).child(0))
        );
        let placed: Vec<(i32, i32)> = chart
            .notes
            .iter()
            .map(|note| (note.x, note.crush_interval))
            .collect();
        assert_eq!(placed, [(6, 0), (12, 0), (0, 240)]);
        assert_eq!(chart.notes[1].direction, Direction::Up);
        // Standalone AIR (`NONE`-parent floating AIR gimmick) can be placed in empty space.
        assert_eq!(
            place(&mut chart, &pen(NoteType::AirUp), None, 4.0, 0),
            Some(NotePath::root(3))
        );
        assert_eq!(chart.notes[3].kind, NoteKind::Air);
        assert_eq!(chart.notes[3].direction, Direction::Up);
    }

    #[test]
    fn an_air_hold_brings_its_air_and_turns_it_up() {
        let mut chart = chart();
        let tap = Hit::Note(NotePath::root(0));
        assert_eq!(
            place(&mut chart, &pen(NoteType::AirDown), Some(&tap), 0.0, 0),
            Some(NotePath::root(0).child(0))
        );

        let end = place(&mut chart, &pen(NoteType::AirHold), Some(&tap), 0.0, 0);
        assert_eq!(end, Some(NotePath::root(0).child(0).child(0).child(0)));
        let air = &chart.notes[0].children[0];
        assert_eq!(
            (air.direction, air.x, air.tick),
            (Direction::Up, 6, Tick(480))
        );
        assert_eq!(
            (air.children[0].kind, air.children[0].children[0].tick),
            (NoteKind::AirHold, Tick(720))
        );

        // On the end of the SLIDE the AIR is created along the way.
        let slide_end = Hit::Note(NotePath::root(1).child(0));
        assert!(
            place(
                &mut chart,
                &pen(NoteType::AirSlide),
                Some(&slide_end),
                0.0,
                0
            )
            .is_some()
        );
        assert_eq!(
            chart.notes[1].children[0].children[0].children[0].kind,
            NoteKind::AirSlide
        );
        // Standalone AIR-HOLD (`NONE`-parent floating AIR-HOLD gimmick) can be placed in empty space.
        assert_eq!(
            place(&mut chart, &pen(NoteType::AirHold), None, 4.0, 0),
            Some(NotePath::root(2).child(0))
        );
        assert_eq!(chart.notes[2].kind, NoteKind::AirHold);
    }

    fn layout() -> Layout {
        Layout::new(ViewState {
            width: 1000,
            height: 600,
            zoom: 0,
            scroll: 0,
            extended_field: false,
        })
    }

    /// Pixel in the middle of `lane` at the row of `tick`.
    fn pixel(layout: &Layout, lane: f64, tick: i32) -> (i32, i32) {
        (layout.x(lane / 16.0) as i32, layout.y(tick))
    }

    #[test]
    fn the_outer_quarters_of_a_note_resize_it() {
        let (chart, layout) = (chart(), layout());
        let tap = Hit::Note(NotePath::root(0));
        let at = |lane: f64| {
            let (x, y) = pixel(&layout, lane, 480);
            grip(&chart, &layout, Some(&tap), x, y).map(|(_, grip)| grip)
        };
        assert_eq!(at(6.5), Some(Grip::Left));
        assert_eq!(at(9.5), Some(Grip::Right));
        assert!(matches!(at(8.0), Some(Grip::Body(_))));
        // The end of a SLIDE resizes, a body or empty space holds nothing.
        let (x, y) = pixel(&layout, 0.5, 960);
        let end = NotePath::root(1).child(0);
        assert_eq!(
            grip(&chart, &layout, Some(&Hit::Note(end.clone())), x, y),
            Some((end, Grip::Left))
        );
        assert_eq!(
            grip(&chart, &layout, Some(&Hit::Body(NotePath::root(1))), x, y),
            None
        );
        assert_eq!(grip(&chart, &layout, None, x, y), None);
    }

    #[test]
    fn a_drag_moves_a_note_by_where_it_was_held() {
        let (mut chart, layout) = (chart(), layout());
        let tap = NotePath::root(0);
        let (x, y) = pixel(&layout, 8.5, 480);
        let held = hold(&chart, &layout, &tap, x, y).unwrap();
        // Three lanes right and one snap step up.
        let (x, y) = pixel(&layout, 11.5, 720);
        assert_eq!(
            drag(&mut chart, &layout, &tap, held, 240, false, x, y),
            Some(Dragged {
                path: tap.clone(),
                width: None
            })
        );
        assert_eq!((chart.notes[0].x, chart.notes[0].tick), (9, Tick(720)));
        // Out of the field the note only follows in time.
        let (x, y) = pixel(&layout, 15.5, 960);
        drag(&mut chart, &layout, &tap, held, 240, false, x, y);
        assert_eq!((chart.notes[0].x, chart.notes[0].tick), (9, Tick(960)));
    }

    #[test]
    fn unlinked_begins_move_without_the_rest_of_their_slide() {
        let layout = layout();
        let begin = NotePath::root(1);
        let (x, y) = pixel(&layout, 3.5, 240);
        let moved = |unlink_begins| {
            let mut chart = chart();
            drag(
                &mut chart,
                &layout,
                &begin,
                Grip::Body((0, 0)),
                240,
                unlink_begins,
                x,
                y,
            )
            .unwrap();
            let slide = &chart.notes[1];
            (
                (slide.x, slide.tick.0),
                (slide.children[0].x, slide.children[0].tick.0),
            )
        };
        assert_eq!(moved(false), ((3, 240), (3, 1200)));
        assert_eq!(moved(true), ((3, 240), (0, 960)));
        // A note that is not the begin of a SLIDE or AIR-CRUSH is unaffected by the option.
        let mut chart = chart();
        let end = begin.child(0);
        drag(
            &mut chart,
            &layout,
            &end,
            Grip::Body((0, 0)),
            240,
            true,
            x,
            pixel(&layout, 0.0, 1200).1,
        )
        .unwrap();
        assert_eq!(
            (
                chart.notes[1].children[0].x,
                chart.notes[1].children[0].tick.0
            ),
            (3, 1200)
        );
    }

    #[test]
    fn a_drag_by_an_edge_sets_the_width() {
        let (mut chart, layout) = (chart(), layout());
        let tap = NotePath::root(0);
        let at = |lane: f64| pixel(&layout, lane, 480).0;
        let wider = drag(
            &mut chart,
            &layout,
            &tap,
            Grip::Right,
            240,
            false,
            at(11.5),
            0,
        )
        .unwrap();
        assert_eq!(
            (wider.width, chart.notes[0].x, chart.notes[0].width),
            (Some(6), 6, 6)
        );
        let narrower = drag(
            &mut chart,
            &layout,
            &tap,
            Grip::Left,
            240,
            false,
            at(9.5),
            0,
        )
        .unwrap();
        assert_eq!(
            (narrower.width, chart.notes[0].x, chart.notes[0].width),
            (Some(3), 9, 3)
        );
        // The edge cannot pass the other one, and the same width again is no change.
        drag(
            &mut chart,
            &layout,
            &tap,
            Grip::Left,
            240,
            false,
            at(14.5),
            0,
        );
        assert_eq!((chart.notes[0].x, chart.notes[0].width), (11, 1));
        assert_eq!(
            drag(
                &mut chart,
                &layout,
                &tap,
                Grip::Left,
                240,
                false,
                at(15.5),
                0
            )
            .unwrap()
            .width,
            None
        );
    }

    #[test]
    fn an_air_turns_toward_the_pointer() {
        let (mut chart, layout) = (chart(), layout());
        let air = place(
            &mut chart,
            &pen(NoteType::AirUp),
            Some(&Hit::Note(NotePath::root(0))),
            0.0,
            0,
        )
        .unwrap();
        let (x, y) = pixel(&layout, 8.0, 480);
        assert_eq!(hold(&chart, &layout, &air, x, y), Some(Grip::Air(x)));
        let mut turn = |across: i32, up: i32| {
            drag(
                &mut chart,
                &layout,
                &air,
                Grip::Air(x),
                240,
                false,
                x + across,
                y - up,
            );
            air.get(&chart.notes).unwrap().direction
        };
        assert_eq!(turn(10, 10), Direction::Up);
        assert_eq!(turn(40, 10), Direction::UpRight);
        assert_eq!(turn(-40, 10), Direction::UpLeft);
        assert_eq!(turn(-40, -30), Direction::DownLeft);
        assert_eq!(turn(0, -40), Direction::Down);
        assert_eq!(turn(40, -30), Direction::DownRight);
        assert_eq!(turn(0, 40), Direction::Up);
        // An AIR that an AIR-HOLD starts from is not held.
        place(
            &mut chart,
            &pen(NoteType::AirHold),
            Some(&Hit::Note(NotePath::root(0))),
            0.0,
            0,
        )
        .unwrap();
        assert_eq!(hold(&chart, &layout, &air, x, y), None);
    }

    /// The chart with an AIR-SLIDE from lane 0, four wide, height 80 at tick 0 to lane 8, two
    /// wide, height 200 at tick 960.
    fn air_slide() -> (Chart, NotePath) {
        let mut chart = Chart::new_default();
        let mut begin = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(0), 0, 4);
        begin.height = 80;
        let mut end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(960), 8, 2);
        end.height = 200;
        begin.children.push(end);
        chart.notes.push(begin);
        (chart, NotePath::root(0))
    }

    #[test]
    fn a_click_in_the_side_view_adds_a_point_on_the_line() {
        let (mut chart, slide) = air_slide();
        assert_eq!(
            add_side_point(&mut chart, &pen(NoteType::AirSlide), &slide, 240),
            Some(slide.child(0))
        );
        assert_eq!(
            add_side_point(&mut chart, &pen(NoteType::AirSlideControl), &slide, 720),
            Some(slide.child(1))
        );
        assert_eq!(
            add_side_point(&mut chart, &pen(NoteType::AirHold), &slide, 480),
            None
        );
        assert_eq!(
            add_side_point(&mut chart, &pen(NoteType::Tap), &slide, 480),
            None
        );

        let points: Vec<_> = chart.notes[0]
            .children
            .iter()
            .map(|p| (p.long_attribute, p.tick.0, p.x, p.width, p.height))
            .collect();
        assert_eq!(
            points,
            [
                // A quarter of the way: 2 lanes, 3.5 wide rounded away from zero, 110 high.
                (LongAttribute::Step, 240, 2, 4, 110),
                // Two thirds of the way from the step at 240 to the end.
                (LongAttribute::Control, 720, 6, 3, 170),
                (LongAttribute::End, 960, 8, 2, 200),
            ]
        );
    }

    #[test]
    fn a_side_view_marker_follows_the_pointer_in_height_and_tick() {
        let (mut chart, slide) = air_slide();
        let layout = layout();
        let end = slide.child(0);
        let center = layout.side_x(200.0 / 360.0).unwrap();
        // Pressed two pixels right of the center and three below it.
        let held = side_hold(&chart, &layout, &end, center + 2, layout.y(960) + 3).unwrap();
        assert_eq!(held, Grip::Side((6, 3)));

        let x = layout.side_x(100.0 / 360.0).unwrap() + 2;
        let moved = drag(
            &mut chart,
            &layout,
            &end,
            held,
            240,
            false,
            x,
            layout.y(720) + 3,
        )
        .unwrap();
        let note = moved.path.get(&chart.notes).unwrap();
        assert_eq!((note.tick.0, note.height, note.x), (720, 100, 8));
        assert_eq!(chart.notes[0].height, 80);
    }

    #[test]
    fn a_shift_drag_on_an_air_crush_sets_how_often_it_is_judged() {
        let (mut chart, layout) = (Chart::new_default(), layout());
        place(&mut chart, &pen(NoteType::AirCrush), None, 4.0, 480).unwrap();
        let crush = NotePath::root(0);
        let at = |tick| layout.y(tick);

        drag(
            &mut chart,
            &layout,
            &crush,
            Grip::Interval,
            240,
            false,
            0,
            at(730),
        )
        .unwrap();
        assert_eq!(chart.notes[0].crush_interval, 240);
        // Below the begin the AIR-CRUSH is not judged at all.
        drag(
            &mut chart,
            &layout,
            &crush,
            Grip::Interval,
            240,
            false,
            0,
            at(100),
        )
        .unwrap();
        assert_eq!(chart.notes[0].crush_interval, 0);
    }
    #[test]
    fn an_alt_drag_sets_the_height_of_one_node() {
        let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(0), 0, 4);
        crush.height = 80;
        let mut end = Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(480), 0, 4);
        end.height = 80;
        crush.children.push(end);
        let mut chart = Chart {
            notes: vec![crush],
            ..Chart::new_default()
        };
        let (layout, head) = (layout(), NotePath::root(0));
        let grip = |free| Grip::Height {
            from: (300, 80),
            free,
        };
        drag(&mut chart, &layout, &head, grip(false), 240, false, 0, 300).unwrap();
        assert_eq!(chart.notes[0].height, 80, "no move, no change");
        drag(&mut chart, &layout, &head, grip(false), 240, false, 0, 270).unwrap();
        assert_eq!(
            (chart.notes[0].height, chart.notes[0].children[0].height),
            (120, 80),
            "110 snaps to 120; the end stays"
        );
        drag(&mut chart, &layout, &head, grip(true), 240, false, 0, 270).unwrap();
        assert_eq!(chart.notes[0].height, 110);
        drag(
            &mut chart,
            &layout,
            &head,
            grip(false),
            240,
            false,
            0,
            -1000,
        )
        .unwrap();
        assert_eq!(chart.notes[0].height, MAX_AIR_HEIGHT);
    }
}
