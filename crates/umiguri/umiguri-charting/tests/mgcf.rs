//! Tests for the `MGCF0` text chart reader against the grammar in `docs/formats.md` §2.

// Rust guideline compliant 2026-10-09

use umiguri_charting::mgcf;
use chunithm_charting::model::{Difficulty, Direction, ExAttribute, LongAttribute, NoteKind, ObjectId, Tick};

/// Joins lines with CRLF, as Margrete writes them.
fn text(lines: &[&str]) -> String {
    lines.join("\r\n")
}

#[test]
fn rejects_missing_signature() {
    let error = mgcf::read("MGXC\r\nBEGIN\tMETA").unwrap_err();
    assert!(error.is_bad_magic());
}

#[test]
fn rejects_newer_version_at_first_section_line() {
    let source = text(&["MGCF0", "VERSION\t4", "BEGIN\tMETA", "TITLE\tx"]);
    let error = mgcf::read(&source).unwrap_err();
    assert!(error.is_unsupported_version());
    assert_eq!(error.position(), Some(4));
}

#[test]
fn newer_version_without_section_lines_loads() {
    let source = text(&["MGCF0", "VERSION\t9", "BEGIN\tMETA"]);
    assert!(mgcf::read(&source).is_ok());
}

#[test]
fn reads_metadata_keys() {
    let source = text(&[
        "MGCF0",
        "VERSION\t3",
        "FMTVER\t2",
        "BEGIN\tMETA",
        "TITLE\tSong",
        "ARTIST\tSomeone",
        "DIFFICULTY\t9",
        "CHARTCONST\t13.7",
        "BGMOFFSET\t-0.25x",
        "BGMPREVIEW\t10\t25.5",
        "BGSYNC\tyes",
        "USECLICK\tYes",
        "MAINTIL\t2",
        "LICENSE\tCC-BY\thttps://example.invalid/l",
        "COMMENT\tfirst",
        "COMMENT\tsecond",
        "BMARKER\t1920",
        "BKMRK\t{0123456789abcdef0123456789abcdef}\t480\tchorus\tff8000",
        "BKMRK\t00000000-0000-0000-0000-000000000000\t480\tnil\tff8000",
        "REFIMG\t960\t3\timg/ref.png",
        "NOSUCHKEY\tvalue",
        "TITLE",
    ]);
    let chart = mgcf::read(&source).unwrap();
    let m = &chart.metadata;
    assert_eq!(m.title, "Song");
    assert_eq!(m.artist, "Someone");
    assert_eq!(m.difficulty, Difficulty::Ultima);
    assert!((m.chart_constant - 13.7).abs() < 1e-9);
    assert!((m.bgm_offset + 0.25).abs() < 1e-9);
    assert!((m.bgm_preview_start - 10.0).abs() < 1e-9);
    assert!((m.bgm_preview_end - 25.5).abs() < 1e-9);
    assert!(m.background_sync);
    assert!(!m.use_click, "booleans are case-sensitive");
    assert_eq!(m.main_timeline, 2);
    assert_eq!(m.license, "CC-BY");
    assert_eq!(m.license_url, "https://example.invalid/l");
    assert_eq!(m.comment, "first\r\nsecond\r\n");

    let events = &chart.events;
    assert_eq!(events.breaking_markers, [1920]);
    assert_eq!(events.bookmarks.len(), 1, "the nil UUID bookmark is skipped");
    assert_eq!(events.bookmarks[0].name, "chorus");
    assert_eq!(events.bookmarks[0].tick, Tick(480));
    assert_eq!(events.bookmarks[0].color, 0x00FF_8000);
    assert_eq!(events.reference_images.len(), 1);
    assert_eq!(events.reference_images[0].parameter, 3);
    assert_eq!(events.reference_images[0].path, "img/ref.png");
}

#[test]
fn reads_header_events() {
    let source = text(&[
        "MGCF0",
        "BEGIN\tHEADER",
        "BPM\t0\t180.5",
        "BEAT\t0\t4\t4",
        "BEAT\t-1\t3\t4",
        "BEAT\t8\t7",
        "TIL\t1\t960\t0.5",
        "SPDMOD\t480\t2",
    ]);
    let events = mgcf::read(&source).unwrap().events;
    assert_eq!(events.bpm_changes.len(), 1);
    assert!((events.bpm_changes[0].bpm - 180.5).abs() < 1e-9);
    assert_eq!(events.time_signatures.len(), 1, "negative bar and short line are skipped");
    assert_eq!(events.time_signatures[0].numerator, 4);
    assert_eq!(events.scroll_speeds.len(), 1);
    assert_eq!(events.scroll_speeds[0].timeline, 1);
    assert_eq!(events.scroll_speeds[0].tick, Tick(960));
    assert_eq!(events.note_speeds.len(), 1);
    assert_eq!(events.note_speeds[0].tick, Tick(480));
}

