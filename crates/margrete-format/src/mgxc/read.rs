//! Binary `.mgxc` reader, mirroring Margrete's loader (`FUN_140060b10`, `FUN_140062390`).

// Rust guideline compliant 2026-10-09

use margrete_model::{
    Bookmark, BpmChange, Chart, ChartMeta, Difficulty, Direction, ExAttr, LongAttr, Note, NoteKind, NoteSpeedChange, ObjectId,
    ReferenceImage, ScrollSpeedChange, Tick, TimeSignature,
};

use super::field::{Cursor, Value};
use super::{HEIGHT_SCALE_REFERENCE, MAGIC, MAX_VERSION, MIN_VERSION, NOTE_RECORD_LEN, NOTE_RECORD_LEN_V1, tags};
use crate::error::{ErrorKind, FormatError};

/// Field geometry clamps applied by Margrete when loading, by format generation.
struct Clamp {
    min_x: i32,
    field_width: i32,
    max_height: i32,
}

/// Formats before v4 had a 16-lane field and finer AIR heights.
const CLAMP_LEGACY: Clamp = Clamp { min_x: 0, field_width: 16, max_height: 12_960 };
/// v4 allows the extended field (x from -16 to 32) and heights up to 360.
const CLAMP_V4: Clamp = Clamp { min_x: -16, field_width: 32, max_height: margrete_model::MAX_AIR_HEIGHT };
/// Widest note Margrete accepts, in lanes.
const MAX_NOTE_WIDTH: i32 = 16;

/// Parses a binary `.mgxc` file.
///
/// # Errors
///
/// Returns an error when the data is not an `MGXC` container, uses a version outside 1–4, or
/// contains a truncated or invalid record. The error names the byte offset.
pub fn read(data: &[u8]) -> Result<Chart, FormatError> {
    let mut cur = Cursor::new(data, 0);
    if data.len() < 4 || cur.tag()? != MAGIC {
        return Err(FormatError::new(ErrorKind::BadMagic, Some(0)));
    }
    let _declared_size = cur.i32()?;
    let version = cur.i32()?;
    if !(MIN_VERSION..=MAX_VERSION).contains(&version) {
        return Err(FormatError::new(ErrorKind::UnsupportedVersion(version), Some(8)));
    }

    let mut state = Reader { version, height_scale: HEIGHT_SCALE_REFERENCE, chart: Chart::default() };
    while !cur.is_empty() {
        let at = cur.offset();
        let tag = cur.tag()?;
        let len = usize::try_from(cur.i32()?).map_err(|_negative| FormatError::malformed("negative block size", at))?;
        let mut block = cur.sub(len)?;
        match tag {
            tags::META => state.meta(&mut block)?,
            tags::EVNT => state.events(&mut block)?,
            tags::DAT2 => state.notes(&mut block, version)?,
            tags::DATA => state.notes(&mut block, 1)?,
            _ => {
                return Err(FormatError::malformed(format!("unknown block {}", show_tag(tag)), at));
            }
        }
    }
    crate::fixup::sort_events(&mut state.chart.events);
    Ok(state.chart)
}

fn show_tag(tag: [u8; 4]) -> String {
    String::from_utf8_lossy(&tag).escape_default().to_string()
}

struct Reader {
    version: i32,
    /// `HSCL` from the meta block; heights are multiplied by `HEIGHT_SCALE_REFERENCE / height_scale`.
    height_scale: f64,
    chart: Chart,
}

impl Reader {
    fn meta(&mut self, cur: &mut Cursor<'_>) -> Result<(), FormatError> {
        while !cur.is_empty() {
            let at = cur.offset();
            let tag = cur.tag()?;
            let value = cur.field()?;
            if tag == tags::END {
                continue;
            }
            if tag == tags::HSCL {
                let scale = number(&value, at, "HSCL")?;
                if scale <= 0.0 {
                    return Err(FormatError::malformed("AIR height scale must be positive", at));
                }
                self.height_scale = scale;
                continue;
            }
            apply_meta(&mut self.chart.meta, tag, value, at)?;
        }
        Ok(())
    }

