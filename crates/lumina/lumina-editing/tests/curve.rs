//! Curved scroll-speed changes (dialog 585).

// Rust guideline compliant 2026-10-09

use lumina_editing::Object;
use lumina_editing::curve::{self, CurvePoint, SpeedCurve, TEMPLATES};
use chunithm_charting::model::{Chart, ObjectId, ScrollSpeedChange, Tick};

#[test]
fn the_curve_runs_from_the_origin_to_the_far_corner() {
    let curve = SpeedCurve::default();
    assert_eq!((curve.begin, curve.end, curve.division), (1.0, 0.0, 10));
    assert_eq!(curve.at(0.0), CurvePoint::new(0.0, 0.0));
    assert_eq!(curve.at(1.0), CurvePoint::new(1.0, 1.0));
    // The default curve is symmetric about its middle.
    let middle = curve.at(0.5);
    assert!((middle.x - 0.5).abs() < 1e-12 && (middle.y - 0.5).abs() < 1e-12);
}

#[test]
fn the_curve_is_sampled_at_division_plus_two_parameters() {
    let curve = SpeedCurve { division: 30, ..SpeedCurve::default() };
    assert_eq!(curve.samples().len(), 32);
    let linear = SpeedCurve {
        begin: 2.0,
        a: CurvePoint::new(1.0 / 3.0, 1.0 / 3.0),
        b: CurvePoint::new(2.0 / 3.0, 2.0 / 3.0),
        end: 0.5,
        division: 3,
    };
    let changes = linear.changes();
    assert_eq!(changes.len(), 5);
    assert_eq!((changes[0], changes[4]), ((0, 2.0), (1920, 0.5)));
    assert!(changes.windows(2).all(|pair| pair[0].0 <= pair[1].0 && pair[0].1 > pair[1].1));
}

#[test]
fn the_offsets_are_truncated_toward_zero() {
    // OutCirc starts at A = (0, 0.55): the second sample is just past the cursor.
    let template = TEMPLATES[10];
    assert_eq!(template.name, "OutCirc");
    let curve = SpeedCurve { a: template.a, b: template.b, ..SpeedCurve::default() };
    let first = curve.at(1.0 / 11.0);
    #[expect(clippy::cast_possible_truncation, reason = "the test mirrors the truncation")]
    let expected = (first.x * curve::CURVE_TICKS) as i32;
    assert_eq!(curve.changes()[1].0, expected);
    assert!(f64::from(expected) <= first.x * curve::CURVE_TICKS);
}

#[test]
fn insert_sets_the_changes_and_selects_them() {
    let mut chart = Chart::default();
    chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 0, tick: Tick(0), speed: 1.0 });
    chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(1920), speed: 3.0 });
    let curve = SpeedCurve { begin: 1.0, end: 2.0, division: 1, ..SpeedCurve::default() };
    let selection = curve::insert(&mut chart, Tick(1920), 0, &curve);
    let mine: Vec<(i32, f64)> =
        chart.events.scroll_speeds.iter().filter(|e| e.timeline == 0).map(|e| (e.tick.0, e.speed)).collect();
    assert_eq!(mine, [(0, 1.0), (1920, 1.0), (2880, 1.5), (3840, 2.0)]);
    // The other timeline's change at the same tick is kept.
    assert!(
        chart
            .events
            .scroll_speeds
            .iter()
            .any(|e| e.timeline == 1 && e.tick == Tick(1920) && e.speed.to_bits() == 3.0f64.to_bits())
    );
    let selected: Vec<Tick> = selection
        .iter()
        .map(|o| match o {
            Object::ScrollSpeed(i) => chart.events.scroll_speeds[*i].tick,
            other => panic!("selected {other:?}"),
        })
        .collect();
    assert_eq!(selected, [Tick(1920), Tick(2880), Tick(3840)]);
}

#[test]
fn an_existing_change_takes_the_new_speed() {
    let mut chart = Chart::default();
    chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 0, tick: Tick(960), speed: 9.0 });
    let curve = SpeedCurve { begin: 1.0, end: 2.0, division: 1, ..SpeedCurve::default() };
    let selection = curve::insert(&mut chart, Tick(0), 0, &curve);
    assert_eq!(chart.events.scroll_speeds.len(), 3);
    assert_eq!(chart.events.scroll_speeds[1].speed, 1.5);
    assert_eq!(selection.iter().count(), 3);
}
