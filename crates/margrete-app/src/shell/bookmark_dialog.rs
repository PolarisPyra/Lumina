//! Dialog 536, "Insert Bookmark" (`CDialogInsertBookmark`), and the menu command that opens it.
//!
//! Insert > Insert Bookmark at Cursor Position (33010, `FUN_1400e2090`) opens it with the
//! cursor's position, a name of `#N | POSITION (SECONDS s)` and white. Confirm takes the name and
//! the color (`FUN_14003a7f0`), and the bookmark gets a new id and goes in at the cursor
//! (`FUN_1400ca5b0`).
//! The Edit Bookmark list (dialog 535) opens the same dialog over itself to change a bookmark,
//! titled "Edit Bookmark" (string 541) with its Confirm button labeled "OK" (string 542;
//! `FUN_14003a4f0`).
//!
//! The Position field is read only. Tag color is Margrete's `CMFCColorButton` with its bar of
//! twelve colors (the palette of `FUN_14003a4f0`), laid out as one row of swatches in the dialog;
//! a color outside the palette shows as a thirteenth swatch after them. "Other colors" (string
//! 483), which opens the system color dialog in Margrete, is not offered.

// Rust guideline compliant 2026-11-28

use std::fmt;
use std::rc::Rc;

use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
use gpui::component::dialog::DialogFooter;
use gpui::component::input::{Input, InputEvent, InputState};
use gpui::component::{Sizable as _, h_flex, v_flex};
use gpui::{
    App, Entity, FocusHandle, Focusable, Hsla, KeyDownEvent, MouseButton, Subscription, Window, div, prelude::*, px,
    rgb,
};
use margrete_edit::events;
use margrete_model::{Bookmark, Tick};

use super::Shell;
use crate::i18n;
use crate::kit::{ActionButton as _, DialogSpec, TypeScale as _, radius, size, ui};

/// Title of the dialog and label of its Confirm button when it edits a bookmark.
const EDIT_TITLE: u16 = 541;
const EDIT_CONFIRM: u16 = 542;

/// The static texts with their mnemonic marks (template 536), one per field.
const LABELS: [i18n::Text; 3] =
    [|| i18n::dialog(536, "&Position:"), || i18n::dialog(536, "&Name:"), || i18n::dialog(536, "Tag &color:")];

/// The colors of the color bar as `0xRRGGBB` (`FUN_14003a4f0` builds the palette as
/// `COLORREF`s).
const PALETTE: [u32; 12] = [
    0x00_0000, 0x80_8080, 0xc0_c0c0, 0xff_ffff, 0x88_0015, 0xed_1c24, 0xff_7f27, 0xff_f200, 0x22_b14c, 0x00_a2e8,
    0x3f_48cc, 0xa3_49a4,
];

/// `text` without the `&` that marks its mnemonic.
pub(super) fn without_mnemonic(text: &str) -> String {
    text.replacen('&', "", 1)
}

/// The colors the swatch row offers for a bookmark that had `original`: the palette, and
/// `original` after it when the palette does not have it.
fn swatches(original: u32) -> Vec<u32> {
    let mut colors = PALETTE.to_vec();
    if !PALETTE.contains(&original) {
        colors.push(original);
    }
    colors
}

/// `color` as the bookmark stores it, `0xRRGGBB`.
fn colorref(color: Hsla) -> u32 {
    let rgba = gpui::Rgba::from(color);
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    (channel(rgba.r) << 16) | (channel(rgba.g) << 8) | channel(rgba.b)
}

/// A stored color as the picker shows it.
fn picker_color(color: u32) -> Hsla {
    Hsla::from(rgb(color))
}

/// `colors` as the picker's featured row.
fn swatches_of(colors: [u32; 12]) -> Vec<Hsla> {
    colors.into_iter().map(picker_color).collect()
}

/// The swatch an arrow key moves the choice to from `index`, of `count`: back for Left and Up,
/// on for Right and Down, the ends for Home and End.
fn stepped_swatch(key: &str, index: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, index) {
        ("left" | "up", Some(index)) => Some(index.saturating_sub(1)),
        ("right" | "down", Some(index)) => Some((index + 1).min(last)),
        ("left" | "up" | "right" | "down" | "home", None) | ("home", Some(_)) => Some(0),
        ("end", _) => Some(last),
        _ => None,
    }
}

