//! Which sound a gameplay event plays, and how loud the player set it.

// Rust guideline compliant 2026-12-24

use chunithm_audio::{MixSettings, SoundEffect};
use chunithm_gameplay::{Rank, SoundEvent};
use lumina_play_settings::PlaySettings;
use umiguri_audio::UmiguriSound;

/// The highest step of a volume setting.
const FULL_VOLUME: u8 = 10;

/// The sound of a gameplay event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameSound {
    /// CHUNITHM's name for the sound; [`umiguri_sound`] gives UMIGURI's.
    pub effect: SoundEffect,
    /// The step of the volume setting that applies to it, of 10.
    volume: u8,
}

impl GameSound {
    /// The sound of `event` under `settings`, or `None` for the result music, which is no effect.
    #[must_use]
    pub fn of(event: SoundEvent, settings: &PlaySettings) -> Option<Self> {
        let (effect, volume) = match event {
            SoundEvent::Guide | SoundEvent::JudgeAlert => (SoundEffect::Guide, settings.volume_guide),
            SoundEvent::Metronome => (SoundEffect::Metronome, settings.volume_guide),
            SoundEvent::SkillIn => (SoundEffect::SkillIn, settings.volume_skill),
            SoundEvent::Tap => (SoundEffect::Tap, settings.volume_tap),
            SoundEvent::ExTap => (SoundEffect::ExTap, settings.volume_extap),
            SoundEvent::Flick => (SoundEffect::Flick, settings.volume_flick),
            SoundEvent::HoldStep => (SoundEffect::HoldStep, settings.volume_slide),
            SoundEvent::SlideStep => (SoundEffect::SlideStep, settings.volume_slide),
            SoundEvent::AirUp => (SoundEffect::Air, settings.volume_air),
            SoundEvent::AirDown => (SoundEffect::AirDown, settings.volume_air),
            SoundEvent::AirHold => (SoundEffect::AirHold, settings.volume_air),
            SoundEvent::AirAction => (SoundEffect::AirAction, settings.volume_air),
            SoundEvent::AirCrush => (SoundEffect::AirCrush, settings.volume_air),
            SoundEvent::Attack => (SoundEffect::Attack, settings.volume_tap),
            SoundEvent::Miss => (SoundEffect::Miss, settings.volume_tap),
            SoundEvent::Damage => (SoundEffect::Damage, settings.volume_tap),
            SoundEvent::ResultBgmStart | SoundEvent::ResultBgmStop => return None,
            SoundEvent::ResultFullCombo => (SoundEffect::ResultFullCombo, FULL_VOLUME),
            SoundEvent::ResultPerfect => (SoundEffect::ResultPerfect, FULL_VOLUME),
            SoundEvent::ResultSuccess => (SoundEffect::ResultSuccess, FULL_VOLUME),
            SoundEvent::ResultFailed => (SoundEffect::ResultFailed, FULL_VOLUME),
            SoundEvent::ResultScore => (SoundEffect::ResultScore, FULL_VOLUME),
            SoundEvent::ResultRankS => (SoundEffect::ResultRankS, FULL_VOLUME),
            SoundEvent::ResultRankSPlus => (SoundEffect::ResultRankSPlus, FULL_VOLUME),
            SoundEvent::ResultRankSS => (SoundEffect::ResultRankSS, FULL_VOLUME),
            SoundEvent::ResultRankSSPlus => (SoundEffect::ResultRankSSPlus, FULL_VOLUME),
            SoundEvent::ResultRankSSS => (SoundEffect::ResultRankSSS, FULL_VOLUME),
            SoundEvent::ResultRankSSSPlus => (SoundEffect::ResultRankSSSPlus, FULL_VOLUME),
            SoundEvent::ResultDetail => (SoundEffect::ResultDetail, FULL_VOLUME),
            SoundEvent::ResultRatingEffect => (SoundEffect::ResultRatingEffect, FULL_VOLUME),
            SoundEvent::ResultRatingEffectRainbow => {
                (SoundEffect::ResultRatingEffectRainbow, FULL_VOLUME)
            }
            SoundEvent::ResultWindow => (SoundEffect::ResultWindow, FULL_VOLUME),
            SoundEvent::VoiceFullCombo => (SoundEffect::VoiceFullCombo, FULL_VOLUME),
            SoundEvent::VoiceAllJustice => (SoundEffect::VoiceAllJustice, FULL_VOLUME),
            SoundEvent::VoiceNewRecord => (SoundEffect::VoiceNewRecord, FULL_VOLUME),
            SoundEvent::VoiceRank(rank) => (rank_voice(rank), FULL_VOLUME),
        };
        Some(Self { effect, volume })
    }

