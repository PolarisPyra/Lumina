//! The title bar: the menu triggers, the window's title on a strip that moves the window, the
//! About and update buttons and, where Lumina draws the window's frame, the window buttons and
//! the edges that resize it.

// Rust guideline compliant 2026-12-19

use std::path::PathBuf;

use gpui::{
    Animation, AnimationExt as _, CursorStyle, Decorations, Div, MouseButton, ResizeEdge, Stateful, Transformation,
    Window, WindowControlArea, div, percentage, prelude::*, px,
};

use super::Shell;
use crate::design::{Tone, TypeScale as _, radius, size, ui};
use crate::icons::IconName;
use crate::update;

/// Width of a window button, as wide as Windows draws its caption buttons.
const CAPTION_W: f32 = 46.0;
/// Width of an About or update button.
const BUTTON_W: f32 = 32.0;
/// Width of the band along a client-drawn frame's edges that resizes the window.
const RESIZE_BAND: f32 = 6.0;

/// Where the updater stands.
#[derive(Debug, Default)]
pub(super) enum Update {
    /// No newer release was found, or the check has not finished.
    #[default]
    Current,
    /// A newer release is waiting; its button installs it.
    Available(update::Release),
    /// The release is being downloaded and swapped in.
    Installing,
    /// The release is installed at this path and starts once the window closes; closing was
    /// cancelled at a save prompt, so its button asks again.
    Installed(PathBuf),
}

impl Shell {
    /// Looks for a newer release in the background and shows the update button when there is.
    pub(super) fn check_for_update(cx: &mut Context<Self>) {
        cx.spawn(async |this, cx| match cx.background_spawn(async { update::check() }).await {
            Ok(Some(release)) => {
                this.update(cx, |this, cx| {
                    this.update = Update::Available(release);
                    cx.notify();
                })
                .ok();
            }
            Ok(None) => {}
            Err(error) => eprintln!("Cannot look for updates: {error}"),
        })
        .detach();
    }

