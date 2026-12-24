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
//! the bookmarks change. The dialog is a modal; dialog 536 stacks over it as a second modal
//! and the list stays open under it. With no bookmarks the list shows an empty state whose
//! button inserts one.

// Rust guideline compliant 2026-11-28

use std::rc::Rc;

use crate::button::Button;
use crate::icons::IconName;
use gpui::{
    App, ClickEvent, CursorStyle, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, PromptLevel, ScrollHandle, WeakEntity, Window, div, prelude::*,
    px,
};
use lumina_editing::events;
use chunithm_charting::model::Bookmark;

use super::Shell;
use super::bookmark_dialog::{BookmarkDialog, Done, Mode, NEW_BOOKMARK_COLOR, without_mnemonic};
use super::playback::PlayFrom;
use crate::design::{DialogSpecification, TypeScale as _, radius, size, ui};
use crate::i18n::{self, dialog_id};
use crate::layout::bottom_margin;

/// Title of the dialog (template 535).
fn title() -> &'static str {
    i18n::dialog(dialog_id::BOOKMARK_LIST, "Edit Bookmark")
}
/// Headers of the list's columns (strings 538 and 539).
const COLUMNS: [u16; 2] = [538, 539];
/// The question before a bookmark is deleted, under its name (string 540). Margrete puts
/// `"\r\n"` between them; the port's prompt takes `'\n'`.
const ASK_TO_DELETE: u16 = 540;
/// Answers of the question (`MB_YESNO`).
const ANSWERS: [&str; 2] = ["Yes", "No"];

/// Width of the Position column, in pixels, before the header is dragged.
const POSITION_WIDTH: f32 = 160.0;
/// The range the Position column is dragged within.
const POSITION_RANGE: (f32, f32) = (80.0, 400.0);
/// Width of the grip between the two columns of the header.
const COLUMN_GRIP: f32 = 8.0;
/// Rows the list shows before it scrolls.
const VISIBLE_ROWS: f32 = 10.0;

/// The empty state's title, description and action, which Margrete does not have.
fn empty_texts() -> [&'static str; 3] {
    [
        i18n::ui("No bookmarks", "ブックマークはありません"),
        i18n::ui(
            "Bookmarks mark positions in the chart to jump back to.",
            "ブックマークで譜面の位置に印を付けておくと、すぐにそこへ戻れます。",
        ),
        i18n::ui("Add bookmark", "ブックマークを追加"),
    ]
}

/// The row a list key moves the selection from `selected` to among `count` rows, if it moves it.
fn row_after_key(key: &str, selected: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, selected) {
        ("up", Some(index)) => Some(index.saturating_sub(1)),
        ("down", Some(index)) => Some((index + 1).min(last)),
        ("up" | "down" | "home", None) | ("home", Some(_)) => Some(0),
        ("end", _) => Some(last),
        _ => None,
    }
}

/// The controls of the dialog, in the template's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Close,
    List,
    Insert,
    Edit,
    Delete,
}

impl Field {
    /// The buttons of the footer, in their order.
    const BUTTONS: [Self; 4] = [Self::Insert, Self::Edit, Self::Delete, Self::Close];

    /// The button's label with its mnemonic mark, and its icon.
    fn button(self) -> (&'static str, Option<IconName>) {
        match self {
            Self::Close | Self::List => (i18n::dialog(dialog_id::BOOKMARK_LIST, "Close"), None),
            Self::Insert => (i18n::dialog(dialog_id::BOOKMARK_LIST, "&Insert"), Some(IconName::Plus)),
            Self::Edit => (i18n::dialog(dialog_id::BOOKMARK_LIST, "&Edit"), Some(IconName::Pencil)),
            Self::Delete => (i18n::dialog(dialog_id::BOOKMARK_LIST, "&Delete"), Some(IconName::Trash)),
        }
    }
}

