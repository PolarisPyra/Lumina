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

use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use crate::icons::IconName;
use gpui::{
    App, Div, Image, ImageFormat, MouseButton, MouseDownEvent, Pixels, Point, ScrollDelta, ScrollEvent, Stateful,
    Window, deferred, div, prelude::*, px,
};
use margrete_model::{TICKS_PER_BAR, Tick};

use super::playback::{VOLUME_RANGE, volume_position};
use super::snap_dialog::{FractionDialog, Kind};
use super::{Command, Game, SNAPS, Shell, Tool};
use crate::design::{TypeScale as _, radius, size, ui};
use crate::i18n;
use crate::icons;
use crate::pen::NoteType;
use crate::sekai::{DIVISIONS, SIZES, SPEED_RANGE, Tool as SekaiTool, paint_glyph, trim};

/// Side of every toolbar button.
const BUTTON: f32 = size::ROW;
/// Width of a segment of the tool and note banks: wider than tall, so the selection reads as a step.
const SEGMENT_W: f32 = 40.0;
/// Width of a note-palette button.
const NOTE_BTN_W: f32 = SEGMENT_W;
/// Inner padding of a bank, around its segments.
const TRAY_PAD: f32 = 2.0;
/// Height of a bank and of a selector field: a button and the bank's padding.
const FIELD_H: f32 = BUTTON + 2.0 * TRAY_PAD;
/// Space between neighbouring banks and fields on a toolbar row, and between the rows' banks:
/// one step of the shell's 8px grid, so every gap in the chrome is the same.
const GROUP_GAP: f32 = 8.0;
/// Space between the note-palette groups.
const NOTE_GROUP_GAP: f32 = GROUP_GAP;
/// Widths of the Division and Timeline selectors, wide enough for their longest entry.
const DIVISION_W: f32 = 96.0;
const TIMELINE_W: f32 = 96.0;
/// Width of the Project SEKAI note width combo, which fits "Width 12".
const SEKAI_WIDTH_W: f32 = 112.0;
/// Narrowest width of a selector's drop-down list.
const LIST_MIN_W: f32 = 160.0;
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
const SLIDER_TRACK_W: f32 = 64.0;
const SLIDER_TRAVEL: i32 = 64 - 12;
/// Entries of the timeline combo box, `TIL 0` to `TIL 15` (`FUN_1400e8ad0`).
const TIMELINES: usize = 16;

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
            note_duration: 0.2,
            last_tool: tool,
            tool_from_x: tool_x,
            tool_to_x: tool_x,
            tool_started: now,
            tool_duration: 0.15,
            last_game: game,
            game_from_x: game_thumb_x(game),
            game_to_x: game_thumb_x(game),
            game_started: now,
            popup_key: None,
            popup_started: None,
            now,
            fast: 0.15,
            normal: 0.2,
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
        let tool_active = self.tool_raw_t() < 1.0 && (self.tool_from_x - self.tool_to_x).abs() > 0.01;
        let popup_active = self.popup_started.is_some() && self.popup_progress() < 1.0;
        let game_active = self.game_raw_t() < 1.0 && (self.game_from_x - self.game_to_x).abs() > 0.01;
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
        lerp(self.game_from_x, self.game_to_x, ease_out_cubic(self.game_raw_t()))
    }

    /// Left edge and width of the gliding note-type indicator.
    fn note_indicator_span(&self) -> (f32, f32) {
        if !self.note_switched {
            return (self.note_to_x, SEGMENT_W);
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
        self.popup_started.map_or(1.0, |started| ease_out_cubic(self.raw_t(started, self.fast)))
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Share of the duration a glide to the next segment takes; switching should feel snappy.
const GLIDE_SCALE: f32 = 0.55;
/// Speed of a long glide past its base duration, in pixels per second.
const GLIDE_SPEED: f32 = 3200.0;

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
    let lead = ease_out_cubic((t / 0.8).min(1.0));
    let trail = ease_out_cubic(t);
    let (left, right) = if to >= from {
        (lerp(from, to, trail), lerp(from, to, lead) + SEGMENT_W)
    } else {
        (lerp(from, to, lead), lerp(from, to, trail) + SEGMENT_W)
    };
    (left, right - left)
}

/// Width of each segment of the editor switch, wide enough for "Project Sekai" with room to spare.
const GAME_SEGMENT_W: f32 = 120.0;
/// Inner padding of the editor switch, around its thumb.
const GAME_PAD: f32 = 4.0;
/// Space between the editor switch's two segments.
const GAME_GAP: f32 = 8.0;
/// Length of the thumb's slide from one editor to the other, in seconds. The editor swaps once
/// the slide lands, so the swap's heavy first frame never interrupts it.
pub(super) const GAME_GLIDE: f32 = 0.18;

/// Left edge of the editor switch's thumb on `game`'s segment.
fn game_thumb_x(game: Game) -> f32 {
    match game {
        Game::Chunithm => GAME_PAD,
        Game::Sekai => GAME_PAD + GAME_SEGMENT_W + GAME_GAP,
    }
}

/// Horizontal offset of `tool`'s segment inside the tool tray.
fn tool_button_x(tool: Tool) -> f32 {
    let index: u8 = match tool {
        Tool::Pen => 0,
        Tool::Select => 1,
        Tool::Eraser => 2,
        Tool::Attribute => 3,
    };
    TRAY_PAD + f32::from(index) * SEGMENT_W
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
    div().relative().flex().items_center().p(px(TRAY_PAD)).rounded(px(radius::CARD)).bg(ui().raised)
}

/// The hairline edge of a [`bank`], drawn over it so it takes no space in the layout.
fn bank_edge() -> Div {
    div().absolute().inset_0().rounded(px(radius::CARD)).border_1().border_color(ui().border)
}

/// Horizontal offset and width of each note group's tray inside the note palette.
fn note_tray_spans() -> impl Iterator<Item = (f32, f32)> {
    NOTE_GROUPS.into_iter().scan(0.0, |x, group| {
        #[expect(clippy::cast_precision_loss, reason = "a group holds a handful of buttons")]
        let width = group.len() as f32 * NOTE_BTN_W + 2.0 * TRAY_PAD;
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
            #[expect(clippy::cast_precision_loss, reason = "a group holds a handful of buttons")]
            Some(x + TRAY_PAD + index as f32 * NOTE_BTN_W)
        })
        .unwrap_or(TRAY_PAD)
}

fn note_command_id(note: NoteType) -> u16 {
    NoteType::COMMANDS.iter().find_map(|&(id, candidate)| (candidate == note).then_some(id)).unwrap_or(0x8019)
}

/// The Lucide icon of the toolbar command `id`: its menu icon, or Tag for the attribute tool,
/// which has none in the menus.
fn toolbar_icon(id: u16) -> Option<IconName> {
    icons::command_icon(id).or_else(|| (id == ATTRIBUTE_TOOL_ID).then_some(IconName::Tag))
}

/// The Attribute tool, which has no menu image of its own.
const ATTRIBUTE_TOOL_ID: u16 = 0x8045;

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

/// Text of the `index`th entry of `control`'s list (`FUN_1400e8ad0`): the snap as a fraction of a
/// bar, `1/n` as the status bar shows it, then "Custom" (string 345); or `TIL n`.
///
/// Margrete writes the snaps as "%1 Division" (string 346); the fraction says the same in fewer
/// characters and reads the same in both languages. The Project SEKAI selectors write their
/// division the same way, and their width as "Width 3".
fn entry_text(control: Control, index: usize) -> String {
    match control {
        Control::Division => {
            SNAPS.get(index).map_or_else(|| i18n::string(CUSTOM).into(), |snap| format!("1/{}", TICKS_PER_BAR / snap))
        }
        Control::SekaiDivision => format!("1/{}", DIVISIONS.get(index).copied().unwrap_or(1)),
        Control::SekaiWidth => {
            format!("{} {}", i18n::ui("Width", "幅"), trim(SIZES.get(index).copied().unwrap_or(1.0) * 2.0))
        }
        Control::Timeline | Control::Speed | Control::Volume => format!("TIL {index}"),
    }
}

/// Standard toolbar resource definition (bitmap 128).
pub(super) const STANDARD: [Item; 18] = {
    use Item::{Button as B, Separator as S};
    [
        B(0xe100),
        B(0xe101),
        B(0xe103),
        S,
        B(0x800f),
        B(0x8008),
        B(0x808b),
        S,
        B(0xe12b),
        B(0xe12c),
        S,
        B(0xe123),
        B(0xe122),
        B(0xe125),
        S,
        B(0x8007),
        S,
        B(0x808a),
    ]
};
/// Edit toolbar resource definition (bitmap 127).
pub(super) const EDIT: [Item; 10] = {
    use Item::{Button as B, Control as C, Separator as S};
    [
        B(0x8016),
        B(0x8017),
        B(0x8018),
        B(0x8045),
        S,
        B(0x8012),
        B(0x8013),
        S,
        C(0x802d, Control::Division),
        C(0x802e, Control::Timeline),
    ]
};
/// Notes toolbar resource definition (bitmap 312).
pub(super) const NOTES: [Item; 24] = {
    use Item::{Button as B, Separator as S};
    [
        B(0x8019),
        B(0x801a),
        B(0x801b),
        S,
        B(0x801d),
        B(0x801e),
        B(0x801c),
        S,
        B(0x801f),
        B(0x8020),
        B(0x8021),
        B(0x8022),
        B(0x8023),
        B(0x8025),
        S,
        B(0x8026),
        B(0x8027),
        B(0x8028),
        S,
        B(0x8029),
        B(0x802a),
        S,
        B(0x802b),
        B(0x8104),
    ]
};
/// Play at Speed toolbar resource definition (bitmap 539), plus volume control.
pub(super) const PLAY_AT_SPEED: [Item; 4] =
    [Item::Button(0x80fc), Item::Control(0x80fd, Control::Speed), Item::Separator, Item::Extra(Control::Volume)];
/// Bitmap 326, whose images only the menus show.
pub(super) const MENU_IMAGES: [Item; 24] = {
    let ids: [u16; 24] = [
        0x8054, 0x8058, 0x805a, 0x805c, 0x804b, 0x804c, 0x80c5, 0x80c6, 0x80c7, 0x80c8, 0x80c9, 0x80ca, 0x80cb, 0x80cc,
        0x80cd, 0x80ce, 0x80cf, 0x80d0, 0x80d1, 0x80d2, 0x8100, 0x80d3, 0x80d4, 0x8117,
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
const FILE_ACTIONS: [u16; 4] = [0xe100, 0xe101, 0xe103, 0x800f]; // New, Open, Save, Export
const HISTORY_ACTIONS: [u16; 2] = [0xe12b, 0xe12c]; // Undo, Redo
const CHART_ACTIONS: [u16; 2] = [0x8008, 0x808b]; // Chart Property, Proofread
const TOOL_MODES: [u16; 4] = [0x8016, 0x8017, 0x8018, 0x8045]; // Pen, Select, Eraser, Attribute
const ZOOM_ACTIONS: [u16; 2] = [0x8013, 0x8012]; // Zoom Out, Zoom In
const SEKAI_FILE_ACTIONS: [u16; 3] = [0xe100, 0xe101, 0xe103]; // New, Open, Save
/// The Pen and Select tools, whose icons and titles the Project SEKAI tool tray shows.
const PEN_TOOL_ID: u16 = 0x8016;
const SELECT_TOOL_ID: u16 = 0x8017;

/// Row 2 note-palette groups, each on a tray like the tool switcher's.
const NOTE_GROUPS: [&[u16]; 5] = [
    &[0x8019, 0x801a, 0x801b],                         // TAP, ExTAP, FLICK
    &[0x801d, 0x801e, 0x801c],                         // SLIDE Ctrl, SLIDE Step, HOLD
    &[0x801f, 0x8020, 0x8021, 0x8022, 0x8023, 0x8025], // AIR arrows
    &[0x8026, 0x8027, 0x8028],                         // AIR-HOLD, AIR-SLIDE Step, AIR-SLIDE Ctrl
    &[0x8029, 0x802a, 0x802b],                         // AIR-CRUSH Interval, Trace, DAMAGE
];

/// Play command id for the transport capsule.
const PLAY_CURSOR_ID: u16 = 0x8007;

/// One toolbar resource and its bitmap.
#[derive(Debug, Clone)]
pub(super) struct Toolbar {
    pub(super) image: Arc<Image>,
    items: &'static [Item],
}

impl Toolbar {
    pub(super) fn new(png: &'static [u8], items: &'static [Item]) -> Self {
        Self { image: Arc::new(Image::from_bytes(ImageFormat::Png, png.to_vec())), items }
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
    pub(super) fn render_top_chrome(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(self.render_menu_bar(window, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .pt(px(GROUP_GAP))
                    .gap(px(GROUP_GAP))
                    .child(self.render_toolbar_row(cx))
                    .children(self.render_note_row(cx)),
            )
            .pb(px(GROUP_GAP))
    }

    /// A strip as high as its banks, [`GROUP_GAP`] from the next; a press on it outside a control
    /// closes the open menu or list.
    fn toolbar_strip(cx: &mut Context<Self>) -> Div {
        div()
            .flex_none()
            .h(px(FIELD_H))
            .px(px(GROUP_GAP))
            .flex()
            .items_center()
            .gap(px(GROUP_GAP))
            .bg(ui().base)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.menus_open() || this.combo.is_some() {
                        this.close_menus();
                        this.combo = None;
                        cx.notify();
                    }
                }),
            )
    }

    fn command_strip(&self, groups: Vec<Div>, cx: &mut Context<Self>) -> Div {
        let commands = div()
            .id("toolbar-commands")
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(GROUP_GAP))
            .overflow_x_scroll()
            .children(groups);
        let strip = Self::toolbar_strip(cx).child(commands);
        // The editor switch sits at the right of the note row, or here when that row is hidden.
        if self.toolbar_shown(ToolbarId::Notes) { strip } else { strip.child(self.render_game_switch(cx)) }
    }

    /// The note row's strip: `content` from the left, the editor switch at the far right.
    fn note_strip(&self, content: Vec<Div>, cx: &mut Context<Self>) -> Div {
        Self::toolbar_strip(cx).children(content).child(div().flex_1()).child(self.render_game_switch(cx))
    }

    /// Dedicated first-class toolbar button for the Chart Browser workspace.
    fn render_chart_browser_button(cx: &mut Context<Self>) -> Div {
        let palette = ui();
        bank().flex_none().child(bank_edge()).child(
            div()
                .id("toolbar-chart-browser")
                .h(px(BUTTON))
                .px(px(10.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_color(palette.text)
                .cursor_pointer()
                .hover(|s| s.bg(palette.hover))
                .active(|s| s.bg(palette.pressed).rounded(px(radius::SMALL)))
                .tooltip(|_, cx| {
                    crate::chrome::key_hint(i18n::ui("Chart Browser", "譜面ブラウザ"), Some("Ctrl+Shift+O"), cx)
                })
                .child(div().type_body().whitespace_nowrap().child(i18n::ui("Chart Browser", "譜面ブラウザ")))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.open_chart_browser(window, cx);
                })),
        )
    }

    /// The command row: file, history and chart actions, the tool tray, the transport, the
    /// Division and Timeline selectors, then zoom. Every group is a [`bank`] of equal segments, the
    /// same height as the selectors, and the groups sit [`GROUP_GAP`] apart. Everything packs from
    /// the left; hiding a toolbar closes its gap.
    fn render_toolbar_row(&self, cx: &mut Context<Self>) -> Div {
        if self.game == Game::Sekai {
            return self.render_sekai_toolbar_row(cx);
        }
        let mut group = |ids: &[u16]| {
            bank().flex_none().child(bank_edge()).children(ids.iter().map(|&id| self.render_icon_button(id, false, cx)))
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
            .children(TOOL_MODES.into_iter().map(|id| self.render_icon_button(id, true, cx)));
        let mut groups: Vec<Div> = Vec::new();
        let edit = self.toolbar_shown(ToolbarId::Edit);
        groups.push(Self::render_chart_browser_button(cx));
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
                    .child(self.render_play_button(cx))
                    .child(self.render_volume_control(cx)),
            );
        }
        if edit {
            groups.extend([self.render_combo(Control::Division, cx), self.render_combo(Control::Timeline, cx)]);
        }
        if self.toolbar_shown(ToolbarId::Standard) {
            groups.push(zoom_group);
        }
        self.command_strip(groups, cx)
    }

    /// The note row: the note-type palette with its gliding indicator. `None` when hidden.
    fn render_note_row(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.toolbar_shown(ToolbarId::Notes) {
            return None;
        }
        if self.game == Game::Sekai {
            return Some(self.render_sekai_note_row(cx));
        }
        let indicator = selection_pill(self.ui_motion.note_indicator_span());
        // The trays are a layer of their own under the indicator, which glides across them.
        let trays = note_tray_spans().map(|(x, width)| {
            div()
                .absolute()
                .left(px(x))
                .top_0()
                .w(px(width))
                .h(px(FIELD_H))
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
                .children(group.iter().map(|&id| self.render_note_button(id, cx)))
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
        Some(self.note_strip(vec![palette], cx))
    }

    /// The Project SEKAI command row, shaped as the CHUNITHM one: file and history actions, the
    /// Pen and Select tray, the transport (Play, the music file and the note speed), the Division
    /// and Width selectors, then zoom, gated by the same toolbars.
    fn render_sekai_toolbar_row(&self, cx: &mut Context<Self>) -> Div {
        let mut group = |ids: &[u16]| {
            bank().flex_none().child(bank_edge()).children(ids.iter().map(|&id| self.render_icon_button(id, false, cx)))
        };
        let file_group = group(&SEKAI_FILE_ACTIONS);
        let history_group = group(&HISTORY_ACTIONS);
        let zoom_group = group(&ZOOM_ACTIONS);
        let sekai = self.sekai.read(cx);
        let (selecting, pen) = (sekai.tool() == SekaiTool::Select, sekai.pen());
        let tools = [(PEN_TOOL_ID, !selecting, pen), (SELECT_TOOL_ID, selecting, SekaiTool::Select)].map(
            |(id, checked, tool)| {
                icon_button(id, toolbar_icon(id), true, checked, true).on_click(cx.listener(move |this, _, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.sekai.update(cx, |sekai, cx| sekai.set_tool(tool, cx));
                }))
            },
        );
        let mut groups: Vec<Div> = Vec::new();
        let edit = self.toolbar_shown(ToolbarId::Edit);
        groups.push(Self::render_chart_browser_button(cx));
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
            .on_click(cx.listener(|this, _, window, cx| {
                this.close_menus();
                this.combo = None;
                this.sekai.update(cx, |_, cx| crate::sekai::Workspace::choose_music(window, cx));
            }));
            groups.push(
                bank()
                    .flex_none()
                    .pr(px(GROUP_GAP))
                    .child(bank_edge())
                    .child(self.render_play_button(cx))
                    .child(music)
                    .child(self.render_speed_control(cx)),
            );
        }
        if edit {
            groups.extend([self.render_combo(Control::SekaiDivision, cx), self.render_combo(Control::SekaiWidth, cx)]);
        }
        if self.toolbar_shown(ToolbarId::Standard) {
            groups.push(zoom_group);
        }
        self.command_strip(groups, cx)
    }

    /// The Project SEKAI note row, shaped as the CHUNITHM one: a tray of the note types, each
    /// drawn as the timeline draws it (critical or fake as placing would make it) with the Pen's
    /// type chosen, then a tray of the Critical and Fake modes.
    fn render_sekai_note_row(&self, cx: &mut Context<Self>) -> Div {
        let sekai = self.sekai.read(cx);
        let (pen, critical, fake) = (sekai.pen(), sekai.critical(), sekai.fake());
        let notes: Vec<_> = SekaiTool::NOTES
            .into_iter()
            .enumerate()
            .filter_map(|(index, tool)| {
                let ty = tool.note(critical, fake)?;
                let glyph =
                    gpui::canvas(|_, _, _| (), move |bounds, (), window, cx| paint_glyph(bounds, ty, window, cx))
                        .size_full();
                Some(segment(("sekai-note", index), tool.tip(), Some(tool.key()), tool == pen, glyph).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.close_menus();
                        this.combo = None;
                        this.sekai.update(cx, |sekai, cx| sekai.set_tool(tool, cx));
                    }),
                ))
            })
            .collect();
        let modes = [
            (false, IconName::Sparkles, i18n::ui("Critical", "クリティカル"), "C", critical),
            (true, IconName::Ghost, i18n::ui("Fake", "フェイク"), "F", fake),
        ]
        .map(|(is_fake, glyph, tip, key, on)| {
            segment(("sekai-mode", usize::from(is_fake)), tip, Some(key), on, icon(glyph, on)).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.sekai.update(cx, |sekai, cx| sekai.toggle_mode(is_fake, cx));
                },
            ))
        });
        self.note_strip(
            vec![
                bank().flex_none().child(bank_edge()).children(notes),
                bank().flex_none().child(bank_edge()).children(modes),
            ],
            cx,
        )
    }

    /// The switch between the CHUNITHM and Project SEKAI editors: a track with two equal segments
    /// and a thumb that starts sliding on the press; the editor swaps once it lands.
    fn render_game_switch(&self, cx: &mut Context<Self>) -> Div {
        // The thumb shares the segments' box (the track's content box), so it is centred on the
        // label it sits under both ways, whatever the track's border and padding.
        let thumb = div()
            .absolute()
            .left(px(self.ui_motion.game_thumb_left() - GAME_PAD))
            .top_0()
            .bottom_0()
            .w(px(GAME_SEGMENT_W))
            .rounded_full()
            .bg(ui().accent_container);
        let shown = self.shown_game();
        let segments = [(Game::Chunithm, "Chunithm"), (Game::Sekai, "Project Sekai")].into_iter().enumerate().map(
            |(index, (game, label))| {
                let picked = game == shown;
                div()
                    .id(("game-switch", index))
                    .relative()
                    .flex_none()
                    .w(px(GAME_SEGMENT_W))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .type_body()
                    .font_weight(if picked { gpui::FontWeight::SEMIBOLD } else { gpui::FontWeight::MEDIUM })
                    .text_color(if picked { ui().on_accent_container } else { ui().text_muted })
                    .when(!picked, |segment| segment.cursor_pointer().hover(|s| s.text_color(ui().text_secondary)))
                    .child(label)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.request_game(game, window, cx);
                        }),
                    )
            },
        );
        div()
            .relative()
            .flex_none()
            .h(px(FIELD_H))
            .p(px(GAME_PAD))
            .flex()
            .rounded_full()
            .bg(ui().interactive)
            .child(div().absolute().inset_0().rounded_full().border_1().border_color(ui().border))
            .child(div().relative().h_full().flex().items_center().gap(px(GAME_GAP)).child(thumb).children(segments))
    }

    /// The editor the switch shows as picked: the one it is sliding to, or the one shown.
    pub(super) fn shown_game(&self) -> Game {
        self.game_pending.unwrap_or(self.game)
    }

    /// Slides the editor switch to `game` at once and swaps the editor when the slide lands.
    fn request_game(&mut self, game: Game, window: &mut Window, cx: &mut Context<Self>) {
        self.close_menus();
        self.combo = None;
        if game == self.shown_game() {
            return;
        }
        self.game_pending = Some(game);
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs_f32(GAME_GLIDE)).await;
            this.update_in(cx, |this, window, cx| {
                if this.game_pending == Some(game) {
                    this.game_pending = None;
                    this.set_game(game, window, cx);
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
    fn render_icon_button(&self, id: u16, segment: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let command = Command::from_id(id);
        let enabled = command.is_some_and(|c| self.is_enabled(c, cx));
        let checked = enabled && command.is_some_and(|c| self.is_checked(c));
        icon_button(id, toolbar_icon(id), enabled, checked, !segment).when_some(
            command.filter(|_| enabled),
            |button, command| {
                button.on_click(cx.listener(move |this, _, window, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.run(command, window, cx);
                }))
            },
        )
    }

    /// Play, highlighted while playing.
    fn render_play_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let command = Command::from_id(PLAY_CURSOR_ID);
        let playing = match self.game {
            Game::Chunithm => self.playing(),
            Game::Sekai => self.sekai.read(cx).is_playing(),
        };
        icon_button(PLAY_CURSOR_ID, toolbar_icon(PLAY_CURSOR_ID), command.is_some(), playing, true).when_some(
            command,
            |button, command| {
                button.on_click(cx.listener(move |this, _, window, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.run(command, window, cx);
                }))
            },
        )
    }

    /// A note-palette button: the note type's toolbar bitmap. The selected type's frame is the
    /// palette's gliding indicator.
    fn render_note_button(&self, id: u16, cx: &mut Context<Self>) -> Stateful<Div> {
        let command = Command::from_id(id);
        let enabled = command.is_some_and(|c| self.is_enabled(c, cx));
        let icon = self.menu_icon(id).map(|icon| icon.render(!enabled, ui().text.to_rgb()));
        let title = short_command_title(id);
        let key = crate::menus::shortcut(id);
        div()
            .id(("note-btn", usize::from(id)))
            .flex_none()
            .relative()
            .w(px(NOTE_BTN_W))
            .h(px(BUTTON))
            .flex()
            .items_center()
            .justify_center()
            .group("note-btn")
            .when(enabled, |button| button.cursor_pointer().child(hover_fill("note-btn")))
            .tooltip(move |_, cx| crate::chrome::key_hint(title, key, cx))
            .children(icon.map(|icon| div().relative().child(icon)))
            .when_some(command.filter(|_| enabled), |button, command| {
                button.on_click(cx.listener(move |this, _, window, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.run(command, window, cx);
                }))
            })
    }

    /// The playback volume: a speaker button that opens the Play preferences, a click-to-seek
    /// slider and the level.
    fn render_volume_control(&self, cx: &mut Context<Self>) -> Div {
        let level = volume_position(self.settings.play_volume_bgm);
        let thumb_left = self.volume_thumb_left();
        let speaker = if level <= VOLUME_RANGE.0 { IconName::VolumeX } else { IconName::Volume2 };
        let label = div()
            .id("toolbar-vol-label")
            .flex_none()
            .w(px(SEGMENT_W))
            .h(px(BUTTON))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::CONTROL))
            .cursor_pointer()
            .text_color(ui().text_secondary)
            .hover(|s| s.bg(ui().hover))
            .active(|s| s.bg(ui().pressed))
            .tooltip(|_, cx| crate::chrome::hint(i18n::ui("Volume", "音量"), cx))
            .child(gpui::svg().path(speaker.path()).text_color(ui().text_secondary).size(px(size::ICON)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.open_preference_dialog(true, window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            );

        let track = slider_track("toolbar-vol-track", SLIDER_TRACK_W, thumb_left, Rc::clone(&self.volume_track_x))
            .child(slider_thumb("toolbar-vol-thumb", thumb_left).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    let level = volume_position(this.settings.play_volume_bgm);
                    this.gesture = super::Gesture::Volume { from: f32::from(event.position.x), level };
                    cx.stop_propagation();
                }),
            ))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    let click_x = f32::from(event.position.x);
                    let fraction = slider_fraction(click_x, this.volume_track_x.get(), SLIDER_TRAVEL);
                    let level = VOLUME_RANGE.0 + (fraction * (VOLUME_RANGE.1 - VOLUME_RANGE.0) as f32).round() as i32;
                    this.set_bgm_volume(level);
                    this.gesture =
                        super::Gesture::Volume { from: click_x, level: volume_position(this.settings.play_volume_bgm) };
                    cx.stop_propagation();
                    cx.notify();
                }),
            );

        let readout = div().w_5().flex().justify_end().type_caption().tabular().child(format!("{level}"));

        div()
            .flex()
            .items_center()
            .gap_2()
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                let step = wheel_sign(event.delta);
                if step != 0 {
                    this.set_bgm_volume(this.settings.play_volume_bgm + step);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(label)
            .child(track)
            .child(readout)
    }

    /// The Project SEKAI preview's note speed, as the volume is shown: a gauge, a click-to-seek
    /// slider over [`SPEED_RANGE`] and the speed. The wheel steps it.
    fn render_speed_control(&self, cx: &mut Context<Self>) -> Div {
        let speed = self.sekai.read(cx).speed();
        let thumb_left = speed_thumb_left(speed);
        let gauge = div()
            .id("toolbar-speed-label")
            .flex_none()
            .w(px(SEGMENT_W))
            .h(px(BUTTON))
            .flex()
            .items_center()
            .justify_center()
            .tooltip(|_, cx| crate::chrome::hint(i18n::ui("Note speed", "ノーツ速度"), cx))
            .child(icon(IconName::Gauge, false));
        let track = slider_track("toolbar-speed-track", SLIDER_TRACK_W, thumb_left, Rc::clone(&self.speed_track_x))
            .child(slider_thumb("toolbar-speed-thumb", thumb_left).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    let speed = this.sekai.read(cx).speed();
                    this.gesture = super::Gesture::Speed { from: f32::from(event.position.x), speed };
                    cx.stop_propagation();
                }),
            ))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    let click_x = f32::from(event.position.x);
                    let fraction = slider_fraction(click_x, this.speed_track_x.get(), SLIDER_TRAVEL);
                    let speed = SPEED_RANGE.0 + f64::from(fraction) * (SPEED_RANGE.1 - SPEED_RANGE.0);
                    this.sekai.update(cx, |sekai, cx| sekai.set_speed(speed, cx));
                    this.gesture = super::Gesture::Speed { from: click_x, speed: this.sekai.read(cx).speed() };
                    cx.stop_propagation();
                    cx.notify();
                }),
            );
        let readout = div().w_8().flex().justify_end().type_caption().tabular().child(format!("{speed:.1}"));
        div()
            .flex()
            .items_center()
            .gap_2()
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                let step = wheel_sign(event.delta);
                if step != 0 {
                    this.sekai.update(cx, |sekai, cx| sekai.step_speed(step > 0, cx));
                    cx.stop_propagation();
                }
            }))
            .child(gauge)
            .child(track)
            .child(readout)
    }

    /// The Project SEKAI note speed thumb was dragged to `position` after being pressed at
    /// `press` with the speed `start`.
    pub(super) fn drag_speed(&mut self, (press_x, start): (f32, f64), position: Point<Pixels>, cx: &mut Context<Self>) {
        let delta =
            f64::from((f32::from(position.x) - press_x) / SLIDER_TRAVEL as f32) * (SPEED_RANGE.1 - SPEED_RANGE.0);
        self.sekai.update(cx, |sekai, cx| sekai.set_speed(start + delta, cx));
    }

    /// The entry of `control`'s list the combo box shows.
    pub(super) fn combo_selected(&self, control: Control, cx: &App) -> usize {
        let snap_dialog = self
            .dialog
            .as_ref()
            .and_then(super::OpenDialog::view::<FractionDialog>)
            .is_some_and(|dialog| dialog.read(cx).kind == Kind::Snap);
        match control {
            Control::Division if snap_dialog => SNAPS.len(),
            Control::Division => SNAPS.iter().position(|&snap| snap == self.snap).unwrap_or(SNAPS.len()),
            Control::SekaiDivision => {
                let division = self.sekai.read(cx).division();
                DIVISIONS.iter().position(|&d| d == division).unwrap_or(0)
            }
            Control::SekaiWidth => {
                let size = self.sekai.read(cx).size();
                SIZES.iter().position(|&s| (s - size).abs() < 1e-9).unwrap_or(0)
            }
            Control::Timeline | Control::Speed | Control::Volume => usize::try_from(self.timeline).unwrap_or(0),
        }
    }

    /// The Division or Timeline selector: a bordered field with the chosen entry and a caret, and its
    /// drop-down list while open.
    fn render_combo(&self, control: Control, cx: &mut Context<Self>) -> Div {
        let selected = self.combo_selected(control, cx);
        let open = self.combo.is_some_and(|list| list.control == control);
        let width = match control {
            Control::Division => DIVISION_W,
            Control::SekaiWidth => SEKAI_WIDTH_W,
            _ => TIMELINE_W,
        };
        let popup_t = self.ui_motion.popup_progress();
        let list = self
            .combo
            .filter(|list| list.control == control)
            .map(|list| deferred(Self::render_list(list, selected, width, popup_t, cx)).with_priority(1));

        // The list opens on press (not on click) and swallows the press, as the Win32 combo box
        // does, so the trigger handles the mouse down itself instead of `on_click`.
        let trigger = div()
            .id(("combo", control as usize))
            .h(px(FIELD_H))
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
            .when(!open, |field| field.hover(|s| s.bg(ui().hover)))
            .tooltip(move |_, cx| {
                let name = match control {
                    Control::Division | Control::SekaiDivision => i18n::ui("Division", "分割"),
                    Control::SekaiWidth => i18n::ui("Width", "幅"),
                    Control::Timeline | Control::Speed | Control::Volume => i18n::ui("Timeline", "タイムライン"),
                };
                crate::chrome::hint(name, cx)
            })
            .active(|s| s.bg(ui().pressed))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .type_body()
                    .tabular()
                    .child(entry_text(control, selected)),
            )
            // The caret sits in a well of its own behind a hairline, like a native drop-down button.
            .child(
                div().flex_none().h_full().px_2().flex().items_center().border_l_1().border_color(ui().border).child(
                    gpui::svg()
                        .path((if open { IconName::ChevronUp } else { IconName::ChevronDown }).path())
                        .size(px(size::ICON_SM))
                        .text_color(if open { ui().text } else { ui().text_secondary }),
                ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.close_menus();
                    let next = if this.combo.is_some_and(|l| l.control == control) {
                        None
                    } else {
                        Some(ComboList { control, hot: this.combo_selected(control, cx) })
                    };
                    this.combo = next;
                    cx.stop_propagation();
                    cx.notify();
                }),
            );

        div().relative().child(trigger).children(list)
    }

    /// The drop-down list of a selector: an overlay surface of [`size::ROW`] rows with a check
    /// column. Up, Down, Enter and Esc work on it (`Shell::list_key`).
    fn render_list(
        list: ComboList,
        selected: usize,
        width: f32,
        popup_t: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entries =
            (0..list.control.entries()).map(|index| {
                let hot = index == list.hot;
                let chosen = index == selected;
                let check =
                    div().flex_none().size(px(size::ICON)).flex().items_center().justify_center().children(
                        chosen.then(|| {
                            gpui::svg().path((IconName::Check).path()).size(px(size::ICON)).text_color(ui().text)
                        }),
                    );
                div()
                    .id(("combo-entry", index))
                    .h(px(size::ROW))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(radius::CONTROL))
                    .cursor_pointer()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .type_body()
                    .tabular()
                    .when(hot, |entry| entry.bg(ui().hover))
                    .child(check)
                    .child(entry_text(list.control, index))
                    .on_hover(cx.listener(move |this, &entered, _, cx| {
                        if let Some(open) = this.combo.as_mut().filter(|_| entered) {
                            open.hot = index;
                            cx.notify();
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            this.choose(list.control, index, window, cx);
                            cx.notify();
                        }),
                    )
            });
        div()
            .id("combo-list")
            .occlude()
            .absolute()
            .left_0()
            .top(px(FIELD_H + 4.0 - 4.0 * (1.0 - popup_t)))
            .min_w(px(width.max(LIST_MIN_W)))
            .p_1()
            .rounded(px(radius::OVERLAY))
            .border_1()
            .border_color(ui().border_strong)
            .bg(ui().overlay)
            .shadow_lg()
            .when(popup_t < 1.0, |popup| popup.opacity(0.2 + 0.8 * popup_t))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(entries)
    }

    /// While a list is open, a cover over the window that closes the list on a click.
    pub(super) fn render_combo_dismiss(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.combo.map(|_| {
            let cover = div().absolute().inset_0().occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| {
                this.combo = None;
                cx.notify();
            }));
            deferred(cover).with_priority(0)
        })
    }

    /// Closes the open list and acts on its `index`th entry.
    pub(super) fn choose(&mut self, control: Control, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.combo = None;
        match control {
            Control::Division => match SNAPS.get(index) {
                Some(&snap) => self.snap = snap,
                None => self.open_fraction_dialog(Kind::Snap, None, window, cx),
            },
            Control::SekaiDivision => {
                if let Some(&division) = DIVISIONS.get(index) {
                    self.sekai.update(cx, |sekai, cx| sekai.set_division(division, cx));
                }
            }
            Control::SekaiWidth => {
                if let Some(&size) = SIZES.get(index) {
                    self.sekai.update(cx, |sekai, cx| sekai.set_size(size, cx));
                }
            }
            Control::Timeline | Control::Speed | Control::Volume => self.timeline = i32::try_from(index).unwrap_or(0),
        }
    }

    /// Left of the playback volume thumb relative to its track.
    fn volume_thumb_left(&self) -> f32 {
        let level = volume_position(self.settings.play_volume_bgm);
        let offset = (level - VOLUME_RANGE.0) * SLIDER_TRAVEL / (VOLUME_RANGE.1 - VOLUME_RANGE.0);
        #[expect(clippy::cast_precision_loss, reason = "the offset is at most the travel")]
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
    pub(super) fn render_status_bar(&self, cx: &gpui::Context<Self>) -> impl IntoElement {
        let item = |text: String| div().whitespace_nowrap().type_caption().tabular().child(text);
        let status_message = match self.game {
            Game::Chunithm => (self.message.as_ref() != i18n::string(super::READY)).then(|| self.message.clone()),
            Game::Sekai => Some(self.sekai.read(cx).status()),
        };
        let right_side = if let Some(export) = &self.video_export {
            let frac = export.progress.fraction().clamp(0.0, 1.0);
            let pct = (frac * 100.0).round() as u32;
            let label = match export.progress.phase() {
                super::video_export::PHASE_PREPARING => i18n::ui("Preparing audio...", "音声を準備中...").to_owned(),
                super::video_export::PHASE_FINALIZING => {
                    i18n::ui("Finalizing video...", "動画を仕上げ中...").to_owned()
                }
                _ => format!("{} {pct}%", i18n::ui("Exporting video", "動画を書き出し中")),
            };
            let track_w = 140.0_f32;
            let fill_w = (track_w * frac).clamp(2.0, track_w);
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .child(div().whitespace_nowrap().type_caption().tabular().child(label))
                .child(
                    div()
                        .w(px(track_w))
                        .h(px(6.0))
                        .rounded(px(3.0))
                        .bg(ui().raised)
                        .border_1()
                        .border_color(ui().border)
                        .overflow_hidden()
                        .child(div().h_full().w(px(fill_w)).rounded(px(3.0)).bg(ui().accent)),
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
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.cancel_video_export(cx))),
                )
        } else {
            let items: Vec<Div> = match self.game {
                Game::Chunithm => self.status_items(item),
                Game::Sekai => self.sekai.read(cx).facts().into_iter().map(item).collect(),
            };
            div().flex_none().flex().items_center().gap_4().children(items)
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
                    .type_meta()
                    .line_height(px(size::ICON))
                    .children(status_message),
            )
            .child(right_side)
    }

    /// The CHUNITHM status bar's readouts: the playback's while playing, else the cursor's BPM,
    /// bar and beat, timeline and division.
    fn status_items(&self, item: impl Fn(String) -> Div) -> Vec<Div> {
        let mut items: Vec<Div> = Vec::with_capacity(5);
        if let Some(texts) = self.playback.as_ref().map(super::playback::Playback::status_texts) {
            items.push(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .type_caption()
                    .text_color(ui().success)
                    .child(div().size_1p5().rounded_full().bg(ui().success))
                    .child(i18n::ui("Live", "再生中")),
            );
            items.extend(texts.into_iter().map(item));
        } else if let Some(texts) = self.paused_playback.as_ref().map(super::playback::PausedPlayback::status_texts) {
            items.push(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .type_caption()
                    .text_color(ui().warning)
                    .child(div().size_1p5().rounded_full().bg(ui().warning))
                    .child(i18n::ui("Paused", "一時停止")),
            );
            items.extend(texts.into_iter().map(item));
        } else {
            let cursor = self.cursor.max(0);
            let bpm = self
                .chart
                .events
                .bpm_changes
                .iter()
                .rev()
                .find(|ev| ev.tick.0 <= cursor)
                .map_or(self.chart.meta.main_bpm, |ev| ev.bpm);
            let (bar, offset) = self.chart.events.bar_offset_at(Tick(cursor));
            let beat = offset / 480;
            items.push(item(format!("BPM {bpm:.2}")));
            items.push(item(format!("Bar {} : {}", bar + 1, beat + 1)));
            items.push(item(format!("TIL {}", self.timeline)));
            items.push(item(format!("1/{}", (TICKS_PER_BAR / self.snap.max(1)).max(1))));
        }
        items
    }
}