    fn events(&mut self, cur: &mut Cursor<'_>) -> Result<(), FormatError> {
        let ev = &mut self.chart.events;
        while !cur.is_empty() {
            let at = cur.offset();
            let tag = cur.tag()?;
            match tag {
                tags::BEAT => ev.time_signatures.push(TimeSignature {
                    id: ObjectId::new(),
                    bar: cur.field_int("beat bar")?,
                    numerator: cur.field_int("beat numerator")?,
                    denominator: cur.field_int("beat denominator")?,
                }),
                tags::BPM => {
                    ev.bpm_changes.push(BpmChange {
                        id: ObjectId::new(),
                        tick: Tick(cur.field_int("bpm tick")?),
                        bpm: cur.field_float("bpm value")?,
                    });
                }
                tags::SMOD => ev.note_speeds.push(NoteSpeedChange {
                    id: ObjectId::new(),
                    tick: Tick(cur.field_int("smod tick")?),
                    speed: cur.field_float("smod speed")?,
                }),
                tags::TIL => ev.scroll_speeds.push(ScrollSpeedChange {
                    id: ObjectId::new(),
                    timeline: cur.field_int("til timeline")?,
                    tick: Tick(cur.field_int("til tick")?),
                    speed: cur.field_float("til speed")?,
                }),
                tags::BMRK => {
                    let id = cur.wide_text("bookmark id")?;
                    let tick = Tick(cur.field_int("bookmark tick")?);
                    let name = cur.wide_text("bookmark name")?;
                    let color_at = cur.offset();
                    let color = cur.wide_text("bookmark colour")?;
                    let color = u32::from_str_radix(&color, 16)
                        .map_err(|_not_hex| FormatError::malformed(format!("bookmark colour {color:?} is not hex"), color_at))?;
                    ev.bookmarks.push(Bookmark { id, tick, name, color });
                }
                tags::MBKM => ev.breaking_markers.push(cur.field_int("breaking marker bar")?),
                tags::RIMG => {
                    let tick = Tick(cur.field_int("reference image tick")?);
                    let param = cur.field_int("reference image parameter")?;
                    let path = cur.wide_text("reference image path")?;
                    ev.reference_images.push(ReferenceImage { tick, param, path });
                }
                _ => {
                    return Err(FormatError::malformed(format!("unknown event {}", show_tag(tag)), at));
                }
            }
            // Every event record ends with a zero word.
            let _terminator = cur.i32()?;
        }
        Ok(())
    }

    fn notes(&mut self, cur: &mut Cursor<'_>, layout: i32) -> Result<(), FormatError> {
        // Path from `chart.notes` to the note that receives attached records.
        let mut current: Option<Vec<usize>> = None;
        while !cur.is_empty() {
            let at = cur.offset();
            let note = self.note(cur, layout, at)?;
            if note.is_root() {
                self.chart.notes.push(note);
                current = Some(vec![self.chart.notes.len() - 1]);
                continue;
            }
            let Some(path) = current.as_mut() else {
                return Err(FormatError::malformed("attached note appears before any parent note", at));
            };
            let parent = node_mut(&mut self.chart.notes, path);
            let takes_children = note.accepts_children();
            parent.children.push(note);
            if takes_children {
                path.push(parent.children.len() - 1);
            }
        }
        Ok(())
    }

    fn note(&self, cur: &mut Cursor<'_>, layout: i32, at: u64) -> Result<Note, FormatError> {
        let record = cur.take(if layout == 1 { NOTE_RECORD_LEN_V1 } else { NOTE_RECORD_LEN })?;
        let mut rec = Cursor::new(record, at as usize);
        let kind_raw = rec.i8()?;
        let long_raw = rec.i8()?;
        let dir_raw = rec.i8()?;
        let ex_raw = rec.i8()?;
        let variation = rec.u8()?;
        let (x, width, raw_height) = match layout {
            1 => (i32::from(rec.u8()?), i32::from(rec.u8()?), i32::from(rec.u8()?)),
            2 | 3 => {
                let x = i32::from(rec.i8()?);
                let width = i32::from(rec.u8()?);
                let _reserved = rec.u8()?;
                let height = i32::from(rec.u16()?);
                let _reserved = rec.u16()?;
                (x, width, height)
            }
            _ => {
                let _reserved = rec.u8()?;
                let width = i32::from(rec.u8()?);
                let x = i32::from(rec.i8()?);
                let height = i32::from(rec.u16()?);
                let _reserved = rec.u16()?;
                (x, width, height)
            }
        };
        let tick = Tick(rec.i32()?);
        let timeline = rec.i32()?;

        let clamp = if self.version < 4 { &CLAMP_LEGACY } else { &CLAMP_V4 };
        let width = width.clamp(1, MAX_NOTE_WIDTH);
        let x = x.clamp(clamp.min_x, clamp.field_width - width);
        let height = ((HEIGHT_SCALE_REFERENCE / self.height_scale) * f64::from(raw_height)) as i32;
        let height = height.clamp(0, clamp.max_height);

        let kind =
            NoteKind::from_raw(kind_raw).ok_or_else(|| FormatError::malformed(format!("unknown note type {kind_raw}"), at))?;
        let long_attr = LongAttr::from_raw(long_raw)
            .ok_or_else(|| FormatError::malformed(format!("unknown long-note role {long_raw}"), at))?;
        let mut note = Note::new(kind, long_attr, tick, x, width);
        note.direction =
            Direction::from_raw(dir_raw).ok_or_else(|| FormatError::malformed(format!("unknown direction {dir_raw}"), at))?;
        note.ex_attr =
            ExAttr::from_raw(ex_raw).ok_or_else(|| FormatError::malformed(format!("unknown extra attribute {ex_raw}"), at))?;
        note.variation = variation;
        note.height = height;
        note.timeline = timeline;
        if kind == NoteKind::AirCrush && long_attr == LongAttr::Begin {
            note.crush_interval = cur.i32()?;
        }
        Ok(note)
    }
}

