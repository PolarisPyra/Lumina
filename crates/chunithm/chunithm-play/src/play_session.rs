//! The gameplay state machine: advances every note, judgment, effect and sound of a chart by one frame.
//!
//! The judging order follows UMIGURI (`Ci()`, `Fi()`, `Ti()`, `Y()`, `Pi()`, `Vt`); the timing leads,
//! gauge, skills and song-end sequence follow `chusanApp.exe`.

use std::sync::Arc;

use chunithm_fumen::playback::{CompiledChart, PlayNoteKind};
use chunithm_data::database::{ChunithmDatabase, GaugeDifficultySpecification};
use chunithm_data::judge_timing::JudgeTiming;
use chunithm_data::skills::SkillRules;
use crate::award::AwardTiming;
use crate::effects::{HitFlash, LaneGlow, LaneGlowKind, PopupEvent};
use crate::frame_timing::{FRAMES_PER_SECOND, METRONOME_LEAD};
use crate::input::{InputState, LANE_COUNT};
use crate::intro::pre_chart_skill_sound_time;
use crate::notes_manager::NotesManager;
use crate::judgment_windows::JudgeWindows;
use crate::note_judge::{JudgeFrame, JudgeSound, NoteJudge};
use crate::note_state::{NoteState, guide_length, note_is_permanently_done, sustain_state};
use crate::score::{ALL_JUSTICE_CRITICAL_SCORE, Rank, ScoreSummary};
use crate::sound_event::SoundEvent;
use lumina_graphics::camera::{AIR_BASE_Y, air_height_to_y};
use lumina_play_settings::{PlaySettings, SkinMode};

pub(crate) use recording::TickHit;

mod autoplay;
mod clear_gauge;
mod guide_sounds;
mod player_input;
mod recording;
mod seek;
#[cfg(test)]
mod tests;

/// Entries of the per-block gauge tables.
const GAUGE_BLOCK_COUNT: usize = 12;
/// The most blocks a CHUNITHM gauge can have.
const MAX_GAUGE_BLOCKS: u8 = 12;
/// Default point capacity of each gauge block, for when no gauge table is loaded.
const DEFAULT_GAUGE_BLOCK_POINTS: [f64; GAUGE_BLOCK_COUNT] = [
    12_000.0, 12_000.0, 18_000.0, 18_000.0, 18_000.0, 18_000.0,
    18_000.0, 18_000.0, 24_000.0, 24_000.0, 30_000.0, 30_000.0,
];
/// Gauge points an all JUSTICE CRITICAL play collects over the whole song without a skill.
const CHUNITHM_GAUGE_POINTS_PER_SONG: f64 = 120_000.0;
/// A full UMIGURI Clear Gauge, in blocks.
const UMIGURI_GAUGE_BLOCK_LIMIT: f64 = 10.0;
/// Filled blocks that clear a track with the UMIGURI gauge.
const UMIGURI_CLEAR_BLOCKS: u8 = 3;
/// Chart difficulty used for the gauge until a chart says otherwise (MASTER).
const DEFAULT_CHART_DIFFICULTY: usize = 3;

/// The right edge of the field, in lanes.
const FIELD_RIGHT_EDGE: f64 = 16.0;
/// How far past the current time notes still count as active, in seconds.
const ACTIVE_NOTE_LOOKAHEAD_SECONDS: f64 = 1.0;
/// Air hand height (raw CHUNITHM units) shown while an AIR key is held without an air long note.
const RAISED_HAND_HEIGHT: f32 = 80.0;

/// Age given to an event that has not happened, so that its effect does not show.
const LONG_AGO_SECONDS: f64 = 10.0;
/// The longest step of popups, flashes and glows, however long the frame took.
const MAX_PARTICLE_STEP_SECONDS: f64 = 0.1;
/// How long a judgment popup lives.
const POPUP_SECONDS: f64 = 0.5;
/// How long a hit flash lives.
const FLASH_SECONDS: f64 = 1.0;
/// Hit flashes alive at once; the oldest goes first.
const MAX_FLASHES: usize = 64;
const JUSTICE_CRITICAL_FLASH_COLOR: u32 = 0xFF_D740;
/// How long a judgment lights its lanes.
const JUDGMENT_GLOW_SECONDS: f64 = 0.14;
/// Age the touch glow of a held lane goes on from after a judgment glow.
const RESUMED_TOUCH_GLOW_AGE: f64 = 0.05;

/// How long the skill cut-in in the middle of a song lasts.
const SKILL_CUT_IN_SECONDS: f64 = 1.8;
/// How late the pre-chart skill sound may still start.
const SKILL_SOUND_GRACE_SECONDS: f64 = 0.25;

/// How fast the Air Position Line appears and disappears, per second.
const AIR_LINE_FADE_IN_RATE: f32 = 10.0_f32;
const AIR_LINE_FADE_OUT_RATE: f32 = 7.0_f32;
/// Opacity below which a fading Air Position Line is gone.
const AIR_LINE_HIDDEN_ALPHA: f32 = 0.005;
/// Settled transition age (seconds) for the CHUNITHM AirHold bar once its 30f fade has completed.
pub(crate) const AIR_HOLD_BAR_SETTLED_SECONDS: f32 = 1.0;
/// `KeyBeamManager::updateAirHeight` (`chusanApp.exe:0x00b5875c..0x00b58777`) constants:
/// `ratio = ((ir_mm - 65) / 150.0 + 0.5).clamp(0.5, 1.5)`.
const AIR_IR_BASE_MILLIMETRES: i32 = 65;
const AIR_IR_SPAN_MILLIMETRES: f32 = 150.0;
const AIR_HOLD_MIN_HEIGHT_RATIO: f32 = 0.5;
const AIR_HOLD_MAX_HEIGHT_RATIO: f32 = 1.5;

