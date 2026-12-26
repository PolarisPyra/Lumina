use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::acf::{
    AISAC_CONTROL_GUIDE_VOLUME, AISAC_CONTROL_SKILL_VOLUME, BUS_NAME_PHONE_1PASS, AcfConfiguration,
    MixSettings, SoundTables, DEFAULT_VOLUME_STEPS, HIGHEST_VOLUME_STEP, NO_ROW, TAP_SOUND_EFFECT_SELECTOR_LABELS,
    TAP_SOUND_EFFECT_VARIANT_COUNT, VOLUME_STEP_COUNT, atom_command, parse_sequence_categories, parse_sequence_cue_limit, parse_track_selector_label,
    resolve_data_file,
};
use crate::SoundEffect;
use crate::envelope::{Envelope, EnvelopeCurve, EnvelopeParameters, SoundLayer};
use crate::hca::afs2;

const ADX_KEY_START: u16 = 0x03f9;
const ADX_KEY_MULTIPLIER: u16 = 0x0265;
const ADX_KEY_ADD: u16 = 0x0dff;
/// Lowest sample rate the filters and the loudness measurement are designed for.
const MINIMUM_SAMPLE_RATE: u32 = 8000;

/// K-weighting of ITU-R BS.1770 as rate-independent filter parameters.
mod k_weighting {
    pub(super) const SHELF_FREQUENCY: f64 = 1_681.974_450_955_533;
    pub(super) const SHELF_Q: f64 = 0.707_175_236_955_419_6;
    pub(super) const SHELF_GAIN_DECIBELS: f64 = 3.999_843_853_973_347;
    /// Power of the shelf's gain that weights its middle coefficient.
    pub(super) const SHELF_BAND_GAIN_EXPONENT: f64 = 0.499_666_774_154_541_6;
    pub(super) const HIGH_PASS_FREQUENCY: f64 = 38.135_470_876_024_44;
    pub(super) const HIGH_PASS_Q: f64 = 0.500_327_037_323_877_3;
}

const LOUDNESS_WINDOW_SECONDS: f64 = 0.1;
/// Mean power at or below this counts as silence.
const SILENT_POWER: f64 = 1e-12;
/// Offset from mean K-weighted power in decibels to LUFS (ITU-R BS.1770).
const LOUDNESS_OFFSET: f64 = -0.691;

/// Most waveforms kept from one hold, slide or AIR CRUSH cue.
const NOTE_CUE_MAXIMUM_LAYERS: usize = 2;
/// Most waveforms kept from one skill or result screen cue.
const SCREEN_CUE_MAXIMUM_LAYERS: usize = 4;

/// Volume step that plays at a gain of `1.0` when there is no `chu.acf`.
const UNITY_VOLUME_STEP: f32 = 5.0;

/// `CueTable.ReferenceType` of a cue that plays a `SequenceTable` row.
const REFERENCE_TYPE_SEQUENCE: u32 = 3;
/// Type of a `SynthTable.ReferenceItems` entry that points at a `WaveformTable` row.
const REFERENCE_ITEM_WAVEFORM: u16 = 1;

/// `Streaming` and `EncodeType` values of `WaveformTable`.
mod waveform {
    pub(super) const IN_MEMORY: u32 = 0;
    pub(super) const STREAMED: u32 = 1;
    pub(super) const ENCODING_ADX: u32 = 0;
    pub(super) const ENCODING_HCA: u32 = 2;
}

/// Tracks that send no more than this to `Phone_1pass` are skipped.
const SILENT_SEND_LEVEL: f32 = 1e-6;
/// Gains this close to `1.0` leave the samples as they are.
const UNITY_GAIN_TOLERANCE: f32 = 1e-4;
/// Stored curve strength to `f32`.
const CURVE_STRENGTH_SCALE: f32 = 0.01;
/// Levels that can each carry their own filter: synth, track and sequence.
const PARAMETER_LEVELS: usize = 3;

/// Filters whose leading coefficient is smaller than this are skipped.
const SMALLEST_LEADING_COEFFICIENT: f64 = 1e-12;
/// Stored cutoff to normalized cutoff.
const CUTOFF_SCALE: f32 = 1e-4;
/// Normalized cutoff to hertz, see [`cri_cutoff_hz`].
mod cutoff_curve {
    /// `2^-16`.
    pub(super) const LOWEST_POSITION: f32 = 1.525_878_9e-5;
    pub(super) const HIGHEST_POSITION: f32 = 0.999_984_74;
    pub(super) const LOWEST_FREQUENCY: f32 = 24.0;
    pub(super) const HIGHEST_FREQUENCY: f32 = 24_000.0;
    /// `log2(1000) / log2(24)`.
    pub(super) const EXPONENT_RANGE: f32 = 2.173_580_4;
    /// `log2(24)`.
    pub(super) const LOWEST_FREQUENCY_EXPONENT: f32 = 4.584_962_4;
}

/// Highest `Op 31` filter type with a design of its own.
const LAST_FILTER_TYPE: u8 = 6;
/// Biquad designs of the game's DSP, one below the matching `Op 31` filter type.
mod filter_design {
    pub(super) const LOW_PASS: u8 = 0;
    pub(super) const HIGH_PASS: u8 = 1;
    pub(super) const NOTCH: u8 = 2;
    pub(super) const LOW_SHELF: u8 = 3;
    pub(super) const HIGH_SHELF: u8 = 4;
    pub(super) const PEAKING: u8 = 5;
}
/// Stored Q and gain of `Op 31` to `f32`.
const FILTER_FIELD_SCALE: f32 = 0.01;
const LOWEST_Q: f32 = 0.001;
const HIGHEST_Q: f32 = 10.0;
/// `2^-16`.
const LOWEST_FILTER_GAIN: f32 = 1.525_878_9e-5;
/// Lowest filter frequency in hertz.
const LOWEST_FILTER_FREQUENCY: f32 = 10.0;
/// Filter frequencies stay this many hertz below half the sample rate.
const NYQUIST_MARGIN: f32 = 100.0;
/// A band narrower than this many hertz lets nothing through.
const NARROWEST_BAND: f32 = 1.0;

/// Samples one step of the block filter handles.
const BLOCK_SAMPLES: usize = 4;
/// Rows of the block filter matrix: four inputs and four state values.
const BLOCK_ROWS: usize = 8;

const CENTS_PER_OCTAVE: f64 = 1200.0;
/// Mixed cues that peak above this are scaled down to it.
const HIGHEST_MIXED_PEAK: f32 = 4.0;

/// CRI ADX: field offsets of the header, the only layout decoded here and the block coding.
mod adx {
    pub(super) const SIGNATURE: u8 = 0x80;
    pub(super) const MINIMUM_HEADER_SIZE: usize = 20;
    pub(super) const DATA_OFFSET: usize = 2;
    /// The stored data offset counts from this byte.
    pub(super) const DATA_OFFSET_ORIGIN: usize = 4;
    pub(super) const ENCODING: usize = 4;
    pub(super) const BLOCK_SIZE: usize = 5;
    pub(super) const BITS_PER_SAMPLE: usize = 6;
    pub(super) const CHANNELS: usize = 7;
    pub(super) const SAMPLE_RATE: usize = 8;
    pub(super) const TOTAL_SAMPLES: usize = 12;
    pub(super) const HIGH_PASS_CUTOFF: usize = 16;
    pub(super) const FLAGS: usize = 19;

    pub(super) const STANDARD_ENCODING: u8 = 3;
    pub(super) const SUPPORTED_BLOCK_SIZE: usize = 18;
    pub(super) const SUPPORTED_BITS_PER_SAMPLE: u8 = 4;
    pub(super) const MAXIMUM_CHANNELS: usize = 2;
    /// `FLAGS` value of a stream whose block scales are encrypted.
    pub(super) const ENCRYPTED_FLAGS: u8 = 9;

    /// Bytes of the scale in front of each block's samples.
    pub(super) const SCALE_SIZE: usize = 2;
    pub(super) const SCALE_MASK: u16 = 0x1fff;
    pub(super) const DATA_BYTES_PER_BLOCK: usize = 16;
    pub(super) const SAMPLES_PER_BLOCK: usize = 32;
    /// Fraction bits of the two prediction coefficients.
    pub(super) const PREDICTION_FRACTION_BITS: u32 = 12;
    /// `2.0` in the prediction's fixed point.
    pub(super) const FIRST_COEFFICIENT_SCALE: f64 = 8192.0;
    /// `-1.0` in the prediction's fixed point.
    pub(super) const SECOND_COEFFICIENT_SCALE: f64 = -4096.0;
    pub(super) const LOWEST_SAMPLE: i32 = -32768;
    pub(super) const HIGHEST_SAMPLE: i32 = 32767;
    pub(super) const FULL_SCALE: f32 = 32768.0;
}

/// CRI `@UTF` tables. The header offsets count from the end of the prefix.
mod utf_table {
    /// Bytes of the `@UTF` signature and the table size.
    pub(super) const PREFIX_SIZE: usize = 8;
    pub(super) const TABLE_SIZE: usize = 4;

    pub(super) const HEADER_SIZE: usize = 24;
    pub(super) const ROWS_OFFSET: usize = 2;
    pub(super) const STRINGS_OFFSET: usize = 4;
    pub(super) const DATA_OFFSET: usize = 8;
    pub(super) const COLUMN_COUNT: usize = 16;
    pub(super) const ROW_LENGTH: usize = 18;
    pub(super) const ROW_COUNT: usize = 20;

    /// Bytes of a column's flags and name offset; a constant value follows them.
    pub(super) const COLUMN_RECORD_SIZE: usize = 5;
    /// Storage in the high half of a column's flags: one value for the whole column.
    pub(super) const STORAGE_CONSTANT: u8 = 3;
    /// Storage in the high half of a column's flags: a value in every row.
    pub(super) const STORAGE_PER_ROW: u8 = 5;

    // Value types in the low half of a column's flags.
    pub(super) const TYPE_U8: u8 = 0;
    pub(super) const TYPE_I8: u8 = 1;
    pub(super) const TYPE_U16: u8 = 2;
    pub(super) const TYPE_I16: u8 = 3;
    pub(super) const TYPE_U32: u8 = 4;
    pub(super) const TYPE_I32: u8 = 5;
    pub(super) const TYPE_U64: u8 = 6;
    pub(super) const TYPE_I64: u8 = 7;
    pub(super) const TYPE_F32: u8 = 8;
    pub(super) const TYPE_F64: u8 = 9;
    pub(super) const TYPE_STRING: u8 = 10;
    pub(super) const TYPE_DATA: u8 = 11;
}

#[derive(Debug, Clone)]
pub(crate) struct DecodedSound {
    /// The sound as it plays when nothing stops it, every layer's EG applied.
    pub(crate) samples: Vec<f32>,
    pub(crate) channels: u16,
    pub(crate) sample_rate: u32,
    /// Every layer before its EG, with that EG, when any layer has one (`Op 36`..`Op 40`); empty
    /// when none does. A stop releases each layer from the level its own EG is at.
    pub(crate) layers: Vec<EnvelopeLayer>,
}

/// One layer of a [`DecodedSound`] before its EG, at the same rate and channel count.
#[derive(Debug, Clone)]
pub(crate) struct EnvelopeLayer {
    pub(crate) samples: Vec<f32>,
    /// `None`: the layer has no EG.
    pub(crate) envelope: Option<EnvelopeParameters>,
}

#[derive(Debug, Clone)]
pub(crate) struct DecodedMusic {
    pub(crate) samples: Vec<f32>,
    pub(crate) channels: u16,
    pub(crate) sample_rate: u32,
    pub(crate) loop_start_frame: usize,
    pub(crate) loop_end_frame: usize,
}

impl DecodedMusic {
    /// The music as interleaved stereo at `destination_rate` with its loop as `(start, end)` frames.
    pub(crate) fn stereo_loop_at(&self, destination_rate: u32) -> Option<(Vec<f32>, usize, usize)> {
        let stereo = lumina_audio::resample_to_stereo(
            &self.samples,
            self.channels,
            self.sample_rate,
            destination_rate,
        );
        let total_frames = stereo.len() / 2;
        if total_frames == 0 || self.sample_rate == 0 {
            return None;
        }
        let scale =
            |f: usize| ((f as u64 * u64::from(destination_rate)) / u64::from(self.sample_rate)) as usize;
        let loop_end = scale(self.loop_end_frame).min(total_frames);
        let loop_start = scale(self.loop_start_frame).min(loop_end.saturating_sub(1));
        Some((stereo, loop_start, loop_end))
    }
}

/// What a CRI AtomEx voice limit counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceLimitScope {
    /// The plays of one cue (`chu.acb` `Op 79`). The Tap and Attack selector variants are tracks of
    /// the Tap and Attack cues, so they count here too.
    Cue(SoundEffect),
    /// The plays of every cue in one `chu.acf` category (`Op 73`).
    Category(u32),
}

/// A voice limit: at most `limit` plays of `scope` sound at once, and starting another stops the
/// oldest, which then fades out over its own release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoiceLimit {
    pub scope: VoiceLimitScope,
    pub limit: u16,
}

#[derive(Debug, Clone)]
pub struct SoundBank {
    pub(crate) source_directory: PathBuf,
    pub(crate) voices: [Option<DecodedSound>; SoundEffect::COUNT],
    pub(crate) tap_variants: [Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT],
    pub(crate) attack_variants: [Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT],
    pub(crate) cue_categories: [Vec<u32>; SoundEffect::COUNT],
    pub(crate) cue_limits: [Option<u16>; SoundEffect::COUNT],
    pub(crate) result_music: Option<DecodedMusic>,
    pub(crate) acf: Option<AcfConfiguration>,
    pub(crate) sound_tables: Option<SoundTables>,
    pub(crate) balance: LoudnessBalance,
}

/// Per-cue gain trims that level the CHUNITHM cues by perceived loudness for desktop listening.
///
/// The arcade headphone mix is authored for a cabinet: on `Phone_1pass` the result voices sit about
/// 15 dB above a tap and the quietest gameplay cues about 14 dB below the loudest. Each cue's loudest
/// 100 ms is measured with ITU-R BS.1770 K-weighting when the bank loads; its distance from
/// [`Self::TARGET_LUFS`] is scaled by `1 - STRENGTH` (so the game's ordering survives), and nothing may
/// end up more than [`Self::CEILING_LU`] above the target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoudnessBalance {
    kinds: [f32; SoundEffect::COUNT],
    tap: [f32; TAP_SOUND_EFFECT_VARIANT_COUNT],
    attack: [f32; TAP_SOUND_EFFECT_VARIANT_COUNT],
}

impl Default for LoudnessBalance {
    fn default() -> Self {
        Self {
            kinds: [1.0; SoundEffect::COUNT],
            tap: [1.0; TAP_SOUND_EFFECT_VARIANT_COUNT],
            attack: [1.0; TAP_SOUND_EFFECT_VARIANT_COUNT],
        }
    }
}

impl LoudnessBalance {
    /// Loudness the cues are pulled toward, in LUFS over a cue's loudest 100 ms.
    pub const TARGET_LUFS: f32 = -11.0;
    /// Share of a cue's distance from the target that is removed.
    pub const STRENGTH: f32 = 0.6;
    /// No cue stays louder than the target by more than this.
    pub const CEILING_LU: f32 = 3.0;
    /// Largest boost and cut a trim may apply, in dB.
    pub const MAX_BOOST_DECIBELS: f32 = 6.0;
    pub const MAX_CUT_DECIBELS: f32 = 16.0;

    /// The linear gain trim for a cue whose loudest 100 ms measures `lufs`.
    #[must_use]
    pub fn trim_for_loudness(lufs: f32) -> f32 {
        let leveled = lufs + Self::STRENGTH * (Self::TARGET_LUFS - lufs);
        let leveled = leveled.min(Self::TARGET_LUFS + Self::CEILING_LU);
        let decibels = (leveled - lufs).clamp(-Self::MAX_CUT_DECIBELS, Self::MAX_BOOST_DECIBELS);
        10.0_f32.powf(decibels / 20.0)
    }

    fn measure(
        voices: &[Option<DecodedSound>; SoundEffect::COUNT],
        tap: &[Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT],
        attack: &[Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT],
    ) -> Self {
        let trim = |sound: &Option<DecodedSound>| {
            sound.as_ref()
                .and_then(momentary_loudness_lufs)
                .map_or(1.0, Self::trim_for_loudness)
        };
        Self {
            kinds: std::array::from_fn(|i| trim(&voices[i])),
            tap: std::array::from_fn(|i| trim(&tap[i])),
            attack: std::array::from_fn(|i| trim(&attack[i])),
        }
    }

    /// The trim for `kind`; Tap and Attack follow the `Options_Tap_Inst` variant `tap_sound_effect_kind`.
    #[must_use]
    pub fn trim(&self, kind: SoundEffect, tap_sound_effect_kind: u8) -> f32 {
        let variant = usize::from(tap_sound_effect_kind).min(TAP_SOUND_EFFECT_VARIANT_COUNT - 1);
        match kind {
            SoundEffect::Tap => self.tap[variant],
            SoundEffect::Attack => self.attack[variant],
            _ => self.kinds[kind.index()],
        }
    }
}

