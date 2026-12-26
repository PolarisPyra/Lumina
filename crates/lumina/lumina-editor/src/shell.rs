//! The main window: menu bar, toolbars, chart view and status bar.

// Rust guideline compliant 2026-10-09

#![expect(
    clippy::cast_precision_loss,
    reason = "pixel coordinates are far below the 2^24 limit of f32"
)]

use std::cell::{Cell, RefCell};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::{fmt, fs, iter, mem};

use gpui::{
    AnyWeakEntity, App, AsyncWindowContext, Bounds, ClipboardItem, CursorStyle, DispatchPhase, Div,
    Entity, ExternalPaths, FocusHandle, Focusable, Hsla, Image, KeyDownEvent, KeyUpEvent,
    Keystroke, Modifiers, ModifiersChangedEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PathPromptOptions, Pixels, Point, PromptLevel, Rgba, ScrollDelta, ScrollEvent,
    SharedString, Task, WeakEntity, Window, canvas, div, img, prelude::*, px, svg,
};
use lumina_audio::MusicTags;
use lumina_playback::Engine;
use lumina_editing::adjust::{self, Target};
use chunithm_fumen::combo::{ComboCount, Rules, combo_points};
use lumina_editing::long::{self, Joint};
use lumina_editing::{
    History, NotePath, Object, Selection, attributes, clipboard, events, commands, repeat, transform,
};
use chunithm_fumen::{FormatError, c2s};
use umiguri_charting::{mgcf, mgxc, sus, ugc};
use chunithm_fumen::model::{
    Chart, DEFAULT_BPM, FIELD_LANES, LongAttribute, Note, NoteKind, ObjectId, SONG_ID_PREFIX, Tick,
    UNTITLED_TITLE,
};

use crate::air_shapes;
use crate::brush;
use crate::command_id;
use crate::command_line;
use crate::curved_slide::{
    self, CurvePreset, CurvedSlide, CurvedSlides, Handle, Pointer, Recipes, SampledPoint,
};
use crate::design::TypeScale as _;
use crate::gap_fill;
use crate::hit::{self, Hit, ImageEnd};
use crate::i18n;
use crate::layout::{Layout, MAX_ZOOM, ViewState, bottom_margin, zoom_divisor};
use crate::menus::{ACCELERATORS, Key};
use crate::note_filter::NoteFilter;
use crate::patterns;
use crate::pen::{self, Grip, NoteType, Pen};
use crate::reference_images;
use crate::scrollbar::{self, Part, ScrollSteps};
use crate::settings::{self, Settings};
use crate::single_instance;
use crate::slide_presets;
use crate::split;
use crate::timeline::{self, Drag, FrameHandle};
use crate::view_cursor::{CursorFade, ViewCursor};

use playback::PlayFrom;
use toolbar::{ComboList, Toolbar};

mod about_dialog;
mod bookmark_dialog;
mod bookmarks_dialog;
mod bpm_dialog;
mod chart_browser_dialog;
mod compatibility_dialog;
mod curve_dialog;
mod customize_dialog;
mod dock;
mod image_dialog;
mod menubar;
mod notice_dialog;
mod panes;
mod playback;
pub(crate) use playback::FrameClock;
mod preference_dialog;
pub(crate) mod prompt;
mod property_dialog;
mod script_dialog;
mod snap_dialog;
mod split_view;
mod surfride_preview_dialog;
mod titlebar;
mod toolbar;
mod value_dialog;
pub(crate) mod video_export;

/// The end of the window title (`FUN_1400e89a0`).
const APP_TITLE: &str = "Lumina";
/// Name of a chart that has no file yet (MFC's string 61443).
const UNTITLED: u16 = 61443;
/// Extension Save As adds to a name without one (string 128, the document template).
const CHART_EXTENSION: &str = "mgxc";
/// Extension File > Export / Export As adds to a name without one (`DAT_140393c10`).
const UGC_EXTENSION: &str = "ugc";
/// The question before a modified chart is closed (MFC's string 61699).
const ASK_TO_SAVE: u16 = 61699;
/// The report of a failed save (MFC's string 61698).
const FAILED_TO_SAVE: u16 = 61698;
/// Export prompts (strings 352, 353, 384; `FUN_1400de740`, `FUN_1400d0640`).
const EXPORT_FAILED: u16 = 352;
const SONG_ID_REQUIRED: u16 = 353;
const EXPORT_SUCCEEDED: u16 = 384;
/// Status bar text while nothing else is reported (string 57345).
const READY: u16 = 57345;
/// File > Quit (`ID_APP_EXIT`).
pub(super) const QUIT_ID: u16 = 57665;
/// Title line of the Calculate Combo report (string 387).
const COMBO_REPORT: u16 = 387;
/// The notice after View > Language chooses another language; Margrete has it in English only,
/// outside the resources (`FUN_1400eaea0`).
const LANGUAGE_CHANGED: &str =
    "Changed the display language.\nRestart this app for the changes to take effect";

/// Fixed tick step for `Ctrl+Up` / `Ctrl+Down` cursor movement (`FUN_1400de170`, 1 beat = 480 ticks).
const CURSOR_KEY_STEP: i32 = 480;
/// Ticks the pointer snaps to in a new view, an eighth of a 4/4 bar (`DAT_1404066d0`).
const DEFAULT_SNAP: i32 = 240;
/// Zoom level of a new view. Provisional, see `docs/rendering.md` §6.
const DEFAULT_ZOOM: i32 = 2;
/// Pixels within which a dragged Curved SLIDE anchor snaps to the begin or end of a slide.
const SNAP_PIXELS: f32 = 8.0;
/// How far the pointer may travel between pressing and releasing on an event label and still
/// count as a click, which opens the label's dialog instead of moving the event.
const CLICK_SLOP: f32 = 4.0;
/// Wheel units of one notch (`WHEEL_DELTA`).
const WHEEL_NOTCH: i32 = 120;
/// Lines GPUI reports for one wheel notch on Linux (its `SCROLL_LINES`, under X11 and Wayland).
pub(super) const LINES_PER_NOTCH: f32 = 3.0;
/// The key that, held, makes the wheel step through the note types (`VK_TAB`).
const TAB: &str = "tab";
/// Ticks one wheel unit scrolls at zoom level 0 (`FUN_1400e3060`).
const WHEEL_TICKS: i32 = 4;
/// Wheel units of a pixel of smooth scrolling, so that a notch is 48 pixels as at zoom level 0.
const WHEEL_PIXEL: f32 = 2.5;
/// The snaps Shift+wheel and the Division dropdown step through, in ticks (`1/3` .. `1/1920`).
const SNAPS: [i32; 17] = [
    640, 480, 320, 240, 160, 120, 80, 60, 40, 30, 20, 15, 10, 5, 4, 2, 1,
];
/// How often a drag outside the view scrolls it (60 FPS smooth scrolling).
const EDGE_INTERVAL: Duration = Duration::from_millis(16);
/// Least change of a stretch's scale that redraws it, across and along the time axis.
const SCALE_CHANGE_X: f64 = 1e-4;
const SCALE_CHANGE_Y: f32 = 1e-4;
/// How often the window looks for charts that other instances were asked to open, in milliseconds.
const OPEN_REQUEST_POLL_MS: u64 = 50;
/// Time scale of a stamped pattern in a new view, in percent.
const UNSCALED_STAMP: i32 = 100;
/// How often the progress of a video export is redrawn, in milliseconds.
const EXPORT_PROGRESS_POLL_MS: u64 = 100;
/// Steps of a preset's scale per unit, and the smallest and largest scale.
const PRESET_SCALE_STEPS: f32 = 10.0;
const PRESET_SCALE_MIN: f32 = 0.25;
const PRESET_SCALE_MAX: f32 = 2.5;
/// How far a preset's scale may be off 1 and still leave its paths alone.
const PRESET_SCALE_TOLERANCE: f32 = 1e-4;
/// Pixels past the view's edge that add its normal speed once more to a drag's scrolling, and the
/// most that is added.
const EDGE_SPEED_REACH: f32 = 48.0;
const EDGE_SPEED_GAIN_MAX: f32 = 2.5;
/// Ticks of [`EDGE_INTERVAL`] a scroll step of the scroll bar's arrow is spread over.
const EDGE_STEP_SHARE: f32 = 9.0;
/// Width of the bar that shows where a dragged splitter lands.
const SPLIT_TRACKER_BAR_WIDTH: f32 = 2.0;
/// Space kept free below the longest menu.
const MENU_BOTTOM_SPACE: f32 = 16.;
/// How far the BPM of a first event may be off the default and still count as untouched.
const BPM_TOLERANCE: f64 = 1e-6;

/// Width and height of one image of a toolbar bitmap.
const ICON: (f32, f32) = (16.0, 15.0);

/// What the left mouse button does in the chart view (`DAT_1404066cc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    /// Places notes; the tool of a new view.
    Pen,
    /// Drags out a rectangle and selects what lies inside.
    Select,
    /// Deletes the note or event under a click, or what a dragged rectangle selects.
    Eraser,
    /// Attribute Editing Mode: a click on a note opens the popup of its attributes (menu 509).
    Attribute,
}

/// A drag of the note brush ([`brush`]): the press and the pointer, as fractional lane and
/// snapped tick, and whether it is the erase brush (Eraser+Alt).
#[derive(Debug, Clone, Copy)]
struct BrushDrag {
    from: (f32, i32),
    to: (f32, i32),
    erase: bool,
}

/// A drag of the Select tool (`CMouseActionSelect2`) or the Eraser (`CMouseActionEraseNotes2`).
#[derive(Debug, Clone, Copy)]
struct Marquee {
    /// Whether the Eraser drags, which deletes on release.
    erase: bool,
    /// Whether Shift was held when the drag began, to select attached notes on their own.
    each: bool,
    /// Lane and snapped tick where the drag began.
    start: (f32, i32),
    /// Lane and snapped tick under the pointer.
    end: (f32, i32),
}

impl Marquee {
    /// The dragged-out region, once the pointer has left both the lane and the tick it began at.
    fn region(&self) -> Option<commands::Region> {
        #[expect(clippy::float_cmp, reason = "Margrete compares the two lanes exactly")]
        let moved = self.start.0 != self.end.0 && self.start.1 != self.end.1;
        moved.then(|| commands::Region {
            // Truncated toward zero, as Margrete converts the lanes (`FUN_14000e680`).
            lanes: (
                self.start.0.min(self.end.0) as i32,
                self.start.0.max(self.end.0) as i32 + 1,
            ),
            ticks: (
                Tick(self.start.1.min(self.end.1)),
                Tick(self.start.1.max(self.end.1)),
            ),
        })
    }
}

/// A drag of the selection by its frame (`CMouseActionMoveSelection2`).
#[derive(Debug, Clone, Copy)]
struct Carry {
    /// Lane and unsnapped tick where the drag began.
    start: (f32, i32),
    /// Lanes the selection may move by, to the left and to the right, before it leaves the field.
    lanes: (f32, f32),
    /// First tick of the selection; it cannot move below tick 0.
    first: i32,
    /// Lanes and ticks dragged so far.
    by: (i32, i32),
}

impl Carry {
    /// The drag with the pointer at lane and unsnapped tick `at` (`FUN_1400a7f50`).
    ///
    /// Margrete snaps the pointer and moves by the difference, which keeps a selection that
    /// starts off the grid (traced AIR art) off it. The port snaps where the selection's first
    /// tick lands instead, with `snap`, so it settles on the measures and their subdivisions; a
    /// selection already on the grid moves just as in Margrete. It stays put until the snapped
    /// pointer leaves its starting cell, so a click does not pull art onto the grid.
    fn to(self, at: (f32, i32), snap: impl Fn(i32) -> i32) -> Self {
        // Not `clamp`: Margrete applies the left limit first, and the limits can cross when the
        // selection is wider than the field.
        let lanes = (at.0 - self.start.0).max(self.lanes.0).min(self.lanes.1);
        let ticks = if snap(at.1) == snap(self.start.1) {
            0
        } else {
            snap((self.first + at.1 - self.start.1).max(0)).max(0) - self.first
        };
        Self {
            by: (lanes as i32, ticks),
            ..self
        }
    }
}

/// Cursor for one of the eight selection-frame resize grabbers.
const fn frame_handle_cursor(handle: FrameHandle) -> ViewCursor {
    match handle {
        FrameHandle::Top | FrameHandle::Bottom => ViewCursor::SizeNs,
        FrameHandle::Left | FrameHandle::Right => ViewCursor::SizeWe,
        FrameHandle::TopLeft | FrameHandle::BottomRight => ViewCursor::SizeNwse,
        FrameHandle::TopRight | FrameHandle::BottomLeft => ViewCursor::SizeNesw,
    }
}

/// A drag of one of the eight resize grabbers on the selection frame, scaling the selection live
/// in lanes and/or time from a clean pre-drag snapshot.
#[derive(Debug, Clone)]
struct Stretch {
    /// Clean chart snapshot taken when the handle was pressed (prevents cumulative drift).
    base_chart: Rc<Chart>,
    /// Selection snapshot taken when the handle was pressed.
    base_selection: Selection,
    /// First and last tick of the original selection (`FUN_140010320`).
    tick_span: (i32, i32),
    /// Leftmost and rightmost lane edges of the original selection.
    lane_span: Option<(i32, i32)>,
    /// Inclusive field lane bounds `(min_lane, max_lane)` for horizontal clamping.
    field_lanes: (i32, i32),
    /// Which grabber of the selection frame is held.
    handle: FrameHandle,
    /// Horizontal lane scale factor so far.
    scale_x: f64,
    /// Vertical tick scale factor so far.
    scale_y: f32,
}

impl Stretch {
    /// Tick held fixed during vertical scaling (view `+0x10c`).
    const fn anchor_tick(&self) -> i32 {
        if self.handle.bottom() {
            self.tick_span.1
        } else {
            self.tick_span.0
        }
    }

    /// Lane edge held fixed during horizontal scaling.
    fn anchor_lane(&self) -> f64 {
        let Some((left, right)) = self.lane_span else {
            return 0.0;
        };
        if self.handle.left() {
            f64::from(right)
        } else {
            f64::from(left)
        }
    }

    /// Scaling parameters for [`commands::scale_selection_2d`].
    fn parameters(&self) -> commands::Scale2D {
        commands::Scale2D {
            anchor_lane: self.anchor_lane(),
            scale_x: self.scale_x,
            anchor_tick: self.anchor_tick(),
            scale_y: self.scale_y,
            field_lanes: self.field_lanes,
        }
    }

    /// Updates `(scale_x, scale_y)` for pointer `(raw_lane, raw_tick, snapped_tick)`, returning
    /// `true` if either scale changed.
    ///
    /// - Edge handles scale only their axis; corner handles scale both (hold `Shift` to lock
    ///   aspect ratio).
    /// - The dragged edge snaps to the grid (hold `Alt` for smooth), falling back to raw ticks
    ///   whenever the snapped tick would collapse onto or past the anchor.
    fn update(
        &mut self,
        raw_lane: f32,
        raw_tick: i32,
        snapped_tick: i32,
        shift: bool,
        alternate: bool,
    ) -> bool {
        let mut sx = self.scale_x;
        let mut sy = self.scale_y;

        if self.handle.has_y() {
            let (first, last) = self.tick_span;
            if last > first {
                let scale_for = |tick: i32| -> Option<f32> {
                    if self.handle.bottom() {
                        let by = tick.max(0) - last;
                        (by < 0).then(|| by as f32 / (first - last) as f32)
                    } else {
                        let by = tick - first;
                        (by >= 1).then(|| by as f32 / (last - first) as f32)
                    }
                };
                let next_y = if alternate {
                    scale_for(raw_tick)
                } else {
                    scale_for(snapped_tick).or_else(|| scale_for(raw_tick))
                };
                if let Some(y) = next_y {
                    sy = y;
                }
            }
        }

        if self.handle.has_x()
            && let Some((left, right)) = self.lane_span
            && right > left
        {
            let (min_l, max_l) = (f64::from(self.field_lanes.0), f64::from(self.field_lanes.1));
            let clamped = f64::from(raw_lane).clamp(min_l, max_l);
            let span = f64::from(right - left);
            let (by, max_span) = if self.handle.left() {
                (f64::from(right) - clamped, f64::from(right) - min_l)
            } else {
                (clamped - f64::from(left), max_l - f64::from(left))
            };
            if by >= 0.5 {
                sx = (by / span).clamp(1.0 / span, (max_span / span).max(1.0 / span));
            }
        }

        if shift
            && self.handle.has_x()
            && self.handle.has_y()
            && let Some((left, right)) = self.lane_span
            && right > left
            && self.tick_span.1 > self.tick_span.0
        {
            let span_x = f64::from(right - left);
            let span_y = f64::from(self.tick_span.1 - self.tick_span.0);
            let (min_l, max_l) = (f64::from(self.field_lanes.0), f64::from(self.field_lanes.1));
            let max_horizontal = if self.handle.left() {
                (f64::from(right) - min_l) / span_x
            } else {
                (max_l - f64::from(left)) / span_x
            };
            let max_vertex = if self.handle.bottom() {
                f64::from(self.tick_span.1) / span_y
            } else {
                f64::INFINITY
            };
            let min_s = (1.0 / span_x).max(1.0 / span_y);
            let max_s = max_horizontal.min(max_vertex).max(min_s);
            let dominant = if (sx - 1.0).abs() >= (f64::from(sy) - 1.0).abs() {
                sx
            } else {
                f64::from(sy)
            };
            let locked = dominant.clamp(min_s, max_s);
            sx = locked;
            sy = locked as f32;
        }

        let changed = (sx - self.scale_x).abs() > SCALE_CHANGE_X || (sy - self.scale_y).abs() > SCALE_CHANGE_Y;
        if changed {
            self.scale_x = sx;
            self.scale_y = sy;
        }
        changed
    }
}

/// A drag of one note with the Pen tool (`CMouseActionResizeNote`, `CMouseActionMoveNote`).
#[derive(Debug, Clone)]
struct Stroke {
    /// The note being dragged.
    note: NotePath,
    grip: Grip,
}

/// A Pen press on a note that a click adds to, held until the release or a drag decides.
///
/// A release within [`CLICK_SLOP`] of the press adds the AIR or point the click names, as a
/// press did at once before. A drag past the slop moves what was pressed instead, so dragging
/// a note to a new place never adds one: a note head follows its [`Stroke`], a long-note body
/// carries the whole long note.
#[derive(Debug, Clone)]
struct PendingInsert {
    /// What the press landed on.
    hit: Hit,
    /// View pixel of the press.
    at: (i32, i32),
    /// Window position of the press, to measure the slop from.
    from: Point<Pixels>,
    /// `insert_note`'s `point`: asks for a point on a long-note body, with Shift's state.
    point: Option<bool>,
}

/// A drag of a reference image with the Pen tool (`CMouseActionReferenceImageMove`,
/// `CMouseActionReferenceImageResize`).
#[derive(Debug, Clone, Copy)]
struct ImageDrag {
    /// Index of the image.
    index: usize,
    /// The end being dragged, or `None` when the middle handle moves the whole image.
    end: Option<ImageEnd>,
    /// Pixels between the pointer and the row of the dragged edge when the drag began; the
    /// bottom edge for the middle handle.
    offset: i32,
}

/// The note brush drag under way: the drag, the points its pointer went through as
/// fractional lane and snapped tick, and the chart its release leaves with the notes drawn as
/// ghosts meanwhile (each with whether it is marked: it lands on a note, or the erase brush
/// removes it).
#[derive(Debug)]
struct Brushing {
    drag: BrushDrag,
    path: Vec<(f32, i32)>,
    preview: Option<(Rc<Chart>, BrushGhosts)>,
}

/// A drag of a Curved SLIDE handle (`CMouseActionCurvedSlideHandle`).
#[derive(Debug)]
struct CurvedDrag {
    /// Index of the Curved SLIDE.
    index: usize,
    handle: Handle,
    /// Where in the handle it was pressed.
    offset: (i32, i32),
    /// The active Curved SLIDEs as they were when a `Ctrl` drag of a begin or end anchor
    /// started moving or stretching them together.
    group: Option<Vec<CurvedSlide>>,
}

/// What the left button held over the window's editing surfaces is doing.
///
/// A press picks exactly one gesture and the release, Esc, or a press that finds the last
/// release missing returns it to [`Gesture::Idle`]. Being one value, two drags can never run
/// at once, a press can never place a note while it also selects or drags, and nothing a
/// gesture held outlives it.
#[derive(Debug, Default)]
enum Gesture {
    /// No button is held.
    #[default]
    Idle,
    /// The button is down, but the press already did all it does; the release does nothing.
    Held,
    /// A Pen press on a note, a click or a drag until the pointer leaves [`CLICK_SLOP`].
    Pending {
        insert: PendingInsert,
        /// The note head a drag would move.
        stroke: Option<Stroke>,
    },
    /// The Pen tool drags one note.
    Note(Stroke),
    /// The selection is dragged by its frame.
    Carry(Carry),
    /// A grabber of the selection frame scales the selection.
    Stretch(Box<Stretch>),
    /// The Select tool or the Eraser drags out a rectangle.
    Marquee(Marquee),
    /// The note brush or the erase brush paints.
    Brush(Box<Brushing>),
    /// An event label is pressed; `click` is where, until the pointer leaves the slop and the
    /// press becomes a drag of the label.
    Event {
        object: Object,
        click: Option<Point<Pixels>>,
    },
    /// The Eraser was pressed on an event label (`CMouseActionEraseEvent`).
    EraseEvent(Object),
    /// The Eraser was pressed on a reference image (`CMouseActionReferenceImageErase`).
    EraseImage(usize),
    /// A reference image is moved or resized.
    Image(ImageDrag),
    /// A Curved SLIDE handle is dragged.
    Curved(Box<CurvedDrag>),
    /// The playback volume thumb is dragged: where it was pressed and its level then.
    Volume { from: f32, level: i32 },
    /// The Project SEKAI note speed thumb is dragged: where it was pressed and the speed then.
    Speed { from: f32, speed: f64 },
}

/// The open transaction of a press: the chart before the button went down, while the edits of
/// the press and its drag wait to become one undo step on release.
#[derive(Debug)]
struct Press {
    before: Rc<Chart>,
    /// [`History::generation`] at the press. A step recorded since (an AIR trace placed, say)
    /// makes the snapshot stale: restoring it would drop that step's notes.
    generation: u64,
}

/// Target format for `File > Import > ...` with format-specific file extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ImportFormat {
    /// CHUNITHM official chart (`.c2s`).
    Chunithm,
    /// Sliding Universal Score (`.sus`).
    Sus,
    /// Project SEKAI chart (`.usc`, `.sus`, `.json`, `.gz`).
    Sekai,
    /// Sonolus level / collection package (`.json`, `.gz`, `.scp`).
    Sonolus,
    /// UMIGURI / Margrete chart (`.mgxc`, `.mgcf`, `.ugc`).
    Umiguri,
}

impl ImportFormat {
    pub(super) const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Chunithm => &["c2s"],
            Self::Sus => &["sus"],
            Self::Sekai => &["usc", "sus", "json", "gz"],
            Self::Sonolus => &["json", "gz", "scp"],
            Self::Umiguri => &["mgxc", "mgcf", "ugc"],
        }
    }
}

/// The commands of the main menu that are implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    New,
    Open,
    Import,
    /// File > Import > <format>: imports a specific chart format with its extensions.
    ImportFormat(ImportFormat),
    /// File > Export as CHUNITHM (.c2s)...
    ExportC2s,
    /// File > Export Chart as Video...
    ExportChartVideo,
    /// File > Import Music...: chooses an audio file, applies its path to Chart Property and
    /// fills metadata from MusicBrainz Picard / audio tags.
    ImportMusic,
    Save,
    SaveAs,
    /// File > Chart Property (32776): opens the Basic Info / Comments dialog.
    ChartProperty,
    /// Tools > Preference (32904): opens the General / Play preferences dialog.
    Preferences,
    /// Tools > SurfRide (.srd) Previewer...: browse and preview all CHUNITHM `.srd` animations.
    SurfRidePreviewer,
    /// `F3` (33033): toggles the native embedded UMIGURI Play pane.
    ToggleUmiguriPlay,
    /// File > Export (`F5`, 32783) or Export As... (32901): writes the chart as `.ugc`.
    Export {
        save_as: bool,
    },
    /// Opens the recent file at this place of File > Open Recent (`ID_FILE_MRU_FILE1` + n).
    OpenRecent(usize),
    /// Chooses the language at this place of View > Language (command 8050 + n, `FUN_1400eb1f0`).
    ChooseLanguage(usize),
    Quit,
    /// Help > About Lumina (57664): opens the About dialog.
    About,
    ZoomIn,
    ZoomOut,
    ToggleControlNotes,
    /// View > Display SLIDE judging area (`33051`).
    ToggleSlideJudgingArea,
    /// Shows or hides the status bar (`ID_VIEW_STATUS_BAR`).
    ToggleStatusBar,
    /// Edit > Disable SLIDE-BEGIN Linking: whether the Pen tool moves the begin of a SLIDE or
    /// AIR-CRUSH alone.
    ToggleBeginLinking,
    /// Edit > Move Selected Notes to Current Timeline (`Ctrl+T`, 32830).
    MoveToTimeline,
    /// Switches the active editing timeline to the given `TIL` id (e.g. from a dimmed note's context menu).
    SwitchTimeline(i32),
    /// Transform > Flip Horizontally (`H`, 32843).
    FlipHorizontally,
    /// Transform > Flip Vertically (`V`, 32844).
    FlipVertically,
    /// Transform > Merge SLIDE - Step (`J`, 32845) or Control (`Shift+J`, 32846).
    MergeSlides(Joint),
    /// Transform > Split SLIDE (`K`, 32848).
    SplitSlides,
    /// Transform > Convert SLIDE to AIR-SLIDE (`G`, 32941).
    SlidesToAirSlides,
    /// Transform > Convert AIR-SLIDE to SLIDE (33023).
    AirSlidesToSlides,
    /// Transform > Merge AIR-CRUSH (32948).
    MergeAirCrushes,
    /// Transform > Split AIR-CRUSH (33053).
    SplitAirCrushes,
    /// Transform > Scale Time (`L`, 32850): opens dialog 329.
    ScaleTime,
    Undo,
    Redo,
    Delete,
    /// Edit > Cut: copies the selection, then deletes it.
    Cut,
    /// Edit > Copy, and Copy Events (Ctrl+Shift+C), which Margrete routes to the same handler
    /// (`FUN_1400df1c0`).
    Copy,
    /// Edit > Paste, or Paste Flipped (`FUN_1400df2c0`).
    Paste {
        flipped: bool,
    },
    /// Edit > Paste (Preserve Timelines): preserves both lanes and each event's/note's timeline.
    #[allow(
        dead_code,
        reason = "command variant kept for keymap and menu deserialization compatibility"
    )]
    PasteExact {
        flipped: bool,
    },
    /// Measure > Insert Measure: inserts an empty measure at the cursor's bar.
    InsertMeasure,
    /// Measure > Delete Measure: deletes the measure at the cursor's bar.
    DeleteMeasure,
    /// Measure > Duplicate Measure: duplicates the measure at the cursor's bar.
    DuplicateMeasure,
    SelectAll,
    Unselect,
    Tool(Tool),
    NoteType(NoteType),
    /// Opens the Script SLIDE dialog on the script of this key, or the first one.
    ScriptSlide(Option<&'static str>),
    /// Tools > Calculate Combo: reports the combo of the chart by note type.
    CalculateCombo,
    /// File > Convert Chart to Image: opens dialog 496.
    ConvertToImage,
    /// File > New window: starts another Margrete beside this one.
    NewWindow,
    /// Opens Insert BPM change event (316), Insert scroll speed change event (318) or Insert
    /// note speed change event (515).
    InsertValue(value_dialog::Kind),
    /// Opens Insert time signature event (317).
    InsertTimeSignature,
    /// Insert > Breaking Marker: adds or removes the marker of the cursor's bar.
    ToggleBreakingMarker,
    /// Insert > Insert Bookmark at Cursor Position: opens Insert Bookmark (536).
    InsertBookmark,
    /// Insert > Edit Bookmarks: opens Edit Bookmark (535).
    EditBookmarks,
    /// Insert > Reference Image: asks for an image and puts it at the cursor.
    InsertReferenceImage,
    /// Insert > Curved Scroll Speed Change Event: opens dialog 585.
    InsertSpeedCurve,
    /// Insert > Curved SLIDE: adds a Curved SLIDE at the cursor, to place before it is
    /// committed.
    InsertCurvedSlide,
    /// Edit Curve (Bézier) in the chart context menu: lifts the `SLIDE` or `AIR-SLIDE` with this
    /// id into the Curved SLIDE editor.
    EditCurve(ObjectId),
    /// Fill Along Slide in the chart context menu: puts a note of the Pen's short note type
    /// (`TAP` when another type is chosen) at each snap step along the `SLIDE` with this id,
    /// over its lanes there.
    FillAlongSlide(ObjectId),
    /// Simplify Slides in the chart context menu: refits the selected `SLIDE`s and
    /// `AIR-SLIDE`s, or the one with this id when none is selected, with fewer notes where
    /// both edges stay within a lane of the old ones.
    SimplifySlides(ObjectId),
    /// Repeat Selection, Repeat Mirrored and Linked Repeat in the chart context menu: puts
    /// `count` copies of the measures the selection spans after them; see
    /// [`lumina_editing::repeat`].
    Repeat {
        count: u32,
        mirrored: bool,
        linked: bool,
    },
    /// Unlink Repeats in the chart context menu: stops keeping linked repeats equal.
    UnlinkRepeats,
    /// Note Brush > pattern in the chart context menu: the pattern of the brush ([`brush`]).
    BrushPattern(brush::Pattern),
    /// Note Brush > Step in the chart context menu: the lane step of the brush.
    BrushStep(i32),
    /// Note Brush > Taper in the chart context menu: whether the brush narrows along a run.
    ToggleBrushTaper,
    /// Note Brush > Mirrored in the chart context menu: whether the run is flipped.
    ToggleBrushMirrored,
    /// Note Brush > Replace Overlapping Notes in the chart context menu.
    ToggleBrushReplace,
    /// Slide Presets in the chart context menu: SLIDEs of a shape at the right-click
    /// ([`slide_presets`]).
    SlidePreset(slide_presets::Preset),
    /// Fill Area with Slide in the chart context menu: SLIDEs over the lanes of the last
    /// Select-tool drag that no HOLD or SLIDE covers ([`gap_fill`]).
    FillArea,
    /// AIR Shapes > shape in the chart context menu: AIR-CRUSH art at the right-click
    /// ([`air_shapes`]).
    AirShape(air_shapes::Shape),
    /// Context-menu Flat Outlines: puts a 2D `height = 0` AIR-CRUSH outline flat on the playfield.
    FlatOutline(air_shapes::Shape),
    /// AIR Shapes > Import Outline... in the chart context menu: asks for an SVG or image and
    /// traces its outline as AIR-CRUSHes at the right-click ([`air_shapes::outline`]).
    ImportOutline,
    /// Save Selection as Pattern... in the chart context menu: asks for a name and saves the
    /// selection in the pattern library ([`patterns`]).
    SavePattern,
    /// Stamp Pattern > name in the chart context menu: pastes this saved pattern at the
    /// right-click, mirrored and scaled in time as the options below the names say.
    StampPattern(usize),
    /// Stamp Pattern > Mirrored in the chart context menu: whether stamps are mirrored.
    ToggleStampMirrored,
    /// Stamp Pattern > Time ×N in the chart context menu: stamps are scaled in time by this / 100.
    StampScale(i32),
    /// Play > Play from Cursor Position, Play from Start, or the Play at Speed button.
    Play(PlayFrom),
    /// Play > Metronome: whether the metronome ticks the beats while playing.
    ToggleMetronome,
    /// Play > Fix Cursor to Bottom: whether the view keeps the play line near its bottom.
    ToggleFixCursor,
    /// Tools > Snap AIR-CRUSH Art to Divisions: whether moving and resizing a selection of only
    /// AIR-CRUSHes snaps its ticks to the measures and their subdivisions.
    ToggleDivisionSnap,
    /// View > Split View: shows a second chart view beside the first, or closes it.
    ToggleSplit,
    /// F6 and Shift+F6 (`ID_NEXT_PANE`, `ID_PREV_PANE`): activates the other chart view.
    NextPane,
    /// View > Toolbars and Docking Windows: shows or hides a docking pane.
    TogglePane(panes::PaneKind),
    /// View > Toolbars and Docking Windows > Reset Layout: restores the layout of a new profile,
    /// the panes docked around the chart view.
    ResetLayout,
    /// View > Toolbars and Docking Windows: shows or hides one of the four toolbars.
    #[allow(
        dead_code,
        reason = "command variant kept for keymap and menu deserialization compatibility"
    )]
    ToggleToolbar(toolbar::ToolbarId),
    /// View > Lock Toolbars: keeps the toolbars where they are, so they cannot be hidden or
    /// rearranged (`LockToolbars`).
    #[allow(
        dead_code,
        reason = "command variant kept for keymap and menu deserialization compatibility"
    )]
    ToggleLockToolbars,
    /// View > Toolbars and Docking Windows > Customize…: the dialog that shows and hides the
    /// toolbars and panes.
    #[allow(
        dead_code,
        reason = "command variant kept for keymap and menu deserialization compatibility"
    )]
    CustomizeToolbars,
    /// View > Theme: the dark or the light colour scheme (`Theme`).
    SetTheme(crate::design::Mode),
    /// An entry of the open attribute popup, by its id in menu 509.
    Attribute(u16),
    /// Tools > BPM Analyze: estimates the BGM's tempo with `lumina_audio::DecodedAudio`.
    BpmAnalyze,
}

impl Command {
    /// The command behind a Margrete command identifier, if it is implemented.
    fn from_id(id: u16) -> Option<Self> {
        match id {
            command_id::NEW => Some(Self::New),
            command_id::OPEN => Some(Self::Open),
            command_id::IMPORT => Some(Self::Import),
            command_id::SAVE => Some(Self::Save),
            command_id::SAVE_AS => Some(Self::SaveAs),
            command_id::CHART_PROPERTY => Some(Self::ChartProperty),
            command_id::EXPORT => Some(Self::Export { save_as: false }),
            command_id::EXPORT_AS => Some(Self::Export { save_as: true }),
            QUIT_ID => Some(Self::Quit),
            command_id::ABOUT => Some(Self::About),
            command_id::ZOOM_IN => Some(Self::ZoomIn),
            command_id::ZOOM_OUT => Some(Self::ZoomOut),
            command_id::TOGGLE_CONTROL_NOTES => Some(Self::ToggleControlNotes),
            command_id::TOGGLE_SLIDE_JUDGING_AREA => Some(Self::ToggleSlideJudgingArea),
            command_id::TOGGLE_STATUS_BAR => Some(Self::ToggleStatusBar),
            command_id::TOGGLE_BEGIN_LINKING => Some(Self::ToggleBeginLinking),
            command_id::MOVE_TO_TIMELINE => Some(Self::MoveToTimeline),
            command_id::FLIP_HORIZONTALLY => Some(Self::FlipHorizontally),
            command_id::FLIP_VERTICALLY => Some(Self::FlipVertically),
            command_id::MERGE_SLIDES_STEP => Some(Self::MergeSlides(Joint::Step)),
            command_id::MERGE_SLIDES_CONTROL => Some(Self::MergeSlides(Joint::Control)),
            command_id::SPLIT_SLIDES => Some(Self::SplitSlides),
            command_id::SLIDES_TO_AIR_SLIDES => Some(Self::SlidesToAirSlides),
            command_id::AIR_SLIDES_TO_SLIDES => Some(Self::AirSlidesToSlides),
            command_id::MERGE_AIR_CRUSHES => Some(Self::MergeAirCrushes),
            command_id::SPLIT_AIR_CRUSHES => Some(Self::SplitAirCrushes),
            command_id::SCALE_TIME => Some(Self::ScaleTime),
            command_id::UNDO => Some(Self::Undo),
            command_id::REDO => Some(Self::Redo),
            command_id::DELETE => Some(Self::Delete),
            command_id::CUT => Some(Self::Cut),
            command_id::COPY | command_id::COPY_SHIFTED => Some(Self::Copy),
            command_id::PASTE => Some(Self::Paste { flipped: false }),
            command_id::PASTE_FLIPPED => Some(Self::Paste { flipped: true }),
            command_id::SELECT_ALL => Some(Self::SelectAll),
            command_id::UNSELECT => Some(Self::Unselect),
            command_id::PEN_TOOL => Some(Self::Tool(Tool::Pen)),
            command_id::SELECT_TOOL => Some(Self::Tool(Tool::Select)),
            command_id::ERASER_TOOL => Some(Self::Tool(Tool::Eraser)),
            command_id::ATTRIBUTE_TOOL => Some(Self::Tool(Tool::Attribute)),
            command_id::ZIGZAG_SLIDE => Some(Self::ScriptSlide(Some("zigzag"))),
            command_id::SCRIPT_SLIDE => Some(Self::ScriptSlide(None)),
            command_id::CALCULATE_COMBO => Some(Self::CalculateCombo),
            command_id::BPM_ANALYZE => Some(Self::BpmAnalyze),
            command_id::CONVERT_TO_IMAGE => Some(Self::ConvertToImage),
            command_id::PREFERENCES => Some(Self::Preferences),
            command_id::TOGGLE_UMIGURI_PLAY => Some(Self::ToggleUmiguriPlay),
            command_id::NEW_WINDOW => Some(Self::NewWindow),
            command_id::INSERT_BPM => Some(Self::InsertValue(value_dialog::Kind::Bpm)),
            command_id::INSERT_SCROLL_SPEED => Some(Self::InsertValue(value_dialog::Kind::ScrollSpeed)),
            command_id::INSERT_NOTE_SPEED => Some(Self::InsertValue(value_dialog::Kind::NoteSpeed)),
            command_id::INSERT_TIME_SIGNATURE => Some(Self::InsertTimeSignature),
            command_id::TOGGLE_BREAKING_MARKER => Some(Self::ToggleBreakingMarker),
            command_id::INSERT_BOOKMARK => Some(Self::InsertBookmark),
            command_id::EDIT_BOOKMARKS => Some(Self::EditBookmarks),
            command_id::INSERT_REFERENCE_IMAGE => Some(Self::InsertReferenceImage),
            command_id::INSERT_SPEED_CURVE => Some(Self::InsertSpeedCurve),
            command_id::INSERT_CURVED_SLIDE => Some(Self::InsertCurvedSlide),
            command_id::PLAY_FROM_CURSOR => Some(Self::Play(PlayFrom::Cursor)),
            command_id::PLAY_FROM_START => Some(Self::Play(PlayFrom::Start)),
            command_id::PLAY_AT_SPEED => Some(Self::Play(PlayFrom::CursorAtSpeed)),
            command_id::TOGGLE_METRONOME => Some(Self::ToggleMetronome),
            command_id::TOGGLE_FIX_CURSOR => Some(Self::ToggleFixCursor),
            command_id::TOGGLE_SPLIT => Some(Self::ToggleSplit),
            command_id::NEXT_PANE | command_id::PREVIOUS_PANE => Some(Self::NextPane),
            _ => NoteType::from_id(id).map(Self::NoteType),
        }
    }
}

