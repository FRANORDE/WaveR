//! Playlists: M3U8 files in ~/.waver/playlists/. Format and design
//! notes live in agent/playlist-design.md.
//!
//! Disk functions take the FOLDER as a parameter (same seam as
//! settings.rs): the short wrappers at the bottom pass playlists_dir()
//! for the app, the tests pass a temp dir, so tests never touch real
//! data.

use std::path::{Path, PathBuf};

/// Where playlists live: ~/.waver/playlists/
pub fn playlists_dir() -> PathBuf {
    // home_dir() is Option<PathBuf>; "." is a harmless never-panic
    // fallback, exactly like settings_path()
    let home = std::env::home_dir().unwrap_or_else(|| PathBuf::from("."));
    home.join(".waver").join("playlists")
}

/// Names of every saved playlist in `dir`, alphabetically sorted.
/// read_dir order is arbitrary on every OS, so sorting is not cosmetic:
/// without it the list jumps around between openings.
pub fn list_in(dir: &Path) -> Vec<String> {
    let mut names = Vec::new(); // accumulator: starts empty
    // if the folder can't be read, the loop simply never runs: an
    // unreadable playlists folder = empty list, never a panic
    if let Ok(entries) = std::fs::read_dir(dir) {
        // read_dir yields a Result<DirEntry> per item (even listing a
        // folder can fail half-way): flatten() keeps only the Ok ones
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "m3u8") {
                if let Some(stem) = p.file_stem() {
                    names.push(stem.to_string_lossy().into_owned());
                }
            }
        }
    }
    names.sort();
    names // last expression, no semicolon = the return value
}

/// Write `tracks` as an M3U8 file named `name` inside `dir`.
/// The tracks do NOT need to exist on disk: M3U8 stores path strings.
pub fn save_to(dir: &Path, name: &str, tracks: &[PathBuf]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut text = String::from("#EXTM3U\n");
    for t in tracks {
        text.push_str(&format!("{}\n", t.display()));
    }
    // no semicolon: the Result of write IS the return value
    std::fs::write(dir.join(format!("{name}.m3u8")), text)
}

/// Read back the TRACKS of a playlist written by save_to. Returns None
/// (never panics!) when the file is missing, unreadable or not UTF-8:
/// a broken playlist file must not crash the app, it just doesn't load.
/// The caller already knows the name, so only the tracks come back.
pub fn load_from(dir: &Path, name: &str) -> Option<Vec<PathBuf>> {
    let text = std::fs::read_to_string(dir.join(format!("{name}.m3u8"))).ok()?;
    // a UTF-8 BOM (Windows editors and PS5 love it) must not turn the
    // first line into a phantom track: strip it when present
    let text = text.strip_prefix('\u{feff}').unwrap_or(text.as_str());
    // '#' lines (#EXTM3U, #EXTINF) and blanks are metadata, not tracks
    let tracks: Vec<PathBuf> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(PathBuf::from)
        .collect();
    Some(tracks)
}

/// Delete the playlist file for `name` inside `dir`.
pub fn delete_in(dir: &Path, name: &str) -> std::io::Result<()> {
    // no semicolon: the Result IS the return value
    std::fs::remove_file(dir.join(format!("{name}.m3u8")))
}

/// Append ONE track to a playlist: read, check, push, rewrite the file.
/// A missing playlist is created on the spot: add-to doubles as a
/// create path (right-click on a song with zero playlists saved
/// would otherwise be a dead end).
///
/// Returns Ok(false) when the track is ALREADY in the playlist:
/// duplicates are almost always a mistake (the right-click menu makes
/// it easy to click the same playlist twice), so the file is not
/// rewritten at all.
pub fn add_track_to(dir: &Path, name: &str, track: &Path) -> std::io::Result<bool> {
    // unwrap_or_default: None (missing file) becomes an empty Vec,
    // so the very first add creates the playlist with one track
    let mut tracks = load_from(dir, name).unwrap_or_default();
    if tracks.iter().any(|t| same_file(t, track)) {
        return Ok(false);
    }
    tracks.push(track.to_path_buf()); // to_path_buf: &Path -> owned PathBuf
    save_to(dir, name, &tracks)?;
    Ok(true)
}

/// Remove the track at `index` from a playlist and rewrite the file.
/// Returns Ok(false) when the playlist does not exist or the index is
/// out of range: the list on screen can be one frame stale, and a
/// stale click must never panic nor delete the wrong row.
pub fn remove_track_from(dir: &Path, name: &str, index: usize) -> std::io::Result<bool> {
    let Some(mut tracks) = load_from(dir, name) else {
        return Ok(false);
    };
    if index >= tracks.len() {
        return Ok(false);
    }
    tracks.remove(index);
    save_to(dir, name, &tracks)?;
    Ok(true)
}

