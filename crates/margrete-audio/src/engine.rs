//! The sound output: the tap sound, the metronome and the music, in place of BASS.
//!
//! Margrete loads `data\tap.wav` and `data\met2.wav` from its program folder as BASS samples
//! with one channel each (`FUN_1400bd390`), so that playing one again restarts it, and opens
//! the music as a stream (`FUN_14000a5a0`). Anything that cannot be opened plays nothing, as a
//! BASS handle of 0 does. The port does the same with rodio: each sample is a [`Voice`] that
//! stays in the output's mixer and starts over when told to, without waiting on the audio
//! thread, and the music is a [`Player`] made anew for each playback.

// Rust guideline compliant 2026-10-09

use std::f32::consts::TAU;
use std::fs::File;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use rodio::{ChannelCount, Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, SampleRate, Source};

/// The tap sound, in the `data` folder of the program.
const TAP_SAMPLE: &str = "tap.wav";
/// The metronome's sound.
const METRONOME_SAMPLE: &str = "met2.wav";
/// The folder of the samples.
const DATA_FOLDER: &str = "data";
/// Sample rate of the built-in synthesized hitsound and metronome fallback voices.
const SYNTH_RATE: u32 = 44_100;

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

/// UMIGURI gameplay sound effects (loaded from embedded real UMIGURI WAV samples).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UmiguriSe {
    Guide,
    Tap,
    ExTap,
    Flick,
    SlideStep,
    Air,
    AirDown,
    AirAction,
    AirCrush,
    Attack,
    Miss,
    Damage,
}

impl UmiguriSe {
    const COUNT: usize = 12;

    const ALL: [Self; Self::COUNT] = [
        Self::Guide,
        Self::Tap,
        Self::ExTap,
        Self::Flick,
        Self::SlideStep,
        Self::Air,
        Self::AirDown,
        Self::AirAction,
        Self::AirCrush,
        Self::Attack,
        Self::Miss,
        Self::Damage,
    ];

    const fn index(self) -> usize {
        self as usize
    }

    const fn embedded_wav(self) -> &'static [u8] {
        match self {
            Self::Guide => include_bytes!("../assets/umiguri_se/Guide.wav"),
            Self::Tap => include_bytes!("../assets/umiguri_se/Tap_default.wav"),
            Self::ExTap => include_bytes!("../assets/umiguri_se/ExTap.wav"),
            Self::Flick => include_bytes!("../assets/umiguri_se/Flick.wav"),
            Self::SlideStep => include_bytes!("../assets/umiguri_se/SlideStep.wav"),
            Self::Air => include_bytes!("../assets/umiguri_se/Air.wav"),
            Self::AirDown => include_bytes!("../assets/umiguri_se/AirDown.wav"),
            Self::AirAction => include_bytes!("../assets/umiguri_se/AirAction.wav"),
            Self::AirCrush => include_bytes!("../assets/umiguri_se/AirCrush.wav"),
            Self::Attack => include_bytes!("../assets/umiguri_se/Attack.wav"),
            Self::Miss => include_bytes!("../assets/umiguri_se/Miss.wav"),
            Self::Damage => include_bytes!("../assets/umiguri_se/Damage.wav"),
        }
    }
}

/// The music of a chart, opened once and played from a position.
struct LoadedMusic {
    path: PathBuf,
    length: f64,
    player: Option<Player>,
}

/// The sound output and the sounds playback uses.
pub struct Engine {
    /// The output device; `None` when there is none, which leaves everything silent.
    output: Option<MixerDeviceSink>,
    tap: Option<Voice>,
    metronome: Option<Voice>,
    /// Accented downbeat voice used by the built-in synthesized metronome fallback.
    metronome_accent: Option<Voice>,
    /// Synthesized voices for UMIGURI gameplay sound effects.
    umiguri_se: [Option<Voice>; UmiguriSe::COUNT],
    music: Option<LoadedMusic>,
    music_volume: f32,
}

impl std::fmt::Debug for LoadedMusic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadedMusic")
            .field("path", &self.path)
            .field("length", &self.length)
            .field("playing", &self.player.is_some())
            .finish()
    }
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Engine")
            .field("output", &self.output.is_some())
            .field("tap", &self.tap)
            .field("metronome", &self.metronome)
            .field("music", &self.music)
            .finish_non_exhaustive()
    }
}

