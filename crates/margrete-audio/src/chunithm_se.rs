use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::engine::UmiguriSe;

const ADX_KEY_START: u16 = 0x03f9;
const ADX_KEY_MULT: u16 = 0x0265;
const ADX_KEY_ADD: u16 = 0x0dff;

#[derive(Debug, Clone)]
pub(crate) struct DecodedSe {
    pub(crate) samples: Vec<f32>,
    pub(crate) channels: u16,
    pub(crate) sample_rate: u32,
}

#[derive(Debug, Clone)]
pub struct ChunithmSeBank {
    pub(crate) source_dir: PathBuf,
    pub(crate) voices: [Option<DecodedSe>; UmiguriSe::COUNT],
}

impl ChunithmSeBank {
    #[must_use]
    pub fn load(dir: &Path) -> Option<Self> {
        let acb_path = resolve_chu_acb(dir)?;
        let data = std::fs::read(&acb_path).ok()?;
        let root_rows = parse_utf(&data, 0)?;
        let root = root_rows.first()?;

        let awb = root.get("AwbFile")?.as_bytes()?;
        let wf_rows = parse_utf(root.get("WaveformTable")?.as_bytes()?, 0)?;
        let cn_rows = parse_utf(root.get("CueNameTable")?.as_bytes()?, 0)?;
        let cue_rows = parse_utf(root.get("CueTable")?.as_bytes()?, 0)?;
        let synth_rows = parse_utf(root.get("SynthTable")?.as_bytes()?, 0)?;
        let synth_cmd_rows = root
            .get("SynthCommandTable")
            .and_then(UtfVal::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .unwrap_or_default();
        let seq_rows = parse_utf(root.get("SequenceTable")?.as_bytes()?, 0)?;
        let seq_cmd_rows = root
            .get("SeqCommandTable")
            .and_then(UtfVal::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .unwrap_or_default();
        let track_rows = parse_utf(root.get("TrackTable")?.as_bytes()?, 0)?;
        let tevent_rows = parse_utf(root.get("TrackEventTable")?.as_bytes()?, 0)?;
        let tcmd_rows = parse_utf(root.get("TrackCommandTable")?.as_bytes()?, 0)?;

        let afs = parse_afs2(awb)?;

        let mut cue_by_name: HashMap<&str, usize> = HashMap::with_capacity(cn_rows.len());
        for row in &cn_rows {
            if let (Some(name), Some(idx)) = (row.get("CueName").and_then(UtfVal::as_str), row.get("CueIndex").and_then(UtfVal::as_u32)) {
                cue_by_name.insert(name, idx as usize);
            }
        }

        let ctx = AcbCtx {
            awb,
            afs: &afs,
            wf_rows: &wf_rows,
            cue_rows: &cue_rows,
            synth_rows: &synth_rows,
            synth_cmd_rows: &synth_cmd_rows,
            seq_rows: &seq_rows,
            seq_cmd_rows: &seq_cmd_rows,
            track_rows: &track_rows,
            tevent_rows: &tevent_rows,
            tcmd_rows: &tcmd_rows,
            cue_by_name: &cue_by_name,
        };

        let voices = [
            ctx.decode_cue("se_touch_answer", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.11, 0.42, None)),
            ctx.decode_cue("se_touch_tap_jcritical_action", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.11, 0.42, None)),
            ctx.decode_cue("se_touch_chara_laser", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.10, 0.36, Some((0.25, 6000.0)))),
            ctx.decode_cue("se_touch_flick_jcritical", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.10, 0.36, Some((0.25, 5500.0)))),
            // `se_touch_slide_jcritical` in `chu.acb` has seqCmd vol=80 vs tap vol=190 (-7.5 dB)
            // and a 20 ms EG attack + 100 ms decay (`op 37`/`38`), making it a soft release/joint
            // shimmer rather than a loud percussive hit sound.
            ctx.decode_cue("se_touch_slide_jcritical", TrackPick::AllUnmuted(2))
                .map(|s| shape_soft_decay(s, 0.10, 0.25))
                .map(|s| normalize_se(s, 0.032, 0.12, Some((0.35, 5000.0)))),
            ctx.decode_cue("se_air_cut_up", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.10, 0.34, Some((0.45, 4200.0)))),
            ctx.decode_cue("se_air_cut_down", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.10, 0.34, Some((0.45, 4200.0)))),
            ctx.decode_cue("se_air_hold_in", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.09, 0.30, Some((0.48, 3800.0)))),
            ctx.decode_cue("se_air_hold_beat", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.09, 0.30, Some((0.48, 3800.0)))),
            // `se_air_cut_break` (`CueId = 578`, `FixSE_Airhold_Jcritical`, `Op 79 = 1`) mixes
            // `mid=55` (`Op 32` bandpass `cof_low=0.25`) + `mid=56` (`Op 31` HighShelf 3700 Hz
            // -12.76 dB) with seqCmd `vol=1.14`, `pitch=+100c`. Per-track CRI filters preserve its
            // bright shatter without a blanket low-pass muffling it.
            ctx.decode_cue("se_air_cut_break", TrackPick::AllUnmuted(2))
                .map(|s| normalize_se(s, 0.13, 0.46, None)),
            ctx.decode_cue("se_touch_tap_attack_action", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.10, 0.38, None)),
            ctx.decode_cue("se_touch_tap_miss", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.09, 0.36, None)),
            ctx.decode_cue("se_touch_nontap_miss", TrackPick::FirstUnmuted)
                .map(|s| normalize_se(s, 0.09, 0.36, None)),
        ];

        if voices.iter().all(Option::is_none) {
            return None;
        }
        Some(Self { source_dir: dir.to_path_buf(), voices })
    }

    /// Returns a stereo interleaved `f32` copy of the decoded CHUNITHM SE resampled to `dst_rate`.
    #[must_use]
    pub fn stereo_pcm(&self, kind: UmiguriSe, dst_rate: u32) -> Option<Vec<f32>> {
        let se = self.voices[kind.index()].as_ref()?;
        Some(crate::engine::resample_to_stereo(&se.samples, se.channels, se.sample_rate, dst_rate))
    }
}

