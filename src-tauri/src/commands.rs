use crate::audio::dsp::{preset_bands, EqConfig};
use crate::audio::{AudioCommand, AudioEngine};
use crate::db::Database;
use crate::error::AppResult;
use crate::indexer::scan_folder;
use crate::lyrics_meta::{fetch_lyrics_cached, lookup_cover_art_url};
use crate::models::{
    AlbumSummary, AppPreferences, ArtistSummary, AudioDeviceInfo, HybridRecommendationsResult,
    ListeningStats, LyricsResult, PlaybackStateSnapshot, Playlist, ProviderCapability,
    ProviderStatus, RecommendationMix, RemoteArtistResult, RemotePlaylistResult, RemoteTrackResult,
    RepeatMode, ScanSummary, SourceKind, Track, UnifiedSearchResults,
};
use crate::os_integration::set_windows_autostart;
use crate::playback::PlaybackController;
use crate::recommendations::{
    generate_hybrid_recommendations, generate_local_mixes, submit_listenbrainz_listen,
    RecommendationSources,
};
use crate::search::intelligent_local_search;
use crate::sources::{
    list_provider_capabilities, AudiusSource, InternetArchiveSource, JamendoSource, JellyfinSource,
    MusicSource, OpenSubsonicSource, RadioBrowserSource, SoundCloudSource, WikimediaCommonsSource,
};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Manager, State};

pub struct AppState {
    pub db: Arc<Database>,
    pub playback: Arc<PlaybackController>,
    pub artwork_dir: PathBuf,
    pub audius: Arc<AudiusSource>,
    pub internet_archive: Arc<InternetArchiveSource>,
    pub radio_browser: Arc<RadioBrowserSource>,
    pub jamendo: Arc<JamendoSource>,
    pub soundcloud: Arc<SoundCloudSource>,
    pub wikimedia: Arc<WikimediaCommonsSource>,
}

#[tauri::command]
pub fn scan_music_folder(state: State<'_, AppState>, folder: String) -> AppResult<ScanSummary> {
    scan_folder(
        &state.db,
        PathBuf::from(folder).as_path(),
        &state.artwork_dir,
    )
}

#[tauri::command]
pub fn list_watched_folders(state: State<'_, AppState>) -> AppResult<Vec<String>> {
    state.db.list_watched_folders()
}

#[tauri::command]
pub fn list_tracks(
    state: State<'_, AppState>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> AppResult<Vec<Track>> {
    state
        .db
        .list_tracks(limit.unwrap_or(500), offset.unwrap_or(0))
}

#[tauri::command]
pub fn search_local_tracks(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> AppResult<Vec<Track>> {
    state.db.catalogue_recordings(intelligent_local_search(
        &state.db,
        &query,
        limit.unwrap_or(100),
    ))
}

#[tauri::command]
pub fn resolve_recording(state: State<'_, AppState>, video: String, title: String, duration_ms: Option<u64>,
    correction: Option<i64>) -> AppResult<(i64, Option<Track>, bool)> {
    if video.len() != 11 || !video.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err(crate::error::AppError::InvalidInput("Invalid video identity".into()));
    }
    let db = &state.db;
    let usable = |t: &Track| t.source_kind == "local" && db.is_local_path_authorized(&t.file_path)
        && std::path::Path::new(&t.file_path).is_file();
    if let Some(id) = correction.filter(|id| *id != 0) {
        if !db.get_track(id)?.as_ref().is_some_and(usable) {
            return Err(crate::error::AppError::InvalidInput("Choose an indexed local file.".into()));
        }
    }
    let mut suggested = None;
    if let Some((artist, song)) = title.split_once(" - ") {
        let song = song.trim().trim_end_matches(" (Official Audio)").trim_end_matches(" (Official Music Video)");
        let candidates = db.search_tracks(song, 100)?;
        let mut matches = candidates.iter().filter(|t| duration_ms.is_some_and(|ms| ms > 0) &&
            crate::recommendations::is_strict_recording_match(song, artist, duration_ms, &t.title, &t.artist, t.duration_ms)
            && usable(t));
        if let Some(first) = matches.next() {
            if matches.next().is_none() { suggested = Some(first.id); }
        }
    }
    let (id, track, manual) = db.recording_match(&video, correction, suggested)?;
    Ok((id, match track {
        Some(track_id) => db.get_track(track_id)?.filter(usable),
        None => None,
    }, manual))
}

