//! Musical time on the chart grid and C2S 384-TPB conversions.

use std::fmt;
use std::ops::{Add, Sub};

/// Ticks per quarter-note beat in the internal model (480/beat, 1920/bar).
pub const TICKS_PER_BEAT: i32 = 480;

/// Ticks in one 4/4 bar in the internal model (`4 * 480 = 1920`).
pub const TICKS_PER_BAR: i32 = TICKS_PER_BEAT * 4;

/// Default `.c2s` resolution in ticks per 4/4 bar (`RESOLUTION 384`).
pub const C2S_TICKS_PER_BAR: i32 = 384;

/// Model ticks (`1920/bar`) per `.c2s` tick at the standard `384/bar` resolution.
pub const MODEL_TICKS_PER_C2S_TICK: i32 = TICKS_PER_BAR / C2S_TICKS_PER_BAR;

/// An absolute position on the chart timeline, in ticks from chart start (`480` per beat).
///
/// # Examples
///
/// ```
/// use chunithm_notes::{TICKS_PER_BEAT, Tick};
/// let t = Tick(TICKS_PER_BEAT * 2);
/// assert_eq!(t.0, 960);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(pub i32);

impl Add<i32> for Tick {
    type Output = Self;

    fn add(self, rhs: i32) -> Self {
        Self(self.0 + rhs)
    }
}

impl Sub for Tick {
    type Output = i32;

    fn sub(self, rhs: Self) -> i32 {
        self.0 - rhs.0
    }
}

impl fmt::Display for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Scales a `.c2s` tick delta at `resolution` ticks per 4/4 bar into model ticks (`1920/bar`).
#[inline]
#[must_use]
pub const fn scale_c2s_ticks(ticks: i32, resolution: i32) -> i32 {
    let res = if resolution > 0 { resolution } else { C2S_TICKS_PER_BAR };
    ((ticks as i64 * TICKS_PER_BAR as i64) / res as i64) as i32
}

/// Converts a `.c2s` `(bar, tick_in_bar)` pair on the fixed 4/4 grid to an internal [`Tick`].
#[inline]
#[must_use]
pub const fn tick_from_c2s(bar: i32, tick_in_bar: i32, resolution: i32) -> Tick {
    let res = if resolution > 0 { resolution } else { C2S_TICKS_PER_BAR };
    let c2s_ticks = bar as i64 * res as i64 + tick_in_bar as i64;
    Tick(((c2s_ticks * TICKS_PER_BAR as i64) / res as i64) as i32)
}

/// Converts an internal [`Tick`] to `(bar, tick_in_bar)` at `resolution` ticks per 4/4 bar.
#[inline]
#[must_use]
pub const fn tick_to_c2s_bar_tick(tick: Tick, resolution: i32) -> (i32, i32) {
    let res = if resolution > 0 { resolution } else { C2S_TICKS_PER_BAR };
    let target = if tick.0 > 0 { tick.0 } else { 0 };
    let bar = target / TICKS_PER_BAR;
    let rem = target % TICKS_PER_BAR;
    let tick_in_bar = ((rem as i64 * res as i64 + (TICKS_PER_BAR as i64 / 2)) / TICKS_PER_BAR as i64) as i32;
    if tick_in_bar >= res {
        (bar + 1, tick_in_bar - res)
    } else {
        (bar, tick_in_bar)
    }
}

/// Converts a model tick duration into `.c2s` tick units at `resolution` ticks per 4/4 bar.
#[inline]
#[must_use]
pub const fn ticks_to_c2s_length(delta_ticks: i32, resolution: i32) -> i32 {
    let res = if resolution > 0 { resolution } else { C2S_TICKS_PER_BAR };
    let clamped = if delta_ticks > 0 { delta_ticks } else { 0 };
    ((clamped as i64 * res as i64 + (TICKS_PER_BAR as i64 / 2)) / TICKS_PER_BAR as i64) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c2s_tick_round_trip_at_384() {
        for bar in [0, 1, 65, 123] {
            for t in [0, 1, 24, 72, 192, 336, 383] {
                let model = tick_from_c2s(bar, t, C2S_TICKS_PER_BAR);
                assert_eq!(tick_to_c2s_bar_tick(model, C2S_TICKS_PER_BAR), (bar, t));
            }
        }
    }
}
