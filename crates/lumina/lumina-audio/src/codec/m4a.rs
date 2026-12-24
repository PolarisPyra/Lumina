//! MP4 / M4A (ISO base media file format) audio: a demuxer plus native AAC-LC and ALAC decoders.
//!
//! The demuxer reads the first audio track's sample tables (`stts`, `stsc`, `stsz`/`stz2`, `stco`/`co64`),
//! the codec configuration (`esds` or the ALAC magic cookie) and the gapless information
//! (`edts`/`elst`, or the iTunes `iTunSMPB` comment when no edit list trims the priming).
//! Packets are decoded one at a time into a buffer sized when the file opens, so
//! [`PcmSource::read`] never allocates.
//!
//! The AAC-LC decoder implements ISO/IEC 14496-3 subpart 4 (GA): section data, scalefactors,
//! Huffman codebooks 1-11 with escapes, pulse data, TNS, M/S and intensity stereo, perceptual
//! noise substitution, long/start/short/stop windows with sine and KBD shapes, and an
//! FFT-based IMDCT. HE-AAC (SBR/PS) streams decode their AAC-LC core at the core sample rate.
//! The ALAC decoder implements Apple's adaptive Golomb-Rice entropy coder and adaptive FIR
//! predictor for 16/20/24/32-bit audio.

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    reason = "bitstream fields and sample arithmetic convert between integer widths and to float on purpose; every value is range-checked or bounded by the format"
)]

use super::{BitReader, CodecError, PcmSource};
use std::fmt;
use std::sync::OnceLock;

/// Fields of an ISO base media box header.
mod box_header {
    /// Four-character box type.
    pub const KIND: usize = 4;
    /// Size value of a box that extends to the end of the data.
    pub const SIZE_TO_END_OF_FILE: u32 = 0;
    /// Size value announcing a 64-bit size after the type.
    pub const SIZE_IS_LARGE: u32 = 1;
    /// 64-bit size, when the size field asks for it.
    pub const LARGE_SIZE: usize = 8;
    pub const LENGTH: usize = 8;
    pub const LENGTH_WITH_LARGE_SIZE: usize = 16;
}

/// Version and flags at the start of a full box, in bytes.
const FULL_BOX_HEADER_LENGTH: usize = 4;
/// Full box version whose times and durations are 64 bits wide.
const VERSION_WITH_64_BIT_TIMES: u8 = 1;
/// Byte offset of the timescale in a version 0 `mvhd` or `mdhd` box.
const TIMESCALE_OFFSET: usize = 12;
/// Byte offset of the timescale in a version 1 `mvhd` or `mdhd` box.
const VERSION_1_TIMESCALE_OFFSET: usize = 20;
/// The words of the `iTunSMPB` comment are hexadecimal.
const GAPLESS_TEXT_RADIX: u32 = 16;

/// Expandable descriptor length: seven bits per byte, most significant group first (ISO/IEC 14496-1).
mod descriptor_header {
    pub const LENGTH_BITS: u32 = 7;
    pub const LENGTH_MASK: u8 = 0x7f;
    /// Set when another length byte follows.
    pub const MORE_LENGTH_BYTES: u8 = 0x80;
    /// The tag plus at most four length bytes.
    pub const MAXIMUM_SIZE: usize = 5;
}

/// Descriptor class tags (ISO/IEC 14496-1).
mod descriptor_tag {
    pub const ELEMENTARY_STREAM: u8 = 3;
    pub const DECODER_CONFIGURATION: u8 = 4;
    pub const DECODER_SPECIFIC_INFORMATION: u8 = 5;
}

/// Elementary stream descriptor: byte offsets, flag bits and lengths of the optional fields.
mod elementary_stream {
    /// After the 16-bit stream identifier.
    pub const FLAGS: usize = 2;
    pub const FIXED_LENGTH: usize = 3;
    pub const DEPENDS_ON_STREAM: u8 = 0x80;
    pub const HAS_URL: u8 = 0x40;
    pub const HAS_CLOCK_REFERENCE: u8 = 0x20;
    pub const DEPENDS_ON_STREAM_LENGTH: usize = 2;
    pub const CLOCK_REFERENCE_LENGTH: usize = 2;
}

/// Object type indications of the decoder configuration descriptor.
mod object_type {
    pub const MPEG4_AUDIO: u8 = 0x40;
    pub const MPEG2_AAC_MAIN: u8 = 0x66;
    pub const MPEG2_AAC_SCALABLE_SAMPLE_RATE: u8 = 0x68;
    /// MPEG-2 Layer I to III.
    pub const MPEG2_LAYER_AUDIO: u8 = 0x69;
    /// MPEG-1 Layer I to III.
    pub const MPEG1_LAYER_AUDIO: u8 = 0x6b;
}

/// Fixed part of the decoder configuration descriptor, in bytes.
const DECODER_CONFIGURATION_LENGTH: usize = 13;
/// Version, flags and entry count of `stsd`, in bytes.
const SAMPLE_DESCRIPTION_HEADER_LENGTH: usize = 8;

/// Audio sample entry: byte offsets and lengths after its box header.
mod sample_entry {
    /// QuickTime sound description version.
    pub const VERSION: usize = 8;
    pub const LENGTH: usize = 28;
    pub const VERSION_1_EXTRA_LENGTH: usize = 16;
    pub const VERSION_2_EXTRA_LENGTH: usize = 36;
}

/// ALAC specific config (magic cookie), in bytes.
const ALAC_COOKIE_LENGTH: usize = 24;
/// The `alac` box body: full box header plus the config, in bytes.
const ALAC_BOX_LENGTH: usize = 28;

/// Byte offsets in `stsz` and `stz2`.
mod sample_size_table {
    /// `stsz` only: size of every sample, or 0 when the entries hold the sizes.
    pub const FIXED_SIZE: usize = 4;
    /// `stz2` only: width of one entry in bits.
    pub const FIELD_BITS: usize = 7;
    pub const COUNT: usize = 8;
    pub const ENTRIES: usize = 12;
}

/// Byte offsets and entry sizes in `stco` and `co64`.
mod chunk_offset_table {
    pub const COUNT: usize = 4;
    pub const ENTRIES: usize = 8;
    pub const ENTRY_SIZE: usize = 4;
    /// One `co64` entry.
    pub const WIDE_ENTRY_SIZE: usize = 8;
}

/// Byte offsets in `stsc`; the entry fields are those of the first entry.
mod sample_to_chunk_table {
    pub const COUNT: usize = 4;
    pub const FIRST_CHUNK: usize = 8;
    pub const SAMPLES_PER_CHUNK: usize = 12;
    pub const ENTRY_SIZE: usize = 12;
}

/// Byte offsets in `stts`; the entry fields are those of the first entry.
mod time_to_sample_table {
    pub const COUNT: usize = 4;
    pub const SAMPLE_COUNT: usize = 8;
    pub const SAMPLE_DURATION: usize = 12;
    pub const ENTRY_SIZE: usize = 8;
}

/// Byte offsets in `elst`; the media times are relative to their entry.
mod edit_list_table {
    pub const COUNT: usize = 4;
    pub const ENTRIES: usize = 8;
    pub const ENTRY_SIZE: usize = 12;
    pub const VERSION_1_ENTRY_SIZE: usize = 20;
    pub const MEDIA_TIME: usize = 4;
    pub const VERSION_1_MEDIA_TIME: usize = 8;
}

/// Byte offset of the handler type in `hdlr`.
const HANDLER_TYPE_OFFSET: usize = 8;

/// Value types of an `ilst` `data` box.
mod metadata_type {
    /// The item's key says how to read the value.
    pub const DEFINED_BY_ITEM: u32 = 0;
    pub const UTF8: u32 = 1;
    pub const UTF16: u32 = 2;
    pub const SIGNED_INTEGER: u32 = 21;
    pub const UNSIGNED_INTEGER: u32 = 22;
}

/// Layout of an `ilst` `data` box.
mod metadata_value {
    /// The value type is the low 24 bits of the first word.
    pub const TYPE_MASK: u32 = 0x00ff_ffff;
    /// Byte offset of the value.
    pub const VALUE: usize = 8;
}

/// Byte offsets in the `trkn` and `disk` values.
mod numbered_item {
    pub const NUMBER: usize = 2;
    pub const TOTAL: usize = 4;
}


// ---------------------------------------------------------------------------------------------
// Byte helpers and box iteration
// ---------------------------------------------------------------------------------------------

fn be_u16(d: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(
        d.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn be_u32(d: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        d.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn be_u64(d: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_be_bytes(
        d.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

/// Iterates the boxes in a byte range. A box that claims more bytes than remain is cut short.
#[derive(Debug, Clone)]
struct Atoms<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Iterator for Atoms<'a> {
    type Item = ([u8; 4], &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let rest = self.data.get(self.position..)?;
        let size32 = be_u32(rest, 0)?;
        let kind: [u8; 4] = rest.get(box_header::KIND..box_header::KIND + 4)?.try_into().ok()?;
        let (size, header) = match size32 {
            box_header::SIZE_TO_END_OF_FILE => (rest.len(), box_header::LENGTH),
            box_header::SIZE_IS_LARGE => (usize::try_from(be_u64(rest, box_header::LARGE_SIZE)?).ok()?, box_header::LENGTH_WITH_LARGE_SIZE),
            n => (n as usize, box_header::LENGTH),
        };
        if size < header {
            self.position = self.data.len();
            return None;
        }
        let size = size.min(rest.len());
        let body = rest.get(header..size)?;
        self.position += size;
        Some((kind, body))
    }
}

fn atoms(data: &[u8]) -> Atoms<'_> {
    Atoms { data, position: 0 }
}

fn find(data: &[u8], kind: [u8; 4]) -> Option<&[u8]> {
    atoms(data).find(|(k, _)| *k == kind).map(|(_, b)| b)
}

fn find_path<'a>(data: &'a [u8], path: &[&[u8; 4]]) -> Option<&'a [u8]> {
    let mut current = data;
    for kind in path {
        current = find(current, **kind)?;
        if *kind == b"meta" {
            current = metadata_children(current);
        }
    }
    Some(current)
}

/// The children of a `meta` box: ISO files make it a full box, older Apple files do not.
fn metadata_children(body: &[u8]) -> &[u8] {
    if body.get(box_header::KIND..box_header::KIND + 4) == Some(b"hdlr") {
        body
    } else {
        body.get(FULL_BOX_HEADER_LENGTH..).unwrap_or(&[])
    }
}

/// Reads the timescale of a `mvhd` or `mdhd` box.
fn header_timescale(body: &[u8]) -> Option<u32> {
    match body.first()? {
        1 => be_u32(body, VERSION_1_TIMESCALE_OFFSET),
        _ => be_u32(body, TIMESCALE_OFFSET),
    }
}

/// `x * number / denominator`, rounded to nearest.
fn rescale(x: u64, number: u64, denominator: u64) -> u64 {
    if number == denominator || denominator == 0 {
        return x;
    }
    let v = (u128::from(x) * u128::from(number) + u128::from(denominator) / 2) / u128::from(denominator);
    u64::try_from(v).unwrap_or(u64::MAX)
}

// ---------------------------------------------------------------------------------------------
// Container
// ---------------------------------------------------------------------------------------------

/// One coded packet (an MP4 "sample").
#[derive(Debug, Clone, Copy)]
struct Packet {
    /// Byte offset in the file, or `usize::MAX` when it does not fit.
    offset: usize,
    size: usize,
    /// Decode position of its first output frame, in output frames.
    start: u64,
}

/// The codec configuration from the sample description.
#[derive(Debug)]
enum CodecConfiguration {
    /// AAC `AudioSpecificConfig`.
    Aac(Vec<u8>),
    /// The 24-byte ALAC specific config (magic cookie).
    Alac(Vec<u8>),
}

/// What the container says about the first audio track.
#[derive(Debug)]
struct Track {
    configuration: CodecConfiguration,
    timescale: u32,
    /// (start, `stts` duration) per packet, in media timescale units.
    packets: Vec<(usize, usize, u64)>,
    /// Sum of all `stts` durations.
    media_total: u64,
    /// First non-empty edit: media time and duration (media units, `None` = to the end).
    edit: Option<(u64, Option<u64>)>,
}

/// iTunes gapless information: priming, padding and original length in frames.
#[derive(Debug, Clone, Copy)]
struct Smpb {
    priming: u64,
    padding: u64,
    length: u64,
}

fn parse_smpb(text: &str) -> Option<Smpb> {
    let mut words = text.split_whitespace().map(|w| u64::from_str_radix(w, GAPLESS_TEXT_RADIX));
    let _reserved = words.next()?.ok()?;
    let priming = words.next()?.ok()?;
    let padding = words.next()?.ok()?;
    let length = words.next()?.ok()?;
    Some(Smpb {
        priming,
        padding,
        length,
    })
}

fn parse_esds(body: &[u8]) -> Result<Vec<u8>, CodecError> {
    const BAD: CodecError = CodecError::Invalid("malformed esds box");
    // Expandable-size descriptor header: tag, then up to four 7-bit length bytes.
    fn descriptor(d: &[u8], at: usize) -> Option<(u8, usize, usize)> {
        let tag = *d.get(at)?;
        let mut length = 0usize;
        let mut i = 1;
        loop {
            let b = *d.get(at + i)?;
            length = (length << descriptor_header::LENGTH_BITS) | usize::from(b & descriptor_header::LENGTH_MASK);
            i += 1;
            if b & descriptor_header::MORE_LENGTH_BYTES == 0 || i == descriptor_header::MAXIMUM_SIZE {
                break;
            }
        }
        Some((tag, length, i))
    }
    let d = body.get(FULL_BOX_HEADER_LENGTH..).ok_or(BAD)?;
    let (tag, _, header) = descriptor(d, 0).ok_or(BAD)?;
    if tag != descriptor_tag::ELEMENTARY_STREAM {
        return Err(BAD);
    }
    let mut p = header;
    let flags = *d.get(p + elementary_stream::FLAGS).ok_or(BAD)?;
    p += elementary_stream::FIXED_LENGTH;
    if flags & elementary_stream::DEPENDS_ON_STREAM != 0 {
        p += elementary_stream::DEPENDS_ON_STREAM_LENGTH;
    }
    if flags & elementary_stream::HAS_URL != 0 {
        p += 1 + usize::from(*d.get(p).ok_or(BAD)?);
    }
    if flags & elementary_stream::HAS_CLOCK_REFERENCE != 0 {
        p += elementary_stream::CLOCK_REFERENCE_LENGTH;
    }
    let (tag, _, header) = descriptor(d, p).ok_or(BAD)?;
    if tag != descriptor_tag::DECODER_CONFIGURATION {
        return Err(BAD);
    }
    let object_type_indication = *d.get(p + header).ok_or(BAD)?;
    match object_type_indication {
        object_type::MPEG4_AUDIO | object_type::MPEG2_AAC_MAIN..=object_type::MPEG2_AAC_SCALABLE_SAMPLE_RATE => {}
        object_type::MPEG2_LAYER_AUDIO | object_type::MPEG1_LAYER_AUDIO => return Err(CodecError::Unsupported("MP3 audio in an MP4 container")),
        _ => return Err(CodecError::Unsupported("MP4 audio object type")),
    }
    p += header + DECODER_CONFIGURATION_LENGTH;
    let (tag, length, header) = descriptor(d, p).ok_or(BAD)?;
    if tag != descriptor_tag::DECODER_SPECIFIC_INFORMATION {
        return Err(BAD);
    }
    let audio_specific_config = d.get(p + header..p + header + length).ok_or(BAD)?;
    Ok(audio_specific_config.to_vec())
}

fn parse_sample_entry(stsd: &[u8]) -> Result<CodecConfiguration, CodecError> {
    let entries = stsd.get(SAMPLE_DESCRIPTION_HEADER_LENGTH..).ok_or(CodecError::Invalid("short stsd box"))?;
    let (kind, entry) = atoms(entries)
        .next()
        .ok_or(CodecError::Invalid("empty stsd box"))?;
    let version = be_u16(entry, sample_entry::VERSION).ok_or(CodecError::Invalid("short sample entry"))?;
    let skip = match version {
        1 => sample_entry::LENGTH + sample_entry::VERSION_1_EXTRA_LENGTH,
        2 => sample_entry::LENGTH + sample_entry::VERSION_2_EXTRA_LENGTH,
        _ => sample_entry::LENGTH,
    };
    let children = entry.get(skip..).unwrap_or(&[]);
    match &kind {
        b"mp4a" => {
            let esds = find(children, *b"esds")
                .or_else(|| find(children, *b"wave").and_then(|w| find(w, *b"esds")))
                .ok_or(CodecError::Invalid("mp4a entry without esds"))?;
            Ok(CodecConfiguration::Aac(parse_esds(esds)?))
        }
        b"alac" => {
            let cookie = find(children, *b"alac")
                .or_else(|| find(children, *b"wave").and_then(|w| find(w, *b"alac")))
                .ok_or(CodecError::Invalid("alac entry without config"))?;
            let cookie = if cookie.len() >= ALAC_BOX_LENGTH {
                &cookie[FULL_BOX_HEADER_LENGTH..ALAC_BOX_LENGTH]
            } else {
                cookie
            };
            if cookie.len() < ALAC_COOKIE_LENGTH {
                return Err(CodecError::Invalid("short ALAC config"));
            }
            Ok(CodecConfiguration::Alac(cookie[..ALAC_COOKIE_LENGTH].to_vec()))
        }
        b"enca" => Err(CodecError::Unsupported("encrypted MP4 audio")),
        _ => Err(CodecError::Unsupported("MP4 audio codec")),
    }
}

/// One packet's file offset, size and media start time.
type PacketSpan = (usize, usize, u64);

/// Builds the packet list from the sample tables; also returns the total media duration.
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the stbl tables in file order"
)]
fn parse_sample_table(stbl: &[u8], file_length: usize) -> Result<(Vec<PacketSpan>, u64), CodecError> {
    const BAD: CodecError = CodecError::Invalid("malformed sample table");
    // Sample sizes.
    let (fixed, count, sizes, field_bits): (u32, usize, &[u8], u32) =
        if let Some(stsz) = find(stbl, *b"stsz") {
            let fixed = be_u32(stsz, sample_size_table::FIXED_SIZE).ok_or(BAD)?;
            let count = be_u32(stsz, sample_size_table::COUNT).ok_or(BAD)? as usize;
            (fixed, count, stsz.get(sample_size_table::ENTRIES..).unwrap_or(&[]), 32)
        } else if let Some(stz2) = find(stbl, *b"stz2") {
            let bits = u32::from(*stz2.get(sample_size_table::FIELD_BITS).ok_or(BAD)?);
            if !matches!(bits, 4 | 8 | 16) {
                return Err(BAD);
            }
            let count = be_u32(stz2, sample_size_table::COUNT).ok_or(BAD)? as usize;
            (0, count, stz2.get(sample_size_table::ENTRIES..).unwrap_or(&[]), bits)
        } else {
            return Err(CodecError::Invalid("no stsz box"));
        };
    if count > file_length {
        return Err(BAD);
    }
    let size_of = |i: usize| -> usize {
        if fixed != 0 {
            return fixed as usize;
        }
        match field_bits {
            32 => be_u32(sizes, i * 4).map_or(0, |v| v as usize),
            16 => be_u16(sizes, i * 2).map_or(0, usize::from),
            8 => sizes.get(i).map_or(0, |&v| usize::from(v)),
            _ => sizes.get(i / 2).map_or(0, |&v| {
                usize::from(if i.is_multiple_of(2) { v >> 4 } else { v & 15 })
            }),
        }
    };
    // Chunk offsets.
    let (offsets, wide) = if let Some(stco) = find(stbl, *b"stco") {
        (stco, false)
    } else if let Some(co64) = find(stbl, *b"co64") {
        (co64, true)
    } else {
        return Err(CodecError::Invalid("no stco box"));
    };
    let chunks = be_u32(offsets, chunk_offset_table::COUNT).ok_or(BAD)? as usize;
    let chunk_offset = |c: usize| -> Option<u64> {
        if wide {
            be_u64(offsets, chunk_offset_table::ENTRIES + c * chunk_offset_table::WIDE_ENTRY_SIZE)
        } else {
            be_u32(offsets, chunk_offset_table::ENTRIES + c * chunk_offset_table::ENTRY_SIZE).map(u64::from)
        }
    };
    // Sample-to-chunk runs.
    let stsc = find(stbl, *b"stsc").ok_or(CodecError::Invalid("no stsc box"))?;
    let runs = be_u32(stsc, sample_to_chunk_table::COUNT).ok_or(BAD)? as usize;
    let run = |r: usize| -> Option<(usize, usize)> {
        Some((
            be_u32(stsc, sample_to_chunk_table::FIRST_CHUNK + r * sample_to_chunk_table::ENTRY_SIZE)? as usize,
            be_u32(stsc, sample_to_chunk_table::SAMPLES_PER_CHUNK + r * sample_to_chunk_table::ENTRY_SIZE)? as usize,
        ))
    };
    // Time-to-sample.
    let stts = find(stbl, *b"stts").ok_or(CodecError::Invalid("no stts box"))?;
    let stts_entries = be_u32(stts, time_to_sample_table::COUNT).ok_or(BAD)? as usize;

    let mut packets = Vec::with_capacity(count);
    let mut run_index = 0usize;
    let mut sample = 0usize;
    for c in 0..chunks {
        if sample >= count {
            break;
        }
        let Some(mut chunk_position) = chunk_offset(c) else {
            break;
        };
        while run_index + 1 < runs && run(run_index + 1).is_some_and(|(first, _)| first <= c + 1) {
            run_index += 1;
        }
        let per_chunk = run(run_index).map_or(0, |(_, n)| n);
        for _ in 0..per_chunk {
            if sample >= count {
                break;
            }
            let size = size_of(sample);
            let offset = usize::try_from(chunk_position).unwrap_or(usize::MAX);
            packets.push((offset, size, 0u64));
            chunk_position = chunk_position.saturating_add(size as u64);
            sample += 1;
        }
    }
    // Assign media start times.
    let mut t = 0u64;
    let mut i = 0usize;
    let mut last_delta = 0u64;
    for e in 0..stts_entries {
        let (Some(n), Some(delta)) = (be_u32(stts, time_to_sample_table::SAMPLE_COUNT + e * time_to_sample_table::ENTRY_SIZE), be_u32(stts, time_to_sample_table::SAMPLE_DURATION + e * time_to_sample_table::ENTRY_SIZE)) else {
            break;
        };
        last_delta = u64::from(delta);
        for _ in 0..n {
            if i >= packets.len() {
                break;
            }
            packets[i].2 = t;
            t = t.saturating_add(last_delta);
            i += 1;
        }
    }
    while i < packets.len() {
        packets[i].2 = t;
        t = t.saturating_add(last_delta);
        i += 1;
    }
    Ok((packets, t))
}

