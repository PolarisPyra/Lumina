//! CRI AtomEx Configuration (`.acf`) and CHUNITHM `App/data/db/Sound*TableRecord.bin`
//! / `PlayOption*Sound*TableRecord.bin` parsers and real-time AISAC curve evaluator.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::chunithm_se::{UtfVal, parse_utf, read_be_u16, read_be_u32};

/// Number of playable CHUNITHM Tap SE instrument variants (`Options_Tap_Inst`, A..=J).
pub const TAP_SE_VARIANT_COUNT: usize = 10;

/// Official `Options_Tap_Inst` selector labels in CHUNITHM `JudgeSETapA..J` track order
/// (verified from `chu.acb` `se_touch_tap_jcritical_action` tracks `61..=70` & `chu.acf` `SelectorTable`).
pub const TAP_SE_SELECTOR_LABELS: [&str; TAP_SE_VARIANT_COUNT] = [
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

/// Retail CHUNITHM `PlayOption*Sound*TableRecord.bin` AISAC control values for steps `0..=10`.
/// Step `5` (`0.30`) is the cabinet default and evaluates to `1.00x` unity gain on `GraphTable[7..=13]`.
pub const DEFAULT_VOLUME_STEPS: [f32; 11] = [0.0, 0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.50, 0.60, 0.70];

/// CRI AtomEx AISAC control IDs from `chu.acf` `AisacControlIdTable`.
pub const AISAC_CTRL_COUNT_VOLUME: u16 = 1002;
#[expect(dead_code, reason = "documents CRI AISAC control ID 1003 (HeadphoneMasterVolume) in chu.acf")]
pub const AISAC_CTRL_HEADPHONE_VOLUME: u16 = 1003;
pub const AISAC_CTRL_GUIDE_VOLUME: u16 = 1005;
pub const AISAC_CTRL_TAP_VOLUME: u16 = 1006;
pub const AISAC_CTRL_EXTAP_VOLUME: u16 = 1007;
pub const AISAC_CTRL_HOLD_VOLUME: u16 = 1008;
pub const AISAC_CTRL_AIR_VOLUME: u16 = 1009;
pub const AISAC_CTRL_FLICK_VOLUME: u16 = 1010;
pub const AISAC_CTRL_SKILL_VOLUME: u16 = 1011;

/// Default retail DSP bus setting attached by `chusanApp.exe` (`0x00aaacc6`).
pub const DSP_BUS_SETTING_DEFAULT: &str = "DspBusSetting_0";
/// Retail headphone / Realtek Rear Speaker (Ch 4 & 5) DSP bus name in `chu.acf` & `chu.acb`.
pub const BUS_NAME_PHONE_1PASS: &str = "Phone_1pass";
/// CRI AtomEx `GraphTable.Type` value targeting `Phone_1pass` bus send in `chu.acf`.
pub const AISAC_GRAPH_TYPE_PHONE_1PASS: u8 = 11;

/// CRI AtomEx Category IDs from `chu.acf` `CategoryTable`.
pub const CAT_MUSIC: u32 = 0;
pub const CAT_BGM: u32 = 1;
pub const CAT_SE: u32 = 2;
pub const CAT_VOICE: u32 = 3;
pub const CAT_VOICE_SYSTEM: u32 = 4;
pub const CAT_SE_GAME: u32 = 8;
pub const CAT_LIMIT_TAP: u32 = 10;
pub const CAT_DUCKING_COUNT: u32 = 11;
pub const CAT_DUCKING_AIME: u32 = 12;
pub const CAT_VOL_GUIDE: u32 = 13;
pub const CAT_VOL_TAP: u32 = 14;
pub const CAT_VOL_EXTAP: u32 = 15;
pub const CAT_VOL_HOLD: u32 = 16;
pub const CAT_VOL_AIR: u32 = 17;
pub const CAT_VOL_FLICK: u32 = 18;
pub const CAT_VOL_SKILL: u32 = 19;
pub const CAT_LIMIT_HOLDSLIDE_CRIT: u32 = 22;

/// Live CHUNITHM SE mix settings (volume steps `0..=10` and `Options_Tap_Inst` selector `0..=9`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunithmMixConfig {
    pub vol_guide: u8,
    pub vol_tap: u8,
    pub vol_extap: u8,
    pub vol_slide: u8,
    pub vol_air: u8,
    pub vol_flick: u8,
    pub vol_skill: u8,
    pub tap_se_kind: u8,
    /// Levels the cues by perceived loudness for desktop listening (see `SeBalance`); off gives the
    /// arcade headphone mix exactly as `chu.acb` and `chu.acf` author it.
    pub pc_balance: bool,
}

impl Default for ChunithmMixConfig {
    fn default() -> Self {
        Self {
            vol_guide: 5,
            vol_tap: 5,
            vol_extap: 5,
            vol_slide: 5,
            vol_air: 5,
            vol_flick: 5,
            vol_skill: 5,
            tap_se_kind: 0,
            pc_balance: true,
        }
    }
}

