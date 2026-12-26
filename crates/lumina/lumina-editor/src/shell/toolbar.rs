//! The toolbar rows under the menu bar, the status bar, and the switch between the CHUNITHM and
//! Project SEKAI editors.
//!
//! Each game has its own rows, built from the same controls. While the Project SEKAI editor is
//! shown the command row holds its file and history actions, the Pen and Select tray, its
//! transport (Play, the music file and the preview's note speed slider), the Division and Width
//! selectors and zoom; the note row holds its note palette, each note drawn as the timeline draws
//! it, and the Critical and Fake modes. The switch is a bank of two segments at the far right of
//! the note row, or of the command row while the note row is hidden.
//!
//! The command row holds the quick file, history and chart actions, the editing-tool tray, the
//! transport (Play and the playback volume), the Division and Timeline selectors and the zoom
//! buttons. The note row below it holds the note-type palette
//! (each type's toolbar bitmap). Both rows pack from the left and are strips as high as their
//! banks, 8px apart and 8px under the menu bar's triggers; every button is a 40 by 28 segment with one 16px icon and a [`radius::CONTROL`]
//! corner.
//!
//! Every group sits in a flat bank: a 32px well a step darker than the shell, edged by a
//! hairline, with one lighter tile marking the selection. The selectors are fields of the same
//! height and corner, and every bank and field sits 8px from its neighbours and from the window
//! edge, so the two rows, the menu bar and the chart view share one left edge.

// Rust guideline compliant 2026-11-28

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use crate::icons::IconName;
use gpui::{
    App, Div, Image, ImageFormat, MouseButton, MouseDownEvent, Pixels, Point, ScrollDelta,
    ScrollEvent, Stateful, Window, deferred, div, prelude::*, px,
};
use chunithm_fumen::model::{Chart, Note, TICKS_PER_BAR, TICKS_PER_BEAT, Tick};

use super::playback::{VOLUME_RANGE, volume_position};
use super::snap_dialog::{FractionDialog, Kind};
use super::{Command, Game, SNAPS, Shell, Tool};
use crate::command_id;
use crate::design::{TypeScale as _, radius, size, ui};
use crate::i18n;
use crate::icons;
use crate::pen::NoteType;
use crate::sekai::{DIVISIONS, SIZES, SPEED_RANGE, Tool as SekaiTool, paint_glyph, trim};

/// Side of every toolbar button.
const BUTTON: f32 = size::ROW;
/// Width of a segment of the tool and note banks: wider than tall, so the selection reads as a step.
const SEGMENT_WIDTH: f32 = 40.0;
/// Width of a note-palette button.
const NOTE_BUTTON_WIDTH: f32 = SEGMENT_WIDTH;
/// Inner padding of a bank, around its segments.
const TRAY_PAD: f32 = 2.0;
/// Height of a bank and of a selector field: a button and the bank's padding.
const FIELD_HEIGHT: f32 = BUTTON + 2.0 * TRAY_PAD;
/// Space between neighbouring banks and fields on a toolbar row, and between the rows' banks:
/// one step of the shell's 8px grid, so every gap in the chrome is the same.
const GROUP_GAP: f32 = 8.0;
/// Space between the note-palette groups.
const NOTE_GROUP_GAP: f32 = GROUP_GAP;
/// Widths of the Division and Timeline selectors, wide enough for their longest entry.
const DIVISION_WIDTH: f32 = 96.0;
const TIMELINE_WIDTH: f32 = 96.0;
/// Width of the Project SEKAI note width combo, which fits "Width 12".
const SEKAI_WIDTH_CONTROL_WIDTH: f32 = 112.0;
/// Narrowest width of a selector's drop-down list.
const LIST_MIN_WIDTH: f32 = 160.0;
/// One of the four toolbars of the original, in the order MFC docks them.
///
/// The port draws their commands on two rows: Standard takes the file, history, chart and zoom
/// groups, Edit the tool tray and the two selectors, Notes the note palette and Play at Speed
/// the transport with the speed and volume controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ToolbarId {
    Standard,
    Edit,
    Notes,
    PlayAtSpeed,
}

impl ToolbarId {
    pub(super) const ALL: [Self; 4] = [Self::Standard, Self::Edit, Self::Notes, Self::PlayAtSpeed];

    pub(super) fn index(self) -> usize {
        self as usize
    }

    /// The name View > Toolbars and Docking Windows gives it (the toolbar resources' captions).
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Standard => i18n::ui("Standard", "標準"),
            Self::Edit => i18n::ui("Edit", "編集"),
            Self::Notes => i18n::ui("Notes", "ノーツ"),
            Self::PlayAtSpeed => i18n::ui("Play at Speed", "速度指定再生"),
        }
    }
}

/// The toolbar sliders (volume and note speed): thumb side, track width and the thumb's travel
/// along it.
const SLIDER_THUMB: f32 = 12.0;
const SLIDER_TRACK_WIDTH: f32 = 64.0;
const SLIDER_TRAVEL: i32 = 64 - 12;
/// Base entries of the timeline combo box, `TIL 0` to `TIL 15` (`FUN_1400e8ad0`); charts that
/// use higher timelines (`SLA` / `SLP`, e.g. `TIL 20`, `TIL 21`) extend the list dynamically.
const TIMELINES: usize = 16;
/// Tallest height of an open combo drop-down before it scrolls vertically.
const LIST_MAX_HEIGHT: f32 = 360.0;
/// The motion tokens `duration_fast` and `duration_normal`, in seconds.
const DURATION_FAST: f32 = 0.15;
const DURATION_NORMAL: f32 = 0.2;
/// Pixels an indicator must have to glide for its transition to be animated.
const LEAST_GLIDE: f32 = 0.01;
/// Inner padding of the Chart Browser button, left and right.
const CHART_BROWSER_BUTTON_PADDING: f32 = 10.0;
/// Space between a selector field and its open list.
const LIST_GAP: f32 = 4.0;
/// Lanes a Project SEKAI note size may differ from an entry of the Width selector and still be it.
const NOTE_SIZE_TOLERANCE: f64 = 1e-9;
/// Height of a slider's rail.
const SLIDER_RAIL_HEIGHT: f32 = 8.0;
/// Width of a slider's bar handle, at rest and under the pointer.
const SLIDER_HANDLE_WIDTH: f32 = 4.0;
const SLIDER_HANDLE_HOVERED_WIDTH: f32 = 2.0;

/// How a popup enters: it slides down into its place while it fades in.
pub(super) mod popup_entrance {
    /// Pixels above its place where the popup starts.
    pub const SLIDE: f32 = 4.0;
    /// Opacity the popup starts with, and how much it gains until it stands.
    pub const START_OPACITY: f32 = 0.2;
    pub const OPACITY_GAIN: f32 = 0.8;
}

/// The progress bar of a running video export in the status bar.
mod export_bar {
    pub const WIDTH: f32 = 140.0;
    pub const HEIGHT: f32 = 6.0;
    pub const RADIUS: f32 = 3.0;
    /// The filled part stays visible at zero progress.
    pub const LEAST_FILL: f32 = 2.0;
}

/// Which floating popup is currently open, for its entrance motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PopupKey {
    TopMenu(usize),
    Combo(Control),
    Context,
    Attribute,
}

/// Frame-driven micro-animation state for the tool and note indicators and the popups.
///
/// Durations start from the motion tokens: the tool indicator and popups take `duration_fast`,
/// the note indicator `duration_normal`, and a glide grows longer with its distance. Indicators
/// stretch toward their target and settle back to one segment as they glide ([`glide_span`]).
/// Animation frames are requested only while a transition runs, so idle rendering costs nothing.
#[derive(Debug)]
pub(super) struct UiMotion {
    last_note: NoteType,
    note_from_x: f32,
    note_to_x: f32,
    note_started: Instant,
    note_switched: bool,
    /// Length of the running note glide, in seconds: longer the farther it goes.
    note_duration: f32,

    last_tool: Tool,
    tool_from_x: f32,
    tool_to_x: f32,
    tool_started: Instant,
    tool_duration: f32,

    last_game: Game,
    game_from_x: f32,
    game_to_x: f32,
    game_started: Instant,

    popup_key: Option<PopupKey>,
    popup_started: Option<Instant>,
    now: Instant,
    /// The `duration_fast` and `duration_normal`, in seconds.
    fast: f32,
    normal: f32,
}

impl UiMotion {
    pub(super) fn new(note: NoteType, tool: Tool, game: Game) -> Self {
        let now = Instant::now();
        let note_x = note_button_x(note);
        let tool_x = tool_button_x(tool);
        Self {
            last_note: note,
            note_from_x: note_x,
            note_to_x: note_x,
            note_started: now,
            note_switched: false,
            note_duration: DURATION_NORMAL,
            last_tool: tool,
            tool_from_x: tool_x,
            tool_to_x: tool_x,
            tool_started: now,
            tool_duration: DURATION_FAST,
            last_game: game,
            game_from_x: game_thumb_x(game),
            game_to_x: game_thumb_x(game),
            game_started: now,
            popup_key: None,
            popup_started: None,
            now,
            fast: DURATION_FAST,
            normal: DURATION_NORMAL,
        }
    }

