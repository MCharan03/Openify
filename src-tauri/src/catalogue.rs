use crate::{
    commands::AppState,
    db::Database,
    error::{AppError, AppResult},
    models::Track,
};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recording {
    mbid: String,
    title: String,
    artist: String,
    album: String,
    duration_ms: u64,
    isrcs: Vec<String>,
}

#[derive(Serialize)]
pub struct ResultRow {
    recording: Recording,
    source: Option<Track>,
    manual: bool,
}

fn match_source(
    db: &Database,
    recording: Recording,
    correction: Option<i64>,
) -> AppResult<ResultRow> {
    let r = &recording;
    if r.mbid.len() != 36
        || !r.mbid.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(AppError::InvalidInput(
            "Invalid recording identifier".into(),
        ));
    }
    let available = |t: &Track| {
        t.source_kind == "local"
            && db.is_local_path_authorized(&t.file_path)
            && std::path::Path::new(&t.file_path).is_file()
    };
    if let Some(id) = correction.filter(|n| *n != 0) {
        if !db.get_track(id)?.as_ref().is_some_and(available) {
            return Err(AppError::InvalidInput(
                "Choose an indexed local recording.".into(),
            ));
        }
    }
    let mut candidates = Vec::new();
    if r.duration_ms > 0 && !r.title.is_empty() {
        for t in db.search_tracks(&r.title, 100)? {
            if !crate::recording_matcher::is_strict_recording_match(
                &r.title,
                &r.artist,
                Some(r.duration_ms),
                &t.title,
                &t.artist,
                t.duration_ms,
            ) || !available(&t)
            {
                continue;
            }
            let local_code = db.local_isrc(t.id)?;
            let shared = if let Some(code) = local_code.filter(|_| !r.isrcs.is_empty()) {
                if !r.isrcs.contains(&code) {
                    continue;
                }
                true
            } else {
                false
            };
            let album = !r.album.is_empty() && r.album.to_lowercase() == t.album.to_lowercase();
            candidates.push((shared, album, t.id));
        }
    }
    candidates.sort_by(|a, b| b.cmp(a));
    let suggested = candidates
        .first()
        .filter(|first| {
            candidates
                .get(1)
                .is_none_or(|other| (first.0, first.1) != (other.0, other.1))
        })
        .map(|entry| entry.2);
    let (_, track, manual) =
        db.associate_recording("musicbrainz", &r.mbid, correction, suggested)?;
    let source = match track {
        Some(id) => db.get_track(id)?.filter(available),
        None => None,
    };
    Ok(ResultRow {
        recording,
        source,
        manual,
    })
}

#[tauri::command]
pub fn choose_recording(
    state: State<'_, AppState>,
    recording: Recording,
    correction: Option<i64>,
) -> AppResult<ResultRow> {
    match_source(&state.db, recording, correction)
}

fn relevance(query: &str, artist: &str, title: &str) -> (bool, usize) {
    let tokens = |s: &str| {
        s.to_lowercase()
            .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let q = tokens(query);
    let a = tokens(artist);
    let t = tokens(title);
    let exact = q == t
        || q == [a.as_slice(), t.as_slice()].concat()
        || q == [t.as_slice(), a.as_slice()].concat();
    let extra = a.iter().chain(&t).filter(|term| !q.contains(term)).count();
    (!exact, extra)
}

#[tauri::command]
pub async fn search_recordings(
    state: State<'_, AppState>,
    query: String,
) -> AppResult<Vec<ResultRow>> {
    static GATE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let terms = query
        .split_whitespace()
        .flat_map(|word| word.split(|c: char| c.is_ascii_punctuation()))
        .filter(|w| !w.is_empty())
        .take(16)
        .map(|w| format!("\"{w}\""))
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let guard = GATE.lock().await;
    let response = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent("PulseWave/2.0 (https://github.com/MCharan03/Openify)")
        .build()
        .map_err(|_| AppError::Source("Cannot initialize catalogue.".into()))?
        .get("https://musicbrainz.org/ws/2/recording/")
        .query(&[
            ("fmt", "json"),
            ("limit", "12"),
            ("query", &terms.join(" AND ")),
        ])
        .send()
        .await;
    tokio::time::sleep(std::time::Duration::from_millis(1050)).await;
    drop(guard);
    let data: serde_json::Value = response
        .and_then(|r| r.error_for_status())
        .map_err(|_| {
            AppError::Source("MusicBrainz unavailable. Library search is still available.".into())
        })?
        .json()
        .await
        .map_err(|_| AppError::Source("Invalid catalogue response.".into()))?;
    let rows = data["recordings"]
        .as_array()
        .ok_or_else(|| AppError::Source("Missing recordings.".into()))?;
    let mut results = Vec::new();
    for row in rows {
        let (Some(id), Some(title), Some(credits)) = (
            row["id"].as_str(),
            row["title"].as_str(),
            row["artist-credit"].as_array(),
        ) else {
            continue;
        };
        let artist = credits
            .iter()
            .map(|c| {
                format!(
                    "{}{}",
                    c["name"].as_str().unwrap_or(""),
                    c["joinphrase"].as_str().unwrap_or("")
                )
            })
            .collect::<String>();
        let recording = Recording {
            mbid: id.into(),
            title: title.into(),
            artist,
            album: row["releases"][0]["title"].as_str().unwrap_or("").into(),
            duration_ms: row["length"].as_u64().unwrap_or(0),
            isrcs: row["isrcs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect(),
        };
        results.push(match_source(&state.db, recording, None)?);
    }
    results
        .sort_by_cached_key(|row| relevance(&query, &row.recording.artist, &row.recording.title));
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_artist_and_title_precede_titles_containing_artist_name() {
        assert!(
            relevance("Artist Signal", "Artist", "Signal")
                < relevance("Artist Signal", "Other", "Signal (Artist)")
        );
        assert!(
            relevance("Artist Signal", "Artist", "Signal")
                < relevance("Artist Signal", "Artist", "Signal (Live)")
        );
    }
}