/// Loudness of the loudest 100 ms of `se` in LUFS (ITU-R BS.1770 K-weighting; a mono cue counts as
/// playing on both speakers). `None` for an empty or silent cue.
fn momentary_loudness_lufs(sound: &DecodedSound) -> Option<f32> {
    let ch = usize::from(sound.channels).max(1);
    let sr = f64::from(sound.sample_rate.max(MINIMUM_SAMPLE_RATE));
    if sound.samples.len() < ch {
        return None;
    }
    let mut weighted = DecodedSound {
        samples: sound.samples.clone(),
        channels: sound.channels,
        sample_rate: sound.sample_rate,
        layers: Vec::new(),
    };
    // Stage 1: +4 dB high shelf at 1682 Hz. Stage 2: 38 Hz high-pass. Both in the rate-independent form.
    let k = (std::f64::consts::PI * k_weighting::SHELF_FREQUENCY / sr).tan();
    let q = k_weighting::SHELF_Q;
    let vh = 10.0_f64.powf(k_weighting::SHELF_GAIN_DECIBELS / 20.0);
    let vb = vh.powf(k_weighting::SHELF_BAND_GAIN_EXPONENT);
    run_biquad_df2t(
        &mut weighted,
        vh + vb * k / q + k * k,
        2.0 * (k * k - vh),
        vh - vb * k / q + k * k,
        1.0 + k / q + k * k,
        2.0 * (k * k - 1.0),
        1.0 - k / q + k * k,
    );
    let k = (std::f64::consts::PI * k_weighting::HIGH_PASS_FREQUENCY / sr).tan();
    let q = k_weighting::HIGH_PASS_Q;
    let a0 = 1.0 + k / q + k * k;
    run_biquad_df2t(
        &mut weighted,
        a0,
        -2.0 * a0,
        a0,
        a0,
        2.0 * (k * k - 1.0),
        1.0 - k / q + k * k,
    );

    let power: Vec<f64> = weighted
        .samples
        .chunks_exact(ch)
        .map(|frame| {
            let sum: f64 = frame.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
            if ch == 1 { sum * 2.0 } else { sum }
        })
        .collect();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "100 ms of frames at an audio rate"
    )]
    let window = ((sr * LOUDNESS_WINDOW_SECONDS) as usize).max(1);
    let mut accumulated: f64 = power.iter().take(window).sum();
    let mut best = accumulated;
    for i in window..power.len() {
        accumulated += power[i] - power[i - window];
        best = best.max(accumulated);
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "window is a few thousand frames"
    )]
    let mean = best / window as f64;
    #[expect(clippy::cast_possible_truncation, reason = "loudness in LUFS fits f32")]
    (mean > SILENT_POWER).then(|| (LOUDNESS_OFFSET + 10.0 * mean.log10()) as f32)
}

const SYSTEM_VOICE_CUES: [(SoundEffect, &str, &str); 17] = [
    (SoundEffect::VoiceFullCombo, "SYSTEMVOICE0001_0001", "0001"),
    (SoundEffect::VoiceAllJustice, "SYSTEMVOICE0001_0002", "0002"),
    (SoundEffect::VoiceNewRecord, "SYSTEMVOICE0001_0009", "0009"),
    (SoundEffect::VoiceRankD, "SYSTEMVOICE0001_0011", "0011"),
    (SoundEffect::VoiceRankC, "SYSTEMVOICE0001_0012", "0012"),
    (SoundEffect::VoiceRankB, "SYSTEMVOICE0001_0013", "0013"),
    (SoundEffect::VoiceRankBB, "SYSTEMVOICE0001_0014", "0014"),
    (SoundEffect::VoiceRankBBB, "SYSTEMVOICE0001_0015", "0015"),
    (SoundEffect::VoiceRankA, "SYSTEMVOICE0001_0016", "0016"),
    (SoundEffect::VoiceRankAA, "SYSTEMVOICE0001_0017", "0017"),
    (SoundEffect::VoiceRankAAA, "SYSTEMVOICE0001_0018", "0018"),
    (SoundEffect::VoiceRankS, "SYSTEMVOICE0001_0019", "0019"),
    (SoundEffect::VoiceRankSPlus, "SYSTEMVOICE0001_0020", "0020"),
    (SoundEffect::VoiceRankSS, "SYSTEMVOICE0001_0021", "0021"),
    (SoundEffect::VoiceRankSSPlus, "SYSTEMVOICE0001_0022", "0022"),
    (SoundEffect::VoiceRankSSS, "SYSTEMVOICE0001_0023", "0023"),
    (SoundEffect::VoiceRankSSSPlus, "SYSTEMVOICE0001_0024", "0024"),
];

type DecodedVoicesMetadata = (
    [Option<DecodedSound>; SoundEffect::COUNT],
    [Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT],
    [Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT],
    [Vec<u32>; SoundEffect::COUNT],
    [Option<u16>; SoundEffect::COUNT],
);

