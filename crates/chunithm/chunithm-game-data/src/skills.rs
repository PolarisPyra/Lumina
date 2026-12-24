//! Skills of `A000/skill` and their gauge, judgment and death penalty rules.

use std::collections::BTreeMap;
use std::path::Path;

use crate::xml::{extract_nested_tag, extract_tag, parse_trailing_u32, read_xml_prefix, unescape_xml};

/// The values of [`SkillGaugeAssistRule::scene`] (`scene` of `Skill.xml`).
pub mod assist_scene {
    pub const GAMEPLAY: u8 = 0;
    pub const SONG_END: u8 = 3;
}

/// The values of [`SkillGaugeAssistRule::judge_range`] (`notesJudgeResultRange`).
pub mod judge_range {
    pub const ANY: u8 = 0;
    pub const AT_OR_ABOVE: u8 = 1;
    pub const AT_OR_BELOW: u8 = 3;
}

/// Judgment tiers of the skill rules.
pub mod judge_tier {
    pub const ANY: u8 = 0;
    pub const JUSTICE_CRITICAL: u8 = 1;
    pub const JUSTICE: u8 = 2;
    pub const ATTACK: u8 = 3;
    pub const MISS: u8 = 4;
}

/// `SkillSubstanceData/type`: which rule block of the substance is in use.
mod substance_type {
    pub(super) const GAUGE_ASSIST: u32 = 0;
    pub(super) const DEATH_PENALTY: u32 = 3;
    pub(super) const CHANGE_JUDGE_TIMING: u32 = 4;
}

/// Numbers of the player skills this crate knows by name (`skill104000` and so on).
pub(crate) mod skill_number {
    pub(crate) const BOOST: u32 = 104_000;
    pub(crate) const COMBO: u32 = 104_001;
    pub(crate) const HARD: u32 = 104_003;
    pub(crate) const BRAVE: u32 = 104_005;
    pub(crate) const ABSOLUTE: u32 = 104_006;
    pub(crate) const CATASTROPHY: u32 = 104_007;
    pub(crate) const UNLIMITED: u32 = 100_010;
    pub(crate) const UNLIMITED_HARD: u32 = 100_011;
    pub(crate) const CAMPAIGN: u32 = 100_013;
}

/// Icons of the same skills inside `CHU_UI_SkillData_00.dds` ([`SkillEntry::crop_index`]).
pub(crate) mod skill_crop {
    pub(crate) const BOOST: i32 = 3;
    pub(crate) const COMBO: i32 = 4;
    pub(crate) const HARD: i32 = 6;
    pub(crate) const ABSOLUTE: i32 = 9;
    pub(crate) const CATASTROPHY: i32 = 10;
    pub(crate) const UNLIMITED: i32 = 11;
    pub(crate) const UNLIMITED_HARD: i32 = 12;
    pub(crate) const CAMPAIGN: i32 = 14;
    pub(crate) const BRAVE: i32 = 16;
}

/// `preconditionB/targetType` of a rule that depends on the score.
const SCORE_TARGET_TYPE: u32 = 12;
/// `preconditionB/expressionType` that asks for exactly the target score.
const EXACT_MATCH_EXPRESSION: u32 = 2;
/// `Skill.xml` stores gauge points and percentages in hundredths.
const HUNDREDTHS_PER_UNIT: f64 = 100.0;
/// The last crop of `PAT_version`.
const MAX_SKILL_VERSION: i32 = 6;
/// How much of a skill's `infoTxtFile` is read; only its first line is used.
const DESCRIPTION_PREFIX_BYTES: usize = 4096;
/// Lengths of `<id>` and `</id>`.
const ID_OPEN_TAG_LENGTH: usize = 4;
const ID_CLOSE_TAG_LENGTH: usize = 5;
/// Parsed `gaugeAssist` rule from `SkillSubstanceData` (`type == 0`).
#[derive(Debug, Clone)]
pub struct SkillGaugeAssistRule {
    /// `0` = during gameplay (`scene == 0`), `3` = song end (`scene == 3`).
    pub scene: u8,
    /// Trigger every `combo_number` combo if `> 0`.
    pub combo_number: u32,
    /// `1` = at-or-above `judge_tier`, `3` = at-or-below `judge_tier`, `0` = any / scene trigger.
    pub judge_range: u8,
    /// Minimum/maximum judgment tier (`1`=JC, `2`=Justice, `3`=Attack, `4`=Miss, `0`=any).
    pub judge_tier: u8,
    /// Optional score precondition (`targetType == 12`): `(min_score, exact_match)`.
    pub score_condition: Option<(u32, bool)>,
    /// Flat gauge points added (can be negative, e.g. `-3000` penalty or `+22.5` per JC or `+3500` per 100 combo).
    /// Stored in raw `Skill.xml` hundredths (`valueAddGauge`: `2250` -> `22.50`, `350000` or `3500` -> checked at parse).
    pub value_add_gauge: f64,
    /// Multiplicative gauge gain rate boost in percent (`rateAddGauge`: `17500` -> `175.0%` = `1.75x`, `0` = none).
    pub rate_add_percent: f64,
}

