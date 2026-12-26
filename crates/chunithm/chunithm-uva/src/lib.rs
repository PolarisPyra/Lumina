//! SEGA `CVU` (`.uvc`) animation parser for `.svo` 3D models.
//!
//! Decodes `uva::SceneProperty` (`YABX`) for frame count, quaternion mode, and track counts,
//! plus both unquantized 12-byte `f32` keyframe streams and quantized 8-byte `i16/32767`
//! keyframe streams for 11-channel skeletal/node transforms and UV-scroll tracks.

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    clippy::unreadable_literal,
    reason = "binary keyframe decoding and animation math use float casts, coordinate names, and data literals"
)]

use std::collections::HashMap;

use chunithm_yabukita::{YabxDatabase, YabxValue};

/// File tag at the start of a `.uvc` file.
const MAGIC: &[u8; 4] = b"CVU\0";

/// Offsets in the `CVU` file header.
mod header {
    /// Size of the embedded `YABX` database.
    pub const DATABASE_SIZE: usize = 0x88;
    /// File offset of the embedded `YABX` database.
    pub const DATABASE_OFFSET: usize = 0x8c;
    /// File offset of the keyframe data.
    pub const DATA_OFFSET: usize = 0x18c;
    pub const SIZE: usize = 0x190;
}

/// Clip length in frames when `uva::SceneProperty` gives none.
const DEFAULT_FRAME_COUNT: f32 = 300.0_f32;
/// Official SEGA `uva`/Stevia animation clock (`chusanApp.exe:0x0138bfcd` `60.0f / live_fps`
/// using `0x019e82bc`).
const FRAMES_PER_SECOND: f32 = 60.0;

/// Smallest keyframe data that is read, in bytes.
const MINIMUM_DATA_SIZE: usize = 0x100;
/// Offset of the string table in the keyframe data.
const STRING_TABLE_OFFSET: usize = 0x80;
/// The first block behind the string table starts at a multiple of this.
const BLOCK_ALIGNMENT: usize = 0x80;
/// Fills the gaps between the strings and the blocks.
const PADDING_BYTE: u8 = 0xaa;
/// Blocks and paddings are told apart in steps of this many bytes.
const PADDING_WORD_SIZE: usize = 4;
const PADDING_WORD: &[u8; 4] = b"\xaa\xaa\xaa\xaa";
/// First printable ASCII character (space).
const PRINTABLE_ASCII_START: u8 = 32;
/// The character behind the last printable ASCII one.
const PRINTABLE_ASCII_END: u8 = 127;
/// Each block starts with its `u32` record count.
const BLOCK_COUNT_SIZE: usize = 4;
/// Strings of one UV track: `(texture_name, slot_name ("UV0"/"UV1"/"Others"), material_name)`.
const STRINGS_PER_UV_TRACK: usize = 3;

/// One channel of a track: curve type, first key, key count.
mod channel_record {
    pub const START_INDEX: usize = 4;
    pub const KEY_COUNT: usize = 8;
    pub const SIZE: usize = 12;
}

/// A transform track: 11 [`channel_record`]s, then a 40-byte tail at `+132` with the default pose.
mod transform_track_record {
    /// Packed default quaternion, X and Y as `i16`.
    pub const DEFAULT_QUATERNION_XY: usize = 136;
    /// Packed default quaternion, Z and W as `i16`.
    pub const DEFAULT_QUATERNION_ZW: usize = 140;
    pub const DEFAULT_TRANSLATION_X: usize = 148;
    pub const DEFAULT_TRANSLATION_Y: usize = 152;
    pub const DEFAULT_TRANSLATION_Z: usize = 156;
    pub const DEFAULT_SCALE_X: usize = 160;
    pub const DEFAULT_SCALE_Y: usize = 164;
    pub const DEFAULT_SCALE_Z: usize = 168;
    pub const SIZE: usize = 172;
}

/// A UV offset track: 4 channels * 12B (the first two are U and V), then a 20B tail.
mod uv_track_record {
    pub const U_START_INDEX: usize = 4;
    pub const U_KEY_COUNT: usize = 8;
    pub const V_CURVE_TYPE: usize = 12;
    pub const V_START_INDEX: usize = 16;
    pub const V_KEY_COUNT: usize = 20;
    pub const SIZE: usize = 68;
}

/// An unquantized Hermite key: `f32` value, `f32` slope, `u16` frame, `u16` interpolation.
mod float_key_record {
    pub const SLOPE: usize = 4;
    pub const FRAME_AND_INTERPOLATION: usize = 8;
    pub const SIZE: usize = 12;
}
/// Interpolation of a float key that holds its value until the next key.
const INTERPOLATION_STEP: u32 = 2;

/// A quantized Hermite key: `f32` slope, then value, frame and step flag packed in a `u32`.
mod quantized_key_record {
    pub const PACKED_VALUE_AND_FRAME: usize = 4;
    pub const SIZE: usize = 8;
}
/// Frame of a quantized key, once shifted down.
const QUANTIZED_KEY_FRAME_MASK: u32 = 0x7fff;
/// Bit of a quantized key that holds its value until the next key.
const QUANTIZED_KEY_STEP_SHIFT: u32 = 31;

