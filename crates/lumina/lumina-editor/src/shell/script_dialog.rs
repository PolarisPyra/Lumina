//! Dialog 514, "Script SLIDE", which Insert > Script SLIDE and the Zigzag SLIDE command open.
//!
//! The dialog lists the scripts of `scripts/slide`, shows a control for each `variable` entry of
//! the chosen script's header in a scrolling panel, and runs the script's `main` again whenever a
//! control changes (`FUN_14003d7f0`). The preview draws the SLIDE the last successful run gave
//! (`FUN_1400b8320`); Insert adds it at the cursor (`FUN_1400e05c0`, `FUN_1400c5a30`). The
//! preview's drawing was measured on the original running under Wine (`docs/rendering.md` §8,
//! Script SLIDE dialog); the dialog around it is a modal with native controls.
//!
//! Margrete shows a message box instead of the dialog when the folder has no scripts
//! (`FUN_14003df50`), and one for every failed run. Here the dialog opens either way: an empty
//! folder gives an empty state that can read the folder again, and a failed run shows its error
//! in place of the preview, with a Retry that runs the script again.

// Rust guideline compliant 2026-11-28

use std::fmt;
use std::rc::Rc;

use crate::button::Button;
use crate::icons::IconName;
use crate::input::{Input, InputEvent, InputState, Step};
use crate::select::{Select, SelectItem, SelectState, Selected};
use crate::slider::Slider;
use crate::toggle::Toggle;
use gpui::{
    AnyElement, App, Bounds, ContentMask, Entity, FocusHandle, Focusable, KeyDownEvent, Pixels,
    Rgba, SharedString, Subscription, WeakEntity, Window, canvas, div, fill, point, prelude::*, px,
    quad, rgb, rgba, size,
};
use lumina_editing::insert::{SlidePoint, insert_slide_points};
use lumina_editing::{NotePath, Object};
use chunithm_charting::model::Tick;
use lumina_scripting::{
    BEAT_DIVISIONS, Beat, Element, Script, ScriptRunner, Track, VariableKind, beat_value,
    load_scripts,
};

use super::Shell;
use crate::design::{ScrollGutter as _, TypeScale as _, radius, size as sizes, ui};
use crate::i18n::{self, dialog_id};
use crate::settings;

/// Title of the dialog (template 514).
fn caption() -> &'static str {
    i18n::dialog(dialog_id::SCRIPT_SLIDE, "Script SLIDE")
}
/// What the dialog says when the folder has no scripts (`FUN_14003df50`). It is a literal in the
/// code, not a resource, so it stays English.
const NO_SCRIPTS: &str = "No scripts loaded";
/// Why, and the way out.
fn no_scripts_description() -> &'static str {
    crate::i18n::ui(
        "Put Lua scripts in the scripts/slide folder next to Lumina, then reload.",
        "Lumina と同じ場所の scripts/slide フォルダーに Lua スクリプトを置いてから、再読み込みしてください。",
    )
}
/// Label of the empty state's button.
fn reload() -> &'static str {
    crate::i18n::ui("Reload", "再読み込み")
}
/// Label of the error state's button.
fn retry() -> &'static str {
    crate::i18n::ui("Retry", "再試行")
}

/// Size of the preview in pixels: the template's 180 × 162 dialog units (315 × 284) on the
/// grid. The preview paints in pixels of the original from its top left corner.
const PREVIEW_SIZE: (f32, f32) = (320.0, 288.0);
/// Width of the column of the panel's row labels.
const LABEL_WIDTH: f32 = 120.0;
/// Width of the text that shows a track's value.
const VALUE_WIDTH: f32 = 40.0;
/// Highest number of pixels a drop-down list takes before it scrolls.
const MENU_HEIGHT: f32 = 240.0;
/// Highest the text of a failed script takes before it scrolls, in pixels.
const FAILURE_HEIGHT: f32 = 120.0;

/// The folder the scripts are read from, next to the program.
fn scripts_directory() -> std::path::PathBuf {
    settings::app_directory().join("scripts").join("slide")
}

