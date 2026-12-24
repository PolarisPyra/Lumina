//! What a chart needs loaded before it plays.

use chunithm_charting::model::{Direction, FIELD_LANES};
use chunithm_charting::playback::{CompiledChart, PlayNoteKind};
use std::collections::HashSet;

/// Lane width of the widest note models (`ntt_*_16.svo`).
const WIDEST_NOTE_MODEL: u32 = 16;
#[derive(Debug, Default)]
pub struct ChartPrewarmPlan {
    pub svo_stems: Vec<String>,
    pub has_air: bool,
    pub has_air_long: bool,
    pub has_air_crush: bool,
    pub has_extap: bool,
    pub has_flick: bool,
    pub has_damage: bool,
}

#[must_use]
pub fn collect_chart_prewarm_plan(chart: &CompiledChart) -> ChartPrewarmPlan {
    let mut stems = HashSet::new();
    stems.insert("chu_goalline_v10".to_owned());
    stems.insert("chu_barline_white_v10".to_owned());
    let mut plan = ChartPrewarmPlan::default();
    for note in &chart.notes {
        let iw = note.width.clamp(1, FIELD_LANES);
        match &note.kind {
            PlayNoteKind::Tap => {
                stems.insert(format!("ntt_tap_{iw:02}"));
            }
            PlayNoteKind::ExTap(_) => {
                plan.has_extap = true;
                stems.insert(format!("ntt_extap_{iw:02}"));
            }
            PlayNoteKind::Flick(_) => {
                plan.has_flick = true;
                stems.insert(format!("ntt_flick_{iw:02}"));
            }
            PlayNoteKind::Damage => {
                plan.has_damage = true;
                stems.insert(format!("ntt_dmg_{iw:02}"));
            }
            PlayNoteKind::Hold => {
                stems.insert(format!("ntt_hold_{iw:02}"));
                stems.insert(format!("ntt_holdend_{iw:02}"));
                if let Some(tail) = note.path.last() {
                    let tw = (tail.width.round() as u32).clamp(1, WIDEST_NOTE_MODEL);
                    stems.insert(format!("ntt_holdend_{tw:02}"));
                }
            }
            PlayNoteKind::Slide => {
                stems.insert(format!("ntt_slide_{iw:02}"));
                stems.insert(format!("ntt_slideend_{iw:02}"));
                stems.insert(format!("ntt_ahtapend_{iw:02}"));
                stems.insert(format!("ntt_holdend_{iw:02}"));
                if let Some(tail) = note.path.last() {
                    let tw = (tail.width.round() as u32).clamp(1, WIDEST_NOTE_MODEL);
                    stems.insert(format!("ntt_slide_{tw:02}"));
                    stems.insert(format!("ntt_slideend_{tw:02}"));
                    stems.insert(format!("ntt_ahtapend_{tw:02}"));
                    stems.insert(format!("ntt_holdend_{tw:02}"));
                }
            }
            PlayNoteKind::Air { down, direction, inverted, .. } => {
                plan.has_air = true;
                let is_tilt = matches!(
                    direction,
                    Direction::Left
                        | Direction::Right
                        | Direction::UpLeft
                        | Direction::UpRight
                        | Direction::DownLeft
                        | Direction::DownRight
                );
                let suffix = match (down, inverted) {
                    (false, true) => "_pnk",
                    (true, true) => "_grn",
                    _ => "",
                };
                let stem = match (down, is_tilt) {
                    (false, false) => format!("ntt_airup_{iw:02}{suffix}"),
                    (false, true) => format!("ntt_airuptilt_{iw:02}{suffix}"),
                    (true, false) => format!("ntt_airdw_{iw:02}{suffix}"),
                    (true, true) => format!("ntt_airdwtilt_{iw:02}{suffix}"),
                };
                stems.insert(stem);
            }
            PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => {
                plan.has_air = true;
                plan.has_air_long = true;
                stems.insert(format!("ntt_ahact_{iw:02}"));
                stems.insert(format!("ntt_ahsdw_{iw:02}"));
                for node in note.path.iter().skip(1) {
                    if node.is_action_or_relay && !node.hidden_tail {
                        let nw = (node.width.round() as u32).clamp(1, WIDEST_NOTE_MODEL);
                        stems.insert(format!("ntt_ahact_{nw:02}"));
                        stems.insert(format!("ntt_ahsdw_{nw:02}"));
                    }
                }
            }
            PlayNoteKind::AirCrush { .. } => {
                plan.has_air = true;
                plan.has_air_crush = true;
                stems.insert(format!("ntt_airladtop_{iw:02}"));
                stems.insert(format!("ntt_airlad_{iw:02}"));
                for tick in &note.ticks {
                    let tw = (tick.width.round() as u32).clamp(1, WIDEST_NOTE_MODEL);
                    stems.insert(format!("ntt_airlad_{tw:02}"));
                }
            }
        }
    }
    plan.svo_stems = stems.into_iter().collect();
    plan
}
