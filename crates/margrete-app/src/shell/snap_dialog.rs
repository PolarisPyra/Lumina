//! The three dialogs that ask for a fraction in two combo boxes, one over the other.
//!
//! - Dialog 319, "Snap grid interval" (`CDialogCustomSnapTick`), which Custom in the Division
//!   list opens, asks for the snap as a fraction of a whole note: a numerator typed or picked
//!   from 1 to 16 over a denominator picked from a fixed list. Confirm sets the snap to
//!   numerator × 1920 / denominator (`FUN_1400e9fc0`).
//! - Dialog 317, "Insert time signature event" (`CDialogInsertBeatEvent`), which Insert > Time
//!   Signature Event opens, asks for a time signature; both combo boxes can be typed in. Confirm
//!   sets it from the bar of the cursor on (`FUN_1400df9f0`).
//! - Dialog 571, "AIR-CRUSH interval", which AIR-CRUSH interval in the attribute popup opens,
//!   asks for the interval of an AIR-CRUSH's judgments: the fraction of dialog 319 under the
//!   radio button Custom, or Head only, or No puts (`FUN_140004ed0`, `FUN_140005220`).
//!
//! The templates of 319 and 317 differ only in their texts; 571 puts the same combo boxes beside
//! three radio buttons. The layout is the template's, in dialog units; the colors were measured
//! on the original running under Wine (`docs/rendering.md` §8).

// Rust guideline compliant 2026-10-09


use gpui::{
    App, Bounds, Div, FocusHandle, Focusable, KeyDownEvent, MouseButton, Pixels, Point, PromptLevel, Size, Stateful, WeakEntity,
    Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, point, prelude::*, px,
    rgb, size,
};
use margrete_edit::{NotePath, attributes, events};
use margrete_model::{CRUSH_HEAD_ONLY, TICKS_PER_BAR, Tick, TimeSignature};

use super::Shell;
use super::bookmark_dialog::mnemonic;
use super::menubar::{BAR, MENU_BORDER, TEXT, frame, runs};
use crate::i18n;

/// Titles of the dialogs (templates 319 and 317).
/// Texts of the dialogs' static controls, and their heights in dialog units.
const SNAP_PROMPT_HEIGHT: i32 = 33;
const BEAT_PROMPT_HEIGHT: i32 = 21;
/// What Confirm in dialog 317 shows when either number is below 1: string 425 with its `%1`
/// filled with "1" (`FUN_14003a110`).
const BEAT_TOO_SMALL: u16 = 425;

/// Horizontal and vertical dialog base units of the dialog's font: a dialog unit is a quarter
/// of the first and an eighth of the second, in pixels. Measured under Wine, where every
/// control of the template lands on these.
pub(super) const BASE_UNITS: (i32, i32) = (7, 14);
/// Size of the client area of dialogs 319 and 317, and of dialog 571, in dialog units.
const CLIENT: (i32, i32) = (205, 76);
const CRUSH_CLIENT: (i32, i32) = (181, 124);
/// Left, top and width in dialog units of the static text.
const PROMPT_AT: (i32, i32, i32) = (12, 15, 72);
/// Left and top in dialog units of the numerator (1004) and denominator (1005) combo boxes, and
/// their width.
const NUMERATOR_AT: (i32, i32) = (109, 12);
const DENOMINATOR_AT: (i32, i32) = (109, 33);
pub(super) const COMBO_WIDTH: i32 = 48;
/// Left, top and width in dialog units of the etched line between the combo boxes.
const LINE_AT: (i32, i32, i32) = (96, 27, 73);
/// Left and top in dialog units of the Confirm (`IDOK`) and Cancel (`IDCANCEL`) buttons, and
/// their width and height.
const CONFIRM_AT: (i32, i32) = (90, 54);
const CANCEL_AT: (i32, i32) = (144, 54);
/// The same in dialog 571.
const CRUSH_CONFIRM_AT: (i32, i32) = (66, 102);
const CRUSH_CANCEL_AT: (i32, i32) = (120, 102);
/// The radio buttons of dialog 571 (1099, 1100, 1101): label, and left, top and width in dialog
/// units; all are 10 high.
const RADIOS: [(Choice, i18n::Text, (i32, i32, i32)); 3] = [
    (Choice::Custom, || i18n::dialog(571, "&Custom"), (12, 12, 78)),
    (Choice::HeadOnly, || i18n::dialog(571, "&Head only"), (12, 60, 162)),
    (Choice::NoPuts, || i18n::dialog(571, "&No puts"), (12, 78, 162)),
];
const RADIO_HEIGHT: i32 = 10;
pub(super) const BUTTON_SIZE: (i32, i32) = (50, 14);

