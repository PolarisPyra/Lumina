//! Dialog 585, "Insert curved scroll speed change event" (`CDialogInsertCurvedTimelineSpeedEvent`).
//!
//! Insert > Curved Scroll Speed Change Event (33058, `FUN_1400df9f0` case `0x8122`) opens it.
//! The canvas on the left draws the Bézier curve of the speed over one bar with its control
//! points A and B, which can be dragged (`FUN_14003b550`, `FUN_14003c400`). The Template list
//! sets A and B to an easing (`FUN_14003c870`), and every edit field takes part in the curve as
//! soon as it changes (`FUN_14003c6a0`). Insert sets the changes on the view's timeline from the
//! cursor on and selects them, as one undo step (`margrete_edit::curve`).
//!
//! The layout is the template's, in dialog units, with the controls the other dialogs measured
//! under Wine (`docs/rendering.md` §8); the canvas follows the decompiled GDI+ calls.

// Rust guideline compliant 2026-10-09

use gpui::{
    App, Bounds, ContentMask, FocusHandle, Focusable, FontWeight, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    PathBuilder, Pixels, Point, Size, WeakEntity, Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations,
    WindowKind, WindowOptions, canvas, div, fill, point, prelude::*, px, quad, rgb, rgba, size,
};
use margrete_edit::curve::{CurvePoint, DIVISION_RANGE, SpeedCurve, TEMPLATES};

use super::Shell;
use super::bookmark_dialog::mnemonic;
use super::menubar::{
    ACCENT_BORDER, HOVER_BG, INK_MUTED, INK_PRIMARY, PILL_BG, PRESSED_BG, SURFACE, SURFACE_BORDER, TRAY_BG, TRAY_BORDER,
    popup_shadow, runs,
};
use super::snap_dialog::{
    ARROW, BUTTON_SIZE, CAPTION, COMBO_ARROW, COMBO_HEIGHT, COMBO_TEXT, COMBO_WIDTH, DIALOG_RADIUS, Edit, LINE_SPACING,
    LIST_COLORS, LIST_ENTRY, LIST_HOT, dialog_frame, dlu_x, dlu_y, edit_line, render_caption, wtoi,
};
use super::value_dialog::{
    DOWN_ARROW, EDIT_FRAME, EDIT_LINE, EDIT_TEXT, UP_ARROW, UPDOWN_LINE, UPDOWN_OVERLAP, UPDOWN_WIDTH, updown_value,
};
use crate::i18n;

/// The dialog's caption, from template 585.
fn title() -> &'static str {
    i18n::dialog(585, "Insert curved scroll speed change event")
}

/// Size of the dialog's client area in dialog units.
const CLIENT: (i32, i32) = (409, 166);
/// Left, top, width and height in dialog units of the canvas (button 1132).
const CANVAS_AT: (i32, i32, i32, i32) = (12, 12, 192, 138);
/// Inset in pixels of the drawn area from the canvas window's edge, under its one-pixel
/// `MENU_BORDER` frame (measured under Wine, `research/wine/shots/curve-dialog.png`).
const CANVAS_INSET: f32 = 2.0;
/// Left, top and width in dialog units of the "> TIME >" text under the canvas, centered.
const TIME_AT: (i32, i32, i32) = (12, 150, 192);
/// Left, top and width in dialog units of the Template combo box (1032).
const COMBO_AT: (i32, i32, i32) = (216, 18, 180);
/// Left of the static texts, and the texts with their mnemonic marks (template 585) and tops.
const LABEL_LEFT: i32 = 216;
const LABELS: [(i18n::Text, i32); 6] = [
    (|| i18n::dialog(585, "&Template:"), 6),
    (|| i18n::dialog(585, "&Begin value:"), 36),
    (|| i18n::dialog(585, "&A(X, Y):"), 54),
    (|| i18n::dialog(585, "&B(X, Y):"), 72),
    (|| i18n::dialog(585, "&End value:"), 90),
    (|| i18n::dialog(585, "&Division:"), 108),
];
/// Width and height in dialog units of the edit fields.
const EDIT_SIZE: (i32, i32) = (42, 12);
/// Left and top in dialog units of the Insert (`IDOK`) and Cancel (`IDCANCEL`) buttons.
const INSERT_AT: (i32, i32) = (288, 144);
const CANCEL_AT: (i32, i32) = (348, 144);

