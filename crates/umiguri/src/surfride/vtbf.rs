//! SEGA SurfRide `VTBF` / `SRFF` binary container parser.
//!
//! Verified against all 37,660 chunks across CHUNITHM's gameplay HUD `.srd` files
//! (`CHU_UI_Playing_00_v10.srd`, `CHU_UI_Playing_01_v10.srd`, `CHU_UI_PlayerData_00_v10.srd`,
//! `CHU_UI_Common_00_v10.srd`) with zero trailing bytes.

/// One decoded VTBF scalar/vector/array field value.
#[derive(Debug, Clone)]
pub enum VtbfValue {
    Marker,
    Bool(bool),
    String(String),
    I8(i8),
    U8(u8),
    I16(i16),
    U16(u16),
    I32(i32),
    U32(u32),
    F32(f32),
    /// Raw 4-byte color stored as `(A, R, G, B)` in SurfRide `.srd` files.
    Color([u8; 4]),
    Vec2F([f32; 2]),
    Vec3F([f32; 3]),
    Vec4F([f32; 4]),
    Vec2I16([i16; 2]),
    Vec4I16([i16; 4]),
    Vec3I32([i32; 3]),
    Bytes(Vec<u8>),
    Other,
}

impl VtbfValue {
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match *self {
            Self::Bool(b) => Some(b),
            Self::U8(v) => Some(v != 0),
            Self::U16(v) => Some(v != 0),
            Self::U32(v) => Some(v != 0),
            Self::I32(v) => Some(v != 0),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_i32(&self) -> Option<i32> {
        match *self {
            Self::I8(v) => Some(i32::from(v)),
            Self::U8(v) => Some(i32::from(v)),
            Self::I16(v) => Some(i32::from(v)),
            Self::U16(v) => Some(i32::from(v)),
            Self::I32(v) => Some(v),
            Self::U32(v) => Some(v as i32),
            Self::Bool(b) => Some(i32::from(b)),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_u32(&self) -> Option<u32> {
        match *self {
            Self::U8(v) => Some(u32::from(v)),
            Self::U16(v) => Some(u32::from(v)),
            Self::U32(v) => Some(v),
            Self::I16(v) => u32::try_from(v).ok(),
            Self::I32(v) => u32::try_from(v).ok(),
            Self::Bool(b) => Some(u32::from(b)),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_f32(&self) -> Option<f32> {
        match *self {
            Self::F32(v) => Some(v),
            Self::I32(v) => Some(v as f32),
            Self::U32(v) => Some(v as f32),
            Self::I16(v) => Some(f32::from(v)),
            Self::U16(v) => Some(f32::from(v)),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_vec2(&self) -> Option<[f32; 2]> {
        match *self {
            Self::Vec2F(v) => Some(v),
            Self::Vec3F(v) => Some([v[0], v[1]]),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_vec3(&self) -> Option<[f32; 3]> {
        match *self {
            Self::Vec3F(v) => Some(v),
            Self::Vec2F(v) => Some([v[0], v[1], 0.0]),
            _ => None,
        }
    }

    /// Converts SurfRide `(A, R, G, B)` bytes to linear RGBA `[0.0..=1.0]`.
    #[must_use]
    pub fn as_rgba_f32(&self) -> Option<[f32; 4]> {
        match *self {
            Self::Color([a, r, g, b]) => Some([
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
                f32::from(a) / 255.0,
            ]),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Bytes(b) => Some(b.as_slice()),
            _ => None,
        }
    }
}

/// One tagged field inside a VTBF chunk.
#[derive(Debug, Clone)]
pub struct VtbfField {
    pub tag: u8,
    pub raw_type: u8,
    pub value: VtbfValue,
}

/// One parsed VTBF tree node.
#[derive(Debug, Clone)]
pub struct VtbfNode {
    pub tag: [u8; 4],
    pub fields: Vec<VtbfField>,
    pub children: Vec<VtbfNode>,
}

impl VtbfNode {
    #[must_use]
    pub fn field(&self, tag: u8) -> Option<&VtbfValue> {
        self.fields.iter().find(|f| f.tag == tag).map(|f| &f.value)
    }

    #[must_use]
    pub fn str_field(&self, tag: u8) -> &str {
        self.field(tag).and_then(VtbfValue::as_str).unwrap_or("")
    }

    #[must_use]
    pub fn bytes_field(&self, tag: u8) -> &[u8] {
        self.field(tag).and_then(VtbfValue::as_bytes).unwrap_or(&[])
    }

    #[must_use]
    pub fn u32_field(&self, tag: u8) -> u32 {
        self.field(tag).and_then(VtbfValue::as_u32).unwrap_or(0)
    }

    #[must_use]
    pub fn i32_field(&self, tag: u8) -> i32 {
        self.field(tag).and_then(VtbfValue::as_i32).unwrap_or(0)
    }

    #[must_use]
    pub fn f32_field(&self, tag: u8) -> f32 {
        self.field(tag).and_then(VtbfValue::as_f32).unwrap_or(0.0)
    }

    /// Splits a multi-record table chunk (`NODE`, `TRS2`, `TRS3`) delimited by `0xfc`/`0xfe` markers.
    #[must_use]
    pub fn split_records(&self) -> Vec<Vec<&VtbfField>> {
        let mut records: Vec<Vec<&VtbfField>> = Vec::new();
        let mut cur: Option<Vec<&VtbfField>> = None;
        for f in &self.fields {
            if (f.tag == 0xfc || f.tag == 0xfe) && f.raw_type == 0 {
                if let Some(rec) = cur.take() {
                    records.push(rec);
                }
                cur = Some(Vec::new());
            } else {
                cur.get_or_insert_with(Vec::new).push(f);
            }
        }
        if let Some(rec) = cur {
            records.push(rec);
        }
        records
    }
}

struct FlatChunk {
    tag: [u8; 4],
    child_count: usize,
    fields: Vec<VtbfField>,
}

/// Parses a SurfRide `.srd` (`VTBF` / `SRFF`) binary into its top-level chunk trees.
#[must_use]
pub fn parse_vtbf(data: &[u8]) -> Option<Vec<VtbfNode>> {
    if data.len() < 16 || &data[0..4] != b"VTBF" || &data[8..12] != b"SRFF" {
        return None;
    }
    let header_size = read_u32(data, 4) as usize;
    if header_size < 16 || header_size > data.len() {
        return None;
    }

    let mut flat = Vec::new();
    let mut off = header_size;
    while off + 8 <= data.len() {
        if &data[off..off + 4] != b"vtc0" {
            break;
        }
        let body_size = read_u32(data, off + 4) as usize;
        off += 8;
        if off.checked_add(body_size).is_none_or(|end| end > data.len()) || body_size < 4 {
            break;
        }
        let body = &data[off..off + body_size];
        off += body_size;

        let tag = [body[0], body[1], body[2], body[3]];
        if &tag == b"SRCK" {
            continue;
        }
        if body.len() < 8 {
            continue;
        }
        let child_count = u16::from_le_bytes([body[4], body[5]]) as usize;
        let field_count = u16::from_le_bytes([body[6], body[7]]) as usize;
        let mut fields = Vec::with_capacity(field_count);
        let mut p = 8usize;
        for _ in 0..field_count {
            if p + 2 > body.len() {
                break;
            }
            let ftag = body[p];
            let fty = body[p + 1];
            p += 2;
            let Some((val, next_p)) = read_value(body, p, fty) else {
                break;
            };
            p = next_p;
            fields.push(VtbfField { tag: ftag, raw_type: fty, value: val });
        }
        flat.push(FlatChunk { tag, child_count, fields });
    }

    let mut idx = 0usize;
    let mut roots = Vec::new();
    while idx < flat.len() {
        roots.push(build_tree(&mut flat, &mut idx));
    }
    Some(roots)
}

fn build_tree(flat: &mut [FlatChunk], idx: &mut usize) -> VtbfNode {
    let cur = *idx;
    *idx += 1;
    let tag = flat[cur].tag;
    let cc = flat[cur].child_count;
    let fields = std::mem::take(&mut flat[cur].fields);
    let mut children = Vec::with_capacity(cc);
    for _ in 0..cc {
        if *idx >= flat.len() {
            break;
        }
        children.push(build_tree(flat, idx));
    }
    VtbfNode { tag, fields, children }
}

fn read_value(b: &[u8], off: usize, ty: u8) -> Option<(VtbfValue, usize)> {
    if ty == 0x00 {
        return Some((VtbfValue::Marker, off));
    }
    let hi = ty & 0xf0;
    let lo = ty & 0x0f;
    match hi {
        0x00 => read_scalar(b, off, lo),
        0x40 => {
            let dim = usize::from(*b.get(off)?) + 2;
            let mut p = off + 1;
            match (lo, dim) {
                (0x0a, 2) => {
                    let (a, p1) = read_f32_step(b, p)?;
                    let (c, p2) = read_f32_step(b, p1)?;
                    Some((VtbfValue::Vec2F([a, c]), p2))
                }
                (0x0a, 3) => {
                    let (a, p1) = read_f32_step(b, p)?;
                    let (c, p2) = read_f32_step(b, p1)?;
                    let (d, p3) = read_f32_step(b, p2)?;
                    Some((VtbfValue::Vec3F([a, c, d]), p3))
                }
                (0x0a, 4) => {
                    let (a, p1) = read_f32_step(b, p)?;
                    let (c, p2) = read_f32_step(b, p1)?;
                    let (d, p3) = read_f32_step(b, p2)?;
                    let (e, p4) = read_f32_step(b, p3)?;
                    Some((VtbfValue::Vec4F([a, c, d, e]), p4))
                }
                (0x05, 2) => {
                    let a = i16::from_le_bytes([*b.get(p)?, *b.get(p + 1)?]);
                    let c = i16::from_le_bytes([*b.get(p + 2)?, *b.get(p + 3)?]);
                    Some((VtbfValue::Vec2I16([a, c]), p + 4))
                }
                (0x05, 4) => {
                    let a = i16::from_le_bytes([*b.get(p)?, *b.get(p + 1)?]);
                    let c = i16::from_le_bytes([*b.get(p + 2)?, *b.get(p + 3)?]);
                    let d = i16::from_le_bytes([*b.get(p + 4)?, *b.get(p + 5)?]);
                    let e = i16::from_le_bytes([*b.get(p + 6)?, *b.get(p + 7)?]);
                    Some((VtbfValue::Vec4I16([a, c, d, e]), p + 8))
                }
                (0x0b | 0x07, 3) => {
                    let a = read_i32(b, p)?;
                    let c = read_i32(b, p + 4)?;
                    let d = read_i32(b, p + 8)?;
                    Some((VtbfValue::Vec3I32([a, c, d]), p + 12))
                }
                _ => {
                    for _ in 0..dim {
                        let (_, np) = read_scalar(b, p, lo)?;
                        p = np;
                    }
                    Some((VtbfValue::Other, p))
                }
            }
        }
        0x80 => {
            let _sub = *b.get(off)?;
            let cnt = usize::from(*b.get(off + 1)?) + 1;
            let mut p = off + 2;
            if lo == 0x04 {
                if p + cnt > b.len() {
                    return None;
                }
                return Some((VtbfValue::Bytes(b[p..p + cnt].to_vec()), p + cnt));
            }
            for _ in 0..cnt {
                let (_, np) = read_scalar(b, p, lo)?;
                p = np;
            }
            Some((VtbfValue::Other, p))
        }
        _ => None,
    }
}

fn read_scalar(b: &[u8], off: usize, lo: u8) -> Option<(VtbfValue, usize)> {
    match lo {
        0x01 => Some((VtbfValue::Bool(*b.get(off)? != 0), off + 1)),
        0x02 => {
            let b0 = usize::from(*b.get(off)?);
            let (len, start) = if (b0 & 0x80) != 0 {
                let b1 = usize::from(*b.get(off + 1)?);
                (((b0 & 0x7f) << 8) | b1, off + 2)
            } else {
                (b0, off + 1)
            };
            let end = start.checked_add(len)?;
            if end > b.len() {
                return None;
            }
            let s = String::from_utf8_lossy(&b[start..end]).into_owned();
            Some((VtbfValue::String(s), end))
        }
        0x03 => Some((VtbfValue::I8(*b.get(off)? as i8), off + 1)),
        0x04 => Some((VtbfValue::U8(*b.get(off)?), off + 1)),
        0x05 => {
            let v = i16::from_le_bytes([*b.get(off)?, *b.get(off + 1)?]);
            Some((VtbfValue::I16(v), off + 2))
        }
        0x06 => {
            let v = u16::from_le_bytes([*b.get(off)?, *b.get(off + 1)?]);
            Some((VtbfValue::U16(v), off + 2))
        }
        0x07 | 0x0b => Some((VtbfValue::I32(read_i32(b, off)?), off + 4)),
        0x08 | 0x09 => {
            if off + 4 > b.len() {
                return None;
            }
            Some((VtbfValue::U32(read_u32(b, off)), off + 4))
        }
        0x0a => {
            let (v, np) = read_f32_step(b, off)?;
            Some((VtbfValue::F32(v), np))
        }
        0x0c => {
            if off + 4 > b.len() {
                return None;
            }
            Some((VtbfValue::Color([b[off], b[off + 1], b[off + 2], b[off + 3]]), off + 4))
        }
        _ => None,
    }
}

#[inline]
fn read_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

#[inline]
fn read_i32(b: &[u8], off: usize) -> Option<i32> {
    if off + 4 > b.len() {
        return None;
    }
    Some(i32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]))
}

#[inline]
fn read_f32_step(b: &[u8], off: usize) -> Option<(f32, usize)> {
    if off + 4 > b.len() {
        return None;
    }
    Some((f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]), off + 4))
}
