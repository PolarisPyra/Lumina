//! Help > About Lumina, also opened by the title bar's question mark: the version and where the
//! project lives.

// Rust guideline compliant 2026-12-19

use gpui::{App, FocusHandle, Focusable, KeyDownEvent, Window, div, prelude::*, px, svg};

use super::Shell;
use crate::button::Button;
use crate::design::{TypeScale as _, radius, size, ui};
use crate::icons::IconName;

/// The project's home, where its releases and issues are.
const REPOSITORY: &str = "https://github.com/PolarisPyra/Lumina";

/// The About dialog, a modal over the main window.
#[derive(Debug)]
pub(super) struct AboutDialog {
    focus: FocusHandle,
}

impl Focusable for AboutDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for AboutDialog {
    fn render(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        let body = crate::chrome::column()
            .p_5()
            .gap_3()
            .rounded(px(radius::CARD))
            .bg(ui().raised)
            .child(
                crate::chrome::row()
                    .gap_3()
                    .child(
                        div()
                            .size_11()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(ui().accent_container)
                            .child(
                                svg()
                                    .path(IconName::Sparkles.path())
                                    .size(px(22.0))
                                    .text_color(ui().on_accent_container),
                            ),
                    )
                    .child(
                        crate::chrome::column()
                            .gap_0p5()
                            .child(div().type_section().child("Lumina"))
                            .child(
                                div()
                                    .type_metadata()
                                    .tabular()
                                    .child(concat!("Version ", env!("CARGO_PKG_VERSION"))),
                            ),
                    ),
            )
            .child(
                div()
                    .type_metadata()
                    .child("A chart editor for CHUNITHM, UMIGURI, Project SEKAI, and Sonolus."),
            );
        let footer = crate::chrome::footer()
            .justify_between()
            .child(
                Button::new("about-repository")
                    .icon(IconName::ExternalLink)
                    .label("GitHub")
                    .on_click(|_, _, context| context.open_url(REPOSITORY)),
            )
            .child(
                Button::new("about-close")
                    .primary()
                    .action()
                    .label("Close")
                    .on_click(|_, window, context| crate::design::close_dialog(window, context)),
            );
        crate::chrome::column()
            .id("about-dialog")
            .gap_6()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(on_key_down)
            .child(body)
            .child(footer)
    }
}

impl Shell {
    /// Shows the About dialog as a modal over `window`.
    pub(super) fn open_about_dialog(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let specification = crate::design::DialogSpecification::modal("About Lumina", size::DIALOG_SM);
        self.open_dialog(specification, window, context, |_, context| {
            context.new(|context| AboutDialog {
                focus: context.focus_handle(),
            })
        });
    }
}

/// Esc and Enter close the dialog from anywhere in it.
fn on_key_down(event: &KeyDownEvent, window: &mut Window, context: &mut App) {
    if matches!(event.keystroke.key.as_str(), "escape" | "enter") {
        context.stop_propagation();
        crate::design::close_dialog(window, context);
    }
}
