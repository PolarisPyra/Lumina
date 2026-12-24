//! Window-local modal stack and timed notifications.

// Rust guideline compliant 2026-10-09

use crate::{
    chrome::{column, row},
    design::{DialogSpecification, Presentation, Tone, TypeScale as _, radius, size, ui},
    icons::IconName,
};
use gpui::{
    AnyView, App, Entity, FocusHandle, Global, MouseButton, SharedString, WeakEntity, Window,
    WindowId, div, prelude::*, px, svg,
};
use std::{collections::HashMap, time::Duration};

/// Seconds a notice stays before it goes away by itself.
const NOTICE_SECONDS: u64 = 6;
/// Notices shown at once, the newest ones.
const MAX_SHOWN_NOTICES: usize = 4;
/// Pixels a dialog stays smaller than the window by, across and down.
const DIALOG_WINDOW_MARGIN: f32 = 32.;

/// Measures of a notice, in pixels.
mod notice {
    pub const WIDTH: f32 = 344.;
    /// Moves the icon down to the middle of the title's line.
    pub const ICON_TOP_MARGIN: f32 = 2.0;
    pub const DETAIL_OPACITY: f32 = 0.75;
}

#[derive(Default)]
struct Windows(HashMap<WindowId, WeakEntity<Host>>);
impl Global for Windows {}

struct Modal {
    view: AnyView,
    specification: DialogSpecification,
    previous: Option<FocusHandle>,
    scope: FocusHandle,
}

struct Notice {
    id: u64,
    tone: Tone,
    title: SharedString,
    detail: Option<SharedString>,
}

pub(crate) struct Host {
    editor: AnyView,
    stack: Vec<Modal>,
    notices: Vec<Notice>,
    sequence: u64,
}

impl Host {
    pub(crate) fn attach(editor: AnyView, window: &Window, context: &mut App) -> Entity<Self> {
        let id = window.window_handle().window_id();
        context.new(|context| {
            let weak = context.weak_entity();
            context.default_global::<Windows>().0.insert(id, weak);
            context.on_release(move |_, context| {
                context.default_global::<Windows>().0.remove(&id);
            })
            .detach();
            Self {
                editor,
                stack: Vec::new(),
                notices: Vec::new(),
                sequence: 0,
            }
        })
    }

    fn get(window: &Window, context: &App) -> Entity<Self> {
        context.global::<Windows>().0[&window.window_handle().window_id()]
            .upgrade()
            .expect("the window owns its overlay host")
    }

    pub(crate) fn show(
        window: &mut Window,
        context: &mut App,
        specification: DialogSpecification,
        view: AnyView,
        focus: &FocusHandle,
    ) {
        Self::get(window, context).update(context, |host, context| {
            host.stack.push(Modal {
                specification,
                view,
                previous: window.focused(context),
                scope: context.focus_handle(),
            });
            window.focus(focus, context);
            context.notify();
        });
    }

    pub(crate) fn close(window: &mut Window, context: &mut App) {
        Self::get(window, context).update(context, |host, context| {
            if let Some(modal) = host.stack.pop() {
                if let Some(previous) = modal.previous {
                    window.focus(&previous, context);
                }
                context.notify();
            }
        });
    }

    pub(crate) fn toast(
        window: &Window,
        context: &mut App,
        tone: Tone,
        title: SharedString,
        detail: Option<SharedString>,
    ) {
        Self::get(window, context).update(context, |host, context| {
            host.sequence += 1;
            let id = host.sequence;
            host.notices.push(Notice {
                id,
                tone,
                title,
                detail,
            });
            context.notify();
            context.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(NOTICE_SECONDS)).await;
                let _ = this.update(cx, |host, context| host.dismiss(id, context));
            })
            .detach();
        });
    }

    fn dismiss(&mut self, id: u64, context: &mut Context<Self>) {
        self.notices.retain(|note| note.id != id);
        context.notify();
    }
}

