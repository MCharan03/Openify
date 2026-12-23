use crate::audio::{AudioCommand, AudioEngine};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{AppPreferences, PlaybackStateSnapshot, RepeatMode, Track};
use crate::sources::{
    AudioStreamInput, AudiusSource, InternetArchiveSource, JamendoSource, JellyfinSource,
    MusicSource, OpenSubsonicSource, RadioBrowserSource, SoundCloudSource,
    WikimediaCommonsSource,
};
use rand::seq::SliceRandom;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct SourceResolver {
    pub audius: Arc<AudiusSource>,
    pub internet_archive: Arc<InternetArchiveSource>,
    pub radio_browser: Arc<RadioBrowserSource>,
    pub jamendo: Arc<JamendoSource>,
    pub soundcloud: Arc<SoundCloudSource>,
    pub wikimedia: Arc<WikimediaCommonsSource>,
}

impl SourceResolver {
    fn resolve_blocking(&self, track: &Track, db: &Database) -> AppResult<AudioStreamInput> {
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
                if track.file_path.starts_with("http") {
                    return Ok(AudioStreamInput::RemoteUrl(track.file_path.clone()));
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
            _ => {
                if track.file_path.starts_with("http://") || track.file_path.starts_with("https://")
                {
                    Ok(AudioStreamInput::RemoteUrl(track.file_path.clone()))
                } else {
                    Err(AppError::Source(format!(
                        "Unsupported remote source kind: {}",
                        track.source_kind
                    )))
                }
            }
        }
    }
}

pub struct PlaybackController {
    pub engine: AudioEngine,
    queue: Mutex<Vec<Track>>,
    queue_index: Mutex<Option<usize>>,
    shuffle: Mutex<bool>,
    repeat: Mutex<RepeatMode>,
    resolver: Option<Arc<SourceResolver>>,
}

impl PlaybackController {
    pub fn new() -> Self {
        Self {
            engine: AudioEngine::new(),
            queue: Mutex::new(Vec::new()),
            queue_index: Mutex::new(None),
            shuffle: Mutex::new(false),
            repeat: Mutex::new(RepeatMode::Off),
            resolver: None,
        }
    }

    pub fn with_sources(resolver: Arc<SourceResolver>) -> Self {
        Self {
            engine: AudioEngine::new(),
            queue: Mutex::new(Vec::new()),
            queue_index: Mutex::new(None),
            shuffle: Mutex::new(false),
            repeat: Mutex::new(RepeatMode::Off),
            resolver: Some(resolver),
        }
    }

    pub fn play_queue(
        &self,
        tracks: Vec<Track>,
        start_index: usize,
        db: &Database,
    ) -> AppResult<()> {
        if tracks.is_empty() || start_index >= tracks.len() {
            return Err(AppError::InvalidInput(
                "Invalid queue or start index".into(),
            ));
        }
        let target = tracks[start_index].clone();
        *self.queue.lock().unwrap() = tracks;
        *self.queue_index.lock().unwrap() = Some(start_index);

        self.start_track(&target, db)
    }

    fn start_track(&self, track: &Track, db: &Database) -> AppResult<()> {
        let input = if track.source_kind == "local" {
            if !db.is_local_path_authorized(&track.file_path) {
                return Err(AppError::InvalidInput(
                    "Local file path is not in an indexed or watched library folder".into(),
                ));
            }
            AudioStreamInput::LocalFile(PathBuf::from(&track.file_path))
        } else if let Some(ref resolver) = self.resolver {
            resolver.resolve_blocking(track, db)?
        } else if track.file_path.starts_with("http://") || track.file_path.starts_with("https://")
        {
            AudioStreamInput::RemoteUrl(track.file_path.clone())
        } else {
            return Err(AppError::Source(format!(
                "No stream resolver available for {} ({})",
                track.source_kind, track.file_path
            )));
        };
        if track.id > 0 {
            let _ = db.record_play(track.id);
        }
        self.engine.send(AudioCommand::LoadAndPlay {
            input,
            duration_hint_ms: track.duration_ms,
        })
    }

    pub fn pause(&self) -> AppResult<()> {
        self.engine.send(AudioCommand::Pause)
    }

    pub fn resume(&self) -> AppResult<()> {
        self.engine.send(AudioCommand::Resume)
    }

    pub fn stop(&self) -> AppResult<()> {
        self.engine.send(AudioCommand::Stop)
    }

    pub fn seek(&self, position_ms: u64) -> AppResult<()> {
        self.engine.send(AudioCommand::Seek(position_ms))
    }