/// How fast the shown score and gauge run after the real ones, per second.
const DISPLAY_EASING_RATE: f64 = 18.0;
/// Distance at which the shown score jumps to the real one.
const SCORE_SNAP_DISTANCE: f64 = 0.5;
/// Distance in blocks at which the shown gauge jumps to the real one.
const GAUGE_SNAP_DISTANCE: f64 = 0.002;

/// Initial capacities of the reusable buffers.
const AUTOPLAY_EVENT_CAPACITY: usize = 32;
const EXTAP_SCRATCH_CAPACITY: usize = 16;

/// Bits of `PlaySession::celebration_sound_effect_mask`, one per sound or voice that plays once.
/// Bit 1 is not used.
mod celebration_bit {
    /// FULL COMBO or ALL JUSTICE voice.
    pub(super) const AWARD_VOICE: u32 = 0;
    /// Cleared or failed sound at the start of the Result screen.
    pub(super) const OUTCOME: u32 = 2;
    pub(super) const RESULT_MUSIC: u32 = 3;
    pub(super) const SCORE: u32 = 4;
    pub(super) const RANK: u32 = 5;
    pub(super) const RANK_VOICE: u32 = 6;
    /// FULL COMBO / ALL JUSTICE lamp stamp.
    pub(super) const AWARD_STAMP: u32 = 7;
    /// Judgment breakdown.
    pub(super) const DETAIL: u32 = 8;
}

