use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::chunithm_acf::{
    AISAC_CTRL_GUIDE_VOLUME, AISAC_CTRL_SKILL_VOLUME, BUS_NAME_PHONE_1PASS, ChunithmAcf, ChunithmMixConfig,
    ChunithmSoundTables, DEFAULT_VOLUME_STEPS, TAP_SE_SELECTOR_LABELS, TAP_SE_VARIANT_COUNT, parse_seq_categories,
    parse_seq_cue_limit, parse_track_selector_label, resolve_data_file,
};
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
pub(crate) struct DecodedBgm {
    pub(crate) samples: Vec<f32>,
    pub(crate) channels: u16,
    pub(crate) sample_rate: u32,
    pub(crate) loop_start_frame: usize,
    pub(crate) loop_end_frame: usize,
}

#[derive(Debug, Clone)]
pub struct ChunithmSeBank {
    pub(crate) source_dir: PathBuf,
    pub(crate) voices: [Option<DecodedSe>; UmiguriSe::COUNT],
    pub(crate) tap_variants: [Option<DecodedSe>; TAP_SE_VARIANT_COUNT],
    pub(crate) attack_variants: [Option<DecodedSe>; TAP_SE_VARIANT_COUNT],
    pub(crate) cue_categories: [Vec<u32>; UmiguriSe::COUNT],
    pub(crate) cue_limits: [Option<u16>; UmiguriSe::COUNT],
    pub(crate) result_bgm: Option<DecodedBgm>,
    pub(crate) acf: Option<ChunithmAcf>,
    pub(crate) sound_tables: Option<ChunithmSoundTables>,
    pub(crate) balance: SeBalance,
}

/// Per-cue gain trims that level the CHUNITHM cues by perceived loudness for desktop listening.
///
/// The arcade headphone mix is authored for a cabinet: on `Phone_1pass` the result voices sit about
/// 15 dB above a tap and the quietest gameplay cues about 14 dB below the loudest. Each cue's loudest
/// 100 ms is measured with ITU-R BS.1770 K-weighting when the bank loads; its distance from
/// [`Self::TARGET_LUFS`] is scaled by `1 - STRENGTH` (so the game's ordering survives), and nothing may
/// end up more than [`Self::CEILING_LU`] above the target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeBalance {
    kinds: [f32; UmiguriSe::COUNT],
    tap: [f32; TAP_SE_VARIANT_COUNT],
    attack: [f32; TAP_SE_VARIANT_COUNT],
}

impl Default for SeBalance {
    fn default() -> Self {
        Self { kinds: [1.0; UmiguriSe::COUNT], tap: [1.0; TAP_SE_VARIANT_COUNT], attack: [1.0; TAP_SE_VARIANT_COUNT] }
    }
}

impl SeBalance {
    /// Loudness the cues are pulled toward, in LUFS over a cue's loudest 100 ms.
    pub const TARGET_LUFS: f32 = -11.0;
    /// Share of a cue's distance from the target that is removed.
    pub const STRENGTH: f32 = 0.6;
    /// No cue stays louder than the target by more than this.
    pub const CEILING_LU: f32 = 3.0;
    /// Largest boost and cut a trim may apply, in dB.
    pub const MAX_BOOST_DB: f32 = 6.0;
    pub const MAX_CUT_DB: f32 = 16.0;

    /// The linear gain trim for a cue whose loudest 100 ms measures `lufs`.
    #[must_use]
    pub fn trim_for_loudness(lufs: f32) -> f32 {
        let leveled = lufs + Self::STRENGTH * (Self::TARGET_LUFS - lufs);
        let leveled = leveled.min(Self::TARGET_LUFS + Self::CEILING_LU);
        let db = (leveled - lufs).clamp(-Self::MAX_CUT_DB, Self::MAX_BOOST_DB);
        10.0_f32.powf(db / 20.0)
    }

    fn measure(
        voices: &[Option<DecodedSe>; UmiguriSe::COUNT],
        tap: &[Option<DecodedSe>; TAP_SE_VARIANT_COUNT],
        attack: &[Option<DecodedSe>; TAP_SE_VARIANT_COUNT],
    ) -> Self {
        let trim = |se: &Option<DecodedSe>| {
            se.as_ref().and_then(momentary_loudness_lufs).map_or(1.0, Self::trim_for_loudness)
        };
        Self {
            kinds: std::array::from_fn(|i| trim(&voices[i])),
            tap: std::array::from_fn(|i| trim(&tap[i])),
            attack: std::array::from_fn(|i| trim(&attack[i])),
        }
    }

    /// The trim for `kind`; Tap and Attack follow the `Options_Tap_Inst` variant `tap_se_kind`.
    #[must_use]
    pub fn trim(&self, kind: UmiguriSe, tap_se_kind: u8) -> f32 {
        let variant = usize::from(tap_se_kind).min(TAP_SE_VARIANT_COUNT - 1);
        match kind {
            UmiguriSe::Tap => self.tap[variant],
            UmiguriSe::Attack => self.attack[variant],
            _ => self.kinds[kind.index()],
        }
    }
}

/// Loudness of the loudest 100 ms of `se` in LUFS (ITU-R BS.1770 K-weighting; a mono cue counts as
/// playing on both speakers). `None` for an empty or silent cue.
fn momentary_loudness_lufs(se: &DecodedSe) -> Option<f32> {
    let ch = usize::from(se.channels).max(1);
    let sr = f64::from(se.sample_rate.max(8000));
    if se.samples.len() < ch {
        return None;
    }
    let mut weighted = DecodedSe { samples: se.samples.clone(), channels: se.channels, sample_rate: se.sample_rate };
    // Stage 1: +4 dB high shelf at 1682 Hz. Stage 2: 38 Hz high-pass. Both in the rate-independent form.
    let k = (std::f64::consts::PI * 1_681.974_450_955_533 / sr).tan();
    let q = 0.707_175_236_955_419_6;
    let vh = 10.0_f64.powf(3.999_843_853_973_347 / 20.0);
    let vb = vh.powf(0.499_666_774_154_541_6);
    run_biquad_df2t(
        &mut weighted,
        vh + vb * k / q + k * k,
        2.0 * (k * k - vh),
        vh - vb * k / q + k * k,
        1.0 + k / q + k * k,
        2.0 * (k * k - 1.0),
        1.0 - k / q + k * k,
    );
    let k = (std::f64::consts::PI * 38.135_470_876_024_44 / sr).tan();
    let q = 0.500_327_037_323_877_3;
    let a0 = 1.0 + k / q + k * k;
    run_biquad_df2t(&mut weighted, a0, -2.0 * a0, a0, a0, 2.0 * (k * k - 1.0), 1.0 - k / q + k * k);

    let power: Vec<f64> = weighted
        .samples
        .chunks_exact(ch)
        .map(|frame| {
            let sum: f64 = frame.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
            if ch == 1 { sum * 2.0 } else { sum }
        })
        .collect();
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "100 ms of frames at an audio rate")]
    let window = ((sr * 0.1) as usize).max(1);
    let mut acc: f64 = power.iter().take(window).sum();
    let mut best = acc;
    for i in window..power.len() {
        acc += power[i] - power[i - window];
        best = best.max(acc);
    }
    #[expect(clippy::cast_precision_loss, reason = "window is a few thousand frames")]
    let mean = best / window as f64;
    #[expect(clippy::cast_possible_truncation, reason = "loudness in LUFS fits f32")]
    (mean > 1e-12).then(|| (-0.691 + 10.0 * mean.log10()) as f32)
}

const SYSTEM_VOICE_CUES: [(UmiguriSe, &str, &str); 17] = [
    (UmiguriSe::VoiceFullCombo, "SYSTEMVOICE0001_0001", "0001"),
    (UmiguriSe::VoiceAllJustice, "SYSTEMVOICE0001_0002", "0002"),
    (UmiguriSe::VoiceNewRecord, "SYSTEMVOICE0001_0009", "0009"),
    (UmiguriSe::VoiceRankD, "SYSTEMVOICE0001_0011", "0011"),
    (UmiguriSe::VoiceRankC, "SYSTEMVOICE0001_0012", "0012"),
    (UmiguriSe::VoiceRankB, "SYSTEMVOICE0001_0013", "0013"),
    (UmiguriSe::VoiceRankBB, "SYSTEMVOICE0001_0014", "0014"),
    (UmiguriSe::VoiceRankBBB, "SYSTEMVOICE0001_0015", "0015"),
    (UmiguriSe::VoiceRankA, "SYSTEMVOICE0001_0016", "0016"),
    (UmiguriSe::VoiceRankAA, "SYSTEMVOICE0001_0017", "0017"),
    (UmiguriSe::VoiceRankAAA, "SYSTEMVOICE0001_0018", "0018"),
    (UmiguriSe::VoiceRankS, "SYSTEMVOICE0001_0019", "0019"),
    (UmiguriSe::VoiceRankSPlus, "SYSTEMVOICE0001_0020", "0020"),
    (UmiguriSe::VoiceRankSS, "SYSTEMVOICE0001_0021", "0021"),
    (UmiguriSe::VoiceRankSSPlus, "SYSTEMVOICE0001_0022", "0022"),
    (UmiguriSe::VoiceRankSSS, "SYSTEMVOICE0001_0023", "0023"),
    (UmiguriSe::VoiceRankSSSPlus, "SYSTEMVOICE0001_0024", "0024"),
];

type DecodedVoicesMeta = (
    [Option<DecodedSe>; UmiguriSe::COUNT],
    [Option<DecodedSe>; TAP_SE_VARIANT_COUNT],
    [Option<DecodedSe>; TAP_SE_VARIANT_COUNT],
    [Vec<u32>; UmiguriSe::COUNT],
    [Option<u16>; UmiguriSe::COUNT],
);

