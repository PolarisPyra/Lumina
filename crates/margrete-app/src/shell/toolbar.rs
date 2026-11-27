//! The modern two-row top chrome (unified header + note palette & transport bar) and status bar.
//!
//! Row 1 unifies the four consolidated menu triggers (`File`, `Edit`, `View`, `Tools`), quick
//! file/history actions, a recessed editing-tool segmented control, and grid/timeline/zoom
//! controls. Row 2 pairs six recessed note-type trays with a DAW-style transport & audio capsule.

// Rust guideline compliant 2026-10-09

use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui::{
    App, Div, FontWeight, Image, ImageFormat, MouseButton, MouseDownEvent, Pixels, Point, Rgba, ScrollDelta,
    ScrollWheelEvent, Stateful, Window, deferred, div, prelude::*, px, rgb,
};
use margrete_model::{TICKS_PER_BAR, Tick};

use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, BAR_HEIGHT, CHECK, CHROME_BG, CHROME_BORDER, DIVIDER, HOVER_BG, INK_DISABLED,
    INK_MUTED, INK_PRIMARY, PILL_BG, PLAYING_BG, PLAYING_BORDER, PLAYING_INK, PRESSED_BG, SUBBAR_BG, SURFACE,
    SURFACE_BORDER, TRAY_BG, TRAY_BORDER, popup_shadow, runs,
};
use super::playback::{VOLUME_RANGE, volume_position};
use super::snap_dialog::{FractionDialog, Kind};
use super::{Command, SNAPS, Shell, Tool};
use crate::i18n;
use crate::pen::NoteType;

/// Height of the secondary Note Palette + Transport bar (Row 2).
const SUBBAR_HEIGHT: f32 = 42.0;
/// Height of the status bar and its horizontal padding.
const STATUS_BAR: (f32, f32) = (28.0, 12.0);
/// Dimensions of the modern volume slider inside the transport capsule.
const SLIDER_THUMB: f32 = 12.0;
const VOLUME_TRACK_W: f32 = 64.0;
const VOLUME_TRAVEL: i32 = 64 - 12;
/// Entries of the timeline combo box, `TIL 0` to `TIL 15` (`FUN_1400e8ad0`).
const TIMELINES: usize = 16;

/// Deterministic geometry for animated squircle trays in Row 1 and Row 2.
const TOOL_BTN_W: f32 = 28.0;
const TOOL_BTN_H: f32 = 26.0;
const TOOL_BTN_GAP: f32 = 2.0;
const NOTE_BTN_W: f32 = 28.0;
const NOTE_BTN_H: f32 = 26.0;
const NOTE_BTN_GAP: f32 = 2.0;
const TRAY_PAD: f32 = 2.0;
const TRAY_BORDER_PX: f32 = 1.0;
const NOTE_TRAY_GAP: f32 = 7.0;
/// Concentric squircle corner radii for inner controls and outer trays (`8 + 2 + 1 = 11`).
const SQUIRCLE_RADIUS: f32 = 8.0;
const TRAY_RADIUS: f32 = 11.0;

/// Motion timings (ms): crisp and responsive, never sluggish.
const NOTE_ANIM_MS: f32 = 150.0;
const TOOL_ANIM_MS: f32 = 135.0;
const POPUP_ANIM_MS: f32 = 105.0;

/// Runs of a crisp downward chevron for pill dropdowns.
const DROP_ARROW: [(u8, u8, u8); 4] = [(0, 0, 7), (1, 1, 5), (2, 2, 3), (3, 3, 1)];
const DROP_ARROW_SIZE: (f32, f32) = (7.0, 4.0);

/// Which floating popup is currently open, for snappy entrance motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PopupKey {
    TopMenu(usize),
    Combo(Control),
    Context,
    Attribute,
}

/// Frame-driven UI micro-animation state for toolbar indicators and popups.
///
/// Only requests animation frames while a transition is actively running (~105–150 ms), so idle
/// rendering costs zero extra CPU.
#[derive(Debug)]
pub(super) struct UiMotion {
    last_note: NoteType,
    note_from_x: f32,
    note_to_x: f32,
    note_started: Instant,
    note_switched: bool,

