//! Error type shared by all readers and writers.

// Rust guideline compliant 2026-10-09

use std::backtrace::Backtrace;
use std::fmt;

/// What went wrong while reading or writing a chart file.
#[derive(Debug)]
pub enum ErrorKind {
    Io(std::io::Error),
    /// The data ended in the middle of a record.
    Truncated {
        wanted: usize,
    },
    /// The file does not start with a known signature.
    BadMagic,
    /// The format version is newer or older than this reader supports.
    UnsupportedVersion(i32),
    /// Structurally invalid data.
    Malformed(String),
}

/// Failure to read or write a chart file.
///
/// The message names the byte offset or line where the problem was found, so users can
/// report or repair the file.
#[derive(Debug)]
pub struct FormatError {
    kind: ErrorKind,
    /// Byte offset (binary formats) or 1-based line number (text formats), when known.
    position: Option<u64>,
    backtrace: Backtrace,
}

impl FormatError {
    /// An error of `kind` found at `position`.
    #[must_use]
    pub fn new(kind: ErrorKind, position: Option<u64>) -> Self {
        Self { kind, position, backtrace: Backtrace::capture() }
    }

    /// Structurally invalid data at `position`.
    #[must_use]
    pub fn malformed(message: impl Into<String>, position: u64) -> Self {
        Self::new(ErrorKind::Malformed(message.into()), Some(position))
    }

    /// Whether the error came from the underlying reader or writer.
    #[must_use]
    pub fn is_io(&self) -> bool {
        matches!(self.kind, ErrorKind::Io(_))
    }

    /// Whether the file is not of the expected format at all.
    #[must_use]
    pub fn is_bad_magic(&self) -> bool {
        matches!(self.kind, ErrorKind::BadMagic)
    }

    /// Whether the file uses an unsupported format version.
    #[must_use]
    pub fn is_unsupported_version(&self) -> bool {
        matches!(self.kind, ErrorKind::UnsupportedVersion(_))
    }

    /// Byte offset or line number where the error was detected.
    #[must_use]
    pub fn position(&self) -> Option<u64> {
        self.position
    }
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ErrorKind::Io(e) => write!(f, "I/O error: {e}")?,
            ErrorKind::Truncated { wanted } => write!(f, "file is truncated ({wanted} more bytes expected)")?,
            ErrorKind::BadMagic => write!(f, "not a Margrete chart file (unknown signature)")?,
            ErrorKind::UnsupportedVersion(v) => write!(f, "unsupported format version {v}")?,
            ErrorKind::Malformed(m) => write!(f, "{m}")?,
        }
        if let Some(p) = self.position {
            write!(f, " (at position {p})")?;
        }
        if self.backtrace.status() == std::backtrace::BacktraceStatus::Captured {
            write!(f, "\n{}", self.backtrace)?;
        }
        Ok(())
    }
}

impl std::error::Error for FormatError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ErrorKind::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for FormatError {
    fn from(e: std::io::Error) -> Self {
        Self::new(ErrorKind::Io(e), None)
    }
}
