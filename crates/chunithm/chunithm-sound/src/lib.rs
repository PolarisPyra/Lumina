//! CHUNITHM's audio engine, played through the output every game shares (`lumina-audio`).
//!
//! [`SoundBank`] reads the game's CRI Atom files: the cues of `chu.acb` and `systemvoice0001.acb`,
//! the mixing rules of `chu.acf` ([`AcfConfiguration`]) and the sound tables of the database
//! ([`SoundTables`]). [`SoundSystem`] plays an installed bank as `chusanApp.exe` does: one voice
//! pool with the game's voice limits, envelopes and category ducking. [`open_music_stream`] opens the
//! streamed music of a song.

// Rust guideline compliant 2026-12-24

mod acf;
mod ducking;
pub mod envelope;
pub mod hca;
mod music_stream;
mod result_music;
mod sound_bank;
mod sound_effect;
mod sound_system;
mod voice_bank;

pub use acf::{
    AISAC_CONTROL_AIR_VOLUME, AISAC_CONTROL_COUNT_VOLUME, AISAC_CONTROL_EXTAP_VOLUME,
    AISAC_CONTROL_FLICK_VOLUME, AISAC_CONTROL_GUIDE_VOLUME, AISAC_CONTROL_HOLD_VOLUME,
    AISAC_CONTROL_SKILL_VOLUME, AISAC_CONTROL_TAP_VOLUME, AcfBus, AcfCategory, AcfReact, AcfSelector,
    AisacGraph, AisacGraphPoint, CATEGORY_BGM, CATEGORY_DUCKING_AIME, CATEGORY_DUCKING_COUNT,
    CATEGORY_LIMIT_HOLDSLIDE_CRITICAL, CATEGORY_LIMIT_TAP, CATEGORY_MUSIC, CATEGORY_SOUND_EFFECT, CATEGORY_SOUND_EFFECT_GAME, CATEGORY_VOICE,
    CATEGORY_VOICE_SYSTEM, CATEGORY_VOLUME_AIR, CATEGORY_VOLUME_EXTAP, CATEGORY_VOLUME_FLICK, CATEGORY_VOLUME_GUIDE, CATEGORY_VOLUME_HOLD,
    CATEGORY_VOLUME_SKILL, CATEGORY_VOLUME_TAP, AcfConfiguration, MixSettings, SoundTables,
    DEFAULT_VOLUME_STEPS, GlobalAisac, PlayOptionTapSoundEffectRecord, SoundAisacRecord, SoundChRecord,
    SoundCueLabelRecord, SoundCueRecord, SoundCueSheetRecord, TAP_SOUND_EFFECT_SELECTOR_LABELS,
    TAP_SOUND_EFFECT_VARIANT_COUNT,
};
pub use music_stream::{is_music_stream, open_music_stream};
pub use sound_bank::{LoudnessBalance, SoundBank, VoiceLimit, VoiceLimitScope};
pub use sound_effect::SoundEffect;
pub use sound_system::SoundSystem;
pub use voice_bank::VOICE_POOL_SIZE;
