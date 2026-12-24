//! Dialog 585, "Insert curved scroll speed change event" (`CDialogInsertCurvedTimelineSpeedEvent`).
//!
//! Insert > Curved Scroll Speed Change Event (33058, `FUN_1400df9f0` case `0x8122`) opens it.
//! The canvas on the left draws the Bézier curve of the speed over one bar with its control
//! points A and B, which can be dragged (`FUN_14003b550`, `FUN_14003c400`). The Template list
//! sets A and B to an easing (`FUN_14003c870`), and every edit field takes part in the curve as
//! soon as it changes (`FUN_14003c6a0`). Insert sets the changes on the view's timeline from the
//! cursor on and selects them, as one undo step (`lumina_editing::curve`).
//!
//! The dialog is a large modal in the main window; the controls are native, and the
//! canvas follows the decompiled GDI+ calls.

// Rust guideline compliant 2026-11-28

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use crate::button::Button;
use crate::input::{Input, InputEvent, InputState, Step};
use crate::select::{Select, SelectState, Selected};
use gpui::{
    AnyElement, App, Bounds, ContentMask, DispatchPhase, Entity, FocusHandle, Focusable,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels,
    Point, Subscription, WeakEntity, Window, canvas, div, fill, point, prelude::*, px, quad,
    relative, rgba, size,
};
use lumina_editing::curve::{CurvePoint, DIVISION_RANGE, SpeedCurve, TEMPLATES};

use super::Shell;
use super::snap_dialog::wtoi;
use super::value_dialog::updown_value;
use crate::design::{DialogSpecification, TypeScale as _, radius, ui};
use crate::i18n::{self, dialog_id};

/// The dialog's caption, from template 585.
fn title() -> &'static str {
    i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "Insert curved scroll speed change event")
}

/// The static texts with their mnemonic marks (template 585), in the order of their rows.
const LABELS: [i18n::Text; 6] = [
    || i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "&Template:"),
    || i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "&Begin value:"),
    || i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "&A(X, Y):"),
    || i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "&B(X, Y):"),
    || i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "&End value:"),
    || i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "&Division:"),
];
/// The index in [`CurveDialog::edits`] of the Division field.
const DIVISION: usize = 6;
/// The indices in [`CurveDialog::edits`] of the fields before it.
mod edit_index {
    pub const BEGIN: usize = 0;
    pub const A_X: usize = 1;
    pub const A_Y: usize = 2;
    pub const B_X: usize = 3;
    pub const B_Y: usize = 4;
    pub const END: usize = 5;
}
/// Number of edit fields.
const EDIT_COUNT: usize = 7;
/// The control each static text's mnemonic gives the focus to, the one after it, as its place
/// in tab order: 0 for the Template list, else 1 + the index in [`CurveDialog::edits`].
const MNEMONICS: [(&str, usize); 6] = [("t", 0), ("b", 1), ("a", 2), ("b", 4), ("e", 6), ("d", 7)];
/// Width in pixels of the column of the labels and the fields; the canvas gets the rest.
const FIELDS_WIDTH: f32 = 288.0;
/// Share of a row's width the label takes.
const LABEL_SHARE: f32 = 0.4;
/// Height in pixels of the canvas.
const CANVAS_HEIGHT: f32 = 240.0;

/// The edit fields' text of a real value (`%.4f`, `FUN_14003bea0`).
const DECIMALS: usize = 4;

/// Margin of the curve's unit square inside the canvas (`DAT_140398794`, `DAT_1403986e8`).
const MARGIN: f32 = 30.0;
/// Half the side of a control point's square and of the press area around it
/// (`DAT_140398758`).
const HANDLE: f32 = 5.0;
/// The square's edges, the lines to the control points, the curve, the control points' fill
/// and outline, as RGBA (GDI+ ARGB `0x20ffffff`, `0x3fffffff`, `0xffffffff`, `0xa0ffffff`).
const GRID: u32 = 0xffff_ff20;
const GUIDE: u32 = 0xffff_ff3f;
const CURVE: u32 = 0xffff_ffff;
const HANDLE_FILL: u32 = 0xffff_ffa0;
/// Widths of the pens: the lines and the curve (`DAT_140398690`), and the control points'
/// outline (`DAT_140398620`).
const PEN: f32 = 2.0;
const HANDLE_PEN: f32 = 1.0;

