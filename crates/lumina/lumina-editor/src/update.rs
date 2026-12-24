//! One-click updates from the project's GitHub releases, on the channel the user follows.
//!
//! Lumina ships on three channels, steadiest first: Stable releases, tagged `YY.M.N` (the
//! two-digit year, the month, and a count that starts at 0 each month); Previews of what comes
//! next, `YY.M.N-pre.K`; and Nightly builds of main, `YY.M.N-nightly.YYYYMMDD.RUN`, which all
//! share the `nightly` release and name their version in its title. A preview or nightly is a
//! prerelease of the Stable version that follows it, so it sorts below that release.
//!
//! A release carries one build per platform, named by [`asset_name`]. [`check`] finds the
//! newest release of a [`Channel`] and returns it when it should replace the running program;
//! [`install`] downloads this platform's build, checks it against the SHA-256 digest GitHub
//! lists for it, and swaps it in next to the running program, which moves aside until the next
//! start removes it.
//!
//! A development build, version `0.0.0`, treats every release as newer, so it offers the newest
//! release like any other build.

// Rust guideline compliant 2026-10-09

use std::cmp::Ordering;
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
/// The project's releases in GitHub's API.
const API: &str = "https://api.github.com/repos/PolarisPyra/Lumina/releases";
/// The release every nightly build replaces the files of.
const NIGHTLY_TAG: &str = "nightly";
/// How many of the newest releases a Preview check looks through.
const RECENT_RELEASES: usize = 30;
/// The file in the data folder that holds the chosen channel's name.
const CHANNEL_FILE: &str = "update-channel";
/// How the program names itself to GitHub, which turns away requests that do not.
const AGENT: &str = concat!("Lumina/", env!("CARGO_PKG_VERSION"));
/// The version a build from a checkout carries.
const DEVELOPMENT: &str = "0.0.0";
/// Largest build accepted, 512 MiB; a release build is far smaller.
const MAX_DOWNLOAD: u64 = 512 * 1024 * 1024;
/// Largest answer accepted from the API, 4 MiB.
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

/// Where a copy takes its updates from, ordered steadiest first: `Stable < Preview < Nightly`.
///
/// A copy that moves to a steadier channel takes that channel's newest release even when its
/// version is lower than the one it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Channel {
    /// Releases that have been out as a preview first, such as `26.12.3`.
    Stable,
    /// Builds of main cut on request, such as `26.12.3-pre.2`.
    Preview,
    /// Daily builds of main, such as `26.12.3-nightly.20261219.12`.
    Nightly,
}

impl Channel {
    /// Every channel, steadiest first, in the order Preferences lists them.
    pub(crate) const ALL: [Self; 3] = [Self::Stable, Self::Preview, Self::Nightly];

    /// The name saved in the channel file.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Preview => "preview",
            Self::Nightly => "nightly",
        }
    }

    /// The channel a saved name stands for.
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|channel| channel.as_str() == name.trim())
    }

    /// The channel `version` was built for: `-pre.*` is Preview, any other prerelease Nightly,
    /// and a version without one, or no version at all, Stable.
    pub(crate) fn of_version(version: &str) -> Self {
        match Version::parse(version) {
            Some(version) if version.pre.is_empty() => Self::Stable,
            Some(version) if version.pre.first() == Some(&Identifier::Text("pre".to_owned())) => {
                Self::Preview
            }
            Some(_) => Self::Nightly,
            None => Self::Stable,
        }
    }
}

/// Whether this is a build from a checkout rather than a release.
pub(crate) fn is_development() -> bool {
    VERSION == DEVELOPMENT
}

/// The channel this copy follows: the one saved in Preferences, else the one it was built for.
pub(crate) fn channel() -> Channel {
    fs::read_to_string(crate::settings::data_directory().join(CHANNEL_FILE))
        .ok()
        .and_then(|name| Channel::from_name(&name))
        .unwrap_or_else(|| Channel::of_version(VERSION))
}

/// Saves `channel` as the one this copy follows.
///
/// # Errors
///
/// When the data folder cannot be written.
pub(crate) fn set_channel(channel: Channel) -> io::Result<()> {
    let directory = crate::settings::data_directory();
    fs::create_dir_all(&directory)?;
    fs::write(directory.join(CHANNEL_FILE), channel.as_str())
}

