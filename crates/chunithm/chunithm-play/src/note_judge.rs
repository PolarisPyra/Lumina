//! What a judge of a game has to provide to run inside the [`PlaySession`].

use std::fmt;

use chunithm_fumen::playback::CompiledChart;
use lumina_play_settings::PlaySettings;

use crate::play_session::PlaySession;
use crate::input::InputState;
use crate::judgment::Judgment;
use crate::sound_event::SoundEvent;


/// One frame a judge has to work through.
#[derive(Debug, Clone, Copy)]
pub struct JudgeFrame<'a> {
    pub chart: &'a CompiledChart,
    /// Playback time of the music, in seconds.
    pub time_seconds: f64,
    /// Seconds since the frame before.
    pub delta_time: f64,
    pub input: &'a InputState,
    pub settings: &'a PlaySettings,
}

/// The rules that turn input and time into judgments.
///
/// The engine keeps the score, effects and sequences; a judge only decides when each note is judged
/// and how, and writes that through the `record_*` functions of the engine.
pub trait NoteJudge: fmt::Debug + Send + Sync {
    fn clone_box(&self) -> Box<dyn NoteJudge>;

    /// The chart time judgments are made at while the music is at `time_seconds`.
    fn judge_time(&self, engine: &PlaySession, time_seconds: f64, settings: &PlaySettings) -> f64;

    /// The chart time up to which answer and metronome clicks are due while the music is at
    /// `time_seconds`.
    fn click_time(&self, engine: &PlaySession, time_seconds: f64, settings: &PlaySettings) -> f64;

    /// Whether a head, a step and something in the air that are due together click once each, and
    /// not only once.
    fn layers_clicks(&self) -> bool;

    /// The chart time at which autoplay makes the last judgment.
    fn last_autoplay_judgment(&self, engine: &PlaySession, chart: &CompiledChart) -> f64;

    /// Starts over from the note states the engine has just set up for a new time.
    fn seek(&mut self, engine: &PlaySession, chart: &CompiledChart);

    /// Judges one frame, emitting structured [`JudgeSound`]s and any engine-level [`SoundEvent`]s
    /// (such as `JudgeAlert`, `SkillIn`, or `ResultFailed`).
    fn step(
        &mut self,
        engine: &mut PlaySession,
        frame: &JudgeFrame<'_>,
        sounds: &mut Vec<JudgeSound>,
        engine_sounds: &mut Vec<SoundEvent>,
    );
}

impl Clone for Box<dyn NoteJudge> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

/// What was judged, as far as its sound goes (`0x195ac90`). Each has one cue for every grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JudgeCue {
    Tap,
    HoldStep,
    SlideStep,
    Flick,
    AirUp,
    AirDown,
    /// The start of an AIR HOLD or AIR SLIDE.
    AirHoldIn,
    AirAction,
    /// A step of an AIR CRUSH.
    Ladder,
}

/// The sounds that go on for as long as a long note is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopCue {
    Hold,
    Slide,
    AirHold,
}

/// Sound effect emitted by the gameplay engine for the audio layer to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JudgeSound {
    /// The sound of a judgment.
    Graded(JudgeCue, Judgment),
    /// The sound of long note number `note` starts.
    LongStart { note: u32, cue: LoopCue, judgment: Judgment },
    /// Long note number `note` was let go or caught again.
    LongHeld { note: u32, held: bool },
    /// The sound of long note number `note` ends.
    LongEnd { note: u32 },
    Damage,
    ExTap,
}

impl JudgeSound {
    /// Converts a structured CHUNITHM judge cue into Lumina's one-shot [`SoundEvent`] stream.
    #[must_use]
    pub const fn to_sound_event(self) -> Option<SoundEvent> {
        match self {
            Self::Graded(cue, judgment) => match cue {
                JudgeCue::Tap => match judgment {
                    Judgment::JusticeCritical | Judgment::Justice => Some(SoundEvent::Tap),
                    Judgment::Attack => Some(SoundEvent::Attack),
                    Judgment::Miss => Some(SoundEvent::Miss),
                },
                JudgeCue::Flick => match judgment {
                    Judgment::JusticeCritical | Judgment::Justice => Some(SoundEvent::Flick),
                    Judgment::Attack => Some(SoundEvent::Attack),
                    Judgment::Miss => Some(SoundEvent::Miss),
                },
                JudgeCue::HoldStep => match judgment {
                    Judgment::Miss => None,
                    _ => Some(SoundEvent::HoldStep),
                },
                JudgeCue::SlideStep => match judgment {
                    Judgment::Miss => None,
                    _ => Some(SoundEvent::SlideStep),
                },
                JudgeCue::AirUp | JudgeCue::AirHoldIn => match judgment {
                    Judgment::Miss => None,
                    _ => Some(SoundEvent::AirUp),
                },
                JudgeCue::AirDown => match judgment {
                    Judgment::Miss => None,
                    _ => Some(SoundEvent::AirDown),
                },
                JudgeCue::AirAction => match judgment {
                    Judgment::Miss => None,
                    _ => Some(SoundEvent::AirAction),
                },
                JudgeCue::Ladder => match judgment {
                    Judgment::Miss => None,
                    _ => Some(SoundEvent::AirCrush),
                },
            },
            Self::LongStart { cue, judgment, .. } => match cue {
                LoopCue::AirHold => Some(SoundEvent::AirHold),
                LoopCue::Hold | LoopCue::Slide => match judgment {
                    Judgment::JusticeCritical | Judgment::Justice => Some(SoundEvent::Tap),
                    Judgment::Attack => Some(SoundEvent::Attack),
                    Judgment::Miss => None,
                },
            },
            Self::LongHeld { .. } | Self::LongEnd { .. } => None,
            Self::Damage => Some(SoundEvent::Damage),
            Self::ExTap => Some(SoundEvent::ExTap),
        }
    }
}
