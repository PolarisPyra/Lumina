//! The toolbars and the status bar, drawn as Margrete's dark visual manager draws them.
//!
//! The button order is the `RT_TOOLBAR` resources'; the colors are
//! `MargreteVisualManagerDarkMode`'s (`research/out/decomp_visual_manager_dark.c`). Sizes and the
//! controls MFC puts in place of some buttons were measured on the original running under Wine
//! (`research/wine/run-original.sh`); see `docs/rendering.md` §8.

// Rust guideline compliant 2026-10-09

use std::sync::Arc;

use gpui::{
    App, Div, FontWeight, Image, ImageFormat, MouseButton, MouseDownEvent, Pixels, Point, ScrollDelta, ScrollWheelEvent, SharedString,
    Window, deferred, div, prelude::*, px, rgb,
};
use margrete_model::TICKS_PER_BAR;

use super::menubar::{BAR, HOT, MENU_BORDER, SEPARATOR_LINE, TEXT, frame, runs};
use super::playback::{SPEED_RANGE, VOLUME_RANGE, speed_position, volume_position};
use super::snap_dialog::{FractionDialog, Kind, SELECTION};
use super::{Command, ICON, Icon, SNAPS, Shell};
use crate::i18n::{self, Language};
use crate::icons;
use crate::menus::{self, Key};

/// Heights of the two rows of docked toolbars. The second row is a pixel shorter, as in the
/// original, where the frame of the chart view covers its last row.
const ROW_HEIGHTS: [f32; 2] = [27.0, 26.0];
/// Space from the left edge of a toolbar to its first button, where the grip is.
const TOOLBAR_INDENT: f32 = 10.0;
/// Left edge and width of the dashes of a toolbar's grip, and the rows of the first and last
/// dash; the dashes are on every other row.
const GRIP: (f32, f32, u8, u8) = (3.0, 3.0, 4, 20);
/// Top, width and height of a button.
const BUTTON: (f32, f32, f32) = (1.0, 24.0, 23.0);
/// Width of a separator and the column of its line.
const SEPARATOR: (f32, f32) = (8.0, 3.0);
/// Width of the customize button at the end of a toolbar, and the space after it.
const CUSTOMIZE: (f32, f32) = (12.0, 3.0);
/// Where the arrow of the customize button is, from the button's top left corner.
const CUSTOMIZE_ARROW: (f32, f32) = (4.0, 15.0);
/// Width of a combo box button, and the left, top, width and height of its frame in it.
const COMBO: (f32, (f32, f32, f32, f32)) = (60.0, (1.0, 3.0, 58.0, 20.0));
/// Left, top, width and height of the edit field of a combo box, in its frame's coordinates,
/// and the width of the drop-down button at its right end.
const COMBO_EDIT: (f32, f32, f32, f32, f32) = (2.0, 2.0, 54.0, 17.0, 14.0);
/// Space left of the text of a combo box, in the edit field.
const COMBO_TEXT: f32 = 2.0;
/// Width of the play speed control, and the left, top, width and height of its parts in it:
/// the track bar, its channel, its thumb and the drop-down button.
/// The thumb's left is the one measured at the middle position, 100; the others follow
/// [`SPEED_TRAVEL`].
const SPEED: (f32, [(f32, f32, f32, f32); 4]) =
    (100.0, [(0.0, 0.0, 80.0, 23.0), (8.0, 9.0, 64.0, 4.0), (35.0, 2.0, 9.0, 21.0), (82.0, 2.0, 16.0, 19.0)]);
