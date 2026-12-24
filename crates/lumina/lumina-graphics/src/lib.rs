//! Drawing primitives shared by every engine crate.
//!
//! - [`raster`]: records 2D sprites and 3D geometry into GPU meshes, and rasterizes them for tests.
//! - [`dds`]: DDS texture decoding and mip chains.
//! - [`camera`]: the playfield camera and its projection.
//! - [`ribbon`]: mitered corners for camera-facing ribbons.
//! - [`text_painting`]: shapes and paints single lines of interface text.
//! - [`text_slot`]: styled text boxes a scene asks the renderer to shape and draw.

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

pub mod camera;
pub mod dds;
pub mod raster;
pub mod ribbon;
pub mod text_painting;
pub mod text_slot;
