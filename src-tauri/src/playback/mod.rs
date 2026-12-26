mod checkpoint;
use crate::audio::{AudioCommand, AudioEngine};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::{PlaybackStateSnapshot, RepeatMode, Track};
mod resolver;
pub use resolver::SourceResolver;
use crate::sources::AudioStreamInput;
use rand::seq::SliceRandom;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct PlaybackController {
    pending_seek: Mutex<Option<u64>>,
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
            pending_seek: Mutex::new(None),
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
            pending_seek: Mutex::new(None),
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
        self.start_track(&target, db)?;
        let mut queue = self.queue.lock().unwrap();
        *queue = tracks;
        *self.queue_index.lock().unwrap() = Some(start_index);
        Ok(())
    }

    fn start_track(&self, track: &Track, db: &Database) -> AppResult<()> {
        let indexed = db.get_track(track.id)?.filter(|row| row.file_path == track.file_path && row.source_kind == track.source_kind);
        let track = indexed.as_ref().ok_or_else(|| AppError::InvalidInput("Track is no longer indexed.".into()))?;
        let local = db.local_recording_source(track)?;
        let input = if let Some(path) = local {
            AudioStreamInput::LocalFile(PathBuf::from(path))
        } else if track.source_kind == "local" {
            return Err(AppError::InvalidInput("Recording unavailable. Reconnect your library folder.".into()));
        } else if let Some(ref resolver) = self.resolver {
            resolver.resolve_blocking(track, db)?
        } else {
            return Err(AppError::Source("No authorized source resolver is configured.".into()));
        };
        if track.id > 0 {
            let _ = db.record_play(track.id);
        }
        *self.pending_seek.lock().unwrap() = None;
        self.engine.send(AudioCommand::LoadAndPlay {
            input,
            duration_hint_ms: track.duration_ms,
        })
    }

    pub fn pause(&self) -> AppResult<()> {
        self.engine.send(AudioCommand::Pause)
    }

    pub fn resume(&self, db: &Database) -> AppResult<()> {
        let pending = *self.pending_seek.lock().unwrap();
        if let Some(position) = pending {
            if let Some(track) = self.snapshot().current_track {
                self.start_track(&track, db)?;
                if position > 0 { self.seek(position)?; }
                return Ok(());
            }
        }
        self.engine.send(AudioCommand::Resume)
    }

    pub fn stop(&self) -> AppResult<()> {
        self.engine.send(AudioCommand::Stop)
    }

    pub fn seek(&self, position_ms: u64) -> AppResult<()> {
        let mut pending = self.pending_seek.lock().unwrap();
        if pending.is_some() {
            *pending = Some(position_ms);
            return Ok(());
        }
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

        let track = queue[next_idx].clone();
        self.start_track(&track, db)?;
        *self.queue_index.lock().unwrap() = Some(next_idx);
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
        let track = queue[prev_idx].clone();
        self.start_track(&track, db)?;
        *self.queue_index.lock().unwrap() = Some(prev_idx);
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
        let restored = *self.pending_seek.lock().unwrap();
        let metrics = &self.engine.metrics;
        let status = if restored.is_some() { crate::models::PlaybackStatus::Paused } else { metrics.get_status() };
        let duration_ms = if restored.is_some() {
            current_track.as_ref().map_or(0, |t| t.duration_ms)
        } else {
            metrics.duration_ms.load(std::sync::atomic::Ordering::Relaxed)
        };
        PlaybackStateSnapshot {
            status,
            current_track,
            position_ms: restored.unwrap_or_else(|| metrics.position_ms.load(std::sync::atomic::Ordering::Relaxed)),
            duration_ms,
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
