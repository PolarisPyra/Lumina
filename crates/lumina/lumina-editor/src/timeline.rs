//! Painting of the chart view, following Margrete's Direct2D renderer (`FUN_14000d380`).
//!
//! `docs/rendering.md` lists what each layer is ported from and which geometry is still
//! provisional.

// Rust guideline compliant 2026-10-09

#![expect(
    clippy::cast_precision_loss,
    reason = "pixel coordinates are far below the 2^24 limit of f32"
)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, Background, BorderStyle, Bounds, ContentMask, Corners, Font, Hsla, PathBuilder, Pixels,
    Point, RenderImage, Rgba, ShapedLine, TextRun, Window, fill, font, linear_color_stop,
    linear_gradient, point, px, quad, size,
};
use chunithm_fumen::model::{
    AirCrushColor, CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Chart, Direction, ExAttribute, FIELD_LANES,
    LongAttribute, MAX_AIR_HEIGHT, Note, NoteKind, ObjectId, PathPoint, TICKS_PER_BAR, Tick,
    slide_path,
};

use lumina_editing::{Detached, Object, Selection, commands};

use crate::curved_slide::{CurvedSlide, Handle};
use crate::fonts::UI_FONT;
use crate::hit::ImageEnd;
use crate::layout::Layout;
use crate::note_filter::NoteFilter;
use crate::palette::{self, colorref};

/// Font of the bar numbers and time signatures. Margrete uses MS Gothic; the port draws all
/// its text in Inter (see [`crate::fonts`]).
const LABEL_FONT: &str = UI_FONT;
/// Size of [`LABEL_FONT`] (`DAT_140398770`).
const LABEL_SIZE: f32 = 12.0;
/// Font of the bookmark names; the original leaves the family of this format to the system.
const BOOKMARK_FONT: &str = UI_FONT;
/// How far above its row the box of a label starts (`0x10`).
const LABEL_RISE: f32 = 16.0;
/// Gap between the right edge of a bar number and the lanes (box of 64 at `-0x44`).
const BAR_NUMBER_GAP: f32 = 4.0;
/// Gap between the right edge of a time signature and the lanes (box of 64 at `-0x64`).
const SIGNATURE_GAP: f32 = 36.0;
/// Width and height of a breaking marker, left of the lanes (`0x40`, `4`).
const BREAKING_MARKER: (f32, f32) = (64.0, 4.0);
/// Height of the rectangle that selects an event label (`0x14`).
const SELECTED_LABEL_HEIGHT: f32 = 20.0;
/// Left and right edge of the rectangle that selects a time signature, left of the lanes.
const SELECTED_SIGNATURE: (f32, f32) = (86.0, 32.0);
/// How far the highlight of a selected object extends beyond its rectangle.
const SELECTED_MARGIN: f32 = 2.0;
/// Corner radius of that highlight, and width of the dark frame around the whole selection
/// (`DAT_1403986f0`).
const SELECTION_FRAME: f32 = 3.0;
/// Half size of the handles on the frame around the selection.
const SELECTION_HANDLE: f32 = 4.0;
/// Gap between the left edge of a note and its direction label (`DAT_14039875c`).
const DIRECTION_LABEL_INSET: f32 = 6.0;
/// Width of one column of event labels, right of the lanes (`0x32`).
const EVENT_COLUMN: f32 = 50.0;
/// Width of the right-aligned box of an event label (`DAT_1403987b4`).
const EVENT_LABEL_WIDTH: f32 = 46.0;
/// Length of the line joining a bookmark flag to the lanes (`0x14`).
const BOOKMARK_STEM: f32 = 20.0;
/// Length of a bookmark flag, tip included (`0x50 - 0x14`).
const BOOKMARK_LENGTH: f32 = 60.0;
/// Half height of a bookmark flag, also the length of its tip.
const BOOKMARK_HALF_HEIGHT: f32 = 8.0;
/// Inset of a bookmark name from the left edge of its flag.
const BOOKMARK_INSET: f32 = 2.0;
/// Width of the box bookmark names are clipped to.
const BOOKMARK_NAME_WIDTH: f32 = 48.0;
/// Left and right edge of the handles of a reference image, right of the lanes (`10`, `0x14`).
const IMAGE_HANDLE: (f32, f32) = (10.0, 20.0);
/// Inner and outer distance of an end handle from its row (`0x14`, `10`).
const IMAGE_END_HANDLE: (f32, f32) = (20.0, 10.0);
/// Distance of the middle handle from both rows (`0x1e`).
const IMAGE_MIDDLE_INSET: f32 = 30.0;
/// Height in pixels a reference image must exceed to get a middle handle (`0x3c`).
const IMAGE_MIDDLE_MIN: i32 = 60;
/// Height in pixels a reference image must exceed to get a line in its middle handle (`0x50`).
const IMAGE_LINE_MIN: i32 = 80;
/// What the line in the middle handle is shorter than the handle by, and its longest length.
const IMAGE_LINE: (f32, f32) = (20.0, 60.0);

/// Half the height of a note (`DAT_1403986f0`).
const NOTE_HALF_HEIGHT: f32 = 3.0;
/// Corner radius of a note (`DAT_140398690`).
const NOTE_RADIUS: f32 = 2.0;
/// Half the diagonal of the curve control diamond.
const DIAMOND: f32 = 6.0;
/// What the highlight of a FLICK is narrower by (`DAT_140398670`).
const FLICK_HIGHLIGHT: f64 = 0.75;
/// Share of a note's width its highlight and AIR arrow take, by note width (`DAT_140348d60`).
const INNER_WIDTH: [f32; 17] = [
    0.0, 0.4, 0.5, 0.63, 0.69, 0.7, 0.7, 0.73, 0.75, 0.765, 0.78, 0.795, 0.81, 0.825, 0.84, 0.855,
    0.87,
];

/// Heights of the AIR arrow outline above its note (`DAT_140398764` and following).
const AIR_BASE: f32 = 8.0;
const AIR_NOTCH: f32 = 18.0;
const AIR_SHOULDER: f32 = 32.0;
const AIR_TIP: f32 = 42.0;
/// Horizontal lean of a diagonal AIR arrow, and the height it is reached over.
const AIR_LEAN: f32 = 18.0;
const AIR_LEAN_HEIGHT: f32 = 34.0;
/// Lean of a diagonal arrow at the notch and at the shoulder.
const AIR_LEAN_NOTCH: f32 = 10.0;
const AIR_LEAN_SHOULDER: f32 = 24.0;
/// Extra tip shift of a diagonal arrow per lane of width (`DAT_140398640`).
const AIR_TIP_SHIFT: f32 = 1.5;

/// Lanes of the extended field (`0x30`).
const EXTENDED_LANES: i32 = 48;

/// Tallest AIR position, the right edge of the side view (`DAT_1403987f0`).
const SIDE_MAX_HEIGHT: i32 = 360;
/// Distance between the lines of the side view (`0x28`).
const SIDE_STEP: usize = 40;
/// Height of the second emphasized line of the side view (`0x50`).
const SIDE_EMPHASIS: i32 = 80;

/// Half the width of an AIR-HOLD bar, an AIR-SLIDE center and an AIR long-note node (`DAT_140398690`).
const AIR_HALF_WIDTH: f32 = 2.0;
/// What the band of an AIR-SLIDE is narrower by on each side (`DAT_140398640`).
const AIR_SLIDE_INSET: f32 = 1.5;
/// Width of the AIR-CRUSH line along the y axis and of the side-view lines (`DAT_140398690`).
const AIR_LINE_WIDTH: f32 = 2.0;
/// Half the size of the square marking a node in the side view (`DAT_140398728`).
const SIDE_MARKER: f32 = 4.0;
/// Height units per path height unit (`DAT_140398780`).
const HEIGHT_SCALE: f32 = 16.0;
/// Lanes of the field, which a lane position is divided by for its place across the view.
const LANES: f64 = 16.0;
const LANES_SINGLE: f32 = 16.0;
/// Widest note, in lanes, and the number of lists that sort notes by their width from 0 up.
const WIDEST_NOTE: i32 = 16;
const WIDTH_BUCKETS: usize = 17;
const WIDEST_BUCKET: usize = 16;
/// What the pixel width of an AIR arrow is divided by for the most its tip may shift.
const AIR_TIP_SHIFT_DIVISOR: i32 = 8;
/// Whether an AIR-CRUSH / AIR-STRING variation byte represents a colorless (invisible-line) note.
const fn is_crush_colorless(variation: u8) -> bool {
    variation == CRUSH_COLOUR_NONE || variation == AirCrushColor::None as u8
}

/// Opacity of a `DCM` (`NoteSpeedChange` with `duration > 0`) span bar along column 2.
const DCM_SPAN_ALPHA: f32 = 0.65;
/// Width of the vertical `DCM` span bar and horizontal end caps in pixels.
const DCM_SPAN_WIDTH: f32 = 3.0;
const DCM_CAP_WIDTH: f32 = 8.0;

/// Smallest frame around a selection, in pixels, that shows its side and corner handles.
mod frame_handle {
    /// Handles of a full frame.
    pub const COUNT: usize = 8;
    /// A frame this wide has side handles at any height.
    pub const SIDES_WIDTH: f32 = 40.0;
    /// A narrower frame needs both of these for its side handles.
    pub const SIDES_NARROW_WIDTH: f32 = 16.0;
    pub const SIDES_HEIGHT: f32 = 18.0;
    pub const CORNERS_WIDTH: f32 = 28.0;
    pub const CORNERS_HEIGHT: f32 = 24.0;
}

/// Where text is painted only to rasterize its glyphs, out of view.
const OUT_OF_VIEW: f32 = -1000.0;
/// Opacity of the expanded SLIDE judging area, as a share of the note's.
const JUDGING_AREA_OPACITY: f32 = 0.35;
/// Opacity of the ribbon of a linked copy, as a share of the edited slide's: AIR-SLIDE and SLIDE.
const AIR_COPY_OPACITY: f32 = 0.7;
const COPY_OPACITY: f32 = 0.75;

/// The Curved SLIDE editor's marks.
mod curve_editor {
    /// Half the height of the bar that marks a step.
    pub const STEP_BAR_HALF_HEIGHT: f32 = 2.0;
    /// Colours of a tangent handle, of one broken off its twin, and of a linked copy's grips,
    /// as `COLORREF`s.
    pub const TANGENT: u32 = 0x0040_b8ff;
    pub const BROKEN_TANGENT: u32 = 0x00ff_9838;
    pub const COPY: u32 = 0x00c0_80ff;
    /// Width of the line from an anchor to its tangent handle.
    pub const TANGENT_ARM_WIDTH: f32 = 1.5;
}

/// The live preview of a preset under the pointer.
mod preset_preview {
    /// Most points an AIR preset may have for each to get a box.
    pub const MAX_BOXES: usize = 48;
    pub const FILL_OPACITY: f32 = 0.35;
    pub const EDGE_OPACITY: f32 = 0.9;
    /// Lanes the anchor may be off a whole lane and still be drawn on its line.
    pub const WHOLE_LANE_TOLERANCE: f32 = 1e-4;
    pub const CROSSHAIR_VERTICAL_OPACITY: f32 = 0.45;
    pub const CROSSHAIR_HORIZONTAL_OPACITY: f32 = 0.65;
    /// The box at the anchor.
    pub const ANCHOR_HALF_SIZE: f32 = 5.0;
    pub const ANCHOR_RADIUS: f32 = 2.0;
    pub const ANCHOR_FILL_OPACITY: f32 = 0.25;
    pub const ANCHOR_BORDER: f32 = 1.5;
    pub const ANCHOR_BORDER_OPACITY: f32 = 0.95;
}

/// The red box over a note a brush would replace or remove.
mod ghost_mark {
    pub const FILL_OPACITY: f32 = 0.35;
    pub const BORDER: f32 = 2.0;
}

/// What a Curved SLIDE's outline is inside its lane edges by (`FUN_1400a1130`).
const CURVED_INSET: f32 = 1.5;
/// Half the width of a Curved SLIDE's center line.
const CURVED_CENTER: f32 = 2.0;
/// Radius of the round width handle of a Curved SLIDE (`5`).
const CURVED_KNOB: f32 = 5.0;
/// Top left corner of the image in a symmetry box from the box's center; the image is a
/// toolbar image, 16 by 15 pixels.
const CURVED_ICON: (i32, i32) = (-8, -8);

/// Translucent preview note drawn under the pointer when `GhostNote` is enabled (`app + 0x202`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GhostNote {
    /// Note kind to preview.
    pub kind: NoteKind,
    /// AIR direction when `kind == NoteKind::Air`.
    pub direction: Direction,
    /// Left lane of the preview note; negative or past 16 on an extended field.
    pub x: i32,
    /// Width in lanes (`1..=16`).
    pub width: i32,
    /// Snapped tick of the preview note.
    pub tick: i32,
}

/// Opacity of the translucent ghost-note preview ("半透明オブジェクト").
const GHOST_ALPHA: f32 = 0.5;

/// Live placement preview for Slide Presets and AIR Shapes: crosshair anchor + sampled paths.
#[derive(Debug, Clone)]
pub struct PresetPreview {
    /// Snapped anchor lane (fractional, e.g. `7.5` for center of lane 7, `8.0` for field center).
    pub anchor_lane: f32,
    /// Snapped anchor tick.
    pub anchor_tick: i32,
    /// `true` for AIR-CRUSH shapes (magenta/colored trace lines), `false` for SLIDE presets (cyan).
    pub is_air: bool,
    /// Preview paths of sampled points with their AIR-CRUSH color variation.
    pub paths: Vec<crate::air_shapes::ColoredCrush>,
}

