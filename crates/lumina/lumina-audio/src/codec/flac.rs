//! Native FLAC decoder (`fLaC` streams, optionally behind an ID3v2 tag).
//!
//! Frames are independent, so open-time indexing of every frame header gives exact seeks:
//! decode the frame holding the target and skip into it.

#![expect(
    clippy::cast_precision_loss,
    reason = "samples are at most 32 bits; f32 sample output is the decoder contract"
)]
#![expect(
    clippy::many_single_char_names,
    reason = "names follow the FLAC specification"
)]
#![expect(clippy::similar_names, reason = "names follow the FLAC specification")]

use super::{BitReader, CodecError, PcmSource};

/// Header of an ID3v2 tag.
mod id3v2_header {
    pub const FLAGS: usize = 5;
    /// Length of the tag without header and footer, as the last field.
    pub const LENGTH: usize = 6;
    pub const SIZE: usize = 10;
    pub const LENGTH_BITS_PER_BYTE: usize = 7;
    pub const LENGTH_BYTE_MASK: u8 = 0x7f;
    pub const FOOTER_FLAG: u8 = 0x10;
    pub const FOOTER_SIZE: usize = 10;
}

/// Bytes of the marker `fLaC`.
const MARKER_SIZE: usize = 4;

/// Header of a metadata block (RFC 9639, section 8.1).
mod metadata_header {
    pub const TYPE_MASK: u8 = 0x7f;
    pub const LAST_BLOCK_FLAG: u8 = 0x80;
    pub const SIZE: usize = 4;
}

/// The `STREAMINFO` block (RFC 9639, section 8.2): its field widths in bits, in order.
mod stream_info {
    pub const BLOCK_TYPE: u8 = 0;
    /// Bytes of the whole block.
    pub const SIZE: usize = 34;
    pub const MINIMUM_BLOCK_SIZE_BITS: usize = 16;
    pub const MAXIMUM_BLOCK_SIZE_BITS: u32 = 16;
    /// Smallest and largest frame size, 24 bits each.
    pub const FRAME_SIZES_BITS: usize = 48;
    pub const SAMPLE_RATE_BITS: u32 = 20;
    pub const CHANNELS_BITS: u32 = 3;
    pub const SAMPLE_SIZE_BITS: u32 = 5;
    pub const TOTAL_SAMPLES_HIGH_BITS: u32 = 4;
    pub const TOTAL_SAMPLES_LOW_BITS: u32 = 32;
}
/// Block sizes in samples and sample size in bits that `STREAMINFO` may state.
const SMALLEST_BLOCK: usize = 16;
const LARGEST_BLOCK: usize = 65535;
const SMALLEST_SAMPLE_SIZE: u32 = 4;

/// The 15 set and clear bits every frame starts with (RFC 9639, section 9.1).
mod frame_sync {
    pub const CODE_BITS: u32 = 15;
    pub const CODE: u32 = 0x7ffc;
    /// The same code as whole bytes. The last bit of the second byte tells the blocking strategy.
    pub const FIRST_BYTE: u8 = 0xff;
    pub const SECOND_BYTE: u8 = 0xf8;
    pub const SECOND_BYTE_MASK: u8 = 0xfe;
}

/// Field widths and unusable codes of a frame header (RFC 9639, section 9.1).
mod frame_header {
    /// Bytes: sync code and field codes, one byte of coded number and the CRC-8.
    pub const MINIMUM_SIZE: usize = 6;
    pub const BLOCK_SIZE_BITS: u32 = 4;
    pub const SAMPLE_RATE_BITS: u32 = 4;
    pub const CHANNEL_ASSIGNMENT_BITS: u32 = 4;
    pub const SAMPLE_SIZE_BITS: u32 = 3;
    pub const RESERVED_BLOCK_SIZE: u32 = 0;
    pub const FORBIDDEN_SAMPLE_RATE: u32 = 15;
    pub const RESERVED_SAMPLE_SIZE: u32 = 3;
}

