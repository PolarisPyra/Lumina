//! Full-chart 1080p60 H.264/AAC MP4 video export with synced BGM + hit SFX and live progress.

use std::fs;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use margrete_audio::{
    ChunithmMixConfig, ChunithmSeBank, UmiguriSe, Volumes, decode_audio_stereo_f32, decode_umiguri_se_stereo,
    mix_stereo_at, write_wav_stereo_i16,
};
use margrete_model::{Chart, Note, Tick};

use super::panes;

pub(crate) const EXPORT_WIDTH: u32 = 1920;
pub(crate) const EXPORT_HEIGHT: u32 = 1080;
pub(crate) const EXPORT_FPS: u32 = 60;
pub(crate) const EXPORT_AUDIO_RATE: u32 = 48_000;
const AUDIO_SUBSTEPS_PER_FRAME: usize = 4;

pub(super) const PHASE_PREPARING: u8 = 0;
pub(super) const PHASE_RENDERING: u8 = 1;
pub(super) const PHASE_FINALIZING: u8 = 2;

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
            PHASE_PREPARING => 0.02,
            PHASE_FINALIZING => 0.97,
            _ => {
                let total = self.total_frames.load(Ordering::Relaxed);
                if total == 0 {
                    0.04
                } else {
                    let done = self.done_frames.load(Ordering::Relaxed).min(total);
                    0.04 + 0.91 * (done as f32 / total as f32)
                }
            }
        }
    }
}

/// Parameters snapshot captured on the UI thread when starting a chart video export.
#[derive(Debug, Clone)]
pub(crate) struct ExportParams {
    pub(crate) chart: Chart,
    pub(crate) chart_path: Option<PathBuf>,
    pub(crate) umiguri: umiguri::UmiguriSettings,
    pub(crate) fixed_judge: bool,
    pub(crate) music_path: Option<PathBuf>,
    pub(crate) volumes: Volumes,
    pub(crate) out_path: PathBuf,
    pub(crate) max_duration_secs: Option<f64>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ExportError {
    Cancelled,
    Failed(String),
}

/// Ensures the chosen output path ends with `.mp4`.
#[must_use]
pub(crate) fn ensure_mp4_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) {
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
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '_' } else { c })
        .collect();
    let trimmed = sanitized.trim().trim_matches('.');
    let stem = if trimmed.is_empty() { "chart" } else { trimmed };
    format!("{stem}.mp4")
}

