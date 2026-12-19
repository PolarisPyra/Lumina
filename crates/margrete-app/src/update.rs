//! One-click updates from the project's GitHub releases.
//!
//! The newest release is looked up as the window opens. Installing it downloads the release's
//! build for this platform next to the running program, swaps it in, and starts it once the
//! window has closed. A release carries one build per platform, named by [`asset_name`].

// Rust guideline compliant 2026-12-19

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The newest published release of the project.
const LATEST: &str = "https://api.github.com/repos/PolarisPyra/Lumina/releases/latest";
/// How the program names itself to GitHub, which turns away requests that do not.
const AGENT: &str = concat!("Lumina/", env!("CARGO_PKG_VERSION"));

/// A release newer than the running program, with a build for this platform.
#[derive(Debug, Clone)]
pub(crate) struct Release {
    /// The release's version, as its tag names it without the leading `v`.
    pub version: String,
    /// Where the build for this platform downloads from.
    download: String,
}

/// The newest release when it is newer than the running program and has a build for this
/// platform.
///
/// # Errors
///
/// When GitHub cannot be reached or answers with something other than a release.
pub(crate) fn check() -> io::Result<Option<Release>> {
    let body = ureq::get(LATEST)
        .header("User-Agent", AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .read_to_string()
        .map_err(io::Error::other)?;
    let release: serde_json::Value = serde_json::from_str(&body)?;
    let Some(tag) = release["tag_name"].as_str() else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "the latest release has no tag"));
    };
    let version = tag.trim_start_matches('v');
    if !is_newer(version, env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    let name = asset_name();
    let download = release["assets"].as_array().into_iter().flatten().find_map(|asset| {
        (asset["name"].as_str() == Some(name.as_str()))
            .then(|| asset["browser_download_url"].as_str().map(str::to_owned))
            .flatten()
    });
    Ok(download.map(|download| Release { version: version.to_owned(), download }))
}

/// Downloads `release` and puts it where the running program is, which moves aside to
/// `<program>.old` until the next start removes it. Returns the program's path.
///
/// # Errors
///
/// When the download fails or the program's folder cannot be written.
pub(crate) fn install(release: &Release) -> io::Result<PathBuf> {
    let program = std::env::current_exe()?;
    let staged = sibling(&program, "new");
    let mut response = ureq::get(&release.download).header("User-Agent", AGENT).call().map_err(io::Error::other)?;
    let mut file = std::fs::File::create(&staged)?;
    io::copy(&mut response.body_mut().as_reader(), &mut file)?;
    file.sync_all()?;
    drop(file);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
    }
    let previous = sibling(&program, "old");
    std::fs::rename(&program, &previous)?;
    if let Err(error) = std::fs::rename(&staged, &program) {
        std::fs::rename(&previous, &program)?;
        return Err(error);
    }
    Ok(program)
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
    let previous = sibling(&std::env::current_exe()?, "old");
    match std::fs::remove_file(previous) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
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

/// Whether the dotted version `candidate` comes after `current`, compared number by number.
fn is_newer(candidate: &str, current: &str) -> bool {
    let parts = |version: &str| -> Option<Vec<u64>> { version.split('.').map(|part| part.parse().ok()).collect() };
    matches!((parts(candidate), parts(current)), (Some(candidate), Some(current)) if candidate > current)
}
