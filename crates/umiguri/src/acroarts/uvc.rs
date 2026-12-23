//! SEGA `CVU` (`.uvc`) animation parser for `.svo` 3D models.
//!
//! Decodes `uva::SceneProperty` (`YABX`) for frame count, quaternion mode, and track counts,
//! plus both unquantized 12-byte `f32` keyframe streams and quantized 8-byte `i16/32767`
//! keyframe streams for 11-channel skeletal/node transforms and UV-scroll tracks.

use std::collections::HashMap;

use crate::acroarts::yabx::YabxDb;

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
    pub default_quat: [f32; 4],
    pub channels: [Vec<UvcKey>; 11],
}

/// Sampled transform overrides for one `SvoNode` at a given timestamp.
#[derive(Debug, Clone, Copy)]
pub struct UvcNodeSample {
    pub translation: Option<[f32; 3]>,
    pub scale: Option<[f32; 3]>,
    pub rotation_quat: Option<[f32; 4]>,
    pub rotation_euler: Option<[f32; 3]>,
    pub visible: bool,
}

/// Parsed `.uvc` animation clip.
#[derive(Debug, Clone)]
pub struct UvcAnim {
    pub name: String,
    pub frame_count: f32,
    pub use_quaternion: bool,
    pub uv_tracks: Vec<UvcUvTrack>,
    pub transform_tracks: Vec<UvcTransformTrack>,
    pub transform_node_names: Vec<String>,
    node_lookup: HashMap<String, usize>,
}