fn resolve_chu_acb(input: &Path) -> Option<PathBuf> {
    if input.as_os_str().is_empty() {
        return None;
    }
    let candidates = [
        input.join("App/data/sound/chu.acb"),
        input.join("data/sound/chu.acb"),
        input.join("sound/chu.acb"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

#[derive(Clone, Copy)]
enum TrackPick {
    FirstUnmuted,
    AllUnmuted(usize),
}

#[derive(Clone, Copy, Debug)]
struct BiquadSpec {
    filter_type: u8,
    freq_hz: u16,
    q_x100: u16,
    gain_x100: u16,
}

#[derive(Clone, Copy, Debug)]
struct BandpassSpec {
    cof_low_x10000: u16,
    cof_high_x10000: u16,
}

#[derive(Clone, Copy)]
struct CmdParams {
    muted: bool,
    pitch_cents: i32,
    vol_scale: f32,
    attack_ms: u16,
    biquad: Option<BiquadSpec>,
    bandpass: Option<BandpassSpec>,
}

impl Default for CmdParams {
    fn default() -> Self {
        Self {
            muted: false,
            pitch_cents: 0,
            vol_scale: 1.0,
            attack_ms: 0,
            biquad: None,
            bandpass: None,
        }
    }
}

fn parse_cmd_params(rows: &[HashMap<&str, UtfVal<'_>>], cmd_idx: usize) -> CmdParams {
    let mut out = CmdParams::default();
    let Some(cmd) = rows.get(cmd_idx).and_then(|r| r.get("Command")).and_then(UtfVal::as_bytes) else {
        return out;
    };
    let mut pos = 0;
    while pos + 3 <= cmd.len() {
        let op = read_be_u16(cmd, pos);
        let sz = usize::from(cmd[pos + 2]);
        let end = pos.saturating_add(3 + sz);
        if end > cmd.len() {
            break;
        }
        match op {
            5 if sz == 2 => {
                out.pitch_cents += i32::from(i16::from_be_bytes([cmd[pos + 3], cmd[pos + 4]]));
            }
            31 if sz == 7 => {
                let filter_type = cmd[pos + 3];
                let freq_hz = read_be_u16(cmd, pos + 4);
                let q_x100 = read_be_u16(cmd, pos + 6);
                let gain_x100 = read_be_u16(cmd, pos + 8);
                if filter_type > 0 && freq_hz > 0 {
                    out.biquad = Some(BiquadSpec { filter_type, freq_hz, q_x100, gain_x100 });
                }
            }
            32 if sz == 4 => {
                let cof_low_x10000 = read_be_u16(cmd, pos + 3);
                let cof_high_x10000 = read_be_u16(cmd, pos + 5);
                if cof_low_x10000 > 0 || cof_high_x10000 < 10_000 {
                    out.bandpass = Some(BandpassSpec { cof_low_x10000, cof_high_x10000 });
                }
            }
            33 if sz >= 1 && cmd[pos + 3] == 1 => {
                out.muted = true;
            }
            37 if sz == 2 => {
                out.attack_ms = out.attack_ms.max(read_be_u16(cmd, pos + 3));
            }
            87 if sz == 2 => {
                out.vol_scale *= f32::from(read_be_u16(cmd, pos + 3)) / 100.0;
            }
            _ => {}
        }
        pos = end;
    }
    out
}

struct AcbCtx<'a> {
    awb: &'a [u8],
    afs: &'a [(usize, usize)],
    wf_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    cue_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    synth_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    synth_cmd_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    seq_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    seq_cmd_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    track_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    tevent_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    tcmd_rows: &'a [HashMap<&'a str, UtfVal<'a>>],
    cue_by_name: &'a HashMap<&'a str, usize>,
}

impl AcbCtx<'_> {
    fn decode_cue(&self, name: &str, pick: TrackPick) -> Option<DecodedSe> {
        type SynthEntry = (usize, i32, f32, u16, [Option<BiquadSpec>; 3], [Option<BandpassSpec>; 3]);
        let &cue_idx = self.cue_by_name.get(name)?;
        let cue = self.cue_rows.get(cue_idx)?;
        let ref_type = cue.get("ReferenceType").and_then(UtfVal::as_u32)?;
        let ref_idx = cue.get("ReferenceIndex").and_then(UtfVal::as_u32)? as usize;
        if ref_type != 3 {
            return None;
        }
        let seq = self.seq_rows.get(ref_idx)?;
        let seq_cmd_idx = seq.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
        let seq_params = parse_cmd_params(self.seq_cmd_rows, seq_cmd_idx);
        let tidx_bytes = seq.get("TrackIndex").and_then(UtfVal::as_bytes)?;

        let mut entries: Vec<SynthEntry> = Vec::new();
        for &chunk in tidx_bytes.as_chunks::<2>().0 {
            let ti = usize::from(u16::from_be_bytes(chunk));
            let Some(tr) = self.track_rows.get(ti) else { continue };
            let cmd_idx = tr.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
            let tr_params = parse_cmd_params(self.tcmd_rows, cmd_idx);
            if tr_params.muted {
                continue;
            }
            let ev_idx = tr.get("EventIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
            let Some(ev) = self.tevent_rows.get(ev_idx) else { continue };
            let Some(cmd) = ev.get("Command").and_then(UtfVal::as_bytes) else { continue };
            let mut pos = 0;
            while pos + 3 <= cmd.len() {
                let op = read_be_u16(cmd, pos);
                let sz = usize::from(cmd[pos + 2]);
                if op == 2000 && sz >= 4 && pos + 7 <= cmd.len() {
                    let crt = read_be_u16(cmd, pos + 3);
                    let cri = usize::from(read_be_u16(cmd, pos + 5));
                    if crt == 2
                        && let Some(synth) = self.synth_rows.get(cri)
                        && let Some(items) = synth.get("ReferenceItems").and_then(UtfVal::as_bytes)
                    {
                        let sy_cmd_idx = synth.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
                        let sy_params = parse_cmd_params(self.synth_cmd_rows, sy_cmd_idx);
                        let pitch = seq_params.pitch_cents + tr_params.pitch_cents + sy_params.pitch_cents;
                        let vol = seq_params.vol_scale * tr_params.vol_scale * sy_params.vol_scale;
                        let attack_ms = seq_params.attack_ms.max(tr_params.attack_ms).max(sy_params.attack_ms);
                        let biquads = [sy_params.biquad, tr_params.biquad, seq_params.biquad];
                        let bandpasses = [sy_params.bandpass, tr_params.bandpass, seq_params.bandpass];
                        for &item in items.as_chunks::<4>().0 {
                            let rt = u16::from_be_bytes([item[0], item[1]]);
                            let ri = usize::from(u16::from_be_bytes([item[2], item[3]]));
                            if rt == 1
                                && let Some(wf) = self.wf_rows.get(ri)
                                && wf.get("Streaming").and_then(UtfVal::as_u32) == Some(0)
                                && wf.get("EncodeType").and_then(UtfVal::as_u32) == Some(0)
                                && let Some(mid) = wf
                                    .get("MemoryAwbId")
                                    .or_else(|| wf.get("Id"))
                                    .and_then(UtfVal::as_u32)
                            {
                                entries.push((mid as usize, pitch, vol, attack_ms, biquads, bandpasses));
                            }
                        }
                    }
                }
                pos = pos.saturating_add(3 + sz);
            }
            match pick {
                TrackPick::FirstUnmuted if !entries.is_empty() => break,
                TrackPick::AllUnmuted(max) if entries.len() >= max => {
                    entries.truncate(max);
                    break;
                }
                _ => {}
            }
        }

        let mut layers: Vec<DecodedSe> = Vec::with_capacity(entries.len());
        for (id, pitch_cents, vol_scale, attack_ms, biquads, bandpasses) in entries {
            let &(off, len) = self.afs.get(id)?;
            let slice = self.awb.get(off..off + len)?;
            if let Some(mut dec) = decode_adx(slice) {
                if pitch_cents != 0 {
                    dec = pitch_shift(dec, pitch_cents);
                }
                for bp in bandpasses.into_iter().flatten() {
                    apply_bandpass(&mut dec, bp);
                }
                for bq in biquads.into_iter().flatten() {
                    apply_biquad(&mut dec, bq);
                }
                if attack_ms > 0 {
                    apply_attack_ramp(&mut dec, attack_ms);
                }
                let gain = vol_scale * 0.55;
                if (gain - 1.0).abs() > 1e-4 {
                    for s in &mut dec.samples {
                        *s *= gain;
                    }
                }
                layers.push(dec);
            }
        }
        mix_layers(layers)
    }
}

fn run_biquad_df2t(se: &mut DecodedSe, b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) {
    if a0.abs() < 1e-12 {
        return;
    }
    let inv_a0 = 1.0 / a0;
    let b0 = b0 * inv_a0;
    let b1 = b1 * inv_a0;
    let b2 = b2 * inv_a0;
    let a1 = a1 * inv_a0;
    let a2 = a2 * inv_a0;
    let ch = usize::from(se.channels).max(1);
    let mut z1 = vec![0.0_f64; ch];
    let mut z2 = vec![0.0_f64; ch];
    for frame in se.samples.chunks_exact_mut(ch) {
        for (c, sample) in frame.iter_mut().enumerate() {
            let x = f64::from(*sample);
            let y = b0 * x + z1[c];
            z1[c] = b1 * x - a1 * y + z2[c];
            z2[c] = b2 * x - a2 * y;
            #[expect(clippy::cast_possible_truncation, reason = "audio sample conversion back to f32")]
            {
                *sample = y as f32;
            }
        }
    }
}

/// Applies CRI `Op 31` biquad filter (1=LPF, 2=HPF, 3=BPF, 4=Peaking, 5=LowShelf, 6=HighShelf).
fn apply_biquad(se: &mut DecodedSe, spec: BiquadSpec) {
    let sr = f64::from(se.sample_rate.max(8000));
    let nyquist = sr * 0.5;
    let freq = f64::from(spec.freq_hz).clamp(20.0, nyquist * 0.95);
    let w0 = std::f64::consts::TAU * freq / sr;
    let cos_w0 = w0.cos();
    let sin_w0 = w0.sin();
    let q = (f64::from(spec.q_x100) / 100.0).max(0.05);
    let alpha = sin_w0 / (2.0 * q);
    let gain_lin = (f64::from(spec.gain_x100) / 100.0).max(1e-4);
    let a = gain_lin.sqrt();

    let (b0, b1, b2, a0, a1, a2) = match spec.filter_type {
        1 => (
            (1.0 - cos_w0) * 0.5,
            1.0 - cos_w0,
            (1.0 - cos_w0) * 0.5,
            1.0 + alpha,
            -2.0 * cos_w0,
            1.0 - alpha,
        ),
        2 => (
            f64::midpoint(1.0, cos_w0),
            -(1.0 + cos_w0),
            f64::midpoint(1.0, cos_w0),
            1.0 + alpha,
            -2.0 * cos_w0,
            1.0 - alpha,
        ),
        3 => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos_w0, 1.0 - alpha),
        4 => (
            1.0 + alpha * a,
            -2.0 * cos_w0,
            1.0 - alpha * a,
            1.0 + alpha / a,
            -2.0 * cos_w0,
            1.0 - alpha / a,
        ),
        5 => {
            let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0),
                a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0),
                (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
            )
        }
        6 => {
            let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0),
                a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                2.0 * ((a - 1.0) - (a + 1.0) * cos_w0),
                (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
            )
        }
        _ => return,
    };
    run_biquad_df2t(se, b0, b1, b2, a0, a1, a2);
}

