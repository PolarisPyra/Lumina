//! `Tools > BPM Analyze` in-window modal dialog (`33004`), powered by `lumina_audio::DecodedAudio`.
//!
//! Rendered inside the main window as an occluded modal overlay (matching [`super::prompt`]) so
//! it opens instantaneously without creating a second GPU swapchain or stuttering under Wayland.
//! Decodes the chart's BGM once on a background thread and caches the mono PCM so changing the
//! Min/Max BPM range or picking a preset re-analyzes without re-decoding. The panel is an overlay
//! surface of the design system holding native inputs, buttons, spinner and check box.

// Rust guideline compliant 2026-11-28

use std::fmt;
use std::path::PathBuf;

use crate::button::Button;
use crate::icons::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::toggle::Toggle;
use gpui::{
    App, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseMoveEvent, ScrollEvent,
    SharedString, Subscription, WeakEntity, Window, div, prelude::*, px,
};
use lumina_audio::{BpmAnalysis, BpmOptions, DecodedAudio};
use lumina_editing::events;
use chunithm_charting::model::Tick;

use super::Shell;
use super::playback::resolve_music_path;
use crate::design::{Section, Tone, TypeScale as _, radius, size, ui};
use crate::i18n;

/// Width of a Min/Max BPM input in pixels.
const RANGE_INPUT_WIDTH: f32 = 64.0;
/// Width of the row labels ("Range", "Presets") in pixels.
const ROW_LABEL_WIDTH: f32 = 64.0;
/// Height in pixels of the result card.
const RESULT_HEIGHT: f32 = 56.0;
/// Height in pixels of the area the result or the status takes.
const CONTENT_HEIGHT: f32 = 128.0;
/// Allowed bounds for user-entered Min/Max BPM search range.
const RANGE_BOUNDS: (f64, f64) = (20.0, 600.0);
/// Default BPM search range: `120–239` satisfies `max < 2 * min`, preventing half-time octave
/// folding across typical CHUNITHM tempos.
const DEFAULT_RANGE: BpmOptions = BpmOptions {
    min_bpm: 120.0,
    max_bpm: 239.0,
};
/// Quick BPM search range presets `(label, min_bpm, max_bpm)`.
/// The first three satisfy `max < 2 * min` (octave-free); the fourth is a wide fallback.
const RANGE_PRESETS: [(&str, f64, f64); 4] = [
    ("80–159", 80.0, 159.0),
    ("120–239", 120.0, 239.0),
    ("160–319", 160.0, 319.0),
    ("60–240", 60.0, 240.0),
];
/// Two ranges closer than this in BPM are the same preset.
const PRESET_TOLERANCE: f64 = 0.01;
/// Bounds of the BPM the buttons of the result adjust it to.
const LOWEST_BPM: f64 = 1.0;
const HIGHEST_BPM: f64 = 9999.0;
/// The adjusted BPM is rounded to hundredths.
const HUNDREDTHS_PER_BPM: f64 = 100.0;
/// The offset is rounded to milliseconds.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

#[derive(Debug)]
enum State {
    Analyzing,
    Failed,
    Ready { analysis: BpmAnalysis, bpm: f64 },
}

/// In-window modal dialog for `Tools > BPM Analyze`.
///
/// The Min/Max BPM fields are native [`Input`]s that accept digits and `.`; Enter in either
/// analyzes the range again, Enter elsewhere in the dialog applies the result, and Escape closes
/// it.
pub(super) struct BpmDialog {
    shell: WeakEntity<Shell>,
    file_name: String,
    audio: Option<DecodedAudio>,
    state: State,
    min_input: Entity<InputState>,
    max_input: Entity<InputState>,
    range_error: Option<&'static str>,
    generation: u64,
    apply_offset: bool,
    /// The panel's own focus, which the main window gives it when it opens.
    pub(super) focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl fmt::Debug for BpmDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BpmDialog")
            .field("file_name", &self.file_name)
            .field("state", &self.state)
            .field("range_error", &self.range_error)
            .field("generation", &self.generation)
            .field("apply_offset", &self.apply_offset)
            .finish_non_exhaustive()
    }
}

/// Whether `text` holds only what a Min/Max BPM field accepts: digits and `.`.
fn accepts_range_text(text: &str) -> bool {
    text.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// The message for Min/Max fields that do not hold numbers.
fn invalid_range() -> &'static str {
    i18n::ui(
        "Enter valid Min and Max BPM.",
        "最小と最大の BPM を正しく入力してください。",
    )
}