/// A [`SEGMENT_W`] by [`BUTTON`] bank segment showing `glyph`, with `tip` as tooltip, on the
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
        .w(px(SEGMENT_W))
        .h(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .relative()
        .group("segment")
        .text_color(if checked { ui().on_accent_container } else { ui().text_secondary })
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
        .tooltip(move |_, cx| crate::chrome::key_hint(tip, key, cx))
        .child(div().relative().child(glyph))
}

/// `name` as a toolbar icon, inked as a [`segment`] that is `checked` or not inks its glyph.
fn icon(name: IconName, checked: bool) -> gpui::Svg {
    gpui::svg()
        .path(name.path())
        .text_color(if checked { ui().on_accent_container } else { ui().text_secondary })
        .size(px(size::ICON))
}

/// Left of the note speed thumb relative to its track.
fn speed_thumb_left(speed: f64) -> f32 {
    let fraction = ((speed - SPEED_RANGE.0) / (SPEED_RANGE.1 - SPEED_RANGE.0)).clamp(0.0, 1.0);
    #[expect(clippy::cast_precision_loss, reason = "the travel is a few dozen pixels")]
    let travel = SLIDER_TRAVEL as f32;
    fraction as f32 * travel
}

/// A [`SEGMENT_W`] by [`BUTTON`] bank segment for the command `id` showing `icon`, with the
/// command's short title as tooltip. Hover and press tint it; a `checked` button shows its icon
/// in the primary text colour, on the selected fill if `tinted`. Never in the Tab order: Tab
/// belongs to the chart view.
fn icon_button(id: u16, icon: Option<IconName>, enabled: bool, checked: bool, tinted: bool) -> Stateful<Div> {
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
        .w(px(SEGMENT_W))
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
        .when(enabled, |button| button.cursor_pointer().child(hover_fill("icon-btn")))
        .tooltip(move |_, cx| crate::chrome::key_hint(title, key, cx))
        .children(icon.map(|icon| gpui::svg().path(icon.path()).text_color(ink).size(px(size::ICON)).relative()))
}