#[expect(clippy::too_many_lines, reason = "one pass over every cue of the bank")]
fn decode_all_voices(context: &AcbContext<'_>) -> DecodedVoicesMetadata {
    let mut out: [Option<DecodedSound>; SoundEffect::COUNT] = [const { None }; SoundEffect::COUNT];
    let mut categories: [Vec<u32>; SoundEffect::COUNT] = std::array::from_fn(|_| Vec::new());
    let mut limits: [Option<u16>; SoundEffect::COUNT] = [None; SoundEffect::COUNT];

    let mut load = |kind: SoundEffect, database_symbol: &str, fallback: &str, pick: TrackPick| {
        if let Some(cue_index) = context.resolve_cue0(database_symbol, fallback) {
            let (c, limit) = context.cue_sequence_metadata(cue_index);
            let category_gain = context.phone_category_gain(&c);
            categories[kind.index()] = c;
            limits[kind.index()] = limit;
            out[kind.index()] = context.decode_cue_index(cue_index, pick, category_gain);
        }
    };

    load(
        SoundEffect::Guide,
        "CHU_SE_TOUCH_ANSWER",
        "se_touch_answer",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::Tap,
        "CHU_SE_TOUCH_TAP_JCRITICAL_ACTION",
        "se_touch_tap_jcritical_action",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::ExTap,
        "CHU_SE_TOUCH_CHARA_LASER",
        "se_touch_chara_laser",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::Flick,
        "CHU_SE_TOUCH_FLICK_JCRITICAL",
        "se_touch_flick_jcritical",
        TrackPick::FirstPhoneTrack,
    );
    // `se_touch_hold_jcritical` and `se_touch_slide_jcritical` layer two 2.48 s one-shot waveforms
    // (`LoopFlag = 1`, i.e. no loop). Their envelope starts at full level (`Op 37` 20 ms hold), then
    // `Op 38` decays over 100/130 ms to the `Op 39` sustain and the waveform plays out from there.
    load(
        SoundEffect::HoldStep,
        "CHU_SE_TOUCH_HOLD_JCRITICAL",
        "se_touch_hold_jcritical",
        TrackPick::AllPhoneTracks(NOTE_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::SlideStep,
        "CHU_SE_TOUCH_SLIDE_JCRITICAL",
        "se_touch_slide_jcritical",
        TrackPick::AllPhoneTracks(NOTE_CUE_MAXIMUM_LAYERS),
    );
    // `se_air_cut_up` has 3 speaker/headphone tracks (`Tr[92]` SE_Main, `Tr[93]` SE_Sub, `Tr[94]`
    // Phone_1pass); `FirstPhoneTrack` skips speaker-only tracks (`Phone_1pass == 0.0`) and decodes `Tr[94]`.
    load(
        SoundEffect::Air,
        "CHU_SE_AIR_CUT_UP",
        "se_air_cut_up",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::AirDown,
        "CHU_SE_AIR_CUT_DOWN",
        "se_air_cut_down",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::AirHold,
        "CHU_SE_AIR_HOLD_IN",
        "se_air_hold_in",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::AirAction,
        "CHU_SE_AIR_HOLD_BEAT",
        "se_air_hold_beat",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::AirCrush,
        "CHU_SE_AIR_CUT_BREAK",
        "se_air_cut_break",
        TrackPick::AllPhoneTracks(NOTE_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::Attack,
        "CHU_SE_TOUCH_TAP_ATTACK_ACTION",
        "se_touch_tap_attack_action",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::Miss,
        "CHU_SE_TOUCH_TAP_MISS",
        "se_touch_tap_miss",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::Damage,
        "CHU_SE_TOUCH_NONTAP_MISS",
        "se_touch_nontap_miss",
        TrackPick::FirstPhoneTrack,
    );
    // Track-start 1-bar metronome (`Fumen::createClick` -> `CHU_SE_COUNT`) and pre-chart skill cut-in
    // (`PlayMusicInfoObject` State 2 `0xd1cd13` -> `CHU_SE_SKILL_IN`).
    load(
        SoundEffect::Metronome,
        "CHU_SE_COUNT",
        "se_count",
        TrackPick::FirstPhoneTrack,
    );
    load(
        SoundEffect::SkillIn,
        "CHU_SE_SKILL_IN",
        "se_skill_in",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    // Result screen cues (`SoundCue0TableRecord.bin` / `chusanApp.exe:0xd0520d..0xd10283`).
    load(
        SoundEffect::ResultFullCombo,
        "CHU_SE_RESULT_FULLCOMBO",
        "se_result_fullcombo",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultPerfect,
        "CHU_SE_RESULT_PERFECT",
        "se_result_perfect",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::SystemTransition,
        "CHU_SE_SYSTEM_TRANSITION",
        "se_system_transition",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultSuccess,
        "CHU_SE_RESULT_SUCCESS",
        "se_result_success",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultFailed,
        "CHU_SE_RESULT_FAILED",
        "se_result_failed",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultScore,
        "CHU_SE_RESULT_SCORE",
        "se_result_score",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRankS,
        "CHU_SE_RESULT_RANK_S",
        "se_result_rank_s",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRankSPlus,
        "CHU_SE_RESULT_RANK_SPLUS",
        "se_result_rank_splus",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRankSS,
        "CHU_SE_RESULT_RANK_SS",
        "se_result_rank_ss",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRankSSPlus,
        "CHU_SE_RESULT_RANK_SSPLUS",
        "se_result_rank_ssplus",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRankSSS,
        "CHU_SE_RESULT_RANK_SSS",
        "se_result_rank_sss",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRankSSSPlus,
        "CHU_SE_RESULT_RANK_SSSPLUS",
        "se_result_rank_sssplus",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultDetail,
        "CHU_SE_RESULT_DETAIL",
        "se_result_detail",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRatingEffect,
        "CHU_SE_RESULT_RATING_EFFECT",
        "se_result_rating_effect",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultRatingEffectRainbow,
        "CHU_SE_RESULT_RATING_EFFECT_RAINBOW",
        "se_result_rating_effect_rainbow",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );
    load(
        SoundEffect::ResultWindow,
        "CHU_SE_RESULT_WINDOW",
        "se_result_window",
        TrackPick::AllPhoneTracks(SCREEN_CUE_MAXIMUM_LAYERS),
    );

    // Decode all 10 `Options_Tap_Inst` Tap SE variants (`A..=J`) via `Op 100` (`SelectorLabel`)
    // using their exact `Phone_1pass` bus send (`0.80`) and `SE_Game * HeadphoneMasterVolume` (`0.525`).
    let tap_variants = context
        .resolve_cue0(
            "CHU_SE_TOUCH_TAP_JCRITICAL_ACTION",
            "se_touch_tap_jcritical_action",
        )
        .map_or([const { None }; TAP_SOUND_EFFECT_VARIANT_COUNT], |index| {
            let (c, _) = context.cue_sequence_metadata(index);
            context.decode_tap_selector_variants(index, context.phone_category_gain(&c))
        });
    let attack_variants = context
        .resolve_cue0(
            "CHU_SE_TOUCH_TAP_ATTACK_ACTION",
            "se_touch_tap_attack_action",
        )
        .map_or([const { None }; TAP_SOUND_EFFECT_VARIANT_COUNT], |index| {
            let (c, _) = context.cue_sequence_metadata(index);
            context.decode_tap_selector_variants(index, context.phone_category_gain(&c))
        });

    (out, tap_variants, attack_variants, categories, limits)
}

impl SoundBank {
    #[must_use]
    pub fn load(directory: &Path) -> Option<Self> {
        let acb_path = resolve_chunithm_acb(directory)?;
        let data = std::fs::read(&acb_path).ok()?;
        let root_rows = parse_utf(&data, 0)?;
        let root = root_rows.first()?;

        let acf = AcfConfiguration::load_from_directory(directory);
        let sound_tables = SoundTables::load_from_directory(directory);

        let awb = root.get("AwbFile")?.as_bytes()?;
        let wf_rows = parse_utf(root.get("WaveformTable")?.as_bytes()?, 0)?;
        let cn_rows = parse_utf(root.get("CueNameTable")?.as_bytes()?, 0)?;
        let cue_rows = parse_utf(root.get("CueTable")?.as_bytes()?, 0)?;
        let synth_rows = parse_utf(root.get("SynthTable")?.as_bytes()?, 0)?;
        let synth_command_rows = root
            .get("SynthCommandTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .unwrap_or_default();
        let sequence_rows = parse_utf(root.get("SequenceTable")?.as_bytes()?, 0)?;
        let sequence_command_rows = root
            .get("SeqCommandTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .unwrap_or_default();
        let track_rows = parse_utf(root.get("TrackTable")?.as_bytes()?, 0)?;
        let tevent_rows = parse_utf(root.get("TrackEventTable")?.as_bytes()?, 0)?;
        let track_command_rows = parse_utf(root.get("TrackCommandTable")?.as_bytes()?, 0)?;
        let text_values: Vec<&str> = root
            .get("StringValueTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .map(|rows| {
                rows.into_iter()
                    .map(|r| r.get("StringValue").and_then(UtfValue::as_str).unwrap_or(""))
                    .collect()
            })
            .unwrap_or_default();

        let afs = parse_afs2(awb)?;

        let mut cue_by_name: HashMap<&str, usize> = HashMap::with_capacity(cn_rows.len());
        for row in &cn_rows {
            if let (Some(name), Some(index)) = (
                row.get("CueName").and_then(UtfValue::as_str),
                row.get("CueIndex").and_then(UtfValue::as_u32),
            ) {
                cue_by_name.insert(name, index as usize);
            }
        }
        let mut cue_by_id: HashMap<u32, usize> = HashMap::with_capacity(cue_rows.len());
        for (index, row) in cue_rows.iter().enumerate() {
            if let Some(cid) = row.get("CueId").and_then(UtfValue::as_u32) {
                cue_by_id.insert(cid, index);
            }
        }

        let context = AcbContext {
            awb,
            afs: &afs,
            wf_rows: &wf_rows,
            cue_rows: &cue_rows,
            synth_rows: &synth_rows,
            synth_command_rows: &synth_command_rows,
            sequence_rows: &sequence_rows,
            sequence_command_rows: &sequence_command_rows,
            track_rows: &track_rows,
            tevent_rows: &tevent_rows,
            track_command_rows: &track_command_rows,
            text_values: &text_values,
            cue_by_name: &cue_by_name,
            cue_by_id: &cue_by_id,
            acf: acf.as_ref(),
            sound_tables: sound_tables.as_ref(),
        };

        let (mut voices, tap_variants, attack_variants, mut cue_categories, mut cue_limits) =
            decode_all_voices(&context);
        let result_music = context
            .resolve_cue0("CHU_BGM_RESULT", "bgm_result")
            .and_then(|cue_index| {
                decode_streamed_music(&context, &acb_path.with_extension("awb"), cue_index)
            });
        load_system_voices(
            directory,
            acf.as_ref(),
            sound_tables.as_ref(),
            &mut voices,
            &mut cue_categories,
            &mut cue_limits,
        );
        if voices.iter().all(Option::is_none) && result_music.is_none() {
            return None;
        }
        let balance = LoudnessBalance::measure(&voices, &tap_variants, &attack_variants);
        Some(Self {
            source_directory: directory.to_path_buf(),
            balance,
            voices,
            tap_variants,
            attack_variants,
            cue_categories,
            cue_limits,
            result_music,
            acf,
            sound_tables,
        })
    }

    /// Returns the parsed CRI AtomEx Configuration (`chu.acf`), if loaded.
    #[must_use]
    pub fn acf(&self) -> Option<&AcfConfiguration> {
        self.acf.as_ref()
    }

    /// Returns the parsed CHUNITHM `Sound*TableRecord.bin` & `PlayOption*Sound*` tables, if loaded.
    #[must_use]
    pub fn sound_tables(&self) -> Option<&SoundTables> {
        self.sound_tables.as_ref()
    }

    /// Returns the `Op 65` ACF category IDs attached to `kind`.
    #[must_use]
    pub fn cue_categories(&self, kind: SoundEffect) -> &[u32] {
        &self.cue_categories[kind.index()]
    }

    /// The CRI AtomEx voice limits `kind` plays under: its own `chu.acb` `Op 79` cue limit and the
    /// `chu.acf` `Op 73` cue limit of each of its categories that has one.
    ///
    /// `chusanApp.exe` starts every play through one limit node pool per scope (`0x13b8b18`); with no
    /// node free it takes the oldest play's node (`0x13b89b8`, limit type `0`, the only type the
    /// bank uses) and stops that play the way `criAtomExPlayer_Stop` does (`0x136fbd0` ->
    /// `0x138d6d4(pb, 0, reason)`), so the stopped sound fades out over its `Op 40` release.
    pub fn voice_limits(&self, kind: SoundEffect) -> impl Iterator<Item = VoiceLimit> + '_ {
        let cue = self.cue_limits[kind.index()].map(|limit| VoiceLimit {
            scope: VoiceLimitScope::Cue(kind),
            limit,
        });
        let categories = self.cue_categories[kind.index()]
            .iter()
            .filter_map(move |&category| {
                Some(VoiceLimit {
                    scope: VoiceLimitScope::Category(category),
                    limit: self.acf.as_ref()?.category_cue_limit(&[category])?,
                })
            });
        cue.into_iter().chain(categories)
    }

    /// The longest `Op 40` EG release of the sound `kind` plays under `mix_settings`, in ms; `0` when it
    /// has no EG, so a stop fades it out over one ASR block.
    #[must_use]
    pub fn release_ms(&self, kind: SoundEffect, mix_settings: &MixSettings) -> u16 {
        self.sound_for_mix(kind, mix_settings).map_or(0, release_ms)
    }

    /// Evaluates the retail CRI AtomEx AISAC volume multiplier for `kind` under `mix_settings` using
    /// `chu.acf`'s `CategoryTable` -> `GlobalAisacTable` -> `GraphTable` curves and
    /// `PlayOption*Sound*TableRecord.bin` control steps (`0.0` at step 0, `1.00` at default step 5,
    /// `1.55` at step 10).
    #[must_use]
    pub fn sound_gain(&self, kind: SoundEffect, mix_settings: &MixSettings) -> f32 {
        let steps = self
            .sound_tables
            .as_ref()
            .map_or(&DEFAULT_VOLUME_STEPS, |t| &t.volume_steps);
        aisac_gain_for_cue(
            self.acf.as_ref(),
            &self.cue_categories[kind.index()],
            kind,
            *mix_settings,
            steps,
        )
    }

    /// Evaluates the runtime playback gain multiplier for `kind` under `mix_settings`.
    ///
    /// Because each decoded buffer already carries its authentic `Phone_1pass` (Ch 4/5 Rear Speaker)
    /// category gain (`HeadphoneMasterVolume = 0.70` * `SE_Game = 0.75` = `0.525`, `Voice = 0.84`,
    /// Result SE `= 0.70`) and per-cue `Op 111 Bus(Phone_1pass)` send (`0.80` or `1.00`), the
    /// runtime multiplier is the exact CRI AtomEx user volume AISAC curve (`1.00` at default step 5).
    #[must_use]
    pub fn playback_gain(&self, kind: SoundEffect, mix_settings: &MixSettings) -> f32 {
        let steps = self
            .sound_tables
            .as_ref()
            .map_or(&DEFAULT_VOLUME_STEPS, |t| &t.volume_steps);
        let gain = playback_gain_for_cue(
            self.acf.as_ref(),
            &self.cue_categories[kind.index()],
            kind,
            *mix_settings,
            steps,
        );
        if mix_settings.pc_balance {
            gain * self.balance.trim(kind, mix_settings.tap_sound_effect_kind)
        } else {
            gain
        }
    }

    /// The per-cue loudness trims applied while [`MixSettings::pc_balance`] is on.
    #[must_use]
    pub fn balance(&self) -> LoudnessBalance {
        self.balance
    }

    /// Returns a stereo interleaved `f32` copy of the decoded CHUNITHM SE resampled to `destination_rate`.
    #[must_use]
    pub fn stereo_pcm(&self, kind: SoundEffect, destination_rate: u32) -> Option<Vec<f32>> {
        let sound = self.voices[kind.index()].as_ref()?;
        Some(lumina_audio::resample_to_stereo(
            &sound.samples,
            sound.channels,
            sound.sample_rate,
            destination_rate,
        ))
    }

    /// The decoded sound `kind` plays under `mix_settings`: Tap and Attack follow its `Options_Tap_Inst` selector.
    fn sound_for_mix(&self, kind: SoundEffect, mix_settings: &MixSettings) -> Option<&DecodedSound> {
        let index = usize::from(mix_settings.tap_sound_effect_kind).min(TAP_SOUND_EFFECT_VARIANT_COUNT - 1);
        match kind {
            SoundEffect::Tap => self.tap_variants[index]
                .as_ref()
                .or(self.voices[kind.index()].as_ref()),
            SoundEffect::Attack => self.attack_variants[index]
                .as_ref()
                .or(self.voices[kind.index()].as_ref()),
            _ => self.voices[kind.index()].as_ref(),
        }
    }

    /// The layers of `kind` as stereo interleaved `f32` at `destination_rate` with their EGs, respecting the
    /// active `Options_Tap_Inst` selector (`mix_settings.tap_sound_effect_kind`) for Tap and Attack notes.
    #[must_use]
    pub fn layers_for_mix(
        &self,
        kind: SoundEffect,
        mix_settings: &MixSettings,
        destination_rate: u32,
    ) -> Option<Vec<SoundLayer>> {
        Some(sound_layers(self.sound_for_mix(kind, mix_settings)?, destination_rate))
    }

    /// Returns a stereo interleaved `f32` copy of `CHU_BGM_RESULT` resampled to `destination_rate`, along
    /// with its scaled `(loop_start_frame, loop_end_frame)` for sample-accurate looping.
    #[must_use]
    pub fn result_music_pcm(&self, destination_rate: u32) -> Option<(Vec<f32>, usize, usize)> {
        self.result_music.as_ref()?.stereo_loop_at(destination_rate)
    }
}

/// Runtime playback gain multiplier shared by [`SoundBank`] (offline export) and [`crate::SoundSystem`]
/// (live playback and Tap SE preview). Returns the authentic CRI AtomEx AISAC curve gain (`0.0`
/// at step 0, `1.00` at default step 5, `1.55` at step 10); static `Phone_1pass` bus/category
/// attenuation is baked directly from `chu.acf` + `chu.acb` at decode time.
#[must_use]
pub(crate) fn playback_gain_for_cue(
    acf: Option<&AcfConfiguration>,
    category_ids: &[u32],
    kind: SoundEffect,
    mix_settings: MixSettings,
    steps: &[f32; VOLUME_STEP_COUNT],
) -> f32 {
    aisac_gain_for_cue(acf, category_ids, kind, mix_settings, steps)
}

/// Shared AISAC gain evaluator usable from both [`SoundBank`] (offline export) and [`crate::SoundSystem`] (real-time).
#[must_use]
pub(crate) fn aisac_gain_for_cue(
    acf: Option<&AcfConfiguration>,
    category_ids: &[u32],
    kind: SoundEffect,
    mix_settings: MixSettings,
    steps: &[f32; VOLUME_STEP_COUNT],
) -> f32 {
    if let Some(acf) = acf {
        if let Some(gain) = acf.evaluate_categories_aisac_gain(category_ids, &mix_settings, steps) {
            return gain;
        }
        match kind {
            SoundEffect::Metronome => {
                let control = MixSettings::aisac_control_for_step(mix_settings.volume_guide, steps);
                return acf.evaluate_control_volume(AISAC_CONTROL_GUIDE_VOLUME, control);
            }
            SoundEffect::SkillIn => {
                let control = MixSettings::aisac_control_for_step(mix_settings.volume_skill, steps);
                return acf.evaluate_control_volume(AISAC_CONTROL_SKILL_VOLUME, control);
            }
            _ => return 1.0,
        }
    }
    let step = match kind {
        SoundEffect::Guide | SoundEffect::Metronome => mix_settings.volume_guide,
        SoundEffect::Tap | SoundEffect::Attack | SoundEffect::Miss | SoundEffect::Damage => mix_settings.volume_tap,
        SoundEffect::ExTap => mix_settings.volume_extap,
        SoundEffect::HoldStep | SoundEffect::SlideStep => mix_settings.volume_slide,
        SoundEffect::Air
        | SoundEffect::AirDown
        | SoundEffect::AirHold
        | SoundEffect::AirAction
        | SoundEffect::AirCrush => mix_settings.volume_air,
        SoundEffect::Flick => mix_settings.volume_flick,
        SoundEffect::SkillIn => mix_settings.volume_skill,
        _ => return 1.0,
    };
    f32::from(step.min(HIGHEST_VOLUME_STEP)) / UNITY_VOLUME_STEP
}

fn resolve_chunithm_acb(input: &Path) -> Option<PathBuf> {
    resolve_data_file(input, "sound/chu.acb")
}

fn resolve_default_system_voice_acb(input: &Path) -> Option<PathBuf> {
    resolve_data_file(input, "A000/cueFile/cueFile010001/systemvoice0001.acb")
}

impl AcbContext<'_> {
    /// Resolves a `chu.acb` cue index via `SoundCue0TableRecord.bin` (`CueId`) first, falling back to cue name.
    fn resolve_cue0(&self, database_symbol: &str, fallback_name: &str) -> Option<usize> {
        if let Some(cid) = self.sound_tables.and_then(|t| t.cue0_id(database_symbol))
            && let Some(&index) = self.cue_by_id.get(&cid)
        {
            return Some(index);
        }
        self.cue_by_name.get(fallback_name).copied()
    }

    /// Resolves a `systemvoice0001.acb` cue index via `SoundCue1TableRecord.bin` (`CueId`) first, falling back to name.
    fn resolve_cue1(&self, database_symbol: &str, fallback_name: &str) -> Option<usize> {
        if let Some(cid) = self.sound_tables.and_then(|t| t.cue1_id(database_symbol))
            && let Some(&index) = self.cue_by_id.get(&cid)
        {
            return Some(index);
        }
        self.cue_by_name.get(fallback_name).copied()
    }

    /// Extracts `(op65_categories, op79_cue_limit)` from a cue's `SeqCommandTable` entry.
    fn cue_sequence_metadata(&self, cue_index: usize) -> (Vec<u32>, Option<u16>) {
        let Some(cue) = self.cue_rows.get(cue_index) else {
            return (Vec::new(), None);
        };
        if cue.get("ReferenceType").and_then(UtfValue::as_u32) != Some(REFERENCE_TYPE_SEQUENCE) {
            return (Vec::new(), None);
        }
        let Some(reference_index) = cue.get("ReferenceIndex").and_then(UtfValue::as_u32) else {
            return (Vec::new(), None);
        };
        let Some(sequence) = self.sequence_rows.get(reference_index as usize) else {
            return (Vec::new(), None);
        };
        let sequence_command_index = sequence
            .get("CommandIndex")
            .and_then(UtfValue::as_u32)
            .unwrap_or(NO_ROW) as usize;
        let Some(command) = self
            .sequence_command_rows
            .get(sequence_command_index)
            .and_then(|r| r.get("Command"))
            .and_then(UtfValue::as_bytes)
        else {
            return (Vec::new(), None);
        };
        (parse_sequence_categories(command), parse_sequence_cue_limit(command))
    }

    /// Evaluates the `chu.acf` `Phone_1pass` category gain (`HeadphoneMasterVolume` * category
    /// `Volume` * `AISAC[1003]`, normalized to `Music = 1.00`) for `category_ids`.
    fn phone_category_gain(&self, category_ids: &[u32]) -> f32 {
        self.acf
            .map_or(1.0, |a| a.evaluate_phone_category_gain(category_ids))
    }

    /// Resolves the first unmuted `Phone_1pass`-active streamed HCA entry `(stream_awb_id, volume_scale)`
    /// for `cue_index`.
    fn resolve_streamed_hca(&self, cue_index: usize) -> Option<(u32, f32)> {
        let cue = self.cue_rows.get(cue_index)?;
        if cue.get("ReferenceType").and_then(UtfValue::as_u32)? != REFERENCE_TYPE_SEQUENCE {
            return None;
        }
        let reference_index = cue.get("ReferenceIndex").and_then(UtfValue::as_u32)? as usize;
        let sequence = self.sequence_rows.get(reference_index)?;
        let sequence_command_index = sequence
            .get("CommandIndex")
            .and_then(UtfValue::as_u32)
            .unwrap_or(NO_ROW) as usize;
        let sequence_parameters = parse_command_parameters(self.sequence_command_rows, sequence_command_index, self.text_values);
        let track_index_bytes = sequence.get("TrackIndex").and_then(UtfValue::as_bytes)?;
        for &chunk in track_index_bytes.as_chunks::<2>().0 {
            let ti = usize::from(u16::from_be_bytes(chunk));
            let Some(track) = self.track_rows.get(ti) else {
                continue;
            };
            let command_index = track
                .get("CommandIndex")
                .and_then(UtfValue::as_u32)
                .unwrap_or(NO_ROW) as usize;
            let track_parameters = parse_command_parameters(self.track_command_rows, command_index, self.text_values);
            if track_parameters.muted {
                continue;
            }
            let sequence_track_phone_send =
                sequence_parameters.phone_send.unwrap_or(1.0) * track_parameters.phone_send.unwrap_or(1.0);
            if sequence_track_phone_send <= SILENT_SEND_LEVEL {
                continue;
            }
            let event_index = track
                .get("EventIndex")
                .and_then(UtfValue::as_u32)
                .unwrap_or(NO_ROW) as usize;
            let Some(command) = self
                .tevent_rows
                .get(event_index)
                .and_then(|e| e.get("Command"))
                .and_then(UtfValue::as_bytes)
            else {
                continue;
            };
            let mut position = 0;
            while position + atom_command::HEADER_SIZE <= command.len() {
                let operation = read_be_u16(command, position);
                let size = usize::from(command[position + atom_command::SIZE_OFFSET]);
                if operation == atom_command::PLAY_REFERENCE && size >= atom_command::PLAY_REFERENCE_MINIMUM_SIZE && position + atom_command::PLAY_REFERENCE_END <= command.len() {
                    let crt = read_be_u16(command, position + atom_command::HEADER_SIZE);
                    let cri = usize::from(read_be_u16(command, position + atom_command::SECOND_PARAMETER));
                    if crt == atom_command::TARGET_SYNTH
                        && let Some(synth) = self.synth_rows.get(cri)
                        && let Some(items) = synth.get("ReferenceItems").and_then(UtfValue::as_bytes)
                    {
                        let synth_command_index = synth
                            .get("CommandIndex")
                            .and_then(UtfValue::as_u32)
                            .unwrap_or(NO_ROW) as usize;
                        let synth_parameters =
                            parse_command_parameters(self.synth_command_rows, synth_command_index, self.text_values);
                        let phone_send = sequence_track_phone_send * synth_parameters.phone_send.unwrap_or(1.0);
                        if phone_send <= SILENT_SEND_LEVEL {
                            position = position.saturating_add(atom_command::HEADER_SIZE + size);
                            continue;
                        }
                        let volume = sequence_parameters.volume_scale
                            * track_parameters.volume_scale
                            * synth_parameters.volume_scale
                            * phone_send;
                        for &item in items.as_chunks::<4>().0 {
                            let rt = u16::from_be_bytes([item[0], item[1]]);
                            let ri = usize::from(u16::from_be_bytes([item[2], item[3]]));
                            if rt == REFERENCE_ITEM_WAVEFORM
                                && let Some(waveform) = self.wf_rows.get(ri)
                                && waveform.get("Streaming").and_then(UtfValue::as_u32) == Some(waveform::STREAMED)
                                && waveform.get("EncodeType").and_then(UtfValue::as_u32) == Some(waveform::ENCODING_HCA)
                                && let Some(sid) = waveform
                                    .get("StreamAwbId")
                                    .or_else(|| waveform.get("Id"))
                                    .and_then(UtfValue::as_u32)
                            {
                                return Some((sid, volume));
                            }
                        }
                    }
                }
                position = position.saturating_add(atom_command::HEADER_SIZE + size);
            }
        }
        None
    }
}

fn decode_streamed_music(context: &AcbContext<'_>, awb_path: &Path, cue_index: usize) -> Option<DecodedMusic> {
    let (categories, _) = context.cue_sequence_metadata(cue_index);
    let category_gain = context.phone_category_gain(&categories);
    let (stream_id, volume_scale) = context.resolve_streamed_hca(cue_index)?;
    let awb = std::fs::read(awb_path).ok()?;
    let (subkey, entries) = parse_afs2_indexed(&awb)?;
    let &(offset, length) = entries.get(&stream_id)?;
    let hca = awb.get(offset..offset + length)?;
    let (mut sound, loop_bounds) = decode_hca(hca, subkey)?;
    let total_gain = volume_scale * category_gain;
    if (total_gain - 1.0).abs() > UNITY_GAIN_TOLERANCE {
        for s in &mut sound.samples {
            *s *= total_gain;
        }
    }
    let ch = usize::from(sound.channels).max(1);
    let total_frames = sound.samples.len() / ch;
    let (loop_start_frame, loop_end_frame) = loop_bounds.unwrap_or((0, total_frames));
    Some(DecodedMusic {
        samples: sound.samples,
        channels: sound.channels,
        sample_rate: sound.sample_rate,
        loop_start_frame: loop_start_frame.min(total_frames.saturating_sub(1)),
        loop_end_frame: loop_end_frame.min(total_frames),
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "decodes all 17 systemvoice0001 cues via SoundCue1TableRecord.bin"
)]
fn load_system_voices(
    directory: &Path,
    acf: Option<&AcfConfiguration>,
    sound_tables: Option<&SoundTables>,
    voices: &mut [Option<DecodedSound>; SoundEffect::COUNT],
    cue_categories: &mut [Vec<u32>; SoundEffect::COUNT],
    cue_limits: &mut [Option<u16>; SoundEffect::COUNT],
) {
    let Some(acb_path) = resolve_default_system_voice_acb(directory) else {
        return;
    };
    let awb_path = acb_path.with_extension("awb");
    let (Ok(cue_sheet_bytes), Ok(stream_archive_bytes)) =
        (std::fs::read(&acb_path), std::fs::read(&awb_path))
    else {
        return;
    };
    let Some(root_rows) = parse_utf(&cue_sheet_bytes, 0) else {
        return;
    };
    let Some(root) = root_rows.first() else {
        return;
    };
    let (
        Some(waveform_table_bytes),
        Some(cue_name_table_bytes),
        Some(cue_table_bytes),
        Some(synth_table_bytes),
        Some(sequence_table_bytes),
        Some(track_table_bytes),
        Some(track_event_table_bytes),
        Some(track_command_table_bytes),
    ) = (
        root.get("WaveformTable").and_then(UtfValue::as_bytes),
        root.get("CueNameTable").and_then(UtfValue::as_bytes),
        root.get("CueTable").and_then(UtfValue::as_bytes),
        root.get("SynthTable").and_then(UtfValue::as_bytes),
        root.get("SequenceTable").and_then(UtfValue::as_bytes),
        root.get("TrackTable").and_then(UtfValue::as_bytes),
        root.get("TrackEventTable").and_then(UtfValue::as_bytes),
        root.get("TrackCommandTable").and_then(UtfValue::as_bytes),
    )
    else {
        return;
    };
    let (
        Some(wf_rows),
        Some(cn_rows),
        Some(cue_rows),
        Some(synth_rows),
        Some(sequence_rows),
        Some(track_rows),
        Some(tevent_rows),
        Some(track_command_rows),
    ) = (
        parse_utf(waveform_table_bytes, 0),
        parse_utf(cue_name_table_bytes, 0),
        parse_utf(cue_table_bytes, 0),
        parse_utf(synth_table_bytes, 0),
        parse_utf(sequence_table_bytes, 0),
        parse_utf(track_table_bytes, 0),
        parse_utf(track_event_table_bytes, 0),
        parse_utf(track_command_table_bytes, 0),
    )
    else {
        return;
    };
    let synth_command_rows = root
        .get("SynthCommandTable")
        .and_then(UtfValue::as_bytes)
        .and_then(|b| parse_utf(b, 0))
        .unwrap_or_default();
    let sequence_command_rows = root
        .get("SeqCommandTable")
        .and_then(UtfValue::as_bytes)
        .and_then(|b| parse_utf(b, 0))
        .unwrap_or_default();
    let text_values: Vec<&str> = root
        .get("StringValueTable")
        .and_then(UtfValue::as_bytes)
        .and_then(|b| parse_utf(b, 0))
        .map(|rows| {
            rows.into_iter()
                .map(|r| r.get("StringValue").and_then(UtfValue::as_str).unwrap_or(""))
                .collect()
        })
        .unwrap_or_default();
    let mut cue_by_name: HashMap<&str, usize> = HashMap::with_capacity(cn_rows.len());
    for row in &cn_rows {
        if let (Some(name), Some(index)) = (
            row.get("CueName").and_then(UtfValue::as_str),
            row.get("CueIndex").and_then(UtfValue::as_u32),
        ) {
            cue_by_name.insert(name, index as usize);
        }
    }
    let mut cue_by_id: HashMap<u32, usize> = HashMap::with_capacity(cue_rows.len());
    for (index, row) in cue_rows.iter().enumerate() {
        if let Some(cid) = row.get("CueId").and_then(UtfValue::as_u32) {
            cue_by_id.insert(cid, index);
        }
    }
    let context = AcbContext {
        awb: &[],
        afs: &[],
        wf_rows: &wf_rows,
        cue_rows: &cue_rows,
        synth_rows: &synth_rows,
        synth_command_rows: &synth_command_rows,
        sequence_rows: &sequence_rows,
        sequence_command_rows: &sequence_command_rows,
        track_rows: &track_rows,
        tevent_rows: &tevent_rows,
        track_command_rows: &track_command_rows,
        text_values: &text_values,
        cue_by_name: &cue_by_name,
        cue_by_id: &cue_by_id,
        acf,
        sound_tables,
    };
    let Some((subkey, entries)) = parse_afs2_indexed(&stream_archive_bytes) else {
        return;
    };

    let jobs: Vec<(SoundEffect, &[u8], f32)> = SYSTEM_VOICE_CUES
        .iter()
        .filter_map(|&(kind, database_symbol, fallback_name)| {
            let cue_index = context.resolve_cue1(database_symbol, fallback_name)?;
            let (categories, limit) = context.cue_sequence_metadata(cue_index);
            let category_gain = context.phone_category_gain(&categories);
            cue_categories[kind.index()] = categories;
            cue_limits[kind.index()] = limit;
            let (sid, volume) = context.resolve_streamed_hca(cue_index)?;
            let &(offset, length) = entries.get(&sid)?;
            let hca = stream_archive_bytes.get(offset..offset + length)?;
            Some((kind, hca, volume * category_gain))
        })
        .collect();

    let decoded: Vec<(SoundEffect, Option<DecodedSound>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = jobs
            .into_iter()
            .map(|(kind, hca, gain)| {
                scope.spawn(move || {
                    let sound = decode_hca(hca, subkey).map(|(mut sound, _)| {
                        if (gain - 1.0).abs() > UNITY_GAIN_TOLERANCE {
                            for s in &mut sound.samples {
                                *s *= gain;
                            }
                        }
                        sound
                    });
                    (kind, sound)
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    for (kind, sound) in decoded {
        voices[kind.index()] = sound;
    }
}

#[derive(Clone, Copy)]
enum TrackPick {
    FirstPhoneTrack,
    AllPhoneTracks(usize),
}

#[derive(Clone, Copy, Debug)]
struct BiquadSpecification {
    filter_type: u8,
    /// Normalized cutoff x 10000; see `cri_cutoff_hz`.
    cutoff_x10000: u16,
    q_x100: u16,
    gain_x100: u16,
}

#[derive(Clone, Copy, Debug)]
struct BandpassSpecification {
    cutoff_low_x10000: u16,
    cutoff_high_x10000: u16,
}

#[derive(Clone, Copy, Debug, Default)]
struct AdsrSpecification {
    attack_ms: u16,
    /// Time at full level between the attack and the decay (`Op 37`).
    hold_ms: u16,
    decay_ms: u16,
    /// Sustain level (`0.0..=1.0`, defaults to `1.0` when `Op 39` is absent).
    sustain: Option<f32>,
    release_ms: u16,
    /// The curve type and strength bytes of `Op 36`, `Op 38` and `Op 40`.
    attack_curve: Option<EnvelopeCurve>,
    decay_curve: Option<EnvelopeCurve>,
    release_curve: Option<EnvelopeCurve>,
    /// Whether any of `Op 36`..`Op 40` is set, which gives the voice an EG.
    envelope: bool,
}

impl AdsrSpecification {
    fn combine(sequence: Self, track: Self, synth: Self) -> Self {
        Self {
            attack_ms: sequence.attack_ms.max(track.attack_ms).max(synth.attack_ms),
            hold_ms: sequence.hold_ms.max(track.hold_ms).max(synth.hold_ms),
            decay_ms: sequence.decay_ms.max(track.decay_ms).max(synth.decay_ms),
            sustain: synth.sustain.or(track.sustain).or(sequence.sustain),
            release_ms: sequence.release_ms.max(track.release_ms).max(synth.release_ms),
            attack_curve: synth.attack_curve.or(track.attack_curve).or(sequence.attack_curve),
            decay_curve: synth.decay_curve.or(track.decay_curve).or(sequence.decay_curve),
            release_curve: synth.release_curve.or(track.release_curve).or(sequence.release_curve),
            envelope: sequence.envelope || track.envelope || synth.envelope,
        }
    }

    /// The EG these parameters give a voice, or `None` when none is set.
    fn parameters(self) -> Option<EnvelopeParameters> {
        self.envelope.then(|| EnvelopeParameters {
            attack_ms: self.attack_ms,
            attack_curve: self.attack_curve.unwrap_or_default(),
            hold_ms: self.hold_ms,
            decay_ms: self.decay_ms,
            decay_curve: self.decay_curve.unwrap_or_default(),
            sustain: self.sustain.unwrap_or(1.0),
            release_ms: self.release_ms,
            release_curve: self.release_curve.unwrap_or_default(),
        })
    }
}

/// The curve of `Op 36`/`Op 38`/`Op 40`: a type byte and a strength byte in hundredths
/// (`chusanApp.exe:0x1396806`: type to `0x80` via `0x42f5bd`, strength `* 0.01f` to `0x81`).
fn read_curve(command: &[u8], at: usize) -> EnvelopeCurve {
    EnvelopeCurve {
        kind: command[at],
        strength: f32::from(command[at + 1]) * CURVE_STRENGTH_SCALE,
    }
}

#[derive(Clone, Copy)]
struct CommandParameters {
    muted: bool,
    pitch_cents: i32,
    volume_scale: f32,
    /// CRI `Op 111` (`BusSendLevelByName`) send level targeting `Phone_1pass` (Ch 4/5 Rear Speaker
    /// headphone mix). `None` inherits unity (`1.0`). When parent and child both specify it, CRI
    /// AtomEx multiplies them (`chusanApp.exe:0x01386320 mulss`).
    phone_send: Option<f32>,
    adsr: AdsrSpecification,
    biquad: Option<BiquadSpecification>,
    bandpass: Option<BandpassSpecification>,
}

impl Default for CommandParameters {
    fn default() -> Self {
        Self {
            muted: false,
            pitch_cents: 0,
            volume_scale: 1.0,
            phone_send: None,
            adsr: AdsrSpecification::default(),
            biquad: None,
            bandpass: None,
        }
    }
}

fn parse_command_parameters(
    rows: &[HashMap<&str, UtfValue<'_>>],
    command_index: usize,
    text_values: &[&str],
) -> CommandParameters {
    let mut out = CommandParameters::default();
    let Some(command) = rows
        .get(command_index)
        .and_then(|r| r.get("Command"))
        .and_then(UtfValue::as_bytes)
    else {
        return out;
    };
    let mut position = 0;
    while position + atom_command::HEADER_SIZE <= command.len() {
        let operation = read_be_u16(command, position);
        let size = usize::from(command[position + atom_command::SIZE_OFFSET]);
        let end = position.saturating_add(atom_command::HEADER_SIZE + size);
        if end > command.len() {
            break;
        }
        match operation {
            atom_command::PITCH if size == atom_command::PITCH_SIZE => {
                out.pitch_cents += i32::from(i16::from_be_bytes([command[position + atom_command::HEADER_SIZE], command[position + atom_command::PITCH_LOW_BYTE]]));
            }
            atom_command::BIQUAD if size == atom_command::BIQUAD_SIZE => {
                let filter_type = command[position + atom_command::HEADER_SIZE];
                let cutoff_x10000 = read_be_u16(command, position + atom_command::BIQUAD_CUTOFF);
                let q_x100 = read_be_u16(command, position + atom_command::BIQUAD_Q);
                let gain_x100 = read_be_u16(command, position + atom_command::BIQUAD_GAIN);
                if filter_type > 0 && filter_type != atom_command::BIQUAD_IGNORED_TYPE {
                    out.biquad = Some(BiquadSpecification {
                        filter_type,
                        cutoff_x10000,
                        q_x100,
                        gain_x100,
                    });
                }
            }
            atom_command::BANDPASS if size == atom_command::BANDPASS_SIZE => {
                let cutoff_low_x10000 = read_be_u16(command, position + atom_command::HEADER_SIZE);
                let cutoff_high_x10000 = read_be_u16(command, position + atom_command::SECOND_PARAMETER);
                // `0x139662c` reads the low edge as a signed field and drops the op when it is negative.
                // An open band (0, 1.0) parses but is bypassed at apply time (`0x138378a`).
                if cutoff_low_x10000 < atom_command::BANDPASS_NEGATIVE_CUTOFF {
                    out.bandpass = Some(BandpassSpecification {
                        cutoff_low_x10000,
                        cutoff_high_x10000,
                    });
                }
            }
            atom_command::MUTE if size >= 1 && command[position + atom_command::HEADER_SIZE] == 1 => {
                out.muted = true;
            }
            atom_command::ATTACK if size >= atom_command::ATTACK_MINIMUM_SIZE => {
                out.adsr.envelope = true;
                out.adsr.attack_ms = out.adsr.attack_ms.max(read_be_u16(command, position + atom_command::HEADER_SIZE));
                if size >= atom_command::ATTACK_WITH_CURVE_MINIMUM_SIZE {
                    out.adsr.attack_curve = Some(read_curve(command, position + atom_command::SECOND_PARAMETER));
                }
            }
            // `chusanApp.exe:0x013967af` skips the first `u16` and stores the second as the hold time.
            atom_command::HOLD if size == atom_command::HOLD_SIZE => {
                out.adsr.envelope = true;
                out.adsr.hold_ms = out.adsr.hold_ms.max(read_be_u16(command, position + atom_command::SECOND_PARAMETER));
            }
            atom_command::DECAY if size == atom_command::DECAY_SIZE => {
                out.adsr.envelope = true;
                out.adsr.decay_ms = out.adsr.decay_ms.max(read_be_u16(command, position + atom_command::HEADER_SIZE));
                out.adsr.decay_curve = Some(read_curve(command, position + atom_command::SECOND_PARAMETER));
            }
            atom_command::SUSTAIN if size == atom_command::SUSTAIN_SIZE => {
                out.adsr.envelope = true;
                let sus = (f32::from(read_be_u16(command, position + atom_command::HEADER_SIZE)) / atom_command::UNITY_SUSTAIN).clamp(0.0, 1.0);
                out.adsr.sustain = Some(sus);
            }
            atom_command::RELEASE if size == atom_command::RELEASE_SIZE => {
                out.adsr.envelope = true;
                out.adsr.release_ms = out.adsr.release_ms.max(read_be_u16(command, position + atom_command::HEADER_SIZE));
                out.adsr.release_curve = Some(read_curve(command, position + atom_command::SECOND_PARAMETER));
            }
            atom_command::VOLUME if size == atom_command::VOLUME_SIZE => {
                out.volume_scale *= f32::from(read_be_u16(command, position + atom_command::HEADER_SIZE)) / atom_command::UNITY_VOLUME;
            }
            atom_command::BUS_SEND if size == atom_command::BUS_SEND_SIZE => {
                let text_index = usize::from(read_be_u16(command, position + atom_command::HEADER_SIZE));
                if text_values.get(text_index).copied() == Some(BUS_NAME_PHONE_1PASS) {
                    let level = f32::from(read_be_u16(command, position + atom_command::SECOND_PARAMETER)) / atom_command::UNITY_BUS_SEND;
                    out.phone_send = Some(out.phone_send.map_or(level, |previous| previous * level));
                }
            }
            _ => {}
        }
        position = end;
    }
    out
}

struct AcbContext<'a> {
    awb: &'a [u8],
    afs: &'a [(usize, usize)],
    wf_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    cue_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    synth_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    synth_command_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    sequence_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    sequence_command_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    track_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    tevent_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    track_command_rows: &'a [HashMap<&'a str, UtfValue<'a>>],
    text_values: &'a [&'a str],
    cue_by_name: &'a HashMap<&'a str, usize>,
    cue_by_id: &'a HashMap<u32, usize>,
    acf: Option<&'a AcfConfiguration>,
    sound_tables: Option<&'a SoundTables>,
}

type SynthEntry = (
    usize,
    i32,
    f32,
    AdsrSpecification,
    [Option<BiquadSpecification>; PARAMETER_LEVELS],
    [Option<BandpassSpecification>; PARAMETER_LEVELS],
);

impl AcbContext<'_> {
    fn collect_track_entries(
        &self,
        track: &HashMap<&str, UtfValue<'_>>,
        sequence_parameters: CommandParameters,
        category_gain: f32,
        entries: &mut Vec<SynthEntry>,
    ) {
        let command_index = track
            .get("CommandIndex")
            .and_then(UtfValue::as_u32)
            .unwrap_or(NO_ROW) as usize;
        let track_parameters = parse_command_parameters(self.track_command_rows, command_index, self.text_values);
        if track_parameters.muted {
            return;
        }
        let sequence_track_phone_send =
            sequence_parameters.phone_send.unwrap_or(1.0) * track_parameters.phone_send.unwrap_or(1.0);
        if sequence_track_phone_send <= SILENT_SEND_LEVEL {
            return;
        }
        let event_index = track
            .get("EventIndex")
            .and_then(UtfValue::as_u32)
            .unwrap_or(NO_ROW) as usize;
        let Some(event) = self.tevent_rows.get(event_index) else {
            return;
        };
        let Some(command) = event.get("Command").and_then(UtfValue::as_bytes) else {
            return;
        };
        let mut position = 0;
        while position + atom_command::HEADER_SIZE <= command.len() {
            let operation = read_be_u16(command, position);
            let size = usize::from(command[position + atom_command::SIZE_OFFSET]);
            if operation == atom_command::PLAY_REFERENCE && size >= atom_command::PLAY_REFERENCE_MINIMUM_SIZE && position + atom_command::PLAY_REFERENCE_END <= command.len() {
                let crt = read_be_u16(command, position + atom_command::HEADER_SIZE);
                let cri = usize::from(read_be_u16(command, position + atom_command::SECOND_PARAMETER));
                if crt == atom_command::TARGET_SYNTH
                    && let Some(synth) = self.synth_rows.get(cri)
                    && let Some(items) = synth.get("ReferenceItems").and_then(UtfValue::as_bytes)
                {
                    let synth_command_index = synth
                        .get("CommandIndex")
                        .and_then(UtfValue::as_u32)
                        .unwrap_or(NO_ROW) as usize;
                    let synth_parameters =
                        parse_command_parameters(self.synth_command_rows, synth_command_index, self.text_values);
                    let phone_send = sequence_track_phone_send * synth_parameters.phone_send.unwrap_or(1.0);
                    if phone_send <= SILENT_SEND_LEVEL {
                        position = position.saturating_add(atom_command::HEADER_SIZE + size);
                        continue;
                    }
                    let pitch =
                        sequence_parameters.pitch_cents + track_parameters.pitch_cents + synth_parameters.pitch_cents;
                    let volume = sequence_parameters.volume_scale
                        * track_parameters.volume_scale
                        * synth_parameters.volume_scale
                        * phone_send
                        * category_gain;
                    let adsr = AdsrSpecification::combine(sequence_parameters.adsr, track_parameters.adsr, synth_parameters.adsr);
                    let biquads = [synth_parameters.biquad, track_parameters.biquad, sequence_parameters.biquad];
                    let bandpasses = [synth_parameters.bandpass, track_parameters.bandpass, sequence_parameters.bandpass];
                    for &item in items.as_chunks::<4>().0 {
                        let rt = u16::from_be_bytes([item[0], item[1]]);
                        let ri = usize::from(u16::from_be_bytes([item[2], item[3]]));
                        if rt == REFERENCE_ITEM_WAVEFORM
                            && let Some(waveform) = self.wf_rows.get(ri)
                            && waveform.get("Streaming").and_then(UtfValue::as_u32) == Some(waveform::IN_MEMORY)
                            && waveform.get("EncodeType").and_then(UtfValue::as_u32) == Some(waveform::ENCODING_ADX)
                            && let Some(mid) = waveform
                                .get("MemoryAwbId")
                                .or_else(|| waveform.get("Id"))
                                .and_then(UtfValue::as_u32)
                        {
                            entries.push((mid as usize, pitch, volume, adsr, biquads, bandpasses));
                        }
                    }
                }
            }
            position = position.saturating_add(atom_command::HEADER_SIZE + size);
        }
    }

    fn decode_synth_entries(&self, entries: Vec<SynthEntry>) -> Option<DecodedSound> {
        let mut layers: Vec<DecodedSound> = Vec::with_capacity(entries.len());
        for (id, pitch_cents, volume_scale, adsr, biquads, bandpasses) in entries {
            let &(offset, length) = self.afs.get(id)?;
            let slice = self.awb.get(offset..offset + length)?;
            if let Some(mut sound) = decode_adx(slice) {
                if pitch_cents != 0 {
                    sound = pitch_shift(sound, pitch_cents);
                }
                for bandpass_specification in bandpasses.into_iter().flatten() {
                    apply_bandpass(&mut sound, bandpass_specification);
                }
                for biquad_specification in biquads.into_iter().flatten() {
                    apply_biquad(&mut sound, biquad_specification);
                }
                if (volume_scale - 1.0).abs() > UNITY_GAIN_TOLERANCE {
                    for s in &mut sound.samples {
                        *s *= volume_scale;
                    }
                }
                if let Some(envelope) = adsr.parameters() {
                    sound.layers = vec![EnvelopeLayer {
                        samples: sound.samples.clone(),
                        envelope: Some(envelope),
                    }];
                    apply_envelope(&mut sound, envelope);
                }
                layers.push(sound);
            }
        }
        mix_layers(layers)
    }

    fn decode_cue_index(&self, cue_index: usize, pick: TrackPick, category_gain: f32) -> Option<DecodedSound> {
        let cue = self.cue_rows.get(cue_index)?;
        let reference_type = cue.get("ReferenceType").and_then(UtfValue::as_u32)?;
        let reference_index = cue.get("ReferenceIndex").and_then(UtfValue::as_u32)? as usize;
        if reference_type != REFERENCE_TYPE_SEQUENCE {
            return None;
        }
        let sequence = self.sequence_rows.get(reference_index)?;
        let sequence_command_index = sequence
            .get("CommandIndex")
            .and_then(UtfValue::as_u32)
            .unwrap_or(NO_ROW) as usize;
        let sequence_parameters = parse_command_parameters(self.sequence_command_rows, sequence_command_index, self.text_values);
        let track_index_bytes = sequence.get("TrackIndex").and_then(UtfValue::as_bytes)?;

        let mut entries: Vec<SynthEntry> = Vec::new();
        for &chunk in track_index_bytes.as_chunks::<2>().0 {
            let ti = usize::from(u16::from_be_bytes(chunk));
            let Some(track) = self.track_rows.get(ti) else {
                continue;
            };
            self.collect_track_entries(track, sequence_parameters, category_gain, &mut entries);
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
    fn decode_tap_selector_variants(
        &self,
        cue_index: usize,
        category_gain: f32,
    ) -> [Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT] {
        let mut variants: [Option<DecodedSound>; TAP_SOUND_EFFECT_VARIANT_COUNT] =
            [const { None }; TAP_SOUND_EFFECT_VARIANT_COUNT];
        let Some(cue) = self.cue_rows.get(cue_index) else {
            return variants;
        };
        if cue.get("ReferenceType").and_then(UtfValue::as_u32) != Some(REFERENCE_TYPE_SEQUENCE) {
            return variants;
        }
        let Some(reference_index) = cue.get("ReferenceIndex").and_then(UtfValue::as_u32) else {
            return variants;
        };
        let Some(sequence) = self.sequence_rows.get(reference_index as usize) else {
            return variants;
        };
        let sequence_command_index = sequence
            .get("CommandIndex")
            .and_then(UtfValue::as_u32)
            .unwrap_or(NO_ROW) as usize;
        let sequence_parameters = parse_command_parameters(self.sequence_command_rows, sequence_command_index, self.text_values);
        let Some(track_index_bytes) = sequence.get("TrackIndex").and_then(UtfValue::as_bytes) else {
            return variants;
        };
        for &chunk in track_index_bytes.as_chunks::<2>().0 {
            let ti = usize::from(u16::from_be_bytes(chunk));
            let Some(track) = self.track_rows.get(ti) else {
                continue;
            };
            let command_index = track
                .get("CommandIndex")
                .and_then(UtfValue::as_u32)
                .unwrap_or(NO_ROW) as usize;
            let Some(command) = self
                .track_command_rows
                .get(command_index)
                .and_then(|r| r.get("Command"))
                .and_then(UtfValue::as_bytes)
            else {
                continue;
            };
            let Some((selection_index, label_index)) = parse_track_selector_label(command) else {
                continue;
            };
            let selection_name = self.text_values.get(selection_index).copied().unwrap_or("");
            let label_name = self.text_values.get(label_index).copied().unwrap_or("");
            if selection_name != "Options_Tap_Inst" {
                continue;
            }
            let Some(slot) = TAP_SOUND_EFFECT_SELECTOR_LABELS.iter().position(|&l| l == label_name) else {
                continue;
            };
            let mut entries = Vec::new();
            self.collect_track_entries(track, sequence_parameters, category_gain, &mut entries);
            if let Some(sound) = self.decode_synth_entries(entries) {
                variants[slot] = Some(sound);
            }
        }
        variants
    }
}

fn run_biquad_df2t(sound: &mut DecodedSound, b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) {
    if a0.abs() < SMALLEST_LEADING_COEFFICIENT {
        return;
    }
    let inverse_a0 = 1.0 / a0;
    let b0 = b0 * inverse_a0;
    let b1 = b1 * inverse_a0;
    let b2 = b2 * inverse_a0;
    let a1 = a1 * inverse_a0;
    let a2 = a2 * inverse_a0;
    let ch = usize::from(sound.channels).max(1);
    let mut z1 = vec![0.0_f64; ch];
    let mut z2 = vec![0.0_f64; ch];
    for frame in sound.samples.chunks_exact_mut(ch) {
        for (c, sample) in frame.iter_mut().enumerate() {
            let x = f64::from(*sample);
            let y = b0 * x + z1[c];
            z1[c] = b1 * x - a1 * y + z2[c];
            z2[c] = b2 * x - a2 * y;
            #[expect(
                clippy::cast_possible_truncation,
                reason = "audio sample conversion back to f32"
            )]
            {
                *sample = y as f32;
            }
        }
    }
}

/// A stored CRI cutoff field to the game's normalized `f32` (`value * 1e-4f`, `0x1395cd3`).
fn cri_cutoff(raw: i32) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "the game converts the 16-bit field with cvtdq2ps"
    )]
    let v = raw as f32;
    v * CUTOFF_SCALE
}

/// CRI normalized cutoff to Hz, as `chusanApp.exe` `0x13814eb` computes it in `f32`.
///
/// `x <= 2^-16` is 24 Hz, `x >= 0.9999847` is 24 kHz, otherwise `2^((x * 2.1735804 + 1) * 4.5849624)`
/// (`= 24 * 1000^x`) through the CRT's double `pow`, rounded to `f32` and clamped to 24..24000 Hz.
/// Both `Op 31` and `Op 32` cutoffs go through it.
fn cri_cutoff_hz(x: f32) -> f32 {
    if x <= cutoff_curve::LOWEST_POSITION {
        return cutoff_curve::LOWEST_FREQUENCY;
    }
    if x >= cutoff_curve::HIGHEST_POSITION {
        return cutoff_curve::HIGHEST_FREQUENCY;
    }
    let y = (x * cutoff_curve::EXPONENT_RANGE + 1.0) * cutoff_curve::LOWEST_FREQUENCY_EXPONENT;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the game stores pow's result as f32"
    )]
    let hz = 2.0_f64.powf(f64::from(y)) as f32;
    if hz > cutoff_curve::LOWEST_FREQUENCY {
        if hz < cutoff_curve::HIGHEST_FREQUENCY { hz } else { cutoff_curve::HIGHEST_FREQUENCY }
    } else {
        cutoff_curve::LOWEST_FREQUENCY
    }
}

/// Applies CRI `Op 31` biquad filter the way the game's biquad DSP does.
///
/// `0x138364e` reads the voice's filter block: type 0 disables the DSP, and `0x138a59b` maps CRI
/// types 1..=6 (low-pass, high-pass, notch, low shelf, high shelf, peaking) to DSP designs 0..=5;
/// any other type selects design 0. The cutoff goes through [`cri_cutoff_hz`]; Q and gain are the
/// raw `x100` fields times `0.01f32`. The update (`0x13c641e`) clamps Q to `0..=10`, designs one
/// section with [`biquad_design`] and filters through the same block form as the bandpass.
fn apply_biquad(sound: &mut DecodedSound, specification: BiquadSpecification) {
    let dsp = match specification.filter_type {
        0 => return,
        t @ 1..=LAST_FILTER_TYPE => t - 1,
        _ => filter_design::LOW_PASS,
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "the game converts the voice rate to f32"
    )]
    let fs = sound.sample_rate.max(MINIMUM_SAMPLE_RATE) as f32;
    let q = f32::from(specification.q_x100) * FILTER_FIELD_SCALE;
    let q = if q >= HIGHEST_Q { HIGHEST_Q } else { q.max(0.0) };
    let (denominator, number) = biquad_design(
        dsp,
        fs,
        cri_cutoff_hz(cri_cutoff(i32::from(specification.cutoff_x10000))),
        q,
        f32::from(specification.gain_x100) * FILTER_FIELD_SCALE,
    );
    run_block_biquad(sound, &block_biquad(denominator, number));
}