/// Pixels the thumb can travel: the channel's width less the thumb's, as the track bar control
/// lays it out.
const SPEED_TRAVEL: i32 = 64 - 9;
/// Dimensions of the in-toolbar playback volume control (`Vol [slider] 10`).
const VOLUME_WIDTH: f32 = 122.0;
const VOLUME_CHANNEL: (f32, f32, f32, f32) = (26.0, 9.0, 64.0, 4.0);
const VOLUME_THUMB: (f32, f32, f32) = (2.0, 9.0, 19.0);
const VOLUME_TRAVEL: i32 = 64 - 9;
/// Left and top of a combo box's drop-down list in the combo box button, the height of an entry
/// and the space left of its text. The list has a border of a pixel and is as wide as the button;
/// it begins at the left of the frame, a pixel below the frame's hidden bottom edge.
const LIST: (f32, f32, f32, f32) = (1.0, 24.0, 13.0, 2.0);
/// Entries of the timeline combo box, `TIL 0` to `TIL 15` (`FUN_1400e8ad0`).
const TIMELINES: usize = 16;
/// Height of the status bar, and the space left of its text.
const STATUS_BAR: (f32, f32) = (21.0, 4.0);
/// Widest a button's tooltip grows before it wraps, its padding, and its text size.
const TIP: (f32, f32, f32) = (320.0, 4.0, 12.0);

/// Fill of the edit field and the drop-down buttons of combo boxes (`FUN_1400ec800`).
const FIELD: u32 = 0x38_3838;
/// Fill of a button pressed under the pointer (`FUN_1400ec550`).
const PRESSED: u32 = 0x2e_2e2e;
/// Border and fill of the thumb of that track bar, as Wine draws it.
const THUMB: (u32, u32) = (0x70_7070, 0x4d_4d4d);
/// Background of the status bar (`FUN_1400ebfb0`, `CMFCStatusBar`).
const STATUS: u32 = 0x42_4242;

/// Border, background and text of a drop-down list, and the fill and text of its entry under
/// the pointer. The list is a native control: these are the colors Wine draws it with.
const LIST_COLORS: (u32, u32, u32) = (0x9e_9e9e, 0xff_ffff, 0x00_0000);
const LIST_HOT: (u32, u32) = (0x30_96fa, 0xff_ffff);

/// Runs of the downward arrow of a drop-down button or of the customize button.
const DROP_ARROW: [(u8, u8, u8); 3] = [(0, 0, 5), (1, 1, 3), (2, 2, 1)];
/// Width and height of [`DROP_ARROW`].
const DROP_ARROW_SIZE: (f32, f32) = (5.0, 3.0);
/// Where the text of the COMBO, BPM and bar panes begins, from the right of the status bar,
/// and the width of their boxes (`FUN_1400e8410`: 90, 90 and 80 pixels of text, each box 6
/// wider, and 10 pixels left for the size grip).
const STATUS_PANES: [(f32, f32); 3] = [(288.0, 96.0), (192.0, 96.0), (96.0, 86.0)];
/// Dots of the size grip at the right end of the status bar, as columns and rows from its
/// bottom right corner.
const SIZE_GRIP: [(u8, u8); 10] = [(2, 10), (2, 8), (4, 8), (2, 6), (4, 6), (6, 6), (2, 4), (4, 4), (6, 4), (8, 4)];

/// The open drop-down list of a combo box, and its entry under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ComboList {
    pub(super) control: Control,
    pub(super) hot: usize,
}

/// One button of a toolbar resource (`RT_TOOLBAR`).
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

/// The controls Margrete puts in place of toolbar buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Control {
    /// The snap combo box (command `0x802d`), "%1 Division" (string 346).
    Division,
    /// The timeline combo box (command `0x802e`).
    Timeline,
    /// The play speed track bar and its drop-down button (command `0x80fd`).
    Speed,
    /// In-app playback volume track bar (0..=10, live BGM volume; clicking `Vol` opens
    /// Preferences > Play for BGM / Note SE / Metronome).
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

/// Standard toolbar (resource 128).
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
/// Edit toolbar (resource 127): the tools, zoom and the snap and timeline combo boxes.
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
/// Notes toolbar (resource 312).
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
/// Play at Speed toolbar (resource 539), plus the port's in-app playback volume control.
pub(super) const PLAY_AT_SPEED: [Item; 4] =
    [Item::Button(0x80fc), Item::Control(0x80fd, Control::Speed), Item::Separator, Item::Extra(Control::Volume)];
