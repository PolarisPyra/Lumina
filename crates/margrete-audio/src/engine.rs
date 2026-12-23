//! The sound output: the tap sound, the metronome and the music, in place of BASS.
//!
//! Margrete loads `data\tap.wav` and `data\met2.wav` from its program folder as BASS samples
//! with one channel each. The port builds those two files in (`assets/margrete`, with their
//! licences) so it plays the same sounds without the original program, (`FUN_1400bd390`), so that playing one again restarts it, and opens
//! the music as a stream (`FUN_14000a5a0`). Anything that cannot be opened plays nothing, as a
//! BASS handle of 0 does. The port does the same with rodio: each sample is a [`Voice`] that
//! stays in the output's mixer and starts over when told to, without waiting on the audio
//! thread, and the music is a [`Player`] made anew for each playback.

// Rust guideline compliant 2026-10-09

use std::f32::consts::TAU;
use std::fs::File;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rodio::{ChannelCount, Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, SampleRate, Source};

use crate::chunithm_acf::{
    AcfReact, CAT_BGM, CAT_MUSIC, CAT_SE, CAT_VOICE, ChunithmAcf, ChunithmMixConfig, DEFAULT_VOLUME_STEPS,
    TAP_SE_VARIANT_COUNT,
};
use crate::chunithm_se::{eval_aisac_gain_for_cue, eval_playback_gain_for_cue};

/// Margrete's tap sound, `data/tap.wav` (CC BY 3.0, see `assets/margrete/License.txt`).
const TAP_WAV: &[u8] = include_bytes!("../assets/margrete/tap.wav");
/// Margrete's metronome sound, `data/met2.wav` (CC0).
const METRONOME_WAV: &[u8] = include_bytes!("../assets/margrete/met2.wav");
/// Sample rate of the sound-effect bank and of the built-in synthesized fallback voices. It matches
/// the CHUNITHM cues and the usual output device, so game sounds reach the device unresampled.
const SYNTH_RATE: u32 = 48_000;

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

/// UMIGURI gameplay sound effects (loaded from embedded real UMIGURI WAV samples) plus
/// CHUNITHM celebration, SystemVoice, and result fanfare cues (loaded from `chu.acb` and
/// `systemvoice0001.acb`/`awb` when present).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UmiguriSe {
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

impl UmiguriSe {
    pub const COUNT: usize = 49;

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

    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[cfg(test)]
    const fn is_gameplay_se(self) -> bool {
        self.index() < 15
    }

    /// Whether `self` is a CHUNITHM in-game `CAT_SE_GAME` cue (`Guide..=SkillIn`) that plays
    /// underneath chart BGM and needs reference headroom scaling relative to Result/Voice cues.
    #[must_use]
    pub const fn is_chunithm_gameplay_se(self) -> bool {
        self.index() <= Self::SkillIn.index()
    }

    pub(crate) const fn is_system_voice(self) -> bool {
        self.index() >= Self::VoiceFullCombo.index()
    }

    /// The retail single-voice channel a note SE plays on, named by one of its cues.
    ///
    /// `chusanApp.exe` gives each note SE a fixed channel that it stops before starting the next
    /// sound, so a new sound replaces the one still ringing on that channel, whichever cue it was:
    /// air up/down/hold share channel 4, the air hold beat and air crush share channel 18, and every
    /// other note SE has its own. `None` for sounds that are not note SEs.
    #[must_use]
    pub const fn note_channel(self) -> Option<Self> {
        match self {
            Self::Air | Self::AirDown | Self::AirHold => Some(Self::Air),
            Self::AirAction | Self::AirCrush => Some(Self::AirAction),
            Self::Guide
            | Self::Tap
            | Self::ExTap
            | Self::Flick
            | Self::HoldStep
            | Self::SlideStep
            | Self::Attack
            | Self::Miss
            | Self::Damage => Some(self),
            _ => None,
        }
    }

    const fn embedded_wav(self) -> Option<&'static [u8]> {
        match self {
            Self::Guide => Some(include_bytes!("../assets/umiguri_se/Guide.wav")),
            Self::Tap => Some(include_bytes!("../assets/umiguri_se/Tap_default.wav")),
            Self::ExTap => Some(include_bytes!("../assets/umiguri_se/ExTap.wav")),
            Self::Flick => Some(include_bytes!("../assets/umiguri_se/Flick.wav")),
            Self::HoldStep | Self::SlideStep => Some(include_bytes!("../assets/umiguri_se/SlideStep.wav")),
            Self::Air => Some(include_bytes!("../assets/umiguri_se/Air.wav")),
            Self::AirDown => Some(include_bytes!("../assets/umiguri_se/AirDown.wav")),
            Self::AirHold | Self::AirAction => Some(include_bytes!("../assets/umiguri_se/AirAction.wav")),
            Self::AirCrush => Some(include_bytes!("../assets/umiguri_se/AirCrush.wav")),
            Self::Attack => Some(include_bytes!("../assets/umiguri_se/Attack.wav")),
            Self::Miss => Some(include_bytes!("../assets/umiguri_se/Miss.wav")),
            Self::Damage => Some(include_bytes!("../assets/umiguri_se/Damage.wav")),
            Self::Metronome => Some(METRONOME_WAV),
            _ => None,
        }
    }
}

/// The music of a chart, opened once and played from a position.
struct LoadedMusic {
    path: PathBuf,
    length: f64,
    player: Option<Player>,
}

/// One installed CHUNITHM SE voice backed by a [`BankVoice`] slot in [`VoiceBankSource`].
/// Polyphony up to [`BANK_VOICE_POLYPHONY`] (or capped by `chu.acf` `Op 73` / `chu.acb` `Op 79`)
/// is handled directly inside [`BankVoice`].
struct ChunithmSeSlot {
    voice: Voice,
    duration_ms: u32,
}

impl ChunithmSeSlot {
    fn trigger(&self, gain: f32) {
        self.voice.set_volume(gain);
        self.voice.restart();
    }
}

/// Lock-free trigger slot for one destination category (`CAT_BGM` or `CAT_SE`) driven by
/// `chu.acf` `ReactTable` automatic category ducking rules.
#[derive(Debug)]
struct AtomicDuckSlot {
    trigger_seq: AtomicU64,
    clear_seq: AtomicU64,
    level_bits: AtomicU32,
    dec_ms: AtomicU32,
    hold_ms: AtomicU32,
    inc_ms: AtomicU32,
}

impl AtomicDuckSlot {
    fn new() -> Self {
        Self {
            trigger_seq: AtomicU64::new(0),
            clear_seq: AtomicU64::new(0),
            level_bits: AtomicU32::new(1.0_f32.to_bits()),
            dec_ms: AtomicU32::new(0),
            hold_ms: AtomicU32::new(0),
            inc_ms: AtomicU32::new(0),
        }
    }

    fn trigger(&self, level: f32, dec_ms: u32, hold_ms: u32, inc_ms: u32) {
        self.level_bits.store(level.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.dec_ms.store(dec_ms, Ordering::Relaxed);
        self.hold_ms.store(hold_ms, Ordering::Relaxed);
        self.inc_ms.store(inc_ms, Ordering::Relaxed);
        self.trigger_seq.fetch_add(1, Ordering::Release);
    }

    fn clear(&self) {
        self.clear_seq.fetch_add(1, Ordering::Release);
    }
}

/// Shared lock-free ducking bus for `CAT_BGM`/`CAT_MUSIC` and `CAT_SE` destination categories.
#[derive(Debug)]
struct DuckingBus {
    bgm: Arc<AtomicDuckSlot>,
    se: Arc<AtomicDuckSlot>,
}

impl DuckingBus {
    fn new() -> Self {
        Self { bgm: Arc::new(AtomicDuckSlot::new()), se: Arc::new(AtomicDuckSlot::new()) }
    }

    fn trigger_react(&self, react: &AcfReact, cue_duration_ms: u32) {
        let hold_ms = if react.hold_type == 1 { u32::from(react.hold_ms) } else { cue_duration_ms };
        match react.dest_category {
            CAT_BGM | CAT_MUSIC => {
                self.bgm.trigger(react.level, u32::from(react.decrement_ms), hold_ms, u32::from(react.increment_ms));
            }
            CAT_SE => {
                self.se.trigger(react.level, u32::from(react.decrement_ms), hold_ms, u32::from(react.increment_ms));
            }
            _ => {}
        }
    }