/// Size of one per-frame `f32` sample.
const DENSE_FLOAT_SIZE: usize = 4;
/// Size of one per-frame quantized `i16` sample.
const DENSE_QUANTIZED_SIZE: usize = 2;
/// The `i16` that stands for 1.0 in quantized values.
const QUANTIZED_ONE: f32 = 32767.0;

/// Curve types of a channel. The remaining one, `1`, reads quantized Hermite keys.
mod curve_type {
    pub const FLOAT_KEYS: u32 = 0;
    pub const DENSE_FLOATS: u32 = 2;
    pub const DENSE_QUANTIZED: u32 = 3;
}

/// Channels of a [`UvcTransformTrack`].
pub const TRANSFORM_CHANNEL_COUNT: usize = 11;

/// Indices of [`UvcTransformTrack::channels`].
mod channel {
    pub const TRANSLATION_X: usize = 0;
    pub const TRANSLATION_Y: usize = 1;
    pub const TRANSLATION_Z: usize = 2;
    pub const SCALE_X: usize = 3;
    pub const SCALE_Y: usize = 4;
    pub const SCALE_Z: usize = 5;
    /// Quaternion or Euler angles, by [`super::UvcAnimation::use_quaternion`].
    pub const ROTATION_X: usize = 6;
    pub const ROTATION_Y: usize = 7;
    pub const ROTATION_Z: usize = 8;
    /// Only used by quaternions.
    pub const ROTATION_W: usize = 9;
    pub const VISIBILITY: usize = 10;
}
/// A node is shown while its visibility channel is at least this.
const VISIBLE_THRESHOLD: f32 = 0.5;

/// Shortest curve segment in frames, against a division by zero.
const MINIMUM_SEGMENT_FRAMES: f32 = 1e-4;
/// A shorter quaternion becomes the identity.
const MINIMUM_QUATERNION_LENGTH_SQUARED: f32 = 1e-8;

/// One decoded animation keyframe `(frame, value, slope)`.
#[derive(Debug, Clone, Copy)]
pub struct UvcKey {
    pub frame: f32,
    pub value: f32,
    pub slope: f32,
    pub step: bool,
}

/// UV offset animation bound to a `(texture_name, slot_name, material_name)` triplet.
#[derive(Debug, Clone)]
pub struct UvcUvTrack {
    pub target_name: String,
    pub texture_name: String,
    pub slot_name: String,
    pub u_keys: Vec<UvcKey>,
    pub v_keys: Vec<UvcKey>,
}

/// 11-channel node/bone transform track (`T.xyz`, `S.xyz`, `Q.xyzw` or `R.xyz`, `Vis`).
#[derive(Debug, Clone)]
pub struct UvcTransformTrack {
    pub node_name: String,
    pub default_translation: [f32; 3],
    pub default_scale: [f32; 3],
    pub default_quaternion: [f32; 4],
    pub channels: [Vec<UvcKey>; TRANSFORM_CHANNEL_COUNT],
}

/// Sampled transform overrides for one `SvoNode` at a given timestamp.
#[derive(Debug, Clone, Copy)]
pub struct UvcNodeSample {
    pub translation: Option<[f32; 3]>,
    pub scale: Option<[f32; 3]>,
    pub rotation_quaternion: Option<[f32; 4]>,
    pub rotation_euler: Option<[f32; 3]>,
    pub visible: bool,
}

/// Parsed `.uvc` animation clip.
#[derive(Debug, Clone)]
pub struct UvcAnimation {
    pub name: String,
    pub frame_count: f32,
    /// `uva::SceneProperty._frameNumber` as stored (`0` without one): the length a
    /// `MomMotionSet` plays (`0x153e420`). The model's motion layer (`air::AnimNodeMotion`,
    /// `0x718040`) clamps its frame to `frame_number - 1`.
    pub frame_number: u32,
    pub use_quaternion: bool,
    pub uv_tracks: Vec<UvcUvTrack>,
    pub transform_tracks: Vec<UvcTransformTrack>,
    pub transform_node_names: Vec<String>,
    node_lookup: HashMap<String, usize>,
}

