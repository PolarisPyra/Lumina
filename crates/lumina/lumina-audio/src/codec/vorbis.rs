//! Ogg Vorbis decoder: a Vorbis I stream in an Ogg container (RFC 3533).
//!
//! Opening indexes the whole file: every Ogg page is CRC-checked, packets are reassembled
//! across pages, the three Vorbis headers are parsed, and the block size of every audio
//! packet is read from its mode number. That yields the exact PCM timeline without decoding,
//! so seeking is a binary search over packets plus one packet of pre-roll for the overlap.
//!
//! Gapless trimming reads the granule positions exactly as ffmpeg does, so the frame count
//! matches `ffmpeg -f f32le`: the first audio page's granule anchors the timeline, and the
//! final (end-of-stream) page's granule drops the encoder padding from the last packet.
//! Like ffmpeg, nothing is dropped at the start, and a stream with a single audio page keeps
//! its padding.
//!
//! The decoder follows the Vorbis I specification: Huffman codebooks with vector quantisation,
//! floor types 0 and 1, residue types 0, 1 and 2, channel coupling, and block switching with
//! overlap-add. The inverse MDCT runs through an N/4-point complex FFT.
#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    reason = "bit-level codec arithmetic: field widths bound every narrowing cast"
)]
#![expect(
    clippy::many_single_char_names,
    reason = "DSP code keeps the specification's single-letter names (n, m, x, y, p, q, w)"
)]

use std::f64::consts::PI;
use std::fmt;
use std::sync::OnceLock;

use super::{CodecError, PcmSource};

/// Bits looked up at once by the Huffman fast table.
const FAST_BITS: u32 = 10;
/// Fast-table marker for "codeword longer than the table, or invalid".
const NO_CODE: u32 = u32::MAX;
/// Upper bound on vector-quantisation table floats per stream (64 MiB), against hostile headers.
const MAX_VQ_FLOATS: usize = 1 << 24;
/// Bit position of the codeword length in a fast-table entry; the entry number is below it.
const FAST_LENGTH_SHIFT: u32 = 24;
const FAST_ENTRY_MASK: u32 = 0x00ff_ffff;
/// Longest codeword of a Vorbis codebook, in bits.
const MAXIMUM_CODEWORD_LENGTH: u32 = 32;

/// Byte offsets and flags of an Ogg page header (RFC 3533 section 6).
mod page_header {
    pub const VERSION: usize = 4;
    pub const FLAGS: usize = 5;
    pub const GRANULE: usize = 6;
    pub const SERIAL: usize = 14;
    pub const SEQUENCE: usize = 18;
    pub const CHECKSUM: usize = 22;
    pub const SEGMENT_COUNT: usize = 26;
    /// Bytes before the lacing values.
    pub const SIZE: usize = 27;
    /// Flag: the page starts with the rest of a packet.
    pub const CONTINUED: u8 = 1;
    /// Flag: first page of the stream.
    pub const FIRST_PAGE: u8 = 2;
    /// Flag: last page of the stream.
    pub const END_OF_STREAM: u8 = 4;
}
/// Lacing value of a segment whose packet continues in the next segment.
const FULL_LACING: u8 = 255;

/// Bytes before the content of a Vorbis header packet: the packet type and `vorbis`.
const PACKET_HEADER_SIZE: usize = 7;
const IDENTIFICATION_PACKET: u8 = 1;
const SETUP_PACKET: u8 = 5;
/// Header packets before the first audio packet: identification, comment, setup.
const HEADER_PACKETS: usize = 3;

/// Byte offsets of the identification header packet (Vorbis I section 4.2.2).
mod identification_header {
    pub const VERSION: usize = 7;
    pub const CHANNELS: usize = 11;
    pub const SAMPLE_RATE: usize = 12;
    /// Exponents of the short (low nibble) and the long (high nibble) block size.
    pub const BLOCK_SIZES: usize = 28;
    pub const FRAMING: usize = 29;
    pub const SIZE: usize = 30;
    /// Block sizes are powers of two from 64 to 8192.
    pub const SMALLEST_BLOCK_EXPONENT: u32 = 6;
    pub const LARGEST_BLOCK_EXPONENT: u32 = 13;
}

/// Field widths of a codebook header (Vorbis I section 3.2.1).
mod codebook_header {
    /// Sync pattern at the start of every codebook.
    pub const SYNC: u32 = 0x0056_4342;
    pub const SYNC_BITS: u32 = 24;
    pub const DIMENSIONS_BITS: u32 = 16;
    pub const ENTRIES_BITS: u32 = 24;
    /// Codeword length minus one.
    pub const LENGTH_BITS: u32 = 5;
    pub const LOOKUP_TYPE_BITS: u32 = 4;
    /// Packed minimum and delta values.
    pub const FLOAT_BITS: u32 = 32;
    /// Width of the multiplicands, minus one.
    pub const VALUE_BITS_BITS: u32 = 4;
}
/// Field widths of the setup header (Vorbis I section 4.2.4).
mod setup_header {
    pub const CODEBOOK_COUNT_BITS: u32 = 8;
    /// Reference to a codebook from a floor or a residue.
    pub const CODEBOOK_NUMBER_BITS: u32 = 8;
    pub const TIME_COUNT_BITS: u32 = 6;
    pub const TIME_TYPE_BITS: u32 = 16;
    pub const FLOOR_COUNT_BITS: u32 = 6;
    pub const FLOOR_TYPE_BITS: u32 = 16;
    pub const RESIDUE_COUNT_BITS: u32 = 6;
    pub const MAPPING_COUNT_BITS: u32 = 6;
    pub const MODE_COUNT_BITS: u32 = 6;
    pub const MODE_WINDOW_TYPE_BITS: u32 = 16;
    pub const MODE_TRANSFORM_TYPE_BITS: u32 = 16;
    pub const MODE_MAPPING_BITS: u32 = 8;
}
/// Field widths of a floor 0 header (Vorbis I section 6.2.1).
mod floor0_header {
    pub const ORDER_BITS: u32 = 8;
    pub const RATE_BITS: u32 = 16;
    pub const BARK_MAP_SIZE_BITS: u32 = 16;
    pub const AMPLITUDE_BITS_BITS: u32 = 6;
    pub const AMPLITUDE_OFFSET_BITS: u32 = 8;
    pub const BOOK_COUNT_BITS: u32 = 4;
}
/// Field widths of a floor 1 header (Vorbis I section 7.2.2).
mod floor1_header {
    pub const PARTITIONS_BITS: u32 = 5;
    pub const PARTITION_CLASS_BITS: u32 = 4;
    pub const CLASS_DIMENSIONS_BITS: u32 = 3;
    pub const CLASS_SUBCLASSES_BITS: u32 = 2;
    pub const SUBCLASS_BOOK_BITS: u32 = 8;
    pub const MULTIPLIER_BITS: u32 = 2;
    /// Width of an X value.
    pub const RANGE_BITS_BITS: u32 = 4;
}
/// Field widths of a residue header (Vorbis I sections 4.2.4 and 8.6.1).
mod residue_header {
    pub const TYPE_BITS: u32 = 16;
    pub const BEGIN_BITS: u32 = 24;
    pub const END_BITS: u32 = 24;
    pub const PARTITION_SIZE_BITS: u32 = 24;
    pub const CLASSIFICATIONS_BITS: u32 = 6;
    /// Books of passes 0 to 2.
    pub const CASCADE_LOW_BITS: u32 = 3;
    /// Books of passes 3 to 7.
    pub const CASCADE_HIGH_BITS: u32 = 5;
}
/// Field widths of a channel mapping (Vorbis I section 4.2.4).
mod mapping_header {
    pub const TYPE_BITS: u32 = 16;
    pub const SUBMAP_COUNT_BITS: u32 = 4;
    pub const COUPLING_STEPS_BITS: u32 = 8;
    pub const RESERVED_BITS: u32 = 2;
    pub const MULTIPLEXER_BITS: u32 = 4;
    /// Unused time configuration number.
    pub const TIME_BITS: u32 = 8;
    pub const FLOOR_BITS: u32 = 8;
    pub const RESIDUE_BITS: u32 = 8;
}

/// Floor 1 partition classes: a class number has 4 bits.
const FLOOR1_CLASSES: usize = 16;
/// Subclass books of a floor 1 class: `2^subclasses` with a 2-bit `subclasses` field.
const FLOOR1_SUBCLASSES: usize = 8;
/// Room for the points of a floor 1 curve.
const FLOOR1_POINT_CAPACITY: usize = 256;
/// Amplitude steps of the floor 1 decibel table.
const FLOOR1_DECIBEL_STEPS: usize = 256;
const FLOOR1_LAST_DECIBEL_STEP: i32 = 255;
/// Room for the coefficients of a floor 0 curve: the order is an 8-bit field.
const FLOOR0_ORDER_CAPACITY: usize = 256;
/// Decibels to the natural logarithm of an amplitude: `ln(10) / 20` (Vorbis I section 6.2.3).
const DECIBELS_TO_NATURAL_LOGARITHM: f64 = 0.115_129_25;
/// Passes of residue decoding, each with its own codebook.
const RESIDUE_PASSES: usize = 8;
/// Room for one entry per channel: the channel count is an 8-bit field.
const CHANNEL_CAPACITY: usize = 256;

/// Cheap check that `data` starts with an Ogg page carrying a Vorbis identification header.
#[must_use]
pub fn probe(data: &[u8]) -> bool {
    if data.len() < page_header::SIZE || &data[..4] != b"OggS" {
        return false;
    }
    let start = page_header::SIZE + usize::from(data[page_header::SEGMENT_COUNT]);
    data.get(start..start + PACKET_HEADER_SIZE) == Some(b"\x01vorbis".as_slice())
}

/// Opens an Ogg Vorbis file held in memory.
///
/// # Errors
/// Fails when no Vorbis stream is found, or its headers are corrupt or use features
/// outside Vorbis I.
pub fn open(data: Vec<u8>) -> Result<Box<dyn PcmSource>, CodecError> {
    Ok(Box::new(VorbisSource::new(data)?))
}

/// The Vorbis comment key/value pairs of an Ogg Vorbis file, in stream order.
///
/// Returns an empty list when the file has no readable comment header.
#[must_use]
pub fn comments(data: &[u8]) -> Vec<(String, String)> {
    let ogg_stream = read_ogg(data, 2);
    let Some(p) = ogg_stream.packets.get(1) else {
        return Vec::new();
    };
    let bytes = ogg_stream.bytes(data, p);
    match bytes.get(..PACKET_HEADER_SIZE) {
        Some(b"\x03vorbis") => parse_vorbis_comment(&bytes[PACKET_HEADER_SIZE..]),
        _ => Vec::new(),
    }
}

