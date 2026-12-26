use crate::error::{AppError, AppResult};
use crate::models::{
    ProviderCapability, ProviderStatus, RemoteArtistResult, RemotePlaylistResult,
    RemoteTrackResult, SourceKind,
};
use async_trait::async_trait;
use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum AudioStreamInput {
    LocalFile(PathBuf),
    RemoteUrl(String),
}

#[async_trait]
pub trait MusicSource: Send + Sync {
    fn id(&self) -> &str;
    fn kind(&self) -> SourceKind;
    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>>;
    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput>;
    async fn health_check(&self) -> ProviderStatus {
        ProviderStatus {
            provider: self.kind(),
            available: true,
            message: "Ready".into(),
        }
    }
}

pub struct LocalSource;

#[async_trait]
impl MusicSource for LocalSource {
    fn id(&self) -> &str {
        "local-fs"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::Local
    }

    async fn search(&self, _query: &str, _limit: usize) -> AppResult<Vec<RemoteTrackResult>> {
        Ok(Vec::new())
    }

    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput> {
        let path = PathBuf::from(external_id);
        if !path.exists() {
            return Err(AppError::NotFound(format!(
                "Local audio file not found: {}",
                path.display()
            )));
        }
        Ok(AudioStreamInput::LocalFile(path))
    }
}

/// Production Audius REST v1 client (official public endpoints, no DRM/gated bypass).
pub struct AudiusSource {
    client: reqwest::Client,
    base_url: String,
    app_name: String,
}

#[derive(Debug, Deserialize)]
struct AudiusListResponse<T> {
    data: Vec<T>,
}

#[derive(Debug, Deserialize)]
struct AudiusSingleResponse<T> {
    data: T,
}

#[derive(Debug, Deserialize)]
struct AudiusTrackDto {
    id: String,
    title: String,
    duration: Option<u64>,
    genre: Option<String>,
    is_streamable: Option<bool>,
    access: Option<AudiusAccessDto>,
    user: Option<AudiusUserDto>,
    artwork: Option<AudiusArtworkDto>,
}

#[derive(Debug, Deserialize)]
struct AudiusAccessDto {
    stream: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct AudiusUserDto {
    id: Option<String>,
    name: String,
    handle: Option<String>,
    follower_count: Option<u64>,
    track_count: Option<u64>,
    bio: Option<String>,
    profile_picture: Option<AudiusArtworkDto>,
}

#[derive(Debug, Deserialize)]
struct AudiusPlaylistDto {
    id: String,
    playlist_name: String,
    track_count: Option<usize>,
    user: Option<AudiusUserDto>,
    artwork: Option<AudiusArtworkDto>,
}

#[derive(Debug, Deserialize)]
struct AudiusArtworkDto {
    #[serde(rename = "150x150")]
    small: Option<String>,
    #[serde(rename = "480x480")]
    medium: Option<String>,
}

impl AudiusSource {
    pub fn new(app_name: impl Into<String>) -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent("PulseWave/0.2.0 (https://example.com)")
            .build()
            .map_err(|e| AppError::Source(format!("Failed to build HTTP client: {e}")))?;
        Ok(Self {
            client,
            base_url: "https://api.audius.co/v1".to_string(),
            app_name: app_name.into(),
        })
    }

    fn map_track(&self, t: AudiusTrackDto) -> Option<RemoteTrackResult> {
        // Respect Audius access/streamability flags; never bypass gated/restricted tracks
        let streamable = t.is_streamable.unwrap_or(true)
            && t.access.as_ref().and_then(|a| a.stream).unwrap_or(true);
        if !streamable {
            return None;
        }
        let artwork_url = t.artwork.and_then(|a| a.medium.or(a.small));
        let stream_url = format!(
            "{}/tracks/{}/stream?app_name={}",
            self.base_url, t.id, self.app_name
        );
        Some(RemoteTrackResult {
            source_kind: SourceKind::Audius,
            external_id: t.id,
            title: t.title,
            artist: t
                .user
                .map(|u| u.name)
                .unwrap_or_else(|| "Unknown Artist".into()),
            album: None,
            duration_ms: t.duration.unwrap_or(0) * 1000,
            artwork_url,
            stream_url,
            genre: t.genre,
            is_streamable: true,
            availability: Some("full_track".into()),
            is_exact_recording: false,
            playback_kind: Some("on_demand".into()),
            rights_basis: None,
            provenance_url: None,
        })
    }