impl Engine {
    /// Opens the default output and the samples in the `data` folder of `program_dir`, falling
    /// back to built-in synthesized hitsound and metronome voices when `data/tap.wav` or
    /// `data/met2.wav` is absent.
    ///
    /// Without an output device the engine still works and plays silently.
    #[must_use]
    pub fn open(program_dir: &Path, volumes: Volumes) -> Self {
        let output = DeviceSinkBuilder::open_default_sink().ok().map(|mut output| {
            output.log_on_drop(false);
            output
        });
        let data = program_dir.join(DATA_FOLDER);
        let bank_starts = Arc::new(AtomicU64::new(0));
        let mut bank_voices: Vec<BankVoice> = Vec::new();
        let mut attach = |mut voice: Voice| {
            output.is_some().then(|| {
                voice.state = Arc::new(VoiceState {
                    starts: AtomicU64::new(0),
                    volume: AtomicU32::new(voice.state.volume.load(Ordering::Relaxed)),
                    bank_starts: Some(Arc::clone(&bank_starts)),
                });
                bank_voices.push(BankVoice::from_voice(&voice));
                voice
            })
        };
        let tap = output.as_ref().and_then(|_| {
            let loaded = Voice::load(&data.join(TAP_SAMPLE), volumes.tap)
                .unwrap_or_else(|| Voice::from_mono(synthesize_tap(), SYNTH_RATE, volumes.tap));
            attach(loaded)
        });
        let (metronome, metronome_accent) = if output.is_some() {
            if let Some(loaded) = Voice::load(&data.join(METRONOME_SAMPLE), volumes.metronome) {
                (attach(loaded), None)
            } else {
                let beat = attach(Voice::from_mono(synthesize_metronome(false), SYNTH_RATE, volumes.metronome));
                let accent = attach(Voice::from_mono(synthesize_metronome(true), SYNTH_RATE, volumes.metronome));
                (beat, accent)
            }
        } else {
            (None, None)
        };
        let tap_path = data.join(TAP_SAMPLE);
        let umiguri_se = if output.is_some() {
            UmiguriSe::ALL.map(|kind| {
                attach(load_umiguri_se_voice_shared(kind, tap.as_ref(), &tap_path, 0.0))
            })
        } else {
            [const { None }; UmiguriSe::COUNT]
        };
        if let Some(output) = output.as_ref()
            && !bank_voices.is_empty()
        {
            output.mixer().add(VoiceBankSource::new(bank_voices, bank_starts));
        }
        Self { output, tap, metronome, metronome_accent, umiguri_se, music: None, music_volume: volumes.music }
    }

    /// Whether there is an output device.
    #[must_use]
    pub fn has_output(&self) -> bool {
        self.output.is_some()
    }

    /// Sets the volumes, as after the Preferences dialog (`FUN_14000b250`).
    pub fn set_volumes(&mut self, volumes: Volumes) {
        if let Some(tap) = &self.tap {
            tap.set_volume(volumes.tap);
        }
        if let Some(metronome) = &self.metronome {
            metronome.set_volume(volumes.metronome);
        }
        if let Some(accent) = &self.metronome_accent {
            accent.set_volume(volumes.metronome);
        }
        self.music_volume = volumes.music;
        if let Some(player) = self.music.as_ref().and_then(|music| music.player.as_ref()) {
            player.set_volume(volumes.music);
        }
    }

    /// Plays the tap sound from its start.
    pub fn tap(&self) {
        if let Some(tap) = &self.tap {
            tap.restart();
        }
    }

    /// Plays the metronome's sound from its start.
    pub fn metronome(&self) {
        self.metronome_beat(false);
    }

    /// Plays the metronome's sound, using the downbeat accent when `accent` is true and the
    /// built-in synthesized metronome is active.
    pub fn metronome_beat(&self, accent: bool) {
        let voice = if accent { self.metronome_accent.as_ref().or(self.metronome.as_ref()) } else { self.metronome.as_ref() };
        if let Some(voice) = voice {
            voice.restart();
        }
    }

    /// Plays a UMIGURI gameplay sound effect at linear amplitude `gain` (`0.0..=1.0`).
    pub fn play_umiguri_se(&self, kind: UmiguriSe, gain: f32) {
        if gain <= 0.0 {
            return;
        }
        if let Some(voice) = &self.umiguri_se[kind.index()] {
            voice.set_volume(gain);
            voice.restart();
        }
    }

    /// Stops the music and makes `path` the music, giving its length in seconds, or `None`
    /// when there is no music or it cannot be opened (`FUN_14000a5a0`).
    ///
    /// The music is kept between playbacks while the path stays the same, as Margrete keeps
    /// its stream.
    pub fn load_music(&mut self, path: Option<&Path>) -> Option<f64> {
        self.stop_music();
        let Some(path) = path else {
            self.music = None;
            return None;
        };
        if self.music.as_ref().is_none_or(|music| music.path != path) {
            self.music = music_length(path).map(|length| LoadedMusic { path: path.to_owned(), length, player: None });
        }
        self.music.as_ref().map(|music| music.length)
    }

