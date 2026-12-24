//! `.ugc` import (`FUN_14007d5e0` and the parsers it calls).
//!
//! The importer reads `@` header lines and `#` note lines in one pass, keeps every note in a
//! flat list, and builds the note tree after the last line. Malformed lines are skipped the way
//! Margrete skips them; inputs that crash Margrete are reported as errors instead.

// Rust guideline compliant 2026-10-09

pub(crate) mod build;
mod header;
mod legacy;
mod modern;
mod raw;
pub(crate) mod sort;
pub(crate) mod text;

use chunithm_charting::model::Chart;

use chunithm_charting::format_error::FormatError;
use crate::normalization::{self, Upgrade};
use raw::Importer;

/// Field separator inside a line.
const TAB: u8 = b'\t';

/// First version written with `bar'tick:` note lines.
const MODERN_LINES_SINCE: u32 = 4;

/// Last version written with TAB-separated note lines.
const LAST_LEGACY_LINES_VERSION: u32 = 3;

/// Last version read by the first `bar'tick:` parser (`FUN_140087180`), which ignores a `#` line without text.
const LAST_FIRST_MODERN_PARSER_VERSION: u32 = 8;

/// A chart imported from `.ugc`.
#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    /// The imported chart.
    pub chart: Chart,
    /// Whether the file predates `@VER 8`.
    pub legacy: bool,
    /// What Margrete changed when it opened a legacy file, already applied to [`Self::chart`].
    ///
    /// Margrete lists these in its "the chart is fixed" message. Empty for newer files.
    pub upgrades: Vec<Upgrade>,
}

/// Reads a `.ugc` chart.
///
/// The bytes are decoded as UTF-8, replacing invalid sequences. Lines Margrete would ignore
/// (unknown tags, malformed notes, a byte-order mark in front of the first line) are ignored.
///
/// # Errors
///
/// Returns an error for input that makes Margrete crash or throw: a bare `@` or `#` line where
/// a token is required, an empty position, a note field read past the end of its line, a child
/// line before any long note, or `@TICKS 0`.
pub fn read(bytes: &[u8]) -> Result<Import, FormatError> {
    let mut importer = Importer::new();
    for (line, units) in text::lines(bytes) {
        let Some((&first, rest)) = units.split_first() else {
            continue;
        };
        if first == u16::from(b'@') {
            let tokens = text::split(rest, TAB);
            header::parse(&mut importer, &tokens, line)?;
        } else if first == u16::from(b'#') {
            let tokens = text::split(rest, TAB);
            match importer.version {
                0 => {}
                1..=LAST_LEGACY_LINES_VERSION => legacy::parse(&mut importer, &tokens, line)?,
                MODERN_LINES_SINCE..=LAST_FIRST_MODERN_PARSER_VERSION => {
                    if let Some(token) = tokens.first() {
                        modern::parse(&mut importer, token, line)?;
                    }
                }
                _ => {
                    let token = tokens.first().ok_or_else(|| FormatError::malformed("empty note line", line))?;
                    modern::parse(&mut importer, token, line)?;
                }
            }
        }
    }
    if importer.version >= MODERN_LINES_SINCE {
        importer.close_head();
    }
    let legacy = !importer.modern;
    let mut chart = build::build(importer)?;
    let upgrades = if legacy { normalization::upgrade_legacy(&mut chart) } else { Vec::new() };
    Ok(Import { chart, legacy, upgrades })
}