    fn handle_status(resp: reqwest::Response) -> AppResult<reqwest::Response> {
        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let retry = resp
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("60");
            return Err(AppError::Source(format!(
                "Audius rate limit reached (HTTP 429). Retry after {retry}s."
            )));
        }
        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "Audius API returned HTTP {}",
                resp.status()
            )));
        }
        Ok(resp)
    }

    pub async fn trending_tracks(
        &self,
        genre: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<RemoteTrackResult>> {
        let mut req = self
            .client
            .get(format!("{}/tracks/trending", self.base_url))
            .query(&[
                ("app_name", self.app_name.as_str()),
                ("limit", &limit.min(50).to_string()),
                ("offset", &offset.to_string()),
            ]);
        if let Some(g) = genre.filter(|s| !s.trim().is_empty()) {
            req = req.query(&[("genre", g)]);
        }
        let resp = Self::handle_status(
            req.send()
                .await
                .map_err(|e| AppError::Source(format!("Audius trending failed: {e}")))?,
        )?;
        let payload: AudiusListResponse<AudiusTrackDto> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Audius trending JSON: {e}")))?;
        Ok(payload
            .data
            .into_iter()
            .filter_map(|t| self.map_track(t))
            .collect())
    }

    pub async fn search_artists(
        &self,
        query: &str,
        limit: usize,
    ) -> AppResult<Vec<RemoteArtistResult>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let resp = Self::handle_status(
            self.client
                .get(format!("{}/users/search", self.base_url))
                .query(&[
                    ("query", trimmed),
                    ("app_name", &self.app_name),
                    ("limit", &limit.min(30).to_string()),
                ])
                .send()
                .await
                .map_err(|e| AppError::Source(format!("Audius artist search failed: {e}")))?,
        )?;
        let payload: AudiusListResponse<AudiusUserDto> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Audius artist JSON: {e}")))?;

        Ok(payload
            .data
            .into_iter()
            .filter_map(|u| {
                let id = u.id?;
                Some(RemoteArtistResult {
                    source_kind: SourceKind::Audius,
                    external_id: id,
                    name: u.name,
                    handle: u.handle,
                    follower_count: u.follower_count.unwrap_or(0),
                    track_count: u.track_count.unwrap_or(0),
                    bio: u.bio,
                    avatar_url: u.profile_picture.and_then(|p| p.medium.or(p.small)),
                })
            })
            .collect())
    }

    pub async fn get_artist_tracks(
        &self,
        user_id: &str,
        limit: usize,
    ) -> AppResult<(Option<RemoteArtistResult>, Vec<RemoteTrackResult>)> {
        let user_fut = self
            .client
            .get(format!("{}/users/{}", self.base_url, user_id))
            .query(&[("app_name", &self.app_name)])
            .send();
        let tracks_fut = self
            .client
            .get(format!("{}/users/{}/tracks", self.base_url, user_id))
            .query(&[
                ("app_name", &self.app_name),
                ("limit", &limit.min(50).to_string()),
            ])
            .send();

        let (user_res, tracks_res) = tokio::join!(user_fut, tracks_fut);

        let artist = if let Ok(r) = user_res {
            if r.status().is_success() {
                r.json::<AudiusSingleResponse<AudiusUserDto>>()
                    .await
                    .ok()
                    .and_then(|p| {
                        let u = p.data;
                        Some(RemoteArtistResult {
                            source_kind: SourceKind::Audius,
                            external_id: u.id.unwrap_or_else(|| user_id.to_string()),
                            name: u.name,
                            handle: u.handle,
                            follower_count: u.follower_count.unwrap_or(0),
                            track_count: u.track_count.unwrap_or(0),
                            bio: u.bio,
                            avatar_url: u.profile_picture.and_then(|a| a.medium.or(a.small)),
                        })
                    })
            } else {
                None
            }
        } else {
            None
        };

        let resp = Self::handle_status(
            tracks_res
                .map_err(|e| AppError::Source(format!("Audius artist tracks failed: {e}")))?,
        )?;
        let payload: AudiusListResponse<AudiusTrackDto> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Audius artist tracks JSON: {e}")))?;

        let tracks = payload
            .data
            .into_iter()
            .filter_map(|t| self.map_track(t))
            .collect();
        Ok((artist, tracks))
    }

    pub async fn search_playlists(
        &self,
        query: &str,
        limit: usize,
    ) -> AppResult<Vec<RemotePlaylistResult>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let resp = Self::handle_status(
            self.client
                .get(format!("{}/playlists/search", self.base_url))
                .query(&[
                    ("query", trimmed),
                    ("app_name", &self.app_name),
                    ("limit", &limit.min(30).to_string()),
                ])
                .send()
                .await
                .map_err(|e| AppError::Source(format!("Audius playlist search failed: {e}")))?,
        )?;
        let payload: AudiusListResponse<AudiusPlaylistDto> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Audius playlist JSON: {e}")))?;

        Ok(payload
            .data
            .into_iter()
            .map(|p| RemotePlaylistResult {
                source_kind: SourceKind::Audius,
                external_id: p.id,
                name: p.playlist_name,
                creator: p.user.map(|u| u.name).unwrap_or_else(|| "Unknown".into()),
                track_count: p.track_count.unwrap_or(0),
                artwork_url: p.artwork.and_then(|a| a.medium.or(a.small)),
            })
            .collect())
    }
}

#[async_trait]
impl MusicSource for AudiusSource {
    fn id(&self) -> &str {
        "audius-public"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::Audius
    }

    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let resp = Self::handle_status(
            self.client
                .get(format!("{}/tracks/search", self.base_url))
                .query(&[
                    ("query", trimmed),
                    ("app_name", &self.app_name),
                    ("limit", &limit.min(50).to_string()),
                ])
                .send()
                .await
                .map_err(|e| AppError::Source(format!("Audius search request failed: {e}")))?,
        )?;

        let payload: AudiusListResponse<AudiusTrackDto> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Audius JSON response: {e}")))?;

        Ok(payload
            .data
            .into_iter()
            .filter_map(|t| self.map_track(t))
            .collect())
    }

    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput> {
        if external_id.trim().is_empty() {
            return Err(AppError::InvalidInput("Empty Audius track ID".into()));
        }
        Ok(AudioStreamInput::RemoteUrl(format!(
            "{}/tracks/{}/stream?app_name={}",
            self.base_url, external_id, self.app_name
        )))
    }

    async fn health_check(&self) -> ProviderStatus {
        match self.trending_tracks(None, 1, 0).await {
            Ok(_) => ProviderStatus {
                provider: SourceKind::Audius,
                available: true,
                message: "Connected".into(),
            },
            Err(e) => ProviderStatus {
                provider: SourceKind::Audius,
                available: false,
                message: e.to_string(),
            },
        }
    }
}

/// Rights-cleared Internet Archive audio adapter (archive.org/advancedsearch.php + /metadata/{id}).
pub struct InternetArchiveSource {
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct IaSearchResponse {
    response: IaSearchDocs,
}

#[derive(Debug, Deserialize)]
struct IaSearchDocs {
    docs: Vec<IaDoc>,
}

#[derive(Debug, Deserialize)]
struct IaDoc {
    identifier: String,
    title: Option<String>,
    creator: Option<serde_json::Value>,
    licenseurl: Option<String>,
}

#[derive(Debug, Deserialize)]
struct IaMetadataResponse {
    files: Option<Vec<IaFile>>,
    metadata: Option<IaItemMetadata>,
}

#[derive(Debug, Deserialize)]
struct IaItemMetadata {
    licenseurl: Option<String>,
}

#[derive(Debug, Deserialize)]
struct IaFile {
    name: String,
    length: Option<String>,
}

fn has_supported_open_license(value: &str) -> bool {
    let license = value.trim().to_ascii_lowercase();
    license.contains("creativecommons.org/publicdomain/zero")
        || license.contains("creativecommons.org/licenses/by/")
        || license.contains("creativecommons.org/licenses/by-sa/")
        || license.contains("creativecommons.org/publicdomain/mark/")
        || license.contains("creativecommons.org/licenses/publicdomain/")
}

fn supported_wikimedia_license(value: Option<&str>) -> Option<String> {
    let license = value?.trim();
    let normalized = license.to_ascii_lowercase();
    let normalized_tokens = normalized.replace('-', " ");
    let tokens: Vec<_> = normalized_tokens.split_whitespace().collect();
    let cc_license = tokens.first() == Some(&"cc")
        && tokens.get(1) == Some(&"by")
        && (tokens
            .get(2)
            .is_some_and(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))
            || (tokens.get(2) == Some(&"sa")
                && tokens
                    .get(3)
                    .is_some_and(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))));
    let allowed = normalized.starts_with("cc0") || normalized == "public domain" || cc_license;
    allowed.then(|| license.to_string())
}