/// Lane geometry of the preview (`FUN_1400b8320`): left and right of the field, the rows of
/// tick 480 and tick 0, and the ticks the preview spans.
const PREVIEW_LEFT: f32 = 64.0;
const PREVIEW_RIGHT: f32 = 251.0;
const PREVIEW_TOP: f32 = 20.0;
const PREVIEW_BOTTOM: f32 = 264.0;
const PREVIEW_TICKS: f32 = 480.0;
/// Number of lanes of the field.
const LANES: i32 = 16;
/// Background of the preview, its even and odd lane lines, the line of tick 0 and of tick 480.
const PREVIEW_FILL: u32 = 0x00_0000;
const LANE_LINES: (u32, u32) = (0x55_5555, 0x22_2222);
const EDGE_LINES: (u32, u32) = (0xff_0000, 0x55_5555);
/// The gradient of the SLIDE's body, from its last point to its first: the positions and the
/// colors with their alpha, `0xRRGGBBAA`.
const BODY_STOPS: [f32; 4] = [0.0, 0.375, 0.625, 1.0];
const BODY_COLORS: [u32; 4] = [0xa54f_d7ac, 0x00ff_ffac, 0x00ff_ffac, 0xd64f_afac];
/// Where GDI+ samples a pixel's coverage and color, from its top left corner.
///
/// The default `PixelOffsetModeNone` puts pixel centers on integer coordinates. Against the Wine
/// shots, sampling at 0 differs in fewer pixels than sampling at 0.5 (0.60% against 0.68%).
const PIXEL_CENTER: f32 = 0.0;
/// Half the width of the SLIDE's center line, and its color.
const CENTER_LINE: f32 = 2.0;
const CENTER_FILL: u32 = 0x00_eeff;
/// The boxes of the first and last points: the rows above the point's row, the height, the
/// radius of the corners, and the border and fill.
const BOX_ABOVE: f32 = 3.0;
const BOX_HEIGHT: f32 = 7.0;
const BOX_RADIUS: f32 = 1.5;
const BOX_COLORS: (u32, u32) = (0xcc_cccc, 0x00_33ee);
/// The mark across the first point's box: the row above the point's row and its color.
const MARK_ABOVE: f32 = 1.0;
const MARK_FILL: u32 = 0xee_eeee;
/// Share of the box the mark covers, by the point's width in lanes.
const MARK_SHARE: [f32; 17] = [
    0.0, 0.4, 0.5, 0.63, 0.69, 0.7, 0.7, 0.73, 0.75, 0.765, 0.78, 0.795, 0.81, 0.825, 0.84, 0.855,
    0.87,
];

/// The preview row of `tick` ticks after the first point.
fn preview_y(tick: i32) -> f32 {
    let share = tick as f32 / PREVIEW_TICKS;
    (1.0 - share) * PREVIEW_BOTTOM + share * PREVIEW_TOP
}

/// The preview column of the left edge of lane `lane`, which may be fractional.
fn lane_x(lane: f32) -> f32 {
    PREVIEW_LEFT + lane * (PREVIEW_RIGHT - PREVIEW_LEFT) / LANES as f32
}

/// The polygon around the points: `right` of each point going up, then `left` of each coming
/// back down. Going up stops after the first point above the preview.
fn outline(
    elements: &[Element],
    right: impl Fn(&Element) -> f32,
    left: impl Fn(&Element) -> f32,
) -> Vec<(f32, f32)> {
    let mut points = Vec::with_capacity(elements.len() * 2);
    let mut count = 0;
    for element in elements {
        let y = preview_y(element.tick);
        points.push((right(element), y));
        count += 1;
        if y < 0.0 {
            break;
        }
    }
    points.extend(
        elements[..count]
            .iter()
            .rev()
            .map(|element| (left(element), preview_y(element.tick))),
    );
    points
}

/// The color of the SLIDE's body at preview row `y`, for a gradient from row `from` to row `to`.
///
/// GDI+ interpolates the stops' sRGB values and repeats the gradient past its ends
/// (`WrapModeTile`, the default).
fn body_color(y: f32, from: f32, to: f32) -> Rgba {
    let share = if (to - from).abs() < f32::EPSILON {
        0.0
    } else {
        ((y - from) / (to - from)).rem_euclid(1.0)
    };
    let band = BODY_STOPS
        .windows(2)
        .position(|stops| share < stops[1])
        .unwrap_or(BODY_STOPS.len() - 2);
    let t = (share - BODY_STOPS[band]) / (BODY_STOPS[band + 1] - BODY_STOPS[band]);
    let (low, high) = (rgba(BODY_COLORS[band]), rgba(BODY_COLORS[band + 1]));
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Rgba {
        r: mix(low.r, high.r),
        g: mix(low.g, high.g),
        b: mix(low.b, high.b),
        a: mix(low.a, high.a),
    }
}

/// `position` within the track's range, low end first, as the trackbar keeps it.
fn clamp_track(track: &Track, position: i64) -> i32 {
    i32::try_from(position.max(i64::from(track.min)).min(i64::from(track.max))).unwrap_or(track.min)
}

/// The text of a numeric field as its up-down control reads it: the number if the text is only
/// digits and it is within `0..=max`.
fn spin_value(text: &str, max: i32) -> Option<i32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse::<i32>()
        .ok()
        .filter(|value| (0..=max).contains(value))
}

/// The position an up-down control at `position` steps to by `by` within `0..=max`, starting
/// from the field's `text` if the control can read it.
fn spin_step(text: &str, position: i32, max: i32, by: i32) -> i32 {
    (spin_value(text, max).unwrap_or(position) + by).clamp(0, max)
}

/// One entry of a combo box: its place in the list and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Choice {
    index: usize,
    title: SharedString,
}

impl SelectItem for Choice {
    type Value = usize;

    fn title(&self) -> SharedString {
        self.title.clone()
    }

    fn value(&self) -> &usize {
        &self.index
    }
}