/// The frame or sample number in a frame header, coded like UTF-8 (RFC 9639, section 9.1.5).
mod coded_number {
    pub const MAXIMUM_LEADING_ONES: u32 = 7;
    /// Value bits of the first byte, before they are shifted by the leading ones.
    pub const LEAD_VALUE_MASK: u32 = 0x7f;
    pub const CONTINUATION_MASK: u32 = 0xc0;
    pub const CONTINUATION_MARK: u32 = 0x80;
    pub const CONTINUATION_VALUE_BITS: u32 = 6;
    pub const CONTINUATION_VALUE_MASK: u32 = 0x3f;
}

/// Stereo channel assignments. Smaller codes are the independent channel count minus one.
mod channel_assignment {
    pub const LEFT_SIDE: u8 = 8;
    pub const SIDE_RIGHT: u8 = 9;
    pub const MIDDLE_SIDE: u8 = 10;
}

/// Subframe types (RFC 9639, section 9.2).
mod subframe {
    pub const TYPE_BITS: u32 = 6;
    pub const CONSTANT: u32 = 0;
    pub const VERBATIM: u32 = 1;
    /// Fixed predictors of order 0 to 4.
    pub const FIXED_ORDER_0: u32 = 8;
    pub const FIXED_ORDER_4: u32 = 12;
    /// Linear predictors of order 1 to 32.
    pub const LINEAR_ORDER_1: u32 = 32;
    pub const LINEAR_ORDER_32: u32 = 63;
    /// Type of a linear predictor minus its order.
    pub const LINEAR_ORDER_OFFSET: u32 = 31;
}

/// Coefficients of a linear predictor subframe.
mod linear_prediction {
    pub const PRECISION_BITS: u32 = 4;
    pub const FORBIDDEN_PRECISION: u32 = 16;
    pub const SHIFT_BITS: u32 = 5;
    pub const MAXIMUM_ORDER: usize = 32;
}

/// Rice coded residuals.
mod residual {
    pub const CODING_METHOD_BITS: u32 = 2;
    /// Coding methods, by the width of the Rice parameters.
    pub const NARROW_PARAMETERS: u32 = 0;
    pub const WIDE_PARAMETERS: u32 = 1;
    pub const NARROW_PARAMETER_BITS: u32 = 4;
    pub const WIDE_PARAMETER_BITS: u32 = 5;
    /// Parameters that mark a partition stored without Rice codes.
    pub const NARROW_ESCAPE: u32 = 15;
    pub const WIDE_ESCAPE: u32 = 31;
    pub const PARTITION_ORDER_BITS: u32 = 4;
    pub const ESCAPED_SAMPLE_SIZE_BITS: u32 = 5;
}

/// CRC-16 at the end of every frame.
const FRAME_CHECKSUM_SIZE: usize = 2;
/// CRC-8 of the frame header: `x^8 + x^2 + x + 1`.
const HEADER_CHECKSUM_POLYNOMIAL: u8 = 0x07;
const CHECKSUM_TOP_BIT: u8 = 0x80;

/// True when `data` looks like a FLAC file.
#[must_use]
pub fn probe(data: &[u8]) -> bool {
    data.get(skip_id3v2(data)..)
        .is_some_and(|d| d.starts_with(b"fLaC"))
}

/// Length of a leading ID3v2 tag (0 when absent).
pub(crate) fn skip_id3v2(data: &[u8]) -> usize {
    if data.len() < id3v2_header::SIZE || &data[..3] != b"ID3" {
        return 0;
    }
    let size = data[id3v2_header::LENGTH..id3v2_header::SIZE]
        .iter()
        .fold(0usize, |a, &b| (a << id3v2_header::LENGTH_BITS_PER_BYTE) | usize::from(b & id3v2_header::LENGTH_BYTE_MASK));
    let footer = if data[id3v2_header::FLAGS] & id3v2_header::FOOTER_FLAG != 0 { id3v2_header::FOOTER_SIZE } else { 0 };
    id3v2_header::SIZE + size + footer
}

