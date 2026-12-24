//! Identity of chart objects across edits.

// Rust guideline compliant 2026-10-09

use std::sync::atomic::{AtomicU64, Ordering};

/// Next id to hand out. Ids only need to differ within one process, so a counter is enough.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// Which object a note or event is, whatever its fields say.
///
/// Margrete keeps chart objects behind `shared_ptr`s, and a view's selection holds those
/// pointers: it follows an object that an edit changes in place and the undo records keep a
/// deleted object to put it back. The port's chart is a value, so each object carries an id
/// instead. A clone keeps the id, as the undo snapshots must; whatever makes a new object from
/// an old one (paste, copy and the like) gives it a new id. Ids are not saved, and they take no
/// part in comparing notes or events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId(u64);

impl ObjectId {
    /// Creates an id that no other object has.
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