/// The open dialog of the main window, which the editor waits on.
///
/// Dialogs are centred native modals or panels inside the main window (`crate::design::open_dialog`).
/// The dialog layer owns the view while it is open, so it is held weakly here and is
/// released, which clears [`Shell::dialog`], when the dialog closes.
#[derive(Clone)]
struct OpenDialog {
    view: AnyWeakEntity,
}

impl OpenDialog {
    fn new<V: 'static>(view: &Entity<V>) -> Self {
        Self {
            view: view.downgrade().into(),
        }
    }

    /// The dialog's view, if it is a `V` and still open.
    fn view<V: 'static>(&self) -> Option<Entity<V>> {
        self.view.upgrade()?.downcast().ok()
    }
}

impl fmt::Debug for OpenDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OpenDialog")
            .field(&self.view.entity_id())
            .finish()
    }
}

impl Shell {
    /// Opens the view `build` makes as the dialog `specification` describes, and makes it the dialog the
    /// editor waits on until it closes.
    fn open_dialog<V: Render + Focusable>(
        &mut self,
        specification: crate::design::DialogSpecification,
        window: &mut Window,
        context: &mut Context<Self>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> Entity<V> {
        let view = build(window, context);
        let focus = view.focus_handle(context);
        crate::design::open_dialog(window, context, specification, &view, &focus);
        self.track_dialog(&view, context);
        view
    }

    /// Makes `view` the dialog the editor waits on until the view is released.
    fn track_dialog<V: 'static>(&mut self, view: &Entity<V>, context: &mut Context<Self>) {
        let id = view.entity_id();
        context.observe_release(view, move |this, _, context| {
            if this
                .dialog
                .as_ref()
                .is_some_and(|dialog| dialog.view.entity_id() == id)
            {
                this.dialog = None;
            }
            context.notify();
        })
        .detach();
        self.dialog = Some(OpenDialog::new(view));
        context.notify();
    }
}

/// The game the chart view edits; the switch at the top right of the view picks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Game {
    Chunithm,
    Sekai,
}

impl Game {
    const ALL: [Self; 2] = [Self::Chunithm, Self::Sekai];

    const fn setting(self) -> i32 {
        self as i32
    }

    /// Maps a persisted `EditorGame` setting (including legacy `2`=UMIGURI and `3`=Sonolus)
    /// to one of the official game editors.
    const fn from_setting(value: i32) -> Self {
        match value {
            1 | 3 => Self::Sekai,
            _ => Self::Chunithm,
        }
    }

    fn is_level(self) -> bool {
        matches!(self, Self::Sekai)
    }

    fn for_path(path: &Path) -> Self {
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        match ext.as_str() {
            "usc" => Self::Sekai,
            _ if crate::sekai::is_level(path) => Self::Sekai,
            _ => Self::Chunithm,
        }
    }

    pub(super) fn apply_skin(self, settings: &mut Settings) {
        self.apply_skin_inner(settings, false);
    }

    pub(super) fn reload_skin(self, settings: &mut Settings) {
        self.apply_skin_inner(settings, true);
    }

    fn apply_skin_inner(self, settings: &mut Settings, force_reload: bool) {
        use lumina_play_settings::SkinMode;
        match self {
            Self::Chunithm => settings.umiguri.skin_mode = SkinMode::ChunithmData,
            Self::Sekai => {
                if force_reload {
                    crate::sekai::skin::reload(&settings.sekai_data_directory);
                } else {
                    crate::sekai::skin::configure(&settings.sekai_data_directory);
                }
            }
        }
    }
}

/// The main window of the editor.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent switches, each one of Margrete's globals"
)]
pub struct Shell {
    chart: Rc<Chart>,
    selection: Selection,
    history: History,
    /// Linked repeats [`record`] keeps equal; kept for the session only.
    links: Vec<repeat::Link>,
    path: Option<PathBuf>,
    /// Last `.ugc` export path for this chart (`FUN_1400de740`, document `+0x198`).
    export_path: Option<PathBuf>,
    zoom: i32,
    scroll: i32,
    /// Scrolls the view while a drag is outside it; dropping it stops the scrolling.
    edge_scroll: Option<Task<()>>,
    /// Wheel units not acted on yet (view `+0x3e0`).
    wheel: i32,
    /// Whether Tab is held, which Margrete reads with `GetKeyState` when the wheel turns.
    tab_held: bool,
    tab_switch_pending: bool,
    /// Whether Shift is held, as of the last pointer move or modifier change; the Waveform pane
    /// reads it for its offset mode (string 530).
    shift_held: bool,
    /// Whether Alt is held, which shows the menu mnemonics as Windows does.
    alt_held: bool,
    /// Where the pointer was seen last.
    pointer_at: Point<Pixels>,
    /// Cursor of the active view, from where the pointer was seen last ([`Self::update_hover`]).
    hover: ViewCursor,
    /// Whether a hover update waits for the next frame; pointer moves between frames fold into
    /// it, and it always reads the latest position ([`Self::queue_hover`]).
    hover_queued: bool,
    /// Modifiers held at the last pointer move, for the queued hover update.
    hover_modifiers: Modifiers,
    /// The note under the pointer in the chart view while the Front View is shown, whose
    /// nodes the Front View frames (port only).
    hover_note: Option<NotePath>,
    /// The cursor under the pointer and the fade into it.
    cursor_fade: RefCell<CursorFade>,
    control_notes: bool,
    /// View > Display SLIDE judging area (`33051`); off at start.
    slide_judging_area: bool,
    /// Translucent preview note under the pointer when `GhostNote` is enabled.
    ghost_note: Option<timeline::GhostNote>,
    /// Active click-to-place preset state (Slide Presets & AIR Shapes).
    preset_placer: Option<PresetPlacer>,
    /// Cached live preset preview geometry so hover/playback repaints do not rebuild imported traces.
    preset_preview_cache: RefCell<Option<(PresetPreviewKey, Rc<timeline::PresetPreview>)>>,
    /// Bumped on direct in-progress chart mutations outside [`History`] (drags, file loads).
    chart_mut_generation: u64,
    /// Cached spatial note index keyed by [`Self::chart_version`].
    note_index_cache: RefCell<(u64, Rc<timeline::NoteIndex>)>,
    status_bar: bool,
    /// Disable SLIDE-BEGIN Linking (`DAT_1404066da`); off at start and not saved.
    unlink_begins: bool,
    tool: Tool,
    note_type: NoteType,
    /// Width in lanes of the next note the Pen tool creates.
    note_width: i32,
    /// Tick of the cursor line, where Paste puts the copied objects.
    cursor: i32,
    snap: i32,
    /// Timeline being edited, which the Pen puts notes on and whose scroll speeds are shown
    /// (`DAT_1404066d4`).
    timeline: i32,
    /// Frame-driven UI micro-animation state (toolbar gliding indicators and popup entrance).
    ui_motion: toolbar::UiMotion,
    /// The open drop-down list of a combo box of the Edit toolbar.
    combo: Option<ComboList>,
    /// The open dialog, Snap grid interval or the compatibility question, which the window
    /// waits on.
    dialog: Option<OpenDialog>,
    /// Open in-window BPM Analyzer modal (`Tools > BPM Analyze`).
    bpm_dialog: Option<gpui::Entity<bpm_dialog::BpmDialog>>,
    /// The scripts of `scripts/slide` next to the program, read when the window opens.
    scripts: Rc<[lumina_scripting::Script]>,
    /// The compatibility question to ask once the window is drawn, titled with the file name.
    question: Option<String>,
    /// The preferences, read when the window opens and written when it goes away.
    settings: Settings,
    /// The folder of the preferences.
    settings_directory: PathBuf,
    /// How many recent files File > Open Recent keeps: `MRUFiles` as it was when the program
    /// started, as MFC sizes its `CRecentFileList` once.
    recent_count: usize,
    /// The area of the last Select-tool drag, which Fill Area with Slide fills ([`gap_fill`]).
    fill_area: Option<commands::Region>,
    /// Settings of the note brush.
    brush: brush::Brush,
    /// What the held left button is doing; the only drag state there is.
    gesture: Gesture,
    /// The open transaction of the press (Margrete's), if the press edits the chart.
    press: Option<Press>,
    /// The last press created a note, so a double click it starts does not act on that note.
    placed_by_press: bool,
    /// The selection was last built by Ctrl-click rather than by a drag or Select All (view
    /// state `+0x11c`). Copy then leaves the cursor out of the copy origin.
    selection_by_toggle: bool,
    /// Curved SLIDEs not committed yet (document `+0x200`).
    curved_slides: CurvedSlides,
    /// How the Curved SLIDEs committed this session were built, to lift them again exactly.
    recipes: Recipes,
    /// The reference image handle under the pointer while no button is held.
    hot_image: Option<(usize, Option<ImageEnd>)>,
    /// Bitmaps of the reference images, filled while the view is painted.
    image_cache: Rc<RefCell<reference_images::Cache>>,
    /// Where the chart view was painted last, to map the pointer into it.
    view_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// The other chart view while View > Split View shows two.
    split: Option<split_view::Split>,
    menu: menubar::MenuState,
    attribute_menu: Option<menubar::AttributeMenu>,
    context_menu: Option<menubar::ContextMenu>,
    /// Lane and snapped tick of the last right-click on the chart, where Slide Presets go.
    menu_point: (f32, i32),
    /// Names of the saved patterns, read when the context menu opens ([`patterns`]).
    patterns: Vec<String>,
    /// Whether Stamp Pattern mirrors, and its time scale in percent.
    stamp: (bool, i32),
    message: SharedString,
    /// The window title last set, to set it again only when it changes.
    shown_title: String,
    /// The docked toolbars: Standard, Edit, Notes and Play at Speed.
    toolbars: [Toolbar; 4],
    /// The images of bitmap 326, shown only in the menus.
    menu_images: Toolbar,
    /// Takes the keys of the window, for the accelerators.
    focus: FocusHandle,
    /// The sound output, opened on the first playback.
    engine: Option<Engine>,
    playback: Option<playback::Playback>,
    paused_playback: Option<playback::PausedPlayback>,
    /// Play > Metronome (`DAT_1404066dc`); off at start and not saved.
    metronome: bool,
    /// Play > Fix Cursor to Bottom; off at start and not saved.
    fix_cursor: bool,
    loop_a: Option<i32>,
    loop_b: Option<i32>,
    /// Tools > Snap AIR-CRUSH Art to Divisions: moving and resizing a selection of only
    /// AIR-CRUSHes snaps to the grid. Other selections always snap.
    division_snap: bool,
    /// The play command to run once the window is drawn, after the notice that an unsaved
    /// chart plays without music.
    notice: Option<PlayFrom>,
    /// Left edge of the playback volume slider track in window coordinates, for track clicks.
    volume_track_x: Rc<Cell<f32>>,
    /// Left of the Project SEKAI note speed track, for click-to-seek.
    speed_track_x: Rc<Cell<f32>>,
    /// The docking panes.
    panes: panes::Panes,
    /// The game the chart view edits.
    game: Game,
    /// The game the editor switch is sliding to, which the chart view shows once it lands.
    game_pending: Option<Game>,
    /// The Project SEKAI editor, shown in the chart view while [`Game::Sekai`] is picked.
    sekai: Entity<crate::sekai::Workspace>,
    /// View > Visible Notes: which note kinds the chart view lets the user reach; not saved.
    note_filter: NoteFilter,
    /// The languages of View > Language.
    languages: Vec<i18n::Entry>,
    /// The code `conf` names: the display language until View > Language chooses another.
    chosen_language: String,
    /// Removes the single-instance IPC socket when the primary window closes.
    ipc_guard: Option<single_instance::SocketGuard>,
    /// Where the updater stands, which the title bar shows.
    update: titlebar::Update,
    /// The release channel the updater follows, which Preferences > Updates picks.
    update_channel: crate::update::Channel,
    /// Active background chart-to-video export, shown as a progress bar in the status bar.
    video_export: Option<ActiveVideoExport>,
}

/// Active background video export handle owned by [`Shell`].
#[derive(Debug)]
struct ActiveVideoExport {
    progress: video_export::VideoExportProgress,
    _poll: Task<()>,
}

