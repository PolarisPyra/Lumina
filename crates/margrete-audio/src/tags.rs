//! Audio metadata tag reading for File > Import Music (MusicBrainz Picard tags across FLAC,
//! MP3, Ogg Vorbis, M4A/MP4, and WAV).

// Rust guideline compliant 2026-10-09

use std::fs::File;
use std::path::Path;

use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{Metadata, MetadataOptions, MetadataRevision, StandardTagKey, Tag};
use symphonia::core::probe::Hint;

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
    let Ok(file) = File::open(path) else {
        return MusicTags::default();
    };
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mss = MediaSourceStream::new(Box::new(file), symphonia::core::io::MediaSourceStreamOptions::default());
    let Ok(mut probed) =
        symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
    else {
        return MusicTags::default();
    };

    let mut collector = Collector::default();
    if let Some(mut container_meta) = probed.metadata.get() {
        visit_metadata(&mut collector, &mut container_meta);
    }
    let mut format_meta = probed.format.metadata();
    visit_metadata(&mut collector, &mut format_meta);
    collector.finish()
}

/// Visits every revision in `meta`, including the final one (`Metadata::pop` never removes the
/// last revision).
fn visit_metadata(collector: &mut Collector, meta: &mut Metadata<'_>) {
    while let Some(rev) = meta.pop() {
        collector.visit_revision(&rev);
    }
    if let Some(rev) = meta.current() {
        collector.visit_revision(rev);
    }
}

/// Accumulates tags across container and format revisions, keeping Picard's artist fallback rules.
#[derive(Default)]
struct Collector {
    tags: MusicTags,
    artists: Vec<String>,
    album_artist: Option<String>,
}

impl Collector {
    fn visit_revision(&mut self, rev: &MetadataRevision) {
        for tag in rev.tags() {
            self.apply_tag(tag);
        }
    }

    fn apply_tag(&mut self, tag: &Tag) {
        let value = tag.value.to_string();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return;
        }
        if let Some(std_key) = tag.std_key {
            match std_key {
                StandardTagKey::TrackTitle => set_if_empty(&mut self.tags.title, trimmed),
                StandardTagKey::SortTrackTitle => set_if_empty(&mut self.tags.sort_key, trimmed),
                StandardTagKey::Artist => push_unique(&mut self.artists, trimmed),
                StandardTagKey::AlbumArtist => set_if_empty(&mut self.album_artist, trimmed),
                StandardTagKey::Genre => set_if_empty(&mut self.tags.genre, trimmed),
                StandardTagKey::Bpm => set_bpm(&mut self.tags.bpm, trimmed),
                StandardTagKey::Copyright => set_if_empty(&mut self.tags.copyright, trimmed),
                StandardTagKey::License => set_if_empty(&mut self.tags.license, trimmed),
                StandardTagKey::Comment | StandardTagKey::Description => set_if_empty(&mut self.tags.comment, trimmed),
                _ => self.apply_raw_key(&tag.key, trimmed),
            }
        } else {
            self.apply_raw_key(&tag.key, trimmed);
        }
    }

    /// Handles raw Picard Vorbis/ID3/MP4 keys that symphonia does not map to a `StandardTagKey`.
    fn apply_raw_key(&mut self, key: &str, value: &str) {
        match key.to_ascii_uppercase().as_str() {
            "TITLE" | "TIT2" => set_if_empty(&mut self.tags.title, value),
            "TITLESORT" | "TSOT" | "SONM" => set_if_empty(&mut self.tags.sort_key, value),
            "ARTIST" | "TPE1" => push_unique(&mut self.artists, value),
            "ALBUMARTIST" | "TPE2" => set_if_empty(&mut self.album_artist, value),
            "GENRE" | "TCON" => set_if_empty(&mut self.tags.genre, value),
            "BPM" | "TBPM" | "TMPO" => set_bpm(&mut self.tags.bpm, value),
            "COPYRIGHT" | "TCOP" | "CPRT" => set_if_empty(&mut self.tags.copyright, value),
            "LICENSE" | "WCOP" => set_if_empty(&mut self.tags.license, value),
            "COMMENT" | "DESCRIPTION" | "COMM" => set_if_empty(&mut self.tags.comment, value),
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

    use symphonia::core::meta::{StandardTagKey, Tag, Value};

    use super::{Collector, MusicTags, read_tags};

    #[test]
    fn collector_maps_musicbrainz_picard_standard_and_raw_tags() {
        let mut c = Collector::default();
        c.apply_tag(&Tag::new(Some(StandardTagKey::TrackTitle), "TITLE", Value::String("End Time".into())));
        c.apply_tag(&Tag::new(None, "TITLESORT", Value::String("エンドタイム".into())));
        c.apply_tag(&Tag::new(Some(StandardTagKey::Artist), "ARTIST", Value::String("Cres.".into())));
        c.apply_tag(&Tag::new(Some(StandardTagKey::Genre), "GENRE", Value::String("ORIGINAL".into())));
        c.apply_tag(&Tag::new(Some(StandardTagKey::Bpm), "BPM", Value::String("180.5".into())));
        c.apply_tag(&Tag::new(Some(StandardTagKey::Copyright), "COPYRIGHT", Value::String("(C) 2024".into())));
        c.apply_tag(&Tag::new(None, "LICENSE", Value::String("CC BY-NC-SA 4.0".into())));
        c.apply_tag(&Tag::new(Some(StandardTagKey::Comment), "COMMENT", Value::String("Tagged by Picard".into())));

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

    #[test]
    fn collector_falls_back_to_album_artist_and_ignores_bad_bpm() {
        let mut c = Collector::default();
        c.apply_tag(&Tag::new(Some(StandardTagKey::AlbumArtist), "ALBUMARTIST", Value::String("Various Artists".into())));
        c.apply_tag(&Tag::new(Some(StandardTagKey::Bpm), "BPM", Value::String("not-a-number".into())));
        let tags = c.finish();
        assert_eq!(tags.artist.as_deref(), Some("Various Artists"));
        assert_eq!(tags.bpm, None);
    }

    /// Appends a FLAC VORBIS_COMMENT metadata block to `testdata/sine-1s.flac` and verifies
    /// `read_tags` decodes every MusicBrainz Picard field from the real container.
    #[test]
    fn read_tags_parses_vorbis_comments_from_flac_file() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/sine-1s.flac");
        let original = fs::read(&src).expect("reads fixture flac");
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
        let mut pos = 4;
        loop {
            let hdr = original[pos];
            let is_last = hdr & 0x80 != 0;
            let len = ((original[pos + 1] as usize) << 16) | ((original[pos + 2] as usize) << 8) | (original[pos + 3] as usize);
            out.push(hdr & 0x7f);
            out.extend_from_slice(&original[pos + 1..pos + 4 + len]);
            pos += 4 + len;
            if is_last {
                break;
            }
        }
        let vc_len = vc.len();
        out.push(0x80 | 4); // last block + VORBIS_COMMENT
        out.push(((vc_len >> 16) & 0xff) as u8);
        out.push(((vc_len >> 8) & 0xff) as u8);
        out.push((vc_len & 0xff) as u8);
        out.extend_from_slice(&vc);
        out.extend_from_slice(&original[pos..]);

        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-scratch/tags");
        fs::create_dir_all(&dir).expect("creates scratch dir");
        let tagged = dir.join("picard.flac");
        fs::write(&tagged, &out).expect("writes tagged flac");

        let tags = read_tags(&tagged);
        fs::remove_dir_all(&dir).ok();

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