fn parse_track(trak: &[u8], movie_timescale: u32, file_length: usize) -> Result<Track, CodecError> {
    let mdia = find(trak, *b"mdia").ok_or(CodecError::Invalid("trak without mdia"))?;
    let timescale = find(mdia, *b"mdhd")
        .and_then(header_timescale)
        .filter(|&t| t > 0)
        .ok_or(CodecError::Invalid("missing media timescale"))?;
    let stbl = find_path(mdia, &[b"minf", b"stbl"]).ok_or(CodecError::Invalid("no stbl box"))?;
    let stsd = find(stbl, *b"stsd").ok_or(CodecError::Invalid("no stsd box"))?;
    let configuration = parse_sample_entry(stsd)?;
    let (packets, media_total) = parse_sample_table(stbl, file_length)?;
    let edit = find_path(trak, &[b"edts", b"elst"]).and_then(|edit_list| {
        let version = *edit_list.first()?;
        let n = be_u32(edit_list, edit_list_table::COUNT)? as usize;
        let stride = if version == VERSION_WITH_64_BIT_TIMES { edit_list_table::VERSION_1_ENTRY_SIZE } else { edit_list_table::ENTRY_SIZE };
        (0..n.min(edit_list.len() / stride)).find_map(|e| {
            let at = edit_list_table::ENTRIES + e * stride;
            let (duration, media_time) = if version == VERSION_WITH_64_BIT_TIMES {
                (be_u64(edit_list, at)?, be_u64(edit_list, at + edit_list_table::VERSION_1_MEDIA_TIME)? as i64)
            } else {
                (
                    u64::from(be_u32(edit_list, at)?),
                    i64::from(be_u32(edit_list, at + edit_list_table::MEDIA_TIME)? as i32),
                )
            };
            if media_time < 0 {
                return None;
            }
            let duration = (duration > 0).then(|| {
                rescale(
                    duration,
                    u64::from(timescale),
                    u64::from(movie_timescale.max(1)),
                )
            });
            Some((media_time as u64, duration))
        })
    });
    Ok(Track {
        configuration,
        timescale,
        packets,
        media_total,
        edit,
    })
}

/// Finds and parses the first audio track, plus any iTunes gapless comment.
fn parse_movie(data: &[u8]) -> Result<(Track, Option<Smpb>), CodecError> {
    let moov = find(data, *b"moov").ok_or(CodecError::Invalid("no moov box"))?;
    let movie_timescale = find(moov, *b"mvhd").and_then(header_timescale).unwrap_or(0);
    let smpb = ilst_items(data)
        .into_iter()
        .find(|(k, _)| k == "iTunSMPB")
        .and_then(|(_, v)| parse_smpb(&v));
    let mut last_error = CodecError::Unsupported("no audio track");
    for (kind, trak) in atoms(moov) {
        if &kind != b"trak" {
            continue;
        }
        let handler = find_path(trak, &[b"mdia", b"hdlr"]).and_then(|h| h.get(HANDLER_TYPE_OFFSET..HANDLER_TYPE_OFFSET + 4));
        if handler != Some(b"soun") {
            continue;
        }
        match parse_track(trak, movie_timescale, data.len()) {
            Ok(t) => return Ok((t, smpb)),
            Err(e) => last_error = e,
        }
    }
    Err(last_error)
}

// ---------------------------------------------------------------------------------------------
// Public entry points
// ---------------------------------------------------------------------------------------------

/// Cheap check for an ISO base media (MP4/M4A/MOV) file: looks at the first box type.
#[must_use]
pub fn probe(data: &[u8]) -> bool {
    matches!(
        data.get(box_header::KIND..box_header::KIND + 4),
        Some(b"ftyp" | b"moov" | b"mdat" | b"free" | b"skip" | b"wide" | b"pnot")
    )
}

/// Opens an MP4/M4A file holding AAC-LC (or the core of HE-AAC) or ALAC audio.
///
/// # Errors
/// [`CodecError::Invalid`] when the container is malformed, [`CodecError::Unsupported`] when the file
/// has no audio track or uses a codec or feature this decoder does not implement.
pub fn open(data: Vec<u8>) -> Result<Box<dyn PcmSource>, CodecError> {
    if !probe(&data) {
        return Err(CodecError::Invalid("not an MP4 file"));
    }
    let (track, smpb) = parse_movie(&data)?;
    let codec = match &track.configuration {
        CodecConfiguration::Aac(audio_specific_config) => Codec::Aac(Box::new(AacDecoder::new(audio_specific_config)?)),
        CodecConfiguration::Alac(cookie) => Codec::Alac(Box::new(AlacDecoder::new(cookie)?)),
    };
    let rate = codec.sample_rate();
    let channels = codec.channels();
    let ts = u64::from(track.timescale);
    let out_rate = u64::from(rate);
    let packets: Vec<Packet> = track
        .packets
        .iter()
        .map(|&(offset, size, start)| Packet {
            offset,
            size,
            start: rescale(start, out_rate, ts),
        })
        .collect();
    let decoded_total = rescale(track.media_total, out_rate, ts);
    // Gapless trimming: an edit list that skips priming wins, then iTunSMPB, then any edit list.
    let (skip, length) = match (track.edit, smpb) {
        (Some((start, duration)), _) if start > 0 => (
            rescale(start, out_rate, ts),
            duration.map(|d| rescale(d, out_rate, ts)),
        ),
        (_, Some(s)) if s.priming > 0 || s.length > 0 => {
            let length = if s.length > 0 {
                s.length
            } else {
                decoded_total.saturating_sub(s.priming + s.padding)
            };
            (s.priming, Some(length))
        }
        (Some((start, duration)), _) => (
            rescale(start, out_rate, ts),
            duration.map(|d| rescale(d, out_rate, ts)),
        ),
        (None, _) => (0, None),
    };
    let available = decoded_total.saturating_sub(skip);
    let total = length.map_or(available, |l| l.min(available));
    let max_frames = codec.max_frames();
    Ok(Box::new(M4aSource {
        data,
        packets,
        codec,
        channels,
        rate,
        skip,
        total,
        position: 0,
        next_packet: 0,
        buffer: vec![0.0; max_frames * channels],
        buffer_start: 0,
        buffer_frames: 0,
        buffer_read: 0,
    }))
}

/// Reads iTunes-style metadata (`moov/udta/meta/ilst`).
///
/// Keys are the item's four-character code (`©nam`, `©ART`, `aART`, `tmpo`, ...) or, for
/// freeform `----` items, their `name` (such as `iTunSMPB` or `LICENSE`). Text values are
/// returned as UTF-8; numeric items (`tmpo`, integer data) as decimal strings, `gnre` as the
/// genre name, `trkn`/`disk` as `n` or `n/total`. Binary items such as cover art are skipped.
#[must_use]
pub fn tags(data: &[u8]) -> Vec<(String, String)> {
    ilst_items(data)
}

fn fourcc_key(kind: [u8; 4]) -> String {
    kind.iter().map(|&b| char::from(b)).collect()
}

fn utf16be(d: &[u8]) -> String {
    let units: Vec<u16> = d
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_be_bytes(c))
        .collect();
    String::from_utf16_lossy(&units)
}

fn be_int(d: &[u8], signed: bool) -> Option<String> {
    if d.is_empty() || d.len() > 8 {
        return None;
    }
    let mut v = 0u64;
    for &b in d {
        v = (v << 8) | u64::from(b);
    }
    if signed {
        let shift = 64 - 8 * d.len() as u32;
        Some((((v << shift) as i64) >> shift).to_string())
    } else {
        Some(v.to_string())
    }
}

/// Converts one ilst `data` payload to text, or `None` for binary data.
fn tag_value(key: &str, kind: u32, value: &[u8]) -> Option<String> {
    match kind {
        metadata_type::UTF8 => Some(String::from_utf8_lossy(value).into_owned()),
        metadata_type::UTF16 => Some(utf16be(value)),
        metadata_type::SIGNED_INTEGER => be_int(value, true),
        metadata_type::UNSIGNED_INTEGER => be_int(value, false),
        metadata_type::DEFINED_BY_ITEM => match key {
            "tmpo" => be_int(value, false),
            "gnre" => {
                let id = be_u16(value, 0)?;
                Some(
                    ID3_GENRES
                        .get(usize::from(id).checked_sub(1)?)
                        .map_or_else(|| id.to_string(), |g| (*g).to_owned()),
                )
            }
            "trkn" | "disk" => {
                let n = be_u16(value, numbered_item::NUMBER)?;
                let total = be_u16(value, numbered_item::TOTAL).unwrap_or(0);
                Some(if total > 0 {
                    format!("{n}/{total}")
                } else {
                    n.to_string()
                })
            }
            _ => None,
        },
        _ => None,
    }
}