impl UvcAnimation {
    /// Parses a `CVU\0` `.uvc` blob.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < header::SIZE || &data[0..4] != MAGIC {
            return None;
        }
        let y_size = read_u32(data, header::DATABASE_SIZE) as usize;
        let y_offset = read_u32(data, header::DATABASE_OFFSET) as usize;
        let mut name = String::new();
        let mut frame_count = DEFAULT_FRAME_COUNT;
        let mut frame_number = 0_u32;
        let mut uv_count = 0usize;
        let mut translation_count = 0usize;
        let mut use_quaternion = true;

        if y_offset.checked_add(y_size).is_some_and(|e| e <= data.len())
            && let Some(yabx_database) = YabxDatabase::parse(&data[y_offset..y_offset + y_size])
        {
            name.clone_from(&yabx_database.root_name);
            if let Some(yabx_object) = yabx_database.by_class("uva::SceneProperty").next() {
                let fc = yabx_object.u32_field("_frameNumber");
                frame_number = fc;
                if fc > 1 {
                    frame_count = fc as f32;
                }
                uv_count = yabx_object.u32_field("_uvOffsetAnimationNumber") as usize;
                translation_count = yabx_object.u32_field("_transformAnimationNumber") as usize;
                if let Some(q) = yabx_object.get("_bQuaternion").and_then(YabxValue::as_u32) {
                    use_quaternion = q != 0;
                }
                let animation_name = yabx_object.string_field("_animationName");
                if !animation_name.is_empty() {
                    animation_name.clone_into(&mut name);
                }
            }
        }

        let doff = read_u32(data, header::DATA_OFFSET) as usize;
        let mut uv_tracks = Vec::new();
        let mut transform_tracks = Vec::new();
        let mut transform_node_names = Vec::new();
        let mut node_lookup = HashMap::new();

        if doff + MINIMUM_DATA_SIZE <= data.len() {
            // Read null-terminated ASCII strings starting at `doff + 0x80` until `0xaa` padding or non-ASCII.
            let mut p = doff + STRING_TABLE_OFFSET;
            let mut strings = Vec::new();
            while p < data.len() && data[p] != PADDING_BYTE {
                if data[p] == 0 {
                    p += 1;
                    continue;
                }
                if !(PRINTABLE_ASCII_START..PRINTABLE_ASCII_END).contains(&data[p]) {
                    break;
                }
                let start = p;
                while p < data.len() && data[p] != 0 && data[p] != PADDING_BYTE && (PRINTABLE_ASCII_START..PRINTABLE_ASCII_END).contains(&data[p]) {
                    p += 1;
                }
                if p > start {
                    strings.push(String::from_utf8_lossy(&data[start..p]).into_owned());
                }
                if p < data.len() && data[p] == 0 {
                    p += 1;
                }
            }

            // Collect all non-0xaa payload blocks after the string table.
            let blocks = collect_blocks(data, align_up(p, BLOCK_ALIGNMENT));

            // Classify keyframe blocks by exact record stride:
            // `12B` = unquantized f32 Hermite (`ct == 0`),
            // `8B`  = quantized i16 Hermite (`ct == 1`),
            // `4B`  = dense per-frame f32 samples (`ct == 2`, e.g. `chu_mark_number_countup_v10.uvc`),
            // `2B`  = dense per-frame quantized i16 samples (`ct == 3`, e.g. `ntt_dmg.uvc` spark flipbook).
            let mut f32_keys: Vec<UvcKey> = Vec::new();
            let mut q16_keys: Vec<UvcKey> = Vec::new();
            let mut dense_f32_keys: Vec<f32> = Vec::new();
            let mut dense_i16_keys: Vec<f32> = Vec::new();
            let mut track_block: Option<(usize, usize, usize)> = None; // (off, count, stride)

            for (bi, &(start, block_length)) in blocks.iter().enumerate() {
                if block_length < BLOCK_COUNT_SIZE || start + block_length > data.len() {
                    continue;
                }
                let count = read_u32(data, start) as usize;
                if count == 0 {
                    continue;
                }
                let payload = block_length - BLOCK_COUNT_SIZE;
                if bi == 0 && (payload == count * transform_track_record::SIZE || payload == count * uv_track_record::SIZE) {
                    track_block = Some((start, count, payload / count));
                } else if payload == count * float_key_record::SIZE && f32_keys.is_empty() {
                    f32_keys = decode_f32_keys(data, start + BLOCK_COUNT_SIZE, count);
                } else if payload == count * quantized_key_record::SIZE && q16_keys.is_empty() {
                    q16_keys = decode_q16_keys(data, start + BLOCK_COUNT_SIZE, count);
                } else if payload == count * DENSE_FLOAT_SIZE && dense_f32_keys.is_empty() {
                    dense_f32_keys = decode_dense_f32(data, start + BLOCK_COUNT_SIZE, count);
                } else if payload == count * DENSE_QUANTIZED_SIZE && dense_i16_keys.is_empty() {
                    dense_i16_keys = decode_dense_i16(data, start + BLOCK_COUNT_SIZE, count);
                }
            }

            if let Some((start, count, transform_track_record::SIZE)) = track_block {
                transform_node_names.clone_from(&strings);
                transform_tracks.reserve(count);
                for ti in 0..count {
                    let track_offset = start + BLOCK_COUNT_SIZE + ti * transform_track_record::SIZE;
                    let node_name = strings.get(ti).cloned().unwrap_or_default();
                    let channels: [Vec<UvcKey>; TRANSFORM_CHANNEL_COUNT] = std::array::from_fn(|c| {
                        let ct = read_u32(data, track_offset + c * channel_record::SIZE);
                        let start_index = read_u32(data, track_offset + c * channel_record::SIZE + channel_record::START_INDEX) as usize;
                        let key_count = read_u32(data, track_offset + c * channel_record::SIZE + channel_record::KEY_COUNT) as usize;
                        slice_keys(
                            ct,
                            start_index,
                            key_count,
                            &f32_keys,
                            &q16_keys,
                            &dense_f32_keys,
                            &dense_i16_keys,
                        )
                    });

                    // 40-byte tail at `+132`: packed default quat at `+136/+140`, trans at `+148..+160`, scale at `+160..+172`.
                    let packed_quaternion_xy = read_u32(data, track_offset + transform_track_record::DEFAULT_QUATERNION_XY);
                    let packed_quaternion_zw = read_u32(data, track_offset + transform_track_record::DEFAULT_QUATERNION_ZW);
                    let default_quaternion = normalize_quaternion([
                        f32::from((packed_quaternion_xy & 0xffff) as i16) / QUANTIZED_ONE,
                        f32::from(((packed_quaternion_xy >> 16) & 0xffff) as i16) / QUANTIZED_ONE,
                        f32::from((packed_quaternion_zw & 0xffff) as i16) / QUANTIZED_ONE,
                        f32::from(((packed_quaternion_zw >> 16) & 0xffff) as i16) / QUANTIZED_ONE,
                    ]);
                    let default_translation = [
                        finite_or(read_f32(data, track_offset + transform_track_record::DEFAULT_TRANSLATION_X), 0.0),
                        finite_or(read_f32(data, track_offset + transform_track_record::DEFAULT_TRANSLATION_Y), 0.0),
                        finite_or(read_f32(data, track_offset + transform_track_record::DEFAULT_TRANSLATION_Z), 0.0),
                    ];
                    let default_scale = [
                        finite_or(read_f32(data, track_offset + transform_track_record::DEFAULT_SCALE_X), 1.0),
                        finite_or(read_f32(data, track_offset + transform_track_record::DEFAULT_SCALE_Y), 1.0),
                        finite_or(read_f32(data, track_offset + transform_track_record::DEFAULT_SCALE_Z), 1.0),
                    ];

                    if !node_name.is_empty() {
                        node_lookup.insert(node_name.clone(), transform_tracks.len());
                    }
                    transform_tracks.push(UvcTransformTrack {
                        node_name,
                        default_translation,
                        default_scale,
                        default_quaternion,
                        channels,
                    });
                }
            } else if let Some((start, count, uv_track_record::SIZE)) = track_block {
                // UV offset animation tracks (`68B` stride: 4 channels * 12B + 20B tail).
                // Each track owns a 3-string triplet in the string table:
                // `(texture_name, slot_name ("UV0"/"UV1"/"Others"), material_name)`.
                let track_count = count.max(uv_count).min(count);
                let has_triplets = strings.len() >= track_count * STRINGS_PER_UV_TRACK;
                for ti in 0..track_count {
                    let track_offset = start + BLOCK_COUNT_SIZE + ti * uv_track_record::SIZE;
                    let u_ct = read_u32(data, track_offset);
                    let u_start = read_u32(data, track_offset + uv_track_record::U_START_INDEX) as usize;
                    let u_count = read_u32(data, track_offset + uv_track_record::U_KEY_COUNT) as usize;
                    let v_ct = read_u32(data, track_offset + uv_track_record::V_CURVE_TYPE);
                    let v_start = read_u32(data, track_offset + uv_track_record::V_START_INDEX) as usize;
                    let v_count = read_u32(data, track_offset + uv_track_record::V_KEY_COUNT) as usize;

                    let (texture_name, slot_name, target_name) = if has_triplets {
                        (
                            strings[ti * STRINGS_PER_UV_TRACK].clone(),
                            strings[ti * STRINGS_PER_UV_TRACK + 1].clone(),
                            strings[ti * STRINGS_PER_UV_TRACK + 2].clone(),
                        )
                    } else {
                        (
                            String::new(),
                            "UV0".to_string(),
                            strings
                                .get(ti)
                                .cloned()
                                .or_else(|| strings.first().cloned())
                                .unwrap_or_default(),
                        )
                    };
                    uv_tracks.push(UvcUvTrack {
                        target_name,
                        texture_name,
                        slot_name,
                        u_keys: slice_keys(
                            u_ct,
                            u_start,
                            u_count,
                            &f32_keys,
                            &q16_keys,
                            &dense_f32_keys,
                            &dense_i16_keys,
                        ),
                        v_keys: slice_keys(
                            v_ct,
                            v_start,
                            v_count,
                            &f32_keys,
                            &q16_keys,
                            &dense_f32_keys,
                            &dense_i16_keys,
                        ),
                    });
                }
            } else if translation_count > 0 {
                transform_node_names = strings;
            }
        }

        Some(Self {
            name,
            frame_count: frame_count.max(1.0),
            frame_number,
            use_quaternion,
            uv_tracks,
            transform_tracks,
            transform_node_names,
            node_lookup,
        })
    }

    /// Evaluates UV scrolling offset `(du, dv)` for `material_name` or `texture_name` at `time_seconds`.
    ///
    /// Official SEGA `uva`/Stevia animation clock is 60 frames/sec (`chusanApp.exe:0x0138bfcd`
    /// `60.0f / live_fps` using `0x019e82bc`, with `uva::SceneProperty` storing only `_frameNumber`).
    #[must_use]
    pub fn sample_uv_offset(&self, material_name: &str, texture_name: &str, time_seconds: f32) -> [f32; 2] {
        self.sample_uv_offset_at_frame(material_name, texture_name, (time_seconds * FRAMES_PER_SECOND).rem_euclid(self.frame_count))
    }

    /// A clip with no tracks, `frame_number` frames long.
    #[doc(hidden)]
    #[must_use]
    pub fn for_test(frame_number: u32) -> Self {
        Self {
            name: String::new(),
            frame_count: (frame_number as f32).max(1.0),
            frame_number,
            use_quaternion: false,
            uv_tracks: Vec::new(),
            transform_tracks: Vec::new(),
            transform_node_names: Vec::new(),
            node_lookup: HashMap::new(),
        }
    }

    /// The frame `air::AnimNodeMotion` samples for clock `time` (`0x718270`): `time` above
    /// the last frame (`frame_number - 1`, `0x718040`) is the last frame, else `max(time, 0)`.
    #[must_use]
    pub fn layer_frame(&self, time: f32) -> f32 {
        let last = self.frame_number as f32 - 1.0;
        if time > last { last } else { time.max(0.0) }
    }

    /// [`Self::sample_uv_offset`] at an exact `frame`.
    #[must_use]
    pub fn sample_uv_offset_at_frame(&self, material_name: &str, texture_name: &str, frame: f32) -> [f32; 2] {
        if self.uv_tracks.is_empty() {
            return [0.0, 0.0];
        }
        let find_prefer_uv0 = |prediction: &dyn Fn(&UvcUvTrack) -> bool| -> Option<&UvcUvTrack> {
            self.uv_tracks
                .iter()
                .find(|t| prediction(t) && t.slot_name == "UV0")
                .or_else(|| self.uv_tracks.iter().find(|t| prediction(t)))
        };
        let track = (!material_name.is_empty())
            .then(|| find_prefer_uv0(&|t| t.target_name == material_name))
            .flatten()
            .or_else(|| {
                (!texture_name.is_empty())
                    .then(|| find_prefer_uv0(&|t| t.texture_name == texture_name || t.target_name == texture_name))
                    .flatten()
            })
            .or_else(|| {
                if texture_name.starts_with("ntt_airupadd_") || texture_name.starts_with("ntt_airdwadd_") {
                    find_prefer_uv0(&|t| t.texture_name.starts_with("ntt_airupadd_"))
                } else if texture_name.starts_with("ntt_airup_") || texture_name.starts_with("ntt_airdw_") {
                    find_prefer_uv0(&|t| t.texture_name.starts_with("ntt_airup_"))
                } else {
                    None
                }
            });
        let Some(t) = track else {
            return [0.0, 0.0];
        };
        [evaluate_curve(&t.u_keys, frame, 0.0), evaluate_curve(&t.v_keys, frame, 0.0)]
    }

    /// Evaluates looping transform overrides for `node_name` at `time_seconds` (60 fps clock).
    /// Returns `None` if `node_name` has no track in this clip.
    #[must_use]
    pub fn sample_node_transform(&self, node_name: &str, time_seconds: f32) -> Option<UvcNodeSample> {
        let frame = (time_seconds * FRAMES_PER_SECOND).rem_euclid(self.frame_count);
        self.sample_node_transform_at_frame(node_name, frame)
    }

    /// Evaluates non-looping (one-shot) transform overrides for `node_name` at `time_seconds` (60 fps),
    /// clamping `frame` to `[0.0, frame_count - 1.0]`.
    #[must_use]
    pub fn sample_node_transform_clamped(&self, node_name: &str, time_seconds: f32) -> Option<UvcNodeSample> {
        let max_frame = (self.frame_count - 1.0).max(0.0);
        let frame = (time_seconds * FRAMES_PER_SECOND).clamp(0.0, max_frame);
        self.sample_node_transform_at_frame(node_name, frame)
    }

    /// Evaluates transform overrides for `node_name` at an exact 60 fps `frame` index.
    #[must_use]
    pub fn sample_node_transform_at_frame(&self, node_name: &str, frame: f32) -> Option<UvcNodeSample> {
        let &index = self.node_lookup.get(node_name)?;
        let track = &self.transform_tracks[index];

        // A node that has a track takes its whole pose from the clip: channels without keys
        // hold the track's default value (e.g. `b_closs_02` in `st_00012_obj` sits higher and
        // at 0.75 scale in the clip than in the `.svo` bind pose).
        let translation = Some({
            [
                evaluate_curve(&track.channels[channel::TRANSLATION_X], frame, track.default_translation[0]),
                evaluate_curve(&track.channels[channel::TRANSLATION_Y], frame, track.default_translation[1]),
                evaluate_curve(&track.channels[channel::TRANSLATION_Z], frame, track.default_translation[2]),
            ]
        });

        let scale = Some({
            [
                evaluate_curve(&track.channels[channel::SCALE_X], frame, track.default_scale[0]),
                evaluate_curve(&track.channels[channel::SCALE_Y], frame, track.default_scale[1]),
                evaluate_curve(&track.channels[channel::SCALE_Z], frame, track.default_scale[2]),
            ]
        });

        let has_r = !track.channels[channel::ROTATION_X].is_empty()
            || !track.channels[channel::ROTATION_Y].is_empty()
            || !track.channels[channel::ROTATION_Z].is_empty()
            || !track.channels[channel::ROTATION_W].is_empty();
        let (rotation_quaternion, rotation_euler) = if self.use_quaternion {
            // `chusanApp.exe:0x00e92250`: evaluate quaternion channels at integer frames
            // `f0 = floor(frame)` and `f1 = (frame + 1 >= frame_number) ? 0 : f0 + 1`, SLERP
            // across fractional frames, and canonicalize to `w >= 0`.
            let eval_quat_at = |at_frame: f32| {
                normalize_quaternion([
                    evaluate_curve(&track.channels[channel::ROTATION_X], at_frame, track.default_quaternion[0]),
                    evaluate_curve(&track.channels[channel::ROTATION_Y], at_frame, track.default_quaternion[1]),
                    evaluate_curve(&track.channels[channel::ROTATION_Z], at_frame, track.default_quaternion[2]),
                    evaluate_curve(&track.channels[channel::ROTATION_W], at_frame, track.default_quaternion[3]),
                ])
            };
            let q = if has_r {
                let f0 = frame.floor();
                let frac = frame - f0;
                let q0 = eval_quat_at(f0);
                let interpolated = if frac > QUATERNION_SLERP_EPSILON {
                    let f1 = if frame + 1.0 >= self.frame_number as f32 { 0.0 } else { f0 + 1.0 };
                    let q1 = eval_quat_at(f1);
                    slerp_quaternion(q0, q1, frac)
                } else {
                    q0
                };
                canonicalize_quaternion(interpolated)
            } else {
                canonicalize_quaternion(normalize_quaternion(track.default_quaternion))
            };
            (Some(q), None)
        } else {
            let r = [
                evaluate_curve(&track.channels[channel::ROTATION_X], frame, 0.0),
                evaluate_curve(&track.channels[channel::ROTATION_Y], frame, 0.0),
                evaluate_curve(&track.channels[channel::ROTATION_Z], frame, 0.0),
            ];
            (None, has_r.then_some(r))
        };

        // `chusanApp.exe:0x00718270`: visibility samples `floor(frame)` with strict `val > 0.5`.
        let visible = if track.channels[channel::VISIBILITY].is_empty() {
            true
        } else {
            evaluate_curve(&track.channels[channel::VISIBILITY], frame.floor(), 1.0) > VISIBLE_THRESHOLD
        };

        Some(UvcNodeSample {
            translation,
            scale,
            rotation_quaternion,
            rotation_euler,
            visible,
        })
    }
}

