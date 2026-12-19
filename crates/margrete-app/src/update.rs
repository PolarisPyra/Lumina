//! One-click updates from the project's GitHub releases.
//!
//! Every push to main publishes a release tagged with its version, `YY.M.N`: the two-digit
//! year, the month, and a count that starts at 0 each month. A release carries one build per
//! platform, named by [`asset_name`]. [`check`] asks GitHub for the newest release and returns
//! it when it is newer than the running program; [`install`] downloads this platform's build,
//! checks it against the SHA-256 digest GitHub lists for it, and swaps it in next to the running
//! program, which moves aside until the next start removes it.
//!
//! A development build, version `0.0.0`, does not look for updates as it starts; Preferences >
//! Updates still checks when asked.

// Rust guideline compliant 2026-10-09

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest as _, Sha256};

/// The version of this build, which the release workflow sets.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The page listing every release and what changed in it.
pub(crate) const RELEASES: &str = "https://github.com/PolarisPyra/Lumina/releases";
/// The newest published release of the project.
const LATEST: &str = "https://api.github.com/repos/PolarisPyra/Lumina/releases/latest";
/// How the program names itself to GitHub, which turns away requests that do not.
const AGENT: &str = concat!("Lumina/", env!("CARGO_PKG_VERSION"));
/// The version a build from a checkout carries.
const DEVELOPMENT: &str = "0.0.0";
/// Largest build accepted, 512 MiB; a release build is far smaller.
const MAX_DOWNLOAD: u64 = 512 * 1024 * 1024;
/// Largest release description accepted from the API, 4 MiB.
const MAX_DESCRIPTION: u64 = 4 * 1024 * 1024;
/// Bytes read from the network between progress reports, 256 KiB.
const CHUNK: usize = 256 * 1024;

/// A release newer than the running program, with a build for this platform.
#[derive(Debug, Clone)]
pub(crate) struct Release {
    /// The release's version, as its tag names it without the leading `v`.
    pub version: String,
    /// Size of the build in bytes, as the release lists it.
    size: u64,
    /// Where the build for this platform downloads from.
    download: String,
    /// The build's SHA-256 digest in lowercase hex, when GitHub lists one.
    sha256: Option<String>,
}

/// Whether this is a build from a checkout rather than a release.
pub(crate) fn is_development() -> bool {
    VERSION == DEVELOPMENT
}

/// The newest release when it is newer than the running program and has a build for this
/// platform.
///
/// # Errors
///
/// When GitHub cannot be reached, answers with something other than a release, or the newer
/// release has no build for this platform.
pub(crate) fn check() -> io::Result<Option<Release>> {
    let body = ureq::get(LATEST)
        .header("User-Agent", AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(MAX_DESCRIPTION)
        .read_to_string()
        .map_err(io::Error::other)?;
    let release: serde_json::Value = serde_json::from_str(&body)?;
    let Some(tag) = release["tag_name"].as_str() else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "the latest release has no tag"));
    };
    let version = tag.trim_start_matches('v');
    if !is_newer(version, VERSION) {
        return Ok(None);
    }
    let name = asset_name();
    let asset = release["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|asset| asset["name"].as_str() == Some(name.as_str()))
        .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, format!("Lumina {version} has no build for this system")))?;
    let Some(download) = asset["browser_download_url"].as_str() else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "the release's build has no download link"));
    };
    Ok(Some(Release {
        version: version.to_owned(),
        size: asset["size"].as_u64().unwrap_or(0),
        download: download.to_owned(),
        sha256: asset["digest"].as_str().and_then(|digest| digest.strip_prefix("sha256:")).map(str::to_lowercase),
    }))
}

