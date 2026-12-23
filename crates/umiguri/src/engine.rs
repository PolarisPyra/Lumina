//! Exact UMIGURI gameplay state machine (`Ci()`, `Fi()`, `Ti()`, `Y()`, `Pi()`, `Vt`).

#![expect(clippy::cast_precision_loss, reason = "note counts and sensor indices are far below 2^53")]

use margrete_model::Direction;

use crate::camera::{AIR_BASE_Y, air_height_to_y};
use crate::chart::{CompiledChart, CompiledNote, LongTickKind, PlayNoteKind};
use crate::input::InputState;
use crate::settings::{JudgeDetail, JudgeSeCond, UmiguriSettings};
use crate::windows::{JudgeWindows, TierWindow};

/// Judgment tier (`v0=0, fe=1, w0=2, _e=3, he=4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Judgment {
    JusticeCritical = 1,
    Justice = 2,
    Attack = 3,
    Miss = 4,
}

impl Judgment {
    /// Display string matching UMIGURI's judgment popup.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::JusticeCritical => "JUSTICE CRITICAL",
            Self::Justice => "JUSTICE",
            Self::Attack => "ATTACK",
            Self::Miss => "MISS",
        }
    }
}

/// Fast/Late timing detail (`g0 = 4096`, `m0 = 8192`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingDetail {
    Exact,
    Fast,
    Late,
}

/// Score rank (`D` through `SSS+`, `game_pretty.js` lines 389–406).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    D,
    C,
    B,
    BB,
    BBB,
    A,
    AA,
    AAA,
    S,
    SPlus,
    SS,
    SSPlus,
    SSS,
    SSSPlus,
}

impl Rank {
    /// Computes rank from a `0..=1_010_000` UMIGURI score.
    #[must_use]
    pub const fn from_score(score: u32) -> Self {
        match score {
            1_009_000.. => Self::SSSPlus,
            1_007_500..=1_008_999 => Self::SSS,
            1_005_000..=1_007_499 => Self::SSPlus,
            1_000_000..=1_004_999 => Self::SS,
            990_000..=999_999 => Self::SPlus,
            975_000..=989_999 => Self::S,
            950_000..=974_999 => Self::AAA,
            925_000..=949_999 => Self::AA,
            900_000..=924_999 => Self::A,
            800_000..=899_999 => Self::BBB,
            700_000..=799_999 => Self::BB,
            600_000..=699_999 => Self::B,
            500_000..=599_999 => Self::C,
            _ => Self::D,
        }
    }

    /// Display text for the rank badge.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::D => "D",
            Self::C => "C",
            Self::B => "B",
            Self::BB => "BB",
            Self::BBB => "BBB",
            Self::A => "A",
            Self::AA => "AA",
            Self::AAA => "AAA",
            Self::S => "S",
            Self::SPlus => "S+",
            Self::SS => "SS",
            Self::SSPlus => "SS+",
            Self::SSS => "SSS",
            Self::SSSPlus => "SSS+",
        }
    }

    /// RGB color for the rank badge in the play-mode HUD.
    #[must_use]
    pub const fn color(self) -> u32 {
        match self {
            Self::SSSPlus => 0xff_f5b8,
            Self::SSS => 0xff_df55,
            Self::SSPlus | Self::SS => 0xff_c440,
            Self::SPlus | Self::S => 0xff_9e38,
            Self::AAA | Self::AA | Self::A => 0x80_d8ff,
            Self::BBB | Self::BB | Self::B => 0x90_e890,
            Self::C | Self::D => 0xb0_b8c8,
        }
    }
}

/// Sound effect emitted by the gameplay engine for the audio layer to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEvent {
    Guide,
    Tap,
    ExTap,
    Flick,
    HoldStep,
    SlideStep,
    AirUp,
    AirDown,
    AirHold,
    AirAction,
    AirCrush,
    Attack,
    Miss,
    Damage,
    JudgeAlert,
    Metronome,
    SkillIn,
    ResultFullCombo,
    ResultPerfect,
    SystemTransition,
    ResultSuccess,
    ResultFailed,
    ResultBgmStart,
    ResultBgmStop,
    ResultScore,
    ResultRankS,
    ResultRankSPlus,
    ResultRankSS,
    ResultRankSSPlus,
    ResultRankSSS,
    ResultRankSSSPlus,
    ResultDetail,
    ResultRatingEffect,
    ResultRatingEffectRainbow,
    ResultWindow,
    VoiceFullCombo,
    VoiceAllJustice,
    VoiceNewRecord,
    VoiceRank(Rank),
}

/// Visual state of a ground lane glow beam (`U.ua[0..16]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneGlowKind {
    None,
    Touch,
    JusticeCritical,
    Justice,
    Attack,
}

/// Active lane glow state for a single lane.
#[derive(Debug, Clone, Copy)]
pub struct LaneGlow {
    pub kind: LaneGlowKind,
    pub age: f64,
}

impl Default for LaneGlow {
    fn default() -> Self {
        Self { kind: LaneGlowKind::None, age: 0.0 }
    }
}

/// Floating judgment popup (`K()`, `k.Xl`, 0.5s lifetime = 30 frames @ 60fps).
#[derive(Debug, Clone, Copy)]
#[expect(clippy::struct_excessive_bools, reason = "popup flags mirror UMIGURI judge-answer fields")]
pub struct PopupEvent {
    pub lane_center: f64,
    pub is_air: bool,
    pub height: i32,
    pub judgment: Judgment,
    pub detail: TimingDetail,
    pub show_judge: bool,
    pub show_fast_late: bool,
    /// UMIGURI `_r`: drawn behind the regular popups (air-long chains and AIR-CRUSH), pushed back in z.
    pub behind: bool,
    /// Came from an AIR-ACTION / AIR-ACTION end tick. CHUNITHM's `CHU_EF_Airhold_Action_End`
    /// carries its own judgment text, so the CHUNITHM skin draws no separate popup for these.
    pub air_action: bool,
    /// Hit effect kind that spawned this popup (used for exact `chusanApp.exe` `0x1c6d750` Z-offset
    /// and `NotesEffectTableRecord` text asset selection).
    pub effect_kind: HitEffectKind,
    pub age: f64,
}

/// Specific UMIGURI hit burst visual (`k.vc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitEffectKind {
    Tap,
    ExTap(Direction),
    FlickLeft,
    FlickRight,
    HoldSlideTick,
    AirUp,
    AirDown,
    AirAction,
    AirActionEnd,
    /// AIR-HOLD / AIR-SLIDE reaching its end with no AIR-ACTION (`EndNoAction`).
    AirHoldEnd,
    AirHoldTick,
    AirSlideTick,
    AirCrush,
    Damage,
}

/// Active note hit burst flash (`k.vc`).
#[derive(Debug, Clone, Copy)]
pub struct HitFlash {
    pub lane_center: f64,
    pub width: f64,
    pub height: i32,
    pub color: u32,
    pub judgment: Judgment,
    pub is_air: bool,
    pub kind: HitEffectKind,
    pub age: f64,
}

/// Per-note mutable gameplay state.
#[expect(clippy::struct_excessive_bools, reason = "per-note runtime flags mirror UMIGURI note state")]
#[derive(Debug, Clone)]
pub struct NoteState {
    /// Head/single note judgment (`None` = unjudged).
    pub judgment: Option<Judgment>,
    /// Long-note sustain state (`Ug`: `0`=pending, `1`=held, `2`=released, `3`=missed_needs_regrab, `5`=done).
    pub long_state: u8,
    /// Accumulated unheld drop time (`xw`, in seconds).
    pub drop_timer: f64,
    /// Whether this long note has ever been successfully held (`Sw !== null`).
    pub ever_held: bool,
    /// Whether held since last judged tick (`_k`).
    pub re_held: bool,
    /// Index of the next unjudged `LongTick` in `note.ticks`.
    pub next_tick: usize,
    /// Bitmask of `AirAction` / `AirActionEnd` ticks judged out-of-order ahead of `next_tick`.
    pub judged_tick_mask: u128,
    /// Whether the Guide SE has fired for the head.
    pub guide_fired: bool,
    /// Index of the next `LongTick` whose Guide SE has not yet fired.
    pub next_guide_tick: usize,
    /// FLICK stage 1: whether initial tap landed (`HI`).
    pub flick_tapped: bool,
    /// FLICK stage 2: last sensor centroid (`Aw`).
    pub flick_last_pos: Option<f64>,
    /// FLICK stage 2: accumulated travel distance (`UI`).
    pub flick_travel: f64,
    /// FLICK stage 2: sensor centroid at first contact; the slash direction is measured from it.
    pub flick_origin: Option<f64>,
}

impl Default for NoteState {
    fn default() -> Self {
        Self {
            judgment: None,
            long_state: 0,
            drop_timer: 0.0,
            ever_held: false,
            re_held: false,
            next_tick: 0,
            judged_tick_mask: 0,
            guide_fired: false,
            next_guide_tick: 0,
            flick_tapped: false,
            flick_last_pos: None,
            flick_travel: 0.0,
            flick_origin: None,
        }
    }
}

impl NoteState {
    /// Returns `true` if `tick_idx` has already been judged (either sequentially or out-of-order).
    #[inline]
    #[must_use]
    pub const fn is_tick_judged(&self, tick_idx: usize) -> bool {
        tick_idx < self.next_tick || (tick_idx < 128 && (self.judged_tick_mask & (1u128 << tick_idx)) != 0)
    }

    #[inline]
    fn mark_tick_judged(&mut self, tick_idx: usize, total_ticks: usize) {
        if tick_idx < 128 {
            self.judged_tick_mask |= 1u128 << tick_idx;
        }
        if tick_idx == self.next_tick {
            self.next_tick += 1;
            while self.next_tick < total_ticks && self.is_tick_judged(self.next_tick) {
                self.next_tick += 1;
            }
        }
    }
}

/// Live score, combo, and judgment counters (`U.Ta`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ScoreSummary {
    pub total_notes: usize,
    pub judged: usize,
    pub justice_critical: usize,
    pub justice: usize,
    pub attack: usize,
    pub miss: usize,
    pub fast: usize,
    pub late: usize,
    /// Per-tier Fast/Late breakdown for `L_Result_sco_notes` timing distribution.
    pub fast_jc: usize,
    pub fast_j: usize,
    pub fast_a: usize,
    pub late_jc: usize,
    pub late_j: usize,
    pub late_a: usize,
    /// Per-note-category judgment counts `[Tap, Hold, Slide, Air, Flick] x [JC, J, Attack, Miss]`.
    pub by_note_type: [[usize; 4]; 5],
    pub combo: usize,
    pub max_combo: usize,
    pub score: u32,
    pub forecast_score: u32,
    pub combo_pop_age: f64,
}

impl ScoreSummary {
    /// Returns accuracy percentage (`0.0..=101.0`) for note category `cat`
    /// (`0`=Tap, `1`=Hold, `2`=Slide, `3`=Air, `4`=Flick), or `None` when 0 notes of that type exist.
    #[must_use]
    pub fn note_type_accuracy(self, cat: usize) -> Option<f32> {
        let row = *self.by_note_type.get(cat)?;
        let total = row[0] + row[1] + row[2] + row[3];
        if total == 0 {
            return None;
        }
        let weighted = row[0] as f64 * 101.0 + row[1] as f64 * 100.0 + row[2] as f64 * 50.0;
        Some(((weighted / total as f64) * 100.0).floor() as f32 / 100.0)
    }

    /// Recomputes `score` (`za`) and `forecast_score` (`Xa`) using UMIGURI's exact 1,010,000 formula.
    pub fn recompute(&mut self) {
        if self.total_notes == 0 {
            self.score = 0;
            self.forecast_score = 1_010_000;
            return;
        }
        let n = self.total_notes as f64;
        let jc = self.justice_critical as f64;
        let j = self.justice as f64;
        let a = self.attack as f64;
        let remaining = self.total_notes.saturating_sub(self.judged) as f64;
        self.score = (1_010_000.0 * jc / n + 1_000_000.0 * j / n + 500_000.0 * a / n).floor() as u32;
        self.forecast_score = (1_010_000.0 * (jc + remaining) / n + 1_000_000.0 * j / n + 500_000.0 * a / n).floor() as u32;
    }

    /// Current rank (`D..SSS+`).
    #[must_use]
    pub const fn rank(self) -> Rank {
        Rank::from_score(self.score)
    }

    /// Whether the play is currently Full Combo (`0` MISS, `> 0` judged).
    #[must_use]
    pub const fn is_full_combo(self) -> bool {
        self.total_notes > 0 && self.judged >= self.total_notes && self.miss == 0
    }

    /// Whether the play is currently All Justice (`0` MISS and `0` ATTACK).
    #[must_use]
    pub const fn is_all_justice(self) -> bool {
        self.is_full_combo() && self.attack == 0
    }