impl UvcAnim {
    /// Parses a `CVU\0` `.uvc` blob.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 0x190 || &data[0..4] != b"CVU\0" {
            return None;
        }
        let ysz = read_u32(data, 0x88) as usize;
        let yoff = read_u32(data, 0x8c) as usize;
        let mut name = String::new();
        let mut frame_count = 300.0_f32;
        let mut uv_count = 0usize;
        let mut trans_count = 0usize;
        let mut use_quaternion = true;

        if yoff.checked_add(ysz).is_some_and(|e| e <= data.len())
            && let Some(db) = YabxDb::parse(&data[yoff..yoff + ysz])
        {
            name.clone_from(&db.root_name);
            if let Some(sp) = db.by_class("uva::SceneProperty").next() {
                let fc = sp.u32_field("_frameNumber");
                if fc > 1 {
                    frame_count = fc as f32;
                }
                uv_count = sp.u32_field("_uvOffsetAnimationNumber") as usize;
                trans_count = sp.u32_field("_transformAnimationNumber") as usize;
                if let Some(q) = sp.get("_bQuaternion").and_then(super::yabx::YabxValue::as_u32) {
                    use_quaternion = q != 0;
                }
                let anim_name = sp.str_field("_animationName");
                if !anim_name.is_empty() {
                    anim_name.clone_into(&mut name);
                }
            }
        }

        let doff = read_u32(data, 0x18c) as usize;
        let mut uv_tracks = Vec::new();
        let mut transform_tracks = Vec::new();
        let mut transform_node_names = Vec::new();
        let mut node_lookup = HashMap::new();

        if doff + 0x100 <= data.len() {
            // Read null-terminated ASCII strings starting at `doff + 0x80` until `0xaa` padding or non-ASCII.
            let mut p = doff + 0x80;
            let mut strings = Vec::new();
            while p < data.len() && data[p] != 0xaa {
                if data[p] == 0 {
                    p += 1;
                    continue;
                }
                if !(32..127).contains(&data[p]) {
                    break;
                }
                let start = p;
                while p < data.len() && data[p] != 0 && data[p] != 0xaa && (32..127).contains(&data[p]) {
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
            let blocks = collect_blocks(data, align_up(p, 0x80));

            // Classify keyframe blocks by exact record stride:
            // `12B` = unquantized f32 Hermite (`ct == 0`),
            // `8B`  = quantized i16 Hermite (`ct == 1`),
            // `4B`  = dense per-frame f32 samples (`ct == 2`, e.g. `chu_mark_number_countup_v10.uvc`),
            // `2B`  = dense per-frame quantized i16 samples (`ct == 3`, e.g. `ntt_dmg.uvc` spark flipbook).
            let mut f32_keys: Vec<UvcKey> = Vec::new();
            let mut q16_keys: Vec<UvcKey> = Vec::new();
            let mut dense_f32_keys: Vec<f32> = Vec::new();
            let mut dense_i16_keys: Vec<f32> = Vec::new();
            let mut track_blk: Option<(usize, usize, usize)> = None; // (off, count, stride)

            for (bi, &(st, blen)) in blocks.iter().enumerate() {
                if blen < 4 || st + blen > data.len() {
                    continue;
                }
                let cnt = read_u32(data, st) as usize;
                if cnt == 0 {
                    continue;
                }
                let payload = blen - 4;
                if bi == 0 && (payload == cnt * 172 || payload == cnt * 68) {
                    track_blk = Some((st, cnt, payload / cnt));
                } else if payload == cnt * 12 && f32_keys.is_empty() {
                    f32_keys = decode_f32_keys(data, st + 4, cnt);
                } else if payload == cnt * 8 && q16_keys.is_empty() {
                    q16_keys = decode_q16_keys(data, st + 4, cnt);
                } else if payload == cnt * 4 && dense_f32_keys.is_empty() {
                    dense_f32_keys = decode_dense_f32(data, st + 4, cnt);
                } else if payload == cnt * 2 && dense_i16_keys.is_empty() {
                    dense_i16_keys = decode_dense_i16(data, st + 4, cnt);
                }
            }

            if let Some((st, cnt, 172)) = track_blk {
                transform_node_names.clone_from(&strings);
                transform_tracks.reserve(cnt);
                for ti in 0..cnt {
                    let toff = st + 4 + ti * 172;
                    let node_name = strings.get(ti).cloned().unwrap_or_default();
                    let channels: [Vec<UvcKey>; 11] = std::array::from_fn(|c| {
                        let ct = read_u32(data, toff + c * 12);
                        let start_idx = read_u32(data, toff + c * 12 + 4) as usize;
                        let key_count = read_u32(data, toff + c * 12 + 8) as usize;
                        slice_keys(
                            ct,
                            start_idx,
                            key_count,
                            &f32_keys,
                            &q16_keys,
                            &dense_f32_keys,
                            &dense_i16_keys,
                        )
                    });

                    // 40-byte tail at `+132`: packed default quat at `+136/+140`, trans at `+148..+160`, scale at `+160..+172`.
                    let qxy = read_u32(data, toff + 136);
                    let qzw = read_u32(data, toff + 140);
                    let default_quat = normalize_quat([
                        f32::from((qxy & 0xffff) as i16) / 32767.0,
                        f32::from(((qxy >> 16) & 0xffff) as i16) / 32767.0,
                        f32::from((qzw & 0xffff) as i16) / 32767.0,
                        f32::from(((qzw >> 16) & 0xffff) as i16) / 32767.0,
                    ]);
                    let default_translation = [
                        finite_or(read_f32(data, toff + 148), 0.0),
                        finite_or(read_f32(data, toff + 152), 0.0),
                        finite_or(read_f32(data, toff + 156), 0.0),
                    ];
                    let default_scale = [
                        finite_or(read_f32(data, toff + 160), 1.0),
                        finite_or(read_f32(data, toff + 164), 1.0),
                        finite_or(read_f32(data, toff + 168), 1.0),
                    ];

                    if !node_name.is_empty() {
                        node_lookup.insert(node_name.clone(), transform_tracks.len());
                    }
                    transform_tracks.push(UvcTransformTrack {
                        node_name,
                        default_translation,
                        default_scale,
                        default_quat,
                        channels,
                    });
                }
            } else if let Some((st, cnt, 68)) = track_blk {
                // UV offset animation tracks (`68B` stride: 4 channels * 12B + 20B tail).
                // Each track owns a 3-string triplet in the string table:
                // `(texture_name, slot_name ("UV0"/"UV1"/"Others"), material_name)`.
                let track_count = cnt.max(uv_count).min(cnt);
                let has_triplets = strings.len() >= track_count * 3;
                for ti in 0..track_count {
                    let toff = st + 4 + ti * 68;
                    let u_ct = read_u32(data, toff);
                    let u_start = read_u32(data, toff + 4) as usize;
                    let u_cnt = read_u32(data, toff + 8) as usize;
                    let v_ct = read_u32(data, toff + 12);
                    let v_start = read_u32(data, toff + 16) as usize;
                    let v_cnt = read_u32(data, toff + 20) as usize;

                    let (texture_name, slot_name, target_name) = if has_triplets {
                        (
                            strings[ti * 3].clone(),
                            strings[ti * 3 + 1].clone(),
                            strings[ti * 3 + 2].clone(),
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
                            u_cnt,
                            &f32_keys,
                            &q16_keys,
                            &dense_f32_keys,
                            &dense_i16_keys,
                        ),
                        v_keys: slice_keys(
                            v_ct,
                            v_start,
                            v_cnt,
                            &f32_keys,
                            &q16_keys,
                            &dense_f32_keys,
                            &dense_i16_keys,
                        ),
                    });
                }
            } else if trans_count > 0 {
                transform_node_names = strings;
            }
        }

        Some(Self {
            name,
            frame_count: frame_count.max(1.0),
            use_quaternion,
            uv_tracks,
            transform_tracks,
            transform_node_names,
            node_lookup,
        })
    }

    /// Evaluates UV scrolling offset `(du, dv)` for `material_name` or `texture_name` at `time_sec`.
    ///
    /// Official SEGA `uva`/Stevia animation clock is 60 frames/sec (`chusanApp.exe:0x0138bfcd`
    /// `60.0f / live_fps` using `0x019e82bc`, with `uva::SceneProperty` storing only `_frameNumber`).
    #[must_use]
    pub fn sample_uv_offset(&self, material_name: &str, texture_name: &str, time_sec: f32) -> [f32; 2] {
        if self.uv_tracks.is_empty() {
            return [0.0, 0.0];
        }
        let frame = (time_sec * 60.0).rem_euclid(self.frame_count);
        let find_prefer_uv0 = |pred: &dyn Fn(&UvcUvTrack) -> bool| -> Option<&UvcUvTrack> {
            self.uv_tracks
                .iter()
                .find(|t| pred(t) && t.slot_name == "UV0")
                .or_else(|| self.uv_tracks.iter().find(|t| pred(t)))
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
        [eval_curve(&t.u_keys, frame, 0.0), eval_curve(&t.v_keys, frame, 0.0)]
    }

    /// Evaluates looping transform overrides for `node_name` at `time_sec` (60 fps clock).
    /// Returns `None` if `node_name` has no track in this clip.
    #[must_use]
    pub fn sample_node_trs(&self, node_name: &str, time_sec: f32) -> Option<UvcNodeSample> {
        let frame = (time_sec * 60.0).rem_euclid(self.frame_count);
        self.sample_node_trs_at_frame(node_name, frame)
    }

    /// Evaluates non-looping (one-shot) transform overrides for `node_name` at `time_sec` (60 fps),
    /// clamping `frame` to `[0.0, frame_count - 1.0]`.
    #[must_use]
    pub fn sample_node_trs_clamped(&self, node_name: &str, time_sec: f32) -> Option<UvcNodeSample> {
        let max_frame = (self.frame_count - 1.0).max(0.0);
        let frame = (time_sec * 60.0).clamp(0.0, max_frame);
        self.sample_node_trs_at_frame(node_name, frame)
    }

    /// Evaluates transform overrides for `node_name` at an exact 60 fps `frame` index.
    #[must_use]
    pub fn sample_node_trs_at_frame(&self, node_name: &str, frame: f32) -> Option<UvcNodeSample> {
        let &idx = self.node_lookup.get(node_name)?;
        let trk = &self.transform_tracks[idx];

        // A node that has a track takes its whole pose from the clip: channels without keys
        // hold the track's default value (e.g. `b_closs_02` in `st_00012_obj` sits higher and
        // at 0.75 scale in the clip than in the `.svo` bind pose).
        let translation = Some({
            [
                eval_curve(&trk.channels[0], frame, trk.default_translation[0]),
                eval_curve(&trk.channels[1], frame, trk.default_translation[1]),
                eval_curve(&trk.channels[2], frame, trk.default_translation[2]),
            ]
        });

        let scale = Some({
            [
                eval_curve(&trk.channels[3], frame, trk.default_scale[0]),
                eval_curve(&trk.channels[4], frame, trk.default_scale[1]),
                eval_curve(&trk.channels[5], frame, trk.default_scale[2]),
            ]
        });

        let has_r = !trk.channels[6].is_empty()
            || !trk.channels[7].is_empty()
            || !trk.channels[8].is_empty()
            || !trk.channels[9].is_empty();
        let (rotation_quat, rotation_euler) = if self.use_quaternion {
            let q = normalize_quat([
                eval_curve(&trk.channels[6], frame, trk.default_quat[0]),
                eval_curve(&trk.channels[7], frame, trk.default_quat[1]),
                eval_curve(&trk.channels[8], frame, trk.default_quat[2]),
                eval_curve(&trk.channels[9], frame, trk.default_quat[3]),
            ]);
            (Some(q), None)
        } else {
            let r = [
                eval_curve(&trk.channels[6], frame, 0.0),
                eval_curve(&trk.channels[7], frame, 0.0),
                eval_curve(&trk.channels[8], frame, 0.0),
            ];
            (None, has_r.then_some(r))
        };

        let visible = if trk.channels[10].is_empty() {
            true
        } else {
            eval_curve(&trk.channels[10], frame, 1.0) >= 0.5
        };

        Some(UvcNodeSample {
            translation,
            scale,
            rotation_quat,
            rotation_euler,
            visible,
        })
    }
}