/// Frames of the Result screen at which its parts appear and sound.
mod result_frame {
    /// The end of `A_success_00_in`.
    pub(super) const MUSIC_START_CLEARED: f64 = 121.0;
    /// The end of `A_failed_in`.
    pub(super) const MUSIC_START_FAILED: f64 = 100.0;
    pub(super) const SCORE: f64 = 170.0;
    pub(super) const RANK: f64 = 215.0;
    /// 60 frames after the rank.
    pub(super) const RANK_VOICE: f64 = 275.0;
    pub(super) const AWARD_STAMP_CLEARED: f64 = 295.0;
    pub(super) const AWARD_STAMP_FAILED: f64 = 275.0;
    pub(super) const DETAIL: f64 = 315.0;
}
/// UMIGURI real-time gameplay engine.
#[derive(Debug, Clone)]
pub struct PlaySession {
    pub states: Vec<NoteState>,
    pub summary: ScoreSummary,
    pub lane_glows: [LaneGlow; LANE_COUNT],
    pub popups: Vec<PopupEvent>,
    pub flashes: Vec<HitFlash>,
    /// Current chart playback time in seconds (`U.rr`).
    pub current_time: f64,
    /// Whether any AIR-HOLD / AIR-SLIDE is currently active (`9477`).
    pub air_hold_active: bool,
    /// Live world-Y height for the Air Position Line & 5-plane Air Grid (`k.Wl`).
    pub air_hand_y: Option<f64>,
    /// Live raw CHUNITHM height units (`80.0` = standard `5.0`) for UMIGURI Air Position display.
    pub air_hand_height: Option<f32>,
    /// Physical IR sensor hand height in millimetres (`chusanApp.exe:0x00c6a5d0`), `None` in
    /// autoplay or when no physical AIR beam is interrupted (keeps all 5 IR float bars OFF).
    pub air_ir_height_mm: Option<i32>,
    /// Normalized CHUNITHM AirHold bar height ratio (`0.5..=1.5`, `1.0` in autoplay,
    /// `KeyBeamManager::updateAirHeight` `chusanApp.exe:0x00b58710`).
    pub air_hold_height_ratio: f32,
    /// Seconds elapsed since [`Self::air_hold_active`] last transitioned (`KeyBeamManager::update`
    /// `0x00b59dd3..0x00b59e0a`), driving `CHU_EF_Airhold_Keep_v10.afb` (30f) and
    /// `CHU_EF_Airhold_Float_v10.afb` (5f) fade-in / fade-out motions.
    pub air_hold_bar_elapsed: f32,
    /// Smoothed opacity (`0..=1`) for the Air Position Line & Air Grid (`k.Wl`).
    pub air_line_alpha: f32,
    /// Monotonic animation clock (seconds) for pulsing effects even while paused.
    pub animation_time: f64,
    /// Bitmask of lanes (`0..16`) currently covered by an actively held ground HOLD/SLIDE sustain
    /// (used to suppress ground touch lane glow beams during active sustain).
    pub active_ground_long_lanes: u16,
    /// Rolling interpolated HUD display score (`0..=1_010_000`).
    pub display_score: f64,
    /// Rolling interpolated HUD clear gauge (`0.0..=10.0` blocks).
    pub display_gauge: f64,
    pub playing: bool,
    pub last_gauge_stock_index: Option<u8>,
    pub last_gauge_stock_age: f64,
    pub clear_reached_age: Option<f64>,
    pub song_finish_age: Option<f64>,
    /// Elapsed seconds in the Result screen phase (`PlayMusicResult@projGame`). Starts once the award
    /// sequence ([`AwardTiming::result_start`]) is over and the BGM has stopped; a failed track does
    /// not wait for the BGM (`chusanApp.exe` State 18 `0x00df4ce0`).
    pub result_ready_age: Option<f64>,
    /// End time of the loaded BGM in chart seconds (`bgm_offset + audio_len`), if any.
    pub bgm_end_seconds: Option<f64>,
    /// Bitmask of already-emitted celebration/result sound events for the current ending sequence.
    celebration_sound_effect_mask: u32,
    pub last_hit_age: f64,
    pub last_miss_age: f64,
    previous_gauge_blocks: u8,
    /// Monotonic lower bound of notes with unfired guide SE or guide ticks.
    guide_floor: usize,
    /// Monotonic lower bound of notes not yet permanently judged/completed.
    judge_floor: usize,
    /// Next unfired index into `chart.metronome_times` (`se_count`).
    next_metronome: usize,
    /// Whether `SoundEvent::SkillIn` (`se_skill_in`) has already fired during the pre-chart intro.
    skill_in_fired: bool,
    /// Reusable scratch buffer for autoplay event collection (zero per-frame allocs).
    autoplay_events: Vec<(usize, Option<usize>)>,
    /// Reusable scratch buffer for width-ordered ExTAP evaluation in manual mode.
    extap_scratch: Vec<(i32, usize)>,
    /// Active CHUNITHM gauge parameters (`Gauge.xml`).
    pub gauge_specification: GaugeDifficultySpecification,
    /// Per-block gauge point capacities (`ScoreGaugeNumTableRecord.bin`).
    gauge_block_caps: [f64; GAUGE_BLOCK_COUNT],
    /// Whether CHUNITHM skill/gauge point tracking is active (`SkinMode::ChunithmData`).
    chunithm_gauge_active: bool,
    /// Active CHUNITHM skill rules (`Skill.xml`).
    skill_rules: Option<SkillRules>,
    /// Cached key `(skill_id, gauge_set_id, difficulty)` so rules only reload on change.
    active_rule_key: (String, u32, usize),
    /// Live accumulated CHUNITHM gauge points (base + skill bonus).
    pub gauge_points: f64,
    /// Net gauge points contributed by the equipped skill (shown on Result `L_Skill_num_gauge`).
    pub skill_bonus_gauge_points: f64,
    /// Live remaining limit counter for `deathPenalty` skills (`HARD`/`BRAVE`/`ABSOLUTE`/`CATASTROPHY`).
    pub skill_remaining_limit: Option<u32>,
    /// True when a `deathPenalty` skill's limit hit `0` and forced Track Fail.
    pub track_failed: bool,
    /// Age (seconds) since the last mid-song skill activation trigger (e.g. 100-combo boost).
    pub skill_mid_cutin_age: Option<f64>,
    /// Whether end-of-song (`scene == 3`) skill bonuses have been applied.
    skill_end_applied: bool,
    /// Active chart difficulty index (`0..=5`) used for `Gauge.xml` lookup.
    pub chart_difficulty: usize,
    /// Active CHUNITHM `JudgeTiming.ini` (and skill variant) parameters.
    judge_timing: Arc<JudgeTiming>,
    /// Last frame's hi-speed divisor (used by `NotesManager` visibility checks).
    high_speed_divisor: f64,
    /// Cached key `(chunithm_data_directory, scroll_speed)` for [`Self::cached_chunithm_divisor`].
    cached_chunithm_speed_key: (String, u16),
    /// Cached CHUNITHM `PlayOptionSpeedTableRecord.bin` divisor matching [`Self::cached_chunithm_speed_key`].
    cached_chunithm_divisor: f64,
    /// CHUNITHM frame-accurate judge (`chusanApp.exe` parity), used in `SkinMode::ChunithmData`
    /// or when explicitly enabled via [`PlaySession::new_chunithm`].
    chunithm_judge: NotesManager,
    /// Forces `NotesManager` even when `settings.skin_mode` is `SkinMode::Umiguri`.
    force_chunithm_judge: bool,
    /// Structured [`JudgeSound`] events emitted during the most recent `NotesManager` step.
    last_judge_sounds: Vec<JudgeSound>,
}