fn collect_blocks(data: &[u8], start: usize) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    let mut current = start;
    while current + PADDING_WORD_SIZE <= data.len() {
        while current + PADDING_WORD_SIZE <= data.len() && data[current] == PADDING_BYTE {
            current += PADDING_WORD_SIZE;
        }
        if current + PADDING_WORD_SIZE > data.len() {
            break;
        }
        let start = current;
        while current + PADDING_WORD_SIZE <= data.len() && &data[current..current + PADDING_WORD_SIZE] != PADDING_WORD {
            current += PADDING_WORD_SIZE;
        }
        if current > start {
            blocks.push((start, current - start));
        }
    }
    blocks
}

fn decode_f32_keys(data: &[u8], start: usize, count: usize) -> Vec<UvcKey> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * float_key_record::SIZE;
        if o + float_key_record::SIZE > data.len() {
            break;
        }
        let value = finite_or(read_f32(data, o), 0.0);
        let slope = finite_or(read_f32(data, o + float_key_record::SLOPE), 0.0);
        let frame_flags = read_u32(data, o + float_key_record::FRAME_AND_INTERPOLATION);
        let frame = f32::from((frame_flags & 0xffff) as u16);
        let step = (frame_flags >> 16) == INTERPOLATION_STEP;
        out.push(UvcKey { frame, value, slope, step });
    }
    out
}