/// Is `track` already in the playlist? Cheap (text comparison, no
/// disk beyond reading the playlist): safe for the UI menu, which
/// asks once per playlist every frame it is open.
pub fn contains_in(dir: &Path, name: &str, track: &Path) -> bool {
    load_from(dir, name).is_some_and(|tracks| tracks.iter().any(|t| same_file(t, track)))
}

/// True when two paths point to the same file. Windows is
/// case-insensitive and accepts '/' and '\', so the text is
/// normalized there; other systems compare exactly. No canonicalize:
/// disk access in a per-frame menu would be expensive, and queue /
/// dialog paths are already absolute and clean. Exact equality comes
/// first so the common case costs nothing.
fn same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    #[cfg(windows)]
    {
        let normalize = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
        if normalize(a) == normalize(b) {
            return true;
        }
    }
    false
}

// --- app-facing wrappers: the UI never builds playlist paths itself ---

pub fn list() -> Vec<String> {
    list_in(&playlists_dir())
}

pub fn save(name: &str, tracks: &[PathBuf]) -> std::io::Result<()> {
    save_to(&playlists_dir(), name, tracks)
}

pub fn load(name: &str) -> Option<Vec<PathBuf>> {
    load_from(&playlists_dir(), name)
}

pub fn delete(name: &str) -> std::io::Result<()> {
    delete_in(&playlists_dir(), name)
}

pub fn add_track(name: &str, track: &Path) -> std::io::Result<bool> {
    add_track_to(&playlists_dir(), name, track)
}

pub fn contains(name: &str, track: &Path) -> bool {
    contains_in(&playlists_dir(), name, track)
}

pub fn remove_track(name: &str, index: usize) -> std::io::Result<bool> {
    remove_track_from(&playlists_dir(), name, index)
}

#[cfg(test)]
mod tests {
    use super::*;