/// The entries of a combo box with `titles`.
fn choices(titles: impl IntoIterator<Item = impl Into<SharedString>>) -> Vec<Choice> {
    titles
        .into_iter()
        .enumerate()
        .map(|(index, title)| Choice {
            index,
            title: title.into(),
        })
        .collect()
}

/// A combo box of the dialog.
type ComboBox = Entity<SelectState<Choice>>;

/// A numeric field with an up-down control: the field and the position the control holds.
struct Spin {
    field: Entity<InputState>,
    position: i32,
    max: i32,
}

/// One row of the variables panel, from a `variable` entry of the script's header.
enum Control {
    Track {
        track: Track,
        position: i32,
    },
    Check {
        checked: bool,
    },
    Beat {
        measures: Spin,
        numerator: Spin,
        division: Option<usize>,
        divisions: ComboBox,
    },
}

impl Control {
    /// The value the script reads for this control.
    fn value(&self) -> i32 {
        match self {
            Self::Track {
                track, position, ..
            } => track.value(*position),
            Self::Check { checked } => i32::from(*checked),
            Self::Beat {
                measures,
                numerator,
                division,
                ..
            } => beat_value(
                measures.position,
                numerator.position,
                division.map_or("", |index| BEAT_DIVISIONS[index]),
            ),
        }
    }
}

/// Why the last run failed: the kind of failure and the Lua error message.
#[derive(Debug, Clone)]
struct RunFailure {
    status: SharedString,
    message: SharedString,
}

/// The dialog, a modal over the main window, which waits on it.
///
/// The script and division combo boxes are native [`Select`]s, the trackbars [`Slider`]s, the
/// check boxes checkboxes and the measures and numerator fields numeric inputs whose
/// steppers move their up-down controls. The overlay host moves the
/// focus with Tab and Shift+Tab; Enter in a field inserts, Alt+S focuses the script combo box
/// and Escape closes (an open list closes first).
pub(super) struct ScriptDialog {
    shell: WeakEntity<Shell>,
    /// The scripts of the folder; empty shows the empty state.
    scripts: Rc<[Script]>,
    current: usize,
    /// The Lua state of the current script; none without scripts.
    runner: Option<ScriptRunner>,
    script_box: ComboBox,
    controls: Vec<Control>,
    /// The points of the last run, which Insert adds; empty after a failed run.
    elements: Vec<Element>,
    /// The points the preview draws: those of the last successful run.
    preview: Vec<Element>,
    /// Why the last run failed; shown in place of the preview until a run succeeds.
    failure: Option<RunFailure>,
    /// The focus of the dialog itself, which has it when there is no combo box.
    focus: FocusHandle,
    /// The subscription to the script combo box, made again with it.
    script_subscription: Subscription,
    /// The subscriptions to the panel's controls, made again with the panel.
    panel_subscriptions: Vec<Subscription>,
}

impl fmt::Debug for ScriptDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptDialog")
            .field("scripts", &self.scripts.len())
            .field("current", &self.current)
            .field("elements", &self.elements.len())
            .finish_non_exhaustive()
    }
}