    fn clear_all(&self) {
        self.bgm.clear();
        self.se.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DuckPhase {
    Idle,
    Attack,
    Hold,
    Release,
}

/// Sample-accurate per-frame envelope follower for an [`AtomicDuckSlot`] on the audio thread.
struct DuckEnvelope {
    slot: Arc<AtomicDuckSlot>,
    last_trigger: u64,
    last_clear: u64,
    current_gain: f32,
    target_level: f32,
    dec_step: f32,
    inc_step: f32,
    hold_frames: u64,
    phase: DuckPhase,
}

impl DuckEnvelope {
    fn new(slot: Arc<AtomicDuckSlot>) -> Self {
        let last_trigger = slot.trigger_seq.load(Ordering::Acquire);
        let last_clear = slot.clear_seq.load(Ordering::Acquire);
        Self {
            slot,
            last_trigger,
            last_clear,
            current_gain: 1.0,
            target_level: 1.0,
            dec_step: 0.0,
            inc_step: 1.0,
            hold_frames: 0,
            phase: DuckPhase::Idle,
        }
    }

    #[inline]
    fn next_frame(&mut self, sample_rate: u32) -> f32 {
        let clear_now = self.slot.clear_seq.load(Ordering::Acquire);
        if clear_now != self.last_clear {
            self.last_clear = clear_now;
            self.last_trigger = self.slot.trigger_seq.load(Ordering::Acquire);
            self.current_gain = 1.0;
            self.target_level = 1.0;
            self.hold_frames = 0;
            self.phase = DuckPhase::Idle;
        }
        let trig_now = self.slot.trigger_seq.load(Ordering::Acquire);
        if trig_now != self.last_trigger {
            self.last_trigger = trig_now;
            let level = f32::from_bits(self.slot.level_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0);
            let dec_ms = self.slot.dec_ms.load(Ordering::Relaxed);
            let hold_ms = self.slot.hold_ms.load(Ordering::Relaxed);
            let inc_ms = self.slot.inc_ms.load(Ordering::Relaxed);
            let sr = u64::from(sample_rate.max(1));
            let dec_frames = (u64::from(dec_ms) * sr) / 1000;
            let hold_frames = (u64::from(hold_ms) * sr) / 1000;
            let inc_frames = (u64::from(inc_ms) * sr) / 1000;

            self.target_level = level;
            self.hold_frames = hold_frames;
            #[expect(clippy::cast_precision_loss, reason = "ducking ramp is <= a few seconds")]
            {
                self.inc_step = if inc_frames == 0 { 1.0 } else { (1.0 - level).max(0.0) / inc_frames as f32 };
                if dec_frames == 0 || self.current_gain <= level {
                    self.current_gain = self.current_gain.min(level);
                    self.dec_step = 0.0;
                    self.phase = DuckPhase::Hold;
                } else {
                    self.dec_step = (level - self.current_gain) / dec_frames as f32;
                    self.phase = DuckPhase::Attack;
                }
            }
        }
        match self.phase {
            DuckPhase::Idle => 1.0,
            DuckPhase::Attack => {
                self.current_gain += self.dec_step;
                if self.current_gain <= self.target_level {
                    self.current_gain = self.target_level;
                    self.phase = DuckPhase::Hold;
                }
                self.current_gain
            }
            DuckPhase::Hold => {
                if self.hold_frames > 0 {
                    self.hold_frames -= 1;
                } else {
                    self.phase = DuckPhase::Release;
                }
                self.current_gain
            }
            DuckPhase::Release => {
                self.current_gain += self.inc_step;
                if self.current_gain >= 1.0 {
                    self.current_gain = 1.0;
                    self.phase = DuckPhase::Idle;
                }
                self.current_gain
            }
        }
    }
}

/// Source wrapper that applies a sample-accurate [`DuckEnvelope`] to any rodio [`Source`] (used
/// for chart BGM and looping Result BGM so `ReactTable` rules duck BGM smoothly).
struct DuckedSource<S> {
    inner: S,
    envelope: DuckEnvelope,
    channels: usize,
    sample_rate: u32,
    ch_idx: usize,
    frame_gain: f32,
}

impl<S: Source<Item = f32>> DuckedSource<S> {
    fn new(inner: S, slot: Arc<AtomicDuckSlot>) -> Self {
        let channels = usize::from(inner.channels().get()).max(1);
        let sample_rate = inner.sample_rate().get().max(1);
        Self {
            inner,
            envelope: DuckEnvelope::new(slot),
            channels,
            sample_rate,
            ch_idx: 0,
            frame_gain: 1.0,
        }
    }
}

impl<S: Source<Item = f32>> Iterator for DuckedSource<S> {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        let s = self.inner.next()?;
        if self.ch_idx == 0 {
            self.frame_gain = self.envelope.next_frame(self.sample_rate);
        }
        self.ch_idx += 1;
        if self.ch_idx >= self.channels {
            self.ch_idx = 0;
        }
        Some(s * self.frame_gain)
    }
}

impl<S: Source<Item = f32>> Source for DuckedSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

/// Decoded looping Result BGM (`CHU_BGM_RESULT` from `chu.acb`/`chu.awb`) ready to stream.
struct ResultBgmData {
    samples: Arc<[f32]>,
    channels: ChannelCount,
    rate: SampleRate,
    loop_start_frame: usize,
    loop_end_frame: usize,
}

/// Endless sample-accurate looping PCM source for CHUNITHM Result BGM (`HCA` `loop` chunk).
struct LoopingBgmSource {
    samples: Arc<[f32]>,
    channels: ChannelCount,
    rate: SampleRate,
    loop_start_sample: usize,
    loop_end_sample: usize,
    at: usize,
}

impl Iterator for LoopingBgmSource {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if self.loop_end_sample == 0 {
            return None;
        }
        if self.at >= self.loop_end_sample {
            self.at = self.loop_start_sample.min(self.loop_end_sample.saturating_sub(1));
        }
        let s = *self.samples.get(self.at)?;
        self.at += 1;
        Some(s)
    }
}

impl Source for LoopingBgmSource {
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
    chunithm_se: [Option<ChunithmSeSlot>; UmiguriSe::COUNT],
    /// All 10 `Options_Tap_Inst` variants (`A..=J`) for `se_touch_tap_jcritical_action`.
    chunithm_tap_variants: [Option<ChunithmSeSlot>; TAP_SE_VARIANT_COUNT],
    /// All 10 `Options_Tap_Inst` variants (`A..=J`) for `se_touch_tap_attack_action`.
    chunithm_attack_variants: [Option<ChunithmSeSlot>; TAP_SE_VARIANT_COUNT],
    /// Parsed `chu.acf` configuration (AISAC curves, category cue limits, and `ReactTable` ducking).
    chunithm_acf: Option<ChunithmAcf>,
    /// `PlayOption*Sound*TableRecord.bin` AISAC control step table (`0..=10`).
    chunithm_volume_steps: [f32; 11],
    /// Per-cue `Op 65` ACF category IDs attached to each CHUNITHM cue.
    chunithm_cue_categories: [Vec<u32>; UmiguriSe::COUNT],
    /// Active CHUNITHM SE mix settings (AISAC volumes and `Options_Tap_Inst` selector).
    chunithm_mix: ChunithmMixConfig,
    /// Per-cue loudness trims of the installed bank, applied while `chunithm_mix.pc_balance` is on.
    chunithm_balance: crate::SeBalance,
    /// Shared lock-free ducking bus implementing `chu.acf` `ReactTable` rules.
    ducking: DuckingBus,
    chunithm_se_dir: Option<PathBuf>,
    /// Shared controls for all active [`VoiceBankSource`] mixers so pause/stop immediately freezes
    /// or silences in-flight gameplay/scene sound effects and voices.
    se_banks: Vec<Arc<VoiceBankControl>>,
    result_bgm: Option<ResultBgmData>,
    result_bgm_player: Option<Player>,
    music: Option<LoadedMusic>,
    /// Whether `play_music()` has been triggered for the currently prepared music player (so
    /// resuming from a pre-roll pause keeps the BGM paused until its scheduled start time).
    music_started: AtomicBool,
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

/// Opens the default output device, reporting stream errors through [`report_stream_error`].
fn open_output() -> Option<MixerDeviceSink> {
    let mut output = DeviceSinkBuilder::from_default_device()
        .and_then(|builder| builder.with_error_callback(report_stream_error).open_sink_or_fallback())
        .or_else(|_| DeviceSinkBuilder::open_default_sink())
        .ok()?;
    output.log_on_drop(false);
    Some(output)
}

/// Logs output stream errors (mostly underruns) without flooding the terminal: the first one
/// at once, then a count at most every few seconds.
#[expect(clippy::needless_pass_by_value, reason = "the signature the output's error callback takes")]
fn report_stream_error(error: rodio::cpal::Error) {
    const QUIET: Duration = Duration::from_secs(5);
    static PENDING: AtomicU64 = AtomicU64::new(0);
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let pending = PENDING.fetch_add(1, Ordering::Relaxed) + 1;
    // Never wait on the audio thread: another stream's callback may hold the lock.
    let Ok(mut last) = LAST.try_lock() else { return };
    let now = Instant::now();
    if last.is_some_and(|at| now.duration_since(at) < QUIET) {
        return;
    }
    *last = Some(now);
    PENDING.store(0, Ordering::Relaxed);
    if pending > 1 {
        eprintln!("audio stream error: {error} ({pending} since the last report)");
    } else {
        eprintln!("audio stream error: {error}");
    }
}

impl Engine {
    /// Opens the default output and Margrete's built-in tap and metronome samples, falling back
    /// to synthesized voices only if a sample cannot be decoded.
    ///
    /// Without an output device the engine still works and plays silently.
    #[must_use]
    pub fn open(volumes: Volumes) -> Self {
        let output = open_output();
        let bank_control = Arc::new(VoiceBankControl::new());
        let mut bank_voices: Vec<BankVoice> = Vec::new();
        let mut attach = |mut voice: Voice| {
            output.is_some().then(|| {
                voice.state = Arc::new(VoiceState {
                    starts: AtomicU64::new(0),
                    volume: AtomicU32::new(voice.state.volume.load(Ordering::Relaxed)),
                    bank: Some(Arc::clone(&bank_control)),
                });
                bank_voices.push(BankVoice::from_voice(&voice));
                voice
            })
        };
        let tap = output.as_ref().and_then(|_| {
            let loaded = Voice::from_wav_bytes(TAP_WAV, volumes.tap)
                .unwrap_or_else(|| Voice::from_mono(synthesize_tap(), SYNTH_RATE, volumes.tap));
            attach(loaded)
        });
        let (metronome, metronome_accent) = if output.is_some() {
            if let Some(loaded) = Voice::from_wav_bytes(METRONOME_WAV, volumes.metronome) {
                (attach(loaded), None)
            } else {
                let beat = attach(Voice::from_mono(synthesize_metronome(false), SYNTH_RATE, volumes.metronome));
                let accent = attach(Voice::from_mono(synthesize_metronome(true), SYNTH_RATE, volumes.metronome));
                (beat, accent)
            }
        } else {
            (None, None)
        };
        let umiguri_se = if output.is_some() {
            UmiguriSe::ALL
                .map(|kind| load_umiguri_se_voice_shared(kind, tap.as_ref(), 0.0).and_then(&mut attach))
        } else {
            [const { None }; UmiguriSe::COUNT]
        };
        let mut se_banks = Vec::new();
        let ducking = DuckingBus::new();
        if let Some(output) = output.as_ref()
            && !bank_voices.is_empty()
        {
            output.mixer().add(VoiceBankSource::new(
                bank_voices,
                Arc::clone(&bank_control),
                Some(Arc::clone(&ducking.se)),
            ));
            se_banks.push(bank_control);
        }
        Self {
            output,
            tap,
            metronome,
            metronome_accent,
            umiguri_se,
            chunithm_se: [const { None }; UmiguriSe::COUNT],
            chunithm_tap_variants: [const { None }; TAP_SE_VARIANT_COUNT],
            chunithm_attack_variants: [const { None }; TAP_SE_VARIANT_COUNT],
            chunithm_acf: None,
            chunithm_volume_steps: DEFAULT_VOLUME_STEPS,
            chunithm_cue_categories: std::array::from_fn(|_| Vec::new()),
            chunithm_mix: ChunithmMixConfig::default(),
            chunithm_balance: crate::SeBalance::default(),
            ducking,
            chunithm_se_dir: None,
            se_banks,
            result_bgm: None,
            result_bgm_player: None,
            music: None,
            music_started: AtomicBool::new(false),
            music_volume: volumes.music,
        }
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
        if let Some(player) = self.result_bgm_player.as_ref() {
            player.set_volume(volumes.music);
        }
    }

