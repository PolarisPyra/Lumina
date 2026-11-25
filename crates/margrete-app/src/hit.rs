//! Finds what is under the pointer in the chart view, ported from Margrete's `FUN_14000db10`.
//!
//! The tests run in a fixed order and the first one that succeeds wins, so what a click reaches
//! depends on that order as much as on the geometry. See `docs/rendering.md`, "Hit testing".

// Rust guideline compliant 2026-10-09

use margrete_edit::{NotePath, Object, Selection};
use margrete_model::{Chart, LongAttr, MAX_AIR_HEIGHT, Note, NoteKind, PathPoint, slide_path};

use crate::curved_slide::{CurvedSlide, Handle};
use crate::layout::Layout;
use crate::timeline::{Drag, center_fraction, inner_width, selection_frame};

/// Pixels around the row of a note or node that still reach it (`4`).
const NODE_REACH: i32 = 4;
/// Pixels to either side of the center line of an AIR body that still reach it (`10`).
const BODY_REACH: i32 = 10;
/// Half the size of the handles on the selection frame (`4`).
const HANDLE_REACH: i32 = 4;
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
    let pad = (scene.layout.span / 10).max(240);
    let visible: Vec<usize> = match note_index {
        Some(index) => index.query(scene.layout.bottom_tick.saturating_sub(pad), scene.layout.top_tick().saturating_add(pad)),
        None => (0..scene.chart.notes.len()).collect(),
    };
    let probe = Probe { chart: scene.chart, layout: scene.layout, visible, x, y, lane: scene.layout.lane_at(x) };
    if !scene.skip_frame
        && let Some(found) = probe.frame(scene.selection)
    {
        return Some(found);
    }
    // The floating objects, in the order they were added (`FUN_1400a2020`).
    for (index, slide) in scene.curved_slides.iter().enumerate() {
        if let Some((handle, offset)) = slide.handle_at(scene.layout, x, y) {
            return Some(Hit::CurvedSlide { index, handle, offset });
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

/// Event labels whose pixel rectangle lies inside `rect` `(left, top, right, bottom)`
/// (`FUN_14000e680`, `FUN_14000f570`).
///
/// Only scroll-speed changes on `timeline` are tested; BPM, note-speed and time-signature labels
/// are global. Used by Select2 and EraseNotes2 when the Visible Notes filter shows events.
#[must_use]
pub fn events_in_rect(chart: &Chart, layout: &Layout, timeline: i32, rect: (i32, i32, i32, i32)) -> Vec<Object> {
    let (left, top, right, bottom) = rect;
    let inside = |l: i32, t: i32, r: i32, b: i32| l >= left && t >= top && r <= right && b <= bottom;
    let label_inside = |tick: i32, l: i32, r: i32| {
        let row = layout.y(tick);
        inside(l, row - LABEL_HEIGHT, r, row)
    };
    let events = &chart.events;
    let (lanes_left, lanes_right) = layout.lanes;
    let mut found = Vec::new();
    for (index, event) in events.scroll_speeds.iter().enumerate() {
        if event.timeline == timeline && label_inside(event.tick.0, lanes_right + EVENT_REACH.0, lanes_right + EVENT_REACH.1) {
            found.push(Object::ScrollSpeed(index));
        }
    }
    for (index, event) in events.time_signatures.iter().enumerate() {
        if label_inside(events.bar_tick(event.bar).0, lanes_left - SIGNATURE_REACH.0, lanes_left - SIGNATURE_REACH.1) {
            found.push(Object::TimeSignature(index));
        }
    }
    for (index, event) in events.bpm_changes.iter().enumerate() {
        if label_inside(event.tick.0, lanes_right, lanes_right + EVENT_REACH.0) {
            found.push(Object::Bpm(index));
        }
    }
    for (index, event) in events.note_speeds.iter().enumerate() {
        if label_inside(event.tick.0, lanes_right + EVENT_REACH.1, lanes_right + EVENT_REACH.2) {
            found.push(Object::NoteSpeed(index));
        }
    }
    found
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
        if is_target(note) { test(note, &path) } else { find_attached(&note.children, Some(&path), is_target, test) }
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
        if is_target(note) { test(note, &path) } else { find_attached(&note.children, Some(&path), is_target, test) }
    })
}

