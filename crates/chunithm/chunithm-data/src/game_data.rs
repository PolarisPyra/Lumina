//! One scanned game folder and the process-wide cache of it.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use crate::catalog::ChunithmCatalog;
use crate::database::ChunithmDatabase;
use crate::installation::{ChunithmRoots, resolve_chunithm_roots};

/// The metadata of one CHUNITHM game folder.
#[derive(Debug)]
pub struct GameData {
    pub roots: ChunithmRoots,
    pub catalog: Arc<ChunithmCatalog>,
    pub database: Arc<ChunithmDatabase>,
}

/// The folder last asked for, with `None` when it is not a game folder.
struct CachedFolder {
    folder: String,
    data: Option<Arc<GameData>>,
}

static CACHE: Mutex<Option<CachedFolder>> = Mutex::new(None);

impl GameData {
    /// Opens `folder`, reusing the persistent disk cache for the catalog when up to date.
    /// Returns `None` when `folder` holds no CHUNITHM data.
    #[must_use]
    pub fn open(folder: &Path) -> Option<Self> {
        let roots = resolve_chunithm_roots(folder)?;
        let (catalog, database) = std::thread::scope(|scope| {
            let db_handle = scope.spawn(|| Arc::new(ChunithmDatabase::load(&roots)));
            let catalog = Arc::new(ChunithmCatalog::load_or_scan(&roots));
            let database = db_handle.join().unwrap_or_else(|_| Arc::new(ChunithmDatabase::load(&roots)));
            (catalog, database)
        });
        Some(Self { roots, catalog, database })
    }

    /// Forces a fresh parallel scan of `folder` and updates the persistent disk cache.
    #[must_use]
    pub fn open_fresh(folder: &Path) -> Option<Self> {
        let roots = resolve_chunithm_roots(folder)?;
        let (catalog, database) = std::thread::scope(|scope| {
            let db_handle = scope.spawn(|| Arc::new(ChunithmDatabase::load(&roots)));
            let catalog = Arc::new(ChunithmCatalog::rescan(&roots));
            let database = db_handle.join().unwrap_or_else(|_| Arc::new(ChunithmDatabase::load(&roots)));
            (catalog, database)
        });
        Some(Self { roots, catalog, database })
    }

    /// The data of `folder`, loaded from cache on the first call and whenever the folder changes.
    #[must_use]
    pub fn for_folder(folder: &str) -> Option<Arc<Self>> {
        let folder = folder.trim();
        if folder.is_empty() {
            return None;
        }
        if let Some(cached) = CACHE.lock().unwrap_or_else(PoisonError::into_inner).as_ref()
            && cached.folder == folder
        {
            return cached.data.clone();
        }
        let data = Self::open(Path::new(folder)).map(Arc::new);
        *CACHE.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(CachedFolder { folder: folder.to_owned(), data: data.clone() });
        data
    }

    /// Scans `folder` again (bypassing the disk cache) and replaces the cached data; an empty
    /// `folder` clears it.
    pub fn rescan(folder: &str) -> Option<Arc<Self>> {
        let folder = folder.trim();
        let data = if folder.is_empty() { None } else { Self::open_fresh(Path::new(folder)).map(Arc::new) };
        *CACHE.lock().unwrap_or_else(PoisonError::into_inner) =
            (!folder.is_empty()).then(|| CachedFolder { folder: folder.to_owned(), data: data.clone() });
        data
    }
}