    /// Plays the tap sound as a one-shot preview (audible even while gameplay playback is paused).
    pub fn preview_tap(&self) {
        if let Some(tap) = &self.tap {
            self.play_one_shot(tap);
        }
    }

    /// Plays the metronome sound as a one-shot preview (audible even while gameplay playback is paused).
    pub fn preview_metronome(&self, accent: bool) {
        let voice =
            if accent { self.metronome_accent.as_ref().or(self.metronome.as_ref()) } else { self.metronome.as_ref() };
        if let Some(voice) = voice {
            self.play_one_shot(voice);
        }
    }

    fn play_one_shot(&self, voice: &Voice) {
        let Some(output) = &self.output else { return };
        let volume = f32::from_bits(voice.state.volume.load(Ordering::Relaxed));
        if volume <= 0.0 || voice.samples.is_empty() {
            return;
        }
        output.mixer().add(OneShotVoiceSource {
            samples: Arc::clone(&voice.samples),
            channels: voice.channels,
            rate: voice.rate,
            volume,
            at: 0,
        });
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
        let voice =
            if accent { self.metronome_accent.as_ref().or(self.metronome.as_ref()) } else { self.metronome.as_ref() };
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

    #[must_use]
    pub fn has_chunithm_se_for(&self, dir: &Path) -> bool {
        self.chunithm_se_dir.as_deref() == Some(dir)
    }

    /// Updates live CHUNITHM AISAC SE volume steps and `Options_Tap_Inst` Tap SE selector.
    pub fn set_chunithm_mix(&mut self, mix: ChunithmMixConfig) {
        self.chunithm_mix = mix;
    }

    /// Evaluates the retail CRI AtomEx AISAC volume multiplier (`0.0..=1.55`) for `kind` under
    /// the current [`ChunithmMixConfig`], using `chu.acf`'s `GraphTable` curves when loaded.
    #[must_use]
    pub fn eval_chunithm_se_gain(&self, kind: UmiguriSe) -> f32 {
        eval_aisac_gain_for_cue(
            self.chunithm_acf.as_ref(),
            &self.chunithm_cue_categories[kind.index()],
            kind,
            self.chunithm_mix,
            &self.chunithm_volume_steps,
        )
    }

    /// Evaluates the runtime playback gain multiplier for `kind` under the current
    /// [`ChunithmMixConfig`]. Static `Phone_1pass` (Ch 4/5 Rear Speaker headphone) bus/category
    /// attenuation is baked directly from `chu.acf` + `chu.acb` at decode time, so this returns
    /// the authentic CRI AtomEx AISAC volume curve (`0.0` at step 0, `1.00` at default step 5,
    /// `1.55` at step 10).
    #[must_use]
    pub fn eval_chunithm_playback_gain(&self, kind: UmiguriSe) -> f32 {
        self.chunithm_playback_gain_for(kind, self.chunithm_mix)
    }

    fn chunithm_playback_gain_for(&self, kind: UmiguriSe, mix: ChunithmMixConfig) -> f32 {
        let gain = eval_playback_gain_for_cue(
            self.chunithm_acf.as_ref(),
            &self.chunithm_cue_categories[kind.index()],
            kind,
            mix,
            &self.chunithm_volume_steps,
        );
        if mix.pc_balance { gain * self.chunithm_balance.trim(kind, mix.tap_se_kind) } else { gain }
    }

    /// Plays a one-shot preview of a CHUNITHM `Options_Tap_Inst` Tap SE variant (`0..=9`),
    /// audible even while gameplay playback is paused. Never falls back to Margrete/UMIGURI audio.
    pub fn preview_chunithm_tap_se(&self, variant: u8, master_gain: f32) {
        let Some(output) = &self.output else { return };
        let idx = usize::from(variant).min(TAP_SE_VARIANT_COUNT - 1);
        let Some(slot) = self.chunithm_tap_variants[idx]
            .as_ref()
            .or(self.chunithm_se[UmiguriSe::Tap.index()].as_ref())
        else {
            return;
        };
        // The previewed variant can differ from the active one, so swap in its own balance trim.
        let variant_mix = ChunithmMixConfig { tap_se_kind: variant, ..self.chunithm_mix };
        let gain = master_gain * self.chunithm_playback_gain_for(UmiguriSe::Tap, variant_mix);
        if gain <= 0.0 || slot.voice.samples.is_empty() {
            return;
        }
        output.mixer().add(OneShotVoiceSource {
            samples: Arc::clone(&slot.voice.samples),
            channels: slot.voice.channels,
            rate: slot.voice.rate,
            volume: gain,
            at: 0,
        });
    }

    /// Plays a one-shot preview of any decoded CHUNITHM SE cue directly from `chu.acb`, audible
    /// even while gameplay playback is paused. Never falls back to Margrete/UMIGURI audio.
    pub fn preview_chunithm_se(&self, kind: UmiguriSe, master_gain: f32) -> bool {
        let Some(output) = &self.output else { return false };
        let tap_idx = usize::from(self.chunithm_mix.tap_se_kind).min(TAP_SE_VARIANT_COUNT - 1);
        let slot = match kind {
            UmiguriSe::Tap => self.chunithm_tap_variants[tap_idx]
                .as_ref()
                .or(self.chunithm_se[kind.index()].as_ref()),
            UmiguriSe::Attack => self.chunithm_attack_variants[tap_idx]
                .as_ref()
                .or(self.chunithm_se[kind.index()].as_ref()),
            _ => self.chunithm_se[kind.index()].as_ref(),
        };
        let Some(slot) = slot else {
            return false;
        };
        let gain = master_gain * self.eval_chunithm_playback_gain(kind);
        if gain <= 0.0 || slot.voice.samples.is_empty() {
            return true;
        }
        output.mixer().add(OneShotVoiceSource {
            samples: Arc::clone(&slot.voice.samples),
            channels: slot.voice.channels,
            rate: slot.voice.rate,
            volume: gain,
            at: 0,
        });
        true
    }

    /// Triggers any `chu.acf` `ReactTable` ducking rules whose source category equals `src_category`.
    pub fn trigger_react_category(&self, src_category: u32, duration_ms: u32) {
        let Some(acf) = self.chunithm_acf.as_ref() else { return };
        for react in acf.reacts_for_src(src_category) {
            self.ducking.trigger_react(react, duration_ms);
        }
    }

    /// # Panics
    ///
    /// Never panics in practice: `channels.max(1)` and `sample_rate.max(1)` are guaranteed non-zero.
    pub fn install_chunithm_se(&mut self, bank: crate::ChunithmSeBank) {
        let Some(output) = self.output.as_ref() else {
            return;
        };
        // Silence any previously installed CHUNITHM bank before adding the new one.
        for ctrl in self.se_banks.iter().skip(1) {
            ctrl.stop_all();
        }
        self.ducking.clear_all();
        let bank_control = Arc::new(VoiceBankControl::new());
        if let Some(first) = self.se_banks.first() {
            bank_control.paused.store(first.paused.load(Ordering::Acquire), Ordering::Release);
        }
        let mut bank_voices: Vec<BankVoice> = Vec::with_capacity(UmiguriSe::COUNT + TAP_SE_VARIANT_COUNT * 2);
        let acf = bank.acf;
        let volume_steps = bank.sound_tables.as_ref().map_or(DEFAULT_VOLUME_STEPS, |t| t.volume_steps);
        let cue_categories = bank.cue_categories;
        let cue_limits = bank.cue_limits;
        let balance = bank.balance;

        let make_slot = |dec: crate::chunithm_se::DecodedSe,
                         channel: Option<UmiguriSe>,
                         max_polyphony: usize,
                         ducked_by_se: bool,
                         bank_voices: &mut Vec<BankVoice>|
         -> ChunithmSeSlot {
            let ch = dec.channels.max(1);
            let sr = dec.sample_rate.max(1);
            let frames = dec.samples.len() / usize::from(ch);
            let duration_ms = u32::try_from((frames as u64 * 1000) / u64::from(sr)).unwrap_or(u32::MAX);
            let voice = Voice {
                samples: dec.samples.into(),
                channels: NonZero::new(ch).expect("non-zero channel count"),
                rate: NonZero::new(sr).expect("non-zero sample rate"),
                state: Arc::new(VoiceState {
                    starts: AtomicU64::new(0),
                    volume: AtomicU32::new(0.0_f32.to_bits()),
                    bank: Some(Arc::clone(&bank_control)),
                }),
            };
            bank_voices.push(BankVoice {
                channel,
                ..BankVoice::from_voice_with_opts(&voice, max_polyphony, ducked_by_se)
            });
            ChunithmSeSlot { voice, duration_ms }
        };

        let mut slots: [Option<ChunithmSeSlot>; UmiguriSe::COUNT] = [const { None }; UmiguriSe::COUNT];
        for ((slot, kind), dec) in slots.iter_mut().zip(UmiguriSe::ALL).zip(bank.voices) {
            if let Some(dec) = dec {
                let cats = &cue_categories[kind.index()];
                let acf_limit = acf.as_ref().and_then(|a| a.category_cue_limit(cats));
                let combined_limit = cue_limits[kind.index()].into_iter().chain(acf_limit).min();
                let channel = kind.note_channel();
                let max_polyphony = if channel.is_some() || kind.is_system_voice() {
                    1
                } else {
                    combined_limit.map_or(BANK_VOICE_POLYPHONY, |l| usize::from(l).clamp(1, BANK_VOICE_POLYPHONY))
                };
                // `CAT_SE` cues are ducked by `ReactTable[2]` (`Voice -> SE 0.90`); `CAT_VOICE` cues are not.
                let ducked_by_se = !kind.is_system_voice() && !cats.contains(&CAT_VOICE);
                *slot = Some(make_slot(dec, channel, max_polyphony, ducked_by_se, &mut bank_voices));
            }
        }

        let mut tap_variants: [Option<ChunithmSeSlot>; TAP_SE_VARIANT_COUNT] = [const { None }; TAP_SE_VARIANT_COUNT];
        for (slot, dec) in tap_variants.iter_mut().zip(bank.tap_variants) {
            if let Some(dec) = dec {
                *slot = Some(make_slot(dec, UmiguriSe::Tap.note_channel(), 1, true, &mut bank_voices));
            }
        }
        let mut attack_variants: [Option<ChunithmSeSlot>; TAP_SE_VARIANT_COUNT] =
            [const { None }; TAP_SE_VARIANT_COUNT];
        for (slot, dec) in attack_variants.iter_mut().zip(bank.attack_variants) {
            if let Some(dec) = dec {
                *slot = Some(make_slot(dec, UmiguriSe::Attack.note_channel(), 1, true, &mut bank_voices));
            }
        }

        if !bank_voices.is_empty() {
            output.mixer().add(VoiceBankSource::new(
                bank_voices,
                Arc::clone(&bank_control),
                Some(Arc::clone(&self.ducking.se)),
            ));
            self.se_banks.push(bank_control);
        }
        self.chunithm_se = slots;
        self.chunithm_tap_variants = tap_variants;
        self.chunithm_attack_variants = attack_variants;
        self.chunithm_acf = acf;
        self.chunithm_volume_steps = volume_steps;
        self.chunithm_cue_categories = cue_categories;
        self.chunithm_balance = balance;
        self.chunithm_se_dir = Some(bank.source_dir);
        self.stop_result_bgm();
        self.result_bgm = bank.result_bgm.map(|bgm| {
            let channels = NonZero::new(bgm.channels.max(1)).expect("non-zero channel count");
            let rate = NonZero::new(bgm.sample_rate.max(1)).expect("non-zero sample rate");
            ResultBgmData {
                samples: bgm.samples.into(),
                channels,
                rate,
                loop_start_frame: bgm.loop_start_frame,
                loop_end_frame: bgm.loop_end_frame,
            }
        });
    }

    /// Starts looping the CHUNITHM Result screen BGM (`CHU_BGM_RESULT`) if loaded and not already playing.
    pub fn play_result_bgm(&mut self) {
        if self.result_bgm_player.is_some() {
            return;
        }
        let (Some(output), Some(bgm)) = (&self.output, &self.result_bgm) else {
            return;
        };
        let ch = usize::from(bgm.channels.get());
        let total_frames = bgm.samples.len() / ch;
        let loop_end_frame = bgm.loop_end_frame.min(total_frames);
        if loop_end_frame == 0 {
            return;
        }
        let loop_start_frame = bgm.loop_start_frame.min(loop_end_frame.saturating_sub(1));
        let source = LoopingBgmSource {
            samples: Arc::clone(&bgm.samples),
            channels: bgm.channels,
            rate: bgm.rate,
            loop_start_sample: loop_start_frame * ch,
            loop_end_sample: loop_end_frame * ch,
            at: 0,
        };
        let player = Player::connect_new(output.mixer());
        player.set_volume(self.music_volume);
        player.append(DuckedSource::new(source, Arc::clone(&self.ducking.bgm)));
        player.play();
        self.result_bgm_player = Some(player);
    }

    /// Stops the looping CHUNITHM Result screen BGM if playing.
    pub fn stop_result_bgm(&mut self) {
        if let Some(player) = self.result_bgm_player.take() {
            player.stop();
        }
    }

    pub fn play_chunithm_se(&self, kind: UmiguriSe, gain: f32) -> bool {
        if gain <= 0.0 {
            return true;
        }
        let tap_idx = usize::from(self.chunithm_mix.tap_se_kind).min(TAP_SE_VARIANT_COUNT - 1);
        let slot = match kind {
            UmiguriSe::Tap => self.chunithm_tap_variants[tap_idx]
                .as_ref()
                .or(self.chunithm_se[kind.index()].as_ref()),
            UmiguriSe::Attack => self.chunithm_attack_variants[tap_idx]
                .as_ref()
                .or(self.chunithm_se[kind.index()].as_ref()),
            _ => self.chunithm_se[kind.index()].as_ref(),
        };
        if let Some(slot) = slot {
            slot.trigger(gain);
            if let Some(acf) = self.chunithm_acf.as_ref() {
                for &cat_id in &self.chunithm_cue_categories[kind.index()] {
                    for react in acf.reacts_for_src(cat_id) {
                        self.ducking.trigger_react(react, slot.duration_ms);
                    }
                }
            }
            return true;
        }
        false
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

    /// Length in seconds of the currently loaded music, if any.
    #[must_use]
    pub fn music_length(&self) -> Option<f64> {
        self.music.as_ref().map(|music| music.length)
    }

    /// Gets the music ready to play from `position` seconds at `speed` times its rate, paused
    /// until [`Engine::play_music`].
    ///
    /// A speed of 0 plays at the normal rate, as a BASS frequency of 0 does.
    pub fn prepare_music(&mut self, position: f64, speed: f32) {
        self.music_started.store(false, Ordering::Release);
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
        player.append(DuckedSource::new(decoder, Arc::clone(&self.ducking.bgm)));
        music.player = Some(player);
    }

    /// Starts the prepared music.
    pub fn play_music(&self) {
        self.music_started.store(true, Ordering::Release);
        if let Some(player) = self.music.as_ref().and_then(|music| music.player.as_ref()) {
            player.play();
        }
    }

    /// Freezes all active playback audio (music, looping Result BGM, and in-flight sound effects /
    /// SystemVoice cues) at their exact sample cursors without discarding them.
    pub fn pause_playback(&self) {
        if let Some(player) = self.music.as_ref().and_then(|music| music.player.as_ref()) {
            player.pause();
        }
        if let Some(player) = self.result_bgm_player.as_ref() {
            player.pause();
        }
        for bank in &self.se_banks {
            bank.set_paused(true);
        }
    }

    /// Resumes playback audio previously frozen with [`Engine::pause_playback`].
    ///
    /// Music only resumes if [`Engine::play_music`] had already started it (so pausing during a
    /// pre-roll intro never starts the track early).
    pub fn resume_playback(&self) {
        for bank in &self.se_banks {
            bank.set_paused(false);
        }
        if self.music_started.load(Ordering::Acquire)
            && let Some(player) = self.music.as_ref().and_then(|music| music.player.as_ref())
        {
            player.play();
        }
        if let Some(player) = self.result_bgm_player.as_ref() {
            player.play();
        }
    }

    /// Immediately silences all in-flight sound effects and clears any paused state on SE banks.
    pub fn stop_all_se(&self) {
        for bank in &self.se_banks {
            bank.stop_all();
        }
        self.ducking.clear_all();
    }

    /// Stops the music (including any looping Result BGM and in-flight SE voices).
    pub fn stop_music(&mut self) {
        self.music_started.store(false, Ordering::Release);
        if let Some(player) = self.music.as_mut().and_then(|music| music.player.take()) {
            player.stop();
        }
        self.stop_result_bgm();
        self.stop_all_se();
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

/// Shared lock-free control block for a [`VoiceBankSource`].
#[derive(Debug)]
struct VoiceBankControl {
    /// Hands each started voice its place in the bank's start order.
    order: AtomicU64,
    starts: AtomicU64,
    paused: AtomicBool,
    stop_gen: AtomicU64,
}

impl VoiceBankControl {
    fn new() -> Self {
        Self {
            order: AtomicU64::new(0),
            starts: AtomicU64::new(0),
            paused: AtomicBool::new(false),
            stop_gen: AtomicU64::new(0),
        }
    }

    fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Release);
    }

    fn stop_all(&self) {
        self.stop_gen.fetch_add(1, Ordering::Release);
        self.paused.store(false, Ordering::Release);
    }
}

/// Finite one-shot PCM source used for Preferences audio previews so testing tap/metronome works
/// even while gameplay SE banks are frozen mid-pause.
struct OneShotVoiceSource {
    samples: Arc<[f32]>,
    channels: ChannelCount,
    rate: SampleRate,
    volume: f32,
    at: usize,
}

impl Iterator for OneShotVoiceSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let &sample = self.samples.get(self.at)?;
        self.at += 1;
        Some(sample * self.volume)
    }
}

impl Source for OneShotVoiceSource {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.at))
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

/// What a [`Voice`] and its source share.
#[derive(Debug)]
struct VoiceState {
    /// How many times the sound was started; the source starts over when it changes.
    starts: AtomicU64,
    /// The volume, as the bits of an `f32`.
    volume: AtomicU32,
    /// Optional shared bank control incremented on restart so [`VoiceBankSource`] can sleep when idle.
    bank: Option<Arc<VoiceBankControl>>,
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
    /// Shares decoded PCM buffers with an existing voice under a fresh trigger/volume state.
    fn clone_shared(&self, volume: f32) -> Self {
        Self {
            samples: Arc::clone(&self.samples),
            channels: self.channels,
            rate: self.rate,
            state: Arc::new(VoiceState {
                starts: AtomicU64::new(0),
                volume: AtomicU32::new(volume.to_bits()),
                bank: None,
            }),
        }
    }