/// Parses a Vorbis comment block: the body after the 7-byte packet header in Ogg Vorbis, or
/// a FLAC `VORBIS_COMMENT` metadata block.
///
/// Keys are returned as stored (compare them case-insensitively). Entries without `=` are
/// skipped, invalid UTF-8 is replaced, and parsing stops quietly at truncated data.
#[must_use]
pub fn parse_vorbis_comment(packet_body: &[u8]) -> Vec<(String, String)> {
    fn u32_at(d: &[u8], at: usize) -> Option<usize> {
        let b = d.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }
    let mut out = Vec::new();
    let Some(vendor) = u32_at(packet_body, 0) else {
        return out;
    };
    let mut position = 4usize.saturating_add(vendor);
    let Some(count) = u32_at(packet_body, position) else {
        return out;
    };
    position += 4;
    for _ in 0..count {
        let Some(length) = u32_at(packet_body, position) else {
            break;
        };
        position += 4;
        let Some(entry) = packet_body.get(position..position.saturating_add(length)) else {
            break;
        };
        position += length;
        if let Some(eq) = entry.iter().position(|&c| c == b'=') {
            out.push((
                String::from_utf8_lossy(&entry[..eq]).into_owned(),
                String::from_utf8_lossy(&entry[eq + 1..]).into_owned(),
            ));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Ogg container
// ---------------------------------------------------------------------------------------------

const CRC_POLYNOMIAL: u32 = 0x04c1_1db7;
/// The next bit to leave the register.
const CRC_TOP_BIT: u32 = 0x8000_0000;

/// CRC-32 of Ogg pages: polynomial 0x04c11db7, MSB first, zero initial value, no final xor.
const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut r = (i as u32) << 24;
        let mut k = 0;
        while k < 8 {
            r = if r & CRC_TOP_BIT != 0 {
                (r << 1) ^ CRC_POLYNOMIAL
            } else {
                r << 1
            };
            k += 1;
        }
        table[i] = r;
        i += 1;
    }
    table
};

fn crc_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        crc = (crc << 8) ^ CRC_TABLE[usize::from((crc >> 24) as u8 ^ b)];
    }
    crc
}

/// One complete packet of the selected logical stream.
#[derive(Debug, Clone, Copy)]
struct OggPacket {
    /// Offset into the file, or into [`OggStream::joined`] when `joined` is set.
    start: usize,
    len: usize,
    joined: bool,
    /// Granule position of the page this packet ends, when it is the last packet ending there.
    granule: Option<u64>,
    /// The page this packet ends on has the end-of-stream flag.
    eos: bool,
}

/// The packets of the first Vorbis logical stream in a file.
#[derive(Debug, Default)]
struct OggStream {
    packets: Vec<OggPacket>,
    /// Packets that span pages, copied out contiguously.
    joined: Vec<u8>,
}

impl OggStream {
    fn bytes<'a>(&'a self, data: &'a [u8], p: &OggPacket) -> &'a [u8] {
        let source = if p.joined {
            self.joined.as_slice()
        } else {
            data
        };
        source.get(p.start..p.start.saturating_add(p.len))
            .unwrap_or(&[])
    }

    fn push_packet(&mut self, fragments: &[(usize, usize)], data: &[u8]) {
        let length = fragments.iter().map(|f| f.1).sum();
        let packet = if let [(start, _)] = fragments {
            OggPacket {
                start: *start,
                len: length,
                joined: false,
                granule: None,
                eos: false,
            }
        } else {
            let start = self.joined.len();
            for &(s, l) in fragments {
                self.joined
                    .extend_from_slice(data.get(s..s + l).unwrap_or(&[]));
            }
            OggPacket {
                start,
                len: length,
                joined: true,
                granule: None,
                eos: false,
            }
        };
        self.packets.push(packet);
    }
}

/// A CRC-valid page header.
#[derive(Debug, Clone, Copy)]
struct PageHeader {
    flags: u8,
    granule: u64,
    serial: u32,
    sequence: u32,
    segments: usize,
    end: usize,
}

fn parse_page(data: &[u8], position: usize) -> Option<PageHeader> {
    let h = data.get(position..position + page_header::SIZE)?;
    if &h[..4] != b"OggS" || h[page_header::VERSION] != 0 {
        return None;
    }
    let segments = usize::from(h[page_header::SEGMENT_COUNT]);
    let lacing = data.get(position + page_header::SIZE..position + page_header::SIZE + segments)?;
    let body: usize = lacing.iter().map(|&l| usize::from(l)).sum();
    let end = position + page_header::SIZE + segments + body;
    let page = data.get(position..end)?;
    let stored = u32::from_le_bytes([h[page_header::CHECKSUM], h[page_header::CHECKSUM + 1], h[page_header::CHECKSUM + 2], h[page_header::CHECKSUM + 3]]);
    let mut crc = crc_update(0, &page[..page_header::CHECKSUM]);
    crc = crc_update(crc, &[0; 4]);
    crc = crc_update(crc, &page[page_header::SEGMENT_COUNT..]);
    if crc != stored {
        return None;
    }
    let mut g = [0u8; 8];
    g.copy_from_slice(&h[page_header::GRANULE..page_header::SERIAL]);
    Some(PageHeader {
        flags: h[page_header::FLAGS],
        granule: u64::from_le_bytes(g),
        serial: u32::from_le_bytes([h[page_header::SERIAL], h[page_header::SERIAL + 1], h[page_header::SERIAL + 2], h[page_header::SERIAL + 3]]),
        sequence: u32::from_le_bytes([h[page_header::SEQUENCE], h[page_header::SEQUENCE + 1], h[page_header::SEQUENCE + 2], h[page_header::SEQUENCE + 3]]),
        segments,
        end,
    })
}

fn find_capture(data: &[u8], from: usize) -> Option<usize> {
    data.get(from..)?
        .windows(4)
        .position(|w| w == b"OggS")
        .map(|i| from + i)
}

/// Collects the packets of the first Vorbis stream, stopping after `max_packets` packets or at
/// its end-of-stream page. Pages with a bad CRC are skipped, and packets broken by a skipped
/// page are dropped.
fn read_ogg(data: &[u8], max_packets: usize) -> OggStream {
    let mut out = OggStream::default();
    let mut serial = None;
    let mut position = 0;
    let mut lost_sync = false;
    let mut last_sequence: Option<u32> = None;
    let mut fragments: Vec<(usize, usize)> = Vec::new();
    while position + page_header::SIZE <= data.len() && out.packets.len() < max_packets {
        let Some(page) = parse_page(data, position) else {
            lost_sync = true;
            match find_capture(data, position + 1) {
                Some(p) => {
                    position = p;
                    continue;
                }
                None => break,
            }
        };
        let lacing_at = position + page_header::SIZE;
        let body_at = lacing_at + page.segments;
        position = page.end;
        match serial {
            None => {
                let first = data.get(body_at..body_at + PACKET_HEADER_SIZE);
                if page.flags & page_header::FIRST_PAGE == 0 || first != Some(b"\x01vorbis".as_slice()) {
                    continue;
                }
                serial = Some(page.serial);
            }
            Some(s) if s != page.serial => continue,
            Some(_) => {}
        }
        let gap = lost_sync || last_sequence.is_some_and(|q| page.sequence != q.wrapping_add(1));
        lost_sync = false;
        last_sequence = Some(page.sequence);
        let continued = page.flags & page_header::CONTINUED != 0;
        if gap || !continued {
            fragments.clear();
        }
        // A continuation whose start was lost is dropped.
        let mut skip = continued && fragments.is_empty();
        let mut segment_start = body_at;
        let mut run = 0usize;
        let mut last_done = None;
        for &lace in &data[lacing_at..body_at] {
            run += usize::from(lace);
            if lace < FULL_LACING {
                if !skip {
                    fragments.push((segment_start, run));
                    last_done = Some(out.packets.len());
                    out.push_packet(&fragments, data);
                }
                fragments.clear();
                skip = false;
                segment_start += run;
                run = 0;
            }
        }
        if run > 0 && !skip {
            fragments.push((segment_start, run));
        }
        let eos = page.flags & page_header::END_OF_STREAM != 0;
        if let Some(i) = last_done {
            // A granule of -1 means no packet ends on the page.
            out.packets[i].granule = (page.granule != u64::MAX).then_some(page.granule);
            out.packets[i].eos = eos;
        }
        if eos {
            break;
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Bit reader (Vorbis packs bits LSB first)
// ---------------------------------------------------------------------------------------------

/// LSB-first bit reader. Reading past the end yields zero bits and sets `eop`.
#[derive(Debug, Clone)]
struct Bits<'a> {
    data: &'a [u8],
    position: usize,
    end_of_packet: bool,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            position: 0,
            end_of_packet: false,
        }
    }

    /// The next 32 bits, the first one in bit 0.
    #[inline]
    fn peek32(&self) -> u32 {
        let byte = self.position >> 3;
        let mut a = [0u8; 8];
        if let Some(w) = self.data.get(byte..byte + 8) {
            a.copy_from_slice(w);
        } else if let Some(source) = self.data.get(byte..) {
            a[..source.len()].copy_from_slice(source);
        }
        (u64::from_le_bytes(a) >> (self.position & 7)) as u32
    }

    #[inline]
    fn consume(&mut self, n: u32) {
        self.position += n as usize;
        if self.position > self.data.len() * 8 {
            self.end_of_packet = true;
        }
    }

    /// Reads `n` (at most 32) bits.
    #[inline]
    fn read(&mut self, n: u32) -> u32 {
        let v = self.peek32();
        let v = if n >= 32 { v } else { v & ((1u32 << n) - 1) };
        self.consume(n);
        v
    }

    #[inline]
    fn bit(&mut self) -> bool {
        self.read(1) != 0
    }
}

/// Bits needed to hold `x` (the specification's `ilog`).
fn bit_length(x: u32) -> u32 {
    32 - x.leading_zeros()
}

fn invalid(message: &'static str) -> CodecError {
    CodecError::Invalid(message)
}

// ---------------------------------------------------------------------------------------------
// Codebooks
// ---------------------------------------------------------------------------------------------

