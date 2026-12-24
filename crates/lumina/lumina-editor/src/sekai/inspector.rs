//! Field editors for the selected entity.
//!
//! Each archetype lists the fields the engine reads, with their defaults and how to edit them;
//! any other numeric field the entity carries is shown as a plain number so nothing is hidden.

// Rust guideline compliant 2026-10-09

use gpui::SharedString;
use sekai_charting::chart::{Datum, Entity};
use sekai_charting::ease::Ease;
use sekai_charting::kinds::{Direction, Effect, Layer, NoteType, Presentation, Style, Transition};
use sekai_charting::layout::{DEFAULT_CAMERA_SIZE, DEFAULT_STAGE_SIZE};
use sekai_charting::timing::DEFAULT_METER;

/// Tempo assumed when a tempo change has none, in beats per minute.
const DEFAULT_TEMPO: f64 = 120.0;
/// Life a level starts with when it does not say.
const DEFAULT_INITIAL_LIFE: f64 = 1000.0;
/// Whole numbers from this size on are printed as Rust prints them.
const PLAIN_INTEGER_LIMIT: f64 = 1e15;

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
pub(crate) struct Specification {
    /// Field name in level data.
    pub field: &'static str,
    /// Label shown beside the editor.
    pub label: &'static str,
    /// Value the engine assumes when the field is absent.
    pub default: f64,
    /// Editor.
    pub kind: Kind,
}

const fn number(field: &'static str, label: &'static str, default: f64) -> Specification {
    Specification {
        field,
        label,
        default,
        kind: Kind::Number,
    }
}

const fn flag(field: &'static str, label: &'static str) -> Specification {
    Specification {
        field,
        label,
        default: 0.0,
        kind: Kind::Flag,
    }
}

const fn choice(
    field: &'static str,
    label: &'static str,
    default: f64,
    of: fn() -> Vec<(SharedString, f64)>,
) -> Specification {
    Specification {
        field,
        label,
        default,
        kind: Kind::Choice(of),
    }
}

fn eases() -> Vec<(SharedString, f64)> {
    Ease::ALL
        .iter()
        .map(|e| (format!("{e:?}").into(), f64::from(e.value())))
        .collect()
}

macro_rules! choices {
    ($name:ident, $ty:ty) => {
        fn $name() -> Vec<(SharedString, f64)> {
            <$ty>::ALL
                .iter()
                .map(|v| (SharedString::from(v.label()), f64::from(v.value())))
                .collect()
        }
    };
}

choices!(directions, Direction);
choices!(styles, Style);
choices!(effects, Effect);
choices!(layers, Layer);
choices!(presentations, Presentation);
choices!(transitions, Transition);

const NOTE: &[Specification] = &[
    number("#BEAT", "Beat", 0.0),
    number("lane", "Lane", 0.0),
    number("size", "Half-width", 1.0),
    choice("direction", "Flick", 0.0, directions),
    choice("style", "Color", 0.0, styles),
    number("segmentKind", "Segment kind", 0.0),
    number("segmentAlpha", "Segment alpha", 1.0),
    choice("connectorEase", "Connector ease", 1.0, eases),
    choice("segmentLayer", "Segment layer", 0.0, layers),
    choice("segmentPresentation", "Presentation", 0.0, presentations),
    choice("effectKind", "Sound", 0.0, effects),
    flag("isSeparator", "Separator"),
    flag("isAttached", "Attached"),
];

const BPM: &[Specification] = &[
    number("#BEAT", "Beat", 0.0),
    number("#BPM", "BPM", DEFAULT_TEMPO),
    number("meter", "Meter", DEFAULT_METER),
];

const TIMESCALE: &[Specification] = &[
    number("#BEAT", "Beat", 0.0),
    number("#TIMESCALE", "Scale", 1.0),
    number("#TIMESCALE_SKIP", "Skip", 0.0),
    choice("#TIMESCALE_EASE", "Ease", 0.0, eases),
    choice("transitionStyle", "Transition", 0.0, transitions),
    flag("hideNotes", "Hide notes"),
];

