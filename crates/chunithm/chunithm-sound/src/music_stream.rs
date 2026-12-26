//! The streamed music of the game: an HCA file, alone or in an AWB wave bank.

// Rust guideline compliant 2026-12-24

use std::io;

use lumina_audio::Decoder;

use crate::hca::{CHUNITHM_KEY, HcaStream};

/// The signature of an AWB (AFS2) wave bank.
const AWB_SIGNATURE: &[u8] = b"AFS2";
/// The signature of an HCA file; encrypted files set the top bit of its letters.
const HCA_SIGNATURE: [u8; 4] = *b"HCA\0";
const HCA_LETTER_MASK: u8 = 0x7f;

/// Whether `data` starts like the game's streamed music.
#[must_use]
pub fn is_music_stream(data: &[u8]) -> bool {
    data.starts_with(AWB_SIGNATURE)
        || data
            .first_chunk::<4>()
            .is_some_and(|head| head.map(|byte| byte & HCA_LETTER_MASK) == HCA_SIGNATURE)
}

/// Opens the first stream of `data`.
///
/// # Errors
///
/// Fails when `data` is not an HCA stream of the game.
pub fn open_music_stream(data: Vec<u8>) -> io::Result<Decoder> {
    let stream = HcaStream::open(data, 0, CHUNITHM_KEY)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(Decoder::from_source(Box::new(stream)))
}
