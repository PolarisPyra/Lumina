//! Loads everything the renderer needs from the player's CHUNITHM installation.
//!
//! No CHUNITHM assets are bundled. Given an installation root (or its `App/data`), this scans the
//! game's XML catalogs and loads stages, notefields, hit effects, note models and textures on demand.

pub mod character;
pub mod color_filter;
mod files;
pub mod hit_effect_scenes;
pub mod note_models;
pub mod playfield_textures;
pub mod prewarm_plan;
pub mod runtime_pack;
pub mod stage;
#[cfg(test)]
mod tests;