/// A codeword longer than the fast table, left-aligned in 32 bits for binary search.
#[derive(Debug, Clone, Copy)]
struct LongCode {
    aligned: u32,
    len: u8,
    entry: u32,
}

/// A Huffman codebook with its optional vector-quantisation table.
#[derive(Debug)]
struct Codebook {
    dimensions: usize,
    entries: usize,
    fast_bits: u32,
    /// Indexed by the next `fast_bits` stream bits: `len << 24 | entry`, or [`NO_CODE`].
    fast: Vec<u32>,
    /// Longer codewords, sorted by `aligned`.
    long: Vec<LongCode>,
    /// `entries * dims` values, empty for scalar-only books.
    vq: Vec<f32>,
}

impl Codebook {
    /// Decodes one entry number; `None` at end of packet or on an invalid codeword.
    #[inline]
    fn decode(&self, b: &mut Bits<'_>) -> Option<u32> {
        let peek = b.peek32();
        let mask = (1u32 << self.fast_bits) - 1;
        let hit = self
            .fast
            .get((peek & mask) as usize)
            .copied()
            .unwrap_or(NO_CODE);
        if hit != NO_CODE {
            b.consume(hit >> FAST_LENGTH_SHIFT);
            return if b.end_of_packet { None } else { Some(hit & FAST_ENTRY_MASK) };
        }
        let w = peek.reverse_bits();
        let i = self.long.partition_point(|c| c.aligned <= w);
        let found = i.checked_sub(1).and_then(|i| self.long.get(i)).filter(|c| {
            let shift = 32 - u32::from(c.len);
            (w >> shift) == (c.aligned >> shift)
        });
        let Some(c) = found else {
            b.end_of_packet = true;
            return None;
        };
        b.consume(u32::from(c.len));
        if b.end_of_packet { None } else { Some(c.entry) }
    }

    /// The vector of entry `e`.
    #[inline]
    fn row(&self, e: u32) -> &[f32] {
        let s = e as usize * self.dimensions;
        self.vq.get(s..s + self.dimensions).unwrap_or(&[])
    }

    fn has_vq(&self) -> bool {
        self.dimensions > 0 && !self.vq.is_empty()
    }
}

/// Unpacks the codebook float format: 21-bit mantissa, 10-bit exponent biased by 788, sign.
fn float32_unpack(x: u32) -> f32 {
    const MANTISSA_MASK: u32 = 0x1f_ffff;
    const EXPONENT_SHIFT: u32 = 21;
    const EXPONENT_MASK: u32 = 0x3ff;
    const SIGN_BIT: u32 = 0x8000_0000;
    const EXPONENT_BIAS: i32 = 788;
    let mantissa = f64::from(x & MANTISSA_MASK);
    let exponent = ((x >> EXPONENT_SHIFT) & EXPONENT_MASK) as i32;
    let v = if x & SIGN_BIT != 0 {
        -mantissa
    } else {
        mantissa
    };
    (v * 2f64.powi(exponent - EXPONENT_BIAS)) as f32
}

/// `base^exponent <= limit` without overflow.
fn power_at_most(base: u64, exponent: usize, limit: u64) -> bool {
    let mut accumulated = 1u64;
    for _ in 0..exponent {
        accumulated = accumulated.saturating_mul(base);
        if accumulated > limit {
            return false;
        }
    }
    true
}

/// The largest `r` with `r^dimensions <= entries`.
fn lookup1_values(entries: usize, dimensions: usize) -> usize {
    if dimensions == 0 || entries == 0 {
        return 0;
    }
    let limit = entries as u64;
    let mut r = (entries as f64).powf(1.0 / dimensions as f64).floor() as u64;
    while power_at_most(r + 1, dimensions, limit) {
        r += 1;
    }
    while r > 0 && !power_at_most(r, dimensions, limit) {
        r -= 1;
    }
    r as usize
}

/// Assigns codewords by the Vorbis rule (each entry, in order, takes the lowest free codeword
/// of its length) and builds the decoding tables.
fn build_huffman(lengths: &[u8]) -> Result<(u32, Vec<u32>, Vec<LongCode>), CodecError> {
    // Free subtrees of the code tree as (prefix, depth), ordered left to right. Taking the
    // leftmost subtree that can hold a codeword of length `length` gives the lowest free codeword.
    let mut free: Vec<(u64, u8)> = vec![(0, 0)];
    let max_length = lengths.iter().copied().max().unwrap_or(0);
    let fast_bits = FAST_BITS.min(u32::from(max_length));
    let mut fast = vec![NO_CODE; 1 << fast_bits];
    let mut long = Vec::new();
    for (entry, &length) in lengths.iter().enumerate() {
        if length == 0 {
            continue;
        }
        let index = free
            .iter()
            .position(|&(_, d)| d <= length)
            .ok_or(invalid("over-specified Huffman code"))?;
        let (prefix, depth) = free.remove(index);
        let code = prefix << (length - depth);
        // The right siblings along the path down to the new leaf stay free, deepest leftmost.
        for (k, d) in (depth + 1..=length).rev().enumerate() {
            free.insert(index + k, ((code >> (length - d)) | 1, d));
        }
        let code = code as u32;
        let length32 = u32::from(length);
        if length32 <= fast_bits {
            let reversed = code.reverse_bits() >> (32 - length32);
            let packed = (length32 << FAST_LENGTH_SHIFT) | entry as u32;
            for fill in 0..1u32 << (fast_bits - length32) {
                fast[(reversed | (fill << length32)) as usize] = packed;
            }
        } else {
            long.push(LongCode {
                aligned: code << (32 - length32),
                len: length,
                entry: entry as u32,
            });
        }
    }
    long.sort_unstable_by_key(|c| c.aligned);
    Ok((fast_bits, fast, long))
}

fn parse_codebook(b: &mut Bits<'_>, vq_budget: &mut usize) -> Result<Codebook, CodecError> {
    if b.read(codebook_header::SYNC_BITS) != codebook_header::SYNC {
        return Err(invalid("bad codebook sync"));
    }
    let dimensions = b.read(codebook_header::DIMENSIONS_BITS) as usize;
    let entries = b.read(codebook_header::ENTRIES_BITS) as usize;
    if b.end_of_packet {
        return Err(invalid("truncated codebook"));
    }
    let mut lengths = vec![0u8; entries];
    if b.bit() {
        // Ordered: runs of entries with increasing lengths.
        let mut current = 0usize;
        let mut length = b.read(codebook_header::LENGTH_BITS) + 1;
        while current < entries {
            let count = b.read(bit_length((entries - current) as u32)) as usize;
            if length > MAXIMUM_CODEWORD_LENGTH || count > entries - current || b.end_of_packet {
                return Err(invalid("bad ordered codebook"));
            }
            lengths[current..current + count].fill(length as u8);
            current += count;
            length += 1;
        }
    } else {
        let sparse = b.bit();
        for l in &mut lengths {
            if !sparse || b.bit() {
                *l = (b.read(codebook_header::LENGTH_BITS) + 1) as u8;
            }
            if b.end_of_packet {
                return Err(invalid("truncated codebook lengths"));
            }
        }
    }
    let lookup = b.read(codebook_header::LOOKUP_TYPE_BITS);
    let vq = match lookup {
        0 => Vec::new(),
        1 | 2 => {
            let minimum = float32_unpack(b.read(codebook_header::FLOAT_BITS));
            let delta = float32_unpack(b.read(codebook_header::FLOAT_BITS));
            let value_bits = b.read(codebook_header::VALUE_BITS_BITS) + 1;
            let sequence = b.bit();
            let count = if lookup == 1 {
                lookup1_values(entries, dimensions)
            } else {
                entries
                    .checked_mul(dimensions)
                    .ok_or(invalid("codebook too large"))?
            };
            let bits_needed = count.saturating_mul(value_bits as usize);
            if b.end_of_packet || bits_needed > (b.data.len() * 8).saturating_sub(b.position) {
                return Err(invalid("truncated codebook values"));
            }
            let multiplicands: Vec<u32> = (0..count).map(|_| b.read(value_bits)).collect();
            let total = entries
                .checked_mul(dimensions)
                .ok_or(invalid("codebook too large"))?;
            if total > *vq_budget {
                return Err(CodecError::Unsupported("vector codebooks too large"));
            }
            *vq_budget -= total;
            build_vq(
                &multiplicands,
                lookup,
                entries,
                dimensions,
                minimum,
                delta,
                sequence,
            )
        }
        _ => return Err(invalid("bad codebook lookup type")),
    };
    let (fast_bits, fast, long) = build_huffman(&lengths)?;
    Ok(Codebook {
        dimensions,
        entries,
        fast_bits,
        fast,
        long,
        vq,
    })
}

fn build_vq(
    multiplier: &[u32],
    lookup: u32,
    entries: usize,
    dimensions: usize,
    minimum: f32,
    delta: f32,
    sequence: bool,
) -> Vec<f32> {
    let mut vq = vec![0f32; entries * dimensions];
    if multiplier.is_empty() || dimensions == 0 {
        return vq;
    }
    for (e, row) in vq.chunks_exact_mut(dimensions).enumerate() {
        let mut last = 0f32;
        let mut divisor = 1usize;
        for (i, v) in row.iter_mut().enumerate() {
            let offset = if lookup == 1 {
                (e / divisor) % multiplier.len()
            } else {
                e * dimensions + i
            };
            let value = multiplier.get(offset).copied().unwrap_or(0) as f32 * delta + minimum + last;
            if sequence {
                last = value;
            }
            *v = value;
            divisor = divisor.saturating_mul(multiplier.len());
        }
    }
    vq
}

// ---------------------------------------------------------------------------------------------
// Setup header
// ---------------------------------------------------------------------------------------------

/// Floor type 0: an LSP curve.
#[derive(Debug)]
struct Floor0 {
    order: usize,
    amplitude_bits: u32,
    amplitude_offset: u32,
    books: Vec<u8>,
    /// Bark-scale map for each block size, `n/2` entries.
    map: [Vec<u16>; 2],
    bark_map_size: u16,
}

/// Floor type 1: a piecewise-linear curve.
#[derive(Debug)]
struct Floor1 {
    partition_class: Vec<u8>,
    class_dimensions: [u8; FLOOR1_CLASSES],
    class_subclasses: [u8; FLOOR1_CLASSES],
    class_master: [u8; FLOOR1_CLASSES],
    /// Books per class and subclass; `None` means the value is zero.
    subclass_books: [[Option<u8>; FLOOR1_SUBCLASSES]; FLOOR1_CLASSES],
    multiplier: u8,
    xs: Vec<u16>,
    /// Point indices sorted by X.
    sorted: Vec<u8>,
    low: Vec<u8>,
    high: Vec<u8>,
}

