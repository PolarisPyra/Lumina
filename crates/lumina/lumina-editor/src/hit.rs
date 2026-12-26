//! Finds what is under the pointer in the chart view, ported from Margrete's `FUN_14000db10`.
//!
//! The tests run in a fixed order and the first one that succeeds wins, so what a click reaches
//! depends on that order as much as on the geometry. See `docs/rendering.md`, "Hit testing".

// Rust guideline compliant 2026-10-09

use std::rc::Rc;

use lumina_editing::{NotePath, Object, Selection};
use chunithm_fumen::model::{Chart, LongAttribute, MAX_AIR_HEIGHT, Note, NoteKind, PathPoint, slide_path};

use crate::curved_slide::{CurvedSlide, Handle};
use crate::layout::Layout;
use crate::timeline::{
    Drag, FrameHandle, NoteIndex, center_fraction, frame_handles, inner_width, selection_frame,
};

/// Pixels around the row of a note or node that still reach it (`4`).
const NODE_REACH: i32 = 4;
/// Pixels to either side of the center line of an AIR body that still reach it (`10`).
const BODY_REACH: i32 = 10;
/// Half the hit box around each handle on the selection frame (`6` px around the 8×8 visual square).
const HANDLE_REACH: i32 = 6;
/// Top and bottom of an AIR arrow above the row of its note (`0x2a` and `DAT_14039875c`).
const AIR_ARROW: (i32, i32) = (42, 6);
/// What the body of an AIR-HOLD and of an AIR-SLIDE end above the row of their begin by.
const AIR_BODY_GAP: i32 = 6;
/// Widest note; the notes are tested from the narrowest to the widest.
const MAX_WIDTH: i32 = 16;
/// Height of an event label, which sits above its row (`0x14`).
const LABEL_HEIGHT: i32 = 20;
/// Right edges of the BPM, scroll-speed and note-speed labels from the field (`0x32`, `100`, `0x96`).
const EVENT_REACH: (i32, i32, i32) = (50, 100, 150);
/// Left and right edge of a time signature label, left of the field (`0x56` and `0x20`).
const SIGNATURE_REACH: (i32, i32) = (86, 32);
/// Left and right edge of the reference image bar, right of the field (`10` and `0x14`).
const IMAGE_BAR: (i32, i32) = (10, 20);
/// Shortest reference image bar that has a middle part, in pixels (`0x28`).
const IMAGE_MIN_BODY: i32 = 40;
/// Fraction of a reference image bar, from the top, above which the top end is hit (`DAT_14039860c`).
const IMAGE_MIDDLE: f32 = 0.5;
/// Lanes of the field, for turning a lane into a fraction of it.
const LANES: f64 = 16.0;
/// Right edge of the field in lanes, the last one a CLICK is hit at.
const FIELD_RIGHT_LANE: f32 = 16.0;
/// Height units per path height unit, as `HEIGHT_SCALE` of the chart view.
const HEIGHT_UNITS: f64 = 16.0;
/// Notes this part of the view's ticks above and below it are tested too, and at least
/// [`MIN_QUERY_MARGIN`] ticks.
const QUERY_MARGIN_DIVISOR: i32 = 10;
const MIN_QUERY_MARGIN: i32 = 240;

/// Which AIR notes are tested first; Margrete derives it from the note type being placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Any note type but the ones below.
    Default,
    /// AIR-HOLD (`0x8026`).
    AirHold,
    /// AIR-SLIDE (`0x8027` and `0x8028`).
    AirSlide,
    /// AIR-CRUSH (`0x8029` and `0x802a`).
    AirCrush,
}

/// Which end of a reference image bar a hit is on (`FUN_14001b550`).
///
/// Margrete tells them apart by where the pointer is between the two rows: above the middle
/// (`DAT_14039860c`, `0.5`) is the top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageEnd {
    /// The end at the image's top edge, `tick + param`.
    Top,
    /// The end at the image's bottom edge, `tick`.
    Bottom,
}

/// What the pointer is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hit {
    /// Inside the frame around the selection (kind 6).
    Frame,
    /// The handle on the top edge of the selection frame (kind 7).
    FrameTop,
    /// The handle on the bottom edge of the selection frame (kind 8).
    FrameBottom,
    /// The handle on the left edge of the selection frame.
    FrameLeft,
    /// The handle on the right edge of the selection frame.
    FrameRight,
    /// The handle on the top-left corner of the selection frame.
    FrameTopLeft,
    /// The handle on the top-right corner of the selection frame.
    FrameTopRight,
    /// The handle on the bottom-left corner of the selection frame.
    FrameBottomLeft,
    /// The handle on the bottom-right corner of the selection frame.
    FrameBottomRight,
    /// A note or a node of a long note (kind 1).
    Note(NotePath),
    /// The body of the long note that begins at the path (kind 2).
    Body(NotePath),
    /// The side-view marker of an AIR node (kind 3).
    SideNode(NotePath),
    /// The side-view line of the AIR note that begins at the path (kind 4).
    SideBody(NotePath),
    /// The label of an event (kinds 10 to 13).
    Event(Object),
    /// The top or bottom end of a reference image bar, by index (kind 15).
    ImageEdge(usize, ImageEnd),
    /// The middle of a reference image bar, by index (kind 14).
    ImageBody(usize),
    /// A handle of the Curved SLIDE at `index` (kinds `0x16` to `0x1a`), with how far right of
    /// and below the handle's top left corner the pointer is.
    CurvedSlide {
        /// Index of the object.
        index: usize,
        /// The handle under the pointer.
        handle: Handle,
        /// Pixels from the handle's top left corner to the pointer.
        offset: (i32, i32),
    },
}

