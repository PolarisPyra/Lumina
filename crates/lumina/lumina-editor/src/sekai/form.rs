//! The inspector panel: a form for the selected entity's fields.

// Rust guideline compliant 2026-10-09

use gpui::{
    AnyElement, ElementId, Entity, SharedString, Subscription, Window, div, prelude::*, px,
};
use sekai_charting::chart::Chart;
use sekai_charting::kinds::NoteType;
use sekai_charting::scene::Scene;

use super::inspector::{self, Kind};
use super::workspace::Workspace;
use crate::chrome::{column, row};
use crate::design::{TypeScale as _, size, ui};
use crate::input::{Input, InputEvent, InputState};
use crate::select::{Select, SelectItem, SelectState, Selected};
use crate::toggle::Toggle;

/// Largest difference between a field's number and the choice that shows it.
const CHOICE_TOLERANCE: f64 = 1e-9;

/// What the inspector shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    /// Nothing is selected: the level's own fields.
    Level,
    /// One entity.
    Entity(usize),
    /// Several entities.
    Many(usize),
}

/// A drop-down entry: a label and the number it stores.
#[derive(Debug, Clone)]
struct Choice {
    label: SharedString,
    value: f64,
}

impl SelectItem for Choice {
    type Value = f64;

    fn value(&self) -> &f64 {
        &self.value
    }

    fn title(&self) -> SharedString {
        self.label.clone()
    }
}

/// The control a field edits with.
enum Control {
    Number(Entity<InputState>),
    Flag(bool),
    Choice(Entity<SelectState<Choice>>),
}

/// A note membership field, its label, and the owners to choose from.
type Picker = (&'static str, &'static str, Vec<(usize, String)>);

struct Field {
    name: SharedString,
    label: SharedString,
    control: Control,
}

/// The built form; rebuilt when the target or the level changes.
pub(super) struct Form {
    key: (Target, u64),
    title: SharedString,
    fields: Vec<Field>,
    links: Vec<(SharedString, SharedString)>,
    subscriptions: Vec<Subscription>,
}

/// Field label width.
const LABEL_WIDTH: f32 = 112.0;

impl Form {
    /// The target and level revision the form was built for.
    pub(super) const fn key(&self) -> (Target, u64) {
        self.key
    }

