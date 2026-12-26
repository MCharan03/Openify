use super::{AppError, AppResult, Database, PlaybackController, RepeatMode};

impl PlaybackController {
    pub fn restore_queue(&self, db: &Database) -> AppResult<()> {
        let Some(raw) = db.get_setting("queue_checkpoint_v1")? else {
            return Ok(());
        };
        let Ok((ids, index, position, shuffle, repeat)) =
            serde_json::from_str::<(Vec<i64>, usize, u64, bool, RepeatMode)>(&raw)
        else {
            return Ok(());
        };
        if index >= ids.len() {
            return Ok(());
        }
        let mut tracks = Vec::new();
        let mut cursor = 0;
        let mut offset = 0;
        for (slot, id) in ids.into_iter().enumerate() {
            if let Some(track) = db.get_track(id)? {
                if slot < index {
                    cursor += 1;
                }
                if slot == index
                    && track.codec.as_deref() != Some("LIVE")
                    && position < track.duration_ms
                {
                    offset = position;
                }
                tracks.push(track);
            }
        }
        if tracks.is_empty() {
            return Ok(());
        }
        *self.queue_index.lock().unwrap() = Some(cursor.min(tracks.len() - 1));
        *self.queue.lock().unwrap() = tracks;
        *self.shuffle.lock().unwrap() = shuffle;
        *self.repeat.lock().unwrap() = repeat;
        *self.pending_seek.lock().unwrap() = Some(offset);
        Ok(())
    }

    pub fn checkpoint(&self, db: &Database) -> AppResult<()> {
        let state = self.snapshot();
        if let Some(index) = state.queue_index {
            let ids: Vec<_> = state.queue.iter().map(|track| track.id).collect();
            if ids.iter().all(|id| *id > 0) {
                let data = serde_json::to_string(&(
                    ids,
                    index,
                    state.position_ms,
                    state.shuffle,
                    state.repeat,
                ))
                .map_err(|_| AppError::InvalidInput("Could not encode queue".into()))?;
                if db.get_setting("queue_checkpoint_v1")?.as_deref() != Some(data.as_str()) {
                    db.set_setting("queue_checkpoint_v1", &data)?;
                }
            }
        }
        Ok(())
    }
}
