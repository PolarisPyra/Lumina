//! Self-describing SEGA `YABX` (Yabukita) binary database parser.
//!
//! Used inside CHUNITHM `.svo` (`stevia::Database`), `.uvc` (`uva::AnimDatabase`), and `.rfo`/`.rfz`
//! (`ruhuna::Database`) files. Each `YABX` chunk embeds its own class hierarchy and field sizes,
//! followed by sequentially numbered object instances (`0x2711 + index`).

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::unreadable_literal,
    reason = "binary format parsers naturally use numeric casts and fixed header offsets"
)]

use std::collections::HashMap;

/// File tag at the start of a `YABX` chunk.
const MAGIC: &[u8; 4] = b"YABX";
/// Shortest chunk that is parsed, in bytes.
const MINIMUM_CHUNK_SIZE: usize = 0x14;
/// Offset of the header string tags in the chunk.
const STRING_TAGS_OFFSET: usize = 0x10usize;
/// Size of the `u32` version behind a library name.
const LIBRARY_VERSION_SIZE: usize = 4;
/// Bytes behind a class name: one byte of unknown meaning, then the `u16` id of the base class.
const CLASS_HEADER_SIZE: usize = 3;
/// Bytes in front of the objects: an unused `u16`, then the `u16` object count.
const OBJECT_TABLE_HEADER_SIZE: usize = 4;
/// Bytes in front of each object: the `u16` class id, then the `u32` length of its field data.
const OBJECT_HEADER_SIZE: usize = 6;
/// Id of the first object; the following objects count up from it.
const FIRST_OBJECT_ID: u16 = 0x2711_u16;
/// Longest chain of base classes that is followed, against files whose classes form a loop.
const MAXIMUM_INHERITANCE_DEPTH: usize = 16;

/// Bytes behind a field name. The meaning of the bytes around the size is unknown.
mod field_header {
    /// How many bytes the field takes in the file, see [`super::field_size`].
    pub const FILE_SIZE: usize = 1;
    pub const SIZE: usize = 3;
}

/// The size byte of a field, which also tells its type. Other sizes are kept as raw bytes.
mod field_size {
    /// The data has a `u32` length in front.
    pub const VARIABLE: u8 = 0;
    pub const UNSIGNED_8: u8 = 1;
    pub const UNSIGNED_16: u8 = 2;
    pub const UNSIGNED_32: u8 = 4;
    pub const VECTOR3: u8 = 12;
    pub const VECTOR4: u8 = 16;
}

/// Bytes of a `u16` in the file.
const U16_SIZE: usize = 2;
/// Bytes of a `u32` in the file.
const U32_SIZE: usize = 4;
/// Bytes of three `f32` in the file.
const VECTOR3_SIZE: usize = 12;
/// Bytes of four `f32` in the file.
const VECTOR4_SIZE: usize = 16;

/// A single decoded field value inside a [`YabxObject`].
#[derive(Debug, Clone)]
pub enum YabxValue {
    U8(u8),
    U16(u16),
    U32(u32),
    Vector3([f32; 3]),
    Vector4([f32; 4]),
    Text(String),
    References(Vec<u16>),
    Bytes(Vec<u8>),
}

