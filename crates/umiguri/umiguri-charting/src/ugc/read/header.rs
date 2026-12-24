//! `@TAG<TAB>value...` header lines (`FUN_14007dba0`).
//!
//! Tags are case-sensitive. Unknown tags, and known tags with too few values, are ignored.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Difficulty, ObjectId, TimeSignature};

use super::raw::{HEIGHT_DIVISOR_HIGH, HEIGHT_DIVISOR_LOW, Importer, PendingSpeed, PendingValue};
use super::text::{self, Units};
use chunithm_charting::format_error::FormatError;
use crate::mgcf::lexer;

/// First version whose `@FLDCOL` is a colour index rather than a colour string.
const FLDCOL_INDEX_SINCE: u32 = 7;

/// First version that is not upgraded on load (`chart+8`).
const MODERN_SINCE: u32 = 8;

/// First version that honours `@FLAG HIPRECISION`.
const HIPRECISION_SINCE: u32 = 8;

/// First version that honours `@FLAG EXFIELD`.
const EXFIELD_SINCE: u32 = 9;

/// Parses one header line; `tokens` are its TAB-separated fields, starting with the tag.
///
/// # Errors
///
/// Fails on an empty `@BPM`, `@TIL` or `@SPDMOD` position, where Margrete crashes.
pub(super) fn parse(importer: &mut Importer, tokens: &[&Units], line: u64) -> Result<(), FormatError> {
    let Some(&tag) = tokens.first() else {
        return Err(FormatError::malformed("header line without a tag", line));
    };
    let n = tokens.len();
    let tag = String::from_utf16_lossy(tag);
    let string = |i: usize| String::from_utf16_lossy(tokens[i]);
    let integer = |i: usize| text::int(tokens[i]);
    let float = |i: usize| text::float(tokens[i]);
    let metadata = &mut importer.chart.metadata;
    match tag.as_str() {
        "VER" => {
            if n >= 2 && importer.version == 0 {
                importer.version = integer(1) as u32;
            }
            if importer.version >= MODERN_SINCE {
                importer.modern = true;
            }
        }
        "EXVER" if n >= 2 => metadata.ex_version = integer(1),
        "TITLE" if n >= 2 => metadata.title = string(1),
        "SORT" if n >= 2 => metadata.sort_key = string(1),
        "ARTIST" if n >= 2 => metadata.artist = string(1),
        "GENRE" if n >= 2 => metadata.genre = string(1),
        "DESIGN" if n >= 2 => metadata.designer = string(1),
        "DIFF" if n >= 2 => {
            let last = Difficulty::Ultima.to_raw();
            metadata.difficulty = Difficulty::from_raw(integer(1).clamp(0, last)).unwrap_or_default();
        }
        "LEVEL" if n >= 2 => metadata.play_level = string(1),
        "WEATTR" if n >= 2 => metadata.we_attribute = string(1),
        "CONST" if n >= 2 => metadata.chart_constant = float(1),
        "SONGID" if n >= 2 => metadata.song_id = string(1),
        "BGM" if n >= 2 => metadata.bgm_file = string(1),
        "BGMOFS" if n >= 2 => metadata.bgm_offset = float(1),
        "BGMPRV" if n >= 3 => {
            metadata.bgm_preview_start = float(1);
            metadata.bgm_preview_end = float(2);
        }
        "JACKET" if n >= 2 => metadata.jacket = string(1),
        "BGIMG" if n >= 2 => metadata.background = string(1),
        "BGSCENE" if n >= 2 => metadata.background_scene = string(1),
        "BGMODE" if n >= 3 && text::eq(tokens[1], "PASSIVE") => metadata.background_sync = !flag(tokens[2]),
        "FLDCOL" if n >= 2 => {
            if importer.version >= FLDCOL_INDEX_SINCE {
                metadata.field_color_index = integer(1);
            } else {
                metadata.field_color = string(1);
            }
        }
        "FLDIMG" if n >= 2 => metadata.field_background = string(1),
        "FLDSCENE" if n >= 2 => metadata.field_scene = string(1),
        "TICKS" if n >= 2 => importer.ticks_per_bar = integer(1).wrapping_mul(TICKS_BEATS_PER_BAR),
        "MAINTIL" if n >= 2 => metadata.main_timeline = integer(1),
        "MAINBPM" if n >= 2 => metadata.main_bpm = float(1),
        "BPM" if n >= 3 => {
            let position = text::position(tokens[1], line)?;
            importer.bpm.push(PendingValue { position, value: float(2) });
        }
        "BEAT" if n >= 4 => {
            let bar = integer(1);
            if bar >= 0 {
                let time_signature = TimeSignature { id: ObjectId::new(), bar, numerator: integer(2), denominator: integer(3) };
                importer.chart.events.time_signatures.push(time_signature);
            }
        }
        "TIL" if n >= 4 => {
            let position = text::position(tokens[2], line)?;
            importer.scroll_speeds.push(PendingSpeed { timeline: integer(1), position, value: float(3) });
        }
        "SPDMOD" if n >= 3 => {
            let position = text::position(tokens[1], line)?;
            importer.note_speeds.push(PendingValue { position, value: float(2) });
        }
        "USETIL" if n >= 2 => importer.timeline = integer(1),
        "FLAG" if n >= 3 => set_flag(importer, tokens[1], flag(tokens[2])),
        "LICENSE" if n >= 2 => {
            metadata.license = string(1);
            if n >= 3 {
                metadata.license_url = string(2);
            }
        }
        "DLURL" if n >= 2 => metadata.download_url = string(1),
        "COPYRIGHT" if n >= 2 => metadata.copyright = string(1),
        "CMT" if n >= 2 => {
            metadata.comment.push_str(&string(1));
            metadata.comment.push_str("\r\n");
        }
        _ => {}
    }
    Ok(())
}

/// `@TICKS` counts ticks per beat; positions use four beats per bar.
const TICKS_BEATS_PER_BAR: i32 = 4;

/// Boolean value of a header field, compared after ASCII lower-casing.
fn flag(s: &Units) -> bool {
    lexer::boolean(&String::from_utf16_lossy(s).to_ascii_lowercase())
}

/// Applies `@FLAG name value`.
fn set_flag(importer: &mut Importer, name: &Units, value: bool) {
    let metadata = &mut importer.chart.metadata;
    match String::from_utf16_lossy(name).as_str() {
        "DIFFTTL" => {
            metadata.tutorial = value;
            if value {
                metadata.use_click = false;
            }
        }
        "SOFFSET" => metadata.start_offset = value,
        "CLICK" => metadata.use_click = value,
        "EXLONG" => metadata.ex_long = value,
        "BGMWCMP" => metadata.bgm_wait_end = value,
        "HIPRECISION" if importer.version >= HIPRECISION_SINCE => {
            importer.high_precision = value;
            importer.height_divisor = if value { HEIGHT_DIVISOR_HIGH } else { HEIGHT_DIVISOR_LOW };
        }
        "EXFIELD" if importer.version >= EXFIELD_SINCE => metadata.extended_field = value,
        _ => {}
    }
}
