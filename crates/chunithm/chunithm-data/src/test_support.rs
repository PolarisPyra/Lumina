//! Access to a real game folder for tests.

use std::path::PathBuf;

/// The install named by `CHUNITHM_DATA_DIR`; `None` skips the tests that need one.
pub(crate) fn game_folder() -> Option<PathBuf> {
    std::env::var_os("CHUNITHM_DATA_DIR").map(PathBuf::from)
}