fn ilst_items(data: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(moov) = find(data, *b"moov") else {
        return out;
    };
    let Some(ilst) = find_path(moov, &[b"udta", b"meta", b"ilst"])
        .or_else(|| find_path(moov, &[b"meta", b"ilst"]))
    else {
        return out;
    };
    for (kind, item) in atoms(ilst) {
        let mut key = if &kind == b"----" {
            None
        } else {
            Some(fourcc_key(kind))
        };
        for (child, body) in atoms(item) {
            match &child {
                b"name" => {
                    key = body
                        .get(FULL_BOX_HEADER_LENGTH..)
                        .map(|n| String::from_utf8_lossy(n).into_owned());
                }
                b"data" => {
                    let (Some(k), Some(kind_word), Some(value)) =
                        (key.as_deref(), be_u32(body, 0), body.get(metadata_value::VALUE..))
                    else {
                        continue;
                    };
                    if let Some(v) = tag_value(k, kind_word & metadata_value::TYPE_MASK, value) {
                        out.push((k.to_owned(), v));
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// `ID3v1` genre names, indexed by the iTunes `gnre` value minus one.
const ID3_GENRES: [&str; 80] = [
    "Blues",
    "Classic Rock",
    "Country",
    "Dance",
    "Disco",
    "Funk",
    "Grunge",
    "Hip-Hop",
    "Jazz",
    "Metal",
    "New Age",
    "Oldies",
    "Other",
    "Pop",
    "R&B",
    "Rap",
    "Reggae",
    "Rock",
    "Techno",
    "Industrial",
    "Alternative",
    "Ska",
    "Death Metal",
    "Pranks",
    "Soundtrack",
    "Euro-Techno",
    "Ambient",
    "Trip-Hop",
    "Vocal",
    "Jazz+Funk",
    "Fusion",
    "Trance",
    "Classical",
    "Instrumental",
    "Acid",
    "House",
    "Game",
    "Sound Clip",
    "Gospel",
    "Noise",
    "AlternRock",
    "Bass",
    "Soul",
    "Punk",
    "Space",
    "Meditative",
    "Instrumental Pop",
    "Instrumental Rock",
    "Ethnic",
    "Gothic",
    "Darkwave",
    "Techno-Industrial",
    "Electronic",
    "Pop-Folk",
    "Eurodance",
    "Dream",
    "Southern Rock",
    "Comedy",
    "Cult",
    "Gangsta",
    "Top 40",
    "Christian Rap",
    "Pop/Funk",
    "Jungle",
    "Native American",
    "Cabaret",
    "New Wave",
    "Psychadelic",
    "Rave",
    "Showtunes",
    "Trailer",
    "Lo-Fi",
    "Tribal",
    "Acid Punk",
    "Acid Jazz",
    "Polka",
    "Retro",
    "Musical",
    "Rock & Roll",
    "Hard Rock",
];

// ---------------------------------------------------------------------------------------------
// The PCM source
// ---------------------------------------------------------------------------------------------

/// The codec behind a track.
enum Codec {
    Aac(Box<AacDecoder>),
    Alac(Box<AlacDecoder>),
}

impl fmt::Debug for Codec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Aac(d) => d.fmt(f),
            Self::Alac(d) => d.fmt(f),
        }
    }
}

impl Codec {
    fn sample_rate(&self) -> u32 {
        match self {
            Self::Aac(d) => d.rate,
            Self::Alac(d) => d.rate,
        }
    }

    fn channels(&self) -> usize {
        match self {
            Self::Aac(d) => d.channels,
            Self::Alac(d) => d.channels,
        }
    }

    /// The most frames one packet can produce.
    fn max_frames(&self) -> usize {
        match self {
            Self::Aac(_) => AAC_FRAME,
            Self::Alac(d) => d.frame_length,
        }
    }

    /// Packets to decode and discard before a seek target so that overlap state is primed.
    fn preroll(&self) -> usize {
        match self {
            Self::Aac(_) => 1,
            Self::Alac(_) => 0,
        }
    }

    fn reset(&mut self) {
        match self {
            Self::Aac(d) => d.reset(),
            Self::Alac(_) => {}
        }
    }

    fn decode(
        &mut self,
        packet: &[u8],
        index: usize,
        out: &mut [f32],
    ) -> Result<usize, CodecError> {
        match self {
            Self::Aac(d) => d.decode(packet, index, out),
            Self::Alac(d) => d.decode(packet, out),
        }
    }
}

/// A decoded MP4 audio track.
struct M4aSource {
    data: Vec<u8>,
    packets: Vec<Packet>,
    codec: Codec,
    channels: usize,
    rate: u32,
    /// Decode position (frames) of the first output frame: the encoder delay.
    skip: u64,
    /// Output frames after trimming.
    total: u64,
    /// Next output frame.
    position: u64,
    next_packet: usize,
    /// Interleaved output of the last decoded packet.
    buffer: Vec<f32>,
    /// Decode position of `buf`'s first frame.
    buffer_start: u64,
    buffer_frames: usize,
    buffer_read: usize,
}

impl fmt::Debug for M4aSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("M4aSource")
            .field("codec", &self.codec)
            .field("channels", &self.channels)
            .field("rate", &self.rate)
            .field("packets", &self.packets.len())
            .field("skip", &self.skip)
            .field("total", &self.total)
            .field("pos", &self.position)
            .finish_non_exhaustive()
    }
}

impl M4aSource {
    /// Decodes packet `index` into `buf`; a corrupt packet becomes silence of its nominal length.
    fn decode_packet(&mut self, index: usize) {
        let Some(&packet) = self.packets.get(index) else {
            return;
        };
        let nominal = self
            .packets
            .get(index + 1)
            .map_or(self.codec.max_frames() as u64, |next| {
                next.start.saturating_sub(packet.start)
            });
        let nominal = (nominal as usize).min(self.codec.max_frames());
        let bytes = packet
            .offset
            .checked_add(packet.size)
            .and_then(|end| self.data.get(packet.offset..end));
        let result = match bytes {
            Some(bytes) => self.codec.decode(bytes, index, &mut self.buffer),
            None => Err(CodecError::Invalid("packet outside the file")),
        };
        let frames = if let Ok(n) = result {
            n
        } else {
            self.codec.reset();
            self.buffer[..nominal * self.channels].fill(0.0);
            nominal
        };
        self.buffer_start = packet.start;
        self.buffer_frames = frames;
        self.buffer_read = 0;
    }
}

impl PcmSource for M4aSource {
    fn channels(&self) -> usize {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn frames(&self) -> Option<u64> {
        Some(self.total)
    }

    fn seek(&mut self, frame: u64) -> Result<(), CodecError> {
        self.buffer_frames = 0;
        self.buffer_read = 0;
        if frame >= self.total {
            self.position = self.total;
            self.next_packet = self.packets.len();
            return Ok(());
        }
        let target = self.skip + frame;
        let k = self
            .packets
            .partition_point(|p| p.start <= target)
            .saturating_sub(1);
        self.codec.reset();
        for j in k.saturating_sub(self.codec.preroll())..k {
            self.decode_packet(j);
        }
        self.buffer_frames = 0;
        self.next_packet = k;
        self.position = frame;
        Ok(())
    }

    fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.channels;
        let capacity = out.len() / ch;
        let mut done = 0usize;
        while done < capacity && self.position < self.total {
            if self.buffer_read < self.buffer_frames {
                let want = self.skip + self.position;
                let have = self.buffer_start + self.buffer_read as u64;
                let left = self.buffer_frames - self.buffer_read;
                if have < want {
                    self.buffer_read += (want - have).min(left as u64) as usize;
                    continue;
                }
                let room = (capacity - done) as u64;
                let remaining = self.total - self.position;
                if have > want {
                    // A gap in the timeline: fill it with silence.
                    let n = (have - want).min(room).min(remaining) as usize;
                    out[done * ch..(done + n) * ch].fill(0.0);
                    done += n;
                    self.position += n as u64;
                    continue;
                }
                let n = (left as u64).min(room).min(remaining) as usize;
                let source = &self.buffer[self.buffer_read * ch..(self.buffer_read + n) * ch];
                out[done * ch..(done + n) * ch].copy_from_slice(source);
                self.buffer_read += n;
                done += n;
                self.position += n as u64;
            } else if self.next_packet < self.packets.len() {
                let index = self.next_packet;
                self.next_packet += 1;
                self.decode_packet(index);
            } else {
                break;
            }
        }
        done * ch
    }
}

// ---------------------------------------------------------------------------------------------
// AAC-LC
// ---------------------------------------------------------------------------------------------

/// Output frames per AAC packet.
const AAC_FRAME: usize = 1024;
/// Room for scalefactor bands per window group (the largest table has 51).
const MAX_SCALEFACTOR_BAND: usize = 64;

const LONG_START: u8 = 1;
const EIGHT_SHORT: u8 = 2;
const LONG_STOP: u8 = 3;

const ZERO_CODEBOOK: u8 = 0;
const NOISE_CODEBOOK: u8 = 13;
const INTENSITY_CODEBOOK2: u8 = 14;
const INTENSITY_CODEBOOK: u8 = 15;

const RESERVED_CODEBOOK: u8 = 12;
/// Codebook with escape sequences for large magnitudes, and the last one that codes spectra.
const ESCAPE_CODEBOOK: u8 = 11;
/// Codebooks up to this one code groups of four values with their signs.
const LAST_SIGNED_QUAD_CODEBOOK: u8 = 2;
/// Codebooks up to this one code four values per symbol, the later ones two.
const LAST_QUAD_CODEBOOK: u8 = 4;
/// Pair codebooks up to this one include the signs.
const LAST_SIGNED_PAIR_CODEBOOK: u8 = 6;

/// Spectral values per symbol of the quad codebooks.
const QUAD_VALUES: usize = 4;
/// Subtracted from both values of a signed pair.
const SIGNED_PAIR_OFFSET: i32 = 4;
/// Magnitude announcing an escape sequence in the escape codebook.
const ESCAPE_MAGNITUDE: i32 = 16;
/// Bits of an escape value on top of its unary prefix.
const ESCAPE_BASE_BITS: u32 = 4;
/// Longest unary prefix of an escape sequence.
const MAXIMUM_ESCAPE_PREFIX: u32 = 8;

/// Values one element of a pair can take; splits a symbol index into its two elements.
mod pair_modulus {
    pub const CODEBOOKS_5_AND_6: i32 = 9;
    pub const CODEBOOKS_7_AND_8: i32 = 8;
    pub const CODEBOOKS_9_AND_10: i32 = 13;
    pub const CODEBOOK_11: i32 = 17;
}

/// Samples of a long window.
const LONG_WINDOW: usize = 2048;
/// Samples of a short window.
const SHORT_WINDOW: usize = 256;
/// Spectral coefficients of a long window; also half the length of the window.
const LONG_COEFFICIENTS: usize = 1024;
/// Short windows per frame, and with it the most window groups.
const SHORT_WINDOWS: usize = 8;
/// Spectral coefficients of a short window; also half the length of the window.
const SHORT_COEFFICIENTS: usize = 128;
/// Complex points of the FFT inside the long IMDCT.
const LONG_FOURIER_POINTS: usize = 512;
/// Where the short window slope begins within half a long window; before it the window is flat.
const TRANSITION_START: usize = 448;
/// Where the short window slope ends within half a long window.
const TRANSITION_END: usize = 576;
/// Shape parameter of the long Kaiser-Bessel derived window.
const LONG_WINDOW_KAISER_ALPHA: f64 = 4.0;
/// Shape parameter of the short Kaiser-Bessel derived window.
const SHORT_WINDOW_KAISER_ALPHA: f64 = 6.0;
/// Half the long window length: the `2/N` factor of the long IMDCT.
const LONG_TRANSFORM_DIVISOR: f64 = 1024.0;
/// Half the short window length: the `2/N` factor of the short IMDCT.
const SHORT_TRANSFORM_DIVISOR: f64 = 128.0;
const SIXTEEN_BIT_FULL_SCALE: f64 = 32768.0;

/// Where the Bessel series stops when it has not converged before.
const BESSEL_MAXIMUM_TERMS: i32 = 60;
/// The Bessel series ends once a term is below this share of the sum.
const BESSEL_RELATIVE_PRECISION: f64 = 1e-17;
/// Magnitudes the longest escape sequence can code.
const CODED_MAGNITUDES: i32 = 8192;
/// Room for the amplitudes pulse data adds to a coded magnitude.
const PULSE_HEADROOM: i32 = 64;

/// Most bits resolved by the first level of a Huffman lookup table.
const MAXIMUM_ROOT_BITS: u32 = 10;

/// Packing of the codebook tables: `length << 24 | codeword`.
mod packed_code {
    pub const LENGTH_SHIFT: u32 = 24;
    pub const CODE_MASK: u32 = 0x00ff_ffff;
}

/// Packing of the `Huffman` lookup entries, see there.
mod huffman_entry {
    pub const LEAF_LENGTH_SHIFT: u32 = 16;
    pub const LEAF_SYMBOL_MASK: u32 = 0xffff;
    pub const LINK_BITS_SHIFT: u32 = 24;
    pub const LINK_BITS_MASK: u32 = 0x7f;
    pub const LINK_OFFSET_MASK: u32 = 0x00ff_ffff;
}

/// Field widths of `ics_info` in bits.
mod stream_info_width {
    pub const SEQUENCE_BITS: u32 = 2;
    pub const SHAPE_BITS: u32 = 1;
    /// Scalefactor band count of short windows.
    pub const SHORT_BAND_COUNT_BITS: u32 = 4;
    /// Scalefactor band count of long windows.
    pub const LONG_BAND_COUNT_BITS: u32 = 6;
    /// One bit per short window after the first: set when it joins the group before it.
    pub const GROUPING_BITS: u32 = 7;
}

/// Section length increments: width in bits, and the value that asks for another increment.
mod section_length {
    pub const SHORT_BITS: u32 = 3;
    pub const SHORT_ESCAPE: usize = 7;
    pub const LONG_BITS: u32 = 5;
    pub const LONG_ESCAPE: usize = 31;
}

/// Width of a section's codebook number.
const CODEBOOK_BITS: u32 = 4;
const GLOBAL_GAIN_BITS: u32 = 8;
/// Symbol of the scalefactor codebook that stands for a difference of zero.
const SCALEFACTOR_DELTA_OFFSET: i32 = 60;
/// Scalefactor with a gain of one.
const SCALEFACTOR_OFFSET: i32 = 100;
/// Power of two one scalefactor step stands for.
const SCALEFACTOR_EXPONENT_STEP: f32 = 0.25;
const MAXIMUM_SCALEFACTOR: i32 = 255;
/// Subtracted from the global gain to start the noise energies.
const NOISE_ENERGY_OFFSET: i32 = 90;
/// Width of the first noise energy of a channel, which is not Huffman coded.
const FIRST_NOISE_ENERGY_BITS: u32 = 9;
/// Subtracted from that first noise energy.
const FIRST_NOISE_ENERGY_OFFSET: i32 = 256;
/// Keeps the noise gain finite.
const MINIMUM_NOISE_ENERGY: f32 = 1e-30;

/// Linear congruential generator of the noise substitution, and how a packet number seeds it.
mod noise_generator {
    pub const MULTIPLIER: u32 = 1_664_525;
    pub const INCREMENT: u32 = 1_013_904_223;
    pub const SEED_MULTIPLIER: u32 = 0x9e37_79b9;
    pub const SEED_MASK: u32 = 0x2545_f491;
}

/// Temporal noise shaping in long windows: field widths in bits and the highest filter order.
mod tns_long {
    pub const FILTER_COUNT_BITS: u32 = 2;
    pub const LENGTH_BITS: u32 = 6;
    pub const ORDER_BITS: u32 = 5;
    pub const MAXIMUM_ORDER: usize = 12;
}

/// Temporal noise shaping in short windows: field widths in bits and the highest filter order.
mod tns_short {
    pub const FILTER_COUNT_BITS: u32 = 1;
    pub const LENGTH_BITS: u32 = 4;
    pub const ORDER_BITS: u32 = 3;
    pub const MAXIMUM_ORDER: usize = 7;
}

/// Most noise shaping filters per window.
const TNS_FILTERS: usize = 3;
/// Direct-form coefficients of the highest filter order, with the leading one.
const TNS_COEFFICIENTS: usize = 13;
/// Coefficient resolution in bits when the resolution bit is clear.
const TNS_LOWEST_RESOLUTION: u32 = 3;

/// Field widths of `pulse_data` in bits, and its pulse limit.
mod pulse_data {
    /// Pulses minus one.
    pub const COUNT_BITS: u32 = 2;
    pub const START_BAND_BITS: u32 = 6;
    pub const OFFSET_BITS: u32 = 5;
    pub const AMPLITUDE_BITS: u32 = 4;
    pub const MAXIMUM_PULSES: usize = 4;
}

/// Values and width of `ms_mask_present`.
mod mid_side_mask {
    pub const FIELD_BITS: u32 = 2;
    /// One flag per scalefactor band follows.
    pub const PER_BAND: u32 = 1;
    pub const ALL_BANDS: u32 = 2;
}

/// Width of a syntactic element identifier; ALAC frames use the same element syntax.
const ELEMENT_TYPE_BITS: u32 = 3;
/// The same width as a bit position step.
const ELEMENT_TYPE_LENGTH: usize = 3;
/// Width of the instance tag after an element identifier, and of references to it.
const ELEMENT_INSTANCE_TAG_BITS: usize = 4;

/// Syntactic element identifiers of AAC and ALAC frames.
mod syntactic_element {
    pub const SINGLE_CHANNEL: u32 = 0;
    pub const CHANNEL_PAIR: u32 = 1;
    pub const COUPLING_CHANNEL: u32 = 2;
    pub const LOW_FREQUENCY: u32 = 3;
    pub const DATA_STREAM: u32 = 4;
    pub const PROGRAM_CONFIGURATION: u32 = 5;
    pub const FILL: u32 = 6;
    pub const END: u32 = 7;
}

/// Byte count of a data stream element.
mod data_stream_element {
    pub const COUNT_BITS: u32 = 8;
    /// Count announcing the extension.
    pub const EXTENDED_COUNT: usize = 255;
    pub const COUNT_EXTENSION_BITS: u32 = 8;
}

/// Byte count of a fill element.
mod fill_element {
    pub const COUNT_BITS: u32 = 4;
    /// Count announcing the extension.
    pub const EXTENDED_COUNT: usize = 15;
    pub const COUNT_EXTENSION_BITS: u32 = 8;
}

/// Audio object types of `AudioSpecificConfig` (ISO/IEC 14496-3).
mod audio_object_type {
    pub const MAIN: u32 = 1;
    pub const LOW_COMPLEXITY: u32 = 2;
    pub const SCALABLE_SAMPLE_RATE: u32 = 3;
    pub const LONG_TERM_PREDICTION: u32 = 4;
    pub const SPECTRAL_BAND_REPLICATION: u32 = 5;
    pub const PARAMETRIC_STEREO: u32 = 29;
    /// The type follows in a second field.
    pub const EXTENDED: u32 = 31;
    /// Added to the second field.
    pub const FIRST_EXTENDED: u32 = 32;
}

/// Field widths of `AudioSpecificConfig` in bits, and its explicit rate marker.
mod audio_configuration {
    pub const OBJECT_TYPE_BITS: u32 = 5;
    pub const EXTENDED_OBJECT_TYPE_BITS: u32 = 6;
    pub const SAMPLING_INDEX_BITS: u32 = 4;
    /// Sampling index announcing the rate itself.
    pub const EXPLICIT_RATE_INDEX: usize = 15;
    pub const EXPLICIT_RATE_BITS: u32 = 24;
    pub const CHANNEL_CONFIGURATION_BITS: u32 = 4;
    pub const CORE_CODER_DELAY_BITS: usize = 14;
}

/// Field widths of `program_config_element` in bits.
mod program_configuration {
    pub const OBJECT_TYPE_BITS: usize = 2;
    pub const SAMPLING_INDEX_BITS: usize = 4;
    pub const FRONT_ELEMENTS_BITS: u32 = 4;
    pub const SIDE_ELEMENTS_BITS: u32 = 4;
    pub const BACK_ELEMENTS_BITS: u32 = 4;
    pub const LOW_FREQUENCY_ELEMENTS_BITS: u32 = 2;
    pub const ASSOCIATED_DATA_ELEMENTS_BITS: u32 = 3;
    pub const COUPLING_ELEMENTS_BITS: u32 = 4;
    /// Element number of the mono or stereo mixdown.
    pub const MIXDOWN_ELEMENT_BITS: usize = 4;
    /// Matrix mixdown index and pseudo surround flag.
    pub const MATRIX_MIXDOWN_BITS: usize = 3;
    /// One coupling channel: its switching flag and its tag.
    pub const COUPLING_ENTRY_BITS: usize = 5;
    pub const COMMENT_LENGTH_BITS: u32 = 8;
}

const AAC_MAXIMUM_CHANNELS: usize = 8;
/// Sampling frequency indexes with a defined rate.
const SAMPLING_INDEXES: usize = 13;
const HIGHEST_SAMPLING_INDEX: usize = 12;
/// Index of 8000 Hz, used for every rate below the last bound.
const SAMPLING_INDEX_8000: usize = 11;


const SAMPLE_RATES: [u32; SAMPLING_INDEXES] = [
    96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
];
const TNS_MAX_BANDS_LONG: [usize; SAMPLING_INDEXES] = [31, 31, 34, 40, 42, 51, 46, 46, 42, 42, 42, 39, 39];
const TNS_MAX_BANDS_SHORT: [usize; SAMPLING_INDEXES] = [9, 9, 10, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14];

fn window_band_long(sampling_index: usize) -> &'static [u16] {
    match sampling_index {
        0 | 1 => &WINDOW_BAND_LONG_96,
        2 => &WINDOW_BAND_LONG_64,
        3 | 4 => &WINDOW_BAND_LONG_48,
        5 => &WINDOW_BAND_LONG_32,
        6 | 7 => &WINDOW_BAND_LONG_24,
        8..=10 => &WINDOW_BAND_LONG_16,
        _ => &WINDOW_BAND_LONG_8,
    }
}

fn window_band_short(sampling_index: usize) -> &'static [u16] {
    match sampling_index {
        0..=2 => &WINDOW_BAND_SHORT_96,
        3..=5 => &WINDOW_BAND_SHORT_48,
        6 | 7 => &WINDOW_BAND_SHORT_24,
        8..=10 => &WINDOW_BAND_SHORT_16,
        _ => &WINDOW_BAND_SHORT_8,
    }
}

/// Maps an arbitrary sampling rate to the table index the spec says to use for it.
fn rate_to_index(rate: u32) -> usize {
    const BOUNDS: [u32; 11] = [
        92017, 75132, 55426, 46009, 37566, 27713, 23004, 18783, 13856, 11502, 9391,
    ];
    BOUNDS.iter().position(|&b| rate >= b).unwrap_or(SAMPLING_INDEX_8000)
}

/// Multi-level lookup table for one Huffman codebook.
///
/// Entries are either leaves (`length << 16 | symbol`, `length == 0` marks an invalid code) or links to a
/// second-level table (`1 << 31 | bits << 24 | offset`).
#[derive(Debug)]
struct Huffman {
    root_bits: u32,
    table: Vec<u32>,
}

impl Huffman {
    const LINK: u32 = 1 << 31;

    /// Builds the table from codewords packed as `length << 24 | code`, indexed by symbol.
    fn new(codes: &[u32]) -> Self {
        let max_length = codes.iter().map(|c| c >> packed_code::LENGTH_SHIFT).max().unwrap_or(1);
        let root_bits = max_length.min(MAXIMUM_ROOT_BITS);
        let mut table = vec![0u32; 1 << root_bits];
        let mut sub_bits = vec![0u32; 1 << root_bits];
        for &packed in codes {
            let (length, code) = (packed >> packed_code::LENGTH_SHIFT, packed & packed_code::CODE_MASK);
            if length > root_bits {
                let prefix = (code >> (length - root_bits)) as usize;
                sub_bits[prefix] = sub_bits[prefix].max(length - root_bits);
            }
        }
        for (prefix, &bits) in sub_bits.iter().enumerate() {
            if bits > 0 {
                let offset = table.len() as u32;
                table[prefix] = Self::LINK | (bits << huffman_entry::LINK_BITS_SHIFT) | offset;
                table.resize(table.len() + (1 << bits), 0);
            }
        }
        for (symbol, &packed) in codes.iter().enumerate() {
            let (length, code) = (packed >> packed_code::LENGTH_SHIFT, packed & packed_code::CODE_MASK);
            let leaf = (length << huffman_entry::LEAF_LENGTH_SHIFT) | symbol as u32;
            if length <= root_bits {
                let shift = root_bits - length;
                let base = (code << shift) as usize;
                table[base..base + (1 << shift)].fill(leaf);
            } else {
                let extra = length - root_bits;
                let link = table[(code >> extra) as usize];
                let bits = (link >> huffman_entry::LINK_BITS_SHIFT) & huffman_entry::LINK_BITS_MASK;
                let offset = (link & huffman_entry::LINK_OFFSET_MASK) as usize;
                let shift = bits - extra;
                let base = offset + (((code & ((1 << extra) - 1)) << shift) as usize);
                table[base..base + (1 << shift)].fill(leaf);
            }
        }
        Self { root_bits, table }
    }

    /// Decodes one symbol.
    fn decode(&self, bit_reader: &mut BitReader<'_>) -> Result<usize, CodecError> {
        let mut entry = self.table[bit_reader.peek(self.root_bits) as usize];
        if entry & Self::LINK != 0 {
            let bits = (entry >> huffman_entry::LINK_BITS_SHIFT) & huffman_entry::LINK_BITS_MASK;
            let offset = (entry & huffman_entry::LINK_OFFSET_MASK) as usize;
            let index = bit_reader.peek(self.root_bits + bits) & ((1 << bits) - 1);
            entry = self
                .table
                .get(offset + index as usize)
                .copied()
                .unwrap_or(0);
        }
        let length = entry >> huffman_entry::LEAF_LENGTH_SHIFT;
        if length == 0 {
            return Err(CodecError::Invalid("bad AAC Huffman code"));
        }
        bit_reader.skip(length as usize);
        Ok((entry & huffman_entry::LEAF_SYMBOL_MASK) as usize)
    }
}

/// N/4-point complex FFT based inverse MDCT producing N = 2M outputs from M coefficients.
#[derive(Debug)]
struct Imdct {
    m: usize,
    pre: Vec<[f32; 2]>,
    post: Vec<[f32; 2]>,
    twiddle: Vec<[f32; 2]>,
    bitrev: Vec<usize>,
}

impl Imdct {
    /// `m` coefficients (a power of two); every output is multiplied by `scale`.
    fn new(m: usize, scale: f64) -> Self {
        use std::f64::consts::PI;
        let l = m / 2;
        let rotation = |k: usize, s: f64| {
            let a = -PI * (k as f64 + 0.125) / m as f64;
            [(s * a.cos()) as f32, (s * a.sin()) as f32]
        };
        let pre = (0..l).map(|k| rotation(k, 1.0)).collect();
        let post = (0..l).map(|k| rotation(k, scale)).collect();
        let twiddle = (0..l / 2)
            .map(|j| {
                let a = -2.0 * PI * j as f64 / l as f64;
                [a.cos() as f32, a.sin() as f32]
            })
            .collect();
        let bits = l.trailing_zeros();
        let bitrev = (0..l)
            .map(|i| i.reverse_bits() >> (usize::BITS - bits))
            .collect();
        Self {
            m,
            pre,
            post,
            twiddle,
            bitrev,
        }
    }

    /// `y[n] = scale * sum_k x[k] cos(2 pi / N (n + n0)(k + 1/2))` with `n0 = (M + 1) / 2`.
    #[expect(
        clippy::many_single_char_names,
        reason = "names follow the transform's formulas"
    )]
    fn run(&self, x: &[f32], y: &mut [f32], buffer: &mut [[f32; 2]], u: &mut [f32]) {
        let m = self.m;
        let l = m / 2;
        let (x, y, buffer, u) = (&x[..m], &mut y[..2 * m], &mut buffer[..l], &mut u[..m]);
        // DCT-IV of length M through an M/2-point complex FFT.
        for k in 0..l {
            let (a, b) = (x[2 * k], x[m - 1 - 2 * k]);
            let [c, s] = self.pre[k];
            buffer[self.bitrev[k]] = [a * c - b * s, a * s + b * c];
        }
        let mut size = 2;
        while size <= l {
            let half = size / 2;
            let step = l / size;
            for start in (0..l).step_by(size) {
                for j in 0..half {
                    let [wr, wi] = self.twiddle[j * step];
                    let [ar, ai] = buffer[start + j];
                    let [br, bi] = buffer[start + j + half];
                    let (product_real, product_imaginary) = (br * wr - bi * wi, br * wi + bi * wr);
                    buffer[start + j] = [ar + product_real, ai + product_imaginary];
                    buffer[start + j + half] = [ar - product_real, ai - product_imaginary];
                }
            }
            size *= 2;
        }
        for n in 0..l {
            let [real, imaginary] = buffer[n];
            let [c, s] = self.post[n];
            u[2 * n] = real * c - imaginary * s;
            u[m - 1 - 2 * n] = -(real * s + imaginary * c);
        }
        // Unfold the DCT-IV into the IMDCT's 2M outputs.
        let h = m / 2;
        y[..h].copy_from_slice(&u[h..2 * h]);
        for n in h..3 * h {
            y[n] = -u[3 * h - 1 - n];
        }
        for n in 3 * h..2 * m {
            y[n] = -u[n - 3 * h];
        }
    }
}

/// Shared read-only AAC tables, built once.
#[derive(Debug)]
struct AacTables {
    /// `|q|^(4/3)` for every quantized magnitude a stream can carry.
    power43: Vec<f32>,
    /// Full windows: [sine, KBD] for N = 2048 and N = 256.
    long: [Vec<f32>; 2],
    short: [Vec<f32>; 2],
    imdct_long: Imdct,
    imdct_short: Imdct,
    /// Index 0 is the scalefactor codebook, 1..=11 the spectral codebooks.
    huffman: Vec<Huffman>,
}

fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    let q = x * x / 4.0;
    for k in 1..BESSEL_MAXIMUM_TERMS {
        term *= q / f64::from(k * k);
        sum += term;
        if term < sum * BESSEL_RELATIVE_PRECISION {
            break;
        }
    }
    sum
}

fn sine_window(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| (std::f64::consts::PI / n as f64 * (i as f64 + 0.5)).sin() as f32)
        .collect()
}

fn kaiser_bessel_window(n: usize, alpha: f64) -> Vec<f32> {
    let half = n / 2;
    let quarter = n as f64 / 4.0;
    let kernel: Vec<f64> = (0..=half)
        .map(|i| {
            let r = (i as f64 - quarter) / quarter;
            bessel_i0(std::f64::consts::PI * alpha * (1.0 - r * r).max(0.0).sqrt())
        })
        .collect();
    let total: f64 = kernel.iter().sum();
    let mut w = vec![0.0f32; n];
    let mut accumulated = 0.0;
    for i in 0..half {
        accumulated += kernel[i];
        let v = (accumulated / total).sqrt() as f32;
        w[i] = v;
        w[n - 1 - i] = v;
    }
    w
}

fn aac_tables() -> &'static AacTables {
    static TABLES: OnceLock<AacTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let books: [&[u32]; 12] = [
            &CODEBOOK_SCALEFACTOR, &CODEBOOK1, &CODEBOOK2, &CODEBOOK3, &CODEBOOK4, &CODEBOOK5, &CODEBOOK6, &CODEBOOK7, &CODEBOOK8, &CODEBOOK9, &CODEBOOK10, &CODEBOOK11,
        ];
        AacTables {
            power43: (0..CODED_MAGNITUDES + PULSE_HEADROOM)
                .map(|i| f64::from(i).powf(4.0 / 3.0) as f32)
                .collect(),
            long: [sine_window(LONG_WINDOW), kaiser_bessel_window(LONG_WINDOW, LONG_WINDOW_KAISER_ALPHA)],
            short: [sine_window(SHORT_WINDOW), kaiser_bessel_window(SHORT_WINDOW, SHORT_WINDOW_KAISER_ALPHA)],
            // The spec's 2/N factor, and 16-bit full scale mapped to 1.0.
            imdct_long: Imdct::new(LONG_COEFFICIENTS, 1.0 / (LONG_TRANSFORM_DIVISOR * SIXTEEN_BIT_FULL_SCALE)),
            imdct_short: Imdct::new(SHORT_COEFFICIENTS, 1.0 / (SHORT_TRANSFORM_DIVISOR * SIXTEEN_BIT_FULL_SCALE)),
            huffman: books.iter().map(|b| Huffman::new(b)).collect(),
        }
    })
}

/// `ics_info` of one channel for the current frame.
#[derive(Debug, Clone, Copy, Default)]
struct ChannelStreamInfo {
    sequence: u8,
    shape: u8,
    max_scalefactor_band: usize,
    groups: usize,
    group_length: [usize; SHORT_WINDOWS],
}

impl ChannelStreamInfo {
    fn short(&self) -> bool {
        self.sequence == EIGHT_SHORT
    }

    fn windows(&self) -> usize {
        if self.short() { SHORT_WINDOWS } else { 1 }
    }

    fn read(bit_reader: &mut BitReader<'_>, sampling_index: usize) -> Result<Self, CodecError> {
        let _reserved = bit_reader.bit();
        let sequence = bit_reader.read(stream_info_width::SEQUENCE_BITS) as u8;
        let shape = bit_reader.read(stream_info_width::SHAPE_BITS) as u8;
        let mut info = Self {
            sequence,
            shape,
            groups: 1,
            group_length: [1, 0, 0, 0, 0, 0, 0, 0],
            ..Self::default()
        };
        if sequence == EIGHT_SHORT {
            info.max_scalefactor_band = bit_reader.read(stream_info_width::SHORT_BAND_COUNT_BITS) as usize;
            let grouping = bit_reader.read(stream_info_width::GROUPING_BITS);
            for bit in (0..stream_info_width::GROUPING_BITS).rev() {
                if grouping & (1 << bit) != 0 {
                    info.group_length[info.groups - 1] += 1;
                } else {
                    info.group_length[info.groups] = 1;
                    info.groups += 1;
                }
            }
            if info.max_scalefactor_band > window_band_short(sampling_index).len() - 1 {
                return Err(CodecError::Invalid("AAC max_sfb out of range"));
            }
        } else {
            info.max_scalefactor_band = bit_reader.read(stream_info_width::LONG_BAND_COUNT_BITS) as usize;
            if bit_reader.bit() {
                return Err(CodecError::Unsupported("AAC Main prediction"));
            }
            if info.max_scalefactor_band > window_band_long(sampling_index).len() - 1 {
                return Err(CodecError::Invalid("AAC max_sfb out of range"));
            }
        }
        Ok(info)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct TnsFilter {
    length: usize,
    order: usize,
    backward: bool,
    lpc: [f32; TNS_COEFFICIENTS],
}

#[derive(Debug, Clone, Copy, Default)]
struct TnsWindow {
    filters: usize,
    filter: [TnsFilter; TNS_FILTERS],
}

/// Per-channel state: this frame's side info and spectrum, plus the overlap carried between frames.
struct AacChannel {
    channel_stream: ChannelStreamInfo,
    codebook: [u8; SHORT_WINDOWS * MAX_SCALEFACTOR_BAND],
    scalefactor: [i32; SHORT_WINDOWS * MAX_SCALEFACTOR_BAND],
    quant: [i32; AAC_FRAME],
    specification: [f32; AAC_FRAME],
    tns_present: bool,
    tns: [TnsWindow; SHORT_WINDOWS],
    overlap: [f32; AAC_FRAME],
    previous_shape: u8,
    out: [f32; AAC_FRAME],
}

impl fmt::Debug for AacChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AacChannel")
            .field("ics", &self.channel_stream)
            .field("prev_shape", &self.previous_shape)
            .finish_non_exhaustive()
    }
}

impl AacChannel {
    fn new() -> Self {
        Self {
            channel_stream: ChannelStreamInfo::default(),
            codebook: [0; SHORT_WINDOWS * MAX_SCALEFACTOR_BAND],
            scalefactor: [0; SHORT_WINDOWS * MAX_SCALEFACTOR_BAND],
            quant: [0; AAC_FRAME],
            specification: [0.0; AAC_FRAME],
            tns_present: false,
            tns: [TnsWindow::default(); SHORT_WINDOWS],
            overlap: [0.0; AAC_FRAME],
            previous_shape: 0,
            out: [0.0; AAC_FRAME],
        }
    }

    fn window_band(&self, sampling_index: usize) -> &'static [u16] {
        if self.channel_stream.short() {
            window_band_short(sampling_index)
        } else {
            window_band_long(sampling_index)
        }
    }

    fn read_sections(&mut self, bit_reader: &mut BitReader<'_>) -> Result<(), CodecError> {
        let channel_stream_info = self.channel_stream;
        let (bits, escape) = if channel_stream_info.short() { (section_length::SHORT_BITS, section_length::SHORT_ESCAPE) } else { (section_length::LONG_BITS, section_length::LONG_ESCAPE) };
        for g in 0..channel_stream_info.groups {
            let mut k = 0;
            while k < channel_stream_info.max_scalefactor_band {
                let codebook = bit_reader.read(CODEBOOK_BITS) as u8;
                if codebook == RESERVED_CODEBOOK {
                    return Err(CodecError::Invalid("reserved AAC codebook"));
                }
                let mut length = 0usize;
                loop {
                    let increment = bit_reader.read(bits) as usize;
                    length += increment;
                    if increment != escape || bit_reader.remaining() == 0 {
                        break;
                    }
                }
                if length == 0 || k + length > channel_stream_info.max_scalefactor_band {
                    return Err(CodecError::Invalid("bad AAC section length"));
                }
                self.codebook[g * MAX_SCALEFACTOR_BAND + k..g * MAX_SCALEFACTOR_BAND + k + length].fill(codebook);
                k += length;
            }
        }
        Ok(())
    }

    fn read_scalefactors(
        &mut self,
        bit_reader: &mut BitReader<'_>,
        global_gain: i32,
        sf_book: &Huffman,
    ) -> Result<(), CodecError> {
        let channel_stream_info = self.channel_stream;
        let mut sf = global_gain;
        let mut is_position = 0i32;
        let mut noise = global_gain - NOISE_ENERGY_OFFSET;
        let mut first_noise = true;
        for g in 0..channel_stream_info.groups {
            for scalefactor_band in 0..channel_stream_info.max_scalefactor_band {
                let i = g * MAX_SCALEFACTOR_BAND + scalefactor_band;
                self.scalefactor[i] = match self.codebook[i] {
                    ZERO_CODEBOOK => 0,
                    INTENSITY_CODEBOOK | INTENSITY_CODEBOOK2 => {
                        is_position += sf_book.decode(bit_reader)? as i32 - SCALEFACTOR_DELTA_OFFSET;
                        is_position
                    }
                    NOISE_CODEBOOK => {
                        if first_noise {
                            first_noise = false;
                            noise += bit_reader.read(FIRST_NOISE_ENERGY_BITS) as i32 - FIRST_NOISE_ENERGY_OFFSET;
                        } else {
                            noise += sf_book.decode(bit_reader)? as i32 - SCALEFACTOR_DELTA_OFFSET;
                        }
                        noise
                    }
                    _ => {
                        sf += sf_book.decode(bit_reader)? as i32 - SCALEFACTOR_DELTA_OFFSET;
                        if !(0..=MAXIMUM_SCALEFACTOR).contains(&sf) {
                            return Err(CodecError::Invalid("AAC scalefactor out of range"));
                        }
                        sf
                    }
                };
            }
        }
        Ok(())
    }

    fn read_tns(&mut self, bit_reader: &mut BitReader<'_>) -> Result<(), CodecError> {
        use std::f64::consts::FRAC_PI_2;
        let short = self.channel_stream.short();
        let (n_bits, length_bits, order_bits, max_order) =
            if short { (tns_short::FILTER_COUNT_BITS, tns_short::LENGTH_BITS, tns_short::ORDER_BITS, tns_short::MAXIMUM_ORDER) } else { (tns_long::FILTER_COUNT_BITS, tns_long::LENGTH_BITS, tns_long::ORDER_BITS, tns_long::MAXIMUM_ORDER) };
        for w in 0..self.channel_stream.windows() {
            let tns_window = &mut self.tns[w];
            tns_window.filters = bit_reader.read(n_bits) as usize;
            if tns_window.filters == 0 {
                continue;
            }
            let coefficient_resolution = bit_reader.read(1) + TNS_LOWEST_RESOLUTION;
            for f in 0..tns_window.filters {
                let filter = &mut tns_window.filter[f];
                filter.length = bit_reader.read(length_bits) as usize;
                filter.order = bit_reader.read(order_bits) as usize;
                if filter.order > max_order {
                    return Err(CodecError::Invalid("AAC TNS order too high"));
                }
                if filter.order == 0 {
                    continue;
                }
                filter.backward = bit_reader.bit();
                let compress = bit_reader.read(1);
                let coefficient_bits = coefficient_resolution - compress;
                let half = f64::from(1u32 << (coefficient_resolution - 1));
                let iq_positive = (half - 0.5) / FRAC_PI_2;
                let iq_negative = (half + 0.5) / FRAC_PI_2;
                let mut parcor = [0.0f64; tns_long::MAXIMUM_ORDER];
                for p in parcor.iter_mut().take(filter.order) {
                    let c = f64::from(bit_reader.read_signed(coefficient_bits));
                    *p = (c / if c >= 0.0 { iq_positive } else { iq_negative }).sin();
                }
                // Step-up recursion from reflection to direct-form coefficients.
                let mut a = [0.0f64; TNS_COEFFICIENTS];
                a[0] = 1.0;
                for m in 1..=filter.order {
                    let k = parcor[m - 1];
                    let mut b = a;
                    for i in 1..m {
                        b[i] = a[i] + k * a[m - i];
                    }
                    a = b;
                    a[m] = k;
                }
                for (destination, source) in filter.lpc.iter_mut().zip(a) {
                    *destination = source as f32;
                }
            }
        }
        Ok(())
    }

    fn read_spectrum(
        &mut self,
        bit_reader: &mut BitReader<'_>,
        window_band: &[u16],
        books: &[Huffman],
    ) -> Result<(), CodecError> {
        let channel_stream_info = self.channel_stream;
        self.quant.fill(0);
        let mut window = 0;
        for g in 0..channel_stream_info.groups {
            for scalefactor_band in 0..channel_stream_info.max_scalefactor_band {
                let codebook = self.codebook[g * MAX_SCALEFACTOR_BAND + scalefactor_band];
                if codebook == ZERO_CODEBOOK || codebook > ESCAPE_CODEBOOK {
                    continue;
                }
                let book = &books[usize::from(codebook)];
                for w in window..window + channel_stream_info.group_length[g] {
                    let base = if channel_stream_info.short() { w * SHORT_COEFFICIENTS } else { 0 };
                    let (start, end) = (
                        base + usize::from(window_band[scalefactor_band]),
                        base + usize::from(window_band[scalefactor_band + 1]),
                    );
                    let q = &mut self.quant[start..end];
                    if codebook <= LAST_QUAD_CODEBOOK {
                        for quad in q.as_chunks_mut::<QUAD_VALUES>().0 {
                            let index = book.decode(bit_reader)? as i32;
                            let values = [index / 27, (index / 9) % 3, (index / 3) % 3, index % 3];
                            for (destination, v) in quad.iter_mut().zip(values) {
                                *destination = if codebook <= LAST_SIGNED_QUAD_CODEBOOK { v - 1 } else { v };
                            }
                            if codebook > LAST_SIGNED_QUAD_CODEBOOK {
                                for destination in quad.iter_mut() {
                                    if *destination != 0 && bit_reader.bit() {
                                        *destination = -*destination;
                                    }
                                }
                            }
                        }
                    } else {
                        let modulus = match codebook {
                            5 | 6 => pair_modulus::CODEBOOKS_5_AND_6,
                            7 | 8 => pair_modulus::CODEBOOKS_7_AND_8,
                            9 | 10 => pair_modulus::CODEBOOKS_9_AND_10,
                            _ => pair_modulus::CODEBOOK_11,
                        };
                        for pair in q.as_chunks_mut::<2>().0 {
                            let index = book.decode(bit_reader)? as i32;
                            pair[0] = index / modulus;
                            pair[1] = index % modulus;
                            if codebook <= LAST_SIGNED_PAIR_CODEBOOK {
                                pair[0] -= SIGNED_PAIR_OFFSET;
                                pair[1] -= SIGNED_PAIR_OFFSET;
                                continue;
                            }
                            for destination in pair.iter_mut() {
                                if *destination != 0 && bit_reader.bit() {
                                    *destination = -*destination;
                                }
                            }
                            if codebook == ESCAPE_CODEBOOK {
                                for destination in pair.iter_mut() {
                                    if destination.abs() == ESCAPE_MAGNITUDE {
                                        let mut n = 0;
                                        while bit_reader.bit() {
                                            n += 1;
                                            if n > MAXIMUM_ESCAPE_PREFIX {
                                                return Err(CodecError::Invalid(
                                                    "AAC escape too long",
                                                ));
                                            }
                                        }
                                        let v = (1 << (n + ESCAPE_BASE_BITS)) + bit_reader.read(n + ESCAPE_BASE_BITS) as i32;
                                        *destination = destination.signum() * v;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            window += channel_stream_info.group_length[g];
        }
        Ok(())
    }

    /// Inverse quantization, scaling and noise substitution.
    fn dequantize(&mut self, window_band: &[u16], power43: &[f32], random: &mut u32) {
        let channel_stream_info = self.channel_stream;
        let width = if channel_stream_info.short() { SHORT_COEFFICIENTS } else { AAC_FRAME };
        let mut window = 0;
        for g in 0..channel_stream_info.groups {
            for w in window..window + channel_stream_info.group_length[g] {
                let base = w * width;
                for scalefactor_band in 0..channel_stream_info.max_scalefactor_band {
                    let i = g * MAX_SCALEFACTOR_BAND + scalefactor_band;
                    let (start, end) = (
                        base + usize::from(window_band[scalefactor_band]),
                        base + usize::from(window_band[scalefactor_band + 1]),
                    );
                    let specification = &mut self.specification[start..end];
                    match self.codebook[i] {
                        ZERO_CODEBOOK | INTENSITY_CODEBOOK | INTENSITY_CODEBOOK2 => specification.fill(0.0),
                        NOISE_CODEBOOK => {
                            let mut energy = 0.0f32;
                            for s in specification.iter_mut() {
                                *random = random.wrapping_mul(noise_generator::MULTIPLIER).wrapping_add(noise_generator::INCREMENT);
                                *s = (*random as i32) as f32;
                                energy += *s * *s;
                            }
                            let gain = (SCALEFACTOR_EXPONENT_STEP * self.scalefactor[i] as f32).exp2()
                                / energy.max(MINIMUM_NOISE_ENERGY).sqrt();
                            for s in specification.iter_mut() {
                                *s *= gain;
                            }
                        }
                        _ => {
                            let gain = (SCALEFACTOR_EXPONENT_STEP * (self.scalefactor[i] - SCALEFACTOR_OFFSET) as f32).exp2();
                            for (s, &q) in specification.iter_mut().zip(&self.quant[start..end]) {
                                let magnitude =
                                    power43.get(q.unsigned_abs() as usize).copied().unwrap_or(0.0)
                                        * gain;
                                *s = if q < 0 { -magnitude } else { magnitude };
                            }
                        }
                    }
                }
                self.specification[base + usize::from(window_band[channel_stream_info.max_scalefactor_band])..base + width].fill(0.0);
            }
            window += channel_stream_info.group_length[g];
        }
    }

    fn apply_tns(&mut self, sampling_index: usize) {
        let channel_stream_info = self.channel_stream;
        let short = channel_stream_info.short();
        let window_band = self.window_band(sampling_index);
        let window_band_count = window_band.len() - 1;
        let max_bands = if short {
            TNS_MAX_BANDS_SHORT[sampling_index]
        } else {
            TNS_MAX_BANDS_LONG[sampling_index]
        };
        let limit = max_bands.min(channel_stream_info.max_scalefactor_band);
        for w in 0..channel_stream_info.windows() {
            let base = if short { w * SHORT_COEFFICIENTS } else { 0 };
            let tns_window = self.tns[w];
            let mut top = window_band_count;
            for filter in &tns_window.filter[..tns_window.filters] {
                let bottom = top.saturating_sub(filter.length);
                let start = usize::from(window_band[bottom.min(limit)]);
                let end = usize::from(window_band[top.min(limit)]);
                top = bottom;
                if filter.order == 0 || end <= start {
                    continue;
                }
                let region = &mut self.specification[base + start..base + end];
                let order = filter.order;
                let length = region.len();
                for step in 0..length {
                    let position = if filter.backward { length - 1 - step } else { step };
                    let mut accumulated = region[position];
                    for i in 1..=order.min(step) {
                        let previous = if filter.backward {
                            region[position + i]
                        } else {
                            region[position - i]
                        };
                        accumulated -= filter.lpc[i] * previous;
                    }
                    region[position] = accumulated;
                }
            }
        }
    }

    /// Windowing, IMDCT and overlap-add into `out`.
    fn synthesize(&mut self, t: &AacTables, scratch: &mut Scratch) {
        let channel_stream_info = self.channel_stream;
        let shape = usize::from(channel_stream_info.shape);
        let previous = usize::from(self.previous_shape);
        let (long_current, long_previous) = (&t.long[shape], &t.long[previous]);
        let (short_current, short_previous) = (&t.short[shape], &t.short[previous]);
        let y = &mut scratch.y;
        if channel_stream_info.sequence == EIGHT_SHORT {
            let accumulated = &mut scratch.accumulated;
            accumulated.fill(0.0);
            for w in 0..SHORT_WINDOWS {
                t.imdct_short.run(
                    &self.specification[w * SHORT_COEFFICIENTS..w * SHORT_COEFFICIENTS + SHORT_COEFFICIENTS],
                    &mut y[..SHORT_WINDOW],
                    &mut scratch.spectrum,
                    &mut scratch.u,
                );
                let left = if w == 0 { short_previous } else { short_current };
                let destination = &mut accumulated[TRANSITION_START + SHORT_COEFFICIENTS * w..TRANSITION_START + SHORT_COEFFICIENTS * w + SHORT_WINDOW];
                for n in 0..SHORT_COEFFICIENTS {
                    destination[n] += y[n] * left[n];
                    destination[SHORT_COEFFICIENTS + n] += y[SHORT_COEFFICIENTS + n] * short_current[SHORT_COEFFICIENTS + n];
                }
            }
            for n in 0..AAC_FRAME {
                self.out[n] = self.overlap[n] + accumulated[n];
                self.overlap[n] = accumulated[AAC_FRAME + n];
            }
        } else {
            t.imdct_long
                .run(&self.specification, &mut y[..], &mut scratch.spectrum, &mut scratch.u);
            if channel_stream_info.sequence == LONG_STOP {
                for n in 0..TRANSITION_START {
                    self.out[n] = self.overlap[n];
                }
                for n in TRANSITION_START..TRANSITION_END {
                    self.out[n] = self.overlap[n] + y[n] * short_previous[n - TRANSITION_START];
                }
                for ((o, &v), &p) in self.out[TRANSITION_END..]
                    .iter_mut()
                    .zip(&y[TRANSITION_END..AAC_FRAME])
                    .zip(&self.overlap[TRANSITION_END..])
                {
                    *o = p + v;
                }
            } else {
                for n in 0..AAC_FRAME {
                    self.out[n] = self.overlap[n] + y[n] * long_previous[n];
                }
            }
            if channel_stream_info.sequence == LONG_START {
                self.overlap[..TRANSITION_START].copy_from_slice(&y[LONG_COEFFICIENTS..LONG_COEFFICIENTS + TRANSITION_START]);
                for n in TRANSITION_START..TRANSITION_END {
                    self.overlap[n] = y[LONG_COEFFICIENTS + n] * short_current[SHORT_COEFFICIENTS + n - TRANSITION_START];
                }
                self.overlap[TRANSITION_END..].fill(0.0);
            } else {
                for n in 0..AAC_FRAME {
                    self.overlap[n] = y[AAC_FRAME + n] * long_current[AAC_FRAME + n];
                }
            }
        }
        self.previous_shape = channel_stream_info.shape;
    }
}

/// Scratch buffers for the filterbank.
struct Scratch {
    y: [f32; LONG_WINDOW],
    accumulated: [f32; LONG_WINDOW],
    u: [f32; LONG_COEFFICIENTS],
    spectrum: [[f32; 2]; LONG_FOURIER_POINTS],
}

impl fmt::Debug for Scratch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Scratch")
    }
}

/// AAC-LC decoder state.
struct AacDecoder {
    rate: u32,
    sampling_index: usize,
    channels: usize,
    /// Output position of each bitstream channel (in element order).
    map: [usize; AAC_MAXIMUM_CHANNELS],
    channel_map: Vec<AacChannel>,
    ms_used: [bool; SHORT_WINDOWS * MAX_SCALEFACTOR_BAND],
    scratch: Box<Scratch>,
}

impl fmt::Debug for AacDecoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AacDecoder")
            .field("rate", &self.rate)
            .field("channels", &self.channels)
            .field("map", &&self.map[..self.channels])
            .finish_non_exhaustive()
    }
}

/// Reads a sampling frequency (index or explicit 24-bit value) from an `AudioSpecificConfig`.
fn read_rate(bit_reader: &mut BitReader<'_>) -> Result<(u32, usize), CodecError> {
    let index = bit_reader.read(audio_configuration::SAMPLING_INDEX_BITS) as usize;
    if index == audio_configuration::EXPLICIT_RATE_INDEX {
        let rate = bit_reader.read(audio_configuration::EXPLICIT_RATE_BITS);
        if rate == 0 {
            return Err(CodecError::Invalid("zero AAC sample rate"));
        }
        Ok((rate, rate_to_index(rate)))
    } else {
        let rate = *SAMPLE_RATES
            .get(index)
            .ok_or(CodecError::Invalid("bad AAC sample rate index"))?;
        Ok((rate, index))
    }
}

fn read_object_type(bit_reader: &mut BitReader<'_>) -> u32 {
    let aot = bit_reader.read(audio_configuration::OBJECT_TYPE_BITS);
    if aot == audio_object_type::EXTENDED { audio_object_type::FIRST_EXTENDED + bit_reader.read(audio_configuration::EXTENDED_OBJECT_TYPE_BITS) } else { aot }
}

/// Parses a `program_config_element` and returns its channel count.
fn read_pce(bit_reader: &mut BitReader<'_>) -> usize {
    bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS + program_configuration::OBJECT_TYPE_BITS + program_configuration::SAMPLING_INDEX_BITS);
    let front = bit_reader.read(program_configuration::FRONT_ELEMENTS_BITS);
    let side = bit_reader.read(program_configuration::SIDE_ELEMENTS_BITS);
    let back = bit_reader.read(program_configuration::BACK_ELEMENTS_BITS);
    let lfe = bit_reader.read(program_configuration::LOW_FREQUENCY_ELEMENTS_BITS);
    let association = bit_reader.read(program_configuration::ASSOCIATED_DATA_ELEMENTS_BITS);
    let cc = bit_reader.read(program_configuration::COUPLING_ELEMENTS_BITS);
    for _ in 0..2 {
        if bit_reader.bit() {
            bit_reader.skip(program_configuration::MIXDOWN_ELEMENT_BITS);
        }
    }
    if bit_reader.bit() {
        bit_reader.skip(program_configuration::MATRIX_MIXDOWN_BITS);
    }
    let mut channels = 0;
    for _ in 0..front + side + back {
        channels += if bit_reader.bit() { 2 } else { 1 };
        bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS);
    }
    channels += lfe as usize;
    bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS * (lfe + association) as usize + program_configuration::COUPLING_ENTRY_BITS * cc as usize);
    bit_reader.align();
    let comment = bit_reader.read(program_configuration::COMMENT_LENGTH_BITS) as usize;
    bit_reader.skip(8 * comment);
    channels
}