    /// Gets the music ready to play from `position` seconds at `speed` times its rate, paused
    /// until [`Engine::play_music`].
    ///
    /// A speed of 0 plays at the normal rate, as a BASS frequency of 0 does.
    pub fn prepare_music(&mut self, position: f64, speed: f32) {
        let (Some(output), Some(music)) = (&self.output, &mut self.music) else { return };
        let Some(mut decoder) = open(&music.path) else { return };
        // A position BASS cannot set leaves the stream at its start; so does a failed seek.
        if decoder.try_seek(Duration::from_secs_f64(position.max(0.0))).is_err() {
            let Some(fresh) = open(&music.path) else { return };
            decoder = fresh;
        }
        let player = Player::connect_new(output.mixer());
        player.pause();
        player.set_volume(self.music_volume);
        player.set_speed(if speed == 0.0 { 1.0 } else { speed });
        player.append(decoder);
        music.player = Some(player);
    }

    /// Starts the prepared music.
    pub fn play_music(&self) {
        if let Some(player) = self.music.as_ref().and_then(|music| music.player.as_ref()) {
            player.play();
        }
    }

    /// Stops the music.
    pub fn stop_music(&mut self) {
        if let Some(player) = self.music.as_mut().and_then(|music| music.player.take()) {
            player.stop();
        }
    }
}

/// The decoder of the audio file at `path`.
pub(crate) fn open(path: &Path) -> Option<Decoder<std::io::BufReader<File>>> {
    Decoder::try_from(File::open(path).ok()?).ok()
}

/// The length of the audio at `path` in seconds: from its header when it has one, or by
/// decoding it all, as BASS does with `BASS_STREAM_PRESCAN`.
fn music_length(path: &Path) -> Option<f64> {
    let decoder = open(path)?;
    if let Some(length) = decoder.total_duration() {
        return Some(length.as_secs_f64());
    }
    let channels = f64::from(decoder.channels().get());
    let rate = f64::from(decoder.sample_rate().get());
    #[expect(clippy::cast_precision_loss, reason = "a song has far fewer than 2^52 samples")]
    let samples = decoder.count() as f64;
    Some(samples / channels / rate)
}

/// What a [`Voice`] and its source share.
#[derive(Debug)]
struct VoiceState {
    /// How many times the sound was started; the source starts over when it changes.
    starts: AtomicU64,
    /// The volume, as the bits of an `f32`.
    volume: AtomicU32,
    /// Optional shared bank counter incremented on restart so [`VoiceBankSource`] can sleep when idle.
    bank_starts: Option<Arc<AtomicU64>>,
}

/// A sound that plays from its start each time it is started, cutting itself off.
#[derive(Debug)]
struct Voice {
    samples: Arc<[f32]>,
    channels: ChannelCount,
    rate: SampleRate,
    state: Arc<VoiceState>,
}

impl Voice {
    /// The sound in the file at `path`, decoded, or `None` when it cannot be read.
    fn load(path: &Path, volume: f32) -> Option<Self> {
        let decoder = open(path)?;
        let (channels, rate) = (decoder.channels(), decoder.sample_rate());
        let samples: Arc<[f32]> = decoder.collect();
        let state = Arc::new(VoiceState {
            starts: AtomicU64::new(0),
            volume: AtomicU32::new(volume.to_bits()),
            bank_starts: None,
        });
        Some(Self { samples, channels, rate, state })
    }

    /// Shares decoded PCM buffers with an existing voice under a fresh trigger/volume state.
    fn clone_shared(&self, volume: f32) -> Self {
        Self {
            samples: Arc::clone(&self.samples),
            channels: self.channels,
            rate: self.rate,
            state: Arc::new(VoiceState {
                starts: AtomicU64::new(0),
                volume: AtomicU32::new(volume.to_bits()),
                bank_starts: None,
            }),
        }
    }

    /// Decodes an in-memory WAV byte slice (such as an embedded UMIGURI hitsound).
    /// Returns `None` if the WAV cannot be decoded or is a near-silent placeholder stub.
    fn from_wav_bytes(bytes: &'static [u8], volume: f32) -> Option<Self> {
        let decoder = Decoder::try_from(std::io::Cursor::new(bytes)).ok()?;
        let (channels, rate) = (decoder.channels(), decoder.sample_rate());
        let samples: Arc<[f32]> = decoder.collect();
        let peak = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        if peak <= 0.01 {
            return None;
        }
        let state = Arc::new(VoiceState {
            starts: AtomicU64::new(0),
            volume: AtomicU32::new(volume.to_bits()),
            bank_starts: None,
        });
        Some(Self { samples, channels, rate, state })
    }

