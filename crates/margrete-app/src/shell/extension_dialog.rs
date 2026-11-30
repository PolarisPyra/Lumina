//! Dialog 570, "Manage extentions" (`CDialogManagePlugins`), which Extentions > Manage
//! Extentions opens.
//!
//! The list shows the extensions of the folder by file name, checked while enabled
//! (`FUN_14003f280`). Choosing one shows its title, developer and description
//! (`FUN_14003f1c0`). Confirm takes the checks and loads the newly enabled extensions at once
//! (`FUN_14003f440`, `FUN_1400ee160`); unchecking one only takes it out of the menu, as
//! Margrete never unloads a plugin. The dialog is a kit modal in the main window; with no
//! extensions in the folder it shows an empty state instead of the list.

// Rust guideline compliant 2026-11-28

use gpui::assets::IconName;
use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::checkbox::Checkbox;
use gpui::component::dialog::DialogFooter;
use gpui::component::scroll::ScrollableElement as _;
use gpui::component::{Sizable as _, h_flex, v_flex};
use gpui::{
    App, FocusHandle, Focusable, KeyDownEvent, MouseButton, ScrollHandle, SharedString, WeakEntity, Window, div,
    prelude::*, px,
};

use super::Shell;
use crate::i18n;
use crate::kit::{ActionButton as _, TypeScale as _, radius, size, ui};

/// Title of the dialog (template 570).
fn title() -> &'static str {
    i18n::dialog(570, "Manage extentions")
}

/// What the empty state says when the folder has no extensions.
fn empty_title() -> &'static str {
    crate::i18n::ui("No extensions installed", "拡張機能がインストールされていません")
}
fn empty_description() -> &'static str {
    crate::i18n::ui(
        "Put Lua extensions in the plugins folder next to Margrete, then reopen this dialog.",
        "Margrete と同じ場所の plugins フォルダーに Lua 拡張機能を置いてから、このダイアログを開き直してください。",
    )
}

/// Number of rows the list shows before it scrolls.
const VISIBLE_ROWS: f32 = 6.0;
/// Width of the Name and Developer labels.
const LABEL_WIDTH: f32 = 96.0;

/// An extension as the dialog shows it.
#[derive(Debug, Clone)]
struct Row {
    name: SharedString,
    title: SharedString,
    developer: SharedString,
    description: SharedString,
    checked: bool,
}

/// The row Up, Down, Home or End (`key`) moves the choice to from `chosen` in a list of `count`
/// rows; none in an empty list.
fn chosen_after(key: &str, chosen: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1);
    match key {
        "up" => last.map(|_| chosen.map_or(0, |at| at.saturating_sub(1))),
        "down" => last.map(|last| chosen.map_or(0, |at| (at + 1).min(last))),
        "home" => last.map(|_| 0),
        "end" => last,
        _ => chosen,
    }
}

/// The dialog, a kit modal over the main window, which waits on it.
///
/// The list is a focusable panel of rows with gpui-kit [`Checkbox`]es that the arrow keys, Home
/// and End move the choice through and Space checks; the buttons are kit [`Button`]s. The kit's
/// [`Root`](gpui::component::Root) moves the focus with Tab and Shift+Tab.
#[derive(Debug)]
pub(super) struct ExtensionDialog {
    shell: WeakEntity<Shell>,
    rows: Vec<Row>,
    /// The chosen row of the list.
    chosen: Option<usize>,
    /// The focus of the list.
    list_focus: FocusHandle,
    /// The focus of the dialog itself, which has it when there is no list.
    focus: FocusHandle,
    /// Scroll position of the list, kept on the chosen row.
    scroll: ScrollHandle,
}

impl ExtensionDialog {
    fn new(shell: WeakEntity<Shell>, rows: Vec<Row>, cx: &mut Context<Self>) -> Self {
        Self {
            shell,
            rows,
            chosen: None,
            list_focus: cx.focus_handle().tab_stop(true),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        }
    }

