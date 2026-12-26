//! CRI HCA decoder.
//!
//! Every CHUNITHM stream (6267 in `App/data`) is HCA 2.0, cipher 56, 48 or 44.1 kHz, 128 bands,
//! resolution 1..=15, no ATH chunk, no high-frequency reconstruction and no M/S stereo. The
//! constant tables match the ones linked into `chusanApp.exe` (`HCA Decoder (Float)
//! Ver.2.06.07`, image offsets in the comments). Variants the game's decoder has no data for (ATH
//! type 1, whose base curve is absent from the executable) are rejected instead of approximated.
//!
//! Decoding allocates only in [`HcaDecoder::new`]; [`HcaDecoder::decode_frame`] works in place.

#![expect(
    clippy::cast_precision_loss,
    reason = "table and band indices are below 256"
)]

use std::fmt;

/// Samples per channel in one frame.
pub const FRAME_SAMPLES: usize = 1024;
const SUBFRAMES: usize = 8;
/// Samples per channel in one subframe.
const SUBFRAME_SAMPLES: usize = 128;
/// Half a subframe, the size of the complex transform.
const HALF_SUBFRAME_SAMPLES: usize = 64;

/// The CHUNITHM key from `chusanApp.exe` (`hca_lowkey 0xCE264700`, `hca_highkey 0x0074FF1F`).
pub const CHUNITHM_KEY: u64 = 0x0074_FF1F_CE26_4700;

const VERSION_1_1: u16 = 0x0101;
const VERSION_1_2: u16 = 0x0102;
const VERSION_1_3: u16 = 0x0103;
const VERSION_2_0: u16 = 0x0200;
const VERSION_3_0: u16 = 0x0300;

const CHUNK_NAME_SIZE: usize = 4;
/// Clears the high bit that encrypted files set in every chunk name byte.
const CHUNK_NAME_MASK: u8 = 0x7f;

/// The file header, field offsets and size.
mod file_header {
    pub(super) const VERSION: usize = 4;
    pub(super) const HEADER_SIZE: usize = 6;
    pub(super) const SIZE: usize = 8;
}

/// The `fmt` chunk, field offsets and size.
mod format_chunk {
    pub(super) const CHANNELS: usize = 4;
    /// The channel count is the top byte of this `u32`, the sample rate the rest.
    pub(super) const SAMPLE_RATE: usize = 4;
    pub(super) const SAMPLE_RATE_MASK: u32 = 0x00ff_ffff;
    pub(super) const FRAME_COUNT: usize = 8;
    pub(super) const ENCODER_DELAY: usize = 12;
    pub(super) const ENCODER_PADDING: usize = 14;
    pub(super) const SIZE: usize = 16;
}

/// The `comp` chunk, field offsets and size.
mod compression_chunk {
    pub(super) const FRAME_SIZE: usize = 4;
    pub(super) const MINIMUM_RESOLUTION: usize = 6;
    pub(super) const MAXIMUM_RESOLUTION: usize = 7;
    pub(super) const TRACK_COUNT: usize = 8;
    pub(super) const CHANNEL_CONFIGURATION: usize = 9;
    pub(super) const TOTAL_BAND_COUNT: usize = 10;
    pub(super) const BASE_BAND_COUNT: usize = 11;
    pub(super) const STEREO_BAND_COUNT: usize = 12;
    pub(super) const BANDS_PER_HIGH_FREQUENCY_GROUP: usize = 13;
    pub(super) const MS_STEREO: usize = 14;
    pub(super) const SIZE: usize = 16;
}

/// The older `dec` chunk, field offsets and size.
mod decoder_chunk {
    pub(super) const FRAME_SIZE: usize = 4;
    pub(super) const MINIMUM_RESOLUTION: usize = 6;
    pub(super) const MAXIMUM_RESOLUTION: usize = 7;
    /// Band counts are stored as the count minus one.
    pub(super) const LAST_TOTAL_BAND: usize = 8;
    pub(super) const LAST_BASE_BAND: usize = 9;
    pub(super) const TRACKS_AND_CONFIGURATION: usize = 10;
    pub(super) const HAS_STEREO_BANDS: usize = 11;
    pub(super) const SIZE: usize = 12;
}

/// The `ath` chunk (absolute threshold of hearing), field offset and size.
mod threshold_chunk {
    pub(super) const TYPE: usize = 4;
    pub(super) const SIZE: usize = 6;
}

/// The `loop` chunk, field offsets and size.
mod loop_chunk {
    pub(super) const START_FRAME: usize = 4;
    pub(super) const END_FRAME: usize = 8;
    pub(super) const START_DELAY: usize = 12;
    pub(super) const END_PADDING: usize = 14;
    pub(super) const SIZE: usize = 16;
}

/// The `ciph` chunk, field offset and size.
mod cipher_chunk {
    pub(super) const TYPE: usize = 4;
    pub(super) const SIZE: usize = 6;
}

/// The `rva` chunk (relative volume), field offset and size.
mod volume_chunk {
    pub(super) const VOLUME: usize = 4;
    pub(super) const SIZE: usize = 8;
}

/// The `comm` chunk, field offsets; the text ends the chunk.
mod comment_chunk {
    pub(super) const LENGTH: usize = 4;
    pub(super) const TEXT: usize = 5;
}

/// AFS2 archive header: field offsets, the byte ranges of its little-endian numbers, and its size.
pub(crate) mod afs2 {
    use std::ops::Range;

    /// Offset of the byte width of the stream offsets.
    pub(crate) const OFFSET_WIDTH: usize = 5;
    /// Offset of the byte width of the stream identifiers.
    pub(crate) const ID_WIDTH: usize = 6;
    pub(super) const STREAM_COUNT: Range<usize> = 8..12;
    pub(super) const ALIGNMENT: Range<usize> = 12..14;
    pub(super) const SUBKEY: Range<usize> = 14..16;
    pub(crate) const HEADER_SIZE: usize = 16;
    pub(super) const MAXIMUM_OFFSET_WIDTH: usize = 8;
}

const MAXIMUM_CHANNELS: usize = 16;
const MINIMUM_FRAME_SIZE: usize = 8;
const HIGHEST_RESOLUTION: u8 = 15;
/// ATH type that needs the base curve the game's decoder does not carry.
const ATH_TYPE_CURVE: u16 = 1;

const CIPHER_NONE: u16 = 0;
/// Substitution table that does not depend on a key.
const CIPHER_FIXED_TABLE: u16 = 1;
/// Substitution table built from the title key.
const CIPHER_KEYED_TABLE: u16 = 56;
/// One entry per byte value.
const CIPHER_TABLE_SIZE: usize = 256;
/// Entries per row and rows of the keyed table.
const CIPHER_ROW_SIZE: usize = 16;
/// Added to the inverted subkey before it is mixed into the title key.
const SUBKEY_COMPLEMENT_INCREMENT: u16 = 2;
/// Generator of the fixed table: `v * multiplier + increment`.
const FIXED_CIPHER_MULTIPLIER: u32 = 13;
const FIXED_CIPHER_INCREMENT: u32 = 11;
/// Bits every row multiplier of the keyed table has set.
const KEYED_ROW_MULTIPLIER_BITS: u32 = 5;
/// Key bits that go into a row's increment.
const KEYED_ROW_INCREMENT_MASK: u8 = 0x0e;
/// Step through the base table when the keyed table is filled.
const KEYED_TABLE_STEP: usize = 17;

const CRC_POLYNOMIAL: u16 = 0x8005;
const CRC_TOP_BIT: u16 = 0x8000;

/// Every frame starts with this word.
const SYNC_WORD: u32 = 0xffff;
const SYNC_BITS: u32 = 16;
const NOISE_LEVEL_BITS: u32 = 9;
const BOUNDARY_BITS: u32 = 7;

