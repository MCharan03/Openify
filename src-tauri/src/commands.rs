use crate::audio::dsp::{preset_bands, EqConfig};
use crate::audio::{AudioCommand, AudioEngine};
use crate::db::Database;
use crate::error::AppResult;
use crate::indexer::scan_folder;
use crate::lyrics_meta::{fetch_lyrics_cached, lookup_cover_art_url};
use crate::models::{
    AlbumSummary, AppPreferences, ArtistSummary, AudioDeviceInfo, LyricsResult,
    PlaybackStateSnapshot, Playlist, ProviderStatus, RecommendationMix, RemoteArtistResult,
    RemotePlaylistResult, RemoteTrackResult, RepeatMode, ScanSummary, SourceKind, Track,
    UnifiedSearchResults,
};
use crate::os_integration::set_windows_autostart;
use crate::playback::PlaybackController;
use crate::recommendations::generate_local_mixes;
use crate::sources::{AudiusSource, InternetArchiveSource, MusicSource};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub db: Arc<Database>,
    pub playback: Arc<PlaybackController>,
    pub artwork_dir: PathBuf,
    pub audius: Arc<AudiusSource>,
    pub internet_archive: Arc<InternetArchiveSource>,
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
    state.db.search_tracks(&query, limit.unwrap_or(100))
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

    let local_tracks = state.db.search_tracks(&trimmed, 60).unwrap_or_default();

    let mut statuses = vec![ProviderStatus {
        provider: SourceKind::Local,
        available: true,
        message: format!("{} matches", local_tracks.len()),
    }];

    let (audius_tracks, audius_artists, audius_playlists, ia_tracks) = tokio::join!(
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
    if let Some(t) = tracks.get(start_index) {
        if t.id > 0 {
            let _ = state.db.set_setting("last_track_id", &t.id.to_string());
        }
    }
    state.playback.play_queue(tracks, start_index, &state.db)
}

#[tauri::command]
pub fn pause_playback(state: State<'_, AppState>) -> AppResult<()> {
    state.playback.pause()
}

#[tauri::command]
pub fn resume_playback(state: State<'_, AppState>) -> AppResult<()> {
    state.playback.resume()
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
    let input = match source_kind {
        SourceKind::Audius => state.audius.resolve_stream(&external_id).await?,
        SourceKind::InternetArchive => state.internet_archive.resolve_stream(&external_id).await?,
        _ => return Ok(external_id),
    };
    match input {
        crate::sources::AudioStreamInput::RemoteUrl(u) => Ok(u),
        crate::sources::AudioStreamInput::LocalFile(p) => Ok(p.to_string_lossy().to_string()),
    }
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

#[tauri::command]
pub fn get_artwork_data_url(state: State<'_, AppState>, path: String) -> AppResult<String> {
    use base64::Engine as _;
    let p = PathBuf::from(&path);
    if !p.starts_with(&state.artwork_dir) || !p.exists() {
        return Err(crate::error::AppError::NotFound("Artwork not found".into()));
    }
    let bytes = std::fs::read(&p)?;
    let mime = if p.extension().and_then(|e| e.to_str()) == Some("png") {
        "image/png"
    } else {
        "image/jpeg"
    };
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{b64}"))
}