    /// Computes UMIGURI's 10-block Clear Gauge `(filled_blocks, partial_fill)` (`F0 = [12000..30000]`).
    /// Clear border is 4 blocks (`O1 = 3` zero-indexed -> `filled_blocks >= 4`).
    #[must_use]
    pub fn clear_gauge(self) -> (u8, f32) {
        const THRESHOLDS: [f64; 10] = [12_000.0, 14_000.0, 16_000.0, 18_000.0, 20_000.0, 22_000.0, 24_000.0, 26_000.0, 28_000.0, 30_000.0];
        if self.total_notes == 0 {
            return (0, 0.0);
        }
        // Standard gauge gain: scales across total notes so an all-JC play reaches ~8-10 blocks,
        // MISS deducts progress (clamped >= 0).
        let per_note = 180_000.0 / self.total_notes as f64;
        let raw = (self.justice_critical as f64 * per_note
            + self.justice as f64 * per_note * 0.9
            + self.attack as f64 * per_note * 0.45
            - self.miss as f64 * per_note * 2.2)
            .max(0.0);
        let mut rem = raw;
        for (i, &cap) in THRESHOLDS.iter().enumerate() {
            if rem < cap {
                return (i as u8, (rem / cap).clamp(0.0, 1.0) as f32);
            }
            rem -= cap;
        }
        (10, 1.0)
    }
}

/// UMIGURI real-time gameplay engine.
#[derive(Debug, Clone)]
pub struct GameEngine {
    pub states: Vec<NoteState>,
    pub summary: ScoreSummary,
    pub lane_glows: [LaneGlow; 16],
    pub popups: Vec<PopupEvent>,
    pub flashes: Vec<HitFlash>,
    /// Current chart playback time in seconds (`U.rr`).
    pub current_time: f64,
    /// Whether any AIR-HOLD / AIR-SLIDE is currently active (`9477`).
    pub air_hold_active: bool,
    /// Live world-Y height for the Air Position Line & 5-plane Air Grid (`k.Wl`).
    pub air_hand_y: Option<f64>,
    /// Live raw CHUNITHM height units (`80.0` = standard `5.0`) for IR sensor height bars.
    pub air_hand_height: Option<f32>,
    /// Smoothed opacity (`0..=1`) for the Air Position Line & Air Grid (`k.Wl`).
    pub air_line_alpha: f32,
    /// Monotonic animation clock (seconds) for pulsing effects even while paused.
    pub anim_time: f64,
    /// Bitmask of lanes (`0..16`) currently covered by an actively held ground HOLD/SLIDE sustain
    /// (used to suppress ground touch lane glow beams during active sustain).
    pub active_ground_long_lanes: u16,
    /// Rolling interpolated HUD display score (`0..=1_010_000`).
    pub display_score: f64,
    /// Rolling interpolated HUD clear gauge (`0.0..=10.0` blocks).
    pub display_gauge: f64,
    pub playing: bool,
    pub last_gauge_stock_idx: Option<u8>,
    pub last_gauge_stock_age: f64,
    pub clear_reached_age: Option<f64>,
    pub song_finish_age: Option<f64>,
    /// Elapsed seconds in the Result screen phase (`PlayMusicResult@projGame`). Starts only once
    /// the Phase 1 finish celebration has completed AND all notes (including decorative `ALD`s)
    /// AND the BGM have finished (`chusanApp.exe` State 18 `0x00df4ce0`).
    pub result_ready_age: Option<f64>,
    /// End time of the loaded BGM in chart seconds (`bgm_offset + audio_len`), if any.
    pub bgm_end_secs: Option<f64>,
    /// Bitmask of already-emitted celebration/result sound events for the current ending sequence.
    celebration_se_mask: u32,
    pub last_hit_age: f64,
    pub last_miss_age: f64,
    prev_gauge_blocks: u8,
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
    pub gauge_spec: crate::chunithm_db::GaugeDifficultySpec,
    /// Per-block gauge point capacities (`ScoreGaugeNumTableRecord.bin`).
    gauge_block_caps: [f64; 12],
    /// Whether CHUNITHM skill/gauge point tracking is active (`SkinMode::ChunithmData`).
    chunithm_gauge_active: bool,
    /// Active CHUNITHM skill rules (`Skill.xml`).
    skill_rules: Option<crate::chunithm_fs::SkillRules>,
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
}

#[inline]
const fn note_is_long(kind: PlayNoteKind) -> bool {
    matches!(
        kind,
        PlayNoteKind::Hold
            | PlayNoteKind::Slide
            | PlayNoteKind::AirHold { .. }
            | PlayNoteKind::AirSlide { .. }
            | PlayNoteKind::AirCrush { .. }
    )
}

#[inline]
fn note_is_permanently_done(note: &CompiledNote, st: &NoteState) -> bool {
    if note_is_long(note.kind) {
        st.long_state == 5
    } else {
        st.judgment.is_some()
    }
}

impl GameEngine {
    #[inline]
    fn advance_guide_floor(&mut self, chart: &CompiledChart) {
        let len = chart.notes.len().min(self.states.len());
        while self.guide_floor < len {
            let note = &chart.notes[self.guide_floor];
            let st = &self.states[self.guide_floor];
            if st.guide_fired && st.next_guide_tick >= note.ticks.len() {
                self.guide_floor += 1;
            } else {
                break;
            }
        }
    }

    #[inline]
    fn advance_judge_floor(&mut self, chart: &CompiledChart) {
        let len = chart.notes.len().min(self.states.len());
        while self.judge_floor < len {
            if note_is_permanently_done(&chart.notes[self.judge_floor], &self.states[self.judge_floor]) {
                self.judge_floor += 1;
            } else {
                break;
            }
        }
    }

    /// Active note slice upper bound for `long_state` queries around `time_secs`.
    #[inline]
    fn active_upper(&self, chart: &CompiledChart, time_secs: f64) -> usize {
        let hi = chart.notes.partition_point(|n| n.time <= time_secs.max(self.current_time) + 1.0);
        hi.min(self.states.len())
    }

    /// Whether any AIR-HOLD, AIR-SLIDE, or judged AIR-CRUSH is currently active
    /// (for the air judge line glow; matches `AirLadderNote_update` `0xc4e9ac`).
    #[must_use]
    pub fn any_air_hold_active(&self, chart: &CompiledChart) -> bool {
        let hi = self.active_upper(chart, self.current_time);
        let lo = self.judge_floor.min(hi);
        chart.notes[lo..hi].iter().zip(&self.states[lo..hi]).any(|(note, s)| match note.kind {
            PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => s.long_state == 1 || s.long_state == 2,
            PlayNoteKind::AirCrush { head_judged: true, .. } => s.long_state == 1,
            _ => false,
        })
    }
    /// Creates a new gameplay engine initialized for `chart`.
    #[must_use]
    pub fn new(chart: &CompiledChart) -> Self {
        let mut summary = ScoreSummary { total_notes: chart.total_notes, ..ScoreSummary::default() };
        summary.recompute();
        Self {
            states: vec![NoteState::default(); chart.notes.len()],
            summary,
            lane_glows: [LaneGlow::default(); 16],
            popups: Vec::new(),
            flashes: Vec::new(),
            current_time: 0.0,
            air_hold_active: false,
            air_hand_y: None,
            air_hand_height: None,
            air_line_alpha: 0.0,
            anim_time: 0.0,
            active_ground_long_lanes: 0,
            display_score: 0.0,
            display_gauge: 0.0,
            playing: false,
            last_gauge_stock_idx: None,
            last_gauge_stock_age: 10.0,
            clear_reached_age: None,
            song_finish_age: None,
            result_ready_age: None,
            bgm_end_secs: None,
            celebration_se_mask: 0,
            last_hit_age: 10.0,
            last_miss_age: 10.0,
            prev_gauge_blocks: 0,
            guide_floor: 0,
            judge_floor: 0,
            next_metronome: 0,
            skill_in_fired: false,
            autoplay_events: Vec::with_capacity(32),
            extap_scratch: Vec::with_capacity(16),
            gauge_spec: crate::chunithm_db::GaugeDifficultySpec::default(),
            gauge_block_caps: [
                12_000.0, 12_000.0, 18_000.0, 18_000.0, 18_000.0, 18_000.0,
                18_000.0, 18_000.0, 24_000.0, 24_000.0, 30_000.0, 30_000.0,
            ],
            chunithm_gauge_active: false,
            skill_rules: None,
            active_rule_key: (String::new(), 0, usize::MAX),
            gauge_points: 0.0,
            skill_bonus_gauge_points: 0.0,
            skill_remaining_limit: None,
            track_failed: false,
            skill_mid_cutin_age: None,
            skill_end_applied: false,
            chart_difficulty: 3,
        }
    }

    /// Configures active CHUNITHM skill rules and gauge table parameters explicitly (for tests or runtime).
    pub fn configure_chunithm_rules(
        &mut self,
        skill_rules: Option<crate::chunithm_fs::SkillRules>,
        gauge_spec: crate::chunithm_db::GaugeDifficultySpec,
        block_caps: [f64; 12],
    ) {
        self.chunithm_gauge_active = true;
        self.gauge_spec = gauge_spec;
        self.gauge_block_caps = block_caps;
        self.skill_remaining_limit = skill_rules
            .as_ref()
            .and_then(|r| r.death_penalty.map(|dp| dp.max_count));
        self.skill_rules = skill_rules;
        self.gauge_points = 0.0;
        self.skill_bonus_gauge_points = 0.0;
        self.track_failed = false;
        self.skill_mid_cutin_age = None;
        self.skill_end_applied = false;
    }

    /// Synchronizes active skill & gauge definitions from the loaded CHUNITHM pack when settings change.
    fn sync_chunithm_rules_if_needed(&mut self, settings: &UmiguriSettings) {
        if settings.skin_mode != crate::settings::SkinMode::ChunithmData || settings.chunithm_data_dir.is_empty() {
            if self.chunithm_gauge_active && self.active_rule_key.2 != usize::MAX {
                self.chunithm_gauge_active = false;
                self.skill_rules = None;
                self.skill_remaining_limit = None;
                self.active_rule_key = (String::new(), 0, usize::MAX);
            }
            return;
        }
        let key = (settings.skill_id.clone(), settings.gauge_set_id, self.chart_difficulty);
        if self.active_rule_key == key {
            return;
        }
        let Some(pack) = crate::chunithm_fs::get_or_load_pack(&settings.chunithm_data_dir) else {
            return;
        };
        let gauge_spec = pack.db.gauge_spec(settings.gauge_set_id, self.chart_difficulty);
        let block_caps: [f64; 12] = std::array::from_fn(|i| pack.db.gauge_block_points(i));
        let skill_rules = pack.catalog.find_skill(&settings.skill_id).map(|s| s.rules.clone());
        self.active_rule_key = key;
        self.chunithm_gauge_active = true;
        self.gauge_spec = gauge_spec;
        self.gauge_block_caps = block_caps;
        if self.summary.judged == 0 {
            self.skill_remaining_limit = skill_rules
                .as_ref()
                .and_then(|r| r.death_penalty.map(|dp| dp.max_count));
        }
        self.skill_rules = skill_rules;
    }

    /// Converts current `gauge_points` into `(filled_blocks, partial_fill)` capped at `gauge_spec.max_blocks`.
    #[must_use]
    pub fn chunithm_gauge_blocks(&self) -> (u8, f32) {
        let max_b = self.gauge_spec.max_blocks.clamp(1, 12) as usize;
        let mut rem = self.gauge_points.max(0.0);
        for i in 0..max_b {
            let cap = self.gauge_block_caps[i].max(1.0);
            if rem < cap {
                return (i as u8, (rem / cap).clamp(0.0, 1.0) as f32);
            }
            rem -= cap;
        }
        (max_b as u8, 1.0)
    }

    /// Returns whether the clear condition is currently satisfied (`!track_failed && blocks >= clear_blocks`).
    #[must_use]
    pub fn is_cleared(&self) -> bool {
        if self.track_failed {
            return false;
        }
        let (blocks, _) = if self.chunithm_gauge_active {
            self.chunithm_gauge_blocks()
        } else {
            self.summary.clear_gauge()
        };
        let req = if self.chunithm_gauge_active {
            self.gauge_spec.clear_blocks
        } else {
            3
        };
        blocks >= req
    }

    /// Sets the loaded BGM end time in chart seconds (`bgm_offset + audio_length`) so
    /// `PlayFinish` waits for the music to end before transitioning to the Result screen.
    pub fn set_bgm_end(&mut self, bgm_end_secs: Option<f64>) {
        self.bgm_end_secs = bgm_end_secs;
    }

    /// Rounded rolling HUD score (`0..=1_010_000`).
    #[inline]
    #[must_use]
    pub fn display_score_u32(&self) -> u32 {
        self.display_score.round().clamp(0.0, 1_010_000.0) as u32
    }