#[tauri::command]
pub async fn search_youtube(query: String) -> Result<serde_json::Value, String> {
    let query = query.trim();
    if query.is_empty() || query.chars().count() > 256 {
        return Err("Enter a YouTube query of up to 256 characters.".into());
    }
    crate::youtube::search(query).await.map_err(String::from)
}

#[tauri::command]
pub async fn search_unified(
    state: State<'_, AppState>,
    query: String,
    include_audius: bool,
    include_ia: bool,
) -> AppResult<UnifiedSearchResults> {
    let trimmed = query.trim().to_string();
    if trimmed.is_empty() {
        return Ok(UnifiedSearchResults {
            query: trimmed,
            local_tracks: Vec::new(),
            remote_tracks: Vec::new(),
            remote_artists: Vec::new(),
            remote_playlists: Vec::new(),
            provider_statuses: Vec::new(),
        });
    }
    let _ = state.db.save_search_history(&trimmed);

    let local_tracks = state.db.catalogue_recordings(intelligent_local_search(&state.db, &trimmed, 60))?;

    let mut statuses = vec![ProviderStatus {
        provider: SourceKind::Local,
        available: true,
        message: format!("{} matches", local_tracks.len()),
    }];

    let (audius_tracks, audius_artists, audius_playlists, ia_tracks, rb_tracks) = tokio::join!(
        async {
            if include_audius {
                Some(state.audius.search(&trimmed, 20).await)
            } else {
                None
            }
        },
        async {
            if include_audius {
                Some(state.audius.search_artists(&trimmed, 8).await)
            } else {
                None
            }
        },
        async {
            if include_audius {
                Some(state.audius.search_playlists(&trimmed, 8).await)
            } else {
                None
            }
        },
        async {
            if include_ia {
                Some(state.internet_archive.search(&trimmed, 10).await)
            } else {
                None
            }
        },
        async {
            if include_ia {
                Some(state.radio_browser.search(&trimmed, 8).await)
            } else {
                None
            }
        }
    );

    let mut remote_tracks = Vec::new();
    let mut remote_artists = Vec::new();
    let mut remote_playlists = Vec::new();

    if let Some(res) = audius_tracks {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::Audius,
                    available: true,
                    message: format!("{} tracks", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::Audius,
                available: false,
                message: e.to_string(),
            }),
        }
    }
    if let Some(Ok(list)) = audius_artists {
        remote_artists.extend(list);
    }
    if let Some(Ok(list)) = audius_playlists {
        remote_playlists.extend(list);
    }
    if let Some(res) = ia_tracks {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::InternetArchive,
                    available: true,
                    message: format!("{} items", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::InternetArchive,
                available: false,
                message: e.to_string(),
            }),
        }
    }
    if let Some(res) = rb_tracks {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::RadioBrowser,
                    available: true,
                    message: format!("{} stations", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::RadioBrowser,
                available: false,
                message: e.to_string(),
            }),
        }
    }

    let prefs = load_preferences(&state.db);
    let jamendo_id = prefs
        .jamendo_client_id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| std::env::var("PULSEWAVE_JAMENDO_CLIENT_ID").ok());
    let sc_id = prefs
        .soundcloud_client_id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| std::env::var("PULSEWAVE_SOUNDCLOUD_CLIENT_ID").ok());
    let os_url = prefs
        .opensubsonic_url
        .clone()
        .filter(|s| !s.trim().is_empty());
    let jf_url = prefs.jellyfin_url.clone().filter(|s| !s.trim().is_empty());
    let jf_key = prefs
        .jellyfin_api_key
        .clone()
        .filter(|s| !s.trim().is_empty());

    let (wm_res, jam_res, sc_res, os_res, jf_res) = tokio::join!(
        async {
            if include_ia {
                Some(state.wikimedia.search(&trimmed, 10).await)
            } else {
                None
            }
        },
        async {
            if let Some(cid) = jamendo_id.as_deref() {
                Some(state.jamendo.search_with_client_id(&trimmed, cid, 12).await)
            } else {
                None
            }
        },
        async {
            if let Some(cid) = sc_id.as_deref() {
                Some(
                    state
                        .soundcloud
                        .search_with_client_id(&trimmed, cid, 10)
                        .await,
                )
            } else {
                None
            }
        },
        async {
            if let Some(url) = os_url {
                let src = OpenSubsonicSource::new(
                    url,
                    prefs.opensubsonic_user.clone().unwrap_or_default(),
                    prefs.opensubsonic_token.clone().unwrap_or_default(),
                    prefs.opensubsonic_salt.clone().unwrap_or_default(),
                );
                Some(src.search(&trimmed, 15).await)
            } else {
                None
            }
        },
        async {
            if let (Some(url), Some(key)) = (jf_url, jf_key) {
                let src = JellyfinSource::new(url, key);
                Some(src.search(&trimmed, 15).await)
            } else {
                None
            }
        }
    );

    if let Some(res) = wm_res {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::WikimediaCommons,
                    available: true,
                    message: format!("{} files", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::WikimediaCommons,
                available: false,
                message: e.to_string(),
            }),
        }
    }
    if let Some(res) = jam_res {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::Jamendo,
                    available: true,
                    message: format!("{} tracks", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::Jamendo,
                available: false,
                message: e.to_string(),
            }),
        }
    }
    if let Some(res) = sc_res {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::SoundCloud,
                    available: true,
                    message: format!("{} tracks", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::SoundCloud,
                available: false,
                message: e.to_string(),
            }),
        }
    }
    if let Some(res) = os_res {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::OpenSubsonic,
                    available: true,
                    message: format!("{} tracks", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::OpenSubsonic,
                available: false,
                message: e.to_string(),
            }),
        }
    }
    if let Some(res) = jf_res {
        match res {
            Ok(list) => {
                statuses.push(ProviderStatus {
                    provider: SourceKind::Jellyfin,
                    available: true,
                    message: format!("{} tracks", list.len()),
                });
                remote_tracks.extend(list);
            }
            Err(e) => statuses.push(ProviderStatus {
                provider: SourceKind::Jellyfin,
                available: false,
                message: e.to_string(),
            }),
        }
    }

    crate::search::rank_sources(&trimmed, &mut remote_tracks);
    Ok(UnifiedSearchResults {
        query: trimmed,
        local_tracks,
        remote_tracks,
        remote_artists,
        remote_playlists,
        provider_statuses: statuses,
    })
}