fn collect_blocks(data: &[u8], start: usize) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    let mut cur = start;
    while cur + 4 <= data.len() {
        while cur + 4 <= data.len() && data[cur] == 0xaa {
            cur += 4;
        }
        if cur + 4 > data.len() {
            break;
        }
        let st = cur;
        while cur + 4 <= data.len() && &data[cur..cur + 4] != b"\xaa\xaa\xaa\xaa" {
            cur += 4;
        }
        if cur > st {
            blocks.push((st, cur - st));
        }
    }
    blocks
}

fn decode_f32_keys(data: &[u8], start: usize, count: usize) -> Vec<UvcKey> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * 12;
        if o + 12 > data.len() {
            break;
        }
        let value = finite_or(read_f32(data, o), 0.0);
        let slope = finite_or(read_f32(data, o + 4), 0.0);
        let frame_flags = read_u32(data, o + 8);
        let frame = f32::from((frame_flags & 0xffff) as u16);
        let step = (frame_flags >> 16) == 2;
        out.push(UvcKey { frame, value, slope, step });
    }
    out
}

fn decode_q16_keys(data: &[u8], start: usize, count: usize) -> Vec<UvcKey> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * 8;
        if o + 8 > data.len() {
            break;
        }
        let slope = finite_or(read_f32(data, o), 0.0);
        let packed = read_u32(data, o + 4);
        let step = (packed >> 31) != 0;
        let frame = f32::from(((packed >> 16) & 0x7fff) as u16);
        let value = f32::from((packed & 0xffff) as i16) / 32767.0;
        out.push(UvcKey { frame, value, slope, step });
    }
    out
}