    /// A mono voice built from in-memory PCM samples.
    fn from_mono(samples: Vec<f32>, rate: u32, volume: f32) -> Self {
        let state = Arc::new(VoiceState {
            starts: AtomicU64::new(0),
            volume: AtomicU32::new(volume.to_bits()),
            bank_starts: None,
        });
        Self {
            samples: samples.into(),
            channels: NonZero::new(1).expect("1 channel"),
            rate: NonZero::new(rate).expect("non-zero sample rate"),
            state,
        }
    }

    /// The endless source to add to the mixer: silence until the sound is started.
    #[cfg_attr(not(test), expect(dead_code, reason = "used by unit tests; Engine mixes via VoiceBankSource"))]
    fn source(&self) -> VoiceSource {
        let starts = self.state.starts.load(Ordering::Relaxed);
        VoiceSource {
            samples: Arc::clone(&self.samples),
            channels: self.channels,
            rate: self.rate,
            state: Arc::clone(&self.state),
            starts,
            at: self.samples.len(),
        }
    }

    fn restart(&self) {
        self.state.starts.fetch_add(1, Ordering::Relaxed);
        if let Some(bank) = &self.state.bank_starts {
            bank.fetch_add(1, Ordering::Release);
        }
    }

    fn set_volume(&self, volume: f32) {
        self.state.volume.store(volume.to_bits(), Ordering::Relaxed);
    }
}

/// One voice pre-converted to interleaved stereo at [`SYNTH_RATE`] inside [`VoiceBankSource`].
struct BankVoice {
    /// Interleaved stereo samples at [`SYNTH_RATE`].
    stereo: Box<[f32]>,
    state: Arc<VoiceState>,
    starts: u64,
    at: usize,
    vol: f32,
}

impl BankVoice {
    fn from_voice(voice: &Voice) -> Self {
        let src_ch = usize::from(voice.channels.get()).max(1);
        let src_rate = voice.rate.get();
        let src_frames = voice.samples.len() / src_ch;
        let stereo: Box<[f32]> = if src_frames == 0 {
            Box::new([])
        } else if src_rate == SYNTH_RATE {
            let mut out = Vec::with_capacity(src_frames * 2);
            if src_ch == 1 {
                for &s in &*voice.samples {
                    out.push(s);
                    out.push(s);
                }
            } else {
                for frame in voice.samples.chunks_exact(src_ch) {
                    out.push(frame[0]);
                    out.push(frame[1]);
                }
            }
            out.into_boxed_slice()
        } else {
            let dst_frames = ((src_frames as u64 * u64::from(SYNTH_RATE)) / u64::from(src_rate)).max(1) as usize;
            let step = f64::from(src_rate) / f64::from(SYNTH_RATE);
            let mut out = Vec::with_capacity(dst_frames * 2);
            for i in 0..dst_frames {
                #[expect(clippy::cast_precision_loss, reason = "voice samples are short sound effects well under 2^52")]
                let pos = i as f64 * step;
                #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "bounded by src_frames")]
                let i0 = (pos as usize).min(src_frames - 1);
                let i1 = (i0 + 1).min(src_frames - 1);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_precision_loss,
                    reason = "fractional interpolation weight in 0..1 for short sound effects"
                )]
                let frac = (pos - i0 as f64) as f32;
                let l0 = voice.samples[i0 * src_ch];
                let l1 = voice.samples[i1 * src_ch];
                let r0 = voice.samples[i0 * src_ch + usize::from(src_ch > 1)];
                let r1 = voice.samples[i1 * src_ch + usize::from(src_ch > 1)];
                out.push(l0 + (l1 - l0) * frac);
                out.push(r0 + (r1 - r0) * frac);
            }
            out.into_boxed_slice()
        };
        let len = stereo.len();
        Self {
            stereo,
            state: Arc::clone(&voice.state),
            starts: voice.state.starts.load(Ordering::Relaxed),
            at: len,
            vol: f32::from_bits(voice.state.volume.load(Ordering::Relaxed)),
        }
    }
}

/// Mixes all SE voices into a single stereo [`Source`], skipping idle voices in $O(1)$ so the
/// audio callback thread does not poll and resample 15 silent streams every sample.
struct VoiceBankSource {
    voices: Vec<BankVoice>,
    bank_starts: Arc<AtomicU64>,
    last_bank_starts: u64,
    /// Bitmask of voices currently producing audio (up to 32 voices).
    active_mask: u32,
    /// Pending right-channel sample for the current stereo frame.
    pending_r: Option<f32>,
}