/// The dialog, a modal over the main window.
///
/// The buttons are native, and the overlay host moves the focus
/// with Tab and Shift+Tab, skipping disabled buttons. The list stays Margrete's own: its
/// selection is a row index that the arrow keys, Home and End move, and that follows the
/// bookmarks as they change; Enter on it edits the selected bookmark and Delete deletes it.
pub(super) struct BookmarksDialog {
    shell: WeakEntity<Shell>,
    /// Index of the selected row.
    selected: Option<usize>,
    /// Focus of each control, by [`Field`].
    focus: [FocusHandle; 5],
    scroll: ScrollHandle,
    /// Width of the Position column, which the header's grip resizes.
    position_width: f32,
    /// The header's grip being dragged: where the pointer was pressed and the width then.
    column_drag: Option<(f32, f32)>,
    /// Dialog 536 while it is open over this one.
    child: Option<WeakEntity<BookmarkDialog>>,
}

impl BookmarksDialog {
    /// The dialog for the bookmarks of `shell`.
    fn new(shell: &Entity<Shell>, context: &mut Context<Self>) -> Self {
        // The list follows the bookmarks as they change.
        context.observe(shell, |_, _, context| context.notify()).detach();
        Self {
            shell: shell.downgrade(),
            selected: None,
            focus: std::array::from_fn(|_| context.focus_handle().tab_stop(true)),
            scroll: ScrollHandle::new(),
            position_width: POSITION_WIDTH,
            column_drag: None,
            child: None,
        }
    }

    /// The focus of `field`.
    fn focus_of(&self, field: Field) -> &FocusHandle {
        &self.focus[field as usize]
    }

    /// Number of bookmarks in the list.
    fn count(&self, context: &App) -> usize {
        self.shell
            .upgrade()
            .map_or(0, |shell| shell.read(context).chart.events.bookmarks.len())
    }

    /// The `index`th bookmark.
    fn bookmark(&self, index: usize, context: &App) -> Option<Bookmark> {
        self.shell
            .upgrade()?
            .read(context)
            .chart
            .events
            .bookmarks
            .get(index)
            .cloned()
    }

    /// Whether `field` takes clicks and the focus: Edit and Delete only with a row selected.
    fn enabled(&self, field: Field) -> bool {
        !matches!(field, Field::Edit | Field::Delete) || self.selected.is_some()
    }

    /// Selects the `index`th row and moves the cursor to its bookmark (`FUN_140006820`); `None`
    /// clears the selection.
    fn select(&mut self, index: Option<usize>, context: &mut Context<Self>) {
        self.selected = index;
        let Some(index) = index else { return };
        self.scroll.scroll_to_item(index);
        let Some(tick) = self.bookmark(index, context).map(|mark| mark.tick.0) else {
            return;
        };
        self.shell
            .update(context, |shell, context| {
                shell.jump_to(tick, context);
                context.notify();
            })
            .ok();
    }

    /// Opens dialog 536 of `mode` over this one, stacked as a second modal. When it closes the
    /// overlay host returns focus back to the control that had it here, and the list, which follows
    /// the bookmarks, shows the change.
    fn open_child(
        &mut self,
        mode: Mode,
        (position, name, color): (String, String, u32),
        done: Done,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let child = context.new(|context| BookmarkDialog::new(mode, position, name, color, done, window, context));
        context.observe_release(&child, |this, _, context| {
            this.child = None;
            context.notify();
        })
        .detach();
        let focus = child.focus_handle(context);
        crate::design::open_dialog(window, context, mode.specification(), &child, &focus);
        self.child = Some(child.downgrade());
    }

    /// Insert: dialog 536 for a new bookmark at the cursor (`FUN_140006fd0`).
    fn insert(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let weak = self.shell.clone();
        let done: Done = Box::new(move |name, color, context| {
            weak.update(context, |shell, context| {
                shell.insert_bookmark(name, color);
                context.notify();
            })
            .ok();
        });
        let (position, name) = shell.read(context).new_bookmark_texts();
        self.open_child(
            Mode::Insert,
            (position, name, NEW_BOOKMARK_COLOR),
            done,
            window,
            context,
        );
    }

