//! Text primitives of Margrete's `.ugc` and `.sus` importers: lines, tokens, substrings and digit readers.
//!
//! Margrete keeps each line as a UTF-16 `std::wstring`, so field positions count UTF-16 units.
//! These helpers work on `u16` slices to keep those positions identical.

// Rust guideline compliant 2026-10-09

use chunithm_charting::format_error::FormatError;
use crate::mgcf::lexer;

/// UTF-16 text of one line or field.
pub(crate) type Units = [u16];

/// The code unit the C runtime reads as end of stream (`WEOF`).
const WEOF: u16 = 0xFFFF;

/// ASCII characters that bound the digit ranges, as UTF-16 units.
pub(crate) mod character {
    pub(crate) const DIGIT_ZERO: u16 = 0x30;
    pub(crate) const DIGIT_NINE: u16 = 0x39;
    pub(crate) const UPPERCASE_A: u16 = 0x41;
    pub(crate) const UPPERCASE_Z: u16 = 0x5A;
    pub(crate) const LOWERCASE_A: u16 = 0x61;
    pub(crate) const LOWERCASE_Z: u16 = 0x7A;
}

/// The first characters of the digit ranges, as the `i32` the digit values are computed in.
const DIGIT_ZERO_CODE: i32 = 0x30;
const UPPERCASE_A_CODE: i32 = 0x41;
const LOWERCASE_A_CODE: i32 = 0x61;

/// Base of the `0-9A-Z` numbers.
const BASE36: i32 = 36;

/// Base of the `0-9A-Za-z` lane numbers.
const BASE62: i32 = 62;

/// Value of the digit `A`, and of `a` in base 36.
const LETTER_A_VALUE: i32 = 10;

/// Value of the base-62 digit `a`, after the digits and the upper-case letters.
const BASE62_LOWERCASE_A_VALUE: i32 = 36;

/// Decodes the file and splits it into non-empty lines.
///
/// Margrete converts the whole file from UTF-8 with `MultiByteToWideChar`, which replaces invalid
/// bytes with U+FFFD and keeps a byte-order mark as U+FEFF. It then reads one code unit at a time,
/// ends a line at LF or CR, skips empty lines and stops at a U+FFFF unit, which the stream reports
/// as end of file. Each line is returned with its 1-based LF-counted line number.
pub(crate) fn lines(bytes: &[u8]) -> Vec<(u64, Vec<u16>)> {
    let text: Vec<u16> = String::from_utf8_lossy(bytes).encode_utf16().collect();
    let text = text.split(|&u| u == WEOF).next().unwrap_or_default();
    let mut out = Vec::new();
    for (i, line) in text.split(|&u| u == u16::from(b'\n')).enumerate() {
        for part in line.split(|&u| u == u16::from(b'\r')) {
            if !part.is_empty() {
                out.push((i as u64 + 1, part.to_vec()));
            }
        }
    }
    out
}

/// Splits `s` like repeated `std::getline(stream, token, delimiter)` calls.
///
/// Empty tokens between delimiters are kept; a trailing delimiter adds no token, and an empty
/// string gives no tokens (`FUN_140060010` with no limit).
pub(crate) fn split(s: &Units, delimiter: u8) -> Vec<&Units> {
    if s.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<&Units> = s.split(|&u| u == u16::from(delimiter)).collect();
    if out.last().is_some_and(|t| t.is_empty()) {
        out.pop();
    }
    out
}

/// `std::wstring::substr(position, length)`: clamps `length` to the end, fails when `position` is past the end.
///
/// Margrete does not catch the resulting `std::out_of_range`, so the import fails.
pub(crate) fn substr(s: &Units, position: usize, length: usize, line: u64) -> Result<&Units, FormatError> {
    if position > s.len() {
        return Err(FormatError::malformed(format!("note field too short: no character at index {position}"), line));
    }
    Ok(&s[position..position + length.min(s.len() - position)])
}

/// The units up to the first NUL, which is where the C runtime functions stop reading.
fn c_string(s: &Units) -> &Units {
    s.split(|&u| u == 0).next().unwrap_or_default()
}

/// Lossy conversion for the C runtime number parsers, which only look at ASCII.
pub(crate) fn to_string(s: &Units) -> String {
    String::from_utf16_lossy(c_string(s))
}

/// `_wtoi`.
pub(crate) fn int(s: &Units) -> i32 {
    lexer::integer(&to_string(s))
}

/// `_wtof`.
pub(crate) fn float(s: &Units) -> f64 {
    lexer::float(&to_string(s))
}

/// Whether `s` equals the ASCII text `lit`.
pub(crate) fn eq(s: &Units, lit: &str) -> bool {
    s.len() == lit.len() && s.iter().zip(lit.bytes()).all(|(&u, b)| u == u16::from(b))
}