/// One `Op 31` section as the game's `f32` RBJ designs return it: `(den, num)`.
///
/// `dsp` picks the routine: 0 low-pass `0x13d31d1`, 1 high-pass `0x13d2ea5`, 2 notch `0x13d34f9`,
/// 3 low shelf `0x13d3312`, 4 high shelf `0x13d2ff1`, 5 peaking `0x13d3628`. All clamp the
/// frequency to `10..=fs/2 - 100`, floor Q at `0.001`, take `sin`/`cos` of `f32` `2 pi f / fs` in
/// `f64` and round them to `f32`. The shelves and the peak floor the gain at `2^-16` and use
/// `A = sqrt(gain)`; the shelves form `2 sqrt(A) alpha` in x87 double precision. Every operation
/// below keeps the game's order, so the results match its routines to the bit
/// (`the_biquad_designs_match_the_game_routines`).
#[expect(clippy::many_single_char_names, reason = "the RBJ cookbook's names")]
fn biquad_design(dsp: u8, fs: f32, frequency: f32, q: f32, gain: f32) -> ([f32; 3], [f32; 3]) {
    let frequency = frequency.clamp(LOWEST_FILTER_FREQUENCY, fs * 0.5 - NYQUIST_MARGIN);
    let q = if q > LOWEST_Q { q } else { LOWEST_Q };
    let w = f64::from(frequency * std::f32::consts::TAU / fs);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the game stores sin and cos as f32"
    )]
    let (s, c) = (w.sin() as f32, w.cos() as f32);
    let alpha = s / (q + q);
    let one_minus = 1.0 - alpha;
    let one_plus = alpha + 1.0;
    let gain = gain.max(LOWEST_FILTER_GAIN);
    #[expect(clippy::cast_possible_truncation, reason = "the game stores A as f32")]
    let a = f64::from(gain).sqrt() as f32;
    // The shelves keep `2 sqrt(A)` on the x87 stack and multiply by the stored alpha.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the game stores the product as f32"
    )]
    let beta = (f64::from(a).sqrt() * 2.0 * f64::from(alpha)) as f32;
    let (ap, am) = (a + 1.0, a - 1.0);
    match dsp {
        filter_design::HIGH_PASS => {
            #[expect(clippy::manual_midpoint, reason = "the game adds and halves in f32")]
            let h = (c + 1.0) * 0.5;
            ([one_plus, c * -2.0, one_minus], [h, -1.0 - c, h])
        }
        filter_design::NOTCH => ([one_plus, c * -2.0, one_minus], [1.0, c * -2.0, 1.0]),
        filter_design::LOW_SHELF => {
            let n = ap - am * c;
            let d = am * c + ap;
            (
                [d + beta, (ap * c + am) * -2.0, d - beta],
                [(n + beta) * a, (am - ap * c) * (a + a), (n - beta) * a],
            )
        }
        filter_design::HIGH_SHELF => {
            let n = am * c + ap;
            let d = ap - am * c;
            (
                [d + beta, (am - ap * c) + (am - ap * c), d - beta],
                [(n + beta) * a, (ap * c + am) * a * -2.0, (n - beta) * a],
            )
        }
        filter_design::PEAKING => {
            let (an, ad) = (alpha * a, alpha / a);
            (
                [ad + 1.0, c * -2.0, 1.0 - ad],
                [an + 1.0, c * -2.0, 1.0 - an],
            )
        }
        _ => {
            let h = 1.0 - c;
            ([one_plus, c * -2.0, one_minus], [h * 0.5, h, h * 0.5])
        }
    }
}

