//! Dialog 536, "Insert Bookmark" (`CDialogInsertBookmark`), and the menu command that opens it.
//!
//! Insert > Insert Bookmark at Cursor Position (33010, `FUN_1400e2090`) opens it with the
//! cursor's position, a name of `#N | POSITION (SECONDS s)` and white. Confirm takes the name and
//! the color (`FUN_14003a7f0`), and the bookmark gets a new id and goes in at the cursor
//! (`FUN_1400ca5b0`).
//! The Edit Bookmark list (dialog 535) opens the same dialog to change a bookmark, titled "Edit
//! Bookmark" (string 541) with its Confirm button labeled "OK" (string 542; `FUN_14003a4f0`).
//!
//! The Position field is read only. Tag color is an `CMFCColorButton`: a swatch of the color and
//! an arrow, which opens a bar of twelve colors (the palette of `FUN_14003a4f0`) and "Other
//! colors" (string 483). The layout is the template's, in dialog units; the colors and the color
//! bar were measured on the original running under Wine (`docs/rendering.md` §8).

// Rust guideline compliant 2026-10-09

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Div, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, Pixels, Size, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowHandle, WindowKind, WindowOptions, div, point, prelude::*,
    px, rgb, size,
};
use margrete_edit::events;
use margrete_model::{Bookmark, Tick};

use super::Shell;
use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, CHROME_BG, CHROME_BORDER, DIVIDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG,
    SUBBAR_BG, SURFACE, SURFACE_BORDER, TRAY_BG, popup_shadow, runs,
};
use super::snap_dialog::{
    BUTTON_SIZE, CAPTION, DIALOG_RADIUS, Edit, LINE_SPACING, dlu_x, dlu_y, dialog_frame, edit_line, render_caption,
};
use crate::i18n;

/// Title of the dialog and label of its Confirm button when it edits a bookmark.
const EDIT_TITLE: u16 = 541;
const EDIT_CONFIRM: u16 = 542;
/// Label of the color bar's button for the system color dialog.
const OTHER_COLORS: u16 = 483;

/// Size of the dialog's client area in dialog units (template 536).
const CLIENT: (i32, i32) = (235, 94);
/// The static texts with their mnemonic marks, and their left and top in dialog units.
const LABELS: [(i18n::Text, (i32, i32)); 3] = [
    (|| i18n::dialog(536, "&Position:"), (12, 12)),
    (|| i18n::dialog(536, "&Name:"), (12, 30)),
    (|| i18n::dialog(536, "Tag &color:"), (12, 48)),
];
/// Left, top and width in dialog units of the Position (1082) and Name (1083) edit fields; both
/// are 12 units high.
const POSITION_AT: (i32, i32, i32) = (72, 12, 150);
const NAME_AT: (i32, i32, i32) = (72, 30, 150);
const EDIT_HEIGHT: i32 = 12;
/// Left, top, width and height in dialog units of the color button (1084).
const COLOR_AT: (i32, i32, i32, i32) = (72, 48, 60, 12);
/// Left and top in dialog units of the Confirm (`IDOK`) and Cancel (`IDCANCEL`) buttons.
const CONFIRM_AT: (i32, i32) = (120, 72);
const CANCEL_AT: (i32, i32) = (174, 72);

/// Space left of an edit field's text, and the top and height of its line.
const EDIT_TEXT: f32 = 6.0;
const EDIT_LINE: (f32, f32) = (3.0, 14.0);

/// The color button's swatch: its left and top in the button, its size, and the color of the
/// frame one pixel inside it.
const SWATCH_AT: (f32, f32) = (2.0, 2.0);
const SWATCH_SIZE: (f32, f32) = (84.0, 17.0);
const SWATCH_FRAME: u32 = 0x6a_6a6a;
/// Runs of the color button's drop-down arrow, within the button.
const COLOR_ARROW: [(u8, u8, u8); 5] = [(92, 9, 9), (93, 10, 7), (94, 11, 5), (95, 12, 3), (96, 13, 1)];