/// Base-36 number (`FUN_14006e9d0`): `0-9`, then `A-Z` or `a-z` as 10..=35.
///
/// Other characters are skipped without affecting the value; arithmetic wraps like the
/// original's 32-bit `int`.
pub(crate) fn base36(s: &Units) -> i32 {
    c_string(s).iter().fold(0_i32, |accumulated, &u| match digit36(u) {
        Some(d) => accumulated.wrapping_mul(BASE36).wrapping_add(d),
        None => accumulated,
    })
}

fn digit36(u: u16) -> Option<i32> {
    match u {
        character::DIGIT_ZERO..=character::DIGIT_NINE => Some(i32::from(u) - DIGIT_ZERO_CODE),
        character::UPPERCASE_A..=character::UPPERCASE_Z => Some(i32::from(u) - UPPERCASE_A_CODE + LETTER_A_VALUE),
        character::LOWERCASE_A..=character::LOWERCASE_Z => Some(i32::from(u) - LOWERCASE_A_CODE + LETTER_A_VALUE),
        _ => None,
    }
}

/// Base-62 number of the v9 lane field: `0-9`, `A-Z` = 10..=35, `a-z` = 36..=61.
///
/// Any other character makes the whole value 0 (inlined in `FUN_1400896f0`).
pub(crate) fn base62(s: &Units) -> i32 {
    let mut accumulated = 0_i32;
    for &u in c_string(s) {
        let d = match u {
            character::DIGIT_ZERO..=character::DIGIT_NINE => i32::from(u) - DIGIT_ZERO_CODE,
            character::UPPERCASE_A..=character::UPPERCASE_Z => i32::from(u) - UPPERCASE_A_CODE + LETTER_A_VALUE,
            character::LOWERCASE_A..=character::LOWERCASE_Z => i32::from(u) - LOWERCASE_A_CODE + BASE62_LOWERCASE_A_VALUE,
            _ => return 0,
        };
        accumulated = accumulated.wrapping_mul(BASE62).wrapping_add(d);
    }
    accumulated
}

/// A `bar'tick` position as written in note lines (`FUN_14008cd20`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Position {
    /// Bar index.
    pub bar: i32,
    /// Tick offset inside the bar, in `@TICKS` units.
    pub tick: i32,
}

/// Parses `bar'tick`.
///
/// The text is split on `'`; any parts after the second are appended to the second without the
/// separator, and the tick is 0 when there is no second part.
///
/// # Errors
///
/// Fails on empty text, where Margrete reads the first part of an empty list.
pub(crate) fn position(s: &Units, line: u64) -> Result<Position, FormatError> {
    let parts = split(s, b'\'');
    let bar = parts.first().map(|p| int(p)).ok_or_else(|| FormatError::malformed("empty bar'tick position", line))?;
    let tick = if parts.len() >= 2 { int(&parts[1..].concat()) } else { 0 };
    Ok(Position { bar, tick })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn lines_split_on_cr_and_lf_and_stop_at_weof() {
        let got = lines("a\r\n\nb\rc\u{FFFF}d\n".as_bytes());
        let want = [(1, u("a")), (3, u("b")), (3, u("c"))];
        assert_eq!(got, want);
    }

    #[test]
    fn split_follows_getline() {
        assert_eq!(split(&u("a\t\tb\t"), b'\t'), [&u("a")[..], &[], &u("b")[..]]);
        assert_eq!(split(&[], b'\t'), Vec::<&Units>::new());
    }

    #[test]
    fn base36_skips_unknown_characters() {
        assert_eq!(base36(&u("1z")), 36 + 35);
        assert_eq!(base36(&u("1?Z")), 36 + 35);
        assert_eq!(base36(&u("")), 0);
    }

    #[test]
    fn base62_resets_on_unknown_characters() {
        assert_eq!(base62(&u("G")), 16);
        assert_eq!(base62(&u("z")), 61);
        assert_eq!(base62(&u("-")), 0);
    }

    #[test]
    fn position_joins_extra_parts() {
        assert_eq!(position(&u("3'120"), 1).unwrap(), Position { bar: 3, tick: 120 });
        assert_eq!(position(&u("3'1'20"), 1).unwrap(), Position { bar: 3, tick: 120 });
        assert_eq!(position(&u("3"), 1).unwrap(), Position { bar: 3, tick: 0 });
        assert_eq!(position(&u("3'"), 1).unwrap(), Position { bar: 3, tick: 0 });
    }

    #[test]
    fn substr_fails_only_past_the_end() {
        let s = u("ab");
        assert_eq!(substr(&s, 2, 1, 1).unwrap(), &[] as &[u16]);
        assert!(substr(&s, 3, 1, 1).is_err());
    }
}