impl Shell {
    /// Creates the window content, showing the chart at `path` or a new chart.
    ///
    /// A Project SEKAI level at `path`, or `sekai`, starts in the Project SEKAI editor; another
    /// `path` starts in the CHUNITHM editor; with neither, the editor of the last session opens.
    #[expect(clippy::too_many_lines, reason = "initializes all shell state fields")]
    #[expect(
        clippy::too_many_arguments,
        reason = "receives preloaded startup config so main.rs does not read config.ini twice"
    )]
    pub fn new(
        path: Option<&Path>,
        sekai: bool,
        listener: Option<single_instance::Listener>,
        languages: Vec<i18n::Entry>,
        settings_directory: PathBuf,
        settings: Settings,
        settings_error: Option<std::io::Error>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        // Margrete writes its preferences when its main window closes (`FUN_1400be0b0`). The
        // window may be gone before the program quits, so both write them.
        // The window sees no key going up while another one is active.
        context.observe_window_activation(window, |this, window, _| {
            if !window.is_window_active() {
                this.tab_held = false;
                this.tab_switch_pending = false;
                this.shift_held = false;
                this.alt_held = false;
            }
        })
        .detach();
        context.on_release(|this, _| {
            if let Some(guard) = this.ipc_guard.as_mut() {
                guard.cleanup();
            }
            this.save_settings();
        })
        .detach();
        context.on_app_quit(|this, _| {
            if let Some(guard) = this.ipc_guard.as_mut() {
                guard.cleanup();
            }
            this.save_settings();
            async {}
        })
        .detach();
        let ipc_guard = listener.map(|listener| {
            let (rx, guard) = listener.start();
            context.spawn_in(window, async move |this, context| {
                loop {
                    match rx.try_recv() {
                        Ok(open_path) => {
                            Self::open_external_path(this.clone(), context, open_path).await;
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => {
                            context.background_executor()
                                .timer(Duration::from_millis(OPEN_REQUEST_POLL_MS))
                                .await;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                    }
                }
            })
            .detach();
            guard
        });
        let level = path.filter(|path| crate::sekai::is_level(path));
        let game = match path {
            Some(_) if sekai && level.is_some() => Game::Sekai,
            Some(path) => Game::for_path(path),
            None if sekai => Game::Sekai,
            None => Game::from_setting(settings.editor_game),
        };
        let mut settings = settings;
        game.apply_skin(&mut settings);
        let panes = panes::Panes::from_settings(&settings, game);
        let sekai = context.new(|context| {
            crate::sekai::Workspace::new(level, game == Game::Sekai, context)
        });
        context.observe(&sekai, |_, _, context| context.notify()).detach();
        let mut shell = Self {
            chart: Rc::new(new_chart(&settings.default_notes_designer)),
            selection: Selection::default(),
            history: History::default(),
            links: Vec::new(),
            scripts: lumina_scripting::load_scripts(
                &settings::app_directory().join("scripts").join("slide"),
            )
            .unwrap_or_default()
            .into(),
            path: None,
            export_path: None,
            zoom: DEFAULT_ZOOM,
            scroll: 0,
            edge_scroll: None,
            wheel: 0,
            tab_held: false,
            tab_switch_pending: false,
            shift_held: false,
            alt_held: false,
            pointer_at: Point::default(),
            hover: ViewCursor::Arrow,
            hover_queued: false,
            hover_modifiers: Modifiers::default(),
            hover_note: None,
            cursor_fade: RefCell::default(),
            control_notes: true,
            slide_judging_area: false,
            ghost_note: None,
            preset_placer: None,
            preset_preview_cache: RefCell::new(None),
            chart_mut_generation: 1,
            note_index_cache: RefCell::new((u64::MAX, Rc::new(timeline::NoteIndex::default()))),
            unlink_begins: false,
            status_bar: true,
            tool: Tool::Pen,
            note_type: NoteType::Tap,
            note_width: pen::DEFAULT_WIDTH,
            cursor: 0,
            // Every session starts on 1/8 whatever division the last one ended on.
            snap: DEFAULT_SNAP,
            timeline: 0,
            ui_motion: toolbar::UiMotion::new(NoteType::Tap, Tool::Pen, game),
            combo: None,
            dialog: None,
            bpm_dialog: None,
            question: None,
            recent_count: usize::try_from(settings.mru_files).unwrap_or(0),
            brush: settings.brush,
            settings,
            settings_directory,
            fill_area: None,
            gesture: Gesture::Idle,
            press: None,
            placed_by_press: false,
            curved_slides: CurvedSlides::default(),
            recipes: Recipes::default(),
            hot_image: None,
            image_cache: Rc::default(),
            selection_by_toggle: false,
            view_bounds: Rc::default(),
            split: None,
            menu: menubar::MenuState::default(),
            attribute_menu: None,
            context_menu: None,
            menu_point: (0.0, 0),
            patterns: Vec::new(),
            stamp: (false, UNSCALED_STAMP),
            message: i18n::string(READY).into(),
            shown_title: String::new(),
            toolbars: Self::initialize_toolbars(),
            focus: context.focus_handle(),
            menu_images: Toolbar::new(
                include_bytes!("../../assets/toolbar_edit.png"),
                &toolbar::MENU_IMAGES,
            ),
            engine: None,
            playback: None,
            paused_playback: None,
            metronome: false,
            fix_cursor: false,
            loop_a: None,
            loop_b: None,
            division_snap: true,
            notice: None,
            volume_track_x: Rc::default(),
            speed_track_x: Rc::default(),
            panes,
            game,
            game_pending: None,
            sekai,
            note_filter: NoteFilter::default(),
            languages,
            chosen_language: i18n::code().to_owned(),
            ipc_guard,
            update: titlebar::Update::default(),
            update_channel: crate::update::channel(),
            video_export: None,
        };
        if let Some(error) = settings_error {
            shell.message = format!(
                "Cannot read the preferences in {}: {error}",
                shell.settings_directory.display()
            )
            .into();
        }
        shell.prewarm_chunithm_pack(context);
        shell.prewarm_audio(context);
        shell.check_for_update(context);
        if let Some(path) = path.filter(|_| level.is_none()) {
            shell.load(path);
        }
        shell
    }

    /// Loads and prewarms the CHUNITHM game data pack on a background worker so Frame 1 paints
    /// immediately without stalling the UI thread, then notifies the view once ready and warms
    /// hit effects + result screen HUD in a secondary background pass.
    pub(super) fn prewarm_chunithm_pack(&self, context: &mut Context<Self>) {
        if self.game != Game::Chunithm {
            return;
        }
        let u = &self.settings.umiguri;
        if !chunithm_field::has_valid_data_directory(&u.chunithm_data_directory) {
            return;
        }
        let directory = u.chunithm_data_directory.clone();
        let stage_id = u.stage_id.clone();
        let field_wall_id = u.field_wall_id.clone();
        let frame_id = u.frame_id.clone();
        let nameplate_id = u.nameplate_id.clone();
        let trophy_primary_id = u.trophy_primary_id.clone();
        let trophy_secondary_id = u.trophy_secondary_id.clone();
        let character_id = u.character_id.clone();
        let avatar_accessory_ids: [String; 7] = [
            u.avatar_wear_id.clone(),
            u.avatar_head_id.clone(),
            u.avatar_face_id.clone(),
            u.avatar_skin_id.clone(),
            u.avatar_item_id.clone(),
            u.avatar_front_id.clone(),
            u.avatar_back_id.clone(),
        ];
        let task = context.background_executor().spawn(async move {
            let pack = chunithm_field::get_or_load_pack(&directory)?;
            let acc_refs: [&str; 7] = avatar_accessory_ids.each_ref().map(String::as_str);
            pack.prewarm_core(
                &stage_id,
                &field_wall_id,
                &frame_id,
                &nameplate_id,
                &trophy_primary_id,
                &trophy_secondary_id,
                &character_id,
                acc_refs,
            );
            Some(pack)
        });
        context
            .spawn(async move |this, cx| {
                let Some(pack) = task.await else {
                    return;
                };
                let _ = this.update(cx, |this, cx| {
                    this.panes.umiguri.borrow_mut().cache.last_frame_key = 0;
                    cx.notify();
                });
                cx.background_executor()
                    .spawn(async move {
                        let _ = pack.effect();
                        if let Some(hud) = pack.hud() {
                            hud.prewarm_result_hud();
                        }
                    })
                    .detach();
            })
            .detach();
    }

    /// Makes the chart view edit `game`: stops the playback of the game it leaves, closes the
    /// menus, shows the panes of `game` and gives its view the keyboard.
    fn set_game(&mut self, game: Game, window: &mut Window, context: &mut Context<Self>) {
        self.game_pending = None;
        if game == self.game {
            return;
        }
        match self.game {
            Game::Chunithm => self.stop_playback(),
            Game::Sekai => self.sekai.update(context, crate::sekai::Workspace::stop),
        }
        self.close_menus();
        self.combo = None;
        self.context_menu = None;
        self.attribute_menu = None;
        self.tab_switch_pending = false;
        self.panes.switch_game(self.game, game);
        game.apply_skin(&mut self.settings);
        self.game = game;
        match game {
            Game::Chunithm => {
                self.prewarm_chunithm_pack(context);
                self.ensure_chunithm_sounds(context);
            }
            Game::Sekai => {
                self.sekai
                    .update(context, crate::sekai::Workspace::ensure_preloaded);
            }
        }
        self.save_settings();
        match game {
            Game::Chunithm => window.focus(&self.focus, context),
            Game::Sekai => window.focus(&self.sekai.focus_handle(context), context),
        }
        context.notify();
    }

    /// Opens the Project SEKAI level at `path` in the Project SEKAI editor, once the level it
    /// shows is saved or its changes dismissed.
    fn open_level(&mut self, path: PathBuf, window: &mut Window, context: &mut Context<Self>) {
        self.open_level_as(Game::for_path(&path), path, window, context);
    }

    fn open_level_as(&mut self, game: Game, path: PathBuf, window: &mut Window, context: &mut Context<Self>) {
        self.set_game(game, window, context);
        self.sekai.update(context, |sekai, context| {
            sekai.settle(window, context, move |sekai, _, context| sekai.load(&path, context));
        });
    }

    /// Runs `then` once both editors' documents are saved or their changes dismissed.
    fn close_all(
        window: &Window,
        context: &Context<Self>,
        then: impl FnOnce(&mut Window, &mut App) + 'static,
    ) {
        Self::close_document(window, context, move |this, window, context| {
            this.save_settings();
            this.sekai.update(context, |sekai, context| {
                sekai.settle(window, context, move |_, window, context| then(window, context));
            });
        });
    }

    fn initialize_toolbars() -> [Toolbar; 4] {
        [
            Toolbar::new(
                include_bytes!("../../assets/toolbar_standard.png"),
                &toolbar::STANDARD,
            ),
            Toolbar::new(
                include_bytes!("../../assets/toolbar_tools.png"),
                &toolbar::EDIT,
            ),
            Toolbar::new(
                include_bytes!("../../assets/toolbar_notes.png"),
                &toolbar::NOTES,
            ),
            Toolbar::new(
                include_bytes!("../../assets/toolbar_play.png"),
                &toolbar::PLAY_AT_SPEED,
            ),
        ]
    }

    /// View > Language (`FUN_1400eaea0`): when the language at `index` is not the chosen one,
    /// writes its code to `conf` and tells that it takes effect at the next start. Margrete
    /// does not check the write; the port tells on standard error when it fails.
    fn choose_language(&mut self, index: usize, window: &mut Window, context: &mut Context<Self>) {
        let Some(language) = self.languages.get(index) else {
            return;
        };
        if language.code == self.chosen_language {
            return;
        }
        self.chosen_language.clone_from(&language.code);
        if let Err(error) = i18n::write_configuration_code(&self.settings_directory, &self.chosen_language) {
            eprintln!(
                "Cannot write the language to {}: {error}",
                self.settings_directory.join(i18n::CONFIGURATION_FILE).display()
            );
        }
        let (title, detail) = LANGUAGE_CHANGED
            .split_once('\n')
            .unwrap_or((LANGUAGE_CHANGED, ""));
        crate::design::toast(
            window,
            context,
            crate::design::Tone::Info,
            title,
            Some(detail.into()),
        );
    }

    /// Writes the preferences, telling on standard error when that fails, as the window is gone
    /// by then.
    fn save_settings(&mut self) {
        self.settings.snap_tick = self.snap;
        self.settings.brush = self.brush;
        self.settings.editor_game = self.game.setting();
        self.panes.save_into(&mut self.settings, self.game);
        if let Err(error) = self.settings.save(&self.settings_directory) {
            eprintln!(
                "Cannot write the preferences in {}: {error}",
                self.settings_directory.display()
            );
        }
    }

    fn show(&mut self, chart: Chart, path: Option<PathBuf>) {
        self.stop_playback();
        self.chart = Rc::new(chart);
        self.bump_chart();
        self.selection.clear();
        self.history.clear();
        self.links.clear();
        self.path = path;
        self.export_path = None;
        self.scroll = 0;
        // Where the cursor was when the chart was saved (`FUN_1400dc440`).
        self.cursor = self.chart.metadata.cursor_tick;
        // Each view of the frame gets the new chart the same way.
        if let Some(split) = self.split.as_mut() {
            split.other.selection.clear();
            split.other.scroll = 0;
            split.other.cursor = self.chart.metadata.cursor_tick;
            split.other.hot_image = None;
        }
        self.gesture = Gesture::Idle;
        self.press = None;
        self.edge_scroll = None;
        self.fill_area = None;
        self.preset_placer = None;
        // OnNewDocument and the open of a file (`FUN_1400d3670`) drop them.
        self.curved_slides.take();
        self.recipes.clear();
        self.hot_image = None;
        self.message = i18n::string(READY).into();
    }

    /// Opens the chart at `path`, choosing the reader by the file extension.
    ///
    /// A `.mgxc` file becomes the document's file. An imported `.ugc` or `.sus` file does not:
    /// Margrete reads it into a new untitled document (`FUN_1400bfba0`), so Save asks for a name.
    /// The document's file becomes the first recent file. Tells whether the chart was read.
    fn load(&mut self, path: &Path) -> bool {
        match read_chart(path) {
            Ok((mut chart, imported)) => {
                let matched_stage = hydrate_chart_assets(
                    &mut chart,
                    path,
                    imported,
                    &self.settings.umiguri.chunithm_data_directory,
                );
                if let Some(stage_id) = matched_stage
                    && self.settings.umiguri.stage_id != stage_id
                {
                    self.settings.umiguri.stage_id = stage_id;
                }
                self.show(chart, (!imported).then(|| path.to_path_buf()));
                if !imported {
                    self.add_recent_file(path);
                    self.read_sidecar(path);
                }
                let name = path
                    .file_name()
                    .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
                self.offer_conversion(name);
                true
            }
            Err(error) => {
                self.message = format!("{}: {error}", path.display()).into();
                false
            }
        }
    }

    /// Takes the Curved SLIDE recipes from the sidecar of the chart at `path`, if it has one;
    /// a sidecar that cannot be read is reported in the status bar and otherwise ignored.
    fn read_sidecar(&mut self, path: &Path) {
        let sidecar = curved_slide::sidecar_path(path);
        if !sidecar.exists() {
            return;
        }
        let loaded = std::fs::read_to_string(&sidecar)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                self.recipes
                    .load_sidecar(&self.chart.notes, &text, self.snap)
            });
        if let Err(error) = loaded {
            self.message = format!("{}: {error}", sidecar.display()).into();
        }
    }

    /// Writes the Curved SLIDE recipes next to the chart saved at `path`, or removes a stale
    /// sidecar when there are none. A failure is reported in the status bar, as the chart
    /// itself is saved.
    fn write_sidecar(&mut self, path: &Path) {
        let sidecar = curved_slide::sidecar_path(path);
        let written = match self.recipes.to_sidecar(&self.chart.notes) {
            Some(text) => replace_file(&sidecar, text.as_bytes()),
            None if sidecar.exists() => std::fs::remove_file(&sidecar),
            None => Ok(()),
        };
        if let Err(error) = written {
            self.message = format!("{}: {error}", sidecar.display()).into();
        }
    }

    /// Puts `path` first in File > Open Recent. A path that is not valid Unicode is kept with
    /// its invalid bytes replaced, as the preferences are text.
    fn add_recent_file(&mut self, path: &Path) {
        self.settings
            .add_recent_file(&path.to_string_lossy(), self.recent_count);
    }

    /// The name of the document: its file name, or "Untitled" (string 61443).
    fn document_name(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map_or(i18n::string(UNTITLED).into(), |n| {
                n.to_string_lossy().into_owned()
            })
    }

    /// The window title, with a star while the chart has unsaved changes (`FUN_1400e89a0`).
    fn title(&self, context: &App) -> String {
        if self.game.is_level() {
            let sekai = self.sekai.read(context);
            let star = if sekai.is_dirty() { " *" } else { "" };
            return format!("{}{star} - {APP_TITLE}", sekai.title());
        }
        let star = if self.history.is_modified() { " *" } else { "" };
        format!("{}{star} - {APP_TITLE}", self.document_name())
    }

    /// Writes the chart to `path` as `.mgxc`, whatever its extension, and makes it the
    /// document's file. The chart remembers the cursor (`CTCK`), as Margrete's `Serialize`
    /// does before it writes.
    fn write(&mut self, path: &Path) -> io::Result<()> {
        Rc::make_mut(&mut self.chart).metadata.cursor_tick = self.cursor;
        replace_file(path, &mgxc::write(&self.chart))?;
        self.write_sidecar(path);
        self.path = Some(path.to_path_buf());
        // MFC's `CDocument::DoSave` gives the document its path again, which adds it to the
        // recent files, after Save as well as Save As.
        self.add_recent_file(path);
        self.history.mark_saved();
        Ok(())
    }

    /// Asks whether to save a modified chart before it is closed, as MFC's
    /// `CDocument::SaveModified`: Yes saves, No goes on, Cancel stops. Resolves to whether to
    /// go on.
    async fn save_modified(this: WeakEntity<Self>, context: &mut AsyncWindowContext) -> bool {
        let asked = this.update_in(context, |this, window, context| {
            this.history.is_modified().then(|| {
                let question = i18n::string(ASK_TO_SAVE).replace("%1", &this.document_name());
                window.prompt(
                    PromptLevel::Info,
                    &question,
                    None,
                    &["Save", "Don't save", "Cancel"],
                    context,
                )
            })
        });
        match asked {
            Ok(None) => true,
            Ok(Some(answer)) => match answer.await {
                Ok(0) => Self::file_save(this, context).await,
                Ok(1) => true,
                _ => false,
            },
            Err(_) => false,
        }
    }

    /// File > Save (MFC's `CDocument::DoFileSave`): saves to the document's file, or asks for a
    /// name when it has none, or when the file is gone or read-only. Resolves to whether the
    /// chart was saved.
    async fn file_save(this: WeakEntity<Self>, context: &mut AsyncWindowContext) -> bool {
        let Ok(path) = this.read_with(context, |this, _| this.path.clone()) else {
            return false;
        };
        let writable =
            path.filter(|path| fs::metadata(path).is_ok_and(|metadata| !metadata.permissions().readonly()));
        Self::save(this, context, writable).await
    }

    /// Saves the chart to `path`, asking for a name first when there is none (MFC's
    /// `CDocument::DoSave`); reports a failure in an error toast. Resolves to whether the chart
    /// was saved.
    async fn save(
        this: WeakEntity<Self>,
        context: &mut AsyncWindowContext,
        path: Option<PathBuf>,
    ) -> bool {
        let path = if let Some(path) = path {
            path
        } else {
            let Ok(chosen) = this.update(context, |this, context| {
                let (directory, name) = this.save_suggestion();
                context.prompt_for_new_path(&directory, Some(&name))
            }) else {
                return false;
            };
            let Ok(Ok(Some(path))) = chosen.await else {
                return false;
            };
            with_chart_extension(path)
        };
        let saved = this.update_in(context, |this, window, context| {
            let result = this.write(&path);
            context.notify();
            if let Err(error) = &result {
                let retry = i18n::ui(
                    "Check the file and try File > Save again.",
                    "ファイルを確認してから、もう一度 [ファイル] > [上書き保存] を実行してください。",
                );
                let detail = format!("{error}. {retry}");
                crate::design::toast(
                    window,
                    context,
                    crate::design::Tone::Error,
                    i18n::string(FAILED_TO_SAVE),
                    Some(detail.into()),
                );
            }
            result.is_ok()
        });
        saved.unwrap_or(false)
    }

    /// The folder and file name Save As starts from: the document's file, or "Untitled.mgxc"
    /// in the working folder.
    fn save_suggestion(&self) -> (PathBuf, String) {
        let folder = self
            .path
            .as_deref()
            .and_then(Path::parent)
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        let name = match self.path {
            Some(_) => self.document_name(),
            None => format!("{}.{CHART_EXTENSION}", i18n::string(UNTITLED)),
        };
        (folder, name)
    }

    /// The folder and file name Export As starts from (`FUN_1400de740`): the previous export
    /// path, else the document's path with `.ugc`, else "Untitled.ugc" in the working folder.
    fn export_suggestion(&self) -> (PathBuf, String) {
        export_suggestion_for(
            self.export_path.as_deref(),
            self.path.as_deref(),
            i18n::string(UNTITLED),
        )
    }

    /// File > Export (`F5`, `32783`) and Export As... (`32901`): writes the chart as `.ugc`
    /// (`FUN_1400de740`, `FUN_1400d0640`).
    ///
    /// Export reuses `export_path` once set; Export As always asks for a path. An empty Song ID
    /// aborts export with string 352/353 as a warning toast and opens Chart Property; success
    /// and failure are toasts too. Export-time proofread checks wait on P1.
    async fn file_export(this: WeakEntity<Self>, context: &mut AsyncWindowContext, save_as: bool) {
        let Ok(existing) = this.read_with(context, |this, _| {
            (!save_as).then(|| this.export_path.clone()).flatten()
        }) else {
            return;
        };
        let path = if let Some(path) = existing {
            path
        } else {
            let Ok(chosen) = this.update(context, |this, context| {
                let (directory, name) = this.export_suggestion();
                context.prompt_for_new_path(&directory, Some(&name))
            }) else {
                return;
            };
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            with_extension(path, UGC_EXTENSION)
        };
        this.update_in(context, |this, window, context| {
            use crate::design::{Tone, toast};
            if this.chart.metadata.song_id.is_empty() {
                // The notice no longer waits for an answer: Chart Property opens under it.
                let detail = i18n::string(SONG_ID_REQUIRED);
                toast(
                    window,
                    context,
                    Tone::Warning,
                    i18n::string(EXPORT_FAILED),
                    Some(detail.into()),
                );
                this.open_chart_property(window, context);
                context.notify();
                return;
            }
            let text = ugc::write(&this.chart, this.settings.pretty_ugc);
            match replace_file(&path, text.as_bytes()) {
                Ok(()) => {
                    toast(
                        window,
                        context,
                        Tone::Success,
                        i18n::string(EXPORT_SUCCEEDED),
                        Some(path.display().to_string().into()),
                    );
                    this.export_path = Some(path);
                }
                Err(error) => {
                    toast(
                        window,
                        context,
                        Tone::Error,
                        i18n::string(EXPORT_FAILED),
                        Some(error.to_string().into()),
                    );
                }
            }
            context.notify();
        })
        .ok();
    }

    fn choose_and_export_c2s(window: &Window, context: &Context<Self>) {
        let directory = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let chosen = context.prompt_for_new_path(&directory, Some("chart.c2s"));
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let path = with_extension(path, "c2s");
            this.update_in(context, |this, window, context| {
                use crate::design::{Tone, toast};
                let text = chunithm_fumen::c2s::write(&this.chart);
                match replace_file(&path, text.as_bytes()) {
                    Ok(()) => toast(
                        window,
                        context,
                        Tone::Success,
                        i18n::ui(
                            "Exported CHUNITHM .c2s chart",
                            "CHUNITHM .c2s を書き出しました",
                        ),
                        Some(path.display().to_string().into()),
                    ),
                    Err(error) => toast(
                        window,
                        context,
                        Tone::Error,
                        i18n::ui("Export failed", "書き出しに失敗しました"),
                        Some(error.to_string().into()),
                    ),
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    fn cancel_video_export(&mut self, context: &mut Context<Self>) {
        if let Some(active) = &self.video_export {
            active.progress.request_cancel();
            context.notify();
        }
    }

    fn choose_and_export_video(&mut self, window: &Window, context: &mut Context<Self>) {
        if self.video_export.is_some() {
            return;
        }
        let directory = self
            .path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let suggested =
            video_export::suggested_export_filename(self.path.as_deref(), &self.chart.metadata.title);
        let chosen = context.prompt_for_new_path(&directory, Some(&suggested));
        context.spawn_in(window, async move |this, context| {
            let path = match chosen.await {
                Ok(Ok(Some(path))) => video_export::ensure_mp4_extension(path),
                Ok(Ok(None)) | Err(_) => return,
                Ok(Err(error)) => {
                    let _ = this.update_in(context, |_, window, context| {
                        use crate::design::{Tone, toast};
                        toast(
                            window,
                            context,
                            Tone::Error,
                            i18n::ui("Video export failed", "動画の書き出しに失敗しました"),
                            Some(error.to_string().into()),
                        );
                        context.notify();
                    });
                    return;
                }
            };
            let Ok(Some((parameters, progress))) = this.update_in(context, |this, _, context| {
                if this.video_export.is_some() {
                    return None;
                }
                let progress = video_export::VideoExportProgress::new();
                let poll = Self::every(Duration::from_millis(EXPORT_PROGRESS_POLL_MS), context, |_, context| context.notify());
                this.video_export = Some(ActiveVideoExport {
                    progress: progress.clone(),
                    _poll: poll,
                });
                let parameters = video_export::ExportParameters {
                    chart: (*this.chart).clone(),
                    chart_path: this.path.clone(),
                    umiguri: this.settings.umiguri.clone(),
                    fixed_judge: this.settings.force_fixed_judgment,
                    music_path: this.music_path(),
                    volumes: playback::volumes(&this.settings),
                    out_path: path.clone(),
                    max_duration_seconds: None,
                };
                context.notify();
                Some((parameters, progress))
            }) else {
                return;
            };

            let result = context
                .background_executor()
                .spawn(async move { video_export::export_chart_video(&parameters, &progress) })
                .await;

            this.update_in(context, |this, window, context| {
                use crate::design::{Tone, toast};
                this.video_export = None;
                match result {
                    Ok(()) => toast(
                        window,
                        context,
                        Tone::Success,
                        i18n::ui("Chart exported as video", "譜面を動画として書き出しました"),
                        Some(path.display().to_string().into()),
                    ),
                    Err(video_export::ExportError::Cancelled) => toast(
                        window,
                        context,
                        Tone::Info,
                        i18n::ui(
                            "Video export cancelled",
                            "動画の書き出しをキャンセルしました",
                        ),
                        None,
                    ),
                    Err(video_export::ExportError::Failed(error)) => toast(
                        window,
                        context,
                        Tone::Error,
                        i18n::ui("Video export failed", "動画の書き出しに失敗しました"),
                        Some(error.into()),
                    ),
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Runs `then` once the user has agreed to close the chart (see
    /// [`save_modified`](Self::save_modified)).
    fn close_document(
        window: &Window,
        context: &Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        context.spawn_in(window, async move |this, context| {
            if Self::save_modified(this.clone(), context).await {
                // The window may have been closed while the question was open.
                this.update_in(context, |this, window, context| {
                    then(this, window, context);
                    context.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// File > Import Music...: picks an audio file, stores its path in Chart Property and
    /// fills metadata from MusicBrainz Picard / audio tags.
    fn choose_and_import_music(window: &Window, context: &Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            if !has_extension(&path, &MUSIC_FILES) {
                let message = wrong_type(&path, &MUSIC_FILES);
                this.update(context, |this, context| {
                    this.message = message.into();
                    context.notify();
                })
                .ok();
                return;
            }
            this.update(context, |this, context| {
                this.import_music_file(&path, context);
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Applies `audio_path` and its MusicBrainz Picard / audio tags to the current chart.
    fn import_music_file(&mut self, audio_path: &Path, context: &mut Context<Self>) {
        let tags = lumina_audio::read_tags(audio_path);
        apply_imported_music(
            Rc::make_mut(&mut self.chart),
            self.path.as_deref(),
            audio_path,
            &tags,
        );
        self.history.mark_modified();
        self.load_waveform(context);
        let name = audio_path.file_name().map_or_else(
            || audio_path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        self.message = format!("Imported {name}").into();
    }

    /// File > Import > <format>: picks a file matching `format`'s extensions and opens it in the
    /// appropriate editor (CHUNITHM or Project SEKAI).
    fn choose_and_import_format(format: ImportFormat, window: &Window, context: &Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let extensions = format.extensions();
            let is_named_level = matches!(format, ImportFormat::Sonolus | ImportFormat::Sekai)
                && path
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("LevelData"));
            if !is_named_level && !has_extension(&path, extensions) {
                let message = wrong_type(&path, extensions);
                this.update(context, |this, context| {
                    this.message = message.into();
                    context.notify();
                })
                .ok();
                return;
            }
            if matches!(format, ImportFormat::Sonolus)
                || (matches!(format, ImportFormat::Sekai) && crate::sekai::is_level(&path))
            {
                this.update_in(context, |this, window, context| {
                    this.open_level_as(Game::Sekai, path, window, context)
                })
                .ok();
                return;
            }
            Self::close_and_load(this, context, false, &path).await;
        })
        .detach();
    }

    /// Asks for a file to read, then closes the chart and reads it. Open asks for the file
    /// first and for the changes second, as MFC's `CWinApp::OnFileOpen` does, and so does
    /// Import (`FUN_1400ea7d0`).
    fn choose_and_load(open: bool, window: &Window, context: &Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            if crate::sekai::is_level(&path) {
                this.update_in(context, |this, window, context| this.open_level(path, window, context))
                    .ok();
                return;
            }
            if !has_extension(&path, &CHART_FILES) {
                let message = wrong_type(&path, &CHART_FILES);
                this.update(context, |this, context| {
                    this.message = message.into();
                    context.notify();
                })
                .ok();
                return;
            }
            Self::close_and_load(this, context, open, &path).await;
        })
        .detach();
    }

    /// Opens the recent file at `index` of File > Open Recent. A file that cannot be read leaves
    /// the list (MFC's `CWinApp::OnOpenRecentFile`).
    fn open_recent(&self, index: usize, window: &Window, context: &Context<Self>) {
        let Some(path) = self.settings.recent_files.get(index).map(PathBuf::from) else {
            return;
        };
        context.spawn_in(window, async move |this, context| {
            if Self::close_and_load(this.clone(), context, true, &path).await == Some(false) {
                this.update(context, |this, context| {
                    this.settings
                        .recent_files
                        .retain(|recent| Path::new(recent) != path);
                    context.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Brings the existing window to the front and opens a chart requested externally (single-instance
    /// file association / CLI forwarding or drag-and-drop) without spawning a new window.
    async fn open_external_path(
        this: WeakEntity<Self>,
        context: &mut AsyncWindowContext,
        path: PathBuf,
    ) {
        this.update_in(context, |_, window, _| window.activate_window())
            .ok();
        // Project SEKAI level data opens in the Project SEKAI editor.
        if crate::sekai::is_level(&path) {
            this.update_in(context, |this, window, context| this.open_level(path, window, context))
                .ok();
            return;
        }
        let _ = Self::close_and_load(this, context, true, &path).await;
    }

    /// Closes the chart and reads the one at `path`, after Open (`open`) or Import. Resolves to
    /// whether it was read, or `None` when nothing was tried.
    async fn close_and_load(
        this: WeakEntity<Self>,
        context: &mut AsyncWindowContext,
        open: bool,
        path: &Path,
    ) -> Option<bool> {
        // Opening the document's own file again only brings it to the front
        // (`CDocManager::OpenDocumentFile`).
        let same = |this: &Self| this.path.as_deref().is_some_and(|own| same_file(own, path));
        if open && this.read_with(context, |this, _| same(this)).unwrap_or(true) {
            this.update_in(context, |this, window, context| {
                this.set_game(Game::for_path(path), window, context);
            })
            .ok();
            return None;
        }
        if !Self::save_modified(this.clone(), context).await {
            return None;
        }
        this.update_in(context, |this, window, context| {
            let read = this.load(path);
            if read {
                this.set_game(Game::for_path(path), window, context);
                this.load_waveform(context);
            }
            context.notify();
            read
        })
        .ok()
    }

    /// Whether the window may close now. A modified chart first asks whether to save it, and
    /// the window closes once that is settled (MFC's `CFrameWnd::OnClose`).
    pub fn should_close(&mut self, window: &Window, context: &Context<Self>) -> bool {
        if !self.history.is_modified() && !self.sekai.read(context).is_dirty() {
            self.save_settings();
            return true;
        }
        Self::close_all(window, context, |window, _| window.remove_window());
        false
    }

    /// The Project SEKAI editor's command for `command`, when it has one.
    const fn sekai_command(command: Command) -> Option<crate::sekai::Command> {
        use crate::sekai::Command as Sekai;
        Some(match command {
            Command::New => Sekai::New,
            Command::Save => Sekai::Save,
            Command::SaveAs => Sekai::SaveAs,
            Command::Undo => Sekai::Undo,
            Command::Redo => Sekai::Redo,
            Command::Delete => Sekai::Delete,
            Command::SelectAll => Sekai::SelectAll,
            Command::Unselect => Sekai::Unselect,
            Command::Play(_) => Sekai::Play,
            Command::ZoomIn => Sekai::ZoomIn,
            Command::ZoomOut => Sekai::ZoomOut,
            Command::Tool(Tool::Pen) => Sekai::Pen,
            Command::Tool(Tool::Select) => Sekai::Select,
            _ => return None,
        })
    }

    /// Whether `command` stays available while the Project SEKAI editor is shown, as it acts on
    /// the window rather than on a chart.
    fn is_window_command(command: Command) -> bool {
        match command {
            Command::Open
            | Command::ImportFormat(_)
            | Command::ExportC2s
            | Command::ExportChartVideo
            | Command::OpenRecent(_)
            | Command::ChooseLanguage(_)
            | Command::Quit
            | Command::About
            | Command::Preferences
            | Command::SurfRidePreviewer
            | Command::ToggleStatusBar
            | Command::ResetLayout
            | Command::ToggleToolbar(_)
            | Command::ToggleLockToolbars
            | Command::CustomizeToolbars
            | Command::SetTheme(_)
            | Command::NewWindow => true,
            Command::TogglePane(pane) => pane.game() == Game::Sekai,
            _ => false,
        }
    }

    #[expect(clippy::too_many_lines, reason = "top-level command dispatch table")]
    fn run(&mut self, command: Command, window: &mut Window, context: &mut Context<Self>) {
        if self.game.is_level()
            && let Some(command) = Self::sekai_command(command)
        {
            self.sekai
                .update(context, |sekai, context| sekai.run(command, window, context));
            return;
        }
        match command {
            Command::New => Self::close_document(window, context, |this, _, _| {
                // OnNewDocument (`FUN_1400c3680`) also selects TIL 0 in the timeline combo.
                this.timeline = 0;
                this.show(new_chart(&this.settings.default_notes_designer), None);
            }),
            Command::Open => Self::choose_and_load(true, window, context),
            Command::Import => Self::choose_and_load(false, window, context),
            Command::ImportFormat(format) => Self::choose_and_import_format(format, window, context),
            Command::ExportC2s => Self::choose_and_export_c2s(window, context),
            Command::ExportChartVideo => self.choose_and_export_video(window, context),
            Command::ImportMusic => Self::choose_and_import_music(window, context),
            Command::OpenRecent(index) => self.open_recent(index, window, context),
            Command::ChooseLanguage(index) => self.choose_language(index, window, context),
            Command::Save => context
                .spawn_in(window, async |this, context| Self::file_save(this, context).await)
                .detach(),
            Command::SaveAs => context
                .spawn_in(window, async |this, context| Self::save(this, context, None).await)
                .detach(),
            Command::ChartProperty => self.open_chart_property(window, context),
            Command::Preferences => self.open_preference_dialog(false, window, context),
            Command::SurfRidePreviewer => self.open_surfride_preview_dialog(window, context),
            Command::ToggleUmiguriPlay => {
                self.panes.toggle(panes::PaneKind::Umiguri);
                if self.panes.is_shown(panes::PaneKind::Umiguri) && self.paused_playback.is_none() {
                    let seconds = self.playback_seconds();
                    self.sync_umiguri_seek(seconds);
                }
            }
            Command::Export { save_as } => {
                context.spawn_in(window, async move |this, context| {
                    Self::file_export(this, context, save_as).await;
                })
                .detach();
            }
            Command::Quit => Self::close_all(window, context, |_, context| context.quit()),
            Command::About => self.open_about_dialog(window, context),
            Command::ZoomIn => self.zoom = (self.zoom + 1).min(MAX_ZOOM),
            Command::ZoomOut => self.zoom = (self.zoom - 1).max(0),
            Command::ToggleControlNotes => self.control_notes = !self.control_notes,
            Command::ToggleSlideJudgingArea => self.slide_judging_area = !self.slide_judging_area,
            Command::ToggleBeginLinking => self.unlink_begins = !self.unlink_begins,
            Command::SwitchTimeline(timeline) => self.timeline = timeline.max(0),
            Command::MoveToTimeline
            | Command::FlipHorizontally
            | Command::FlipVertically
            | Command::MergeSlides(_)
            | Command::SplitSlides
            | Command::SlidesToAirSlides
            | Command::AirSlidesToSlides
            | Command::MergeAirCrushes
            | Command::SplitAirCrushes => self.run_transform(command),
            Command::ScaleTime => self.open_value_dialog(value_dialog::Kind::ScaleTime, window, context),
            Command::ToggleStatusBar => self.status_bar = !self.status_bar,
            // The selection names objects by position, which an undone or redone edit may change.
            Command::Undo => {
                self.history.undo(Rc::make_mut(&mut self.chart));
                repeat::settle(&mut self.links, &self.chart);
                self.selection.clear();
            }
            Command::Redo => {
                self.history.redo(Rc::make_mut(&mut self.chart));
                repeat::settle(&mut self.links, &self.chart);
                self.selection.clear();
            }
            Command::Delete => self.delete_selection(),
            Command::Cut => {
                self.copy_selection(context);
                self.delete_selection();
            }
            Command::Copy => self.copy_selection(context),
            Command::Paste { flipped } => self.paste(flipped, false, context),
            Command::PasteExact { flipped } => self.paste(flipped, true, context),
            Command::InsertMeasure => {
                let bar = self.chart.events.bar_at(Tick(self.cursor));
                self.selection.clear();
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| commands::insert_measure(chart, bar),
                );
            }
            Command::DeleteMeasure => {
                let bar = self.chart.events.bar_at(Tick(self.cursor));
                self.selection.clear();
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| commands::delete_measure(chart, bar),
                );
            }
            Command::DuplicateMeasure => {
                let bar = self.chart.events.bar_at(Tick(self.cursor));
                self.selection.clear();
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| commands::duplicate_measure(chart, bar),
                );
            }
            Command::SelectAll => {
                self.selection = select_all_notes(&self.chart, self.note_filter);
                self.selection_by_toggle = false;
            }
            Command::Unselect => self.selection.clear(),
            Command::Tool(tool) => self.tool = tool,
            // Choosing a note also takes up the Pen (handler near `1400eaa50`).
            Command::NoteType(note_type) => {
                self.note_type = note_type;
                self.tool = Tool::Pen;
            }
            Command::ScriptSlide(initial) => self.open_script_dialog(initial, window, context),
            Command::CalculateCombo => self.calculate_combo(window, context),
            Command::BpmAnalyze => self.open_bpm_dialog(window, context),
            Command::ConvertToImage => self.open_image_dialog(window, context),
            Command::NewWindow => open_new_window(window, context),
            Command::InsertValue(kind) => self.open_value_dialog(kind, window, context),
            Command::InsertTimeSignature => {
                self.open_fraction_dialog(snap_dialog::Kind::TimeSignature, None, window, context);
            }
            Command::ToggleBreakingMarker => {
                let bar = self.chart.events.bar_at(Tick(self.cursor));
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        events::toggle_breaking_marker(chart, bar);
                    },
                );
            }
            Command::InsertBookmark => self.open_bookmark_dialog(window, context),
            Command::EditBookmarks => self.open_bookmarks_dialog(window, context),
            Command::InsertReferenceImage => Self::choose_reference_image(window, context),
            Command::InsertSpeedCurve => self.open_curve_dialog(window, context),
            // `FUN_1400e05c0` case `0x805c`.
            Command::InsertCurvedSlide => self.insert_curved_slide(),
            Command::EditCurve(id) => {
                if let Some(slide) = curved_slide::find_path(&self.chart.notes, id)
                    .and_then(|path| self.lift_slide(&path))
                {
                    self.edit_curve(slide);
                }
            }
            Command::FillAlongSlide(id) => self.fill_along_slide(id),
            Command::FillArea => self.fill_area(),
            Command::SimplifySlides(id) => self.simplify_slides(id),
            Command::Repeat {
                count,
                mirrored,
                linked,
            } => self.repeat_selection(count, mirrored, linked),
            Command::UnlinkRepeats
            | Command::BrushPattern(_)
            | Command::BrushStep(_)
            | Command::ToggleBrushTaper
            | Command::ToggleBrushMirrored
            | Command::ToggleBrushReplace
            | Command::ToggleStampMirrored
            | Command::StampScale(_) => self.set_tool(command),
            Command::SlidePreset(_)
            | Command::AirShape(_)
            | Command::FlatOutline(_)
            | Command::ImportOutline => {
                self.shape_command(command, window, context);
            }
            Command::SavePattern | Command::StampPattern(_) => {
                self.pattern_command(command, window, context);
            }
            Command::Play(from) => self.play(from, context),
            Command::ToggleMetronome => self.metronome = !self.metronome,
            Command::ToggleFixCursor => self.fix_cursor = !self.fix_cursor,
            Command::ToggleDivisionSnap => self.division_snap = !self.division_snap,
            Command::TogglePane(pane) => self.panes.toggle(pane),
            Command::ResetLayout => self.panes.reset_layout(self.game),
            Command::ToggleToolbar(toolbar) => {
                let index = toolbar.index();
                self.settings.toolbars_shown[index] ^= true;
            }
            Command::ToggleLockToolbars => self.settings.lock_toolbars ^= true,
            Command::CustomizeToolbars => self.open_customize_dialog(window, context),
            Command::SetTheme(mode) => {
                self.settings.theme = mode.setting();
                crate::design::set_mode(mode);
                self.save_settings();
                context.refresh_windows();
                context.notify();
            }
            Command::ToggleSplit => self.toggle_split(),
            // `CView::OnNextPaneCmd` (`0x14016f1a0`) has the splitter activate its next or previous
            // pane; of two columns, both are the other one, and an unsplit view stays active.
            Command::NextPane => self.swap_panes(),
            Command::Attribute(id) => self.run_attribute(id, window, context),
        }
        context.notify();
    }

    /// Runs an Edit > Move to Timeline (`FUN_1400df7c0`) or Transform command (`FUN_1400e0ac0`).
    fn run_transform(&mut self, command: Command) {
        match command {
            Command::MoveToTimeline => {
                let timeline = self.timeline;
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        commands::move_to_timeline(chart, &self.selection, timeline);
                    },
                );
            }
            Command::FlipHorizontally => {
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        transform::flip_horizontally(chart, &self.selection);
                    },
                );
            }
            Command::FlipVertically => {
                let before = Rc::clone(&self.chart);
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        transform::flip_vertically(chart, &self.selection);
                    },
                );
                self.selection.follow(&before, &self.chart);
            }
            Command::MergeSlides(joint) => {
                let selection = mem::take(&mut self.selection);
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        long::merge_slides(chart, &selection, joint);
                    },
                );
            }
            Command::SplitSlides => {
                let cursor = Tick(self.cursor);
                self.selection.clear();
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| long::split_slides(chart, cursor),
                );
            }
            Command::SlidesToAirSlides => {
                let selection = mem::take(&mut self.selection);
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        long::slides_to_air_slides(chart, &selection);
                    },
                );
            }
            Command::AirSlidesToSlides => {
                // `FUN_1400e0ac0`: only runs when nothing is selected.
                if self.selection.is_empty() {
                    let cursor = Tick(self.cursor);
                    record(
                        &mut self.history,
                        &mut self.chart,
                        &mut self.links,
                        |chart| {
                            long::air_slides_to_slides(chart, cursor);
                        },
                    );
                }
            }
            Command::MergeAirCrushes => {
                let selection = mem::take(&mut self.selection);
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        long::merge_air_crushes(chart, &selection);
                    },
                );
            }
            Command::SplitAirCrushes => {
                let cursor = Tick(self.cursor);
                self.selection.clear();
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        long::split_air_crushes(chart, cursor);
                    },
                );
            }
            _ => {}
        }
    }

    /// Tools > Calculate Combo (`FUN_1400e1880`): counts the judged points of the chart by
    /// note type and reports them in an information toast.
    ///
    /// Margrete ends each line with `\r\n` for its Windows message box; the port uses `\n`, leaves
    /// out the last one and gives the counts as the toast's detail under the title line.
    fn calculate_combo(&self, window: &mut Window, context: &mut Context<Self>) {
        let rules = Rules::for_chart(&self.chart, self.settings.force_fixed_judgment);
        let count = ComboCount::of(&combo_points(&self.chart, rules)).to_string();
        crate::design::toast(
            window,
            context,
            crate::design::Tone::Info,
            i18n::string(COMBO_REPORT),
            Some(count.into()),
        );
    }

    /// Opens the attribute popup of the note at `clicked` at `at` (`FUN_1400e2a10`).
    fn open_attribute_menu(&mut self, clicked: NotePath, at: Point<Pixels>) {
        let Some(note) = clicked.get(&self.chart.notes) else {
            return;
        };
        self.attribute_menu = Some(menubar::AttributeMenu {
            at,
            popup: attributes::Popup::of(note),
            targets: attributes::targets(&self.selection, &clicked),
            marks: attributes::marks(&self.chart, &clicked),
            clicked,
        });
    }

    /// Acts on the entry `id` of the open attribute popup (`FUN_1400e4090`): AIR-CRUSH interval
    /// asks for the interval, every other entry changes the notes in one undo step.
    fn run_attribute(&mut self, id: u16, window: &mut Window, context: &mut Context<Self>) {
        let Some(menu) = self.attribute_menu.take() else {
            return;
        };
        // Entry ids are only unique within one popup: 8003 is also ExTAP LEFT and AIR DOWN.
        if menu.popup == attributes::Popup::AirCrush && id == attributes::CRUSH_INTERVAL {
            let interval = menu
                .clicked
                .get(&self.chart.notes)
                .map_or(0, |note| note.crush_interval);
            self.open_crush_interval_dialog(interval, menu.targets, window, context);
            return;
        }
        let interval = self.snap;
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                attributes::apply(chart, &menu.targets, &menu.clicked, id, interval);
            },
        );
    }

    /// Asks for an image and adds it at the cursor (`FUN_1400df9f0` case `0x8111`).
    ///
    /// Margrete neither records an undo step nor marks the chart modified. Its dialog lists
    /// only images; GPUI's file prompt has no filter, so any file can be chosen, and one that
    /// cannot be decoded is kept but not drawn.
    fn choose_reference_image(window: &Window, context: &Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            if !has_extension(&path, &IMAGE_FILES) {
                let message = wrong_type(&path, &IMAGE_FILES);
                this.update(context, |this, context| {
                    this.message = message.into();
                    context.notify();
                })
                .ok();
                return;
            }
            this.update(context, |this, context| {
                if let Some(text) = path.to_str() {
                    let tick = Tick(this.cursor);
                    events::add_reference_image(
                        Rc::make_mut(&mut this.chart),
                        tick,
                        text.to_owned(),
                    );
                } else {
                    // The chart stores the path as text.
                    this.message = format!(
                        "Cannot use {} as a reference image: the path is not valid UTF-8",
                        path.display()
                    )
                    .into();
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Edit > Copy: puts the selection on the clipboard as `MGCF0` text (`FUN_1400df1c0`).
    ///
    /// Margrete uses its own clipboard format, `Margrete.ChuniChart.mgxc`; GPUI offers only
    /// plain text, so the same text goes on the clipboard as plain text.
    fn copy_selection(&self, context: &mut Context<Self>) {
        let cursor = (!self.selection_by_toggle).then_some(Tick(self.cursor));
        if let Some(text) = clipboard::copy(&self.chart, &self.selection, cursor) {
            context.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    /// Edit > Paste: adds the clipboard objects at the cursor, mirrored when `flipped`
    /// (`FUN_1400df2c0`).
    ///
    /// Text that is not an `MGCF0` chart is ignored, as Margrete ignores other formats. The
    /// selection keeps naming the same objects.
    fn paste(&mut self, flipped: bool, preserve_timelines: bool, context: &mut Context<Self>) {
        let Some(text) = context.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let Ok(clip) = clipboard::parse(&text) else {
            return;
        };
        let (cursor, timeline) = (Tick(self.cursor), self.timeline);
        let mut inserted = Vec::new();
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                inserted = if preserve_timelines {
                    commands::paste_exact(chart, clip, cursor, flipped)
                } else {
                    commands::paste(chart, clip, cursor, timeline, flipped)
                };
            },
        );
        self.selection.shift_for_inserted(&inserted);
    }

    /// Edit > Delete.
    fn delete_selection(&mut self) {
        let selection = mem::take(&mut self.selection);
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| commands::delete(chart, &selection),
        );
    }

    /// Whether `command` can run now; Margrete greys the menu entry and the button otherwise.
    fn is_enabled(&self, command: Command, context: &App) -> bool {
        if self.game.is_level() {
            return match Self::sekai_command(command) {
                Some(command) => self.sekai.read(context).can(command),
                None => Self::is_window_command(command),
            };
        }
        match command {
            Command::Undo => self.history.can_undo(),
            Command::Redo => self.history.can_redo(),
            // `FUN_1400dd4e0`; Margrete also greys them while playing (view state `+0x30`).
            Command::Delete
            | Command::Cut
            | Command::Copy
            | Command::MoveToTimeline
            | Command::FlipHorizontally
            | Command::FlipVertically
            | Command::MergeSlides(_)
            | Command::SlidesToAirSlides
            | Command::MergeAirCrushes
            | Command::ScaleTime => {
                !self.selection.is_empty() && !self.view_held() && !self.playing()
            }
            // `FUN_1400dd430`, and `FUN_1400dd580`, which also needs Margrete's clipboard format;
            // see `paste`.
            Command::SelectAll
            | Command::Unselect
            | Command::Paste { .. }
            | Command::PasteExact { .. }
            | Command::InsertMeasure
            | Command::DeleteMeasure
            | Command::DuplicateMeasure
            | Command::ChartProperty
            | Command::SplitSlides
            | Command::AirSlidesToSlides
            | Command::SplitAirCrushes => !self.view_held(),
            Command::ZoomIn => self.zoom < MAX_ZOOM,
            Command::ZoomOut => self.zoom > 0,
            _ => true,
        }
    }
    fn editor_shortcut_ready(&self, window: &Window, context: &App) -> bool {
        self.dialog.is_none()
            && self.bpm_dialog.is_none()
            && !self.menus_open()
            && self.combo.is_none()
            && !self.any_drag_active()
            && !self.sekai.read(context).dragging()
            && !window.is_text_input_focused()
    }

    fn on_key_up(&mut self, event: &KeyUpEvent, window: &mut Window, context: &mut Context<Self>) {
        if event.keystroke.key == TAB {
            self.tab_held = false;
            if mem::take(&mut self.tab_switch_pending) && self.editor_shortcut_ready(window, context) {
                let next = Game::ALL[(self.game as usize + 1) % Game::ALL.len()];
                self.set_game(next, window, context);
            }
        }
        if self.umiguri_key_up(&event.keystroke) {
            context.notify();
        }
    }

    /// Runs the command of an accelerator, unless it is disabled, which MFC checks too
    /// (`CWnd::OnCommand`). While a menu is open, Esc closes the menus and other keys do
    /// nothing, as Windows translates no accelerators while it tracks a menu.
    /// While the Snap grid interval dialog is open, the window takes no keys.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        if event.keystroke.key != TAB {
            self.tab_switch_pending = false;
        }
        if self.dialog.is_some() || self.bpm_dialog.is_some() {
            return;
        }
        // Alt with a letter marks a menu or an entry of the open menu, as Windows does.
        if self.mnemonic_key(&event.keystroke, window, context) {
            context.stop_propagation();
            return;
        }
        if self.menus_open() {
            self.navigate_menu(&event.keystroke.key, window, context);
            return;
        }
        if event.keystroke.key == TAB
            && !event.keystroke.modifiers.modified()
            && self.editor_shortcut_ready(window, context)
        {
            if !self.tab_held {
                self.tab_switch_pending = true;
                self.tab_held = true;
            }
            context.stop_propagation();
            return;
        }
        let typing = window.is_text_input_focused();
        if !typing
            && event.keystroke.key == "o"
            && event.keystroke.modifiers.control
            && event.keystroke.modifiers.shift
            && !event.keystroke.modifiers.alt
        {
            self.open_chart_browser(window, context);
            context.stop_propagation();
            return;
        }
        // `F8` shows/hides the UMIGURI quick-controls strip while the 3D view is open.
        if !typing
            && event.keystroke.key == "f8"
            && !event.keystroke.modifiers.modified()
            && self.panes.is_visible(panes::PaneKind::Umiguri)
        {
            self.panes.umiguri_controls_shown ^= true;
            context.notify();
            context.stop_propagation();
            return;
        }
        if !typing && self.umiguri_key_down(&event.keystroke) {
            context.notify();
            context.stop_propagation();
            return;
        }
        if let Some(list) = self.combo {
            self.list_key(list, &event.keystroke.key, window, context);
            context.notify();
            return;
        }
        if self.game.is_level() {
            self.sekai_key_down(&event.keystroke, typing, window, context);
            return;
        }
        if typing {
            if let Some(command) = accelerator(&event.keystroke).and_then(Command::from_id)
                && Self::runs_while_typing(command)
                && self.is_enabled(command, context)
            {
                self.run(command, window, context);
                context.notify();
                context.stop_propagation();
            }
            return;
        }
        if self.preset_placer_key(&event.keystroke) {
            context.notify();
            context.stop_propagation();
            return;
        }
        if self.curved_slide_key(&event.keystroke) {
            context.notify();
            context.stop_propagation();
            return;
        }
        if self.brush_key(&event.keystroke) {
            context.notify();
            context.stop_propagation();
            return;
        }
        if let Some(command) = accelerator(&event.keystroke).and_then(Command::from_id)
            && self.is_enabled(command, context)
        {
            // The number keys only pick the note type; the tool stays where it is. Menu and
            // toolbar picks still take up the Pen (`run`).
            match command {
                Command::NoteType(note_type) => self.note_type = note_type,
                _ => self.run(command, window, context),
            }
            context.notify();
            context.stop_propagation();
        } else if self.view_key(&event.keystroke) {
            self.update_hover(self.pointer_at, event.keystroke.modifiers, context);
            context.notify();
            context.stop_propagation();
        }
    }

    /// A key while the Project SEKAI editor is shown: an enabled accelerator runs, and the
    /// editor's own keys act unless a text field has the keyboard. Save, Open, New and Quit run
    /// even while a field has the keyboard, as other accelerators would edit text.
    fn sekai_key_down(
        &mut self,
        keystroke: &Keystroke,
        typing: bool,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if let Some(command) = accelerator(keystroke).and_then(Command::from_id)
            && self.is_enabled(command, context)
            && (!typing || Self::runs_while_typing(command))
        {
            self.run(command, window, context);
            context.notify();
            context.stop_propagation();
        } else if !typing
            && self
                .sekai
                .update(context, |sekai, context| sekai.key(keystroke, window, context))
        {
            context.stop_propagation();
        }
    }

    fn runs_while_typing(command: Command) -> bool {
        matches!(
            command,
            Command::Save | Command::SaveAs | Command::New | Command::Open | Command::Quit
        )
    }

    /// A key while the drop-down list `list` is open, which takes them all, as the list has the
    /// focus: Up and Down move the highlight, Enter chooses its entry and Esc closes the list.
    fn list_key(
        &mut self,
        list: ComboList,
        key: &str,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        match key {
            "up" => {
                self.combo = Some(ComboList {
                    hot: list.hot.saturating_sub(1),
                    ..list
                });
            }
            "down" => {
                let max_index = self.combo_entries(list.control).saturating_sub(1);
                self.combo = Some(ComboList {
                    hot: (list.hot + 1).min(max_index),
                    ..list
                });
            }
            "enter" => self.choose(list.control, list.hot, window, context),
            "escape" => self.combo = None,
            _ => {}
        }
    }

    /// Keys for interactive preset placement: `G` grid line, `C` 2-lane cell center, `V` divider,
    /// `S` sub-cell center, `F` field center, `D` 2D/3D, `[`/`]` scale, `M` horizontal mirror,
    /// `Enter` place at cursor, `Esc` cancel.
    fn preset_placer_key(&mut self, keystroke: &Keystroke) -> bool {
        let Some(mut placer) = self.preset_placer.clone() else {
            return false;
        };
        let m = keystroke.modifiers;
        if m.control || m.alt || m.platform {
            return false;
        }
        let next_align = match keystroke.key.as_str() {
            "g" => Some(PresetAlign::GridLine),
            "c" => Some(PresetAlign::CellCenter),
            "v" => Some(PresetAlign::Divider),
            "s" => Some(PresetAlign::SubCellCenter),
            "f" => Some(PresetAlign::FieldCenter),
            "[" => {
                placer.scale = (((placer.scale * PRESET_SCALE_STEPS).round() - 1.0) / PRESET_SCALE_STEPS).clamp(PRESET_SCALE_MIN, PRESET_SCALE_MAX);
                self.preset_placer = Some(placer);
                return true;
            }
            "]" => {
                placer.scale = (((placer.scale * PRESET_SCALE_STEPS).round() + 1.0) / PRESET_SCALE_STEPS).clamp(PRESET_SCALE_MIN, PRESET_SCALE_MAX);
                self.preset_placer = Some(placer);
                return true;
            }
            "m" => {
                placer.mirrored = !placer.mirrored;
                self.preset_placer = Some(placer);
                return true;
            }
            "d" => match &mut placer.preset {
                PendingPreset::Air { flat, .. } | PendingPreset::Imported { flat, .. } => {
                    *flat = !*flat;
                    self.preset_placer = Some(placer);
                    return true;
                }
                PendingPreset::Slide(_) => return false,
            },
            "t" => {
                if let PendingPreset::Imported { style, .. } = &mut placer.preset {
                    *style = style.toggled();
                    self.preset_placer = Some(placer);
                    return true;
                }
                return false;
            }
            "k" => {
                if let PendingPreset::Imported { use_colors, .. } = &mut placer.preset {
                    *use_colors = !*use_colors;
                    self.preset_placer = Some(placer);
                    return true;
                }
                return false;
            }
            "enter" => {
                let (lane, tick) = snap_preset_anchor(
                    placer.lane,
                    self.cursor.max(0),
                    self.snap,
                    placer.align,
                    self.chart.metadata.extended_field,
                );
                placer.lane = lane;
                placer.tick = tick;
                self.commit_preset(&placer);
                self.preset_placer = None;
                return true;
            }
            "escape" => {
                self.preset_placer = None;
                self.message = i18n::string(READY).into();
                return true;
            }
            _ => return false,
        };
        if let Some(align) = next_align {
            placer.align = align;
            let (raw_lane, raw_tick) = self.pointer(self.pointer_at);
            let (lane, tick) = snap_preset_anchor(
                raw_lane,
                raw_tick,
                self.snap,
                placer.align,
                self.chart.metadata.extended_field,
            );
            placer.lane = lane;
            placer.tick = tick;
            self.preset_placer = Some(placer);
        }
        true
    }

    /// A key for the Curved SLIDE editor, taken before the accelerators while it is open;
    /// `false` for any other. `R` stays the accelerator, to lift or add slides.
    fn curved_slide_key(&mut self, keystroke: &Keystroke) -> bool {
        let m = keystroke.modifiers;
        !self.curved_slides.is_empty()
            && !m.control
            && !m.alt
            && !m.platform
            && self.curved_action(&keystroke.key, m.shift)
    }

    /// Applies the Curved SLIDE editor action of `key` (with `shift`) to every active slide;
    /// `false` when `key` has none.
    fn curved_action(&mut self, key: &str, shift: bool) -> bool {
        match key {
            "enter" => self.commit_curved_slides(),
            "v" => {
                let slides = self.curved_slides.slides();
                let low = slides
                    .iter()
                    .map(CurvedSlide::min_tick)
                    .min()
                    .unwrap_or_default();
                let high = slides
                    .iter()
                    .map(|s| s.begin_tick().max(s.end_tick()))
                    .max()
                    .unwrap_or_default();
                for s in self.curved_slides.slides_mut() {
                    s.reverse_time(low + high);
                }
            }
            _ => {
                let each: fn(&mut CurvedSlide) = match (key, shift) {
                    ("1", _) => |s| s.apply_preset(CurvePreset::SCurve),
                    ("2", _) => |s| s.apply_preset(CurvePreset::EaseIn),
                    ("3", _) => |s| s.apply_preset(CurvePreset::EaseOut),
                    ("4", _) => |s| s.apply_preset(CurvePreset::Linear),
                    ("5", false) => |s| s.wave(1),
                    ("5", true) | ("%", _) => |s| s.wave(-1),
                    ("s", _) => CurvedSlide::cycle_step_mode,
                    ("m", _) => CurvedSlide::toggle_twin,
                    ("c", _) => CurvedSlide::add_copy,
                    ("e", _) => CurvedSlide::toggle_edge_mode,
                    ("h", _) => CurvedSlide::flip_lanes,
                    ("]", _) => CurvedSlide::extend,
                    ("+" | "=" | "a", _) => |s| {
                        s.insert_anchor_midpoint();
                    },
                    ("-" | "backspace", _) => |s| {
                        s.remove_last_interior_anchor();
                    },
                    _ => return false,
                };
                self.curved_slides.slides_mut().iter_mut().for_each(each);
            }
        }
        true
    }

    /// Handles a key the chart view takes itself (`FUN_1400de170`); `false` for any other.
    ///
    /// Up and Down scroll by a line, as `WM_VSCROLL` `SB_LINEUP` and `SB_LINEDOWN` do, and with
    /// Ctrl move the cursor. Margrete reads Shift, Ctrl and Alt and ignores the other modifiers.
    fn view_key(&mut self, keystroke: &Keystroke) -> bool {
        let up = match keystroke.key.as_str() {
            "up" => true,
            "down" => false,
            "escape" => {
                if !self.curved_slides.is_empty() {
                    self.drop_curved_slides();
                } else if self.any_drag_active() {
                    self.cancel_drag();
                } else {
                    self.selection.clear();
                    self.selection_by_toggle = false;
                }
                self.tool = Tool::Pen;
                return true;
            }
            _ => return false,
        };
        let held = keystroke.modifiers;
        match (held.control, held.shift || held.alt) {
            (false, false) => self.step_scroll(if up { Part::Up } else { Part::Down }),
            (true, false) => self.move_cursor(up),
            _ => {}
        }
        true
    }

    /// Moves the cursor one beat (`480` ticks, `FUN_1400de170`) up or down and scrolls to keep it
    /// in view, within the scroll range.
    fn move_cursor(&mut self, up: bool) {
        let (cursor, scroll) = cursor_stepped(
            self.cursor,
            up,
            CURSOR_KEY_STEP,
            &self.layout(),
            bottom_margin(self.zoom),
        );
        self.cursor = cursor;
        if let Some(scroll) = scroll {
            self.scroll_to(scroll);
        }
        if self.playback.is_none() {
            self.discard_paused_playback();
            let seconds = self.chart.events.seconds_at(Tick(self.cursor.max(0)));
            self.sync_umiguri_seek(seconds);
        }
    }

    /// Esc while a mouse button is held: drops the drag in progress (`FUN_1400e63f0`).
    ///
    /// Margrete rolls back the undo transaction the press opened, so the chart returns to how it
    /// was before the press and no undo step is added. The button is still down, but the rest of
    /// the drag does nothing.
    fn cancel_drag(&mut self) {
        self.edge_scroll = None;
        self.panes.cancel();
        if let Some(before) = self.take_pressed() {
            self.chart = before;
            self.bump_chart();
        }
        if let Gesture::Stretch(stretch) = mem::replace(&mut self.gesture, Gesture::Held) {
            self.selection = stretch.base_selection;
            self.message = i18n::string(READY).into();
        }
        self.fill_area = None;
        self.preset_placer = None;
    }

    /// Drops the Curved SLIDEs not committed yet, and the drag of one of their handles.
    fn drop_curved_slides(&mut self) {
        self.curved_slides.take();
        if matches!(self.gesture, Gesture::Curved(_)) {
            self.gesture = Gesture::Held;
        }
    }

    /// Whether the left button went down in a chart view and is still down (view state
    /// `+0x138`); the edit commands are greyed meanwhile.
    fn view_held(&self) -> bool {
        !matches!(
            self.gesture,
            Gesture::Idle | Gesture::Volume { .. } | Gesture::Speed { .. }
        )
    }

    fn is_checked(&self, command: Command) -> bool {
        match command {
            Command::ToggleControlNotes => self.control_notes,
            Command::ToggleSlideJudgingArea => self.slide_judging_area,
            Command::ToggleStatusBar => self.status_bar,
            Command::ToggleBeginLinking => self.unlink_begins,
            Command::ToggleMetronome => self.metronome,
            Command::ToggleFixCursor => self.fix_cursor,
            Command::ToggleDivisionSnap => self.division_snap,
            Command::TogglePane(pane) => self.panes.is_shown(pane),
            Command::ToggleToolbar(toolbar) => self.settings.toolbars_shown[toolbar.index()],
            Command::ToggleLockToolbars => self.settings.lock_toolbars,
            Command::SetTheme(mode) => crate::design::mode() == mode,
            // `0x1400eabe0`: checked while the splitter has two columns.
            Command::ToggleSplit => self.split.is_some(),
            Command::Tool(tool) => self.tool == tool,
            Command::NoteType(note_type) => self.note_type == note_type,
            _ => false,
        }
    }

    /// Layout of the chart view as it was last painted.
    fn layout(&self) -> Layout {
        self.layout_in(self.view_bounds.get(), self.zoom, self.scroll)
    }

    /// Layout of a chart view painted in `bounds` at `zoom` and `scroll`.
    fn layout_in(&self, bounds: Bounds<Pixels>, zoom: i32, scroll: i32) -> Layout {
        Layout::new(ViewState {
            width: f32::from(bounds.size.width) as i32,
            height: f32::from(bounds.size.height) as i32,
            zoom,
            scroll,
            extended_field: self.chart.metadata.extended_field,
        })
    }

    /// The scroll steps of the chart view as it was last painted.
    fn scroll_steps(&self) -> ScrollSteps {
        ScrollSteps::new(&self.layout(), self.scroll, self.scroll_range(self.cursor))
    }

    /// Ticks the scroll bar reaches above the start of the chart with the cursor at `cursor`.
    ///
    /// It follows the chart, not the scroll position, so the thumb keeps its length and the
    /// cursor mark its place while the view scrolls.
    fn scroll_range(&self, cursor: i32) -> i32 {
        scrollbar::range(crate::overview::last_tick(&self.chart.notes).max(cursor))
    }

    /// Scrolls to `scroll`, kept between the start of the chart and the end of the scroll range.
    fn scroll_to(&mut self, scroll: i32) {
        let furthest = scrollbar::furthest(self.scroll_range(self.cursor), &self.layout());
        self.scroll = scroll.clamp(0, furthest);
    }

    /// Calls `tick` every `interval` until the returned task is dropped.
    ///
    /// Ticks are scheduled against fixed deadlines, so time spent in `tick` and in rendering
    /// doesn't stretch the period (a plain sleep-after-tick loop drifted to ~90 Hz at 120 Hz).
    /// After a stall the schedule restarts from now instead of firing a burst of catch-up ticks.
    fn every(
        interval: Duration,
        context: &mut Context<Self>,
        mut tick: impl FnMut(&mut Self, &mut Context<Self>) + 'static,
    ) -> Task<()> {
        context.spawn(async move |this, cx| {
            let mut deadline = Instant::now() + interval;
            loop {
                cx.background_executor()
                    .timer(deadline.saturating_duration_since(Instant::now()))
                    .await;
                if this.update(cx, &mut tick).is_err() {
                    break;
                }
                deadline += interval;
                let now = Instant::now();
                if deadline < now {
                    deadline = now + interval;
                }
            }
        })
    }

    /// Scrolls the view smoothly at 60 FPS when the drag in progress is above or below it.
    fn scroll_at_edge(&mut self, context: &mut Context<Self>) {
        let (_, y) = self.view_pixel(self.pointer_at);
        let height = self.layout().height;
        let Some(part) = scrollbar::edge_part(y, height) else {
            return;
        };
        let overshoot = if y < 0 { -y } else { y - height };
        let speed = 1.0 + (overshoot as f32 / EDGE_SPEED_REACH).min(EDGE_SPEED_GAIN_MAX);
        let base = (self.scroll_steps().stepped(Part::Up) - self.scroll)
            .abs()
            .max(1);
        let step = ((base as f32 / EDGE_STEP_SHARE) * speed).round().max(1.0) as i32;
        let next = match part {
            Part::Up => self.scroll + step,
            Part::Down => (self.scroll - step).max(0),
            _ => return,
        };
        if next == self.scroll {
            return;
        }
        self.scroll_to(next);
        let at = self.pointer_at;
        match self.gesture {
            Gesture::Marquee(marquee) => {
                self.gesture = Gesture::Marquee(Marquee {
                    end: self.pointer(at),
                    ..marquee
                });
            }
            Gesture::Carry(carry) => self.gesture = Gesture::Carry(self.carry_to(carry, at)),
            Gesture::Stretch(_) => {
                self.drag_stretch(at, false, false);
            }
            Gesture::Note(_) => {
                self.drag_note(at);
            }
            _ => {}
        }
        context.notify();
    }

    /// Scrolls by a line or by a view, as the original scroll bar's arrows and track do.
    fn step_scroll(&mut self, part: Part) {
        self.scroll_to(self.scroll_steps().stepped(part));
    }

    /// Pixel of the chart view under `position`.
    fn view_pixel(&self, position: Point<Pixels>) -> (i32, i32) {
        let origin = self.view_bounds.get().origin;
        (
            f32::from(position.x - origin.x) as i32,
            f32::from(position.y - origin.y) as i32,
        )
    }

    /// Unclamped fractional lane (`FUN_140010460` `+0x0c`) and snapped tick under `position`, a
    /// point in the window.
    fn pointer(&self, position: Point<Pixels>) -> (f32, i32) {
        let layout = self.layout();
        let (x, y) = self.view_pixel(position);
        (
            layout.raw_lane_at(x),
            self.chart
                .events
                .snap_tick(Tick(layout.tick_at(y)), self.snap)
                .0,
        )
    }

    /// Like [`Self::pointer`], with the tick left unsnapped.
    fn raw_pointer(&self, position: Point<Pixels>) -> (f32, i32) {
        let layout = self.layout();
        let (x, y) = self.view_pixel(position);
        (layout.raw_lane_at(x), layout.tick_at(y))
    }

    /// Whether moving and resizing the selection snaps to the grid: always, unless it is only
    /// AIR-CRUSH art and Snap AIR-CRUSH Art to Divisions is off.
    fn selection_snaps(&self) -> bool {
        self.division_snap
            || !self.selection.iter().all(|object| {
                matches!(object, Object::Note(path)
                    if path.get(&self.chart.notes).is_some_and(|note| note.kind == NoteKind::AirCrush))
            })
    }

    /// Moves `carry` to the pointer at `position`, its first tick snapped to the grid when
    /// [`Self::selection_snaps`].
    fn carry_to(&self, carry: Carry, position: Point<Pixels>) -> Carry {
        let at = self.raw_pointer(position);
        if self.selection_snaps() {
            carry.to(at, |tick| {
                self.chart.events.snap_tick(Tick(tick), self.snap).0
            })
        } else {
            carry.to(at, |tick| tick)
        }
    }

    /// Left button pressed in the chart view (`FUN_1400e5f60`).
    ///
    /// The mouse actions are asked in Margrete's order and the first that applies takes the click.
    /// It sets the one [`Gesture`] the press makes; a press that only deselects, or that is the
    /// second click of a double click whose first click created a note, places nothing.
    #[expect(
        clippy::too_many_lines,
        reason = "dispatches Margrete's mouse-action priority chain"
    )]
    fn on_view_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        // A press while the last one is still open means its release never reached the window;
        // the last press ends where the pointer was last seen before this one begins.
        if self.any_drag_active() {
            self.on_up(self.pointer_at, context);
        }
        self.pointer_at = event.position;
        let placed_before = mem::take(&mut self.placed_by_press);
        let (x, y) = self.view_pixel(event.position);
        // While playing, the view takes no presses; which of Margrete's mouse actions stay usable
        // then is not known.
        if self.playing() {
            return;
        }
        if let Some(mut placer) = self.preset_placer.take() {
            let (raw_lane, raw_tick) = self.pointer(event.position);
            let (lane, tick) = snap_preset_anchor(
                raw_lane,
                raw_tick,
                self.snap,
                placer.align,
                self.chart.metadata.extended_field,
            );
            placer.lane = lane;
            placer.tick = tick;
            self.commit_preset(&placer);
            self.gesture = Gesture::Held;
            context.notify();
            return;
        }
        self.gesture = Gesture::Held;
        if placed_before && event.click_count >= 2 {
            return;
        }
        self.edge_scroll = Some(Self::every(EDGE_INTERVAL, context, Self::scroll_at_edge));
        self.press_from(Rc::clone(&self.chart));
        let control = event.modifiers.control;
        let attribute = self.tool == Tool::Attribute;
        let layout = self.layout();
        let in_field = (layout.field.0..=layout.field.1).contains(&x);
        // Attribute Editing Mode asks for notes alone, as a Ctrl+click does (`FUN_1400e2a10`).
        let found = self.hit_at(event.position, control || attribute);
        let on_frame = matches!(found, Some(Hit::Frame))
            || found.as_ref().and_then(Hit::frame_handle).is_some();
        if let Some(object) = found
            .as_ref()
            .and_then(Hit::object)
            .filter(|_| control && !attribute)
        {
            commands::toggle(&self.chart, &mut self.selection, &object);
            self.selection_by_toggle = true;
        } else if matches!(found, Some(Hit::Frame)) {
            self.gesture = Gesture::Carry(self.begin_carry(self.raw_pointer(event.position)));
        } else if self.click_curved_slide(found.as_ref(), &layout, y, event) {
            self.press = None;
        } else if let Some(stroke) = self
            .height_stroke(found.as_ref(), y, event.modifiers)
            .filter(|_| self.tool == Tool::Pen && event.click_count == 1)
        {
            // Alt+drag on an AIR-SLIDE or AIR-CRUSH node sets its height; a double click still
            // lifts a slide below.
            self.selection.clear();
            self.gesture = Gesture::Note(stroke);
        } else if let Some(path) = self
            .slide_hit(found.as_ref())
            .filter(|_| self.tool == Tool::Pen && event.modifiers.alt)
        {
            // Alt+Double-Click lifts the slide into the Curved SLIDE editor; its first click does
            // nothing.
            self.press = None;
            if event.click_count == 2
                && let Some(slide) = self.lift_slide(&path)
            {
                self.edit_curve(slide);
            }
        } else if let Some(Hit::Note(path)) = found.as_ref().filter(|_| attribute) {
            // The popup's entries make their own undo steps. The popup takes the release, which
            // the view then misses, so the press ends here.
            self.press = None;
            self.edge_scroll = None;
            self.gesture = Gesture::Idle;
            self.open_attribute_menu(path.clone(), event.position);
        } else if self.tool == Tool::Pen
            && event.click_count == 2
            && self.switch_note(found.as_ref())
        {
            // NoteDblClk took the double click.
            self.selection.clear();
        } else if let Some(Hit::Event(object)) = found
            .as_ref()
            .filter(|_| matches!(self.tool, Tool::Pen | Tool::Select) && event.click_count == 2)
        {
            // NoteDblClk on an event label; the dialog sets the event as its own history step.
            self.selection.clear();
            self.press = None;
            self.open_event_dialog(object, window, context);
        } else if let Some(Hit::Body(crush)) = found.as_ref().filter(|_| {
            self.tool == Tool::Pen && event.modifiers.shift && self.on_air_crush(found.as_ref())
        }) {
            // MoveAirCrushInterval (`FUN_1400a7490`).
            self.selection.clear();
            self.gesture = Gesture::Note(Stroke {
                note: crush.clone(),
                grip: Grip::Interval,
            });
        } else if event.modifiers.alt
            && in_field
            && ((self.tool == Tool::Pen && found.is_none())
                || (self.tool == Tool::Eraser
                    && !matches!(found, Some(Hit::Event(_) | Hit::ImageBody(_)))))
        {
            // Alt+drag on empty space in Pen mode paints a note brush; with the Eraser anywhere
            // on the field, the erase brush.
            self.selection.clear();
            let at = self.pointer(event.position);
            let drag = BrushDrag {
                from: at,
                to: at,
                erase: self.tool == Tool::Eraser,
            };
            self.gesture = Gesture::Brush(Box::new(Brushing {
                drag,
                path: vec![at],
                preview: None,
            }));
            self.paint_brush();
        } else if self.tool == Tool::Pen
            && (pen::applies(self.note_type, &self.chart, found.as_ref(), in_field)
                || matches!(found, Some(Hit::Body(_) | Hit::SideBody(_))))
        {
            let applies = pen::applies(self.note_type, &self.chart, found.as_ref(), in_field);
            let shift =
                (!applies && matches!(found, Some(Hit::Body(_)))).then_some(event.modifiers.shift);
            if let Some(hit @ (Hit::Note(_) | Hit::Body(_))) = found.as_ref() {
                // A press on a note adds to it only once released without a drag; until then a
                // head is held to be moved.
                self.selection.clear();
                let insert = PendingInsert {
                    hit: hit.clone(),
                    at: (x, y),
                    from: event.position,
                    point: shift,
                };
                let stroke = self
                    .grip(found.as_ref(), x, y)
                    .map(|(note, grip)| Stroke { note, grip });
                self.gesture = Gesture::Pending { insert, stroke };
            } else if found.is_none() && !self.selection.is_empty() {
                // A click that clears the selection does only that; the next click places.
                self.selection.clear();
            } else {
                self.selection.clear();
                if let Some(stroke) = self.insert_note(found.as_ref(), (x, y), shift) {
                    self.gesture = Gesture::Note(stroke);
                }
            }
        } else if let Some((note, grip)) = (self.tool == Tool::Pen)
            .then(|| self.grip(found.as_ref(), x, y))
            .flatten()
        {
            self.selection.clear();
            self.gesture = Gesture::Note(Stroke { note, grip });
        } else if let Some(Hit::Event(object)) = found
            .as_ref()
            .filter(|_| matches!(self.tool, Tool::Pen | Tool::Select))
        {
            // The port also takes the label with the Select tool; a click without a drag opens
            // its dialog on release, a drag moves the event.
            self.selection.clear();
            self.gesture = Gesture::Event {
                object: object.clone(),
                click: Some(event.position),
            };
        } else if let Some(Hit::Event(object)) =
            found.as_ref().filter(|_| self.tool == Tool::Eraser)
        {
            self.gesture = Gesture::EraseEvent(object.clone());
        } else if let Some(&Hit::ImageBody(index)) =
            found.as_ref().filter(|_| self.tool == Tool::Eraser)
        {
            self.gesture = Gesture::EraseImage(index);
        } else if let Some(drag) = found
            .as_ref()
            .filter(|_| self.tool == Tool::Pen)
            .and_then(|hit| self.grab_image(hit, y))
        {
            // Margrete changes reference images outside its transactions, so this drag makes
            // no undo step.
            self.press = None;
            self.gesture = Gesture::Image(drag);
        } else if self.tool == Tool::Eraser || (self.tool == Tool::Select && !on_frame) {
            let at = self.pointer(event.position);
            self.cursor = at.1;
            self.gesture = Gesture::Marquee(Marquee {
                erase: self.tool == Tool::Eraser,
                each: event.modifiers.shift,
                start: at,
                end: at,
            });
            if !control {
                self.selection.clear();
            }
        } else if let Some(handle) = found.as_ref().and_then(Hit::frame_handle) {
            if let Some(stretch) = self.begin_stretch(handle) {
                self.gesture = Gesture::Stretch(Box::new(stretch));
            }
        } else if !attribute {
            // `FUN_1400e5f60`: clicking where no action applies clears selection unless in Attribute mode.
            self.selection.clear();
        }
        context.notify();
    }

    /// Right button released on the chart view (`WM_RBUTTONUP`, `0x1400e2fe0`): opens menu 119
    /// (+ Note Type submenu) at the pointer unless Shift is held or playback is running.
    fn on_view_right_up(
        &mut self,
        event: &MouseUpEvent,
        _window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if event.modifiers.shift || self.playing() {
            return;
        }
        if self.preset_placer.take().is_some() {
            self.message = i18n::string(READY).into();
            context.stop_propagation();
            context.notify();
            return;
        }
        self.close_menus();
        self.combo = None;
        let hit = self.hit_at(event.position, true);
        let note_timeline = match hit.as_ref() {
            Some(Hit::Note(path) | Hit::Body(path) | Hit::SideNode(path) | Hit::SideBody(path)) => {
                path.get(&self.chart.notes)
                    .map(|note| note.timeline)
                    .filter(|&tl| tl != self.timeline)
            }
            _ => None,
        };
        let slide = self
            .slide_under(event.position)
            .and_then(|path| Some(path.get(&self.chart.notes)?.id));
        self.menu_point = self.pointer(event.position);
        self.patterns = patterns::list(&patterns::directory(&self.settings_directory));
        self.context_menu = Some(menubar::ContextMenu {
            at: event.position,
            slide,
            note_timeline,
        });
        context.stop_propagation();
        context.notify();
    }

    /// Handles a left-click when Curved SLIDEs are active (handle or ribbon drag, symmetry toggle,
    /// Alt+click anchor removal, Shift/double-click anchor insertion, or outside click to commit).
    fn click_curved_slide(
        &mut self,
        found: Option<&Hit>,
        layout: &Layout,
        y: i32,
        event: &MouseDownEvent,
    ) -> bool {
        if let Some(&Hit::CurvedSlide {
            index,
            handle,
            offset,
        }) = found
        {
            if let Handle::Anchor(anchor_index) = handle
                && event.modifiers.alt
            {
                if let Some(slide) = self.curved_slides.get_mut(index) {
                    slide.remove_anchor(anchor_index);
                }
            } else if matches!(handle, Handle::Ribbon(..))
                && (event.modifiers.shift || event.click_count == 2)
            {
                let tick = self
                    .chart
                    .events
                    .snap_tick(Tick(layout.tick_at(y)), self.snap)
                    .0;
                if let Some(slide) = self.curved_slides.get_mut(index) {
                    slide.insert_anchor_at(tick);
                }
            } else if let (Handle::CopyBegin(copy) | Handle::CopyEnd(copy), true) =
                (handle, event.modifiers.alt)
            {
                if let Some(slide) = self.curved_slides.get_mut(index) {
                    slide.remove_copy(copy);
                }
            } else if handle.drags() {
                let last = self
                    .curved_slides
                    .slides()
                    .get(index)
                    .map_or(0, |s| s.anchors.len() - 1);
                let ends = matches!(handle, Handle::Anchor(i) if i == 0 || i == last);
                let group =
                    (ends && event.modifiers.control).then(|| self.curved_slides.slides().to_vec());
                self.gesture = Gesture::Curved(Box::new(CurvedDrag {
                    index,
                    handle,
                    offset,
                    group,
                }));
            } else if let Some(slide) = self.curved_slides.get_mut(index) {
                slide.toggle(handle);
            }
            return true;
        }
        if self.curved_slides.is_empty() {
            return false;
        }
        if event.modifiers.shift || event.click_count == 2 {
            let tick = self
                .chart
                .events
                .snap_tick(Tick(layout.tick_at(y)), self.snap)
                .0;
            for slide in self.curved_slides.slides_mut() {
                if slide.insert_anchor_at(tick).is_some() {
                    break;
                }
            }
        } else {
            self.commit_curved_slides();
        }
        true
    }

    /// Insert > Curved SLIDE (`R`): lifts every selected slide, else (with nothing selected)
    /// the slide under the pointer, else adds a new Curved SLIDE at the cursor.
    fn insert_curved_slide(&mut self) {
        let lifted = if self.selection.is_empty() {
            self.slide_under(self.pointer_at)
                .and_then(|path| self.lift_slide(&path))
                .into_iter()
                .collect()
        } else {
            self.lift_slides(&self.selected_slides())
        };
        if lifted.is_empty() {
            self.curved_slides.push(CurvedSlide::new(self.cursor));
        }
        for slide in lifted {
            self.edit_curve(slide);
        }
    }

    /// Opens the lifted `slide` in the Curved SLIDE editor.
    fn edit_curve(&mut self, slide: CurvedSlide) {
        self.selection.clear();
        self.curved_slides.push(slide);
    }

    /// Puts a short note at each snap step strictly inside the `SLIDE` with id `id`, over the
    /// lanes it covers there, as one undo step. The note is of the Pen's type when that is a
    /// `TAP`, `ExTAP`, `FLICK` or `DAMAGE`, else a `TAP`.
    fn fill_along_slide(&mut self, id: ObjectId) {
        let Some(slide) = curved_slide::find_path(&self.chart.notes, id)
            .and_then(|path| path.get(&self.chart.notes))
            .cloned()
        else {
            return;
        };
        let (begin, Some(end)) = (slide.tick.0, slide.children.last()) else {
            return;
        };
        if slide.kind != NoteKind::Slide {
            return;
        }
        let note_type = if matches!(
            self.note_type,
            NoteType::ExTap | NoteType::Flick | NoteType::Damage
        ) {
            self.note_type
        } else {
            NoteType::Tap
        };
        let (snap, timeline, end) = (self.snap.max(1), self.timeline, end.tick.0);
        let mut ticks = Vec::new();
        let mut tick = begin;
        loop {
            tick = self
                .chart
                .events
                .snap_tick(Tick(tick + snap), snap)
                .0
                .max(tick + 1);
            if tick >= end {
                break;
            }
            ticks.push(tick);
        }
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                for &tick in &ticks {
                    let Some((left, width)) = curved_slide::slide_span_at(&slide, tick) else {
                        continue;
                    };
                    let width = (width.round() as i32).clamp(1, FIELD_LANES);
                    let pen = Pen {
                        note_type,
                        width,
                        snap,
                        timeline,
                    };
                    #[expect(clippy::cast_precision_loss, reason = "widths are small")]
                    let lane = left.round() + width as f32 * 0.5;
                    pen::place(chart, &pen, None, lane, tick);
                }
            },
        );
    }

    /// Fill Area with Slide in the chart context menu: fills the free lanes of the last
    /// Select-tool drag with SLIDEs of the Pen's timeline in one undo step, and selects them.
    fn fill_area(&mut self) {
        let Some(region) = self.fill_area else { return };
        let area = gap_fill::Area {
            lanes: region.lanes,
            ticks: (region.ticks.0.0, region.ticks.1.0),
        };
        let slides = gap_fill::fill(&self.chart.notes, area, self.snap);
        if slides.is_empty() {
            self.message = "Fill Area with Slide: no free lanes".into();
            return;
        }
        let (timeline, start) = (self.timeline, self.chart.notes.len());
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                for points in &slides {
                    Self::place_slide(
                        chart,
                        None,
                        points,
                        (NoteKind::Slide, LongAttribute::End),
                        timeline,
                        chunithm_fumen::model::ExAttribute::None,
                    );
                }
            },
        );
        let end = self.chart.notes.len();
        self.select_note_range(start..end);
        self.message = format!("Fill Area with Slide: {} SLIDE", end - start).into();
    }

    /// Unlink Repeats, Note Brush > pattern, Step and Taper, and Stamp Pattern > Mirrored and
    /// Time ×N in the chart context menu.
    fn set_tool(&mut self, command: Command) {
        match command {
            Command::BrushPattern(pattern) => self.brush.pattern = pattern,
            Command::BrushStep(step) => self.brush.step = step,
            Command::UnlinkRepeats => self.links.clear(),
            Command::ToggleBrushTaper => self.brush.taper = !self.brush.taper,
            Command::ToggleBrushMirrored => self.brush.mirrored = !self.brush.mirrored,
            Command::ToggleBrushReplace => self.brush.replace = !self.brush.replace,
            Command::ToggleStampMirrored => self.stamp.0 = !self.stamp.0,
            Command::StampScale(percent) => self.stamp.1 = percent,
            _ => {}
        }
    }

    /// Save Selection as Pattern... and Stamp Pattern > name in the chart context menu.
    fn pattern_command(&mut self, command: Command, window: &Window, context: &mut Context<Self>) {
        let directory = patterns::directory(&self.settings_directory);
        match command {
            Command::SavePattern => {
                let Some(text) = clipboard::copy(&self.chart, &self.selection, None) else {
                    return;
                };
                if let Err(error) = fs::create_dir_all(&directory) {
                    self.message = format!("Cannot make {}: {error}", directory.display()).into();
                    return;
                }
                let chosen = context.prompt_for_new_path(&directory, Some("Pattern"));
                context.spawn_in(window, async move |this, context| {
                    let Ok(Ok(Some(path))) = chosen.await else {
                        return;
                    };
                    let path = patterns::with_extension(path);
                    this.update(context, |this, context| {
                        this.message = match fs::write(&path, text) {
                            Ok(()) => format!("Saved pattern {}", path.display()),
                            Err(error) => format!("Cannot save {}: {error}", path.display()),
                        }
                        .into();
                        context.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Command::StampPattern(index) => {
                let (mirrored, percent) = self.stamp;
                let Some(name) = self.patterns.get(index).cloned() else {
                    return;
                };
                let mut clip = match patterns::load(&directory, &name) {
                    Ok(clip) => clip,
                    Err(error) => {
                        self.message = format!("Cannot read pattern {name}: {error}").into();
                        return;
                    }
                };
                patterns::scale(&mut clip, percent);
                let (cursor, timeline) = (Tick(self.menu_point.1.max(0)), self.timeline);
                let mut inserted = Vec::new();
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| {
                        inserted = commands::paste(chart, clip, cursor, timeline, mirrored);
                    },
                );
                self.selection.shift_for_inserted(&inserted);
                self.message = format!("Stamped {name}").into();
            }
            _ => {}
        }
    }

    /// Where AIR shapes go: the last right-click, or `tick` and `lane` when given.
    fn air_place(&self, tick: Option<i32>, lane: Option<f64>) -> air_shapes::Place {
        let (menu_lane, menu_tick) = self.menu_point;
        let tick = tick.unwrap_or(menu_tick).max(0);
        let events = &self.chart.events;
        let bar = events.bar_at(Tick(tick));
        let length = events.bar_tick(bar + 1).0 - events.bar_tick(bar).0;
        air_shapes::Place {
            lane: lane.unwrap_or(f64::from(menu_lane)),
            tick,
            length,
            snap: self.snap.max(1),
            width: self.note_width,
            extended: self.chart.metadata.extended_field,
        }
    }

    /// Adds `crushes`, each as its points, as AIR-CRUSHes on the current timeline in one undo
    /// step, and says `what` was added.
    fn place_crushes(&mut self, crushes: &[Vec<SampledPoint>], what: &str) {
        let colored: Vec<air_shapes::ColoredCrush> = crushes
            .iter()
            .map(|points| air_shapes::ColoredCrush {
                points: points.clone(),
                variation: 0,
            })
            .collect();
        self.place_colored_crushes(&colored, what, chunithm_fumen::model::ExAttribute::None);
    }

    /// Adds `crushes` with their per-path AIR-CRUSH color `variation` and `ex_attribute` in one undo step,
    /// returning the range of newly appended root note indices.
    fn place_colored_crushes(
        &mut self,
        crushes: &[air_shapes::ColoredCrush],
        what: &str,
        ex_attribute: chunithm_fumen::model::ExAttribute,
    ) -> std::ops::Range<usize> {
        let timeline = self.timeline;
        let start = self.chart.notes.len();
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                for crush in crushes {
                    if let Some(mut note) = Self::build_slide_note(
                        &crush.points,
                        NoteKind::AirCrush,
                        LongAttribute::End,
                        timeline,
                        ex_attribute,
                        Vec::new(),
                    ) {
                        note.variation = crush.variation;
                        chart.notes.push(note);
                    }
                }
            },
        );
        let end = self.chart.notes.len();
        let points: usize = crushes.iter().map(|c| c.points.len()).sum();
        self.message = format!("{what}: {} AIR-CRUSH, {points} points", crushes.len()).into();
        start..end
    }

    /// Slide Presets, AIR Shapes and Import Outline of the chart context menu.
    ///
    /// Slide Presets and AIR Shapes enter interactive click-to-place mode with a live translucent
    /// preview and cell-center / lane-grid / field-center alignment controls.
    fn shape_command(&mut self, command: Command, window: &Window, context: &Context<Self>) {
        match command {
            Command::SlidePreset(preset) => {
                self.begin_preset_placement(PendingPreset::Slide(preset));
            }
            Command::AirShape(shape) => {
                self.begin_preset_placement(PendingPreset::Air { shape, flat: false });
            }
            Command::FlatOutline(shape) => {
                self.begin_preset_placement(PendingPreset::Air { shape, flat: true });
            }
            Command::ImportOutline => Self::choose_outline(window, context),
            _ => {}
        }
    }

    /// Starts interactive placement for `preset`, pre-snapped to integer grid lines (`1..=15`) so
    /// every 2-lane cell center (`1, 3, 5, 7, 9, 11, 13, 15`), bright cell divider (`2, 4, 6, 8,
    /// 10, 12, 14`), and field center (`8`) aligns cleanly on the grid without half-lane drift.
    fn begin_preset_placement(&mut self, preset: PendingPreset) {
        let align = PresetAlign::GridLine;
        let (lane, tick) = snap_preset_anchor(
            self.menu_point.0,
            self.menu_point.1,
            self.snap,
            align,
            self.chart.metadata.extended_field,
        );
        let label = preset.label();
        self.preset_placer = Some(PresetPlacer {
            preset,
            align,
            lane,
            tick,
            scale: 1.0,
            mirrored: false,
        });
        self.message = format!(
            "{label}: click to place ([ / ] or Wheel: Scale, M: Mirror, G/C/V/S/F: Align, D: 2D/3D, Enter: At Cursor)"
        )
        .into();
    }

    /// Computes `(is_air, crushes)` for `placer`, applying its live `scale` and `mirrored` settings.
    fn build_preset_paths(&self, placer: &PresetPlacer) -> (bool, Vec<air_shapes::ColoredCrush>) {
        let tick = placer.tick.max(0);
        let events = &self.chart.events;
        let bar = events.bar_at(Tick(tick));
        let length = events.bar_tick(bar + 1).0 - events.bar_tick(bar).0;
        match &placer.preset {
            PendingPreset::Slide(preset) => {
                let place = slide_presets::Place {
                    lane: placer.lane,
                    tick,
                    length,
                    snap: self.snap.max(1),
                    width: self.note_width,
                };
                let paths = transform_preset_paths(
                    slide_presets::build(*preset, place),
                    placer.lane,
                    tick,
                    placer.scale,
                    placer.mirrored,
                    self.chart.metadata.extended_field,
                );
                (
                    false,
                    paths
                        .into_iter()
                        .map(|points| air_shapes::ColoredCrush {
                            points,
                            variation: 0,
                        })
                        .collect(),
                )
            }
            PendingPreset::Air { shape, flat } => {
                let place = air_shapes::Place {
                    lane: f64::from(placer.lane),
                    tick,
                    length,
                    snap: self.snap.max(1),
                    width: self.note_width,
                    extended: self.chart.metadata.extended_field,
                };
                let paths = transform_preset_paths(
                    air_shapes::build_with_mode(*shape, place, *flat),
                    placer.lane,
                    tick,
                    placer.scale,
                    placer.mirrored,
                    self.chart.metadata.extended_field,
                );
                (
                    true,
                    paths
                        .into_iter()
                        .map(|points| air_shapes::ColoredCrush {
                            points,
                            variation: 0,
                        })
                        .collect(),
                )
            }
            PendingPreset::Imported {
                art,
                flat,
                style,
                use_colors,
                ..
            } => {
                let place = air_shapes::Place {
                    lane: f64::from(placer.lane),
                    tick,
                    length,
                    snap: self.snap.max(1),
                    width: self.note_width,
                    extended: self.chart.metadata.extended_field,
                };
                let options = air_shapes::ImportOptions {
                    flat: *flat,
                    style: *style,
                    scale: f64::from(placer.scale),
                    mirrored: placer.mirrored,
                    use_colors: *use_colors,
                    budget: air_shapes::IMPORT_BUDGET,
                };
                (true, air_shapes::build_imported(art, place, options))
            }
        }
    }

    /// Commits `placer` at its exact snapped `(lane, tick)` with its live scale and mirror in one undo step.
    fn commit_preset(&mut self, placer: &PresetPlacer) {
        self.menu_point = (placer.lane, placer.tick);
        let (is_air, crushes) = self.build_preset_paths(placer);
        let label = placer.preset.label();
        if is_air {
            let ex_attribute = if matches!(placer.preset, PendingPreset::Imported { flat: true, .. }) {
                chunithm_fumen::model::ExAttribute::AxisY
            } else {
                chunithm_fumen::model::ExAttribute::None
            };
            let added = self.place_colored_crushes(&crushes, &label, ex_attribute);
            if matches!(placer.preset, PendingPreset::Imported { .. }) && !added.is_empty() {
                self.select_note_range(added);
            }
        } else {
            let timeline = self.timeline;
            record(
                &mut self.history,
                &mut self.chart,
                &mut self.links,
                |chart| {
                    for crush in &crushes {
                        Self::place_slide(
                            chart,
                            None,
                            &crush.points,
                            (NoteKind::Slide, LongAttribute::End),
                            timeline,
                            chunithm_fumen::model::ExAttribute::None,
                        );
                    }
                },
            );
            self.message = format!("{label}: {} SLIDE", crushes.len()).into();
        }
    }

    /// Builds (or reuses the cached) live preview geometry for `placer`.
    fn build_preset_preview(&self, placer: &PresetPlacer) -> Rc<timeline::PresetPreview> {
        let key = PresetPreviewKey::new(self.chart_version(), self.snap, self.note_width, placer);
        if let Some((cached_key, cached)) = self.preset_preview_cache.borrow().as_ref()
            && *cached_key == key
        {
            return Rc::clone(cached);
        }
        let tick = placer.tick.max(0);
        let (is_air, paths) = self.build_preset_paths(placer);
        let preview = Rc::new(timeline::PresetPreview {
            anchor_lane: placer.lane,
            anchor_tick: tick,
            is_air,
            paths,
        });
        *self.preset_preview_cache.borrow_mut() = Some((key, Rc::clone(&preview)));
        preview
    }

    /// A freehand stroke `(lane, height)` drawn in the Front View, added at the cursor.
    pub(super) fn place_freehand(&mut self, stroke: &[(f64, f64)]) {
        if let Some(points) = air_shapes::freehand(stroke, self.air_place(Some(self.cursor), None))
        {
            self.place_crushes(&[points], "Freehand");
        }
    }

    /// Traces (2D) Presets > Import SVG / Image Outline...: asks for an SVG or image and routes
    /// its vector / centerline AIR-CRUSH traces through [`PresetPlacer`] for live preview, 2D/3D
    /// switching, Centerline/Outline switching, color mapping, alignment, scaling, and mirroring.
    fn choose_outline(window: &Window, context: &Context<Self>) {
        let options = PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        };
        let chosen = context.prompt_for_paths(options);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            if !has_extension(&path, &OUTLINE_FILES) {
                let message = wrong_type(&path, &OUTLINE_FILES);
                this.update(context, |this, context| {
                    this.message = message.into();
                    context.notify();
                })
                .ok();
                return;
            }
            this.update(context, |this, context| {
                match air_shapes::ImportedArt::load(&path) {
                    Ok(art) => {
                        if art.is_empty() {
                            this.message = format!("No outline found in {}", path.display()).into();
                        } else {
                            let name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("SVG / Image Outline")
                                .to_owned();
                            let style = art.default_style;
                            this.begin_preset_placement(PendingPreset::Imported {
                                name: name.into(),
                                art: Rc::new(art),
                                flat: true,
                                style,
                                use_colors: true,
                            });
                        }
                    }
                    Err(error) => {
                        this.message = format!("Cannot trace {}: {error}", path.display()).into();
                    }
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Refits the selected slides, or the one with id `id` when none is selected, with fewer
    /// notes where [`CurvedSlide::simplify`] finds a close fit, as one undo step; each refit
    /// slide keeps its curve as a recipe.
    fn simplify_slides(&mut self, id: ObjectId) {
        let mut paths = self.selected_slides();
        if paths.is_empty() {
            paths.extend(curved_slide::find_path(&self.chart.notes, id));
        }
        let hidden = self.curved_slides.hidden();
        let slides: Vec<(ObjectId, CurvedSlide)> = paths
            .iter()
            .filter_map(|path| path.get(&self.chart.notes))
            .filter(|note| !hidden.contains(&note.id))
            .filter_map(|note| Some((note.id, CurvedSlide::simplify(note, self.snap)?)))
            .collect();
        let timeline = self.timeline;
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                for (_, slide) in &slides {
                    Self::place_slide(
                        chart,
                        slide.replacing,
                        slide.elements(),
                        (slide.kind, slide.end_attribute),
                        timeline,
                        chunithm_fumen::model::ExAttribute::None,
                    );
                }
            },
        );
        for (id, slide) in &slides {
            self.recipes.record(slide, *id, &[]);
        }
        if !slides.is_empty() {
            self.selection.clear();
        }
        self.message = format!("Simplified {} of {} slides", slides.len(), paths.len()).into();
    }

    /// Moves the note brush's end to `position`; returns whether it changed.
    fn drag_brush(&mut self, position: Point<Pixels>) -> bool {
        let to = self.pointer(position);
        let Gesture::Brush(brushing) = &mut self.gesture else {
            return false;
        };
        #[expect(
            clippy::float_cmp,
            reason = "exact change detection on pointer position"
        )]
        let moved = to.0 != brushing.drag.to.0 || to.1 != brushing.drag.to.1;
        if moved {
            brushing.drag.to = to;
            brushing.path.push(to);
            self.paint_brush();
        }
        moved
    }

    /// Redraws the note brush's notes as ghosts over the chart as it was at the press, works out
    /// the chart its release leaves, and tells its settings and keys in the status bar.
    fn paint_brush(&mut self) {
        let (Gesture::Brush(brushing), Some(press)) = (&self.gesture, &self.press) else {
            return;
        };
        let (drag, before) = (brushing.drag, Rc::clone(&press.before));
        if drag.erase {
            self.paint_erase_brush(drag, &before);
            return;
        }
        let snap = self.snap.max(1);
        let (first, last) = (drag.from.1.min(drag.to.1), drag.from.1.max(drag.to.1));
        let mut ticks = vec![first];
        let mut tick = first;
        loop {
            tick = before
                .events
                .snap_tick(Tick(tick + snap), snap)
                .0
                .max(tick + 1);
            if tick > last {
                break;
            }
            ticks.push(tick);
        }
        if drag.to.1 < drag.from.1 {
            ticks.reverse();
        }
        // Short notes are brushed as they are; an AIR goes onto a TAP; anything else becomes a TAP.
        let air = matches!(
            self.note_type,
            NoteType::AirUp
                | NoteType::AirUpLeft
                | NoteType::AirUpRight
                | NoteType::AirDown
                | NoteType::AirDownLeft
                | NoteType::AirDownRight
        );
        let (note_type, unsupported) = match self.note_type {
            kind @ (NoteType::Tap | NoteType::ExTap | NoteType::Flick | NoteType::Damage) => {
                (kind, false)
            }
            _ => (NoteType::Tap, !air),
        };
        let field = if before.metadata.extended_field {
            (-FIELD_LANES, 2 * FIELD_LANES)
        } else {
            (0, FIELD_LANES)
        };
        let path: Vec<f32> = ticks
            .iter()
            .map(|&tick| brush::lane_on_path(self.brush_path(), tick))
            .collect();
        let stamps = self.brush.run(
            &ticks,
            drag.from.0,
            drag.to.0,
            &path,
            self.note_width,
            field,
        );
        let ghost_of = |note_type, stamp: &brush::Stamp| {
            let (kind, direction) = ghost_look(note_type);
            Some(timeline::GhostNote {
                kind,
                direction,
                x: stamp.x,
                width: stamp.width,
                tick: stamp.tick,
            })
        };
        let mut ghosts = Vec::new();
        let mut placed = Vec::new();
        let mut replaced = Vec::new();
        let mut skipped = 0;
        for stamp in &stamps {
            let blocking = brush_blocking(&before, stamp);
            let place = match &blocking {
                BrushBlocking::Free => true,
                BrushBlocking::Short(roots) if self.brush.replace => {
                    replaced.extend_from_slice(roots);
                    true
                }
                BrushBlocking::Short(_) | BrushBlocking::Long => false,
            };
            let warn = !matches!(blocking, BrushBlocking::Free);
            skipped += usize::from(!place);
            ghosts.extend(ghost_of(note_type, stamp).map(|ghost| (ghost, warn)));
            if air {
                ghosts.extend(ghost_of(self.note_type, stamp).map(|ghost| (ghost, warn)));
            }
            if place {
                placed.push(*stamp);
            }
        }
        let mut chart = Chart::clone(&before);
        replaced.sort_unstable();
        replaced.dedup();
        for &root in replaced.iter().rev() {
            chart.notes.remove(root);
        }
        for stamp in &placed {
            let pen = Pen {
                note_type,
                width: stamp.width,
                snap,
                timeline: self.timeline,
            };
            #[expect(clippy::cast_precision_loss, reason = "lanes are small")]
            let lane = stamp.x as f32 + stamp.width as f32 * 0.5;
            let tap = pen::place(&mut chart, &pen, None, lane, stamp.tick);
            if air && let Some(tap) = tap {
                let pen = Pen {
                    note_type: self.note_type,
                    ..pen
                };
                pen::place(&mut chart, &pen, Some(&Hit::Note(tap)), lane, stamp.tick);
            }
        }
        // The notes stay ghosts until the release adds them (see `on_up`).
        self.set_brush_preview(Rc::new(chart), ghosts.into());
        self.brush_status(placed.len(), skipped, replaced.len(), unsupported);
    }

    /// Tells the note brush's run, its settings and its keys in the status bar: `placed` notes,
    /// `skipped` and `replaced` for the stamps that landed on notes, and whether the Pen's note
    /// type was `unsupported` and became a TAP.
    fn brush_status(&mut self, placed: usize, skipped: usize, replaced: usize, unsupported: bool) {
        let brush = self.brush;
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let (english, japanese_label) = brush.pattern.label();
        let (taper, mirrored) = (brush.taper, brush.mirrored);
        let clash = match (skipped, replaced) {
            (0, 0) => String::new(),
            (0, n) if japanese => format!("・{n}個置換"),
            (0, n) => format!(", {n} replaced"),
            (n, _) if japanese => format!("・{n}個スキップ"),
            (n, _) => format!(", {n} skipped"),
        };
        self.message = if japanese {
            format!(
                "{}{japanese_label}・{}個・ステップ{}・幅{}{}{}{clash} — Space: パターン, [ ]: ステップ, T: 先細り, M: 左右反転, Ctrl+ホイール: 幅",
                if unsupported { "このノーツはブラシ不可、TAPで配置・" } else { "" },
                placed,
                brush.step,
                self.note_width,
                if taper { "・先細り" } else { "" },
                if mirrored { "・左右反転" } else { "" },
            )
        } else {
            format!(
                "{}{english}: {} notes, step {}, width {}{}{}{clash} — Space: pattern, [ ]: step, T: taper, M: mirror, Ctrl+wheel: width",
                if unsupported { "This note type cannot be brushed, placing TAP. " } else { "" },
                placed,
                brush.step,
                self.note_width,
                if taper { ", taper" } else { "" },
                if mirrored { ", mirrored" } else { "" },
            )
        }
        .into();
    }

    /// The erase brush's part of [`Self::paint_brush`]: the short notes of the timeline being
    /// edited between the press and the pointer whose lanes meet the Pen width around the drag
    /// path at their tick are marked, and left out of the chart the release leaves.
    fn paint_erase_brush(&mut self, drag: BrushDrag, before: &Rc<Chart>) {
        let (first, last) = (drag.from.1.min(drag.to.1), drag.from.1.max(drag.to.1));
        #[expect(clippy::cast_precision_loss, reason = "widths are small")]
        let half = self.note_width as f32 * 0.5;
        let erased: Vec<usize> = (before.notes.iter().enumerate())
            .filter(|(_, note)| {
                let short = matches!(
                    note.kind,
                    NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage
                );
                let lane = brush::lane_on_path(self.brush_path(), note.tick.0);
                #[expect(clippy::cast_precision_loss, reason = "lanes are small")]
                let meets =
                    (note.x as f32) < lane + half && lane - half < (note.x + note.width) as f32;
                short
                    && note.timeline == self.timeline
                    && (first..=last).contains(&note.tick.0)
                    && meets
            })
            .map(|(index, _)| index)
            .collect();
        let ghosts: Rc<[(timeline::GhostNote, bool)]> = (erased.iter())
            .map(|&index| {
                let note = &before.notes[index];
                let ghost = timeline::GhostNote {
                    kind: note.kind,
                    direction: chunithm_fumen::model::Direction::None,
                    x: note.x,
                    width: note.width,
                    tick: note.tick.0,
                };
                (ghost, true)
            })
            .collect();
        let mut chart = Chart::clone(before);
        for &index in erased.iter().rev() {
            chart.notes.remove(index);
        }
        self.set_brush_preview(Rc::new(chart), ghosts);
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        self.message = if japanese {
            format!(
                "消去ブラシ: {}個・幅{} — Ctrl+ホイール: 幅",
                erased.len(),
                self.note_width
            )
        } else {
            format!(
                "Erase brush: {} notes, width {} — Ctrl+wheel: width",
                erased.len(),
                self.note_width
            )
        }
        .into();
    }

    /// The points the brush's pointer went through, as fractional lane and snapped tick.
    fn brush_path(&self) -> &[(f32, i32)] {
        match &self.gesture {
            Gesture::Brush(brushing) => &brushing.path,
            _ => &[],
        }
    }

    /// Keeps the chart the brush's release leaves and the ghosts drawn meanwhile.
    fn set_brush_preview(&mut self, chart: Rc<Chart>, ghosts: BrushGhosts) {
        if let Gesture::Brush(brushing) = &mut self.gesture {
            brushing.preview = Some((chart, ghosts));
        }
    }

    /// Keys of the note brush while it drags: Space for the next pattern, `[` and `]` for the
    /// lane step, T for the taper, M for the mirror. Returns whether the key was one.
    fn brush_key(&mut self, keystroke: &Keystroke) -> bool {
        if !matches!(&self.gesture, Gesture::Brush(brushing) if !brushing.drag.erase) {
            return false;
        }
        match keystroke.key.as_str() {
            "space" => self.brush.pattern = self.brush.pattern.next(),
            "[" => self.brush.step = (self.brush.step - 1).max(1),
            "]" => self.brush.step = (self.brush.step + 1).min(brush::MAX_STEP),
            "t" => self.brush.taper = !self.brush.taper,
            "m" => self.brush.mirrored = !self.brush.mirrored,
            _ => return false,
        }
        self.paint_brush();
        true
    }

    /// Runs [`Command::Repeat`]: repeats the measures the selection spans `count` times, linked
    /// when asked; see [`lumina_editing::repeat`].
    fn repeat_selection(&mut self, count: u32, mirrored: bool, linked: bool) {
        let before = Rc::clone(&self.chart);
        let selection = &self.selection;
        let mut made = None;
        // A new link replaces what its measures held, which the other links must not carry over.
        let links: &mut [repeat::Link] = if linked { &mut [] } else { &mut self.links };
        record(&mut self.history, &mut self.chart, links, |chart| {
            if linked {
                made = repeat::link(chart, selection, count, mirrored);
            } else {
                repeat::repeat(chart, selection, count, mirrored);
            }
        });
        if let Some(link) = made {
            let (start, end) = link.range();
            // A link over measures another link covers would fight it; the new one wins.
            self.links
                .retain(|old| old.range().1 <= start || end <= old.range().0);
            self.links.push(link);
        }
        self.selection.follow(&before, &self.chart);
        self.message = format!(
            "Repeated {count} times{}",
            if linked { ", linked" } else { "" }
        )
        .into();
    }

    /// The begins of the `SLIDE`s and `AIR-SLIDE`s that the selected notes belong to, once each.
    fn selected_slides(&self) -> Vec<NotePath> {
        let mut begins: Vec<NotePath> = Vec::new();
        for begin in self
            .selection
            .notes()
            .filter_map(|path| self.slide_begin(path))
        {
            if !begins.contains(&begin) {
                begins.push(begin);
            }
        }
        begins
    }

    /// The begin of the `SLIDE` or `AIR-SLIDE` that the note at `path` belongs to, if any.
    fn slide_begin(&self, path: &NotePath) -> Option<NotePath> {
        (1..=path.0.len())
            .rev()
            .map(|length| NotePath(path.0[..length].to_vec()))
            .find(|prefix| {
                prefix.get(&self.chart.notes).is_some_and(|n| {
                    matches!(n.kind, NoteKind::Slide | NoteKind::AirSlide)
                        && n.long_attribute == LongAttribute::Begin
                })
            })
    }

    /// The stroke of an Alt+drag on the AIR-SLIDE or AIR-CRUSH node `found` hits at row `y`,
    /// which sets its height (port only); Shift held leaves the height unsnapped.
    fn height_stroke(&self, found: Option<&Hit>, y: i32, modifiers: Modifiers) -> Option<Stroke> {
        let Some(Hit::Note(path)) = found.filter(|_| modifiers.alt) else {
            return None;
        };
        let note = path.get(&self.chart.notes)?;
        let grip = Grip::Height {
            from: (y, note.height),
            free: modifiers.shift,
        };
        matches!(note.kind, NoteKind::AirSlide | NoteKind::AirCrush).then(|| Stroke {
            note: path.clone(),
            grip,
        })
    }

    /// The begin of the `SLIDE` or `AIR-SLIDE` that `hit` is on, if any.
    fn slide_hit(&self, hit: Option<&Hit>) -> Option<NotePath> {
        match hit? {
            Hit::Note(path) | Hit::Body(path) | Hit::SideNode(path) | Hit::SideBody(path) => {
                self.slide_begin(path)
            }
            _ => None,
        }
    }

    /// The begin of the `SLIDE` or `AIR-SLIDE` under `position`, a point in the window, unless it
    /// is being re-edited already.
    fn slide_under(&self, position: Point<Pixels>) -> Option<NotePath> {
        if !self.view_bounds.get().contains(&position) {
            return None;
        }
        let path = self.slide_hit(self.hit_at(position, true).as_ref())?;
        let id = path.get(&self.chart.notes)?.id;
        (!self.curved_slides.hidden().contains(&id)).then_some(path)
    }

    /// The `SLIDE` or `AIR-SLIDE` beginning at `path` as a Curved SLIDE: rebuilt from its recipe
    /// when it has one that still matches, else fitted to its notes. `None` when it, or a copy
    /// its recipe links, is being re-edited already.
    fn lift_slide(&self, path: &NotePath) -> Option<CurvedSlide> {
        self.lift_slides(std::slice::from_ref(path)).pop()
    }

    /// The slides beginning at `paths` as Curved SLIDEs, as [`Self::lift_slide`] lifts each,
    /// leaving out any whose notes another one (or the editor) holds already.
    fn lift_slides(&self, paths: &[NotePath]) -> Vec<CurvedSlide> {
        let mut taken = self.curved_slides.hidden();
        let mut lifted = Vec::new();
        for note in paths.iter().filter_map(|path| path.get(&self.chart.notes)) {
            let Some(slide) = self
                .recipes
                .lift(&self.chart.notes, note.id)
                .or_else(|| CurvedSlide::from_note(note))
            else {
                continue;
            };
            if slide.replaced().all(|id| !taken.contains(&id)) {
                taken.extend(slide.replaced());
                lifted.push(slide);
            }
        }
        lifted
    }

    /// Builds a `SLIDE` or `AIR-SLIDE` root `Note` from sampled Bézier points.
    fn build_slide_note(
        points: &[SampledPoint],
        kind: NoteKind,
        end_attribute: LongAttribute,
        timeline: i32,
        ex_attribute: chunithm_fumen::model::ExAttribute,
        end_attachments: Vec<Note>,
    ) -> Option<Note> {
        let [first, rest @ .., last] = points else {
            return None;
        };
        let make = |point: &SampledPoint, long_attribute| {
            let mut n = Note::new(kind, long_attribute, Tick(point.tick), point.x, point.width);
            n.height = point.height;
            n.timeline = timeline;
            n
        };
        let mut begin = make(first, LongAttribute::Begin);
        begin.ex_attribute = ex_attribute;
        begin.children.extend(rest.iter().map(|point| {
            make(
                point,
                if point.step {
                    LongAttribute::Step
                } else {
                    LongAttribute::Control
                },
            )
        }));
        let mut end = make(last, end_attribute);
        end.children = end_attachments;
        begin.children.push(end);
        Some(begin)
    }

    /// Turns every Curved SLIDE into a SLIDE (or AIR-SLIDE) in one undo step and drops them
    /// (`FUN_1400a0a20`). Lifted notes and their copies are updated in place, keeping their ids,
    /// timeline, EX attribute and any AIR notes attached to the end; a copy removed is deleted.
    /// Each committed slide's recipe is kept to lift it again exactly.
    fn commit_curved_slides(&mut self) {
        self.refresh_curved_slides();
        let slides = self.curved_slides.take();
        let default_timeline = self.timeline;
        let mut placed = Vec::with_capacity(slides.len());
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                for (index, slide) in slides.iter().enumerate() {
                    let Some((primary, timeline, ex_attribute)) = Self::place_slide(
                        chart,
                        slide.replacing,
                        slide.elements(),
                        (slide.kind, slide.end_attribute),
                        default_timeline,
                        chunithm_fumen::model::ExAttribute::None,
                    ) else {
                        continue;
                    };
                    let attributes = (NoteKind::Slide, slide.end_attribute);
                    let copies: Vec<Option<ObjectId>> = (slide
                        .copies
                        .iter()
                        .zip(slide.copy_elements()))
                    .map(|(copy, points)| {
                        Self::place_slide(chart, copy.replacing, points, attributes, timeline, ex_attribute)
                            .map(|(id, ..)| id)
                    })
                    .collect();
                    for &id in &slide.discarded {
                        if let Some(path) = curved_slide::find_path(&chart.notes, id) {
                            commands::erase(chart, &path);
                        }
                    }
                    placed.push((index, primary, copies));
                }
            },
        );
        for (index, primary, copies) in placed {
            self.recipes.record(&slides[index], primary, &copies);
        }
    }

    /// Puts the slide made of `points` with `(kind, end_attribute)` into `chart`, in place of the note
    /// `id` if it is still there (keeping its id, timeline, EX attribute and the notes attached
    /// to its end), else as a new note on `timeline` with `ex_attribute`.
    ///
    /// Returns the note's id, timeline and EX attribute, or `None` for fewer than two points.
    fn place_slide(
        chart: &mut Chart,
        id: Option<ObjectId>,
        points: &[SampledPoint],
        (kind, end_attribute): (NoteKind, LongAttribute),
        timeline: i32,
        ex_attribute: chunithm_fumen::model::ExAttribute,
    ) -> Option<(ObjectId, i32, chunithm_fumen::model::ExAttribute)> {
        if points.len() < 2 {
            return None;
        }
        if let Some(path) = id.and_then(|id| curved_slide::find_path(&chart.notes, id))
            && let Some(existing) = path.get_mut(&mut chart.notes)
        {
            let (timeline, ex_attribute) = (existing.timeline, existing.ex_attribute);
            let end_attachments = existing
                .children
                .last_mut()
                .map(|end| std::mem::take(&mut end.children))
                .unwrap_or_default();
            let mut rebuilt =
                Self::build_slide_note(points, kind, end_attribute, timeline, ex_attribute, end_attachments)?;
            rebuilt.id = existing.id;
            *existing = rebuilt;
            return Some((existing.id, timeline, ex_attribute));
        }
        let note = Self::build_slide_note(points, kind, end_attribute, timeline, ex_attribute, Vec::new())?;
        let id = note.id;
        chart.notes.push(note);
        Some((id, timeline, ex_attribute))
    }

    /// Builds the points of the Curved SLIDEs that changed.
    fn refresh_curved_slides(&mut self) {
        self.curved_slides.refresh(self.snap);
    }

    /// Moves the dragged handle of a Curved SLIDE to the pointer, less where in the handle it
    /// was pressed (`FUN_1400a0c60`).
    ///
    /// An anchor snaps to the begin or end of a nearby slide unless `Alt` is held; a `Ctrl` drag
    /// of a begin or end anchor moves or stretches every active slide together.
    fn drag_curved_slide(
        &mut self,
        index: usize,
        handle: Handle,
        offset: (i32, i32),
        position: Point<Pixels>,
        modifiers: Modifiers,
    ) {
        let layout = self.layout();
        let (x, y) = self.view_pixel(position);
        let (x, y) = (x - offset.0, y - offset.1);
        let raw_tick = layout.tick_at(y);
        let tick = self.chart.events.snap_tick(Tick(raw_tick), self.snap).0;
        #[expect(clippy::cast_precision_loss, reason = "pixels and ticks fit in f32")]
        let mut pointer = Pointer {
            lane: layout.lane_at(x),
            raw_lane: layout.raw_lane_at(x),
            tick,
            raw_tick: raw_tick as f32,
            alternate: modifiers.alt,
            shift: modifiers.shift,
            aspect: (layout.lanes.1 - layout.lanes.0) as f32 / FIELD_LANES as f32
                * layout.span as f32
                / layout.height as f32,
        };
        if matches!(handle, Handle::Anchor(_))
            && !modifiers.alt
            && let Some((lane, tick)) = self.anchor_snap(index, &layout, &pointer)
        {
            (pointer.lane, pointer.raw_lane, pointer.tick) = (lane, lane, tick);
        }
        if let Gesture::Curved(drag) = &self.gesture
            && let Some(group) = &drag.group
        {
            let slides = Self::transform_group(group, index, handle, &pointer);
            self.curved_slides.take();
            for slide in slides {
                self.curved_slides.push(slide);
            }
        } else if let Some(slide) = self.curved_slides.get_mut(index) {
            slide.drag(handle, pointer);
        }
    }

    /// `group` with slide `index`'s begin anchor moved to the pointer `p`, taking the others
    /// along, or its end anchor there, stretching them all from its begin.
    #[expect(clippy::cast_precision_loss, reason = "ticks and lanes fit in f32")]
    fn transform_group(
        group: &[CurvedSlide],
        index: usize,
        handle: Handle,
        p: &Pointer,
    ) -> Vec<CurvedSlide> {
        let mut slides = group.to_vec();
        let Some(origin) = group.get(index) else {
            return slides;
        };
        let (first, last) = (
            &origin.anchors[0],
            &origin.anchors[origin.anchors.len() - 1],
        );
        if handle == Handle::Anchor(0) {
            let delta_x = (p.lane.ceil() as i32).clamp(0, FIELD_LANES - first.width) - first.x;
            for slide in &mut slides {
                slide.shift(p.tick - first.tick, delta_x);
            }
        } else if last.tick != first.tick
            && (p.tick - first.tick).signum() == (last.tick - first.tick).signum()
        {
            let sy = (p.tick - first.tick) as f32 / (last.tick - first.tick) as f32;
            let (begin, end) = (first.center().0, last.center().0);
            let x = ((p.raw_lane + 0.5) as i32).clamp(0, FIELD_LANES - last.width);
            let center = x as f32 + last.width as f32 * 0.5;
            let sx = if (end - begin).abs() < 1.0 {
                1.0
            } else {
                (center - begin) / (end - begin)
            };
            for slide in &mut slides {
                slide.scale((first.tick, begin), (sx, sy));
            }
        }
        slides
    }

    /// The `(lane, tick)` of the begin or end of a slide within `SNAP_PIXELS` of the pointer `p`
    /// dragging an anchor of Curved SLIDE `index`, in the chart or among the other active ones.
    #[expect(
        clippy::cast_precision_loss,
        reason = "lanes, ticks and pixels fit in f32"
    )]
    fn anchor_snap(&self, index: usize, layout: &Layout, p: &Pointer) -> Option<(f32, i32)> {
        let hidden = self.curved_slides.hidden();
        let lane_px = (layout.lanes.1 - layout.lanes.0) as f32 / FIELD_LANES as f32;
        let tick_px = layout.height as f32 / layout.span as f32;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "snap pixel margin converted to tick window"
        )]
        let tick_pad = if tick_px > 0.0 {
            (SNAP_PIXELS / tick_px).ceil() as i32 + 1
        } else {
            layout.span
        };
        #[expect(clippy::cast_possible_truncation, reason = "pointer tick fits in i32")]
        let center_tick = p.raw_tick.round() as i32;
        let nearby = self.note_index().query(
            center_tick.saturating_sub(tick_pad),
            center_tick.saturating_add(tick_pad),
        );
        let mut ends = Vec::new();
        for nearby_index in nearby {
            slide_ends(
                std::slice::from_ref(&self.chart.notes[nearby_index]),
                &hidden,
                &mut ends,
            );
        }
        for (_, slide) in self
            .curved_slides
            .slides()
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != index)
        {
            ends.extend(
                [slide.anchors[0].x, slide.anchors[slide.anchors.len() - 1].x]
                    .into_iter()
                    .zip([slide.begin_tick(), slide.end_tick()]),
            );
        }
        ends.into_iter()
            .map(|(x, tick)| {
                (
                    (p.raw_lane - x as f32).abs() * lane_px,
                    (p.raw_tick - tick as f32).abs() * tick_px,
                    x,
                    tick,
                )
            })
            .filter(|&(delta_x, delta_y, ..)| delta_x <= SNAP_PIXELS && delta_y <= SNAP_PIXELS)
            .min_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)))
            .map(|(.., x, tick)| (x as f32, tick))
    }

    /// How a press of the Pen tool at view row `y` on `hit` holds a reference image
    /// (`FUN_1400ab680`, `FUN_1400ab520`), or `None` when `hit` is not on one.
    fn grab_image(&self, hit: &Hit, y: i32) -> Option<ImageDrag> {
        let (index, end) = match *hit {
            Hit::ImageBody(index) => (index, None),
            Hit::ImageEdge(index, end) => (index, Some(end)),
            _ => return None,
        };
        let image = self.chart.events.reference_images.get(index)?;
        let layout = self.layout();
        let edge = if end == Some(ImageEnd::Top) {
            image.tick.0 + image.parameter
        } else {
            image.tick.0
        };
        Some(ImageDrag {
            index,
            end,
            offset: y - layout.y(edge),
        })
    }

    /// Moves or resizes the reference image held by the Pen tool (`FUN_1400ab6a0`,
    /// `FUN_1400ab540`).
    fn drag_image(&mut self, drag: ImageDrag, position: Point<Pixels>) {
        let (_, y) = self.view_pixel(position);
        let tick = self
            .chart
            .events
            .snap_tick(Tick(self.layout().tick_at(y - drag.offset)), self.snap);
        let chart = Rc::make_mut(&mut self.chart);
        match drag.end {
            None => events::move_reference_image(chart, drag.index, tick),
            Some(end) => {
                events::resize_reference_image(chart, drag.index, tick, end == ImageEnd::Top);
            }
        }
        self.bump_chart();
    }

    /// Switches the note under a double click of the Pen tool to its other form
    /// (`FUN_1400ac090`, `FUN_1400ac1f0`); `false` if NoteDblClk does not apply.
    ///
    /// A double-clicked event label opens its dialog instead, see [`Self::open_event_dialog`].
    fn switch_note(&mut self, found: Option<&Hit>) -> bool {
        let Some(Hit::Note(note)) = found else {
            return false;
        };
        let snap = self.snap;
        let switched = commands::switch(Rc::make_mut(&mut self.chart), note, snap);
        if switched {
            self.bump_chart();
        }
        switched
    }

    /// Opens the dialog of the event `object` with its values (`FUN_1400ac1f0`); Confirm sets
    /// the event at its own tick, timeline or bar.
    fn open_event_dialog(&mut self, object: &Object, window: &mut Window, context: &mut Context<Self>) {
        use value_dialog::{Kind, Target};
        // The dialogs are modal: a click that lands while one is open does not open another.
        if self.dialog.is_some() || self.bpm_dialog.is_some() {
            return;
        }
        let list = &self.chart.events;
        let at = |tick| Target {
            tick,
            timeline: self.timeline,
            duration: 0,
        };
        let (kind, target, value) = match *object {
            Object::Bpm(index) => {
                let Some(event) = list.bpm_changes.get(index) else {
                    return;
                };
                (Kind::Bpm, at(event.tick), event.bpm)
            }
            Object::ScrollSpeed(index) => {
                let Some(event) = list.scroll_speeds.get(index) else {
                    return;
                };
                (
                    Kind::ScrollSpeed,
                    Target {
                        tick: event.tick,
                        timeline: event.timeline,
                        duration: 0,
                    },
                    event.speed,
                )
            }
            Object::NoteSpeed(index) => {
                let Some(event) = list.note_speeds.get(index) else {
                    return;
                };
                (
                    Kind::NoteSpeed,
                    Target {
                        tick: event.tick,
                        timeline: self.timeline,
                        duration: event.duration,
                    },
                    event.speed,
                )
            }
            Object::TimeSignature(index) => {
                let event = list.time_signatures.get(index).copied();
                if event.is_some() {
                    self.open_fraction_dialog(snap_dialog::Kind::TimeSignature, event, window, context);
                }
                return;
            }
            Object::Note(_) => return,
        };
        self.open_value_dialog_on(kind, target, value, window, context);
    }

    /// Whether `found` is the body of an AIR-CRUSH.
    fn on_air_crush(&self, found: Option<&Hit>) -> bool {
        let Some(Hit::Body(begin)) = found else {
            return false;
        };
        begin
            .get(&self.chart.notes)
            .is_some_and(|note| note.kind == NoteKind::AirCrush)
    }

    /// How a press of the Pen tool at the view pixel `(x, y)` holds the note under it: by an
    /// edge or the body (ResizeNote, MoveNote) or by its side-view marker (MoveNoteSideView).
    fn grip(&self, found: Option<&Hit>, x: i32, y: i32) -> Option<(NotePath, Grip)> {
        let layout = self.layout();
        match found {
            Some(Hit::SideNode(note)) => Some((
                note.clone(),
                pen::side_hold(&self.chart, &layout, note, x, y)?,
            )),
            _ => pen::grip(&self.chart, &layout, found, x, y),
        }
    }

    /// Monotonic version counter of `self.chart`, bumped on every mutation, undo/redo, or load.
    pub(super) fn chart_version(&self) -> u64 {
        self.history.generation().wrapping_add(self.chart_mut_generation)
    }

    /// Opens the transaction of a press from `before`, the chart as the press found it.
    pub(super) fn press_from(&mut self, before: Rc<Chart>) {
        self.press = Some(Press {
            before,
            generation: self.history.generation(),
        });
    }

    /// Takes the chart from before the press, or `None` when the history has moved on since.
    /// A release the window never sees (GPUI drops it over an occluding element) leaves the
    /// snapshot behind; restoring or committing it then would undo a later step, such as traced
    /// AIR art placed before Play cancels the drag.
    fn take_pressed(&mut self) -> Option<Rc<Chart>> {
        let press = self.press.take()?;
        (self.history.generation() == press.generation).then_some(press.before)
    }

    /// Marks `self.chart` as directly mutated outside [`History`] (e.g. during live drags).
    fn bump_chart(&mut self) {
        self.chart_mut_generation = self.chart_mut_generation.wrapping_add(1);
    }

    /// Returns the cached spatial [`timeline::NoteIndex`] for `self.chart`, rebuilding it only
    /// when [`Self::chart_version`] has advanced.
    fn note_index(&self) -> Rc<timeline::NoteIndex> {
        let version = self.chart_version();
        let mut cache = self.note_index_cache.borrow_mut();
        if cache.0 != version {
            cache.1 = Rc::new(timeline::NoteIndex::build(&self.chart.notes));
            cache.0 = version;
        }
        Rc::clone(&cache.1)
    }

    /// What is under `position` (`FUN_14000db10`); `skip_frame` looks through the selection frame.
    fn hit_at(&self, position: Point<Pixels>, skip_frame: bool) -> Option<Hit> {
        let layout = self.layout();
        let (x, y) = self.view_pixel(position);
        let scene = hit::Scene {
            chart: &self.chart,
            layout: &layout,
            selection: &self.selection,
            timeline: self.timeline,
            group: self.note_type.hit_group(),
            skip_frame,
            curved_slides: self.curved_slides.slides(),
        };
        let filter = self.note_filter;
        let index = self.note_index();
        hit::hit_indexed(&scene, Some(&index), &|kind| filter.shows(kind), x, y)
    }

    /// The left lane and width a TAP, ExTAP, FLICK or DAMAGE of the Pen takes at `tick` on the
    /// body of the `SLIDE` that `found` hits, so the note follows the slide.
    fn slide_span_under(&self, found: Option<&Hit>, tick: i32) -> Option<(f32, i32)> {
        if !matches!(
            self.note_type,
            NoteType::Tap | NoteType::ExTap | NoteType::Flick | NoteType::Damage
        ) {
            return None;
        }
        let Some(Hit::Body(path)) = found else {
            return None;
        };
        let note = self.slide_begin(path)?.get(&self.chart.notes)?;
        if note.kind != NoteKind::Slide {
            return None;
        }
        let (left, width) = curved_slide::slide_span_at(note, tick)?;
        let width = (width.round() as i32).clamp(1, FIELD_LANES);
        Some((left.round(), width))
    }

    /// Creates the note of the Pen tool under the view pixel `at` (`FUN_1400a5da0`), or the
    /// point a click on the body of a long note of the chosen type adds (`FUN_1400a66b0`).
    ///
    /// `point` asks for the point and tells whether Shift is held, which makes a control point
    /// a curve control point.
    ///
    /// Returns the drag that follows, which moves the new note, or its end if it is a long note.
    fn insert_note(
        &mut self,
        found: Option<&Hit>,
        at: (i32, i32),
        point: Option<bool>,
    ) -> Option<Stroke> {
        let layout = self.layout();
        let (pen, lane, tick) = self.pen_target(found, at);
        let chart = Rc::make_mut(&mut self.chart);
        let placed = match (point, found) {
            (Some(curve), Some(Hit::Body(begin))) => {
                pen::add_point(chart, &pen, begin, curve, lane, tick)
            }
            (_, Some(Hit::SideBody(begin))) => pen::add_side_point(chart, &pen, begin, tick),
            _ => pen::place(chart, &pen, found, lane, tick),
        };
        if placed.is_some() {
            self.bump_chart();
            self.placed_by_press = true;
        }
        placed.and_then(|note| {
            let grip = match found {
                Some(Hit::SideBody(_)) => Grip::SIDE_POINT,
                _ => pen::hold(&self.chart, &layout, &note, at.0, at.1)?,
            };
            Some(Stroke { note, grip })
        })
    }

    /// The Pen, lane and snapped tick a Pen click at view pixel `at` over `found` creates its
    /// note with; a TAP, ExTAP, FLICK or DAMAGE on a SLIDE takes the slide's lanes.
    fn pen_target(&self, found: Option<&Hit>, at: (i32, i32)) -> (Pen, f32, i32) {
        let layout = self.layout();
        let tick = self
            .chart
            .events
            .snap_tick(Tick(layout.tick_at(at.1)), self.snap)
            .0;
        let mut pen = Pen {
            note_type: self.note_type,
            width: self.note_width,
            snap: self.snap,
            timeline: self.timeline,
        };
        let mut lane = layout.lane_at(at.0);
        if let Some((left, width)) = self.slide_span_under(found, tick) {
            pen.width = width;
            #[expect(clippy::cast_precision_loss, reason = "widths are small")]
            let half = width as f32 * 0.5;
            lane = left + half;
        }
        (pen, lane, tick)
    }

    /// Moves, resizes or turns the note held by the Pen tool (`FUN_1400a5770`, `FUN_1400a6b70`).
    ///
    /// Returns `true` if the chart actually changed (skipping redundant repaints when the pointer
    /// stays on the same snapped lane and tick). The selection names notes by where they are, so
    /// it is dropped when the dragged point of a long note passes another one.
    fn drag_note(&mut self, position: Point<Pixels>) -> bool {
        let layout = self.layout();
        let (x, y) = self.view_pixel(position);
        let Gesture::Note(stroke) = &mut self.gesture else {
            return false;
        };
        let Some(dragged) = pen::drag(
            Rc::make_mut(&mut self.chart),
            &layout,
            &stroke.note,
            stroke.grip,
            self.snap,
            self.unlink_begins,
            x,
            y,
        ) else {
            return false;
        };
        if let Some(width) = dragged.width {
            self.note_width = width;
        }
        if dragged.path != stroke.note {
            self.selection.clear();
            stroke.note = dragged.path;
        }
        self.bump_chart();
        true
    }

    /// Starts dragging the selection from lane and unsnapped tick `start` (`FUN_1400a7e90`).
    ///
    /// The limits come from the lanes the selected notes cover, each on its own
    /// (`FUN_140010320`); events cover none.
    fn begin_carry(&self, start: (f32, i32)) -> Carry {
        let spans = self
            .selection
            .notes()
            .filter_map(|path| path.get(&self.chart.notes))
            .map(|note| {
                if note.kind == NoteKind::Click {
                    (0, FIELD_LANES)
                } else {
                    (note.x, note.x + note.width)
                }
            });
        let (left, right) = spans
            .reduce(|(l, r), (left, right)| (l.min(left), r.max(right)))
            .unwrap_or((0, 0));
        let (min, max) = if self.chart.metadata.extended_field {
            (-FIELD_LANES, 2 * FIELD_LANES)
        } else {
            (0, FIELD_LANES)
        };
        Carry {
            start,
            lanes: ((min - left) as f32, (max - right) as f32),
            first: self.selection.min_tick(&self.chart).unwrap_or(0),
            by: (0, 0),
        }
    }

    /// Selects every note (root and descendants) in `range` so its resize grabbers appear at once.
    fn select_note_range(&mut self, range: std::ops::Range<usize>) {
        self.selection.clear();
        for nearby_index in range {
            if let Some(note) = self.chart.notes.get(nearby_index) {
                select_tree(note, &NotePath::root(nearby_index), &mut self.selection);
            }
        }
    }

    /// Starts scaling the selection with one of the frame's eight grabbers, or `None` when the
    /// dragged axis has zero span.
    fn begin_stretch(&self, handle: FrameHandle) -> Option<Stretch> {
        let tick_span = (
            self.selection.min_tick(&self.chart)?,
            self.selection.max_tick(&self.chart)?,
        );
        let lane_span = self
            .selection
            .notes()
            .filter_map(|path| path.get(&self.chart.notes))
            .filter(|note| note.kind != NoteKind::Click)
            .fold(None, |accumulated: Option<(i32, i32)>, note| {
                let (l, r) = (note.x, note.x + note.width);
                Some(match accumulated {
                    Some((al, ar)) => (al.min(l), ar.max(r)),
                    None => (l, r),
                })
            });
        let can_y = handle.has_y() && tick_span.1 > tick_span.0;
        let can_x = handle.has_x() && lane_span.is_some_and(|(l, r)| r > l);
        if !can_x && !can_y {
            return None;
        }
        let field_lanes = if self.chart.metadata.extended_field {
            (-FIELD_LANES, 2 * FIELD_LANES)
        } else {
            (0, FIELD_LANES)
        };
        Some(Stretch {
            base_chart: Rc::clone(&self.chart),
            base_selection: self.selection.clone(),
            tick_span,
            lane_span,
            field_lanes,
            handle,
            scale_x: 1.0,
            scale_y: 1.0,
        })
    }

    /// Updates a live selection-frame resize drag to `position`, updating the chart and 3D preview.
    fn drag_stretch(&mut self, position: Point<Pixels>, shift: bool, alternate: bool) -> bool {
        let layout = self.layout();
        let (x, y) = self.view_pixel(position);
        let raw_lane = layout.raw_lane_at(x);
        let raw_tick = layout.tick_at(y);
        let snapped_tick = if self.selection_snaps() {
            self.chart.events.snap_tick(Tick(raw_tick), self.snap).0
        } else {
            raw_tick
        };
        let Gesture::Stretch(stretch) = &mut self.gesture else {
            return false;
        };
        if !stretch.update(raw_lane, raw_tick, snapped_tick, shift, alternate) {
            return false;
        }
        if let Gesture::Stretch(stretch) = &self.gesture {
            let mut chart = (*stretch.base_chart).clone();
            let kept =
                commands::scale_selection_2d(&mut chart, &stretch.base_selection, stretch.parameters());
            let aspect_hint = if stretch.handle.has_x() && stretch.handle.has_y() {
                "Shift: aspect, "
            } else {
                ""
            };
            let message = format!(
                "Scale: {}% × {}% ({aspect_hint}Alt: smooth)",
                (stretch.scale_x * 100.0).round() as i32,
                (stretch.scale_y * 100.0).round() as i32,
            );
            self.chart = Rc::new(chart);
            self.selection = kept;
            self.message = message.into();
            self.bump_chart();
        }
        true
    }

    /// Left button released: ends the gesture in progress.
    ///
    /// Returns the event label pressed and released without a drag, whose dialog the caller
    /// opens.
    fn on_up(&mut self, position: Point<Pixels>, context: &mut Context<Self>) -> Option<Object> {
        // `FUN_1400b0b20`.
        if let Some(stroke) = self.panes.stroke.take() {
            self.place_freehand(&stroke);
        }
        let was_dragging_layout = self.panes.dragging_layout();
        self.panes.finish();
        if was_dragging_layout {
            context.notify();
        }
        self.edge_scroll = None;
        let after = match mem::take(&mut self.gesture) {
            // A Pen press on a note that never left the slop is a click: it adds to the note now.
            Gesture::Pending { insert, .. } => {
                self.insert_note(Some(&insert.hit), insert.at, insert.point);
                None
            }
            Gesture::Brush(brushing) => {
                if let Some((chart, _)) = brushing.preview {
                    self.chart = chart;
                }
                None
            }
            Gesture::Stretch(_) => {
                self.message = i18n::string(READY).into();
                None
            }
            gesture => Some(gesture),
        };
        // The edits of the press and the drag become one undo step; those of the release below
        // each make their own.
        if let Some(before) = self.take_pressed() {
            if !self.links.is_empty() {
                repeat::sync(&mut self.links, Rc::make_mut(&mut self.chart));
            }
            self.history.commit(&before, &self.chart);
            context.notify();
        }
        match after? {
            Gesture::Carry(carry) => self.finish_carry(carry, context),
            Gesture::Marquee(marquee) => self.finish_marquee(marquee, position, context),
            Gesture::EraseEvent(object) => self.erase_event(&object, position, context),
            Gesture::EraseImage(index) => self.erase_image(index, position, context),
            Gesture::Event {
                object,
                click: Some(_),
            } => return Some(object),
            _ => {}
        }
        None
    }

    /// Removes the reference image the Eraser was pressed on if it is released there too
    /// (`FUN_1400ab7d0`), without an undo step, as Margrete does.
    fn erase_image(&mut self, pressed: usize, position: Point<Pixels>, context: &mut Context<Self>) {
        if self.hit_at(position, false) == Some(Hit::ImageBody(pressed)) {
            events::delete_reference_image(Rc::make_mut(&mut self.chart), pressed);
            self.bump_chart();
            self.hot_image = None;
            context.notify();
        }
    }

    /// Deletes the event label the Eraser was pressed on if it is released there too
    /// (`FUN_1400ab0b0`).
    fn erase_event(&mut self, pressed: &Object, position: Point<Pixels>, context: &mut Context<Self>) {
        if self
            .hit_at(position, false)
            .as_ref()
            .and_then(Hit::object)
            .as_ref()
            != Some(pressed)
        {
            return;
        }
        self.selection.clear();
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                commands::delete(chart, &iter::once(pressed.clone()).collect());
            },
        );
        context.notify();
    }

    /// Moves the selection to where it was dragged (`FUN_1400a80b0`).
    ///
    /// Margrete beeps when the move would break a long note; the port only leaves the chart alone.
    fn finish_carry(&mut self, carry: Carry, context: &mut Context<Self>) {
        let selection = self.selection.clone();
        let mut moved = None;
        record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                moved = commands::move_selection(chart, &selection, carry.by.0, carry.by.1);
            },
        );
        if let Some(moved) = moved {
            self.selection = moved;
        }
        context.notify();
    }

    /// Follows the pointer at `position` over the notes and the reference images of the active
    /// view; `true` if what is under it changed.
    fn hover_view(&mut self, position: Point<Pixels>) -> bool {
        let inside = self.in_active_view(position);
        let found = self.hit_at(position, false);
        let hot = match found {
            Some(Hit::ImageBody(index)) => Some((index, None)),
            Some(Hit::ImageEdge(index, end)) => Some((index, Some(end))),
            _ => None,
        }
        .filter(|_| inside && matches!(self.tool, Tool::Pen | Tool::Eraser));
        let note = match found {
            Some(Hit::Note(path) | Hit::Body(path) | Hit::SideNode(path) | Hit::SideBody(path)) => {
                Some(path)
            }
            _ => None,
        }
        .filter(|_| inside && self.panes.is_visible(panes::PaneKind::FrontView));
        let changed = hot != self.hot_image || note != self.hover_note;
        self.hover_note = note;
        self.hot_image = hot;
        changed
    }

    /// Cursor of the active view with the pointer at `position` and `modifiers` held
    /// (`FUN_1400e39b0`).
    ///
    /// During a drag it is the cursor of the action holding it; a drag whose action has none
    /// keeps the cursor it began with. Otherwise the mouse actions are asked in the order a
    /// press asks them, and the first that would take the press and has a cursor of its own
    /// gives it; with none, the Select, Eraser and Attribute tools show their own cursors and the
    /// Pen the arrow. MoveEvent's up-down arrow over an event label is left out, because that drag
    /// is not ported. Playing is handled where the view is drawn.
    fn hover_cursor(&self, position: Point<Pixels>, modifiers: Modifiers) -> ViewCursor {
        let notes = &self.chart.notes;
        match &self.gesture {
            Gesture::Note(stroke) => {
                return match stroke.grip {
                    Grip::Left | Grip::Right => ViewCursor::SizeWe,
                    Grip::Body(_) | Grip::Air(_) => stroke
                        .note
                        .get(notes)
                        .map_or(ViewCursor::Arrow, pen::move_cursor),
                    Grip::Side(_) => stroke
                        .note
                        .get(notes)
                        .map_or(ViewCursor::Arrow, pen::side_cursor),
                    Grip::Interval | Grip::Height { .. } => ViewCursor::SizeNs,
                };
            }
            Gesture::Carry(_) => return ViewCursor::SizeAll,
            Gesture::Stretch(stretch) => return frame_handle_cursor(stretch.handle),
            Gesture::Event { .. } => return ViewCursor::SizeNs,
            Gesture::Image(drag) => {
                return if drag.end.is_some() {
                    ViewCursor::SizeNs
                } else {
                    ViewCursor::SizeAll
                };
            }
            Gesture::Marquee(_) | Gesture::Curved(_) => return self.hover,
            _ => {}
        }
        let (x, y) = self.view_pixel(position);
        if self.preset_placer.is_some() {
            return ViewCursor::Arrow;
        }
        let attribute = self.tool == Tool::Attribute;
        let found = self.hit_at(position, modifiers.control || attribute);
        if found.as_ref().and_then(Hit::object).is_some() && modifiers.control && !attribute {
            return ViewCursor::SelectAdd;
        }
        if matches!(found, Some(Hit::Frame)) {
            return ViewCursor::SizeAll;
        }
        if self.tool == Tool::Pen {
            if modifiers.shift && self.on_air_crush(found.as_ref()) {
                return ViewCursor::SizeNs;
            }
            let layout = self.layout();
            let in_field = (layout.field.0..=layout.field.1).contains(&x);
            let inserts = pen::applies(self.note_type, &self.chart, found.as_ref(), in_field);
            match found.as_ref() {
                Some(Hit::Note(path)) if inserts => {
                    return path.get(notes).map_or(ViewCursor::Arrow, pen::move_cursor);
                }
                Some(hit @ Hit::Note(path)) => {
                    return match pen::grip(&self.chart, &layout, Some(hit), x, y) {
                        Some((_, Grip::Left | Grip::Right)) => ViewCursor::SizeWe,
                        _ => path.get(notes).map_or(ViewCursor::Arrow, pen::move_cursor),
                    };
                }
                Some(Hit::SideNode(path)) => {
                    return path.get(notes).map_or(ViewCursor::Arrow, pen::side_cursor);
                }
                Some(Hit::Event(_) | Hit::ImageEdge(..)) => return ViewCursor::SizeNs,
                Some(Hit::ImageBody(_)) => return ViewCursor::SizeAll,
                _ => {}
            }
        }
        // The Select tool takes event labels too (see `on_view_down`).
        if self.tool == Tool::Select && matches!(found, Some(Hit::Event(_))) {
            return ViewCursor::SizeNs;
        }
        if let Some(handle) = found.as_ref().and_then(Hit::frame_handle)
            && matches!(self.tool, Tool::Pen | Tool::Select)
        {
            return frame_handle_cursor(handle);
        }
        match self.tool {
            Tool::Pen => ViewCursor::Arrow,
            Tool::Select => ViewCursor::Select,
            Tool::Eraser => ViewCursor::Eraser,
            Tool::Attribute => ViewCursor::Attribute,
        }
    }

    /// Whether any mouse drag is currently active.
    fn any_drag_active(&self) -> bool {
        !matches!(self.gesture, Gesture::Idle)
            || self.press.is_some()
            || self.panes.front_drag.is_some()
            || self.panes.wave_drag.is_some()
            || self.panes.dragging_layout()
    }

    /// Feeds every move made with the left button held to [`Self::on_drag`], wherever the
    /// pointer is: an element's own move listener hears only moves over it, so a floating pane
    /// dragged by its header, which occludes the window under it, would hide the moves that
    /// carry it.
    fn render_drag_tracker(context: &Context<Self>) -> impl IntoElement {
        let shell = context.entity().downgrade();
        gpui::canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                let shell = shell.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, context| {
                    if phase == DispatchPhase::Bubble
                        && event.pressed_button == Some(MouseButton::Left)
                    {
                        shell
                            .update(context, |shell, context| shell.on_drag(event, window, context))
                            .ok();
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }

    /// The pointer moved over the window: drives the held gesture, or with no button held
    /// queues the hover update of the next frame.
    fn on_drag(&mut self, event: &MouseMoveEvent, window: &mut Window, context: &mut Context<Self>) {
        self.pointer_at = event.position;
        self.hover_modifiers = event.modifiers;
        if event.pressed_button != Some(MouseButton::Left) {
            // The button was released where the window could not see it.
            if self.finish_bar() {
                context.notify();
            }
            if self.any_drag_active() {
                self.on_up(event.position, context);
            }
            self.queue_hover(window, context);
            return;
        }
        if !self.leave_pending_insert(event.position) {
            return;
        }
        let position = event.position;
        let changed = self.drag_bar(position)
            || self.panes.drag(position)
            || self.drag_panes(position, event.modifiers.shift)
            || self.drag_brush(position)
            || match &self.gesture {
                &Gesture::Volume { from, level } => {
                    self.drag_volume((from, level), position);
                    true
                }
                &Gesture::Speed { from, speed } => {
                    self.drag_speed((from, speed), position, context);
                    true
                }
                &Gesture::Carry(carry) => {
                    let next = self.carry_to(carry, position);
                    let moved = next.by != carry.by;
                    self.gesture = Gesture::Carry(next);
                    moved
                }
                Gesture::Stretch(_) => {
                    self.drag_stretch(position, event.modifiers.shift, event.modifiers.alt)
                }
                Gesture::Note(_) => self.drag_note(position),
                Gesture::Event { .. } => self.drag_event(position),
                &Gesture::Image(drag) => {
                    self.drag_image(drag, position);
                    true
                }
                Gesture::Curved(drag) => {
                    let (index, handle, offset) = (drag.index, drag.handle, drag.offset);
                    self.drag_curved_slide(index, handle, offset, position, event.modifiers);
                    self.bump_chart();
                    true
                }
                &Gesture::Marquee(marquee) => {
                    let end = self.pointer(position);
                    #[expect(
                        clippy::float_cmp,
                        reason = "exact change detection on pointer position"
                    )]
                    let moved = end.0 != marquee.end.0 || end.1 != marquee.end.1;
                    self.gesture = Gesture::Marquee(Marquee { end, ..marquee });
                    moved
                }
                Gesture::Idle
                | Gesture::Held
                | Gesture::Pending { .. }
                | Gesture::Brush(_)
                | Gesture::EraseEvent(_)
                | Gesture::EraseImage(_) => false,
            };
        if changed {
            context.notify();
        }
        // Only a note drag can change the cursor while it goes on.
        if matches!(self.gesture, Gesture::Note(_)) {
            self.update_hover(position, event.modifiers, context);
        }
    }

    /// Runs the hover update once at the next frame, with the latest pointer position.
    ///
    /// Pointer moves arrive far more often than frames on high-polling mice; folding them into
    /// one update per frame keeps hit testing off the input path, and because the update reads
    /// the position when it runs, the last move is never dropped.
    fn queue_hover(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if mem::replace(&mut self.hover_queued, true) {
            return;
        }
        context.on_next_frame(window, |this, _, context| {
            this.hover_queued = false;
            let position = this.pointer_at;
            let mut changed = false;
            this.each_view(|view| changed |= view.hover_view(position));
            if changed {
                context.notify();
            }
            this.update_hover(position, this.hover_modifiers, context);
        });
    }

    /// Moves the pressed event label to the tick under `position` once the pointer has left the
    /// slop of the press; returns whether the chart changed.
    fn drag_event(&mut self, position: Point<Pixels>) -> bool {
        let Gesture::Event { object, click } = &self.gesture else {
            return false;
        };
        // A press stays a click, and the event stays put, until the pointer leaves the slop.
        if let Some(from) = click {
            let (delta_x, delta_y) = (
                f32::from(position.x - from.x),
                f32::from(position.y - from.y),
            );
            if delta_x.hypot(delta_y) < CLICK_SLOP {
                return false;
            }
        }
        let object = object.clone();
        let tick = self.pointer(position).1;
        let Some(moved) = events::move_event(Rc::make_mut(&mut self.chart), &object, Tick(tick))
        else {
            self.gesture = Gesture::Event {
                object,
                click: None,
            };
            return false;
        };
        if moved != object {
            self.selection.clear();
        }
        self.gesture = Gesture::Event {
            object: moved,
            click: None,
        };
        self.bump_chart();
        true
    }

    /// Turns a pending Pen press on a note into a drag once the pointer at `position` leaves the
    /// slop; `false` while it is still within it, when the drag must not move anything yet.
    ///
    /// A head goes on with the [`Stroke`] the press holds; a long-note body selects the long
    /// note and carries it.
    fn leave_pending_insert(&mut self, position: Point<Pixels>) -> bool {
        let Gesture::Pending { insert, .. } = &self.gesture else {
            return true;
        };
        let (delta_x, delta_y) = (
            f32::from(position.x - insert.from.x),
            f32::from(position.y - insert.from.y),
        );
        if delta_x.hypot(delta_y) < CLICK_SLOP {
            return false;
        }
        let Gesture::Pending { insert, stroke } = mem::take(&mut self.gesture) else {
            return true;
        };
        self.gesture = if let Hit::Body(begin) = &insert.hit
            && let Some(note) = begin.get(&self.chart.notes)
        {
            self.selection.clear();
            select_tree(note, begin, &mut self.selection);
            self.selection_by_toggle = false;
            Gesture::Carry(self.begin_carry(self.raw_pointer(insert.from)))
        } else if let Some(stroke) = stroke {
            Gesture::Note(stroke)
        } else {
            Gesture::Held
        };
        true
    }

    /// Sets the cursor of each view for the pointer at `position` with `modifiers` held.
    ///
    /// Windows asks the view under the pointer for its cursor on every move, and the view under
    /// a drag is the one holding it, so while dragging both views show the drag's cursor.
    fn update_hover(
        &mut self,
        position: Point<Pixels>,
        modifiers: Modifiers,
        context: &mut Context<Self>,
    ) {
        let dragging = matches!(
            self.gesture,
            Gesture::Note(_)
                | Gesture::Event { .. }
                | Gesture::Carry(_)
                | Gesture::Stretch(_)
                | Gesture::Image(_)
                | Gesture::Marquee(_)
                | Gesture::Curved(_)
        );
        let mut changed = false;
        if self.shift_held != modifiers.shift {
            self.shift_held = modifiers.shift;
            changed = true;
        }
        if self.alt_held != modifiers.alt {
            self.alt_held = modifiers.alt;
            changed = true;
        }
        if dragging {
            let active = self.hover_cursor(position, modifiers);
            self.each_view(|this| {
                changed |= active != this.hover;
                this.hover = active;
            });
        } else {
            self.each_view(|this| {
                let hover = this.hover_cursor(position, modifiers);
                changed |= hover != this.hover;
                this.hover = hover;
            });
        }
        if !self.playing()
            && self.view_bounds.get().contains(&position)
            && let Some((align, current_lane, current_tick)) = self
                .preset_placer
                .as_ref()
                .map(|p| (p.align, p.lane, p.tick))
        {
            let (raw_lane, raw_tick) = self.pointer(position);
            let (lane, tick) = snap_preset_anchor(
                raw_lane,
                raw_tick,
                self.snap,
                align,
                self.chart.metadata.extended_field,
            );
            if (lane - current_lane).abs() > f32::EPSILON || tick != current_tick {
                if let Some(p) = self.preset_placer.as_mut() {
                    p.lane = lane;
                    p.tick = tick;
                }
                changed = true;
            }
        }
        let ghost = if matches!(self.gesture, Gesture::Idle)
            && !self.playing()
            && self.preset_placer.is_none()
            && self.settings.ghost_note
            && self.tool == Tool::Pen
        {
            self.compute_ghost_note(position, modifiers)
        } else {
            None
        };
        if ghost != self.ghost_note {
            self.ghost_note = ghost;
            changed = true;
        }
        if changed {
            context.notify();
        }
    }

    /// The note a Pen click at `position` with `modifiers` held would create, to show under the
    /// pointer; `None` wherever the click would do anything else.
    ///
    /// It asks the press's own questions in the press's order (see [`Self::on_view_down`]) and
    /// then [`pen::preview`], which shares [`pen::place`]'s rounding, clamping and fitting, so
    /// the ghost is exactly the note the click leaves.
    fn compute_ghost_note(
        &self,
        position: Point<Pixels>,
        modifiers: Modifiers,
    ) -> Option<timeline::GhostNote> {
        if !self.view_bounds.get().contains(&position)
            || modifiers.control
            || modifiers.alt
            || !self.curved_slides.is_empty()
        {
            return None;
        }
        let (x, y) = self.view_pixel(position);
        let layout = self.layout();
        if !(layout.field.0..=layout.field.1).contains(&x) {
            return None;
        }
        let found = self.hit_at(position, false);
        let takes = match &found {
            None => self.selection.is_empty(),
            Some(Hit::Note(_)) => true,
            Some(Hit::Body(_)) => !(modifiers.shift && self.on_air_crush(found.as_ref())),
            Some(_) => false,
        };
        if !takes || !pen::applies(self.note_type, &self.chart, found.as_ref(), true) {
            return None;
        }
        let (pen, lane, tick) = self.pen_target(found.as_ref(), (x, y));
        pen::preview(&self.chart, &pen, found.as_ref(), lane, tick)
    }

    /// Left button released: selects what the drag went over (`FUN_1400a7ae0`).
    ///
    /// The Eraser then deletes the selection, or with nothing selected the note under the
    /// pointer (`FUN_1400aaa00`).
    fn finish_marquee(
        &mut self,
        marquee: Marquee,
        position: Point<Pixels>,
        context: &mut Context<Self>,
    ) {
        self.selection_by_toggle = false;
        self.fill_area = marquee.region().filter(|_| !marquee.erase);
        if let Some(region) = marquee.region() {
            let inside = select_marquee_notes(&self.chart, self.note_filter, region, marquee.each);
            if self.fill_area.is_some() {
                self.fill_area = Some(notes_bounds(&self.chart, &inside).unwrap_or(region));
            }
            self.selection.extend(inside.iter().cloned());
        }
        if marquee.erase {
            if !self.selection.is_empty() {
                self.delete_selection();
            } else if let Some(Hit::Note(note)) = self.hit_at(position, false) {
                record(
                    &mut self.history,
                    &mut self.chart,
                    &mut self.links,
                    |chart| commands::erase(chart, &note),
                );
            }
        }
        context.notify();
    }

    /// Wheel turned over the chart view (`FUN_1400e3060`).
    ///
    /// Plain, it scrolls the viewport without moving the playhead cursor (matching Margrete). With
    /// Ctrl a notch zooms about the pointer (or resizes a dragged note's width), with Shift it
    /// picks the next snap, with Tab alone the next note type; Ctrl and Shift together do nothing.
    fn on_wheel(&mut self, event: &ScrollEvent, _window: &mut Window, context: &mut Context<Self>) {
        let (control, shift) = (event.modifiers.control, event.modifiers.shift);
        // The platform turns a wheel with Shift held into a sideways one.
        self.tab_switch_pending = false;
        let units = wheel_units(event.delta, shift);
        self.wheel += units as i32;
        if !control && !shift && !self.tab_held {
            if self.preset_placer.is_some() {
                if self.wheel.abs() >= WHEEL_NOTCH {
                    let up = mem::take(&mut self.wheel) > 0;
                    if let Some(placer) = self.preset_placer.as_mut() {
                        let step = if up { 1.0 } else { -1.0 };
                        placer.scale =
                            (((placer.scale * PRESET_SCALE_STEPS).round() + step) / PRESET_SCALE_STEPS).clamp(PRESET_SCALE_MIN, PRESET_SCALE_MAX);
                    }
                    context.notify();
                }
                return;
            }
            let divisor = zoom_divisor(self.zoom);
            let ticks = self.wheel * WHEEL_TICKS / divisor;
            self.wheel -= ticks * divisor / WHEEL_TICKS;
            self.scroll_to(self.scroll + ticks);
        } else if self.wheel.abs() >= WHEEL_NOTCH {
            let up = mem::take(&mut self.wheel) > 0;
            if control && !shift && matches!(self.gesture, Gesture::Brush(_)) {
                self.note_width = (self.note_width + if up { 1 } else { -1 }).clamp(1, FIELD_LANES);
            } else if control && !shift {
                if !self.resize_dragged_note_width(up) {
                    self.zoom_about(event.position, up);
                    // A box the Select tool is dragging out follows the pointer at the new
                    // zoom, so it keeps covering what it covered.
                    if let Gesture::Marquee(marquee) = self.gesture {
                        let end = self.pointer(self.pointer_at);
                        self.gesture = Gesture::Marquee(Marquee { end, ..marquee });
                    }
                }
            } else if !control && shift {
                self.snap = snap_stepped(self.snap, up);
            } else if !control {
                self.note_type = self.note_type.stepped(up);
            }
        }
        // The width or snap may have changed under the brush.
        self.paint_brush();
        context.notify();
    }

    /// `Ctrl + Mouse Wheel` while dragging a note (`FUN_1400e3060` lines 335-452): resizes the
    /// dragged note's width by +/-1 lane. Returns `true` if a note drag handled the wheel event.
    fn resize_dragged_note_width(&mut self, wider: bool) -> bool {
        let Gesture::Note(stroke) = &mut self.gesture else {
            return false;
        };
        let Some((current_x, current_width, is_slide_begin)) =
            stroke.note.get(&self.chart.notes).map(|n| {
                (
                    n.x,
                    n.width,
                    matches!(n.kind, NoteKind::Slide | NoteKind::AirSlide)
                        && n.long_attribute == chunithm_fumen::model::LongAttribute::Begin,
                )
            })
        else {
            return false;
        };
        let max_lanes = if self.chart.metadata.extended_field {
            2 * FIELD_LANES
        } else {
            FIELD_LANES
        };
        let new_width = (current_width + if wider { 1 } else { -1 }).clamp(1, FIELD_LANES);
        let new_x = current_x.min(max_lanes - new_width);
        let linked = !(self.unlink_begins && is_slide_begin);
        let target = Target {
            x: Some(new_x),
            width: Some(new_width),
            ..Target::default()
        };
        if let Some(moved) =
            adjust::move_note(Rc::make_mut(&mut self.chart), &stroke.note, target, linked)
        {
            if let Some(note) = moved.get(&self.chart.notes) {
                self.note_width = note.width;
            }
            if moved != stroke.note {
                self.selection.clear();
                stroke.note = moved;
            }
            self.bump_chart();
        }
        true
    }

    /// Zooms in or out by a level, keeping the tick under `position` where it is.
    fn zoom_about(&mut self, position: Point<Pixels>, closer: bool) {
        let (_, y) = self.view_pixel(position);
        let tick = self.layout().tick_at(y);
        let zoom = (self.zoom + if closer { 1 } else { -1 }).clamp(0, MAX_ZOOM);
        if zoom == self.zoom {
            return;
        }
        self.zoom = zoom;
        if let Some(scroll) = self.layout().scroll_showing(tick, y, zoom_divisor(zoom)) {
            self.scroll_to(scroll);
        }
    }

    /// The chart view, or the two views and the bar between them while split.
    fn render_timeline(&self, window: &Window, context: &mut Context<Self>) -> Div {
        let (Some(split), Some((left, right))) = (self.split.as_ref(), self.columns()) else {
            return self.render_view(None, window, context).flex_1();
        };
        let (left_pane, right_pane) = if split.right_active {
            (
                self.render_view(Some(&split.other), window, context),
                self.render_view(None, window, context),
            )
        } else {
            (
                self.render_view(None, window, context),
                self.render_view(Some(&split.other), window, context),
            )
        };
        // Each view has its own border; the gap between them is the bar, a hairline that
        // lights up under the pointer.
        let border = split::BORDER as f32;
        let ui = crate::design::ui();
        let bar = div()
            .id("split-bar")
            .absolute()
            .top(px(border))
            .bottom(px(border))
            .left(px(split::bar_x(left) as f32))
            .w(px(split::GAP as f32))
            .flex()
            .justify_center()
            .occlude()
            .cursor(CursorStyle::ResizeColumn)
            .child(div().w(px(1.0)).h_full().bg(ui.border))
            .hover(|bar| bar.bg(ui.hover))
            .active(|bar| bar.bg(ui.pressed))
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, event: &MouseDownEvent, _, context| {
                    this.on_bar_down(event.click_count);
                    context.notify();
                }),
            );
        // The tracker shows where the dragged bar lands, in the accent.
        let tracker = split.drag.then(|| {
            div()
                .absolute()
                .top(px(border))
                .bottom(px(border))
                .left(px(split.tracker as f32))
                .w(px(split::TRACKER as f32))
                .flex()
                .justify_center()
                .child(div().w(px(SPLIT_TRACKER_BAR_WIDTH)).h_full().rounded_full().bg(ui.accent))
        });
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .relative()
            .child(
                left_pane
                    .flex_none()
                    .w(px((left + 2 * split::BORDER) as f32))
                    .when(left == 0, Styled::invisible),
            )
            .when(right > 0, |splitter| {
                splitter
                    .child(div().w(px((split::GAP - 2 * split::BORDER) as f32)))
                    .child(right_pane.flex_1().min_w_0())
            })
            .child(bar)
            .children(tracker)
    }

    /// A chart view: the active one, or with `inactive` the other one of a split window, which
    /// shows no drag in progress and becomes active when a button is pressed in it.
    #[expect(
        clippy::too_many_lines,
        reason = "assembles timeline options, canvas, curved-slide HUD, and pointer handlers"
    )]
    fn render_view(
        &self,
        inactive: Option<&split_view::Pane>,
        window: &Window,
        context: &mut Context<Self>,
    ) -> Div {
        let chart = Rc::clone(&self.chart);
        let active = inactive.is_none();
        let (selection, zoom, scroll, cursor, view_bounds) = match inactive {
            None => (
                &self.selection,
                self.zoom,
                self.scroll,
                self.line_tick(),
                &self.view_bounds,
            ),
            Some(pane) => (
                &pane.selection,
                pane.zoom,
                pane.scroll,
                self.line_tick_at(pane.cursor),
                &pane.view_bounds,
            ),
        };
        let selection = selection.clone();
        let marquee = match self.gesture {
            Gesture::Marquee(m) if active && m.region().is_some() => Some([m.start, m.end]),
            _ => None,
        };
        let drag = match self.gesture {
            Gesture::Carry(carry) if active => Drag {
                lanes: carry.by.0,
                ticks: carry.by.1,
                ..Drag::default()
            },
            _ => Drag::default(),
        };
        let layout = self.layout_in(view_bounds.get(), zoom, scroll);
        let options = timeline::Options {
            cursor,
            timeline: self.timeline,
            // `FUN_1400189a0` skips the control points while playing.
            control_notes: self.control_notes && !self.playing(),
            slide_judging_area: self.slide_judging_area,
            ghost_note: active.then_some(self.ghost_note).flatten(),
            marquee,
            drag,
            hot_image: inactive.map_or(self.hot_image, |pane| pane.hot_image),
            filter: self.note_filter,
            linked: (self.panes.front_hover.as_ref()).and_then(|path| {
                timeline::object_rectangle(
                    &self.chart,
                    &layout,
                    &Object::Note(path.clone()),
                    Drag::default(),
                )
            }),
            antialias: self.settings.enable_antialias,
        };
        let image_cache = Rc::clone(&self.image_cache);
        let icons = self.render_curved_slide_icons(&layout);
        let bounds = view_bounds.get();
        let view_bounds = Rc::clone(view_bounds);
        let curved_slides: Rc<[CurvedSlide]> = self.curved_slides.slides().into();
        let hidden: Rc<[ObjectId]> = self.curved_slides.hidden().into();
        let preset_preview = active
            .then(|| {
                self.preset_placer
                    .as_ref()
                    .map(|p| self.build_preset_preview(p))
            })
            .flatten();
        let ghosts: BrushGhosts = match &self.gesture {
            Gesture::Brush(brushing) if active => brushing
                .preview
                .as_ref()
                .map_or_else(|| Rc::from([]), |(_, ghosts)| Rc::clone(ghosts)),
            _ => Rc::from([]),
        };
        let note_index = self.note_index();
        let view = canvas(
            |_, _, _| (),
            move |bounds, (), window, context| {
                view_bounds.set(bounds);
                let state = ViewState {
                    width: f32::from(bounds.size.width) as i32,
                    height: f32::from(bounds.size.height) as i32,
                    zoom,
                    scroll,
                    extended_field: chart.metadata.extended_field,
                };
                let images = image_cache.borrow_mut().images(&chart);
                let layout = Layout::new(state);
                timeline::paint(
                    &chart,
                    Some(&note_index),
                    &images,
                    &curved_slides,
                    &hidden,
                    preset_preview.as_deref(),
                    &ghosts,
                    &selection,
                    &layout,
                    options,
                    bounds,
                    window,
                    context,
                );
            },
        );
        // While playing the view takes no presses, so it shows `IDC_NO`.
        let cursor = if self.playing() {
            ViewCursor::NotAllowed
        } else {
            inactive.map_or(self.hover, |pane| pane.hover)
        };
        // Only the view under the pointer shows its cursor, so only its cursor fades.
        let mut fade = self.cursor_fade.borrow_mut();
        let style = if bounds.contains(&self.pointer_at) {
            let (style, fading) = fade.style(cursor, window.scale_factor(), Instant::now());
            if fading {
                window.request_animation_frame();
            }
            style
        } else {
            fade.still(cursor, window.scale_factor())
        };
        let hud = active
            .then(|| {
                self.render_preset_placer_hud(context)
                    .or_else(|| self.render_curved_slide_hud(context))
            })
            .flatten();
        let canvas_pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .relative()
            .overflow_hidden()
            .cursor(style)
            .child(view.size_full())
            .children(icons)
            .children(hud);
        let canvas_pane = if active {
            canvas_pane
                .on_mouse_down(MouseButton::Left, context.listener(Self::on_view_down))
                .on_mouse_up(MouseButton::Right, context.listener(Self::on_view_right_up))
        } else {
            // A press in a view activates it and goes on to it (`MA_ACTIVATE`). Windows gives the
            // wheel to the window under the pointer, which stays inactive.
            canvas_pane
                .on_any_mouse_down(context.listener(|this, event: &MouseDownEvent, window, context| {
                    this.swap_panes();
                    if event.button == MouseButton::Left {
                        this.on_view_down(event, window, context);
                    }
                    context.notify();
                }))
                .on_mouse_up(MouseButton::Right, context.listener(Self::on_view_right_up))
        };
        let pane_cursor = inactive.map_or(self.cursor, |pane| pane.cursor);
        let scroll_range = self.scroll_range(pane_cursor);
        let furthest = scrollbar::furthest(scroll_range, &layout)
            .max(scroll)
            .max(1);
        let scrollbar_id = if active {
            "timeline-scrollbar-active"
        } else {
            "timeline-scrollbar-inactive"
        };
        let shell_weak = context.entity().downgrade();
        let timeline_bar = crate::scroll_frame::TimelineScrollbar::new(
            scrollbar_id,
            0.0,
            f64::from(furthest),
            f64::from(layout.span.max(1)),
            f64::from(scroll),
            move |target, _, context| {
                let tick = target.round() as i32;
                let _ = shell_weak.update(context, |this, context| {
                    if active {
                        this.scroll_to(tick);
                    } else if this.split.is_some() {
                        this.swap_panes();
                        this.scroll_to(tick);
                        this.swap_panes();
                    }
                    context.notify();
                });
            },
        )
        .marker(f64::from(options.cursor));
        let view_element = div()
            .min_h_0()
            .overflow_hidden()
            .relative()
            .flex()
            .flex_row()
            .bg(crate::palette::colorref(crate::palette::BACKGROUND, 1.0))
            .child(canvas_pane)
            .child(timeline_bar);
        if active {
            view_element.on_scroll(context.listener(Self::on_wheel))
        } else {
            view_element.on_scroll(context.listener(|this, event, window, context| {
                this.swap_panes();
                this.on_wheel(event, window, context);
                this.swap_panes();
            }))
        }
    }

    /// The toolbar images in the symmetry boxes of the Curved SLIDEs (`FUN_1400a1130`), over
    /// a chart view laid out as `layout`, as it draws them with `CMFCToolBarImages::Draw`.
    fn render_curved_slide_icons(&self, layout: &Layout) -> Vec<Div> {
        self.curved_slides
            .slides()
            .iter()
            .flat_map(|slide| timeline::curved_slide_icons(slide, layout).collect::<Vec<_>>())
            .filter_map(|(id, (x, y))| {
                let icon = self.menu_icon(id)?;
                let color = crate::design::ui().text.to_rgb();
                Some(
                    icon.render(false, color)
                        .absolute()
                        .left(px(x as f32))
                        .top(px(y as f32)),
                )
            })
            .collect()
    }

    /// Renders one clickable pill button inside the Curved SLIDE / Preset HUD bar.
    fn hud_pill(
        label: String,
        active: bool,
        context: &mut Context<Self>,
        on_click: impl Fn(&mut Self) + 'static,
    ) -> gpui::Stateful<Div> {
        use crate::design::{radius, size, ui};
        let ui = ui();
        div()
            .id(SharedString::from(format!("hud-{label}")))
            .h(px(size::CONTROL))
            .px_2()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .rounded(px(radius::CONTROL))
            .border_1()
            .border_color(ui.border_strong)
            .bg(if active { ui.focus } else { ui.interactive })
            .type_metadata()
            .text_color(ui.text)
            .cursor_pointer()
            .hover(|s| s.bg(ui.hover))
            .active(|s| s.bg(ui.pressed))
            .on_mouse_down(
                MouseButton::Left,
                context.listener(move |this, _, _, context| {
                    on_click(this);
                    context.stop_propagation();
                    context.notify();
                }),
            )
            .child(label)
    }

    /// Floating HUD toolbar shown at the top of the active chart view while placing a Slide Preset
    /// or AIR Shape, letting the user snap to Auto 0.5-lane, 4-lane Cell Center, Sub-Cell Center,
    /// Field Center, or place at the red cursor line.
    #[expect(
        clippy::too_many_lines,
        reason = "builds the preset placer floating HUD pills and hints"
    )]
    fn render_preset_placer_hud(&self, context: &mut Context<Self>) -> Option<Div> {
        let placer = self.preset_placer.as_ref()?;
        let scale_percent = (placer.scale * 100.0).round() as i32;
        let coordinates = format!(
            "{} | Lane {:.1} | Tick {} | {scale_percent}%{}",
            placer.preset.label(),
            placer.lane,
            placer.tick,
            if placer.mirrored { " | Mirrored" } else { "" }
        );
        let current_align = placer.align;
        let current_mirrored = placer.mirrored;
        let align_pill = |label: &'static str, align: PresetAlign, context: &mut Context<Self>| {
            Self::hud_pill(label.to_owned(), current_align == align, context, move |this| {
                let (raw_lane, raw_tick) = this.pointer(this.pointer_at);
                let (l, t) = snap_preset_anchor(
                    raw_lane,
                    raw_tick,
                    this.snap,
                    align,
                    this.chart.metadata.extended_field,
                );
                if let Some(p) = this.preset_placer.as_mut() {
                    p.align = align;
                    (p.lane, p.tick) = (l, t);
                }
            })
        };
        let mode_pill = match &placer.preset {
            PendingPreset::Air { flat, .. } | PendingPreset::Imported { flat, .. } => {
                Some(Self::hud_pill(
                    if *flat { "2D (D)" } else { "3D (D)" }.to_owned(),
                    *flat,
                    context,
                    |this| {
                        if let Some(p) = this.preset_placer.as_mut() {
                            match &mut p.preset {
                                PendingPreset::Air { flat, .. }
                                | PendingPreset::Imported { flat, .. } => *flat = !*flat,
                                PendingPreset::Slide(_) => {}
                            }
                        }
                    },
                ))
            }
            PendingPreset::Slide(_) => None,
        };
        let import_pills: Vec<gpui::Stateful<Div>> = match &placer.preset {
            PendingPreset::Imported {
                style, use_colors, ..
            } => vec![
                Self::hud_pill(
                    format!("{} (T)", style.label()),
                    *style == air_shapes::TraceStyle::Centerline,
                    context,
                    |this| {
                        if let Some(p) = this.preset_placer.as_mut()
                            && let PendingPreset::Imported { style, .. } = &mut p.preset
                        {
                            *style = style.toggled();
                        }
                    },
                ),
                Self::hud_pill(
                    if *use_colors {
                        "Thin Color (K)"
                    } else {
                        "Default (K)"
                    }
                    .to_owned(),
                    *use_colors,
                    context,
                    |this| {
                        if let Some(p) = this.preset_placer.as_mut()
                            && let PendingPreset::Imported { use_colors, .. } = &mut p.preset
                        {
                            *use_colors = !*use_colors;
                        }
                    },
                ),
            ],
            _ => Vec::new(),
        };
        let bar = Self::hud_bar()
            .flex_wrap()
            .child(div().px_1().type_metadata().tabular().child(coordinates))
            .children(mode_pill)
            .children(import_pills)
            .child(Self::hud_pill(
                "Mirror (M)".to_owned(),
                current_mirrored,
                context,
                |this| {
                    if let Some(p) = this.preset_placer.as_mut() {
                        p.mirrored = !p.mirrored;
                    }
                },
            ))
            .child(Self::hud_pill(
                "Scale - ([)".to_owned(),
                false,
                context,
                |this| {
                    if let Some(p) = this.preset_placer.as_mut() {
                        p.scale = (((p.scale * PRESET_SCALE_STEPS).round() - 1.0) / PRESET_SCALE_STEPS).clamp(PRESET_SCALE_MIN, PRESET_SCALE_MAX);
                    }
                },
            ))
            .child(Self::hud_pill(
                "Scale + (])".to_owned(),
                false,
                context,
                |this| {
                    if let Some(p) = this.preset_placer.as_mut() {
                        p.scale = (((p.scale * PRESET_SCALE_STEPS).round() + 1.0) / PRESET_SCALE_STEPS).clamp(PRESET_SCALE_MIN, PRESET_SCALE_MAX);
                    }
                },
            ))
            .child(align_pill("Grid Line (G)", PresetAlign::GridLine, context))
            .child(align_pill("Cell Center (C)", PresetAlign::CellCenter, context))
            .child(align_pill("Divider (V)", PresetAlign::Divider, context))
            .child(align_pill("Sub-Cell (S)", PresetAlign::SubCellCenter, context))
            .child(align_pill("Field Center (F)", PresetAlign::FieldCenter, context))
            .child(Self::hud_pill(
                "At Cursor (↵)".to_owned(),
                true,
                context,
                |this| {
                    if let Some(mut p) = this.preset_placer.take() {
                        let (lane, tick) = snap_preset_anchor(
                            p.lane,
                            this.cursor.max(0),
                            this.snap,
                            p.align,
                            this.chart.metadata.extended_field,
                        );
                        p.lane = lane;
                        p.tick = tick;
                        this.commit_preset(&p);
                    }
                },
            ))
            .child(Self::hud_pill(
                "Cancel (Esc)".to_owned(),
                false,
                context,
                |this| {
                    this.preset_placer = None;
                    this.message = i18n::string(READY).into();
                },
            ));
        Some(Self::hud_anchor(bar))
    }

    /// The floating bar of a HUD: an overlay surface with a hairline, the overlay radius and
    /// shadow, which keeps presses from reaching the chart view under it.
    fn hud_bar() -> Div {
        use crate::design::{radius, ui};
        div()
            .flex()
            .items_center()
            .gap_1()
            .p_1()
            .bg(ui().overlay)
            .border_1()
            .border_color(ui().border_strong)
            .rounded(px(radius::OVERLAY))
            .shadow_lg()
            .type_metadata()
            .text_color(ui().text)
            .on_mouse_down(MouseButton::Left, |_, _, context| context.stop_propagation())
    }

    /// Centres a HUD `bar` along the top of the chart view, 8px below its edge.
    fn hud_anchor(bar: Div) -> Div {
        div()
            .absolute()
            .top_2()
            .left_0()
            .right_0()
            .px_2()
            .flex()
            .justify_center()
            .child(bar)
    }

    /// Floating HUD toolbar shown at the top of the active chart view while editing a Curved SLIDE
    /// or AIR-SLIDE, providing one-click access to presets, anchor insertion, step mode, and twin
    /// mirroring.
    fn render_curved_slide_hud(&self, context: &mut Context<Self>) -> Option<Div> {
        let first = self.curved_slides.slides().first()?;
        let is_air = first.kind == NoteKind::AirSlide;
        let step_label = match first
            .step_interval
            .filter(|_| first.step_mode == crate::curved_slide::StepMode::Snap)
        {
            Some(interval) => format!("Step: {} {interval} (S)", first.step_mode.label()),
            None => format!("Step: {} (S)", first.step_mode.label()),
        };
        let step_active = first.step_mode != crate::curved_slide::StepMode::None;
        let twin_on = first.has_twin();
        let copy_count = first.copies.len();
        let anchor_count = first.anchors.len();

        let presets = [
            ("S-Curve (1)", CurvePreset::SCurve),
            ("Ease-In (2)", CurvePreset::EaseIn),
            ("Ease-Out (3)", CurvePreset::EaseOut),
            ("Linear (4)", CurvePreset::Linear),
        ];
        // The note kind's own chart colour marks which kind is being edited.
        let kind_color = crate::palette::colorref(
            if is_air {
                crate::palette::AIR_SLIDE
            } else {
                crate::palette::SLIDE
            },
            1.0,
        );
        let mut bar = Self::hud_bar().child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_1()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(div().flex_none().size_2().rounded_full().bg(kind_color))
                .child(match (is_air, first.replacing.is_some()) {
                    (true, false) => "Bézier AIR-SLIDE",
                    (true, true) => "Bézier AIR-SLIDE (re-edit)",
                    (false, false) => "Bézier SLIDE",
                    (false, true) => "Bézier SLIDE (re-edit)",
                }),
        );
        for (label, preset) in presets {
            bar = bar.child(Self::hud_pill(label.to_string(), false, context, move |this| {
                for s in this.curved_slides.slides_mut() {
                    s.apply_preset(preset);
                }
            }));
        }
        let pill = |label: String,
                    active: bool,
                    key: &'static str,
                    shift: bool,
                    context: &mut Context<Self>| {
            Self::hud_pill(label, active, context, move |this| {
                this.curved_action(key, shift);
            })
        };
        bar = bar
            .child(pill("Wave (5)".to_string(), false, "5", false, context))
            .child(pill(
                format!("+ Anchor ({anchor_count})"),
                false,
                "a",
                false,
                context,
            ))
            .child(pill(step_label, step_active, "s", false, context));
        if !is_air {
            bar = bar
                .child(pill("Twin (M)".to_string(), twin_on, "m", false, context))
                .child(pill(
                    format!("Copy (C) {copy_count}"),
                    copy_count > 0,
                    "c",
                    false,
                    context,
                ));
        }
        bar = bar
            .child(pill(
                "Edge (E)".to_string(),
                first.edge_mode,
                "e",
                false,
                context,
            ))
            .child(pill("Extend (])".to_string(), false, "]", false, context))
            .child(pill("Flip (H)".to_string(), false, "h", false, context))
            .child(pill("Reverse (V)".to_string(), false, "v", false, context))
            .child(pill("Commit (↵)".to_string(), true, "enter", false, context))
            .child(Self::hud_pill(
                "Cancel (Esc)".to_string(),
                false,
                context,
                Self::drop_curved_slides,
            ));

        Some(Self::hud_anchor(bar.flex_wrap()))
    }
}