const SCALEFACTOR_BITS: u32 = 6;
const SCALEFACTOR_COUNT: i32 = 64;
const SCALEFACTOR_DELTA_WIDTH_BITS: u32 = 3;
/// From this delta width on, every scalefactor is stored in full.
const FIRST_UNCODED_DELTA_WIDTH: u32 = 6;

const INTENSITY_BITS: u32 = 4;
const HIGHEST_INTENSITY: i32 = 15;
/// First intensity of a frame that stores no others.
const NO_INTENSITY: u8 = 15;
/// Intensity of every subframe of a version 3 frame that stores none.
const DEFAULT_INTENSITY: u8 = 7;
const INTENSITY_DELTA_WIDTH_BITS: u32 = 2;
/// Delta width that says every intensity is stored in full.
const UNCODED_INTENSITY_DELTA_WIDTH: u32 = 3;
/// The two channels' intensity ratios add up to this.
const INTENSITY_RATIO_SUM: f32 = 2.0;
const HIGH_FREQUENCY_SCALE_BITS: u32 = 6;

/// Half steps of the noise level one scalefactor step outweighs.
const NOISE_HALF_STEPS_PER_SCALEFACTOR: i32 = 5;
/// Up to this resolution the spectra are prefix coded; above it they are sign and magnitude.
const HIGHEST_PREFIX_CODED_RESOLUTION: usize = 7;
/// Index of the factor `1.0` in `CONVERSION`.
const UNITY_CONVERSION_INDEX: i32 = 63;
const HIGHEST_CONVERSION_INDEX: i32 = 127;
/// The transform is scaled by minus one over this, see [`Dct4`].
const TRANSFORM_SCALE_DIVISOR: f64 = 8.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HcaError {
    Truncated,
    NotHca,
    Unsupported(&'static str),
    BadHeader(&'static str),
    BadFrame(&'static str),
}

impl fmt::Display for HcaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("HCA data is truncated"),
            Self::NotHca => f.write_str("not an HCA stream"),
            Self::Unsupported(what) => write!(f, "unsupported HCA feature: {what}"),
            Self::BadHeader(what) => write!(f, "invalid HCA header: {what}"),
            Self::BadFrame(what) => write!(f, "invalid HCA frame: {what}"),
        }
    }
}

impl std::error::Error for HcaError {}

/// Loop region in frames as stored in the `loop` chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HcaLoop {
    pub start_frame: u32,
    pub end_frame: u32,
    pub start_delay: u16,
    pub end_padding: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HcaHeader {
    pub version: u16,
    pub header_size: usize,
    pub channels: usize,
    pub sample_rate: u32,
    pub frame_count: u32,
    pub encoder_delay: u16,
    pub encoder_padding: u16,
    pub frame_size: usize,
    pub min_resolution: u8,
    pub max_resolution: u8,
    pub track_count: u8,
    pub channel_configuration: u8,
    pub total_band_count: u8,
    pub base_band_count: u8,
    pub stereo_band_count: u8,
    pub bands_per_high_frequency_group: u8,
    pub ms_stereo: bool,
    pub ath_type: u16,
    pub cipher_type: u16,
    pub volume: f32,
    pub looping: Option<HcaLoop>,
}

impl HcaHeader {
    /// Parses the header at the start of `data`. Chunk names may carry the high-bit mask.
    ///
    /// # Errors
    /// Fails on a truncated, corrupt or unsupported header.
    #[expect(clippy::too_many_lines, reason = "one arm per header chunk")]
    pub fn parse(data: &[u8]) -> Result<Self, HcaError> {
        let tag = |p: usize| -> Result<[u8; 4], HcaError> {
            let b = data.get(p..p + 4).ok_or(HcaError::Truncated)?;
            Ok([b[0] & CHUNK_NAME_MASK, b[1] & CHUNK_NAME_MASK, b[2] & CHUNK_NAME_MASK, b[3] & CHUNK_NAME_MASK])
        };
        let be16 = |p: usize| -> Result<u16, HcaError> {
            data.get(p..p + 2)
                .map(|b| u16::from_be_bytes([b[0], b[1]]))
                .ok_or(HcaError::Truncated)
        };
        let be32 = |p: usize| -> Result<u32, HcaError> {
            data.get(p..p + 4)
                .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
                .ok_or(HcaError::Truncated)
        };
        let byte =
            |p: usize| -> Result<u8, HcaError> { data.get(p).copied().ok_or(HcaError::Truncated) };

        if &tag(0)? != b"HCA\0" {
            return Err(HcaError::NotHca);
        }
        let version = be16(file_header::VERSION)?;
        let header_size = usize::from(be16(file_header::HEADER_SIZE)?);
        if !matches!(version, VERSION_1_1 | VERSION_1_2 | VERSION_1_3 | VERSION_2_0 | VERSION_3_0) {
            return Err(HcaError::Unsupported("version"));
        }
        if data.len() < header_size {
            return Err(HcaError::Truncated);
        }
        if crc16(&data[..header_size]) != 0 {
            return Err(HcaError::BadHeader("checksum"));
        }

        let mut h = Self {
            version,
            header_size,
            channels: 0,
            sample_rate: 0,
            frame_count: 0,
            encoder_delay: 0,
            encoder_padding: 0,
            frame_size: 0,
            min_resolution: 0,
            max_resolution: 0,
            track_count: 0,
            channel_configuration: 0,
            total_band_count: 0,
            base_band_count: 0,
            stereo_band_count: 0,
            bands_per_high_frequency_group: 0,
            ms_stereo: false,
            ath_type: u16::from(version < VERSION_2_0),
            cipher_type: 0,
            volume: 1.0,
            looping: None,
        };
        let mut position = file_header::SIZE;
        if &tag(position)? != b"fmt\0" {
            return Err(HcaError::BadHeader("missing fmt"));
        }
        h.channels = usize::from(byte(position + format_chunk::CHANNELS)?);
        h.sample_rate = be32(position + format_chunk::SAMPLE_RATE)? & format_chunk::SAMPLE_RATE_MASK;
        h.frame_count = be32(position + format_chunk::FRAME_COUNT)?;
        h.encoder_delay = be16(position + format_chunk::ENCODER_DELAY)?;
        h.encoder_padding = be16(position + format_chunk::ENCODER_PADDING)?;
        position += format_chunk::SIZE;

        match &tag(position)? {
            b"comp" => {
                h.frame_size = usize::from(be16(position + compression_chunk::FRAME_SIZE)?);
                h.min_resolution = byte(position + compression_chunk::MINIMUM_RESOLUTION)?;
                h.max_resolution = byte(position + compression_chunk::MAXIMUM_RESOLUTION)?;
                h.track_count = byte(position + compression_chunk::TRACK_COUNT)?;
                h.channel_configuration = byte(position + compression_chunk::CHANNEL_CONFIGURATION)?;
                h.total_band_count = byte(position + compression_chunk::TOTAL_BAND_COUNT)?;
                h.base_band_count = byte(position + compression_chunk::BASE_BAND_COUNT)?;
                h.stereo_band_count = byte(position + compression_chunk::STEREO_BAND_COUNT)?;
                h.bands_per_high_frequency_group = byte(position + compression_chunk::BANDS_PER_HIGH_FREQUENCY_GROUP)?;
                h.ms_stereo = byte(position + compression_chunk::MS_STEREO)? != 0;
                position += compression_chunk::SIZE;
            }
            b"dec\0" => {
                h.frame_size = usize::from(be16(position + decoder_chunk::FRAME_SIZE)?);
                h.min_resolution = byte(position + decoder_chunk::MINIMUM_RESOLUTION)?;
                h.max_resolution = byte(position + decoder_chunk::MAXIMUM_RESOLUTION)?;
                h.total_band_count = byte(position + decoder_chunk::LAST_TOTAL_BAND)?.wrapping_add(1);
                h.base_band_count = byte(position + decoder_chunk::LAST_BASE_BAND)?.wrapping_add(1);
                let tc = byte(position + decoder_chunk::TRACKS_AND_CONFIGURATION)?;
                h.track_count = tc >> 4;
                h.channel_configuration = tc & 0x0f;
                if byte(position + decoder_chunk::HAS_STEREO_BANDS)? == 0 {
                    h.base_band_count = h.total_band_count;
                }
                h.stereo_band_count = h.total_band_count.wrapping_sub(h.base_band_count);
                position += decoder_chunk::SIZE;
            }
            _ => return Err(HcaError::BadHeader("missing comp/dec")),
        }

        while position + CHUNK_NAME_SIZE <= header_size {
            match &tag(position)? {
                b"vbr\0" => return Err(HcaError::Unsupported("vbr")),
                b"ath\0" => {
                    h.ath_type = be16(position + threshold_chunk::TYPE)?;
                    position += threshold_chunk::SIZE;
                }
                b"loop" => {
                    h.looping = Some(HcaLoop {
                        start_frame: be32(position + loop_chunk::START_FRAME)?,
                        end_frame: be32(position + loop_chunk::END_FRAME)?,
                        start_delay: be16(position + loop_chunk::START_DELAY)?,
                        end_padding: be16(position + loop_chunk::END_PADDING)?,
                    });
                    position += loop_chunk::SIZE;
                }
                b"ciph" => {
                    h.cipher_type = be16(position + cipher_chunk::TYPE)?;
                    position += cipher_chunk::SIZE;
                }
                b"rva\0" => {
                    h.volume = f32::from_bits(be32(position + volume_chunk::VOLUME)?);
                    position += volume_chunk::SIZE;
                }
                b"comm" => position += comment_chunk::TEXT + usize::from(byte(position + comment_chunk::LENGTH)?),
                _ => break,
            }
        }

        if !(1..=MAXIMUM_CHANNELS).contains(&h.channels) {
            return Err(HcaError::BadHeader("channel count"));
        }
        if h.sample_rate == 0 || h.frame_size < MINIMUM_FRAME_SIZE || h.frame_count == 0 {
            return Err(HcaError::BadHeader("format"));
        }
        if h.track_count == 0 {
            h.track_count = 1;
        }
        if h.min_resolution > h.max_resolution || h.max_resolution > HIGHEST_RESOLUTION {
            return Err(HcaError::BadHeader("resolution"));
        }
        let total = usize::from(h.total_band_count);
        let coded = usize::from(h.base_band_count) + usize::from(h.stereo_band_count);
        if total > SUBFRAME_SAMPLES || coded > total || total == 0 {
            return Err(HcaError::BadHeader("band counts"));
        }
        if h.ath_type > ATH_TYPE_CURVE {
            return Err(HcaError::Unsupported("ath type"));
        }
        if h.ath_type == ATH_TYPE_CURVE {
            // chusanApp's decoder carries no ATH base curve.
            return Err(HcaError::Unsupported("ath type 1"));
        }
        if !matches!(h.cipher_type, CIPHER_NONE | CIPHER_FIXED_TABLE | CIPHER_KEYED_TABLE) {
            return Err(HcaError::Unsupported("cipher"));
        }
        if h.min_resolution == 0 {
            // Bands below resolution 1 need the v3 noise fill, which the game's data never uses.
            return Err(HcaError::Unsupported("minimum resolution 0"));
        }
        if h.version >= VERSION_3_0 && h.bands_per_high_frequency_group > 0 {
            return Err(HcaError::Unsupported("v3 high-frequency groups"));
        }
        Ok(h)
    }