    /// Builds the form for `target` in `chart` at `revision`.
    pub(super) fn build(
        target: Target,
        revision: u64,
        chart: &Chart,
        scene: &Scene,
        window: &mut Window,
        context: &mut Context<'_, Workspace>,
    ) -> Self {
        let mut form = Self {
            key: (target, revision),
            title: SharedString::default(),
            fields: Vec::new(),
            links: Vec::new(),
            subscriptions: Vec::new(),
        };
        match target {
            Target::Many(n) => form.title = format!("{n} selected").into(),
            Target::Level => {
                form.title = "Level".into();
                form.number(
                    target,
                    "bgmOffset".into(),
                    "BGM offset".into(),
                    Some(chart.bgm_offset()),
                    0.0,
                    window,
                    context,
                );
            }
            Target::Entity(index) => {
                let Some(entity) = chart.entities().get(index) else {
                    return form;
                };
                let archetype = entity.archetype();
                form.title = archetype.to_string().into();
                let (rows, links) = inspector::rows(entity);
                for row in rows {
                    match row.kind {
                        Kind::Number => form.number(
                            target,
                            row.field,
                            row.label,
                            row.value,
                            row.default,
                            window,
                            context,
                        ),
                        Kind::Flag => form.fields.push(Field {
                            name: row.field,
                            label: row.label,
                            control: Control::Flag(row.value.unwrap_or(row.default) != 0.0),
                        }),
                        Kind::Choice(of) => {
                            let choices: Vec<Choice> = of()
                                .into_iter()
                                .map(|(label, value)| Choice { label, value })
                                .collect();
                            let current = row.value.unwrap_or(row.default);
                            form.choice(target, row.field, row.label, choices, current, window, context);
                        }
                    }
                }
                if NoteType::parse(&archetype).is_some() {
                    form.membership(index, chart, scene, window, context);
                }
                form.links = links;
            }
        }
        form
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one field's description and the view context"
    )]
    fn number(
        &mut self,
        target: Target,
        field: SharedString,
        label: SharedString,
        value: Option<f64>,
        default: f64,
        window: &mut Window,
        context: &mut Context<'_, Workspace>,
    ) {
        let state = context.new(|context| {
            let mut state = InputState::new(window, context).placeholder(inspector::show(default));
            if let Some(value) = value {
                state.set_value(inspector::show(value), window, context);
            }
            state
        });
        let name = field.clone();
        self.subscriptions.push(context.subscribe_in(
            &state,
            window,
            move |this, state, event: &InputEvent, _, context| {
                if matches!(event, InputEvent::PressEnter | InputEvent::Blur) {
                    let text = state.read(context).value();
                    this.commit_text(target, &name, &text, context);
                }
            },
        ));
        self.fields.push(Field {
            name: field,
            label,
            control: Control::Number(state),
        });
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one field's description and the view context"
    )]
    fn choice(
        &mut self,
        target: Target,
        field: SharedString,
        label: SharedString,
        choices: Vec<Choice>,
        current: f64,
        window: &mut Window,
        context: &mut Context<'_, Workspace>,
    ) {
        let at = choices
            .iter()
            .position(|c| (c.value - current).abs() < CHOICE_TOLERANCE);
        let state = context.new(|context| SelectState::new(choices, at, context));
        let name = field.clone();
        self.subscriptions.push(context.subscribe_in(
            &state,
            window,
            move |this, _, event: &Selected<f64>, _, context| {
                this.set_field(target, &name, Some(event.0), context);
            },
        ));
        self.fields.push(Field {
            name: field,
            label,
            control: Control::Choice(state),
        });
    }

    /// Group and stage pickers for a note, when the level has more than one.
    fn membership(
        &mut self,
        note: usize,
        chart: &Chart,
        scene: &Scene,
        window: &mut Window,
        context: &mut Context<'_, Workspace>,
    ) {
        let entity = &chart.entities()[note];
        let names = chart.names();
        let owner = |field: &str| {
            entity
                .reference(field)
                .and_then(|n| names.get(n.raw()).copied())
        };
        let sets: [Picker; 2] = [
            (
                "#TIMESCALE_GROUP",
                "Group",
                scene
                    .groups
                    .iter()
                    .map(|g| (g.entity, g.name.clone()))
                    .collect(),
            ),
            (
                "stage",
                "Stage",
                scene
                    .stages
                    .iter()
                    .map(|s| (s.entity, s.name.clone()))
                    .collect(),
            ),
        ];
        for (field, label, options) in sets {
            if options.len() < 2 {
                continue;
            }
            let current = owner(field);
            #[expect(
                clippy::cast_precision_loss,
                reason = "entity indices are far below 2^52"
            )]
            let choices: Vec<Choice> = options
                .iter()
                .map(|(e, name)| Choice {
                    label: name.clone().into(),
                    value: *e as f64,
                })
                .collect();
            let at = options.iter().position(|(e, _)| Some(*e) == current);
            let state = context.new(|context| SelectState::new(choices, at, context));
            self.subscriptions.push(context.subscribe_in(
                &state,
                window,
                move |this, _, event: &Selected<f64>, _, context| {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "the value is an entity index"
                    )]
                    this.link_field(note, field, event.0 as usize, context);
                },
            ));
            self.fields.push(Field {
                name: field.into(),
                label: label.into(),
                control: Control::Choice(state),
            });
        }
    }

    /// The form's element.
    pub(super) fn render(&self, context: &mut Context<'_, Workspace>) -> AnyElement {
        let t = ui();
        let mut body = column()
            .id("sekai-inspector")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px_3()
            .pb_3()
            .gap_1();
        body = body.child(
            row()
                .h(px(size::PANE_HEADER))
                .type_section()
                .child(self.title.clone()),
        );
        if let (Target::Many(_), _) = self.key {
            body = body.child(div().type_metadata().child(
                "Arrow keys move the selection; Delete removes it; C and F flip critical and fake.",
            ));
        }
        for (n, field) in self.fields.iter().enumerate() {
            body = body.child(
                row()
                    .min_h(px(size::FIELD))
                    .gap_2()
                    .child(
                        div()
                            .w(px(LABEL_WIDTH))
                            .flex_none()
                            .type_metadata()
                            .child(field.label.clone()),
                    )
                    .child(div().flex_1().min_w_0().child(self.control(n, field, context))),
            );
        }
        if !self.links.is_empty() {
            body = body.child(div().pt_2().type_caption().child("References"));
            for (field, name) in &self.links {
                body = body.child(
                    row()
                        .h(px(size::CONTROL))
                        .gap_2()
                        .child(
                            div()
                                .w(px(LABEL_WIDTH))
                                .flex_none()
                                .type_metadata()
                                .child(field.clone()),
                        )
                        .child(
                            div()
                                .type_mono()
                                .text_color(t.text_secondary)
                                .child(name.clone()),
                        ),
                );
            }
        }
        body.into_any_element()
    }

    fn control(&self, n: usize, field: &Field, context: &mut Context<'_, Workspace>) -> AnyElement {
        let target = self.key.0;
        match &field.control {
            Control::Number(state) => Input::number(state).into_any_element(),
            Control::Choice(state) => Select::new(state, context).into_any_element(),
            Control::Flag(on) => {
                let name = field.name.clone();
                let view = context.entity().downgrade();
                Toggle::switch(ElementId::NamedInteger("sekai-flag".into(), n as u64))
                    .checked(*on)
                    .on_click(move |&checked, _, context| {
                        view.update(context, |this, context| {
                            this.set_field(target, &name, Some(f64::from(u8::from(checked))), context);
                        })
                        .ok();
                    })
                    .into_any_element()
            }
        }
    }
}
