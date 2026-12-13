use crate::audio::{AudioCommand, AudioEngine};
use crate::db::Database;
use crate::error::AppResult;
use crate::indexer::scan_folder;
use crate::models::{
    AlbumSummary, ArtistSummary, AudioDeviceInfo, PlaybackStateSnapshot, Playlist,
    RemoteTrackResult, RepeatMode, ScanSummary, Track,
};
use crate::playback::PlaybackController;
use crate::sources::{AudiusSource, MusicSource};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub db: Arc<Database>,
    pub playback: Arc<PlaybackController>,
    pub artwork_dir: PathBuf,
    pub audius: Arc<AudiusSource>,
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
pub async fn search_audius_tracks(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> AppResult<Vec<RemoteTrackResult>> {
    state.audius.search(&query, limit.unwrap_or(20)).await
}
