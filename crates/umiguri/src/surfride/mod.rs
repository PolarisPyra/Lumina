//! SEGA SurfRide `.srd` (`VTBF`/`SRFF`) binary parser, animation evaluator, and gameplay HUD
//! renderer.

pub mod hud;
pub mod model;
pub mod player;
pub mod preview;
pub mod vtbf;

pub use hud::{ChunithmHudState, ChunithmSurfRideHud, PreChartIntroTimeline};
pub use model::{
    SrdAnimation, SrdCamera, SrdCast, SrdCastData, SrdExtParam, SrdFont, SrdFontParam, SrdLayer,
    SrdProject, SrdScene, SrdSceneAnim, SrdTexture,
};
pub use player::{
    MaskedCropKey, NumberOverride, SurfRideOverrides, SurfRideTextSlot, SurfRideTextureResolver,
    TextSlotAlign, TextSlotVAlign, TextureOverride, bake_masked_crop, render_layer,
    render_layer_with_overlay, resolve_chained_anim,
};
pub use preview::{SrdCorpusPreviewer, SrdFileEntry, pick_default_anim_name};
