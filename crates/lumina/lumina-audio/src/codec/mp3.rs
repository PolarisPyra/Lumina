//! MPEG audio decoder: MPEG-1, MPEG-2 (LSF) and MPEG-2.5, Layers I, II and III.
//!
//! Written from ISO/IEC 11172-3 and ISO/IEC 13818-3. The whole file is indexed when it opens:
//! `ID3v2` tags (with footers) at the start and `ID3v1`/`APEv2` tags at the end are skipped, junk
//! between frames is resynchronised, and a Xing/Info or VBRI frame is dropped from the audio.
//!
//! Gapless trimming follows the LAME tag exactly as ffmpeg applies it: the first
//! `encoder delay + 529` decoded samples are dropped, and the decoded range
//! `[frames * spf - padding + 529, frames * spf)` is dropped at the end (`frames` from the Xing
//! header). Streams without a LAME tag are not trimmed, which is also what ffmpeg does.
//!
//! Seeking decodes from an earlier frame and discards it: the Layer III bit reservoir is refilled
//! from the frames before the target, then one frame (two for Layer I) is decoded so the IMDCT
//! overlap and the synthesis filterbank hold exactly the state a sequential decode has.

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    reason = "bitstream fields are a few bits wide and sample positions fit in usize; DSP tables are computed in f64 and stored as f32"
)]
#![expect(
    clippy::many_single_char_names,
    clippy::needless_range_loop,
    reason = "the transforms and dequantisers use the specification's index notation and walk several parallel arrays"
)]

use super::{BitReader, CodecError, PcmSource};

use std::f64::consts::PI;
use std::fmt;
use std::sync::OnceLock;

/// ffmpeg's decoder delay (`528 + 1`) that the LAME tag's encoder delay does not include.
const DECODER_DELAY: u64 = 529;
/// Bytes kept for the Layer III bit reservoir (`main_data_begin` reaches at most 511 bytes back).
const RESERVOIR_CAPACITY: usize = 4096;
/// Bytes of main data to replay before a seek target (more than any `main_data_begin`).
const RESERVOIR_PRIME: usize = 512;
/// How far past the tags `probe` looks for a frame header.
const PROBE_WINDOW: usize = 64 * 1024;
/// Bytes of a frame header.
const HEADER_SIZE: usize = 4;
/// Bytes of the optional checksum after the header.
const CRC_SIZE: usize = 2;
/// Bytes of a header with its checksum.
const PROTECTED_HEADER_SIZE: usize = 6;
const HEADER_BITS: usize = 32;
const PROTECTED_HEADER_BITS: usize = 48;

/// Byte offsets and flags of an `ID3v2` tag header.
mod id3v2_header {
    pub const VERSION: usize = 3;
    pub const REVISION: usize = 4;
    pub const FLAGS: usize = 5;
    /// Four synchsafe bytes: seven bits each, the top bit clear.
    pub const BODY_SIZE: usize = 6;
    pub const SIZE: usize = 10;
    pub const FOOTER_SIZE: usize = 10;
    /// Flag: a footer follows the body.
    pub const HAS_FOOTER: u8 = 0x10;
    /// Never used as a version or revision number.
    pub const INVALID_VERSION: u8 = 0xff;
    pub const SYNCHSAFE_TOP_BIT: u8 = 0x80;
    pub const SYNCHSAFE_BITS: u32 = 7;
}
/// Size of the `ID3v1` tag at the end of a file.
const ID3V1_SIZE: usize = 128;
/// Distance from the end of the `ID3v1` tag to the end of its `TAG` marker.
const ID3V1_MARKER_END: usize = 125;
/// The `APEv2` footer: distances of its fields from the end of the tag.
mod ape_footer {
    pub const SIZE: usize = 32;
    /// Also the end of the `APETAGEX` marker.
    pub const VERSION: usize = 24;
    /// Size of the items and the footer, without the header.
    pub const TAG_SIZE: usize = 20;
    pub const FLAGS: usize = 12;
    /// Flag: the tag also starts with a 32-byte header.
    pub const HAS_HEADER: usize = 0x8000_0000;
}

// ---------------------------------------------------------------------------------------------
// Frame headers
// ---------------------------------------------------------------------------------------------

/// Fields of the 32-bit frame header (ISO/IEC 11172-3 section 2.4.1.3).
mod header_word {
    pub const SYNC_SHIFT: u32 = 21;
    pub const SYNC: u32 = 0x7ff;
    pub const VERSION_SHIFT: u32 = 19;
    pub const VERSION_MASK: u32 = 3;
    pub const LAYER_SHIFT: u32 = 17;
    pub const LAYER_MASK: u32 = 3;
    /// The bit is 0 when a checksum follows the header.
    pub const PROTECTION_SHIFT: u32 = 16;
    pub const BITRATE_SHIFT: u32 = 12;
    pub const BITRATE_MASK: u32 = 15;
    pub const SAMPLE_RATE_SHIFT: u32 = 10;
    pub const SAMPLE_RATE_MASK: u32 = 3;
    pub const PADDING_SHIFT: u32 = 9;
    pub const MODE_SHIFT: u32 = 6;
    pub const MODE_MASK: u32 = 3;
    pub const MODE_EXTENSION_SHIFT: u32 = 4;
    pub const MODE_EXTENSION_MASK: u32 = 3;
}

/// The same fields within the single header bytes.
mod header_byte {
    /// First byte.
    pub const SYNC: u8 = 0xff;
    /// Second byte: the last three sync bits.
    pub const SYNC_MASK: u8 = 0xe0;
    pub const VERSION_MASK: u8 = 0x18;
    pub const RESERVED_VERSION: u8 = 0x08;
    pub const LAYER_MASK: u8 = 0x06;
    /// Third byte.
    pub const BITRATE_MASK: u8 = 0xf0;
    pub const SAMPLE_RATE_MASK: u8 = 0x0c;
    pub const RESERVED_SAMPLE_RATE: u8 = 0x0c;
}

/// Channel mode: joint stereo.
const MODE_JOINT_STEREO: u8 = 1;
/// Channel mode: single channel.
const MODE_MONO: u8 = 3;
/// Layer III mode extension bit: intensity stereo is on.
const MODE_EXTENSION_INTENSITY: u8 = 1;
/// Layer III mode extension bit: mid/side stereo is on.
const MODE_EXTENSION_MID_SIDE: u8 = 2;

const FORBIDDEN_BITRATE_INDEX: usize = 15;
const RESERVED_SAMPLE_RATE_INDEX: usize = 3;
/// Row of `BITRATES` for MPEG-2/2.5 Layer I.
const LOW_SAMPLING_LAYER1_BITRATES: usize = 3;
/// Row of `BITRATES` for MPEG-2/2.5 Layers II and III.
const LOW_SAMPLING_BITRATES: usize = 4;
/// First MPEG-2 entry of `SAMPLE_RATES`.
const MPEG2_SAMPLE_RATES: usize = 3;
/// First MPEG-2.5 entry of `SAMPLE_RATES`.
const MPEG25_SAMPLE_RATES: usize = 6;

/// Samples per channel in one frame.
const LAYER1_FRAME_SAMPLES: usize = 384;
const LOW_SAMPLING_LAYER3_FRAME_SAMPLES: usize = 576;
const FRAME_SAMPLES: usize = 1152;
/// Frame length is `factor * kbit/s / sample rate` slots: 384 samples in 4-byte slots.
const LAYER1_LENGTH_FACTOR: u32 = 12_000;
const LAYER1_SLOT_SIZE: u32 = 4;
/// 576 samples in 1-byte slots.
const LOW_SAMPLING_LAYER3_LENGTH_FACTOR: u32 = 72_000;
/// 1152 samples in 1-byte slots.
const LENGTH_FACTOR: u32 = 144_000;

