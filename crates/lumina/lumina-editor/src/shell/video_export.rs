//! Full-chart 1080p60 H.264/AAC MP4 video export with synced BGM + hit SFX and live progress.

use std::fs;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use chunithm_audio::envelope::{Envelope, SoundLayer};
use chunithm_audio::{SoundBank, SoundEffect, VOICE_POOL_SIZE, VoiceLimit};
use chunithm_charting::model::{Chart, Note, Tick};
use lumina_audio::{mix_stereo_at, write_wav_stereo_i16};
use lumina_playback::{
    EditorSounds, GameSound, Volumes, chunithm_mix_settings, decode_audio_stereo, umiguri_sound,
};

use super::panes;

pub(crate) const EXPORT_WIDTH: u32 = 1920;
pub(crate) const EXPORT_HEIGHT: u32 = 1080;
pub(crate) const EXPORT_FPS: u32 = 60;
pub(crate) const EXPORT_AUDIO_RATE: u32 = 48_000;
const AUDIO_SUBSTEPS_PER_FRAME: usize = 4;
/// Most threads that draw frames at the same time, and their number when the program cannot ask
/// how many run in parallel.
const MOST_WORKERS: usize = 8;
const FALLBACK_WORKERS: usize = 2;
const BYTES_PER_PIXEL: usize = 4;
const BLOOM_STRENGTH: f32 = 0.22;
/// Last lines of the error output of the encoder that a failure shows.
const ERROR_LINES: usize = 8;

pub(super) const PHASE_PREPARING: u8 = 0;
pub(super) const PHASE_RENDERING: u8 = 1;
pub(super) const PHASE_FINALIZING: u8 = 2;
/// Fraction the progress shows in each phase.
mod phase_fraction {
    pub const PREPARING: f32 = 0.02;
    /// At the first frame, and what drawing all the frames adds.
    pub const RENDERING_START: f32 = 0.04;
    pub const RENDERING_SPAN: f32 = 0.91;
    pub const FINALIZING: f32 = 0.97;
}

/// Shared lock-free progress and cancellation state between the background export worker and the UI.
#[derive(Debug, Clone)]
pub(crate) struct VideoExportProgress {
    pub(crate) done_frames: Arc<AtomicU32>,
    pub(crate) total_frames: Arc<AtomicU32>,
    pub(crate) phase: Arc<AtomicU8>,
    pub(crate) cancel: Arc<AtomicBool>,
}

impl Default for VideoExportProgress {
    fn default() -> Self {
        Self::new()
    }
}

impl VideoExportProgress {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            done_frames: Arc::new(AtomicU32::new(0)),
            total_frames: Arc::new(AtomicU32::new(0)),
            phase: Arc::new(AtomicU8::new(PHASE_PREPARING)),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub(crate) fn request_cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    #[must_use]
    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    #[must_use]
    pub(crate) fn phase(&self) -> u8 {
        self.phase.load(Ordering::Relaxed)
    }

    /// Real export progress fraction in `0.0..=1.0`.
    #[must_use]
    pub(crate) fn fraction(&self) -> f32 {
        match self.phase() {
            PHASE_PREPARING => phase_fraction::PREPARING,
            PHASE_FINALIZING => phase_fraction::FINALIZING,
            _ => {
                let total = self.total_frames.load(Ordering::Relaxed);
                if total == 0 {
                    phase_fraction::RENDERING_START
                } else {
                    let done = self.done_frames.load(Ordering::Relaxed).min(total);
                    phase_fraction::RENDERING_START + phase_fraction::RENDERING_SPAN * (done as f32 / total as f32)
                }
            }
        }
    }
}