/// Bitmap 326, whose images only the menus show (resource 326 is not a docked toolbar).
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

/// The toolbars of a new window, by row, as indexes into [`Shell`]'s toolbars.
const ROWS: [&[usize]; 2] = [&[0, 1], &[2, 3]];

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
    pub(super) fn render_toolbars(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = ROWS.iter().zip(ROW_HEIGHTS).map(|(toolbars, height)| {
            div()
                .flex()
                .h(px(height))
                .children(toolbars.iter().map(|&index| self.render_toolbar(index, height, cx)))
        });
        div().flex().flex_col().bg(rgb(BAR)).children(rows)
    }

    fn render_toolbar(&self, index: usize, height: f32, cx: &mut Context<Self>) -> Div {
        let toolbar = &self.toolbars[index];
        let count = toolbar.image_ids().count();
        let mut image = 0;
        let separator = SEPARATOR;
        let items: Vec<_> = toolbar
            .items
            .iter()
            .map(|&item| match item {
                Item::Separator => div()
                    .relative()
                    .w(px(separator.0))
                    .child(
                        div()
                            .absolute()
                            .left(px(separator.1))
                            .top(px(BUTTON.0))
                            .w(px(1.0))
                            .h(px(BUTTON.2))
                            .bg(rgb(SEPARATOR_LINE)),
                    )
                    .into_any_element(),
                Item::Button(id) => {
                    image += 1;
                    self.render_button(index, id, Arc::clone(&toolbar.image), image - 1, count, cx).into_any_element()
                }
                Item::Control(_, control) => {
                    image += 1;
                    self.render_control(control, cx).into_any_element()
                }
                Item::Extra(control) => self.render_control(control, cx).into_any_element(),
            })
            .collect();
        let grip = (GRIP.2..=GRIP.3).step_by(2).map(|row| {
            div().absolute().left(px(GRIP.0)).top(px(f32::from(row))).w(px(GRIP.1)).h(px(1.0)).bg(rgb(SEPARATOR_LINE))
        });
        // MFC's customize button; the menu it opens (Add or Remove Buttons) is not ported.
        let arrow =
            div().absolute().left(px(CUSTOMIZE_ARROW.0)).top(px(CUSTOMIZE_ARROW.1)).children(runs(&DROP_ARROW, rgb(TEXT.0)));
        let customize = hot_box(("customize", index), "customize").w(px(CUSTOMIZE.0)).child(arrow);
        div()
            .relative()
            .flex()
            .h(px(height))
            .pl(px(TOOLBAR_INDENT))
            .pr(px(CUSTOMIZE.1))
            .children(grip)
            .children(items)
            .child(customize)
    }

    /// A button: hot under the pointer, darker while pressed, framed while checked, and drawn at
    /// half opacity with no highlight while disabled (`FUN_1400ec550`). Its tooltip is [`ButtonTip`].
    fn render_button(
        &self,
        toolbar: usize,
        id: u16,
        image: Arc<Image>,
        index: usize,
        count: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let command = Command::from_id(id);
        let enabled = command.is_some_and(|command| self.is_enabled(command));
        let checked = command.is_some_and(|command| self.is_checked(command));
        let group = SharedString::from(format!("button-{toolbar}-{id}"));
        let icon = icons::phosphor(id)
            .map_or(Icon::Bitmap(image, index, count), Icon::Phosphor)
            .render(!enabled, rgb(TEXT.0))
            .absolute()
            .left(px((BUTTON.1 - ICON.0) * 0.5))
            .top(px((BUTTON.2 - ICON.1) * 0.5));
        let button = if enabled {
            hot_box(("button", usize::from(id)), group).w(px(BUTTON.1))
        } else {
            div().id(("button", usize::from(id))).relative().mt(px(BUTTON.0)).h(px(BUTTON.2)).w(px(BUTTON.1))
        };
        button
            .tooltip(move |_, cx| cx.new(|_| ButtonTip::new(id)).into())
            .when(enabled && checked, |button| button.child(frame(HOT.1, HOT.0, true)))
            .child(icon)
            .when_some(command.filter(|_| enabled), |button, command| {
                button.on_click(cx.listener(move |this, _, window, cx| this.run(command, window, cx)))
            })
    }

    fn render_control(&self, control: Control, cx: &mut Context<Self>) -> Div {
        match control {
            Control::Division | Control::Timeline => self.render_combo(control, cx),
            Control::Speed => {
                // Wine paints the track bar's background black; the port leaves the toolbar's.
                let [_, channel, thumb, drop] = SPEED.1;
                let part = |(left, top, width, height): (f32, f32, f32, f32)| {
                    div().absolute().left(px(left)).top(px(top)).w(px(width)).h(px(height))
                };
                let track_x = std::rc::Rc::clone(&self.speed_track_x);
                let bounds_probe = gpui::canvas(
                    move |bounds, _, _| {
                        track_x.set(f32::from(bounds.origin.x));
                    },
                    |_, (), _, _| {},
                )
                .size_full();
                div()
                    .relative()
                    .mt(px(BUTTON.0))
                    .w(px(SPEED.0))
                    .h(px(BUTTON.2))
                    .child(
                        part((channel.0, 0.0, channel.2, BUTTON.2))
                            .child(bounds_probe)
                            .child(part((0.0, channel.1, channel.2, channel.3)).child(frame(MENU_BORDER, FIELD, true)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                    let click_x = f32::from(event.position.x);
                                    let local = click_x - this.speed_track_x.get() - thumb.2 * 0.5;
                                    let fraction = (local / SPEED_TRAVEL as f32).clamp(0.0, 1.0);
                                    let span = (SPEED_RANGE.1 - SPEED_RANGE.0) as f32;
                                    #[expect(clippy::cast_possible_truncation, reason = "bounded within SPEED_RANGE")]
                                    let position = SPEED_RANGE.0 + (fraction * span).round() as i32;
                                    this.set_speed(position);
                                    this.speed_drag = Some((click_x, speed_position(this.settings.playback_rate)));
                                    cx.stop_propagation();
                                    cx.notify();
                                }),
                            ),
                    )
                    .child(
                        part((self.speed_thumb_left(), thumb.1, thumb.2, thumb.3))
                            .child(frame(THUMB.0, THUMB.1, true))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                    let position = speed_position(this.settings.playback_rate);
                                    this.speed_drag = Some((f32::from(event.position.x), position));
                                    cx.stop_propagation();
                                }),
                            ),
                    )
                    .child(part(drop).child(frame(MENU_BORDER, FIELD, true)).child(drop_arrow(drop.2, drop.3)))
            }
            Control::Volume => self.render_volume_control(cx),
        }
    }

    /// In-toolbar playback volume control (`Vol`, slider `0..=10`, and numeric value).
    ///
    /// Dragging or scrolling adjusts `PlayVolumeBGM` live; clicking `Vol` opens Preferences on
    /// the Play tab for BGM, Note SE, and Metronome levels.
    fn render_volume_control(&self, cx: &mut Context<Self>) -> Div {
        let level = volume_position(self.settings.play_volume_bgm);
        let thumb_left = self.volume_thumb_left();
        let fill_w = (thumb_left - VOLUME_CHANNEL.0) + VOLUME_THUMB.1 * 0.5;
        let label = div()
            .id("toolbar-vol-label")
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .w(px(24.0))
            .h(px(BUTTON.2))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(11.0))
            .text_color(rgb(TEXT.0))
            .hover(|d| d.bg(rgb(HOT.0)))
            .child("Vol")
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.open_preference_dialog(true, window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            );
        let channel = div()
            .absolute()
            .left(px(VOLUME_CHANNEL.0))
            .top(px(VOLUME_CHANNEL.1))
            .w(px(VOLUME_CHANNEL.2))
            .h(px(VOLUME_CHANNEL.3))
            .child(frame(MENU_BORDER, FIELD, true))
            .child(div().absolute().left(px(0.0)).top(px(0.0)).w(px(fill_w)).h(px(VOLUME_CHANNEL.3)).bg(rgb(SELECTION.0)));
        let thumb = div()
            .id("toolbar-vol-thumb")
            .absolute()
            .left(px(thumb_left))
            .top(px(VOLUME_THUMB.0))
            .w(px(VOLUME_THUMB.1))
            .h(px(VOLUME_THUMB.2))
            .child(frame(THUMB.0, THUMB.1, true))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    let level = volume_position(this.settings.play_volume_bgm);
                    this.volume_drag = Some((f32::from(event.position.x), level));
                    cx.stop_propagation();
                }),
            );
        let readout = div()
            .absolute()
            .left(px(VOLUME_CHANNEL.0 + VOLUME_CHANNEL.2 + 4.0))
            .top(px(0.0))
            .w(px(26.0))
            .h(px(BUTTON.2))
            .flex()
            .items_center()
            .text_size(px(11.0))
            .text_color(rgb(TEXT.0))
            .child(format!("{level}"));
        div()
            .relative()
            .mt(px(BUTTON.0))
            .w(px(VOLUME_WIDTH))
            .h(px(BUTTON.2))
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
                let y = match event.delta {
                    ScrollDelta::Lines(delta) => delta.y,
                    ScrollDelta::Pixels(delta) => f32::from(delta.y),
                };
                if y != 0.0 {
                    let step = if y > 0.0 { 1 } else { -1 };
                    this.set_bgm_volume(this.settings.play_volume_bgm + step);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(label)
            .child(channel)
            .child(thumb)
            .child(readout)
    }

    /// The entry of `control`'s list the combo box shows. A snap that is not in the list shows
    /// Custom, as `SelectItemAll` finds no entry with it and the selection stays on Custom; so
    /// does the Division box while the Snap grid interval dialog is open.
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

    /// A combo box, which opens its list when pressed and closes it when pressed again.
    fn render_combo(&self, control: Control, cx: &mut Context<Self>) -> Div {
        let list =
            self.combo.filter(|list| list.control == control).map(|list| deferred(Self::render_list(list, cx)).with_priority(1));
        let press = div().id(("combo", control as usize)).absolute().inset_0().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.combo = this.combo.is_none().then(|| ComboList { control, hot: this.combo_selected(control, cx) });
                cx.stop_propagation();
                cx.notify();
            }),
        );
        combo(entry_text(control, self.combo_selected(control, cx))).child(press).children(list)
    }

    /// The drop-down list of a combo box: the entry under the pointer is highlighted, and a
    /// click on an entry chooses it.
    fn render_list(list: ComboList, cx: &mut Context<Self>) -> impl IntoElement {
        let (border, fill, text) = LIST_COLORS;
        let entries = (0..list.control.entries()).map(|index| {
            div()
                .id(("combo-entry", index))
                .h(px(LIST.2))
                .pl(px(LIST.3))
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .when(index == list.hot, |entry| entry.bg(rgb(LIST_HOT.0)).text_color(rgb(LIST_HOT.1)))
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
            .left(px(LIST.0))
            .top(px(LIST.1))
            .w(px(COMBO.0))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(fill))
            .text_color(rgb(text))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(entries)
    }

    /// While a list is open, a cover over the window that closes the list on a click and keeps
    /// the click from the window, as the list captures the mouse.
    pub(super) fn render_combo_dismiss(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.combo.map(|_| {
            let cover = div().absolute().inset_0().occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| {
                this.combo = None;
                cx.notify();
            }));
            deferred(cover).with_priority(0)
        })
    }

    /// Closes the open list and acts on its `index`th entry: picks that snap or opens the Snap
    /// grid interval dialog for Custom (`FUN_1400e9fc0`), or picks that timeline (`FUN_1400ea1c0`).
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

    /// Left of the play speed control's thumb for the position `PlaybackRate` shows.
    fn speed_thumb_left(&self) -> f32 {
        let channel = SPEED.1[1];
        let offset =
            (speed_position(self.settings.playback_rate) - SPEED_RANGE.0) * SPEED_TRAVEL / (SPEED_RANGE.1 - SPEED_RANGE.0);
        #[expect(clippy::cast_precision_loss, reason = "the offset is at most the travel")]
        let offset = offset as f32;
        channel.0 + offset
    }

    /// The play speed control's thumb was dragged to `position` after it was pressed at
    /// `press`: the x of the press and the control's position then.
    pub(super) fn drag_speed(&mut self, (press_x, start): (f32, i32), position: Point<Pixels>) {
        #[expect(clippy::cast_possible_truncation, reason = "pixels in a window")]
        let moved = (f32::from(position.x) - press_x).round() as i32;
        self.set_speed(start + moved * (SPEED_RANGE.1 - SPEED_RANGE.0) / SPEED_TRAVEL);
    }

    /// Left of the playback volume thumb for the current `PlayVolumeBGM` (`0..=10`).
    fn volume_thumb_left(&self) -> f32 {
        let level = volume_position(self.settings.play_volume_bgm);
        let offset = (level - VOLUME_RANGE.0) * VOLUME_TRAVEL / (VOLUME_RANGE.1 - VOLUME_RANGE.0);
        #[expect(clippy::cast_precision_loss, reason = "the offset is at most the travel")]
        let offset = offset as f32;
        VOLUME_CHANNEL.0 + offset
    }

    /// The playback volume thumb was dragged to `position` after being pressed at `press`.
    pub(super) fn drag_volume(&mut self, (press_x, start): (f32, i32), position: Point<Pixels>) {
        #[expect(clippy::cast_precision_loss, reason = "small pixel delta")]
        let delta = ((f32::from(position.x) - press_x) * (VOLUME_RANGE.1 - VOLUME_RANGE.0) as f32 / VOLUME_TRAVEL as f32).round();
        #[expect(clippy::cast_possible_truncation, reason = "clamped to 0..=10")]
        self.set_bgm_volume(start + delta as i32);
    }

    /// The status bar: the message, and while a chart is playing its combo, tempo and bar and
    /// beat (`FUN_1400dd6b0`), which are blank otherwise.
    pub(super) fn render_status_bar(&self) -> impl IntoElement {
        let texts = self.playback.as_ref().map(super::playback::Playback::status_texts);
        let (bar, pane_edges) = (STATUS_BAR, &STATUS_PANES);
        let panes = pane_edges.iter().enumerate().map(|(index, &(left, width))| {
            let text = texts.as_ref().map(|texts| texts[index].clone()).unwrap_or_default();
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(left - width))
                .w(px(width))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .child(text)
        });
        let grip = SIZE_GRIP.iter().map(|&(right, bottom)| {
            div().absolute().right(px(f32::from(right))).bottom(px(f32::from(bottom))).size(px(1.0)).bg(rgb(TEXT.0))
        });
        div()
            .relative()
            .flex()
            .items_center()
            .h(px(bar.0))
            .pl(px(bar.1))
            .bg(rgb(STATUS))
            .text_color(rgb(TEXT.0))
            .pr(px(pane_edges[0].0))
            .child(div().flex_1().overflow_hidden().whitespace_nowrap().child(self.message.clone()))
            .children(panes)
            .children(grip)
    }
}

