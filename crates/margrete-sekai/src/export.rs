//! Derived entities the export step generates.
//!
//! Charts store slides as chains of notes linked by `next`. The engine also needs entities an
//! editor derives from those chains: a `Connector` per consecutive pair, the hidden ticks that
//! award combo along active slides, `SimLine`s joining simultaneous notes, and the
//! `activeHead` / `attachHead` / `attachTail` back-references on notes. [`regenerate`] drops
//! the stale ones and rebuilds them from the chains.

// Rust guideline compliant 2026-10-09

use std::collections::{HashMap, HashSet};

use crate::chart::{Entity, fresh_name};
use crate::kinds::{Action, NoteType, Role};

/// The connector between two consecutive chain notes, as entity indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connector {
    /// The earlier note.
    pub head: usize,
    /// The later note.
    pub tail: usize,
    /// The separator that starts the segment this connector belongs to.
    pub segment_head: usize,
    /// The separator that ends the segment.
    pub segment_tail: usize,
    /// The start and end of the active slide this connector is part of, for active kinds.
    pub active: Option<(usize, usize)>,
}

/// A hidden tick on an active slide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tick {
    /// Beat.
    pub beat: f64,
    /// Non-attached note before the tick.
    pub head: usize,
    /// Non-attached note after the tick.
    pub tail: usize,
    /// Whether the slide is a damage slide.
    pub damage: bool,
}

/// Slide chains and what they derive, by entity index.
#[derive(Debug, Clone, Default)]
pub struct Slides {
    /// Each chain's notes in order.
    pub chains: Vec<Vec<usize>>,
    /// Connectors chain by chain.
    pub connectors: Vec<Connector>,
    /// Hidden ticks.
    pub ticks: Vec<Tick>,
    /// Simultaneous note pairs, left then right.
    pub sim_lines: Vec<(usize, usize)>,
}

/// Whether the export step generates `entity`.
#[must_use]
pub fn is_derived(entity: &Entity) -> bool {
    entity.is("Connector")
        || entity.is("SimLine")
        || NoteType::parse(&entity.archetype()).is_some_and(NoteType::is_transient)
}

fn role(entity: &Entity) -> Role {
    NoteType::parse(&entity.archetype()).map_or(Role::Single, |t| t.role)
}

fn beat(entity: &Entity) -> f64 {
    entity.num_or("#BEAT", 0.0)
}

fn attached(entity: &Entity) -> bool {
    entity.num_or("isAttached", 0.0) != 0.0
}

/// The family of a `segmentKind`: 1 normal, 2 critical, 3 damage, 5 and up fake, 10 and up guide.
fn kind_base(kind: f64) -> f64 {
    if kind < 10.0 {
        kind
    } else {
        (kind / 10.0).floor()
    }
}

impl Slides {
    /// Derives slides from `entities`, ignoring entities [`is_derived`] would regenerate.
    #[must_use]
    pub fn new(entities: &[Entity]) -> Self {
        let names: HashMap<&str, usize> = entities
            .iter()
            .enumerate()
            .filter_map(|(i, e)| Some((e.name()?.raw(), i)))
            .collect();
        let notes: Vec<usize> = (0..entities.len())
            .filter(|&i| {
                NoteType::parse(&entities[i].archetype()).is_some_and(|t| !t.is_transient())
            })
            .collect();
        let next = |i: usize| {
            entities[i]
                .reference("next")
                .and_then(|n| names.get(n.raw()).copied())
        };
        let has_prev: HashSet<usize> = notes.iter().filter_map(|&i| next(i)).collect();
        let mut chains = Vec::new();
        let mut seen = HashSet::new();
        for &start in &notes {
            if has_prev.contains(&start) || next(start).is_none() {
                continue;
            }
            let mut chain = vec![start];
            seen.insert(start);
            let mut at = start;
            while let Some(n) = next(at) {
                if !seen.insert(n) {
                    break;
                }
                chain.push(n);
                at = n;
            }
            chains.push(chain);
        }
        let mut slides = Self {
            chains,
            ..Self::default()
        };
        slides.connect(entities);
        slides.tick(entities);
        slides.sim_lines = sim_lines(entities, &notes, &names);
        slides
    }

