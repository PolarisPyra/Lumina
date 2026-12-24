//! Tests for the `.ugc` import (`docs/formats.md` §3).
//!
//! The expected charts follow the decompiled importer; they have not yet been compared with
//! charts loaded by Margrete itself (see the parity checklist).

// Rust guideline compliant 2026-10-09

use umiguri_charting::{Upgrade, UpgradeKind, ugc};
use chunithm_charting::model::{
    BpmChange, CRUSH_HEAD_ONLY, Chart, Direction, ExAttribute, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, Tick,
    TimeSignature,
};

fn note(kind: NoteKind, attribute: LongAttribute, tick: i32, x: i32, width: i32) -> Note {
    Note::new(kind, attribute, Tick(tick), x, width)
}

fn read(text: &str) -> ugc::Import {
    ugc::read(text.as_bytes()).unwrap()
}

#[test]
fn export_then_import_keeps_the_chart() {
    let mut chart = Chart::new_default();
    chart.metadata.title = "Title".into();
    chart.metadata.comment = "a\r\n\r\nb\r\n".into();
    chart.events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 2, numerator: 3, denominator: 4 });
    chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(4000), speed: 0.5 });

    let mut tap = note(NoteKind::Tap, LongAttribute::None, 480, 0, 4);
    let mut air = note(NoteKind::Air, LongAttribute::None, 480, 0, 4);
    air.direction = Direction::Up;
    air.ex_attribute = ExAttribute::Invert;
    let mut air_hold = note(NoteKind::AirHold, LongAttribute::Begin, 480, 0, 4);
    air_hold.children.push(note(NoteKind::AirHold, LongAttribute::EndNoAction, 960, 0, 4));
    air.children.push(air_hold);
    tap.children.push(air);

    let mut hold = note(NoteKind::Hold, LongAttribute::Begin, 960, 4, 2);
    hold.children.push(note(NoteKind::Hold, LongAttribute::End, 1440, 4, 2));

    let mut crush = note(NoteKind::AirCrush, LongAttribute::Begin, 1920, -2, 20);
    crush.height = 80;
    crush.variation = 4;
    crush.crush_interval = CRUSH_HEAD_ONLY;
    crush.timeline = 1;
    let mut end = note(NoteKind::AirCrush, LongAttribute::End, 2400, 0, 16);
    end.height = 400;
    end.timeline = 1;
    crush.children.push(end);
    chart.notes = vec![tap, hold, crush];

    let import = read(&ugc::write(&chart, true));
    assert!(!import.legacy);

    // What the format does not carry comes back as Margrete's import leaves it: blank comment
    // lines are dropped (`@CMT` with no value is skipped), notes without a height field keep the
    // constructor's 80, and the AIR-HOLD begin is a copy of its AIR, invert flag included.
    let mut want = chart;
    want.metadata.comment = "a\r\nb\r\n".into();
    let tap = &mut want.notes[0];
    tap.height = IMPORT_HEIGHT;
    let air = &mut tap.children[0];
    air.height = IMPORT_HEIGHT;
    let air_hold = &mut air.children[0];
    air_hold.height = IMPORT_HEIGHT;
    air_hold.ex_attribute = ExAttribute::Invert;
    air_hold.children[0].height = IMPORT_HEIGHT;
    let hold = &mut want.notes[1];
    hold.height = IMPORT_HEIGHT;
    hold.children[0].height = IMPORT_HEIGHT;
    assert_eq!(import.chart, want);
}

/// Height of an imported note whose line has no height field, at `@FLAG HIPRECISION TRUE`.
const IMPORT_HEIGHT: i32 = 80;

/// The same at low precision, where the stored height is scaled by 10.
const IMPORT_HEIGHT_LOW: i32 = 800;

#[test]
fn version_1_lines() {
    let import = read(
        "@VER\t1\n@TICKS\t480\n@BPM\t0'0\t150\n\
         #0'0\tts\t2\t4\n\
         #0'0\tas\t2\t4\tU\tIV\n\
         #1'0\thb\t0\t3\t7\n\
         #1'960\the\t7\n",
    );
    assert!(import.legacy);
    let chart = import.chart;
    assert_eq!(chart.events.bpm_changes, [BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 150.0 }]);

    let mut tap = note(NoteKind::Tap, LongAttribute::None, 0, 2, 4);
    tap.height = IMPORT_HEIGHT_LOW;
    let mut air = note(NoteKind::Air, LongAttribute::None, 0, 2, 4);
    air.direction = Direction::Up;
    air.ex_attribute = ExAttribute::Invert;
    // Version 1 AIRs on a ground note get height 8, scaled by 10.
    air.height = 80;
    tap.children.push(air);
    let mut hold = note(NoteKind::Hold, LongAttribute::Begin, 1920, 0, 3);
    hold.height = IMPORT_HEIGHT_LOW;
    let mut end = note(NoteKind::Hold, LongAttribute::End, 1920 + 960, 0, 3);
    end.height = IMPORT_HEIGHT_LOW;
    hold.children.push(end);
    assert_eq!(chart.notes, [tap, hold]);
}

#[test]
fn version_2_lines_sort_by_tick() {
    let import = read("@VER\t2\n@TICKS\t480\n#1'0\tts24\n#0'0\tds13\n");
    let ticks: Vec<_> = import.chart.notes.iter().map(|n| (n.kind, n.tick, n.x, n.width)).collect();
    assert_eq!(ticks, [(NoteKind::Damage, Tick(0), 1, 3), (NoteKind::Tap, Tick(1920), 2, 4)]);
}

#[test]
fn unknown_lines_are_ignored() {
    // The byte-order mark hides the first `@`, so the second `@VER` is the one that counts.
    let import = read("\u{FEFF}@VER\t1\n@VER\t9\n@NOPE\t1\n' comment\n@TITLE\n@ARTIST\tA\n#\t\n");
    assert!(!import.legacy);
    assert_eq!(import.chart.metadata.title, "");
    assert_eq!(import.chart.metadata.artist, "A");
    assert_eq!(import.chart.notes, []);
}

#[test]
fn errors_where_margrete_crashes() {
    for text in ["@VER\t9\n@\n", "@VER\t9\n#\n", "@VER\t9\n@BPM\t\t120\n", "@VER\t9\n@TICKS\t0\n#0'1:t04\n"] {
        assert!(ugc::read(text.as_bytes()).is_err(), "{text:?}");
    }
}

#[test]
fn legacy_files_are_upgraded() {
    // An ExTAP with the retired Out-In effect, and an AIR-CRUSH whose head and end carry the
    // version 1 activity flag with a step evenly between them.
    let import = read(
        "@VER\t1\n@TICKS\t480\n\
         #0'0\tes\t2\t4\tOI\n\
         #1'0\tCB\t0\t4\t8\tACT\t1\n\
         #1'240\tCA\t1\n\
         #1'480\tCE\t0\t4\t8\tACT\t1\n",
    );
    assert!(import.legacy);
    assert_eq!(import.upgrades, [Upgrade { kind: UpgradeKind::ExTapOutIn, note: 0 }]);
    let notes = &import.chart.notes;
    assert_eq!(notes[0].direction, Direction::Center);
    assert_eq!(notes[1].crush_interval, 240);
    assert_eq!(notes[1].ex_attribute, ExAttribute::None);
    let parts: Vec<_> = notes[1].children.iter().map(|n| (n.long_attribute, n.ex_attribute)).collect();
    assert_eq!(parts, [(LongAttribute::End, ExAttribute::None)]);
}
