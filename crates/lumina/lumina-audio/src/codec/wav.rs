//! Native RIFF/RF64 WAVE decoder: integer and float PCM, A-law, mu-law, IMA and Microsoft ADPCM.

#![expect(
    clippy::cast_precision_loss,
    reason = "samples are at most 32 bits; f32 sample output is the decoder contract"
)]

use super::{CodecError, PcmSource};

/// Header of the whole file.
mod riff_header {
    /// The four bytes `WAVE`, the last field.
    pub const FORM_TYPE: usize = 8;
    pub const SIZE: usize = 12;
}

/// Header of a chunk: a four-byte identifier, then the length of the body.
mod chunk_header {
    pub const LENGTH: usize = 4;
    pub const SIZE: usize = 8;
}
/// 64-bit size of the `data` chunk in the `ds64` chunk of an RF64 file, from the start of the chunk header.
const DS64_DATA_SIZE_START: usize = 16;
const DS64_DATA_SIZE_END: usize = 24;

/// Fields of the `fmt ` chunk.
mod format_chunk {
    pub const FORMAT_TAG: usize = 0;
    pub const CHANNELS: usize = 2;
    pub const SAMPLE_RATE: usize = 4;
    pub const BLOCK_ALIGN: usize = 12;
    pub const BITS_PER_SAMPLE: usize = 14;
    pub const MINIMUM_SIZE: usize = 16;
    /// The format tag at the start of the sub-format identifier of an extensible format.
    pub const SUB_FORMAT: usize = 24;
    pub const SUB_FORMAT_END: usize = 26;
    /// Microsoft ADPCM: number of prediction coefficient pairs, then the pairs.
    pub const COEFFICIENT_COUNT: usize = 20;
    pub const COEFFICIENTS: usize = 22;
    /// Second value of the first pair.
    pub const SECOND_COEFFICIENTS: usize = 24;
}

/// Sample formats a `fmt ` chunk names.
mod format_tag {
    pub const PCM: u16 = 1;
    pub const MICROSOFT_ADPCM: u16 = 2;
    pub const FLOAT: u16 = 3;
    pub const A_LAW: u16 = 6;
    pub const MU_LAW: u16 = 7;
    pub const IMA_ADPCM: u16 = 0x11;
    pub const EXTENSIBLE: u16 = 0xfffe;
}

/// Block layout of IMA ADPCM.
mod ima_adpcm {
    /// Bytes per channel: the first sample, the step index and a reserved byte.
    pub const HEADER_SIZE: usize = 4;
    /// Bytes one channel takes before the next channel's turn, and the samples they hold.
    pub const GROUP_SIZE: usize = 4;
    pub const SAMPLES_PER_GROUP: usize = 8;
    /// Last index of [`super::IMA_STEP`].
    pub const MAXIMUM_STEP_INDEX: i32 = 88;
}

/// Block layout and arithmetic of Microsoft ADPCM.
mod microsoft_adpcm {
    /// Bytes per channel: the coefficient index, the delta and the first two samples.
    pub const HEADER_SIZE: usize = 7;
    /// Bytes per channel ahead of the newer and the older of the first two samples.
    pub const NEWER_SAMPLE: usize = 3;
    pub const OLDER_SAMPLE: usize = 5;
    /// Files with fewer coefficient pairs use [`super::MS_DEFAULT_COEFFICIENTS`].
    pub const MINIMUM_COEFFICIENT_COUNT: usize = 7;
    pub const COEFFICIENT_PAIR_SIZE: usize = 4;
    /// Fraction bits of the coefficients and of [`super::MS_ADAPT`].
    pub const FRACTION_BITS: u32 = 8;
    pub const MINIMUM_DELTA: i32 = 16;
}

/// Bits of an A-law or mu-law byte (ITU-T G.711).
mod companding {
    pub const MANTISSA_MASK: u8 = 0x0f;
    pub const SEGMENT_MASK: u8 = 0x70;
    pub const SIGN_FLAG: u8 = 0x80;
}

mod a_law {
    /// Every other bit is stored inverted.
    pub const INVERTED_BITS: u8 = 0x55;
    /// Centres the value within its quantization step.
    pub const HALF_STEP: i32 = 8;
    /// The leading one of every segment but the first, plus [`HALF_STEP`].
    pub const SEGMENT_BASE: i32 = 0x108;
}
const MU_LAW_BIAS: i32 = 0x84;