fn decode_all_voices(ctx: &AcbCtx<'_>) -> DecodedVoicesMeta {
    let mut out: [Option<DecodedSe>; UmiguriSe::COUNT] = [const { None }; UmiguriSe::COUNT];
    let mut cats: [Vec<u32>; UmiguriSe::COUNT] = std::array::from_fn(|_| Vec::new());
    let mut limits: [Option<u16>; UmiguriSe::COUNT] = [None; UmiguriSe::COUNT];

    let mut load = |kind: UmiguriSe,
                    db_sym: &str,
                    fallback: &str,
                    pick: TrackPick| {
        if let Some(cue_idx) = ctx.resolve_cue0(db_sym, fallback) {
            let (c, lim) = ctx.cue_seq_meta(cue_idx);
            let cat_gain = ctx.phone_category_gain(&c);
            cats[kind.index()] = c;
            limits[kind.index()] = lim;
            out[kind.index()] = ctx.decode_cue_idx(cue_idx, pick, cat_gain);
        }
    };

    load(UmiguriSe::Guide, "CHU_SE_TOUCH_ANSWER", "se_touch_answer", TrackPick::FirstPhoneTrack);
    load(
        UmiguriSe::Tap,
        "CHU_SE_TOUCH_TAP_JCRITICAL_ACTION",
        "se_touch_tap_jcritical_action",
        TrackPick::FirstPhoneTrack,
    );
    load(UmiguriSe::ExTap, "CHU_SE_TOUCH_CHARA_LASER", "se_touch_chara_laser", TrackPick::FirstPhoneTrack);
    load(UmiguriSe::Flick, "CHU_SE_TOUCH_FLICK_JCRITICAL", "se_touch_flick_jcritical", TrackPick::FirstPhoneTrack);
    // `se_touch_hold_jcritical` and `se_touch_slide_jcritical` layer two 2.48 s one-shot waveforms
    // (`LoopFlag = 1`, i.e. no loop). Their envelope starts at full level (`Op 37` 20 ms hold), then
    // `Op 38` decays over 100/130 ms to the `Op 39` sustain and the waveform plays out from there.
    load(
        UmiguriSe::HoldStep,
        "CHU_SE_TOUCH_HOLD_JCRITICAL",
        "se_touch_hold_jcritical",
        TrackPick::AllPhoneTracks(2),
    );
    load(
        UmiguriSe::SlideStep,
        "CHU_SE_TOUCH_SLIDE_JCRITICAL",
        "se_touch_slide_jcritical",
        TrackPick::AllPhoneTracks(2),
    );
    // `se_air_cut_up` has 3 speaker/headphone tracks (`Tr[92]` SE_Main, `Tr[93]` SE_Sub, `Tr[94]`
    // Phone_1pass); `FirstPhoneTrack` skips speaker-only tracks (`Phone_1pass == 0.0`) and decodes `Tr[94]`.
    load(UmiguriSe::Air, "CHU_SE_AIR_CUT_UP", "se_air_cut_up", TrackPick::FirstPhoneTrack);
    load(UmiguriSe::AirDown, "CHU_SE_AIR_CUT_DOWN", "se_air_cut_down", TrackPick::FirstPhoneTrack);
    load(UmiguriSe::AirHold, "CHU_SE_AIR_HOLD_IN", "se_air_hold_in", TrackPick::FirstPhoneTrack);
    load(UmiguriSe::AirAction, "CHU_SE_AIR_HOLD_BEAT", "se_air_hold_beat", TrackPick::FirstPhoneTrack);
    load(UmiguriSe::AirCrush, "CHU_SE_AIR_CUT_BREAK", "se_air_cut_break", TrackPick::AllPhoneTracks(2));
    load(
        UmiguriSe::Attack,
        "CHU_SE_TOUCH_TAP_ATTACK_ACTION",
        "se_touch_tap_attack_action",
        TrackPick::FirstPhoneTrack,
    );
    load(UmiguriSe::Miss, "CHU_SE_TOUCH_TAP_MISS", "se_touch_tap_miss", TrackPick::FirstPhoneTrack);
    load(UmiguriSe::Damage, "CHU_SE_TOUCH_NONTAP_MISS", "se_touch_nontap_miss", TrackPick::FirstPhoneTrack);
    // Track-start 1-bar metronome (`Fumen::createClick` -> `CHU_SE_COUNT`) and pre-chart skill cut-in
    // (`PlayMusicInfoObject` State 2 `0xd1cd13` -> `CHU_SE_SKILL_IN`).
    load(UmiguriSe::Metronome, "CHU_SE_COUNT", "se_count", TrackPick::FirstPhoneTrack);
    load(UmiguriSe::SkillIn, "CHU_SE_SKILL_IN", "se_skill_in", TrackPick::AllPhoneTracks(4));
    // Result screen cues (`SoundCue0TableRecord.bin` / `chusanApp.exe:0xd0520d..0xd10283`).
    load(UmiguriSe::ResultFullCombo, "CHU_SE_RESULT_FULLCOMBO", "se_result_fullcombo", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultPerfect, "CHU_SE_RESULT_PERFECT", "se_result_perfect", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::SystemTransition, "CHU_SE_SYSTEM_TRANSITION", "se_system_transition", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultSuccess, "CHU_SE_RESULT_SUCCESS", "se_result_success", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultFailed, "CHU_SE_RESULT_FAILED", "se_result_failed", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultScore, "CHU_SE_RESULT_SCORE", "se_result_score", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultRankS, "CHU_SE_RESULT_RANK_S", "se_result_rank_s", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultRankSPlus, "CHU_SE_RESULT_RANK_SPLUS", "se_result_rank_splus", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultRankSS, "CHU_SE_RESULT_RANK_SS", "se_result_rank_ss", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultRankSSPlus, "CHU_SE_RESULT_RANK_SSPLUS", "se_result_rank_ssplus", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultRankSSS, "CHU_SE_RESULT_RANK_SSS", "se_result_rank_sss", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultRankSSSPlus, "CHU_SE_RESULT_RANK_SSSPLUS", "se_result_rank_sssplus", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultDetail, "CHU_SE_RESULT_DETAIL", "se_result_detail", TrackPick::AllPhoneTracks(4));
    load(UmiguriSe::ResultRatingEffect, "CHU_SE_RESULT_RATING_EFFECT", "se_result_rating_effect", TrackPick::AllPhoneTracks(4));
    load(
        UmiguriSe::ResultRatingEffectRainbow,
        "CHU_SE_RESULT_RATING_EFFECT_RAINBOW",
        "se_result_rating_effect_rainbow",
        TrackPick::AllPhoneTracks(4),
    );
    load(UmiguriSe::ResultWindow, "CHU_SE_RESULT_WINDOW", "se_result_window", TrackPick::AllPhoneTracks(4));

    // Decode all 10 `Options_Tap_Inst` Tap SE variants (`A..=J`) via `Op 100` (`SelectorLabel`)
    // using their exact `Phone_1pass` bus send (`0.80`) and `SE_Game * HeadphoneMasterVolume` (`0.525`).
    let tap_variants = ctx
        .resolve_cue0("CHU_SE_TOUCH_TAP_JCRITICAL_ACTION", "se_touch_tap_jcritical_action")
        .map_or([const { None }; TAP_SE_VARIANT_COUNT], |idx| {
            let (c, _) = ctx.cue_seq_meta(idx);
            ctx.decode_tap_selector_variants(idx, ctx.phone_category_gain(&c))
        });
    let attack_variants = ctx
        .resolve_cue0("CHU_SE_TOUCH_TAP_ATTACK_ACTION", "se_touch_tap_attack_action")
        .map_or([const { None }; TAP_SE_VARIANT_COUNT], |idx| {
            let (c, _) = ctx.cue_seq_meta(idx);
            ctx.decode_tap_selector_variants(idx, ctx.phone_category_gain(&c))
        });

    (out, tap_variants, attack_variants, cats, limits)
}