/// Applies CRI `Op 32` normalized bandpass (`cof_low`, `cof_high` in `0..=10000`).
/// Uses quadratic cutoff mapping (`cof^2 * nyquist`, matching CRI AtomCraft's sub-4 kHz
/// non-linear range observed on `chu.acb` `se_air_cut_break` and `se_touch_flick_jcritical`).
fn apply_bandpass(se: &mut DecodedSe, spec: BandpassSpec) {
    let sr = f64::from(se.sample_rate.max(8000));
    let nyquist = sr * 0.5;
    if spec.cof_low_x10000 > 0 {
        let cof = (f64::from(spec.cof_low_x10000) / 10_000.0).clamp(0.0, 1.0);
        let freq = (cof * cof * nyquist).clamp(20.0, nyquist * 0.95);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped positive Hz")]
        apply_biquad(se, BiquadSpec { filter_type: 2, freq_hz: freq.round() as u16, q_x100: 71, gain_x100: 100 });
    }
    if spec.cof_high_x10000 < 10_000 {
        let cof = (f64::from(spec.cof_high_x10000) / 10_000.0).clamp(0.0, 1.0);
        let freq = (cof * cof * nyquist).clamp(20.0, nyquist * 0.95);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped positive Hz")]
        apply_biquad(se, BiquadSpec { filter_type: 1, freq_hz: freq.round() as u16, q_x100: 71, gain_x100: 100 });
    }
}