    /// Samples per channel after the encoder delay and padding are removed.
    #[must_use]
    pub fn sample_count(&self) -> usize {
        (self.frame_count as usize * FRAME_SAMPLES)
            .saturating_sub(usize::from(self.encoder_delay) + usize::from(self.encoder_padding))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChannelType {
    Discrete,
    Primary,
    Secondary,
}

struct Channel {
    kind: ChannelType,
    coded_count: usize,
    scalefactors: [u8; SUBFRAME_SAMPLES],
    resolution: [u8; SUBFRAME_SAMPLES],
    intensity: [u8; SUBFRAMES],
    high_frequency_scales: [u8; SUBFRAME_SAMPLES],
    gain: [f32; SUBFRAME_SAMPLES],
    spectra: [f32; SUBFRAME_SAMPLES],
    previous: [f32; SUBFRAME_SAMPLES],
}

/// Decoder state for one stream. Output is interleaved `f32`.
#[expect(missing_debug_implementations, reason = "large DSP state")]
pub struct HcaDecoder {
    header: HcaHeader,
    cipher: [u8; CIPHER_TABLE_SIZE],
    high_frequency_group_count: usize,
    channels: Vec<Channel>,
    frame: Vec<u8>,
    dct: Dct4,
    /// `+1` as in the game; `-1` reproduces ffmpeg for oracle tests.
    intensity_sign: f32,
}

impl HcaDecoder {
    /// `key` is the 64-bit title key; `subkey` is the AWB/ACB subkey (0 when absent).
    ///
    /// # Errors
    /// Fails when the header is invalid or uses a variant the game cannot decode.
    pub fn new(data: &[u8], key: u64, subkey: u16) -> Result<Self, HcaError> {
        let header = HcaHeader::parse(data)?;
        let cipher = match header.cipher_type {
            CIPHER_NONE => {
                let mut t = [0u8; CIPHER_TABLE_SIZE];
                for (i, v) in t.iter_mut().enumerate() {
                    *v = i as u8;
                }
                t
            }
            CIPHER_FIXED_TABLE => cipher_table1(),
            _ => {
                let mut k = key;
                if subkey != 0 {
                    k = k.wrapping_mul(
                        (u64::from(subkey) << 16) | u64::from((!subkey).wrapping_add(SUBKEY_COMPLEMENT_INCREMENT)),
                    );
                }
                cipher_table56(k)
            }
        };
        let base = usize::from(header.base_band_count);
        let stereo = usize::from(header.stereo_band_count);
        let total = usize::from(header.total_band_count);
        let per_group = usize::from(header.bands_per_high_frequency_group);
        let high_frequency_group_count = if per_group > 0 {
            (total - base - stereo).div_ceil(per_group)
        } else {
            0
        };

        let types = channel_types(&header);
        let channels = types
            .iter()
            .map(|&kind| Channel {
                kind,
                coded_count: if kind == ChannelType::Secondary {
                    base
                } else {
                    base + stereo
                },
                scalefactors: [0; SUBFRAME_SAMPLES],
                resolution: [0; SUBFRAME_SAMPLES],
                intensity: [0; SUBFRAMES],
                high_frequency_scales: [0; SUBFRAME_SAMPLES],
                gain: [0.0; SUBFRAME_SAMPLES],
                spectra: [0.0; SUBFRAME_SAMPLES],
                previous: [0.0; SUBFRAME_SAMPLES],
            })
            .collect();
        let frame = vec![0; header.frame_size];
        Ok(Self {
            header,
            cipher,
            high_frequency_group_count,
            channels,
            frame,
            dct: Dct4::new(),
            intensity_sign: 1.0,
        })
    }

    #[must_use]
    pub fn header(&self) -> &HcaHeader {
        &self.header
    }

    /// Test hook: flips the secondary channel's intensity ratio to `ratio_l - 2` as ffmpeg's
    /// `hcadec` does. The game computes `2 - ratio_l` (`movss xmm2, 2.0; subss xmm2, xmm3` at
    /// `0x13e356f`), so only the oracle comparison uses this.
    #[doc(hidden)]
    pub fn use_ffmpeg_intensity_sign(&mut self) {
        self.intensity_sign = -1.0;
    }

    /// Clears the overlap so the next frame decodes as after a seek.
    pub fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.previous = [0.0; SUBFRAME_SAMPLES];
        }
    }

