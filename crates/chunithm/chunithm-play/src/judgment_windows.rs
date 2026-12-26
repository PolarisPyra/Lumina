//! Exact UMIGURI judgment timing windows from `props/judgeWindows.txt` (60 FPS frames -> seconds).

use crate::frame_timing::FRAMES_PER_SECOND;

/// Entries of the per-width tables: notes are 1 to 16 lanes wide.
pub(crate) const NOTE_WIDTH_COUNT: usize = 16;
/// Helper converting 60 FPS frames to seconds (`Re(r[1]) / 60`).
const fn frames_to_seconds(frames: f64) -> f64 {
    frames / FRAMES_PER_SECOND
}

/// Symmetric or asymmetric 4-tier judgment window (all bounds in seconds, positive = early/fast, negative = late).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierWindow {
    pub fast_attack: f64,
    pub fast_justice: f64,
    pub fast_justice_critical: f64,
    pub fast_exact_justice_critical: f64,
    pub late_exact_justice_critical: f64,
    pub late_justice_critical: f64,
    pub late_justice: f64,
    pub late_attack: f64,
}

/// Long-note (HOLD / SLIDE) sustain and tick windows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LongWindow {
    pub offset_judge: f64,
    pub offset_sound_effect: f64,
    pub limit_justice_critical: f64,
    pub limit_justice: f64,
    pub limit_attack: f64,
}

/// SLIDE sustain & widened hitbox windows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideWindow {
    pub sustain_fast: f64,
    pub sustain_late: f64,
    pub touch_fast: f64,
    pub touch_late: f64,
    pub widths: [f64; NOTE_WIDTH_COUNT],
}

/// AIR-HOLD / AIR-SLIDE drop grace limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirLongWindow {
    pub limit_justice_critical: f64,
    pub limit_justice: f64,
    pub limit_attack: f64,
}

/// DAMAGE note window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageWindow {
    pub ok: f64,
    pub bad: f64,
}

/// FLICK 2-stage tap + slash windows and per-width hitbox/travel tables.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlickWindow {
    pub tap_fast: f64,
    pub tap_late: f64,
    pub fast_justice: f64,
    pub fast_justice_critical: f64,
    pub fast_exact_justice_critical: f64,
    pub late_exact_justice_critical: f64,
    pub late_justice_critical: f64,
    pub late_justice: f64,
    pub widths: [f64; NOTE_WIDTH_COUNT],
    pub slashes: [f64; NOTE_WIDTH_COUNT],
}

/// Complete UMIGURI judgment window set (`U.Eb`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JudgeWindows {
    pub tap: TierWindow,
    pub long: LongWindow,
    pub slide: SlideWindow,
    pub air_up: TierWindow,
    pub air_down: TierWindow,
    pub air_up_flick: TierWindow,
    pub air_down_flick: TierWindow,
    pub air_long: AirLongWindow,
    pub air_action: TierWindow,
    pub air_crush: TierWindow,
    pub damage: DamageWindow,
    pub flick: FlickWindow,
}