/// Whether the dialog inserts a bookmark or changes one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Insert,
    Edit,
}

impl Mode {
    /// The dialog's title.
    fn title(self) -> &'static str {
        match self {
            Self::Insert => i18n::dialog(536, "Insert Bookmark"),
            Self::Edit => i18n::string(EDIT_TITLE),
        }
    }

    /// How the dialog is presented: a small modal titled for the mode.
    pub(super) fn spec(self) -> DialogSpec {
        DialogSpec::modal(self.title(), size::DIALOG_SM)
    }
}

/// What Confirm does with the name and the color.
pub(super) type Done = Box<dyn FnOnce(String, u32, &mut App)>;

/// The dialog, a kit modal over the main window or over the Edit Bookmark list.
///
/// The Position and Name fields and the buttons are gpui-kit's; the kit's
/// [`Root`](gpui::component::Root) moves the focus with Tab and Shift+Tab. The swatch row is one
/// tab stop whose arrow keys move the chosen color, as `CMFCColorBar`'s do.
pub(super) struct BookmarkDialog {
    mode: Mode,
    position: Entity<InputState>,
    name: Entity<InputState>,
    /// The color as `0xRRGGBB`.
    color: u32,
    /// The colors of the swatch row.
    swatches: Vec<u32>,
    /// Focus of the swatch row.
    color_focus: FocusHandle,
    /// The color picker behind "Other colors…", which `CMFCColorDialog` stands for.
    picker: Entity<ColorPickerState>,
    /// Focus of the dialog itself, which a click outside the controls gives it.
    focus: FocusHandle,
    done: Option<Done>,
    _subscriptions: [Subscription; 3],
}

impl fmt::Debug for BookmarkDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BookmarkDialog").field("mode", &self.mode).field("color", &self.color).finish_non_exhaustive()
    }
}