impl ChunithmSeBank {
    #[must_use]
    pub fn load(dir: &Path) -> Option<Self> {
        let acb_path = resolve_chu_acb(dir)?;
        let data = std::fs::read(&acb_path).ok()?;
        let root_rows = parse_utf(&data, 0)?;
        let root = root_rows.first()?;

        let acf = ChunithmAcf::load_from_dir(dir);
        let sound_tables = ChunithmSoundTables::load_from_dir(dir);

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
        let str_values: Vec<&str> = root
            .get("StringValueTable")
            .and_then(UtfVal::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .map(|rows| {
                rows.into_iter()
                    .map(|r| r.get("StringValue").and_then(UtfVal::as_str).unwrap_or(""))
                    .collect()
            })
            .unwrap_or_default();

        let afs = parse_afs2(awb)?;

        let mut cue_by_name: HashMap<&str, usize> = HashMap::with_capacity(cn_rows.len());
        for row in &cn_rows {
            if let (Some(name), Some(idx)) = (row.get("CueName").and_then(UtfVal::as_str), row.get("CueIndex").and_then(UtfVal::as_u32)) {
                cue_by_name.insert(name, idx as usize);
            }
        }
        let mut cue_by_id: HashMap<u32, usize> = HashMap::with_capacity(cue_rows.len());
        for (idx, row) in cue_rows.iter().enumerate() {
            if let Some(cid) = row.get("CueId").and_then(UtfVal::as_u32) {
                cue_by_id.insert(cid, idx);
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
            str_values: &str_values,
            cue_by_name: &cue_by_name,
            cue_by_id: &cue_by_id,
            acf: acf.as_ref(),
            sound_tables: sound_tables.as_ref(),
        };

        let (mut voices, tap_variants, attack_variants, mut cue_categories, mut cue_limits) = decode_all_voices(&ctx);
        let result_bgm = ctx
            .resolve_cue0("CHU_BGM_RESULT", "bgm_result")
            .and_then(|cue_idx| decode_streamed_bgm(&ctx, &acb_path.with_extension("awb"), cue_idx));
        load_system_voices(
            dir,
            acf.as_ref(),
            sound_tables.as_ref(),
            &mut voices,
            &mut cue_categories,
            &mut cue_limits,
        );
        if voices.iter().all(Option::is_none) && result_bgm.is_none() {
            return None;
        }
        let balance = SeBalance::measure(&voices, &tap_variants, &attack_variants);
        Some(Self {
            source_dir: dir.to_path_buf(),
            balance,
            voices,
            tap_variants,
            attack_variants,
            cue_categories,
            cue_limits,
            result_bgm,
            acf,
            sound_tables,
        })
    }

    /// Returns the parsed CRI AtomEx Configuration (`chu.acf`), if loaded.
    #[must_use]
    pub fn acf(&self) -> Option<&ChunithmAcf> {
        self.acf.as_ref()
    }

    /// Returns the parsed CHUNITHM `Sound*TableRecord.bin` & `PlayOption*Sound*` tables, if loaded.
    #[must_use]
    pub fn sound_tables(&self) -> Option<&ChunithmSoundTables> {
        self.sound_tables.as_ref()
    }

    /// Returns the `Op 65` ACF category IDs attached to `kind`.
    #[must_use]
    pub fn cue_categories(&self, kind: UmiguriSe) -> &[u32] {
        &self.cue_categories[kind.index()]
    }

    /// Returns whether `kind` has a strict monophonic (`CueLimit == 1`) constraint in `chu.acb`
    /// (`Op 79`) or `chu.acf` (`Op 73`), plays on a retail single-voice note channel
    /// ([`UmiguriSe::note_channel`]), or is a SystemVoice cue.
    #[must_use]
    pub fn is_monophonic(&self, kind: UmiguriSe) -> bool {
        if kind.note_channel().is_some() || kind.is_system_voice() {
            return true;
        }
        let acf_lim = self.acf.as_ref().and_then(|a| a.category_cue_limit(&self.cue_categories[kind.index()]));
        self.cue_limits[kind.index()].into_iter().chain(acf_lim).min() == Some(1)
    }

    /// Evaluates the retail CRI AtomEx AISAC volume multiplier for `kind` under `mix` using
    /// `chu.acf`'s `CategoryTable` -> `GlobalAisacTable` -> `GraphTable` curves and
    /// `PlayOption*Sound*TableRecord.bin` control steps (`0.0` at step 0, `1.00` at default step 5,
    /// `1.55` at step 10).
    #[must_use]
    pub fn eval_se_gain(&self, kind: UmiguriSe, mix: &ChunithmMixConfig) -> f32 {
        let steps = self.sound_tables.as_ref().map_or(&DEFAULT_VOLUME_STEPS, |t| &t.volume_steps);
        eval_aisac_gain_for_cue(self.acf.as_ref(), &self.cue_categories[kind.index()], kind, *mix, steps)
    }

    /// Evaluates the runtime playback gain multiplier for `kind` under `mix`.
    ///
    /// Because each decoded buffer already carries its authentic `Phone_1pass` (Ch 4/5 Rear Speaker)
    /// category gain (`HeadphoneMasterVolume = 0.70` * `SE_Game = 0.75` = `0.525`, `Voice = 0.84`,
    /// Result SE `= 0.70`) and per-cue `Op 111 Bus(Phone_1pass)` send (`0.80` or `1.00`), the
    /// runtime multiplier is the exact CRI AtomEx user volume AISAC curve (`1.00` at default step 5).
    #[must_use]
    pub fn eval_playback_gain(&self, kind: UmiguriSe, mix: &ChunithmMixConfig) -> f32 {
        let steps = self.sound_tables.as_ref().map_or(&DEFAULT_VOLUME_STEPS, |t| &t.volume_steps);
        let gain = eval_playback_gain_for_cue(self.acf.as_ref(), &self.cue_categories[kind.index()], kind, *mix, steps);
        if mix.pc_balance { gain * self.balance.trim(kind, mix.tap_se_kind) } else { gain }
    }

    /// The per-cue loudness trims applied while [`ChunithmMixConfig::pc_balance`] is on.
    #[must_use]
    pub fn balance(&self) -> SeBalance {
        self.balance
    }

    /// Returns a stereo interleaved `f32` copy of the decoded CHUNITHM SE resampled to `dst_rate`.
    #[must_use]
    pub fn stereo_pcm(&self, kind: UmiguriSe, dst_rate: u32) -> Option<Vec<f32>> {
        let se = self.voices[kind.index()].as_ref()?;
        Some(crate::engine::resample_to_stereo(&se.samples, se.channels, se.sample_rate, dst_rate))
    }

    /// Returns a stereo interleaved `f32` copy of `kind` respecting the active `Options_Tap_Inst`
    /// selector (`mix.tap_se_kind`) for Tap and Attack notes.
    #[must_use]
    pub fn stereo_pcm_for_mix(&self, kind: UmiguriSe, mix: &ChunithmMixConfig, dst_rate: u32) -> Option<Vec<f32>> {
        let idx = usize::from(mix.tap_se_kind).min(TAP_SE_VARIANT_COUNT - 1);
        let se = match kind {
            UmiguriSe::Tap => self.tap_variants[idx].as_ref().or(self.voices[kind.index()].as_ref()),
            UmiguriSe::Attack => self.attack_variants[idx].as_ref().or(self.voices[kind.index()].as_ref()),
            _ => self.voices[kind.index()].as_ref(),
        }?;
        Some(crate::engine::resample_to_stereo(&se.samples, se.channels, se.sample_rate, dst_rate))
    }

    /// Returns a stereo interleaved `f32` copy of `CHU_BGM_RESULT` resampled to `dst_rate`, along
    /// with its scaled `(loop_start_frame, loop_end_frame)` for sample-accurate looping.
    #[must_use]
    pub fn result_bgm_pcm(&self, dst_rate: u32) -> Option<(Vec<f32>, usize, usize)> {
        let bgm = self.result_bgm.as_ref()?;
        let stereo = crate::engine::resample_to_stereo(&bgm.samples, bgm.channels, bgm.sample_rate, dst_rate);
        let total_frames = stereo.len() / 2;
        if total_frames == 0 || bgm.sample_rate == 0 {
            return None;
        }
        let scale = |f: usize| ((f as u64 * u64::from(dst_rate)) / u64::from(bgm.sample_rate)) as usize;
        let loop_end = scale(bgm.loop_end_frame).min(total_frames);
        let loop_start = scale(bgm.loop_start_frame).min(loop_end.saturating_sub(1));
        Some((stereo, loop_start, loop_end))
    }
}

/// Runtime playback gain multiplier shared by [`ChunithmSeBank`] (offline export) and [`Engine`]
/// (live playback and Tap SE preview). Returns the authentic CRI AtomEx AISAC curve gain (`0.0`
/// at step 0, `1.00` at default step 5, `1.55` at step 10); static `Phone_1pass` bus/category
/// attenuation is baked directly from `chu.acf` + `chu.acb` at decode time.
#[must_use]
pub(crate) fn eval_playback_gain_for_cue(
    acf: Option<&ChunithmAcf>,
    cat_ids: &[u32],
    kind: UmiguriSe,
    mix: ChunithmMixConfig,
    steps: &[f32; 11],
) -> f32 {
    eval_aisac_gain_for_cue(acf, cat_ids, kind, mix, steps)
}

/// Shared AISAC gain evaluator usable from both [`ChunithmSeBank`] (offline export) and [`Engine`] (real-time).
#[must_use]
pub(crate) fn eval_aisac_gain_for_cue(
    acf: Option<&ChunithmAcf>,
    cat_ids: &[u32],
    kind: UmiguriSe,
    mix: ChunithmMixConfig,
    steps: &[f32; 11],
) -> f32 {
    if let Some(acf) = acf {
        if let Some(gain) = acf.eval_categories_aisac_gain(cat_ids, &mix, steps) {
            return gain;
        }
        match kind {
            UmiguriSe::Metronome => {
                let ctrl = ChunithmMixConfig::aisac_control_for_step(mix.vol_guide, steps);
                return acf.eval_control_volume(AISAC_CTRL_GUIDE_VOLUME, ctrl);
            }
            UmiguriSe::SkillIn => {
                let ctrl = ChunithmMixConfig::aisac_control_for_step(mix.vol_skill, steps);
                return acf.eval_control_volume(AISAC_CTRL_SKILL_VOLUME, ctrl);
            }
            _ => return 1.0,
        }
    }
    let step = match kind {
        UmiguriSe::Guide | UmiguriSe::Metronome => mix.vol_guide,
        UmiguriSe::Tap | UmiguriSe::Attack | UmiguriSe::Miss | UmiguriSe::Damage => mix.vol_tap,
        UmiguriSe::ExTap => mix.vol_extap,
        UmiguriSe::HoldStep | UmiguriSe::SlideStep => mix.vol_slide,
        UmiguriSe::Air | UmiguriSe::AirDown | UmiguriSe::AirHold | UmiguriSe::AirAction | UmiguriSe::AirCrush => {
            mix.vol_air
        }
        UmiguriSe::Flick => mix.vol_flick,
        UmiguriSe::SkillIn => mix.vol_skill,
        _ => return 1.0,
    };
    f32::from(step.min(10)) / 5.0
}

fn resolve_chu_acb(input: &Path) -> Option<PathBuf> {
    resolve_data_file(input, "sound/chu.acb")
}

fn resolve_default_system_voice_acb(input: &Path) -> Option<PathBuf> {
    resolve_data_file(input, "A000/cueFile/cueFile010001/systemvoice0001.acb")
}

impl AcbCtx<'_> {
    /// Resolves a `chu.acb` cue index via `SoundCue0TableRecord.bin` (`CueId`) first, falling back to cue name.
    fn resolve_cue0(&self, db_symbol: &str, fallback_name: &str) -> Option<usize> {
        if let Some(cid) = self.sound_tables.and_then(|t| t.cue0_id(db_symbol))
            && let Some(&idx) = self.cue_by_id.get(&cid)
        {
            return Some(idx);
        }
        self.cue_by_name.get(fallback_name).copied()
    }

    /// Resolves a `systemvoice0001.acb` cue index via `SoundCue1TableRecord.bin` (`CueId`) first, falling back to name.
    fn resolve_cue1(&self, db_symbol: &str, fallback_name: &str) -> Option<usize> {
        if let Some(cid) = self.sound_tables.and_then(|t| t.cue1_id(db_symbol))
            && let Some(&idx) = self.cue_by_id.get(&cid)
        {
            return Some(idx);
        }
        self.cue_by_name.get(fallback_name).copied()
    }

    /// Extracts `(op65_categories, op79_cue_limit)` from a cue's `SeqCommandTable` entry.
    fn cue_seq_meta(&self, cue_idx: usize) -> (Vec<u32>, Option<u16>) {
        let Some(cue) = self.cue_rows.get(cue_idx) else { return (Vec::new(), None) };
        if cue.get("ReferenceType").and_then(UtfVal::as_u32) != Some(3) {
            return (Vec::new(), None);
        }
        let Some(ref_idx) = cue.get("ReferenceIndex").and_then(UtfVal::as_u32) else {
            return (Vec::new(), None);
        };
        let Some(seq) = self.seq_rows.get(ref_idx as usize) else {
            return (Vec::new(), None);
        };
        let seq_cmd_idx = seq.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
        let Some(cmd) = self
            .seq_cmd_rows
            .get(seq_cmd_idx)
            .and_then(|r| r.get("Command"))
            .and_then(UtfVal::as_bytes)
        else {
            return (Vec::new(), None);
        };
        (parse_seq_categories(cmd), parse_seq_cue_limit(cmd))
    }

    /// Evaluates the `chu.acf` `Phone_1pass` category gain (`HeadphoneMasterVolume` * category
    /// `Volume` * `AISAC[1003]`, normalized to `Music = 1.00`) for `cat_ids`.
    fn phone_category_gain(&self, cat_ids: &[u32]) -> f32 {
        self.acf.map_or(1.0, |a| a.eval_phone_category_gain(cat_ids))
    }

    /// Resolves the first unmuted `Phone_1pass`-active streamed HCA entry `(stream_awb_id, vol_scale)`
    /// for `cue_idx`.
    fn resolve_streamed_hca(&self, cue_idx: usize) -> Option<(u32, f32)> {
        let cue = self.cue_rows.get(cue_idx)?;
        if cue.get("ReferenceType").and_then(UtfVal::as_u32)? != 3 {
            return None;
        }
        let ref_idx = cue.get("ReferenceIndex").and_then(UtfVal::as_u32)? as usize;
        let seq = self.seq_rows.get(ref_idx)?;
        let seq_cmd_idx = seq.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
        let seq_params = parse_cmd_params(self.seq_cmd_rows, seq_cmd_idx, self.str_values);
        let tidx_bytes = seq.get("TrackIndex").and_then(UtfVal::as_bytes)?;
        for &chunk in tidx_bytes.as_chunks::<2>().0 {
            let ti = usize::from(u16::from_be_bytes(chunk));
            let Some(tr) = self.track_rows.get(ti) else { continue };
            let cmd_idx = tr.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
            let tr_params = parse_cmd_params(self.tcmd_rows, cmd_idx, self.str_values);
            if tr_params.muted {
                continue;
            }
            let seq_tr_phone = seq_params.phone_send.unwrap_or(1.0) * tr_params.phone_send.unwrap_or(1.0);
            if seq_tr_phone <= 1e-6 {
                continue;
            }
            let ev_idx = tr.get("EventIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
            let Some(cmd) = self.tevent_rows.get(ev_idx).and_then(|e| e.get("Command")).and_then(UtfVal::as_bytes) else {
                continue;
            };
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
                        let sy_params = parse_cmd_params(self.synth_cmd_rows, sy_cmd_idx, self.str_values);
                        let phone_send = seq_tr_phone * sy_params.phone_send.unwrap_or(1.0);
                        if phone_send <= 1e-6 {
                            pos = pos.saturating_add(3 + sz);
                            continue;
                        }
                        let vol = seq_params.vol_scale * tr_params.vol_scale * sy_params.vol_scale * phone_send;
                        for &item in items.as_chunks::<4>().0 {
                            let rt = u16::from_be_bytes([item[0], item[1]]);
                            let ri = usize::from(u16::from_be_bytes([item[2], item[3]]));
                            if rt == 1
                                && let Some(wf) = self.wf_rows.get(ri)
                                && wf.get("Streaming").and_then(UtfVal::as_u32) == Some(1)
                                && wf.get("EncodeType").and_then(UtfVal::as_u32) == Some(2)
                                && let Some(sid) = wf
                                    .get("StreamAwbId")
                                    .or_else(|| wf.get("Id"))
                                    .and_then(UtfVal::as_u32)
                            {
                                return Some((sid, vol));
                            }
                        }
                    }
                }
                pos = pos.saturating_add(3 + sz);
            }
        }
        None
    }
}