#[expect(clippy::cast_precision_loss, reason = "short SE buffer attack ramp")]
fn apply_attack_ramp(se: &mut DecodedSe, attack_ms: u16) {
    let ch = usize::from(se.channels).max(1);
    let sr = se.sample_rate.max(8000) as usize;
    let ramp_frames = ((sr * usize::from(attack_ms)) / 1000).max(1);
    let total_frames = se.samples.len() / ch;
    let limit = ramp_frames.min(total_frames);
    for frame in 0..limit {
        let gain = frame as f32 / ramp_frames as f32;
        for c in 0..ch {
            se.samples[frame * ch + c] *= gain;
        }
    }
}

#[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "short SE envelope shaping")]
fn shape_soft_decay(mut se: DecodedSe, hold_secs: f32, fade_secs: f32) -> DecodedSe {
    let ch = usize::from(se.channels).max(1);
    let sr = se.sample_rate.max(8000) as f32;
    let hold_frames = (hold_secs.max(0.0) * sr).round() as usize;
    let fade_frames = (fade_secs.max(0.01) * sr).round() as usize;
    let total_frames = (se.samples.len() / ch).min(hold_frames + fade_frames);
    se.samples.truncate(total_frames * ch);
    for frame in hold_frames..total_frames {
        let t = (frame - hold_frames) as f32 / fade_frames as f32;
        let env = (1.0 - t).powi(2);
        for c in 0..ch {
            se.samples[frame * ch + c] *= env;
        }
    }
    se
}