impl PlaySession {
    /// Creates a new gameplay engine initialized for `chart`.
    #[must_use]
    pub fn new(chart: &CompiledChart) -> Self {
        let mut summary = ScoreSummary { total_notes: chart.total_notes, ..ScoreSummary::default() };
        summary.recompute();
        Self {
            states: vec![NoteState::default(); chart.notes.len()],
            summary,
            lane_glows: [LaneGlow::default(); LANE_COUNT],
            popups: Vec::new(),
            flashes: Vec::new(),
            current_time: 0.0,
            air_hold_active: false,
            air_hand_y: None,
            air_hand_height: None,
            air_ir_height_mm: None,
            air_hold_height_ratio: 1.0,
            air_hold_bar_elapsed: AIR_HOLD_BAR_SETTLED_SECONDS,
            air_line_alpha: 0.0,
            animation_time: 0.0,
            active_ground_long_lanes: 0,
            display_score: 0.0,
            display_gauge: 0.0,
            playing: false,
            last_gauge_stock_index: None,
            last_gauge_stock_age: LONG_AGO_SECONDS,
            clear_reached_age: None,
            song_finish_age: None,
            result_ready_age: None,
            bgm_end_seconds: None,
            celebration_sound_effect_mask: 0,
            last_hit_age: LONG_AGO_SECONDS,
            last_miss_age: LONG_AGO_SECONDS,
            previous_gauge_blocks: 0,
            guide_floor: 0,
            judge_floor: 0,
            next_metronome: 0,
            skill_in_fired: false,
            autoplay_events: Vec::with_capacity(AUTOPLAY_EVENT_CAPACITY),
            extap_scratch: Vec::with_capacity(EXTAP_SCRATCH_CAPACITY),
            gauge_specification: GaugeDifficultySpecification::default(),
            gauge_block_caps: DEFAULT_GAUGE_BLOCK_POINTS,
            chunithm_gauge_active: false,
            skill_rules: None,
            active_rule_key: (String::new(), 0, usize::MAX),
            gauge_points: 0.0,
            skill_bonus_gauge_points: 0.0,
            skill_remaining_limit: None,
            track_failed: false,
            skill_mid_cutin_age: None,
            skill_end_applied: false,
            chart_difficulty: DEFAULT_CHART_DIFFICULTY,
            judge_timing: Arc::new(JudgeTiming::default()),
            high_speed_divisor: PlaySettings::default().high_speed_divisor(),
            cached_chunithm_speed_key: (String::new(), u16::MAX),
            cached_chunithm_divisor: ChunithmDatabase::retail_high_speed_divisor(PlaySettings::default().scroll_speed),
            chunithm_judge: NotesManager::default(),
            force_chunithm_judge: false,
            last_judge_sounds: Vec::new(),
        }
    }

    /// Creates a new gameplay engine configured to always use the CHUNITHM judge (`NotesManager`).
    #[must_use]
    pub fn new_chunithm(chart: &CompiledChart) -> Self {
        let mut engine = Self::new(chart);
        engine.force_chunithm_judge = true;
        engine.high_speed_divisor = engine.cached_chunithm_divisor;
        engine
    }

    /// Explicitly overrides whether [`NotesManager`] is used regardless of [`SkinMode`].
    pub const fn set_use_chunithm_judge(&mut self, enabled: bool) {
        self.force_chunithm_judge = enabled;
    }

    /// Replaces the active CHUNITHM `JudgeTiming` table (used by tests or custom timing profiles).
    pub fn set_judge_timing(&mut self, timing: Arc<JudgeTiming>) {
        self.judge_timing = timing;
    }

    /// Active CHUNITHM `JudgeTiming` table.
    #[must_use]
    pub const fn judge_timing(&self) -> &Arc<JudgeTiming> {
        &self.judge_timing
    }

    /// Hi-speed divisor observed on the latest frame.
    #[must_use]
    pub const fn high_speed_divisor(&self) -> f64 {
        self.high_speed_divisor
    }

    /// Copies the indices of all active notes that have completed at least one `NoteMgr::update`
    /// (`NoteBase::exec`) tick under [`NotesManager`] into `out`, returning `true` when
    /// `NotesManager` has stepped and owns the active note set.
    #[must_use]
    pub fn chunithm_active_visual_notes(&self, out: &mut Vec<usize>) -> bool {
        self.chunithm_judge.copy_active_visual_notes(out)
    }

    /// Structured CHUNITHM [`JudgeSound`] cues emitted on the latest frame.
    #[must_use]
    pub fn last_judge_sounds(&self) -> &[JudgeSound] {
        &self.last_judge_sounds
    }

    #[inline]
    pub(super) const fn uses_chunithm_judge(&self, settings: &PlaySettings) -> bool {
        self.force_chunithm_judge || matches!(settings.skin_mode, SkinMode::ChunithmData)
    }

    #[inline]
    fn advance_guide_floor(&mut self, chart: &CompiledChart) {
        let length = chart.notes.len().min(self.states.len());
        while self.guide_floor < length {
            let note = &chart.notes[self.guide_floor];
            let note_state = &self.states[self.guide_floor];
            if note_state.guide_fired && note_state.next_guide_tick >= guide_length(note) {
                self.guide_floor += 1;
            } else {
                break;
            }
        }
    }

    #[inline]
    fn advance_judge_floor(&mut self, chart: &CompiledChart) {
        let length = chart.notes.len().min(self.states.len());
        while self.judge_floor < length {
            if note_is_permanently_done(&chart.notes[self.judge_floor], &self.states[self.judge_floor]) {
                self.judge_floor += 1;
            } else {
                break;
            }
        }
    }

    /// Active note slice upper bound for `long_state` queries around `time_seconds`.
    #[inline]
    fn active_upper(&self, chart: &CompiledChart, time_seconds: f64) -> usize {
        let high = chart.notes.partition_point(|n| n.time <= time_seconds.max(self.current_time) + ACTIVE_NOTE_LOOKAHEAD_SECONDS);
        high.min(self.states.len())
    }

