//! Binary `.mgxc` writer, mirroring Margrete's saver (`FUN_14005a2c0` and the block writers).

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Chart, ChartMetadata, Events, LongAttribute, Note, NoteKind};

use super::field::Sink;
use super::{HEIGHT_SCALE_REFERENCE, MAGIC, MAX_VERSION, tags};

/// Size of the `MGXC` tag plus the size word, which the size word does not count.
const CONTAINER_HEADER_LENGTH: usize = 8;
/// Byte offset of the size word, which ends the header.
const SIZE_WORD_OFFSET: usize = 4;

/// Serialises a chart as `.mgxc` version 4, in the byte layout Margrete 1.9.3 writes.
#[must_use]
pub fn write(chart: &Chart) -> Vec<u8> {
    let mut out = Sink::default();
    out.bytes(&MAGIC);
    out.i32(0); // patched below
    out.i32(MAX_VERSION);
    block(&mut out, tags::METADATA, |s| metadata(s, &chart.metadata));
    block(&mut out, tags::EVNT, |s| events(s, &chart.events));
    block(&mut out, tags::DAT2, |s| {
        for root in &chart.notes {
            root.walk(&mut |n| note(s, n));
        }
    });
    let size = i32::try_from(out.buffer.len() - CONTAINER_HEADER_LENGTH).unwrap_or(i32::MAX);
    out.buffer[SIZE_WORD_OFFSET..CONTAINER_HEADER_LENGTH].copy_from_slice(&size.to_le_bytes());
    out.buffer
}

fn block(out: &mut Sink, tag: [u8; 4], fill: impl FnOnce(&mut Sink)) {
    let mut payload = Sink::default();
    fill(&mut payload);
    out.bytes(&tag);
    out.i32(i32::try_from(payload.buffer.len()).unwrap_or(i32::MAX));
    out.bytes(&payload.buffer);
}

fn metadata(s: &mut Sink, m: &ChartMetadata) {
    let text = |s: &mut Sink, tag: &[u8; 4], v: &str| {
        s.bytes(tag);
        s.field_text(v);
    };
    text(s, b"titl", &m.title);
    text(s, b"sort", &m.sort_key);
    text(s, b"arts", &m.artist);
    text(s, b"genr", &m.genre);
    text(s, b"dsgn", &m.designer);
    s.bytes(b"diff");
    s.field_int(m.difficulty.to_raw());
    text(s, b"plvl", &m.play_level);
    text(s, b"weat", &m.we_attribute);
    s.bytes(b"cnst");
    s.field_float(m.chart_constant);
    text(s, b"sgid", &m.song_id);
    text(s, b"wvfn", &m.bgm_file);
    for (tag, v) in [(b"wvof", m.bgm_offset), (b"wvp0", m.bgm_preview_start), (b"wvp1", m.bgm_preview_end)] {
        s.bytes(tag);
        s.field_float(v);
    }
    text(s, b"jack", &m.jacket);
    text(s, b"bgfn", &m.background);
    text(s, b"bgsc", &m.background_scene);
    s.bytes(b"bgsy");
    s.field_bool(m.background_sync);
    text(s, b"flcl", &m.field_color);
    s.bytes(b"flcx");
    s.field_int(m.field_color_index);
    text(s, b"flbg", &m.field_background);
    text(s, b"flsc", &m.field_scene);
    s.bytes(b"mtil");
    s.field_int(m.main_timeline);
    s.bytes(b"mbpm");
    s.field_float(m.main_bpm);
    for (tag, v) in [
        (b"ttrl", m.tutorial),
        (b"sofs", m.start_offset),
        (b"uclk", m.use_click),
        (b"xlng", m.ex_long),
        (b"bgmw", m.bgm_wait_end),
    ] {
        s.bytes(tag);
        s.field_bool(v);
    }
    text(s, b"atls", &m.author_list);
    text(s, b"atst", &m.author_sites);
    text(s, b"durl", &m.download_url);
    text(s, b"lcpy", &m.copyright);
    text(s, b"ltyp", &m.license);
    text(s, b"lurl", &m.license_url);
    s.bytes(b"xver");
    s.field_int(m.ex_version);
    s.bytes(b"xfld");
    s.field_bool(m.extended_field);
    text(s, b"cmmt", &m.comment);
    s.bytes(b"CTCK");
    s.field_int(m.cursor_tick);
    text(s, b"LXFN", &m.lxfn);
    s.bytes(&tags::HSCL);
    s.field_float(HEIGHT_SCALE_REFERENCE);
    // Terminating record: NUL tag and a field of type 0, attr 0, as after each event record.
    s.bytes(&tags::END);
    s.i32(0);
}

fn events(s: &mut Sink, events: &Events) {
    let end = |s: &mut Sink| s.i32(0);
    for bar in &events.breaking_markers {
        s.bytes(&tags::MBKM);
        s.field_int(*bar);
        end(s);
    }
    for b in &events.bookmarks {
        s.bytes(&tags::BMRK);
        s.wide_text(&b.id);
        s.field_int(b.tick.0);
        s.wide_text(&b.name);
        // Margrete writes the colour as unpadded upper-case hex.
        s.wide_text(&format!("{:X}", b.color));
        end(s);
    }
    for r in &events.reference_images {
        s.bytes(&tags::RIMG);
        s.field_int(r.tick.0);
        s.field_int(r.parameter);
        s.wide_text(&r.path);
        end(s);
    }
    for t in events.time_signatures.iter().filter(|t| t.bar >= 0) {
        s.bytes(&tags::BEAT);
        s.field_int(t.bar);
        s.field_int(t.numerator);
        s.field_int(t.denominator);
        end(s);
    }
    for b in &events.bpm_changes {
        s.bytes(&tags::BPM);
        s.field_int(b.tick.0);
        s.field_float(b.bpm);
        end(s);
    }
    for t in &events.scroll_speeds {
        s.bytes(&tags::TIL);
        s.field_int(t.timeline);
        s.field_int(t.tick.0);
        s.field_float(t.speed);
        end(s);
    }
    for n in &events.note_speeds {
        s.bytes(&tags::SMOD);
        s.field_int(n.tick.0);
        s.field_float(n.speed);
        end(s);
    }
}

fn note(s: &mut Sink, n: &Note) {
    s.bytes(&[
        n.kind.to_raw() as u8,
        n.long_attribute.to_raw() as u8,
        n.direction.to_raw() as u8,
        n.ex_attribute.to_raw() as u8,
        n.variation,
        0,
        n.width as u8,
        n.x as i8 as u8,
    ]);
    s.bytes(&(n.height as u16).to_le_bytes());
    s.bytes(&[0, 0]);
    s.i32(n.tick.0);
    s.i32(n.timeline);
    if n.kind == NoteKind::AirCrush && n.long_attribute == LongAttribute::Begin {
        s.i32(n.crush_interval);
    }
}