    last_tool: Tool,
    tool_from_x: f32,
    tool_to_x: f32,
    tool_started: Instant,

    popup_key: Option<PopupKey>,
    popup_started: Option<Instant>,
    now: Instant,
}

impl UiMotion {
    pub(super) fn new(note: NoteType, tool: Tool) -> Self {
        let now = Instant::now();
        let note_x = note_button_x(note);
        let tool_x = tool_button_x(tool);
        Self {
            last_note: note,
            note_from_x: note_x,
            note_to_x: note_x,
            note_started: now,
            note_switched: false,
            last_tool: tool,
            tool_from_x: tool_x,
            tool_to_x: tool_x,
            tool_started: now,
            popup_key: None,
            popup_started: None,
            now,
        }
    }

    /// Synchronizes transitions with the current shell state and schedules the next frame if any
    /// animation is still in flight.
    pub(super) fn sync(&mut self, note: NoteType, tool: Tool, popup: Option<PopupKey>, window: &mut Window) {
        let now = Instant::now();
        self.now = now;

        if note != self.last_note {
            self.note_from_x = self.note_indicator_x();
            self.note_to_x = note_button_x(note);
            self.note_started = now;
            self.note_switched = true;
            self.last_note = note;
        }

        if tool != self.last_tool {
            self.tool_from_x = self.tool_indicator_x();
            self.tool_to_x = tool_button_x(tool);
            self.tool_started = now;
            self.last_tool = tool;
        }

        if popup != self.popup_key {
            self.popup_key = popup;
            self.popup_started = popup.map(|_| now);
        }

        let note_active = self.note_switched && self.note_raw_t() < 1.0;
        let tool_active = self.tool_raw_t() < 1.0 && (self.tool_from_x - self.tool_to_x).abs() > 0.01;
        let popup_active = self.popup_started.is_some() && self.popup_progress() < 1.0;
        if note_active || tool_active || popup_active {
            window.request_animation_frame();
        }
    }

    fn note_raw_t(&self) -> f32 {
        (self.now.saturating_duration_since(self.note_started).as_secs_f32() * 1000.0 / NOTE_ANIM_MS).clamp(0.0, 1.0)
    }

    fn tool_raw_t(&self) -> f32 {
        (self.now.saturating_duration_since(self.tool_started).as_secs_f32() * 1000.0 / TOOL_ANIM_MS).clamp(0.0, 1.0)
    }

    /// Interpolated horizontal position of the gliding note-type pill in Row 2.
    fn note_indicator_x(&self) -> f32 {
        if !self.note_switched {
            return self.note_to_x;
        }
        lerp(self.note_from_x, self.note_to_x, ease_out_cubic(self.note_raw_t()))
    }

    /// Interpolated horizontal position of the gliding tool-mode pill in Row 1.
    fn tool_indicator_x(&self) -> f32 {
        lerp(self.tool_from_x, self.tool_to_x, ease_out_cubic(self.tool_raw_t()))
    }

