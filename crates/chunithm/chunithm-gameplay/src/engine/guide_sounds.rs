//! The guide clicks that announce each note.

use chunithm_charting::playback::{CompiledChart, LongTickKind, PlayNoteKind};
use crate::frame_timing::ANSWER_LEAD;
use crate::sound_event::SoundEvent;
use super::GameEngine;

impl GameEngine {
    pub(super) fn emit_guide_sounds(&mut self, chart: &CompiledChart, time_seconds: f64, sounds: &mut Vec<SoundEvent>) {
        self.emit_guide_sounds_at(chart, time_seconds + ANSWER_LEAD, false, sounds);
    }

    pub(super) fn emit_guide_sounds_at(
        &mut self,
        chart: &CompiledChart,
        click_time: f64,
        layered: bool,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let due = |time: f64| time <= click_time;
        let high = chart.notes.partition_point(|n| due(n.time)).min(self.states.len());
        let low = self.guide_floor.min(high);
        let mut fired_head = false;
        let mut fired_step = false;
        let mut fired_air = false;
        for (note, note_state) in chart.notes[low..high].iter().zip(&mut self.states[low..high]) {
            if !note_state.guide_fired && due(note.time) {
                note_state.guide_fired = true;
                match note.kind {
                    PlayNoteKind::Damage
                    | PlayNoteKind::Air { .. }
                    | PlayNoteKind::AirHold { .. }
                    | PlayNoteKind::AirSlide { .. }
                    | PlayNoteKind::AirCrush { head_judged: false, .. } => {}
                    PlayNoteKind::AirCrush { head_judged: true, .. } => fired_air = true,
                    _ => fired_head = true,
                }
            }
            if matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) {
                while note.step_times.get(note_state.next_guide_tick).is_some_and(|&t| due(t)) {
                    note_state.next_guide_tick += 1;
                    fired_step = true;
                }
                continue;
            }
            while note_state.next_guide_tick < note.ticks.len() && due(note.ticks[note_state.next_guide_tick].time) {
                let kind = note.ticks[note_state.next_guide_tick].kind;
                note_state.next_guide_tick += 1;
                if !matches!(kind, LongTickKind::SustainTick) {
                    fired_air = true;
                }
            }
        }
        self.advance_guide_floor(chart);
        if layered {
            if fired_head {
                sounds.push(SoundEvent::Guide);
            }
            if fired_step {
                sounds.push(SoundEvent::Guide);
            }
            if fired_air {
                sounds.push(SoundEvent::Guide);
            }
        } else if fired_head || fired_step || fired_air {
            sounds.push(SoundEvent::Guide);
        }
    }
}
