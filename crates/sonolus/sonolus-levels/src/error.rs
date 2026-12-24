//! Errors raised while reading Sonolus level data.

// Rust guideline compliant 2026-10-09

use std::fmt;

/// A level document could not be parsed.
///
/// Carries the byte offset where parsing stopped and what was expected there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    offset: usize,
    reason: &'static str,
}

impl ParseError {
    pub(crate) const fn new(offset: usize, reason: &'static str) -> Self {
        Self { offset, reason }
    }

    /// Byte offset in the input where parsing stopped.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// What the parser expected at [`Self::offset`].
    #[must_use]
    pub const fn reason(&self) -> &'static str {
        self.reason
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid level JSON at byte {}: {}",
            self.offset, self.reason
        )
    }
}

impl std::error::Error for ParseError {}

/// A level document parsed but does not have the shape of Sonolus level data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelError {
    /// The text is not valid JSON.
    Parse(ParseError),
    /// The root is not an object with an `entities` array.
    Shape(&'static str),
}

impl fmt::Display for LevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => error.fmt(f),
            Self::Shape(reason) => write!(f, "not Sonolus level data: {reason}"),
        }
    }
}

impl std::error::Error for LevelError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::Shape(_) => None,
        }
    }
}

impl From<ParseError> for LevelError {
    fn from(error: ParseError) -> Self {
        Self::Parse(error)
    }
}
