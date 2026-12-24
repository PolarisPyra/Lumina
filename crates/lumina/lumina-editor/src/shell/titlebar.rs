//! The title bar: the menu triggers, the window's title on a strip that moves the window, the
//! About and update buttons and, where Lumina draws the window's frame, the window buttons and
//! the edges that resize it.

// Rust guideline compliant 2026-12-19

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, CursorStyle, Decorations, Div, MouseButton, ResizeEdge,
    SharedString, Stateful, Transformation, Window, WindowControlArea, div, percentage, prelude::*,
    px,
};

use super::Shell;
use crate::design::{Tone, radius, size, ui};
use crate::icons::IconName;
use crate::update;

/// Width of a window button: square with the bar, as Patchwork draws them.
const CAPTION_WIDTH: f32 = size::MENU_BAR;
/// Side of the square About and update buttons, as Patchwork's title bar buttons.
const BUTTON_WIDTH: f32 = 28.0;
/// Size of an About or update button's icon.
const BAR_ICON: f32 = 18.0;
/// Height of the rule between the title bar's buttons and the window buttons.
const DIVIDER_HEIGHT: f32 = 20.0;
/// Width of the band along a client-drawn frame's edges that resizes the window.
const RESIZE_BAND: f32 = 6.0;
/// How often the window redraws while an update downloads, to show its progress.
const PROGRESS_TICK: Duration = Duration::from_millis(150);
/// The update button's green on a dark shell; see [`update_ink`].
const UPDATE_INK_ON_DARK: u32 = 0x4a_de80;

/// Where the updater stands.
#[derive(Debug, Default)]
pub(super) enum Update {
    /// No check has run yet.
    #[default]
    Idle,
    /// Asking GitHub for the newest release.
    Checking,
    /// The running program is the newest release.
    UpToDate,
    /// The last check failed, for the reason given.
    Failed(SharedString),
    /// A newer release is waiting; its button installs it.
    Available(update::Release),
    /// The release is being downloaded and swapped in; the percent of it that has arrived.
    Installing(Arc<AtomicU8>),
    /// The release is installed at this path and starts once the window closes; closing was
    /// cancelled at a save prompt, so its button asks again.
    Installed(PathBuf),
}

impl Update {
    /// The percent of the download that has arrived, while installing.
    pub(super) fn progress(&self) -> Option<u8> {
        match self {
            Self::Installing(percent) => Some(percent.load(Ordering::Relaxed)),
            _ => None,
        }
    }
}