/// The search range in the Min/Max fields, or the message to show under them.
fn parse_range(min: &str, max: &str) -> Result<BpmOptions, &'static str> {
    let min_bpm: f64 = min.trim().parse().ok().ok_or_else(invalid_range)?;
    let max_bpm: f64 = max.trim().parse().ok().ok_or_else(invalid_range)?;
    if !min_bpm.is_finite()
        || !max_bpm.is_finite()
        || min_bpm < RANGE_BOUNDS.0
        || max_bpm > RANGE_BOUNDS.1
        || min_bpm >= max_bpm
    {
        return Err(i18n::ui(
            "Range must satisfy 20 ≤ Min < Max ≤ 600.",
            "範囲は 20 ≤ 最小 < 最大 ≤ 600 にしてください。",
        ));
    }
    Ok(BpmOptions { min_bpm, max_bpm })
}

impl BpmDialog {
    fn new(
        shell: WeakEntity<Shell>,
        file_name: String,
        music_path: PathBuf,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let options = DEFAULT_RANGE;
        let range_input = |value: f64, window: &mut Window, context: &mut Context<Self>| {
            context.new(|context| {
                let mut input = InputState::new(window, context).validate(accepts_range_text);
                input.set_value(format!("{value:.0}"), window, context);
                input
            })
        };
        let min_input = range_input(options.min_bpm, window, context);
        let max_input = range_input(options.max_bpm, window, context);
        let on_input = |this: &mut Self,
                        _: &Entity<InputState>,
                        event: &InputEvent,
                        _: &mut Window,
                        context: &mut Context<Self>| {
            match event {
                InputEvent::Change => {
                    if this.range_error.take().is_some() {
                        context.notify();
                    }
                }
                InputEvent::PressEnter => this.reanalyze(context),
                _ => {}
            }
        };
        let subscriptions = [
            context.subscribe_in(&min_input, window, on_input),
            context.subscribe_in(&max_input, window, on_input),
        ];
        Self::start_initial_analysis(music_path, options, context);
        Self {
            shell,
            file_name,
            audio: None,
            state: State::Analyzing,
            min_input,
            max_input,
            range_error: None,
            generation: 0,
            apply_offset: false,
            focus: context.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    fn start_initial_analysis(path: PathBuf, options: BpmOptions, context: &mut Context<Self>) {
        context.spawn(async move |this, cx| {
            let decoded = cx
                .background_executor()
                .spawn(async move {
                    let decoder = lumina_playback::open_audio_file(&path).ok()?;
                    let audio = DecodedAudio::decode(decoder)?;
                    let analysis = audio.analyze(options);
                    Some((audio, analysis))
                })
                .await;
            this.update(cx, |this, context| {
                if this.generation != 0 {
                    return;
                }
                match decoded {
                    Some((audio, analysis)) if analysis.bpm.is_finite() && analysis.bpm > 0.0 => {
                        this.audio = Some(audio);
                        this.state = State::Ready {
                            analysis,
                            bpm: analysis.bpm,
                        };
                    }
                    Some((audio, _)) => {
                        this.audio = Some(audio);
                        this.state = State::Failed;
                    }
                    None => this.state = State::Failed,
                }
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    fn range(&self, context: &App) -> Result<BpmOptions, &'static str> {
        parse_range(
            &self.min_input.read(context).value(),
            &self.max_input.read(context).value(),
        )
    }

    fn reanalyze(&mut self, context: &mut Context<Self>) {
        let options = match self.range(context) {
            Ok(options) => {
                self.range_error = None;
                options
            }
            Err(message) => {
                self.range_error = Some(message);
                context.notify();
                return;
            }
        };
        let Some(audio) = self.audio.clone() else {
            return;
        };
        self.generation += 1;
        let generation = self.generation;
        self.state = State::Analyzing;
        context.notify();
        context.spawn(async move |this, cx| {
            let analysis = cx
                .background_executor()
                .spawn(async move { audio.analyze(options) })
                .await;
            this.update(cx, |this, context| {
                if this.generation != generation {
                    return;
                }
                this.state = if analysis.bpm.is_finite() && analysis.bpm > 0.0 {
                    State::Ready {
                        analysis,
                        bpm: analysis.bpm,
                    }
                } else {
                    State::Failed
                };
                context.notify();
            })
            .ok();
        })
        .detach();
    }

    fn apply_preset(
        &mut self,
        min_bpm: f64,
        max_bpm: f64,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.min_input.update(context, |input, context| {
            input.set_value(format!("{min_bpm:.0}"), window, context);
        });
        self.max_input.update(context, |input, context| {
            input.set_value(format!("{max_bpm:.0}"), window, context);
        });
        self.range_error = None;
        self.reanalyze(context);
    }

    fn apply(&self, window: &mut Window, context: &mut Context<Self>) {
        let State::Ready { analysis, bpm } = self.state else {
            return;
        };
        let apply_offset = self.apply_offset;
        let offset = -analysis.grid_offset;
        self.shell
            .update(context, |shell, context| {
                super::record(
                    &mut shell.history,
                    &mut shell.chart,
                    &mut shell.links,
                    |chart| {
                        chart.metadata.main_bpm = bpm;
                        events::set_bpm(chart, Tick(0), bpm);
                        if apply_offset && offset.is_finite() {
                            chart.metadata.bgm_offset = (offset * MILLISECONDS_PER_SECOND).round() / MILLISECONDS_PER_SECOND;
                        }
                    },
                );
                shell.bpm_dialog = None;
                window.focus(&shell.focus, context);
                context.notify();
            })
            .ok();
    }

    fn close(&self, window: &mut Window, context: &mut Context<Self>) {
        self.shell
            .update(context, |shell, context| {
                shell.bpm_dialog = None;
                window.focus(&shell.focus, context);
                context.notify();
            })
            .ok();
    }

    /// Enter outside the Min/Max fields applies the result (Enter in them analyzes again,
    /// through their [`InputEvent::PressEnter`]); Escape is taken before the fields see it.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "enter" => {
                let in_field = [&self.min_input, &self.max_input]
                    .into_iter()
                    .any(|input| input.read(context).focus_handle(context).is_focused(window));
                if in_field {
                    return;
                }
                self.apply(window, context);
            }
            _ => return,
        }
        context.stop_propagation();
    }

    fn adjust_bpm(&mut self, f: impl FnOnce(f64, &BpmAnalysis) -> f64, context: &mut Context<Self>) {
        if let State::Ready { analysis, bpm } = &mut self.state {
            let next = f(*bpm, analysis);
            if next.is_finite() && (LOWEST_BPM..=HIGHEST_BPM).contains(&next) {
                *bpm = (next * HUNDREDTHS_PER_BPM).round() / HUNDREDTHS_PER_BPM;
                context.notify();
            }
        }
    }

    fn render_range_controls(&self, context: &mut Context<Self>) -> impl IntoElement {
        let current_range = self.range(context).ok();
        let preset_count = RANGE_PRESETS.len();
        let presets =
            RANGE_PRESETS
                .into_iter()
                .enumerate()
                .map(|(index, (label, min_bpm, max_bpm))| {
                    let selected = current_range.is_some_and(|r| {
                        (r.min_bpm - min_bpm).abs() < PRESET_TOLERANCE
                            && (r.max_bpm - max_bpm).abs() < PRESET_TOLERANCE
                    });
                    let first = index == 0;
                    let last = index + 1 == preset_count;
                    let outer = px(size::FIELD / 2.0);
                    let inner = px(radius::XS);
                    crate::chrome::row()
                        .id(("bpm-preset", index))
                        .focusable()
                        .cursor_pointer()
                        .flex_1()
                        .h(px(size::FIELD))
                        .justify_center()
                        .rounded_tl(if first { outer } else { inner })
                        .rounded_bl(if first { outer } else { inner })
                        .rounded_tr(if last { outer } else { inner })
                        .rounded_br(if last { outer } else { inner })
                        .type_metadata()
                        .font_weight(if selected {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .when(selected, |seg| {
                            seg.bg(ui().accent)
                                .text_color(ui().on_accent)
                                .hover(|s| s.bg(ui().accent_hover))
                        })
                        .when(!selected, |seg| {
                            seg.bg(ui().interactive)
                                .text_color(ui().text_secondary)
                                .hover(|s| s.bg(ui().hover).text_color(ui().text))
                        })
                        .child(label)
                        .on_click(context.listener(move |this, _, window, context| {
                            this.apply_preset(min_bpm, max_bpm, window, context);
                        }))
                });
        let row_label = |text: &'static str| {
            div()
                .w(px(ROW_LABEL_WIDTH))
                .flex_shrink_0()
                .type_body()
                .child(text)
        };
        Section::new(div().type_metadata().truncate().child(self.file_name.clone()))
            .child(
                crate::chrome::column()
                    .w_full()
                    .gap_2()
                    .child(
                        crate::chrome::row()
                            .w_full()
                            .gap_2()
                            .child(row_label(i18n::ui("Range", "範囲")))
                            .child(
                                Input::new(&self.min_input)
                                    .tabular()
                                    .w(px(RANGE_INPUT_WIDTH)),
                            )
                            .child(div().type_metadata().child("-"))
                            .child(
                                Input::new(&self.max_input)
                                    .tabular()
                                    .w(px(RANGE_INPUT_WIDTH)),
                            )
                            .child(div().flex_1().type_caption().child("BPM"))
                            .child(
                                Button::new("bpm-reanalyze")
                                    .action()
                                    .icon(IconName::RotateCw)
                                    .label(i18n::ui("Analyze", "解析"))
                                    .disabled(self.audio.is_none())
                                    .on_click(context.listener(|this, _, _, context| this.reanalyze(context))),
                            ),
                    )
                    .children(self.range_error.map(crate::design::field_error)),
            )
            .child(
                crate::chrome::row()
                    .w_full()
                    .gap_2()
                    .child(row_label(i18n::ui("Presets", "プリセット")))
                    .child(crate::chrome::row().flex_1().gap(px(2.0)).children(presets)),
            )
    }

    fn render_ready(
        &self,
        analysis: BpmAnalysis,
        bpm: f64,
        context: &mut Context<Self>,
    ) -> impl IntoElement {
        let offset_label = SharedString::from(
            i18n::ui(
                "Also set Music Offset ({} s)",
                "楽曲オフセットも設定 ({} 秒)",
            )
            .replace("{}", &format!("{:.3}", -analysis.grid_offset)),
        );
        let offset_row = crate::chrome::row()
            .w_full()
            .min_h(px(size::FIELD))
            .justify_between()
            .gap_3()
            .child(div().type_body().child(offset_label.clone()))
            .child(
                Toggle::switch("bpm-offset-check")
                    .accessibility_label(offset_label)
                    .checked(self.apply_offset)
                    .on_click(context.listener(|this, checked: &bool, _, context| {
                        this.apply_offset = *checked;
                        context.notify();
                    })),
            );
        let adjust = |id: &'static str,
                      label: &'static str,
                      f: fn(f64, &BpmAnalysis) -> f64,
                      context: &mut Context<Self>| {
            Button::new(id)
                .large()
                .flex_1()
                .label(label)
                .on_click(context.listener(move |this, _, _, context| this.adjust_bpm(f, context)))
        };
        let result = crate::chrome::row()
            .w_full()
            .min_h(px(RESULT_HEIGHT))
            .justify_between()
            .child(
                crate::chrome::row()
                    .items_baseline()
                    .gap_2()
                    .child(div().type_title().tabular().child(format!("{bpm:.2}")))
                    .child(div().type_metadata().child("BPM")),
            )
            .child(
                div().type_metadata().tabular().child(
                    i18n::ui("Confidence {}%", "信頼度 {}%")
                        .replace("{}", &format!("{:.0}", analysis.confidence * 100.0)),
                ),
            );
        Section::new(div().type_section().child(i18n::ui("Result", "解析結果")))
            .child(
                crate::chrome::column()
                    .w_full()
                    .gap_3()
                    .child(result)
                    .child(
                        crate::chrome::row()
                            .w_full()
                            .gap_2()
                            .child(adjust("bpm-half", "÷2", |b, _| b * 0.5, context))
                            .child(adjust("bpm-double", "×2", |b, _| b * 2.0, context))
                            .child(adjust(
                                "bpm-round",
                                i18n::ui("Round", "丸める"),
                                |b, _| b.round(),
                                context,
                            ))
                            .child(adjust(
                                "bpm-reset",
                                i18n::ui("Reset", "リセット"),
                                |_, a| a.bpm,
                                context,
                            )),
                    ),
            )
            .child(offset_row)
    }

    /// The status shown while analyzing, with a spinner, or after a failure.
    fn render_status(&self) -> impl IntoElement {
        let failed = match self.state {
            State::Failed if self.audio.is_some() => Some(i18n::ui(
                "Could not detect BPM in this range.",
                "この範囲では BPM を検出できませんでした。",
            )),
            State::Failed => Some(i18n::ui(
                "Could not decode the music file.",
                "楽曲ファイルをデコードできませんでした。",
            )),
            _ => None,
        };
        let status = match failed {
            Some(text) => crate::design::field_error(text).into_any_element(),
            None => crate::chrome::row()
                .gap_2()
                .type_metadata()
                .child(crate::chrome::activity("bpm-progress"))
                .child(i18n::ui("Analyzing BPM…", "BPM を解析中…"))
                .into_any_element(),
        };
        crate::chrome::column()
            .size_full()
            .items_center()
            .justify_center()
            .child(status)
    }
}

impl Focusable for BpmDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for BpmDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let content = match self.state {
            State::Ready { analysis, bpm } => {
                self.render_ready(analysis, bpm, context).into_any_element()
            }
            _ => self.render_status().into_any_element(),
        };
        let ready = matches!(self.state, State::Ready { .. });
        let header = crate::chrome::row()
            .w_full()
            .justify_between()
            .child(
                div()
                    .type_title()
                    .child(i18n::ui("BPM Analyze", "BPM 解析")),
            )
            .child(
                Button::new("bpm-close")
                    .ghost()
                    .small()
                    .icon(IconName::X)
                    .on_click(context.listener(|this, _, window, context| this.close(window, context))),
            );
        let footer = crate::chrome::footer()
            .child(
                Button::new("bpm-cancel")
                    .action()
                    .label(i18n::ui("Close", "閉じる"))
                    .on_click(context.listener(|this, _, window, context| this.close(window, context))),
            )
            .child(
                Button::new("bpm-apply")
                    .primary()
                    .action()
                    .label(i18n::ui("Apply", "適用"))
                    .disabled(!ready)
                    .on_click(context.listener(|this, _, window, context| this.apply(window, context))),
            );

        let panel = crate::chrome::column()
            .w(px(size::DIALOG_MD))
            .p(px(size::DIALOG_PADDING))
            .gap_5()
            .shadow_xl()
            .bg(ui().overlay)
            .border_1()
            .border_color(ui().border)
            .rounded(px(radius::DIALOG))
            .type_body()
            .cursor_default()
            // A press inside the panel does not reach the backdrop, which closes the dialog.
            .on_mouse_down(MouseButton::Left, |_, _, context| context.stop_propagation())
            .child(header)
            .child(
                crate::chrome::column()
                    .gap_4()
                    .child(self.render_range_controls(context))
                    .child(div().w_full().min_h(px(CONTENT_HEIGHT)).child(content)),
            )
            .child(footer);

        div()
            .id("bpm-modal-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .bg(ui().scrim)
            .flex()
            .items_center()
            .justify_center()
            .track_focus(&self.focus)
            .capture_key_down(context.listener(|this, event: &KeyDownEvent, window, context| {
                if event.keystroke.key == "escape" {
                    context.stop_propagation();
                    this.close(window, context);
                }
            }))
            .on_key_down(context.listener(Self::on_key_down))
            .on_mouse_move(|_: &MouseMoveEvent, _, context| context.stop_propagation())
            .on_scroll(|_: &ScrollEvent, _, context| context.stop_propagation())
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, _, window, context| {
                    context.stop_propagation();
                    this.close(window, context);
                }),
            )
            .child(panel)
    }
}

impl Shell {
    /// Opens the BPM Analyzer modal for the chart's BGM (`Tools > BPM Analyze`, command `33004`).
    /// Without a music file it only says so, in a toast.
    pub(super) fn open_bpm_dialog(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if self.dialog.is_some() || self.bpm_dialog.is_some() {
            return;
        }
        let Some(music_path) = resolve_music_path(self.path.as_deref(), &self.chart.metadata.bgm_file)
        else {
            crate::design::toast(
                window,
                context,
                Tone::Info,
                i18n::ui("No music file is set for this chart.", "この譜面には楽曲ファイルが設定されていません。"),
                Some(
                    i18n::ui(
                        "Use File > Import Music... or Chart Property to choose an audio file first.",
                        "先に「ファイル > 楽曲を読み込む...」または譜面プロパティで音声ファイルを選んでください。",
                    )
                    .into(),
                ),
            );
            return;
        };
        let file_name = music_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("BGM")
            .to_owned();
        let shell = context.entity().downgrade();
        let dialog = context.new(|context| BpmDialog::new(shell, file_name, music_path, window, context));
        let focus = dialog.read(context).focus.clone();
        window.focus(&focus, context);
        self.bpm_dialog = Some(dialog);
        context.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{accepts_range_text, parse_range};

    #[test]
    fn the_fields_take_digits_and_points() {
        assert!(accepts_range_text("120.5"));
        assert!(accepts_range_text(""));
        assert!(!accepts_range_text("-1"));
        assert!(!accepts_range_text("1e3"));
    }

    #[test]
    fn the_range_must_be_ordered_and_bounded() {
        let range = parse_range("120", "239").unwrap();
        assert_eq!((range.min_bpm, range.max_bpm), (120.0, 239.0));
        assert_eq!(
            parse_range("", "239").err(),
            Some("Enter valid Min and Max BPM.")
        );
        assert!(parse_range("19", "239").is_err());
        assert!(parse_range("120", "601").is_err());
        assert!(parse_range("200", "200").is_err());
    }
}