/// The slider track: a 4px rail filled up to the thumb, and a bounds probe for click-to-seek.
fn slider_track(id: &'static str, width: f32, thumb_left: f32, track_x: Rc<std::cell::Cell<f32>>) -> Stateful<Div> {
    let fill_w = (thumb_left + SLIDER_THUMB * 0.5).clamp(0.0, width);
    let bounds_probe = gpui::canvas(
        move |bounds, _, _| {
            track_x.set(f32::from(bounds.origin.x));
        },
        |_, (), _, _| {},
    )
    .size_full();
    div().id(id).relative().w(px(width)).h(px(size::CONTROL)).cursor_pointer().child(bounds_probe).child(
        div()
            .absolute()
            .left_0()
            .top(px((size::CONTROL - 8.0) / 2.0))
            .w(px(width))
            .h_2()
            .rounded_full()
            .bg(ui().accent_container)
            .overflow_hidden()
            .child(div().h_full().w(px(fill_w)).rounded_full().bg(ui().accent)),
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
                .w(px(4.0))
                .h_full()
                .rounded_full()
                .bg(ui().accent)
                .group_hover("slider-thumb", |s| s.w(px(2.0)).bg(ui().accent_hover)),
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
    raw.split_once('\n').map(|(_, short)| short.trim()).filter(|short| !short.is_empty()).unwrap_or_else(|| raw.trim())
}

#[cfg(test)]
mod tests {
    use super::{
        CHART_ACTIONS, Control, FILE_ACTIONS, HISTORY_ACTIONS, NOTE_GROUPS, PLAY_CURSOR_ID, TOOL_MODES, ZOOM_ACTIONS,
        entry_text, short_command_title,
    };

    #[test]
    fn the_division_list_names_the_snaps_finest_last_then_custom() {
        let texts: Vec<_> =
            (0..Control::Division.entries()).map(|index| entry_text(Control::Division, index)).collect();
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
    fn glide_stretches_and_lands_one_segment_wide() {
        use super::{SEGMENT_W, glide_duration, glide_span};

        for (from, to) in [(0.0, 600.0), (600.0, 0.0)] {
            let (start, _) = glide_span(from, to, 0.0);
            let (end, _) = glide_span(from, to, 1.0);
            assert!((start - from).abs() < 1e-3 && (end - to).abs() < 1e-3);
            // The tile stretches toward its target but never shrinks below a segment, and lands
            // one segment wide.
            for step in 0..=10 {
                let (_, width) = glide_span(from, to, step as f32 / 10.0);
                assert!(width >= SEGMENT_W - 1e-3 && width <= SEGMENT_W + (to - from).abs());
            }
            assert!((glide_span(from, to, 1.0).1 - SEGMENT_W).abs() < 1e-3);
            // The tile moves without jumps between 120 Hz frames.
            let mut last = glide_span(from, to, 0.0);
            for step in 1..=60 {
                let now = glide_span(from, to, step as f32 / 60.0);
                assert!((now.0 - last.0).abs() < 40.0 && (now.0 + now.1 - last.0 - last.1).abs() < 40.0);
                last = now;
            }
        }
        // A step to the next segment is quick; a long jump takes longer, capped.
        assert!(glide_duration(0.2, 40.0) < 0.13);
        assert!((glide_duration(0.2, 2000.0) - 0.22).abs() < 1e-6);
    }

    #[test]
    fn gliding_indicator_positions_increase_across_note_and_tool_trays() {
        use super::{NOTE_BTN_W, NOTE_GROUP_GAP, TRAY_PAD, note_button_x, tool_button_x};
        use crate::pen::NoteType;
        use crate::shell::Tool;

        assert!(note_button_x(NoteType::Tap) < note_button_x(NoteType::ExTap));
        assert!(note_button_x(NoteType::Flick) < note_button_x(NoteType::Slide));
        assert!(note_button_x(NoteType::Hold) < note_button_x(NoteType::AirUp));

        // Each indicator sits on its button: past its tray's padding and the buttons before it.
        assert!((note_button_x(NoteType::Tap) - TRAY_PAD).abs() < f32::EPSILON);
        assert!((note_button_x(NoteType::Flick) - (TRAY_PAD + 2.0 * NOTE_BTN_W)).abs() < f32::EPSILON);
        let second_tray = 3.0 * NOTE_BTN_W + 2.0 * TRAY_PAD + NOTE_GROUP_GAP;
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
            assert!(!title.contains('\n'), "tooltip title for command {id:#x} should be single-line");
        }
    }
}
