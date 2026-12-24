//! Byte cursor and the typed `Field` / `WideField` encodings of `.mgxc` (see `docs/formats.md` §1.2).

// Rust guideline compliant 2026-10-09

use chunithm_charting::format_error::{ErrorKind, FormatError};

/// Field type id for an inline `i16` value (also accepted: 0).
const TYPE_INLINE: i16 = 1;
/// Field type id for a trailing `i32`.
const TYPE_I32: i16 = 2;
/// Field type id for a trailing `f64`.
const TYPE_F64: i16 = 3;
/// Field type id for trailing UTF-8 text whose byte length is the attr.
const TYPE_STRING: i16 = 4;

/// A decoded `Field` or `WideField` value.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Int(i32),
    Float(f64),
    Text(String),
}

/// Little-endian reader over an in-memory buffer that reports absolute file offsets.
#[derive(Debug)]
pub(crate) struct Cursor<'a> {
    data: &'a [u8],
    position: usize,
    /// Offset of `data[0]` in the file, for error messages.
    base: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(data: &'a [u8], base: usize) -> Self {
        Self { data, position: 0, base }
    }

    pub(crate) fn offset(&self) -> u64 {
        (self.base + self.position) as u64
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.position >= self.data.len()
    }

    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], FormatError> {
        let end = self.position.checked_add(n).filter(|e| *e <= self.data.len()).ok_or_else(|| {
            FormatError::new(ErrorKind::Truncated { wanted: n - (self.data.len() - self.position) }, Some(self.offset()))
        })?;
        let out = &self.data[self.position..end];
        self.position = end;
        Ok(out)
    }

    /// Splits off the next `n` bytes as an independent cursor (a block payload).
    pub(crate) fn sub(&mut self, n: usize) -> Result<Cursor<'a>, FormatError> {
        let base = self.base + self.position;
        Ok(Cursor::new(self.take(n)?, base))
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], FormatError> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    pub(crate) fn tag(&mut self) -> Result<[u8; 4], FormatError> {
        self.array()
    }

    pub(crate) fn u8(&mut self) -> Result<u8, FormatError> {
        Ok(self.array::<1>()?[0])
    }

    pub(crate) fn i8(&mut self) -> Result<i8, FormatError> {
        Ok(i8::from_le_bytes(self.array()?))
    }

    pub(crate) fn i16(&mut self) -> Result<i16, FormatError> {
        Ok(i16::from_le_bytes(self.array()?))
    }

    pub(crate) fn u16(&mut self) -> Result<u16, FormatError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    pub(crate) fn i32(&mut self) -> Result<i32, FormatError> {
        Ok(i32::from_le_bytes(self.array()?))
    }

    pub(crate) fn f64(&mut self) -> Result<f64, FormatError> {
        Ok(f64::from_le_bytes(self.array()?))
    }

    fn text(&mut self, length: usize) -> Result<String, FormatError> {
        let at = self.offset();
        let bytes = self.take(length)?;
        String::from_utf8(bytes.to_vec()).map_err(|e| FormatError::malformed(format!("invalid UTF-8 text: {e}"), at))
    }

    /// Reads a `Field`: `i16 type`, `i16 attribute`, payload.
    pub(crate) fn field(&mut self) -> Result<Value, FormatError> {
        let at = self.offset();
        let ty = self.i16()?;
        let attribute = self.i16()?;
        match ty {
            0 | TYPE_INLINE => Ok(Value::Int(i32::from(attribute))),
            TYPE_I32 => Ok(Value::Int(self.i32()?)),
            TYPE_F64 => Ok(Value::Float(self.f64()?)),
            // The attr is the byte length, reinterpreted as unsigned.
            TYPE_STRING => self.text(usize::from(attribute as u16)).map(Value::Text),
            _ => Err(FormatError::malformed(format!("unknown field type {ty}"), at)),
        }
    }

    /// Reads a `WideField`: `i32 type`, `i32 length`, UTF-8 text when the type is 4.
    pub(crate) fn wide_field(&mut self) -> Result<Value, FormatError> {
        let at = self.offset();
        let ty = self.i32()?;
        let length = self.i32()?;
        if ty == i32::from(TYPE_STRING) {
            let length = usize::try_from(length).map_err(|_negative| FormatError::malformed("negative text length", at))?;
            self.text(length).map(Value::Text)
        } else {
            Ok(Value::Int(length))
        }
    }

    pub(crate) fn field_int(&mut self, what: &str) -> Result<i32, FormatError> {
        let at = self.offset();
        match self.field()? {
            Value::Int(v) => Ok(v),
            // Margrete truncates doubles stored where an integer is expected.
            Value::Float(v) => Ok(v as i32),
            Value::Text(_) => Err(FormatError::malformed(format!("{what}: expected a number, found text"), at)),
        }
    }

    pub(crate) fn field_float(&mut self, what: &str) -> Result<f64, FormatError> {
        let at = self.offset();
        match self.field()? {
            Value::Int(v) => Ok(f64::from(v)),
            Value::Float(v) => Ok(v),
            Value::Text(_) => Err(FormatError::malformed(format!("{what}: expected a number, found text"), at)),
        }
    }

    pub(crate) fn wide_text(&mut self, what: &str) -> Result<String, FormatError> {
        let at = self.offset();
        match self.wide_field()? {
            Value::Text(s) => Ok(s),
            Value::Int(_) | Value::Float(_) => Err(FormatError::malformed(format!("{what}: expected text"), at)),
        }
    }
}

/// Appends little-endian `.mgxc` encodings to a byte buffer.
#[derive(Debug, Default)]
pub(crate) struct Sink {
    pub(crate) buffer: Vec<u8>,
}

impl Sink {
    pub(crate) fn bytes(&mut self, b: &[u8]) {
        self.buffer.extend_from_slice(b);
    }

    pub(crate) fn i32(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }

    fn header(&mut self, ty: i16, attribute: i16) {
        self.bytes(&ty.to_le_bytes());
        self.bytes(&attribute.to_le_bytes());
    }

    /// Writes an integer as an inline field when it fits in `i16`, as Margrete does.
    pub(crate) fn field_int(&mut self, v: i32) {
        if let Ok(small) = i16::try_from(v) {
            self.header(TYPE_INLINE, small);
        } else {
            self.header(TYPE_I32, 0);
            self.i32(v);
        }
    }

    pub(crate) fn field_bool(&mut self, v: bool) {
        self.field_int(i32::from(v));
    }

    pub(crate) fn field_float(&mut self, v: f64) {
        self.header(TYPE_F64, 0);
        self.bytes(&v.to_le_bytes());
    }

    /// Writes text; Margrete's length field is 16 bits, so longer text is cut at a char boundary.
    pub(crate) fn field_text(&mut self, s: &str) {
        let mut end = s.len().min(usize::from(u16::MAX));
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        self.header(TYPE_STRING, end as u16 as i16);
        self.bytes(&s.as_bytes()[..end]);
    }

    pub(crate) fn wide_text(&mut self, s: &str) {
        self.i32(i32::from(TYPE_STRING));
        self.i32(i32::try_from(s.len()).unwrap_or(i32::MAX));
        self.bytes(s.as_bytes());
    }
}