impl ScriptDialog {
    fn new(
        shell: WeakEntity<Shell>,
        scripts: Rc<[Script]>,
        initial: Option<&str>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Self {
        let (script_box, script_subscription) = Self::script_box(&scripts, 0, window, context);
        let mut dialog = Self {
            shell,
            scripts: Rc::from([]),
            current: 0,
            runner: None,
            script_box,
            controls: Vec::new(),
            elements: Vec::new(),
            preview: Vec::new(),
            failure: None,
            focus: context.focus_handle(),
            script_subscription,
            panel_subscriptions: Vec::new(),
        };
        dialog.set_scripts(scripts, initial, window, context);
        dialog
    }

    /// The script combo box listing `scripts` with the `current`th chosen, and its subscription.
    fn script_box(
        scripts: &[Script],
        current: usize,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> (ComboBox, Subscription) {
        let titles = choices(scripts.iter().map(|script| script.title.clone()));
        let chosen = (current < scripts.len()).then_some(current);
        let script_box = context.new(|context| SelectState::new(titles, chosen, context));
        let subscription = context.subscribe_in(
            &script_box,
            window,
            |this, _, event: &Selected<usize>, window, context| {
                let Selected(index) = event;
                this.select_script(*index, window, context);
            },
        );
        (script_box, subscription)
    }

    /// Shows `scripts`, choosing the one keyed `initial` or the first, and runs it.
    fn set_scripts(
        &mut self,
        scripts: Rc<[Script]>,
        initial: Option<&str>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.current = initial
            .and_then(|key| scripts.iter().position(|script| script.key == key))
            .unwrap_or(0);
        (self.script_box, self.script_subscription) =
            Self::script_box(&scripts, self.current, window, context);
        self.runner = scripts
            .get(self.current)
            .map(|script| ScriptRunner::new(&script.path));
        self.scripts = scripts;
        self.build_panel(window, context);
        self.run(context);
    }

    /// Reads the folder again, for the empty state's Reload; with scripts found, the shell keeps
    /// them and the dialog shows them.
    fn reload(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let scripts: Rc<[Script]> = load_scripts(&scripts_directory()).unwrap_or_default().into();
        if scripts.is_empty() {
            return;
        }
        let kept = Rc::clone(&scripts);
        self.shell.update(context, |shell, _| shell.scripts = kept).ok();
        self.set_scripts(scripts, None, window, context);
        window.focus(&self.script_box.focus_handle(context), context);
    }

    /// Makes the panel's controls for the current script's variables (`FUN_1400948d0`).
    fn build_panel(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let kinds: Vec<VariableKind> = self
            .scripts
            .get(self.current)
            .map(|script| {
                script
                    .header
                    .variables
                    .iter()
                    .map(|variable| variable.kind)
                    .collect()
            })
            .unwrap_or_default();
        let mut subscriptions = Vec::new();
        self.controls = kinds
            .into_iter()
            .enumerate()
            .map(|(row, kind)| Self::control(row, kind, &mut subscriptions, window, context))
            .collect();
        self.panel_subscriptions = subscriptions;
    }

    /// The control of the `row`th row for a variable of `kind`, with its subscriptions.
    fn control(
        row: usize,
        kind: VariableKind,
        subscriptions: &mut Vec<Subscription>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Control {
        match kind {
            VariableKind::Track(track) => {
                let position = clamp_track(&track, i64::from(track.default));
                Control::Track { track, position }
            }
            VariableKind::Check { default } => Control::Check { checked: default },
            VariableKind::Beat(beat) => {
                let division = beat.initial_division_index();
                let divisions = context.new(|context| {
                    SelectState::new(choices(BEAT_DIVISIONS.iter().copied()), division, context)
                });
                subscriptions.push(context.subscribe_in(
                    &divisions,
                    window,
                    move |this, _, event: &Selected<usize>, _, context| {
                        let Selected(index) = event;
                        if let Some(Control::Beat { division, .. }) = this.controls.get_mut(row)
                            && *division != Some(*index)
                        {
                            *division = Some(*index);
                            this.run(context);
                        }
                    },
                ));
                Control::Beat {
                    measures: Self::spin(
                        row,
                        false,
                        beat.measures,
                        Beat::MEASURES_MAX,
                        subscriptions,
                        window,
                        context,
                    ),
                    numerator: Self::spin(
                        row,
                        true,
                        beat.numerator,
                        Beat::NUMERATOR_MAX,
                        subscriptions,
                        window,
                        context,
                    ),
                    division,
                    divisions,
                }
            }
        }
    }

    /// The measures field of the `row`th row, or its numerator field if `numerator`, at
    /// `position` within `0..=max`. The fields take only digits (`ES_NUMBER`).
    fn spin(
        row: usize,
        numerator: bool,
        position: i32,
        max: i32,
        subscriptions: &mut Vec<Subscription>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> Spin {
        let position = position.clamp(0, max);
        let field = context.new(|context| {
            let mut field = InputState::new(window, context)
                .validate(|text| text.bytes().all(|byte| byte.is_ascii_digit()));
            field.set_value(position.to_string(), window, context);
            field
        });
        subscriptions.push(context.subscribe_in(
            &field,
            window,
            move |this, _, action: &Step, window, context| {
                this.step_spin(
                    row,
                    numerator,
                    if matches!(action, Step::Up) { 1 } else { -1 },
                    window,
                    context,
                );
            },
        ));
        subscriptions.push(context.subscribe_in(
            &field,
            window,
            move |this, _, event: &InputEvent, window, context| match event {
                InputEvent::Change => {
                    let Some(spin) = this.spin_mut(row, numerator) else {
                        return;
                    };
                    if let Some(value) = spin_value(&spin.field.read(context).value(), spin.max) {
                        spin.position = value;
                    }
                    this.run(context);
                }
                InputEvent::PressEnter => this.finish(true, window, context),
                _ => {}
            },
        ));
        Spin {
            field,
            position,
            max,
        }
    }

    /// The measures field of the `row`th row, or its numerator field if `numerator`.
    fn spin_mut(&mut self, row: usize, numerator: bool) -> Option<&mut Spin> {
        match self.controls.get_mut(row) {
            Some(Control::Beat {
                measures,
                numerator: field,
                ..
            }) => Some(if numerator { field } else { measures }),
            _ => None,
        }
    }

    /// Steps a field's up-down control by `by`, writes its position into the field and runs the
    /// script.
    fn step_spin(
        &mut self,
        row: usize,
        numerator: bool,
        by: i32,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let Some(spin) = self.spin_mut(row, numerator) else {
            return;
        };
        spin.position = spin_step(&spin.field.read(context).value(), spin.position, spin.max, by);
        let (field, text) = (spin.field.clone(), spin.position.to_string());
        field.update(context, |field, context| field.set_value(text, window, context));
        self.run(context);
    }

    /// Runs the script with the controls' values (`FUN_14003d7f0`); a failure is shown in place
    /// of the preview and leaves nothing to insert, but the preview as it was.
    fn run(&mut self, context: &mut Context<Self>) {
        let (Some(runner), Some(script)) = (&mut self.runner, self.scripts.get(self.current))
        else {
            return;
        };
        let values: Vec<(&str, i32)> = script
            .header
            .variables
            .iter()
            .zip(&self.controls)
            .map(|(variable, control)| (variable.name.as_str(), control.value()))
            .collect();
        match runner.run(values) {
            Ok(elements) => {
                self.preview.clone_from(&elements);
                self.elements = elements;
                self.failure = None;
            }
            Err(error) => {
                self.elements.clear();
                self.failure = Some(RunFailure {
                    status: error.status.text().into(),
                    message: error.message.into(),
                });
            }
        }
        context.notify();
    }

    /// Chooses the `index`th script: a new panel and a new Lua state, then a run
    /// (`FUN_14003e330`).
    fn select_script(&mut self, index: usize, window: &mut Window, context: &mut Context<Self>) {
        if index == self.current {
            return;
        }
        let Some(script) = self.scripts.get(index) else {
            return;
        };
        self.current = index;
        self.runner = Some(ScriptRunner::new(&script.path));
        self.build_panel(window, context);
        self.run(context);
    }

    /// Ends the dialog; with `insert`, adds the SLIDE of the last run first.
    fn finish(&mut self, insert: bool, window: &mut Window, context: &mut Context<Self>) {
        if insert {
            let elements = self.elements.clone();
            self.shell
                .update(context, |shell, context| {
                    shell.insert_script_slide(&elements);
                    context.notify();
                })
                .ok();
        }
        crate::design::close_dialog(window, context);
    }

    /// Moves the `row`th row's trackbar to `to`, running the script if it moved.
    fn set_track(&mut self, row: usize, to: i32, context: &mut Context<Self>) {
        if let Some(Control::Track { position, .. }) = self.controls.get_mut(row)
            && *position != to
        {
            *position = to;
            self.run(context);
        }
    }

    /// Sets the check box of the `row`th row and runs the script.
    fn set_check(&mut self, row: usize, to: bool, context: &mut Context<Self>) {
        if let Some(Control::Check { checked }) = self.controls.get_mut(row) {
            *checked = to;
            self.run(context);
        }
    }

    /// Escape closes the dialog unless a control used it (an open list closes first, as the
    /// list takes Escape before the dialog sees it); Alt+S moves the focus to the script combo
    /// box.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "escape" => self.finish(false, window, context),
            "s" if keystroke.modifiers.alt && !self.scripts.is_empty() => {
                window.focus(&self.script_box.focus_handle(context), context);
            }
            _ => return,
        }
        context.stop_propagation();
    }
}

/// A label of the dialog's template without its mnemonic mark.
fn label(text: &'static str) -> impl IntoElement {
    div()
        .type_metadata()
        .whitespace_nowrap()
        .child(text.replace('&', ""))
}

impl ScriptDialog {
    /// The `row`th row of the panel: its label and its control.
    fn render_row(&self, row: usize, context: &mut Context<Self>) -> AnyElement {
        let label: SharedString = self.scripts[self.current].header.variables[row]
            .label
            .clone()
            .into();
        let row_label = || {
            div()
                .w(px(LABEL_WIDTH))
                .flex_shrink_0()
                .type_metadata()
                .truncate()
                .child(label.clone())
        };
        let line = crate::chrome::row()
            .w_full()
            .min_h(px(sizes::ROW))
            .gap_2()
            .items_center();
        match &self.controls[row] {
            Control::Track { track, position } => line
                .child(row_label())
                .child(Slider::new(
                    ("script-track", row),
                    label.clone(),
                    (track.min, track.max),
                    *position,
                    context.listener(move |this, value: &i32, _, context| this.set_track(row, *value, context)),
                ))
                .child(
                    div()
                        .w(px(VALUE_WIDTH))
                        .flex_shrink_0()
                        .text_right()
                        .tabular()
                        .child(track.value(*position).to_string()),
                )
                .into_any_element(),
            Control::Check { checked } => line
                .child(
                    Toggle::checkbox(("script-check", row))
                        .label(label.clone())
                        .checked(*checked)
                        .on_click(context.listener(move |this, checked: &bool, _, context| {
                            this.set_check(row, *checked, context);
                        })),
                )
                .into_any_element(),
            Control::Beat {
                measures,
                numerator,
                divisions,
                ..
            } => {
                let mark = |text: &'static str| {
                    div()
                        .flex_shrink_0()
                        .text_color(ui().text_muted)
                        .child(text)
                };
                line.child(row_label())
                    .child(Input::number(&measures.field).flex_1().tabular())
                    .child(mark(":"))
                    .child(Input::number(&numerator.field).flex_1().tabular())
                    .child(mark("/"))
                    .child(
                        div().flex_1().child(
                            Select::new(divisions, context)
                                .id(("script-division", row))
                                .menu_max_h(px(MENU_HEIGHT)),
                        ),
                    )
                    .into_any_element()
            }
        }
    }

    /// The preview of the last successful run, or why the last run failed with a Retry that runs
    /// the script again. Both take the preview's place, so nothing moves.
    fn render_preview(&self, context: &mut Context<Self>) -> impl IntoElement + use<> {
        let frame = div()
            .w(px(PREVIEW_SIZE.0))
            .h(px(PREVIEW_SIZE.1))
            .flex_shrink_0()
            .rounded(px(radius::CARD))
            .overflow_hidden()
            .border_1()
            .border_color(ui().border);
        let Some(failure) = &self.failure else {
            let elements = self.preview.clone();
            return frame.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, (), window, _| paint_preview(bounds, &elements, window),
                )
                .size_full(),
            );
        };
        frame.bg(ui().raised).child(
            crate::chrome::column()
                .size_full()
                .items_center()
                .justify_center()
                .gap_2()
                .p_6()
                .text_center()
                .child(
                    gpui::svg()
                        .path(IconName::CircleAlert.path())
                        .size(px(sizes::ICON))
                        .text_color(ui().danger),
                )
                .child(div().type_section().child(failure.status.clone()))
                .child(
                    div()
                        .id("script-failure")
                        .max_h(px(FAILURE_HEIGHT))
                        .w_full()
                        .overflow_y_scroll()
                        .type_mono()
                        .text_color(ui().text_secondary)
                        .child(failure.message.clone()),
                )
                .child(
                    div().pt_2().child(
                        Button::new("script-retry")
                            .action()
                            .icon(IconName::RotateCw)
                            .label(retry())
                            .on_click(context.listener(|this, _, _, context| this.run(context))),
                    ),
                ),
        )
    }

    /// The script combo box and the variables panel beside the preview.
    fn render_body(&self, context: &mut Context<Self>) -> AnyElement {
        let rows = (0..self.controls.len())
            .map(|row| self.render_row(row, context))
            .collect::<Vec<_>>();
        // A new panel for each script, so that it starts scrolled to the top.
        let panel = crate::scroll_frame::ScrollFrame::new(
            ("script-scroll", self.current),
            div()
                .id(("script-panel", self.current))
                .flex_1()
                .min_h_0()
                .rounded(px(radius::CARD))
                .border_1()
                .border_color(ui().border)
                .bg(ui().raised)
                .child(
                    crate::chrome::column()
                        .p_2()
                        .scroll_gutter()
                        .gap_1()
                        .children(rows),
                ),
        );
        let settings = crate::chrome::column()
            .flex_1()
            .min_w_0()
            .gap_2()
            .child(label(i18n::dialog(dialog_id::SCRIPT_SLIDE, "&Script:")))
            .child(
                Select::new(&self.script_box, context)
                    .id("script-select")
                    .menu_max_h(px(MENU_HEIGHT)),
            )
            .child(panel);
        let preview = crate::chrome::column()
            .gap_2()
            .child(label(i18n::dialog(dialog_id::SCRIPT_SLIDE, "Preview:")))
            .child(self.render_preview(context));
        crate::chrome::row()
            .items_stretch()
            .gap_4()
            .child(settings)
            .child(preview)
            .into_any_element()
    }
}