const GROUP: &[Specification] = &[number("forceNoteSpeed", "Forced speed", 0.0)];

const CAMERA: &[Specification] = &[
    number("#BEAT", "Beat", 0.0),
    number("lane", "Lane", 0.0),
    number("size", "Half-width", DEFAULT_CAMERA_SIZE),
    number("zoom", "Zoom", 1.0),
    number("zoomTargetLane", "Zoom lane", 0.0),
    number("zoomTargetY", "Zoom depth", 0.0),
    flag("zoomVerticalAlign", "Centre zoom"),
    number("rotate", "Rotate (°)", 0.0),
    number("stageTilt", "Tilt", 1.0),
    choice("ease", "Ease", 1.0, eases),
];

const STAGE: &[Specification] = &[
    flag("fromStart", "From start"),
    flag("untilEnd", "Until end"),
];

const MASK: &[Specification] = &[
    number("#BEAT", "Beat", 0.0),
    number("lane", "Lane", 0.0),
    number("size", "Half-width", DEFAULT_STAGE_SIZE),
    choice("ease", "Ease", 1.0, eases),
];

const PIVOT: &[Specification] = &[
    number("#BEAT", "Beat", 0.0),
    number("lane", "Lane", 0.0),
    choice("ease", "Ease", 1.0, eases),
];

const LOOK: &[Specification] = &[
    number("#BEAT", "Beat", 0.0),
    number("laneAlpha", "Lane alpha", 1.0),
    number("judgeLineAlpha", "Judge alpha", 1.0),
    number("divisionLineAlpha", "Divider alpha", 1.0),
    number("noteAlpha", "Note alpha", 1.0),
    choice("laneColor", "Lane color", 0.0, styles),
    flag("fullWidth", "Full width"),
    choice("ease", "Ease", 1.0, eases),
];

const INITIALIZATION: &[Specification] = &[number("initialLife", "Initial life", DEFAULT_INITIAL_LIFE)];

/// The fields `archetype` uses.
#[must_use]
pub(crate) fn specifications(archetype: &str) -> &'static [Specification] {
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
    let specifications = specifications(&archetype);
    let mut rows: Vec<Row> = specifications
        .iter()
        .map(|s| Row {
            field: s.field.into(),
            label: s.label.into(),
            value: entity.number(s.field),
            default: s.default,
            kind: s.kind,
        })
        .collect();
    let mut references = Vec::new();
    for (field, datum) in entity.fields() {
        match datum {
            Some(Datum::Number(v)) if !specifications.iter().any(|s| s.field == field) => rows.push(Row {
                field: field.to_string().into(),
                label: field.to_string().into(),
                value: Some(v),
                default: 0.0,
                kind: Kind::Number,
            }),
            Some(Datum::Reference(name)) => {
                references.push((field.to_string().into(), name.raw().to_owned().into()));
            }
            _ => {}
        }
    }
    (rows, references)
}

/// Reads a number typed into a field; empty text means "use the default".
#[must_use]
#[expect(
    clippy::option_option,
    reason = "outer None: not a number; inner None: empty, so the default applies"
)]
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
    if value.fract() == 0.0 && value.abs() < PLAIN_INTEGER_LIMIT {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_rows_list_known_fields_then_extras() {
        let mut e = Entity::new("NormalTapNote");
        e.set_number("#BEAT", 2.0);
        e.set_number("custom", 5.0);
        e.set_reference("#TIMESCALE_GROUP", Some("1"));
        let (rows, references) = rows(&e);
        assert_eq!(rows[0].value, Some(2.0));
        assert_eq!(rows[2].value, None);
        assert_eq!(rows.last().map(|r| r.field.as_ref()), Some("custom"));
        assert_eq!(references, vec![("#TIMESCALE_GROUP".into(), "1".into())]);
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