/// Bytes of the Layer III side information.
mod side_info_size {
    pub const MONO: usize = 17;
    pub const STEREO: usize = 32;
    pub const LOW_SAMPLING_MONO: usize = 9;
    pub const LOW_SAMPLING_STEREO: usize = 17;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Version {
    Mpeg1,
    Mpeg2,
    Mpeg25,
}

/// Bitrates in kbit/s: MPEG-1 Layer I, II, III, then MPEG-2/2.5 Layer I and Layer II/III.
#[rustfmt::skip]
const BITRATES: [[u16; 15]; 5] = [
    [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448],
    [0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384],
    [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
    [0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256],
    [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
];

/// Sample rates by combined index: MPEG-1 (0..3), MPEG-2 (3..6), MPEG-2.5 (6..9).
const SAMPLE_RATES: [u32; 9] = [44100, 48000, 32000, 22050, 24000, 16000, 11025, 12000, 8000];

#[derive(Debug, Clone, Copy)]
struct Header {
    version: Version,
    layer: u8,
    crc: bool,
    /// kbit/s.
    bitrate: u32,
    sr_index: usize,
    mode: u8,
    mode_extension: u8,
    frame_length: usize,
}

impl Header {
    /// Parses the 4-byte header at the start of `bytes`. Free-format streams are not accepted.
    fn parse(bytes: &[u8]) -> Option<Self> {
        let word: [u8; HEADER_SIZE] = bytes.get(..HEADER_SIZE)?.try_into().ok()?;
        let h = u32::from_be_bytes(word);
        if h >> header_word::SYNC_SHIFT != header_word::SYNC {
            return None;
        }
        let version = match (h >> header_word::VERSION_SHIFT) & header_word::VERSION_MASK {
            0 => Version::Mpeg25,
            2 => Version::Mpeg2,
            3 => Version::Mpeg1,
            _ => return None,
        };
        let layer = match (h >> header_word::LAYER_SHIFT) & header_word::LAYER_MASK {
            1 => 3,
            2 => 2,
            3 => 1,
            _ => return None,
        };
        let br_index = ((h >> header_word::BITRATE_SHIFT) & header_word::BITRATE_MASK) as usize;
        let sr_bits = ((h >> header_word::SAMPLE_RATE_SHIFT) & header_word::SAMPLE_RATE_MASK) as usize;
        if br_index == 0 || br_index == FORBIDDEN_BITRATE_INDEX || sr_bits == RESERVED_SAMPLE_RATE_INDEX {
            return None;
        }
        let sr_index = sr_bits
            + match version {
                Version::Mpeg1 => 0,
                Version::Mpeg2 => MPEG2_SAMPLE_RATES,
                Version::Mpeg25 => MPEG25_SAMPLE_RATES,
            };
        let row = match (version, layer) {
            (Version::Mpeg1, l) => usize::from(l) - 1,
            (_, 1) => LOW_SAMPLING_LAYER1_BITRATES,
            _ => LOW_SAMPLING_BITRATES,
        };
        let bitrate = u32::from(BITRATES[row][br_index]);
        let rate = SAMPLE_RATES[sr_index];
        let padding = (h >> header_word::PADDING_SHIFT) & 1;
        let frame_length = match layer {
            1 => (LAYER1_LENGTH_FACTOR * bitrate / rate + padding) * LAYER1_SLOT_SIZE,
            3 if version != Version::Mpeg1 => LOW_SAMPLING_LAYER3_LENGTH_FACTOR * bitrate / rate + padding,
            _ => LENGTH_FACTOR * bitrate / rate + padding,
        } as usize;
        Some(Self {
            version,
            layer,
            crc: (h >> header_word::PROTECTION_SHIFT) & 1 == 0,
            bitrate,
            sr_index,
            mode: ((h >> header_word::MODE_SHIFT) & header_word::MODE_MASK) as u8,
            mode_extension: ((h >> header_word::MODE_EXTENSION_SHIFT) & header_word::MODE_EXTENSION_MASK) as u8,
            frame_length,
        })
    }

    fn low_sampling(&self) -> bool {
        self.version != Version::Mpeg1
    }

    fn channels(&self) -> usize {
        if self.mode == MODE_MONO { 1 } else { 2 }
    }

    fn joint(&self) -> bool {
        self.mode == MODE_JOINT_STEREO
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATES[self.sr_index]
    }

    fn samples_per_frame(&self) -> usize {
        match self.layer {
            1 => LAYER1_FRAME_SAMPLES,
            3 if self.low_sampling() => LOW_SAMPLING_LAYER3_FRAME_SAMPLES,
            _ => FRAME_SAMPLES,
        }
    }

    fn side_info_length(&self) -> usize {
        match (self.low_sampling(), self.channels()) {
            (false, 1) => side_info_size::MONO,
            (false, _) => side_info_size::STEREO,
            (true, 1) => side_info_size::LOW_SAMPLING_MONO,
            (true, _) => side_info_size::LOW_SAMPLING_STEREO,
        }
    }

    /// Offset of the Layer III main data within the frame.
    fn main_data_offset(&self) -> usize {
        HEADER_SIZE + if self.crc { CRC_SIZE } else { 0 } + self.side_info_length()
    }

    /// Frames of one stream share version, layer, sample rate and channel count.
    fn compatible(&self, other: &Self) -> bool {
        self.version == other.version
            && self.layer == other.layer
            && self.sr_index == other.sr_index
            && self.channels() == other.channels()
    }
}

// ---------------------------------------------------------------------------------------------
// Container: tags, frame index, Xing/LAME
// ---------------------------------------------------------------------------------------------

/// Total size of an `ID3v2` tag (header, body and optional footer) at the start of `d`.
fn id3v2_size(d: &[u8]) -> Option<usize> {
    let h = d.get(..id3v2_header::SIZE)?;
    if &h[..id3v2_header::VERSION] != b"ID3" || h[id3v2_header::VERSION] == id3v2_header::INVALID_VERSION || h[id3v2_header::REVISION] == id3v2_header::INVALID_VERSION || h[id3v2_header::BODY_SIZE..id3v2_header::SIZE].iter().any(|b| b & id3v2_header::SYNCHSAFE_TOP_BIT != 0) {
        return None;
    }
    let body = h[id3v2_header::BODY_SIZE..id3v2_header::SIZE]
        .iter()
        .fold(0usize, |accumulated, &b| (accumulated << id3v2_header::SYNCHSAFE_BITS) | usize::from(b));
    Some(id3v2_header::SIZE + body + if h[id3v2_header::FLAGS] & id3v2_header::HAS_FOOTER != 0 { id3v2_header::FOOTER_SIZE } else { 0 })
}

/// Skips leading `ID3v2` tags; returns the offset of the first byte after them.
fn skip_id3v2(d: &[u8]) -> usize {
    let mut start = 0usize;
    while let Some(n) = d.get(start..).and_then(id3v2_size) {
        start = start.saturating_add(n);
    }
    start
}

/// The byte range that may hold audio frames: after `ID3v2`, before `ID3v1` and `APEv2`.
fn audio_bounds(d: &[u8]) -> (usize, usize) {
    let start = skip_id3v2(d).min(d.len());
    let mut end = d.len();
    loop {
        if end >= start + ID3V1_SIZE && &d[end - ID3V1_SIZE..end - ID3V1_MARKER_END] == b"TAG" {
            end -= ID3V1_SIZE;
            continue;
        }
        if end >= start + ape_footer::SIZE && &d[end - ape_footer::SIZE..end - ape_footer::VERSION] == b"APETAGEX" {
            let le32 = |p: usize| u32::from_le_bytes([d[p], d[p + 1], d[p + 2], d[p + 3]]) as usize;
            let size = le32(end - ape_footer::TAG_SIZE);
            let flags = le32(end - ape_footer::FLAGS);
            let total = size.saturating_add(if flags & ape_footer::HAS_HEADER != 0 { ape_footer::SIZE } else { 0 });
            if (ape_footer::SIZE..=end - start).contains(&total) {
                end -= total;
                continue;
            }
        }
        return (start, end);
    }
}

#[derive(Debug, Clone, Copy)]
struct FrameReference {
    offset: usize,
    len: usize,
}

/// A complete frame header at `p` that matches `reference` and fits before `end`.
fn frame_at(d: &[u8], p: usize, end: usize, reference: Option<&Header>) -> Option<Header> {
    let h = Header::parse(d.get(p..end)?)?;
    if reference.is_some_and(|r| !r.compatible(&h)) {
        return None;
    }
    (h.frame_length > HEADER_SIZE && p + h.frame_length <= end).then_some(h)
}

/// Finds the next frame that starts in `from..scan_end` and is followed by another matching
/// frame (or by the end of the data).
fn sync(
    d: &[u8],
    from: usize,
    scan_end: usize,
    end: usize,
    reference: Option<&Header>,
) -> Option<(usize, Header)> {
    let mut p = from;
    while p < scan_end && p + HEADER_SIZE <= end {
        if d[p] == header_byte::SYNC
            && d[p + 1] & header_byte::SYNC_MASK == header_byte::SYNC_MASK
            && let Some(h) = frame_at(d, p, end, reference)
        {
            let next = p + h.frame_length;
            if next + HEADER_SIZE > end || frame_at(d, next, end, Some(&h)).is_some() {
                return Some((p, h));
            }
        }
        p += 1;
    }
    None
}

/// Indexes every frame of the stream that starts with the first synchronised frame.
fn index_frames(d: &[u8], start: usize, end: usize) -> Option<(Header, Vec<FrameReference>)> {
    let (mut p, first) = sync(d, start, end, end, None)?;
    let mut frames = Vec::with_capacity((end - p) / first.frame_length + 1);
    while p + HEADER_SIZE <= end {
        if let Some(h) = frame_at(d, p, end, Some(&first)) {
            frames.push(FrameReference {
                offset: p,
                len: h.frame_length,
            });
            p += h.frame_length;
        } else if let Some((q, _)) = sync(d, p + 1, end, end, Some(&first)) {
            p = q;
        } else {
            break;
        }
    }
    Some((first, frames))
}

/// True when a free-format (bitrate index 0) header appears early in the data.
fn has_free_format(d: &[u8], start: usize, end: usize) -> bool {
    let scan = end.min(start.saturating_add(PROBE_WINDOW));
    (start..scan).any(|p| {
        d.get(p..p + HEADER_SIZE).is_some_and(|b| {
            b[0] == header_byte::SYNC
                && b[1] & header_byte::SYNC_MASK == header_byte::SYNC_MASK
                && b[1] & header_byte::VERSION_MASK != header_byte::RESERVED_VERSION
                && b[1] & header_byte::LAYER_MASK != 0
                && b[2] & header_byte::BITRATE_MASK == 0
                && b[2] & header_byte::SAMPLE_RATE_MASK != header_byte::RESERVED_SAMPLE_RATE
        })
    })
}

/// Offsets, flags and field sizes of a Xing/Info header, from its marker.
mod xing_header {
    pub const FLAGS: usize = 4;
    /// The optional fields follow in the order of their flags.
    pub const FIELDS: usize = 8;
    pub const HAS_FRAMES: u32 = 1;
    pub const HAS_BYTES: u32 = 2;
    pub const HAS_TABLE_OF_CONTENTS: u32 = 4;
    pub const HAS_QUALITY: u32 = 8;
    pub const FRAMES_SIZE: usize = 4;
    pub const BYTES_SIZE: usize = 4;
    pub const TABLE_OF_CONTENTS_SIZE: usize = 100;
    pub const QUALITY_SIZE: usize = 4;
}

/// The LAME tag after the Xing fields: 12 bits of encoder delay, then 12 bits of padding.
mod lame_tag {
    pub const GAPLESS: usize = 21;
    pub const GAPLESS_END: usize = 24;
    pub const DELAY_SHIFT: u32 = 12;
    pub const PADDING_MASK: u64 = 0xfff;
}

/// Offsets of the Fraunhofer VBRI header within its frame.
mod vbri_header {
    pub const MARKER: usize = 36;
    pub const FRAMES: usize = 50;
}

/// What a Xing/Info (with LAME tag) or VBRI header says about the stream.
#[derive(Debug, Clone, Copy, Default)]
struct VbrTag {
    /// Audio frames in the stream (the tag frame excluded).
    frames: Option<u64>,
    /// Encoder delay and padding in samples, from a LAME tag.
    gapless: Option<(u64, u64)>,
}

/// Recognises the metadata frame that LAME, ffmpeg and Fraunhofer encoders put first.
fn parse_vbr_tag(frame: &[u8], h: &Header) -> Option<VbrTag> {
    if h.layer != 3 {
        return None;
    }
    let be32 = |p: usize| {
        frame
            .get(p..p + 4)
            .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    };
    let offset = HEADER_SIZE + h.side_info_length();
    match frame.get(offset..offset + 4) {
        Some(b"Xing" | b"Info") => {
            let flags = be32(offset + xing_header::FLAGS).unwrap_or(0);
            let mut q = offset + xing_header::FIELDS;
            let mut tag = VbrTag::default();
            if flags & xing_header::HAS_FRAMES != 0 {
                tag.frames = be32(q).map(u64::from);
                q += xing_header::FRAMES_SIZE;
            }
            if flags & xing_header::HAS_BYTES != 0 {
                q += xing_header::BYTES_SIZE;
            }
            if flags & xing_header::HAS_TABLE_OF_CONTENTS != 0 {
                q += xing_header::TABLE_OF_CONTENTS_SIZE;
            }
            if flags & xing_header::HAS_QUALITY != 0 {
                q += xing_header::QUALITY_SIZE;
            }
            if matches!(frame.get(q..q + 4), Some(b"LAME" | b"Lavf" | b"Lavc"))
                && let Some(b) = frame.get(q + lame_tag::GAPLESS..q + lame_tag::GAPLESS_END)
            {
                let v = (u64::from(b[0]) << 16) | (u64::from(b[1]) << 8) | u64::from(b[2]);
                tag.gapless = Some((v >> lame_tag::DELAY_SHIFT, v & lame_tag::PADDING_MASK));
            }
            Some(tag)
        }
        _ if frame.get(vbri_header::MARKER..vbri_header::MARKER + 4) == Some(b"VBRI") => Some(VbrTag {
            frames: be32(vbri_header::FRAMES).map(u64::from),
            gapless: None,
        }),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------
// Layer III constant tables
// ---------------------------------------------------------------------------------------------

/// Frequency lines of one channel in one granule.
const GRANULE_LINES: usize = 576;
/// Subbands of the polyphase filterbank, and samples per time slot.
const SUBBANDS: usize = 32;
/// Lines per subband, and time slots per granule.
const SUBBAND_LINES: usize = 18;
const LONG_WINDOW_LENGTH: usize = 36;
const SHORT_WINDOW_LENGTH: usize = 12;
/// Short windows of one granule.
const SHORT_WINDOWS: usize = 3;
/// Lines per subband of one short window, and the distance between two short windows.
const SHORT_BLOCK_LINES: usize = 6;
/// Where the first short window starts within the 36 outputs of a block.
const FIRST_SHORT_WINDOW: usize = 6;
/// Overlap slots that a short block adds to.
const SHORT_BLOCK_OVERLAP: usize = 12;
const BLOCK_TYPES: usize = 4;
const BLOCK_TYPE_MASK: u8 = 3;
const BLOCK_TYPE_SHORT: u8 = 2;

/// Scalefactor bands of a long block.
const LONG_BANDS: usize = 22;
/// The last long band has no scalefactor in the stream.
const LAST_LONG_BAND: usize = 21;
const LAST_CODED_LONG_BAND: usize = 20;
/// Scalefactor bands of a short block.
const SHORT_BANDS: usize = 13;
/// The last short band has no scalefactor in the stream.
const LAST_SHORT_BAND: usize = 12;
const LAST_CODED_SHORT_BAND: usize = 11;
/// Long bands at the start of a mixed block.
const MIXED_LONG_BANDS: usize = 8;
/// Long bands at the start of an MPEG-2/2.5 mixed block.
const LOW_SAMPLING_MIXED_LONG_BANDS: usize = 6;
/// Subbands that a mixed block codes with the long transform.
const MIXED_LONG_SUBBANDS: usize = 2;
/// First short band of a mixed block.
const FIRST_MIXED_SHORT_BAND: usize = 3;
/// Subbands of a short or mixed block that always run the transform.
const MINIMUM_ACTIVE_SUBBANDS: usize = 2;

/// Long-band groups that `scfsi` can share between the granules.
const SCALEFACTOR_GROUPS: usize = 4;
/// Leading groups whose scalefactors use slen1; the others use slen2.
const GROUPS_WITH_FIRST_LENGTH: usize = 2;
/// Leading short bands whose scalefactors use slen1.
const SHORT_BANDS_WITH_FIRST_LENGTH: usize = 6;
/// Keeps an index within `SCALEFACTOR_LENGTHS`.
const SCALEFACTOR_LENGTHS_MASK: usize = 15;

/// `scalefac_compress` ranges of MPEG-2 LSF (ISO/IEC 13818-3): each range splits
/// the value into slen numbers in its own way.
const SECOND_RANGE: usize = 400;
const THIRD_RANGE: usize = 500;
/// The same for half the value in an intensity-coded right channel.
const INTENSITY_SECOND_RANGE: usize = 180;
const INTENSITY_THIRD_RANGE: usize = 244;

const BIG_VALUE_REGIONS: usize = 3;
/// Long bands of region 0 when window switching is on and the block is not short.
const REGION0_LONG_BANDS: usize = 8;
/// Short bands of region 0 in a short block.
const REGION0_SHORT_BANDS: usize = 3;
/// Huffman pairs that fill a granule.
const MAXIMUM_BIG_VALUES: usize = 288;
const BIG_VALUE_TABLES: usize = 32;
const BIG_VALUE_TABLE_MASK: usize = 31;
/// Largest value of a Huffman pair: linbits follow it in the tables that have them.
const LINBITS_ESCAPE: i32 = 15;
/// Tables that share one code and differ in their linbits.
const LINBITS_TABLES: usize = 8;
/// Tables 16 to 23 use the codes of table 16.
const FIRST_TABLE_WITH_CODES_OF_16: usize = 16;
/// Tables 24 to 31 use the codes of table 24.
const FIRST_TABLE_WITH_CODES_OF_24: usize = 24;
/// Lines of one count1 symbol.
const COUNT1_LINES: usize = 4;
/// Count1 table B is a plain inverted 4-bit value.
const COUNT1_TABLE_B_BITS: u32 = 4;
const COUNT1_VALUE_MASK: u32 = 15;

/// `global_gain` of unit gain, in quarter steps of 2.
const GLOBAL_GAIN_BIAS: i32 = 210;
/// Quarter steps per `subblock_gain` unit.
const SUBBLOCK_GAIN_STEP: i32 = 8;
/// Valid MPEG-1 intensity positions; position 7 means no intensity stereo.
const INTENSITY_POSITIONS: usize = 7;
const LOW_SAMPLING_INTENSITY_POSITIONS: usize = 32;
const LOW_SAMPLING_POSITION_LIMIT: u8 = 16;
const LOW_SAMPLING_POSITION_MASK: usize = 31;
/// Alias-reduction butterflies between two subbands.
const ALIAS_BUTTERFLIES: usize = 8;
/// Complex FFT points of the long transform.
const LONG_TRANSFORM_POINTS: usize = 9;
/// Complex DFT points of the short transform.
const SHORT_TRANSFORM_POINTS: usize = 3;
/// The 9-point FFT is split into 3 x 3.
const TRANSFORM_RADIX: usize = 3;

/// The synthesis buffer: 16 vectors of 64 values.
const SYNTHESIS_BUFFER_LENGTH: usize = 1024;
const SYNTHESIS_VECTOR_LENGTH: usize = 64;
/// Wraps a vector number; adding it steps one vector back.
const SYNTHESIS_VECTOR_MASK: usize = 15;
const SYNTHESIS_VECTOR_PAIRS: usize = 8;
const SYNTHESIS_WINDOW_LENGTH: usize = 512;
/// Factors of the 32-point recursive DCT: 16 + 8 + 4 + 2 + 1.
const DCT_FACTORS: usize = 31;
/// Layer I/II scalefactor table entries.
const SCALEFACTOR_VALUES: usize = 64;
/// The last Layer I/II scalefactor index has no value in the specification.
const UNUSED_SCALEFACTOR_INDEX: usize = 63;

/// Long-block scalefactor band boundaries (frequency lines) per sample rate index.
#[rustfmt::skip]
const SCALEFACTOR_BAND_LONG: [[usize; 23]; 9] = [
    [0, 4, 8, 12, 16, 20, 24, 30, 36, 44, 52, 62, 74, 90, 110, 134, 162, 196, 238, 288, 342, 418, 576],
    [0, 4, 8, 12, 16, 20, 24, 30, 36, 42, 50, 60, 72, 88, 106, 128, 156, 190, 230, 276, 330, 384, 576],
    [0, 4, 8, 12, 16, 20, 24, 30, 36, 44, 54, 66, 82, 102, 126, 156, 194, 240, 296, 364, 448, 550, 576],
    [0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 116, 140, 168, 200, 238, 284, 336, 396, 464, 522, 576],
    [0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 114, 136, 162, 194, 232, 278, 332, 394, 464, 540, 576],
    [0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 116, 140, 168, 200, 238, 284, 336, 396, 464, 522, 576],
    [0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 116, 140, 168, 200, 238, 284, 336, 396, 464, 522, 576],
    [0, 6, 12, 18, 24, 30, 36, 44, 54, 66, 80, 96, 116, 140, 168, 200, 238, 284, 336, 396, 464, 522, 576],
    [0, 12, 24, 36, 48, 60, 72, 88, 108, 132, 160, 192, 232, 280, 336, 400, 476, 566, 568, 570, 572, 574, 576],
];

/// Short-block scalefactor band boundaries (lines within one window) per sample rate index.
#[rustfmt::skip]
const SCALEFACTOR_BAND_SHORT: [[usize; 14]; 9] = [
    [0, 4, 8, 12, 16, 22, 30, 40, 52, 66, 84, 106, 136, 192],
    [0, 4, 8, 12, 16, 22, 28, 38, 50, 64, 80, 100, 126, 192],
    [0, 4, 8, 12, 16, 22, 30, 42, 58, 78, 104, 138, 180, 192],
    [0, 4, 8, 12, 18, 24, 32, 42, 56, 74, 100, 132, 174, 192],
    [0, 4, 8, 12, 18, 26, 36, 48, 62, 80, 104, 136, 180, 192],
    [0, 4, 8, 12, 18, 26, 36, 48, 62, 80, 104, 134, 174, 192],
    [0, 4, 8, 12, 18, 26, 36, 48, 62, 80, 104, 134, 174, 192],
    [0, 4, 8, 12, 18, 26, 36, 48, 62, 80, 104, 134, 174, 192],
    [0, 8, 16, 24, 36, 52, 72, 96, 124, 160, 162, 164, 166, 192],
];

/// MPEG-1 `scalefac_compress` to (slen1, slen2).
const SCALEFACTOR_LENGTHS: [(u32, u32); 16] = [
    (0, 0),
    (0, 1),
    (0, 2),
    (0, 3),
    (3, 0),
    (1, 1),
    (1, 2),
    (1, 3),
    (2, 1),
    (2, 2),
    (2, 3),
    (3, 1),
    (3, 2),
    (3, 3),
    (4, 2),
    (4, 3),
];

/// Pre-emphasis added to long-block scalefactors when `preflag` is set.
const PRETAB: [u8; 22] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 3, 3, 3, 2, 0,
];

/// MPEG-2 LSF scalefactors per slen group: [table][long, short, mixed][group].
const SCALEFACTOR_BAND_COUNT: [[[usize; 4]; 3]; 6] = [
    [[6, 5, 5, 5], [9, 9, 9, 9], [6, 9, 9, 9]],
    [[6, 5, 7, 3], [9, 9, 12, 6], [6, 9, 12, 6]],
    [[11, 10, 0, 0], [18, 18, 0, 0], [15, 18, 0, 0]],
    [[7, 7, 7, 0], [12, 12, 12, 0], [6, 15, 12, 0]],
    [[6, 6, 6, 3], [12, 9, 9, 6], [6, 12, 9, 6]],
    [[8, 8, 5, 0], [15, 12, 9, 0], [6, 18, 9, 0]],
];

/// Alias-reduction coefficients `c_i` (ISO/IEC 11172-3 Table B.9).
const ALIAS_C: [f64; ALIAS_BUTTERFLIES] = [
    -0.6, -0.535, -0.33, -0.185, -0.095, -0.041, -0.0142, -0.0037,
];

/// Linbits of Huffman tables 16..=23 and 24..=31.
const LINBITS_16: [u32; LINBITS_TABLES] = [1, 2, 3, 4, 6, 8, 10, 13];
const LINBITS_24: [u32; LINBITS_TABLES] = [4, 5, 6, 7, 8, 9, 11, 13];

/// Largest magnitude a Huffman pair can carry: 15 plus 13 linbits.
const POWER43_LENGTH: usize = 15 + (1 << 13);

/// Range of quarter-step gain exponents kept in the gain table.
const GAIN_MIN: i32 = -512;
const GAIN_LENGTH: usize = 640;

// ---------------------------------------------------------------------------------------------
// Precomputed tables
// ---------------------------------------------------------------------------------------------

/// Bit fields of an entry of `Tables::lookup`.
mod lookup_entry {
    /// Leaf: bits of the code used up by this level.
    pub const LENGTH_SHIFT: u32 = 16;
    pub const LENGTH_MASK: u32 = 0xff;
    pub const VALUE_MASK: u32 = 0xffff;
    /// Link: index width of the next level.
    pub const BITS_SHIFT: u32 = 24;
    pub const BITS_MASK: u32 = 0x7f;
    pub const OFFSET_MASK: u32 = 0xff_ffff;
}
/// Index width of the first lookup level of a big-value table.
const FIRST_LEVEL_BITS: u32 = 10;
/// Widest index of the following lookup levels.
const SECOND_LEVEL_BITS: u32 = 8;
/// Longest code of count1 table A.
const COUNT1_LOOKUP_BITS: u32 = 6;
/// The `HUFF_*` tables pack `length << 24 | code`.
const PACKED_LENGTH_SHIFT: u32 = 24;
const PACKED_CODE_MASK: u32 = 0xff_ffff;

/// Where a Huffman lookup table lives in `Tables::lut`.
#[derive(Debug, Clone, Copy, Default)]
struct HuffLookup {
    offset: u32,
    bits: u32,
}

/// One of the 32 big-value table selections.
#[derive(Debug, Clone, Copy, Default)]
struct BigTable {
    /// `None` for table 0 (all zero) and the unused tables 4 and 14.
    lookup: Option<HuffLookup>,
    linbits: u32,
}

const LOOKUP_POINTER: u32 = 1 << 31;

struct Tables {
    /// Multi-level Huffman lookup entries: a leaf is `len << 16 | value`, a link is
    /// `LOOKUP_POINTER | bits << 24 | offset`.
    lookup: Vec<u32>,
    big: [BigTable; BIG_VALUE_TABLES],
    count1a: HuffLookup,
    /// `|i|^(4/3)`.
    power43: Vec<f32>,
    /// `2^(q/4)` for `q = GAIN_MIN + index`.
    gain: Vec<f32>,
    /// IMDCT windows for block types 0, 1, (2 unused) and 3.
    win_long: [[f32; LONG_WINDOW_LENGTH]; BLOCK_TYPES],
    win_short: [f32; SHORT_WINDOW_LENGTH],
    /// DCT-IV twiddles: pre/post rotations for 18 and 6 points, 9-point FFT twiddles.
    pre18: [(f32, f32); LONG_TRANSFORM_POINTS],
    post18: [(f32, f32); LONG_TRANSFORM_POINTS],
    tw9: [[(f32, f32); TRANSFORM_RADIX]; TRANSFORM_RADIX],
    pre6: [(f32, f32); SHORT_TRANSFORM_POINTS],
    post6: [(f32, f32); SHORT_TRANSFORM_POINTS],
    alias_cs: [f32; ALIAS_BUTTERFLIES],
    alias_ca: [f32; ALIAS_BUTTERFLIES],
    /// MPEG-1 intensity stereo (left, right) gains by `is_pos` 0..=6.
    is_mpeg1: [(f32, f32); INTENSITY_POSITIONS],
    /// MPEG-2 intensity stereo gains by `intensity_scale` and `is_pos`.
    is_low_sampling: [[(f32, f32); LOW_SAMPLING_INTENSITY_POSITIONS]; 2],
    /// Synthesis window `D[i]`.
    window: [f32; SYNTHESIS_WINDOW_LENGTH],
    /// Factors `1 / (2 cos(pi (2k + 1) / 2n))` of the recursive DCT-II for n = 32, 16, 8, 4, 2.
    dct: [f32; DCT_FACTORS],
    /// Layer I/II scalefactors `2^(1 - i/3)`.
    l12_scale: [f32; SCALEFACTOR_VALUES],
}

impl fmt::Debug for Tables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tables")
            .field("lut_entries", &self.lookup.len())
            .finish_non_exhaustive()
    }
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(Tables::new)
}

fn rotation(angle: f64) -> (f32, f32) {
    (angle.cos() as f32, angle.sin() as f32)
}

/// Appends a lookup table for the prefix code `codes` (code, length, value), returning where
/// it starts and how many bits it indexes. Codes share their first `consumed` bits.
fn build_lookup(
    codes: &[(u32, u32, u16)],
    consumed: u32,
    max_bits: u32,
    lookup: &mut Vec<u32>,
) -> HuffLookup {
    let longest = codes
        .iter()
        .map(|c| c.1 - consumed)
        .max()
        .unwrap_or(1)
        .max(1);
    let bits = longest.min(max_bits);
    let base = lookup.len();
    // Unused slots (none for the complete MPEG codes) decode as zero and consume the bits.
    lookup.resize(base + (1 << bits), bits << lookup_entry::LENGTH_SHIFT);
    let mut long: Vec<(u32, u32, u16)> = Vec::new();
    for &(code, length, value) in codes {
        let remainder = length - consumed;
        let tail = code & ((1u32 << remainder) - 1);
        if remainder <= bits {
            let first = (tail << (bits - remainder)) as usize;
            let n = 1usize << (bits - remainder);
            lookup[base + first..base + first + n].fill((remainder << lookup_entry::LENGTH_SHIFT) | u32::from(value));
        } else {
            long.push((code, length, value));
        }
    }
    long.sort_by_key(|&(code, length, _)| (code >> (length - consumed - bits)) & ((1 << bits) - 1));
    let mut i = 0;
    while i < long.len() {
        let top = |c: &(u32, u32, u16)| (c.0 >> (c.1 - consumed - bits)) & ((1 << bits) - 1);
        let t = top(&long[i]);
        let mut j = i;
        while j < long.len() && top(&long[j]) == t {
            j += 1;
        }
        let sub = build_lookup(&long[i..j], consumed + bits, SECOND_LEVEL_BITS, lookup);
        lookup[base + t as usize] = LOOKUP_POINTER | (sub.bits << lookup_entry::BITS_SHIFT) | sub.offset;
        i = j;
    }
    HuffLookup {
        offset: base as u32,
        bits,
    }
}

/// Turns a packed `len << 24 | code` table into (code, length, value) with value `x << 4 | y`.
fn code_list(packed: &[u32], y_length: usize) -> Vec<(u32, u32, u16)> {
    packed
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            (
                p & PACKED_CODE_MASK,
                p >> PACKED_LENGTH_SHIFT,
                (((i / y_length) << 4) | (i % y_length)) as u16,
            )
        })
        .collect()
}