/// Parameters snapshot captured on the UI thread when starting a chart video export.
#[derive(Debug, Clone)]
pub(crate) struct ExportParameters {
    pub(crate) chart: Chart,
    pub(crate) chart_path: Option<PathBuf>,
    pub(crate) umiguri: lumina_play_settings::PlaySettings,
    pub(crate) fixed_judge: bool,
    pub(crate) music_path: Option<PathBuf>,
    pub(crate) volumes: Volumes,
    pub(crate) out_path: PathBuf,
    pub(crate) max_duration_seconds: Option<f64>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ExportError {
    Cancelled,
    Failed(String),
}

/// Ensures the chosen output path ends with `.mp4`.
#[must_use]
pub(crate) fn ensure_mp4_extension(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mp4"))
    {
        path
    } else {
        let mut os = path.into_os_string();
        os.push(".mp4");
        PathBuf::from(os)
    }
}

/// Suggests a clean `<stem>.mp4` filename for the native save dialog.
#[must_use]
pub(crate) fn suggested_export_filename(chart_path: Option<&Path>, chart_title: &str) -> String {
    let raw = chart_path
        .and_then(Path::file_stem)
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            let trimmed = chart_title.trim();
            (!trimmed.is_empty()).then_some(trimmed)
        })
        .unwrap_or("chart");
    let sanitized: String = raw
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = sanitized.trim().trim_matches('.');
    let stem = if trimmed.is_empty() { "chart" } else { trimmed };
    format!("{stem}.mp4")
}

/// RAII cleanup guard for temporary files written alongside the export output.
struct TemporaryFileGuard {
    path: PathBuf,
}

impl Drop for TemporaryFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn last_note_tick(notes: &[Note]) -> i32 {
    notes
        .iter()
        .map(|n| n.tick.0.max(last_note_tick(&n.children)))
        .max()
        .unwrap_or(0)
}

/// The sounds an export mixes, at [`EXPORT_AUDIO_RATE`].
struct ExportSoundBank {
    aisac_gains: Option<[f32; SoundEffect::COUNT]>,
    voice: ExportVoices,
    result_bgm: Option<(Vec<f32>, usize, usize)>,
}

/// Each sound's layers with their envelopes, and the voice limits by which its plays stop one another.
struct ExportVoices {
    limits: [Vec<VoiceLimit>; SoundEffect::COUNT],
    layers: [Vec<SoundLayer>; SoundEffect::COUNT],
}

impl ExportVoices {
    /// The frames of `kind`'s longest layer.
    fn frames(&self, kind: SoundEffect) -> usize {
        self.layers[kind.index()]
            .iter()
            .map(|l| l.stereo.len() / 2)
            .max()
            .unwrap_or(0)
    }

    /// The frames of `kind`'s longest release.
    fn release(&self, kind: SoundEffect) -> usize {
        self.layers[kind.index()]
            .iter()
            .map(|l| l.envelope.release as usize)
            .max()
            .unwrap_or(0)
    }
}

fn load_export_sounds(settings: &lumina_play_settings::PlaySettings) -> ExportSoundBank {
    let mix_settings = chunithm_mix_settings(settings);
    let use_chunithm = settings.skin_mode == lumina_play_settings::SkinMode::ChunithmData;
    let chunithm = (use_chunithm && !settings.chunithm_data_directory.is_empty())
        .then(|| SoundBank::load(Path::new(&settings.chunithm_data_directory)))
        .flatten();
    let result_bgm = chunithm
        .as_ref()
        .and_then(|bank| bank.result_music_pcm(EXPORT_AUDIO_RATE));
    let aisac_gains = chunithm
        .as_ref()
        .map(|bank| SoundEffect::ALL.map(|kind| bank.playback_gain(kind, &mix_settings)));
    let stand_ins = EditorSounds::load().umiguri_stand_ins();
    let voice = ExportVoices {
        limits: SoundEffect::ALL.map(|kind| {
            chunithm.as_ref()
                .map(|bank| bank.voice_limits(kind).collect())
                .unwrap_or_default()
        }),
        layers: SoundEffect::ALL.map(|kind| {
            if use_chunithm {
                // A sound the game data lacks stays silent.
                chunithm.as_ref()
                    .and_then(|bank| bank.layers_for_mix(kind, &mix_settings, EXPORT_AUDIO_RATE))
                    .unwrap_or_default()
            } else {
                umiguri_sound(kind)
                    .map(|sound| SoundLayer {
                        stereo: umiguri_audio::sound_sample(sound, &stand_ins)
                            .stereo_at(EXPORT_AUDIO_RATE),
                        envelope: Envelope::without_envelope(EXPORT_AUDIO_RATE),
                    })
                    .into_iter()
                    .collect()
            }
        }),
    };
    ExportSoundBank {
        aisac_gains,
        voice,
        result_bgm,
    }
}