impl Focusable for Shell {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        self.sync_paused_playback_validity();
        self.advance_playback_frame(window);
        self.menu.max_height = window.viewport_size().height - px(menubar::BAR_HEIGHT + MENU_BOTTOM_SPACE);
        let popup_key = if let Some(index) = self.menu.open_index() {
            Some(toolbar::PopupKey::TopMenu(index))
        } else if let Some(combo) = self.combo {
            Some(toolbar::PopupKey::Combo(combo.control))
        } else if self.context_menu.is_some() {
            Some(toolbar::PopupKey::Context)
        } else if self.attribute_menu.is_some() {
            Some(toolbar::PopupKey::Attribute)
        } else {
            None
        };
        self.ui_motion.sync(
            self.note_type,
            self.tool,
            self.shown_game(),
            popup_key,
            window,
        );
        if self.game.is_level() {
            self.sekai.update(context, |sekai, context| sekai.prepare(window, context));
        }
        let title = self.title(context);
        if title != self.shown_title {
            window.set_window_title(&title);
            self.shown_title = title;
        }
        self.load_waveform(context);
        if let Some(from) = self.notice.take() {
            context.defer_in(window, move |this, window, context| {
                this.open_notice_dialog(from, window, context);
            });
        }
        if let Some(name) = self.question.take() {
            context.defer_in(window, move |this, window, context| {
                this.open_compatibility_dialog(name, window, context);
            });
        }
        self.refresh_curved_slides();
        self.refresh_other_pane();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(crate::design::ui().base)
            .type_body()
            .track_focus(&self.focus)
            .on_key_down(context.listener(Self::on_key_down))
            .on_key_up(context.listener(Self::on_key_up))
            // Hover follows only moves the window sees here, as a floating pane or a popup
            // occludes what is under it; a held gesture follows every move through the tracker.
            .on_mouse_move(context.listener(|this, event: &MouseMoveEvent, window, context| {
                if event.pressed_button != Some(MouseButton::Left) {
                    this.on_drag(event, window, context);
                }
            }))
            .child(Self::render_drag_tracker(context))
            .on_modifiers_changed(context.listener(|this, event: &ModifiersChangedEvent, _, context| {
                this.update_hover(this.pointer_at, event.modifiers, context);
            }))
            .on_mouse_up(
                MouseButton::Left,
                context.listener(|this, event: &MouseUpEvent, window, context| {
                    if this.finish_bar() {
                        context.notify();
                    }
                    // An event label clicked without a drag opens its dialog.
                    if let Some(object) = this.on_up(event.position, context) {
                        this.open_event_dialog(&object, window, context);
                        context.notify();
                    }
                }),
            )
            // GPUI gives the release above only while nothing occludes the window (a menu, a
            // list, a dialog); one over them still ends the drag, else its press stays open.
            .on_mouse_up_out(
                MouseButton::Left,
                context.listener(|this, event: &MouseUpEvent, _, context| {
                    if this.finish_bar() {
                        context.notify();
                    }
                    if this.any_drag_active() {
                        this.on_up(event.position, context);
                    }
                }),
            )
            .on_drop(context.listener(|this, paths: &ExternalPaths, window, context| {
                if let Some(level) = paths
                    .paths()
                    .iter()
                    .find(|path| crate::sekai::is_level(path))
                {
                    this.open_level(level.clone(), window, context);
                } else if let Some(path) = dropped_chart_path(paths.paths()) {
                    context.spawn_in(window, async move |this, context| {
                        Self::open_external_path(this, context, path).await;
                    })
                    .detach();
                }
            }))
            .child(self.render_top_chrome(window, context))
            .child(self.render_dock(window, context))
            .when(self.status_bar, |root| {
                root.child(self.render_status_bar(context))
            })
            .children(self.render_menu_dismiss(context))
            .children(self.render_attribute_menu(context))
            .children(self.render_context_menu(context))
            .children(self.render_combo_dismiss(context))
            .children(self.bpm_dialog.clone())
            .children(Self::render_resize_edges(window))
    }
}

