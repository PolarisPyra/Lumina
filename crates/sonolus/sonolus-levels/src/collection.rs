//! Sonolus collection packages: the `.scp` ZIP archives that hold levels with their music.

// Rust guideline compliant 2026-12-24

use std::fmt::Write as _;
use std::io::Read as _;
use std::path::Path;

/// Signature of a central directory record.
const DIRECTORY_SIGNATURE: &[u8] = b"PK\x01\x02";
/// Bytes of a central directory record before its name.
const DIRECTORY_HEADER: usize = 46;
/// Signature of a local file record.
const LOCAL_SIGNATURE: &[u8] = b"PK\x03\x04";
/// Bytes of a local file record before its name.
const LOCAL_HEADER: usize = 30;
/// Field offsets in a central directory record.
mod directory_record {
    pub const METHOD: usize = 10;
    pub const PACKED_SIZE: usize = 20;
    pub const NAME_LENGTH: usize = 28;
    pub const EXTRA_LENGTH: usize = 30;
    pub const COMMENT_LENGTH: usize = 32;
    /// Where the file's local record starts in the archive.
    pub const LOCAL_RECORD: usize = 42;
}
/// Field offsets in a local file record.
mod local_record {
    pub const METHOD: usize = 8;
    pub const PACKED_SIZE: usize = 18;
    pub const NAME_LENGTH: usize = 26;
    pub const EXTRA_LENGTH: usize = 28;
}
/// ZIP compression methods the packages use.
const METHOD_STORED: u16 = 0;
const METHOD_DEFLATED: u16 = 8;

/// The first level of a collection package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection {
    /// The level data as stored: JSON, usually compressed with gzip.
    pub level_data: Vec<u8>,
    /// The music file.
    pub music: Option<Vec<u8>>,
    /// The cover image file.
    pub cover: Option<Vec<u8>>,
    /// Title, artists and rating, as one line.
    pub title: Option<String>,
}

/// The files of a level met so far while walking an archive.
#[derive(Default)]
struct Found {
    level_data: Option<Vec<u8>>,
    /// Level data outside the `levels` folder, used when there is none inside.
    loose_data: Option<Vec<u8>>,
    music: Option<Vec<u8>>,
    cover: Option<Vec<u8>>,
    title: Option<String>,
}

impl Collection {
    /// Reads the `archive`, or `None` when it holds no level.
    ///
    /// An archive without a central directory (one cut short) is read by its local records.
    #[must_use]
    pub fn read(archive: &[u8]) -> Option<Self> {
        let mut found = Found::default();
        if !read_directory(archive, &mut found) {
            read_local_records(archive, &mut found);
        }
        Some(Self {
            level_data: found.level_data.or(found.loose_data)?,
            music: found.music,
            cover: found.cover,
            title: found.title,
        })
    }
}

impl Found {
    /// Keeps the file `name` if it is the first of its kind.
    fn visit(&mut self, name: &str, contents: Vec<u8>) {
        let name = name.to_ascii_lowercase();
        let extension = Path::new(&name).extension().and_then(|e| e.to_str());
        let of_level = name.contains("/levels/");
        if of_level && name.ends_with("/data") {
            self.level_data.get_or_insert(contents);
        } else if of_level && (name.ends_with("/bgm") || name.contains("/bgm.")) {
            self.music.get_or_insert(contents);
        } else if of_level && (name.ends_with("/cover") || name.contains("/cover.")) {
            self.cover.get_or_insert(contents);
        } else if (name.ends_with("/levels/list")
            || of_level && (name.ends_with("/item") || extension == Some("json")))
            && self.title.is_none()
            && let Some(title) = read_title(&contents)
        {
            self.title = Some(title);
        } else if name.ends_with("leveldata") || matches!(extension, Some("json" | "gz")) {
            self.loose_data.get_or_insert(contents);
        }
    }
}

/// Visits the files the central directory lists. Returns whether there is one.
fn read_directory(archive: &[u8], found: &mut Found) -> bool {
    let mut any = false;
    let mut at = 0;
    while at + DIRECTORY_HEADER <= archive.len() {
        let record = &archive[at..];
        if !record.starts_with(DIRECTORY_SIGNATURE) {
            at += 1;
            continue;
        }
        any = true;
        let name_end = DIRECTORY_HEADER + short(record, directory_record::NAME_LENGTH);
        let length = name_end + short(record, directory_record::EXTRA_LENGTH) + short(record, directory_record::COMMENT_LENGTH);
        if length > record.len() {
            break;
        }
        let name = std::str::from_utf8(&record[DIRECTORY_HEADER..name_end]).unwrap_or("");
        let packed = long(record, directory_record::PACKED_SIZE);
        if let Some(local) = archive.get(long(record, directory_record::LOCAL_RECORD)..)
            && let Some(data) = local_data(local, packed)
            && let Some(contents) = unpack(method(record, directory_record::METHOD), &local[data])
        {
            found.visit(name, contents);
        }
        at += length;
    }
    any
}