    /// Decodes an in-memory WAV byte slice (such as an embedded UMIGURI hitsound).
    /// Returns `None` if the WAV cannot be decoded or is a near-silent placeholder stub.
    fn from_wav_bytes(bytes: &'static [u8], volume: f32) -> Option<Self> {
        Self::from_wav_bytes_peak(bytes, volume, None)
    }

    /// Decodes an in-memory WAV byte slice and optionally normalizes its peak magnitude to `target_peak`.
    fn from_wav_bytes_peak(bytes: &'static [u8], volume: f32, target_peak: Option<f32>) -> Option<Self> {
        let decoder = Decoder::try_from(std::io::Cursor::new(bytes)).ok()?;
        let (channels, rate) = (decoder.channels(), decoder.sample_rate());
        let mut samples: Vec<f32> = decoder.collect();
        let peak = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        if peak <= 0.01 {
            return None;
        }
        if let Some(target) = target_peak {
            normalize_peak(&mut samples, target);
        }
        let state = Arc::new(VoiceState {
            starts: AtomicU64::new(0),
            volume: AtomicU32::new(volume.to_bits()),
            bank: None,
        });
        Some(Self { samples: samples.into(), channels, rate, state })
    }

    fn from_pcm(samples: Vec<f32>, channels: u16, rate: u32, volume: f32) -> Self {
        let state = Arc::new(VoiceState {
            starts: AtomicU64::new(0),
            volume: AtomicU32::new(volume.to_bits()),
            bank: None,
        });
        Self {
            samples: samples.into(),
            channels: NonZero::new(channels.max(1)).expect("non-zero channel count"),
            rate: NonZero::new(rate.max(1)).expect("non-zero sample rate"),
            state,
        }
    }

