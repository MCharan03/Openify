use crate::db::Database;
use crate::error::AppResult;
use crate::metadata::extract_metadata;
use crate::models::ScanSummary;
use std::path::Path;
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "flac", "wav", "ogg", "oga", "m4a", "aac"];

pub fn is_supported_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Recursively scans `folder` for supported audio files, extracts metadata/artwork,
/// and upserts them incrementally into SQLite.
pub fn scan_folder(db: &Database, folder: &Path, artwork_dir: &Path) -> AppResult<ScanSummary> {
    let folder_str = folder.to_string_lossy().to_string();
    db.add_watched_folder(&folder_str)?;

    let mut summary = ScanSummary {
        folder: folder_str,
        scanned_files: 0,
        added: 0,
        updated: 0,
        skipped_duplicates: 0,
        errors: 0,
    };

    for entry in WalkDir::new(folder)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if !is_supported_audio_file(path) {
            continue;
        }
        summary.scanned_files += 1;

        let modified_at = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        match extract_metadata(path, artwork_dir) {
            Ok(meta) => {
                let path_str = path.to_string_lossy().to_string();
                match db.upsert_local_track(&path_str, &meta, modified_at) {
                    Ok((added, updated, dup)) => {
                        if added {
                            summary.added += 1;
                        }
                        if updated {
                            summary.updated += 1;
                        }
                        if dup {
                            summary.skipped_duplicates += 1;
                        }
                    }
                    Err(_) => summary.errors += 1,
                }
            }
            Err(_) => summary.errors += 1,
        }
    }

    Ok(summary)
}

/// Spawns a non-blocking `notify` filesystem watcher for automatic incremental library updates.
pub fn spawn_folder_watcher(
    db: std::sync::Arc<Database>,
    artwork_dir: std::path::PathBuf,
    folders: Vec<String>,
) {
    if folders.is_empty() {
        return;
    }
    std::thread::Builder::new()
        .name("pulsewave-fs-watch".into())
        .spawn(move || {
            use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
            let (tx, rx) = std::sync::mpsc::channel::<notify::Result<Event>>();
            let Ok(mut watcher) = RecommendedWatcher::new(tx, Config::default()) else {
                return;
            };
            for f in &folders {
                let p = Path::new(f);
                if p.exists() {
                    let _ = watcher.watch(p, RecursiveMode::Recursive);
                }
            }
            for res in rx.into_iter().flatten() {
                for p in res.paths {
                    if p.is_file() && is_supported_audio_file(&p) {
                        if let Ok(meta) = extract_metadata(&p, &artwork_dir) {
                            let path_str = p.to_string_lossy().to_string();
                            let mod_at = std::fs::metadata(&p)
                                .and_then(|m| m.modified())
                                .ok()
                                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                                .map(|d| d.as_secs() as i64)
                                .unwrap_or(0);
                            let _ = db.upsert_local_track(&path_str, &meta, mod_at);
                        }
                    }
                }
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_extensions_filter() {
        assert!(is_supported_audio_file(Path::new("song.FLAC")));
        assert!(is_supported_audio_file(Path::new("track.mp3")));
        assert!(is_supported_audio_file(Path::new("audio.ogg")));
        assert!(is_supported_audio_file(Path::new("wave.wav")));
        assert!(!is_supported_audio_file(Path::new("cover.png")));
        assert!(!is_supported_audio_file(Path::new("notes.txt")));
    }
}