/// Applies CRI `Op 32` bandpass between two normalized cutoffs (see [`cri_cutoff_hz`]).
///
/// The bandpass DSP (vtable at `0x1a0a974`; update `0x13c6640`, process `0x13c61b9`) designs one
/// section with [`bandpass_design`], expands it into the 4-sample block matrix of [`block_biquad`]
/// and filters every channel once with [`run_block_biquad`]. An empty band designs a zero numerator,
/// so the voice goes silent.
fn apply_bandpass(sound: &mut DecodedSound, specification: BandpassSpecification) {
    #[expect(
        clippy::cast_precision_loss,
        reason = "the game converts the voice rate to f32"
    )]
    let fs = sound.sample_rate.max(MINIMUM_SAMPLE_RATE) as f32;
    let low = cri_cutoff_hz(cri_cutoff(i32::from(specification.cutoff_low_x10000)));
    let high = cri_cutoff_hz(cri_cutoff(i32::from(specification.cutoff_high_x10000)));
    // `0x138378a` enables the DSP only when an edge differs from the open band (24 Hz, 24 kHz).
    // The game compares the mapped edges exactly.
    if low == cutoff_curve::LOWEST_FREQUENCY && high == cutoff_curve::HIGHEST_FREQUENCY {
        return;
    }
    let (denominator, number) = bandpass_design(fs, low, high);
    run_block_biquad(sound, &block_biquad(denominator, number));
}

/// The `Op 32` section as `0x13d648b` returns it: `(denominator, number)` in `f32`.
///
/// The edges are clamped in `f32` to `10 Hz..fs/2 - 100`; when `low > high - 1` the result is
/// `denominator = [1, 0, 0]`, `number = [0, 0, 0]`. Otherwise `0x13d65bc` designs in `f64` with both edges
/// prewarped by `0x44e5f8` (`tan(pi f / fs)`): the bilinear transform of the first-order Butterworth
/// band-pass `B s / (s^2 + B s + W^2)`, normalized and rounded to `f32`. Running the game's routine
/// under wine gives these values to the last `f32` bit (`the_bandpass_matches_the_game_routine`).
fn bandpass_design(fs: f32, low: f32, high: f32) -> ([f32; 3], [f32; 3]) {
    let high = (fs * 0.5 - NYQUIST_MARGIN).min(high);
    let low = low.max(LOWEST_FILTER_FREQUENCY);
    if low > high - NARROWEST_BAND {
        return ([1.0, 0.0, 0.0], [0.0; 3]);
    }
    let (fs, low, high) = (f64::from(fs), f64::from(low), f64::from(high));
    let w1 = (std::f64::consts::PI * low / fs).tan();
    let w2 = (std::f64::consts::PI * high / fs).tan();
    let bw = w2 - w1;
    let w0_squared = w1 * w2;
    let a0 = 1.0 + bw + w0_squared;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the game stores the coefficients as f32"
    )]
    let f = |x: f64| (x / a0) as f32;
    (
        [1.0, f(2.0 * (w0_squared - 1.0)), f(1.0 - bw + w0_squared)],
        [f(bw), 0.0, f(-bw)],
    )
}

