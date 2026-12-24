//! Editing operations on a Next-SEKAI chart.
//!
//! Each operation keeps the level well formed: new notes join the first timescale group and
//! stage, entities that others refer to get fresh hexadecimal names, keyframe entities are
//! linked into their owner's `first`/`next` chain in beat order, and deleting an entity
//! re-links the chains that ran through it. Derived entities are left alone; saving
//! regenerates them.

// Rust guideline compliant 2026-10-09

use std::collections::HashSet;

use crate::chart::{Chart, Entity, fresh_name};
use crate::kinds::{Base, NoteType, Role, Segment, Style};

/// Beat, lane and half-width of a note to place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// Beat.
    pub beat: f64,
    /// Centre lane, -6 to 6 across the default stage.
    pub lane: f64,
    /// Half-width in lanes.
    pub size: f64,
}

/// The name of entity `index`, giving it a fresh one first if it has none.
pub fn ensure_name(chart: &mut Chart, index: usize) -> String {
    if let Some(name) = chart.entities()[index].name() {
        return name.raw().to_owned();
    }
    let name = format!("{:x}", fresh_name(chart.entities()));
    chart.entities_mut()[index].set_name(Some(&name));
    name
}

/// Index of the first entity of `archetype`.
#[must_use]
pub fn first_of(chart: &Chart, archetype: &str) -> Option<usize> {
    chart.entities().iter().position(|e| e.is(archetype))
}

fn first_named(chart: &mut Chart, archetype: &str) -> Option<String> {
    let index = first_of(chart, archetype)?;
    Some(ensure_name(chart, index))
}

/// Adds a note of `note_type` at `spot` and returns its entity index.
pub fn add_note(chart: &mut Chart, note_type: NoteType, spot: Spot) -> usize {
    let group = first_named(chart, "#TIMESCALE_GROUP");
    let stage = first_named(chart, "Stage");
    let mut note = Entity::new(&note_type.archetype());
    note.set_number("#BEAT", spot.beat);
    note.set_number("lane", spot.lane);
    note.set_number("size", spot.size);
    if let Some(group) = group {
        note.set_reference("#TIMESCALE_GROUP", Some(&group));
    }
    if let Some(stage) = stage {
        note.set_reference("stage", Some(&stage));
    }
    let entities = chart.entities_mut();
    entities.push(note);
    entities.len() - 1
}

/// Adds a two-note slide from `head` to `tail` and returns both entity indices.
pub fn add_slide(chart: &mut Chart, critical: bool, head: Spot, tail: Spot) -> (usize, usize) {
    let (head, tail) = if tail.beat < head.beat {
        (tail, head)
    } else {
        (head, tail)
    };
    let ty = |role, action| NoteType {
        fake: false,
        critical,
        role,
        action,
    };
    let h = add_note(chart, ty(Role::Head, crate::kinds::Action::Tap), head);
    let t = add_note(chart, ty(Role::Tail, crate::kinds::Action::Release), tail);
    let base = if critical { Base::Critical } else { Base::Normal };
    let segment = Segment::new(base, false, Style::Default);
    chart.entities_mut()[h].set_number("segmentKind", f64::from(segment.0));
    link(chart, h, Some(t));
    (h, t)
}

/// Points `from`'s `next` at `to`, or clears it.
pub fn link(chart: &mut Chart, from: usize, to: Option<usize>) {
    let name = to.map(|to| ensure_name(chart, to));
    chart.entities_mut()[from].set_reference("next", name.as_deref());
}

/// Adds a tick between the two notes of the connector starting at `head`, at `spot`.
///
/// Returns the tick's entity index, or `None` when `head` links to nothing.
pub fn insert_in_chain(chart: &mut Chart, head: usize, note_type: NoteType, spot: Spot) -> Option<usize> {
    let next = chart.entities()[head].reference("next")?.raw().to_owned();
    let index = add_note(chart, note_type, spot);
    chart.entities_mut()[index].set_reference("next", Some(&next));
    link(chart, head, Some(index));
    Some(index)
}

