//! Dialog 535, "Edit Bookmark" (`CDialogEditBookmarks`), and the menu command that opens it.
//!
//! Insert > Edit Bookmarks (33011, `FUN_1400e2740`) opens a list of the chart's bookmarks with a
//! Position and a Name column (strings 538 and 539, `FUN_1400061e0`) and the buttons Insert,
//! Edit, Delete and Close. Choosing a bookmark enables Edit and Delete and moves the cursor to it
//! (`FUN_140006820`, `FUN_1400e2d10`). Insert and Edit open dialog 536 over the list
//! (`FUN_140006fd0`, `FUN_1400068c0`); Delete asks first (string 540, `FUN_140006c20`).
//!
//! The list is a report-view list control with full-row selection whose rows Margrete gives on
//! request (`LVS_OWNERDATA`, `FUN_1400065d0`), so it keeps the selected row by its index when
//! the bookmarks change. The layout is the template's, in dialog units; the colors and the
//! list's pixels were measured on the original running under Wine (`docs/rendering.md` §8).

// Rust guideline compliant 2026-10-09

use std::rc::Rc;

use gpui::{
    AnyWindowHandle, App, Bounds, Div, Entity, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, Pixels,
    PromptLevel, ScrollHandle, Size, WeakEntity, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations,
    WindowHandle, WindowKind, WindowOptions, div, point, prelude::*, px, rgb, rgba, size,
};
use margrete_edit::events;
use margrete_model::Bookmark;

use super::Shell;
use super::bookmark_dialog::{BookmarkDialog, Done, Mode, NEW_BOOKMARK_COLOR, mnemonic};
use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_DISABLED, INK_MUTED, INK_PRIMARY, PILL_BG,
    PRESSED_BG, SURFACE, SURFACE_BORDER, TRAY_BG, TRAY_BORDER,
};
use super::snap_dialog::{BUTTON_SIZE, CAPTION, DIALOG_RADIUS, dlu_x, dlu_y, dialog_frame, render_caption};
use crate::i18n;
use crate::layout::bottom_margin;

/// Title of the dialog (template 535).
fn title() -> &'static str {
    i18n::dialog(535, "Edit Bookmark")
}
/// Headers of the list's columns (strings 538 and 539).
const COLUMNS: [u16; 2] = [538, 539];
/// The question before a bookmark is deleted, under its name (string 540). Margrete puts
/// `"\r\n"` between them; the port's prompt takes `'\n'`.
const ASK_TO_DELETE: u16 = 540;
/// Answers of the question (`MB_YESNO`).
const ANSWERS: [&str; 2] = ["Yes", "No"];

/// Size of the dialog's client area in dialog units.
const CLIENT: (i32, i32) = (373, 118);
/// Left, top, width and height in dialog units of the list (1080).
const LIST_AT: (i32, i32, i32, i32) = (12, 12, 288, 98);

/// Widths of the list's columns: 120 and 300 at 96 dpi (`FUN_1400061e0`, the floats at
/// `0x1403987d0` and `0x1403987ec`, scaled by dpi / 96).
const COLUMN_WIDTHS: [f32; 2] = [120.0, 300.0];
/// Height of the list's header, under the list's border; its bottom line follows.
const HEADER_HEIGHT: f32 = 18.0;
/// Top and bottom of the header's column separators, from the top of the header.
const HEADER_SEPARATOR: (f32, f32) = (2.0, 17.0);
/// Height of a row.
const ROW_HEIGHT: f32 = 15.0;
/// Left of the selected row's fill and focus frame from the list's inside, and its right end.
const ROW_SPAN: (f32, f32) = (3.0, 421.0);
/// Space left of a header's text in its column, and of the row's text in each column.
const HEADER_TEXT: f32 = 3.0;
const ROW_TEXT: [f32; 2] = [4.0, 3.0];
/// Text of a disabled button.
const DISABLED_TEXT: u32 = INK_DISABLED;

/// Size of the dialog's client area in pixels.
fn client_size() -> Size<Pixels> {
    size(px(dlu_x(CLIENT.0)), px(dlu_y(CLIENT.1)))
}

/// The controls of the dialog, in tab order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Close,
    List,
    Insert,
    Edit,
    Delete,
}

impl Field {
    const ORDER: [Self; 5] = [Self::Close, Self::List, Self::Insert, Self::Edit, Self::Delete];

