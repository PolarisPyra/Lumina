//! SEGA SurfRide `VTBF` / `SRFF` binary container parser.
//!
//! Verified against all 37,660 chunks across CHUNITHM's gameplay HUD `.srd` files
//! (`CHU_UI_Playing_00_v10.srd`, `CHU_UI_Playing_01_v10.srd`, `CHU_UI_PlayerData_00_v10.srd`,
//! `CHU_UI_Common_00_v10.srd`) with zero trailing bytes.

/// The header at the start of a `.srd` file.
mod file_header {
    /// Shortest header that holds every field below.
    pub const MINIMUM_LENGTH: usize = 16;
    pub const MAGIC: std::ops::Range<usize> = 0..4;
    /// Length of the whole header; the first chunk follows it.
    pub const HEADER_LENGTH: usize = 4;
    pub const FORMAT: std::ops::Range<usize> = 8..12;
}

/// The `vtc0` header in front of every chunk.
mod chunk {
    pub const HEADER_LENGTH: usize = 8;
    pub const MAGIC_LENGTH: usize = 4;
    /// Offset of the length of the chunk body, which does not count this header.
    pub const BODY_LENGTH: usize = 4;
}

/// The body of a chunk: a four letter tag, two counts and the fields.
mod chunk_body {
    pub const TAG_LENGTH: usize = 4;
    pub const CHILD_COUNT: usize = 4;
    pub const FIELD_COUNT: usize = 6;
    pub const FIELDS: usize = 8usize;
    /// A tag byte and a type byte in front of every field value.
    pub const FIELD_HEADER_LENGTH: usize = 2;
}

/// Type byte of a field: the high half is the shape, the low half the element type.
pub(crate) mod value_type {
    /// The whole type byte of a field without a value.
    pub const MARKER: u8 = 0x00;

    pub const SHAPE_BITS: u8 = 0xf0;
    pub const SCALAR: u8 = 0x00;
    /// A byte with the dimension minus [`VECTOR_DIMENSION_BIAS`] and then the components.
    pub const VECTOR: u8 = 0x40;
    /// Two bytes, the second with the element count minus [`ARRAY_COUNT_BIAS`], and then the elements.
    pub const ARRAY: u8 = 0x80;
    pub const VECTOR_DIMENSION_BIAS: usize = 2;
    pub const ARRAY_COUNT_BIAS: usize = 1;

    pub const ELEMENT_BITS: u8 = 0x0f;
    pub const BOOLEAN: u8 = 0x01;
    pub const STRING: u8 = 0x02;
    pub const SIGNED_8: u8 = 0x03;
    pub const UNSIGNED_8: u8 = 0x04;
    pub const SIGNED_16: u8 = 0x05;
    pub const UNSIGNED_16: u8 = 0x06;
    pub const SIGNED_32: u8 = 0x07;
    pub const UNSIGNED_32: u8 = 0x08;
    /// Read like [`UNSIGNED_32`]; how the two differ is not known.
    pub const UNSIGNED_32_OTHER: u8 = 0x09;
    pub const FLOAT_32: u8 = 0x0a;
    /// Read like [`SIGNED_32`]; how the two differ is not known.
    pub const SIGNED_32_OTHER: u8 = 0x0b;
    pub const COLOR: u8 = 0x0c;

    /// Set in the first length byte of a string whose length takes two bytes.
    pub const LONG_STRING_FLAG: usize = 0x80;
    /// Bits of the first length byte that are the high part of a two-byte length.
    pub const LONG_STRING_LENGTH_HIGH_BITS: usize = 0x7f;
}