impl Tables {
    #[expect(
        clippy::similar_names,
        clippy::too_many_lines,
        reason = "one flat list of table definitions; alias_cs and alias_ca follow the specification's names cs and ca"
    )]
    fn new() -> Self {
        /// Entries reserved for all lookup tables.
        const LOOKUP_CAPACITY: usize = 8192;
        /// Big-value tables with codes of their own, without table 24.
        const CODED_TABLES: usize = 14;
        /// Gain exponent per intensity position with `intensity_scale` 0 and 1.
        const FINE_INTENSITY_STEP: f64 = 0.25f64;
        const COARSE_INTENSITY_STEP: f64 = 0.5;
        /// `SYNTH_WINDOW` is in units of 2^-16.
        const SYNTHESIS_WINDOW_UNITS: f32 = 65536.0;
        let mut lookup = Vec::with_capacity(LOOKUP_CAPACITY);
        let sources: [(&[u32], usize); CODED_TABLES] = [
            (&HUFF_1, 2),
            (&HUFF_2, 3),
            (&HUFF_3, 3),
            (&HUFF_5, 4),
            (&HUFF_6, 4),
            (&HUFF_7, 6),
            (&HUFF_8, 6),
            (&HUFF_9, 6),
            (&HUFF_10, 8),
            (&HUFF_11, 8),
            (&HUFF_12, 8),
            (&HUFF_13, 16),
            (&HUFF_15, 16),
            (&HUFF_16, 16),
        ];
        let ids = [1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16];
        let mut big = [BigTable::default(); BIG_VALUE_TABLES];
        for (&(packed, y_length), &id) in sources.iter().zip(&ids) {
            let l = build_lookup(&code_list(packed, y_length), 0, FIRST_LEVEL_BITS, &mut lookup);
            big[id] = BigTable {
                lookup: Some(l),
                linbits: 0,
            };
        }
        let l24 = build_lookup(&code_list(&HUFF_24, 16), 0, FIRST_LEVEL_BITS, &mut lookup);
        for k in 0..LINBITS_TABLES {
            big[FIRST_TABLE_WITH_CODES_OF_16 + k] = BigTable {
                lookup: big[FIRST_TABLE_WITH_CODES_OF_16].lookup,
                linbits: LINBITS_16[k],
            };
            big[FIRST_TABLE_WITH_CODES_OF_24 + k] = BigTable {
                lookup: Some(l24),
                linbits: LINBITS_24[k],
            };
        }
        let count1a = build_lookup(
            &HUFF_32
                .iter()
                .enumerate()
                .map(|(i, &p)| (p & PACKED_CODE_MASK, p >> PACKED_LENGTH_SHIFT, i as u16))
                .collect::<Vec<_>>(),
            0,
            COUNT1_LOOKUP_BITS,
            &mut lookup,
        );

        let power43 = (0..POWER43_LENGTH)
            .map(|i| (i as f64).powf(4.0 / 3.0) as f32)
            .collect();
        let gain = (0..GAIN_LENGTH)
            .map(|i| (f64::from(GAIN_MIN + i as i32) / 4.0).exp2() as f32)
            .collect();

        let mut win_long = [[0f32; LONG_WINDOW_LENGTH]; BLOCK_TYPES];
        for i in 0..LONG_WINDOW_LENGTH {
            let fi = i as f64 + 0.5;
            let long = (PI / 36.0 * fi).sin() as f32;
            win_long[0][i] = long;
            win_long[1][i] = match i {
                0..18 => long,
                18..24 => 1.0,
                24..30 => (PI / 12.0 * (fi - 18.0)).sin() as f32,
                _ => 0.0,
            };
            win_long[3][i] = match i {
                0..6 => 0.0,
                6..12 => (PI / 12.0 * (fi - 6.0)).sin() as f32,
                12..18 => 1.0,
                _ => long,
            };
        }
        let win_short = std::array::from_fn(|i| (PI / 12.0 * (i as f64 + 0.5)).sin() as f32);

        let pre18 = std::array::from_fn(|q| rotation(PI * q as f64 / 18.0));
        let post18 = std::array::from_fn(|p| rotation(PI * (p as f64 + 0.25) / 18.0));
        let tw9 = std::array::from_fn(|q2| {
            std::array::from_fn(|p1| rotation(2.0 * PI * (p1 * q2) as f64 / 9.0))
        });
        let pre6 = std::array::from_fn(|q| rotation(PI * q as f64 / 6.0));
        let post6 = std::array::from_fn(|p| rotation(PI * (p as f64 + 0.25) / 6.0));

        let alias_cs = ALIAS_C.map(|c| (1.0 / (1.0 + c * c).sqrt()) as f32);
        let alias_ca = ALIAS_C.map(|c| (c / (1.0 + c * c).sqrt()) as f32);

        let is_mpeg1 = std::array::from_fn(|p| {
            let (s, c) = (PI * p as f64 / 12.0).sin_cos();
            ((s / (s + c)) as f32, (c / (s + c)) as f32)
        });
        let is_low_sampling = std::array::from_fn(|scale| {
            let io = if scale == 0 { FINE_INTENSITY_STEP } else { COARSE_INTENSITY_STEP };
            std::array::from_fn(|p| {
                if p == 0 {
                    (1.0, 1.0)
                } else if p % 2 == 1 {
                    ((-io * p.div_ceil(2) as f64).exp2() as f32, 1.0)
                } else {
                    (1.0, (-io * (p / 2) as f64).exp2() as f32)
                }
            })
        });

        let window = SYNTH_WINDOW.map(|d| d as f32 / SYNTHESIS_WINDOW_UNITS);
        let mut dct = [0f32; DCT_FACTORS];
        let mut n = SUBBANDS;
        let mut at = 0;
        while n >= 2 {
            for k in 0..n / 2 {
                dct[at + k] = (0.5 / (PI * (2 * k + 1) as f64 / (2 * n) as f64).cos()) as f32;
            }
            at += n / 2;
            n /= 2;
        }
        let l12_scale = std::array::from_fn(|i| {
            if i < UNUSED_SCALEFACTOR_INDEX {
                (1.0 - i as f64 / 3.0).exp2() as f32
            } else {
                0.0
            }
        });

        Self {
            lookup,
            big,
            count1a,
            power43,
            gain,
            win_long,
            win_short,
            pre18,
            post18,
            tw9,
            pre6,
            post6,
            alias_cs,
            alias_ca,
            is_mpeg1,
            is_low_sampling,
            window,
            dct,
            l12_scale,
        }
    }

    /// Decodes one Huffman symbol.
    fn decode(&self, table: HuffLookup, bit_reader: &mut BitReader<'_>) -> u32 {
        let mut base = table.offset as usize;
        let mut bits = table.bits;
        loop {
            let e = self.lookup[base + bit_reader.peek(bits) as usize];
            if e & LOOKUP_POINTER == 0 {
                bit_reader.skip(((e >> lookup_entry::LENGTH_SHIFT) & lookup_entry::LENGTH_MASK) as usize);
                return e & lookup_entry::VALUE_MASK;
            }
            bit_reader.skip(bits as usize);
            bits = (e >> lookup_entry::BITS_SHIFT) & lookup_entry::BITS_MASK;
            base = (e & lookup_entry::OFFSET_MASK) as usize;
        }
    }

    fn gain(&self, q: i32) -> f32 {
        self.gain[(q - GAIN_MIN).clamp(0, GAIN_LENGTH as i32 - 1) as usize]
    }

    fn power43(&self, v: i32) -> f32 {
        let m = self.power43[(v.unsigned_abs() as usize).min(POWER43_LENGTH - 1)];
        if v < 0 { -m } else { m }
    }
}

// ---------------------------------------------------------------------------------------------
// Transforms
// ---------------------------------------------------------------------------------------------

/// In-place DCT-II `X[m] = sum x[k] cos(pi m (2k + 1) / 2n)` for n = 32, 16, ..., 1 (recursive
/// even/odd split, O(n log n)). `temporary` is scratch of the same length.
fn dct2(x: &mut [f32], temporary: &mut [f32], factors: &[f32; DCT_FACTORS]) {
    let n = x.len();
    if n == 1 {
        return;
    }
    let half = n / 2;
    let f = &factors[SUBBANDS - n..SUBBANDS - n + half];
    for k in 0..half {
        let (a, b) = (x[k], x[n - 1 - k]);
        temporary[k] = a + b;
        temporary[half + k] = (a - b) * f[k];
    }
    {
        let (t0, t1) = temporary.split_at_mut(half);
        let (x0, x1) = x.split_at_mut(half);
        dct2(t0, x0, factors);
        dct2(t1, x1, factors);
    }
    for m in 0..half {
        x[2 * m] = temporary[m];
    }
    for m in 0..half - 1 {
        x[2 * m + 1] = temporary[half + m] + temporary[half + m + 1];
    }
    x[n - 1] = temporary[n - 1];
}

/// 3-point DFT with `e^{+2 pi i / 3}` kernel on (re, im) pairs.
fn dft3(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> [(f32, f32); 3] {
    const H: f32 = 0.866_025_4; // sqrt(3) / 2
    let s = (b.0 + c.0, b.1 + c.1);
    let d = (b.0 - c.0, b.1 - c.1);
    let m = (a.0 - 0.5 * s.0, a.1 - 0.5 * s.1);
    let r = (-H * d.1, H * d.0);
    [
        (a.0 + s.0, a.1 + s.1),
        (m.0 + r.0, m.1 + r.1),
        (m.0 - r.0, m.1 - r.1),
    ]
}

fn cmul(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

/// DCT-IV `z[n] = sum x[k] cos(pi/18 (n + 1/2)(k + 1/2))` through a 9-point complex FFT (3 x 3).
fn dct4_18(t: &Tables, x: &[f32], z: &mut [f32; SUBBAND_LINES]) {
    let mut c = [(0f32, 0f32); LONG_TRANSFORM_POINTS];
    for (q, slot) in c.iter_mut().enumerate() {
        *slot = cmul((x[2 * q], -x[17 - 2 * q]), t.pre18[q]);
    }
    // Stage 1: 3-point DFTs over q1 for each q2, then twiddles.
    let mut y = [[(0f32, 0f32); TRANSFORM_RADIX]; TRANSFORM_RADIX];
    for q2 in 0..TRANSFORM_RADIX {
        let r = dft3(c[q2], c[q2 + 3], c[q2 + 6]);
        for p1 in 0..TRANSFORM_RADIX {
            y[q2][p1] = cmul(r[p1], t.tw9[q2][p1]);
        }
    }
    // Stage 2: 3-point DFTs over q2 give X[p1 + 3 p2], then the post rotation.
    for p1 in 0..TRANSFORM_RADIX {
        let r = dft3(y[0][p1], y[1][p1], y[2][p1]);
        for (p2, &v) in r.iter().enumerate() {
            let p = p1 + 3 * p2;
            let w = cmul(v, t.post18[p]);
            z[2 * p] = w.0;
            z[17 - 2 * p] = w.1;
        }
    }
}

/// DCT-IV of 6 points through a 3-point complex DFT.
fn dct4_6(t: &Tables, x: &[f32; SHORT_BLOCK_LINES], z: &mut [f32; SHORT_BLOCK_LINES]) {
    let c: [(f32, f32); SHORT_TRANSFORM_POINTS] = std::array::from_fn(|q| cmul((x[2 * q], -x[5 - 2 * q]), t.pre6[q]));
    let r = dft3(c[0], c[1], c[2]);
    for (p, &v) in r.iter().enumerate() {
        let w = cmul(v, t.post6[p]);
        z[2 * p] = w.0;
        z[5 - 2 * p] = w.1;
    }
}

/// 36-point windowed IMDCT of one long-block subband.
fn imdct_long(t: &Tables, x: &[f32], block_type: u8, y: &mut [f32; LONG_WINDOW_LENGTH]) {
    let mut z = [0f32; SUBBAND_LINES];
    dct4_18(t, x, &mut z);
    let w = &t.win_long[usize::from(block_type & BLOCK_TYPE_MASK)];
    for n in 0..9 {
        y[n] = z[n + 9] * w[n];
    }
    for n in 9..27 {
        y[n] = -z[26 - n] * w[n];
    }
    for n in 27..36 {
        y[n] = -z[n - 27] * w[n];
    }
}

/// Three overlapped 12-point windowed IMDCTs of one short-block subband (reordered input:
/// `x[3k + w]` is line k of window w).
fn imdct_short(t: &Tables, x: &[f32], y: &mut [f32; LONG_WINDOW_LENGTH]) {
    y.fill(0.0);
    for w in 0..SHORT_WINDOWS {
        let input: [f32; SHORT_BLOCK_LINES] = std::array::from_fn(|k| x[SHORT_WINDOWS * k + w]);
        let mut z = [0f32; SHORT_BLOCK_LINES];
        dct4_6(t, &input, &mut z);
        let at = FIRST_SHORT_WINDOW + SHORT_BLOCK_LINES * w;
        for n in 0..SHORT_WINDOW_LENGTH {
            let v = match n {
                0..3 => z[n + 3],
                3..9 => -z[8 - n],
                _ => -z[n - 9],
            };
            y[at + n] += v * t.win_short[n];
        }
    }
}

/// Polyphase synthesis filterbank state of one channel (ISO/IEC 11172-3 Figure A.2).
#[derive(Clone)]
struct Synth {
    /// 16 vectors of 64 values; `pos` is the newest.
    v: [f32; SYNTHESIS_BUFFER_LENGTH],
    position: usize,
}

impl fmt::Debug for Synth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Synth")
            .field("pos", &self.position)
            .finish_non_exhaustive()
    }
}

impl Synth {
    const fn new() -> Self {
        Self {
            v: [0.0; SYNTHESIS_BUFFER_LENGTH],
            position: 0,
        }
    }

    fn reset(&mut self) {
        self.v.fill(0.0);
        self.position = 0;
    }

