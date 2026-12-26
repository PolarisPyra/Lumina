//! Generic SEGA AcroArts engine for CHUNITHM stages (`st_*.afb`), notefields (`nf_*.afb`),
//! and gameplay hit/hold VFX (`CHU_EF_*.afb`).
//!
//! Format stack:
//! - [`yabx`]: SEGA `YABX` binary object database (`stevia::Database`, `uva::AnimDatabase`).
//! - [`svo`]: SEGA `AVTS` (`.svo`) 3D models, materials, triangle strips, and embedded `.dds`.
//! - [`uvc`]: SEGA `CVU` (`.uvc`) quantized UV-scroll and transform animations.
//! - [`afnc`]: SEGA `FILS`/`AFNC`/`AFRC` scene graphs, cameras, lights, particles, and [`NoteFieldStyle`].
//! - [`player`]: Live GPU mesh playback for stages and gameplay VFX.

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

pub mod afnc;
pub mod locus;
pub mod animation_tracks;
pub mod particle;
pub mod particle2d;
pub mod particle3d;
pub mod player;
pub mod solid;

pub use chunithm_stevia as svo;
pub use chunithm_uva as uvc;
pub use chunithm_yabukita as yabx;

use std::io::Read;

use flate2::read::GzDecoder;

pub use afnc::{AfncScene, NoteFieldStyle, StageEffectUseList, StageStaticSplit};
pub use player::{
    IR_HEIGHT_TABLE, ir_sensor_bar_flags, paint_air_float_scene, paint_air_hold_keep_scene,
    paint_counter_scene, paint_notefield_scene, paint_stage_scene, paint_stage_scene_dynamic,
    paint_stage_scene_static, paint_svo_model_at, paint_effect_instance,
    paint_effect_instance_filtered, paint_effect_instance_on_lane, paint_effect_instance_seeded,
    paint_effect_instance_tagged,
};

/// Decompresses gzip-compressed scene bytes.
#[must_use]
pub fn gunzip(compressed: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = GzDecoder::new(compressed);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out).ok()?;
    Some(out)
}

/// Parses a gzip-compressed AcroArts `.afb.gz` into an [`AfncScene`].
#[must_use]
pub fn parse_afb_gzip(compressed: &[u8]) -> Option<AfncScene> {
    let raw = gunzip(compressed)?;
    AfncScene::parse(&raw)
}

/// Parses a gzip-compressed notefield `nf_*.afb.gz` into a [`NoteFieldStyle`].
#[must_use]
pub fn parse_notefield_gzip(compressed: &[u8], line_color_name: &str) -> NoteFieldStyle {
    match gunzip(compressed) {
        Some(raw) => NoteFieldStyle::from_notefield_afb(&raw, line_color_name),
        None => NoteFieldStyle::default(),
    }
}