/// The block form `0x13d2b77` builds from one biquad: row `k` holds each of four outputs' weight on
/// input `3 - k` of the block (rows 0..4), then on `x[n-2]`, `x[n-1]`, `y[n-2]`, `y[n-1]` (rows 4..8).
/// Every product and sum is in `f32` in the game's order, so the outputs match it bit for bit.
fn block_biquad(denominator: [f32; 3], number: [f32; 3]) -> [[f32; BLOCK_SAMPLES]; BLOCK_ROWS] {
    let inverse = 1.0 / denominator[0];
    let (a1, a2) = (denominator[1] * inverse, denominator[2] * inverse);
    let (b0, b1, b2) = (number[0] * inverse, number[1] * inverse, number[2] * inverse);
    let h1 = b1 - a1 * b0;
    let h2 = (-(h1 * a1) - a2 * b0) + b2;
    let h3 = -(h2 * a1) - h1 * a2;
    let a11 = a1 * a1;
    let a21 = a2 * a1;
    let p = a11 * b2 - a2 * b2;
    let q = b2 - a1 * b1;
    let r = -(q * a1) - a2 * b1;
    let d2 = (a2 - a11) * a2;
    let c1 = a11 - a2;
    let c2 = (a2 - c1) * a1;
    [
        [0.0, 0.0, 0.0, b0],
        [0.0, 0.0, b0, h1],
        [0.0, b0, h1, h2],
        [b0, h1, h2, h3],
        [b2, -(a1 * b2), p, a21 * b2 - p * a1],
        [b1, q, r, -(r * a1) - q * a2],
        [-a2, a21, d2, -(d2 * a1) - a21 * a2],
        [-a1, c1, c2, -(c2 * a1) - c1 * a2],
    ]
}

/// Runs [`block_biquad`] over every channel the way `0x13d28a1` does, four samples at a time.
///
/// Each output is `x1*R2 + x0*R3 + x2*R1 + x3*R0 + xm2*R4 + xm1*R5 + ym2*R6 + ym1*R7`, summed left
/// to right. The game handles whole 8-frame groups per call. The tail here is padded with zeros,
/// which leaves every sample inside the sound as it is. Not modelled: the `|y| < 1e-24` state flush
/// after each mixer call (`0x13c61b9`), which only touches signals below that level.
fn run_block_biquad(sound: &mut DecodedSound, m: &[[f32; BLOCK_SAMPLES]; BLOCK_ROWS]) {
    let ch = usize::from(sound.channels).max(1);
    let frames = sound.samples.len() / ch;
    for c in 0..ch {
        let [mut xm2, mut xm1, mut ym2, mut ym1] = [0.0_f32; 4];
        for start in (0..frames).step_by(BLOCK_SAMPLES) {
            let mut x = [0.0_f32; BLOCK_SAMPLES];
            for (k, v) in x.iter_mut().enumerate() {
                if start + k < frames {
                    *v = sound.samples[(start + k) * ch + c];
                }
            }
            let mut y = [0.0_f32; BLOCK_SAMPLES];
            for (j, out) in y.iter_mut().enumerate() {
                *out = x[1] * m[2][j]
                    + x[0] * m[3][j]
                    + x[2] * m[1][j]
                    + x[3] * m[0][j]
                    + xm2 * m[4][j]
                    + xm1 * m[5][j]
                    + ym2 * m[6][j]
                    + ym1 * m[7][j];
            }
            for (k, v) in y.iter().enumerate() {
                if start + k < frames {
                    sound.samples[(start + k) * ch + c] = *v;
                }
            }
            [xm2, xm1, ym2, ym1] = [x[2], x[3], y[2], y[3]];
        }
    }
}

/// The longest EG release of `se`'s layers in ms; `0` when no layer has an EG.
fn release_ms(sound: &DecodedSound) -> u16 {
    sound.layers
        .iter()
        .filter_map(|l| l.envelope.map(|envelope| envelope.release_ms))
        .max()
        .unwrap_or(0)
}

/// The layers of `se` as a mixer plays them: stereo at `destination_rate` with their EGs.
pub(crate) fn sound_layers(sound: &DecodedSound, destination_rate: u32) -> Vec<SoundLayer> {
    let stereo = |samples: &[f32]| {
        lumina_audio::resample_to_stereo(samples, sound.channels, sound.sample_rate, destination_rate)
    };
    if sound.layers.is_empty() {
        return vec![SoundLayer {
            stereo: stereo(&sound.samples),
            envelope: Envelope::without_envelope(destination_rate),
        }];
    }
    sound.layers
        .iter()
        .map(|l| SoundLayer {
            stereo: stereo(&l.samples),
            envelope: Envelope::new(l.envelope, destination_rate),
        })
        .collect()
}

/// Applies a CRI EG before any stop: `Op 36` attack, `Op 37` hold, `Op 38` decay, `Op 39` sustain.
fn apply_envelope(sound: &mut DecodedSound, parameters: EnvelopeParameters) {
    let envelope = Envelope::new(Some(parameters), sound.sample_rate.max(1));
    if envelope.is_flat() {
        return;
    }
    let ch = usize::from(sound.channels).max(1);
    for (i, frame) in sound.samples.chunks_mut(ch).enumerate() {
        let gain = envelope.level(u32::try_from(i).unwrap_or(u32::MAX));
        for s in frame {
            *s *= gain;
        }
    }
}

fn pitch_shift(source: DecodedSound, cents: i32) -> DecodedSound {
    let ch = usize::from(source.channels).max(1);
    let source_frames = source.samples.len() / ch;
    if source_frames < 2 {
        return source;
    }
    let ratio = 2.0_f64.powf(f64::from(cents) / CENTS_PER_OCTAVE);
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "short SE buffer"
    )]
    let destination_frames = ((source_frames as f64) / ratio).round().max(1.0) as usize;
    let out = lumina_audio::resample_interleaved(&source.samples, ch, ratio, destination_frames);
    DecodedSound {
        samples: out,
        channels: source.channels,
        sample_rate: source.sample_rate,
        layers: source.layers,
    }
}

fn mix_layers(mut layers: Vec<DecodedSound>) -> Option<DecodedSound> {
    if layers.is_empty() {
        return None;
    }
    if layers.len() == 1 {
        return layers.pop();
    }
    let sample_rate = layers[0].sample_rate;
    let channels = layers[0].channels;
    layers.retain(|l| l.sample_rate == sample_rate && l.channels == channels);
    let max_length = layers.iter().map(|l| l.samples.len()).max().unwrap_or(0);
    let mut mixed = vec![0.0_f32; max_length];
    for layer in &layers {
        for (destination, &source) in mixed.iter_mut().zip(&layer.samples) {
            *destination += source;
        }
    }
    // Each layer is its own CRI voice with its own EG, so a stop needs them apart.
    let mut envelope_layers: Vec<EnvelopeLayer> = if layers.iter().any(|l| !l.layers.is_empty()) {
        layers
            .into_iter()
            .flat_map(|l| {
                if l.layers.is_empty() {
                    vec![EnvelopeLayer {
                        samples: l.samples,
                        envelope: None,
                    }]
                } else {
                    l.layers
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    // Preserve authentic floating-point headroom (CRI AtomEx mixes in float before the master
    // `Phone_1pass` 0.50 bus / app `MAX_PLAYBACK_GAIN = 0.35`); only guard pathological spikes.
    let peak = mixed.iter().fold(0.0_f32, |accumulated, &s| accumulated.max(s.abs()));
    if peak > HIGHEST_MIXED_PEAK {
        let inverse = HIGHEST_MIXED_PEAK / peak;
        for s in mixed
            .iter_mut()
            .chain(envelope_layers.iter_mut().flat_map(|l| l.samples.iter_mut()))
        {
            *s *= inverse;
        }
    }
    Some(DecodedSound {
        samples: mixed,
        channels,
        sample_rate,
        layers: envelope_layers,
    })
}

fn parse_afs2(awb: &[u8]) -> Option<Vec<(usize, usize)>> {
    if awb.len() < afs2::HEADER_SIZE || &awb[..4] != b"AFS2" {
        return None;
    }
    let offset_size = usize::from(awb[afs2::OFFSET_WIDTH]);
    let id_size = usize::from(awb[afs2::ID_WIDTH]);
    let count = u32::from_le_bytes([awb[8], awb[9], awb[10], awb[11]]) as usize;
    let align = usize::from(u16::from_le_bytes([awb[12], awb[13]]));
    if align == 0 || (offset_size != 2 && offset_size != 4) {
        return None;
    }
    let offset_position = afs2::HEADER_SIZE.checked_add(count.checked_mul(id_size)?)?;
    let need = offset_position.checked_add((count + 1).checked_mul(offset_size)?)?;
    if awb.len() < need {
        return None;
    }
    let read_offset = |i: usize| -> usize {
        let p = offset_position + i * offset_size;
        if offset_size == 2 {
            usize::from(u16::from_le_bytes([awb[p], awb[p + 1]]))
        } else {
            u32::from_le_bytes([awb[p], awb[p + 1], awb[p + 2], awb[p + 3]]) as usize
        }
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o0 = read_offset(i);
        let o1 = read_offset(i + 1);
        let o0a = o0.div_ceil(align) * align;
        let length = o1.saturating_sub(o0a);
        if o0a + length <= awb.len() {
            out.push((o0a, length));
        } else {
            out.push((0, 0));
        }
    }
    Some(out)
}

type Afs2Index = (u16, HashMap<u32, (usize, usize)>);

fn parse_afs2_indexed(awb: &[u8]) -> Option<Afs2Index> {
    if awb.len() < afs2::HEADER_SIZE || &awb[..4] != b"AFS2" {
        return None;
    }
    let offset_size = usize::from(awb[afs2::OFFSET_WIDTH]);
    let id_size = usize::from(awb[afs2::ID_WIDTH]);
    let count = u32::from_le_bytes([awb[8], awb[9], awb[10], awb[11]]) as usize;
    let align = usize::from(u16::from_le_bytes([awb[12], awb[13]]));
    let subkey = u16::from_le_bytes([awb[14], awb[15]]);
    if align == 0 || (offset_size != 2 && offset_size != 4) || (id_size != 2 && id_size != 4) {
        return None;
    }
    let offset_position = afs2::HEADER_SIZE.checked_add(count.checked_mul(id_size)?)?;
    let need = offset_position.checked_add((count + 1).checked_mul(offset_size)?)?;
    if awb.len() < need {
        return None;
    }
    let read_id = |i: usize| -> u32 {
        let p = afs2::HEADER_SIZE + i * id_size;
        if id_size == 2 {
            u32::from(u16::from_le_bytes([awb[p], awb[p + 1]]))
        } else {
            u32::from_le_bytes([awb[p], awb[p + 1], awb[p + 2], awb[p + 3]])
        }
    };
    let read_offset = |i: usize| -> usize {
        let p = offset_position + i * offset_size;
        if offset_size == 2 {
            usize::from(u16::from_le_bytes([awb[p], awb[p + 1]]))
        } else {
            u32::from_le_bytes([awb[p], awb[p + 1], awb[p + 2], awb[p + 3]]) as usize
        }
    };
    let mut map = HashMap::with_capacity(count);
    for i in 0..count {
        let id = read_id(i);
        let o0 = read_offset(i).div_ceil(align) * align;
        let o1 = read_offset(i + 1);
        let length = o1.saturating_sub(o0);
        if o0 + length <= awb.len() {
            map.insert(id, (o0, length));
        }
    }
    Some((subkey, map))
}

/// Decodes encrypted CHUNITHM CRI HCA with the native decoder, trimming the `fmt\0` encoder
/// delay/padding and returning trimmed `(loop_start_frame, loop_end_frame)` when present.
fn decode_hca(hca: &[u8], subkey: u16) -> Option<(DecodedSound, Option<(usize, usize)>)> {
    let hca_pcm = crate::hca::HcaStream::new(hca.to_vec(), crate::hca::CHUNITHM_KEY, subkey)
        .ok()?
        .decode_all();
    if hca_pcm.samples.is_empty() {
        return None;
    }
    let channels = u16::try_from(hca_pcm.channels).ok()?;
    Some((
        DecodedSound {
            samples: hca_pcm.samples,
            channels,
            sample_rate: hca_pcm.sample_rate,
            layers: Vec::new(),
        },
        hca_pcm.looping,
    ))
}

fn decode_adx(bytes: &[u8]) -> Option<DecodedSound> {
    if bytes.len() < adx::MINIMUM_HEADER_SIZE || bytes[0] != adx::SIGNATURE || bytes[1] != 0x00 {
        return None;
    }
    let data_offset = usize::from(read_be_u16(bytes, adx::DATA_OFFSET)) + adx::DATA_OFFSET_ORIGIN;
    if data_offset > bytes.len() {
        return None;
    }
    let encoding = bytes[adx::ENCODING];
    let block_size = usize::from(bytes[adx::BLOCK_SIZE]);
    let bps = bytes[adx::BITS_PER_SAMPLE];
    let ch = usize::from(bytes[adx::CHANNELS]);
    let sr = read_be_u32(bytes, adx::SAMPLE_RATE);
    let total_samples = read_be_u32(bytes, adx::TOTAL_SAMPLES) as usize;
    let cutoff = u32::from(read_be_u16(bytes, adx::HIGH_PASS_CUTOFF));
    let flags = bytes[adx::FLAGS];

    if encoding != adx::STANDARD_ENCODING || block_size != adx::SUPPORTED_BLOCK_SIZE || bps != adx::SUPPORTED_BITS_PER_SAMPLE || ch == 0 || ch > adx::MAXIMUM_CHANNELS || sr == 0 || total_samples == 0 {
        return None;
    }

    let cos_w = (std::f64::consts::TAU * f64::from(cutoff) / f64::from(sr)).cos();
    let alpha = std::f64::consts::SQRT_2 - cos_w;
    let beta = std::f64::consts::SQRT_2 - 1.0;
    let pole = (alpha - ((alpha + beta) * (alpha - beta)).max(0.0).sqrt()) / beta;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "ADX IIR coefficients fit in i32"
    )]
    let coefficient1 = (pole * adx::FIRST_COEFFICIENT_SCALE).floor() as i32;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "ADX IIR coefficients fit in i32"
    )]
    let coefficient2 = (pole * pole * adx::SECOND_COEFFICIENT_SCALE).floor() as i32;

    let mut history = [[0_i32; 2]; adx::MAXIMUM_CHANNELS];
    let mut xor = ADX_KEY_START;
    let mut position = data_offset;
    let mut out = Vec::with_capacity(total_samples * ch);
    let mut channel_buffer = [[0_f32; adx::SAMPLES_PER_BLOCK]; adx::MAXIMUM_CHANNELS];

    while out.len() < total_samples * ch && position + block_size * ch <= bytes.len() {
        for c_i in 0..ch {
            let raw_scale = read_be_u16(bytes, position);
            let scale = if flags == adx::ENCRYPTED_FLAGS {
                let decimal_scale = if raw_scale != 0 {
                    i32::from((raw_scale ^ xor) & adx::SCALE_MASK) + 1
                } else {
                    0
                };
                xor = xor.wrapping_mul(ADX_KEY_MULTIPLIER).wrapping_add(ADX_KEY_ADD) & adx::SCALE_MASK;
                decimal_scale
            } else if raw_scale != 0 {
                i32::from(raw_scale & adx::SCALE_MASK) + 1
            } else {
                0
            };

            let mut s1 = history[c_i][0];
            let mut s2 = history[c_i][1];
            for j in 0..adx::DATA_BYTES_PER_BLOCK {
                let byte = bytes[position + adx::SCALE_SIZE + j];
                for k in 0..2 {
                    let mut nibble = i32::from(if k == 0 { byte >> 4 } else { byte & 0x0f });
                    if nibble >= 8 {
                        nibble -= 16;
                    }
                    let prediction = (coefficient1 * s1 + coefficient2 * s2) >> adx::PREDICTION_FRACTION_BITS;
                    let pcm = (nibble * scale + prediction).clamp(adx::LOWEST_SAMPLE, adx::HIGHEST_SAMPLE);
                    s2 = s1;
                    s1 = pcm;
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "16-bit PCM sample fits exactly in f32"
                    )]
                    let sample = pcm as f32 / adx::FULL_SCALE;
                    channel_buffer[c_i][j * 2 + k] = sample;
                }
            }
            history[c_i] = [s1, s2];
            position += block_size;
        }
        for k in 0..adx::SAMPLES_PER_BLOCK {
            for buffer in channel_buffer.iter().take(ch) {
                out.push(buffer[k]);
            }
        }
    }
    out.truncate(total_samples * ch);
    #[expect(clippy::cast_possible_truncation, reason = "ch is 1 or 2")]
    Some(DecodedSound {
        samples: out,
        channels: ch as u16,
        sample_rate: sr,
        layers: Vec::new(),
    })
}

