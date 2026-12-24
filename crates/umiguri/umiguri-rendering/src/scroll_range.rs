//! How far notes stay visible around the judgment line, in scroll progress.



/// Visible scroll progress range (`Pg ∈ [-0.0625, 0.84]`, `game_pretty.js` line 178806).
pub(crate) const PROGRESS_MIN: f64 = -0.0625;

pub(crate) const PROGRESS_AIR_MIN: f64 = -0.25;

pub(crate) const PROGRESS_MAX: f64 = 0.84;