impl VoiceBankSource {
    fn new(voices: Vec<BankVoice>, bank_starts: Arc<AtomicU64>) -> Self {
        let last_bank_starts = bank_starts.load(Ordering::Acquire);
        Self { voices, bank_starts, last_bank_starts, active_mask: 0, pending_r: None }
    }
}

impl Iterator for VoiceBankSource {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.pending_r.take() {
            return Some(r);
        }
        let bank_now = self.bank_starts.load(Ordering::Acquire);
        if bank_now != self.last_bank_starts {
            self.last_bank_starts = bank_now;
            for (i, v) in self.voices.iter_mut().enumerate() {
                let s = v.state.starts.load(Ordering::Relaxed);
                if s != v.starts {
                    v.starts = s;
                    v.at = 0;
                    v.vol = f32::from_bits(v.state.volume.load(Ordering::Relaxed));
                    if v.stereo.len() >= 2 && i < 32 {
                        self.active_mask |= 1u32 << i;
                    }
                }
            }
        }
        if self.active_mask == 0 {
            self.pending_r = Some(0.0);
            return Some(0.0);
        }
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        let mut mask = self.active_mask;
        while mask != 0 {
            let i = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            let v = &mut self.voices[i];
            if v.at + 1 < v.stereo.len() {
                let vol = v.vol;
                l += v.stereo[v.at] * vol;
                r += v.stereo[v.at + 1] * vol;
                v.at += 2;
                if v.at + 1 >= v.stereo.len() {
                    self.active_mask &= !(1u32 << i);
                }
            } else {
                self.active_mask &= !(1u32 << i);
            }
        }
        self.pending_r = Some(r);
        Some(l)
    }
}

impl Source for VoiceBankSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::new(2).expect("stereo")
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(SYNTH_RATE).expect("non-zero sample rate")
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// The samples of a [`Voice`] as the mixer reads them.
#[derive(Debug)]
struct VoiceSource {
    samples: Arc<[f32]>,
    channels: ChannelCount,
    rate: SampleRate,
    state: Arc<VoiceState>,
    /// The start count this source last saw.
    starts: u64,
    /// The next sample; the length of the samples when the sound is over.
    at: usize,
}

impl Iterator for VoiceSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        // Start over only between frames, so the channels stay in step.
        if self.at.is_multiple_of(usize::from(self.channels.get())) {
            let starts = self.state.starts.load(Ordering::Relaxed);
            if starts != self.starts {
                self.starts = starts;
                self.at = 0;
            }
        }
        let Some(&sample) = self.samples.get(self.at) else { return Some(0.0) };
        self.at += 1;
        Some(sample * f32::from_bits(self.state.volume.load(Ordering::Relaxed)))
    }
}

impl Source for VoiceSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Normalizes `samples` so their peak magnitude equals `peak` (leaving all-zero buffers alone).
fn normalize_peak(samples: &mut [f32], peak: f32) {
    let max = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
    if max > 1e-6 {
        let gain = peak / max;
        for sample in samples {
            *sample *= gain;
        }
    }
}

/// Built-in crisp rhythm-game hitsound (tambourine/clap transient, 65 ms at [`SYNTH_RATE`]).
///
/// Used automatically when `data/tap.wav` is not present alongside the program.
fn synthesize_tap() -> Vec<f32> {
    const DURATION_MS: usize = 65;
    let len = (SYNTH_RATE as usize * DURATION_MS) / 1000;
    #[expect(clippy::cast_precision_loss, reason = "44100 fits exactly in f32")]
    let sr = SYNTH_RATE as f32;
    let mut samples = Vec::with_capacity(len);
    let mut seed: u32 = 0x51a7_9e3d;
    let mut hp_prev_in = 0.0_f32;
    let mut hp_prev_out = 0.0_f32;
    let mut lp_prev = 0.0_f32;
    let mut phase = 0.0_f32;
    for i in 0..len {
        #[expect(clippy::cast_precision_loss, reason = "sample index < 3000 fits exactly in f32")]
        let t = i as f32 / sr;
        let attack = (t / 0.0004).min(1.0);
        #[expect(clippy::cast_precision_loss, reason = "tail length <= 88 fits exactly in f32")]
        let tail = if i + 88 > len { (len - i) as f32 / 88.0 } else { 1.0 };

        // Pitch-swept percussive tick body (3200 Hz -> 1150 Hz) + bright harmonic ping.
        let freq = 1150.0 + 2050.0 * (-t / 0.005).exp();
        phase += TAU * freq / sr;
        let body = phase.sin() * (-t / 0.0085).exp() * 0.45 + (TAU * 2450.0 * t).sin() * (-t / 0.014).exp() * 0.22;

        // Deterministic xorshift32 noise band-passed into bright tambourine/clap shimmer.
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        #[expect(clippy::cast_precision_loss, reason = "pseudo-random noise source")]
        let white = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let hp = 0.72 * (hp_prev_out + white - hp_prev_in);
        hp_prev_in = white;
        hp_prev_out = hp;
        let bp = lp_prev + 0.55 * (hp - lp_prev);
        lp_prev = bp;
        let shimmer_env = (-t / 0.020).exp() * 0.55 + (-((t - 0.0045) / 0.003).powi(2)).exp() * 0.25;

        samples.push((body + bp * shimmer_env) * attack * tail);
    }
    normalize_peak(&mut samples, 0.85);
    samples
}

