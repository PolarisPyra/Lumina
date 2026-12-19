//! Sonolus level documents independent of any engine's archetype vocabulary.

// Rust guideline compliant 2026-10-09

pub mod chart;
pub mod doc;
mod error;
pub mod package;

#[doc(inline)]
pub use error::{LevelError, ParseError};