    /// A mono voice built from in-memory PCM samples.
    fn from_mono(samples: Vec<f32>, rate: u32, volume: f32) -> Self {
        Self::from_pcm(samples, 1, rate, volume)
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
        if let Some(bank) = &self.state.bank {
            // Bank-wide order, so the last sound started on a shared channel wins.
            let order = bank.order.fetch_add(1, Ordering::Relaxed) + 1;
            self.state.starts.store(order, Ordering::Relaxed);
            bank.starts.fetch_add(1, Ordering::Release);
        } else {
            self.state.starts.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn set_volume(&self, volume: f32) {
        self.state.volume.store(volume.to_bits(), Ordering::Relaxed);
    }
}

/// One voice pre-converted to interleaved stereo at [`SYNTH_RATE`] inside [`VoiceBankSource`].
const BANK_VOICE_POLYPHONY: usize = 6;
/// Monophonic retrigger fade-out tail (~3 ms at [`SYNTH_RATE`]), matching offline export choking
/// so dense AirCrush ladders retrigger cleanly without hard-cut clicks.
const MONO_FADE_FRAMES: u16 = 132;

struct BankVoice {
    stereo: Box<[f32]>,
    state: Arc<VoiceState>,
    starts: u64,
    cursors: [usize; BANK_VOICE_POLYPHONY],
    vols: [f32; BANK_VOICE_POLYPHONY],
    fade_cursor: usize,
    fade_vol: f32,
    fade_rem: u16,
    next_slot: usize,
    max_polyphony: usize,
    ducked_by_se: bool,
    /// The retail channel this voice shares with others ([`UmiguriSe::note_channel`]).
    channel: Option<UmiguriSe>,
}

impl BankVoice {
    fn from_voice(voice: &Voice) -> Self {
        Self::from_voice_with_opts(voice, BANK_VOICE_POLYPHONY, true)
    }

    fn reset(&mut self) {
        self.cursors = [self.stereo.len(); BANK_VOICE_POLYPHONY];
        self.fade_cursor = self.stereo.len();
        self.fade_rem = 0;
        self.starts = self.state.starts.load(Ordering::Relaxed);
    }

    /// Ends a single-voice sound over [`MONO_FADE_FRAMES`].
    fn choke(&mut self) {
        if self.cursors[0] + 1 < self.stereo.len() {
            self.fade_cursor = self.cursors[0];
            self.fade_vol = self.vols[0];
            self.fade_rem = MONO_FADE_FRAMES;
        }
        self.cursors = [self.stereo.len(); BANK_VOICE_POLYPHONY];
    }

    fn trigger(&mut self, vol: f32) {
        if self.max_polyphony <= 1 {
            self.choke();
            self.cursors[0] = 0;
            self.vols[0] = vol;
            self.next_slot = 0;
            return;
        }
        if let Some(slot) = self.cursors[..self.max_polyphony].iter().position(|&c| c < 1100) {
            self.cursors[slot] = 0;
            self.vols[slot] = self.vols[slot].max(vol);
            return;
        }
        let active_count = self.cursors[..self.max_polyphony].iter().filter(|&&c| c + 1 < self.stereo.len()).count();
        let slot = self.next_slot % self.max_polyphony;
        self.cursors[slot] = 0;
        self.vols[slot] = if active_count > 0 { vol * 0.7 } else { vol };
        self.next_slot = (slot + 1) % self.max_polyphony;
    }

    #[inline]
    fn mix_frame(&mut self, duck: f32) -> (f32, f32, bool) {
        let len = self.stereo.len();
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        let mut any_active = false;
        for slot in 0..self.max_polyphony {
            let at = self.cursors[slot];
            if at + 1 < len {
                let vol = self.vols[slot] * duck;
                l += self.stereo[at] * vol;
                r += self.stereo[at + 1] * vol;
                let next_at = at + 2;
                self.cursors[slot] = next_at;
                if next_at + 1 < len {
                    any_active = true;
                }
            }
        }
        if self.fade_rem > 0 && self.fade_cursor + 1 < len {
            let env = f32::from(self.fade_rem) / f32::from(MONO_FADE_FRAMES);
            let fvol = self.fade_vol * env * duck;
            l += self.stereo[self.fade_cursor] * fvol;
            r += self.stereo[self.fade_cursor + 1] * fvol;
            self.fade_cursor += 2;
            self.fade_rem -= 1;
            if self.fade_rem > 0 && self.fade_cursor + 1 < len {
                any_active = true;
            }
        } else if self.fade_rem > 0 {
            self.fade_rem = 0;
        }
        (l, r, any_active)
    }

    fn from_voice_with_opts(voice: &Voice, max_polyphony: usize, ducked_by_se: bool) -> Self {
        let src_rate = voice.rate.get();
        let stereo: Box<[f32]> =
            resample_to_stereo(&voice.samples, voice.channels.get(), src_rate, SYNTH_RATE).into_boxed_slice();
        let len = stereo.len();
        Self {
            stereo,
            state: Arc::clone(&voice.state),
            starts: voice.state.starts.load(Ordering::Relaxed),
            cursors: [len; BANK_VOICE_POLYPHONY],
            vols: [0.0; BANK_VOICE_POLYPHONY],
            fade_cursor: len,
            fade_vol: 0.0,
            fade_rem: 0,
            next_slot: 0,
            max_polyphony: max_polyphony.clamp(1, BANK_VOICE_POLYPHONY),
            ducked_by_se,
            channel: None,
        }
    }
}

struct VoiceBankSource {
    voices: Vec<BankVoice>,
    control: Arc<VoiceBankControl>,
    se_duck: Option<DuckEnvelope>,
    last_bank_starts: u64,
    last_stop_gen: u64,
    active_mask: u128,
    pending_r: Option<f32>,
    /// Whether the output thread has been asked for real-time priority yet.
    promoted: bool,
}

impl VoiceBankSource {
    fn new(voices: Vec<BankVoice>, control: Arc<VoiceBankControl>, se_duck_slot: Option<Arc<AtomicDuckSlot>>) -> Self {
        let last_bank_starts = control.starts.load(Ordering::Acquire);
        let last_stop_gen = control.stop_gen.load(Ordering::Acquire);
        Self {
            voices,
            control,
            se_duck: se_duck_slot.map(DuckEnvelope::new),
            last_bank_starts,
            last_stop_gen,
            active_mask: 0,
            pending_r: None,
            promoted: false,
        }
    }
}

#[inline]
fn soft_clip(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.85 {
        x
    } else {
        x.signum() * (0.85 + 0.15 * ((a - 0.85) / 0.15).tanh())
    }
}

impl Iterator for VoiceBankSource {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        if !self.promoted {
            // The first sample is pulled on the output thread, the only place it can be reached.
            self.promoted = true;
            // Unit tests pull samples on the test thread, which must stay as it is.
            if !cfg!(test) {
                crate::rt::promote_current_thread();
            }
        }
        let stop_now = self.control.stop_gen.load(Ordering::Acquire);
        if stop_now != self.last_stop_gen {
            self.last_stop_gen = stop_now;
            self.active_mask = 0;
            self.last_bank_starts = self.control.starts.load(Ordering::Acquire);
            for v in &mut self.voices {
                v.reset();
            }
            if self.pending_r.is_some() {
                self.pending_r = Some(0.0);
            }
        }
        let paused = self.control.paused.load(Ordering::Acquire);
        if let Some(r) = self.pending_r.take() {
            return Some(if paused { 0.0 } else { r });
        }
        if paused {
            self.pending_r = Some(0.0);
            return Some(0.0);
        }
        let bank_now = self.control.starts.load(Ordering::Acquire);
        if bank_now != self.last_bank_starts {
            self.last_bank_starts = bank_now;
            for i in 0..self.voices.len().min(128) {
                let v = &mut self.voices[i];
                let s = v.state.starts.load(Ordering::Relaxed);
                if s == v.starts {
                    continue;
                }
                v.starts = s;
                if v.stereo.len() < 2 {
                    continue;
                }
                if let Some(channel) = v.channel {
                    let replaced = self
                        .voices
                        .iter()
                        .any(|other| other.channel == Some(channel) && other.state.starts.load(Ordering::Relaxed) > s);
                    if replaced {
                        // The newer sound on this channel cuts whatever still rings here.
                        continue;
                    }
                    for (j, other) in self.voices.iter_mut().enumerate() {
                        if j != i && other.channel == Some(channel) {
                            other.choke();
                        }
                    }
                }
                let v = &mut self.voices[i];
                let vol = f32::from_bits(v.state.volume.load(Ordering::Relaxed));
                v.trigger(vol);
                self.active_mask |= 1u128 << i;
            }
        }
        let se_duck_gain = self.se_duck.as_mut().map_or(1.0, |env| env.next_frame(SYNTH_RATE));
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
            let duck = if v.ducked_by_se { se_duck_gain } else { 1.0 };
            let (vl, vr, any_active) = v.mix_frame(duck);
            l += vl;
            r += vr;
            if !any_active {
                self.active_mask &= !(1u128 << i);
            }
        }
        self.pending_r = Some(soft_clip(r));
        Some(soft_clip(l))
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
    #[expect(clippy::cast_precision_loss, reason = "the bank rate fits exactly in f32")]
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
    #[expect(clippy::cast_precision_loss, reason = "the bank rate fits exactly in f32")]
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
/// Returns `None` for CHUNITHM-only celebration/result cues that have no embedded fallback.
fn load_umiguri_se_voice_shared(kind: UmiguriSe, shared_tap: Option<&Voice>, volume: f32) -> Option<Voice> {
    let wav = kind.embedded_wav()?;
    let target_peak = (kind == UmiguriSe::Guide).then_some(0.48);
    if let Some(voice) = Voice::from_wav_bytes_peak(wav, volume, target_peak) {
        return Some(voice);
    }
    if kind == UmiguriSe::AirCrush {
        let mut synth = synthesize_umiguri_se(kind);
        normalize_peak(&mut synth, 0.45);
        return Some(Voice::from_mono(synth, SYNTH_RATE, volume));
    }
    if matches!(kind, UmiguriSe::Air | UmiguriSe::AirDown | UmiguriSe::AirHold | UmiguriSe::AirAction) {
        if let Some(tap) = shared_tap {
            return Some(tap.clone_shared(volume));
        }
        if let Some(voice) = Voice::from_wav_bytes(TAP_WAV, volume) {
            return Some(voice);
        }
        return Some(Voice::from_mono(synthesize_tap(), SYNTH_RATE, volume));
    }
    Some(Voice::from_mono(synthesize_umiguri_se(kind), SYNTH_RATE, volume))
}

#[cfg(test)]
fn load_umiguri_se_voice(kind: UmiguriSe, volume: f32) -> Option<Voice> {
    load_umiguri_se_voice_shared(kind, None, volume)
}

/// Synthesizes a distinct, crisp UMIGURI gameplay SE waveform at [`SYNTH_RATE`].
fn synthesize_umiguri_se(kind: UmiguriSe) -> Vec<f32> {
    let duration_ms = match kind {
        UmiguriSe::Guide | UmiguriSe::HoldStep | UmiguriSe::SlideStep | UmiguriSe::Metronome => 30,
        UmiguriSe::Tap | UmiguriSe::Attack | UmiguriSe::Miss => 55,
        UmiguriSe::Flick | UmiguriSe::Air | UmiguriSe::AirDown | UmiguriSe::Damage => 80,
        UmiguriSe::ExTap | UmiguriSe::AirHold | UmiguriSe::AirAction | UmiguriSe::AirCrush => 110,
        _ => 1,
    };
    let len = (SYNTH_RATE as usize * duration_ms) / 1000;
    #[expect(clippy::cast_precision_loss, reason = "the bank rate fits exactly in f32")]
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
            UmiguriSe::Metronome => (TAU * 1400.0 * t).sin() * (-t / 0.008).exp(),
            UmiguriSe::Tap => (TAU * 1600.0 * t).sin() * (-t / 0.010).exp(),
            UmiguriSe::ExTap => {
                let chime =
                    (TAU * 1760.0 * t).sin() * 0.45 + (TAU * 2637.0 * t).sin() * 0.35 + (TAU * 3520.0 * t).sin() * 0.25;
                chime * (-t / 0.036).exp() + noise * (-t / 0.012).exp() * 0.22
            }
            UmiguriSe::Flick => {
                let freq = 1400.0 + 3600.0 * (t / 0.055).min(1.0);
                phase += TAU * freq / sr;
                phase.sin() * (-t / 0.022).exp() * 0.6 + noise * (-t / 0.018).exp() * 0.35
            }
            UmiguriSe::HoldStep | UmiguriSe::SlideStep => {
                ((TAU * 2200.0 * t).sin() * 0.6 + (TAU * 3300.0 * t).sin() * 0.4) * (-t / 0.007).exp()
            }
            UmiguriSe::Air | UmiguriSe::AirDown => {
                let freq = 660.0 + 1980.0 * (1.0 - (-t / 0.025).exp());
                phase += TAU * freq / sr;
                phase.sin() * (-t / 0.028).exp() * 0.65 + noise * (-t / 0.020).exp() * 0.2
            }
            UmiguriSe::AirHold | UmiguriSe::AirAction | UmiguriSe::AirCrush => {
                let chord =
                    (TAU * 1318.5 * t).sin() * 0.45 + (TAU * 1975.5 * t).sin() * 0.35 + (TAU * 2637.0 * t).sin() * 0.25;
                chord * (-t / 0.038).exp()
            }
            UmiguriSe::Attack => (TAU * 620.0 * t).sin() * (-t / 0.014).exp() + noise * (-t / 0.005).exp() * 0.15,
            UmiguriSe::Miss => (TAU * 210.0 * t).sin() * (-t / 0.018).exp(),
            UmiguriSe::Damage => {
                let buzz = (TAU * 180.0 * t).sin().signum() * 0.45 + (TAU * 265.0 * t).sin() * 0.35;
                buzz * (-t / 0.026).exp()
            }
            _ => 0.0,
        };
        samples.push(raw * attack * tail);
    }
    normalize_peak(&mut samples, 0.85);
    samples
}

/// Zero crossings of the resampling kernel on each side of its centre at unity cutoff.
const RESAMPLE_HALF_WIDTH: usize = 32;
/// Fractional positions the resampling kernel is tabulated at (interpolated linearly in between).
const RESAMPLE_PHASES: usize = 256;

/// Kaiser window shape of the resampling kernel (about 80 dB of stopband rejection).
const RESAMPLE_KAISER_BETA: f64 = 8.0;

/// Zeroth-order modified Bessel function of the first kind, for the Kaiser window.
fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > sum * 1e-12 {
        term *= (x / (2.0 * k)) * (x / (2.0 * k));
        sum += term;
        k += 1.0;
    }
    sum
}