impl Shell {
    /// Looks for a newer release on the followed channel in the background and shows the update
    /// button when there is. Does nothing while a check or an install is under way.
    pub(super) fn check_for_update(&mut self, context: &mut Context<Self>) {
        if update::is_development()
            || !matches!(
                self.update,
                Update::Idle | Update::UpToDate | Update::Failed(_)
            )
        {
            return;
        }
        self.update = Update::Checking;
        context.notify();
        let channel = self.update_channel;
        context.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move { update::check(channel) })
                .await;
            this.update(cx, |this, context| {
                // A switch of channel while this check ran started a check of its own.
                if this.update_channel != channel {
                    return;
                }
                this.update = match found {
                    Ok(Some(release)) => Update::Available(release),
                    Ok(None) => Update::UpToDate,
                    Err(error) => {
                        eprintln!("Cannot look for updates: {error}");
                        Update::Failed(format!("Cannot look for updates: {error}").into())
                    }
                };
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Follows `channel` from now on, saving it for the next start, and looks for its newest
    /// release. Does nothing while an update downloads or waits for a restart.
    pub(super) fn set_update_channel(&mut self, channel: update::Channel, context: &mut Context<Self>) {
        if channel == self.update_channel
            || matches!(self.update, Update::Installing(_) | Update::Installed(_))
        {
            return;
        }
        if let Err(error) = update::set_channel(channel) {
            eprintln!("Cannot save the update channel: {error}");
        }
        self.update_channel = channel;
        self.update = Update::Idle;
        self.check_for_update(context);
    }

    /// What the update button of Preferences does: checks for a release, installs the one
    /// found, or restarts into the installed one.
    pub(super) fn run_update_action(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if update::is_development() {
            return;
        }
        match self.update {
            Update::Idle | Update::UpToDate | Update::Failed(_) => self.check_for_update(context),
            Update::Available(_) | Update::Installed(_) => self.install_update(window, context),
            Update::Checking | Update::Installing(_) => {}
        }
    }

    /// Downloads and installs the waiting release, then closes the window, once its charts are
    /// saved or their changes dismissed, and starts the new version.
    fn install_update(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let percent = Arc::new(AtomicU8::new(0));
        match std::mem::replace(&mut self.update, Update::Installing(Arc::clone(&percent))) {
            Update::Available(release) => {
                // Redraws while the download runs, so the progress moves.
                context.spawn(async |this, cx| {
                    loop {
                        cx.background_executor().timer(PROGRESS_TICK).await;
                        let installing = this
                            .update(cx, |this, context| {
                                context.notify();
                                matches!(this.update, Update::Installing(_))
                            })
                            .unwrap_or(false);
                        if !installing {
                            break;
                        }
                    }
                })
                .detach();
                context.spawn_in(window, async move |this, context| {
                    let staged = release.clone();
                    let installed = context
                        .background_spawn(async move {
                            update::install(&staged, |received, total| {
                                let done =
                                    u8::try_from(received.saturating_mul(100) / total.max(1))
                                        .unwrap_or(100);
                                percent.store(done.min(100), Ordering::Relaxed);
                            })
                        })
                        .await;
                    this.update_in(context, |this, window, context| {
                        match installed {
                            Ok(program) => this.restart(program, window, context),
                            Err(error) => {
                                this.update = Update::Available(release);
                                crate::design::toast(
                                    window,
                                    context,
                                    Tone::Error,
                                    "Cannot install the update",
                                    Some(error.to_string().into()),
                                );
                            }
                        }
                        context.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Update::Installed(program) => self.restart(program, window, context),
            other => self.update = other,
        }
        context.notify();
    }

    /// Closes every window, after the save prompts, and starts the installed `program`.
    fn restart(&mut self, program: PathBuf, window: &Window, context: &Context<Self>) {
        self.update = Update::Installed(program.clone());
        Self::close_all(window, context, move |_, context| {
            if let Err(error) = update::relaunch(&program) {
                eprintln!("Cannot start the updated Lumina: {error}");
            }
            context.quit();
        });
    }

    /// Whether Lumina draws the window's frame: on Windows, where it hides the caption, and
    /// where the platform leaves the decorations to the program.
    fn draws_frame(window: &Window) -> bool {
        cfg!(windows) || matches!(window.window_decorations(), Decorations::Client { .. })
    }

    /// Everything right of the menu triggers: the title strip, the About and update buttons and
    /// the window buttons.
    pub(super) fn render_title_controls(
        &self,
        window: &Window,
        context: &mut Context<Self>,
    ) -> impl IntoElement {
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
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        bar_button("title-about", IconName::Question, "About Lumina").on_click(
                            context.listener(|this, _, window, context| this.open_about_dialog(window, context)),
                        ),
                    )
                    .children(self.render_update_button(context)),
            )
            .when(frame, |bar| {
                bar.child(
                    div()
                        .flex_none()
                        .w(px(1.0))
                        .h(px(DIVIDER_HEIGHT))
                        .mx_2()
                        .bg(ui().border),
                )
                .children(Self::render_window_buttons(window, context))
            })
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
            .child(
                div()
                    .truncate()
                    .text_color(ui().text_muted)
                    .child(self.shown_title.clone()),
            )
            .when(frame && cfg!(windows), |strip| {
                strip.window_control_area(WindowControlArea::Drag)
            })
            .when(frame && !cfg!(windows), |strip| {
                strip
                    .on_mouse_down(MouseButton::Left, |event, window, _| {
                        if event.click_count == 2 {
                            window.zoom_window();
                        } else {
                            window.start_window_move();
                        }
                    })
                    .on_mouse_down(MouseButton::Right, |event, window, _| {
                        window.show_window_menu(event.position);
                    })
            })
    }

    /// The update button, shown only while a newer release is out, downloading or installed: a
    /// download arrow, spinning while it downloads. Without one the About button sits at the end.
    fn render_update_button(&self, context: &mut Context<Self>) -> Option<Stateful<Div>> {
        if update::is_development() {
            return None;
        }
        let (icon, tip) = match &self.update {
            Update::Idle | Update::Checking | Update::UpToDate | Update::Failed(_) => return None,
            Update::Available(_) => (IconName::DownloadSimple, "Download and install the update"),
            Update::Installing(_) => (IconName::CircleNotch, "Downloading the update"),
            Update::Installed(_) => (IconName::DownloadSimple, "Restart to update"),
        };
        let glyph = gpui::svg()
            .path(icon.path())
            .size(px(BAR_ICON))
            .text_color(update_ink());
        let glyph = if matches!(self.update, Update::Installing(_)) {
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
        let button = bar_slot("title-update", tip)
            .w(px(BUTTON_WIDTH))
            .rounded(px(radius::CONTROL))
            .hover(|s| s.bg(ui().hover))
            .child(glyph);
        Some(if matches!(self.update, Update::Installing(_)) {
            button
        } else {
            button
                .cursor_pointer()
                .active(|s| s.bg(ui().pressed))
                .on_click(context.listener(|this, _, window, context| this.install_update(window, context)))
        })
    }

    /// Minimize, maximize or restore, and close. Windows handles them as caption buttons; other
    /// platforms through the listeners.
    fn render_window_buttons(window: &Window, context: &mut Context<Self>) -> [Stateful<Div>; 3] {
        let (zoom_icon, zoom_tip) = if window.is_maximized() {
            (IconName::WindowRestore, "Restore")
        } else {
            (IconName::WindowMaximize, "Maximize")
        };
        let caption =
            |id: &'static str, icon: IconName, tip: &'static str, area: WindowControlArea| {
                bar_slot(id, tip)
                    .w(px(CAPTION_WIDTH))
                    // Full bar height, up through the bar's top inset.
                    .h(px(size::MENU_BAR))
                    .mt(px(-super::menubar::BAR_INSET))
                    .group(id)
                    .child(
                        gpui::svg()
                            .path(icon.path())
                            .size(px(size::ICON_SM))
                            .text_color(ui().text)
                            .when(area == WindowControlArea::Close, |svg| {
                                svg.group_hover(id, |s| s.text_color(ui().on_accent))
                            }),
                    )
                    .when(cfg!(windows), |button| button.window_control_area(area))
            };
        let minimize = caption(
            "title-minimize",
            IconName::WindowMinimize,
            "Minimize",
            WindowControlArea::Min,
        )
        .hover(|s| s.bg(ui().hover))
        .when(!cfg!(windows), |button| {
            button.on_click(|_, window, _| window.minimize_window())
        });
        let zoom = caption("title-zoom", zoom_icon, zoom_tip, WindowControlArea::Max)
            .hover(|s| s.bg(ui().hover))
            .when(!cfg!(windows), |button| {
                button.on_click(|_, window, _| window.zoom_window())
            });
        let close = caption(
            "title-close",
            IconName::WindowClose,
            "Close",
            WindowControlArea::Close,
        )
        .hover(|s| s.bg(ui().danger))
        .when(!cfg!(windows), |button| {
            button.on_click(context.listener(|this, _, window, context| {
                if this.should_close(window, context) {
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
                ResizeEdge::Top => (
                    strip.top_0().left(band).right(band).h(band),
                    CursorStyle::ResizeUpDown,
                ),
                ResizeEdge::Bottom => (
                    strip.bottom_0().left(band).right(band).h(band),
                    CursorStyle::ResizeUpDown,
                ),
                ResizeEdge::Left => (
                    strip.left_0().top(band).bottom(band).w(band),
                    CursorStyle::ResizeLeftRight,
                ),
                ResizeEdge::Right => (
                    strip.right_0().top(band).bottom(band).w(band),
                    CursorStyle::ResizeLeftRight,
                ),
                ResizeEdge::TopLeft => (
                    strip.top_0().left_0().size(band),
                    CursorStyle::ResizeUpLeftDownRight,
                ),
                ResizeEdge::TopRight => (
                    strip.top_0().right_0().size(band),
                    CursorStyle::ResizeUpRightDownLeft,
                ),
                ResizeEdge::BottomLeft => (
                    strip.bottom_0().left_0().size(band),
                    CursorStyle::ResizeUpRightDownLeft,
                ),
                ResizeEdge::BottomRight => (
                    strip.bottom_0().right_0().size(band),
                    CursorStyle::ResizeUpLeftDownRight,
                ),
            };
            strip
                .cursor(cursor)
                .on_mouse_down(MouseButton::Left, move |_, window, context| {
                    context.stop_propagation();
                    window.start_window_resize(edge);
                })
        })
        .collect()
    }
}

/// The update button's green: brighter than the theme's success green on a dark shell, where
/// that one reads as muddy at icon size.
fn update_ink() -> gpui::Hsla {
    if ui().base.l < 0.5 {
        gpui::rgb(UPDATE_INK_ON_DARK).into()
    } else {
        ui().success
    }
}

/// A slot of the title bar with the tooltip `tip`, its content centred.
fn bar_slot(id: &'static str, tip: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(BUTTON_WIDTH))
        .flex()
        .items_center()
        .justify_center()
        .tooltip(move |_, context| crate::chrome::key_hint(tip, None, context))
}

/// A title bar button showing `icon`.
fn bar_button(id: &'static str, icon: IconName, tip: &'static str) -> Stateful<Div> {
    bar_slot(id, tip)
        .w(px(BUTTON_WIDTH))
        .rounded(px(radius::CONTROL))
        .cursor_pointer()
        .hover(|s| s.bg(ui().hover))
        .active(|s| s.bg(ui().pressed))
        .group(id)
        .child(
            gpui::svg()
                .path(icon.path())
                .size(px(BAR_ICON))
                .text_color(ui().text_muted)
                .group_hover(id, |s| s.text_color(ui().text)),
        )
}