/// What the view shows besides the chart itself.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Tick of the cursor line.
    pub cursor: i32,
    /// Timeline being edited; notes of other timelines are dimmed.
    pub timeline: i32,
    /// Whether SLIDE control points are drawn ("Visible Control Notes").
    pub control_notes: bool,
    /// Whether the expanded SLIDE judging area is drawn (`View > Display SLIDE judging area`, `33051`).
    pub slide_judging_area: bool,
    /// Translucent ghost preview note under the Pen cursor when `GhostNote` is enabled.
    pub ghost_note: Option<GhostNote>,
    /// Two opposite corners, as lane and tick, of the rectangle the Select tool drags out.
    pub marquee: Option<[(f32, i32); 2]>,
    /// How the selection is being dragged; its highlights are drawn where the drag puts them.
    pub drag: Drag,
    /// Reference image handle under the pointer, by image index, with the end it is on or
    /// `None` for the middle handle; highlighted while the Pen or the Eraser is active.
    pub hot_image: Option<(usize, Option<ImageEnd>)>,
    /// The Visible Notes filter; notes of a hidden kind are dimmed like other timelines.
    pub filter: NoteFilter,
    /// Rectangle of the note under the pointer in the Front View, framed here (port only).
    pub linked: Option<Rectangle>,
    /// `EnableAntialias`: whether corners keep their fractional positions (antialiased), or snap
    /// to whole pixels, which draws the edges crisp as Direct2D's aliased mode did.
    pub antialias: bool,
}

/// Interval entry for one root note in [`NoteIndex`].
#[derive(Debug, Clone, Copy)]
struct NoteSpan {
    min_tick: i32,
    max_tick: i32,
    prefix_max_end: i32,
    index: usize,
}

/// Cached Bézier trajectory map keyed by `(note_id, extended_field)`.
type SlidePathCache = HashMap<(ObjectId, bool), Rc<[PathPoint]>>;

/// Spatial tick-interval index over `Chart::notes`, rebuilt only when the chart mutates.
///
/// Queries `[bottom_tick, top_tick]` in $O(\log N + K)$ instead of $O(N)$ using binary search on
/// `min_tick` plus a prefix-maximum `max_tick` early exit. Also caches computed [`slide_path`]
/// trajectories per note so rendering and hit-testing do not re-evaluate Bézier curves every frame.
#[derive(Debug, Clone, Default)]
pub struct NoteIndex {
    entries: Vec<NoteSpan>,
    max_tick: i32,
    slide_paths: RefCell<SlidePathCache>,
}

impl NoteIndex {
    /// Builds an interval index for `notes`.
    #[must_use]
    pub fn build(notes: &[Note]) -> Self {
        fn span_of(note: &Note) -> (i32, i32) {
            let mut min_t = note.tick.0;
            let mut max_t = note.tick.0;
            for child in &note.children {
                let (cmin, cmax) = span_of(child);
                min_t = min_t.min(cmin);
                max_t = max_t.max(cmax);
            }
            (min_t, max_t)
        }
        let mut entries: Vec<NoteSpan> = notes
            .iter()
            .enumerate()
            .map(|(index, note)| {
                let (min_tick, max_tick) = span_of(note);
                NoteSpan {
                    min_tick,
                    max_tick,
                    prefix_max_end: max_tick,
                    index,
                }
            })
            .collect();
        entries.sort_unstable_by_key(|e| (e.min_tick, e.index));
        let mut running_max = i32::MIN;
        for entry in &mut entries {
            running_max = running_max.max(entry.max_tick);
            entry.prefix_max_end = running_max;
        }
        let max_tick = if entries.is_empty() {
            0
        } else {
            running_max.max(0)
        };
        Self {
            entries,
            max_tick,
            slide_paths: RefCell::new(HashMap::new()),
        }
    }

    /// Maximum tick across all indexed notes (or `0` when empty).
    #[must_use]
    pub const fn max_tick(&self) -> i32 {
        self.max_tick
    }

    /// Returns the cached [`slide_path`] for `note`, computing and storing it on first access.
    #[must_use]
    pub fn slide_path(&self, note: &Note, extended_field: bool) -> Rc<[PathPoint]> {
        let key = (note.id, extended_field);
        if let Some(cached) = self.slide_paths.borrow().get(&key) {
            return Rc::clone(cached);
        }
        let path: Rc<[PathPoint]> = Rc::from(slide_path(note, extended_field));
        self.slide_paths.borrow_mut().insert(key, Rc::clone(&path));
        path
    }

    /// Returns the original root indices of all notes whose `[min_tick, max_tick]` overlaps
    /// `[bottom_tick, top_tick]`, sorted in ascending chart order.
    #[must_use]
    pub fn query(&self, bottom_tick: i32, top_tick: i32) -> Vec<usize> {
        let upper = self.entries.partition_point(|e| e.min_tick <= top_tick);
        let mut out = Vec::new();
        for entry in self.entries[..upper].iter().rev() {
            if entry.prefix_max_end < bottom_tick {
                break;
            }
            if entry.max_tick >= bottom_tick {
                out.push(entry.index);
            }
        }
        out.sort_unstable();
        out
    }
}

/// Pre-bucketed visible notes sorted by width (1..=16) so the two note passes avoid 64× full scans.
struct VisibleBuckets {
    long_by_width: [Vec<usize>; WIDTH_BUCKETS],
    short_by_width: [Vec<usize>; WIDTH_BUCKETS],
    clicks: Vec<usize>,
}

impl VisibleBuckets {
    fn build(chart: &Chart, visible: &[usize], hidden: &[ObjectId], layout: &Layout) -> Self {
        let mut long_by_width: [Vec<usize>; WIDTH_BUCKETS] = Default::default();
        let mut short_by_width: [Vec<usize>; WIDTH_BUCKETS] = Default::default();
        let mut clicks = Vec::new();
        let (bottom, top) = (layout.bottom_tick, layout.top_tick());
        for &index in visible {
            let note = &chart.notes[index];
            if !hidden.is_empty() && hidden.contains(&note.id) {
                continue;
            }
            match note.kind {
                NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide => {
                    if (1..=WIDEST_NOTE).contains(&note.width)
                        && note.tick.0 <= top
                        && last_long_child(note, hidden)
                            .is_some_and(|last| last.tick.0 >= bottom)
                    {
                        long_by_width[note.width as usize].push(index);
                    }
                }
                NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage => {
                    if (1..=WIDEST_NOTE).contains(&note.width) && layout.shows(note.tick.0) {
                        short_by_width[note.width as usize].push(index);
                    }
                }
                NoteKind::Click if layout.shows(note.tick.0) => {
                    clicks.push(index);
                }
                _ => {}
            }
        }
        Self {
            long_by_width,
            short_by_width,
            clicks,
        }
    }
}

/// Visits `note` and its descendants in pre-order, skipping any subtree whose root id is in `hidden`.
fn walk_unhidden(note: &Note, hidden: &[ObjectId], visit: &mut impl FnMut(&Note)) {
    if !hidden.is_empty() && hidden.contains(&note.id) {
        return;
    }
    visit(note);
    for child in &note.children {
        walk_unhidden(child, hidden, visit);
    }
}

/// Returns the last child of a note not in `hidden`.
fn last_unhidden<'a>(children: &'a [Note], hidden: &[ObjectId]) -> Option<&'a Note> {
    if hidden.is_empty() {
        children.last()
    } else {
        children.iter().rev().find(|c| !hidden.contains(&c.id))
    }
}

/// Returns the last unhidden child belonging to the same long-note chain (`child.kind == note.kind`),
/// falling back to [`last_unhidden`] if none share `note.kind`.
fn last_long_child<'a>(note: &'a Note, hidden: &[ObjectId]) -> Option<&'a Note> {
    note.children
        .iter()
        .rev()
        .find(|c| c.kind == note.kind && (hidden.is_empty() || !hidden.contains(&c.id)))
        .or_else(|| last_unhidden(&note.children, hidden))
}

/// Direction label shown above ExTAP, FLICK, and Ex-head HOLD/HEAVEN-HOLD/SLIDE notes.
fn ex_direction_label(note: &Note) -> Option<&'static str> {
    let is_ex_long = matches!(
        note.kind,
        NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide
    ) && note.long_attribute == LongAttribute::Begin
        && note.ex_attribute == ExAttribute::ExJudge;
    if note.kind == NoteKind::Flick {
        return match note.direction {
            Direction::Left => Some("L"),
            Direction::Right => Some("R"),
            _ => None,
        };
    }
    if note.kind != NoteKind::ExTap && !is_ex_long {
        return None;
    }
    Some(match note.direction {
        Direction::Down => "D",
        Direction::Center => "C",
        Direction::Left => "L",
        Direction::Right => "R",
        Direction::RotateLeft => "RL",
        Direction::RotateRight => "RR",
        Direction::InOut => "IO",
        Direction::OutIn => "OI",
        _ => "U",
    })
}

/// One CHUNITHM `.c2s` barline generated from `c2s_met_events` (`chusanApp.exe:0x0122992c`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct C2sBarLine {
    tick: i32,
    bar: i32,
    signature: Option<(i32, i32)>,
    beats: Vec<i32>,
}

/// Generates CHUNITHM `.c2s` barlines and beat ticks from `c2s_met_events` up to `top_tick`,
/// matching `chusanApp.exe:0x0122992c` (including `MET ... 0` barline suppression and mid-bar resets).
fn c2s_bar_lines(meters: &[(Tick, i32, i32)], top_tick: i32) -> Vec<C2sBarLine> {
    let mut out = Vec::new();
    let end_limit = top_tick.saturating_add(TICKS_PER_BAR);
    let mut bar = 0_i32;
    for (index, &(met_tick, numerator, denominator)) in meters.iter().enumerate() {
        let start_t = met_tick.0.max(0);
        if start_t > top_tick {
            break;
        }
        let limit_t = meters
            .get(index + 1)
            .map_or(end_limit, |&(next_t, _, _)| next_t.0);
        let emit_beats = |bar_start: i32, num: i32, den: i32, limit: i32| -> Vec<i32> {
            if num <= 1 || den <= 0 {
                return Vec::new();
            }
            (1..num)
                .map(|beat| bar_start.saturating_add((i64::from(beat) * i64::from(TICKS_PER_BAR) / i64::from(den)) as i32))
                .take_while(|&bt| bt < limit && bt <= top_tick)
                .collect()
        };
        let beats = if numerator > 0 && denominator > 0 {
            emit_beats(start_t, numerator, denominator, limit_t)
        } else {
            Vec::new()
        };
        out.push(C2sBarLine {
            tick: start_t,
            bar,
            signature: Some((numerator, denominator)),
            beats,
        });
        if numerator > 0 && denominator > 0 {
            let step = ((i64::from(TICKS_PER_BAR) * i64::from(numerator)) / i64::from(denominator))
                .max(1) as i32;
            let mut t = start_t.saturating_add(step);
            while t < limit_t && t <= top_tick {
                bar += 1;
                out.push(C2sBarLine {
                    tick: t,
                    bar,
                    signature: None,
                    beats: emit_beats(t, numerator, denominator, limit_t),
                });
                t = t.saturating_add(step);
            }
        }
        if limit_t > start_t {
            bar += 1;
        }
    }
    out
}

/// Paints `chart` and the highlights of `selection` into `bounds`.
///
/// `images` holds the bitmap of each reference image of `chart`, in order. The images of the
/// symmetry boxes of `curved_slides` are left to the caller, see [`curved_slide_icons`].
/// The notes `hidden` (being re-edited as Curved SLIDEs) are left out, but for the selection;
/// `ghosts` are drawn translucent over the chart, the marked ones under a red box (the note
/// brush's notes while it drags).
#[expect(
    clippy::too_many_arguments,
    reason = "everything the original reads from its view and document"
)]
pub fn paint(
    chart: &Chart,
    note_index: Option<&NoteIndex>,
    images: &[Option<Arc<RenderImage>>],
    curved_slides: &[CurvedSlide],
    hidden: &[ObjectId],
    preset_preview: Option<&PresetPreview>,
    ghosts: &[(GhostNote, bool)],
    selection: &Selection,
    layout: &Layout,
    options: Options,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    context: &mut App,
) {
    let visible: Vec<usize> = match note_index {
        Some(index) => index.query(layout.bottom_tick, layout.top_tick()),
        None => (0..chart.notes.len()).collect(),
    };
    let buckets = VisibleBuckets::build(chart, &visible, hidden, layout);
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let mut painter = Painter {
            origin: bounds.origin,
            size,
            layout,
            options,
            note_index,
            hidden,
            window,
            context,
        };
        painter.rectangle(0.0, 0.0, size.0, size.1, color(palette::BACKGROUND));
        painter.reference_images(chart, images);
        painter.grid(chart);
        painter.bookmarks(chart);
        painter.event_labels(chart);
        painter.image_handles(chart);
        painter.bodies(chart, &visible);
        for editing in [false, true] {
            painter.notes(chart, &visible, &buckets, editing);
        }
        for slide in curved_slides {
            painter.curved_slide(slide);
        }
        painter.direction_labels(chart, &visible);
        painter.timeline_badges(chart, &visible);
        if let Some(ghost) = options.ghost_note {
            painter.ghost(ghost);
        }
        for &(ghost, marked) in ghosts {
            painter.ghost(ghost);
            if marked {
                painter.ghost_mark(ghost);
            }
        }
        if let Some(preview) = preset_preview {
            painter.preset_preview(preview);
        }
        painter.cursor_line();
        painter.selection(chart, selection);
        painter.linked();
        painter.marquee();
    });
}

/// Left, top, right and bottom of a rectangle in the view.
pub type Rectangle = (f32, f32, f32, f32);

/// How the selection is being dragged or scaled (view `+0x108` to `+0x118`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    /// Lanes dragged (`+0x110`).
    pub lanes: i32,
    /// Ticks dragged (`+0x114`).
    pub ticks: i32,
    /// Tick the scale holds in place (`+0x10c`).
    pub anchor: i32,
    /// Scale in time (`+0x118`); 1 for a move.
    pub scale: f32,
}

impl Default for Drag {
    fn default() -> Self {
        Self {
            lanes: 0,
            ticks: 0,
            anchor: 0,
            scale: 1.0,
        }
    }
}

impl Drag {
    /// Where the drag puts `tick` (`FUN_1400aa860`).
    #[must_use]
    pub fn tick(self, tick: i32) -> i32 {
        commands::scale_tick(tick, self.anchor, self.scale) + self.ticks
    }
}

