//! `Tools > BPM Analyze` in-window modal dialog (`33004`), powered by `margrete_audio::bpm`
//! (`open-bpm`).
//!
//! Rendered inside the main window as an occluded modal overlay (matching [`super::prompt`]) so
//! it opens instantaneously without creating a second GPU swapchain or stuttering under Wayland.
//! Decodes the chart's BGM once on a background thread and caches the mono PCM so changing the
//! Min/Max BPM range or picking a preset re-analyzes without re-decoding.

// Rust guideline compliant 2026-10-09

use std::path::PathBuf;

use gpui::{
    App, BoxShadow, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, MouseMoveEvent, PromptLevel, ScrollWheelEvent,
    WeakEntity, Window, div, hsla, point, prelude::*, px, rgb, rgba,
};
use margrete_audio::bpm::{self, BpmAnalysis, BpmOptions, DecodedAudio};
use margrete_edit::events;
use margrete_model::Tick;

use super::Shell;
use super::menubar::{
    ACCENT_BG, ACCENT_BORDER, ACCENT_INK, CHROME_BG, CHROME_BORDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG,
    SURFACE, SURFACE_BORDER, TRAY_BG, TRAY_BORDER, runs,
};
use super::playback::resolve_music_path;
use super::snap_dialog::{CLOSE_ACTIVE, CLOSE_HOVER, DIALOG_INNER_RADIUS, DIALOG_RADIUS, Edit, edit_line};

/// Modal panel width in pixels.
const PANEL_WIDTH: f32 = 424.0;
/// Dimmed backdrop color behind the modal panel.
const BACKDROP: u32 = 0x0000_00a8;
/// Allowed bounds for user-entered Min/Max BPM search range.
const RANGE_BOUNDS: (f64, f64) = (20.0, 600.0);
/// Default BPM search range: `120–239` satisfies `max < 2 * min`, preventing half-time octave
/// folding across typical CHUNITHM tempos.
const DEFAULT_RANGE: BpmOptions = BpmOptions { min_bpm: 120.0, max_bpm: 239.0 };
/// Quick BPM search range presets `(label, min_bpm, max_bpm)`.
/// The first three satisfy `max < 2 * min` (octave-free); the fourth is a wide fallback.
const RANGE_PRESETS: [(&str, f64, f64); 4] =
    [("80–159", 80.0, 159.0), ("120–239", 120.0, 239.0), ("160–319", 160.0, 319.0), ("60–240", 60.0, 240.0)];
/// Inline validation error color.
const ERROR_TEXT: u32 = 0xfc_a5a5;
/// Runs of the 10x10 close cross.
const CLOSE_CROSS: [(u8, u8, u8); 16] = [
    (0, 0, 2),
    (8, 0, 2),
    (0, 1, 3),
    (7, 1, 3),
    (1, 2, 3),
    (6, 2, 3),
    (2, 3, 6),
    (3, 4, 4),
    (3, 5, 4),
    (2, 6, 6),
    (1, 7, 3),
    (6, 7, 3),
    (0, 8, 3),
    (7, 8, 3),
    (0, 9, 2),
    (8, 9, 2),
];
/// Runs of the check mark.
const CHECK_MARK: [(u8, u8, u8); 8] = [(9, 4, 1), (8, 5, 2), (3, 6, 1), (7, 6, 2), (3, 7, 2), (6, 7, 2), (4, 8, 3), (5, 9, 1)];

