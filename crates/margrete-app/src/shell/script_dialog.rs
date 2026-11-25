//! Dialog 514, "Script SLIDE", which Insert > Script SLIDE and the Zigzag SLIDE command open.
//!
//! The dialog lists the scripts of `scripts/slide`, shows a control for each `variable` entry of
//! the chosen script's header in a scrolling panel, and runs the script's `main` again whenever a
//! control changes (`FUN_14003d7f0`). The preview draws the SLIDE the last successful run gave
//! (`FUN_1400b8320`); Insert adds it at the cursor (`FUN_1400e05c0`, `FUN_1400c5a30`). The layout
//! is the template's in dialog units; the panel rows, the preview and the colors were measured on
//! the original running under Wine (`docs/rendering.md` §8, Script SLIDE dialog).

// Rust guideline compliant 2026-10-09

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ContentMask, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, PromptLevel, Rgba, ScrollDelta, ScrollWheelEvent, Size, WeakEntity, Window, WindowBackgroundAppearance, WindowBounds,
    WindowDecorations, WindowKind, WindowOptions, canvas, div, fill, point, prelude::*, px, quad, rgb, rgba, size,
};
use margrete_edit::insert::{SlidePoint, insert_slide_points};
use margrete_edit::{NotePath, Object};
use margrete_model::Tick;
use margrete_script::{BEAT_DIVISIONS, Beat, Element, Script, ScriptRunner, Track, VariableKind, beat_value};

use super::Shell;
use super::bookmark_dialog::mnemonic;
use super::menubar::{BAR, MENU_BORDER, TEXT, frame, runs};
use super::snap_dialog::{
    ARROW, CAPTION, COMBO_HEIGHT, EDIT_LINE, Edit, FIELD, FOCUS, LIST_COLORS, LIST_ENTRY, LIST_HOT, THICK, dlu_x, dlu_y,
    edit_line, render_caption,
};
use crate::i18n;

/// Title of the dialog (template 514).
fn caption() -> &'static str {
    i18n::dialog(514, "Script SLIDE")
}
/// The message box the dialog shows instead of opening when the folder has no scripts
/// (`FUN_14003df50`). It is a literal in the code, not a resource, so it stays English.
const NO_SCRIPTS: &str = "No scripts loaded";

/// Size of the client area in pixels, measured under Wine. The template's 463 × 214 dialog units
/// give 810 × 374; the window Wine shows is 808 wide (the caption's close glyph confirms it).
const CLIENT: (f32, f32) = (808.0, 373.0);
/// Left, top and width in dialog units of the "Script:" label, its height being 8.
const SCRIPT_LABEL_AT: (i32, i32, i32, i32) = (12, 6, 72, 8);
/// Left, top and width in dialog units of the script combo box (1073).
const SCRIPT_COMBO_AT: (i32, i32, i32) = (12, 18, 246);
/// Left, top, width and height in dialog units of the variables panel (1074).
const PANEL_AT: (i32, i32, i32, i32) = (12, 36, 246, 144);
/// Left and top in dialog units of the "Preview:" label.
const PREVIEW_LABEL_AT: (i32, i32) = (270, 6);
/// Left, top, width and height in dialog units of the preview (1014).
const PREVIEW_AT: (i32, i32, i32, i32) = (270, 18, 180, 162);
/// Left and top in dialog units of the Insert (`IDOK`) and Close (`IDCANCEL`) buttons, and their
/// size.
const INSERT_AT: (i32, i32) = (342, 192);
const CLOSE_AT: (i32, i32) = (402, 192);
const BUTTON_SIZE: (i32, i32) = (50, 14);
/// Height of a static label line.
const LABEL_HEIGHT: f32 = 14.0;

/// Heights of the panel rows of a `track`, `beat` and `check` variable (`FUN_1400948d0`).
const TRACK_ROW: i32 = 34;
const BEAT_ROW: i32 = 38;
const CHECK_ROW: i32 = 34;
/// Left of a row's control from the panel's left edge; its label starts at the edge.
const CONTROL_LEFT: f32 = 155.0;

/// Width of a trackbar; it fills its row.
const TRACKBAR_WIDTH: f32 = 229.0;
/// Background of a trackbar.
const TRACKBAR_FILL: u32 = 0x00_0000;
/// Left, top, width and height of the channel within the trackbar.
const CHANNEL: (f32, f32, f32, f32) = (8.0, 9.0, 213.0, 4.0);
/// Pixels the thumb and the ticks travel from the lowest to the highest position.
const TRACK_SPAN: i64 = 203;
/// Left of the first tick and the top and height of the ticks, within the trackbar.
const TICKS: (f32, f32, f32) = (13.0, 23.0, 3.0);
/// Left at the lowest position, top, width and height of the thumb, within the trackbar.
const THUMB: (f32, f32, f32, f32) = (8.0, 2.0, 9.0, 21.0);
/// Border and fill of the channel, the ticks, and the border and fill of the thumb.
const CHANNEL_COLORS: (u32, u32) = (0x42_4242, 0x38_3838);
const TICK: u32 = 0x70_7070;
const THUMB_COLORS: (u32, u32) = (0x70_7070, 0x4d_4d4d);
/// Left from the panel's edge, top, width and height of the static that shows a track's value.
const VALUE_AT: (f32, f32, f32, f32) = (384.0, 8.0, 30.0, 18.0);

/// Top and height of the measures and numerator fields, the colors of their two-pixel border
/// (outside first) and the space left of their text.
const SPIN_AT: (f32, f32) = (5.0, 24.0);
const SPIN_BORDER: (u32, u32) = (0x42_4242, 0x1f_1f1f);
const SPIN_TEXT: f32 = 6.0;
/// Left from the panel's edge and width of the measures field, the colon after it, the
/// numerator field, the slash and the division combo box.
const MEASURES_AT: (f32, f32) = (155.0, 78.0);
const COLON_AT: (f32, f32) = (235.0, 30.0);
const NUMERATOR_AT: (f32, f32) = (265.0, 58.0);
const SLASH_AT: (f32, f32) = (325.0, 10.0);
const DIVISION_AT: (f32, f32) = (335.0, 60.0);
/// Width of an up-down control at the right end of a field, and where its halves meet.
const UPDOWN_WIDTH: f32 = 16.0;
const UPDOWN_SPLIT: f32 = 12.0;
/// Rows of the up-down control: the up half, the line between the halves and the down half, as
/// top and height within the field.
const UPDOWN_UP: (f32, f32) = (1.0, 10.0);
const UPDOWN_LINE: (f32, f32) = (11.0, 2.0);
const UPDOWN_DOWN: (f32, f32) = (13.0, 10.0);
/// Runs of the arrows of an up-down control, within it.
const UP_ARROW: [(u8, u8, u8); 3] = [(8, 5, 1), (7, 6, 3), (6, 7, 5)];
const DOWN_ARROW: [(u8, u8, u8); 3] = [(6, 17, 5), (7, 18, 3), (8, 19, 1)];
/// Top of the division combo box within its row.
const DIVISION_TOP: f32 = 5.0;
/// Space left of a combo box's text, and where its arrow is from its right edge and its top.
const COMBO_TEXT: f32 = 3.0;
const COMBO_ARROW: (f32, f32) = (13.0, 10.0);

/// Left, top and height of the selected entry's highlight in a combo box, and its space from
/// the box's right edge.
const COMBO_SELECTION: (f32, f32, f32) = (3.0, 3.0, 16.0);
const COMBO_SELECTION_RIGHT: f32 = 20.0;
/// The color the dotted focus rectangle turns the highlight into: `DrawFocusRect` inverts it.
const FOCUS_DOTS: u32 = 0xcf_6905;

/// Left and top of a check box within its row, its size, and the left of its label.
const CHECK_AT: (f32, f32) = (2.0, 10.0);
const CHECK_SIZE: f32 = 13.0;
const CHECK_LABEL: f32 = 21.0;
/// Border and fill of a check box.
const CHECK_COLORS: (u32, u32) = (0x70_7070, 0x1f_1f1f);
/// Runs of the check mark of a checked box. Not measured: no capture shows a checked box.
const CHECK_MARK: [(u8, u8, u8); 8] = [(9, 3, 1), (8, 4, 2), (2, 5, 1), (7, 5, 2), (2, 6, 2), (6, 6, 2), (3, 7, 4), (4, 8, 2)];