#[derive(Debug)]
enum Floor {
    Zero(Floor0),
    One(Box<Floor1>),
}

/// One residue configuration.
#[derive(Debug)]
struct Residue {
    kind: u16,
    begin: usize,
    end: usize,
    partition_size: usize,
    classbook: u8,
    /// Per classification, the book used on each of the 8 passes.
    books: Vec<[Option<u8>; RESIDUE_PASSES]>,
    /// The classification digits of each classbook entry, `classbook.dims` per entry.
    class_digits: Vec<u8>,
}

/// One channel mapping.
#[derive(Debug)]
struct Mapping {
    coupling: Vec<(u8, u8)>,
    multiplexer: Vec<u8>,
    /// (floor, residue) per submap.
    submaps: Vec<(u8, u8)>,
}

/// One mode: block size and mapping.
#[derive(Debug, Clone, Copy)]
struct Mode {
    long: bool,
    mapping: u8,
}

/// Everything the three header packets configure.
#[derive(Debug)]
struct Setup {
    channels: usize,
    rate: u32,
    blocksize: [usize; 2],
    books: Vec<Codebook>,
    floors: Vec<Floor>,
    residues: Vec<Residue>,
    mappings: Vec<Mapping>,
    modes: Vec<Mode>,
    mode_bits: u32,
}

/// Reads the identification header: (channels, rate, short and long block sizes).
fn parse_identification(p: &[u8]) -> Result<(usize, u32, [usize; 2]), CodecError> {
    if p.len() < identification_header::SIZE || p[0] != IDENTIFICATION_PACKET || &p[1..PACKET_HEADER_SIZE] != b"vorbis" {
        return Err(invalid("missing Vorbis identification header"));
    }
    if p[identification_header::VERSION..identification_header::CHANNELS] != [0; 4] {
        return Err(CodecError::Unsupported("Vorbis version other than 0"));
    }
    let channels = usize::from(p[identification_header::CHANNELS]);
    let rate = u32::from_le_bytes([p[identification_header::SAMPLE_RATE], p[identification_header::SAMPLE_RATE + 1], p[identification_header::SAMPLE_RATE + 2], p[identification_header::SAMPLE_RATE + 3]]);
    let (e0, e1) = (u32::from(p[identification_header::BLOCK_SIZES] & 15), u32::from(p[identification_header::BLOCK_SIZES] >> 4));
    if channels == 0 || rate == 0 || !(identification_header::SMALLEST_BLOCK_EXPONENT..=identification_header::LARGEST_BLOCK_EXPONENT).contains(&e0) || !(e0..=identification_header::LARGEST_BLOCK_EXPONENT).contains(&e1) {
        return Err(invalid("bad Vorbis identification header"));
    }
    if p[identification_header::FRAMING] & 1 == 0 {
        return Err(invalid("missing identification framing bit"));
    }
    Ok((channels, rate, [1 << e0, 1 << e1]))
}

fn parse_setup(
    p: &[u8],
    channels: usize,
    rate: u32,
    blocksize: [usize; 2],
) -> Result<Setup, CodecError> {
    if p.len() < PACKET_HEADER_SIZE || p[0] != SETUP_PACKET || &p[1..PACKET_HEADER_SIZE] != b"vorbis" {
        return Err(invalid("missing Vorbis setup header"));
    }
    let mut b = Bits::new(&p[PACKET_HEADER_SIZE..]);
    let mut budget = MAX_VQ_FLOATS;
    let book_count = b.read(setup_header::CODEBOOK_COUNT_BITS) as usize + 1;
    let mut books = Vec::with_capacity(book_count);
    for _ in 0..book_count {
        books.push(parse_codebook(&mut b, &mut budget)?);
    }
    let time_count = b.read(setup_header::TIME_COUNT_BITS) + 1;
    for _ in 0..time_count {
        if b.read(setup_header::TIME_TYPE_BITS) != 0 {
            return Err(invalid("nonzero time-domain transform"));
        }
    }
    let floor_count = b.read(setup_header::FLOOR_COUNT_BITS) as usize + 1;
    let mut floors = Vec::with_capacity(floor_count);
    for _ in 0..floor_count {
        floors.push(match b.read(setup_header::FLOOR_TYPE_BITS) {
            0 => Floor::Zero(parse_floor0(&mut b, &books, blocksize)?),
            1 => Floor::One(Box::new(parse_floor1(&mut b, &books)?)),
            _ => return Err(invalid("bad floor type")),
        });
    }
    let residue_count = b.read(setup_header::RESIDUE_COUNT_BITS) as usize + 1;
    let mut residues = Vec::with_capacity(residue_count);
    for _ in 0..residue_count {
        residues.push(parse_residue(&mut b, &books)?);
    }
    let mapping_count = b.read(setup_header::MAPPING_COUNT_BITS) as usize + 1;
    let mut mappings = Vec::with_capacity(mapping_count);
    for _ in 0..mapping_count {
        mappings.push(parse_mapping(
            &mut b,
            channels,
            floors.len(),
            residues.len(),
        )?);
    }
    let mode_count = b.read(setup_header::MODE_COUNT_BITS) as usize + 1;
    let mut modes = Vec::with_capacity(mode_count);
    for _ in 0..mode_count {
        let long = b.bit();
        let window = b.read(setup_header::MODE_WINDOW_TYPE_BITS);
        let transform = b.read(setup_header::MODE_TRANSFORM_TYPE_BITS);
        let mapping = b.read(setup_header::MODE_MAPPING_BITS);
        if window != 0 || transform != 0 || mapping as usize >= mappings.len() {
            return Err(invalid("bad mode"));
        }
        modes.push(Mode {
            long,
            mapping: mapping as u8,
        });
    }
    if !b.bit() || b.end_of_packet {
        return Err(invalid("truncated setup header"));
    }
    Ok(Setup {
        channels,
        rate,
        blocksize,
        books,
        floors,
        residues,
        mappings,
        modes,
        mode_bits: bit_length(mode_count as u32 - 1),
    })
}

fn book_index(b: &mut Bits<'_>, books: &[Codebook], vq: bool) -> Result<u8, CodecError> {
    let i = b.read(setup_header::CODEBOOK_NUMBER_BITS) as usize;
    match books.get(i) {
        Some(book) if !vq || book.has_vq() => Ok(i as u8),
        _ => Err(invalid("bad codebook reference")),
    }
}

fn bark(x: f64) -> f64 {
    13.1 * (0.000_74 * x).atan() + 2.24 * (0.000_000_018_5 * x * x).atan() + 0.0001 * x
}

fn parse_floor0(
    b: &mut Bits<'_>,
    books: &[Codebook],
    blocksize: [usize; 2],
) -> Result<Floor0, CodecError> {
    let order = b.read(floor0_header::ORDER_BITS) as usize;
    let rate = f64::from(b.read(floor0_header::RATE_BITS));
    let bark_map_size = b.read(floor0_header::BARK_MAP_SIZE_BITS) as u16;
    let amplitude_bits = b.read(floor0_header::AMPLITUDE_BITS_BITS);
    let amplitude_offset = b.read(floor0_header::AMPLITUDE_OFFSET_BITS);
    let count = b.read(floor0_header::BOOK_COUNT_BITS) as usize + 1;
    let mut fbooks = Vec::with_capacity(count);
    for _ in 0..count {
        fbooks.push(book_index(b, books, true)?);
    }
    if order == 0 || rate == 0.0 || bark_map_size == 0 || b.end_of_packet {
        return Err(invalid("bad floor 0"));
    }
    let map = blocksize.map(|bs| {
        let n = bs / 2;
        let scale = f64::from(bark_map_size) / bark(0.5 * rate);
        (0..n)
            .map(|i| {
                let v = (bark(rate * i as f64 / (2.0 * n as f64)) * scale).floor();
                v.min(f64::from(bark_map_size - 1)) as u16
            })
            .collect()
    });
    Ok(Floor0 {
        order,
        amplitude_bits,
        amplitude_offset,
        books: fbooks,
        map,
        bark_map_size,
    })
}

fn parse_floor1(b: &mut Bits<'_>, books: &[Codebook]) -> Result<Floor1, CodecError> {
    let partitions = b.read(floor1_header::PARTITIONS_BITS) as usize;
    let partition_class: Vec<u8> = (0..partitions).map(|_| b.read(floor1_header::PARTITION_CLASS_BITS) as u8).collect();
    let classes = partition_class
        .iter()
        .map(|&c| usize::from(c) + 1)
        .max()
        .unwrap_or(0);
    let mut class_dimensions = [0u8; FLOOR1_CLASSES];
    let mut class_subclasses = [0u8; FLOOR1_CLASSES];
    let mut class_master = [0u8; FLOOR1_CLASSES];
    let mut subclass_books = [[None; FLOOR1_SUBCLASSES]; FLOOR1_CLASSES];
    for c in 0..classes {
        class_dimensions[c] = b.read(floor1_header::CLASS_DIMENSIONS_BITS) as u8 + 1;
        class_subclasses[c] = b.read(floor1_header::CLASS_SUBCLASSES_BITS) as u8;
        if class_subclasses[c] > 0 {
            class_master[c] = book_index(b, books, false)?;
        }
        for slot in subclass_books[c].iter_mut().take(1 << class_subclasses[c]) {
            let v = b.read(floor1_header::SUBCLASS_BOOK_BITS);
            if v > 0 {
                let i = v as usize - 1;
                if i >= books.len() {
                    return Err(invalid("bad floor 1 book"));
                }
                *slot = Some(i as u8);
            }
        }
    }
    let multiplier = b.read(floor1_header::MULTIPLIER_BITS) as u8 + 1;
    let range_bits = b.read(floor1_header::RANGE_BITS_BITS);
    let mut xs: Vec<u16> = vec![0, 1 << range_bits];
    for &c in &partition_class {
        for _ in 0..class_dimensions[usize::from(c)] {
            xs.push(b.read(range_bits) as u16);
        }
    }
    if b.end_of_packet {
        return Err(invalid("truncated floor 1"));
    }
    let mut sorted: Vec<u8> = (0..xs.len() as u8).collect();
    sorted.sort_by_key(|&i| xs[usize::from(i)]);
    if sorted
        .windows(2)
        .any(|w| xs[usize::from(w[0])] == xs[usize::from(w[1])])
    {
        return Err(invalid("duplicate floor 1 X value"));
    }
    let mut low = vec![0u8; xs.len()];
    let mut high = vec![1u8; xs.len()];
    for i in 2..xs.len() {
        let x = xs[i];
        let mut low_index: Option<usize> = None;
        let mut high_index: Option<usize> = None;
        for (j, &xj) in xs[..i].iter().enumerate() {
            if xj < x && low_index.is_none_or(|l| xj > xs[l]) {
                low_index = Some(j);
            }
            if xj > x && high_index.is_none_or(|h| xj < xs[h]) {
                high_index = Some(j);
            }
        }
        // Both exist: X[0] = 0 is below and X[1] = 2^bits is above every other point.
        low[i] = low_index.unwrap_or(0) as u8;
        high[i] = high_index.unwrap_or(1) as u8;
    }
    Ok(Floor1 {
        partition_class,
        class_dimensions,
        class_subclasses,
        class_master,
        subclass_books,
        multiplier,
        xs,
        sorted,
        low,
        high,
    })
}