/// The newest release on `channel` when it should replace the running program and has a build
/// for this platform.
///
/// Stable reads the latest release. Preview takes the newest preview or Stable release, so a
/// Stable release that follows a preview reaches it too. Nightly reads the `nightly` release.
///
/// # Errors
///
/// When GitHub cannot be reached, answers with something other than a release, the channel has
/// no release yet, or the release has no build for this platform.
pub(crate) fn check(channel: Channel) -> io::Result<Option<Release>> {
    let release = match channel {
        Channel::Stable => fetch(&format!("{API}/latest"))?,
        Channel::Nightly => fetch(&format!("{API}/tags/{NIGHTLY_TAG}"))?,
        Channel::Preview => {
            let releases = fetch(&format!("{API}?per_page={RECENT_RELEASES}"))?;
            releases
                .as_array()
                .into_iter()
                .flatten()
                .filter(|release| !release["draft"].as_bool().unwrap_or(false))
                .filter_map(|release| Some((Version::parse(&release_version(release)?)?, release)))
                .filter(|(version, _)| Channel::of_version(&version.text) <= Channel::Preview)
                .max_by(|(a, _), (b, _)| a.cmp(b))
                .map(|(_, release)| release.clone())
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "there is no preview yet"))?
        }
    };
    let Some(version) = release_version(&release) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the release does not name its version",
        ));
    };
    if !replaces(&version, VERSION, channel) {
        return Ok(None);
    }
    let name = asset_name();
    let asset = release["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|asset| asset["name"].as_str() == Some(name.as_str()))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::Unsupported,
                format!("Lumina {version} has no build for this system"),
            )
        })?;
    let Some(download) = asset["browser_download_url"].as_str() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the release's build has no download link",
        ));
    };
    Ok(Some(Release {
        version,
        size: asset["size"].as_u64().unwrap_or(0),
        download: download.to_owned(),
        sha256: asset["digest"]
            .as_str()
            .and_then(|digest| digest.strip_prefix("sha256:"))
            .map(str::to_lowercase),
    }))
}

/// GitHub's answer at `url`, as JSON.
fn fetch(url: &str) -> io::Result<serde_json::Value> {
    let body = ureq::get(url)
        .header("User-Agent", AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(MAX_DESCRIPTION)
        .read_to_string()
        .map_err(io::Error::other)?;
    Ok(serde_json::from_str(&body)?)
}

/// The version a release carries: its tag without a leading `v`, or for the `nightly` release,
/// whose tag moves from build to build, its title after "Lumina ".
fn release_version(release: &serde_json::Value) -> Option<String> {
    let tag = release["tag_name"].as_str()?;
    let version = if tag == NIGHTLY_TAG {
        release["name"].as_str()?.strip_prefix("Lumina ")?
    } else {
        tag
    };
    let version = version.trim().trim_start_matches('v');
    Version::parse(version).map(|_| version.to_owned())
}

/// Whether a copy running `current` on `channel` should move to the channel's newest release,
/// `latest`: it is newer, or `current` was built for a less steady channel.
///
/// A nightly can be ahead of the newest preview or Stable release, so a copy switched to one of
/// those channels takes its newest release even though its version is lower.
fn replaces(latest: &str, current: &str, channel: Channel) -> bool {
    let Some(latest) = Version::parse(latest) else {
        return false;
    };
    match Version::parse(current) {
        Some(current) => latest > current || Channel::of_version(&current.text) > channel,
        None => false,
    }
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
pub(crate) fn install(
    release: &Release,
    mut progress: impl FnMut(u64, u64),
) -> io::Result<PathBuf> {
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
fn download(
    release: &Release,
    target: &Path,
    progress: &mut impl FnMut(u64, u64),
) -> io::Result<()> {
    let mut response = ureq::get(&release.download)
        .header("User-Agent", AGENT)
        .call()
        .map_err(io::Error::other)?;
    let total = response.body().content_length().unwrap_or(release.size);
    let mut reader = response
        .body_mut()
        .with_config()
        .limit(MAX_DOWNLOAD)
        .reader();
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
        let actual = hasher
            .finalize()
            .iter()
            .fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            });
        if &actual != expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the download was damaged; try again",
            ));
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
    Ok(program
        .to_str()
        .and_then(|path| path.strip_suffix(" (deleted)"))
        .map_or_else(|| program.clone(), PathBuf::from))
}

/// The release build for this platform: `lumina-<os>-<arch>` with the platform's executable
/// suffix, as `lumina-windows-x86_64.exe` or `lumina-linux-x86_64`.
fn asset_name() -> String {
    format!(
        "lumina-{}-{}{}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::env::consts::EXE_SUFFIX
    )
}