/// Height of the caption Margrete draws itself (`CMargreteCustomWndFrame`), and the space left of
/// its title.
pub(super) const CAPTION: (f32, f32) = (22.0, 4.0);
/// Where the caption's close glyph is, from the right edge of the window and from its top, and
/// the size of the square around it that takes clicks; the square was not measured.
const CLOSE_GLYPH: (f32, f32) = (18.0, 5.0);
const CLOSE_BUTTON: f32 = 22.0;
/// Width and height of the close glyph.
const CLOSE_GLYPH_SIZE: f32 = 12.0;
/// Runs of the close glyph's solid pixels and of its smoothed edge, and their colors.
const CLOSE_CORE: [(u8, u8, u8); 18] = [
    (1, 1, 1),
    (10, 1, 1),
    (2, 2, 1),
    (9, 2, 1),
    (3, 3, 1),
    (8, 3, 1),
    (4, 4, 1),
    (7, 4, 1),
    (5, 5, 2),
    (5, 6, 2),
    (4, 7, 1),
    (7, 7, 1),
    (3, 8, 1),
    (8, 8, 1),
    (2, 9, 1),
    (9, 9, 1),
    (1, 10, 1),
    (10, 10, 1),
];
const CLOSE_EDGE: [(u8, u8, u8); 30] = [
    (2, 1, 1),
    (9, 1, 1),
    (1, 2, 1),
    (3, 2, 1),
    (8, 2, 1),
    (10, 2, 1),
    (2, 3, 1),
    (4, 3, 1),
    (7, 3, 1),
    (9, 3, 1),
    (3, 4, 1),
    (5, 4, 2),
    (8, 4, 1),
    (4, 5, 1),
    (7, 5, 1),
    (4, 6, 1),
    (7, 6, 1),
    (3, 7, 1),
    (5, 7, 2),
    (8, 7, 1),
    (2, 8, 1),
    (4, 8, 1),
    (7, 8, 1),
    (9, 8, 1),
    (1, 9, 1),
    (3, 9, 1),
    (8, 9, 1),
    (10, 9, 1),
    (2, 10, 1),
    (9, 10, 1),
];
const CLOSE_COLORS: (u32, u32) = (0xfa_fafa, 0x78_7878);
/// Height of a closed combo box in pixels; Windows sizes it from the font, not the template.
pub(super) const COMBO_HEIGHT: f32 = 22.0;
/// Space left of the text of the numerator's edit field and of the denominator's text, and the
/// top and height of the edit field's selection.
pub(super) const COMBO_TEXT: (f32, f32) = (6.0, 3.0);
pub(super) const EDIT_LINE: (f32, f32) = (3.0, 13.0);
/// Width of the part of the numerator's combo box at its right end that opens its list.
pub(super) const DROP_BUTTON: f32 = 17.0;
/// Where the arrow of a combo box is, from its top left corner.
pub(super) const COMBO_ARROW: (f32, f32) = (71.0, 10.0);
/// Height of the etched line.
const LINE_HEIGHT: f32 = 2.0;
/// Where the box of a radio button is, from the left of the button, and its size; it is centered
/// vertically, rounded down. The space left of the label.
const RADIO_BOX: (f32, f32) = (2.0, 13.0);
const RADIO_LABEL: f32 = 20.0;
/// Runs of the dot of the checked radio button, from the box's top left corner.
const RADIO_DOT: [(u8, u8, u8); 5] = [(5, 4, 3), (4, 5, 5), (4, 6, 5), (4, 7, 5), (5, 8, 3)];
/// Width of the frame of the default button and of a combo box with the focus.
pub(super) const THICK: f32 = 2.0;
/// Line spacing of the static text, measured under Wine, whose substitute for Segoe UI is
/// smaller than the font the port draws with.
pub(super) const LINE_SPACING: f32 = 14.0;
/// Height of an entry of a drop-down list and the space left of its text; the list has a
/// border of a pixel.
pub(super) const LIST_ENTRY: (f32, f32) = (14.0, 1.0);

/// Fill of the combo boxes and buttons.
pub(super) const FIELD: u32 = 0x38_3838;
/// Frame and fill of a combo box with the focus and of the default button, and the fill of a
/// button under the pointer.
pub(super) const FOCUS: (u32, u32) = (0x70_7070, 0x4d_4d4d);
/// The etched line.
const LINE: u32 = 0x6a_6a6a;
/// Text and arrow of a disabled combo box, which is filled like the dialog.
const DISABLED: (u32, u32) = (0x6a_6a6a, TEXT.2);
/// Fill and text of the selection of the edit field, and its caret.
pub(super) const SELECTION: (u32, u32) = (0x30_96fa, 0xff_ffff);
pub(super) const CARET: u32 = 0xc7_c7c7;
/// Border, fill and text of a drop-down list, and the fill and text of its entry under the
/// pointer.
pub(super) const LIST_COLORS: (u32, u32, u32) = (0x9e_9e9e, 0x38_3838, 0xd6_d6d6);
pub(super) const LIST_HOT: (u32, u32) = (0x30_96fa, 0xff_ffff);

/// Runs of the arrow of a combo box.
pub(super) const ARROW: [(u8, u8, u8); 3] = [(0, 0, 5), (1, 1, 3), (2, 2, 1)];

/// Entries of the numerator's list, 1 to 16 (`FUN_1400399e0`, `FUN_140039f00`).
const NUMERATORS: [&str; 16] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16"];
/// Entries of the denominator's list (`FUN_1400399e0`). Margrete marks some with an asterisk;
/// the number is read up to it.
const DENOMINATORS: [&str; 20] = [
    "1", "2", "3", "4", "8", "12", "16", "24", "32", "48", "64", "96", "128", "192", "240 *", "384", "480 *", "640 *", "960 *",
    "1920 *",
];
/// Entries of dialog 317's denominator list (`FUN_140039f00`).
const BEAT_DENOMINATORS: [&str; 16] =
    ["1", "2", "3", "4", "8", "12", "16", "24", "32", "48", "64", "96", "128", "192", "384", "480"];
/// The numerators and the denominators the dialogs open with (`FUN_1400e9fc0`; dialog 317's
/// constructor `FUN_140039d40` sets 4/4, which `FUN_140039f00` selects in the lists).
const SNAP_FIRST: (&str, &str) = ("1", "4");
const BEAT_FIRST: (&str, &str) = ("4", "4");

/// Pixels of `units` horizontal dialog units, rounded to the nearest as `MapDialogRect` does.
pub(super) fn dlu_x(units: i32) -> f32 {
    ((units * BASE_UNITS.0 * 2 + 4) / 8) as f32
}

/// Pixels of `units` vertical dialog units, rounded to the nearest.
pub(super) fn dlu_y(units: i32) -> f32 {
    ((units * BASE_UNITS.1 * 2 + 8) / 16) as f32
}

/// Size of the client area of the dialog of `kind` in pixels.
fn client_size(kind: Kind) -> Size<Pixels> {
    let (width, height) = if kind == Kind::AirCrushInterval { CRUSH_CLIENT } else { CLIENT };
    size(px(dlu_x(width)), px(dlu_y(height)))
}

/// Size of the window of the dialog of `kind`: the caption and the client area, and while the
/// list of `field` with `entries` entries is open, the space down to the bottom of the list.
fn window_size(kind: Kind, list: Option<(Field, usize)>) -> Size<Pixels> {
    let client = client_size(kind);
    let below = list
        .map_or(client.height, |(field, entries)| field.combo_at().y + px(COMBO_HEIGHT + entries as f32 * LIST_ENTRY.0 + 2.0));
    size(client.width, px(CAPTION.0) + client.height.max(below))
}

