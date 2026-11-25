//! Margrete's `MGCF0` text chart format, accepted by File > Open and used for the clipboard.
//!
//! See `docs/formats.md` §2. The reader is as lenient as Margrete's (`FUN_14005cf00`): unknown
//! or incomplete lines are skipped and malformed numbers read as 0. Only a wrong signature, an
//! unsupported version, or a child note without a parent fail the load.

// Rust guideline compliant 2026-10-09

pub(crate) mod lex;
mod notes;
mod write;

pub use write::write;

use margrete_model::{
    Bookmark, BpmChange, Chart, ChartMeta, Difficulty, NoteSpeedChange, ObjectId, ReferenceImage, ScrollSpeedChange, Tick,
    TimeSignature,
};

use crate::error::{ErrorKind, FormatError};

/// First characters of every text chart.
pub const SIGNATURE: &str = "MGCF0";

/// Newest `VERSION` this reader understands (the version Margrete 1.9.3 writes).
const MAX_VERSION: i32 = 3;

/// Highest `DIFFICULTY` value; larger values are clamped to it.
const MAX_DIFFICULTY: i32 = 5;

/// Line ending Margrete appends to each `COMMENT` line.
const COMMENT_LINE_END: &str = "\r\n";

/// Decodes a text chart file to a string.
///
/// Accepts UTF-16LE (with or without a byte-order mark), UTF-16BE with a byte-order mark, and
/// UTF-8 (with or without a byte-order mark). A file is taken as UTF-16LE without a mark when its
/// second byte is 0, which holds for every text chart because they start with `MGCF0`.
///
/// # Errors
///
/// Returns an error when the bytes are not valid in the detected encoding.
pub fn decode(bytes: &[u8]) -> Result<String, FormatError> {
    let utf16 = |body: &[u8], from: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = body.chunks(2).map(|c| from([c[0], c.get(1).copied().unwrap_or(0)])).collect();
        String::from_utf16(&units).map_err(|e| FormatError::malformed(format!("invalid UTF-16 text: {e}"), 0))
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => utf8(rest),
        [_, 0, ..] => utf16(bytes, u16::from_le_bytes),
        _ => utf8(bytes),
    }
}

fn utf8(bytes: &[u8]) -> Result<String, FormatError> {
    String::from_utf8(bytes.to_vec())
        .map_err(|e| FormatError::malformed(format!("invalid UTF-8 text: {e}"), e.utf8_error().valid_up_to() as u64))
}

/// Section selected by the last `BEGIN` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    None,
    Meta,
    Header,
    Notes,
}

/// Parses a decoded text chart.
///
/// # Errors
///
/// Returns an error when the text does not start with `MGCF0`, declares a `VERSION` newer than
/// 3, or has a child note line before any top-level note. The error names the 1-based line.
pub fn read(text: &str) -> Result<Chart, FormatError> {
    if !text.starts_with(SIGNATURE) {
        return Err(FormatError::new(ErrorKind::BadMagic, Some(1)));
    }
    let mut chart = Chart::default();
    let mut section = Section::None;
    let mut version = 0;
    let mut notes = notes::NoteBuilder::default();

    // Margrete ends a line at CR or LF and skips empty lines. Errors report LF-counted line
    // numbers, which is what a text editor shows for both CRLF and LF files.
    let lines = text.split('\n').enumerate().flat_map(|(i, l)| l.split('\r').map(move |part| (i as u64 + 1, part)));
    for (line_no, line) in lines {
        if line.is_empty() {
            continue;
        }
        let tok = lex::tokens(line);
        if tok[0] == "BEGIN" {
            section = match tok.get(1) {
                Some(&"META") => Section::Meta,
                Some(&"HEADER") => Section::Header,
                Some(&"NOTES") => Section::Notes,
                _ => section,
            };
            continue;
        }
        if section == Section::None {
            // `FMTVER` is also read here, into a field no other format stores; it is ignored.
            if tok[0] == "VERSION" && tok.len() >= 2 {
                version = lex::int(tok[1]);
            }
            continue;
        }
        if version > MAX_VERSION {
            return Err(FormatError::new(ErrorKind::UnsupportedVersion(version), Some(line_no)));
        }
        match section {
            Section::Meta => meta(&mut chart, &tok),
            Section::Header => header(&mut chart, &tok),
            Section::Notes => notes.line(&mut chart.notes, &tok, version, line_no)?,
            Section::None => unreachable!("handled above"),
        }
    }
    crate::fixup::sort_events(&mut chart.events);
    crate::fixup::prune(&mut chart.notes);
    Ok(chart)
}