fn decode_q16_keys(data: &[u8], start: usize, count: usize) -> Vec<UvcKey> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * quantized_key_record::SIZE;
        if o + quantized_key_record::SIZE > data.len() {
            break;
        }
        let slope = finite_or(read_f32(data, o), 0.0);
        let packed = read_u32(data, o + quantized_key_record::PACKED_VALUE_AND_FRAME);
        let step = (packed >> QUANTIZED_KEY_STEP_SHIFT) != 0;
        let frame = f32::from(((packed >> 16) & QUANTIZED_KEY_FRAME_MASK) as u16);
        let value = f32::from((packed & 0xffff) as i16) / QUANTIZED_ONE;
        out.push(UvcKey { frame, value, slope, step });
    }
    out
}

fn decode_dense_f32(data: &[u8], start: usize, count: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * DENSE_FLOAT_SIZE;
        if o + DENSE_FLOAT_SIZE > data.len() {
            break;
        }
        out.push(finite_or(read_f32(data, o), 0.0));
    }
    out
}

fn decode_dense_i16(data: &[u8], start: usize, count: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * DENSE_QUANTIZED_SIZE;
        if o + DENSE_QUANTIZED_SIZE > data.len() {
            break;
        }
        let raw = i16::from_le_bytes([data[o], data[o + 1]]);
        out.push(f32::from(raw) / QUANTIZED_ONE);
    }
    out
}

