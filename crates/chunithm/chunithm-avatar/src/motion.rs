//! Which motion the avatar plays during a song.

use chunithm_surfride::model::SurfRideLayer;
use chunithm_surfride::{ANIMATION_FRAMES_PER_SECOND, animation_end_frame, looped_animation_frame};

const DEFAULT_LOOP: &str = "001_Default_loop";
const START: &str = "019_Play_Start_00";
const MISS: &str = "017_Miss_00";
const FAILURE: &str = "029_Failure_00";
const CLEAR: &str = "002_Joy_00";
const FULL_COMBO: &str = "027_FC_00";
const ALL_JUSTICE: &str = "026_AJ_00";

/// Motions in play by the share of the chart's notes in the current combo, highest share first.
const COMBO_MOTIONS: [(u64, &str); 4] =
    [(75, "014_Play_02"), (50, "013_Play_01"), (25, "008_Play_00"), (0, "030_Play_04")];

/// Frames of the start and miss motions when the game folder has no avatar layout.
const START_FRAMES_WITHOUT_LAYOUT: f32 = 50.0;
const MISS_FRAMES_WITHOUT_LAYOUT: f32 = 60.0;

/// Fewest frames the avatar window takes to slide in and out.
const WINDOW_IN_MIN_FRAMES: f32 = 35.0;
const WINDOW_OUT_MIN_FRAMES: f32 = 80.0;

/// A motion of a layout and the frame it is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AvatarMotion {
    pub name: &'static str,
    pub frame: f32,
}

/// How the song ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongOutcome {
    Failed,
    Cleared,
    FullCombo,
    AllJustice,
}

/// What the avatar reacts to. Times are in seconds.
#[derive(Debug, Clone, Copy)]
pub struct AvatarPlayState {
    /// Clock of the looping motions.
    pub animation_time: f32,
    pub playing: bool,
    /// Time since the start banner before the chart; negative before it shows, `None` when the
    /// chart itself is running.
    pub start_banner_time: Option<f32>,
    /// Time since the last miss, `None` without a miss.
    pub last_miss_age: Option<f32>,
    pub combo: u32,
    pub total_notes: u32,
    /// Time since the song ended and how it ended.
    pub finish: Option<(f32, SongOutcome)>,
}

fn looped(layer: Option<&SurfRideLayer>, name: &'static str, seconds: f32) -> AvatarMotion {
    AvatarMotion {
        name,
        frame: layer.map_or(0.0, |layer| looped_animation_frame(layer, name, seconds)),
    }
}

/// The motion of the avatar itself; `avatar_layer` is `L_Common_Avatar_00`.
#[must_use]
pub fn play_motion(state: &AvatarPlayState, avatar_layer: Option<&SurfRideLayer>) -> AvatarMotion {
    let length = |name: &str, without_layout: f32| {
        avatar_layer.map_or(without_layout, |layer| animation_end_frame(layer, name).max(1.0))
    };
    if let Some((age, outcome)) = state.finish {
        return finish_motion(age, outcome, avatar_layer);
    }
    if !state.playing {
        return looped(avatar_layer, DEFAULT_LOOP, state.animation_time);
    }
    if let Some(time) = state.start_banner_time {
        let frame = time * ANIMATION_FRAMES_PER_SECOND;
        if frame >= 0.0 && frame < length(START, START_FRAMES_WITHOUT_LAYOUT) {
            return AvatarMotion { name: START, frame };
        }
        return looped(avatar_layer, DEFAULT_LOOP, state.animation_time);
    }
    let miss_frames = length(MISS, MISS_FRAMES_WITHOUT_LAYOUT);
    if let Some(age) = state.last_miss_age
        && age < miss_frames / ANIMATION_FRAMES_PER_SECOND
    {
        let frame = (age * ANIMATION_FRAMES_PER_SECOND).clamp(0.0, miss_frames);
        return AvatarMotion { name: MISS, frame };
    }
    looped(avatar_layer, combo_motion(state.combo, state.total_notes), state.animation_time)
}

fn combo_motion(combo: u32, total_notes: u32) -> &'static str {
    let percent = (u64::from(combo) * 100).checked_div(u64::from(total_notes)).unwrap_or(0);
    COMBO_MOTIONS
        .iter()
        .find(|(least_percent, _)| percent >= *least_percent)
        .map_or(DEFAULT_LOOP, |(_, name)| name)
}

/// The motion after the song ended, `age` seconds ago.
#[must_use]
pub fn finish_motion(
    age: f32,
    outcome: SongOutcome,
    avatar_layer: Option<&SurfRideLayer>,
) -> AvatarMotion {
    let name = match outcome {
        SongOutcome::Cleared => return looped(avatar_layer, CLEAR, age),
        SongOutcome::Failed => FAILURE,
        SongOutcome::FullCombo => FULL_COMBO,
        SongOutcome::AllJustice => ALL_JUSTICE,
    };
    AvatarMotion { name, frame: (age * ANIMATION_FRAMES_PER_SECOND).max(0.0) }
}

/// The motion of the window the avatar stands in; `window_layer` is `L_Playing_Avatar`.
#[must_use]
pub fn window_motion(state: &AvatarPlayState, window_layer: &SurfRideLayer) -> AvatarMotion {
    let length = |name: &str, least: f32| animation_end_frame(window_layer, name).max(least);
    if let Some((age, _)) = state.finish {
        let name = "A_Avatar_out";
        let frame = (age * ANIMATION_FRAMES_PER_SECOND).min(length(name, WINDOW_OUT_MIN_FRAMES));
        return AvatarMotion { name, frame };
    }
    if let Some(time) = state.start_banner_time.filter(|time| *time >= 0.0) {
        let name = "A_Avatar_in";
        let frame = time * ANIMATION_FRAMES_PER_SECOND;
        if frame < length(name, WINDOW_IN_MIN_FRAMES) {
            return AvatarMotion { name, frame };
        }
    }
    looped(Some(window_layer), "A_Avatar_loop", state.animation_time)
}

#[cfg(test)]
mod tests {
    use super::{AvatarPlayState, SongOutcome, play_motion};

    const PLAYING: AvatarPlayState = AvatarPlayState {
        animation_time: 0.0,
        playing: true,
        start_banner_time: None,
        last_miss_age: None,
        combo: 0,
        total_notes: 200,
        finish: None,
    };

    #[test]
    fn combo_share_picks_the_play_motion() {
        for (combo, name) in [
            (0, "030_Play_04"),
            (49, "030_Play_04"),
            (50, "008_Play_00"),
            (100, "013_Play_01"),
            (150, "014_Play_02"),
            (200, "014_Play_02"),
        ] {
            assert_eq!(play_motion(&AvatarPlayState { combo, ..PLAYING }, None).name, name);
        }
        let empty_chart = AvatarPlayState { total_notes: 0, ..PLAYING };
        assert_eq!(play_motion(&empty_chart, None).name, "030_Play_04");
    }

    #[test]
    fn finish_comes_before_every_other_motion() {
        let state = AvatarPlayState {
            last_miss_age: Some(0.1),
            finish: Some((0.5, SongOutcome::AllJustice)),
            ..PLAYING
        };
        let motion = play_motion(&state, None);
        assert_eq!((motion.name, motion.frame), ("026_AJ_00", 30.0));
    }

    #[test]
    fn a_miss_shows_for_one_second_without_a_layout() {
        let after = |age| play_motion(&AvatarPlayState { last_miss_age: Some(age), ..PLAYING }, None);
        assert_eq!(after(0.5).name, "017_Miss_00");
        assert_eq!(after(1.0).name, "030_Play_04");
    }
}