/// Unsigned 8-bit samples are silent at this value.
const UNSIGNED_8_BIT_CENTER: f32 = 128.0;
const FULL_SCALE_8_BIT: f32 = 128.0;
const FULL_SCALE_16_BIT: f32 = 32768.0;
const FULL_SCALE_24_BIT: f32 = 8_388_608.0;
const FULL_SCALE_32_BIT: f32 = 2_147_483_648.0;
const MINIMUM_16_BIT: i32 = -32768;
const MAXIMUM_16_BIT: i32 = 32767;

/// True when `data` is a RIFF, RIFX-free RF64 or BW64 WAVE file.
#[must_use]
pub fn probe(data: &[u8]) -> bool {
    data.len() >= riff_header::SIZE && matches!(&data[..4], b"RIFF" | b"RF64" | b"BW64") && &data[riff_header::FORM_TYPE..riff_header::SIZE] == b"WAVE"
}

/// The top-level chunks of a WAVE file as `(id, body)` pairs.
#[must_use]
pub fn chunks(data: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut out = Vec::new();
    let mut ds64_data: Option<u64> = None;
    let mut position = riff_header::SIZE;
    while let Some(h) = data.get(position..position + chunk_header::SIZE) {
        let id: [u8; 4] = [h[0], h[1], h[2], h[3]];
        let mut length = u64::from(u32::from_le_bytes([h[chunk_header::LENGTH], h[chunk_header::LENGTH + 1], h[chunk_header::LENGTH + 2], h[chunk_header::LENGTH + 3]]));
        if &id == b"ds64"
            && let Some(b) = data.get(position + DS64_DATA_SIZE_START..position + DS64_DATA_SIZE_END)
        {
            ds64_data = Some(u64::from_le_bytes(b.try_into().unwrap_or([0; 8])));
        }
        if &id == b"data"
            && length == u64::from(u32::MAX)
            && let Some(d) = ds64_data
        {
            length = d;
        }
        let start = position + chunk_header::SIZE;
        // A truncated final chunk (common for `data`) keeps what is there.
        let end =
            usize::try_from(length).map_or(data.len(), |l| start.saturating_add(l).min(data.len()));
        out.push((id, &data[start..end]));
        position = end + (end - start) % 2;
        if end == data.len() {
            break;
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Int { bytes: usize },
    UInt8,
    Float32,
    Float64,
    ALaw,
    MuLaw,
    Ima,
    MsAdpcm,
}

/// A WAVE file's samples.
pub struct Wav {
    data: Vec<u8>,
    /// Byte range of the `data` chunk.
    start: usize,
    end: usize,
    format: Format,
    channels: usize,
    rate: u32,
    block_align: usize,
    /// Frames per block (1 for PCM).
    block_frames: usize,
    frames: u64,
    position: u64,
    ms_coefficients: Vec<(i32, i32)>,
    /// Decoded ADPCM block, interleaved.
    buffer: Vec<f32>,
    buffer_block: Option<u64>,
}

impl std::fmt::Debug for Wav {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wav")
            .field("format", &self.format)
            .field("channels", &self.channels)
            .field("rate", &self.rate)
            .field("frames", &self.frames)
            .finish_non_exhaustive()
    }
}

/// Opens a WAVE file held in memory.
///
/// # Errors
/// Fails without `fmt ` and `data` chunks or on an unsupported sample format.
pub fn open(data: Vec<u8>) -> Result<Box<dyn PcmSource>, CodecError> {
    Ok(Box::new(Wav::new(data)?))
}

/// Prediction coefficients every Microsoft ADPCM file starts with.
const MS_DEFAULT_COEFFICIENTS: [(i32, i32); 7] = [
    (256, 0),
    (512, -256),
    (0, 0),
    (192, 64),
    (240, 0),
    (460, -208),
    (392, -232),
];
/// Factor on the Microsoft ADPCM delta for each nibble.
const MS_ADAPT: [i32; 16] = [
    230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230,
];
/// Change of the IMA ADPCM step index for each nibble.
const IMA_INDEX: [i32; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];
/// IMA ADPCM quantizer step sizes.
const IMA_STEP: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

impl Wav {
    /// Parses the `fmt ` and `data` chunks.
    ///
    /// # Errors
    /// Fails without `fmt ` and `data` chunks or on an unsupported sample format.
    #[expect(
        clippy::too_many_lines,
        reason = "one flat match over every WAVE sample format"
    )]
    pub fn new(data: Vec<u8>) -> Result<Self, CodecError> {
        if !probe(&data) {
            return Err(CodecError::Invalid("not a WAVE file"));
        }
        let list = chunks(&data);
        let fmt = list
            .iter()
            .find(|c| &c.0 == b"fmt ")
            .map(|c| c.1)
            .ok_or(CodecError::Invalid("missing fmt chunk"))?;
        let body = list
            .iter()
            .find(|c| &c.0 == b"data")
            .map(|c| c.1)
            .ok_or(CodecError::Invalid("missing data chunk"))?;
        if fmt.len() < format_chunk::MINIMUM_SIZE {
            return Err(CodecError::Invalid("short fmt chunk"));
        }
        let u16_at = |o: usize| u16::from_le_bytes([fmt[o], fmt[o + 1]]);
        let mut tag = u16_at(format_chunk::FORMAT_TAG);
        let channels = usize::from(u16_at(format_chunk::CHANNELS));
        let rate = u32::from_le_bytes([fmt[format_chunk::SAMPLE_RATE], fmt[format_chunk::SAMPLE_RATE + 1], fmt[format_chunk::SAMPLE_RATE + 2], fmt[format_chunk::SAMPLE_RATE + 3]]);
        let block_align = usize::from(u16_at(format_chunk::BLOCK_ALIGN));
        let bits = usize::from(u16_at(format_chunk::BITS_PER_SAMPLE));
        if tag == format_tag::EXTENSIBLE && fmt.len() >= format_chunk::SUB_FORMAT_END {
            tag = u16::from_le_bytes([fmt[format_chunk::SUB_FORMAT], fmt[format_chunk::SUB_FORMAT + 1]]);
        }
        if channels == 0 || rate == 0 || block_align == 0 {
            return Err(CodecError::Invalid("bad fmt chunk"));
        }
        let format = match (tag, bits) {
            (format_tag::PCM, 8) => Format::UInt8,
            (format_tag::PCM, 16 | 24 | 32) => Format::Int { bytes: bits / 8 },
            (format_tag::FLOAT, 32) => Format::Float32,
            (format_tag::FLOAT, 64) => Format::Float64,
            (format_tag::A_LAW, 8) => Format::ALaw,
            (format_tag::MU_LAW, 8) => Format::MuLaw,
            (format_tag::IMA_ADPCM, 4) => Format::Ima,
            (format_tag::MICROSOFT_ADPCM, 4) => Format::MsAdpcm,
            _ => return Err(CodecError::Unsupported("WAVE sample format")),
        };
        let mut ms_coefficients = MS_DEFAULT_COEFFICIENTS.to_vec();
        let block_frames = match format {
            Format::Ima => {
                if block_align < ima_adpcm::HEADER_SIZE * channels {
                    return Err(CodecError::Invalid("IMA block too small"));
                }
                (block_align - ima_adpcm::HEADER_SIZE * channels) * 2 / channels + 1
            }
            Format::MsAdpcm => {
                if block_align < microsoft_adpcm::HEADER_SIZE * channels {
                    return Err(CodecError::Invalid("MS ADPCM block too small"));
                }
                if fmt.len() >= format_chunk::COEFFICIENTS {
                    let n = usize::from(u16_at(format_chunk::COEFFICIENT_COUNT));
                    if n >= microsoft_adpcm::MINIMUM_COEFFICIENT_COUNT && fmt.len() >= format_chunk::COEFFICIENTS + n * microsoft_adpcm::COEFFICIENT_PAIR_SIZE {
                        ms_coefficients = (0..n)
                            .map(|i| {
                                (
                                    i32::from(u16_at(format_chunk::COEFFICIENTS + i * microsoft_adpcm::COEFFICIENT_PAIR_SIZE) as i16),
                                    i32::from(u16_at(format_chunk::SECOND_COEFFICIENTS + i * microsoft_adpcm::COEFFICIENT_PAIR_SIZE) as i16),
                                )
                            })
                            .collect();
                    }
                }
                (block_align - microsoft_adpcm::HEADER_SIZE * channels) * 2 / channels + 2
            }
            _ => {
                let width = match format {
                    Format::Int { bytes } => bytes,
                    Format::Float32 => 4,
                    Format::Float64 => 8,
                    _ => 1,
                };
                if block_align != width * channels {
                    return Err(CodecError::Unsupported("padded WAVE samples"));
                }
                1
            }
        };
        let start = body.as_ptr() as usize - data.as_ptr() as usize;
        let end = start + body.len();
        let blocks = body.len() / block_align;
        let mut frames = (blocks * block_frames) as u64;
        // A partial trailing ADPCM block still decodes the samples it holds.
        let tail = body.len() % block_align;
        if block_frames > 1 && tail > 0 {
            frames += partial_frames(format, tail, channels) as u64;
        }
        Ok(Self {
            buffer: vec![
                0.0;
                if block_frames > 1 {
                    block_frames * channels
                } else {
                    0
                }
            ],
            data,
            start,
            end,
            format,
            channels,
            rate,
            block_align,
            block_frames,
            frames,
            position: 0,
            ms_coefficients,
            buffer_block: None,
        })
    }

    fn decode_block(&mut self, block: u64) {
        if self.buffer_block == Some(block) {
            return;
        }
        self.buffer_block = Some(block);
        let offset = self.start + block as usize * self.block_align;
        let source = &self.data[offset..(offset + self.block_align).min(self.end)];
        self.buffer.fill(0.0);
        match self.format {
            Format::Ima => decode_ima(source, self.channels, &mut self.buffer),
            _ => decode_ms(source, self.channels, &self.ms_coefficients, &mut self.buffer),
        }
    }
}