/// Rectangle `object` occupies in the view (`FUN_14000f570`), or `None` when it is not in `chart`.
///
/// `drag` is how the selection is being dragged. Notes follow it both ways and BPM,
/// scroll-speed and note-speed changes in time; time signatures do not move.
pub fn object_rectangle(chart: &Chart, layout: &Layout, object: &Object, drag: Drag) -> Option<Rectangle> {
    let events = &chart.events;
    let shape = match object {
        Object::Note(path) => Shape::Note(path.get(&chart.notes)?),
        Object::Bpm(index) => Shape::Bpm(events.bpm_changes.get(*index)?.tick),
        Object::ScrollSpeed(index) => Shape::ScrollSpeed(events.scroll_speeds.get(*index)?.tick),
        Object::NoteSpeed(index) => Shape::NoteSpeed(events.note_speeds.get(*index)?.tick),
        Object::TimeSignature(index) => Shape::TimeSignature(events.time_signatures.get(*index)?.bar),
    };
    Some(shape_rectangle(chart, layout, shape, drag))
}

/// Rectangle of a selected object that is no longer in `chart`, where it last was.
fn detached_rectangle(chart: &Chart, layout: &Layout, object: &Detached, drag: Drag) -> Rectangle {
    let shape = match object {
        Detached::Note(note) => Shape::Note(note),
        Detached::Bpm(e) => Shape::Bpm(e.tick),
        Detached::ScrollSpeed(e) => Shape::ScrollSpeed(e.tick),
        Detached::NoteSpeed(e) => Shape::NoteSpeed(e.tick),
        Detached::TimeSignature(e) => Shape::TimeSignature(e.bar),
    };
    shape_rectangle(chart, layout, shape, drag)
}

/// What the rectangle of a selected object depends on.
#[derive(Clone, Copy)]
enum Shape<'a> {
    Note(&'a Note),
    Bpm(Tick),
    ScrollSpeed(Tick),
    NoteSpeed(Tick),
    TimeSignature(i32),
}

fn shape_rectangle(chart: &Chart, layout: &Layout, shape: Shape<'_>, drag: Drag) -> Rectangle {
    let events = &chart.events;
    let (lanes_left, lanes_right) = (layout.lanes.0 as f32, layout.lanes.1 as f32);
    let label = |left: f32, right: f32, tick: i32| {
        let y = layout.y(tick) as f32;
        (left, y - SELECTED_LABEL_HEIGHT, right, y)
    };
    let column = |index: f32| lanes_right + index * EVENT_COLUMN;
    match shape {
        Shape::Note(note) => {
            let y = layout.y(drag.tick(note.tick.0)) as f32;
            let x = |lane: i32| layout.x(f64::from(lane + drag.lanes) / LANES).round() as f32;
            let (left, right) = if note.kind == NoteKind::Click {
                (lanes_left, lanes_right)
            } else {
                (x(note.x), x(note.x + note.width))
            };
            (left, y - NOTE_HALF_HEIGHT, right, y + NOTE_HALF_HEIGHT)
        }
        Shape::Bpm(tick) => label(column(0.0), column(1.0), drag.tick(tick.0)),
        Shape::ScrollSpeed(tick) => label(column(1.0), column(2.0), drag.tick(tick.0)),
        Shape::NoteSpeed(tick) => label(column(2.0), column(3.0), drag.tick(tick.0)),
        Shape::TimeSignature(bar) => label(
            lanes_left - SELECTED_SIGNATURE.0,
            lanes_left - SELECTED_SIGNATURE.1,
            events.bar_tick(bar).0,
        ),
    }
}

/// Rectangles of the selected objects that have an area, those no longer in the chart
/// included: Margrete draws every object its selection points to.
fn selected_rectangles<'a>(
    chart: &'a Chart,
    layout: &'a Layout,
    selection: &'a Selection,
    drag: Drag,
) -> impl Iterator<Item = Rectangle> + 'a {
    selection
        .iter()
        .filter_map(move |object| object_rectangle(chart, layout, object, drag))
        .chain(
            selection
                .detached()
                .map(move |object| detached_rectangle(chart, layout, object, drag)),
        )
        .filter(|&(left, top, right, bottom)| right > left && bottom > top)
}

/// Frame around everything selected, or `None` when nothing selected has an area.
///
/// Both the painter (`FUN_140017930`) and the hit test (`FUN_14001fc10`) use it.
pub fn selection_frame(
    chart: &Chart,
    layout: &Layout,
    selection: &Selection,
    drag: Drag,
) -> Option<Rectangle> {
    selected_rectangles(chart, layout, selection, drag).reduce(
        |(l, t, r, b), (left, top, right, bottom)| {
            (l.min(left), t.min(top), r.max(right), b.max(bottom))
        },
    )
}

/// One of the eight resize grabbers on the selection frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameHandle {
    /// Top-center handle (scales time upward from the first tick).
    Top,
    /// Bottom-center handle (scales time downward from the last tick).
    Bottom,
    /// Left-center handle (scales lanes leftward from the right edge).
    Left,
    /// Right-center handle (scales lanes rightward from the left edge).
    Right,
    /// Top-left corner handle (scales lanes and time together).
    TopLeft,
    /// Top-right corner handle (scales lanes and time together).
    TopRight,
    /// Bottom-left corner handle (scales lanes and time together).
    BottomLeft,
    /// Bottom-right corner handle (scales lanes and time together).
    BottomRight,
}

impl FrameHandle {
    /// Whether dragging this handle changes the horizontal lane span.
    #[must_use]
    pub const fn has_x(self) -> bool {
        !matches!(self, Self::Top | Self::Bottom)
    }

    /// Whether dragging this handle changes the vertical tick span.
    #[must_use]
    pub const fn has_y(self) -> bool {
        !matches!(self, Self::Left | Self::Right)
    }

    /// Whether this handle lies on the left edge (anchoring the right edge).
    #[must_use]
    pub const fn left(self) -> bool {
        matches!(self, Self::Left | Self::TopLeft | Self::BottomLeft)
    }

    /// Whether this handle lies on the bottom edge (anchoring the top/last tick).
    #[must_use]
    pub const fn bottom(self) -> bool {
        matches!(self, Self::Bottom | Self::BottomLeft | Self::BottomRight)
    }
}

/// Resize grabber positions `(handle, x, y)` for a selection frame `(left, top, right, bottom)`.
///
/// Shared between painting and hit-testing so visual squares and pointer hit zones stay aligned.
/// Side handles appear once the frame is at least 40px wide or 18px tall (with at least 16px
/// width); corner handles appear once it is at least 28×24px so handles never overlap on tiny
/// single-note selections.
#[must_use]
pub fn frame_handles((left, top, right, bottom): Rectangle) -> Vec<(FrameHandle, f32, f32)> {
    let cx = f32::midpoint(left, right).floor();
    let cy = f32::midpoint(top, bottom).floor();
    let (w, h) = (right - left, bottom - top);
    let mut handles = Vec::with_capacity(frame_handle::COUNT);
    handles.push((FrameHandle::Top, cx, top));
    handles.push((FrameHandle::Bottom, cx, bottom));
    if w >= frame_handle::SIDES_WIDTH || (w >= frame_handle::SIDES_NARROW_WIDTH && h >= frame_handle::SIDES_HEIGHT) {
        handles.push((FrameHandle::Left, left, cy));
        handles.push((FrameHandle::Right, right, cy));
    }
    if w >= frame_handle::CORNERS_WIDTH && h >= frame_handle::CORNERS_HEIGHT {
        handles.push((FrameHandle::TopLeft, left, top));
        handles.push((FrameHandle::TopRight, right, top));
        handles.push((FrameHandle::BottomLeft, left, bottom));
        handles.push((FrameHandle::BottomRight, right, bottom));
    }
    handles
}

fn color(bgr: u32) -> Hsla {
    colorref(bgr, 1.0)
}

/// Whether `note` is drawn with the notes being edited: it is on `timeline` and `filter`
/// shows its kind. The note layers draw the others first, dimmed.
fn edited(note: &Note, timeline: i32, filter: NoteFilter) -> bool {
    note.timeline == timeline && filter.shows(note.kind)
}

/// Whether white text is easier to read than black text on `bgr` (`FUN_1400024c0`).
///
/// Compares the WCAG contrast ratios of the two inks against the background.
fn contrasts_with_white(bgr: u32) -> bool {
    let channel = |shift: u32| {
        let value = f64::from((bgr >> shift) & 0xff) / 255.0;
        if value <= 0.039_28 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * channel(0) + 0.7152 * channel(8) + 0.0722 * channel(16);
    1.05 / (luminance + 0.05) > (luminance + 0.05) / 0.05
}

/// Center of a note as a fraction of the 16 lanes.
pub fn center_fraction(note: &Note) -> f64 {
    (f64::from(note.x) + f64::from(note.width) * 0.5) / LANES
}

/// Width in pixels of the highlight and the AIR arrow of a note.
pub fn inner_width(layout: &Layout, note: &Note) -> i32 {
    let share = INNER_WIDTH[note.width.clamp(0, WIDEST_NOTE) as usize];
    (((layout.lanes.1 - layout.lanes.0) * note.width) as f32 / LANES_SINGLE * share) as i32
}

fn is_long(kind: NoteKind) -> bool {
    matches!(
        kind,
        NoteKind::Hold
            | NoteKind::HeavenHold
            | NoteKind::Slide
            | NoteKind::AirHold
            | NoteKind::AirSlide
            | NoteKind::AirCrush
            | NoteKind::AirString
    )
}

struct Painter<'a> {
    origin: Point<Pixels>,
    /// Width and height of the view.
    size: (f32, f32),
    layout: &'a Layout,
    options: Options,
    note_index: Option<&'a NoteIndex>,
    hidden: &'a [ObjectId],
    window: &'a mut Window,
    context: &'a mut App,
}