/// The image of a command in a toolbar or menu.
#[derive(Debug, Clone)]
enum Icon {
    /// The `index`th of the `count` images of a toolbar bitmap.
    Bitmap(Arc<Image>, usize, usize),
    /// A Lucide icon ([`crate::icons`]).
    Lucide(crate::icons::IconName),
}

impl Icon {
    /// The icon in a box of [`ICON`]'s size, at half opacity if `disabled`, as the dark visual
    /// manager draws disabled images in toolbars and menus. A Lucide icon takes `color`.
    fn render(self, disabled: bool, color: Rgba) -> Div {
        let cell = div().relative().w(px(ICON.0)).h(px(ICON.1));
        match self {
            Self::Bitmap(image, index, count) => cell.overflow_hidden().child(
                img(image)
                    .absolute()
                    .left(px(-ICON.0 * index as f32))
                    .top_0()
                    .w(px(ICON.0 * count as f32))
                    .h(px(ICON.1))
                    .when(disabled, |strip| strip.opacity(0.5)),
            ),
            Self::Lucide(icon) => cell.flex().items_center().justify_center().child(
                svg()
                    .path(icon.path())
                    .size(px(ICON.0))
                    .flex_none()
                    .text_color(Hsla::from(color).opacity(if disabled { 0.5 } else { 1.0 })),
            ),
        }
    }
}

