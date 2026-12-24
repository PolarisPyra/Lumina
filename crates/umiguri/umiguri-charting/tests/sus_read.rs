//! Tests for the `.sus` import (`docs/formats.md` §4).
//!
//! The expected charts follow the decompiled importer; they have not yet been compared with
//! charts imported by Margrete itself (see the parity checklist).

// Rust guideline compliant 2026-10-09

use umiguri_charting::sus;
use chunithm_charting::model::{
    BpmChange, Difficulty, Direction, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, Tick, TimeSignature,
};

/// Height of every imported note.
const HEIGHT: i32 = 80;

fn note(kind: NoteKind, attribute: LongAttribute, tick: i32, x: i32, width: i32) -> Note {
    let mut n = Note::new(kind, attribute, Tick(tick), x, width);
    n.height = HEIGHT;
    n
}

fn read(text: &str) -> sus::Import {
    sus::read(text.as_bytes()).unwrap()
}

#[test]
fn header_lines() {
    let import = read(
        "#TITLE \"Song\"\n#ARTIST:\"Art\"\n#DESIGNER Des\n#SONGID \"\n#WAVE \"bgm.ogg\"\n\
         #WAVEOFFSET \"0.5\"\n#JACKET j.png\n#DIVLINECOLOR \"red\"\n#DIFFICULTY \"14:A:B\"\n\
         #REQUEST \"metronome Disabled\"\n#REQUEST \"x_ug_preview_range 1.5,3,4\"\n#title x\n",
    );
    let metadata = &import.chart.metadata;
    assert_eq!((metadata.title.as_str(), metadata.artist.as_str(), metadata.designer.as_str()), ("Song", "Art", "Des"));
    assert_eq!((metadata.song_id.as_str(), metadata.bgm_file.as_str(), metadata.jacket.as_str()), ("", "bgm.ogg", "j.png"));
    assert_eq!(metadata.field_color, "red");
    // The offset is read before the quotes are removed, so `_wtof` stops at the quote.
    assert!(metadata.bgm_offset.abs() < f64::EPSILON);
    assert_eq!(metadata.difficulty, Difficulty::WorldsEnd);
    assert_eq!((metadata.play_level.as_str(), metadata.we_attribute.as_str()), ("14", "AB"));
    assert!(!metadata.use_click);
    assert!(metadata.start_offset);
    assert!((metadata.bgm_preview_start - 1.5).abs() < f64::EPSILON);
    assert!((metadata.bgm_preview_end - 34.0).abs() < f64::EPSILON);
    assert_eq!(import.upgrades, []);
}

#[test]
fn numeric_difficulties_and_tutorial() {
    let difficulty = |v: &str| read(&format!("#DIFFICULTY {v}\n")).chart.metadata.difficulty;
    assert_eq!(difficulty("0"), Difficulty::Basic);
    assert_eq!(difficulty("-3"), Difficulty::Basic);
    assert_eq!(difficulty("3"), Difficulty::Master);
    assert_eq!(difficulty("4"), Difficulty::WorldsEnd);
    assert_eq!(difficulty("9"), Difficulty::Ultima);

    // The value is lower-cased before it is compared.
    let metadata = read("#REQUEST \"x_ug_tutorial YES\"\n").chart.metadata;
    assert!(metadata.tutorial);
    assert!(!metadata.use_click);
}

#[test]
fn events() {
    let import = read(
        "#REQUEST \"ticks_per_beat 480\"\n#00102: 3\n#00202:3.5\n\
         #BPM01: 150\n#BPM02: 200\n#BPM02: 210\n\
         #00008: 01\n#00108: 0002\n#00208: 03\n\
         #TIL00: \"0'0:1.0, 1'240:0.5\", 2'x:1\n#TIL1: 3'0:-2\"\n",
    );
    let events = &import.chart.events;
    assert_eq!(
        events.time_signatures,
        [
            TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 },
            TimeSignature { id: ObjectId::new(), bar: 1, numerator: 3, denominator: 4 },
            TimeSignature { id: ObjectId::new(), bar: 2, numerator: 7, denominator: 8 },
        ]
    );
    // Bar 1 is 1440 ticks long, so its second half starts at 1920 + 720; BPM03 is undefined.
    assert_eq!(
        events.bpm_changes,
        [
            BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 150.0 },
            BpmChange { id: ObjectId::new(), tick: Tick(2640), bpm: 210.0 }
        ]
    );
    assert_eq!(
        events.scroll_speeds,
        [
            ScrollSpeedChange { id: ObjectId::new(), timeline: 0, tick: Tick(0), speed: 1.0 },
            ScrollSpeedChange { id: ObjectId::new(), timeline: 0, tick: Tick(2160), speed: 0.5 },
            ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(1920 + 1440 + 1680), speed: -2.0 },
        ]
    );
}

