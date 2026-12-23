//! Native Linux/GPUI implementation of UMIGURI's main 3D game view, gameplay engine,
//! pluggable skin system (built-in UMIGURI skin + runtime CHUNITHM game-folder loader
//! powered by SEGA SurfRide `.srd` and AcroArts `.afb`/`.svo`/`.uvc`), and in-game settings.

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    clippy::unreadable_literal,
    reason = "3D graphics math, binary format parsers (AFNC/SVO/UVC/SRD), and shader state structs naturally use float casts, coordinate names, and multi-field draw pipelines"
)]

pub mod acroarts;
pub mod assets;
pub mod bga_movie;
pub mod camera;
pub mod chart;
pub mod chunithm_db;
pub mod chunithm_fs;
mod chunithm_skin;
pub mod dds;
pub mod engine;
pub mod input;
pub mod profile;
pub mod raster;
pub mod render;
pub mod rfo_font;
pub mod settings;
pub mod surfride;
pub mod windows;

pub use camera::{Camera, FIELD_HALF_WIDTH, FIELD_LANE_WIDTH, FIELD_Z_FAR, FIELD_Z_NEAR, VIEWPORT_HEIGHT, VIEWPORT_WIDTH};
pub use chart::CompiledChart;
pub use dds::Texture;
pub use engine::{
    GameEngine, Judgment, LaneGlow, LaneGlowKind, PopupEvent, Rank, ScoreSummary, SoundEvent, TimingDetail,
};
pub use input::{AIR_SENSOR_COUNT, GROUND_SENSOR_COUNT, InputState, TOTAL_SENSORS};
pub use chunithm_skin::{paint_surfride_text_slots, pre_chart_intro_secs};
pub use raster::{Framebuffer, GpuTexture, HudTextCache, RendererCache};
pub use render::{ChartMeta, paint_game_view};
pub use settings::{
    ChunithmFps, DEFAULT_KEYMAP, FieldBgTheme, FieldInfo, FieldLineColor, FieldLines, JudgeDetail, JudgePos,
    JudgeSeCond, SCROLL_SPEED_SONIC, SkinMode, UmiguriSettings,
};
pub use windows::JudgeWindows;