/// Adds a keyframe entity of `archetype` at `beat` to the chain `owner.first_field` starts.
///
/// The new entity is linked in beat order and its index returned.
pub fn add_key(
    chart: &mut Chart,
    owner: usize,
    first_field: &str,
    archetype: &str,
    beat: f64,
) -> usize {
    let mut key = Entity::new(archetype);
    key.set_number("#BEAT", beat);
    chart.entities_mut().push(key);
    let index = chart.entities().len() - 1;
    let name = ensure_name(chart, index);
    let names = chart.names();
    let lookup = |e: &Entity, field: &str| {
        e.reference(field)
            .and_then(|n| names.get(n.raw()).copied())
    };
    // Walk to the last key at or before `beat`.
    let mut previous: Option<usize> = None;
    let mut cursor = lookup(&chart.entities()[owner], first_field);
    let mut seen = HashSet::new();
    while let Some(c) = cursor {
        if !seen.insert(c) || chart.entities()[c].number_or("#BEAT", 0.0) > beat {
            break;
        }
        previous = Some(c);
        cursor = lookup(&chart.entities()[c], "next");
    }
    let after = cursor.and_then(|c| chart.entities()[c].name().map(|n| n.raw().to_owned()));
    drop(names);
    let entities = chart.entities_mut();
    entities[index].set_reference("next", after.as_deref());
    match previous {
        Some(p) => entities[p].set_reference("next", Some(&name)),
        None => entities[owner].set_reference(first_field, Some(&name)),
    }
    index
}

/// Whether a reference field continues a chain, so deleting its target should skip past it.
fn is_chain_field(field: &str) -> bool {
    field == "next" || field.starts_with("first")
}

/// Deletes the entities at `indices`, re-linking chains that ran through them.
///
/// References to deleted entities from `next` and `first…` fields move on to the deleted
/// entity's own `next`; any other reference to them is removed.
pub fn delete(chart: &mut Chart, indices: &[usize]) {
    let doomed: HashSet<usize> = indices.iter().copied().collect();
    if doomed.is_empty() {
        return;
    }
    let names = chart.names();
    let index_of = |name: &str| names.get(name).copied();
    // Where a chain reaching each deleted entity continues.
    let skip = |start: usize| {
        let mut cursor = Some(start);
        let mut seen = HashSet::new();
        while let Some(c) = cursor.filter(|c| doomed.contains(c)) {
            if !seen.insert(c) {
                return None;
            }
            cursor = chart.entities()[c]
                .reference("next")
                .and_then(|n| index_of(n.raw()));
        }
        cursor.and_then(|c| chart.entities()[c].name().map(|n| n.raw().to_owned()))
    };
    let mut patches: Vec<(usize, String, Option<String>)> = Vec::new();
    for (i, e) in chart.entities().iter().enumerate() {
        if doomed.contains(&i) {
            continue;
        }
        for (field, datum) in e.fields() {
            let Some(crate::chart::Datum::Reference(target)) = datum else {
                continue;
            };
            let Some(t) = index_of(target.raw()) else {
                continue;
            };
            if doomed.contains(&t) {
                let to = if is_chain_field(&field) { skip(t) } else { None };
                patches.push((i, field.into_owned(), to));
            }
        }
    }
    drop(names);
    let entities = chart.entities_mut();
    for (i, field, to) in patches {
        entities[i].set_reference(&field, to.as_deref());
    }
    let mut i = 0;
    entities.retain(|_| {
        let keep = !doomed.contains(&i);
        i += 1;
        keep
    });
}

/// Changes a note's archetype, keeping its fields.
pub fn set_type(chart: &mut Chart, index: usize, note_type: NoteType) {
    chart.entities_mut()[index].set_archetype(&note_type.archetype());
}