    /// The button's label with its mnemonic mark, and its left and top in dialog units.
    fn button(self) -> (&'static str, (i32, i32)) {
        match self {
            Self::Close | Self::List => (i18n::dialog(535, "Close"), (312, 96)),
            Self::Insert => (i18n::dialog(535, "&Insert"), (312, 12)),
            Self::Edit => (i18n::dialog(535, "&Edit"), (312, 30)),
            Self::Delete => (i18n::dialog(535, "&Delete"), (312, 54)),
        }
    }
}

/// The dialog, in a window of its own that the main window waits on.
pub(super) struct BookmarksDialog {
    shell: WeakEntity<Shell>,
    /// Index of the selected row.
    selected: Option<usize>,
    focused: Field,
    focus: FocusHandle,
    scroll: ScrollHandle,
    /// Dialog 536 while it is open over this one.
    child: Option<AnyWindowHandle>,
}

impl BookmarksDialog {
    /// Opens the dialog centered on `parent`, for the bookmarks of `shell`.
    fn open(shell: &Entity<Shell>, parent: Bounds<Pixels>, cx: &mut App) -> Option<WindowHandle<Self>> {
        let client = client_size();
        let size = size(client.width, px(CAPTION.0) + client.height);
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(title().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            let dialog = cx.new(|cx| {
                // The list follows the bookmarks as they change.
                cx.observe(shell, |_, _, cx| cx.notify()).detach();
                Self {
                    shell: shell.downgrade(),
                    selected: None,
                    // The template's first control, Close, has the focus.
                    focused: Field::Close,
                    focus: cx.focus_handle(),
                    scroll: ScrollHandle::new(),
                    child: None,
                }
            });
            window.focus(&dialog.focus_handle(cx));
            dialog
        })
        .ok()
    }

    /// Number of bookmarks in the list.
    fn count(&self, cx: &App) -> usize {
        self.shell.upgrade().map_or(0, |shell| shell.read(cx).chart.events.bookmarks.len())
    }

    /// The `index`th bookmark.
    fn bookmark(&self, index: usize, cx: &App) -> Option<Bookmark> {
        self.shell.upgrade()?.read(cx).chart.events.bookmarks.get(index).cloned()
    }

    /// Whether `field` takes clicks and the focus: Edit and Delete only with a row selected.
    fn enabled(&self, field: Field) -> bool {
        !matches!(field, Field::Edit | Field::Delete) || self.selected.is_some()
    }

    /// Selects the `index`th row and moves the cursor to its bookmark (`FUN_140006820`); `None`
    /// clears the selection.
    fn select(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.selected = index;
        let Some(index) = index else { return };
        self.scroll.scroll_to_item(index);
        let Some(tick) = self.bookmark(index, cx).map(|mark| mark.tick.0) else { return };
        self.shell
            .update(cx, |shell, cx| {
                shell.jump_to(tick);
                cx.notify();
            })
            .ok();
    }

    /// Opens dialog 536 over this one, which waits on it.
    fn open_child(&mut self, handle: Option<WindowHandle<BookmarkDialog>>, cx: &mut Context<Self>) {
        let Some(handle) = handle else { return };
        if let Ok(child) = handle.entity(cx) {
            cx.observe_release(&child, |this, _, cx| {
                this.child = None;
                cx.notify();
            })
            .detach();
        }
        self.child = Some(handle.into());
    }

    /// Insert: dialog 536 for a new bookmark at the cursor (`FUN_140006fd0`).
    fn insert(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.upgrade() else { return };
        let weak = self.shell.clone();
        let done: Done = Box::new(move |name, color, cx| {
            weak.update(cx, |shell, cx| {
                shell.insert_bookmark(name, color);
                cx.notify();
            })
            .ok();
        });
        let (position, name) = shell.read(cx).new_bookmark_texts();
        let handle = BookmarkDialog::open(Mode::Insert, &position, &name, NEW_BOOKMARK_COLOR, window.bounds(), done, cx);
        self.open_child(handle, cx);
    }

    /// Edit: dialog 536 for the selected bookmark, which takes its new name and color
    /// (`FUN_1400068c0`).
    fn edit(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.upgrade() else { return };
        let Some(bookmark) = self.selected.and_then(|index| self.bookmark(index, cx)) else { return };
        let position = events::position_text(&shell.read(cx).chart.events, bookmark.tick);
        let (name, color) = (bookmark.name.clone(), bookmark.color);
        let weak = self.shell.clone();
        let done: Done = Box::new(move |name, color, cx| {
            weak.update(cx, |shell, cx| {
                shell.set_bookmark(Bookmark { name, color, ..bookmark });
                cx.notify();
            })
            .ok();
        });
        let handle = BookmarkDialog::open(Mode::Edit, &position, &name, color, window.bounds(), done, cx);
        self.open_child(handle, cx);
    }

    /// Delete: asks, then deletes the selected bookmark (`FUN_140006c20`). The selection stays
    /// at its index, or moves to the last row when the deleted one was last.
    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((index, bookmark)) = self.selected.and_then(|index| Some((index, self.bookmark(index, cx)?))) else {
            return;
        };
        let question = format!("{}\n{}", bookmark.name, i18n::string(ASK_TO_DELETE));
        let answer = window.prompt(PromptLevel::Warning, &question, None, &ANSWERS, cx);
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            this.update(cx, |this, cx| {
                this.shell
                    .update(cx, |shell, cx| {
                        shell.delete_bookmark(&bookmark.id);
                        cx.notify();
                    })
                    .ok();
                let count = this.count(cx);
                if count == 0 {
                    this.selected = None;
                    if !this.enabled(this.focused) {
                        this.focused = Field::List;
                    }
                } else if index >= count {
                    this.select(Some(count - 1), cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Presses `field`, one of the buttons.
    fn press(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>) {
        if !self.enabled(field) {
            return;
        }
        match field {
            Field::Close => window.remove_window(),
            Field::Insert => self.insert(window, cx),
            Field::Edit => self.edit(window, cx),
            Field::Delete => self.delete(window, cx),
            Field::List => {}
        }
    }

    /// The control after `self.focused` in tab order that takes the focus, or the one before if
    /// `back`.
    fn step(&self, back: bool) -> Field {
        let count = Field::ORDER.len();
        let mut index = Field::ORDER.iter().position(|&field| field == self.focused).unwrap_or(0);
        for _ in 0..count {
            index = if back { (index + count - 1) % count } else { (index + 1) % count };
            if self.enabled(Field::ORDER[index]) {
                break;
            }
        }
        Field::ORDER[index]
    }

    /// The row a list key moves the selection to, if it moves it.
    fn row_after_key(&self, key: &str, count: usize) -> Option<usize> {
        let last = count.checked_sub(1)?;
        match (key, self.selected) {
            ("up", Some(index)) => Some(index.saturating_sub(1)),
            ("down", Some(index)) => Some((index + 1).min(last)),
            ("up" | "down" | "home", None) | ("home", Some(_)) => Some(0),
            ("end", _) => Some(last),
            _ => None,
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.child.is_some() {
            return;
        }
        let keystroke = &event.keystroke;
        let (key, shift, alt) = (keystroke.key.as_str(), keystroke.modifiers.shift, keystroke.modifiers.alt);
        match (key, alt) {
            ("tab", _) => self.focused = self.step(shift),
            // The mnemonics of the buttons press them.
            ("i", true) => self.press(Field::Insert, window, cx),
            ("e", true) => self.press(Field::Edit, window, cx),
            ("d", true) => self.press(Field::Delete, window, cx),
            ("escape", _) => self.press(Field::Close, window, cx),
            // Enter presses the focused button, or Close, the default one, from the list.
            ("enter", _) => self.press(if self.focused == Field::List { Field::Close } else { self.focused }, window, cx),
            ("space", _) if self.focused != Field::List => self.press(self.focused, window, cx),
            (_, false) if self.focused == Field::List => {
                let Some(index) = self.row_after_key(key, self.count(cx)) else { return };
                self.select(Some(index), cx);
            }
            _ => return,
        }
        cx.notify();
    }

    /// The list: the header with its column separators, and a row for each bookmark.
    fn render_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (left, top, width, height) = (dlu_x(LIST_AT.0), dlu_y(LIST_AT.1), dlu_x(LIST_AT.2), dlu_y(LIST_AT.3));
        let total: f32 = COLUMN_WIDTHS.iter().sum();
        let events = self.shell.upgrade().map(|shell| shell.read(cx).chart.events.clone()).unwrap_or_default();
        let focused = self.focused == Field::List;
        let rows = events.bookmarks.iter().enumerate().map(|(index, mark)| {
            let texts = [events::position_text(&events, mark.tick), mark.name.clone()];
            let selected = self.selected == Some(index);
            let mut row = div()
                .id(("bookmark-row", index))
                .relative()
                .h(px(ROW_HEIGHT))
                .w(px(total + 1.0))
                .cursor_pointer()
                .when(!selected, |r| r.hover(|r| r.bg(rgb(HOVER_BG))));
            if selected {
                let fill = div()
                    .absolute()
                    .left(px(ROW_SPAN.0))
                    .top_0()
                    .w(px(ROW_SPAN.1 - ROW_SPAN.0))
                    .h(px(ROW_HEIGHT))
                    .rounded(px(3.0))
                    .bg(rgb(ACCENT_BG))
                    .when(focused, |fill| fill.border_1().border_color(rgb(ACCENT_BORDER)));
                row = row.text_color(rgb(ACCENT_INK)).child(fill);
            }
            let mut column_left = 0.0;
            for ((text, column_width), text_left) in texts.into_iter().zip(COLUMN_WIDTHS).zip(ROW_TEXT) {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(column_left + text_left))
                        .top_0()
                        .w(px(column_width - text_left))
                        .h(px(ROW_HEIGHT))
                        .line_height(px(ROW_HEIGHT))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(text),
                );
                column_left += column_width;
            }
            row.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.focused = Field::List;
                    if this.selected != Some(index) {
                        this.select(Some(index), cx);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
        });
        let body = div()
            .id("bookmark-rows")
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows)
            // A click under the rows clears the selection, as in a list control.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.focused = Field::List;
                    this.select(None, cx);
                    cx.notify();
                }),
            );
        div()
            .id("bookmark-list")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(height))
            .rounded(px(6.0))
            .border_1()
            .border_color(rgb(if focused { ACCENT_BORDER } else { TRAY_BORDER }))
            .bg(rgb(TRAY_BG))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(render_header())
            .child(body)
    }

    /// A push button with the unified modern dialog style, dimmed while disabled.
    fn render_button(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let (label, (left, top)) = field.button();
        let enabled = self.enabled(field);
        let button = div()
            .id(("bookmarks-button", field as usize))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(BUTTON_SIZE.0)))
            .h(px(dlu_y(BUTTON_SIZE.1)))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .font_weight(FontWeight::MEDIUM)
            .child(mnemonic(label));
        if !enabled {
            return button.border_color(rgb(CHROME_BORDER)).bg(rgb(CHROME_BG)).text_color(rgb(DISABLED_TEXT));
        }
        button
            .cursor_pointer()
            .bg(rgb(PILL_BG))
            .border_color(rgb(SURFACE_BORDER))
            .text_color(rgb(INK_PRIMARY))
            .hover(|button| button.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|button| button.bg(rgb(PRESSED_BG)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.focused = field;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.press(field, window, cx);
                cx.notify();
            }))
    }

    /// While dialog 536 is open, a cover that keeps the mouse from this dialog; a press on it
    /// brings dialog 536 to the front and closes its color bar.
    fn render_child_cover(&self) -> Option<impl IntoElement> {
        let child = self.child?;
        let cover = div()
            .absolute()
            .inset_0()
            .rounded(px(DIALOG_RADIUS))
            .bg(rgba(0x0000_0048))
            .occlude()
            .on_any_mouse_down(move |_, _, cx| raise(child, cx));
        Some(gpui::deferred(cover).with_priority(2))
    }
}