fn supported_jamendo_license(value: Option<&str>) -> Option<&str> {
    let license = value?;
    let url = reqwest::Url::parse(license).ok()?;
    if !matches!(url.scheme(), "https" | "http") || url.host_str() != Some("creativecommons.org")
        || !url.username().is_empty() || url.password().is_some() || url.port().is_some()
        || url.query().is_some() || url.fragment().is_some() { return None; }
    let parts = url.path().trim_matches('/').split('/').collect::<Vec<_>>();
    match parts.as_slice() {
        ["licenses", "by" | "by-sa" | "by-nd" | "by-nc" | "by-nc-nd" | "by-nc-sa",
            "1.0" | "2.0" | "2.5" | "3.0" | "4.0"] | ["publicdomain", "zero", "1.0"] => Some(license),
        _ => None,
    }
}

// Jamendo tracks.audio is the playback field. Download permission applies to audiodownload only.
fn jamendo_stream(track: &JamendoTrackDto) -> Option<(&str, &str)> {
    let stream = track.audio.as_deref()?;
    let url = reqwest::Url::parse(stream).ok()?;
    if url.scheme() != "https" || !url.host_str()?.ends_with(".jamendo.com")
        || !url.username().is_empty() || url.password().is_some() || url.port().is_some()
        || url.path().contains("download") || !matches!(track.duration, Some(1..)) {
        return None;
    }
    Some((stream, supported_jamendo_license(track.license_ccurl.as_deref())?))
}

impl InternetArchiveSource {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent("PulseWave/0.2.0 (https://example.com)")
            .build()
            .map_err(|e| AppError::Source(format!("Failed to build IA HTTP client: {e}")))?;
        Ok(Self { client })
    }
}

#[async_trait]
impl MusicSource for InternetArchiveSource {
    fn id(&self) -> &str {
        "internet-archive"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::InternetArchive
    }

    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let q = format!(
            "({trimmed}) AND mediatype:audio AND (collection:etree OR collection:opensource_audio)"
        );
        let resp = self
            .client
            .get("https://archive.org/advancedsearch.php")
            .query(&[
                ("q", q.as_str()),
                ("output", "json"),
                ("rows", &limit.min(15).to_string()),
                ("fl[]", "identifier"),
                ("fl[]", "title"),
                ("fl[]", "creator"),
                ("fl[]", "licenseurl"),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("Internet Archive search failed: {e}")))?;

        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "Internet Archive HTTP {}",
                resp.status()
            )));
        }

        let payload: IaSearchResponse = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid IA JSON: {e}")))?;

        Ok(payload
            .response
            .docs
            .into_iter()
            .filter(|d| {
                d.licenseurl
                    .as_deref()
                    .is_some_and(has_supported_open_license)
            })
            .map(|d| {
                let artist = match d.creator {
                    Some(serde_json::Value::String(s)) => s,
                    Some(serde_json::Value::Array(arr)) => arr
                        .first()
                        .and_then(|v| v.as_str())
                        .unwrap_or("Internet Archive")
                        .to_string(),
                    _ => "Internet Archive".to_string(),
                };
                let license_genre = d.licenseurl.as_ref().map(|u| format!("Rights: {u}"));
                RemoteTrackResult {
                    source_kind: SourceKind::InternetArchive,
                    external_id: d.identifier.clone(),
                    title: d.title.unwrap_or_else(|| d.identifier.clone()),
                    artist,
                    album: Some("Internet Archive Audio".into()),
                    duration_ms: 0,
                    artwork_url: Some(format!("https://archive.org/services/img/{}", d.identifier)),
                    stream_url: format!("ia://{}", d.identifier),
                    genre: license_genre,
                    is_streamable: true,
                    availability: Some("rights_verified_full_track".into()),
                    is_exact_recording: false,
                    playback_kind: Some("on_demand".into()),
                    rights_basis: d.licenseurl.clone(),
                    provenance_url: Some(format!("https://archive.org/details/{}", d.identifier)),
                }
            })
            .collect())
    }

    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput> {
        let resp = self
            .client
            .get(format!("https://archive.org/metadata/{external_id}"))
            .send()
            .await
            .map_err(|e| AppError::Source(format!("IA metadata fetch failed: {e}")))?;
        let meta: IaMetadataResponse = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid IA metadata JSON: {e}")))?;

        let license = meta
            .metadata
            .as_ref()
            .and_then(|m| m.licenseurl.as_deref())
            .filter(|value| has_supported_open_license(value))
            .ok_or_else(|| {
                AppError::Source("Internet Archive item has no supported open audio license".into())
            })?;

        let file = meta
            .files
            .unwrap_or_default()
            .into_iter()
            .filter(|f| {
                f.length
                    .as_deref()
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(0)
                    > 0
            })
            .find(|f| {
                let n = f.name.to_ascii_lowercase();
                !n.contains("/")
                    && !n.contains('\\')
                    && (n.ends_with(".mp3") || n.ends_with(".flac") || n.ends_with(".ogg"))
            })
            .ok_or_else(|| AppError::NotFound("No playable audio file in IA item".into()))?;

        let encoded_name = file
            .name
            .replace('%', "%25")
            .replace(' ', "%20")
            .replace('#', "%23")
            .replace('?', "%3F");
        let _rights_basis = license;
        Ok(AudioStreamInput::RemoteUrl(format!(
            "https://archive.org/download/{external_id}/{}",
            encoded_name
        )))
    }
}