fn partial_frames(format: Format, bytes: usize, ch: usize) -> usize {
    match format {
        Format::Ima if bytes >= ima_adpcm::HEADER_SIZE * ch => (bytes - ima_adpcm::HEADER_SIZE * ch) / (ima_adpcm::GROUP_SIZE * ch) * ima_adpcm::SAMPLES_PER_GROUP + 1,
        Format::MsAdpcm if bytes >= microsoft_adpcm::HEADER_SIZE * ch => (bytes - microsoft_adpcm::HEADER_SIZE * ch) * 2 / ch + 2,
        _ => 0,
    }
}

fn decode_ima(source: &[u8], ch: usize, out: &mut [f32]) {
    let frames = out.len() / ch;
    for c in 0..ch {
        let Some(h) = source.get(c * ima_adpcm::HEADER_SIZE..c * ima_adpcm::HEADER_SIZE + ima_adpcm::HEADER_SIZE) else {
            return;
        };
        let mut prediction = i32::from(i16::from_le_bytes([h[0], h[1]]));
        let mut index = i32::from(h[2]).min(ima_adpcm::MAXIMUM_STEP_INDEX);
        out[c] = prediction as f32 / FULL_SCALE_16_BIT;
        let mut frame = 1;
        // Each channel takes 4 bytes (8 samples, low nibble first) in turn.
        let mut group = 0;
        while frame < frames {
            let at = ima_adpcm::HEADER_SIZE * ch + (group * ch + c) * ima_adpcm::GROUP_SIZE;
            let Some(bytes) = source.get(at..at + ima_adpcm::GROUP_SIZE) else {
                return;
            };
            for &b in bytes {
                for n in [b & 0x0f, b >> 4] {
                    let step = IMA_STEP[index as usize];
                    let mut difference = step >> 3;
                    if n & 4 != 0 {
                        difference += step;
                    }
                    if n & 2 != 0 {
                        difference += step >> 1;
                    }
                    if n & 1 != 0 {
                        difference += step >> 2;
                    }
                    prediction = if n & 8 != 0 { prediction - difference } else { prediction + difference }.clamp(MINIMUM_16_BIT, MAXIMUM_16_BIT);
                    index = (index + IMA_INDEX[usize::from(n)]).clamp(0, ima_adpcm::MAXIMUM_STEP_INDEX);
                    if frame < frames {
                        out[frame * ch + c] = prediction as f32 / FULL_SCALE_16_BIT;
                    }
                    frame += 1;
                }
            }
            group += 1;
        }
    }
}

