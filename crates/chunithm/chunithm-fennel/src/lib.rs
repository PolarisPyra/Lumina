//! SEGA Ruhuna (`.rfo`/`.rfz`) bitmap font decoder and Fennel text-slot layout/rendering.

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    clippy::unreadable_literal,
    reason = "screen coordinates, glyph atlas decoding, and font tables use float casts and binary literals"
)]

pub mod bitmap_font;
pub mod text_slots;

pub use bitmap_font::{RfoFont, RfoFontPack};
pub use text_slots::paint_surfride_text_slots;

/// Size the SurfRide scenes are laid out for, in scene units.
pub(crate) const SCENE_WIDTH: f32 = 1920.0;
pub(crate) const SCENE_HEIGHT: f32 = 1080.0;