impl Modal {
    fn panel(&self, index: usize, window: &Window) -> impl IntoElement + use<> {
        let (width, panel) = match self.specification.presentation {
            Presentation::Modal(w) => (w, false),
            Presentation::Panel(w) => (w, true),
        };
        let available = window.viewport_size();
        let height = (f32::from(available.height) - size::PANEL_CHROME_HEIGHT).clamp(1., size::PANEL_HEIGHT);
        let scope = self.scope.clone();
        let body = column()
            .min_h_0()
            .child(self.view.clone())
            .when(panel, |b| b.h(px(height)));
        let dialog = column()
            .id(("modal", index))
            .role(gpui::Role::Dialog)
            .aria_label(self.specification.title.clone())
            .track_focus(&self.scope)
            .w(px(width.min((f32::from(available.width) - DIALOG_WINDOW_MARGIN).max(1.))))
            .max_h((available.height - px(DIALOG_WINDOW_MARGIN)).max(px(1.)))
            .bg(ui().overlay)
            .text_color(ui().text)
            .border_1()
            .border_color(ui().border)
            .rounded(px(radius::DIALOG))
            .shadow_xl()
            .p(px(size::DIALOG_PADDING))
            .gap_4()
            .child(div().type_title().child(self.specification.title.clone()))
            .child(body)
            .when(!panel, gpui::StatefulInteractiveElement::overflow_y_scroll)
            .on_key_down(move |event, window, context| {
                if event.keystroke.key != "tab" {
                    return;
                }
                let previous = window.focused(context);
                let mut first = None;
                loop {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(context);
                    } else {
                        window.focus_next(context);
                    }
                    let current = window.focused(context);
                    if first.as_ref() == Some(&current) {
                        if let Some(focus) = previous {
                            window.focus(&focus, context);
                        }
                        break;
                    }
                    first.get_or_insert(current);
                    if scope.contains_focused(window, context) || window.focused(context) == previous {
                        break;
                    }
                }
                context.stop_propagation();
            });
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(ui().scrim)
            .occlude()
            .child(dialog)
            .on_mouse_down(MouseButton::Left, |_, _, context| context.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, context| context.stop_propagation())
            .on_scroll(|_, _, context| context.stop_propagation())
    }
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let notices = self.notices.iter().rev().take(MAX_SHOWN_NOTICES).map(|note| {
            // An MD3 snackbar: the inverse surface, the tone as a leading icon.
            let (tint, icon) = match note.tone {
                Tone::Info => (ui().accent, IconName::Info),
                Tone::Warning => (ui().warning, IconName::TriangleAlert),
                Tone::Success => (ui().success, IconName::Check),
                Tone::Error => (ui().danger, IconName::CircleAlert),
            };
            let id = note.id;
            row()
                .id(("notice", id as usize))
                .role(gpui::Role::Status)
                .w(px(notice::WIDTH))
                .items_start()
                .px_4()
                .py_3()
                .gap_3()
                .rounded(px(radius::CONTROL))
                .shadow_lg()
                .bg(ui().inverse)
                .occlude()
                .cursor_pointer()
                .child(
                    svg()
                        .path(icon.path())
                        .size(px(size::ICON))
                        .flex_none()
                        .mt(px(notice::ICON_TOP_MARGIN))
                        .text_color(tint),
                )
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .type_section()
                                .text_color(ui().on_inverse)
                                .child(note.title.clone()),
                        )
                        .children(note.detail.clone().map(|s| {
                            div()
                                .type_metadata()
                                .text_color(ui().on_inverse.opacity(notice::DETAIL_OPACITY))
                                .child(s)
                        })),
                )
                .on_click(context.listener(move |this, _, _, context| this.dismiss(id, context)))
        });
        div()
            .relative()
            .size_full()
            .font_family(crate::fonts::UI_FONT)
            .text_color(ui().text)
            .child(self.editor.clone())
            .children(
                self.stack
                    .iter()
                    .enumerate()
                    .map(|(i, m)| m.panel(i, window)),
            )
            .child(
                column()
                    .absolute()
                    .bottom_4()
                    .right_4()
                    .gap_2()
                    .children(notices),
            )
    }
}
