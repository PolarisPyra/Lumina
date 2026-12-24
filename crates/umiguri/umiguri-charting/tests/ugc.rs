//! Tests for the `.ugc` export against the layout in `docs/formats.md` §3.
//!
//! The expected text follows the decompiled writer; it has not yet been compared with a file
//! exported by Margrete itself (see the parity checklist).

// Rust guideline compliant 2026-10-09

use umiguri_charting::ugc;
use chunithm_charting::model::{
    CRUSH_HEAD_ONLY, Chart, Direction, ExAttribute, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, Tick, TimeSignature,
};

fn note(kind: NoteKind, attribute: LongAttribute, tick: i32, x: i32, width: i32) -> Note {
    Note::new(kind, attribute, Tick(tick), x, width)
}

/// The lines after `@ENDHEAD` and its blank line.
fn note_lines(chart: &Chart) -> Vec<String> {
    let text = ugc::write(chart, false);
    let (_, notes) = text.split_once("@ENDHEAD\n\n").unwrap();
    notes.lines().map(str::to_owned).collect()
}

#[test]
fn pretty_export_of_a_small_chart() {
    let mut chart = Chart::new_default();
    chart.metadata.comment = "a\r\n\r\nb".into();
    chart.events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 2, numerator: 3, denominator: 4 });
    chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 1, tick: Tick(4000), speed: 0.5 });

    let mut tap = note(NoteKind::Tap, LongAttribute::None, 480, 0, 4);
    let mut air = note(NoteKind::Air, LongAttribute::None, 480, 0, 4);
    air.ex_attribute = ExAttribute::Invert;
    let mut air_hold = note(NoteKind::AirHold, LongAttribute::Begin, 480, 0, 4);
    air_hold.children.push(note(NoteKind::AirHold, LongAttribute::EndNoAction, 960, 0, 4));
    air.children.push(air_hold);
    tap.children.push(air);

    let mut crush = note(NoteKind::AirCrush, LongAttribute::Begin, 1920, -2, 20);
    crush.height = 80;
    crush.variation = 4;
    crush.crush_interval = CRUSH_HEAD_ONLY;
    crush.timeline = 1;
    let mut end = note(NoteKind::AirCrush, LongAttribute::End, 2400, 0, 16);
    end.height = 400;
    end.timeline = 1;
    crush.children.push(end);
    chart.notes = vec![tap, crush];

    let expected = "\
' Created with Margrete v1.9.3-89c5cdc


' Header Section
@VER\t9
@EXVER\t1
@TITLE\tUntitled
@SORT\t
@ARTIST\t
@DESIGN\t
@DIFF\t3
@LEVEL\t
@CONST\t0.00000
@SONGID\t

@BGM\t
@BGMOFS\t0.00000
@BGMPRV\t0.00000\t0.00000

@JACKET\t
@BGIMG\t
@BGMODE\tPASSIVE\tTRUE
@FLDCOL\t0
@FLDIMG\t

@FLAG\tDIFFTTL\tFALSE
@FLAG\tSOFFSET\tFALSE
@FLAG\tCLICK\tFALSE
@FLAG\tEXLONG\tFALSE
@FLAG\tBGMWCMP\tFALSE
@FLAG\tHIPRECISION\tTRUE
@FLAG\tEXFIELD\tFALSE

@ATINFO\tAUTHORS\t
@ATINFO\tSITES\t
@DLURL\t
@COPYRIGHT\t
@LICENSE\t\t
@CMT\ta
@CMT\t
@CMT\tb
@TICKS\t480

@BEAT\t0\t4\t4
@BEAT\t2\t3\t4

@BPM\t0'0\t120.00000

@TIL\t0\t0'0\t1.00000
@TIL\t1\t2'160\t0.50000

@MAINTIL\t0
@MAINBPM\t120.00000
@ENDHEAD



' Notes Section
#0'480:tG4
#0'480:HG4I
#480>c

@USETIL\t1
#1'0:CEK285N,$
#480>cGGB4

";
    assert_eq!(ugc::write(&chart, true), expected);
}

