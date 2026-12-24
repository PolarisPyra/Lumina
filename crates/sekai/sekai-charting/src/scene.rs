//! A chart resolved for drawing and editing.
//!
//! [`Scene::new`] reads a [`Chart`] once into typed, timed data: the tempo map, each timescale
//! group's timeline, notes with their hit times and resolved lanes, slides, and the camera and
//! stage keyframes. Editors rebuild the scene after each edit; it is cheap next to a frame.

// Rust guideline compliant 2026-10-09

use std::collections::HashMap;

use crate::chart::{Chart, Entity};
use crate::ease::{Ease, event_progress, lerp};
use crate::export::Slides;
use crate::kinds::{Direction, NoteType, Segment, Style, Transition};
use crate::layout::{CAMERA_MIN_SIZE, CameraKey, DEFAULT_CAMERA_SIZE, DEFAULT_STAGE_SIZE};
use crate::slide::{self, Anchor};
use crate::timing::{Change, DEFAULT_METER, Tempo, Timeline, TimelineError};

/// A tempo change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bpm {
    /// Entity index.
    pub entity: usize,
    /// Beat.
    pub beat: f64,
    /// Beats per minute.
    pub bpm: f64,
    /// Beats per bar.
    pub meter: f64,
}

/// A timescale group: notes in it scroll by its changes.
#[derive(Clone, Debug)]
pub struct Group {
    /// Entity index.
    pub entity: usize,
    /// Display name.
    pub name: String,
    /// Fixed note speed (1 to 12), or 0 to follow the player's setting.
    pub force_speed: f64,
    /// Entity indices of the changes, in chain order.
    pub changes: Vec<usize>,
    /// Scroll timing.
    pub timeline: Timeline,
    /// Why the changes could not be used, when they could not.
    pub error: Option<TimelineError>,
}

/// A note with its timing and placement resolved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// Entity index.
    pub entity: usize,
    /// Parsed archetype.
    pub ty: NoteType,
    /// Beat.
    pub beat: f64,
    /// Hit time in seconds.
    pub time: f64,
    /// Lane centre as authored (relative to the stage pivot when on a stage).
    pub lane: f64,
    /// Half-width in lanes.
    pub size: f64,
    /// Flick direction.
    pub direction: Direction,
    /// Color style.
    pub style: Style,
    /// Segment kind of connectors leaving this note.
    pub segment: Segment,
    /// Segment opacity.
    pub segment_alpha: f64,
    /// Connector ease toward the next note.
    pub ease: Ease,
    /// Index into [`Scene::groups`].
    pub group: Option<usize>,
    /// Index into [`Scene::stages`].
    pub stage: Option<usize>,
    /// Whether the note rides the slide between its chain neighbours.
    pub attached: bool,
}

/// A keyframe of a stage property track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key<T> {
    /// Entity index.
    pub entity: usize,
    /// Time in seconds.
    pub time: f64,
    /// Easing toward the next key.
    pub ease: Ease,
    /// The value.
    pub value: T,
}

/// Lane span of a stage mask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mask {
    /// Centre lane.
    pub lane: f64,
    /// Half-width.
    pub size: f64,
}

/// Stage appearance values that animate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Lane background opacity.
    pub lane_alpha: f64,
    /// Judge line opacity.
    pub judge_alpha: f64,
    /// Lane divider opacity.
    pub division_alpha: f64,
    /// Note opacity.
    pub note_alpha: f64,
    /// Lane color (a note style value).
    pub lane_color: u8,
    /// Whether the lane is hidden and the judge line spans the screen.
    pub full_width: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            lane_alpha: 1.0,
            judge_alpha: 1.0,
            division_alpha: 1.0,
            note_alpha: 1.0,
            lane_color: 0,
            full_width: false,
        }
    }
}