/// One SE play of an export.
struct ExportPlay {
    kind: SoundEffect,
    start: usize,
    /// The frame after its last one, had nothing stopped it.
    end: usize,
    gain: f32,
    /// The frame a voice limit stopped it at.
    stop: Option<usize>,
    /// The frame a full voice pool took its voice at, cutting it off.
    cut: Option<usize>,
}

impl ExportPlay {
    /// The frame after its last one.
    fn last(&self, voices: &ExportVoices) -> usize {
        let released = self
            .stop
            .map_or(usize::MAX, |s| s + voices.release(self.kind));
        self.end.min(released).min(self.cut.unwrap_or(usize::MAX))
    }
}

/// The SE plays of an export, stopped by their voice limits and the voice pool the way the live
/// mixer stops them: a full limit stops its oldest play, whose layers release from the levels
/// their envelopes are at, and a full pool of [`VOICE_POOL_SIZE`] voices cuts off the play that took its voice first.
#[derive(Default)]
struct ExportPlays {
    plays: Vec<ExportPlay>,
    /// Plays not yet stopped or over, oldest first.
    open: Vec<usize>,
    /// Plays holding a pool voice (still sounding, releases included), oldest first.
    sounding: Vec<usize>,
}

impl ExportPlays {
    fn start(
        &mut self,
        voices: &ExportVoices,
        kind: SoundEffect,
        frames: usize,
        start: usize,
        gain: f32,
    ) {
        let plays = &mut self.plays;
        self.open
            .retain(|&p| plays[p].stop.is_none() && plays[p].end > start);
        for limit in &voices.limits[kind.index()] {
            let shares = |p: &ExportPlay| {
                p.stop.is_none()
                    && voices.limits[p.kind.index()]
                        .iter()
                        .any(|l| l.scope == limit.scope)
            };
            loop {
                let mut sharing = self.open.iter().filter(|&&p| shares(&plays[p]));
                let Some(&oldest) = sharing.next() else { break };
                if 1 + sharing.count() < usize::from(limit.limit.max(1)) {
                    break;
                }
                plays[oldest].stop = Some(start);
            }
        }
        self.sounding.retain(|&p| plays[p].last(voices) > start);
        if self.sounding.len() >= VOICE_POOL_SIZE {
            let oldest = self.sounding.remove(0);
            plays[oldest].cut = Some(start);
        }
        self.sounding.push(plays.len());
        self.open.push(plays.len());
        plays.push(ExportPlay {
            kind,
            start,
            end: start + frames,
            gain,
            stop: None,
            cut: None,
        });
    }

    fn mix_into(&self, destination: &mut [f32], voices: &ExportVoices) {
        let destination_frames = destination.len() / 2;
        for play in &self.plays {
            let stop = play
                .stop
                .map(|s| u32::try_from(s - play.start).unwrap_or(u32::MAX));
            let last = play.last(voices).min(destination_frames);
            for layer in &voices.layers[play.kind.index()] {
                let from = stop.map(|s| layer.envelope.level(s));
                for (f, frame) in layer.stereo.as_chunks::<2>().0.iter().enumerate() {
                    let at = play.start + f;
                    if at >= last {
                        break;
                    }
                    let f = u32::try_from(f).unwrap_or(u32::MAX);
                    let level = match (stop, from) {
                        (Some(s), Some(from)) if f >= s => {
                            let Some(level) = layer.envelope.released(from, f - s) else {
                                break;
                            };
                            level
                        }
                        _ => layer.envelope.level(f),
                    };
                    destination[at * 2] += frame[0] * play.gain * level;
                    destination[at * 2 + 1] += frame[1] * play.gain * level;
                }
            }
        }
    }
}

