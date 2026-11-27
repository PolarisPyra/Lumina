//! Dialog 570, "Manage extentions" (`CDialogManagePlugins`), which Extentions > Manage
//! Extentions opens.
//!
//! The list shows the extensions of the folder by file name, checked while enabled
//! (`FUN_14003f280`). Choosing one shows its title, developer and description
//! (`FUN_14003f1c0`). Confirm takes the checks and loads the newly enabled extensions at once
//! (`FUN_14003f440`, `FUN_1400ee160`); unchecking one only takes it out of the menu, as
//! Margrete never unloads a plugin. The layout is the template's, in dialog units. The colors
//! are those of the Snap grid interval dialog; this dialog was not measured under Wine.

// Rust guideline compliant 2026-10-09

use gpui::{
    App, Bounds, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, Pixels, SharedString, WeakEntity, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px, rgb,
    size,
};

use super::Shell;
use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHECK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG,
    SURFACE, SURFACE_BORDER, TRAY_BG, TRAY_BORDER, runs,
};
use super::snap_dialog::{CAPTION, DIALOG_RADIUS, LIST_HOT, dlu_x, dlu_y, dialog_frame, render_caption};
use crate::i18n;

/// Title of the dialog (template 570).
fn title() -> &'static str {
    i18n::dialog(570, "Manage extentions")
}

/// Size of the dialog's client area in dialog units (template 570).
const CLIENT: (i32, i32) = (307, 208);
/// Left, top, width and height in dialog units of the controls of the template.
const AVAILABLE_AT: [i32; 4] = [12, 12, 282, 8];
const LIST_AT: [i32; 4] = [12, 24, 282, 72];
const NAME_LABEL_AT: [i32; 4] = [12, 102, 72, 8];
const NAME_AT: [i32; 4] = [84, 102, 210, 12];
const DEVELOPER_LABEL_AT: [i32; 4] = [12, 114, 72, 8];
const DEVELOPER_AT: [i32; 4] = [84, 114, 210, 12];
const DESCRIPTION_LABEL_AT: [i32; 4] = [12, 126, 282, 8];
const DESCRIPTION_AT: [i32; 4] = [12, 138, 282, 36];
const CONFIRM_AT: [i32; 4] = [192, 186, 50, 14];
const CANCEL_AT: [i32; 4] = [246, 186, 50, 14];

/// Height of a row of the list, which the check box image of 16 pixels sets; not measured.
const ROW_HEIGHT: f32 = 17.0;
/// Left of the check box of a row, its size, and the left of the row's text.
const CHECK_BOX: (f32, f32, f32) = (3.0, 13.0, 22.0);
/// How far the menu's check mark is moved to sit in the check box.
const CHECK_SHIFT: f32 = -4.0;
/// Space left of the text of an edit field and above it.
const EDIT_INSET: (f32, f32) = (3.0, 2.0);

/// Pixel bounds of a control at `at` in dialog units, in the client area.
fn bounds_of(at: [i32; 4]) -> Bounds<Pixels> {
    let [left, top, width, height] = at;
    Bounds { origin: point(px(dlu_x(left)), px(dlu_y(top))), size: size(px(dlu_x(width)), px(dlu_y(height))) }
}

/// The controls of the dialog that take the focus, in tab order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    List,
    Confirm,
    Cancel,
}

impl Field {
    const ORDER: [Self; 3] = [Self::List, Self::Confirm, Self::Cancel];

    /// The next control in tab order, or the previous one if `back`.
    fn step(self, back: bool) -> Self {
        let index = Self::ORDER.iter().position(|&field| field == self).unwrap_or(0);
        let count = Self::ORDER.len();
        Self::ORDER[if back { (index + count - 1) % count } else { (index + 1) % count }]
    }
}

/// An extension as the dialog shows it.
#[derive(Debug, Clone)]
struct Row {
    name: SharedString,
    title: SharedString,
    developer: SharedString,
    description: SharedString,
    checked: bool,
}

/// The dialog, in a window of its own that the main window waits on.
#[derive(Debug)]
pub(super) struct ExtensionDialog {
    shell: WeakEntity<Shell>,
    rows: Vec<Row>,
    /// The chosen row of the list.
    chosen: Option<usize>,
    focused: Field,
    focus: FocusHandle,
}