impl JudgeWindows {
    /// Standard UMIGURI NEXT windows (`props/judgeWindows.txt`).
    ///
    /// `easy_tap` is `true` for BASIC / ADVANCED (`difficulty < 2`), `false` for EXPERT / MASTER / ULTIMA / WE.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "literal UMIGURI judgeWindows.txt table")]
    pub const fn standard(easy_tap: bool) -> Self {
        let tap = if easy_tap {
            TierWindow {
                fast_attack: frames_to_seconds(6.0),
                fast_justice: frames_to_seconds(4.0),
                fast_justice_critical: frames_to_seconds(2.0),
                fast_exact_justice_critical: frames_to_seconds(1.0),
                late_exact_justice_critical: frames_to_seconds(-1.0),
                late_justice_critical: frames_to_seconds(-2.0),
                late_justice: frames_to_seconds(-4.0),
                late_attack: frames_to_seconds(-6.0),
            }
        } else {
            TierWindow {
                fast_attack: frames_to_seconds(5.0),
                fast_justice: frames_to_seconds(4.0),
                fast_justice_critical: frames_to_seconds(2.0),
                fast_exact_justice_critical: frames_to_seconds(1.0),
                late_exact_justice_critical: frames_to_seconds(-1.0),
                late_justice_critical: frames_to_seconds(-2.0),
                late_justice: frames_to_seconds(-4.0),
                late_attack: frames_to_seconds(-5.0),
            }
        };

        Self {
            tap,
            long: LongWindow {
                offset_judge: frames_to_seconds(0.5),
                offset_sound_effect: frames_to_seconds(2.0),
                limit_justice_critical: frames_to_seconds(3.0),
                limit_justice: frames_to_seconds(6.0),
                limit_attack: frames_to_seconds(9.0),
            },
            slide: SlideWindow {
                sustain_fast: frames_to_seconds(3.0),
                sustain_late: frames_to_seconds(-3.0),
                touch_fast: frames_to_seconds(9.0),
                touch_late: frames_to_seconds(-9.0),
                widths: [
                    1.95, 2.95, 3.95, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
                ],
            },
            air_up: TierWindow {
                fast_attack: frames_to_seconds(10.0),
                fast_justice: frames_to_seconds(5.0),
                fast_justice_critical: frames_to_seconds(0.0),
                fast_exact_justice_critical: frames_to_seconds(0.0),
                late_exact_justice_critical: frames_to_seconds(-9.0),
                late_justice_critical: frames_to_seconds(-9.0),
                late_justice: frames_to_seconds(-14.0),
                late_attack: frames_to_seconds(-19.0),
            },
            air_down: TierWindow {
                fast_attack: frames_to_seconds(16.0),
                fast_justice: frames_to_seconds(11.0),
                fast_justice_critical: frames_to_seconds(6.0),
                fast_exact_justice_critical: frames_to_seconds(6.0),
                late_exact_justice_critical: frames_to_seconds(-6.0),
                late_justice_critical: frames_to_seconds(-6.0),
                late_justice: frames_to_seconds(-11.0),
                late_attack: frames_to_seconds(-16.0),
            },
            air_up_flick: TierWindow {
                fast_attack: frames_to_seconds(10.0),
                fast_justice: frames_to_seconds(5.0),
                fast_justice_critical: frames_to_seconds(0.0),
                fast_exact_justice_critical: frames_to_seconds(0.0),
                late_exact_justice_critical: frames_to_seconds(-12.0),
                late_justice_critical: frames_to_seconds(-12.0),
                late_justice: frames_to_seconds(-17.0),
                late_attack: frames_to_seconds(-22.0),
            },
            air_down_flick: TierWindow {
                fast_attack: frames_to_seconds(16.0),
                fast_justice: frames_to_seconds(11.0),
                fast_justice_critical: frames_to_seconds(6.0),
                fast_exact_justice_critical: frames_to_seconds(6.0),
                late_exact_justice_critical: frames_to_seconds(-9.0),
                late_justice_critical: frames_to_seconds(-9.0),
                late_justice: frames_to_seconds(-14.0),
                late_attack: frames_to_seconds(-19.0),
            },
            air_long: AirLongWindow {
                limit_justice_critical: frames_to_seconds(12.0),
                limit_justice: frames_to_seconds(24.0),
                limit_attack: frames_to_seconds(36.0),
            },
            air_action: TierWindow {
                fast_attack: frames_to_seconds(16.0),
                fast_justice: frames_to_seconds(11.0),
                fast_justice_critical: frames_to_seconds(6.0),
                fast_exact_justice_critical: frames_to_seconds(6.0),
                late_exact_justice_critical: frames_to_seconds(-6.0),
                late_justice_critical: frames_to_seconds(-6.0),
                late_justice: frames_to_seconds(-11.0),
                late_attack: frames_to_seconds(-16.0),
            },
            air_crush: TierWindow {
                fast_attack: frames_to_seconds(16.0),
                fast_justice: frames_to_seconds(16.0),
                fast_justice_critical: frames_to_seconds(16.0),
                fast_exact_justice_critical: frames_to_seconds(16.0),
                late_exact_justice_critical: frames_to_seconds(-16.0),
                late_justice_critical: frames_to_seconds(-16.0),
                late_justice: frames_to_seconds(-16.0),
                late_attack: frames_to_seconds(-16.0),
            },
            damage: DamageWindow {
                ok: frames_to_seconds(-0.0001),
                bad: frames_to_seconds(2.0),
            },
            flick: FlickWindow {
                tap_fast: frames_to_seconds(5.0),
                tap_late: frames_to_seconds(-5.0),
                fast_justice: frames_to_seconds(10.0),
                fast_justice_critical: frames_to_seconds(5.0),
                fast_exact_justice_critical: frames_to_seconds(5.0),
                late_exact_justice_critical: frames_to_seconds(-5.0),
                late_justice_critical: frames_to_seconds(-5.0),
                late_justice: frames_to_seconds(-10.0),
                widths: [
                    3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 16.0, 16.0,
                ],
                slashes: [
                    0.5, 0.6, 0.7, 1.0, 1.0, 1.0, 1.0, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5,
                ],
            },
        }
    }
}