/// The edit fields' text of a real value (`%.4f`, `FUN_14003bea0`).
const DECIMALS: usize = 4;

/// Margin of the curve's unit square inside the canvas (`DAT_140398794`, `DAT_1403986e8`).
const MARGIN: f32 = 30.0;
/// Half the side of a control point's square and of the press area around it
/// (`DAT_140398758`).
const HANDLE: f32 = 5.0;
/// Fill of the recessed curve preview canvas.
const CANVAS_FILL: u32 = TRAY_BG;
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

/// The controls of the dialog that take the focus, in tab order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Template,
    Begin,
    AX,
    AY,
    BX,
    BY,
    End,
    Division,
    Insert,
    Cancel,
    /// The canvas is a push button with a tab stop; how it shows the focus was not measured.
    Canvas,
}

impl Field {
    const ORDER: [Self; 11] = [
        Self::Template,
        Self::Begin,
        Self::AX,
        Self::AY,
        Self::BX,
        Self::BY,
        Self::End,
        Self::Division,
        Self::Insert,
        Self::Cancel,
        Self::Canvas,
    ];
    /// The edit fields in the order of [`CurveDialog::edits`], with their left and top in dialog
    /// units.
    const EDITS: [(Self, (i32, i32)); 7] = [
        (Self::Begin, (306, 36)),
        (Self::AX, (306, 54)),
        (Self::AY, (354, 54)),
        (Self::BX, (306, 72)),
        (Self::BY, (354, 72)),
        (Self::End, (306, 90)),
        (Self::Division, (306, 108)),
    ];
    /// The control each static text's mnemonic gives the focus to: the one after it.
    const MNEMONICS: [(&'static str, Self); 6] =
        [("t", Self::Template), ("b", Self::Begin), ("a", Self::AX), ("b", Self::BX), ("e", Self::End), ("d", Self::Division)];

    /// The next control in tab order, or the previous one if `back`.
    fn step(self, back: bool) -> Self {
        let index = Self::ORDER.iter().position(|&field| field == self).unwrap_or(0);
        let count = Self::ORDER.len();
        Self::ORDER[if back { (index + count - 1) % count } else { (index + 1) % count }]
    }

    /// The index of the edit field in [`CurveDialog::edits`].
    fn edit(self) -> Option<usize> {
        Self::EDITS.iter().position(|&(field, _)| field == self)
    }
}

/// The control point a drag on the canvas moves (`+0xb10`: 1 for A, 2 for B).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Handle {
    A,
    B,
}

/// Pixels of a rectangle in dialog units.
fn dlu_rect((left, top, width, height): (i32, i32, i32, i32)) -> (f32, f32, f32, f32) {
    (dlu_x(left), dlu_y(top), dlu_x(width), dlu_y(height))
}

/// Size of the dialog's client area in pixels.
fn client_size() -> Size<Pixels> {
    size(px(dlu_x(CLIENT.0)), px(dlu_y(CLIENT.1)))
}

/// The top left corner in the window and the size in pixels of the canvas's drawn area.
fn canvas_bounds() -> (Point<f32>, (f32, f32)) {
    let (left, top, width, height) = dlu_rect(CANVAS_AT);
    let inset = CANVAS_INSET;
    (Point { x: left + inset, y: CAPTION.0 + top + inset }, (width - 2.0 * inset, height - 2.0 * inset))
}

/// The number at the start of `text` as the C runtime's `_wtof` reads it: after white space, a
/// sign and a decimal number with an optional exponent, or `inf`, `infinity` or `nan`; 0 if
/// there is none. Hexadecimal numbers, which `_wtof` also reads, are read as 0.
fn wtof(text: &str) -> f64 {
    let text = text.trim_start();
    let bytes = text.as_bytes();
    let sign = usize::from(matches!(bytes.first(), Some(b'-' | b'+')));
    let digits = |from: usize| bytes.get(from..).map_or(0, |rest| rest.iter().take_while(|b| b.is_ascii_digit()).count());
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
    number.parse().or_else(|_| number.replace('.', ".0").parse()).unwrap_or(0.0)
}

/// The text of a real value in an edit field.
fn shown(value: f64) -> String {
    format!("{value:.DECIMALS$}")
}

/// Where the point (`x`, `y`) of the unit square is on a canvas of `width` × `height`, as
/// `FUN_14003bcc0` and `FUN_14003b550` compute it.
fn to_canvas(point: CurvePoint, (width, height): (f32, f32)) -> (f32, f32) {
    #[expect(clippy::cast_possible_truncation, reason = "Margrete computes in floats and doubles as here")]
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
    #[expect(clippy::cast_possible_truncation, reason = "Margrete keeps the values as floats")]
    let (px, py) = (
        ((f64::from(x) - margin) / (f64::from(width - MARGIN) - margin)) as f32,
        ((f64::from(y) - f64::from(height - MARGIN)) / (margin - f64::from(height - MARGIN))) as f32,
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
    let (width, height) = (f32::from(bounds.size.width).floor(), f32::from(bounds.size.height).floor());
    let at = |(x, y): (f32, f32)| bounds.origin + point(px(x), px(y));
    let stroke = |window: &mut Window, points: &[(f32, f32)], width: f32, color: u32| {
        let mut builder = PathBuilder::stroke(px(width));
        for (index, &point) in points.iter().enumerate() {
            if index == 0 { builder.move_to(at(point)) } else { builder.line_to(at(point)) }
        }
        if let Ok(path) = builder.build() {
            window.paint_path(path, rgba(color));
        }
    };
    window.paint_quad(fill(bounds, rgb(CANVAS_FILL)));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let (right, bottom) = (width - MARGIN, height - MARGIN);
        stroke(window, &[(MARGIN, 0.0), (MARGIN, height)], PEN, GRID);
        stroke(window, &[(right, 0.0), (right, height)], PEN, GRID);
        stroke(window, &[(0.0, MARGIN), (width, MARGIN)], PEN, GRID);
        stroke(window, &[(0.0, bottom), (width, bottom)], PEN, GRID);
        let (a, b) = (to_canvas(curve.a, (width, height)), to_canvas(curve.b, (width, height)));
        stroke(window, &[(MARGIN, bottom), a], PEN, GUIDE);
        stroke(window, &[(right, MARGIN), b], PEN, GUIDE);
        for center in [a, b] {
            // GDI+ centers the outline on the square's circle; a quad's border lies inside it.
            let outer = HANDLE + HANDLE_PEN / 2.0;
            let origin = at((center.0 - outer, center.1 - outer));
            let circle = Bounds { origin, size: size(px(2.0 * outer), px(2.0 * outer)) };
            window.paint_quad(quad(circle, px(outer), rgba(HANDLE_FILL), px(HANDLE_PEN), rgba(CURVE), gpui::BorderStyle::Solid));
        }
        let samples: Vec<(f32, f32)> = curve.samples().into_iter().map(|point| to_canvas(point, (width, height))).collect();
        stroke(window, &samples, PEN, CURVE);
    });
}

