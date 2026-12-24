//! The `--!mgscr-begin` … `--!mgscr-end` header of a script SLIDE file.
//!
//! Ported from `FUN_140095ed0`. Only comment lines (`--…`) count; between the begin and end
//! markers each line is split on `,` and read as a `title` or `variable` entry.

// Rust guideline compliant 2026-10-09

/// Ticks per measure; the beat variable's value is counted in these.
pub const TICKS_PER_MEASURE: i32 = 1920;

/// The items of the beat variable's division combo box, in order.
///
/// The starred entries are divisions that are not exact on a 480-tick beat grid; the star is
/// part of the item text and ignored when the division is read back (see [`parse_int`]).
pub const BEAT_DIVISIONS: [&str; 20] = [
    "1", "2", "3", "4", "8", "12", "16", "24", "32", "48", "64", "96", "128", "192", "240 *", "384", "480 *", "640 *", "960 *",
    "1920 *",
];

/// The parsed header of a script.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScriptHeader {
    /// The `title` entry, if the header has one.
    pub title: Option<String>,
    /// The `variable` entries, in file order.
    pub variables: Vec<Variable>,
}

/// One `variable` entry: a value the user sets in the dialog and the script reads as a global.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variable {
    /// The Lua global name the value is published under.
    pub name: String,
    /// The label shown next to the control.
    pub label: String,
    /// The control kind and its initial settings.
    pub kind: VariableKind,
}

/// The control kind of a [`Variable`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VariableKind {
    /// A slider (`track` or `pow2track`).
    Track(Track),
    /// A check box (`check`); the value is 1 when checked and 0 otherwise.
    Check {
        /// Whether the box starts checked.
        default: bool,
    },
    /// A measures, numerator and division editor (`beat`); the value is a tick count.
    Beat(Beat),
}

/// The settings of a `track` or `pow2track` slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Track {
    /// The lowest slider position.
    pub min: i32,
    /// The highest slider position.
    pub max: i32,
    /// The initial slider position.
    pub default: i32,
    /// Whether the value is `2^position` (`pow2track`) instead of the position.
    pub power2: bool,
}

impl Track {
    /// Returns the variable value for a slider position.
    ///
    /// A `pow2track` value is `(int)pow(2.0, position)`; results that do not fit an `i32` become
    /// `i32::MIN`, as the original's `cvttsd2si` truncation does.
    #[must_use]
    pub fn value(&self, position: i32) -> i32 {
        if self.power2 { truncate_f64(2f64.powi(position)) } else { position }
    }
}

/// The initial settings of a `beat` editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beat {
    /// The initial number of whole measures (the up-down range is 0 to 999).
    pub measures: i32,
    /// The initial numerator (the up-down range is 0 to 1920).
    pub numerator: i32,
    /// The initial division; the combo selects the first item whose text starts with it.
    pub division: i32,
}

impl Beat {
    /// The up-down range of the measures field.
    pub const MEASURES_MAX: i32 = 999;
    /// The up-down range of the numerator field.
    pub const NUMERATOR_MAX: i32 = TICKS_PER_MEASURE;

    /// Returns the [`BEAT_DIVISIONS`] index the combo starts on.
    ///
    /// The original selects with `CB_SELECTSTRING`, which matches the first item that starts with
    /// the decimal text of the division, so 6 selects "64". `None` leaves the combo empty.
    #[must_use]
    pub fn initial_division_index(&self) -> Option<usize> {
        let text = self.division.to_string();
        BEAT_DIVISIONS.iter().position(|item| item.starts_with(&text))
    }
}

/// Returns a beat variable's value in ticks from the editor's fields.
///
/// `measures * 1920 + (int)(numerator / division * 1920.0)`, where `division_text` is the combo
/// text read with `_wtoi`. An empty division divides by zero, which the original turns into
/// `i32::MIN` through `cvttsd2si`; the sum wraps like the original's 32-bit add.
#[must_use]
pub fn beat_value(measures: i32, numerator: i32, division_text: &str) -> i32 {
    let division = parse_int(division_text);
    let fraction = f64::from(numerator) / f64::from(division) * f64::from(TICKS_PER_MEASURE);
    measures.wrapping_mul(TICKS_PER_MEASURE).wrapping_add(truncate_f64(fraction))
}

/// Converts a double to `i32` like the x64 `cvttsd2si` instruction.
///
/// The value is truncated toward zero; NaN and values outside the `i32` range become `i32::MIN`.
#[must_use]
pub fn truncate_f64(value: f64) -> i32 {
    let truncated = value.trunc();
    if truncated >= f64::from(i32::MIN) && truncated <= f64::from(i32::MAX) { truncated as i32 } else { i32::MIN }
}