fn decode_ms(source: &[u8], ch: usize, coefficients: &[(i32, i32)], out: &mut [f32]) {
    if source.len() < microsoft_adpcm::HEADER_SIZE * ch || ch > 2 {
        return;
    }
    let word = |i: usize| i32::from(i16::from_le_bytes([source[i], source[i + 1]]));
    let mut state = [(0i32, 0i32, 0i32, 0i32, 0i32); 2]; // c1, c2, delta, s1, s2
    for c in 0..ch {
        let (c1, c2) = coefficients.get(usize::from(source[c])).copied().unwrap_or((0, 0));
        state[c] = (
            c1,
            c2,
            word(ch + 2 * c),
            word(microsoft_adpcm::NEWER_SAMPLE * ch + 2 * c),
            word(microsoft_adpcm::OLDER_SAMPLE * ch + 2 * c),
        );
        out[c] = state[c].4 as f32 / FULL_SCALE_16_BIT;
        if out.len() > ch + c {
            out[ch + c] = state[c].3 as f32 / FULL_SCALE_16_BIT;
        }
    }
    let mut i = 2 * ch;
    for &b in &source[microsoft_adpcm::HEADER_SIZE * ch..] {
        for n in [b >> 4, b & 0x0f] {
            if i >= out.len() {
                return;
            }
            let c = i % ch;
            let (c1, c2, delta, s1, s2) = state[c];
            let nibble = i32::from(((n << 4) as i8) >> 4);
            let prediction = ((s1 * c1 + s2 * c2) >> microsoft_adpcm::FRACTION_BITS) + nibble * delta;
            let s = prediction.clamp(MINIMUM_16_BIT, MAXIMUM_16_BIT);
            let delta = ((MS_ADAPT[usize::from(n)] * delta) >> microsoft_adpcm::FRACTION_BITS).max(microsoft_adpcm::MINIMUM_DELTA);
            state[c] = (c1, c2, delta, s, s1);
            out[i] = s as f32 / FULL_SCALE_16_BIT;
            i += 1;
        }
    }
}

