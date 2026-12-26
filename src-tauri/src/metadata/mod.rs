use crate::error::{AppError, AppResult};
use lofty::config::ParseOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::PictureType;
use lofty::probe::Probe;
use lofty::tag::Accessor;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ExtractedMetadata {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i32>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub duration_ms: u64,
    pub sample_rate: Option<u32>,
    pub bitrate: Option<u32>,
    pub codec: Option<String>,
    pub artwork_path: Option<String>,
    pub isrc: Option<String>,
    pub file_hash: String,
}

/// Computes a fast content fingerprint (SHA-256 of file size + first/last 64 KiB) for duplicate detection.
pub fn compute_fast_file_hash(path: &Path) -> AppResult<String> {
    let data = fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update((data.len() as u64).to_le_bytes());
    if data.len() <= 131_072 {
        hasher.update(&data);
    } else {
        hasher.update(&data[..65_536]);
        hasher.update(&data[data.len() - 65_536..]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Extracts audio tags, technical properties, and caches embedded album artwork to `artwork_dir`.
pub fn extract_metadata(path: &Path, artwork_dir: &Path) -> AppResult<ExtractedMetadata> {
    let file_hash = compute_fast_file_hash(path)?;
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Title")
        .to_string();

    let codec = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_uppercase());

    let tagged = Probe::open(path)
        .map_err(|e| AppError::Metadata(format!("Probe open failed for {}: {e}", path.display())))?
        .options(ParseOptions::new())
        .read()
        .map_err(|e| AppError::Metadata(format!("Tag read failed for {}: {e}", path.display())))?;

    let props = tagged.properties();
    let duration_ms = props.duration().as_millis() as u64;
    let sample_rate = props.sample_rate();
    let bitrate = props.audio_bitrate();

    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    let mut title = fallback_title;
    let mut artist = "Unknown Artist".to_string();
    let mut album = "Unknown Album".to_string();
    let mut album_artist = None;
    let mut genre = None;
    let mut year = None;
    let mut track_number = None;
    let mut disc_number = None;
    let mut artwork_path = None;

    if let Some(t) = tag {
        if let Some(v) = t
            .title()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            title = v;
        }
        if let Some(v) = t
            .artist()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            artist = v;
        }
        if let Some(v) = t
            .album()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            album = v;
        }
        if let Some(v) = t
            .genre()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            genre = Some(v);
        }
        year = t.year().map(|y| y as i32);
        track_number = t.track();
        disc_number = t.disk();

        // Extract album artist if present in standard item keys
        if let Some(aa) = t.get_string(&lofty::tag::ItemKey::AlbumArtist) {
            let trimmed = aa.trim();
            if !trimmed.is_empty() {
                album_artist = Some(trimmed.to_string());
            }
        }

        // Prefer FrontCover picture, fallback to first picture
        let pic = t
            .pictures()
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or_else(|| t.pictures().first());

        if let Some(picture) = pic {
            artwork_path = save_artwork_cached(picture.data(), artwork_dir)?;
        }
    }

    Ok(ExtractedMetadata {
        title,
        artist,
        album,
        album_artist,
        genre,
        year,
        track_number,
        disc_number,
        duration_ms,
        sample_rate,
        bitrate,
        codec,
        artwork_path,
        isrc: tag.and_then(|t| t.get_string(&lofty::tag::ItemKey::Isrc)).map(str::to_owned),
        file_hash,
    })
}

fn save_artwork_cached(bytes: &[u8], artwork_dir: &Path) -> AppResult<Option<String>> {
    if bytes.is_empty() {
        return Ok(None);
    }
    fs::create_dir_all(artwork_dir)?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let hash = hex::encode(hasher.finalize());
    let ext = if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "png"
    } else {
        "jpg"
    };
    let dest: PathBuf = artwork_dir.join(format!("{hash}.{ext}"));
    if !dest.exists() {
        fs::write(&dest, bytes)?;
    }
    Ok(Some(dest.to_string_lossy().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn fast_hash_is_deterministic_and_unique() {
        let dir = tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        fs::write(&a, b"hello-audio-1").unwrap();
        fs::write(&b, b"hello-audio-2").unwrap();

        let ha1 = compute_fast_file_hash(&a).unwrap();
        let ha2 = compute_fast_file_hash(&a).unwrap();
        let hb = compute_fast_file_hash(&b).unwrap();

        assert_eq!(ha1, ha2);
        assert_ne!(ha1, hb);
    }
}
