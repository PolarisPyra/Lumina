//! The game view: one entry point that renders a chart with the CHUNITHM or the UMIGURI skin.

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

mod frame_cache_key;
mod game_view;
mod scene;
mod viewport;

pub use game_view::paint_game_view;
pub use scene::{render_3d_scene, render_3d_scene_with_text};
pub use viewport::fit_16_9;