/// Modular OpenSubsonic / Navidrome adapter (ready for user-configured server URL & credentials).
pub struct OpenSubsonicSource {
    pub base_url: String,
    pub username: String,
    pub token: String,
    pub salt: String,
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct SubsonicEnvelope {
    #[serde(rename = "subsonic-response")]
    subsonic_response: SubsonicBody,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubsonicBody {
    status: String,
    search_result3: Option<SubsonicSearch3>,
}

#[derive(Debug, Deserialize)]
struct SubsonicSearch3 {
    song: Option<Vec<SubsonicSong>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubsonicSong {
    id: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration: Option<u64>,
    cover_art: Option<String>,
    genre: Option<String>,
}

impl OpenSubsonicSource {
    pub fn new(base_url: String, username: String, token: String, salt: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent("PulseWave/2.0.0")
            .build()
            .unwrap_or_default();
        Self {
            base_url,
            username,
            token,
            salt,
            client,
        }
    }
}

#[async_trait]
impl MusicSource for OpenSubsonicSource {
    fn id(&self) -> &str {
        "opensubsonic"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::OpenSubsonic
    }

    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>> {
        if self.base_url.trim().is_empty() {
            return Err(AppError::Source(
                "OpenSubsonic server URL not configured".into(),
            ));
        }
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let base = self.base_url.trim_end_matches('/');
        let resp = self
            .client
            .get(format!("{base}/rest/search3.view"))
            .query(&[
                ("query", trimmed),
                ("songCount", &limit.min(30).to_string()),
                ("u", self.username.as_str()),
                ("t", self.token.as_str()),
                ("s", self.salt.as_str()),
                ("v", "1.16.1"),
                ("c", "PulseWave"),
                ("f", "json"),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("OpenSubsonic search failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "OpenSubsonic HTTP {}",
                resp.status()
            )));
        }
        let env: SubsonicEnvelope = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid OpenSubsonic JSON: {e}")))?;
        if env.subsonic_response.status != "ok" {
            return Err(AppError::Source(
                "OpenSubsonic returned non-ok status".into(),
            ));
        }
        let songs = env
            .subsonic_response
            .search_result3
            .and_then(|s| s.song)
            .unwrap_or_default();
        Ok(songs
            .into_iter()
            .map(|s| {
                let artwork_url = s.cover_art.map(|c| {
                    format!(
                        "{base}/rest/getCoverArt.view?id={c}&u={}&t={}&s={}&v=1.16.1&c=PulseWave",
                        self.username, self.token, self.salt
                    )
                });
                let stream_url = format!(
                    "{base}/rest/stream.view?id={}&u={}&t={}&s={}&v=1.16.1&c=PulseWave",
                    s.id, self.username, self.token, self.salt
                );
                RemoteTrackResult {
                    source_kind: SourceKind::OpenSubsonic,
                    external_id: s.id,
                    title: s.title,
                    artist: s.artist.unwrap_or_else(|| "Unknown Artist".into()),
                    album: s.album,
                    duration_ms: s.duration.unwrap_or(0) * 1000,
                    artwork_url,
                    stream_url,
                    genre: s.genre,
                    is_streamable: true,
                    availability: Some("full_track".into()),
                    is_exact_recording: true,
                    playback_kind: Some("on_demand".into()),
                    rights_basis: Some("owner_configured_library".into()),
                    provenance_url: Some(self.base_url.clone()),
                }
            })
            .collect())
    }

    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput> {
        if self.base_url.trim().is_empty() {
            return Err(AppError::Source(
                "OpenSubsonic server URL not configured".into(),
            ));
        }
        Ok(AudioStreamInput::RemoteUrl(format!(
            "{}/rest/stream.view?id={}&u={}&t={}&s={}&v=1.16.1&c=PulseWave",
            self.base_url.trim_end_matches('/'),
            external_id,
            self.username,
            self.token,
            self.salt
        )))
    }
}

/// Modular Jellyfin adapter (ready for user-configured server URL & API token).
pub struct JellyfinSource {
    pub base_url: String,
    pub api_key: String,
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct JellyfinSearchResponse {
    items: Vec<JellyfinItemDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct JellyfinItemDto {
    id: String,
    name: String,
    album: Option<String>,
    artists: Option<Vec<String>>,
    run_time_ticks: Option<u64>,
    genres: Option<Vec<String>>,
}

impl JellyfinSource {
    pub fn new(base_url: String, api_key: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent("PulseWave/2.0.0")
            .build()
            .unwrap_or_default();
        Self {
            base_url,
            api_key,
            client,
        }
    }
}

#[async_trait]
impl MusicSource for JellyfinSource {
    fn id(&self) -> &str {
        "jellyfin"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::Jellyfin
    }

    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>> {
        if self.base_url.trim().is_empty() || self.api_key.trim().is_empty() {
            return Err(AppError::Source(
                "Jellyfin server URL or API key not configured".into(),
            ));
        }
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let base = self.base_url.trim_end_matches('/');
        let resp = self
            .client
            .get(format!("{base}/Items"))
            .query(&[
                ("searchTerm", trimmed),
                ("IncludeItemTypes", "Audio"),
                ("Recursive", "true"),
                ("Limit", &limit.min(30).to_string()),
                ("api_key", self.api_key.as_str()),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("Jellyfin search failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(AppError::Source(format!("Jellyfin HTTP {}", resp.status())));
        }
        let parsed: JellyfinSearchResponse = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Jellyfin JSON: {e}")))?;
        Ok(parsed
            .items
            .into_iter()
            .map(|item| {
                let artist = item
                    .artists
                    .and_then(|v| v.into_iter().next())
                    .unwrap_or_else(|| "Unknown Artist".into());
                let genre = item.genres.and_then(|v| v.into_iter().next());
                let duration_ms = item.run_time_ticks.unwrap_or(0) / 10_000;
                RemoteTrackResult {
                    source_kind: SourceKind::Jellyfin,
                    external_id: item.id.clone(),
                    title: item.name,
                    artist,
                    album: item.album,
                    duration_ms,
                    artwork_url: Some(format!(
                        "{base}/Items/{}/Images/Primary?api_key={}",
                        item.id, self.api_key
                    )),
                    stream_url: format!(
                        "{base}/Audio/{}/stream?static=true&api_key={}",
                        item.id, self.api_key
                    ),
                    genre,
                    is_streamable: true,
                    availability: Some("full_track".into()),
                    is_exact_recording: true,
                    playback_kind: Some("on_demand".into()),
                    rights_basis: Some("owner_configured_library".into()),
                    provenance_url: Some(self.base_url.clone()),
                }
            })
            .collect())
    }

    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput> {
        if self.base_url.trim().is_empty() || self.api_key.trim().is_empty() {
            return Err(AppError::Source(
                "Jellyfin server URL or API key not configured".into(),
            ));
        }
        Ok(AudioStreamInput::RemoteUrl(format!(
            "{}/Audio/{}/stream?static=true&api_key={}",
            self.base_url.trim_end_matches('/'),
            external_id,
            self.api_key
        )))
    }
}

/// Community-driven Radio Browser API (AGPL-3.0 open registry) for regional live radio
/// (Kannada, Telugu, Hindi, Tamil, English, Instrumental).
pub struct RadioBrowserSource {
    client: reqwest::Client,
    base_url: String,
}

#[derive(Debug, Deserialize)]
struct RbStation {
    stationuuid: String,
    name: String,
    url_resolved: Option<String>,
    url: String,
    favicon: Option<String>,
    country: Option<String>,
    language: Option<String>,
    tags: Option<String>,
    lastcheckok: Option<i32>,
}

impl RadioBrowserSource {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent("PulseWave/0.3.0 (https://example.com)")
            .build()
            .map_err(|e| AppError::Source(format!("Failed to build RadioBrowser client: {e}")))?;
        Ok(Self {
            client,
            base_url: "https://de1.api.radio-browser.info".to_string(),
        })
    }

    pub async fn search_by_language(
        &self,
        language: &str,
        limit: usize,
    ) -> AppResult<Vec<RemoteTrackResult>> {
        let resp = self
            .client
            .get(format!("{}/json/stations/search", self.base_url))
            .query(&[
                ("language", language.trim().to_lowercase().as_str()),
                ("hidebroken", "true"),
                ("order", "clickcount"),
                ("reverse", "true"),
                ("limit", &limit.min(30).to_string()),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("RadioBrowser request failed: {e}")))?;

        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "RadioBrowser HTTP {}",
                resp.status()
            )));
        }

        let stations: Vec<RbStation> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid RadioBrowser JSON: {e}")))?;

        Ok(stations
            .into_iter()
            .filter(|s| s.lastcheckok.unwrap_or(1) == 1)
            .map(|s| {
                let stream = s.url_resolved.filter(|u| !u.is_empty()).unwrap_or(s.url);
                RemoteTrackResult {
                    source_kind: SourceKind::RadioBrowser,
                    external_id: stream.clone(),
                    title: s.name.trim().to_string(),
                    artist: s
                        .country
                        .filter(|c| !c.is_empty())
                        .unwrap_or_else(|| "Live Radio".into()),
                    album: s.language,
                    duration_ms: 0,
                    artwork_url: s.favicon.filter(|f| f.starts_with("http")),
                    stream_url: stream,
                    genre: s
                        .tags
                        .map(|t| t.split(',').take(2).collect::<Vec<_>>().join(", ")),
                    is_streamable: true,
                    availability: Some("live_radio".into()),
                    is_exact_recording: false,
                    playback_kind: Some("live_radio".into()),
                    rights_basis: None,
                    provenance_url: None,
                }
            })
            .collect())
    }
}

#[async_trait]
impl MusicSource for RadioBrowserSource {
    fn id(&self) -> &str {
        "radio-browser"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::RadioBrowser
    }

    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        // If query matches a regional language, search by language; otherwise search by name
        let low = trimmed.to_lowercase();
        if ["kannada", "telugu", "hindi", "tamil", "english"].contains(&low.as_str()) {
            return self.search_by_language(&low, limit).await;
        }
        let resp = self
            .client
            .get(format!("{}/json/stations/search", self.base_url))
            .query(&[
                ("name", trimmed),
                ("hidebroken", "true"),
                ("order", "clickcount"),
                ("reverse", "true"),
                ("limit", &limit.min(20).to_string()),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("RadioBrowser search failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "RadioBrowser HTTP {}",
                resp.status()
            )));
        }
        let stations: Vec<RbStation> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid RadioBrowser JSON: {e}")))?;
        Ok(stations
            .into_iter()
            .filter(|s| s.lastcheckok.unwrap_or(1) == 1)
            .map(|s| {
                let stream = s.url_resolved.filter(|u| !u.is_empty()).unwrap_or(s.url);
                let _ = s.stationuuid;
                RemoteTrackResult {
                    source_kind: SourceKind::RadioBrowser,
                    external_id: stream.clone(),
                    title: s.name.trim().to_string(),
                    artist: s
                        .country
                        .filter(|c| !c.is_empty())
                        .unwrap_or_else(|| "Live Radio".into()),
                    album: s.language,
                    duration_ms: 0,
                    artwork_url: s.favicon.filter(|f| f.starts_with("http")),
                    stream_url: stream,
                    genre: s
                        .tags
                        .map(|t| t.split(',').take(2).collect::<Vec<_>>().join(", ")),
                    is_streamable: true,
                    availability: Some("live_radio".into()),
                    is_exact_recording: false,
                    playback_kind: Some("live_radio".into()),
                    rights_basis: None,
                    provenance_url: None,
                }
            })
            .collect())
    }

    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput> {
        if !external_id.starts_with("http://") && !external_id.starts_with("https://") {
            return Err(AppError::InvalidInput("Invalid radio stream URL".into()));
        }
        Ok(AudioStreamInput::RemoteUrl(external_id.to_string()))
    }
}