    /// Edit: dialog 536 for the selected bookmark, which takes its new name and color
    /// (`FUN_1400068c0`).
    fn edit(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let Some(bookmark) = self.selected.and_then(|index| self.bookmark(index, context)) else {
            return;
        };
        let position = events::position_text(&shell.read(context).chart.events, bookmark.tick);
        let (name, color) = (bookmark.name.clone(), bookmark.color);
        let weak = self.shell.clone();
        let done: Done = Box::new(move |name, color, context| {
            weak.update(context, |shell, context| {
                shell.set_bookmark(Bookmark {
                    name,
                    color,
                    ..bookmark
                });
                context.notify();
            })
            .ok();
        });
        self.open_child(Mode::Edit, (position, name, color), done, window, context);
    }

    /// Delete: asks, then deletes the selected bookmark (`FUN_140006c20`). The selection stays
    /// at its index, or moves to the last row when the deleted one was last; with no bookmarks
    /// left, the focus moves from the disabled buttons to the empty list.
    fn delete(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let Some((index, bookmark)) = self
            .selected
            .and_then(|index| Some((index, self.bookmark(index, context)?)))
        else {
            return;
        };
        let question = format!("{}\n{}", bookmark.name, i18n::string(ASK_TO_DELETE));
        let answer = window.prompt(PromptLevel::Warning, &question, None, &ANSWERS, context);
        context.spawn_in(window, async move |this, context| {
            if answer.await != Ok(0) {
                return;
            }
            this.update_in(context, |this, window, context| {
                this.shell
                    .update(context, |shell, context| {
                        shell.delete_bookmark(&bookmark.id);
                        context.notify();
                    })
                    .ok();
                let count = this.count(context);
                if count == 0 {
                    this.selected = None;
                    if [Field::Edit, Field::Delete]
                        .iter()
                        .any(|&field| this.focus_of(field).is_focused(window))
                    {
                        window.focus(this.focus_of(Field::List), context);
                    }
                } else if index >= count {
                    this.select(Some(count - 1), context);
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Presses `field`, one of the buttons.
    fn press(&mut self, field: Field, window: &mut Window, context: &mut Context<Self>) {
        if !self.enabled(field) {
            return;
        }
        match field {
            Field::Close => crate::design::close_dialog(window, context),
            Field::Insert => self.insert(window, context),
            Field::Edit => self.edit(window, context),
            Field::Delete => self.delete(window, context),
            Field::List => {}
        }
    }

    /// The dialog's keys; a focused button takes Enter and Space itself.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        if self.child.is_some() {
            return;
        }
        let keystroke = &event.keystroke;
        let (key, alternate) = (keystroke.key.as_str(), keystroke.modifiers.alt);
        let on_list = self.focus_of(Field::List).is_focused(window);
        match (key, alternate) {
            // The mnemonics of the buttons press them.
            ("i", true) => self.press(Field::Insert, window, context),
            ("e", true) => self.press(Field::Edit, window, context),
            ("d", true) => self.press(Field::Delete, window, context),
            ("escape", _) => self.press(Field::Close, window, context),
            // On the list, Enter edits the selected bookmark and Delete deletes it.
            ("enter", false) if on_list && self.selected.is_some() => {
                self.press(Field::Edit, window, context);
            }
            ("delete", false) if on_list => self.press(Field::Delete, window, context),
            // Enter presses Close, the default button, from anywhere but a focused button.
            ("enter", _)
                if !Field::BUTTONS
                    .iter()
                    .any(|&field| self.focus_of(field).is_focused(window)) =>
            {
                self.press(Field::Close, window, context);
            }
            (_, false) if on_list => {
                let Some(index) = row_after_key(key, self.selected, self.count(context)) else {
                    return;
                };
                self.select(Some(index), context);
            }
            _ => return,
        }
        context.stop_propagation();
        context.notify();
    }

    /// The list: the header and a row for each bookmark, or the empty state when there are
    /// none. Either takes the list's focus.
    #[expect(
        clippy::too_many_lines,
        reason = "one list: the empty state, the header and a row builder, kept together"
    )]
    fn render_list(&self, window: &Window, context: &mut Context<Self>) -> impl IntoElement {
        let events = self
            .shell
            .upgrade()
            .map(|shell| shell.read(context).chart.events.clone())
            .unwrap_or_default();
        if events.bookmarks.is_empty() {
            let [heading, description, action] = empty_texts();
            let add = Button::new("bookmarks-add")
                .primary()
                .action()
                .icon(IconName::Plus)
                .label(action)
                .on_click(context.listener(|this, _, window, context| this.press(Field::Insert, window, context)));
            return div()
                .id("bookmark-list")
                .flex()
                .rounded(px(radius::CARD))
                .border_1()
                .border_color(ui().border)
                .track_focus(self.focus_of(Field::List))
                .child(crate::design::empty_state(
                    IconName::Bookmark,
                    heading,
                    description,
                    Some(add.into_any_element()),
                ))
                .into_any_element();
        }
        let focused = self.focus_of(Field::List).is_focused(window);
        let rows = events.bookmarks.iter().enumerate().map(|(index, mark)| {
            let selected = self.selected == Some(index);
            crate::chrome::row()
                .id(("bookmark-row", index))
                .flex_none()
                .h(px(size::ROW))
                .px_3()
                .gap_3()
                .cursor_pointer()
                .when(selected, |row| {
                    row.bg(if focused { ui().pressed } else { ui().selected })
                })
                .when(!selected, |row| {
                    row.hover(|row| row.bg(ui().hover))
                        .active(|row| row.bg(ui().pressed))
                })
                .child(
                    div()
                        .flex_none()
                        .w(px(self.position_width))
                        .truncate()
                        .tabular()
                        .text_color(ui().text_secondary)
                        .child(events::position_text(&events, mark.tick)),
                )
                .child(div().flex_1().min_w_0().truncate().child(mark.name.clone()))
                .on_mouse_down(
                    MouseButton::Left,
                    context.listener(move |this, _, window, context| {
                        window.focus(this.focus_of(Field::List), context);
                        if this.selected != Some(index) {
                            this.select(Some(index), context);
                        }
                        context.stop_propagation();
                        context.notify();
                    }),
                )
                // A double click edits the bookmark.
                .on_click(context.listener(|this, event: &ClickEvent, window, context| {
                    if event.click_count() == 2 {
                        this.press(Field::Edit, window, context);
                    }
                }))
        });
        let header = crate::chrome::row()
            .flex_none()
            .h(px(size::ROW))
            .px_3()
            .gap_3()
            .border_b_1()
            .border_color(ui().border)
            .bg(ui().raised)
            .child(
                div()
                    .flex_none()
                    .w(px(self.position_width))
                    .type_metadata()
                    .child(i18n::string(COLUMNS[0])),
            )
            .child(
                // The grip between the two columns resizes the Position column, as a report
                // view's header does.
                div()
                    .id("bookmarks-column-grip")
                    .flex_none()
                    .w(px(COLUMN_GRIP))
                    .h_full()
                    .cursor(CursorStyle::ResizeColumn)
                    .hover(|grip| grip.bg(ui().hover))
                    .on_mouse_down(
                        MouseButton::Left,
                        context.listener(|this, event: &MouseDownEvent, _, context| {
                            this.column_drag =
                                Some((f32::from(event.position.x), this.position_width));
                            context.stop_propagation();
                            context.notify();
                        }),
                    ),
            )
            .child(div().flex_1().type_metadata().child(i18n::string(COLUMNS[1])));
        let body = crate::chrome::column()
            .id("bookmark-rows")
            .max_h(px(size::ROW * VISIBLE_ROWS))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows);
        crate::chrome::column()
            .id("bookmark-list")
            .rounded(px(radius::CARD))
            .border_1()
            .border_color(ui().border)
            .bg(ui().interactive)
            .overflow_hidden()
            .track_focus(self.focus_of(Field::List))
            .child(header)
            .child(body)
            .into_any_element()
    }

    /// The header's grip was dragged: the Position column follows the pointer, within
    /// [`POSITION_RANGE`].
    fn drag_column(&mut self, event: &MouseMoveEvent, _: &mut Window, context: &mut Context<Self>) {
        let Some((press_x, start)) = self.column_drag else {
            return;
        };
        let width = start + f32::from(event.position.x) - press_x;
        self.position_width = width.clamp(POSITION_RANGE.0, POSITION_RANGE.1);
        context.notify();
    }

    /// A button of the footer, disabled and out of the tab order while it takes no clicks.
    fn render_button(&self, field: Field, context: &mut Context<Self>) -> impl IntoElement {
        let (label, icon) = field.button();
        let enabled = self.enabled(field);
        let button = Button::new(("bookmarks-button", field as usize))
            .action()
            .label(without_mnemonic(label))
            .disabled(!enabled)
            .tab_stop(enabled)
            .track_focus(self.focus_of(field))
            .on_click(context.listener(move |this, _, window, context| {
                this.press(field, window, context);
                context.notify();
            }));
        match icon {
            Some(icon) => button.ghost().icon(icon),
            None => button.primary(),
        }
    }
}

impl Focusable for BookmarksDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_of(Field::List).clone()
    }
}