impl ChunithmMixConfig {
    /// Converts a `0..=10` volume step into its CHUNITHM AISAC control value (`0.0..=0.70`).
    #[must_use]
    pub fn aisac_control_for_step(step: u8, steps: &[f32; 11]) -> f32 {
        steps[usize::from(step.min(10))]
    }

    /// Returns the `0..=10` step configured for a gameplay AISAC control ID, if mapped.
    #[must_use]
    pub const fn step_for_control_id(&self, control_id: u16) -> Option<u8> {
        match control_id {
            AISAC_CTRL_GUIDE_VOLUME => Some(self.vol_guide),
            AISAC_CTRL_TAP_VOLUME => Some(self.vol_tap),
            AISAC_CTRL_EXTAP_VOLUME => Some(self.vol_extap),
            AISAC_CTRL_HOLD_VOLUME => Some(self.vol_slide),
            AISAC_CTRL_AIR_VOLUME => Some(self.vol_air),
            AISAC_CTRL_FLICK_VOLUME => Some(self.vol_flick),
            AISAC_CTRL_SKILL_VOLUME => Some(self.vol_skill),
            _ => None,
        }
    }
}

/// One keyframe point on a CRI AtomEx AISAC `GraphTable` curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AisacGraphPoint {
    pub control: f32,
    pub dest_raw: u16,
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
    pub fn eval_raw(&self, control: f32) -> f32 {
        let Some(first) = self.points.first() else {
            return 10_000.0;
        };
        if self.points.len() == 1 || control <= first.control {
            return f32::from(first.dest_raw);
        }
        let Some(last) = self.points.last() else {
            return f32::from(first.dest_raw);
        };
        if control >= last.control {
            return f32::from(last.dest_raw);
        }
        for pair in self.points.windows(2) {
            let p0 = pair[0];
            let p1 = pair[1];
            if control >= p0.control && control <= p1.control {
                let span = p1.control - p0.control;
                if span <= 1e-6 {
                    return f32::from(p1.dest_raw);
                }
                let t = ((control - p0.control) / span).clamp(0.0, 1.0);
                let shaped = shape_cri_curve(t, p0.curve_type, p0.curve_strength);
                let y0 = f32::from(p0.dest_raw);
                let y1 = f32::from(p1.dest_raw);
                return y0 + (y1 - y0) * shaped;
            }
        }
        f32::from(last.dest_raw)
    }

    /// Evaluates a `Type == 1` (Volume) graph as a linear gain multiplier (`dest_raw / 10000.0`).
    #[must_use]
    pub fn eval_volume(&self, control: f32) -> f32 {
        (self.eval_raw(control) / 10_000.0).max(0.0)
    }
}

/// Applies CRI AtomEx curve shaping (`0` = linear, `1` = convex/fast-rise, `2` = concave/slow-rise).
fn shape_cri_curve(t: f32, curve_type: u8, strength: u8) -> f32 {
    let s = (f32::from(strength) / 100.0).clamp(0.0, 1.0);
    let exp = 1.0 + s * 2.0;
    match curve_type {
        1 => 1.0 - (1.0 - t).powf(exp),
        2 => t.powf(exp),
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
    /// Indices into `ChunithmAcf::global_aisacs` (stripped of the `0x8000` global flag).
    pub global_aisac_indices: Vec<usize>,
}

/// Automatic category ducking rule from `chu.acf` `ReactTable`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AcfReact {
    pub src_category: u32,
    pub dest_category: u32,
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
    pub num_buses: usize,
}

/// Parsed CRI AtomEx Configuration (`chu.acf`).
#[derive(Debug, Clone)]
pub struct ChunithmAcf {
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

impl ChunithmAcf {
    /// Loads and parses `App/data/sound/chu.acf` from a CHUNITHM game folder.
    #[must_use]
    pub fn load_from_dir(dir: &Path) -> Option<Self> {
        let path = resolve_data_file(dir, "sound/chu.acf")?;
        let bytes = std::fs::read(path).ok()?;
        Self::parse(&bytes)
    }

    /// Parses raw CRI `@UTF` bytes of `chu.acf`.
    #[expect(clippy::too_many_lines, reason = "parses all CRI @UTF tables in chu.acf in one pass")]
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let root_rows = parse_utf(bytes, 0)?;
        let root = root_rows.first()?;

