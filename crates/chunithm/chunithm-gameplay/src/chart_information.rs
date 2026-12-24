//! What the interface says about the chart being played.

use chunithm_charting::model::Difficulty;

/// Title, artist, difficulty and level shown while playing.
#[derive(Debug, Clone)]
pub struct ChartInformation {
    pub title: String,
    pub artist: String,
    pub difficulty: Difficulty,
    pub level: String,
    pub we_attribute: String,
}

impl Default for ChartInformation {
    fn default() -> Self {
        Self {
            title: String::from("Untitled"),
            artist: String::new(),
            difficulty: Difficulty::Master,
            level: String::new(),
            we_attribute: String::new(),
        }
    }
}