/// Parsed `deathPenalty` rule from `SkillSubstanceData` (`type == 3`).
#[derive(Debug, Clone, Copy)]
pub struct SkillDeathPenaltyRule {
    /// Minimum judgment tier that deducts 1 life (`4` = MISS/Guilty only, `2` = JUSTICE or below, `3` = ATTACK or below).
    pub min_bad_tier: u8,
    /// Maximum allowed bad hits before forced Track Fail (`countNum`).
    pub max_count: u32,
}

/// Complete parsed gameplay mechanics for a CHUNITHM skill from `Skill.xml`.
#[derive(Debug, Clone, Default)]
pub struct SkillRules {
    pub gauge_assists: Vec<SkillGaugeAssistRule>,
    pub death_penalty: Option<SkillDeathPenaltyRule>,
    /// The `iniFile` whose judgment timing replaces `JudgeTiming.ini` (`changeJudgeIni`).
    pub judge_timing: Option<u32>,
}

/// One discovered CHUNITHM skill from `skill/skill*/Skill.xml` + `infoTxtFile`.
#[derive(Debug, Clone)]
pub struct SkillEntry {
    pub id: String,
    pub number: u32,
    pub name: String,
    /// Crop index inside `CHU_UI_SkillData_00.dds` (`None` hides the skill icon & skips cut-in).
    pub crop_index: Option<i32>,
    /// `PAT_version` crop index (`0..=6`; `0` is blank transparent).
    pub skill_version: i32,
    /// Whether the skill displays the limit-counter frame (`DIS_PAT_skill_limit`).
    pub use_limit: bool,
    /// Limit count shown in `DIS_NUM_limit` (`0` with `use_limit == true` displays `DIS_infinity`).
    pub use_number: u32,
    /// Raw CHUNITHM skill description (level 1 line from `infoTxtFile`, preserving `$c[RRGGBBAA]...$c` & `$n`).
    pub detail_text: String,
    /// Parsed `SkillSubstanceData` gameplay mechanics (`gaugeAssist`, `deathPenalty`).
    pub rules: SkillRules,
}

fn parse_judge_tier_string(s: &str) -> u8 {
    match s.trim() {
        "JusticeCritical" => judge_tier::JUSTICE_CRITICAL,
        "Justice" => judge_tier::JUSTICE,
        "Attack" => judge_tier::ATTACK,
        "Guilty" | "Miss" => judge_tier::MISS,
        _ => judge_tier::ANY,
    }
}