#[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, reason = "short SE buffer")]
fn normalize_se(
    mut se: DecodedSe,
    target_rms: f32,
    peak_ceiling: f32,
    lpf: Option<(f32, f32)>,
) -> DecodedSe {
    let ch = usize::from(se.channels).max(1);
    let sr = se.sample_rate.max(8000);
    if let Some((lpf_wet, cutoff_hz)) = lpf {
        let dt = 1.0 / f64::from(sr) as f32;
        let rc = 1.0 / (std::f32::consts::TAU * cutoff_hz);
        let alpha = dt / (rc + dt);
        let dry = 1.0 - lpf_wet;
        let mut lp = vec![0.0_f32; ch];
        for frame in se.samples.chunks_exact_mut(ch) {
            for (c, sample) in frame.iter_mut().enumerate() {
                lp[c] += alpha * (*sample - lp[c]);
                *sample = *sample * dry + lp[c] * lpf_wet;
            }
        }
    }

    let peak = se.samples.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
    if peak <= 1e-5 {
        return se;
    }

    // Measure perceived hit loudness using the loudest 80 ms RMS window so long silent tails
    // do not bias normalization across short vs. long cues.
    let win_samples = ((sr as usize * 80) / 1000).max(1) * ch;
    let max_win_rms = if se.samples.len() <= win_samples {
        let sum_sq: f64 = se.samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
        (sum_sq / se.samples.len().max(1) as f64).sqrt() as f32
    } else {
        let mut acc: f64 = se.samples[..win_samples]
            .iter()
            .map(|&s| f64::from(s) * f64::from(s))
            .sum();
        let mut best = acc;
        for i in win_samples..se.samples.len() {
            let add = f64::from(se.samples[i]);
            let sub = f64::from(se.samples[i - win_samples]);
            acc += add * add - sub * sub;
            if acc > best {
                best = acc;
            }
        }
        (best.max(0.0) / win_samples as f64).sqrt() as f32
    };

    let scale = if max_win_rms > 1e-5 {
        (target_rms / max_win_rms).min(peak_ceiling / peak)
    } else {
        peak_ceiling / peak
    };
    if (scale - 1.0).abs() > 1e-4 {
        for s in &mut se.samples {
            *s *= scale;
        }
    }
    se
}