    /// Turns 32 subband samples into 32 PCM samples written to `out[base + j * stride]`.
    fn run(&mut self, t: &Tables, input: &[f32; SUBBANDS], out: &mut [f32], base: usize, stride: usize) {
        let mut x = *input;
        let mut temporary = [0f32; SUBBANDS];
        dct2(&mut x, &mut temporary, &t.dct);
        self.position = (self.position + SYNTHESIS_VECTOR_MASK) & SYNTHESIS_VECTOR_MASK;
        let v = &mut self.v[self.position * SYNTHESIS_VECTOR_LENGTH..self.position * SYNTHESIS_VECTOR_LENGTH + SYNTHESIS_VECTOR_LENGTH];
        v[..16].copy_from_slice(&x[16..]);
        v[16] = 0.0;
        for i in 17..=48 {
            v[i] = -x[48 - i];
        }
        for i in 49..64 {
            v[i] = -x[i - 48];
        }
        let mut accumulated = [0f32; SUBBANDS];
        for i in 0..SYNTHESIS_VECTOR_PAIRS {
            let a = ((self.position + 2 * i) & SYNTHESIS_VECTOR_MASK) * SYNTHESIS_VECTOR_LENGTH;
            let b = ((self.position + 2 * i + 1) & SYNTHESIS_VECTOR_MASK) * SYNTHESIS_VECTOR_LENGTH + SUBBANDS;
            let va = &self.v[a..a + SUBBANDS];
            let vb = &self.v[b..b + SUBBANDS];
            let window_a = &t.window[i * SYNTHESIS_VECTOR_LENGTH..i * SYNTHESIS_VECTOR_LENGTH + SUBBANDS];
            let window_b = &t.window[i * SYNTHESIS_VECTOR_LENGTH + SUBBANDS..i * SYNTHESIS_VECTOR_LENGTH + SYNTHESIS_VECTOR_LENGTH];
            for j in 0..SUBBANDS {
                accumulated[j] += va[j] * window_a[j] + vb[j] * window_b[j];
            }
        }
        for (j, &s) in accumulated.iter().enumerate() {
            if let Some(o) = out.get_mut(base + j * stride) {
                *o = s;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Layer III
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors the side-information bit fields"
)]
struct Granule {
    part2_3_length: usize,
    big_values: usize,
    global_gain: i32,
    scalefac_compress: usize,
    window_switching: bool,
    block_type: u8,
    mixed: bool,
    table_select: [usize; BIG_VALUE_REGIONS],
    subblock_gain: [i32; SHORT_WINDOWS],
    region0_count: usize,
    region1_count: usize,
    preflag: bool,
    scalefac_scale: bool,
    count1_table_b: bool,
}

#[derive(Debug, Clone, Copy, Default)]
struct SideInfo {
    main_data_begin: usize,
    scfsi: [[bool; SCALEFACTOR_GROUPS]; 2],
    /// `[granule][channel]`.
    granule: [[Granule; 2]; 2],
}

/// Bit widths of the side information fields (ISO/IEC 11172-3 section 2.4.1.7).
mod side_info_width {
    pub const MAIN_DATA_BEGIN: u32 = 9;
    pub const LOW_SAMPLING_MAIN_DATA_BEGIN: u32 = 8;
    pub const PRIVATE_MONO: usize = 5;
    pub const PRIVATE_STEREO: usize = 3;
    pub const LOW_SAMPLING_PRIVATE_MONO: usize = 1;
    pub const LOW_SAMPLING_PRIVATE_STEREO: usize = 2;
    pub const PART2_3_LENGTH: u32 = 12;
    pub const BIG_VALUES: u32 = 9;
    pub const GLOBAL_GAIN: u32 = 8;
    pub const SCALEFACTOR_COMPRESS: u32 = 4;
    pub const LOW_SAMPLING_SCALEFACTOR_COMPRESS: u32 = 9;
    pub const BLOCK_TYPE: u32 = 2;
    pub const TABLE_SELECT: u32 = 5;
    pub const SUBBLOCK_GAIN: u32 = 3;
    pub const REGION0_COUNT: u32 = 4;
    pub const REGION1_COUNT: u32 = 3;
}

impl SideInfo {
    fn parse(bytes: &[u8], h: &Header) -> Option<Self> {
        let mut bit_reader = BitReader::new(bytes);
        let channel_count = h.channels();
        let low_sampling = h.low_sampling();
        let mut side_info = Self::default();
        if low_sampling {
            side_info.main_data_begin = bit_reader.read(side_info_width::LOW_SAMPLING_MAIN_DATA_BEGIN) as usize;
            bit_reader.skip(if channel_count == 1 { side_info_width::LOW_SAMPLING_PRIVATE_MONO } else { side_info_width::LOW_SAMPLING_PRIVATE_STEREO });
        } else {
            side_info.main_data_begin = bit_reader.read(side_info_width::MAIN_DATA_BEGIN) as usize;
            bit_reader.skip(if channel_count == 1 { side_info_width::PRIVATE_MONO } else { side_info_width::PRIVATE_STEREO });
            for scfsi in side_info.scfsi.iter_mut().take(channel_count) {
                for s in scfsi.iter_mut() {
                    *s = bit_reader.bit();
                }
            }
        }
        let granules = if low_sampling { 1 } else { 2 };
        for granule in side_info.granule.iter_mut().take(granules) {
            for g in granule.iter_mut().take(channel_count) {
                g.part2_3_length = bit_reader.read(side_info_width::PART2_3_LENGTH) as usize;
                g.big_values = bit_reader.read(side_info_width::BIG_VALUES) as usize;
                g.global_gain = bit_reader.read(side_info_width::GLOBAL_GAIN) as i32;
                g.scalefac_compress = bit_reader.read(if low_sampling { side_info_width::LOW_SAMPLING_SCALEFACTOR_COMPRESS } else { side_info_width::SCALEFACTOR_COMPRESS }) as usize;
                g.window_switching = bit_reader.bit();
                if g.window_switching {
                    g.block_type = bit_reader.read(side_info_width::BLOCK_TYPE) as u8;
                    g.mixed = bit_reader.bit();
                    g.table_select = [bit_reader.read(side_info_width::TABLE_SELECT) as usize, bit_reader.read(side_info_width::TABLE_SELECT) as usize, 0];
                    g.subblock_gain = [bit_reader.read(side_info_width::SUBBLOCK_GAIN) as i32, bit_reader.read(side_info_width::SUBBLOCK_GAIN) as i32, bit_reader.read(side_info_width::SUBBLOCK_GAIN) as i32];
                    if g.block_type == 0 {
                        return None;
                    }
                } else {
                    g.table_select = [
                        bit_reader.read(side_info_width::TABLE_SELECT) as usize,
                        bit_reader.read(side_info_width::TABLE_SELECT) as usize,
                        bit_reader.read(side_info_width::TABLE_SELECT) as usize,
                    ];
                    g.region0_count = bit_reader.read(side_info_width::REGION0_COUNT) as usize;
                    g.region1_count = bit_reader.read(side_info_width::REGION1_COUNT) as usize;
                }
                if !low_sampling {
                    g.preflag = bit_reader.bit();
                }
                g.scalefac_scale = bit_reader.bit();
                g.count1_table_b = bit_reader.bit();
                if g.big_values > MAXIMUM_BIG_VALUES {
                    return None;
                }
            }
        }
        Some(side_info)
    }
}

/// Working buffers of the Layer III decoder.
struct Layer3 {
    xr: [[f32; GRANULE_LINES]; 2],
    ints: [i32; GRANULE_LINES],
    /// Lines that may be non-zero, per channel.
    nz: [usize; 2],
    scalefactors_long: [[u8; LONG_BANDS]; 2],
    scalefactors_short: [[[u8; SHORT_WINDOWS]; SHORT_BANDS]; 2],
    overlap: [[f32; GRANULE_LINES]; 2],
    reorder: [f32; GRANULE_LINES],
    slots: [[f32; SUBBANDS]; SUBBAND_LINES],
}

impl fmt::Debug for Layer3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Layer3")
            .field("nz", &self.nz)
            .finish_non_exhaustive()
    }
}

impl Layer3 {
    fn new() -> Self {
        Self {
            xr: [[0.0; GRANULE_LINES]; 2],
            ints: [0; GRANULE_LINES],
            nz: [0; 2],
            scalefactors_long: [[0; LONG_BANDS]; 2],
            scalefactors_short: [[[0; SHORT_WINDOWS]; SHORT_BANDS]; 2],
            overlap: [[0.0; GRANULE_LINES]; 2],
            reorder: [0.0; GRANULE_LINES],
            slots: [[0.0; SUBBANDS]; SUBBAND_LINES],
        }
    }

    fn read_scalefactors_mpeg1(
        &mut self,
        bit_reader: &mut BitReader<'_>,
        g: &Granule,
        ch: usize,
        granule: usize,
        scfsi: [bool; SCALEFACTOR_GROUPS],
    ) {
        let (s1, s2) = SCALEFACTOR_LENGTHS[g.scalefac_compress & SCALEFACTOR_LENGTHS_MASK];
        let scalefactors_long = &mut self.scalefactors_long[ch];
        let scalefactors_short = &mut self.scalefactors_short[ch];
        if g.block_type == BLOCK_TYPE_SHORT {
            if g.mixed {
                for v in &mut scalefactors_long[..MIXED_LONG_BANDS] {
                    *v = bit_reader.read(s1) as u8;
                }
            }
            for (scalefactor_band, band) in scalefactors_short
                .iter_mut()
                .enumerate()
                .take(LAST_SHORT_BAND)
                .skip(if g.mixed { FIRST_MIXED_SHORT_BAND } else { 0 })
            {
                for v in band.iter_mut() {
                    *v = bit_reader.read(if scalefactor_band < SHORT_BANDS_WITH_FIRST_LENGTH { s1 } else { s2 }) as u8;
                }
            }
            scalefactors_short[LAST_SHORT_BAND] = [0; SHORT_WINDOWS];
        } else {
            const GROUPS: [(usize, usize); SCALEFACTOR_GROUPS] = [(0, 6), (6, 11), (11, 16), (16, 21)];
            for (k, &(a, b)) in GROUPS.iter().enumerate() {
                if granule == 1 && scfsi[k] {
                    continue;
                }
                let bits = if k < GROUPS_WITH_FIRST_LENGTH { s1 } else { s2 };
                for v in &mut scalefactors_long[a..b] {
                    *v = bit_reader.read(bits) as u8;
                }
            }
            scalefactors_long[LAST_LONG_BAND] = 0;
        }
    }

    /// MPEG-2 LSF scalefactors; returns the effective `preflag`.
    fn read_scalefactors_low_sampling(
        &mut self,
        bit_reader: &mut BitReader<'_>,
        g: &Granule,
        ch: usize,
        intensity_right: bool,
    ) -> bool {
        let sfc = g.scalefac_compress;
        let (scalefactor_lengths, table, preflag) = if intensity_right {
            let s = sfc >> 1;
            if s < INTENSITY_SECOND_RANGE {
                ([s / 36, (s % 36) / 6, s % 6, 0], 3, false)
            } else if s < INTENSITY_THIRD_RANGE {
                let s = s - INTENSITY_SECOND_RANGE;
                ([(s & 63) >> 4, (s & 15) >> 2, s & 3, 0], 4, false)
            } else {
                let s = s - INTENSITY_THIRD_RANGE;
                ([s / 3, s % 3, 0, 0], 5, false)
            }
        } else if sfc < SECOND_RANGE {
            (
                [(sfc >> 4) / 5, (sfc >> 4) % 5, (sfc & 15) >> 2, sfc & 3],
                0,
                false,
            )
        } else if sfc < THIRD_RANGE {
            let s = sfc - SECOND_RANGE;
            ([(s >> 2) / 5, (s >> 2) % 5, s & 3, 0], 1, false)
        } else {
            let s = sfc - THIRD_RANGE;
            ([s / 3, s % 3, 0, 0], 2, true)
        };
        let block = match (g.block_type, g.mixed) {
            (BLOCK_TYPE_SHORT, false) => 1,
            (BLOCK_TYPE_SHORT, true) => 2,
            _ => 0,
        };
        self.scalefactors_long[ch] = [0; LONG_BANDS];
        self.scalefactors_short[ch] = [[0; SHORT_WINDOWS]; SHORT_BANDS];
        let mut slot = 0usize;
        for (group, &count) in SCALEFACTOR_BAND_COUNT[table][block].iter().enumerate() {
            let bits = scalefactor_lengths[group] as u32;
            for _ in 0..count {
                let v = bit_reader.read(bits) as u8;
                let sf = match block {
                    0 => self.scalefactors_long[ch].get_mut(slot),
                    1 => self.scalefactors_short[ch].get_mut(slot / SHORT_WINDOWS).map(|x| &mut x[slot % SHORT_WINDOWS]),
                    _ if slot < LOW_SAMPLING_MIXED_LONG_BANDS => self.scalefactors_long[ch].get_mut(slot),
                    _ => self.scalefactors_short[ch]
                        .get_mut(FIRST_MIXED_SHORT_BAND + (slot - LOW_SAMPLING_MIXED_LONG_BANDS) / SHORT_WINDOWS)
                        .map(|x| &mut x[(slot - LOW_SAMPLING_MIXED_LONG_BANDS) % SHORT_WINDOWS]),
                };
                if let Some(sf) = sf {
                    *sf = v;
                }
                slot += 1;
            }
        }
        preflag
    }