impl Painter<'_> {
    fn is_hidden(&self, note: &Note) -> bool {
        !self.hidden.is_empty() && self.hidden.contains(&note.id)
    }

    fn cached_slide_path(&self, note: &Note, extended_field: bool) -> Rc<[PathPoint]> {
        match self.note_index {
            Some(index) => index.slide_path(note, extended_field),
            None => Rc::from(slide_path(note, extended_field)),
        }
    }

    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        // `EnableAntialias` off: every corner sits on a whole pixel, so the edges of the grid,
        // the notes and the cursor come out crisp, as Direct2D's aliased mode drew them.
        if self.options.antialias {
            point(self.origin.x + px(x), self.origin.y + px(y))
        } else {
            point(self.origin.x + px(x.round()), self.origin.y + px(y.round()))
        }
    }

    fn rectangle(
        &mut self,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        background: impl Into<Background>,
    ) {
        self.window.paint_quad(fill(
            Bounds::from_corners(self.at(left, top), self.at(right, bottom)),
            background,
        ));
    }

    /// Bounds of a one pixel outline around `left`..`right`, `top`..`bottom`.
    ///
    /// Direct2D centers the stroke on the edge, half of it outside the rectangle. GPUI shades a
    /// bordered quad at pixel centers, so an edge on a half pixel came out half drawn at the top
    /// and left and missing at the bottom and right, and the notes looked cut off. The outline
    /// is put on the whole pixels just before each edge instead, the pixels [`Self::hline`] and
    /// [`Self::vline`] fill for a line on that edge, so it lines up with the lane lines.
    fn outline(&self, left: f32, top: f32, right: f32, bottom: f32) -> Bounds<Pixels> {
        Bounds::from_corners(self.at(left - 1.0, top - 1.0), self.at(right, bottom))
    }

    /// A one pixel line centered on `y`, like a Direct2D line of width 1.
    fn hline(&mut self, left: f32, right: f32, y: f32, color: Hsla) {
        self.rectangle(left, y - 0.5, right, y + 0.5, color);
    }

    fn vline(&mut self, x: f32, color: Hsla) {
        self.rectangle(x - 0.5, 0.0, x + 0.5, self.layout.height as f32, color);
    }

    fn polygon(&mut self, points: &[(f32, f32)], background: impl Into<Background>) {
        let mut builder = PathBuilder::fill();
        self.trace(&mut builder, points);
        builder.close();
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, background);
        }
    }

    fn polyline(&mut self, points: &[(f32, f32)], closed: bool, width: f32, color: Hsla) {
        let mut builder = PathBuilder::stroke(px(width));
        self.trace(&mut builder, points);
        if closed {
            builder.close();
        }
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, color);
        }
    }

    fn trace(&self, builder: &mut PathBuilder, points: &[(f32, f32)]) {
        for (i, &(x, y)) in points.iter().enumerate() {
            if i == 0 {
                builder.move_to(self.at(x, y));
            } else {
                builder.line_to(self.at(x, y));
            }
        }
    }

    fn shape(&mut self, text: String, font: Font, color: Hsla) -> ShapedLine {
        let run = TextRun {
            len: text.len(),
            font,
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        self.window
            .text_system()
            .shape_line(text.into(), px(LABEL_SIZE), &[run], None)
    }

    /// A label in [`LABEL_FONT`] ending at `right`, in the box that sits on the row `y`.
    fn label(&mut self, text: String, right: f32, y: f32, color: Hsla) {
        let line = self.shape(text, font(LABEL_FONT), color);
        let origin = self.at(right - f32::from(line.width), y - LABEL_RISE);
        // A label that cannot be rasterized is left out; the grid stays usable without it.
        line.paint(
            origin,
            px(LABEL_SIZE),
            gpui::TextAlign::Left,
            None,
            self.window,
            self.context,
        )
        .ok();
    }

    /// Opacity of `note` in the note layers: full in the pass of the notes being edited.
    fn opacity(&self, note: &Note) -> f32 {
        if edited(note, self.options.timeline, self.options.filter) {
            1.0
        } else {
            palette::DIMMED_OPACITY
        }
    }

    /// Opacity of the brushes of a long note body of `kind` (`FUN_14000d380`): full while the
    /// Visible Notes filter shows `kind`, whatever the timeline.
    fn kind_opacity(&self, kind: NoteKind) -> f32 {
        if self.options.filter.shows(kind) {
            1.0
        } else {
            palette::DIMMED_OPACITY
        }
    }

    /// Lane lines, side view, and bar and beat lines with their labels (`FUN_140011130`).
    fn grid(&mut self, chart: &Chart) {
        let (left, right) = self.layout.field;
        let (lanes_left, lanes_right) = (self.layout.lanes.0 as f32, self.layout.lanes.1 as f32);
        let height = self.layout.height as f32;
        let shade = colorref(palette::BAR_LINE, palette::DIMMED_OPACITY);
        if chart.metadata.extended_field {
            self.rectangle(left as f32, 0.0, lanes_left, height, shade);
            self.rectangle(lanes_right, 0.0, right as f32, height, shade);
        }

        let lanes = if chart.metadata.extended_field {
            EXTENDED_LANES
        } else {
            FIELD_LANES
        };
        for i in 0..=lanes {
            let x = left + (right - left) * i / lanes;
            self.vline(
                x as f32,
                color(if i % 2 == 0 {
                    palette::GRID_MAJOR
                } else {
                    palette::GRID_MINOR
                }),
            );
        }
        if let Some((side_left, side_right)) = self.layout.side {
            for level in (0..=SIDE_MAX_HEIGHT).step_by(SIDE_STEP) {
                let x = side_right + (side_left - side_right) * level / SIDE_MAX_HEIGHT;
                let emphasized = level == 0 || level == SIDE_EMPHASIS || level == SIDE_MAX_HEIGHT;
                self.vline(
                    x as f32,
                    color(if emphasized {
                        palette::GRID_MAJOR
                    } else {
                        palette::GRID_MINOR
                    }),
                );
            }
        }

        let (left, right) = (left as f32, right as f32);
        let side = self.layout.side.map(|(l, r)| (l as f32, r as f32));
        // Bar lines run from the side view through the whole field.
        let full_left = side.map_or(left, |(l, _)| l);
        let count_in = !chart.metadata.start_offset && chart.metadata.use_click;
        if !chart.events.c2s_met_events.is_empty() {
            let bars = c2s_bar_lines(&chart.events.c2s_met_events, self.layout.top_tick());
            let mut previous_row = None;
            for (index, entry) in bars.iter().enumerate() {
                let next_tick = bars
                    .get(index + 1)
                    .map_or(self.layout.top_tick().saturating_add(1), |n| n.tick);
                let y = self.layout.y(entry.tick) as f32;
                if next_tick >= self.layout.bottom_tick {
                    if self.layout.shows(entry.tick) {
                        self.hline(full_left, right, y, color(palette::BAR_LINE));
                        self.label(
                            (entry.bar + 1).to_string(),
                            lanes_left - BAR_NUMBER_GAP,
                            y,
                            color(palette::FOREGROUND),
                        );
                        if chart.events.breaking_markers.contains(&entry.bar) {
                            let (width, thickness) = BREAKING_MARKER;
                            self.rectangle(
                                lanes_left - width,
                                y - thickness,
                                lanes_left,
                                y,
                                color(palette::FOREGROUND),
                            );
                        }
                        if let Some((num, den)) = entry.signature {
                            let text = format!("{num}/{den}");
                            self.label(
                                text,
                                lanes_left - SIGNATURE_GAP,
                                y,
                                color(palette::SIGNATURE),
                            );
                        }
                    }
                    if let (1, true, Some(first)) = (entry.bar, count_in, previous_row) {
                        self.rectangle(lanes_left, y, lanes_right, first, shade);
                        if let Some((side_left, side_right)) = side {
                            self.rectangle(side_left, y, side_right, first, shade);
                        }
                    }
                    for &beat_tick in &entry.beats {
                        if self.layout.shows(beat_tick) {
                            let by = self.layout.y(beat_tick) as f32;
                            self.hline(left, right, by, color(palette::GRID_MAJOR));
                            if let Some((side_left, side_right)) = side {
                                self.hline(side_left, side_right, by, color(palette::GRID_MAJOR));
                            }
                        }
                    }
                }
                previous_row = Some(y);
            }
            return;
        }
        let mut signatures = chart.events.time_signatures.iter().peekable();
        let (mut numerator, mut denominator) = (4, 4);
        let mut tick = 0;
        let mut previous_row = None;
        for bar in 0.. {
            let mut starts_signature = false;
            while let Some(signature) = signatures.next_if(|s| s.bar <= bar) {
                (numerator, denominator) = (signature.numerator, signature.denominator);
                starts_signature = signature.bar == bar;
            }
            if denominator <= 0 || numerator <= 0 || tick > self.layout.top_tick() {
                break;
            }
            let length = numerator * TICKS_PER_BAR / denominator;
            if length <= 0 {
                break;
            }
            if tick + length >= self.layout.bottom_tick {
                let y = self.layout.y(tick) as f32;
                self.hline(full_left, right, y, color(palette::BAR_LINE));
                // The first bar is the count-in of the click when the chart has no start offset.
                if let (1, true, Some(first)) = (bar, count_in, previous_row) {
                    self.rectangle(lanes_left, y, lanes_right, first, shade);
                    if let Some((side_left, side_right)) = side {
                        self.rectangle(side_left, y, side_right, first, shade);
                    }
                }
                self.label(
                    (bar + 1).to_string(),
                    lanes_left - BAR_NUMBER_GAP,
                    y,
                    color(palette::FOREGROUND),
                );
                // Breaking markers are stored as bar indices.
                if chart.events.breaking_markers.contains(&bar) {
                    let (width, thickness) = BREAKING_MARKER;
                    self.rectangle(
                        lanes_left - width,
                        y - thickness,
                        lanes_left,
                        y,
                        color(palette::FOREGROUND),
                    );
                }
                if starts_signature {
                    let text = format!("{numerator}/{denominator}");
                    self.label(
                        text,
                        lanes_left - SIGNATURE_GAP,
                        y,
                        color(palette::SIGNATURE),
                    );
                }
                for beat in 1..numerator {
                    let y = self.layout.y(tick + beat * TICKS_PER_BAR / denominator) as f32;
                    self.hline(left, right, y, color(palette::GRID_MAJOR));
                    if let Some((side_left, side_right)) = side {
                        self.hline(side_left, side_right, y, color(palette::GRID_MAJOR));
                    }
                }
                previous_row = Some(y);
            }
            tick += length;
        }
    }

    /// The cursor line, from the side view through the whole field.
    ///
    /// Margrete draws it last in `FUN_140011130`, under the notes; the port draws it over them,
    /// so a HOLD or SLIDE body does not hide it.
    fn cursor_line(&mut self) {
        let (left, right) = self.layout.field;
        let full_left = self.layout.side.map_or(left, |(side_left, _)| side_left);
        let y = self.layout.y(self.options.cursor) as f32;
        self.hline(full_left as f32, right as f32, y, color(palette::CURSOR));
    }

    /// Frame around the note under the pointer in the Front View (port only).
    fn linked(&mut self) {
        let Some((left, top, right, bottom)) = self.options.linked else {
            return;
        };
        let m = SELECTED_MARGIN;
        self.framed(
            (left - m, top - m, right + m, bottom + m),
            SELECTION_FRAME,
            None,
            color(palette::SELECTION),
        );
    }

    /// Rows of the bottom and top edge of each reference image in view, by index.
    fn image_rows<'c>(&self, chart: &'c Chart) -> impl Iterator<Item = (usize, i32, i32)> + 'c {
        let (bottom_tick, top_tick) = (self.layout.bottom_tick, self.layout.top_tick());
        let layout = *self.layout;
        chart
            .events
            .reference_images
            .iter()
            .enumerate()
            .filter_map(move |(index, image)| {
                let (from, to) = (image.tick.0, image.tick.0 + image.parameter);
                (to >= bottom_tick && from <= top_tick)
                    .then(|| (index, layout.y(from), layout.y(to)))
            })
    }

    /// Reference images over the lanes, below everything else (`FUN_140011130`).
    fn reference_images(&mut self, chart: &Chart, images: &[Option<Arc<RenderImage>>]) {
        let (lanes_left, lanes_right) = (self.layout.lanes.0 as f32, self.layout.lanes.1 as f32);
        for (index, bottom, top) in self.image_rows(chart).collect::<Vec<_>>() {
            let Some(Some(image)) = images.get(index) else {
                continue;
            };
            let bounds = Bounds::from_corners(
                self.at(lanes_left, top as f32),
                self.at(lanes_right, bottom as f32),
            );
            // A bitmap the renderer cannot take is left out, like one that failed to load.
            self.window
                .paint_image(
                    bounds,
                    bounds,
                    Corners::default(),
                    Arc::clone(image),
                    0,
                    false,
                )
                .ok();
        }
    }

    /// The handles right of the lanes that move and resize reference images (`FUN_140012730`).
    fn image_handles(&mut self, chart: &Chart) {
        let lanes_right = self.layout.lanes.1 as f32;
        let (left, right) = (lanes_right + IMAGE_HANDLE.0, lanes_right + IMAGE_HANDLE.1);
        let (inner, outer) = IMAGE_END_HANDLE;
        for (index, bottom, top) in self.image_rows(chart).collect::<Vec<_>>() {
            let hot = |part| self.options.hot_image == Some((index, part));
            let (top_hot, middle_hot, bottom_hot) = (
                hot(Some(ImageEnd::Top)),
                hot(None),
                hot(Some(ImageEnd::Bottom)),
            );
            let (bottom_f, top_f) = (bottom as f32, top as f32);
            self.image_handle((left, top_f + outer, right, top_f + inner), top_hot);
            if bottom - top > IMAGE_MIDDLE_MIN {
                let middle = (
                    left,
                    top_f + IMAGE_MIDDLE_INSET,
                    right,
                    bottom_f - IMAGE_MIDDLE_INSET,
                );
                self.image_handle(middle, middle_hot);
                if bottom - top > IMAGE_LINE_MIN {
                    let height = middle.3 - middle.1;
                    let length = (height - IMAGE_LINE.0).min(IMAGE_LINE.1);
                    let (x, start) = (
                        f32::midpoint(left, right),
                        middle.1 + (height - length) * 0.5,
                    );
                    self.polyline(
                        &[(x, start), (x, start + length)],
                        false,
                        1.0,
                        color(palette::GRID_MAJOR),
                    );
                }
            }
            self.image_handle(
                (left, bottom_f - inner, right, bottom_f - outer),
                bottom_hot,
            );
        }
    }

    /// One handle, filled dark, highlighted when `hot`, and outlined.
    fn image_handle(&mut self, (left, top, right, bottom): Rectangle, hot: bool) {
        self.rectangle(left, top, right, bottom, color(palette::BOOKMARK_DARK));
        if hot {
            self.rectangle(
                left,
                top,
                right,
                bottom,
                colorref(palette::HOT, palette::HOT_ALPHA),
            );
        }
        self.polyline(
            &[(left, top), (right, top), (right, bottom), (left, bottom)],
            true,
            1.0,
            color(palette::GRID_MAJOR),
        );
    }

    /// Bookmark flags left of the lanes (`FUN_1400120e0`).
    fn bookmarks(&mut self, chart: &Chart) {
        let lanes_left = self.layout.lanes.0 as f32;
        let (tip, half) = (lanes_left - BOOKMARK_STEM, BOOKMARK_HALF_HEIGHT);
        let back = tip - BOOKMARK_LENGTH;
        for bookmark in &chart.events.bookmarks {
            if !self.layout.shows(bookmark.tick.0) {
                continue;
            }
            let y = self.layout.y(bookmark.tick.0) as f32;
            let outline = color(palette::FOREGROUND);
            self.hline(tip, lanes_left, y, outline);
            let flag = [
                (back, y - half),
                (tip - half, y - half),
                (tip, y),
                (tip - half, y + half),
                (back, y + half),
            ];
            let fill = palette::from_rgb(bookmark.color);
            self.polygon(&flag, color(fill));
            self.polyline(&flag, true, 1.0, outline);

            let ink = if contrasts_with_white(fill) {
                palette::BOOKMARK_LIGHT
            } else {
                palette::BOOKMARK_DARK
            };
            let line = self.shape(bookmark.name.clone(), font(BOOKMARK_FONT), color(ink));
            let origin = self.at(back + BOOKMARK_INSET, y - half);
            let bounds = Bounds::new(origin, size(px(BOOKMARK_NAME_WIDTH), px(2.0 * half)));
            let (window, context) = (&mut *self.window, &mut *self.context);
            // A name that cannot be rasterized is left out; the flag still marks the tick.
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                line.paint(
                    origin,
                    px(2.0 * half),
                    gpui::TextAlign::Left,
                    None,
                    window,
                    context,
                )
                .ok();
            });
        }
    }

    /// BPM, scroll speed and note speed labels right of the lanes (`FUN_140012730`).
    fn event_labels(&mut self, chart: &Chart) {
        let events = &chart.events;
        let timeline = self.options.timeline;
        let layout = *self.layout;
        // Only events in view are formatted.
        let note_speeds = events
            .note_speeds
            .iter()
            .filter(|e| layout.shows(e.tick.0))
            .map(|e| (e.tick.0, format!("x{:.3}", e.speed)));
        let scroll_speeds = events
            .scroll_speeds
            .iter()
            .filter(|e| e.timeline == timeline && layout.shows(e.tick.0))
            .map(|e| (e.tick.0, format!("{:.3}", e.speed)));
        let bpm_changes = events
            .bpm_changes
            .iter()
            .filter(|e| layout.shows(e.tick.0))
            .map(|e| (e.tick.0, format!("{:.2}", e.bpm)));
        // In the order the original draws them; the columns are counted from the lanes.
        let labels: Vec<_> = note_speeds
            .map(|l| (2.0, palette::FOREGROUND, l))
            .chain(scroll_speeds.map(|l| (1.0, palette::SCROLL_SPEED, l)))
            .chain(bpm_changes.map(|l| (0.0, palette::BPM, l)))
            .collect();
        let lanes_right = self.layout.lanes.1 as f32;
        // Render timed CHUNITHM `DCM` intervals (`duration > 0`) as vertical span bars in column 2.
        let (bottom_tick, top_tick) = (layout.bottom_tick, layout.top_tick());
        let dcm_x = lanes_right + 2.0 * EVENT_COLUMN + 2.0;
        let dcm_fill = colorref(palette::FOREGROUND, DCM_SPAN_ALPHA);
        let dcm_cap = color(palette::FOREGROUND);
        for event in &events.note_speeds {
            if event.duration <= 0 {
                continue;
            }
            let start = event.tick.0;
            let end = start.saturating_add(event.duration);
            if end < bottom_tick || start > top_tick {
                continue;
            }
            let y_bottom = self.layout.y(start.max(bottom_tick)) as f32;
            let y_top = self.layout.y(end.min(top_tick)) as f32;
            if y_bottom > y_top {
                self.rectangle(dcm_x, y_top, dcm_x + DCM_SPAN_WIDTH, y_bottom, dcm_fill);
            }
            if layout.shows(end) {
                self.hline(dcm_x, dcm_x + DCM_CAP_WIDTH, self.layout.y(end) as f32, dcm_cap);
            }
        }
        for (column, bgr, (tick, text)) in labels {
            let y = self.layout.y(tick) as f32;
            let left = lanes_right + column * EVENT_COLUMN;
            self.label(text, left + EVENT_LABEL_WIDTH, y, color(bgr));
            self.hline(lanes_right, left + EVENT_COLUMN, y, color(bgr));
        }
    }

    /// Effect directions of ExTAP and "L"/"R" of FLICK, in bold above the notes (`FUN_140017ca0`).
    fn direction_labels(&mut self, chart: &Chart, visible: &[usize]) {
        // The first bold label makes the text system load the bold face and rasterize its
        // glyphs, tens of milliseconds that would otherwise land mid-playback when the first
        // ExTap or Flick scrolls into view. Pay that on the first paint instead, out of view.
        static WARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !WARMED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let line = self.shape(
                "CDILORU".to_owned(),
                font(LABEL_FONT).bold(),
                color(palette::SIGNATURE),
            );
            let origin = self.at(OUT_OF_VIEW, OUT_OF_VIEW);
            line.paint(
                origin,
                px(LABEL_SIZE),
                gpui::TextAlign::Left,
                None,
                self.window,
                self.context,
            )
            .ok();
        }
        for &index in visible {
            let note = &chart.notes[index];
            if self.is_hidden(note) || !self.layout.shows(note.tick.0) {
                continue;
            }
            let Some(text) = ex_direction_label(note) else {
                continue;
            };
            let line = self.shape(
                text.to_owned(),
                font(LABEL_FONT).bold(),
                color(palette::SIGNATURE),
            );
            let x = self.layout.x(f64::from(note.x) / LANES) as f32 + DIRECTION_LABEL_INSET;
            let origin = self.at(x, self.layout.y(note.tick.0) as f32 - LABEL_RISE);
            // A label that cannot be rasterized is left out; the note itself is still drawn.
            line.paint(
                origin,
                px(LABEL_SIZE),
                gpui::TextAlign::Left,
                None,
                self.window,
                self.context,
            )
            .ok();
        }
    }

    /// Compact `T{n}` badge drawn on notes belonging to a different timeline than the active
    /// editing timeline, so dimmed multi-timeline (`SLA`/`SLP`) gimmick notes are immediately
    /// identifiable.
    fn timeline_badges(&mut self, chart: &Chart, visible: &[usize]) {
        let active = self.options.timeline;
        let hidden = self.hidden;
        let badge_color = color(palette::SCROLL_SPEED);
        let draw_badge = |painter: &mut Self, note: &Note| {
            if note.timeline == active
                || !painter.layout.shows(note.tick.0)
                || matches!(
                    note.long_attribute,
                    LongAttribute::Step
                        | LongAttribute::Control
                        | LongAttribute::CurveControl
                        | LongAttribute::End
                        | LongAttribute::EndNoAction
                )
            {
                return;
            }
            let text = format!("T{}", note.timeline);
            let line = painter.shape(text, font(LABEL_FONT), badge_color);
            let right = painter
                .layout
                .x(f64::from(note.x + note.width) / LANES) as f32
                - 2.0;
            let origin = painter.at(
                right - f32::from(line.width),
                painter.layout.y(note.tick.0) as f32 - LABEL_RISE,
            );
            line.paint(
                origin,
                px(LABEL_SIZE),
                gpui::TextAlign::Left,
                None,
                painter.window,
                painter.context,
            )
            .ok();
        };
        for &index in visible {
            let root = &chart.notes[index];
            if self.is_hidden(root) {
                continue;
            }
            draw_badge(self, root);
            // Also mark attached AIR-HOLD / AIR-SLIDE begins when their timeline differs from root.
            walk_unhidden(root, hidden, &mut |child| {
                if !std::ptr::eq(child, root)
                    && matches!(child.kind, NoteKind::AirHold | NoteKind::AirSlide)
                    && child.long_attribute == LongAttribute::Begin
                    && child.timeline != root.timeline
                {
                    draw_badge(self, child);
                }
            });
        }
    }

    /// Highlights of the selected objects and the frame around them (`FUN_140017930`).
    fn selection(&mut self, chart: &Chart, selection: &Selection) {
        let fill = colorref(palette::SELECTION, palette::SELECTION_FILL_ALPHA);
        let mut frame: Option<Rectangle> = None;
        for (left, top, right, bottom) in
            selected_rectangles(chart, self.layout, selection, self.options.drag)
        {
            frame = Some(match frame {
                Some((l, t, r, b)) => (l.min(left), t.min(top), r.max(right), b.max(bottom)),
                None => (left, top, right, bottom),
            });
            // Objects that leave the view are framed but not highlighted.
            if left >= 0.0 && top >= 0.0 && right <= self.size.0 && bottom <= self.size.1 {
                let m = SELECTED_MARGIN;
                self.framed(
                    (left - m, top - m, right + m, bottom + m),
                    SELECTION_FRAME,
                    Some(fill),
                    color(palette::SELECTION),
                );
            }
        }
        let Some((left, top, right, bottom)) = frame else {
            return;
        };
        let (dark, light) = (
            color(palette::BOOKMARK_DARK),
            color(palette::BOOKMARK_LIGHT),
        );
        let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
        self.polyline(&corners, true, SELECTION_FRAME, dark);
        self.polyline(&corners, true, 1.0, light);
        let h = SELECTION_HANDLE;
        for (_, x, y) in frame_handles((left, top, right, bottom)) {
            self.polyline(
                &[
                    (x - h, y - h),
                    (x + h, y - h),
                    (x + h, y + h),
                    (x - h, y + h),
                ],
                true,
                SELECTION_FRAME,
                dark,
            );
            self.rectangle(x - h, y - h, x + h, y + h, light);
        }
    }

    /// Rectangle the Select tool drags out (`FUN_1400176e0`).
    fn marquee(&mut self) {
        let Some([a, b]) = self.options.marquee else {
            return;
        };
        let x = |lane: f32| self.layout.x(f64::from(lane) / LANES) as f32;
        let y = |tick: i32| self.layout.y_exact(f64::from(tick)) as f32;
        let rectangle = (
            x(a.0.min(b.0)),
            y(a.1.max(b.1)),
            x(a.0.max(b.0)),
            y(a.1.min(b.1)),
        );
        let fill = colorref(palette::SELECTION, palette::SELECTION_FILL_ALPHA);
        self.framed(rectangle, 1.0, Some(fill), color(palette::SELECTION));
    }

    /// HOLD and SLIDE bodies (`FUN_1400137e0`) and the AIR long notes.
    fn bodies(&mut self, chart: &Chart, visible: &[usize]) {
        for &index in visible {
            let note = &chart.notes[index];
            if self.is_hidden(note) {
                continue;
            }
            let Some(last) = last_long_child(note, self.hidden) else {
                continue;
            };
            if note.tick.0 > self.layout.top_tick() || last.tick.0 < self.layout.bottom_tick {
                continue;
            }
            let timeline_alpha = if note.timeline == self.options.timeline {
                1.0
            } else {
                palette::DIMMED_OPACITY
            };
            let opacity = self.kind_opacity(note.kind) * palette::BODY_ALPHA * timeline_alpha;
            match note.kind {
                NoteKind::Hold | NoteKind::HeavenHold => {
                    let left_head = self.layout.x(f64::from(note.x) / LANES) as i32 as f32 + 1.0;
                    let right_head =
                        self.layout.x(f64::from(note.x + note.width) / LANES) as i32 as f32 - 1.0;
                    let left_end = self.layout.x(f64::from(last.x) / LANES) as i32 as f32 + 1.0;
                    let right_end =
                        self.layout.x(f64::from(last.x + last.width) / LANES) as i32 as f32 - 1.0;
                    let rows = [
                        (self.layout.y(note.tick.0) as f32, left_head, right_head),
                        (self.layout.y(last.tick.0) as f32, left_end, right_end),
                    ];
                    self.body(&rows, palette::HOLD_BODY, opacity);
                }
                NoteKind::Slide => {
                    let body_opacity = if note.no_line || is_crush_colorless(note.variation) {
                        opacity * palette::AIR_CRUSH_COLORLESS
                    } else {
                        opacity
                    };
                    let samples = self.cached_slide_path(note, chart.metadata.extended_field);
                    if self.options.slide_judging_area {
                        let expand = 1.0_f32 / LANES_SINGLE;
                        let judge_rows: Vec<_> = samples
                            .iter()
                            .map(|p| {
                                let left = (p.left - expand).max(0.0);
                                let right = (p.right + expand).min(1.0);
                                (
                                    self.layout.y(p.tick.0) as f32,
                                    self.layout.x(f64::from(left)) as f32,
                                    self.layout.x(f64::from(right)) as f32,
                                )
                            })
                            .collect();
                        self.body(&judge_rows, palette::SLIDE_BODY, body_opacity * JUDGING_AREA_OPACITY);
                    }
                    let rows: Vec<_> = samples
                        .iter()
                        .map(|p| {
                            let x = |fraction: f32| self.layout.x(f64::from(fraction)) as f32;
                            (self.layout.y(p.tick.0) as f32, x(p.left), x(p.right))
                        })
                        .collect();
                    self.body(&rows, palette::SLIDE_BODY, body_opacity);
                }
                _ => {}
            }
        }
        self.air_bodies(chart, visible);
    }

    /// Fills a body outline given as `(y, left, right)` rows from its begin upwards.
    ///
    /// Margrete fills the outline with a four-stop gradient running from the end of the note
    /// to its begin. GPUI gradients have two stops, so the outline is cut at the middle stops.
    fn body(&mut self, rows: &[(f32, f32, f32)], stops: [u32; 3], opacity: f32) {
        let (Some(&(begin, ..)), Some(&(end, ..))) = (rows.first(), rows.last()) else {
            return;
        };
        self.body_over(rows, (end, begin), stops, opacity);
    }

    /// Fills a body outline like [`Self::body`], with the gradient running from the row
    /// `span.0` to the row `span.1` instead of over the outline.
    fn body_over(
        &mut self,
        rows: &[(f32, f32, f32)],
        (end, begin): (f32, f32),
        stops: [u32; 3],
        opacity: f32,
    ) {
        let (Some(&(first, ..)), Some(&(last, ..))) = (rows.first(), rows.last()) else {
            return;
        };
        let height = begin - end;
        if height <= 0.0 || first <= last {
            return;
        }
        let [end_color, middle, begin_color] = stops.map(|bgr| colorref(bgr, opacity));
        let cuts = [
            end,
            end + height * palette::BODY_STOPS.0,
            end + height * palette::BODY_STOPS.1,
            begin,
        ];
        let colors = [(end_color, middle), (middle, middle), (middle, begin_color)];
        for (band, (top_color, bottom_color)) in cuts.windows(2).zip(colors) {
            // The part of the band the outline reaches, with the colors the gradient has there.
            let (top, bottom) = (band[0].max(last), band[1].min(first));
            if top >= bottom {
                continue;
            }
            let at = |y: f32| mix(top_color, bottom_color, (y - band[0]) / (band[1] - band[0]));
            let (top_color, bottom_color) = (at(top), at(bottom));
            let mut edge = vec![row_at(rows, bottom)];
            edge.extend(
                rows.iter()
                    .copied()
                    .filter(|&(y, ..)| y < bottom && y > top),
            );
            edge.push(row_at(rows, top));
            let outline: Vec<_> = edge
                .iter()
                .map(|&(y, left, _)| (left, y))
                .chain(edge.iter().rev().map(|&(y, _, right)| (right, y)))
                .collect();
            let gradient = linear_gradient(
                180.0,
                linear_color_stop(top_color, 0.0),
                linear_color_stop(bottom_color, 1.0),
            );
            self.polygon(&outline, gradient);
        }
    }

    /// Bodies of the AIR long notes, wherever they hang in the note tree.
    fn air_bodies(&mut self, chart: &Chart, visible: &[usize]) {
        let extended = chart.metadata.extended_field;
        let hidden = self.hidden;
        for &index in visible {
            let note = &chart.notes[index];
            if self.is_hidden(note) {
                continue;
            }
            walk_unhidden(note, hidden, &mut |n| {
                let Some(last) = last_long_child(n, hidden) else {
                    return;
                };
                if n.long_attribute != LongAttribute::Begin
                    || n.tick.0 > self.layout.top_tick()
                    || last.tick.0 < self.layout.bottom_tick
                {
                    return;
                }
                match n.kind {
                    NoteKind::AirHold => self.air_hold_body(n, last),
                    NoteKind::AirSlide => self.air_slide_body(n, extended),
                    _ => {}
                }
            });
            // Margrete only draws an AIR-CRUSH / AIR-STRING that is not attached to another note.
            let in_view = last_long_child(note, hidden)
                .is_some_and(|last| last.tick.0 >= self.layout.bottom_tick);
            if matches!(note.kind, NoteKind::AirCrush | NoteKind::AirString)
                && note.long_attribute == LongAttribute::Begin
                && note.tick.0 <= self.layout.top_tick()
                && in_view
            {
                self.air_crush_body(note, extended);
            }
        }
    }

    /// The bar of an AIR-HOLD (`FUN_140015ab0`).
    fn air_hold_body(&mut self, note: &Note, last: &Note) {
        let center = self.layout.x(center_fraction(note)) as i32 as f32;
        let top = self.layout.y_exact(f64::from(last.tick.0)) as i32 as f32;
        let bottom = self.layout.y_exact(f64::from(note.tick.0)) as i32 as f32;
        let bgr = if note.is_air_inverted() {
            palette::AIR_DOWN
        } else {
            palette::AIR_HOLD
        };
        let fill = colorref(bgr, self.opacity(note));
        self.rectangle(
            center - AIR_HALF_WIDTH,
            top,
            center + AIR_HALF_WIDTH,
            bottom,
            fill,
        );
    }

    /// The band, the center and the side-view line of an AIR-SLIDE (`FUN_140015d10`).
    fn air_slide_body(&mut self, note: &Note, extended_field: bool) {
        let path = self.cached_slide_path(note, extended_field);
        if path.len() < 2 {
            return;
        }
        let rows: Vec<_> = path
            .iter()
            .map(|p| {
                let x = |fraction: f32| self.layout.x(f64::from(fraction)) as f32;
                (
                    self.layout.y_exact(f64::from(p.tick.0)) as f32,
                    x(p.left),
                    x(p.right),
                )
            })
            .collect();
        let outline =
            |left: &dyn Fn(f32, f32) -> f32, right: &dyn Fn(f32, f32) -> f32| -> Vec<(f32, f32)> {
                let forward = rows.iter().map(|&(y, l, r)| (right(l, r), y));
                forward
                    .chain(rows.iter().rev().map(|&(y, l, r)| (left(l, r), y)))
                    .collect()
            };
        let band = outline(&|l, _| l + AIR_SLIDE_INSET, &|_, r| r - AIR_SLIDE_INSET);
        let center = outline(&|l, r| f32::midpoint(l, r) + AIR_HALF_WIDTH, &|l, r| {
            f32::midpoint(l, r) - AIR_HALF_WIDTH
        });
        let shown = self.opacity(note);
        let inverted = note.is_air_inverted();
        let band_bgr = if inverted {
            palette::AIR_DOWN
        } else {
            palette::AIR_SLIDE_BAND
        };
        let side_bgr = if inverted {
            palette::AIR_DOWN
        } else {
            palette::AIR_SLIDE
        };
        self.polygon(
            &band,
            colorref(band_bgr, palette::AIR_SLIDE_BAND_ALPHA * shown),
        );
        self.polygon(&center, colorref(palette::AIR_SLIDE_CENTER, shown));
        // The side-view line's brush (`+0x170`) follows the SLIDE row of the filter.
        let line = colorref(side_bgr, self.kind_opacity(NoteKind::Slide));
        for pair in path.windows(2) {
            self.side_line(&pair[0], &pair[1], line);
        }
    }

    /// The segments of an AIR-CRUSH / AIR-STRING and its side-view line (`FUN_140016760`).
    fn air_crush_body(&mut self, note: &Note, extended_field: bool) {
        let colorless = is_crush_colorless(note.variation);
        if colorless && !self.options.control_notes {
            return;
        }
        let bgr = palette::air_crush_color(note.variation);
        // The colorless brush is set to its own opacity for the note and put back after.
        let opacity = if colorless {
            palette::AIR_CRUSH_COLORLESS
        } else {
            self.opacity(note)
        };
        let brush = colorref(bgr, opacity);
        let path = self.cached_slide_path(note, extended_field);
        for pair in path.windows(2) {
            let point = |p: &PathPoint| {
                let center = self.layout.x(f64::from(p.left + p.right) * 0.5) as i32 as f32;
                (center, self.layout.y_exact(f64::from(p.tick.0)) as f32)
            };
            let ((from_x, from_y), (to_x, to_y)) = (point(&pair[0]), point(&pair[1]));
            let line = [(from_x, from_y), (to_x, to_y)];
            let half = AIR_HALF_WIDTH;
            match note.ex_attribute {
                ExAttribute::AxisY => self.polyline(&line, false, AIR_LINE_WIDTH, brush),
                ExAttribute::AxisZ => {
                    self.polyline(&line, false, 1.0, brush);
                    self.polygon(
                        &[
                            (to_x, to_y - half),
                            (to_x, to_y + half),
                            (from_x, from_y + half),
                            (from_x, from_y - half),
                        ],
                        brush,
                    );
                }
                _ => {
                    self.polyline(&line, false, 1.0, brush);
                    self.polygon(
                        &[
                            (to_x - half, to_y),
                            (to_x + half, to_y),
                            (from_x + half, from_y),
                            (from_x - half, from_y),
                        ],
                        brush,
                    );
                }
            }
            self.side_line(&pair[0], &pair[1], brush);
        }
    }

    /// A segment of an AIR long note in the side view, where x is the AIR height.
    fn side_line(&mut self, from: &PathPoint, to: &PathPoint, color: Hsla) {
        let point = |p: &PathPoint| {
            let x = self
                .layout
                .side_x(f64::from(p.height * HEIGHT_SCALE / MAX_AIR_HEIGHT as f32))?;
            Some((x as f32, self.layout.y_exact(f64::from(p.tick.0)) as f32))
        };
        if let (Some(from), Some(to)) = (point(from), point(to)) {
            self.polyline(&[from, to], false, AIR_LINE_WIDTH, color);
        }
    }

    /// A rectangle with a one pixel outline on its edge, as Direct2D strokes it ([`Self::outline`]).
    fn framed(
        &mut self,
        (left, top, right, bottom): Rectangle,
        radius: f32,
        background: Option<Hsla>,
        border: Hsla,
    ) {
        let frame = self.outline(left, top, right, bottom);
        let background = background.unwrap_or_else(gpui::transparent_black);
        self.window.paint_quad(quad(
            frame,
            px(radius),
            background,
            px(1.0),
            border,
            BorderStyle::default(),
        ));
    }

    /// Renders the body, outline, center line, and Step-note markers of one sampled slide ribbon.
    fn curved_slide_ribbon(
        &mut self,
        slide: &CurvedSlide,
        elements: &[crate::curved_slide::SampledPoint],
        twin: bool,
    ) {
        if elements.is_empty() {
            return;
        }
        let (left, span) = (
            self.layout.lanes.0 as f32,
            (self.layout.lanes.1 - self.layout.lanes.0) as f32,
        );
        let lane = |lane: f32| span * lane / FIELD_LANES as f32 + left;
        let rows: Vec<_> = elements
            .iter()
            .map(|element| {
                let (x, width) = (element.x as f32, element.width as f32);
                let t = (element.tick - self.layout.bottom_tick) as f32 / self.layout.span as f32;
                let y = (1.0 - t) * self.layout.height as f32;
                (
                    y,
                    lane(x) + CURVED_INSET,
                    lane(x + width) - CURVED_INSET,
                    lane(width * 0.5 + x),
                    element.step,
                )
            })
            .collect();
        let outline: Vec<_> = rows
            .iter()
            .map(|&(y, _, right, ..)| (right, y))
            .chain(rows.iter().rev().map(|&(y, l, ..)| (l, y)))
            .collect();
        let (begin, end) = (
            self.layout.y(slide.begin_tick()) as f32,
            self.layout.y(slide.end_tick()) as f32,
        );
        let body: Vec<_> = rows.iter().map(|&(y, l, r, ..)| (y, l, r)).collect();
        let (body_color, body_alpha, outline_color) = if slide.kind == NoteKind::AirSlide {
            (
                [palette::AIR_SLIDE_BAND; 3],
                if twin {
                    palette::AIR_SLIDE_BAND_ALPHA * AIR_COPY_OPACITY
                } else {
                    palette::AIR_SLIDE_BAND_ALPHA
                },
                palette::AIR_SLIDE,
            )
        } else {
            (
                palette::SLIDE_BODY,
                if twin {
                    palette::BODY_ALPHA * COPY_OPACITY
                } else {
                    palette::BODY_ALPHA
                },
                palette::SELECTION,
            )
        };
        self.body_over(
            &body,
            (begin.min(end), begin.max(end)),
            body_color,
            body_alpha,
        );
        self.polyline(&outline, true, 1.0, color(outline_color));
        let center: Vec<_> = rows
            .iter()
            .map(|&(y, _, _, c, _)| (c - CURVED_CENTER, y))
            .chain(
                rows.iter()
                    .rev()
                    .map(|&(y, _, _, c, _)| (c + CURVED_CENTER, y)),
            )
            .collect();
        self.polygon(&center, color(palette::AIR_SLIDE_CENTER));
        // Preview auto-placed `LongAttribute::Step` combo bars across the ribbon.
        for &(y, l, r, _, step) in &rows {
            if step {
                self.rectangle(l, y - curve_editor::STEP_BAR_HALF_HEIGHT, r, y + curve_editor::STEP_BAR_HALF_HEIGHT, color(palette::AIR_SLIDE_CENTER));
            }
        }
    }

    /// A Curved SLIDE or AIR-SLIDE that is not committed yet: its points, linked copy previews,
    /// Bézier tangent (or edge) arms, multi-point anchors, copy grips and symmetry boxes
    /// (`FUN_1400a1130`).
    fn curved_slide(&mut self, slide: &CurvedSlide) {
        let elements = slide.elements();
        if elements.is_empty() {
            return;
        }
        for points in slide.copy_elements() {
            self.curved_slide_ribbon(slide, points, true);
        }
        self.curved_slide_ribbon(slide, elements, false);

        let dark = Some(color(palette::BOOKMARK_DARK));
        let bezier_color = color(curve_editor::TANGENT);
        let broken_color = color(curve_editor::BROKEN_TANGENT);
        let copy_color = color(curve_editor::COPY);
        let count = slide.anchors.len();
        let tangent_color = |index: usize| {
            if index > 0 && index + 1 < count && !slide.anchors[index].smooth {
                broken_color
            } else {
                bezier_color
            }
        };
        let handles = slide.handles();

        // Draw the tangent arms (or, in edge mode, the arms of each edge).
        for &handle in &handles {
            if let (
                Handle::ControlOut(index)
                | Handle::ControlIn(index)
                | Handle::EdgeOut(index, _)
                | Handle::EdgeIn(index, _),
                Some((from, to)),
            ) = (handle, slide.arm(handle))
            {
                let points = [
                    CurvedSlide::point_px(self.layout, from),
                    CurvedSlide::point_px(self.layout, to),
                ];
                self.polyline(&points, false, curve_editor::TANGENT_ARM_WIDTH, tangent_color(index));
            }
        }

        // Draw the handles, the ones hit first on top.
        for &handle in handles.iter().rev() {
            let (radius, fill) = match handle {
                Handle::Anchor(index) => {
                    let interior = index > 0 && index + 1 < count;
                    (
                        0.0,
                        if interior {
                            Some(tangent_color(index))
                        } else {
                            dark
                        },
                    )
                }
                Handle::Width(_) => (CURVED_KNOB, dark),
                Handle::ControlOut(index)
                | Handle::ControlIn(index)
                | Handle::EdgeOut(index, _)
                | Handle::EdgeIn(index, _) => (CURVED_KNOB, Some(tangent_color(index))),
                Handle::CopyBegin(_) | Handle::CopyEnd(_) => (0.0, Some(copy_color)),
                Handle::SymmetryH | Handle::SymmetryV | Handle::Ribbon(..) => continue,
            };
            let (l, t, r, b) = slide.rectangle(self.layout, handle);
            self.framed(
                (l as f32, t as f32, r as f32, b as f32),
                radius,
                fill,
                color(palette::FOREGROUND),
            );
        }

        for (handle, on) in [
            (Handle::SymmetryH, slide.symmetry_h),
            (Handle::SymmetryV, slide.symmetry_v),
        ] {
            let (l, t, r, b) = slide.rectangle(self.layout, handle);
            let rectangle = (l as f32, t as f32, r as f32, b as f32);
            self.rectangle(rectangle.0, rectangle.1, rectangle.2, rectangle.3, color(palette::SCROLL_TRACK));
            if on {
                let fill = colorref(palette::SELECTION, palette::SELECTION_FILL_ALPHA);
                self.framed(rectangle, 0.0, Some(fill), color(palette::SELECTION));
            } else {
                self.framed(rectangle, 0.0, None, color(palette::SCROLL_THUMB));
            }
        }
    }

    /// The square that marks the AIR height of a node in the side view (`FUN_140019920`).
    fn side_marker(&mut self, note: &Note) {
        let Some(x) = self
            .layout
            .side_x(f64::from(note.height) / f64::from(MAX_AIR_HEIGHT))
        else {
            return;
        };
        let (x, y) = (x as f32, self.layout.y(note.tick.0) as f32);
        let border = colorref(palette::FOREGROUND, self.opacity(note));
        self.framed(
            (
                x - SIDE_MARKER,
                y - SIDE_MARKER,
                x + SIDE_MARKER,
                y + SIDE_MARKER,
            ),
            0.0,
            None,
            border,
        );
    }

    /// One node of an AIR-HOLD or AIR-SLIDE (`FUN_1400191e0`).
    fn air_node(&mut self, note: &Note) {
        let control = matches!(note.long_attribute, LongAttribute::Control | LongAttribute::CurveControl);
        if control && !self.options.control_notes {
            return;
        }
        if note.long_attribute == LongAttribute::CurveControl {
            self.note(note);
            return;
        }
        let opacity = self.opacity(note);
        let y = self.layout.y(note.tick.0) as f32;
        let left = self.layout.x(f64::from(note.x) / LANES).round() as f32 + 1.0;
        let right = self.layout.x(f64::from(note.x + note.width) / LANES).round() as f32 - 1.0;
        let filled = matches!(note.long_attribute, LongAttribute::Step | LongAttribute::End);
        self.framed(
            (left, y - AIR_HALF_WIDTH, right, y + AIR_HALF_WIDTH),
            0.0,
            filled.then(|| colorref(palette::AIR_NODE, opacity)),
            colorref(palette::FOREGROUND, opacity),
        );
    }

    /// A node of an AIR-CRUSH, or with `toward` a judged point between it and the next node
    /// (`FUN_140019440`).
    fn air_crush_node(&mut self, note: &Note, toward: Option<(&Note, f64)>) {
        let control = matches!(note.long_attribute, LongAttribute::Control | LongAttribute::CurveControl);
        if toward.is_none() && control && !self.options.control_notes {
            return;
        }
        let judged_begin = note.long_attribute == LongAttribute::Begin && note.crush_interval > 0;
        let center_of = |n: &Note| f64::from(n.x) + f64::from(n.width) * 0.5;
        let (center, width, y) = match toward {
            None => (
                center_of(note),
                f64::from(note.width),
                self.layout.y(note.tick.0),
            ),
            Some((next, t)) => {
                let mix = |a: f64, b: f64| a * (1.0 - t) + b * t;
                let tick = mix(f64::from(note.tick.0), f64::from(next.tick.0));
                (
                    mix(center_of(note), center_of(next)),
                    mix(f64::from(note.width), f64::from(next.width)),
                    self.layout.y_exact(tick) as i32,
                )
            }
        };
        let opacity = self.opacity(note);
        let mut left = self.layout.x((center - width * 0.5) / LANES).round() as f32 + 1.0;
        let mut right = self.layout.x((center + width * 0.5) / LANES).round() as f32 - 1.0;
        if left >= right {
            let cx = self.layout.x(center / LANES).round() as f32;
            left = cx - AIR_HALF_WIDTH;
            right = cx + AIR_HALF_WIDTH;
        }
        let (top, bottom) = (y as f32 - AIR_HALF_WIDTH, y as f32 + AIR_HALF_WIDTH);
        let fill_color = colorref(palette::AIR_CRUSH_NODE, opacity);
        let border = colorref(palette::FOREGROUND, opacity);
        if toward.is_some() {
            self.rectangle(left, top, right, bottom, fill_color);
        } else if judged_begin {
            self.framed(
                (left, top, right, bottom),
                0.0,
                Some(fill_color),
                colorref(palette::AIR_CRUSH_OUTLINE, opacity),
            );
            self.framed(
                (left - 1.0, top - 1.0, right + 1.0, bottom + 1.0),
                0.0,
                None,
                border,
            );
        } else {
            self.framed((left, top, right, bottom), 0.0, None, border);
        }
    }

    /// Nodes of the AIR long notes of one pass (`FUN_140016e10`, `FUN_140016f50`, `FUN_1400170f0`).
    fn air_nodes(&mut self, chart: &Chart, visible: &[usize], editing: bool) {
        let (timeline, filter) = (self.options.timeline, self.options.filter);
        let in_pass = |note: &Note| edited(note, timeline, filter) == editing;
        let hidden = self.hidden;
        for kind in [NoteKind::AirHold, NoteKind::AirSlide] {
            for &index in visible {
                let note = &chart.notes[index];
                walk_unhidden(note, hidden, &mut |head| {
                    let Some(last) = last_long_child(head, hidden) else {
                        return;
                    };
                    if head.kind != kind
                        || head.long_attribute != LongAttribute::Begin
                        || head.tick.0 > self.layout.top_tick()
                        || last.tick.0 < self.layout.bottom_tick
                    {
                        return;
                    }
                    let slide = kind == NoteKind::AirSlide;
                    // Standalone (`NONE`-parent) AIR-HOLD / AIR-SLIDE has no ground note under
                    // its head, so draw a head marker at the start tick.
                    if std::ptr::eq(head, note) && self.layout.shows(head.tick.0) && in_pass(head) {
                        self.air_node(head);
                    }
                    if slide && in_pass(head) {
                        self.side_marker(head);
                    }
                    for node in &head.children {
                        if node.kind == head.kind
                            && !self.is_hidden(node)
                            && self.layout.shows(node.tick.0)
                            && in_pass(node)
                        {
                            self.air_node(node);
                            if slide {
                                self.side_marker(node);
                            }
                        }
                    }
                });
            }
        }
        for &index in visible {
            let head = &chart.notes[index];
            if self.is_hidden(head) {
                continue;
            }
            let Some(last) = last_long_child(head, hidden) else {
                continue;
            };
            if !matches!(head.kind, NoteKind::AirCrush | NoteKind::AirString)
                || head.long_attribute != LongAttribute::Begin
                || head.tick.0 > self.layout.top_tick()
                || last.tick.0 < self.layout.bottom_tick
            {
                continue;
            }
            if in_pass(head) {
                self.air_crush_node(head, None);
                self.side_marker(head);
            }
            // Margrete judges the crush every `crush_interval` ticks. A negative interval never
            // ends its loop there, so only positive intervals are stepped through.
            let interval = head.crush_interval;
            let stepped = interval > 0 && interval < CRUSH_HEAD_ONLY;
            let mut judged = head.tick.0.saturating_add(interval);
            let mut previous = head;
            for node in &head.children {
                if node.kind != head.kind || self.is_hidden(node) {
                    continue;
                }
                while stepped && judged <= node.tick.0 {
                    if in_pass(previous) {
                        let t = f64::from(judged - previous.tick.0)
                            / f64::from(node.tick.0 - previous.tick.0);
                        self.air_crush_node(previous, Some((node, t)));
                    }
                    judged = judged.saturating_add(interval);
                }
                if in_pass(node) {
                    self.air_crush_node(node, None);
                    self.side_marker(node);
                }
                previous = node;
            }
        }
    }

    /// One pass over the notes: those of the edited timeline when `editing`, else the others.
    fn notes(&mut self, chart: &Chart, visible: &[usize], buckets: &VisibleBuckets, editing: bool) {
        let (timeline, filter) = (self.options.timeline, self.options.filter);
        let in_pass = |note: &Note| edited(note, timeline, filter) == editing;
        let hidden = self.hidden;
        // AIR arrows (`FUN_140015130`).
        for &index in visible {
            let note = &chart.notes[index];
            walk_unhidden(note, hidden, &mut |n| {
                if n.kind == NoteKind::Air && self.layout.shows(n.tick.0) && in_pass(n) {
                    self.air(n);
                }
            });
        }
        // Nodes of HOLD, HEAVEN-HOLD, and SLIDE, widest first (`FUN_140014f90`).
        for width in (1..=WIDEST_BUCKET).rev() {
            for &index in &buckets.long_by_width[width] {
                let note = &chart.notes[index];
                if self.layout.shows(note.tick.0) && in_pass(note) {
                    self.note(note);
                }
                for node in &note.children {
                    if node.kind == note.kind
                        && !self.is_hidden(node)
                        && self.layout.shows(node.tick.0)
                        && in_pass(node)
                    {
                        self.note(node);
                    }
                }
            }
        }
        // Short notes, widest first, then the CLICK lines (`FUN_1400135e0`).
        for width in (1..=WIDEST_BUCKET).rev() {
            for &index in &buckets.short_by_width[width] {
                let note = &chart.notes[index];
                if in_pass(note) {
                    self.note(note);
                }
            }
        }
        if editing {
            for &index in &buckets.clicks {
                let note = &chart.notes[index];
                let y = self.layout.y(note.tick.0) as f32;
                self.hline(
                    self.layout.lanes.0 as f32,
                    self.layout.lanes.1 as f32,
                    y,
                    color(palette::SIGNATURE),
                );
            }
        }
        self.air_nodes(chart, visible, editing);
    }

    /// Width in pixels of the highlight and the AIR arrow of a note.
    fn inner_width(&self, note: &Note) -> i32 {
        inner_width(self.layout, note)
    }

    /// Draws a live translucent preset preview (connecting trace lines + vertex markers + crosshair).
    fn preset_preview(&mut self, preview: &PresetPreview) {
        let accent = if preview.is_air {
            palette::AIR_CRUSH
        } else {
            palette::SLIDE
        };
        let total_points: usize = preview.paths.iter().map(|c| c.points.len()).sum();
        let draw_boxes = !preview.is_air || total_points <= preset_preview::MAX_BOXES;
        for crush in &preview.paths {
            let bgr = if preview.is_air {
                palette::air_crush_color(crush.variation)
            } else {
                palette::SLIDE
            };
            let fill_color = colorref(bgr, preset_preview::FILL_OPACITY);
            let edge_color = colorref(bgr, preset_preview::EDGE_OPACITY);
            if preview.is_air && crush.points.len() >= 2 {
                let line: Vec<(f32, f32)> = crush
                    .points
                    .iter()
                    .map(|p| {
                        let center = self
                            .layout
                            .x((f64::from(p.x) + f64::from(p.width) * 0.5) / LANES)
                            as f32;
                        let y = self.layout.y_exact(f64::from(p.tick)) as f32;
                        (center, y)
                    })
                    .collect();
                self.polyline(&line, false, AIR_LINE_WIDTH, edge_color);
            }
            if draw_boxes {
                for p in &crush.points {
                    if !self.layout.shows(p.tick) {
                        continue;
                    }
                    let y = self.layout.y(p.tick) as f32;
                    let left = self.layout.x(f64::from(p.x) / LANES).round() as f32 + 1.0;
                    let right = self.layout.x(f64::from(p.x + p.width) / LANES).round() as f32 - 1.0;
                    let frame =
                        self.outline(left, y - NOTE_HALF_HEIGHT, right, y + NOTE_HALF_HEIGHT);
                    self.window.paint_quad(quad(
                        frame,
                        px(NOTE_RADIUS),
                        fill_color,
                        px(1.0),
                        edge_color,
                        BorderStyle::default(),
                    ));
                }
            }
        }
        // Crisp crosshair + anchor box at `(anchor_lane, anchor_tick)` aligned identically with `grid()`.
        let ax = if (preview.anchor_lane - preview.anchor_lane.round()).abs() < preset_preview::WHOLE_LANE_TOLERANCE {
            let lane_i = preview.anchor_lane.round() as i32;
            let (left, right) = self.layout.lanes;
            (left + (right - left) * lane_i / FIELD_LANES) as f32
        } else {
            self.layout.x(f64::from(preview.anchor_lane) / LANES).round() as f32
        };
        self.vline(ax, colorref(accent, preset_preview::CROSSHAIR_VERTICAL_OPACITY));
        if self.layout.shows(preview.anchor_tick) {
            let ay = self.layout.y(preview.anchor_tick) as f32;
            self.hline(
                self.layout.lanes.0 as f32,
                self.layout.lanes.1 as f32,
                ay,
                colorref(accent, preset_preview::CROSSHAIR_HORIZONTAL_OPACITY),
            );
            let target = self.outline(ax - preset_preview::ANCHOR_HALF_SIZE, ay - preset_preview::ANCHOR_HALF_SIZE, ax + preset_preview::ANCHOR_HALF_SIZE, ay + preset_preview::ANCHOR_HALF_SIZE);
            self.window.paint_quad(quad(
                target,
                px(preset_preview::ANCHOR_RADIUS),
                colorref(palette::FOREGROUND, preset_preview::ANCHOR_FILL_OPACITY),
                px(preset_preview::ANCHOR_BORDER),
                colorref(palette::FOREGROUND, preset_preview::ANCHOR_BORDER_OPACITY),
                BorderStyle::default(),
            ));
        }
    }

    /// Red box over `ghost`: a note brush note that lands on another, or one the erase brush
    /// removes.
    fn ghost_mark(&mut self, ghost: GhostNote) {
        if !self.layout.shows(ghost.tick) {
            return;
        }
        let y = self.layout.y(ghost.tick) as f32;
        let left = self.layout.x(f64::from(ghost.x) / LANES).round() as f32 + 1.0;
        let right = self
            .layout
            .x(f64::from(ghost.x + ghost.width) / LANES)
            .round() as f32
            - 1.0;
        let frame = self.outline(
            left,
            y - NOTE_HALF_HEIGHT - 1.0,
            right,
            y + NOTE_HALF_HEIGHT + 1.0,
        );
        self.window.paint_quad(quad(
            frame,
            px(NOTE_RADIUS),
            colorref(palette::CURSOR, ghost_mark::FILL_OPACITY),
            px(ghost_mark::BORDER),
            color(palette::CURSOR),
            BorderStyle::default(),
        ));
    }

    /// Translucent preview of a note: the one the Pen tool will place at the hovered lane/tick
    /// (`GhostNote`), or one of the note brush's.
    fn ghost(&mut self, ghost: GhostNote) {
        if !self.layout.shows(ghost.tick) {
            return;
        }
        if ghost.kind == NoteKind::Click {
            let y = self.layout.y(ghost.tick) as f32;
            self.hline(
                self.layout.lanes.0 as f32,
                self.layout.lanes.1 as f32,
                y,
                colorref(palette::SIGNATURE, GHOST_ALPHA),
            );
            return;
        }
        if ghost.kind == NoteKind::Air {
            let y = self.layout.y(ghost.tick) as f32;
            let left = self.layout.x(f64::from(ghost.x) / LANES).round() as f32 + 1.0;
            let right = self
                .layout
                .x(f64::from(ghost.x + ghost.width) / LANES)
                .round() as f32
                - 1.0;
            let bgr = if matches!(
                ghost.direction,
                Direction::Down | Direction::DownLeft | Direction::DownRight
            ) {
                palette::AIR_DOWN
            } else {
                palette::AIR_UP
            };
            let frame = self.outline(left, y - NOTE_HALF_HEIGHT, right, y + NOTE_HALF_HEIGHT);
            self.window.paint_quad(quad(
                frame,
                px(NOTE_RADIUS),
                colorref(bgr, GHOST_ALPHA),
                px(1.0),
                colorref(palette::FOREGROUND, GHOST_ALPHA),
                BorderStyle::default(),
            ));
            return;
        }
        let long_attribute = if is_long(ghost.kind) {
            LongAttribute::Begin
        } else {
            LongAttribute::None
        };
        let preview = Note::new(
            ghost.kind,
            long_attribute,
            Tick(ghost.tick),
            ghost.x,
            ghost.width,
        );
        self.note_tinted(&preview, GHOST_ALPHA);
    }

    /// One note or one node of a long note (`FUN_1400189a0`).
    fn note(&mut self, note: &Note) {
        let long = is_long(note.kind);
        let control = matches!(note.long_attribute, LongAttribute::Control | LongAttribute::CurveControl);
        if long && control && !self.options.control_notes {
            return;
        }
        let opacity = self.opacity(note);
        self.note_tinted(note, opacity);
    }

    /// Renders `note` with an explicit `opacity` (used by both normal notes and `GhostNote` previews).
    fn note_tinted(&mut self, note: &Note, opacity: f32) {
        let long = is_long(note.kind);
        let tint = |bgr: u32| colorref(bgr, opacity);
        let y = self.layout.y(note.tick.0) as f32;
        let left = self.layout.x(f64::from(note.x) / LANES).round() as f32 + 1.0;
        let right = self.layout.x(f64::from(note.x + note.width) / LANES).round() as f32 - 1.0;
        let center = self
            .layout
            .x((f64::from(note.x) + f64::from(note.width) * 0.5) / LANES)
            .round() as f32;
        let (top, bottom) = (y - NOTE_HALF_HEIGHT, y + NOTE_HALF_HEIGHT);
        let inner = self.inner_width(note);
        let frame = self.outline(left, top, right, bottom);

        if note.kind == NoteKind::Damage {
            self.window.paint_quad(quad(
                frame,
                px(0.0),
                tint(palette::DAMAGE),
                px(1.0),
                tint(palette::FOREGROUND),
                BorderStyle::default(),
            ));
            return;
        }

        let attached_air_color = note
            .children
            .iter()
            .find(|c| c.kind == NoteKind::Air)
            .map(|air| {
                let down = matches!(
                    air.direction,
                    Direction::Down | Direction::DownLeft | Direction::DownRight
                );
                if down == (air.ex_attribute == ExAttribute::Invert) {
                    palette::AIR_UP
                } else {
                    palette::AIR_DOWN
                }
            });
        let is_ex_head = note.long_attribute == LongAttribute::Begin
            && note.ex_attribute == ExAttribute::ExJudge;
        let long_color = |bgr: u32| {
            if is_ex_head {
                palette::EX_TAP
            } else {
                attached_air_color.unwrap_or(bgr)
            }
        };
        let background = match (note.kind, note.long_attribute) {
            (NoteKind::Tap, _) => Some(palette::TAP),
            (NoteKind::ExTap, _) => Some(palette::EX_TAP),
            (NoteKind::Flick, _) => Some(palette::FLICK),
            (NoteKind::Hold | NoteKind::HeavenHold, LongAttribute::Begin | LongAttribute::End) => {
                Some(long_color(palette::HOLD))
            }
            (NoteKind::Slide, LongAttribute::Begin | LongAttribute::Step | LongAttribute::End) => {
                Some(long_color(palette::SLIDE))
            }
            _ => None,
        };
        let background = background.map_or_else(gpui::transparent_black, tint);
        self.window.paint_quad(quad(
            frame,
            px(NOTE_RADIUS),
            background,
            px(1.0),
            tint(palette::FOREGROUND),
            BorderStyle::default(),
        ));
        if note.kind == NoteKind::Flick {
            let half = inner as f32 * 0.5;
            self.rectangle(
                center - half,
                top,
                center + half,
                bottom,
                tint(palette::FLICK_CENTER),
            );
        }

        if long && note.long_attribute == LongAttribute::CurveControl {
            let diamond = [
                (center, y - DIAMOND),
                (center + DIAMOND, y),
                (center, y + DIAMOND),
                (center - DIAMOND, y),
            ];
            self.polygon(&diamond, tint(palette::CURVE_CONTROL));
            self.polyline(&diamond, true, 1.0, tint(palette::FOREGROUND));
        }
        if !long || note.long_attribute == LongAttribute::Begin {
            let width = if note.kind == NoteKind::Flick {
                (f64::from(inner) * FLICK_HIGHLIGHT) as i32
            } else {
                inner
            };
            let half = width as f32 * 0.5;
            self.rectangle(
                center - half,
                y - 1.0,
                center + half,
                y + 1.0,
                tint(palette::HIGHLIGHT),
            );
        }
    }

    /// The arrow of an AIR (`FUN_140015130`).
    fn air(&mut self, note: &Note) {
        let y = self.layout.y(note.tick.0) as f32;
        let center =
            self.layout
                .x((f64::from(note.x) + f64::from(note.width) * 0.5) / LANES) as i32;
        let inner = self.inner_width(note);
        let (left, right, center) = (
            (center - inner / 2) as f32,
            (center + inner / 2) as f32,
            center as f32,
        );
        // How far the tip of a diagonal arrow moves sideways, before its sign.
        let shift = ((inner / AIR_TIP_SHIFT_DIVISOR) as f32).min(note.width as f32 * AIR_TIP_SHIFT);
        let (base, notch, shoulder, tip) =
            (y - AIR_BASE, y - AIR_NOTCH, y - AIR_SHOULDER, y - AIR_TIP);
        let outline = match note.direction {
            Direction::Up => [
                (left, base),
                (left, shoulder),
                (center, tip),
                (right, shoulder),
                (right, base),
                (center, notch),
            ],
            Direction::Down => [
                (left, tip),
                (left, notch),
                (center, base),
                (right, notch),
                (right, tip),
                (center, shoulder),
            ],
            Direction::UpLeft | Direction::UpRight => {
                let sign = if note.direction == Direction::UpLeft {
                    -1.0
                } else {
                    1.0
                };
                let lean = sign * AIR_LEAN / AIR_LEAN_HEIGHT;
                let tip_x = center + (shift * sign).trunc();
                [
                    (left, base),
                    (left + lean * AIR_LEAN_SHOULDER, shoulder),
                    (tip_x + sign * AIR_LEAN, tip),
                    (right + lean * AIR_LEAN_SHOULDER, shoulder),
                    (right, base),
                    (tip_x + lean * AIR_LEAN_NOTCH, notch),
                ]
            }
            Direction::DownLeft | Direction::DownRight => {
                let sign = if note.direction == Direction::DownLeft {
                    -1.0
                } else {
                    1.0
                };
                // The tail of a downward arrow leans away from where its tip points.
                let tail = -sign * AIR_LEAN;
                let lean = tail / AIR_LEAN_HEIGHT;
                let tip_x = center + (shift * sign).trunc();
                [
                    (left + tail, tip),
                    (left + lean * AIR_LEAN_NOTCH, notch),
                    (tip_x, base),
                    (right + lean * AIR_LEAN_NOTCH, notch),
                    (right + tail, tip),
                    (tip_x + lean * AIR_LEAN_SHOULDER, shoulder),
                ]
            }
            _ => return,
        };
        let down = matches!(
            note.direction,
            Direction::Down | Direction::DownLeft | Direction::DownRight
        );
        let bgr = if down == (note.ex_attribute == ExAttribute::Invert) {
            palette::AIR_UP
        } else {
            palette::AIR_DOWN
        };
        let opacity = self.opacity(note);
        self.polygon(&outline, colorref(bgr, opacity));
        self.polyline(&outline, true, 1.0, colorref(palette::AIR_OUTLINE, opacity));
    }
}