fn pitch_shift(src: DecodedSe, cents: i32) -> DecodedSe {
    let ch = usize::from(src.channels).max(1);
    let src_frames = src.samples.len() / ch;
    if src_frames < 2 {
        return src;
    }
    let ratio = 2.0_f64.powf(f64::from(cents) / 1200.0);
    #[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "short SE buffer")]
    let dst_frames = ((src_frames as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(dst_frames * ch);
    for i in 0..dst_frames {
        #[expect(clippy::cast_precision_loss, reason = "short SE buffer")]
        let pos = i as f64 * ratio;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "bounded by src_frames")]
        let i0 = (pos as usize).min(src_frames - 1);
        let i1 = (i0 + 1).min(src_frames - 1);
        #[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss, reason = "interpolation fraction")]
        let frac = (pos - i0 as f64) as f32;
        for c in 0..ch {
            let s0 = src.samples[i0 * ch + c];
            let s1 = src.samples[i1 * ch + c];
            out.push(s0 + (s1 - s0) * frac);
        }
    }
    DecodedSe { samples: out, channels: src.channels, sample_rate: src.sample_rate }
}

fn mix_layers(mut layers: Vec<DecodedSe>) -> Option<DecodedSe> {
    if layers.is_empty() {
        return None;
    }
    if layers.len() == 1 {
        return layers.pop();
    }
    let sample_rate = layers[0].sample_rate;
    let channels = layers[0].channels;
    let max_len = layers.iter().map(|l| l.samples.len()).max().unwrap_or(0);
    let mut mixed = vec![0.0_f32; max_len];
    for layer in &layers {
        if layer.sample_rate == sample_rate && layer.channels == channels {
            for (dst, &src) in mixed.iter_mut().zip(&layer.samples) {
                *dst += src;
            }
        }
    }
    let peak = mixed.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
    if peak > 1.0 {
        let inv = peak.recip();
        for s in &mut mixed {
            *s *= inv;
        }
    }
    Some(DecodedSe { samples: mixed, channels, sample_rate })
}

fn parse_afs2(awb: &[u8]) -> Option<Vec<(usize, usize)>> {
    if awb.len() < 16 || &awb[..4] != b"AFS2" {
        return None;
    }
    let off_sz = usize::from(awb[5]);
    let id_sz = usize::from(awb[6]);
    let count = u32::from_le_bytes([awb[8], awb[9], awb[10], awb[11]]) as usize;
    let align = u32::from_le_bytes([awb[12], awb[13], awb[14], awb[15]]) as usize;
    if align == 0 || (off_sz != 2 && off_sz != 4) {
        return None;
    }
    let off_pos = 16usize.checked_add(count.checked_mul(id_sz)?)?;
    let need = off_pos.checked_add((count + 1).checked_mul(off_sz)?)?;
    if awb.len() < need {
        return None;
    }
    let read_off = |i: usize| -> usize {
        let p = off_pos + i * off_sz;
        if off_sz == 2 {
            usize::from(u16::from_le_bytes([awb[p], awb[p + 1]]))
        } else {
            u32::from_le_bytes([awb[p], awb[p + 1], awb[p + 2], awb[p + 3]]) as usize
        }
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o0 = read_off(i);
        let o1 = read_off(i + 1);
        let o0a = o0.div_ceil(align) * align;
        let len = o1.saturating_sub(o0a);
        if o0a + len <= awb.len() {
            out.push((o0a, len));
        } else {
            out.push((0, 0));
        }
    }
    Some(out)
}

