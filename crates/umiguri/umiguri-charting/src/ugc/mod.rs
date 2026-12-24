//! The `.ugc` text chart format (File > Export, the format of UMIGURI).
//!
//! See `docs/formats.md` §3. Margrete 1.9.3 only writes this format from the export command;
//! the writer reproduces `FUN_14007a180` byte for byte, including its sampling of curved slides.

// Rust guideline compliant 2026-10-09

pub(crate) mod read;
pub(crate) mod write;

pub use read::{Import, read};

pub use write::write;
