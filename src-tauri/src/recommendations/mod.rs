use crate::db::Database;
use crate::error::AppResult;
use crate::models::{RecommendationMix, Track};
use std::collections::{HashMap, HashSet};

/// Generates explainable personalized mixes from local listening history, likes, genres, and skip ratios.
pub fn generate_local_mixes(db: &Database) -> AppResult<Vec<RecommendationMix>> {
    let items = db.list_tracks_with_affinity(1000)?;
    if items.is_empty() {
        return Ok(Vec::new());
    }

    let mut artist_scores: HashMap<String, f64> = HashMap::new();
    let mut genre_scores: HashMap<String, f64> = HashMap::new();

    for (t, skips) in &items {
        let base =
            (t.play_count as f64) * 2.0 + if t.liked { 5.0 } else { 0.0 } - (*skips as f64) * 1.5;
        *artist_scores.entry(t.artist.clone()).or_insert(0.0) += base;
        if let Some(ref g) = t.genre {
            *genre_scores.entry(g.clone()).or_insert(0.0) += base;
        }
    }

    // 1. Daily Mix: highest combined affinity (plays + likes + artist/genre affinity - skips)
    let mut scored_daily: Vec<(f64, Track)> = items
        .iter()
        .map(|(t, skips)| {
            let a_score = artist_scores.get(&t.artist).copied().unwrap_or(0.0) * 0.25;
            let g_score = t
                .genre
                .as_ref()
                .and_then(|g| genre_scores.get(g))
                .copied()
                .unwrap_or(0.0)
                * 0.15;
            let track_score = (t.play_count as f64) * 1.5 + if t.liked { 6.0 } else { 0.0 }
                - (*skips as f64) * 2.0
                + a_score
                + g_score;
            (track_score, t.clone())
        })
        .collect();
    scored_daily.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let daily_tracks: Vec<Track> = scored_daily.into_iter().take(20).map(|(_, t)| t).collect();

    // 2. Discovery Mix: unplayed or low-play tracks matching preferred genres/artists
    let mut scored_discovery: Vec<(f64, Track)> = items
        .iter()
        .filter(|(t, skips)| t.play_count <= 1 && *skips == 0)
        .map(|(t, _)| {
            let a_score = artist_scores.get(&t.artist).copied().unwrap_or(0.0) * 0.4;
            let g_score = t
                .genre
                .as_ref()
                .and_then(|g| genre_scores.get(g))
                .copied()
                .unwrap_or(0.0)
                * 0.3;
            let recency = (t.added_at as f64) * 1e-9;
            (a_score + g_score + recency, t.clone())
        })
        .collect();
    scored_discovery.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let discovery_tracks: Vec<Track> = scored_discovery
        .into_iter()
        .take(20)
        .map(|(_, t)| t)
        .collect();

    let top_artist = artist_scores
        .iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(k, _)| k.clone());

    let top_genre = genre_scores
        .iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(k, _)| k.clone());

    let mut mixes = Vec::new();
    if !daily_tracks.is_empty() {
        let reason = match (&top_artist, &top_genre) {
            (Some(a), Some(g)) => format!("Based on your plays of {a} and {g} tracks"),
            (Some(a), None) => format!("Based on your frequent plays of {a}"),
            _ => "Based on your liked songs and play history".to_string(),
        };
        mixes.push(RecommendationMix {
            id: "daily-mix-1".into(),
            title: "Daily Mix 1".into(),
            subtitle: "Your favourites and high-completion tracks".into(),
            reason,
            tracks: daily_tracks,
        });
    }

    if !discovery_tracks.is_empty() {
        let mut seen = HashSet::new();
        let deduped: Vec<Track> = discovery_tracks
            .into_iter()
            .filter(|t| seen.insert(t.id))
            .collect();
        mixes.push(RecommendationMix {
            id: "discovery-mix".into(),
            title: "Discovery Mix".into(),
            subtitle: "Unplayed tracks matching your taste profile".into(),
            reason: top_genre
                .map(|g| format!("Matches your interest in {g}"))
                .unwrap_or_else(|| "Freshly indexed tracks you haven't played yet".into()),
            tracks: deduped,
        });
    }

    Ok(mixes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::ExtractedMetadata;

    #[test]
    fn generates_daily_and_discovery_mixes() {
        let db = Database::open_in_memory().unwrap();
        for i in 1..=5 {
            let m = ExtractedMetadata {
                title: format!("Track {i}"),
                artist: if i <= 3 {
                    "Synth Artist".into()
                } else {
                    "Ambient Artist".into()
                },
                album: "Album".into(),
                album_artist: None,
                genre: Some("Synthwave".into()),
                year: Some(2025),
                track_number: Some(i),
                disc_number: Some(1),
                duration_ms: 180_000,
                sample_rate: Some(44_100),
                bitrate: Some(320),
                codec: Some("FLAC".into()),
                artwork_path: None,
                file_hash: format!("hash-{i}"),
            };
            db.upsert_local_track(&format!("C:\\m\\{i}.flac"), &m, 100)
                .unwrap();
        }
        db.record_play(1).unwrap();
        db.record_play(1).unwrap();
        db.toggle_like(1).unwrap();

        let mixes = generate_local_mixes(&db).unwrap();
        assert!(!mixes.is_empty());
        assert_eq!(mixes[0].id, "daily-mix-1");
        assert_eq!(mixes[0].tracks[0].id, 1);
    }
}
