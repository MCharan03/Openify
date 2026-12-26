use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{AppPreferences, Track};
use crate::sources::{
    AudioStreamInput, AudiusSource, InternetArchiveSource, JamendoSource, JellyfinSource,
    MusicSource, OpenSubsonicSource, RadioBrowserSource, SoundCloudSource, WikimediaCommonsSource,
};
use std::sync::Arc;
pub struct SourceResolver {
    pub audius: Arc<AudiusSource>,
    pub internet_archive: Arc<InternetArchiveSource>,
    pub radio_browser: Arc<RadioBrowserSource>,
    pub jamendo: Arc<JamendoSource>,
    pub soundcloud: Arc<SoundCloudSource>,
    pub wikimedia: Arc<WikimediaCommonsSource>,
}

impl SourceResolver {
    pub(super) fn resolve_blocking(
        &self,
        track: &Track,
        db: &Database,
    ) -> AppResult<AudioStreamInput> {
        let ext = track
            .external_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| track.file_path.strip_prefix("ia://"))
            .unwrap_or(&track.file_path);

        let prefs = db
            .get_setting("preferences")
            .ok()
            .flatten()
            .or_else(|| db.get_setting("app_preferences").ok().flatten())
            .and_then(|s| serde_json::from_str::<AppPreferences>(&s).ok())
            .unwrap_or_default();

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| AppError::Source(format!("Failed to build resolver runtime: {e}")))?;

        match track.source_kind.as_str() {
            "audius" => rt.block_on(self.audius.resolve_stream(ext)),
            "internet_archive" => rt.block_on(self.internet_archive.resolve_stream(ext)),
            "wikimedia_commons" => rt.block_on(self.wikimedia.resolve_stream(ext)),
            "radio_browser" => rt.block_on(self.radio_browser.resolve_stream(
                if track.file_path.starts_with("http") {
                    &track.file_path
                } else {
                    ext
                },
            )),
            "jamendo" => {
                if !ext.bytes().all(|b| b.is_ascii_digit()) || ext.is_empty() {
                    return Err(AppError::InvalidInput("Search Jamendo again to refresh this track ID.".into()));
                }
                let cid = prefs
                    .jamendo_client_id
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| std::env::var("PULSEWAVE_JAMENDO_CLIENT_ID").ok())
                    .unwrap_or_default();
                rt.block_on(self.jamendo.resolve_stream_with_client_id(ext, &cid))
            }
            "opensubsonic" => {
                let src = OpenSubsonicSource::new(
                    prefs.opensubsonic_url.unwrap_or_default(),
                    prefs.opensubsonic_user.unwrap_or_default(),
                    prefs.opensubsonic_token.unwrap_or_default(),
                    prefs.opensubsonic_salt.unwrap_or_default(),
                );
                rt.block_on(src.resolve_stream(ext))
            }
            "jellyfin" => {
                let src = JellyfinSource::new(
                    prefs.jellyfin_url.unwrap_or_default(),
                    prefs.jellyfin_api_key.unwrap_or_default(),
                );
                rt.block_on(src.resolve_stream(ext))
            }
            _ => Err(AppError::Source(
                "This source has no supported native audio resolver.".into(),
            )),
        }
    }
}