/// Pixels a scroll bar arrow moves the panel (`FUN_140094d60`).
const SCROLL_LINE: i32 = 20;
/// Width of the panel's scroll bar and the height of its arrow buttons (Wine's light theme).
pub(super) const SCROLL_BAR: f32 = 17.0;
/// Border, fill and smoothed corners of the scroll bar's buttons and thumb, its track, and its
/// arrows.
pub(super) const SCROLL_BORDER: u32 = 0xae_aeae;
pub(super) const SCROLL_FILL: u32 = 0xfe_fefe;
pub(super) const SCROLL_TRACK: u32 = 0xf5_f5f5;
pub(super) const SCROLL_ARROW: u32 = 0x44_4444;
/// Runs of the scroll bar's up and down arrows, within their buttons.
pub(super) const SCROLL_UP: [(u8, u8, u8); 6] = [(8, 6, 1), (7, 7, 3), (6, 8, 1), (10, 8, 1), (5, 9, 1), (11, 9, 1)];
pub(super) const SCROLL_DOWN: [(u8, u8, u8); 6] = [(5, 6, 1), (11, 6, 1), (6, 7, 1), (10, 7, 1), (7, 8, 3), (8, 9, 1)];

/// Lane geometry of the preview (`FUN_1400b8320`): left and right of the field, the rows of
/// tick 480 and tick 0, and the ticks the preview spans.
const PREVIEW_LEFT: f32 = 64.0;
const PREVIEW_RIGHT: f32 = 251.0;
const PREVIEW_TOP: f32 = 20.0;
const PREVIEW_BOTTOM: f32 = 264.0;
const PREVIEW_TICKS: f32 = 480.0;
/// Number of lanes of the field.
const LANES: i32 = 16;
/// Background of the preview, its even and odd lane lines, the line of tick 0 and of tick 480.
const PREVIEW_FILL: u32 = 0x00_0000;
const LANE_LINES: (u32, u32) = (0x55_5555, 0x22_2222);
const EDGE_LINES: (u32, u32) = (0xff_0000, 0x55_5555);
/// The gradient of the SLIDE's body, from its last point to its first: the positions and the
/// colors with their alpha, `0xRRGGBBAA`.
const BODY_STOPS: [f32; 4] = [0.0, 0.375, 0.625, 1.0];
const BODY_COLORS: [u32; 4] = [0xa54f_d7ac, 0x00ff_ffac, 0x00ff_ffac, 0xd64f_afac];
/// Where GDI+ samples a pixel's coverage and color, from its top left corner.
///
/// The default `PixelOffsetModeNone` puts pixel centers on integer coordinates. Against the Wine
/// shots, sampling at 0 differs in fewer pixels than sampling at 0.5 (0.60% against 0.68%).
const PIXEL_CENTER: f32 = 0.0;
/// Half the width of the SLIDE's center line, and its color.
const CENTER_LINE: f32 = 2.0;
const CENTER_FILL: u32 = 0x00_eeff;
/// The boxes of the first and last points: the rows above the point's row, the height, the
/// radius of the corners, and the border and fill.
const BOX_ABOVE: f32 = 3.0;
const BOX_HEIGHT: f32 = 7.0;
const BOX_RADIUS: f32 = 1.5;
const BOX_COLORS: (u32, u32) = (0xcc_cccc, 0x00_33ee);
/// The mark across the first point's box: the row above the point's row and its color.
const MARK_ABOVE: f32 = 1.0;
const MARK_FILL: u32 = 0xee_eeee;
/// Share of the box the mark covers, by the point's width in lanes.
const MARK_SHARE: [f32; 17] =
    [0.0, 0.4, 0.5, 0.63, 0.69, 0.7, 0.7, 0.73, 0.75, 0.765, 0.78, 0.795, 0.81, 0.825, 0.84, 0.855, 0.87];

/// `MulDiv`: `a * b / c` rounded to the nearest, 0 when `c` is 0.
fn mul_div(a: i64, b: i64, c: i64) -> i64 {
    if c == 0 { 0 } else { (2 * a * b + c.signum() * c) / (2 * c) }
}

/// Pixels from the trackbar's first tick to the tick or thumb of position `index` of `range`.
fn track_offset(index: i64, range: i64) -> i64 {
    if range <= 0 { 0 } else { mul_div(TRACK_SPAN, index, range) }
}

/// The columns of a trackbar's ticks from its first tick, one per position, as
/// `TBS_AUTOTICKS` draws them; past [`TRACK_SPAN`] positions every column has one.
fn tick_columns(range: i64) -> Vec<i64> {
    match range {
        ..=0 => vec![0],
        _ if range >= TRACK_SPAN => (0..=TRACK_SPAN).collect(),
        _ => (0..=range).map(|index| TRACK_SPAN * index / range).collect(),
    }
}

/// The trackbar position nearest to `x`, measured from the trackbar's left edge.
fn track_position(track: &Track, x: f32) -> i32 {
    let range = i64::from(track.max) - i64::from(track.min);
    let center = f64::from(x - THUMB.0 - THUMB.2 / 2.0);
    let index = (center * range as f64 / TRACK_SPAN as f64).round() as i64;
    clamp_track(track, i64::from(track.min) + index)
}

/// `position` within the track's range, low end first, as the trackbar keeps it.
fn clamp_track(track: &Track, position: i64) -> i32 {
    i32::try_from(position.max(i64::from(track.min)).min(i64::from(track.max))).unwrap_or(track.min)
}

/// The text of a numeric field as its up-down control reads it: the number if the text is only
/// digits and it is within `0..=max`.
fn spin_value(text: &str, max: i32) -> Option<i32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse::<i32>().ok().filter(|value| (0..=max).contains(value))
}

/// The top and the length in pixels of the panel's scroll bar thumb for content `total` pixels
/// high scrolled by `scroll`, as Wine sizes it with `nPage` at the panel's height.
fn scroll_thumb(total: i32, scroll: i32) -> (i32, i32) {
    let page = panel_height();
    let track = page - 2 * SCROLL_BAR as i32;
    let length = mul_div(i64::from(track), i64::from(page), i64::from(total) + 1);
    let top = mul_div(i64::from(track) - length, i64::from(scroll), i64::from(total) + 1 - i64::from(page));
    (SCROLL_BAR as i32 + top as i32, length as i32)
}

/// The scroll position for a thumb dragged so that its top is `top` pixels below the panel's top.
fn scroll_for_thumb(total: i32, top: f32) -> i32 {
    let page = panel_height();
    let (_, length) = scroll_thumb(total, 0);
    let free = page - 2 * SCROLL_BAR as i32 - length;
    let offset = (top - SCROLL_BAR).round() as i64;
    let position = mul_div(offset, i64::from(total) + 1 - i64::from(page), i64::from(free));
    i32::try_from(position).unwrap_or(0).clamp(0, (total - page).max(0))
}

/// Height of the variables panel in pixels.
fn panel_height() -> i32 {
    dlu_y(PANEL_AT.3) as i32
}

/// The preview row of `tick` ticks after the first point.
fn preview_y(tick: i32) -> f32 {
    let share = tick as f32 / PREVIEW_TICKS;
    (1.0 - share) * PREVIEW_BOTTOM + share * PREVIEW_TOP
}

/// The preview column of the left edge of lane `lane`, which may be fractional.
fn lane_x(lane: f32) -> f32 {
    PREVIEW_LEFT + lane * (PREVIEW_RIGHT - PREVIEW_LEFT) / LANES as f32
}

/// The polygon around the points: `right` of each point going up, then `left` of each coming
/// back down. Going up stops after the first point above the preview.
fn outline(elements: &[Element], right: impl Fn(&Element) -> f32, left: impl Fn(&Element) -> f32) -> Vec<(f32, f32)> {
    let mut points = Vec::with_capacity(elements.len() * 2);
    let mut count = 0;
    for element in elements {
        let y = preview_y(element.tick);
        points.push((right(element), y));
        count += 1;
        if y < 0.0 {
            break;
        }
    }
    points.extend(elements[..count].iter().rev().map(|element| (left(element), preview_y(element.tick))));
    points
}