/// The colors of the color bar as `0xRRGGBB`, in rows of four (`FUN_14003a4f0` builds the
/// palette as `COLORREF`s).
const PALETTE: [u32; 12] = [
    0x00_0000, 0x80_8080, 0xc0_c0c0, 0xff_ffff, 0x88_0015, 0xed_1c24, 0xff_7f27, 0xff_f200, 0x22_b14c, 0x00_a2e8, 0x3f_48cc,
    0xa3_49a4,
];
/// Columns of the color bar.
const PALETTE_COLUMNS: usize = 4;
/// Size of the color bar; it opens one pixel under the color button, at its left.
const BAR_SIZE: (f32, f32) = (78.0, 86.0);
/// Lefts and tops of the color bar's swatches, the size of each, and the color of their
/// one-pixel border.
const BAR_COLUMNS: [f32; 4] = [7.0, 24.0, 41.0, 58.0];
const BAR_ROWS: [f32; 3] = [7.0, 23.0, 39.0];
const BAR_SWATCH: (f32, f32) = (12.0, 11.0);
const BAR_SWATCH_BORDER: u32 = 0xa6_a6a6;
/// The box around the chosen swatch: its offset from the swatch, its size and its colors
/// (`HOT`).
const CHOSEN_BOX: (f32, f32, f32, f32) = (-2.0, -2.0, 17.0, 16.0);
/// The line above "Other colors": left, top and width.
const BAR_SEPARATOR: (f32, f32, f32) = (23.0, 57.0, 52.0);
/// Left and top of the "Other colors" line.
const OTHER_AT: (f32, f32) = (9.0, 65.0);
const OTHER_TEXT: u32 = INK_MUTED;

/// Pixels of a rectangle in dialog units.
fn dlu_rect((left, top, width, height): (i32, i32, i32, i32)) -> (f32, f32, f32, f32) {
    (dlu_x(left), dlu_y(top), dlu_x(width), dlu_y(height))
}

/// Size of the dialog's client area in pixels.
fn client_size() -> Size<Pixels> {
    size(px(dlu_x(CLIENT.0)), px(dlu_y(CLIENT.1)))
}

/// Top of the color bar in the client area: one pixel under the color button.
fn color_bar_top() -> f32 {
    let (_, top, _, height) = dlu_rect(COLOR_AT);
    top + height + 1.0
}

/// Size of the dialog's window: the caption and the client area, and while the color bar is
/// open, the space down to its bottom.
fn window_size(bar_open: bool) -> Size<Pixels> {
    let client = client_size();
    let below = if bar_open { px(color_bar_top() + BAR_SIZE.1) } else { client.height };
    size(client.width, px(CAPTION.0) + client.height.max(below))
}

/// `text` with the character after its `&` underlined, as a static control shows a mnemonic.
pub(super) fn mnemonic(text: &'static str) -> Div {
    let Some((before, after)) = text.split_once('&') else { return div().flex().child(text) };
    let mark = after.chars().next().map_or(0, char::len_utf8);
    div().flex().child(before).child(div().underline().child(&after[..mark])).child(&after[mark..])
}

/// Whether the dialog inserts a bookmark or changes one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Insert,
    Edit,
}

/// The controls of the dialog that take the focus. Tab steps through all but `Position`, which
/// has no tab stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Position,
    Name,
    Color,
    Confirm,
    Cancel,
}

impl Field {
    const ORDER: [Self; 4] = [Self::Name, Self::Color, Self::Confirm, Self::Cancel];

    /// The next control in tab order, or the previous one if `back`.
    fn step(self, back: bool) -> Self {
        let count = Self::ORDER.len();
        let Some(index) = Self::ORDER.iter().position(|&field| field == self) else { return Self::Name };
        Self::ORDER[if back { (index + count - 1) % count } else { (index + 1) % count }]
    }
}

/// The open color bar.
#[derive(Debug, Clone, Copy)]
struct OpenBar {
    /// Index in [`PALETTE`] of the chosen swatch, if any.
    chosen: Option<usize>,
}

/// What Confirm does with the name and the color.
pub(super) type Done = Box<dyn FnOnce(String, u32, &mut App)>;

/// The dialog, in a window of its own that its owner waits on.
pub(super) struct BookmarkDialog {
    mode: Mode,
    position: Edit,
    name: Edit,
    /// The color as `0xRRGGBB`.
    color: u32,
    /// The color bar, while it is open.
    bar: Option<OpenBar>,
    focused: Field,
    focus: FocusHandle,
    done: Option<Done>,
}

