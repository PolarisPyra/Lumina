//! Round-trip, byte-layout and error tests for the `.mgxc` binary reader and writer.

// Rust guideline compliant 2026-10-09

use umiguri_charting::mgxc;
use chunithm_charting::model::{
    Bookmark, BpmChange, Chart, Difficulty, Direction, ExAttribute, LongAttribute, Note, NoteKind, NoteSpeedChange, ObjectId,
    ReferenceImage, ScrollSpeedChange, Tick, TimeSignature,
};

fn note(kind: NoteKind, long_attribute: LongAttribute, tick: i32, x: i32, width: i32) -> Note {
    Note::new(kind, long_attribute, Tick(tick), x, width)
}

/// A chart touching every event kind and every parent/child rule of the note tree.
fn sample_chart() -> Chart {
    let mut chart = Chart::new_default();
    let metadata = &mut chart.metadata;
    metadata.title = "テスト曲".into();
    metadata.artist = "Artist".into();
    metadata.difficulty = Difficulty::Expert;
    metadata.chart_constant = 13.7;
    metadata.bgm_offset = -0.125;
    metadata.background_sync = true;
    metadata.main_timeline = 2;
    metadata.ex_version = 70_000; // Needs the i32 field encoding.
    metadata.comment = "multi\nline".into();
    metadata.cursor_tick = 3;
    metadata.lxfn = "x.lua".into();

    let events = &mut chart.events;
    events.breaking_markers.push(960);
    events.bookmarks.push(Bookmark { id: "b1".into(), tick: Tick(1920), name: "Chorus".into(), color: 0x00FF_8000 });
    events.reference_images.push(ReferenceImage { tick: Tick(0), parameter: 5, path: "ref.png".into() });
    events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 4, numerator: 7, denominator: 8 });
    events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(100_000), bpm: 187.5 });
    events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(480), speed: 0.5 });
    events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(240), duration: 0, speed: 2.0 });

    // TAP carrying an AIR that heads an AIR-HOLD (begin -> step -> end).
    let mut tap = note(NoteKind::Tap, LongAttribute::None, 0, 3, 4);
    let mut air = note(NoteKind::Air, LongAttribute::None, 0, 3, 4);
    air.direction = Direction::UpLeft;
    air.ex_attribute = ExAttribute::Invert;
    let mut air_hold = note(NoteKind::AirHold, LongAttribute::Begin, 0, 3, 4);
    air_hold.children.push(note(NoteKind::AirHold, LongAttribute::Step, 240, 3, 4));
    air_hold.children.push(note(NoteKind::AirHold, LongAttribute::EndNoAction, 480, 3, 4));
    air.children.push(air_hold);
    tap.children.push(air);

    // SLIDE begin -> step -> curve control -> end, with an AIR on the end.
    let mut slide = note(NoteKind::Slide, LongAttribute::Begin, 960, 0, 2);
    slide.timeline = 1;
    slide.children.push(note(NoteKind::Slide, LongAttribute::Step, 1200, 4, 2));
    slide.children.push(note(NoteKind::Slide, LongAttribute::CurveControl, 1300, 6, 2));
    let mut slide_end = note(NoteKind::Slide, LongAttribute::End, 1440, 8, 2);
    slide_end.ex_attribute = ExAttribute::HasNote;
    slide_end.children.push(note(NoteKind::Air, LongAttribute::None, 1440, 8, 2));
    slide.children.push(slide_end);

    // AIR-CRUSH with an interval, colour variation, heights and a negative x on the extended field.
    let mut crush = note(NoteKind::AirCrush, LongAttribute::Begin, 1920, -4, 6);
    crush.crush_interval = 60;
    crush.variation = 7;
    crush.height = 120;
    crush.ex_attribute = ExAttribute::AxisY;
    let mut crush_end = note(NoteKind::AirCrush, LongAttribute::End, 2400, 20, 6);
    crush_end.height = 360;
    crush.children.push(crush_end);

    let mut head_only = note(NoteKind::AirCrush, LongAttribute::Begin, 2880, 0, 16);
    head_only.crush_interval = chunithm_charting::model::CRUSH_HEAD_ONLY;
    head_only.children.push(note(NoteKind::AirCrush, LongAttribute::End, 3000, 0, 16));

    chart.notes = vec![
        tap,
        slide,
        crush,
        head_only,
        note(NoteKind::Click, LongAttribute::None, 3360, 0, 16),
        note(NoteKind::Damage, LongAttribute::None, 3840, 15, 1),
    ];
    chart
}

#[test]
fn round_trip_preserves_everything() {
    let chart = sample_chart();
    let bytes = mgxc::write(&chart);
    let back = mgxc::read(&bytes).expect("written chart reads back");
    assert_eq!(back, chart);
    // Writing again is byte-identical.
    assert_eq!(mgxc::write(&back), bytes);
}

