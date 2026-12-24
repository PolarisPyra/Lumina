//! CRI AtomEx Configuration (`.acf`) and CHUNITHM `App/data/db/Sound*TableRecord.bin`
//! / `PlayOption*Sound*TableRecord.bin` parsers and real-time AISAC curve evaluator.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::sound_bank::{UtfValue, parse_utf, read_be_u16};

/// Number of playable CHUNITHM Tap SE instrument variants (`Options_Tap_Inst`, A..=J).
pub const TAP_SOUND_EFFECT_VARIANT_COUNT: usize = 10;

/// Official `Options_Tap_Inst` selector labels in CHUNITHM `JudgeSETapA..J` track order
/// (verified from `chu.acb` `se_touch_tap_jcritical_action` tracks `61..=70` & `chu.acf` `SelectorTable`).
pub const TAP_SOUND_EFFECT_SELECTOR_LABELS: [&str; TAP_SOUND_EFFECT_VARIANT_COUNT] = [
    "Default",
    "Clap",
    "Pop",
    "Woodblock",
    "Bell",
    "Kick",
    "Slap",
    "Taiko",
    "maimai",
    "Ongeki",
];

/// Volume steps of the `PlayOption*Sound` tables (`0..=10`).
pub const VOLUME_STEP_COUNT: usize = 11;
pub(crate) const HIGHEST_VOLUME_STEP: u8 = 10;
/// The cabinet's default volume step.
const DEFAULT_VOLUME_STEP: u8 = 5;
/// Retail CHUNITHM `PlayOption*Sound*TableRecord.bin` AISAC control values for steps `0..=10`.
/// Step `5` (`0.30`) is the cabinet default and evaluates to `1.00x` unity gain on `GraphTable[7..=13]`.
pub const DEFAULT_VOLUME_STEPS: [f32; VOLUME_STEP_COUNT] = [
    0.0, 0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.50, 0.60, 0.70,
];

/// CRI AtomEx AISAC control IDs from `chu.acf` `AisacControlIdTable`.
pub const AISAC_CONTROL_COUNT_VOLUME: u16 = 1002;
#[expect(
    dead_code,
    reason = "documents CRI AISAC control ID 1003 (HeadphoneMasterVolume) in chu.acf"
)]
pub const AISAC_CONTROL_HEADPHONE_VOLUME: u16 = 1003;
pub const AISAC_CONTROL_GUIDE_VOLUME: u16 = 1005;
pub const AISAC_CONTROL_TAP_VOLUME: u16 = 1006;
pub const AISAC_CONTROL_EXTAP_VOLUME: u16 = 1007;
pub const AISAC_CONTROL_HOLD_VOLUME: u16 = 1008;
pub const AISAC_CONTROL_AIR_VOLUME: u16 = 1009;
pub const AISAC_CONTROL_FLICK_VOLUME: u16 = 1010;
pub const AISAC_CONTROL_SKILL_VOLUME: u16 = 1011;

/// Default retail DSP bus setting attached by `chusanApp.exe` (`0x00aaacc6`).
pub const DSP_BUS_SETTING_DEFAULT: &str = "DspBusSetting_0";
/// Retail headphone / Realtek Rear Speaker (Ch 4 & 5) DSP bus name in `chu.acf` & `chu.acb`.
pub const BUS_NAME_PHONE_1PASS: &str = "Phone_1pass";
/// CRI AtomEx `GraphTable.Type` value targeting `Phone_1pass` bus send in `chu.acf`.
pub const AISAC_GRAPH_TYPE_PHONE_1PASS: u8 = 11;

/// CRI AtomEx Category IDs from `chu.acf` `CategoryTable`.
pub const CATEGORY_MUSIC: u32 = 0;
pub const CATEGORY_BGM: u32 = 1;
pub const CATEGORY_SOUND_EFFECT: u32 = 2;
pub const CATEGORY_VOICE: u32 = 3;
pub const CATEGORY_VOICE_SYSTEM: u32 = 4;
pub const CATEGORY_SOUND_EFFECT_GAME: u32 = 8;
pub const CATEGORY_LIMIT_TAP: u32 = 10;
pub const CATEGORY_DUCKING_COUNT: u32 = 11;
pub const CATEGORY_DUCKING_AIME: u32 = 12;
pub const CATEGORY_VOLUME_GUIDE: u32 = 13;
pub const CATEGORY_VOLUME_TAP: u32 = 14;
pub const CATEGORY_VOLUME_EXTAP: u32 = 15;
pub const CATEGORY_VOLUME_HOLD: u32 = 16;
pub const CATEGORY_VOLUME_AIR: u32 = 17;
pub const CATEGORY_VOLUME_FLICK: u32 = 18;
pub const CATEGORY_VOLUME_SKILL: u32 = 19;
pub const CATEGORY_LIMIT_HOLDSLIDE_CRITICAL: u32 = 22;

/// CRI `GraphTable.Type` of a volume graph.
const AISAC_GRAPH_TYPE_VOLUME: u8 = 1;
/// CRI `GraphTable.Type` of the bus in the first slot of `BusNameIndexListForAisacGraphType`; the other slots follow.
const FIRST_BUS_SEND_GRAPH_TYPE: usize = 7;
/// Stored graph destination that stands for a gain of `1.0`.
const UNITY_GRAPH_DESTINATION: f32 = 10_000.0;
/// Graph segments no longer than this jump straight to their end point.
const SHORTEST_GRAPH_SPAN: f32 = 1e-6;
const CURVE_TYPE_CONVEX: u8 = 1;
const CURVE_TYPE_CONCAVE: u8 = 2;
/// Stored curve strength of a fully bent curve.
const FULL_CURVE_STRENGTH: f32 = 100.0;
/// Curve strength of a graph point without a curve entry.
const DEFAULT_CURVE_STRENGTH: u8 = 100;
/// How far a fully bent curve raises its exponent above `1.0`.
const CURVE_EXPONENT_RANGE: f32 = 2.0;
/// Row index that stands for "no row" when a CRI table leaves the column out.
pub(crate) const NO_ROW: u32 = 65535;
/// Bit of a category's `Aisacs` entry that marks an index into `GlobalAisacTable`.
const GLOBAL_AISAC_FLAG: u16 = 0x8000;
const GLOBAL_AISAC_INDEX_MASK: u16 = 0x7FFF;
/// `Phone_1pass` bus volume in the retail `chu.acf`, used when the file does not list the bus.
const RETAIL_PHONE_1PASS_BUS_VOLUME: f32 = 0.5;
/// `ReactTable` rules at or above this level do not duck anything.
const NO_DUCKING_LEVEL: f32 = 0.999;
/// `u32` columns at the end of a `PlayOption*Sound*TableRecord.bin` row that nothing here reads; their meaning is not known.
const UNUSED_PLAY_OPTION_COLUMNS: usize = 5;

