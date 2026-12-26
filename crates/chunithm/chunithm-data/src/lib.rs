//! Everything the engine reads from a CHUNITHM game folder that is not a texture, a model or a sound.
//!
//! - [`installation`]: finds the data folder and its option packs from the folder the user picks.
//! - [`catalog`]: stages, frames, nameplates, trophies, characters and movies by ID.
//! - [`music`] and [`skills`]: songs and skills with their rules.
//! - [`database`]: the binary tables of `App/data/db` and the XML game tables.
//! - [`judge_timing`]: the judgment windows of `App/bin/JudgeTiming.ini`.
//! - [`profile`]: the local player's scores and rating.
//! - [`GameData`]: one scanned folder, shared by every engine crate.

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    clippy::unreadable_literal,
    reason = "3D graphics math, binary format parsers, and shader state structs naturally use float casts, coordinate names, and multi-field draw pipelines"
)]

pub mod cache;
pub mod catalog;
pub mod database;
mod game_data;
mod ini;
pub mod installation;
pub mod judge_timing;
pub mod music;
pub mod profile;
pub mod skills;
#[cfg(test)]
mod test_support;
pub mod xml;

pub use catalog::ChunithmCatalog;
pub use database::ChunithmDatabase;
pub use game_data::GameData;
pub use installation::{ChunithmRoots, resolve_chunithm_roots};
pub use judge_timing::JudgeTiming;