fn parse_residue(b: &mut Bits<'_>, books: &[Codebook]) -> Result<Residue, CodecError> {
    let kind = b.read(residue_header::TYPE_BITS) as u16;
    if kind > 2 {
        return Err(invalid("bad residue type"));
    }
    let begin = b.read(residue_header::BEGIN_BITS) as usize;
    let end = b.read(residue_header::END_BITS) as usize;
    let partition_size = b.read(residue_header::PARTITION_SIZE_BITS) as usize + 1;
    let classifications = b.read(residue_header::CLASSIFICATIONS_BITS) as usize + 1;
    let classbook = book_index(b, books, false)?;
    let cascade: Vec<u32> = (0..classifications)
        .map(|_| {
            let low = b.read(residue_header::CASCADE_LOW_BITS);
            let high = if b.bit() { b.read(residue_header::CASCADE_HIGH_BITS) } else { 0 };
            (high << residue_header::CASCADE_LOW_BITS) | low
        })
        .collect();
    let mut rbooks = Vec::with_capacity(classifications);
    for &c in &cascade {
        let mut row = [None; RESIDUE_PASSES];
        for (pass, slot) in row.iter_mut().enumerate() {
            if c & (1 << pass) != 0 {
                *slot = Some(book_index(b, books, true)?);
            }
        }
        rbooks.push(row);
    }
    let codebook = &books[usize::from(classbook)];
    let entries = codebook.entries;
    if codebook.dimensions == 0 || b.end_of_packet || entries.saturating_mul(codebook.dimensions) > MAX_VQ_FLOATS {
        return Err(invalid("bad residue classbook"));
    }
    let mut class_digits = vec![0u8; entries * codebook.dimensions];
    for (e, digits) in class_digits.chunks_exact_mut(codebook.dimensions).enumerate() {
        let mut v = e;
        for d in digits.iter_mut().rev() {
            *d = (v % classifications) as u8;
            v /= classifications;
        }
    }
    Ok(Residue {
        kind,
        begin,
        end,
        partition_size,
        classbook,
        books: rbooks,
        class_digits,
    })
}

fn parse_mapping(
    b: &mut Bits<'_>,
    channels: usize,
    floors: usize,
    residues: usize,
) -> Result<Mapping, CodecError> {
    if b.read(mapping_header::TYPE_BITS) != 0 {
        return Err(invalid("bad mapping type"));
    }
    let submap_count = if b.bit() { b.read(mapping_header::SUBMAP_COUNT_BITS) as usize + 1 } else { 1 };
    let mut coupling = Vec::new();
    if b.bit() {
        let steps = b.read(mapping_header::COUPLING_STEPS_BITS) as usize + 1;
        let bits = bit_length(channels as u32 - 1);
        for _ in 0..steps {
            let m = b.read(bits) as usize;
            let a = b.read(bits) as usize;
            if m == a || m >= channels || a >= channels {
                return Err(invalid("bad channel coupling"));
            }
            coupling.push((m as u8, a as u8));
        }
    }
    if b.read(mapping_header::RESERVED_BITS) != 0 {
        return Err(invalid("bad mapping reserved field"));
    }
    let mut multiplexer = vec![0u8; channels];
    if submap_count > 1 {
        for m in &mut multiplexer {
            *m = b.read(mapping_header::MULTIPLEXER_BITS) as u8;
            if usize::from(*m) >= submap_count {
                return Err(invalid("bad mapping mux"));
            }
        }
    }
    let mut submaps = Vec::with_capacity(submap_count);
    for _ in 0..submap_count {
        b.read(mapping_header::TIME_BITS);
        let floor = b.read(mapping_header::FLOOR_BITS) as usize;
        let residue = b.read(mapping_header::RESIDUE_BITS) as usize;
        if floor >= floors || residue >= residues {
            return Err(invalid("bad submap"));
        }
        submaps.push((floor as u8, residue as u8));
    }
    Ok(Mapping {
        coupling,
        multiplexer,
        submaps,
    })
}

// ---------------------------------------------------------------------------------------------
// Floors
// ---------------------------------------------------------------------------------------------

/// Decodes a floor 1 curve into `out` (`n/2` values). False when the channel is unused.
fn floor1_decode(f: &Floor1, books: &[Codebook], b: &mut Bits<'_>, out: &mut [f32]) -> bool {
    if !b.bit() || b.end_of_packet {
        return false;
    }
    let range = FLOOR1_RANGE[usize::from(f.multiplier - 1)];
    let bits = bit_length(range as u32 - 1);
    let mut y = [0i32; FLOOR1_POINT_CAPACITY];
    y[0] = b.read(bits) as i32;
    y[1] = b.read(bits) as i32;
    let mut offset = 2;
    for &class in &f.partition_class {
        let c = usize::from(class);
        let dimensions = usize::from(f.class_dimensions[c]);
        let sub_bits = u32::from(f.class_subclasses[c]);
        let mut class_value = 0u32;
        if sub_bits > 0 {
            match books[usize::from(f.class_master[c])].decode(b) {
                Some(v) => class_value = v,
                None => return false,
            }
        }
        for slot in &mut y[offset..offset + dimensions] {
            let book = f.subclass_books[c][(class_value & ((1 << sub_bits) - 1)) as usize];
            class_value >>= sub_bits;
            *slot = match book {
                Some(book_index) => match books[usize::from(book_index)].decode(b) {
                    Some(v) => v as i32,
                    None => return false,
                },
                None => 0,
            };
        }
        offset += dimensions;
    }
    if b.end_of_packet {
        return false;
    }
    floor1_render(f, &y[..f.xs.len()], out);
    true
}

const FLOOR1_RANGE: [i32; 4] = [256, 128, 86, 64];

/// Amplitude-domain values of the floor 1 dB steps (about 0.547 dB each, -140 dB to 0 dB).
fn floor1_decibels() -> &'static [f32; FLOOR1_DECIBEL_STEPS] {
    /// The table covers 140 dB in 256 steps and ends at 0 dB.
    const DECIBEL_RANGE: f64 = -140.0;
    const STEPS_PER_RANGE: f64 = 256.0;
    const LAST_STEP: usize = 255;
    static TABLE: OnceLock<[f32; FLOOR1_DECIBEL_STEPS]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = [0f32; FLOOR1_DECIBEL_STEPS];
        for (i, v) in t.iter_mut().enumerate() {
            let decibels = DECIBEL_RANGE * (LAST_STEP - i) as f64 / STEPS_PER_RANGE;
            *v = 10f64.powf(decibels / 20.0) as f32;
        }
        t
    })
}

/// The point on the line from (x0, y0) to (x1, y1) at `x`, rounded toward the start.
fn render_point(x0: i32, y0: i32, x1: i32, y1: i32, x: i32) -> i32 {
    let delta_y = y1 - y0;
    let adx = (x1 - x0).max(1);
    let offset = delta_y.abs() * (x - x0) / adx;
    if delta_y < 0 { y0 - offset } else { y0 + offset }
}

/// Draws the integer line from (x0, y0) up to x1 (exclusive) as amplitudes.
fn render_line(x0: i32, y0: i32, x1: i32, y1: i32, out: &mut [f32], decibel_table: &[f32; FLOOR1_DECIBEL_STEPS]) {
    let adx = x1 - x0;
    let end = (x1.max(0) as usize).min(out.len());
    if adx <= 0 || x0 < 0 || x0 as usize >= end {
        return;
    }
    let delta_y = y1 - y0;
    let base = delta_y / adx;
    let ady = delta_y.abs() - base.abs() * adx;
    let sy = if delta_y < 0 { base - 1 } else { base + 1 };
    let mut y = y0;
    let mut error = 0;
    out[x0 as usize] = decibel_table[y.clamp(0, FLOOR1_LAST_DECIBEL_STEP) as usize];
    for v in &mut out[x0 as usize + 1..end] {
        error += ady;
        if error >= adx {
            error -= adx;
            y += sy;
        } else {
            y += base;
        }
        *v = decibel_table[y.clamp(0, FLOOR1_LAST_DECIBEL_STEP) as usize];
    }
}

fn floor1_render(f: &Floor1, y: &[i32], out: &mut [f32]) {
    let range = FLOOR1_RANGE[usize::from(f.multiplier - 1)];
    let mut fy = [0i32; FLOOR1_POINT_CAPACITY];
    let mut step2 = [false; FLOOR1_POINT_CAPACITY];
    fy[0] = y[0].clamp(0, range - 1);
    fy[1] = y[1].clamp(0, range - 1);
    step2[0] = true;
    step2[1] = true;
    for i in 2..y.len() {
        let (low_index, high_index) = (usize::from(f.low[i]), usize::from(f.high[i]));
        let x = |j: usize| i32::from(f.xs[j]);
        let predicted = render_point(x(low_index), fy[low_index], x(high_index), fy[high_index], x(i));
        let value = y[i];
        let high_room = range - predicted;
        let low_room = predicted;
        let room = high_room.min(low_room) * 2;
        fy[i] = if value == 0 {
            predicted
        } else {
            step2[low_index] = true;
            step2[high_index] = true;
            step2[i] = true;
            if value >= room {
                if high_room > low_room {
                    value - low_room + predicted
                } else {
                    predicted - value + high_room - 1
                }
            } else if value % 2 == 1 {
                predicted - (value + 1) / 2
            } else {
                predicted + value / 2
            }
        }
        .clamp(0, range - 1);
    }
    let decibel_table = floor1_decibels();
    let multiplier = i32::from(f.multiplier);
    let (mut lx, mut ly) = (0, fy[0] * multiplier);
    for &i in &f.sorted[1..] {
        let i = usize::from(i);
        if step2[i] {
            let (hx, hy) = (i32::from(f.xs[i]), fy[i] * multiplier);
            render_line(lx, ly, hx, hy, out, decibel_table);
            lx = hx;
            ly = hy;
        }
    }
    let lx = lx.max(0) as usize;
    if let Some(tail) = out.get_mut(lx..) {
        tail.fill(decibel_table[ly.clamp(0, FLOOR1_LAST_DECIBEL_STEP) as usize]);
    }
}

