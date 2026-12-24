//! When the notes of a level sound.

// Rust guideline compliant 2026-12-24

use sekai_charting::scene::Scene;

/// Level times of the hits of `scene` from `start` seconds on, in order. Fake and hidden notes
/// make no sound.
#[must_use]
pub fn hit_times(scene: &Scene, start: f64) -> Vec<f64> {
    let mut times: Vec<f64> = scene
        .notes
        .iter()
        .filter(|note| !note.ty.fake && note.ty.is_visible() && note.time >= start)
        .map(|note| note.time)
        .collect();
    times.sort_by(f64::total_cmp);
    times
}
