use crate::error::{AppError, AppResult};
use crate::models::{RemoteTrackResult, SourceKind};
use async_trait::async_trait;
use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;

/// Resolved audio input passed to the playback engine.
#[derive(Debug, Clone)]
pub enum AudioStreamInput {
    LocalFile(PathBuf),
    RemoteUrl(String),
}

/// Unified abstraction for local and authorized streaming music sources.
#[async_trait]
pub trait MusicSource: Send + Sync {
    fn id(&self) -> &str;
    fn kind(&self) -> SourceKind;
    async fn search(&self, query: &str, limit: usize) -> AppResult<Vec<RemoteTrackResult>>;
    async fn resolve_stream(&self, external_id: &str) -> AppResult<AudioStreamInput>;
}

/// Local filesystem source adapter.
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
        // Local search is served directly by the SQLite FTS5 engine.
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

/// Audius public REST API v1 adapter (unauthenticated public catalog & streaming).
pub struct AudiusSource {
    client: reqwest::Client,
    base_url: String,
    app_name: String,
}

#[derive(Debug, Deserialize)]
struct AudiusSearchResponse {
    data: Vec<AudiusTrackDto>,
}

#[derive(Debug, Deserialize)]
struct AudiusTrackDto {
    id: String,
    title: String,
    duration: Option<u64>,
    genre: Option<String>,
    is_streamable: Option<bool>,
    user: Option<AudiusUserDto>,
    artwork: Option<AudiusArtworkDto>,
}

#[derive(Debug, Deserialize)]
struct AudiusUserDto {
    name: String,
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
            .user_agent("PulseWave/0.1.0 (https://example.com)")
            .build()
            .map_err(|e| AppError::Source(format!("Failed to build HTTP client: {e}")))?;
        Ok(Self {
            client,
            base_url: "https://api.audius.co/v1".to_string(),
            app_name: app_name.into(),
        })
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

        let resp = self
            .client
            .get(format!("{}/tracks/search", self.base_url))
            .query(&[
                ("query", trimmed),
                ("app_name", &self.app_name),
                ("limit", &limit.min(50).to_string()),
            ])
            .send()
            .await
            .map_err(|e| AppError::Source(format!("Audius search request failed: {e}")))?;

        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err(AppError::Source(
                "Audius API rate limit reached (HTTP 429). Please retry shortly.".to_string(),
            ));
        }

        if !resp.status().is_success() {
            return Err(AppError::Source(format!(
                "Audius API returned HTTP {}",
                resp.status()
            )));
        }

        let payload: AudiusSearchResponse = resp
            .json()
            .await
            .map_err(|e| AppError::Source(format!("Invalid Audius JSON response: {e}")))?;

        Ok(payload
            .data
            .into_iter()
            .filter(|t| t.is_streamable.unwrap_or(true))
            .map(|t| {
                let artwork_url = t.artwork.and_then(|a| a.medium.or(a.small));
                let stream_url = format!(
                    "{}/tracks/{}/stream?app_name={}",
                    self.base_url, t.id, self.app_name
                );
                RemoteTrackResult {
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
                    is_streamable: t.is_streamable.unwrap_or(true),
                }
            })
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
}
