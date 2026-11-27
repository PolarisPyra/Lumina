//! Tools > Preference (command 32904): two-tab preferences dialog covering General (dialog 330)
//! and Play (dialog 331, including BGM, Note SE, and Metronome volume sliders).
//!
//! Volume sliders update the audio engine live as they move (`Shell::apply_volumes`), and OK
//! commits all changes into `Shell::settings` (persisted on exit to `Margrete2_<lang>.ini`).

// Rust guideline compliant 2026-10-09

use gpui::{
    AnyElement, App, Bounds, Div, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Stateful,
    WeakEntity, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point,
    prelude::*, px, rgb, size,
};

use super::Shell;
use super::bookmark_dialog::mnemonic;
use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG,
    SUBBAR_BG, SURFACE, SURFACE_BORDER, TRAY_BG, TRAY_BORDER,
};
use super::playback::{VOLUME_RANGE, volume_position};
use super::snap_dialog::{CAPTION, DIALOG_RADIUS, Edit, dialog_frame, edit_line, render_caption};
use crate::i18n;
use crate::settings::Settings;

/// OK button string (542) and Convert options (strings 569..571).
const OK_LABEL: u16 = 542;
const CONVERT_OPTIONS: [u16; 3] = [569, 570, 571];
/// Client dimensions in pixels.
const CLIENT_WIDTH: f32 = 524.0;
const CLIENT_HEIGHT: f32 = 462.0;
const OUTER_PAD: f32 = 10.0;
const TAB_HEIGHT: f32 = 24.0;
const PAGE_INSET: f32 = 12.0;
const BUTTON_ROW_HEIGHT: f32 = 52.0;
const SLIDER_TRACK_WIDTH: f32 = 180.0;
const SLIDER_THUMB_WIDTH: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Play,
    General,
    Umiguri,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VolumeKind {
    Bgm,
    Note,
    Metronome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextField {
    MruFiles,
    Designer,
    Keymap,
}

/// Three-tab Preferences window (General / Play / UMIGURI).
pub(super) struct PreferenceDialog {
    shell: WeakEntity<Shell>,
    tab: Tab,
    original_volumes: (i32, i32, i32),
    draft: Settings,
    mru_edit: Edit,
    designer_edit: Edit,
    keymap_edit: Edit,
    focused_edit: Option<TextField>,
    focus: FocusHandle,
}

impl PreferenceDialog {
    fn new(shell: WeakEntity<Shell>, settings: Settings, tab: Tab, cx: &mut Context<Self>) -> Self {
        let original_volumes = (settings.play_volume_bgm, settings.play_volume_note, settings.play_volume_met);
        let mru_edit = Edit::selected(&settings.mru_files.to_string());
        let designer_edit = Edit::selected(&settings.default_notes_designer);
        let keymap_edit = Edit::selected(&settings.umiguri.keymap);
        Self {
            shell,
            tab,
            original_volumes,
            draft: settings,
            mru_edit,
            designer_edit,
            keymap_edit,
            focused_edit: None,
            focus: cx.focus_handle(),
        }
    }

    fn window_options(parent: Bounds<Pixels>) -> WindowOptions {
        let title = match i18n::language() {
            i18n::Language::English => "Preference",
            i18n::Language::Japanese => "環境設定",
        };
        let size = size(px(CLIENT_WIDTH), px(CAPTION.0 + CLIENT_HEIGHT));
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(title.into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    fn volume(&self, kind: VolumeKind) -> i32 {
        match kind {
            VolumeKind::Bgm => volume_position(self.draft.play_volume_bgm),
            VolumeKind::Note => volume_position(self.draft.play_volume_note),
            VolumeKind::Metronome => volume_position(self.draft.play_volume_met),
        }
    }

    fn set_volume(&mut self, kind: VolumeKind, value: i32, cx: &mut Context<Self>) {
        let clamped = volume_position(value);
        match kind {
            VolumeKind::Bgm => self.draft.play_volume_bgm = clamped,
            VolumeKind::Note => self.draft.play_volume_note = clamped,
            VolumeKind::Metronome => self.draft.play_volume_met = clamped,
        }
        // Preview volume live in the audio engine immediately (and audition Note SE / Metronome).
        let vols = (self.draft.play_volume_bgm, self.draft.play_volume_note, self.draft.play_volume_met);
        self.shell
            .update(cx, |shell, cx| {
                shell.set_volumes_live(vols);
                match kind {
                    VolumeKind::Bgm => {}
                    VolumeKind::Note => shell.preview_tap(),
                    VolumeKind::Metronome => shell.preview_metronome(),
                }
                cx.notify();
            })
            .ok();
    }

    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm {
            if let Ok(mru) = self.mru_edit.text.trim().parse::<i32>() {
                self.draft.mru_files = mru.clamp(1, 16);
            }
            self.draft.default_notes_designer.clone_from(&self.designer_edit.text);
            let km = self.keymap_edit.text.trim();
            if km.chars().count() == umiguri::TOTAL_SENSORS {
                self.draft.umiguri.keymap = km.to_ascii_uppercase();
            }
            let settings = self.draft.clone();
            self.shell
                .update(cx, |shell, cx| {
                    shell.apply_preferences(settings);
                    cx.notify();
                })
                .ok();
        } else {
            let orig = self.original_volumes;
            self.shell
                .update(cx, |shell, cx| {
                    shell.set_volumes_live(orig);
                    cx.notify();
                })
                .ok();
        }
        window.remove_window();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let (key, shift) = (ks.key.as_str(), ks.modifiers.shift);
        match key {
            "escape" => self.finish(false, window, cx),
            "enter" => self.finish(true, window, cx),
            _ if matches!(self.tab, Tab::General | Tab::Umiguri) && self.focused_edit.is_some() => {
                let edit = match self.focused_edit {
                    Some(TextField::MruFiles) => &mut self.mru_edit,
                    Some(TextField::Designer) => &mut self.designer_edit,
                    Some(TextField::Keymap) => &mut self.keymap_edit,
                    None => return,
                };
                if !edit.key(key, shift)
                    && let Some(typed) = ks.key_char.as_deref().filter(|_| !ks.modifiers.control && !ks.modifiers.alt)
                {
                    edit.insert(typed);
                }
            }
            _ => return,
        }
        cx.notify();
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> Div {
        let tab = |which: Tab, label: &'static str| {
            let active = self.tab == which;
            div()
                .id(("pref-tab", which as usize))
                .h(px(TAB_HEIGHT))
                .px(px(12.0))
                .rounded(px(4.0))
                .border_1()
                .flex()
                .items_center()
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(rgb(ACCENT_BG))
                        .border_color(rgb(ACCENT_BORDER))
                        .text_color(rgb(ACCENT_INK))
                        .font_weight(gpui::FontWeight::MEDIUM)
                })
                .when(!active, |d| {
                    d.border_color(rgb(TRAY_BG))
                        .text_color(rgb(INK_MUTED))
                        .hover(|h| h.bg(rgb(HOVER_BG)).text_color(rgb(INK_PRIMARY)))
                })
                .child(label)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.tab = which;
                        this.focused_edit = None;
                        cx.notify();
                    }),
                )
        };
        div().mb(px(6.0)).flex().child(
            div()
                .p(px(2.0))
                .rounded(px(6.0))
                .bg(rgb(TRAY_BG))
                .border_1()
                .border_color(rgb(TRAY_BORDER))
                .flex()
                .items_center()
                .gap(px(2.0))
                .child(tab(Tab::General, i18n::dialog(330, "General")))
                .child(tab(Tab::Play, i18n::dialog(331, "Play")))
                .child(tab(Tab::Umiguri, "UMIGURI")),
        )
    }

    fn render_checkbox(
        id: &'static str,
        checked: bool,
        label: &'static str,
        toggle: fn(&mut Self),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .child(
                div()
                    .w(px(14.0))
                    .h(px(14.0))
                    .rounded(px(4.0))
                    .border_1()
                    .when(checked, |d| d.bg(rgb(ACCENT_BG)).border_color(rgb(ACCENT_BORDER)).text_color(rgb(ACCENT_INK)))
                    .when(!checked, |d| d.bg(rgb(TRAY_BG)).border_color(rgb(SURFACE_BORDER)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.0))
                    .child(if checked { "✓" } else { "" }),
            )
            .child(mnemonic(label))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    toggle(this);
                    cx.notify();
                }),
            )
    }

    fn render_volume_row(&self, kind: VolumeKind, label: &'static str, cx: &mut Context<Self>) -> Div {
        let value = self.volume(kind);
        let travel = SLIDER_TRACK_WIDTH - SLIDER_THUMB_WIDTH;
        #[expect(clippy::cast_precision_loss, reason = "volume is 0..=10")]
        let thumb_left = (value as f32 / VOLUME_RANGE.1 as f32) * travel;
        let fill_w = thumb_left + SLIDER_THUMB_WIDTH * 0.5;
        let step_btn = |id: (&'static str, usize), text: &'static str, delta: i32| {
            div()
                .id(id)
                .w(px(18.0))
                .h(px(18.0))
                .rounded(px(4.0))
                .bg(rgb(PILL_BG))
                .border_1()
                .border_color(rgb(SURFACE_BORDER))
                .text_color(rgb(INK_PRIMARY))
                .hover(|d| d.bg(rgb(HOVER_BG)))
                .active(|d| d.bg(rgb(PRESSED_BG)))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .child(text)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.set_volume(kind, this.volume(kind) + delta, cx);
                        cx.notify();
                    }),
                )
        };
        let track_left_x = OUTER_PAD + PAGE_INSET + 12.0 + 100.0 + 22.0;
        let track = div()
            .id(("pref-vol-track", kind as usize))
            .relative()
            .w(px(SLIDER_TRACK_WIDTH))
            .h(px(18.0))
            .cursor_pointer()
            .flex()
            .items_center()
            .child(div().w_full().h(px(4.0)).rounded_full().bg(rgb(TRAY_BG)).border_1().border_color(rgb(TRAY_BORDER)))
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(7.0))
                    .w(px(fill_w))
                    .h(px(4.0))
                    .rounded_full()
                    .bg(rgb(ACCENT_BORDER)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(thumb_left))
                    .top(px(2.0))
                    .w(px(SLIDER_THUMB_WIDTH))
                    .h(px(14.0))
                    .rounded(px(4.0))
                    .bg(rgb(ACCENT_INK))
                    .border_1()
                    .border_color(rgb(ACCENT_BORDER)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let local_x = (f32::from(event.position.x) - track_left_x).clamp(0.0, SLIDER_TRACK_WIDTH);
                    #[expect(clippy::cast_precision_loss, reason = "volume range 0..=10")]
                    let next = ((local_x / SLIDER_TRACK_WIDTH) * VOLUME_RANGE.1 as f32).round() as i32;
                    this.set_volume(kind, next, cx);
                    cx.notify();
                }),
            );
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(div().w(px(96.0)).text_color(rgb(INK_PRIMARY)).child(mnemonic(label)))
            .child(step_btn(("pref-vol-dec", kind as usize), "-", -1))
            .child(track)
            .child(step_btn(("pref-vol-inc", kind as usize), "+", 1))
            .child(div().w(px(28.0)).flex().justify_end().text_color(rgb(INK_MUTED)).child(format!("{value}")))
    }

    fn render_play_tab(&self, cx: &mut Context<Self>) -> Div {
        let volume_group = div()
            .w_full()
            .rounded(px(6.0))
            .bg(rgb(CHROME_BG))
            .border_1()
            .border_color(rgb(CHROME_BORDER))
            .p(px(10.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).text_color(rgb(INK_PRIMARY)).child(i18n::dialog(331, "Volume")))
            .child(self.render_volume_row(VolumeKind::Bgm, i18n::dialog(331, "&BGM:"), cx))
            .child(self.render_volume_row(VolumeKind::Note, i18n::dialog(331, "&Note SE:"), cx))
            .child(self.render_volume_row(VolumeKind::Metronome, i18n::dialog(331, "&Metronome:"), cx));
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(volume_group)
            .child(Self::render_checkbox(
                "pref-hiperf",
                self.draft.play_high_performance,
                i18n::dialog(331, "&Prioritize SE playback over rendering"),
                |this| this.draft.play_high_performance = !this.draft.play_high_performance,
                cx,
            ))
            .child(
                div()
                    .pl(px(22.0))
                    .text_size(px(11.0))
                    .text_color(rgb(INK_MUTED))
                    .child(i18n::dialog(331, "When it's enabled, refresh rate will be 30 times per sec during playing.")),
            )
            .child(Self::render_checkbox(
                "pref-hires",
                self.draft.play_high_res_timer,
                i18n::dialog(331, "Try using &high precision timer [Require restart]"),
                |this| this.draft.play_high_res_timer = !this.draft.play_high_res_timer,
                cx,
            ))
    }

    fn render_edit_box(
        &self,
        id: &'static str,
        field: TextField,
        edit: &Edit,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let focused = self.focused_edit == Some(field);
        div()
            .id(id)
            .w(px(width))
            .h(px(22.0))
            .rounded(px(5.0))
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(if focused { ACCENT_BORDER } else { SURFACE_BORDER }))
            .px(px(6.0))
            .cursor_text()
            .flex()
            .items_center()
            .overflow_hidden()
            .child(edit_line(edit, focused, 13.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.focused_edit = Some(field);
                    cx.notify();
                }),
            )
    }

    fn render_general_tab(&self, cx: &mut Context<Self>) -> Div {
        let convert_idx = usize::try_from(self.draft.convert_next_chart).unwrap_or(0).min(2);
        let convert_btn = div()
            .id("pref-convert")
            .w(px(160.0))
            .h(px(22.0))
            .rounded(px(5.0))
            .bg(rgb(PILL_BG))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .text_color(rgb(INK_PRIMARY))
            .hover(|d| d.bg(rgb(HOVER_BG)))
            .active(|d| d.bg(rgb(PRESSED_BG)))
            .cursor_pointer()
            .px(px(7.0))
            .flex()
            .items_center()
            .child(i18n::string(CONVERT_OPTIONS[convert_idx]))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.draft.convert_next_chart = (this.draft.convert_next_chart + 1).rem_euclid(3);
                    cx.notify();
                }),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(mnemonic(i18n::dialog(330, "Show the number of &recent files:")))
                    .child(self.render_edit_box("pref-mru", TextField::MruFiles, &self.mru_edit, 64.0, cx)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(mnemonic(i18n::dialog(330, "&Convert to UMIGURI NEXT format:")))
                    .child(convert_btn),
            )
            .child(Self::render_checkbox(
                "pref-pretty",
                self.draft.pretty_ugc,
                i18n::dialog(330, "&Export human readable chart"),
                |this| this.draft.pretty_ugc = !this.draft.pretty_ugc,
                cx,
            ))
            .child(Self::render_checkbox(
                "pref-aa",
                self.draft.enable_antialias,
                i18n::dialog(330, "High quality rendering using &antialiasing [Require restart]"),
                |this| this.draft.enable_antialias = !this.draft.enable_antialias,
                cx,
            ))
            .child(Self::render_checkbox(
                "pref-ghost",
                self.draft.ghost_note,
                i18n::dialog(330, "Show a &ghost object where you will put notes"),
                |this| this.draft.ghost_note = !this.draft.ghost_note,
                cx,
            ))
            .child(Self::render_checkbox(
                "pref-fixed",
                self.draft.force_fixed_judgment,
                i18n::dialog(330, "&Force fixed judgement system"),
                |this| this.draft.force_fixed_judgment = !this.draft.force_fixed_judgment,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(mnemonic(i18n::dialog(330, "&Default chart designer name:")))
                    .child(self.render_edit_box("pref-designer", TextField::Designer, &self.designer_edit, 180.0, cx)),
            )
    }

    #[expect(clippy::too_many_lines, reason = "GPUI settings tab exposing all UMIGURI gameplay and audio options")]
    fn render_umiguri_tab(&self, cx: &mut Context<Self>) -> Div {
        let u = &self.draft.umiguri;
        let step_row = |id: &'static str,
                        label: &'static str,
                        value: String,
                        dec: fn(&mut umiguri::UmiguriSettings),
                        inc: fn(&mut umiguri::UmiguriSettings),
                        cx: &mut Context<Self>| {
            let btn = |suffix: usize, text: &'static str, action: fn(&mut umiguri::UmiguriSettings)| {
                div()
                    .id((id, suffix))
                    .w(px(18.0))
                    .h(px(18.0))
                    .rounded(px(4.0))
                    .bg(rgb(PILL_BG))
                    .border_1()
                    .border_color(rgb(SURFACE_BORDER))
                    .text_color(rgb(INK_PRIMARY))
                    .hover(|d| d.bg(rgb(HOVER_BG)))
                    .active(|d| d.bg(rgb(PRESSED_BG)))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(text)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            action(&mut this.draft.umiguri);
                            cx.notify();
                        }),
                    )
            };
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .child(div().text_size(px(11.5)).text_color(rgb(INK_MUTED)).child(label))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(btn(0, "-", dec))
                        .child(div().w(px(64.0)).flex().justify_center().text_size(px(11.5)).child(value))
                        .child(btn(1, "+", inc)),
                )
        };

        let cycle_row = |id: &'static str,
                         label: &'static str,
                         value: &'static str,
                         next: fn(&mut umiguri::UmiguriSettings),
                         cx: &mut Context<Self>| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .child(div().text_size(px(11.5)).text_color(rgb(INK_MUTED)).child(label))
                .child(
                    div()
                        .id(id)
                        .w(px(108.0))
                        .h(px(19.0))
                        .rounded(px(5.0))
                        .bg(rgb(PILL_BG))
                        .border_1()
                        .border_color(rgb(SURFACE_BORDER))
                        .text_color(rgb(INK_PRIMARY))
                        .hover(|d| d.bg(rgb(HOVER_BG)))
                        .active(|d| d.bg(rgb(PRESSED_BG)))
                        .cursor_pointer()
                        .px(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(11.0))
                        .child(value)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                next(&mut this.draft.umiguri);
                                cx.notify();
                            }),
                        ),
                )
        };

        let fmt_timing = |v: i16| format!("{:+.1}f", f32::from(v) / 100.0);

        let left_col = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).text_color(rgb(INK_PRIMARY)).child("Gameplay & Timing"))
            .child(step_row(
                "umi-pref-spd",
                "Note Speed:",
                u.scroll_speed_label(),
                |s| s.step_scroll_speed(-1),
                |s| s.step_scroll_speed(1),
                cx,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(Self::render_checkbox("umi-pref-mir", u.mirror, "Mirror", |this| this.draft.umiguri.mirror = !this.draft.umiguri.mirror, cx))
                    .child(Self::render_checkbox("umi-pref-auto", u.auto_play, "Auto-Play", |this| this.draft.umiguri.auto_play = !this.draft.umiguri.auto_play, cx)),
            )
            .child(step_row(
                "umi-pref-ta",
                "Timing A (Visual):",
                fmt_timing(u.jdg_timing_a),
                |s| s.jdg_timing_a = (s.jdg_timing_a - 10).max(-200),
                |s| s.jdg_timing_a = (s.jdg_timing_a + 10).min(200),
                cx,
            ))
            .child(step_row(
                "umi-pref-tb",
                "Timing B (Judge):",
                fmt_timing(u.jdg_timing_b),
                |s| s.jdg_timing_b = (s.jdg_timing_b - 10).max(-200),
                |s| s.jdg_timing_b = (s.jdg_timing_b + 10).min(200),
                cx,
            ))
            .child(step_row(
                "umi-pref-tair",
                "Timing Air:",
                fmt_timing(u.jdg_timing_air),
                |s| s.jdg_timing_air = (s.jdg_timing_air - 10).max(-200),
                |s| s.jdg_timing_air = (s.jdg_timing_air + 10).min(200),
                cx,
            ))
            .child(div().pt(px(4.0)).font_weight(gpui::FontWeight::SEMIBOLD).text_color(rgb(INK_PRIMARY)).child("Field & Display"))
            .child(step_row(
                "umi-pref-wall",
                "Field Wall:",
                format!("{}", u.field_wall),
                |s| s.field_wall = s.field_wall.saturating_sub(1),
                |s| s.field_wall = (s.field_wall + 1).min(16),
                cx,
            ))
            .child(step_row(
                "umi-pref-bright",
                "Field Brightness:",
                format!("{}", u.field_color),
                |s| s.field_color = s.field_color.saturating_sub(1),
                |s| s.field_color = (s.field_color + 1).min(5),
                cx,
            ))
            .child(cycle_row("umi-pref-lines", "Guide Lines:", u.field_lines.label(), |s| s.field_lines = s.field_lines.next(), cx))
            .child(cycle_row("umi-pref-info", "Field Info:", u.field_info.label(), |s| s.field_info = s.field_info.next(), cx));

        let right_col = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).text_color(rgb(INK_PRIMARY)).child("Judge Display"))
            .child(cycle_row("umi-pref-jpos", "Judge Pos:", u.judge_pos.label(), |s| s.judge_pos = s.judge_pos.next(), cx))
            .child(cycle_row("umi-pref-jc", "JC Detail:", u.judge_jc_details.label(), |s| s.judge_jc_details = s.judge_jc_details.next(), cx))
            .child(cycle_row("umi-pref-j", "J Detail:", u.judge_j_details.label(), |s| s.judge_j_details = s.judge_j_details.next(), cx))
            .child(cycle_row("umi-pref-a", "A Detail:", u.judge_a_details.label(), |s| s.judge_a_details = s.judge_a_details.next(), cx))
            .child(cycle_row("umi-pref-jse", "Judge Alert SE:", u.judge_se_cond.label(), |s| s.judge_se_cond = s.judge_se_cond.next(), cx))
            .child(div().pt(px(4.0)).font_weight(gpui::FontWeight::SEMIBOLD).text_color(rgb(INK_PRIMARY)).child("SE Volumes (0..10)"))
            .child(step_row("umi-vol-guide", "Guide SE:", format!("{}", u.vol_guide), |s| s.vol_guide = s.vol_guide.saturating_sub(1), |s| s.vol_guide = (s.vol_guide + 1).min(10), cx))
            .child(step_row("umi-vol-tap", "Tap SE:", format!("{}", u.vol_tap), |s| s.vol_tap = s.vol_tap.saturating_sub(1), |s| s.vol_tap = (s.vol_tap + 1).min(10), cx))
            .child(step_row("umi-vol-extap", "ExTap SE:", format!("{}", u.vol_extap), |s| s.vol_extap = s.vol_extap.saturating_sub(1), |s| s.vol_extap = (s.vol_extap + 1).min(10), cx))
            .child(step_row("umi-vol-slide", "Slide SE:", format!("{}", u.vol_slide), |s| s.vol_slide = s.vol_slide.saturating_sub(1), |s| s.vol_slide = (s.vol_slide + 1).min(10), cx))
            .child(step_row("umi-vol-air", "Air SE:", format!("{}", u.vol_air), |s| s.vol_air = s.vol_air.saturating_sub(1), |s| s.vol_air = (s.vol_air + 1).min(10), cx))
            .child(step_row("umi-vol-flick", "Flick SE:", format!("{}", u.vol_flick), |s| s.vol_flick = s.vol_flick.saturating_sub(1), |s| s.vol_flick = (s.vol_flick + 1).min(10), cx));

        let reset_km = div()
            .id("umi-pref-km-reset")
            .h(px(22.0))
            .px(px(8.0))
            .rounded(px(5.0))
            .bg(rgb(PILL_BG))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .text_color(rgb(INK_PRIMARY))
            .hover(|d| d.bg(rgb(HOVER_BG)))
            .active(|d| d.bg(rgb(PRESSED_BG)))
            .cursor_pointer()
            .flex()
            .items_center()
            .child("Reset")
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.keymap_edit = Edit::selected(umiguri::DEFAULT_KEYMAP);
                    umiguri::DEFAULT_KEYMAP.clone_into(&mut this.draft.umiguri.keymap);
                    cx.notify();
                }),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(div().flex().flex_row().gap(px(14.0)).child(left_col).child(right_col))
            .child(
                div()
                    .pt(px(6.0))
                    .border_t_1()
                    .border_color(rgb(CHROME_BORDER))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(div().text_size(px(11.0)).text_color(rgb(INK_MUTED)).child("38-Key Keymap:"))
                    .child(self.render_edit_box("umi-pref-km", TextField::Keymap, &self.keymap_edit, 306.0, cx))
                    .child(reset_km),
            )
    }

    fn render_buttons(cx: &mut Context<Self>) -> Div {
        let btn = |id: &'static str, label: &'static str, confirm: bool| {
            div()
                .id(id)
                .min_w(px(86.0))
                .h(px(30.0))
                .px(px(14.0))
                .rounded(px(6.0))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::MEDIUM)
                .bg(rgb(PILL_BG))
                .border_color(rgb(SURFACE_BORDER))
                .text_color(rgb(INK_PRIMARY))
                .hover(|h| h.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
                .active(|d| d.bg(rgb(PRESSED_BG)))
                .child(label)
                .on_click(cx.listener(move |this, _, window, cx| this.finish(confirm, window, cx)))
        };
        div()
            .h(px(BUTTON_ROW_HEIGHT))
            .w_full()
            .px(px(16.0))
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.0))
            .child(btn("pref-ok", i18n::string(OK_LABEL), true))
            .child(btn("pref-cancel", i18n::dialog(329, "Cancel"), false))
    }
}

