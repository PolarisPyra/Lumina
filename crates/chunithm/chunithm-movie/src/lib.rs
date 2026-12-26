//! Background movies (`.usm`) decoded into textures in step with the song.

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

pub mod background_movie;

pub use background_movie::*;