/// Paints the preview of `elements` into `bounds` (`FUN_1400b8320`).
fn paint_preview(bounds: Bounds<Pixels>, elements: &[Element], window: &mut Window) {
    let at = |x: f32, y: f32| bounds.origin + point(px(x), px(y));
    let rectangle = |x: f32, y: f32, width: f32, height: f32| Bounds {
        origin: at(x, y),
        size: size(px(width), px(height)),
    };
    window.paint_quad(fill(bounds, rgb(PREVIEW_FILL)));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for lane in 0..=LANES {
            let color = if lane % 2 == 0 {
                LANE_LINES.0
            } else {
                LANE_LINES.1
            };
            window.paint_quad(fill(
                rectangle(
                    lane_x(lane as f32).round(),
                    0.0,
                    1.0,
                    f32::from(bounds.size.height),
                ),
                rgb(color),
            ));
        }
        window.paint_quad(fill(
            rectangle(
                PREVIEW_LEFT,
                PREVIEW_BOTTOM,
                PREVIEW_RIGHT - PREVIEW_LEFT,
                1.0,
            ),
            rgb(EDGE_LINES.0),
        ));
        window.paint_quad(fill(
            rectangle(PREVIEW_LEFT, PREVIEW_TOP, PREVIEW_RIGHT - PREVIEW_LEFT, 1.0),
            rgb(EDGE_LINES.1),
        ));
        let [first, .., last] = elements else { return };
        let lane =
            |element: &Element, share: f32| lane_x(element.x as f32 + share * element.width as f32);

        // GDI+ fills both polygons without smoothing. The body has a four-color linear gradient
        // from the last point's row to the first's, which GPUI's two-stop gradients cannot mix
        // in sRGB, so each row is filled in the color GDI+ gives its pixel centers.
        let height = f32::from(bounds.size.height) as i32;
        let body = outline(
            elements,
            |element| lane(element, 1.0),
            |element| lane(element, 0.0),
        );
        let (from, to) = (preview_y(last.tick), preview_y(first.tick));
        let center = outline(
            elements,
            |element| lane(element, 0.5) + CENTER_LINE,
            |element| lane(element, 0.5) - CENTER_LINE,
        );
        for (polygon, solid) in [(&body, None), (&center, Some(rgb(CENTER_FILL)))] {
            for row in 0..height {
                let color =
                    solid.unwrap_or_else(|| body_color(row as f32 + PIXEL_CENTER, from, to));
                for (left, right) in spans(polygon, row as f32 + PIXEL_CENTER) {
                    window.paint_quad(fill(
                        rectangle(left as f32, row as f32, (right - left) as f32, 1.0),
                        color,
                    ));
                }
            }
        }

        let paint_box = |window: &mut Window, element: &Element| {
            let width = (PREVIEW_RIGHT - PREVIEW_LEFT) * element.width as f32 / LANES as f32;
            let top = preview_y(element.tick).round() - BOX_ABOVE;
            window.paint_quad(quad(
                rectangle(lane(element, 0.0), top, width + 1.0, BOX_HEIGHT),
                px(BOX_RADIUS),
                rgb(BOX_COLORS.1),
                px(1.0),
                rgb(BOX_COLORS.0),
                gpui::BorderStyle::Solid,
            ));
        };
        paint_box(window, first);
        let share = MARK_SHARE[usize::try_from(first.width)
            .unwrap_or(0)
            .min(MARK_SHARE.len() - 1)];
        let mark_left = lane_x((1.0 - share) * first.width as f32 * 0.5 + first.x as f32).round();
        let mark_width = (PREVIEW_RIGHT - PREVIEW_LEFT) * first.width as f32 * share / LANES as f32;
        let mark_top = preview_y(first.tick).round() - MARK_ABOVE;
        window.paint_quad(fill(
            rectangle(mark_left, mark_top, mark_width, 1.0),
            rgb(MARK_FILL),
        ));
        paint_box(window, last);
    });
}