    fn connect(&mut self, entities: &[Entity]) {
        for chain in &self.chains {
            let last = chain.len() - 1;
            let separator = |k: usize| {
                k == 0
                    || k == last
                    || role(&entities[chain[k]]) != Role::Single
                    || entities[chain[k]].num_or("isSeparator", 0.0) != 0.0
            };
            for k in 0..last {
                let segment_head = chain[(0..=k).rev().find(|&j| separator(j)).unwrap_or(0)];
                let segment_tail = chain[(k + 1..=last).find(|&j| separator(j)).unwrap_or(last)];
                let kind = entities[segment_head].num_or("segmentKind", 0.0);
                let active = (kind > 0.0 && kind < 100.0).then(|| {
                    let head = (0..=k)
                        .rev()
                        .find(|&j| role(&entities[chain[j]]) == Role::Head)
                        .unwrap_or(0);
                    let tail = (k + 1..=last)
                        .find(|&j| role(&entities[chain[j]]) == Role::Tail)
                        .unwrap_or(last);
                    (chain[head], chain[tail])
                });
                self.connectors.push(Connector {
                    head: chain[k],
                    tail: chain[k + 1],
                    segment_head,
                    segment_tail,
                    active,
                });
            }
        }
    }

    fn tick(&mut self, entities: &[Entity]) {
        let mut sections: Vec<(usize, usize)> = Vec::new();
        for c in &self.connectors {
            if let Some(section) = c.active
                && !sections.contains(&section)
            {
                sections.push(section);
            }
        }
        let anchor = |chain: &[usize], mut k: usize, forward: bool| {
            while attached(&entities[chain[k]]) {
                let Some(n) = (if forward {
                    k.checked_add(1).filter(|&n| n < chain.len())
                } else {
                    k.checked_sub(1)
                }) else {
                    break;
                };
                k = n;
            }
            chain[k]
        };
        for (head, tail) in sections {
            let in_section: Vec<&Connector> = self
                .connectors
                .iter()
                .filter(|c| c.active == Some((head, tail)))
                .collect();
            let Some(chain) = self.chains.iter().find(|ch| ch.contains(&head)) else {
                continue;
            };
            let (start, end) = (beat(&entities[head]), beat(&entities[tail]));
            let mut b = (start * 2.0).floor() / 2.0 + 0.5;
            loop {
                let found = in_section.iter().find(|c| {
                    let (hb, tb) = (beat(&entities[c.head]), beat(&entities[c.tail]));
                    hb <= b && (b < tb || (b == tb && b == end))
                });
                let damage = found.is_some_and(|c| {
                    kind_base(entities[c.segment_head].num_or("segmentKind", 0.0)) == 3.0
                });
                if b >= end && !(damage && b == end) {
                    break;
                }
                if let Some(c) = found {
                    let base = kind_base(entities[c.segment_head].num_or("segmentKind", 0.0));
                    if base == 1.0 || base == 2.0 || base == 3.0 {
                        let k_head = chain.iter().position(|&n| n == c.head).unwrap_or(0);
                        let k_tail = chain.iter().position(|&n| n == c.tail).unwrap_or(0);
                        self.ticks.push(Tick {
                            beat: b,
                            head: anchor(chain, k_head, false),
                            tail: anchor(chain, k_tail, true),
                            damage: base == 3.0,
                        });
                    }
                }
                b += 0.5;
            }
        }
    }
}

