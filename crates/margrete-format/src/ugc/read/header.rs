//! `@TAG<TAB>value...` header lines (`FUN_14007dba0`).
//!
//! Tags are case-sensitive. Unknown tags, and known tags with too few values, are ignored.

// Rust guideline compliant 2026-10-09

use margrete_model::{Difficulty, ObjectId, TimeSignature};

use super::raw::{HEIGHT_DIVISOR_HIGH, HEIGHT_DIVISOR_LOW, Importer, PendingSpeed, PendingValue};
use super::text::{self, Units};
use crate::error::FormatError;
use crate::mgcf::lex;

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
pub(super) fn parse(st: &mut Importer, tokens: &[&Units], line: u64) -> Result<(), FormatError> {
    let Some(&tag) = tokens.first() else {
        return Err(FormatError::malformed("header line without a tag", line));
    };
    let n = tokens.len();
    let tag = String::from_utf16_lossy(tag);
    let string = |i: usize| String::from_utf16_lossy(tokens[i]);
    let int = |i: usize| text::int(tokens[i]);
    let float = |i: usize| text::float(tokens[i]);
    let meta = &mut st.chart.meta;
    match tag.as_str() {
        "VER" => {
            if n >= 2 && st.version == 0 {
                st.version = int(1) as u32;
            }
            if st.version >= MODERN_SINCE {
                st.modern = true;
            }
        }
        "EXVER" if n >= 2 => meta.ex_version = int(1),
        "TITLE" if n >= 2 => meta.title = string(1),
        "SORT" if n >= 2 => meta.sort_key = string(1),
        "ARTIST" if n >= 2 => meta.artist = string(1),
        "GENRE" if n >= 2 => meta.genre = string(1),
        "DESIGN" if n >= 2 => meta.designer = string(1),
        "DIFF" if n >= 2 => {
            let last = Difficulty::Ultima.to_raw();
            meta.difficulty = Difficulty::from_raw(int(1).clamp(0, last)).unwrap_or_default();
        }
        "LEVEL" if n >= 2 => meta.play_level = string(1),
        "WEATTR" if n >= 2 => meta.we_attribute = string(1),
        "CONST" if n >= 2 => meta.chart_constant = float(1),
        "SONGID" if n >= 2 => meta.song_id = string(1),
        "BGM" if n >= 2 => meta.bgm_file = string(1),
        "BGMOFS" if n >= 2 => meta.bgm_offset = float(1),
        "BGMPRV" if n >= 3 => {
            meta.bgm_preview_start = float(1);
            meta.bgm_preview_end = float(2);
        }
        "JACKET" if n >= 2 => meta.jacket = string(1),
        "BGIMG" if n >= 2 => meta.background = string(1),
        "BGSCENE" if n >= 2 => meta.background_scene = string(1),
        "BGMODE" if n >= 3 && text::eq(tokens[1], "PASSIVE") => meta.background_sync = !flag(tokens[2]),
        "FLDCOL" if n >= 2 => {
            if st.version >= FLDCOL_INDEX_SINCE {
                meta.field_color_index = int(1);
            } else {
                meta.field_color = string(1);
            }
        }
        "FLDIMG" if n >= 2 => meta.field_background = string(1),
        "FLDSCENE" if n >= 2 => meta.field_scene = string(1),
        "TICKS" if n >= 2 => st.ticks_per_bar = int(1).wrapping_mul(TICKS_BEATS_PER_BAR),
        "MAINTIL" if n >= 2 => meta.main_timeline = int(1),
        "MAINBPM" if n >= 2 => meta.main_bpm = float(1),
        "BPM" if n >= 3 => {
            let position = text::position(tokens[1], line)?;
            st.bpm.push(PendingValue { position, value: float(2) });
        }
        "BEAT" if n >= 4 => {
            let bar = int(1);
            if bar >= 0 {
                let ts = TimeSignature { id: ObjectId::new(), bar, numerator: int(2), denominator: int(3) };
                st.chart.events.time_signatures.push(ts);
            }
        }
        "TIL" if n >= 4 => {
            let position = text::position(tokens[2], line)?;
            st.scroll_speeds.push(PendingSpeed { timeline: int(1), position, value: float(3) });
        }
        "SPDMOD" if n >= 3 => {
            let position = text::position(tokens[1], line)?;
            st.note_speeds.push(PendingValue { position, value: float(2) });
        }
        "USETIL" if n >= 2 => st.timeline = int(1),
        "FLAG" if n >= 3 => set_flag(st, tokens[1], flag(tokens[2])),
        "LICENSE" if n >= 2 => {
            meta.license = string(1);
            if n >= 3 {
                meta.license_url = string(2);
            }
        }
        "DLURL" if n >= 2 => meta.download_url = string(1),
        "COPYRIGHT" if n >= 2 => meta.copyright = string(1),
        "CMT" if n >= 2 => {
            meta.comment.push_str(&string(1));
            meta.comment.push_str("\r\n");
        }
        _ => {}
    }
    Ok(())
}

/// `@TICKS` counts ticks per beat; positions use four beats per bar.
const TICKS_BEATS_PER_BAR: i32 = 4;

/// Boolean value of a header field, compared after ASCII lower-casing.
fn flag(s: &Units) -> bool {
    lex::boolean(&String::from_utf16_lossy(s).to_ascii_lowercase())
}

/// Applies `@FLAG name value`.
fn set_flag(st: &mut Importer, name: &Units, value: bool) {
    let meta = &mut st.chart.meta;
    match String::from_utf16_lossy(name).as_str() {
        "DIFFTTL" => {
            meta.tutorial = value;
            if value {
                meta.use_click = false;
            }
        }
        "SOFFSET" => meta.start_offset = value,
        "CLICK" => meta.use_click = value,
        "EXLONG" => meta.ex_long = value,
        "BGMWCMP" => meta.bgm_wait_end = value,
        "HIPRECISION" if st.version >= HIPRECISION_SINCE => {
            st.high_precision = value;
            st.height_divisor = if value { HEIGHT_DIVISOR_HIGH } else { HEIGHT_DIVISOR_LOW };
        }
        "EXFIELD" if st.version >= EXFIELD_SINCE => meta.extended_field = value,
        _ => {}
    }
}
