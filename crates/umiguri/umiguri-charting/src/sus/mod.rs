//! The `.sus` text chart format (File > Import, `ChuniChartSusParser`).
//!
//! See `docs/formats.md` §4. The importer (`FUN_14006de30`) matches every line against
//! `^#([a-zA-Z0-9]+)[ :]\s*([\s\S]*)$`, hands the key and value to the header parser and, when
//! that does not know the key, to the note parser. After the last line it converts positions to
//! ticks and builds the note tree the same way as the `.ugc` importer.

// Rust guideline compliant 2026-10-09

mod build;
mod header;
mod notes;

use std::collections::HashMap;

use chunithm_charting::model::{Chart, Direction, LongAttribute, NoteKind};

use chunithm_charting::format_error::FormatError;
use crate::normalization::{self, Upgrade};
use crate::ugc::read::text::{self, Units};

/// A chart imported from `.sus`.
#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    /// The imported chart.
    pub chart: Chart,
    /// What Margrete changed after the import, already applied to [`Self::chart`].
    ///
    /// The `.sus` importer never marks a chart as current, so Margrete always runs its legacy
    /// upgrade on it and lists these in its "the chart is fixed" message.
    pub upgrades: Vec<Upgrade>,
}

/// Reads a `.sus` chart.
///
/// The bytes are decoded like `.ugc` (UTF-8 with replacement, split at CR and LF, empty lines
/// skipped, stopping at U+FFFF). Lines that are not `#key value` or `#key:value`, unknown keys
/// and note lines whose key does not start with digits are ignored.
///
/// # Errors
///
/// Returns an error where Margrete throws: a note key of three characters or fewer, a hold,
/// slide or air-hold key of fewer than five characters, or `#REQUEST "ticks_per_beat 0"`
/// together with a `#TIL` speed.
pub fn read(bytes: &[u8]) -> Result<Import, FormatError> {
    let mut importer = Importer::new();
    for (line, units) in text::lines(bytes) {
        let Some((key, value)) = split_line(&units) else {
            continue;
        };
        if !header::parse(&mut importer, key, value) {
            notes::parse(&mut importer, key, value, line)?;
        }
    }
    let mut chart = build::build(importer)?;
    let upgrades = normalization::upgrade_legacy(&mut chart);
    Ok(Import { chart, upgrades })
}

/// Splits a line into key and value like the line regex.
///
/// The key is the run of ASCII letters and digits after `#`, which must be followed by a space
/// or `:`; the value is the rest of the line after leading white space. Like Margrete, which
/// passes the line to the regex as a C string, only the text before the first NUL is matched.
fn split_line(units: &Units) -> Option<(&Units, &Units)> {
    let units = units.split(|&u| u == 0).next().unwrap_or_default();
    let rest = units.strip_prefix(&[u16::from(b'#')])?;
    let n = rest.iter().take_while(|&&u| u8::try_from(u).is_ok_and(|b| b.is_ascii_alphanumeric())).count();
    if n == 0 || !matches!(rest.get(n).copied().and_then(|u| u8::try_from(u).ok()), Some(b' ' | b':')) {
        return None;
    }
    let value = &rest[n + 1..];
    let blank = value.iter().take_while(|&&u| is_space(u)).count();
    Some((&rest[..n], &value[blank..]))
}

/// The regex class `\s`, taken as ASCII white space: TAB, LF, VT, FF, CR and space.
///
/// Whether Margrete's `std::wregex` also counts other Unicode spaces has not been checked.
fn is_space(u: u16) -> bool {
    const TAB: u16 = 0x09;
    const CARRIAGE_RETURN: u16 = 0x0D;
    const SPACE: u16 = 0x20;
    matches!(u, TAB..=CARRIAGE_RETURN | SPACE)
}

/// A `#BPM` reference from a `#mmm08` line, resolved after the last line.
#[derive(Debug, Clone, Copy)]
struct BpmReference {
    bar: i32,
    index: i32,
    count: i32,
    id: i32,
}

/// One `#TILxx` speed item, converted to a tick after the last line.
#[derive(Debug, Clone, Copy)]
struct PendingSpeed {
    timeline: i32,
    bar: i32,
    tick: i32,
    speed: f64,
}

/// A note as the importer keeps it before the tree is built.
#[derive(Debug, Clone)]
struct RawNote {
    kind: NoteKind,
    attribute: LongAttribute,
    direction: Direction,
    x: i32,
    width: i32,
    timeline: i32,
    bar: i32,
    /// Index of the note's pair in its line.
    index: i32,
    /// Number of pairs in the note's line.
    count: i32,
    tick: i32,
    /// Sort rank among notes on the same tick; higher sorts first.
    priority: i32,
    /// Long-note channel from the key's sixth character.
    group: i32,
    /// Arena indices of child notes.
    children: Vec<usize>,
}

/// Initial ticks per bar: 192 per beat times 4 (`FUN_140069cf0` writes `0x300`).
const DEFAULT_TICKS_PER_BAR: i32 = 0x300;

/// Parser state (`ChuniChartSusParser`).
#[derive(Debug)]
struct Importer {
    chart: Chart,
    /// `#REQUEST "ticks_per_beat n"` times 4; only `#TIL` ticks use it.
    ticks_per_bar: i32,
    /// `#BPMxx` values by id.
    bpm_definitions: HashMap<i32, f64>,
    bpm_references: Vec<BpmReference>,
    speeds: Vec<PendingSpeed>,
    /// Timeline of following notes (`#HISPEED`).
    timeline: i32,
    /// Added to the bar of following note lines (`#MEASUREBS`).
    bar_offset: i32,
    /// Notes in file order.
    notes: Vec<RawNote>,
}

impl Importer {
    /// The state at the start of an import: the chart constructor's properties with `SOFFSET`
    /// and `CLICK` on, as for `.ugc`.
    fn new() -> Self {
        let mut chart = Chart::default();
        chart.metadata.start_offset = true;
        chart.metadata.use_click = true;
        Self {
            chart,
            ticks_per_bar: DEFAULT_TICKS_PER_BAR,
            bpm_definitions: HashMap::new(),
            bpm_references: Vec::new(),
            speeds: Vec::new(),
            timeline: 0,
            bar_offset: 0,
            notes: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn line_split_follows_the_regex() {
        let line = u("#TITLE \t \"A B\" ");
        let (key, value) = split_line(&line).unwrap();
        assert_eq!((key, value), (&u("TITLE")[..], &u("\"A B\" ")[..]));
        let line = u("#00002:4");
        assert_eq!(split_line(&line).unwrap(), (&u("00002")[..], &u("4")[..]));
        let line = u("#ab:");
        assert_eq!(split_line(&line).unwrap(), (&u("ab")[..], &[][..]));
        for bad in ["#", "# x", "#a", "#a_b c", "TITLE x", "#a\tb"] {
            assert!(split_line(&u(bad)).is_none(), "{bad:?}");
        }
    }
}
