//! UMIGURI playfield renderer.
//!
//! Reproduces UMIGURI NEXT's 3D playfield and play header from the textures in
//! `crates/umiguri/assets` (`game_pretty.js` `Bi()` / `Fi()`).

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
mod air_hit_effects;
mod air_notes;
pub mod assets;
mod background;
mod combo_counter;
mod field;
mod ground_hit_effects;
mod ground_notes;
mod judgment_popups;
mod play_interface;
mod scene;
mod scroll_range;

/// Values of `NoteState::long_state`, the sustain state of a long note.
mod long_state {
    pub(crate) const PENDING: u8 = 0;
    pub(crate) const HELD: u8 = 1;
    pub(crate) const RELEASED: u8 = 2;
    /// Missed; it needs a new grab.
    pub(crate) const MISSED: u8 = 3;
    pub(crate) const DONE: u8 = 5;
}

pub use play_interface::paint_play_header_hud;
pub use scene::render_scene;