/// The extensions each of the program's file prompts accepts, as the type filters of the
/// original's `CFileDialog`s: a chart to open or import, music, a reference image, and an
/// outline to trace.
const CHART_FILES: [&str; 5] = ["mgxc", "mgcf", "ugc", "sus", "c2s"];
const MUSIC_FILES: [&str; 5] = ["wav", "mp3", "ogg", "m4a", "flac"];
const IMAGE_FILES: [&str; 7] = ["bmp", "jpg", "jpeg", "gif", "png", "tif", "tiff"];
const OUTLINE_FILES: [&str; 4] = ["svg", "png", "jpg", "bmp"];

/// Whether `path` carries one of `extensions`, in either case.
fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extensions
                .iter()
                .any(|accepted| extension.eq_ignore_ascii_case(accepted))
        })
}

/// What the status bar says about a file the prompt should not have offered.
///
/// GPUI's path prompt takes no type filter, where the original's dialog lists only the types it
/// accepts (`docs/rendering.md`, Differences), so a file of another type is turned away here.
fn wrong_type(path: &Path, extensions: &[&str]) -> String {
    let accepted: Vec<String> = extensions
        .iter()
        .map(|extension| format!(".{extension}"))
        .collect();
    format!(
        "Cannot read {}: choose a {} file.",
        path.display(),
        accepted.join(", ")
    )
}

