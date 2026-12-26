use crate::audio::dsp::EqConfig;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Local,
    Audius,
    Jamendo,
    SoundCloud,
    OpenSubsonic,
    Jellyfin,
    InternetArchive,
    WikimediaCommons,
    RadioBrowser,
}

impl SourceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SourceKind::Local => "local",
            SourceKind::Audius => "audius",
            SourceKind::Jamendo => "jamendo",
            SourceKind::SoundCloud => "soundcloud",
            SourceKind::OpenSubsonic => "opensubsonic",
            SourceKind::Jellyfin => "jellyfin",
            SourceKind::InternetArchive => "internet_archive",
            SourceKind::WikimediaCommons => "wikimedia_commons",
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
    #[serde(default)]
    pub availability: Option<String>,
    #[serde(default)]
    pub is_exact_recording: bool,
    #[serde(default)]
    pub playback_kind: Option<String>,
    #[serde(default)]
    pub rights_basis: Option<String>,
    #[serde(default)]
    pub provenance_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::RemoteTrackResult;

    #[test]
    fn remote_track_ipc_accepts_results_without_new_evidence_fields() {
        let json = r#"{
            "sourceKind":"jamendo","externalId":"track-1","title":"Signal",
            "artist":"Artist","album":null,"durationMs":1000,"artworkUrl":null,
            "streamUrl":"https://example.test/audio","genre":null,"isStreamable":true,
            "availability":"full_track","isExactRecording":false
        }"#;
        let result: RemoteTrackResult = serde_json::from_str(json).unwrap();
        assert_eq!(result.playback_kind, None);
        assert_eq!(result.rights_basis, None);
        assert_eq!(result.provenance_url, None);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCapability {
    pub provider: String,
    pub display_name: String,
    pub full_track_playback: bool,
    pub preview_only: bool,
    pub live_radio: bool,
    pub auth_required: bool,
    pub subscription_required: bool,
    pub audio_quality: String,
    pub native_dsp_compatible: bool,
    pub restrictions: String,
    pub enabled: bool,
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
pub struct HybridRecommendationItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub mbid: Option<String>,
    pub availability: String,
    pub source_label: String,
    pub reason: String,
    pub local_track: Option<Track>,
    pub remote_track: Option<RemoteTrackResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HybridMix {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub reason: String,
    pub source: String,
    pub items: Vec<HybridRecommendationItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendedArtist {
    pub name: String,
    pub mbid: Option<String>,
    pub reason: String,
    pub local_track_count: usize,
    pub artwork_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HybridRecommendationsResult {
    pub mixes: Vec<HybridMix>,
    pub recommended_artists: Vec<RecommendedArtist>,
    pub cloud_enabled: bool,
    pub cloud_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPreferences {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default)]
    pub destroy_webview_on_tray: bool,
    #[serde(default)]
    pub autostart_windows: bool,
    #[serde(default)]
    pub lyric_offset_ms: i64,
    #[serde(default = "default_glass_intensity")]
    pub glass_intensity: f32,
    #[serde(default = "default_glass_profile")]
    pub glass_profile: String,
    #[serde(default = "default_true")]
    pub dynamic_colors: bool,
    #[serde(default = "default_transparency")]
    pub transparency: f32,
    #[serde(default = "default_animation_intensity")]
    pub animation_intensity: String,
    #[serde(default)]
    pub battery_saver: bool,
    #[serde(default)]
    pub low_performance_mode: bool,
    #[serde(default)]
    pub listenbrainz_enabled: bool,
    #[serde(default)]
    pub listenbrainz_token: Option<String>,
    #[serde(default)]
    pub listenbrainz_username: Option<String>,
    #[serde(default)]
    pub jamendo_client_id: Option<String>,
    #[serde(default)]
    pub soundcloud_client_id: Option<String>,
    #[serde(default)]
    pub opensubsonic_url: Option<String>,
    #[serde(default)]
    pub opensubsonic_user: Option<String>,
    #[serde(default)]
    pub opensubsonic_token: Option<String>,
    #[serde(default)]
    pub opensubsonic_salt: Option<String>,
    #[serde(default)]
    pub jellyfin_url: Option<String>,
    #[serde(default)]
    pub jellyfin_api_key: Option<String>,
}

fn default_theme() -> String {
    "soft-light-glass".to_string()
}
fn default_true() -> bool {
    true
}
fn default_glass_intensity() -> f32 {
    0.75
}
fn default_glass_profile() -> String {
    "balanced".to_string()
}
fn default_transparency() -> f32 {
    0.82
}
fn default_animation_intensity() -> String {
    "normal".to_string()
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
            theme: default_theme(),
            close_to_tray: true,
            destroy_webview_on_tray: false,
            autostart_windows: false,
            lyric_offset_ms: 0,
            glass_intensity: default_glass_intensity(),
            glass_profile: default_glass_profile(),
            dynamic_colors: true,
            transparency: default_transparency(),
            animation_intensity: default_animation_intensity(),
            battery_saver: false,
            low_performance_mode: false,
            listenbrainz_enabled: false,
            listenbrainz_token: None,
            listenbrainz_username: None,
            jamendo_client_id: None,
            soundcloud_client_id: None,
            opensubsonic_url: None,
            opensubsonic_user: None,
            opensubsonic_token: None,
            opensubsonic_salt: None,
            jellyfin_url: None,
            jellyfin_api_key: None,
        }
    }
}