impl Focusable for PreferenceDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PreferenceDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content: AnyElement = match self.tab {
            Tab::Play => self.render_play_tab(cx).into_any_element(),
            Tab::General => self.render_general_tab(cx).into_any_element(),
            Tab::Umiguri => self.render_umiguri_tab(cx).into_any_element(),
        };
        let page = div()
            .w_full()
            .flex_1()
            .rounded(px(8.0))
            .bg(rgb(SUBBAR_BG))
            .border_1()
            .border_color(rgb(CHROME_BORDER))
            .p(px(PAGE_INSET))
            .child(content);
        let title = match i18n::language() {
            i18n::Language::English => "Preference",
            i18n::Language::Japanese => "環境設定",
        };
        let body = div()
            .w_full()
            .flex_1()
            .px(px(OUTER_PAD))
            .py(px(OUTER_PAD))
            .flex()
            .flex_col()
            .child(self.render_tabs(cx))
            .child(page);
        let client = div()
            .w(px(CLIENT_WIDTH))
            .h(px(CLIENT_HEIGHT))
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .flex()
            .flex_col()
            .child(body)
            .child(Self::render_buttons(cx));
        div()
            .id("preference-dialog")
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
            .child(render_caption(title, |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .child(dialog_frame())
    }
}

impl Shell {
    /// Tools > Preference (32904): opens the General / Play / UMIGURI preferences dialog centered on `window`.
    pub(super) fn open_preference_dialog(&mut self, play_tab: bool, window: &Window, cx: &mut Context<Self>) {
        self.open_preference_tab(if play_tab { Tab::Play } else { Tab::General }, window, cx);
    }

    /// Opens the Preferences dialog directly on the UMIGURI in-game settings tab.
    pub(super) fn open_umiguri_preferences(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.open_preference_tab(Tab::Umiguri, window, cx);
    }

    fn open_preference_tab(&mut self, tab: Tab, window: &Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let settings = self.settings.clone();
        let shell = cx.entity().downgrade();
        let opened = cx.open_window(PreferenceDialog::window_options(window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| PreferenceDialog::new(shell, settings, tab, cx));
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

    /// Updates all three volume channels live (for Preferences preview or revert).
    pub(super) fn set_volumes_live(&mut self, (bgm, note, met): (i32, i32, i32)) {
        self.settings.play_volume_bgm = volume_position(bgm);
        self.settings.play_volume_note = volume_position(note);
        self.settings.play_volume_met = volume_position(met);
        self.apply_volumes();
    }

    /// Commits edited preferences and updates live playback volumes.
    pub(super) fn apply_preferences(&mut self, settings: Settings) {
        self.settings = settings;
        self.apply_volumes();
    }
}