fn slice_keys(
    ct: u32,
    start_index: usize,
    key_count: usize,
    f32_keys: &[UvcKey],
    q16_keys: &[UvcKey],
    dense_f32_keys: &[f32],
    dense_i16_keys: &[f32],
) -> Vec<UvcKey> {
    if key_count == 0 {
        return Vec::new();
    }
    if ct == curve_type::DENSE_FLOATS {
        let end = start_index.saturating_add(key_count).min(dense_f32_keys.len());
        if start_index >= end {
            return Vec::new();
        }
        let slice = &dense_f32_keys[start_index..end];
        let mut out = Vec::with_capacity(slice.len());
        for (i, &value) in slice.iter().enumerate() {
            let slope = if slice.len() <= 1 {
                0.0
            } else if i == 0 {
                slice[1] - value
            } else if i + 1 == slice.len() {
                value - slice[i - 1]
            } else {
                0.5 * (slice[i + 1] - slice[i - 1])
            };
            out.push(UvcKey {
                frame: i as f32,
                value,
                slope,
                step: false,
            });
        }
        return out;
    }
    if ct == curve_type::DENSE_QUANTIZED {
        let end = start_index.saturating_add(key_count).min(dense_i16_keys.len());
        if start_index >= end {
            return Vec::new();
        }
        return dense_i16_keys[start_index..end]
            .iter()
            .enumerate()
            .map(|(i, &value)| UvcKey {
                frame: i as f32,
                value,
                slope: 0.0,
                step: true,
            })
            .collect();
    }
    let source = if ct == curve_type::FLOAT_KEYS { f32_keys } else { q16_keys };
    let end = start_index.saturating_add(key_count);
    if end <= source.len() {
        source[start_index..end].to_vec()
    } else if start_index < source.len() {
        source[start_index..].to_vec()
    } else {
        Vec::new()
    }
}