#[derive(Clone)]
pub(crate) enum UtfValue<'a> {
    U32(u32),
    F32(f32),
    Text(&'a str),
    Bytes(&'a [u8]),
    Other,
}

impl<'a> UtfValue<'a> {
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
            Self::Text(s) => Some(s),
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

pub(crate) fn parse_utf<'a>(
    buffer: &'a [u8],
    offset: usize,
) -> Option<Vec<HashMap<&'a str, UtfValue<'a>>>> {
    if buffer.get(offset..offset + 4) != Some(b"@UTF") || buffer.len() < offset + utf_table::PREFIX_SIZE {
        return None;
    }
    let table_size = read_be_u32(buffer, offset + utf_table::TABLE_SIZE) as usize;
    let t = buffer.get(offset + utf_table::PREFIX_SIZE..offset + utf_table::PREFIX_SIZE + table_size)?;
    if t.len() < utf_table::HEADER_SIZE {
        return None;
    }
    let rows_offset = usize::from(read_be_u16(t, utf_table::ROWS_OFFSET));
    let strings_offset = read_be_u32(t, utf_table::STRINGS_OFFSET) as usize;
    let data_offset = read_be_u32(t, utf_table::DATA_OFFSET) as usize;
    let column_count = usize::from(read_be_u16(t, utf_table::COLUMN_COUNT));
    let row_length = usize::from(read_be_u16(t, utf_table::ROW_LENGTH));
    let row_count = read_be_u32(t, utf_table::ROW_COUNT) as usize;

    let get_text = |string_offset: usize| -> Option<&'a str> {
        let start = strings_offset.checked_add(string_offset)?;
        let rest = t.get(start..)?;
        let end = rest.iter().position(|&b| b == 0)?;
        std::str::from_utf8(&rest[..end]).ok()
    };

    let read_value = |value_type: u8, position: usize| -> Option<(UtfValue<'a>, usize)> {
        match value_type {
            utf_table::TYPE_U8 | utf_table::TYPE_I8 => Some((UtfValue::U32(u32::from(*t.get(position)?)), position + 1)),
            utf_table::TYPE_U16 | utf_table::TYPE_I16 => Some((UtfValue::U32(u32::from(read_be_u16(t, position))), position + 2)),
            utf_table::TYPE_U32 | utf_table::TYPE_I32 => Some((UtfValue::U32(read_be_u32(t, position)), position + 4)),
            utf_table::TYPE_U64 | utf_table::TYPE_I64 | utf_table::TYPE_F64 => (position + 8 <= t.len()).then_some((UtfValue::Other, position + 8)),
            utf_table::TYPE_F32 => (position + 4 <= t.len())
                .then_some((UtfValue::F32(f32::from_bits(read_be_u32(t, position))), position + 4)),
            utf_table::TYPE_STRING => {
                let string_offset = read_be_u32(t, position) as usize;
                Some((UtfValue::Text(get_text(string_offset)?), position + 4))
            }
            utf_table::TYPE_DATA => {
                let doff = read_be_u32(t, position) as usize;
                let data_length = read_be_u32(t, position + 4) as usize;
                let start = data_offset.checked_add(doff)?;
                Some((
                    UtfValue::Bytes(t.get(start..start.checked_add(data_length)?)?),
                    position + 8,
                ))
            }
            _ => None,
        }
    };

    let mut position = utf_table::HEADER_SIZE;
    let mut columns = Vec::with_capacity(column_count);
    for _ in 0..column_count {
        let flags = *t.get(position)?;
        let name_offset = read_be_u32(t, position + 1) as usize;
        position += utf_table::COLUMN_RECORD_SIZE;
        let storage = flags >> 4;
        let value_type = flags & 0x0f;
        let constant_value = if storage == utf_table::STORAGE_CONSTANT {
            let (v, next) = read_value(value_type, position)?;
            position = next;
            Some(v)
        } else {
            None
        };
        columns.push((get_text(name_offset)?, storage, value_type, constant_value));
    }

    let mut rows = Vec::with_capacity(row_count);
    for r in 0..row_count {
        let mut row_position = rows_offset.checked_add(r.checked_mul(row_length)?)?;
        let mut row = HashMap::with_capacity(column_count);
        for &(name, storage, value_type, ref constant_value) in &columns {
            if storage == utf_table::STORAGE_PER_ROW {
                let (v, next) = read_value(value_type, row_position)?;
                row_position = next;
                row.insert(name, v);
            } else if storage == utf_table::STORAGE_CONSTANT
                && let Some(utf_value) = constant_value
            {
                row.insert(name, utf_value.clone());
            }
        }
        rows.push(row);
    }
    Some(rows)
}

#[inline]
pub(crate) fn read_be_u16(b: &[u8], offset: usize) -> u16 {
    if offset + 2 <= b.len() {
        u16::from_be_bytes([b[offset], b[offset + 1]])
    } else {
        0
    }
}