    /// Eased `0.0..=1.0` entrance progress for floating menus and combo dropdowns.
    pub(super) fn popup_progress(&self) -> f32 {
        let Some(started) = self.popup_started else { return 1.0 };
        let raw = (self.now.saturating_duration_since(started).as_secs_f32() * 1000.0 / POPUP_ANIM_MS).clamp(0.0, 1.0);
        ease_out_cubic(raw)
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Exact horizontal offset of `tool`'s segment button inside the tool tray's padding box.
fn tool_button_x(tool: Tool) -> f32 {
    let idx = match tool {
        Tool::Pen => 0,
        Tool::Select => 1,
        Tool::Eraser => 2,
        Tool::Attribute => 3,
    };
    TRAY_PAD + idx as f32 * (TOOL_BTN_W + TOOL_BTN_GAP)
}

/// Exact horizontal offset of `note`'s button inside the Row 2 note-trays strip.
fn note_button_x(note: NoteType) -> f32 {
    let target_id = note_command_id(note);
    let tray_inset = TRAY_BORDER_PX + TRAY_PAD;
    let mut x = 0.0;
    for group in NOTE_GROUPS {
        x += tray_inset;
        for (i, &id) in group.iter().enumerate() {
            if id == target_id {
                return x;
            }
            x += NOTE_BTN_W;
            if i + 1 < group.len() {
                x += NOTE_BTN_GAP;
            }
        }
        x += tray_inset + NOTE_TRAY_GAP;
    }
    tray_inset
}

fn note_command_id(note: NoteType) -> u16 {
    NoteType::COMMANDS
        .iter()
        .find_map(|&(id, candidate)| (candidate == note).then_some(id))
        .unwrap_or(0x8019)
}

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
}

impl Control {
    /// Number of entries of the combo box's list: the snaps and Custom, or the timelines.
    pub(super) fn entries(self) -> usize {
        match self {
            Self::Division => SNAPS.len() + 1,
            Self::Timeline => TIMELINES,
            Self::Speed | Self::Volume => 0,
        }
    }
}

/// The string table entries of the Division list: "%1 Division" and "Custom".
const DIVISION: u16 = 346;
const CUSTOM: u16 = 345;

/// Text of the `index`th entry of `control`'s list (`FUN_1400e8ad0`): "%1 Division" (string
/// 346) with 1920 / snap for each snap, then "Custom" (string 345); or `TIL n`.
fn entry_text(control: Control, index: usize) -> String {
    match (control, SNAPS.get(index)) {
        (Control::Division, Some(snap)) => i18n::string(DIVISION).replace("%1", &(TICKS_PER_BAR / snap).to_string()),
        (Control::Division, None) => i18n::string(CUSTOM).into(),
        _ => format!("TIL {index}"),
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
        0x8054, 0x8058, 0x805a, 0x805c, 0x804b, 0x804c, 0x80c5, 0x80c6, 0x80c7, 0x80c8, 0x80c9, 0x80ca, 0x80cb, 0x80cc, 0x80cd,
        0x80ce, 0x80cf, 0x80d0, 0x80d1, 0x80d2, 0x8100, 0x80d3, 0x80d4, 0x8117,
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

/// Row 2 note-palette groups (rendered as six recessed trays).
const NOTE_GROUPS: [&[u16]; 6] = [
    &[0x8019, 0x801a, 0x801b],                         // TAP, ExTAP, FLICK
    &[0x801d, 0x801e, 0x801c],                         // SLIDE Ctrl, SLIDE Step, HOLD
    &[0x801f, 0x8020, 0x8021, 0x8022, 0x8023, 0x8025], // AIR arrows
    &[0x8026, 0x8027, 0x8028],                         // AIR-HOLD, AIR-SLIDE Step, AIR-SLIDE Ctrl
    &[0x8029, 0x802a],                                 // AIR-CRUSH Interval, Trace
    &[0x802b, 0x8104],                                 // DAMAGE, CLICK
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
    /// The unified two-row top chrome:
    /// - Row 1: 4 consolidated menus, quick file/history/chart actions, tool switcher, grid/zoom.
    /// - Row 2: 6 grouped note-palette trays + DAW-style transport & volume capsule.
    pub(super) fn render_top_chrome(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(self.render_header_row(cx))
            .child(self.render_note_transport_row(cx))
    }

    /// Row 1: consolidated menus + primary workspace controls.
    fn render_header_row(&self, cx: &mut Context<Self>) -> Div {
        let file_group = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .children(FILE_ACTIONS.into_iter().map(|id| self.render_icon_button(id, ButtonStyle::Ghost, cx)));

        let history_group = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .children(HISTORY_ACTIONS.into_iter().map(|id| self.render_icon_button(id, ButtonStyle::Ghost, cx)));

        let chart_group = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .children(CHART_ACTIONS.into_iter().map(|id| self.render_icon_button(id, ButtonStyle::Ghost, cx)));

        let tool_x = self.ui_motion.tool_indicator_x();
        let tool_pill = div()
            .absolute()
            .left(px(tool_x))
            .top(px(TRAY_PAD))
            .w(px(TOOL_BTN_W))
            .h(px(TOOL_BTN_H))
            .rounded(px(SQUIRCLE_RADIUS))
            .bg(rgb(ACCENT_BG))
            .border_1()
            .border_color(rgb(ACCENT_BORDER));

        let tool_tray = tray()
            .relative()
            .child(tool_pill)
            .children(TOOL_MODES.into_iter().map(|id| self.render_icon_button(id, ButtonStyle::Segment, cx)));

        let zoom_tray = tray().children(ZOOM_ACTIONS.into_iter().map(|id| self.render_icon_button(id, ButtonStyle::Segment, cx)));

        let grid_group = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(self.render_combo(Control::Division, cx))
            .child(self.render_combo(Control::Timeline, cx))
            .child(zoom_tray);

        div()
            .relative()
            .h(px(BAR_HEIGHT))
            .px(px(12.0))
            .bg(rgb(CHROME_BG))
            .border_b_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .items_center()
            .gap(px(10.0))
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
            .child(self.render_menu_triggers(cx))
            .child(v_divider())
            .child(file_group)
            .child(v_divider())
            .child(history_group)
            .child(chart_group)
            .child(v_divider())
            .child(tool_tray)
            .child(v_divider())
            .child(grid_group)
    }

    /// Row 2: six recessed note-type trays with a gliding indicator, active-note badge, and
    /// right-aligned transport & audio capsule.
    fn render_note_transport_row(&self, cx: &mut Context<Self>) -> Div {
        let note_trays: Vec<Div> = NOTE_GROUPS
            .into_iter()
            .map(|group| tray().children(group.iter().map(|&id| self.render_icon_button(id, ButtonStyle::Note, cx))))
            .collect();

        let note_x = self.ui_motion.note_indicator_x();
        let tray_inset = TRAY_BORDER_PX + TRAY_PAD;
        let note_indicator = div()
            .absolute()
            .left(px(note_x))
            .top(px(tray_inset))
            .w(px(NOTE_BTN_W))
            .h(px(NOTE_BTN_H))
            .rounded(px(SQUIRCLE_RADIUS))
            .bg(Rgba { r: 0.86, g: 0.89, b: 0.96, a: 0.10 })
            .border_1()
            .border_color(rgb(ACCENT_BORDER));

        let note_strip = div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(NOTE_TRAY_GAP))
            .children(note_trays)
            .child(note_indicator);

        let transport = self.render_transport_capsule(cx);

        div()
            .relative()
            .h(px(SUBBAR_HEIGHT))
            .px(px(12.0))
            .bg(rgb(SUBBAR_BG))
            .border_b_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(note_strip)
            .child(div().flex_1().min_w(px(8.0)))
            .child(transport)
    }

    /// DAW-style transport & volume capsule on the right side of Row 2.
    fn render_transport_capsule(&self, cx: &mut Context<Self>) -> Div {
        let play_btn = self.render_play_button(cx);
        let volume = self.render_volume_control(cx);

        div()
            .flex_none()
            .h(px(32.0))
            .px(px(5.0))
            .rounded(px(TRAY_RADIUS))
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(TRAY_BORDER))
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(play_btn)
            .child(div().w(px(1.0)).h(px(14.0)).mx(px(1.0)).bg(rgb(DIVIDER)))
            .child(volume)
    }

    /// Primary Play button inside the transport capsule, highlighted emerald while playing.
    fn render_play_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let playing = self.playing();
        let command = Command::from_id(PLAY_CURSOR_ID);
        let icon_color = rgb(if playing { PLAYING_INK } else { INK_PRIMARY });
        let icon = self.menu_icon(PLAY_CURSOR_ID).map(|ic| ic.render(false, icon_color));

        div()
            .id(("toolbar-btn", usize::from(PLAY_CURSOR_ID)))
            .relative()
            .h(px(24.0))
            .px(px(7.0))
            .min_w(px(30.0))
            .rounded(px(SQUIRCLE_RADIUS))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .border_1()
            .when(playing, |btn| btn.bg(rgb(PLAYING_BG)).border_color(rgb(PLAYING_BORDER)))
            .when(!playing, |btn| {
                btn.border_color(rgb(TRAY_BG))
                    .hover(|s| s.bg(rgb(HOVER_BG)).border_color(rgb(HOVER_BG)))
                    .active(|s| s.bg(rgb(PRESSED_BG)))
            })
            .children(icon)
            .tooltip(|_, cx| cx.new(|_| ButtonTip::new(PLAY_CURSOR_ID)).into())
            .when_some(command, |btn, command| {
                btn.on_click(cx.listener(move |this, _, window, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.run(command, window, cx);
                }))
            })
    }

    /// A modern rounded icon button for quick actions, tool segments, or note-palette tiles.
    fn render_icon_button(&self, id: u16, style: ButtonStyle, cx: &mut Context<Self>) -> Stateful<Div> {
        let command = Command::from_id(id);
        let enabled = command.is_some_and(|c| self.is_enabled(c));
        let checked = command.is_some_and(|c| self.is_checked(c));
        let is_tool_segment = style == ButtonStyle::Segment && TOOL_MODES.contains(&id);
        let (w, h) = match style {
            ButtonStyle::Ghost => (28.0, 28.0),
            ButtonStyle::Segment => (TOOL_BTN_W, TOOL_BTN_H),
            ButtonStyle::Note => (NOTE_BTN_W, NOTE_BTN_H),
        };
        let icon_color = rgb(if enabled { INK_PRIMARY } else { INK_DISABLED });
        let icon = self.menu_icon(id).map(|ic| ic.render(!enabled, icon_color));

        // Tool segments and note tiles use the smooth gliding indicators instead of static fills.
        let static_checked = enabled && checked && !is_tool_segment && style != ButtonStyle::Note;

        div()
            .id(("toolbar-btn", usize::from(id)))
            .relative()
            .w(px(w))
            .h(px(h))
            .rounded(px(SQUIRCLE_RADIUS))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(gpui::transparent_black())
            .when(enabled, gpui::Styled::cursor_pointer)
            .when(static_checked, |btn| btn.bg(rgb(ACCENT_BG)).border_color(rgb(ACCENT_BORDER)))
            .when(!checked && enabled, |btn| {
                btn.hover(|s| s.bg(rgb(HOVER_BG))).active(|s| s.bg(rgb(PRESSED_BG)))
            })
            .children(icon)
            .tooltip(move |_, cx| cx.new(|_| ButtonTip::new(id)).into())
            .when_some(command.filter(|_| enabled), |btn, command| {
                btn.on_click(cx.listener(move |this, _, window, cx| {
                    this.close_menus();
                    this.combo = None;
                    this.run(command, window, cx);
                }))
            })
    }

    /// Modern playback volume control (`Vol` button + rounded click-to-seek slider + readout).
    fn render_volume_control(&self, cx: &mut Context<Self>) -> Div {
        let level = volume_position(self.settings.play_volume_bgm);
        let thumb_left = self.volume_thumb_left();
        let label = div()
            .id("toolbar-vol-label")
            .h(px(20.0))
            .px(px(5.0))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_size(px(11.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(INK_MUTED))
            .hover(|d| d.bg(rgb(HOVER_BG)).text_color(rgb(INK_PRIMARY)))
            .child("Vol")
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

        let track = slider_track("toolbar-vol-track", VOLUME_TRACK_W, thumb_left, Rc::clone(&self.volume_track_x))
            .child(slider_thumb("toolbar-vol-thumb", thumb_left).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    let level = volume_position(this.settings.play_volume_bgm);
                    this.volume_drag = Some((f32::from(event.position.x), level));
                    cx.stop_propagation();
                }),
            ))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.close_menus();
                    this.combo = None;
                    let click_x = f32::from(event.position.x);
                    let fraction = slider_fraction(click_x, this.volume_track_x.get(), VOLUME_TRAVEL);
                    let level = VOLUME_RANGE.0 + (fraction * (VOLUME_RANGE.1 - VOLUME_RANGE.0) as f32).round() as i32;
                    this.set_bgm_volume(level);
                    this.volume_drag = Some((click_x, volume_position(this.settings.play_volume_bgm)));
                    cx.stop_propagation();
                    cx.notify();
                }),
            );

        let readout = div()
            .w(px(20.0))
            .h(px(20.0))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(11.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(INK_MUTED))
            .child(format!("{level}"));

        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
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

    /// The entry of `control`'s list the combo box shows.
    pub(super) fn combo_selected(&self, control: Control, cx: &App) -> usize {
        let snap_dialog = self
            .dialog
            .and_then(|dialog| dialog.0.downcast::<FractionDialog>())
            .is_some_and(|dialog| dialog.read(cx).is_ok_and(|dialog| dialog.kind == Kind::Snap));
        match control {
            Control::Division if snap_dialog => SNAPS.len(),
            Control::Division => SNAPS.iter().position(|&snap| snap == self.snap).unwrap_or(SNAPS.len()),
            _ => usize::try_from(self.timeline).unwrap_or(0),
        }
    }

    /// A modern rounded pill selector (Division or Timeline) with a dark floating dropdown list.
    fn render_combo(&self, control: Control, cx: &mut Context<Self>) -> Div {
        let selected = self.combo_selected(control, cx);
        let open = self.combo.is_some_and(|list| list.control == control);
        let width = match control {
            Control::Division => 116.0,
            _ => 76.0,
        };
        let popup_t = self.ui_motion.popup_progress();
        let list = self
            .combo
            .filter(|list| list.control == control)
            .map(|list| deferred(Self::render_list(list, selected, width, popup_t, cx)).with_priority(1));

        let label = entry_text(control, selected);
        let chevron = div()
            .relative()
            .flex_none()
            .w(px(DROP_ARROW_SIZE.0))
            .h(px(DROP_ARROW_SIZE.1))
            .children(runs(&DROP_ARROW, rgb(if open { ACCENT_INK } else { INK_MUTED })));

        let trigger = div()
            .id(("combo", control as usize))
            .h(px(28.0))
            .w(px(width))
            .px(px(10.0))
            .rounded(px(SQUIRCLE_RADIUS))
            .bg(rgb(if open { ACCENT_BG } else { PILL_BG }))
            .border_1()
            .border_color(rgb(if open { ACCENT_BORDER } else { SURFACE_BORDER }))
            .cursor_pointer()
            .when(!open, |pill| pill.hover(|s| s.bg(rgb(HOVER_BG))))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(INK_PRIMARY))
            .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().child(label))
            .child(chevron)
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

    /// Sleek dark floating dropdown list for Division and Timeline selectors.
    fn render_list(list: ComboList, selected: usize, width: f32, popup_t: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = (0..list.control.entries()).map(|index| {
            let hot = index == list.hot;
            let chosen = index == selected;
            let check = chosen.then(|| {
                div()
                    .absolute()
                    .left(px(4.0))
                    .top(px(4.0))
                    .w(px(16.0))
                    .h(px(16.0))
                    .children(runs(&CHECK, rgb(ACCENT_INK)))
            });
            div()
                .id(("combo-entry", index))
                .relative()
                .mx(px(4.0))
                .h(px(24.0))
                .pl(px(24.0))
                .pr(px(10.0))
                .rounded(px(6.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(12.0))
                .text_color(rgb(if hot {
                    0xf6_f7fb
                } else if chosen {
                    ACCENT_INK
                } else {
                    INK_PRIMARY
                }))
                .when(hot, |entry| entry.bg(rgb(HOVER_BG)))
                .children(check)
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
        let mut popup = div()
            .id("combo-list")
            .occlude()
            .absolute()
            .left_0()
            .top(px(33.0 - 4.0 * (1.0 - popup_t)))
            .min_w(px(width.max(132.0)))
            .py(px(5.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .bg(rgb(SURFACE))
            .shadow(popup_shadow())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(entries);
        if popup_t < 1.0 {
            popup = popup.opacity(0.2 + 0.8 * popup_t);
        }
        popup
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
    pub(super) fn choose(&mut self, control: Control, index: usize, window: &Window, cx: &mut Context<Self>) {
        self.combo = None;
        match control {
            Control::Division => match SNAPS.get(index) {
                Some(&snap) => self.snap = snap,
                None => self.open_fraction_dialog(Kind::Snap, None, window, cx),
            },
            _ => self.timeline = i32::try_from(index).unwrap_or(0),
        }
    }

    /// Left of the playback volume thumb relative to its track.
    fn volume_thumb_left(&self) -> f32 {
        let level = volume_position(self.settings.play_volume_bgm);
        let offset = (level - VOLUME_RANGE.0) * VOLUME_TRAVEL / (VOLUME_RANGE.1 - VOLUME_RANGE.0);
        #[expect(clippy::cast_precision_loss, reason = "the offset is at most the travel")]
        let offset = offset as f32;
        offset
    }

    /// The playback volume thumb was dragged to `position` after being pressed at `press`.
    pub(super) fn drag_volume(&mut self, (press_x, start): (f32, i32), position: Point<Pixels>) {
        #[expect(clippy::cast_precision_loss, reason = "small pixel delta")]
        let delta = ((f32::from(position.x) - press_x) * (VOLUME_RANGE.1 - VOLUME_RANGE.0) as f32 / VOLUME_TRAVEL as f32).round();
        self.set_bgm_volume(start + delta as i32);
    }

    /// Breathable Antigravity-style status bar with live playback / cursor telemetry pills.
    pub(super) fn render_status_bar(&self) -> impl IntoElement {
        let status_message = (self.message.as_ref() != i18n::string(super::READY)).then(|| self.message.clone());

        let status_pill = |label: String| {
            div()
                .h(px(20.0))
                .px(px(8.0))
                .rounded(px(6.0))
                .bg(rgb(TRAY_BG))
                .border_1()
                .border_color(rgb(TRAY_BORDER))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(INK_PRIMARY))
                .child(label)
        };

        let mut pills: Vec<Div> = Vec::with_capacity(4);
        if let Some(texts) = self.playback.as_ref().map(super::playback::Playback::status_texts) {
            pills.push(
                div()
                    .h(px(20.0))
                    .px(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(PLAYING_BG))
                    .border_1()
                    .border_color(rgb(PLAYING_BORDER))
                    .flex()
                    .items_center()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(PLAYING_INK))
                    .child("LIVE"),
            );
            for text in texts {
                pills.push(status_pill(text));
            }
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
            pills.push(status_pill(format!("BPM {bpm:.2}")));
            pills.push(status_pill(format!("Bar {} : {}", bar + 1, beat + 1)));
            pills.push(status_pill(format!("TIL {}", self.timeline)));
            pills.push(status_pill(format!("1/{}", (TICKS_PER_BAR / self.snap.max(1)).max(1))));
        }

        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(8.0))
            .h(px(STATUS_BAR.0))
            .px(px(STATUS_BAR.1))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER))
            .text_size(px(11.5))
            .text_color(rgb(INK_MUTED))
            .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().children(status_message))
            .child(div().flex_none().flex().items_center().gap(px(6.0)).children(pills))
    }
}