/// CRI AtomEx command lists (`Command` columns): each command is a big-endian `u16` operation, a `u8` parameter size and the
/// parameters. The `*_SIZE` values are parameter sizes in bytes.
pub(crate) mod atom_command {
    /// Bytes before a command's parameters, so also the offset of the first parameter.
    pub(crate) const HEADER_SIZE: usize = 3;
    pub(crate) const SIZE_OFFSET: usize = 2;
    /// Offset of the parameter that follows a `u16` first parameter.
    pub(crate) const SECOND_PARAMETER: usize = 5;

    pub(crate) const PITCH: u16 = 5;
    pub(crate) const PITCH_SIZE: usize = 2;
    pub(crate) const PITCH_LOW_BYTE: usize = 4;
    pub(crate) const BIQUAD: u16 = 31;
    pub(crate) const BIQUAD_SIZE: usize = 7;
    pub(crate) const BIQUAD_CUTOFF: usize = 4;
    pub(crate) const BIQUAD_Q: usize = 6;
    pub(crate) const BIQUAD_GAIN: usize = 8;
    /// Filter type the parser ignores, as it does `0`.
    pub(crate) const BIQUAD_IGNORED_TYPE: u8 = 0xff;
    pub(crate) const BANDPASS: u16 = 32;
    pub(crate) const BANDPASS_SIZE: usize = 4;
    /// Low cutoffs from here on are negative when read as a signed field.
    pub(crate) const BANDPASS_NEGATIVE_CUTOFF: u16 = 0x8000;
    pub(crate) const MUTE: u16 = 33;
    pub(crate) const ATTACK: u16 = 36;
    pub(crate) const ATTACK_MINIMUM_SIZE: usize = 2;
    pub(crate) const ATTACK_WITH_CURVE_MINIMUM_SIZE: usize = 4;
    pub(crate) const HOLD: u16 = 37;
    pub(crate) const HOLD_SIZE: usize = 4;
    pub(crate) const DECAY: u16 = 38;
    pub(crate) const DECAY_SIZE: usize = 4;
    pub(crate) const SUSTAIN: u16 = 39;
    pub(crate) const SUSTAIN_SIZE: usize = 2;
    /// Stored sustain level that stands for `1.0`.
    pub(crate) const UNITY_SUSTAIN: f32 = 10_000.0;
    pub(crate) const RELEASE: u16 = 40;
    pub(crate) const RELEASE_SIZE: usize = 4;
    pub(crate) const CATEGORIES: u16 = 65;
    pub(crate) const CATEGORY_CUE_LIMIT: u16 = 73;
    pub(crate) const CATEGORY_CUE_LIMIT_SIZE: usize = 4;
    pub(crate) const CUE_LIMIT: u16 = 79;
    pub(crate) const CUE_LIMIT_MINIMUM_SIZE: usize = 2;
    pub(crate) const VOLUME: u16 = 87;
    pub(crate) const VOLUME_SIZE: usize = 2;
    /// Stored volume that stands for a gain of `1.0`.
    pub(crate) const UNITY_VOLUME: f32 = 100.0;
    pub(crate) const SELECTOR_LABEL: u16 = 100;
    pub(crate) const SELECTOR_LABEL_MINIMUM_SIZE: usize = 4;
    /// `BusSendLevelByName`.
    pub(crate) const BUS_SEND: u16 = 111;
    pub(crate) const BUS_SEND_SIZE: usize = 4;
    /// Stored send level that stands for `1.0`.
    pub(crate) const UNITY_BUS_SEND: f32 = 10_000.0;
    /// Track event that plays what its (target type, row index) parameters refer to.
    pub(crate) const PLAY_REFERENCE: u16 = 2000;
    pub(crate) const PLAY_REFERENCE_MINIMUM_SIZE: usize = 4;
    /// Header and parameters of a `PLAY_REFERENCE` command.
    pub(crate) const PLAY_REFERENCE_END: usize = 7;
    /// Target type of a `SynthTable` row.
    pub(crate) const TARGET_SYNTH: u16 = 2;
}
/// Live CHUNITHM SE mix settings (volume steps `0..=10` and `Options_Tap_Inst` selector `0..=9`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MixSettings {
    pub volume_guide: u8,
    pub volume_tap: u8,
    pub volume_extap: u8,
    pub volume_slide: u8,
    pub volume_air: u8,
    pub volume_flick: u8,
    pub volume_skill: u8,
    pub tap_sound_effect_kind: u8,
    /// Levels the cues by perceived loudness for desktop listening (see `LoudnessBalance`); off gives the
    /// arcade headphone mix exactly as `chu.acb` and `chu.acf` author it.
    pub pc_balance: bool,
}

impl Default for MixSettings {
    fn default() -> Self {
        Self {
            volume_guide: DEFAULT_VOLUME_STEP,
            volume_tap: DEFAULT_VOLUME_STEP,
            volume_extap: DEFAULT_VOLUME_STEP,
            volume_slide: DEFAULT_VOLUME_STEP,
            volume_air: DEFAULT_VOLUME_STEP,
            volume_flick: DEFAULT_VOLUME_STEP,
            volume_skill: DEFAULT_VOLUME_STEP,
            tap_sound_effect_kind: 0,
            pc_balance: false,
        }
    }
}

impl MixSettings {
    /// Converts a `0..=10` volume step into its CHUNITHM AISAC control value (`0.0..=0.70`).
    #[must_use]
    pub fn aisac_control_for_step(step: u8, steps: &[f32; VOLUME_STEP_COUNT]) -> f32 {
        steps[usize::from(step.min(HIGHEST_VOLUME_STEP))]
    }

    /// Returns the `0..=10` step configured for a gameplay AISAC control ID, if mapped.
    #[must_use]
    pub const fn step_for_control_id(&self, control_id: u16) -> Option<u8> {
        match control_id {
            AISAC_CONTROL_GUIDE_VOLUME => Some(self.volume_guide),
            AISAC_CONTROL_TAP_VOLUME => Some(self.volume_tap),
            AISAC_CONTROL_EXTAP_VOLUME => Some(self.volume_extap),
            AISAC_CONTROL_HOLD_VOLUME => Some(self.volume_slide),
            AISAC_CONTROL_AIR_VOLUME => Some(self.volume_air),
            AISAC_CONTROL_FLICK_VOLUME => Some(self.volume_flick),
            AISAC_CONTROL_SKILL_VOLUME => Some(self.volume_skill),
            _ => None,
        }
    }
}

/// One keyframe point on a CRI AtomEx AISAC `GraphTable` curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AisacGraphPoint {
    pub control: f32,
    pub destination_raw: u16,
    pub curve_type: u8,
    pub curve_strength: u8,
}

/// One AISAC automation graph from `chu.acf` `GraphTable`.
#[derive(Debug, Clone, PartialEq)]
pub struct AisacGraph {
    /// CRI graph target parameter (`1` = Volume, `8..=13` = BusSend, `41` = AttackTime ms, `42` = ReleaseTime ms).
    pub graph_type: u8,
    pub points: Vec<AisacGraphPoint>,
}