/// Jamendo official non-commercial Creative Commons API v3.0 client.
/// Requires a registered `client_id` (from AppPreferences or PULSEWAVE_JAMENDO_CLIENT_ID).
pub struct JamendoSource {
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct JamendoTracksResponse {
    results: Vec<JamendoTrackDto>,
}

#[derive(Debug, Deserialize)]
struct JamendoTrackDto {
    id: String,
    name: String,
    duration: Option<u64>,
    artist_name: Option<String>,
    album_name: Option<String>,
    album_image: Option<String>,
    audio: Option<String>,
    license_ccurl: Option<String>,
}

impl JamendoSource {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent("PulseWave/2.0.0-alpha.1")
            .build()
            .map_err(|e| AppError::Source(format!("Failed to build Jamendo HTTP client: {e}")))?;
        Ok(Self { client })
    }

    pub async fn search_with_client_id(
        &self,
        query: &str,
        client_id: &str,
        limit: usize,
    ) -> AppResult<Vec<RemoteTrackResult>> {
        let trimmed_id = client_id.trim();
        if trimmed_id.is_empty() {
            return Err(AppError::InvalidInput(
                "Jamendo Client ID is not configured".into(),
            ));
        }
        let resp = self
            .client
            .get("https://api.jamendo.com/v3.0/tracks/")
            .query(&[
                ("client_id", trimmed_id),
                ("format", "json"),
                ("limit", &limit.min(30).to_string()),
                ("search", query.trim()),
                ("audioformat", "mp32"),
            ])
            .send()
            .await
            .map_err(|_| AppError::Source("Jamendo search failed.".into()))?;
        if !resp.status().is_success() {
            return Err(AppError::Source(format!("Jamendo HTTP {}", resp.status())));
        }
        let parsed: JamendoTracksResponse = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Jamendo JSON: {e}")))?;
        Ok(parsed
            .results
            .into_iter()
            .filter_map(|t| {
                let (_, license) = jamendo_stream(&t)?;
                let license = license.to_owned();
                let stream = format!("jamendo://{}", t.id);
                Some(RemoteTrackResult {
                    source_kind: SourceKind::Jamendo,
                    external_id: t.id.clone(),
                    title: t.name,
                    artist: t.artist_name.unwrap_or_else(|| "Jamendo Artist".into()),
                    album: t.album_name,
                    duration_ms: t.duration.unwrap_or(0) * 1000,
                    artwork_url: t.album_image.filter(|u| u.starts_with("http")),
                    stream_url: stream,
                    genre: None,
                    is_streamable: true,
                    availability: Some("provider_stream".into()),
                    is_exact_recording: false,
                    playback_kind: Some("on_demand".into()),
                    rights_basis: Some(license),
                    provenance_url: Some(format!("https://www.jamendo.com/track/{}", t.id)),
                })
            })
            .collect())
    }