/// The color a fraction `t` of the way from `from` to `to`.
fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(from), Rgba::from(to));
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: lerp(a.r, b.r),
        g: lerp(a.g, b.g),
        b: lerp(a.b, b.b),
        a: lerp(a.a, b.a),
    }
    .into()
}

/// The command and the top left corner of the image of each symmetry box of `slide`, which
/// Margrete draws last (`FUN_1400a1130`); its size is that of a toolbar image.
pub fn curved_slide_icons(
    slide: &CurvedSlide,
    layout: &Layout,
) -> impl Iterator<Item = (u16, (i32, i32))> {
    [Handle::SymmetryH, Handle::SymmetryV]
        .into_iter()
        .filter_map(move |handle| {
            let (left, top, right, bottom) = slide.rectangle(layout, handle);
            let center = (i32::midpoint(left, right), i32::midpoint(top, bottom));
            Some((
                handle.icon()?,
                (center.0 + CURVED_ICON.0, center.1 + CURVED_ICON.1),
            ))
        })
}

/// The row of a body outline at height `y`, interpolated between its neighbors.
fn row_at(rows: &[(f32, f32, f32)], y: f32) -> (f32, f32, f32) {
    for pair in rows.windows(2) {
        let ((y0, l0, r0), (y1, l1, r1)) = (pair[0], pair[1]);
        if y <= y0 && y >= y1 && y0 > y1 {
            let t = (y0 - y) / (y0 - y1);
            return (y, l0 + (l1 - l0) * t, r0 + (r1 - r0) * t);
        }
    }
    let &(_, left, right) = if rows.first().is_some_and(|&(first, ..)| y >= first) {
        &rows[0]
    } else {
        &rows[rows.len() - 1]
    };
    (y, left, right)
}