/// Visual role of a toolbar icon button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonStyle {
    /// Borderless quick action sitting directly on the header surface.
    Ghost,
    /// Segmented control or transport button inside a recessed tray.
    Segment,
    /// Note-palette button inside a recessed note tray (uses the gliding indicator).
    Note,
}

/// A subtle vertical divider separating clusters in Row 1.
fn v_divider() -> Div {
    div().w(px(1.0)).h(px(14.0)).bg(rgb(DIVIDER)).opacity(0.75)
}

/// A recessed dark squircle tray housing related controls (tool modes, zoom, note groups).
fn tray() -> Div {
    div()
        .p(px(TRAY_PAD))
        .rounded(px(TRAY_RADIUS))
        .bg(rgb(TRAY_BG))
        .border_1()
        .border_color(rgb(TRAY_BORDER))
        .flex()
        .items_center()
        .gap(px(NOTE_BTN_GAP))
}

/// Rounded slider track with accent progress fill and a bounds probe for click-to-seek.
fn slider_track(id: &'static str, width: f32, thumb_left: f32, track_x: Rc<std::cell::Cell<f32>>) -> Stateful<Div> {
    let fill_w = (thumb_left + SLIDER_THUMB * 0.5).clamp(0.0, width);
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
        .h(px(22.0))
        .cursor_pointer()
        .child(bounds_probe)
        .child(
            div()
                .absolute()
                .left_0()
                .top(px(9.0))
                .w(px(width))
                .h(px(4.0))
                .rounded_full()
                .bg(rgb(0x28_2a34))
                .overflow_hidden()
                .child(div().h_full().w(px(fill_w)).rounded_full().bg(rgb(0x6e_7284))),
        )
}