#[tauri::command]
pub fn list_search_history(state: State<'_, AppState>) -> AppResult<Vec<String>> {
    state.db.list_search_history(12)
}

#[tauri::command]
pub fn list_albums(state: State<'_, AppState>) -> AppResult<Vec<AlbumSummary>> {
    state.db.list_albums()
}

#[tauri::command]
pub fn list_artists(state: State<'_, AppState>) -> AppResult<Vec<ArtistSummary>> {
    state.db.list_artists()
}

#[tauri::command]
pub fn list_liked_tracks(state: State<'_, AppState>) -> AppResult<Vec<Track>> {
    state.db.list_liked_tracks()
}

#[tauri::command]
pub fn toggle_like_track(state: State<'_, AppState>, track_id: i64) -> AppResult<bool> {
    state.db.toggle_like(track_id)
}

#[tauri::command]
pub fn list_recently_played(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> AppResult<Vec<Track>> {
    state.db.list_recently_played(limit.unwrap_or(50))
}

#[tauri::command]
pub fn create_playlist(
    state: State<'_, AppState>,
    name: String,
    description: Option<String>,
) -> AppResult<Playlist> {
    state.db.create_playlist(&name, description.as_deref())
}

#[tauri::command]
pub fn list_playlists(state: State<'_, AppState>) -> AppResult<Vec<Playlist>> {
    state.db.list_playlists()
}

#[tauri::command]
pub fn list_playlist_tracks(state: State<'_, AppState>, playlist_id: i64) -> AppResult<Vec<Track>> {
    state.db.list_playlist_tracks(playlist_id)
}

#[tauri::command]
pub fn add_track_to_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    track_id: i64,
) -> AppResult<()> {
    state.db.add_track_to_playlist(playlist_id, track_id)
}

#[tauri::command]
pub fn remove_track_from_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    track_id: i64,
) -> AppResult<()> {
    state.db.remove_track_from_playlist(playlist_id, track_id)
}

#[tauri::command]
pub fn delete_playlist(state: State<'_, AppState>, playlist_id: i64) -> AppResult<()> {
    state.db.delete_playlist(playlist_id)
}