impl AisacGraph {
    /// Evaluates the raw destination value (`0.0..=65535.0`) at `control` (`0.0..=1.0`).
    #[must_use]
    pub fn evaluate_raw(&self, control: f32) -> f32 {
        let Some(first) = self.points.first() else {
            return UNITY_GRAPH_DESTINATION;
        };
        if self.points.len() == 1 || control <= first.control {
            return f32::from(first.destination_raw);
        }
        let Some(last) = self.points.last() else {
            return f32::from(first.destination_raw);
        };
        if control >= last.control {
            return f32::from(last.destination_raw);
        }
        for pair in self.points.windows(2) {
            let p0 = pair[0];
            let p1 = pair[1];
            if control >= p0.control && control <= p1.control {
                let span = p1.control - p0.control;
                if span <= SHORTEST_GRAPH_SPAN {
                    return f32::from(p1.destination_raw);
                }
                let t = ((control - p0.control) / span).clamp(0.0, 1.0);
                let shaped = shape_cri_curve(t, p0.curve_type, p0.curve_strength);
                let y0 = f32::from(p0.destination_raw);
                let y1 = f32::from(p1.destination_raw);
                return y0 + (y1 - y0) * shaped;
            }
        }
        f32::from(last.destination_raw)
    }

    /// Evaluates a `Type == 1` (Volume) graph as a linear gain multiplier (`destination_raw / 10000.0`).
    #[must_use]
    pub fn evaluate_volume(&self, control: f32) -> f32 {
        (self.evaluate_raw(control) / UNITY_GRAPH_DESTINATION).max(0.0)
    }
}

/// Applies CRI AtomEx curve shaping (`0` = linear, `1` = convex/fast-rise, `2` = concave/slow-rise).
fn shape_cri_curve(t: f32, curve_type: u8, strength: u8) -> f32 {
    let s = (f32::from(strength) / FULL_CURVE_STRENGTH).clamp(0.0, 1.0);
    let curve_exponent = 1.0 + s * CURVE_EXPONENT_RANGE;
    match curve_type {
        CURVE_TYPE_CONVEX => 1.0 - (1.0 - t).powf(curve_exponent),
        CURVE_TYPE_CONCAVE => t.powf(curve_exponent),
        _ => t,
    }
}

/// Global AISAC definition from `chu.acf` `GlobalAisacTable` + `GlobalAisacNameTable`.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalAisac {
    pub name: String,
    pub control_id: u16,
    pub graph_indices: Vec<usize>,
    pub default_control_flag: bool,
    pub default_control: f32,
}

/// Category entry from `chu.acf` `CategoryTable` + `CategoryNameTable` + `CommandTable`.
#[derive(Debug, Clone, PartialEq)]
pub struct AcfCategory {
    pub id: u32,
    pub name: String,
    pub group_index: u16,
    /// Base linear volume from `CommandTable` `Op 87` (default `1.0`).
    pub base_volume: f32,
    /// Optional `(limit, group_id)` from `CommandTable` `Op 73` (`CueLimit`).
    pub cue_limit: Option<(u16, u16)>,
    /// Indices into `AcfConfiguration::global_aisacs` (stripped of the `0x8000` global flag).
    pub global_aisac_indices: Vec<usize>,
}

/// Automatic category ducking rule from `chu.acf` `ReactTable`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AcfReact {
    pub source_category: u32,
    pub destination_category: u32,
    pub decrement_ms: u16,
    pub increment_ms: u16,
    pub level: f32,
    pub hold_type: u8,
    pub hold_ms: u16,
}

/// Selector definition from `chu.acf` `SelectorTable` + `StringValueTable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcfSelector {
    pub name: String,
    pub labels: Vec<String>,
}

/// DSP Bus entry from `chu.acf` `BusTable` + `BusNameTable`.
#[derive(Debug, Clone, PartialEq)]
pub struct AcfBus {
    pub bus_no: u16,
    pub name: String,
    pub volume: f32,
}

/// DSP Bus Setting entry from `chu.acf` `DspSettingTable` (e.g. `DspBusSetting_0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcfDspSetting {
    pub name: String,
    pub start_index: usize,
    pub bus_count: usize,
}

/// Parsed CRI AtomEx Configuration (`chu.acf`).
#[derive(Debug, Clone)]
pub struct AcfConfiguration {
    pub aisac_controls: HashMap<u16, String>,
    pub global_aisacs: Vec<GlobalAisac>,
    pub graphs: Vec<AisacGraph>,
    pub categories: Vec<AcfCategory>,
    pub reacts: Vec<AcfReact>,
    pub selectors: Vec<AcfSelector>,
    pub dsp_settings: Vec<AcfDspSetting>,
    pub buses: Vec<AcfBus>,
    /// Maps DSP bus name (e.g. `"Phone_1pass"`) to its CRI `GraphTable.Type` (`7 + slot`).
    pub bus_send_graph_types: HashMap<String, u8>,
}

impl AcfConfiguration {
    /// Loads and parses `App/data/sound/chu.acf` from a CHUNITHM game folder.
    #[must_use]
    pub fn load_from_directory(directory: &Path) -> Option<Self> {
        let path = resolve_data_file(directory, "sound/chu.acf")?;
        let bytes = std::fs::read(path).ok()?;
        Self::parse(&bytes)
    }

