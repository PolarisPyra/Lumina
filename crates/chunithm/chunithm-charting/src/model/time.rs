//! Musical time on the chart grid.

// Rust guideline compliant 2026-10-09

use std::fmt;
use std::ops::{Add, Sub};

/// Ticks per quarter-note beat.
///
/// Fixed by every Margrete format (`.mgxc`, `.ugc` with `@TICKS 480`) and by the slide scripts,
/// which compute positions as multiples of 480. Changing it would shift every stored position.
pub const TICKS_PER_BEAT: i32 = 480;

/// Ticks in one 4/4 bar; the `.mgxc` text format stores bar `n` as `n * TICKS_PER_BAR`.
pub const TICKS_PER_BAR: i32 = TICKS_PER_BEAT * 4;

/// An absolute position on the chart timeline, in ticks from the chart start.
///
/// # Examples
///
/// ```
/// use chunithm_charting::model::{Tick, TICKS_PER_BEAT};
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