impl ExtensionDialog {
    fn new(shell: WeakEntity<Shell>, rows: Vec<Row>, cx: &mut Context<Self>) -> Self {
        Self { shell, rows, chosen: None, focused: Field::List, focus: cx.focus_handle() }
    }

    /// Options of the dialog's window, centered on `parent`.
    fn window_options(parent: Bounds<Pixels>) -> WindowOptions {
        let size = size(px(dlu_x(CLIENT.0)), px(CAPTION.0 + dlu_y(CLIENT.1)));
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(title().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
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
        window.remove_window();
    }

    /// Flips the check of the row at `index`.
    fn toggle(&mut self, index: usize) {
        if let Some(row) = self.rows.get_mut(index) {
            row.checked = !row.checked;
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let last = self.rows.len().checked_sub(1);
        match keystroke.key.as_str() {
            "tab" => self.focused = self.focused.step(keystroke.modifiers.shift),
            "enter" => self.finish(self.focused != Field::Cancel, window, cx),
            "escape" => self.finish(false, window, cx),
            "space" if self.focused == Field::List => {
                if let Some(index) = self.chosen {
                    self.toggle(index);
                }
            }
            "space" => self.finish(self.focused == Field::Confirm, window, cx),
            "up" if self.focused == Field::List => self.chosen = last.map(|_| self.chosen.map_or(0, |at| at.saturating_sub(1))),
            "down" if self.focused == Field::List => {
                self.chosen = last.map(|last| self.chosen.map_or(0, |at| (at + 1).min(last)));
            }
            "home" if self.focused == Field::List => self.chosen = last.map(|_| 0),
            "end" if self.focused == Field::List => self.chosen = last,
            _ => return,
        }
        cx.notify();
    }

    /// The list of extensions: a check box and the file name per row, the chosen row highlighted.
    fn render_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let at = bounds_of(LIST_AT);
        let rows = self.rows.iter().enumerate().map(|(index, row)| {
            let chosen = self.chosen == Some(index);
            let check = div()
                .absolute()
                .left(px(CHECK_BOX.0))
                .top(px((ROW_HEIGHT - CHECK_BOX.1) / 2.0))
                .size(px(CHECK_BOX.1))
                .rounded(px(3.5))
                .bg(rgb(if row.checked { ACCENT_BG } else { TRAY_BG }))
                .border_1()
                .border_color(rgb(if row.checked { ACCENT_BORDER } else { SURFACE_BORDER }))
                .cursor_pointer()
                .when(row.checked, |check| {
                    check.child(div().absolute().left(px(CHECK_SHIFT)).top(px(CHECK_SHIFT)).children(runs(&CHECK, rgb(ACCENT_INK))))
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.toggle(index);
                        this.chosen = Some(index);
                        this.focused = Field::List;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                );
            let text = div()
                .absolute()
                .left(px(CHECK_BOX.2))
                .right(px(4.0))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .px(px(4.0))
                .when(chosen, |text| text.text_color(rgb(LIST_HOT.1)))
                .child(row.name.clone());
            div()
                .id(("extension-row", index))
                .relative()
                .h(px(ROW_HEIGHT))
                .rounded(px(4.0))
                .whitespace_nowrap()
                .cursor_pointer()
                .when(chosen, |r| r.bg(rgb(LIST_HOT.0)))
                .hover(move |r| if chosen { r } else { r.bg(rgb(HOVER_BG)) })
                .child(check)
                .child(text)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.chosen = Some(index);
                        this.focused = Field::List;
                        cx.notify();
                    }),
                )
        });
        let focused = self.focused == Field::List;
        div()
            .id("extension-list")
            .absolute()
            .left(at.origin.x)
            .top(at.origin.y)
            .w(at.size.width)
            .h(at.size.height)
            .p(px(2.0))
            .rounded(px(6.0))
            .overflow_y_scroll()
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(if focused { ACCENT_BORDER } else { TRAY_BORDER }))
            .children(rows)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.focused = Field::List;
                    cx.notify();
                }),
            )
    }

    /// A push button with the unified modern dialog style.
    fn render_button(field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let (at, label) = match field {
            Field::Confirm => (bounds_of(CONFIRM_AT), i18n::dialog(570, "Confirm")),
            _ => (bounds_of(CANCEL_AT), i18n::dialog(570, "Cancel")),
        };
        div()
            .id(("extension-button", field as usize))
            .absolute()
            .left(at.origin.x)
            .top(at.origin.y)
            .w(at.size.width)
            .h(at.size.height)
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
                cx.listener(move |this, _, _, cx| {
                    this.focused = field;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.finish(field == Field::Confirm, window, cx)))
    }
}