    /// The gain of the volume setting, from 0 to 1.
    ///
    /// It applies to UMIGURI's sounds. CHUNITHM's take theirs from the game's own volume curves
    /// ([`crate::Engine::chunithm_playback_gain`]).
    #[must_use]
    pub fn setting_gain(self) -> f32 {
        f32::from(self.volume) / f32::from(FULL_VOLUME)
    }
}

const fn rank_voice(rank: Rank) -> SoundEffect {
    match rank {
        Rank::D => SoundEffect::VoiceRankD,
        Rank::C => SoundEffect::VoiceRankC,
        Rank::B => SoundEffect::VoiceRankB,
        Rank::BB => SoundEffect::VoiceRankBB,
        Rank::BBB => SoundEffect::VoiceRankBBB,
        Rank::A => SoundEffect::VoiceRankA,
        Rank::AA => SoundEffect::VoiceRankAA,
        Rank::AAA => SoundEffect::VoiceRankAAA,
        Rank::S => SoundEffect::VoiceRankS,
        Rank::SPlus => SoundEffect::VoiceRankSPlus,
        Rank::SS => SoundEffect::VoiceRankSS,
        Rank::SSPlus => SoundEffect::VoiceRankSSPlus,
        Rank::SSS => SoundEffect::VoiceRankSSS,
        Rank::SSSPlus => SoundEffect::VoiceRankSSSPlus,
    }
}

/// UMIGURI's sound for `effect`, or `None` for those only CHUNITHM has.
#[must_use]
pub const fn umiguri_sound(effect: SoundEffect) -> Option<UmiguriSound> {
    Some(match effect {
        SoundEffect::Guide => UmiguriSound::Guide,
        SoundEffect::Tap => UmiguriSound::Tap,
        SoundEffect::ExTap => UmiguriSound::ExTap,
        SoundEffect::Flick => UmiguriSound::Flick,
        SoundEffect::HoldStep => UmiguriSound::HoldStep,
        SoundEffect::SlideStep => UmiguriSound::SlideStep,
        SoundEffect::Air => UmiguriSound::Air,
        SoundEffect::AirDown => UmiguriSound::AirDown,
        SoundEffect::AirHold => UmiguriSound::AirHold,
        SoundEffect::AirAction => UmiguriSound::AirAction,
        SoundEffect::AirCrush => UmiguriSound::AirCrush,
        SoundEffect::Attack => UmiguriSound::Attack,
        SoundEffect::Miss => UmiguriSound::Miss,
        SoundEffect::Damage => UmiguriSound::Damage,
        SoundEffect::Metronome => UmiguriSound::Metronome,
        _ => return None,
    })
}

/// The volume steps and tap sound CHUNITHM's engine mixes with under `settings`.
#[must_use]
pub const fn chunithm_mix_settings(settings: &PlaySettings) -> MixSettings {
    MixSettings {
        volume_guide: settings.volume_guide,
        volume_tap: settings.volume_tap,
        volume_extap: settings.volume_extap,
        volume_slide: settings.volume_slide,
        volume_air: settings.volume_air,
        volume_flick: settings.volume_flick,
        volume_skill: settings.volume_skill,
        tap_sound_effect_kind: settings.tap_sound_effect_kind,
        pc_balance: settings.pc_sound_effect_balance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_umiguri_sound_belongs_to_one_effect() {
        let mut named: Vec<_> = SoundEffect::ALL.into_iter().filter_map(umiguri_sound).collect();
        assert_eq!(named.len(), UmiguriSound::ALL.len());
        named.sort_by_key(|sound| sound.index());
        assert_eq!(named, UmiguriSound::ALL);
    }

    #[test]
    fn a_sound_takes_its_own_volume_setting() {
        let settings = PlaySettings {
            volume_air: 3,
            ..PlaySettings::default()
        };
        let air = GameSound::of(SoundEvent::AirUp, &settings).unwrap();
        assert_eq!(air.effect, SoundEffect::Air);
        assert!((air.setting_gain() - 0.3).abs() < f32::EPSILON);
        let voice = GameSound::of(SoundEvent::VoiceRank(Rank::SSS), &settings).unwrap();
        assert_eq!(voice.effect, SoundEffect::VoiceRankSSS);
        assert!((voice.setting_gain() - 1.0).abs() < f32::EPSILON);
        assert_eq!(GameSound::of(SoundEvent::ResultBgmStart, &settings), None);
    }
}
