use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{
    AppPreferences, HybridMix, HybridRecommendationItem, HybridRecommendationsResult,
    RecommendationMix, RecommendedArtist, Track,
};
use crate::sources::{
    AudiusSource, InternetArchiveSource, JamendoSource, JellyfinSource, MusicSource,
    OpenSubsonicSource, WikimediaCommonsSource,
};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Default)]
pub struct RecommendationSources<'a> {
    pub audius: Option<&'a AudiusSource>,
    pub internet_archive: Option<&'a InternetArchiveSource>,
    pub wikimedia: Option<&'a WikimediaCommonsSource>,
    pub jamendo: Option<&'a JamendoSource>,
}

fn normalize_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

const VARIANT_MARKERS: &[&str] = &[
    "remix",
    "cover",
    "karaoke",
    "tribute",
    "sped up",
    "slowed",
    "reverb",
    "8d",
    "16d",
    "32d",
    "mashup",
    "bootleg",
    "flip",
    "instrumental",
    "lofi",
    "lo fi",
];

/// Strict recording identity verifier: requires matching normalized artist AND title,
/// rejects remix/cover/slowed/mashup mismatches when the requested title is not a variant,
/// and enforces duration tolerance (+/- 15%) when both durations are known.
pub fn is_strict_recording_match(
    want_title: &str,
    want_artist: &str,
    want_duration_ms: Option<u64>,
    cand_title: &str,
    cand_artist: &str,
    cand_duration_ms: u64,
) -> bool {
    let wt = normalize_text(want_title);
    let wa = normalize_text(want_artist);
    let ct = normalize_text(cand_title);
    let ca = normalize_text(cand_artist);

    if wt.is_empty() || wa.is_empty() || ct.is_empty() || ca.is_empty() {
        return false;
    }
    let title_ok = ct == wt || ct.starts_with(&format!("{wt} ")) || ct.ends_with(&format!(" {wt}"));
    let artist_ok = ca == wa || ca.contains(&wa) || wa.contains(&ca);
    if !title_ok || !artist_ok {
        return false;
    }
    for marker in VARIANT_MARKERS {
        let want_has = wt.contains(marker);
        let cand_has = ct.contains(marker);
        if cand_has && !want_has {
            return false;
        }
    }
    if let Some(wd) = want_duration_ms {
        if wd > 0 && cand_duration_ms > 0 {
            let diff = cand_duration_ms.abs_diff(wd);
            if diff > wd / 6 + 5_000 {
                return false;
            }
        }
    }
    true
}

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

fn detect_track_language(t: &Track) -> Option<&'static str> {
    let combined = format!(
        "{} {} {} {}",
        t.title,
        t.artist,
        t.album,
        t.genre.as_deref().unwrap_or("")
    );
    for ch in combined.chars() {
        let code = ch as u32;
        if (0x0C80..=0x0CFF).contains(&code) {
            return Some("Kannada");
        }
        if (0x0C00..=0x0C7F).contains(&code) {
            return Some("Telugu");
        }
        if (0x0B80..=0x0BFF).contains(&code) {
            return Some("Tamil");
        }
        if (0x0900..=0x097F).contains(&code) {
            return Some("Hindi");
        }
    }
    let low = combined.to_lowercase();
    if low.contains("kannada") || low.contains("sandalwood") {
        Some("Kannada")
    } else if low.contains("telugu") || low.contains("tollywood") {
        Some("Telugu")
    } else if low.contains("tamil") || low.contains("kollywood") {
        Some("Tamil")
    } else if low.contains("hindi") || low.contains("bollywood") {
        Some("Hindi")
    } else {
        None
    }
}

fn track_to_hybrid_item(t: &Track, reason: String) -> HybridRecommendationItem {
    HybridRecommendationItem {
        id: format!("local-{}", t.id),
        title: t.title.clone(),
        artist: t.artist.clone(),
        album: Some(t.album.clone()),
        mbid: None,
        availability: "playable_local".into(),
        source_label: "Local Library".into(),
        reason,
        local_track: Some(t.clone()),
        remote_track: None,
    }
}

