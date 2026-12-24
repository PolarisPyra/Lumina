//! The CHUNITHM interface, drawn directly from the game's own SurfRide `.srd` files.
//!
//! Renders the 4 official gameplay HUD SurfRide projects loaded from the user's CHUNITHM data
//! directory (`App/data/surfboard/`):
//! - `play/musicInfo/CHU_UI_Playing_00_v10.srd`:
//!   - `L_Playing_difficulty` (top difficulty wing banners, judgment bar + zero covers, shadow)
//!   - `L_Playing_gauge` + `L_Playing_gauge_stock_box` (gray back-meter, animated blue/gold fill,
//!     glowing leading-edge tip, `DMY_Frame` frame overlay, 12 clear gauge stock blocks, MAX COMBO
//!     and SCORE `CNUM` counters)
//!   - `L_Playing_music` (speed/mirror header, jacket, title/artist text slots, level + plus, track)
//! - `play/musicInfoChara/CHU_UI_Playing_01_v10.srd`:
//!   - `L_Playing_character` + `L_SkillData` (character portrait frame + skill icon; `L_Playing_Avatar`
//!     is intentionally skipped).
//! - `common/playerData/CHU_UI_PlayerData_00_v10.srd`:
//!   - `L_Playing_player` + `L_CHU_UI_Common_Rating_00` (nameplate, trophy, character icon, player
//!     name, level, colored rating `CNUM`, optional team bar).
//!
//!
//! - [`play_state`]: what the interface shows this frame.
//! - [`loading`]: the SurfRide projects, textures and fonts from the game folder.
//! - `play_screen`: gameplay HUD, skill cut-in and intro movie.
//! - `result_screen`: result screen after the song.
//! - [`bitmap_font`]: the game's `RFO` bitmap fonts.
//! - [`text_slots`]: text boxes drawn with the system font.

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

pub mod bitmap_font;
mod display_values;
pub mod loading;
mod play_screen;
pub mod play_state;
mod result_screen;
#[cfg(test)]
mod tests;
pub mod text_slots;
mod texture_lookup;

pub use loading::ChunithmSurfRideHud;
pub use play_screen::HudRenderPass;
pub use play_state::ChunithmHudState;
pub use text_slots::paint_surfride_text_slots;

/// Size the SurfRide scenes of the interface are laid out for, in scene units.
pub(crate) const SCENE_WIDTH: f32 = 1920.0;
pub(crate) const SCENE_HEIGHT: f32 = 1080.0;