impl AacDecoder {
    fn new(audio_specific_config: &[u8]) -> Result<Self, CodecError> {
        let mut bit_reader = BitReader::new(audio_specific_config);
        let mut aot = read_object_type(&mut bit_reader);
        let (mut rate, mut sampling_index) = read_rate(&mut bit_reader)?;
        let configuration = bit_reader.read(audio_configuration::CHANNEL_CONFIGURATION_BITS) as usize;
        if aot == audio_object_type::SPECTRAL_BAND_REPLICATION || aot == audio_object_type::PARAMETRIC_STEREO {
            // Explicit SBR/PS: the core's rate came first; skip the extension rate and decode the core.
            let _ = read_rate(&mut bit_reader)?;
            aot = read_object_type(&mut bit_reader);
        }
        if aot != audio_object_type::LOW_COMPLEXITY {
            return Err(match aot {
                audio_object_type::MAIN => CodecError::Unsupported("AAC Main profile"),
                audio_object_type::SCALABLE_SAMPLE_RATE => CodecError::Unsupported("AAC SSR profile"),
                audio_object_type::LONG_TERM_PREDICTION => CodecError::Unsupported("AAC LTP profile"),
                _ => CodecError::Unsupported("AAC object type"),
            });
        }
        if bit_reader.bit() {
            return Err(CodecError::Unsupported("960-sample AAC frames"));
        }
        if bit_reader.bit() {
            bit_reader.skip(audio_configuration::CORE_CODER_DELAY_BITS);
        }
        let _extension = bit_reader.bit();
        let (channels, map): (usize, &[usize]) = match configuration {
            0 => {
                let n = read_pce(&mut bit_reader);
                if !(1..=AAC_MAXIMUM_CHANNELS).contains(&n) {
                    return Err(CodecError::Unsupported("AAC program config layout"));
                }
                (n, &[0, 1, 2, 3, 4, 5, 6, 7])
            }
            1 => (1, &[0]),
            2 => (2, &[0, 1]),
            3 => (3, &[2, 0, 1]),
            4 => (4, &[2, 0, 1, 3]),
            5 => (5, &[2, 0, 1, 3, 4]),
            6 => (6, &[2, 0, 1, 4, 5, 3]),
            7 => (8, &[2, 6, 7, 0, 1, 4, 5, 3]),
            _ => return Err(CodecError::Unsupported("AAC channel configuration")),
        };
        if sampling_index > HIGHEST_SAMPLING_INDEX {
            sampling_index = rate_to_index(rate);
        }
        if rate == 0 {
            rate = SAMPLE_RATES[sampling_index];
        }
        let mut m = [0usize; AAC_MAXIMUM_CHANNELS];
        m[..channels].copy_from_slice(&map[..channels]);
        let _ = aac_tables();
        Ok(Self {
            rate,
            sampling_index,
            channels,
            map: m,
            channel_map: (0..channels).map(|_| AacChannel::new()).collect(),
            ms_used: [false; SHORT_WINDOWS * MAX_SCALEFACTOR_BAND],
            scratch: Box::new(Scratch {
                y: [0.0; LONG_WINDOW],
                accumulated: [0.0; LONG_WINDOW],
                u: [0.0; LONG_COEFFICIENTS],
                spectrum: [[0.0; 2]; LONG_FOURIER_POINTS],
            }),
        })
    }

    fn reset(&mut self) {
        for aac_channel in &mut self.channel_map {
            aac_channel.overlap.fill(0.0);
            aac_channel.previous_shape = 0;
        }
    }

    /// Decodes one `individual_channel_stream` up to dequantized spectra.
    fn read_channel_stream(
        &mut self,
        bit_reader: &mut BitReader<'_>,
        c: usize,
        common_window: bool,
        random: &mut u32,
    ) -> Result<(), CodecError> {
        let t = aac_tables();
        let sampling_index = self.sampling_index;
        let aac_channel = &mut self.channel_map[c];
        let global_gain = bit_reader.read(GLOBAL_GAIN_BITS) as i32;
        if !common_window {
            aac_channel.channel_stream = ChannelStreamInfo::read(bit_reader, sampling_index)?;
        }
        let window_band = aac_channel.window_band(sampling_index);
        aac_channel.read_sections(bit_reader)?;
        aac_channel.read_scalefactors(bit_reader, global_gain, &t.huffman[0])?;
        let mut pulses = [(0usize, 0i32); pulse_data::MAXIMUM_PULSES];
        let mut n_pulses = 0;
        if bit_reader.bit() {
            if aac_channel.channel_stream.short() {
                return Err(CodecError::Invalid("AAC pulse data in short window"));
            }
            n_pulses = bit_reader.read(pulse_data::COUNT_BITS) as usize + 1;
            let start = bit_reader.read(pulse_data::START_BAND_BITS) as usize;
            let mut k = usize::from(
                *window_band.get(start)
                    .ok_or(CodecError::Invalid("bad AAC pulse band"))?,
            );
            for p in pulses.iter_mut().take(n_pulses) {
                k += bit_reader.read(pulse_data::OFFSET_BITS) as usize;
                *p = (k, bit_reader.read(pulse_data::AMPLITUDE_BITS) as i32);
            }
            if k >= AAC_FRAME {
                return Err(CodecError::Invalid("AAC pulse out of range"));
            }
        }
        aac_channel.tns_present = bit_reader.bit();
        if aac_channel.tns_present {
            aac_channel.read_tns(bit_reader)?;
        }
        if bit_reader.bit() {
            return Err(CodecError::Unsupported("AAC gain control"));
        }
        aac_channel.read_spectrum(bit_reader, window_band, &t.huffman)?;
        for &(k, amplitude) in &pulses[..n_pulses] {
            let q = &mut aac_channel.quant[k];
            *q += if *q > 0 { amplitude } else { -amplitude };
        }
        aac_channel.dequantize(window_band, &t.power43, random);
        Ok(())
    }

    /// M/S, intensity stereo and correlated noise for a CPE with a common window.
    #[expect(
        clippy::many_single_char_names,
        reason = "l/r/c mirror the spec's channel naming"
    )]
    fn stereo(&mut self, c: usize, ms_mask: u32) {
        let sampling_index = self.sampling_index;
        let (left, right) = self.channel_map.split_at_mut(c + 1);
        let (l, r) = (&mut left[c], &mut right[0]);
        let channel_stream_info = l.channel_stream;
        let window_band = l.window_band(sampling_index);
        let width = if channel_stream_info.short() { SHORT_COEFFICIENTS } else { AAC_FRAME };
        let mut window = 0;
        for g in 0..channel_stream_info.groups {
            for scalefactor_band in 0..channel_stream_info.max_scalefactor_band {
                let i = g * MAX_SCALEFACTOR_BAND + scalefactor_band;
                let ms = ms_mask == mid_side_mask::ALL_BANDS || (ms_mask == mid_side_mask::PER_BAND && self.ms_used[i]);
                let (codebook_left, codebook_right) = (l.codebook[i], r.codebook[i]);
                for w in window..window + channel_stream_info.group_length[g] {
                    let base = w * width;
                    let range = base + usize::from(window_band[scalefactor_band])..base + usize::from(window_band[scalefactor_band + 1]);
                    let (ls, rs) = (&l.specification[range.clone()], &mut r.specification[range]);
                    if codebook_right == INTENSITY_CODEBOOK || codebook_right == INTENSITY_CODEBOOK2 {
                        let mut gain = (-SCALEFACTOR_EXPONENT_STEP * r.scalefactor[i] as f32).exp2();
                        if (codebook_right == INTENSITY_CODEBOOK2) != (ms_mask == mid_side_mask::PER_BAND && self.ms_used[i]) {
                            gain = -gain;
                        }
                        for (d, &s) in rs.iter_mut().zip(ls) {
                            *d = s * gain;
                        }
                    } else if codebook_left == NOISE_CODEBOOK && codebook_right == NOISE_CODEBOOK {
                        if ms {
                            let gain = (SCALEFACTOR_EXPONENT_STEP * (r.scalefactor[i] - l.scalefactor[i]) as f32).exp2();
                            for (d, &s) in rs.iter_mut().zip(ls) {
                                *d = s * gain;
                            }
                        }
                    } else if ms && codebook_left != NOISE_CODEBOOK && codebook_right != NOISE_CODEBOOK {
                        let start = base + usize::from(window_band[scalefactor_band]);
                        for k in start..start + rs.len() {
                            let (m, s) = (l.specification[k], r.specification[k]);
                            l.specification[k] = m + s;
                            r.specification[k] = m - s;
                        }
                    }
                }
            }
            window += channel_stream_info.group_length[g];
        }
    }

    fn finish(&mut self, c: usize) {
        let t = aac_tables();
        let aac_channel = &mut self.channel_map[c];
        if aac_channel.tns_present {
            aac_channel.apply_tns(self.sampling_index);
        }
        aac_channel.synthesize(t, &mut self.scratch);
    }

    fn decode(
        &mut self,
        packet: &[u8],
        index: usize,
        out: &mut [f32],
    ) -> Result<usize, CodecError> {
        let mut bit_reader = BitReader::new(packet);
        let bits = packet.len() * 8;
        // Noise substitution is seeded per packet so seeking reproduces a sequential decode.
        let mut random = (index as u32).wrapping_mul(noise_generator::SEED_MULTIPLIER) ^ noise_generator::SEED_MASK;
        let mut next = 0usize;
        loop {
            if bit_reader.position() + ELEMENT_TYPE_LENGTH > bits {
                return Err(CodecError::Invalid("AAC frame without END element"));
            }
            match bit_reader.read(ELEMENT_TYPE_BITS) {
                syntactic_element::SINGLE_CHANNEL | syntactic_element::LOW_FREQUENCY => {
                    bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS);
                    if next >= self.channels {
                        return Err(CodecError::Invalid("too many AAC channels"));
                    }
                    self.read_channel_stream(&mut bit_reader, next, false, &mut random)?;
                    self.finish(next);
                    next += 1;
                }
                syntactic_element::CHANNEL_PAIR => {
                    bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS);
                    if next + 2 > self.channels {
                        return Err(CodecError::Invalid("too many AAC channels"));
                    }
                    let common_window = bit_reader.bit();
                    let mut ms_mask = 0;
                    if common_window {
                        let channel_stream_info = ChannelStreamInfo::read(&mut bit_reader, self.sampling_index)?;
                        self.channel_map[next].channel_stream = channel_stream_info;
                        self.channel_map[next + 1].channel_stream = channel_stream_info;
                        ms_mask = bit_reader.read(mid_side_mask::FIELD_BITS);
                        if ms_mask == mid_side_mask::PER_BAND {
                            for g in 0..channel_stream_info.groups {
                                for scalefactor_band in 0..channel_stream_info.max_scalefactor_band {
                                    self.ms_used[g * MAX_SCALEFACTOR_BAND + scalefactor_band] = bit_reader.bit();
                                }
                            }
                        }
                    }
                    self.read_channel_stream(&mut bit_reader, next, common_window, &mut random)?;
                    self.read_channel_stream(&mut bit_reader, next + 1, common_window, &mut random)?;
                    if common_window {
                        self.stereo(next, ms_mask);
                    }
                    self.finish(next);
                    self.finish(next + 1);
                    next += 2;
                }
                syntactic_element::COUPLING_CHANNEL => return Err(CodecError::Unsupported("AAC coupling channel")),
                syntactic_element::DATA_STREAM => {
                    bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS);
                    let align = bit_reader.bit();
                    let mut count = bit_reader.read(data_stream_element::COUNT_BITS) as usize;
                    if count == data_stream_element::EXTENDED_COUNT {
                        count += bit_reader.read(data_stream_element::COUNT_EXTENSION_BITS) as usize;
                    }
                    if align {
                        bit_reader.align();
                    }
                    bit_reader.skip(8 * count);
                }
                syntactic_element::PROGRAM_CONFIGURATION => {
                    let _ = read_pce(&mut bit_reader);
                }
                syntactic_element::FILL => {
                    let mut count = bit_reader.read(fill_element::COUNT_BITS) as usize;
                    if count == fill_element::EXTENDED_COUNT {
                        count += bit_reader.read(fill_element::COUNT_EXTENSION_BITS) as usize - 1;
                    }
                    bit_reader.skip(8 * count);
                }
                _ => break,
            }
            if bit_reader.position() > bits {
                return Err(CodecError::Invalid("truncated AAC frame"));
            }
        }
        if next != self.channels {
            return Err(CodecError::Invalid("AAC frame is missing channels"));
        }
        let channel_count = self.channels;
        for (c, aac_channel) in self.channel_map.iter().enumerate() {
            let position = self.map[c];
            for (frame, &s) in out.chunks_exact_mut(channel_count).zip(aac_channel.out.iter()) {
                frame[position] = s;
            }
        }
        Ok(AAC_FRAME)
    }
}

// ---------------------------------------------------------------------------------------------
// ALAC
// ---------------------------------------------------------------------------------------------

const ALAC_MAXIMUM_CHANNELS: usize = 8;
/// Largest frame length this decoder accepts.
const ALAC_MAXIMUM_FRAME_LENGTH: usize = 1 << 16;
/// Largest limit whose bit mask fits 32 bits.
const ALAC_HIGHEST_RICE_PARAMETER_LIMIT: u32 = 31;
const ALAC_MAXIMUM_COEFFICIENTS: usize = 32;
/// Predictor order that stands for plain first differences.
const ALAC_FIRST_DIFFERENCE_ORDER: usize = 31;
/// Value of the shifted byte count no stream may use.
const ALAC_INVALID_SHIFTED_BYTES: u32 = 3;
/// The history factor of a channel counts quarters of the config's multiplier.
const ALAC_HISTORY_FACTOR_DIVISOR: u32 = 4;

/// Byte offsets in the ALAC specific config.
mod alac_cookie {
    pub const FRAME_LENGTH: usize = 0;
    pub const BIT_DEPTH: usize = 5;
    /// The `pb` parameter.
    pub const HISTORY_MULTIPLIER: usize = 6;
    /// The `mb` parameter.
    pub const INITIAL_HISTORY: usize = 7;
    /// The `kb` parameter.
    pub const RICE_PARAMETER_LIMIT: usize = 8;
    pub const CHANNELS: usize = 9;
    pub const SAMPLE_RATE: usize = 20;
}

/// Field widths of an ALAC channel element in bits.
mod alac_element_width {
    pub const RESERVED_BITS: u32 = 12;
    pub const SHIFTED_BYTES_BITS: u32 = 2;
    pub const FRAME_LENGTH_BITS: u32 = 32;
    pub const MIX_SHIFT_BITS: u32 = 8;
    pub const MIX_WEIGHT_BITS: u32 = 8;
    pub const PREDICTOR_MODE_BITS: u32 = 4;
    pub const PREDICTOR_SHIFT_BITS: u32 = 4;
    pub const HISTORY_FACTOR_BITS: u32 = 3;
    pub const PREDICTOR_ORDER_BITS: u32 = 5;
    pub const COEFFICIENT_BITS: u32 = 16;
}