/// Parses leading decimal digits like the C runtime's `atoi`.
///
/// Leading white space and one sign are accepted, parsing stops at the first non-digit, and text
/// without digits gives 0. Overflow saturates, as the Microsoft runtime does.
#[must_use]
pub fn parse_int(text: &str) -> i32 {
    let text = text.trim_start_matches([' ', '\t', '\n', '\u{b}', '\u{c}', '\r']);
    let (negative, digits) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let mut value: i64 = 0;
    for byte in digits.bytes().take_while(u8::is_ascii_digit) {
        value = (value * 10 + i64::from(byte - b'0')).min(i64::from(i32::MAX) + 1);
    }
    let value = if negative { -value } else { value };
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// Parses the header of a script's source text.
///
/// The original reads the file through a text-mode stream, so CRLF line ends arrive as LF; this
/// strips a `\r` before each `\n` the same way. Invalid UTF-8 in titles and labels is replaced.
#[must_use]
pub fn parse_header(source: &[u8]) -> ScriptHeader {
    let mut header = ScriptHeader::default();
    let mut in_header = false;
    for line in source.split(|&byte| byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let Some(body) = line.strip_prefix(b"--") else { continue };
        match body {
            b"!mgscr-begin" => in_header = true,
            b"!mgscr-end" => in_header = false,
            _ if in_header => parse_entry(&mut header, &split_fields(body)),
            _ => {}
        }
    }
    header
}

/// Splits a header line on `,` like repeated `std::getline` calls.
///
/// A trailing empty field is not produced, and an empty line gives no fields.
fn split_fields(line: &[u8]) -> Vec<&[u8]> {
    let mut fields: Vec<&[u8]> = line.split(|&byte| byte == b',').collect();
    if fields.last().is_some_and(|field| field.is_empty()) {
        fields.pop();
    }
    fields
}

/// Fields of a `variable` line, counted from its first word.
mod variable_line {
    pub const NAME: usize = 2;
    pub const LABEL: usize = 3;
    pub const TRACK_MINIMUM: usize = 4;
    pub const TRACK_MAXIMUM: usize = 5;
    pub const TRACK_DEFAULT: usize = 6;
    pub const CHECK_DEFAULT: usize = 4;
    pub const BEAT_MEASURES: usize = 4;
    pub const BEAT_NUMERATOR: usize = 5;
    pub const BEAT_DIVISION: usize = 6;
    /// Fewest fields a line of each kind has.
    pub const TRACK_LENGTH: usize = 7;
    pub const CHECK_LENGTH: usize = 5;
    pub const BEAT_LENGTH: usize = 7;
}

/// Applies one split header line to `header`; lines with too few fields are ignored.
fn parse_entry(header: &mut ScriptHeader, fields: &[&[u8]]) {
    let text = |index: usize| String::from_utf8_lossy(fields[index]).into_owned();
    let integer = |index: usize| parse_int(&String::from_utf8_lossy(fields[index]));
    match fields {
        [b"title", _, ..] => header.title = Some(text(1)),
        [b"variable", kind, ..] => {
            let kind = match *kind {
                b"track" | b"pow2track" if fields.len() >= variable_line::TRACK_LENGTH => {
                    VariableKind::Track(Track { min: integer(variable_line::TRACK_MINIMUM), max: integer(variable_line::TRACK_MAXIMUM), default: integer(variable_line::TRACK_DEFAULT), power2: *kind == b"pow2track" })
                }
                b"check" if fields.len() >= variable_line::CHECK_LENGTH => VariableKind::Check { default: integer(variable_line::CHECK_DEFAULT) != 0 },
                b"beat" if fields.len() >= variable_line::BEAT_LENGTH => {
                    VariableKind::Beat(Beat { measures: integer(variable_line::BEAT_MEASURES), numerator: integer(variable_line::BEAT_NUMERATOR), division: integer(variable_line::BEAT_DIVISION) })
                }
                _ => return,
            };
            header.variables.push(Variable { name: text(variable_line::NAME), label: text(variable_line::LABEL), kind });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_crlf_header_entries() {
        let source = b"--!mgscr-begin\r\n--title,Zig\r\n--variable,beat,length,Len,0,1,4\r\n\
            --variable,pow2track,division,Div,1,8,4\r\n--variable,check,flip,Flip,1\r\n--!mgscr-end\r\n\
            --variable,check,after,After,1\r\n";
        let header = parse_header(source);
        assert_eq!(header.title.as_deref(), Some("Zig"));
        let kinds: Vec<_> = header.variables.iter().map(|v| (v.name.as_str(), v.kind)).collect();
        assert_eq!(
            kinds,
            [
                ("length", VariableKind::Beat(Beat { measures: 0, numerator: 1, division: 4 })),
                ("division", VariableKind::Track(Track { min: 1, max: 8, default: 4, power2: true })),
                ("flip", VariableKind::Check { default: true }),
            ]
        );
    }

    #[test]
    fn ignores_short_and_unknown_entries() {
        let header = parse_header(b"--!mgscr-begin\n--variable,track,a,A,0,1\n--variable,slider,b,B,0,1,2\n--title\n");
        assert_eq!(header, ScriptHeader::default());
    }

    #[test]
    fn beat_value_matches_the_original_formula() {
        assert_eq!(beat_value(0, 1, "8"), 240);
        assert_eq!(beat_value(2, 3, "480 *"), 2 * 1920 + 12);
        assert_eq!(beat_value(1, 1, ""), 1920_i32.wrapping_add(i32::MIN));
    }

    #[test]
    fn division_selection_is_a_prefix_match() {
        let beat = |division| Beat { measures: 0, numerator: 1, division };
        assert_eq!(beat(8).initial_division_index(), Some(4));
        assert_eq!(beat(6).initial_division_index(), Some(10));
        assert_eq!(beat(5).initial_division_index(), None);
    }

    #[test]
    fn atoi_and_truncation_follow_the_c_runtime() {
        assert_eq!(parse_int("  -12x"), -12);
        assert_eq!(parse_int("240 *"), 240);
        assert_eq!(parse_int("x"), 0);
        assert_eq!(parse_int("99999999999"), i32::MAX);
        assert_eq!(truncate_f64(-2.9), -2);
        assert_eq!(truncate_f64(f64::NAN), i32::MIN);
        assert_eq!(Track { min: 0, max: 40, default: 0, power2: true }.value(3), 8);
        assert_eq!(Track { min: 0, max: 40, default: 0, power2: true }.value(40), i32::MIN);
    }
}