impl BookmarkDialog {
    /// Opens the dialog centered on `parent`. Confirm calls `done` with the name and the color.
    pub(super) fn open(
        mode: Mode,
        position: &str,
        name: &str,
        color: u32,
        parent: Bounds<Pixels>,
        done: Done,
        cx: &mut App,
    ) -> Option<WindowHandle<Self>> {
        let title = Self::title(mode);
        let size = window_size(false);
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(title.into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            let dialog = cx.new(|cx| Self {
                mode,
                position: Edit::selected(position),
                // The dialog manager gives the first tab stop the focus and selects its text.
                name: Edit::selected(name),
                color,
                bar: None,
                focused: Field::Name,
                focus: cx.focus_handle(),
                done: Some(done),
            });
            window.focus(&dialog.focus_handle(cx));
            dialog
        })
        .ok()
    }

    fn title(mode: Mode) -> &'static str {
        match mode {
            Mode::Insert => i18n::dialog(536, "Insert Bookmark"),
            Mode::Edit => i18n::string(EDIT_TITLE),
        }
    }

    /// Ends the dialog; with `confirm`, hands the name and the color to its owner first.
    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm && let Some(done) = self.done.take() {
            done(self.name.text.clone(), self.color, cx);
        }
        window.remove_window();
    }

    /// Opens the color bar under the color button with the current color chosen, growing the
    /// window to hold it.
    fn open_bar(&mut self, window: &mut Window) {
        self.focused = Field::Color;
        self.bar = Some(OpenBar { chosen: PALETTE.iter().position(|&color| color == self.color) });
        window.resize(window_size(true));
    }

    /// Closes the color bar, if it is open, and shrinks the window back to the dialog.
    pub(super) fn close_bar(&mut self, window: &mut Window) {
        if self.bar.take().is_some() {
            window.resize(window_size(false));
        }
    }

    /// Closes the color bar and takes the `index`th color of [`PALETTE`].
    fn choose(&mut self, index: usize, window: &mut Window) {
        self.close_bar(window);
        self.color = PALETTE[index];
    }

    /// Moves the chosen swatch of the open color bar by `columns` and `rows`, staying in it.
    fn move_chosen(&mut self, columns: isize, rows: isize) {
        let Some(OpenBar { chosen }) = self.bar.as_mut() else { return };
        let Some(index) = *chosen else {
            *chosen = Some(0);
            return;
        };
        let rows_count = (PALETTE.len() / PALETTE_COLUMNS).cast_signed();
        let column = ((index % PALETTE_COLUMNS).cast_signed() + columns).clamp(0, PALETTE_COLUMNS.cast_signed() - 1);
        let row = ((index / PALETTE_COLUMNS).cast_signed() + rows).clamp(0, rows_count - 1);
        *chosen = Some((row * PALETTE_COLUMNS.cast_signed() + column).cast_unsigned());
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let (key, shift, alt) = (keystroke.key.as_str(), keystroke.modifiers.shift, keystroke.modifiers.alt);
        if let Some(OpenBar { chosen }) = self.bar {
            match key {
                "escape" => self.close_bar(window),
                "enter" | "space" => match chosen {
                    Some(index) => self.choose(index, window),
                    None => self.close_bar(window),
                },
                "left" => self.move_chosen(-1, 0),
                "right" => self.move_chosen(1, 0),
                "up" => self.move_chosen(0, -1),
                "down" => self.move_chosen(0, 1),
                _ => return,
            }
            cx.notify();
            return;
        }
        match (key, alt) {
            ("tab", _) => {
                self.focused = self.focused.step(shift);
                if self.focused == Field::Name {
                    self.name = Edit::selected(&self.name.text);
                }
            }
            // The mnemonics of the static texts give the focus to the control after them.
            ("p", true) => self.focus_edit(Field::Position),
            ("n", true) => self.focus_edit(Field::Name),
            ("c", true) => self.focused = Field::Color,
            ("escape", _) => self.finish(false, window, cx),
            ("enter" | "space", _) if self.focused == Field::Color => self.open_bar(window),
            ("enter", _) => self.finish(self.focused != Field::Cancel, window, cx),
            ("space", _) if matches!(self.focused, Field::Confirm | Field::Cancel) => {
                self.finish(self.focused == Field::Confirm, window, cx);
            }
            // The Position field is read only: it moves its caret and selection but takes no
            // text.
            (_, false) if self.focused == Field::Position => {
                if !matches!(key, "backspace" | "delete") && !self.position.key(key, shift) {
                    return;
                }
            }
            (_, false) if self.focused == Field::Name => {
                if !self.name.key(key, shift)
                    && let Some(typed) = keystroke.key_char.as_deref().filter(|_| !keystroke.modifiers.control)
                {
                    self.name.insert(typed);
                }
            }
            _ => return,
        }
        cx.notify();
    }

    /// Gives `field`, one of the edit fields, the focus with all of its text selected.
    fn focus_edit(&mut self, field: Field) {
        self.focused = field;
        let edit = if field == Field::Position { &mut self.position } else { &mut self.name };
        *edit = Edit::selected(&edit.text);
    }

    /// An edit field: the read-only Position field or the editable Name field.
    fn render_edit(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let (left, top, width) = if field == Field::Position { POSITION_AT } else { NAME_AT };
        let focused = self.focused == field;
        let readonly = field == Field::Position;
        let edit = if readonly { &self.position } else { &self.name };
        let (fill, border) = if readonly {
            (SUBBAR_BG, CHROME_BORDER)
        } else if focused {
            (TRAY_BG, ACCENT_BORDER)
        } else {
            (TRAY_BG, SURFACE_BORDER)
        };
        div()
            .id(("bookmark-edit", field as usize))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(width)))
            .h(px(dlu_y(EDIT_HEIGHT)))
            .rounded(px(5.0))
            .bg(rgb(fill))
            .border_1()
            .border_color(rgb(border))
            .when(readonly, |d| d.text_color(rgb(INK_MUTED)))
            .when(!readonly, gpui::Styled::cursor_text)
            .child(div().absolute().left(px(EDIT_TEXT)).top(px(EDIT_LINE.0)).child(edit_line(edit, focused, EDIT_LINE.1)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.close_bar(window);
                    this.focused = field;
                    let edit = if field == Field::Position { &mut this.position } else { &mut this.name };
                    let end = edit.text.chars().count();
                    edit.move_to(end, false);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// The color button: a swatch of the color and a drop-down arrow, which opens the color bar.
    fn render_color_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (left, top, width, height) = dlu_rect(COLOR_AT);
        let border = if self.focused == Field::Color { ACCENT_BORDER } else { SURFACE_BORDER };
        let swatch = div()
            .absolute()
            .left(px(SWATCH_AT.0 + 1.0))
            .top(px(SWATCH_AT.1 + 1.0))
            .w(px(SWATCH_SIZE.0 - 2.0))
            .h(px(SWATCH_SIZE.1 - 2.0))
            .rounded(px(3.0))
            .bg(rgb(self.color))
            .border_1()
            .border_color(rgb(SWATCH_FRAME));
        div()
            .id("bookmark-color")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(height))
            .rounded(px(5.0))
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(border))
            .cursor_pointer()
            .hover(|d| d.border_color(rgb(ACCENT_BORDER)))
            .child(swatch)
            .children(runs(&COLOR_ARROW, rgb(INK_MUTED)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if this.bar.is_some() {
                        this.close_bar(window);
                    } else {
                        this.open_bar(window);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// The open color bar: twelve swatches with a highlight around the chosen one, which follows
    /// the pointer, and "Other colors".
    fn render_bar(chosen: Option<usize>, cx: &mut Context<Self>) -> impl IntoElement {
        let swatches = PALETTE.iter().enumerate().map(|(index, &color)| {
            let left = BAR_COLUMNS[index % PALETTE_COLUMNS];
            let top = BAR_ROWS[index / PALETTE_COLUMNS];
            let (dx, dy, box_width, box_height) = CHOSEN_BOX;
            let frame = div()
                .absolute()
                .left(px(-dx))
                .top(px(-dy))
                .w(px(BAR_SWATCH.0))
                .h(px(BAR_SWATCH.1))
                .rounded(px(2.5))
                .border_1()
                .border_color(rgb(BAR_SWATCH_BORDER))
                .bg(rgb(color));
            div()
                .id(("bookmark-swatch", index))
                .absolute()
                .left(px(left + dx))
                .top(px(top + dy))
                .w(px(box_width))
                .h(px(box_height))
                .rounded(px(4.0))
                .cursor_pointer()
                .when(chosen == Some(index), |cell| cell.border_1().border_color(rgb(ACCENT_BORDER)).bg(rgb(ACCENT_BG)))
                .child(frame)
                .on_hover(cx.listener(move |this, &entered, _, cx| {
                    if let Some(OpenBar { chosen }) = this.bar.as_mut().filter(|_| entered) {
                        *chosen = Some(index);
                        cx.notify();
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.choose(index, window);
                        cx.notify();
                    }),
                )
        });
        let (left, ..) = dlu_rect(COLOR_AT);
        let (line_left, line_top, line_width) = BAR_SEPARATOR;
        div()
            .id("bookmark-color-bar")
            .absolute()
            .left(px(left))
            .top(px(CAPTION.0 + color_bar_top()))
            .w(px(BAR_SIZE.0))
            .h(px(BAR_SIZE.1))
            .rounded(px(6.0))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .bg(rgb(SURFACE))
            .shadow(popup_shadow())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(swatches)
            .child(div().absolute().left(px(line_left)).top(px(line_top)).w(px(line_width)).h(px(1.0)).bg(rgb(DIVIDER)))
            // "Other colors" opens the system color dialog in Margrete (`CMFCColorDialog`), which
            // the port does not have; it is shown as muted text.
            .child(
                div()
                    .absolute()
                    .left(px(OTHER_AT.0))
                    .top(px(OTHER_AT.1))
                    .line_height(px(LINE_SPACING))
                    .text_color(rgb(OTHER_TEXT))
                    .child(i18n::string(OTHER_COLORS)),
            )
    }

    /// A push button with the unified modern dialog style.
    fn render_button(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let confirm = match self.mode {
            Mode::Insert => i18n::dialog(536, "Insert"),
            Mode::Edit => i18n::string(EDIT_CONFIRM),
        };
        let ((left, top), label) =
            if field == Field::Confirm { (CONFIRM_AT, confirm) } else { (CANCEL_AT, i18n::dialog(536, "Cancel")) };
        div()
            .id(("bookmark-button", field as usize))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(BUTTON_SIZE.0)))
            .h(px(dlu_y(BUTTON_SIZE.1)))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .border_1()
            .bg(rgb(PILL_BG))
            .border_color(rgb(SURFACE_BORDER))
            .text_color(rgb(INK_PRIMARY))
            .font_weight(FontWeight::MEDIUM)
            .hover(|button| button.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|button| button.bg(rgb(PRESSED_BG)))
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.close_bar(window);
                    this.focused = field;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.finish(field == Field::Confirm, window, cx)))
    }
}