    /// Decodes one `frame_size` frame into `out` (`FRAME_SAMPLES * channels` interleaved).
    ///
    /// # Errors
    /// Fails when the frame is short, fails its checksum or does not parse.
    #[expect(
        clippy::many_single_char_names,
        reason = "names follow the HCA bitstream fields"
    )]
    pub fn decode_frame(&mut self, frame: &[u8], out: &mut [f32]) -> Result<(), HcaError> {
        let h = &self.header;
        let channel_count = h.channels;
        if frame.len() < h.frame_size || out.len() < FRAME_SAMPLES * channel_count {
            return Err(HcaError::Truncated);
        }
        if crc16(&frame[..h.frame_size]) != 0 {
            return Err(HcaError::BadFrame("checksum"));
        }
        for (d, &s) in self.frame.iter_mut().zip(&frame[..h.frame_size]) {
            *d = self.cipher[usize::from(s)];
        }
        let mut bit_reader = BitReader::new(&self.frame);
        if bit_reader.read(SYNC_BITS) != SYNC_WORD {
            return Err(HcaError::BadFrame("sync"));
        }
        let noise_level = bit_reader.read(NOISE_LEVEL_BITS);
        let boundary = bit_reader.read(BOUNDARY_BITS);
        let packed_noise = (noise_level << 8).wrapping_sub(boundary);
        let (min_resolution, max_resolution) = (h.min_resolution, h.max_resolution);
        let version = h.version;
        let high_frequency_groups = self.high_frequency_group_count;

        for channel in &mut self.channels {
            unpack_scalefactors(channel, &mut bit_reader)?;
            unpack_intensity(channel, &mut bit_reader, high_frequency_groups, version)?;
            calculate_resolution(channel, packed_noise, min_resolution, max_resolution);
            for i in 0..channel.coded_count {
                channel.gain[i] =
                    SCALING[usize::from(channel.scalefactors[i])] * RANGE[usize::from(channel.resolution[i])];
            }
        }

        let base = usize::from(h.base_band_count);
        let stereo = usize::from(h.stereo_band_count);
        let total = usize::from(h.total_band_count);
        let per_group = usize::from(h.bands_per_high_frequency_group);
        let ms = h.ms_stereo;
        let volume = h.volume;
        for sub in 0..SUBFRAMES {
            for channel in &mut self.channels {
                dequantize(channel, &mut bit_reader);
            }
            for channel in &mut self.channels {
                reconstruct_high_frequency(channel, high_frequency_groups, per_group, stereo + base, total);
            }
            let mut i = 0;
            while i + 1 < self.channels.len() {
                if self.channels[i].kind == ChannelType::Primary {
                    let (l, r) = self.channels.split_at_mut(i + 1);
                    let (l, r) = (&mut l[i], &mut r[0]);
                    if stereo > 0 {
                        let ratio_l = INTENSITY[usize::from(r.intensity[sub])];
                        let ratio_r = (INTENSITY_RATIO_SUM - ratio_l) * self.intensity_sign;
                        for b in base..total {
                            let v = l.spectra[b];
                            l.spectra[b] = v * ratio_l;
                            r.spectra[b] = v * ratio_r;
                        }
                    }
                    if ms {
                        const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
                        for b in base..total {
                            let (a, c) = (l.spectra[b], r.spectra[b]);
                            l.spectra[b] = (a + c) * R;
                            r.spectra[b] = (a - c) * R;
                        }
                    }
                    i += 2;
                } else {
                    i += 1;
                }
            }
            for (c, channel) in self.channels.iter_mut().enumerate() {
                self.dct.run(&mut channel.spectra);
                let s = &channel.spectra;
                let base_out = sub * SUBFRAME_SAMPLES;
                for k in 0..HALF_SUBFRAME_SAMPLES {
                    let a = WINDOW[k] * s[k + HALF_SUBFRAME_SAMPLES] + channel.previous[k];
                    let b = WINDOW[k + HALF_SUBFRAME_SAMPLES] * s[SUBFRAME_SAMPLES - 1 - k] - channel.previous[k + HALF_SUBFRAME_SAMPLES];
                    out[(base_out + k) * channel_count + c] = a * volume;
                    out[(base_out + k + HALF_SUBFRAME_SAMPLES) * channel_count + c] = b * volume;
                }
                for k in 0..HALF_SUBFRAME_SAMPLES {
                    channel.previous[k] = WINDOW[SUBFRAME_SAMPLES - 1 - k] * s[HALF_SUBFRAME_SAMPLES - 1 - k];
                    channel.previous[k + HALF_SUBFRAME_SAMPLES] = WINDOW[HALF_SUBFRAME_SAMPLES - 1 - k] * s[k];
                }
            }
        }
        Ok(())
    }
}

fn channel_types(h: &HcaHeader) -> Vec<ChannelType> {
    use ChannelType::{Discrete as D, Primary as P, Secondary as S};
    let mut out = vec![D; h.channels];
    let tracks = usize::from(h.track_count);
    let per = h.channels / tracks;
    if h.stereo_band_count == 0 || per < 2 {
        return out;
    }
    for t in 0..tracks {
        let track_types = &mut out[t * per..(t + 1) * per];
        let pattern: &[ChannelType] = match per {
            2 => &[P, S],
            3 => &[P, S, D],
            4 if h.channel_configuration == 0 => &[P, S, P, S],
            4 => &[P, S, D, D],
            5 if h.channel_configuration <= 2 => &[P, S, D, P, S],
            5 => &[P, S, D, D, D],
            6 => &[P, S, D, D, P, S],
            7 => &[P, S, D, D, P, S, D],
            _ => &[P, S, D, D, P, S, P, S],
        };
        for (d, s) in track_types.iter_mut().zip(pattern) {
            *d = *s;
        }
    }
    out
}

fn unpack_scalefactors(channel: &mut Channel, bit_reader: &mut BitReader<'_>) -> Result<(), HcaError> {
    let count = channel.coded_count;
    let delta_bits = bit_reader.read(SCALEFACTOR_DELTA_WIDTH_BITS);
    if delta_bits >= FIRST_UNCODED_DELTA_WIDTH {
        for i in 0..count {
            channel.scalefactors[i] = bit_reader.read(SCALEFACTOR_BITS) as u8;
        }
    } else if delta_bits > 0 {
        let expected = (1u32 << delta_bits) - 1;
        let mut value = bit_reader.read(SCALEFACTOR_BITS) as i32;
        channel.scalefactors[0] = value as u8;
        for i in 1..count {
            let delta = bit_reader.read(delta_bits);
            if delta == expected {
                value = bit_reader.read(SCALEFACTOR_BITS) as i32;
            } else {
                value += delta as i32 - (expected >> 1) as i32;
                if !(0..SCALEFACTOR_COUNT).contains(&value) {
                    return Err(HcaError::BadFrame("scalefactor delta"));
                }
            }
            channel.scalefactors[i] = value as u8;
        }
    } else {
        channel.scalefactors = [0; SUBFRAME_SAMPLES];
    }
    Ok(())
}