#[test]
fn reads_note_columns_and_codes() {
    let source = text(&[
        "MGCF0",
        "VERSION\t3",
        "BEGIN\tNOTES",
        "f\t\tUL\t\t480\t3\t4\t0\t1\t0",
        "C\tBG\t\tTY\t960\t-4\t8\t12.5\t0\t7\t60",
    ]);
    let notes = mgcf::read(&source).unwrap().notes;
    assert_eq!(notes.len(), 2);
    let flick = &notes[0];
    assert_eq!(flick.kind, NoteKind::Flick);
    assert_eq!(flick.long_attribute, LongAttribute::None);
    assert_eq!(flick.direction, Direction::UpLeft);
    assert_eq!((flick.tick, flick.x, flick.width, flick.timeline), (Tick(480), 3, 4, 1));
    let crush = &notes[1];
    assert_eq!(crush.kind, NoteKind::AirCrush);
    assert_eq!(crush.long_attribute, LongAttribute::Begin);
    assert_eq!(crush.ex_attribute, ExAttribute::AxisY);
    assert_eq!(crush.x, -4);
    assert_eq!(crush.height, 125);
    assert_eq!(crush.variation, 7);
    assert_eq!(crush.crush_interval, 60);
}

#[test]
fn builds_tree_from_depth_dots() {
    let source = text(&[
        "MGCF0",
        "VERSION\t3",
        "BEGIN\tNOTES",
        "s\tBG\t\t\t0\t0\t4\t0\t0\t0",
        ".s\tST\t\t\t480\t2\t4\t0\t0\t0",
        ".s\tEN\t\t\t960\t4\t4\t0\t0\t0",
        "..a\t\tU\t\t960\t4\t4\t0\t0\t0",
        "t\t\t\t\t1920\t0\t2\t0\t0\t0",
        "..t\t\t\t\t1920\t0\t2\t0\t0\t0",
        "x\t\t\t\t1920\t0\t2\t0\t0\t0",
    ]);
    let notes = mgcf::read(&source).unwrap().notes;
    assert_eq!(notes.len(), 2, "the unknown type letter is skipped");
    assert_eq!(notes[0].children.len(), 2);
    assert_eq!(notes[0].children[1].children[0].kind, NoteKind::Air);
    assert!(notes[1].children.is_empty(), "a line deeper than its parent chain is skipped");
}

#[test]
fn air_hold_with_other_height_becomes_air_slide() {
    let source = text(&[
        "MGCF0",
        "VERSION\t3",
        "BEGIN\tNOTES",
        "t\t\t\t\t0\t0\t4\t0\t0\t0",
        ".H\tBG\t\t\t0\t0\t4\t8\t0\t0",
        "..H\tEN\t\t\t480\t0\t4\t8\t0\t0",
        ".H\tBG\t\t\t0\t0\t4\t8.5\t0\t0",
        "..H\tEN\t\t\t480\t0\t4\t8\t0\t0",
    ]);
    let tap = &mgcf::read(&source).unwrap().notes[0];
    assert_eq!(tap.children[0].kind, NoteKind::AirHold);
    assert_eq!(tap.children[1].kind, NoteKind::AirSlide);
}

#[test]
fn version_one_has_no_variation_column() {
    let source = text(&["MGCF0", "VERSION\t1", "BEGIN\tNOTES", "t\t\t\t\t0\t0\t4\t0\t0", "C\tBG\t\t\t0\t0\t4\t0\t0\t9"]);
    let notes = mgcf::read(&source).unwrap().notes;
    assert_eq!(notes.len(), 2);
    assert_eq!(notes[1].variation, 0, "version 1 ignores column 9");
}

#[test]
fn short_note_lines_are_skipped_for_version_three() {
    let source = text(&["MGCF0", "VERSION\t3", "BEGIN\tNOTES", "t\t\t\t\t0\t0\t4\t0\t0"]);
    assert_eq!(mgcf::read(&source).unwrap().notes.len(), 0);
}

#[test]
fn child_before_any_root_fails_with_line() {
    let source = text(&["MGCF0", "BEGIN\tNOTES", ".a\t\tU\t\t0\t0\t4\t0\t0\t0"]);
    let error = mgcf::read(&source).unwrap_err();
    assert_eq!(error.position(), Some(3));
}

#[test]
fn malformed_numbers_read_as_prefix_or_zero() {
    let source = text(&["MGCF0", "BEGIN\tNOTES", "t\t\t\t\t12ab\tN\t4x\t0\t0\t0"]);
    let tap = &mgcf::read(&source).unwrap().notes[0];
    assert_eq!((tap.tick, tap.x, tap.width), (Tick(12), 0, 4));
}