/// A stage: a lane area notes play on.
#[derive(Clone, Debug, Default)]
pub struct Stage {
    /// Entity index.
    pub entity: usize,
    /// Display name.
    pub name: String,
    /// Whether the stage shows before its first mask key.
    pub from_start: bool,
    /// Whether the stage shows after its last mask key.
    pub until_end: bool,
    /// Mask keys.
    pub masks: Vec<Key<Mask>>,
    /// Pivot lane keys.
    pub pivots: Vec<Key<f64>>,
    /// Style keys.
    pub looks: Vec<Key<Look>>,
}

/// The state of a stage at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageState {
    /// Whether the stage is drawn.
    pub visible: bool,
    /// Lane span.
    pub mask: Mask,
    /// Lane notes on the stage are relative to.
    pub pivot: f64,
    /// Appearance.
    pub look: Look,
}

/// Index of the key in effect at `t` and its progress toward the next.
fn segment<T>(keys: &[Key<T>], t: f64) -> Option<(usize, Option<(usize, f64)>)> {
    let split = keys.partition_point(|k| k.time <= t);
    let a = split.checked_sub(1)?;
    let next = keys.get(split).map(|b| {
        (
            split,
            event_progress(keys[a].ease, t, keys[a].time, b.time, true, false),
        )
    });
    Some((a, next))
}

impl Stage {
    /// The stage at time `t`.
    #[must_use]
    pub fn at(&self, t: f64) -> StageState {
        let first = self.masks.first().map(|k| k.time);
        let last = self.masks.last().map(|k| k.time);
        let visible = (self.from_start || first.is_none_or(|f| t >= f))
            && (self.until_end || last.is_none_or(|l| t <= l));
        let mask = match segment(&self.masks, t) {
            Some((a, Some((b, p)))) => {
                let (a, b) = (self.masks[a].value, self.masks[b].value);
                Mask {
                    lane: lerp(a.lane, b.lane, p),
                    size: lerp(a.size, b.size, p),
                }
            }
            Some((a, None)) => self.masks[a].value,
            None => self.masks.first().map_or(
                Mask {
                    lane: 0.0,
                    size: DEFAULT_STAGE_SIZE,
                },
                |k| k.value,
            ),
        };
        let pivot = match segment(&self.pivots, t) {
            Some((a, Some((b, p)))) => lerp(self.pivots[a].value, self.pivots[b].value, p),
            Some((a, None)) => self.pivots[a].value,
            None => self.pivots.first().map_or(0.0, |k| k.value),
        };
        let look = match segment(&self.looks, t) {
            Some((a, Some((b, p)))) => {
                let (a, b) = (self.looks[a].value, self.looks[b].value);
                Look {
                    lane_alpha: lerp(a.lane_alpha, b.lane_alpha, p),
                    judge_alpha: lerp(a.judge_alpha, b.judge_alpha, p),
                    division_alpha: lerp(a.division_alpha, b.division_alpha, p),
                    note_alpha: lerp(a.note_alpha, b.note_alpha, p),
                    ..a
                }
            }
            Some((a, None)) => self.looks[a].value,
            None => self.looks.first().map_or_else(Look::default, |k| k.value),
        };
        StageState {
            visible,
            mask,
            pivot,
            look,
        }
    }
}

/// A chart resolved for drawing and editing.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// Seconds the audio leads level time by.
    pub bgm_offset: f64,
    /// Tempo map.
    pub tempo: Tempo,
    /// Tempo changes by beat.
    pub bpms: Vec<Bpm>,
    /// Timescale groups in document order.
    pub groups: Vec<Group>,
    /// Notes in document order, transient ones excluded.
    pub notes: Vec<Note>,
    /// Note index by entity index.
    pub note_of: HashMap<usize, usize>,
    /// Slide chains, connectors, ticks and sim lines.
    pub slides: Slides,
    /// Camera keyframes by time, rotation in radians.
    pub cameras: Vec<CameraKey>,
    /// Entity index of each camera keyframe.
    pub camera_entities: Vec<usize>,
    /// Stages in document order.
    pub stages: Vec<Stage>,
}