/// The dialog, in a window of its own that the main window waits on.
#[derive(Debug)]
pub(super) struct CurveDialog {
    shell: WeakEntity<Shell>,
    curve: SpeedCurve,
    /// The Template list's choice: 0 for its empty first entry, else 1 + the index in
    /// [`TEMPLATES`].
    template: usize,
    /// The open Template list and its entry under the pointer.
    list: Option<usize>,
    /// The edit fields in the order of [`Field::EDITS`].
    edits: [Edit; 7],
    /// Position of the Division up-down control.
    position: i32,
    drag: Option<Handle>,
    focused: Field,
    focus: FocusHandle,
}

impl CurveDialog {
    fn new(shell: WeakEntity<Shell>, cx: &mut Context<Self>) -> Self {
        let mut dialog = Self {
            shell,
            curve: SpeedCurve::default(),
            template: 0,
            list: None,
            edits: std::array::from_fn(|_| Edit::selected("")),
            position: 0,
            drag: None,
            focused: Field::Template,
            focus: cx.focus_handle(),
        };
        dialog.show_values();
        dialog
    }

    fn window_options(parent: Bounds<Pixels>) -> WindowOptions {
        let client = client_size();
        let size = size(client.width, px(CAPTION.0) + client.height);
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(title().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    /// Writes the values into the edit fields (`FUN_14003bea0`); `SetWindowText` leaves the caret
    /// at the start without a selection.
    fn show_values(&mut self) {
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
        for (edit, text) in self.edits.iter_mut().zip(texts) {
            *edit = Edit::selected(&text);
            edit.move_to(0, false);
        }
    }

    /// Reads every edit field into the values after one of them changed (`FUN_14003c6a0`). The
    /// division is kept within [`DIVISION_RANGE`] but its field keeps its text.
    fn read_values(&mut self) {
        let value = |index: usize| wtof(&self.edits[index].text);
        let curve = SpeedCurve {
            begin: value(0),
            a: CurvePoint::new(value(1), value(2)),
            b: CurvePoint::new(value(3), value(4)),
            end: value(5),
            division: wtoi(&self.edits[6].text).clamp(DIVISION_RANGE.0, DIVISION_RANGE.1),
        };
        self.curve = curve;
    }

    /// Takes the `index`th entry of the Template list (`FUN_14003c870`); the empty first entry
    /// changes nothing.
    fn choose_template(&mut self, index: usize) {
        self.template = index;
        if let Some(template) = index.checked_sub(1).and_then(|index| TEMPLATES.get(index)) {
            self.curve.a = template.a;
            self.curve.b = template.b;
            self.show_values();
        }
    }

    /// Steps the Division up-down control by `by` within its range and writes its position into
    /// the field, which then changes the division. A field the control cannot read steps from
    /// its last position.
    fn step_division(&mut self, by: i32) {
        let edit = &mut self.edits[6];
        if let Some(value) = updown_value(&edit.text, DIVISION_RANGE) {
            self.position = value;
        }
        self.position = (self.position + by).clamp(DIVISION_RANGE.0, DIVISION_RANGE.1);
        *edit = Edit::selected(&self.position.to_string());
        edit.move_to(0, false);
        self.read_values();
    }

    /// Ends the dialog; with `insert`, sets the changes first (`FUN_14003c200`).
    fn finish(&mut self, insert: bool, window: &mut Window, cx: &mut Context<Self>) {
        if insert {
            let curve = self.curve;
            self.shell
                .update(cx, |shell, cx| {
                    shell.insert_speed_curve(&curve);
                    cx.notify();
                })
                .ok();
        }
        window.remove_window();
    }

    /// Gives `field` the focus, with all of an edit field's text selected.
    fn focus_field(&mut self, field: Field) {
        self.focused = field;
        if let Some(index) = field.edit() {
            let edit = &mut self.edits[index];
            *edit = Edit::selected(&edit.text);
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let (key, shift, alt) = (keystroke.key.as_str(), keystroke.modifiers.shift, keystroke.modifiers.alt);
        if let Some(hot) = self.list {
            match key {
                "up" => self.list = Some(hot.saturating_sub(1)),
                "down" => self.list = Some((hot + 1).min(TEMPLATES.len())),
                "enter" => {
                    self.list = None;
                    self.choose_template(hot);
                }
                "escape" | "f4" => self.list = None,
                _ => return,
            }
            cx.notify();
            return;
        }
        let edit = self.focused.edit();
        match key {
            "tab" => self.focus_field(self.focused.step(shift)),
            _ if alt && Field::MNEMONICS.iter().any(|&(mark, _)| mark == key) => {
                // Repeated mnemonics go to the next control with the mark after the focused one.
                let order = |field: Field| Field::ORDER.iter().position(|&f| f == field).unwrap_or(0);
                let from = order(self.focused);
                let marked = Field::MNEMONICS.iter().filter(|&&(mark, _)| mark == key).map(|&(_, field)| field);
                let next = marked.clone().find(|&field| order(field) > from).or_else(|| marked.clone().next());
                if let Some(field) = next {
                    self.focus_field(field);
                }
            }
            "escape" => self.finish(false, window, cx),
            "enter" => match self.focused {
                Field::Cancel => self.finish(false, window, cx),
                // Enter presses the focused button; the canvas's press does nothing.
                Field::Canvas => {}
                _ => self.finish(true, window, cx),
            },
            "space" if matches!(self.focused, Field::Insert | Field::Cancel) => {
                self.finish(self.focused == Field::Insert, window, cx);
            }
            "f4" if self.focused == Field::Template => self.list = Some(self.template),
            "down" if alt && self.focused == Field::Template => self.list = Some(self.template),
            "up" | "down" if self.focused == Field::Template => {
                let index = if key == "up" { self.template.saturating_sub(1) } else { (self.template + 1).min(TEMPLATES.len()) };
                if index != self.template {
                    self.choose_template(index);
                }
            }
            _ if self.focused == Field::Template => {
                // A typed character selects the next entry that begins with it.
                let Some(typed) = keystroke.key_char.as_deref().filter(|typed| !typed.is_empty()) else { return };
                let typed = typed.to_lowercase();
                let count = TEMPLATES.len() + 1;
                let name = |index: usize| index.checked_sub(1).map_or("", |index| TEMPLATES[index].name).to_lowercase();
                if let Some(index) =
                    (1..=count).map(|step| (self.template + step) % count).find(|&index| name(index).starts_with(&typed))
                {
                    self.choose_template(index);
                }
            }
            // `UDS_ARROWKEYS`: the up-down control takes Up and Down from its buddy.
            "up" if self.focused == Field::Division => self.step_division(1),
            "down" if self.focused == Field::Division => self.step_division(-1),
            _ if edit.is_some() && !alt => {
                let Some(index) = edit else { return };
                let field = &mut self.edits[index];
                let before = field.text.clone();
                if !field.key(key, shift)
                    && let Some(typed) = keystroke.key_char.as_deref().filter(|_| !keystroke.modifiers.control)
                {
                    // Division is `ES_NUMBER`: it takes only digits.
                    if self.focused != Field::Division || typed.chars().all(|c| c.is_ascii_digit()) {
                        field.insert(typed);
                    }
                }
                if field.text != before {
                    self.read_values();
                }
            }
            _ => return,
        }
        cx.notify();
    }

    /// A press on the canvas: starts dragging the control point under it, A before B
    /// (`FUN_14003c400`, `WM_LBUTTONDOWN`).
    fn press_canvas(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        self.list = None;
        let (origin, extent) = canvas_bounds();
        let at = canvas_pixel(event.position, origin);
        let (a, b) = (to_canvas(self.curve.a, extent), to_canvas(self.curve.b, extent));
        self.drag = if on_handle(at, a) {
            Some(Handle::A)
        } else if on_handle(at, b) {
            Some(Handle::B)
        } else {
            None
        };
        cx.stop_propagation();
        cx.notify();
    }

    /// Moves the dragged control point under the pointer (`WM_MOUSEMOVE`); the edit fields show
    /// it once the button is released.
    fn drag_to(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(handle) = self.drag else { return };
        let (origin, extent) = canvas_bounds();
        let point = from_canvas(canvas_pixel(event.position, origin), extent);
        match handle {
            Handle::A => self.curve.a = point,
            Handle::B => self.curve.b = point,
        }
        cx.notify();
    }

    /// Ends a drag of a control point and shows the values in the edit fields (`WM_LBUTTONUP`).
    fn release(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            self.show_values();
            cx.notify();
        }
    }

    /// A recessed rounded edit field, highlighted when focused; Division's joins its up-down stepper.
    fn render_edit(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let (field, (left, top)) = Field::EDITS[index];
        let focused = self.focused == field;
        let border = if focused { EDIT_FRAME.0 } else { EDIT_FRAME.1 };
        let division = field == Field::Division;
        let width = dlu_x(EDIT_SIZE.0) - if division { UPDOWN_WIDTH } else { 0.0 };
        div()
            .id(("curve-edit", index))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(width))
            .h(px(dlu_y(EDIT_SIZE.1)))
            .when(division, |el| el.rounded_l(px(5.0)))
            .when(!division, |el| el.rounded(px(5.0)))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(TRAY_BG))
            .cursor_text()
            .overflow_hidden()
            .child(div().absolute().left(px(EDIT_TEXT)).top(px(EDIT_LINE.0)).child(edit_line(
                &self.edits[index],
                focused,
                EDIT_LINE.1,
            )))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.list = None;
                    this.focused = field;
                    let edit = &mut this.edits[index];
                    let end = edit.text.chars().count();
                    edit.move_to(end, false);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// The Division up-down control at the right end of its edit field.
    fn render_updown(cx: &mut Context<Self>) -> impl IntoElement {
        let (_, (left, top)) = Field::EDITS[6];
        let (left, top, height) =
            (dlu_x(left) + dlu_x(EDIT_SIZE.0) - UPDOWN_WIDTH - UPDOWN_OVERLAP, dlu_y(top), dlu_y(EDIT_SIZE.1));
        div()
            .id("curve-updown")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(UPDOWN_WIDTH))
            .h(px(height))
            .rounded_r(px(5.0))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .bg(rgb(PILL_BG))
            .hover(|d| d.bg(rgb(HOVER_BG)))
            .cursor_pointer()
            .child(div().absolute().left_0().right_0().top(px(UPDOWN_LINE.0)).h(px(1.0)).bg(rgb(TRAY_BORDER)))
            .children(runs(&UP_ARROW, rgb(INK_MUTED)))
            .children(runs(&DOWN_ARROW, rgb(INK_MUTED)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let up = f32::from(event.position.y) - CAPTION.0 - top < UPDOWN_LINE.0 + 1.0;
                    this.list = None;
                    this.step_division(if up { 1 } else { -1 });
                    this.focused = Field::Division;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// The Template combo box, styled as a dark recessed control with accent border while focused.
    fn render_combo(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (left, top, width) = (dlu_x(COMBO_AT.0), dlu_y(COMBO_AT.1), dlu_x(COMBO_AT.2));
        let focused = self.focused == Field::Template;
        let name = self.template.checked_sub(1).map_or("", |index| TEMPLATES[index].name);
        // The arrow keeps its distance from the right end that the snap dialog's combo boxes
        // were measured with.
        let arrow_left = width - (dlu_x(COMBO_WIDTH) - COMBO_ARROW.0);
        div()
            .id("curve-combo")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(COMBO_HEIGHT))
            .rounded(px(5.0))
            .border_1()
            .border_color(rgb(if focused { ACCENT_BORDER } else { SURFACE_BORDER }))
            .bg(rgb(if focused { HOVER_BG } else { TRAY_BG }))
            .hover(|d| d.bg(rgb(HOVER_BG)))
            .cursor_pointer()
            .child(div().absolute().left(px(COMBO_TEXT.1)).top_0().bottom_0().flex().items_center().child(name))
            .child(div().absolute().left(px(arrow_left)).top(px(COMBO_ARROW.1)).children(runs(&ARROW, rgb(INK_MUTED))))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.focused = Field::Template;
                    this.list = if this.list.is_some() { None } else { Some(this.template) };
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// The open Template list under its combo box: the entry under the pointer is
    /// highlighted, and a click on an entry chooses it.
    fn render_list(hot: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let (border, fill, text) = LIST_COLORS;
        let names = std::iter::once("").chain(TEMPLATES.iter().map(|template| template.name));
        let entries = names.enumerate().map(|(index, name)| {
            div()
                .id(("curve-entry", index))
                .h(px(LIST_ENTRY.0))
                .pl(px(LIST_ENTRY.1))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .cursor_pointer()
                .when(index == hot, |entry| entry.bg(rgb(LIST_HOT.0)).text_color(rgb(LIST_HOT.1)))
                .child(name)
                .on_hover(cx.listener(move |this, &entered, _, cx| {
                    if let Some(open) = this.list.as_mut().filter(|_| entered) {
                        *open = index;
                        cx.notify();
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.list = None;
                        this.choose_template(index);
                        cx.notify();
                    }),
                )
        });
        div()
            .id("curve-list")
            .absolute()
            .left(px(dlu_x(COMBO_AT.0)))
            .top(px(CAPTION.0 + dlu_y(COMBO_AT.1) + COMBO_HEIGHT + 2.0))
            .w(px(dlu_x(COMBO_AT.2)))
            .rounded(px(6.0))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(fill))
            .text_color(rgb(text))
            .shadow(popup_shadow())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(entries)
    }

    /// A push button with the unified modern dialog style.
    fn render_button(field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let ((left, top), label) = if field == Field::Insert {
            (INSERT_AT, i18n::dialog(585, "Insert"))
        } else {
            (CANCEL_AT, i18n::dialog(585, "Cancel"))
        };
        div()
            .id(("curve-button", field as usize))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(BUTTON_SIZE.0)))
            .h(px(dlu_y(BUTTON_SIZE.1)))
            .rounded(px(6.0))
            .border_1()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .bg(rgb(PILL_BG))
            .border_color(rgb(SURFACE_BORDER))
            .text_color(rgb(INK_PRIMARY))
            .font_weight(FontWeight::MEDIUM)
            .hover(|b| b.bg(rgb(HOVER_BG)).border_color(rgb(ACCENT_BORDER)))
            .active(|button| button.bg(rgb(PRESSED_BG)))
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.list = None;
                    this.focused = field;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.finish(field == Field::Insert, window, cx)))
    }
}

