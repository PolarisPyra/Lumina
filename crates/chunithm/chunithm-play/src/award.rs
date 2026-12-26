//! The song-end timeline: FULL COMBO / ALL JUSTICE banner, gauge result, Result screen.

use crate::frame_timing::FRAME;

/// How long a failed track holds `A_game_failed` before the Result screen may start (`0xd1d430`).
const FAILED_GAUGE_SECONDS: f64 = 3.0;
/// The wait after the FULL COMBO / ALL JUSTICE banner (or after the last judgment without one) before
/// the gauge result (`0xd1d430`).
const SECONDS_AFTER_BANNER: f64 = 2.0;
/// Song-end timeline in seconds after the last judgment (`chusanApp.exe` award update `0xd1d430`).
///
/// Play ends as soon as every note is judged or the track fails (`0xdf5200`). A FULL COMBO / ALL
/// JUSTICE banner plays to its end first, then the game waits 2000 ms and shows `A_game_success` or
/// `A_game_failed`. A failed track shows `A_game_failed` at once and holds it for 3000 ms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AwardTiming {
    /// Length of the FULL COMBO / ALL JUSTICE banner, or `0` when neither is awarded.
    pub banner: f64,
    /// When the gauge plays `A_game_success` / `A_game_failed`.
    pub gauge_start: f64,
    /// Earliest time the Result screen may start. It also waits for the BGM unless the track failed.
    pub result_start: f64,
}

impl AwardTiming {
    /// `A_fullcombo_action` length in `CHU_UI_Playing_00_v10.srd`.
    pub const FULL_COMBO_FRAMES: i32 = 205;
    /// `A_perfect_action` length in `CHU_UI_Playing_00_v10.srd`.
    pub const ALL_JUSTICE_FRAMES: i32 = 207;

    #[must_use]
    pub fn new(track_failed: bool, all_justice: bool, full_combo: bool) -> Self {
        if track_failed {
            return Self { banner: 0.0, gauge_start: 0.0, result_start: FAILED_GAUGE_SECONDS };
        }
        let frames = if all_justice {
            Self::ALL_JUSTICE_FRAMES
        } else if full_combo {
            Self::FULL_COMBO_FRAMES
        } else {
            0
        };
        let banner = f64::from(frames) * FRAME;
        Self { banner, gauge_start: banner + SECONDS_AFTER_BANNER, result_start: banner + SECONDS_AFTER_BANNER }
    }
}
