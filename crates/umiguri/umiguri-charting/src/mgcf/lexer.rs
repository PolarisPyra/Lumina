//! Line splitting and the lenient number and boolean parsing of the `MGCF0` reader.
//!
//! Margrete parses numbers with the C runtime (`_wtoi`, `wcstod`), so a malformed value reads as
//! the longest valid prefix, or 0. These helpers reproduce that so text charts load the same way.

// Rust guideline compliant 2026-10-09

/// Splits a line into tab-separated tokens like `std::getline(stream, token, L'\t')` does:
/// empty tokens between tabs are kept, a single trailing tab adds no token.
pub(crate) fn tokens(line: &str) -> Vec<&str> {
    let mut out: Vec<&str> = line.split('\t').collect();
    if out.len() > 1 && out.last() == Some(&"") {
        out.pop();
    }
    out
}

/// Length of the leading `[+-]?digits` run after optional leading whitespace.
fn int_prefix(s: &str) -> &str {
    let s = s.trim_start();
    let sign = usize::from(s.starts_with(['+', '-']));
    let digits = s[sign..].bytes().take_while(u8::is_ascii_digit).count();
    &s[..sign + digits]
}

/// Parses an integer like `_wtoi`: longest valid prefix, 0 when there is none, saturating on
/// overflow.
pub(crate) fn integer(s: &str) -> i32 {
    let prefix = int_prefix(s);
    if prefix.trim_start_matches(['+', '-']).is_empty() {
        return 0;
    }
    prefix.parse::<i64>().map_or_else(
        |_too_long| {
            if prefix.starts_with('-') { i32::MIN } else { i32::MAX }
        },
        |v| i32::try_from(v).unwrap_or(if v < 0 { i32::MIN } else { i32::MAX }),
    )
}

/// Parses a decimal floating-point number like `wcstod`: longest valid prefix, 0 when none.
pub(crate) fn float(s: &str) -> f64 {
    let s = s.trim_start();
    let b = s.as_bytes();
    let digits_from = |i: usize| i + b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    let mut end = usize::from(s.starts_with(['+', '-']));
    let int_end = digits_from(end);
    let mut mantissa_digits = int_end - end;
    end = int_end;
    if b.get(end) == Some(&b'.') {
        let fraction_end = digits_from(end + 1);
        mantissa_digits += fraction_end - end - 1;
        end = fraction_end;
    }
    if mantissa_digits == 0 {
        return 0.0;
    }
    if matches!(b.get(end), Some(b'e' | b'E')) {
        let exponent_start = end + 1 + usize::from(matches!(b.get(end + 1), Some(b'+' | b'-')));
        let exponent_end = digits_from(exponent_start);
        if exponent_end > exponent_start {
            end = exponent_end;
        }
    }
    s[..end].parse().unwrap_or(0.0)
}

/// Parses a boolean the way Margrete does (`FUN_140003590`): only these exact spellings are true.
pub(crate) fn boolean(s: &str) -> bool {
    matches!(s, "1" | "true" | "y" | "yes" | "enable" | "enabled")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_follow_getline_rules() {
        assert_eq!(tokens("a\t\tb"), ["a", "", "b"]);
        assert_eq!(tokens("a\t"), ["a"]);
        assert_eq!(tokens("a\t\t"), ["a", ""]);
        assert_eq!(tokens("a b"), ["a b"]);
    }

    #[test]
    fn int_reads_prefix() {
        assert_eq!(integer("  -12xyz"), -12);
        assert_eq!(integer("N"), 0);
        assert_eq!(integer("-"), 0);
        assert_eq!(integer("99999999999"), i32::MAX);
        assert_eq!(integer("-99999999999999999999999"), i32::MIN);
    }

    #[test]
    fn float_reads_prefix() {
        assert!((float("1.5e2x") - 150.0).abs() < f64::EPSILON);
        assert!((float("-.25") + 0.25).abs() < f64::EPSILON);
        assert!((float("3e") - 3.0).abs() < f64::EPSILON);
        assert!(float(".").abs() < f64::EPSILON);
        assert!(float("N").abs() < f64::EPSILON);
    }

    #[test]
    fn boolean_is_case_sensitive() {
        assert!(boolean("yes"));
        assert!(!boolean("Yes"));
        assert!(!boolean("0"));
    }
}