#[cfg(test)]
mod tests {
    use lumina_editing::{NotePath, Object};
    use chunithm_fumen::model::{
        AirCrushColor, BpmChange, CRUSH_COLOUR_NONE, Chart, Direction, ExAttribute, LongAttribute,
        Note, NoteKind, ObjectId, Tick,
    };

    use super::{
        Drag, c2s_bar_lines, contrasts_with_white, ex_direction_label, is_crush_colorless,
        last_long_child, object_rectangle, row_at,
    };
    use crate::layout::{Layout, ViewState};
    use crate::palette;

    #[test]
    fn object_rectangles_follow_the_lanes_and_label_columns() {
        let mut chart = Chart::new_default();
        chart
            .notes
            .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4));
        chart.events.bpm_changes.push(BpmChange {
            id: ObjectId::new(),
            tick: Tick(480),
            bpm: 150.0,
        });
        let layout = Layout::new(ViewState {
            width: 1280,
            height: 720,
            zoom: 2,
            scroll: 0,
            extended_field: false,
        });
        let (lanes_left, lanes_right) = (layout.lanes.0 as f32, layout.lanes.1 as f32);
        let y = layout.y(480) as f32;
        let quarter = (lanes_right - lanes_left) / 4.0;

        let note = object_rectangle(
            &chart,
            &layout,
            &Object::Note(NotePath::root(0)),
            Drag::default(),
        );
        assert_eq!(
            note,
            Some((
                lanes_left + quarter,
                y - 3.0,
                lanes_left + 2.0 * quarter,
                y + 3.0
            ))
        );
        let bpm = object_rectangle(&chart, &layout, &Object::Bpm(1), Drag::default());
        assert_eq!(bpm, Some((lanes_right, y - 20.0, lanes_right + 50.0, y)));
        assert_eq!(
            object_rectangle(&chart, &layout, &Object::Bpm(2), Drag::default()),
            None
        );
        assert_eq!(
            object_rectangle(
                &chart,
                &layout,
                &Object::Note(NotePath::root(1)),
                Drag::default()
            ),
            None
        );

        // A drag of four lanes and an eighth note carries both along; the label only in time.
        let (dragged, up) = (
            Drag {
                lanes: 4,
                ticks: 240,
                ..Drag::default()
            },
            y - layout.y(720) as f32,
        );
        let note = object_rectangle(&chart, &layout, &Object::Note(NotePath::root(0)), dragged);
        assert_eq!(
            note,
            Some((
                lanes_left + 2.0 * quarter,
                y - up - 3.0,
                lanes_left + 3.0 * quarter,
                y - up + 3.0
            ))
        );
        let bpm = object_rectangle(&chart, &layout, &Object::Bpm(1), dragged);
        assert_eq!(
            bpm,
            Some((lanes_right, y - up - 20.0, lanes_right + 50.0, y - up))
        );

        // Scaled by 2.5 about tick 0 the note is drawn at tick 1200, without moving sideways.
        let scaled = Drag {
            scale: 2.5,
            ..Drag::default()
        };
        let note = object_rectangle(&chart, &layout, &Object::Note(NotePath::root(0)), scaled);
        let at = layout.y(1200) as f32;
        assert_eq!(
            note,
            Some((
                lanes_left + quarter,
                at - 3.0,
                lanes_left + 2.0 * quarter,
                at + 3.0
            ))
        );
    }

    #[test]
    fn bookmark_ink_follows_the_flag_color() {
        assert!(contrasts_with_white(0x00_0000));
        assert!(contrasts_with_white(0xcc_0000));
        assert!(!contrasts_with_white(0xff_ffff));
        assert!(!contrasts_with_white(0x00_ccff));
    }

    #[test]
    fn row_at_interpolates_between_outline_rows() {
        let rows = [
            (100.0, 0.0, 10.0),
            (50.0, 20.0, 30.0),
            (50.0, 40.0, 50.0),
            (0.0, 40.0, 50.0),
        ];
        assert_eq!(row_at(&rows, 75.0), (75.0, 10.0, 20.0));
        assert_eq!(row_at(&rows, 25.0), (25.0, 40.0, 50.0));
        assert_eq!(row_at(&rows, 100.0), (100.0, 0.0, 10.0));
        assert_eq!(row_at(&rows, 0.0), (0.0, 40.0, 50.0));
    }

    #[test]
    fn c2s_bar_lines_respect_met_zero_suppression_and_resets() {
        let meters = [
            (Tick(0), 4, 4),
            (Tick(1920 * 2), 0, 4),
            (Tick(1920 * 5), 3, 4),
        ];
        let bars = c2s_bar_lines(&meters, 1920 * 7);
        let ticks: Vec<i32> = bars.iter().map(|b| b.tick).collect();
        // Bar 0 (0), Bar 1 (1920), MET 0/4 start (3840) — suppressed across 5760 & 7680 —
        // MET 3/4 start (9600), next 3/4 bar (11040), next 3/4 bar (12480).
        assert_eq!(ticks, vec![0, 1920, 3840, 9600, 11040, 12480]);
        assert_eq!(bars[0].signature, Some((4, 4)));
        assert_eq!(bars[0].beats, vec![480, 960, 1440]);
        assert_eq!(bars[2].signature, Some((0, 4)));
        assert!(bars[2].beats.is_empty());
        assert_eq!(bars[3].signature, Some((3, 4)));
        assert_eq!(bars[3].beats, vec![9600 + 480, 9600 + 960]);
    }

    #[test]
    fn ex_direction_label_covers_hxd_sxd_hhx_and_ignores_plain_long_heads() {
        for kind in [NoteKind::Hold, NoteKind::HeavenHold, NoteKind::Slide] {
            let mut note = Note::new(kind, LongAttribute::Begin, Tick(0), 0, 4);
            note.direction = Direction::RotateRight;
            assert_eq!(ex_direction_label(&note), None);
            note.ex_attribute = ExAttribute::ExJudge;
            assert_eq!(ex_direction_label(&note), Some("RR"));
        }
        let mut flick = Note::new(NoteKind::Flick, LongAttribute::None, Tick(0), 0, 4);
        flick.direction = Direction::Left;
        assert_eq!(ex_direction_label(&flick), Some("L"));
    }

    #[test]
    fn last_long_child_ignores_trailing_attached_air_child() {
        let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(0), 0, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(960), 0, 4));
        hold.children.push(Note::new(NoteKind::Air, LongAttribute::None, Tick(0), 0, 4));
        let last = last_long_child(&hold, &[]).expect("end child found");
        assert_eq!(last.kind, NoteKind::Hold);
        assert_eq!(last.tick, Tick(960));
    }

    #[test]
    fn crush_color_palette_matches_chunithm_table_and_colorless_sentinels() {
        assert!(is_crush_colorless(CRUSH_COLOUR_NONE));
        assert!(is_crush_colorless(AirCrushColor::None as u8));
        assert!(!is_crush_colorless(AirCrushColor::Red as u8));
        assert_eq!(
            palette::air_crush_color(AirCrushColor::Red as u8),
            palette::AIR_CRUSH_COLORS[0]
        );
        assert_eq!(
            palette::air_crush_color(AirCrushColor::Black as u8),
            palette::AIR_CRUSH_COLORS[13]
        );
        assert_eq!(
            palette::air_crush_color(AirCrushColor::None as u8),
            palette::AIR_CRUSH
        );
    }
}