/// The number at the start of `text`, as `_wtoi` reads it: after white space, an optional sign
/// and the digits up to the first other character, clamped to the range of an `i32`; 0 if
/// there are no digits.
pub(super) fn wtoi(text: &str) -> i32 {
    let text = text.trim_start();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let value = digits
        .chars()
        .map_while(|c| c.to_digit(10))
        .fold(0_i64, |value, digit| (value * 10 + i64::from(digit)).min(i64::from(i32::MAX) + 1));
    let value = if negative { -value } else { value };
    i32::try_from(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0)
}

/// The value Confirm stores for the text of a combo box: its number if that is at least 1,
/// else 0 (`FUN_140039c30`).
fn field_value(text: &str) -> i32 {
    wtoi(text).max(0)
}

/// The snap `numerator` × 1920 / `denominator` gives, in 32-bit arithmetic as Margrete computes
/// it (`FUN_1400e9fc0`). A numerator of 0 gives a snap of 0; the denominators are never 0.
pub(super) fn snap_of(numerator: &str, denominator: &str) -> i32 {
    field_value(numerator).wrapping_mul(TICKS_PER_BAR).checked_div(field_value(denominator)).unwrap_or(0)
}

/// The AIR-CRUSH interval dialog 571's numerator and denominator for `interval`, or for `snap`
/// when the interval is Head only or No puts (`FUN_140004ed0`).
///
/// The value is reduced to a fraction of a whole note with Euclid's algorithm in 32-bit
/// arithmetic; a whole note or a half note is shown in quarters. The numerator is set as text,
/// the denominator selects the first entry of the list that begins with it, and none if no entry
/// does: an interval of 384 gives 5, which shows an empty denominator.
fn crush_fraction(interval: i32, snap: i32) -> (Choice, String, String) {
    let (choice, value) = match interval {
        CRUSH_HEAD_ONLY => (Choice::HeadOnly, snap),
        0 => (Choice::NoPuts, snap),
        interval => (Choice::Custom, interval),
    };
    let whole = f64::from(TICKS_PER_BAR);
    #[expect(clippy::cast_possible_truncation, reason = "Margrete truncates the double it rounds the value through")]
    let value = ((f64::from(value) / whole) * whole).floor() as i32;
    let (numerator, denominator) = if value == 0 {
        // Margrete leaves the numerator uninitialized here; the port shows 0.
        (0, 4)
    } else {
        let (mut a, mut b) = (value.max(TICKS_PER_BAR), value.min(TICKS_PER_BAR));
        let mut rest = a.wrapping_rem(b);
        while rest != 0 {
            let next = a.wrapping_rem(b);
            rest = b.wrapping_rem(next);
            a = b;
            b = next;
        }
        let divisor = match TICKS_PER_BAR.wrapping_div(b) {
            1 => b / 4,
            2 => b / 2,
            _ => b,
        };
        (value.wrapping_div(divisor), TICKS_PER_BAR.wrapping_div(divisor))
    };
    let denominator = denominator.to_string();
    let shown = DENOMINATORS.iter().find(|entry| entry.starts_with(&denominator)).copied().unwrap_or_default();
    (choice, numerator.to_string(), shown.to_owned())
}

/// The interval Confirm in dialog 571 stores for `choice` and the texts of the combo boxes,
/// numerator × 1920 / denominator for Custom (`FUN_140005220`). `None` for a denominator of 0,
/// where Margrete divides by zero and crashes.
fn crush_interval(choice: Choice, numerator: &str, denominator: &str) -> Option<i32> {
    match choice {
        Choice::Custom => field_value(numerator).wrapping_mul(TICKS_PER_BAR).checked_div(field_value(denominator)),
        Choice::HeadOnly => Some(CRUSH_HEAD_ONLY),
        Choice::NoPuts => Some(0),
    }
}

/// Which of the three dialogs it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// Snap grid interval (319).
    Snap,
    /// Insert time signature event (317).
    TimeSignature,
    /// AIR-CRUSH interval (571).
    AirCrushInterval,
}

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Snap => i18n::dialog(319, "Snap grid interval"),
            Self::TimeSignature => i18n::dialog(317, "Insert time signature event"),
            Self::AirCrushInterval => i18n::dialog(571, "AIR-CRUSH interval"),
        }
    }

    /// The text of the static control and its height in dialog units; dialog 571 has none.
    fn prompt(self) -> Option<(&'static str, i32)> {
        match self {
            Self::Snap => Some((i18n::dialog(319, "Fractions of the note value when the whole note is 1:"), SNAP_PROMPT_HEIGHT)),
            Self::TimeSignature => Some((i18n::dialog(317, "Time signature:"), BEAT_PROMPT_HEIGHT)),
            Self::AirCrushInterval => None,
        }
    }

    /// The labels of the Confirm (`IDOK`) and Cancel (`IDCANCEL`) buttons.
    fn button_labels(self) -> [&'static str; 2] {
        match self {
            Self::Snap => [i18n::dialog(319, "Confirm"), i18n::dialog(319, "Cancel")],
            Self::TimeSignature => [i18n::dialog(317, "Confirm"), i18n::dialog(317, "Cancel")],
            Self::AirCrushInterval => [i18n::dialog(571, "Confirm"), i18n::dialog(571, "Cancel")],
        }
    }

    /// Left and top in dialog units of the Confirm and the Cancel button.
    fn buttons(self) -> [(i32, i32); 2] {
        if self == Self::AirCrushInterval { [CRUSH_CONFIRM_AT, CRUSH_CANCEL_AT] } else { [CONFIRM_AT, CANCEL_AT] }
    }

    /// The entries of a combo box's list.
    fn entries(self, field: Field) -> &'static [&'static str] {
        match (self, field) {
            (_, Field::Numerator) => &NUMERATORS,
            (Self::TimeSignature, _) => &BEAT_DENOMINATORS,
            (Self::Snap | Self::AirCrushInterval, _) => &DENOMINATORS,
        }
    }

    /// Whether a combo box can be typed in: the numerator's always, and the denominator's in
    /// both Time Signature (317) and Snap (319) so arbitrary N-division snaps can be entered.
    fn editable(self, field: Field) -> bool {
        field == Field::Numerator || (field == Field::Denominator && matches!(self, Self::TimeSignature | Self::Snap))
    }
}

/// The radio button checked in dialog 571.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    /// The fraction in the combo boxes.
    Custom,
    /// Only the head of the AIR-CRUSH is judged.
    HeadOnly,
    /// No judgments.
    NoPuts,
}