#[derive(Debug, Deserialize)]
struct MbArtistSearchResp {
    artists: Vec<MbArtistDto>,
}

#[derive(Debug, Deserialize)]
struct MbArtistDto {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct LbRadioResp {
    payload: Option<LbRadioPayload>,
}

#[derive(Debug, Deserialize)]
struct LbRadioPayload {
    jspf: Option<LbJspf>,
}

#[derive(Debug, Deserialize)]
struct LbJspf {
    playlist: Option<LbPlaylist>,
}

#[derive(Debug, Deserialize)]
struct LbPlaylist {
    track: Option<Vec<LbTrackDto>>,
}

#[derive(Debug, Deserialize)]
struct LbTrackDto {
    title: Option<String>,
    creator: Option<String>,
    album: Option<String>,
    identifier: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct LbSimilarArtistDto {
    artist_mbid: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct MbRecordingSearchResp {
    recordings: Vec<MbRecordingDto>,
}

#[derive(Debug, Deserialize)]
struct MbRecordingDto {
    id: String,
    title: String,
}

async fn resolve_artist_mbid(client: &reqwest::Client, artist: &str) -> Option<String> {
    let resp = client
        .get("https://musicbrainz.org/ws/2/artist/")
        .query(&[
            ("query", &format!("artist:\"{}\"", artist)),
            ("fmt", &"json".to_string()),
            ("limit", &"1".to_string()),
        ])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let parsed: MbArtistSearchResp = resp.json().await.ok()?;
    let _ = parsed.artists.first().map(|a| &a.name);
    parsed.artists.into_iter().next().map(|a| a.id)
}

async fn fetch_lb_radio_tracks(
    client: &reqwest::Client,
    artist_mbid: &str,
    token: Option<&str>,
) -> Vec<LbTrackDto> {
    // 1. If user supplied a ListenBrainz token, try official /1/explore/lb-radio
    if let Some(tok) = token.map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(resp) = client
            .get("https://api.listenbrainz.org/1/explore/lb-radio")
            .query(&[
                ("prompt", format!("artist:{artist_mbid}")),
                ("mode", "medium".to_string()),
            ])
            .header("Authorization", format!("Token {tok}"))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(parsed) = resp.json::<LbRadioResp>().await {
                    let tracks = parsed
                        .payload
                        .and_then(|p| p.jspf)
                        .and_then(|j| j.playlist)
                        .and_then(|pl| pl.track)
                        .unwrap_or_default();
                    if !tracks.is_empty() {
                        return tracks;
                    }
                }
            }
        }
    }

    // 2. Zero-auth fallback: ListenBrainz Labs Similar Artists + MusicBrainz recordings
    let sim_url = "https://labs.api.listenbrainz.org/similar-artists/json";
    let Ok(sim_resp) = client
        .get(sim_url)
        .query(&[
            ("artist_mbids", artist_mbid),
            (
                "algorithm",
                "session_based_days_7500_session_300_contribution_5_threshold_10_limit_100_filter_True_skip_30",
            ),
        ])
        .send()
        .await
    else {
        return Vec::new();
    };
    if !sim_resp.status().is_success() {
        return Vec::new();
    }
    let Ok(similar) = sim_resp.json::<Vec<LbSimilarArtistDto>>().await else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for sim in similar.into_iter().take(4) {
        tokio::time::sleep(Duration::from_millis(1050)).await;
        if let Ok(rec_resp) = client
            .get("https://musicbrainz.org/ws/2/recording/")
            .query(&[
                ("query", format!("arid:{}", sim.artist_mbid)),
                ("fmt", "json".to_string()),
                ("limit", "3".to_string()),
            ])
            .send()
            .await
        {
            if rec_resp.status().is_success() {
                if let Ok(parsed) = rec_resp.json::<MbRecordingSearchResp>().await {
                    for rec in parsed.recordings {
                        out.push(LbTrackDto {
                            title: Some(rec.title),
                            creator: Some(sim.name.clone()),
                            album: None,
                            identifier: Some(serde_json::Value::String(rec.id)),
                        });
                    }
                }
            }
        }
    }
    out
}

