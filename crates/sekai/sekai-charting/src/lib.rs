//! Project SEKAI chart support for Lumina.
//!
//! Reads and writes Next-SEKAI level data (the JSON `{"bgmOffset", "entities"}` documents
//! Sonolus SEKAI engines play) without losing anything, and computes what an editor and a
//! preview need from it: beat-to-time conversion, timescale-group scrolling, connector and
//! attachment interpolation, and camera and stage animation.

// Rust guideline compliant 2026-10-09

#![allow(
    clippy::float_cmp,
    reason = "ports of the reference engine compare floats exactly, as it does"
)]

pub mod chart;
pub mod ease;
pub mod edit;
pub mod export;
pub mod frame;
mod integral;
pub mod kinds;
pub mod layout;
pub mod scene;
pub mod slide;
pub mod sus;
pub mod timing;

#[doc(inline)]
pub use sonolus_levels::{LevelError, ParseError, document};