/// Downloads `release` and puts it where the running program is, which moves aside to
/// `<program>.old` until the next start removes it. Returns the program's path.
///
/// `progress` hears the bytes received so far and the total.
///
/// # Errors
///
/// When the download fails or does not match its digest, or the program's folder cannot be
/// written.
pub(crate) fn install(release: &Release, mut progress: impl FnMut(u64, u64)) -> io::Result<PathBuf> {
    let program = running_program()?;
    let staged = sibling(&program, "new");
    if let Err(error) = download(release, &staged, &mut progress) {
        let _ = fs::remove_file(&staged);
        return Err(error);
    }
    let previous = sibling(&program, "old");
    // An earlier update's leftover would block the rename on Windows.
    let _ = fs::remove_file(&previous);
    fs::rename(&program, &previous)?;
    if let Err(error) = fs::rename(&staged, &program) {
        fs::rename(&previous, &program)?;
        return Err(error);
    }
    Ok(program)
}

/// Writes `release`'s build to `target`, checking its digest, and makes it executable.
fn download(release: &Release, target: &Path, progress: &mut impl FnMut(u64, u64)) -> io::Result<()> {
    let mut response = ureq::get(&release.download).header("User-Agent", AGENT).call().map_err(io::Error::other)?;
    let total = response.body().content_length().unwrap_or(release.size);
    let mut reader = response.body_mut().with_config().limit(MAX_DOWNLOAD).reader();
    let mut file = fs::File::create(target)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; CHUNK];
    let mut received = 0;
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        file.write_all(&buffer[..read])?;
        received += read as u64;
        progress(received, total);
    }
    file.sync_all()?;
    drop(file);
    if let Some(expected) = &release.sha256 {
        let actual = hasher.finalize().iter().fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
        if &actual != expected {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "the download was damaged; try again"));
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(target, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// Starts the installed program at `program`.
///
/// # Errors
///
/// When the program cannot be started.
pub(crate) fn relaunch(program: &Path) -> io::Result<()> {
    Command::new(program).spawn().map(drop)
}

/// Removes the program the last update moved aside, when there is one.
///
/// # Errors
///
/// When it is there but cannot be removed, as while the old program still runs.
pub(crate) fn clear_previous() -> io::Result<()> {
    let previous = sibling(&running_program()?, "old");
    match fs::remove_file(previous) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// The running program's path, without the marker Linux adds once it is replaced.
fn running_program() -> io::Result<PathBuf> {
    let program = std::env::current_exe()?;
    Ok(program.to_str().and_then(|path| path.strip_suffix(" (deleted)")).map_or_else(|| program.clone(), PathBuf::from))
}

/// The release build for this platform: `lumina-<os>-<arch>` with the platform's executable
/// suffix, as `lumina-windows-x86_64.exe` or `lumina-linux-x86_64`.
fn asset_name() -> String {
    format!("lumina-{}-{}{}", std::env::consts::OS, std::env::consts::ARCH, std::env::consts::EXE_SUFFIX)
}

/// `program` with `.suffix` added to its file name.
fn sibling(program: &Path, suffix: &str) -> PathBuf {
    let mut name = program.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{suffix}"));
    program.with_file_name(name)
}

/// Whether the dotted version `candidate` comes after `current`, compared number by number;
/// a `-pre` or `+build` suffix is ignored.
fn is_newer(candidate: &str, current: &str) -> bool {
    let parts = |version: &str| -> Option<Vec<u64>> {
        version.split(['-', '+']).next()?.split('.').map(|part| part.parse().ok()).collect()
    };
    matches!((parts(candidate), parts(current)), (Some(candidate), Some(current)) if candidate > current)
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn versions_order_by_year_month_then_count() {
        assert!(is_newer("26.12.1", "26.12.0"));
        assert!(is_newer("27.1.0", "26.12.9"));
        assert!(is_newer("26.12.10", "26.12.9"));
        assert!(!is_newer("26.12.0", "26.12.0"));
        assert!(!is_newer("26.11.5", "26.12.0"));
        assert!(is_newer("26.12.0", "0.0.0"));
    }

    #[test]
    fn malformed_versions_are_never_newer() {
        assert!(!is_newer("main-5043-1", "26.12.0"));
        assert!(!is_newer("26.x.1", "0.0.0"));
    }
}
