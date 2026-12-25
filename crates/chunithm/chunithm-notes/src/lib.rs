//! Authoritative CHUNITHM note domain model and intrinsic note semantics.
//!
//! This crate owns canonical note types, attributes, flags, note-chain structures,
//! coordinate/Bezier geometry, `ExPromote` (`chusanApp.exe:0x0122f280`), `SLA` region
//! resolution (`0x0122edb0`), and `ProgJudge` sustain-tick rules (`0x0122b7e0`,
//! `0x01234160`, `0x012354b0`). File parsing, editor state, and rendering live outside
//! this crate and consume these definitions.

pub mod chain;
pub mod geometry;
pub mod id;
pub mod prog_judge;
pub mod time;
pub mod types;

pub use chain::{
    ExPromotionStats, NoteValidationError, SLA_TOLERANCE_HALF_TICKS, SoflanArea, apply_soflan_areas,
    build_ex_promotion_map, end_node, ex_promote_notes, has_air_child, max_note_tick,
    note_outside_standard_field, promoted_ex_direction, resolve_soflan_area, validate_note_tree,
};
pub use geometry::{
    EXTENDED_MAX_LANE, EXTENDED_MIN_LANE, FIELD_LANES, MODEL_HEIGHT_PER_C2S_HEIGHT, PathPoint, c2s_height_to_model,
    clamp_note_position, clamp_width, default_air_long_height, evaluate_bezier_1d, evaluate_bezier_2d,
    mirror_direction, mirror_lane, model_height_to_c2s, slide_path,
};
pub use id::ObjectId;
pub use prog_judge::{
    ChartNoteStats, DEFAULT_PROGRESS_JUDGE_AER, DEFAULT_PROGRESS_JUDGE_BPM, GroundLongJudges, LongTickKind,
    PROGRESS_JUDGE_LONGEST_STEP_384, ProgJudgeTick, aer_margin_ticks, collect_chart_note_stats,
    generate_air_long_ticks, generate_ground_long_ticks, progress_judge_step_384, progress_judge_step_ticks,
};
pub use time::{
    C2S_TICKS_PER_BAR, MODEL_TICKS_PER_C2S_TICK, TICKS_PER_BAR, TICKS_PER_BEAT, Tick, scale_c2s_ticks,
    tick_from_c2s, tick_to_c2s_bar_tick, ticks_to_c2s_length,
};
pub use types::{
    AirColor, AirCrushAxis, AirCrushColor, AirSeat, CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, DEFAULT_AIR_LONG_HEIGHT,
    Direction, ExAttribute, ExDirection, LongAttribute, MAX_AIR_HEIGHT, Note, NoteKind, SlideLineStyle,
};