/// The metadata blocks of a FLAC file: `(type, body)` pairs, in order.
#[must_use]
pub fn metadata_blocks(data: &[u8]) -> Vec<(u8, &[u8])> {
    let mut out = Vec::new();
    let mut position = skip_id3v2(data) + MARKER_SIZE;
    while let Some(h) = data.get(position..position + metadata_header::SIZE) {
        let length = (usize::from(h[1]) << 16) | (usize::from(h[2]) << 8) | usize::from(h[3]);
        let Some(body) = data.get(position + metadata_header::SIZE..position + metadata_header::SIZE + length) else {
            break;
        };
        out.push((h[0] & metadata_header::TYPE_MASK, body));
        position += metadata_header::SIZE + length;
        if h[0] & metadata_header::LAST_BLOCK_FLAG != 0 {
            break;
        }
    }
    out
}

#[derive(Debug, Clone, Copy)]
struct Header {
    block: usize,
    channels: usize,
    /// 0-7 independent channel count minus one, 8 left/side, 9 side/right, 10 mid/side.
    assignment: u8,
    bps: u32,
    /// Coded frame or sample number.
    number: u64,
    variable: bool,
    /// Header length in bytes, including its CRC-8.
    len: usize,
}

#[derive(Debug, Clone, Copy)]
struct Info {
    max_block: usize,
    rate: u32,
    channels: usize,
    bps: u32,
    total: u64,
}

/// A FLAC stream decoded frame by frame.
pub struct Flac {
    data: Vec<u8>,
    info: Info,
    /// Byte offset and first sample of every frame.
    index: Vec<(usize, u64)>,
    next: usize,
    /// Decoded frame, interleaved.
    buffer: Vec<f32>,
    cursor: usize,
    len: usize,
    /// Per-channel integer scratch (`max_block` samples each, plus one for side).
    work: Vec<i64>,
    position: u64,
}

impl std::fmt::Debug for Flac {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Flac")
            .field("info", &self.info)
            .field("frames", &self.index.len())
            .finish_non_exhaustive()
    }
}

/// Opens a FLAC file held in memory.
///
/// # Errors
/// Fails without a valid `STREAMINFO` block and at least one frame.
pub fn open(data: Vec<u8>) -> Result<Box<dyn PcmSource>, CodecError> {
    Ok(Box::new(Flac::new(data)?))
}

impl Flac {
    /// Parses the stream and indexes its frames.
    ///
    /// # Errors
    /// Fails without a valid `STREAMINFO` block and at least one frame.
    pub fn new(data: Vec<u8>) -> Result<Self, CodecError> {
        if !probe(&data) {
            return Err(CodecError::Invalid("missing fLaC marker"));
        }
        let blocks = metadata_blocks(&data);
        let si = blocks
            .iter()
            .find(|b| b.0 == stream_info::BLOCK_TYPE)
            .map(|b| b.1)
            .ok_or(CodecError::Invalid("missing STREAMINFO"))?;
        if si.len() < stream_info::SIZE {
            return Err(CodecError::Invalid("short STREAMINFO"));
        }
        let mut bit_reader = BitReader::new(si);
        bit_reader.skip(stream_info::MINIMUM_BLOCK_SIZE_BITS);
        let max_block = bit_reader.read(stream_info::MAXIMUM_BLOCK_SIZE_BITS) as usize;
        bit_reader.skip(stream_info::FRAME_SIZES_BITS);
        let rate = bit_reader.read(stream_info::SAMPLE_RATE_BITS);
        let channels = bit_reader.read(stream_info::CHANNELS_BITS) as usize + 1;
        let bps = bit_reader.read(stream_info::SAMPLE_SIZE_BITS) + 1;
        let total = (u64::from(bit_reader.read(stream_info::TOTAL_SAMPLES_HIGH_BITS)) << 32) | u64::from(bit_reader.read(stream_info::TOTAL_SAMPLES_LOW_BITS));
        if rate == 0 || !(SMALLEST_BLOCK..=LARGEST_BLOCK).contains(&max_block) || bps < SMALLEST_SAMPLE_SIZE {
            return Err(CodecError::Invalid("bad STREAMINFO"));
        }
        let info = Info {
            max_block,
            rate,
            channels,
            bps,
            total,
        };
        let audio = blocks.last().map_or(0, |b| {
            b.1.as_ptr() as usize + b.1.len() - data.as_ptr() as usize
        });
        let index = scan(&data, audio, &info);
        if index.is_empty() {
            return Err(CodecError::Invalid("no audio frames"));
        }
        Ok(Self {
            buffer: vec![0.0; max_block * channels],
            work: vec![0; (max_block + 1) * (channels + 1)],
            data,
            info,
            index,
            next: 0,
            cursor: 0,
            len: 0,
            position: 0,
        })
    }