fn decode_adx(bytes: &[u8]) -> Option<DecodedSe> {
    if bytes.len() < 20 || bytes[0] != 0x80 || bytes[1] != 0x00 {
        return None;
    }
    let data_off = usize::from(read_be_u16(bytes, 2)) + 4;
    if data_off > bytes.len() {
        return None;
    }
    let enc = bytes[4];
    let blk_sz = usize::from(bytes[5]);
    let bps = bytes[6];
    let ch = usize::from(bytes[7]);
    let sr = read_be_u32(bytes, 8);
    let total_samples = read_be_u32(bytes, 12) as usize;
    let cutoff = u32::from(read_be_u16(bytes, 16));
    let flags = bytes[19];

    if enc != 3 || blk_sz != 18 || bps != 4 || ch == 0 || ch > 2 || sr == 0 || total_samples == 0 {
        return None;
    }

    let cos_w = (std::f64::consts::TAU * f64::from(cutoff) / f64::from(sr)).cos();
    let alpha = std::f64::consts::SQRT_2 - cos_w;
    let beta = std::f64::consts::SQRT_2 - 1.0;
    let pole = (alpha - ((alpha + beta) * (alpha - beta)).max(0.0).sqrt()) / beta;
    #[expect(clippy::cast_possible_truncation, reason = "ADX IIR coefficients fit in i32")]
    let coef1 = (pole * 8192.0).floor() as i32;
    #[expect(clippy::cast_possible_truncation, reason = "ADX IIR coefficients fit in i32")]
    let coef2 = (pole * pole * -4096.0).floor() as i32;

    let mut hist = [[0_i32; 2]; 2];
    let mut xor = ADX_KEY_START;
    let mut pos = data_off;
    let mut out = Vec::with_capacity(total_samples * ch);
    let mut ch_buf = [[0_f32; 32]; 2];

    while out.len() < total_samples * ch && pos + blk_sz * ch <= bytes.len() {
        for c_i in 0..ch {
            let raw_scale = read_be_u16(bytes, pos);
            let scale = if flags == 9 {
                let dec_scale = if raw_scale != 0 { i32::from((raw_scale ^ xor) & 0x1fff) + 1 } else { 0 };
                xor = xor.wrapping_mul(ADX_KEY_MULT).wrapping_add(ADX_KEY_ADD) & 0x1fff;
                dec_scale
            } else if raw_scale != 0 {
                i32::from(raw_scale & 0x1fff) + 1
            } else {
                0
            };

            let mut s1 = hist[c_i][0];
            let mut s2 = hist[c_i][1];
            for j in 0..16 {
                let byte = bytes[pos + 2 + j];
                for k in 0..2 {
                    let mut nib = i32::from(if k == 0 { byte >> 4 } else { byte & 0x0f });
                    if nib >= 8 {
                        nib -= 16;
                    }
                    let pred = (coef1 * s1 + coef2 * s2) >> 12;
                    let pcm = (nib * scale + pred).clamp(-32768, 32767);
                    s2 = s1;
                    s1 = pcm;
                    #[expect(clippy::cast_precision_loss, reason = "16-bit PCM sample fits exactly in f32")]
                    let sample = pcm as f32 / 32768.0;
                    ch_buf[c_i][j * 2 + k] = sample;
                }
            }
            hist[c_i] = [s1, s2];
            pos += blk_sz;
        }
        for k in 0..32 {
            for buf in ch_buf.iter().take(ch) {
                out.push(buf[k]);
            }
        }
    }
    out.truncate(total_samples * ch);
    #[expect(clippy::cast_possible_truncation, reason = "ch is 1 or 2")]
    Some(DecodedSe { samples: out, channels: ch as u16, sample_rate: sr })
}

#[derive(Clone)]
enum UtfVal<'a> {
    U32(u32),
    Str(&'a str),
    Bytes(&'a [u8]),
    Other,
}

impl<'a> UtfVal<'a> {
    fn as_u32(&self) -> Option<u32> {
        match *self {
            Self::U32(v) => Some(v),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&'a str> {
        match *self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    fn as_bytes(&self) -> Option<&'a [u8]> {
        match *self {
            Self::Bytes(b) => Some(b),
            _ => None,
        }
    }
}

fn parse_utf<'a>(buf: &'a [u8], off: usize) -> Option<Vec<HashMap<&'a str, UtfVal<'a>>>> {
    if buf.get(off..off + 4) != Some(b"@UTF") || buf.len() < off + 8 {
        return None;
    }
    let table_size = read_be_u32(buf, off + 4) as usize;
    let t = buf.get(off + 8..off + 8 + table_size)?;
    if t.len() < 24 {
        return None;
    }
    let rows_off = usize::from(read_be_u16(t, 2));
    let strings_off = read_be_u32(t, 4) as usize;
    let data_off = read_be_u32(t, 8) as usize;
    let num_cols = usize::from(read_be_u16(t, 16));
    let row_len = usize::from(read_be_u16(t, 18));
    let num_rows = read_be_u32(t, 20) as usize;

    let get_str = |soff: usize| -> Option<&'a str> {
        let start = strings_off.checked_add(soff)?;
        let rest = t.get(start..)?;
        let end = rest.iter().position(|&b| b == 0)?;
        std::str::from_utf8(&rest[..end]).ok()
    };

    let read_val = |vtype: u8, pos: usize| -> Option<(UtfVal<'a>, usize)> {
        match vtype {
            0 | 1 => Some((UtfVal::U32(u32::from(*t.get(pos)?)), pos + 1)),
            2 | 3 => Some((UtfVal::U32(u32::from(read_be_u16(t, pos))), pos + 2)),
            4 | 5 => Some((UtfVal::U32(read_be_u32(t, pos)), pos + 4)),
            6 | 7 | 9 => (pos + 8 <= t.len()).then_some((UtfVal::Other, pos + 8)),
            8 => (pos + 4 <= t.len()).then_some((UtfVal::Other, pos + 4)),
            10 => {
                let soff = read_be_u32(t, pos) as usize;
                Some((UtfVal::Str(get_str(soff)?), pos + 4))
            }
            11 => {
                let doff = read_be_u32(t, pos) as usize;
                let dlen = read_be_u32(t, pos + 4) as usize;
                let start = data_off.checked_add(doff)?;
                Some((UtfVal::Bytes(t.get(start..start.checked_add(dlen)?)?), pos + 8))
            }
            _ => None,
        }
    };

    let mut pos = 24usize;
    let mut cols = Vec::with_capacity(num_cols);
    for _ in 0..num_cols {
        let flags = *t.get(pos)?;
        let name_off = read_be_u32(t, pos + 1) as usize;
        pos += 5;
        let storage = flags >> 4;
        let vtype = flags & 0x0f;
        let const_val = if storage == 3 {
            let (v, next) = read_val(vtype, pos)?;
            pos = next;
            Some(v)
        } else {
            None
        };
        cols.push((get_str(name_off)?, storage, vtype, const_val));
    }

    let mut rows = Vec::with_capacity(num_rows);
    for r in 0..num_rows {
        let mut rpos = rows_off.checked_add(r.checked_mul(row_len)?)?;
        let mut row = HashMap::with_capacity(num_cols);
        for &(name, storage, vtype, ref const_val) in &cols {
            if storage == 5 {
                let (v, next) = read_val(vtype, rpos)?;
                rpos = next;
                row.insert(name, v);
            } else if storage == 3
                && let Some(cv) = const_val
            {
                row.insert(name, cv.clone());
            }
        }
        rows.push(row);
    }
    Some(rows)
}