    pub async fn resolve_stream_with_client_id(
        &self,
        track_id: &str,
        client_id: &str,
    ) -> AppResult<AudioStreamInput> {
        let trimmed_id = client_id.trim();
        if trimmed_id.is_empty() {
            return Err(AppError::InvalidInput(
                "Jamendo Client ID is not configured".into(),
            ));
        }
        let resp = self
            .client
            .get("https://api.jamendo.com/v3.0/tracks/")
            .query(&[
                ("client_id", trimmed_id),
                ("format", "json"),
                ("id", track_id),
                ("audioformat", "mp32"),
            ])
            .send()
            .await
            .map_err(|_| AppError::Source("Jamendo stream lookup failed.".into()))?;
        let parsed: JamendoTracksResponse = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Jamendo JSON: {e}")))?;
        let row = parsed.results.iter().find(|t| t.id == track_id)
            .ok_or_else(|| AppError::NotFound("Jamendo recording unavailable".into()))?;
        let (url, _) = jamendo_stream(row)
            .ok_or_else(|| AppError::Source("Jamendo stream or licence no longer available.".into()))?;
        Ok(AudioStreamInput::RemoteUrl(url.to_owned()))
    }
}

/// Wikimedia Commons openly licensed audio adapter (CC0 / CC-BY / CC-BY-SA / Public Domain).
pub struct WikimediaCommonsSource {
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct WmQueryResponse {
    query: Option<WmQueryBody>,
}

#[derive(Debug, Deserialize)]
struct WmQueryBody {
    pages: Option<std::collections::HashMap<String, WmPageDto>>,
}

#[derive(Debug, Deserialize)]
struct WmPageDto {
    title: String,
    imageinfo: Option<Vec<WmImageInfoDto>>,
}

#[derive(Debug, Deserialize)]
struct WmImageInfoDto {
    url: Option<String>,
    mime: Option<String>,
    duration: Option<f64>,
    extmetadata: Option<WmExtMetaDto>,
}

#[derive(Debug, Deserialize)]
struct WmExtMetaDto {
    #[serde(rename = "LicenseShortName")]
    license_short_name: Option<WmMetaVal>,
    #[serde(rename = "Artist")]
    artist: Option<WmMetaVal>,
}

#[derive(Debug, Deserialize)]
struct WmMetaVal {
    value: Option<String>,
}

impl WikimediaCommonsSource {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent("PulseWave/2.0.0 (https://github.com/MCharan03/Openify)")
            .build()
            .map_err(|e| AppError::Source(format!("Failed to build Wikimedia client: {e}")))?;
        Ok(Self { client })
    }
}