/// The list's header: the column titles, the separators between them and the bottom line.
fn render_header() -> Div {
    let total: f32 = COLUMN_WIDTHS.iter().sum();
    let mut header = div()
        .relative()
        .flex_none()
        .h(px(HEADER_HEIGHT + 1.0))
        .w_full()
        .bg(rgb(CHROME_BG))
        .text_color(rgb(INK_MUTED))
        .font_weight(FontWeight::MEDIUM);
    let mut column_left = 0.0;
    for (title, column_width) in COLUMNS.into_iter().zip(COLUMN_WIDTHS) {
        header = header
            .child(
                div()
                    .absolute()
                    .left(px(column_left + HEADER_TEXT))
                    .top_0()
                    .h(px(HEADER_HEIGHT))
                    .line_height(px(HEADER_HEIGHT))
                    .child(i18n::string(title)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(column_left + column_width))
                    .top(px(HEADER_SEPARATOR.0))
                    .w(px(1.0))
                    .h(px(HEADER_SEPARATOR.1 - HEADER_SEPARATOR.0))
                    .bg(rgb(CHROME_BORDER)),
            );
        column_left += column_width;
    }
    header = header.child(div().absolute().left_0().right_0().top(px(HEADER_HEIGHT)).min_w(px(total)).h(px(1.0)).bg(rgb(CHROME_BORDER)));
    header
}