/// Decodes a floor 0 (LSP) curve into `out`. False when the channel is unused.
fn floor0_decode(
    f: &Floor0,
    books: &[Codebook],
    b: &mut Bits<'_>,
    out: &mut [f32],
    long: bool,
) -> bool {
    let amplitude = b.read(f.amplitude_bits);
    if amplitude == 0 || b.end_of_packet {
        return false;
    }
    let Some(&book_index) = f.books.get(b.read(bit_length(f.books.len() as u32)) as usize) else {
        return false;
    };
    let book = &books[usize::from(book_index)];
    let mut cos_coefficient = [0f64; FLOOR0_ORDER_CAPACITY];
    let mut count = 0;
    let mut last = 0f32;
    while count < f.order {
        let Some(e) = book.decode(b) else {
            return false;
        };
        let row = book.row(e);
        for &v in row {
            if count < f.order {
                cos_coefficient[count] = f64::from(v + last).cos();
                count += 1;
            }
        }
        last += row.last().copied().unwrap_or(0.0);
    }
    let order = f.order;
    let map = &f.map[usize::from(long)];
    let scaled_amplitude = f64::from(amplitude);
    let offset = f64::from(f.amplitude_offset);
    let denominator = ((1u64 << f.amplitude_bits) - 1) as f64;
    let length = out.len().min(map.len());
    let mut i = 0;
    while i < length {
        let key = map[i];
        let w = (PI * f64::from(key) / f64::from(f.bark_map_size)).cos();
        let (mut p, mut q);
        if order % 2 == 1 {
            p = 1.0 - w * w;
            q = 0.25;
            for j in 0..(order - 1) / 2 {
                p *= 4.0 * (cos_coefficient[2 * j + 1] - w).powi(2);
            }
            for j in 0..order.div_ceil(2) {
                q *= 4.0 * (cos_coefficient[2 * j] - w).powi(2);
            }
        } else {
            p = (1.0 - w) / 2.0;
            q = f64::midpoint(1.0, w);
            for j in 0..order / 2 {
                p *= 4.0 * (cos_coefficient[2 * j + 1] - w).powi(2);
                q *= 4.0 * (cos_coefficient[2 * j] - w).powi(2);
            }
        }
        let value =
            (DECIBELS_TO_NATURAL_LOGARITHM * (scaled_amplitude * offset / (denominator * (p + q).sqrt()) - offset)).exp() as f32;
        while i < length && map[i] == key {
            out[i] = value;
            i += 1;
        }
    }
    true
}

// ---------------------------------------------------------------------------------------------
// Residues
// ---------------------------------------------------------------------------------------------

/// Decodes the residue vectors of one submap. `channels` are the submap's channels and `skip`
/// their do-not-decode flags; channel `c` lives at `spectrum[c * stride..][..m]`.
#[expect(
    clippy::too_many_arguments,
    reason = "the decoder's scratch buffers are passed apart"
)]
fn decode_residue(
    r: &Residue,
    books: &[Codebook],
    b: &mut Bits<'_>,
    spectrum: &mut [f32],
    stride: usize,
    interleave: &mut [f32],
    classes: &mut [u8],
    channels: &[usize],
    skip: &[bool],
    m: usize,
) {
    if r.kind == 2 {
        if skip.iter().all(|&s| s) {
            return;
        }
        let count = channels.len();
        let Some(iv) = interleave.get_mut(..count * m) else {
            return;
        };
        iv.fill(0.0);
        residue_partitions(r, books, b, iv, &[0], count * m, &[false], classes);
        if let [c] = channels {
            spectrum[c * stride..][..m].copy_from_slice(iv);
        } else {
            for (i, frame) in iv.chunks_exact(count).enumerate() {
                for (&c, &v) in channels.iter().zip(frame) {
                    spectrum[c * stride + i] = v;
                }
            }
        }
    } else {
        let mut offsets = [0usize; CHANNEL_CAPACITY];
        for (o, &c) in offsets.iter_mut().zip(channels) {
            *o = c * stride;
        }
        residue_partitions(
            r,
            books,
            b,
            spectrum,
            &offsets[..channels.len()],
            m,
            skip,
            classes,
        );
    }
}

/// The partition loop shared by all residue types: vector `j` starts at `buffer[offsets[j]]` and
/// has `length` values. Stops quietly at end of packet.
#[expect(
    clippy::too_many_arguments,
    reason = "the decoder's scratch buffers are passed apart"
)]
fn residue_partitions(
    r: &Residue,
    books: &[Codebook],
    b: &mut Bits<'_>,
    buffer: &mut [f32],
    offsets: &[usize],
    length: usize,
    skip: &[bool],
    classes: &mut [u8],
) {
    let begin = r.begin.min(length);
    let end = r.end.min(length);
    let packet_size = r.partition_size;
    let parts = end.saturating_sub(begin) / packet_size;
    if parts == 0 {
        return;
    }
    let codebook = &books[usize::from(r.classbook)];
    let per_word = codebook.dimensions;
    let row = parts + per_word;
    let Some(classes) = classes.get_mut(..offsets.len() * row) else {
        return;
    };
    for pass in 0..RESIDUE_PASSES {
        let mut p = 0;
        while p < parts {
            if pass == 0 {
                for (j, _) in skip.iter().enumerate().filter(|s| !*s.1) {
                    let Some(e) = codebook.decode(b) else {
                        return;
                    };
                    let e = e as usize;
                    let Some(digits) = r.class_digits.get(e * per_word..(e + 1) * per_word) else {
                        return;
                    };
                    classes[j * row + p..][..per_word].copy_from_slice(digits);
                }
            }
            let mut i = 0;
            while i < per_word && p < parts {
                for (j, _) in skip.iter().enumerate().filter(|s| !*s.1) {
                    let class = usize::from(classes[j * row + p]);
                    let Some(Some(book_index)) = r.books.get(class).map(|books| books[pass]) else {
                        continue;
                    };
                    let start = offsets[j] + begin + p * packet_size;
                    let Some(destination) = buffer.get_mut(start..start + packet_size) else {
                        return;
                    };
                    let book = &books[usize::from(book_index)];
                    let ok = if r.kind == 0 {
                        partition_interleaved(book, b, destination)
                    } else {
                        partition_flat(book, b, destination)
                    };
                    if !ok {
                        return;
                    }
                }
                i += 1;
                p += 1;
            }
        }
    }
}

/// Residue format 0: vector values are spread across the partition with stride `len / dims`.
fn partition_interleaved(book: &Codebook, b: &mut Bits<'_>, destination: &mut [f32]) -> bool {
    let step = destination.len() / book.dimensions;
    for j in 0..step {
        let Some(e) = book.decode(b) else {
            return false;
        };
        for (k, &v) in book.row(e).iter().enumerate() {
            if let Some(d) = destination.get_mut(j + k * step) {
                *d += v;
            }
        }
    }
    true
}

/// Residue formats 1 and 2: vectors are laid out one after another.
fn partition_flat(book: &Codebook, b: &mut Bits<'_>, destination: &mut [f32]) -> bool {
    for chunk in destination.chunks_mut(book.dimensions) {
        let Some(e) = book.decode(b) else {
            return false;
        };
        for (d, &v) in chunk.iter_mut().zip(book.row(e)) {
            *d += v;
        }
    }
    true
}

// ---------------------------------------------------------------------------------------------
// Inverse MDCT
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
struct Complex {
    real: f32,
    imaginary: f32,
}

impl Complex {
    #[inline]
    fn multiply(self, w: Self) -> Self {
        Self {
            real: self.real * w.real - self.imaginary * w.imaginary,
            imaginary: self.real * w.imaginary + self.imaginary * w.real,
        }
    }
}

/// Tables for one block size `n`.
#[derive(Debug)]
struct Transform {
    /// `exp(-i pi (k + 1/8) / (n/2))` for `k < n/4`: pre- and post-twiddle of the DCT-IV.
    twiddle: Vec<Complex>,
    /// FFT twiddles stage by stage: the stage with half-size `h` uses `[h - 1..2h - 1]`.
    stage_twiddles: Vec<Complex>,
    /// Bit-reversal permutation of `n/4` points.
    bitrev: Vec<u32>,
    /// Rising window slope of length `n/2`, used when `n` is the smaller of two overlapping blocks.
    window: Vec<f32>,
}

impl Transform {
    fn new(n: usize) -> Self {
        let m = n / 2;
        let p = m / 2;
        let twiddle = (0..p)
            .map(|k| {
                let a = -PI * (k as f64 + 0.125) / m as f64;
                Complex {
                    real: a.cos() as f32,
                    imaginary: a.sin() as f32,
                }
            })
            .collect();
        let mut stage_twiddles = Vec::with_capacity(p);
        let mut h = 1;
        while h < p {
            stage_twiddles.extend((0..h).map(|k| {
                let a = -PI * k as f64 / h as f64;
                Complex {
                    real: a.cos() as f32,
                    imaginary: a.sin() as f32,
                }
            }));
            h *= 2;
        }
        let bits = p.trailing_zeros();
        let bitrev = (0..p as u32)
            .map(|i| {
                if bits == 0 {
                    0
                } else {
                    i.reverse_bits() >> (32 - bits)
                }
            })
            .collect();
        let window = (0..m)
            .map(|k| {
                let x = (k as f64 + 0.5) / m as f64 * PI / 2.0;
                (PI / 2.0 * x.sin().powi(2)).sin() as f32
            })
            .collect();
        Self {
            twiddle,
            stage_twiddles,
            bitrev,
            window,
        }
    }