    /// Synchronizes transitions with the current shell state and schedules the next frame if any
    /// animation is still in flight.
    pub(super) fn sync(
        &mut self,
        note: NoteType,
        tool: Tool,
        game: Game,
        popup: Option<PopupKey>,
        window: &mut Window,
    ) {
        let now = Instant::now();
        self.now = now;

        if note != self.last_note {
            self.note_from_x = self.note_indicator_x();
            self.note_to_x = note_button_x(note);
            self.note_duration = glide_duration(self.normal, self.note_to_x - self.note_from_x);
            self.note_started = now;
            self.note_switched = true;
            self.last_note = note;
        }

        if tool != self.last_tool {
            self.tool_from_x = self.tool_indicator_x();
            self.tool_to_x = tool_button_x(tool);
            self.tool_duration = glide_duration(self.fast, self.tool_to_x - self.tool_from_x);
            self.tool_started = now;
            self.last_tool = tool;
        }

        if game != self.last_game {
            self.game_from_x = self.game_thumb_left();
            self.game_to_x = game_thumb_x(game);
            self.game_started = now;
            self.last_game = game;
        }

        if popup != self.popup_key {
            self.popup_key = popup;
            self.popup_started = popup.map(|_| now);
        }

        let note_active = self.note_switched && self.note_raw_t() < 1.0;
        let tool_active =
            self.tool_raw_t() < 1.0 && (self.tool_from_x - self.tool_to_x).abs() > LEAST_GLIDE;
        let popup_active = self.popup_started.is_some() && self.popup_progress() < 1.0;
        let game_active =
            self.game_raw_t() < 1.0 && (self.game_from_x - self.game_to_x).abs() > LEAST_GLIDE;
        if note_active || tool_active || popup_active || game_active {
            window.request_animation_frame();
        }
    }

    /// Linear progress `0.0..=1.0` of a transition of `duration` seconds that began at `started`.
    fn raw_t(&self, started: Instant, duration: f32) -> f32 {
        if duration <= 0.0 {
            return 1.0;
        }
        (self.now.saturating_duration_since(started).as_secs_f32() / duration).clamp(0.0, 1.0)
    }

    fn note_raw_t(&self) -> f32 {
        self.raw_t(self.note_started, self.note_duration)
    }

    fn tool_raw_t(&self) -> f32 {
        self.raw_t(self.tool_started, self.tool_duration)
    }

    fn game_raw_t(&self) -> f32 {
        self.raw_t(self.game_started, GAME_GLIDE)
    }

    /// Left edge of the editor switch's sliding thumb.
    fn game_thumb_left(&self) -> f32 {
        lerp(
            self.game_from_x,
            self.game_to_x,
            ease_out_cubic(self.game_raw_t()),
        )
    }

    /// Left edge and width of the gliding note-type indicator.
    fn note_indicator_span(&self) -> (f32, f32) {
        if !self.note_switched {
            return (self.note_to_x, SEGMENT_WIDTH);
        }
        glide_span(self.note_from_x, self.note_to_x, self.note_raw_t())
    }

    /// Where a new note glide starts: where the indicator is, so an interrupted glide carries on
    /// from there.
    fn note_indicator_x(&self) -> f32 {
        self.note_indicator_span().0
    }

    /// Left edge and width of the gliding tool indicator.
    fn tool_indicator_span(&self) -> (f32, f32) {
        glide_span(self.tool_from_x, self.tool_to_x, self.tool_raw_t())
    }

    /// Where a new tool glide starts, as [`Self::note_indicator_x`].
    fn tool_indicator_x(&self) -> f32 {
        self.tool_indicator_span().0
    }

    /// Eased `0.0..=1.0` entrance progress for floating menus and combo drop-downs.
    pub(super) fn popup_progress(&self) -> f32 {
        self.popup_started.map_or(1.0, |started| {
            ease_out_cubic(self.raw_t(started, self.fast))
        })
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let inverse = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inverse * inverse * inverse
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Share of the duration a glide to the next segment takes; switching should feel snappy.
const GLIDE_SCALE: f32 = 0.55;
/// Speed of a long glide past its base duration, in pixels per second.
const GLIDE_SPEED: f32 = 3200.0;
/// Share of a glide's progress after which its leading edge has arrived.
const GLIDE_LEAD_SHARE: f32 = 0.8;

/// Length of a glide over `distance` pixels: a share of the `base` duration for a step to
/// the next segment, growing with the distance up to twice that. A jump across the palette then moves at
/// a speed the eye can follow instead of zipping over the gaps.
fn glide_duration(base: f32, distance: f32) -> f32 {
    let base = base * GLIDE_SCALE;
    (base + distance.abs() / GLIDE_SPEED).min(base * 2.0)
}

/// Left edge and width of a segment-wide tile gliding from `from` to `to` at linear progress `t`.
///
/// Material 3 Expressive's liquid motion: the leading edge runs ahead and the trailing edge
/// follows, so the tile stretches out of its segment and flows into the next instead of
/// sliding as a rigid block. Both edges land together, one segment wide.
fn glide_span(from: f32, to: f32, t: f32) -> (f32, f32) {
    let lead = ease_out_cubic((t / GLIDE_LEAD_SHARE).min(1.0));
    let trail = ease_out_cubic(t);
    let (left, right) = if to >= from {
        (lerp(from, to, trail), lerp(from, to, lead) + SEGMENT_WIDTH)
    } else {
        (lerp(from, to, lead), lerp(from, to, trail) + SEGMENT_WIDTH)
    };
    (left, right - left)
}

/// Width of each segment of the editor switch, wide enough for "Project Sekai" with room to spare.
const GAME_SEGMENT_WIDTH: f32 = 108.0;
/// Inner padding of the editor switch, around its thumb.
const GAME_PAD: f32 = 4.0;
/// Space between the editor switch's two segments.
const GAME_GAP: f32 = 8.0;
/// Length of the thumb's slide from one editor to the other, in seconds. The editor swaps once
/// the slide lands, so the swap's heavy first frame never interrupts it.
pub(super) const GAME_GLIDE: f32 = 0.18;

/// Left edge of the editor switch's thumb on `game`'s segment.
fn game_thumb_x(game: Game) -> f32 {
    GAME_PAD + game as usize as f32 * (GAME_SEGMENT_WIDTH + GAME_GAP)
}

/// Horizontal offset of `tool`'s segment inside the tool tray.
fn tool_button_x(tool: Tool) -> f32 {
    let index: u8 = match tool {
        Tool::Pen => 0,
        Tool::Select => 1,
        Tool::Eraser => 2,
        Tool::Attribute => 3,
    };
    TRAY_PAD + f32::from(index) * SEGMENT_WIDTH
}

/// Inset of a segment's fill (its selection pill or hover tile) from every edge of the segment, so
/// the fills of neighbouring segments never touch and a fill at the end of a bank is concentric
/// with it: the bank's radius (half its height) less the [`TRAY_PAD`] and this inset is the fill's
/// radius (half its height).
const FILL_INSET: f32 = 2.0;

/// The gliding tile under the selected segment of a bank, spanning `width` from `x`: a fill a
/// step lighter than the bank, inset [`FILL_INSET`] from the segment's sides.
fn selection_pill((x, width): (f32, f32)) -> Div {
    div()
        .absolute()
        .left(px(x + FILL_INSET))
        .top(px(TRAY_PAD + FILL_INSET))
        .w(px((width - 2.0 * FILL_INSET).max(0.0)))
        .h(px(BUTTON - 2.0 * FILL_INSET))
        .rounded_full()
        .bg(ui().accent_container)
}

/// The hover and press tile of a bank segment: inset like the [`selection_pill`], shown while
/// the segment (the enclosing `group` named `group`) is hovered or pressed. Add it as the
/// segment's first child so the glyph paints over it.
fn hover_fill(group: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(group)
        .absolute()
        .top(px(FILL_INSET))
        .bottom(px(FILL_INSET))
        .left(px(FILL_INSET))
        .right(px(FILL_INSET))
        .rounded_full()
        .group_hover(group, |s| s.bg(ui().hover))
        .group_active(group, |s| s.bg(ui().pressed))
}

/// A recessed bank: a well a step darker than the shell. Add [`bank_edge`] as its first child.
fn bank() -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .p(px(TRAY_PAD))
        .rounded(px(radius::CARD))
        .bg(ui().raised)
}

/// The hairline edge of a [`bank`], drawn over it so it takes no space in the layout.
fn bank_edge() -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(ui().border)
}

/// Horizontal offset and width of each note group's tray inside the note palette.
fn note_tray_spans() -> impl Iterator<Item = (f32, f32)> {
    NOTE_GROUPS.into_iter().scan(0.0, |x, group| {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a group holds a handful of buttons"
        )]
        let width = group.len() as f32 * NOTE_BUTTON_WIDTH + 2.0 * TRAY_PAD;
        let span = (*x, width);
        *x += width + NOTE_GROUP_GAP;
        Some(span)
    })
}

/// Horizontal offset of `note`'s button inside the note palette.
fn note_button_x(note: NoteType) -> f32 {
    let target_id = note_command_id(note);
    NOTE_GROUPS
        .into_iter()
        .zip(note_tray_spans())
        .find_map(|(group, (x, _))| {
            let index = group.iter().position(|&id| id == target_id)?;
            #[expect(
                clippy::cast_precision_loss,
                reason = "a group holds a handful of buttons"
            )]
            Some(x + TRAY_PAD + index as f32 * NOTE_BUTTON_WIDTH)
        })
        .unwrap_or(TRAY_PAD)
}

fn note_command_id(note: NoteType) -> u16 {
    NoteType::COMMANDS
        .iter()
        .find_map(|&(id, candidate)| (candidate == note).then_some(id))
        .unwrap_or(command_id::NOTE_TAP)
}

/// The Lucide icon of the toolbar command `id`: its menu icon, or Tag for the attribute tool,
/// which has none in the menus.
fn toolbar_icon(id: u16) -> Option<IconName> {
    icons::command_icon(id).or_else(|| (id == ATTRIBUTE_TOOL_ID).then_some(IconName::Tag))
}

/// The Attribute tool, which has no menu image of its own.
const ATTRIBUTE_TOOL_ID: u16 = command_id::ATTRIBUTE_TOOL;

/// The open drop-down list of a combo box, and its entry under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ComboList {
    pub(super) control: Control,
    pub(super) hot: usize,
}

/// One button of a toolbar resource (`RT_TOOLBAR`). Kept so bitmap sprite indices match Margrete's
/// assets and [`Shell::menu_icon`] continues resolving every menu image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    /// A button showing the next image of the bitmap.
    Button(u16),
    Separator,
    /// A button MFC replaces with a control; it still takes an image of the bitmap.
    Control(u16, Control),
    /// A port-added toolbar control that takes no bitmap image.
    Extra(Control),
}