/// Adaptive Golomb-Rice coder of the ALAC residuals.
mod adaptive_golomb {
    /// Ones in the prefix that announce an uncoded value.
    pub const ESCAPE_PREFIX: u32 = 9;
    /// The same prefix as a number of bits to skip.
    pub const ESCAPE_PREFIX_LENGTH: usize = 9;
    /// The running mean is a fixed-point number with this many fraction bits.
    pub const HISTORY_FRACTION_BITS: u32 = 9;
    /// Added to the mean before the logarithm that gives the Rice parameter.
    pub const PARAMETER_BIAS: u32 = 3;
    /// A value above this resets the running mean.
    pub const LARGE_VALUE: u32 = 0xffff;
    pub const HISTORY_AFTER_LARGE_VALUE: u32 = 0xffff;
    pub const ZERO_RUN_HISTORY_SHIFT: u32 = 2;
    /// A shifted mean below this switches to a coded run of zeros.
    pub const ZERO_RUN_HISTORY_LIMIT: u32 = 512;
    pub const ZERO_RUN_PARAMETER_ROUNDING: u32 = 16;
    pub const ZERO_RUN_PARAMETER_SHIFT: u32 = 6;
    pub const ZERO_RUN_PARAMETER_OFFSET: u32 = 24;
    /// Width of an uncoded run length.
    pub const ZERO_RUN_ESCAPE_BITS: u32 = 16;
    /// After a run this long the next value is coded without the zero-run bias.
    pub const LONGEST_ZERO_RUN: usize = 65535;
}


/// Apple Lossless decoder state.
struct AlacDecoder {
    rate: u32,
    channels: usize,
    frame_length: usize,
    bit_depth: u32,
    pb: u32,
    mb: u32,
    kb: u32,
    /// Output position of each element-order channel.
    map: [usize; ALAC_MAXIMUM_CHANNELS],
    /// Entropy-decoded residuals, then predictor output, per element channel.
    residual: [Vec<i32>; 2],
    mixed: [Vec<i32>; 2],
    shifted: Vec<u16>,
    /// Bits shifted out of the element decoded last (restored from `shifted`).
    mixed_shift: u32,
}

impl fmt::Debug for AlacDecoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlacDecoder")
            .field("rate", &self.rate)
            .field("channels", &self.channels)
            .field("frame_length", &self.frame_length)
            .field("bit_depth", &self.bit_depth)
            .finish_non_exhaustive()
    }
}

/// Per-channel predictor parameters of one ALAC element.
#[derive(Debug, Clone, Copy)]
struct AlacPredictor {
    mode: u32,
    shift: u32,
    pb_factor: u32,
    order: usize,
    coefficients: [i16; ALAC_MAXIMUM_COEFFICIENTS],
}

fn sign_of(x: i32) -> i32 {
    x.signum()
}

/// Reads one adaptive Golomb-Rice value: a unary prefix (escape after 9 ones) and a k-bit suffix.
fn golomb(bit_reader: &mut BitReader<'_>, m: u32, k: u32, escape_bits: u32) -> u32 {
    let prefix = (!bit_reader.peek(32)).leading_zeros();
    if prefix >= adaptive_golomb::ESCAPE_PREFIX {
        bit_reader.skip(adaptive_golomb::ESCAPE_PREFIX_LENGTH);
        return bit_reader.read(escape_bits);
    }
    bit_reader.skip(prefix as usize + 1);
    if k == 0 {
        return 0;
    }
    let v = bit_reader.peek(k);
    let base = prefix.wrapping_mul(m);
    if v >= 2 {
        bit_reader.skip(k as usize);
        base.wrapping_add(v - 1)
    } else {
        bit_reader.skip(k as usize - 1);
        base
    }
}

impl AlacDecoder {
    fn new(cookie: &[u8]) -> Result<Self, CodecError> {
        const BAD: CodecError = CodecError::Invalid("bad ALAC config");
        let frame_length = be_u32(cookie, alac_cookie::FRAME_LENGTH).ok_or(BAD)? as usize;
        let bit_depth = u32::from(*cookie.get(alac_cookie::BIT_DEPTH).ok_or(BAD)?);
        let pb = u32::from(*cookie.get(alac_cookie::HISTORY_MULTIPLIER).ok_or(BAD)?);
        let mb = u32::from(*cookie.get(alac_cookie::INITIAL_HISTORY).ok_or(BAD)?);
        let kb = u32::from(*cookie.get(alac_cookie::RICE_PARAMETER_LIMIT).ok_or(BAD)?);
        let channels = usize::from(*cookie.get(alac_cookie::CHANNELS).ok_or(BAD)?);
        let rate = be_u32(cookie, alac_cookie::SAMPLE_RATE).ok_or(BAD)?;
        if !(1..=ALAC_MAXIMUM_FRAME_LENGTH).contains(&frame_length)
            || !(1..=ALAC_MAXIMUM_CHANNELS).contains(&channels)
            || rate == 0
            || kb == 0
            || kb > ALAC_HIGHEST_RICE_PARAMETER_LIMIT
        {
            return Err(BAD);
        }
        if !matches!(bit_depth, 16 | 20 | 24 | 32) {
            return Err(CodecError::Unsupported("ALAC bit depth"));
        }
        let order: &[usize] = match channels {
            1 => &[0],
            2 => &[0, 1],
            3 => &[2, 0, 1],
            4 => &[2, 0, 1, 3],
            5 => &[2, 0, 1, 3, 4],
            6 => &[2, 0, 1, 4, 5, 3],
            7 => &[2, 0, 1, 4, 5, 6, 3],
            _ => &[2, 6, 7, 0, 1, 4, 5, 3],
        };
        let mut map = [0usize; ALAC_MAXIMUM_CHANNELS];
        map[..channels].copy_from_slice(order);
        Ok(Self {
            rate,
            channels,
            frame_length,
            bit_depth,
            pb,
            mb,
            kb,
            map,
            residual: [vec![0; frame_length], vec![0; frame_length]],
            mixed: [vec![0; frame_length], vec![0; frame_length]],
            shifted: vec![0; frame_length * 2],
            mixed_shift: 0,
        })
    }

    /// Adaptive Golomb-Rice residual decoder with zero-run mode.
    #[expect(
        clippy::many_single_char_names,
        reason = "names follow the reference algorithm's parameters"
    )]
    fn entropy_decode(
        &self,
        bit_reader: &mut BitReader<'_>,
        out: &mut [i32],
        pb: u32,
        sample_bits: u32,
    ) -> Result<(), CodecError> {
        let n = out.len();
        let wb = (1u32 << self.kb) - 1;
        let mut mean = self.mb;
        let mut zero_mode = 0u32;
        let mut c = 0usize;
        while c < n {
            let k = ((mean >> adaptive_golomb::HISTORY_FRACTION_BITS) + adaptive_golomb::PARAMETER_BIAS).ilog2().min(self.kb);
            let m = (1u32 << k) - 1;
            let v = golomb(bit_reader, m, k, sample_bits);
            let coded = v.wrapping_add(zero_mode);
            let magnitude = (coded.wrapping_add(1) >> 1) as i32;
            out[c] = if coded & 1 != 0 {
                magnitude.wrapping_neg()
            } else {
                magnitude
            };
            c += 1;
            mean = pb
                .wrapping_mul(coded)
                .wrapping_add(mean)
                .wrapping_sub(pb.wrapping_mul(mean) >> adaptive_golomb::HISTORY_FRACTION_BITS);
            if v > adaptive_golomb::LARGE_VALUE {
                mean = adaptive_golomb::HISTORY_AFTER_LARGE_VALUE;
            }
            zero_mode = 0;
            if (mean << adaptive_golomb::ZERO_RUN_HISTORY_SHIFT) < adaptive_golomb::ZERO_RUN_HISTORY_LIMIT && c < n {
                zero_mode = 1;
                let k = (mean.leading_zeros() + ((mean + adaptive_golomb::ZERO_RUN_PARAMETER_ROUNDING) >> adaptive_golomb::ZERO_RUN_PARAMETER_SHIFT)).saturating_sub(adaptive_golomb::ZERO_RUN_PARAMETER_OFFSET);
                let mz = ((1u32 << k) - 1) & wb;
                let run = golomb(bit_reader, mz, k, adaptive_golomb::ZERO_RUN_ESCAPE_BITS) as usize;
                if c + run > n {
                    return Err(CodecError::Invalid("ALAC zero run overflows the frame"));
                }
                out[c..c + run].fill(0);
                c += run;
                if run >= adaptive_golomb::LONGEST_ZERO_RUN {
                    zero_mode = 0;
                }
                mean = 0;
            }
            if bit_reader.remaining() == 0 && c < n {
                return Err(CodecError::Invalid("truncated ALAC frame"));
            }
        }
        Ok(())
    }

    fn decode(&mut self, packet: &[u8], out: &mut [f32]) -> Result<usize, CodecError> {
        let mut bit_reader = BitReader::new(packet);
        let bits = packet.len() * 8;
        let mut next = 0usize;
        let mut frames: Option<usize> = None;
        loop {
            if bit_reader.position() + ELEMENT_TYPE_LENGTH > bits {
                return Err(CodecError::Invalid("ALAC frame without END tag"));
            }
            match bit_reader.read(ELEMENT_TYPE_BITS) {
                tag @ (syntactic_element::SINGLE_CHANNEL | syntactic_element::CHANNEL_PAIR | syntactic_element::LOW_FREQUENCY) => {
                    let width = if tag == syntactic_element::CHANNEL_PAIR { 2 } else { 1 };
                    if next + width > self.channels {
                        return Err(CodecError::Invalid("too many ALAC channels"));
                    }
                    let n = self.decode_element(&mut bit_reader, width)?;
                    if frames.is_some_and(|f| f != n) {
                        return Err(CodecError::Invalid("ALAC elements disagree on length"));
                    }
                    frames = Some(n);
                    self.write_element(out, next, width, n);
                    next += width;
                }
                syntactic_element::DATA_STREAM => {
                    bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS);
                    let align = bit_reader.bit();
                    let mut count = bit_reader.read(data_stream_element::COUNT_BITS) as usize;
                    if count == data_stream_element::EXTENDED_COUNT {
                        count += bit_reader.read(data_stream_element::COUNT_EXTENSION_BITS) as usize;
                    }
                    if align {
                        bit_reader.align();
                    }
                    bit_reader.skip(8 * count);
                }
                syntactic_element::FILL => {
                    let mut count = bit_reader.read(fill_element::COUNT_BITS) as usize;
                    if count == fill_element::EXTENDED_COUNT {
                        count += bit_reader.read(fill_element::COUNT_EXTENSION_BITS) as usize;
                        count = count.saturating_sub(1);
                    }
                    bit_reader.skip(8 * count);
                }
                syntactic_element::END => break,
                _ => return Err(CodecError::Unsupported("ALAC element type")),
            }
            if bit_reader.position() > bits {
                return Err(CodecError::Invalid("truncated ALAC frame"));
            }
        }
        if next != self.channels {
            return Err(CodecError::Invalid("ALAC frame is missing channels"));
        }
        frames.ok_or(CodecError::Invalid("empty ALAC frame"))
    }

    /// Decodes one SCE/LFE (`width` 1) or CPE (`width` 2) into `mixed`/`shifted`; returns its length.
    #[expect(
        clippy::too_many_lines,
        reason = "the ALAC element syntax read in bitstream order"
    )]
    fn decode_element(
        &mut self,
        bit_reader: &mut BitReader<'_>,
        width: usize,
    ) -> Result<usize, CodecError> {
        bit_reader.skip(ELEMENT_INSTANCE_TAG_BITS);
        if bit_reader.read(alac_element_width::RESERVED_BITS) != 0 {
            return Err(CodecError::Invalid("ALAC element header"));
        }
        let partial = bit_reader.bit();
        let bytes_shifted = bit_reader.read(alac_element_width::SHIFTED_BYTES_BITS);
        let verbatim = bit_reader.bit();
        let n = if partial {
            bit_reader.read(alac_element_width::FRAME_LENGTH_BITS) as usize
        } else {
            self.frame_length
        };
        if n == 0 || n > self.frame_length || bytes_shifted == ALAC_INVALID_SHIFTED_BYTES {
            return Err(CodecError::Invalid("ALAC frame length"));
        }
        let shift = if verbatim { 0 } else { bytes_shifted * 8 };
        if verbatim {
            for i in 0..n {
                for c in 0..width {
                    self.mixed[c][i] = bit_reader.read_signed(self.bit_depth);
                }
            }
            self.shifted[..n * width].fill(0);
            self.mixed_shift = 0;
            return Ok(n);
        }
        let mix_bits = bit_reader.read(alac_element_width::MIX_SHIFT_BITS);
        let mix_result = i32::from(bit_reader.read(alac_element_width::MIX_WEIGHT_BITS) as u8 as i8);
        let mut predictions = [AlacPredictor {
            mode: 0,
            shift: 0,
            pb_factor: 0,
            order: 0,
            coefficients: [0; ALAC_MAXIMUM_COEFFICIENTS],
        }; 2];
        for p in predictions.iter_mut().take(width) {
            p.mode = bit_reader.read(alac_element_width::PREDICTOR_MODE_BITS);
            p.shift = bit_reader.read(alac_element_width::PREDICTOR_SHIFT_BITS);
            p.pb_factor = bit_reader.read(alac_element_width::HISTORY_FACTOR_BITS);
            p.order = bit_reader.read(alac_element_width::PREDICTOR_ORDER_BITS) as usize;
            for coefficient in p.coefficients.iter_mut().take(p.order) {
                *coefficient = bit_reader.read(alac_element_width::COEFFICIENT_BITS) as u16 as i16;
            }
        }
        if shift >= self.bit_depth || mix_bits >= 32 {
            return Err(CodecError::Invalid("ALAC shift out of range"));
        }
        let sample_bits = self.bit_depth - shift + width as u32 - 1;
        if sample_bits > 32 {
            return Err(CodecError::Unsupported("ALAC sample width"));
        }
        let shift_position = bit_reader.position();
        bit_reader.skip(shift as usize * width * n);
        for (c, p) in predictions.iter_mut().enumerate().take(width) {
            let mut residual = std::mem::take(&mut self.residual[c]);
            let result = self.entropy_decode(
                bit_reader,
                &mut residual[..n],
                self.pb * p.pb_factor / ALAC_HISTORY_FACTOR_DIVISOR,
                sample_bits,
            );
            if result.is_ok() {
                let destination = &mut self.mixed[c][..n];
                if p.mode == 0 {
                    predict(
                        &residual[..n],
                        destination,
                        &mut p.coefficients,
                        p.order,
                        sample_bits,
                        p.shift,
                    );
                } else {
                    let mut first = [0i16; ALAC_MAXIMUM_COEFFICIENTS];
                    predict(&residual[..n], destination, &mut first, ALAC_FIRST_DIFFERENCE_ORDER, sample_bits, 0);
                    residual[..n].copy_from_slice(destination);
                    predict(
                        &residual[..n],
                        destination,
                        &mut p.coefficients,
                        p.order,
                        sample_bits,
                        p.shift,
                    );
                }
            }
            self.residual[c] = residual;
            result?;
        }
        if shift > 0 {
            let end = bit_reader.position();
            bit_reader.set_position(shift_position);
            for v in &mut self.shifted[..n * width] {
                *v = bit_reader.read(shift) as u16;
            }
            bit_reader.set_position(end);
        } else {
            self.shifted[..n * width].fill(0);
        }
        if width == 2 && mix_result != 0 {
            let (u, v) = self.mixed.split_at_mut(1);
            for (l, r) in u[0][..n].iter_mut().zip(&mut v[0][..n]) {
                let left = l
                    .wrapping_add(*r)
                    .wrapping_sub(mix_result.wrapping_mul(*r) >> mix_bits);
                *r = left.wrapping_sub(*r);
                *l = left;
            }
        }
        // Keep the shift amount with the samples for write_element.
        self.mixed_shift = shift;
        Ok(n)
    }

    fn write_element(&self, out: &mut [f32], first: usize, width: usize, n: usize) {
        let scale = 1.0 / (1u64 << (self.bit_depth - 1)) as f32;
        let shift = self.mixed_shift;
        for c in 0..width {
            let position = self.map[first + c];
            for (i, frame) in out.chunks_exact_mut(self.channels).take(n).enumerate() {
                let s =
                    (self.mixed[c][i].wrapping_shl(shift)) | i32::from(self.shifted[i * width + c]);
                frame[position] = s as f32 * scale;
            }
        }
    }
}

/// ALAC adaptive FIR predictor: rebuilds samples from residuals, adapting `coefficients` by sign-LMS.
fn predict(
    residual: &[i32],
    out: &mut [i32],
    coefficients: &mut [i16; ALAC_MAXIMUM_COEFFICIENTS],
    order: usize,
    sample_bits: u32,
    denominator_shift: u32,
) {
    let n = residual.len().min(out.len());
    if n == 0 {
        return;
    }
    let up = 32 - sample_bits.clamp(1, 32);
    let wrap = |x: i32| x.wrapping_shl(up) >> up;
    out[0] = residual[0];
    if order == 0 {
        out[1..n].copy_from_slice(&residual[1..n]);
        return;
    }
    if order == ALAC_FIRST_DIFFERENCE_ORDER {
        for j in 1..n {
            out[j] = wrap(residual[j].wrapping_add(out[j - 1]));
        }
        return;
    }
    let half = if denominator_shift > 0 {
        1i32 << (denominator_shift - 1)
    } else {
        0
    };
    for j in 1..=order.min(n - 1) {
        out[j] = wrap(residual[j].wrapping_add(out[j - 1]));
    }
    for j in order + 1..n {
        let top = out[j - order - 1];
        let history = &out[j - order..j];
        let mut sum = 0i32;
        for (k, &coefficient) in coefficients[..order].iter().enumerate() {
            sum = sum.wrapping_add(
                i32::from(coefficient).wrapping_mul(history[order - 1 - k].wrapping_sub(top)),
            );
        }
        let residual_value = residual[j];
        let value = wrap(
            residual_value.wrapping_add(top)
                .wrapping_add(sum.wrapping_add(half) >> denominator_shift),
        );
        let sign = sign_of(residual_value);
        if sign != 0 {
            let mut error = residual_value;
            for k in (0..order).rev() {
                let difference = top.wrapping_sub(history[order - 1 - k]);
                let s = sign * sign_of(difference);
                coefficients[k] = coefficients[k].wrapping_sub(s as i16);
                error = error.wrapping_sub(
                    ((order - k) as i32).wrapping_mul(s.wrapping_mul(difference) >> denominator_shift),
                );
                if (sign > 0 && error <= 0) || (sign < 0 && error >= 0) {
                    break;
                }
            }
        }
        out[j] = value;
    }
}

// ---------------------------------------------------------------------------------------------
// Tables (ISO/IEC 14496-3 subpart 4)
// ---------------------------------------------------------------------------------------------

// Scalefactor band offsets per sampling-rate group (Tables 4.129 to 4.147).
const WINDOW_BAND_LONG_96: [u16; 42] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 64, 72, 80, 88, 96, 108, 120, 132,
    144, 156, 172, 188, 212, 240, 276, 320, 384, 448, 512, 576, 640, 704, 768, 832, 896, 960, 1024,
];
const WINDOW_BAND_SHORT_96: [u16; 13] = [0, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 92, 128];
const WINDOW_BAND_LONG_64: [u16; 48] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 64, 72, 80, 88, 100, 112, 124, 140,
    156, 172, 192, 216, 240, 268, 304, 344, 384, 424, 464, 504, 544, 584, 624, 664, 704, 744, 784,
    824, 864, 904, 944, 984, 1024,
];
const WINDOW_BAND_LONG_48: [u16; 50] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 80, 88, 96, 108, 120, 132, 144, 160,
    176, 196, 216, 240, 264, 292, 320, 352, 384, 416, 448, 480, 512, 544, 576, 608, 640, 672, 704,
    736, 768, 800, 832, 864, 896, 928, 1024,
];
const WINDOW_BAND_SHORT_48: [u16; 15] = [0, 4, 8, 12, 16, 20, 28, 36, 44, 56, 68, 80, 96, 112, 128];
const WINDOW_BAND_LONG_32: [u16; 52] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 80, 88, 96, 108, 120, 132, 144, 160,
    176, 196, 216, 240, 264, 292, 320, 352, 384, 416, 448, 480, 512, 544, 576, 608, 640, 672, 704,
    736, 768, 800, 832, 864, 896, 928, 960, 992, 1024,
];
const WINDOW_BAND_LONG_24: [u16; 48] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 52, 60, 68, 76, 84, 92, 100, 108, 116, 124, 136,
    148, 160, 172, 188, 204, 220, 240, 260, 284, 308, 336, 364, 396, 432, 468, 508, 552, 600, 652,
    704, 768, 832, 896, 960, 1024,
];
const WINDOW_BAND_SHORT_24: [u16; 16] = [
    0, 4, 8, 12, 16, 20, 24, 28, 36, 44, 52, 64, 76, 92, 108, 128,
];
const WINDOW_BAND_LONG_16: [u16; 44] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 100, 112, 124, 136, 148, 160, 172, 184, 196, 212,
    228, 244, 260, 280, 300, 320, 344, 368, 396, 424, 456, 492, 532, 572, 616, 664, 716, 772, 832,
    896, 960, 1024,
];
const WINDOW_BAND_SHORT_16: [u16; 16] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 60, 72, 88, 108, 128,
];
const WINDOW_BAND_LONG_8: [u16; 41] = [
    0, 12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 172, 188, 204, 220, 236, 252, 268,
    288, 308, 328, 348, 372, 396, 420, 448, 476, 508, 544, 580, 620, 664, 712, 764, 820, 880, 944,
    1024,
];
const WINDOW_BAND_SHORT_8: [u16; 16] = [
    0, 4, 8, 12, 16, 20, 24, 28, 36, 44, 52, 60, 72, 88, 108, 128,
];