/// Built-in crisp woodblock metronome tick (45 ms at [`SYNTH_RATE`]).
///
/// `accent` plays a brighter downbeat (beat 1 of each bar); non-accent plays a lower tick.
/// Used automatically when `data/met2.wav` is not present alongside the program.
fn synthesize_metronome(accent: bool) -> Vec<f32> {
    const DURATION_MS: usize = 45;
    let len = (SYNTH_RATE as usize * DURATION_MS) / 1000;
    #[expect(clippy::cast_precision_loss, reason = "44100 fits exactly in f32")]
    let sr = SYNTH_RATE as f32;
    let base_hz = if accent { 1560.0_f32 } else { 1040.0_f32 };
    let overtone_hz = base_hz * 2.75;
    let mut samples = Vec::with_capacity(len);
    for i in 0..len {
        #[expect(clippy::cast_precision_loss, reason = "sample index < 2000 fits exactly in f32")]
        let t = i as f32 / sr;
        let attack = (t / 0.0003).min(1.0);
        #[expect(clippy::cast_precision_loss, reason = "tail length <= 64 fits exactly in f32")]
        let tail = if i + 64 > len { (len - i) as f32 / 64.0 } else { 1.0 };
        let body = (TAU * base_hz * t).sin() * (-t / 0.010).exp();
        let wood = (TAU * overtone_hz * t).sin() * (-t / 0.004).exp() * 0.35;
        let click = (TAU * (base_hz * 4.2) * t).sin() * (-t / 0.0018).exp() * 0.40;
        samples.push((body + wood + click) * attack * tail);
    }
    normalize_peak(&mut samples, 0.85);
    samples
}

/// Loads a UMIGURI gameplay SE voice from its embedded WAV, falling back to a shared copy of the
/// editor's `tap` voice for AIR sound effects (avoiding redundant `tap.wav` decodes) or synthesis
/// when the shipped WAV is a silent placeholder stub (e.g. `ExTap.wav` in UMIGURI NEXT).
fn load_umiguri_se_voice_shared(kind: UmiguriSe, shared_tap: Option<&Voice>, editor_tap_path: &Path, volume: f32) -> Voice {
    if let Some(voice) = Voice::from_wav_bytes(kind.embedded_wav(), volume) {
        return voice;
    }
    if matches!(kind, UmiguriSe::Air | UmiguriSe::AirDown | UmiguriSe::AirAction | UmiguriSe::AirCrush) {
        if let Some(tap) = shared_tap {
            return tap.clone_shared(volume);
        }
        if let Some(voice) = Voice::load(editor_tap_path, volume) {
            return voice;
        }
        return Voice::from_mono(synthesize_tap(), SYNTH_RATE, volume);
    }
    Voice::from_mono(synthesize_umiguri_se(kind), SYNTH_RATE, volume)
}

#[cfg(test)]
fn load_umiguri_se_voice(kind: UmiguriSe, editor_tap_path: &Path, volume: f32) -> Voice {
    load_umiguri_se_voice_shared(kind, None, editor_tap_path, volume)
}