impl Hit {
    /// The object a Ctrl+click on this hit toggles (`FUN_1400a53d0`).
    #[must_use]
    pub fn object(&self) -> Option<Object> {
        match self {
            Self::Note(path) => Some(Object::Note(path.clone())),
            Self::Event(object) => Some(object.clone()),
            _ => None,
        }
    }

    /// The selection-frame resize handle named by this hit, if any.
    #[must_use]
    pub const fn frame_handle(&self) -> Option<FrameHandle> {
        match self {
            Self::FrameTop => Some(FrameHandle::Top),
            Self::FrameBottom => Some(FrameHandle::Bottom),
            Self::FrameLeft => Some(FrameHandle::Left),
            Self::FrameRight => Some(FrameHandle::Right),
            Self::FrameTopLeft => Some(FrameHandle::TopLeft),
            Self::FrameTopRight => Some(FrameHandle::TopRight),
            Self::FrameBottomLeft => Some(FrameHandle::BottomLeft),
            Self::FrameBottomRight => Some(FrameHandle::BottomRight),
            _ => None,
        }
    }
}

/// What a hit test looks at.
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    /// The chart in the view.
    pub chart: &'a Chart,
    /// Where the view shows it.
    pub layout: &'a Layout,
    /// Selected objects; their frame is tested before anything else.
    pub selection: &'a Selection,
    /// Scroll-speed timeline being edited; the changes of other timelines are out of reach.
    pub timeline: i32,
    /// Which AIR notes are tested first.
    pub group: Group,
    /// Whether the selection frame is left out, as it is while Ctrl is held.
    pub skip_frame: bool,
    /// Curved SLIDEs not committed yet; their handles are tested after the frame.
    pub curved_slides: &'a [CurvedSlide],
}

/// Finds what is at the pixel `(x, y)` of the view.
///
/// `shown` tells which note kinds are visible; hidden kinds are out of reach, except for the
/// body of a HOLD, which Margrete tests regardless.
#[cfg(test)]
#[must_use]
pub fn hit(scene: &Scene<'_>, shown: &dyn Fn(NoteKind) -> bool, x: i32, y: i32) -> Option<Hit> {
    hit_indexed(scene, None, shown, x, y)
}

/// Like [`hit`], using a prebuilt [`crate::timeline::NoteIndex`] to restrict note tests to the
/// visible tick range in $O(\log N + K)$.
#[must_use]
pub fn hit_indexed(
    scene: &Scene<'_>,
    note_index: Option<&crate::timeline::NoteIndex>,
    shown: &dyn Fn(NoteKind) -> bool,
    x: i32,
    y: i32,
) -> Option<Hit> {
    let pad = (scene.layout.span / QUERY_MARGIN_DIVISOR).max(MIN_QUERY_MARGIN);
    let visible: Vec<usize> = match note_index {
        Some(index) => index.query(
            scene.layout.bottom_tick.saturating_sub(pad),
            scene.layout.top_tick().saturating_add(pad),
        ),
        None => (0..scene.chart.notes.len()).collect(),
    };
    let probe = Probe {
        chart: scene.chart,
        note_index,
        layout: scene.layout,
        visible,
        x,
        y,
        lane: scene.layout.lane_at(x),
    };
    if !scene.skip_frame
        && let Some(found) = probe.frame(scene.selection)
    {
        return Some(found);
    }
    // The floating objects, in the order they were added (`FUN_1400a2020`).
    for (index, slide) in scene.curved_slides.iter().enumerate() {
        if let Some((handle, offset)) = slide.handle_at(scene.layout, x, y) {
            return Some(Hit::CurvedSlide {
                index,
                handle,
                offset,
            });
        }
    }
    let order = match scene.group {
        Group::Default => [
            Test::CrushNodes,
            Test::SlideNodes,
            Test::HoldNodes,
            Test::Short,
            Test::Long,
            Test::Air,
            Test::CrushBody,
            Test::SlideBody,
            Test::HoldBody,
        ],
        Group::AirHold => [
            Test::HoldNodes,
            Test::HoldBody,
            Test::CrushNodes,
            Test::SlideNodes,
            Test::Short,
            Test::Long,
            Test::Air,
            Test::CrushBody,
            Test::SlideBody,
        ],
        Group::AirSlide => [
            Test::SlideNodes,
            Test::SlideBody,
            Test::CrushNodes,
            Test::HoldNodes,
            Test::Short,
            Test::Long,
            Test::Air,
            Test::CrushBody,
            Test::HoldBody,
        ],
        Group::AirCrush => [
            Test::CrushNodes,
            Test::CrushBody,
            Test::SlideNodes,
            Test::HoldNodes,
            Test::Short,
            Test::Long,
            Test::Air,
            Test::SlideBody,
            Test::HoldBody,
        ],
    };
    order
        .into_iter()
        .find_map(|test| probe.run(test, shown))
        .or_else(|| probe.long_bodies(shown))
        .or_else(|| probe.events(scene.timeline))
}

