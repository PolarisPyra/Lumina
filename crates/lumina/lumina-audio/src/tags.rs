//! Audio metadata tag reading for File > Import Music (MusicBrainz Picard tags across FLAC,
//! MP3, Ogg Vorbis, M4A/MP4, and WAV).
//!
//! Each container's native tag format is parsed directly: Vorbis comments (FLAC, Ogg), ID3v2.2-2.4
//! and ID3v1 (MP3, WAV `id3 ` chunks), iTunes `ilst` atoms (MP4) and RIFF `LIST/INFO` (WAV).

// Rust guideline compliant 2026-10-09

use std::path::Path;

use crate::codec::{flac, wav};
/// FLAC metadata block type of a Vorbis comment (RFC 9639, section 8.1).
const VORBIS_COMMENT_BLOCK: u8 = 4;
/// Bytes of the lengths and of the entry count in a Vorbis comment.
const VORBIS_LENGTH_SIZE: usize = 4;
/// Bytes of the list type that opens the body of a RIFF `LIST` chunk.
const LIST_TYPE_SIZE: usize = 4;
/// Offset of the type of an MP4 file's first box.
const FILE_TYPE_BOX_TAG: usize = 4;

/// Header of a RIFF chunk: a four-byte identifier, then the length of the body.
mod riff_chunk {
    pub const LENGTH: usize = 4;
    pub const HEADER_SIZE: usize = 8;
}

/// Text encoding byte of ID3v2 frames.
mod text_encoding {
    pub const LATIN_1: u8 = 0;
    pub const UTF_16_WITH_BYTE_ORDER_MARK: u8 = 1;
    pub const UTF_16_BIG_ENDIAN: u8 = 2;
    pub const UTF_8: u8 = 3;
}
/// The two bytes of the byte order mark `U+FEFF`. The high byte comes first in big-endian text.
const BYTE_ORDER_MARK_HIGH: u8 = 0xfe;
const BYTE_ORDER_MARK_LOW: u8 = 0xff;

/// Bits per byte of the lengths in ID3v2 tags, whose top bit stays clear.
const SYNCSAFE_BITS: usize = 7;
const SYNCSAFE_MASK: u8 = 0x7f;
/// Unsynchronisation puts a zero after this byte.
const UNSYNCHRONISED_BYTE: u8 = 0xff;

/// Header of an ID3v2 tag.
mod id3v2_header {
    pub const VERSION: usize = 3;
    pub const FLAGS: usize = 5;
    /// Length of the tag without this header, as the last field.
    pub const LENGTH: usize = 6;
    pub const SIZE: usize = 10;
    pub const UNSYNCHRONISATION_FLAG: u8 = 0x80;
    pub const EXTENDED_HEADER_FLAG: u8 = 0x40;
}
/// Bytes of the length that opens an extended header. ID3v2.3 does not count them in it.
const EXTENDED_HEADER_LENGTH_SIZE: usize = 4;

/// Frame header of ID3v2.2.
mod id3v2_2_frame {
    pub const IDENTIFIER_SIZE: usize = 3;
    pub const LENGTH: usize = 3;
    pub const HEADER_SIZE: usize = 6;
}

/// Frame header of ID3v2.3 and ID3v2.4, and the flags of ID3v2.3.
mod id3v2_3_frame {
    pub const IDENTIFIER_SIZE: usize = 4;
    pub const LENGTH: usize = 4;
    pub const FLAGS: usize = 8;
    pub const HEADER_SIZE: usize = 10;
    pub const COMPRESSED_OR_ENCRYPTED: u16 = 0x00c0;
}

/// Frame flags of ID3v2.4.
mod id3v2_4_frame {
    pub const COMPRESSED_OR_ENCRYPTED: u16 = 0x000c;
    pub const UNSYNCHRONISED: u16 = 0x0002;
    /// The body starts with its length before compression.
    pub const HAS_DATA_LENGTH: u16 = 0x0001;
    pub const DATA_LENGTH_SIZE: usize = 4;
}
/// Bytes of the language code that opens a comment frame.
const COMMENT_LANGUAGE_SIZE: usize = 3;

/// Fields of an ID3v1 tag.
mod id3v1_tag {
    use std::ops::Range;

    pub const SIZE: usize = 128;
    pub const MARKER_SIZE: usize = 3;
    pub const TITLE: Range<usize> = 3..33;
    pub const ARTIST: Range<usize> = 33..63;
    /// Without the last two bytes, which hold a track number in ID3v1.1.
    pub const COMMENT: Range<usize> = 97..125;
}