fn unpack_intensity(
    channel: &mut Channel,
    bit_reader: &mut BitReader<'_>,
    high_frequency_groups: usize,
    version: u16,
) -> Result<(), HcaError> {
    if channel.kind == ChannelType::Secondary {
        if version <= VERSION_2_0 {
            let value = bit_reader.peek(INTENSITY_BITS) as u8;
            channel.intensity[0] = value;
            if value < NO_INTENSITY {
                bit_reader.skip(INTENSITY_BITS);
                for i in 1..SUBFRAMES {
                    channel.intensity[i] = bit_reader.read(INTENSITY_BITS) as u8;
                }
            }
        } else {
            let value = bit_reader.peek(INTENSITY_BITS) as u8;
            bit_reader.skip(INTENSITY_BITS);
            if value < NO_INTENSITY {
                let delta_bits = bit_reader.read(INTENSITY_DELTA_WIDTH_BITS);
                channel.intensity[0] = value;
                if delta_bits == UNCODED_INTENSITY_DELTA_WIDTH {
                    for i in 1..SUBFRAMES {
                        channel.intensity[i] = bit_reader.read(INTENSITY_BITS) as u8;
                    }
                } else {
                    let bmax = (2u32 << delta_bits) - 1;
                    let bits = delta_bits + 1;
                    let mut v = i32::from(value);
                    for i in 1..SUBFRAMES {
                        let delta = bit_reader.read(bits);
                        if delta == bmax {
                            v = bit_reader.read(INTENSITY_BITS) as i32;
                        } else {
                            v = v - (bmax >> 1) as i32 + delta as i32;
                            if !(0..=HIGHEST_INTENSITY).contains(&v) {
                                return Err(HcaError::BadFrame("intensity delta"));
                            }
                        }
                        channel.intensity[i] = v as u8;
                    }
                }
            } else {
                channel.intensity = [DEFAULT_INTENSITY; SUBFRAMES];
            }
        }
    } else if version <= VERSION_2_0 {
        for i in 0..high_frequency_groups {
            channel.high_frequency_scales[i] = bit_reader.read(HIGH_FREQUENCY_SCALE_BITS) as u8;
        }
    }
    Ok(())
}

fn calculate_resolution(channel: &mut Channel, packed_noise: u32, min_resolution: u8, max_resolution: u8) {
    for i in 0..channel.coded_count {
        let sf = channel.scalefactors[i];
        let mut resolution = 0u8;
        if sf > 0 {
            // ATH type 0: the curve is all zeros.
            let noise = (packed_noise.wrapping_add(i as u32) >> 8) as i32;
            let position = noise + 1 - ((NOISE_HALF_STEPS_PER_SCALEFACTOR * i32::from(sf)) >> 1);
            resolution = if position < 0 {
                HIGHEST_RESOLUTION
            } else if position < INVERT.len() as i32 {
                INVERT[position as usize]
            } else {
                0
            };
            resolution = resolution.clamp(min_resolution, max_resolution);
        }
        channel.resolution[i] = resolution;
    }
    channel.resolution[channel.coded_count..].fill(0);
}

fn dequantize(channel: &mut Channel, bit_reader: &mut BitReader<'_>) {
    for i in 0..channel.coded_count {
        let resolution = usize::from(channel.resolution[i]);
        let bits = MAX_BITS[resolution];
        let code = bit_reader.read(bits);
        let q = if resolution > HIGHEST_PREFIX_CODED_RESOLUTION {
            let signed = (1 - ((code & 1) << 1) as i32) * (code >> 1) as i32;
            if signed == 0 {
                bit_reader.unread(1);
            }
            signed as f32
        } else {
            let index = (resolution << 4) + code as usize;
            bit_reader.unread(bits - u32::from(READ_BITS[index]));
            READ_VALUES[index]
        };
        channel.spectra[i] = channel.gain[i] * q;
    }
    channel.spectra[channel.coded_count..].fill(0.0);
}

fn reconstruct_high_frequency(
    channel: &mut Channel,
    groups: usize,
    per_group: usize,
    start: usize,
    total: usize,
) {
    if per_group == 0 || channel.kind == ChannelType::Secondary {
        return;
    }
    let mut high = start;
    let mut low = start as isize - 1;
    for g in 0..groups {
        for _ in 0..per_group {
            if high >= total || low < 0 {
                break;
            }
            let l = low as usize;
            let index = (i32::from(channel.high_frequency_scales[g]) - i32::from(channel.scalefactors[l]) + UNITY_CONVERSION_INDEX)
                .clamp(0, HIGHEST_CONVERSION_INDEX) as usize;
            channel.spectra[high] = CONVERSION[index] * channel.spectra[l];
            high += 1;
            low -= 1;
        }
    }
    if high > 0 {
        channel.spectra[high - 1] = 0.0;
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0 }
    }

    fn peek(&self, bits: u32) -> u32 {
        if bits == 0 {
            return 0;
        }
        let byte = self.bit >> 3;
        let mut v = 0u32;
        for i in 0..4 {
            v = (v << 8) | u32::from(self.data.get(byte + i).copied().unwrap_or(0));
        }
        (v << (self.bit & 7)) >> (32 - bits)
    }

    fn read(&mut self, bits: u32) -> u32 {
        let v = self.peek(bits);
        self.bit += bits as usize;
        v
    }

    fn skip(&mut self, bits: u32) {
        self.bit += bits as usize;
    }

    fn unread(&mut self, bits: u32) {
        self.bit -= bits as usize;
    }
}

/// CRC-16 with polynomial 0x8005, initial 0 (image table at `0x1613328`).
#[must_use]
pub fn crc16(data: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &b in data {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            crc = if crc & CRC_TOP_BIT != 0 {
                (crc << 1) ^ CRC_POLYNOMIAL
            } else {
                crc << 1
            };
        }
    }
    crc
}

fn cipher_table1() -> [u8; CIPHER_TABLE_SIZE] {
    let mut t = [0u8; CIPHER_TABLE_SIZE];
    let mut v: u32 = 0;
    for slot in t.iter_mut().take(255).skip(1) {
        v = (v * FIXED_CIPHER_MULTIPLIER + FIXED_CIPHER_INCREMENT) & 0xff;
        if v == 0 || v == 0xff {
            v = (v * FIXED_CIPHER_MULTIPLIER + FIXED_CIPHER_INCREMENT) & 0xff;
        }
        *slot = v as u8;
    }
    t[0xff] = 0xff;
    t
}

fn cipher_row56(key: u8) -> [u8; CIPHER_ROW_SIZE] {
    let multiplier = (u32::from(key & 1) << 3) | KEYED_ROW_MULTIPLIER_BITS;
    let add = u32::from(key & KEYED_ROW_INCREMENT_MASK) | 1;
    let mut k = u32::from(key >> 4);
    let mut r = [0u8; CIPHER_ROW_SIZE];
    for v in &mut r {
        k = (k * multiplier + add) & 0x0f;
        *v = k as u8;
    }
    r
}

fn cipher_table56(key: u64) -> [u8; CIPHER_TABLE_SIZE] {
    let key = key.wrapping_sub(u64::from(key != 0));
    let key_bytes: [u8; 8] = key.to_le_bytes();
    let seed = [
        key_bytes[1],
        key_bytes[1] ^ key_bytes[6],
        key_bytes[2] ^ key_bytes[3],
        key_bytes[2],
        key_bytes[2] ^ key_bytes[1],
        key_bytes[3] ^ key_bytes[4],
        key_bytes[3],
        key_bytes[3] ^ key_bytes[2],
        key_bytes[4] ^ key_bytes[5],
        key_bytes[4],
        key_bytes[4] ^ key_bytes[3],
        key_bytes[5] ^ key_bytes[6],
        key_bytes[5],
        key_bytes[5] ^ key_bytes[4],
        key_bytes[6] ^ key_bytes[1],
        key_bytes[6],
    ];
    let rows = cipher_row56(key_bytes[0]);
    let mut base = [0u8; CIPHER_TABLE_SIZE];
    for r in 0..CIPHER_ROW_SIZE {
        let columns = cipher_row56(seed[r]);
        for c in 0..CIPHER_ROW_SIZE {
            base[r * CIPHER_ROW_SIZE + c] = (rows[r] << 4) | columns[c];
        }
    }
    let mut t = [0u8; CIPHER_TABLE_SIZE];
    let mut x = 0usize;
    let mut position = 1;
    for _ in 0..CIPHER_TABLE_SIZE {
        x = (x + KEYED_TABLE_STEP) & 0xff;
        if base[x] != 0 && base[x] != 0xff {
            t[position] = base[x];
            position += 1;
        }
    }
    t[0xff] = 0xff;
    t
}