#[async_trait]
impl MusicSource for WikimediaCommonsSource {
    fn id(&self) -> &str {
        "wikimedia-commons"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::WikimediaCommons
    }

    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let gsrsearch = format!("filetype:audio {trimmed}");
        let resp = self
            .client
            .get("https://commons.wikimedia.org/w/api.php")
            .query(&[
                ("action", "query"),
                ("generator", "search"),
                ("gsrnamespace", "6"),
                ("gsrsearch", gsrsearch.as_str()),
                ("gsrlimit", &limit.min(15).to_string()),
                ("prop", "imageinfo"),
                ("iiprop", "url|mime|duration|extmetadata"),
                ("format", "json"),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("Wikimedia Commons search failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "Wikimedia Commons HTTP {}",
                resp.status()
            )));
        }
        let parsed: WmQueryResponse = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Wikimedia JSON: {e}")))?;
        let pages = parsed.query.and_then(|q| q.pages).unwrap_or_default();
        Ok(pages
            .into_values()
            .filter_map(|p| {
                let info = p.imageinfo?.into_iter().next()?;
                let url = info.url?;
                let mime = info.mime.as_deref().unwrap_or("");
                if !mime.starts_with("audio/")
                    && !url.ends_with(".ogg")
                    && !url.ends_with(".flac")
                    && !url.ends_with(".mp3")
                {
                    return None;
                }
                let license = info
                    .extmetadata
                    .as_ref()
                    .and_then(|m| m.license_short_name.as_ref())
                    .and_then(|v| v.value.as_deref())
                    .and_then(|v| supported_wikimedia_license(Some(v)))?;
                let raw_artist = info
                    .extmetadata
                    .as_ref()
                    .and_then(|m| m.artist.as_ref())
                    .and_then(|v| v.value.clone())
                    .unwrap_or_else(|| "Wikimedia Contributor".into());
                let artist = raw_artist
                    .replace(|c: char| c == '<' || c == '>', " ")
                    .split_whitespace()
                    .take(6)
                    .collect::<Vec<_>>()
                    .join(" ");
                let clean_title = p
                    .title
                    .strip_prefix("File:")
                    .unwrap_or(&p.title)
                    .rsplit_once('.')
                    .map(|(stem, _)| stem.replace('_', " "))
                    .unwrap_or_else(|| p.title.clone());
                Some(RemoteTrackResult {
                    source_kind: SourceKind::WikimediaCommons,
                    external_id: url.clone(),
                    title: clean_title,
                    artist: if artist.is_empty() {
                        "Wikimedia Contributor".into()
                    } else {
                        artist
                    },
                    album: Some(format!("Wikimedia Commons ({license})")),
                    duration_ms: (info.duration.unwrap_or(0.0) * 1000.0) as u64,
                    artwork_url: None,
                    stream_url: url,
                    genre: Some(license.clone()),
                    is_streamable: true,
                    availability: Some("rights_verified_full_track".into()),
                    is_exact_recording: false,
                    playback_kind: Some("on_demand".into()),
                    rights_basis: Some(license.clone()),
                    provenance_url: Some(format!("https://commons.wikimedia.org/wiki/{}", p.title.replace(' ', "_"))),
                })
            })
            .collect())
    }

    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput> {
        if !external_id.starts_with("https://") {
            return Err(AppError::InvalidInput("Invalid Wikimedia audio URL".into()));
        }
        Ok(AudioStreamInput::RemoteUrl(external_id.to_string()))
    }
}

/// Config-gated SoundCloud public search/stream adapter (requires user-supplied Artist Pro Client ID).
pub struct SoundCloudSource {
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct SoundCloudTrackDto {
    id: u64,
    title: String,
    duration: Option<u64>,
    genre: Option<String>,
    streamable: Option<bool>,
    artwork_url: Option<String>,
    stream_url: Option<String>,
    user: Option<SoundCloudUserDto>,
}

#[derive(Debug, Deserialize)]
struct SoundCloudUserDto {
    username: Option<String>,
}

impl SoundCloudSource {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent("PulseWave/2.0.0-alpha.1")
            .build()
            .map_err(|e| {
                AppError::Source(format!("Failed to build SoundCloud HTTP client: {e}"))
            })?;
        Ok(Self { client })
    }

    pub async fn search_with_client_id(
        &self,
        query: &str,
        client_id: &str,
        limit: usize,
    ) -> AppResult<Vec<RemoteTrackResult>> {
        let trimmed_id = client_id.trim();
        if trimmed_id.is_empty() {
            return Err(AppError::InvalidInput(
                "SoundCloud Artist Pro Client ID is not configured".into(),
            ));
        }
        let resp = self
            .client
            .get("https://api.soundcloud.com/tracks")
            .query(&[
                ("q", query.trim()),
                ("client_id", trimmed_id),
                ("limit", &limit.min(20).to_string()),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("SoundCloud search failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "SoundCloud HTTP {}",
                resp.status()
            )));
        }
        let tracks: Vec<SoundCloudTrackDto> = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid SoundCloud JSON: {e}")))?;
        Ok(tracks
            .into_iter()
            .filter(|t| t.streamable.unwrap_or(false))
            .filter_map(|t| {
                let raw_stream = t.stream_url?;
                let stream_url = if raw_stream.contains('?') {
                    format!("{raw_stream}&client_id={trimmed_id}")
                } else {
                    format!("{raw_stream}?client_id={trimmed_id}")
                };
                Some(RemoteTrackResult {
                    source_kind: SourceKind::SoundCloud,
                    external_id: t.id.to_string(),
                    title: t.title,
                    artist: t
                        .user
                        .and_then(|u| u.username)
                        .unwrap_or_else(|| "SoundCloud Artist".into()),
                    album: None,
                    duration_ms: t.duration.unwrap_or(0),
                    artwork_url: t.artwork_url.filter(|u| u.starts_with("http")),
                    stream_url,
                    genre: t.genre,
                    is_streamable: true,
                    availability: Some("full_track".into()),
                    is_exact_recording: false,
                    playback_kind: Some("on_demand".into()),
                    rights_basis: None,
                    provenance_url: None,
                })
            })
            .collect())
    }
}

