//! What a judgment leaves on the field: lane glows, judgment popups and hit bursts.

use chunithm_charting::model::Direction;
use crate::judgment::{Judgment, TimingDetail};

/// UMIGURI's auto rule picks the direction of a FLICK this wide by its lane alone.
const UMIGURI_AUTO_FLICK_WIDTH: i32 = 4;
/// A FLICK of that width goes to the left when it starts in lanes `0..4` or `8..12`.
const FIRST_LEFT_FLICK_LANES_END: i32 = 4;
const SECOND_LEFT_FLICK_LANES_START: i32 = 8;
const SECOND_LEFT_FLICK_LANES_END: i32 = 12;
/// The middle of the 16 lanes.
const FIELD_CENTER_LANE: f64 = 8.0;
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

pub(crate) fn glow_for_judge(j: Judgment) -> LaneGlowKind {
    match j {
        Judgment::JusticeCritical => LaneGlowKind::JusticeCritical,
        Judgment::Justice => LaneGlowKind::Justice,
        Judgment::Attack => LaneGlowKind::Attack,
        Judgment::Miss => LaneGlowKind::None,
    }
}

/// Burst direction for an autoplayed FLICK. Explicit directions win; otherwise UMIGURI's auto rule
/// sends 4-wide flicks in lanes `0..4`/`8..12` and anything centred left of the middle to the left.
pub(crate) fn flick_effect_kind(direction: Direction, lane: i32, width: i32) -> HitEffectKind {
    let left = match direction {
        Direction::Left | Direction::UpLeft | Direction::DownLeft => true,
        Direction::Right | Direction::UpRight | Direction::DownRight => false,
        _ if width == UMIGURI_AUTO_FLICK_WIDTH => lane < FIRST_LEFT_FLICK_LANES_END || (SECOND_LEFT_FLICK_LANES_START..SECOND_LEFT_FLICK_LANES_END).contains(&lane),
        _ => f64::from(lane) + f64::from(width) * 0.5 < FIELD_CENTER_LANE,
    };
    if left {
        HitEffectKind::FlickLeft
    } else {
        HitEffectKind::FlickRight
    }
}
