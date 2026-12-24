//! The library panel: the level's tempo, timescale, camera and stage tracks as lists.

// Rust guideline compliant 2026-10-09

use std::collections::HashSet;

use gpui::{AnyElement, ElementId, SharedString, Window, div, prelude::*, px};
use sekai_charting::chart::Chart;
use sekai_charting::layout::DEFAULT_CAMERA_SIZE;
use sekai_charting::scene::Scene;
use sekai_charting::timing::DEFAULT_METER;

use super::timeline::trim;
use super::workspace::Workspace;
use crate::button::Button;
use crate::chrome::{column, row};
use crate::design::{TypeScale, radius, size, ui};
use crate::icons::IconName;

/// Largest difference from the default meter that is still shown as it.
const METER_TOLERANCE: f64 = 1e-9;
/// Key tracks each stage lists: mask, pivot and style.
const TRACKS_PER_STAGE: usize = 3;
/// Percent in an opacity of 1.
const PERCENT: f64 = 100.0;
/// Text size of a row's beat in pixels.
const BEAT_TEXT_SIZE: f32 = 12.;

/// A track entity the library adds at the playhead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Add {
    /// A tempo change.
    Bpm,
    /// A new timescale group.
    Group,
    /// A timescale change in the group with this entity index.
    Change(usize),
    /// A camera key.
    Camera,
    /// A new stage.
    Stage,
    /// A lane-mask key of the stage with this entity index.
    Mask(usize),
    /// A pivot key of the stage with this entity index.
    Pivot(usize),
    /// A style key of the stage with this entity index.
    Look(usize),
}