    fn end(&self) -> u64 {
        if self.info.total > 0 {
            self.info.total
        } else {
            u64::MAX
        }
    }

    /// Decodes frame `next` into `buf`. Returns false past the last frame.
    fn decode_next(&mut self) -> bool {
        let Some(&(offset, first)) = self.index.get(self.next) else {
            return false;
        };
        let stop = self
            .index
            .get(self.next + 1)
            .map_or(self.data.len(), |f| f.0);
        self.next += 1;
        let ch = self.info.channels;
        let frame = &self.data[offset..stop];
        let block = if let Some(h) = parse_header(frame, &self.info) {
            {
                let ok = h.channels == ch
                    && decode_frame(frame, &h, &mut self.work, self.info.max_block + 1);
                if ok {
                    let stride = self.info.max_block + 1;
                    let scale = 1.0 / (1u64 << (h.bps - 1)) as f32;
                    for c in 0..ch {
                        let source = &self.work[c * stride..c * stride + h.block];
                        for (i, &s) in source.iter().enumerate() {
                            self.buffer[i * ch + c] = s as f32 * scale;
                        }
                    }
                } else {
                    self.buffer[..h.block * ch].fill(0.0);
                }
                h.block
            }
        } else {
            {
                let next = self.index.get(self.next).map_or(first, |f| f.1);
                let n = (next.saturating_sub(first) as usize).min(self.info.max_block);
                self.buffer[..n * ch].fill(0.0);
                n
            }
        };
        let block = (block as u64).min(self.end().saturating_sub(first)) as usize;
        self.len = block * ch;
        self.cursor = 0;
        true
    }
}

impl PcmSource for Flac {
    fn channels(&self) -> usize {
        self.info.channels
    }

    fn sample_rate(&self) -> u32 {
        self.info.rate
    }

    fn frames(&self) -> Option<u64> {
        (self.info.total > 0).then_some(self.info.total)
    }

    fn seek(&mut self, frame: u64) -> Result<(), CodecError> {
        let i = self
            .index
            .partition_point(|f| f.1 <= frame)
            .saturating_sub(1);
        self.next = i;
        self.len = 0;
        self.cursor = 0;
        self.position = frame;
        if self.decode_next() {
            let skip = (frame.saturating_sub(self.index[i].1) as usize) * self.info.channels;
            self.cursor = skip.min(self.len);
        }
        Ok(())
    }

    fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.info.channels;
        let want = out.len() / ch * ch;
        let mut n = 0;
        while n < want {
            if self.cursor == self.len && !self.decode_next() {
                break;
            }
            let take = (self.len - self.cursor).min(want - n);
            out[n..n + take].copy_from_slice(&self.buffer[self.cursor..self.cursor + take]);
            self.cursor += take;
            n += take;
        }
        self.position += (n / ch) as u64;
        n
    }
}