/// Chart-relevant metadata tags read from an audio file (including MusicBrainz Picard tags).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MusicTags {
    /// Song title (`TITLE`, `TIT2`, `©nam`).
    pub title: Option<String>,
    /// Title sort reading (`TITLESORT`, `TSOT`, `sonm`).
    pub sort_key: Option<String>,
    /// Artist (`ARTIST`, `TPE1`, `©ART`; falls back to `ALBUMARTIST`).
    pub artist: Option<String>,
    /// Genre (`GENRE`, `TCON`, `©gen`).
    pub genre: Option<String>,
    /// Tempo in BPM (`BPM`, `TBPM`, `tmpo`), when positive and finite.
    pub bpm: Option<f64>,
    /// Copyright notice (`COPYRIGHT`, `TCOP`, `cprt`).
    pub copyright: Option<String>,
    /// License (`LICENSE`, `WCOP`).
    pub license: Option<String>,
    /// Comment / description (`COMMENT`, `DESCRIPTION`, `COMM`).
    pub comment: Option<String>,
}

/// Reads metadata tags from the audio file at `path`.
///
/// Returns an empty [`MusicTags`] when the file cannot be opened or has no readable tags.
#[must_use]
pub fn read_tags(path: &Path) -> MusicTags {
    let Ok(data) = std::fs::read(path) else {
        return MusicTags::default();
    };
    let mut c = Collector::default();
    for (key, value) in raw_tags(&data) {
        c.apply(&key, &value);
    }
    c.finish()
}

/// Every `(key, value)` tag pair in `data`, keys as the container spells them.
fn raw_tags(data: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if flac::probe(data) {
        for (kind, body) in flac::metadata_blocks(data) {
            if kind == VORBIS_COMMENT_BLOCK {
                out.extend(vorbis_comment(body));
            }
        }
    } else if wav::probe(data) {
        for (id, body) in wav::chunks(data) {
            match &id {
                b"LIST" if body.starts_with(b"INFO") => out.extend(riff_info(&body[LIST_TYPE_SIZE..])),
                b"id3 " | b"ID3 " => out.extend(id3v2(body)),
                _ => {}
            }
        }
    } else if data.starts_with(b"OggS") {
        out.extend(crate::codec::vorbis::comments(data));
    } else if data.get(FILE_TYPE_BOX_TAG..FILE_TYPE_BOX_TAG + 4) == Some(b"ftyp") {
        out.extend(crate::codec::m4a::tags(data));
    } else {
        out.extend(id3v2(data));
        if out.is_empty() {
            out.extend(id3v1(data));
        }
    }
    out
}