fn flag(e: &Entity, field: &str) -> bool {
    e.number_or(field, 0.0) != 0.0
}

/// Events in chain order from `first` through any of `kind`, then `loose` ones the chain
/// missed, sorted by beat.
fn chain(
    entities: &[Entity],
    names: &HashMap<&str, usize>,
    first: Option<usize>,
    kind: &[usize],
    loose: Vec<usize>,
) -> Vec<usize> {
    let mut out = Vec::with_capacity(loose.len());
    let mut at = first;
    while let Some(i) = at {
        if out.contains(&i) || kind.binary_search(&i).is_err() {
            break;
        }
        out.push(i);
        at = entities[i]
            .reference("next")
            .and_then(|n| names.get(n.raw()).copied());
    }
    let mut rest: Vec<usize> = loose.into_iter().filter(|i| !out.contains(i)).collect();
    rest.sort_by(|&a, &b| {
        entities[a]
            .number_or("#BEAT", 0.0)
            .total_cmp(&entities[b].number_or("#BEAT", 0.0))
    });
    out.extend(rest);
    out
}

/// Entity indices whose archetype is `archetype`, ascending.
fn of_kind(entities: &[Entity], archetype: &str) -> Vec<usize> {
    (0..entities.len())
        .filter(|&i| entities[i].is(archetype))
        .collect()
}

/// Stages and their scene index by entity index.
fn read_stages(
    entities: &[Entity],
    names: &HashMap<&str, usize>,
    tempo: &Tempo,
) -> (Vec<Stage>, HashMap<usize, usize>) {
    let lookup =
        |e: &Entity, field: &str| e.reference(field).and_then(|n| names.get(n.raw()).copied());
    let of = |archetype: &str| of_kind(entities, archetype);
    let mut stages = Vec::new();
    let mut stage_index = HashMap::new();
    let mask_entities = of("StageMaskChange");
    let pivot_entities = of("StagePivotChange");
    let style_entities = of("StageStyleChange");
    for (n, i) in of("Stage").into_iter().enumerate() {
        let e = &entities[i];
        // Events name their stage; ones that do not belong to the first stage.
        let mine = |list: &[usize]| {
            list.iter()
                .copied()
                .filter(|&c| lookup(&entities[c], "stage").map_or(n == 0, |s| s == i))
                .collect::<Vec<_>>()
        };
        let key_of = |c: usize| {
            (
                entities[c].number_or("#BEAT", 0.0),
                Ease::from_f64(entities[c].number_or("ease", 1.0)),
            )
        };
        let keys = |first: &str, list: &[usize]| {
            chain(entities, names, lookup(e, first), list, mine(list))
        };
        let masks = keys("firstMaskChange", &mask_entities)
            .into_iter()
            .map(|c| {
                let (beat, ease) = key_of(c);
                let value = Mask {
                    lane: entities[c].number_or("lane", 0.0),
                    size: entities[c].number_or("size", DEFAULT_STAGE_SIZE),
                };
                Key {
                    entity: c,
                    time: tempo.time(beat),
                    ease,
                    value,
                }
            })
            .collect();
        let pivots = keys("firstPivotChange", &pivot_entities)
            .into_iter()
            .map(|c| {
                let (beat, ease) = key_of(c);
                Key {
                    entity: c,
                    time: tempo.time(beat),
                    ease,
                    value: entities[c].number_or("lane", 0.0),
                }
            })
            .collect();
        let looks = keys("firstStyleChange", &style_entities)
            .into_iter()
            .map(|c| {
                let (beat, ease) = key_of(c);
                let s = &entities[c];
                let value = Look {
                    lane_alpha: s.number_or("laneAlpha", 1.0),
                    judge_alpha: s.number_or("judgeLineAlpha", 1.0),
                    division_alpha: s.number_or("divisionLineAlpha", 1.0),
                    note_alpha: s.number_or("noteAlpha", 1.0),
                    lane_color: Style::from_f64(s.number_or("laneColor", 0.0)).value(),
                    full_width: flag(s, "fullWidth"),
                };
                Key {
                    entity: c,
                    time: tempo.time(beat),
                    ease,
                    value,
                }
            })
            .collect();
        let name = e
            .reference("editorName")
            .map_or_else(|| format!("Stage {}", n + 1), |s| s.text().into_owned());
        stage_index.insert(i, stages.len());
        stages.push(Stage {
            entity: i,
            name,
            from_start: flag(e, "fromStart"),
            until_end: flag(e, "untilEnd"),
            masks,
            pivots,
            looks,
        });
    }

    (stages, stage_index)
}

