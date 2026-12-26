//! CHUNITHM's sound system: an installed sound bank, its voice pool and its category ducking.

// Rust guideline compliant 2026-12-24

use std::path::{Path, PathBuf};
use std::sync::Arc;

use lumina_audio::{OUTPUT_RATE, Output, Player, SoundSample, StartQueue, Track};

use crate::acf::{
    AcfConfiguration, CATEGORY_VOICE, DEFAULT_VOLUME_STEPS, MixSettings, TAP_SOUND_EFFECT_VARIANT_COUNT,
};
use crate::ducking::Ducking;
use crate::result_music::ResultMusic;
use crate::sound_bank::{
    DecodedSound, LoudnessBalance, SoundBank, VoiceLimit, playback_gain_for_cue, sound_layers,
};
use crate::sound_effect::SoundEffect;
use crate::voice_bank::{BankVoice, VoiceBankSource, VoiceLimitGroup};

/// A sound of the installed bank.
struct InstalledSound {
    /// Its place in the voice bank.
    voice: u32,
    sample: SoundSample,
    duration_ms: u32,
}

/// The sounds of one selector (`Options_Tap_Inst`), by variant.
type Variants = [Option<InstalledSound>; TAP_SOUND_EFFECT_VARIANT_COUNT];

/// Plays the sounds of CHUNITHM on its own tracks of the shared output.
pub struct SoundSystem {
    effects_track: Track,
    result_music_track: Track,
    preview_track: Track,
    clock: Arc<lumina_audio::Clock>,
    queue: Arc<StartQueue>,
    ducking: Ducking,
    /// The data folder the installed bank came from.
    source_directory: Option<PathBuf>,
    sounds: [Option<InstalledSound>; SoundEffect::COUNT],
    tap_variants: Variants,
    attack_variants: Variants,
    acf: Option<AcfConfiguration>,
    volume_steps: [f32; DEFAULT_VOLUME_STEPS.len()],
    cue_categories: [Vec<u32>; SoundEffect::COUNT],
    balance: LoudnessBalance,
    mix: MixSettings,
    result_music: Option<ResultMusic>,
    result_music_player: Option<Player>,
    music_volume: f32,
}

impl std::fmt::Debug for SoundSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SoundSystem")
            .field("source_dir", &self.source_directory)
            .field("mix", &self.mix)
            .finish_non_exhaustive()
    }
}

impl SoundSystem {
    /// A sound system without sounds, or `None` when `output` has no tracks left.
    #[must_use]
    pub fn open(output: &Output) -> Option<Self> {
        Some(Self {
            effects_track: output.track()?,
            result_music_track: output.track()?,
            preview_track: output.track()?,
            clock: output.clock(),
            queue: Arc::default(),
            ducking: Ducking::new(),
            source_directory: None,
            sounds: [const { None }; SoundEffect::COUNT],
            tap_variants: [const { None }; TAP_SOUND_EFFECT_VARIANT_COUNT],
            attack_variants: [const { None }; TAP_SOUND_EFFECT_VARIANT_COUNT],
            acf: None,
            volume_steps: DEFAULT_VOLUME_STEPS,
            cue_categories: [const { Vec::new() }; SoundEffect::COUNT],
            balance: LoudnessBalance::default(),
            mix: MixSettings::default(),
            result_music: None,
            result_music_player: None,
            music_volume: 1.0,
        })
    }

    /// Whether the installed sounds came from the data folder `directory`.
    #[must_use]
    pub fn has_sounds_from(&self, directory: &Path) -> bool {
        self.source_directory.as_deref() == Some(directory)
    }

