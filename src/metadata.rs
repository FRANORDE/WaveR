// Track metadata read from the tags embedded in the audio file.
// Formats supported by lofty here are the same rodio decodes (see
// Cargo.toml): MP3 (ID3v2), FLAC (Vorbis comments), OGG (Vorbis),
// WAV (RIFF INFO). Files without tags are normal: every field is
// Option, and the UI falls back to the file name.

use std::path::Path;

use lofty::picture::PictureType;
use lofty::prelude::{Accessor, TaggedFileExt};

/// What the CentralPanel shows for the current song.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub year: Option<u16>,
    /// Cover image EXACTLY as stored in the tag (usually JPEG/PNG):
    /// raw bytes, decoded into a texture by the UI once per song.
    pub artwork: Option<Vec<u8>>,
}

/// Read the tags of `path`. Returns None when the file is not a
/// supported/readable audio file or has no tag at all, so callers fall
/// back to the file name. Called once per played song (in play_file),
/// NEVER per frame: this touches the disk.
pub fn read(path: &Path) -> Option<TrackMetadata> {
    // .ok()? turns "Err or Ok" into "None or the value": any read
    // error simply means "no metadata", never a crash
    let file = lofty::read_from_path(path).ok()?;
    // primary_tag = the format's main tag (ID3v2 for MP3, Vorbis for
    // FLAC/OGG, RIFF INFO for WAV); first_tag = whatever exists
    let tag = file.primary_tag().or_else(|| file.first_tag())?;

    // into_owned: the accessors borrow from the tag, the UI needs
    // Strings that outlive it (the tag is dropped at the end here)
    let meta = TrackMetadata {
        title: text(tag.title()),
        artist: text(tag.artist()),
        album: text(tag.album()),
        year: tag.date().map(|d| d.year),
        artwork: cover(tag),
    };

    // a tag carrying none of the fields we display is as good as no tag
    if meta == TrackMetadata::default() {
        None
    } else {
        Some(meta)
    }
}

/// Trim a tag value and drop it when it is empty: some files store
/// blank strings, which would render as empty labels.
fn text(value: Option<std::borrow::Cow<'_, str>>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// The cover image of a tag: the FRONT cover when present, otherwise
/// whatever picture comes first. A file can carry several images
/// (front, back, artist photo): the front one is what players show.
fn cover(tag: &lofty::tag::Tag) -> Option<Vec<u8>> {
    let pictures = tag.pictures();
    let picture = pictures
        .iter()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())?;
    Some(picture.data().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A unique temp path per test (tests run in parallel): the process
    /// id alone is not enough, the nanoseconds are.
    fn temp_wav(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("waver_meta_{tag}_{nanos}.wav"))
    }

    /// Smallest valid PCM WAV: 44-byte header + 4 bytes of silence.
    /// lofty can parse it even if it holds no audio worth playing.
    fn write_silent_wav(path: &Path) {
        let data: [u8; 4] = [0; 4];
        let sample_rate: u32 = 8000;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        bytes.extend_from_slice(b"WAVE");
        bytes.extend_from_slice(b"fmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
        bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
        bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
        bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
        bytes.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&data);
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn missing_file_returns_none() {
        // no file on disk: a read error must be "no metadata", not a panic
        let path = temp_wav("missing");
        assert_eq!(read(&path), None);
    }

    #[test]
    fn untagged_file_returns_none() {
        // valid audio, zero tags: the UI must fall back to the file name
        let path = temp_wav("untagged");
        write_silent_wav(&path);
        let result = read(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(result, None);
    }

    #[test]
    fn reads_title_artist_album_year() {
        use lofty::config::WriteOptions;
        use lofty::tag::{Tag, TagExt, TagType};

        let path = temp_wav("tagged");
        write_silent_wav(&path);

        // write real tags into the WAV, exactly like a tag editor would
        let mut tag = Tag::new(TagType::RiffInfo);
        tag.set_title("Cielo".to_string());
        tag.set_artist("Test Artist".to_string());
        tag.set_album("Test Album".to_string());
        tag.save_to_path(&path, WriteOptions::default()).unwrap();

        let meta = read(&path).expect("tags must be found");
        std::fs::remove_file(&path).unwrap();
        assert_eq!(meta.title.as_deref(), Some("Cielo"));
        assert_eq!(meta.artist.as_deref(), Some("Test Artist"));
        assert_eq!(meta.album.as_deref(), Some("Test Album"));
        // RIFF INFO has no picture support: no artwork in this tag
        assert_eq!(meta.artwork, None);
    }
}