/// The controls of the dialog that take the focus. The radio buttons of dialog 571 take it only
/// from a click; they are not tab stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Numerator,
    Denominator,
    Confirm,
    Cancel,
    Radio,
}

impl Field {
    /// The tab stops in tab order.
    const ORDER: [Self; 4] = [Self::Numerator, Self::Denominator, Self::Confirm, Self::Cancel];

    /// The next control in tab order, or the previous one if `back`, skipping disabled combo
    /// boxes unless `combos`. From a radio button, which comes before the combo boxes, it is the
    /// first tab stop, or back the last.
    fn step(self, back: bool, combos: bool) -> Self {
        let order: Vec<Self> =
            Self::ORDER.into_iter().filter(|field| combos || matches!(field, Self::Confirm | Self::Cancel)).collect();
        let count = order.len();
        match order.iter().position(|&field| field == self) {
            Some(index) => order[if back { (index + count - 1) % count } else { (index + 1) % count }],
            None => order[if back { count - 1 } else { 0 }],
        }
    }

    /// Top left corner of a combo box in the client area.
    fn combo_at(self) -> Point<Pixels> {
        let (left, top) = if self == Self::Numerator { NUMERATOR_AT } else { DENOMINATOR_AT };
        point(px(dlu_x(left)), px(dlu_y(top)))
    }
}

/// The text of an edit field, the caret and the other end of the selection, as
/// character indexes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Edit {
    pub(super) text: String,
    caret: usize,
    anchor: usize,
}

impl Edit {
    /// `text`, all selected, as Windows leaves an edit field that gets the focus.
    pub(super) fn selected(text: &str) -> Self {
        let caret = text.chars().count();
        Self { text: text.into(), caret, anchor: 0 }
    }

    fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    fn byte(&self, index: usize) -> usize {
        self.text.char_indices().nth(index).map_or(self.text.len(), |(byte, _)| byte)
    }

    /// Replaces the selection with `typed`.
    pub(super) fn insert(&mut self, typed: &str) {
        let (start, end) = self.selection();
        let range = self.byte(start)..self.byte(end);
        self.text.replace_range(range, typed);
        self.caret = start + typed.chars().count();
        self.anchor = self.caret;
    }

    /// Deletes the selection, or the character before the caret (`back`) or after it.
    fn delete(&mut self, back: bool) {
        let (start, end) = self.selection();
        if start == end {
            let length = self.text.chars().count();
            match back {
                true if start > 0 => self.anchor = start - 1,
                false if end < length => self.anchor = end + 1,
                _ => return,
            }
        }
        self.insert("");
    }

    /// Moves the caret to `to`, keeping the other end of the selection if `extend`.
    pub(super) fn move_to(&mut self, to: usize, extend: bool) {
        self.caret = to.min(self.text.chars().count());
        if !extend {
            self.anchor = self.caret;
        }
    }

    /// Acts on an editing key; false if `key` is not one.
    pub(super) fn key(&mut self, key: &str, shift: bool) -> bool {
        let (start, end) = self.selection();
        let length = self.text.chars().count();
        match key {
            "backspace" => self.delete(true),
            "delete" => self.delete(false),
            "left" if !shift && start != end => self.move_to(start, false),
            "right" if !shift && start != end => self.move_to(end, false),
            "left" => self.move_to(self.caret.saturating_sub(1), shift),
            "right" => self.move_to(self.caret + 1, shift),
            "home" => self.move_to(0, shift),
            "end" => self.move_to(length, shift),
            _ => return false,
        }
        true
    }
}

/// An open drop-down list: whose it is and the entry under the pointer.
#[derive(Debug, Clone, Copy)]
struct OpenList {
    field: Field,
    hot: usize,
}

/// The dialog, in a window of its own that the main window waits on.
///
/// Both combo boxes keep their text; the snap dialog's denominator only ever holds an entry of
/// its list.
#[derive(Debug)]
pub(super) struct FractionDialog {
    shell: WeakEntity<Shell>,
    pub(super) kind: Kind,
    /// Bar whose time signature Confirm sets; the cursor's when `None`.
    bar: Option<i32>,
    numerator: Edit,
    denominator: Edit,
    /// Dialog 571's checked radio button, and whether its combo boxes are enabled: only a click
    /// on a radio button disables them, so they start enabled whichever is checked.
    choice: Choice,
    combos: bool,
    /// Notes whose AIR-CRUSH interval Confirm in dialog 571 sets.
    targets: Vec<NotePath>,
    focused: Field,
    list: Option<OpenList>,
    focus: FocusHandle,
}

impl FractionDialog {
    /// The dialog of `kind`; `event` is the double-clicked time signature it starts from.
    pub(super) fn new(shell: WeakEntity<Shell>, kind: Kind, event: Option<TimeSignature>, cx: &mut Context<Self>) -> Self {
        let (numerator, denominator) = match (kind, event) {
            (Kind::TimeSignature, Some(event)) => (event.numerator.to_string(), event.denominator.to_string()),
            (Kind::Snap, _) => shell
                .read_with(cx, |shell, _| {
                    (shell.settings.custom_snap_numerator.clone(), shell.settings.custom_snap_denominator.clone())
                })
                .unwrap_or_else(|_| (SNAP_FIRST.0.to_owned(), SNAP_FIRST.1.to_owned())),
            (Kind::AirCrushInterval, _) => (SNAP_FIRST.0.to_owned(), SNAP_FIRST.1.to_owned()),
            (Kind::TimeSignature, None) => (BEAT_FIRST.0.to_owned(), BEAT_FIRST.1.to_owned()),
        };
        Self {
            shell,
            kind,
            bar: event.map(|event| event.bar),
            numerator: Edit::selected(&numerator),
            denominator: Edit::selected(&denominator),
            choice: Choice::Custom,
            combos: true,
            targets: Vec::new(),
            focused: Field::Numerator,
            list: None,
            focus: cx.focus_handle(),
        }
    }