    /// Ends the dialog; with `confirm`, enables the checked extensions and loads them first.
    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm {
            let checks: Vec<bool> = self.rows.iter().map(|row| row.checked).collect();
            self.shell
                .update(cx, |shell, cx| {
                    for (record, checked) in shell.extensions.iter_mut().zip(checks) {
                        record.enabled = checked;
                    }
                    shell.load_extensions();
                    cx.notify();
                })
                .ok();
        }
        crate::kit::close_dialog(window, cx);
    }

    /// Flips the check of the row at `index`.
    fn toggle(&mut self, index: usize) {
        if let Some(row) = self.rows.get_mut(index) {
            row.checked = !row.checked;
        }
    }

    /// Keys on the list: the arrows, Home and End move the choice, Space checks the chosen row
    /// and Enter confirms.
    fn on_list_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        match key {
            "enter" => {
                cx.stop_propagation();
                return self.finish(true, window, cx);
            }
            "space" => {
                if let Some(index) = self.chosen {
                    self.toggle(index);
                }
            }
            "up" | "down" | "home" | "end" => {
                self.chosen = chosen_after(key, self.chosen, self.rows.len());
                if let Some(index) = self.chosen {
                    self.scroll.scroll_to_item(index);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// One row of the list: a check box and the file name, highlighted while chosen.
    fn render_row(&self, index: usize, row: &Row, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let chosen = self.chosen == Some(index);
        h_flex()
            .id(("extension-row", index))
            .flex_shrink_0()
            .h(px(size::ROW))
            .px_2()
            .gap_2()
            .rounded(px(radius::CONTROL))
            .whitespace_nowrap()
            .cursor_pointer()
            .when(chosen, |row| row.bg(ui().selected))
            .when(!chosen, |row| row.hover(|row| row.bg(ui().hover)))
            .child(Checkbox::new(("extension-check", index)).checked(row.checked).small().tab_stop(false).on_click(
                cx.listener(move |this, checked: &bool, window, cx| {
                    if let Some(row) = this.rows.get_mut(index) {
                        row.checked = *checked;
                    }
                    this.chosen = Some(index);
                    window.focus(&this.list_focus, cx);
                    cx.notify();
                }),
            ))
            .child(div().flex_1().min_w_0().truncate().child(row.name.clone()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.chosen = Some(index);
                    window.focus(&this.list_focus, cx);
                    cx.notify();
                }),
            )
    }

    /// The list of extensions, with a ring while it has the focus.
    fn render_list(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let rows: Vec<_> = self.rows.iter().enumerate().map(|(index, row)| self.render_row(index, row, cx)).collect();
        let focused = self.list_focus.is_focused(window);
        div()
            .relative()
            .h(px(size::ROW * VISIBLE_ROWS + 8.0))
            .rounded(px(radius::CARD))
            .bg(ui().raised)
            .border_1()
            .border_color(if focused { ui().accent } else { ui().border })
            .track_focus(&self.list_focus)
            .on_key_down(cx.listener(Self::on_list_key_down))
            .child(
                v_flex()
                    .id("extension-list")
                    .size_full()
                    .p_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(rows),
            )
            .vertical_scrollbar(&self.scroll)
    }

    /// The chosen extension's title, developer and description; empty while none is chosen,
    /// with their space kept.
    fn render_details(&self) -> impl IntoElement + use<> {
        let shown = self.chosen.and_then(|index| self.rows.get(index));
        let field = |pick: fn(&Row) -> &SharedString| shown.map(|row| pick(row).clone()).unwrap_or_default();
        let labelled = |label: &'static str, text: SharedString| {
            h_flex()
                .h(px(size::CONTROL))
                .gap_2()
                .child(div().w(px(LABEL_WIDTH)).flex_shrink_0().type_meta().child(label.replace('&', "")))
                .child(div().flex_1().min_w_0().truncate().child(text))
        };
        v_flex()
            .gap_1()
            .child(labelled(i18n::dialog(570, "&Name:"), field(|row| &row.title)))
            .child(labelled(i18n::dialog(570, "&Developer:"), field(|row| &row.developer)))
            .child(
                v_flex()
                    .gap_1()
                    .child(div().type_meta().child(i18n::dialog(570, "D&escription:").replace('&', "")))
                    .child(
                        div()
                            .id("extension-description")
                            .h(px(64.0))
                            .px_2()
                            .py_1()
                            .rounded(px(radius::CONTROL))
                            .bg(ui().raised)
                            .border_1()
                            .border_color(ui().border)
                            .text_color(ui().text_secondary)
                            .overflow_y_scroll()
                            .child(field(|row| &row.description)),
                    ),
            )
    }
}

impl Focusable for ExtensionDialog {
    /// The list, or the dialog itself when there is no list.
    fn focus_handle(&self, _: &App) -> FocusHandle {
        if self.rows.is_empty() { self.focus.clone() } else { self.list_focus.clone() }
    }
}

impl Render for ExtensionDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = if self.rows.is_empty() {
            crate::kit::empty_state(IconName::Puzzle, empty_title(), empty_description(), None).into_any_element()
        } else {
            v_flex()
                .gap_4()
                .child(
                    v_flex()
                        .gap_2()
                        .child(div().type_meta().child(i18n::dialog(570, "&Available extentions:").replace('&', "")))
                        .child(self.render_list(window, cx)),
                )
                .child(self.render_details())
                .into_any_element()
        };
        let footer = DialogFooter::new()
            .child(
                Button::new("extension-cancel")
                    .action()
                    .label(i18n::dialog(570, "Cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(false, window, cx))),
            )
            .child(
                Button::new("extension-confirm")
                    .primary()
                    .action()
                    .label(i18n::dialog(570, "Confirm"))
                    .on_click(cx.listener(|this, _, window, cx| this.finish(true, window, cx))),
            );
        v_flex()
            .id("extension-dialog")
            .gap_6()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.finish(false, window, cx);
                }
            }))
            .child(body)
            .child(footer)
    }
}

impl Shell {
    /// Opens the Manage extentions dialog as a modal over `window`, which then waits on it.
    pub(super) fn open_extension_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self
            .extensions
            .iter()
            .map(|record| Row {
                name: record.info.name.clone().into(),
                title: record.info.title.clone().into(),
                developer: record.info.developer.clone().into(),
                description: record.info.description.clone().into(),
                checked: record.enabled,
            })
            .collect();
        let shell = cx.entity().downgrade();
        let spec = crate::kit::DialogSpec::modal(title(), size::DIALOG_MD);
        self.open_dialog(spec, window, cx, |_, cx| cx.new(|cx| ExtensionDialog::new(shell, rows, cx)));
    }
}

#[cfg(test)]
mod tests {
    use super::chosen_after;

    #[test]
    fn the_keys_move_the_choice_within_the_list() {
        assert_eq!(chosen_after("down", None, 3), Some(0));
        assert_eq!(chosen_after("down", Some(2), 3), Some(2));
        assert_eq!(chosen_after("up", Some(0), 3), Some(0));
        assert_eq!(chosen_after("end", None, 3), Some(2));
        assert_eq!(chosen_after("home", Some(2), 3), Some(0));
        assert_eq!(chosen_after("down", None, 0), None);
        assert_eq!(chosen_after("left", Some(1), 3), Some(1));
    }
}