/// The wheel turn of `delta` in `WHEEL_DELTA` units, up positive; `sideways` reads its
/// horizontal part.
fn wheel_units(delta: ScrollDelta, sideways: bool) -> f32 {
    match delta {
        ScrollDelta::Lines(lines) => {
            (if sideways { lines.x } else { lines.y }) / LINES_PER_NOTCH * WHEEL_NOTCH as f32
        }
        ScrollDelta::Pixels(pixels) => {
            f32::from(if sideways { pixels.x } else { pixels.y }) * WHEEL_PIXEL
        }
    }
}

/// The command accelerator table 128 gives `keystroke`: its first entry with the key and exactly
/// the modifiers held, as `TranslateAccelerator` matches them, or for a typed character, the
/// first entry with that character while neither Ctrl nor Alt is held.
///
/// The table has no Meta entries; Meta+Q alone is added as File > Quit.
fn accelerator(keystroke: &Keystroke) -> Option<u16> {
    let held = &keystroke.modifiers;
    if held.platform {
        return (keystroke.key == "q" && !held.control && !held.alt && !held.shift)
            .then_some(QUIT_ID);
    }
    let typed = keystroke.key_char.as_deref();
    ACCELERATORS
        .iter()
        .find(|accelerator| match accelerator.key {
            Key::Virtual(key) => {
                key == keystroke.key
                    && (accelerator.control, accelerator.shift, accelerator.alternate)
                        == (held.control, held.shift, held.alt)
            }
            Key::Character(character) => !held.control && !held.alt && typed == Some(character),
        })
        .map(|accelerator| accelerator.id)
}

/// Cursor after Ctrl+Up (`up`) or Ctrl+Down by `step` ticks, and the scroll position that shows it
/// if it comes within `margin` ticks of an edge of the view (`FUN_1400de170`).
///
/// The edges are those of the view before the move. The new scroll position may be below zero.
fn cursor_stepped(
    cursor: i32,
    up: bool,
    step: i32,
    layout: &Layout,
    margin: i32,
) -> (i32, Option<i32>) {
    let step = step.max(1);
    let cursor = if up {
        cursor + step
    } else {
        (cursor - step).max(0)
    };
    let near_edge = cursor - margin <= layout.bottom_tick || layout.top_tick() <= cursor + margin;
    (cursor, near_edge.then_some(cursor - margin))
}

/// The snap after `snap` in [`SNAPS`]: the next longer one if `coarser`, else the next shorter.
fn snap_stepped(snap: i32, coarser: bool) -> i32 {
    let found = if coarser {
        SNAPS
            .iter()
            .rev()
            .find(|&&step| step > snap)
            .or(SNAPS.first())
    } else {
        SNAPS.iter().find(|&&step| step < snap).or(SNAPS.last())
    };
    found.copied().unwrap_or(snap)
}

/// Creates the chart of File > New, with a new song id (`FUN_1400c3680`).
///
/// Margrete formats the 16 bytes of a `CoCreateGuid` GUID as upper-case hex after "MGC". It also
/// sets the designer to the `DefaultNotesDesigner` preference, `designer`.
/// Runs `edit` on the chart as one undo step, with the linked repeats it touched kept equal.
pub(super) fn record(
    history: &mut History,
    chart: &mut Rc<Chart>,
    links: &mut [repeat::Link],
    edit: impl FnOnce(&mut Chart),
) -> bool {
    history.record(Rc::make_mut(chart), |chart| {
        edit(chart);
        repeat::sync(links, chart);
    })
}

/// Adds `note` at `path` and every note under it to `selection`.
fn select_tree(note: &Note, path: &NotePath, selection: &mut Selection) {
    selection.insert(Object::Note(path.clone()));
    for (i, child) in note.children.iter().enumerate() {
        select_tree(child, &path.child(i), selection);
    }
}

fn new_chart(designer: &str) -> Chart {
    let mut chart = Chart::new_default();
    designer.clone_into(&mut chart.metadata.designer);
    chart.metadata.song_id = format!("{SONG_ID_PREFIX}{:X}", uuid::Uuid::new_v4().simple());
    chart
}

/// Horizontal lane alignment mode for interactive Slide / Trace preset placement.
///
/// Margrete's 16-lane timeline draws bright `GRID_MAJOR` cell dividers at even lanes
/// (`0, 2, 4, 6, 8, 10, 12, 14, 16`) and faint `GRID_MINOR` cell centers at odd lanes
/// (`1, 3, 5, 7, 9, 11, 13, 15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PresetAlign {
    /// Every vertical grid line (`1..=15`): hits both bright cell dividers (`2, 4, 6, 8, 10, 12, 14`)
    /// and 2-lane cell centers (`1, 3, 5, 7, 9, 11, 13, 15`) with zero half-lane drift.
    GridLine,
    /// Center of the hovered 2-lane major cell (`1, 3, 5, 7, 9, 11, 13, 15`).
    CellCenter,
    /// Bright cell divider lines (`2, 4, 6, 8, 10, 12, 14`, including exact field center `8`).
    Divider,
    /// Center of the hovered 1-lane sub-cell (`lane.floor() + 0.5`, e.g. `7.5`).
    SubCellCenter,
    /// Exact center of the playfield (`8.0`).
    FieldCenter,
}

/// Which preset is currently being aimed on the timeline.
#[derive(Debug, Clone)]
enum PendingPreset {
    Slide(slide_presets::Preset),
    Air {
        shape: air_shapes::Shape,
        flat: bool,
    },
    Imported {
        name: SharedString,
        art: Rc<air_shapes::ImportedArt>,
        flat: bool,
        style: air_shapes::TraceStyle,
        use_colors: bool,
    },
}

impl PendingPreset {
    fn label(&self) -> String {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        match self {
            Self::Slide(p) => {
                let (en, ja) = p.label();
                (if japanese { ja } else { en }).clone()
            }
            Self::Air { shape, flat } => {
                let (en, ja) = shape.label();
                let base = if japanese { ja } else { en };
                if *flat {
                    format!("{base} (2D)")
                } else {
                    format!("{base} (3D)")
                }
            }
            Self::Imported {
                name, flat, style, ..
            } => {
                let dimension_label = if *flat { "2D" } else { "3D" };
                format!("{name} ({dimension_label}, {})", style.label())
            }
        }
    }
}

/// Interactive click-to-place state for Slide Presets, 2D/3D Trace Presets, and imported outlines.
#[derive(Debug, Clone)]
struct PresetPlacer {
    preset: PendingPreset,
    align: PresetAlign,
    lane: f32,
    tick: i32,
    scale: f32,
    mirrored: bool,
}

/// Identity key for caching [`timeline::PresetPreview`] across unchanged renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PresetKindKey {
    Slide(slide_presets::Preset),
    Air {
        shape: air_shapes::Shape,
        flat: bool,
    },
    Imported {
        art_pointer: usize,
        flat: bool,
        style: air_shapes::TraceStyle,
        use_colors: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PresetPreviewKey {
    chart_version: u64,
    snap: i32,
    note_width: i32,
    kind: PresetKindKey,
    lane_bits: u32,
    tick: i32,
    scale_bits: u32,
    mirrored: bool,
}

impl PresetPreviewKey {
    fn new(chart_version: u64, snap: i32, note_width: i32, placer: &PresetPlacer) -> Self {
        let kind = match &placer.preset {
            PendingPreset::Slide(p) => PresetKindKey::Slide(*p),
            PendingPreset::Air { shape, flat } => PresetKindKey::Air {
                shape: *shape,
                flat: *flat,
            },
            PendingPreset::Imported {
                art,
                flat,
                style,
                use_colors,
                ..
            } => PresetKindKey::Imported {
                art_pointer: Rc::as_ptr(art) as usize,
                flat: *flat,
                style: *style,
                use_colors: *use_colors,
            },
        };
        Self {
            chart_version,
            snap,
            note_width,
            kind,
            lane_bits: placer.lane.to_bits(),
            tick: placer.tick,
            scale_bits: placer.scale.to_bits(),
            mirrored: placer.mirrored,
        }
    }
}

/// Applies live `scale` and horizontal `mirrored` transform to preset paths around `(anchor_lane, anchor_tick)`.
fn transform_preset_paths(
    mut paths: Vec<Vec<SampledPoint>>,
    anchor_lane: f32,
    anchor_tick: i32,
    scale: f32,
    mirrored: bool,
    extended: bool,
) -> Vec<Vec<SampledPoint>> {
    if (scale - 1.0).abs() < PRESET_SCALE_TOLERANCE && !mirrored {
        return paths;
    }
    let (min_lane, max_lane) = if extended {
        (-FIELD_LANES, 2 * FIELD_LANES)
    } else {
        (0, FIELD_LANES)
    };
    for path in &mut paths {
        let mut previous_tick = None;
        for point in path.iter_mut() {
            let center = point.x as f32 + point.width as f32 * 0.5;
            let mut delta_x = (center - anchor_lane) * scale;
            if mirrored {
                delta_x = -delta_x;
            }
            let new_width = ((point.width as f32 * scale).round() as i32).clamp(1, FIELD_LANES);
            let new_x = (anchor_lane + delta_x - new_width as f32 * 0.5).round() as i32;
            point.width = new_width;
            point.x = new_x.clamp(min_lane, max_lane - new_width);
            let delta_time = ((point.tick - anchor_tick) as f32 * scale).round() as i32;
            let mut new_tick = (anchor_tick + delta_time).max(0);
            if let Some(previous) = previous_tick
                && new_tick <= previous
            {
                new_tick = previous + 1;
            }
            point.tick = new_tick;
            previous_tick = Some(new_tick);
            point.height = ((point.height as f32 * scale).round() as i32)
                .clamp(0, chunithm_fumen::model::MAX_AIR_HEIGHT);
        }
    }
    paths
}

/// Snaps a raw hovered `(lane, tick)` to the chosen [`PresetAlign`] and `snap` interval.
fn snap_preset_anchor(
    raw_lane: f32,
    raw_tick: i32,
    snap: i32,
    align: PresetAlign,
    extended: bool,
) -> (f32, i32) {
    let step = snap.max(1);
    let tick = (raw_tick.max(0) / step) * step;
    let (min_lane, max_lane) = if extended {
        (-FIELD_LANES as f32, (2 * FIELD_LANES) as f32)
    } else {
        (0.0, FIELD_LANES as f32)
    };
    let lane = match align {
        PresetAlign::GridLine => raw_lane.round().clamp(min_lane + 1.0, max_lane - 1.0),
        PresetAlign::CellCenter => {
            ((raw_lane / 2.0).floor() * 2.0 + 1.0).clamp(min_lane + 1.0, max_lane - 1.0)
        }
        PresetAlign::Divider => {
            ((raw_lane / 2.0).round() * 2.0).clamp(min_lane + 2.0, max_lane - 2.0)
        }
        PresetAlign::SubCellCenter => {
            (raw_lane.floor() + 0.5).clamp(min_lane + 0.5, max_lane - 0.5)
        }
        PresetAlign::FieldCenter => FIELD_LANES as f32 * 0.5,
    };
    (lane, tick)
}

/// Edit > Select All (`Ctrl+A`): selects only notes passing `filter` in the note highway,
/// excluding margin event markers (BPM, TimeSignature, ScrollSpeed/TIL, NoteSpeed).
fn select_all_notes(chart: &Chart, filter: NoteFilter) -> Selection {
    commands::select_all(chart, |kind| filter.shows(kind), false)
}

/// Drag-select marquee: the notes passing `filter` inside `region`; event labels are never
/// selected.
/// The lanes and ticks the notes of `selection` span, as the selection frame shows them, or
/// `None` when it holds no note. Fill Area with Slide fills this rather than the raw drag.
fn notes_bounds(chart: &Chart, selection: &Selection) -> Option<commands::Region> {
    selection
        .iter()
        .filter_map(|object| match object {
            Object::Note(path) => path.get(&chart.notes),
            _ => None,
        })
        .flat_map(|note| {
            let mut stack = vec![note];
            std::iter::from_fn(move || {
                let note = stack.pop()?;
                stack.extend(&note.children);
                Some(commands::Region {
                    lanes: (note.x, note.x + note.width),
                    ticks: (note.tick, note.tick),
                })
            })
        })
        .reduce(|a, b| commands::Region {
            lanes: (a.lanes.0.min(b.lanes.0), a.lanes.1.max(b.lanes.1)),
            ticks: (a.ticks.0.min(b.ticks.0), a.ticks.1.max(b.ticks.1)),
        })
}

fn select_marquee_notes(
    chart: &Chart,
    filter: NoteFilter,
    region: commands::Region,
    each: bool,
) -> Selection {
    commands::select_region(chart, |kind| filter.shows(kind), region, each)
}

/// The note brush's ghosts, each with whether it is marked red.
type BrushGhosts = Rc<[(timeline::GhostNote, bool)]>;

/// What a note brush stamp lands on.
enum BrushBlocking {
    /// Nothing.
    Free,
    /// Short notes only, by root index; the brush may replace them.
    Short(Vec<usize>),
    /// A node of a HOLD or SLIDE, which the brush never replaces.
    Long,
}

/// What the note brush `stamp` lands on in `chart`: a TAP, ExTAP, FLICK or DAMAGE, or a node of
/// a HOLD or SLIDE other than a control point, at its tick with a lane in common.
fn brush_blocking(chart: &Chart, stamp: &brush::Stamp) -> BrushBlocking {
    let meets = |note: &Note| {
        note.tick.0 == stamp.tick && note.x < stamp.x + stamp.width && stamp.x < note.x + note.width
    };
    let mut short = Vec::new();
    for (index, root) in chart.notes.iter().enumerate() {
        if matches!(
            root.kind,
            NoteKind::Tap | NoteKind::ExTap | NoteKind::Flick | NoteKind::Damage
        ) {
            if meets(root) {
                short.push(index);
            }
            continue;
        }
        if !matches!(root.kind, NoteKind::Hold | NoteKind::Slide) {
            continue;
        }
        let node = |note: &&Note| {
            !matches!(note.long_attribute, LongAttribute::Control | LongAttribute::CurveControl) && meets(note)
        };
        if iter::once(root)
            .chain(&root.children)
            .any(|note| node(&note))
        {
            return BrushBlocking::Long;
        }
    }
    if short.is_empty() {
        BrushBlocking::Free
    } else {
        BrushBlocking::Short(short)
    }
}

/// The kind and AIR direction a brush ghost of `note_type` is drawn as.
fn ghost_look(note_type: NoteType) -> (NoteKind, chunithm_fumen::model::Direction) {
    use chunithm_fumen::model::Direction;
    match note_type {
        NoteType::Tap => (NoteKind::Tap, Direction::None),
        NoteType::ExTap => (NoteKind::ExTap, Direction::None),
        NoteType::Flick => (NoteKind::Flick, Direction::None),
        NoteType::Hold => (NoteKind::Hold, Direction::None),
        NoteType::Slide | NoteType::SlideStep => (NoteKind::Slide, Direction::None),
        NoteType::AirUp => (NoteKind::Air, Direction::Up),
        NoteType::AirUpLeft => (NoteKind::Air, Direction::UpLeft),
        NoteType::AirUpRight => (NoteKind::Air, Direction::UpRight),
        NoteType::AirDown => (NoteKind::Air, Direction::Down),
        NoteType::AirDownLeft => (NoteKind::Air, Direction::DownLeft),
        NoteType::AirDownRight => (NoteKind::Air, Direction::DownRight),
        NoteType::AirHold => (NoteKind::AirHold, Direction::None),
        NoteType::AirSlide | NoteType::AirSlideControl => (NoteKind::AirSlide, Direction::None),
        NoteType::AirCrush | NoteType::AirCrushControl => (NoteKind::AirCrush, Direction::None),
        NoteType::Damage => (NoteKind::Damage, Direction::None),
        NoteType::Click => (NoteKind::Click, Direction::None),
    }
}

/// Picks the first chart file (`.mgxc`, `.ugc`, or `.sus`) from a list of dropped paths.
fn dropped_chart_path(paths: &[PathBuf]) -> Option<PathBuf> {
    paths
        .iter()
        .find(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    extension.eq_ignore_ascii_case(CHART_EXTENSION)
                        || extension.eq_ignore_ascii_case(UGC_EXTENSION)
                        || extension.eq_ignore_ascii_case("sus")
                })
        })
        .cloned()
}

/// Reads a chart by file extension (`.c2s`, `.mgcf`, `.ugc`, `.sus`, or `.mgxc`) and reports
/// whether it was imported rather than opened as a native `.mgxc` document.
fn read_chart(path: &Path) -> Result<(Chart, bool), FormatError> {
    let bytes = fs::read(path)?;
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    match extension.as_deref() {
        Some("c2s") => c2s::parse(&String::from_utf8_lossy(&bytes)).map(|chart| (chart, true)),
        Some("mgcf") => mgcf::read(&String::from_utf8_lossy(&bytes)).map(|chart| (chart, true)),
        Some("ugc") => ugc::read(&bytes).map(|import| (import.chart, true)),
        Some("sus") => sus::read(&bytes).map(|import| (import.chart, true)),
        _ => mgxc::read(&bytes).map(|chart| (chart, false)),
    }
}

const AUDIO_EXTENSIONS: &[&str] = &["wav", "ogg", "mp3", "flac", "m4a"];
const JACKET_EXTENSIONS: &[&str] = &["dds", "png", "jpg", "jpeg", "webp"];

fn find_sibling_asset(
    directory: &Path,
    stem: &str,
    preferred: &[&str],
    extensions: &[&str],
) -> Option<PathBuf> {
    let entries: Vec<PathBuf> = fs::read_dir(directory)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
        })
        .collect();
    if entries.is_empty() {
        return None;
    }
    if !stem.is_empty()
        && let Some(hit) = entries.iter().find(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(stem))
        })
    {
        return Some(hit.clone());
    }
    for name in preferred {
        if let Some(hit) = entries.iter().find(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(name))
        }) {
            return Some(hit.clone());
        }
    }
    if entries.len() == 1 {
        return entries.into_iter().next();
    }
    None
}

/// Hydrates an opened or imported chart with full metadata, audio (`bgm_file`), jacket art, and
/// matching CHUNITHM stage (when a sibling `Music.xml` is present alongside a `.c2s` file).
///
/// For imported charts (which open untitled with `self.path = None`), relative `#WAVE`/`#JACKET`
/// paths are resolved to absolute paths so playback and HUD jacket rendering work immediately.
#[expect(
    clippy::too_many_lines,
    reason = "hydrates Music.xml, sibling audio/jacket, and ID3 tags in one pass"
)]
fn hydrate_chart_assets(
    chart: &mut Chart,
    path: &Path,
    imported: bool,
    chunithm_data_directory: &str,
) -> Option<String> {
    let directory = path.parent();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let mut matched_stage = None;

    let title_missing = |t: &str| {
        let s = t.trim();
        s.is_empty() || s.eq_ignore_ascii_case("untitled")
    };

    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("c2s"))
        && let Some(folder) = directory
        && let Some(song) = chunithm_data::music::parse_music_xml_directory(folder)
    {
        if title_missing(&chart.metadata.title) {
            chart.metadata.title.clone_from(&song.title);
        }
        if chart.metadata.sort_key.is_empty() {
            chart.metadata.sort_key.clone_from(&song.sort_name);
        }
        if chart.metadata.artist.is_empty() {
            chart.metadata.artist.clone_from(&song.artist);
        }
        if chart.metadata.genre.is_empty() {
            chart.metadata.genre.clone_from(&song.genre);
        }
        if chart.metadata.song_id.is_empty() {
            chart.metadata.song_id = format!("{:04}", song.number);
        }
        if chart.metadata.we_attribute.is_empty() {
            chart.metadata.we_attribute.clone_from(&song.we_tag);
        }
        if let Some(fumen) = song
            .fumens
            .iter()
            .find(|f| f.c2s_path.file_name() == path.file_name())
            .or_else(|| song.fumens.first())
        {
            chart.metadata.difficulty = fumen.difficulty;
            chart.metadata.play_level.clone_from(&fumen.level_text);
            chart.metadata.chart_constant = fumen.chart_constant;
        }
        if chart.metadata.jacket.is_empty()
            && let Some(jacket) = &song.jacket_path
        {
            chart.metadata.jacket = jacket.to_string_lossy().into_owned();
        }
        matched_stage =
            chunithm_field::catalog_for_directory(chunithm_data_directory).and_then(|catalog| {
                catalog
                    .find_stage_by_number_id(song.stage_number_id)
                    .map(|s| s.id.clone())
            });
        if chart.metadata.bgm_file.is_empty()
            && let Some(roots) =
                chunithm_data::resolve_chunithm_roots(Path::new(chunithm_data_directory))
            && let Some(awb) = chunithm_data::installation::resolve_cue_awb(&roots, song.cue_id)
        {
            chart.metadata.bgm_file = awb.to_string_lossy().into_owned();
        }
    }

    if let Some(folder) = directory {
        let resolved_bgm = if chart.metadata.bgm_file.is_empty() {
            find_sibling_asset(
                folder,
                stem,
                &["bgm", "music", "audio", "song"],
                AUDIO_EXTENSIONS,
            )
        } else {
            let p = Path::new(&chart.metadata.bgm_file);
            if p.is_absolute() {
                p.is_file().then(|| p.to_path_buf())
            } else {
                let candidate = folder.join(p);
                if candidate.is_file() {
                    Some(candidate)
                } else {
                    find_sibling_asset(
                        folder,
                        stem,
                        &["bgm", "music", "audio", "song"],
                        AUDIO_EXTENSIONS,
                    )
                }
            }
        };
        if let Some(audio) = resolved_bgm {
            if imported || chart.metadata.bgm_file.is_empty() {
                chart.metadata.bgm_file = audio.to_string_lossy().into_owned();
            }
            if title_missing(&chart.metadata.title) || chart.metadata.artist.is_empty() {
                let tags = lumina_audio::read_tags(&audio);
                if title_missing(&chart.metadata.title)
                    && let Some(title) = tags.title
                {
                    chart.metadata.title = title;
                }
                if chart.metadata.artist.is_empty()
                    && let Some(artist) = tags.artist
                {
                    chart.metadata.artist = artist;
                }
            }
        }

        let resolved_jacket = if chart.metadata.jacket.is_empty() {
            find_sibling_asset(
                folder,
                stem,
                &["jacket", "cover", "bg", "art"],
                JACKET_EXTENSIONS,
            )
        } else {
            let p = Path::new(&chart.metadata.jacket);
            if p.is_absolute() {
                p.is_file().then(|| p.to_path_buf())
            } else {
                let candidate = folder.join(p);
                if candidate.is_file() {
                    Some(candidate)
                } else {
                    find_sibling_asset(
                        folder,
                        stem,
                        &["jacket", "cover", "bg", "art"],
                        JACKET_EXTENSIONS,
                    )
                }
            }
        };
        if let Some(jacket) = resolved_jacket
            && (imported || chart.metadata.jacket.is_empty())
        {
            chart.metadata.jacket = jacket.to_string_lossy().into_owned();
        }
    }

    if title_missing(&chart.metadata.title) && !stem.is_empty() {
        stem.clone_into(&mut chart.metadata.title);
    }

    matched_stage
}

/// Adds the `(lane, tick)` of the begin and end of every `SLIDE` and `AIR-SLIDE` among `notes`
/// and their children, except those in `hidden`, to `ends`.
fn slide_ends(notes: &[Note], hidden: &[ObjectId], ends: &mut Vec<(i32, i32)>) {
    for note in notes {
        if matches!(note.kind, NoteKind::Slide | NoteKind::AirSlide)
            && note.long_attribute == LongAttribute::Begin
            && !hidden.contains(&note.id)
            && let Some(end) = note.children.last()
        {
            ends.extend([(note.x, note.tick.0), (end.x, end.tick.0)]);
        }
        slide_ends(&note.children, hidden, ends);
    }
}

/// Writes `bytes` to `path`. When `path` already exists, it is overwritten in place so the inode
/// and desktop file-manager identity stay intact (preventing a duplicate/new item from appearing
/// on Desktop); otherwise a temporary sibling is written and renamed atomically.
pub(crate) fn replace_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.exists() {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(path)?;
        file.write_all(bytes)?;
        return file.sync_all();
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = PathBuf::from(temporary);
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        // Nothing more can be done about a file that could not be written.
        fs::remove_file(&temporary).ok();
    }
    written
}

/// Computes the `bgm_file` string to store for `audio_path`: relative to `chart_path`'s folder
/// when inside it, or the full path otherwise so playback works even before the chart is saved.
pub(super) fn stored_bgm_path(chart_path: Option<&Path>, audio_path: &Path) -> String {
    chart_path
        .and_then(Path::parent)
        .and_then(|directory| audio_path.strip_prefix(directory).ok())
        .map_or_else(
            || audio_path.to_string_lossy().into_owned(),
            |relative| relative.to_string_lossy().into_owned(),
        )
}

