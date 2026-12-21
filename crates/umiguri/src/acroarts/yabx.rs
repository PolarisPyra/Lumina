//! Self-describing SEGA `YABX` (Yabukita) binary database parser.
//!
//! Used inside CHUNITHM `.svo` (`stevia::Database`) and `.uvc` (`uva::AnimDatabase`) files.
//! Each `YABX` chunk embeds its own class hierarchy and field sizes, followed by sequentially
//! numbered object instances (`0x2711 + index`).

use std::collections::HashMap;

/// A single decoded field value inside a [`YabxObject`].
#[derive(Debug, Clone)]
pub enum YabxValue {
    U8(u8),
    U16(u16),
    U32(u32),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Str(String),
    Refs(Vec<u16>),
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
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_refs(&self) -> Option<&[u16]> {
        match self {
            Self::Refs(r) => Some(r.as_slice()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_vec3(&self) -> Option<[f32; 3]> {
        match *self {
            Self::Vec3(v) => Some(v),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_vec4(&self) -> Option<[f32; 4]> {
        match *self {
            Self::Vec4(v) => Some(v),
            _ => None,
        }
    }
}

/// One typed object instance in a [`YabxDb`].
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
    pub fn str_field(&self, name: &str) -> &str {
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
    pub fn refs_field(&self, name: &str) -> &[u16] {
        self.get(name).and_then(YabxValue::as_refs).unwrap_or(&[])
    }
}

/// Parsed `YABX` binary database.
#[derive(Debug, Clone)]
pub struct YabxDb {
    pub root_name: String,
    pub objects: HashMap<u16, YabxObject>,
    pub order: Vec<u16>,
}

type YabxClassSchema = (String, u16, Vec<(String, u8)>);

impl YabxDb {
    #[must_use]
    pub fn get(&self, id: u16) -> Option<&YabxObject> {
        self.objects.get(&id)
    }

    pub fn by_class<'a>(&'a self, class_name: &'a str) -> impl Iterator<Item = &'a YabxObject> {
        self.order
            .iter()
            .filter_map(|id| self.objects.get(id))
            .filter(move |obj| obj.class_name == class_name)
    }

    /// Parses a `YABX` byte slice. Returns `None` if malformed or truncated.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 0x14 || &data[0..4] != b"YABX" {
            return None;
        }
        let mut pos = 0x10usize;

        // Skip header string tags (`tag != 0`, u16 length-prefixed string).
        while pos < data.len() && data[pos] != 0 {
            pos += 1;
            let (_, next) = read_u16_str(data, pos)?;
            pos = next;
        }
        pos = pos.checked_add(1)?; // skip 0x00 separator

        let (root_name, next) = read_u8_str(data, pos)?;
        pos = next;

        // Skip library version entries (`u8 len + name + u32 ver`) until `0x00`.
        while pos < data.len() && data[pos] != 0 {
            let (_, next) = read_u8_str(data, pos)?;
            pos = next.checked_add(4)?;
        }
        pos = pos.checked_add(1)?;

        // Parse class schemas (1-based IDs).
        let mut classes: Vec<YabxClassSchema> = Vec::new();
        while pos < data.len() && data[pos] != 0 {
            let (cname, next) = read_u8_str(data, pos)?;
            pos = next;
            if pos + 3 > data.len() {
                return None;
            }
            let base_id = u16::from_le_bytes([data[pos + 1], data[pos + 2]]);
            pos += 3;
            let mut fields = Vec::new();
            while pos < data.len() && data[pos] != 0 {
                let (fname, next) = read_u8_str(data, pos)?;
                pos = next;
                if pos + 3 > data.len() {
                    return None;
                }
                let fsize = data[pos + 1];
                pos += 3;
                fields.push((fname, fsize));
            }
            pos = pos.checked_add(1)?; // end of fields
            classes.push((cname, base_id, fields));
        }
        pos = pos.checked_add(1)?; // end of classes
        if pos + 4 > data.len() {
            return None;
        }
        let _pad = u16::from_le_bytes([data[pos], data[pos + 1]]);
        let obj_count = usize::from(u16::from_le_bytes([data[pos + 2], data[pos + 3]]));
        pos += 4;

        let mut objects = HashMap::with_capacity(obj_count);
        let mut order = Vec::with_capacity(obj_count);

        for idx in 0..obj_count {
            if pos + 6 > data.len() {
                break;
            }
            let cid = usize::from(u16::from_le_bytes([data[pos], data[pos + 1]]));
            let dlen = u32::from_le_bytes([data[pos + 2], data[pos + 3], data[pos + 4], data[pos + 5]]) as usize;
            pos += 6;
            let end = pos.checked_add(dlen)?;
            if end > data.len() || cid == 0 || cid > classes.len() {
                return None;
            }
            let cname = classes[cid - 1].0.clone();

            // Collect fields from subclass up through base classes.
            let mut field_defs: Vec<&(String, u8)> = Vec::new();
            let mut cur_cid = cid;
            let mut guard = 0usize;
            while cur_cid > 0 && cur_cid <= classes.len() && guard < 16 {
                guard += 1;
                for f in &classes[cur_cid - 1].2 {
                    field_defs.push(f);
                }
                cur_cid = usize::from(classes[cur_cid - 1].1);
            }

            let mut fields = HashMap::with_capacity(field_defs.len());
            let mut p = pos;
            for (fname, fsize) in field_defs {
                if p >= end {
                    break;
                }
                let val = match *fsize {
                    0 => {
                        if p + 4 > end {
                            break;
                        }
                        let blen = u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]) as usize;
                        p += 4;
                        if p + blen > end {
                            break;
                        }
                        let raw_v = &data[p..p + blen];
                        p += blen;
                        decode_var_field(raw_v)
                    }
                    1 => {
                        let v = data[p];
                        p += 1;
                        YabxValue::U8(v)
                    }
                    2 => {
                        if p + 2 > end {
                            break;
                        }
                        let v = u16::from_le_bytes([data[p], data[p + 1]]);
                        p += 2;
                        YabxValue::U16(v)
                    }
                    4 => {
                        if p + 4 > end {
                            break;
                        }
                        let v = u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]);
                        p += 4;
                        YabxValue::U32(v)
                    }
                    12 => {
                        if p + 12 > end {
                            break;
                        }
                        let v = [read_f32(data, p), read_f32(data, p + 4), read_f32(data, p + 8)];
                        p += 12;
                        YabxValue::Vec3(v)
                    }
                    16 => {
                        if p + 16 > end {
                            break;
                        }
                        let v = [
                            read_f32(data, p),
                            read_f32(data, p + 4),
                            read_f32(data, p + 8),
                            read_f32(data, p + 12),
                        ];
                        p += 16;
                        YabxValue::Vec4(v)
                    }
                    n => {
                        let sz = usize::from(n);
                        if p + sz > end {
                            break;
                        }
                        let v = data[p..p + sz].to_vec();
                        p += sz;
                        YabxValue::Bytes(v)
                    }
                };
                fields.insert(fname.clone(), val);
            }

            let obj_id = 0x2711_u16.wrapping_add(idx as u16);
            objects.insert(obj_id, YabxObject { id: obj_id, class_name: cname, fields });
            order.push(obj_id);
            pos = end;
        }

