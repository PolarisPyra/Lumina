//! Lua script SLIDE support: script headers, the script catalog and the runner.
//!
//! Margrete's Insert > Script SLIDE dialog lists the `*.lua` files in `scripts/slide`, builds a
//! control for each header variable, and runs the script's `main` whenever a value changes. The
//! script fills the global `g_Elements` with `{x, width, tick}` tables that become the points of
//! a new SLIDE.
//!
//! ```no_run
//! use std::path::Path;
//! use lumina_scripting::{ScriptRunner, load_scripts};
//!
//! let scripts = load_scripts(Path::new("scripts/slide"))?;
//! let zigzag = scripts.iter().find(|script| script.key == "zigzag").expect("bundled script");
//! let mut runner = ScriptRunner::new(&zigzag.path);
//! let elements = runner.run([("length", 1920), ("division", 16)])?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! `docs/formats.md` describes the script header format and the run.

// Rust guideline compliant 2026-10-09

mod catalog;
mod header;
mod runner;

pub use catalog::{Script, load_scripts};
pub use header::{
    BEAT_DIVISIONS, Beat, ScriptHeader, TICKS_PER_MEASURE, Track, Variable, VariableKind, beat_value, parse_header, parse_int,
    truncate_f64,
};
pub use runner::{Element, RunError, RunErrorStatus, ScriptRunner};