/// Camera keys by time and their entity indices in chain order.
fn read_cameras(
    entities: &[Entity],
    names: &HashMap<&str, usize>,
    tempo: &Tempo,
) -> (Vec<CameraKey>, Vec<usize>) {
    let lookup =
        |e: &Entity, field: &str| e.reference(field).and_then(|n| names.get(n.raw()).copied());
    let of = |archetype: &str| of_kind(entities, archetype);
    let first_camera = of("Initialization")
        .first()
        .and_then(|&i| lookup(&entities[i], "firstCamera"));
    let all_cameras = of("CameraChange");
    let camera_entities = chain(
        entities,
        names,
        first_camera,
        &all_cameras,
        all_cameras.clone(),
    );
    let mut cameras: Vec<CameraKey> = camera_entities
        .iter()
        .map(|&i| {
            let c = &entities[i];
            CameraKey {
                time: tempo.time(c.number_or("#BEAT", 0.0)),
                lane: c.number_or("lane", 0.0),
                size: c.number_or("size", DEFAULT_CAMERA_SIZE).max(CAMERA_MIN_SIZE),
                zoom: c.number_or("zoom", 1.0),
                target_lane: c.number_or("zoomTargetLane", 0.0),
                target_y: c.number_or("zoomTargetY", 0.0),
                centered: c.number_or("zoomVerticalAlign", 0.0) == 1.0,
                rotate: c.number_or("rotate", 0.0).to_radians(),
                tilt: c.number_or("stageTilt", 1.0),
                ease: Ease::from_f64(c.number_or("ease", 1.0)),
            }
        })
        .collect();
    cameras.sort_by(|a, b| a.time.total_cmp(&b.time));

    (cameras, camera_entities)
}

/// Notes in document order and their index by entity index.
fn read_notes(
    entities: &[Entity],
    names: &HashMap<&str, usize>,
    tempo: &Tempo,
    group_index: &HashMap<usize, usize>,
    stage_index: &HashMap<usize, usize>,
) -> (Vec<Note>, HashMap<usize, usize>) {
    let lookup =
        |e: &Entity, field: &str| e.reference(field).and_then(|n| names.get(n.raw()).copied());
    let mut notes = Vec::new();
    let mut note_of = HashMap::new();
    for (i, e) in entities.iter().enumerate() {
        let Some(note_type) = NoteType::parse(&e.archetype()) else {
            continue;
        };
        if note_type.is_transient() {
            continue;
        }
        let beat = e.number_or("#BEAT", 0.0);
        note_of.insert(i, notes.len());
        notes.push(Note {
            entity: i,
            ty: note_type,
            beat,
            time: tempo.time(beat),
            lane: e.number_or("lane", 0.0),
            size: e.number_or("size", 1.0),
            direction: Direction::from_f64(e.number_or("direction", 0.0)),
            style: Style::from_f64(e.number_or("style", 0.0)),
            segment: Segment::from_f64(e.number_or("segmentKind", 0.0)),
            segment_alpha: e.number_or("segmentAlpha", 1.0),
            ease: Ease::from_f64(e.number_or("connectorEase", 1.0)),
            group: lookup(e, "#TIMESCALE_GROUP").and_then(|g| group_index.get(&g).copied()),
            stage: lookup(e, "stage").and_then(|s| stage_index.get(&s).copied()),
            attached: flag(e, "isAttached"),
        });
    }

    (notes, note_of)
}