#[derive(Debug)]
enum State {
    Analyzing,
    Failed,
    Ready { analysis: BpmAnalysis, bpm: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveField {
    None,
    MinBpm,
    MaxBpm,
}

/// In-window modal dialog for `Tools > BPM Analyze`.
#[derive(Debug)]
pub(super) struct BpmDialog {
    shell: WeakEntity<Shell>,
    file_name: String,
    audio: Option<DecodedAudio>,
    state: State,
    min_edit: Edit,
    max_edit: Edit,
    active_field: ActiveField,
    range_error: Option<&'static str>,
    generation: u64,
    apply_offset: bool,
    focus: FocusHandle,
}

impl BpmDialog {
    fn start_initial_analysis(path: PathBuf, options: BpmOptions, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let decoded = cx
                .background_executor()
                .spawn(async move {
                    let audio = bpm::decode_file(&path)?;
                    let analysis = audio.analyze(options);
                    Some((audio, analysis))
                })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != 0 {
                    return;
                }
                match decoded {
                    Some((audio, analysis)) if analysis.bpm.is_finite() && analysis.bpm > 0.0 => {
                        this.audio = Some(audio);
                        this.state = State::Ready { analysis, bpm: analysis.bpm };
                    }
                    Some((audio, _)) => {
                        this.audio = Some(audio);
                        this.state = State::Failed;
                    }
                    None => this.state = State::Failed,
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn parse_range(&self) -> Result<BpmOptions, &'static str> {
        let min_bpm: f64 = self.min_edit.text.trim().parse().ok().ok_or("Enter valid Min and Max BPM.")?;
        let max_bpm: f64 = self.max_edit.text.trim().parse().ok().ok_or("Enter valid Min and Max BPM.")?;
        if !min_bpm.is_finite()
            || !max_bpm.is_finite()
            || min_bpm < RANGE_BOUNDS.0
            || max_bpm > RANGE_BOUNDS.1
            || min_bpm >= max_bpm
        {
            return Err("Range must satisfy 20 ≤ Min < Max ≤ 600.");
        }
        Ok(BpmOptions { min_bpm, max_bpm })
    }

    fn reanalyze(&mut self, cx: &mut Context<Self>) {
        let options = match self.parse_range() {
            Ok(options) => {
                self.range_error = None;
                options
            }
            Err(message) => {
                self.range_error = Some(message);
                cx.notify();
                return;
            }
        };
        let Some(audio) = self.audio.clone() else { return };
        self.generation += 1;
        let generation = self.generation;
        self.state = State::Analyzing;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let analysis = cx.background_executor().spawn(async move { audio.analyze(options) }).await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                this.state = if analysis.bpm.is_finite() && analysis.bpm > 0.0 {
                    State::Ready { analysis, bpm: analysis.bpm }
                } else {
                    State::Failed
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn apply_preset(&mut self, min_bpm: f64, max_bpm: f64, cx: &mut Context<Self>) {
        self.min_edit = Edit::selected(&format!("{min_bpm:.0}"));
        self.max_edit = Edit::selected(&format!("{max_bpm:.0}"));
        self.active_field = ActiveField::None;
        self.range_error = None;
        self.reanalyze(cx);
    }

    fn apply(&self, window: &mut Window, cx: &mut Context<Self>) {
        let State::Ready { analysis, bpm } = self.state else { return };
        let apply_offset = self.apply_offset;
        let offset = -analysis.grid_offset;
        self.shell
            .update(cx, |shell, cx| {
                super::record(&mut shell.history, &mut shell.chart, &mut shell.links, |chart| {
                    chart.meta.main_bpm = bpm;
                    events::set_bpm(chart, Tick(0), bpm);
                    if apply_offset && offset.is_finite() {
                        chart.meta.bgm_offset = (offset * 1000.0).round() / 1000.0;
                    }
                });
                shell.bpm_dialog = None;
                window.focus(&shell.focus);
                cx.notify();
            })
            .ok();
    }

    fn close(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.shell
            .update(cx, |shell, cx| {
                shell.bpm_dialog = None;
                window.focus(&shell.focus);
                cx.notify();
            })
            .ok();
    }

    fn active_edit_mut(&mut self) -> Option<&mut Edit> {
        match self.active_field {
            ActiveField::None => None,
            ActiveField::MinBpm => Some(&mut self.min_edit),
            ActiveField::MaxBpm => Some(&mut self.max_edit),
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let (key, shift) = (keystroke.key.as_str(), keystroke.modifiers.shift);
        cx.stop_propagation();
        match key {
            "escape" => self.close(window, cx),
            "tab" => {
                self.active_field = match (self.active_field, shift) {
                    (ActiveField::None, false) | (ActiveField::MaxBpm, true) => ActiveField::MinBpm,
                    (ActiveField::MinBpm, false) | (ActiveField::None, true) => ActiveField::MaxBpm,
                    (ActiveField::MaxBpm, false) | (ActiveField::MinBpm, true) => ActiveField::None,
                };
                if let Some(edit) = self.active_edit_mut() {
                    *edit = Edit::selected(&edit.text);
                }
                cx.notify();
            }
            "enter" => {
                if self.active_field == ActiveField::None {
                    self.apply(window, cx);
                } else {
                    self.active_field = ActiveField::None;
                    self.reanalyze(cx);
                }
            }
            _ => {
                if let Some(edit) = self.active_edit_mut() {
                    if edit.key(key, shift) {
                        self.range_error = None;
                        cx.notify();
                    } else if let Some(typed) =
                        keystroke.key_char.as_deref().filter(|_| !keystroke.modifiers.control && !keystroke.modifiers.alt)
                    {
                        let filtered: String = typed.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
                        if !filtered.is_empty() {
                            edit.insert(&filtered);
                            self.range_error = None;
                            cx.notify();
                        }
                    }
                }
            }
        }
    }

    fn adjust_bpm(&mut self, f: impl FnOnce(f64, &BpmAnalysis) -> f64, cx: &mut Context<Self>) {
        if let State::Ready { analysis, bpm } = &mut self.state {
            let next = f(*bpm, analysis);
            if next.is_finite() && (1.0..=9999.0).contains(&next) {
                *bpm = (next * 100.0).round() / 100.0;
                cx.notify();
            }
        }
    }

    fn small_btn(id: &'static str, label: &'static str, selected: bool) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .h(px(24.0))
            .px(px(8.0))
            .rounded(px(5.0))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(if selected { ACCENT_BG } else { PILL_BG }))
            .border_1()
            .border_color(rgb(if selected { ACCENT_BORDER } else { SURFACE_BORDER }))
            .text_size(px(11.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(INK_PRIMARY))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|s| s.bg(rgb(PRESSED_BG)))
            .child(label)
    }

    fn render_range_input(&self, id: &'static str, field: ActiveField, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let edit = match field {
            ActiveField::MinBpm => &self.min_edit,
            _ => &self.max_edit,
        };
        let focused = self.active_field == field;
        div()
            .id(id)
            .w(px(56.0))
            .h(px(24.0))
            .px(px(6.0))
            .rounded(px(5.0))
            .flex()
            .items_center()
            .bg(rgb(TRAY_BG))
            .border_1()
            .border_color(rgb(if focused { ACCENT_BORDER } else { SURFACE_BORDER }))
            .text_size(px(12.0))
            .text_color(rgb(INK_PRIMARY))
            .cursor_text()
            .child(edit_line(edit, focused, 14.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.active_field = field;
                    if let Some(edit) = this.active_edit_mut() {
                        *edit = Edit::selected(&edit.text);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    fn render_range_controls(&self, cx: &mut Context<Self>) -> gpui::Div {
        let can_reanalyze = self.audio.is_some();
        let current_range = self.parse_range().ok();
        let presets: Vec<_> = RANGE_PRESETS
            .into_iter()
            .enumerate()
            .map(|(i, (label, min_bpm, max_bpm))| {
                let id = match i {
                    0 => "bpm-preset-0",
                    1 => "bpm-preset-1",
                    2 => "bpm-preset-2",
                    _ => "bpm-preset-3",
                };
                let selected =
                    current_range.is_some_and(|r| (r.min_bpm - min_bpm).abs() < 0.01 && (r.max_bpm - max_bpm).abs() < 0.01);
                Self::small_btn(id, label, selected).flex_1().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.apply_preset(min_bpm, max_bpm, cx);
                    }),
                )
            })
            .collect();

        div()
            .w_full()
            .px(px(18.0))
            .pt(px(12.0))
            .pb(px(12.0))
            .border_b_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .flex_col()
            .gap(px(9.0))
            .child(div().text_size(px(12.0)).text_color(rgb(INK_MUTED)).child(self.file_name.clone()))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().w(px(50.0)).text_size(px(11.5)).text_color(rgb(INK_MUTED)).child("Range:"))
                            .child(self.render_range_input("bpm-min-input", ActiveField::MinBpm, cx))
                            .child(div().text_size(px(11.5)).text_color(rgb(INK_MUTED)).child("–"))
                            .child(self.render_range_input("bpm-max-input", ActiveField::MaxBpm, cx))
                            .child(div().text_size(px(11.5)).text_color(rgb(INK_MUTED)).child("BPM")),
                    )
                    .children(can_reanalyze.then(|| {
                        Self::small_btn("bpm-reanalyze", "Analyze", false).px(px(12.0)).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.active_field = ActiveField::None;
                                this.reanalyze(cx);
                            }),
                        )
                    })),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(div().w(px(50.0)).text_size(px(11.5)).text_color(rgb(INK_MUTED)).child("Presets:"))
                    .child(div().flex_1().flex().flex_row().gap(px(6.0)).children(presets)),
            )
            .children(self.range_error.map(|msg| div().text_size(px(11.5)).text_color(rgb(ERROR_TEXT)).child(msg)))
    }

    fn render_ready(&self, analysis: BpmAnalysis, bpm: f64, cx: &mut Context<Self>) -> gpui::Div {
        let mark = self.apply_offset.then(|| runs(&CHECK_MARK, rgb(ACCENT_INK)));
        let offset_check = div()
            .id("bpm-offset-check")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.active_field = ActiveField::None;
                    this.apply_offset = !this.apply_offset;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .relative()
                    .size(px(14.0))
                    .rounded(px(4.0))
                    .bg(rgb(if self.apply_offset { ACCENT_BG } else { TRAY_BG }))
                    .border_1()
                    .border_color(rgb(if self.apply_offset { ACCENT_BORDER } else { SURFACE_BORDER }))
                    .children(mark.into_iter().flatten()),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(INK_PRIMARY))
                    .child(format!("Also set Music Offset ({:.3} s)", -analysis.grid_offset)),
            );

        let adjust_btn = |id: &'static str, label: &'static str, wide: bool, f: fn(f64, &BpmAnalysis) -> f64, cx: &mut Context<Self>| {
            let btn = Self::small_btn(id, label, false);
            let btn = if wide { btn.px(px(10.0)) } else { btn.min_w(px(38.0)) };
            btn.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.adjust_bpm(f, cx);
                }),
            )
        };

        div()
            .w_full()
            .px(px(18.0))
            .py(px(14.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .w_full()
                    .px(px(14.0))
                    .py(px(11.0))
                    .rounded(px(8.0))
                    .bg(rgb(TRAY_BG))
                    .border_1()
                    .border_color(rgb(TRAY_BORDER))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(23.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(ACCENT_INK))
                            .child(format!("{bpm:.2} BPM")),
                    )
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded(px(5.0))
                            .bg(rgb(PILL_BG))
                            .border_1()
                            .border_color(rgb(CHROME_BORDER))
                            .text_size(px(11.5))
                            .text_color(rgb(INK_MUTED))
                            .child(format!("Confidence: {:.0}%", analysis.confidence * 100.0)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(6.0))
                    .child(adjust_btn("bpm-half", "÷2", false, |b, _| b * 0.5, cx))
                    .child(adjust_btn("bpm-double", "×2", false, |b, _| b * 2.0, cx))
                    .child(adjust_btn("bpm-round", "Round", true, |b, _| b.round(), cx))
                    .child(adjust_btn("bpm-reset", "Reset", true, |_, a| a.bpm, cx)),
            )
            .child(offset_check)
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> gpui::Div {
        let ready = matches!(self.state, State::Ready { .. });
        div()
            .w_full()
            .px(px(16.0))
            .py(px(12.0))
            .rounded_b(px(DIALOG_INNER_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_t_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .flex_row()
            .justify_end()
            .gap(px(8.0))
            .children(ready.then(|| {
                div()
                    .id("bpm-apply")
                    .min_w(px(86.0))
                    .h(px(30.0))
                    .px(px(14.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(PILL_BG))
                    .border_1()
                    .border_color(rgb(SURFACE_BORDER))
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(INK_PRIMARY))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
                    .active(|s| s.bg(rgb(PRESSED_BG)))
                    .child("Apply")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.apply(window, cx);
                        }),
                    )
            }))
            .child(
                div()
                    .id("bpm-cancel")
                    .min_w(px(86.0))
                    .h(px(30.0))
                    .px(px(14.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(PILL_BG))
                    .border_1()
                    .border_color(rgb(SURFACE_BORDER))
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(INK_PRIMARY))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
                    .active(|s| s.bg(rgb(PRESSED_BG)))
                    .child("Close")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.close(window, cx);
                        }),
                    ),
            )
    }
    fn render_header(cx: &mut Context<Self>) -> gpui::Div {
        div()
            .w_full()
            .h(px(34.0))
            .pl(px(14.0))
            .rounded_t(px(DIALOG_INNER_RADIUS))
            .bg(rgb(CHROME_BG))
            .border_b_1()
            .border_color(rgb(CHROME_BORDER))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .text_size(px(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(INK_PRIMARY))
            .child("BPM Analyze (open-bpm)")
            .child(
                div()
                    .id("bpm-close")
                    .w(px(36.0))
                    .h_full()
                    .rounded_tr(px(DIALOG_INNER_RADIUS))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(CLOSE_HOVER)))
                    .active(|s| s.bg(rgb(CLOSE_ACTIVE)))
                    .child(div().relative().size(px(10.0)).children(runs(&CLOSE_CROSS, rgb(INK_PRIMARY))))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.close(window, cx);
                        }),
                    ),
            )
    }
}