#[test]
fn decode_handles_encodings() {
    let source = "MGCF0\r\nBEGIN\tMETA\r\nTITLE\t曲";
    let utf16le: Vec<u8> = source.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut le_marked = vec![0xFF, 0xFE];
    le_marked.extend(&utf16le);
    let mut be_marked = vec![0xFE, 0xFF];
    be_marked.extend(source.encode_utf16().flat_map(u16::to_be_bytes));
    let mut utf8_marked = vec![0xEF, 0xBB, 0xBF];
    utf8_marked.extend(source.as_bytes());
    for bytes in [utf16le, le_marked, be_marked, utf8_marked, source.as_bytes().to_vec()] {
        let decoded = mgcf::decode(&bytes).unwrap();
        assert_eq!(mgcf::read(&decoded).unwrap().metadata.title, "曲");
    }
}

/// A chart with every value the clipboard text can carry.
fn clipboard_chart() -> chunithm_charting::model::Chart {
    use chunithm_charting::model::{BpmChange, Chart, Note, NoteSpeedChange, ScrollSpeedChange, TimeSignature};
    let mut chart = Chart::default();
    let events = &mut chart.events;
    events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 0, numerator: 7, denominator: 8 });
    events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 182.25 });
    events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(960), speed: -0.5 });
    events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(480), duration: 0, speed: 2.0 });

    let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 2, 4);
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::CurveControl, Tick(240), 4, 4));
    let mut end = Note::new(NoteKind::Slide, LongAttribute::End, Tick(480), 6, 4);
    let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(480), 6, 4);
    air.direction = Direction::UpRight;
    air.ex_attribute = ExAttribute::Invert;
    let mut hold = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(480), 6, 4);
    hold.height = 80;
    let mut hold_end = Note::new(NoteKind::AirHold, LongAttribute::EndNoAction, Tick(960), 6, 4);
    hold_end.height = 80;
    hold.children.push(hold_end);
    air.children.push(hold);
    end.children.push(air);
    slide.children.push(end);
    chart.notes.push(slide);

    let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(1920), -4, 8);
    crush.height = 125;
    crush.variation = 7;
    crush.crush_interval = 60;
    crush.ex_attribute = ExAttribute::AxisZ;
    chart.notes.push(crush);
    chart.notes.push(Note::new(NoteKind::Click, LongAttribute::None, Tick(2880), 0, 16));
    chart
}

#[test]
fn writes_margrete_clipboard_text() {
    let expected = "MGCF0\nVERSION\t3\nFMTVER\t1\nBEGIN\tHEADER\n\
        BEAT\t0\t7\t8\n\
        BPM\t0\t182.25000\n\
        TIL\t1\t960\t-0.50000\n\
        SPDMOD\t480\t2.00000\n\
        BEGIN\tNOTES\n\
        s\tBG\tN\tN\t0\t2\t4\t0.00000\t0\t0\t0\n\
        .s\tCC\tN\tN\t240\t4\t4\t0.00000\t0\t0\t0\n\
        .s\tEN\tN\tN\t480\t6\t4\t0.00000\t0\t0\t0\n\
        ..a\tN\tUR\tIV\t480\t6\t4\t0.00000\t0\t0\t0\n\
        ...H\tBG\tN\tN\t480\t6\t4\t8.00000\t0\t0\t0\n\
        ....H\tEX\tN\tN\t960\t6\t4\t8.00000\t0\t0\t0\n\
        C\tBG\tN\tTZ\t1920\t-4\t8\t12.50000\t0\t7\t60\n\
        c\tN\tN\tN\t2880\t0\t16\t0.00000\t0\t0\t0\n";
    assert_eq!(mgcf::write(&clipboard_chart()), expected);
}

#[test]
fn write_then_read_round_trips() {
    let chart = clipboard_chart();
    assert_eq!(mgcf::read(&mgcf::write(&chart)).unwrap(), chart);
}

#[test]
fn write_omits_negative_bar_and_ex_judge() {
    use chunithm_charting::model::{Chart, Note, TimeSignature};
    let mut chart = Chart::default();
    chart.events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: -1, numerator: 4, denominator: 4 });
    let mut tap = Note::new(NoteKind::ExTap, LongAttribute::None, Tick(0), 0, 4);
    tap.ex_attribute = ExAttribute::ExJudge;
    chart.notes.push(tap);
    let text = mgcf::write(&chart);
    assert!(!text.contains("BEAT"));
    assert!(text.ends_with("e\tN\tN\tN\t0\t0\t4\t0.00000\t0\t0\t0\n"));
}
