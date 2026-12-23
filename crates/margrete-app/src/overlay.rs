//! Window-local modal stack and timed notifications.

// Rust guideline compliant 2026-10-09

use crate::{
    chrome::{column, row},
    design::{DialogSpec, Presentation, Tone, TypeScale as _, radius, size, ui},
    icons::IconName,
};
use gpui::{
    AnyView, App, Entity, FocusHandle, Global, MouseButton, SharedString, WeakEntity, Window, WindowId, div,
    prelude::*, px, svg,
};
use std::{collections::HashMap, time::Duration};

#[derive(Default)]
struct Windows(HashMap<WindowId, WeakEntity<Host>>);
impl Global for Windows {}

struct Modal {
    view: AnyView,
    spec: DialogSpec,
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
    pub(crate) fn attach(editor: AnyView, window: &Window, cx: &mut App) -> Entity<Self> {
        let id = window.window_handle().window_id();
        cx.new(|cx| {
            let weak = cx.weak_entity();
            cx.default_global::<Windows>().0.insert(id, weak);
            cx.on_release(move |_, cx| {
                cx.default_global::<Windows>().0.remove(&id);
            })
            .detach();
            Self { editor, stack: Vec::new(), notices: Vec::new(), sequence: 0 }
        })
    }

    fn get(window: &Window, cx: &App) -> Entity<Self> {
        cx.global::<Windows>().0[&window.window_handle().window_id()]
            .upgrade()
            .expect("the window owns its overlay host")
    }

    pub(crate) fn show(window: &mut Window, cx: &mut App, spec: DialogSpec, view: AnyView, focus: &FocusHandle) {
        Self::get(window, cx).update(cx, |host, cx| {
            host.stack.push(Modal { spec, view, previous: window.focused(cx), scope: cx.focus_handle() });
            window.focus(focus, cx);
            cx.notify();
        });
    }

    pub(crate) fn close(window: &mut Window, cx: &mut App) {
        Self::get(window, cx).update(cx, |host, cx| {
            if let Some(modal) = host.stack.pop() {
                if let Some(previous) = modal.previous {
                    window.focus(&previous, cx);
                }
                cx.notify();
            }
        });
    }

    pub(crate) fn toast(window: &Window, cx: &mut App, tone: Tone, title: SharedString, detail: Option<SharedString>) {
        Self::get(window, cx).update(cx, |host, cx| {
            host.sequence += 1;
            let id = host.sequence;
            host.notices.push(Notice { id, tone, title, detail });
            cx.notify();
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(6)).await;
                let _ = this.update(cx, |host, cx| host.dismiss(id, cx));
            })
            .detach();
        });
    }

    fn dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
        self.notices.retain(|note| note.id != id);
        cx.notify();
    }
}

impl Modal {
    fn panel(&self, index: usize, window: &Window) -> impl IntoElement + use<> {
        let (width, panel) = match self.spec.presentation {
            Presentation::Modal(w) => (w, false),
            Presentation::Panel(w) => (w, true),
        };
        let available = window.viewport_size();
        let height = (f32::from(available.height) - size::PANEL_CHROME_H).clamp(1., size::PANEL_H);
        let scope = self.scope.clone();
        let body = column().min_h_0().child(self.view.clone()).when(panel, |b| b.h(px(height)));
        let dialog = column()
            .id(("modal", index))
            .role(gpui::Role::Dialog)
            .aria_label(self.spec.title.clone())
            .track_focus(&self.scope)
            .w(px(width.min((f32::from(available.width) - 32.).max(1.))))
            .max_h((available.height - px(32.)).max(px(1.)))
            .bg(ui().overlay)
            .text_color(ui().text)
            .border_1()
            .border_color(ui().border)
            .rounded(px(radius::DIALOG))
            .shadow_xl()
            .p(px(size::DIALOG_PADDING))
            .gap_4()
            .child(div().type_title().child(self.spec.title.clone()))
            .child(body)
            .when(!panel, gpui::StatefulInteractiveElement::overflow_y_scroll)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key != "tab" {
                    return;
                }
                let previous = window.focused(cx);
                let mut first = None;
                loop {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    let current = window.focused(cx);
                    if first.as_ref() == Some(&current) {
                        if let Some(focus) = previous {
                            window.focus(&focus, cx);
                        }
                        break;
                    }
                    first.get_or_insert(current);
                    if scope.contains_focused(window, cx) || window.focused(cx) == previous {
                        break;
                    }
                }
                cx.stop_propagation();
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
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
    }
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notices = self.notices.iter().rev().take(4).map(|note| {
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
                .w(px(344.))
                .items_start()
                .px_4()
                .py_3()
                .gap_3()
                .rounded(px(radius::CONTROL))
                .shadow_lg()
                .bg(ui().inverse)
                .occlude()
                .cursor_pointer()
                .child(svg().path(icon.path()).size(px(size::ICON)).flex_none().mt(px(2.0)).text_color(tint))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(div().type_section().text_color(ui().on_inverse).child(note.title.clone()))
                        .children(
                            note.detail
                                .clone()
                                .map(|s| div().type_meta().text_color(ui().on_inverse.opacity(0.75)).child(s)),
                        ),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.dismiss(id, cx)))
        });
        div()
            .relative()
            .size_full()
            .font_family(crate::fonts::UI_FONT)
            .text_color(ui().text)
            .child(self.editor.clone())
            .children(self.stack.iter().enumerate().map(|(i, m)| m.panel(i, window)))
            .child(column().absolute().bottom_4().right_4().gap_2().children(notices))
    }
}