        let mut aisac_controls = HashMap::new();
        if let Some(rows) = root.get("AisacControlIdTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                if let (Some(id), Some(name)) = (
                    r.get("AisacControlId").and_then(UtfVal::as_u32),
                    r.get("AisacControlName").and_then(UtfVal::as_str),
                ) {
                    aisac_controls.insert(id as u16, name.to_owned());
                }
            }
        }

        let mut global_names: HashMap<usize, String> = HashMap::new();
        if let Some(rows) = root.get("GlobalAisacNameTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                if let (Some(idx), Some(name)) = (
                    r.get("Index").and_then(UtfVal::as_u32),
                    r.get("Name").and_then(UtfVal::as_str),
                ) {
                    global_names.insert(idx as usize, name.to_owned());
                }
            }
        }

        let mut global_aisacs = Vec::new();
        if let Some(rows) = root.get("GlobalAisacTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for (idx, r) in rows.iter().enumerate() {
                let control_id = r.get("ControlId").and_then(UtfVal::as_u32).unwrap_or(0) as u16;
                let graph_indices = r
                    .get("GraphIndexes")
                    .and_then(UtfVal::as_bytes)
                    .map(|b| {
                        b.as_chunks::<2>()
                            .0
                            .iter()
                            .map(|&c| usize::from(u16::from_be_bytes(c)))
                            .collect()
                    })
                    .unwrap_or_default();
                let default_control_flag = r.get("DefaultControlFlag").and_then(UtfVal::as_u32).unwrap_or(0) != 0;
                let default_control = r.get("DefaultControl").and_then(UtfVal::as_f32).unwrap_or(0.0);
                global_aisacs.push(GlobalAisac {
                    name: global_names.remove(&idx).unwrap_or_default(),
                    control_id,
                    graph_indices,
                    default_control_flag,
                    default_control,
                });
            }
        }

        let mut graphs = Vec::new();
        if let Some(rows) = root.get("GraphTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                let graph_type = r.get("Type").and_then(UtfVal::as_u32).unwrap_or(0) as u8;
                let ctrl_bytes = r.get("Controls").and_then(UtfVal::as_bytes).unwrap_or(&[]);
                let dest_bytes = r.get("Destinations").and_then(UtfVal::as_bytes).unwrap_or(&[]);
                let curve_bytes = r.get("Curve").and_then(UtfVal::as_bytes).unwrap_or(&[]);
                let ctrls = ctrl_bytes.as_chunks::<4>().0;
                let dests = dest_bytes.as_chunks::<2>().0;
                let curves = curve_bytes.as_chunks::<2>().0;
                let count = ctrls.len().min(dests.len());
                let mut points = Vec::with_capacity(count);
                for i in 0..count {
                    let control = f32::from_be_bytes(ctrls[i]);
                    let dest_raw = u16::from_be_bytes(dests[i]);
                    let (curve_type, curve_strength) = curves.get(i).map_or((0, 100), |&c| (c[0], c[1]));
                    points.push(AisacGraphPoint { control, dest_raw, curve_type, curve_strength });
                }
                graphs.push(AisacGraph { graph_type, points });
            }
        }

        let cmd_rows = root
            .get("CommandTable")
            .and_then(UtfVal::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .unwrap_or_default();
        let parsed_cmds: Vec<(f32, Option<(u16, u16)>)> = cmd_rows
            .iter()
            .map(|r| parse_acf_command(r.get("Command").and_then(UtfVal::as_bytes).unwrap_or(&[])))
            .collect();

        let mut cat_names: HashMap<usize, String> = HashMap::new();
        if let Some(rows) = root.get("CategoryNameTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                if let (Some(idx), Some(name)) = (
                    r.get("Index").and_then(UtfVal::as_u32),
                    r.get("Name").and_then(UtfVal::as_str),
                ) {
                    cat_names.insert(idx as usize, name.to_owned());
                }
            }
        }

        let mut categories = Vec::new();
        if let Some(rows) = root.get("CategoryTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for (idx, r) in rows.iter().enumerate() {
                let id = r.get("Id").and_then(UtfVal::as_u32).unwrap_or(idx as u32);
                let group_index = r.get("GroupIndex").and_then(UtfVal::as_u32).unwrap_or(0) as u16;
                let cmd_idx = r.get("CommandIndex").and_then(UtfVal::as_u32).unwrap_or(65535) as usize;
                let (base_volume, cue_limit) = parsed_cmds.get(cmd_idx).copied().unwrap_or((1.0, None));
                let global_aisac_indices = r
                    .get("Aisacs")
                    .and_then(UtfVal::as_bytes)
                    .map(|b| {
                        b.as_chunks::<2>()
                            .0
                            .iter()
                            .filter_map(|&c| {
                                let raw = u16::from_be_bytes(c);
                                ((raw & 0x8000) != 0).then_some(usize::from(raw & 0x7FFF))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                categories.push(AcfCategory {
                    id,
                    name: cat_names.remove(&idx).unwrap_or_default(),
                    group_index,
                    base_volume,
                    cue_limit,
                    global_aisac_indices,
                });
            }
        }

        let mut reacts = Vec::new();
        if let Some(rows) = root.get("ReactTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                reacts.push(AcfReact {
                    src_category: r.get("Src").and_then(UtfVal::as_u32).unwrap_or(0),
                    dest_category: r.get("Dest").and_then(UtfVal::as_u32).unwrap_or(0),
                    decrement_ms: r.get("DecrementTime").and_then(UtfVal::as_u32).unwrap_or(0) as u16,
                    increment_ms: r.get("IncrementTime").and_then(UtfVal::as_u32).unwrap_or(0) as u16,
                    level: r.get("Level").and_then(UtfVal::as_f32).unwrap_or(1.0).clamp(0.0, 1.0),
                    hold_type: r.get("HoldType").and_then(UtfVal::as_u32).unwrap_or(0) as u8,
                    hold_ms: r.get("HoldTime").and_then(UtfVal::as_u32).unwrap_or(0) as u16,
                });
            }
        }

        let string_values: Vec<String> = root
            .get("StringValueTable")
            .and_then(UtfVal::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .map(|rows| {
                rows.into_iter()
                    .map(|r| r.get("StringValue").and_then(UtfVal::as_str).unwrap_or("").to_owned())
                    .collect()
            })
            .unwrap_or_default();

        let mut selectors = Vec::new();
        if let Some(rows) = root.get("SelectorTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                let name = r.get("Name").and_then(UtfVal::as_str).unwrap_or("").to_owned();
                let start = r.get("LabelStartIndex").and_then(UtfVal::as_u32).unwrap_or(0) as usize;
                let count = r.get("NumLabels").and_then(UtfVal::as_u32).unwrap_or(0) as usize;
                let end = start.saturating_add(count).min(string_values.len());
                let labels = if start <= end { string_values[start..end].to_vec() } else { Vec::new() };
                selectors.push(AcfSelector { name, labels });
            }
        }

        let bus_names: Vec<String> = root
            .get("BusNameTable")
            .and_then(UtfVal::as_bytes)
            .and_then(|b| parse_utf(b, 0))
            .map(|rows| {
                rows.into_iter()
                    .map(|r| r.get("StringValue").and_then(UtfVal::as_str).unwrap_or("").to_owned())
                    .collect()
            })
            .unwrap_or_default();

        let mut bus_send_graph_types = HashMap::new();
        if let Some(list_bytes) = root.get("BusNameIndexListForAisacGraphType").and_then(UtfVal::as_bytes) {
            for (slot, &chunk) in list_bytes.as_chunks::<2>().0.iter().enumerate() {
                let name_idx = usize::from(u16::from_be_bytes(chunk));
                if let Some(name) = bus_names.get(name_idx)
                    && !name.is_empty()
                    && let Ok(gtype) = u8::try_from(7 + slot)
                {
                    bus_send_graph_types.insert(name.clone(), gtype);
                }
            }
        }

        let mut dsp_settings = Vec::new();
        if let Some(rows) = root.get("DspSettingTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                let name = r.get("Name").and_then(UtfVal::as_str).unwrap_or("").to_owned();
                let start_index = r.get("StartIndex").and_then(UtfVal::as_u32).unwrap_or(0) as usize;
                let num_buses = r.get("NumBuses").and_then(UtfVal::as_u32).unwrap_or(0) as usize;
                dsp_settings.push(AcfDspSetting { name, start_index, num_buses });
            }
        }

        let mut buses = Vec::new();
        if let Some(rows) = root.get("BusTable").and_then(UtfVal::as_bytes).and_then(|b| parse_utf(b, 0)) {
            for r in rows {
                let bus_no = r.get("BusNo").and_then(UtfVal::as_u32).unwrap_or(0) as u16;
                let volume = r.get("Volume").and_then(UtfVal::as_f32).unwrap_or(1.0);
                let name_idx = r.get("BusNameIndex").and_then(UtfVal::as_u32).unwrap_or(0) as usize;
                let name = bus_names.get(name_idx).cloned().unwrap_or_default();
                buses.push(AcfBus { bus_no, name, volume });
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
            .and_then(|s| self.buses.get(s.start_index..s.start_index.saturating_add(s.num_buses)))
            .unwrap_or(&self.buses);
        slice
            .iter()
            .find(|b| b.name == BUS_NAME_PHONE_1PASS)
            .map_or(0.5, |b| b.volume)
    }

    /// Evaluates the static retail headphone (`Phone_1pass`, Ch 4/5 Rear Speaker) category gain
    /// multiplier for a cue belonging to `cat_ids`, relative to `Cat[0] Music = 1.00`.
    ///
    /// Combines:
    /// - Every category's `Op 87` base volume (`Cat[8] SE_Game = 0.75`, `Cat[3] Voice = 1.20`).
    /// - Every default-control GlobalAISAC (`default_control_flag == true`) attached to those
    ///   categories whose graph targets `Phone_1pass` (`Type == 11`, i.e., `HeadphoneMasterVolume`
    ///   `= 0.70` on `Cat[2] SE` and `Cat[3] Voice`, absent on `Cat[0] Music` and `Cat[1] BGM`).
    #[must_use]
    pub fn eval_phone_category_gain(&self, cat_ids: &[u32]) -> f32 {
        let phone_gtype = self.phone_1pass_graph_type();
        let mut gain = 1.0_f32;
        for &cid in cat_ids {
            let Some(cat) = self.category_by_id(cid) else { continue };
            gain *= cat.base_volume;
            for &gidx in &cat.global_aisac_indices {
                let Some(ga) = self.global_aisacs.get(gidx) else { continue };
                if !ga.default_control_flag {
                    continue;
                }
                for &gi in &ga.graph_indices {
                    if let Some(g) = self.graphs.get(gi)
                        && g.graph_type == phone_gtype
                    {
                        gain *= g.eval_volume(ga.default_control);
                    }
                }
            }
        }
        gain
    }

    /// Evaluates the combined volume multiplier across all `Type == 1` graphs of `GlobalAisac[global_idx]`.
    #[must_use]
    pub fn eval_global_aisac_volume(&self, global_idx: usize, control_val: f32) -> f32 {
        let Some(ga) = self.global_aisacs.get(global_idx) else {
            return 1.0;
        };
        let mut gain = 1.0_f32;
        for &gi in &ga.graph_indices {
            if let Some(g) = self.graphs.get(gi)
                && g.graph_type == 1
            {
                gain *= g.eval_volume(control_val);
            }
        }
        gain
    }

    /// Evaluates the volume multiplier for a given AISAC `control_id` (e.g. `1006 = TapVolume`).
    #[must_use]
    pub fn eval_control_volume(&self, control_id: u16, control_val: f32) -> f32 {
        let mut gain = 1.0_f32;
        for (idx, ga) in self.global_aisacs.iter().enumerate() {
            if ga.control_id == control_id {
                gain *= self.eval_global_aisac_volume(idx, control_val);
            }
        }
        gain
    }

    /// Evaluates the combined gameplay volume-option AISAC gain for a cue belonging to `cat_ids`.
    /// Returns `None` if none of the cue's categories attach a gameplay volume-option AISAC.
    #[must_use]
    pub fn eval_categories_aisac_gain(
        &self,
        cat_ids: &[u32],
        mix: &ChunithmMixConfig,
        steps: &[f32; 11],
    ) -> Option<f32> {
        let mut matched = false;
        let mut gain = 1.0_f32;
        for &cid in cat_ids {
            let Some(cat) = self.category_by_id(cid) else { continue };
            for &gidx in &cat.global_aisac_indices {
                let Some(ga) = self.global_aisacs.get(gidx) else { continue };
                if let Some(step) = mix.step_for_control_id(ga.control_id) {
                    let ctrl = ChunithmMixConfig::aisac_control_for_step(step, steps);
                    gain *= self.eval_global_aisac_volume(gidx, ctrl);
                    matched = true;
                }
            }
        }
        matched.then_some(gain)
    }

    /// Returns the strictest `Op 73` category cue limit among `cat_ids`, if any.
    #[must_use]
    pub fn category_cue_limit(&self, cat_ids: &[u32]) -> Option<u16> {
        cat_ids
            .iter()
            .filter_map(|&cid| self.category_by_id(cid)?.cue_limit.map(|(limit, _)| limit))
            .min()
    }

    /// Iterates all `ReactTable` ducking rules triggered by `src_cat_id`.
    pub fn reacts_for_src(&self, src_cat_id: u32) -> impl Iterator<Item = &AcfReact> {
        self.reacts.iter().filter(move |r| r.src_category == src_cat_id && r.level < 0.999)
    }
}