fn alaw(v: u8) -> f32 {
    let v = v ^ a_law::INVERTED_BITS;
    let mut t = i32::from(v & companding::MANTISSA_MASK) << 4;
    let segment = (v & companding::SEGMENT_MASK) >> 4;
    t = match segment {
        0 => t + a_law::HALF_STEP,
        1 => t + a_law::SEGMENT_BASE,
        _ => (t + a_law::SEGMENT_BASE) << (segment - 1),
    };
    let s = if v & companding::SIGN_FLAG != 0 { t } else { -t };
    s as f32 / FULL_SCALE_16_BIT
}

fn mulaw(v: u8) -> f32 {
    let v = !v;
    let t = ((i32::from(v & companding::MANTISSA_MASK) << 3) + MU_LAW_BIAS) << ((v & companding::SEGMENT_MASK) >> 4);
    let s = if v & companding::SIGN_FLAG != 0 { MU_LAW_BIAS - t } else { t - MU_LAW_BIAS };
    s as f32 / FULL_SCALE_16_BIT
}

impl PcmSource for Wav {
    fn channels(&self) -> usize {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn frames(&self) -> Option<u64> {
        Some(self.frames)
    }

    fn seek(&mut self, frame: u64) -> Result<(), CodecError> {
        self.position = frame.min(self.frames);
        Ok(())
    }

    fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.channels;
        let n = (out.len() / ch).min((self.frames - self.position) as usize);
        let first = self.position as usize;
        if self.block_frames > 1 {
            let bf = self.block_frames;
            for f in 0..n {
                let at = first + f;
                self.decode_block((at / bf) as u64);
                let i = at % bf;
                out[f * ch..f * ch + ch].copy_from_slice(&self.buffer[i * ch..i * ch + ch]);
            }
        } else {
            let source = &self.data[self.start + first * self.block_align
                ..self.start + (first + n) * self.block_align];
            let out = &mut out[..n * ch];
            match self.format {
                Format::UInt8 => out
                    .iter_mut()
                    .zip(source)
                    .for_each(|(o, &b)| *o = (f32::from(b) - UNSIGNED_8_BIT_CENTER) / FULL_SCALE_8_BIT),
                Format::ALaw => out.iter_mut().zip(source).for_each(|(o, &b)| *o = alaw(b)),
                Format::MuLaw => out.iter_mut().zip(source).for_each(|(o, &b)| *o = mulaw(b)),
                Format::Int { bytes: 2 } => {
                    out.iter_mut()
                        .zip(source.as_chunks::<2>().0)
                        .for_each(|(o, &b)| *o = f32::from(i16::from_le_bytes(b)) / FULL_SCALE_16_BIT);
                }
                Format::Int { bytes: 3 } => {
                    out.iter_mut()
                        .zip(source.as_chunks::<3>().0)
                        .for_each(|(o, b)| {
                            *o = (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32
                                / FULL_SCALE_24_BIT;
                        });
                }
                Format::Int { .. } => {
                    out.iter_mut()
                        .zip(source.as_chunks::<4>().0)
                        .for_each(|(o, &b)| *o = i32::from_le_bytes(b) as f32 / FULL_SCALE_32_BIT);
                }
                Format::Float32 => out
                    .iter_mut()
                    .zip(source.as_chunks::<4>().0)
                    .for_each(|(o, &b)| *o = f32::from_le_bytes(b)),
                _ => out
                    .iter_mut()
                    .zip(source.as_chunks::<8>().0)
                    .for_each(|(o, &b)| *o = f64::from_le_bytes(b) as f32),
            }
        }
        self.position += n as u64;
        n * ch
    }
}