/// The control point a drag on the canvas moves (`+0xb10`: 1 for A, 2 for B).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Handle {
    A,
    B,
}

/// The top left corner in the window and the size in pixels of the canvas's drawn area painted
/// at `bounds`, as [`paint_canvas`] measures it.
fn canvas_extent(bounds: Bounds<Pixels>) -> (Point<f32>, (f32, f32)) {
    let origin = Point {
        x: f32::from(bounds.origin.x),
        y: f32::from(bounds.origin.y),
    };
    (
        origin,
        (
            f32::from(bounds.size.width).floor(),
            f32::from(bounds.size.height).floor(),
        ),
    )
}

/// The number at the start of `text` as the C runtime's `_wtof` reads it: after white space, a
/// sign and a decimal number with an optional exponent, or `inf`, `infinity` or `nan`; 0 if
/// there is none. Hexadecimal numbers, which `_wtof` also reads, are read as 0.
fn wtof(text: &str) -> f64 {
    let text = text.trim_start();
    let bytes = text.as_bytes();
    let sign = usize::from(matches!(bytes.first(), Some(b'-' | b'+')));
    let digits = |from: usize| {
        bytes.get(from..).map_or(0, |rest| {
            rest.iter().take_while(|b| b.is_ascii_digit()).count()
        })
    };
    let whole = digits(sign);
    let mut end = sign + whole;
    let mut fraction = 0;
    if bytes.get(end) == Some(&b'.') {
        fraction = digits(end + 1);
        end += 1 + fraction;
    }
    if whole + fraction == 0 {
        let rest = text[sign..].to_ascii_lowercase();
        let negative = bytes.first() == Some(&b'-');
        let value = if rest.starts_with("inf") {
            f64::INFINITY
        } else if rest.starts_with("nan") {
            f64::NAN
        } else {
            return 0.0;
        };
        return if negative { -value } else { value };
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let signed = usize::from(matches!(bytes.get(end + 1), Some(b'-' | b'+')));
        let exponent = digits(end + 1 + signed);
        if exponent > 0 {
            end += 1 + signed + exponent;
        }
    }
    let number = &text[..end];
    // Rust does not read a lone trailing or leading point the way C does ("1." or "-.5").
    number
        .parse()
        .or_else(|_| number.replace('.', ".0").parse())
        .unwrap_or(0.0)
}

/// The text of a real value in an edit field.
fn shown(value: f64) -> String {
    format!("{value:.DECIMALS$}")
}

/// Where the point (`x`, `y`) of the unit square is on a canvas of `width` × `height`, as
/// `FUN_14003bcc0` and `FUN_14003b550` compute it.
fn to_canvas(point: CurvePoint, (width, height): (f32, f32)) -> (f32, f32) {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Margrete computes in floats and doubles as here"
    )]
    let (x, y) = (point.x as f32, point.y as f32);
    let (right, bottom) = (f64::from(width - MARGIN), f64::from(height - MARGIN));
    let margin = f64::from(MARGIN);
    #[expect(clippy::cast_possible_truncation, reason = "GDI+ takes floats")]
    let at = (
        (right * f64::from(x) + (1.0 - f64::from(x)) * margin) as f32,
        ((1.0 - f64::from(y)) * bottom + f64::from(y) * margin) as f32,
    );
    at
}

/// The point of the unit square under the canvas pixel `at` (`FUN_14003c400`); outside the
/// square it is outside 0..=1, which the dialog keeps.
fn from_canvas((x, y): (i32, i32), (width, height): (f32, f32)) -> CurvePoint {
    let margin = f64::from(MARGIN);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Margrete keeps the values as floats"
    )]
    let (px, py) = (
        ((f64::from(x) - margin) / (f64::from(width - MARGIN) - margin)) as f32,
        ((f64::from(y) - f64::from(height - MARGIN)) / (margin - f64::from(height - MARGIN)))
            as f32,
    );
    CurvePoint::new(f64::from(px), f64::from(py))
}

