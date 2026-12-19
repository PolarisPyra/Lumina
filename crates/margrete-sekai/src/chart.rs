//! Next-SEKAI level creation and derived entity generation.

// Rust guideline compliant 2026-10-09

#[doc(inline)]
pub use margrete_sonolus::chart::{Datum, Entity, fresh_name};

/// A level using Next-SEKAI export rules.
pub type Chart = margrete_sonolus::chart::Level<NextSekai>;

/// Next-SEKAI engine rules.
#[derive(Debug, Clone)]
pub struct NextSekai;

impl margrete_sonolus::chart::Engine for NextSekai {
    fn initial() -> Vec<Entity> {
        let mut init = Entity::new("Initialization");
        init.set_num("initialLife", 1000.0);
        let mut bpm = Entity::new("#BPM_CHANGE");
        bpm.set_num("#BEAT", 0.0);
        bpm.set_num("#BPM", 120.0);
        let mut group = Entity::new("#TIMESCALE_GROUP");
        group.set_name(Some("1"));
        let mut stage = Entity::new("Stage");
        stage.set_name(Some("2"));
        vec![init, bpm, group, stage]
    }

    fn prepare(entities: &mut Vec<Entity>) {
        crate::export::regenerate(entities);
    }
}