    /// Replaces the sounds with those of `bank`, silencing what played.
    pub fn install(&mut self, bank: SoundBank) {
        let paused = self.queue.is_paused();
        self.stop_all_sounds();
        self.stop_result_music();
        self.result_music = bank.result_music.as_ref().and_then(ResultMusic::new);

        let queue = Arc::new(StartQueue::default());
        queue.set_paused(paused);
        self.queue = Arc::clone(&queue);

        let limits = SoundEffect::ALL.map(|effect| bank.voice_limits(effect).collect::<Vec<_>>());
        let mut installer = Installer {
            voices: Vec::new(),
            limits: Vec::new(),
            cue_limits: limits,
        };
        let mut sounds = bank.voices.into_iter();
        self.sounds = SoundEffect::ALL.map(|effect| {
            // `CATEGORY_SOUND_EFFECT` cues are ducked by `ReactTable[2]` (`Voice -> SE 0.90`); `CATEGORY_VOICE` cues are not.
            let ducked = !effect.is_system_voice()
                && !bank.cue_categories[effect.index()].contains(&CATEGORY_VOICE);
            installer.install(sounds.next()??, effect, ducked)
        });
        // The selector variants are tracks of the Tap and Attack cues, so they share those cues' limits.
        let mut variants = |sounds: [Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT], effect| {
            sounds.map(|sound| installer.install(sound?, effect, true))
        };
        self.tap_variants = variants(bank.tap_variants, SoundEffect::Tap);
        self.attack_variants = variants(bank.attack_variants, SoundEffect::Attack);

        let Installer {
            mut voices, limits, ..
        } = installer;
        let groups = VoiceLimitGroup::group(&mut voices, &limits);
        self.effects_track.install(
            VoiceBankSource::new(
                voices,
                queue,
                Some(Arc::clone(&self.ducking.effects)),
                Some(Arc::clone(&self.clock)),
            )
            .with_limits(groups),
        );

        self.volume_steps = bank
            .sound_tables
            .as_ref()
            .map_or(DEFAULT_VOLUME_STEPS, |tables| tables.volume_steps);
        self.acf = bank.acf;
        self.cue_categories = bank.cue_categories;
        self.balance = bank.balance;
        self.source_directory = Some(bank.source_directory);
    }

    /// Sets the player's volume steps and tap sound.
    pub fn set_mix(&mut self, mix_settings: MixSettings) {
        self.mix = mix_settings;
    }

    /// The gain `effect` plays at under the current [`MixSettings`].
    ///
    /// The `Phone_1pass` (Ch 4/5 rear speaker headphone) bus and category attenuation of
    /// `chu.acf` and `chu.acb` is in the decoded sounds already, so this is the CRI AtomEx AISAC
    /// volume curve alone: `0.0` at step 0, `1.00` at the default step 5, `1.55` at step 10.
    #[must_use]
    pub fn playback_gain(&self, effect: SoundEffect) -> f32 {
        self.playback_gain_under(effect, self.mix)
    }

    fn playback_gain_under(&self, effect: SoundEffect, mix_settings: MixSettings) -> f32 {
        let gain = playback_gain_for_cue(
            self.acf.as_ref(),
            &self.cue_categories[effect.index()],
            effect,
            mix_settings,
            &self.volume_steps,
        );
        if mix_settings.pc_balance {
            gain * self.balance.trim(effect, mix_settings.tap_sound_effect_kind)
        } else {
            gain
        }
    }

    /// What `effect` plays with tap sound `variant`: Tap and Attack follow the selector.
    fn sound(&self, effect: SoundEffect, variant: u8) -> Option<&InstalledSound> {
        let variant = usize::from(variant).min(TAP_SOUND_EFFECT_VARIANT_COUNT - 1);
        let selected = match effect {
            SoundEffect::Tap => self.tap_variants[variant].as_ref(),
            SoundEffect::Attack => self.attack_variants[variant].as_ref(),
            _ => None,
        };
        selected.or(self.sounds[effect.index()].as_ref())
    }

    /// Plays `effect` at `gain` on mixer frame `due` (0: the next frame mixed) and ducks the
    /// categories its own ones duck. `false` when the bank has no such sound.
    #[expect(clippy::must_use_candidate, reason = "a missing sound may be ignored")]
    pub fn play(&self, effect: SoundEffect, gain: f32, due: u64) -> bool {
        if gain <= 0.0 {
            return true;
        }
        let Some(sound) = self.sound(effect, self.mix.tap_sound_effect_kind) else {
            return false;
        };
        self.queue.start(sound.voice, gain, due);
        if let Some(acf) = &self.acf {
            for &category in &self.cue_categories[effect.index()] {
                for react in acf.reacts_for_source(category) {
                    self.ducking.trigger_react(react, sound.duration_ms);
                }
            }
        }
        true
    }