    /// Dialog 571 for the AIR-CRUSH `interval` of the clicked note, which Confirm sets on
    /// `targets`; `snap` fills the fraction when the interval is not Custom.
    fn crush_interval(
        shell: WeakEntity<Shell>,
        interval: i32,
        snap: i32,
        targets: Vec<NotePath>,
        cx: &mut Context<Self>,
    ) -> Self {
        let (choice, numerator, denominator) = crush_fraction(interval, snap);
        Self {
            shell,
            kind: Kind::AirCrushInterval,
            bar: None,
            numerator: Edit::selected(&numerator),
            denominator: Edit::selected(&denominator),
            choice,
            combos: true,
            targets,
            focused: Field::Numerator,
            list: None,
            focus: cx.focus_handle(),
        }
    }

    fn edit(&self, field: Field) -> &Edit {
        if field == Field::Numerator { &self.numerator } else { &self.denominator }
    }

    fn edit_mut(&mut self, field: Field) -> &mut Edit {
        if field == Field::Numerator { &mut self.numerator } else { &mut self.denominator }
    }

    /// Options of the dialog's window, centered on `parent`.
    ///
    /// The window draws its own caption, as Margrete does, so that it can be transparent below
    /// the dialog: a drop-down list reaches far below the dialog, and neither X11 nor Wayland
    /// lets the port place a window of its own under the combo box.
    pub(super) fn window_options(kind: Kind, parent: Bounds<Pixels>) -> WindowOptions {
        let size = window_size(kind, None);
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(kind.title().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    /// Ends the dialog; with `confirm`, sets the snap, the time signature or the AIR-CRUSH
    /// interval from the fields first. Dialog 317 stays open with a warning if either number is
    /// below 1. In dialog 571 a denominator of 0, which crashes Margrete, changes nothing.
    fn finish(&mut self, confirm: bool, window: &mut Window, cx: &mut Context<Self>) {
        if confirm {
            let (numerator, denominator) = (self.numerator.text.as_str(), self.denominator.text.as_str());
            match self.kind {
                Kind::Snap => {
                    let snap = snap_of(numerator, denominator);
                    let num_text = numerator.to_owned();
                    let den_text = denominator.to_owned();
                    self.shell
                        .update(cx, |shell, cx| {
                            shell.snap = snap;
                            shell.settings.custom_snap_numerator = num_text;
                            shell.settings.custom_snap_denominator = den_text;
                            shell.settings.snap_tick = snap;
                            shell.save_settings();
                            cx.notify();
                        })
                        .ok();
                }
                Kind::TimeSignature => {
                    let (numerator, denominator) = (wtoi(numerator), wtoi(denominator));
                    if numerator < 1 || denominator < 1 {
                        let text = i18n::string(BEAT_TOO_SMALL).replace("%1", "1");
                        drop(window.prompt(PromptLevel::Warning, &text, None, &["OK"], cx));
                        return;
                    }
                    let bar = self.bar;
                    self.shell
                        .update(cx, |shell, cx| {
                            shell.insert_time_signature(bar, numerator, denominator);
                            cx.notify();
                        })
                        .ok();
                }
                Kind::AirCrushInterval => {
                    if let Some(interval) = crush_interval(self.choice, numerator, denominator) {
                        let targets = std::mem::take(&mut self.targets);
                        self.shell
                            .update(cx, |shell, cx| {
                                shell.set_crush_interval(&targets, interval);
                                cx.notify();
                            })
                            .ok();
                    }
                }
            }
        }
        window.remove_window();
    }

    /// Closes the open drop-down list, if any, and shrinks the window back to the dialog.
    fn close_list(&mut self, window: &mut Window) {
        if self.list.take().is_some() {
            window.resize(window_size(self.kind, None));
        }
    }

    /// Opens `field`'s list under its combo box, growing the window to hold it, or closes the
    /// open list.
    fn toggle_list(&mut self, field: Field, window: &mut Window) {
        if self.list.is_some() {
            self.close_list(window);
            return;
        }
        let hot = self.shown(field).unwrap_or(0);
        self.list = Some(OpenList { field, hot });
        window.resize(window_size(self.kind, Some((field, self.kind.entries(field).len()))));
    }

    /// Closes the open list and takes its `index`th entry into the combo box.
    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(list) = self.list else { return };
        self.close_list(window);
        self.pick(list.field, index);
        self.focused = list.field;
        cx.notify();
    }

    /// Shows the `index`th entry of `field`'s list in its combo box.
    fn pick(&mut self, field: Field, index: usize) {
        let entry = self.kind.entries(field)[index];
        *self.edit_mut(field) = Edit::selected(entry);
    }

    /// The entry of `field`'s list with the text of its combo box, if any.
    fn shown(&self, field: Field) -> Option<usize> {
        let text = &self.edit(field).text;
        self.kind.entries(field).iter().position(|entry| entry == text)
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let (key, shift, alt) = (keystroke.key.as_str(), keystroke.modifiers.shift, keystroke.modifiers.alt);
        if let Some(list) = self.list {
            let last = self.kind.entries(list.field).len() - 1;
            match key {
                "up" => self.list = Some(OpenList { hot: list.hot.saturating_sub(1), ..list }),
                "down" => self.list = Some(OpenList { hot: (list.hot + 1).min(last), ..list }),
                "enter" => self.choose(list.hot, window, cx),
                "escape" | "f4" => self.close_list(window),
                "tab" => {
                    self.choose(list.hot, window, cx);
                    self.focused = list.field.step(shift, self.combos);
                }
                _ => {}
            }
            cx.notify();
            return;
        }
        let combo = matches!(self.focused, Field::Numerator | Field::Denominator);
        match key {
            "tab" => {
                self.focused = self.focused.step(shift, self.combos);
                if self.kind.editable(self.focused) {
                    let edit = self.edit_mut(self.focused);
                    *edit = Edit::selected(&edit.text);
                }
            }
            "enter" => self.finish(self.focused != Field::Cancel, window, cx),
            "escape" => self.finish(false, window, cx),
            "space" if matches!(self.focused, Field::Confirm | Field::Cancel) => {
                self.finish(self.focused == Field::Confirm, window, cx);
            }
            "f4" if combo => self.toggle_list(self.focused, window),
            "down" if combo && alt => self.toggle_list(self.focused, window),
            "up" | "down" if combo => {
                let last = self.kind.entries(self.focused).len() - 1;
                let index = match (self.shown(self.focused), key) {
                    (Some(index), "up") => index.saturating_sub(1),
                    (Some(index), _) => (index + 1).min(last),
                    (None, _) => 0,
                };
                self.pick(self.focused, index);
            }
            _ if self.kind.editable(self.focused) => {
                let edit = self.edit_mut(self.focused);
                if !edit.key(key, shift)
                    && let Some(typed) = keystroke.key_char.as_deref().filter(|_| !keystroke.modifiers.control && !alt)
                {
                    edit.insert(typed);
                }
            }
            _ if self.focused == Field::Denominator => {
                // A typed character selects the next entry that begins with it.
                if let Some(typed) = keystroke.key_char.as_deref().filter(|typed| !typed.is_empty()) {
                    let entries = self.kind.entries(Field::Denominator);
                    let shown = self.shown(Field::Denominator).unwrap_or(0);
                    if let Some(index) = (1..=entries.len())
                        .map(|step| (shown + step) % entries.len())
                        .find(|&index| entries[index].starts_with(typed))
                    {
                        self.pick(Field::Denominator, index);
                    }
                }
            }
            _ => return,
        }
        cx.notify();
    }

    /// A combo box: an edit field with a drop-down button, or in the snap dialog the
    /// denominator's drop-down list, which is framed thicker while it has the focus. A disabled
    /// one is filled like the dialog, with grey text, and ignores the mouse.
    fn render_combo(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let at = field.combo_at();
        let focused = self.focused == field;
        let editable = self.kind.editable(field);
        let enabled = self.combos;
        let thick = focused && !editable;
        let outline = if thick {
            div().absolute().inset_0().border(px(THICK)).border_color(rgb(FOCUS.0)).bg(rgb(FOCUS.1))
        } else {
            div().absolute().inset_0().child(frame(MENU_BORDER, if enabled { FIELD } else { BAR }, true))
        };
        let text = if editable {
            self.render_edit(field, focused).into_any_element()
        } else {
            div()
                .absolute()
                .left(px(COMBO_TEXT.1))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .child(self.denominator.text.clone())
                .into_any_element()
        };
        let arrow_color = if enabled { TEXT.0 } else { DISABLED.1 };
        let arrow = div().absolute().left(px(COMBO_ARROW.0)).top(px(COMBO_ARROW.1)).children(runs(&ARROW, rgb(arrow_color)));
        let press = move |this: &mut Self, event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut Context<Self>| {
            this.focused = field;
            let on_button = f32::from(event.position.x - at.x) >= dlu_x(COMBO_WIDTH) - DROP_BUTTON;
            if editable && !on_button && this.list.is_none() {
                let edit = this.edit_mut(field);
                let end = edit.text.chars().count();
                edit.move_to(end, false);
            } else {
                this.toggle_list(field, window);
            }
            cx.stop_propagation();
            cx.notify();
        };
        div()
            .id(("snap-combo", field as usize))
            .absolute()
            .left(at.x)
            .top(at.y)
            .w(px(dlu_x(COMBO_WIDTH)))
            .h(px(COMBO_HEIGHT))
            .when(!enabled, |combo| combo.text_color(rgb(DISABLED.0)))
            .child(outline)
            .child(text)
            .child(arrow)
            .when(enabled, |combo| combo.on_mouse_down(MouseButton::Left, cx.listener(press)))
    }

    /// A radio button of dialog 571: a box, with a dot while it is checked, and its label. A
    /// click checks it, takes the focus and enables the combo boxes only for Custom
    /// (`FUN_140004e70`).
    fn render_radio(
        &self,
        choice: Choice,
        label: &'static str,
        (left, top, width): (i32, i32, i32),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let height = dlu_y(RADIO_HEIGHT);
        let (offset, side) = RADIO_BOX;
        let radio_box = div()
            .absolute()
            .left(px(offset))
            .top(px(((height - side) / 2.0).floor()))
            .size(px(side))
            .child(div().absolute().inset_0().border_1().border_color(rgb(FOCUS.0)))
            .when(self.choice == choice, |radio_box| radio_box.children(runs(&RADIO_DOT, rgb(TEXT.0))));
        div()
            .id(("crush-radio", choice as usize))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(width)))
            .h(px(height))
            .child(radio_box)
            .child(
                div()
                    .absolute()
                    .left(px(RADIO_LABEL))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .whitespace_nowrap()
                    .child(mnemonic(label)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.close_list(window);
                    this.focused = Field::Radio;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.choice = choice;
                this.combos = choice == Choice::Custom;
                cx.notify();
            }))
    }

    /// The text of `field`'s edit field with its selection and, while it has the focus, its
    /// caret.
    fn render_edit(&self, field: Field, focused: bool) -> Div {
        div().absolute().left(px(COMBO_TEXT.0)).top(px(EDIT_LINE.0)).child(edit_line(self.edit(field), focused, EDIT_LINE.1))
    }

    /// A push button, framed while it is the default button and filled lighter under the pointer.
    fn render_button(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement {
        let [confirm, cancel] = self.kind.buttons();
        let [confirm_label, cancel_label] = self.kind.button_labels();
        let ((left, top), label) = match field {
            Field::Confirm => (confirm, confirm_label),
            _ => (cancel, cancel_label),
        };
        // The focused button is the default one; while a combo box has the focus, Confirm is.
        let default = self.focused == field || (field == Field::Confirm && self.focused != Field::Cancel);
        div()
            .id(("snap-button", field as usize))
            .absolute()
            .left(px(dlu_x(left)))
            .top(px(dlu_y(top)))
            .w(px(dlu_x(BUTTON_SIZE.0)))
            .h(px(dlu_y(BUTTON_SIZE.1)))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(FIELD))
            .hover(|button| button.bg(rgb(FOCUS.1)))
            .when(default, |button| button.border(px(THICK)).border_color(rgb(FOCUS.0)))
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.close_list(window);
                    this.focused = field;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.finish(field == Field::Confirm, window, cx)))
    }
}