/// The color of the SLIDE's body at preview row `y`, for a gradient from row `from` to row `to`.
///
/// GDI+ interpolates the stops' sRGB values and repeats the gradient past its ends
/// (`WrapModeTile`, the default).
fn body_color(y: f32, from: f32, to: f32) -> Rgba {
    let share = if (to - from).abs() < f32::EPSILON { 0.0 } else { ((y - from) / (to - from)).rem_euclid(1.0) };
    let band = BODY_STOPS.windows(2).position(|stops| share < stops[1]).unwrap_or(BODY_STOPS.len() - 2);
    let t = (share - BODY_STOPS[band]) / (BODY_STOPS[band + 1] - BODY_STOPS[band]);
    let (low, high) = (rgba(BODY_COLORS[band]), rgba(BODY_COLORS[band + 1]));
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Rgba { r: mix(low.r, high.r), g: mix(low.g, high.g), b: mix(low.b, high.b), a: mix(low.a, high.a) }
}

/// One row of the variables panel, from a `variable` entry of the script's header.
#[derive(Debug, Clone)]
enum Control {
    Track { track: Track, position: i32 },
    Check { checked: bool },
    Beat { measures: Spin, numerator: Spin, division: Option<usize> },
}

impl Control {
    fn new(kind: VariableKind) -> Self {
        match kind {
            VariableKind::Track(track) => Self::Track { track, position: clamp_track(&track, i64::from(track.default)) },
            VariableKind::Check { default } => Self::Check { checked: default },
            VariableKind::Beat(beat) => Self::Beat {
                measures: Spin::new(beat.measures, Beat::MEASURES_MAX),
                numerator: Spin::new(beat.numerator, Beat::NUMERATOR_MAX),
                division: beat.initial_division_index(),
            },
        }
    }

    fn height(&self) -> i32 {
        match self {
            Self::Track { .. } => TRACK_ROW,
            Self::Check { .. } => CHECK_ROW,
            Self::Beat { .. } => BEAT_ROW,
        }
    }

    /// The value the script reads for this control.
    fn value(&self) -> i32 {
        match self {
            Self::Track { track, position } => track.value(*position),
            Self::Check { checked } => i32::from(*checked),
            Self::Beat { measures, numerator, division } => {
                beat_value(measures.position, numerator.position, division.map_or("", |index| BEAT_DIVISIONS[index]))
            }
        }
    }
}

/// A numeric field with an up-down control: its text and the position the control holds.
#[derive(Debug, Clone)]
struct Spin {
    edit: Edit,
    position: i32,
    max: i32,
}

impl Spin {
    fn new(position: i32, max: i32) -> Self {
        let position = position.clamp(0, max);
        Self { edit: Edit::selected(&position.to_string()), position, max }
    }

    /// Takes the text's number as the position if the up-down control would.
    fn sync(&mut self) {
        if let Some(value) = spin_value(&self.edit.text, self.max) {
            self.position = value;
        }
    }

    /// Steps the position by `by` within the range and writes it into the field, caret first.
    fn step(&mut self, by: i32) {
        self.sync();
        self.position = (self.position + by).clamp(0, self.max);
        self.edit = Edit::selected(&self.position.to_string());
        self.edit.move_to(0, false);
    }
}

/// The controls of the dialog that take the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    Script,
    Measures(usize),
    Numerator(usize),
    Division(usize),
    Track(usize),
    Check(usize),
    Insert,
    Close,
}

/// An open drop-down list: the combo box it belongs to and the entry under the pointer.
#[derive(Debug, Clone, Copy)]
struct OpenList {
    owner: Focus,
    hot: usize,
}

/// A drag of a trackbar's thumb or of the panel's scroll bar thumb, with where the scroll bar
/// thumb was grabbed from its top.
#[derive(Debug, Clone, Copy)]
enum Drag {
    Track(usize),
    ScrollBar(f32),
}

/// The dialog, in a window of its own that the main window waits on.
#[derive(Debug)]
pub(super) struct ScriptDialog {
    shell: WeakEntity<Shell>,
    scripts: Rc<[Script]>,
    current: usize,
    runner: ScriptRunner,
    controls: Vec<Control>,
    /// Pixels the panel is scrolled by.
    scroll: i32,
    /// The points of the last run, which Insert adds; empty after a failed run.
    elements: Vec<Element>,
    /// The points the preview draws: those of the last successful run.
    preview: Vec<Element>,
    focused: Focus,
    /// The combo box whose entry is drawn selected while it has the focus. Under Wine the
    /// dialog's combo boxes start doing so once their entry changes.
    highlight: Option<Focus>,
    list: Option<OpenList>,
    drag: Option<Drag>,
    focus: FocusHandle,
}

impl ScriptDialog {
    fn new(shell: WeakEntity<Shell>, scripts: Rc<[Script]>, initial: Option<&str>, cx: &mut Context<Self>) -> Self {
        let current = initial.and_then(|key| scripts.iter().position(|script| script.key == key)).unwrap_or(0);
        let mut dialog = Self {
            runner: ScriptRunner::new(&scripts[current].path),
            shell,
            scripts,
            current,
            controls: Vec::new(),
            scroll: 0,
            elements: Vec::new(),
            preview: Vec::new(),
            focused: Focus::Script,
            highlight: None,
            list: None,
            drag: None,
            focus: cx.focus_handle(),
        };
        dialog.build_panel();
        dialog
    }