/// RAII cleanup guard for temporary files written alongside the export output.
struct TempFileGuard {
    path: PathBuf,
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn last_note_tick(notes: &[Note]) -> i32 {
    notes.iter().map(|n| n.tick.0.max(last_note_tick(&n.children))).max().unwrap_or(0)
}

fn sound_event_to_se(ev: umiguri::SoundEvent, u: &umiguri::UmiguriSettings) -> Option<(UmiguriSe, u8)> {
    Some(match ev {
        umiguri::SoundEvent::Guide | umiguri::SoundEvent::JudgeAlert => (UmiguriSe::Guide, u.vol_guide),
        umiguri::SoundEvent::Metronome => (UmiguriSe::Metronome, u.vol_guide),
        umiguri::SoundEvent::SkillIn => (UmiguriSe::SkillIn, u.vol_skill),
        umiguri::SoundEvent::Tap => (UmiguriSe::Tap, u.vol_tap),
        umiguri::SoundEvent::ExTap => (UmiguriSe::ExTap, u.vol_extap),
        umiguri::SoundEvent::Flick => (UmiguriSe::Flick, u.vol_flick),
        umiguri::SoundEvent::HoldStep => (UmiguriSe::HoldStep, u.vol_slide),
        umiguri::SoundEvent::SlideStep => (UmiguriSe::SlideStep, u.vol_slide),
        umiguri::SoundEvent::AirUp => (UmiguriSe::Air, u.vol_air),
        umiguri::SoundEvent::AirDown => (UmiguriSe::AirDown, u.vol_air),
        umiguri::SoundEvent::AirHold => (UmiguriSe::AirHold, u.vol_air),
        umiguri::SoundEvent::AirAction => (UmiguriSe::AirAction, u.vol_air),
        umiguri::SoundEvent::AirCrush => (UmiguriSe::AirCrush, u.vol_air),
        umiguri::SoundEvent::Attack => (UmiguriSe::Attack, u.vol_tap),
        umiguri::SoundEvent::Miss => (UmiguriSe::Miss, u.vol_tap),
        umiguri::SoundEvent::Damage => (UmiguriSe::Damage, u.vol_tap),
        umiguri::SoundEvent::ResultFullCombo => (UmiguriSe::ResultFullCombo, 10),
        umiguri::SoundEvent::ResultPerfect => (UmiguriSe::ResultPerfect, 10),
        umiguri::SoundEvent::SystemTransition => (UmiguriSe::SystemTransition, 10),
        umiguri::SoundEvent::ResultSuccess => (UmiguriSe::ResultSuccess, 10),
        umiguri::SoundEvent::ResultFailed => (UmiguriSe::ResultFailed, 10),
        umiguri::SoundEvent::ResultScore => (UmiguriSe::ResultScore, 10),
        umiguri::SoundEvent::ResultRankS => (UmiguriSe::ResultRankS, 10),
        umiguri::SoundEvent::ResultRankSPlus => (UmiguriSe::ResultRankSPlus, 10),
        umiguri::SoundEvent::ResultRankSS => (UmiguriSe::ResultRankSS, 10),
        umiguri::SoundEvent::ResultRankSSPlus => (UmiguriSe::ResultRankSSPlus, 10),
        umiguri::SoundEvent::ResultRankSSS => (UmiguriSe::ResultRankSSS, 10),
        umiguri::SoundEvent::ResultRankSSSPlus => (UmiguriSe::ResultRankSSSPlus, 10),
        umiguri::SoundEvent::ResultDetail => (UmiguriSe::ResultDetail, 10),
        umiguri::SoundEvent::ResultRatingEffect => (UmiguriSe::ResultRatingEffect, 10),
        umiguri::SoundEvent::ResultRatingEffectRainbow => (UmiguriSe::ResultRatingEffectRainbow, 10),
        umiguri::SoundEvent::ResultWindow => (UmiguriSe::ResultWindow, 10),
        umiguri::SoundEvent::VoiceFullCombo => (UmiguriSe::VoiceFullCombo, 10),
        umiguri::SoundEvent::VoiceAllJustice => (UmiguriSe::VoiceAllJustice, 10),
        umiguri::SoundEvent::VoiceNewRecord => (UmiguriSe::VoiceNewRecord, 10),
        umiguri::SoundEvent::VoiceRank(rank) => (
            match rank {
                umiguri::Rank::D => UmiguriSe::VoiceRankD,
                umiguri::Rank::C => UmiguriSe::VoiceRankC,
                umiguri::Rank::B => UmiguriSe::VoiceRankB,
                umiguri::Rank::BB => UmiguriSe::VoiceRankBB,
                umiguri::Rank::BBB => UmiguriSe::VoiceRankBBB,
                umiguri::Rank::A => UmiguriSe::VoiceRankA,
                umiguri::Rank::AA => UmiguriSe::VoiceRankAA,
                umiguri::Rank::AAA => UmiguriSe::VoiceRankAAA,
                umiguri::Rank::S => UmiguriSe::VoiceRankS,
                umiguri::Rank::SPlus => UmiguriSe::VoiceRankSPlus,
                umiguri::Rank::SS => UmiguriSe::VoiceRankSS,
                umiguri::Rank::SSPlus => UmiguriSe::VoiceRankSSPlus,
                umiguri::Rank::SSS => UmiguriSe::VoiceRankSSS,
                umiguri::Rank::SSSPlus => UmiguriSe::VoiceRankSSSPlus,
            },
            10,
        ),
        umiguri::SoundEvent::ResultBgmStart | umiguri::SoundEvent::ResultBgmStop => return None,
    })
}

type ExportSeBank = (
    [Vec<f32>; UmiguriSe::COUNT],
    Option<[f32; UmiguriSe::COUNT]>,
    [bool; UmiguriSe::COUNT],
    Option<(Vec<f32>, usize, usize)>,
);

fn load_export_se_bank(settings: &umiguri::UmiguriSettings) -> ExportSeBank {
    let mix = ChunithmMixConfig {
        vol_guide: settings.vol_guide,
        vol_tap: settings.vol_tap,
        vol_extap: settings.vol_extap,
        vol_slide: settings.vol_slide,
        vol_air: settings.vol_air,
        vol_flick: settings.vol_flick,
        vol_skill: settings.vol_skill,
        tap_se_kind: settings.tap_se_kind,
        pc_balance: settings.pc_se_balance,
    };
    let use_chunithm = settings.skin_mode == umiguri::SkinMode::ChunithmData;
    let chu = (use_chunithm && !settings.chunithm_data_dir.is_empty())
        .then(|| ChunithmSeBank::load(Path::new(&settings.chunithm_data_dir)))
        .flatten();
    let result_bgm = chu.as_ref().and_then(|bank| bank.result_bgm_pcm(EXPORT_AUDIO_RATE));
    let aisac_gains = chu.as_ref().map(|bank| UmiguriSe::ALL.map(|kind| bank.eval_playback_gain(kind, &mix)));
    let monophonic = UmiguriSe::ALL.map(|kind| {
        chu.as_ref().map_or(kind == UmiguriSe::AirCrush, |bank| bank.is_monophonic(kind))
    });
    let se = UmiguriSe::ALL.map(|kind| {
        if use_chunithm {
            // Never fall back to UMIGURI or synthesized WAVs in CHUNITHM mode.
            chu.as_ref()
                .and_then(|bank| bank.stereo_pcm_for_mix(kind, &mix, EXPORT_AUDIO_RATE))
                .unwrap_or_default()
        } else {
            decode_umiguri_se_stereo(kind, EXPORT_AUDIO_RATE)
        }
    });
    (se, aisac_gains, monophonic, result_bgm)
}

/// Mixes a monophonic SE (choking any previous tail over a 3 ms fade-out on retrigger,
/// matching the single-voice note channels of `chusanApp.exe` and `chu.acb` `Op 79 = 1`).
fn mix_monophonic_at(
    dst: &mut [f32],
    active_end: &mut usize,
    src: &[f32],
    start_frame: usize,
    gain: f32,
    sample_rate: u32,
) {
    let dst_frames = dst.len() / 2;
    if start_frame >= dst_frames || src.len() < 2 {
        return;
    }
    let fade_frames = ((sample_rate as usize) * 3 / 1000).max(1);
    if start_frame < *active_end {
        let prev_end = (*active_end).min(dst_frames);
        let fade_end = (start_frame + fade_frames).min(prev_end);
        for f in start_frame..fade_end {
            #[expect(clippy::cast_precision_loss, reason = "3 ms fade frame count is ~144")]
            let env = 1.0 - (f - start_frame) as f32 / fade_frames as f32;
            dst[f * 2] *= env;
            dst[f * 2 + 1] *= env;
        }
        if fade_end < prev_end {
            dst[fade_end * 2..prev_end * 2].fill(0.0);
        }
    }
    mix_stereo_at(dst, src, start_frame, gain);
    let new_end = (start_frame + src.len() / 2).min(dst_frames);
    *active_end = new_end;
}

/// Renders the entire chart as a 1920x1080 60fps H.264/AAC `.mp4` with synced BGM + hit SFX.
#[expect(clippy::too_many_lines, reason = "end-to-end offline audio mix, parallel rasterization, and ffmpeg encoding")]
pub(crate) fn export_chart_video(params: &ExportParams, progress: &VideoExportProgress) -> Result<(), ExportError> {
    progress.phase.store(PHASE_PREPARING, Ordering::Relaxed);
    if progress.is_cancelled() {
        return Err(ExportError::Cancelled);
    }

    let settings = &params.umiguri;
    let compiled = umiguri::CompiledChart::compile(&params.chart, settings.mirror, params.fixed_judge);

    // Prewarm CHUNITHM stage/character/note assets before rendering frames.
    if settings.skin_mode == umiguri::SkinMode::ChunithmData && !settings.chunithm_data_dir.is_empty() {
        let plan = umiguri::chunithm_fs::collect_chart_prewarm_plan(&compiled);
        if let Some(pack) = umiguri::chunithm_fs::get_or_load_pack(&settings.chunithm_data_dir) {
            pack.prewarm_plan(&plan);
        }
    }
    if progress.is_cancelled() {
        return Err(ExportError::Cancelled);
    }

    let pre_roll = umiguri::pre_chart_intro_secs(settings);
    let start_secs = -pre_roll;
    let last_note_secs = params.chart.events.seconds_at(Tick(last_note_tick(&params.chart.notes).max(0)));

    // Decode BGM once into 48 kHz stereo PCM so video length and audio sync are exact.
    let bgm_pcm = if let Some(music_path) = params.music_path.as_deref().filter(|p| p.is_file()) {
        Some(decode_audio_stereo_f32(music_path, EXPORT_AUDIO_RATE).map_err(ExportError::Failed)?)
    } else {
        None
    };
    let bgm_offset = params.chart.meta.bgm_offset;
    let bgm_end_secs = bgm_pcm.as_ref().map_or(0.0, |pcm| {
        let len_secs = (pcm.len() / 2) as f64 / f64::from(EXPORT_AUDIO_RATE);
        bgm_offset + len_secs
    });

    let full_end_secs = (last_note_secs + 2.0).max(bgm_end_secs).max(start_secs + 1.0);
    let end_secs = params.max_duration_secs.map_or(full_end_secs, |cap| (start_secs + cap.max(0.5)).min(full_end_secs));
    let duration = (end_secs - start_secs).max(0.5);
    let total_frames = ((duration * f64::from(EXPORT_FPS)).ceil() as usize).max(1);
    let dt = 1.0 / f64::from(EXPORT_FPS);
    progress.total_frames.store(total_frames as u32, Ordering::Relaxed);
    progress.done_frames.store(0, Ordering::Relaxed);

    // Build synced 48 kHz stereo audio track: BGM aligned by `bgm_offset` + sub-frame hit SFX.
    let total_audio_frames = ((duration * f64::from(EXPORT_AUDIO_RATE)).ceil() as usize).max(1);
    let mut audio_mix = vec![0.0_f32; total_audio_frames * 2];

    if let Some(pcm) = &bgm_pcm {
        let music_start_chart_t = bgm_offset.max(0.0);
        let music_src_offset = (-bgm_offset).max(0.0);
        let src_start_frame = (music_src_offset * f64::from(EXPORT_AUDIO_RATE)).round() as usize;
        let src_start_sample = src_start_frame.saturating_mul(2);
        let dst_start_frame = ((music_start_chart_t - start_secs).max(0.0) * f64::from(EXPORT_AUDIO_RATE)).round() as usize;
        if src_start_sample < pcm.len() {
            mix_stereo_at(&mut audio_mix, &pcm[src_start_sample..], dst_start_frame, params.volumes.music);
        }
    }

    let (se_bank, aisac_gains, monophonic, result_bgm_pcm) = load_export_se_bank(settings);
    let mut result_bgm_start_frame: Option<usize> = None;
    let mut mono_mixes: [Option<(Vec<f32>, usize)>; UmiguriSe::COUNT] = [const { None }; UmiguriSe::COUNT];
    let mut audio_engine = umiguri::GameEngine::new(&compiled);
    audio_engine.seek(&compiled, start_secs);
    let input = umiguri::InputState::default();
    let sub_dt = dt / AUDIO_SUBSTEPS_PER_FRAME as f64;
    let total_substeps = total_frames * AUDIO_SUBSTEPS_PER_FRAME;
    let master_se = params.volumes.tap;
    for step in 0..total_substeps {
        let t = start_secs + (step as f64) * sub_dt;
        let events = audio_engine.update(&compiled, t, sub_dt, &input, settings, true);
        if events.is_empty() {
            continue;
        }
        let sample_frame = ((t - start_secs).max(0.0) * f64::from(EXPORT_AUDIO_RATE)).round() as usize;
        let mut played_mask = 0u64;
        for ev in events {
            if ev == umiguri::SoundEvent::ResultBgmStart && result_bgm_start_frame.is_none() {
                result_bgm_start_frame = Some(sample_frame);
                continue;
            }
            let Some((kind, vol)) = sound_event_to_se(ev, settings) else { continue };
            let bit = 1u64 << kind.index();
            if (played_mask & bit) != 0 {
                continue;
            }
            played_mask |= bit;
            let src = &se_bank[kind.index()];
            if src.is_empty() {
                continue;
            }
            let gain = master_se
                * aisac_gains.map_or_else(|| f32::from(vol) / 10.0, |g| g[kind.index()]);
            if monophonic[kind.index()] {
                // Sounds on one retail note channel share a buffer, so they cut each other off.
                let channel = kind.note_channel().unwrap_or(kind);
                let (buf, active_end) =
                    mono_mixes[channel.index()].get_or_insert_with(|| (vec![0.0_f32; total_audio_frames * 2], 0));
                mix_monophonic_at(buf, active_end, src, sample_frame, gain, EXPORT_AUDIO_RATE);
            } else {
                mix_stereo_at(&mut audio_mix, src, sample_frame, gain);
            }
        }
    }
    if let (Some(start_f), Some((bgm, loop_start, loop_end))) = (result_bgm_start_frame, result_bgm_pcm.as_ref())
        && *loop_end > 0
        && params.volumes.music > 0.0
    {
        let mut src_f = 0usize;
        for dst_f in start_f..total_audio_frames {
            if src_f >= *loop_end {
                src_f = (*loop_start).min(loop_end.saturating_sub(1));
            }
            audio_mix[dst_f * 2] += bgm[src_f * 2] * params.volumes.music;
            audio_mix[dst_f * 2 + 1] += bgm[src_f * 2 + 1] * params.volumes.music;
            src_f += 1;
        }
    }
    for slot in &mut mono_mixes {
        if let Some((buf, _)) = slot.take() {
            for (dst, src) in audio_mix.iter_mut().zip(&buf) {
                *dst += *src;
            }
        }
    }

    if progress.is_cancelled() {
        return Err(ExportError::Cancelled);
    }

    // Write mixed audio to a temporary WAV next to the output (never in `/tmp`), auto-cleaned on drop.
    let out_dir = params.out_path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    if !out_dir.exists() {
        fs::create_dir_all(out_dir).map_err(|e| ExportError::Failed(format!("Failed to create output directory: {e}")))?;
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let temp_wav_path = out_dir.join(format!(".lumina-export-audio-{}-{nonce}.wav", std::process::id()));
    let _temp_wav_guard = TempFileGuard { path: temp_wav_path.clone() };
    write_wav_stereo_i16(&temp_wav_path, &audio_mix, EXPORT_AUDIO_RATE).map_err(ExportError::Failed)?;
    drop(audio_mix);
    drop(bgm_pcm);
    drop(se_bank);

    let meta = umiguri::ChartMeta {
        title: if params.chart.meta.title.is_empty() { "Untitled".into() } else { params.chart.meta.title.clone() },
        artist: params.chart.meta.artist.clone(),
        difficulty: params.chart.meta.difficulty,
        level: params.chart.meta.play_level.clone(),
        we_attribute: params.chart.meta.we_attribute.clone(),
    };

    let mut fb = umiguri::raster::Framebuffer::new(EXPORT_WIDTH, EXPORT_HEIGHT);
    if let Some(jacket_path) = panes::resolve_jacket_path(params.chart_path.as_deref(), &params.chart.meta.jacket)
        && jacket_path.is_file()
        && let Some(tex) = panes::decode_jacket_texture(&jacket_path)
    {
        fb.set_jacket(Some(tex), 1);
    }

    let mut cmd = ProcessCommand::new("ffmpeg");
    cmd.args([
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
    cmd.arg(&temp_wav_path);
    cmd.args([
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
    cmd.arg(&params.out_path);
    cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|err| ExportError::Failed(format!("Failed to launch ffmpeg: {err}")))?;
    let mut stdin = child.stdin.take().ok_or_else(|| ExportError::Failed("Failed to open ffmpeg stdin".to_owned()))?;
    let stderr_pipe = child.stderr.take();
    // Always drain stderr on a dedicated thread so FFmpeg can never block on a full OS pipe buffer.
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = String::new();
        if let Some(mut err) = stderr_pipe {
            let _ = err.read_to_string(&mut buf);
        }
        buf
    });

    progress.phase.store(PHASE_RENDERING, Ordering::Relaxed);

    let workers = std::thread::available_parallelism().map_or(2, usize::from).clamp(1, 8);
    let pixel_count = (EXPORT_WIDTH * EXPORT_HEIGHT) as usize;
    let mut worker_rgba: Vec<Vec<u8>> = (0..workers).map(|_| vec![0_u8; pixel_count * 4]).collect();
    let mut worker_zbuf: Vec<Vec<f32>> = (0..workers).map(|_| vec![0.0_f32; pixel_count]).collect();
    let mut tex_map = umiguri::raster::RasterTexMap::new();

    let mut render_engine = umiguri::GameEngine::new(&compiled);
    render_engine.seek(&compiled, start_secs);

    let mut frame_idx = 0usize;
    let mut write_err: Option<String> = None;
    let mut cancelled = false;

    while frame_idx < total_frames {
        if progress.is_cancelled() {
            cancelled = true;
            break;
        }
        let batch_len = (total_frames - frame_idx).min(workers);
        let mut batch: Vec<(Arc<gpui::MeshData>, Vec<umiguri::surfride::SurfRideTextSlot>)> =
            Vec::with_capacity(batch_len);
        for offset in 0..batch_len {
            let idx = frame_idx + offset;
            let t = start_secs + (idx as f64) * dt;
            let _ = render_engine.update(&compiled, t, dt, &input, settings, true);
            let text_slots =
                umiguri::render::render_3d_scene_with_text(&mut fb, &compiled, &meta, &render_engine, &input, settings);
            let mesh = fb.finish_frame();
            umiguri::raster::populate_raster_tex_map(&mesh, &mut tex_map);
            batch.push((mesh, text_slots));
        }

        let tex_map_ref = &tex_map;
        std::thread::scope(|scope| {
            let mut rgba_iter = worker_rgba.iter_mut();
            let mut zbuf_iter = worker_zbuf.iter_mut();
            for (mesh, text_slots) in &batch {
                let rgba = rgba_iter.next().expect("worker rgba buffer");
                let zbuf = zbuf_iter.next().expect("worker zbuf buffer");
                scope.spawn(move || {
                    umiguri::raster::rasterize_mesh_rgba_with_map(
                        mesh,
                        EXPORT_WIDTH,
                        EXPORT_HEIGHT,
                        rgba,
                        zbuf,
                        tex_map_ref,
                    );
                    umiguri::raster::apply_bloom_rgba(rgba, EXPORT_WIDTH, EXPORT_HEIGHT, 0.22);
                    umiguri::raster::draw_text_slots_rgba(rgba, EXPORT_WIDTH, EXPORT_HEIGHT, text_slots);
                });
            }
        });

        for rgba in worker_rgba.iter().take(batch_len) {
            if let Err(err) = stdin.write_all(rgba) {
                write_err = Some(format!("ffmpeg write failed at frame {frame_idx}: {err}"));
                break;
            }
            frame_idx += 1;
            progress.done_frames.store(frame_idx as u32, Ordering::Relaxed);
        }
        if write_err.is_some() {
            break;
        }
    }

    drop(stdin);
    if cancelled {
        let _ = child.kill();
        let _ = child.wait();
        let _ = stderr_handle.join();
        let _ = fs::remove_file(&params.out_path);
        return Err(ExportError::Cancelled);
    }

    progress.phase.store(PHASE_FINALIZING, Ordering::Relaxed);
    let status = child.wait().map_err(|err| {
        let _ = fs::remove_file(&params.out_path);
        ExportError::Failed(format!("ffmpeg wait failed: {err}"))
    })?;
    let stderr_text = stderr_handle.join().unwrap_or_default();

    if !status.success() || write_err.is_some() {
        let _ = fs::remove_file(&params.out_path);
        let tail = stderr_text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        let msg = if !tail.is_empty() {
            format!("ffmpeg failed ({status}): {tail}")
        } else if let Some(err) = write_err {
            err
        } else {
            format!("ffmpeg exited with {status}")
        };
        return Err(ExportError::Failed(msg));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_mp4_extension_appends_when_missing() {
        assert_eq!(ensure_mp4_extension(PathBuf::from("/tmp/song.mp4")), PathBuf::from("/tmp/song.mp4"));
        assert_eq!(ensure_mp4_extension(PathBuf::from("/tmp/song.MP4")), PathBuf::from("/tmp/song.MP4"));
        assert_eq!(ensure_mp4_extension(PathBuf::from("/tmp/song")), PathBuf::from("/tmp/song.mp4"));
        assert_eq!(ensure_mp4_extension(PathBuf::from("/tmp/my.song")), PathBuf::from("/tmp/my.song.mp4"));
    }

    #[test]
    fn suggested_export_filename_uses_chart_stem_or_sanitized_title() {
        assert_eq!(suggested_export_filename(Some(Path::new("/a/b/music0159.c2s")), "Title"), "music0159.mp4");
        assert_eq!(suggested_export_filename(None, "Song: A/B*"), "Song_ A_B_.mp4");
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

    #[test]
    fn monophonic_mix_chokes_rapid_crush_triggers_without_stacking() {
        let sr = 48_000_u32;
        let hit = vec![0.4_f32; sr as usize * 2 * 2]; // 2-second sustained stereo hit at 0.4
        let mut buf = vec![0.0_f32; sr as usize * 4 * 2];
        let mut active_end = 0usize;
        // Fire 40 rapid crush steps spaced 50 ms apart (2400 frames).
        for i in 0..40 {
            mix_monophonic_at(&mut buf, &mut active_end, &hit, i * 2400, 1.0, sr);
        }
        // Past the 3 ms crossfade window of each retrigger, amplitude must remain <= 0.4 (1 voice),
        // never stacking to 40 * 0.4 = 16.0.
        let mid_frame = 20 * 2400 + 500;
        assert!(
            (buf[mid_frame * 2] - 0.4).abs() < 1e-4,
            "rapid monophonic triggers must stay at single-voice level 0.4, got {}",
            buf[mid_frame * 2]
        );
        let max_amp = buf.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
        assert!(max_amp <= 0.81, "peak during 3ms crossfade must never exceed 2x single hit, got {max_amp}");
    }
}
