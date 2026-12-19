//! Field editors for the selected entity.
//!
//! Each archetype lists the fields the engine reads, with their defaults and how to edit them;
//! any other numeric field the entity carries is shown as a plain number so nothing is hidden.

// Rust guideline compliant 2026-10-09

use gpui::SharedString;
use margrete_sekai::chart::{Datum, Entity};
use margrete_sekai::ease::Ease;
use margrete_sekai::kinds::{Direction, Effect, Layer, NoteType, Presentation, Style, Transition};

/// How a field is edited.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kind {
    /// A number in a text field.
    Number,
    /// On (1) or off (0).
    Flag,
    /// One of a named set of values.
    Choice(fn() -> Vec<(SharedString, f64)>),
}

/// One field an archetype uses.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spec {
    /// Field name in level data.
    pub field: &'static str,
    /// Label shown beside the editor.
    pub label: &'static str,
    /// Value the engine assumes when the field is absent.
    pub default: f64,
    /// Editor.
    pub kind: Kind,
}

const fn num(field: &'static str, label: &'static str, default: f64) -> Spec {
    Spec { field, label, default, kind: Kind::Number }
}

const fn flag(field: &'static str, label: &'static str) -> Spec {
    Spec { field, label, default: 0.0, kind: Kind::Flag }
}

const fn choice(field: &'static str, label: &'static str, default: f64, of: fn() -> Vec<(SharedString, f64)>) -> Spec {
    Spec { field, label, default, kind: Kind::Choice(of) }
}

fn eases() -> Vec<(SharedString, f64)> {
    Ease::ALL.iter().map(|e| (format!("{e:?}").into(), f64::from(e.value()))).collect()
}

macro_rules! choices {
    ($name:ident, $ty:ty) => {
        fn $name() -> Vec<(SharedString, f64)> {
            <$ty>::ALL.iter().map(|v| (SharedString::from(v.label()), f64::from(v.value()))).collect()
        }
    };
}

choices!(directions, Direction);
choices!(styles, Style);
choices!(effects, Effect);
choices!(layers, Layer);
choices!(presentations, Presentation);
choices!(transitions, Transition);

const NOTE: &[Spec] = &[
    num("#BEAT", "Beat", 0.0),
    num("lane", "Lane", 0.0),
    num("size", "Half-width", 1.0),
    choice("direction", "Flick", 0.0, directions),
    choice("style", "Color", 0.0, styles),
    num("segmentKind", "Segment kind", 0.0),
    num("segmentAlpha", "Segment alpha", 1.0),
    choice("connectorEase", "Connector ease", 1.0, eases),
    choice("segmentLayer", "Segment layer", 0.0, layers),
    choice("segmentPresentation", "Presentation", 0.0, presentations),
    choice("effectKind", "Sound", 0.0, effects),
    flag("isSeparator", "Separator"),
    flag("isAttached", "Attached"),
];

const BPM: &[Spec] = &[num("#BEAT", "Beat", 0.0), num("#BPM", "BPM", 120.0), num("meter", "Meter", 4.0)];

const TIMESCALE: &[Spec] = &[
    num("#BEAT", "Beat", 0.0),
    num("#TIMESCALE", "Scale", 1.0),
    num("#TIMESCALE_SKIP", "Skip", 0.0),
    choice("#TIMESCALE_EASE", "Ease", 0.0, eases),
    choice("transitionStyle", "Transition", 0.0, transitions),
    flag("hideNotes", "Hide notes"),
];

const GROUP: &[Spec] = &[num("forceNoteSpeed", "Forced speed", 0.0)];

const CAMERA: &[Spec] = &[
    num("#BEAT", "Beat", 0.0),
    num("lane", "Lane", 0.0),
    num("size", "Half-width", 6.0),
    num("zoom", "Zoom", 1.0),
    num("zoomTargetLane", "Zoom lane", 0.0),
    num("zoomTargetY", "Zoom depth", 0.0),
    flag("zoomVerticalAlign", "Centre zoom"),
    num("rotate", "Rotate (°)", 0.0),
    num("stageTilt", "Tilt", 1.0),
    choice("ease", "Ease", 1.0, eases),
];

const STAGE: &[Spec] = &[flag("fromStart", "From start"), flag("untilEnd", "Until end")];

const MASK: &[Spec] = &[
    num("#BEAT", "Beat", 0.0),
    num("lane", "Lane", 0.0),
    num("size", "Half-width", 6.0),
    choice("ease", "Ease", 1.0, eases),
];