/// Synthesizes a distinct, crisp UMIGURI gameplay SE waveform at [`SYNTH_RATE`].
fn synthesize_umiguri_se(kind: UmiguriSe) -> Vec<f32> {
    let duration_ms = match kind {
        UmiguriSe::Guide | UmiguriSe::SlideStep => 30,
        UmiguriSe::Tap | UmiguriSe::Attack | UmiguriSe::Miss => 55,
        UmiguriSe::Flick | UmiguriSe::Air | UmiguriSe::AirDown | UmiguriSe::Damage => 80,
        UmiguriSe::ExTap | UmiguriSe::AirAction | UmiguriSe::AirCrush => 110,
    };
    let len = (SYNTH_RATE as usize * duration_ms) / 1000;
    #[expect(clippy::cast_precision_loss, reason = "44100 fits exactly in f32")]
    let sr = SYNTH_RATE as f32;
    let mut samples = Vec::with_capacity(len);
    let mut seed: u32 = 0x9e37_79b9 ^ (kind.index() as u32).wrapping_mul(0x85eb_ca6b);
    let mut phase = 0.0_f32;
    for i in 0..len {
        #[expect(clippy::cast_precision_loss, reason = "sample index < 5000 fits exactly in f32")]
        let t = i as f32 / sr;
        let attack = (t / 0.0004).min(1.0);
        #[expect(clippy::cast_precision_loss, reason = "tail length <= 96 fits exactly in f32")]
        let tail = if i + 96 > len { (len - i) as f32 / 96.0 } else { 1.0 };

        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        #[expect(clippy::cast_precision_loss, reason = "pseudo-random noise source")]
        let noise = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;

        let raw = match kind {
            UmiguriSe::Guide => (TAU * 1850.0 * t).sin() * (-t / 0.006).exp(),
            UmiguriSe::Tap => (TAU * 1600.0 * t).sin() * (-t / 0.010).exp(),
            UmiguriSe::ExTap => {
                let chime = (TAU * 1760.0 * t).sin() * 0.45
                    + (TAU * 2637.0 * t).sin() * 0.35
                    + (TAU * 3520.0 * t).sin() * 0.25;
                chime * (-t / 0.036).exp() + noise * (-t / 0.012).exp() * 0.22
            }
            UmiguriSe::Flick => {
                let freq = 1400.0 + 3600.0 * (t / 0.055).min(1.0);
                phase += TAU * freq / sr;
                phase.sin() * (-t / 0.022).exp() * 0.6 + noise * (-t / 0.018).exp() * 0.35
            }
            UmiguriSe::SlideStep => {
                ((TAU * 2200.0 * t).sin() * 0.6 + (TAU * 3300.0 * t).sin() * 0.4) * (-t / 0.007).exp()
            }
            UmiguriSe::Air | UmiguriSe::AirDown => {
                let freq = 660.0 + 1980.0 * (1.0 - (-t / 0.025).exp());
                phase += TAU * freq / sr;
                phase.sin() * (-t / 0.028).exp() * 0.65 + noise * (-t / 0.020).exp() * 0.2
            }
            UmiguriSe::AirAction | UmiguriSe::AirCrush => {
                let chord = (TAU * 1318.5 * t).sin() * 0.45
                    + (TAU * 1975.5 * t).sin() * 0.35
                    + (TAU * 2637.0 * t).sin() * 0.25;
                chord * (-t / 0.038).exp()
            }
            UmiguriSe::Attack => (TAU * 620.0 * t).sin() * (-t / 0.014).exp() + noise * (-t / 0.005).exp() * 0.15,
            UmiguriSe::Miss => (TAU * 210.0 * t).sin() * (-t / 0.018).exp(),
            UmiguriSe::Damage => {
                let buzz = (TAU * 180.0 * t).sin().signum() * 0.45 + (TAU * 265.0 * t).sin() * 0.35;
                buzz * (-t / 0.026).exp()
            }
        };
        samples.push(raw * attack * tail);
    }
    normalize_peak(&mut samples, 0.85);
    samples
}