    /// Parses raw CRI `@UTF` bytes of `chu.acf`.
    #[expect(
        clippy::too_many_lines,
        reason = "parses all CRI @UTF tables in chu.acf in one pass"
    )]
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let root_rows = parse_utf(bytes, 0)?;
        let root = root_rows.first()?;

        let mut aisac_controls = HashMap::new();
        if let Some(rows) = root
            .get("AisacControlIdTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                if let (Some(id), Some(name)) = (
                    r.get("AisacControlId").and_then(UtfValue::as_u32),
                    r.get("AisacControlName").and_then(UtfValue::as_str),
                ) {
                    aisac_controls.insert(id as u16, name.to_owned());
                }
            }
        }

        let mut global_names: HashMap<usize, String> = HashMap::new();
        if let Some(rows) = root
            .get("GlobalAisacNameTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                if let (Some(index), Some(name)) = (
                    r.get("Index").and_then(UtfValue::as_u32),
                    r.get("Name").and_then(UtfValue::as_str),
                ) {
                    global_names.insert(index as usize, name.to_owned());
                }
            }
        }

        let mut global_aisacs = Vec::new();
        if let Some(rows) = root
            .get("GlobalAisacTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for (index, r) in rows.iter().enumerate() {
                let control_id = r.get("ControlId").and_then(UtfValue::as_u32).unwrap_or(0) as u16;
                let graph_indices = r
                    .get("GraphIndexes")
                    .and_then(UtfValue::as_bytes)
                    .map(|b| {
                        b.as_chunks::<2>()
                            .0
                            .iter()
                            .map(|&c| usize::from(u16::from_be_bytes(c)))
                            .collect()
                    })
                    .unwrap_or_default();
                let default_control_flag = r
                    .get("DefaultControlFlag")
                    .and_then(UtfValue::as_u32)
                    .unwrap_or(0)
                    != 0;
                let default_control = r
                    .get("DefaultControl")
                    .and_then(UtfValue::as_f32)
                    .unwrap_or(0.0);
                global_aisacs.push(GlobalAisac {
                    name: global_names.remove(&index).unwrap_or_default(),
                    control_id,
                    graph_indices,
                    default_control_flag,
                    default_control,
                });
            }
        }

        let mut graphs = Vec::new();
        if let Some(rows) = root
            .get("GraphTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                let graph_type = r.get("Type").and_then(UtfValue::as_u32).unwrap_or(0) as u8;
                let control_bytes = r.get("Controls").and_then(UtfValue::as_bytes).unwrap_or(&[]);
                let destination_bytes = r
                    .get("Destinations")
                    .and_then(UtfValue::as_bytes)
                    .unwrap_or(&[]);
                let curve_bytes = r.get("Curve").and_then(UtfValue::as_bytes).unwrap_or(&[]);
                let controls = control_bytes.as_chunks::<4>().0;
                let destinations = destination_bytes.as_chunks::<2>().0;
                let curves = curve_bytes.as_chunks::<2>().0;
                let count = controls.len().min(destinations.len());
                let mut points = Vec::with_capacity(count);
                for i in 0..count {
                    let control = f32::from_be_bytes(controls[i]);
                    let destination_raw = u16::from_be_bytes(destinations[i]);
                    let (curve_type, curve_strength) =
                        curves.get(i).map_or((0, DEFAULT_CURVE_STRENGTH), |&c| (c[0], c[1]));
                    points.push(AisacGraphPoint {
                        control,
                        destination_raw,
                        curve_type,
                        curve_strength,
                    });
                }
                graphs.push(AisacGraph { graph_type, points });
            }
        }

        let command_rows = root
            .get("CommandTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .unwrap_or_default();
        let parsed_commands: Vec<(f32, Option<(u16, u16)>)> = command_rows
            .iter()
            .map(|r| parse_acf_command(r.get("Command").and_then(UtfValue::as_bytes).unwrap_or(&[])))
            .collect();

        let mut category_names: HashMap<usize, String> = HashMap::new();
        if let Some(rows) = root
            .get("CategoryNameTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                if let (Some(index), Some(name)) = (
                    r.get("Index").and_then(UtfValue::as_u32),
                    r.get("Name").and_then(UtfValue::as_str),
                ) {
                    category_names.insert(index as usize, name.to_owned());
                }
            }
        }

        let mut categories = Vec::new();
        if let Some(rows) = root
            .get("CategoryTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for (index, r) in rows.iter().enumerate() {
                let id = r.get("Id").and_then(UtfValue::as_u32).unwrap_or(index as u32);
                let group_index = r.get("GroupIndex").and_then(UtfValue::as_u32).unwrap_or(0) as u16;
                let command_index = r
                    .get("CommandIndex")
                    .and_then(UtfValue::as_u32)
                    .unwrap_or(NO_ROW) as usize;
                let (base_volume, cue_limit) =
                    parsed_commands.get(command_index).copied().unwrap_or((1.0, None));
                let global_aisac_indices = r
                    .get("Aisacs")
                    .and_then(UtfValue::as_bytes)
                    .map(|b| {
                        b.as_chunks::<2>()
                            .0
                            .iter()
                            .filter_map(|&c| {
                                let raw = u16::from_be_bytes(c);
                                ((raw & GLOBAL_AISAC_FLAG) != 0).then_some(usize::from(raw & GLOBAL_AISAC_INDEX_MASK))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                categories.push(AcfCategory {
                    id,
                    name: category_names.remove(&index).unwrap_or_default(),
                    group_index,
                    base_volume,
                    cue_limit,
                    global_aisac_indices,
                });
            }
        }

        let mut reacts = Vec::new();
        if let Some(rows) = root
            .get("ReactTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                reacts.push(AcfReact {
                    source_category: r.get("Src").and_then(UtfValue::as_u32).unwrap_or(0),
                    destination_category: r.get("Dest").and_then(UtfValue::as_u32).unwrap_or(0),
                    decrement_ms: r.get("DecrementTime").and_then(UtfValue::as_u32).unwrap_or(0)
                        as u16,
                    increment_ms: r.get("IncrementTime").and_then(UtfValue::as_u32).unwrap_or(0)
                        as u16,
                    level: r
                        .get("Level")
                        .and_then(UtfValue::as_f32)
                        .unwrap_or(1.0)
                        .clamp(0.0, 1.0),
                    hold_type: r.get("HoldType").and_then(UtfValue::as_u32).unwrap_or(0) as u8,
                    hold_ms: r.get("HoldTime").and_then(UtfValue::as_u32).unwrap_or(0) as u16,
                });
            }
        }

        let string_values: Vec<String> = root
            .get("StringValueTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .map(|rows| {
                rows.into_iter()
                    .map(|r| {
                        r.get("StringValue")
                            .and_then(UtfValue::as_str)
                            .unwrap_or("")
                            .to_owned()
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut selectors = Vec::new();
        if let Some(rows) = root
            .get("SelectorTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                let name = r
                    .get("Name")
                    .and_then(UtfValue::as_str)
                    .unwrap_or("")
                    .to_owned();
                let start = r
                    .get("LabelStartIndex")
                    .and_then(UtfValue::as_u32)
                    .unwrap_or(0) as usize;
                let count = r.get("NumLabels").and_then(UtfValue::as_u32).unwrap_or(0) as usize;
                let end = start.saturating_add(count).min(string_values.len());
                let labels = if start <= end {
                    string_values[start..end].to_vec()
                } else {
                    Vec::new()
                };
                selectors.push(AcfSelector { name, labels });
            }
        }

        let bus_names: Vec<String> = root
            .get("BusNameTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .map(|rows| {
                rows.into_iter()
                    .map(|r| {
                        r.get("StringValue")
                            .and_then(UtfValue::as_str)
                            .unwrap_or("")
                            .to_owned()
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut bus_send_graph_types = HashMap::new();
        if let Some(list_bytes) = root
            .get("BusNameIndexListForAisacGraphType")
            .and_then(UtfValue::as_bytes)
        {
            for (slot, &chunk) in list_bytes.as_chunks::<2>().0.iter().enumerate() {
                let name_index = usize::from(u16::from_be_bytes(chunk));
                if let Some(name) = bus_names.get(name_index)
                    && !name.is_empty()
                    && let Ok(gauge_type) = u8::try_from(FIRST_BUS_SEND_GRAPH_TYPE + slot)
                {
                    bus_send_graph_types.insert(name.clone(), gauge_type);
                }
            }
        }

        let mut dsp_settings = Vec::new();
        if let Some(rows) = root
            .get("DspSettingTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                let name = r
                    .get("Name")
                    .and_then(UtfValue::as_str)
                    .unwrap_or("")
                    .to_owned();
                let start_index =
                    r.get("StartIndex").and_then(UtfValue::as_u32).unwrap_or(0) as usize;
                let bus_count = r.get("NumBuses").and_then(UtfValue::as_u32).unwrap_or(0) as usize;
                dsp_settings.push(AcfDspSetting {
                    name,
                    start_index,
                    bus_count,
                });
            }
        }

        let mut buses = Vec::new();
        if let Some(rows) = root
            .get("BusTable")
            .and_then(UtfValue::as_bytes)
            .and_then(|b| parse_utf(b, 0))
        {
            for r in rows {
                let bus_no = r.get("BusNo").and_then(UtfValue::as_u32).unwrap_or(0) as u16;
                let volume = r.get("Volume").and_then(UtfValue::as_f32).unwrap_or(1.0);
                let name_index = r.get("BusNameIndex").and_then(UtfValue::as_u32).unwrap_or(0) as usize;
                let name = bus_names.get(name_index).cloned().unwrap_or_default();
                buses.push(AcfBus {
                    bus_no,
                    name,
                    volume,
                });
            }
        }

        if categories.is_empty() && graphs.is_empty() {
            return None;
        }
        Some(Self {
            aisac_controls,
            global_aisacs,
            graphs,
            categories,
            reacts,
            selectors,
            dsp_settings,
            buses,
            bus_send_graph_types,
        })
    }

    #[must_use]
    pub fn category_by_id(&self, id: u32) -> Option<&AcfCategory> {
        self.categories.iter().find(|c| c.id == id)
    }

    #[must_use]
    pub fn category_by_name(&self, name: &str) -> Option<&AcfCategory> {
        self.categories.iter().find(|c| c.name == name)
    }

    #[must_use]
    pub fn selector_by_name(&self, name: &str) -> Option<&AcfSelector> {
        self.selectors.iter().find(|s| s.name == name)
    }

    /// Returns the CRI `GraphTable.Type` targeting the headphone (`Phone_1pass`) bus send (`11`).
    #[must_use]
    pub fn phone_1pass_graph_type(&self) -> u8 {
        self.bus_send_graph_types
            .get(BUS_NAME_PHONE_1PASS)
            .copied()
            .unwrap_or(AISAC_GRAPH_TYPE_PHONE_1PASS)
    }

    /// Returns the `Phone_1pass` bus volume from `DspBusSetting_0` (`0.500` in retail `chu.acf`).
    #[must_use]
    pub fn phone_1pass_bus_volume(&self) -> f32 {
        let slice = self
            .dsp_settings
            .iter()
            .find(|s| s.name == DSP_BUS_SETTING_DEFAULT)
            .and_then(|s| {
                self.buses
                    .get(s.start_index..s.start_index.saturating_add(s.bus_count))
            })
            .unwrap_or(&self.buses);
        slice
            .iter()
            .find(|b| b.name == BUS_NAME_PHONE_1PASS)
            .map_or(RETAIL_PHONE_1PASS_BUS_VOLUME, |b| b.volume)
    }

    /// Evaluates the static retail headphone (`Phone_1pass`, Ch 4/5 Rear Speaker) category gain
    /// multiplier for a cue belonging to `category_ids`, relative to `Cat[0] Music = 1.00`.
    ///
    /// Combines:
    /// - Every category's `Op 87` base volume (`Cat[8] SE_Game = 0.75`, `Cat[3] Voice = 1.20`).
    /// - Every default-control GlobalAISAC (`default_control_flag == true`) attached to those
    ///   categories whose graph targets `Phone_1pass` (`Type == 11`, i.e., `HeadphoneMasterVolume`
    ///   `= 0.70` on `Cat[2] SE` and `Cat[3] Voice`, absent on `Cat[0] Music` and `Cat[1] BGM`).
    #[must_use]
    pub fn evaluate_phone_category_gain(&self, category_ids: &[u32]) -> f32 {
        let phone_gauge_type = self.phone_1pass_graph_type();
        let mut gain = 1.0_f32;
        for &cid in category_ids {
            let Some(category) = self.category_by_id(cid) else {
                continue;
            };
            gain *= category.base_volume;
            for &aisac_index in &category.global_aisac_indices {
                let Some(global_aisac) = self.global_aisacs.get(aisac_index) else {
                    continue;
                };
                if !global_aisac.default_control_flag {
                    continue;
                }
                for &gi in &global_aisac.graph_indices {
                    if let Some(g) = self.graphs.get(gi)
                        && g.graph_type == phone_gauge_type
                    {
                        gain *= g.evaluate_volume(global_aisac.default_control);
                    }
                }
            }
        }
        gain
    }

    /// Evaluates the combined volume multiplier across all `Type == 1` graphs of `GlobalAisac[global_index]`.
    #[must_use]
    pub fn evaluate_global_aisac_volume(&self, global_index: usize, control_value: f32) -> f32 {
        let Some(global_aisac) = self.global_aisacs.get(global_index) else {
            return 1.0;
        };
        let mut gain = 1.0_f32;
        for &gi in &global_aisac.graph_indices {
            if let Some(g) = self.graphs.get(gi)
                && g.graph_type == AISAC_GRAPH_TYPE_VOLUME
            {
                gain *= g.evaluate_volume(control_value);
            }
        }
        gain
    }

    /// Evaluates the volume multiplier for a given AISAC `control_id` (e.g. `1006 = TapVolume`).
    #[must_use]
    pub fn evaluate_control_volume(&self, control_id: u16, control_value: f32) -> f32 {
        let mut gain = 1.0_f32;
        for (index, global_aisac) in self.global_aisacs.iter().enumerate() {
            if global_aisac.control_id == control_id {
                gain *= self.evaluate_global_aisac_volume(index, control_value);
            }
        }
        gain
    }

    /// Evaluates the combined gameplay volume-option AISAC gain for a cue belonging to `category_ids`.
    /// Returns `None` if none of the cue's categories attach a gameplay volume-option AISAC.
    #[must_use]
    pub fn evaluate_categories_aisac_gain(
        &self,
        category_ids: &[u32],
        mix_settings: &MixSettings,
        steps: &[f32; VOLUME_STEP_COUNT],
    ) -> Option<f32> {
        let mut matched = false;
        let mut gain = 1.0_f32;
        for &cid in category_ids {
            let Some(category) = self.category_by_id(cid) else {
                continue;
            };
            for &aisac_index in &category.global_aisac_indices {
                let Some(global_aisac) = self.global_aisacs.get(aisac_index) else {
                    continue;
                };
                if let Some(step) = mix_settings.step_for_control_id(global_aisac.control_id) {
                    let control = MixSettings::aisac_control_for_step(step, steps);
                    gain *= self.evaluate_global_aisac_volume(aisac_index, control);
                    matched = true;
                }
            }
        }
        matched.then_some(gain)
    }

    /// Returns the strictest `Op 73` category cue limit among `category_ids`, if any.
    #[must_use]
    pub fn category_cue_limit(&self, category_ids: &[u32]) -> Option<u16> {
        category_ids
            .iter()
            .filter_map(|&cid| self.category_by_id(cid)?.cue_limit.map(|(limit, _)| limit))
            .min()
    }

    /// Iterates all `ReactTable` ducking rules triggered by `source_category_id`.
    pub fn reacts_for_source(&self, source_category_id: u32) -> impl Iterator<Item = &AcfReact> {
        self.reacts
            .iter()
            .filter(move |r| r.source_category == source_category_id && r.level < NO_DUCKING_LEVEL)
    }
}

fn parse_acf_command(command: &[u8]) -> (f32, Option<(u16, u16)>) {
    let mut volume = 1.0_f32;
    let mut cue_limit = None;
    let mut position = 0;
    while position + atom_command::HEADER_SIZE <= command.len() {
        let operation = read_be_u16(command, position);
        let size = usize::from(command[position + atom_command::SIZE_OFFSET]);
        let end = position.saturating_add(atom_command::HEADER_SIZE + size);
        if end > command.len() {
            break;
        }
        match operation {
            atom_command::VOLUME if size == atom_command::VOLUME_SIZE => {
                volume *= f32::from(read_be_u16(command, position + atom_command::HEADER_SIZE)) / atom_command::UNITY_VOLUME;
            }
            atom_command::CATEGORY_CUE_LIMIT if size == atom_command::CATEGORY_CUE_LIMIT_SIZE => {
                let limit = read_be_u16(command, position + atom_command::HEADER_SIZE);
                let group = read_be_u16(command, position + atom_command::SECOND_PARAMETER);
                cue_limit = Some((limit, group));
            }
            _ => {}
        }
        position = end;
    }
    (volume, cue_limit)
}

/// Row from `SoundAisacTableRecord.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundAisacRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
}

/// Row from `SoundChTableRecord.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundChRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    pub is_stream_bgm: bool,
    pub is_play_music: bool,
    pub is_loop: bool,
}

