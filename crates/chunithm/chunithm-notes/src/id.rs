//! Identity of chart objects across edits and undo history.

use std::sync::atomic::{AtomicU64, Ordering};

/// Next id to hand out. Ids only need to differ within one process, so a counter is enough.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// Process-unique identity of a note or chart event across edits and undo snapshots.
///
/// Cloning keeps the id so undo snapshots and selections track the same entity; creating a
/// derived copy (paste, duplicate, split) calls `renew_ids` to mint fresh ids. Ids are not
/// serialized and do not participate in domain equality (`PartialEq`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId(u64);

impl ObjectId {
    /// Creates an id that no other object in this process has.
    #[must_use]
    pub fn new() -> Self {
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for ObjectId {
    fn default() -> Self {
        Self::new()
    }
}