    /// Options of the dialog's window, centered on `parent`; see [`super::snap_dialog`] for why
    /// it draws its own caption.
    fn window_options(parent: Bounds<Pixels>) -> WindowOptions {
        let size = window_size(None);
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(caption().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    /// Makes the panel's controls for the current script's variables (`FUN_1400948d0`).
    fn build_panel(&mut self) {
        let header = &self.scripts[self.current].header;
        self.controls = header.variables.iter().map(|variable| Control::new(variable.kind)).collect();
        self.scroll = 0;
    }

    /// Height of the panel's content.
    fn total_height(&self) -> i32 {
        self.controls.iter().map(Control::height).sum()
    }

    /// Top of the `row`th row within the panel's content.
    fn row_top(&self, row: usize) -> i32 {
        self.controls[..row].iter().map(Control::height).sum()
    }

    /// Runs the script with the controls' values (`FUN_14003d7f0`); a failure shows its message
    /// and leaves nothing to insert, but the preview as it was.
    fn run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let names = &self.scripts[self.current].header.variables;
        let values: Vec<(&str, i32)> =
            names.iter().zip(&self.controls).map(|(variable, control)| (variable.name.as_str(), control.value())).collect();
        match self.runner.run(values) {
            Ok(elements) => {
                self.preview.clone_from(&elements);
                self.elements = elements;
            }
            Err(error) => {
                self.elements.clear();
                drop(window.prompt(PromptLevel::Critical, error.status.text(), Some(&error.message), &["OK"], cx));
            }
        }
        cx.notify();
    }

    /// Chooses the `index`th script: a new panel and a new Lua state, then a run
    /// (`FUN_14003e330`).
    fn select_script(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index == self.current {
            return;
        }
        self.current = index;
        self.runner = ScriptRunner::new(&self.scripts[index].path);
        self.build_panel();
        self.run(window, cx);
    }

    /// Ends the dialog; with `insert`, adds the SLIDE of the last run first.
    fn finish(&mut self, insert: bool, window: &mut Window, cx: &mut Context<Self>) {
        if insert {
            let elements = self.elements.clone();
            self.shell
                .update(cx, |shell, cx| {
                    shell.insert_script_slide(&elements);
                    cx.notify();
                })
                .ok();
        }
        window.remove_window();
    }

    /// The tab stops: the script combo box, the panel's controls in order, then the buttons.
    fn tab_stops(&self) -> Vec<Focus> {
        let mut stops = vec![Focus::Script];
        for (row, control) in self.controls.iter().enumerate() {
            match control {
                Control::Track { .. } => stops.push(Focus::Track(row)),
                Control::Check { .. } => stops.push(Focus::Check(row)),
                Control::Beat { .. } => stops.extend([Focus::Measures(row), Focus::Numerator(row), Focus::Division(row)]),
            }
        }
        stops.extend([Focus::Insert, Focus::Close]);
        stops
    }

    /// Moves the focus to the next tab stop, or the previous one if `back`; a field that gets
    /// the focus has its text selected.
    fn tab(&mut self, back: bool) {
        let stops = self.tab_stops();
        let index = stops.iter().position(|&stop| stop == self.focused).unwrap_or(0);
        let count = stops.len();
        self.focused = stops[if back { (index + count - 1) % count } else { (index + 1) % count }];
        if let Some(spin) = self.spin_mut(self.focused) {
            spin.edit = Edit::selected(&spin.edit.text);
        }
    }

    /// The numeric field behind `focus`, if it is one.
    fn spin_mut(&mut self, focus: Focus) -> Option<&mut Spin> {
        match focus {
            Focus::Measures(row) | Focus::Numerator(row) => match self.controls.get_mut(row) {
                Some(Control::Beat { measures, numerator, .. }) => {
                    Some(if matches!(focus, Focus::Measures(_)) { measures } else { numerator })
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// The entries of a combo box's list.
    fn entries(&self, owner: Focus) -> Vec<String> {
        match owner {
            Focus::Script => self.scripts.iter().map(|script| script.title.clone()).collect(),
            _ => BEAT_DIVISIONS.iter().map(|&entry| entry.to_owned()).collect(),
        }
    }

    /// The entry a combo box shows.
    fn shown(&self, owner: Focus) -> Option<usize> {
        match (owner, self.controls.get(row_of(owner))) {
            (Focus::Script, _) => Some(self.current),
            (_, Some(Control::Beat { division, .. })) => *division,
            _ => None,
        }
    }

    /// Shows the `index`th entry in a combo box and acts on the change.
    fn pick(&mut self, owner: Focus, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.highlight = Some(owner);
        if owner == Focus::Script {
            self.select_script(index, window, cx);
        } else {
            if let Some(Control::Beat { division, .. }) = self.controls.get_mut(row_of(owner)) {
                *division = Some(index);
            }
            self.run(window, cx);
        }
    }

    /// Top left corner of a combo box in the client area.
    fn combo_at(&self, owner: Focus) -> (f32, f32) {
        if owner == Focus::Script {
            (dlu_x(SCRIPT_COMBO_AT.0), dlu_y(SCRIPT_COMBO_AT.1))
        } else {
            (dlu_x(PANEL_AT.0) + DIVISION_AT.0, self.row_client_top(row_of(owner)) + DIVISION_TOP)
        }
    }

    /// Top of the `row`th row in the client area, after the panel's scroll.
    fn row_client_top(&self, row: usize) -> f32 {
        dlu_y(PANEL_AT.1) + (self.row_top(row) - self.scroll) as f32
    }

    fn combo_width(owner: Focus) -> f32 {
        if owner == Focus::Script { dlu_x(SCRIPT_COMBO_AT.2) } else { DIVISION_AT.1 }
    }

    /// Closes the open drop-down list, if any, and shrinks the window back to the dialog.
    fn close_list(&mut self, window: &mut Window) {
        if self.list.take().is_some() {
            window.resize(window_size(None));
        }
    }

    /// Opens `owner`'s list under its combo box, growing the window to hold it, or closes the
    /// open list.
    fn toggle_list(&mut self, owner: Focus, window: &mut Window) {
        if self.list.is_some() {
            self.close_list(window);
            return;
        }
        self.list = Some(OpenList { owner, hot: self.shown(owner).unwrap_or(0) });
        let bottom = self.combo_at(owner).1 + COMBO_HEIGHT + self.entries(owner).len() as f32 * LIST_ENTRY.0 + 2.0;
        window.resize(window_size(Some(bottom)));
    }

    /// Closes the open list and takes its `index`th entry.
    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(list) = self.list else { return };
        self.close_list(window);
        self.focused = list.owner;
        if self.shown(list.owner) != Some(index) {
            self.pick(list.owner, index, window, cx);
        }
        cx.notify();
    }

    /// Scrolls the panel to `to`, clamped to its content (`FUN_140094d60`).
    fn scroll_to(&mut self, to: i32) {
        self.scroll = to.clamp(0, (self.total_height() - panel_height()).max(0));
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let (key, shift, alt) = (keystroke.key.as_str(), keystroke.modifiers.shift, keystroke.modifiers.alt);
        if let Some(list) = self.list {
            let last = self.entries(list.owner).len().saturating_sub(1);
            match key {
                "up" => self.list = Some(OpenList { hot: list.hot.saturating_sub(1), ..list }),
                "down" => self.list = Some(OpenList { hot: (list.hot + 1).min(last), ..list }),
                "enter" => self.choose(list.hot, window, cx),
                "escape" | "f4" => self.close_list(window),
                "tab" => {
                    self.choose(list.hot, window, cx);
                    self.tab(shift);
                }
                _ => {}
            }
            cx.notify();
            return;
        }
        let focused = self.focused;
        match (key, focused) {
            ("tab", _) => self.tab(shift),
            ("escape", _) => return self.finish(false, window, cx),
            ("enter", _) => return self.finish(focused != Focus::Close, window, cx),
            ("space", Focus::Insert | Focus::Close) => return self.finish(focused == Focus::Insert, window, cx),
            ("s", _) if alt => self.focused = Focus::Script,
            ("space", Focus::Check(row)) => self.toggle_check(row, window, cx),
            ("f4", Focus::Script | Focus::Division(_)) => self.toggle_list(focused, window),
            ("down", Focus::Script | Focus::Division(_)) if alt => self.toggle_list(focused, window),
            ("up" | "down" | "left" | "right" | "home" | "end" | "pageup" | "pagedown", Focus::Script | Focus::Division(_)) => {
                // The list shows every entry, so a page is the whole list.
                let last = self.entries(focused).len().saturating_sub(1);
                let index = match (self.shown(focused), key) {
                    (_, "home" | "pageup") => 0,
                    (_, "end" | "pagedown") => last,
                    (Some(index), "up" | "left") => index.saturating_sub(1),
                    (Some(index), _) => (index + 1).min(last),
                    (None, _) => 0,
                };
                if self.shown(focused) != Some(index) {
                    self.pick(focused, index, window, cx);
                }
            }
            (_, Focus::Script | Focus::Division(_)) => {
                // A typed character selects the next entry that begins with it.
                let Some(typed) = keystroke.key_char.as_deref().filter(|typed| !typed.is_empty()) else { return };
                let entries = self.entries(focused);
                let start = self.shown(focused).unwrap_or(entries.len() - 1);
                let typed = typed.to_lowercase();
                if let Some(index) = (1..=entries.len())
                    .map(|step| (start + step) % entries.len())
                    .find(|&index| entries[index].to_lowercase().starts_with(&typed))
                    && self.shown(focused) != Some(index)
                {
                    self.pick(focused, index, window, cx);
                }
            }
            (_, Focus::Track(row)) => self.track_key(row, key, window, cx),
            ("up" | "down", Focus::Measures(_) | Focus::Numerator(_)) => {
                if let Some(spin) = self.spin_mut(focused) {
                    spin.step(if key == "up" { 1 } else { -1 });
                }
                self.run(window, cx);
            }
            (_, Focus::Measures(_) | Focus::Numerator(_)) => {
                let typed = keystroke.key_char.clone().filter(|_| !keystroke.modifiers.control && !alt);
                let Some(spin) = self.spin_mut(focused) else { return };
                let before = spin.edit.text.clone();
                if !spin.edit.key(key, shift) {
                    // The fields take only digits (`ES_NUMBER`).
                    let Some(typed) = typed.filter(|typed| !typed.is_empty() && typed.bytes().all(|b| b.is_ascii_digit())) else {
                        return;
                    };
                    spin.edit.insert(&typed);
                }
                if spin.edit.text != before {
                    spin.sync();
                    self.run(window, cx);
                }
            }
            _ => return,
        }
        cx.notify();
    }

    /// Acts on a key pressed on the `row`th row's trackbar.
    fn track_key(&mut self, row: usize, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Control::Track { track, position }) = self.controls.get(row) else { return };
        let (track, position) = (*track, i64::from(*position));
        let page = ((i64::from(track.max) - i64::from(track.min)) / 5).max(1);
        let to = match key {
            "left" | "up" => position - 1,
            "right" | "down" => position + 1,
            "pageup" => position - page,
            "pagedown" => position + page,
            "home" => i64::from(track.min),
            "end" => i64::from(track.max),
            _ => return,
        };
        self.set_track(row, clamp_track(&track, to), window, cx);
    }

    /// Moves the `row`th row's trackbar to `to`, running the script if it moved.
    fn set_track(&mut self, row: usize, to: i32, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Control::Track { position, .. }) = self.controls.get_mut(row)
            && *position != to
        {
            *position = to;
            self.run(window, cx);
        }
    }

    fn toggle_check(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Control::Check { checked }) = self.controls.get_mut(row) {
            *checked = !*checked;
            self.run(window, cx);
        }
    }

    /// The pointer moved while a thumb is dragged.
    fn on_mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !event.dragging() {
            self.drag = None;
            return;
        }
        match self.drag {
            Some(Drag::Track(row)) => {
                let Some(Control::Track { track, .. }) = self.controls.get(row) else { return };
                let x = f32::from(event.position.x) - dlu_x(PANEL_AT.0) - CONTROL_LEFT;
                let to = track_position(track, x);
                self.set_track(row, to, window, cx);
            }
            Some(Drag::ScrollBar(grab)) => {
                let top = f32::from(event.position.y) - CAPTION.0 - dlu_y(PANEL_AT.1) - grab;
                self.scroll = scroll_for_thumb(self.total_height(), top);
                cx.notify();
            }
            None => {}
        }
    }