impl Render for BookmarksDialog {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        // A bookmark deleted elsewhere cannot leave the selection past the end.
        if self.selected.is_some_and(|index| index >= self.count(context)) {
            self.selected = None;
        }
        let actions = crate::chrome::row()
            .gap_1()
            .child(self.render_button(Field::Insert, context))
            .child(self.render_button(Field::Edit, context))
            .child(self.render_button(Field::Delete, context));
        let footer = crate::chrome::footer()
            .justify_between()
            .child(actions)
            .child(self.render_button(Field::Close, context));
        crate::chrome::column()
            .id("bookmarks-dialog")
            .gap_6()
            .type_body()
            .on_mouse_move(context.listener(Self::drag_column))
            .on_mouse_up(
                MouseButton::Left,
                context.listener(|this, _, _, context| {
                    if this.column_drag.take().is_some() {
                        context.notify();
                    }
                }),
            )
            .on_key_down(context.listener(Self::on_key_down))
            .child(self.render_list(window, context))
            .child(footer)
    }
}

impl Shell {
    /// Insert > Edit Bookmarks: opens dialog 535 over `window`, which then waits on it
    /// (`FUN_1400e2740`).
    pub(super) fn open_bookmarks_dialog(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let shell = context.entity();
        self.open_dialog(
            DialogSpecification::modal(title(), size::DIALOG_MD),
            window,
            context,
            |_, context| context.new(|context| BookmarksDialog::new(&shell, context)),
        );
    }