/// The canvas pixel under the window position `position`, truncated as Margrete's `(int)` casts
/// do.
fn canvas_pixel(position: Point<Pixels>, origin: Point<f32>) -> (i32, i32) {
    #[expect(clippy::cast_possible_truncation, reason = "Margrete truncates the position to an int")]
    let at = ((f32::from(position.x) - origin.x) as i32, (f32::from(position.y) - origin.y) as i32);
    at
}

impl Focusable for CurveDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for CurveDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = LABELS.iter().map(|&(text, top)| {
            div()
                .absolute()
                .left(px(dlu_x(LABEL_LEFT)))
                .top(px(dlu_y(top)))
                .line_height(px(LINE_SPACING))
                .text_color(rgb(INK_MUTED))
                .child(mnemonic(text()))
        });
        let (left, top, width, height) = dlu_rect(CANVAS_AT);
        let curve = self.curve;
        let canvas_box = div()
            .id("curve-canvas")
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(height))
            .rounded(px(6.0))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(TRAY_BORDER))
            .bg(rgb(CANVAS_FILL))
            .child(
                canvas(|_, _, _| {}, move |bounds, (), window, _| paint_canvas(bounds, &curve, window))
                    .absolute()
                    .inset(px(CANVAS_INSET - 1.0))
                    .size_auto(),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(|this, event, _, cx| this.press_canvas(event, cx)));
        let time = div()
            .absolute()
            .left(px(dlu_x(TIME_AT.0)))
            .top(px(dlu_y(TIME_AT.1)))
            .w(px(dlu_x(TIME_AT.2)))
            .line_height(px(LINE_SPACING))
            .text_color(rgb(INK_MUTED))
            .flex()
            .justify_center()
            .child(i18n::dialog(585, "> TIME >"));
        let client = div()
            .relative()
            .w(client_size().width)
            .h(client_size().height)
            .rounded_b(px(DIALOG_RADIUS))
            .bg(rgb(SURFACE))
            .child(canvas_box)
            .child(time)
            .children(labels)
            .child(self.render_combo(cx))
            .children((0..Field::EDITS.len()).map(|index| self.render_edit(index, cx).into_any_element()))
            .child(Self::render_updown(cx))
            .child(Self::render_button(Field::Insert, cx))
            .child(Self::render_button(Field::Cancel, cx));
        div()
            .id("curve-dialog")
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
            // A press anywhere else in the window closes the open list, which takes the mouse.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.list = None;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event, _, cx| this.drag_to(event, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.release(cx)))
            .child(render_caption(title(), |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .child(dialog_frame())
            .children(self.list.map(|hot| Self::render_list(hot, cx)))
    }
}

impl Shell {
    /// Insert > Curved Scroll Speed Change Event: opens dialog 585 centered on `window`, which
    /// then waits on it.
    pub(super) fn open_curve_dialog(&mut self, window: &Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let opened = cx.open_window(CurveDialog::window_options(window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| CurveDialog::new(shell, cx));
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

    /// Sets the changes of `curve` on the view's timeline from the cursor on, as one step of the
    /// history, and selects them instead of the selection (`FUN_1400df9f0` case `0x8122`).
    fn insert_speed_curve(&mut self, curve: &SpeedCurve) {
        let (cursor, timeline) = (margrete_model::Tick(self.cursor), self.timeline);
        let mut inserted = margrete_edit::Selection::default();
        super::record(&mut self.history, &mut self.chart, &mut self.links, |chart| {
            inserted = margrete_edit::curve::insert(chart, cursor, timeline, curve);
        });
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
