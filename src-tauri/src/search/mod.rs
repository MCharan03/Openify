use crate::db::Database;
use crate::models::Track;
use crate::models::{RemoteTrackResult, SourceKind};

fn words(value: &str) -> String {
    value.to_lowercase().split(|c: char| !c.is_alphanumeric() && !matches!(c as u32, 0x0900..=0x0dff))
        .filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")
}

// Keep alternate providers separate. A matching label is not a recording identifier.
pub fn rank_sources(query: &str, results: &mut Vec<RemoteTrackResult>) {
    let needle = words(query);
    let mut seen = std::collections::HashSet::new();
    results.sort_by_cached_key(|r| {
        let title = words(&r.title);
        let artist = words(&r.artist);
        let both = format!("{artist} {title}");
        let relevance = if title == needle || both == needle || format!("{title} {artist}") == needle {
            0
        } else if artist == needle || title.starts_with(&needle) {
            1
        } else if needle.split_whitespace().all(|word| both.contains(word)) {
            2
        } else {
            3
        };
        (r.source_kind == SourceKind::RadioBrowser, !r.is_streamable, relevance)
    });
    results.retain(|r| {
        let id = r.external_id.trim();
        !id.is_empty() && seen.insert((r.source_kind.as_str(), id.to_owned()))
    });
}

/// Computes bounded Levenshtein edit distance for fuzzy typo tolerance.
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let n = a_chars.len();
    let m = b_chars.len();
    if n == 0 {
        return m;
    }
    if m == 0 {
        return n;
    }
    let mut prev: Vec<usize> = (0..=m).collect();
    let mut curr = vec![0; m + 1];
    for i in 1..=n {
        curr[0] = i;
        for j in 1..=m {
            let cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[m]
}

/// Expands romanized regional language queries to include native script equivalents.
pub fn expand_regional_terms(query: &str) -> Vec<String> {
    let lower = query.trim().to_lowercase();
    let mut out = vec![query.trim().to_string()];
    let aliases = [
        ("kannada", "ಕನ್ನಡ"),
        ("telugu", "తెలుగు"),
        ("hindi", "हिन्दी"),
        ("tamil", "தமிழ்"),
    ];
    for (rom, native) in aliases {
        if lower.contains(rom) {
            out.push(native.to_string());
        } else if query.contains(native) {
            out.push(rom.to_string());
        }
    }
    out
}

/// Searches local SQLite FTS5 across expanded regional terms, with fuzzy typo fallback.
pub fn intelligent_local_search(db: &Database, query: &str, limit: usize) -> Vec<Track> {
    let terms = expand_regional_terms(query);
    let mut seen = std::collections::HashSet::new();
    let mut results = Vec::new();

    for t in &terms {
        if let Ok(hits) = db.search_tracks(t, limit) {
            for h in hits {
                if seen.insert(h.id) {
                    results.push(h);
                }
            }
        }
    }

    if !results.is_empty() {
        results.truncate(limit);
        return results;
    }

    // Typo-tolerance fallback over indexed tracks
    let q_low = query.trim().to_lowercase();
    if q_low.len() < 3 {
        return results;
    }
    if let Ok(all) = db.list_tracks(1000, 0) {
        let mut scored: Vec<(usize, Track)> = all
            .into_iter()
            .filter_map(|tr| {
                let title_l = tr.title.to_lowercase();
                let artist_l = tr.artist.to_lowercase();
                if title_l.contains(&q_low) || artist_l.contains(&q_low) {
                    return Some((0, tr));
                }
                let d_title = title_l
                    .split_whitespace()
                    .map(|w| levenshtein(&q_low, w))
                    .min()
                    .unwrap_or(99);
                let d_artist = artist_l
                    .split_whitespace()
                    .map(|w| levenshtein(&q_low, w))
                    .min()
                    .unwrap_or(99);
                let best = d_title.min(d_artist);
                if best <= 2 {
                    Some((best, tr))
                } else {
                    None
                }
            })
            .collect();
        scored.sort_by_key(|(d, _)| *d);
        return scored.into_iter().take(limit).map(|(_, t)| t).collect();
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::ExtractedMetadata;

    #[test]
    fn fuzzy_and_romanized_regional_search_works() {
        let db = Database::open_in_memory().unwrap();
        let samples = [
            ("h1", "Midnight Synthwave", "Neon Pulse"),
            ("h2", "ಕನ್ನಡ ಭಾವಗೀತೆ", "Bengaluru Choir"),
            ("h3", "తెలుగు మెలోడీ", "Hyderabad Ensemble"),
        ];
        for (i, (h, title, artist)) in samples.iter().enumerate() {
            let m = ExtractedMetadata {
                title: (*title).into(),
                artist: (*artist).into(),
                album: "Regional".into(),
                album_artist: None,
                genre: Some("Regional".into()),
                year: Some(2026),
                track_number: Some((i + 1) as u32),
                disc_number: Some(1),
                duration_ms: 180_000,
                sample_rate: Some(44_100),
                bitrate: Some(320),
                codec: Some("FLAC".into()),
                artwork_path: None,
                isrc: None,
                file_hash: (*h).into(),
            };
            db.upsert_local_track(&format!("C:\\m\\{i}.flac"), &m, 100)
                .unwrap();
        }

        // Typo tolerance: "syntwave" -> "Midnight Synthwave"
        let typo_hits = intelligent_local_search(&db, "syntwave", 10);
        assert_eq!(typo_hits.len(), 1);
        assert_eq!(typo_hits[0].title, "Midnight Synthwave");

        // Romanized query "kannada" -> matches "ಕನ್ನಡ ಭಾವಗೀತೆ"
        let kn_hits = intelligent_local_search(&db, "kannada", 10);
        assert_eq!(kn_hits.len(), 1);

        // Romanized query "telugu" -> matches "తెలుగు మెలోడీ"
        let te_hits = intelligent_local_search(&db, "telugu", 10);
        assert_eq!(te_hits.len(), 1);
    }
}