/// Whether the canvas pixel `at` is on the square of a control point drawn at `center`.
fn on_handle((x, y): (i32, i32), center: (f32, f32)) -> bool {
    #[expect(clippy::cast_precision_loss, reason = "canvas pixels are small")]
    let (x, y) = (x as f32, y as f32);
    let (left, top) = (center.0 - HANDLE, center.1 - HANDLE);
    (left..left + 2.0 * HANDLE).contains(&x) && (top..top + 2.0 * HANDLE).contains(&y)
}

/// Paints the canvas (`FUN_14003b550`): the unit square's edges, the lines from its corners to
/// the control points, the control points and the curve through the samples Insert sets.
fn paint_canvas(bounds: Bounds<Pixels>, curve: &SpeedCurve, window: &mut Window) {
    let (width, height) = (
        f32::from(bounds.size.width).floor(),
        f32::from(bounds.size.height).floor(),
    );
    let at = |(x, y): (f32, f32)| bounds.origin + point(px(x), px(y));
    let stroke = |window: &mut Window, points: &[(f32, f32)], width: f32, color: u32| {
        let mut builder = PathBuilder::stroke(px(width));
        for (index, &point) in points.iter().enumerate() {
            if index == 0 {
                builder.move_to(at(point));
            } else {
                builder.line_to(at(point));
            }
        }
        if let Ok(path) = builder.build() {
            window.paint_path(path, rgba(color));
        }
    };
    window.paint_quad(fill(bounds, ui().raised));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let (right, bottom) = (width - MARGIN, height - MARGIN);
        stroke(window, &[(MARGIN, 0.0), (MARGIN, height)], PEN, GRID);
        stroke(window, &[(right, 0.0), (right, height)], PEN, GRID);
        stroke(window, &[(0.0, MARGIN), (width, MARGIN)], PEN, GRID);
        stroke(window, &[(0.0, bottom), (width, bottom)], PEN, GRID);
        let (a, b) = (
            to_canvas(curve.a, (width, height)),
            to_canvas(curve.b, (width, height)),
        );
        stroke(window, &[(MARGIN, bottom), a], PEN, GUIDE);
        stroke(window, &[(right, MARGIN), b], PEN, GUIDE);
        for center in [a, b] {
            // GDI+ centers the outline on the square's circle; a quad's border lies inside it.
            let outer = HANDLE + HANDLE_PEN / 2.0;
            let origin = at((center.0 - outer, center.1 - outer));
            let circle = Bounds {
                origin,
                size: size(px(2.0 * outer), px(2.0 * outer)),
            };
            window.paint_quad(quad(
                circle,
                px(outer),
                rgba(HANDLE_FILL),
                px(HANDLE_PEN),
                rgba(CURVE),
                gpui::BorderStyle::Solid,
            ));
        }
        let samples: Vec<(f32, f32)> = curve
            .samples()
            .into_iter()
            .map(|point| to_canvas(point, (width, height)))
            .collect();
        stroke(window, &samples, PEN, CURVE);
    });
}

/// The select that holds the Template list.
type TemplateList = SelectState<&'static str>;

/// The dialog, a modal over the main window, which waits on it.
///
/// The Template list is native [`Select`], the edit fields its [`Input`], and Division a
/// numeric input whose stepper and Up and Down keys step it as the up-down control did. The
/// overlay host moves the focus with Tab and Shift+Tab.
pub(super) struct CurveDialog {
    shell: WeakEntity<Shell>,
    curve: SpeedCurve,
    template: Entity<TemplateList>,
    /// Begin, A's X and Y, B's X and Y, End and Division.
    edits: [Entity<InputState>; EDIT_COUNT],
    /// Position of the Division up-down control.
    position: i32,
    drag: Option<Handle>,
    /// Where the canvas was last painted, which presses and drags on it are measured from.
    canvas: Rc<Cell<Option<Bounds<Pixels>>>>,
    _subscriptions: Vec<Subscription>,
}

impl fmt::Debug for CurveDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CurveDialog")
            .field("curve", &self.curve)
            .field("position", &self.position)
            .field("drag", &self.drag)
            .finish_non_exhaustive()
    }
}