/// The controls embedded in the chrome bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Control {
    /// The snap combo box (command `0x802d`), "%1 Division" (string 346).
    Division,
    /// The timeline combo box (command `0x802e`).
    Timeline,
    /// The play speed slider (command `0x80fd`).
    Speed,
    /// In-app playback volume slider (0..=10, live BGM volume).
    Volume,
    /// The Project SEKAI editor's snap division.
    SekaiDivision,
    /// The width of the notes the Project SEKAI editor places.
    SekaiWidth,
}

impl Control {
    /// Number of entries of the combo box's list: the snaps and Custom, or the timelines.
    pub(super) fn entries(self) -> usize {
        match self {
            Self::Division => SNAPS.len() + 1,
            Self::Timeline => TIMELINES,
            Self::SekaiDivision => DIVISIONS.len(),
            Self::SekaiWidth => SIZES.len(),
            Self::Speed | Self::Volume => 0,
        }
    }
}

/// The string table entry of the Division list's last entry, "Custom".
const CUSTOM: u16 = 345;

/// Collects every timeline id present in `chart` (notes, children, and scroll-speed events), and
/// builds the sorted selectable timeline list: `0..16`, every used timeline, and `current`.
pub(super) fn chart_timelines(chart: &Chart, current: i32) -> (Vec<i32>, BTreeSet<i32>) {
    fn walk_note(note: &Note, used: &mut BTreeSet<i32>) {
        if note.timeline >= 0 {
            used.insert(note.timeline);
        }
        for child in &note.children {
            walk_note(child, used);
        }
    }
    let mut used = BTreeSet::new();
    for note in &chart.notes {
        walk_note(note, &mut used);
    }
    for speed in &chart.events.scroll_speeds {
        if speed.timeline >= 0 {
            used.insert(speed.timeline);
        }
    }
    let mut all: BTreeSet<i32> = (0..TIMELINES as i32).collect();
    all.extend(used.iter().copied());
    if current >= 0 {
        all.insert(current);
    }
    (all.into_iter().collect(), used)
}

/// Text of the `index`th entry of `control`'s list (`FUN_1400e8ad0`): the snap as a fraction of a
/// bar, `1/n` as the status bar shows it, then "Custom" (string 345); or `TIL n`.
///
/// Margrete writes the snaps as "%1 Division" (string 346); the fraction says the same in fewer
/// characters and reads the same in both languages. The Project SEKAI selectors write their
/// division the same way, and their width as "Width 3".
fn entry_text(control: Control, index: usize) -> String {
    match control {
        Control::Division => SNAPS.get(index).map_or_else(
            || i18n::string(CUSTOM).into(),
            |snap| format!("1/{}", TICKS_PER_BAR / snap),
        ),
        Control::SekaiDivision => format!("1/{}", DIVISIONS.get(index).copied().unwrap_or(1)),
        Control::SekaiWidth => {
            format!(
                "{} {}",
                i18n::ui("Width", "幅"),
                trim(SIZES.get(index).copied().unwrap_or(1.0) * 2.0)
            )
        }
        Control::Timeline | Control::Speed | Control::Volume => format!("TIL {index}"),
    }
}

/// Standard toolbar resource definition (bitmap 128).
pub(super) const STANDARD: [Item; 18] = {
    use Item::{Button as B, Separator as S};
    [
        B(command_id::NEW),
        B(command_id::OPEN),
        B(command_id::SAVE),
        S,
        B(command_id::EXPORT),
        B(command_id::CHART_PROPERTY),
        B(command_id::PROOFREAD),
        S,
        B(command_id::UNDO),
        B(command_id::REDO),
        S,
        B(command_id::CUT),
        B(command_id::COPY),
        B(command_id::PASTE),
        S,
        B(command_id::PLAY_FROM_CURSOR),
        S,
        B(command_id::HELP_INDEX),
    ]
};
/// Edit toolbar resource definition (bitmap 127).
pub(super) const EDIT: [Item; 10] = {
    use Item::{Button as B, Control as C, Separator as S};
    [
        B(command_id::PEN_TOOL),
        B(command_id::SELECT_TOOL),
        B(command_id::ERASER_TOOL),
        B(command_id::ATTRIBUTE_TOOL),
        S,
        B(command_id::ZOOM_IN),
        B(command_id::ZOOM_OUT),
        S,
        C(command_id::DIVISION_SELECTOR, Control::Division),
        C(command_id::TIMELINE_SELECTOR, Control::Timeline),
    ]
};
/// Notes toolbar resource definition (bitmap 312).
pub(super) const NOTES: [Item; 24] = {
    use Item::{Button as B, Separator as S};
    [
        B(command_id::NOTE_TAP),
        B(command_id::NOTE_EX_TAP),
        B(command_id::NOTE_FLICK),
        S,
        B(command_id::NOTE_SLIDE_CONTROL),
        B(command_id::NOTE_SLIDE_STEP),
        B(command_id::NOTE_HOLD),
        S,
        B(command_id::NOTE_AIR_UP),
        B(command_id::NOTE_AIR_UP_LEFT),
        B(command_id::NOTE_AIR_UP_RIGHT),
        B(command_id::NOTE_AIR_DOWN),
        B(command_id::NOTE_AIR_DOWN_LEFT),
        B(command_id::NOTE_AIR_DOWN_RIGHT),
        S,
        B(command_id::NOTE_AIR_HOLD),
        B(command_id::NOTE_AIR_SLIDE_STEP),
        B(command_id::NOTE_AIR_SLIDE_CONTROL),
        S,
        B(command_id::NOTE_AIR_CRUSH_INTERVAL),
        B(command_id::NOTE_AIR_CRUSH_CONTROL),
        S,
        B(command_id::NOTE_DAMAGE),
        B(command_id::NOTE_CLICK),
    ]
};
/// Play at Speed toolbar resource definition (bitmap 539), plus volume control.
pub(super) const PLAY_AT_SPEED: [Item; 4] = [
    Item::Button(command_id::PLAY_AT_SPEED),
    Item::Control(command_id::PLAY_SPEED_SLIDER, Control::Speed),
    Item::Separator,
    Item::Extra(Control::Volume),
];
/// Bitmap 326, whose images only the menus show.
pub(super) const MENU_IMAGES: [Item; 24] = {
    let ids: [u16; 24] = [
        0x8054, 0x8058, 0x805a, 0x805c, 0x804b, 0x804c, 0x80c5, 0x80c6, 0x80c7, 0x80c8, 0x80c9,
        0x80ca, 0x80cb, 0x80cc, 0x80cd, 0x80ce, 0x80cf, 0x80d0, 0x80d1, 0x80d2, 0x8100, 0x80d3,
        0x80d4, 0x8117,
    ];
    let mut items = [Item::Separator; 24];
    let mut index = 0;
    while index < ids.len() {
        items[index] = Item::Button(ids[index]);
        index += 1;
    }
    items
};

/// Row 1 quick-action command groups.
const FILE_ACTIONS: [u16; 4] = [command_id::NEW, command_id::OPEN, command_id::SAVE, command_id::EXPORT];
const HISTORY_ACTIONS: [u16; 2] = [command_id::UNDO, command_id::REDO];
const CHART_ACTIONS: [u16; 2] = [command_id::CHART_PROPERTY, command_id::PROOFREAD];
const TOOL_MODES: [u16; 4] = [command_id::PEN_TOOL, command_id::SELECT_TOOL, command_id::ERASER_TOOL, command_id::ATTRIBUTE_TOOL];
const ZOOM_ACTIONS: [u16; 2] = [command_id::ZOOM_OUT, command_id::ZOOM_IN];
const SEKAI_FILE_ACTIONS: [u16; 3] = [command_id::NEW, command_id::OPEN, command_id::SAVE];
/// The Pen and Select tools, whose icons and titles the Project SEKAI tool tray shows.
const PEN_TOOL_ID: u16 = command_id::PEN_TOOL;
const SELECT_TOOL_ID: u16 = command_id::SELECT_TOOL;

/// Row 2 note-palette groups, each on a tray like the tool switcher's.
const NOTE_GROUPS: [&[u16]; 5] = [
    &[command_id::NOTE_TAP, command_id::NOTE_EX_TAP, command_id::NOTE_FLICK],
    &[command_id::NOTE_SLIDE_CONTROL, command_id::NOTE_SLIDE_STEP, command_id::NOTE_HOLD],
    &[command_id::NOTE_AIR_UP, command_id::NOTE_AIR_UP_LEFT, command_id::NOTE_AIR_UP_RIGHT, command_id::NOTE_AIR_DOWN, command_id::NOTE_AIR_DOWN_LEFT, command_id::NOTE_AIR_DOWN_RIGHT],
    &[command_id::NOTE_AIR_HOLD, command_id::NOTE_AIR_SLIDE_STEP, command_id::NOTE_AIR_SLIDE_CONTROL],
    &[
        command_id::NOTE_AIR_CRUSH_INTERVAL,
        command_id::NOTE_AIR_CRUSH_CONTROL,
        command_id::NOTE_DAMAGE,
        command_id::NOTE_CLICK,
    ],
];

/// Play command id for the transport capsule.
const PLAY_CURSOR_ID: u16 = command_id::PLAY_FROM_CURSOR;

/// One toolbar resource and its bitmap.
#[derive(Debug, Clone)]
pub(super) struct Toolbar {
    pub(super) image: Arc<Image>,
    items: &'static [Item],
}

impl Toolbar {
    pub(super) fn new(png: &'static [u8], items: &'static [Item]) -> Self {
        Self {
            image: Arc::new(Image::from_bytes(ImageFormat::Png, png.to_vec())),
            items,
        }
    }

    /// The command of each image of the bitmap, in order: every item but the separators.
    pub(super) fn image_ids(&self) -> impl Iterator<Item = u16> {
        self.items.iter().filter_map(|item| match *item {
            Item::Button(id) | Item::Control(id, _) => Some(id),
            Item::Separator | Item::Extra(_) => None,
        })
    }
}