    /// Huffman-decodes the spectrum into `ints`; returns how many lines were decoded.
    fn huffman(
        &mut self,
        t: &Tables,
        bit_reader: &mut BitReader<'_>,
        end: usize,
        g: &Granule,
        sr: usize,
    ) -> usize {
        let long = &SCALEFACTOR_BAND_LONG[sr];
        let big = (g.big_values * 2).min(GRANULE_LINES);
        let (r1, r2) = if g.window_switching {
            let r1 = if g.block_type == BLOCK_TYPE_SHORT {
                SHORT_WINDOWS * SCALEFACTOR_BAND_SHORT[sr][REGION0_SHORT_BANDS]
            } else {
                long[REGION0_LONG_BANDS]
            };
            (r1, GRANULE_LINES)
        } else {
            (
                long[(g.region0_count + 1).min(LONG_BANDS)],
                long[(g.region0_count + g.region1_count + 2).min(LONG_BANDS)],
            )
        };
        let ints = &mut self.ints;
        let mut i = 0;
        'regions: for (region, stop) in [r1.min(big), r2.min(big), big].into_iter().enumerate() {
            let table = t.big[g.table_select[region] & BIG_VALUE_TABLE_MASK];
            let Some(lookup) = table.lookup else {
                if i < stop {
                    ints[i..stop].fill(0);
                    i = stop;
                }
                continue;
            };
            while i < stop {
                // Like FFmpeg, values past the end of part2_3_length are zero.
                if bit_reader.position() >= end {
                    break 'regions;
                }
                let v = t.decode(lookup, bit_reader);
                for (k, part) in [v >> 4, v & 15].into_iter().enumerate() {
                    let mut x = part as i32;
                    if x == LINBITS_ESCAPE && table.linbits > 0 {
                        x += bit_reader.read(table.linbits) as i32;
                    }
                    if x != 0 && bit_reader.bit() {
                        x = -x;
                    }
                    ints[i + k] = x;
                }
                i += 2;
            }
        }
        while i + COUNT1_LINES <= GRANULE_LINES && bit_reader.position() < end {
            let v = if g.count1_table_b {
                !bit_reader.read(COUNT1_TABLE_B_BITS) & COUNT1_VALUE_MASK
            } else {
                t.decode(t.count1a, bit_reader)
            };
            let mut quad = [0i32; COUNT1_LINES];
            for (k, q) in quad.iter_mut().enumerate() {
                if (v >> (3 - k)) & 1 != 0 {
                    *q = if bit_reader.bit() { -1 } else { 1 };
                }
            }
            if bit_reader.position() > end {
                break;
            }
            ints[i..i + COUNT1_LINES].copy_from_slice(&quad);
            i += COUNT1_LINES;
        }
        ints[i..].fill(0);
        i
    }

    /// Scales `ints` into `xr[ch]` with the global gain, subblock gains and scalefactors.
    #[expect(
        clippy::too_many_arguments,
        reason = "granule, channel and frame parameters are all independent inputs"
    )]
    fn requantize(
        &mut self,
        t: &Tables,
        g: &Granule,
        ch: usize,
        sr: usize,
        low_sampling: bool,
        preflag: bool,
        n: usize,
    ) {
        let long = &SCALEFACTOR_BAND_LONG[sr];
        let short = &SCALEFACTOR_BAND_SHORT[sr];
        let shift = if g.scalefac_scale { 2 } else { 1 };
        let base = g.global_gain - GLOBAL_GAIN_BIAS;
        let ints = &self.ints;
        let xr = &mut self.xr[ch];
        let scalefactors_long = &self.scalefactors_long[ch];
        let scalefactors_short = &self.scalefactors_short[ch];
        let mut put = |from: usize, to: usize, q: i32| {
            let gain = t.gain(q);
            for i in from..to.min(n) {
                xr[i] = t.power43(ints[i]) * gain;
            }
        };
        let long_part = |put: &mut dyn FnMut(usize, usize, i32), bands: usize| {
            for scalefactor_band in 0..bands {
                let pre = if preflag { i32::from(PRETAB[scalefactor_band]) } else { 0 };
                put(
                    long[scalefactor_band],
                    long[scalefactor_band + 1],
                    base - ((i32::from(scalefactors_long[scalefactor_band]) + pre) << shift),
                );
            }
        };
        if g.block_type == BLOCK_TYPE_SHORT {
            let mut i = 0;
            let mut first = 0;
            if g.mixed {
                let bands = if low_sampling { LOW_SAMPLING_MIXED_LONG_BANDS } else { MIXED_LONG_BANDS };
                long_part(&mut put, bands);
                i = SHORT_WINDOWS * short[FIRST_MIXED_SHORT_BAND];
                first = FIRST_MIXED_SHORT_BAND;
            }
            for scalefactor_band in first..SHORT_BANDS {
                let width = short[scalefactor_band + 1] - short[scalefactor_band];
                for w in 0..SHORT_WINDOWS {
                    put(
                        i,
                        i + width,
                        base - SUBBLOCK_GAIN_STEP * g.subblock_gain[w] - (i32::from(scalefactors_short[scalefactor_band][w]) << shift),
                    );
                    i += width;
                }
            }
        } else {
            long_part(&mut put, LONG_BANDS);
        }
        xr[n.min(GRANULE_LINES)..].fill(0.0);
        self.nz[ch] = n.min(GRANULE_LINES);
    }

    /// Mid/side and intensity stereo on a joint-stereo granule (`g1` is the right channel).
    #[expect(
        clippy::too_many_lines,
        reason = "mid/side, MPEG-1 and LSF intensity stereo share one band walk"
    )]
    fn stereo(&mut self, t: &Tables, h: &Header, g1: &Granule) {
        let ms = h.mode_extension & MODE_EXTENSION_MID_SIDE != 0;
        let intensity = h.mode_extension & MODE_EXTENSION_INTENSITY != 0;
        let n = self.nz[0].max(self.nz[1]);
        self.nz = [n; 2];
        let [x0, x1] = &mut self.xr;
        if !intensity {
            if ms {
                mid_side(x0, x1, 0, n);
            }
            return;
        }
        let sr = h.sr_index;
        let low_sampling = h.low_sampling();
        let long = &SCALEFACTOR_BAND_LONG[sr];
        let short = &SCALEFACTOR_BAND_SHORT[sr];
        let scale = g1.scalefac_compress & 1;
        // LSF: every 4-bit position is used, as ffmpeg does (the specification
        // marks 2^slen - 1 as illegal).
        let ratio = |position: u8| -> Option<(f32, f32)> {
            if low_sampling {
                (position < LOW_SAMPLING_POSITION_LIMIT).then(|| t.is_low_sampling[scale][usize::from(position) & LOW_SAMPLING_POSITION_MASK])
            } else {
                t.is_mpeg1.get(usize::from(position)).copied()
            }
        };
        let apply = |x0: &mut [f32; GRANULE_LINES],
                     x1: &mut [f32; GRANULE_LINES],
                     from: usize,
                     to: usize,
                     r: Option<(f32, f32)>| match r {
            Some((kl, kr)) => {
                for i in from..to {
                    let v = x0[i];
                    x0[i] = v * kl;
                    x1[i] = v * kr;
                }
            }
            None if ms => mid_side(x0, x1, from, to),
            None => {}
        };
        let nonzero =
            |x1: &[f32; GRANULE_LINES], from: usize, to: usize| x1[from..to].iter().any(|&v| v != 0.0);
        let mut long_bands = LONG_BANDS;
        let mut found = false;
        if g1.block_type == BLOCK_TYPE_SHORT {
            let first = if g1.mixed { FIRST_MIXED_SHORT_BAND } else { 0 };
            long_bands = if !g1.mixed {
                0
            } else if low_sampling {
                LOW_SAMPLING_MIXED_LONG_BANDS
            } else {
                MIXED_LONG_BANDS
            };
            for w in 0..SHORT_WINDOWS {
                let band = |scalefactor_band: usize| {
                    let width = short[scalefactor_band + 1] - short[scalefactor_band];
                    let s = SHORT_WINDOWS * short[scalefactor_band] + w * width;
                    (s, s + width)
                };
                let mut is_from = first;
                for scalefactor_band in (first..SHORT_BANDS).rev() {
                    let (a, b) = band(scalefactor_band);
                    if nonzero(x1, a, b) {
                        is_from = scalefactor_band + 1;
                        found = true;
                        break;
                    }
                }
                for scalefactor_band in first..SHORT_BANDS {
                    let (a, b) = band(scalefactor_band);
                    if scalefactor_band < is_from {
                        if ms {
                            mid_side(x0, x1, a, b);
                        }
                    } else {
                        let k = scalefactor_band.min(LAST_CODED_SHORT_BAND);
                        apply(x0, x1, a, b, ratio(self.scalefactors_short[1][k][w]));
                    }
                }
            }
        }
        if long_bands > 0 {
            let mut is_from = 0;
            if found {
                is_from = long_bands;
            } else {
                for scalefactor_band in (0..long_bands).rev() {
                    if nonzero(x1, long[scalefactor_band], long[scalefactor_band + 1]) {
                        is_from = scalefactor_band + 1;
                        break;
                    }
                }
            }
            for scalefactor_band in 0..long_bands {
                if scalefactor_band < is_from {
                    if ms {
                        mid_side(x0, x1, long[scalefactor_band], long[scalefactor_band + 1]);
                    }
                } else {
                    let k = scalefactor_band.min(LAST_CODED_LONG_BAND);
                    apply(x0, x1, long[scalefactor_band], long[scalefactor_band + 1], ratio(self.scalefactors_long[1][k]));
                }
            }
        }
        self.nz = [GRANULE_LINES; 2];
    }

    /// Reorder, alias reduction, IMDCT with overlap-add and frequency inversion of one channel,
    /// leaving 18 time slots of 32 subband samples in `slots`.
    fn hybrid(&mut self, t: &Tables, g: &Granule, ch: usize, sr: usize) {
        let xr = &mut self.xr[ch];
        let short = g.block_type == BLOCK_TYPE_SHORT;
        let long_sbs = if !short {
            SUBBANDS
        } else if g.mixed {
            MIXED_LONG_SUBBANDS
        } else {
            0
        };
        if short {
            let scalefactor_band_short = &SCALEFACTOR_BAND_SHORT[sr];
            let first = if g.mixed { FIRST_MIXED_SHORT_BAND } else { 0 };
            let start = SHORT_WINDOWS * scalefactor_band_short[first];
            let temporary = &mut self.reorder;
            for scalefactor_band in first..SHORT_BANDS {
                let s = scalefactor_band_short[scalefactor_band];
                let width = scalefactor_band_short[scalefactor_band + 1] - s;
                for w in 0..SHORT_WINDOWS {
                    for f in 0..width {
                        temporary[SHORT_WINDOWS * (s + f) + w] = xr[SHORT_WINDOWS * s + w * width + f];
                    }
                }
            }
            xr[start..].copy_from_slice(&temporary[start..]);
        }
        let nz_sb = if short {
            SUBBANDS
        } else {
            self.nz[ch].div_ceil(SUBBAND_LINES).min(SUBBANDS)
        };
        let alias_sbs = long_sbs.min(nz_sb + 1);
        for sb in 1..alias_sbs {
            for i in 0..ALIAS_BUTTERFLIES {
                let (low, high) = (SUBBAND_LINES * sb - 1 - i, SUBBAND_LINES * sb + i);
                let (a, b) = (xr[low], xr[high]);
                xr[low] = a * t.alias_cs[i] - b * t.alias_ca[i];
                xr[high] = b * t.alias_cs[i] + a * t.alias_ca[i];
            }
        }
        let active = if short {
            // Subbands past the last non-zero line only carry the overlap (FFmpeg's `sblimit`).
            xr.iter()
                .rposition(|&v| v != 0.0)
                .map_or(MINIMUM_ACTIVE_SUBBANDS, |last| (last / SUBBAND_LINES + 1).max(MINIMUM_ACTIVE_SUBBANDS))
        } else {
            (nz_sb + 1).min(SUBBANDS)
        };
        let overlap = &mut self.overlap[ch];
        let mut y = [0f32; LONG_WINDOW_LENGTH];
        for sb in 0..SUBBANDS {
            let ov = &mut overlap[sb * SUBBAND_LINES..sb * SUBBAND_LINES + SUBBAND_LINES];
            if sb < active {
                let x = &xr[sb * SUBBAND_LINES..sb * SUBBAND_LINES + SUBBAND_LINES];
                let carried = if sb < long_sbs {
                    imdct_long(
                        t,
                        x,
                        if short || (g.mixed && sb < MIXED_LONG_SUBBANDS) {
                            0
                        } else {
                            g.block_type
                        },
                        &mut y,
                    );
                    SUBBAND_LINES
                } else {
                    imdct_short(t, x, &mut y);
                    // FFmpeg's short IMDCT overwrites overlap slots 12..18 before adding them; they
                    // are only non-zero after a mixed block's long part, and are dropped to match.
                    SHORT_BLOCK_OVERLAP
                };
                for i in 0..SUBBAND_LINES {
                    self.slots[i][sb] = y[i] + if i < carried { ov[i] } else { 0.0 };
                    ov[i] = y[SUBBAND_LINES + i];
                }
            } else {
                for i in 0..SUBBAND_LINES {
                    self.slots[i][sb] = ov[i];
                    ov[i] = 0.0;
                }
            }
            if sb & 1 == 1 {
                for slot in self.slots.iter_mut().skip(1).step_by(2) {
                    slot[sb] = -slot[sb];
                }
            }
        }
    }
}

fn mid_side(x0: &mut [f32; GRANULE_LINES], x1: &mut [f32; GRANULE_LINES], from: usize, to: usize) {
    const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
    for i in from..to.min(GRANULE_LINES) {
        let (m, s) = (x0[i], x1[i]);
        x0[i] = (m + s) * S;
        x1[i] = (m - s) * S;
    }
}

// ---------------------------------------------------------------------------------------------
// Layers I and II
// ---------------------------------------------------------------------------------------------

/// Joint stereo starts at subband `(mode_extension + 1) * 4`.
const SUBBANDS_PER_BOUND_STEP: usize = 4;
const SCALEFACTOR_BITS: u32 = 6;
/// Time slots of a Layer I frame.
const LAYER1_SLOTS: usize = 12;
const LAYER1_ALLOCATION_BITS: u32 = 4;
const LAYER1_FORBIDDEN_ALLOCATION: u32 = 15;
/// Groups of three time slots in a Layer II frame.
const LAYER2_GRANULES: usize = 12;
const LAYER2_GRANULE_SLOTS: usize = 3;
/// Parts of a Layer II frame that can have their own scalefactor.
const LAYER2_PARTS: usize = 3;
const LAYER2_GRANULES_PER_PART: usize = 4;
const SCALEFACTOR_SELECTION_BITS: u32 = 2;
/// Index of the MPEG-2 LSF table in `L2_TABLES`.
const LOW_SAMPLING_TABLE: usize = 4;
/// Up to this rate per channel (kbit/s) the small tables B.2c and B.2d apply.
const LOW_BITRATE_LIMIT: u32 = 48;
/// Above this rate per channel (kbit/s) table B.2b applies, except at 48 kHz.
const HIGH_BITRATE_LIMIT: u32 = 80;

/// Layer II quantization classes (number of levels) by allocation index - 1 (Table B.2).
const ROW_A0: [u16; 15] = [
    3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767, 65535,
];
const ROW_A1: [u16; 15] = [
    3, 5, 7, 9, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 65535,
];
const ROW_A2: [u16; 7] = [3, 5, 7, 9, 15, 31, 65535];
const ROW_A3: [u16; 3] = [3, 5, 65535];
const ROW_C0: [u16; 15] = [
    3, 5, 9, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767,
];
const ROW_C1: [u16; 7] = [3, 5, 9, 15, 31, 63, 127];
const ROW_L0: [u16; 15] = [
    3, 5, 7, 9, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383,
];
const ROW_L2: [u16; 3] = [3, 5, 9];

/// Layer II allocation tables B.2a-d and the MPEG-2 LSF table: (subbands up to, nbal, classes).
type AllocRow = (usize, u32, &'static [u16]);
const L2_TABLES: [&[AllocRow]; 5] = [
    &[
        (3, 4, &ROW_A0),
        (11, 4, &ROW_A1),
        (23, 3, &ROW_A2),
        (27, 2, &ROW_A3),
    ],
    &[
        (3, 4, &ROW_A0),
        (11, 4, &ROW_A1),
        (23, 3, &ROW_A2),
        (30, 2, &ROW_A3),
    ],
    &[(2, 4, &ROW_C0), (8, 3, &ROW_C1)],
    &[(2, 4, &ROW_C0), (12, 3, &ROW_C1)],
    &[(4, 4, &ROW_L0), (11, 3, &ROW_C1), (30, 2, &ROW_L2)],
];

fn l2_table(h: &Header) -> &'static [AllocRow] {
    let index = if h.low_sampling() {
        LOW_SAMPLING_TABLE
    } else {
        let per_channel = h.bitrate / h.channels() as u32;
        let rate = h.sample_rate();
        if per_channel <= LOW_BITRATE_LIMIT {
            2 + usize::from(rate == 32000)
        } else {
            usize::from(rate != 48000 && per_channel > HIGH_BITRATE_LIMIT)
        }
    };
    L2_TABLES[index]
}

/// Maps a quantized value to `(2v + 1 - levels) / levels`.
fn dequant(v: u32, levels: u32) -> f32 {
    (2.0 * v as f32 + 1.0 - levels as f32) / levels as f32
}

// ---------------------------------------------------------------------------------------------
// Frame decoder
// ---------------------------------------------------------------------------------------------

/// All decoder state; buffers are allocated once when the stream opens.
struct Decoder {
    t: &'static Tables,
    reservoir: Box<[u8; RESERVOIR_CAPACITY]>,
    reservoir_length: usize,
    l3: Box<Layer3>,
    synth: Box<[Synth; 2]>,
}

impl fmt::Debug for Decoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Decoder")
            .field("reservoir_len", &self.reservoir_length)
            .field("layer3", &self.l3)
            .finish_non_exhaustive()
    }
}

impl Decoder {
    fn new() -> Self {
        Self {
            t: tables(),
            reservoir: Box::new([0; RESERVOIR_CAPACITY]),
            reservoir_length: 0,
            l3: Box::new(Layer3::new()),
            synth: Box::new([Synth::new(), Synth::new()]),
        }
    }

    /// Clears the filter state after a corrupt frame (the reservoir is kept).
    fn reset_filters(&mut self) {
        self.l3.overlap = [[0.0; GRANULE_LINES]; 2];
        for s in &mut self.synth {
            s.reset();
        }
    }

    fn reset(&mut self) {
        self.reset_filters();
        self.reservoir_length = 0;
    }

    /// Appends a Layer III frame's main data to the reservoir; returns the bytes held before it.
    fn push_main_data(&mut self, frame: &[u8], h: &Header) -> usize {
        let main = frame.get(h.main_data_offset()..).unwrap_or(&[]);
        let main = &main[..main.len().min(RESERVOIR_CAPACITY)];
        let keep = RESERVOIR_CAPACITY - main.len();
        if self.reservoir_length > keep {
            self.reservoir
                .copy_within(self.reservoir_length - keep..self.reservoir_length, 0);
            self.reservoir_length = keep;
        }
        let before = self.reservoir_length;
        self.reservoir[before..before + main.len()].copy_from_slice(main);
        self.reservoir_length += main.len();
        before
    }

    /// Decodes one frame into `out` (`spf * channels` interleaved samples). False when corrupt.
    fn decode(&mut self, frame: &[u8], h: &Header, out: &mut [f32]) -> bool {
        match h.layer {
            1 => self.decode_layer1(frame, h, out),
            2 => self.decode_layer2(frame, h, out),
            _ => self.decode_layer3(frame, h, out),
        }
    }

    fn decode_layer3(&mut self, frame: &[u8], h: &Header, out: &mut [f32]) -> bool {
        let t = self.t;
        let channel_count = h.channels();
        let low_sampling = h.low_sampling();
        let si_start = if h.crc { PROTECTED_HEADER_SIZE } else { HEADER_SIZE };
        let side = frame
            .get(si_start..si_start + h.side_info_length())
            .and_then(|b| SideInfo::parse(b, h));
        let before = self.push_main_data(frame, h);
        let Some(side) = side else { return false };
        if side.main_data_begin > before {
            return false;
        }
        let data = &self.reservoir[before - side.main_data_begin..self.reservoir_length];
        let l3 = &mut *self.l3;
        if !low_sampling {
            l3.scalefactors_long = [[0; LONG_BANDS]; 2];
        }
        let mut bit = 0usize;
        for granule in 0..if low_sampling { 1 } else { 2 } {
            for ch in 0..channel_count {
                let g = &side.granule[granule][ch];
                let mut bit_reader = BitReader::new(data);
                bit_reader.set_position(bit);
                let end = bit + g.part2_3_length;
                let preflag = if low_sampling {
                    l3.read_scalefactors_low_sampling(
                        &mut bit_reader,
                        g,
                        ch,
                        ch == 1 && h.joint() && h.mode_extension & MODE_EXTENSION_INTENSITY != 0,
                    )
                } else {
                    l3.read_scalefactors_mpeg1(&mut bit_reader, g, ch, granule, side.scfsi[ch]);
                    g.preflag
                };
                let n = l3.huffman(t, &mut bit_reader, end, g, h.sr_index);
                l3.requantize(t, g, ch, h.sr_index, low_sampling, preflag, n);
                bit = end;
            }
            if channel_count == 2 && h.joint() {
                l3.stereo(t, h, &side.granule[granule][1]);
            }
            for ch in 0..channel_count {
                l3.hybrid(t, &side.granule[granule][ch], ch, h.sr_index);
                for (s, slot) in l3.slots.iter().enumerate() {
                    self.synth[ch].run(t, slot, out, (granule * GRANULE_LINES + s * SUBBANDS) * channel_count + ch, channel_count);
                }
            }
        }
        true
    }