impl Focusable for FractionDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for FractionDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (left, top, width) = PROMPT_AT;
        let prompt = self.kind.prompt().map(|(text, height)| {
            div()
                .absolute()
                .left(px(dlu_x(left)))
                .top(px(dlu_y(top)))
                .w(px(dlu_x(width)))
                .h(px(dlu_y(height)))
                .line_height(px(LINE_SPACING))
                .child(text)
        });
        let mut radios = Vec::new();
        if self.kind == Kind::AirCrushInterval {
            for (choice, label, at) in RADIOS {
                radios.push(self.render_radio(choice, label(), at, cx));
            }
        }
        let line = div()
            .absolute()
            .left(px(dlu_x(LINE_AT.0)))
            .top(px(dlu_y(LINE_AT.1)))
            .w(px(dlu_x(LINE_AT.2)))
            .h(px(LINE_HEIGHT))
            .bg(rgb(LINE));
        let client = div()
            .relative()
            .w(client_size(self.kind).width)
            .h(client_size(self.kind).height)
            .bg(rgb(BAR))
            .children(prompt)
            .children(radios)
            .child(line)
            .child(self.render_combo(Field::Numerator, cx))
            .child(self.render_combo(Field::Denominator, cx))
            .child(self.render_button(Field::Confirm, cx))
            .child(self.render_button(Field::Cancel, cx));
        div()
            .id("snap-dialog")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .text_color(rgb(TEXT.0))
            .text_size(px(12.0))
            .font_family(crate::fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            // A press anywhere else in the window closes the open list, which takes the mouse.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.close_list(window);
                    cx.notify();
                }),
            )
            .child(render_caption(self.kind.title(), |this: &mut Self, window, cx| this.finish(false, window, cx), cx))
            .child(client)
            .children(self.list.map(|list| self.render_list(list, cx)))
    }
}