    /// DCT-IV of `x` (`n/2` values) into `u`, using `z` (`n/4` points) as scratch.
    fn dct4(&self, x: &[f32], u: &mut [f32], z: &mut [Complex]) {
        let m = x.len();
        for (k, (&w, &r)) in self.twiddle.iter().zip(&self.bitrev).enumerate() {
            let v = Complex {
                real: x[2 * k],
                imaginary: x[m - 1 - 2 * k],
            };
            z[r as usize] = v.multiply(w);
        }
        let p = z.len();
        let mut h = 1;
        while h < p {
            let twiddles = &self.stage_twiddles[h - 1..2 * h - 1];
            for block in z.chunks_exact_mut(2 * h) {
                let (low_index, high_index) = block.split_at_mut(h);
                for ((a, b), &w) in low_index.iter_mut().zip(high_index.iter_mut()).zip(twiddles) {
                    let t = b.multiply(w);
                    *b = Complex {
                        real: a.real - t.real,
                        imaginary: a.imaginary - t.imaginary,
                    };
                    *a = Complex {
                        real: a.real + t.real,
                        imaginary: a.imaginary + t.imaginary,
                    };
                }
            }
            h *= 2;
        }
        for (k, (&v, &w)) in z.iter().zip(&self.twiddle).enumerate() {
            let r = v.multiply(w);
            u[2 * k] = r.real;
            u[m - 1 - 2 * k] = -r.imaginary;
        }
    }
}

/// Tables for block size `n` (a power of two from 64 to 8192), built once per process.
fn transform(n: usize) -> &'static Transform {
    /// Indexed by the block size's exponent, 6 to 13.
    const TABLE_COUNT: usize = 14;
    const SMALLEST_BLOCK_EXPONENT: usize = 6;
    const LARGEST_BLOCK_EXPONENT: usize = 13;
    static TABLES: [OnceLock<Transform>; TABLE_COUNT] = [const { OnceLock::new() }; TABLE_COUNT];
    let log = (n.trailing_zeros() as usize).clamp(SMALLEST_BLOCK_EXPONENT, LARGEST_BLOCK_EXPONENT);
    TABLES[log].get_or_init(|| Transform::new(1 << log))
}

/// Writes the overlap of the previous block's right half `r` with the current left half `l`
/// into channel `oc` of interleaved `pcm`: from the centre of the previous block to the centre
/// of the current one. `window` is the rising slope of the smaller block.
fn overlap_add(r: &[f32], l: &[f32], window: &[f32], pcm: &mut [f32], channels: usize, oc: usize) {
    let (hp, hc, ov) = (r.len(), l.len(), window.len());
    // The slope is centred on both halves' centres; before it only the previous block
    // sounds, after it only the current one.
    let a = hp / 2 - ov / 2;
    let l0 = hc / 2 - ov / 2;
    let mut frames = pcm.chunks_exact_mut(channels);
    // Each zip starts with the finite slice so no frame is skipped when it runs out.
    for (&v, f) in r[..a].iter().zip(frames.by_ref()) {
        f[oc] = v;
    }
    let slope = r[a..a + ov]
        .iter()
        .zip(&l[l0..l0 + ov])
        .zip(window.iter().zip(window.iter().rev()));
    for (((&rv, &left_value), (&wr, &wf)), f) in slope.zip(frames.by_ref()) {
        f[oc] = rv * wf + left_value * wr;
    }
    for (&v, f) in l[l0 + ov..].iter().zip(frames) {
        f[oc] = v;
    }
}

// ---------------------------------------------------------------------------------------------
// Packet decoding
// ---------------------------------------------------------------------------------------------

/// Decoder scratch, sized for the long block when the stream opens.
#[derive(Debug)]
struct State {
    /// Per-channel stride: half the long block size.
    stride: usize,
    spectrum: Vec<f32>,
    floor: Vec<f32>,
    floor_used: Vec<bool>,
    no_residue: Vec<bool>,
    interleave: Vec<f32>,
    classes: Vec<u8>,
    z: Vec<Complex>,
    u: Vec<f32>,
    left: Vec<f32>,
    /// Right half of each channel's previous inverse MDCT output, not yet windowed.
    saved: Vec<f32>,
    /// Half the previous block size, when there is a previous block to overlap.
    previous_half: Option<usize>,
    /// The last packet's output, interleaved in output channel order.
    pcm: Vec<f32>,
    /// Output position of each Vorbis channel.
    out_position: Vec<usize>,
}

/// ffmpeg's channel order for each Vorbis channel layout: entry `k` is the Vorbis channel
/// written at output position `k`.
fn output_positions(channels: usize) -> Vec<usize> {
    let order: &[usize] = match channels {
        3 => &[0, 2, 1],
        5 => &[0, 2, 1, 3, 4],
        6 => &[0, 2, 1, 5, 3, 4],
        7 => &[0, 2, 1, 6, 5, 3, 4],
        8 => &[0, 2, 1, 7, 5, 6, 3, 4],
        _ => &[],
    };
    let mut position: Vec<usize> = (0..channels).collect();
    for (k, &v) in order.iter().enumerate() {
        position[v] = k;
    }
    position
}

impl State {
    fn new(s: &Setup) -> Self {
        // Build the lazily created tables now, so `read` never allocates.
        transform(s.blocksize[0]);
        transform(s.blocksize[1]);
        floor1_decibels();
        let ch = s.channels;
        let stride = s.blocksize[1] / 2;
        let classes = s
            .residues
            .iter()
            .map(|r| {
                let (vectors, length) = if r.kind == 2 {
                    (1, ch * stride)
                } else {
                    (ch, stride)
                };
                let parts = r.end.min(length).saturating_sub(r.begin.min(length)) / r.partition_size;
                vectors * (parts + s.books[usize::from(r.classbook)].dimensions)
            })
            .max()
            .unwrap_or(0);
        Self {
            stride,
            spectrum: vec![0.0; ch * stride],
            floor: vec![0.0; ch * stride],
            floor_used: vec![false; ch],
            no_residue: vec![false; ch],
            interleave: vec![0.0; ch * stride],
            classes: vec![0; classes],
            z: vec![Complex::default(); stride / 2],
            u: vec![0.0; stride],
            left: vec![0.0; stride],
            saved: vec![0.0; ch * stride],
            previous_half: None,
            pcm: vec![0.0; ch * stride],
            out_position: output_positions(ch),
        }
    }

    /// Decodes one audio packet into `pcm` and returns the frames it completes (none for the
    /// first packet after a reset). A corrupt packet decodes as silence.
    fn decode(&mut self, s: &Setup, packet: &[u8]) -> usize {
        let mut b = Bits::new(packet);
        let audio = !b.bit();
        let mode = s.modes.get(b.read(s.mode_bits) as usize).copied();
        let Some(mode) = mode.filter(|_| audio) else {
            return 0;
        };
        let n = s.blocksize[usize::from(mode.long)];
        let m = n / 2;
        if mode.long {
            // Previous and next window flags: the actual neighbours decide the overlap.
            b.read(2);
        }
        if b.end_of_packet || !self.decode_spectrum(s, &mut b, mode, m) {
            for c in 0..s.channels {
                self.spectrum[c * self.stride..][..m].fill(0.0);
            }
        }
        self.synthesize(s, n)
    }

    fn decode_spectrum(&mut self, s: &Setup, b: &mut Bits<'_>, mode: Mode, m: usize) -> bool {
        let Some(map) = s.mappings.get(usize::from(mode.mapping)) else {
            return false;
        };
        let stride = self.stride;
        for (c, &sub) in map.multiplexer.iter().enumerate() {
            let floor = usize::from(map.submaps[usize::from(sub)].0);
            let out = &mut self.floor[c * stride..][..m];
            let used = match &s.floors[floor] {
                Floor::Zero(f) => floor0_decode(f, &s.books, b, out, mode.long),
                Floor::One(f) => floor1_decode(f, &s.books, b, out),
            };
            self.floor_used[c] = used;
            self.no_residue[c] = !used;
        }
        for &(magnitude_channel, angle_channel) in &map.coupling {
            let (magnitude_channel, angle_channel) = (usize::from(magnitude_channel), usize::from(angle_channel));
            if !self.no_residue[magnitude_channel] || !self.no_residue[angle_channel] {
                self.no_residue[magnitude_channel] = false;
                self.no_residue[angle_channel] = false;
            }
        }
        for c in 0..s.channels {
            self.spectrum[c * stride..][..m].fill(0.0);
        }
        for (si, &(_, residue)) in map.submaps.iter().enumerate() {
            let mut channels = [0usize; CHANNEL_CAPACITY];
            let mut skip = [false; CHANNEL_CAPACITY];
            let mut count = 0;
            for (c, &sub) in map.multiplexer.iter().enumerate() {
                if usize::from(sub) == si {
                    channels[count] = c;
                    skip[count] = self.no_residue[c];
                    count += 1;
                }
            }
            decode_residue(
                &s.residues[usize::from(residue)],
                &s.books,
                b,
                &mut self.spectrum,
                stride,
                &mut self.interleave,
                &mut self.classes,
                &channels[..count],
                &skip[..count],
                m,
            );
        }
        for &(magnitude_channel, angle_channel) in map.coupling.iter().rev() {
            let (magnitude_channel, angle_channel) = (usize::from(magnitude_channel) * stride, usize::from(angle_channel) * stride);
            let (mags, angs) = if magnitude_channel < angle_channel {
                let (x, y) = self.spectrum.split_at_mut(angle_channel);
                (&mut x[magnitude_channel..magnitude_channel + m], &mut y[..m])
            } else {
                let (x, y) = self.spectrum.split_at_mut(magnitude_channel);
                (&mut y[..m], &mut x[angle_channel..angle_channel + m])
            };
            for (mv, av) in mags.iter_mut().zip(angs.iter_mut()) {
                let (magnitude, angle) = (*mv, *av);
                (*mv, *av) = if magnitude > 0.0 {
                    if angle > 0.0 {
                        (magnitude, magnitude - angle)
                    } else {
                        (magnitude + angle, magnitude)
                    }
                } else if angle > 0.0 {
                    (magnitude, magnitude + angle)
                } else {
                    (magnitude - angle, magnitude)
                };
            }
        }
        for c in 0..s.channels {
            let specification = &mut self.spectrum[c * stride..][..m];
            if self.floor_used[c] {
                for (v, &f) in specification.iter_mut().zip(&self.floor[c * stride..][..m]) {
                    *v *= f;
                }
            } else {
                specification.fill(0.0);
            }
        }
        true
    }

