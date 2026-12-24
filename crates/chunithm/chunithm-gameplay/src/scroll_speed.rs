//! Stepping the scroll speed option.

use chunithm_game_data::GameData;
use lumina_play_settings::{PlaySettings, SkinMode};

/// Moves the scroll speed by `delta` steps: along the rows of the game's
/// `PlayOptionSpeedTableRecord.bin` in CHUNITHM mode, else along UMIGURI's own table.
pub fn step_scroll_speed(settings: &mut PlaySettings, delta: i32) {
    if settings.skin_mode == SkinMode::ChunithmData
        && let Some(game_data) = GameData::for_folder(&settings.chunithm_data_directory)
        && let Some(next) = game_data.database.step_play_option_speed(settings.scroll_speed, delta)
    {
        settings.scroll_speed = next;
        return;
    }
    settings.step_scroll_speed(delta);
}
