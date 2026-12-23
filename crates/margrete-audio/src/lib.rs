//! Chart playback for Margrete: Play > Play from Cursor Position, Play from Start and Play at
//! the set speed.
//!
//! Playback is three parts. A [`Schedule`] is everything that happens from the start tick on,
//! built when playback starts (`FUN_14000a830`). A [`Session`] is its clock: given the time
//! since the start, it fires the cues that came due and keeps what the status bar shows
//! (`FUN_14000b470`). The [`Engine`] makes the sounds. The first two are pure and tested; the
//! caller drives the clock from a timer and passes the sounds to the engine. `docs/editing.md`
//! (Playback) describes the whole.

// Rust guideline compliant 2026-10-09

pub mod bpm;
mod chunithm_acf;
mod chunithm_se;
mod engine;
mod rt;
mod schedule;
mod session;
mod tags;
mod waveform;

pub use bpm::{BpmAnalysis, BpmOptions};
pub use chunithm_acf::{
    AISAC_CTRL_AIR_VOLUME, AISAC_CTRL_COUNT_VOLUME, AISAC_CTRL_EXTAP_VOLUME, AISAC_CTRL_FLICK_VOLUME,
    AISAC_CTRL_GUIDE_VOLUME, AISAC_CTRL_HOLD_VOLUME, AISAC_CTRL_SKILL_VOLUME, AISAC_CTRL_TAP_VOLUME, AcfBus,
    AcfCategory, AcfReact, AcfSelector, AisacGraph, AisacGraphPoint, CAT_BGM, CAT_DUCKING_AIME, CAT_DUCKING_COUNT,
    CAT_LIMIT_HOLDSLIDE_CRIT, CAT_LIMIT_TAP, CAT_MUSIC, CAT_SE, CAT_SE_GAME, CAT_VOICE, CAT_VOICE_SYSTEM,
    CAT_VOL_AIR, CAT_VOL_EXTAP, CAT_VOL_FLICK, CAT_VOL_GUIDE, CAT_VOL_HOLD, CAT_VOL_SKILL, CAT_VOL_TAP, ChunithmAcf,
    ChunithmMixConfig, ChunithmSoundTables, DEFAULT_VOLUME_STEPS, GlobalAisac, PlayOptionTapSeRecord,
    SoundAisacRecord, SoundChRecord, SoundCueLabelRecord, SoundCueRecord, SoundCueSheetRecord, TAP_SE_SELECTOR_LABELS,
    TAP_SE_VARIANT_COUNT,
};
pub use chunithm_se::{ChunithmSeBank, SeBalance};
pub use engine::{
    Engine, UmiguriSe, Volumes, decode_audio_stereo_f32, decode_umiguri_se_stereo, mix_stereo_at, resample_to_stereo,
    write_wav_stereo_i16,
};
pub use schedule::{Action, Cue, Music, Schedule};
pub use session::{Session, Status, Step};
pub use tags::{MusicTags, read_tags};
pub use waveform::{Waveform, WaveformBucket};