    /// Decodes one Layer II frame into `out`. Returns false when it is corrupt.
    #[expect(
        clippy::too_many_lines,
        reason = "allocation, scale factors and samples are read in one bitstream pass"
    )]
    fn decode_layer2(&mut self, frame: &[u8], h: &Header, out: &mut [f32]) -> bool {
        let t = self.t;
        let channel_count = h.channels();
        let table = l2_table(h);
        let sblimit = table.last().map_or(0, |r| r.0);
        let bound = if h.joint() {
            (usize::from(h.mode_extension) + 1) * SUBBANDS_PER_BOUND_STEP
        } else {
            SUBBANDS
        }
        .min(sblimit);
        let mut bit_reader = BitReader::new(frame);
        bit_reader.skip(if h.crc { PROTECTED_HEADER_BITS } else { HEADER_BITS });
        let mut levels = [[0u32; SUBBANDS]; 2];
        let mut row = 0;
        for sb in 0..sblimit {
            while table[row].0 <= sb {
                row += 1;
            }
            let (_, allocation_bits, classes) = table[row];
            for ch in 0..if sb < bound { channel_count } else { 1 } {
                let a = bit_reader.read(allocation_bits) as usize;
                levels[ch][sb] = if a == 0 {
                    0
                } else {
                    classes.get(a - 1).map_or(0, |&l| u32::from(l))
                };
            }
            if sb >= bound {
                levels[1][sb] = levels[0][sb];
            }
        }
        let mut scfsi = [[0u32; SUBBANDS]; 2];
        for sb in 0..sblimit {
            for ch in 0..channel_count {
                if levels[ch][sb] != 0 {
                    scfsi[ch][sb] = bit_reader.read(SCALEFACTOR_SELECTION_BITS);
                }
            }
        }
        let mut scale = [[[0f32; LAYER2_PARTS]; SUBBANDS]; 2];
        for sb in 0..sblimit {
            for ch in 0..channel_count {
                if levels[ch][sb] == 0 {
                    continue;
                }
                let mut read_scale = || t.l12_scale[bit_reader.read(SCALEFACTOR_BITS) as usize];
                scale[ch][sb] = match scfsi[ch][sb] {
                    0 => [read_scale(), read_scale(), read_scale()],
                    1 => {
                        let a = read_scale();
                        [a, a, read_scale()]
                    }
                    2 => [read_scale(); LAYER2_PARTS],
                    _ => {
                        let a = read_scale();
                        let b = read_scale();
                        [a, b, b]
                    }
                };
            }
        }
        for granule in 0..LAYER2_GRANULES {
            let mut samples = [[[0f32; SUBBANDS]; LAYER2_GRANULE_SLOTS]; 2];
            for sb in 0..sblimit {
                for ch in 0..if sb < bound { channel_count } else { 1 } {
                    let l = levels[ch][sb];
                    if l == 0 {
                        continue;
                    }
                    let mut v = [0u32; LAYER2_GRANULE_SLOTS];
                    if matches!(l, 3 | 5 | 9) {
                        let mut code = bit_reader.read(match l {
                            3 => 5,
                            5 => 7,
                            _ => 10,
                        });
                        for x in &mut v {
                            *x = code % l;
                            code /= l;
                        }
                    } else {
                        let bits = (l + 1).trailing_zeros();
                        for x in &mut v {
                            *x = bit_reader.read(bits);
                        }
                    }
                    for k in 0..LAYER2_GRANULE_SLOTS {
                        let d = dequant(v[k], l);
                        samples[ch][k][sb] = d * scale[ch][sb][granule / LAYER2_GRANULES_PER_PART];
                        if sb >= bound && channel_count == 2 {
                            samples[1][k][sb] = d * scale[1][sb][granule / LAYER2_GRANULES_PER_PART];
                        }
                    }
                }
            }
            for ch in 0..channel_count {
                for k in 0..LAYER2_GRANULE_SLOTS {
                    self.synth[ch].run(t, &samples[ch][k], out, (granule * LAYER2_GRANULE_SLOTS + k) * SUBBANDS * channel_count + ch, channel_count);
                }
            }
        }
        true
    }

    fn decode_layer1(&mut self, frame: &[u8], h: &Header, out: &mut [f32]) -> bool {
        let t = self.t;
        let channel_count = h.channels();
        let bound = if h.joint() {
            (usize::from(h.mode_extension) + 1) * SUBBANDS_PER_BOUND_STEP
        } else {
            SUBBANDS
        };
        let mut bit_reader = BitReader::new(frame);
        bit_reader.skip(if h.crc { PROTECTED_HEADER_BITS } else { HEADER_BITS });
        let mut bits = [[0u32; SUBBANDS]; 2];
        for sb in 0..SUBBANDS {
            for ch in 0..if sb < bound { channel_count } else { 1 } {
                let a = bit_reader.read(LAYER1_ALLOCATION_BITS);
                if a == LAYER1_FORBIDDEN_ALLOCATION {
                    return false;
                }
                bits[ch][sb] = if a == 0 { 0 } else { a + 1 };
            }
            if sb >= bound {
                bits[1][sb] = bits[0][sb];
            }
        }
        let mut scale = [[0f32; SUBBANDS]; 2];
        for sb in 0..SUBBANDS {
            for ch in 0..channel_count {
                if bits[ch][sb] != 0 {
                    scale[ch][sb] = t.l12_scale[bit_reader.read(SCALEFACTOR_BITS) as usize];
                }
            }
        }
        for s in 0..LAYER1_SLOTS {
            let mut samples = [[0f32; SUBBANDS]; 2];
            for sb in 0..SUBBANDS {
                for ch in 0..if sb < bound { channel_count } else { 1 } {
                    let nb = bits[ch][sb];
                    if nb == 0 {
                        continue;
                    }
                    let d = dequant(bit_reader.read(nb), (1 << nb) - 1);
                    samples[ch][sb] = d * scale[ch][sb];
                    if sb >= bound && channel_count == 2 {
                        samples[1][sb] = d * scale[1][sb];
                    }
                }
            }
            for ch in 0..channel_count {
                self.synth[ch].run(t, &samples[ch], out, s * SUBBANDS * channel_count + ch, channel_count);
            }
        }
        true
    }
}

// ---------------------------------------------------------------------------------------------
// Stream
// ---------------------------------------------------------------------------------------------

/// A seekable MPEG audio stream decoded frame by frame.
struct Mp3Stream {
    data: Vec<u8>,
    /// Audio frames (any Xing/Info/VBRI frame removed).
    frames: Vec<FrameReference>,
    layer: u8,
    channels: usize,
    sample_rate: u32,
    samples_per_frame: usize,
    /// Decoded samples dropped at the start (encoder delay plus decoder delay).
    skip: u64,
    /// Decoded sample range `[discard_from, discard_to)` dropped as end padding.
    discard_from: u64,
    discard_to: u64,
    /// Output length in sample frames.
    total: u64,
    /// Next output sample frame.
    position: u64,
    /// One decoded frame, interleaved.
    buffer: Vec<f32>,
    /// Index of the frame held in `buf`.
    buffer_frame: Option<usize>,
    /// Frame the decoder state is ready to decode next.
    next_frame: usize,
    decoder: Decoder,
}

impl fmt::Debug for Mp3Stream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mp3Stream")
            .field("frames", &self.frames.len())
            .field("layer", &self.layer)
            .field("channels", &self.channels)
            .field("sample_rate", &self.sample_rate)
            .field("skip", &self.skip)
            .field("discard", &(self.discard_from..self.discard_to))
            .field("total", &self.total)
            .field("pos", &self.position)
            .field("decoder", &self.decoder)
            .finish_non_exhaustive()
    }
}

impl Mp3Stream {
    /// Decoded-sample index of output frame `p`.
    fn timeline(&self, p: u64) -> u64 {
        let q = p + self.skip;
        if q >= self.discard_from {
            q + (self.discard_to - self.discard_from)
        } else {
            q
        }
    }

    /// Decodes frame `i` into `buf` with the current decoder state.
    fn decode_frame(&mut self, i: usize) {
        let f = self.frames[i];
        let frame = &self.data[f.offset..f.offset + f.len];
        let ok = match Header::parse(frame) {
            Some(h) if h.layer == self.layer && h.channels() == self.channels => {
                self.decoder.decode(frame, &h, &mut self.buffer)
            }
            _ => false,
        };
        if !ok {
            self.buffer.fill(0.0);
            self.decoder.reset_filters();
        }
        self.buffer_frame = Some(i);
        self.next_frame = i + 1;
    }

    /// Restores the decoder state that sequential decoding has just before frame `target`.
    fn prime(&mut self, target: usize) {
        self.decoder.reset();
        // The synthesis filter remembers 15 slots of 32 samples; a Layer III slot also depends
        // on the previous granule's overlap. One frame suffices for Layer II and MPEG-1 Layer III
        // (two granules); Layer I frames hold 12 slots and LSF Layer III frames one granule.
        let preroll = if self.samples_per_frame == FRAME_SAMPLES { 1 } else { 2 };
        let start = target.saturating_sub(preroll);
        if self.layer == 3 {
            let mut first = start;
            let mut bytes = 0;
            while first > 0 && bytes < RESERVOIR_PRIME {
                first -= 1;
                let f = self.frames[first];
                let main_offset = Header::parse(&self.data[f.offset..f.offset + f.len])
                    .map_or(f.len, |h| h.main_data_offset());
                bytes += f.len.saturating_sub(main_offset);
            }
            for i in first..start {
                let f = self.frames[i];
                let frame = &self.data[f.offset..f.offset + f.len];
                if let Some(h) = Header::parse(frame) {
                    self.decoder.push_main_data(frame, &h);
                }
            }
        }
        for i in start..target {
            self.decode_frame(i);
        }
        self.next_frame = target;
    }
}