impl YabxValue {
    #[must_use]
    pub fn as_u32(&self) -> Option<u32> {
        match *self {
            Self::U32(v) => Some(v),
            Self::U16(v) => Some(u32::from(v)),
            Self::U8(v) => Some(u32::from(v)),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_f32(&self) -> Option<f32> {
        match *self {
            Self::U32(v) => Some(f32::from_bits(v)),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_u16(&self) -> Option<u16> {
        match *self {
            Self::U16(v) => Some(v),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_references(&self) -> Option<&[u16]> {
        match self {
            Self::References(r) => Some(r.as_slice()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_vector3(&self) -> Option<[f32; 3]> {
        match *self {
            Self::Vector3(v) => Some(v),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_vector4(&self) -> Option<[f32; 4]> {
        match *self {
            Self::Vector4(v) => Some(v),
            _ => None,
        }
    }
}

/// One typed object instance in a [`YabxDatabase`].
#[derive(Debug, Clone)]
pub struct YabxObject {
    pub id: u16,
    pub class_name: String,
    pub fields: HashMap<String, YabxValue>,
}

impl YabxObject {
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&YabxValue> {
        self.fields.get(name)
    }

    #[must_use]
    pub fn string_field(&self, name: &str) -> &str {
        self.get(name).and_then(YabxValue::as_str).unwrap_or("")
    }

    #[must_use]
    pub fn u32_field(&self, name: &str) -> u32 {
        self.get(name).and_then(YabxValue::as_u32).unwrap_or(0)
    }

    #[must_use]
    pub fn u16_field(&self, name: &str) -> u16 {
        self.get(name).and_then(YabxValue::as_u16).unwrap_or(0)
    }

    #[must_use]
    pub fn references_field(&self, name: &str) -> &[u16] {
        self.get(name).and_then(YabxValue::as_references).unwrap_or(&[])
    }
}

/// Parsed `YABX` binary database.
#[derive(Debug, Clone)]
pub struct YabxDatabase {
    pub root_name: String,
    pub objects: HashMap<u16, YabxObject>,
    pub order: Vec<u16>,
}

type YabxClassSchema = (String, u16, Vec<(String, u8)>);

impl YabxDatabase {
    #[must_use]
    pub fn get(&self, id: u16) -> Option<&YabxObject> {
        self.objects.get(&id)
    }

    pub fn by_class<'a>(&'a self, class_name: &'a str) -> impl Iterator<Item = &'a YabxObject> {
        self.order
            .iter()
            .filter_map(|id| self.objects.get(id))
            .filter(move |yabx_object| yabx_object.class_name == class_name)
    }

    /// Parses a `YABX` byte slice. Returns `None` if malformed or truncated.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < MINIMUM_CHUNK_SIZE || &data[0..4] != MAGIC {
            return None;
        }
        let mut position = STRING_TAGS_OFFSET;

        // Skip header string tags (`tag != 0`, u16 length-prefixed string).
        while position < data.len() && data[position] != 0 {
            position += 1;
            let (_, next) = read_u16_string(data, position)?;
            position = next;
        }
        position = position.checked_add(1)?; // skip 0x00 separator

        let (root_name, next) = read_u8_string(data, position)?;
        position = next;

        // Skip library version entries (`u8 len + name + u32 ver`) until `0x00`.
        while position < data.len() && data[position] != 0 {
            let (_, next) = read_u8_string(data, position)?;
            position = next.checked_add(LIBRARY_VERSION_SIZE)?;
        }
        position = position.checked_add(1)?;

        // Parse class schemas (1-based IDs).
        let mut classes: Vec<YabxClassSchema> = Vec::new();
        while position < data.len() && data[position] != 0 {
            let (cname, next) = read_u8_string(data, position)?;
            position = next;
            if position + CLASS_HEADER_SIZE > data.len() {
                return None;
            }
            let base_id = u16::from_le_bytes([data[position + 1], data[position + 2]]);
            position += CLASS_HEADER_SIZE;
            let mut fields = Vec::new();
            while position < data.len() && data[position] != 0 {
                let (fname, next) = read_u8_string(data, position)?;
                position = next;
                if position + field_header::SIZE > data.len() {
                    return None;
                }
                let file_size = data[position + field_header::FILE_SIZE];
                position += field_header::SIZE;
                fields.push((fname, file_size));
            }
            position = position.checked_add(1)?; // end of fields
            classes.push((cname, base_id, fields));
        }
        position = position.checked_add(1)?; // end of classes
        if position + OBJECT_TABLE_HEADER_SIZE > data.len() {
            return None;
        }
        let _pad = u16::from_le_bytes([data[position], data[position + 1]]);
        let object_count = usize::from(u16::from_le_bytes([data[position + 2], data[position + 3]]));
        position += OBJECT_TABLE_HEADER_SIZE;

        let mut objects = HashMap::with_capacity(object_count);
        let mut order = Vec::with_capacity(object_count);

        for index in 0..object_count {
            if position + OBJECT_HEADER_SIZE > data.len() {
                break;
            }
            let cid = usize::from(u16::from_le_bytes([data[position], data[position + 1]]));
            let data_length = u32::from_le_bytes([data[position + 2], data[position + 3], data[position + 4], data[position + 5]]) as usize;
            position += OBJECT_HEADER_SIZE;
            let end = position.checked_add(data_length)?;
            if end > data.len() || cid == 0 || cid > classes.len() {
                return None;
            }
            let cname = classes[cid - 1].0.clone();

            // Collect fields from subclass up through base classes.
            let mut field_definitions: Vec<&(String, u8)> = Vec::new();
            let mut current_cid = cid;
            let mut guard = 0usize;
            while current_cid > 0 && current_cid <= classes.len() && guard < MAXIMUM_INHERITANCE_DEPTH {
                guard += 1;
                for f in &classes[current_cid - 1].2 {
                    field_definitions.push(f);
                }
                current_cid = usize::from(classes[current_cid - 1].1);
            }

            let mut fields = HashMap::with_capacity(field_definitions.len());
            let mut p = position;
            for (fname, file_size) in field_definitions {
                if p >= end {
                    break;
                }
                let value = match *file_size {
                    field_size::VARIABLE => {
                        if p + U32_SIZE > end {
                            break;
                        }
                        let block_length = u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]) as usize;
                        p += U32_SIZE;
                        if p + block_length > end {
                            break;
                        }
                        let raw_v = &data[p..p + block_length];
                        p += block_length;
                        decode_var_field(raw_v)
                    }
                    field_size::UNSIGNED_8 => {
                        let v = data[p];
                        p += 1;
                        YabxValue::U8(v)
                    }
                    field_size::UNSIGNED_16 => {
                        if p + U16_SIZE > end {
                            break;
                        }
                        let v = u16::from_le_bytes([data[p], data[p + 1]]);
                        p += U16_SIZE;
                        YabxValue::U16(v)
                    }
                    field_size::UNSIGNED_32 => {
                        if p + U32_SIZE > end {
                            break;
                        }
                        let v = u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]);
                        p += U32_SIZE;
                        YabxValue::U32(v)
                    }
                    field_size::VECTOR3 => {
                        if p + VECTOR3_SIZE > end {
                            break;
                        }
                        let v = [read_f32(data, p), read_f32(data, p + 4), read_f32(data, p + 8)];
                        p += VECTOR3_SIZE;
                        YabxValue::Vector3(v)
                    }
                    field_size::VECTOR4 => {
                        if p + VECTOR4_SIZE > end {
                            break;
                        }
                        let v = [
                            read_f32(data, p),
                            read_f32(data, p + 4),
                            read_f32(data, p + 8),
                            read_f32(data, p + 12),
                        ];
                        p += VECTOR4_SIZE;
                        YabxValue::Vector4(v)
                    }
                    n => {
                        let size = usize::from(n);
                        if p + size > end {
                            break;
                        }
                        let v = data[p..p + size].to_vec();
                        p += size;
                        YabxValue::Bytes(v)
                    }
                };
                fields.insert(fname.clone(), value);
            }

            let object_id = FIRST_OBJECT_ID.wrapping_add(index as u16);
            objects.insert(object_id, YabxObject { id: object_id, class_name: cname, fields });
            order.push(object_id);
            position = end;
        }

        Some(Self { root_name, objects, order })
    }
}

fn decode_var_field(raw: &[u8]) -> YabxValue {
    if raw.is_empty() {
        return YabxValue::Bytes(Vec::new());
    }
    if raw.len() >= U16_SIZE {
        let string_length = usize::from(u16::from_le_bytes([raw[0], raw[1]]));
        if string_length == 0 && raw.len() == U16_SIZE {
            return YabxValue::Text(String::new());
        }
        if string_length > 0 && string_length == raw.len() - U16_SIZE && raw.last() == Some(&0) {
            let s = String::from_utf8_lossy(&raw[U16_SIZE..raw.len() - 1]).into_owned();
            return YabxValue::Text(s);
        }
    }
    if raw.len() >= U32_SIZE {
        let count = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as usize;
        if count.checked_mul(U16_SIZE) == Some(raw.len() - U32_SIZE) {
            let mut references = Vec::with_capacity(count);
            for i in 0..count {
                let o = U32_SIZE + i * U16_SIZE;
                references.push(u16::from_le_bytes([raw[o], raw[o + 1]]));
            }
            return YabxValue::References(references);
        }
    }
    YabxValue::Bytes(raw.to_vec())
}

fn read_u16_string(data: &[u8], position: usize) -> Option<(String, usize)> {
    if position + U16_SIZE > data.len() {
        return None;
    }
    let length = usize::from(u16::from_le_bytes([data[position], data[position + 1]]));
    let end = position.checked_add(U16_SIZE)?.checked_add(length)?;
    if end > data.len() {
        return None;
    }
    let slice = data[position + U16_SIZE..end].strip_suffix(b"\0").unwrap_or(&data[position + U16_SIZE..end]);
    Some((String::from_utf8_lossy(slice).into_owned(), end))
}

fn read_u8_string(data: &[u8], position: usize) -> Option<(String, usize)> {
    if position >= data.len() {
        return None;
    }
    let length = usize::from(data[position]);
    let end = position.checked_add(1)?.checked_add(length)?;
    if end > data.len() {
        return None;
    }
    let slice = data[position + 1..end].strip_suffix(b"\0").unwrap_or(&data[position + 1..end]);
    Some((String::from_utf8_lossy(slice).into_owned(), end))
}

#[inline]
fn read_f32(data: &[u8], position: usize) -> f32 {
    f32::from_le_bytes([data[position], data[position + 1], data[position + 2], data[position + 3]])
}