impl Shell {
    /// The chrome above the dock: the menu bar, the command row and, when shown, the note row.
    pub(super) fn render_top_chrome(
        &self,
        window: &Window,
        context: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(self.render_menu_bar(window, context))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .pt(px(GROUP_GAP))
                    .gap(px(GROUP_GAP))
                    .child(self.render_toolbar_row(context))
                    .children(self.render_note_row(context)),
            )
            .pb(px(GROUP_GAP))
    }

    /// A strip as high as its banks, [`GROUP_GAP`] from the next; a press on it outside a control
    /// closes the open menu or list.
    fn toolbar_strip(context: &mut Context<Self>) -> Div {
        div()
            .flex_none()
            .h(px(FIELD_HEIGHT))
            .px(px(GROUP_GAP))
            .flex()
            .items_center()
            .gap(px(GROUP_GAP))
            .bg(ui().base)
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, _, _, context| {
                    if this.menus_open() || this.combo.is_some() {
                        this.close_menus();
                        this.combo = None;
                        context.notify();
                    }
                }),
            )
    }

    fn command_strip(&self, groups: Vec<Div>, context: &mut Context<Self>) -> Div {
        let commands = div()
            .id("toolbar-commands")
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(GROUP_GAP))
            .overflow_x_scroll()
            .children(groups);
        let strip = Self::toolbar_strip(context).child(commands);
        // The editor switch sits at the right of the note row, or here when that row is hidden.
        if self.toolbar_shown(ToolbarId::Notes) {
            strip
        } else {
            strip.child(self.render_game_switch(context))
        }
    }

    /// The note row's strip: `content` from the left, the editor switch at the far right.
    fn note_strip(&self, content: Vec<Div>, context: &mut Context<Self>) -> Div {
        Self::toolbar_strip(context)
            .children(content)
            .child(div().flex_1())
            .child(self.render_game_switch(context))
    }

    /// Dedicated first-class toolbar button for the Chart Browser workspace.
    fn render_chart_browser_button(context: &mut Context<Self>) -> Div {
        let palette = ui();
        bank().flex_none().child(bank_edge()).child(
            div()
                .id("toolbar-chart-browser")
                .h(px(BUTTON))
                .px(px(CHART_BROWSER_BUTTON_PADDING))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_color(palette.text)
                .cursor_pointer()
                .hover(|s| s.bg(palette.hover))
                .active(|s| s.bg(palette.pressed))
                .tooltip(|_, context| {
                    crate::chrome::key_hint(
                        i18n::ui("Chart Browser", "譜面ブラウザ"),
                        Some("Ctrl+Shift+O"),
                        context,
                    )
                })
                .child(
                    div()
                        .type_body()
                        .whitespace_nowrap()
                        .child(i18n::ui("Chart Browser", "譜面ブラウザ")),
                )
                .on_click(context.listener(|this, _, window, context| {
                    this.close_menus();
                    this.combo = None;
                    this.open_chart_browser(window, context);
                })),
        )
    }

    /// The command row: file, history and chart actions, the tool tray, the transport, the
    /// Division and Timeline selectors, then zoom. Every group is a [`bank`] of equal segments, the
    /// same height as the selectors, and the groups sit [`GROUP_GAP`] apart. Everything packs from
    /// the left; hiding a toolbar closes its gap.
    fn render_toolbar_row(&self, context: &mut Context<Self>) -> Div {
        if self.game.is_level() {
            return self.render_sekai_toolbar_row(context);
        }
        let mut group = |ids: &[u16]| {
            bank()
                .flex_none()
                .child(bank_edge())
                .children(ids.iter().map(|&id| self.render_icon_button(id, false, context)))
        };
        let file_group = group(&FILE_ACTIONS);
        let history_group = group(&HISTORY_ACTIONS);
        let chart_group = group(&CHART_ACTIONS);
        let zoom_group = group(&ZOOM_ACTIONS);

        let tool_pill = selection_pill(self.ui_motion.tool_indicator_span());
        let tool_tray = bank()
            .flex_none()
            .child(bank_edge())
            .child(tool_pill)
            .children(
                TOOL_MODES
                    .into_iter()
                    .map(|id| self.render_icon_button(id, true, context)),
            );
        let mut groups: Vec<Div> = Vec::new();
        let edit = self.toolbar_shown(ToolbarId::Edit);
        groups.push(Self::render_chart_browser_button(context));
        if self.toolbar_shown(ToolbarId::Standard) {
            groups.extend([file_group, history_group, chart_group]);
        }
        if edit {
            groups.push(tool_tray);
        }
        if self.toolbar_shown(ToolbarId::PlayAtSpeed) {
            // The transport is a bank like the tool tray: Play, then the volume.
            groups.push(
                bank()
                    .flex_none()
                    .pr(px(GROUP_GAP))
                    .child(bank_edge())
                    .child(self.render_play_button(context))
                    .child(self.render_volume_control(context)),
            );
        }
        if edit {
            groups.extend([
                self.render_combo(Control::Division, context),
                self.render_combo(Control::Timeline, context),
            ]);
        }
        if self.toolbar_shown(ToolbarId::Standard) {
            groups.push(zoom_group);
        }
        self.command_strip(groups, context)
    }

    /// The note row: the note-type palette with its gliding indicator. `None` when hidden.
    fn render_note_row(&self, context: &mut Context<Self>) -> Option<Div> {
        if !self.toolbar_shown(ToolbarId::Notes) {
            return None;
        }
        if self.game.is_level() {
            return Some(self.render_sekai_note_row(context));
        }
        let indicator = selection_pill(self.ui_motion.note_indicator_span());
        // The trays are a layer of their own under the indicator, which glides across them.
        let trays = note_tray_spans().map(|(x, width)| {
            div()
                .absolute()
                .left(px(x))
                .top_0()
                .w(px(width))
                .h(px(FIELD_HEIGHT))
                .rounded(px(radius::CARD))
                .bg(ui().raised)
                .border_1()
                .border_color(ui().border)
        });
        let groups = NOTE_GROUPS.into_iter().map(|group| {
            div()
                .flex()
                .items_center()
                .p(px(TRAY_PAD))
                .children(group.iter().map(|&id| self.render_note_button(id, context)))
        });
        let palette = div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(NOTE_GROUP_GAP))
            .children(trays)
            .child(indicator)
            .children(groups);
        Some(self.note_strip(vec![palette], context))
    }

    /// The Project SEKAI command row, shaped as the CHUNITHM one: file and history actions, the
    /// Pen and Select tray, the transport (Play, the music file and the note speed), the Division
    /// and Width selectors, then zoom, gated by the same toolbars.
    fn render_sekai_toolbar_row(&self, context: &mut Context<Self>) -> Div {
        let mut group = |ids: &[u16]| {
            bank()
                .flex_none()
                .child(bank_edge())
                .children(ids.iter().map(|&id| self.render_icon_button(id, false, context)))
        };
        let file_group = group(&SEKAI_FILE_ACTIONS);
        let history_group = group(&HISTORY_ACTIONS);
        let zoom_group = group(&ZOOM_ACTIONS);
        let sekai = self.sekai.read(context);
        let (selecting, pen) = (sekai.tool() == SekaiTool::Select, sekai.pen());
        let tools = [
            (PEN_TOOL_ID, !selecting, pen),
            (SELECT_TOOL_ID, selecting, SekaiTool::Select),
        ]
        .map(|(id, checked, tool)| {
            icon_button(id, toolbar_icon(id), true, checked, true).on_click(context.listener(
                move |this, _, _, context| {
                    this.close_menus();
                    this.combo = None;
                    this.sekai.update(context, |sekai, context| sekai.set_tool(tool, context));
                },
            ))
        });
        let mut groups: Vec<Div> = Vec::new();
        let edit = self.toolbar_shown(ToolbarId::Edit);
        groups.push(Self::render_chart_browser_button(context));
        if self.toolbar_shown(ToolbarId::Standard) {
            groups.extend([file_group, history_group]);
        }
        if edit {
            groups.push(bank().flex_none().child(bank_edge()).children(tools));
        }
        if self.toolbar_shown(ToolbarId::PlayAtSpeed) {
            let music = segment(
                ("sekai-music", 0),
                i18n::ui("Music file", "音楽ファイル"),
                None,
                false,
                icon(IconName::Music, false),
            )
            .on_click(context.listener(|this, _, window, context| {
                this.close_menus();
                this.combo = None;
                this.sekai.update(context, |_, context| {
                    crate::sekai::Workspace::choose_music(window, context);
                });
            }));
            groups.push(
                bank()
                    .flex_none()
                    .pr(px(GROUP_GAP))
                    .child(bank_edge())
                    .child(self.render_play_button(context))
                    .child(music)
                    .child(self.render_speed_control(context)),
            );
        }
        if edit {
            groups.extend([
                self.render_combo(Control::SekaiDivision, context),
                self.render_combo(Control::SekaiWidth, context),
            ]);
        }
        if self.toolbar_shown(ToolbarId::Standard) {
            groups.push(zoom_group);
        }
        self.command_strip(groups, context)
    }

    /// The Project SEKAI note row, shaped as the CHUNITHM one: a tray of the note types, each
    /// drawn as the timeline draws it (critical or fake as placing would make it) with the Pen's
    /// type chosen, then a tray of the Critical and Fake modes.
    fn render_sekai_note_row(&self, context: &mut Context<Self>) -> Div {
        let sekai = self.sekai.read(context);
        let (pen, critical, fake) = (sekai.pen(), sekai.critical(), sekai.fake());
        let notes: Vec<_> = SekaiTool::NOTES
            .into_iter()
            .enumerate()
            .filter_map(|(index, tool)| {
                let note_type = tool.note(critical, fake)?;
                let glyph = gpui::canvas(
                    |_, _, _| (),
                    move |bounds, (), window, context| paint_glyph(bounds, note_type, window, context),
                )
                .size_full();
                Some(
                    segment(
                        ("sekai-note", index),
                        tool.tip(),
                        Some(tool.key()),
                        tool == pen,
                        glyph,
                    )
                    .on_click(context.listener(move |this, _, _, context| {
                        this.close_menus();
                        this.combo = None;
                        this.sekai.update(context, |sekai, context| sekai.set_tool(tool, context));
                    })),
                )
            })
            .collect();
        let modes = [
            (
                false,
                IconName::Sparkles,
                i18n::ui("Critical", "クリティカル"),
                "C",
                critical,
            ),
            (
                true,
                IconName::Ghost,
                i18n::ui("Fake", "フェイク"),
                "F",
                fake,
            ),
        ]
        .map(|(is_fake, glyph, tip, key, on)| {
            segment(
                ("sekai-mode", usize::from(is_fake)),
                tip,
                Some(key),
                on,
                icon(glyph, on),
            )
            .on_click(context.listener(move |this, _, _, context| {
                this.close_menus();
                this.combo = None;
                this.sekai
                    .update(context, |sekai, context| sekai.toggle_mode(is_fake, context));
            }))
        });
        self.note_strip(
            vec![
                bank().flex_none().child(bank_edge()).children(notes),
                bank().flex_none().child(bank_edge()).children(modes),
            ],
            context,
        )
    }

    /// The switch between game modes: a track with four equal segments
    /// and a thumb that starts sliding on the press; the editor swaps once it lands.
    fn render_game_switch(&self, context: &mut Context<Self>) -> Div {
        // The thumb shares the segments' box (the track's content box), so it is centred on the
        // label it sits under both ways, whatever the track's border and padding.
        let thumb = div()
            .absolute()
            .left(px(self.ui_motion.game_thumb_left() - GAME_PAD))
            .top_0()
            .bottom_0()
            .w(px(GAME_SEGMENT_WIDTH))
            .rounded_full()
            .bg(ui().accent_container);
        let shown = self.shown_game();
        let segments = Game::ALL
            .into_iter()
            .zip(["Chunithm", "Project Sekai"])
            .into_iter()
            .enumerate()
            .map(|(index, (game, label))| {
                let picked = game == shown;
                div()
                    .id(("game-switch", index))
                    .relative()
                    .flex_none()
                    .w(px(GAME_SEGMENT_WIDTH))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .type_body()
                    .font_weight(if picked {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .text_color(if picked {
                        ui().on_accent_container
                    } else {
                        ui().text_muted
                    })
                    .when(!picked, |segment| {
                        segment
                            .cursor_pointer()
                            .hover(|s| s.text_color(ui().text_secondary))
                    })
                    .child(label)
                    .on_mouse_down(
                        MouseButton::Left,
                        context.listener(move |this, _, window, context| {
                            context.stop_propagation();
                            this.request_game(game, window, context);
                        }),
                    )
            });
        div()
            .relative()
            .flex_none()
            .h(px(FIELD_HEIGHT))
            .p(px(GAME_PAD))
            .flex()
            .rounded_full()
            .bg(ui().interactive)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .border_1()
                    .border_color(ui().border),
            )
            .child(
                div()
                    .relative()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(GAME_GAP))
                    .child(thumb)
                    .children(segments),
            )
    }

    /// The editor the switch shows as picked: the one it is sliding to, or the one shown.
    pub(super) fn shown_game(&self) -> Game {
        self.game_pending.unwrap_or(self.game)
    }

    /// Slides the editor switch to `game` at once and swaps the editor when the slide lands.
    fn request_game(&mut self, game: Game, window: &mut Window, context: &mut Context<Self>) {
        self.close_menus();
        self.combo = None;
        if game == self.shown_game() {
            return;
        }
        self.game_pending = Some(game);
        context.notify();
        context.spawn_in(window, async move |this, context| {
            context.background_executor()
                .timer(std::time::Duration::from_secs_f32(GAME_GLIDE))
                .await;
            this.update_in(context, |this, window, context| {
                if this.game_pending == Some(game) {
                    this.game_pending = None;
                    this.set_game(game, window, context);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether the toolbar `id` is shown (`toolbars_shown`, `LockToolbars` notwithstanding).
    pub(super) fn toolbar_shown(&self, id: ToolbarId) -> bool {
        self.settings.toolbars_shown[id.index()]
    }

    /// A bank segment with the command `id`'s icon and short title as tooltip.
    ///
    /// A checked command shows its icon in the primary text colour on the selected fill, unless
    /// it is a tool `segment`, whose fill is the tray's gliding indicator.
    fn render_icon_button(&self, id: u16, segment: bool, context: &mut Context<Self>) -> Stateful<Div> {
        let command = Command::from_id(id);
        let enabled = command.is_some_and(|c| self.is_enabled(c, context));
        let checked = enabled && command.is_some_and(|c| self.is_checked(c));
        icon_button(id, toolbar_icon(id), enabled, checked, !segment).when_some(
            command.filter(|_| enabled),
            |button, command| {
                button.on_click(context.listener(move |this, _, window, context| {
                    this.close_menus();
                    this.combo = None;
                    this.run(command, window, context);
                }))
            },
        )
    }

    /// Play, highlighted while playing.
    fn render_play_button(&self, context: &mut Context<Self>) -> Stateful<Div> {
        let command = Command::from_id(PLAY_CURSOR_ID);
        let playing = match self.game {
            Game::Chunithm => self.playing(),
            Game::Sekai => self.sekai.read(context).is_playing(),
        };
        icon_button(
            PLAY_CURSOR_ID,
            toolbar_icon(PLAY_CURSOR_ID),
            command.is_some(),
            playing,
            true,
        )
        .when_some(command, |button, command| {
            button.on_click(context.listener(move |this, _, window, context| {
                this.close_menus();
                this.combo = None;
                this.run(command, window, context);
            }))
        })
    }

    /// A note-palette button: the note type's toolbar bitmap. The selected type's frame is the
    /// palette's gliding indicator.
    fn render_note_button(&self, id: u16, context: &mut Context<Self>) -> Stateful<Div> {
        let command = Command::from_id(id);
        let enabled = command.is_some_and(|c| self.is_enabled(c, context));
        let icon = self
            .menu_icon(id)
            .map(|icon| icon.render(!enabled, ui().text.to_rgb()));
        let title = short_command_title(id);
        let key = crate::menus::shortcut(id);
        div()
            .id(("note-btn", usize::from(id)))
            .flex_none()
            .relative()
            .w(px(NOTE_BUTTON_WIDTH))
            .h(px(BUTTON))
            .flex()
            .items_center()
            .justify_center()
            .group("note-btn")
            .when(enabled, |button| {
                button.cursor_pointer().child(hover_fill("note-btn"))
            })
            .tooltip(move |_, context| crate::chrome::key_hint(title, key, context))
            .children(icon.map(|icon| div().relative().child(icon)))
            .when_some(command.filter(|_| enabled), |button, command| {
                button.on_click(context.listener(move |this, _, window, context| {
                    this.close_menus();
                    this.combo = None;
                    this.run(command, window, context);
                }))
            })
    }

    /// The playback volume: a speaker button that opens the Play preferences, a click-to-seek
    /// slider and the level.
    fn render_volume_control(&self, context: &mut Context<Self>) -> Div {
        let level = volume_position(self.settings.play_volume_bgm);
        let thumb_left = self.volume_thumb_left();
        let speaker = if level <= VOLUME_RANGE.0 {
            IconName::VolumeX
        } else {
            IconName::Volume2
        };
        let label = div()
            .id("toolbar-vol-label")
            .flex_none()
            .w(px(SEGMENT_WIDTH))
            .h(px(BUTTON))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::CONTROL))
            .cursor_pointer()
            .text_color(ui().text_secondary)
            .hover(|s| s.bg(ui().hover))
            .active(|s| s.bg(ui().pressed))
            .tooltip(|_, context| crate::chrome::hint(i18n::ui("Volume", "音量"), context))
            .child(
                gpui::svg()
                    .path(speaker.path())
                    .text_color(ui().text_secondary)
                    .size(px(size::ICON)),
            )
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, _, window, context| {
                    this.close_menus();
                    this.combo = None;
                    this.open_preference_dialog(true, window, context);
                    context.stop_propagation();
                    context.notify();
                }),
            );

        let track = slider_track(
            "toolbar-vol-track",
            SLIDER_TRACK_WIDTH,
            thumb_left,
            Rc::clone(&self.volume_track_x),
        )
        .child(slider_thumb("toolbar-vol-thumb", thumb_left).on_mouse_down(
            MouseButton::Left,
            context.listener(|this, event: &MouseDownEvent, _, context| {
                this.close_menus();
                this.combo = None;
                let level = volume_position(this.settings.play_volume_bgm);
                this.gesture = super::Gesture::Volume {
                    from: f32::from(event.position.x),
                    level,
                };
                context.stop_propagation();
            }),
        ))
        .on_mouse_down(
            MouseButton::Left,
            context.listener(|this, event: &MouseDownEvent, _, context| {
                this.close_menus();
                this.combo = None;
                let click_x = f32::from(event.position.x);
                let fraction = slider_fraction(click_x, this.volume_track_x.get(), SLIDER_TRAVEL);
                let level = VOLUME_RANGE.0
                    + (fraction * (VOLUME_RANGE.1 - VOLUME_RANGE.0) as f32).round() as i32;
                this.set_bgm_volume(level);
                this.gesture = super::Gesture::Volume {
                    from: click_x,
                    level: volume_position(this.settings.play_volume_bgm),
                };
                context.stop_propagation();
                context.notify();
            }),
        );

        let readout = div()
            .w_5()
            .flex()
            .justify_end()
            .type_caption()
            .tabular()
            .child(format!("{level}"));

        div()
            .flex()
            .items_center()
            .gap_2()
            .on_scroll(context.listener(|this, event: &ScrollEvent, _, context| {
                let step = wheel_sign(event.delta);
                if step != 0 {
                    this.set_bgm_volume(this.settings.play_volume_bgm + step);
                    context.stop_propagation();
                    context.notify();
                }
            }))
            .child(label)
            .child(track)
            .child(readout)
    }

    /// The Project SEKAI preview's note speed, as the volume is shown: a gauge, a click-to-seek
    /// slider over [`SPEED_RANGE`] and the speed. The wheel steps it.
    fn render_speed_control(&self, context: &mut Context<Self>) -> Div {
        let speed = self.sekai.read(context).speed();
        let thumb_left = speed_thumb_left(speed);
        let gauge = div()
            .id("toolbar-speed-label")
            .flex_none()
            .w(px(SEGMENT_WIDTH))
            .h(px(BUTTON))
            .flex()
            .items_center()
            .justify_center()
            .tooltip(|_, context| crate::chrome::hint(i18n::ui("Note speed", "ノーツ速度"), context))
            .child(icon(IconName::Gauge, false));
        let track = slider_track(
            "toolbar-speed-track",
            SLIDER_TRACK_WIDTH,
            thumb_left,
            Rc::clone(&self.speed_track_x),
        )
        .child(
            slider_thumb("toolbar-speed-thumb", thumb_left).on_mouse_down(
                MouseButton::Left,
                context.listener(|this, event: &MouseDownEvent, _, context| {
                    this.close_menus();
                    this.combo = None;
                    let speed = this.sekai.read(context).speed();
                    this.gesture = super::Gesture::Speed {
                        from: f32::from(event.position.x),
                        speed,
                    };
                    context.stop_propagation();
                }),
            ),
        )
        .on_mouse_down(
            MouseButton::Left,
            context.listener(|this, event: &MouseDownEvent, _, context| {
                this.close_menus();
                this.combo = None;
                let click_x = f32::from(event.position.x);
                let fraction = slider_fraction(click_x, this.speed_track_x.get(), SLIDER_TRAVEL);
                let speed = SPEED_RANGE.0 + f64::from(fraction) * (SPEED_RANGE.1 - SPEED_RANGE.0);
                this.sekai
                    .update(context, |sekai, context| sekai.set_speed(speed, context));
                this.gesture = super::Gesture::Speed {
                    from: click_x,
                    speed: this.sekai.read(context).speed(),
                };
                context.stop_propagation();
                context.notify();
            }),
        );
        let readout = div()
            .w_8()
            .flex()
            .justify_end()
            .type_caption()
            .tabular()
            .child(format!("{speed:.1}"));
        div()
            .flex()
            .items_center()
            .gap_2()
            .on_scroll(context.listener(|this, event: &ScrollEvent, _, context| {
                let step = wheel_sign(event.delta);
                if step != 0 {
                    this.sekai
                        .update(context, |sekai, context| sekai.step_speed(step > 0, context));
                    context.stop_propagation();
                }
            }))
            .child(gauge)
            .child(track)
            .child(readout)
    }

    /// The Project SEKAI note speed thumb was dragged to `position` after being pressed at
    /// `press` with the speed `start`.
    pub(super) fn drag_speed(
        &mut self,
        (press_x, start): (f32, f64),
        position: Point<Pixels>,
        context: &mut Context<Self>,
    ) {
        let delta = f64::from((f32::from(position.x) - press_x) / SLIDER_TRAVEL as f32)
            * (SPEED_RANGE.1 - SPEED_RANGE.0);
        self.sekai
            .update(context, |sekai, context| sekai.set_speed(start + delta, context));
    }

    /// Number of entries in `control`'s drop-down list for the current chart.
    pub(super) fn combo_entries(&self, control: Control) -> usize {
        match control {
            Control::Timeline => {
                let (timelines, _) = chart_timelines(&self.chart, self.timeline);
                timelines.len() + 1
            }
            _ => control.entries(),
        }
    }

    /// The entry of `control`'s list the combo box shows.
    pub(super) fn combo_selected(&self, control: Control, context: &App) -> usize {
        let snap_dialog = self
            .dialog
            .as_ref()
            .and_then(super::OpenDialog::view::<FractionDialog>)
            .is_some_and(|dialog| dialog.read(context).kind == Kind::Snap);
        match control {
            Control::Division if snap_dialog => SNAPS.len(),
            Control::Division => SNAPS
                .iter()
                .position(|&snap| snap == self.snap)
                .unwrap_or(SNAPS.len()),
            Control::SekaiDivision => {
                let division = self.sekai.read(context).division();
                DIVISIONS.iter().position(|&d| d == division).unwrap_or(0)
            }
            Control::SekaiWidth => {
                let size = self.sekai.read(context).size();
                SIZES
                    .iter()
                    .position(|&s| (s - size).abs() < NOTE_SIZE_TOLERANCE)
                    .unwrap_or(0)
            }
            Control::Timeline | Control::Speed | Control::Volume => {
                let (timelines, _) = chart_timelines(&self.chart, self.timeline);
                timelines
                    .iter()
                    .position(|&tl| tl == self.timeline)
                    .unwrap_or(0)
            }
        }
    }

    /// Label shown on `control`'s closed trigger button.
    fn combo_trigger_text(&self, control: Control, selected: usize) -> String {
        match control {
            Control::Timeline => format!("TIL {}", self.timeline),
            _ => entry_text(control, selected),
        }
    }

    /// The Division or Timeline selector: a bordered field with the chosen entry and a caret, and its
    /// drop-down list while open.
    fn render_combo(&self, control: Control, context: &mut Context<Self>) -> Div {
        let selected = self.combo_selected(control, context);
        let open = self.combo.is_some_and(|list| list.control == control);
        let width = match control {
            Control::Division => DIVISION_WIDTH,
            Control::SekaiWidth => SEKAI_WIDTH_CONTROL_WIDTH,
            _ => TIMELINE_WIDTH,
        };
        let popup_t = self.ui_motion.popup_progress();
        let list = self
            .combo
            .filter(|list| list.control == control)
            .map(|list| {
                deferred(self.render_list(list, selected, width, popup_t, context)).with_priority(1)
            });

        // The list opens on press (not on click) and swallows the press, as the Win32 combo box
        // does, so the trigger handles the mouse down itself instead of `on_click`.
        let trigger = div()
            .id(("combo", control as usize))
            .h(px(FIELD_HEIGHT))
            .w(px(width))
            .pl_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_1()
            .rounded(px(radius::CARD))
            .border_1()
            .border_color(ui().border)
            .bg(if open { ui().focus } else { ui().raised })
            .text_color(ui().text)
            .cursor_pointer()
            .when(!open, |field| {
                field.hover(|s| s.bg(ui().hover)).tooltip(move |_, context| {
                    let name = match control {
                        Control::Division | Control::SekaiDivision => i18n::ui("Division", "分割"),
                        Control::SekaiWidth => i18n::ui("Width", "幅"),
                        Control::Timeline | Control::Speed | Control::Volume => {
                            i18n::ui("Timeline", "タイムライン")
                        }
                    };
                    crate::chrome::hint(name, context)
                })
            })
            .active(|s| s.bg(ui().pressed))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .type_body()
                    .tabular()
                    .child(self.combo_trigger_text(control, selected)),
            )
            // The caret sits in a well of its own behind a hairline, like a native drop-down button.
            .child(
                div()
                    .flex_none()
                    .h_full()
                    .px_2()
                    .flex()
                    .items_center()
                    .border_l_1()
                    .border_color(ui().border)
                    .child(
                        gpui::svg()
                            .path(
                                (if open {
                                    IconName::ChevronUp
                                } else {
                                    IconName::ChevronDown
                                })
                                .path(),
                            )
                            .size(px(size::ICON_SM))
                            .text_color(if open { ui().text } else { ui().text_secondary }),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                context.listener(move |this, _, _, context| {
                    this.close_menus();
                    let next = if this.combo.is_some_and(|l| l.control == control) {
                        None
                    } else {
                        Some(ComboList {
                            control,
                            hot: this.combo_selected(control, context),
                        })
                    };
                    this.combo = next;
                    context.stop_propagation();
                    context.notify();
                }),
            );

        div().relative().child(trigger).children(list)
    }

    /// The drop-down list of a selector: an overlay surface of [`size::ROW`] rows with a check
    /// column. Up, Down, Enter and Esc work on it (`Shell::list_key`).
    fn render_list(
        &self,
        list: ComboList,
        selected: usize,
        width: f32,
        popup_t: f32,
        context: &mut Context<Self>,
    ) -> impl IntoElement {
        let timeline_data = (list.control == Control::Timeline)
            .then(|| chart_timelines(&self.chart, self.timeline));
        let count = timeline_data
            .as_ref()
            .map_or_else(|| list.control.entries(), |(timelines, _)| timelines.len() + 1);
        let entries = (0..count).map(|index| {
            let hot = index == list.hot;
            let chosen = index == selected;
            let (label, active_dot) = if let Some((timelines, used)) = &timeline_data {
                if let Some(&tl) = timelines.get(index) {
                    (format!("TIL {tl}"), used.contains(&tl))
                } else {
                    let next = timelines.last().copied().unwrap_or(0) + 1;
                    (
                        format!(
                            "+ {} (TIL {next})",
                            i18n::ui("New Timeline", "新規タイムライン")
                        ),
                        false,
                    )
                }
            } else {
                (entry_text(list.control, index), false)
            };
            let check = div()
                .flex_none()
                .size(px(size::ICON))
                .flex()
                .items_center()
                .justify_center()
                .children(chosen.then(|| {
                    gpui::svg()
                        .path((IconName::Check).path())
                        .size(px(size::ICON))
                        .text_color(ui().text)
                }));
            div()
                .id(("combo-entry", index))
                .h(px(size::ROW))
                .px_2()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .rounded(px(radius::CONTROL))
                .cursor_pointer()
                .overflow_hidden()
                .whitespace_nowrap()
                .type_body()
                .tabular()
                .when(hot, |entry| entry.bg(ui().hover))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(check)
                        .child(label),
                )
                .children(active_dot.then(|| {
                    div()
                        .flex_none()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(ui().accent)
                }))
                .on_hover(context.listener(move |this, &entered, _, context| {
                    if let Some(open) = this.combo.as_mut().filter(|_| entered) {
                        open.hot = index;
                        context.notify();
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    context.listener(move |this, _, window, context| {
                        this.choose(list.control, index, window, context);
                        context.notify();
                    }),
                )
        });
        div()
            .id("combo-list")
            .occlude()
            .absolute()
            .left_0()
            .top(px(FIELD_HEIGHT + LIST_GAP - popup_entrance::SLIDE * (1.0 - popup_t)))
            .min_w(px(width.max(LIST_MIN_WIDTH)))
            .max_h(px(LIST_MAX_HEIGHT))
            .overflow_y_scroll()
            .p_1()
            .rounded(px(radius::OVERLAY))
            .border_1()
            .border_color(ui().border_strong)
            .bg(ui().overlay)
            .shadow_lg()
            .when(popup_t < 1.0, |popup| popup.opacity(popup_entrance::START_OPACITY + popup_entrance::OPACITY_GAIN * popup_t))
            .on_mouse_down(MouseButton::Left, |_, _, context| context.stop_propagation())
            .children(entries)
    }

    /// While a list is open, a cover over the window that closes the list on a click.
    pub(super) fn render_combo_dismiss(&self, context: &mut Context<Self>) -> Option<impl IntoElement> {
        self.combo.map(|_| {
            let cover = div()
                .absolute()
                .inset_0()
                .occlude()
                .on_any_mouse_down(context.listener(|this, _, _, context| {
                    this.combo = None;
                    context.notify();
                }));
            deferred(cover).with_priority(0)
        })
    }

    /// Closes the open list and acts on its `index`th entry.
    pub(super) fn choose(
        &mut self,
        control: Control,
        index: usize,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.combo = None;
        match control {
            Control::Division => match SNAPS.get(index) {
                Some(&snap) => self.snap = snap,
                None => self.open_fraction_dialog(Kind::Snap, None, window, context),
            },
            Control::SekaiDivision => {
                if let Some(&division) = DIVISIONS.get(index) {
                    self.sekai
                        .update(context, |sekai, context| sekai.set_division(division, context));
                }
            }
            Control::SekaiWidth => {
                if let Some(&size) = SIZES.get(index) {
                    self.sekai.update(context, |sekai, context| sekai.set_size(size, context));
                }
            }
            Control::Timeline | Control::Speed | Control::Volume => {
                let (timelines, _) = chart_timelines(&self.chart, self.timeline);
                self.timeline = timelines
                    .get(index)
                    .copied()
                    .unwrap_or_else(|| timelines.last().copied().unwrap_or(0) + 1);
            }
        }
    }

    /// Left of the playback volume thumb relative to its track.
    fn volume_thumb_left(&self) -> f32 {
        let level = volume_position(self.settings.play_volume_bgm);
        let offset = (level - VOLUME_RANGE.0) * SLIDER_TRAVEL / (VOLUME_RANGE.1 - VOLUME_RANGE.0);
        #[expect(
            clippy::cast_precision_loss,
            reason = "the offset is at most the travel"
        )]
        let offset = offset as f32;
        offset
    }

    /// The playback volume thumb was dragged to `position` after being pressed at `press`.
    pub(super) fn drag_volume(&mut self, (press_x, start): (f32, i32), position: Point<Pixels>) {
        #[expect(clippy::cast_precision_loss, reason = "small pixel delta")]
        let delta = ((f32::from(position.x) - press_x) * (VOLUME_RANGE.1 - VOLUME_RANGE.0) as f32
            / SLIDER_TRAVEL as f32)
            .round();
        self.set_bgm_volume(start + delta as i32);
    }

    /// The status bar: the status message on the left; while exporting a video, a live progress
    /// bar replaces the right-side readouts and restores them once export finishes, fails, or is
    /// cancelled.
    pub(super) fn render_status_bar(&self, context: &gpui::Context<Self>) -> impl IntoElement {
        let item = |text: String| {
            div()
                .whitespace_nowrap()
                .type_caption()
                .tabular()
                .child(text)
        };
        let status_message = match self.game {
            Game::Chunithm => {
                (self.message.as_ref() != i18n::string(super::READY)).then(|| self.message.clone())
            }
            Game::Sekai => Some(self.sekai.read(context).status()),
        };
        let right_side = if let Some(export) = &self.video_export {
            let fraction = export.progress.fraction().clamp(0.0, 1.0);
            let percent = (fraction * 100.0).round() as u32;
            let label = match export.progress.phase() {
                super::video_export::PHASE_PREPARING => {
                    i18n::ui("Preparing audio...", "音声を準備中...").to_owned()
                }
                super::video_export::PHASE_FINALIZING => {
                    i18n::ui("Finalizing video...", "動画を仕上げ中...").to_owned()
                }
                _ => format!("{} {percent}%", i18n::ui("Exporting video", "動画を書き出し中")),
            };
            let track_width = export_bar::WIDTH;
            let fill_width = (track_width * fraction).clamp(export_bar::LEAST_FILL, track_width);
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .whitespace_nowrap()
                        .type_caption()
                        .tabular()
                        .child(label),
                )
                .child(
                    div()
                        .w(px(track_width))
                        .h(px(export_bar::HEIGHT))
                        .rounded(px(export_bar::RADIUS))
                        .bg(ui().raised)
                        .border_1()
                        .border_color(ui().border)
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(px(fill_width))
                                .rounded(px(export_bar::RADIUS))
                                .bg(ui().accent),
                        ),
                )
                .child(
                    div()
                        .id("cancel-video-export")
                        .px_1p5()
                        .rounded(px(radius::CONTROL))
                        .cursor_pointer()
                        .type_caption()
                        .text_color(ui().text_muted)
                        .hover(|s| s.bg(ui().hover).text_color(ui().text))
                        .child(i18n::ui("Cancel", "キャンセル"))
                        .on_mouse_down(
                            MouseButton::Left,
                            context.listener(|this, _, _, context| this.cancel_video_export(context)),
                        ),
                )
        } else {
            let items: Vec<Div> = match self.game {
                Game::Chunithm => self.status_items(item),
                Game::Sekai => {
                    self.sekai.read(context).facts().into_iter().map(item).collect()
                }
            };
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_4()
                .children(items)
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_4()
            .h(px(size::STATUS_BAR))
            // 16px: the inset of the menu titles' text, so the bar's text lines up with them.
            .px_4()
            .bg(ui().base)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .type_metadata()
                    .line_height(px(size::ICON))
                    .children(status_message),
            )
            .child(right_side)
    }

    /// The CHUNITHM status bar's readouts: the playback's while playing, else the cursor's BPM,
    /// bar and beat, timeline and division.
    fn status_items(&self, item: impl Fn(String) -> Div) -> Vec<Div> {
        let mut items: Vec<Div> = Vec::with_capacity(5);
        if let Some(texts) = self
            .playback
            .as_ref()
            .map(super::playback::Playback::status_texts)
        {
            items.extend(texts.into_iter().map(item));
        } else if let Some(texts) = self
            .paused_playback
            .as_ref()
            .map(super::playback::PausedPlayback::status_texts)
        {
            items.extend(texts.into_iter().map(item));
        } else {
            let cursor = self.cursor.max(0);
            let bpm = self
                .chart
                .events
                .bpm_changes
                .iter()
                .rev()
                .find(|bpm_change| bpm_change.tick.0 <= cursor)
                .map_or(self.chart.metadata.main_bpm, |bpm_change| bpm_change.bpm);
            let (bar, offset) = self.chart.events.bar_offset_at(Tick(cursor));
            let beat = offset / TICKS_PER_BEAT;
            items.push(item(format!("BPM {bpm:.2}")));
            items.push(item(format!("Bar {} : {}", bar + 1, beat + 1)));
            items.push(item(format!("TIL {}", self.timeline)));
            items.push(item(format!(
                "1/{}",
                (TICKS_PER_BAR / self.snap.max(1)).max(1)
            )));
        }
        items
    }
}