/// Circular thumb positioned along a [`slider_track`].
fn slider_thumb(id: &'static str, left: f32) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .left(px(left))
        .top(px(5.0))
        .size(px(SLIDER_THUMB))
        .rounded_full()
        .bg(rgb(INK_PRIMARY))
        .border_1()
        .border_color(rgb(0x6e_7284))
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

/// Compact tooltip showing only a toolbar button's short command title (no subtext).
struct ButtonTip {
    title: &'static str,
}

impl ButtonTip {
    fn new(id: u16) -> Self {
        Self { title: short_command_title(id) }
    }
}

impl Render for ButtonTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(6.0))
            .py(px(2.5))
            .rounded(px(5.0))
            .bg(rgb(SURFACE))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .shadow(popup_shadow())
            .text_size(px(11.0))
            .line_height(px(14.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(INK_PRIMARY))
            .whitespace_nowrap()
            .child(self.title)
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
        ButtonTip, CHART_ACTIONS, Control, FILE_ACTIONS, HISTORY_ACTIONS, NOTE_GROUPS, PLAY_CURSOR_ID, TOOL_MODES,
        ZOOM_ACTIONS, entry_text,
    };

    #[test]
    fn the_division_list_names_the_snaps_finest_last_then_custom() {
        let texts: Vec<_> = (0..Control::Division.entries()).map(|index| entry_text(Control::Division, index)).collect();
        assert_eq!(texts.len(), 18);
        assert_eq!(texts[0], "3 Division");
        assert_eq!(texts[1], "4 Division");
        assert_eq!(texts[2], "6 Division");
        assert_eq!(texts[3], "8 Division");
        assert_eq!(texts[16], "1920 Division");
        assert_eq!(texts[17], "Custom");
    }

    #[test]
    fn the_timeline_list_runs_from_til_0_to_til_15() {
        assert_eq!(Control::Timeline.entries(), 16);
        assert_eq!(entry_text(Control::Timeline, 0), "TIL 0");
        assert_eq!(entry_text(Control::Timeline, 15), "TIL 15");
    }

    #[test]
    fn gliding_indicator_positions_increase_across_note_and_tool_trays() {
        use super::{note_button_x, tool_button_x};
        use crate::pen::NoteType;
        use crate::shell::Tool;

        assert!(note_button_x(NoteType::Tap) < note_button_x(NoteType::ExTap));
        assert!(note_button_x(NoteType::Flick) < note_button_x(NoteType::Slide));
        assert!(note_button_x(NoteType::Hold) < note_button_x(NoteType::AirUp));
        assert!(note_button_x(NoteType::Damage) < note_button_x(NoteType::Click));

        assert!(tool_button_x(Tool::Pen) < tool_button_x(Tool::Select));
        assert!(tool_button_x(Tool::Select) < tool_button_x(Tool::Eraser));
        assert!(tool_button_x(Tool::Eraser) < tool_button_x(Tool::Attribute));
    }

    #[test]
    fn toolbar_tooltips_show_only_short_titles_without_subtext() {
        assert_eq!(ButtonTip::new(PLAY_CURSOR_ID).title, "Play");
        assert_eq!(ButtonTip::new(0x8016).title, "Pen");
        assert_eq!(ButtonTip::new(0x808b).title, "Proofread");
        assert_eq!(ButtonTip::new(0x802a).title, "AIR-CRUSH Control");

        let all_ids = FILE_ACTIONS
            .into_iter()
            .chain(HISTORY_ACTIONS)
            .chain(CHART_ACTIONS)
            .chain(TOOL_MODES)
            .chain(ZOOM_ACTIONS)
            .chain(NOTE_GROUPS.into_iter().flatten().copied())
            .chain(std::iter::once(PLAY_CURSOR_ID));
        for id in all_ids {
            let title = ButtonTip::new(id).title;
            assert!(!title.is_empty(), "empty tooltip title for command {id:#x}");
            assert!(!title.contains('\n'), "tooltip title for command {id:#x} should be single-line");
        }
    }
}
