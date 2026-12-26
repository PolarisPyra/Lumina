//! The sounds of CHUNITHM's gameplay, result screen and system voice.

// Rust guideline compliant 2026-12-24

/// A sound CHUNITHM plays: a gameplay cue, a celebration or result cue of `chu.acb`, or a voice
/// line of `systemvoice0001.acb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    Guide,
    Tap,
    ExTap,
    Flick,
    HoldStep,
    SlideStep,
    Air,
    AirDown,
    AirHold,
    AirAction,
    AirCrush,
    Attack,
    Miss,
    Damage,
    Metronome,
    SkillIn,
    ResultFullCombo,
    ResultPerfect,
    SystemTransition,
    ResultSuccess,
    ResultFailed,
    ResultScore,
    ResultRankS,
    ResultRankSPlus,
    ResultRankSS,
    ResultRankSSPlus,
    ResultRankSSS,
    ResultRankSSSPlus,
    ResultDetail,
    ResultRatingEffect,
    ResultRatingEffectRainbow,
    ResultWindow,
    VoiceFullCombo,
    VoiceAllJustice,
    VoiceNewRecord,
    VoiceRankD,
    VoiceRankC,
    VoiceRankB,
    VoiceRankBB,
    VoiceRankBBB,
    VoiceRankA,
    VoiceRankAA,
    VoiceRankAAA,
    VoiceRankS,
    VoiceRankSPlus,
    VoiceRankSS,
    VoiceRankSSPlus,
    VoiceRankSSS,
    VoiceRankSSSPlus,
}

impl SoundEffect {
    /// How many there are.
    pub const COUNT: usize = 49;

    /// Every sound, in [`SoundEffect::index`] order.
    pub const ALL: [Self; Self::COUNT] = [
        Self::Guide,
        Self::Tap,
        Self::ExTap,
        Self::Flick,
        Self::HoldStep,
        Self::SlideStep,
        Self::Air,
        Self::AirDown,
        Self::AirHold,
        Self::AirAction,
        Self::AirCrush,
        Self::Attack,
        Self::Miss,
        Self::Damage,
        Self::Metronome,
        Self::SkillIn,
        Self::ResultFullCombo,
        Self::ResultPerfect,
        Self::SystemTransition,
        Self::ResultSuccess,
        Self::ResultFailed,
        Self::ResultScore,
        Self::ResultRankS,
        Self::ResultRankSPlus,
        Self::ResultRankSS,
        Self::ResultRankSSPlus,
        Self::ResultRankSSS,
        Self::ResultRankSSSPlus,
        Self::ResultDetail,
        Self::ResultRatingEffect,
        Self::ResultRatingEffectRainbow,
        Self::ResultWindow,
        Self::VoiceFullCombo,
        Self::VoiceAllJustice,
        Self::VoiceNewRecord,
        Self::VoiceRankD,
        Self::VoiceRankC,
        Self::VoiceRankB,
        Self::VoiceRankBB,
        Self::VoiceRankBBB,
        Self::VoiceRankA,
        Self::VoiceRankAA,
        Self::VoiceRankAAA,
        Self::VoiceRankS,
        Self::VoiceRankSPlus,
        Self::VoiceRankSS,
        Self::VoiceRankSSPlus,
        Self::VoiceRankSSS,
        Self::VoiceRankSSSPlus,
    ];

    /// The place of the sound in per-sound tables.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Whether `self` is a CHUNITHM in-game `CATEGORY_SOUND_EFFECT_GAME` cue (`Guide..=SkillIn`) that plays
    /// underneath chart BGM and needs reference headroom scaling relative to Result/Voice cues.
    #[must_use]
    pub const fn is_gameplay(self) -> bool {
        self.index() <= Self::SkillIn.index()
    }

    pub(crate) const fn is_system_voice(self) -> bool {
        self.index() >= Self::VoiceFullCombo.index()
    }
}
