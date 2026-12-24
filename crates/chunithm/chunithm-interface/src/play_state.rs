//! Live gameplay state the interface draws each frame.

use chunithm_avatar::EquippedAccessories;
use chunithm_avatar::motion::SongOutcome;
use lumina_graphics::raster::GpuTexture;

/// Blocks of the full gauge.
pub(crate) const MAXIMUM_GAUGE_BLOCKS: u8 = 12;

/// Live gameplay state fed into [`ChunithmSurfRideHud::render`] each frame.
#[derive(Debug)]
pub struct ChunithmHudState<'a> {
    /// Difficulty index (`0`=Basic, `1`=Advanced, `2`=Expert, `3`=Master, `4`=Ultima, `5`=World's End).
    pub difficulty: usize,
    pub level_text: &'a str,
    pub we_attribute: &'a str,
    /// Track number (`1..=99`).
    pub track_number: u32,
    /// Chart title and artist.
    pub title: &'a str,
    pub artist: &'a str,
    /// Scroll speed (`0.0` or `>= 100.0` triggers `SONIC`).
    pub scroll_speed: f32,
    pub is_sonic: bool,
    pub mirror: bool,
    /// Live gameplay counters.
    pub current_combo: u32,
    pub max_combo: u32,
    pub total_notes: u32,
    pub score: u32,
    pub justice_critical: u32,
    pub justice: u32,
    pub attack: u32,
    pub miss: u32,
    /// Gauge progress in gauge-blocks (`0.0..=12.0`; `>= clear_blocks` is CLEAR).
    /// Fractional part drives the live horizontal fill bar (`0.0..=1.0`).
    pub gauge_blocks: f32,
    /// Required blocks to achieve CLEAR (`Gauge.xml` `normGauge / 100`, typically 2, 3, or 4).
    pub gauge_clear_blocks: u8,
    /// Maximum reachable blocks (`Gauge.xml` `maxGauge / 100`, typically 9..=12).
    pub gauge_max_blocks: u8,
    /// True when a `deathPenalty` skill forced Track Fail before the end of the song.
    pub track_failed: bool,
    /// Net gauge points contributed by the equipped skill (positive or negative).
    pub skill_bonus_gauge_points: f32,
    /// Optional dynamic CHUNITHM database for rating/color/effect thresholds.
    pub database: Option<&'a chunithm_game_data::database::ChunithmDatabase>,
    /// Optional profile result delta (personal best, diff, new record, rating, overpower).
    pub result_delta: Option<chunithm_game_data::profile::PlayResultDelta>,
    /// Active result screen page (`0` = Score, `1` = Note-Type/Skill Detail, `2` = Map/Bonus `Result_02`).
    pub result_page: u8,
    /// Per-tier Fast/Late breakdown `[fast_a, fast_j, fast_jc, late_jc, late_j, late_a]`.
    pub fast_late_detail: [u32; 6],
    /// Per-note-category accuracy `[Tap, Hold, Slide, Air, Flick]` (`None` when 0 notes of that type).
    pub note_type_accuracy: [Option<f32>; 5],
    /// Per-note-category judgment counts `[Tap, Hold, Slide, Air, Flick] x [JC, J, Attack, Miss]`.
    pub note_type_counts: [[u32; 4]; 5],
    /// Equipped avatar accessories in category order.
    pub avatar_accessories: EquippedAccessories<'a>,
    /// Player profile display settings.
    pub player_name: &'a str,
    pub player_team: &'a str,
    pub player_level: u32,
    pub player_rating: f32,
    pub player_overpower: f32,
    pub player_overpower_percent: f32,
    /// Optional text trophy label (used when `trophy_texture` is `None`).
    pub trophy_text: &'a str,
    /// Trophy rarity tier (`0..=10`) for text trophies.
    pub trophy_rare_type: u32,
    /// Optional `DIS_skill` crop index inside `CHU_UI_SkillData_00.dds` (e.g. `0..=16`).
    pub skill_crop_index: Option<i32>,
    /// Equipped skill display name for the cut-in and result screen skill card.
    pub skill_name: &'a str,
    /// Raw CHUNITHM skill description (supports `$c[RRGGBBAA]...$c` color spans and `$n` line breaks).
    pub skill_detail: &'a str,
    /// `PAT_version` crop index (`0..=6`; `0` hides the version corner badge).
    pub skill_version: i32,
    /// Whether the skill displays the limit-counter frame (`DIS_PAT_skill_limit`).
    pub skill_use_limit: bool,
    /// Limit count shown in `DIS_NUM_limit` (`0` with `skill_use_limit` displays `DIS_infinity`).
    pub skill_use_number: u32,
    /// Optional runtime texture overrides loaded from the CHUNITHM folder (or chart jacket).
    pub frame_texture: Option<&'a GpuTexture>,
    pub nameplate_texture: Option<&'a GpuTexture>,
    pub trophy_texture: Option<&'a GpuTexture>,
    pub character_bust_texture: Option<&'a GpuTexture>,
    pub character_icon_texture: Option<&'a GpuTexture>,
    pub skill_texture: Option<&'a GpuTexture>,
    pub jacket_texture: Option<&'a GpuTexture>,
    pub show_avatar: bool,
    pub show_result_overlay: bool,
    pub animation_time: f32,
    pub song_time: f32,
    pub playing: bool,
    pub fast: u32,
    pub late: u32,
    pub is_full_combo: bool,
    pub is_all_justice: bool,
    pub is_all_justice_critical: bool,
    pub last_gauge_stock_index: Option<u8>,
    pub last_gauge_stock_age: f32,
    pub clear_reached_age: Option<f32>,
    pub song_finish_age: Option<f32>,
    pub result_ready_age: Option<f32>,
    pub last_hit_age: f32,
    pub last_miss_age: f32,
}

impl ChunithmHudState<'_> {
    /// How the song ended, for the avatar's last motion.
    pub(crate) fn song_outcome(&self) -> SongOutcome {
        if self.track_failed {
            SongOutcome::Failed
        } else if self.is_all_justice {
            SongOutcome::AllJustice
        } else if self.is_full_combo {
            SongOutcome::FullCombo
        } else if self.gauge_blocks >= f32::from(self.gauge_clear_blocks.max(1)) {
            SongOutcome::Cleared
        } else {
            SongOutcome::Failed
        }
    }
}