    /// The wheel turned over the panel: a line per notch, down for a turn toward the user
    /// (`FUN_14003fa60`).
    fn on_scroll_wheel(&mut self, event: &ScrollWheelEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.modifiers.shift || event.modifiers.control || self.total_height() <= panel_height() {
            return;
        }
        let delta = match event.delta {
            ScrollDelta::Lines(lines) => lines.y,
            ScrollDelta::Pixels(pixels) => f32::from(pixels.y),
        };
        if delta != 0.0 {
            self.scroll_to(self.scroll + if delta < 0.0 { SCROLL_LINE } else { -SCROLL_LINE });
            cx.notify();
        }
    }

    /// A press on the panel's scroll bar: an arrow moves a line, the track a page, and the thumb
    /// starts a drag.
    fn press_scroll_bar(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let y = f32::from(event.position.y) - CAPTION.0 - dlu_y(PANEL_AT.1);
        let (top, length) = scroll_thumb(self.total_height(), self.scroll);
        let page = panel_height();
        if y < SCROLL_BAR {
            self.scroll_to(self.scroll - SCROLL_LINE);
        } else if y >= page as f32 - SCROLL_BAR {
            self.scroll_to(self.scroll + SCROLL_LINE);
        } else if y < top as f32 {
            self.scroll_to(self.scroll - page);
        } else if y >= (top + length) as f32 {
            self.scroll_to(self.scroll + page);
        } else {
            self.drag = Some(Drag::ScrollBar(y - top as f32));
        }
        cx.stop_propagation();
        cx.notify();
    }
}

/// The row of a focus inside the panel, 0 for the others.
fn row_of(focus: Focus) -> usize {
    match focus {
        Focus::Measures(row) | Focus::Numerator(row) | Focus::Division(row) | Focus::Track(row) | Focus::Check(row) => row,
        _ => 0,
    }
}

/// Size of the dialog's window: the caption and the client area, and down to `list_bottom` in
/// the client area while a list is open.
fn window_size(list_bottom: Option<f32>) -> Size<Pixels> {
    let height = list_bottom.map_or(CLIENT.1, |bottom| CLIENT.1.max(bottom));
    size(px(CLIENT.0), px(CAPTION.0 + height))
}

/// A field with a two-pixel border, as the measures and numerator fields are drawn.
fn sunken(width: f32, height: f32) -> gpui::Div {
    div()
        .absolute()
        .inset_0()
        .w(px(width))
        .h(px(height))
        .bg(rgb(SPIN_BORDER.0))
        .child(div().absolute().inset(px(1.0)).bg(rgb(SPIN_BORDER.1)).child(div().absolute().inset(px(1.0)).bg(rgb(FIELD))))
}

/// A box with a one-pixel border.
fn framed(border: u32, fill: u32) -> gpui::Div {
    div().absolute().inset_0().bg(rgb(border)).child(div().absolute().inset(px(1.0)).bg(rgb(fill)))
}