impl Scene {
    /// Resolves `chart`.
    #[must_use]
    pub fn new(chart: &Chart) -> Self {
        let entities = chart.entities();
        let names = chart.names();
        let lookup =
            |e: &Entity, field: &str| e.reference(field).and_then(|n| names.get(n.raw()).copied());
        let of = |archetype: &str| of_kind(entities, archetype);

        let mut bpms: Vec<Bpm> = of("#BPM_CHANGE")
            .into_iter()
            .map(|i| Bpm {
                entity: i,
                beat: entities[i].number_or("#BEAT", 0.0),
                bpm: entities[i].number_or("#BPM", 0.0),
                meter: entities[i].number_or("meter", DEFAULT_METER),
            })
            .collect();
        bpms.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        let tempo = Tempo::new(bpms.iter().map(|b| (b.beat, b.bpm)));

        let change_entities = of("#TIMESCALE_CHANGE");
        let mut groups = Vec::new();
        let mut group_index = HashMap::new();
        for (n, i) in of("#TIMESCALE_GROUP").into_iter().enumerate() {
            let e = &entities[i];
            let members: Vec<usize> = change_entities
                .iter()
                .copied()
                .filter(|&c| lookup(&entities[c], "#TIMESCALE_GROUP") == Some(i))
                .collect();
            let changes = chain(
                entities,
                &names,
                lookup(e, "first"),
                &change_entities,
                members,
            );
            let typed: Vec<Change> = changes
                .iter()
                .map(|&c| {
                    let c = &entities[c];
                    Change {
                        beat: c.number_or("#BEAT", 0.0),
                        scale: c.number_or("#TIMESCALE", 1.0),
                        skip: c.number_or("#TIMESCALE_SKIP", 0.0),
                        ease: Ease::from_f64(c.number_or("#TIMESCALE_EASE", 0.0)),
                        transition: Transition::from_f64(c.number_or("transitionStyle", 0.0)),
                        hide: flag(c, "hideNotes"),
                    }
                })
                .collect();
            let (timeline, error) = match Timeline::new(&typed, &tempo) {
                Ok(t) => (t, None),
                Err(timeline_error) => (Timeline::identity(), Some(timeline_error)),
            };
            let name = e
                .reference("editorName")
                .map_or_else(|| format!("Group {}", n + 1), |s| s.text().into_owned());
            group_index.insert(i, groups.len());
            groups.push(Group {
                entity: i,
                name,
                force_speed: e.number_or("forceNoteSpeed", 0.0),
                changes,
                timeline,
                error,
            });
        }

        let (stages, stage_index) = read_stages(entities, &names, &tempo);
        let (cameras, camera_entities) = read_cameras(entities, &names, &tempo);

        let (notes, note_of) = read_notes(entities, &names, &tempo, &group_index, &stage_index);

        let slides = Slides::new(entities);
        let mut scene = Self {
            bgm_offset: chart.bgm_offset(),
            tempo,
            bpms,
            groups,
            notes,
            note_of,
            slides,
            cameras,
            camera_entities,
            stages,
        };
        scene.place_attached();
        scene
    }