/// The text of `edit` on one line `height` pixels high, with its selection and, while it has the
/// focus, its caret.
pub(super) fn edit_line(edit: &Edit, focused: bool, height: f32) -> Div {
    let (start, end) = edit.selection();
    let (before, rest) = edit.text.split_at(edit.byte(start));
    let (selected, after) = rest.split_at(edit.byte(end) - edit.byte(start));
    let caret = || div().w(px(1.0)).h(px(height)).bg(rgb(CARET));
    div()
        .flex()
        .items_center()
        .h(px(height))
        .whitespace_nowrap()
        .child(before.to_owned())
        .when(focused && edit.caret == start && start != end, |line| line.child(caret()))
        .when(!selected.is_empty(), |line| {
            line.child(
                div()
                    .h_full()
                    .flex()
                    .items_center()
                    .when(focused, |part| part.bg(rgb(SELECTION.0)).text_color(rgb(SELECTION.1)))
                    .child(selected.to_owned()),
            )
        })
        .when(focused && (edit.caret == end), |line| line.child(caret()))
        .child(after.to_owned())
}

/// The caption of a dialog: `title`, and a close glyph that runs `close`. Dragging the caption
/// moves the window.
pub(super) fn render_caption<T: 'static>(
    title: &'static str,
    close: fn(&mut T, &mut Window, &mut Context<T>),
    cx: &mut Context<T>,
) -> impl IntoElement {
    let close = div()
        .id("snap-close")
        .absolute()
        .top(px(CLOSE_GLYPH.1 - (CLOSE_BUTTON - CLOSE_GLYPH_SIZE) / 2.0))
        .right(px(CLOSE_GLYPH.0 - (CLOSE_BUTTON - CLOSE_GLYPH_SIZE) / 2.0))
        .size(px(CLOSE_BUTTON))
        .child(
            div()
                .absolute()
                .left(px((CLOSE_BUTTON - CLOSE_GLYPH_SIZE) / 2.0))
                .top(px((CLOSE_BUTTON - CLOSE_GLYPH_SIZE) / 2.0))
                .children(runs(&CLOSE_EDGE, rgb(CLOSE_COLORS.1)))
                .children(runs(&CLOSE_CORE, rgb(CLOSE_COLORS.0))),
        )
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _, window, cx| close(this, window, cx)));
    div()
        .relative()
        .h(px(CAPTION.0))
        .pl(px(CAPTION.1))
        .flex()
        .items_center()
        .bg(rgb(BAR))
        .text_color(rgb(TEXT.1))
        .child(title)
        .child(close)
        .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
}

impl FractionDialog {
    /// The open drop-down list under its combo box: the entry under the pointer is
    /// highlighted, and a click on an entry chooses it.
    fn render_list(&self, list: OpenList, cx: &mut Context<Self>) -> impl IntoElement {
        let (border, fill, text) = LIST_COLORS;
        let at = list.field.combo_at();
        let entries = self.kind.entries(list.field).iter().enumerate().map(|(index, &entry)| {
            div()
                .id(("snap-entry", index))
                .h(px(LIST_ENTRY.0))
                .pl(px(LIST_ENTRY.1))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .when(index == list.hot, |entry| entry.bg(rgb(LIST_HOT.0)).text_color(rgb(LIST_HOT.1)))
                .child(entry)
                .on_hover(cx.listener(move |this, &entered, _, cx| {
                    if let Some(open) = this.list.as_mut().filter(|_| entered) {
                        open.hot = index;
                        cx.notify();
                    }
                }))
                .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, window, cx| this.choose(index, window, cx)))
        });
        div()
            .id("snap-list")
            .absolute()
            .left(at.x)
            .top(at.y + px(CAPTION.0 + COMBO_HEIGHT))
            .w(px(dlu_x(COMBO_WIDTH)))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(fill))
            .text_color(rgb(text))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(entries)
    }
}

impl Shell {
    /// Opens the Snap grid interval or the Insert time signature event dialog centered on
    /// `window`, which then waits on it.
    /// `event` is the time signature a double click opens it on (`FUN_1400ac1f0`).
    pub(super) fn open_fraction_dialog(
        &mut self,
        kind: Kind,
        event: Option<TimeSignature>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.show_fraction_dialog(kind, window, cx, move |shell, cx| FractionDialog::new(shell, kind, event, cx));
    }

    /// Opens the AIR-CRUSH interval dialog for the `interval` of the clicked note centered on
    /// `window`; Confirm sets the interval on `targets` (`FUN_1400e4090`).
    pub(super) fn open_crush_interval_dialog(
        &mut self,
        interval: i32,
        targets: Vec<NotePath>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let snap = self.snap;
        self.show_fraction_dialog(Kind::AirCrushInterval, window, cx, move |shell, cx| {
            FractionDialog::crush_interval(shell, interval, snap, targets, cx)
        });
    }