/// DCT-IV of 128 points through a 64-point complex FFT, scaled by `-sqrt(2/N) = -1/8`.
/// The ffmpeg oracle shows that scale and sign on every stream, so it is folded into the post-twiddle.
struct Dct4 {
    pre: [(f32, f32); HALF_SUBFRAME_SAMPLES],
    post: [(f32, f32); HALF_SUBFRAME_SAMPLES],
    twiddle: [(f32, f32); HALF_SUBFRAME_SAMPLES / 2],
    reversed: [u8; HALF_SUBFRAME_SAMPLES],
    buffer: [(f32, f32); HALF_SUBFRAME_SAMPLES],
}

impl Dct4 {
    fn new() -> Self {
        let n = SUBFRAME_SAMPLES as f64;
        let mut pre = [(0.0, 0.0); HALF_SUBFRAME_SAMPLES];
        let mut post = [(0.0, 0.0); HALF_SUBFRAME_SAMPLES];
        for i in 0..HALF_SUBFRAME_SAMPLES {
            let a = -std::f64::consts::PI * (i as f64 + 0.25) / n;
            pre[i] = (a.cos() as f32, a.sin() as f32);
            let b = -std::f64::consts::PI * i as f64 / n;
            post[i] = ((-b.cos() / TRANSFORM_SCALE_DIVISOR) as f32, (-b.sin() / TRANSFORM_SCALE_DIVISOR) as f32);
        }
        let mut twiddle = [(0.0, 0.0); HALF_SUBFRAME_SAMPLES / 2];
        for (i, t) in twiddle.iter_mut().enumerate() {
            let a = -std::f64::consts::TAU * i as f64 / HALF_SUBFRAME_SAMPLES as f64;
            *t = (a.cos() as f32, a.sin() as f32);
        }
        let mut reversed = [0u8; HALF_SUBFRAME_SAMPLES];
        for (i, r) in reversed.iter_mut().enumerate() {
            *r = (i as u8).reverse_bits() >> 2;
        }
        Self {
            pre,
            post,
            twiddle,
            reversed,
            buffer: [(0.0, 0.0); HALF_SUBFRAME_SAMPLES],
        }
    }

    fn run(&mut self, x: &mut [f32; SUBFRAME_SAMPLES]) {
        for i in 0..HALF_SUBFRAME_SAMPLES {
            let (real, imaginary) = (x[2 * i], x[SUBFRAME_SAMPLES - 1 - 2 * i]);
            let (c, s) = self.pre[i];
            self.buffer[usize::from(self.reversed[i])] = (real * c - imaginary * s, real * s + imaginary * c);
        }
        let mut length = 2;
        while length <= HALF_SUBFRAME_SAMPLES {
            let step = HALF_SUBFRAME_SAMPLES / length;
            for start in (0..HALF_SUBFRAME_SAMPLES).step_by(length) {
                for j in 0..length / 2 {
                    let (wr, wi) = self.twiddle[j * step];
                    let (ar, ai) = self.buffer[start + j];
                    let (br, bi) = self.buffer[start + j + length / 2];
                    let (product_real, product_imaginary) = (br * wr - bi * wi, br * wi + bi * wr);
                    self.buffer[start + j] = (ar + product_real, ai + product_imaginary);
                    self.buffer[start + j + length / 2] = (ar - product_real, ai - product_imaginary);
                }
            }
            length <<= 1;
        }
        for k in 0..HALF_SUBFRAME_SAMPLES {
            let (real, imaginary) = self.buffer[k];
            let (c, s) = self.post[k];
            x[2 * k] = real * c - imaginary * s;
            x[SUBFRAME_SAMPLES - 1 - 2 * k] = -(real * s + imaginary * c);
        }
    }
}

const MAX_BITS: [u32; 16] = [0, 2, 3, 3, 4, 4, 4, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// Prefix-code lengths per resolution (image `0x16123b0`).
const READ_BITS: [u8; 128] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    1, 1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, //
    2, 2, 2, 2, 2, 2, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, //
    2, 2, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, //
    3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, //
    3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, //
    3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, //
    3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4,
];

/// Quantised values per prefix code (image `0x16121b0`).
const READ_VALUES: [f32; 128] = [
    0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., //
    0., 0., 1., -1., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., //
    0., 0., 1., 1., -1., -1., 2., -2., 0., 0., 0., 0., 0., 0., 0., 0., //
    0., 0., 1., -1., 2., -2., 3., -3., 0., 0., 0., 0., 0., 0., 0., 0., //
    0., 0., 1., 1., -1., -1., 2., 2., -2., -2., 3., 3., -3., -3., 4., -4., //
    0., 0., 1., 1., -1., -1., 2., 2., -2., -2., 3., -3., 4., -4., 5., -5., //
    0., 0., 1., 1., -1., -1., 2., -2., 3., -3., 4., -4., 5., -5., 6., -6., //
    0., 0., 1., -1., 2., -2., 3., -3., 4., -4., 5., -5., 6., -6., 7., -7.,
];

/// Resolution for each noise-curve position (image `0x1612430`, 64 bytes; later entries read 0).
const INVERT: [u8; 66] = [
    14, 14, 14, 14, 14, 14, 13, 13, 13, 13, 13, 13, 12, 12, 12, 12, //
    12, 12, 11, 11, 11, 11, 11, 11, 10, 10, 10, 10, 10, 10, 10, 9, //
    9, 9, 9, 9, 9, 8, 8, 8, 8, 8, 8, 7, 6, 6, 5, 4, //
    4, 4, 3, 3, 3, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, //
    0, 0,
];

/// Intensity ratio `2 - i/7`, last entry 0 (image `0x1612470`).
const INTENSITY: [f32; 16] = {
    let mut t = [0.0f32; 16];
    let mut i = 0;
    while i < 15 {
        t[i] = ((14 - i) as f64 / 7.0) as f32;
        i += 1;
    }
    t
};

/// `sqrt(128) * 2^((i - 63) * 53/128)` (image `0x1613590`).
static SCALING: std::sync::LazyLock<[f32; 64]> = std::sync::LazyLock::new(|| {
    std::array::from_fn(|i| (128f64.sqrt() * ((i as f64 - 63.0) * 53.0 / 128.0).exp2()) as f32)
});

/// Step size per resolution (image `0x1613690`).
static RANGE: std::sync::LazyLock<[f32; 16]> = std::sync::LazyLock::new(|| {
    std::array::from_fn(|r| match r {
        0 => 0.0,
        1..=7 => (2.0 / (2 * r + 1) as f64) as f32,
        _ => (2.0 / ((1u64 << (r - 3)) - 1) as f64) as f32,
    })
});

/// `2^((i - 63) * 53/128)` for `1..=125`, zero at both ends (image `0x16124b0`).
static CONVERSION: std::sync::LazyLock<[f32; 128]> = std::sync::LazyLock::new(|| {
    std::array::from_fn(|i| {
        if (1..=125).contains(&i) {
            ((i as f64 - 63.0) * 53.0 / 128.0).exp2() as f32
        } else {
            0.0
        }
    })
});