/// Hybrid Cloud + Local Recommendation Engine (ListenBrainz + MusicBrainz + SQLite behavioral ranking).
/// Every cloud candidate is resolved strictly against all configured authorized providers or honestly labeled unavailable.
pub async fn generate_hybrid_recommendations(
    db: &Database,
    prefs: &AppPreferences,
    sources: &RecommendationSources<'_>,
) -> AppResult<HybridRecommendationsResult> {
    let items = db.list_tracks_with_affinity(1000)?;
    let local_mixes = generate_local_mixes(db)?;

    let mut artist_scores: HashMap<String, (f64, usize, Option<String>)> = HashMap::new();
    let mut lang_buckets: HashMap<&'static str, Vec<Track>> = HashMap::new();

    for (t, skips) in &items {
        let score =
            (t.play_count as f64) * 2.0 + if t.liked { 5.0 } else { 0.0 } - (*skips as f64) * 1.5;
        let entry = artist_scores
            .entry(t.artist.clone())
            .or_insert((0.0, 0, t.artwork_path.clone()));
        entry.0 += score;
        entry.1 += 1;
        if entry.2.is_none() {
            entry.2 = t.artwork_path.clone();
        }
        if let Some(lang) = detect_track_language(t) {
            lang_buckets.entry(lang).or_default().push(t.clone());
        }
    }

    let mut ranked_artists: Vec<(String, f64, usize, Option<String>)> = artist_scores
        .into_iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case("Unknown Artist"))
        .map(|(name, (sc, cnt, art))| (name, sc, cnt, art))
        .collect();
    ranked_artists.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut mixes: Vec<HybridMix> = Vec::new();

    // Daily Flow & Discover Mix from local behavioral engine
    for m in local_mixes {
        let title = if m.id == "daily-mix-1" {
            "Daily Flow".to_string()
        } else {
            m.title.clone()
        };
        mixes.push(HybridMix {
            id: m.id,
            title,
            subtitle: m.subtitle,
            reason: m.reason.clone(),
            source: "local_behavioral".into(),
            items: m
                .tracks
                .iter()
                .map(|t| track_to_hybrid_item(t, m.reason.clone()))
                .collect(),
        });
    }

    // Favourite Artist Mix
    if let Some((top_artist, _, _, _)) = ranked_artists.first() {
        let artist_tracks: Vec<HybridRecommendationItem> = items
            .iter()
            .filter(|(t, _)| t.artist.eq_ignore_ascii_case(top_artist))
            .take(15)
            .map(|(t, _)| track_to_hybrid_item(t, format!("Because you listen to {top_artist}")))
            .collect();
        if !artist_tracks.is_empty() {
            mixes.push(HybridMix {
                id: "favourite-artist-mix".into(),
                title: format!("{top_artist} Mix"),
                subtitle: "Tracks from your top played artist".into(),
                reason: format!("Highest affinity score for {top_artist}"),
                source: "local_behavioral".into(),
                items: artist_tracks,
            });
        }
    }

    // Regional Mixes (Kannada, Telugu, Hindi, Tamil)
    for (lang, tracks) in lang_buckets {
        if tracks.is_empty() {
            continue;
        }
        mixes.push(HybridMix {
            id: format!("regional-{}", lang.to_lowercase()),
            title: format!("{lang} Mix"),
            subtitle: format!("Your {lang} library & favourites"),
            reason: format!("Detected {lang} Unicode metadata/tags in your library"),
            source: "local_regional".into(),
            items: tracks
                .iter()
                .take(15)
                .map(|t| track_to_hybrid_item(t, format!("{lang} collection")))
                .collect(),
        });
    }

    // Recently Discovered (newest added_at)
    let mut recent_added: Vec<Track> = items.iter().map(|(t, _)| t.clone()).collect();
    recent_added.sort_by_key(|a| std::cmp::Reverse(a.added_at));
    if !recent_added.is_empty() {
        mixes.push(HybridMix {
            id: "recently-discovered".into(),
            title: "Recently Discovered".into(),
            subtitle: "Fresh additions to your collection".into(),
            reason: "Sorted by most recently indexed tracks".into(),
            source: "local_behavioral".into(),
            items: recent_added
                .iter()
                .take(15)
                .map(|t| track_to_hybrid_item(t, "Recently added".into()))
                .collect(),
        });
    }

    let mut recommended_artists: Vec<RecommendedArtist> = ranked_artists
        .iter()
        .take(6)
        .map(|(name, _, cnt, art)| RecommendedArtist {
            name: name.clone(),
            mbid: None,
            reason: "Top artist in your local listening history".into(),
            local_track_count: *cnt,
            artwork_path: art.clone(),
        })
        .collect();

    // Optional Cloud ListenBrainz + MusicBrainz Collaborative Filtering
    let mut cloud_status = if prefs.listenbrainz_enabled {
        "ListenBrainz cloud discovery active".to_string()
    } else {
        "Offline local mode (enable ListenBrainz in Settings for cloud discovery)".to_string()
    };

    if prefs.listenbrainz_enabled {
        if let Some((seed_artist, _, _, _)) = ranked_artists.first() {
            if let Ok(client) = reqwest::Client::builder()
                .timeout(Duration::from_secs(6))
                .user_agent("PulseWave/2.0.0-alpha.1 (https://github.com/pulsewave)")
                .build()
            {
                if let Some(mbid) = resolve_artist_mbid(&client, seed_artist).await {
                    if let Some(first_art) = recommended_artists.first_mut() {
                        first_art.mbid = Some(mbid.clone());
                    }
                    let lb_tracks = fetch_lb_radio_tracks(
                        &client,
                        &mbid,
                        prefs.listenbrainz_token.as_deref(),
                    )
                    .await;
                    if !lb_tracks.is_empty() {
                        let os_src = prefs
                            .opensubsonic_url
                            .as_deref()
                            .filter(|s| !s.trim().is_empty())
                            .map(|url| {
                                OpenSubsonicSource::new(
                                    url.to_string(),
                                    prefs.opensubsonic_user.clone().unwrap_or_default(),
                                    prefs.opensubsonic_token.clone().unwrap_or_default(),
                                    prefs.opensubsonic_salt.clone().unwrap_or_default(),
                                )
                            });
                        let jf_src = match (
                            prefs.jellyfin_url.as_deref().filter(|s| !s.trim().is_empty()),
                            prefs.jellyfin_api_key.as_deref().filter(|s| !s.trim().is_empty()),
                        ) {
                            (Some(url), Some(key)) => {
                                Some(JellyfinSource::new(url.to_string(), key.to_string()))
                            }
                            _ => None,
                        };
                        let jam_id = prefs
                            .jamendo_client_id
                            .clone()
                            .filter(|s| !s.trim().is_empty())
                            .or_else(|| std::env::var("PULSEWAVE_JAMENDO_CLIENT_ID").ok());

                        let mut lb_items = Vec::new();
                        for (idx, lt) in lb_tracks.into_iter().take(12).enumerate() {
                            let title = lt.title.unwrap_or_else(|| "Unknown Track".into());
                            let artist = lt.creator.unwrap_or_else(|| "Unknown Artist".into());
                            let rec_mbid = lt.identifier.and_then(|v| match v {
                                serde_json::Value::String(s) => Some(s),
                                serde_json::Value::Array(arr) => arr
                                    .into_iter()
                                    .next()
                                    .and_then(|x| x.as_str().map(str::to_string)),
                                _ => None,
                            });

                            // 1. Strict local SQLite library check first
                            let local_match = items.iter().find(|(t, _)| {
                                is_strict_recording_match(
                                    &title,
                                    &artist,
                                    None,
                                    &t.title,
                                    &t.artist,
                                    t.duration_ms,
                                )
                            });
                            if let Some((t, _)) = local_match {
                                lb_items.push(track_to_hybrid_item(
                                    t,
                                    format!("ListenBrainz CF exact match for {seed_artist}"),
                                ));
                                continue;
                            }

                            // 2. Resolve strictly against all configured authorized providers
                            let search_q = format!("{artist} {title}");
                            let mut resolved_remote = None;

                            if let Some(ref os) = os_src {
                                if let Ok(found) = os.search(&search_q, 3).await {
                                    resolved_remote = found.into_iter().find(|r| {
                                        is_strict_recording_match(&title, &artist, None, &r.title, &r.artist, r.duration_ms)
                                    });
                                }
                            }
                            if resolved_remote.is_none() {
                                if let Some(ref jf) = jf_src {
                                    if let Ok(found) = jf.search(&search_q, 3).await {
                                        resolved_remote = found.into_iter().find(|r| {
                                            is_strict_recording_match(&title, &artist, None, &r.title, &r.artist, r.duration_ms)
                                        });
                                    }
                                }
                            }
                            if resolved_remote.is_none() {
                                if let (Some(jam), Some(cid)) = (sources.jamendo, jam_id.as_deref()) {
                                    if let Ok(found) = jam.search_with_client_id(&search_q, cid, 3).await {
                                        resolved_remote = found.into_iter().find(|r| {
                                            is_strict_recording_match(&title, &artist, None, &r.title, &r.artist, r.duration_ms)
                                        });
                                    }
                                }
                            }
                            if resolved_remote.is_none() {
                                if let Some(au) = sources.audius {
                                    if let Ok(found) = au.search(&search_q, 3).await {
                                        resolved_remote = found.into_iter().find(|r| {
                                            is_strict_recording_match(&title, &artist, None, &r.title, &r.artist, r.duration_ms)
                                        });
                                    }
                                }
                            }
                            if resolved_remote.is_none() {
                                if let Some(ia) = sources.internet_archive {
                                    if let Ok(found) = ia.search(&search_q, 3).await {
                                        resolved_remote = found.into_iter().find(|r| {
                                            is_strict_recording_match(&title, &artist, None, &r.title, &r.artist, r.duration_ms)
                                        });
                                    }
                                }
                            }
                            if resolved_remote.is_none() {
                                if let Some(wm) = sources.wikimedia {
                                    if let Ok(found) = wm.search(&search_q, 3).await {
                                        resolved_remote = found.into_iter().find(|r| {
                                            is_strict_recording_match(&title, &artist, None, &r.title, &r.artist, r.duration_ms)
                                        });
                                    }
                                }
                            }

                            if let Some(mut remote) = resolved_remote {
                                remote.is_exact_recording = true;
                                let src_label = format!("{} (via ListenBrainz)", remote.source_kind.as_str());
                                lb_items.push(HybridRecommendationItem {
                                    id: format!("lb-remote-{}-{}", remote.source_kind.as_str(), remote.external_id),
                                    title,
                                    artist,
                                    album: lt.album,
                                    mbid: rec_mbid,
                                    availability: "playable_remote".into(),
                                    source_label: src_label,
                                    reason: format!("ListenBrainz CF strict match for {seed_artist}"),
                                    local_track: None,
                                    remote_track: Some(remote),
                                });
                            } else {
                                lb_items.push(HybridRecommendationItem {
                                    id: format!("lb-meta-{idx}"),
                                    title,
                                    artist,
                                    album: lt.album,
                                    mbid: rec_mbid,
                                    availability: "unavailable".into(),
                                    source_label: "ListenBrainz Metadata Only".into(),
                                    reason: format!("Recommended via ListenBrainz CF for {seed_artist} — no exact recording found in authorized providers"),
                                    local_track: None,
                                    remote_track: None,
                                });
                            }
                        }

                        if !lb_items.is_empty() {
                            mixes.insert(
                                0,
                                HybridMix {
                                    id: "listenbrainz-radio".into(),
                                    title: format!("Personalized Radio · {seed_artist}"),
                                    subtitle: "ListenBrainz collaborative filtering resolved to playable sources".into(),
                                    reason: format!("MusicBrainz MBID {mbid}"),
                                    source: "listenbrainz_hybrid".into(),
                                    items: lb_items,
                                },
                            );
                        }
                    } else {
                        cloud_status = format!("ListenBrainz returned no radio seeds for {seed_artist}; showing local mixes");
                    }
                } else {
                    cloud_status = format!("MusicBrainz MBID not found for {seed_artist}; showing local mixes");
                }
            } else {
                cloud_status = "Cloud HTTP client unavailable; showing local mixes".into();
            }
        }
    }

    Ok(HybridRecommendationsResult {
        mixes,
        recommended_artists,
        cloud_enabled: prefs.listenbrainz_enabled,
        cloud_status,
    })
}