/// Visits the files of the local records at the start of the archive.
fn read_local_records(archive: &[u8], found: &mut Found) {
    let mut rest = archive;
    while rest.len() >= LOCAL_HEADER
        && let Some(data) = local_data(rest, long(rest, local_record::PACKED_SIZE))
    {
        let name = &rest[LOCAL_HEADER..LOCAL_HEADER + short(rest, local_record::NAME_LENGTH)];
        let end = data.end;
        if let Some(contents) = unpack(method(rest, local_record::METHOD), &rest[data]) {
            found.visit(std::str::from_utf8(name).unwrap_or(""), contents);
        }
        rest = &rest[end..];
    }
}

/// Where the `packed` bytes of the local record starting `local` lie in it.
fn local_data(local: &[u8], packed: usize) -> Option<std::ops::Range<usize>> {
    if local.len() < LOCAL_HEADER || !local.starts_with(LOCAL_SIGNATURE) {
        return None;
    }
    let start = LOCAL_HEADER + short(local, local_record::NAME_LENGTH) + short(local, local_record::EXTRA_LENGTH);
    let end = start.checked_add(packed)?;
    (end <= local.len()).then_some(start..end)
}

fn unpack(method: u16, packed: &[u8]) -> Option<Vec<u8>> {
    match method {
        METHOD_STORED => Some(packed.to_vec()),
        METHOD_DEFLATED => {
            let mut contents = Vec::new();
            flate2::read::DeflateDecoder::new(packed)
                .read_to_end(&mut contents)
                .ok()?;
            Some(contents)
        }
        _ => None,
    }
}

fn method(record: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([record[at], record[at + 1]])
}

fn short(record: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([record[at], record[at + 1]]))
}

fn long(record: &[u8], at: usize) -> usize {
    let bytes = [record[at], record[at + 1], record[at + 2], record[at + 3]];
    usize::try_from(u32::from_le_bytes(bytes)).unwrap_or(usize::MAX)
}

/// The title line of level metadata: the level itself, or the first of a list.
fn read_title(metadata: &[u8]) -> Option<String> {
    let root: serde_json::Value = serde_json::from_slice(metadata).ok()?;
    let item = root
        .get("item")
        .or_else(|| root.get("items").and_then(|items| items.get(0)))
        .unwrap_or(&root);
    let text = |key| item.get(key).and_then(serde_json::Value::as_str);
    let mut line = text("title").filter(|title| !title.is_empty())?.to_owned();
    if let Some(artists) = text("artists").filter(|artists| !artists.is_empty()) {
        line.push_str(" — ");
        line.push_str(artists);
    }
    if let Some(rating) = item.get("rating").and_then(serde_json::Value::as_i64) {
        let _ = write!(line, " (Lv.{rating})");
    }
    Some(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stored local record of `name`.
    fn local(name: &str, contents: &[u8]) -> Vec<u8> {
        let mut record = LOCAL_SIGNATURE.to_vec();
        record.resize(LOCAL_HEADER, 0);
        record[18] = u8::try_from(contents.len()).unwrap();
        record[26] = u8::try_from(name.len()).unwrap();
        record.extend_from_slice(name.as_bytes());
        record.extend_from_slice(contents);
        record
    }

    const FILES: [(&str, &[u8]); 4] = [
        ("sonolus/levels/list", br#"{"items":[{"title":"A","artists":"B","rating":30}]}"#),
        ("sonolus/levels/a/data", b"{}"),
        ("sonolus/levels/a/bgm", b"OggS"),
        ("sonolus/levels/b/data", b"[]"),
    ];

    fn check(archive: &[u8]) {
        let level = Collection::read(archive).unwrap();
        assert_eq!(level.level_data, b"{}", "the first level");
        assert_eq!(level.music.as_deref(), Some(&b"OggS"[..]));
        assert_eq!(level.cover, None);
        assert_eq!(level.title.as_deref(), Some("A — B (Lv.30)"));
    }

    #[test]
    fn reads_the_first_level_with_or_without_a_directory() {
        let mut archive = Vec::new();
        let mut directory = Vec::new();
        for (name, contents) in FILES {
            let mut record = DIRECTORY_SIGNATURE.to_vec();
            record.resize(DIRECTORY_HEADER, 0);
            record[20] = u8::try_from(contents.len()).unwrap();
            record[28] = u8::try_from(name.len()).unwrap();
            record[42..46].copy_from_slice(&u32::try_from(archive.len()).unwrap().to_le_bytes());
            record.extend_from_slice(name.as_bytes());
            directory.extend(record);
            archive.extend(local(name, contents));
        }
        check(&archive);
        archive.extend(directory);
        check(&archive);
    }

    #[test]
    fn an_archive_without_a_level_or_cut_short_is_refused() {
        assert_eq!(Collection::read(&local("readme.txt", b"hi")), None);
        let whole = local("sonolus/levels/a/data", b"{}");
        assert_eq!(Collection::read(&whole[..whole.len() - 1]), None);
        assert_eq!(Collection::read(b""), None);
    }
}