pub fn list_provider_capabilities(
    jamendo_configured: bool,
    soundcloud_configured: bool,
    listenbrainz_enabled: bool,
    opensubsonic_configured: bool,
    jellyfin_configured: bool,
) -> Vec<ProviderCapability> {
    vec![
        ProviderCapability {
            provider: "local".into(),
            display_name: "Local Music Library".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: false,
            subscription_required: false,
            audio_quality: "Lossless / Native (FLAC, WAV, MP3, OGG, AAC)".into(),
            native_dsp_compatible: true,
            restrictions: "User-owned files only".into(),
            enabled: true,
        },
        ProviderCapability {
            provider: "audius".into(),
            display_name: "Audius".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: false,
            subscription_required: false,
            audio_quality: "MP3 320 kbps".into(),
            native_dsp_compatible: true,
            restrictions: "Indie & user-uploaded catalog; gated tracks excluded".into(),
            enabled: true,
        },
        ProviderCapability {
            provider: "radio_browser".into(),
            display_name: "Radio Browser".into(),
            full_track_playback: false,
            preview_only: false,
            live_radio: true,
            auth_required: false,
            subscription_required: false,
            audio_quality: "Live MP3/AAC streams".into(),
            native_dsp_compatible: true,
            restrictions: "Live broadcast only (not on-demand songs)".into(),
            enabled: true,
        },
        ProviderCapability {
            provider: "internet_archive".into(),
            display_name: "Internet Archive".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: false,
            subscription_required: false,
            audio_quality: "FLAC / OGG / MP3".into(),
            native_dsp_compatible: true,
            restrictions: "Public domain & etree live concerts".into(),
            enabled: true,
        },
        ProviderCapability {
            provider: "jamendo".into(),
            display_name: "Jamendo".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: true,
            subscription_required: false,
            audio_quality: "MP3 (VBR/320)".into(),
            native_dsp_compatible: true,
            restrictions: "Non-commercial Creative Commons API (requires user Client ID)".into(),
            enabled: jamendo_configured,
        },
        ProviderCapability {
            provider: "soundcloud".into(),
            display_name: "SoundCloud".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: true,
            subscription_required: true,
            audio_quality: "AAC / MP3 stream".into(),
            native_dsp_compatible: true,
            restrictions: "Requires Artist Pro developer Client ID; streamable tracks only".into(),
            enabled: soundcloud_configured,
        },
        ProviderCapability {
            provider: "wikimedia_commons".into(),
            display_name: "Wikimedia Commons".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: false,
            subscription_required: false,
            audio_quality: "OGG / FLAC / WAV".into(),
            native_dsp_compatible: true,
            restrictions: "Openly licensed (CC0/CC-BY/CC-BY-SA/PD) with attribution".into(),
            enabled: true,
        },
        ProviderCapability {
            provider: "opensubsonic".into(),
            display_name: "Navidrome / OpenSubsonic".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: true,
            subscription_required: false,
            audio_quality: "Lossless / Original".into(),
            native_dsp_compatible: true,
            restrictions: "Self-hosted personal server".into(),
            enabled: opensubsonic_configured,
        },
        ProviderCapability {
            provider: "jellyfin".into(),
            display_name: "Jellyfin".into(),
            full_track_playback: true,
            preview_only: false,
            live_radio: false,
            auth_required: true,
            subscription_required: false,
            audio_quality: "Lossless / Original".into(),
            native_dsp_compatible: true,
            restrictions: "Self-hosted personal server".into(),
            enabled: jellyfin_configured,
        },
        ProviderCapability {
            provider: "listenbrainz".into(),
            display_name: "ListenBrainz + MusicBrainz".into(),
            full_track_playback: false,
            preview_only: false,
            live_radio: false,
            auth_required: false,
            subscription_required: false,
            audio_quality: "Metadata & Collaborative Filtering".into(),
            native_dsp_compatible: false,
            restrictions: "Recommendations & optional opt-in scrobbling (no audio)".into(),
            enabled: listenbrainz_enabled,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_capabilities_reflect_configuration_and_restrictions() {
        let caps = list_provider_capabilities(false, false, true, false, false);
        let rb = caps.iter().find(|c| c.provider == "radio_browser").unwrap();
        assert!(rb.live_radio);
        assert!(!rb.full_track_playback);

        let jam = caps.iter().find(|c| c.provider == "jamendo").unwrap();
        assert!(!jam.enabled);
        assert!(jam.native_dsp_compatible);

        let sc = caps.iter().find(|c| c.provider == "soundcloud").unwrap();
        assert!(!sc.enabled);
        assert!(sc.subscription_required);

        let lb = caps.iter().find(|c| c.provider == "listenbrainz").unwrap();
        assert!(lb.enabled);
        assert!(!lb.native_dsp_compatible);
    }

    #[test]
    fn unknown_and_restrictive_rights_are_not_marked_open() {
        assert!(has_supported_open_license(
            "https://creativecommons.org/licenses/by-sa/4.0/"
        ));
        assert!(!has_supported_open_license(""));
        assert!(!has_supported_open_license("unknown"));
        assert_eq!(supported_wikimedia_license(None), None);
        assert_eq!(
            supported_wikimedia_license(Some("All rights reserved")),
            None
        );
        assert_eq!(supported_wikimedia_license(Some("CC BY-NC 4.0")), None);
        assert_eq!(
            supported_wikimedia_license(Some("CC BY-SA 4.0")),
            Some("CC BY-SA 4.0".to_string())
        );
    }

    #[test]
    fn jamendo_license_metadata_must_be_a_canonical_creative_commons_url() {
        let license = "https://creativecommons.org/licenses/by/4.0/";
        assert_eq!(supported_jamendo_license(Some(license)), Some(license));
        assert_eq!(supported_jamendo_license(None), None);
        assert_eq!(supported_jamendo_license(Some("unknown")), None);
        assert_eq!(supported_jamendo_license(Some("https://creativecommons.org.evil/licenses/by/4.0/")), None);
        for permission in [Some(false), Some(true), None] {
            let mut track: JamendoTrackDto = serde_json::from_value(serde_json::json!({
                "id":"5","name":"Fixture","duration":123,"license_ccurl":license,
                "audio":"https://prod-1.storage.jamendo.com/?trackid=5&format=mp32",
                "audiodownload_allowed":permission
            })).unwrap();
            assert!(jamendo_stream(&track).is_some());
            track.audio = Some("https://prod-1.storage.jamendo.com/download/track/5/mp32".into());
            assert!(jamendo_stream(&track).is_none());
            track.audio = Some("https://jamendo.com.example.org/stream".into());
            assert!(jamendo_stream(&track).is_none());
            track.audio = None;
            assert!(jamendo_stream(&track).is_none());
        }
    }

    #[tokio::test]
    async fn jamendo_and_soundcloud_require_non_empty_client_id() {
        let jam = JamendoSource::new().unwrap();
        assert!(jam
            .search_with_client_id("ambient", "   ", 5)
            .await
            .is_err());

        let sc = SoundCloudSource::new().unwrap();
        assert!(sc.search_with_client_id("synthwave", "", 5).await.is_err());
    }
}
