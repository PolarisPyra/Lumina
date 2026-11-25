//! Exact UMIGURI judgment timing windows from `props/judgeWindows.txt` (60 FPS frames -> seconds).

/// Helper converting 60 FPS frames to seconds (`Re(r[1]) / 60`).
const fn f60(frames: f64) -> f64 {
    frames / 60.0
}

/// Symmetric or asymmetric 4-tier judgment window (all bounds in seconds, positive = early/fast, negative = late).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierWindow {
    pub fast_atk: f64,
    pub fast_jst: f64,
    pub fast_jcr: f64,
    pub fast_hjc: f64,
    pub late_hjc: f64,
    pub late_jcr: f64,
    pub late_jst: f64,
    pub late_atk: f64,
}

/// Long-note (HOLD / SLIDE) sustain and tick windows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LongWindow {
    pub offset_judge: f64,
    pub offset_se: f64,
    pub limit_jcr: f64,
    pub limit_jst: f64,
    pub limit_atk: f64,
}

/// SLIDE sustain & widened hitbox windows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideWindow {
    pub sustain_fast: f64,
    pub sustain_late: f64,
    pub touch_fast: f64,
    pub touch_late: f64,
    pub widths: [f64; 16],
}

/// AIR-HOLD / AIR-SLIDE drop grace limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirLongWindow {
    pub limit_jcr: f64,
    pub limit_jst: f64,
    pub limit_atk: f64,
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
    pub fast_jst: f64,
    pub fast_jcr: f64,
    pub fast_hjc: f64,
    pub late_hjc: f64,
    pub late_jcr: f64,
    pub late_jst: f64,
    pub widths: [f64; 16],
    pub slashes: [f64; 16],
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
                fast_atk: f60(6.0),
                fast_jst: f60(4.0),
                fast_jcr: f60(2.0),
                fast_hjc: f60(1.0),
                late_hjc: f60(-1.0),
                late_jcr: f60(-2.0),
                late_jst: f60(-4.0),
                late_atk: f60(-6.0),
            }
        } else {
            TierWindow {
                fast_atk: f60(5.0),
                fast_jst: f60(4.0),
                fast_jcr: f60(2.0),
                fast_hjc: f60(1.0),
                late_hjc: f60(-1.0),
                late_jcr: f60(-2.0),
                late_jst: f60(-4.0),
                late_atk: f60(-5.0),
            }
        };

        Self {
            tap,
            long: LongWindow {
                offset_judge: f60(0.5),
                offset_se: f60(2.0),
                limit_jcr: f60(3.0),
                limit_jst: f60(6.0),
                limit_atk: f60(9.0),
            },
            slide: SlideWindow {
                sustain_fast: f60(3.0),
                sustain_late: f60(-3.0),
                touch_fast: f60(9.0),
                touch_late: f60(-9.0),
                widths: [
                    1.95, 2.95, 3.95, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
                ],
            },
            air_up: TierWindow {
                fast_atk: f60(10.0),
                fast_jst: f60(5.0),
                fast_jcr: f60(0.0),
                fast_hjc: f60(0.0),
                late_hjc: f60(-9.0),
                late_jcr: f60(-9.0),
                late_jst: f60(-14.0),
                late_atk: f60(-19.0),
            },
            air_down: TierWindow {
                fast_atk: f60(16.0),
                fast_jst: f60(11.0),
                fast_jcr: f60(6.0),
                fast_hjc: f60(6.0),
                late_hjc: f60(-6.0),
                late_jcr: f60(-6.0),
                late_jst: f60(-11.0),
                late_atk: f60(-16.0),
            },
            air_up_flick: TierWindow {
                fast_atk: f60(10.0),
                fast_jst: f60(5.0),
                fast_jcr: f60(0.0),
                fast_hjc: f60(0.0),
                late_hjc: f60(-12.0),
                late_jcr: f60(-12.0),
                late_jst: f60(-17.0),
                late_atk: f60(-22.0),
            },
            air_down_flick: TierWindow {
                fast_atk: f60(16.0),
                fast_jst: f60(11.0),
                fast_jcr: f60(6.0),
                fast_hjc: f60(6.0),
                late_hjc: f60(-9.0),
                late_jcr: f60(-9.0),
                late_jst: f60(-14.0),
                late_atk: f60(-19.0),
            },
            air_long: AirLongWindow {
                limit_jcr: f60(12.0),
                limit_jst: f60(24.0),
                limit_atk: f60(36.0),
            },
            air_action: TierWindow {
                fast_atk: f60(16.0),
                fast_jst: f60(11.0),
                fast_jcr: f60(6.0),
                fast_hjc: f60(6.0),
                late_hjc: f60(-6.0),
                late_jcr: f60(-6.0),
                late_jst: f60(-11.0),
                late_atk: f60(-16.0),
            },
            air_crush: TierWindow {
                fast_atk: f60(16.0),
                fast_jst: f60(16.0),
                fast_jcr: f60(16.0),
                fast_hjc: f60(16.0),
                late_hjc: f60(-16.0),
                late_jcr: f60(-16.0),
                late_jst: f60(-16.0),
                late_atk: f60(-16.0),
            },
            damage: DamageWindow {
                ok: f60(-0.0001),
                bad: f60(2.0),
            },
            flick: FlickWindow {
                tap_fast: f60(5.0),
                tap_late: f60(-5.0),
                fast_jst: f60(10.0),
                fast_jcr: f60(5.0),
                fast_hjc: f60(5.0),
                late_hjc: f60(-5.0),
                late_jcr: f60(-5.0),
                late_jst: f60(-10.0),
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
