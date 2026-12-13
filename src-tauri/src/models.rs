use crate::audio::dsp::EqConfig;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Local,
    Audius,
    OpenSubsonic,
    Jellyfin,
    InternetArchive,
    RadioBrowser,
}

impl SourceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SourceKind::Local => "local",
            SourceKind::Audius => "audius",
            SourceKind::OpenSubsonic => "opensubsonic",
            SourceKind::Jellyfin => "jellyfin",
            SourceKind::InternetArchive => "internet_archive",
            SourceKind::RadioBrowser => "radio_browser",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: i64,
    pub source_kind: String,
    pub external_id: Option<String>,
    pub file_path: String,
    pub file_hash: Option<String>,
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
    pub liked: bool,
    pub play_count: i64,
    pub added_at: i64,
    pub modified_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumSummary {
    pub album: String,
    pub artist: String,
    pub year: Option<i32>,
    pub track_count: i64,
    pub duration_ms: i64,
    pub artwork_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistSummary {
    pub artist: String,
    pub album_count: i64,
    pub track_count: i64,
    pub artwork_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub track_count: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatMode {
    Off,
    All,
    One,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackStatus {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackStateSnapshot {
    pub status: PlaybackStatus,
    pub current_track: Option<Track>,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: f32,
    pub muted: bool,
    pub buffering: bool,
    pub buffered_bytes: u64,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub queue: Vec<Track>,
    pub queue_index: Option<usize>,
    pub active_device: Option<String>,
    pub last_error: Option<String>,
    pub spectrum: [u8; 16],
    pub dsp: EqConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub folder: String,
    pub scanned_files: usize,
    pub added: usize,
    pub updated: usize,
    pub skipped_duplicates: usize,
    pub errors: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteTrackResult {
    pub source_kind: SourceKind,
    pub external_id: String,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_ms: u64,
    pub artwork_url: Option<String>,
    pub stream_url: String,
    pub genre: Option<String>,
    pub is_streamable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteArtistResult {
    pub source_kind: SourceKind,
    pub external_id: String,
    pub name: String,
    pub handle: Option<String>,
    pub follower_count: u64,
    pub track_count: u64,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemotePlaylistResult {
    pub source_kind: SourceKind,
    pub external_id: String,
    pub name: String,
    pub creator: String,
    pub track_count: usize,
    pub artwork_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderStatus {
    pub provider: SourceKind,
    pub available: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnifiedSearchResults {
    pub query: String,
    pub local_tracks: Vec<Track>,
    pub remote_tracks: Vec<RemoteTrackResult>,
    pub remote_artists: Vec<RemoteArtistResult>,
    pub remote_playlists: Vec<RemotePlaylistResult>,
    pub provider_statuses: Vec<ProviderStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendationMix {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub reason: String,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub time_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsResult {
    pub track_title: String,
    pub artist_name: String,
    pub synced_lines: Vec<LyricLine>,
    pub plain_text: Option<String>,
    pub provider: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPreferences {
    pub theme: String,
    pub close_to_tray: bool,
    pub destroy_webview_on_tray: bool,
    pub autostart_windows: bool,
    pub lyric_offset_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListeningStats {
    pub total_plays: i64,
    pub total_listening_ms: i64,
    pub liked_count: i64,
    pub library_tracks: i64,
    pub top_artists: Vec<(String, i64)>,
    pub top_genres: Vec<(String, i64)>,
    pub top_tracks: Vec<Track>,
}
impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            close_to_tray: true,
            destroy_webview_on_tray: false,
            autostart_windows: false,
            lyric_offset_ms: 0,
        }
    }
}