#[inline]
pub(crate) fn read_be_u32(b: &[u8], offset: usize) -> u32 {
    if offset + 4 <= b.len() {
        u32::from_be_bytes([b[offset], b[offset + 1], b[offset + 2], b[offset + 3]])
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{
        BandpassSpecification, BiquadSpecification, DecodedSound, EnvelopeParameters, UtfValue, apply_bandpass, apply_biquad,
        apply_envelope, cri_cutoff_hz, parse_command_parameters,
    };

    #[test]
    fn adsr_attacks_holds_then_decays_to_sustain() {
        let shape = |parameters| {
            let mut sound = DecodedSound {
                samples: vec![1.0_f32; 44_100],
                channels: 1,
                sample_rate: 44_100,
                layers: Vec::new(),
            };
            apply_envelope(&mut sound, parameters);
            sound.samples
        };
        let at = |ms: usize| ms * 441 / 10;

        // The hold/slide step cue: no attack, so it starts at full level.
        let step = shape(EnvelopeParameters {
            hold_ms: 20,
            decay_ms: 100,
            sustain: 0.40,
            release_ms: 500,
            ..EnvelopeParameters::default()
        });
        assert!(
            step[..at(20)].iter().all(|&s| s > 0.9999),
            "hold keeps full level from the first sample"
        );
        assert!(
            (step[at(70)] - 0.70).abs() < 0.01,
            "half of the decay sits halfway to 0.40"
        );
        assert!(
            (step[at(121)] - 0.40).abs() < 1e-4 && (step[at(900)] - 0.40).abs() < 1e-4,
            "sustain holds 0.40"
        );

        let attack = shape(EnvelopeParameters {
            attack_ms: 20,
            sustain: 1.0,
            ..EnvelopeParameters::default()
        });
        assert!(attack[0].abs() < 1e-6, "attack starts silent");
        assert!(
            (attack[at(10)] - 0.5).abs() < 0.01 && attack[at(20)] > 0.9999,
            "attack ramps to full level"
        );
    }

    #[test]
    fn opcode_37_is_a_hold_time_and_opcode_36_an_attack_time() {
        // `Op 37 [0, 20]`, `Op 38 [100, curve 100]`, `Op 39 4000`, as on the hold/slide step cue.
        let command = [
            0, 37, 4, 0, 9, 0, 20, 0, 38, 4, 0, 100, 0, 100, 0, 39, 2, 0x0f, 0xa0,
        ];
        let rows = [HashMap::from([("Command", UtfValue::Bytes(&command))])];
        let adsr = parse_command_parameters(&rows, 0, &[]).adsr;
        assert_eq!((adsr.attack_ms, adsr.hold_ms, adsr.decay_ms), (0, 20, 100));
        assert_eq!(adsr.sustain, Some(0.4));
        // `[100, curve 100]`: 100 ms, curve type 0 (linear) at strength `100 * 0.01`.
        assert_eq!(adsr.decay_curve, Some(super::EnvelopeCurve::LINEAR));

        let command = [0, 36, 4, 0, 15, 0, 100];
        let rows = [HashMap::from([("Command", UtfValue::Bytes(&command))])];
        assert_eq!(parse_command_parameters(&rows, 0, &[]).adsr.attack_ms, 15);
    }

    /// Golden values from running the game's own routines under wine (\`/tmp/bp/harness2.c\`: the exe
    /// mapped at its base with imports resolved, x87 control word 0x27f).
    #[test]
    fn the_bandpass_matches_the_game_routine() {
        // \`0x13814eb\` on \`field * 1e-4f\`.
        for (field, hz) in [
            (0, 0x41c0_0000),
            (1, 0x41c0_21f6),
            (2500, 0x4306_f63f),
            (3000, 0x433e_a384),
            (5000, 0x443d_bc90),
            (7777, 0x45a1_7eed),
            (9999, 0x46bb_5ed4),
            (10_000, 0x46bb_8000),
            (-5, 0x41c0_0000),
        ] {
            assert_eq!(
                super::cri_cutoff_hz(super::cri_cutoff(field)).to_bits(),
                hz,
                "{field}"
            );
        }
        // \`0x13d648b\` (fs, low, high) -> den [1, a1, a2], num [b0, 0, -b0].
        let game: [(f32, f32, [u32; 2], u32); 6] = [
            (135.0, 24000.0, [0x3b93_de8e, 0xbf78_3e67], 0x3f7c_1f34),
            (24.0, 24000.0, [0xbc21_afc9, 0xbf7b_e0ca], 0x3f7d_f065),
            (1000.0, 2000.0, [0xbfec_2467, 0x3f60_8188], 0x3d7b_f3c4),
            (100.0, 10000.0, [0xbf90_3f93, 0x3e0d_a2e9], 0x3edc_9746),
            (500.0, 600.0, [0xbffd_ae93, 0x3f7c_abb4], 0x3bd5_1314),
            (
                f32::from_bits(0x4306_f63f),
                24000.0,
                [0x3b93_b570, 0xbf78_3eb8],
                0x3f7c_1f5c,
            ),
        ];
        for (low, high, a, b0) in game {
            let (denominator, number) = super::bandpass_design(48000.0, low, high);
            // One ulp: wine's CRT \`tan\` and Rust's may round the last f64 bit differently.
            for (got, want) in [(number[0], b0), (denominator[1], a[0]), (denominator[2], a[1])] {
                assert!(
                    got.to_bits().abs_diff(want) <= 1,
                    "{low}..{high}: {got} vs {}",
                    f32::from_bits(want)
                );
            }
            assert_eq!((denominator[0], number[1], number[2]), (1.0, 0.0, -number[0]));
        }
        assert_eq!(
            super::bandpass_design(48000.0, 135.0, 135.5),
            ([1.0, 0.0, 0.0], [0.0; 3])
        );
    }

    /// `0x13d31d1`, `0x13d2ea5`, `0x13d34f9`, `0x13d3312`, `0x13d2ff1` and `0x13d3628` run by the game
    /// under wine: `(dsp, fs, f, q, gain)` -> `den` and `num` bits. A sweep of 10,464 cases over every
    /// design, the clamps and random parameters matched bit for bit; these keep the corner cases.
    #[test]
    #[expect(clippy::too_many_lines, reason = "golden bit tables from the game")]
    fn the_biquad_designs_match_the_game_routines() {
        let cases: [(u8, f32, f32, f32, f32, &str); 24] = [
            (
                0,
                48000.0,
                309.04,
                0.79,
                1.0,
                "3f8346be bfffca62 3f797285 39d67800 3a567800 39d67800",
            ),
            (
                0,
                48000.0,
                30000.0,
                0.0005,
                1.0,
                "40f16e52 3ffffa63 c0b16e52 3f7ffd32 3ffffd32 3f7ffd32",
            ),
            (
                0,
                44100.0,
                1000.0,
                10.0,
                1.0,
                "3f80e8a5 bffd67f4 3f7e2eb7 3ba60300 3c260300 3ba60300",
            ),
            (
                0,
                24000.0,
                5.0,
                0.707,
                1.0,
                "3f803cab bfffffc7 3f7f86a9 35e40000 36640000 35e40000",
            ),
            (
                1,
                48000.0,
                309.04,
                0.79,
                1.0,
                "3f8346be bfffca62 3f797285 3f7fe531 bfffe531 3f7fe531",
            ),
            (
                1,
                48000.0,
                30000.0,
                0.0005,
                1.0,
                "40f16e52 3ffffa63 c0b16e52 3833a000 b8b3a000 3833a000",
            ),
            (
                1,
                44100.0,
                1000.0,
                10.0,
                1.0,
                "3f80e8a5 bffd67f4 3f7e2eb7 3f7eb3fa bffeb3fa 3f7eb3fa",
            ),
            (
                1,
                24000.0,
                5.0,
                0.707,
                1.0,
                "3f803cab bfffffc7 3f7f86a9 3f7fffe4 bfffffe4 3f7fffe4",
            ),
            (
                2,
                48000.0,
                309.04,
                0.79,
                1.0,
                "3f8346be bfffca62 3f797285 3f800000 bfffca62 3f800000",
            ),
            (
                2,
                48000.0,
                30000.0,
                0.0005,
                1.0,
                "40f16e52 3ffffa63 c0b16e52 3f800000 3ffffa63 3f800000",
            ),
            (
                2,
                44100.0,
                1000.0,
                10.0,
                1.0,
                "3f80e8a5 bffd67f4 3f7e2eb7 3f800000 bffd67f4 3f800000",
            ),
            (
                2,
                24000.0,
                5.0,
                0.707,
                1.0,
                "3f803cab bfffffc7 3f7f86a9 3f800000 bfffffc7 3f800000",
            ),
            (
                3,
                48000.0,
                309.04,
                0.79,
                0.23,
                "3f7ebb33 bff53c98 3f6c9473 3f79d8ca bff565e1 3f712449",
            ),
            (
                3,
                48000.0,
                30000.0,
                0.0005,
                0.0,
                "40345a2e 407ffd2f 3f97460b 3b5373e9 387d2f00 bb4f68bb",
            ),
            (
                3,
                44100.0,
                1000.0,
                10.0,
                2.5,
                "404b26d1 c0c8b642 4048ddbf 404cc9d7 c0c7bd3d 40492cc4",
            ),
            (
                3,
                24000.0,
                5.0,
                0.707,
                10.0,
                "40ca98a4 c14a62a4 40ca2cc0 40cb0d88 c14a6263 40c9b85e",
            ),
            (
                4,
                48000.0,
                309.04,
                0.79,
                0.23,
                "40023dde c07fd856 3ffb685c 3ef45462 bf6b3907 3ee2eb61",
            ),
            (
                4,
                48000.0,
                30000.0,
                0.0005,
                0.0,
                "3f5373e9 3c7d2f00 bf4f68bb 3c345a2e 3c7ffd2f 3b97460b",
            ),
            (
                4,
                44100.0,
                1000.0,
                10.0,
                2.5,
                "40018503 c07ca700 3ffe77e3 40a09b00 c11ead3e 409ecc76",
            ),
            (
                4,
                24000.0,
                5.0,
                0.707,
                10.0,
                "40006c02 c07fff88 3fff2878 41a02a99 c21fffe9 419fd54e",
            ),
            (
                5,
                48000.0,
                309.04,
                0.79,
                0.23,
                "3f86d4e5 bfffca62 3f725636 3f81923f bfffca62 3f7cdb82",
            ),
            (
                5,
                48000.0,
                30000.0,
                0.0005,
                0.0,
                "44d18e52 3ffffa63 c4d14e52 3f8345b9 3ffffa63 3f79748d",
            ),
            (
                5,
                44100.0,
                1000.0,
                10.0,
                2.5,
                "3f809323 bffd67f4 3f7ed9ba 3f816fd7 bffd67f4 3f7d2051",
            ),
            (
                5,
                24000.0,
                5.0,
                0.707,
                10.0,
                "3f80132f bfffffc7 3f7fd9a1 3f80bfda bfffffc7 3f7e804b",
            ),
        ];
        for (dsp, fs, f, q, g, want) in cases {
            let (d, n) = super::biquad_design(dsp, fs, f, q, g);
            let got = [d, n]
                .concat()
                .iter()
                .map(|v| format!("{:08x}", v.to_bits()))
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(got, want, "dsp {dsp} fs {fs} f {f} q {q} g {g}");
        }
    }

    #[test]
    fn the_open_band_bypasses_the_bandpass() {
        let mut sound = DecodedSound {
            samples: vec![0.25, -0.5, 1.0, 0.125],
            channels: 1,
            sample_rate: 48_000,
            layers: Vec::new(),
        };
        let before = sound.samples.clone();
        super::apply_bandpass(
            &mut sound,
            super::BandpassSpecification {
                cutoff_low_x10000: 0,
                cutoff_high_x10000: 10_000,
            },
        );
        assert_eq!(sound.samples, before);
    }

    /// `0x13d2b77` and `0x13d28a1` run by the game for `se_air_cut_break`'s band (fields 2500..10000 at
    /// 48 kHz) on an impulse followed by LCG noise, in two 32-frame calls: matrix and output bits.
    #[test]
    #[expect(clippy::too_many_lines, reason = "golden bit tables from the game")]
    fn the_block_bandpass_matches_the_game_bit_for_bit() {
        const MATRIX: [u32; 32] = [
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x3f7c_1f5c,
            0x0000_0000,
            0x0000_0000,
            0x3f7c_1f5c,
            0xbb91_78b2,
            0x0000_0000,
            0x3f7c_1f5c,
            0xbb91_78b2,
            0xbcf4_3cc0,
            0x3f7c_1f5c,
            0xbb91_78b2,
            0xbcf4_3cc0,
            0xbb88_a930,
            0xbf7c_1f5c,
            0x3b91_78b2,
            0xbf74_7d76,
            0x3c0d_10f2,
            0x0000_0000,
            0xbf7c_1f5c,
            0x3b91_78b2,
            0xbf74_7d76,
            0x3f78_3eb8,
            0xbb8f_3bf5,
            0x3f70_badf,
            0xbc0a_e58c,
            0xbb93_b570,
            0x3f78_400d,
            0xbc0f_3c57,
            0x3f70_bd74,
        ];
        const OUT: [u32; 64] = [
            0x3f7c_1f5c,
            0xbf72_f896,
            0xbf7a_5216,
            0x3de8_e801,
            0x3e89_de45,
            0x3f54_ea33,
            0xbf45_8d88,
            0xbbbc_7c80,
            0x3de1_db90,
            0x3e43_e6f7,
            0x3f11_b478,
            0xbf69_a625,
            0x3ef4_b3f1,
            0x3f6f_c91f,
            0xbf5c_58eb,
            0x3ec6_914c,
            0xbd99_52b1,
            0xbe61_f18c,
            0x3f69_6711,
            0xbe4b_dc3c,
            0x3f5f_2797,
            0x3f75_d7f7,
            0x3e8b_0e1c,
            0xbe46_ed10,
            0xbd6f_009f,
            0xbee9_13c2,
            0xbe52_6285,
            0x3ea5_c923,
            0xbf3a_8379,
            0xbf56_8ac8,
            0x3f2b_c14e,
            0xbec0_f317,
            0xbf81_b485,
            0xbd81_8390,
            0xbed7_ef31,
            0x3e21_a8b4,
            0x3f69_4473,
            0xbf72_fcb6,
            0x3f07_42c0,
            0xbeb7_4142,
            0xbec7_5c65,
            0x3f70_bd0d,
            0x3d80_7742,
            0x3eb0_9404,
            0x3e8d_6b76,
            0x3e7c_bf42,
            0xbf35_add0,
            0x3f58_368a,
            0x3f00_8283,
            0xbde7_5870,
            0x3ecf_65ad,
            0xbeb7_6084,
            0x3ebc_cd62,
            0x3e07_5c94,
            0x3ee7_f663,
            0xbe0b_b918,
            0xbf27_75f7,
            0xbdcf_9bbb,
            0x3e91_4fcf,
            0x3cd9_e1d8,
            0x3f2b_b209,
            0xbe6d_b1b0,
            0x3f41_7527,
            0x3eec_a226,
        ];
        // The game's own design output for this band (\`denominator\`, \`number\` bits from \`0x13d648b\`).
        let denominator = [
            1.0,
            f32::from_bits(0x3b93_b570),
            f32::from_bits(0xbf78_3eb8),
        ];
        let number = [
            f32::from_bits(0x3f7c_1f5c),
            0.0,
            f32::from_bits(0xbf7c_1f5c),
        ];
        let m = super::block_biquad(denominator, number);
        let got: Vec<u32> = m.iter().flatten().map(|v| v.to_bits()).collect();
        assert_eq!(got, MATRIX);

        let mut samples = vec![1.0_f32];
        let mut s: u32 = 12345;
        while samples.len() < 64 {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            #[expect(clippy::cast_precision_loss, reason = "24-bit value, exact in f32")]
            samples.push((s >> 8) as f32 / 16_777_216.0 * 2.0 - 1.0);
        }
        let mut sound = DecodedSound {
            sample_rate: 48000,
            channels: 1,
            samples,
            layers: Vec::new(),
        };
        super::run_block_biquad(&mut sound, &m);
        let got: Vec<u32> = sound.samples.iter().map(|v| v.to_bits()).collect();
        assert_eq!(got, OUT);
    }

    #[test]
    fn cri_filter_cutoffs_follow_the_game_curve() {
        // 24 * 1000^x, as computed at chusanApp.exe 0x13814eb.
        assert!((cri_cutoff_hz(super::cri_cutoff(0)) - 24.0).abs() < 1e-6);
        assert!((cri_cutoff_hz(super::cri_cutoff(10_000)) - 24_000.0).abs() < 1e-3);
        assert!((cri_cutoff_hz(super::cri_cutoff(5000)) - 758.95).abs() < 0.1);
        assert!((cri_cutoff_hz(super::cri_cutoff(0x0e74)) - 309.3).abs() < 0.5);
    }

    #[test]
    fn cri_filters_use_the_game_type_numbering() {
        let sr = 48_000_u32;
        let sine_rms = |frequency_hz: f64, apply: fn(&mut DecodedSound)| -> f32 {
            let n = sr / 2;
            let samples: Vec<f32> = (0..n)
                .map(|i| {
                    (std::f64::consts::TAU * frequency_hz * f64::from(i) / f64::from(sr)).sin() as f32
                })
                .collect();
            let mut sound = DecodedSound {
                samples,
                channels: 1,
                sample_rate: sr,
                layers: Vec::new(),
            };
            apply(&mut sound);
            let half = (n / 2) as usize;
            let tail = &sound.samples[half..];
            (tail
                .iter()
                .map(|&x| f64::from(x) * f64::from(x))
                .sum::<f64>()
                / f64::from(n - n / 2))
            .sqrt() as f32
        };
        let unity = std::f32::consts::FRAC_1_SQRT_2;

        // `se_air_cut_break` track 538: Op 31 type 6 (peaking) at 0x0e74 = 309 Hz, Q 0.79, gain 0.23.
        let peak = |sound: &mut DecodedSound| {
            apply_biquad(
                sound,
                BiquadSpecification {
                    filter_type: 6,
                    cutoff_x10000: 0x0e74,
                    q_x100: 79,
                    gain_x100: 23,
                },
            );
        };
        let at_center = sine_rms(309.0, peak);
        assert!(
            (at_center / unity - 0.23).abs() < 0.02,
            "peaking gain 0.23 at its centre, got {at_center}"
        );
        assert!(
            (sine_rms(8000.0, peak) - unity).abs() < 0.03,
            "peaking cut leaves 8 kHz alone"
        );

        // Type 4 is a low shelf: 0x1194 = 537 Hz, gain 1.93 lifts the bass and leaves the treble.
        let shelf = |sound: &mut DecodedSound| {
            apply_biquad(
                sound,
                BiquadSpecification {
                    filter_type: 4,
                    cutoff_x10000: 0x1194,
                    q_x100: 239,
                    gain_x100: 193,
                },
            );
        };
        assert!(
            (sine_rms(60.0, shelf) / unity - 1.93).abs() < 0.08,
            "low shelf lifts 60 Hz by its gain"
        );
        assert!(
            (sine_rms(10_000.0, shelf) - unity).abs() < 0.03,
            "low shelf leaves 10 kHz alone"
        );

        // Type 2 is a high-pass: 0x157c = 1072 Hz.
        let high_pass = |sound: &mut DecodedSound| {
            apply_biquad(
                sound,
                BiquadSpecification {
                    filter_type: 2,
                    cutoff_x10000: 0x157c,
                    q_x100: 100,
                    gain_x100: 100,
                },
            );
        };
        assert!(sine_rms(100.0, high_pass) < 0.02);
        assert!((sine_rms(6000.0, high_pass) - unity).abs() < 0.03);

        // `se_air_cut_break` track 537: Op 32 bandpass low 0.25 (134.96 Hz), high 1.0 (24 kHz).
        let bp = |sound: &mut DecodedSound| {
            apply_bandpass(
                sound,
                BandpassSpecification {
                    cutoff_low_x10000: 2500,
                    cutoff_high_x10000: 10_000,
                },
            );
        };
        let low = sine_rms(30.0, bp) / unity;
        assert!(
            (0.18..0.25).contains(&low),
            "one first-order section: 30 Hz is about -13 dB under the 135 Hz edge, got {low}"
        );
        assert!(
            (sine_rms(135.0, bp) / unity - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.03,
            "one section gives -3 dB at the cutoff"
        );
        assert!(sine_rms(1000.0, bp) > unity * 0.95, "1 kHz passes");
        assert!(sine_rms(5000.0, bp) > unity * 0.95, "5 kHz passes");
    }

    #[test]
    fn balance_trims_shrink_the_spread_and_cap_the_loudest() {
        use super::LoudnessBalance;
        let decibels = |lufs: f32| 20.0 * LoudnessBalance::trim_for_loudness(lufs).log10();
        assert!(
            decibels(LoudnessBalance::TARGET_LUFS).abs() < 1e-4,
            "a cue at the target is left alone"
        );
        // A quiet cue is lifted and a loud one lowered, by 60 % of the distance: the order survives.
        assert!((decibels(-21.0) - 6.0).abs() < 1e-3);
        assert!((decibels(-16.0) - 3.0).abs() < 1e-3);
        assert!((decibels(-7.0) + 2.4).abs() < 1e-3);
        assert!(-16.0 + decibels(-16.0) < -7.0 + decibels(-7.0));
        // A result voice at +2 LUFS lands on the ceiling, 3 LU over the target.
        assert!((2.0 + decibels(2.0) - (LoudnessBalance::TARGET_LUFS + LoudnessBalance::CEILING_LU)).abs() < 1e-3);
        assert!(
            (decibels(-40.0) - LoudnessBalance::MAX_BOOST_DECIBELS).abs() < 1e-4,
            "the boost is bounded"
        );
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
        let stereo = DecodedSound {
            samples,
            channels: 2,
            sample_rate: sr,
            layers: Vec::new(),
        };
        let lufs = super::momentary_loudness_lufs(&stereo).expect("audible");
        assert!(lufs.abs() < 0.15, "got {lufs}");
        let mono = DecodedSound {
            samples: stereo.samples.iter().step_by(2).copied().collect(),
            channels: 1,
            sample_rate: sr,
            layers: Vec::new(),
        };
        let mono_lufs = super::momentary_loudness_lufs(&mono).expect("audible");
        assert!(
            (mono_lufs - lufs).abs() < 0.01,
            "a mono cue plays on both speakers"
        );
        let silent = DecodedSound {
            samples: vec![0.0; 4800],
            channels: 1,
            sample_rate: sr,
            layers: Vec::new(),
        };
        assert!(super::momentary_loudness_lufs(&silent).is_none());
    }

    #[test]
    fn chunithm_voice_limits_match_the_bank() {
        use super::{VoiceLimit, VoiceLimitScope};
        use crate::SoundEffect as K;

        let directory = std::path::Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        if !directory.join("App/data/sound/chu.acb").is_file() {
            return;
        }
        let bank = super::SoundBank::load(directory).expect("chu.acb loads");
        let cue = |kind| VoiceLimit {
            scope: VoiceLimitScope::Cue(kind),
            limit: 1,
        };
        let category = |id| VoiceLimit {
            scope: VoiceLimitScope::Category(id),
            limit: 1,
        };
        for kind in K::ALL {
            let limits: Vec<VoiceLimit> = bank.voice_limits(kind).collect();
            let release = bank.release_ms(kind, &crate::MixSettings::default());
            let expected_release = match kind {
                K::Tap | K::HoldStep | K::SlideStep | K::Air | K::AirDown | K::Attack => 500,
                K::ExTap | K::Miss => 100,
                _ => 0,
            };
            assert_eq!(release, expected_release, "{kind:?} release");
            let expected = match kind {
                K::Tap => vec![cue(kind), category(crate::CATEGORY_LIMIT_TAP)],
                K::HoldStep | K::SlideStep => vec![category(crate::CATEGORY_LIMIT_HOLDSLIDE_CRITICAL)],
                K::Guide
                | K::ExTap
                | K::Flick
                | K::Air
                | K::AirDown
                | K::AirHold
                | K::AirAction
                | K::AirCrush
                | K::Attack
                | K::Miss
                | K::Damage => vec![cue(kind)],
                _ if kind.is_system_voice() => vec![category(crate::CATEGORY_VOICE_SYSTEM)],
                _ => Vec::new(),
            };
            assert_eq!(limits, expected, "{kind:?}");
        }
        let variant_releases: Vec<u16> = bank
            .tap_variants
            .iter()
            .chain(&bank.attack_variants)
            .map(|sound| sound.as_ref().map_or(u16::MAX, super::release_ms))
            .collect();
        // Selector variants A..=F release over 500 ms, G..=J have no release; the same for Attack.
        let per_cue = [500, 500, 500, 500, 500, 500, 0, 0, 0, 0];
        assert_eq!(variant_releases, [per_cue, per_cue].concat());
        // Every EG in the bank is linear, and no cue mixes layers with and without an EG, so a
        // stopped play either releases every layer over its EG or fades every layer over one block.
        let all = bank
            .voices
            .iter()
            .chain(&bank.tap_variants)
            .chain(&bank.attack_variants)
            .flatten();
        let mut sounds_with_envelopes = 0;
        for sound in all {
            let with_envelope = sound.layers.iter().filter(|l| l.envelope.is_some()).count();
            assert!(
                with_envelope == 0 || with_envelope == sound.layers.len(),
                "mixed EG layers"
            );
            for envelope in sound.layers.iter().filter_map(|l| l.envelope) {
                sounds_with_envelopes += 1;
                assert_eq!(envelope.attack_ms, 0);
                for curve in [envelope.attack_curve, envelope.decay_curve, envelope.release_curve] {
                    assert_eq!(curve, super::EnvelopeCurve::LINEAR);
                }
            }
        }
        assert!(sounds_with_envelopes > 0);
    }

    #[test]
    #[expect(clippy::too_many_lines, reason = "one table of expected cues")]
    fn chunithm_sound_effect_bank_decodes_all_gameplay_and_result_cues() {
        let directory = std::path::Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        if !directory.join("App/data/sound/chu.acb").is_file() {
            return;
        }
        let bank = super::SoundBank::load(directory).expect("chu.acb loads");
        for kind in crate::SoundEffect::ALL {
            let sound = bank.voices[kind.index()]
                .as_ref()
                .unwrap_or_else(|| panic!("{kind:?} failed to decode"));
            assert!(!sound.samples.is_empty(), "{kind:?} decoded empty samples");
            let peak = sound.samples.iter().fold(0.0_f32, |accumulated, &s| accumulated.max(s.abs()));
            assert!(
                peak > 0.05,
                "{kind:?} decoded near-silent signal (peak {peak})"
            );
        }
        let music = bank
            .result_music
            .as_ref()
            .expect("CHU_BGM_RESULT decodes from chu.awb");
        assert_eq!(music.channels, 2);
        assert_eq!(music.sample_rate, 48_000);
        assert_eq!(music.loop_start_frame, 203_294, "exact HCA loop start frame");
        assert_eq!(
            music.loop_end_frame, 1_965_176,
            "exact HCA loop end frame matching chu.acb NumSamples"
        );
        let bgm_peak = music.samples.iter().fold(0.0_f32, |accumulated, &s| accumulated.max(s.abs()));
        assert!(
            bgm_peak > 0.1,
            "CHU_BGM_RESULT has audible audio (peak {bgm_peak})"
        );

        // Verify ACF, SoundCue0/1 tables, Op 65 categories, and all 10 Options_Tap_Inst variants.
        assert!(bank.acf().is_some(), "chu.acf loaded");
        assert!(
            bank.sound_tables().is_some(),
            "Sound*TableRecord.bin loaded"
        );
        assert!(
            bank.cue_categories(crate::SoundEffect::Tap)
                .contains(&14)
        );
        assert!(
            bank.cue_categories(crate::SoundEffect::VoiceFullCombo)
                .contains(&3)
        );
        assert_eq!(
            bank.cue_limits[crate::SoundEffect::AirCrush.index()],
            Some(1)
        );

        for (i, label) in super::TAP_SOUND_EFFECT_SELECTOR_LABELS.iter().enumerate() {
            let tap = bank.tap_variants[i]
                .as_ref()
                .unwrap_or_else(|| panic!("Tap variant {i} ({label}) missing"));
            let peak = tap.samples.iter().fold(0.0_f32, |accumulated, &s| accumulated.max(s.abs()));
            assert!(
                peak > 0.05,
                "Tap variant {i} ({label}) near-silent (peak {peak})"
            );
            let attack = bank.attack_variants[i]
                .as_ref()
                .unwrap_or_else(|| panic!("Attack variant {i} ({label}) missing"));
            let apeak = attack.samples.iter().fold(0.0_f32, |accumulated, &s| accumulated.max(s.abs()));
            assert!(
                apeak > 0.05,
                "Attack variant {i} ({label}) near-silent (peak {apeak})"
            );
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
        // `playback_gain` matches the exact CRI AtomEx AISAC multiplier.
        let mut mix_settings = super::MixSettings {
            pc_balance: false,
            ..Default::default()
        };
        assert!((bank.sound_gain(crate::SoundEffect::Guide, &mix_settings) - 1.0).abs() < 1e-4);
        assert!((bank.sound_gain(crate::SoundEffect::Tap, &mix_settings) - 0.996).abs() < 1e-4);
        assert!(
            (bank.playback_gain(crate::SoundEffect::Guide, &mix_settings) - 1.0).abs() < 1e-4
        );
        assert!(
            (bank.playback_gain(crate::SoundEffect::AirCrush, &mix_settings) - 1.0).abs() < 1e-4
        );
        assert!(
            (bank.playback_gain(crate::SoundEffect::ResultFullCombo, &mix_settings) - 1.0).abs()
                < 1e-4
        );
        mix_settings.volume_guide = 0;
        assert_eq!(
            bank.sound_gain(crate::SoundEffect::Guide, &mix_settings),
            0.0
        );
        assert_eq!(
            bank.playback_gain(crate::SoundEffect::Guide, &mix_settings),
            0.0
        );
        mix_settings.volume_air = 10;
        assert!((bank.sound_gain(crate::SoundEffect::Air, &mix_settings) - 1.55).abs() < 1e-4);
        assert!(
            (bank.playback_gain(crate::SoundEffect::AirCrush, &mix_settings) - 1.55).abs() < 1e-4
        );

        // Verify authentic `Phone_1pass` (Ch 4/5 Rear Speaker headphone mix) balance directly from
        // `chu.acf` + `chu.acb` (`HeadphoneMasterVolume = 0.70`, `SE_Game = 0.75`, Tap `Phone_1pass = 0.80`).
        let win_rms = |kind: crate::SoundEffect| -> f32 {
            let sound = bank.voices[kind.index()].as_ref().unwrap();
            let win =
                ((sound.sample_rate as usize * 80) / 1000).max(1) * usize::from(sound.channels.max(1));
            #[expect(
                clippy::cast_precision_loss,
                clippy::cast_possible_truncation,
                reason = "test RMS measurement"
            )]
            if sound.samples.len() <= win {
                let ss: f64 = sound
                    .samples
                    .iter()
                    .map(|&x| f64::from(x) * f64::from(x))
                    .sum();
                (ss / sound.samples.len().max(1) as f64).sqrt() as f32
            } else {
                let mut accumulated: f64 = sound.samples[..win]
                    .iter()
                    .map(|&x| f64::from(x) * f64::from(x))
                    .sum();
                let mut best = accumulated;
                for i in win..sound.samples.len() {
                    let a = f64::from(sound.samples[i]);
                    let b = f64::from(sound.samples[i - win]);
                    accumulated += a * a - b * b;
                    if accumulated > best {
                        best = accumulated;
                    }
                }
                (best.max(0.0) / win as f64).sqrt() as f32
            }
        };
        let guide_rms = win_rms(crate::SoundEffect::Guide);
        let tap_rms = win_rms(crate::SoundEffect::Tap);
        let extap_rms = win_rms(crate::SoundEffect::ExTap);
        let air_rms = win_rms(crate::SoundEffect::Air);
        let crush_rms = win_rms(crate::SoundEffect::AirCrush);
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