/// One of the note tests whose order depends on the [`Group`].
#[derive(Clone, Copy)]
enum Test {
    /// Nodes of AIR-CRUSH notes (`FUN_14001ef70`).
    CrushNodes,
    /// Bodies of AIR-CRUSH notes (`FUN_14001ddd0`).
    CrushBody,
    /// Nodes of AIR-SLIDE notes (`FUN_14001e7c0`).
    SlideNodes,
    /// Bodies of AIR-SLIDE notes (`FUN_14001d7e0`).
    SlideBody,
    /// Nodes of AIR-HOLD notes (`FUN_14001e2d0`).
    HoldNodes,
    /// Bodies of AIR-HOLD notes (`FUN_14001d400`).
    HoldBody,
    /// Short notes and CLICK (`FUN_14001bcf0`).
    Short,
    /// Nodes of HOLD and SLIDE notes (`FUN_14001c8c0`).
    Long,
    /// AIR arrows (`FUN_14001cfb0`).
    Air,
}

/// The pointer and what it is tested against.
struct Probe<'a> {
    chart: &'a Chart,
    note_index: Option<&'a NoteIndex>,
    layout: &'a Layout,
    /// Root note indices intersecting the visible tick range, ascending.
    visible: Vec<usize>,
    x: i32,
    y: i32,
    /// Fractional lane under the pointer, kept inside the field.
    lane: f32,
}

/// Visits the visible root notes from last to first, descending into every note that is not a target.
fn find_attached_visible<'n>(
    notes: &'n [Note],
    visible: &[usize],
    is_target: &dyn Fn(&Note) -> bool,
    test: &dyn Fn(&'n Note, &NotePath) -> Option<Hit>,
) -> Option<Hit> {
    visible.iter().rev().find_map(|&index| {
        let note = &notes[index];
        let path = NotePath::root(index);
        if is_target(note) {
            test(note, &path)
        } else {
            find_attached(&note.children, Some(&path), is_target, test)
        }
    })
}

/// Visits the notes in `notes` from the last to the first, descending into every note that is not a target.
fn find_attached<'n>(
    notes: &'n [Note],
    parent: Option<&NotePath>,
    is_target: &dyn Fn(&Note) -> bool,
    test: &dyn Fn(&'n Note, &NotePath) -> Option<Hit>,
) -> Option<Hit> {
    notes.iter().enumerate().rev().find_map(|(index, note)| {
        let path = parent.map_or_else(|| NotePath::root(index), |parent| parent.child(index));
        if is_target(note) {
            test(note, &path)
        } else {
            find_attached(&note.children, Some(&path), is_target, test)
        }
    })
}

fn begins(note: &Note, kind: NoteKind) -> bool {
    note.kind == kind && note.long_attribute == LongAttribute::Begin
}

impl<'a> Probe<'a> {
    fn run(&self, test: Test, shown: &dyn Fn(NoteKind) -> bool) -> Option<Hit> {
        match test {
            Test::CrushNodes if shown(NoteKind::AirCrush) => self.crush_nodes(),
            Test::CrushBody if shown(NoteKind::AirCrush) => self.crush_bodies(),
            Test::SlideNodes if shown(NoteKind::AirSlide) => self.air_slide_nodes(),
            Test::SlideBody if shown(NoteKind::AirSlide) => self.air_slide_bodies(),
            Test::HoldNodes if shown(NoteKind::AirHold) => self.air_hold_nodes(),
            Test::HoldBody if shown(NoteKind::AirHold) => self.air_hold_bodies(),
            Test::Air if shown(NoteKind::Air) => self.airs(),
            Test::Short => self.short_notes(shown),
            Test::Long => self.long_nodes(shown),
            _ => None,
        }
    }

    /// Whether the pointer is within reach of the row of `note`.
    fn near(&self, note: &Note) -> bool {
        (self.y - self.layout.y(note.tick.0)).abs() <= NODE_REACH
    }