fn parse_skill_rules(xml: &str) -> SkillRules {
    let mut rules = SkillRules::default();
    let Some(substances_block) = extract_tag(xml, "substances") else {
        return rules;
    };
    let mut rest = substances_block;
    while let Some(open) = rest.find("<SkillSubstanceData>") {
        let after = &rest[open + "<SkillSubstanceData>".len()..];
        let Some(close) = after.find("</SkillSubstanceData>") else { break };
        let block = &after[..close];
        rest = &after[close + "</SkillSubstanceData>".len()..];
        let sub_type = extract_tag(block, "type").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        match sub_type {
            substance_type::GAUGE_ASSIST => {
                if let Some(gauge_assist_block) = extract_tag(block, "gaugeAssist") {
                    let timing = extract_tag(gauge_assist_block, "timing").unwrap_or("");
                    let scene = extract_tag(timing, "scene").and_then(|s| s.parse::<u8>().ok()).unwrap_or(assist_scene::GAMEPLAY);
                    let combo_number = extract_tag(timing, "comboNum").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    let judge_range = extract_tag(timing, "notesJudgeResultRange")
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(judge_range::ANY);
                    let judge_tier = extract_nested_tag(timing, "notesJudgeResultID", "str")
                        .map_or(judge_tier::ANY, parse_judge_tier_string);
                    let score_condition = extract_tag(gauge_assist_block, "preconditionB").and_then(|pb| {
                        if extract_tag(pb, "use") != Some("true") {
                            return None;
                        }
                        let target_type = extract_tag(pb, "targetType").and_then(|s| s.parse::<u32>().ok())?;
                        if target_type != SCORE_TARGET_TYPE {
                            return None;
                        }
                        let target_number = extract_tag(pb, "targetNum").and_then(|s| s.parse::<u32>().ok())?;
                        let expression = extract_tag(pb, "expressionType").and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
                        Some((target_number, expression == EXACT_MATCH_EXPRESSION))
                    });
                    // In CHUNITHM `Skill.xml`, `rateAddGauge` is in 0.01% (`17500` -> `175.0%`),
                    // and `valueAddGauge` is in 0.01 gauge points (`2250` -> `+22.50`, `350000` -> `+3500.0`).
                    let raw_value = extract_tag(gauge_assist_block, "valueAddGauge")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0);
                    let raw_rate = extract_tag(gauge_assist_block, "rateAddGauge")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0);
                    if raw_value.abs() > 0.0 || raw_rate.abs() > 0.0 {
                        rules.gauge_assists.push(SkillGaugeAssistRule {
                            scene,
                            combo_number,
                            judge_range,
                            judge_tier,
                            score_condition,
                            value_add_gauge: raw_value / HUNDREDTHS_PER_UNIT,
                            rate_add_percent: raw_rate / HUNDREDTHS_PER_UNIT,
                        });
                    }
                }
            }
            substance_type::DEATH_PENALTY => {
                if let Some(death_penalty_block) = extract_tag(block, "deathPenalty") {
                    let count_number = extract_tag(death_penalty_block, "countNum").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    let tier = extract_nested_tag(death_penalty_block, "notesJudgeResultID", "str")
                        .map_or(judge_tier::MISS, parse_judge_tier_string);
                    if count_number > 0 && tier > 0 {
                        rules.death_penalty = Some(SkillDeathPenaltyRule {
                            min_bad_tier: tier,
                            max_count: count_number,
                        });
                    }
                }
            }
            substance_type::CHANGE_JUDGE_TIMING => {
                rules.judge_timing = extract_tag(block, "changeJudgeIni")
                    .and_then(|change| extract_nested_tag(change, "iniFileName", "id"))
                    .and_then(|id| id.parse().ok());
            }
            _ => {}
        }
    }
    rules
}