/// Row from `SoundCueSheetTableRecord.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundCueSheetRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
}

/// Row from `SoundCueLabelTableRecord.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundCueLabelRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
}

/// Row from `SoundCue0TableRecord.bin` or `SoundCue1TableRecord.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundCueRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
    pub cue_id: i32,
    pub flags: u32,
    pub comment: String,
}

/// Row from `PlayOptionJudgeSeTapTableRecord.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayOptionTapSoundEffectRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
}

/// Parsed CHUNITHM `App/data/db/Sound*TableRecord.bin` and `PlayOption*Sound*TableRecord.bin` tables.
#[derive(Debug, Clone)]
pub struct SoundTables {
    pub aisacs: Vec<SoundAisacRecord>,
    pub channels: Vec<SoundChRecord>,
    pub cue_sheets: Vec<SoundCueSheetRecord>,
    pub cue_labels: Vec<SoundCueLabelRecord>,
    pub cue0: HashMap<String, SoundCueRecord>,
    pub cue1: HashMap<String, SoundCueRecord>,
    pub volume_steps: [f32; VOLUME_STEP_COUNT],
    pub tap_sound_effect_options: Vec<PlayOptionTapSoundEffectRecord>,
}

impl SoundTables {
    /// Loads all CHUNITHM sound lookup tables from `App/data/db/`.
    #[must_use]
    pub fn load_from_directory(directory: &Path) -> Option<Self> {
        let cue0_bytes = resolve_data_file(directory, "db/SoundCue0TableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())?;
        let cue0_rows = parse_sound_cue_table(&cue0_bytes)?;
        let cue0: HashMap<String, SoundCueRecord> =
            cue0_rows.into_iter().map(|r| (r.name.clone(), r)).collect();

        let cue1: HashMap<String, SoundCueRecord> =
            resolve_data_file(directory, "db/SoundCue1TableRecord.bin")
                .and_then(|p| std::fs::read(p).ok())
                .and_then(|b| parse_sound_cue_table(&b))
                .map(|rows| rows.into_iter().map(|r| (r.name.clone(), r)).collect())
                .unwrap_or_default();

        let aisacs = resolve_data_file(directory, "db/SoundAisacTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_id_name_label_table(&b))
            .map(|rows| {
                rows.into_iter()
                    .map(|(id, name, label)| SoundAisacRecord { id, name, label })
                    .collect()
            })
            .unwrap_or_default();

        let channels = resolve_data_file(directory, "db/SoundChTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_sound_ch_table(&b))
            .unwrap_or_default();

        let cue_sheets = resolve_data_file(directory, "db/SoundCueSheetTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_id_name_label_table(&b))
            .map(|rows| {
                rows.into_iter()
                    .map(|(id, name, label)| SoundCueSheetRecord { id, name, label })
                    .collect()
            })
            .unwrap_or_default();

        let cue_labels = resolve_data_file(directory, "db/SoundCueLabelTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_id_name_label_table(&b))
            .map(|rows| {
                rows.into_iter()
                    .map(|(id, name, label)| SoundCueLabelRecord { id, name, label })
                    .collect()
            })
            .unwrap_or_default();

        let volume_steps = resolve_data_file(directory, "db/PlayOptionGuideSoundTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_play_option_volume_steps(&b))
            .unwrap_or(DEFAULT_VOLUME_STEPS);

        let tap_sound_effect_options = resolve_data_file(directory, "db/PlayOptionJudgeSeTapTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_play_option_tap_sound_effect_table(&b))
            .unwrap_or_default();

        Some(Self {
            aisacs,
            channels,
            cue_sheets,
            cue_labels,
            cue0,
            cue1,
            volume_steps,
            tap_sound_effect_options,
        })
    }

    /// Resolves a `CHU_*` symbol in `SoundCue0TableRecord.bin` to its numeric `chu.acb` `CueId`.
    #[must_use]
    pub fn cue0_id(&self, symbol: &str) -> Option<u32> {
        let cid = self.cue0.get(symbol)?.cue_id;
        u32::try_from(cid).ok()
    }

    /// Resolves a `SYSTEMVOICE0001_*` symbol in `SoundCue1TableRecord.bin` to its numeric `CueId`.
    #[must_use]
    pub fn cue1_id(&self, symbol: &str) -> Option<u32> {
        let cid = self.cue1.get(symbol)?.cue_id;
        u32::try_from(cid).ok()
    }

    /// Looks up a channel metadata entry in `SoundChTableRecord.bin` by name.
    #[must_use]
    pub fn channel_by_name(&self, name: &str) -> Option<&SoundChRecord> {
        self.channels.iter().find(|c| c.name == name)
    }
}

pub(crate) fn resolve_data_file(input: &Path, relative: &str) -> Option<PathBuf> {
    if input.as_os_str().is_empty() {
        return None;
    }
    let candidates = [
        input.join("App/data").join(relative),
        input.join("data").join(relative),
        input.join(relative),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

struct BinReader<'a> {
    buffer: &'a [u8],
    position: usize,
}

impl<'a> BinReader<'a> {
    fn new(buffer: &'a [u8]) -> Self {
        Self { buffer, position: 0 }
    }

    fn read_u32(&mut self) -> Option<u32> {
        let b = self.buffer.get(self.position..self.position + 4)?;
        self.position += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i32(&mut self) -> Option<i32> {
        let b = self.buffer.get(self.position..self.position + 4)?;
        self.position += 4;
        Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_f64(&mut self) -> Option<f64> {
        let b = self.buffer.get(self.position..self.position + 8)?;
        self.position += 8;
        Some(f64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_string(&mut self) -> Option<String> {
        let length = self.read_u32()? as usize;
        let bytes = self.buffer.get(self.position..self.position + length)?;
        self.position += length;
        let trimmed = bytes.strip_suffix(&[0]).unwrap_or(bytes);
        Some(String::from_utf8_lossy(trimmed).into_owned())
    }
}

fn parse_id_name_label_table(bytes: &[u8]) -> Option<Vec<(u32, String, String)>> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = r.read_u32()?;
        let name = r.read_string()?;
        let label = r.read_string()?;
        out.push((id, name, label));
    }
    Some(out)
}

fn parse_sound_ch_table(bytes: &[u8]) -> Option<Vec<SoundChRecord>> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = r.read_u32()?;
        let name = r.read_string()?;
        let label = r.read_string()?;
        let is_stream_bgm = r.read_u32()? != 0;
        let is_play_music = r.read_u32()? != 0;
        let is_loop = r.read_u32()? != 0;
        out.push(SoundChRecord {
            id,
            name,
            label,
            is_stream_bgm,
            is_play_music,
            is_loop,
        });
    }
    Some(out)
}

fn parse_sound_cue_table(bytes: &[u8]) -> Option<Vec<SoundCueRecord>> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = r.read_u32()?;
        let name = r.read_string()?;
        let label = r.read_string()?;
        let cue_id = r.read_i32()?;
        let flags = r.read_u32()?;
        let comment = r.read_string()?;
        out.push(SoundCueRecord {
            id,
            name,
            label,
            cue_id,
            flags,
            comment,
        });
    }
    Some(out)
}

fn parse_play_option_volume_steps(bytes: &[u8]) -> Option<[f32; VOLUME_STEP_COUNT]> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut steps = DEFAULT_VOLUME_STEPS;
    let mut filled = 0usize;
    for _ in 0..count {
        let id = r.read_u32()? as usize;
        let _name = r.read_string()?;
        let _label = r.read_string()?;
        let value = r.read_f64()?;
        for _ in 0..UNUSED_PLAY_OPTION_COLUMNS {
            let _ = r.read_u32()?;
        }
        if id < VOLUME_STEP_COUNT {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "AISAC control in 0.0..=1.0"
            )]
            {
                steps[id] = value as f32;
            }
            filled += 1;
        }
    }
    (filled == VOLUME_STEP_COUNT).then_some(steps)
}

fn parse_play_option_tap_sound_effect_table(bytes: &[u8]) -> Option<Vec<PlayOptionTapSoundEffectRecord>> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = r.read_u32()?;
        let name = r.read_string()?;
        let label = r.read_string()?;
        for _ in 0..UNUSED_PLAY_OPTION_COLUMNS {
            let _ = r.read_u32()?;
        }
        out.push(PlayOptionTapSoundEffectRecord { id, name, label });
    }
    Some(out)
}

/// Parses `Op 65` category IDs (`u32` big-endian list) from a `SeqCommandTable` command buffer.
#[must_use]
pub(crate) fn parse_sequence_categories(command: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    let mut position = 0;
    while position + atom_command::HEADER_SIZE <= command.len() {
        let operation = read_be_u16(command, position);
        let size = usize::from(command[position + atom_command::SIZE_OFFSET]);
        let end = position.saturating_add(atom_command::HEADER_SIZE + size);
        if end > command.len() {
            break;
        }
        if operation == atom_command::CATEGORIES {
            for &chunk in command[position + atom_command::HEADER_SIZE..end].as_chunks::<4>().0 {
                out.push(u32::from_be_bytes(chunk));
            }
        }
        position = end;
    }
    out
}

/// Parses `Op 100` (`SelectorLabel`) `(selector_str_idx, label_str_idx)` pairs from a `TrackCommandTable` buffer.
#[must_use]
pub(crate) fn parse_track_selector_label(command: &[u8]) -> Option<(usize, usize)> {
    let mut position = 0;
    while position + atom_command::HEADER_SIZE <= command.len() {
        let operation = read_be_u16(command, position);
        let size = usize::from(command[position + atom_command::SIZE_OFFSET]);
        let end = position.saturating_add(atom_command::HEADER_SIZE + size);
        if end > command.len() {
            break;
        }
        if operation == atom_command::SELECTOR_LABEL && size >= atom_command::SELECTOR_LABEL_MINIMUM_SIZE {
            let selection_index = usize::from(read_be_u16(command, position + atom_command::HEADER_SIZE));
            let label_index = usize::from(read_be_u16(command, position + atom_command::SECOND_PARAMETER));
            return Some((selection_index, label_index));
        }
        position = end;
    }
    None
}

/// Parses `Op 79` (`CueLimit`) from a `SeqCommandTable` command buffer, if present.
#[must_use]
pub(crate) fn parse_sequence_cue_limit(command: &[u8]) -> Option<u16> {
    let mut position = 0;
    while position + atom_command::HEADER_SIZE <= command.len() {
        let operation = read_be_u16(command, position);
        let size = usize::from(command[position + atom_command::SIZE_OFFSET]);
        let end = position.saturating_add(atom_command::HEADER_SIZE + size);
        if end > command.len() {
            break;
        }
        if operation == atom_command::CUE_LIMIT && size >= atom_command::CUE_LIMIT_MINIMUM_SIZE {
            return Some(read_be_u16(command, position + atom_command::HEADER_SIZE));
        }
        position = end;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_chunithm_acf_and_evaluates_aisac_curves() {
        let directory = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        if !directory.join("App/data/sound/chu.acf").is_file() {
            return;
        }
        let acf = AcfConfiguration::load_from_directory(directory).expect("chu.acf parses");
        assert_eq!(acf.aisac_controls.len(), 16);
        assert_eq!(acf.global_aisacs.len(), 18);
        assert_eq!(acf.graphs.len(), 23);
        assert_eq!(acf.categories.len(), 27);
        assert_eq!(acf.reacts.len(), 5);
        assert_eq!(acf.selectors.len(), 2);
        assert_eq!(acf.dsp_settings.len(), 2);
        assert_eq!(acf.buses.len(), 16);
        assert_eq!(acf.phone_1pass_graph_type(), AISAC_GRAPH_TYPE_PHONE_1PASS);
        assert!((acf.phone_1pass_bus_volume() - 0.50).abs() < 1e-4);

        // Verify authentic Phone_1pass (Rear Speaker / Headphone) category multipliers relative to Music = 1.00.
        assert!((acf.evaluate_phone_category_gain(&[CATEGORY_MUSIC]) - 1.00).abs() < 1e-4);
        assert!((acf.evaluate_phone_category_gain(&[CATEGORY_BGM]) - 1.00).abs() < 1e-4);
        assert!(
            (acf.evaluate_phone_category_gain(&[CATEGORY_SOUND_EFFECT, CATEGORY_SOUND_EFFECT_GAME, CATEGORY_VOLUME_TAP]) - 0.525).abs()
                < 1e-4
        );
        assert!((acf.evaluate_phone_category_gain(&[CATEGORY_SOUND_EFFECT, 7]) - 0.70).abs() < 1e-4);
        assert!((acf.evaluate_phone_category_gain(&[CATEGORY_VOICE, CATEGORY_VOICE_SYSTEM]) - 0.84).abs() < 1e-4);

        // Verify Options_Tap_Inst selector labels
        let tap_selected = acf
            .selector_by_name("Options_Tap_Inst")
            .expect("Options_Tap_Inst selector");
        assert_eq!(tap_selected.labels.len(), 11);
        assert!(tap_selected.labels.iter().any(|l| l == "Default"));
        assert!(tap_selected.labels.iter().any(|l| l == "maimai"));
        assert!(tap_selected.labels.iter().any(|l| l == "Ongeki"));

        // Verify exact GraphTable volume curve evaluations on GuideVolume (1005) & TapVolume (1006)
        assert!((acf.evaluate_control_volume(AISAC_CONTROL_GUIDE_VOLUME, 0.0) - 0.0).abs() < 1e-4);
        assert!((acf.evaluate_control_volume(AISAC_CONTROL_GUIDE_VOLUME, 0.1) - 0.40).abs() < 1e-4);
        assert!((acf.evaluate_control_volume(AISAC_CONTROL_GUIDE_VOLUME, 0.2) - 0.70).abs() < 1e-4);
        assert!((acf.evaluate_control_volume(AISAC_CONTROL_GUIDE_VOLUME, 0.3) - 1.00).abs() < 1e-4);
        assert!((acf.evaluate_control_volume(AISAC_CONTROL_GUIDE_VOLUME, 0.5) - 1.35).abs() < 1e-4);
        assert!((acf.evaluate_control_volume(AISAC_CONTROL_GUIDE_VOLUME, 0.7) - 1.55).abs() < 1e-4);
        assert!((acf.evaluate_control_volume(AISAC_CONTROL_TAP_VOLUME, 0.3) - 0.996).abs() < 1e-4);

        // Verify category commands (Op 87 volume & Op 73 cue limit)
        let voice = acf.category_by_id(CATEGORY_VOICE).expect("Voice category");
        assert_eq!(voice.name, "Voice");
        assert!((voice.base_volume - 1.20).abs() < 1e-4);
        let sound_effect_game = acf.category_by_id(CATEGORY_SOUND_EFFECT_GAME).expect("SE_Game category");
        assert!((sound_effect_game.base_volume - 0.75).abs() < 1e-4);
        assert_eq!(
            acf.category_cue_limit(&[CATEGORY_VOICE, CATEGORY_VOICE_SYSTEM]),
            Some(1)
        );

        // Verify ReactTable ducking rules (Voice -> BGM 0.80, Voice -> SE 0.90, Ducking_Count -> BGM 0.65)
        let voice_reacts: Vec<_> = acf.reacts_for_source(CATEGORY_VOICE).collect();
        assert_eq!(voice_reacts.len(), 2);
        assert!(
            voice_reacts
                .iter()
                .any(|r| r.destination_category == CATEGORY_BGM && (r.level - 0.80).abs() < 1e-4)
        );
        assert!(
            voice_reacts
                .iter()
                .any(|r| r.destination_category == CATEGORY_SOUND_EFFECT && (r.level - 0.90).abs() < 1e-4)
        );
        let count_react = acf
            .reacts_for_source(CATEGORY_DUCKING_COUNT)
            .next()
            .expect("Ducking_Count react");
        assert_eq!(count_react.destination_category, CATEGORY_BGM);
        assert!((count_react.level - 0.65).abs() < 1e-4);
        assert_eq!(count_react.hold_ms, 150);

        // Verify category-based AISAC evaluation using retail volume step table
        let mix_settings = MixSettings::default(); // all step 5 -> 0.30
        let tap_gain = acf
            .evaluate_categories_aisac_gain(
                &[CATEGORY_SOUND_EFFECT, CATEGORY_SOUND_EFFECT_GAME, CATEGORY_VOLUME_TAP, CATEGORY_LIMIT_TAP],
                &mix_settings,
                &DEFAULT_VOLUME_STEPS,
            )
            .expect("Tap category evaluates AISAC");
        assert!((tap_gain - 0.996).abs() < 1e-4);
    }

    #[test]
    fn parses_real_sound_database_tables() {
        let directory = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        if !directory.join("App/data/db/SoundCue0TableRecord.bin").is_file() {
            return;
        }
        let table = SoundTables::load_from_directory(directory).expect("sound tables parse");
        assert_eq!(table.aisacs.len(), 13);
        assert_eq!(table.channels.len(), 51);
        assert_eq!(table.cue_sheets.len(), 6);
        assert_eq!(table.cue_labels.len(), 11);
        assert_eq!(table.cue0.len(), 940);
        assert_eq!(table.cue1.len(), 87);
        assert_eq!(table.tap_sound_effect_options.len(), 10);

        assert_eq!(table.cue0_id("CHU_SE_TOUCH_ANSWER"), Some(44));
        assert_eq!(table.cue0_id("CHU_SE_TOUCH_TAP_JCRITICAL_ACTION"), Some(54));
        assert_eq!(table.cue0_id("CHU_SE_AIR_CUT_BREAK"), Some(578));
        assert_eq!(table.cue0_id("CHU_BGM_RESULT"), Some(185));
        assert_eq!(table.cue1_id("SYSTEMVOICE0001_0001"), Some(1));
        assert_eq!(table.cue1_id("SYSTEMVOICE0001_0024"), Some(24));

        // Verify retail non-linear volume step curve from PlayOptionGuideSoundTableRecord.bin
        assert!((table.volume_steps[0] - 0.0).abs() < 1e-5);
        assert!((table.volume_steps[1] - 0.10).abs() < 1e-5);
        assert!((table.volume_steps[5] - 0.30).abs() < 1e-5);
        assert!((table.volume_steps[10] - 0.70).abs() < 1e-5);
    }
}