    /// Whether the pointer is over the lanes of `note`, both edges included.
    #[expect(
        clippy::cast_precision_loss,
        reason = "lanes are far below the 2^24 limit of f32"
    )]
    fn over(&self, note: &Note) -> bool {
        note.x as f32 <= self.lane && self.lane <= (note.x + note.width) as f32
    }

    /// Whether the pointer is on the side-view marker of `note`.
    fn on_side_marker(&self, note: &Note) -> bool {
        let fraction = f64::from(note.height) / f64::from(MAX_AIR_HEIGHT);
        self.layout
            .side_x(fraction)
            .is_some_and(|x| (self.x - x).abs() <= NODE_REACH)
            && self.near(note)
    }

    /// The last child of a long note (matching its kind) that reaches into the view.
    fn last_in_view(&self, note: &'a Note) -> Option<&'a Note> {
        let last = note
            .children
            .iter()
            .rev()
            .find(|c| c.kind == note.kind)
            .or_else(|| note.children.last())?;
        (note.tick.0 <= self.layout.top_tick() && last.tick.0 >= self.layout.bottom_tick)
            .then_some(last)
    }

    /// Horizontal pixel of a lane fraction, rounded.
    fn column(&self, fraction: f64) -> i32 {
        self.layout.x(fraction).round() as i32
    }

    /// Row of `tick` with the position in the view held in single precision, cut to a whole pixel.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Margrete converts the ticks to single precision"
    )]
    fn row(&self, tick: i32) -> i32 {
        let t = (tick - self.layout.bottom_tick) as f32 / self.layout.span as f32;
        (f64::from(self.layout.height) * (1.0 - f64::from(t))) as i32
    }

    /// The selection frame and its resize handles (`FUN_14001fc10`, extended to 8-way resize).
    fn frame(&self, selection: &Selection) -> Option<Hit> {
        let rectangle = selection_frame(self.chart, self.layout, selection, Drag::default())?;
        for (handle, hx, hy) in frame_handles(rectangle) {
            let (hx, hy) = (hx as i32, hy as i32);
            if (hx - HANDLE_REACH..=hx + HANDLE_REACH).contains(&self.x)
                && (hy - HANDLE_REACH..=hy + HANDLE_REACH).contains(&self.y)
            {
                return Some(match handle {
                    FrameHandle::Top => Hit::FrameTop,
                    FrameHandle::Bottom => Hit::FrameBottom,
                    FrameHandle::Left => Hit::FrameLeft,
                    FrameHandle::Right => Hit::FrameRight,
                    FrameHandle::TopLeft => Hit::FrameTopLeft,
                    FrameHandle::TopRight => Hit::FrameTopRight,
                    FrameHandle::BottomLeft => Hit::FrameBottomLeft,
                    FrameHandle::BottomRight => Hit::FrameBottomRight,
                });
            }
        }
        let (left, top, right, bottom) =
            (rectangle.0 as i32, rectangle.1 as i32, rectangle.2 as i32, rectangle.3 as i32);
        ((left..right).contains(&self.x) && (top..bottom).contains(&self.y)).then_some(Hit::Frame)
    }

    /// Short notes, narrowest first, then CLICK markers (`FUN_14001bcf0`).
    fn short_notes(&self, shown: &dyn Fn(NoteKind) -> bool) -> Option<Hit> {
        let roots = || {
            self.visible
                .iter()
                .rev()
                .map(|&index| (index, &self.chart.notes[index]))
                .filter(|(_, note)| shown(note.kind))
        };
        let is_short = |kind| {
            matches!(
                kind,
                NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage
            )
        };
        (1..=MAX_WIDTH)
            .find_map(|width| {
                roots().find(|(_, note)| {
                    note.width == width
                        && is_short(note.kind)
                        && self.layout.shows(note.tick.0)
                        && self.over(note)
                        && self.near(note)
                })
            })
            .or_else(|| {
                // A CLICK spans the 16 lanes and is reached even from outside the view.
                roots().find(|(_, note)| {
                    note.kind == NoteKind::Click
                        && (0.0..=FIELD_RIGHT_LANE).contains(&self.lane)
                        && self.near(note)
                })
            })
            .map(|(index, _)| Hit::Note(NotePath::root(index)))
    }

    /// Begins of HOLD, HEAVEN-HOLD, and SLIDE notes, then their other nodes, narrowest first (`FUN_14001c8c0`).
    fn long_nodes(&self, shown: &dyn Fn(NoteKind) -> bool) -> Option<Hit> {
        let roots = |width: i32| {
            self.visible
                .iter()
                .rev()
                .map(|&index| (index, &self.chart.notes[index]))
                .filter(move |(_, note)| {
                    shown(note.kind)
                        && matches!(note.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide)
                        && note.width == width
                        && self.last_in_view(note).is_some()
                })
        };
        (1..=MAX_WIDTH)
            .find_map(|width| {
                roots(width)
                    .find(|(_, note)| {
                        note.tick.0 >= self.layout.bottom_tick && self.over(note) && self.near(note)
                    })
                    .map(|(index, _)| Hit::Note(NotePath::root(index)))
            })
            .or_else(|| {
                (1..=MAX_WIDTH).find_map(|width| {
                    roots(width).find_map(|(index, note)| {
                        let child = note.children.iter().position(|child| {
                            self.layout.shows(child.tick.0) && self.over(child) && self.near(child)
                        })?;
                        Some(Hit::Note(NotePath::root(index).child(child)))
                    })
                })
            })
    }

    /// AIR arrows (`FUN_14001cfb0`).
    fn airs(&self) -> Option<Hit> {
        find_attached_visible(
            &self.chart.notes,
            &self.visible,
            &|note| note.kind == NoteKind::Air,
            &|note, path| {
                let center = self.layout.x(center_fraction(note)) as i32;
                let half = inner_width(self.layout, note) / 2;
                let row = self.row(note.tick.0);
                (self.layout.shows(note.tick.0)
                    && (row - AIR_ARROW.0..=row - AIR_ARROW.1).contains(&self.y)
                    && (center - half..=center + half).contains(&self.x))
                .then(|| Hit::Note(path.clone()))
            },
        )
    }

    /// Nodes of AIR-HOLD notes above their begin (`FUN_14001e2d0`).
    fn air_hold_nodes(&self) -> Option<Hit> {
        find_attached_visible(
            &self.chart.notes,
            &self.visible,
            &|note| begins(note, NoteKind::AirHold),
            &|note, path| {
                self.last_in_view(note)?;
                let child = note.children.iter().position(|child| {
                    self.layout.shows(child.tick.0) && self.over(child) && self.near(child)
                })?;
                Some(Hit::Note(path.child(child)))
            },
        )
    }

    /// The center lines of AIR-HOLD notes (`FUN_14001d400`).
    fn air_hold_bodies(&self) -> Option<Hit> {
        find_attached_visible(
            &self.chart.notes,
            &self.visible,
            &|note| begins(note, NoteKind::AirHold),
            &|note, path| {
                let last = self.last_in_view(note)?;
                let center = self.layout.x(center_fraction(note)) as i32;
                ((self.row(last.tick.0)..=self.row(note.tick.0) - AIR_BODY_GAP).contains(&self.y)
                    && (center - BODY_REACH..=center + BODY_REACH).contains(&self.x))
                .then(|| Hit::Body(path.clone()))
            },
        )
    }

    /// Side markers and nodes of AIR-SLIDE notes (`FUN_14001e7c0`).
    fn air_slide_nodes(&self) -> Option<Hit> {
        find_attached_visible(
            &self.chart.notes,
            &self.visible,
            &|note| begins(note, NoteKind::AirSlide),
            &|note, path| {
                self.last_in_view(note)?;
                if self.on_side_marker(note) {
                    return Some(Hit::SideNode(path.clone()));
                }
                note.children
                    .iter()
                    .enumerate()
                    .filter(|(_, child)| self.layout.shows(child.tick.0))
                    .find_map(|(index, child)| {
                        if self.over(child) && self.near(child) {
                            Some(Hit::Note(path.child(index)))
                        } else {
                            self.on_side_marker(child)
                                .then(|| Hit::SideNode(path.child(index)))
                        }
                    })
            },
        )
    }

    /// Side markers and nodes of AIR-CRUSH and AIR-STRING notes (`FUN_14001ef70`).
    fn crush_nodes(&self) -> Option<Hit> {
        self.visible
            .iter()
            .rev()
            .map(|&index| (index, &self.chart.notes[index]))
            .find_map(|(index, note)| {
                if !matches!(note.kind, NoteKind::AirCrush | NoteKind::AirString)
                    || note.long_attribute != LongAttribute::Begin
                {
                    return None;
                }
                self.last_in_view(note)?;
                let path = NotePath::root(index);
                if self.on_side_marker(note) {
                    return Some(Hit::SideNode(path));
                }
                let child = note.children.iter().enumerate().find_map(|(index, child)| {
                    if self.over(child) && self.near(child) {
                        Some(Hit::Note(path.child(index)))
                    } else {
                        self.on_side_marker(child)
                            .then(|| Hit::SideNode(path.child(index)))
                    }
                });
                child.or_else(|| {
                    (self.layout.shows(note.tick.0) && self.over(note) && self.near(note))
                        .then_some(Hit::Note(path))
                })
            })
    }

    /// Where the pointer is between two path points: the edges and the AIR height there.
    ///
    /// `None` when the pointer is above or below the segment, or lower than `floor`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixel rows are far below the 2^24 limit of f32"
    )]
    fn on_segment(
        &self,
        from: &PathPoint,
        to: &PathPoint,
        floor: Option<i32>,
    ) -> Option<(i32, i32, f64)> {
        let (bottom, top) = (self.layout.y(from.tick.0), self.layout.y(to.tick.0));
        if self.y < top || self.y > floor.map_or(bottom, |floor| floor.min(bottom)) {
            return None;
        }
        // 0 at the upper point, 1 at the lower one; not a number for a flat segment, which then never matches.
        let t = f64::from((self.y - top) as f32 / (bottom - top) as f32);
        let between = |upper: f32, lower: f32| f64::from(upper) * (1.0 - t) + f64::from(lower) * t;
        let (left, right) = (between(to.left, from.left), between(to.right, from.right));
        if left.is_nan() {
            return None;
        }
        Some((
            self.column(left),
            self.column(right),
            between(to.height, from.height),
        ))
    }

    /// Whether the pointer is on the side-view line at the AIR height `height`, in units of 16.
    fn on_side_line(&self, height: f64) -> bool {
        let fraction = height * HEIGHT_UNITS / f64::from(MAX_AIR_HEIGHT);
        self.layout
            .side_x(fraction)
            .is_some_and(|x| (x - BODY_REACH..=x + BODY_REACH).contains(&self.x))
    }

    fn cached_slide_path(&self, note: &Note) -> Rc<[PathPoint]> {
        match self.note_index {
            Some(index) => index.slide_path(note, self.chart.metadata.extended_field),
            None => Rc::from(slide_path(note, self.chart.metadata.extended_field)),
        }
    }

    /// The center lines and side-view lines of AIR-CRUSH and AIR-STRING notes (`FUN_14001ddd0`).
    fn crush_bodies(&self) -> Option<Hit> {
        self.visible
            .iter()
            .rev()
            .map(|&index| (index, &self.chart.notes[index]))
            .find_map(|(index, note)| {
                if !matches!(note.kind, NoteKind::AirCrush | NoteKind::AirString)
                    || note.long_attribute != LongAttribute::Begin
                {
                    return None;
                }
                self.last_in_view(note)?;
                self.cached_slide_path(note).windows(2).find_map(|pair| {
                    let (left, right, height) = self.on_segment(&pair[0], &pair[1], None)?;
                    let center = (right - left) / 2 + left;
                    if (center - BODY_REACH..=center + BODY_REACH).contains(&self.x) {
                        Some(Hit::Body(NotePath::root(index)))
                    } else {
                        self.on_side_line(height)
                            .then(|| Hit::SideBody(NotePath::root(index)))
                    }
                })
            })
    }

    /// The bands and side-view lines of AIR-SLIDE notes (`FUN_14001d7e0`).
    fn air_slide_bodies(&self) -> Option<Hit> {
        find_attached_visible(
            &self.chart.notes,
            &self.visible,
            &|note| begins(note, NoteKind::AirSlide),
            &|note, path| {
                self.last_in_view(note)?;
                let floor = self.layout.y(note.tick.0) - AIR_BODY_GAP;
                self.cached_slide_path(note).windows(2).find_map(|pair| {
                    let (left, right, height) = self.on_segment(&pair[0], &pair[1], Some(floor))?;
                    if (left..=right).contains(&self.x) {
                        Some(Hit::Body(path.clone()))
                    } else {
                        self.on_side_line(height)
                            .then(|| Hit::SideBody(path.clone()))
                    }
                })
            },
        )
    }

    /// The bodies of SLIDE notes, then those of HOLD notes (`FUN_14001c200`).
    fn long_bodies(&self, shown: &dyn Fn(NoteKind) -> bool) -> Option<Hit> {
        let roots = |kind: NoteKind| {
            self.visible
                .iter()
                .rev()
                .map(|&index| (index, &self.chart.notes[index]))
                .filter(move |(_, note)| note.kind == kind && self.last_in_view(note).is_some())
        };
        let slide = roots(NoteKind::Slide)
            .filter(|_| shown(NoteKind::Slide))
            .find(|(_, note)| {
                self.cached_slide_path(note).windows(2).any(|pair| {
                    self.on_segment(&pair[0], &pair[1], None)
                        .is_some_and(|(left, right, _)| (left..=right).contains(&self.x))
                })
            });
        // Margrete does not ask whether HOLD notes are shown here.
        let hold = || {
            self.visible
                .iter()
                .rev()
                .map(|&index| (index, &self.chart.notes[index]))
                .filter(|(_, note)| {
                    matches!(note.kind, NoteKind::Hold | NoteKind::HeavenHold)
                        && self.last_in_view(note).is_some()
                })
                .find(|(_, note)| {
                    let Some(last) = self.last_in_view(note) else {
                        return false;
                    };
                    let (bottom, top) = (self.row(note.tick.0), self.row(last.tick.0));
                    if !(top..=bottom).contains(&self.y) {
                        return false;
                    }
                    let edge = |lane: f64| self.layout.x(lane / LANES) as i32;
                    let t = if bottom > top {
                        f64::from(bottom - self.y) / f64::from(bottom - top)
                    } else {
                        0.0
                    };
                    let mix = |a: i32, b: i32| f64::from(a) + (f64::from(b) - f64::from(a)) * t;
                    let left = edge(mix(note.x, last.x));
                    let right = edge(mix(note.x + note.width, last.x + last.width));
                    (left..=right).contains(&self.x)
                })
        };
        slide
            .or_else(hold)
            .map(|(index, _)| Hit::Body(NotePath::root(index)))
    }

    /// Reference image bars and event labels (`FUN_14001b550`).
    fn events(&self, timeline: i32) -> Option<Hit> {
        let events = &self.chart.events;
        let (left, right) = self.layout.lanes;
        let image = events
            .reference_images
            .iter()
            .enumerate()
            .find_map(|(index, image)| {
                let (from, to) = (image.tick.0, image.tick.0 + image.parameter);
                if to < self.layout.bottom_tick
                    || from > self.layout.top_tick()
                    || !(right + IMAGE_BAR.0..right + IMAGE_BAR.1).contains(&self.x)
                {
                    return None;
                }
                let (bottom, top) = (self.layout.y(from), self.layout.y(to));
                if (top..top + LABEL_HEIGHT).contains(&self.y)
                    || (bottom - LABEL_HEIGHT..bottom).contains(&self.y)
                {
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "rows are small numbers, as Margrete's floats"
                    )]
                    let fraction = (self.y - top) as f32 / (bottom - top) as f32;
                    let end = if fraction < IMAGE_MIDDLE {
                        ImageEnd::Top
                    } else {
                        ImageEnd::Bottom
                    };
                    Some(Hit::ImageEdge(index, end))
                } else {
                    (bottom - top > IMAGE_MIN_BODY
                        && (top + LABEL_HEIGHT..bottom - LABEL_HEIGHT).contains(&self.y))
                    .then_some(Hit::ImageBody(index))
                }
            });
        // Whether the pointer is on the label above the row of `tick`, between two columns.
        let on_label = |tick: i32, columns: std::ops::Range<i32>| {
            let row = self.layout.y(tick);
            self.layout.shows(tick)
                && columns.contains(&self.x)
                && (row - LABEL_HEIGHT..row).contains(&self.y)
        };
        let object = || {
            let bpm = events
                .bpm_changes
                .iter()
                .position(|e| on_label(e.tick.0, right..right + EVENT_REACH.0));
            let scroll = || {
                events.scroll_speeds.iter().position(|e| {
                    e.timeline == timeline && on_label(e.tick.0, right..right + EVENT_REACH.1)
                })
            };
            let speed = || {
                events
                    .note_speeds
                    .iter()
                    .position(|e| on_label(e.tick.0, right..right + EVENT_REACH.2))
            };
            let signature = || {
                let columns = left - SIGNATURE_REACH.0..left - SIGNATURE_REACH.1;
                events
                    .time_signatures
                    .iter()
                    .position(|e| on_label(events.bar_tick(e.bar).0, columns.clone()))
            };
            bpm.map(Object::Bpm)
                .or_else(|| scroll().map(Object::ScrollSpeed))
                .or_else(|| speed().map(Object::NoteSpeed))
                .or_else(|| signature().map(Object::TimeSignature))
        };
        image.or_else(|| object().map(Hit::Event))
    }
}