/// The columns of the row through `y` that `polygon` covers, as pairs of the first column and
/// the column past the last. GDI+'s alternate fill mode covers a pixel when its sample point
/// ([`PIXEL_CENTER`]) lies inside an odd number of edges.
fn spans(polygon: &[(f32, f32)], y: f32) -> Vec<(i32, i32)> {
    let edges = polygon.iter().zip(polygon.iter().cycle().skip(1));
    let mut crossings: Vec<f32> = edges
        .filter(|((_, y0), (_, y1))| (*y0 <= y) != (*y1 <= y))
        .map(|((x0, y0), (x1, y1))| x0 + (y - y0) * (x1 - x0) / (y1 - y0))
        .collect();
    crossings.sort_by(f32::total_cmp);
    let column = |x: f32| (x - PIXEL_CENTER).ceil() as i32;
    crossings
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[left, right]| (column(left), column(right)))
        .filter(|(left, right)| right > left)
        .collect()
}

impl Focusable for ScriptDialog {
    /// The script combo box, which has the focus when the dialog opens, or the dialog itself
    /// when there are no scripts.
    fn focus_handle(&self, context: &App) -> FocusHandle {
        if self.scripts.is_empty() {
            self.focus.clone()
        } else {
            self.script_box.focus_handle(context)
        }
    }
}