    /// Rolling HUD clear gauge `(filled_blocks, partial_fill)` (`0..=12`, `0.0..=1.0`).
    #[inline]
    #[must_use]
    pub fn display_gauge_parts(&self) -> (u8, f32) {
        let max_b = if self.chunithm_gauge_active {
            f64::from(self.gauge_spec.max_blocks.clamp(1, 12))
        } else {
            10.0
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

    /// Resets all gameplay state and seeks cleanly to `time_secs`, populating prior score/combo/gauge
    /// and immediately evaluating active Air-Hold / ground long-note state for seamless mid-song seeking.
    pub fn seek(&mut self, chart: &CompiledChart, time_secs: f64) {
        self.states.clear();
        self.states.resize(chart.notes.len(), NoteState::default());
        self.summary = ScoreSummary { total_notes: chart.total_notes, ..ScoreSummary::default() };
        self.lane_glows = [LaneGlow::default(); 16];
        self.popups.clear();
        self.flashes.clear();
        self.current_time = time_secs;
        self.guide_floor = 0;
        self.judge_floor = 0;
        self.next_metronome = chart.metronome_times.partition_point(|&t| t < time_secs - 0.005);
        self.skill_in_fired = time_secs >= -0.05;

        // Mark notes strictly before `time_secs` as already judged (JC) so score/combo/gauge and
        // active long-note sustain continuity match playing up to `time_secs`.
        let cutoff = time_secs - 0.05;
        let mut prior_judged = 0usize;
        for (note, st) in chart.notes.iter().zip(self.states.iter_mut()) {
            let head_counts = !matches!(
                note.kind,
                PlayNoteKind::AirHold { .. }
                    | PlayNoteKind::AirSlide { .. }
                    | PlayNoteKind::AirCrush { head_judged: false, .. }
            );
            if note.end_time < cutoff {
                st.judgment = Some(Judgment::JusticeCritical);
                st.long_state = 5;
                st.next_tick = note.ticks.len();
                st.guide_fired = true;
                st.next_guide_tick = note.ticks.len();
                if head_counts {
                    prior_judged += 1;
                }
                prior_judged += note.ticks.len();
            } else if note.time < cutoff {
                st.judgment = Some(Judgment::JusticeCritical);
                st.guide_fired = true;
                st.ever_held = true;
                st.long_state = 1;
                if head_counts {
                    prior_judged += 1;
                }
                while st.next_tick < note.ticks.len() && note.ticks[st.next_tick].time < cutoff {
                    st.next_tick += 1;
                    prior_judged += 1;
                }
                while st.next_guide_tick < note.ticks.len() && note.ticks[st.next_guide_tick].time < cutoff {
                    st.next_guide_tick += 1;
                }
            }
        }

        let prior = prior_judged.min(chart.total_notes);
        self.summary.judged = prior;
        self.summary.justice_critical = prior;
        self.summary.combo = prior;
        self.summary.max_combo = prior;
        self.summary.recompute();
        self.display_score = f64::from(self.summary.score);
        self.track_failed = false;
        self.skill_mid_cutin_age = None;
        self.skill_end_applied = false;
        self.skill_bonus_gauge_points = 0.0;
        self.skill_remaining_limit = self
            .skill_rules
            .as_ref()
            .and_then(|r| r.death_penalty.map(|dp| dp.max_count));
        if self.chunithm_gauge_active && chart.total_notes > 0 {
            let per_note_base = 120_000.0 / chart.total_notes as f64;
            let boost_mul = self
                .skill_rules
                .as_ref()
                .map_or(1.0, |r| {
                    let rate: f64 = r
                        .gauge_assists
                        .iter()
                        .filter(|g| g.scene == 0 && g.combo_num == 0 && g.rate_add_percent > 0.0)
                        .map(|g| g.rate_add_percent / 100.0)
                        .sum();
                    if rate > 0.0 { rate } else { 1.0 }
                });
            let base_pts = prior as f64 * per_note_base;
            self.gauge_points = base_pts * boost_mul;
            self.skill_bonus_gauge_points = self.gauge_points - base_pts;
        } else {
            self.gauge_points = 0.0;
        }
        let (gb, gp) = if self.chunithm_gauge_active {
            self.chunithm_gauge_blocks()
        } else {
            self.summary.clear_gauge()
        };
        let max_b = if self.chunithm_gauge_active {
            f64::from(self.gauge_spec.max_blocks.clamp(1, 12))
        } else {
            10.0
        };
        let req_b = if self.chunithm_gauge_active {
            self.gauge_spec.clear_blocks
        } else {
            3
        };
        self.display_gauge = (f64::from(gb) + f64::from(gp)).min(max_b);
        self.prev_gauge_blocks = gb;
        self.last_gauge_stock_idx = None;
        self.last_gauge_stock_age = 10.0;
        self.clear_reached_age = (gb >= req_b).then_some(10.0);
        let all_judged = self.summary.total_notes > 0 && self.summary.judged >= self.summary.total_notes;
        self.song_finish_age = all_judged.then_some(10.0);
        let ready_for_result = all_judged
            && time_secs >= chart.last_note_end_time
            && self.bgm_end_secs.is_none_or(|b| time_secs >= b);
        self.result_ready_age = ready_for_result.then_some(10.0);
        self.celebration_se_mask = if all_judged { u32::MAX } else { 0 };
        self.last_hit_age = 10.0;
        self.last_miss_age = 10.0;

        self.advance_guide_floor(chart);
        self.advance_judge_floor(chart);
        let hi = self.active_upper(chart, time_secs);
        let lo = self.judge_floor.min(hi);

        self.air_hold_active = self.any_air_hold_active(chart);
        let mut sum_y = 0.0_f64;
        let mut sum_h = 0.0_f64;
        let mut count = 0usize;
        for (note, st) in chart.notes[lo..hi].iter().zip(&self.states[lo..hi]) {
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. })
                && st.long_state == 1
                && let Some((_, _, h)) = CompiledChart::sample_long_at(&note.path, time_secs)
            {
                sum_y += air_height_to_y(h.round() as i32);
                sum_h += h;
                count += 1;
            }
        }
        self.air_hand_y = (count > 0).then(|| sum_y / count as f64);
        self.air_hand_height = (count > 0).then(|| (sum_h / count as f64) as f32);
        self.air_line_alpha = if self.air_hold_active { 1.0 } else { 0.0 };
        self.active_ground_long_lanes = self.compute_active_ground_long_lanes(chart, time_secs);
    }

