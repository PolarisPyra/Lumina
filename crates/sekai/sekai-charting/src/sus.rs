//! Native SEKAI score rows, indexed without normalizing timing or line endings.
//!
//! Duplicate rows are distinct. A slot represents an exact fraction of its measure.
//! The second byte of a BPM slot is part of an identifier, never a note width.

// Rust guideline compliant 2026-10-09

mod clock;
#[doc(inline)]
pub use clock::Clock;

use std::ops::Range;

/// Digits of the measure number that starts a row's key.
const MEASURE_DIGITS: usize = 3;
/// Characters of one cell.
const CELL_LENGTH: usize = 2;

/// A row of two-character cells in the source document.
#[derive(Debug, Clone)]
pub struct Row {
    /// Printed measure number before any measure offset.
    pub measure: u16,
    /// Raw channel including lane and optional stream identifier.
    pub channel: String,
    cells: Range<usize>,
}

/// Editable score with byte offsets into its original UTF-8 source.
#[derive(Debug, Clone)]
pub struct Score {
    text: String,
    rows: Vec<Row>,
}

/// An invalid cell or row location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellError;

impl std::fmt::Display for CellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("expected an existing score slot and two base-36 characters")
    }
}

impl std::error::Error for CellError {}

impl Score {
    /// Indexes recognized rows and retains other lines verbatim.
    ///
    /// # Errors
    /// Reports the first malformed recognized grid row or a missing grid.
    pub fn parse(text: String) -> Result<Self, String> {
        let mut rows = Vec::new();
        let mut offset = 0;
        for (line_number, line) in text.split_inclusive('\n').enumerate() {
            offset += line.len();
            let Some((key, body)) = line
                .trim_start_matches('\u{feff}')
                .strip_prefix('#')
                .and_then(|s| s.split_once(':'))
            else {
                continue;
            };
            let Some(measure) = key.get(..MEASURE_DIGITS).and_then(|s| s.parse::<u16>().ok()) else {
                continue;
            };
            let channel = &key[MEASURE_DIGITS..];
            match channel.as_bytes() {
                b"08" | [b'1' | b'5', _] | [b'2' | b'3' | b'9', _, _] => (),
                _ => continue,
            }
            let cells = body.trim();
            if cells.is_empty()
                || !cells.len().is_multiple_of(CELL_LENGTH)
                || !cells.bytes().all(|b| b.is_ascii_alphanumeric())
            {
                return Err(format!("Invalid score grid at line {}", line_number + 1));
            }
            let start = offset - body.trim_start().len();
            rows.push(Row {
                measure,
                channel: channel.to_owned(),
                cells: start..start + cells.len(),
            });
        }
        if rows.is_empty() {
            return Err("Score contains no supported grid rows".into());
        }
        Ok(Self { text, rows })
    }

    /// Returns the complete edited source, including unrecognized directives.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.text
    }

    /// Iterates rows and their corresponding cells in file order.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = (&Row, &str)> {
        self.rows
            .iter()
            .map(|row| (row, &self.text[row.cells.clone()]))
    }

    /// Replaces a zero-based slot without changing the row resolution.
    ///
    /// # Errors
    /// Rejects invalid positions or tokens before modifying the score.
    pub fn replace(&mut self, row: usize, slot: usize, token: &str) -> Result<(), CellError> {
        let cells = &self.rows.get(row).ok_or(CellError)?.cells;
        if slot >= cells.len() / CELL_LENGTH
            || token.len() != CELL_LENGTH
            || !token.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(CellError);
        }
        let start = cells.start + CELL_LENGTH * slot;
        self.text.replace_range(start..start + CELL_LENGTH, token);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Score;

    #[test]
    fn duplicate_rows_keep_independent_grids() {
        let text = "\u{feff}#0039a0:1400\r\n#UNKNOWN x\n#0039a0:  0014  ";
        let mut score = Score::parse(text.into()).unwrap();
        assert!(score.replace(0, usize::MAX, "12").is_err());
        assert!(score.replace(1, 0, "é").is_err());
        assert_eq!(score.source(), text);
        score.replace(1, 1, "2a").unwrap();
        assert_eq!(score.source(), text.replace("0014", "002a"));
    }
}
