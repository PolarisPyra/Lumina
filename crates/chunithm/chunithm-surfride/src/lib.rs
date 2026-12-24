//! SEGA SurfRide `.srd` (`VTBF`/`SRFF`) layouts: the binary parser, the animation evaluator and the
//! renderer that draws a layer onto a framebuffer.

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

pub mod model;
pub mod player;
pub mod preview;
pub mod vtbf;

pub use lumina_graphics::text_slot::{SurfRideFontParameter, SurfRideTextSlot, TextSlotAlign, TextSlotVAlign};
pub use model::{
    SurfRideAnimation, SurfRideCamera, SurfRideCast, SurfRideCastData, SurfRideExtendedParameter, SurfRideFont, SurfRideLayer, SurfRideProject, SurfRideScene,
    SurfRideSceneAnimation, SurfRideTexture,
};
pub use player::{
    MaskedCropKey, NumberOverride, SurfRideOverrides, SurfRideTextureResolver, TextureOverride,
    ANIMATION_FRAMES_PER_SECOND, bake_masked_crop, looped_animation_frame, animation_end_frame, render_layer, render_layer_with_overlay,
    resolve_chained_animation,
};
pub use preview::{SurfRideCorpusPreviewer, SurfRideFileEntry, pick_default_animation_name};
