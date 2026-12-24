//! Sonolus level resources in gzip containers.

// Rust guideline compliant 2026-10-09

use std::io::{self, Read, Write};

use flate2::{Compression, read::MultiGzDecoder, write::GzEncoder};

use crate::chart::{Engine, Level};

/// A compressed level retaining its exact original bytes until edited.
#[derive(Debug, Clone)]
pub struct Package<E> {
    level: Level<E>,
    original: Vec<u8>,
}

impl<E: Engine> Package<E> {
    /// Reads a gzip level with a caller-specified decoded byte budget.
    ///
    /// # Errors
    /// Rejects invalid gzip, oversized data, invalid UTF-8 and malformed levels.
    pub fn read(bytes: Vec<u8>, limit: u64) -> io::Result<Self> {
        let mut text = String::new();
        MultiGzDecoder::new(bytes.as_slice())
            .take(limit.saturating_add(1))
            .read_to_string(&mut text)?;
        if text.len() as u64 > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "level exceeds decoded byte budget",
            ));
        }
        let level =
            Level::parse(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Ok(Self {
            level,
            original: bytes,
        })
    }

    /// Returns the contained document.
    #[must_use]
    pub fn level(&self) -> &Level<E> {
        &self.level
    }

    /// Opens the document for editing and discards the cached compressed output.
    pub fn edit(&mut self) -> &mut Level<E> {
        self.original.clear();
        &mut self.level
    }

    /// Returns compressed bytes, regenerating engine data when edited.
    ///
    /// # Errors
    /// Reports compression errors.
    pub fn encode(&mut self) -> io::Result<&[u8]> {
        if self.original.is_empty() {
            let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(self.level.save().as_bytes())?;
            self.original = encoder.finish()?;
        }
        Ok(&self.original)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::Generic;

    #[test]
    fn compressed_edit_and_limits() {
        let text = br#"{"entities":[{"archetype":"Custom","data":[]}],"extra":1.00}"#;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(text).unwrap();
        let bytes = encoder.finish().unwrap();
        let read = Package::<Generic>::read;
        assert!(read(bytes.clone(), text.len() as u64 - 1).is_err());
        assert!(read(bytes[..bytes.len() - 1].to_vec(), 1024).is_err());
        let mut package = read(bytes.clone(), text.len() as u64).unwrap();
        assert_eq!(package.encode().unwrap(), bytes);
        package.edit().entities_mut()[0].set_reference("target", Some("0_Note"));
        let edited = read(package.encode().unwrap().to_vec(), 1024).unwrap();
        assert_eq!(
            edited.level().entities()[0]
                .reference("target")
                .unwrap()
                .raw(),
            "0_Note"
        );
        assert!(edited.level().to_json().contains("1.00"));
    }
}