impl Focusable for BpmDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for BpmDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.state {
            State::Analyzing => div()
                .min_h(px(96.0))
                .px(px(18.0))
                .py(px(12.0))
                .flex()
                .flex_col()
                .justify_center()
                .child(div().text_size(px(13.5)).text_color(rgb(INK_PRIMARY)).child("Analyzing BPM...")),
            State::Failed => div().min_h(px(96.0)).px(px(18.0)).py(px(12.0)).flex().flex_col().justify_center().child(
                div().text_size(px(13.0)).text_color(rgb(ERROR_TEXT)).child(if self.audio.is_some() {
                    "Could not detect BPM in this range."
                } else {
                    "Could not decode the music file."
                }),
            ),
            State::Ready { analysis, bpm } => self.render_ready(analysis, bpm, cx),
        };

        let panel = div()
            .w(px(PANEL_WIDTH))
            .rounded(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .shadow(vec![
                BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.65),
                    offset: point(px(0.0), px(18.0)),
                    blur_radius: px(42.0),
                    spread_radius: px(4.0),
                },
                BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.45),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(12.0),
                    spread_radius: px(0.0),
                },
            ])
            .flex()
            .flex_col()
            .cursor_default()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    if this.active_field != ActiveField::None {
                        this.active_field = ActiveField::None;
                        cx.notify();
                    }
                }),
            )
            .child(Self::render_header(cx))
            .child(self.render_range_controls(cx))
            .child(content)
            .child(self.render_footer(cx));

        div()
            .id("bpm-modal-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(BACKDROP))
            .flex()
            .items_center()
            .justify_center()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_move(|_: &MouseMoveEvent, _, cx| cx.stop_propagation())
            .on_scroll_wheel(|_: &ScrollWheelEvent, _, cx| cx.stop_propagation())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.close(window, cx);
                }),
            )
            .child(panel)
    }
}