fn decode_streamed_bgm(ctx: &AcbCtx<'_>, awb_path: &Path, cue_idx: usize) -> Option<DecodedBgm> {
    let (cats, _) = ctx.cue_seq_meta(cue_idx);
    let cat_gain = ctx.phone_category_gain(&cats);
    let (stream_id, vol_scale) = ctx.resolve_streamed_hca(cue_idx)?;
    let awb = std::fs::read(awb_path).ok()?;
    let (subkey, entries) = parse_afs2_indexed(&awb)?;
    let &(off, len) = entries.get(&stream_id)?;
    let hca = awb.get(off..off + len)?;
    let (mut dec, loop_bounds) = decode_hca_via_ffmpeg(hca, subkey)?;
    let total_gain = vol_scale * cat_gain;
    if (total_gain - 1.0).abs() > 1e-4 {
        for s in &mut dec.samples {
            *s *= total_gain;
        }
    }
    let ch = usize::from(dec.channels).max(1);
    let total_frames = dec.samples.len() / ch;
    let (loop_start_frame, loop_end_frame) = loop_bounds.unwrap_or((0, total_frames));
    Some(DecodedBgm {
        samples: dec.samples,
        channels: dec.channels,
        sample_rate: dec.sample_rate,
        loop_start_frame: loop_start_frame.min(total_frames.saturating_sub(1)),
        loop_end_frame: loop_end_frame.min(total_frames),
    })
}