/// A [`SEGMENT_WIDTH`] by [`BUTTON`] bank segment showing `glyph`, with `tip` as tooltip, on the
/// selected fill when `checked`: [`icon_button`] for what is not a command.
fn segment(
    id: (&'static str, usize),
    tip: &'static str,
    key: Option<&'static str>,
    checked: bool,
    glyph: impl IntoElement,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(px(SEGMENT_WIDTH))
        .h(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .relative()
        .group("segment")
        .text_color(if checked {
            ui().on_accent_container
        } else {
            ui().text_secondary
        })
        .cursor_pointer()
        .child(
            div()
                .absolute()
                .top(px(FILL_INSET))
                .bottom(px(FILL_INSET))
                .left(px(FILL_INSET))
                .right(px(FILL_INSET))
                .rounded_full()
                .when(checked, |fill| fill.bg(ui().accent_container))
                .id("segment-fill")
                .group_hover("segment", |s| s.bg(ui().hover))
                .group_active("segment", |s| s.bg(ui().pressed)),
        )
        .tooltip(move |_, context| crate::chrome::key_hint(tip, key, context))
        .child(div().relative().child(glyph))
}

/// `name` as a toolbar icon, inked as a [`segment`] that is `checked` or not inks its glyph.
fn icon(name: IconName, checked: bool) -> gpui::Svg {
    gpui::svg()
        .path(name.path())
        .text_color(if checked {
            ui().on_accent_container
        } else {
            ui().text_secondary
        })
        .size(px(size::ICON))
}

/// Left of the note speed thumb relative to its track.
fn speed_thumb_left(speed: f64) -> f32 {
    let fraction = ((speed - SPEED_RANGE.0) / (SPEED_RANGE.1 - SPEED_RANGE.0)).clamp(0.0, 1.0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "the travel is a few dozen pixels"
    )]
    let travel = SLIDER_TRAVEL as f32;
    fraction as f32 * travel
}

/// A [`SEGMENT_WIDTH`] by [`BUTTON`] bank segment for the command `id` showing `icon`, with the
/// command's short title as tooltip. Hover and press tint it; a `checked` button shows its icon
/// in the primary text colour, on the selected fill if `tinted`. Never in the Tab order: Tab
/// belongs to the chart view.
fn icon_button(
    id: u16,
    icon: Option<IconName>,
    enabled: bool,
    checked: bool,
    tinted: bool,
) -> Stateful<Div> {
    let ink = if checked && tinted {
        ui().on_accent_container
    } else if checked {
        ui().text
    } else if enabled {
        ui().text_secondary
    } else {
        ui().text_muted
    };
    let title = short_command_title(id);
    let key = crate::menus::shortcut(id);
    div()
        .id(("toolbar-btn", usize::from(id)))
        .flex_none()
        .w(px(SEGMENT_WIDTH))
        .h(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .relative()
        .group("icon-btn")
        .text_color(ink)
        .when(checked && tinted, |button| {
            button.child(
                div()
                    .absolute()
                    .top(px(FILL_INSET))
                    .bottom(px(FILL_INSET))
                    .left(px(FILL_INSET))
                    .right(px(FILL_INSET))
                    .rounded_full()
                    .bg(ui().accent_container),
            )
        })
        .when(enabled, |button| {
            button.cursor_pointer().child(hover_fill("icon-btn"))
        })
        .tooltip(move |_, context| crate::chrome::key_hint(title, key, context))
        .children(icon.map(|icon| {
            gpui::svg()
                .path(icon.path())
                .text_color(ink)
                .size(px(size::ICON))
                .relative()
        }))
}

/// The slider track: a 4px rail filled up to the thumb, and a bounds probe for click-to-seek.
fn slider_track(
    id: &'static str,
    width: f32,
    thumb_left: f32,
    track_x: Rc<std::cell::Cell<f32>>,
) -> Stateful<Div> {
    let fill_width = (thumb_left + SLIDER_THUMB * 0.5).clamp(0.0, width);
    let bounds_probe = gpui::canvas(
        move |bounds, _, _| {
            track_x.set(f32::from(bounds.origin.x));
        },
        |_, (), _, _| {},
    )
    .size_full();
    div()
        .id(id)
        .relative()
        .w(px(width))
        .h(px(size::CONTROL))
        .cursor_pointer()
        .child(bounds_probe)
        .child(
            div()
                .absolute()
                .left_0()
                .top(px((size::CONTROL - SLIDER_RAIL_HEIGHT) / 2.0))
                .w(px(width))
                .h_2()
                .rounded_full()
                .bg(ui().accent_container)
                .overflow_hidden()
                .child(div().h_full().w(px(fill_width)).rounded_full().bg(ui().accent)),
        )
}

/// The thumb on a [`slider_track`]: an MD3 Expressive bar handle centred in a
/// [`SLIDER_THUMB`]-wide hit area, narrowing under the pointer as the handle does while dragged.
fn slider_thumb(id: &'static str, left: f32) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .left(px(left))
        .top_0()
        .w(px(SLIDER_THUMB))
        .h(px(size::CONTROL))
        .flex()
        .justify_center()
        .group("slider-thumb")
        .child(
            div()
                .w(px(SLIDER_HANDLE_WIDTH))
                .h_full()
                .rounded_full()
                .bg(ui().accent)
                .group_hover("slider-thumb", |s| s.w(px(SLIDER_HANDLE_HOVERED_WIDTH)).bg(ui().accent_hover)),
        )
}

/// Normalized `0.0..=1.0` slider fraction for a pointer click at `click_x`.
fn slider_fraction(click_x: f32, track_x: f32, travel: i32) -> f32 {
    ((click_x - track_x - SLIDER_THUMB * 0.5) / travel as f32).clamp(0.0, 1.0)
}

/// Sign (`-1`, `0`, or `1`) of vertical scroll wheel motion.
fn wheel_sign(delta: ScrollDelta) -> i32 {
    let y = match delta {
        ScrollDelta::Lines(delta) => delta.y,
        ScrollDelta::Pixels(delta) => f32::from(delta.y),
    };
    if y > 0.0 {
        1
    } else if y < 0.0 {
        -1
    } else {
        0
    }
}

/// Extracts the concise toolbar title (the part after `\n`) from a command's i18n string.
fn short_command_title(id: u16) -> &'static str {
    let raw = i18n::string(id);
    raw.split_once('\n')
        .map(|(_, short)| short.trim())
        .filter(|short| !short.is_empty())
        .unwrap_or_else(|| raw.trim())
}

#[cfg(test)]
mod tests {
    use super::{
        CHART_ACTIONS, Control, FILE_ACTIONS, HISTORY_ACTIONS, NOTE_GROUPS, PLAY_CURSOR_ID,
        TOOL_MODES, ZOOM_ACTIONS, entry_text, short_command_title,
    };

    #[test]
    fn the_division_list_names_the_snaps_finest_last_then_custom() {
        let texts: Vec<_> = (0..Control::Division.entries())
            .map(|index| entry_text(Control::Division, index))
            .collect();
        assert_eq!(texts.len(), 18);
        assert_eq!(texts[0], "1/3");
        assert_eq!(texts[1], "1/4");
        assert_eq!(texts[2], "1/6");
        assert_eq!(texts[3], "1/8");
        assert_eq!(texts[16], "1/1920");
        assert_eq!(texts[17], "Custom");
    }

    #[test]
    fn the_timeline_list_runs_from_til_0_to_til_15() {
        assert_eq!(Control::Timeline.entries(), 16);
        assert_eq!(entry_text(Control::Timeline, 0), "TIL 0");
        assert_eq!(entry_text(Control::Timeline, 15), "TIL 15");
    }

    #[test]
    fn dynamic_chart_timelines_include_high_sla_slp_ids() {
        use super::chart_timelines;
        use chunithm_fumen::model::{Chart, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, Tick};

        let mut chart = Chart::new_default();
        let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 0, 4);
        slide.timeline = 20;
        let mut air = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(0), 8, 4);
        air.timeline = 21;
        chart.notes.push(slide);
        chart.notes.push(air);
        chart.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: 151,
            tick: Tick(0),
            speed: -1000.0,
        });

        let (all, used) = chart_timelines(&chart, 0);
        assert!(all.contains(&0) && all.contains(&15));
        assert!(all.contains(&20) && all.contains(&21) && all.contains(&151));
        assert!(used.contains(&20) && used.contains(&21) && used.contains(&151));
    }

    #[test]
    fn glide_stretches_and_lands_one_segment_wide() {
        use super::{SEGMENT_WIDTH, glide_duration, glide_span};

        for (from, to) in [(0.0, 600.0), (600.0, 0.0)] {
            let (start, _) = glide_span(from, to, 0.0);
            let (end, _) = glide_span(from, to, 1.0);
            assert!((start - from).abs() < 1e-3 && (end - to).abs() < 1e-3);
            // The tile stretches toward its target but never shrinks below a segment, and lands
            // one segment wide.
            for step in 0..=10 {
                let (_, width) = glide_span(from, to, step as f32 / 10.0);
                assert!(width >= SEGMENT_WIDTH - 1e-3 && width <= SEGMENT_WIDTH + (to - from).abs());
            }
            assert!((glide_span(from, to, 1.0).1 - SEGMENT_WIDTH).abs() < 1e-3);
            // The tile moves without jumps between 120 Hz frames.
            let mut last = glide_span(from, to, 0.0);
            for step in 1..=60 {
                let now = glide_span(from, to, step as f32 / 60.0);
                assert!(
                    (now.0 - last.0).abs() < 40.0 && (now.0 + now.1 - last.0 - last.1).abs() < 40.0
                );
                last = now;
            }
        }
        // A step to the next segment is quick; a long jump takes longer, capped.
        assert!(glide_duration(0.2, 40.0) < 0.13);
        assert!((glide_duration(0.2, 2000.0) - 0.22).abs() < 1e-6);
    }

    #[test]
    fn gliding_indicator_positions_increase_across_note_and_tool_trays() {
        use super::{NOTE_BUTTON_WIDTH, NOTE_GROUP_GAP, TRAY_PAD, note_button_x, tool_button_x};
        use crate::pen::NoteType;
        use crate::shell::Tool;

        assert!(note_button_x(NoteType::Tap) < note_button_x(NoteType::ExTap));
        assert!(note_button_x(NoteType::Flick) < note_button_x(NoteType::Slide));
        assert!(note_button_x(NoteType::Hold) < note_button_x(NoteType::AirUp));

        // Each indicator sits on its button: past its tray's padding and the buttons before it.
        assert!((note_button_x(NoteType::Tap) - TRAY_PAD).abs() < f32::EPSILON);
        assert!(
            (note_button_x(NoteType::Flick) - (TRAY_PAD + 2.0 * NOTE_BUTTON_WIDTH)).abs() < f32::EPSILON
        );
        let second_tray = 3.0 * NOTE_BUTTON_WIDTH + 2.0 * TRAY_PAD + NOTE_GROUP_GAP;
        assert!((note_button_x(NoteType::Slide) - (second_tray + TRAY_PAD)).abs() < f32::EPSILON);

        assert!(tool_button_x(Tool::Pen) < tool_button_x(Tool::Select));
        assert!(tool_button_x(Tool::Select) < tool_button_x(Tool::Eraser));
        assert!(tool_button_x(Tool::Eraser) < tool_button_x(Tool::Attribute));
    }

    #[test]
    fn toolbar_tooltips_show_only_short_titles_without_subtext() {
        assert_eq!(short_command_title(PLAY_CURSOR_ID), "Play");
        assert_eq!(short_command_title(0x8016), "Pen");
        assert_eq!(short_command_title(0x808b), "Proofread");
        assert_eq!(short_command_title(0x802a), "AIR-CRUSH Control");

        let all_ids = FILE_ACTIONS
            .into_iter()
            .chain(HISTORY_ACTIONS)
            .chain(CHART_ACTIONS)
            .chain(TOOL_MODES)
            .chain(ZOOM_ACTIONS)
            .chain(NOTE_GROUPS.into_iter().flatten().copied())
            .chain(std::iter::once(PLAY_CURSOR_ID));
        for id in all_ids {
            let title = short_command_title(id);
            assert!(!title.is_empty(), "empty tooltip title for command {id:#x}");
            assert!(
                !title.contains('\n'),
                "tooltip title for command {id:#x} should be single-line"
            );
        }
    }
}