/// Band-limited resampling of interleaved PCM: output frame `i` is the input at frame `i * step`.
///
/// A Kaiser-windowed sinc whose cutoff drops to the output Nyquist when `step > 1`, so reading faster
/// (a downward rate conversion or an upward pitch shift) does not alias and reading slower does not
/// dull the top octave the way linear interpolation does.
pub(crate) fn resample_interleaved(samples: &[f32], channels: usize, step: f64, dst_frames: usize) -> Vec<f32> {
    let ch = channels.max(1);
    let src_frames = samples.len() / ch;
    if src_frames == 0 || dst_frames == 0 || !step.is_finite() || step <= 0.0 {
        return Vec::new();
    }
    // Reading faster than the input rate puts the cutoff a little under the new Nyquist, so the
    // transition band ends there instead of straddling it.
    let cutoff = if step > 1.0 { 0.93 / step } else { 1.0 };
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "a few dozen taps")]
    let half = ((RESAMPLE_HALF_WIDTH as f64 / cutoff).ceil() as usize).clamp(RESAMPLE_HALF_WIDTH, 512);
    let taps = half * 2;
    let i0_beta = bessel_i0(RESAMPLE_KAISER_BETA);
    // Row `p` holds the taps for a fractional position of `p / RESAMPLE_PHASES`; tap `k` weighs the
    // input frame `floor(pos) - half + 1 + k`.
    let mut table = vec![0.0_f32; (RESAMPLE_PHASES + 1) * taps];
    for (p, row) in table.chunks_exact_mut(taps).enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "small table indices")]
        let frac = p as f64 / RESAMPLE_PHASES as f64;
        let mut weights = vec![0.0_f64; taps];
        let mut sum = 0.0;
        for (k, w) in weights.iter_mut().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "small table indices")]
            let t = k as f64 - (half as f64 - 1.0) - frac;
            #[expect(clippy::cast_precision_loss, reason = "small table indices")]
            let u = t / half as f64;
            if u.abs() >= 1.0 {
                continue;
            }
            let x = std::f64::consts::PI * cutoff * t;
            let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
            *w = cutoff * sinc * bessel_i0(RESAMPLE_KAISER_BETA * (1.0 - u * u).sqrt()) / i0_beta;
            sum += *w;
        }
        for (dst, w) in row.iter_mut().zip(&weights) {
            #[expect(clippy::cast_possible_truncation, reason = "normalized kernel tap")]
            {
                *dst = (w / sum) as f32;
            }
        }
    }

    let mut out = vec![0.0_f32; dst_frames * ch];
    for (i, frame) in out.chunks_exact_mut(ch).enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "audio frame index fits well within f64 precision")]
        let pos = i as f64 * step;
        let base = pos.floor();
        #[expect(clippy::cast_precision_loss, reason = "phase count is small")]
        let phase = (pos - base) * RESAMPLE_PHASES as f64;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "phase is in 0..RESAMPLE_PHASES")]
        let p0 = (phase as usize).min(RESAMPLE_PHASES - 1);
        #[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss, reason = "interpolation weight in 0..1")]
        let blend = (phase - p0 as f64) as f32;
        let row0 = &table[p0 * taps..(p0 + 1) * taps];
        let row1 = &table[(p0 + 1) * taps..(p0 + 2) * taps];
        #[expect(clippy::cast_possible_truncation, reason = "frame index of an in-memory buffer")]
        let first = base as i64 - half as i64 + 1;
        for k in 0..taps {
            let Ok(src) = usize::try_from(first + k as i64) else { continue };
            if src >= src_frames {
                break;
            }
            let w = row0[k] + (row1[k] - row0[k]) * blend;
            for (c, acc) in frame.iter_mut().enumerate() {
                *acc += samples[src * ch + c] * w;
            }
        }
    }
    out
}