/// `program` with `.suffix` added to its file name.
fn sibling(program: &Path, suffix: &str) -> PathBuf {
    let mut name = program.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{suffix}"));
    program.with_file_name(name)
}

/// A dotted prerelease part, compared as semver compares them: numbers by value and below text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Identifier {
    /// A part of digits only.
    Number(u64),
    /// Any other part.
    Text(String),
}

/// A version such as `26.12.3`, `26.12.3-pre.2` or `26.12.3-nightly.20261219.12`, ordered as
/// semver orders them: by the dotted numbers, then a prerelease below the release it leads to.
/// A `+build` suffix is ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    /// The version as written, without its build suffix.
    text: String,
    /// The dotted numbers before any `-`.
    core: Vec<u64>,
    /// The dotted parts after the first `-`; empty for a release.
    pre: Vec<Identifier>,
}

impl Version {
    /// `text` read as a version; `None` when its numbers are not all numbers.
    fn parse(text: &str) -> Option<Self> {
        let text = text.split('+').next()?;
        let (core, pre) = text
            .split_once('-')
            .map_or((text, None), |(core, pre)| (core, Some(pre)));
        let core = core
            .split('.')
            .map(|part| part.parse().ok())
            .collect::<Option<Vec<u64>>>()?;
        let pre = pre.map_or_else(Vec::new, |pre| {
            pre.split('.')
                .map(|part| {
                    part.parse()
                        .map_or_else(|_| Identifier::Text(part.to_owned()), Identifier::Number)
                })
                .collect()
        });
        Some(Self {
            text: text.to_owned(),
            core,
            pre,
        })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::{Channel, replaces};

    #[test]
    fn versions_order_by_year_month_then_count() {
        assert!(replaces("26.12.1", "26.12.0", Channel::Stable));
        assert!(replaces("27.1.0", "26.12.9", Channel::Stable));
        assert!(replaces("26.12.10", "26.12.9", Channel::Stable));
        assert!(!replaces("26.12.0", "26.12.0", Channel::Stable));
        assert!(!replaces("26.11.5", "26.12.0", Channel::Stable));
        assert!(replaces("26.12.0", "0.0.0", Channel::Stable));
    }

    #[test]
    fn a_prerelease_sorts_below_its_release_and_above_the_one_before() {
        assert!(replaces("26.12.3", "26.12.3-pre.2", Channel::Preview));
        assert!(replaces("26.12.3-pre.1", "26.12.2", Channel::Preview));
        assert!(replaces(
            "26.12.3-pre.10",
            "26.12.3-pre.9",
            Channel::Preview
        ));
        assert!(!replaces("26.12.3-pre.1", "26.12.3", Channel::Preview));
        assert!(replaces(
            "26.12.3-nightly.20261220.5",
            "26.12.3-nightly.20261219.9",
            Channel::Nightly
        ));
        assert!(!replaces(
            "26.12.3-nightly.20261219.9",
            "26.12.3-nightly.20261219.9",
            Channel::Nightly
        ));
    }

    #[test]
    fn moving_to_a_steadier_channel_takes_its_release() {
        assert!(replaces(
            "26.12.2",
            "26.12.3-nightly.20261219.9",
            Channel::Stable
        ));
        assert!(replaces(
            "26.12.3-pre.1",
            "26.12.4-nightly.20261219.9",
            Channel::Preview
        ));
        assert!(!replaces("26.12.2", "26.12.3-pre.1", Channel::Preview));
        assert!(!replaces(
            "26.12.3-nightly.20261219.9",
            "26.12.3",
            Channel::Nightly
        ));
    }

    #[test]
    fn channels_follow_the_prerelease() {
        assert_eq!(Channel::of_version("26.12.3"), Channel::Stable);
        assert_eq!(Channel::of_version("26.12.3-pre.2"), Channel::Preview);
        assert_eq!(
            Channel::of_version("26.12.3-nightly.20261219.12"),
            Channel::Nightly
        );
        assert_eq!(Channel::of_version("0.0.0"), Channel::Stable);
        assert_eq!(Channel::from_name(" preview\n"), Some(Channel::Preview));
    }

    #[test]
    fn malformed_versions_are_never_newer() {
        assert!(!replaces("main-5043-1", "26.12.0", Channel::Stable));
        assert!(!replaces("26.x.1", "0.0.0", Channel::Stable));
    }
}