// Huffman codebooks (Annex 4.A): one entry per symbol index, packed as (length << 24) | codeword.
const CODEBOOK1: [u32; 81] = [
    0x0b00_07f8,
    0x0900_01f1,
    0x0b00_07fd,
    0x0a00_03f5,
    0x0700_0068,
    0x0a00_03f0,
    0x0b00_07f7,
    0x0900_01ec,
    0x0b00_07f5,
    0x0a00_03f1,
    0x0700_0072,
    0x0a00_03f4,
    0x0700_0074,
    0x0500_0011,
    0x0700_0076,
    0x0900_01eb,
    0x0700_006c,
    0x0a00_03f6,
    0x0b00_07fc,
    0x0900_01e1,
    0x0b00_07f1,
    0x0900_01f0,
    0x0700_0061,
    0x0900_01f6,
    0x0b00_07f2,
    0x0900_01ea,
    0x0b00_07fb,
    0x0900_01f2,
    0x0700_0069,
    0x0900_01ed,
    0x0700_0077,
    0x0500_0017,
    0x0700_006f,
    0x0900_01e6,
    0x0700_0064,
    0x0900_01e5,
    0x0700_0067,
    0x0500_0015,
    0x0700_0062,
    0x0500_0012,
    0x0100_0000,
    0x0500_0014,
    0x0700_0065,
    0x0500_0016,
    0x0700_006d,
    0x0900_01e9,
    0x0700_0063,
    0x0900_01e4,
    0x0700_006b,
    0x0500_0013,
    0x0700_0071,
    0x0900_01e3,
    0x0700_0070,
    0x0900_01f3,
    0x0b00_07fe,
    0x0900_01e7,
    0x0b00_07f3,
    0x0900_01ef,
    0x0700_0060,
    0x0900_01ee,
    0x0b00_07f0,
    0x0900_01e2,
    0x0b00_07fa,
    0x0a00_03f3,
    0x0700_006a,
    0x0900_01e8,
    0x0700_0075,
    0x0500_0010,
    0x0700_0073,
    0x0900_01f4,
    0x0700_006e,
    0x0a00_03f7,
    0x0b00_07f6,
    0x0900_01e0,
    0x0b00_07f9,
    0x0a00_03f2,
    0x0700_0066,
    0x0900_01f5,
    0x0b00_07ff,
    0x0900_01f7,
    0x0b00_07f4,
];
const CODEBOOK2: [u32; 81] = [
    0x0900_01f3,
    0x0700_006f,
    0x0900_01fd,
    0x0800_00eb,
    0x0600_0023,
    0x0800_00ea,
    0x0900_01f7,
    0x0800_00e8,
    0x0900_01fa,
    0x0800_00f2,
    0x0600_002d,
    0x0700_0070,
    0x0600_0020,
    0x0500_0006,
    0x0600_002b,
    0x0700_006e,
    0x0600_0028,
    0x0800_00e9,
    0x0900_01f9,
    0x0700_0066,
    0x0800_00f8,
    0x0800_00e7,
    0x0600_001b,
    0x0800_00f1,
    0x0900_01f4,
    0x0700_006b,
    0x0900_01f5,
    0x0800_00ec,
    0x0600_002a,
    0x0700_006c,
    0x0600_002c,
    0x0500_000a,
    0x0600_0027,
    0x0700_0067,
    0x0600_001a,
    0x0800_00f5,
    0x0600_0024,
    0x0500_0008,
    0x0600_001f,
    0x0500_0009,
    0x0300_0000,
    0x0500_0007,
    0x0600_001d,
    0x0500_000b,
    0x0600_0030,
    0x0800_00ef,
    0x0600_001c,
    0x0700_0064,
    0x0600_001e,
    0x0500_000c,
    0x0600_0029,
    0x0800_00f3,
    0x0600_002f,
    0x0800_00f0,
    0x0900_01fc,
    0x0700_0071,
    0x0900_01f2,
    0x0800_00f4,
    0x0600_0021,
    0x0800_00e6,
    0x0800_00f7,
    0x0700_0068,
    0x0900_01f8,
    0x0800_00ee,
    0x0600_0022,
    0x0700_0065,
    0x0600_0031,
    0x0400_0002,
    0x0600_0026,
    0x0800_00ed,
    0x0600_0025,
    0x0700_006a,
    0x0900_01fb,
    0x0700_0072,
    0x0900_01fe,
    0x0700_0069,
    0x0600_002e,
    0x0800_00f6,
    0x0900_01ff,
    0x0700_006d,
    0x0900_01f6,
];
const CODEBOOK3: [u32; 81] = [
    0x0100_0000,
    0x0400_0009,
    0x0800_00ef,
    0x0400_000b,
    0x0500_0019,
    0x0800_00f0,
    0x0900_01eb,
    0x0900_01e6,
    0x0a00_03f2,
    0x0400_000a,
    0x0600_0035,
    0x0900_01ef,
    0x0600_0034,
    0x0600_0037,
    0x0900_01e9,
    0x0900_01ed,
    0x0900_01e7,
    0x0a00_03f3,
    0x0900_01ee,
    0x0a00_03ed,
    0x0d00_1ffa,
    0x0900_01ec,
    0x0900_01f2,
    0x0b00_07f9,
    0x0b00_07f8,
    0x0a00_03f8,
    0x0c00_0ff8,
    0x0400_0008,
    0x0600_0038,
    0x0a00_03f6,
    0x0600_0036,
    0x0700_0075,
    0x0a00_03f1,
    0x0a00_03eb,
    0x0a00_03ec,
    0x0c00_0ff4,
    0x0500_0018,
    0x0700_0076,
    0x0b00_07f4,
    0x0600_0039,
    0x0700_0074,
    0x0a00_03ef,
    0x0900_01f3,
    0x0900_01f4,
    0x0b00_07f6,
    0x0900_01e8,
    0x0a00_03ea,
    0x0d00_1ffc,
    0x0800_00f2,
    0x0900_01f1,
    0x0c00_0ffb,
    0x0a00_03f5,
    0x0b00_07f3,
    0x0c00_0ffc,
    0x0800_00ee,
    0x0a00_03f7,
    0x0f00_7ffe,
    0x0900_01f0,
    0x0b00_07f5,
    0x0f00_7ffd,
    0x0d00_1ffb,
    0x0e00_3ffa,
    0x1000_ffff,
    0x0800_00f1,
    0x0a00_03f0,
    0x0e00_3ffc,
    0x0900_01ea,
    0x0a00_03ee,
    0x0e00_3ffb,
    0x0c00_0ff6,
    0x0c00_0ffa,
    0x0f00_7ffc,
    0x0b00_07f2,
    0x0c00_0ff5,
    0x1000_fffe,
    0x0a00_03f4,
    0x0b00_07f7,
    0x0f00_7ffb,
    0x0c00_0ff7,
    0x0c00_0ff9,
    0x0f00_7ffa,
];
const CODEBOOK4: [u32; 81] = [
    0x0400_0007,
    0x0500_0016,
    0x0800_00f6,
    0x0500_0018,
    0x0400_0008,
    0x0800_00ef,
    0x0900_01ef,
    0x0800_00f3,
    0x0b00_07f8,
    0x0500_0019,
    0x0500_0017,
    0x0800_00ed,
    0x0500_0015,
    0x0400_0001,
    0x0800_00e2,
    0x0800_00f0,
    0x0700_0070,
    0x0a00_03f0,
    0x0900_01ee,
    0x0800_00f1,
    0x0b00_07fa,
    0x0800_00ee,
    0x0800_00e4,
    0x0a00_03f2,
    0x0b00_07f6,
    0x0a00_03ef,
    0x0b00_07fd,
    0x0400_0005,
    0x0500_0014,
    0x0800_00f2,
    0x0400_0009,
    0x0400_0004,
    0x0800_00e5,
    0x0800_00f4,
    0x0800_00e8,
    0x0a00_03f4,
    0x0400_0006,
    0x0400_0002,
    0x0800_00e7,
    0x0400_0003,
    0x0400_0000,
    0x0700_006b,
    0x0800_00e3,
    0x0700_0069,
    0x0900_01f3,
    0x0800_00eb,
    0x0800_00e6,
    0x0a00_03f6,
    0x0700_006e,
    0x0700_006a,
    0x0900_01f4,
    0x0a00_03ec,
    0x0900_01f0,
    0x0a00_03f9,
    0x0800_00f5,
    0x0800_00ec,
    0x0b00_07fb,
    0x0800_00ea,
    0x0700_006f,
    0x0a00_03f7,
    0x0b00_07f9,
    0x0a00_03f3,
    0x0c00_0fff,
    0x0800_00e9,
    0x0700_006d,
    0x0a00_03f8,
    0x0700_006c,
    0x0700_0068,
    0x0900_01f5,
    0x0a00_03ee,
    0x0900_01f2,
    0x0b00_07f4,
    0x0b00_07f7,
    0x0a00_03f1,
    0x0c00_0ffe,
    0x0a00_03ed,
    0x0900_01f1,
    0x0b00_07f5,
    0x0b00_07fe,
    0x0a00_03f5,
    0x0b00_07fc,
];
const CODEBOOK5: [u32; 81] = [
    0x0d00_1fff,
    0x0c00_0ff7,
    0x0b00_07f4,
    0x0b00_07e8,
    0x0a00_03f1,
    0x0b00_07ee,
    0x0b00_07f9,
    0x0c00_0ff8,
    0x0d00_1ffd,
    0x0c00_0ffd,
    0x0b00_07f1,
    0x0a00_03e8,
    0x0900_01e8,
    0x0800_00f0,
    0x0900_01ec,
    0x0a00_03ee,
    0x0b00_07f2,
    0x0c00_0ffa,
    0x0c00_0ff4,
    0x0a00_03ef,
    0x0900_01f2,
    0x0800_00e8,
    0x0700_0070,
    0x0800_00ec,
    0x0900_01f0,
    0x0a00_03ea,
    0x0b00_07f3,
    0x0b00_07eb,
    0x0900_01eb,
    0x0800_00ea,
    0x0500_001a,
    0x0400_0008,
    0x0500_0019,
    0x0800_00ee,
    0x0900_01ef,
    0x0b00_07ed,
    0x0a00_03f0,
    0x0800_00f2,
    0x0700_0073,
    0x0400_000b,
    0x0100_0000,
    0x0400_000a,
    0x0700_0071,
    0x0800_00f3,
    0x0b00_07e9,
    0x0b00_07ef,
    0x0900_01ee,
    0x0800_00ef,
    0x0500_0018,
    0x0400_0009,
    0x0500_001b,
    0x0800_00eb,
    0x0900_01e9,
    0x0b00_07ec,
    0x0b00_07f6,
    0x0a00_03eb,
    0x0900_01f3,
    0x0800_00ed,
    0x0700_0072,
    0x0800_00e9,
    0x0900_01f1,
    0x0a00_03ed,
    0x0b00_07f7,
    0x0c00_0ff6,
    0x0b00_07f0,
    0x0a00_03e9,
    0x0900_01ed,
    0x0800_00f1,
    0x0900_01ea,
    0x0a00_03ec,
    0x0b00_07f8,
    0x0c00_0ff9,
    0x0d00_1ffc,
    0x0c00_0ffc,
    0x0c00_0ff5,
    0x0b00_07ea,
    0x0a00_03f3,
    0x0a00_03f2,
    0x0b00_07f5,
    0x0c00_0ffb,
    0x0d00_1ffe,
];
const CODEBOOK6: [u32; 81] = [
    0x0b00_07fe,
    0x0a00_03fd,
    0x0900_01f1,
    0x0900_01eb,
    0x0900_01f4,
    0x0900_01ea,
    0x0900_01f0,
    0x0a00_03fc,
    0x0b00_07fd,
    0x0a00_03f6,
    0x0900_01e5,
    0x0800_00ea,
    0x0700_006c,
    0x0700_0071,
    0x0700_0068,
    0x0800_00f0,
    0x0900_01e6,
    0x0a00_03f7,
    0x0900_01f3,
    0x0800_00ef,
    0x0600_0032,
    0x0600_0027,
    0x0600_0028,
    0x0600_0026,
    0x0600_0031,
    0x0800_00eb,
    0x0900_01f7,
    0x0900_01e8,
    0x0700_006f,
    0x0600_002e,
    0x0400_0008,
    0x0400_0004,
    0x0400_0006,
    0x0600_0029,
    0x0700_006b,
    0x0900_01ee,
    0x0900_01ef,
    0x0700_0072,
    0x0600_002d,
    0x0400_0002,
    0x0400_0000,
    0x0400_0003,
    0x0600_002f,
    0x0700_0073,
    0x0900_01fa,
    0x0900_01e7,
    0x0700_006e,
    0x0600_002b,
    0x0400_0007,
    0x0400_0001,
    0x0400_0005,
    0x0600_002c,
    0x0700_006d,
    0x0900_01ec,
    0x0900_01f9,
    0x0800_00ee,
    0x0600_0030,
    0x0600_0024,
    0x0600_002a,
    0x0600_0025,
    0x0600_0033,
    0x0800_00ec,
    0x0900_01f2,
    0x0a00_03f8,
    0x0900_01e4,
    0x0800_00ed,
    0x0700_006a,
    0x0700_0070,
    0x0700_0069,
    0x0700_0074,
    0x0800_00f1,
    0x0a00_03fa,
    0x0b00_07ff,
    0x0a00_03f9,
    0x0900_01f6,
    0x0900_01ed,
    0x0900_01f8,
    0x0900_01e9,
    0x0900_01f5,
    0x0a00_03fb,
    0x0b00_07fc,
];
const CODEBOOK7: [u32; 64] = [
    0x0100_0000,
    0x0300_0005,
    0x0600_0037,
    0x0700_0074,
    0x0800_00f2,
    0x0900_01eb,
    0x0a00_03ed,
    0x0b00_07f7,
    0x0300_0004,
    0x0400_000c,
    0x0600_0035,
    0x0700_0071,
    0x0800_00ec,
    0x0800_00ee,
    0x0900_01ee,
    0x0900_01f5,
    0x0600_0036,
    0x0600_0034,
    0x0700_0072,
    0x0800_00ea,
    0x0800_00f1,
    0x0900_01e9,
    0x0900_01f3,
    0x0a00_03f5,
    0x0700_0073,
    0x0700_0070,
    0x0800_00eb,
    0x0800_00f0,
    0x0900_01f1,
    0x0900_01f0,
    0x0a00_03ec,
    0x0a00_03fa,
    0x0800_00f3,
    0x0800_00ed,
    0x0900_01e8,
    0x0900_01ef,
    0x0a00_03ef,
    0x0a00_03f1,
    0x0a00_03f9,
    0x0b00_07fb,
    0x0900_01ed,
    0x0800_00ef,
    0x0900_01ea,
    0x0900_01f2,
    0x0a00_03f3,
    0x0a00_03f8,
    0x0b00_07f9,
    0x0b00_07fc,
    0x0a00_03ee,
    0x0900_01ec,
    0x0900_01f4,
    0x0a00_03f4,
    0x0a00_03f7,
    0x0b00_07f8,
    0x0c00_0ffd,
    0x0c00_0ffe,
    0x0b00_07f6,
    0x0a00_03f0,
    0x0a00_03f2,
    0x0a00_03f6,
    0x0b00_07fa,
    0x0b00_07fd,
    0x0c00_0ffc,
    0x0c00_0fff,
];
const CODEBOOK8: [u32; 64] = [
    0x0500_000e,
    0x0400_0005,
    0x0500_0010,
    0x0600_0030,
    0x0700_006f,
    0x0800_00f1,
    0x0900_01fa,
    0x0a00_03fe,
    0x0400_0003,
    0x0300_0000,
    0x0400_0004,
    0x0500_0012,
    0x0600_002c,
    0x0700_006a,
    0x0700_0075,
    0x0800_00f8,
    0x0500_000f,
    0x0400_0002,
    0x0400_0006,
    0x0500_0014,
    0x0600_002e,
    0x0700_0069,
    0x0700_0072,
    0x0800_00f5,
    0x0600_002f,
    0x0500_0011,
    0x0500_0013,
    0x0600_002a,
    0x0600_0032,
    0x0700_006c,
    0x0800_00ec,
    0x0800_00fa,
    0x0700_0071,
    0x0600_002b,
    0x0600_002d,
    0x0600_0031,
    0x0700_006d,
    0x0700_0070,
    0x0800_00f2,
    0x0900_01f9,
    0x0800_00ef,
    0x0700_0068,
    0x0600_0033,
    0x0700_006b,
    0x0700_006e,
    0x0800_00ee,
    0x0800_00f9,
    0x0a00_03fc,
    0x0900_01f8,
    0x0700_0074,
    0x0700_0073,
    0x0800_00ed,
    0x0800_00f0,
    0x0800_00f6,
    0x0900_01f6,
    0x0900_01fd,
    0x0a00_03fd,
    0x0800_00f3,
    0x0800_00f4,
    0x0800_00f7,
    0x0900_01f7,
    0x0900_01fb,
    0x0900_01fc,
    0x0a00_03ff,
];
const CODEBOOK9: [u32; 169] = [
    0x0100_0000,
    0x0300_0005,
    0x0600_0037,
    0x0800_00e7,
    0x0900_01de,
    0x0a00_03ce,
    0x0a00_03d9,
    0x0b00_07c8,
    0x0b00_07cd,
    0x0c00_0fc8,
    0x0c00_0fdd,
    0x0d00_1fe4,
    0x0d00_1fec,
    0x0300_0004,
    0x0400_000c,
    0x0600_0035,
    0x0700_0072,
    0x0800_00ea,
    0x0800_00ed,
    0x0900_01e2,
    0x0a00_03d1,
    0x0a00_03d3,
    0x0a00_03e0,
    0x0b00_07d8,
    0x0c00_0fcf,
    0x0c00_0fd5,
    0x0600_0036,
    0x0600_0034,
    0x0700_0071,
    0x0800_00e8,
    0x0800_00ec,
    0x0900_01e1,
    0x0a00_03cf,
    0x0a00_03dd,
    0x0a00_03db,
    0x0b00_07d0,
    0x0c00_0fc7,
    0x0c00_0fd4,
    0x0c00_0fe4,
    0x0800_00e6,
    0x0700_0070,
    0x0800_00e9,
    0x0900_01dd,
    0x0900_01e3,
    0x0a00_03d2,
    0x0a00_03dc,
    0x0b00_07cc,
    0x0b00_07ca,
    0x0b00_07de,
    0x0c00_0fd8,
    0x0c00_0fea,
    0x0d00_1fdb,
    0x0900_01df,
    0x0800_00eb,
    0x0900_01dc,
    0x0900_01e6,
    0x0a00_03d5,
    0x0a00_03de,
    0x0b00_07cb,
    0x0b00_07dd,
    0x0b00_07dc,
    0x0c00_0fcd,
    0x0c00_0fe2,
    0x0c00_0fe7,
    0x0d00_1fe1,
    0x0a00_03d0,
    0x0900_01e0,
    0x0900_01e4,
    0x0a00_03d6,
    0x0b00_07c5,
    0x0b00_07d1,
    0x0b00_07db,
    0x0c00_0fd2,
    0x0b00_07e0,
    0x0c00_0fd9,
    0x0c00_0feb,
    0x0d00_1fe3,
    0x0d00_1fe9,
    0x0b00_07c4,
    0x0900_01e5,
    0x0a00_03d7,
    0x0b00_07c6,
    0x0b00_07cf,
    0x0b00_07da,
    0x0c00_0fcb,
    0x0c00_0fda,
    0x0c00_0fe3,
    0x0c00_0fe9,
    0x0d00_1fe6,
    0x0d00_1ff3,
    0x0d00_1ff7,
    0x0b00_07d3,
    0x0a00_03d8,
    0x0a00_03e1,
    0x0b00_07d4,
    0x0b00_07d9,
    0x0c00_0fd3,
    0x0c00_0fde,
    0x0d00_1fdd,
    0x0d00_1fd9,
    0x0d00_1fe2,
    0x0d00_1fea,
    0x0d00_1ff1,
    0x0d00_1ff6,
    0x0b00_07d2,
    0x0a00_03d4,
    0x0a00_03da,
    0x0b00_07c7,
    0x0b00_07d7,
    0x0b00_07e2,
    0x0c00_0fce,
    0x0c00_0fdb,
    0x0d00_1fd8,
    0x0d00_1fee,
    0x0e00_3ff0,
    0x0d00_1ff4,
    0x0e00_3ff2,
    0x0b00_07e1,
    0x0a00_03df,
    0x0b00_07c9,
    0x0b00_07d6,
    0x0c00_0fca,
    0x0c00_0fd0,
    0x0c00_0fe5,
    0x0c00_0fe6,
    0x0d00_1feb,
    0x0d00_1fef,
    0x0e00_3ff3,
    0x0e00_3ff4,
    0x0e00_3ff5,
    0x0c00_0fe0,
    0x0b00_07ce,
    0x0b00_07d5,
    0x0c00_0fc6,
    0x0c00_0fd1,
    0x0c00_0fe1,
    0x0d00_1fe0,
    0x0d00_1fe8,
    0x0d00_1ff0,
    0x0e00_3ff1,
    0x0e00_3ff8,
    0x0e00_3ff6,
    0x0f00_7ffc,
    0x0c00_0fe8,
    0x0b00_07df,
    0x0c00_0fc9,
    0x0c00_0fd7,
    0x0c00_0fdc,
    0x0d00_1fdc,
    0x0d00_1fdf,
    0x0d00_1fed,
    0x0d00_1ff5,
    0x0e00_3ff9,
    0x0e00_3ffb,
    0x0f00_7ffd,
    0x0f00_7ffe,
    0x0d00_1fe7,
    0x0c00_0fcc,
    0x0c00_0fd6,
    0x0c00_0fdf,
    0x0d00_1fde,
    0x0d00_1fda,
    0x0d00_1fe5,
    0x0d00_1ff2,
    0x0e00_3ffa,
    0x0e00_3ff7,
    0x0e00_3ffc,
    0x0e00_3ffd,
    0x0f00_7fff,
];
const CODEBOOK10: [u32; 169] = [
    0x0600_0022,
    0x0500_0008,
    0x0600_001d,
    0x0600_0026,
    0x0700_005f,
    0x0800_00d3,
    0x0900_01cf,
    0x0a00_03d0,
    0x0a00_03d7,
    0x0a00_03ed,
    0x0b00_07f0,
    0x0b00_07f6,
    0x0c00_0ffd,
    0x0500_0007,
    0x0400_0000,
    0x0400_0001,
    0x0500_0009,
    0x0600_0020,
    0x0700_0054,
    0x0700_0060,
    0x0800_00d5,
    0x0800_00dc,
    0x0900_01d4,
    0x0a00_03cd,
    0x0a00_03de,
    0x0b00_07e7,
    0x0600_001c,
    0x0400_0002,
    0x0500_0006,
    0x0500_000c,
    0x0600_001e,
    0x0600_0028,
    0x0700_005b,
    0x0800_00cd,
    0x0800_00d9,
    0x0900_01ce,
    0x0900_01dc,
    0x0a00_03d9,
    0x0a00_03f1,
    0x0600_0025,
    0x0500_000b,
    0x0500_000a,
    0x0500_000d,
    0x0600_0024,
    0x0700_0057,
    0x0700_0061,
    0x0800_00cc,
    0x0800_00dd,
    0x0900_01cc,
    0x0900_01de,
    0x0a00_03d3,
    0x0a00_03e7,
    0x0700_005d,
    0x0600_0021,
    0x0600_001f,
    0x0600_0023,
    0x0600_0027,
    0x0700_0059,
    0x0700_0064,
    0x0800_00d8,
    0x0800_00df,
    0x0900_01d2,
    0x0900_01e2,
    0x0a00_03dd,
    0x0a00_03ee,
    0x0800_00d1,
    0x0700_0055,
    0x0600_0029,
    0x0700_0056,
    0x0700_0058,
    0x0700_0062,
    0x0800_00ce,
    0x0800_00e0,
    0x0800_00e2,
    0x0900_01da,
    0x0a00_03d4,
    0x0a00_03e3,
    0x0b00_07eb,
    0x0900_01c9,
    0x0700_005e,
    0x0700_005a,
    0x0700_005c,
    0x0700_0063,
    0x0800_00ca,
    0x0800_00da,
    0x0900_01c7,
    0x0900_01ca,
    0x0900_01e0,
    0x0a00_03db,
    0x0a00_03e8,
    0x0b00_07ec,
    0x0900_01e3,
    0x0800_00d2,
    0x0800_00cb,
    0x0800_00d0,
    0x0800_00d7,
    0x0800_00db,
    0x0900_01c6,
    0x0900_01d5,
    0x0900_01d8,
    0x0a00_03ca,
    0x0a00_03da,
    0x0b00_07ea,
    0x0b00_07f1,
    0x0900_01e1,
    0x0800_00d4,
    0x0800_00cf,
    0x0800_00d6,
    0x0800_00de,
    0x0800_00e1,
    0x0900_01d0,
    0x0900_01d6,
    0x0a00_03d1,
    0x0a00_03d5,
    0x0a00_03f2,
    0x0b00_07ee,
    0x0b00_07fb,
    0x0a00_03e9,
    0x0900_01cd,
    0x0900_01c8,
    0x0900_01cb,
    0x0900_01d1,
    0x0900_01d7,
    0x0900_01df,
    0x0a00_03cf,
    0x0a00_03e0,
    0x0a00_03ef,
    0x0b00_07e6,
    0x0b00_07f8,
    0x0c00_0ffa,
    0x0a00_03eb,
    0x0900_01dd,
    0x0900_01d3,
    0x0900_01d9,
    0x0900_01db,
    0x0a00_03d2,
    0x0a00_03cc,
    0x0a00_03dc,
    0x0a00_03ea,
    0x0b00_07ed,
    0x0b00_07f3,
    0x0b00_07f9,
    0x0c00_0ff9,
    0x0b00_07f2,
    0x0a00_03ce,
    0x0900_01e4,
    0x0a00_03cb,
    0x0a00_03d8,
    0x0a00_03d6,
    0x0a00_03e2,
    0x0a00_03e5,
    0x0b00_07e8,
    0x0b00_07f4,
    0x0b00_07f5,
    0x0b00_07f7,
    0x0c00_0ffb,
    0x0b00_07fa,
    0x0a00_03ec,
    0x0a00_03df,
    0x0a00_03e1,
    0x0a00_03e4,
    0x0a00_03e6,
    0x0a00_03f0,
    0x0b00_07e9,
    0x0b00_07ef,
    0x0c00_0ff8,
    0x0c00_0ffe,
    0x0c00_0ffc,
    0x0c00_0fff,
];
const CODEBOOK11: [u32; 289] = [
    0x0400_0000,
    0x0500_0006,
    0x0600_0019,
    0x0700_003d,
    0x0800_009c,
    0x0800_00c6,
    0x0900_01a7,
    0x0a00_0390,
    0x0a00_03c2,
    0x0a00_03df,
    0x0b00_07e6,
    0x0b00_07f3,
    0x0c00_0ffb,
    0x0b00_07ec,
    0x0c00_0ffa,
    0x0c00_0ffe,
    0x0a00_038e,
    0x0500_0005,
    0x0400_0001,
    0x0500_0008,
    0x0600_0014,
    0x0700_0037,
    0x0700_0042,
    0x0800_0092,
    0x0800_00af,
    0x0900_0191,
    0x0900_01a5,
    0x0900_01b5,
    0x0a00_039e,
    0x0a00_03c0,
    0x0a00_03a2,
    0x0a00_03cd,
    0x0b00_07d6,
    0x0800_00ae,
    0x0600_0017,
    0x0500_0007,
    0x0500_0009,
    0x0600_0018,
    0x0700_0039,
    0x0700_0040,
    0x0800_008e,
    0x0800_00a3,
    0x0800_00b8,
    0x0900_0199,
    0x0900_01ac,
    0x0900_01c1,
    0x0a00_03b1,
    0x0a00_0396,
    0x0a00_03be,
    0x0a00_03ca,
    0x0800_009d,
    0x0700_003c,
    0x0600_0015,
    0x0600_0016,
    0x0600_001a,
    0x0700_003b,
    0x0700_0044,
    0x0800_0091,
    0x0800_00a5,
    0x0800_00be,
    0x0900_0196,
    0x0900_01ae,
    0x0900_01b9,
    0x0a00_03a1,
    0x0a00_0391,
    0x0a00_03a5,
    0x0a00_03d5,
    0x0800_0094,
    0x0800_009a,
    0x0700_0036,
    0x0700_0038,
    0x0700_003a,
    0x0700_0041,
    0x0800_008c,
    0x0800_009b,
    0x0800_00b0,
    0x0800_00c3,
    0x0900_019e,
    0x0900_01ab,
    0x0900_01bc,
    0x0a00_039f,
    0x0a00_038f,
    0x0a00_03a9,
    0x0a00_03cf,
    0x0800_0093,
    0x0800_00bf,
    0x0700_003e,
    0x0700_003f,
    0x0700_0043,
    0x0700_0045,
    0x0800_009e,
    0x0800_00a7,
    0x0800_00b9,
    0x0900_0194,
    0x0900_01a2,
    0x0900_01ba,
    0x0900_01c3,
    0x0a00_03a6,
    0x0a00_03a7,
    0x0a00_03bb,
    0x0a00_03d4,
    0x0800_009f,
    0x0900_01a0,
    0x0800_008f,
    0x0800_008d,
    0x0800_0090,
    0x0800_0098,
    0x0800_00a6,
    0x0800_00b6,
    0x0800_00c4,
    0x0900_019f,
    0x0900_01af,
    0x0900_01bf,
    0x0a00_0399,
    0x0a00_03bf,
    0x0a00_03b4,
    0x0a00_03c9,
    0x0a00_03e7,
    0x0800_00a8,
    0x0900_01b6,
    0x0800_00ab,
    0x0800_00a4,
    0x0800_00aa,
    0x0800_00b2,
    0x0800_00c2,
    0x0800_00c5,
    0x0900_0198,
    0x0900_01a4,
    0x0900_01b8,
    0x0a00_038c,
    0x0a00_03a4,
    0x0a00_03c4,
    0x0a00_03c6,
    0x0a00_03dd,
    0x0a00_03e8,
    0x0800_00ad,
    0x0a00_03af,
    0x0900_0192,
    0x0800_00bd,
    0x0800_00bc,
    0x0900_018e,
    0x0900_0197,
    0x0900_019a,
    0x0900_01a3,
    0x0900_01b1,
    0x0a00_038d,
    0x0a00_0398,
    0x0a00_03b7,
    0x0a00_03d3,
    0x0a00_03d1,
    0x0a00_03db,
    0x0b00_07dd,
    0x0800_00b4,
    0x0a00_03de,
    0x0900_01a9,
    0x0900_019b,
    0x0900_019c,
    0x0900_01a1,
    0x0900_01aa,
    0x0900_01ad,
    0x0900_01b3,
    0x0a00_038b,
    0x0a00_03b2,
    0x0a00_03b8,
    0x0a00_03ce,
    0x0a00_03e1,
    0x0a00_03e0,
    0x0b00_07d2,
    0x0b00_07e5,
    0x0800_00b7,
    0x0b00_07e3,
    0x0900_01bb,
    0x0900_01a8,
    0x0900_01a6,
    0x0900_01b0,
    0x0900_01b2,
    0x0900_01b7,
    0x0a00_039b,
    0x0a00_039a,
    0x0a00_03ba,
    0x0a00_03b5,
    0x0a00_03d6,
    0x0b00_07d7,
    0x0a00_03e4,
    0x0b00_07d8,
    0x0b00_07ea,
    0x0800_00ba,
    0x0b00_07e8,
    0x0a00_03a0,
    0x0900_01bd,
    0x0900_01b4,
    0x0a00_038a,
    0x0900_01c4,
    0x0a00_0392,
    0x0a00_03aa,
    0x0a00_03b0,
    0x0a00_03bc,
    0x0a00_03d7,
    0x0b00_07d4,
    0x0b00_07dc,
    0x0b00_07db,
    0x0b00_07d5,
    0x0b00_07f0,
    0x0800_00c1,
    0x0b00_07fb,
    0x0a00_03c8,
    0x0a00_03a3,
    0x0a00_0395,
    0x0a00_039d,
    0x0a00_03ac,
    0x0a00_03ae,
    0x0a00_03c5,
    0x0a00_03d8,
    0x0a00_03e2,
    0x0a00_03e6,
    0x0b00_07e4,
    0x0b00_07e7,
    0x0b00_07e0,
    0x0b00_07e9,
    0x0b00_07f7,
    0x0900_0190,
    0x0b00_07f2,
    0x0a00_0393,
    0x0900_01be,
    0x0900_01c0,
    0x0a00_0394,
    0x0a00_0397,
    0x0a00_03ad,
    0x0a00_03c3,
    0x0a00_03c1,
    0x0a00_03d2,
    0x0b00_07da,
    0x0b00_07d9,
    0x0b00_07df,
    0x0b00_07eb,
    0x0b00_07f4,
    0x0b00_07fa,
    0x0900_0195,
    0x0b00_07f8,
    0x0a00_03bd,
    0x0a00_039c,
    0x0a00_03ab,
    0x0a00_03a8,
    0x0a00_03b3,
    0x0a00_03b9,
    0x0a00_03d0,
    0x0a00_03e3,
    0x0a00_03e5,
    0x0b00_07e2,
    0x0b00_07de,
    0x0b00_07ed,
    0x0b00_07f1,
    0x0b00_07f9,
    0x0b00_07fc,
    0x0900_0193,
    0x0c00_0ffd,
    0x0a00_03dc,
    0x0a00_03b6,
    0x0a00_03c7,
    0x0a00_03cc,
    0x0a00_03cb,
    0x0a00_03d9,
    0x0a00_03da,
    0x0b00_07d3,
    0x0b00_07e1,
    0x0b00_07ee,
    0x0b00_07ef,
    0x0b00_07f5,
    0x0b00_07f6,
    0x0c00_0ffc,
    0x0c00_0fff,
    0x0900_019d,
    0x0900_01c2,
    0x0800_00b5,
    0x0800_00a1,
    0x0800_0096,
    0x0800_0097,
    0x0800_0095,
    0x0800_0099,
    0x0800_00a0,
    0x0800_00a2,
    0x0800_00ac,
    0x0800_00a9,
    0x0800_00b1,
    0x0800_00b3,
    0x0800_00bb,
    0x0800_00c0,
    0x0900_018f,
    0x0500_0004,
];
const CODEBOOK_SCALEFACTOR: [u32; 121] = [
    0x1203_ffe8,
    0x1203_ffe6,
    0x1203_ffe7,
    0x1203_ffe5,
    0x1307_fff5,
    0x1307_fff1,
    0x1307_ffed,
    0x1307_fff6,
    0x1307_ffee,
    0x1307_ffef,
    0x1307_fff0,
    0x1307_fffc,
    0x1307_fffd,
    0x1307_ffff,
    0x1307_fffe,
    0x1307_fff7,
    0x1307_fff8,
    0x1307_fffb,
    0x1307_fff9,
    0x1203_ffe4,
    0x1307_fffa,
    0x1203_ffe3,
    0x1101_ffef,
    0x1101_fff0,
    0x1000_fff5,
    0x1101_ffee,
    0x1000_fff2,
    0x1000_fff3,
    0x1000_fff4,
    0x1000_fff1,
    0x0f00_7ff6,
    0x0f00_7ff7,
    0x0e00_3ff9,
    0x0e00_3ff5,
    0x0e00_3ff7,
    0x0e00_3ff3,
    0x0e00_3ff6,
    0x0e00_3ff2,
    0x0d00_1ff7,
    0x0d00_1ff5,
    0x0c00_0ff9,
    0x0c00_0ff7,
    0x0c00_0ff6,
    0x0b00_07f9,
    0x0c00_0ff4,
    0x0b00_07f8,
    0x0a00_03f9,
    0x0a00_03f7,
    0x0a00_03f5,
    0x0900_01f8,
    0x0900_01f7,
    0x0800_00fa,
    0x0800_00f8,
    0x0800_00f6,
    0x0700_0079,
    0x0600_003a,
    0x0600_0038,
    0x0500_001a,
    0x0400_000b,
    0x0300_0004,
    0x0100_0000,
    0x0400_000a,
    0x0400_000c,
    0x0500_001b,
    0x0600_0039,
    0x0600_003b,
    0x0700_0078,
    0x0700_007a,
    0x0800_00f7,
    0x0800_00f9,
    0x0900_01f6,
    0x0900_01f9,
    0x0a00_03f4,
    0x0a00_03f6,
    0x0a00_03f8,
    0x0b00_07f5,
    0x0b00_07f4,
    0x0b00_07f6,
    0x0b00_07f7,
    0x0c00_0ff5,
    0x0c00_0ff8,
    0x0d00_1ff4,
    0x0d00_1ff6,
    0x0d00_1ff8,
    0x0e00_3ff8,
    0x0e00_3ff4,
    0x1000_fff0,
    0x0f00_7ff4,
    0x1000_fff6,
    0x0f00_7ff5,
    0x1203_ffe2,
    0x1307_ffd9,
    0x1307_ffda,
    0x1307_ffdb,
    0x1307_ffdc,
    0x1307_ffdd,
    0x1307_ffde,
    0x1307_ffd8,
    0x1307_ffd2,
    0x1307_ffd3,
    0x1307_ffd4,
    0x1307_ffd5,
    0x1307_ffd6,
    0x1307_fff2,
    0x1307_ffdf,
    0x1307_ffe7,
    0x1307_ffe8,
    0x1307_ffe9,
    0x1307_ffea,
    0x1307_ffeb,
    0x1307_ffe6,
    0x1307_ffe0,
    0x1307_ffe1,
    0x1307_ffe2,
    0x1307_ffe3,
    0x1307_ffe4,
    0x1307_ffe5,
    0x1307_ffd7,
    0x1307_ffec,
    0x1307_fff4,
    0x1307_fff3,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imdct_matches_direct_formula() {
        for m in [128usize, 1024] {
            let imdct = Imdct::new(m, 1.0);
            let x: Vec<f32> = (0..m)
                .map(|k| ((k * 7919 % 113) as f32 - 56.0) / 17.0)
                .collect();
            let mut y = vec![0.0f32; 2 * m];
            let mut buffer = vec![[0.0f32; 2]; m / 2];
            let mut u = vec![0.0f32; m];
            imdct.run(&x, &mut y, &mut buffer, &mut u);
            let n = 2 * m;
            let n0 = f64::midpoint(m as f64, 1.0);
            let mut worst = 0.0f64;
            for (i, &yi) in y.iter().enumerate() {
                let direct: f64 = x
                    .iter()
                    .enumerate()
                    .map(|(k, &xk)| {
                        f64::from(xk)
                            * (2.0 * std::f64::consts::PI / n as f64
                                * (i as f64 + n0)
                                * (k as f64 + 0.5))
                                .cos()
                    })
                    .sum();
                worst = worst.max((direct - f64::from(yi)).abs());
            }
            assert!(worst < 1e-3 * m as f64 / 128.0, "m={m} worst={worst}");
        }
    }

    #[test]
    fn huffman_tables_are_complete() {
        let t = aac_tables();
        // The scalefactor book codes a zero delta (index 60) as the single bit 0.
        assert_eq!(CODEBOOK_SCALEFACTOR[60], 1 << 24);
        for book in &t.huffman {
            assert!(book.table.iter().take(1 << book.root_bits).all(|&e| e != 0));
        }
    }

    #[test]
    fn windows_satisfy_princen_bradley() {
        let t = aac_tables();
        for w in t.long.iter().chain(&t.short) {
            let half = w.len() / 2;
            for n in 0..half {
                let s = w[n] * w[n] + w[n + half] * w[n + half];
                assert!((s - 1.0).abs() < 1e-5);
            }
        }
    }
}