#[test]
fn ground_notes() {
    let mut extap = note(NoteKind::ExTap, LongAttribute::None, 0, 15, 1);
    extap.direction = Direction::RotateRight;
    let mut flick = note(NoteKind::Flick, LongAttribute::None, 0, -16, 36);
    flick.direction = Direction::Up;
    let mut hold = note(NoteKind::Hold, LongAttribute::Begin, 1920, 4, 8);
    hold.children.push(note(NoteKind::Hold, LongAttribute::End, 2880, 4, 8));
    let chart = Chart {
        notes: vec![
            extap,
            flick,
            note(NoteKind::Damage, LongAttribute::None, 240, 3, 10),
            hold,
            note(NoteKind::Click, LongAttribute::None, 1920, 0, 16),
        ],
        ..Chart::new_default()
    };
    assert_eq!(note_lines(&chart), ["#0'0:xV1W", "#0'0:f0ZA", "#0'240:dJA", "#1'0:hK8", "#960>s", "#1'0:c"]);
}

#[test]
fn air_directions_and_skipped_air() {
    let mut tap = note(NoteKind::Tap, LongAttribute::None, 0, 0, 4);
    let mut air = note(NoteKind::Air, LongAttribute::None, 0, 0, 4);
    air.direction = Direction::DownLeft;
    tap.children.push(air);
    let mut slide_tap = note(NoteKind::Tap, LongAttribute::None, 0, 8, 4);
    let mut air = note(NoteKind::Air, LongAttribute::None, 0, 8, 4);
    air.children.push(note(NoteKind::AirSlide, LongAttribute::Begin, 0, 8, 4));
    slide_tap.children.push(air);
    let chart = Chart { notes: vec![tap, slide_tap], ..Chart::new_default() };
    // The AIR heading an AIR-SLIDE is not written; the AIR-SLIDE writes its begin only.
    assert_eq!(note_lines(&chart), ["#0'0:tG4", "#0'0:aG4DLN", "#0'0:tO4", "#0'0:SO400N"]);
}

#[test]
fn straight_slide_keeps_its_points() {
    let mut slide = note(NoteKind::Slide, LongAttribute::Begin, 0, 0, 4);
    slide.variation = 6;
    slide.children.push(note(NoteKind::Slide, LongAttribute::Step, 480, 2, 4));
    slide.children.push(note(NoteKind::Slide, LongAttribute::Control, 960, 2, 6));
    slide.children.push(note(NoteKind::Slide, LongAttribute::End, 1440, 0, 2));
    let chart = Chart { notes: vec![slide], ..Chart::new_default() };
    assert_eq!(note_lines(&chart), ["#0'0:sG49", "#480>sI4", "#960>cI6", "#1440>sG2"]);
}

#[test]
fn curved_slide_is_sampled_at_lane_crossings() {
    let mut slide = note(NoteKind::Slide, LongAttribute::Begin, 0, 0, 4);
    slide.children.push(note(NoteKind::Slide, LongAttribute::CurveControl, 960, 4, 4));
    slide.children.push(note(NoteKind::Slide, LongAttribute::End, 1920, 8, 4));
    let chart = Chart { notes: vec![slide], ..Chart::new_default() };
    assert_eq!(
        note_lines(&chart),
        [
            "#0'0:sG40",
            "#228>cH4",
            "#468>cI4",
            "#708>cJ4",
            "#948>cK4",
            "#1188>cL4",
            "#1428>cM4",
            "#1668>cN4",
            "#1908>cO4",
            "#1920>sO4",
        ]
    );
}

#[test]
fn timeline_switches_follow_the_notes() {
    let mut a = note(NoteKind::Tap, LongAttribute::None, 0, 0, 4);
    a.timeline = 2;
    let b = note(NoteKind::Tap, LongAttribute::None, 480, 0, 4);
    let chart = Chart { notes: vec![a, b], ..Chart::new_default() };
    assert_eq!(note_lines(&chart), ["@USETIL\t2", "#0'0:tG4", "@USETIL\t0", "#0'480:tG4"]);
}