#[cfg(test)]
mod tests {
    use chunithm_fumen::model::ObjectId;
    use chunithm_fumen::model::{BpmChange, ScrollSpeedChange, Tick};

    use super::*;
    use crate::layout::ViewState;

    /// Lanes from 496 to 768 (17 pixels each), side view from 168 to 408, 10 ticks per pixel, tick 0 at row 552.
    fn layout() -> Layout {
        Layout::new(ViewState {
            width: 1000,
            height: 600,
            zoom: 0,
            scroll: 0,
            extended_field: false,
        })
    }

    fn chart(notes: Vec<Note>) -> Chart {
        Chart {
            notes,
            ..Chart::default()
        }
    }

    fn note(kind: NoteKind, attribute: LongAttribute, tick: i32, x: i32, width: i32) -> Note {
        Note::new(kind, attribute, Tick(tick), x, width)
    }

    fn probe(
        chart: &Chart,
        selection: &Selection,
        skip_frame: bool,
        timeline: i32,
        at: (i32, i32),
    ) -> Option<Hit> {
        let scene = Scene {
            chart,
            layout: &layout(),
            selection,
            timeline,
            group: Group::Default,
            skip_frame,
            curved_slides: &[],
        };
        hit(&scene, &|_| true, at.0, at.1)
    }

