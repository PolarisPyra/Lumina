//! SEGA SurfRide `.srd` (`VTBF`/`SRFF`) binary parser, animation evaluator, and gameplay HUD
//! renderer.

pub mod hud;
pub mod model;
pub mod player;
pub mod vtbf;

pub use hud::{ChunithmHudState, ChunithmSurfRideHud};
pub use model::{SrdAnimation, SrdCast, SrdCastData, SrdLayer, SrdProject, SrdScene, SrdTexture};
pub use player::{
    NumberOverride, SurfRideOverrides, SurfRideTextSlot, SurfRideTextureResolver, TextSlotAlign, TextureOverride,
    render_layer,
};