/// A box of a toolbar that MFC frames and fills while the pointer is over it, and fills darker
/// while it is pressed. Its hot look is drawn by a child of the group `group`.
fn hot_box(id: (&'static str, usize), group: impl Into<SharedString>) -> gpui::Stateful<Div> {
    let group = group.into();
    let look = div()
        .id(id)
        .absolute()
        .inset_0()
        .border_1()
        .group_hover(group.clone(), |look| look.bg(rgb(HOT.0)).border_color(rgb(HOT.1)))
        .group_active(group.clone(), |look| look.bg(rgb(PRESSED)).border_color(rgb(HOT.1)));
    div().id(id).group(group).relative().mt(px(BUTTON.0)).h(px(BUTTON.2)).child(look)
}

/// A combo box showing `text`, as the visual manager draws one (`FUN_1400ec8e0`,
/// `FUN_1400ec800`). Its frame has no bottom edge, because
/// the bar cuts it off.
fn combo(text: String) -> Div {
    let (left, top, width, height) = COMBO.1;
    let (edit_left, edit_top, edit_width, edit_height, drop_width) = COMBO_EDIT;
    let drop = div()
        .absolute()
        .left(px(edit_width - drop_width))
        .w(px(drop_width))
        .h_full()
        .child(frame(MENU_BORDER, FIELD, true))
        .child(drop_arrow(drop_width, edit_height));
    let field = div()
        .absolute()
        .left(px(edit_left))
        .top(px(edit_top))
        .w(px(edit_width))
        .h(px(edit_height))
        .bg(rgb(FIELD))
        .child(
            div()
                .absolute()
                .left(px(COMBO_TEXT))
                .w(px(edit_width - drop_width - COMBO_TEXT))
                .h_full()
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(text),
        )
        .child(drop);
    let outline = div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .child(frame(MENU_BORDER, BAR, false))
        .child(field);
    div().relative().mt(px(BUTTON.0)).w(px(COMBO.0)).h(px(BUTTON.2)).child(outline)
}

/// The arrow of a drop-down button `width` by `height`, centered, rounding to the right and down.
fn drop_arrow(width: f32, height: f32) -> Div {
    div()
        .absolute()
        .left(px(((width - DROP_ARROW_SIZE.0) * 0.5).ceil()))
        .top(px(((height - DROP_ARROW_SIZE.1) * 0.5).ceil()))
        .children(runs(&DROP_ARROW, rgb(TEXT.0)))
}

/// The tooltip of a toolbar button: its short title with its shortcut, then its description,
/// as MFC's tooltip control shows them. A note button adds what the note asks of the player,
/// which Margrete does not show.
struct ButtonTip {
    /// Short title, with the shortcut in parentheses when the button has one.
    title: String,
    /// Description from the status bar string.
    description: &'static str,
    /// What the note asks of the player, for a note button.
    play: Option<&'static str>,
}

impl ButtonTip {
    fn new(id: u16) -> Self {
        let text = i18n::string(id);
        let (description, short) = text.split_once('\n').unwrap_or((text, text));
        let title = match shortcut(id) {
            Some(keys) => format!("{short} ({keys})"),
            None => short.to_owned(),
        };
        Self { title, description, play: play(id) }
    }
}

impl Render for ButtonTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(TIP.0))
            .p(px(TIP.1))
            .flex()
            .flex_col()
            .gap(px(TIP.1))
            .bg(rgb(BAR))
            .border_1()
            .border_color(rgb(MENU_BORDER))
            .text_color(rgb(TEXT.0))
            .text_size(px(TIP.2))
            .child(div().font_weight(FontWeight::BOLD).child(self.title.clone()))
            .when(!self.description.is_empty(), |tip| tip.child(self.description))
            .when_some(self.play, |tip, play| tip.child(div().text_color(rgb(TEXT.1)).child(play)))
    }
}

