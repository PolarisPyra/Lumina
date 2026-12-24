//! Next-SEKAI level creation and derived entity generation.

// Rust guideline compliant 2026-10-09

#[doc(inline)]
pub use sonolus_levels::chart::{Datum, Entity, fresh_name};

/// A level using Next-SEKAI export rules.
pub type Chart = sonolus_levels::chart::Level<NextSekai>;

/// Life a new level starts with.
const INITIAL_LIFE: f64 = 1000.0;
/// Beats per minute of a new level.
const INITIAL_BEATS_PER_MINUTE: f64 = 120.0;

/// Next-SEKAI engine rules.
#[derive(Debug, Clone)]
pub struct NextSekai;

impl sonolus_levels::chart::Engine for NextSekai {
    fn initial() -> Vec<Entity> {
        let mut initial = Entity::new("Initialization");
        initial.set_number("initialLife", INITIAL_LIFE);
        let mut bpm = Entity::new("#BPM_CHANGE");
        bpm.set_number("#BEAT", 0.0);
        bpm.set_number("#BPM", INITIAL_BEATS_PER_MINUTE);
        let mut group = Entity::new("#TIMESCALE_GROUP");
        group.set_name(Some("1"));
        let mut stage = Entity::new("Stage");
        stage.set_name(Some("2"));
        vec![initial, bpm, group, stage]
    }

    fn prepare(entities: &mut Vec<Entity>) {
        crate::export::regenerate(entities);
    }
}
