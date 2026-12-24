//! View > Toolbars and Docking Windows > Customize…, the dialog that shows and hides the
//! toolbars and the docking panes.
//!
//! MFC's customization dialog (`CMFCToolBarsCustomizeDialog`) edits toolbars button by button
//! and drags them around the frame. A window as custom-drawn as the port's has neither, so the
//! port's dialog is a list of the four toolbars and the panes of the game being edited, each with a check box, OK
//! and Cancel. While `LockToolbars` is on the boxes are disabled, since a locked layout cannot
//! be changed; Cancel leaves every box as it was.

use crate::button::Button;
use crate::toggle::Toggle;
use gpui::{
    AnyElement, App, FocusHandle, Focusable, KeyDownEvent, MouseButton, WeakEntity, Window, div,
    prelude::*, px,
};

use super::panes::PaneKind;
use super::toolbar::ToolbarId;
use super::{Game, Shell};
use crate::design::{DialogSpecification, TypeScale as _, radius, size, ui};
use crate::i18n;

/// Title of the dialog, which Margrete has no string for.
fn title() -> &'static str {
    i18n::ui("Customize", "カスタマイズ")
}

/// Which list a row belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Toolbar,
    Pane,
}
/// Number of toolbars in [`ToolbarId::ALL`].
const TOOLBAR_COUNT: usize = 4;

/// The dialog's state: the boxes as they are being edited.
#[derive(Debug)]
pub(super) struct CustomizeDialog {
    shell: WeakEntity<Shell>,
    /// Each toolbar of [`ToolbarId::ALL`] and each pane of [`PaneKind::ALL`], by their index:
    /// whether the box is ticked while the dialog is open.
    toolbars: [bool; TOOLBAR_COUNT],
    panes: [bool; PaneKind::ALL.len()],
    /// The game being edited, whose panes the dialog lists.
    game: Game,
    /// Whether the layout is locked, which greys every box.
    locked: bool,
}

impl CustomizeDialog {
    fn new(shell: WeakEntity<Shell>, window: &mut Window, context: &mut Context<Self>) -> Self {
        let unbound = (
            [true; TOOLBAR_COUNT],
            [false; PaneKind::ALL.len()],
            false,
            Game::Chunithm,
        );
        let (toolbars, panes, locked, game) = shell.upgrade().map_or(unbound, |shell| {
            let shell = shell.read(context);
            let panes = PaneKind::ALL.map(|pane| shell.panes.is_shown(pane));
            (
                shell.settings.toolbars_shown,
                panes,
                shell.settings.lock_toolbars,
                shell.game,
            )
        });
        window.focus(&context.focus_handle(), context);
        Self {
            shell,
            toolbars,
            panes,
            game,
            locked,
        }
    }

    /// Writes the boxes into the window's layout and closes, or just closes.
    fn finish(&mut self, confirm: bool, window: &mut Window, context: &mut Context<Self>) {
        if confirm {
            let (toolbars, panes) = (self.toolbars, self.panes);
            self.shell
                .update(context, |shell, context| {
                    shell.settings.toolbars_shown = toolbars;
                    for (index, pane) in PaneKind::ALL.into_iter().enumerate() {
                        if pane.game().is_level() == shell.game.is_level()
                            && shell.panes.is_shown(pane) != panes[index]
                        {
                            shell.panes.toggle(pane);
                        }
                    }
                    context.notify();
                })
                .ok();
        }
        crate::design::close_dialog(window, context);
    }

    /// Flips the box at `index` of `kind`.
    fn flip(&mut self, kind: Kind, index: usize) {
        match kind {
            Kind::Toolbar => self.toolbars[index] ^= true,
            Kind::Pane => self.panes[index] ^= true,
        }
    }

    /// One row of the list: a check box with the name of a toolbar or pane.
    fn row(
        &self,
        kind: Kind,
        index: usize,
        label: &'static str,
        checked: bool,
        context: &mut Context<Self>,
    ) -> AnyElement {
        let locked = self.locked;
        let id = (
            match kind {
                Kind::Toolbar => "customize-toolbar",
                Kind::Pane => "customize-pane",
            },
            index,
        );
        let box_id = (
            match kind {
                Kind::Toolbar => "customize-toolbar-box",
                Kind::Pane => "customize-pane-box",
            },
            index,
        );
        crate::chrome::row()
            .id(id)
            .h(px(size::ROW))
            .px_2()
            .rounded(px(radius::CONTROL))
            .when(!locked, |row| {
                row.hover(|row| row.bg(ui().hover)).cursor_pointer()
            })
            .child(
                Toggle::checkbox(box_id)
                    .checked(checked)
                    .disabled(locked)
                    .label(label),
            )
            .when(!locked, |row| {
                row.on_mouse_down(
                    MouseButton::Left,
                    context.listener(move |this, _, _, context| {
                        this.flip(kind, index);
                        context.notify();
                    }),
                )
            })
            .into_any_element()
    }
}

impl Focusable for CustomizeDialog {
    fn focus_handle(&self, context: &App) -> FocusHandle {
        context.focus_handle()
    }
}

impl Render for CustomizeDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let mut toolbars = Vec::new();
        for toolbar in ToolbarId::ALL {
            let checked = self.toolbars[toolbar.index()];
            toolbars.push(self.row(Kind::Toolbar, toolbar.index(), toolbar.title(), checked, context));
        }
        let mut panes = Vec::new();
        for pane in PaneKind::ALL
            .into_iter()
            .filter(|pane| pane.game().is_level() == self.game.is_level())
        {
            let checked = self.panes[pane.index()];
            panes.push(self.row(
                Kind::Pane,
                pane.index(),
                pane.title_for(self.game),
                checked,
                context,
            ));
        }
        let locked = self.locked.then(|| {
            div().type_metadata().child(i18n::ui(
                "Toolbars are locked: unlock them from View > Lock Toolbars.",
                "ツールバーはロックされています: 表示 > ツールバーのロック で解除できます。",
            ))
        });
        let footer = crate::chrome::footer()
            .child(
                Button::new("customize-cancel")
                    .action()
                    .label(i18n::ui("Cancel", "キャンセル"))
                    .on_click(context.listener(|this, _, window, context| this.finish(false, window, context))),
            )
            .child(
                Button::new("customize-ok")
                    .primary()
                    .action()
                    .label(i18n::ui("OK", "OK"))
                    .on_click(context.listener(|this, _, window, context| this.finish(true, window, context))),
            );
        crate::chrome::column()
            .gap_4()
            .type_body()
            .child(
                div()
                    .type_section()
                    .child(i18n::ui("Toolbars", "ツールバー")),
            )
            .child(crate::chrome::column().gap_0p5().children(toolbars))
            .child(div().type_section().child(i18n::ui("Panes", "ペイン")))
            .child(crate::chrome::column().gap_0p5().children(panes))
            .children(locked)
            .child(footer)
            .capture_key_down(context.listener(|this, event: &KeyDownEvent, window, context| {
                if event.keystroke.key == "escape" {
                    context.stop_propagation();
                    this.finish(false, window, context);
                }
            }))
    }
}

impl Shell {
    /// Opens the Customize dialog over `window`.
    pub(super) fn open_customize_dialog(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let shell = context.entity().downgrade();
        self.open_dialog(
            DialogSpecification::modal(title(), size::DIALOG_SM),
            window,
            context,
            |window, context| context.new(|context| CustomizeDialog::new(shell, window, context)),
        );
    }
}