impl Focusable for BookmarkDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for BookmarkDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = LABELS.iter().map(|&(text, (left, top))| {
            div()
                .absolute()
                .left(px(dlu_x(left)))
                .top(px(dlu_y(top)))
                .line_height(px(LINE_SPACING))
                .text_color(rgb(INK_MUTED))
                .child(mnemonic(text()))
        });
        let footer = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(dlu_y(CONFIRM_AT.1) - 11.0))
            .bottom_0()
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER));
        let client = div()
            .relative()
            .w(client_size().width)
            .h(client_size().height)
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .children(labels)
            .child(self.render_edit(Field::Position, cx))
            .child(self.render_edit(Field::Name, cx))
            .child(self.render_color_button(cx))
            .child(footer)
            .child(self.render_button(Field::Confirm, cx))
            .child(self.render_button(Field::Cancel, cx));
        let bar: Option<AnyElement> = self.bar.map(|open| Self::render_bar(open.chosen, cx).into_any_element());
        let frame_box = div()
            .relative()
            .rounded(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .flex()
            .flex_col()
            .child(render_caption(Self::title(self.mode), |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .child(dialog_frame());
        div()
            .id("bookmark-dialog")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .text_color(rgb(INK_PRIMARY))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.close_bar(window);
                    cx.notify();
                }),
            )
            .child(frame_box)
            .children(bar)
    }
}

