//! CHUNITHM gameplay: judging, scoring, the clear gauge, skills and the sequences around a song.

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    reason = "note counts are far below 2^53, and the judging passes carry one frame's whole state"
)]

pub mod award;
pub mod chart_information;
pub mod effects;
mod frame_timing;
pub mod input;
pub mod intro;
pub mod judgment;
pub mod judgment_windows;
pub mod note_judge;
mod note_state;
pub mod notes_manager;
pub mod play_session;
pub mod score;
mod scroll_speed;
mod sound_event;

pub use award::AwardTiming;
pub use chart_information::ChartInformation;
pub use effects::{HitEffectKind, HitFlash, LaneGlow, LaneGlowKind, PopupEvent};
pub use input::{AIR_SENSOR_COUNT, GROUND_SENSOR_COUNT, InputState, TOTAL_SENSORS};
pub use intro::{PreChartIntroTimeline, pre_chart_intro_seconds};
pub use judgment::{Judgment, TimingDetail, evaluate_tier};
pub use judgment_windows::JudgeWindows;
pub use note_judge::{JudgeCue, JudgeFrame, JudgeSound, LoopCue, NoteJudge};
pub use note_state::{NoteState, is_air_action_judged, sustain_state};
pub use notes_manager::{NotesManager, should_spawn_note};
pub use play_session::PlaySession;
pub use score::{Rank, ScoreSummary, note_category};
pub use scroll_speed::step_scroll_speed;
pub use sound_event::SoundEvent;