    /// Moves attached notes onto the slide between their non-attached chain neighbours.
    fn place_attached(&mut self) {
        let mut placed = Vec::new();
        for chain in &self.slides.chains {
            let free: Vec<usize> = chain
                .iter()
                .filter_map(|e| self.note_of.get(e).copied())
                .collect();
            for (k, &n) in free.iter().enumerate() {
                if !self.notes[n].attached {
                    continue;
                }
                let head = free[..k].iter().rev().find(|&&m| !self.notes[m].attached);
                let tail = free[k + 1..].iter().find(|&&m| !self.notes[m].attached);
                let (Some(&h), Some(&t)) = (head, tail) else {
                    continue;
                };
                let anchor = |m: usize| {
                    let note = &self.notes[m];
                    Anchor {
                        beat: note.beat,
                        time: note.time,
                        lane: note.lane,
                        size: note.size,
                        elevation: 0.0,
                    }
                };
                let (head_anchor, tail_anchor) = (anchor(h), anchor(t));
                let fraction = slide::attach_fraction(&head_anchor, &tail_anchor, self.notes[n].time, 0.0);
                placed.push((n, slide::attach(self.notes[h].ease, &head_anchor, &tail_anchor, fraction)));
            }
        }
        for (n, (lane, size)) in placed {
            self.notes[n].lane = lane;
            self.notes[n].size = size;
        }
    }

    /// The timeline notes in `group` scroll by.
    #[must_use]
    pub fn timeline(&self, group: Option<usize>) -> &Timeline {
        static IDENTITY: std::sync::LazyLock<Timeline> =
            std::sync::LazyLock::new(Timeline::identity);
        group
            .and_then(|g| self.groups.get(g))
            .map_or(&IDENTITY, |g| &g.timeline)
    }

    /// The note an entity index names.
    #[must_use]
    pub fn note(&self, entity: usize) -> Option<&Note> {
        self.note_of.get(&entity).map(|&n| &self.notes[n])
    }

    /// The last hit time of any note, or 0.
    #[must_use]
    pub fn end_time(&self) -> f64 {
        self.notes.iter().map(|n| n.time).fold(0.0, f64::max)
    }

    /// A note's absolute lane at time `t`, adding its stage's pivot.
    #[must_use]
    pub fn lane_at(&self, note: &Note, t: f64) -> f64 {
        note.lane + note.stage.map_or(0.0, |s| self.stages[s].at(t).pivot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the local Ghost Train Next-SEKAI fixture"]
    fn resolves_next_sekai_chart() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../test-data/ghost-train-30101.json"
        );
        let text = std::fs::read_to_string(path).expect("read local Ghost Train fixture");
        let chart = Chart::parse(&text).unwrap();
        assert_eq!(
            chart.to_json(),
            text.trim_end(),
            "re-serialized level differs"
        );
        let scene = Scene::new(&chart);
        assert_eq!(scene.groups.len(), 7);
        assert!(scene.groups.iter().all(|g| g.error.is_none()));
        assert_eq!(
            scene.groups.iter().map(|g| g.changes.len()).sum::<usize>(),
            82
        );
        assert_eq!(scene.cameras.len(), 215);
        assert_eq!(scene.stages.len(), 1);
        assert_eq!(scene.stages[0].masks.len(), 119);
        assert_eq!(scene.notes.len(), 1692);
        assert!(scene.cameras.windows(2).all(|w| w[0].time <= w[1].time));
        assert!((scene.tempo.bpm(0.0) - 160.0).abs() < 1e-12);
    }

    #[test]
    fn attached_notes_ride_the_slide() {
        let mut chart = Chart::new();
        let mut head = Entity::new("NormalHeadTapNote");
        head.set_number("#BEAT", 0.0);
        head.set_number("lane", -4.0);
        head.set_reference("next", Some("m"));
        let mut mid = Entity::new("NormalTickNote");
        mid.set_name(Some("m"));
        mid.set_number("#BEAT", 1.0);
        mid.set_number("isAttached", 1.0);
        mid.set_reference("next", Some("t"));
        let mut tail = Entity::new("NormalTailReleaseNote");
        tail.set_name(Some("t"));
        tail.set_number("#BEAT", 2.0);
        tail.set_number("lane", 4.0);
        chart.entities_mut().extend([head, mid, tail]);
        let scene = Scene::new(&chart);
        let mid = scene.notes.iter().find(|n| n.attached).unwrap();
        assert!(mid.lane.abs() < 1e-12);
    }
}