/// Writes MusicBrainz Picard / audio metadata `tags` into `metadata`, returning how many fields were
/// updated. Missing tags leave the existing fields untouched.
pub(super) fn apply_tags_to_metadata(
    metadata: &mut chunithm_fumen::model::ChartMetadata,
    audio_path: Option<&Path>,
    tags: &MusicTags,
    fallback_stem_if_untitled: bool,
) -> usize {
    let mut updated = 0;
    if let Some(title) = &tags.title {
        metadata.title.clone_from(title);
        updated += 1;
    } else if fallback_stem_if_untitled
        && (metadata.title.is_empty() || metadata.title == UNTITLED_TITLE)
        && let Some(stem) = audio_path.and_then(Path::file_stem)
    {
        metadata.title = stem.to_string_lossy().into_owned();
        updated += 1;
    }
    if let Some(sort_key) = &tags.sort_key {
        metadata.sort_key.clone_from(sort_key);
        updated += 1;
    }
    if let Some(artist) = &tags.artist {
        metadata.artist.clone_from(artist);
        updated += 1;
    }
    if let Some(genre) = &tags.genre {
        metadata.genre.clone_from(genre);
        updated += 1;
    }
    if let Some(copyright) = &tags.copyright {
        metadata.copyright.clone_from(copyright);
        updated += 1;
    }
    if let Some(license) = &tags.license {
        metadata.license.clone_from(license);
        updated += 1;
    }
    if let Some(comment) = &tags.comment {
        metadata.comment.clone_from(comment);
        updated += 1;
    }
    if let Some(bpm) = tags.bpm {
        metadata.main_bpm = bpm;
        updated += 1;
    }
    updated
}

/// If `chart` still has only the untouched default 120 BPM event at tick 0, updates it to `bpm`.
pub(super) fn update_default_bpm_event(chart: &mut Chart, bpm: f64) {
    if let [only] = chart.events.bpm_changes.as_mut_slice()
        && only.tick == Tick(0)
        && (only.bpm - DEFAULT_BPM).abs() < BPM_TOLERANCE
    {
        only.bpm = bpm;
    }
}

/// Writes `audio_path` and `tags` (from MusicBrainz Picard / audio metadata) into `chart`.
fn apply_imported_music(
    chart: &mut Chart,
    chart_path: Option<&Path>,
    audio_path: &Path,
    tags: &MusicTags,
) {
    chart.metadata.bgm_file = stored_bgm_path(chart_path, audio_path);
    apply_tags_to_metadata(&mut chart.metadata, Some(audio_path), tags, true);
    if let Some(bpm) = tags.bpm {
        update_default_bpm_event(chart, bpm);
    }
}

/// `path` with `.mgxc` added when it has no extension, as the Save As dialog adds the default
/// extension of the document template.
fn with_chart_extension(path: PathBuf) -> PathBuf {
    with_extension(path, CHART_EXTENSION)
}

/// `path` with `extension` added when it has no extension.
fn with_extension(path: PathBuf, extension: &str) -> PathBuf {
    if path.extension().is_some() {
        path
    } else {
        path.with_extension(extension)
    }
}

/// Suggested folder and file name for File > Export / Export As (`FUN_1400de740`).
fn export_suggestion_for(
    export_path: Option<&Path>,
    document_path: Option<&Path>,
    untitled: &str,
) -> (PathBuf, String) {
    if let Some(path) = export_path {
        let folder = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        let name = path.file_name().map_or_else(
            || format!("{untitled}.{UGC_EXTENSION}"),
            |n| n.to_string_lossy().into_owned(),
        );
        return (folder, name);
    }
    if let Some(path) = document_path {
        let folder = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        let stem = path
            .file_stem()
            .map_or_else(|| untitled.to_owned(), |s| s.to_string_lossy().into_owned());
        return (folder, format!("{stem}.{UGC_EXTENSION}"));
    }
    (PathBuf::from("."), format!("{untitled}.{UGC_EXTENSION}"))
}

/// Whether `a` and `b` name the same file.
fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// File > New window (`FUN_1400ea590`): starts this program again, with no chart and the
/// position of a window 15 pixels right of and below this one on the command line.
///
/// Margrete keeps the new window inside the monitor's work area; the platform layer only
/// reports the whole display, so that is used instead. Like Margrete, it reports nothing if
/// the program cannot be started; the error goes to standard error.
fn open_new_window(window: &Window, context: &App) {
    let bounds = window.bounds();
    let edges = |b: Bounds<Pixels>| {
        let (origin, corner) = (b.origin, b.bottom_right());
        (
            f32::from(origin.x) as i32,
            f32::from(origin.y) as i32,
            f32::from(corner.x) as i32,
            f32::from(corner.y) as i32,
        )
    };
    let area = window.display(context).map(|display| {
        let (_, _, right, bottom) = edges(display.bounds());
        (right, bottom)
    });
    let position = command_line::new_window_position(edges(bounds), area);
    let started = std::env::current_exe().and_then(|program| {
        std::process::Command::new(program)
            .args(command_line::position_arguments(position))
            .spawn()
    });
    match started {
        // Reap the child when it exits, so it does not linger as a zombie.
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(error) => eprintln!("Cannot start a new window: {error}"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn game_modes_route_files_and_restore_ids() {
        use super::Game;
        assert_eq!(Game::ALL, [Game::Chunithm, Game::Sekai]);
        for (file, mode) in [
            ("chart.c2s", Game::Chunithm),
            ("chart.MGXC", Game::Chunithm),
            ("chart.ugc", Game::Chunithm),
            ("chart.mgcf", Game::Chunithm),
            ("chart.usc", Game::Sekai),
            ("chart.json", Game::Sekai),
            ("chart.gz", Game::Sekai),
            ("chart.scp", Game::Sekai),
            ("LevelData", Game::Sekai),
        ] {
            assert_eq!(Game::for_path(Path::new(file)), mode);
            assert_eq!(Game::ALL[mode.setting() as usize], mode);
        }
        // Legacy INI values 2 (UMIGURI) and 3 (Sonolus) migrate cleanly.
        assert_eq!(Game::from_setting(0), Game::Chunithm);
        assert_eq!(Game::from_setting(1), Game::Sekai);
        assert_eq!(Game::from_setting(2), Game::Chunithm);
        assert_eq!(Game::from_setting(3), Game::Sekai);
    }

    use gpui::{Keystroke, Modifiers};

    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{
        Carry, Command, Stretch, accelerator, apply_imported_music, cursor_stepped,
        export_suggestion_for, new_chart, replace_file, snap_stepped, with_chart_extension,
        with_extension,
    };
    use crate::layout::{Layout, ViewState, bottom_margin};

    fn keystroke(key: &str, typed: Option<&str>, control: bool, shift: bool) -> Keystroke {
        let modifiers = Modifiers {
            control,
            shift,
            ..Modifiers::default()
        };
        Keystroke {
            modifiers,
            key: key.into(),
            key_char: typed.map(Into::into),
        }
    }

    #[test]
    fn a_new_chart_gets_a_new_song_id_of_mgc_and_32_upper_case_hex_digits() {
        let id = new_chart("").metadata.song_id;
        let digits = id.strip_prefix("MGC").expect("the id starts with MGC");
        assert_eq!(digits.len(), 32);
        assert!(
            digits
                .chars()
                .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase() && c.is_ascii_hexdigit())
        );
        assert_ne!(id, new_chart("").metadata.song_id);
    }

    #[test]
    fn a_new_chart_is_by_the_default_notes_designer() {
        assert_eq!(new_chart("Designer").metadata.designer, "Designer");
    }

    #[test]
    fn accelerators_need_their_exact_modifiers() {
        assert_eq!(
            accelerator(&keystroke("delete", None, false, false)),
            Some(57632)
        );
        assert_eq!(
            accelerator(&keystroke("delete", None, true, false)),
            Some(32995)
        );
        assert_eq!(
            accelerator(&keystroke("delete", None, false, true)),
            Some(32824)
        );
        assert_eq!(accelerator(&keystroke("z", None, true, false)), Some(57643));
        assert_eq!(
            accelerator(&keystroke("z", Some("z"), false, false)),
            Some(32944)
        );
        assert_eq!(accelerator(&keystroke("z", Some("Z"), false, true)), None);
        assert_eq!(accelerator(&keystroke("w", Some("w"), false, false)), None);
        assert_eq!(
            accelerator(&keystroke("1", Some("1"), true, false)),
            Some(32790)
        );
        assert_eq!(
            accelerator(&keystroke("4", Some("4"), true, false)),
            Some(32837)
        );
        assert_eq!(
            accelerator(&keystroke("1", Some("1"), false, false)),
            Some(32793)
        );
        assert_eq!(
            accelerator(&keystroke("8", Some("8"), false, false)),
            Some(32800)
        );
        assert_eq!(
            accelerator(&keystroke("0", Some("0"), false, false)),
            Some(32802)
        );
        assert_eq!(
            accelerator(&keystroke("i", Some("i"), false, false)),
            Some(32811)
        );
        // E (and P), D and A on their own pick the Pen, Eraser and Attribute tools; Ctrl+A stays
        // Select All.
        assert_eq!(
            accelerator(&keystroke("p", Some("p"), false, false)),
            Some(32790)
        );
        assert_eq!(
            accelerator(&keystroke("e", Some("e"), false, false)),
            Some(32790)
        );
        assert_eq!(
            accelerator(&keystroke("d", Some("d"), false, false)),
            Some(32792)
        );
        assert_eq!(
            accelerator(&keystroke("a", Some("a"), false, false)),
            Some(32837)
        );
        assert_eq!(
            accelerator(&keystroke("s", Some("s"), false, false)),
            Some(32791)
        );
        assert_eq!(
            accelerator(&keystroke("2", Some("2"), true, false)),
            Some(32791)
        );
        assert_eq!(
            accelerator(&keystroke("a", Some("a"), true, false)),
            Some(57642)
        );
    }

    #[test]
    fn unhandled_edit_variants_do_nothing() {
        // FUN_1400df6c0 and FUN_1400df380 receive these IDs but act only on Delete, Select All and Unselect.
        for id in [32995, 32824, 32949, 32950] {
            assert!(Command::from_id(id).is_none(), "{id}");
        }
    }

    #[test]
    fn copy_events_is_copy() {
        // Both reach FUN_1400df1c0 through the message map, which does not tell them apart.
        assert_eq!(Command::from_id(32924), Command::from_id(57634));
        assert_eq!(Command::from_id(57634), Some(Command::Copy));
        assert_eq!(
            Command::from_id(32826),
            Some(Command::Paste { flipped: true })
        );
    }

    #[test]
    fn character_accelerators_match_the_typed_character() {
        assert_eq!(
            accelerator(&keystroke("/", Some("/"), false, false)),
            Some(32933)
        );
        assert_eq!(
            accelerator(&keystroke("7", Some("/"), false, true)),
            Some(32933)
        );
        assert_eq!(accelerator(&keystroke("/", Some("/"), true, false)), None);
    }

    #[test]
    fn the_cursor_moves_by_the_current_snap_and_the_view_follows_it_near_an_edge() {
        // Zoom level 0, 600 pixels high: ticks 0 to 6000 with the scroll position at 480.
        let layout = Layout::new(ViewState {
            width: 800,
            height: 600,
            zoom: 0,
            scroll: 480,
            extended_field: false,
        });
        let margin = bottom_margin(0);
        assert_eq!(
            cursor_stepped(960, true, 480, &layout, margin),
            (1440, None)
        );
        assert_eq!(
            cursor_stepped(960, true, 240, &layout, margin),
            (1200, None)
        );
        assert_eq!(
            cursor_stepped(960, false, 120, &layout, margin),
            (840, None)
        );
        assert_eq!(
            cursor_stepped(5040, true, 480, &layout, margin),
            (5520, Some(5040))
        );
        assert_eq!(
            cursor_stepped(960, false, 480, &layout, margin),
            (480, Some(0))
        );
        assert_eq!(
            cursor_stepped(240, false, 480, &layout, margin),
            (0, Some(-480))
        );
    }

    #[test]
    fn the_wheel_steps_through_the_snaps_and_stops_at_the_ends() {
        assert_eq!(snap_stepped(240, true), 320);
        assert_eq!(snap_stepped(320, true), 480);
        assert_eq!(snap_stepped(480, true), 640);
        assert_eq!(snap_stepped(640, true), 640);
        assert_eq!(snap_stepped(240, false), 160);
        assert_eq!(snap_stepped(1, false), 1);
        // A snap that is not in the list moves to its neighbor in the list.
        assert_eq!(snap_stepped(96, true), 120);
        assert_eq!(snap_stepped(96, false), 80);
    }

    #[test]
    fn stretch_scale_follows_the_handle_until_it_crosses_the_anchor() {
        use super::{Chart, FrameHandle, Rc, Selection};

        let make = |handle: FrameHandle| Stretch {
            base_chart: Rc::new(Chart::default()),
            base_selection: Selection::default(),
            tick_span: (480, 960),
            lane_span: Some((2, 10)),
            field_lanes: (0, 16),
            handle,
            scale_x: 1.0,
            scale_y: 1.0,
        };
        // Vertical top handle (anchor = 480).
        let mut top = make(FrameHandle::Top);
        assert_eq!(top.anchor_tick(), 480);
        assert!(top.update(6.0, 1440, 1440, false, false));
        assert!((top.scale_y - 2.0).abs() < 1e-4);
        assert!(top.update(6.0, 600, 600, false, false));
        assert!((top.scale_y - 0.25).abs() < 1e-4);
        // At or below the first tick the scale stays where it was.
        assert!(!top.update(6.0, 480, 480, false, false));
        assert!((top.scale_y - 0.25).abs() < 1e-4);

        // Vertical bottom handle (anchor = 960).
        let mut bottom = make(FrameHandle::Bottom);
        assert_eq!(bottom.anchor_tick(), 960);
        assert!(bottom.update(6.0, 0, 0, false, false));
        assert!((bottom.scale_y - 2.0).abs() < 1e-4);
        assert!(bottom.update(6.0, 840, 840, false, false));
        assert!((bottom.scale_y - 0.25).abs() < 1e-4);
        assert!(!bottom.update(6.0, 960, 960, false, false));
        assert!((bottom.scale_y - 0.25).abs() < 1e-4);

        // The dragged edge snaps by default, Alt drags it smoothly, and a snapped tick that
        // collapses onto the anchor falls back to the raw one.
        let mut edge = make(FrameHandle::Top);
        assert!(edge.update(6.0, 1450, 1440, false, false));
        assert!((edge.scale_y - 2.0).abs() < 1e-4);
        assert!(edge.update(6.0, 1450, 1440, false, true));
        assert!((edge.scale_y - 970.0 / 480.0).abs() < 1e-4);
        assert!(edge.update(6.0, 600, 480, false, false));
        assert!((edge.scale_y - 0.25).abs() < 1e-4);

        // Horizontal right handle widens from [2, 10] -> [2, 14] (1.5x) and clamps at field edge 16.
        let mut right = make(FrameHandle::Right);
        assert!((right.anchor_lane() - 2.0).abs() < 1e-6);
        assert!(right.update(14.0, 720, 720, false, false));
        assert!((right.scale_x - 1.5).abs() < 1e-4);
        assert!((right.scale_y - 1.0).abs() < 1e-4);
        assert!(right.update(25.0, 720, 720, false, false));
        assert!((right.scale_x - 1.75).abs() < 1e-4);

        // Corner handle with Shift locks aspect ratio to the dominant axis.
        let mut corner = make(FrameHandle::TopRight);
        assert!(corner.update(14.0, 1080, 1080, true, false));
        assert!((corner.scale_x - 1.5).abs() < 1e-4);
        assert!((corner.scale_y - 1.5).abs() < 1e-4);
    }

    /// Nearest multiple of 120, a 1/16 grid at 480 ticks a beat.
    fn sixteenths(tick: i32) -> i32 {
        (tick + 60).div_euclid(120) * 120
    }

    #[test]
    fn carry_stays_in_the_field_and_above_tick_zero() {
        // Notes on lanes 2 to 6 whose first tick is 480, grabbed at lane 3.5 and tick 960.
        let carry = Carry {
            start: (3.5, 960),
            lanes: (-2.0, 10.0),
            first: 480,
            by: (0, 0),
        };
        assert_eq!(carry.to((5.9, 1200), sixteenths).by, (2, 240));
        assert_eq!(carry.to((0.0, 0), sixteenths).by, (-2, -480));
        assert_eq!(carry.to((15.0, 960), sixteenths).by, (10, 0));
        // Lanes are cut toward zero, so the selection moves once the pointer is a whole lane away.
        assert_eq!(carry.to((2.6, 960), sixteenths).by, (0, 0));
    }

    #[test]
    fn carry_lands_off_grid_art_on_the_grid() {
        // Traced art starting at tick 500, off the 1/16 grid.
        let carry = Carry {
            start: (3.0, 970),
            lanes: (-2.0, 10.0),
            first: 500,
            by: (0, 0),
        };
        // Within the grab's grid cell it stays put, so a click does not move it.
        assert_eq!(carry.to((3.0, 1000), sixteenths).by, (0, 0));
        // Past it, the first tick lands on the grid: 500 + 140 = 640 snaps to 600.
        assert_eq!(carry.to((3.0, 1110), sixteenths).by, (0, 100));
        assert_eq!(carry.to((3.0, 850), sixteenths).by, (0, -140));
        assert_eq!(carry.to((3.0, 0), sixteenths).by, (0, -500));
    }

    #[test]
    fn save_as_adds_the_chart_extension_only_when_there_is_none() {
        assert_eq!(
            with_chart_extension(PathBuf::from("a/song")),
            Path::new("a/song.mgxc")
        );
        assert_eq!(
            with_chart_extension(PathBuf::from("a/song.txt")),
            Path::new("a/song.txt")
        );
        assert_eq!(
            with_extension(PathBuf::from("a/song"), "ugc"),
            Path::new("a/song.ugc")
        );
        assert_eq!(
            with_extension(PathBuf::from("a/song.ugc"), "ugc"),
            Path::new("a/song.ugc")
        );
    }

    #[test]
    fn export_suggestion_prefers_last_export_then_chart_stem_then_untitled() {
        assert_eq!(
            export_suggestion_for(
                Some(Path::new("/tmp/out/my.ugc")),
                Some(Path::new("/a/b.mgxc")),
                "Untitled"
            ),
            (PathBuf::from("/tmp/out"), "my.ugc".into())
        );
        assert_eq!(
            export_suggestion_for(None, Some(Path::new("/a/song.mgxc")), "Untitled"),
            (PathBuf::from("/a"), "song.ugc".into())
        );
        assert_eq!(
            export_suggestion_for(None, None, "Untitled"),
            (PathBuf::from("."), "Untitled.ugc".into())
        );
    }

    #[test]
    fn chart_property_export_transform_and_timeline_commands_map_from_ids() {
        for id in [
            32776, 32783, 32901, 32904, 32830, 32843, 32844, 32845, 32846, 32848, 32941, 33023,
            32948, 33053, 32850,
        ] {
            assert!(
                Command::from_id(id).is_some(),
                "command id {id} should be mapped"
            );
        }
    }

    #[test]
    fn import_music_sets_path_and_applies_picard_tags() {
        let mut chart = new_chart("");
        let tags = lumina_audio::MusicTags {
            title: Some("Freedom Dive".into()),
            sort_key: Some("FREEDOM DIVE".into()),
            artist: Some("xi".into()),
            genre: Some("ORIGINAL".into()),
            bpm: Some(222.22),
            copyright: Some("(C) 2012 xi".into()),
            license: Some("CC BY-NC".into()),
            comment: Some("Picard tagged".into()),
        };
        apply_imported_music(
            &mut chart,
            Some(Path::new("/songs/fd/chart.mgxc")),
            Path::new("/songs/fd/audio.flac"),
            &tags,
        );
        assert_eq!(chart.metadata.bgm_file, "audio.flac");
        assert_eq!(chart.metadata.title, "Freedom Dive");
        assert_eq!(chart.metadata.sort_key, "FREEDOM DIVE");
        assert_eq!(chart.metadata.artist, "xi");
        assert_eq!(chart.metadata.genre, "ORIGINAL");
        assert_eq!(chart.metadata.main_bpm, 222.22);
        assert_eq!(chart.events.bpm_changes[0].bpm, 222.22);
        assert_eq!(chart.metadata.copyright, "(C) 2012 xi");
        assert_eq!(chart.metadata.license, "CC BY-NC");
        assert_eq!(chart.metadata.comment, "Picard tagged");

        // Unsaved chart or music outside the chart's folder stores the full path and falls back to stem.
        let mut unsaved = new_chart("");
        apply_imported_music(
            &mut unsaved,
            None,
            Path::new("/music/My Track.flac"),
            &lumina_audio::MusicTags::default(),
        );
        assert_eq!(unsaved.metadata.bgm_file, "/music/My Track.flac");
        assert_eq!(unsaved.metadata.title, "My Track");
    }

    #[test]
    fn a_saved_file_replaces_the_old_one_and_leaves_nothing_else() {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/test-scratch/replace-file");
        fs::remove_dir_all(&folder).ok();
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("chart.mgxc");
        fs::write(&path, b"old").unwrap();
        replace_file(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        // A folder that is not there fails and creates nothing.
        assert!(replace_file(&folder.join("missing/chart.mgxc"), b"new").is_err());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn file_prompts_turn_away_the_types_the_original_filters_out() {
        use std::path::Path;
        for name in ["chart.mgxc", "chart.MGCF", "chart.ugc", "chart.sus"] {
            assert!(
                super::has_extension(Path::new(name), &super::CHART_FILES),
                "{name}"
            );
        }
        for name in ["chart.mgxc.bak", "chart.txt", "chart", "chart.mp3"] {
            assert!(
                !super::has_extension(Path::new(name), &super::CHART_FILES),
                "{name}"
            );
        }
        assert!(super::has_extension(
            Path::new("song.FLAC"),
            &super::MUSIC_FILES
        ));
        assert!(super::has_extension(
            Path::new("art.jpeg"),
            &super::IMAGE_FILES
        ));
        assert!(super::has_extension(
            Path::new("logo.svg"),
            &super::OUTLINE_FILES
        ));
        let message = super::wrong_type(Path::new("/charts/a.txt"), &super::CHART_FILES);
        assert!(
            message.contains(".mgxc") && message.contains("a.txt"),
            "{message}"
        );
    }

    #[test]
    fn dropped_chart_path_picks_mgxc_ugc_or_sus() {
        let paths = vec![
            PathBuf::from("/music/song.flac"),
            PathBuf::from("/charts/Test.MGXC"),
            PathBuf::from("/charts/other.ugc"),
        ];
        assert_eq!(
            super::dropped_chart_path(&paths),
            Some(PathBuf::from("/charts/Test.MGXC"))
        );
        assert_eq!(
            super::dropped_chart_path(&[PathBuf::from("/music/song.mp3")]),
            None
        );
        assert_eq!(
            super::dropped_chart_path(&[PathBuf::from("/charts/a.sus")]),
            Some(PathBuf::from("/charts/a.sus"))
        );
    }

    #[test]
    fn select_all_selects_notes_only_and_excludes_events() {
        use lumina_editing::Object;
        use chunithm_fumen::model::{
            BpmChange, LongAttribute, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange,
            Tick, TimeSignature,
        };

        let mut chart = new_chart("");
        chart
            .notes
            .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4));
        chart
            .notes
            .push(Note::new(NoteKind::ExTap, LongAttribute::None, Tick(960), 4, 4));
        chart.events.bpm_changes.push(BpmChange {
            id: ObjectId::new(),
            tick: Tick(480),
            bpm: 180.0,
        });
        chart.events.time_signatures.push(TimeSignature {
            id: ObjectId::new(),
            bar: 2,
            numerator: 3,
            denominator: 4,
        });
        chart.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: 0,
            tick: Tick(480),
            speed: 1.5,
        });
        chart.events.note_speeds.push(NoteSpeedChange {
            id: ObjectId::new(),
            tick: Tick(480),
            duration: 0,
            speed: 1.25,
        });

        let filter = crate::note_filter::NoteFilter::default();
        assert!(
            filter.events(),
            "default filter enables events in Visible Notes"
        );

        let selected = super::select_all_notes(&chart, filter);
        assert_eq!(
            selected.iter().count(),
            2,
            "Ctrl+A must select only notes, never BPM/TimeSig/HiSpeed/TIL"
        );
        assert!(selected.iter().all(|object| matches!(object, Object::Note(_))));

        // Drag-select spanning well outside the note highway takes only the notes.
        let wide = super::commands::Region {
            lanes: (-32, 48),
            ticks: (Tick(0), Tick(4000)),
        };
        let dragged = super::select_marquee_notes(&chart, filter, wide, false);
        assert_eq!(dragged.iter().count(), 2, "the notes of the region");
        assert!(dragged.iter().all(|object| matches!(object, Object::Note(_))));
    }

    #[test]
    fn control_up_down_steps_by_fixed_480_ticks() {
        assert_eq!(super::CURSOR_KEY_STEP, 480);
        let layout = Layout::new(ViewState {
            width: 800,
            height: 600,
            zoom: 2,
            scroll: 0,
            extended_field: false,
        });
        let margin = bottom_margin(2);
        assert_eq!(
            cursor_stepped(0, true, super::CURSOR_KEY_STEP, &layout, margin),
            (480, None)
        );
        assert_eq!(
            cursor_stepped(960, false, super::CURSOR_KEY_STEP, &layout, margin),
            (480, None)
        );
    }

    #[test]
    fn ghost_look_maps_types() {
        use chunithm_fumen::model::{Direction, NoteKind};

        use crate::pen::NoteType;

        assert_eq!(
            super::ghost_look(NoteType::Tap),
            (NoteKind::Tap, Direction::None)
        );
        assert_eq!(
            super::ghost_look(NoteType::AirDownRight),
            (NoteKind::Air, Direction::DownRight)
        );
        assert_eq!(
            super::ghost_look(NoteType::SlideStep),
            (NoteKind::Slide, Direction::None)
        );
    }

    #[test]
    fn slide_judging_area_command_maps_from_id_33051() {
        assert_eq!(
            Command::from_id(33051),
            Some(Command::ToggleSlideJudgingArea)
        );
    }

    #[test]
    fn snap_preset_anchor_aligns_with_grid_lines_cell_centers_dividers_and_sub_cells() {
        use super::{PresetAlign, snap_preset_anchor};

        // GridLine (default) snaps cleanly to every integer lane line (both 2-lane cell centers
        // 1,3,5,7,9,11,13,15 and bright cell dividers 2,4,6,8,10,12,14) without .5 drift.
        assert_eq!(
            snap_preset_anchor(8.35, 510, 240, PresetAlign::GridLine, false),
            (8.0, 480)
        );
        assert_eq!(
            snap_preset_anchor(7.65, 510, 240, PresetAlign::GridLine, false),
            (8.0, 480)
        );
        assert_eq!(
            snap_preset_anchor(7.2, 510, 240, PresetAlign::GridLine, false),
            (7.0, 480)
        );
        assert_eq!(
            snap_preset_anchor(0.01, -50, 240, PresetAlign::GridLine, false),
            (1.0, 0)
        );
        assert_eq!(
            snap_preset_anchor(16.9, 960, 240, PresetAlign::GridLine, false),
            (15.0, 960)
        );

        // CellCenter nails the 2-lane major cell centers (faint center lines): 1, 3, 5, 7, 9, 11, 13, 15.
        assert_eq!(
            snap_preset_anchor(0.2, 480, 240, PresetAlign::CellCenter, false),
            (1.0, 480)
        );
        assert_eq!(
            snap_preset_anchor(6.8, 480, 240, PresetAlign::CellCenter, false),
            (7.0, 480)
        );
        assert_eq!(
            snap_preset_anchor(8.1, 480, 240, PresetAlign::CellCenter, false),
            (9.0, 480)
        );
        assert_eq!(
            snap_preset_anchor(15.9, 480, 240, PresetAlign::CellCenter, false),
            (15.0, 480)
        );

        // Divider nails bright 2-lane cell dividers: 2, 4, 6, 8, 10, 12, 14.
        assert_eq!(
            snap_preset_anchor(7.4, 480, 240, PresetAlign::Divider, false),
            (8.0, 480)
        );
        assert_eq!(
            snap_preset_anchor(6.2, 480, 240, PresetAlign::Divider, false),
            (6.0, 480)
        );

        // SubCellCenter nails exact 1-lane sub-cell midpoints (k + 0.5).
        assert_eq!(
            snap_preset_anchor(7.12, 510, 240, PresetAlign::SubCellCenter, false),
            (7.5, 480)
        );
        assert_eq!(
            snap_preset_anchor(8.88, 510, 240, PresetAlign::SubCellCenter, false),
            (8.5, 480)
        );

        // FieldCenter always locks to exact center of the 16-lane field (8.0).
        assert_eq!(
            snap_preset_anchor(2.3, 1000, 480, PresetAlign::FieldCenter, false),
            (8.0, 960)
        );

        // Placed Heart at cell center (7.0), divider/field center (8.0), and sub-cell (7.5)
        // matches the crosshair anchor center identically.
        for anchor in [7.0_f32, 7.5, 8.0, 9.0] {
            let halves = crate::air_shapes::build(
                crate::air_shapes::Shape::Heart,
                crate::air_shapes::Place {
                    lane: f64::from(anchor),
                    tick: 480,
                    length: 1920,
                    snap: 240,
                    width: 1,
                    extended: false,
                },
            );
            let top = halves[0][0];
            let placed_center = f64::from(top.x) + f64::from(top.width) * 0.5;
            assert!(
                (placed_center - f64::from(anchor)).abs() < 1e-6,
                "anchor={anchor}, placed={placed_center}"
            );
        }
    }

    #[test]
    fn read_chart_imports_c2s_sus_mgcf_ugc_and_mgxc() {
        use super::{mgcf, mgxc, read_chart, ugc};

        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../../target/test_read_chart_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&directory);

        let verify_autoplay = |label: &str, chart: &chunithm_fumen::model::Chart| {
            let compiled = chunithm_fumen::playback::CompiledChart::compile(chart, false, true);
            let mut engine = chunithm_play::PlaySession::new(&compiled);
            let settings = lumina_play_settings::PlaySettings::default();
            let input = chunithm_play::InputState::default();
            let end_time = compiled.prefix_max_end_time.last().copied().unwrap_or(0.0) + 1.0;
            let mut t = -0.1;
            while t <= end_time {
                let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
                t += 1.0 / 60.0;
            }
            assert_eq!(engine.summary.miss, 0, "{label} had misses");
            assert_eq!(
                engine.summary.score, 1_010_000,
                "{label} did not score 1,010,000 AJ"
            );
        };

        // 1. CHUNITHM `.c2s`
        let c2s_path = directory.join("test.c2s");
        std::fs::write(
            &c2s_path,
            "VERSION\t1.08.00\t1.08.00\nBPM_DEF\t180.0\t180.0\t180.0\t180.0\nMET_DEF\t4\t4\nRESOLUTION\t384\n\nBPM\t0\t0\t180.0\nTAP\t1\t0\t4\t4\n",
        )
        .unwrap();
        let (c2s_chart, imported) = read_chart(&c2s_path).expect("read .c2s");
        assert!(imported);
        assert_eq!(c2s_chart.notes.len(), 1);
        verify_autoplay(".c2s", &c2s_chart);

        // 2. SUS `.sus`
        let sus_path = directory.join("test.sus");
        std::fs::write(&sus_path, "#BPM01:180\n#00008:01\n#00114:14\n").unwrap();
        let (sus_chart, imported) = read_chart(&sus_path).expect("read .sus");
        assert!(imported);
        assert_eq!(sus_chart.notes.len(), 1);
        verify_autoplay(".sus", &sus_chart);

        // 3. Margrete `.mgcf`
        let mgcf_path = directory.join("test.mgcf");
        std::fs::write(&mgcf_path, mgcf::write(&c2s_chart)).unwrap();
        let (mgcf_chart, imported) = read_chart(&mgcf_path).expect("read .mgcf");
        assert!(imported);
        assert_eq!(mgcf_chart.notes.len(), 1);
        verify_autoplay(".mgcf", &mgcf_chart);

        // 4. UMIGURI `.ugc`
        let ugc_path = directory.join("test.ugc");
        std::fs::write(&ugc_path, ugc::write(&c2s_chart, false)).unwrap();
        let (ugc_chart, imported) = read_chart(&ugc_path).expect("read .ugc");
        assert!(imported);
        assert_eq!(ugc_chart.notes.len(), 1);
        verify_autoplay(".ugc", &ugc_chart);

        // 5. Native `.mgxc`
        let mgxc_path = directory.join("test.mgxc");
        std::fs::write(&mgxc_path, mgxc::write(&c2s_chart)).unwrap();
        let (mgxc_chart, imported) = read_chart(&mgxc_path).expect("read .mgxc");
        assert!(!imported);
        assert_eq!(mgxc_chart.notes.len(), 1);
        verify_autoplay(".mgxc", &mgxc_chart);

        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn import_format_extensions_and_routing_match_every_format() {
        use super::{ImportFormat, has_extension};
        use std::path::Path;

        assert!(has_extension(
            Path::new("song.c2s"),
            ImportFormat::Chunithm.extensions()
        ));
        assert!(!has_extension(
            Path::new("song.sus"),
            ImportFormat::Chunithm.extensions()
        ));

        assert!(has_extension(
            Path::new("chart.sus"),
            ImportFormat::Sus.extensions()
        ));
        assert!(!has_extension(
            Path::new("chart.c2s"),
            ImportFormat::Sus.extensions()
        ));

        for extension in ["usc", "sus", "json", "gz"] {
            let p = format!("chart.{extension}");
            assert!(
                has_extension(Path::new(&p), ImportFormat::Sekai.extensions()),
                "Sekai should accept {p}"
            );
        }
        assert!(!has_extension(
            Path::new("chart.c2s"),
            ImportFormat::Sekai.extensions()
        ));

        for extension in ["json", "gz", "scp"] {
            let p = format!("level.{extension}");
            assert!(
                has_extension(Path::new(&p), ImportFormat::Sonolus.extensions()),
                "Sonolus should accept {p}"
            );
            assert!(
                crate::sekai::is_level(Path::new(&p)),
                "is_level should route {p} to SEKAI/Sonolus"
            );
        }
        assert!(crate::sekai::is_level(Path::new("LevelData")));
        assert!(crate::sekai::is_level(Path::new("chart.usc")));
        assert!(!has_extension(
            Path::new("level.c2s"),
            ImportFormat::Sonolus.extensions()
        ));

        for extension in ["mgxc", "mgcf", "ugc"] {
            let p = format!("chart.{extension}");
            assert!(
                has_extension(Path::new(&p), ImportFormat::Umiguri.extensions()),
                "Umiguri should accept {p}"
            );
        }
        assert!(!has_extension(
            Path::new("chart.scp"),
            ImportFormat::Umiguri.extensions()
        ));
    }

    #[test]
    fn hydrate_chart_assets_loads_metadata_audio_and_dds_jacket() {
        use super::{hydrate_chart_assets, read_chart};
        use crate::shell::panes::decode_jacket_texture;

        let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../../target/test_hydrate_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();

        let dds_path = directory.join("jacket.dds");
        let dds_bytes = include_bytes!("../../../umiguri/assets/textures/txSlideBg.dds");
        std::fs::write(&dds_path, dds_bytes).unwrap();
        let decoded = decode_jacket_texture(&dds_path).expect("decode .dds jacket");
        assert!(decoded.width > 0 && decoded.height > 0);

        let bgm_path = directory.join("bgm.wav");
        std::fs::write(&bgm_path, b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x44\xac\x00\x00\x88\x58\x01\x00\x02\x00\x10\x00data\x00\x00\x00\x00").unwrap();

        let c2s_path = directory.join("0001_03.c2s");
        std::fs::write(
            &c2s_path,
            "VERSION\t1.13.00\t1.13.00\nBPM_DEF\t150.000\t150.000\t150.000\t150.000\nMET_DEF\t4\t4\nBPM\t0\t0\t150.000\nTAP\t1\t0\t4\t4\n",
        )
        .unwrap();
        std::fs::write(
            directory.join("Music.xml"),
            r"<MusicData>
                <dataName>music0001</dataName>
                <name><id>1</id><str>Test Song</str></name>
                <sortName>TESTSONG</sortName>
                <artistName><id>1</id><str>Test Artist</str></artistName>
                <genreNames><list><StringID><id>0</id><str>ORIGINAL</str></StringID></list></genreNames>
                <jaketFile><path>jacket.dds</path></jaketFile>
                <stageName><id>12</id><str>Stage</str></stageName>
                <cueFileName><id>1</id><str>music0001</str></cueFileName>
                <fumens>
                    <MusicFumenData>
                        <type><id>3</id><str>MASTER</str></type>
                        <enable>true</enable>
                        <file><path>0001_03.c2s</path></file>
                        <level>14</level>
                        <levelDecimal>60</levelDecimal>
                    </MusicFumenData>
                </fumens>
            </MusicData>",
        )
        .unwrap();

        let (mut c2s_chart, imported) = read_chart(&c2s_path).expect("read .c2s");
        assert!(imported);
        hydrate_chart_assets(&mut c2s_chart, &c2s_path, imported, "");
        assert_eq!(c2s_chart.metadata.title, "Test Song");
        assert_eq!(c2s_chart.metadata.artist, "Test Artist");
        assert_eq!(c2s_chart.metadata.play_level, "14+");
        assert_eq!(
            c2s_chart.metadata.difficulty,
            chunithm_fumen::model::Difficulty::Master
        );
        assert_eq!(std::path::Path::new(&c2s_chart.metadata.jacket), dds_path);
        assert_eq!(std::path::Path::new(&c2s_chart.metadata.bgm_file), bgm_path);

        let sus_path = directory.join("custom.sus");
        std::fs::write(
            &sus_path,
            "#TITLE \"SUS Track\"\n#ARTIST \"SUS Artist\"\n#PLAYLEVEL 13+\n#WAVE \"bgm.wav\"\n#JACKET \"jacket.dds\"\n#BPM01: 120\n#00008: 01\n#00114: 14\n",
        )
        .unwrap();
        let (mut sus_chart, imported) = read_chart(&sus_path).expect("read .sus");
        assert!(imported);
        hydrate_chart_assets(&mut sus_chart, &sus_path, imported, "");
        assert_eq!(sus_chart.metadata.title, "SUS Track");
        assert_eq!(sus_chart.metadata.artist, "SUS Artist");
        assert_eq!(sus_chart.metadata.play_level, "13+");
        assert_eq!(std::path::Path::new(&sus_chart.metadata.bgm_file), bgm_path);
        assert_eq!(std::path::Path::new(&sus_chart.metadata.jacket), dds_path);

        let _ = std::fs::remove_dir_all(&directory);
    }
}