impl ScriptDialog {
    /// A combo box with a drop-down list, framed thicker while it has the focus.
    fn render_combo(&self, owner: Focus, left: f32, top: f32, text: String, cx: &mut Context<Self>) -> AnyElement {
        let width = Self::combo_width(owner);
        let outline = if self.focused == owner {
            div().absolute().inset_0().border(px(THICK)).border_color(rgb(FOCUS.0)).bg(rgb(FOCUS.1))
        } else {
            div().absolute().inset_0().child(frame(MENU_BORDER, FIELD, true))
        };
        let arrow = div().absolute().left(px(width - COMBO_ARROW.0)).top(px(COMBO_ARROW.1)).children(runs(&ARROW, rgb(TEXT.0)));
        let selected = (self.focused == owner && self.highlight == Some(owner)).then(|| {
            let (left, top, height) = COMBO_SELECTION;
            let size = size(px(width - left - COMBO_SELECTION_RIGHT), px(height));
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(size.width)
                .h(size.height)
                .bg(rgb(LIST_HOT.0))
                .child(canvas(|_, _, _| {}, move |bounds, (), window, _| paint_focus_rect(bounds, window)).size_full())
        });
        let id = match owner {
            Focus::Script => usize::MAX,
            _ => row_of(owner),
        };
        div()
            .id(("script-combo", id))
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(COMBO_HEIGHT))
            .child(outline)
            .children(selected)
            .child(
                div()
                    .absolute()
                    .when(self.focused == owner && self.highlight == Some(owner), |text| text.text_color(rgb(LIST_HOT.1)))
                    .left(px(COMBO_TEXT))
                    .right(px(COMBO_ARROW.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(text),
            )
            .child(arrow)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.focused = owner;
                    this.toggle_list(owner, window);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    /// A numeric field with its up-down control at its right end.
    fn render_spin(&self, focus: Focus, spin: &Spin, (left, width): (f32, f32), cx: &mut Context<Self>) -> AnyElement {
        let focused = self.focused == focus;
        let part = |(top, height): (f32, f32), color: u32| {
            div().absolute().left(px(1.0)).right(px(1.0)).top(px(top)).h(px(height)).bg(rgb(color))
        };
        let updown = div()
            .absolute()
            .left(px(width - UPDOWN_WIDTH))
            .top_0()
            .w(px(UPDOWN_WIDTH))
            .h(px(SPIN_AT.1))
            .bg(rgb(SPIN_BORDER.0))
            .child(part(UPDOWN_UP, FIELD))
            .child(part(UPDOWN_LINE, SPIN_BORDER.1))
            .child(part(UPDOWN_DOWN, FIELD))
            .children(runs(&UP_ARROW, rgb(TEXT.0)))
            .children(runs(&DOWN_ARROW, rgb(TEXT.0)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.close_list(window);
                    let row_top = this.row_client_top(row_of(focus)) + SPIN_AT.0;
                    let up = f32::from(event.position.y) - CAPTION.0 - row_top < UPDOWN_SPLIT;
                    if let Some(spin) = this.spin_mut(focus) {
                        spin.step(if up { 1 } else { -1 });
                    }
                    this.focused = focus;
                    this.run(window, cx);
                    cx.stop_propagation();
                }),
            );
        div()
            .id(("script-spin", row_of(focus) * 2 + usize::from(matches!(focus, Focus::Numerator(_)))))
            .absolute()
            .left(px(left))
            .top(px(SPIN_AT.0))
            .w(px(width))
            .h(px(SPIN_AT.1))
            .child(sunken(width, SPIN_AT.1))
            .child(div().absolute().left(px(SPIN_TEXT)).top_0().bottom_0().flex().items_center().child(edit_line(
                &spin.edit,
                focused,
                EDIT_LINE.1,
            )))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.close_list(window);
                    this.focused = focus;
                    if let Some(spin) = this.spin_mut(focus) {
                        let end = spin.edit.text.chars().count();
                        spin.edit.move_to(end, false);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(updown)
            .into_any_element()
    }

    /// The trackbar of the `row`th row and the static with its value.
    fn render_track(row: usize, track: &Track, position: i32, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let range = i64::from(track.max) - i64::from(track.min);
        let index = i64::from(position) - i64::from(track.min);
        let thumb_left = THUMB.0 + track_offset(index, range) as f32;
        let ticks = tick_columns(range).into_iter().map(|column| {
            div().absolute().left(px(TICKS.0 + column as f32)).top(px(TICKS.1)).w(px(1.0)).h(px(TICKS.2)).bg(rgb(TICK))
        });
        let channel = div()
            .absolute()
            .left(px(CHANNEL.0))
            .top(px(CHANNEL.1))
            .w(px(CHANNEL.2))
            .h(px(CHANNEL.3))
            .child(framed(CHANNEL_COLORS.0, CHANNEL_COLORS.1));
        let thumb = div()
            .absolute()
            .left(px(thumb_left))
            .top(px(THUMB.1))
            .w(px(THUMB.2))
            .h(px(THUMB.3))
            .child(framed(THUMB_COLORS.0, THUMB_COLORS.1));
        let track = *track;
        let trackbar = div()
            .id(("script-track", row))
            .absolute()
            .left(px(CONTROL_LEFT))
            .top_0()
            .w(px(TRACKBAR_WIDTH))
            .h(px(TRACK_ROW as f32))
            .bg(rgb(TRACKBAR_FILL))
            .child(channel)
            .children(ticks)
            .child(thumb)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.close_list(window);
                    this.focused = Focus::Track(row);
                    let x = f32::from(event.position.x) - dlu_x(PANEL_AT.0) - CONTROL_LEFT;
                    let y = f32::from(event.position.y) - CAPTION.0 - this.row_client_top(row);
                    let on_thumb = (thumb_left..thumb_left + THUMB.2).contains(&x) && (THUMB.1..THUMB.1 + THUMB.3).contains(&y);
                    if on_thumb {
                        this.drag = Some(Drag::Track(row));
                    } else {
                        // A press on the channel moves a page toward the pointer.
                        let page = (range / 5).max(1);
                        let to = if x < thumb_left { i64::from(position) - page } else { i64::from(position) + page };
                        this.set_track(row, clamp_track(&track, to), window, cx);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            );
        let value = div()
            .absolute()
            .left(px(VALUE_AT.0))
            .top(px(VALUE_AT.1))
            .w(px(VALUE_AT.2))
            .h(px(VALUE_AT.3))
            .child(framed(MENU_BORDER, BAR))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .whitespace_nowrap()
                    .child(track.value(position).to_string()),
            );
        [trackbar.into_any_element(), value.into_any_element()]
    }

    /// The `row`th row of the panel: its label and its control.
    fn render_row(&self, row: usize, cx: &mut Context<Self>) -> AnyElement {
        let control = &self.controls[row];
        let height = control.height() as f32;
        let label = &self.scripts[self.current].header.variables[row].label;
        let mut line =
            div().absolute().left_0().top(px((self.row_top(row) - self.scroll) as f32)).w(px(dlu_x(PANEL_AT.2))).h(px(height));
        match control {
            Control::Track { track, position } => {
                line = line
                    .child(
                        div().absolute().left_0().top_0().h_full().flex().items_center().whitespace_nowrap().child(label.clone()),
                    )
                    .children(Self::render_track(row, track, *position, cx));
            }
            Control::Check { checked } => {
                let checked = *checked;
                let check = div()
                    .absolute()
                    .left(px(CHECK_AT.0))
                    .top(px(CHECK_AT.1))
                    .size(px(CHECK_SIZE))
                    .child(framed(CHECK_COLORS.0, CHECK_COLORS.1))
                    .when(checked, |check| check.children(runs(&CHECK_MARK, rgb(TEXT.0))));
                let text = div()
                    .absolute()
                    .left(px(CHECK_LABEL))
                    .top_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .whitespace_nowrap()
                    .child(label.clone());
                line = line.child(
                    div()
                        .id(("script-check", row))
                        .absolute()
                        .inset_0()
                        .child(check)
                        .child(text)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                this.close_list(window);
                                this.focused = Focus::Check(row);
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| this.toggle_check(row, window, cx))),
                );
            }
            Control::Beat { measures, numerator, division } => {
                let centered = |(left, width): (f32, f32), text: &'static str| {
                    div()
                        .absolute()
                        .left(px(left))
                        .w(px(width))
                        .top_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(text)
                };
                let text = division.map_or(String::new(), |index| BEAT_DIVISIONS[index].to_owned());
                line = line
                    .child(
                        div().absolute().left_0().top_0().h_full().flex().items_center().whitespace_nowrap().child(label.clone()),
                    )
                    .child(self.render_spin(Focus::Measures(row), measures, MEASURES_AT, cx))
                    .child(centered(COLON_AT, ":"))
                    .child(self.render_spin(Focus::Numerator(row), numerator, NUMERATOR_AT, cx))
                    .child(centered(SLASH_AT, "/"))
                    .child(self.render_combo(Focus::Division(row), DIVISION_AT.0, DIVISION_TOP, text, cx));
            }
        }
        line.into_any_element()
    }

    /// The panel's vertical scroll bar, drawn as Wine's light theme draws it.
    fn render_scroll_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let (top, length) = scroll_thumb(self.total_height(), self.scroll);
        let raised = |top: f32, height: f32| {
            div()
                .absolute()
                .left_0()
                .top(px(top))
                .w(px(SCROLL_BAR))
                .h(px(height))
                .rounded(px(2.0))
                .border_1()
                .border_color(rgb(SCROLL_BORDER))
                .bg(rgb(SCROLL_FILL))
        };
        let height = panel_height() as f32;
        div()
            .id("script-scroll-bar")
            .absolute()
            .left(px(dlu_x(PANEL_AT.2) - SCROLL_BAR))
            .top_0()
            .w(px(SCROLL_BAR))
            .h(px(height))
            .bg(rgb(SCROLL_TRACK))
            .child(raised(0.0, SCROLL_BAR).children(runs(&SCROLL_UP, rgb(SCROLL_ARROW))))
            .child(raised(top as f32, length as f32))
            .child(raised(height - SCROLL_BAR, SCROLL_BAR).children(runs(&SCROLL_DOWN, rgb(SCROLL_ARROW))))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.close_list(window);
                    this.press_scroll_bar(event, cx);
                }),
            )
            .into_any_element()
    }

    /// The variables panel, which scrolls when its rows are higher than it.
    fn render_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows = (0..self.controls.len()).map(|row| self.render_row(row, cx)).collect::<Vec<_>>();
        div()
            .id("script-panel")
            .absolute()
            .left(px(dlu_x(PANEL_AT.0)))
            .top(px(dlu_y(PANEL_AT.1)))
            .w(px(dlu_x(PANEL_AT.2)))
            .h(px(dlu_y(PANEL_AT.3)))
            .overflow_hidden()
            .children(rows)
            .when(self.total_height() > panel_height(), |panel| panel.child(self.render_scroll_bar(cx)))
            .on_scroll_wheel(cx.listener(Self::on_scroll_wheel))
            .into_any_element()
    }

    /// A push button, framed while it is the default button and filled lighter under the pointer.
    fn render_button(&self, insert: bool, cx: &mut Context<Self>) -> AnyElement {
        let ((left, top), label, focus) = if insert {
            (INSERT_AT, i18n::dialog(514, "Insert"), Focus::Insert)
        } else {
            (CLOSE_AT, i18n::dialog(514, "Close"), Focus::Close)
        };
        // Insert is the default button unless Close has the focus.
        let default = if insert { self.focused != Focus::Close } else { self.focused == Focus::Close };
        div()
            .id(("script-button", usize::from(insert)))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(BUTTON_SIZE.0)))
            .h(px(dlu_y(BUTTON_SIZE.1)))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(FIELD))
            .hover(|button| button.bg(rgb(FOCUS.1)))
            .when(default, |button| button.border(px(THICK)).border_color(rgb(FOCUS.0)))
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.close_list(window);
                    this.focused = focus;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.finish(insert, window, cx)))
            .into_any_element()
    }

    /// The open drop-down list under its combo box.
    fn render_list(&self, list: OpenList, cx: &mut Context<Self>) -> AnyElement {
        let (border, fill, text) = LIST_COLORS;
        let (left, top) = self.combo_at(list.owner);
        let entries = self.entries(list.owner).into_iter().enumerate().map(|(index, entry)| {
            div()
                .id(("script-entry", index))
                .h(px(LIST_ENTRY.0))
                .pl(px(LIST_ENTRY.1))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .overflow_hidden()
                .when(index == list.hot, |entry| entry.bg(rgb(LIST_HOT.0)).text_color(rgb(LIST_HOT.1)))
                .child(entry)
                .on_hover(cx.listener(move |this, &entered, _, cx| {
                    if let Some(open) = this.list.as_mut().filter(|_| entered) {
                        open.hot = index;
                        cx.notify();
                    }
                }))
                .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, window, cx| this.choose(index, window, cx)))
        });
        div()
            .id("script-list")
            .absolute()
            .left(px(left))
            .top(px(top + CAPTION.0 + COMBO_HEIGHT))
            .w(px(Self::combo_width(list.owner)))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(fill))
            .text_color(rgb(text))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(entries)
            .into_any_element()
    }
}