const PIVOT: &[Spec] = &[num("#BEAT", "Beat", 0.0), num("lane", "Lane", 0.0), choice("ease", "Ease", 1.0, eases)];

const LOOK: &[Spec] = &[
    num("#BEAT", "Beat", 0.0),
    num("laneAlpha", "Lane alpha", 1.0),
    num("judgeLineAlpha", "Judge alpha", 1.0),
    num("divisionLineAlpha", "Divider alpha", 1.0),
    num("noteAlpha", "Note alpha", 1.0),
    choice("laneColor", "Lane color", 0.0, styles),
    flag("fullWidth", "Full width"),
    choice("ease", "Ease", 1.0, eases),
];

const INITIALIZATION: &[Spec] = &[num("initialLife", "Initial life", 1000.0)];

/// The fields `archetype` uses.
#[must_use]
pub(crate) fn specs(archetype: &str) -> &'static [Spec] {
    if NoteType::parse(archetype).is_some() {
        return NOTE;
    }
    match archetype {
        "#BPM_CHANGE" => BPM,
        "#TIMESCALE_CHANGE" => TIMESCALE,
        "#TIMESCALE_GROUP" => GROUP,
        "CameraChange" => CAMERA,
        "Stage" => STAGE,
        "StageMaskChange" => MASK,
        "StagePivotChange" => PIVOT,
        "StageStyleChange" => LOOK,
        "Initialization" => INITIALIZATION,
        _ => &[],
    }
}

/// One row of the inspector.
#[derive(Debug, Clone)]
pub(crate) struct Row {
    /// Field name.
    pub field: SharedString,
    /// Label.
    pub label: SharedString,
    /// Current value, or `None` when the field is absent.
    pub value: Option<f64>,
    /// Default when absent.
    pub default: f64,
    /// Editor.
    pub kind: Kind,
}

/// The inspector rows for `entity`: known fields first, then other numbers, then references.
#[must_use]
pub(crate) fn rows(entity: &Entity) -> (Vec<Row>, Vec<(SharedString, SharedString)>) {
    let archetype = entity.archetype();
    let specs = specs(&archetype);
    let mut rows: Vec<Row> = specs
        .iter()
        .map(|s| Row {
            field: s.field.into(),
            label: s.label.into(),
            value: entity.num(s.field),
            default: s.default,
            kind: s.kind,
        })
        .collect();
    let mut refs = Vec::new();
    for (field, datum) in entity.fields() {
        match datum {
            Some(Datum::Num(v)) if !specs.iter().any(|s| s.field == field) => rows.push(Row {
                field: field.to_string().into(),
                label: field.to_string().into(),
                value: Some(v),
                default: 0.0,
                kind: Kind::Number,
            }),
            Some(Datum::Ref(name)) => refs.push((field.to_string().into(), name.raw().to_owned().into())),
            _ => {}
        }
    }
    (rows, refs)
}

/// Reads a number typed into a field; empty text means "use the default".
#[must_use]
#[expect(clippy::option_option, reason = "outer None: not a number; inner None: empty, so the default applies")]
pub(crate) fn parse(text: &str) -> Option<Option<f64>> {
    let text = text.trim();
    if text.is_empty() {
        return Some(None);
    }
    text.parse::<f64>().ok().filter(|v| v.is_finite()).map(Some)
}

/// Text for a number: integers without a fraction, others as Rust prints them.
#[must_use]
pub(crate) fn show(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 { format!("{value:.0}") } else { value.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_rows_list_known_fields_then_extras() {
        let mut e = Entity::new("NormalTapNote");
        e.set_num("#BEAT", 2.0);
        e.set_num("custom", 5.0);
        e.set_ref("#TIMESCALE_GROUP", Some("1"));
        let (rows, refs) = rows(&e);
        assert_eq!(rows[0].value, Some(2.0));
        assert_eq!(rows[2].value, None);
        assert_eq!(rows.last().map(|r| r.field.as_ref()), Some("custom"));
        assert_eq!(refs, vec![("#TIMESCALE_GROUP".into(), "1".into())]);
    }

    #[test]
    fn parsing() {
        assert_eq!(parse(" 1.5 "), Some(Some(1.5)));
        assert_eq!(parse(""), Some(None));
        assert_eq!(parse("x"), None);
        assert_eq!(show(3.0), "3");
        assert_eq!(show(0.25), "0.25");
    }
}