impl CurveDialog {
    fn new(shell: WeakEntity<Shell>, window: &mut Window, context: &mut Context<Self>) -> Self {
        let names: Vec<&'static str> = std::iter::once("")
            .chain(TEMPLATES.iter().map(|template| template.name))
            .collect();
        let template = context.new(|context| SelectState::new(names, Some(0), context));
        let edits: [Entity<InputState>; EDIT_COUNT] = std::array::from_fn(|index| {
            context.new(|context| {
                let field = InputState::new(window, context);
                // Division is `ES_NUMBER`: it takes only digits.
                if index == DIVISION {
                    field.validate(|text| text.chars().all(|c| c.is_ascii_digit()))
                } else {
                    field
                }
            })
        });
        let mut subscriptions = vec![
            context.subscribe_in(
                &template,
                window,
                |this, _, event: &Selected<&'static str>, window, context| {
                    let Selected(name) = event;
                    let names =
                        std::iter::once("").chain(TEMPLATES.iter().map(|template| template.name));
                    if let Some(index) = names.into_iter().position(|entry| entry == *name) {
                        this.choose_template(index, window, context);
                    }
                },
            ),
            context.subscribe_in(
                &edits[DIVISION],
                window,
                |this, _, action: &Step, window, context| {
                    this.step_division(if matches!(action, Step::Up) { 1 } else { -1 }, window, context);
                },
            ),
        ];
        subscriptions.extend(edits.iter().map(|edit| {
            context.subscribe_in(
                edit,
                window,
                |this, _, event: &InputEvent, window, context| match event {
                    InputEvent::Change => {
                        this.read_values(context);
                        context.notify();
                    }
                    InputEvent::PressEnter => this.finish(true, window, context),
                    _ => {}
                },
            )
        }));
        let dialog = Self {
            shell,
            curve: SpeedCurve::default(),
            template,
            edits,
            position: 0,
            drag: None,
            canvas: Rc::default(),
            _subscriptions: subscriptions,
        };
        dialog.show_values(window, context);
        dialog
    }

    /// Writes the values into the edit fields (`FUN_14003bea0`), which does not count as a change
    /// of them.
    fn show_values(&self, window: &mut Window, context: &mut App) {
        let curve = &self.curve;
        let texts = [
            shown(curve.begin),
            shown(curve.a.x),
            shown(curve.a.y),
            shown(curve.b.x),
            shown(curve.b.y),
            shown(curve.end),
            curve.division.to_string(),
        ];
        for (edit, text) in self.edits.iter().zip(texts) {
            edit.update(context, |edit, context| edit.set_value(text, window, context));
        }
    }

    /// Reads every edit field into the values after one of them changed (`FUN_14003c6a0`). The
    /// division is kept within [`DIVISION_RANGE`] but its field keeps its text.
    fn read_values(&mut self, context: &App) {
        let text = |index: usize| self.edits[index].read(context).value();
        let value = |index: usize| wtof(&text(index));
        self.curve = SpeedCurve {
            begin: value(edit_index::BEGIN),
            a: CurvePoint::new(value(edit_index::A_X), value(edit_index::A_Y)),
            b: CurvePoint::new(value(edit_index::B_X), value(edit_index::B_Y)),
            end: value(edit_index::END),
            division: wtoi(&text(DIVISION)).clamp(DIVISION_RANGE.0, DIVISION_RANGE.1),
        };
    }

    /// Takes the `index`th entry of the Template list (`FUN_14003c870`); the empty first entry
    /// changes nothing.
    fn choose_template(&mut self, index: usize, window: &mut Window, context: &mut Context<Self>) {
        if let Some(template) = index.checked_sub(1).and_then(|index| TEMPLATES.get(index)) {
            self.curve.a = template.a;
            self.curve.b = template.b;
            self.show_values(window, context);
            context.notify();
        }
    }

    /// Steps the Division up-down control by `by` within its range and writes its position into
    /// the field, which then changes the division. A field the control cannot read steps from
    /// its last position.
    fn step_division(&mut self, by: i32, window: &mut Window, context: &mut Context<Self>) {
        let edit = self.edits[DIVISION].clone();
        if let Some(value) = updown_value(&edit.read(context).value(), DIVISION_RANGE) {
            self.position = value;
        }
        self.position = (self.position + by).clamp(DIVISION_RANGE.0, DIVISION_RANGE.1);
        let text = self.position.to_string();
        edit.update(context, |edit, context| edit.set_value(text, window, context));
        self.read_values(context);
        context.notify();
    }

    /// Ends the dialog; with `insert`, sets the changes first (`FUN_14003c200`).
    fn finish(&mut self, insert: bool, window: &mut Window, context: &mut Context<Self>) {
        if insert {
            let curve = self.curve;
            self.shell
                .update(context, |shell, context| {
                    shell.insert_speed_curve(&curve);
                    context.notify();
                })
                .ok();
        }
        crate::design::close_dialog(window, context);
    }

    /// The place in tab order of the control with the focus, as [`MNEMONICS`] counts them.
    fn focused(&self, window: &Window, context: &App) -> Option<usize> {
        if self.template.focus_handle(context).contains_focused(window, context) {
            return Some(0);
        }
        self.edits
            .iter()
            .position(|edit| edit.focus_handle(context).is_focused(window))
            .map(|index| index + 1)
    }

    /// Gives the control at `place` in tab order the focus, with all of an edit field's text
    /// selected.
    fn focus_place(&self, place: usize, window: &mut Window, context: &mut App) {
        match place.checked_sub(1).and_then(|index| self.edits.get(index)) {
            Some(edit) => edit.update(context, |edit, context| {
                edit.focus(window, context);
                edit.select_all(window, context);
            }),
            None => window.focus(&self.template.focus_handle(context), context),
        }
    }

    /// Escape cancels; Alt and a static text's mnemonic focuses the control after it, and a
    /// repeated mnemonic the next control with the mark after the focused one.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        if key == "escape" {
            context.stop_propagation();
            self.finish(false, window, context);
            return;
        }
        if !keystroke.modifiers.alt || !MNEMONICS.iter().any(|&(mark, _)| mark == key) {
            return;
        }
        let from = self.focused(window, context);
        let marked = MNEMONICS
            .iter()
            .filter(|&&(mark, _)| mark == key)
            .map(|&(_, place)| place);
        let next = marked
            .clone()
            .find(|&place| from.is_none_or(|from| place > from))
            .or_else(|| marked.clone().next());
        if let Some(place) = next {
            context.stop_propagation();
            self.focus_place(place, window, context);
        }
    }

    /// A press on the canvas: starts dragging the control point under it, A before B
    /// (`FUN_14003c400`, `WM_LBUTTONDOWN`).
    fn press_canvas(&mut self, event: &MouseDownEvent, context: &mut Context<Self>) {
        let Some(bounds) = self.canvas.get() else {
            return;
        };
        let (origin, extent) = canvas_extent(bounds);
        let at = canvas_pixel(event.position, origin);
        let (a, b) = (
            to_canvas(self.curve.a, extent),
            to_canvas(self.curve.b, extent),
        );
        self.drag = if on_handle(at, a) {
            Some(Handle::A)
        } else if on_handle(at, b) {
            Some(Handle::B)
        } else {
            None
        };
        context.stop_propagation();
        context.notify();
    }

    /// Moves the dragged control point under the pointer (`WM_MOUSEMOVE`); the edit fields show
    /// it once the button is released.
    fn drag_to(&mut self, event: &MouseMoveEvent, context: &mut Context<Self>) {
        let Some(handle) = self.drag else { return };
        let Some(bounds) = self.canvas.get() else {
            return;
        };
        let (origin, extent) = canvas_extent(bounds);
        let point = from_canvas(canvas_pixel(event.position, origin), extent);
        match handle {
            Handle::A => self.curve.a = point,
            Handle::B => self.curve.b = point,
        }
        context.notify();
    }

    /// Ends a drag of a control point and shows the values in the edit fields (`WM_LBUTTONUP`).
    fn release(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if self.drag.take().is_some() {
            self.show_values(window, context);
            context.notify();
        }
    }

    /// The curve's canvas in its recessed well, with "> TIME >" centered under it.
    fn render_canvas(&self, context: &mut Context<Self>) -> impl IntoElement + use<> {
        let curve = self.curve;
        let painted = Rc::clone(&self.canvas);
        let this = context.entity().downgrade();
        let frame = div()
            .id("curve-canvas")
            .relative()
            .h(px(CANVAS_HEIGHT))
            .w_full()
            .rounded(px(radius::CARD))
            .overflow_hidden()
            .border_1()
            .border_color(ui().border)
            .bg(ui().raised)
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, (), window, _| {
                        painted.set(Some(bounds));
                        paint_canvas(bounds, &curve, window);
                        track_drag(&this, window);
                    },
                )
                .absolute()
                .inset_0()
                .size_auto(),
            )
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, event, _, context| this.press_canvas(event, context)),
            );
        let time = crate::chrome::row()
            .justify_center()
            .type_caption()
            .child(i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "> TIME >"));
        crate::chrome::column()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(frame)
            .child(time)
    }

    /// A row of the fields' column: the static text and the controls after it. Alt and the
    /// text's mnemonic letter still focus the controls ([`MNEMONICS`]).
    fn render_row(label: i18n::Text, controls: Vec<AnyElement>) -> impl IntoElement + use<> {
        crate::chrome::row()
            .w_full()
            .gap_2()
            .child(
                div()
                    .w(relative(LABEL_SHARE))
                    .flex_shrink_0()
                    .type_metadata()
                    .child(label().replace('&', "")),
            )
            .child(
                crate::chrome::row()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .children(controls),
            )
    }

    /// The edit field with `index` in [`Self::edits`], or an empty half row for `None`.
    fn render_edit(&self, index: Option<usize>) -> impl IntoElement + use<> {
        div().flex_1().min_w_0().children(index.map(|index| {
            match index {
                DIVISION => Input::number(&self.edits[index])
                    .tabular()
                    .into_any_element(),
                index => Input::new(&self.edits[index]).tabular().into_any_element(),
            }
        }))
    }

    /// The column of the Template list and the edit fields.
    fn render_fields(&self, context: &App) -> impl IntoElement + use<> {
        let edits = [
            [Some(edit_index::BEGIN), None],
            [Some(edit_index::A_X), Some(edit_index::A_Y)],
            [Some(edit_index::B_X), Some(edit_index::B_Y)],
            [Some(edit_index::END), None],
            [Some(DIVISION), None],
        ];
        let template = Self::render_row(
            LABELS[0],
            vec![Select::new(&self.template, context).into_any_element()],
        );
        let rows = LABELS[1..]
            .iter()
            .zip(edits)
            .map(|(&label, [left, right])| {
                Self::render_row(
                    label,
                    vec![
                        self.render_edit(left).into_any_element(),
                        self.render_edit(right).into_any_element(),
                    ],
                )
                .into_any_element()
            });
        crate::chrome::column()
            .w(px(FIELDS_WIDTH))
            .flex_shrink_0()
            .gap_2()
            .child(template)
            .children(rows.collect::<Vec<_>>())
    }
}