    pub fn next(&self, db: &Database) -> AppResult<Option<Track>> {
        let queue = self.queue.lock().unwrap().clone();
        if queue.is_empty() {
            return Ok(None);
        }
        let repeat = *self.repeat.lock().unwrap();
        let shuffle = *self.shuffle.lock().unwrap();
        let current = *self.queue_index.lock().unwrap();

        let next = current.map(|i| i + 1).unwrap_or(0);
        if let Some(cur_idx) = current {
            if let Some(cur_track) = queue.get(cur_idx) {
                let pos = self
                    .engine
                    .metrics
                    .position_ms
                    .load(std::sync::atomic::Ordering::Relaxed);
                let dur = cur_track.duration_ms.max(1);
                if cur_track.id > 0 && pos < dur / 3 {
                    let _ = db.record_skip(cur_track.id);
                }
            }
        }
        let _ = next;

        let next_idx = match repeat {
            RepeatMode::One => current.unwrap_or(0),
            RepeatMode::All => {
                if shuffle && queue.len() > 1 {
                    let mut rng = rand::thread_rng();
                    let choices: Vec<usize> =
                        (0..queue.len()).filter(|&i| Some(i) != current).collect();
                    *choices.choose(&mut rng).unwrap_or(&0)
                } else {
                    current.map(|i| (i + 1) % queue.len()).unwrap_or(0)
                }
            }
            RepeatMode::Off => {
                if shuffle && queue.len() > 1 {
                    let mut rng = rand::thread_rng();
                    let choices: Vec<usize> =
                        (0..queue.len()).filter(|&i| Some(i) != current).collect();
                    *choices.choose(&mut rng).unwrap_or(&0)
                } else {
                    let next = current.map(|i| i + 1).unwrap_or(0);
                    if next >= queue.len() {
                        self.stop()?;
                        return Ok(None);
                    }
                    next
                }
            }
        };

        *self.queue_index.lock().unwrap() = Some(next_idx);
        let track = queue[next_idx].clone();
        self.start_track(&track, db)?;
        Ok(Some(track))
    }

    pub fn previous(&self, db: &Database) -> AppResult<Option<Track>> {
        let queue = self.queue.lock().unwrap().clone();
        if queue.is_empty() {
            return Ok(None);
        }
        let current = self.queue_index.lock().unwrap().unwrap_or(0);
        let prev_idx = if current == 0 {
            queue.len() - 1
        } else {
            current - 1
        };
        *self.queue_index.lock().unwrap() = Some(prev_idx);
        let track = queue[prev_idx].clone();
        self.start_track(&track, db)?;
        Ok(Some(track))
    }

    pub fn toggle_shuffle(&self) -> bool {
        let mut s = self.shuffle.lock().unwrap();
        *s = !*s;
        *s
    }

    pub fn cycle_repeat(&self) -> RepeatMode {
        let mut r = self.repeat.lock().unwrap();
        *r = match *r {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        };
        *r
    }

    pub fn snapshot(&self) -> PlaybackStateSnapshot {
        let queue = self.queue.lock().unwrap().clone();
        let queue_index = *self.queue_index.lock().unwrap();
        let current_track = queue_index.and_then(|i| queue.get(i).cloned());
        let status = self.engine.metrics.get_status();

        PlaybackStateSnapshot {
            status,
            current_track,
            position_ms: self
                .engine
                .metrics
                .position_ms
                .load(std::sync::atomic::Ordering::Relaxed),
            duration_ms: self
                .engine
                .metrics
                .duration_ms
                .load(std::sync::atomic::Ordering::Relaxed),
            volume: self.engine.metrics.volume(),
            muted: self
                .engine
                .metrics
                .muted
                .load(std::sync::atomic::Ordering::Relaxed),
            buffering: self
                .engine
                .metrics
                .buffering
                .load(std::sync::atomic::Ordering::Relaxed),
            buffered_bytes: self
                .engine
                .metrics
                .buffered_bytes
                .load(std::sync::atomic::Ordering::Relaxed),
            shuffle: *self.shuffle.lock().unwrap(),
            repeat: *self.repeat.lock().unwrap(),
            queue,
            queue_index,
            active_device: self.engine.metrics.active_device.lock().unwrap().clone(),
            last_error: self.engine.metrics.last_error.lock().unwrap().clone(),
            spectrum: *self.engine.metrics.spectrum.lock().unwrap(),
            dsp: self.engine.metrics.dsp_config.lock().unwrap().clone(),
        }
    }
}

impl Default for PlaybackController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_queue_rejects_unindexed_local_path() {
        let db = Database::open_in_memory().unwrap();
        let pb = PlaybackController::new();
        let bogus = Track {
            id: 999,
            source_kind: "local".into(),
            external_id: None,
            file_path: r"C:\Windows\System32\drivers\etc\hosts".into(),
            file_hash: None,
            title: "Hosts".into(),
            artist: "System".into(),
            album: "None".into(),
            album_artist: None,
            genre: None,
            year: None,
            track_number: None,
            disc_number: None,
            duration_ms: 1000,
            sample_rate: None,
            bitrate: None,
            codec: None,
            artwork_path: None,
            liked: false,
            play_count: 0,
            added_at: 0,
            modified_at: 0,
        };
        assert!(pb.play_queue(vec![bogus], 0, &db).is_err());
    }
}