/// Closes the color bar of dialog 536 `dialog`, if it is that dialog, and brings it to the front.
fn raise(dialog: AnyWindowHandle, cx: &mut App) {
    if let Some(bookmark) = dialog.downcast::<BookmarkDialog>() {
        bookmark
            .update(cx, |dialog, window, cx| {
                dialog.close_bar(window);
                cx.notify();
            })
            .ok();
    }
    dialog.update(cx, |_, window, _| window.activate_window()).ok();
}

impl Focusable for BookmarksDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for BookmarksDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A bookmark deleted elsewhere cannot leave the selection past the end.
        if self.selected.is_some_and(|index| index >= self.count(cx)) {
            self.selected = None;
        }
        let client = div()
            .relative()
            .w(client_size().width)
            .h(client_size().height)
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .child(self.render_list(cx))
            .child(self.render_button(Field::Insert, cx))
            .child(self.render_button(Field::Edit, cx))
            .child(self.render_button(Field::Delete, cx))
            .child(self.render_button(Field::Close, cx));
        div()
            .id("bookmarks-dialog")
            .relative()
            .size_full()
            .rounded(px(DIALOG_RADIUS))
            .flex()
            .flex_col()
            .bg(rgb(SURFACE))
            .text_color(rgb(INK_PRIMARY))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(render_caption(title(), |_: &mut Self, window, _| window.remove_window(), cx))
            .child(client)
            .child(dialog_frame())
            .children(self.render_child_cover())
    }
}