    /// Opens the dialog of `kind` that `build` makes, which the main window then waits on.
    fn show_fraction_dialog(
        &mut self,
        kind: Kind,
        window: &Window,
        cx: &mut Context<Self>,
        build: impl FnOnce(WeakEntity<Self>, &mut Context<FractionDialog>) -> FractionDialog + 'static,
    ) {
        let shell = cx.entity().downgrade();
        let opened = cx.open_window(FractionDialog::window_options(kind, window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| build(shell, cx));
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

    /// Sets the time signature from `bar` on, the bar of the cursor when `None`, as one step
    /// of the history (`FUN_1400df9f0`, `FUN_1400ac1f0`).
    fn insert_time_signature(&mut self, bar: Option<i32>, numerator: i32, denominator: i32) {
        let bar = bar.unwrap_or_else(|| self.chart.events.bar_at(Tick(self.cursor)));
        super::record(&mut self.history, &mut self.chart, &mut self.links, |chart| {
            events::set_time_signature(chart, bar, numerator, denominator);
        });
    }

    /// Sets the AIR-CRUSH interval of `targets` to `interval` as one step of the history
    /// (`FUN_1400e4090`).
    fn set_crush_interval(&mut self, targets: &[NotePath], interval: i32) {
        super::record(&mut self.history, &mut self.chart, &mut self.links, |chart| {
            attributes::set_crush_interval(chart, targets, interval);
        });
    }

    /// While a dialog is open, a cover over the window that keeps the mouse from it; a press on
    /// it brings the dialog to the front and closes the open list of this dialog.
    pub(super) fn render_dialog_cover(&self) -> Option<impl IntoElement> {
        let dialog = self.dialog?.0;
        let cover = div().absolute().inset_0().occlude().on_any_mouse_down(move |_, _, cx| {
            if let Some(snap) = dialog.downcast::<FractionDialog>() {
                snap.update(cx, |dialog, window, cx| {
                    dialog.close_list(window);
                    cx.notify();
                })
                .ok();
            }
            Self::close_script_list(dialog, cx);
            dialog.update(cx, |_, window, _| window.activate_window()).ok();
            Self::raise_bookmark_dialog(dialog, cx);
        });
        Some(gpui::deferred(cover).with_priority(2))
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, Edit, Kind, client_size, crush_fraction, crush_interval, dlu_x, dlu_y, snap_of, wtoi};
    use gpui::{px, size};

    #[test]
    fn the_template_maps_to_the_pixels_measured_under_wine() {
        // Confirm at (158, 95), 88 by 25; the line at (168, 47), 128 wide.
        assert_eq!((dlu_x(90), dlu_y(54), dlu_x(50), dlu_y(14)), (158.0, 95.0, 88.0, 25.0));
        assert_eq!((dlu_x(96), dlu_y(27), dlu_x(73)), (168.0, 47.0, 128.0));
        assert_eq!((dlu_x(109), dlu_y(12), dlu_y(33)), (191.0, 21.0, 58.0));
        assert_eq!(client_size(Kind::Snap), size(px(359.0), px(133.0)));
    }

    #[test]
    fn the_crush_interval_opens_as_a_reduced_fraction() {
        let custom = |numerator: &str, denominator: &str| (Choice::Custom, numerator.to_owned(), denominator.to_owned());
        // Measured under Wine: the sample's interval of 60 shows 1 over 32.
        assert_eq!(crush_fraction(60, 480), custom("1", "32"));
        assert_eq!(crush_fraction(1440, 480), custom("3", "4"));
        // A whole note and a half note are shown in quarters.
        assert_eq!(crush_fraction(1920, 480), custom("4", "4"));
        assert_eq!(crush_fraction(960, 480), custom("2", "4"));
        // 1920 / 384 is 5, which no entry begins with; 1920 / 320 is 6, which selects 64.
        assert_eq!(crush_fraction(384, 480), custom("1", ""));
        assert_eq!(crush_fraction(320, 480), custom("1", "64"));
        // Head only and No puts start from the snap.
        assert_eq!(crush_fraction(i32::MAX, 240), (Choice::HeadOnly, "1".to_owned(), "8".to_owned()));
        assert_eq!(crush_fraction(0, 0), (Choice::NoPuts, "0".to_owned(), "4".to_owned()));
    }

    #[test]
    fn confirm_turns_the_choice_into_an_interval() {
        assert_eq!(crush_interval(Choice::Custom, "1", "32"), Some(60));
        assert_eq!(crush_interval(Choice::Custom, "3", "240 *"), Some(24));
        assert_eq!(crush_interval(Choice::Custom, "1", ""), None);
        assert_eq!(crush_interval(Choice::HeadOnly, "1", ""), Some(i32::MAX));
        assert_eq!(crush_interval(Choice::NoPuts, "1", "4"), Some(0));
    }

    #[test]
    fn confirm_turns_the_fraction_into_ticks() {
        assert_eq!(snap_of("1", "4"), 480);
        assert_eq!(snap_of("3", "16"), 360);
        assert_eq!(snap_of("1", "1920 *"), 1);
        // Integer division, as in Margrete.
        assert_eq!(snap_of("1", "384"), 5);
        assert_eq!(snap_of("16", "1"), 30720);
    }

    #[test]
    fn a_numerator_that_is_not_a_positive_number_gives_a_snap_of_0() {
        assert_eq!(snap_of("", "4"), 0);
        assert_eq!(snap_of("abc", "4"), 0);
        assert_eq!(snap_of("-3", "4"), 0);
        assert_eq!(snap_of(" 2x", "4"), 960);
    }

    #[test]
    fn wtoi_reads_the_leading_number_and_clamps() {
        assert_eq!(wtoi("  +12ab"), 12);
        assert_eq!(wtoi("-7"), -7);
        assert_eq!(wtoi("99999999999"), i32::MAX);
        assert_eq!(wtoi("-99999999999"), i32::MIN);
        assert_eq!(wtoi("x1"), 0);
    }

    #[test]
    fn typing_replaces_the_selection_and_backspace_deletes() {
        let mut edit = Edit::selected("1");
        edit.insert("1");
        edit.insert("2");
        assert_eq!(edit.text, "12");
        assert!(edit.key("left", false));
        assert!(edit.key("backspace", false));
        assert_eq!((edit.text.as_str(), edit.caret), ("2", 0));
        assert!(edit.key("end", true));
        edit.insert("5");
        assert_eq!(edit.text, "5");
    }
}