#[expect(clippy::too_many_lines, reason = "decodes all 17 systemvoice0001 cues via SoundCue1TableRecord.bin")]
fn load_system_voices(
    dir: &Path,
    acf: Option<&ChunithmAcf>,
    sound_tables: Option<&ChunithmSoundTables>,
    voices: &mut [Option<DecodedSe>; UmiguriSe::COUNT],
    cue_categories: &mut [Vec<u32>; UmiguriSe::COUNT],
    cue_limits: &mut [Option<u16>; UmiguriSe::COUNT],
) {
    let Some(acb_path) = resolve_default_system_voice_acb(dir) else { return };
    let awb_path = acb_path.with_extension("awb");
    let (Ok(cue_sheet_bytes), Ok(stream_archive_bytes)) =
        (std::fs::read(&acb_path), std::fs::read(&awb_path))
    else {
        return;
    };
    let Some(root_rows) = parse_utf(&cue_sheet_bytes, 0) else { return };
    let Some(root) = root_rows.first() else { return };
    let (Some(wf_b), Some(cn_b), Some(cue_b), Some(sy_b), Some(seq_b), Some(tr_b), Some(tev_b), Some(tcmd_b)) = (
        root.get("WaveformTable").and_then(UtfVal::as_bytes),
        root.get("CueNameTable").and_then(UtfVal::as_bytes),
        root.get("CueTable").and_then(UtfVal::as_bytes),
        root.get("SynthTable").and_then(UtfVal::as_bytes),
        root.get("SequenceTable").and_then(UtfVal::as_bytes),
        root.get("TrackTable").and_then(UtfVal::as_bytes),
        root.get("TrackEventTable").and_then(UtfVal::as_bytes),
        root.get("TrackCommandTable").and_then(UtfVal::as_bytes),
    ) else {
        return;
    };
    let (
        Some(wf_rows),
        Some(cn_rows),
        Some(cue_rows),
        Some(synth_rows),
        Some(seq_rows),
        Some(track_rows),
        Some(tevent_rows),
        Some(tcmd_rows),
    ) = (
        parse_utf(wf_b, 0),
        parse_utf(cn_b, 0),
        parse_utf(cue_b, 0),
        parse_utf(sy_b, 0),
        parse_utf(seq_b, 0),
        parse_utf(tr_b, 0),
        parse_utf(tev_b, 0),
        parse_utf(tcmd_b, 0),
    )
    else {
        return;
    };
    let synth_cmd_rows = root
        .get("SynthCommandTable")
        .and_then(UtfVal::as_bytes)
        .and_then(|b| parse_utf(b, 0))
        .unwrap_or_default();
    let seq_cmd_rows = root
        .get("SeqCommandTable")
        .and_then(UtfVal::as_bytes)
        .and_then(|b| parse_utf(b, 0))
        .unwrap_or_default();
    let str_values: Vec<&str> = root
        .get("StringValueTable")
        .and_then(UtfVal::as_bytes)
        .and_then(|b| parse_utf(b, 0))
        .map(|rows| {
            rows.into_iter()
                .map(|r| r.get("StringValue").and_then(UtfVal::as_str).unwrap_or(""))
                .collect()
        })
        .unwrap_or_default();
    let mut cue_by_name: HashMap<&str, usize> = HashMap::with_capacity(cn_rows.len());
    for row in &cn_rows {
        if let (Some(name), Some(idx)) =
            (row.get("CueName").and_then(UtfVal::as_str), row.get("CueIndex").and_then(UtfVal::as_u32))
        {
            cue_by_name.insert(name, idx as usize);
        }
    }
    let mut cue_by_id: HashMap<u32, usize> = HashMap::with_capacity(cue_rows.len());
    for (idx, row) in cue_rows.iter().enumerate() {
        if let Some(cid) = row.get("CueId").and_then(UtfVal::as_u32) {
            cue_by_id.insert(cid, idx);
        }
    }
    let ctx = AcbCtx {
        awb: &[],
        afs: &[],
        wf_rows: &wf_rows,
        cue_rows: &cue_rows,
        synth_rows: &synth_rows,
        synth_cmd_rows: &synth_cmd_rows,
        seq_rows: &seq_rows,
        seq_cmd_rows: &seq_cmd_rows,
        track_rows: &track_rows,
        tevent_rows: &tevent_rows,
        tcmd_rows: &tcmd_rows,
        str_values: &str_values,
        cue_by_name: &cue_by_name,
        cue_by_id: &cue_by_id,
        acf,
        sound_tables,
    };
    let Some((subkey, entries)) = parse_afs2_indexed(&stream_archive_bytes) else { return };

    let jobs: Vec<(UmiguriSe, &[u8], f32)> = SYSTEM_VOICE_CUES
        .iter()
        .filter_map(|&(kind, db_sym, fallback_name)| {
            let cue_idx = ctx.resolve_cue1(db_sym, fallback_name)?;
            let (cats, lim) = ctx.cue_seq_meta(cue_idx);
            let cat_gain = ctx.phone_category_gain(&cats);
            cue_categories[kind.index()] = cats;
            cue_limits[kind.index()] = lim;
            let (sid, vol) = ctx.resolve_streamed_hca(cue_idx)?;
            let &(off, len) = entries.get(&sid)?;
            let hca = stream_archive_bytes.get(off..off + len)?;
            Some((kind, hca, vol * cat_gain))
        })
        .collect();

    let decoded: Vec<(UmiguriSe, Option<DecodedSe>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = jobs
            .into_iter()
            .map(|(kind, hca, gain)| {
                scope.spawn(move || {
                    let dec = decode_hca_via_ffmpeg(hca, subkey).map(|(mut se, _)| {
                        if (gain - 1.0).abs() > 1e-4 {
                            for s in &mut se.samples {
                                *s *= gain;
                            }
                        }
                        se
                    });
                    (kind, dec)
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    for (kind, dec) in decoded {
        voices[kind.index()] = dec;
    }
}

#[derive(Clone, Copy)]
enum TrackPick {
    FirstPhoneTrack,
    AllPhoneTracks(usize),
}

#[derive(Clone, Copy, Debug)]
struct BiquadSpec {
    filter_type: u8,
    /// Normalized cutoff x 10000; see `cri_cutoff_hz`.
    cof_x10000: u16,
    q_x100: u16,
    gain_x100: u16,
}

#[derive(Clone, Copy, Debug)]
struct BandpassSpec {
    cof_low_x10000: u16,
    cof_high_x10000: u16,
}

#[derive(Clone, Copy, Debug, Default)]
struct AdsrSpec {
    attack_ms: u16,
    /// Time at full level between the attack and the decay (`Op 37`).
    hold_ms: u16,
    decay_ms: u16,
    /// Sustain level (`0.0..=1.0`, defaults to `1.0` when `Op 39` is absent).
    sustain: Option<f32>,
    release_ms: u16,
}

impl AdsrSpec {
    fn combine(seq: Self, tr: Self, sy: Self) -> Self {
        Self {
            attack_ms: seq.attack_ms.max(tr.attack_ms).max(sy.attack_ms),
            hold_ms: seq.hold_ms.max(tr.hold_ms).max(sy.hold_ms),
            decay_ms: seq.decay_ms.max(tr.decay_ms).max(sy.decay_ms),
            sustain: sy.sustain.or(tr.sustain).or(seq.sustain),
            release_ms: seq.release_ms.max(tr.release_ms).max(sy.release_ms),
        }
    }
}

#[derive(Clone, Copy)]
struct CmdParams {
    muted: bool,
    pitch_cents: i32,
    vol_scale: f32,
    /// CRI `Op 111` (`BusSendLevelByName`) send level targeting `Phone_1pass` (Ch 4/5 Rear Speaker
    /// headphone mix). `None` inherits unity (`1.0`). When parent and child both specify it, CRI
    /// AtomEx multiplies them (`chusanApp.exe:0x01386320 mulss`).
    phone_send: Option<f32>,
    adsr: AdsrSpec,
    biquad: Option<BiquadSpec>,
    bandpass: Option<BandpassSpec>,
}

impl Default for CmdParams {
    fn default() -> Self {
        Self {
            muted: false,
            pitch_cents: 0,
            vol_scale: 1.0,
            phone_send: None,
            adsr: AdsrSpec::default(),
            biquad: None,
            bandpass: None,
        }
    }
}

fn parse_cmd_params(rows: &[HashMap<&str, UtfVal<'_>>], cmd_idx: usize, str_values: &[&str]) -> CmdParams {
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
                let cof_x10000 = read_be_u16(cmd, pos + 4);
                let q_x100 = read_be_u16(cmd, pos + 6);
                let gain_x100 = read_be_u16(cmd, pos + 8);
                if filter_type > 0 && filter_type != 0xff {
                    out.biquad = Some(BiquadSpec { filter_type, cof_x10000, q_x100, gain_x100 });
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
            36 if sz >= 2 => {
                out.adsr.attack_ms = out.adsr.attack_ms.max(read_be_u16(cmd, pos + 3));
            }
            // `chusanApp.exe:0x013967af` skips the first `u16` and stores the second as the hold time.
            37 if sz == 4 => {
                out.adsr.hold_ms = out.adsr.hold_ms.max(read_be_u16(cmd, pos + 5));
            }
            38 if sz == 4 => {
                out.adsr.decay_ms = out.adsr.decay_ms.max(read_be_u16(cmd, pos + 3));
            }
            39 if sz == 2 => {
                let sus = (f32::from(read_be_u16(cmd, pos + 3)) / 10_000.0).clamp(0.0, 1.0);
                out.adsr.sustain = Some(sus);
            }
            40 if sz == 4 => {
                out.adsr.release_ms = out.adsr.release_ms.max(read_be_u16(cmd, pos + 3));
            }
            87 if sz == 2 => {
                out.vol_scale *= f32::from(read_be_u16(cmd, pos + 3)) / 100.0;
            }
            111 if sz == 4 => {
                let str_idx = usize::from(read_be_u16(cmd, pos + 3));
                if str_values.get(str_idx).copied() == Some(BUS_NAME_PHONE_1PASS) {
                    let level = f32::from(read_be_u16(cmd, pos + 5)) / 10_000.0;
                    out.phone_send = Some(out.phone_send.map_or(level, |prev| prev * level));
                }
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
    str_values: &'a [&'a str],
    cue_by_name: &'a HashMap<&'a str, usize>,
    cue_by_id: &'a HashMap<u32, usize>,
    acf: Option<&'a ChunithmAcf>,
    sound_tables: Option<&'a ChunithmSoundTables>,
}

type SynthEntry = (usize, i32, f32, AdsrSpec, [Option<BiquadSpec>; 3], [Option<BandpassSpec>; 3]);

impl AcbCtx<'_> {
    fn collect_track_entries(
        &self,
        tr: &HashMap<&str, UtfVal<'_>>,
        seq_params: CmdParams,
        cat_gain: f32,
        entries: &mut Vec<SynthEntry>,
    ) {
        let cmd_idx = tr.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
        let tr_params = parse_cmd_params(self.tcmd_rows, cmd_idx, self.str_values);
        if tr_params.muted {
            return;
        }
        let seq_tr_phone = seq_params.phone_send.unwrap_or(1.0) * tr_params.phone_send.unwrap_or(1.0);
        if seq_tr_phone <= 1e-6 {
            return;
        }
        let ev_idx = tr.get("EventIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
        let Some(ev) = self.tevent_rows.get(ev_idx) else { return };
        let Some(cmd) = ev.get("Command").and_then(UtfVal::as_bytes) else { return };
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
                    let sy_params = parse_cmd_params(self.synth_cmd_rows, sy_cmd_idx, self.str_values);
                    let phone_send = seq_tr_phone * sy_params.phone_send.unwrap_or(1.0);
                    if phone_send <= 1e-6 {
                        pos = pos.saturating_add(3 + sz);
                        continue;
                    }
                    let pitch = seq_params.pitch_cents + tr_params.pitch_cents + sy_params.pitch_cents;
                    let vol =
                        seq_params.vol_scale * tr_params.vol_scale * sy_params.vol_scale * phone_send * cat_gain;
                    let adsr = AdsrSpec::combine(seq_params.adsr, tr_params.adsr, sy_params.adsr);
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
                            entries.push((mid as usize, pitch, vol, adsr, biquads, bandpasses));
                        }
                    }
                }
            }
            pos = pos.saturating_add(3 + sz);
        }
    }

    fn decode_synth_entries(&self, entries: Vec<SynthEntry>) -> Option<DecodedSe> {
        let mut layers: Vec<DecodedSe> = Vec::with_capacity(entries.len());
        for (id, pitch_cents, vol_scale, adsr, biquads, bandpasses) in entries {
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
                apply_adsr(&mut dec, adsr);
                if (vol_scale - 1.0).abs() > 1e-4 {
                    for s in &mut dec.samples {
                        *s *= vol_scale;
                    }
                }
                layers.push(dec);
            }
        }
        mix_layers(layers)
    }

    fn decode_cue_idx(&self, cue_idx: usize, pick: TrackPick, cat_gain: f32) -> Option<DecodedSe> {
        let cue = self.cue_rows.get(cue_idx)?;
        let ref_type = cue.get("ReferenceType").and_then(UtfVal::as_u32)?;
        let ref_idx = cue.get("ReferenceIndex").and_then(UtfVal::as_u32)? as usize;
        if ref_type != 3 {
            return None;
        }
        let seq = self.seq_rows.get(ref_idx)?;
        let seq_cmd_idx = seq.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
        let seq_params = parse_cmd_params(self.seq_cmd_rows, seq_cmd_idx, self.str_values);
        let tidx_bytes = seq.get("TrackIndex").and_then(UtfVal::as_bytes)?;

        let mut entries: Vec<SynthEntry> = Vec::new();
        for &chunk in tidx_bytes.as_chunks::<2>().0 {
            let ti = usize::from(u16::from_be_bytes(chunk));
            let Some(tr) = self.track_rows.get(ti) else { continue };
            self.collect_track_entries(tr, seq_params, cat_gain, &mut entries);
            match pick {
                TrackPick::FirstPhoneTrack if !entries.is_empty() => break,
                TrackPick::AllPhoneTracks(max) if entries.len() >= max => {
                    entries.truncate(max);
                    break;
                }
                _ => {}
            }
        }
        self.decode_synth_entries(entries)
    }

    /// Decodes all 10 `Options_Tap_Inst` tracks (`Op 100` `SelectorLabel`) on a Tap/Attack cue
    /// using their exact `Phone_1pass` send level and category gain.
    fn decode_tap_selector_variants(&self, cue_idx: usize, cat_gain: f32) -> [Option<DecodedSe>; TAP_SE_VARIANT_COUNT] {
        let mut variants: [Option<DecodedSe>; TAP_SE_VARIANT_COUNT] = [const { None }; TAP_SE_VARIANT_COUNT];
        let Some(cue) = self.cue_rows.get(cue_idx) else { return variants };
        if cue.get("ReferenceType").and_then(UtfVal::as_u32) != Some(3) {
            return variants;
        }
        let Some(ref_idx) = cue.get("ReferenceIndex").and_then(UtfVal::as_u32) else {
            return variants;
        };
        let Some(seq) = self.seq_rows.get(ref_idx as usize) else { return variants };
        let seq_cmd_idx = seq.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
        let seq_params = parse_cmd_params(self.seq_cmd_rows, seq_cmd_idx, self.str_values);
        let Some(tidx_bytes) = seq.get("TrackIndex").and_then(UtfVal::as_bytes) else {
            return variants;
        };
        for &chunk in tidx_bytes.as_chunks::<2>().0 {
            let ti = usize::from(u16::from_be_bytes(chunk));
            let Some(tr) = self.track_rows.get(ti) else { continue };
            let cmd_idx = tr.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
            let Some(cmd) = self
                .tcmd_rows
                .get(cmd_idx)
                .and_then(|r| r.get("Command"))
                .and_then(UtfVal::as_bytes)
            else {
                continue;
            };
            let Some((sel_idx, lbl_idx)) = parse_track_selector_label(cmd) else { continue };
            let sel_name = self.str_values.get(sel_idx).copied().unwrap_or("");
            let lbl_name = self.str_values.get(lbl_idx).copied().unwrap_or("");
            if sel_name != "Options_Tap_Inst" {
                continue;
            }
            let Some(slot) = TAP_SE_SELECTOR_LABELS.iter().position(|&l| l == lbl_name) else {
                continue;
            };
            let mut entries = Vec::new();
            self.collect_track_entries(tr, seq_params, cat_gain, &mut entries);
            if let Some(dec) = self.decode_synth_entries(entries) {
                variants[slot] = Some(dec);
            }
        }
        variants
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

/// CRI normalized cutoff to Hz: `24 * 1000^x`, clamped to 24 Hz..24 kHz.
///
/// `chusanApp.exe` `0x13814eb` computes `2^((x * 2.17358 + 1) * 4.58496)`, which is the same curve
/// (`4.58496 = log2(24)`, `2.17358 = log2(1000) / log2(24)`). Both `Op 31` and `Op 32` cutoffs go through it.
fn cri_cutoff_hz(cof_x10000: u16) -> f64 {
    let x = (f64::from(cof_x10000) * 1e-4).clamp(0.0, 1.0);
    (24.0 * 1000.0_f64.powf(x)).clamp(24.0, 24_000.0)
}

/// Applies CRI `Op 31` biquad filter.
///
/// Types follow `CriAtomExBiquadFilterType` as dispatched at `0x13c6469`:
/// 1 = low-pass, 2 = high-pass, 3 = notch, 4 = low shelf, 5 = high shelf, 6 = peaking.
/// Gain is a linear amplitude (`A = sqrt(gain)`), Q is clamped to `0.001..=10`.
fn apply_biquad(se: &mut DecodedSe, spec: BiquadSpec) {
    let sr = f64::from(se.sample_rate.max(8000));
    let freq = cri_cutoff_hz(spec.cof_x10000).clamp(10.0, sr * 0.5 - 100.0);
    let w0 = std::f64::consts::TAU * freq / sr;
    let cos_w0 = w0.cos();
    let sin_w0 = w0.sin();
    let q = (f64::from(spec.q_x100) / 100.0).clamp(0.001, 10.0);
    let alpha = sin_w0 / (2.0 * q);
    let gain_lin = (f64::from(spec.gain_x100) / 100.0).max(1.525_878_9e-5);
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
        3 => (1.0, -2.0 * cos_w0, 1.0, 1.0 + alpha, -2.0 * cos_w0, 1.0 - alpha),
        4 => {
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
        5 => {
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
        6 => (
            1.0 + alpha * a,
            -2.0 * cos_w0,
            1.0 - alpha * a,
            1.0 + alpha / a,
            -2.0 * cos_w0,
            1.0 - alpha / a,
        ),
        _ => return,
    };
    run_biquad_df2t(se, b0, b1, b2, a0, a1, a2);
}

/// Applies CRI `Op 32` bandpass between two normalized cutoffs (see [`cri_cutoff_hz`]).
///
/// The game (`0x13d756a` / `0x13d648b`) designs one band-pass biquad from the low and high cutoff and runs it
/// as two identical sections; when the band is empty it passes audio through. The section here is the
/// bilinear first-order Butterworth band-pass, which is the shape that design reduces to.
fn apply_bandpass(se: &mut DecodedSe, spec: BandpassSpec) {
    let sr = f64::from(se.sample_rate.max(8000));
    let high = cri_cutoff_hz(spec.cof_high_x10000).min(sr * 0.5 - 100.0);
    let low = cri_cutoff_hz(spec.cof_low_x10000).max(10.0);
    if low > high - 1.0 {
        return;
    }
    let w1 = (std::f64::consts::PI * low / sr).tan();
    let w2 = (std::f64::consts::PI * high / sr).tan();
    let bw = w2 - w1;
    let w0_sq = w1 * w2;
    for _ in 0..2 {
        run_biquad_df2t(se, bw, 0.0, -bw, 1.0 + bw + w0_sq, 2.0 * (w0_sq - 1.0), 1.0 - bw + w0_sq);
    }
}

/// Applies the CRI AtomEx envelope: `Op 36` attack, `Op 37` hold, `Op 38` decay, `Op 39` sustain.
#[expect(clippy::cast_precision_loss, reason = "short SE buffer envelope")]
fn apply_adsr(se: &mut DecodedSe, spec: AdsrSpec) {
    let sustain = spec.sustain.unwrap_or(1.0);
    let decays = spec.decay_ms > 0 || spec.sustain.is_some();
    if spec.attack_ms == 0 && (!decays || sustain >= 0.9999) {
        return;
    }
    let ch = usize::from(se.channels).max(1);
    let sr = se.sample_rate.max(8000) as usize;
    let frames = |ms: u16| (sr * usize::from(ms)) / 1000;
    let attack = frames(spec.attack_ms);
    let decay_start = attack + frames(spec.hold_ms);
    let decay = frames(spec.decay_ms);
    for (i, frame) in se.samples.chunks_mut(ch).enumerate() {
        let gain = if i < attack {
            i as f32 / attack as f32
        } else if i < decay_start {
            1.0
        } else if i < decay_start + decay {
            1.0 + (sustain - 1.0) * ((i - decay_start) as f32 / decay as f32)
        } else {
            sustain
        };
        for s in frame {
            *s *= gain;
        }
    }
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
    let out = crate::engine::resample_interleaved(&src.samples, ch, ratio, dst_frames);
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
    // Preserve authentic floating-point headroom (CRI AtomEx mixes in float before the master
    // `Phone_1pass` 0.50 bus / app `MAX_PLAYBACK_GAIN = 0.35`); only guard pathological spikes.
    let peak = mixed.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
    if peak > 4.0 {
        let inv = 4.0 / peak;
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
    let align = usize::from(u16::from_le_bytes([awb[12], awb[13]]));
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

type Afs2Index = (u16, HashMap<u32, (usize, usize)>);

fn parse_afs2_indexed(awb: &[u8]) -> Option<Afs2Index> {
    if awb.len() < 16 || &awb[..4] != b"AFS2" {
        return None;
    }
    let off_sz = usize::from(awb[5]);
    let id_sz = usize::from(awb[6]);
    let count = u32::from_le_bytes([awb[8], awb[9], awb[10], awb[11]]) as usize;
    let align = usize::from(u16::from_le_bytes([awb[12], awb[13]]));
    let subkey = u16::from_le_bytes([awb[14], awb[15]]);
    if align == 0 || (off_sz != 2 && off_sz != 4) || (id_sz != 2 && id_sz != 4) {
        return None;
    }
    let off_pos = 16usize.checked_add(count.checked_mul(id_sz)?)?;
    let need = off_pos.checked_add((count + 1).checked_mul(off_sz)?)?;
    if awb.len() < need {
        return None;
    }
    let read_id = |i: usize| -> u32 {
        let p = 16 + i * id_sz;
        if id_sz == 2 {
            u32::from(u16::from_le_bytes([awb[p], awb[p + 1]]))
        } else {
            u32::from_le_bytes([awb[p], awb[p + 1], awb[p + 2], awb[p + 3]])
        }
    };
    let read_off = |i: usize| -> usize {
        let p = off_pos + i * off_sz;
        if off_sz == 2 {
            usize::from(u16::from_le_bytes([awb[p], awb[p + 1]]))
        } else {
            u32::from_le_bytes([awb[p], awb[p + 1], awb[p + 2], awb[p + 3]]) as usize
        }
    };
    let mut map = HashMap::with_capacity(count);
    for i in 0..count {
        let id = read_id(i);
        let o0 = read_off(i).div_ceil(align) * align;
        let o1 = read_off(i + 1);
        let len = o1.saturating_sub(o0);
        if o0 + len <= awb.len() {
            map.insert(id, (o0, len));
        }
    }
    Some((subkey, map))
}

struct HcaInfo {
    channels: u16,
    sample_rate: u32,
    encoder_delay: usize,
    encoder_pad: usize,
    loop_spec: Option<(usize, usize, usize, usize)>,
}

fn parse_hca_header(hca: &[u8]) -> Option<HcaInfo> {
    if hca.len() < 16 {
        return None;
    }
    let magic = [hca[0] & 0x7f, hca[1] & 0x7f, hca[2] & 0x7f, hca[3] & 0x7f];
    if &magic != b"HCA\0" {
        return None;
    }
    let hdr_sz = usize::from(read_be_u16(hca, 6)).min(hca.len());
    let mut pos = 8;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut encoder_delay = 0usize;
    let mut encoder_pad = 0usize;
    let mut loop_spec = None;
    while pos + 4 <= hdr_sz {
        let tag = [hca[pos] & 0x7f, hca[pos + 1] & 0x7f, hca[pos + 2] & 0x7f, hca[pos + 3] & 0x7f];
        pos += 4;
        match &tag {
            b"fmt\0" if pos + 12 <= hdr_sz => {
                channels = u16::from(hca[pos]);
                sample_rate = (u32::from(hca[pos + 1]) << 16)
                    | (u32::from(hca[pos + 2]) << 8)
                    | u32::from(hca[pos + 3]);
                encoder_delay = usize::from(read_be_u16(hca, pos + 8));
                encoder_pad = usize::from(read_be_u16(hca, pos + 10));
                pos += 12;
            }
            b"comp" if pos + 12 <= hdr_sz => pos += 12,
            b"dec\0" if pos + 8 <= hdr_sz => pos += 8,
            b"vbr\0" | b"rva\0" if pos + 4 <= hdr_sz => pos += 4,
            b"ath\0" | b"ciph" if pos + 2 <= hdr_sz => pos += 2,
            b"loop" if pos + 12 <= hdr_sz => {
                let start_frame = read_be_u32(hca, pos) as usize;
                let end_frame = read_be_u32(hca, pos + 4) as usize;
                let pre = usize::from(read_be_u16(hca, pos + 8));
                let post = usize::from(read_be_u16(hca, pos + 10));
                loop_spec = Some((start_frame, end_frame, pre, post));
                pos += 12;
            }
            b"comm" if pos < hdr_sz => {
                let ln = usize::from(hca[pos]);
                pos = pos.saturating_add(1 + ln);
            }
            _ => break,
        }
    }
    if channels == 0 || sample_rate == 0 {
        return None;
    }
    Some(HcaInfo { channels, sample_rate, encoder_delay, encoder_pad, loop_spec })
}

/// Decodes encrypted CHUNITHM CRI HCA (`0x0074FF1FCE264700`) via `ffmpeg`, trimming `fmt\0`
/// encoder delay/padding and returning exact trimmed `(loop_start_frame, loop_end_frame)` if present.
fn decode_hca_via_ffmpeg(hca: &[u8], subkey: u16) -> Option<(DecodedSe, Option<(usize, usize)>)> {
    use std::io::{Read as _, Write as _};
    use std::process::{Command, Stdio};

    let info = parse_hca_header(hca)?;
    let mut child = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-hca_lowkey",
            "3458615040",
            "-hca_highkey",
            "7667487",
            "-hca_subkey",
            &subkey.to_string(),
            "-f",
            "hca",
            "-i",
            "pipe:0",
            "-f",
            "f32le",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    let mut stdout = child.stdout.take()?;
    let hca_owned = hca.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&hca_owned);
    });
    let mut pcm_bytes = Vec::new();
    let _ = stdout.read_to_end(&mut pcm_bytes);
    let _ = writer.join();
    let status = child.wait().ok()?;
    if !status.success() || pcm_bytes.len() < 4 {
        return None;
    }
    let ch = usize::from(info.channels);
    let all_samples: Vec<f32> = pcm_bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&b| f32::from_le_bytes(b))
        .collect();
    let raw_frames = all_samples.len() / ch;
    let start_frame = info.encoder_delay.min(raw_frames);
    let (end_frame, loop_bounds) = if let Some((ls, le, pre, post)) = info.loop_spec {
        let raw_loop_start = ls.saturating_mul(1024).saturating_add(pre);
        let raw_loop_end = (le.saturating_add(1)).saturating_mul(1024).saturating_sub(post).min(raw_frames);
        let trimmed_end = raw_loop_end.max(start_frame);
        let trimmed_loop_start = raw_loop_start.saturating_sub(start_frame);
        let trimmed_loop_end = trimmed_end.saturating_sub(start_frame);
        (trimmed_end, Some((trimmed_loop_start, trimmed_loop_end)))
    } else {
        let trimmed_end = raw_frames.saturating_sub(info.encoder_pad).max(start_frame);
        (trimmed_end, None)
    };
    let samples = all_samples[start_frame * ch..end_frame * ch].to_vec();
    if samples.is_empty() {
        return None;
    }
    Some((
        DecodedSe { samples, channels: info.channels, sample_rate: info.sample_rate },
        loop_bounds,
    ))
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
pub(crate) enum UtfVal<'a> {
    U32(u32),
    F32(f32),
    Str(&'a str),
    Bytes(&'a [u8]),
    Other,
}

impl<'a> UtfVal<'a> {
    pub(crate) fn as_u32(&self) -> Option<u32> {
        match *self {
            Self::U32(v) => Some(v),
            _ => None,
        }
    }

    pub(crate) fn as_f32(&self) -> Option<f32> {
        match *self {
            Self::F32(v) => Some(v),
            _ => None,
        }
    }

    pub(crate) fn as_str(&self) -> Option<&'a str> {
        match *self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    pub(crate) fn as_bytes(&self) -> Option<&'a [u8]> {
        match *self {
            Self::Bytes(b) => Some(b),
            _ => None,
        }
    }
}

pub(crate) fn parse_utf<'a>(buf: &'a [u8], off: usize) -> Option<Vec<HashMap<&'a str, UtfVal<'a>>>> {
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
            8 => (pos + 4 <= t.len()).then_some((UtfVal::F32(f32::from_bits(read_be_u32(t, pos))), pos + 4)),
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
pub(crate) fn read_be_u16(b: &[u8], off: usize) -> u16 {
    if off + 2 <= b.len() { u16::from_be_bytes([b[off], b[off + 1]]) } else { 0 }
}

#[inline]
pub(crate) fn read_be_u32(b: &[u8], off: usize) -> u32 {
    if off + 4 <= b.len() { u32::from_be_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]) } else { 0 }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{
        AdsrSpec, BandpassSpec, BiquadSpec, DecodedSe, UtfVal, apply_adsr, apply_bandpass, apply_biquad, cri_cutoff_hz,
        parse_cmd_params,
    };

    #[test]
    fn adsr_attacks_holds_then_decays_to_sustain() {
        let shape = |spec| {
            let mut se = DecodedSe { samples: vec![1.0_f32; 44_100], channels: 1, sample_rate: 44_100 };
            apply_adsr(&mut se, spec);
            se.samples
        };
        let at = |ms: usize| ms * 441 / 10;

        // The hold/slide step cue: no attack, so it starts at full level.
        let step = shape(AdsrSpec { attack_ms: 0, hold_ms: 20, decay_ms: 100, sustain: Some(0.40), release_ms: 500 });
        assert!(step[..at(20)].iter().all(|&s| s > 0.9999), "hold keeps full level from the first sample");
        assert!((step[at(70)] - 0.70).abs() < 0.01, "half of the decay sits halfway to 0.40");
        assert!((step[at(121)] - 0.40).abs() < 1e-4 && (step[at(900)] - 0.40).abs() < 1e-4, "sustain holds 0.40");

        let attack = shape(AdsrSpec { attack_ms: 20, ..AdsrSpec::default() });
        assert!(attack[0].abs() < 1e-6, "attack starts silent");
        assert!((attack[at(10)] - 0.5).abs() < 0.01 && attack[at(20)] > 0.9999, "attack ramps to full level");
    }

    #[test]
    fn op_37_is_a_hold_time_and_op_36_an_attack_time() {
        // `Op 37 [0, 20]`, `Op 38 [100, curve 100]`, `Op 39 4000`, as on the hold/slide step cue.
        let cmd = [0, 37, 4, 0, 9, 0, 20, 0, 38, 4, 0, 100, 0, 100, 0, 39, 2, 0x0f, 0xa0];
        let rows = [HashMap::from([("Command", UtfVal::Bytes(&cmd))])];
        let adsr = parse_cmd_params(&rows, 0, &[]).adsr;
        assert_eq!((adsr.attack_ms, adsr.hold_ms, adsr.decay_ms), (0, 20, 100));
        assert_eq!(adsr.sustain, Some(0.4));

        let cmd = [0, 36, 4, 0, 15, 0, 100];
        let rows = [HashMap::from([("Command", UtfVal::Bytes(&cmd))])];
        assert_eq!(parse_cmd_params(&rows, 0, &[]).adsr.attack_ms, 15);
    }

    #[test]
    fn cri_filters_use_the_game_cutoff_curve_and_type_numbering() {
        // 24 * 1000^x, as computed at chusanApp.exe 0x13814eb.
        assert!((cri_cutoff_hz(0) - 24.0).abs() < 1e-6);
        assert!((cri_cutoff_hz(10_000) - 24_000.0).abs() < 1e-3);
        assert!((cri_cutoff_hz(5000) - 758.95).abs() < 0.1);
        assert!((cri_cutoff_hz(0x0e74) - 309.3).abs() < 0.5);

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
        let unity = std::f32::consts::FRAC_1_SQRT_2;

        // `se_air_cut_break` track 538: Op 31 type 6 (peaking) at 0x0e74 = 309 Hz, Q 0.79, gain 0.23.
        let peak = |se: &mut DecodedSe| {
            apply_biquad(se, BiquadSpec { filter_type: 6, cof_x10000: 0x0e74, q_x100: 79, gain_x100: 23 });
        };
        let at_center = sine_rms(309.0, peak);
        assert!((at_center / unity - 0.23).abs() < 0.02, "peaking gain 0.23 at its centre, got {at_center}");
        assert!((sine_rms(8000.0, peak) - unity).abs() < 0.03, "peaking cut leaves 8 kHz alone");

        // Type 4 is a low shelf: 0x1194 = 537 Hz, gain 1.93 lifts the bass and leaves the treble.
        let shelf = |se: &mut DecodedSe| {
            apply_biquad(se, BiquadSpec { filter_type: 4, cof_x10000: 0x1194, q_x100: 239, gain_x100: 193 });
        };
        assert!((sine_rms(60.0, shelf) / unity - 1.93).abs() < 0.08, "low shelf lifts 60 Hz by its gain");
        assert!((sine_rms(10_000.0, shelf) - unity).abs() < 0.03, "low shelf leaves 10 kHz alone");

        // Type 2 is a high-pass: 0x157c = 1072 Hz.
        let hpf = |se: &mut DecodedSe| {
            apply_biquad(se, BiquadSpec { filter_type: 2, cof_x10000: 0x157c, q_x100: 100, gain_x100: 100 });
        };
        assert!(sine_rms(100.0, hpf) < 0.02);
        assert!((sine_rms(6000.0, hpf) - unity).abs() < 0.03);

        // `se_air_cut_break` track 537: Op 32 bandpass low 0.25 (135 Hz), high 1.0 (open).
        let bp = |se: &mut DecodedSe| {
            apply_bandpass(se, BandpassSpec { cof_low_x10000: 2500, cof_high_x10000: 10_000 });
        };
        assert!(sine_rms(30.0, bp) < unity * 0.12, "30 Hz sits well below the 135 Hz low cutoff");
        assert!((sine_rms(135.0, bp) / unity - 0.5).abs() < 0.05, "two sections give -6 dB at the cutoff");
        assert!(sine_rms(1000.0, bp) > unity * 0.95, "1 kHz passes");
        assert!(sine_rms(5000.0, bp) > unity * 0.95, "5 kHz passes");
    }

    #[test]
    fn balance_trims_shrink_the_spread_and_cap_the_loudest() {
        use super::SeBalance;
        let db = |lufs: f32| 20.0 * SeBalance::trim_for_loudness(lufs).log10();
        assert!(db(SeBalance::TARGET_LUFS).abs() < 1e-4, "a cue at the target is left alone");
        // A quiet cue is lifted and a loud one lowered, by 60 % of the distance: the order survives.
        assert!((db(-21.0) - 6.0).abs() < 1e-3);
        assert!((db(-16.0) - 3.0).abs() < 1e-3);
        assert!((db(-7.0) + 2.4).abs() < 1e-3);
        assert!(-16.0 + db(-16.0) < -7.0 + db(-7.0));
        // A result voice at +2 LUFS lands on the ceiling, 3 LU over the target.
        assert!((2.0 + db(2.0) - (SeBalance::TARGET_LUFS + SeBalance::CEILING_LU)).abs() < 1e-3);
        assert!((db(-40.0) - SeBalance::MAX_BOOST_DB).abs() < 1e-4, "the boost is bounded");
    }

    #[test]
    fn momentary_loudness_follows_bs1770() {
        // A 997 Hz full-scale sine on both channels reads 0 LUFS (one channel alone is -3.01).
        let sr = 48_000_u32;
        let samples: Vec<f32> = (0..sr)
            .flat_map(|i| {
                let s = (std::f64::consts::TAU * 997.0 * f64::from(i) / f64::from(sr)).sin() as f32;
                [s, s]
            })
            .collect();
        let stereo = DecodedSe { samples, channels: 2, sample_rate: sr };
        let lufs = super::momentary_loudness_lufs(&stereo).expect("audible");
        assert!(lufs.abs() < 0.15, "got {lufs}");
        let mono = DecodedSe {
            samples: stereo.samples.iter().step_by(2).copied().collect(),
            channels: 1,
            sample_rate: sr,
        };
        let mono_lufs = super::momentary_loudness_lufs(&mono).expect("audible");
        assert!((mono_lufs - lufs).abs() < 0.01, "a mono cue plays on both speakers");
        let silent = DecodedSe { samples: vec![0.0; 4800], channels: 1, sample_rate: sr };
        assert!(super::momentary_loudness_lufs(&silent).is_none());
    }

    #[test]
    fn chunithm_se_bank_decodes_all_gameplay_and_result_cues() {
        let dir = std::path::Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        if !dir.join("App/data/sound/chu.acb").is_file() {
            return;
        }
        let bank = super::ChunithmSeBank::load(dir).expect("chu.acb loads");
        for kind in crate::engine::UmiguriSe::ALL {
            let se = bank.voices[kind.index()].as_ref().unwrap_or_else(|| panic!("{kind:?} failed to decode"));
            assert!(!se.samples.is_empty(), "{kind:?} decoded empty samples");
            let peak = se.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            assert!(peak > 0.05, "{kind:?} decoded near-silent signal (peak {peak})");
        }
        let bgm = bank.result_bgm.as_ref().expect("CHU_BGM_RESULT decodes from chu.awb");
        assert_eq!(bgm.channels, 2);
        assert_eq!(bgm.sample_rate, 48_000);
        assert_eq!(bgm.loop_start_frame, 203_294, "exact HCA loop start frame");
        assert_eq!(bgm.loop_end_frame, 1_965_176, "exact HCA loop end frame matching chu.acb NumSamples");
        let bgm_peak = bgm.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        assert!(bgm_peak > 0.1, "CHU_BGM_RESULT has audible audio (peak {bgm_peak})");

        // Verify ACF, SoundCue0/1 tables, Op 65 categories, and all 10 Options_Tap_Inst variants.
        assert!(bank.acf().is_some(), "chu.acf loaded");
        assert!(bank.sound_tables().is_some(), "Sound*TableRecord.bin loaded");
        assert!(bank.cue_categories(crate::engine::UmiguriSe::Tap).contains(&14));
        assert!(bank.cue_categories(crate::engine::UmiguriSe::VoiceFullCombo).contains(&3));
        assert_eq!(bank.cue_limits[crate::engine::UmiguriSe::AirCrush.index()], Some(1));

        for (i, label) in super::TAP_SE_SELECTOR_LABELS.iter().enumerate() {
            let tap = bank.tap_variants[i].as_ref().unwrap_or_else(|| panic!("Tap variant {i} ({label}) missing"));
            let peak = tap.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            assert!(peak > 0.05, "Tap variant {i} ({label}) near-silent (peak {peak})");
            let atk = bank.attack_variants[i].as_ref().unwrap_or_else(|| panic!("Attack variant {i} ({label}) missing"));
            let apeak = atk.samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            assert!(apeak > 0.05, "Attack variant {i} ({label}) near-silent (peak {apeak})");
        }
        // Confirm distinct variants actually differ (Default vs Taiko vs maimai).
        assert_ne!(
            bank.tap_variants[0].as_ref().unwrap().samples,
            bank.tap_variants[7].as_ref().unwrap().samples,
            "Default and Taiko tap SE must have distinct waveforms"
        );
        assert_ne!(
            bank.tap_variants[0].as_ref().unwrap().samples,
            bank.tap_variants[8].as_ref().unwrap().samples,
            "Default and maimai tap SE must have distinct waveforms"
        );

        // Verify AISAC gain evaluation across steps 0, 5 (default = unity), 10 (1.55x).
        // `Phone_1pass` bus/category attenuation is baked into the decoded waveforms, so
        // `eval_playback_gain` matches the exact CRI AtomEx AISAC multiplier.
        let mut mix = super::ChunithmMixConfig { pc_balance: false, ..Default::default() };
        assert!((bank.eval_se_gain(crate::engine::UmiguriSe::Guide, &mix) - 1.0).abs() < 1e-4);
        assert!((bank.eval_se_gain(crate::engine::UmiguriSe::Tap, &mix) - 0.996).abs() < 1e-4);
        assert!((bank.eval_playback_gain(crate::engine::UmiguriSe::Guide, &mix) - 1.0).abs() < 1e-4);
        assert!((bank.eval_playback_gain(crate::engine::UmiguriSe::AirCrush, &mix) - 1.0).abs() < 1e-4);
        assert!((bank.eval_playback_gain(crate::engine::UmiguriSe::ResultFullCombo, &mix) - 1.0).abs() < 1e-4);
        mix.vol_guide = 0;
        assert_eq!(bank.eval_se_gain(crate::engine::UmiguriSe::Guide, &mix), 0.0);
        assert_eq!(bank.eval_playback_gain(crate::engine::UmiguriSe::Guide, &mix), 0.0);
        mix.vol_air = 10;
        assert!((bank.eval_se_gain(crate::engine::UmiguriSe::Air, &mix) - 1.55).abs() < 1e-4);
        assert!((bank.eval_playback_gain(crate::engine::UmiguriSe::AirCrush, &mix) - 1.55).abs() < 1e-4);

        // Verify authentic `Phone_1pass` (Ch 4/5 Rear Speaker headphone mix) balance directly from
        // `chu.acf` + `chu.acb` (`HeadphoneMasterVolume = 0.70`, `SE_Game = 0.75`, Tap `Phone_1pass = 0.80`).
        let win_rms = |kind: crate::engine::UmiguriSe| -> f32 {
            let se = bank.voices[kind.index()].as_ref().unwrap();
            let win = ((se.sample_rate as usize * 80) / 1000).max(1) * usize::from(se.channels.max(1));
            #[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, reason = "test RMS measurement")]
            if se.samples.len() <= win {
                let ss: f64 = se.samples.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
                (ss / se.samples.len().max(1) as f64).sqrt() as f32
            } else {
                let mut acc: f64 = se.samples[..win].iter().map(|&x| f64::from(x) * f64::from(x)).sum();
                let mut best = acc;
                for i in win..se.samples.len() {
                    let a = f64::from(se.samples[i]);
                    let b = f64::from(se.samples[i - win]);
                    acc += a * a - b * b;
                    if acc > best {
                        best = acc;
                    }
                }
                (best.max(0.0) / win as f64).sqrt() as f32
            }
        };
        let guide_rms = win_rms(crate::engine::UmiguriSe::Guide);
        let tap_rms = win_rms(crate::engine::UmiguriSe::Tap);
        let extap_rms = win_rms(crate::engine::UmiguriSe::ExTap);
        let air_rms = win_rms(crate::engine::UmiguriSe::Air);
        let crush_rms = win_rms(crate::engine::UmiguriSe::AirCrush);
        assert!(
            guide_rms < tap_rms && tap_rms < extap_rms,
            "authentic Phone_1pass hierarchy: Guide ({guide_rms:.4}) < Tap ({tap_rms:.4}) < ExTap ({extap_rms:.4})"
        );
        assert!(
            (0.10..=0.22).contains(&tap_rms),
            "Tap Default Phone_1pass 80ms RMS should be ~0.16 (-4.2 dB vs music 0.26), got {tap_rms:.4}"
        );
        assert!(
            air_rms > 0.14 && air_rms < 0.28,
            "se_air_cut_up Phone_1pass Tr[94] 80ms RMS should be ~0.20, got {air_rms:.4}"
        );
        assert!(
            crush_rms > 0.18 && crush_rms < 0.34,
            "se_air_cut_break 2-layer Phone_1pass 80ms RMS should be ~0.26, got {crush_rms:.4}"
        );
    }
}