fn parse_acf_command(cmd: &[u8]) -> (f32, Option<(u16, u16)>) {
    let mut vol = 1.0_f32;
    let mut cue_limit = None;
    let mut pos = 0;
    while pos + 3 <= cmd.len() {
        let op = read_be_u16(cmd, pos);
        let sz = usize::from(cmd[pos + 2]);
        let end = pos.saturating_add(3 + sz);
        if end > cmd.len() {
            break;
        }
        match op {
            87 if sz == 2 => {
                vol *= f32::from(read_be_u16(cmd, pos + 3)) / 100.0;
            }
            73 if sz == 4 => {
                let limit = read_be_u16(cmd, pos + 3);
                let group = read_be_u16(cmd, pos + 5);
                cue_limit = Some((limit, group));
            }
            _ => {}
        }
        pos = end;
    }
    (vol, cue_limit)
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
pub struct PlayOptionTapSeRecord {
    pub id: u32,
    pub name: String,
    pub label: String,
}

/// Parsed CHUNITHM `App/data/db/Sound*TableRecord.bin` and `PlayOption*Sound*TableRecord.bin` tables.
#[derive(Debug, Clone)]
pub struct ChunithmSoundTables {
    pub aisacs: Vec<SoundAisacRecord>,
    pub channels: Vec<SoundChRecord>,
    pub cue_sheets: Vec<SoundCueSheetRecord>,
    pub cue_labels: Vec<SoundCueLabelRecord>,
    pub cue0: HashMap<String, SoundCueRecord>,
    pub cue1: HashMap<String, SoundCueRecord>,
    pub volume_steps: [f32; 11],
    pub tap_se_options: Vec<PlayOptionTapSeRecord>,
}

impl ChunithmSoundTables {
    /// Loads all CHUNITHM sound lookup tables from `App/data/db/`.
    #[must_use]
    pub fn load_from_dir(dir: &Path) -> Option<Self> {
        let cue0_bytes = resolve_data_file(dir, "db/SoundCue0TableRecord.bin").and_then(|p| std::fs::read(p).ok())?;
        let cue0_rows = parse_sound_cue_table(&cue0_bytes)?;
        let cue0: HashMap<String, SoundCueRecord> =
            cue0_rows.into_iter().map(|r| (r.name.clone(), r)).collect();

        let cue1: HashMap<String, SoundCueRecord> = resolve_data_file(dir, "db/SoundCue1TableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_sound_cue_table(&b))
            .map(|rows| rows.into_iter().map(|r| (r.name.clone(), r)).collect())
            .unwrap_or_default();

        let aisacs = resolve_data_file(dir, "db/SoundAisacTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_id_name_label_table(&b))
            .map(|rows| {
                rows.into_iter()
                    .map(|(id, name, label)| SoundAisacRecord { id, name, label })
                    .collect()
            })
            .unwrap_or_default();

        let channels = resolve_data_file(dir, "db/SoundChTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_sound_ch_table(&b))
            .unwrap_or_default();

        let cue_sheets = resolve_data_file(dir, "db/SoundCueSheetTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_id_name_label_table(&b))
            .map(|rows| {
                rows.into_iter()
                    .map(|(id, name, label)| SoundCueSheetRecord { id, name, label })
                    .collect()
            })
            .unwrap_or_default();

        let cue_labels = resolve_data_file(dir, "db/SoundCueLabelTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_id_name_label_table(&b))
            .map(|rows| {
                rows.into_iter()
                    .map(|(id, name, label)| SoundCueLabelRecord { id, name, label })
                    .collect()
            })
            .unwrap_or_default();

        let volume_steps = resolve_data_file(dir, "db/PlayOptionGuideSoundTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_play_option_volume_steps(&b))
            .unwrap_or(DEFAULT_VOLUME_STEPS);

        let tap_se_options = resolve_data_file(dir, "db/PlayOptionJudgeSeTapTableRecord.bin")
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| parse_play_option_tap_se_table(&b))
            .unwrap_or_default();

        Some(Self { aisacs, channels, cue_sheets, cue_labels, cue0, cue1, volume_steps, tap_se_options })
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

pub(crate) fn resolve_data_file(input: &Path, rel: &str) -> Option<PathBuf> {
    if input.as_os_str().is_empty() {
        return None;
    }
    let candidates = [input.join("App/data").join(rel), input.join("data").join(rel), input.join(rel)];
    candidates.into_iter().find(|p| p.is_file())
}

struct BinReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> BinReader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn read_u32(&mut self) -> Option<u32> {
        let b = self.buf.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i32(&mut self) -> Option<i32> {
        let b = self.buf.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_f64(&mut self) -> Option<f64> {
        let b = self.buf.get(self.pos..self.pos + 8)?;
        self.pos += 8;
        Some(f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    fn read_str(&mut self) -> Option<String> {
        let len = self.read_u32()? as usize;
        let bytes = self.buf.get(self.pos..self.pos + len)?;
        self.pos += len;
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
        let name = r.read_str()?;
        let label = r.read_str()?;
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
        let name = r.read_str()?;
        let label = r.read_str()?;
        let is_stream_bgm = r.read_u32()? != 0;
        let is_play_music = r.read_u32()? != 0;
        let is_loop = r.read_u32()? != 0;
        out.push(SoundChRecord { id, name, label, is_stream_bgm, is_play_music, is_loop });
    }
    Some(out)
}

fn parse_sound_cue_table(bytes: &[u8]) -> Option<Vec<SoundCueRecord>> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = r.read_u32()?;
        let name = r.read_str()?;
        let label = r.read_str()?;
        let cue_id = r.read_i32()?;
        let flags = r.read_u32()?;
        let comment = r.read_str()?;
        out.push(SoundCueRecord { id, name, label, cue_id, flags, comment });
    }
    Some(out)
}

fn parse_play_option_volume_steps(bytes: &[u8]) -> Option<[f32; 11]> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut steps = DEFAULT_VOLUME_STEPS;
    let mut filled = 0usize;
    for _ in 0..count {
        let id = r.read_u32()? as usize;
        let _name = r.read_str()?;
        let _label = r.read_str()?;
        let val = r.read_f64()?;
        for _ in 0..5 {
            let _ = r.read_u32()?;
        }
        if id < 11 {
            #[expect(clippy::cast_possible_truncation, reason = "AISAC control in 0.0..=1.0")]
            {
                steps[id] = val as f32;
            }
            filled += 1;
        }
    }
    (filled == 11).then_some(steps)
}

fn parse_play_option_tap_se_table(bytes: &[u8]) -> Option<Vec<PlayOptionTapSeRecord>> {
    let mut r = BinReader::new(bytes);
    let count = r.read_u32()? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let id = r.read_u32()?;
        let name = r.read_str()?;
        let label = r.read_str()?;
        for _ in 0..5 {
            let _ = r.read_u32()?;
        }
        out.push(PlayOptionTapSeRecord { id, name, label });
    }
    Some(out)
}

/// Parses `Op 65` category IDs (`u32` big-endian list) from a `SeqCommandTable` command buffer.
#[must_use]
pub(crate) fn parse_seq_categories(cmd: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos + 3 <= cmd.len() {
        let op = read_be_u16(cmd, pos);
        let sz = usize::from(cmd[pos + 2]);
        let end = pos.saturating_add(3 + sz);
        if end > cmd.len() {
            break;
        }
        if op == 65 {
            for &chunk in cmd[pos + 3..end].as_chunks::<4>().0 {
                out.push(u32::from_be_bytes(chunk));
            }
        }
        pos = end;
    }
    out
}

/// Parses `Op 100` (`SelectorLabel`) `(selector_str_idx, label_str_idx)` pairs from a `TrackCommandTable` buffer.
#[must_use]
pub(crate) fn parse_track_selector_label(cmd: &[u8]) -> Option<(usize, usize)> {
    let mut pos = 0;
    while pos + 3 <= cmd.len() {
        let op = read_be_u16(cmd, pos);
        let sz = usize::from(cmd[pos + 2]);
        let end = pos.saturating_add(3 + sz);
        if end > cmd.len() {
            break;
        }
        if op == 100 && sz >= 4 {
            let sel_idx = usize::from(read_be_u16(cmd, pos + 3));
            let lbl_idx = usize::from(read_be_u16(cmd, pos + 5));
            return Some((sel_idx, lbl_idx));
        }
        pos = end;
    }
    None
}

/// Parses `Op 79` (`CueLimit`) from a `SeqCommandTable` command buffer, if present.
#[must_use]
pub(crate) fn parse_seq_cue_limit(cmd: &[u8]) -> Option<u16> {
    let mut pos = 0;
    while pos + 3 <= cmd.len() {
        let op = read_be_u16(cmd, pos);
        let sz = usize::from(cmd[pos + 2]);
        let end = pos.saturating_add(3 + sz);
        if end > cmd.len() {
            break;
        }
        if op == 79 && sz >= 2 {
            return Some(read_be_u16(cmd, pos + 3));
        }
        pos = end;
    }
    let _ = read_be_u32;
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_chu_acf_and_evaluates_aisac_curves() {
        let dir = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        if !dir.join("App/data/sound/chu.acf").is_file() {
            return;
        }
        let acf = ChunithmAcf::load_from_dir(dir).expect("chu.acf parses");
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
        assert!((acf.eval_phone_category_gain(&[CAT_MUSIC]) - 1.00).abs() < 1e-4);
        assert!((acf.eval_phone_category_gain(&[CAT_BGM]) - 1.00).abs() < 1e-4);
        assert!((acf.eval_phone_category_gain(&[CAT_SE, CAT_SE_GAME, CAT_VOL_TAP]) - 0.525).abs() < 1e-4);
        assert!((acf.eval_phone_category_gain(&[CAT_SE, 7]) - 0.70).abs() < 1e-4);
        assert!((acf.eval_phone_category_gain(&[CAT_VOICE, CAT_VOICE_SYSTEM]) - 0.84).abs() < 1e-4);

        // Verify Options_Tap_Inst selector labels
        let tap_sel = acf.selector_by_name("Options_Tap_Inst").expect("Options_Tap_Inst selector");
        assert_eq!(tap_sel.labels.len(), 11);
        assert!(tap_sel.labels.iter().any(|l| l == "Default"));
        assert!(tap_sel.labels.iter().any(|l| l == "maimai"));
        assert!(tap_sel.labels.iter().any(|l| l == "Ongeki"));

        // Verify exact GraphTable volume curve evaluations on GuideVolume (1005) & TapVolume (1006)
        assert!((acf.eval_control_volume(AISAC_CTRL_GUIDE_VOLUME, 0.0) - 0.0).abs() < 1e-4);
        assert!((acf.eval_control_volume(AISAC_CTRL_GUIDE_VOLUME, 0.1) - 0.40).abs() < 1e-4);
        assert!((acf.eval_control_volume(AISAC_CTRL_GUIDE_VOLUME, 0.2) - 0.70).abs() < 1e-4);
        assert!((acf.eval_control_volume(AISAC_CTRL_GUIDE_VOLUME, 0.3) - 1.00).abs() < 1e-4);
        assert!((acf.eval_control_volume(AISAC_CTRL_GUIDE_VOLUME, 0.5) - 1.35).abs() < 1e-4);
        assert!((acf.eval_control_volume(AISAC_CTRL_GUIDE_VOLUME, 0.7) - 1.55).abs() < 1e-4);
        assert!((acf.eval_control_volume(AISAC_CTRL_TAP_VOLUME, 0.3) - 0.996).abs() < 1e-4);

        // Verify category commands (Op 87 volume & Op 73 cue limit)
        let voice = acf.category_by_id(CAT_VOICE).expect("Voice category");
        assert_eq!(voice.name, "Voice");
        assert!((voice.base_volume - 1.20).abs() < 1e-4);
        let se_game = acf.category_by_id(CAT_SE_GAME).expect("SE_Game category");
        assert!((se_game.base_volume - 0.75).abs() < 1e-4);
        assert_eq!(acf.category_cue_limit(&[CAT_VOICE, CAT_VOICE_SYSTEM]), Some(1));

        // Verify ReactTable ducking rules (Voice -> BGM 0.80, Voice -> SE 0.90, Ducking_Count -> BGM 0.65)
        let voice_reacts: Vec<_> = acf.reacts_for_src(CAT_VOICE).collect();
        assert_eq!(voice_reacts.len(), 2);
        assert!(voice_reacts.iter().any(|r| r.dest_category == CAT_BGM && (r.level - 0.80).abs() < 1e-4));
        assert!(voice_reacts.iter().any(|r| r.dest_category == CAT_SE && (r.level - 0.90).abs() < 1e-4));
        let count_react = acf.reacts_for_src(CAT_DUCKING_COUNT).next().expect("Ducking_Count react");
        assert_eq!(count_react.dest_category, CAT_BGM);
        assert!((count_react.level - 0.65).abs() < 1e-4);
        assert_eq!(count_react.hold_ms, 150);

        // Verify category-based AISAC evaluation using retail volume step table
        let mix = ChunithmMixConfig::default(); // all step 5 -> 0.30
        let tap_gain = acf
            .eval_categories_aisac_gain(&[CAT_SE, CAT_SE_GAME, CAT_VOL_TAP, CAT_LIMIT_TAP], &mix, &DEFAULT_VOLUME_STEPS)
            .expect("Tap category evaluates AISAC");
        assert!((tap_gain - 0.996).abs() < 1e-4);
    }

    #[test]
    fn parses_real_sound_db_tables() {
        let dir = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        if !dir.join("App/data/db/SoundCue0TableRecord.bin").is_file() {
            return;
        }
        let tbl = ChunithmSoundTables::load_from_dir(dir).expect("sound tables parse");
        assert_eq!(tbl.aisacs.len(), 13);
        assert_eq!(tbl.channels.len(), 51);
        assert_eq!(tbl.cue_sheets.len(), 6);
        assert_eq!(tbl.cue_labels.len(), 11);
        assert_eq!(tbl.cue0.len(), 940);
        assert_eq!(tbl.cue1.len(), 87);
        assert_eq!(tbl.tap_se_options.len(), 10);

        assert_eq!(tbl.cue0_id("CHU_SE_TOUCH_ANSWER"), Some(44));
        assert_eq!(tbl.cue0_id("CHU_SE_TOUCH_TAP_JCRITICAL_ACTION"), Some(54));
        assert_eq!(tbl.cue0_id("CHU_SE_AIR_CUT_BREAK"), Some(578));
        assert_eq!(tbl.cue0_id("CHU_BGM_RESULT"), Some(185));
        assert_eq!(tbl.cue1_id("SYSTEMVOICE0001_0001"), Some(1));
        assert_eq!(tbl.cue1_id("SYSTEMVOICE0001_0024"), Some(24));

        // Verify retail non-linear volume step curve from PlayOptionGuideSoundTableRecord.bin
        assert!((tbl.volume_steps[0] - 0.0).abs() < 1e-5);
        assert!((tbl.volume_steps[1] - 0.10).abs() < 1e-5);
        assert!((tbl.volume_steps[5] - 0.30).abs() < 1e-5);
        assert!((tbl.volume_steps[10] - 0.70).abs() < 1e-5);
    }
}