/// A static text at `at` in dialog units, without its mnemonic mark.
fn render_label(at: [i32; 4], text: &'static str) -> impl IntoElement {
    let at = bounds_of(at);
    div()
        .absolute()
        .left(at.origin.x)
        .top(at.origin.y)
        .w(at.size.width)
        .text_color(rgb(INK_MUTED))
        .whitespace_nowrap()
        .child(text.replace('&', ""))
}

/// A read-only edit field at `at` in dialog units showing `text`; a tall one wraps its lines.
fn render_edit(at: [i32; 4], text: SharedString) -> impl IntoElement {
    let at = bounds_of(at);
    div()
        .absolute()
        .left(at.origin.x)
        .top(at.origin.y)
        .w(at.size.width)
        .h(at.size.height)
        .rounded(px(5.0))
        .overflow_hidden()
        .bg(rgb(TRAY_BG))
        .border_1()
        .border_color(rgb(TRAY_BORDER))
        .child(div().relative().pl(px(EDIT_INSET.0 + 3.0)).pt(px(EDIT_INSET.1)).pr(px(EDIT_INSET.0 + 3.0)).child(text))
}

impl Focusable for ExtensionDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ExtensionDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.chosen.and_then(|index| self.rows.get(index));
        let field = |pick: fn(&Row) -> &SharedString| shown.map(|row| pick(row).clone()).unwrap_or_default();
        let footer = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(dlu_y(CONFIRM_AT[1]) - 11.0))
            .bottom_0()
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER));
        let client = div()
            .relative()
            .w(px(dlu_x(CLIENT.0)))
            .h(px(dlu_y(CLIENT.1)))
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .child(render_label(AVAILABLE_AT, i18n::dialog(570, "&Available extentions:")))
            .child(self.render_list(cx))
            .child(render_label(NAME_LABEL_AT, i18n::dialog(570, "&Name:")))
            .child(render_edit(NAME_AT, field(|row| &row.title)))
            .child(render_label(DEVELOPER_LABEL_AT, i18n::dialog(570, "&Developer:")))
            .child(render_edit(DEVELOPER_AT, field(|row| &row.developer)))
            .child(render_label(DESCRIPTION_LABEL_AT, i18n::dialog(570, "D&escription:")))
            .child(render_edit(DESCRIPTION_AT, field(|row| &row.description)))
            .child(footer)
            .child(Self::render_button(Field::Confirm, cx))
            .child(Self::render_button(Field::Cancel, cx));
        div()
            .id("extension-dialog")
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
            .child(render_caption(title(), |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .child(dialog_frame())
    }
}

impl Shell {
    /// Opens the Manage extentions dialog centered on `window`, which then waits on it.
    pub(super) fn open_extension_dialog(&mut self, window: &Window, cx: &mut Context<Self>) {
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
        let opened = cx.open_window(ExtensionDialog::window_options(window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| ExtensionDialog::new(shell, rows, cx));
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
}

#[cfg(test)]
mod tests {
    use super::{CLIENT, CONFIRM_AT, LIST_AT, bounds_of, dlu_x, dlu_y};
    use gpui::{point, px, size};

    #[test]
    fn the_template_maps_to_pixels() {
        assert_eq!((dlu_x(CLIENT.0), dlu_y(CLIENT.1)), (537.0, 364.0));
        let list = bounds_of(LIST_AT);
        assert_eq!((list.origin, list.size), (point(px(21.0), px(42.0)), size(px(494.0), px(126.0))));
        assert_eq!(bounds_of(CONFIRM_AT).origin, point(px(336.0), px(326.0)));
    }
}