/// Finds every frame from `start`: a valid header whose number follows the previous frame.
fn scan(data: &[u8], start: usize, info: &Info) -> Vec<(usize, u64)> {
    let mut index = Vec::new();
    let mut position = start;
    let mut expect: Option<(u64, u64)> = None; // (coded number, first sample)
    while position + 2 <= data.len() {
        let Some(offset) = data[position..]
            .windows(2)
            .position(|w| w[0] == frame_sync::FIRST_BYTE && w[1] & frame_sync::SECOND_BYTE_MASK == frame_sync::SECOND_BYTE)
        else {
            break;
        };
        let at = position + offset;
        if let Some(h) = parse_header(&data[at..], info)
            && h.channels == info.channels
            && expect.is_none_or(|(number, _)| number == h.number)
        {
            let first = expect.map_or(
                if h.variable {
                    h.number
                } else {
                    h.number * h.block as u64
                },
                |e| e.1,
            );
            index.push((at, first));
            let next_numerator = if h.variable {
                h.number + h.block as u64
            } else {
                h.number + 1
            };
            expect = Some((next_numerator, first + h.block as u64));
            // A frame holds at least its header, one subframe header and the CRC-16.
            position = at + h.len + FRAME_CHECKSUM_SIZE;
        } else {
            position = at + 1;
        }
    }
    index
}

fn crc8(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |mut c, &b| {
        c ^= b;
        for _ in 0..8 {
            c = if c & CHECKSUM_TOP_BIT != 0 {
                (c << 1) ^ HEADER_CHECKSUM_POLYNOMIAL
            } else {
                c << 1
            };
        }
        c
    })
}

fn parse_header(frame: &[u8], info: &Info) -> Option<Header> {
    let mut bit_reader = BitReader::new(frame);
    if frame.len() < frame_header::MINIMUM_SIZE || bit_reader.read(frame_sync::CODE_BITS) != frame_sync::CODE {
        return None;
    }
    let variable = bit_reader.bit();
    let bs_code = bit_reader.read(frame_header::BLOCK_SIZE_BITS);
    let sr_code = bit_reader.read(frame_header::SAMPLE_RATE_BITS);
    let assignment = bit_reader.read(frame_header::CHANNEL_ASSIGNMENT_BITS) as u8;
    let ss_code = bit_reader.read(frame_header::SAMPLE_SIZE_BITS);
    if bit_reader.bit() || assignment > channel_assignment::MIDDLE_SIDE || ss_code == frame_header::RESERVED_SAMPLE_SIZE || bs_code == frame_header::RESERVED_BLOCK_SIZE || sr_code == frame_header::FORBIDDEN_SAMPLE_RATE {
        return None;
    }
    // UTF-8 style coded number.
    let lead = bit_reader.read(8);
    let extra = (lead as u8).leading_ones();
    if extra == 1 || extra > coded_number::MAXIMUM_LEADING_ONES {
        return None;
    }
    let mut number = u64::from(if extra == 0 {
        lead
    } else {
        lead & (coded_number::LEAD_VALUE_MASK >> extra)
    });
    for _ in 1..extra {
        let b = bit_reader.read(8);
        if b & coded_number::CONTINUATION_MASK != coded_number::CONTINUATION_MARK {
            return None;
        }
        number = (number << coded_number::CONTINUATION_VALUE_BITS) | u64::from(b & coded_number::CONTINUATION_VALUE_MASK);
    }
    // Block size codes (RFC 9639, section 9.1.1).
    let block = match bs_code {
        1 => 192,
        2..=5 => 576 << (bs_code - 2),
        6 => bit_reader.read(8) as usize + 1,
        7 => bit_reader.read(16) as usize + 1,
        _ => 256 << (bs_code - 8),
    };
    // Sample rate codes (RFC 9639, section 9.1.2).
    let rate = match sr_code {
        0 => info.rate,
        1 => 88200,
        2 => 176_400,
        3 => 192_000,
        4 => 8000,
        5 => 16000,
        6 => 22050,
        7 => 24000,
        8 => 32000,
        9 => 44100,
        10 => 48000,
        11 => 96000,
        12 => bit_reader.read(8) * 1000,
        13 => bit_reader.read(16),
        _ => bit_reader.read(16) * 10,
    };
    // Sample size codes (RFC 9639, section 9.1.4).
    let bps = match ss_code {
        0 => info.bps,
        1 => 8,
        2 => 12,
        4 => 16,
        5 => 20,
        6 => 24,
        _ => 32,
    };
    let length = bit_reader.position() / 8;
    if frame.len() < length + 1
        || crc8(&frame[..length]) != frame[length]
        || block > info.max_block
        || rate != info.rate
    {
        return None;
    }
    let channels = if assignment < channel_assignment::LEFT_SIDE {
        usize::from(assignment) + 1
    } else {
        2
    };
    Some(Header {
        block,
        channels,
        assignment,
        bps,
        number,
        variable,
        len: length + 1,
    })
}