/// The keys of the first accelerator that sends `id`, as a menu shows them.
fn shortcut(id: u16) -> Option<String> {
    let accelerator = menus::ACCELERATORS.iter().find(|accelerator| accelerator.id == id)?;
    let (Key::Virtual(key) | Key::Character(key)) = accelerator.key;
    let mut keys = String::new();
    for (held, name) in [(accelerator.ctrl, "Ctrl+"), (accelerator.shift, "Shift+"), (accelerator.alt, "Alt+")] {
        if held {
            keys.push_str(name);
        }
    }
    let mut chars = key.chars();
    if let Some(first) = chars.next() {
        keys.extend(first.to_uppercase());
        keys.push_str(chars.as_str());
    }
    Some(keys)
}

/// What the note that button `id` places asks of the player, in the display language.
fn play(id: u16) -> Option<&'static str> {
    let (english, japanese) = match id {
        32793 => ("Touch the slider when it reaches the judgment line.", "判定ラインに来たらスライダーに触れます。"),
        32794 => (
            "A TAP that gives the best judgment whenever it is hit at all.",
            "叩ければ必ず最高判定になる TAP です。",
        ),
        32795 => ("Touch the note and swipe across it.", "ノーツに触れて横にこすります。"),
        32796 => ("Touch at the start and keep touching until the end.", "始点で触れ、終点まで触れ続けます。"),
        32797 => (
            "Touch at the start and follow the path to its end. Points placed with this tool bend the path without a judged joint.",
            "始点で触れ、終点まで経路をなぞります。このツールで置いた点は判定のない制御点として経路を曲げます。",
        ),
        32798 => (
            "Places a judged joint of a SLIDE, which the player passes through while following it.",
            "SLIDE の判定のある中継点を置きます。なぞる途中で通過します。",
        ),
        32799..=32801 => (
            "Raise your hand through the air sensors right after the ground note under it. The arrow shows the direction.",
            "下にある地上ノーツの直後に、エアーセンサーの中へ手を上げます。矢印は方向を表します。",
        ),
        32802..=32805 => (
            "Bring your hand down through the air sensors right after the ground note under it. The arrow shows the direction.",
            "下にある地上ノーツの直後に、エアーセンサーの中で手を下げます。矢印は方向を表します。",
        ),
        32806 => (
            "Raise your hand into the air sensors and keep it there until the end.",
            "エアーセンサーの中へ手を上げ、終点まで上げ続けます。",
        ),
        32807 => (
            "Keep your hand raised and follow the path as it moves across the lanes and up and down until the end.",
            "手を上げたまま、レーンと高さを動く経路を終点まで追います。",
        ),
        32808 | 32810 => (
            "A point the path passes through, at a lane and a height.",
            "経路が通る点です。レーンと高さを持ちます。",
        ),
        32809 => (
            concat!(
                "A colored line in the air. Its judgment interval sets how often the raised hand is judged; ",
                "interval 0 makes it a trace, which charts use to draw art.",
            ),
            "空中の色付きの線です。判定間隔で上げた手を判定する間隔が決まり、間隔 0 では軌跡になり、譜面で絵を描くのに使われます。",
        ),
        32811 => ("Do not touch it: touching it counts as a MISS.", "触れてはいけません。触れると MISS になります。"),
        _ => return None,
    };
    Some(match i18n::language() {
        Language::English => english,
        Language::Japanese => japanese,
    })
}

#[cfg(test)]
mod tests {
    use super::{ButtonTip, Control, entry_text, shortcut};

    #[test]
    fn a_note_button_tip_gives_title_shortcut_description_and_play() {
        let tip = ButtonTip::new(32810);
        assert_eq!(tip.title, "AIR-CRUSH Control (I)");
        assert_eq!(tip.description, "AIR-CRUSH Control Note");
        assert!(tip.play.is_some());
        assert_eq!(shortcut(32830).as_deref(), Some("Ctrl+T"));
        assert_eq!(shortcut(32783).as_deref(), Some("F5"));
        for id in (32793..=32803).chain(32805..=32811) {
            assert!(ButtonTip::new(id).play.is_some(), "{id}");
        }
    }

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
}
