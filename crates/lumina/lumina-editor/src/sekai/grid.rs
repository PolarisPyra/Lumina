//! The editing timeline's mapping between beats, lanes and pixels.
//!
//! Time runs up the screen: the bottom edge shows `bottom` and later beats sit higher. Lanes
//! run from -6 at the left edge of the default stage to 6 at its right.

// Rust guideline compliant 2026-10-09

/// Lanes either side of the centre of the default stage.
pub(crate) const HALF_LANES: f64 = 6.0;

/// Beats of a whole note; a beat is a quarter note.
pub(crate) const BEATS_PER_WHOLE_NOTE: f64 = 4.0;

/// Pixel geometry of the timeline at one scroll and zoom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Grid {
    /// Beat at the bottom edge.
    pub bottom: f64,
    /// Pixels per beat.
    pub beat_px: f64,
    /// Height of the timeline in pixels.
    pub height: f64,
    /// Pixel x of lane 0, from the timeline's left edge.
    pub centre: f64,
    /// Pixels per lane.
    pub lane_px: f64,
}

impl Grid {
    /// Pixel y of `beat` from the top edge.
    #[must_use]
    pub(crate) fn y(&self, beat: f64) -> f64 {
        self.height - (beat - self.bottom) * self.beat_px
    }

    /// Beat at pixel y `y`.
    #[must_use]
    pub(crate) fn beat(&self, y: f64) -> f64 {
        self.bottom + (self.height - y) / self.beat_px
    }

    /// Pixel x of `lane`.
    #[must_use]
    pub(crate) fn x(&self, lane: f64) -> f64 {
        self.centre + lane * self.lane_px
    }

    /// Lane at pixel x `x`.
    #[must_use]
    pub(crate) fn lane(&self, x: f64) -> f64 {
        (x - self.centre) / self.lane_px
    }

    /// Beat at the top edge.
    #[must_use]
    pub(crate) fn top(&self) -> f64 {
        self.beat(0.0)
    }
}

/// Rounds `beat` to the nearest 1/`division` note (a quarter note is one beat).
#[must_use]
pub(crate) fn snap_beat(beat: f64, division: u32) -> f64 {
    let step = BEATS_PER_WHOLE_NOTE / f64::from(division.max(1));
    ((beat / step).round() * step).max(0.0)
}

/// Rounds `lane` to half lanes so a note of half-width `size` stays on the default stage.
#[must_use]
pub(crate) fn snap_lane(lane: f64, size: f64) -> f64 {
    let limit = (HALF_LANES - size).max(0.0);
    ((lane * 2.0).round() / 2.0).clamp(-limit, limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID: Grid = Grid {
        bottom: 2.0,
        beat_px: 100.0,
        height: 500.0,
        centre: 300.0,
        lane_px: 40.0,
    };

    #[test]
    fn beats_and_pixels_round_trip() {
        assert!((GRID.y(2.0) - 500.0).abs() < 1e-9);
        assert!((GRID.top() - 7.0).abs() < 1e-9);
        assert!((GRID.beat(GRID.y(3.25)) - 3.25).abs() < 1e-9);
        assert!((GRID.lane(GRID.x(-2.5)) + 2.5).abs() < 1e-9);
    }

    #[test]
    fn snapping() {
        assert!((snap_beat(1.13, 16) - 1.25).abs() < 1e-9);
        assert!((snap_beat(1.13, 4) - 1.0).abs() < 1e-9);
        assert!((snap_beat(-0.4, 4)).abs() < 1e-9);
        assert!((snap_lane(5.9, 1.5) - 4.5).abs() < 1e-9);
        assert!((snap_lane(0.3, 1.0) - 0.5).abs() < 1e-9);
    }
}
