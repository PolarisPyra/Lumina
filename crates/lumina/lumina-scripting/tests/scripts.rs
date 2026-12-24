//! Runs the scripts shipped with Margrete and small fixtures through the script runner.

use std::path::{Path, PathBuf};

use lumina_scripting::{Element, RunErrorStatus, ScriptRunner, VariableKind, beat_value, load_scripts};

fn bundled_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../research/margrete/scripts/slide")
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-data/scripts").join(name)
}

/// Returns each variable's initial value the way the dialog's controls report it.
fn initial_values(kind: &VariableKind) -> i32 {
    match kind {
        VariableKind::Track(track) => track.value(track.default),
        VariableKind::Check { default } => i32::from(*default),
        VariableKind::Beat(beat) => {
            let division = lumina_scripting::BEAT_DIVISIONS[beat.initial_division_index().expect("division item")];
            beat_value(beat.measures, beat.numerator, division)
        }
    }
}

#[test]
fn bundled_scripts_are_listed_in_key_order_with_titles() {
    let scripts = load_scripts(&bundled_directory()).expect("scripts folder");
    let keys: Vec<_> = scripts.iter().map(|script| script.key.as_str()).collect();
    assert_eq!(keys, ["curve", "meandering", "noise", "zigzag"]);
    assert_eq!(scripts[3].title, "蛇腹 (Zigzag)");
    assert_eq!(scripts[0].header.variables.len(), 8);
}

#[test]
fn bundled_scripts_run_with_their_defaults() {
    for script in load_scripts(&bundled_directory()).expect("scripts folder") {
        let values: Vec<_> =
            script.header.variables.iter().map(|variable| (variable.name.as_str(), initial_values(&variable.kind))).collect();
        let elements = ScriptRunner::new(&script.path).run(values).unwrap_or_else(|error| panic!("{}: {error}", script.key));
        assert!(elements.len() >= 2, "{} produced {elements:?}", script.key);
        assert!(elements.windows(2).all(|pair| pair[0].tick < pair[1].tick));
        assert!(elements.iter().all(|e| (0..=15).contains(&e.x) && (1..=16 - e.x).contains(&e.width)));
    }
}

#[test]
fn zigzag_defaults_alternate_around_the_start() {
    let path = bundled_directory().join("zigzag.lua");
    let values = [
        ("length", 480),
        ("division", 16),
        ("beginWidth", 4),
        ("stepX1", 1),
        ("stepWidth1", 4),
        ("stepX2", -1),
        ("stepWidth2", 4),
    ];
    let elements = ScriptRunner::new(path).run(values).expect("zigzag runs");
    assert_eq!(elements.len(), 17);
    assert_eq!(elements[0], Element { x: 1, width: 4, tick: 0 });
    assert_eq!(elements[1], Element { x: 2, width: 4, tick: 30 });
    assert_eq!(elements[2], Element { x: 0, width: 4, tick: 60 });
    assert_eq!(elements[16], Element { x: 1, width: 4, tick: 480 });
}

#[test]
fn elements_are_clamped_filtered_and_state_persists() {
    let mut runner = ScriptRunner::new(fixture("state.lua"));
    let first = runner.run([("step", 2)]).expect("runs");
    assert_eq!(
        first,
        [Element { x: 0, width: 16, tick: 0 }, Element { x: 15, width: 1, tick: 10 }, Element { x: 3, width: 1, tick: 12 }]
    );
    let second = runner.run([("step", 2)]).expect("runs again");
    assert_eq!(second[2].tick, 14, "globals set by the script survive between runs");
}

#[test]
fn errors_report_the_runtime_status_and_lua_message() {
    let error = ScriptRunner::new(fixture("failing.lua")).run([]).expect_err("main raises");
    assert_eq!(error.status, RunErrorStatus::Runtime);
    assert!(error.message.ends_with("failing.lua:2: bad slide"), "{}", error.message);
    assert!(error.to_string().starts_with("Runtime error.\r\n"));

    let error = ScriptRunner::new(fixture("syntax.lua")).run([]).expect_err("no main");
    assert_eq!(error.message, "attempt to call a nil value");
}

#[test]
fn a_base_is_added_before_truncating_and_filtering() {
    let mut runner = ScriptRunner::new(fixture("offset.lua"));
    let relative = runner.run([]).expect("runs");
    assert_eq!(relative, [Element { x: 1, width: 1, tick: 0 }], "-10 is dropped and -0.5 truncates to 0");
    let absolute = runner.run_from(480, []).expect("runs from 480");
    assert_eq!(
        absolute,
        [Element { x: 0, width: 1, tick: 470 }, Element { x: 1, width: 1, tick: 479 }, Element { x: 2, width: 1, tick: 480 }]
    );
}