    // tests must never touch the real home: temp dirs only. ONE folder
    // PER TEST: the harness runs tests in parallel, and a shared folder
    // would let one test's clean() erase another test's files mid-flight
    // (this actually bit us: list_is_sorted_and_filtered failed only in
    // the full run). Same reason settings.rs names every temp file.
    fn temp_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("waver-test-playlists-{name}"))
    }

    fn clean(dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn roundtrip_playlist() {
        let dir = temp_dir("roundtrip");
        clean(&dir);
        let tracks = vec![
            PathBuf::from("D:\\Music\\a.mp3"),
            PathBuf::from("D:\\Music\\b.flac"),
        ];
        save_to(&dir, "roundtrip", &tracks).expect("save must work");
        let loaded = load_from(&dir, "roundtrip").expect("just saved it");
        assert_eq!(loaded, tracks);
        clean(&dir);
    }

    #[test]
    fn list_is_sorted_and_filtered() {
        let dir = temp_dir("list");
        clean(&dir);
        save_to(&dir, "bravo", &[]).expect("save must work");
        save_to(&dir, "alpha", &[]).expect("save must work");
        // a non-playlist file must NOT appear in the list
        std::fs::write(dir.join("junk.txt"), "nope").expect("write must work");
        assert_eq!(list_in(&dir), vec!["alpha", "bravo"]);
        clean(&dir);
    }

    #[test]
    fn load_missing_returns_none() {
        let dir = temp_dir("missing");
        clean(&dir);
        assert!(load_from(&dir, "nonexistent").is_none());
    }

    #[test]
    fn parser_tolerates_utf8_bom() {
        let dir = temp_dir("bom");
        clean(&dir);
        let _ = std::fs::create_dir_all(&dir);
        // Windows editors often save UTF-8 WITH a BOM: the BOM must
        // not become a phantom track
        let raw = "\u{feff}#EXTM3U\nD:\\Music\\bom.mp3\n";
        std::fs::write(dir.join("bom.m3u8"), raw).expect("write must work");
        assert_eq!(
            load_from(&dir, "bom"),
            Some(vec![PathBuf::from("D:\\Music\\bom.mp3")])
        );
        clean(&dir);
    }

    #[test]
    fn parser_skips_comments_and_blanks() {
        let dir = temp_dir("raw");
        clean(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let raw = "#EXTM3U\n\n#EXTINF:214,Some title\nD:\\Music\\one.mp3\n";
        std::fs::write(dir.join("raw.m3u8"), raw).expect("write must work");
        let loaded = load_from(&dir, "raw").expect("file exists");
        assert_eq!(loaded, vec![PathBuf::from("D:\\Music\\one.mp3")]);
        clean(&dir);
    }

    #[test]
    fn add_track_appends_and_creates() {
        let dir = temp_dir("add");
        clean(&dir);
        // missing playlist: the first add CREATES it with one track
        let added = add_track_to(&dir, "growing", &PathBuf::from("D:\\Music\\one.mp3"))
            .expect("add must work");
        assert!(added, "a new track must be reported as added");
        assert_eq!(
            load_from(&dir, "growing"),
            Some(vec![PathBuf::from("D:\\Music\\one.mp3")])
        );
        // existing playlist: the track is APPENDED, nothing is lost
        let added = add_track_to(&dir, "growing", &PathBuf::from("D:\\Music\\two.mp3"))
            .expect("add must work");
        assert!(added, "a different track must be reported as added");
        assert_eq!(
            load_from(&dir, "growing"),
            Some(vec![
                PathBuf::from("D:\\Music\\one.mp3"),
                PathBuf::from("D:\\Music\\two.mp3"),
            ])
        );
        clean(&dir);
    }

    #[test]
    fn add_track_rejects_duplicates() {
        let dir = temp_dir("dupes");
        clean(&dir);
        let track = PathBuf::from("D:\\Music\\one.mp3");

        let added = add_track_to(&dir, "nodupe", &track).expect("add must work");
        assert!(added, "the first add must succeed");

        // same path again: refused, and the playlist must NOT grow
        let added = add_track_to(&dir, "nodupe", &track).expect("add must not error");
        assert!(!added, "a duplicate must be reported as NOT added");
        assert_eq!(load_from(&dir, "nodupe"), Some(vec![track.clone()]));

        // contains_in must agree with the add decision above
        assert!(contains_in(&dir, "nodupe", &track));
        assert!(!contains_in(
            &dir,
            "nodupe",
            &PathBuf::from("D:\\Music\\two.mp3")
        ));

        // asking about a missing playlist is false, and must not create it
        assert!(!contains_in(&dir, "ghost", &track));
        assert!(load_from(&dir, "ghost").is_none());

        clean(&dir);
    }

    // Windows paths are case-insensitive and accept both separators:
    // the same file typed two ways must still count as a duplicate.
    // On other systems paths ARE case-sensitive, so this is Windows-only.
    #[test]
    #[cfg(windows)]
    fn duplicate_check_ignores_case_and_separators() {
        let dir = temp_dir("winpaths");
        clean(&dir);
        let stored = PathBuf::from("D:\\Music\\Song.mp3");
        add_track_to(&dir, "win", &stored).expect("add must work");

        let variant = PathBuf::from("d:/music/song.mp3");
        assert!(
            contains_in(&dir, "win", &variant),
            "same file with other case/separators must be found"
        );
        let added = add_track_to(&dir, "win", &variant).expect("add must not error");
        assert!(!added, "the normalized duplicate must be refused");
        // the ORIGINAL spelling stays in the file: we never rewrite it
        assert_eq!(load_from(&dir, "win"), Some(vec![stored]));
        clean(&dir);
    }

    #[test]
    fn remove_track_deletes_only_that_row() {
        let dir = temp_dir("remove");
        clean(&dir);
        let a = PathBuf::from("D:\\Music\\a.mp3");
        let b = PathBuf::from("D:\\Music\\b.mp3");
        let c = PathBuf::from("D:\\Music\\c.mp3");
        save_to(&dir, "editable", &[a.clone(), b.clone(), c.clone()]).expect("save must work");

        let removed = remove_track_from(&dir, "editable", 1).expect("remove must work");
        assert!(removed, "a valid index must be removed");
        assert_eq!(
            load_from(&dir, "editable"),
            Some(vec![a.clone(), c.clone()])
        );

        // a removed track must be addable again (the duplicate check
        // reads the file, it does not remember old removals)
        let added = add_track_to(&dir, "editable", &b).expect("add must work");
        assert!(added, "the removed track must be accepted again");

        // stale index and missing playlist: no error, no change
        let removed = remove_track_from(&dir, "editable", 99).expect("must not error");
        assert!(!removed, "an out-of-range index must change nothing");
        assert_eq!(load_from(&dir, "editable"), Some(vec![a, c, b]));
        let removed = remove_track_from(&dir, "ghost", 0).expect("must not error");
        assert!(!removed, "a missing playlist has no track to remove");
        assert!(load_from(&dir, "ghost").is_none());

        clean(&dir);
    }
}
