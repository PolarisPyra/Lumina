//! Margrete's native `.mgxc` chart format (binary container, versions 1–4).
//!
//! See `docs/formats.md` §1 for the byte layout.

// Rust guideline compliant 2026-10-09

mod field;
mod read;
mod write;

pub use read::read;
pub use write::write;

/// File signature.
const MAGIC: [u8; 4] = *b"MGXC";
/// Oldest container version Margrete 1.9.3 still loads.
const MIN_VERSION: i32 = 1;
/// Version Margrete 1.9.3 writes, and the newest it loads.
const MAX_VERSION: i32 = 4;
/// Note record size for `dat2` (versions 2–4), excluding the AIR-CRUSH interval.
const NOTE_RECORD_LENGTH: usize = 20;
/// Note record size in the legacy `data` block (version 1).
const NOTE_RECORD_LENGTH_V1: usize = 16;
/// `HSCL` value Margrete writes; stored heights are scaled by this over the file's `HSCL`.
const HEIGHT_SCALE_REFERENCE: f64 = 10.0;

/// Block and record tags.
mod tags {
    pub(super) const METADATA: [u8; 4] = *b"meta";
    pub(super) const EVNT: [u8; 4] = *b"evnt";
    pub(super) const DAT2: [u8; 4] = *b"dat2";
    pub(super) const DATA: [u8; 4] = *b"data";
    pub(super) const HSCL: [u8; 4] = *b"HSCL";
    pub(super) const END: [u8; 4] = [0; 4];
    pub(super) const BEAT: [u8; 4] = *b"beat";
    pub(super) const BPM: [u8; 4] = *b"bpm ";
    pub(super) const SMOD: [u8; 4] = *b"smod";
    pub(super) const TIL: [u8; 4] = *b"til ";
    pub(super) const BMRK: [u8; 4] = *b"bmrk";
    pub(super) const MBKM: [u8; 4] = *b"mbkm";
    pub(super) const RIMG: [u8; 4] = *b"rimg";
}
