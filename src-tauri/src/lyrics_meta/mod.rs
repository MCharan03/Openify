use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{LyricLine, LyricsResult};
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrclibResponse {
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}

/// Parses standard `[mm:ss.xx]` or `[mm:ss.xxx]` LRC timestamps into sorted `LyricLine`s.
pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw in lrc.lines() {
        let trimmed = raw.trim();
        if !trimmed.starts_with('[') {
            continue;
        }
        if let Some(close_idx) = trimmed.find(']') {
            let tag = &trimmed[1..close_idx];
            let text = trimmed[close_idx + 1..].trim().to_string();
            if let Some((min_s, sec_s)) = tag.split_once(':') {
                if let (Ok(mins), Ok(secs)) = (min_s.parse::<u64>(), sec_s.parse::<f64>()) {
                    let time_ms = mins * 60_000 + (secs * 1000.0).round() as u64;
                    if !text.is_empty() {
                        lines.push(LyricLine { time_ms, text });
                    }
                }
            }
        }
    }
    lines.sort_by_key(|l| l.time_ms);
    lines
}

pub async fn fetch_lyrics_cached(
    db: &Database,
    title: &str,
    artist: &str,
    album: Option<&str>,
    duration_secs: Option<u64>,
) -> AppResult<LyricsResult> {
    let cache_key = format!(
        "{}::{}",
        artist.trim().to_lowercase(),
        title.trim().to_lowercase()
    );

    if let Some((synced_opt, plain_opt, provider)) = db.get_cached_lyrics(&cache_key)? {
        let synced_lines = synced_opt.as_deref().map(parse_lrc).unwrap_or_default();
        return Ok(LyricsResult {
            track_title: title.to_string(),
            artist_name: artist.to_string(),
            synced_lines,
            plain_text: plain_opt,
            provider,
        });
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("PulseWave/0.2.0 (https://example.com)")
        .build()
        .map_err(|e| AppError::Source(format!("Lyrics HTTP client failed: {e}")))?;

    let mut req = client
        .get("https://lrclib.net/api/get")
        .query(&[("track_name", title), ("artist_name", artist)]);
    if let Some(al) = album.filter(|s| !s.is_empty() && *s != "Unknown Album") {
        req = req.query(&[("album_name", al)]);
    }
    if let Some(dur) = duration_secs.filter(|&d| d > 0) {
        req = req.query(&[("duration", &dur.to_string())]);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| AppError::Source(format!("LRCLIB request failed: {e}")))?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(LyricsResult {
            track_title: title.to_string(),
            artist_name: artist.to_string(),
            synced_lines: Vec::new(),
            plain_text: None,
            provider: "lrclib (not found)".into(),
        });
    }

    if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(AppError::Source(
            "LRCLIB rate limit exceeded (HTTP 429)".into(),
        ));
    }

    if !resp.status().is_success() {
        return Err(AppError::Source(format!("LRCLIB HTTP {}", resp.status())));
    }

    let payload: LrclibResponse = resp
        .json()
        .await
        .map_err(|e| AppError::Source(format!("Invalid LRCLIB JSON: {e}")))?;

    let _ = db.put_cached_lyrics(
        &cache_key,
        payload.synced_lyrics.as_deref(),
        payload.plain_lyrics.as_deref(),
        "lrclib",
    );

    let synced_lines = payload
        .synced_lyrics
        .as_deref()
        .map(parse_lrc)
        .unwrap_or_default();

    Ok(LyricsResult {
        track_title: title.to_string(),
        artist_name: artist.to_string(),
        synced_lines,
        plain_text: payload.plain_lyrics,
        provider: "lrclib".into(),
    })
}

#[derive(Debug, Deserialize)]
struct MbSearchResponse {
    recordings: Option<Vec<MbRecording>>,
}

#[derive(Debug, Deserialize)]
struct MbRecording {
    releases: Option<Vec<MbRelease>>,
}

#[derive(Debug, Deserialize)]
struct MbRelease {
    id: String,
}

/// Queries MusicBrainz (with required descriptive User-Agent) + Cover Art Archive for missing artwork.
pub async fn lookup_cover_art_url(title: &str, artist: &str) -> AppResult<Option<String>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("PulseWave/0.2.0 (contact@example.com)")
        .build()
        .map_err(|e| AppError::Source(format!("MusicBrainz HTTP client failed: {e}")))?;

    let q = format!("recording:\"{title}\" AND artist:\"{artist}\"");
    let resp = client
        .get("https://musicbrainz.org/ws/2/recording/")
        .query(&[("query", q.as_str()), ("fmt", "json"), ("limit", "1")])
        .send()
        .await
        .map_err(|e| AppError::Source(format!("MusicBrainz request failed: {e}")))?;

    if !resp.status().is_success() {
        return Ok(None);
    }

    let mb: MbSearchResponse = resp
        .json()
        .await
        .map_err(|e| AppError::Source(format!("Invalid MusicBrainz JSON: {e}")))?;

    let release_id = mb
        .recordings
        .unwrap_or_default()
        .into_iter()
        .flat_map(|r| r.releases.unwrap_or_default())
        .map(|rel| rel.id)
        .next();

    Ok(release_id.map(|id| format!("https://coverartarchive.org/release/{id}/front-500")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synced_lrc_timestamps() {
        let sample = "[00:12.50]First line\n[01:05.00]Second line\n[ar:Artist]\n";
        let parsed = parse_lrc(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].time_ms, 12_500);
        assert_eq!(parsed[0].text, "First line");
        assert_eq!(parsed[1].time_ms, 65_000);
    }
}