    fn compute_active_ground_long_lanes(&self, chart: &CompiledChart, time_secs: f64) -> u16 {
        let hi = self.active_upper(chart, time_secs);
        let lo = self.judge_floor.min(hi);
        let mut mask = 0u16;
        for (note, st) in chart.notes[lo..hi].iter().zip(&self.states[lo..hi]) {
            if matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide)
                && st.long_state == 1
                && let Some((cur_l, cur_w, _)) = CompiledChart::sample_long_at(&note.path, time_secs)
            {
                let start = cur_l.floor().clamp(0.0, 16.0) as u32;
                let end = (cur_l + cur_w).ceil().clamp(0.0, 16.0) as u32;
                for lane in start..end {
                    mask |= 1u16 << lane;
                }
            }
        }
        mask
    }

    /// Advances gameplay by one frame at `time_secs` (`dt` seconds since last frame).
    /// Returns any sound effects triggered during this step.
    pub fn update(
        &mut self,
        chart: &CompiledChart,
        time_secs: f64,
        dt: f64,
        input: &InputState,
        settings: &UmiguriSettings,
        playing: bool,
    ) -> Vec<SoundEvent> {
        let dt = dt.clamp(0.0, 0.1);
        self.anim_time += dt;
        self.current_time = time_secs;
        self.playing = playing;

        // Age popups, flashes, combo pop, and lane glows.
        self.summary.combo_pop_age += dt;
        for popup in &mut self.popups {
            popup.age += dt;
        }
        self.popups.retain(|p| p.age < 0.5);

        for flash in &mut self.flashes {
            flash.age += dt;
        }
        self.flashes.retain(|f| f.age < 1.0);

        for (lane, glow) in self.lane_glows.iter_mut().enumerate() {
            glow.age += dt;
            if input.lane_held(lane) {
                if glow.kind == LaneGlowKind::None {
                    glow.kind = LaneGlowKind::Touch;
                    glow.age = 0.0;
                } else if glow.kind != LaneGlowKind::Touch && glow.age > 0.14 {
                    glow.kind = LaneGlowKind::Touch;
                    glow.age = 0.05;
                }
            } else if glow.kind == LaneGlowKind::Touch || glow.age > 0.14 {
                glow.kind = LaneGlowKind::None;
                glow.age = 0.0;
            }
        }

        if !playing {
            self.air_hold_active = self.any_air_hold_active(chart);
            let (hand_y, hand_h) = self.sample_air_hand(chart, time_secs, input, settings);
            self.air_hand_y = hand_y;
            self.air_hand_height = hand_h;
            self.air_line_alpha = if self.air_hold_active { 1.0 } else { 0.0 };
            self.active_ground_long_lanes = self.compute_active_ground_long_lanes(chart, time_secs);
            return Vec::new();
        }

        let mut sounds = Vec::new();
        self.sync_chunithm_rules_if_needed(settings);
        let windows = JudgeWindows::standard(chart.easy_tap);

        if let Some(age) = &mut self.skill_mid_cutin_age {
            *age += dt;
            if *age > 1.8 {
                self.skill_mid_cutin_age = None;
            }
        }

        // 0a. Pre-chart skill cut-in SE (`PlayMusicInfoObject` State 2 `0xd1cd13`, `se_skill_in`).
        if !self.skill_in_fired
            && let Some(skill_t) = crate::chunithm_skin::pre_chart_skill_se_time(settings)
            && time_secs >= skill_t
        {
            self.skill_in_fired = true;
            if time_secs < skill_t + 0.25 {
                sounds.push(SoundEvent::SkillIn);
            }
        }

        // 0b. Track-start metronome (`Fumen::createClick` `0x122a6b0`, `se_count`).
        while self.next_metronome < chart.metronome_times.len()
            && chart.metronome_times[self.next_metronome] <= time_secs
        {
            self.next_metronome += 1;
            if settings.vol_guide > 0 {
                sounds.push(SoundEvent::Metronome);
            }
        }

        // 1. Guide SEs (`Ti()`): fire at exact chart note time `note.time <= time_secs`.
        if !self.track_failed && settings.vol_guide > 0 {
            self.emit_guide_sounds(chart, time_secs, &mut sounds);
        }

        // 2. Auto-play (`Fi()`) or manual gameplay (`Ci()`), halted immediately on forced Track Fail.
        let judge_time = time_secs + settings.judge_offset_secs();
        let air_offset = settings.air_judge_offset_secs();
        if !self.track_failed {
            if settings.auto_play {
                self.step_autoplay(chart, judge_time, air_offset, settings, &mut sounds);
            } else {
                self.step_manual(chart, judge_time, air_offset, dt, input, &windows, settings, &mut sounds);
            }
        }

        self.air_hold_active = self.any_air_hold_active(chart);
        let (hand_y, hand_h) = self.sample_air_hand(chart, time_secs, input, settings);
        self.air_hand_y = hand_y;
        self.air_hand_height = hand_h;
        let target_alpha = if self.air_hold_active { 1.0_f32 } else { 0.0_f32 };
        let rate = if self.air_hold_active { 10.0_f32 } else { 7.0_f32 };
        let delta = (dt as f32 * rate).min(1.0);
        self.air_line_alpha += (target_alpha - self.air_line_alpha) * delta;
        if self.air_line_alpha < 0.005 && !self.air_hold_active {
            self.air_line_alpha = 0.0;
        }
        self.active_ground_long_lanes = self.compute_active_ground_long_lanes(chart, judge_time);

        // Smooth rolling HUD score & clear gauge display interpolation.
        let lerp_t = (1.0 - (-dt * 18.0).exp()).clamp(0.0, 1.0);
        let target_score = f64::from(self.summary.score);
        if (target_score - self.display_score).abs() < 0.5 {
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
            f64::from(self.gauge_spec.max_blocks.clamp(1, 12))
        } else {
            10.0
        };
        let req_b = if self.chunithm_gauge_active {
            self.gauge_spec.clear_blocks
        } else {
            3
        };
        let target_gauge = (f64::from(gb) + f64::from(gp)).min(max_b);
        if (target_gauge - self.display_gauge).abs() < 0.002 {
            self.display_gauge = target_gauge;
        } else {
            self.display_gauge += (target_gauge - self.display_gauge) * lerp_t;
        }

        self.last_gauge_stock_age += dt;
        self.last_hit_age += dt;
        self.last_miss_age += dt;
        if let Some(age) = &mut self.clear_reached_age {
            *age += dt;
        }
        if let Some(age) = &mut self.song_finish_age {
            *age += dt;
        }
        if let Some(age) = &mut self.result_ready_age {
            *age += dt;
        }
        let cur_blocks = (self.display_gauge.floor() as u8).min(12);
        if cur_blocks > self.prev_gauge_blocks {
            self.last_gauge_stock_idx = Some(cur_blocks.saturating_sub(1));
            self.last_gauge_stock_age = 0.0;
            if cur_blocks >= req_b && self.clear_reached_age.is_none() {
                self.clear_reached_age = Some(0.0);
            }
        }
        self.prev_gauge_blocks = cur_blocks;
        let finished_naturally = self.summary.total_notes > 0 && self.summary.judged >= self.summary.total_notes;
        if finished_naturally && !self.skill_end_applied {
            self.skill_end_applied = true;
            self.apply_skill_end_bonuses();
        }
        if self.track_failed || finished_naturally {
            let phase1_dur = if self.track_failed {
                1.17
            } else {
                f64::from(crate::surfride::hud::result_phase1_duration(
                    self.summary.is_all_justice(),
                    self.summary.is_full_combo(),
                ))
            };
            // Phase 1 (`PlayFinish::startAward`, `chusanApp.exe:0xd20eb0..0xd21100`):
            // FULL COMBO plays SystemVoice `0001` (`SoundCue1=0x03`), ALL JUSTICE / AJC plays
            // SystemVoice `0002` (`SoundCue1=0x04`); `SoundCue0` is unset (`0xffffffff`).
            if self.song_finish_age.is_none() {
                self.song_finish_age = Some(0.0);
                if !self.track_failed && (self.celebration_se_mask & (1 << 0)) == 0 {
                    self.celebration_se_mask |= 1 << 0;
                    if self.summary.is_all_justice() {
                        sounds.push(SoundEvent::VoiceAllJustice);
                    } else if self.summary.is_full_combo() {
                        sounds.push(SoundEvent::VoiceFullCombo);
                    }
                }
            }
            let wipe_start = (phase1_dur - 0.16).max(0.0);
            if self.song_finish_age.is_some_and(|a| a >= wipe_start)
                && (self.celebration_se_mask & (1 << 1)) == 0
            {
                self.celebration_se_mask |= 1 << 1;
                sounds.push(SoundEvent::SystemTransition);
            }
            let finish_done = self.song_finish_age.is_some_and(|a| a >= phase1_dur);
            let tails_done = self.track_failed || time_secs >= chart.last_note_end_time;
            let bgm_done = self.track_failed || self.bgm_end_secs.is_none_or(|b| time_secs >= b);
            if finish_done && tails_done && bgm_done {
                if self.result_ready_age.is_none() {
                    self.result_ready_age = Some(0.0);
                }
                if let Some(res_age) = self.result_ready_age {
                    let res_frame = res_age * 60.0;
                    let cleared = self.is_cleared();
                    // Phase 2 Enter (`PlayMusicResultSuccess`, `0xd0520d..0xd0523e`).
                    if (self.celebration_se_mask & (1 << 2)) == 0 {
                        self.celebration_se_mask |= 1 << 2;
                        sounds.push(if cleared { SoundEvent::ResultSuccess } else { SoundEvent::ResultFailed });
                    }
                    // Result BGM (`PlayMusicResult`, `0xd17ca7 -> 0xd17ce1`): starts `CHU_BGM_RESULT`
                    // as soon as `PlayMusicResultSuccess` (`A_success_00_in` 121f / `A_failed_in` 100f) finishes.
                    let bgm_start_frame = if cleared { 121.0 } else { 100.0 };
                    if res_frame >= bgm_start_frame && (self.celebration_se_mask & (1 << 3)) == 0 {
                        self.celebration_se_mask |= 1 << 3;
                        sounds.push(SoundEvent::ResultBgmStart);
                    }
                    // Step 0 (`PlayMusicResultScore`, `0xd0edc3..0xd0ee18`): Score reveal + NEW RECORD voice.
                    if res_frame >= 170.0 && (self.celebration_se_mask & (1 << 4)) == 0 {
                        self.celebration_se_mask |= 1 << 4;
                        sounds.push(SoundEvent::ResultScore);
                        if self.summary.score > 0 {
                            sounds.push(SoundEvent::VoiceNewRecord);
                        }
                    }
                    // Step 1 (`0xd0efd0 -> 0xd0f5b5`): Rank SE ONLY for S..SSS+ (D..AAA play no Rank SE).
                    if res_frame >= 215.0 && (self.celebration_se_mask & (1 << 5)) == 0 {
                        self.celebration_se_mask |= 1 << 5;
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
                    if res_frame >= 275.0 && (self.celebration_se_mask & (1 << 6)) == 0 {
                        self.celebration_se_mask |= 1 << 6;
                        sounds.push(SoundEvent::VoiceRank(Rank::from_score(self.summary.score)));
                    }
                    // Step 2 (`0xd0fd80 -> 0xd1023b..0xd10283`): FC / AJ / AJC lamp stamps on
                    // `L_Result_sco_award` (staggered +20f after `A_in_clear` when cleared).
                    let award_stamp_frame = if cleared { 295.0 } else { 275.0 };
                    if res_frame >= award_stamp_frame && (self.celebration_se_mask & (1 << 7)) == 0 {
                        self.celebration_se_mask |= 1 << 7;
                        if self.summary.is_all_justice() {
                            sounds.push(SoundEvent::ResultPerfect);
                        } else if self.summary.is_full_combo() {
                            sounds.push(SoundEvent::ResultFullCombo);
                        }
                    }
                    // Step 3 (`0xd0b150 -> 0xd0b325`): Judge breakdown reveal.
                    if res_frame >= 315.0 && (self.celebration_se_mask & (1 << 8)) == 0 {
                        self.celebration_se_mask |= 1 << 8;
                        sounds.push(SoundEvent::ResultDetail);
                    }
                }
            } else {
                if (self.celebration_se_mask & (1 << 3)) != 0 {
                    sounds.push(SoundEvent::ResultBgmStop);
                }
                self.result_ready_age = None;
                self.celebration_se_mask &= !((1 << 2) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 8));
            }
        } else {
            if (self.celebration_se_mask & (1 << 3)) != 0 {
                sounds.push(SoundEvent::ResultBgmStop);
            }
            self.song_finish_age = None;
            self.result_ready_age = None;
            self.celebration_se_mask = 0;
        }

        sounds
    }

    fn sample_air_hand(
        &self,
        chart: &CompiledChart,
        time_secs: f64,
        input: &InputState,
        settings: &UmiguriSettings,
    ) -> (Option<f64>, Option<f32>) {
        let hi = self.active_upper(chart, time_secs);
        let lo = self.judge_floor.min(hi);
        let mut sum_y = 0.0_f64;
        let mut sum_h = 0.0_f64;
        let mut count = 0usize;
        for (note, st) in chart.notes[lo..hi].iter().zip(&self.states[lo..hi]) {
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. })
                && st.long_state == 1
                && let Some((_, _, h)) = CompiledChart::sample_long_at(&note.path, time_secs)
            {
                sum_y += air_height_to_y(h.round() as i32);
                sum_h += h;
                count += 1;
            }
        }
        if count > 0 {
            (Some(sum_y / count as f64), Some((sum_h / count as f64) as f32))
        } else if !settings.auto_play && input.air_held() {
            (Some(AIR_BASE_Y), Some(80.0))
        } else {
            (None, None)
        }
    }

    fn emit_guide_sounds(&mut self, chart: &CompiledChart, time_secs: f64, sounds: &mut Vec<SoundEvent>) {
        let hi = chart.notes.partition_point(|n| n.time <= time_secs).min(self.states.len());
        let lo = self.guide_floor.min(hi);
        let mut fired_any = false;
        for (note, st) in chart.notes[lo..hi].iter().zip(&mut self.states[lo..hi]) {
            if !st.guide_fired && note.time <= time_secs {
                st.guide_fired = true;
                if !matches!(
                    note.kind,
                    PlayNoteKind::Damage
                        | PlayNoteKind::Air { .. }
                        | PlayNoteKind::AirHold { .. }
                        | PlayNoteKind::AirSlide { .. }
                        | PlayNoteKind::AirCrush { head_judged: false, .. }
                ) {
                    fired_any = true;
                }
            }
            while st.next_guide_tick < note.ticks.len() && note.ticks[st.next_guide_tick].time <= time_secs {
                let kind = note.ticks[st.next_guide_tick].kind;
                st.next_guide_tick += 1;
                if !matches!(kind, LongTickKind::SustainTick) {
                    fired_any = true;
                }
            }
        }
        self.advance_guide_floor(chart);
        if fired_any {
            sounds.push(SoundEvent::Guide);
        }
    }

    #[expect(clippy::too_many_lines, reason = "handles autoplay for all note kinds in one pass")]
    fn step_autoplay(
        &mut self,
        chart: &CompiledChart,
        judge_time: f64,
        air_offset: f64,
        settings: &UmiguriSettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let max_t = judge_time.max(judge_time - air_offset) + 1e-6;
        let hi = chart.notes.partition_point(|n| n.time <= max_t).min(self.states.len());
        let lo = self.judge_floor.min(hi);

        let mut events = std::mem::take(&mut self.autoplay_events);
        events.clear();
        for idx in lo..hi {
            let note = &chart.notes[idx];
            let st = &self.states[idx];
            let is_air = matches!(
                note.kind,
                PlayNoteKind::Air { .. }
                    | PlayNoteKind::AirHold { .. }
                    | PlayNoteKind::AirSlide { .. }
                    | PlayNoteKind::AirCrush { .. }
            );
            let t = if is_air { judge_time - air_offset } else { judge_time };
            if st.judgment.is_none() && note.time <= t {
                events.push((idx, None));
            }
            let mut ti = st.next_tick;
            while ti < note.ticks.len() && note.ticks[ti].time <= t {
                events.push((idx, Some(ti)));
                ti += 1;
            }
        }

        for &(idx, tick_idx) in &events {
            let note = &chart.notes[idx];
            match tick_idx {
                None => {
                    self.states[idx].judgment = Some(Judgment::JusticeCritical);
                    match note.kind {
                        PlayNoteKind::Tap => {
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                HitEffectKind::Tap,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::ExTap(dir) => {
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                HitEffectKind::ExTap(dir),
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            sounds.push(SoundEvent::ExTap);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::Flick(dir) => {
                            let fx = flick_effect_kind(dir, note.lane, note.width);
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                fx,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            sounds.push(SoundEvent::Flick);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::Damage => {
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                HitEffectKind::Tap,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                        }
                        PlayNoteKind::Hold | PlayNoteKind::Slide => {
                            self.states[idx].long_state = 1;
                            self.states[idx].ever_held = true;
                            let fx = if note.ex_head { HitEffectKind::ExTap(note.ex_dir) } else { HitEffectKind::Tap };
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                false,
                                fx,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Tap);
                            if note.ex_head {
                                sounds.push(SoundEvent::ExTap);
                            }
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
                        }
                        PlayNoteKind::Air { down, .. } => {
                            let fx = if down { HitEffectKind::AirDown } else { HitEffectKind::AirUp };
                            self.record_judge(
                                note,
                                Judgment::JusticeCritical,
                                TimingDetail::Exact,
                                true,
                                fx,
                                settings,
                                sounds,
                            );
                            sounds.push(if down { SoundEvent::AirDown } else { SoundEvent::AirUp });
                        }
                        PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => {
                            self.states[idx].long_state = 1;
                            self.states[idx].ever_held = true;
                            sounds.push(SoundEvent::AirHold);
                        }
                        PlayNoteKind::AirCrush { head_judged, .. } => {
                            self.states[idx].long_state = 1;
                            if head_judged {
                                self.record_judge(
                                    note,
                                    Judgment::JusticeCritical,
                                    TimingDetail::Exact,
                                    true,
                                    HitEffectKind::AirCrush,
                                    settings,
                                    sounds,
                                );
                                sounds.push(SoundEvent::AirCrush);
                            }
                        }
                    }
                }
                Some(ti) => {
                    self.states[idx].next_tick = ti + 1;
                    let tick = note.ticks[ti];
                    let is_air = matches!(
                        tick.kind,
                        LongTickKind::AirAction | LongTickKind::AirActionEnd | LongTickKind::AirCrushTick
                    ) || matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. });
                    let fx = match tick.kind {
                        LongTickKind::SustainTick => {
                            if matches!(note.kind, PlayNoteKind::AirSlide { .. }) {
                                HitEffectKind::AirSlideTick
                            } else if is_air {
                                HitEffectKind::AirHoldTick
                            } else {
                                HitEffectKind::HoldSlideTick
                            }
                        }
                        LongTickKind::SlideRelay | LongTickKind::GroundTail => HitEffectKind::HoldSlideTick,
                        LongTickKind::AirAction => HitEffectKind::AirAction,
                        LongTickKind::AirActionEnd => HitEffectKind::AirActionEnd,
                        LongTickKind::AirCrushTick => HitEffectKind::AirCrush,
                    };
                    self.record_tick_judge(
                        tick.lane + tick.width * 0.5,
                        tick.width,
                        tick.height,
                        is_air,
                        matches!(note.kind, PlayNoteKind::Slide),
                        Judgment::JusticeCritical,
                        TimingDetail::Exact,
                        fx,
                        settings,
                        sounds,
                    );
                    match tick.kind {
                        LongTickKind::SustainTick => {}
                        LongTickKind::SlideRelay | LongTickKind::GroundTail => {
                            sounds.push(if matches!(note.kind, PlayNoteKind::Hold) {
                                SoundEvent::HoldStep
                            } else {
                                SoundEvent::SlideStep
                            });
                            self.set_lane_glow(tick.lane.round() as i32, tick.width.round() as i32, LaneGlowKind::JusticeCritical);
                        }
                        LongTickKind::AirAction | LongTickKind::AirActionEnd => sounds.push(SoundEvent::AirAction),
                        LongTickKind::AirCrushTick => sounds.push(SoundEvent::AirCrush),
                    }
                }
            }
        }
        self.autoplay_events = events;

        // Complete finished long notes at `end_time` (handles `EndNoAction` & 0-tick longs).
        // Ground touch/judge lane glows are suppressed during active HOLD / SLIDE sustain.
        for idx in lo..hi {
            if self.states[idx].long_state != 1 {
                continue;
            }
            let note = &chart.notes[idx];
            let is_air = matches!(
                note.kind,
                PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } | PlayNoteKind::AirCrush { .. }
            );
            let t = if is_air { judge_time - air_offset } else { judge_time };
            if t >= note.end_time && self.states[idx].next_tick >= note.ticks.len() {
                self.states[idx].long_state = 5;
                self.push_air_hold_end_flash(note);
            }
        }
        self.advance_judge_floor(chart);
    }

    /// An AIR-HOLD / AIR-SLIDE that ends without an AIR-ACTION still closes with the
    /// cabinet's end splash; it adds no judgment, only the visual at the path's last node.
    fn push_air_hold_end_flash(&mut self, note: &CompiledNote) {
        if !matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) {
            return;
        }
        if note.ticks.last().is_some_and(|t| t.kind == LongTickKind::AirActionEnd) {
            return;
        }
        let Some(end) = note.path.last() else { return };
        self.flashes.push(HitFlash {
            lane_center: end.lane + end.width * 0.5,
            width: end.width,
            height: end.height,
            color: 0xFF_D740,
            judgment: Judgment::JusticeCritical,
            is_air: true,
            kind: HitEffectKind::AirHoldEnd,
            age: 0.0,
        });
        if self.flashes.len() > 64 {
            self.flashes.remove(0);
        }
    }

    #[expect(clippy::too_many_arguments, reason = "manual gameplay tick requires chart, clocks, input, windows, settings")]
    #[expect(clippy::too_many_lines, reason = "exact UMIGURI Ci() priority pass across all note types")]
    fn step_manual(
        &mut self,
        chart: &CompiledChart,
        judge_time: f64,
        air_offset: f64,
        dt: f64,
        input: &InputState,
        windows: &JudgeWindows,
        settings: &UmiguriSettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        // Mutable rising-edge buffer (`h[0..32]`), consumed by ground notes in UMIGURI's priority order.
        let mut rising = [false; 32];
        for (i, slot) in rising.iter_mut().enumerate() {
            *slot = input.rising(i);
        }

        let air_edge = input.air_edge();
        let air_held = input.air_held();

        let max_fast = windows
            .air_up
            .fast_atk
            .max(windows.air_down.fast_atk)
            .max(windows.air_up_flick.fast_atk)
            .max(windows.air_down_flick.fast_atk)
            .max(windows.tap.fast_atk)
            .max(windows.flick.tap_fast)
            .max(windows.air_crush.fast_atk)
            .max(windows.damage.bad)
            + 0.05;
        let max_t = judge_time.max(judge_time - air_offset) + max_fast;
        let hi = chart.notes.partition_point(|n| n.time <= max_t).min(self.states.len());
        let lo = self.judge_floor.min(hi);

        // Pass 1: AIR, AIR-CRUSH, AIR-HOLD, AIR-SLIDE (lines 8701–8787).
        for idx in lo..hi {
            let note = &chart.notes[idx];
            match note.kind {
                PlayNoteKind::Air { down, on_flick, .. } => {
                    if self.states[idx].judgment.is_some() {
                        continue;
                    }
                    let w = match (down, on_flick) {
                        (false, false) => &windows.air_up,
                        (true, false) => &windows.air_down,
                        (false, true) => &windows.air_up_flick,
                        (true, true) => &windows.air_down_flick,
                    };
                    let delta = note.time - judge_time + air_offset;
                    let fx = if down { HitEffectKind::AirDown } else { HitEffectKind::AirUp };
                    if delta < w.late_atk {
                        self.states[idx].judgment = Some(Judgment::Miss);
                        self.record_judge(note, Judgment::Miss, TimingDetail::Late, true, fx, settings, sounds);
                        sounds.push(SoundEvent::Miss);
                    } else if air_edge && delta <= w.fast_atk {
                        let (j, detail) = evaluate_tier(delta, w);
                        self.states[idx].judgment = Some(j);
                        self.record_judge(note, j, detail, true, fx, settings, sounds);
                        if j <= Judgment::Justice {
                            sounds.push(if down { SoundEvent::AirDown } else { SoundEvent::AirUp });
                        } else if j == Judgment::Attack {
                            sounds.push(SoundEvent::Attack);
                        }
                    }
                }
                PlayNoteKind::AirCrush { head_judged, .. } => {
                    let delta = note.time - judge_time + air_offset;
                    if self.states[idx].judgment.is_none() {
                        if !head_judged {
                            if delta <= 0.0 {
                                self.states[idx].judgment = Some(Judgment::JusticeCritical);
                                self.states[idx].long_state = 1;
                            }
                        } else if delta < windows.air_crush.late_atk {
                            self.states[idx].judgment = Some(Judgment::Miss);
                            self.record_judge(
                                note,
                                Judgment::Miss,
                                TimingDetail::Late,
                                true,
                                HitEffectKind::AirCrush,
                                settings,
                                sounds,
                            );
                            sounds.push(SoundEvent::Miss);
                        } else if (air_edge || air_held) && delta <= windows.air_crush.fast_atk {
                            let (j, detail) = evaluate_tier(delta, &windows.air_crush);
                            self.states[idx].judgment = Some(j);
                            self.states[idx].long_state = 1;
                            self.record_judge(note, j, detail, true, HitEffectKind::AirCrush, settings, sounds);
                            if j <= Judgment::Justice {
                                sounds.push(SoundEvent::AirCrush);
                            }
                        }
                    }
                    // AirCrush interval ticks (`l0`).
                    while self.states[idx].next_tick < note.ticks.len() {
                        let ti = self.states[idx].next_tick;
                        let tick = note.ticks[ti];
                        let td = tick.time - judge_time + air_offset;
                        if td < windows.air_crush.late_atk {
                            self.states[idx].next_tick = ti + 1;
                            self.record_tick_judge(
                                tick.lane + tick.width * 0.5,
                                tick.width,
                                tick.height,
                                true,
                                false,
                                Judgment::Miss,
                                TimingDetail::Late,
                                HitEffectKind::AirCrush,
                                settings,
                                sounds,
                            );
                        } else if (air_edge || air_held) && td <= windows.air_crush.fast_atk {
                            self.states[idx].next_tick = ti + 1;
                            let (j, detail) = evaluate_tier(td, &windows.air_crush);
                            self.record_tick_judge(
                                tick.lane + tick.width * 0.5,
                                tick.width,
                                tick.height,
                                true,
                                false,
                                j,
                                detail,
                                HitEffectKind::AirCrush,
                                settings,
                                sounds,
                            );
                            if j <= Judgment::Justice {
                                sounds.push(SoundEvent::AirCrush);
                            }
                        } else {
                            break;
                        }
                    }
                    if judge_time - air_offset >= note.end_time && self.states[idx].next_tick >= note.ticks.len() {
                        self.states[idx].long_state = 5;
                    }
                }
                PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => {
                    let delta = note.time - judge_time + air_offset;
                    if self.states[idx].judgment.is_none() {
                        if delta < windows.air_up.late_atk {
                            self.states[idx].judgment = Some(Judgment::Miss);
                            self.states[idx].long_state = 3;
                        } else if (air_edge || air_held) && delta <= windows.air_up.fast_atk {
                            self.states[idx].judgment = Some(Judgment::JusticeCritical);
                            self.states[idx].long_state = 1;
                            self.states[idx].ever_held = true;
                            self.states[idx].re_held = true;
                            sounds.push(SoundEvent::AirHold);
                        }
                    }
                    if self.states[idx].long_state > 0 && self.states[idx].long_state < 5 {
                        if self.states[idx].long_state == 3 {
                            if air_edge {
                                self.states[idx].long_state = 1;
                            }
                        } else {
                            self.states[idx].long_state = if air_held { 1 } else { 2 };
                        }
                        if self.states[idx].long_state == 1 {
                            self.states[idx].ever_held = true;
                            self.states[idx].re_held = true;
                        } else {
                            self.states[idx].drop_timer += dt;
                        }

                        // Advance past any ticks already judged out-of-order.
                        while self.states[idx].next_tick < note.ticks.len()
                            && self.states[idx].is_tick_judged(self.states[idx].next_tick)
                        {
                            self.states[idx].next_tick += 1;
                        }

                        // Scan SustainTicks and AirAction/AirActionEnd independently so an unjudged
                        // SustainTick ahead (`td > 0`) does not block an early hit on a following AirAction.
                        let total_ticks = note.ticks.len();
                        let mut air_action_consumed = false;
                        for ti in self.states[idx].next_tick..total_ticks {
                            if self.states[idx].is_tick_judged(ti) {
                                continue;
                            }
                            let tick = note.ticks[ti];
                            let td = tick.time - judge_time + air_offset;
                            if td > windows.air_action.fast_atk {
                                break;
                            }
                            match tick.kind {
                                LongTickKind::SustainTick => {
                                    if td <= 0.0 {
                                        self.states[idx].mark_tick_judged(ti, total_ticks);
                                        let st = &mut self.states[idx];
                                        let j = if !st.ever_held || st.drop_timer > windows.air_long.limit_atk {
                                            Judgment::Miss
                                        } else if st.drop_timer <= windows.air_long.limit_jcr {
                                            Judgment::JusticeCritical
                                        } else if st.drop_timer <= windows.air_long.limit_jst {
                                            Judgment::Justice
                                        } else {
                                            Judgment::Attack
                                        };
                                        if st.re_held {
                                            st.drop_timer = 0.0;
                                            st.re_held = false;
                                        }
                                        let sustain_fx = if matches!(note.kind, PlayNoteKind::AirSlide { .. }) {
                                            HitEffectKind::AirSlideTick
                                        } else {
                                            HitEffectKind::AirHoldTick
                                        };
                                        self.record_tick_judge(
                                            tick.lane + tick.width * 0.5,
                                            tick.width,
                                            tick.height,
                                            true,
                                            false,
                                            j,
                                            TimingDetail::Exact,
                                            sustain_fx,
                                            settings,
                                            sounds,
                                        );
                                    }
                                }
                                LongTickKind::AirAction | LongTickKind::AirActionEnd => {
                                    let fx = if tick.kind == LongTickKind::AirActionEnd {
                                        HitEffectKind::AirActionEnd
                                    } else {
                                        HitEffectKind::AirAction
                                    };
                                    if td < windows.air_action.late_atk {
                                        self.states[idx].mark_tick_judged(ti, total_ticks);
                                        self.record_tick_judge(
                                            tick.lane + tick.width * 0.5,
                                            tick.width,
                                            tick.height,
                                            true,
                                            false,
                                            Judgment::Miss,
                                            TimingDetail::Late,
                                            fx,
                                            settings,
                                            sounds,
                                        );
                                    } else if !air_action_consumed
                                        && self.states[idx].long_state != 3
                                        && air_edge
                                        && td <= windows.air_action.fast_atk
                                    {
                                        air_action_consumed = true;
                                        self.states[idx].mark_tick_judged(ti, total_ticks);
                                        let (j, detail) = evaluate_tier(td, &windows.air_action);
                                        self.record_tick_judge(
                                            tick.lane + tick.width * 0.5,
                                            tick.width,
                                            tick.height,
                                            true,
                                            false,
                                            j,
                                            detail,
                                            fx,
                                            settings,
                                            sounds,
                                        );
                                        if j <= Judgment::Justice {
                                            sounds.push(SoundEvent::AirAction);
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        if judge_time - air_offset > note.end_time + windows.air_action.fast_atk
                            && self.states[idx].next_tick >= note.ticks.len()
                        {
                            self.states[idx].long_state = 5;
                        }
                    }
                }
                _ => {}
            }
        }

        // Pass 2: HOLD & SLIDE heads & sustains (processed before ExTAP/TAP/FLICK; head does not consume `rising`).
        for idx in lo..hi {
            let note = &chart.notes[idx];
            if !matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) {
                continue;
            }
            let is_slide = note.kind == PlayNoteKind::Slide;
            let delta = note.time - judge_time;

            if self.states[idx].judgment.is_none() {
                let fx = if note.ex_head { HitEffectKind::ExTap(note.ex_dir) } else { HitEffectKind::Tap };
                if delta < windows.tap.late_atk {
                    self.states[idx].judgment = Some(Judgment::Miss);
                    self.states[idx].long_state = 3;
                    self.record_judge(note, Judgment::Miss, TimingDetail::Late, false, fx, settings, sounds);
                    sounds.push(SoundEvent::Miss);
                } else if delta <= windows.tap.fast_atk && any_rising_in_span(&rising, note.lane, note.width) {
                    let (j, detail) = if note.ex_head {
                        (Judgment::JusticeCritical, TimingDetail::Exact)
                    } else {
                        evaluate_tier(delta, &windows.tap)
                    };
                    self.states[idx].judgment = Some(j);
                    self.states[idx].long_state = 1;
                    self.states[idx].ever_held = true;
                    self.states[idx].re_held = true;
                    self.record_judge(note, j, detail, false, fx, settings, sounds);
                    self.emit_ground_hit_se(j, note.ex_head, sounds);
                    self.set_lane_glow(note.lane, note.width, glow_for_judge(j));
                }
            }

            if self.states[idx].long_state > 0 && self.states[idx].long_state < 5 {
                let (cur_lane, cur_width, _) = CompiledChart::sample_long_at(&note.path, judge_time)
                    .unwrap_or((f64::from(note.lane), f64::from(note.width), 0.0));
                let eff_width = if is_slide {
                    let w_idx = (cur_width.round() as usize).clamp(1, 16) - 1;
                    windows.slide.widths[w_idx]
                } else {
                    cur_width
                };
                let center = cur_lane + cur_width * 0.5;
                let span_left = (center - eff_width * 0.5).floor().max(0.0) as i32;
                let span_right = (center + eff_width * 0.5).ceil().min(16.0) as i32;
                let span_w = (span_right - span_left).max(1);

                let held = any_held_in_span(input, span_left, span_w);
                let pressed = any_rising_in_span(&rising, span_left, span_w);
                let st = &mut self.states[idx];
                if st.long_state == 3 || st.long_state == 2 {
                    st.long_state = if pressed { 1 } else { 3 };
                } else {
                    st.long_state = if held { 1 } else { 2 };
                }
                if st.long_state == 1 {
                    st.ever_held = true;
                    st.re_held = true;
                } else {
                    st.drop_timer += dt;
                }

                while self.states[idx].next_tick < note.ticks.len() {
                    let ti = self.states[idx].next_tick;
                    let tick = note.ticks[ti];
                    if tick.time - judge_time + windows.long.offset_judge <= 0.0 {
                        self.states[idx].next_tick = ti + 1;
                        let st = &mut self.states[idx];
                        if tick.kind == LongTickKind::GroundTail {
                            st.drop_timer = (st.drop_timer - windows.long.offset_se).max(0.0);
                        }
                        let j = if !st.ever_held || st.drop_timer > windows.long.limit_atk {
                            Judgment::Miss
                        } else if st.drop_timer <= windows.long.limit_jcr {
                            Judgment::JusticeCritical
                        } else if st.drop_timer <= windows.long.limit_jst {
                            Judgment::Justice
                        } else {
                            Judgment::Attack
                        };
                        if st.re_held {
                            st.drop_timer = 0.0;
                            st.re_held = false;
                        }
                        self.record_tick_judge(
                            tick.lane + tick.width * 0.5,
                            tick.width,
                            0,
                            false,
                            is_slide,
                            j,
                            TimingDetail::Exact,
                            HitEffectKind::HoldSlideTick,
                            settings,
                            sounds,
                        );
                        if matches!(tick.kind, LongTickKind::SlideRelay | LongTickKind::GroundTail) && j <= Judgment::Justice {
                            sounds.push(if is_slide { SoundEvent::SlideStep } else { SoundEvent::HoldStep });
                            self.set_lane_glow(tick.lane.round() as i32, tick.width.round() as i32, glow_for_judge(j));
                        }
                        if ti + 1 >= note.ticks.len() {
                            self.states[idx].long_state = 5;
                        }
                    } else {
                        break;
                    }
                }
            }
        }

        // Pass 3: ExTAPs processed narrower-first (`width = 1..=16`, line 8853).
        let mut extaps = std::mem::take(&mut self.extap_scratch);
        extaps.clear();
        for idx in lo..hi {
            let note = &chart.notes[idx];
            if matches!(note.kind, PlayNoteKind::ExTap(_)) && self.states[idx].judgment.is_none() {
                extaps.push((note.width, idx));
            }
        }
        extaps.sort_unstable();
        for &(_, idx) in &extaps {
            let note = &chart.notes[idx];
            let PlayNoteKind::ExTap(dir) = note.kind else {
                continue;
            };
            let delta = note.time - judge_time;
            if delta < windows.tap.late_atk {
                self.states[idx].judgment = Some(Judgment::Miss);
                self.record_judge(
                    note,
                    Judgment::Miss,
                    TimingDetail::Late,
                    false,
                    HitEffectKind::ExTap(dir),
                    settings,
                    sounds,
                );
                sounds.push(SoundEvent::Miss);
            } else if delta <= windows.tap.fast_atk && any_rising_in_span(&rising, note.lane, note.width) {
                consume_rising_in_span(&mut rising, note.lane, note.width);
                self.states[idx].judgment = Some(Judgment::JusticeCritical);
                self.record_judge(
                    note,
                    Judgment::JusticeCritical,
                    TimingDetail::Exact,
                    false,
                    HitEffectKind::ExTap(dir),
                    settings,
                    sounds,
                );
                sounds.push(SoundEvent::Tap);
                sounds.push(SoundEvent::ExTap);
                self.set_lane_glow(note.lane, note.width, LaneGlowKind::JusticeCritical);
            }
        }
        self.extap_scratch = extaps;

        // Pass 4: TAP, FLICK, DAMAGE (lines 8865–8913).
        for idx in lo..hi {
            let note = &chart.notes[idx];
            if self.states[idx].judgment.is_some() {
                continue;
            }
            let delta = note.time - judge_time;
            match note.kind {
                PlayNoteKind::Tap => {
                    if delta < windows.tap.late_atk {
                        self.states[idx].judgment = Some(Judgment::Miss);
                        self.record_judge(
                            note,
                            Judgment::Miss,
                            TimingDetail::Late,
                            false,
                            HitEffectKind::Tap,
                            settings,
                            sounds,
                        );
                        sounds.push(SoundEvent::Miss);
                    } else if delta <= windows.tap.fast_atk && any_rising_in_span(&rising, note.lane, note.width) {
                        consume_rising_in_span(&mut rising, note.lane, note.width);
                        let (j, detail) = evaluate_tier(delta, &windows.tap);
                        self.states[idx].judgment = Some(j);
                        self.record_judge(note, j, detail, false, HitEffectKind::Tap, settings, sounds);
                        self.emit_ground_hit_se(j, false, sounds);
                        self.set_lane_glow(note.lane, note.width, glow_for_judge(j));
                    }
                }
                PlayNoteKind::Flick(dir) => {
                    let fw = &windows.flick;
                    let mut fx = flick_effect_kind(dir, note.lane, note.width);
                    // Stage 1: initial tap.
                    if !self.states[idx].flick_tapped {
                        if delta < fw.tap_late {
                            self.states[idx].judgment = Some(Judgment::Miss);
                            self.record_judge(note, Judgment::Miss, TimingDetail::Late, false, fx, settings, sounds);
                            sounds.push(SoundEvent::Miss);
                            continue;
                        } else if delta <= fw.tap_fast && any_rising_in_span(&rising, note.lane, note.width) {
                            consume_rising_in_span(&mut rising, note.lane, note.width);
                            self.states[idx].flick_tapped = true;
                            sounds.push(SoundEvent::Tap);
                        }
                    }
                    // Stage 2: slash travel or edge-release fallback.
                    if self.states[idx].flick_tapped {
                        let w_idx = (note.width as usize).clamp(1, 16) - 1;
                        let wide = fw.widths[w_idx];
                        let center = f64::from(note.lane) + f64::from(note.width) * 0.5;
                        let lo = ((center - wide * 0.5) * 2.0).floor().max(0.0) as usize;
                        let hi = ((center + wide * 0.5) * 2.0).ceil().min(32.0) as usize;
                        let mut sum = 0.0;
                        let mut count = 0usize;
                        for s in lo..hi {
                            if input.held(s) {
                                sum += (s as f64) * 0.5;
                                count += 1;
                            }
                        }
                        let mut slashed = false;
                        if count > 0 {
                            let centroid = sum / (count as f64);
                            let origin = *self.states[idx].flick_origin.get_or_insert(centroid);
                            if let Some(prev) = self.states[idx].flick_last_pos
                                && (centroid - prev).abs() > 1e-6
                            {
                                self.states[idx].flick_travel += (centroid - prev).abs();
                                if self.states[idx].flick_travel >= fw.slashes[w_idx] {
                                    slashed = true;
                                    // UMIGURI picks the burst direction from the swipe (`GI = B < Aw`).
                                    fx = if centroid < origin {
                                        HitEffectKind::FlickLeft
                                    } else {
                                        HitEffectKind::FlickRight
                                    };
                                }
                            }
                            self.states[idx].flick_last_pos = Some(centroid);
                        } else {
                            // Edge release fallback (`line 8901`).
                            let left_edge = note.lane == 0 && (input.falling(0) || input.falling(1));
                            let right_edge = note.lane + note.width == 16 && (input.falling(30) || input.falling(31));
                            if left_edge || right_edge {
                                slashed = true;
                                fx = HitEffectKind::FlickRight;
                            }
                        }

                        if slashed && delta <= fw.fast_jst {
                            let (j, detail) = if delta > fw.fast_jcr {
                                (Judgment::Justice, TimingDetail::Fast)
                            } else if delta > fw.fast_hjc {
                                (Judgment::JusticeCritical, TimingDetail::Fast)
                            } else if delta >= fw.late_hjc {
                                (Judgment::JusticeCritical, TimingDetail::Exact)
                            } else if delta >= fw.late_jcr {
                                (Judgment::JusticeCritical, TimingDetail::Late)
                            } else {
                                (Judgment::Justice, TimingDetail::Late)
                            };
                            self.states[idx].judgment = Some(j);
                            self.record_judge(note, j, detail, false, fx, settings, sounds);
                            if j <= Judgment::Justice {
                                sounds.push(SoundEvent::Flick);
                            }
                            self.set_lane_glow(note.lane, note.width, glow_for_judge(j));
                        } else if delta < fw.late_jst {
                            // Tapped but not slashed -> LATE ATTACK (no late MISS once tapped!).
                            self.states[idx].judgment = Some(Judgment::Attack);
                            self.record_judge(note, Judgment::Attack, TimingDetail::Late, false, fx, settings, sounds);
                            sounds.push(SoundEvent::Attack);
                            self.set_lane_glow(note.lane, note.width, LaneGlowKind::Attack);
                        }
                    }
                }
                PlayNoteKind::Damage => {
                    if delta < windows.damage.ok {
                        self.states[idx].judgment = Some(Judgment::JusticeCritical);
                        self.record_judge(
                            note,
                            Judgment::JusticeCritical,
                            TimingDetail::Exact,
                            false,
                            HitEffectKind::Tap,
                            settings,
                            sounds,
                        );
                        sounds.push(SoundEvent::Tap);
                    } else if delta <= windows.damage.bad && any_held_in_span(input, note.lane, note.width) {
                        self.states[idx].judgment = Some(Judgment::Miss);
                        self.record_judge(
                            note,
                            Judgment::Miss,
                            TimingDetail::Exact,
                            false,
                            HitEffectKind::Damage,
                            settings,
                            sounds,
                        );
                        sounds.push(SoundEvent::Damage);
                    }
                }
                _ => {}
            }
        }
        self.advance_judge_floor(chart);
    }

    fn emit_ground_hit_se(&self, j: Judgment, is_ex: bool, sounds: &mut Vec<SoundEvent>) {
        let _ = self;
        match j {
            Judgment::JusticeCritical | Judgment::Justice => {
                sounds.push(SoundEvent::Tap);
                if is_ex {
                    sounds.push(SoundEvent::ExTap);
                }
            }
            Judgment::Attack => sounds.push(SoundEvent::Attack),
            Judgment::Miss => sounds.push(SoundEvent::Miss),
        }
    }

    fn set_lane_glow(&mut self, lane: i32, width: i32, kind: LaneGlowKind) {
        let start = lane.clamp(0, 16) as usize;
        let end = (lane + width).clamp(0, 16) as usize;
        if start < end {
            for slot in &mut self.lane_glows[start..end] {
                slot.kind = kind;
                slot.age = 0.0;
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "forwards note geometry, judgment, and hit effect kind")]
    fn record_judge(
        &mut self,
        note: &CompiledNote,
        j: Judgment,
        detail: TimingDetail,
        is_air: bool,
        fx: HitEffectKind,
        settings: &UmiguriSettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let center = f64::from(note.lane) + f64::from(note.width) * 0.5;
        let chains_air_long = matches!(note.kind, PlayNoteKind::Air { chains_air_long: true, .. });
        let note_cat = match note.kind {
            PlayNoteKind::Tap | PlayNoteKind::ExTap(_) | PlayNoteKind::Damage => 0,
            PlayNoteKind::Hold => 1,
            PlayNoteKind::Slide => 2,
            PlayNoteKind::Air { .. }
            | PlayNoteKind::AirHold { .. }
            | PlayNoteKind::AirSlide { .. }
            | PlayNoteKind::AirCrush { .. } => 3,
            PlayNoteKind::Flick(_) => 4,
        };
        let hit = TickHit { lane_center: center, width: f64::from(note.width), height: note.height, is_air, note_cat };
        self.record_hit(hit, j, detail, fx, chains_air_long, settings, sounds);
    }

    #[expect(clippy::too_many_arguments, reason = "records judgment counters, popup, flash, and alert SE")]
    fn record_tick_judge(
        &mut self,
        lane_center: f64,
        width: f64,
        height: i32,
        is_air: bool,
        is_slide: bool,
        j: Judgment,
        detail: TimingDetail,
        fx: HitEffectKind,
        settings: &UmiguriSettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let note_cat = if is_air {
            3
        } else if is_slide {
            2
        } else {
            1
        };
        let hit = TickHit { lane_center, width, height, is_air, note_cat };
        self.record_hit(hit, j, detail, fx, false, settings, sounds);
    }

    #[expect(clippy::too_many_arguments, reason = "records judgment counters, popup, flash, and alert SE")]
    fn record_hit(
        &mut self,
        hit: TickHit,
        j: Judgment,
        detail: TimingDetail,
        fx: HitEffectKind,
        chains_air_long: bool,
        settings: &UmiguriSettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let TickHit { lane_center, width, height, is_air, note_cat } = hit;
        self.summary.judged += 1;
        match j {
            Judgment::JusticeCritical => {
                self.summary.justice_critical += 1;
                self.summary.combo += 1;
                self.summary.combo_pop_age = 0.0;
                self.last_hit_age = 0.0;
            }
            Judgment::Justice => {
                self.summary.justice += 1;
                self.summary.combo += 1;
                self.summary.combo_pop_age = 0.0;
                self.last_hit_age = 0.0;
            }
            Judgment::Attack => {
                self.summary.attack += 1;
                self.summary.combo += 1;
                self.summary.combo_pop_age = 0.0;
                self.last_hit_age = 0.0;
            }
            Judgment::Miss => {
                self.summary.miss += 1;
                self.summary.combo = 0;
                self.last_miss_age = 0.0;
            }
        }
        self.summary.max_combo = self.summary.max_combo.max(self.summary.combo);
        match detail {
            TimingDetail::Fast => {
                self.summary.fast += 1;
                match j {
                    Judgment::JusticeCritical => self.summary.fast_jc += 1,
                    Judgment::Justice => self.summary.fast_j += 1,
                    Judgment::Attack => self.summary.fast_a += 1,
                    Judgment::Miss => {}
                }
            }
            TimingDetail::Late => {
                self.summary.late += 1;
                match j {
                    Judgment::JusticeCritical => self.summary.late_jc += 1,
                    Judgment::Justice => self.summary.late_j += 1,
                    Judgment::Attack => self.summary.late_a += 1,
                    Judgment::Miss => {}
                }
            }
            TimingDetail::Exact => {}
        }
        let judge_col = match j {
            Judgment::JusticeCritical => 0,
            Judgment::Justice => 1,
            Judgment::Attack => 2,
            Judgment::Miss => 3,
        };
        self.summary.by_note_type[(note_cat as usize).min(4)][judge_col] += 1;
        self.summary.recompute();

        if self.chunithm_gauge_active && self.summary.total_notes > 0 {
            self.apply_chunithm_hit_gauge_and_skill(j, sounds);
        }

        // `jTimingSeCond` alert SE (`line 8981`).
        let alert = match settings.judge_se_cond {
            JudgeSeCond::Off => false,
            JudgeSeCond::BelowMiss => j >= Judgment::Miss,
            JudgeSeCond::BelowAttack => j >= Judgment::Attack,
            JudgeSeCond::BelowJustice => j >= Judgment::Justice,
        };
        if alert {
            sounds.push(SoundEvent::JudgeAlert);
        }

        // Judgment popup visibility per `judgeAns{Jc,J,A}Details`.
        let rule = match j {
            Judgment::JusticeCritical => settings.judge_jc_details,
            Judgment::Justice => settings.judge_j_details,
            Judgment::Attack => settings.judge_a_details,
            Judgment::Miss => JudgeDetail::Standard,
        };
        let (show_judge, show_fast_late) = match rule {
            JudgeDetail::Standard => (true, false),
            JudgeDetail::AllDetails => (true, detail != TimingDetail::Exact),
            JudgeDetail::FastLateOnly => (false, detail != TimingDetail::Exact),
            JudgeDetail::Off => (false, false),
        };
        if show_judge || show_fast_late {
            // Popup style per UMIGURI's `K(kind, fl, isAir, behind, x, height)` call sites: AIR-HOLD
            // sustain ticks and AIR-CRUSH use the ground popup pushed behind; only AIR-CRUSH keeps its
            // height; AIR-ACTIONs and AIR notes chaining into an air long use the air popup.
            let (popup_air, behind, popup_height) = match fx {
                HitEffectKind::AirHoldTick | HitEffectKind::AirSlideTick => (false, true, 0),
                HitEffectKind::AirCrush => (false, true, height),
                HitEffectKind::AirAction | HitEffectKind::AirActionEnd => (true, true, 0),
                HitEffectKind::AirUp | HitEffectKind::AirDown => (true, chains_air_long, 0),
                _ => (false, false, 0),
            };
            self.popups.push(PopupEvent {
                lane_center,
                is_air: popup_air,
                height: popup_height,
                judgment: j,
                detail,
                show_judge,
                show_fast_late,
                behind,
                air_action: matches!(fx, HitEffectKind::AirAction | HitEffectKind::AirActionEnd),
                effect_kind: fx,
                age: 0.0,
            });
            // Chusan `EffectManager@projView` (`0x19543e8`) caps the `Text` `EffList` pool at 24
            // entries and evicts the oldest active popup (`EffList::slot9 @ 0xb44820`).
            if self.popups.len() > 24 {
                self.popups.remove(0);
            }
        }

        // Hit burst flash for non-miss hits (plus DAMAGE shock burst on hit).
        // UMIGURI shows no FLICK burst for ATTACK (`o < _e`).
        let flick_attack = j == Judgment::Attack && matches!(fx, HitEffectKind::FlickLeft | HitEffectKind::FlickRight);
        if (j != Judgment::Miss && !flick_attack) || fx == HitEffectKind::Damage {
            let color = match j {
                Judgment::JusticeCritical => 0xFF_D740,
                Judgment::Justice => 0xFF_8C1A,
                Judgment::Attack => 0x28_D440,
                Judgment::Miss => 0xFF_3880,
            };
            self.flashes.push(HitFlash { lane_center, width, height, color, judgment: j, is_air, kind: fx, age: 0.0 });
            if self.flashes.len() > 64 {
                self.flashes.remove(0);
            }
        }
    }

    /// Applies authentic CHUNITHM per-note gauge gain/loss plus equipped `Skill.xml`
    /// `gaugeAssist` and `deathPenalty` rules (including Track Fail when remaining limit hits 0).
    fn apply_chunithm_hit_gauge_and_skill(&mut self, j: Judgment, sounds: &mut Vec<SoundEvent>) {
        // Retail CHUNITHM base gauge gain across an all-JC song is ~120,000 pts (~7 blocks without skill);
        // MISS subtracts proportional gauge points (clamped >= 0).
        let per_note = 120_000.0 / self.summary.total_notes.max(1) as f64;
        let base_delta = match j {
            Judgment::JusticeCritical => per_note,
            Judgment::Justice => per_note * 0.9,
            Judgment::Attack => per_note * 0.45,
            Judgment::Miss => -per_note * 2.2,
        };

        let tier = j as u8;
        let mut skill_delta = 0.0_f64;
        let mut triggered_milestone = false;
        let mut hit_death_penalty = false;

        if let Some(rules) = &self.skill_rules {
            for ga in &rules.gauge_assists {
                if ga.scene != 0 {
                    continue;
                }
                // Combo milestone trigger (e.g. `skill104001` Combo Extend: every 100 combo -> +3500).
                if ga.combo_num > 0 {
                    if self.summary.combo > 0 && (self.summary.combo as u32).is_multiple_of(ga.combo_num) {
                        skill_delta += ga.value_add_gauge;
                        triggered_milestone = true;
                    }
                    continue;
                }
                let tier_matches = match ga.judge_range {
                    1 => ga.judge_tier == 0 || tier <= ga.judge_tier, // at-or-above (JC=1..Miss=4)
                    3 => ga.judge_tier == 0 || tier >= ga.judge_tier, // at-or-below (e.g. Justice or worse)
                    _ => true,
                };
                if !tier_matches {
                    continue;
                }
                if ga.rate_add_percent > 0.0 && base_delta > 0.0 {
                    // `rateAddGauge = 175.0%` means total gain is `1.75x`, so skill adds `+0.75x`.
                    skill_delta += base_delta * ((ga.rate_add_percent / 100.0) - 1.0);
                }
                if ga.value_add_gauge.abs() > 0.0 {
                    skill_delta += ga.value_add_gauge;
                }
            }

            if let Some(dp) = rules.death_penalty
                && tier >= dp.min_bad_tier
                && let Some(rem) = &mut self.skill_remaining_limit
            {
                *rem = rem.saturating_sub(1);
                if *rem == 0 {
                    hit_death_penalty = true;
                }
            }
        }

        self.gauge_points = (self.gauge_points + base_delta + skill_delta).max(0.0);
        self.skill_bonus_gauge_points += skill_delta;

        if triggered_milestone {
            self.skill_mid_cutin_age = Some(0.0);
            sounds.push(SoundEvent::SkillIn);
        }
        if hit_death_penalty && !self.track_failed {
            self.track_failed = true;
            self.gauge_points = 0.0;
            self.display_gauge = 0.0;
            sounds.push(SoundEvent::ResultFailed);
        }
    }

    /// Applies `scene == 3` end-of-song `Skill.xml` bonuses (e.g. Campaign rank S/SS/SSS bonus,
    /// Limit Break 1,010,000 bonus).
    fn apply_skill_end_bonuses(&mut self) {
        if !self.chunithm_gauge_active || self.track_failed {
            return;
        }
        let Some(rules) = &self.skill_rules else { return };
        let mut end_bonus = 0.0_f64;
        for ga in &rules.gauge_assists {
            if ga.scene != 3 {
                continue;
            }
            let cond_ok = match ga.score_condition {
                Some((target, true)) => self.summary.score == target,
                Some((target, false)) => self.summary.score >= target,
                None => true,
            };
            if cond_ok {
                end_bonus += ga.value_add_gauge;
            }
        }
        if end_bonus.abs() > 0.0 {
            self.gauge_points = (self.gauge_points + end_bonus).max(0.0);
            self.skill_bonus_gauge_points += end_bonus;
        }
    }
}

/// Where a judged note or long-note tick sits on the field.
#[derive(Debug, Clone, Copy)]
struct TickHit {
    lane_center: f64,
    width: f64,
    height: i32,
    is_air: bool,
    note_cat: u8,
}

/// Burst direction for an autoplayed FLICK. Explicit directions win; otherwise UMIGURI's auto rule
/// sends 4-wide flicks in lanes `0..4`/`8..12` and anything centred left of the middle to the left.
fn flick_effect_kind(dir: Direction, lane: i32, width: i32) -> HitEffectKind {
    let left = match dir {
        Direction::Left | Direction::UpLeft | Direction::DownLeft => true,
        Direction::Right | Direction::UpRight | Direction::DownRight => false,
        _ if width == 4 => lane < 4 || (8..12).contains(&lane),
        _ => f64::from(lane) + f64::from(width) * 0.5 < 8.0,
    };
    if left {
        HitEffectKind::FlickLeft
    } else {
        HitEffectKind::FlickRight
    }
}

/// Evaluates `delta = note.time - judge_time` against UMIGURI's `TierWindow`.
#[must_use]
pub fn evaluate_tier(delta: f64, w: &TierWindow) -> (Judgment, TimingDetail) {
    if delta > w.fast_jst {
        (Judgment::Attack, TimingDetail::Fast)
    } else if delta > w.fast_jcr {
        (Judgment::Justice, TimingDetail::Fast)
    } else if delta > w.fast_hjc {
        (Judgment::JusticeCritical, TimingDetail::Fast)
    } else if delta >= w.late_hjc {
        (Judgment::JusticeCritical, TimingDetail::Exact)
    } else if delta >= w.late_jcr {
        (Judgment::JusticeCritical, TimingDetail::Late)
    } else if delta >= w.late_jst {
        (Judgment::Justice, TimingDetail::Late)
    } else if delta >= w.late_atk {
        (Judgment::Attack, TimingDetail::Late)
    } else {
        (Judgment::Miss, TimingDetail::Late)
    }
}

fn glow_for_judge(j: Judgment) -> LaneGlowKind {
    match j {
        Judgment::JusticeCritical => LaneGlowKind::JusticeCritical,
        Judgment::Justice => LaneGlowKind::Justice,
        Judgment::Attack => LaneGlowKind::Attack,
        Judgment::Miss => LaneGlowKind::None,
    }
}

fn any_rising_in_span(rising: &[bool; 32], lane: i32, width: i32) -> bool {
    let start = (lane.clamp(0, 16) * 2) as usize;
    let end = ((lane + width).clamp(0, 16) * 2) as usize;
    start < end && rising[start..end].iter().any(|&b| b)
}

fn consume_rising_in_span(rising: &mut [bool; 32], lane: i32, width: i32) {
    let start = (lane.clamp(0, 16) * 2) as usize;
    let end = ((lane + width).clamp(0, 16) * 2) as usize;
    if start < end {
        for slot in &mut rising[start..end] {
            *slot = false;
        }
    }
}

fn any_held_in_span(input: &InputState, lane: i32, width: i32) -> bool {
    let start = lane.clamp(0, 16) as usize;
    let end = (lane + width).clamp(0, 16) as usize;
    (start..end).any(|l| input.lane_held(l))
}

#[cfg(test)]
mod tests {
    use margrete_model::{Chart, LongAttr, Note, NoteKind, Tick};

    use super::*;

    #[test]
    fn score_formula_and_ranks_match_umiguri() {
        let mut s = ScoreSummary { total_notes: 100, judged: 100, justice_critical: 100, ..ScoreSummary::default() };
        s.recompute();
        assert_eq!(s.score, 1_010_000);
        assert_eq!(s.rank(), Rank::SSSPlus);
        assert!(s.is_all_justice());

        s.justice_critical = 0;
        s.justice = 100;
        s.recompute();
        assert_eq!(s.score, 1_000_000);
        assert_eq!(s.rank(), Rank::SS);

        s.justice = 0;
        s.attack = 100;
        s.recompute();
        assert_eq!(s.score, 500_000);
        assert_eq!(s.rank(), Rank::C);
        assert!(s.is_full_combo());
        assert!(!s.is_all_justice());
    }

    #[test]
    fn manual_tap_and_extap_judgments_follow_exact_windows() {
        let tap = Note::new(NoteKind::Tap, LongAttr::None, Tick(960), 0, 4); // 1.0s at 120 BPM
        let extap = Note::new(NoteKind::ExTap, LongAttr::None, Tick(1920), 4, 4); // 2.0s at 120 BPM
        let chart = Chart { notes: vec![tap, extap], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let mut settings = UmiguriSettings { auto_play: false, ..UmiguriSettings::default() };
        settings.jdg_timing_a = -100; // cancel fixed -1/60s offset so judge_time == time_secs

        // Press lane 0 at 0.95s (+50ms early = 3.0 frames -> JUSTICE FAST on tapHard).
        let mut input = InputState::default();
        input.set_sensor(0, true);
        input.step_frame();
        let sounds = engine.update(&compiled, 0.95, 1.0 / 60.0, &input, &settings, true);
        assert_eq!(engine.summary.justice, 1);
        assert_eq!(engine.summary.fast, 1);
        assert!(sounds.contains(&SoundEvent::Tap));

        // Press lane 4 at 1.925s (+75ms early = 4.5 frames -> ExTAP is ALWAYS JC!).
        input.clear();
        input.set_sensor(8, true);
        input.step_frame();
        let sounds = engine.update(&compiled, 1.925, 1.0 / 60.0, &input, &settings, true);
        assert_eq!(engine.summary.justice_critical, 1);
        assert!(sounds.contains(&SoundEvent::ExTap));
    }

    #[test]
    fn autoplay_scores_1_010_000_all_justice() {
        let tap = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 0, 4);
        let mut hold = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(960), 4, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(1920), 4, 4));
        let chart = Chart { notes: vec![tap, hold], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings { auto_play: true, ..UmiguriSettings::default() };
        let input = InputState::default();

        for step in 0..180 {
            let t = f64::from(step) / 60.0;
            let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
        }
        assert_eq!(engine.summary.judged, compiled.total_notes);
        assert_eq!(engine.summary.score, 1_010_000);
        assert!(engine.summary.is_all_justice());
    }

    #[test]
    fn autoplay_tracks_air_slide_height_and_completes_end_no_action() {
        let mut air_slide = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(480), 2, 4);
        air_slide.height = 80;
        let mut end = Note::new(NoteKind::AirSlide, LongAttr::EndNoAction, Tick(1440), 10, 4);
        end.height = 120;
        air_slide.children.push(end);

        let chart = Chart { notes: vec![air_slide], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings { auto_play: true, ..UmiguriSettings::default() };
        let input = InputState::default();

        let mut saw_active_air = false;
        for step in 0..180 {
            let t = f64::from(step) / 60.0;
            let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
            if engine.air_hold_active && engine.air_hand_y.is_some() {
                saw_active_air = true;
            }
        }
        assert!(saw_active_air, "expected active air_hand_y while holding AirSlide");
        assert_eq!(engine.states[0].long_state, 5, "EndNoAction AirSlide must finish at end_time");
    }

    #[test]
    fn seek_populates_summary_and_air_hold_continuity() {
        let tap = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 0, 4); // 0.5s
        let mut hold = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(960), 4, 4); // 1.0s..2.0s
        hold.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(1920), 4, 4));
        let mut air_hold = Note::new(NoteKind::AirHold, LongAttr::Begin, Tick(960), 8, 4); // 1.0s..2.0s
        air_hold.height = 80;
        let mut air_end = Note::new(NoteKind::AirHold, LongAttr::End, Tick(1920), 8, 4);
        air_end.height = 80;
        air_hold.children.push(air_end);

        let chart = Chart { notes: vec![tap, hold, air_hold], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);

        // Seek mid-song (1.5s, inside both ground Hold and AirHold, after Tap).
        engine.seek(&compiled, 1.5);
        assert!(engine.summary.judged >= 2, "prior tap + hold head/ticks should be counted");
        assert_eq!(engine.summary.justice_critical, engine.summary.judged);
        assert_eq!(engine.summary.combo, engine.summary.judged);
        assert!(engine.summary.score > 0, "mid-song seek should compute non-zero score");
        assert_eq!(engine.display_score_u32(), engine.summary.score);
        assert!(engine.air_hold_active, "mid-AirHold seek must activate air_hold_active immediately");
        assert!(engine.air_hand_y.is_some(), "mid-AirHold seek must compute air_hand_y");
        assert!((engine.air_line_alpha - 1.0).abs() < 1e-4);
        assert_ne!(engine.active_ground_long_lanes & (0b1111 << 4), 0, "lanes 4..8 should be marked active for glow suppression");
    }

    #[test]
    fn slide_control_vertices_emit_no_hit_or_guide_sounds() {
        let mut slide = Note::new(NoteKind::Slide, LongAttr::Begin, Tick(480), 2, 4); // 0.5s
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::Control, Tick(720), 4, 4)); // 0.75s (SLC)
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::Control, Tick(960), 6, 4)); // 1.0s (SLC)
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::End, Tick(1440), 8, 4)); // 1.5s (SLD tail)

        let chart = Chart { notes: vec![slide], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings { auto_play: true, ..UmiguriSettings::default() };
        let input = InputState::default();

        let mut tap_times = Vec::new();
        let mut slide_step_times = Vec::new();
        let mut guide_times = Vec::new();
        for step in 0..120 {
            let t = f64::from(step) / 60.0;
            for ev in engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true) {
                match ev {
                    SoundEvent::Tap => tap_times.push(t),
                    SoundEvent::SlideStep => slide_step_times.push(t),
                    SoundEvent::Guide => guide_times.push(t),
                    _ => {}
                }
            }
        }
        assert_eq!(tap_times.len(), 1, "Tap sound must fire only once at slide head");
        assert!((tap_times[0] - 0.5).abs() < 0.03);
        assert_eq!(slide_step_times.len(), 1, "Control vertices must not fire SlideStep");
        assert!((slide_step_times[0] - 1.5).abs() < 0.03);
        assert_eq!(guide_times.len(), 2, "Guide must fire only at head and end, not Control vertices");
    }

    #[test]
    fn decorative_air_crush_emits_no_guide_or_hit_sfx_and_never_activates_air_line() {
        let mut decor = Note::new(NoteKind::AirCrush, LongAttr::Begin, Tick(480), 2, 4);
        decor.height = 16;
        decor.crush_interval = 0; // Decorative trace (`head_judged = false`).
        let mut end = Note::new(NoteKind::AirCrush, LongAttr::End, Tick(1440), 10, 4);
        end.height = 16;
        decor.children.push(end);

        let chart = Chart { notes: vec![decor], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        assert_eq!(compiled.total_notes, 0, "decorative AirCrush must add 0 combo");

        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings { auto_play: true, ..UmiguriSettings::default() };
        let input = InputState::default();

        for step in 0..120 {
            let t = f64::from(step) / 60.0;
            let events = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
            assert!(!events.contains(&SoundEvent::Guide), "decorative AirCrush must not emit Guide at t={t}");
            assert!(!events.contains(&SoundEvent::AirCrush), "decorative AirCrush must not emit AirCrush SFX at t={t}");
            assert!(!engine.air_hold_active, "decorative AirCrush must not activate air judge line at t={t}");
        }
    }

    #[test]
    fn judged_air_crush_emits_step_sfx_and_activates_air_line_and_dcm_spans_duration() {
        use margrete_model::{NoteSpeedChange, ObjectId};

        let mut crush = Note::new(NoteKind::AirCrush, LongAttr::Begin, Tick(480), 4, 4);
        crush.height = 16;
        crush.crush_interval = 240; // Steps at 480, 720, 960 (3 steps).
        let mut end = Note::new(NoteKind::AirCrush, LongAttr::End, Tick(960), 4, 4);
        end.height = 80;
        crush.children.push(end);

        // DCM range `[480, 960)` at `2.0x` should apply to both tick 480 and tick 720, resetting at 960.
        let mut chart = Chart { notes: vec![crush], ..Chart::default() };
        chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(480), speed: 2.0 });
        chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(960), speed: 1.0 });

        let compiled = CompiledChart::compile(&chart, false, true);
        assert_eq!(compiled.total_notes, 3, "head + 2 interval ticks = 3 judged steps");
        assert!((compiled.notes[0].path[0].note_speed - 2.0).abs() < 1e-6);
        assert!((compiled.notes[0].ticks[0].note_speed - 2.0).abs() < 1e-6, "mid-DCM tick must inherit 2.0x");
        assert!((compiled.notes[0].ticks[1].note_speed - 1.0).abs() < 1e-6, "post-DCM tick must reset to 1.0x");

        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings { auto_play: true, ..UmiguriSettings::default() };
        let input = InputState::default();

        let mut guide_count = 0usize;
        let mut crush_sfx = 0usize;
        let mut saw_air_line = false;
        for step in 0..100 {
            let t = f64::from(step) / 60.0;
            for ev in engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true) {
                match ev {
                    SoundEvent::Guide => guide_count += 1,
                    SoundEvent::AirCrush => crush_sfx += 1,
                    _ => {}
                }
            }
            if engine.air_hold_active {
                saw_air_line = true;
            }
        }
        assert_eq!(guide_count, 3, "each judged AirCrush step emits one Guide click");
        assert_eq!(crush_sfx, 3, "each judged AirCrush step emits one AirCrush hit SFX");
        assert!(saw_air_line, "judged AirCrush must activate air judge line while active");
    }

    #[test]
    fn oob_notes_do_not_glow_edge_lanes_or_trigger_edge_sensors() {
        let left_oob = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), -16, 4);
        let right_oob = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 28, 4);
        let mut oob_hold = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(480), -8, 4);
        oob_hold.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(1440), -8, 4));
        let mut chart = Chart { notes: vec![left_oob, right_oob, oob_hold], ..Chart::default() };
        chart.meta.extended_field = true;
        let compiled = CompiledChart::compile(&chart, false, true);

        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings { auto_play: true, ..UmiguriSettings::default() };
        let input = InputState::default();
        let _ = engine.update(&compiled, 0.55, 1.0 / 60.0, &input, &settings, true);
        assert_eq!(engine.active_ground_long_lanes, 0, "OOB Hold must not mark lane 0 active");
        assert_eq!(engine.lane_glows[0].kind, LaneGlowKind::None, "left OOB Tap must not glow lane 0");
        assert_eq!(engine.lane_glows[15].kind, LaneGlowKind::None, "right OOB Tap must not glow lane 15");

        let mut rising = [false; 32];
        rising[0] = true;
        rising[31] = true;
        assert!(!any_rising_in_span(&rising, -16, 4));
        assert!(!any_rising_in_span(&rising, 28, 4));
    }

    #[test]
    fn celebration_and_result_se_cues_fire_once_at_exact_thresholds_and_reset_on_seek() {
        let tap = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 4, 4); // 0.5s at 120 BPM
        let chart = Chart { notes: vec![tap], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings { auto_play: true, ..UmiguriSettings::default() };
        let input = InputState::default();

        let mut result_events: Vec<(f64, SoundEvent)> = Vec::new();
        for step in 0..720 {
            let t = f64::from(step) / 60.0;
            for ev in engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true) {
                match ev {
                    SoundEvent::VoiceFullCombo
                    | SoundEvent::VoiceAllJustice
                    | SoundEvent::VoiceNewRecord
                    | SoundEvent::VoiceRank(_)
                    | SoundEvent::ResultFullCombo
                    | SoundEvent::ResultPerfect
                    | SoundEvent::SystemTransition
                    | SoundEvent::ResultSuccess
                    | SoundEvent::ResultFailed
                    | SoundEvent::ResultBgmStart
                    | SoundEvent::ResultBgmStop
                    | SoundEvent::ResultScore
                    | SoundEvent::ResultRankS
                    | SoundEvent::ResultRankSPlus
                    | SoundEvent::ResultRankSS
                    | SoundEvent::ResultRankSSPlus
                    | SoundEvent::ResultRankSSS
                    | SoundEvent::ResultRankSSSPlus
                    | SoundEvent::ResultDetail => result_events.push((t, ev)),
                    _ => {}
                }
            }
        }

        let kinds: Vec<SoundEvent> = result_events.iter().map(|(_, e)| *e).collect();
        assert_eq!(
            kinds,
            vec![
                SoundEvent::VoiceAllJustice,
                SoundEvent::SystemTransition,
                SoundEvent::ResultSuccess,
                SoundEvent::ResultBgmStart,
                SoundEvent::ResultScore,
                SoundEvent::VoiceNewRecord,
                SoundEvent::ResultRankSSSPlus,
                SoundEvent::VoiceRank(Rank::SSSPlus),
                SoundEvent::ResultPerfect,
                SoundEvent::ResultDetail,
            ],
            "AJC autoplay must emit exact chusanApp.exe celebration voice, Result BGM, and Result cue sequence"
        );
        // Verify timestamps are strictly monotonic across Phase 1 -> Phase 2 -> Phase 3 steps.
        for w in result_events.windows(2) {
            assert!(w[1].0 >= w[0].0, "cue timestamps must be non-decreasing: {:?} vs {:?}", w[0], w[1]);
        }

        // Seeking back to 0.0 must reset `celebration_se_mask` so replaying triggers cues again.
        engine.seek(&compiled, 0.0);
        let mut saw_aj_voice_again = false;
        for step in 0..120 {
            let t = f64::from(step) / 60.0;
            if engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true).contains(&SoundEvent::VoiceAllJustice) {
                saw_aj_voice_again = true;
            }
        }
        assert!(saw_aj_voice_again, "seeking back to start must re-arm celebration voice cues");
    }
}