#[test]
fn default_chart_round_trips() {
    let chart = Chart::new_default();
    assert_eq!(mgxc::read(&mgxc::write(&chart)).expect("reads"), chart);
}

fn i32_at(bytes: &[u8], at: usize) -> i32 {
    i32::from_le_bytes(bytes[at..at + 4].try_into().expect("4 bytes"))
}

/// Returns the payload of the first block with `tag`.
fn block(bytes: &[u8], tag: [u8; 4]) -> &[u8] {
    let mut at = 12;
    while at < bytes.len() {
        let length = usize::try_from(i32_at(bytes, at + 4)).expect("non-negative");
        if bytes[at..at + 4] == tag {
            return &bytes[at + 8..at + 8 + length];
        }
        at += 8 + length;
    }
    panic!("block {tag:?} not found");
}

#[test]
fn header_and_block_layout() {
    let bytes = mgxc::write(&sample_chart());
    assert_eq!(&bytes[..4], b"MGXC");
    assert_eq!(i32_at(&bytes, 4), i32::try_from(bytes.len() - 8).expect("small"));
    assert_eq!(i32_at(&bytes, 8), 4);
    assert_eq!(&bytes[12..16], b"meta");

    let metadata = block(&bytes, *b"meta");
    // First record: "titl", type 4 (string), byte length, UTF-8.
    assert_eq!(&metadata[..4], b"titl");
    assert_eq!(i16::from_le_bytes([metadata[4], metadata[5]]), 4);
    let title = "テスト曲".as_bytes();
    assert_eq!(usize::from(u16::from_le_bytes([metadata[6], metadata[7]])), title.len());
    assert_eq!(&metadata[8..8 + title.len()], title);
    // Ends with HSCL = 10.0 and a NUL-tag record whose field is type 0, attr 0. Margrete 1.9.3
    // drops the rest of the file when that field is type 1.
    let tail = &metadata[metadata.len() - 24..];
    assert_eq!(&tail[..4], b"HSCL");
    assert_eq!(f64::from_le_bytes(tail[8..16].try_into().expect("8 bytes")), 10.0);
    assert_eq!(&tail[16..24], &[0; 8]);

    // Note records are 20 bytes, plus 4 for each AIR-CRUSH begin.
    let dat2 = block(&bytes, *b"dat2");
    let chart = sample_chart();
    assert_eq!(dat2.len(), chart.record_count() * 20 + 2 * 4);
    // v4 byte order of the first record (the TAP): width at byte 6, x at byte 7.
    assert_eq!(&dat2[..8], &[1, 0, 0, 0, 0, 0, 4, 3]);
}

#[test]
fn integer_fields_use_inline_or_i32_encoding() {
    let bytes = mgxc::write(&sample_chart());
    let metadata = block(&bytes, *b"meta");
    let find = |tag: &[u8; 4]| metadata.windows(4).position(|w| w == tag).expect("tag present");
    let mtil = find(b"mtil");
    assert_eq!(&metadata[mtil + 4..mtil + 8], &[1, 0, 2, 0], "small value is inline");
    let xver = find(b"xver");
    assert_eq!(&metadata[xver + 4..xver + 8], &[2, 0, 0, 0], "large value has type 2");
    assert_eq!(i32_at(metadata, xver + 8), 70_000);
}

#[test]
fn every_event_record_ends_with_zero_word() {
    let mut chart = Chart::default();
    chart.events.breaking_markers.push(5);
    let bytes = mgxc::write(&chart);
    let evnt = block(&bytes, *b"evnt");
    // "mbkm", inline field 5, terminator.
    assert_eq!(evnt, &[b'm', b'b', b'k', b'm', 1, 0, 5, 0, 0, 0, 0, 0]);
}

#[test]
fn bookmark_colour_is_unpadded_uppercase_hex() {
    let mut chart = Chart::default();
    chart.events.bookmarks.push(Bookmark { id: "i".into(), tick: Tick(0), name: "n".into(), color: 0xAB_CDEF });
    let bytes = mgxc::write(&chart);
    let evnt = block(&bytes, *b"evnt");
    assert!(evnt.windows(6).any(|w| w == b"ABCDEF"));
}

/// Builds a file with the given version and a single block.
fn file(version: i32, tag: [u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut out = b"MGXC".to_vec();
    out.extend_from_slice(&0_i32.to_le_bytes());
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&tag);
    out.extend_from_slice(&i32::try_from(payload.len()).expect("small").to_le_bytes());
    out.extend_from_slice(payload);
    out
}

fn record_v3(kind: i8, long_attribute: i8, x: i8, width: u8, height: u16, tick: i32) -> Vec<u8> {
    let mut r = vec![kind as u8, long_attribute as u8, 0, 0, 0, x as u8, width, 0];
    r.extend_from_slice(&height.to_le_bytes());
    r.extend_from_slice(&[0, 0]);
    r.extend_from_slice(&tick.to_le_bytes());
    r.extend_from_slice(&0_i32.to_le_bytes());
    r
}

