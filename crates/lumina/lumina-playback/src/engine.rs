//! The sound output with every game's engine on it.

// Rust guideline compliant 2026-12-24

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use chunithm_sound::{MixSettings, SoundBank, SoundEffect};
use lumina_audio::{MusicPlayer, Output, OutputStatistics, SamplePlayer, Track};
use umiguri_audio::UmiguriSound;

use crate::audio_file::open_audio_file;
use crate::editor_sounds::EditorSounds;

/// Place of the tap sound in the editor's sample player.
const TAP: usize = 0;
/// Place of the metronome sound in the editor's sample player.
const METRONOME: usize = 1;

/// Volumes of the three sounds, from 0 (silent) to 1 (as recorded).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volumes {
    /// The music (`PlayVolumeBGM` / 10).
    pub music: f32,
    /// The tap sound (`PlayVolumeNote` / 10).
    pub tap: f32,
    /// The metronome (`PlayVolumeMet` / 10).
    pub metronome: f32,
}

/// Plays the music, the editor's sounds and those of the games.
#[derive(Debug)]
pub struct Engine {
    /// The output device; `None` when there is none, which leaves everything silent.
    output: Option<Arc<Output>>,
    volumes: Volumes,
    editor_sounds: EditorSounds,
    /// The editor's tap and metronome during playback.
    editor_player: Option<SamplePlayer>,
    /// Plays the editor's sounds on request, also while playback is paused.
    preview_track: Option<Track>,
    music: MusicPlayer,
    umiguri: Option<umiguri_audio::SoundSystem>,
    chunithm: Option<chunithm_sound::SoundSystem>,
}

impl Engine {
    /// Opens the engine on the output every game shares. Without a device it works and stays
    /// silent.
    #[must_use]
    pub fn open(volumes: Volumes) -> Self {
        let editor_sounds = EditorSounds::load();
        let output = Output::shared();
        let device = output.as_deref();
        let mut chunithm = device.and_then(chunithm_sound::SoundSystem::open);
        if let Some(chunithm) = &mut chunithm {
            chunithm.set_music_volume(volumes.music);
        }
        Self {
            editor_player: device.and_then(|output| {
                SamplePlayer::install(output, [&editor_sounds.tap, &editor_sounds.metronome])
            }),
            preview_track: device.and_then(Output::track),
            umiguri: device.and_then(|output| {
                umiguri_audio::SoundSystem::open(output, &editor_sounds.umiguri_stand_ins())
            }),
            chunithm,
            music: MusicPlayer::new(output.clone(), open_audio_file, volumes.music),
            editor_sounds,
            volumes,
            output,
        }
    }

    /// Whether there is an output device.
    #[must_use]
    pub const fn has_output(&self) -> bool {
        self.output.is_some()
    }

    /// Native backend, callback size and accumulated diagnostics of the output.
    #[must_use]
    pub fn output_statistics(&self) -> Option<OutputStatistics> {
        self.output.as_ref().map(|output| output.statistics())
    }

    /// Sets the volumes, as after the Preferences dialog (`FUN_14000b250`).
    pub fn set_volumes(&mut self, volumes: Volumes) {
        self.volumes = volumes;
        self.music.set_volume(volumes.music);
        if let Some(chunithm) = &mut self.chunithm {
            chunithm.set_music_volume(volumes.music);
        }
    }

    /// The mixer frame a sound due at `when` starts on; 0 starts it on the next frame mixed.
    ///
    /// A timed start lands one render quantum after `when` on the exact frame, so sounds keep
    /// their spacing to each other and to the music whatever the callback boundaries: two
    /// requested 8.3 ms apart play exactly 400 frames apart.
    fn due(&self, when: Option<Instant>) -> u64 {
        when.zip(self.output.as_ref())
            .map_or(0, |(when, output)| output.clock().due(when))
    }

    fn play_editor_sound(&self, sound: usize, volume: f32, when: Option<Instant>) {
        if let Some(player) = &self.editor_player {
            player.play(sound, volume, self.due(when));
        }
    }

    /// Plays the editor's tap sound for the moment `when`, or at once for `None`.
    pub fn tap_at(&self, when: Option<Instant>) {
        self.play_editor_sound(TAP, self.volumes.tap, when);
    }

    /// Plays the editor's metronome for the moment `when`, or at once for `None`.
    pub fn metronome_at(&self, when: Option<Instant>) {
        self.play_editor_sound(METRONOME, self.volumes.metronome, when);
    }

    /// Plays the editor's tap sound once, also while playback is paused.
    pub fn preview_tap(&self) {
        if let Some(track) = &self.preview_track
            && self.volumes.tap > 0.0
        {
            track.play_sample(&self.editor_sounds.tap, self.volumes.tap);
        }
    }

    /// Plays the editor's metronome once, also while playback is paused.
    pub fn preview_metronome(&self) {
        if let Some(track) = &self.preview_track
            && self.volumes.metronome > 0.0
        {
            track.play_sample(&self.editor_sounds.metronome, self.volumes.metronome);
        }
    }

    /// Plays a sound of UMIGURI at `gain` for the moment `when`, or at once for `None`.
    pub fn play_umiguri_sound_at(&self, sound: UmiguriSound, gain: f32, when: Option<Instant>) {
        if let Some(umiguri) = &self.umiguri {
            umiguri.play(sound, gain, self.due(when));
        }
    }