/// Decodes all subframes of `frame` into `work` (channel `c` at `c * stride`).
fn decode_frame(frame: &[u8], h: &Header, work: &mut [i64], stride: usize) -> bool {
    let mut bit_reader = BitReader::new(frame);
    bit_reader.set_position(h.len * 8);
    for c in 0..h.channels {
        let side = matches!((h.assignment, c), (channel_assignment::LEFT_SIDE | channel_assignment::MIDDLE_SIDE, 1) | (channel_assignment::SIDE_RIGHT, 0));
        let out = &mut work[c * stride..c * stride + h.block];
        if !decode_subframe(&mut bit_reader, out, h.bps + u32::from(side)) {
            return false;
        }
    }
    if bit_reader.position() > frame.len() * 8 {
        return false;
    }
    let (a, b) = work.split_at_mut(stride);
    let (l, r) = (&mut a[..h.block], &mut b[..h.block]);
    match h.assignment {
        channel_assignment::LEFT_SIDE => l.iter().zip(r.iter_mut()).for_each(|(l, r)| *r = *l - *r),
        channel_assignment::SIDE_RIGHT => l.iter_mut().zip(r.iter()).for_each(|(l, r)| *l += *r),
        channel_assignment::MIDDLE_SIDE => l.iter_mut().zip(r.iter_mut()).for_each(|(m, s)| {
            let mid = (*m << 1) | (*s & 1);
            *m = (mid + *s) >> 1;
            *s = (mid - *s) >> 1;
        }),
        _ => {}
    }
    true
}

fn decode_subframe(bit_reader: &mut BitReader<'_>, out: &mut [i64], bps: u32) -> bool {
    if bit_reader.bit() {
        return false;
    }
    let kind = bit_reader.read(subframe::TYPE_BITS);
    let mut wasted = 0;
    if bit_reader.bit() {
        wasted = 1;
        while !bit_reader.bit() {
            wasted += 1;
            if wasted >= bps {
                return false;
            }
        }
    }
    let bps = bps - wasted;
    let ok = match kind {
        subframe::CONSTANT => {
            let v = read_signed(bit_reader, bps);
            out.fill(v);
            true
        }
        subframe::VERBATIM => {
            for s in out.iter_mut() {
                *s = read_signed(bit_reader, bps);
            }
            true
        }
        subframe::FIXED_ORDER_0..=subframe::FIXED_ORDER_4 => {
            let order = (kind - subframe::FIXED_ORDER_0) as usize;
            decode_fixed(bit_reader, out, bps, order)
        }
        subframe::LINEAR_ORDER_1..=subframe::LINEAR_ORDER_32 => {
            let order = (kind - subframe::LINEAR_ORDER_OFFSET) as usize;
            decode_lpc(bit_reader, out, bps, order)
        }
        _ => false,
    };
    if ok && wasted > 0 {
        for s in out.iter_mut() {
            *s <<= wasted;
        }
    }
    ok
}

fn read_signed(bit_reader: &mut BitReader<'_>, bits: u32) -> i64 {
    if bits <= 32 {
        i64::from(bit_reader.read_signed(bits))
    } else {
        let high = i64::from(bit_reader.read_signed(bits - 32));
        (high << 32) | i64::from(bit_reader.read(32))
    }
}