impl BookmarkDialog {
    /// The dialog of `mode` showing `position`, `name` and `color`. Confirm calls `done` with
    /// the name and the color.
    pub(super) fn new(
        mode: Mode,
        position: String,
        name: String,
        color: u32,
        done: Done,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = |text: String, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| {
                let mut field = InputState::new(window, cx);
                field.set_value(text, window, cx);
                field
            })
        };
        let position = field(position, window, cx);
        let name = field(name, window, cx);
        let picker = cx.new(|cx| {
            let mut picker = ColorPickerState::new(window, cx);
            picker.set_value(picker_color(color), window, cx);
            picker
        });
        // The dialog manager gives the first tab stop, Name, the focus and selects its text.
        crate::kit::select_all_on_open(&name, window);
        // Enter in a field confirms, as the default button takes it.
        let on_field = |this: &mut Self,
                        _: &Entity<InputState>,
                        event: &InputEvent,
                        window: &mut Window,
                        cx: &mut Context<Self>| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.finish(true, window, cx);
            }
        };
        let subscriptions = [
            cx.subscribe_in(&position, window, on_field),
            cx.subscribe_in(&name, window, on_field),
            // "Other colors…": the picker's committed color becomes the chosen one, and gets a
            // swatch of its own when it is not on the palette.
            cx.subscribe_in(&picker, window, |this, _, event: &ColorPickerEvent, _, cx| {
                let ColorPickerEvent::Change(Some(color)) = event else { return };
                this.color = colorref(*color);
                if !this.swatches.contains(&this.color) {
                    this.swatches.push(this.color);
                }
                cx.notify();
            }),
        ];
        Self {
            mode,
            position,
            name,
            color,
            swatches: swatches(color),
            color_focus: cx.focus_handle().tab_stop(true),
            picker,
            focus: cx.focus_handle(),
            done: Some(done),
            _subscriptions: subscriptions,
        }
    }

    /// Ends the dialog; with `confirm`, hands the name and the color to its owner first.
    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm && let Some(done) = self.done.take() {
            done(self.name.read(cx).value().to_string(), self.color, cx);
        }
        crate::kit::close_dialog(window, cx);
    }

    /// Gives `field`, one of the edit fields, the focus with all of its text selected.
    fn focus_edit(field: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        field.update(cx, |field, cx| {
            field.focus(window, cx);
            field.select_all(window, cx);
        });
    }

    /// Keys the dialog takes before its controls: Esc, and the mnemonics of the static texts.
    fn on_key_down_capture(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        match (keystroke.key.as_str(), keystroke.modifiers.alt) {
            ("escape", _) => self.finish(false, window, cx),
            // The mnemonics of the static texts give the focus to the control after them.
            ("p", true) => Self::focus_edit(&self.position.clone(), window, cx),
            ("n", true) => Self::focus_edit(&self.name.clone(), window, cx),
            ("c", true) => window.focus(&self.color_focus, cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// Enter on the dialog itself or on the swatch row presses the default button, Confirm.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "enter" && (self.focus.is_focused(window) || self.color_focus.is_focused(window)) {
            self.finish(true, window, cx);
        }
    }

    /// The arrow keys, Home and End on the swatch row move the chosen color.
    fn on_swatch_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let index = self.swatches.iter().position(|&color| color == self.color);
        if let Some(next) = stepped_swatch(&event.keystroke.key, index, self.swatches.len()) {
            self.color = self.swatches[next];
            cx.stop_propagation();
            cx.notify();
        }
    }

    /// The swatch row: a swatch for each color, a ring around the chosen one, and the row's
    /// own ring while it has the focus.
    fn render_swatches(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.color_focus.is_focused(window);
        let swatches = self.swatches.iter().enumerate().map(|(index, &color)| {
            let chosen = color == self.color;
            div()
                .id(("bookmark-swatch", index))
                .p_0p5()
                .rounded(px(radius::CARD))
                .border_1()
                .border_color(if chosen { ui().accent } else { gpui::transparent_black() })
                .cursor_pointer()
                .when(!chosen, |cell| cell.hover(|cell| cell.border_color(ui().border_strong)))
                .child(
                    // The tag color is the bookmark's data, not chrome.
                    div()
                        .size_5()
                        .rounded(px(radius::CONTROL))
                        .border_1()
                        .border_color(ui().border_strong)
                        .bg(rgb(color)),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        window.focus(&this.color_focus, cx);
                        this.color = color;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
        });
        h_flex()
            .id("bookmark-color")
            .flex_wrap()
            .gap_1()
            .p_1()
            .rounded(px(radius::CARD))
            .border_1()
            .border_color(if focused { ui().accent } else { gpui::transparent_black() })
            .track_focus(&self.color_focus)
            .on_key_down(cx.listener(Self::on_swatch_key))
            .children(swatches)
            .child(
                ColorPicker::new(&self.picker)
                    .featured_colors(swatches_of(PALETTE))
                    .label(i18n::ui("Other colors…", "その他の色…")),
            )
    }
}

/// A field of the dialog: its label over `control`.
fn labeled(label: i18n::Text, control: impl IntoElement) -> impl IntoElement {
    v_flex().gap_2().child(div().type_meta().child(without_mnemonic(label()))).child(control)
}

impl Focusable for BookmarkDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.name.focus_handle(cx)
    }
}

impl Render for BookmarkDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fields = v_flex()
            .gap_4()
            .child(labeled(LABELS[0], div().tabular().child(Input::new(&self.position).small().readonly(true))))
            .child(labeled(LABELS[1], Input::new(&self.name).small()))
            .child(labeled(LABELS[2], self.render_swatches(window, cx)));
        let confirm = match self.mode {
            Mode::Insert => i18n::dialog(536, "Insert"),
            Mode::Edit => i18n::string(EDIT_CONFIRM),
        };
        let footer = DialogFooter::new()
            .child(
                Button::new("bookmark-cancel")
                    .action()
                    .label(i18n::dialog(536, "Cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(false, window, cx))),
            )
            .child(
                Button::new("bookmark-confirm")
                    .primary()
                    .action()
                    .label(confirm)
                    .on_click(cx.listener(|this, _, window, cx| this.finish(true, window, cx))),
            );
        v_flex()
            .id("bookmark-dialog")
            .gap_6()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::on_key_down_capture))
            .on_key_down(cx.listener(Self::on_key_down))
            .child(fields)
            .child(footer)
    }
}