    /// Inverse MDCT of every channel and overlap-add with the previous block.
    fn synthesize(&mut self, s: &Setup, n: usize) -> usize {
        let m = n / 2;
        let h = m / 2;
        let t = transform(n);
        let stride = self.stride;
        let ch = s.channels;
        let frames = self.previous_half.map_or(0, |hp| hp / 2 + h);
        let window = self
            .previous_half
            .map(|hp| transform(2 * hp.min(m)).window.as_slice());
        for c in 0..ch {
            let u = &mut self.u[..m];
            t.dct4(&self.spectrum[c * stride..][..m], u, &mut self.z[..h]);
            let left = &mut self.left[..m];
            for j in 0..h {
                left[j] = u[j + h];
                left[h + j] = -u[m - 1 - j];
            }
            let saved = &mut self.saved[c * stride..][..stride];
            if let (Some(hp), Some(window)) = (self.previous_half, window) {
                overlap_add(&saved[..hp], left, window, &mut self.pcm, ch, self.out_position[c]);
            }
            for j in 0..h {
                saved[j] = -u[h - 1 - j];
                saved[h + j] = -u[j];
            }
        }
        self.previous_half = Some(m);
        frames
    }
}

// ---------------------------------------------------------------------------------------------
// Stream
// ---------------------------------------------------------------------------------------------

impl Setup {
    /// Whether an audio packet uses the long block; `None` when it is not a decodable audio
    /// packet (such packets produce nothing and are left out of the timeline).
    fn block_flag(&self, packet: &[u8]) -> Option<bool> {
        let mut b = Bits::new(packet);
        if packet.is_empty() || b.bit() {
            return None;
        }
        let mode = self.modes.get(b.read(self.mode_bits) as usize)?;
        (!b.end_of_packet).then_some(mode.long)
    }
}

/// Where an audio packet's bytes are.
#[derive(Debug, Clone, Copy)]
struct AudioPacket {
    start: usize,
    len: usize,
    joined: bool,
}

/// An open Ogg Vorbis stream.
struct VorbisSource {
    data: Vec<u8>,
    joined: Vec<u8>,
    packets: Vec<AudioPacket>,
    /// Decoded-sample position where each packet's output ends (the first packet outputs nothing).
    ends: Vec<u64>,
    /// Decoded-sample position where output stops (end padding removed).
    stop: u64,
    setup: Setup,
    state: State,
    /// Next packet to decode.
    next: usize,
    /// Decoded-sample position before which output is discarded (seek pre-roll).
    keep_from: u64,
    pcm_position: usize,
    pcm_length: usize,
}

impl fmt::Debug for VorbisSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VorbisSource")
            .field("channels", &self.setup.channels)
            .field("rate", &self.setup.rate)
            .field("blocksize", &self.setup.blocksize)
            .field("packets", &self.packets.len())
            .field("stop", &self.stop)
            .field("next", &self.next)
            .finish_non_exhaustive()
    }
}

impl VorbisSource {
    fn new(data: Vec<u8>) -> Result<Self, CodecError> {
        let ogg_stream = read_ogg(&data, usize::MAX);
        let Some(&[id, _comment, setup_packet]) = ogg_stream.packets.get(..HEADER_PACKETS) else {
            return Err(invalid("missing Vorbis headers"));
        };
        let (channels, rate, blocksize) = parse_identification(ogg_stream.bytes(&data, &id))?;
        let setup = parse_setup(ogg_stream.bytes(&data, &setup_packet), channels, rate, blocksize)?;

        let mut packets = Vec::with_capacity(ogg_stream.packets.len() - HEADER_PACKETS);
        let mut ends = Vec::with_capacity(ogg_stream.packets.len() - HEADER_PACKETS);
        // (packet index, granule, on an end-of-stream page) of the last two audio-page granules.
        let mut before_last: Option<(usize, u64, bool)> = None;
        let mut last_granule: Option<(usize, u64, bool)> = None;
        let mut previous: Option<usize> = None;
        let mut total = 0u64;
        for p in &ogg_stream.packets[HEADER_PACKETS..] {
            if let Some(long) = setup.block_flag(ogg_stream.bytes(&data, p)) {
                let bs = blocksize[usize::from(long)];
                if let Some(previous) = previous {
                    total += (previous / 4 + bs / 4) as u64;
                }
                previous = Some(bs);
                packets.push(AudioPacket {
                    start: p.start,
                    len: p.len,
                    joined: p.joined,
                });
                ends.push(total);
            }
            if let Some(g) = p.granule
                && !packets.is_empty()
            {
                before_last = last_granule.replace((packets.len() - 1, g, p.eos));
            }
        }

        // Trimming follows ffmpeg, whose output this decoder must match sample for sample.
        // Nothing is dropped at the start, whatever the first granule says. The granule of
        // the page before the end-of-stream page anchors the final page's packets, and the
        // end-of-stream granule cuts the final packet short, but only when the excess is
        // positive and fits within that packet's output. A stream with a single audio page
        // has no anchor and is not trimmed at all.
        let mut stop = total;
        if let (Some((j, g0, false)), Some((k, g, true))) = (before_last, last_granule)
            && k + 1 == ends.len()
        {
            let offset = i128::from(g0) - i128::from(ends[j]);
            let excess = i128::from(total) + offset - i128::from(g);
            let last = total - if k > 0 { ends[k - 1] } else { 0 };
            if excess > 0 && excess <= i128::from(last) {
                stop = total - excess as u64;
            }
        }
        let state = State::new(&setup);
        Ok(Self {
            joined: ogg_stream.joined,
            data,
            packets,
            ends,
            stop,
            setup,
            state,
            next: 0,
            keep_from: 0,
            pcm_position: 0,
            pcm_length: 0,
        })
    }
}

impl PcmSource for VorbisSource {
    fn channels(&self) -> usize {
        self.setup.channels
    }

    fn sample_rate(&self) -> u32 {
        self.setup.rate
    }

    fn frames(&self) -> Option<u64> {
        Some(self.stop)
    }

    fn seek(&mut self, frame: u64) -> Result<(), CodecError> {
        self.pcm_position = 0;
        self.pcm_length = 0;
        self.state.previous_half = None;
        let target = frame;
        if target >= self.stop {
            self.next = self.packets.len();
            return Ok(());
        }
        // The packet whose output holds `target`, decoded after one packet of pre-roll that
        // only primes the overlap.
        let i = self.ends.partition_point(|&e| e <= target);
        self.next = i.saturating_sub(1);
        self.keep_from = target;
        Ok(())
    }

    fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.setup.channels;
        let want = out.len() / ch * ch;
        let mut written = 0;
        while written < want {
            if self.pcm_position < self.pcm_length {
                let n = (self.pcm_length - self.pcm_position).min(want - written);
                out[written..written + n]
                    .copy_from_slice(&self.state.pcm[self.pcm_position..self.pcm_position + n]);
                written += n;
                self.pcm_position += n;
                continue;
            }
            let i = self.next;
            let Some(&p) = self.packets.get(i) else {
                break;
            };
            let end = self.ends[i];
            if end > self.stop && i > 0 && self.ends[i - 1] >= self.stop {
                self.next = self.packets.len();
                break;
            }
            self.next += 1;
            let source = if p.joined { &self.joined } else { &self.data };
            let bytes = source.get(p.start..p.start + p.len).unwrap_or(&[]);
            let frames = self.state.decode(&self.setup, bytes) as u64;
            if frames == 0 {
                continue;
            }
            let start = end.saturating_sub(frames);
            let low_index = start.max(self.keep_from);
            let high_index = end.min(self.stop);
            if low_index < high_index {
                self.pcm_position = (low_index - start) as usize * ch;
                self.pcm_length = (high_index - start) as usize * ch;
            }
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dct4_matches_definition() {
        for log in 6..=11 {
            let n = 1usize << log;
            let m = n / 2;
            let x: Vec<f32> = (0..m)
                .map(|i| ((i * 7919 % 113) as f32 / 56.0) - 1.0)
                .collect();
            let mut u = vec![0f32; m];
            let mut z = vec![Complex::default(); m / 2];
            transform(n).dct4(&x, &mut u, &mut z);
            for (k, &got) in u.iter().enumerate() {
                let want: f64 = x
                    .iter()
                    .enumerate()
                    .map(|(j, &v)| {
                        f64::from(v) * (PI / m as f64 * (k as f64 + 0.5) * (j as f64 + 0.5)).cos()
                    })
                    .sum();
                assert!(
                    (f64::from(got) - want).abs() < 2e-3,
                    "n={n} k={k} got={got} want={want}"
                );
            }
        }
    }

    #[test]
    fn huffman_follows_specification_example() {
        // The specification's example: lengths 2 4 4 4 4 2 3 3 give
        // 00 0100 0101 0110 0111 10 110 111.
        let (fast_bits, fast, long) = build_huffman(&[2, 4, 4, 4, 4, 2, 3, 3]).unwrap();
        let book = Codebook {
            dimensions: 1,
            entries: 8,
            fast_bits,
            fast,
            long,
            vq: Vec::new(),
        };
        let codes = ["00", "0100", "0101", "0110", "0111", "10", "110", "111"];
        for (entry, code) in codes.iter().enumerate() {
            let mut packed = 0u32;
            for (i, c) in code.bytes().enumerate() {
                packed |= u32::from(c - b'0') << i;
            }
            let bytes = packed.to_le_bytes();
            let mut b = Bits::new(&bytes);
            assert_eq!(book.decode(&mut b), Some(entry as u32));
            assert_eq!(b.position, code.len());
        }
    }

    #[test]
    fn huffman_long_codes() {
        let mut lengths = vec![1u8];
        lengths.extend(2..=20u8);
        lengths.push(20);
        let (fast_bits, fast, long) = build_huffman(&lengths).unwrap();
        let book = Codebook {
            dimensions: 1,
            entries: lengths.len(),
            fast_bits,
            fast,
            long,
            vq: Vec::new(),
        };
        // Entry k < 20 is k ones then a zero; the last two are 19 ones then 0 or 1.
        for entry in 0..lengths.len() {
            let length = usize::from(lengths[entry]);
            let ones = if entry + 1 == lengths.len() {
                length
            } else {
                length - 1
            };
            let packed = (1u32 << ones) - 1;
            let bytes = packed.to_le_bytes();
            let mut b = Bits::new(&bytes);
            assert_eq!(book.decode(&mut b), Some(entry as u32), "entry {entry}");
            assert_eq!(b.position, length);
        }
    }
}