#[inline]
fn read_be_u16(b: &[u8], off: usize) -> u16 {
    if off + 2 <= b.len() { u16::from_be_bytes([b[off], b[off + 1]]) } else { 0 }
}

#[inline]
fn read_be_u32(b: &[u8], off: usize) -> u32 {
    if off + 4 <= b.len() { u32::from_be_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]) } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::{BandpassSpec, BiquadSpec, DecodedSe, apply_attack_ramp, apply_bandpass, apply_biquad, shape_soft_decay};

    #[test]
    fn attack_ramp_and_soft_decay_shape_slide_shimmer() {
        let mut se = DecodedSe {
            samples: vec![1.0_f32; 44_100 * 2],
            channels: 1,
            sample_rate: 44_100,
        };
        apply_attack_ramp(&mut se, 20);
        assert_eq!(se.samples[0], 0.0, "attack ramp must start silently");
        assert!(se.samples[441] > 0.45 && se.samples[441] < 0.55, "10ms midpoint should be ~0.5");
        assert!((se.samples[1000] - 1.0).abs() < 1e-4, "past 20ms ramp should reach full level");

        let shaped = shape_soft_decay(se, 0.10, 0.25);
        assert_eq!(shaped.samples.len(), ((0.10 + 0.25) * 44_100.0_f32).round() as usize);
        assert!(*shaped.samples.last().unwrap() < 0.01, "tail must decay cleanly to silence");
    }

    #[test]
    fn cri_biquad_highshelf_and_bandpass_match_crush_track_specs() {
        let sr = 48_000_u32;
        let sine_rms = |freq_hz: f64, apply: fn(&mut DecodedSe)| -> f32 {
            let n = sr / 2;
            let samples: Vec<f32> = (0..n)
                .map(|i| (std::f64::consts::TAU * freq_hz * f64::from(i) / f64::from(sr)).sin() as f32)
                .collect();
            let mut se = DecodedSe { samples, channels: 1, sample_rate: sr };
            apply(&mut se);
            let half = (n / 2) as usize;
            let tail = &se.samples[half..];
            (tail.iter().map(|&x| f64::from(x) * f64::from(x)).sum::<f64>() / f64::from(n - n / 2)).sqrt() as f32
        };

        // `se_air_cut_break` track 538 (`mid=56`): Op 31 HighShelf 3700 Hz, Q=0.79, gain=0.23 (-12.76 dB).
        let hs = |se: &mut DecodedSe| {
            apply_biquad(se, BiquadSpec { filter_type: 6, freq_hz: 3700, q_x100: 79, gain_x100: 23 });
        };
        let low_hs = sine_rms(200.0, hs);
        let high_hs = sine_rms(12_000.0, hs);
        assert!((low_hs - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.03, "HighShelf must keep 200 Hz near unity, got {low_hs}");
        assert!(high_hs < low_hs * 0.30, "HighShelf gain=0.23 must strongly cut 12 kHz, got {high_hs} vs {low_hs}");

        // `se_air_cut_break` track 537 (`mid=55`): Op 32 Bandpass cof_low=0.25, cof_high=1.0.
        let bp = |se: &mut DecodedSe| {
            apply_bandpass(se, BandpassSpec { cof_low_x10000: 2500, cof_high_x10000: 10_000 });
        };
        let low_bp = sine_rms(200.0, bp);
        let high_bp = sine_rms(5000.0, bp);
        assert!(low_bp < 0.05, "cof_low=0.25 HPF must strongly attenuate 200 Hz, got {low_bp}");
        assert!(high_bp > 0.65, "cof_low=0.25 HPF must pass 5 kHz shatter cleanly, got {high_bp}");
    }
}