        Some(Self { root_name, objects, order })
    }
}

fn decode_var_field(raw: &[u8]) -> YabxValue {
    if raw.is_empty() {
        return YabxValue::Bytes(Vec::new());
    }
    if raw.len() >= 2 {
        let slen = usize::from(u16::from_le_bytes([raw[0], raw[1]]));
        if slen == 0 && raw.len() == 2 {
            return YabxValue::Str(String::new());
        }
        if slen > 0 && slen == raw.len() - 2 && raw.last() == Some(&0) {
            let s = String::from_utf8_lossy(&raw[2..raw.len() - 1]).into_owned();
            return YabxValue::Str(s);
        }
    }
    if raw.len() >= 4 {
        let cnt = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as usize;
        if cnt.checked_mul(2) == Some(raw.len() - 4) {
            let mut refs = Vec::with_capacity(cnt);
            for i in 0..cnt {
                let o = 4 + i * 2;
                refs.push(u16::from_le_bytes([raw[o], raw[o + 1]]));
            }
            return YabxValue::Refs(refs);
        }
    }
    YabxValue::Bytes(raw.to_vec())
}

fn read_u16_str(data: &[u8], pos: usize) -> Option<(String, usize)> {
    if pos + 2 > data.len() {
        return None;
    }
    let len = usize::from(u16::from_le_bytes([data[pos], data[pos + 1]]));
    let end = pos.checked_add(2)?.checked_add(len)?;
    if end > data.len() {
        return None;
    }
    let slice = data[pos + 2..end].strip_suffix(b"\0").unwrap_or(&data[pos + 2..end]);
    Some((String::from_utf8_lossy(slice).into_owned(), end))
}

fn read_u8_str(data: &[u8], pos: usize) -> Option<(String, usize)> {
    if pos >= data.len() {
        return None;
    }
    let len = usize::from(data[pos]);
    let end = pos.checked_add(1)?.checked_add(len)?;
    if end > data.len() {
        return None;
    }
    let slice = data[pos + 1..end].strip_suffix(b"\0").unwrap_or(&data[pos + 1..end]);
    Some((String::from_utf8_lossy(slice).into_owned(), end))
}

#[inline]
fn read_f32(data: &[u8], pos: usize) -> f32 {
    f32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]])
}