/// Resamples interleaved PCM (`src_ch` channels at `src_rate`) into interleaved stereo at `dst_rate`.
#[must_use]
pub fn resample_to_stereo(samples: &[f32], src_ch: u16, src_rate: u32, dst_rate: u32) -> Vec<f32> {
    let ch = usize::from(src_ch.max(1));
    let src_frames = samples.len() / ch;
    if src_frames == 0 || src_rate == 0 || dst_rate == 0 {
        return Vec::new();
    }
    let mut stereo = Vec::with_capacity(src_frames * 2);
    if ch == 1 {
        for &s in samples {
            stereo.push(s);
            stereo.push(s);
        }
    } else {
        for frame in samples.chunks_exact(ch) {
            stereo.push(frame[0]);
            stereo.push(frame[1]);
        }
    }
    if src_rate == dst_rate {
        return stereo;
    }
    #[expect(clippy::cast_possible_truncation, reason = "frame count of an in-memory buffer")]
    let dst_frames = ((src_frames as u64 * u64::from(dst_rate)) / u64::from(src_rate)).max(1) as usize;
    resample_interleaved(&stereo, 2, f64::from(src_rate) / f64::from(dst_rate), dst_frames)
}

/// Decodes an audio file (WAV/MP3/OGG/FLAC/MP4) into stereo interleaved `f32` PCM at `dst_rate`.
///
/// # Errors
/// Returns an error string if the file cannot be opened or decoded.
pub fn decode_audio_stereo_f32(path: &Path, dst_rate: u32) -> Result<Vec<f32>, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open audio {}: {e}", path.display()))?;
    let decoder = Decoder::try_from(file).map_err(|e| format!("Failed to decode audio {}: {e}", path.display()))?;
    let src_ch = decoder.channels().get();
    let src_rate = decoder.sample_rate().get();
    let samples: Vec<f32> = decoder.collect();
    Ok(resample_to_stereo(&samples, src_ch, src_rate, dst_rate))
}

/// Decodes a built-in UMIGURI sound effect into stereo interleaved `f32` PCM at `dst_rate`.
/// Returns an empty buffer for CHUNITHM-only celebration/result cues that have no embedded fallback.
#[must_use]
pub fn decode_umiguri_se_stereo(kind: UmiguriSe, dst_rate: u32) -> Vec<f32> {
    let Some(voice) = load_umiguri_se_voice_shared(kind, None, 1.0) else {
        return Vec::new();
    };
    resample_to_stereo(&voice.samples, voice.channels.get(), voice.rate.get(), dst_rate)
}

/// Mixes stereo interleaved `src` into `dst` starting at stereo frame `start_frame` with linear `gain`.
pub fn mix_stereo_at(dst: &mut [f32], src: &[f32], start_frame: usize, gain: f32) {
    if gain <= 0.0 || src.len() < 2 {
        return;
    }
    let start_sample = start_frame.saturating_mul(2);
    if start_sample >= dst.len() {
        return;
    }
    let avail = (dst.len() - start_sample).min(src.len()) & !1;
    for (d, &s) in dst[start_sample..start_sample + avail].iter_mut().zip(&src[..avail]) {
        *d += s * gain;
    }
}