/// Parses a Vorbis comment body (vendor string, then `KEY=value` entries).
fn vorbis_comment(body: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let u32_at = |p: usize| {
        body.get(p..p + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    let Some(vendor) = u32_at(0) else { return out };
    let mut position = VORBIS_LENGTH_SIZE + vendor;
    let Some(count) = u32_at(position) else { return out };
    position += VORBIS_LENGTH_SIZE;
    for _ in 0..count {
        let Some(length) = u32_at(position) else { break };
        let Some(entry) = body.get(position + VORBIS_LENGTH_SIZE..position + VORBIS_LENGTH_SIZE + length) else {
            break;
        };
        position += VORBIS_LENGTH_SIZE + length;
        let entry = String::from_utf8_lossy(entry);
        if let Some((k, v)) = entry.split_once('=') {
            out.push((k.to_owned(), v.to_owned()));
        }
    }
    out
}

/// Parses RIFF `INFO` sub-chunks (after the `INFO` list type).
fn riff_info(mut body: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    while body.len() >= riff_chunk::HEADER_SIZE {
        let id = String::from_utf8_lossy(&body[..riff_chunk::LENGTH]).into_owned();
        let length = u32::from_le_bytes([body[riff_chunk::LENGTH], body[riff_chunk::LENGTH + 1], body[riff_chunk::LENGTH + 2], body[riff_chunk::LENGTH + 3]]) as usize;
        let Some(v) = body.get(riff_chunk::HEADER_SIZE..riff_chunk::HEADER_SIZE + length) else { break };
        let text = v.split(|&b| b == 0).next().unwrap_or_default();
        let key = match id.as_str() {
            "INAM" => "TITLE",
            "IART" => "ARTIST",
            "IGNR" => "GENRE",
            "ICOP" => "COPYRIGHT",
            "ICMT" => "COMMENT",
            _ => "",
        };
        if !key.is_empty() {
            out.push((key.to_owned(), decode_text(text_encoding::UTF_8, text)));
        }
        body = body.get(riff_chunk::HEADER_SIZE + length + length % 2..).unwrap_or_default();
    }
    out
}

/// Decodes ID3 text with encoding byte `encoding` (0 Latin-1, 1 UTF-16 with BOM, 2 UTF-16BE, 3 UTF-8).
fn decode_text(encoding: u8, b: &[u8]) -> String {
    match encoding {
        text_encoding::LATIN_1 => b.iter().map(|&c| char::from(c)).collect(),
        text_encoding::UTF_16_WITH_BYTE_ORDER_MARK | text_encoding::UTF_16_BIG_ENDIAN => {
            let (be, b) = match b {
                [BYTE_ORDER_MARK_HIGH, BYTE_ORDER_MARK_LOW, rest @ ..] => (true, rest),
                [BYTE_ORDER_MARK_LOW, BYTE_ORDER_MARK_HIGH, rest @ ..] => (false, rest),
                _ => (encoding == text_encoding::UTF_16_BIG_ENDIAN, b),
            };
            let units = b.as_chunks::<2>().0.iter().map(|&u| {
                if be {
                    u16::from_be_bytes(u)
                } else {
                    u16::from_le_bytes(u)
                }
            });
            char::decode_utf16(units)
                .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
                .collect()
        }
        _ => String::from_utf8_lossy(b).into_owned(),
    }
}

/// Splits ID3 text at its terminator for `encoding`: returns (field, rest).
fn split_terminated(encoding: u8, b: &[u8]) -> (&[u8], &[u8]) {
    if matches!(encoding, text_encoding::UTF_16_WITH_BYTE_ORDER_MARK | text_encoding::UTF_16_BIG_ENDIAN) {
        let at = b
            .as_chunks::<2>()
            .0
            .iter()
            .position(|u| *u == [0, 0])
            .map(|i| i * 2);
        at.map_or((b, &[][..]), |i| (&b[..i], &b[i + 2..]))
    } else {
        b.iter()
            .position(|&c| c == 0)
            .map_or((b, &[][..]), |i| (&b[..i], &b[i + 1..]))
    }
}

fn syncsafe(b: &[u8]) -> usize {
    b.iter()
        .fold(0usize, |a, &x| (a << SYNCSAFE_BITS) | usize::from(x & SYNCSAFE_MASK))
}

fn unsynchronise(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut previous = 0u8;
    for &x in b {
        if !(previous == UNSYNCHRONISED_BYTE && x == 0) {
            out.push(x);
        }
        previous = x;
    }
    out
}

/// Parses an ID3v2.2, v2.3 or v2.4 tag at the start of `data`.
fn id3v2(data: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if data.len() < id3v2_header::SIZE || &data[..3] != b"ID3" {
        return out;
    }
    let (version, flags) = (data[id3v2_header::VERSION], data[id3v2_header::FLAGS]);
    let Some(tag) = data.get(id3v2_header::SIZE..id3v2_header::SIZE + syncsafe(&data[id3v2_header::LENGTH..id3v2_header::SIZE])) else {
        return out;
    };
    let owned;
    let mut tag = if flags & id3v2_header::UNSYNCHRONISATION_FLAG != 0 && version < 4 {
        owned = unsynchronise(tag);
        &owned[..]
    } else {
        tag
    };
    if flags & id3v2_header::EXTENDED_HEADER_FLAG != 0 && version >= 3 {
        let Some(h) = tag.get(..EXTENDED_HEADER_LENGTH_SIZE) else { return out };
        let skip = if version == 3 {
            u32::from_be_bytes([h[0], h[1], h[2], h[3]]) as usize + EXTENDED_HEADER_LENGTH_SIZE
        } else {
            syncsafe(h)
        };
        tag = tag.get(skip..).unwrap_or_default();
    }
    let (id_length, head) = if version == 2 { (id3v2_2_frame::IDENTIFIER_SIZE, id3v2_2_frame::HEADER_SIZE) } else { (id3v2_3_frame::IDENTIFIER_SIZE, id3v2_3_frame::HEADER_SIZE) };
    while tag.len() >= head && tag[0] != 0 {
        let id = String::from_utf8_lossy(&tag[..id_length]).into_owned();
        let size = match version {
            2 => (usize::from(tag[id3v2_2_frame::LENGTH]) << 16) | (usize::from(tag[id3v2_2_frame::LENGTH + 1]) << 8) | usize::from(tag[id3v2_2_frame::LENGTH + 2]),
            3 => u32::from_be_bytes([tag[id3v2_3_frame::LENGTH], tag[id3v2_3_frame::LENGTH + 1], tag[id3v2_3_frame::LENGTH + 2], tag[id3v2_3_frame::LENGTH + 3]]) as usize,
            _ => syncsafe(&tag[id3v2_3_frame::LENGTH..id3v2_3_frame::LENGTH + 4]),
        };
        let frame_flags = if version == 2 {
            0
        } else {
            u16::from_be_bytes([tag[id3v2_3_frame::FLAGS], tag[id3v2_3_frame::FLAGS + 1]])
        };
        let Some(body) = tag.get(head..head + size) else {
            break;
        };
        tag = &tag[head + size..];
        // v2.3 compression/encryption, v2.4 compression/encryption: skip.
        if (version == 3 && frame_flags & id3v2_3_frame::COMPRESSED_OR_ENCRYPTED != 0) || (version == 4 && frame_flags & id3v2_4_frame::COMPRESSED_OR_ENCRYPTED != 0) {
            continue;
        }
        let owned;
        let mut body = if version == 4 && frame_flags & id3v2_4_frame::UNSYNCHRONISED != 0 {
            owned = unsynchronise(body);
            &owned[..]
        } else {
            body
        };
        if version == 4 && frame_flags & id3v2_4_frame::HAS_DATA_LENGTH != 0 {
            body = body.get(id3v2_4_frame::DATA_LENGTH_SIZE..).unwrap_or_default();
        }
        id3_frame(&id, body, &mut out);
    }
    out
}

fn id3_frame(id: &str, body: &[u8], out: &mut Vec<(String, String)>) {
    let Some((&encoding, rest)) = body.split_first() else {
        return;
    };
    let key = match id {
        "TT2" => "TIT2",
        "TP1" => "TPE1",
        "TP2" => "TPE2",
        "TCO" => "TCON",
        "TBP" => "TBPM",
        "TCR" => "TCOP",
        "COM" => "COMM",
        "TXX" => "TXXX",
        "WCP" => "WCOP",
        k => k,
    };
    match key {
        "COMM" => {
            let (_description, text) = split_terminated(encoding, rest.get(COMMENT_LANGUAGE_SIZE..).unwrap_or_default());
            out.push((key.to_owned(), decode_text(encoding, text)));
        }
        "TXXX" => {
            let (description, value) = split_terminated(encoding, rest);
            out.push((decode_text(encoding, description), decode_text(encoding, value)));
        }
        "WCOP" => out.push((key.to_owned(), decode_text(text_encoding::LATIN_1, body))),
        k if k.starts_with('T') => {
            let text = decode_text(encoding, rest);
            for v in text.split('\0').filter(|v| !v.is_empty()) {
                out.push((key.to_owned(), v.to_owned()));
            }
        }
        _ => {}
    }
}

/// Parses an ID3v1 tag in the last 128 bytes.
fn id3v1(data: &[u8]) -> Vec<(String, String)> {
    let Some(t) = data.len().checked_sub(id3v1_tag::SIZE).map(|i| &data[i..]) else {
        return Vec::new();
    };
    if &t[..id3v1_tag::MARKER_SIZE] != b"TAG" {
        return Vec::new();
    }
    let field = |r: std::ops::Range<usize>| {
        let b = &t[r];
        let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
        decode_text(text_encoding::LATIN_1, b).trim_end().to_owned()
    };
    vec![
        ("TIT2".into(), field(id3v1_tag::TITLE)),
        ("TPE1".into(), field(id3v1_tag::ARTIST)),
        ("COMM".into(), field(id3v1_tag::COMMENT)),
    ]
}

/// Accumulates tags across container and format revisions, keeping Picard's artist fallback rules.
#[derive(Default)]
struct Collector {
    tags: MusicTags,
    artists: Vec<String>,
    album_artist: Option<String>,
}

impl Collector {
    /// Applies one tag; keys are matched case-insensitively across Vorbis, ID3, MP4 and RIFF names.
    fn apply(&mut self, key: &str, value: &str) {
        let value = value.trim_matches(|c: char| c.is_whitespace() || c == '\0');
        if value.is_empty() {
            return;
        }
        match key.to_ascii_uppercase().as_str() {
            "TITLE" | "TIT2" | "©NAM" => set_if_empty(&mut self.tags.title, value),
            "TITLESORT" | "TSOT" | "SONM" => set_if_empty(&mut self.tags.sort_key, value),
            "ARTIST" | "TPE1" | "©ART" => push_unique(&mut self.artists, value),
            "ALBUMARTIST" | "ALBUM ARTIST" | "TPE2" | "AART" => {
                set_if_empty(&mut self.album_artist, value);
            }
            "GENRE" | "TCON" | "©GEN" | "GNRE" => set_if_empty(&mut self.tags.genre, value),
            "BPM" | "TBPM" | "TMPO" => set_bpm(&mut self.tags.bpm, value),
            "COPYRIGHT" | "TCOP" | "CPRT" => set_if_empty(&mut self.tags.copyright, value),
            "LICENSE" | "WCOP" => set_if_empty(&mut self.tags.license, value),
            "COMMENT" | "DESCRIPTION" | "COMM" | "©CMT" | "DESC" => {
                set_if_empty(&mut self.tags.comment, value);
            }
            _ => {}
        }
    }

    fn finish(mut self) -> MusicTags {
        if !self.artists.is_empty() {
            self.tags.artist = Some(self.artists.join(", "));
        } else if let Some(album_artist) = self.album_artist {
            self.tags.artist = Some(album_artist);
        }
        self.tags
    }
}

fn set_if_empty(slot: &mut Option<String>, value: &str) {
    if slot.is_none() {
        *slot = Some(value.to_owned());
    }
}

fn push_unique(list: &mut Vec<String>, value: &str) {
    if !list.iter().any(|existing| existing == value) {
        list.push(value.to_owned());
    }
}

fn set_bpm(slot: &mut Option<f64>, value: &str) {
    if slot.is_none()
        && let Ok(parsed) = value.parse::<f64>()
        && parsed.is_finite()
        && parsed > 0.0
    {
        *slot = Some(parsed);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::{Collector, MusicTags, read_tags};

    #[test]
    fn collector_maps_musicbrainz_picard_standard_and_raw_tags() {
        let mut c = Collector::default();
        c.apply("TITLE", "End Time");
        c.apply("TITLESORT", "エンドタイム");
        c.apply("ARTIST", "Cres.");
        c.apply("GENRE", "ORIGINAL");
        c.apply("BPM", "180.5");
        c.apply("COPYRIGHT", "(C) 2024");
        c.apply("LICENSE", "CC BY-NC-SA 4.0");
        c.apply("COMMENT", "Tagged by Picard");

        assert_eq!(
            c.finish(),
            MusicTags {
                title: Some("End Time".into()),
                sort_key: Some("エンドタイム".into()),
                artist: Some("Cres.".into()),
                genre: Some("ORIGINAL".into()),
                bpm: Some(180.5),
                copyright: Some("(C) 2024".into()),
                license: Some("CC BY-NC-SA 4.0".into()),
                comment: Some("Tagged by Picard".into()),
            }
        );
    }

    /// Files tagged by ffmpeg in each container's native format: ID3v2.3, ID3v2.4, RIFF INFO,
    /// FLAC and Ogg Vorbis comments, MP4 `ilst` atoms.
    #[test]
    fn read_tags_parses_ffmpeg_tagged_containers() {
        if std::process::Command::new("ffmpeg")
            .arg("-version")
            .output()
            .is_err()
        {
            return;
        }
        let directory =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/test-scratch/tags-ffmpeg");
        fs::create_dir_all(&directory).expect("creates scratch dir");
        let cases: &[(&str, &[&str], bool)] = &[
            (
                "v24.mp3",
                &["-c:a", "libmp3lame", "-id3v2_version", "4"],
                true,
            ),
            (
                "v23.mp3",
                &["-c:a", "libmp3lame", "-id3v2_version", "3"],
                true,
            ),
            ("info.wav", &["-c:a", "pcm_s16le"], false),
            ("vc.flac", &["-c:a", "flac"], true),
            ("vc.ogg", &["-c:a", "libvorbis"], true),
            ("ilst.m4a", &["-c:a", "aac"], false),
        ];
        for (name, arguments, full) in cases {
            let out = directory.join(name);
            let status = std::process::Command::new("ffmpeg")
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=d=0.2",
                ])
                .args([
                    "-metadata",
                    "title=Ünïcode Title",
                    "-metadata",
                    "artist=Some Artist",
                    "-metadata",
                    "genre=ORIGINAL",
                ])
                .args([
                    "-metadata",
                    "copyright=(C) Test",
                    "-metadata",
                    "comment=hello",
                ])
                .args(["-metadata", "TBPM=150", "-metadata", "BPM=150"])
                .args(*arguments)
                .arg(&out)
                .status()
                .expect("runs ffmpeg");
            assert!(status.success());
            let tags = read_tags(&out);
            assert_eq!(tags.title.as_deref(), Some("Ünïcode Title"), "{name}");
            assert_eq!(tags.artist.as_deref(), Some("Some Artist"), "{name}");
            assert_eq!(tags.genre.as_deref(), Some("ORIGINAL"), "{name}");
            assert_eq!(tags.copyright.as_deref(), Some("(C) Test"), "{name}");
            assert_eq!(tags.comment.as_deref(), Some("hello"), "{name}");
            if *full {
                assert_eq!(tags.bpm, Some(150.0), "{name}");
            }
        }
        fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn collector_falls_back_to_album_artist_and_ignores_bad_bpm() {
        let mut c = Collector::default();
        c.apply("ALBUMARTIST", "Various Artists");
        c.apply("BPM", "not-a-number");
        let tags = c.finish();
        assert_eq!(tags.artist.as_deref(), Some("Various Artists"));
        assert_eq!(tags.bpm, None);
    }

    /// Appends a FLAC VORBIS_COMMENT metadata block to `crates/lumina/test-data/sine-1s.flac` and verifies
    /// `read_tags` decodes every MusicBrainz Picard field from the real container.
    #[test]
    fn read_tags_parses_vorbis_comments_from_flac_file() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-data/sine-1s.flac");
        let original = fs::read(&source).expect("reads fixture flac");
        assert_eq!(&original[0..4], b"fLaC");

        // Build a VORBIS_COMMENT block (type 4, last-metadata-block flag set).
        let vendor = b"MusicBrainz Picard";
        let comments: &[&[u8]] = &[
            b"TITLE=Test Song",
            b"TITLESORT=TEST SONG",
            b"ARTIST=Test Artist",
            b"GENRE=ORIGINAL",
            b"BPM=175",
            b"COPYRIGHT=Copyright (C) 2026 Test",
            b"LICENSE=MIT",
            b"COMMENT=Picard comment",
        ];
        let mut vc = Vec::new();
        vc.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
        vc.extend_from_slice(vendor);
        vc.extend_from_slice(&(comments.len() as u32).to_le_bytes());
        for c in comments {
            vc.extend_from_slice(&(c.len() as u32).to_le_bytes());
            vc.extend_from_slice(c);
        }

        // Walk existing metadata blocks, clear their last-block bit, and insert VORBIS_COMMENT.
        let mut out = Vec::with_capacity(original.len() + vc.len() + 4);
        out.extend_from_slice(b"fLaC");
        let mut position = 4;
        loop {
            let header = original[position];
            let is_last = header & 0x80 != 0;
            let length = ((original[position + 1] as usize) << 16)
                | ((original[position + 2] as usize) << 8)
                | (original[position + 3] as usize);
            out.push(header & 0x7f);
            out.extend_from_slice(&original[position + 1..position + 4 + length]);
            position += 4 + length;
            if is_last {
                break;
            }
        }
        let vc_length = vc.len();
        out.push(0x80 | 4); // last block + VORBIS_COMMENT
        out.push(((vc_length >> 16) & 0xff) as u8);
        out.push(((vc_length >> 8) & 0xff) as u8);
        out.push((vc_length & 0xff) as u8);
        out.extend_from_slice(&vc);
        out.extend_from_slice(&original[position..]);

        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/test-scratch/tags");
        fs::create_dir_all(&directory).expect("creates scratch dir");
        let tagged = directory.join("picard.flac");
        fs::write(&tagged, &out).expect("writes tagged flac");

        let tags = read_tags(&tagged);
        fs::remove_dir_all(&directory).ok();

        assert_eq!(tags.title.as_deref(), Some("Test Song"));
        assert_eq!(tags.sort_key.as_deref(), Some("TEST SONG"));
        assert_eq!(tags.artist.as_deref(), Some("Test Artist"));
        assert_eq!(tags.genre.as_deref(), Some("ORIGINAL"));
        assert_eq!(tags.bpm, Some(175.0));
        assert_eq!(tags.copyright.as_deref(), Some("Copyright (C) 2026 Test"));
        assert_eq!(tags.license.as_deref(), Some("MIT"));
        assert_eq!(tags.comment.as_deref(), Some("Picard comment"));
    }
}