fn evaluate_curve(keys: &[UvcKey], frame: f32, default_value: f32) -> f32 {
    if keys.is_empty() {
        return default_value;
    }
    if keys.len() == 1 || frame <= keys[0].frame {
        return keys[0].value;
    }
    let last = keys[keys.len() - 1];
    if frame >= last.frame {
        return last.value;
    }
    // Binary search for the segment containing `frame`.
    let index = keys.partition_point(|k| k.frame <= frame);
    let k0 = keys[index.saturating_sub(1)];
    if k0.step {
        return k0.value;
    }
    let k1 = keys[index.min(keys.len() - 1)];
    let delta_time = (k1.frame - k0.frame).max(MINIMUM_SEGMENT_FRAMES);
    let t = ((frame - k0.frame) / delta_time).clamp(0.0, 1.0);
    // Cubic Hermite interpolation using per-frame tangent slopes.
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    let value = h00 * k0.value + h10 * (k0.slope * delta_time) + h01 * k1.value + h11 * (k1.slope * delta_time);
    if value.is_finite() {
        value
    } else {
        k0.value + (k1.value - k0.value) * t
    }
}

/// Fractional frame threshold above which `0x00e92250` SLERPs between integer frames.
const QUATERNION_SLERP_EPSILON: f32 = 1e-6;
/// Dot-product threshold above which SLERP falls back to normalized linear interpolation.
const SLERP_LINEAR_DOT_THRESHOLD: f32 = 0.9995;

fn canonicalize_quaternion(q: [f32; 4]) -> [f32; 4] {
    if q[3] < 0.0 {
        [-q[0], -q[1], -q[2], -q[3]]
    } else {
        q
    }
}

fn slerp_quaternion(q0: [f32; 4], mut q1: [f32; 4], t: f32) -> [f32; 4] {
    let mut dot = q0[0] * q1[0] + q0[1] * q1[1] + q0[2] * q1[2] + q0[3] * q1[3];
    if dot < 0.0 {
        dot = -dot;
        q1 = [-q1[0], -q1[1], -q1[2], -q1[3]];
    }
    if dot > SLERP_LINEAR_DOT_THRESHOLD {
        return normalize_quaternion([
            q0[0] + (q1[0] - q0[0]) * t,
            q0[1] + (q1[1] - q0[1]) * t,
            q0[2] + (q1[2] - q0[2]) * t,
            q0[3] + (q1[3] - q0[3]) * t,
        ]);
    }
    let theta_0 = dot.clamp(-1.0, 1.0).acos();
    let sin_theta_0 = theta_0.sin();
    let theta = theta_0 * t;
    let s0 = (theta_0 - theta).sin() / sin_theta_0;
    let s1 = theta.sin() / sin_theta_0;
    normalize_quaternion([
        q0[0] * s0 + q1[0] * s1,
        q0[1] * s0 + q1[1] * s1,
        q0[2] * s0 + q1[2] * s1,
        q0[3] * s0 + q1[3] * s1,
    ])
}