/// Paints the preview of `elements` into `bounds` (`FUN_1400b8320`).
fn paint_preview(bounds: Bounds<Pixels>, elements: &[Element], window: &mut Window) {
    let at = |x: f32, y: f32| bounds.origin + point(px(x), px(y));
    let rect = |x: f32, y: f32, width: f32, height: f32| Bounds { origin: at(x, y), size: size(px(width), px(height)) };
    window.paint_quad(fill(bounds, rgb(PREVIEW_FILL)));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for lane in 0..=LANES {
            let color = if lane % 2 == 0 { LANE_LINES.0 } else { LANE_LINES.1 };
            window.paint_quad(fill(rect(lane_x(lane as f32).round(), 0.0, 1.0, f32::from(bounds.size.height)), rgb(color)));
        }
        window.paint_quad(fill(rect(PREVIEW_LEFT, PREVIEW_BOTTOM, PREVIEW_RIGHT - PREVIEW_LEFT, 1.0), rgb(EDGE_LINES.0)));
        window.paint_quad(fill(rect(PREVIEW_LEFT, PREVIEW_TOP, PREVIEW_RIGHT - PREVIEW_LEFT, 1.0), rgb(EDGE_LINES.1)));
        let [first, .., last] = elements else { return };
        let lane = |element: &Element, share: f32| lane_x(element.x as f32 + share * element.width as f32);

        // GDI+ fills both polygons without smoothing. The body has a four-color linear gradient
        // from the last point's row to the first's, which GPUI's two-stop gradients cannot mix
        // in sRGB, so each row is filled in the color GDI+ gives its pixel centers.
        let height = f32::from(bounds.size.height) as i32;
        let body = outline(elements, |element| lane(element, 1.0), |element| lane(element, 0.0));
        let (from, to) = (preview_y(last.tick), preview_y(first.tick));
        let center = outline(elements, |element| lane(element, 0.5) + CENTER_LINE, |element| lane(element, 0.5) - CENTER_LINE);
        for (polygon, solid) in [(&body, None), (&center, Some(rgb(CENTER_FILL)))] {
            for row in 0..height {
                let color = solid.unwrap_or_else(|| body_color(row as f32 + PIXEL_CENTER, from, to));
                for (left, right) in spans(polygon, row as f32 + PIXEL_CENTER) {
                    window.paint_quad(fill(rect(left as f32, row as f32, (right - left) as f32, 1.0), color));
                }
            }
        }

        let paint_box = |window: &mut Window, element: &Element| {
            let width = (PREVIEW_RIGHT - PREVIEW_LEFT) * element.width as f32 / LANES as f32;
            let top = preview_y(element.tick).round() - BOX_ABOVE;
            window.paint_quad(quad(
                rect(lane(element, 0.0), top, width + 1.0, BOX_HEIGHT),
                px(BOX_RADIUS),
                rgb(BOX_COLORS.1),
                px(1.0),
                rgb(BOX_COLORS.0),
                gpui::BorderStyle::Solid,
            ));
        };
        paint_box(window, first);
        let share = MARK_SHARE[usize::try_from(first.width).unwrap_or(0).min(MARK_SHARE.len() - 1)];
        let mark_left = lane_x((1.0 - share) * first.width as f32 * 0.5 + first.x as f32).round();
        let mark_width = (PREVIEW_RIGHT - PREVIEW_LEFT) * first.width as f32 * share / LANES as f32;
        let mark_top = preview_y(first.tick).round() - MARK_ABOVE;
        window.paint_quad(fill(rect(mark_left, mark_top, mark_width, 1.0), rgb(MARK_FILL)));
        paint_box(window, last);
    });
}

/// Paints `DrawFocusRect`'s dotted frame along the edges of `bounds`: every pixel whose column
/// and row add up to an odd number.
fn paint_focus_rect(bounds: Bounds<Pixels>, window: &mut Window) {
    let (width, height) = (f32::from(bounds.size.width) as i32, f32::from(bounds.size.height) as i32);
    let edge = (0..width).flat_map(|x| [(x, 0), (x, height - 1)]).chain((1..height - 1).flat_map(|y| [(0, y), (width - 1, y)]));
    for (x, y) in edge.filter(|(x, y)| (x + y) % 2 == 1) {
        let origin = bounds.origin + point(px(x as f32), px(y as f32));
        window.paint_quad(fill(Bounds { origin, size: size(px(1.0), px(1.0)) }, rgb(FOCUS_DOTS)));
    }
}

/// The columns of the row through `y` that `polygon` covers, as pairs of the first column and
/// the column past the last. GDI+'s alternate fill mode covers a pixel when its sample point
/// ([`PIXEL_CENTER`]) lies inside an odd number of edges.
fn spans(polygon: &[(f32, f32)], y: f32) -> Vec<(i32, i32)> {
    let edges = polygon.iter().zip(polygon.iter().cycle().skip(1));
    let mut crossings: Vec<f32> = edges
        .filter(|((_, y0), (_, y1))| (*y0 <= y) != (*y1 <= y))
        .map(|((x0, y0), (x1, y1))| x0 + (y - y0) * (x1 - x0) / (y1 - y0))
        .collect();
    crossings.sort_by(f32::total_cmp);
    let column = |x: f32| (x - PIXEL_CENTER).ceil() as i32;
    crossings
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[left, right]| (column(left), column(right)))
        .filter(|(left, right)| right > left)
        .collect()
}

impl Focusable for ScriptDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ScriptDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label =
            |(left, top): (f32, f32)| div().absolute().left(px(left)).top(px(top)).h(px(LABEL_HEIGHT)).flex().items_center();
        let script_label = label((dlu_x(SCRIPT_LABEL_AT.0), dlu_y(SCRIPT_LABEL_AT.1)))
            .w(px(dlu_x(SCRIPT_LABEL_AT.2)))
            .child(mnemonic(i18n::dialog(514, "&Script:")));
        let preview_label = label((dlu_x(PREVIEW_LABEL_AT.0), dlu_y(PREVIEW_LABEL_AT.1))).child(i18n::dialog(514, "Preview:"));
        let title = self.scripts[self.current].title.clone();
        let (left, top) = self.combo_at(Focus::Script);
        let combo = self.render_combo(Focus::Script, left, top, title, cx);
        let elements = self.preview.clone();
        let preview = div()
            .absolute()
            .left(px(dlu_x(PREVIEW_AT.0)))
            .top(px(dlu_y(PREVIEW_AT.1)))
            .w(px(dlu_x(PREVIEW_AT.2)))
            .h(px(dlu_y(PREVIEW_AT.3)))
            .child(canvas(|_, _, _| {}, move |bounds, (), window, _| paint_preview(bounds, &elements, window)).size_full());
        let client = div()
            .relative()
            .w(px(CLIENT.0))
            .h(px(CLIENT.1))
            .bg(rgb(BAR))
            .child(script_label)
            .child(combo)
            .child(self.render_panel(cx))
            .child(preview_label)
            .child(preview)
            .child(self.render_button(true, cx))
            .child(self.render_button(false, cx));
        div()
            .id("script-dialog")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .text_color(rgb(TEXT.0))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.drag = None))
            // A press anywhere else in the window closes the open list, which takes the mouse.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.close_list(window);
                    cx.notify();
                }),
            )
            .child(render_caption(caption(), |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .children(self.list.map(|list| self.render_list(list, cx)))
    }
}

