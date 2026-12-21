//! Readers and writers for Margrete chart files.
//!
//! - [`mgxc`]: the native binary chart format.
//! - [`mgcf`]: the `MGCF0` text chart format (File > Open and the clipboard).
//! - [`ugc`]: the `.ugc` text format written by File > Export.
//! - [`sus`]: the `.sus` text format read by File > Import.
//! - [`ugr`]: the `.ugr` course rule file written by Tools > Create Course.
//!
//! All readers take bytes and return a [`margrete_model::Chart`]; the chart writers take a chart
//! and return bytes or text, so file I/O stays with the caller.

// Rust guideline compliant 2026-10-09

mod error;
mod fixup;
pub mod c2s;
pub mod mgcf;
pub mod mgxc;
pub mod sus;
pub mod ugc;
pub mod ugr;

pub use error::FormatError;
pub use fixup::{Upgrade, UpgradeKind};