/// Renders the entire chart as a 1920x1080 60fps H.264/AAC `.mp4` with synced BGM + hit SFX.
#[expect(
    clippy::too_many_lines,
    reason = "end-to-end offline audio mix, parallel rasterization, and ffmpeg encoding"
)]
pub(crate) fn export_chart_video(
    parameters: &ExportParameters,
    progress: &VideoExportProgress,
) -> Result<(), ExportError> {
    progress.phase.store(PHASE_PREPARING, Ordering::Relaxed);
    if progress.is_cancelled() {
        return Err(ExportError::Cancelled);
    }

    let settings = &parameters.umiguri;
    let compiled =
        chunithm_charting::playback::CompiledChart::compile(&parameters.chart, settings.mirror, parameters.fixed_judge);

    // Prewarm CHUNITHM stage/character/note assets before rendering frames.
    if settings.skin_mode == lumina_play_settings::SkinMode::ChunithmData
        && !settings.chunithm_data_directory.is_empty()
    {
        let plan = chunithm_rendering::assets::prewarm_plan::collect_chart_prewarm_plan(&compiled);
        if let Some(pack) = chunithm_rendering::get_or_load_pack(&settings.chunithm_data_directory) {
            pack.prewarm_plan(&plan);
        }
    }
    if progress.is_cancelled() {
        return Err(ExportError::Cancelled);
    }

    let pre_roll = chunithm_gameplay::pre_chart_intro_seconds(settings);
    let start_seconds = -pre_roll;
    let last_note_seconds = parameters
        .chart
        .events
        .seconds_at(Tick(last_note_tick(&parameters.chart.notes).max(0)));

    // Decode BGM once into 48 kHz stereo PCM so video length and audio sync are exact.
    let bgm_pcm = if let Some(music_path) = parameters.music_path.as_deref().filter(|p| p.is_file()) {
        Some(
            decode_audio_stereo(music_path, EXPORT_AUDIO_RATE).map_err(|e| {
                ExportError::Failed(format!(
                    "Failed to decode audio {}: {e}",
                    music_path.display()
                ))
            })?,
        )
    } else {
        None
    };
    let bgm_offset = parameters.chart.metadata.bgm_offset;
    let bgm_end_seconds = bgm_pcm.as_ref().map_or(0.0, |pcm| {
        let length_seconds = (pcm.len() / 2) as f64 / f64::from(EXPORT_AUDIO_RATE);
        bgm_offset + length_seconds
    });

    let music_end = bgm_pcm.as_ref().map(|_| bgm_end_seconds);
    // Long enough for the longest award (ALL JUSTICE) to finish after the last note.
    let award_seconds = chunithm_gameplay::AwardTiming::new(false, true, true).result_start;
    let full_end_seconds = (last_note_seconds + award_seconds)
        .max(bgm_end_seconds)
        .max(start_seconds + 1.0);
    let end_seconds = parameters.max_duration_seconds.map_or(full_end_seconds, |capacity| {
        (start_seconds + capacity.max(0.5)).min(full_end_seconds)
    });
    let duration = (end_seconds - start_seconds).max(0.5);
    let total_frames = ((duration * f64::from(EXPORT_FPS)).ceil() as usize).max(1);
    let delta_time = 1.0 / f64::from(EXPORT_FPS);
    progress
        .total_frames
        .store(total_frames as u32, Ordering::Relaxed);
    progress.done_frames.store(0, Ordering::Relaxed);

    // Build synced 48 kHz stereo audio track: BGM aligned by `bgm_offset` + sub-frame hit SFX.
    let total_audio_frames = ((duration * f64::from(EXPORT_AUDIO_RATE)).ceil() as usize).max(1);
    let mut audio_mix = vec![0.0_f32; total_audio_frames * 2];

    if let Some(pcm) = &bgm_pcm {
        let music_start_chart_t = bgm_offset.max(0.0);
        let music_source_offset = (-bgm_offset).max(0.0);
        let source_start_frame = (music_source_offset * f64::from(EXPORT_AUDIO_RATE)).round() as usize;
        let source_start_sample = source_start_frame.saturating_mul(2);
        let destination_start_frame = ((music_start_chart_t - start_seconds).max(0.0)
            * f64::from(EXPORT_AUDIO_RATE))
        .round() as usize;
        if source_start_sample < pcm.len() {
            mix_stereo_at(
                &mut audio_mix,
                &pcm[source_start_sample..],
                destination_start_frame,
                parameters.volumes.music,
            );
        }
    }

    let ExportSoundBank {
        aisac_gains,
        voice: voices,
        result_bgm: result_bgm_pcm,
    } = load_export_sounds(settings);
    let mut result_bgm_start_frame: Option<usize> = None;
    let mut plays = ExportPlays::default();
    let mut audio_engine = chunithm_gameplay::GameEngine::new(&compiled);
    audio_engine.set_bgm_end(music_end);
    audio_engine.seek(&compiled, start_seconds);
    let input = chunithm_gameplay::InputState::default();
    let sub_delta_time = delta_time / AUDIO_SUBSTEPS_PER_FRAME as f64;
    let total_substeps = total_frames * AUDIO_SUBSTEPS_PER_FRAME;
    let effects_volume = parameters.volumes.tap;
    for step in 0..total_substeps {
        let t = start_seconds + (step as f64) * sub_delta_time;
        let events = audio_engine.update(&compiled, t, sub_delta_time, &input, settings, true);
        if events.is_empty() {
            continue;
        }
        let sample_frame =
            ((t - start_seconds).max(0.0) * f64::from(EXPORT_AUDIO_RATE)).round() as usize;
        let mut played_mask = 0u64;
        for sound_event in events {
            if sound_event == chunithm_gameplay::SoundEvent::ResultBgmStart && result_bgm_start_frame.is_none() {
                result_bgm_start_frame = Some(sample_frame);
                continue;
            }
            let Some(sound) = GameSound::of(sound_event, settings) else {
                continue;
            };
            let kind = sound.effect;
            let bit = 1u64 << kind.index();
            if (played_mask & bit) != 0 {
                continue;
            }
            played_mask |= bit;
            let frames = voices.frames(kind);
            if frames == 0 {
                continue;
            }
            let gain =
                effects_volume * aisac_gains.map_or_else(|| sound.setting_gain(), |g| g[kind.index()]);
            plays.start(&voices, kind, frames, sample_frame, gain);
        }
    }
    if let (Some(start_f), Some((bgm, loop_start, loop_end))) =
        (result_bgm_start_frame, result_bgm_pcm.as_ref())
        && *loop_end > 0
        && parameters.volumes.music > 0.0
    {
        let mut source_f = 0usize;
        for destination_f in start_f..total_audio_frames {
            if source_f >= *loop_end {
                source_f = (*loop_start).min(loop_end.saturating_sub(1));
            }
            audio_mix[destination_f * 2] += bgm[source_f * 2] * parameters.volumes.music;
            audio_mix[destination_f * 2 + 1] += bgm[source_f * 2 + 1] * parameters.volumes.music;
            source_f += 1;
        }
    }
    plays.mix_into(&mut audio_mix, &voices);

    if progress.is_cancelled() {
        return Err(ExportError::Cancelled);
    }

    // Write mixed audio to a temporary WAV next to the output (never in `/tmp`), auto-cleaned on drop.
    let out_directory = parameters
        .out_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !out_directory.exists() {
        fs::create_dir_all(out_directory)
            .map_err(|e| ExportError::Failed(format!("Failed to create output directory: {e}")))?;
    }
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let temporary_wav_path = out_directory.join(format!(
        ".lumina-export-audio-{}-{nonce}.wav",
        std::process::id()
    ));
    let _temporary_wav_guard = TemporaryFileGuard {
        path: temporary_wav_path.clone(),
    };
    write_wav_stereo_i16(&temporary_wav_path, &audio_mix, EXPORT_AUDIO_RATE)
        .map_err(ExportError::Failed)?;
    drop(audio_mix);
    drop(bgm_pcm);
    drop(voices);

    let metadata = chunithm_gameplay::ChartInformation {
        title: if parameters.chart.metadata.title.is_empty() {
            "Untitled".into()
        } else {
            parameters.chart.metadata.title.clone()
        },
        artist: parameters.chart.metadata.artist.clone(),
        difficulty: parameters.chart.metadata.difficulty,
        level: parameters.chart.metadata.play_level.clone(),
        we_attribute: parameters.chart.metadata.we_attribute.clone(),
    };

    let mut framebuffer = lumina_graphics::raster::Framebuffer::new(EXPORT_WIDTH, EXPORT_HEIGHT);
    if let Some(jacket_path) =
        panes::resolve_jacket_path(parameters.chart_path.as_deref(), &parameters.chart.metadata.jacket)
        && jacket_path.is_file()
        && let Some(texture) = panes::decode_jacket_texture(&jacket_path)
    {
        framebuffer.set_jacket(Some(texture), 1);
    }

    let mut command = ProcessCommand::new("ffmpeg");
    command.args([
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-s",
        &format!("{EXPORT_WIDTH}x{EXPORT_HEIGHT}"),
        "-r",
        &EXPORT_FPS.to_string(),
        "-i",
        "pipe:0",
        "-i",
    ]);
    command.arg(&temporary_wav_path);
    command.args([
        "-map",
        "0:v:0",
        "-map",
        "1:a:0",
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "18",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-movflags",
        "+faststart",
    ]);
    command.arg(&parameters.out_path);
    command.stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let mut child = command
        .spawn()
        .map_err(|error| ExportError::Failed(format!("Failed to launch ffmpeg: {error}")))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| ExportError::Failed("Failed to open ffmpeg stdin".to_owned()))?;
    let stderr_pipe = child.stderr.take();
    // Always drain stderr on a dedicated thread so FFmpeg can never block on a full OS pipe buffer.
    let stderr_handle = std::thread::spawn(move || {
        let mut buffer = String::new();
        if let Some(mut error) = stderr_pipe {
            let _ = error.read_to_string(&mut buffer);
        }
        buffer
    });

    progress.phase.store(PHASE_RENDERING, Ordering::Relaxed);

    let workers = std::thread::available_parallelism()
        .map_or(FALLBACK_WORKERS, usize::from)
        .clamp(1, MOST_WORKERS);
    let pixel_count = (EXPORT_WIDTH * EXPORT_HEIGHT) as usize;
    let mut worker_rgba: Vec<Vec<u8>> = (0..workers).map(|_| vec![0_u8; pixel_count * BYTES_PER_PIXEL]).collect();
    let mut worker_depth_buffer: Vec<Vec<f32>> = (0..workers).map(|_| vec![0.0_f32; pixel_count]).collect();
    let mut texture_map = lumina_graphics::raster::RasterTextureMap::new();

    let mut render_engine = chunithm_gameplay::GameEngine::new(&compiled);
    render_engine.set_bgm_end(music_end);
    render_engine.seek(&compiled, start_seconds);

    let mut frame_index = 0usize;
    let mut write_error: Option<String> = None;
    let mut cancelled = false;

    while frame_index < total_frames {
        if progress.is_cancelled() {
            cancelled = true;
            break;
        }
        let batch_length = (total_frames - frame_index).min(workers);
        let mut batch: Vec<(
            Arc<gpui::MeshData>,
            Vec<lumina_graphics::text_slot::SurfRideTextSlot>,
        )> = Vec::with_capacity(batch_length);
        for offset in 0..batch_length {
            let index = frame_index + offset;
            let t = start_seconds + (index as f64) * delta_time;
            let _ = render_engine.update(&compiled, t, delta_time, &input, settings, true);
            let text_slots = lumina_game_view::render_3d_scene_with_text(
                &mut framebuffer,
                &compiled,
                &metadata,
                &render_engine,
                &input,
                settings,
            );
            let mesh = framebuffer.finish_frame();
            lumina_graphics::raster::populate_raster_texture_map(&mesh, &mut texture_map);
            batch.push((mesh, text_slots));
        }

        let texture_map_reference = &texture_map;
        std::thread::scope(|scope| {
            let mut rgba_iter = worker_rgba.iter_mut();
            let mut depth_buffer_iter = worker_depth_buffer.iter_mut();
            for (mesh, text_slots) in &batch {
                let rgba = rgba_iter.next().expect("worker rgba buffer");
                let depth_buffer = depth_buffer_iter.next().expect("worker zbuf buffer");
                scope.spawn(move || {
                    lumina_graphics::raster::rasterize_mesh_rgba_with_map(
                        mesh,
                        EXPORT_WIDTH,
                        EXPORT_HEIGHT,
                        rgba,
                        depth_buffer,
                        texture_map_reference,
                    );
                    lumina_graphics::raster::apply_bloom_rgba(rgba, EXPORT_WIDTH, EXPORT_HEIGHT, BLOOM_STRENGTH);
                    lumina_graphics::raster::draw_text_slots_rgba(
                        rgba,
                        EXPORT_WIDTH,
                        EXPORT_HEIGHT,
                        text_slots,
                    );
                });
            }
        });

        for rgba in worker_rgba.iter().take(batch_length) {
            if let Err(error) = stdin.write_all(rgba) {
                write_error = Some(format!("ffmpeg write failed at frame {frame_index}: {error}"));
                break;
            }
            frame_index += 1;
            progress
                .done_frames
                .store(frame_index as u32, Ordering::Relaxed);
        }
        if write_error.is_some() {
            break;
        }
    }

    drop(stdin);
    if cancelled {
        let _ = child.kill();
        let _ = child.wait();
        let _ = stderr_handle.join();
        let _ = fs::remove_file(&parameters.out_path);
        return Err(ExportError::Cancelled);
    }

    progress.phase.store(PHASE_FINALIZING, Ordering::Relaxed);
    let status = child.wait().map_err(|error| {
        let _ = fs::remove_file(&parameters.out_path);
        ExportError::Failed(format!("ffmpeg wait failed: {error}"))
    })?;
    let stderr_text = stderr_handle.join().unwrap_or_default();

    if !status.success() || write_error.is_some() {
        let _ = fs::remove_file(&parameters.out_path);
        let tail = stderr_text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(ERROR_LINES)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        let message = if !tail.is_empty() {
            format!("ffmpeg failed ({status}): {tail}")
        } else if let Some(error) = write_error {
            error
        } else {
            format!("ffmpeg exited with {status}")
        };
        return Err(ExportError::Failed(message));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_mp4_extension_appends_when_missing() {
        assert_eq!(
            ensure_mp4_extension(PathBuf::from("/tmp/song.mp4")),
            PathBuf::from("/tmp/song.mp4")
        );
        assert_eq!(
            ensure_mp4_extension(PathBuf::from("/tmp/song.MP4")),
            PathBuf::from("/tmp/song.MP4")
        );
        assert_eq!(
            ensure_mp4_extension(PathBuf::from("/tmp/song")),
            PathBuf::from("/tmp/song.mp4")
        );
        assert_eq!(
            ensure_mp4_extension(PathBuf::from("/tmp/my.song")),
            PathBuf::from("/tmp/my.song.mp4")
        );
    }

    #[test]
    fn suggested_export_filename_uses_chart_stem_or_sanitized_title() {
        assert_eq!(
            suggested_export_filename(Some(Path::new("/a/b/music0159.c2s")), "Title"),
            "music0159.mp4"
        );
        assert_eq!(
            suggested_export_filename(None, "Song: A/B*"),
            "Song_ A_B_.mp4"
        );
        assert_eq!(suggested_export_filename(None, "   "), "chart.mp4");
    }

    #[test]
    fn progress_fraction_tracks_phases_and_frames() {
        let p = VideoExportProgress::new();
        assert!((p.fraction() - 0.02).abs() < 1e-4);
        p.phase.store(PHASE_RENDERING, Ordering::Relaxed);
        p.total_frames.store(100, Ordering::Relaxed);
        p.done_frames.store(50, Ordering::Relaxed);
        assert!((p.fraction() - (0.04 + 0.91 * 0.5)).abs() < 1e-4);
        p.phase.store(PHASE_FINALIZING, Ordering::Relaxed);
        assert!((p.fraction() - 0.97).abs() < 1e-4);
    }

    /// One layer of `frames` frames at `level`, without an envelope but releasing over `release` frames.
    fn flat(level: f32, frames: usize, release: u32) -> Vec<SoundLayer> {
        vec![SoundLayer {
            stereo: vec![level; frames * 2],
            envelope: Envelope {
                release,
                ..Envelope::without_envelope(EXPORT_AUDIO_RATE)
            },
        }]
    }

    #[test]
    fn a_full_voice_limit_stops_its_oldest_play_over_the_release() {
        use chunithm_audio::VoiceLimitScope;

        let limit = VoiceLimit {
            scope: VoiceLimitScope::Cue(SoundEffect::AirCrush),
            limit: 1,
        };
        let mut limits: [Vec<VoiceLimit>; SoundEffect::COUNT] = std::array::from_fn(|_| Vec::new());
        limits[SoundEffect::AirCrush.index()] = vec![limit];
        let mut layers: [Vec<SoundLayer>; SoundEffect::COUNT] = std::array::from_fn(|_| Vec::new());
        layers[SoundEffect::AirCrush.index()] = flat(0.4, 48_000, 100);
        layers[SoundEffect::Tap.index()] = flat(0.1, 48_000, 100);
        let voices = ExportVoices { limits, layers };

        let mut plays = ExportPlays::default();
        // Forty crush steps 50 ms apart and an unlimited tap under them.
        plays.start(&voices, SoundEffect::Tap, 48_000, 0, 1.0);
        for i in 0..40 {
            plays.start(&voices, SoundEffect::AirCrush, 48_000, i * 2400, 1.0);
        }
        let mut buffer = vec![0.0_f32; 48_000 * 3 * 2];
        plays.mix_into(&mut buffer, &voices);

        let at = |f: usize| buffer[f * 2];
        // 50 frames into a step: the new play, the stolen one half faded, and the tap.
        assert!((at(10 * 2400 + 50) - (0.4 + 0.2 + 0.1)).abs() < 1e-4);
        // Past the release only one crush play sounds.
        assert!((at(10 * 2400 + 500) - 0.5).abs() < 1e-4);
        assert!((at(39 * 2400 + 48_000 - 1) - 0.4).abs() < 1e-4);
    }

    #[test]
    fn a_full_voice_pool_cuts_off_the_play_that_took_its_voice_first() {
        let mut layers: [Vec<SoundLayer>; SoundEffect::COUNT] = std::array::from_fn(|_| Vec::new());
        layers[SoundEffect::Tap.index()] = flat(1.0 / 1024.0, 1000, 256);
        layers[SoundEffect::Air.index()] = flat(1.0, 1000, 256);
        let voices = ExportVoices {
            limits: std::array::from_fn(|_| Vec::new()),
            layers,
        };

        let mut plays = ExportPlays::default();
        plays.start(&voices, SoundEffect::Air, 1000, 0, 1.0);
        for i in 1..=VOICE_POOL_SIZE {
            plays.start(&voices, SoundEffect::Tap, 1000, i, 1.0);
        }
        let mut buffer = vec![0.0_f32; 2000 * 2];
        plays.mix_into(&mut buffer, &voices);

        #[expect(clippy::cast_precision_loss, reason = "a pool of 153")]
        let taps = |n: usize| n as f32 / 1024.0;
        // One frame before the pool overflows the air play still sounds; from then on it is gone.
        let full = buffer[(VOICE_POOL_SIZE - 1) * 2];
        assert!(
            (full - (1.0 + taps(VOICE_POOL_SIZE - 1))).abs() < 1e-4,
            "{full}"
        );
        let over = buffer[VOICE_POOL_SIZE * 2];
        assert!((over - taps(VOICE_POOL_SIZE)).abs() < 1e-4, "{over}");
    }
}