pub(crate) fn scan_skills(pack: &Path, out: &mut BTreeMap<u32, SkillEntry>) {
    let directory = pack.join("skill");
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(item_directory.join("Skill.xml")) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let number = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let category_id = extract_nested_tag(&xml, "category", "id")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        // Keep `skill000000` ("スキルなし") and real selectable player skills (`category_id > 0`).
        // Internal Linked VERSE / Course skills have `category_id == 0` and are not player skills.
        if number != 0 && category_id <= 0 {
            continue;
        }
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let skill_version = extract_tag(&xml, "skillVersion")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0)
            .clamp(0, MAX_SKILL_VERSION);
        let use_limit = extract_tag(&xml, "useLimit") == Some("true");
        let use_number = extract_tag(&xml, "useNum")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let detail_text = extract_nested_tag(&xml, "infoTxtFile", "path")
            .filter(|s| !s.is_empty())
            .and_then(|relative| read_xml_prefix(&item_directory.join(relative), DESCRIPTION_PREFIX_BYTES))
            .and_then(|text| {
                text.lines()
                    .map(|l| l.trim_start_matches('\u{feff}').trim())
                    .find(|l| !l.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        let crop_index = (number != 0 && category_id > 0).then_some(category_id);
        let rules = parse_skill_rules(&xml);
        out.insert(
            number,
            SkillEntry {
                id: id.to_owned(),
                number,
                name,
                crop_index,
                skill_version,
                use_limit,
                use_number,
                detail_text,
                rules,
            },
        );
    }
}

pub(crate) fn read_skill_sort_order(pack: &Path) -> Option<Vec<u32>> {
    let xml = std::fs::read_to_string(pack.join("skill/SkillSort.xml")).ok()?;
    let block = extract_tag(&xml, "SortList")?;
    let mut order = Vec::new();
    let mut rest = block;
    while let Some(open) = rest.find("<id>") {
        let after = &rest[open + ID_OPEN_TAG_LENGTH..];
        let Some(close) = after.find("</id>") else { break };
        if let Ok(id) = after[..close].trim().parse::<u32>() {
            order.push(id);
        }
        rest = &after[close + ID_CLOSE_TAG_LENGTH..];
    }
    (!order.is_empty()).then_some(order)
}

pub(crate) fn default_skill_catalog() -> Vec<SkillEntry> {
    let make = |id: &str,
              number: u32,
              name: &str,
              crop_index: Option<i32>,
              version: i32,
              limit: bool,
              count: u32,
              detail: &str,
              rules: SkillRules| {
        SkillEntry {
            id: id.into(),
            number,
            name: name.into(),
            crop_index,
            skill_version: version,
            use_limit: limit,
            use_number: count,
            detail_text: detail.into(),
            rules,
        }
    };
    let boost = |percent: f64, skill_death_penalty_rule: Option<SkillDeathPenaltyRule>| SkillRules {
        gauge_assists: vec![SkillGaugeAssistRule {
            scene: assist_scene::GAMEPLAY,
            combo_number: 0,
            judge_range: judge_range::AT_OR_ABOVE,
            judge_tier: judge_tier::ATTACK,
            score_condition: None,
            value_add_gauge: 0.0,
            rate_add_percent: percent,
        }],
        death_penalty: skill_death_penalty_rule,
        judge_timing: None,
    };
    let jc_bonus = |points: f64, skill_death_penalty_rule: Option<SkillDeathPenaltyRule>| SkillRules {
        gauge_assists: vec![SkillGaugeAssistRule {
            scene: assist_scene::GAMEPLAY,
            combo_number: 0,
            judge_range: judge_range::AT_OR_ABOVE,
            judge_tier: judge_tier::JUSTICE_CRITICAL,
            score_condition: None,
            value_add_gauge: points,
            rate_add_percent: 0.0,
        }],
        death_penalty: skill_death_penalty_rule,
        judge_timing: None,
    };
    vec![
        make("none", 0, "None", None, 0, false, 0, "", SkillRules::default()),
        make("boost", skill_number::BOOST, "Boost", Some(skill_crop::BOOST), 5, false, 0, "Gauge Boost +175%", boost(175.0, None)),
        make(
            "combo",
            skill_number::COMBO,
            "Combo",
            Some(skill_crop::COMBO),
            5,
            false,
            0,
            "Bonus per 100 Combo",
            SkillRules {
                gauge_assists: vec![SkillGaugeAssistRule {
                    scene: assist_scene::GAMEPLAY,
                    combo_number: 100,
                    judge_range: judge_range::ANY,
                    judge_tier: judge_tier::ANY,
                    score_condition: None,
                    value_add_gauge: 3500.0,
                    rate_add_percent: 0.0,
                }],
                death_penalty: None,
                judge_timing: None,
            },
        ),
        make(
            "hard",
            skill_number::HARD,
            "Hard",
            Some(skill_crop::HARD),
            5,
            true,
            10,
            "Gauge Boost +230%$n10 MISS forced end",
            boost(230.0, Some(SkillDeathPenaltyRule { min_bad_tier: judge_tier::MISS, max_count: 10 })),
        ),
        make(
            "brave",
            skill_number::BRAVE,
            "Brave",
            Some(skill_crop::BRAVE),
            5,
            true,
            150,
            "J-CRITICAL Bonus$n150 JUSTICE or below forced end",
            jc_bonus(32.5, Some(SkillDeathPenaltyRule { min_bad_tier: judge_tier::JUSTICE, max_count: 150 })),
        ),
        make(
            "absolute",
            skill_number::ABSOLUTE,
            "Absolute",
            Some(skill_crop::ABSOLUTE),
            5,
            true,
            50,
            "J-CRITICAL Bonus$n50 JUSTICE or below forced end",
            jc_bonus(52.5, Some(SkillDeathPenaltyRule { min_bad_tier: judge_tier::JUSTICE, max_count: 50 })),
        ),
        make(
            "catastrophy",
            skill_number::CATASTROPHY,
            "Catastrophy",
            Some(skill_crop::CATASTROPHY),
            5,
            true,
            10,
            "Gauge Boost +400%$n10 JUSTICE or below forced end",
            boost(400.0, Some(SkillDeathPenaltyRule { min_bad_tier: judge_tier::JUSTICE, max_count: 10 })),
        ),
        make("unlimited", skill_number::UNLIMITED, "Unlimited", Some(skill_crop::UNLIMITED), 0, false, 0, "Gauge Boost +100%", boost(100.0, None)),
        make(
            "unlimited_hard",
            skill_number::UNLIMITED_HARD,
            "Unlimited (Hard)",
            Some(skill_crop::UNLIMITED_HARD),
            0,
            true,
            10,
            "Gauge Boost +150%$n10 MISS forced end",
            boost(150.0, Some(SkillDeathPenaltyRule { min_bad_tier: judge_tier::MISS, max_count: 10 })),
        ),
        make("campaign", skill_number::CAMPAIGN, "Campaign", Some(skill_crop::CAMPAIGN), 0, false, 0, "Rank Bonus at End", SkillRules::default()),
    ]
}