/// Handles one `META` line (`FUN_14005d670`).
fn meta(chart: &mut Chart, tok: &[&str]) {
    let Some(&arg) = tok.get(1) else { return };
    let m: &mut ChartMeta = &mut chart.meta;
    let text = |field: &mut String| arg.clone_into(field);
    match tok[0] {
        "TITLE" => text(&mut m.title),
        "SORT" => text(&mut m.sort_key),
        "ARTIST" => text(&mut m.artist),
        "GENRE" => text(&mut m.genre),
        "DESIGNER" => text(&mut m.designer),
        "DIFFICULTY" => {
            let raw = lex::int(arg).clamp(0, MAX_DIFFICULTY);
            m.difficulty = Difficulty::from_raw(raw).unwrap_or_default();
        }
        "PLAYLEVEL" => text(&mut m.play_level),
        "WEATTRIBUTE" => text(&mut m.we_attribute),
        "CHARTCONST" => m.chart_constant = lex::float(arg),
        "SONGID" => text(&mut m.song_id),
        "BGM" => text(&mut m.bgm_file),
        "BGMOFFSET" => m.bgm_offset = lex::float(arg),
        "BGMPREVIEW" => {
            if let Some(&end) = tok.get(2) {
                m.bgm_preview_start = lex::float(arg);
                m.bgm_preview_end = lex::float(end);
            }
        }
        "JACKET" => text(&mut m.jacket),
        "BG" => text(&mut m.background),
        "BGSCENE" => text(&mut m.background_scene),
        "BGSYNC" => m.background_sync = lex::boolean(arg),
        "FIELDCOL" => text(&mut m.field_color),
        "FIELDCOLINDEX" => m.field_color_index = lex::int(arg),
        "FIELDBG" => text(&mut m.field_background),
        "FIELDSCENE" => text(&mut m.field_scene),
        "MAINTIL" => m.main_timeline = lex::int(arg),
        "MAINBPM" => m.main_bpm = lex::float(arg),
        "TUTORIAL" => m.tutorial = lex::boolean(arg),
        "SOFFSET" => m.start_offset = lex::boolean(arg),
        "USECLICK" => m.use_click = lex::boolean(arg),
        "EXLONG" => m.ex_long = lex::boolean(arg),
        "BGMWAITEND" => m.bgm_wait_end = lex::boolean(arg),
        "AUTHOR_LIST" => text(&mut m.author_list),
        "AUTHOR_SITES" => text(&mut m.author_sites),
        "DLURL" => text(&mut m.download_url),
        "COPYRIGHT" => text(&mut m.copyright),
        "EXVER" => m.ex_version = lex::int(arg),
        "LICENSE" => {
            text(&mut m.license);
            if let Some(&url) = tok.get(2) {
                url.clone_into(&mut m.license_url);
            }
        }
        "COMMENT" => {
            m.comment.push_str(arg);
            m.comment.push_str(COMMENT_LINE_END);
        }
        "BMARKER" => chart.events.breaking_markers.push(lex::int(arg)),
        "BKMRK" => {
            if let [_, id, tick, name, color, ..] = tok
                && let (true, Some(color)) = (is_valid_uuid(id), parse_color(color))
            {
                chart.events.bookmarks.push(Bookmark {
                    id: (*id).to_owned(),
                    tick: Tick(lex::int(tick)),
                    name: (*name).to_owned(),
                    color,
                });
            }
        }
        "REFIMG" => {
            if let [_, tick, param, path, ..] = tok {
                chart.events.reference_images.push(ReferenceImage {
                    tick: Tick(lex::int(tick)),
                    param: lex::int(param),
                    path: (*path).to_owned(),
                });
            }
        }
        _ => {}
    }
}

/// Handles one `HEADER` line (`FUN_14005ec10`).
fn header(chart: &mut Chart, tok: &[&str]) {
    let ev = &mut chart.events;
    match tok {
        ["BPM", tick, bpm, ..] => {
            ev.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(lex::int(tick)), bpm: lex::float(bpm) });
        }
        ["BEAT", bar, num, den, ..] => {
            let bar = lex::int(bar);
            // Margrete drops time signatures before the first bar.
            if bar >= 0 {
                ev.time_signatures.push(TimeSignature {
                    id: ObjectId::new(),
                    bar,
                    numerator: lex::int(num),
                    denominator: lex::int(den),
                });
            }
        }
        ["TIL", id, tick, speed, ..] => ev.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: lex::int(id),
            tick: Tick(lex::int(tick)),
            speed: lex::float(speed),
        }),
        ["SPDMOD", tick, speed, ..] => {
            ev.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(lex::int(tick)), speed: lex::float(speed) });
        }
        _ => {}
    }
}

/// A bookmark id must be a non-nil UUID: 32 hex digits, optionally hyphenated and braced.
///
/// The accepted spellings are inferred; Margrete parses the id with `FUN_140003f50`.
fn is_valid_uuid(s: &str) -> bool {
    let s = s.strip_prefix('{').and_then(|s| s.strip_suffix('}')).unwrap_or(s);
    let hex: Vec<u8> = s.bytes().filter(|b| *b != b'-').collect();
    hex.len() == 32 && hex.iter().all(u8::is_ascii_hexdigit) && hex.iter().any(|b| *b != b'0')
}

/// Parses a bookmark colour as `RRGGBB` hex, optionally prefixed with `#` (inferred format).
fn parse_color(s: &str) -> Option<u32> {
    u32::from_str_radix(s.trim_start_matches('#'), 16).ok()
}