    /// Plays `effect` once outside the voice pool, so it is heard while playback is paused.
    /// `false` when the bank has no such sound.
    #[expect(clippy::must_use_candidate, reason = "a missing sound may be ignored")]
    pub fn preview(&self, effect: SoundEffect, master_gain: f32) -> bool {
        self.preview_under(effect, self.mix, master_gain)
    }

    /// [`SoundSystem::preview`] of the tap sound `variant` (`0..=9`), selected or not.
    #[expect(clippy::must_use_candidate, reason = "a missing sound may be ignored")]
    pub fn preview_tap(&self, variant: u8, master_gain: f32) -> bool {
        // The balance trim belongs to the variant.
        let mix_settings = MixSettings {
            tap_sound_effect_kind: variant,
            ..self.mix
        };
        self.preview_under(SoundEffect::Tap, mix_settings, master_gain)
    }

    fn preview_under(&self, effect: SoundEffect, mix_settings: MixSettings, master_gain: f32) -> bool {
        let Some(sound) = self.sound(effect, mix_settings.tap_sound_effect_kind) else {
            return false;
        };
        let gain = master_gain * self.playback_gain_under(effect, mix_settings);
        if gain > 0.0 && !sound.sample.is_empty() {
            self.preview_track.play_sample(&sound.sample, gain);
        }
        true
    }

    /// The gain CHUNITHM's ducking gives the music for each frame of the output in turn.
    pub fn music_gain(&self) -> impl FnMut() -> f32 + Send + use<> {
        self.ducking.music_gain()
    }

    /// Sets the volume of the result music.
    pub fn set_music_volume(&mut self, volume: f32) {
        self.music_volume = volume;
        if let Some(player) = &self.result_music_player {
            player.set_volume(volume);
        }
    }

    /// Loops the result music, unless it plays already or the bank has none.
    pub fn play_result_music(&mut self) {
        if self.result_music_player.is_some() {
            return;
        }
        let Some(music) = &self.result_music else {
            return;
        };
        let (player, frames) =
            Player::new(music.frames(), self.music_volume, self.ducking.music_gain());
        self.result_music_track.install(frames);
        player.play();
        self.result_music_player = Some(player);
    }

    /// Stops the result music.
    pub fn stop_result_music(&mut self) {
        if let Some(player) = self.result_music_player.take() {
            player.stop();
        }
    }

    /// Holds every sound and the result music where they are.
    pub fn pause(&self) {
        self.queue.set_paused(true);
        if let Some(player) = &self.result_music_player {
            player.pause();
        }
    }

    /// Runs the sounds and the result music on.
    pub fn resume(&self) {
        self.queue.set_paused(false);
        if let Some(player) = &self.result_music_player {
            player.play();
        }
    }

    /// Silences every sound, ends the ducking and lifts a pause of the sounds.
    pub fn stop_all_sounds(&self) {
        self.queue.stop_all();
        self.ducking.clear_all();
    }
}

/// Gathers the voices of a bank as its sounds are installed.
struct Installer {
    voices: Vec<BankVoice>,
    /// The voice limits of each of `voices`.
    limits: Vec<Vec<VoiceLimit>>,
    /// The voice limits of each sound's cue.
    cue_limits: [Vec<VoiceLimit>; SoundEffect::COUNT],
}

impl Installer {
    fn install(
        &mut self,
        sound: DecodedSound,
        effect: SoundEffect,
        ducked: bool,
    ) -> Option<InstalledSound> {
        let voice = u32::try_from(self.voices.len()).ok()?;
        self.voices
            .push(BankVoice::new(sound_layers(&sound, OUTPUT_RATE), ducked));
        self.limits.push(self.cue_limits[effect.index()].clone());
        let sample = SoundSample::new(sound.samples, sound.channels, sound.sample_rate);
        Some(InstalledSound {
            voice,
            duration_ms: sample.duration_ms(),
            sample,
        })
    }
}