impl Shell {
    /// Opens the BPM Analyzer modal for the chart's BGM (`Tools > BPM Analyze`, command `33004`).
    pub(super) fn open_bpm_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() || self.bpm_dialog.is_some() {
            return;
        }
        let Some(music_path) = resolve_music_path(self.path.as_deref(), &self.chart.meta.bgm_file) else {
            drop(window.prompt(
                PromptLevel::Info,
                "No music file is set for this chart.",
                Some("Use File > Import Music... or Chart Property to choose an audio file first."),
                &["OK"],
                cx,
            ));
            return;
        };
        let file_name = music_path.file_name().and_then(|name| name.to_str()).unwrap_or("BGM").to_owned();
        let shell = cx.entity().downgrade();
        let options = DEFAULT_RANGE;
        let dialog = cx.new(|cx| {
            BpmDialog::start_initial_analysis(music_path, options, cx);
            BpmDialog {
                shell,
                file_name,
                audio: None,
                state: State::Analyzing,
                min_edit: Edit::selected(&format!("{:.0}", options.min_bpm)),
                max_edit: Edit::selected(&format!("{:.0}", options.max_bpm)),
                active_field: ActiveField::None,
                range_error: None,
                generation: 0,
                apply_offset: false,
                focus: cx.focus_handle(),
            }
        });
        window.focus(&dialog.read(cx).focus);
        self.bpm_dialog = Some(dialog);
        cx.notify();
    }
}
