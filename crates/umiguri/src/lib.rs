//! Native Linux/GPUI implementation of UMIGURI's main 3D game view, gameplay engine,
//! authentic playfield textures, and in-game settings.
//!
//! All camera parameters, field dimensions, hi-speed formulas, judgment windows, scoring rules,
//! DDS textures, and option tables are derived from UMIGURI NEXT (`Win2.12.0`).

pub mod assets;
pub mod camera;
pub mod chart;
pub mod dds;
pub mod engine;
pub mod input;
pub mod raster;
pub mod render;
pub mod settings;
pub mod windows;

pub use camera::{Camera, FIELD_HALF_WIDTH, FIELD_LANE_WIDTH, FIELD_Z_FAR, FIELD_Z_NEAR, VIEWPORT_HEIGHT, VIEWPORT_WIDTH};
pub use chart::CompiledChart;
pub use dds::Texture;
pub use engine::{
    GameEngine, Judgment, LaneGlow, LaneGlowKind, PopupEvent, Rank, ScoreSummary, SoundEvent, TimingDetail,
};
pub use input::{AIR_SENSOR_COUNT, GROUND_SENSOR_COUNT, InputState, TOTAL_SENSORS};
pub use raster::{GpuTexture, RendererCache};
pub use render::{ChartMeta, paint_game_view};
pub use settings::{
    DEFAULT_KEYMAP, FieldBgTheme, FieldInfo, FieldLineColor, FieldLines, JudgeDetail, JudgePos, JudgeSeCond,
    SCROLL_SPEED_SONIC, UmiguriSettings,
};
pub use windows::JudgeWindows;