#[cfg(test)]
mod tests {
    use std::num::NonZero;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, AtomicU64};

    use super::{SYNTH_RATE, Voice, VoiceState, synthesize_metronome, synthesize_tap};

    fn voice(samples: &[f32], channels: u16) -> Voice {
        Voice {
            samples: samples.into(),
            channels: NonZero::new(channels).expect("not zero"),
            rate: NonZero::new(44_100).expect("not zero"),
            state: Arc::new(VoiceState {
                starts: AtomicU64::new(0),
                volume: AtomicU32::new(1.0_f32.to_bits()),
                bank_starts: None,
            }),
        }
    }

    #[test]
    fn a_voice_is_silent_until_started_and_after_its_end() {
        let voice = voice(&[0.5, 0.25], 1);
        let mut source = voice.source();
        assert_eq!(source.next(), Some(0.0));
        voice.restart();
        let played: Vec<f32> = source.by_ref().take(3).collect();
        assert_eq!(played, [0.5, 0.25, 0.0]);
    }

    #[test]
    fn starting_again_cuts_the_sound_off_at_a_frame() {
        let voice = voice(&[0.1, 0.2, 0.3, 0.4], 2);
        let mut source = voice.source();
        voice.restart();
        assert_eq!(source.next(), Some(0.1));
        voice.restart();
        // The second channel of the frame comes first.
        assert_eq!(source.next(), Some(0.2));
        assert_eq!(source.next(), Some(0.1));
        voice.set_volume(0.5);
        assert_eq!(source.next(), Some(0.1));
    }

    /// FLAC music, which Margrete cannot play: BASS has no FLAC decoder without its add-on.
    /// Regenerate the file with `ffmpeg -f lavfi -i "sine=frequency=440:duration=1" -ac 1
    /// -ar 8000 -sample_fmt s16 -bitexact crates/margrete-audio/testdata/sine-1s.flac`.
    #[test]
    fn flac_music_is_measured_and_seeks() {
        use rodio::Source as _;

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/sine-1s.flac");
        let length = super::music_length(&path).expect("the FLAC file decodes");
        assert!((length - 1.0).abs() < 1e-3, "length {length}");
        let mut decoder = super::open(&path).expect("the FLAC file opens");
        decoder.try_seek(std::time::Duration::from_millis(500)).expect("the FLAC file seeks");
        assert!(decoder.next().is_some());
    }

    #[test]
    fn synthesized_hitsound_and_metronome_are_bounded_and_distinct() {
        let tap = synthesize_tap();
        let beat = synthesize_metronome(false);
        let accent = synthesize_metronome(true);

        for buf in [&tap, &beat, &accent] {
            assert!(buf.len() > 1000);
            assert!(buf.iter().all(|s| s.is_finite()));
            let peak = buf.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            assert!((peak - 0.85).abs() < 1e-3, "peak {peak}");
            assert!(buf[0].abs() < 1e-4, "starts cleanly at zero");
            assert!(buf[buf.len() - 1].abs() < 0.05, "decays cleanly at end");
        }
        assert_ne!(beat, accent, "downbeat accent differs from regular beat");

        let voice = Voice::from_mono(tap, SYNTH_RATE, 0.5);
        let mut src = voice.source();
        assert_eq!(src.next(), Some(0.0));
        voice.restart();
        assert!(src.by_ref().take(200).any(|s| s.abs() > 0.05));
    }

    #[test]
    fn voice_plays_through_stereo_48khz_mixer_after_silence() {
        let (mixer, mut out) = rodio::mixer::mixer(NonZero::new(2).expect("stereo"), NonZero::new(48_000).expect("48kHz"));
        let voice = Voice::from_mono(synthesize_tap(), SYNTH_RATE, 0.35);
        mixer.add(voice.source());
        // Pull initial silence as the audio callback thread does before any note fires.
        for _ in 0..2048 {
            assert_eq!(out.next(), Some(0.0));
        }
        voice.restart();
        let peak = out.by_ref().take(4096).fold(0.0_f32, |acc, s| acc.max(s.abs()));
        assert!(peak > 0.1, "expected audible tap through resampled stereo mixer, got peak {peak}");
    }

    #[test]
    fn shipped_wav_samples_decode_when_present() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/margrete");
        for name in [super::TAP_SAMPLE, super::METRONOME_SAMPLE] {
            let path = root.join(super::DATA_FOLDER).join(name);
            if path.is_file() {
                let loaded = Voice::load(&path, 0.35).expect("shipped WAV sample decodes");
                assert!(!loaded.samples.is_empty(), "{name} has samples");
                let peak = loaded.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
                assert!(peak > 0.05, "{name} has audible signal (peak {peak})");
            }
        }
    }

    #[test]
    fn embedded_umiguri_wav_samples_decode() {
        let tap_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../research/margrete")
            .join(super::DATA_FOLDER)
            .join(super::TAP_SAMPLE);
        for kind in super::UmiguriSe::ALL {
            let voice = super::load_umiguri_se_voice(kind, &tap_path, 0.5);
            assert!(!voice.samples.is_empty(), "{kind:?} has samples");
            let peak = voice.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            assert!(peak > 0.1, "{kind:?} has audible signal (peak {peak})");
        }
        // Verify real non-stub UMIGURI WAVs decode directly without fallback.
        for kind in [
            super::UmiguriSe::Guide,
            super::UmiguriSe::Tap,
            super::UmiguriSe::Attack,
            super::UmiguriSe::Miss,
            super::UmiguriSe::Damage,
        ] {
            assert!(Voice::from_wav_bytes(kind.embedded_wav(), 0.5).is_some(), "{kind:?} decodes directly from WAV");
        }
    }
}