fn node_mut<'a>(roots: &'a mut [Note], path: &[usize]) -> &'a mut Note {
    let (first, rest) = path.split_first().expect("note path is never empty");
    rest.iter().fold(&mut roots[*first], |node, i| &mut node.children[*i])
}

fn number(value: &Value, at: u64, what: &str) -> Result<f64, FormatError> {
    match value {
        Value::Int(v) => Ok(f64::from(*v)),
        Value::Float(v) => Ok(*v),
        Value::Text(_) => Err(FormatError::malformed(format!("{what}: expected a number, found text"), at)),
    }
}

fn apply_meta(meta: &mut ChartMeta, tag: [u8; 4], value: Value, at: u64) -> Result<(), FormatError> {
    let what = show_tag(tag);
    let int = |v: &Value| number(v, at, &what).map(|n| n as i32);
    let text = |v: Value| match v {
        Value::Text(s) => Ok::<_, FormatError>(s),
        Value::Int(n) => Ok(n.to_string()),
        Value::Float(n) => Ok(n.to_string()),
    };
    match &tag {
        b"titl" => meta.title = text(value)?,
        b"sort" => meta.sort_key = text(value)?,
        b"arts" => meta.artist = text(value)?,
        b"genr" => meta.genre = text(value)?,
        b"dsgn" => meta.designer = text(value)?,
        b"diff" => {
            let raw = int(&value)?;
            meta.difficulty =
                Difficulty::from_raw(raw).ok_or_else(|| FormatError::malformed(format!("unknown difficulty {raw}"), at))?;
        }
        b"plvl" => meta.play_level = text(value)?,
        b"weat" => meta.we_attribute = text(value)?,
        b"cnst" => meta.chart_constant = number(&value, at, &what)?,
        b"sgid" => meta.song_id = text(value)?,
        b"wvfn" => meta.bgm_file = text(value)?,
        b"wvof" => meta.bgm_offset = number(&value, at, &what)?,
        b"wvp0" => meta.bgm_preview_start = number(&value, at, &what)?,
        b"wvp1" => meta.bgm_preview_end = number(&value, at, &what)?,
        b"jack" => meta.jacket = text(value)?,
        b"bgfn" => meta.background = text(value)?,
        b"bgsc" => meta.background_scene = text(value)?,
        b"bgsy" => meta.background_sync = int(&value)? != 0,
        b"flcl" => meta.field_color = text(value)?,
        b"flcx" => meta.field_color_index = int(&value)?,
        b"flbg" => meta.field_background = text(value)?,
        b"flsc" => meta.field_scene = text(value)?,
        b"mtil" => meta.main_timeline = int(&value)?,
        b"mbpm" => meta.main_bpm = number(&value, at, &what)?,
        b"ttrl" => meta.tutorial = int(&value)? != 0,
        b"sofs" => meta.start_offset = int(&value)? != 0,
        b"uclk" => meta.use_click = int(&value)? != 0,
        b"xlng" => meta.ex_long = int(&value)? != 0,
        b"bgmw" => meta.bgm_wait_end = int(&value)? != 0,
        b"atls" => meta.author_list = text(value)?,
        b"atst" => meta.author_sites = text(value)?,
        b"durl" => meta.download_url = text(value)?,
        b"lcpy" => meta.copyright = text(value)?,
        b"ltyp" => meta.license = text(value)?,
        b"lurl" => meta.license_url = text(value)?,
        b"xver" => meta.ex_version = int(&value)?,
        b"xfld" => meta.extended_field = int(&value)? != 0,
        b"cmmt" => meta.comment = text(value)?,
        b"CTCK" => meta.ctck = int(&value)?,
        b"LXFN" => meta.lxfn = text(value)?,
        // Margrete ignores meta tags it does not know; so do we.
        _ => {}
    }
    Ok(())
}
