//! The command line (`CMargreteCommandLineInfo`) and File > New window, which starts another
//! Margrete with the window position on its command line (`FUN_1400ea590`).

// Rust guideline compliant 2026-10-09

use std::ffi::OsString;
use std::path::PathBuf;

/// The flag with the window's left edge, after its `/` or `-`.
const LEFT: &str = "windowPosLeft=";
/// The flag with the window's top edge.
const TOP: &str = "windowPosTop=";
/// How far File > New window moves the new window right and down from the current one.
const NEW_WINDOW_OFFSET: i32 = 15;

/// What the program was started with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CommandLine {
    /// The chart to open: the first argument that is not a flag.
    pub chart: Option<PathBuf>,
    /// The window's top-left corner, when both position flags are given.
    pub position: Option<(i32, i32)>,
}

/// Reads the arguments after the program name, as `CMargreteCommandLineInfo::ParseParam`
/// (`FUN_1400bcac0`) and MFC's `CCommandLineInfo` do.
///
/// A flag starts with `/` or `-`, and the position flags match case-insensitively as prefixes,
/// with the number read as `_wtoi` reads it. The position is used only when both are given.
/// On Windows no path starts with `/`; here an argument starting with `/` that is not a
/// position flag is a path. Other arguments starting with `-` are flags Margrete ignores.
pub(crate) fn parse(arguments: impl IntoIterator<Item = OsString>) -> CommandLine {
    let (mut chart, mut left, mut top) = (None, None, None);
    for argument in arguments {
        let text = argument.to_string_lossy();
        let flag = text.strip_prefix(['/', '-']);
        if let Some(value) = flag.and_then(|f| strip_prefix_ignoring_case(f, LEFT)) {
            left = Some(wtoi(value));
        } else if let Some(value) = flag.and_then(|f| strip_prefix_ignoring_case(f, TOP)) {
            top = Some(wtoi(value));
        } else if text.starts_with('-') {
            // A flag the original does not handle.
        } else if chart.is_none() {
            chart = Some(PathBuf::from(argument));
        }
    }
    CommandLine {
        chart,
        position: left.zip(top),
    }
}

/// The arguments File > New window passes for a window at `(left, top)`.
pub(crate) fn position_arguments((left, top): (i32, i32)) -> [String; 2] {
    [format!("/{LEFT}{left}"), format!("/{TOP}{top}")]
}

/// Where File > New window puts the new window: 15 pixels right of and below `window`
/// (left, top, right, bottom), moved back left and up as far as needed to keep its right and
/// bottom edges in `area`.
pub(crate) fn new_window_position(
    window: (i32, i32, i32, i32),
    area: Option<(i32, i32)>,
) -> (i32, i32) {
    let (left, top, right, bottom) = window;
    let (left, top, right, bottom) = (
        left + NEW_WINDOW_OFFSET,
        top + NEW_WINDOW_OFFSET,
        right + NEW_WINDOW_OFFSET,
        bottom + NEW_WINDOW_OFFSET,
    );
    let Some((area_right, area_bottom)) = area else {
        return (left, top);
    };
    (
        left + right.min(area_right) - right,
        top + bottom.min(area_bottom) - bottom,
    )
}

fn strip_prefix_ignoring_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// `_wtoi`: leading white space, an optional sign and the digits that follow; 0 if there are
/// none. Out-of-range values saturate, as the C runtime's do.
fn wtoi(text: &str) -> i32 {
    let text = text.trim_start();
    let (negative, digits) = match text.strip_prefix(['+', '-']) {
        Some(rest) => (text.starts_with('-'), rest),
        None => (false, text),
    };
    let mut value: i64 = 0;
    for digit in digits.chars().map_while(|c| c.to_digit(10)) {
        value = (value * 10 + i64::from(digit)).min(i64::from(i32::MAX) + 1);
    }
    let value = if negative { -value } else { value };
    i32::try_from(value).unwrap_or(if negative { i32::MIN } else { i32::MAX })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn reads_the_chart_and_the_position() {
        let line = parse(arguments(&[
            "/windowPosLeft=120",
            "/windowPosTop=-8",
            "/home/a/b.mgxc",
            "c.mgxc",
        ]));
        assert_eq!(
            line,
            CommandLine {
                chart: Some("/home/a/b.mgxc".into()),
                position: Some((120, -8))
            }
        );
        let line = parse(arguments(&["-WINDOWPOSTOP=5x", "chart.ugc"]));
        assert_eq!(
            line,
            CommandLine {
                chart: Some("chart.ugc".into()),
                position: None
            }
        );
        assert_eq!(
            parse(arguments(&["-windowposleft=", "/windowPosTop= 7", "-x"])).position,
            Some((0, 7))
        );
    }

    #[test]
    fn round_trips_the_new_window_arguments() {
        assert_eq!(
            parse(position_arguments((-3, 40)).map(OsString::from)).position,
            Some((-3, 40))
        );
    }

    #[test]
    fn new_window_stays_in_the_area() {
        assert_eq!(
            new_window_position((100, 50, 900, 650), Some((1920, 1080))),
            (115, 65)
        );
        assert_eq!(
            new_window_position((1200, 500, 1920, 1080), Some((1920, 1080))),
            (1200, 500)
        );
        assert_eq!(new_window_position((0, 0, 1280, 800), None), (15, 15));
    }

    #[test]
    fn wtoi_saturates() {
        assert_eq!(wtoi("99999999999"), i32::MAX);
        assert_eq!(wtoi("-99999999999"), i32::MIN);
        assert_eq!(wtoi("+12abc"), 12);
    }
}