    fn at(chart: &Chart, x: i32, y: i32) -> Option<Hit> {
        probe(chart, &Selection::default(), false, 0, (x, y))
    }

    #[test]
    fn narrow_note_is_reached_before_the_wide_note_under_it() {
        let narrow = note(NoteKind::Tap, LongAttribute::None, 1000, 2, 2);
        let wide = note(NoteKind::Tap, LongAttribute::None, 1000, 0, 8);
        let chart = chart(vec![narrow, wide]);
        assert_eq!(at(&chart, 538, 456), Some(Hit::Note(NotePath::root(0))));
        assert_eq!(at(&chart, 600, 448), Some(Hit::Note(NotePath::root(1))));
        assert_eq!(at(&chart, 538, 457), None);
    }

    #[test]
    fn hidden_kinds_are_out_of_reach() {
        let chart = chart(vec![note(NoteKind::Tap, LongAttribute::None, 1000, 2, 2)]);
        let scene = Scene {
            chart: &chart,
            layout: &layout(),
            selection: &Selection::default(),
            timeline: 0,
            group: Group::AirCrush,
            skip_frame: false,
            curved_slides: &[],
        };
        assert_eq!(hit(&scene, &|kind| kind != NoteKind::Tap, 538, 452), None);
    }

    #[test]
    fn selection_frame_covers_its_notes_unless_it_is_skipped() {
        let chart = chart(vec![note(NoteKind::Tap, LongAttribute::None, 1000, 2, 2)]);
        let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
        assert_eq!(
            probe(&chart, &selection, false, 0, (540, 452)),
            Some(Hit::Frame)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (547, 446)),
            Some(Hit::FrameTop)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (547, 458)),
            Some(Hit::FrameBottom)
        );
        assert_eq!(
            probe(&chart, &selection, true, 0, (540, 452)),
            Some(Hit::Note(NotePath::root(0)))
        );
    }

    #[test]
    fn selection_frame_exposes_side_and_corner_handles_when_large_enough() {
        let chart = chart(vec![
            note(NoteKind::Tap, LongAttribute::None, 480, 2, 2),
            note(NoteKind::Tap, LongAttribute::None, 1440, 10, 2),
        ]);
        let selection: Selection = [
            Object::Note(NotePath::root(0)),
            Object::Note(NotePath::root(1)),
        ]
        .into_iter()
        .collect();
        let layout = layout();
        let (left, top, right, bottom) =
            selection_frame(&chart, &layout, &selection, Drag::default()).unwrap();
        let (l, t, r, b) = (left as i32, top as i32, right as i32, bottom as i32);
        let (cx, cy) = (
            f32::midpoint(left, right).floor() as i32,
            f32::midpoint(top, bottom).floor() as i32,
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (cx, t)),
            Some(Hit::FrameTop)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (cx, b)),
            Some(Hit::FrameBottom)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (l, cy)),
            Some(Hit::FrameLeft)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (r, cy)),
            Some(Hit::FrameRight)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (l, t)),
            Some(Hit::FrameTopLeft)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (r, t)),
            Some(Hit::FrameTopRight)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (l, b)),
            Some(Hit::FrameBottomLeft)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (r, b)),
            Some(Hit::FrameBottomRight)
        );
        assert_eq!(
            probe(&chart, &selection, false, 0, (cx, cy)),
            Some(Hit::Frame)
        );
    }

    #[test]
    fn slide_is_reached_at_its_nodes_and_on_its_body() {
        let mut slide = note(NoteKind::Slide, LongAttribute::Begin, 0, 0, 4);
        slide
            .children
            .push(note(NoteKind::Slide, LongAttribute::End, 2000, 8, 4));
        let chart = chart(vec![slide]);
        assert_eq!(at(&chart, 510, 552), Some(Hit::Note(NotePath::root(0))));
        assert_eq!(
            at(&chart, 666, 352),
            Some(Hit::Note(NotePath::root(0).child(0)))
        );
        // Half way up the body runs from lane 4 to lane 8.
        assert_eq!(at(&chart, 600, 452), Some(Hit::Body(NotePath::root(0))));
        assert_eq!(at(&chart, 500, 452), None);
    }

    #[test]
    fn air_is_reached_at_its_arrow_above_the_note() {
        let mut tap = note(NoteKind::Tap, LongAttribute::None, 1000, 4, 4);
        tap.children
            .push(note(NoteKind::Air, LongAttribute::None, 1000, 4, 4));
        let chart = chart(vec![tap]);
        assert_eq!(
            at(&chart, 598, 430),
            Some(Hit::Note(NotePath::root(0).child(0)))
        );
        assert_eq!(at(&chart, 598, 452), Some(Hit::Note(NotePath::root(0))));
        // The arrow is 46 pixels wide.
        assert_eq!(at(&chart, 622, 430), None);
    }

    #[test]
    fn air_slide_is_reached_in_the_side_view() {
        let mut begin = note(NoteKind::AirSlide, LongAttribute::Begin, 1000, 4, 4);
        begin.height = 180;
        let mut end = note(NoteKind::AirSlide, LongAttribute::End, 2000, 4, 4);
        end.height = 180;
        begin.children.push(end);
        let mut tap = note(NoteKind::Tap, LongAttribute::None, 1000, 4, 4);
        tap.children.push(begin);
        let chart = chart(vec![tap]);
        let begin = NotePath::root(0).child(0);
        assert_eq!(at(&chart, 288, 452), Some(Hit::SideNode(begin.clone())));
        assert_eq!(at(&chart, 288, 352), Some(Hit::SideNode(begin.child(0))));
        assert_eq!(at(&chart, 295, 400), Some(Hit::SideBody(begin.clone())));
        // The band starts 6 pixels above the begin.
        assert_eq!(at(&chart, 598, 400), Some(Hit::Body(begin)));
        assert_eq!(at(&chart, 620, 447), None);
    }

    #[test]
    fn note_type_decides_what_is_reached_first() {
        let mut begin = note(NoteKind::AirHold, LongAttribute::Begin, 1000, 4, 4);
        begin
            .children
            .push(note(NoteKind::AirHold, LongAttribute::End, 2000, 4, 4));
        let mut tap = note(NoteKind::Tap, LongAttribute::None, 1000, 4, 4);
        tap.children.push(begin);
        // A second note that lies on the center line of the AIR-HOLD.
        let chart = chart(vec![tap, note(NoteKind::Tap, LongAttribute::None, 1500, 4, 4)]);
        let reached = |group: Group| {
            let scene = Scene {
                chart: &chart,
                layout: &layout(),
                selection: &Selection::default(),
                timeline: 0,
                group,
                skip_frame: false,
                curved_slides: &[],
            };
            hit(&scene, &|_| true, 598, 402)
        };
        assert_eq!(reached(Group::Default), Some(Hit::Note(NotePath::root(1))));
        assert_eq!(reached(Group::AirSlide), Some(Hit::Note(NotePath::root(1))));
        assert_eq!(
            reached(Group::AirHold),
            Some(Hit::Body(NotePath::root(0).child(0)))
        );
    }

    #[test]
    fn curved_slide_handles_come_after_the_frame_and_before_notes() {
        let chart = chart(vec![note(NoteKind::Tap, LongAttribute::None, 1000, 0, 2)]);
        let slides = [CurvedSlide::new(1000)];
        let reached = |selection: &Selection| {
            let scene = Scene {
                chart: &chart,
                layout: &layout(),
                selection,
                timeline: 0,
                group: Group::Default,
                skip_frame: false,
                curved_slides: &slides,
            };
            hit(&scene, &|_| true, 496, 452)
        };
        let begin = Hit::CurvedSlide {
            index: 0,
            handle: Handle::Anchor(0),
            offset: (5, 5),
        };
        assert_eq!(reached(&Selection::default()), Some(begin));
        let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
        assert_eq!(reached(&selection), Some(Hit::Frame));
    }

    #[test]
    fn events_are_reached_at_their_labels() {
        let mut chart = chart(Vec::new());
        chart.events.bpm_changes.push(BpmChange {
            id: ObjectId::new(),
            tick: Tick(1000),
            bpm: 120.0,
        });
        chart.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: 1,
            tick: Tick(2000),
            speed: 1.0,
        });
        let none = Selection::default();
        assert_eq!(at(&chart, 778, 440), Some(Hit::Event(Object::Bpm(0))));
        assert_eq!(at(&chart, 778, 452), None);
        assert_eq!(probe(&chart, &none, false, 0, (830, 340)), None);
        assert_eq!(
            probe(&chart, &none, false, 1, (830, 340)),
            Some(Hit::Event(Object::ScrollSpeed(0)))
        );
    }
}