#[test]
fn reads_v3_layout_and_applies_legacy_clamps() {
    let mut payload = record_v3(1, 0, 14, 4, 0, 0); // x clamped to 16 - 4.
    payload.extend(record_v3(7, 0, -3, 40, 2000, 0)); // width clamped to 16, x to 0; AIR on the TAP.
    let chart = mgxc::read(&file(3, *b"dat2", &payload)).expect("reads");
    assert_eq!(chart.notes.len(), 1);
    let tap = &chart.notes[0];
    assert_eq!((tap.x, tap.width), (12, 4));
    let air = &tap.children[0];
    assert_eq!((air.kind, air.x, air.width, air.height), (NoteKind::Air, 0, 16, 2000));
}

#[test]
fn reads_v1_data_block() {
    let mut payload = vec![5, 1, 0, 0, 0, 2, 3, 0];
    payload.extend_from_slice(&480_i32.to_le_bytes());
    payload.extend_from_slice(&0_i32.to_le_bytes());
    payload.extend_from_slice(&[5, 5, 0, 0, 0, 2, 3, 0]);
    payload.extend_from_slice(&960_i32.to_le_bytes());
    payload.extend_from_slice(&0_i32.to_le_bytes());
    let chart = mgxc::read(&file(1, *b"data", &payload)).expect("reads");
    let hold = &chart.notes[0];
    assert_eq!((hold.kind, hold.long_attribute, hold.x, hold.width, hold.tick), (NoteKind::Hold, LongAttribute::Begin, 2, 3, Tick(480)));
    assert_eq!(hold.children[0].long_attribute, LongAttribute::End);
}

#[test]
fn rejects_bad_magic() {
    let error = mgxc::read(b"NOPE\0\0\0\0\x04\0\0\0").expect_err("bad magic");
    assert!(error.is_bad_magic());
    assert!(mgxc::read(b"MG").expect_err("too short").is_bad_magic());
}

#[test]
fn rejects_unsupported_version() {
    let error = mgxc::read(&file(5, *b"dat2", &[])).expect_err("version 5");
    assert!(error.is_unsupported_version());
    assert_eq!(error.position(), Some(8));
}

#[test]
fn reports_truncation_position() {
    let bytes = mgxc::write(&sample_chart());
    let error = mgxc::read(&bytes[..bytes.len() - 3]).expect_err("truncated");
    assert!(error.position().is_some());
    assert!(error.to_string().contains("truncated"), "{error}");
}

#[test]
fn rejects_orphan_child() {
    let payload = record_v3(7, 0, 0, 1, 0, 0); // AIR with nothing to attach to.
    let error = mgxc::read(&file(3, *b"dat2", &payload)).expect_err("orphan");
    assert_eq!(error.position(), Some(20));
    assert!(error.to_string().contains("before any parent"), "{error}");
}

#[test]
fn rejects_unknown_note_type() {
    let payload = record_v3(42, 0, 0, 1, 0, 0);
    let error = mgxc::read(&file(3, *b"dat2", &payload)).expect_err("unknown type");
    assert!(error.to_string().contains("unknown note type 42"), "{error}");
}

#[test]
fn air_heads_the_following_air_hold() {
    // TAP, AIR, AIR-HOLD begin, AIR-HOLD end: the AIR becomes the parent of the AIR-HOLD.
    let mut payload = record_v3(1, 0, 0, 4, 0, 0);
    payload.extend(record_v3(7, 0, 0, 4, 0, 0));
    payload.extend(record_v3(8, 1, 0, 4, 0, 0));
    payload.extend(record_v3(8, 5, 0, 4, 0, 480));
    let chart = mgxc::read(&file(3, *b"dat2", &payload)).expect("reads");
    let air = &chart.notes[0].children[0];
    assert_eq!(air.kind, NoteKind::Air);
    assert_eq!(air.children[0].kind, NoteKind::AirHold);
    assert_eq!(air.children[0].children[0].long_attribute, LongAttribute::End);
}

#[test]
fn reserved_note_types_load_as_roots() {
    let mut payload = record_v3(12, 0, 0, 1, 0, 0);
    payload.extend(record_v3(13, 0, 0, 1, 0, 0));
    let chart = mgxc::read(&file(3, *b"dat2", &payload)).expect("reads");
    assert_eq!(chart.notes.len(), 2);
    assert_eq!(chart.notes[1].kind, NoteKind::Reserved13);
}

/// Margrete 1.9.3 saving a File > New chart (see `research/README.md` to make it again).
const ORIGINAL_NEW: &[u8] = include_bytes!("../../../umiguri/test-data/original-new.mgxc");

#[test]
fn rewriting_a_chart_saved_by_margrete_gives_the_same_bytes() {
    let chart = mgxc::read(ORIGINAL_NEW).expect("reads");
    assert_eq!(mgxc::write(&chart), ORIGINAL_NEW);
}
