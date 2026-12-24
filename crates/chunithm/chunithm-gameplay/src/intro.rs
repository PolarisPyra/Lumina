//! The sequence before the first note: the skill cut-in, then the track banner.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use chunithm_game_data::GameData;
use chunithm_surfride::{ANIMATION_FRAMES_PER_SECOND, SurfRideProject, animation_end_frame};
use lumina_play_settings::{PlaySettings, SkinMode};

/// The layout that holds the cut-in and the banner, below the game's data folder.
const PLAYING_LAYOUT: &str = "surfboard/play/musicInfo/CHU_UI_Playing_00_v10.srd";
/// The game waits this many seconds before the skill cut-in, after it, and between the banner's
/// entrance and exit (`chusanApp.exe:0xD1C630`).
const PAUSE_SECONDS: f32 = 0.5;

/// When each part of the intro runs, in seconds from its start (`PlayMusicInfoObject` states 1 and 2
/// in `chusanApp.exe`). Chart time runs from `-total_duration` to `0.0` meanwhile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreChartIntroTimeline {
    /// When the skill cut-in (`L_Playing_skill_*`) begins.
    pub skill_start: f32,
    /// Length of `L_Playing_skill_character::A_skill_window_in`; `0.0` without a skill.
    pub skill_duration: f32,
    /// When the track banner (`L_Playing_start`) begins.
    pub banner_start: f32,
    /// Length of the banner's `A_in`.
    pub banner_entrance_duration: f32,
    /// How long the banner stays between `A_in` and `A_out`.
    pub banner_hold_duration: f32,
    /// Length of the banner's `A_out`.
    pub banner_exit_duration: f32,
    pub total_duration: f32,
}

impl PreChartIntroTimeline {
    /// Reads the timeline off the lengths of `playing_layout`'s animations; `None` when the layout
    /// lacks one of the layers.
    #[must_use]
    pub fn new(playing_layout: &SurfRideProject, has_skill: bool) -> Option<Self> {
        let duration = |layer_name: &str, animation_name: &str| {
            let (_, layer) = playing_layout.find_layer(layer_name)?;
            Some(animation_end_frame(layer, animation_name) / ANIMATION_FRAMES_PER_SECOND)
        };
        let (skill_start, skill_duration, banner_start) = if has_skill {
            let skill_duration = duration("L_Playing_skill_character", "A_skill_window_in")?;
            (PAUSE_SECONDS, skill_duration, PAUSE_SECONDS + skill_duration + PAUSE_SECONDS)
        } else {
            (0.0, 0.0, 0.0)
        };
        let banner_entrance_duration = duration("L_Playing_start", "A_in")?;
        let banner_exit_duration = duration("L_Playing_start", "A_out")?;
        Some(Self {
            skill_start,
            skill_duration,
            banner_start,
            banner_entrance_duration,
            banner_hold_duration: PAUSE_SECONDS,
            banner_exit_duration,
            total_duration: banner_start + banner_entrance_duration + PAUSE_SECONDS + banner_exit_duration,
        })
    }
}

/// The intro of one game folder, with and without a skill.
struct FolderIntro {
    game_data: Arc<GameData>,
    without_skill: Option<PreChartIntroTimeline>,
    with_skill: Option<PreChartIntroTimeline>,
}

impl FolderIntro {
    fn read(game_data: Arc<GameData>) -> Self {
        let layout = read_playing_layout(&game_data.roots.data_directory);
        let timeline = |has_skill| layout.as_ref().and_then(|layout| PreChartIntroTimeline::new(layout, has_skill));
        Self { without_skill: timeline(false), with_skill: timeline(true), game_data }
    }
}

fn read_playing_layout(data_directory: &Path) -> Option<SurfRideProject> {
    SurfRideProject::parse(&std::fs::read(data_directory.join(PLAYING_LAYOUT)).ok()?)
}

static FOLDER_INTRO: Mutex<Option<FolderIntro>> = Mutex::new(None);

/// The intro `settings` ask for, and whether it shows a skill; `None` when no intro plays.
fn intro_for_settings(settings: &PlaySettings) -> Option<(PreChartIntroTimeline, bool)> {
    if settings.skip_entry_animation || settings.skin_mode != SkinMode::ChunithmData {
        return None;
    }
    let game_data = GameData::for_folder(&settings.chunithm_data_directory)?;
    let has_skill = game_data.catalog.find_skill(&settings.skill_id).is_some_and(|skill| skill.crop_index.is_some());
    let mut cached = FOLDER_INTRO.lock().unwrap_or_else(PoisonError::into_inner);
    if cached.as_ref().is_none_or(|intro| !Arc::ptr_eq(&intro.game_data, &game_data)) {
        *cached = Some(FolderIntro::read(game_data));
    }
    let intro = cached.as_ref()?;
    let timeline = if has_skill { intro.with_skill } else { intro.without_skill };
    timeline.map(|timeline| (timeline, has_skill))
}

/// How many seconds the intro runs before the chart: `0.0` with the UMIGURI skin, without a game
/// folder, or when the intro is skipped.
#[must_use]
pub fn pre_chart_intro_seconds(settings: &PlaySettings) -> f64 {
    intro_for_settings(settings).map_or(0.0, |(timeline, _)| f64::from(timeline.total_duration))
}

/// The chart time (negative seconds) at which `se_skill_in` plays, together with the skill cut-in
/// (`PlayMusicInfoObject` state 2, `chusanApp.exe:0x00d1cd13`); `None` when there is no cut-in.
pub(crate) fn pre_chart_skill_sound_time(settings: &PlaySettings) -> Option<f64> {
    let (timeline, has_skill) = intro_for_settings(settings)?;
    has_skill.then(|| f64::from(timeline.skill_start - timeline.total_duration))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skipping_the_entry_animation_removes_the_intro() {
        let settings = PlaySettings {
            skin_mode: SkinMode::ChunithmData,
            skip_entry_animation: true,
            ..PlaySettings::default()
        };
        assert_eq!(pre_chart_intro_seconds(&settings), 0.0);
    }
}