/// MDCT window (image `0x16130c0`). The second half is stored negated, as in the game.
#[expect(
    clippy::unreadable_literal,
    reason = "bit patterns copied verbatim from the executable"
)]
const WINDOW: [f32; 128] = {
    const BITS: [u32; 128] = [
        0x3a3504f0, 0x3b0183b8, 0x3b70c538, 0x3bbb9268, 0x3c04a809, 0x3c308200, 0x3c61284c,
        0x3c8b3f17, 0x3ca83992, 0x3cc77fbd, 0x3ce91110, 0x3d0677cd, 0x3d198fc4, 0x3d2dd35c,
        0x3d434643, 0x3d59ecc1, 0x3d71cba8, 0x3d85741e, 0x3d92a413, 0x3da078b4, 0x3daef522,
        0x3dbe1c9e, 0x3dcdf27b, 0x3dde7a1d, 0x3defb6ed, 0x3e00d62b, 0x3e0a2eda, 0x3e13e72a,
        0x3e1e00b1, 0x3e287cf2, 0x3e335d55, 0x3e3ea321, 0x3e4a4f75, 0x3e56633f, 0x3e62df37,
        0x3e6fc3d1, 0x3e7d1138, 0x3e8563a2, 0x3e8c72b7, 0x3e93b561, 0x3e9b2aef, 0x3ea2d26f,
        0x3eaaaaab, 0x3eb2b222, 0x3ebae706, 0x3ec34737, 0x3ecbd03d, 0x3ed47f46, 0x3edd5128,
        0x3ee6425c, 0x3eef4eff, 0x3ef872d7, 0x3f00d4a9, 0x3f0576ca, 0x3f0a1d3b, 0x3f0ec548,
        0x3f136c25, 0x3f180ef2, 0x3f1caac2, 0x3f213ca2, 0x3f25c1a5, 0x3f2a36e7, 0x3f2e9998,
        0x3f32e705, 0xbf371c9e, 0xbf3b37fe, 0xbf3f36f2, 0xbf431780, 0xbf46d7e6, 0xbf4a76a4,
        0xbf4df27c, 0xbf514a6f, 0xbf547dc5, 0xbf578c03, 0xbf5a74ee, 0xbf5d3887, 0xbf5fd707,
        0xbf6250da, 0xbf64a699, 0xbf66d908, 0xbf68e90e, 0xbf6ad7b1, 0xbf6ca611, 0xbf6e5562,
        0xbf6fe6e7, 0xbf715bef, 0xbf72b5d1, 0xbf73f5e6, 0xbf751d89, 0xbf762e13, 0xbf7728d7,
        0xbf780f20, 0xbf78e234, 0xbf79a34c, 0xbf7a5397, 0xbf7af439, 0xbf7b8648, 0xbf7c0ace,
        0xbf7c82c8, 0xbf7cef26, 0xbf7d50cb, 0xbf7da88e, 0xbf7df737, 0xbf7e3d86, 0xbf7e7c2a,
        0xbf7eb3cc, 0xbf7ee507, 0xbf7f106c, 0xbf7f3683, 0xbf7f57ca, 0xbf7f74b6, 0xbf7f8db6,
        0xbf7fa32e, 0xbf7fb57b, 0xbf7fc4f6, 0xbf7fd1ed, 0xbf7fdcad, 0xbf7fe579, 0xbf7fec90,
        0xbf7ff22e, 0xbf7ff688, 0xbf7ff9d0, 0xbf7ffc32, 0xbf7ffdda, 0xbf7ffeed, 0xbf7fff8f,
        0xbf7fffdf, 0xbf7ffffc,
    ];
    let mut w = [0.0f32; 128];
    let mut i = 0;
    while i < 128 {
        w[i] = f32::from_bits(BITS[i]);
        i += 1;
    }
    w
};

/// Streams of an AFS2 archive (`.awb`): the subkey and each stream's byte range, in archive order.
#[must_use]
pub fn afs2_streams(bytes: &[u8]) -> Option<(u16, Vec<std::ops::Range<usize>>)> {
    if bytes.get(..4)? != b"AFS2" {
        return None;
    }
    let offset_size = usize::from(*bytes.get(afs2::OFFSET_WIDTH)?);
    let id_size = usize::from(*bytes.get(afs2::ID_WIDTH)?);
    let count = u32::from_le_bytes(bytes.get(afs2::STREAM_COUNT)?.try_into().ok()?) as usize;
    let align = usize::from(u16::from_le_bytes(bytes.get(afs2::ALIGNMENT)?.try_into().ok()?)).max(1);
    let subkey = u16::from_le_bytes(bytes.get(afs2::SUBKEY)?.try_into().ok()?);
    if !(1..=afs2::MAXIMUM_OFFSET_WIDTH).contains(&offset_size) {
        return None;
    }
    let offset_position = afs2::HEADER_SIZE.checked_add(count.checked_mul(id_size)?)?;
    let read = |i: usize| -> Option<usize> {
        let p = offset_position + i * offset_size;
        let raw = bytes.get(p..p + offset_size)?;
        Some(
            raw.iter()
                .rev()
                .fold(0usize, |v, &b| (v << 8) | usize::from(b)),
        )
    };
    let mut streams = Vec::with_capacity(count);
    for i in 0..count {
        let start = read(i)?.div_ceil(align) * align;
        let end = read(i + 1)?.min(bytes.len());
        if start >= end {
            return None;
        }
        streams.push(start..end);
    }
    Some((subkey, streams))
}

/// Fully decoded PCM with the game's trimming applied.
#[derive(Debug, Clone)]
pub struct HcaPcm {
    /// Interleaved samples.
    pub samples: Vec<f32>,
    pub channels: usize,
    pub sample_rate: u32,
    /// Loop region in trimmed frames, `start..end`.
    pub looping: Option<(usize, usize)>,
}

/// An HCA stream read in output frames, with the encoder delay, padding and loop tail trimmed:
/// playback starts at `encoder_delay` and ends at `frames * 1024 - encoder_padding`, or at the
/// loop end `(end_frame + 1) * 1024 - end_padding` when the header has a `loop` chunk.
pub struct HcaStream {
    data: Vec<u8>,
    decoder: HcaDecoder,
    /// Raw sample index of the first and one-past-last output frames.
    start: u64,
    end: u64,
    looping: Option<(u64, u64)>,
    /// Raw sample index of the next output frame.
    position: u64,
    /// Next HCA frame to decode.
    next_frame: u32,
    pcm: Vec<f32>,
    /// Raw sample index of `pcm[0]`.
    pcm_at: u64,
    pcm_valid: bool,
}

impl fmt::Debug for HcaStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HcaStream")
            .field("header", &self.decoder.header)
            .field("pos", &self.position)
            .finish_non_exhaustive()
    }
}

impl HcaStream {
    /// Opens a raw HCA stream (`subkey` 0 outside an AWB).
    ///
    /// # Errors
    /// Fails when the header is invalid or the data is shorter than its frames.
    pub fn new(data: Vec<u8>, key: u64, subkey: u16) -> Result<Self, HcaError> {
        let decoder = HcaDecoder::new(&data, key, subkey)?;
        let h = &decoder.header;
        let need = h.header_size + h.frame_size * h.frame_count as usize;
        if data.len() < need {
            return Err(HcaError::Truncated);
        }
        let raw = u64::from(h.frame_count) * FRAME_SAMPLES as u64;
        let start = u64::from(h.encoder_delay).min(raw);
        let (end, looping) = match h.looping {
            Some(l) => {
                let ls = (u64::from(l.start_frame) * FRAME_SAMPLES as u64
                    + u64::from(l.start_delay))
                .max(start);
                let le = ((u64::from(l.end_frame) + 1) * FRAME_SAMPLES as u64)
                    .saturating_sub(u64::from(l.end_padding))
                    .clamp(start, raw);
                (le, Some((ls.min(le), le)))
            }
            None => (
                raw.saturating_sub(u64::from(h.encoder_padding)).max(start),
                None,
            ),
        };
        let pcm = vec![0.0; FRAME_SAMPLES * h.channels];
        let mut s = Self {
            data,
            decoder,
            start,
            end,
            looping,
            position: start,
            next_frame: 0,
            pcm,
            pcm_at: 0,
            pcm_valid: false,
        };
        s.seek(0);
        Ok(s)
    }