impl PcmSource for Mp3Stream {
    fn channels(&self) -> usize {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn frames(&self) -> Option<u64> {
        Some(self.total)
    }

    fn seek(&mut self, frame: u64) -> Result<(), CodecError> {
        self.position = frame.min(self.total);
        Ok(())
    }

    fn read(&mut self, out: &mut [f32]) -> usize {
        let channel_count = self.channels;
        let samples_per_frame = self.samples_per_frame as u64;
        let want = (out.len() / channel_count) as u64;
        let mut done = 0u64;
        while done < want && self.position < self.total {
            let q = self.timeline(self.position);
            let index = (q / samples_per_frame) as usize;
            if index >= self.frames.len() {
                break;
            }
            if self.buffer_frame != Some(index) {
                if self.next_frame != index {
                    self.prime(index);
                }
                self.decode_frame(index);
            }
            let offset = q % samples_per_frame;
            let mut n = (samples_per_frame - offset).min(want - done).min(self.total - self.position);
            if q < self.discard_from {
                n = n.min(self.discard_from - q);
            }
            let source = &self.buffer[offset as usize * channel_count..(offset + n) as usize * channel_count];
            out[done as usize * channel_count..(done + n) as usize * channel_count].copy_from_slice(source);
            done += n;
            self.position += n;
        }
        (done as usize) * channel_count
    }
}

/// Opens an MPEG-1/2/2.5 Layer I, II or III elementary stream (optionally wrapped in `ID3v2`,
/// `ID3v1` and `APEv2` tags).
///
/// The whole stream is indexed up front. Encoder delay and padding from a LAME/ffmpeg Info tag
/// are trimmed the way ffmpeg does, so the output length matches ffmpeg's.
///
/// # Errors
///
/// [`CodecError::Invalid`] when no MPEG audio frames are found, and
/// [`CodecError::Unsupported`] for free-format bitstreams.
pub fn open(data: Vec<u8>) -> Result<Box<dyn PcmSource>, CodecError> {
    let (start, end) = audio_bounds(&data);
    let Some((first, mut frames)) = index_frames(&data, start, end) else {
        return Err(if has_free_format(&data, start, end) {
            CodecError::Unsupported("free-format MPEG audio")
        } else {
            CodecError::Invalid("no MPEG audio frames found")
        });
    };
    let tag = frames
        .first()
        .and_then(|f| parse_vbr_tag(&data[f.offset..f.offset + f.len], &first));
    if tag.is_some() {
        frames.remove(0);
    }
    if frames.is_empty() {
        return Err(CodecError::Invalid("no MPEG audio frames found"));
    }
    let samples_per_frame = first.samples_per_frame();
    let decoded = frames.len() as u64 * samples_per_frame as u64;
    let (skip, discard_from, discard_to) = match tag.and_then(|t| t.gapless.map(|g| (t.frames, g)))
    {
        Some((tag_frames, (delay, padding))) => {
            let skip = (delay + DECODER_DELAY).min(decoded);
            let nominal = tag_frames.map_or(decoded, |n| n * samples_per_frame as u64).min(decoded);
            let to = nominal.max(skip);
            let from = (nominal + DECODER_DELAY)
                .saturating_sub(padding)
                .clamp(skip, to);
            (skip, from, to)
        }
        None => (0, decoded, decoded),
    };
    let total = decoded - skip - (discard_to - discard_from);
    let channels = first.channels();
    Ok(Box::new(Mp3Stream {
        layer: first.layer,
        channels,
        sample_rate: first.sample_rate(),
        samples_per_frame,
        skip,
        discard_from,
        discard_to,
        total,
        position: 0,
        buffer: vec![0.0; samples_per_frame * channels],
        buffer_frame: None,
        next_frame: 0,
        decoder: Decoder::new(),
        frames,
        data,
    }))
}

/// Cheap check for an MPEG audio stream: an `ID3v2` tag, or two consecutive matching frame
/// headers near the start.
#[must_use]
pub fn probe(data: &[u8]) -> bool {
    let start = skip_id3v2(data);
    if start > 0 {
        return true;
    }
    sync(data, 0, PROBE_WINDOW.min(data.len()), data.len(), None)
        .is_some_and(|(p, h)| p + h.frame_length + HEADER_SIZE <= data.len())
}

/// Big-value table 1 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 2 + y`.
#[rustfmt::skip]
const HUFF_1: [u32; 4] = [
    0x0100_0001, 0x0300_0001, 0x0200_0001, 0x0300_0000,
];
/// Big-value table 2 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 3 + y`.
#[rustfmt::skip]
const HUFF_2: [u32; 9] = [
    0x0100_0001, 0x0300_0002, 0x0600_0001, 0x0300_0003, 0x0300_0001, 0x0500_0001, 0x0500_0003, 0x0500_0002,
    0x0600_0000,
];
/// Big-value table 3 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 3 + y`.
#[rustfmt::skip]
const HUFF_3: [u32; 9] = [
    0x0200_0003, 0x0200_0002, 0x0600_0001, 0x0300_0001, 0x0200_0001, 0x0500_0001, 0x0500_0003, 0x0500_0002,
    0x0600_0000,
];
/// Big-value table 5 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 4 + y`.
#[rustfmt::skip]
const HUFF_5: [u32; 16] = [
    0x0100_0001, 0x0300_0002, 0x0600_0006, 0x0700_0005, 0x0300_0003, 0x0300_0001, 0x0600_0004, 0x0700_0004,
    0x0600_0007, 0x0600_0005, 0x0700_0007, 0x0800_0001, 0x0700_0006, 0x0600_0001, 0x0700_0001, 0x0800_0000,
];
/// Big-value table 6 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 4 + y`.
#[rustfmt::skip]
const HUFF_6: [u32; 16] = [
    0x0300_0007, 0x0300_0003, 0x0500_0005, 0x0700_0001, 0x0300_0006, 0x0200_0002, 0x0400_0003, 0x0500_0002,
    0x0400_0005, 0x0400_0004, 0x0500_0004, 0x0600_0001, 0x0600_0003, 0x0500_0003, 0x0600_0002, 0x0700_0000,
];
/// Big-value table 7 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 6 + y`.
#[rustfmt::skip]
const HUFF_7: [u32; 36] = [
    0x0100_0001, 0x0300_0002, 0x0600_000a, 0x0800_0013, 0x0800_0010, 0x0900_000a, 0x0300_0003, 0x0400_0003,
    0x0600_0007, 0x0700_000a, 0x0700_0005, 0x0800_0003, 0x0600_000b, 0x0500_0004, 0x0700_000d, 0x0800_0011,
    0x0800_0008, 0x0900_0004, 0x0700_000c, 0x0700_000b, 0x0800_0012, 0x0900_000f, 0x0900_000b, 0x0900_0002,
    0x0700_0007, 0x0700_0006, 0x0800_0009, 0x0900_000e, 0x0900_0003, 0x0a00_0001, 0x0800_0006, 0x0800_0004,
    0x0900_0005, 0x0a00_0003, 0x0a00_0002, 0x0a00_0000,
];
/// Big-value table 8 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 6 + y`.
#[rustfmt::skip]
const HUFF_8: [u32; 36] = [
    0x0200_0003, 0x0300_0004, 0x0600_0006, 0x0800_0012, 0x0800_000c, 0x0900_0005, 0x0300_0005, 0x0200_0001,
    0x0400_0002, 0x0800_0010, 0x0800_0009, 0x0800_0003, 0x0600_0007, 0x0400_0003, 0x0600_0005, 0x0800_000e,
    0x0800_0007, 0x0900_0003, 0x0800_0013, 0x0800_0011, 0x0800_000f, 0x0900_000d, 0x0900_000a, 0x0a00_0004,
    0x0800_000d, 0x0700_0005, 0x0800_0008, 0x0900_000b, 0x0a00_0005, 0x0a00_0001, 0x0900_000c, 0x0800_0004,
    0x0900_0004, 0x0900_0001, 0x0b00_0001, 0x0b00_0000,
];
/// Big-value table 9 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 6 + y`.
#[rustfmt::skip]
const HUFF_9: [u32; 36] = [
    0x0300_0007, 0x0300_0005, 0x0500_0009, 0x0600_000e, 0x0800_000f, 0x0900_0007, 0x0300_0006, 0x0300_0004,
    0x0400_0005, 0x0500_0005, 0x0600_0006, 0x0800_0007, 0x0400_0007, 0x0400_0006, 0x0500_0008, 0x0600_0008,
    0x0700_0008, 0x0800_0005, 0x0600_000f, 0x0500_0006, 0x0600_0009, 0x0700_000a, 0x0700_0005, 0x0800_0001,
    0x0700_000b, 0x0600_0007, 0x0700_0009, 0x0700_0006, 0x0800_0004, 0x0900_0001, 0x0800_000e, 0x0700_0004,
    0x0800_0006, 0x0800_0002, 0x0900_0006, 0x0900_0000,
];
/// Big-value table 10 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 8 + y`.
#[rustfmt::skip]
const HUFF_10: [u32; 64] = [
    0x0100_0001, 0x0300_0002, 0x0600_000a, 0x0800_0017, 0x0900_0023, 0x0900_001e, 0x0900_000c, 0x0a00_0011,
    0x0300_0003, 0x0400_0003, 0x0600_0008, 0x0700_000c, 0x0800_0012, 0x0900_0015, 0x0800_000c, 0x0800_0007,
    0x0600_000b, 0x0600_0009, 0x0700_000f, 0x0800_0015, 0x0900_0020, 0x0a00_0028, 0x0900_0013, 0x0900_0006,
    0x0700_000e, 0x0700_000d, 0x0800_0016, 0x0900_0022, 0x0a00_002e, 0x0a00_0017, 0x0900_0012, 0x0a00_0007,
    0x0800_0014, 0x0800_0013, 0x0900_0021, 0x0a00_002f, 0x0a00_001b, 0x0a00_0016, 0x0a00_0009, 0x0a00_0003,
    0x0900_001f, 0x0900_0016, 0x0a00_0029, 0x0a00_001a, 0x0b00_0015, 0x0b00_0014, 0x0a00_0005, 0x0b00_0003,
    0x0800_000e, 0x0800_000d, 0x0900_000a, 0x0a00_000b, 0x0a00_0010, 0x0a00_0006, 0x0b00_0005, 0x0b00_0001,
    0x0900_0009, 0x0800_0008, 0x0900_0007, 0x0a00_0008, 0x0a00_0004, 0x0b00_0004, 0x0b00_0002, 0x0b00_0000,
];
/// Big-value table 11 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 8 + y`.
#[rustfmt::skip]
const HUFF_11: [u32; 64] = [
    0x0200_0003, 0x0300_0004, 0x0500_000a, 0x0700_0018, 0x0800_0022, 0x0900_0021, 0x0800_0015, 0x0900_000f,
    0x0300_0005, 0x0300_0003, 0x0400_0004, 0x0600_000a, 0x0800_0020, 0x0800_0011, 0x0700_000b, 0x0800_000a,
    0x0500_000b, 0x0500_0007, 0x0600_000d, 0x0700_0012, 0x0800_001e, 0x0900_001f, 0x0800_0014, 0x0800_0005,
    0x0700_0019, 0x0600_000b, 0x0700_0013, 0x0900_003b, 0x0800_001b, 0x0a00_0012, 0x0800_000c, 0x0900_0005,
    0x0800_0023, 0x0800_0021, 0x0800_001f, 0x0900_003a, 0x0900_001e, 0x0a00_0010, 0x0900_0007, 0x0a00_0005,
    0x0800_001c, 0x0800_001a, 0x0900_0020, 0x0a00_0013, 0x0a00_0011, 0x0b00_000f, 0x0a00_0008, 0x0b00_000e,
    0x0800_000e, 0x0700_000c, 0x0700_0009, 0x0800_000d, 0x0900_000e, 0x0a00_0009, 0x0a00_0004, 0x0a00_0001,
    0x0800_000b, 0x0700_0004, 0x0800_0006, 0x0900_0006, 0x0a00_0006, 0x0a00_0003, 0x0a00_0002, 0x0a00_0000,
];
/// Big-value table 12 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 8 + y`.
#[rustfmt::skip]
const HUFF_12: [u32; 64] = [
    0x0400_0009, 0x0300_0006, 0x0500_0010, 0x0700_0021, 0x0800_0029, 0x0900_0027, 0x0900_0026, 0x0900_001a,
    0x0300_0007, 0x0300_0005, 0x0400_0006, 0x0500_0009, 0x0700_0017, 0x0700_0010, 0x0800_001a, 0x0800_000b,
    0x0500_0011, 0x0400_0007, 0x0500_000b, 0x0600_000e, 0x0700_0015, 0x0800_001e, 0x0700_000a, 0x0800_0007,
    0x0600_0011, 0x0500_000a, 0x0600_000f, 0x0600_000c, 0x0700_0012, 0x0800_001c, 0x0800_000e, 0x0800_0005,
    0x0700_0020, 0x0600_000d, 0x0700_0016, 0x0700_0013, 0x0800_0012, 0x0800_0010, 0x0800_0009, 0x0900_0005,
    0x0800_0028, 0x0700_0011, 0x0800_001f, 0x0800_001d, 0x0800_0011, 0x0900_000d, 0x0800_0004, 0x0900_0002,
    0x0800_001b, 0x0700_000c, 0x0700_000b, 0x0800_000f, 0x0800_000a, 0x0900_0007, 0x0900_0004, 0x0a00_0001,
    0x0900_001b, 0x0800_000c, 0x0800_0008, 0x0900_000c, 0x0900_0006, 0x0900_0003, 0x0900_0001, 0x0a00_0000,
];
/// Big-value table 13 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 16 + y`.
#[rustfmt::skip]
const HUFF_13: [u32; 256] = [
    0x0100_0001, 0x0400_0005, 0x0600_000e, 0x0700_0015, 0x0800_0022, 0x0900_0033, 0x0900_002e, 0x0a00_0047,
    0x0900_002a, 0x0a00_0034, 0x0b00_0044, 0x0b00_0034, 0x0c00_0043, 0x0c00_002c, 0x0d00_002b, 0x0d00_0013,
    0x0300_0003, 0x0400_0004, 0x0600_000c, 0x0700_0013, 0x0800_001f, 0x0800_001a, 0x0900_002c, 0x0900_0021,
    0x0900_001f, 0x0900_0018, 0x0a00_0020, 0x0a00_0018, 0x0b00_001f, 0x0c00_0023, 0x0c00_0016, 0x0c00_000e,
    0x0600_000f, 0x0600_000d, 0x0700_0017, 0x0800_0024, 0x0900_003b, 0x0900_0031, 0x0a00_004d, 0x0a00_0041,
    0x0900_001d, 0x0a00_0028, 0x0a00_001e, 0x0b00_0028, 0x0b00_001b, 0x0c00_0021, 0x0d00_002a, 0x0d00_0010,
    0x0700_0016, 0x0700_0014, 0x0800_0025, 0x0900_003d, 0x0900_0038, 0x0a00_004f, 0x0a00_0049, 0x0a00_0040,
    0x0a00_002b, 0x0b00_004c, 0x0b00_0038, 0x0b00_0025, 0x0b00_001a, 0x0c00_001f, 0x0d00_0019, 0x0d00_000e,
    0x0800_0023, 0x0700_0010, 0x0900_003c, 0x0900_0039, 0x0a00_0061, 0x0a00_004b, 0x0b00_0072, 0x0b00_005b,
    0x0a00_0036, 0x0b00_0049, 0x0b00_0037, 0x0c00_0029, 0x0c00_0030, 0x0d00_0035, 0x0d00_0017, 0x0e00_0018,
    0x0900_003a, 0x0800_001b, 0x0900_0032, 0x0a00_0060, 0x0a00_004c, 0x0a00_0046, 0x0b00_005d, 0x0b00_0054,
    0x0b00_004d, 0x0b00_003a, 0x0c00_004f, 0x0b00_001d, 0x0d00_004a, 0x0d00_0031, 0x0e00_0029, 0x0e00_0011,
    0x0900_002f, 0x0900_002d, 0x0a00_004e, 0x0a00_004a, 0x0b00_0073, 0x0b00_005e, 0x0b00_005a, 0x0b00_004f,
    0x0b00_0045, 0x0c00_0053, 0x0c00_0047, 0x0c00_0032, 0x0d00_003b, 0x0d00_0026, 0x0e00_0024, 0x0e00_000f,
    0x0a00_0048, 0x0900_0022, 0x0a00_0038, 0x0b00_005f, 0x0b00_005c, 0x0b00_0055, 0x0c00_005b, 0x0c00_005a,
    0x0c00_0056, 0x0c00_0049, 0x0d00_004d, 0x0d00_0041, 0x0d00_0033, 0x0e00_002c, 0x1000_002b, 0x1000_002a,
    0x0900_002b, 0x0800_0014, 0x0900_001e, 0x0a00_002c, 0x0a00_0037, 0x0b00_004e, 0x0b00_0048, 0x0c00_0057,
    0x0c00_004e, 0x0c00_003d, 0x0c00_002e, 0x0d00_0036, 0x0d00_0025, 0x0e00_001e, 0x0f00_0014, 0x0f00_0010,
    0x0a00_0035, 0x0900_0019, 0x0a00_0029, 0x0a00_0025, 0x0b00_002c, 0x0b00_003b, 0x0b00_0036, 0x0d00_0051,
    0x0c00_0042, 0x0d00_004c, 0x0d00_0039, 0x0e00_0036, 0x0e00_0025, 0x0e00_0012, 0x1000_0027, 0x0f00_000b,
    0x0a00_0023, 0x0a00_0021, 0x0a00_001f, 0x0b00_0039, 0x0b00_002a, 0x0c00_0052, 0x0c00_0048, 0x0d00_0050,
    0x0c00_002f, 0x0d00_003a, 0x0e00_0037, 0x0d00_0015, 0x0e00_0016, 0x0f00_001a, 0x1000_0026, 0x1100_0016,
    0x0b00_0035, 0x0a00_0019, 0x0a00_0017, 0x0b00_0026, 0x0c00_0046, 0x0c00_003c, 0x0c00_0033, 0x0c00_0024,
    0x0d00_0037, 0x0d00_001a, 0x0d00_0022, 0x0e00_0017, 0x0f00_001b, 0x0f00_000e, 0x0f00_0009, 0x1000_0007,
    0x0b00_0022, 0x0b00_0020, 0x0b00_001c, 0x0c00_0027, 0x0c00_0031, 0x0d00_004b, 0x0c00_001e, 0x0d00_0034,
    0x0e00_0030, 0x0e00_0028, 0x0f00_0034, 0x0f00_001c, 0x0f00_0012, 0x1000_0011, 0x1000_0009, 0x1000_0005,
    0x0c00_002d, 0x0b00_0015, 0x0c00_0022, 0x0d00_0040, 0x0d00_0038, 0x0d00_0032, 0x0e00_0031, 0x0e00_002d,
    0x0e00_001f, 0x0e00_0013, 0x0e00_000c, 0x0f00_000f, 0x1000_000a, 0x0f00_0007, 0x1000_0006, 0x1000_0003,
    0x0d00_0030, 0x0c00_0017, 0x0c00_0014, 0x0d00_0027, 0x0d00_0024, 0x0d00_0023, 0x0f00_0035, 0x0e00_0015,
    0x0e00_0010, 0x1100_0017, 0x0f00_000d, 0x0f00_000a, 0x0f00_0006, 0x1100_0001, 0x1000_0004, 0x1000_0002,
    0x0c00_0010, 0x0c00_000f, 0x0d00_0011, 0x0e00_001b, 0x0e00_0019, 0x0e00_0014, 0x0f00_001d, 0x0e00_000b,
    0x0f00_0011, 0x0f00_000c, 0x1000_0010, 0x1000_0008, 0x1300_0001, 0x1200_0001, 0x1300_0000, 0x1000_0001,
];
/// Big-value table 15 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 16 + y`.
#[rustfmt::skip]
const HUFF_15: [u32; 256] = [
    0x0300_0007, 0x0400_000c, 0x0500_0012, 0x0700_0035, 0x0700_002f, 0x0800_004c, 0x0900_007c, 0x0900_006c,
    0x0900_0059, 0x0a00_007b, 0x0a00_006c, 0x0b00_0077, 0x0b00_006b, 0x0b00_0051, 0x0c00_007a, 0x0d00_003f,
    0x0400_000d, 0x0300_0005, 0x0500_0010, 0x0600_001b, 0x0700_002e, 0x0700_0024, 0x0800_003d, 0x0800_0033,
    0x0800_002a, 0x0900_0046, 0x0900_0034, 0x0a00_0053, 0x0a00_0041, 0x0a00_0029, 0x0b00_003b, 0x0b00_0024,
    0x0500_0013, 0x0500_0011, 0x0500_000f, 0x0600_0018, 0x0700_0029, 0x0700_0022, 0x0800_003b, 0x0800_0030,
    0x0800_0028, 0x0900_0040, 0x0900_0032, 0x0a00_004e, 0x0a00_003e, 0x0b00_0050, 0x0b00_0038, 0x0b00_0021,
    0x0600_001d, 0x0600_001c, 0x0600_0019, 0x0700_002b, 0x0700_0027, 0x0800_003f, 0x0800_0037, 0x0900_005d,
    0x0900_004c, 0x0900_003b, 0x0a00_005d, 0x0a00_0048, 0x0a00_0036, 0x0b00_004b, 0x0b00_0032, 0x0b00_001d,
    0x0700_0034, 0x0600_0016, 0x0700_002a, 0x0700_0028, 0x0800_0043, 0x0800_0039, 0x0900_005f, 0x0900_004f,
    0x0900_0048, 0x0900_0039, 0x0a00_0059, 0x0a00_0045, 0x0a00_0031, 0x0b00_0042, 0x0b00_002e, 0x0b00_001b,
    0x0800_004d, 0x0700_0025, 0x0700_0023, 0x0800_0042, 0x0800_003a, 0x0800_0034, 0x0900_005b, 0x0900_004a,
    0x0900_003e, 0x0900_0030, 0x0a00_004f, 0x0a00_003f, 0x0b00_005a, 0x0b00_003e, 0x0b00_0028, 0x0c00_0026,
    0x0900_007d, 0x0700_0020, 0x0800_003c, 0x0800_0038, 0x0800_0032, 0x0900_005c, 0x0900_004e, 0x0900_0041,
    0x0900_0037, 0x0a00_0057, 0x0a00_0047, 0x0a00_0033, 0x0b00_0049, 0x0b00_0033, 0x0c00_0046, 0x0c00_001e,
    0x0900_006d, 0x0800_0035, 0x0800_0031, 0x0900_005e, 0x0900_0058, 0x0900_004b, 0x0900_0042, 0x0a00_007a,
    0x0a00_005b, 0x0a00_0049, 0x0a00_0038, 0x0a00_002a, 0x0b00_0040, 0x0b00_002c, 0x0b00_0015, 0x0c00_0019,
    0x0900_005a, 0x0800_002b, 0x0800_0029, 0x0900_004d, 0x0900_0049, 0x0900_003f, 0x0900_0038, 0x0a00_005c,
    0x0a00_004d, 0x0a00_0042, 0x0a00_002f, 0x0b00_0043, 0x0b00_0030, 0x0c00_0035, 0x0c00_0024, 0x0c00_0014,
    0x0900_0047, 0x0800_0022, 0x0900_0043, 0x0900_003c, 0x0900_003a, 0x0900_0031, 0x0a00_0058, 0x0a00_004c,
    0x0a00_0043, 0x0b00_006a, 0x0b00_0047, 0x0b00_0036, 0x0b00_0026, 0x0c00_0027, 0x0c00_0017, 0x0c00_000f,
    0x0a00_006d, 0x0900_0035, 0x0900_0033, 0x0900_002f, 0x0a00_005a, 0x0a00_0052, 0x0a00_003a, 0x0a00_0039,
    0x0a00_0030, 0x0b00_0048, 0x0b00_0039, 0x0b00_0029, 0x0b00_0017, 0x0c00_001b, 0x0d00_003e, 0x0c00_0009,
    0x0a00_0056, 0x0900_002a, 0x0900_0028, 0x0900_0025, 0x0a00_0046, 0x0a00_0040, 0x0a00_0034, 0x0a00_002b,
    0x0b00_0046, 0x0b00_0037, 0x0b00_002a, 0x0b00_0019, 0x0c00_001d, 0x0c00_0012, 0x0c00_000b, 0x0d00_000b,
    0x0b00_0076, 0x0a00_0044, 0x0900_001e, 0x0a00_0037, 0x0a00_0032, 0x0a00_002e, 0x0b00_004a, 0x0b00_0041,
    0x0b00_0031, 0x0b00_0027, 0x0b00_0018, 0x0b00_0010, 0x0c00_0016, 0x0c00_000d, 0x0d00_000e, 0x0d00_0007,
    0x0b00_005b, 0x0a00_002c, 0x0a00_0027, 0x0a00_0026, 0x0a00_0022, 0x0b00_003f, 0x0b00_0034, 0x0b00_002d,
    0x0b00_001f, 0x0c00_0034, 0x0c00_001c, 0x0c00_0013, 0x0c00_000e, 0x0c00_0008, 0x0d00_0009, 0x0d00_0003,
    0x0c00_007b, 0x0b00_003c, 0x0b00_003a, 0x0b00_0035, 0x0b00_002f, 0x0b00_002b, 0x0b00_0020, 0x0b00_0016,
    0x0c00_0025, 0x0c00_0018, 0x0c00_0011, 0x0c00_000c, 0x0d00_000f, 0x0d00_000a, 0x0c00_0002, 0x0d00_0001,
    0x0c00_0047, 0x0b00_0025, 0x0b00_0022, 0x0b00_001e, 0x0b00_001c, 0x0b00_0014, 0x0b00_0011, 0x0c00_001a,
    0x0c00_0015, 0x0c00_0010, 0x0c00_000a, 0x0c00_0006, 0x0d00_0008, 0x0d00_0006, 0x0d00_0002, 0x0d00_0000,
];
/// Big-value table 16 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 16 + y`.
#[rustfmt::skip]
const HUFF_16: [u32; 256] = [
    0x0100_0001, 0x0400_0005, 0x0600_000e, 0x0800_002c, 0x0900_004a, 0x0900_003f, 0x0a00_006e, 0x0a00_005d,
    0x0b00_00ac, 0x0b00_0095, 0x0b00_008a, 0x0c00_00f2, 0x0c00_00e1, 0x0c00_00c3, 0x0d00_0178, 0x0900_0011,
    0x0300_0003, 0x0400_0004, 0x0600_000c, 0x0700_0014, 0x0800_0023, 0x0900_003e, 0x0900_0035, 0x0900_002f,
    0x0a00_0053, 0x0a00_004b, 0x0a00_0044, 0x0b00_0077, 0x0c00_00c9, 0x0b00_006b, 0x0c00_00cf, 0x0800_0009,
    0x0600_000f, 0x0600_000d, 0x0700_0017, 0x0800_0026, 0x0900_0043, 0x0900_003a, 0x0a00_0067, 0x0a00_005a,
    0x0b00_00a1, 0x0a00_0048, 0x0b00_007f, 0x0b00_0075, 0x0b00_006e, 0x0c00_00d1, 0x0c00_00ce, 0x0900_0010,
    0x0800_002d, 0x0700_0015, 0x0800_0027, 0x0900_0045, 0x0900_0040, 0x0a00_0072, 0x0a00_0063, 0x0a00_0057,
    0x0b00_009e, 0x0b00_008c, 0x0c00_00fc, 0x0c00_00d4, 0x0c00_00c7, 0x0d00_0183, 0x0d00_016d, 0x0a00_001a,
    0x0900_004b, 0x0800_0024, 0x0900_0044, 0x0900_0041, 0x0a00_0073, 0x0a00_0065, 0x0b00_00b3, 0x0b00_00a4,
    0x0b00_009b, 0x0c00_0108, 0x0c00_00f6, 0x0c00_00e2, 0x0d00_018b, 0x0d00_017e, 0x0d00_016a, 0x0900_0009,
    0x0900_0042, 0x0800_001e, 0x0900_003b, 0x0900_0038, 0x0a00_0066, 0x0b00_00b9, 0x0b00_00ad, 0x0c00_0109,
    0x0b00_008e, 0x0c00_00fd, 0x0c00_00e8, 0x0d00_0190, 0x0d00_0184, 0x0d00_017a, 0x0e00_01bd, 0x0a00_0010,
    0x0a00_006f, 0x0900_0036, 0x0900_0034, 0x0a00_0064, 0x0b00_00b8, 0x0b00_00b2, 0x0b00_00a0, 0x0b00_0085,
    0x0c00_0101, 0x0c00_00f4, 0x0c00_00e4, 0x0c00_00d9, 0x0d00_0181, 0x0d00_016e, 0x0e00_02cb, 0x0a00_000a,
    0x0a00_0062, 0x0900_0030, 0x0a00_005b, 0x0a00_0058, 0x0b00_00a5, 0x0b00_009d, 0x0b00_0094, 0x0c00_0105,
    0x0c00_00f8, 0x0d00_0197, 0x0d00_018d, 0x0d00_0174, 0x0d00_017c, 0x0f00_0379, 0x0f00_0374, 0x0a00_0008,
    0x0a00_0055, 0x0a00_0054, 0x0a00_0051, 0x0b00_009f, 0x0b00_009c, 0x0b00_008f, 0x0c00_0104, 0x0c00_00f9,
    0x0d00_01ab, 0x0d00_0191, 0x0d00_0188, 0x0d00_017f, 0x0e00_02d7, 0x0e00_02c9, 0x0e00_02c4, 0x0a00_0007,
    0x0b00_009a, 0x0a00_004c, 0x0a00_0049, 0x0b00_008d, 0x0b00_0083, 0x0c00_0100, 0x0c00_00f5, 0x0d00_01aa,
    0x0d00_0196, 0x0d00_018a, 0x0d00_0180, 0x0e00_02df, 0x0d00_0167, 0x0e00_02c6, 0x0d00_0160, 0x0b00_000b,
    0x0b00_008b, 0x0b00_0081, 0x0a00_0043, 0x0b00_007d, 0x0c00_00f7, 0x0c00_00e9, 0x0c00_00e5, 0x0c00_00db,
    0x0d00_0189, 0x0e00_02e7, 0x0e00_02e1, 0x0e00_02d0, 0x0f00_0375, 0x0f00_0372, 0x0e00_01b7, 0x0a00_0004,
    0x0c00_00f3, 0x0b00_0078, 0x0b00_0076, 0x0b00_0073, 0x0c00_00e3, 0x0c00_00df, 0x0d00_018c, 0x0e00_02ea,
    0x0e00_02e6, 0x0e00_02e0, 0x0e00_02d1, 0x0e00_02c8, 0x0e00_02c2, 0x0d00_00df, 0x0e00_01b4, 0x0b00_0006,
    0x0c00_00ca, 0x0c00_00e0, 0x0c00_00de, 0x0c00_00da, 0x0c00_00d8, 0x0d00_0185, 0x0d00_0182, 0x0d00_017d,
    0x0d00_016c, 0x0f00_0378, 0x0e00_01bb, 0x0e00_02c3, 0x0e00_01b8, 0x0e00_01b5, 0x1000_06c0, 0x0b00_0004,
    0x0e00_02eb, 0x0c00_00d3, 0x0c00_00d2, 0x0c00_00d0, 0x0d00_0172, 0x0d00_017b, 0x0e00_02de, 0x0e00_02d3,
    0x0e00_02ca, 0x1000_06c7, 0x0f00_0373, 0x0f00_036d, 0x0f00_036c, 0x1100_0d83, 0x0f00_0361, 0x0b00_0002,
    0x0d00_0179, 0x0d00_0171, 0x0b00_0066, 0x0c00_00bb, 0x0e00_02d6, 0x0e00_02d2, 0x0d00_0166, 0x0e00_02c7,
    0x0e00_02c5, 0x0f00_0362, 0x1000_06c6, 0x0f00_0367, 0x1100_0d82, 0x0f00_0366, 0x0e00_01b2, 0x0b00_0000,
    0x0900_000c, 0x0800_000a, 0x0800_0007, 0x0900_000b, 0x0900_000a, 0x0a00_0011, 0x0a00_000b, 0x0a00_0009,
    0x0b00_000d, 0x0b00_000c, 0x0b00_000a, 0x0b00_0007, 0x0b00_0005, 0x0b00_0003, 0x0b00_0001, 0x0800_0003,
];
/// Big-value table 24 (ISO/IEC 11172-3 Table B.7): `length << 24 | code` for each `x * 16 + y`.
#[rustfmt::skip]
const HUFF_24: [u32; 256] = [
    0x0400_000f, 0x0400_000d, 0x0600_002e, 0x0700_0050, 0x0800_0092, 0x0900_0106, 0x0900_00f8, 0x0a00_01b2,
    0x0a00_01aa, 0x0b00_029d, 0x0b00_028d, 0x0b00_0289, 0x0b00_026d, 0x0b00_0205, 0x0c00_0408, 0x0900_0058,
    0x0400_000e, 0x0400_000c, 0x0500_0015, 0x0600_0026, 0x0700_0047, 0x0800_0082, 0x0800_007a, 0x0900_00d8,
    0x0900_00d1, 0x0900_00c6, 0x0a00_0147, 0x0a00_0159, 0x0a00_013f, 0x0a00_0129, 0x0a00_0117, 0x0800_002a,
    0x0600_002f, 0x0500_0016, 0x0600_0029, 0x0700_004a, 0x0700_0044, 0x0800_0080, 0x0800_0078, 0x0900_00dd,
    0x0900_00cf, 0x0900_00c2, 0x0900_00b6, 0x0a00_0154, 0x0a00_013b, 0x0a00_0127, 0x0b00_021d, 0x0700_0012,
    0x0700_0051, 0x0600_0027, 0x0700_004b, 0x0700_0046, 0x0800_0086, 0x0800_007d, 0x0800_0074, 0x0900_00dc,
    0x0900_00cc, 0x0900_00be, 0x0900_00b2, 0x0a00_0145, 0x0a00_0137, 0x0a00_0125, 0x0a00_010f, 0x0700_0010,
    0x0800_0093, 0x0700_0048, 0x0700_0045, 0x0800_0087, 0x0800_007f, 0x0800_0076, 0x0800_0070, 0x0900_00d2,
    0x0900_00c8, 0x0900_00bc, 0x0a00_0160, 0x0a00_0143, 0x0a00_0132, 0x0a00_011d, 0x0b00_021c, 0x0700_000e,
    0x0900_0107, 0x0700_0042, 0x0800_0081, 0x0800_007e, 0x0800_0077, 0x0800_0072, 0x0900_00d6, 0x0900_00ca,
    0x0900_00c0, 0x0900_00b4, 0x0a00_0155, 0x0a00_013d, 0x0a00_012d, 0x0a00_0119, 0x0a00_0106, 0x0700_000c,
    0x0900_00f9, 0x0800_007b, 0x0800_0079, 0x0800_0075, 0x0800_0071, 0x0900_00d7, 0x0900_00ce, 0x0900_00c3,
    0x0900_00b9, 0x0a00_015b, 0x0a00_014a, 0x0a00_0134, 0x0a00_0123, 0x0a00_0110, 0x0b00_0208, 0x0700_000a,
    0x0a00_01b3, 0x0800_0073, 0x0800_006f, 0x0800_006d, 0x0900_00d3, 0x0900_00cb, 0x0900_00c4, 0x0900_00bb,
    0x0a00_0161, 0x0a00_014c, 0x0a00_0139, 0x0a00_012a, 0x0a00_011b, 0x0b00_0213, 0x0b00_017d, 0x0800_0011,
    0x0a00_01ab, 0x0900_00d4, 0x0900_00d0, 0x0900_00cd, 0x0900_00c9, 0x0900_00c1, 0x0900_00ba, 0x0900_00b1,
    0x0900_00a9, 0x0a00_0140, 0x0a00_012f, 0x0a00_011e, 0x0a00_010c, 0x0b00_0202, 0x0b00_0179, 0x0800_0010,
    0x0a00_014f, 0x0900_00c7, 0x0900_00c5, 0x0900_00bf, 0x0900_00bd, 0x0900_00b5, 0x0900_00ae, 0x0a00_014d,
    0x0a00_0141, 0x0a00_0131, 0x0a00_0121, 0x0a00_0113, 0x0b00_0209, 0x0b00_017b, 0x0b00_0173, 0x0800_000b,
    0x0b00_029c, 0x0900_00b8, 0x0900_00b7, 0x0900_00b3, 0x0900_00af, 0x0a00_0158, 0x0a00_014b, 0x0a00_013a,
    0x0a00_0130, 0x0a00_0122, 0x0a00_0115, 0x0b00_0212, 0x0b00_017f, 0x0b00_0175, 0x0b00_016e, 0x0800_000a,
    0x0b00_028c, 0x0a00_015a, 0x0900_00ab, 0x0900_00a8, 0x0900_00a4, 0x0a00_013e, 0x0a00_0135, 0x0a00_012b,
    0x0a00_011f, 0x0a00_0114, 0x0a00_0107, 0x0b00_0201, 0x0b00_0177, 0x0b00_0170, 0x0b00_016a, 0x0800_0006,
    0x0b00_0288, 0x0a00_0142, 0x0a00_013c, 0x0a00_0138, 0x0a00_0133, 0x0a00_012e, 0x0a00_0124, 0x0a00_011c,
    0x0a00_010d, 0x0a00_0105, 0x0b00_0200, 0x0b00_0178, 0x0b00_0172, 0x0b00_016c, 0x0b00_0167, 0x0800_0004,
    0x0b00_026c, 0x0a00_012c, 0x0a00_0128, 0x0a00_0126, 0x0a00_0120, 0x0a00_011a, 0x0a00_0111, 0x0a00_010a,
    0x0b00_0203, 0x0b00_017c, 0x0b00_0176, 0x0b00_0171, 0x0b00_016d, 0x0b00_0169, 0x0b00_0165, 0x0800_0002,
    0x0c00_0409, 0x0a00_0118, 0x0a00_0116, 0x0a00_0112, 0x0a00_010b, 0x0a00_0108, 0x0a00_0103, 0x0b00_017e,
    0x0b00_017a, 0x0b00_0174, 0x0b00_016f, 0x0b00_016b, 0x0b00_0168, 0x0b00_0166, 0x0b00_0164, 0x0800_0000,
    0x0800_002b, 0x0700_0014, 0x0700_0013, 0x0700_0011, 0x0700_000f, 0x0700_000d, 0x0700_000b, 0x0700_0009,
    0x0700_0007, 0x0700_0006, 0x0700_0004, 0x0800_0007, 0x0800_0005, 0x0800_0003, 0x0800_0001, 0x0400_0003,
];
/// Count1 table A (ISO/IEC 11172-3 Table B.7): `length << 24 | code` per 4-bit value `vwxy`.
#[rustfmt::skip]
const HUFF_32: [u32; 16] = [
    0x0100_0001, 0x0400_0005, 0x0400_0004, 0x0500_0005, 0x0400_0006, 0x0600_0005, 0x0500_0004, 0x0600_0004,
    0x0400_0007, 0x0500_0003, 0x0500_0006, 0x0600_0000, 0x0500_0007, 0x0600_0002, 0x0600_0003, 0x0600_0001,
];

/// Synthesis window `D[i]` (ISO/IEC 11172-3 Table B.3) in units of 2^-16.
#[rustfmt::skip]
const SYNTH_WINDOW: [i32; SYNTHESIS_WINDOW_LENGTH] = [
    0, -1, -1, -1, -1, -1, -1, -2, -2, -2, -2, -3,
    -3, -4, -4, -5, -5, -6, -7, -7, -8, -9, -10, -11,
    -13, -14, -16, -17, -19, -21, -24, -26, -29, -31, -35, -38,
    -41, -45, -49, -53, -58, -63, -68, -73, -79, -85, -91, -97,
    -104, -111, -117, -125, -132, -139, -147, -154, -161, -169, -176, -183,
    -190, -196, -202, -208, 213, 218, 222, 225, 227, 228, 228, 227,
    224, 221, 215, 208, 200, 189, 177, 163, 146, 127, 106, 83,
    57, 29, -2, -36, -72, -111, -153, -197, -244, -294, -347, -401,
    -459, -519, -581, -645, -711, -779, -848, -919, -991, -1064, -1137, -1210,
    -1283, -1356, -1428, -1498, -1567, -1634, -1698, -1759, -1817, -1870, -1919, -1962,
    -2001, -2032, -2057, -2075, -2085, -2087, -2080, -2063, 2037, 2000, 1952, 1893,
    1822, 1739, 1644, 1535, 1414, 1280, 1131, 970, 794, 605, 402, 185,
    -45, -288, -545, -814, -1095, -1388, -1692, -2006, -2330, -2663, -3004, -3351,
    -3705, -4063, -4425, -4788, -5153, -5517, -5879, -6237, -6589, -6935, -7271, -7597,
    -7910, -8209, -8491, -8755, -8998, -9219, -9416, -9585, -9727, -9838, -9916, -9959,
    -9966, -9935, -9863, -9750, -9592, -9389, -9139, -8840, -8492, -8092, -7640, -7134,
    6574, 5959, 5288, 4561, 3776, 2935, 2037, 1082, 70, -998, -2122, -3300,
    -4533, -5818, -7154, -8540, -9975, -11455, -12980, -14548, -16155, -17799, -19478, -21189,
    -22929, -24694, -26482, -28289, -30112, -31947, -33791, -35640, -37489, -39336, -41176, -43006,
    -44821, -46617, -48390, -50137, -51853, -53534, -55178, -56778, -58333, -59838, -61289, -62684,
    -64019, -65290, -66494, -67629, -68692, -69679, -70590, -71420, -72169, -72835, -73415, -73908,
    -74313, -74630, -74856, -74992, 75038, 74992, 74856, 74630, 74313, 73908, 73415, 72835,
    72169, 71420, 70590, 69679, 68692, 67629, 66494, 65290, 64019, 62684, 61289, 59838,
    58333, 56778, 55178, 53534, 51853, 50137, 48390, 46617, 44821, 43006, 41176, 39336,
    37489, 35640, 33791, 31947, 30112, 28289, 26482, 24694, 22929, 21189, 19478, 17799,
    16155, 14548, 12980, 11455, 9975, 8540, 7154, 5818, 4533, 3300, 2122, 998,
    -70, -1082, -2037, -2935, -3776, -4561, -5288, -5959, 6574, 7134, 7640, 8092,
    8492, 8840, 9139, 9389, 9592, 9750, 9863, 9935, 9966, 9959, 9916, 9838,
    9727, 9585, 9416, 9219, 8998, 8755, 8491, 8209, 7910, 7597, 7271, 6935,
    6589, 6237, 5879, 5517, 5153, 4788, 4425, 4063, 3705, 3351, 3004, 2663,
    2330, 2006, 1692, 1388, 1095, 814, 545, 288, 45, -185, -402, -605,
    -794, -970, -1131, -1280, -1414, -1535, -1644, -1739, -1822, -1893, -1952, -2000,
    2037, 2063, 2080, 2087, 2085, 2075, 2057, 2032, 2001, 1962, 1919, 1870,
    1817, 1759, 1698, 1634, 1567, 1498, 1428, 1356, 1283, 1210, 1137, 1064,
    991, 919, 848, 779, 711, 645, 581, 519, 459, 401, 347, 294,
    244, 197, 153, 111, 72, 36, 2, -29, -57, -83, -106, -127,
    -146, -163, -177, -189, -200, -208, -215, -221, -224, -227, -228, -228,
    -227, -225, -222, -218, 213, 208, 202, 196, 190, 183, 176, 169,
    161, 154, 147, 139, 132, 125, 117, 111, 104, 97, 91, 85,
    79, 73, 68, 63, 58, 53, 49, 45, 41, 38, 35, 31,
    29, 26, 24, 21, 19, 17, 16, 14, 13, 11, 10, 9,
    8, 7, 7, 6, 5, 5, 4, 4, 3, 3, 2, 2,
    2, 2, 1, 1, 1, 1, 1, 1,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn pseudo_random(seed: &mut u64) -> u8 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (*seed >> 33) as u8
    }