impl Render for ScriptDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let body = if self.scripts.is_empty() {
            let reload = Button::new("script-reload")
                .action()
                .icon(IconName::RotateCw)
                .label(reload())
                .on_click(context.listener(|this, _, window, context| this.reload(window, context)));
            crate::design::empty_state(
                IconName::ScrollText,
                NO_SCRIPTS,
                no_scripts_description(),
                Some(reload.into_any_element()),
            )
            .into_any_element()
        } else {
            self.render_body(context)
        };
        let footer = crate::chrome::footer()
            .child(
                Button::new("script-close")
                    .action()
                    .label(i18n::dialog(dialog_id::SCRIPT_SLIDE, "Close"))
                    .on_click(context.listener(|this, _, window, context| this.finish(false, window, context))),
            )
            .child(
                Button::new("script-insert")
                    .primary()
                    .action()
                    .label(i18n::dialog(dialog_id::SCRIPT_SLIDE, "Insert"))
                    .disabled(self.scripts.is_empty())
                    .on_click(context.listener(|this, _, window, context| this.finish(true, window, context))),
            );
        crate::chrome::column()
            .id("script-dialog")
            .gap_6()
            .type_body()
            .track_focus(&self.focus)
            .on_key_down(context.listener(Self::on_key_down))
            .child(body)
            .child(footer)
    }
}

impl Shell {
    /// Opens the Script SLIDE dialog as a modal over `window` with the script keyed `initial`
    /// selected, or the first one (`FUN_1400e05c0`). Without scripts it shows an empty state.
    pub(super) fn open_script_dialog(
        &mut self,
        initial: Option<&'static str>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let shell = context.entity().downgrade();
        let scripts = Rc::clone(&self.scripts);
        self.open_dialog(
            crate::design::DialogSpecification::modal(caption(), sizes::DIALOG_LG),
            window,
            context,
            |window, context| context.new(|context| ScriptDialog::new(shell, scripts, initial, window, context)),
        );
    }

