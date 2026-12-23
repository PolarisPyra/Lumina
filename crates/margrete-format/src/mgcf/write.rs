//! `MGCF0` text writer, a port of Margrete's `ChuniChartMgxcExporter` (`FUN_140056390`).
//!
//! Margrete uses it only for the clipboard. It writes the `HEADER` events and the note tree, but
//! no `META` section, bookmarks or breaking markers.

// Rust guideline compliant 2026-10-09

use std::fmt::Write as _;

use margrete_model::{Chart, Direction, ExAttr, LongAttr, Note, NoteKind};

use super::SIGNATURE;

/// `VERSION` written by Margrete 1.9.3.
const WRITE_VERSION: i32 = 3;

/// `FMTVER` written by Margrete 1.9.3; readers ignore it.
const WRITE_FMTVER: i32 = 1;

/// Digits after the decimal point; Margrete sets `std::fixed` and `std::setprecision(5)`.
const DECIMALS: usize = 5;

/// Divisor turning stored heights back into AIR units (`DAT_1403986d0`).
const HEIGHT_SCALE: f64 = 10.0;

/// Written for a long attribute, direction or ex attribute that has no code.
const NONE_CODE: &str = "N";

/// Written for a note kind that has no letter; the reader skips such lines.
const UNKNOWN_KIND: &str = "?";

/// Writes a chart as `MGCF0` text, exactly as Margrete puts it on the clipboard.
///
/// Lines end with LF (`std::endl` on a string stream). Doubles have five decimals. Columns
/// that have no value are written as `N`. Ex attribute 3 (ExJudge) has no code and is written
/// as `N`, so it reads back as none.
///
/// # Examples
///
/// ```
/// use margrete_format::mgcf;
/// use margrete_model::Chart;
///
/// let text = mgcf::write(&Chart::default());
/// assert!(text.starts_with("MGCF0\nVERSION\t3\n"));
/// ```
#[must_use]
pub fn write(chart: &Chart) -> String {
    let mut out = String::new();
    for line in [SIGNATURE, &format!("VERSION\t{WRITE_VERSION}"), &format!("FMTVER\t{WRITE_FMTVER}"), "BEGIN\tHEADER"] {
        out.push_str(line);
        out.push('\n');
    }
    header(&mut out, chart);
    out.push_str("BEGIN\tNOTES\n");
    for note in &chart.notes {
        note_line(&mut out, note, 0);
    }
    out
}

// `fmt::Write` for `String` never fails, so the `writeln!` results below are ignored.

fn header(out: &mut String, chart: &Chart) {
    let ev = &chart.events;
    // Margrete drops time signatures before the first bar here too.
    for ts in ev.time_signatures.iter().filter(|ts| ts.bar >= 0) {
        let _ = writeln!(out, "BEAT\t{}\t{}\t{}", ts.bar, ts.numerator, ts.denominator);
    }
    for bpm in &ev.bpm_changes {
        let _ = writeln!(out, "BPM\t{}\t{:.DECIMALS$}", bpm.tick.0, bpm.bpm);
    }
    for til in &ev.scroll_speeds {
        let _ = writeln!(out, "TIL\t{}\t{}\t{:.DECIMALS$}", til.timeline, til.tick.0, til.speed);
    }
    for spd in &ev.note_speeds {
        let _ = writeln!(out, "SPDMOD\t{}\t{:.DECIMALS$}", spd.tick.0, spd.speed);
    }
}

/// Writes `note` at `depth` dots, then its children one level deeper (`FUN_140056750`).
fn note_line(out: &mut String, note: &Note, depth: usize) {
    let _ = writeln!(
        out,
        "{dots}{kind}\t{long}\t{dir}\t{ex}\t{tick}\t{x}\t{width}\t{height:.DECIMALS$}\t{timeline}\t{variation}\t{crush}",
        dots = ".".repeat(depth),
        kind = kind(note.kind),
        long = long_attr(note.long_attr),
        dir = direction(note.direction),
        ex = ex_attr(note.ex_attr),
        tick = note.tick.0,
        x = note.x,
        width = note.width,
        height = f64::from(note.height) / HEIGHT_SCALE,
        timeline = note.timeline,
        variation = note.variation,
        crush = note.crush_interval,
    );
    for child in &note.children {
        note_line(out, child, depth + 1);
    }
}

fn kind(kind: NoteKind) -> &'static str {
    match kind {
        NoteKind::Tap => "t",
        NoteKind::ExTap => "e",
        NoteKind::Flick => "f",
        NoteKind::Damage => "d",
        NoteKind::Hold => "h",
        NoteKind::Slide => "s",
        NoteKind::Air => "a",
        NoteKind::AirHold => "H",
        NoteKind::AirSlide => "S",
        NoteKind::AirCrush => "C",
        NoteKind::Click => "c",
        NoteKind::Reserved12 | NoteKind::Reserved13 => UNKNOWN_KIND,
    }
}

fn long_attr(attr: LongAttr) -> &'static str {
    match attr {
        LongAttr::Begin => "BG",
        LongAttr::Step => "ST",
        LongAttr::Control => "LC",
        LongAttr::CurveControl => "CC",
        LongAttr::End => "EN",
        LongAttr::EndNoAction => "EX",
        LongAttr::None => NONE_CODE,
    }
}

fn direction(dir: Direction) -> &'static str {
    match dir {
        Direction::Auto => "A",
        Direction::Up => "U",
        Direction::Down => "D",
        Direction::Center => "C",
        Direction::Left => "L",
        Direction::Right => "R",
        Direction::UpLeft => "UL",
        Direction::UpRight => "UR",
        Direction::DownLeft => "DL",
        Direction::DownRight => "DR",
        Direction::RotateLeft => "RL",
        Direction::RotateRight => "RR",
        Direction::InOut => "IO",
        Direction::OutIn => "OI",
        Direction::None => NONE_CODE,
    }
}

fn ex_attr(attr: ExAttr) -> &'static str {
    match attr {
        ExAttr::Invert => "IV",
        ExAttr::HasNote => "AT",
        ExAttr::AxisY => "TY",
        ExAttr::AxisZ => "TZ",
        ExAttr::None | ExAttr::ExJudge | ExAttr::Trace => NONE_CODE,
    }
}
