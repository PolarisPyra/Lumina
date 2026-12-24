//! The guide clicks that announce each note.

use chunithm_charting::playback::{CompiledChart, LongTickKind, PlayNoteKind};
use crate::frame_timing::ANSWER_LEAD;
use crate::sound_event::SoundEvent;
use super::GameEngine;

impl GameEngine {
    pub(super) fn emit_guide_sounds(&mut self, chart: &CompiledChart, time_seconds: f64, sounds: &mut Vec<SoundEvent>) {
        let due = |time: f64| time - ANSWER_LEAD <= time_seconds;
        let high = chart.notes.partition_point(|n| due(n.time)).min(self.states.len());
        let low = self.guide_floor.min(high);
        let mut fired_any = false;
        for (note, note_state) in chart.notes[low..high].iter().zip(&mut self.states[low..high]) {
            if !note_state.guide_fired && due(note.time) {
                note_state.guide_fired = true;
                if !matches!(
                    note.kind,
                    PlayNoteKind::Damage
                        | PlayNoteKind::Air { .. }
                        | PlayNoteKind::AirHold { .. }
                        | PlayNoteKind::AirSlide { .. }
                        | PlayNoteKind::AirCrush { head_judged: false, .. }
                ) {
                    fired_any = true;
                }
            }
            if matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) {
                while note.step_times.get(note_state.next_guide_tick).is_some_and(|&t| due(t)) {
                    note_state.next_guide_tick += 1;
                    fired_any = true;
                }
                continue;
            }
            while note_state.next_guide_tick < note.ticks.len() && due(note.ticks[note_state.next_guide_tick].time) {
                let kind = note.ticks[note_state.next_guide_tick].kind;
                note_state.next_guide_tick += 1;
                if !matches!(kind, LongTickKind::SustainTick) {
                    fired_any = true;
                }
            }
        }
        self.advance_guide_floor(chart);
        if fired_any {
            sounds.push(SoundEvent::Guide);
        }
    }
}