impl Shell {
    /// Insert > Insert Bookmark at Cursor Position: opens dialog 536 for a new bookmark at the
    /// cursor over `window`, which then waits on it (`FUN_1400e2090`).
    pub(super) fn open_bookmark_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let done: Done = Box::new(move |name, color, cx| {
            shell
                .update(cx, |shell, cx| {
                    shell.insert_bookmark(name, color);
                    cx.notify();
                })
                .ok();
        });
        let (position, name) = self.new_bookmark_texts();
        self.open_dialog(Mode::Insert.spec(), window, cx, |window, cx| {
            cx.new(|cx| BookmarkDialog::new(Mode::Insert, position, name, NEW_BOOKMARK_COLOR, done, window, cx))
        });
    }

    /// The position and the name dialog 536 shows for a new bookmark at the cursor.
    pub(super) fn new_bookmark_texts(&self) -> (String, String) {
        let (list, at) = (&self.chart.events, Tick(self.cursor));
        (events::position_text(list, at), events::new_bookmark_name(list, at))
    }

    /// Adds a bookmark at the cursor with a new id, which marks the chart modified without an
    /// undo step (`FUN_1400ca5b0`).
    ///
    /// The id is the 16 bytes of a new GUID as 32 upper-case hex digits, as Margrete writes it
    /// (`FUN_140004050`).
    pub(super) fn insert_bookmark(&mut self, name: String, color: u32) {
        let id = format!("{:X}", uuid::Uuid::new_v4().simple());
        self.set_bookmark(Bookmark { id, tick: Tick(self.cursor), name, color });
    }

    /// Sets `bookmark`, replacing the one with its id, and marks the chart modified; returns
    /// whether the order of the bookmarks may have changed.
    pub(super) fn set_bookmark(&mut self, bookmark: Bookmark) -> bool {
        let moved = events::set_bookmark(Rc::make_mut(&mut self.chart), bookmark);
        self.history.mark_modified();
        moved
    }
}

/// The color a new bookmark starts with: Margrete passes `0xffffffff`, and the color button
/// keeps its low three bytes.
pub(super) const NEW_BOOKMARK_COLOR: u32 = 0xff_ffff;

#[cfg(test)]
mod tests {
    use super::{PALETTE, stepped_swatch, swatches, without_mnemonic};

    #[test]
    fn the_palette_is_the_colorref_palette_in_rgb_order() {
        // `FUN_14003a4f0` lists 0x150088 and 0xa449a3 as `COLORREF`s.
        assert_eq!(PALETTE[4], 0x88_0015);
        assert_eq!(PALETTE[11], 0xa3_49a4);
    }

    #[test]
    fn a_color_outside_the_palette_gets_a_swatch_of_its_own() {
        assert_eq!(swatches(0xff_ffff).len(), PALETTE.len());
        assert_eq!(swatches(0x12_3456).last(), Some(&0x12_3456));
    }

    #[test]
    fn the_arrow_keys_move_the_chosen_swatch_and_stop_at_the_ends() {
        assert_eq!(stepped_swatch("right", Some(3), 12), Some(4));
        assert_eq!(stepped_swatch("down", Some(11), 12), Some(11));
        assert_eq!(stepped_swatch("left", Some(0), 12), Some(0));
        assert_eq!(stepped_swatch("up", None, 12), Some(0));
        assert_eq!(stepped_swatch("end", Some(2), 12), Some(11));
        assert_eq!(stepped_swatch("x", Some(2), 12), None);
    }

    #[test]
    fn labels_drop_the_mnemonic_mark() {
        assert_eq!(without_mnemonic("Tag &color:"), "Tag color:");
        assert_eq!(without_mnemonic("Name"), "Name");
    }
}