impl Shell {
    /// Insert > Edit Bookmarks: opens dialog 535 centered on `window`, which then waits on it
    /// (`FUN_1400e2740`).
    #[expect(clippy::unused_self, reason = "a command of `Shell::run`, like the other dialogs' openers")]
    pub(super) fn open_bookmarks_dialog(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (shell, parent) = (cx.entity(), window.bounds());
        // The list reads the shell as it opens, so it opens once this update of the shell ends.
        App::defer(cx, move |cx| {
            let Some(handle) = BookmarksDialog::open(&shell, parent, cx) else { return };
            shell.update(cx, |this, cx| {
                if let Ok(dialog) = handle.entity(cx) {
                    cx.observe_release(&dialog, |this, _, cx| {
                        this.dialog = None;
                        cx.notify();
                    })
                    .detach();
                }
                this.dialog = Some(super::DialogWindow(handle.into()));
                cx.notify();
            });
        });
    }

    /// Brings the bookmark dialog `dialog` to the front: dialog 536 with its color bar closed,
    /// or dialog 535 and then dialog 536 when that is open over it.
    pub(super) fn raise_bookmark_dialog(dialog: AnyWindowHandle, cx: &mut App) {
        if let Some(child) = dialog.downcast::<BookmarksDialog>().and_then(|list| list.read(cx).ok()?.child) {
            dialog.update(cx, |_, window, _| window.activate_window()).ok();
            raise(child, cx);
        } else if dialog.downcast::<BookmarkDialog>().is_some() {
            raise(dialog, cx);
        }
    }

    /// Moves the cursor to `tick` and scrolls it into view when it is near an edge
    /// (`FUN_1400e2d10`).
    ///
    /// Margrete also sets the play position to the time of `tick`; the port has no playback.
    pub(super) fn jump_to(&mut self, tick: i32) {
        self.cursor = tick;
        let (layout, margin) = (self.layout(), bottom_margin(self.zoom));
        if tick - margin <= layout.bottom_tick || layout.top_tick() <= tick + margin {
            self.scroll_to(tick - margin);
        }
    }

    /// Deletes the bookmark with `id` and marks the chart modified without an undo step
    /// (`FUN_1400ca710`).
    fn delete_bookmark(&mut self, id: &str) {
        if events::delete_bookmark(Rc::make_mut(&mut self.chart), id) {
            self.history.mark_modified();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{COLUMN_WIDTHS, LIST_AT, ROW_SPAN, client_size};
    use crate::shell::snap_dialog::{dlu_x, dlu_y};
    use gpui::{px, size};

    #[test]
    fn the_template_maps_to_the_pixels_measured_under_wine() {
        assert_eq!(client_size(), size(px(653.0), px(207.0)));
        // The list's border starts at (21, 21) and is 504 wide.
        assert_eq!((dlu_x(LIST_AT.0), dlu_y(LIST_AT.1), dlu_x(LIST_AT.2)), (21.0, 21.0, 504.0));
        // The selected row ends under the last column separator.
        assert_eq!(ROW_SPAN.1, COLUMN_WIDTHS.iter().sum::<f32>() + 1.0);
    }
}