    /// Moves the cursor to `tick` and scrolls it into view when it is near an edge
    /// (`FUN_1400e2d10`).
    ///
    /// A playback in progress moves to the same position, at the speed it runs at
    /// (`FUN_1400e2d10` sets the play position too).
    pub(super) fn jump_to(&mut self, tick: i32, context: &mut Context<Self>) {
        self.cursor = tick;
        let (layout, margin) = (self.layout(), bottom_margin(self.zoom));
        if tick - margin <= layout.bottom_tick || layout.top_tick() <= tick + margin {
            self.scroll_to(tick - margin);
        }
        if let Some(rate) = self
            .playback
            .as_ref()
            .map(super::playback::Playback::rate_percent)
        {
            let from = if rate == super::playback::SPEED_DEFAULT {
                PlayFrom::Cursor
            } else {
                PlayFrom::CursorAtSpeed
            };
            self.set_playback_rate(rate);
            self.start_playback(from, context);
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
    use super::row_after_key;

    #[test]
    fn the_list_keys_move_the_selection_within_the_rows() {
        assert_eq!(row_after_key("down", None, 3), Some(0));
        assert_eq!(row_after_key("down", Some(2), 3), Some(2));
        assert_eq!(row_after_key("up", Some(0), 3), Some(0));
        assert_eq!(row_after_key("end", Some(0), 3), Some(2));
        assert_eq!(row_after_key("home", Some(2), 3), Some(0));
        assert_eq!(row_after_key("down", None, 0), None);
        assert_eq!(row_after_key("x", Some(1), 3), None);
    }
}
