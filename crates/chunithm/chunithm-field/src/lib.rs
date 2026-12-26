//! CHUNITHM playfield renderer.
//!
//! Draws the stage, notefield, notes, hit effects and play interface from the player's own CHUNITHM
//! installation, in the draw order of the game's `LayerTableRecord.bin`.

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    clippy::unreadable_literal,
    reason = "screen coordinates, animation frames and font tables use float casts, coordinate names and data literals"
)]

mod air_crush;
mod air_notes;
pub mod assets;
mod counters;
mod field;
mod ground_notes;
mod hit_effects;
mod play_interface;
mod scene;
mod scroll_range;
#[cfg(test)]
mod tests;

pub use assets::runtime_pack::{
    ChunithmRuntimePack, catalog_for_directory, get_or_load_pack, has_valid_data_directory, rescan_pack,
    try_get_loaded_pack,
};
pub use scene::render_scene;