/// A stage track: its name, what its add button adds, and its key rows.
type Track = (&'static str, Add, Vec<(usize, String)>);

/// What one library row shows and selects.
struct Item {
    entity: usize,
    beat: f64,
    label: SharedString,
}

/// Lists the tracks of `chart`; clicking a row selects its entity.
pub(super) fn render(
    chart: &Chart,
    scene: &Scene,
    selection: &HashSet<usize>,
    context: &mut Context<'_, Workspace>,
) -> AnyElement {
    let entities = chart.entities();
    let beat_of = |i: usize| entities.get(i).map_or(0.0, |e| e.number_or("#BEAT", 0.0));
    let number = |i: usize, field: &str, default: f64| {
        entities
            .get(i)
            .map_or(default, |e| e.number_or(field, default))
    };
    let mut list = column()
        .id("sekai-library")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px_2()
        .pb_3();

    list = list.child(header(
        "Tempo",
        "add-bpm",
        Some(Add::Bpm),
        "Add a tempo change at the playhead",
        context,
    ));
    for bpm in &scene.bpms {
        let meter = if (bpm.meter - DEFAULT_METER).abs() < METER_TOLERANCE {
            String::new()
        } else {
            format!("  {}/4", trim(bpm.meter))
        };
        let item = Item {
            entity: bpm.entity,
            beat: bpm.beat,
            label: format!("{} BPM{meter}", trim(bpm.bpm)).into(),
        };
        list = list.child(entry(&item, selection, context));
    }

    list = list.child(header(
        "Timescale",
        "add-group",
        Some(Add::Group),
        "Add a timescale group",
        context,
    ));
    for (n, group) in scene.groups.iter().enumerate() {
        let speed = if group.force_speed > 0.0 {
            format!("  speed {}", trim(group.force_speed))
        } else {
            String::new()
        };
        let title = Item {
            entity: group.entity,
            beat: 0.0,
            label: format!("{}{speed}", group.name).into(),
        };
        list = list.child(subheader(
            &title,
            ("add-change", n),
            Add::Change(group.entity),
            selection,
            context,
        ));
        if let Some(error) = &group.error {
            list = list.child(
                div()
                    .px_2()
                    .pb_1()
                    .type_caption()
                    .text_color(ui().danger)
                    .child(error.to_string()),
            );
        }
        for &change in &group.changes {
            let label = format!("×{}", trim(number(change, "#TIMESCALE", 1.0)));
            let item = Item {
                entity: change,
                beat: beat_of(change),
                label: label.into(),
            };
            list = list.child(entry(&item, selection, context));
        }
    }

    list = list.child(header(
        "Camera",
        "add-camera",
        Some(Add::Camera),
        "Add a camera key at the playhead",
        context,
    ));
    for &camera in &scene.camera_entities {
        let label = format!(
            "Lane {}  size {}  zoom ×{}",
            trim(number(camera, "lane", 0.0)),
            trim(number(camera, "size", DEFAULT_CAMERA_SIZE)),
            trim(number(camera, "zoom", 1.0))
        );
        let item = Item {
            entity: camera,
            beat: beat_of(camera),
            label: label.into(),
        };
        list = list.child(entry(&item, selection, context));
    }

    list = list.child(header(
        "Stages",
        "add-stage",
        Some(Add::Stage),
        "Add a stage",
        context,
    ));
    for (n, stage) in scene.stages.iter().enumerate() {
        let title = Item {
            entity: stage.entity,
            beat: 0.0,
            label: stage.name.clone().into(),
        };
        list = list.child(stage_title(&title, selection, context));
        let tracks: [Track; TRACKS_PER_STAGE] = [
            (
                "Mask",
                Add::Mask(stage.entity),
                stage
                    .masks
                    .iter()
                    .map(|k| {
                        (
                            k.entity,
                            format!("Lane {}  size {}", trim(k.value.lane), trim(k.value.size)),
                        )
                    })
                    .collect(),
            ),
            (
                "Pivot",
                Add::Pivot(stage.entity),
                stage
                    .pivots
                    .iter()
                    .map(|k| (k.entity, format!("Lane {}", trim(k.value))))
                    .collect(),
            ),
            (
                "Style",
                Add::Look(stage.entity),
                stage
                    .looks
                    .iter()
                    .map(|k| {
                        (
                            k.entity,
                            format!(
                                "Lanes {}%  notes {}%",
                                trim(k.value.lane_alpha * PERCENT),
                                trim(k.value.note_alpha * PERCENT)
                            ),
                        )
                    })
                    .collect(),
            ),
        ];
        for (t, (name, add, keys)) in tracks.into_iter().enumerate() {
            list = list.child(track(name, ("add-key", n * TRACKS_PER_STAGE + t), add, context));
            for (entity, label) in keys {
                let item = Item {
                    entity,
                    beat: beat_of(entity),
                    label: label.into(),
                };
                list = list.child(entry(&item, selection, context));
            }
        }
    }
    list.into_any_element()
}

/// A section title with an optional add button.
fn header(
    title: &'static str,
    id: &'static str,
    add: Option<Add>,
    tip: &'static str,
    context: &mut Context<'_, Workspace>,
) -> AnyElement {
    row()
        .h(px(size::PANE_HEADER))
        .mt_2()
        .px_2()
        .justify_between()
        .child(div().type_caption().child(title))
        .children(add.map(|add| {
            Button::new(id)
                .icon(IconName::Plus)
                .ghost()
                .xsmall()
                .tooltip(tip)
                .on_click(context.listener(move |this, _, _, context| this.add(add, context)))
        }))
        .into_any_element()
}

/// A group row: selectable, with an add button for its keys.
fn subheader(
    item: &Item,
    id: (&'static str, usize),
    add: Add,
    selection: &HashSet<usize>,
    context: &mut Context<'_, Workspace>,
) -> AnyElement {
    row()
        .gap_1()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(line(item, true, selection, context)),
        )
        .child(
            Button::new(ElementId::NamedInteger(id.0.into(), id.1 as u64))
                .icon(IconName::Plus)
                .ghost()
                .xsmall()
                .tooltip("Add a key at the playhead")
                .on_click(context.listener(move |this, _, _, context| this.add(add, context))),
        )
        .into_any_element()
}

/// A stage row.
fn stage_title(
    item: &Item,
    selection: &HashSet<usize>,
    context: &mut Context<'_, Workspace>,
) -> AnyElement {
    line(item, true, selection, context)
}

/// A stage track title with its add button.
fn track(
    name: &'static str,
    id: (&'static str, usize),
    add: Add,
    context: &mut Context<'_, Workspace>,
) -> AnyElement {
    row()
        .h(px(size::CONTROL))
        .pl_4()
        .justify_between()
        .child(div().type_caption().child(name))
        .child(
            Button::new(ElementId::NamedInteger(id.0.into(), id.1 as u64))
                .icon(IconName::Plus)
                .ghost()
                .xsmall()
                .tooltip("Add a key at the playhead")
                .on_click(context.listener(move |this, _, _, context| this.add(add, context))),
        )
        .into_any_element()
}

/// A key row: its value and beat.
fn entry(item: &Item, selection: &HashSet<usize>, context: &mut Context<'_, Workspace>) -> AnyElement {
    line(item, false, selection, context)
}

fn line(
    item: &Item,
    title: bool,
    selection: &HashSet<usize>,
    context: &mut Context<'_, Workspace>,
) -> AnyElement {
    let t = ui();
    let (entity, beat) = (item.entity, item.beat);
    let selected = selection.contains(&entity);
    let label = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .child(item.label.clone());
    row()
        .id(ElementId::NamedInteger(
            "library-entity".into(),
            entity as u64,
        ))
        .h(px(size::ROW))
        .px_2()
        .gap_2()
        .rounded(px(radius::CONTROL))
        .cursor_pointer()
        .when(title, TypeScale::type_body)
        .when(!title, |r| r.pl_4().type_metadata().text_color(t.text))
        .hover(|s| s.bg(t.hover))
        .when(selected, |r| r.bg(t.selected))
        .child(label)
        .when(!title, |r| {
            r.child(
                div()
                    .flex_none()
                    .type_mono()
                    .text_size(px(BEAT_TEXT_SIZE))
                    .text_color(t.text_muted)
                    .child(trim(beat)),
            )
        })
        .on_click(
            context.listener(move |this: &mut Workspace, _, _: &mut Window, context| {
                this.pick(entity, beat, context);
            }),
        )
        .into_any_element()
}