    /// Whether any AIR-HOLD, AIR-SLIDE, or judged AIR-CRUSH is currently held
    /// (`AirSlideNote::update` `0x00c641fe` only sets `KeyBeamManager+0xac` when `state == HELD`).
    #[must_use]
    pub fn any_air_hold_active(&self, chart: &CompiledChart) -> bool {
        let high = self.active_upper(chart, self.current_time);
        let low = self.judge_floor.min(high);
        chart.notes[low..high].iter().zip(&self.states[low..high]).any(|(note, s)| match note.kind {
            PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } | PlayNoteKind::AirCrush { head_judged: true, .. } => {
                s.long_state == sustain_state::HELD
            }
            _ => false,
        })
    }

    /// Sets the loaded BGM end time in chart seconds (`bgm_offset + audio_length`) so
    /// `PlayFinish` waits for the music to end before transitioning to the Result screen.
    pub fn set_bgm_end(&mut self, bgm_end_seconds: Option<f64>) {
        self.bgm_end_seconds = bgm_end_seconds;
    }

    /// Song-end timeline for the current result.
    #[must_use]
    pub fn award_timing(&self) -> AwardTiming {
        AwardTiming::new(self.track_failed, self.summary.is_all_justice(), self.summary.is_full_combo())
    }

    /// Rounded rolling HUD score (`0..=1_010_000`).
    #[inline]
    #[must_use]
    pub fn display_score_u32(&self) -> u32 {
        self.display_score.round().clamp(0.0, ALL_JUSTICE_CRITICAL_SCORE) as u32
    }

    /// Rolling HUD clear gauge `(filled_blocks, partial_fill)` (`0..=12`, `0.0..=1.0`).
    #[inline]
    #[must_use]
    pub fn display_gauge_parts(&self) -> (u8, f32) {
        let max_b = if self.chunithm_gauge_active {
            f64::from(self.gauge_specification.max_blocks.clamp(1, MAX_GAUGE_BLOCKS))
        } else {
            UMIGURI_GAUGE_BLOCK_LIMIT
        };
        let clamped = self.display_gauge.clamp(0.0, max_b);
        if clamped >= max_b {
            (max_b as u8, 1.0)
        } else {
            let blocks = clamped.floor() as u8;
            let partial = (clamped - f64::from(blocks)).clamp(0.0, 1.0) as f32;
            (blocks, partial)
        }
    }

    fn compute_active_ground_long_lanes(&self, chart: &CompiledChart, time_seconds: f64) -> u16 {
        let high = self.active_upper(chart, time_seconds);
        let low = self.judge_floor.min(high);
        let mut mask = 0u16;
        for (note, note_state) in chart.notes[low..high].iter().zip(&self.states[low..high]) {
            if matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide)
                && note_state.long_state == sustain_state::HELD
                && let Some((current_l, current_width, _)) = CompiledChart::sample_long_at(&note.path, time_seconds)
            {
                let start = current_l.floor().clamp(0.0, FIELD_RIGHT_EDGE) as u32;
                let end = (current_l + current_width).ceil().clamp(0.0, FIELD_RIGHT_EDGE) as u32;
                for lane in start..end {
                    mask |= 1u16 << lane;
                }
            }
        }
        mask
    }

    /// Advances gameplay by one frame at `time_seconds` (`delta_time` seconds since last frame).
    /// Returns any sound effects triggered during this step.
    pub fn update(
        &mut self,
        chart: &CompiledChart,
        time_seconds: f64,
        delta_time: f64,
        input: &InputState,
        settings: &PlaySettings,
        playing: bool,
    ) -> Vec<SoundEvent> {
        // Particle integration is capped, but finish and result timelines must survive frame stalls.
        let scene_delta_time = delta_time.max(0.0);
        let delta_time = delta_time.clamp(0.0, MAX_PARTICLE_STEP_SECONDS);
        self.animation_time += delta_time;
        self.current_time = time_seconds;
        self.playing = playing;

        // Age popups, flashes, combo pop, and lane glows.
        self.summary.combo_pop_age += delta_time;
        for popup in &mut self.popups {
            popup.age += delta_time;
        }
        self.popups.retain(|p| p.age < POPUP_SECONDS);

        for flash in &mut self.flashes {
            flash.age += delta_time;
        }
        self.flashes.retain(|f| f.age < FLASH_SECONDS);

        for (lane, glow) in self.lane_glows.iter_mut().enumerate() {
            glow.age += delta_time;
            if input.lane_held(lane) {
                if glow.kind == LaneGlowKind::None {
                    glow.kind = LaneGlowKind::Touch;
                    glow.age = 0.0;
                } else if glow.kind != LaneGlowKind::Touch && glow.age > JUDGMENT_GLOW_SECONDS {
                    glow.kind = LaneGlowKind::Touch;
                    glow.age = RESUMED_TOUCH_GLOW_AGE;
                }
            } else if glow.kind == LaneGlowKind::Touch || glow.age > JUDGMENT_GLOW_SECONDS {
                glow.kind = LaneGlowKind::None;
                glow.age = 0.0;
            }
        }

        self.sync_high_speed_divisor(settings);

        if !playing {
            let was_air_hold_active = self.air_hold_active;
            self.air_hold_active = self.any_air_hold_active(chart);
            if self.air_hold_active != was_air_hold_active {
                self.air_hold_bar_elapsed = AIR_HOLD_BAR_SETTLED_SECONDS;
            }
            let (hand_y, hand_height) = self.sample_air_hand(chart, time_seconds, input, settings);
            self.air_hand_y = hand_y;
            self.air_hand_height = hand_height;
            self.air_ir_height_mm = None;
            self.air_hold_height_ratio = 1.0;
            self.air_line_alpha = if self.air_hold_active { 1.0 } else { 0.0 };
            self.active_ground_long_lanes = self.compute_active_ground_long_lanes(chart, time_seconds);
            return Vec::new();
        }

        let mut sounds = Vec::new();
        self.last_judge_sounds.clear();
        self.sync_chunithm_rules_if_needed(settings);
        let use_chunithm = self.uses_chunithm_judge(settings);
        let windows = JudgeWindows::standard(chart.easy_tap);

        if let Some(age) = &mut self.skill_mid_cutin_age {
            *age += delta_time;
            if *age > SKILL_CUT_IN_SECONDS {
                self.skill_mid_cutin_age = None;
            }
        }

        // 0a. Pre-chart skill cut-in SE (`PlayMusicInfoObject` State 2 `0xd1cd13`, `se_skill_in`).
        if !self.skill_in_fired
            && let Some(skill_t) = pre_chart_skill_sound_time(settings)
            && time_seconds >= skill_t
        {
            self.skill_in_fired = true;
            if time_seconds < skill_t + SKILL_SOUND_GRACE_SECONDS {
                sounds.push(SoundEvent::SkillIn);
            }
        }

        // 0b. Track-start metronome (`Fumen::createClick` `0x122a6b0`, `se_count`).
        let metronome_cutoff = if use_chunithm {
            self.chunithm_judge.click_time(self, time_seconds, settings)
        } else {
            time_seconds + METRONOME_LEAD
        };
        while self.next_metronome < chart.metronome_times.len()
            && chart.metronome_times[self.next_metronome] <= metronome_cutoff
        {
            self.next_metronome += 1;
            if settings.volume_guide > 0 {
                sounds.push(SoundEvent::Metronome);
            }
        }

        // 1. Guide SEs (`Ti()` / `0xb525b0`): fire ahead of the note per active timing model.
        if !self.track_failed && settings.volume_guide > 0 {
            if use_chunithm {
                let click_time = self.chunithm_judge.click_time(self, time_seconds, settings);
                self.emit_guide_sounds_at(chart, click_time, self.chunithm_judge.layers_clicks(), &mut sounds);
            } else {
                self.emit_guide_sounds(chart, time_seconds, &mut sounds);
            }
        }

        // 2. Judging: CHUNITHM frame-accurate judge (`chusanApp.exe`) or UMIGURI judge.
        let judge_time = if use_chunithm {
            self.chunithm_judge.judge_time(self, time_seconds, settings)
        } else {
            time_seconds + settings.judge_offset_seconds()
        };
        let air_offset = settings.air_judge_offset_seconds();
        if !self.track_failed {
            if use_chunithm {
                let mut judge = std::mem::take(&mut self.chunithm_judge);
                let mut judge_sounds = std::mem::take(&mut self.last_judge_sounds);
                let frame = JudgeFrame { chart, time_seconds, delta_time, input, settings };
                judge.step(self, &frame, &mut judge_sounds, &mut sounds);
                for &cue in &judge_sounds {
                    if let Some(event) = cue.to_sound_event() {
                        sounds.push(event);
                    }
                }
                self.last_judge_sounds = judge_sounds;
                self.chunithm_judge = judge;
                self.advance_judge_floor(chart);
            } else if settings.auto_play {
                self.step_autoplay(chart, judge_time, air_offset, settings, &mut sounds);
            } else {
                self.step_manual(chart, judge_time, air_offset, delta_time, input, &windows, settings, &mut sounds);
            }
        }

        let was_air_hold_active = self.air_hold_active;
        self.air_hold_active = self.any_air_hold_active(chart);
        if self.air_hold_active != was_air_hold_active {
            self.air_hold_bar_elapsed = 0.0;
        } else {
            self.air_hold_bar_elapsed = (self.air_hold_bar_elapsed + delta_time as f32).min(LONG_AGO_SECONDS as f32);
        }
        // `KeyBeamManager::update` (`0x00b59b98`) & `updateAirHeight` (`0x00b58710`):
        // Autoplay never interrupts physical IR beams (`ir_mm = 0`, `ratio = 1.0`); manual mode
        // reads physical IR sensor height only when at least one AIR beam is cut.
        if settings.auto_play {
            self.air_ir_height_mm = None;
            self.air_hold_height_ratio = 1.0;
        } else {
            let ir_mm = if use_chunithm {
                self.chunithm_judge.air_height_mm()
            } else {
                let beams = input.air_beams();
                (beams != 0).then(|| {
                    let top_beam = (u8::BITS - 1 - beams.leading_zeros()) as i32;
                    AIR_IR_BASE_MILLIMETRES + top_beam * 30
                })
            };
            self.air_ir_height_mm = ir_mm;
            if let Some(mm) = ir_mm {
                self.air_hold_height_ratio =
                    (((mm - AIR_IR_BASE_MILLIMETRES) as f32) / AIR_IR_SPAN_MILLIMETRES + AIR_HOLD_MIN_HEIGHT_RATIO)
                        .clamp(AIR_HOLD_MIN_HEIGHT_RATIO, AIR_HOLD_MAX_HEIGHT_RATIO);
            }
        }
        let (hand_y, hand_height) = self.sample_air_hand(chart, time_seconds, input, settings);
        self.air_hand_y = hand_y;
        self.air_hand_height = hand_height;
        let target_alpha = if self.air_hold_active { 1.0_f32 } else { 0.0_f32 };
        let rate = if self.air_hold_active { AIR_LINE_FADE_IN_RATE } else { AIR_LINE_FADE_OUT_RATE };
        let delta = (delta_time as f32 * rate).min(1.0);
        self.air_line_alpha += (target_alpha - self.air_line_alpha) * delta;
        if self.air_line_alpha < AIR_LINE_HIDDEN_ALPHA && !self.air_hold_active {
            self.air_line_alpha = 0.0;
        }
        self.active_ground_long_lanes = self.compute_active_ground_long_lanes(chart, judge_time);

        // Smooth rolling HUD score & clear gauge display interpolation.
        let lerp_t = (1.0 - (-delta_time * DISPLAY_EASING_RATE).exp()).clamp(0.0, 1.0);
        let target_score = f64::from(self.summary.score);
        if (target_score - self.display_score).abs() < SCORE_SNAP_DISTANCE {
            self.display_score = target_score;
        } else {
            self.display_score += (target_score - self.display_score) * lerp_t;
        }
        let (gb, gp) = if self.chunithm_gauge_active {
            self.chunithm_gauge_blocks()
        } else {
            self.summary.clear_gauge()
        };
        let max_b = if self.chunithm_gauge_active {
            f64::from(self.gauge_specification.max_blocks.clamp(1, MAX_GAUGE_BLOCKS))
        } else {
            UMIGURI_GAUGE_BLOCK_LIMIT
        };
        let required_blocks = if self.chunithm_gauge_active {
            self.gauge_specification.clear_blocks
        } else {
            UMIGURI_CLEAR_BLOCKS
        };
        let target_gauge = (f64::from(gb) + f64::from(gp)).min(max_b);
        if (target_gauge - self.display_gauge).abs() < GAUGE_SNAP_DISTANCE {
            self.display_gauge = target_gauge;
        } else {
            self.display_gauge += (target_gauge - self.display_gauge) * lerp_t;
        }

        self.last_gauge_stock_age += delta_time;
        self.last_hit_age += delta_time;
        self.last_miss_age += delta_time;
        if let Some(age) = &mut self.clear_reached_age {
            *age += delta_time;
        }
        if let Some(age) = &mut self.song_finish_age {
            *age += scene_delta_time;
        }
        if let Some(age) = &mut self.result_ready_age {
            *age += scene_delta_time;
        }
        let current_blocks = (self.display_gauge.floor() as u8).min(MAX_GAUGE_BLOCKS);
        if current_blocks > self.previous_gauge_blocks {
            self.last_gauge_stock_index = Some(current_blocks.saturating_sub(1));
            self.last_gauge_stock_age = 0.0;
            if current_blocks >= required_blocks && self.clear_reached_age.is_none() {
                self.clear_reached_age = Some(0.0);
            }
        }
        self.previous_gauge_blocks = current_blocks;
        // Play ends on the last judgment (`0xbce170`), not at the chart's or the BGM's end.
        let finished_naturally =
            self.summary.total_notes > 0 && self.summary.judged >= self.summary.total_notes;
        if finished_naturally && !self.skill_end_applied {
            self.skill_end_applied = true;
            self.apply_skill_end_bonuses();
        }
        if self.track_failed || finished_naturally {
            let result_start = self.award_timing().result_start;
            // Phase 1 (`PlayFinish::startAward`, `chusanApp.exe:0xd20eb0..0xd21100`):
            // FULL COMBO plays SystemVoice `0001` (`SoundCue1=0x03`), ALL JUSTICE / AJC plays
            // SystemVoice `0002` (`SoundCue1=0x04`); `SoundCue0` is unset (`0xffffffff`).
            if self.song_finish_age.is_none() {
                self.song_finish_age = Some(0.0);
                if !self.track_failed && (self.celebration_sound_effect_mask & (1 << celebration_bit::AWARD_VOICE)) == 0 {
                    self.celebration_sound_effect_mask |= 1 << celebration_bit::AWARD_VOICE;
                    if self.summary.is_all_justice() {
                        sounds.push(SoundEvent::VoiceAllJustice);
                    } else if self.summary.is_full_combo() {
                        sounds.push(SoundEvent::VoiceFullCombo);
                    }
                }
            }
            let finish_done = self.song_finish_age.is_some_and(|a| a >= result_start);
            let bgm_done = self.track_failed || self.bgm_end_seconds.is_none_or(|b| time_seconds >= b);
            if finish_done && bgm_done {
                if self.result_ready_age.is_none() {
                    self.result_ready_age = Some(0.0);
                }
                if let Some(result_age) = self.result_ready_age {
                    let result_frame = result_age * FRAMES_PER_SECOND;
                    let cleared = self.is_cleared();
                    // Phase 2 Enter (`PlayMusicResultSuccess`, `0xd0520d..0xd0523e`).
                    if (self.celebration_sound_effect_mask & (1 << celebration_bit::OUTCOME)) == 0 {
                        self.celebration_sound_effect_mask |= 1 << celebration_bit::OUTCOME;
                        sounds.push(if cleared { SoundEvent::ResultSuccess } else { SoundEvent::ResultFailed });
                    }
                    // Result BGM (`PlayMusicResult`, `0xd17ca7 -> 0xd17ce1`): starts `CHU_BGM_RESULT`
                    // as soon as `PlayMusicResultSuccess` (`A_success_00_in` 121f / `A_failed_in` 100f) finishes.
                    let bgm_start_frame = if cleared { result_frame::MUSIC_START_CLEARED } else { result_frame::MUSIC_START_FAILED };
                    if result_frame >= bgm_start_frame && (self.celebration_sound_effect_mask & (1 << celebration_bit::RESULT_MUSIC)) == 0 {
                        self.celebration_sound_effect_mask |= 1 << celebration_bit::RESULT_MUSIC;
                        sounds.push(SoundEvent::ResultBgmStart);
                    }
                    // Step 0 (`PlayMusicResultScore`, `0xd0edc3..0xd0ee18`): Score reveal + NEW RECORD voice.
                    if result_frame >= result_frame::SCORE && (self.celebration_sound_effect_mask & (1 << celebration_bit::SCORE)) == 0 {
                        self.celebration_sound_effect_mask |= 1 << celebration_bit::SCORE;
                        sounds.push(SoundEvent::ResultScore);
                        if self.summary.score > 0 {
                            sounds.push(SoundEvent::VoiceNewRecord);
                        }
                    }
                    // Step 1 (`0xd0efd0 -> 0xd0f5b5`): Rank SE ONLY for S..SSS+ (D..AAA play no Rank SE).
                    if result_frame >= result_frame::RANK && (self.celebration_sound_effect_mask & (1 << celebration_bit::RANK)) == 0 {
                        self.celebration_sound_effect_mask |= 1 << celebration_bit::RANK;
                        match Rank::from_score(self.summary.score) {
                            Rank::SSSPlus => sounds.push(SoundEvent::ResultRankSSSPlus),
                            Rank::SSS => sounds.push(SoundEvent::ResultRankSSS),
                            Rank::SSPlus => sounds.push(SoundEvent::ResultRankSSPlus),
                            Rank::SS => sounds.push(SoundEvent::ResultRankSS),
                            Rank::SPlus => sounds.push(SoundEvent::ResultRankSPlus),
                            Rank::S => sounds.push(SoundEvent::ResultRankS),
                            _ => {}
                        }
                    }
                    // Rank SystemVoice (`0xd0f602`): 1000 ms (`60` frames) after Rank reveal (`215 + 60 = 275`).
                    if result_frame >= result_frame::RANK_VOICE && (self.celebration_sound_effect_mask & (1 << celebration_bit::RANK_VOICE)) == 0 {
                        self.celebration_sound_effect_mask |= 1 << celebration_bit::RANK_VOICE;
                        sounds.push(SoundEvent::VoiceRank(Rank::from_score(self.summary.score)));
                    }
                    // Step 2 (`0xd0fd80 -> 0xd1023b..0xd10283`): FC / AJ / AJC lamp stamps on
                    // `L_Result_sco_award` (staggered +20f after `A_in_clear` when cleared).
                    let award_stamp_frame = if cleared { result_frame::AWARD_STAMP_CLEARED } else { result_frame::AWARD_STAMP_FAILED };
                    if result_frame >= award_stamp_frame && (self.celebration_sound_effect_mask & (1 << celebration_bit::AWARD_STAMP)) == 0 {
                        self.celebration_sound_effect_mask |= 1 << celebration_bit::AWARD_STAMP;
                        if self.summary.is_all_justice() {
                            sounds.push(SoundEvent::ResultPerfect);
                        } else if self.summary.is_full_combo() {
                            sounds.push(SoundEvent::ResultFullCombo);
                        }
                    }
                    // Step 3 (`0xd0b150 -> 0xd0b325`): Judge breakdown reveal.
                    if result_frame >= result_frame::DETAIL && (self.celebration_sound_effect_mask & (1 << celebration_bit::DETAIL)) == 0 {
                        self.celebration_sound_effect_mask |= 1 << celebration_bit::DETAIL;
                        sounds.push(SoundEvent::ResultDetail);
                    }
                }
            } else {
                if (self.celebration_sound_effect_mask & (1 << celebration_bit::RESULT_MUSIC)) != 0 {
                    sounds.push(SoundEvent::ResultBgmStop);
                }
                self.result_ready_age = None;
                self.celebration_sound_effect_mask &= !((1 << celebration_bit::OUTCOME) | (1 << celebration_bit::RESULT_MUSIC) | (1 << celebration_bit::SCORE) | (1 << celebration_bit::RANK) | (1 << celebration_bit::RANK_VOICE) | (1 << celebration_bit::AWARD_STAMP) | (1 << celebration_bit::DETAIL));
            }
        } else {
            if (self.celebration_sound_effect_mask & (1 << celebration_bit::RESULT_MUSIC)) != 0 {
                sounds.push(SoundEvent::ResultBgmStop);
            }
            self.song_finish_age = None;
            self.result_ready_age = None;
            self.celebration_sound_effect_mask = 0;
        }

        sounds
    }

    fn sample_air_hand(
        &self,
        chart: &CompiledChart,
        time_seconds: f64,
        input: &InputState,
        settings: &PlaySettings,
    ) -> (Option<f64>, Option<f32>) {
        let high = self.active_upper(chart, time_seconds);
        let low = self.judge_floor.min(high);
        let mut sum_y = 0.0_f64;
        let mut sum_height = 0.0_f64;
        let mut count = 0usize;
        for (note, note_state) in chart.notes[low..high].iter().zip(&self.states[low..high]) {
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. })
                && note_state.long_state == sustain_state::HELD
                && let Some((_, _, h)) = CompiledChart::sample_long_at(&note.path, time_seconds)
            {
                sum_y += air_height_to_y(h.round() as i32);
                sum_height += h;
                count += 1;
            }
        }
        if count > 0 {
            (Some(sum_y / count as f64), Some((sum_height / count as f64) as f32))
        } else if !settings.auto_play && input.air_held() {
            (Some(AIR_BASE_Y), Some(RAISED_HAND_HEIGHT))
        } else {
            (None, None)
        }
    }
}