impl Shell {
    /// Insert > Insert Bookmark at Cursor Position: opens dialog 536 for a new bookmark at the
    /// cursor, centered on `window`, which then waits on it (`FUN_1400e2090`).
    pub(super) fn open_bookmark_dialog(&mut self, window: &Window, cx: &mut Context<Self>) {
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
        let Some(handle) = BookmarkDialog::open(Mode::Insert, &position, &name, NEW_BOOKMARK_COLOR, window.bounds(), done, cx)
        else {
            return;
        };
        if let Ok(dialog) = handle.entity(cx) {
            cx.observe_release(&dialog, |this, _, cx| {
                this.dialog = None;
                cx.notify();
            })
            .detach();
        }
        self.dialog = Some(super::DialogWindow(handle.into()));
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
    use super::{BAR_SIZE, COLOR_AT, PALETTE, client_size, color_bar_top, dlu_rect, window_size};
    use gpui::{px, size};

    #[test]
    fn the_template_maps_to_the_pixels_measured_under_wine() {
        assert_eq!(client_size(), size(px(411.0), px(165.0)));
        // The color button at (126, 84), 105 by 21; the bar opens at 106.
        assert_eq!(dlu_rect(COLOR_AT), (126.0, 84.0, 105.0, 21.0));
        assert_eq!(color_bar_top(), 106.0);
        assert_eq!(window_size(true).height, px(super::CAPTION.0 + 106.0 + BAR_SIZE.1));
        assert_eq!(window_size(false).height, px(super::CAPTION.0 + 165.0));
    }

    #[test]
    fn the_palette_is_the_colorref_palette_in_rgb_order() {
        // `FUN_14003a4f0` lists 0x150088 and 0xa449a3 as `COLORREF`s.
        assert_eq!(PALETTE[4], 0x88_0015);
        assert_eq!(PALETTE[11], 0xa3_49a4);
    }
}