/// Writes soft-clipped stereo interleaved `f32` PCM samples as a 16-bit PCM WAV file.
///
/// # Errors
/// Returns an error string if the file cannot be created or written.
pub fn write_wav_stereo_i16(path: &Path, samples: &[f32], sample_rate: u32) -> Result<(), String> {
    use std::io::{BufWriter, Write as _};

    let sample_count = samples.len() & !1;
    let data_bytes =
        u32::try_from(sample_count * 2).map_err(|_err| "Audio buffer exceeds WAV size limit".to_owned())?;
    let riff_size = 36_u32.checked_add(data_bytes).ok_or_else(|| "Audio buffer exceeds WAV size limit".to_owned())?;
    let byte_rate = sample_rate * 4;

    let file = File::create(path).map_err(|e| format!("Failed to create temp WAV {}: {e}", path.display()))?;
    let mut w = BufWriter::new(file);
    let write_err = |e: std::io::Error| format!("Failed to write temp WAV {}: {e}", path.display());
    w.write_all(b"RIFF").map_err(write_err)?;
    w.write_all(&riff_size.to_le_bytes()).map_err(write_err)?;
    w.write_all(b"WAVEfmt ").map_err(write_err)?;
    w.write_all(&16_u32.to_le_bytes()).map_err(write_err)?;
    w.write_all(&1_u16.to_le_bytes()).map_err(write_err)?; // PCM
    w.write_all(&2_u16.to_le_bytes()).map_err(write_err)?; // stereo
    w.write_all(&sample_rate.to_le_bytes()).map_err(write_err)?;
    w.write_all(&byte_rate.to_le_bytes()).map_err(write_err)?;
    w.write_all(&4_u16.to_le_bytes()).map_err(write_err)?; // block align
    w.write_all(&16_u16.to_le_bytes()).map_err(write_err)?; // bits per sample
    w.write_all(b"data").map_err(write_err)?;
    w.write_all(&data_bytes.to_le_bytes()).map_err(write_err)?;

    let mut chunk_buf = Vec::with_capacity(8192);
    for chunk in samples[..sample_count].chunks(4096) {
        chunk_buf.clear();
        for &s in chunk {
            let clamped = soft_clip(s).clamp(-1.0, 1.0);
            let q = (clamped * 32767.0).round() as i16;
            chunk_buf.extend_from_slice(&q.to_le_bytes());
        }
        w.write_all(&chunk_buf).map_err(write_err)?;
    }
    w.flush().map_err(write_err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::num::NonZero;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, AtomicU64};

    use super::{
        AtomicDuckSlot, BankVoice, DuckedSource, LoopingBgmSource, SYNTH_RATE, Voice, VoiceBankControl,
        VoiceBankSource, VoiceState, synthesize_metronome, synthesize_tap,
    };

    fn voice(samples: &[f32], channels: u16) -> Voice {
        Voice {
            samples: samples.into(),
            channels: NonZero::new(channels).expect("not zero"),
            rate: NonZero::new(44_100).expect("not zero"),
            state: Arc::new(VoiceState {
                starts: AtomicU64::new(0),
                volume: AtomicU32::new(1.0_f32.to_bits()),
                bank: None,
            }),
        }
    }

    #[test]
    fn react_ducking_envelopes_duck_and_recover_smoothly() {
        let slot = Arc::new(AtomicDuckSlot::new());
        let rate = NonZero::new(1000).expect("1kHz for 1 frame = 1 ms");
        let bgm = LoopingBgmSource {
            samples: vec![1.0_f32; 2000].into(),
            channels: NonZero::new(2).expect("stereo"),
            rate,
            loop_start_sample: 0,
            loop_end_sample: 2000,
            at: 0,
        };
        let mut ducked = DuckedSource::new(bgm, Arc::clone(&slot));

        // Idle: unity gain (1.0).
        assert!((ducked.next().unwrap() - 1.0).abs() < 1e-5);
        assert!((ducked.next().unwrap() - 1.0).abs() < 1e-5);

        // ReactTable[1]: Voice -> BGM (level=0.80, dec=20ms, hold=50ms, inc=100ms).
        slot.trigger(0.80, 20, 50, 100);
        // After 10 frames (10 ms), halfway through attack (~0.90).
        let mut last_l = 1.0;
        for _ in 0..10 {
            last_l = ducked.next().unwrap();
            let r = ducked.next().unwrap();
            assert!((last_l - r).abs() < 1e-6);
        }
        assert!((last_l - 0.90).abs() < 0.02, "mid-attack gain {last_l}");

        // After 25 frames total (into hold), at target level 0.80.
        for _ in 0..15 {
            last_l = ducked.next().unwrap();
            let _ = ducked.next().unwrap();
        }
        assert!((last_l - 0.80).abs() < 1e-4, "held duck gain {last_l}");

        // After hold + release (200 more frames), back to unity 1.0.
        for _ in 0..200 {
            last_l = ducked.next().unwrap();
            let _ = ducked.next().unwrap();
        }
        assert!((last_l - 1.0).abs() < 1e-4, "recovered gain {last_l}");

        // ReactTable[3]: Ducking_Count -> BGM (level=0.65, dec=0ms, hold=150ms, inc=100ms).
        slot.trigger(0.65, 0, 150, 100);
        last_l = ducked.next().unwrap();
        let _ = ducked.next().unwrap();
        assert!((last_l - 0.65).abs() < 1e-4, "instant 0ms attack duck gain {last_l}");
    }

    #[test]
    fn voice_bank_pauses_freezes_cursor_and_stops_cleanly() {
        let control = Arc::new(VoiceBankControl::new());
        let v = Voice {
            samples: vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6].into(),
            channels: NonZero::new(2).expect("stereo"),
            rate: NonZero::new(SYNTH_RATE).expect("non-zero"),
            state: Arc::new(VoiceState {
                starts: AtomicU64::new(0),
                volume: AtomicU32::new(1.0_f32.to_bits()),
                bank: Some(Arc::clone(&control)),
            }),
        };
        let mut src = VoiceBankSource::new(vec![BankVoice::from_voice(&v)], Arc::clone(&control), None);
        v.restart();

        // First stereo frame plays normally.
        assert_eq!(src.next(), Some(0.1));
        assert_eq!(src.next(), Some(0.2));

        // Pausing outputs exact silence and does NOT advance the sample cursor.
        control.set_paused(true);
        let paused_samples: Vec<f32> = src.by_ref().take(6).collect();
        assert_eq!(paused_samples, [0.0; 6]);

        // Unpausing resumes cleanly from the exact next stereo frame with L/R alignment intact.
        control.set_paused(false);
        assert_eq!(src.next(), Some(0.3));
        assert_eq!(src.next(), Some(0.4));

        // Stopping immediately silences remaining samples.
        control.stop_all();
        assert_eq!(src.next(), Some(0.0));
        assert_eq!(src.next(), Some(0.0));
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
        let (mixer, mut out) =
            rodio::mixer::mixer(NonZero::new(2).expect("stereo"), NonZero::new(48_000).expect("48kHz"));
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
    fn built_in_margrete_samples_decode() {
        for (name, bytes) in [("tap.wav", super::TAP_WAV), ("met2.wav", super::METRONOME_WAV)] {
            let loaded = Voice::from_wav_bytes(bytes, 0.35).expect("built-in WAV sample decodes");
            assert!(!loaded.samples.is_empty(), "{name} has samples");
            let peak = loaded.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            assert!(peak > 0.05, "{name} has audible signal (peak {peak})");
        }
    }

    #[test]
    fn embedded_umiguri_wav_samples_decode() {
        for kind in super::UmiguriSe::ALL {
            if kind.is_gameplay_se() {
                let voice = super::load_umiguri_se_voice(kind, 0.5).expect("gameplay SE has embedded voice");
                assert!(!voice.samples.is_empty(), "{kind:?} has samples");
                let peak = voice.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
                assert!(peak > 0.1, "{kind:?} has audible signal (peak {peak})");
            } else {
                assert!(super::load_umiguri_se_voice(kind, 0.5).is_none(), "{kind:?} is CHUNITHM-only");
            }
        }
        // Verify real non-stub UMIGURI WAVs decode directly without fallback.
        for kind in [
            super::UmiguriSe::Guide,
            super::UmiguriSe::Tap,
            super::UmiguriSe::Attack,
            super::UmiguriSe::Miss,
            super::UmiguriSe::Damage,
        ] {
            let wav = kind.embedded_wav().expect("embedded WAV present");
            assert!(Voice::from_wav_bytes(wav, 0.5).is_some(), "{kind:?} decodes directly from WAV");
        }
        // AirCrush must not fall back to loud full-scale TAP_WAV, and Guide must be attenuated.
        let guide = super::load_umiguri_se_voice(super::UmiguriSe::Guide, 1.0).expect("guide");
        let guide_peak = guide.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        assert!((guide_peak - 0.48).abs() < 1e-2, "expected attenuated Guide peak ~0.48, got {guide_peak}");
        let crush = super::load_umiguri_se_voice(super::UmiguriSe::AirCrush, 1.0).expect("air crush");
        let crush_peak = crush.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        assert!((crush_peak - 0.45).abs() < 1e-2, "expected synthesized AirCrush peak ~0.45, got {crush_peak}");
    }

    #[test]
    fn monophonic_retrigger_crossfades_previous_tail_without_hard_cut() {
        let ctrl = Arc::new(VoiceBankControl::new());
        // Waveform starts at 0.0 for the first 4 frames, then holds at 1.0 for 500 frames.
        let mut samples = vec![0.0_f32; 4];
        samples.resize(504, 1.0);
        let voice = Voice {
            samples: samples.into(),
            channels: NonZero::new(1).expect("mono"),
            rate: NonZero::new(SYNTH_RATE).expect("non-zero"),
            state: Arc::new(VoiceState {
                starts: AtomicU64::new(0),
                volume: AtomicU32::new(0.5_f32.to_bits()),
                bank: Some(Arc::clone(&ctrl)),
            }),
        };
        let mut bank = VoiceBankSource::new(vec![BankVoice::from_voice_with_opts(&voice, 1, false)], ctrl, None);

        voice.restart();
        // Advance 20 stereo frames into the steady 1.0 plateau (output = 0.5).
        let mut last_l = 0.0_f32;
        for _ in 0..20 {
            last_l = bank.next().expect("L");
            let _r = bank.next().expect("R");
        }
        assert!((last_l - 0.5).abs() < 1e-5, "expected steady 0.5 before retrigger, got {last_l}");

        // Retrigger while active: the new attack starts at 0.0, so without the fade tail
        // the very next frame would hard-cut from 0.5 to 0.0.
        voice.restart();
        let after_l = bank.next().expect("L after retrigger");
        let _after_r = bank.next().expect("R after retrigger");
        assert!(
            (after_l - 0.5).abs() < 1e-5,
            "expected smooth fade tail continuity (~0.5) on retrigger, got {after_l}"
        );
        // After 132 frames the fade tail is fully gone and only the new voice (0.5) remains.
        for _ in 0..140 {
            last_l = bank.next().expect("L");
            let _r = bank.next().expect("R");
        }
        assert!((last_l - 0.5).abs() < 1e-5, "expected fade tail finished (~0.5), got {last_l}");
    }

    #[test]
    fn a_new_sound_replaces_the_one_ringing_on_its_note_channel() {
        use super::UmiguriSe;

        let ctrl = Arc::new(VoiceBankControl::new());
        let ringing = |level: f32| Voice {
            samples: vec![level; 2000].into(),
            channels: NonZero::new(1).expect("mono"),
            rate: NonZero::new(SYNTH_RATE).expect("non-zero"),
            state: Arc::new(VoiceState {
                starts: AtomicU64::new(0),
                volume: AtomicU32::new(1.0_f32.to_bits()),
                bank: Some(Arc::clone(&ctrl)),
            }),
        };
        let kinds = [UmiguriSe::Air, UmiguriSe::AirHold, UmiguriSe::AirAction, UmiguriSe::AirCrush];
        let voices = [0.1, 0.2, 0.04, 0.4].map(ringing);
        let bank_voices = voices.iter().zip(kinds).map(|(voice, kind)| BankVoice {
            channel: kind.note_channel(),
            ..BankVoice::from_voice_with_opts(voice, 1, false)
        });
        let mut bank = VoiceBankSource::new(bank_voices.collect(), Arc::clone(&ctrl), None);
        let mut level_after_fade = || {
            let mut last = 0.0;
            for _ in 0..200 {
                last = bank.next().expect("L");
                let _ = bank.next().expect("R");
            }
            last
        };
        let [air, hold, action, crush] = &voices;

        air.restart();
        assert!((level_after_fade() - 0.1).abs() < 1e-5);
        hold.restart();
        assert!((level_after_fade() - 0.2).abs() < 1e-5, "air hold cuts air");
        action.restart();
        assert!((level_after_fade() - 0.24).abs() < 1e-5, "other channels keep ringing");
        crush.restart();
        assert!((level_after_fade() - 0.6).abs() < 1e-5, "air crush cuts the air hold beat");

        // Started together, the last one started wins whatever its place in the bank.
        hold.restart();
        air.restart();
        assert!((level_after_fade() - 0.5).abs() < 1e-5, "air started last");
    }
    #[test]
    fn resampling_keeps_the_top_octave_and_rejects_aliases() {
        let tone = |hz: f64, rate: u32| -> Vec<f32> {
            (0..rate / 2).map(|i| (std::f64::consts::TAU * hz * f64::from(i) / f64::from(rate)).sin() as f32).collect()
        };
        let rms = |x: &[f32]| {
            let mid = &x[x.len() / 4..x.len() * 3 / 4];
            let power: f64 = mid.iter().map(|s| f64::from(*s) * f64::from(*s)).sum();
            (power / f64::from(u32::try_from(mid.len()).expect("short test tone"))).sqrt()
        };
        // 15 kHz survives 48k -> 44.1k -> 48k within 0.1 dB (linear interpolation lost about 6 dB).
        let down = super::resample_to_stereo(&tone(15_000.0, 48_000), 1, 48_000, 44_100);
        let back = super::resample_to_stereo(&down, 2, 44_100, 48_000);
        let level = 20.0 * (rms(&back) / std::f64::consts::FRAC_1_SQRT_2).log10();
        assert!(level.abs() < 0.1, "15 kHz round trip changed by {level} dB");
        // 23 kHz is above the 22.05 kHz output Nyquist and must not fold back into the band.
        let alias = super::resample_to_stereo(&tone(23_000.0, 48_000), 1, 48_000, 44_100);
        let alias_db = 20.0 * (rms(&alias) / std::f64::consts::FRAC_1_SQRT_2).log10();
        assert!(alias_db < -40.0, "alias at {alias_db} dB");
        // Same-rate input is only widened to stereo.
        assert_eq!(super::resample_to_stereo(&[0.25, -0.5], 1, 48_000, 48_000), vec![0.25, 0.25, -0.5, -0.5]);
    }
}