fn decode_fixed(bit_reader: &mut BitReader<'_>, out: &mut [i64], bps: u32, order: usize) -> bool {
    if order > out.len() {
        return false;
    }
    for s in &mut out[..order] {
        *s = read_signed(bit_reader, bps);
    }
    if !decode_residual(bit_reader, out, order) {
        return false;
    }
    for i in order..out.len() {
        let p = match order {
            0 => 0,
            1 => out[i - 1],
            2 => 2 * out[i - 1] - out[i - 2],
            3 => 3 * out[i - 1] - 3 * out[i - 2] + out[i - 3],
            _ => 4 * out[i - 1] - 6 * out[i - 2] + 4 * out[i - 3] - out[i - 4],
        };
        out[i] += p;
    }
    true
}

fn decode_lpc(bit_reader: &mut BitReader<'_>, out: &mut [i64], bps: u32, order: usize) -> bool {
    if order > out.len() {
        return false;
    }
    for s in &mut out[..order] {
        *s = read_signed(bit_reader, bps);
    }
    let precision = bit_reader.read(linear_prediction::PRECISION_BITS) + 1;
    if precision == linear_prediction::FORBIDDEN_PRECISION {
        return false;
    }
    let shift = bit_reader.read_signed(linear_prediction::SHIFT_BITS);
    if shift < 0 {
        return false;
    }
    let mut coefficients = [0i64; linear_prediction::MAXIMUM_ORDER];
    for c in &mut coefficients[..order] {
        *c = i64::from(bit_reader.read_signed(precision));
    }
    if !decode_residual(bit_reader, out, order) {
        return false;
    }
    let coefficients = &coefficients[..order];
    for i in order..out.len() {
        let history = &out[i - order..i];
        // Valid streams fit in i64; wrapping keeps corrupt ones from panicking.
        let sum = coefficients
            .iter()
            .zip(history.iter().rev())
            .fold(0i64, |accumulated, (c, s)| accumulated.wrapping_add(c.wrapping_mul(*s)));
        out[i] = out[i].wrapping_add(sum >> shift);
    }
    true
}

fn decode_residual(bit_reader: &mut BitReader<'_>, out: &mut [i64], order: usize) -> bool {
    let wide = match bit_reader.read(residual::CODING_METHOD_BITS) {
        residual::NARROW_PARAMETERS => false,
        residual::WIDE_PARAMETERS => true,
        _ => return false,
    };
    let (parameter_bits, escape) = if wide { (residual::WIDE_PARAMETER_BITS, residual::WIDE_ESCAPE) } else { (residual::NARROW_PARAMETER_BITS, residual::NARROW_ESCAPE) };
    let parts = 1usize << bit_reader.read(residual::PARTITION_ORDER_BITS);
    let n = out.len();
    if !n.is_multiple_of(parts) || n / parts < order {
        return false;
    }
    let per = n / parts;
    let mut i = order;
    for p in 0..parts {
        let end = (p + 1) * per;
        let k = bit_reader.read(parameter_bits);
        if k == escape {
            let bits = bit_reader.read(residual::ESCAPED_SAMPLE_SIZE_BITS);
            for s in &mut out[i..end] {
                *s = if bits == 0 {
                    0
                } else {
                    i64::from(bit_reader.read_signed(bits))
                };
            }
        } else {
            for s in &mut out[i..end] {
                let mut q = 0u32;
                loop {
                    let w = bit_reader.peek(32);
                    if w != 0 {
                        let z = w.leading_zeros();
                        q += z;
                        bit_reader.skip(z as usize + 1);
                        break;
                    }
                    if bit_reader.remaining() == 0 {
                        return false;
                    }
                    q += 32;
                    bit_reader.skip(32);
                }
                let v = (u64::from(q) << k) | u64::from(bit_reader.read(k));
                *s = ((v >> 1) as i64) ^ -((v & 1) as i64);
            }
        }
        i = end;
    }
    true
}