fn sim_lines(
    entities: &[Entity],
    notes: &[usize],
    names: &HashMap<&str, usize>,
) -> Vec<(usize, usize)> {
    let mut groups: HashMap<(u64, Option<usize>), Vec<usize>> = HashMap::new();
    let mut order = Vec::new();
    for &i in notes {
        let Some(ty) = NoteType::parse(&entities[i].archetype()) else {
            continue;
        };
        if ty.fake || matches!(ty.action, Action::Tick | Action::Anchor | Action::Damage) {
            continue;
        }
        let stage = entities[i]
            .reference("stage")
            .and_then(|n| names.get(n.raw()).copied());
        let isolated = stage.filter(|&s| entities[s].num_or("generateSimLines", 0.0) == 1.0);
        let key = (beat(&entities[i]).to_bits(), isolated);
        let group = groups.entry(key).or_default();
        if group.is_empty() {
            order.push(key);
        }
        group.push(i);
    }
    let mut pairs = Vec::new();
    for key in order {
        let group = groups.get_mut(&key).expect("every ordered key has a group");
        group.sort_by(|&a, &b| {
            entities[a]
                .num_or("lane", 0.0)
                .total_cmp(&entities[b].num_or("lane", 0.0))
        });
        pairs.extend(group.windows(2).map(|w| (w[0], w[1])));
    }
    pairs
}