/// Tags of the valueless fields between the records of a table chunk.
pub(crate) mod record_marker {
    /// Starts a record, like [`RECORD_SEPARATOR`].
    pub const RECORD_START: u8 = 0xfc;
    pub const RECORDS_END: u8 = 0xfd;
    pub const RECORD_SEPARATOR: u8 = 0xfe;
}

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
    Vector2F([f32; 2]),
    Vector3F([f32; 3]),
    Vector4F([f32; 4]),
    Vector2I16([i16; 2]),
    Vector4I16([i16; 4]),
    Vector3I32([i32; 3]),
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
    pub fn as_vector2(&self) -> Option<[f32; 2]> {
        match *self {
            Self::Vector2F(v) => Some(v),
            Self::Vector3F(v) => Some([v[0], v[1]]),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_vector3(&self) -> Option<[f32; 3]> {
        match *self {
            Self::Vector3F(v) => Some(v),
            Self::Vector2F(v) => Some([v[0], v[1], 0.0]),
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
    pub fn string_field(&self, tag: u8) -> &str {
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
        let mut current: Option<Vec<&VtbfField>> = None;
        for f in &self.fields {
            if (f.tag == record_marker::RECORD_START || f.tag == record_marker::RECORD_SEPARATOR) && f.raw_type == value_type::MARKER {
                if let Some(record) = current.take() {
                    records.push(record);
                }
                current = Some(Vec::new());
            } else {
                current.get_or_insert_with(Vec::new).push(f);
            }
        }
        if let Some(record) = current {
            records.push(record);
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
    if data.len() < file_header::MINIMUM_LENGTH || &data[file_header::MAGIC] != b"VTBF" || &data[file_header::FORMAT] != b"SRFF" {
        return None;
    }
    let header_size = read_u32(data, file_header::HEADER_LENGTH) as usize;
    if header_size < file_header::MINIMUM_LENGTH || header_size > data.len() {
        return None;
    }

    let mut flat = Vec::new();
    let mut offset = header_size;
    while offset + chunk::HEADER_LENGTH <= data.len() {
        if &data[offset..offset + chunk::MAGIC_LENGTH] != b"vtc0" {
            break;
        }
        let body_size = read_u32(data, offset + chunk::BODY_LENGTH) as usize;
        offset += chunk::HEADER_LENGTH;
        if offset.checked_add(body_size).is_none_or(|end| end > data.len()) || body_size < chunk_body::TAG_LENGTH {
            break;
        }
        let body = &data[offset..offset + body_size];
        offset += body_size;

        let tag = [body[0], body[1], body[2], body[3]];
        if &tag == b"SRCK" {
            continue;
        }
        if body.len() < chunk_body::FIELDS {
            continue;
        }
        let child_count = u16::from_le_bytes([body[chunk_body::CHILD_COUNT], body[chunk_body::CHILD_COUNT + 1]]) as usize;
        let field_count = u16::from_le_bytes([body[chunk_body::FIELD_COUNT], body[chunk_body::FIELD_COUNT + 1]]) as usize;
        let mut fields = Vec::with_capacity(field_count);
        let mut p = chunk_body::FIELDS;
        for _ in 0..field_count {
            if p + chunk_body::FIELD_HEADER_LENGTH > body.len() {
                break;
            }
            let file_tag = body[p];
            let field_type = body[p + 1];
            p += chunk_body::FIELD_HEADER_LENGTH;
            let Some((value, next_p)) = read_value(body, p, field_type) else {
                break;
            };
            p = next_p;
            fields.push(VtbfField { tag: file_tag, raw_type: field_type, value });
        }
        flat.push(FlatChunk { tag, child_count, fields });
    }

    let mut index = 0usize;
    let mut roots = Vec::new();
    while index < flat.len() {
        roots.push(build_tree(&mut flat, &mut index));
    }
    Some(roots)
}

fn build_tree(flat: &mut [FlatChunk], index: &mut usize) -> VtbfNode {
    let current = *index;
    *index += 1;
    let tag = flat[current].tag;
    let cc = flat[current].child_count;
    let fields = std::mem::take(&mut flat[current].fields);
    let mut children = Vec::with_capacity(cc);
    for _ in 0..cc {
        if *index >= flat.len() {
            break;
        }
        children.push(build_tree(flat, index));
    }
    VtbfNode { tag, fields, children }
}

fn read_value(b: &[u8], offset: usize, ty: u8) -> Option<(VtbfValue, usize)> {
    if ty == value_type::MARKER {
        return Some((VtbfValue::Marker, offset));
    }
    let high = ty & value_type::SHAPE_BITS;
    let low = ty & value_type::ELEMENT_BITS;
    match high {
        value_type::SCALAR => read_scalar(b, offset, low),
        value_type::VECTOR => {
            let dimension = usize::from(*b.get(offset)?) + value_type::VECTOR_DIMENSION_BIAS;
            let mut p = offset + 1;
            match (low, dimension) {
                (value_type::FLOAT_32, 2) => {
                    let (a, p1) = read_f32_step(b, p)?;
                    let (c, p2) = read_f32_step(b, p1)?;
                    Some((VtbfValue::Vector2F([a, c]), p2))
                }
                (value_type::FLOAT_32, 3) => {
                    let (a, p1) = read_f32_step(b, p)?;
                    let (c, p2) = read_f32_step(b, p1)?;
                    let (d, p3) = read_f32_step(b, p2)?;
                    Some((VtbfValue::Vector3F([a, c, d]), p3))
                }
                (value_type::FLOAT_32, 4) => {
                    let (a, p1) = read_f32_step(b, p)?;
                    let (c, p2) = read_f32_step(b, p1)?;
                    let (d, p3) = read_f32_step(b, p2)?;
                    let (e, p4) = read_f32_step(b, p3)?;
                    Some((VtbfValue::Vector4F([a, c, d, e]), p4))
                }
                (value_type::SIGNED_16, 2) => {
                    let a = i16::from_le_bytes([*b.get(p)?, *b.get(p + 1)?]);
                    let c = i16::from_le_bytes([*b.get(p + 2)?, *b.get(p + 3)?]);
                    Some((VtbfValue::Vector2I16([a, c]), p + 4))
                }
                (value_type::SIGNED_16, 4) => {
                    let a = i16::from_le_bytes([*b.get(p)?, *b.get(p + 1)?]);
                    let c = i16::from_le_bytes([*b.get(p + 2)?, *b.get(p + 3)?]);
                    let d = i16::from_le_bytes([*b.get(p + 4)?, *b.get(p + 5)?]);
                    let e = i16::from_le_bytes([*b.get(p + 6)?, *b.get(p + 7)?]);
                    Some((VtbfValue::Vector4I16([a, c, d, e]), p + 8))
                }
                (value_type::SIGNED_32_OTHER | value_type::SIGNED_32, 3) => {
                    let a = read_i32(b, p)?;
                    let c = read_i32(b, p + 4)?;
                    let d = read_i32(b, p + 8)?;
                    Some((VtbfValue::Vector3I32([a, c, d]), p + 12))
                }
                _ => {
                    for _ in 0..dimension {
                        let (_, np) = read_scalar(b, p, low)?;
                        p = np;
                    }
                    Some((VtbfValue::Other, p))
                }
            }
        }
        value_type::ARRAY => {
            let _sub = *b.get(offset)?;
            let count = usize::from(*b.get(offset + 1)?) + value_type::ARRAY_COUNT_BIAS;
            let mut p = offset + 2;
            if low == value_type::UNSIGNED_8 {
                if p + count > b.len() {
                    return None;
                }
                return Some((VtbfValue::Bytes(b[p..p + count].to_vec()), p + count));
            }
            for _ in 0..count {
                let (_, np) = read_scalar(b, p, low)?;
                p = np;
            }
            Some((VtbfValue::Other, p))
        }
        _ => None,
    }
}

fn read_scalar(b: &[u8], offset: usize, low: u8) -> Option<(VtbfValue, usize)> {
    match low {
        value_type::BOOLEAN => Some((VtbfValue::Bool(*b.get(offset)? != 0), offset + 1)),
        value_type::STRING => {
            let b0 = usize::from(*b.get(offset)?);
            let (length, start) = if (b0 & value_type::LONG_STRING_FLAG) != 0 {
                let b1 = usize::from(*b.get(offset + 1)?);
                (((b0 & value_type::LONG_STRING_LENGTH_HIGH_BITS) << 8) | b1, offset + 2)
            } else {
                (b0, offset + 1)
            };
            let end = start.checked_add(length)?;
            if end > b.len() {
                return None;
            }
            let s = String::from_utf8_lossy(&b[start..end]).into_owned();
            Some((VtbfValue::String(s), end))
        }
        value_type::SIGNED_8 => Some((VtbfValue::I8(*b.get(offset)? as i8), offset + 1)),
        value_type::UNSIGNED_8 => Some((VtbfValue::U8(*b.get(offset)?), offset + 1)),
        value_type::SIGNED_16 => {
            let v = i16::from_le_bytes([*b.get(offset)?, *b.get(offset + 1)?]);
            Some((VtbfValue::I16(v), offset + 2))
        }
        value_type::UNSIGNED_16 => {
            let v = u16::from_le_bytes([*b.get(offset)?, *b.get(offset + 1)?]);
            Some((VtbfValue::U16(v), offset + 2))
        }
        value_type::SIGNED_32 | value_type::SIGNED_32_OTHER => Some((VtbfValue::I32(read_i32(b, offset)?), offset + 4)),
        value_type::UNSIGNED_32 | value_type::UNSIGNED_32_OTHER => {
            if offset + 4 > b.len() {
                return None;
            }
            Some((VtbfValue::U32(read_u32(b, offset)), offset + 4))
        }
        value_type::FLOAT_32 => {
            let (v, np) = read_f32_step(b, offset)?;
            Some((VtbfValue::F32(v), np))
        }
        value_type::COLOR => {
            if offset + 4 > b.len() {
                return None;
            }
            Some((VtbfValue::Color([b[offset], b[offset + 1], b[offset + 2], b[offset + 3]]), offset + 4))
        }
        _ => None,
    }
}

#[inline]
fn read_u32(b: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([b[offset], b[offset + 1], b[offset + 2], b[offset + 3]])
}

#[inline]
fn read_i32(b: &[u8], offset: usize) -> Option<i32> {
    if offset + 4 > b.len() {
        return None;
    }
    Some(i32::from_le_bytes([b[offset], b[offset + 1], b[offset + 2], b[offset + 3]]))
}

#[inline]
fn read_f32_step(b: &[u8], offset: usize) -> Option<(f32, usize)> {
    if offset + 4 > b.len() {
        return None;
    }
    Some((f32::from_le_bytes([b[offset], b[offset + 1], b[offset + 2], b[offset + 3]]), offset + 4))
}