/// Moves entities by `beats` and `lanes`; beats clamp at 0 and lanes only apply to notes.
pub fn shift(chart: &mut Chart, indices: &[usize], beats: f64, lanes: f64) {
    let entities = chart.entities_mut();
    for &i in indices {
        let e = &mut entities[i];
        if let Some(beat) = e.number("#BEAT") {
            e.set_number("#BEAT", (beat + beats).max(0.0));
        }
        if lanes != 0.0 && NoteType::parse(&e.archetype()).is_some() {
            let lane = e.number_or("lane", 0.0);
            e.set_number("lane", lane + lanes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;

    fn spot(beat: f64, lane: f64) -> Spot {
        Spot {
            beat,
            lane,
            size: 1.5,
        }
    }

    #[test]
    fn new_notes_join_group_and_stage() {
        let mut chart = Chart::new();
        let i = add_note(&mut chart, NoteType::parse("NormalTapNote").unwrap(), spot(1.0, 2.0));
        let scene = Scene::new(&chart);
        let note = scene.note(i).unwrap();
        assert_eq!(note.group, Some(0));
        assert_eq!(note.stage, Some(0));
        assert!((note.time - 0.5).abs() < 1e-12);
    }

    #[test]
    fn slides_connect_and_survive_saving() {
        let mut chart = Chart::new();
        let (h, t) = add_slide(&mut chart, false, spot(2.0, 0.0), spot(1.0, 1.0));
        assert_eq!(chart.entities()[h].number("#BEAT"), Some(1.0));
        let tick = NoteType::parse("NormalTickNote").unwrap();
        let mid = insert_in_chain(&mut chart, h, tick, spot(1.5, 0.5)).unwrap();
        let scene = Scene::new(&chart);
        assert_eq!(scene.slides.chains, vec![vec![h, mid, t]]);
        assert_eq!(scene.slides.connectors.len(), 2);
        assert!(scene.slides.connectors[0].active.is_some());
        let text = chart.save();
        let again = crate::chart::Chart::parse(&text).unwrap();
        assert!(again.entities().iter().any(|e| e.is("Connector")));
    }

    #[test]
    fn deleting_relinks_chains() {
        let mut chart = Chart::new();
        let (h, _) = add_slide(&mut chart, true, spot(1.0, 0.0), spot(3.0, 0.0));
        let tick = NoteType::parse("CriticalTickNote").unwrap();
        let mid = insert_in_chain(&mut chart, h, tick, spot(2.0, 0.0)).unwrap();
        delete(&mut chart, &[mid]);
        let scene = Scene::new(&chart);
        assert_eq!(scene.slides.chains.len(), 1);
        assert_eq!(scene.slides.chains[0].len(), 2);
    }

    #[test]
    fn keys_link_in_beat_order() {
        let mut chart = Chart::new();
        let group = first_of(&chart, "#TIMESCALE_GROUP").unwrap();
        let late = add_key(&mut chart, group, "first", "#TIMESCALE_CHANGE", 4.0);
        let early = add_key(&mut chart, group, "first", "#TIMESCALE_CHANGE", 2.0);
        let early_name = chart.entities()[early].name().unwrap().raw().to_owned();
        let late_name = chart.entities()[late].name().unwrap().raw().to_owned();
        assert_eq!(chart.entities()[group].reference("first").unwrap().raw(), early_name);
        assert_eq!(chart.entities()[early].reference("next").unwrap().raw(), late_name);
        delete(&mut chart, &[early]);
        let group = first_of(&chart, "#TIMESCALE_GROUP").unwrap();
        assert_eq!(chart.entities()[group].reference("first").unwrap().raw(), late_name);
    }

    #[test]
    fn shift_moves_notes() {
        let mut chart = Chart::new();
        let i = add_note(&mut chart, NoteType::parse("NormalTapNote").unwrap(), spot(1.0, 0.0));
        shift(&mut chart, &[i], -2.0, 1.5);
        assert_eq!(chart.entities()[i].number("#BEAT"), Some(0.0));
        assert_eq!(chart.entities()[i].number("lane"), Some(1.5));
    }
}