/// Follows a drag of a control point anywhere in the window, also outside the dialog, until
/// the button is released there (`SetCapture` in the original).
fn track_drag(dialog: &WeakEntity<CurveDialog>, window: &mut Window) {
    let moved = dialog.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, context| {
        if phase == DispatchPhase::Bubble {
            moved
                .update(context, |dialog, context| dialog.drag_to(event, context))
                .ok();
        }
    });
    let released = dialog.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, context| {
        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
            released
                .update(context, |dialog, context| dialog.release(window, context))
                .ok();
        }
    });
}

/// The canvas pixel under the window position `position`, truncated as Margrete's `(int)` casts
/// do.
fn canvas_pixel(position: Point<Pixels>, origin: Point<f32>) -> (i32, i32) {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Margrete truncates the position to an int"
    )]
    let at = (
        (f32::from(position.x) - origin.x) as i32,
        (f32::from(position.y) - origin.y) as i32,
    );
    at
}

impl Focusable for CurveDialog {
    fn focus_handle(&self, context: &App) -> FocusHandle {
        self.template.focus_handle(context)
    }
}

impl Render for CurveDialog {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let footer = crate::chrome::footer()
            .child(
                Button::new("curve-cancel")
                    .action()
                    .label(i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "Cancel"))
                    .on_click(context.listener(|this, _, window, context| this.finish(false, window, context))),
            )
            .child(
                Button::new("curve-insert")
                    .primary()
                    .action()
                    .label(i18n::dialog(dialog_id::CURVED_SCROLL_SPEED_EVENT, "Insert"))
                    .on_click(context.listener(|this, _, window, context| this.finish(true, window, context))),
            );
        let body = crate::chrome::row()
            .w_full()
            .items_start()
            .gap_5()
            .child(self.render_canvas(context))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .p_4()
                    .rounded(px(radius::OVERLAY))
                    .bg(ui().base)
                    .child(self.render_fields(context)),
            );
        crate::chrome::column()
            .id("curve-dialog")
            .gap_6()
            .type_body()
            .on_key_down(context.listener(Self::on_key_down))
            .child(body)
            .child(footer)
    }
}