fn normalize_quaternion(q: [f32; 4]) -> [f32; 4] {
    let length_squared = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    if length_squared < MINIMUM_QUATERNION_LENGTH_SQUARED || !length_squared.is_finite() {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        let inverse = length_squared.sqrt().recip();
        [q[0] * inverse, q[1] * inverse, q[2] * inverse, q[3] * inverse]
    }
}

#[inline]
fn finite_or(v: f32, fallback: f32) -> f32 {
    if v.is_finite() { v } else { fallback }
}

#[inline]
const fn align_up(v: usize, align: usize) -> usize {
    (v + align - 1) & !(align - 1)
}

#[inline]
fn read_u32(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

#[inline]
fn read_f32(data: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

#[cfg(test)]
mod tests {
    use super::{
        TRANSFORM_CHANNEL_COUNT, UvcAnimation, UvcKey, UvcTransformTrack, channel,
    };
    use std::collections::HashMap;

    #[test]
    fn quaternion_uses_integer_frame_slerp_and_strict_visibility() {
        // Frame 0: identity `(0, 0, 0, 1)`; Frame 1: antipodal 90 deg around Y `-(0, sin45, 0, cos45)`.
        // Componentwise interpolation across antipodal quats collapses toward zero, whereas
        // `0x00e92250` integer-frame SLERP takes the shortest arc to 45 deg (`sin 22.5, cos 22.5`).
        let s45 = std::f32::consts::FRAC_1_SQRT_2;
        let mut channels: [Vec<UvcKey>; TRANSFORM_CHANNEL_COUNT] = std::array::from_fn(|_| Vec::new());
        channels[channel::ROTATION_X] = vec![
            UvcKey { frame: 0.0, value: 0.0, slope: 0.0, step: false },
            UvcKey { frame: 1.0, value: 0.0, slope: 0.0, step: false },
        ];
        channels[channel::ROTATION_Y] = vec![
            UvcKey { frame: 0.0, value: 0.0, slope: 0.0, step: false },
            UvcKey { frame: 1.0, value: -s45, slope: 0.0, step: false },
        ];
        channels[channel::ROTATION_Z] = vec![
            UvcKey { frame: 0.0, value: 0.0, slope: 0.0, step: false },
            UvcKey { frame: 1.0, value: 0.0, slope: 0.0, step: false },
        ];
        channels[channel::ROTATION_W] = vec![
            UvcKey { frame: 0.0, value: 1.0, slope: 0.0, step: false },
            UvcKey { frame: 1.0, value: -s45, slope: 0.0, step: false },
        ];
        channels[channel::VISIBILITY] = vec![
            UvcKey { frame: 0.0, value: 0.5, slope: 0.0, step: false },
            UvcKey { frame: 1.0, value: 1.0, slope: 0.0, step: false },
        ];
        let mut node_lookup = HashMap::new();
        node_lookup.insert(String::from("bone0"), 0);
        let clip = UvcAnimation {
            name: String::from("test"),
            frame_count: 2.0,
            frame_number: 2,
            use_quaternion: true,
            uv_tracks: Vec::new(),
            transform_tracks: vec![UvcTransformTrack {
                node_name: String::from("bone0"),
                default_translation: [0.0; 3],
                default_scale: [1.0; 3],
                default_quaternion: [0.0, 0.0, 0.0, 1.0],
                channels,
            }],
            transform_node_names: vec![String::from("bone0")],
            node_lookup,
        };

        let sample = clip.sample_node_transform_at_frame("bone0", 0.5).unwrap();
        let q = sample.rotation_quaternion.unwrap();
        let expected_y = (std::f32::consts::FRAC_PI_8).sin();
        let expected_w = (std::f32::consts::FRAC_PI_8).cos();
        assert!((q[1] - expected_y).abs() < 1e-4, "expected y={expected_y}, got {q:?}");
        assert!((q[3] - expected_w).abs() < 1e-4, "expected w={expected_w}, got {q:?}");
        assert!(!sample.visible, "visibility at floor(0.5)=0 is 0.5, which is not strictly > 0.5");

        let sample1 = clip.sample_node_transform_at_frame("bone0", 1.0).unwrap();
        assert!(sample1.visible, "visibility at frame 1 is 1.0 > 0.5");
        let q1 = sample1.rotation_quaternion.unwrap();
        assert!(q1[3] >= 0.0, "canonicalized quaternion must have w >= 0");
    }
}
