//! The Project SEKAI editor: editing Next-SEKAI level data in the main window.
//!
//! Level data is the engine's JSON (`LevelData`), plain or gzip-compressed as Sonolus servers
//! ship it. The shell's CHUNITHM / Project SEKAI switch puts the level on a vertical timeline in
//! the chart slot, with a perspective preview, a library of tempo, timescale, camera and stage
//! tracks and an inspector for the selected entity docked around it.

// Rust guideline compliant 2026-10-09

mod document;
mod form;
mod grid;
mod hud;
mod inspector;
mod library;
mod preview;
pub(crate) mod skin;
mod stage;
mod timeline;
mod workspace;

use std::path::Path;

pub(crate) use timeline::{paint_glyph, trim};
pub(crate) use workspace::{Command, DIVISIONS, SIZES, SPEED_RANGE, Tool, Workspace};

/// Whether `path` names Project SEKAI / Sonolus level data: `.json`, `.gz`, `.usc`, `.scp`, or
/// a file called `LevelData` as Sonolus servers name it.
#[must_use]
pub(crate) fn is_level(path: &Path) -> bool {
    has_json_extension(path)
        || path.extension().is_some_and(|e| {
            e.eq_ignore_ascii_case("gz")
                || e.eq_ignore_ascii_case("usc")
                || e.eq_ignore_ascii_case("scp")
        })
        || path
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("LevelData"))
}

/// Whether `path` ends in `.json`.
#[must_use]
pub(crate) fn has_json_extension(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
}