    /// Whether CHUNITHM's sounds from the data folder `folder` are installed.
    #[must_use]
    pub fn has_chunithm_sounds_from(&self, folder: &Path) -> bool {
        self.chunithm
            .as_ref()
            .is_some_and(|chunithm| chunithm.has_sounds_from(folder))
    }

    /// Replaces CHUNITHM's sounds with those of `bank`.
    pub fn install_chunithm_sounds(&mut self, bank: SoundBank) {
        if let Some(chunithm) = &mut self.chunithm {
            chunithm.install(bank);
        }
    }

    /// Sets the volume steps and the tap sound CHUNITHM's engine mixes with.
    pub fn set_chunithm_mix(&mut self, mix_settings: MixSettings) {
        if let Some(chunithm) = &mut self.chunithm {
            chunithm.set_mix(mix_settings);
        }
    }

    /// The gain CHUNITHM's volume curves give `effect` under the mix settings: 1 at the default
    /// step, 0 without an output.
    #[must_use]
    pub fn chunithm_playback_gain(&self, effect: SoundEffect) -> f32 {
        self.chunithm
            .as_ref()
            .map_or(0.0, |chunithm| chunithm.playback_gain(effect))
    }

    /// Plays a sound of CHUNITHM at `gain` for the moment `when`, such as the time of the game
    /// frame that judged a note, or at once for `None`. A sound the game data lacks stays silent.
    pub fn play_chunithm_sound_at(&self, effect: SoundEffect, gain: f32, when: Option<Instant>) {
        if let Some(chunithm) = &self.chunithm {
            chunithm.play(effect, gain, self.due(when));
        }
    }

    /// Plays a sound of CHUNITHM once, also while playback is paused.
    pub fn preview_chunithm_sound(&self, effect: SoundEffect, master_gain: f32) {
        if let Some(chunithm) = &self.chunithm {
            chunithm.preview(effect, master_gain);
        }
    }

    /// Plays CHUNITHM's selectable tap sound `variant` once, also while playback is paused.
    pub fn preview_chunithm_tap_sound(&self, variant: u8, master_gain: f32) {
        if let Some(chunithm) = &self.chunithm {
            chunithm.preview_tap(variant, master_gain);
        }
    }

    /// Starts the looping music of CHUNITHM's result screen, unless it plays already.
    pub fn play_result_music(&mut self) {
        if let Some(chunithm) = &mut self.chunithm {
            chunithm.play_result_music();
        }
    }

    /// Stops the music of the result screen.
    pub fn stop_result_music(&mut self) {
        if let Some(chunithm) = &mut self.chunithm {
            chunithm.stop_result_music();
        }
    }

    /// Stops everything and makes `path` the music, giving its length in seconds, or `None` when
    /// there is no music or it cannot be opened (`FUN_14000a5a0`).
    ///
    /// The music is kept between playbacks while the path stays the same, as Margrete keeps its
    /// stream.
    pub fn load_music(&mut self, path: Option<&Path>) -> Option<f64> {
        self.stop_music();
        self.music.load(path)
    }

    /// Length in seconds of the loaded music, if any.
    #[must_use]
    pub fn music_length(&self) -> Option<f64> {
        self.music.length()
    }

    /// Gets the music ready to play from `position` seconds at `speed` times its rate, silent
    /// until [`Engine::play_music`].
    ///
    /// CHUNITHM's engine lowers the music under some of its sounds, so it is asked for the gain.
    pub fn prepare_music(&mut self, position: f64, speed: f32) {
        match &self.chunithm {
            Some(chunithm) => self.music.prepare(position, speed, chunithm.music_gain()),
            None => self.music.prepare(position, speed, || 1.0),
        }
    }

    /// Starts the prepared music.
    pub fn play_music(&self) {
        self.music.play();
    }

    /// Whole milliseconds of the prepared music played so far, as the game reads its music
    /// position; `None` when no music is prepared or it has ended.
    #[must_use]
    pub fn music_progress_ms(&self) -> Option<u64> {
        self.music.position_ms()
    }

    /// Holds the music and every sound exactly where they are.
    pub fn pause_playback(&self) {
        self.music.pause();
        if let Some(player) = &self.editor_player {
            player.set_paused(true);
        }
        if let Some(umiguri) = &self.umiguri {
            umiguri.set_paused(true);
        }
        if let Some(chunithm) = &self.chunithm {
            chunithm.pause();
        }
    }

    /// Runs on what [`Engine::pause_playback`] held.
    ///
    /// The music only runs on if [`Engine::play_music`] had started it, so a pause before the
    /// chart's start never starts it early.
    pub fn resume_playback(&self) {
        if let Some(player) = &self.editor_player {
            player.set_paused(false);
        }
        if let Some(umiguri) = &self.umiguri {
            umiguri.set_paused(false);
        }
        if let Some(chunithm) = &self.chunithm {
            chunithm.resume();
        }
        self.music.resume();
    }

    /// Cuts off every sound effect and lifts a pause on them.
    pub fn stop_all_sounds(&self) {
        if let Some(player) = &self.editor_player {
            player.stop_all();
        }
        if let Some(umiguri) = &self.umiguri {
            umiguri.stop_all();
        }
        if let Some(chunithm) = &self.chunithm {
            chunithm.stop_all_sounds();
        }
    }

    /// Stops the music, the music of the result screen and every sound.
    pub fn stop_music(&mut self) {
        self.music.stop();
        self.stop_result_music();
        self.stop_all_sounds();
    }
}