#[test]
fn tempo_defaults_to_120() {
    assert_eq!(read("#00008: 00\n").chart.events.bpm_changes, [BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 120.0 }]);
}

#[test]
fn notes_build_a_tree() {
    let import = read(
        "#00010: 1400\n\
         #00050: 1400\n\
         #00022a: 13\n#00123a: 0025\n\
         #00040b: 14\n#00140b: 2400\n\
         #HISPEED 1\n\
         #00030c: 18\n#00038c: 0028\n\
         #00016: 2G5363\n",
    );
    let mut tap = note(NoteKind::Tap, LongAttribute::None, 0, 0, 4);
    let mut air = note(NoteKind::Air, LongAttribute::None, 0, 0, 4);
    air.direction = Direction::Up;
    let mut air_hold = note(NoteKind::AirHold, LongAttribute::Begin, 0, 0, 4);
    air_hold.children.push(note(NoteKind::AirHold, LongAttribute::End, 1920, 0, 4));
    air.children.push(air_hold);
    tap.children.push(air);

    // The hold end takes the begin's lane and width.
    let mut hold = note(NoteKind::Hold, LongAttribute::Begin, 0, 2, 3);
    hold.children.push(note(NoteKind::Hold, LongAttribute::End, 1920 + 960, 2, 3));

    let mut slide = note(NoteKind::Slide, LongAttribute::Begin, 0, 0, 8);
    slide.timeline = 1;
    let mut end = note(NoteKind::Slide, LongAttribute::End, 960, 8, 8);
    end.timeline = 1;
    slide.children.push(end);

    // Widths are clamped to 1..=16; the pairs split the bar into thirds.
    let mut ex_up = note(NoteKind::ExTap, LongAttribute::None, 0, 6, 16);
    ex_up.direction = Direction::Up;
    ex_up.timeline = 1;
    let mut ex_center = note(NoteKind::ExTap, LongAttribute::None, 640, 6, 3);
    ex_center.direction = Direction::Center;
    ex_center.timeline = 1;
    let mut ex_down = note(NoteKind::ExTap, LongAttribute::None, 1280, 6, 3);
    ex_down.direction = Direction::Down;
    ex_down.timeline = 1;

    assert_eq!(import.chart.notes, [tap, hold, slide, ex_up, ex_center, ex_down]);
}

#[test]
fn bar_offset_and_ignored_lines() {
    let import = read("#MEASUREBS 2\n#MEASUREHS 3\n#00010: 1100\n#x0010: 11\n#NOSPEED\n# 00010: 11\n#00010 11\n");
    assert_eq!(import.chart.metadata.main_timeline, 3);
    let ticks: Vec<_> = import.chart.notes.iter().map(|n| n.tick).collect();
    assert_eq!(ticks, [Tick(2 * 1920), Tick(2 * 1920)]);
}

#[test]
fn unclosed_long_notes_are_dropped() {
    let import = read("#00020a: 11\n#00040b: 11\n#00030c: 1100\n#00030c: 0011\n");
    assert_eq!(import.chart.notes, []);
}

#[test]
fn errors_where_margrete_throws() {
    for text in ["#000: 11\n", "#0002: 11\n", "#0002: 91\n", "#REQUEST \"ticks_per_beat 0\"\n#TIL00: 0'1:1\n"] {
        assert!(sus::read(text.as_bytes()).is_err(), "{text:?}");
    }
    // An empty pair list never reads the group.
    assert!(sus::read(b"#0002: 00\n").is_ok());
}