impl Shell {
    /// Opens the Script SLIDE dialog centered on `window` with the script keyed `initial`
    /// selected, or the first one (`FUN_1400e05c0`). Without scripts it only says so.
    pub(super) fn open_script_dialog(&mut self, initial: Option<&'static str>, window: &mut Window, cx: &mut Context<Self>) {
        if self.scripts.is_empty() {
            drop(window.prompt(PromptLevel::Critical, NO_SCRIPTS, None, &["OK"], cx));
            return;
        }
        let shell = cx.entity().downgrade();
        let scripts = Rc::clone(&self.scripts);
        let opened = cx.open_window(ScriptDialog::window_options(window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| {
                // The first run happens once the window is up, so that an error can be shown.
                cx.defer_in(window, |this: &mut ScriptDialog, window, cx| this.run(window, cx));
                ScriptDialog::new(shell, scripts, initial, cx)
            });
            window.focus(&dialog.focus_handle(cx));
            dialog
        });
        let Ok(handle) = opened else { return };
        if let Ok(dialog) = handle.entity(cx) {
            cx.observe_release(&dialog, |this, _, cx| {
                this.dialog = None;
                cx.notify();
            })
            .detach();
        }
        self.dialog = Some(super::DialogWindow(handle.into()));
    }

    /// Adds the SLIDE through `elements` at the cursor on the current timeline as one undo step
    /// and selects its notes (`FUN_1400e05c0`). Fewer than two points add nothing; the original
    /// crashes there.
    fn insert_script_slide(&mut self, elements: &[Element]) {
        let points: Vec<SlidePoint> =
            elements.iter().map(|element| SlidePoint { x: element.x, width: element.width, offset: element.tick }).collect();
        let (cursor, timeline) = (self.cursor, self.timeline);
        let mut begin: Option<NotePath> = None;
        super::record(&mut self.history, &mut self.chart, &mut self.links, |chart| {
            begin = insert_slide_points(chart, &points, Tick(cursor), timeline);
        });
        let Some(begin) = begin else { return };
        self.selection.clear();
        self.selection.insert(Object::Note(begin.clone()));
        for child in 0..points.len() - 1 {
            self.selection.insert(Object::Note(begin.child(child)));
        }
    }

    /// Closes the open list of the Script SLIDE dialog `dialog`, if it is that dialog.
    pub(super) fn close_script_list(dialog: gpui::AnyWindowHandle, cx: &mut App) {
        if let Some(script) = dialog.downcast::<ScriptDialog>() {
            script
                .update(cx, |dialog, window, cx| {
                    dialog.close_list(window);
                    cx.notify();
                })
                .ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_template_maps_to_the_pixels_measured_under_wine() {
        assert_eq!((dlu_x(SCRIPT_COMBO_AT.0), dlu_y(SCRIPT_COMBO_AT.1), dlu_x(SCRIPT_COMBO_AT.2)), (21.0, 32.0, 431.0));
        assert_eq!((dlu_y(PANEL_AT.1), dlu_y(PANEL_AT.3)), (63.0, 252.0));
        assert_eq!(
            (dlu_x(PREVIEW_AT.0), dlu_y(PREVIEW_AT.1), dlu_x(PREVIEW_AT.2), dlu_y(PREVIEW_AT.3)),
            (473.0, 32.0, 315.0, 284.0)
        );
        assert_eq!((dlu_x(INSERT_AT.0), dlu_y(INSERT_AT.1), dlu_x(CLOSE_AT.0)), (599.0, 336.0, 704.0));
    }

    #[test]
    fn trackbar_ticks_and_thumb_follow_the_measured_columns() {
        // Zigzag's division slider, 1 to 8 at 4: ticks 29 pixels apart, thumb 87 right.
        assert_eq!(tick_columns(7), [0, 29, 58, 87, 116, 145, 174, 203]);
        assert_eq!(track_offset(3, 7), 87);
        // Past 203 positions every column has a tick; an empty range has one.
        assert_eq!(tick_columns(500).len(), 204);
        assert_eq!(tick_columns(0), [0]);
        let track = Track { min: -15, max: 15, default: 0, pow2: false };
        assert_eq!(track_position(&track, THUMB.0 + THUMB.2 / 2.0), -15);
        assert_eq!(track_position(&track, 1000.0), 15);
        assert_eq!(clamp_track(&Track { min: 5, max: 1, default: 0, pow2: false }, 3), 1);
    }

    #[test]
    fn the_scroll_bar_thumb_matches_wine() {
        // Curve's rows are 276 high: a 198-pixel thumb under the up arrow.
        assert_eq!(scroll_thumb(276, 0), (17, 198));
        assert_eq!(scroll_for_thumb(276, 17.0), 0);
        assert_eq!(scroll_for_thumb(276, 1000.0), 24);
    }

    #[test]
    fn a_field_takes_only_numbers_in_range() {
        assert_eq!(spin_value("12", 999), Some(12));
        assert_eq!(spin_value("1000", 999), None);
        assert_eq!(spin_value("", 999), None);
        assert_eq!(spin_value("1a", 999), None);
        let mut spin = Spin::new(998, 999);
        spin.step(1);
        spin.step(1);
        assert_eq!((spin.position, spin.edit.text.as_str()), (999, "999"));
        spin.edit = Edit::selected("abc");
        spin.step(-1);
        assert_eq!(spin.position, 998);
    }

    #[test]
    fn the_outline_stops_after_the_first_point_above_the_preview() {
        let element = |x, tick| Element { x, width: 2, tick };
        let elements = [element(0, 0), element(1, 480), element(2, 600), element(3, 960)];
        let points = outline(&elements, |e| e.x as f32 + 10.0, |e| e.x as f32);
        let ys: Vec<f32> = points.iter().map(|&(_, y)| y).collect();
        assert_eq!(ys.len(), 6);
        assert_eq!(points[0], (10.0, PREVIEW_BOTTOM));
        assert_eq!(points[1], (11.0, PREVIEW_TOP));
        assert!(ys[2] < 0.0);
        assert_eq!(points[3..].iter().map(|&(x, _)| x).collect::<Vec<_>>(), [2.0, 1.0, 0.0]);
    }

    #[test]
    fn spans_cover_the_pixel_centers_inside_the_polygon() {
        let square = [(1.0, 0.0), (4.0, 0.0), (4.0, 3.0), (1.0, 3.0)];
        assert_eq!(spans(&square, 1.5), [(1, 4)]);
        assert_eq!(spans(&square, 3.5), []);
        // Two overlapping squares leave their overlap empty, as the alternate mode does.
        let twice = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0), (2.0, 0.0), (6.0, 0.0), (6.0, 2.0), (0.0, 2.0)];
        assert_eq!(spans(&twice, 1.0), [(0, 2), (4, 6)]);
    }

    #[test]
    fn the_body_gradient_mixes_srgb_values_like_gdi_plus() {
        // Zigzag's row 86 under Wine is 1e8aa4 over black, a quarter of the way to cyan; GDI+
        // rounds a level or two differently.
        let color = body_color(86.5, PREVIEW_TOP, PREVIEW_BOTTOM);
        let measured = [(color.r, 0x1e_u8), (color.g, 0x8a), (color.b, 0xa4)];
        assert!(measured.iter().all(|&(channel, level)| (channel * color.a * 255.0 - f32::from(level)).abs() <= 2.0));
        assert_eq!(body_color(PREVIEW_TOP, PREVIEW_TOP, PREVIEW_BOTTOM), rgba(BODY_COLORS[0]));
        assert_eq!(body_color(10.0, 10.0, 10.0), rgba(BODY_COLORS[0]));
        assert_eq!(lane_x(16.0), PREVIEW_RIGHT);
        assert_eq!(preview_y(240), f32::midpoint(PREVIEW_TOP, PREVIEW_BOTTOM));
    }
}
