//! Readers and writers for the chart files of the UMIGURI family of tools.
//!
//! - [`mgxc`]: the native binary chart format.
//! - [`mgcf`]: the `MGCF0` text chart format (File > Open and the clipboard).
//! - [`ugc`]: the `.ugc` text format written by File > Export.
//! - [`sus`]: the `.sus` text format read by File > Import.
//! - [`ugr`]: the `.ugr` course rule file written by Tools > Create Course.
//!
//! All readers take bytes and return a [`Chart`](chunithm_charting::model::Chart); the chart writers
//! take a chart and return bytes or text, so file I/O stays with the caller.

pub mod mgcf;
pub mod mgxc;
mod normalization;
pub mod sus;
pub mod ugc;
pub mod ugr;

pub use normalization::{Upgrade, UpgradeKind};
