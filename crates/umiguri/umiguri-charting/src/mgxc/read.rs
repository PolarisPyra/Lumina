//! Binary `.mgxc` reader, mirroring Margrete's loader (`FUN_140060b10`, `FUN_140062390`).

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{
    Bookmark, BpmChange, Chart, ChartMetadata, Difficulty, Direction, ExAttribute, LongAttribute, Note, NoteKind, NoteSpeedChange, ObjectId,
    ReferenceImage, ScrollSpeedChange, Tick, TimeSignature,
};

use super::field::{Cursor, Value};
use super::{HEIGHT_SCALE_REFERENCE, MAGIC, MAX_VERSION, MIN_VERSION, NOTE_RECORD_LENGTH, NOTE_RECORD_LENGTH_V1, tags};
use chunithm_charting::format_error::{ErrorKind, FormatError};

/// Field geometry clamps applied by Margrete when loading, by format generation.
struct Clamp {
    min_x: i32,
    field_width: i32,
    max_height: i32,
}

/// Formats before v4 had a 16-lane field and finer AIR heights.
const CLAMP_LEGACY: Clamp = Clamp { min_x: 0, field_width: 16, max_height: 12_960 };
/// v4 allows the extended field (x from -16 to 32) and heights up to 360.
const CLAMP_V4: Clamp = Clamp { min_x: -16, field_width: 32, max_height: chunithm_charting::model::MAX_AIR_HEIGHT };
/// Widest note Margrete accepts, in lanes.
const MAX_NOTE_WIDTH: i32 = 16;

/// First format version with the extended field.
const EXTENDED_FIELD_VERSION: i32 = 4;

/// Bytes of a block, field or file tag.
const TAG_LENGTH: usize = 4;

/// Byte offset of the version word in the file.
const VERSION_OFFSET: u64 = 8;

/// Radix of the bookmark colours.
const HEX_RADIX: u32 = 16;