#[tauri::command]
pub fn play_queue(
    state: State<'_, AppState>,
    tracks: Vec<Track>,
    start_index: usize,
) -> AppResult<()> {
    let id = tracks.get(start_index).map(|t| t.id).unwrap_or_default();
    state.playback.play_queue(tracks, start_index, &state.db)?;
    if id > 0 {
        let _ = state.db.set_setting("last_track_id", &id.to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn pause_playback(state: State<'_, AppState>) -> AppResult<()> {
    state.playback.pause()
}

#[tauri::command]
pub fn resume_playback(state: State<'_, AppState>) -> AppResult<()> {
    state.playback.resume(&state.db)
}

#[tauri::command]
pub fn stop_playback(state: State<'_, AppState>) -> AppResult<()> {
    state.playback.stop()
}

#[tauri::command]
pub fn seek_playback(state: State<'_, AppState>, position_ms: u64) -> AppResult<()> {
    state.playback.seek(position_ms)
}

#[tauri::command]
pub fn next_track(state: State<'_, AppState>) -> AppResult<Option<Track>> {
    state.playback.next(&state.db)
}

#[tauri::command]
pub fn previous_track(state: State<'_, AppState>) -> AppResult<Option<Track>> {
    state.playback.previous(&state.db)
}

#[tauri::command]
pub fn set_volume(state: State<'_, AppState>, volume: f32) -> AppResult<()> {
    state.playback.engine.set_volume(volume);
    let _ = state.db.set_setting("volume", &volume.to_string());
    Ok(())
}

#[tauri::command]
pub fn set_muted(state: State<'_, AppState>, muted: bool) -> AppResult<()> {
    state.playback.engine.set_muted(muted);
    Ok(())
}

#[tauri::command]
pub fn toggle_shuffle(state: State<'_, AppState>) -> AppResult<bool> {
    Ok(state.playback.toggle_shuffle())
}

#[tauri::command]
pub fn cycle_repeat(state: State<'_, AppState>) -> AppResult<RepeatMode> {
    Ok(state.playback.cycle_repeat())
}

#[tauri::command]
pub fn get_playback_state(state: State<'_, AppState>) -> AppResult<PlaybackStateSnapshot> {
    Ok(state.playback.snapshot())
}

#[tauri::command]
pub fn list_audio_devices() -> AppResult<Vec<AudioDeviceInfo>> {
    AudioEngine::list_output_devices()
}

#[tauri::command]
pub fn set_audio_device(state: State<'_, AppState>, device_name: Option<String>) -> AppResult<()> {
    state
        .playback
        .engine
        .send(AudioCommand::SetDevice(device_name))
}

#[tauri::command]
pub fn set_dsp_config(state: State<'_, AppState>, config: EqConfig) -> AppResult<()> {
    if let Ok(json) = serde_json::to_string(&config) {
        let _ = state.db.set_setting("dsp_config", &json);
    }
    state.playback.engine.update_dsp(config)
}

#[tauri::command]
pub fn get_eq_preset_bands(preset: String) -> [f32; 10] {
    preset_bands(&preset)
}

#[tauri::command]
pub async fn search_audius_tracks(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> AppResult<Vec<RemoteTrackResult>> {
    state.audius.search(&query, limit.unwrap_or(20)).await
}

#[tauri::command]
pub async fn get_audius_trending(
    state: State<'_, AppState>,
    genre: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> AppResult<Vec<RemoteTrackResult>> {
    state
        .audius
        .trending_tracks(genre.as_deref(), limit.unwrap_or(24), offset.unwrap_or(0))
        .await
}

#[tauri::command]
pub async fn get_audius_artist_tracks(
    state: State<'_, AppState>,
    user_id: String,
) -> AppResult<(Option<RemoteArtistResult>, Vec<RemoteTrackResult>)> {
    state.audius.get_artist_tracks(&user_id, 30).await
}

#[tauri::command]
pub async fn search_audius_playlists(
    state: State<'_, AppState>,
    query: String,
) -> AppResult<Vec<RemotePlaylistResult>> {
    state.audius.search_playlists(&query, 15).await
}

#[tauri::command]
pub async fn resolve_remote_stream_url(
    state: State<'_, AppState>,
    source_kind: SourceKind,
    external_id: String,
) -> AppResult<String> {
    let prefs = load_preferences(&state.db);
    let input = match source_kind {
        SourceKind::Audius => state.audius.resolve_stream(&external_id).await?,
        SourceKind::InternetArchive => state.internet_archive.resolve_stream(&external_id).await?,
        SourceKind::WikimediaCommons => state.wikimedia.resolve_stream(&external_id).await?,
        SourceKind::RadioBrowser => state.radio_browser.resolve_stream(&external_id).await?,
        SourceKind::Jamendo => {
            let cid = prefs
                .jamendo_client_id
                .filter(|s| !s.trim().is_empty())
                .or_else(|| std::env::var("PULSEWAVE_JAMENDO_CLIENT_ID").ok())
                .unwrap_or_default();
            state
                .jamendo
                .resolve_stream_with_client_id(&external_id, &cid)
                .await?
        }
        SourceKind::OpenSubsonic => {
            let src = OpenSubsonicSource::new(
                prefs.opensubsonic_url.unwrap_or_default(),
                prefs.opensubsonic_user.unwrap_or_default(),
                prefs.opensubsonic_token.unwrap_or_default(),
                prefs.opensubsonic_salt.unwrap_or_default(),
            );
            src.resolve_stream(&external_id).await?
        }
        SourceKind::Jellyfin => {
            let src = JellyfinSource::new(
                prefs.jellyfin_url.unwrap_or_default(),
                prefs.jellyfin_api_key.unwrap_or_default(),
            );
            src.resolve_stream(&external_id).await?
        }
        _ => return Ok(external_id),
    };
    match input {
        crate::sources::AudioStreamInput::RemoteUrl(u) => Ok(u),
        crate::sources::AudioStreamInput::LocalFile(p) => Ok(p.to_string_lossy().to_string()),
    }
}

#[tauri::command]
pub fn persist_remote_track(
    state: State<'_, AppState>,
    track: RemoteTrackResult,
) -> AppResult<Track> {
    state.db.upsert_remote_track(&track)
}

#[tauri::command]
pub fn get_recommendations(state: State<'_, AppState>) -> AppResult<Vec<RecommendationMix>> {
    generate_local_mixes(&state.db)
}

#[tauri::command]
pub async fn get_lyrics(
    state: State<'_, AppState>,
    title: String,
    artist: String,
    album: Option<String>,
    duration_secs: Option<u64>,
) -> AppResult<LyricsResult> {
    fetch_lyrics_cached(&state.db, &title, &artist, album.as_deref(), duration_secs).await
}

#[tauri::command]
pub async fn lookup_cover_art(title: String, artist: String) -> AppResult<Option<String>> {
    lookup_cover_art_url(&title, &artist).await
}

#[tauri::command]
pub fn get_preferences(state: State<'_, AppState>) -> AppResult<AppPreferences> {
    if let Some(json) = state.db.get_setting("preferences")? {
        if let Ok(prefs) = serde_json::from_str::<AppPreferences>(&json) {
            return Ok(prefs);
        }
    }
    Ok(AppPreferences::default())
}

#[tauri::command]
pub fn set_preferences(state: State<'_, AppState>, prefs: AppPreferences) -> AppResult<()> {
    let _ = set_windows_autostart(prefs.autostart_windows);
    let json = serde_json::to_string(&prefs).unwrap_or_default();
    state.db.set_setting("preferences", &json)
}

pub fn validate_artwork_path(artwork_dir: &std::path::Path, path: &str) -> AppResult<PathBuf> {
    let p = PathBuf::from(path);
    if p.components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(crate::error::AppError::InvalidInput(
            "Invalid artwork path".into(),
        ));
    }
    let canon_dir = std::fs::canonicalize(artwork_dir)
        .map_err(|_| crate::error::AppError::NotFound("Artwork directory missing".into()))?;
    let canon_file = std::fs::canonicalize(&p)
        .map_err(|_| crate::error::AppError::NotFound("Artwork not found".into()))?;
    if !canon_file.starts_with(&canon_dir) {
        return Err(crate::error::AppError::InvalidInput(
            "Artwork path outside allowed directory".into(),
        ));
    }
    Ok(canon_file)
}

#[tauri::command]
pub fn get_artwork_data_url(state: State<'_, AppState>, path: String) -> AppResult<String> {
    use base64::Engine as _;
    let canon_file = validate_artwork_path(&state.artwork_dir, &path)?;
    let bytes = std::fs::read(&canon_file)?;
    let mime = if canon_file.extension().and_then(|e| e.to_str()) == Some("png") {
        "image/png"
    } else {
        "image/jpeg"
    };
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{b64}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn artwork_path_blocks_traversal() {
        let dir = tempdir().unwrap();
        let art_dir = dir.path().join("artwork");
        std::fs::create_dir_all(&art_dir).unwrap();
        let outside = dir.path().join("secret.txt");
        std::fs::write(&outside, b"secret").unwrap();

        let traversal = art_dir.join("..").join("secret.txt");
        assert!(validate_artwork_path(&art_dir, &traversal.to_string_lossy()).is_err());

        let valid = art_dir.join("cover.jpg");
        std::fs::write(&valid, b"jpg").unwrap();
        assert!(validate_artwork_path(&art_dir, &valid.to_string_lossy()).is_ok());
    }
}

#[tauri::command]
pub async fn get_regional_radio(
    state: State<'_, AppState>,
    language: String,
) -> AppResult<Vec<RemoteTrackResult>> {
    state.radio_browser.search_by_language(&language, 16).await
}

#[tauri::command]
pub fn get_listening_stats(state: State<'_, AppState>) -> AppResult<ListeningStats> {
    state.db.get_listening_stats()
}

#[tauri::command]
pub fn list_recently_added(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> AppResult<Vec<Track>> {
    state.db.list_recently_added(limit.unwrap_or(30))
}

#[tauri::command]
pub fn prune_missing_files(state: State<'_, AppState>) -> AppResult<usize> {
    state.db.prune_missing_local_files()
}

#[tauri::command]
pub fn export_playlist_m3u8(state: State<'_, AppState>, playlist_id: i64) -> AppResult<String> {
    state.db.export_playlist_m3u8(playlist_id)
}

fn load_preferences(db: &Database) -> AppPreferences {
    db.get_setting("preferences")
        .ok()
        .flatten()
        .or_else(|| db.get_setting("app_preferences").ok().flatten())
        .and_then(|s| serde_json::from_str::<AppPreferences>(&s).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub fn get_provider_capabilities(state: State<'_, AppState>) -> AppResult<Vec<ProviderCapability>> {
    let prefs = load_preferences(&state.db);
    let jamendo_ok = prefs
        .jamendo_client_id
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
        || std::env::var("PULSEWAVE_JAMENDO_CLIENT_ID").is_ok();
    let sc_ok = prefs
        .soundcloud_client_id
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
        || std::env::var("PULSEWAVE_SOUNDCLOUD_CLIENT_ID").is_ok();
    let os_ok = prefs
        .opensubsonic_url
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let jf_ok = prefs
        .jellyfin_url
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
        && prefs
            .jellyfin_api_key
            .as_deref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
    Ok(list_provider_capabilities(
        jamendo_ok,
        sc_ok,
        prefs.listenbrainz_enabled,
        os_ok,
        jf_ok,
    ))
}

#[tauri::command]
pub async fn get_hybrid_recommendations(
    state: State<'_, AppState>,
) -> AppResult<HybridRecommendationsResult> {
    let prefs = load_preferences(&state.db);
    let sources = RecommendationSources {
        audius: Some(state.audius.as_ref()),
        internet_archive: Some(state.internet_archive.as_ref()),
        wikimedia: Some(state.wikimedia.as_ref()),
        jamendo: Some(state.jamendo.as_ref()),
    };
    generate_hybrid_recommendations(&state.db, &prefs, &sources).await
}

#[tauri::command]
pub async fn submit_listenbrainz_scrobble(
    state: State<'_, AppState>,
    artist: String,
    track: String,
    album: Option<String>,
) -> AppResult<bool> {
    let prefs = load_preferences(&state.db);
    submit_listenbrainz_listen(&prefs, &artist, &track, album.as_deref()).await
}

#[tauri::command]
pub fn app_window_minimize(app: tauri::AppHandle) -> AppResult<()> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.minimize();
    }
    Ok(())
}

#[tauri::command]
pub fn app_window_toggle_maximize(app: tauri::AppHandle) -> AppResult<bool> {
    if let Some(win) = app.get_webview_window("main") {
        let is_max = win.is_maximized().unwrap_or(false);
        if is_max {
            let _ = win.unmaximize();
            return Ok(false);
        } else {
            let _ = win.maximize();
            return Ok(true);
        }
    }
    Ok(false)
}

#[tauri::command]
pub fn app_window_close(app: tauri::AppHandle) -> AppResult<()> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.close();
    }
    Ok(())
}

#[tauri::command]
pub fn app_window_set_always_on_top(app: tauri::AppHandle, always_on_top: bool) -> AppResult<()> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_always_on_top(always_on_top);
    }
    Ok(())
}