fn begins(note: &Note, kind: NoteKind) -> bool {
    note.kind == kind && note.long_attr == LongAttr::Begin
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
    #[expect(clippy::cast_precision_loss, reason = "lanes are far below the 2^24 limit of f32")]
    fn over(&self, note: &Note) -> bool {
        note.x as f32 <= self.lane && self.lane <= (note.x + note.width) as f32
    }

    /// Whether the pointer is on the side-view marker of `note`.
    fn on_side_marker(&self, note: &Note) -> bool {
        let fraction = f64::from(note.height) / f64::from(MAX_AIR_HEIGHT);
        self.layout.side_x(fraction).is_some_and(|x| (self.x - x).abs() <= NODE_REACH) && self.near(note)
    }

    /// The last child of a long note that reaches into the view.
    fn last_in_view(&self, note: &'a Note) -> Option<&'a Note> {
        let last = note.children.last()?;
        (note.tick.0 <= self.layout.top_tick() && last.tick.0 >= self.layout.bottom_tick).then_some(last)
    }

    /// Horizontal pixel of a lane fraction, rounded.
    fn column(&self, fraction: f64) -> i32 {
        self.layout.x(fraction).round() as i32
    }

    /// Row of `tick` with the position in the view held in single precision, cut to a whole pixel.
    #[expect(clippy::cast_precision_loss, reason = "Margrete converts the ticks to single precision")]
    fn row(&self, tick: i32) -> i32 {
        let t = (tick - self.layout.bottom_tick) as f32 / self.layout.span as f32;
        (f64::from(self.layout.height) * (1.0 - f64::from(t))) as i32
    }

    /// The selection frame and its two handles (`FUN_14001fc10`).
    fn frame(&self, selection: &Selection) -> Option<Hit> {
        let (left, top, right, bottom) = selection_frame(self.chart, self.layout, selection, Drag::default())?;
        let (left, top, right, bottom) = (left as i32, top as i32, right as i32, bottom as i32);
        let center = i32::midpoint(left, right);
        let on_handle = |edge: i32| {
            (center - HANDLE_REACH..center + HANDLE_REACH).contains(&self.x)
                && (edge - HANDLE_REACH..edge + HANDLE_REACH).contains(&self.y)
        };
        if on_handle(top) {
            Some(Hit::FrameTop)
        } else if on_handle(bottom) {
            Some(Hit::FrameBottom)
        } else {
            ((left..right).contains(&self.x) && (top..bottom).contains(&self.y)).then_some(Hit::Frame)
        }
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
        let is_short = |kind| matches!(kind, NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage);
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
                roots().find(|(_, note)| note.kind == NoteKind::Click && (0.0..=16.0).contains(&self.lane) && self.near(note))
            })
            .map(|(index, _)| Hit::Note(NotePath::root(index)))
    }

    /// Begins of HOLD and SLIDE notes, then their other nodes, narrowest first (`FUN_14001c8c0`).
    fn long_nodes(&self, shown: &dyn Fn(NoteKind) -> bool) -> Option<Hit> {
        let roots = |width: i32| {
            self.visible.iter().rev().map(|&index| (index, &self.chart.notes[index])).filter(move |(_, note)| {
                shown(note.kind)
                    && matches!(note.kind, NoteKind::Hold | NoteKind::Slide)
                    && note.width == width
                    && self.last_in_view(note).is_some()
            })
        };
        (1..=MAX_WIDTH)
            .find_map(|width| {
                roots(width)
                    .find(|(_, note)| note.tick.0 >= self.layout.bottom_tick && self.over(note) && self.near(note))
                    .map(|(index, _)| Hit::Note(NotePath::root(index)))
            })
            .or_else(|| {
                (1..=MAX_WIDTH).find_map(|width| {
                    roots(width).find_map(|(index, note)| {
                        let child = note
                            .children
                            .iter()
                            .position(|child| self.layout.shows(child.tick.0) && self.over(child) && self.near(child))?;
                        Some(Hit::Note(NotePath::root(index).child(child)))
                    })
                })
            })
    }

    /// AIR arrows (`FUN_14001cfb0`).
    fn airs(&self) -> Option<Hit> {
        find_attached_visible(&self.chart.notes, &self.visible, &|note| note.kind == NoteKind::Air, &|note, path| {
            let center = self.layout.x(center_fraction(note)) as i32;
            let half = inner_width(self.layout, note) / 2;
            let row = self.row(note.tick.0);
            (self.layout.shows(note.tick.0)
                && (row - AIR_ARROW.0..=row - AIR_ARROW.1).contains(&self.y)
                && (center - half..=center + half).contains(&self.x))
            .then(|| Hit::Note(path.clone()))
        })
    }

    /// Nodes of AIR-HOLD notes above their begin (`FUN_14001e2d0`).
    fn air_hold_nodes(&self) -> Option<Hit> {
        find_attached_visible(&self.chart.notes, &self.visible, &|note| begins(note, NoteKind::AirHold), &|note, path| {
            self.last_in_view(note)?;
            let child =
                note.children.iter().position(|child| self.layout.shows(child.tick.0) && self.over(child) && self.near(child))?;
            Some(Hit::Note(path.child(child)))
        })
    }

    /// The center lines of AIR-HOLD notes (`FUN_14001d400`).
    fn air_hold_bodies(&self) -> Option<Hit> {
        find_attached_visible(&self.chart.notes, &self.visible, &|note| begins(note, NoteKind::AirHold), &|note, path| {
            let last = self.last_in_view(note)?;
            let center = self.layout.x(center_fraction(note)) as i32;
            ((self.row(last.tick.0)..=self.row(note.tick.0) - AIR_BODY_GAP).contains(&self.y)
                && (center - BODY_REACH..=center + BODY_REACH).contains(&self.x))
            .then(|| Hit::Body(path.clone()))
        })
    }

    /// Side markers and nodes of AIR-SLIDE notes (`FUN_14001e7c0`).
    fn air_slide_nodes(&self) -> Option<Hit> {
        find_attached_visible(&self.chart.notes, &self.visible, &|note| begins(note, NoteKind::AirSlide), &|note, path| {
            self.last_in_view(note)?;
            if self.on_side_marker(note) {
                return Some(Hit::SideNode(path.clone()));
            }
            note.children.iter().enumerate().filter(|(_, child)| self.layout.shows(child.tick.0)).find_map(|(index, child)| {
                if self.over(child) && self.near(child) {
                    Some(Hit::Note(path.child(index)))
                } else {
                    self.on_side_marker(child).then(|| Hit::SideNode(path.child(index)))
                }
            })
        })
    }

    /// Side markers and nodes of AIR-CRUSH notes (`FUN_14001ef70`).
    fn crush_nodes(&self) -> Option<Hit> {
        self.visible.iter().rev().map(|&index| (index, &self.chart.notes[index])).find_map(|(index, note)| {
            if !begins(note, NoteKind::AirCrush) {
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
                    self.on_side_marker(child).then(|| Hit::SideNode(path.child(index)))
                }
            });
            child.or_else(|| (self.layout.shows(note.tick.0) && self.over(note) && self.near(note)).then_some(Hit::Note(path)))
        })
    }

    /// Where the pointer is between two path points: the edges and the AIR height there.
    ///
    /// `None` when the pointer is above or below the segment, or lower than `floor`.
    #[expect(clippy::cast_precision_loss, reason = "pixel rows are far below the 2^24 limit of f32")]
    fn on_segment(&self, from: &PathPoint, to: &PathPoint, floor: Option<i32>) -> Option<(i32, i32, f64)> {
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
        Some((self.column(left), self.column(right), between(to.height, from.height)))
    }

    /// Whether the pointer is on the side-view line at the AIR height `height`, in units of 16.
    fn on_side_line(&self, height: f64) -> bool {
        let fraction = height * 16.0 / f64::from(MAX_AIR_HEIGHT);
        self.layout.side_x(fraction).is_some_and(|x| (x - BODY_REACH..=x + BODY_REACH).contains(&self.x))
    }

    /// The center lines and side-view lines of AIR-CRUSH notes (`FUN_14001ddd0`).
    fn crush_bodies(&self) -> Option<Hit> {
        self.visible.iter().rev().map(|&index| (index, &self.chart.notes[index])).find_map(|(index, note)| {
            if !begins(note, NoteKind::AirCrush) {
                return None;
            }
            self.last_in_view(note)?;
            slide_path(note, self.chart.meta.extended_field).windows(2).find_map(|pair| {
                let (left, right, height) = self.on_segment(&pair[0], &pair[1], None)?;
                let center = (right - left) / 2 + left;
                if (center - BODY_REACH..=center + BODY_REACH).contains(&self.x) {
                    Some(Hit::Body(NotePath::root(index)))
                } else {
                    self.on_side_line(height).then(|| Hit::SideBody(NotePath::root(index)))
                }
            })
        })
    }

    /// The bands and side-view lines of AIR-SLIDE notes (`FUN_14001d7e0`).
    fn air_slide_bodies(&self) -> Option<Hit> {
        find_attached_visible(&self.chart.notes, &self.visible, &|note| begins(note, NoteKind::AirSlide), &|note, path| {
            self.last_in_view(note)?;
            let floor = self.layout.y(note.tick.0) - AIR_BODY_GAP;
            slide_path(note, self.chart.meta.extended_field).windows(2).find_map(|pair| {
                let (left, right, height) = self.on_segment(&pair[0], &pair[1], Some(floor))?;
                if (left..=right).contains(&self.x) {
                    Some(Hit::Body(path.clone()))
                } else {
                    self.on_side_line(height).then(|| Hit::SideBody(path.clone()))
                }
            })
        })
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
        let slide = roots(NoteKind::Slide).filter(|_| shown(NoteKind::Slide)).find(|(_, note)| {
            slide_path(note, self.chart.meta.extended_field).windows(2).any(|pair| {
                self.on_segment(&pair[0], &pair[1], None).is_some_and(|(left, right, _)| (left..=right).contains(&self.x))
            })
        });
        // Margrete does not ask whether HOLD notes are shown here.
        let hold = || {
            roots(NoteKind::Hold).find(|(_, note)| {
                let edge = |lane: i32| self.layout.x(f64::from(lane) / 16.0) as i32;
                let top = note.children.last().map_or(note.tick.0, |last| last.tick.0);
                (self.row(top)..=self.row(note.tick.0)).contains(&self.y)
                    && (edge(note.x)..=edge(note.x + note.width)).contains(&self.x)
            })
        };
        slide.or_else(hold).map(|(index, _)| Hit::Body(NotePath::root(index)))
    }

    /// Reference image bars and event labels (`FUN_14001b550`).
    fn events(&self, timeline: i32) -> Option<Hit> {
        let events = &self.chart.events;
        let (left, right) = self.layout.lanes;
        let image = events.reference_images.iter().enumerate().find_map(|(index, image)| {
            let (from, to) = (image.tick.0, image.tick.0 + image.param);
            if to < self.layout.bottom_tick
                || from > self.layout.top_tick()
                || !(right + IMAGE_BAR.0..right + IMAGE_BAR.1).contains(&self.x)
            {
                return None;
            }
            let (bottom, top) = (self.layout.y(from), self.layout.y(to));
            if (top..top + LABEL_HEIGHT).contains(&self.y) || (bottom - LABEL_HEIGHT..bottom).contains(&self.y) {
                #[expect(clippy::cast_precision_loss, reason = "rows are small numbers, as Margrete's floats")]
                let fraction = (self.y - top) as f32 / (bottom - top) as f32;
                let end = if fraction < IMAGE_MIDDLE { ImageEnd::Top } else { ImageEnd::Bottom };
                Some(Hit::ImageEdge(index, end))
            } else {
                (bottom - top > IMAGE_MIN_BODY && (top + LABEL_HEIGHT..bottom - LABEL_HEIGHT).contains(&self.y))
                    .then_some(Hit::ImageBody(index))
            }
        });
        // Whether the pointer is on the label above the row of `tick`, between two columns.
        let on_label = |tick: i32, columns: std::ops::Range<i32>| {
            let row = self.layout.y(tick);
            self.layout.shows(tick) && columns.contains(&self.x) && (row - LABEL_HEIGHT..row).contains(&self.y)
        };
        let object = || {
            let bpm = events.bpm_changes.iter().position(|e| on_label(e.tick.0, right..right + EVENT_REACH.0));
            let scroll = || {
                events
                    .scroll_speeds
                    .iter()
                    .position(|e| e.timeline == timeline && on_label(e.tick.0, right..right + EVENT_REACH.1))
            };
            let speed = || events.note_speeds.iter().position(|e| on_label(e.tick.0, right..right + EVENT_REACH.2));
            let signature = || {
                let columns = left - SIGNATURE_REACH.0..left - SIGNATURE_REACH.1;
                events.time_signatures.iter().position(|e| on_label(events.bar_tick(e.bar).0, columns.clone()))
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
    use margrete_model::ObjectId;
    use margrete_model::{BpmChange, ScrollSpeedChange, Tick};

    use super::*;
    use crate::layout::ViewState;

    /// Lanes from 496 to 768 (17 pixels each), side view from 168 to 408, 10 ticks per pixel, tick 0 at row 552.
    fn layout() -> Layout {
        Layout::new(ViewState { width: 1000, height: 600, zoom: 0, scroll: 0, extended_field: false })
    }

    fn chart(notes: Vec<Note>) -> Chart {
        Chart { notes, ..Chart::default() }
    }

    fn note(kind: NoteKind, attr: LongAttr, tick: i32, x: i32, width: i32) -> Note {
        Note::new(kind, attr, Tick(tick), x, width)
    }

    fn probe(chart: &Chart, selection: &Selection, skip_frame: bool, timeline: i32, at: (i32, i32)) -> Option<Hit> {
        let scene =
            Scene { chart, layout: &layout(), selection, timeline, group: Group::Default, skip_frame, curved_slides: &[] };
        hit(&scene, &|_| true, at.0, at.1)
    }

    fn at(chart: &Chart, x: i32, y: i32) -> Option<Hit> {
        probe(chart, &Selection::default(), false, 0, (x, y))
    }

    #[test]
    fn narrow_note_is_reached_before_the_wide_note_under_it() {
        let narrow = note(NoteKind::Tap, LongAttr::None, 1000, 2, 2);
        let wide = note(NoteKind::Tap, LongAttr::None, 1000, 0, 8);
        let chart = chart(vec![narrow, wide]);
        assert_eq!(at(&chart, 538, 456), Some(Hit::Note(NotePath::root(0))));
        assert_eq!(at(&chart, 600, 448), Some(Hit::Note(NotePath::root(1))));
        assert_eq!(at(&chart, 538, 457), None);
    }

    #[test]
    fn hidden_kinds_are_out_of_reach() {
        let chart = chart(vec![note(NoteKind::Tap, LongAttr::None, 1000, 2, 2)]);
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
        let chart = chart(vec![note(NoteKind::Tap, LongAttr::None, 1000, 2, 2)]);
        let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
        assert_eq!(probe(&chart, &selection, false, 0, (540, 452)), Some(Hit::Frame));
        assert_eq!(probe(&chart, &selection, false, 0, (547, 446)), Some(Hit::FrameTop));
        assert_eq!(probe(&chart, &selection, false, 0, (547, 458)), Some(Hit::FrameBottom));
        assert_eq!(probe(&chart, &selection, true, 0, (540, 452)), Some(Hit::Note(NotePath::root(0))));
    }

    #[test]
    fn slide_is_reached_at_its_nodes_and_on_its_body() {
        let mut slide = note(NoteKind::Slide, LongAttr::Begin, 0, 0, 4);
        slide.children.push(note(NoteKind::Slide, LongAttr::End, 2000, 8, 4));
        let chart = chart(vec![slide]);
        assert_eq!(at(&chart, 510, 552), Some(Hit::Note(NotePath::root(0))));
        assert_eq!(at(&chart, 666, 352), Some(Hit::Note(NotePath::root(0).child(0))));
        // Half way up the body runs from lane 4 to lane 8.
        assert_eq!(at(&chart, 600, 452), Some(Hit::Body(NotePath::root(0))));
        assert_eq!(at(&chart, 500, 452), None);
    }

    #[test]
    fn air_is_reached_at_its_arrow_above_the_note() {
        let mut tap = note(NoteKind::Tap, LongAttr::None, 1000, 4, 4);
        tap.children.push(note(NoteKind::Air, LongAttr::None, 1000, 4, 4));
        let chart = chart(vec![tap]);
        assert_eq!(at(&chart, 598, 430), Some(Hit::Note(NotePath::root(0).child(0))));
        assert_eq!(at(&chart, 598, 452), Some(Hit::Note(NotePath::root(0))));
        // The arrow is 46 pixels wide.
        assert_eq!(at(&chart, 622, 430), None);
    }

    #[test]
    fn air_slide_is_reached_in_the_side_view() {
        let mut begin = note(NoteKind::AirSlide, LongAttr::Begin, 1000, 4, 4);
        begin.height = 180;
        let mut end = note(NoteKind::AirSlide, LongAttr::End, 2000, 4, 4);
        end.height = 180;
        begin.children.push(end);
        let mut tap = note(NoteKind::Tap, LongAttr::None, 1000, 4, 4);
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
        let mut begin = note(NoteKind::AirHold, LongAttr::Begin, 1000, 4, 4);
        begin.children.push(note(NoteKind::AirHold, LongAttr::End, 2000, 4, 4));
        let mut tap = note(NoteKind::Tap, LongAttr::None, 1000, 4, 4);
        tap.children.push(begin);
        // A second note that lies on the center line of the AIR-HOLD.
        let chart = chart(vec![tap, note(NoteKind::Tap, LongAttr::None, 1500, 4, 4)]);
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
        assert_eq!(reached(Group::AirHold), Some(Hit::Body(NotePath::root(0).child(0))));
    }

    #[test]
    fn curved_slide_handles_come_after_the_frame_and_before_notes() {
        let chart = chart(vec![note(NoteKind::Tap, LongAttr::None, 1000, 0, 2)]);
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
        let begin = Hit::CurvedSlide { index: 0, handle: Handle::Anchor(0), offset: (5, 5) };
        assert_eq!(reached(&Selection::default()), Some(begin));
        let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
        assert_eq!(reached(&selection), Some(Hit::Frame));
    }

    #[test]
    fn events_are_reached_at_their_labels() {
        let mut chart = chart(Vec::new());
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(1000), bpm: 120.0 });
        chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(2000), speed: 1.0 });
        let none = Selection::default();
        assert_eq!(at(&chart, 778, 440), Some(Hit::Event(Object::Bpm(0))));
        assert_eq!(at(&chart, 778, 452), None);
        assert_eq!(probe(&chart, &none, false, 0, (830, 340)), None);
        assert_eq!(probe(&chart, &none, false, 1, (830, 340)), Some(Hit::Event(Object::ScrollSpeed(0))));
    }

    #[test]
    fn marquee_pixel_rect_selects_enclosed_events() {
        use margrete_model::{NoteSpeedChange, TimeSignature};
        let mut chart = chart(Vec::new());
        chart.events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 });
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(1000), bpm: 120.0 });
        chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 0, tick: Tick(1000), speed: 1.0 });
        chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(1000), speed: 2.0 });
        chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(1000), speed: 1.5 });
        let layout = layout();
        // Whole view covering left and right event columns from tick 0..2000.
        let all = events_in_rect(&chart, &layout, 0, (0, layout.y(2000), 1000, layout.y(0)));
        assert_eq!(all, vec![Object::ScrollSpeed(0), Object::TimeSignature(0), Object::Bpm(0), Object::NoteSpeed(0)]);
        // Active timeline 1 picks only scroll speed 1.
        let tl1 = events_in_rect(&chart, &layout, 1, (layout.lanes.1 + 50, layout.y(1500), layout.lanes.1 + 100, layout.y(500)));
        assert_eq!(tl1, vec![Object::ScrollSpeed(1)]);
        // Partial overlap of a BPM label (width 50) does not select it.
        let partial =
            events_in_rect(&chart, &layout, 0, (layout.lanes.1 + 10, layout.y(1500), layout.lanes.1 + 60, layout.y(500)));
        assert_eq!(partial, Vec::new());
    }
}