/// Parses a binary `.mgxc` file.
///
/// # Errors
///
/// Returns an error when the data is not an `MGXC` container, uses a version outside 1–4, or
/// contains a truncated or invalid record. The error names the byte offset.
pub fn read(data: &[u8]) -> Result<Chart, FormatError> {
    let mut cursor = Cursor::new(data, 0);
    if data.len() < TAG_LENGTH || cursor.tag()? != MAGIC {
        return Err(FormatError::new(ErrorKind::BadMagic, Some(0)));
    }
    let _declared_size = cursor.i32()?;
    let version = cursor.i32()?;
    if !(MIN_VERSION..=MAX_VERSION).contains(&version) {
        return Err(FormatError::new(ErrorKind::UnsupportedVersion(version), Some(VERSION_OFFSET)));
    }

    let mut state = Reader { version, height_scale: HEIGHT_SCALE_REFERENCE, chart: Chart::default() };
    while !cursor.is_empty() {
        let at = cursor.offset();
        let tag = cursor.tag()?;
        let length = usize::try_from(cursor.i32()?).map_err(|_negative| FormatError::malformed("negative block size", at))?;
        let mut block = cursor.sub(length)?;
        match tag {
            tags::METADATA => state.metadata(&mut block)?,
            tags::EVNT => state.events(&mut block)?,
            tags::DAT2 => state.notes(&mut block, version)?,
            tags::DATA => state.notes(&mut block, 1)?,
            _ => {
                return Err(FormatError::malformed(format!("unknown block {}", show_tag(tag)), at));
            }
        }
    }
    crate::normalization::sort_events(&mut state.chart.events);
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
    fn metadata(&mut self, cursor: &mut Cursor<'_>) -> Result<(), FormatError> {
        while !cursor.is_empty() {
            let at = cursor.offset();
            let tag = cursor.tag()?;
            let value = cursor.field()?;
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
            apply_metadata(&mut self.chart.metadata, tag, value, at)?;
        }
        Ok(())
    }

    fn events(&mut self, cursor: &mut Cursor<'_>) -> Result<(), FormatError> {
        let events = &mut self.chart.events;
        while !cursor.is_empty() {
            let at = cursor.offset();
            let tag = cursor.tag()?;
            match tag {
                tags::BEAT => events.time_signatures.push(TimeSignature {
                    id: ObjectId::new(),
                    bar: cursor.field_int("beat bar")?,
                    numerator: cursor.field_int("beat numerator")?,
                    denominator: cursor.field_int("beat denominator")?,
                }),
                tags::BPM => {
                    events.bpm_changes.push(BpmChange {
                        id: ObjectId::new(),
                        tick: Tick(cursor.field_int("bpm tick")?),
                        bpm: cursor.field_float("bpm value")?,
                    });
                }
                tags::SMOD => events.note_speeds.push(NoteSpeedChange {
                    id: ObjectId::new(),
                    tick: Tick(cursor.field_int("smod tick")?),
                    duration: 0,
                    speed: cursor.field_float("smod speed")?,
                }),
                tags::TIL => events.scroll_speeds.push(ScrollSpeedChange {
                    id: ObjectId::new(),
                    timeline: cursor.field_int("til timeline")?,
                    tick: Tick(cursor.field_int("til tick")?),
                    speed: cursor.field_float("til speed")?,
                }),
                tags::BMRK => {
                    let id = cursor.wide_text("bookmark id")?;
                    let tick = Tick(cursor.field_int("bookmark tick")?);
                    let name = cursor.wide_text("bookmark name")?;
                    let color_at = cursor.offset();
                    let color = cursor.wide_text("bookmark colour")?;
                    let color = u32::from_str_radix(&color, HEX_RADIX)
                        .map_err(|_not_hex| FormatError::malformed(format!("bookmark colour {color:?} is not hex"), color_at))?;
                    events.bookmarks.push(Bookmark { id, tick, name, color });
                }
                tags::MBKM => events.breaking_markers.push(cursor.field_int("breaking marker bar")?),
                tags::RIMG => {
                    let tick = Tick(cursor.field_int("reference image tick")?);
                    let parameter = cursor.field_int("reference image parameter")?;
                    let path = cursor.wide_text("reference image path")?;
                    events.reference_images.push(ReferenceImage { tick, parameter, path });
                }
                _ => {
                    return Err(FormatError::malformed(format!("unknown event {}", show_tag(tag)), at));
                }
            }
            // Every event record ends with a zero word.
            let _terminator = cursor.i32()?;
        }
        Ok(())
    }

    fn notes(&mut self, cursor: &mut Cursor<'_>, layout: i32) -> Result<(), FormatError> {
        // Path from `chart.notes` to the note that receives attached records.
        let mut current: Option<Vec<usize>> = None;
        while !cursor.is_empty() {
            let at = cursor.offset();
            let note = self.note(cursor, layout, at)?;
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

    fn note(&self, cursor: &mut Cursor<'_>, layout: i32, at: u64) -> Result<Note, FormatError> {
        let record = cursor.take(if layout == 1 { NOTE_RECORD_LENGTH_V1 } else { NOTE_RECORD_LENGTH })?;
        let mut fields = Cursor::new(record, at as usize);
        let kind_raw = fields.i8()?;
        let long_raw = fields.i8()?;
        let direction_raw = fields.i8()?;
        let ex_raw = fields.i8()?;
        let variation = fields.u8()?;
        let (x, width, raw_height) = match layout {
            1 => (i32::from(fields.u8()?), i32::from(fields.u8()?), i32::from(fields.u8()?)),
            2 | 3 => {
                let x = i32::from(fields.i8()?);
                let width = i32::from(fields.u8()?);
                let _reserved = fields.u8()?;
                let height = i32::from(fields.u16()?);
                let _reserved = fields.u16()?;
                (x, width, height)
            }
            _ => {
                let _reserved = fields.u8()?;
                let width = i32::from(fields.u8()?);
                let x = i32::from(fields.i8()?);
                let height = i32::from(fields.u16()?);
                let _reserved = fields.u16()?;
                (x, width, height)
            }
        };
        let tick = Tick(fields.i32()?);
        let timeline = fields.i32()?;

        let clamp = if self.version < EXTENDED_FIELD_VERSION { &CLAMP_LEGACY } else { &CLAMP_V4 };
        let width = width.clamp(1, MAX_NOTE_WIDTH);
        let x = x.clamp(clamp.min_x, clamp.field_width - width);
        let height = ((HEIGHT_SCALE_REFERENCE / self.height_scale) * f64::from(raw_height)) as i32;
        let height = height.clamp(0, clamp.max_height);

        let kind =
            NoteKind::from_raw(kind_raw).ok_or_else(|| FormatError::malformed(format!("unknown note type {kind_raw}"), at))?;
        let long_attribute = LongAttribute::from_raw(long_raw)
            .ok_or_else(|| FormatError::malformed(format!("unknown long-note role {long_raw}"), at))?;
        let mut note = Note::new(kind, long_attribute, tick, x, width);
        note.direction =
            Direction::from_raw(direction_raw).ok_or_else(|| FormatError::malformed(format!("unknown direction {direction_raw}"), at))?;
        note.ex_attribute =
            ExAttribute::from_raw(ex_raw).ok_or_else(|| FormatError::malformed(format!("unknown extra attribute {ex_raw}"), at))?;
        note.variation = variation;
        note.height = height;
        note.timeline = timeline;
        if kind == NoteKind::AirCrush && long_attribute == LongAttribute::Begin {
            note.crush_interval = cursor.i32()?;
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

fn apply_metadata(metadata: &mut ChartMetadata, tag: [u8; 4], value: Value, at: u64) -> Result<(), FormatError> {
    let what = show_tag(tag);
    let integer = |v: &Value| number(v, at, &what).map(|n| n as i32);
    let text = |v: Value| match v {
        Value::Text(s) => Ok::<_, FormatError>(s),
        Value::Int(n) => Ok(n.to_string()),
        Value::Float(n) => Ok(n.to_string()),
    };
    match &tag {
        b"titl" => metadata.title = text(value)?,
        b"sort" => metadata.sort_key = text(value)?,
        b"arts" => metadata.artist = text(value)?,
        b"genr" => metadata.genre = text(value)?,
        b"dsgn" => metadata.designer = text(value)?,
        b"diff" => {
            let raw = integer(&value)?;
            metadata.difficulty =
                Difficulty::from_raw(raw).ok_or_else(|| FormatError::malformed(format!("unknown difficulty {raw}"), at))?;
        }
        b"plvl" => metadata.play_level = text(value)?,
        b"weat" => metadata.we_attribute = text(value)?,
        b"cnst" => metadata.chart_constant = number(&value, at, &what)?,
        b"sgid" => metadata.song_id = text(value)?,
        b"wvfn" => metadata.bgm_file = text(value)?,
        b"wvof" => metadata.bgm_offset = number(&value, at, &what)?,
        b"wvp0" => metadata.bgm_preview_start = number(&value, at, &what)?,
        b"wvp1" => metadata.bgm_preview_end = number(&value, at, &what)?,
        b"jack" => metadata.jacket = text(value)?,
        b"bgfn" => metadata.background = text(value)?,
        b"bgsc" => metadata.background_scene = text(value)?,
        b"bgsy" => metadata.background_sync = integer(&value)? != 0,
        b"flcl" => metadata.field_color = text(value)?,
        b"flcx" => metadata.field_color_index = integer(&value)?,
        b"flbg" => metadata.field_background = text(value)?,
        b"flsc" => metadata.field_scene = text(value)?,
        b"mtil" => metadata.main_timeline = integer(&value)?,
        b"mbpm" => metadata.main_bpm = number(&value, at, &what)?,
        b"ttrl" => metadata.tutorial = integer(&value)? != 0,
        b"sofs" => metadata.start_offset = integer(&value)? != 0,
        b"uclk" => metadata.use_click = integer(&value)? != 0,
        b"xlng" => metadata.ex_long = integer(&value)? != 0,
        b"bgmw" => metadata.bgm_wait_end = integer(&value)? != 0,
        b"atls" => metadata.author_list = text(value)?,
        b"atst" => metadata.author_sites = text(value)?,
        b"durl" => metadata.download_url = text(value)?,
        b"lcpy" => metadata.copyright = text(value)?,
        b"ltyp" => metadata.license = text(value)?,
        b"lurl" => metadata.license_url = text(value)?,
        b"xver" => metadata.ex_version = integer(&value)?,
        b"xfld" => metadata.extended_field = integer(&value)? != 0,
        b"cmmt" => metadata.comment = text(value)?,
        b"CTCK" => metadata.cursor_tick = integer(&value)?,
        b"LXFN" => metadata.lxfn = text(value)?,
        // Margrete ignores meta tags it does not know; so do we.
        _ => {}
    }
    Ok(())
}