    /// Adds the SLIDE through `elements` at the cursor on the current timeline as one undo step
    /// and selects its notes (`FUN_1400e05c0`). Fewer than two points add nothing; the original
    /// crashes there.
    fn insert_script_slide(&mut self, elements: &[Element]) {
        let points: Vec<SlidePoint> = elements
            .iter()
            .map(|element| SlidePoint {
                x: element.x,
                width: element.width,
                offset: element.tick,
            })
            .collect();
        let (cursor, timeline) = (self.cursor, self.timeline);
        let mut begin: Option<NotePath> = None;
        super::record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                begin = insert_slide_points(chart, &points, Tick(cursor), timeline);
            },
        );
        let Some(begin) = begin else { return };
        self.selection.clear();
        self.selection.insert(Object::Note(begin.clone()));
        for child in 0..points.len() - 1 {
            self.selection.insert(Object::Note(begin.child(child)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trackbar_keeps_its_position_in_range() {
        let track = Track {
            min: -15,
            max: 15,
            default: 0,
            power2: false,
        };
        assert_eq!(clamp_track(&track, -20), -15);
        assert_eq!(clamp_track(&track, 3), 3);
        assert_eq!(clamp_track(&track, 1000), 15);
        assert_eq!(
            clamp_track(
                &Track {
                    min: 5,
                    max: 1,
                    default: 0,
                    power2: false
                },
                3
            ),
            1
        );
    }

    #[test]
    fn a_field_takes_only_numbers_in_range() {
        assert_eq!(spin_value("12", 999), Some(12));
        assert_eq!(spin_value("1000", 999), None);
        assert_eq!(spin_value("", 999), None);
        assert_eq!(spin_value("1a", 999), None);
        assert_eq!(spin_step("998", 998, 999, 1), 999);
        assert_eq!(spin_step("999", 999, 999, 1), 999);
        // A field the control cannot read steps from its last position.
        assert_eq!(spin_step("abc", 999, 999, -1), 998);
        assert_eq!(spin_step("0", 0, 999, -1), 0);
    }

    #[test]
    fn combo_box_entries_carry_their_index() {
        let entries = choices(["4", "8", "16"]);
        assert_eq!(
            entries[2],
            Choice {
                index: 2,
                title: "16".into()
            }
        );
    }

    #[test]
    fn the_outline_stops_after_the_first_point_above_the_preview() {
        let element = |x, tick| Element { x, width: 2, tick };
        let elements = [
            element(0, 0),
            element(1, 480),
            element(2, 600),
            element(3, 960),
        ];
        let points = outline(&elements, |e| e.x as f32 + 10.0, |e| e.x as f32);
        let ys: Vec<f32> = points.iter().map(|&(_, y)| y).collect();
        assert_eq!(ys.len(), 6);
        assert_eq!(points[0], (10.0, PREVIEW_BOTTOM));
        assert_eq!(points[1], (11.0, PREVIEW_TOP));
        assert!(ys[2] < 0.0);
        assert_eq!(
            points[3..].iter().map(|&(x, _)| x).collect::<Vec<_>>(),
            [2.0, 1.0, 0.0]
        );
    }

    #[test]
    fn spans_cover_the_pixel_centers_inside_the_polygon() {
        let square = [(1.0, 0.0), (4.0, 0.0), (4.0, 3.0), (1.0, 3.0)];
        assert_eq!(spans(&square, 1.5), [(1, 4)]);
        assert_eq!(spans(&square, 3.5), []);
        // Two overlapping squares leave their overlap empty, as the alternate mode does.
        let twice = [
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 2.0),
            (2.0, 2.0),
            (2.0, 0.0),
            (6.0, 0.0),
            (6.0, 2.0),
            (0.0, 2.0),
        ];
        assert_eq!(spans(&twice, 1.0), [(0, 2), (4, 6)]);
    }

    #[test]
    fn the_body_gradient_mixes_srgb_values_like_gdi_plus() {
        // Zigzag's row 86 under Wine is 1e8aa4 over black, a quarter of the way to cyan; GDI+
        // rounds a level or two differently.
        let color = body_color(86.5, PREVIEW_TOP, PREVIEW_BOTTOM);
        let measured = [(color.r, 0x1e_u8), (color.g, 0x8a), (color.b, 0xa4)];
        assert!(
            measured.iter().all(
                |&(channel, level)| (channel * color.a * 255.0 - f32::from(level)).abs() <= 2.0
            )
        );
        assert_eq!(
            body_color(PREVIEW_TOP, PREVIEW_TOP, PREVIEW_BOTTOM),
            rgba(BODY_COLORS[0])
        );
        assert_eq!(body_color(10.0, 10.0, 10.0), rgba(BODY_COLORS[0]));
        assert_eq!(lane_x(16.0), PREVIEW_RIGHT);
        assert_eq!(preview_y(240), f32::midpoint(PREVIEW_TOP, PREVIEW_BOTTOM));
    }
}