impl Shell {
    /// Insert > Curved Scroll Speed Change Event: opens dialog 585 as a modal over `window`,
    /// which then waits on it.
    pub(super) fn open_curve_dialog(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let shell = context.entity().downgrade();
        self.open_dialog(
            DialogSpecification::modal(title(), crate::design::size::DIALOG_LG),
            window,
            context,
            |window, context| context.new(|context| CurveDialog::new(shell, window, context)),
        );
    }

    /// Sets the changes of `curve` on the view's timeline from the cursor on, as one step of the
    /// history, and selects them instead of the selection (`FUN_1400df9f0` case `0x8122`).
    fn insert_speed_curve(&mut self, curve: &SpeedCurve) {
        let (cursor, timeline) = (chunithm_charting::model::Tick(self.cursor), self.timeline);
        let mut inserted = lumina_editing::Selection::default();
        super::record(
            &mut self.history,
            &mut self.chart,
            &mut self.links,
            |chart| {
                inserted = lumina_editing::curve::insert(chart, cursor, timeline, curve);
            },
        );
        self.selection = inserted;
    }
}

#[cfg(test)]
mod tests {
    use super::{CurvePoint, from_canvas, on_handle, shown, to_canvas, wtof};

    #[test]
    fn wtof_reads_the_leading_number() {
        assert_eq!(wtof("0.4200"), 0.42);
        assert_eq!(wtof("  -1.5x"), -1.5);
        assert_eq!(wtof("1e2"), 100.0);
        assert_eq!(wtof("1e"), 1.0);
        assert_eq!(wtof("2.5E-1"), 0.25);
        assert_eq!(wtof("1."), 1.0);
        assert_eq!(wtof("-.5"), -0.5);
        assert_eq!(wtof("."), 0.0);
        assert_eq!(wtof("abc"), 0.0);
        assert_eq!(wtof("-INF"), f64::NEG_INFINITY);
        assert!(wtof("nan").is_nan());
    }

    #[test]
    fn values_show_four_decimals() {
        assert_eq!(shown(1.0), "1.0000");
        assert_eq!(shown(0.42), "0.4200");
        assert_eq!(shown(-0.25), "-0.2500");
    }

    #[test]
    fn the_unit_square_sits_inside_the_margin() {
        let extent = (336.0, 242.0);
        assert_eq!(to_canvas(CurvePoint::new(0.0, 0.0), extent), (30.0, 212.0));
        assert_eq!(to_canvas(CurvePoint::new(1.0, 1.0), extent), (306.0, 30.0));
        let back = from_canvas((168, 121), extent);
        assert_eq!((back.x, back.y), (0.5, 0.5));
        // Outside the square the point leaves 0..=1.
        assert!(from_canvas((0, 0), extent).y > 1.0);
    }

    #[test]
    fn a_handle_takes_the_presses_on_its_square() {
        assert!(on_handle((25, 207), (30.0, 212.0)));
        assert!(on_handle((34, 216), (30.0, 212.0)));
        assert!(!on_handle((35, 212), (30.0, 212.0)));
        assert!(!on_handle((24, 212), (30.0, 212.0)));
    }
}