    /// Opens stream `index` of an AFS2 archive, or `bytes` itself when it is a bare HCA file.
    ///
    /// # Errors
    /// Fails when the archive or the selected stream is invalid.
    pub fn open(bytes: Vec<u8>, index: usize, key: u64) -> Result<Self, HcaError> {
        if bytes.starts_with(b"AFS2") {
            let (subkey, streams) = afs2_streams(&bytes).ok_or(HcaError::BadHeader("AFS2"))?;
            let range = streams
                .get(index)
                .cloned()
                .ok_or(HcaError::BadHeader("AFS2 index"))?;
            return Self::new(bytes[range].to_vec(), key, subkey);
        }
        Self::new(bytes, key, 0)
    }

    #[must_use]
    pub fn header(&self) -> &HcaHeader {
        &self.decoder.header
    }

    #[must_use]
    pub fn channels(&self) -> usize {
        self.decoder.header.channels
    }

    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        self.decoder.header.sample_rate
    }

    /// Output length in frames.
    #[must_use]
    pub fn frames(&self) -> u64 {
        self.end - self.start
    }

    /// Loop region in output frames.
    #[must_use]
    pub fn looping(&self) -> Option<(u64, u64)> {
        self.looping.map(|(a, b)| (a - self.start, b - self.start))
    }

    /// Output frame index of the next frame `read` returns.
    #[must_use]
    pub fn position(&self) -> u64 {
        self.position - self.start
    }

    /// Moves to output frame `frame` (clamped to the end). The HCA frame before the target is
    /// decoded and discarded so the overlap is exact.
    pub fn seek(&mut self, frame: u64) {
        let raw = (self.start + frame).min(self.end);
        let f = (raw / FRAME_SAMPLES as u64) as u32;
        self.decoder.reset();
        self.pcm_valid = false;
        self.next_frame = f.saturating_sub(1);
        if f > 0 {
            let _ = self.decode_next();
            self.pcm_valid = false;
        }
        self.position = raw;
    }

    fn decode_next(&mut self) -> Result<(), HcaError> {
        let h = &self.decoder.header;
        let at = h.header_size + h.frame_size * self.next_frame as usize;
        let frame = self
            .data
            .get(at..at + h.frame_size)
            .ok_or(HcaError::Truncated)?;
        let frame_index = self.next_frame;
        // A bad frame plays as silence, as a CRI decoder skips it, and keeps the stream aligned.
        if self.decoder.decode_frame(frame, &mut self.pcm).is_err() {
            self.pcm.fill(0.0);
            self.decoder.reset();
        }
        self.pcm_at = u64::from(frame_index) * FRAME_SAMPLES as u64;
        self.pcm_valid = true;
        self.next_frame += 1;
        Ok(())
    }

    /// Fills `out` with interleaved samples and returns how many were written; fewer than
    /// `out.len()` only at the end. Allocation-free.
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.channels();
        let mut written = 0;
        while written + ch <= out.len() && self.position < self.end {
            if !self.pcm_valid || self.position >= self.pcm_at + FRAME_SAMPLES as u64 {
                let want = (self.position / FRAME_SAMPLES as u64) as u32;
                if self.next_frame != want {
                    self.decoder.reset();
                    self.next_frame = want.saturating_sub(1);
                    if want > 0 && self.decode_next().is_err() {
                        break;
                    }
                }
                if self.decode_next().is_err() {
                    break;
                }
            }
            let offset = (self.position - self.pcm_at) as usize;
            let available = (FRAME_SAMPLES - offset)
                .min((self.end - self.position) as usize)
                .min((out.len() - written) / ch);
            out[written..written + available * ch]
                .copy_from_slice(&self.pcm[offset * ch..(offset + available) * ch]);
            written += available * ch;
            self.position += available as u64;
        }
        written
    }

    /// Decodes the whole stream from the start.
    #[must_use]
    pub fn decode_all(mut self) -> HcaPcm {
        self.seek(0);
        let mut samples = vec![0.0; self.frames() as usize * self.channels()];
        let n = self.read(&mut samples);
        samples.truncate(n);
        HcaPcm {
            looping: self.looping().map(|(a, b)| (a as usize, b as usize)),
            channels: self.channels(),
            sample_rate: self.sample_rate(),
            samples,
        }
    }
}

impl lumina_audio::codec::PcmSource for HcaStream {
    fn channels(&self) -> usize {
        HcaStream::channels(self)
    }

    fn sample_rate(&self) -> u32 {
        HcaStream::sample_rate(self)
    }

    fn frames(&self) -> Option<u64> {
        Some(HcaStream::frames(self))
    }

    fn seek(&mut self, frame: u64) -> Result<(), lumina_audio::codec::CodecError> {
        HcaStream::seek(self, frame);
        Ok(())
    }

    fn read(&mut self, out: &mut [f32]) -> usize {
        HcaStream::read(self, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dct4_matches_direct_sum() {
        let mut x = [0f32; SUBFRAME_SAMPLES];
        for (i, v) in x.iter_mut().enumerate() {
            *v = ((i * 37 % 101) as f32 / 50.0) - 1.0;
        }
        let direct: Vec<f64> = (0..SUBFRAME_SAMPLES)
            .map(|k| {
                (0..SUBFRAME_SAMPLES)
                    .map(|n| {
                        f64::from(x[n])
                            * (std::f64::consts::PI / SUBFRAME_SAMPLES as f64
                                * (n as f64 + 0.5)
                                * (k as f64 + 0.5))
                                .cos()
                    })
                    .sum()
            })
            .map(|v: f64| -v / 8.0)
            .collect();
        let mut d = Dct4::new();
        d.run(&mut x);
        for k in 0..SUBFRAME_SAMPLES {
            assert!(
                (f64::from(x[k]) - direct[k]).abs() < 1e-5,
                "{k}: {} vs {}",
                x[k],
                direct[k]
            );
        }
    }

    #[test]
    fn window_is_power_complementary() {
        for i in 0..64 {
            let s = WINDOW[i] * WINDOW[i] + WINDOW[127 - i] * WINDOW[127 - i];
            assert!((s - 1.0).abs() < 1e-6);
        }
    }

    /// Checks the computed tables against the copies inside `chusanApp.exe` when it is present.
    #[test]
    #[expect(
        clippy::unreadable_literal,
        reason = "file offsets as printed by the disassembler"
    )]
    fn tables_match_chusan_app() {
        let Some(path) = std::env::var_os("CHUSAN_APP_EXE") else {
            return;
        };
        let executable = std::fs::read(path).expect("read chusanApp.exe");
        let f = |offset: usize, n: usize| -> Vec<u32> {
            executable[offset..offset + n * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&b| u32::from_le_bytes(b))
                .collect()
        };
        let bits = |t: &[f32]| t.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        assert_eq!(f(0x1613590, 64), bits(&*SCALING), "scaling");
        assert_eq!(f(0x1613690, 16), bits(&*RANGE), "range");
        assert_eq!(f(0x16124b0, 128), bits(&*CONVERSION), "conversion");
        assert_eq!(f(0x1612470, 16), bits(&INTENSITY), "intensity");
        assert_eq!(f(0x16121b0, 128), bits(&READ_VALUES), "values");
        assert_eq!(&executable[0x16123b0..0x1612430], &READ_BITS[..], "bits");
        assert_eq!(&executable[0x1612430..0x1612470], &INVERT[..64], "invert");
        assert_eq!(
            &executable[0x16121a0..0x16121b0],
            &MAX_BITS.map(|b| b as u8)[..],
            "max bits"
        );
        assert_eq!(f(0x16130c0, 128), bits(&WINDOW), "window");
    }
}