    /// Downloads and installs the waiting release, then closes the window, once its charts are
    /// saved or their changes dismissed, and starts the new version.
    fn install_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match std::mem::replace(&mut self.update, Update::Installing) {
            Update::Available(release) => {
                cx.spawn_in(window, async move |this, cx| {
                    let staged = release.clone();
                    let installed = cx.background_spawn(async move { update::install(&staged) }).await;
                    this.update_in(cx, |this, window, cx| {
                        match installed {
                            Ok(program) => this.restart(program, window, cx),
                            Err(error) => {
                                this.update = Update::Available(release);
                                crate::design::toast(
                                    window,
                                    cx,
                                    Tone::Error,
                                    "Cannot install the update",
                                    Some(error.to_string().into()),
                                );
                            }
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Update::Installed(program) => self.restart(program, window, cx),
            other => self.update = other,
        }
        cx.notify();
    }

    /// Closes every window, after the save prompts, and starts the installed `program`.
    fn restart(&mut self, program: PathBuf, window: &Window, cx: &Context<Self>) {
        self.update = Update::Installed(program.clone());
        Self::close_all(window, cx, move |_, cx| {
            if let Err(error) = update::relaunch(&program) {
                eprintln!("Cannot start the updated Lumina: {error}");
            }
            cx.quit();
        });
    }

    /// Whether Lumina draws the window's frame: on Windows, where it hides the caption, and
    /// where the platform leaves the decorations to the program.
    fn draws_frame(window: &Window) -> bool {
        cfg!(windows) || matches!(window.window_decorations(), Decorations::Client { .. })
    }

    /// Everything right of the menu triggers: the title strip, the About and update buttons and
    /// the window buttons.
    pub(super) fn render_title_controls(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = Self::draws_frame(window);
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .when(!frame, Styled::pr_2)
            .child(self.render_title_strip(frame))
            .child(
                bar_button("title-about", IconName::CircleQuestionMark, "About Lumina")
                    .on_click(cx.listener(|this, _, window, cx| this.open_about_dialog(window, cx))),
            )
            .children(self.render_update_button(cx))
            .when(frame, |bar| bar.child(div().w(px(8.0))).children(Self::render_window_buttons(window, cx)))
    }

    /// The window's title, centred on the strip that moves the window.
    fn render_title_strip(&self, frame: bool) -> Stateful<Div> {
        div()
            .id("title-strip")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(div().truncate().text_color(ui().text_muted).child(self.shown_title.clone()))
            .when(frame && cfg!(windows), |strip| strip.window_control_area(WindowControlArea::Drag))
            .when(frame && !cfg!(windows), |strip| {
                strip
                    .on_mouse_down(MouseButton::Left, |event, window, _| {
                        if event.click_count == 2 {
                            window.zoom_window();
                        } else {
                            window.start_window_move();
                        }
                    })
                    .on_mouse_down(MouseButton::Right, |event, window, _| window.show_window_menu(event.position))
            })
    }

    /// The update button, while there is a release to install: it downloads and installs it in
    /// one go, spinning meanwhile.
    fn render_update_button(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let (icon, tip, version) = match &self.update {
            Update::Current => return None,
            Update::Available(release) => {
                (IconName::Download, "Download and install the update", Some(format!("v{}", release.version)))
            }
            Update::Installing => (IconName::LoaderCircle, "Installing the update", None),
            Update::Installed(_) => (IconName::Download, "Restart to finish the update", None),
        };
        let glyph = gpui::svg().path(icon.path()).size(px(size::ICON)).text_color(ui().accent);
        let glyph = if matches!(self.update, Update::Installing) {
            glyph
                .with_animation(
                    "update-spin",
                    Animation::new(std::time::Duration::from_secs(1)).repeat(),
                    |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
                )
                .into_any_element()
        } else {
            glyph.into_any_element()
        };
        Some(
            bar_slot("title-update", tip)
                .min_w(px(BUTTON_W))
                .px_2()
                .gap_1p5()
                .rounded(px(radius::CONTROL))
                .cursor_pointer()
                .hover(|s| s.bg(ui().hover))
                .active(|s| s.bg(ui().pressed))
                .child(glyph)
                .children(version.map(|version| div().type_meta().text_color(ui().accent).child(version)))
                .on_click(cx.listener(|this, _, window, cx| this.install_update(window, cx))),
        )
    }

    /// Minimize, maximize or restore, and close. Windows handles them as caption buttons; other
    /// platforms through the listeners.
    fn render_window_buttons(window: &Window, cx: &mut Context<Self>) -> [Stateful<Div>; 3] {
        let (zoom_icon, zoom_tip) = if window.is_maximized() {
            (IconName::WindowRestore, "Restore")
        } else {
            (IconName::WindowMaximize, "Maximize")
        };
        let caption = |id: &'static str, icon: IconName, tip: &'static str, area: WindowControlArea| {
            bar_slot(id, tip)
                .w(px(CAPTION_W))
                .h_full()
                .group(id)
                .child(
                    gpui::svg()
                        .path(icon.path())
                        .size(px(size::ICON_SM))
                        .text_color(ui().text_secondary)
                        .when(area == WindowControlArea::Close, |svg| {
                            svg.group_hover(id, |s| s.text_color(ui().on_accent))
                        }),
                )
                .when(cfg!(windows), |button| button.window_control_area(area))
        };
        let minimize = caption("title-minimize", IconName::WindowMinimize, "Minimize", WindowControlArea::Min)
            .hover(|s| s.bg(ui().hover))
            .when(!cfg!(windows), |button| button.on_click(|_, window, _| window.minimize_window()));
        let zoom = caption("title-zoom", zoom_icon, zoom_tip, WindowControlArea::Max)
            .hover(|s| s.bg(ui().hover))
            .when(!cfg!(windows), |button| button.on_click(|_, window, _| window.zoom_window()));
        let close = caption("title-close", IconName::WindowClose, "Close", WindowControlArea::Close)
            .hover(|s| s.bg(ui().danger))
            .when(!cfg!(windows), |button| {
                button.on_click(cx.listener(|this, _, window, cx| {
                    if this.should_close(window, cx) {
                        window.remove_window();
                    }
                }))
            });
        [minimize, zoom, close]
    }

    /// The bands along the edges and corners of a client-drawn frame that resize the window;
    /// none while the window is tiled or Windows draws the frame.
    pub(super) fn render_resize_edges(window: &Window) -> Vec<Div> {
        let Decorations::Client { tiling } = window.window_decorations() else {
            return Vec::new();
        };
        if tiling.is_tiled() || window.is_maximized() {
            return Vec::new();
        }
        let band = px(RESIZE_BAND);
        [
            ResizeEdge::Top,
            ResizeEdge::Bottom,
            ResizeEdge::Left,
            ResizeEdge::Right,
            ResizeEdge::TopLeft,
            ResizeEdge::TopRight,
            ResizeEdge::BottomLeft,
            ResizeEdge::BottomRight,
        ]
        .into_iter()
        .map(|edge| {
            let strip = div().absolute();
            let (strip, cursor) = match edge {
                ResizeEdge::Top => (strip.top_0().left(band).right(band).h(band), CursorStyle::ResizeUpDown),
                ResizeEdge::Bottom => (strip.bottom_0().left(band).right(band).h(band), CursorStyle::ResizeUpDown),
                ResizeEdge::Left => (strip.left_0().top(band).bottom(band).w(band), CursorStyle::ResizeLeftRight),
                ResizeEdge::Right => (strip.right_0().top(band).bottom(band).w(band), CursorStyle::ResizeLeftRight),
                ResizeEdge::TopLeft => (strip.top_0().left_0().size(band), CursorStyle::ResizeUpLeftDownRight),
                ResizeEdge::TopRight => (strip.top_0().right_0().size(band), CursorStyle::ResizeUpRightDownLeft),
                ResizeEdge::BottomLeft => (strip.bottom_0().left_0().size(band), CursorStyle::ResizeUpRightDownLeft),
                ResizeEdge::BottomRight => (strip.bottom_0().right_0().size(band), CursorStyle::ResizeUpLeftDownRight),
            };
            strip.cursor(cursor).on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                window.start_window_resize(edge);
            })
        })
        .collect()
    }
}

/// A slot of the title bar with the tooltip `tip`, its content centred.
fn bar_slot(id: &'static str, tip: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(size::CONTROL))
        .flex()
        .items_center()
        .justify_center()
        .tooltip(move |_, cx| crate::chrome::key_hint(tip, None, cx))
}

/// A title bar button showing `icon`.
fn bar_button(id: &'static str, icon: IconName, tip: &'static str) -> Stateful<Div> {
    bar_slot(id, tip)
        .w(px(BUTTON_W))
        .rounded(px(radius::CONTROL))
        .cursor_pointer()
        .hover(|s| s.bg(ui().hover))
        .active(|s| s.bg(ui().pressed))
        .child(gpui::svg().path(icon.path()).size(px(size::ICON)).text_color(ui().text_secondary))
}