    /// A random but syntactically valid stream of frames: headers intact, payload garbage.
    fn garbage_frames(header: [u8; 4], count: usize, seed: &mut u64) -> Vec<u8> {
        let h = Header::parse(&header).expect("valid header");
        let mut d = Vec::new();
        for _ in 0..count {
            d.extend_from_slice(&header);
            for _ in 4..h.frame_length {
                d.push(pseudo_random(seed));
            }
        }
        d
    }

    #[test]
    fn garbage_and_truncation_do_not_panic() {
        let mut seed = 1u64;
        let headers = [
            [0xff, 0xfb, 0x90, 0x64], // MPEG-1 L3 128k 44.1 joint stereo
            [0xff, 0xfb, 0x90, 0xc4], // mono
            [0xff, 0xf3, 0x80, 0x44], // MPEG-2 L3
            [0xff, 0xe3, 0x80, 0x64], // MPEG-2.5 L3
            [0xff, 0xfd, 0xa4, 0x04], // MPEG-1 L2
            [0xff, 0xfd, 0xa4, 0x64], // MPEG-1 L2 joint
            [0xff, 0xf5, 0x84, 0x44], // MPEG-2 L2
            [0xff, 0xff, 0xa4, 0x64], // MPEG-1 L1 joint
            [0xff, 0xf7, 0x84, 0x04], // MPEG-2 L1
        ];
        let mut out = vec![0f32; 4096];
        for header in headers {
            for _ in 0..8 {
                let d = garbage_frames(header, 40, &mut seed);
                for cut in [d.len(), d.len() / 2 + 3, 700, 5, 0] {
                    let part = d[..cut.min(d.len())].to_vec();
                    let _ = probe(&part);
                    if let Ok(mut s) = open(part) {
                        while s.read(&mut out) > 0 {}
                        s.seek(17).unwrap();
                        let _ = s.read(&mut out);
                    }
                }
            }
        }
        for length in [0usize, 1, 3, 4, 10, 100, 5000] {
            let d: Vec<u8> = (0..length).map(|_| pseudo_random(&mut seed)).collect();
            let _ = probe(&d);
            if let Ok(mut s) = open(d) {
                while s.read(&mut out) > 0 {}
            }
        }
        let mut id3 = b"ID3\x04\x00\x00\x7f\x7f\x7f\x7f".to_vec();
        id3.extend_from_slice(&[0xff, 0xfb, 0x90]);
        assert!(probe(&id3));
        assert!(open(id3).is_err());
    }

    #[test]
    fn tables_are_consistent() {
        let t = tables();
        assert!((t.gain(0) - 1.0).abs() < 1e-6);
        assert!((t.power43(8) - 16.0).abs() < 1e-3);
        assert!((t.power43(-1) + 1.0).abs() < 1e-6);
    }
}