fn decode_dense_f32(data: &[u8], start: usize, count: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * 4;
        if o + 4 > data.len() {
            break;
        }
        out.push(finite_or(read_f32(data, o), 0.0));
    }
    out
}

fn decode_dense_i16(data: &[u8], start: usize, count: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * 2;
        if o + 2 > data.len() {
            break;
        }
        let raw = i16::from_le_bytes([data[o], data[o + 1]]);
        out.push(f32::from(raw) / 32767.0);
    }
    out
}

fn slice_keys(
    ct: u32,
    start_idx: usize,
    key_count: usize,
    f32_keys: &[UvcKey],
    q16_keys: &[UvcKey],
    dense_f32_keys: &[f32],
    dense_i16_keys: &[f32],
) -> Vec<UvcKey> {
    if key_count == 0 {
        return Vec::new();
    }
    if ct == 2 {
        let end = start_idx.saturating_add(key_count).min(dense_f32_keys.len());
        if start_idx >= end {
            return Vec::new();
        }
        let slice = &dense_f32_keys[start_idx..end];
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
    if ct == 3 {
        let end = start_idx.saturating_add(key_count).min(dense_i16_keys.len());
        if start_idx >= end {
            return Vec::new();
        }
        return dense_i16_keys[start_idx..end]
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
    let src = if ct == 0 { f32_keys } else { q16_keys };
    let end = start_idx.saturating_add(key_count);
    if end <= src.len() {
        src[start_idx..end].to_vec()
    } else if start_idx < src.len() {
        src[start_idx..].to_vec()
    } else {
        Vec::new()
    }
}

fn eval_curve(keys: &[UvcKey], frame: f32, default_val: f32) -> f32 {
    if keys.is_empty() {
        return default_val;
    }
    if keys.len() == 1 || frame <= keys[0].frame {
        return keys[0].value;
    }
    let last = keys[keys.len() - 1];
    if frame >= last.frame {
        return last.value;
    }
    // Binary search for the segment containing `frame`.
    let idx = keys.partition_point(|k| k.frame <= frame);
    let k0 = keys[idx.saturating_sub(1)];
    if k0.step {
        return k0.value;
    }
    let k1 = keys[idx.min(keys.len() - 1)];
    let dt = (k1.frame - k0.frame).max(1e-4);
    let t = ((frame - k0.frame) / dt).clamp(0.0, 1.0);
    // Cubic Hermite interpolation using per-frame tangent slopes.
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    let val = h00 * k0.value + h10 * (k0.slope * dt) + h01 * k1.value + h11 * (k1.slope * dt);
    if val.is_finite() {
        val
    } else {
        k0.value + (k1.value - k0.value) * t
    }
}

fn normalize_quat(q: [f32; 4]) -> [f32; 4] {
    let len_sq = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
    if len_sq < 1e-8 || !len_sq.is_finite() {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        let inv = len_sq.sqrt().recip();
        [q[0] * inv, q[1] * inv, q[2] * inv, q[3] * inv]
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
fn read_u32(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

#[inline]
fn read_f32(data: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}