/// Submits a listen to ListenBrainz ONLY when user has explicitly consented (listenbrainz_enabled + token).
pub async fn submit_listenbrainz_listen(
    prefs: &AppPreferences,
    artist: &str,
    track: &str,
    album: Option<&str>,
) -> AppResult<bool> {
    if !prefs.listenbrainz_enabled {
        return Ok(false);
    }
    let token = prefs
        .listenbrainz_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::InvalidInput("ListenBrainz user token not configured".into()))?;

    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let body = serde_json::json!({
        "listen_type": "single",
        "payload": [{
            "listened_at": ts,
            "track_metadata": {
                "artist_name": artist,
                "track_name": track,
                "release_name": album.unwrap_or("")
            }
        }]
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .user_agent("PulseWave/2.0.0-alpha.1")
        .build()
        .map_err(|e| AppError::Source(format!("ListenBrainz client error: {e}")))?;

    let resp = client
        .post("https://api.listenbrainz.org/1/submit-listens")
        .header("Authorization", format!("Token {token}"))
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::Source(format!("ListenBrainz submit failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Source(format!(
            "ListenBrainz HTTP {}",
            resp.status()
        )));
    }
    Ok(true)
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

    #[tokio::test]
    async fn hybrid_recommendations_work_offline_with_regional_mixes() {
        let db = Database::open_in_memory().unwrap();
        let m = ExtractedMetadata {
            title: "ಕನ್ನಡ ಹಾಡು".into(),
            artist: "Sandalwood Artist".into(),
            album: "Kannada Hits".into(),
            album_artist: None,
            genre: Some("Kannada".into()),
            year: Some(2025),
            track_number: Some(1),
            disc_number: Some(1),
            duration_ms: 210_000,
            sample_rate: Some(44_100),
            bitrate: Some(320),
            codec: Some("FLAC".into()),
            artwork_path: None,
            file_hash: "kn-hash-1".into(),
        };
        db.upsert_local_track("C:\\m\\kn.flac", &m, 100).unwrap();
        db.record_play(1).unwrap();

        let prefs = AppPreferences::default(); // listenbrainz_enabled = false
        let sources = RecommendationSources::default();
        let res = generate_hybrid_recommendations(&db, &prefs, &sources)
            .await
            .unwrap();
        assert!(!res.cloud_enabled);
        assert!(res.mixes.iter().any(|mx| mx.id == "daily-mix-1" && mx.title == "Daily Flow"));
        assert!(res.mixes.iter().any(|mx| mx.id == "regional-kannada"));

        // Consent guard: submit_listenbrainz_listen returns Ok(false) when disabled
        let submitted = submit_listenbrainz_listen(&prefs, "Artist", "Track", None)
            .await
            .unwrap();
        assert!(!submitted);
    }

    #[test]
    fn strict_recording_matcher_rejects_remixes_and_covers() {
        assert!(is_strict_recording_match(
            "Midnight Horizon",
            "Synth Artist",
            Some(200_000),
            "Midnight Horizon",
            "Synth Artist",
            202_000
        ));
        assert!(!is_strict_recording_match(
            "Midnight Horizon",
            "Synth Artist",
            Some(200_000),
            "Midnight Horizon (Slowed Reverb Remix)",
            "Synth Artist",
            200_000
        ));
        assert!(!is_strict_recording_match(
            "Midnight Horizon",
            "Synth Artist",
            Some(200_000),
            "Midnight Horizon",
            "Other Cover Band",
            200_000
        ));
        assert!(!is_strict_recording_match(
            "Midnight Horizon",
            "Synth Artist",
            Some(200_000),
            "Midnight Horizon",
            "Synth Artist",
            360_000
        ));
    }
}