/// Drops derived entities from `entities` and appends freshly derived ones.
///
/// Notes keep their names; notes a derived entity refers to and that have no name get fresh
/// ones. Note back-references (`activeHead`, `attachHead`, `attachTail`) are rewritten.
pub fn regenerate(entities: &mut Vec<Entity>) {
    entities.retain(|e| !is_derived(e));
    let slides = Slides::new(entities);
    let mut needed: Vec<usize> = Vec::new();
    for c in &slides.connectors {
        needed.extend([c.head, c.tail, c.segment_head, c.segment_tail]);
        if let Some((h, t)) = c.active {
            needed.extend([h, t]);
        }
    }
    needed.extend(slides.ticks.iter().flat_map(|t| [t.head, t.tail]));
    needed.extend(slides.sim_lines.iter().flat_map(|&(l, r)| [l, r]));
    let mut fresh = fresh_name(entities);
    for i in needed {
        if entities[i].name().is_none() {
            entities[i].set_name(Some(&format!("{fresh:x}")));
            fresh += 1;
        }
    }
    let name = |entities: &[Entity], i: usize| {
        entities[i]
            .name()
            .map(|s| s.raw().to_owned())
            .unwrap_or_default()
    };

    let mut active_heads: HashMap<usize, usize> = HashMap::new();
    for c in &slides.connectors {
        if let Some((head, tail)) = c.active
            && c.tail == tail
        {
            active_heads.insert(tail, head);
        }
    }
    let mut attach: HashMap<usize, (usize, usize)> = HashMap::new();
    for chain in &slides.chains {
        for (k, &i) in chain.iter().enumerate() {
            if !attached(&entities[i]) {
                continue;
            }
            let before = chain[..k].iter().rev().find(|&&n| !attached(&entities[n]));
            let after = chain[k + 1..].iter().find(|&&n| !attached(&entities[n]));
            if let (Some(&h), Some(&t)) = (before, after) {
                attach.insert(i, (h, t));
            }
        }
    }
    for i in 0..entities.len() {
        if NoteType::parse(&entities[i].archetype()).is_none() {
            continue;
        }
        let head = active_heads.get(&i).map(|&h| name(entities, h));
        entities[i].set_ref("activeHead", head.as_deref());
        if let Some(&(h, t)) = attach.get(&i) {
            let (h, t) = (name(entities, h), name(entities, t));
            entities[i].set_ref("attachHead", Some(&h));
            entities[i].set_ref("attachTail", Some(&t));
        }
    }

    let mut derived =
        Vec::with_capacity(slides.connectors.len() + slides.ticks.len() + slides.sim_lines.len());
    for c in &slides.connectors {
        let mut e = Entity::new("Connector");
        e.set_ref("head", Some(&name(entities, c.head)));
        e.set_ref("tail", Some(&name(entities, c.tail)));
        e.set_ref("segmentHead", Some(&name(entities, c.segment_head)));
        e.set_ref("segmentTail", Some(&name(entities, c.segment_tail)));
        if let Some((h, t)) = c.active {
            e.set_ref("activeHead", Some(&name(entities, h)));
            e.set_ref("activeTail", Some(&name(entities, t)));
        }
        derived.push(e);
    }
    for t in &slides.ticks {
        let mut e = Entity::new(if t.damage {
            "TransientHiddenDamageTickNote"
        } else {
            "TransientHiddenTickNote"
        });
        e.set_num("#BEAT", t.beat);
        e.set_num("isAttached", 1.0);
        e.set_ref("attachHead", Some(&name(entities, t.head)));
        e.set_ref("attachTail", Some(&name(entities, t.tail)));
        derived.push(e);
    }
    for &(l, r) in &slides.sim_lines {
        let mut e = Entity::new("SimLine");
        e.set_ref("left", Some(&name(entities, l)));
        e.set_ref("right", Some(&name(entities, r)));
        derived.push(e);
    }
    entities.extend(derived);
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;
    use crate::chart::Chart;

    /// Derived entities as sorted, comparable lines.
    fn derived_lines(chart: &Chart) -> Vec<String> {
        let mut lines: Vec<String> = chart
            .entities()
            .iter()
            .filter(|e| is_derived(e))
            .map(|e| {
                let mut line = e.archetype().into_owned();
                for (field, datum) in e.fields() {
                    let _ = write!(line, " {field}={datum:?}");
                }
                line
            })
            .collect();
        lines.sort();
        lines
    }

    #[test]
    #[ignore = "requires the local Ghost Train Next-SEKAI fixture"]
    fn regenerates_next_sekai_chart_exactly() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/testdata/ghost-train-30101.json"
        );
        let text = std::fs::read_to_string(path).expect("read local Ghost Train fixture");
        let original = Chart::parse(&text).unwrap();
        let mut chart = original.clone();
        regenerate(chart.entities_mut());
        let kept = |c: &Chart| {
            c.entities()
                .iter()
                .filter(|e| !is_derived(e))
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(kept(&original), kept(&chart), "authored entities changed");
        let (want, got) = (derived_lines(&original), derived_lines(&chart));
        assert_eq!(want.len(), got.len());
        let missing: Vec<_> = want.iter().filter(|l| !got.contains(l)).take(5).collect();
        let extra: Vec<_> = got.iter().filter(|l| !want.contains(l)).take(5).collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "missing {missing:#?}\nextra {extra:#?}"
        );
        assert_eq!(want, got);
    }

    #[test]
    fn names_unnamed_notes_it_links() {
        let mut chart = Chart::new();
        let mut head = Entity::new("NormalHeadTapNote");
        head.set_num("#BEAT", 1.0);
        head.set_ref("next", Some("t"));
        let mut tail = Entity::new("NormalTailReleaseNote");
        tail.set_num("#BEAT", 2.0);
        tail.set_name(Some("t"));
        head.set_num("segmentKind", 1.0);
        chart.entities_mut().extend([head, tail]);
        regenerate(chart.entities_mut());
        let e = chart.entities();
        let connector = e.iter().find(|e| e.is("Connector")).unwrap();
        let head_name = e[4].name().unwrap().raw();
        assert_eq!(connector.reference("head").unwrap().raw(), head_name);
        assert_eq!(e[5].reference("activeHead").unwrap().raw(), head_name);
        let ticks: Vec<f64> = e
            .iter()
            .filter(|e| e.is("TransientHiddenTickNote"))
            .map(|e| e.num_or("#BEAT", 0.0))
            .collect();
        assert_eq!(ticks, [1.5]);
    }
}
