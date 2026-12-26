use crate::error::AppResult;
use crate::metadata::ExtractedMetadata;
use crate::models::{AlbumSummary, ArtistSummary, ListeningStats, Playlist, Track};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Database {
    conn: Mutex<Connection>,
}

fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl Database {
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn migrate(&self) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at INTEGER NOT NULL
            );",
        )?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS recordings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                catalogue TEXT NOT NULL,
                catalogue_id TEXT NOT NULL,
                UNIQUE(catalogue, catalogue_id)
            );
            CREATE TABLE IF NOT EXISTS recording_sources (
                track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                canonical_id INTEGER NOT NULL REFERENCES recordings(id),
                isrc TEXT, artist TEXT NOT NULL, title TEXT NOT NULL, album TEXT NOT NULL,
                duration_ms INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS recording_source_lookup ON recording_sources(canonical_id);
            CREATE TABLE IF NOT EXISTS recording_matches (
                recording_id INTEGER PRIMARY KEY REFERENCES recordings(id) ON DELETE CASCADE,
                track_id INTEGER REFERENCES tracks(id) ON DELETE SET NULL,
                manual INTEGER NOT NULL,
                confidence INTEGER NOT NULL,
                checked_at INTEGER NOT NULL
            );"
        )?;
        let current: i64 = conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )?;

        if current < 1 {
            conn.execute_batch(
                "BEGIN;
                CREATE TABLE IF NOT EXISTS tracks (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    source_kind TEXT NOT NULL DEFAULT 'local',
                    external_id TEXT,
                    file_path TEXT NOT NULL UNIQUE,
                    file_hash TEXT,
                    title TEXT NOT NULL,
                    artist TEXT NOT NULL,
                    album TEXT NOT NULL,
                    album_artist TEXT,
                    genre TEXT,
                    year INTEGER,
                    track_number INTEGER,
                    disc_number INTEGER,
                    duration_ms INTEGER NOT NULL DEFAULT 0,
                    sample_rate INTEGER,
                    bitrate INTEGER,
                    codec TEXT,
                    artwork_path TEXT,
                    liked INTEGER NOT NULL DEFAULT 0,
                    play_count INTEGER NOT NULL DEFAULT 0,
                    added_at INTEGER NOT NULL,
                    modified_at INTEGER NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_tracks_hash ON tracks(file_hash);
                CREATE INDEX IF NOT EXISTS idx_tracks_artist ON tracks(artist);
                CREATE INDEX IF NOT EXISTS idx_tracks_album ON tracks(album);

                CREATE VIRTUAL TABLE IF NOT EXISTS tracks_fts USING fts5(
                    title,
                    artist,
                    album,
                    genre,
                    content='tracks',
                    content_rowid='id'
                );

                CREATE TRIGGER IF NOT EXISTS tracks_ai AFTER INSERT ON tracks BEGIN
                    INSERT INTO tracks_fts(rowid, title, artist, album, genre)
                    VALUES (new.id, new.title, new.artist, new.album, COALESCE(new.genre, ''));
                END;
                CREATE TRIGGER IF NOT EXISTS tracks_ad AFTER DELETE ON tracks BEGIN
                    INSERT INTO tracks_fts(tracks_fts, rowid, title, artist, album, genre)
                    VALUES ('delete', old.id, old.title, old.artist, old.album, COALESCE(old.genre, ''));
                END;
                CREATE TRIGGER IF NOT EXISTS tracks_au AFTER UPDATE ON tracks BEGIN
                    INSERT INTO tracks_fts(tracks_fts, rowid, title, artist, album, genre)
                    VALUES ('delete', old.id, old.title, old.artist, old.album, COALESCE(old.genre, ''));
                    INSERT INTO tracks_fts(rowid, title, artist, album, genre)
                    VALUES (new.id, new.title, new.artist, new.album, COALESCE(new.genre, ''));
                END;

                CREATE TABLE IF NOT EXISTS playlists (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    description TEXT,
                    created_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS playlist_tracks (
                    playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
                    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                    position INTEGER NOT NULL,
                    PRIMARY KEY (playlist_id, track_id)
                );

                CREATE TABLE IF NOT EXISTS play_history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                    played_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS watched_folders (
                    path TEXT PRIMARY KEY,
                    last_scanned_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );

                INSERT INTO schema_migrations(version, applied_at) VALUES (1, strftime('%s','now'));
                COMMIT;",
            )?;
        }

        if current < 2 {
            conn.execute_batch(
                "BEGIN;
                ALTER TABLE tracks ADD COLUMN skip_count INTEGER NOT NULL DEFAULT 0;
                ALTER TABLE tracks ADD COLUMN last_played_at INTEGER NOT NULL DEFAULT 0;

                CREATE TABLE IF NOT EXISTS search_history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    query TEXT NOT NULL UNIQUE,
                    searched_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS lyrics_cache (
                    cache_key TEXT PRIMARY KEY,
                    synced_lrc TEXT,
                    plain_text TEXT,
                    provider TEXT NOT NULL,
                    fetched_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS metadata_cache (
                    cache_key TEXT PRIMARY KEY,
                    mbid TEXT,
                    artwork_url TEXT,
                    payload_json TEXT,
                    fetched_at INTEGER NOT NULL
                );

                INSERT INTO schema_migrations(version, applied_at) VALUES (2, strftime('%s','now'));
                COMMIT;",
            )?;
        }
        Ok(())
    }

    pub fn add_watched_folder(&self, folder: &str) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO watched_folders(path, last_scanned_at) VALUES(?1, ?2)
             ON CONFLICT(path) DO UPDATE SET last_scanned_at = excluded.last_scanned_at",
            params![folder, now_epoch()],
        )?;
        Ok(())
    }

    pub fn list_watched_folders(&self) -> AppResult<Vec<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT path FROM watched_folders ORDER BY path")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Upserts a local track; returns `(added, updated, skipped_duplicate)`.
    pub fn upsert_local_track(
        &self,
        file_path: &str,
        meta: &ExtractedMetadata,
        modified_at: i64,
    ) -> AppResult<(bool, bool, bool)> {
        let conn = self.conn.lock().unwrap();

        // Check if exact path already exists
        let existing: Option<(i64, i64)> = conn
            .query_row(
                "SELECT id, modified_at FROM tracks WHERE file_path = ?1",
                params![file_path],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;

        if let Some((id, prev_mod)) = existing {
            Self::index_recording(&conn, id, meta)?;
            if prev_mod == modified_at {
                return Ok((false, false, false));
            }
            conn.execute(
                "UPDATE tracks SET
                    file_hash = ?1, title = ?2, artist = ?3, album = ?4,
                    album_artist = ?5, genre = ?6, year = ?7,
                    track_number = ?8, disc_number = ?9, duration_ms = ?10,
                    sample_rate = ?11, bitrate = ?12, codec = ?13,
                    artwork_path = ?14, modified_at = ?15
                 WHERE id = ?16",
                params![
                    meta.file_hash,
                    meta.title,
                    meta.artist,
                    meta.album,
                    meta.album_artist,
                    meta.genre,
                    meta.year,
                    meta.track_number,
                    meta.disc_number,
                    meta.duration_ms as i64,
                    meta.sample_rate,
                    meta.bitrate,
                    meta.codec,
                    meta.artwork_path,
                    modified_at,
                    id,
                ],
            )?;
            return Ok((false, true, false));
        }

        // Duplicate detection: identical content hash at a different file path
        let dup_id: Option<i64> = conn
            .query_row(
                "SELECT id FROM tracks WHERE file_hash = ?1 LIMIT 1",
                params![meta.file_hash],
                |r| r.get(0),
            )
            .optional()?;

        if dup_id.is_some() {
            return Ok((false, false, true));
        }

        conn.execute(
            "INSERT INTO tracks (
                source_kind, file_path, file_hash, title, artist, album,
                album_artist, genre, year, track_number, disc_number,
                duration_ms, sample_rate, bitrate, codec, artwork_path,
                added_at, modified_at
            ) VALUES ('local', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                file_path,
                meta.file_hash,
                meta.title,
                meta.artist,
                meta.album,
                meta.album_artist,
                meta.genre,
                meta.year,
                meta.track_number,
                meta.disc_number,
                meta.duration_ms as i64,
                meta.sample_rate,
                meta.bitrate,
                meta.codec,
                meta.artwork_path,
                now_epoch(),
                modified_at,
            ],
        )?;

        Self::index_recording(&conn, conn.last_insert_rowid(), meta)?;
        Ok((true, false, false))
    }

    /// Persists or updates a remote track using a stable provider-specific identity (`remote://<source>/<external_id>`),
    /// preserving liked state, playlists, play counts, and skip counts across sessions.
    pub fn upsert_remote_track(&self, rt: &crate::models::RemoteTrackResult) -> AppResult<Track> {
        let source_str = rt.source_kind.as_str();
        let synthetic_path = format!("remote://{source_str}/{}", rt.external_id);
        let album = rt
            .album
            .clone()
            .unwrap_or_else(|| match rt.source_kind {
                crate::models::SourceKind::RadioBrowser => "Live Radio".into(),
                _ => source_str.to_string(),
            });
        let codec = if rt.source_kind == crate::models::SourceKind::RadioBrowser {
            "LIVE"
        } else {
            "STREAM"
        };
        let now = now_epoch();

        let existing_id: Option<i64> = {
            let conn = self.conn.lock().unwrap();
            conn.query_row(
                "SELECT id FROM tracks WHERE file_path = ?1 OR (source_kind = ?2 AND external_id = ?3) LIMIT 1",
                params![synthetic_path, source_str, rt.external_id],
                |r| r.get(0),
            )
            .optional()?
        };

        let id = if let Some(id) = existing_id {
            let conn = self.conn.lock().unwrap();
            conn.execute(
                "UPDATE tracks SET
                    title = ?1, artist = ?2, album = ?3, genre = ?4,
                    duration_ms = ?5, artwork_path = COALESCE(?6, artwork_path),
                    codec = ?7, modified_at = ?8
                 WHERE id = ?9",
                params![
                    rt.title,
                    rt.artist,
                    album,
                    rt.genre,
                    rt.duration_ms as i64,
                    rt.artwork_url,
                    codec,
                    now,
                    id,
                ],
            )?;
            id
        } else {
            let conn = self.conn.lock().unwrap();
            conn.execute(
                "INSERT INTO tracks (
                    source_kind, external_id, file_path, file_hash, title, artist, album,
                    genre, duration_ms, codec, artwork_path, added_at, modified_at
                ) VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    source_str,
                    rt.external_id,
                    synthetic_path,
                    rt.title,
                    rt.artist,
                    album,
                    rt.genre,
                    rt.duration_ms as i64,
                    codec,
                    rt.artwork_url,
                    now,
                    now,
                ],
            )?;
            conn.last_insert_rowid()
        };

        self.get_track(id)?
            .ok_or_else(|| crate::error::AppError::NotFound("Failed to load persisted remote track".into()))
    }

    fn map_track(row: &rusqlite::Row<'_>) -> rusqlite::Result<Track> {
        Ok(Track {
            id: row.get(0)?,
            source_kind: row.get(1)?,
            external_id: row.get(2)?,
            file_path: row.get(3)?,
            file_hash: row.get(4)?,
            title: row.get(5)?,
            artist: row.get(6)?,
            album: row.get(7)?,
            album_artist: row.get(8)?,
            genre: row.get(9)?,
            year: row.get(10)?,
            track_number: row.get(11)?,
            disc_number: row.get(12)?,
            duration_ms: row.get::<_, i64>(13)? as u64,
            sample_rate: row.get(14)?,
            bitrate: row.get(15)?,
            codec: row.get(16)?,
            artwork_path: row.get(17)?,
            liked: row.get::<_, i64>(18)? != 0,
            play_count: row.get(19)?,
            added_at: row.get(20)?,
            modified_at: row.get(21)?,
        })
    }

    const TRACK_COLS: &'static str = "id, source_kind, external_id, file_path, file_hash, title, artist, album, album_artist, genre, year, track_number, disc_number, duration_ms, sample_rate, bitrate, codec, artwork_path, liked, play_count, added_at, modified_at";

    pub fn list_tracks(&self, limit: usize, offset: usize) -> AppResult<Vec<Track>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT {} FROM tracks ORDER BY artist, album, COALESCE(disc_number, 1), COALESCE(track_number, 0), title LIMIT ?1 OFFSET ?2",
            Self::TRACK_COLS
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit as i64, offset as i64], Self::map_track)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn index_recording(conn: &Connection, id: i64, meta: &ExtractedMetadata) -> AppResult<()> {
        let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        let artist = norm(&meta.artist);
        let title = norm(&meta.title);
        let album = norm(&meta.album);
        let isrc = meta.isrc.as_ref().map(|v| v.trim().replace('-', "").to_ascii_uppercase())
            .filter(|v| v.len() == 12 && v.bytes().all(|c| c.is_ascii_alphanumeric())
                && v[..2].bytes().all(|c| c.is_ascii_uppercase()) && v[5..].bytes().all(|c| c.is_ascii_digit()));
        let (kind, key) = if let Some(code) = &isrc {
            ("isrc", code.clone())
        } else if artist.is_empty() || title.is_empty() || artist == "unknown artist" ||
            album.is_empty() || album == "unknown album" || meta.duration_ms == 0 {
            ("file", meta.file_hash.clone())
        } else {
            ("metadata", serde_json::json!([artist,title,album,(meta.duration_ms + 500)/1000]).to_string())
        };
        conn.execute("INSERT OR IGNORE INTO recordings(catalogue,catalogue_id) VALUES(?1,?2)", params![kind,key])?;
        conn.execute("INSERT INTO recording_sources(track_id,canonical_id,isrc,artist,title,album,duration_ms)
            SELECT ?1,id,?2,?3,?4,?5,?6 FROM recordings WHERE catalogue=?7 AND catalogue_id=?8
            ON CONFLICT(track_id) DO UPDATE SET canonical_id=excluded.canonical_id,isrc=excluded.isrc,
            artist=excluded.artist,title=excluded.title,album=excluded.album,duration_ms=excluded.duration_ms",
            params![id,isrc,artist,title,album,meta.duration_ms as i64,kind,key])?;
        Ok(())
    }

    pub fn recording_match(&self, video: &str, correction: Option<i64>, suggested: Option<i64>)
        -> AppResult<(i64, Option<i64>, bool)> {
        self.associate_recording("youtube", video, correction, suggested)
    }

    pub fn associate_recording(&self, catalogue: &str, external: &str, correction: Option<i64>, suggested: Option<i64>)
        -> AppResult<(i64, Option<i64>, bool)> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        tx.execute("INSERT INTO recordings(catalogue,catalogue_id) VALUES(?1,?2)
                    ON CONFLICT(catalogue,catalogue_id) DO NOTHING", [catalogue, external])?;
        let id: i64 = tx.query_row("SELECT id FROM recordings WHERE catalogue=?1 AND catalogue_id=?2",
            params![catalogue, external], |r| r.get(0))?;
        if correction == Some(0) {
            tx.execute("DELETE FROM recording_matches WHERE recording_id=?1", [id])?;
        }
        let manual = correction.is_some_and(|n| n > 0);
        let selected = if manual { correction } else { suggested };
        tx.execute("INSERT INTO recording_matches(recording_id,track_id,manual,confidence,checked_at)
                    VALUES(?1,?2,?3,?4,?5) ON CONFLICT(recording_id) DO UPDATE SET
                    track_id=excluded.track_id, manual=excluded.manual, confidence=excluded.confidence,
                    checked_at=excluded.checked_at WHERE excluded.manual OR recording_matches.manual=0",
            params![id, selected, manual, if manual {100} else if selected.is_some() {90} else {0}, now_epoch()])?;
        let (track, pinned) = tx.query_row("SELECT track_id,manual FROM recording_matches WHERE recording_id=?1",
            [id], |r| Ok((r.get(0)?,r.get(1)?)))?;
        let canonical: Option<i64> = tx.query_row("SELECT canonical_id FROM recording_sources WHERE track_id=?1",
            [track], |r| r.get(0)).optional()?;
        tx.commit()?;
        Ok((canonical.unwrap_or(id),track,pinned))
    }

    pub fn local_isrc(&self, track: i64) -> AppResult<Option<String>> {
        let conn = self.conn.lock().unwrap();
        Ok(conn.query_row("SELECT isrc FROM recording_sources WHERE track_id=?1",
            [track], |row| row.get::<_,Option<String>>(0)).optional()?.flatten())
    }

    pub fn local_recording_source(&self, track: &Track) -> AppResult<Option<String>> {
        let usable = |path: &str| Path::new(path).is_file() && self.is_local_path_authorized(path);
        if track.source_kind == "local" && usable(&track.file_path) {
            return Ok(Some(track.file_path.clone()));
        }
        let paths = {
            let conn = self.conn.lock().unwrap();
            let mut stmt = conn.prepare(
                "SELECT t.file_path FROM recording_sources a
                 JOIN recording_sources b ON a.canonical_id=b.canonical_id
                 JOIN tracks t ON t.id=b.track_id
                 WHERE a.track_id=?1 AND b.track_id<>a.track_id AND t.source_kind='local'
                 AND a.title=b.title AND a.artist=b.artist AND a.duration_ms>0 AND b.duration_ms>0
                 AND abs(a.duration_ms-b.duration_ms)<=3000
                 ORDER BY t.sample_rate DESC,t.bitrate DESC,t.id")?;
            let rows = stmt.query_map([track.id], |row| row.get::<_,String>(0))?;
            rows.collect::<Result<Vec<_>,_>>()?
        };
        Ok(paths.into_iter().find(|path| usable(path)))
    }

    pub fn catalogue_recordings(&self, tracks: Vec<Track>) -> AppResult<Vec<Track>> {
        let conn = self.conn.lock().unwrap();
        let mut statement = conn.prepare("SELECT canonical_id,artist,title,duration_ms FROM recording_sources WHERE track_id=?1")?;
        let mut seen = std::collections::HashSet::new();
        let mut results = Vec::new();
        for track in tracks {
            let id = statement.query_row([track.id], |r| Ok((r.get::<_,i64>(0)?, r.get::<_,String>(1)?,
                r.get::<_,String>(2)?, r.get::<_,i64>(3)? / 1000))).optional()?;
            if id.is_none_or(|key| seen.insert(key)) {
                results.push(track);
            }
        }
        Ok(results)
    }

    pub fn get_track(&self, id: i64) -> AppResult<Option<Track>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!("SELECT {} FROM tracks WHERE id = ?1", Self::TRACK_COLS);
        Ok(conn
            .query_row(&sql, params![id], Self::map_track)
            .optional()?)
    }

    pub fn search_tracks(&self, query: &str, limit: usize) -> AppResult<Vec<Track>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return self.list_tracks(limit, 0);
        }
        // Escape FTS5 special characters and append prefix wildcard
        let sanitized: String = trimmed
            .split_whitespace()
            .map(|w| {
                let clean: String = w
                    .chars()
                    .filter(|c| {
                        !c.is_whitespace()
                            && !c.is_control()
                            && !matches!(
                                c,
                                '"' | '*' | '(' | ')' | ':' | '^' | '-' | '+' | '\'' | '\\'
                            )
                    })
                    .collect();
                if clean.is_empty() {
                    String::new()
                } else {
                    format!("{clean}*")
                }
            })
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");

        if sanitized.is_empty() {
            return Ok(Vec::new());
        }

        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT t.{} FROM tracks t
             JOIN tracks_fts f ON t.id = f.rowid
             WHERE tracks_fts MATCH ?1
             ORDER BY bm25(tracks_fts)
             LIMIT ?2",
            Self::TRACK_COLS.replace(", ", ", t.")
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![sanitized, limit as i64], Self::map_track)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_albums(&self) -> AppResult<Vec<AlbumSummary>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT album, COALESCE(album_artist, artist) AS grp_artist, MAX(year), COUNT(*), SUM(duration_ms), MAX(artwork_path)
             FROM tracks
             GROUP BY album, grp_artist
             ORDER BY album",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(AlbumSummary {
                album: r.get(0)?,
                artist: r.get(1)?,
                year: r.get(2)?,
                track_count: r.get(3)?,
                duration_ms: r.get(4)?,
                artwork_path: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_artists(&self) -> AppResult<Vec<ArtistSummary>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT artist, COUNT(DISTINCT album), COUNT(*), MAX(artwork_path)
             FROM tracks
             GROUP BY artist
             ORDER BY artist",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ArtistSummary {
                artist: r.get(0)?,
                album_count: r.get(1)?,
                track_count: r.get(2)?,
                artwork_path: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_liked_tracks(&self) -> AppResult<Vec<Track>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT {} FROM tracks WHERE liked = 1 ORDER BY added_at DESC",
            Self::TRACK_COLS
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], Self::map_track)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn toggle_like(&self, track_id: i64) -> AppResult<bool> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE tracks SET liked = CASE WHEN liked = 1 THEN 0 ELSE 1 END WHERE id = ?1",
            params![track_id],
        )?;
        let liked: i64 = conn.query_row(
            "SELECT liked FROM tracks WHERE id = ?1",
            params![track_id],
            |r| r.get(0),
        )?;
        Ok(liked != 0)
    }

    pub fn record_play(&self, track_id: i64) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE tracks SET play_count = play_count + 1 WHERE id = ?1",
            params![track_id],
        )?;
        conn.execute(
            "INSERT INTO play_history(track_id, played_at) VALUES (?1, ?2)",
            params![track_id, now_epoch()],
        )?;
        Ok(())
    }

    pub fn list_recently_played(&self, limit: usize) -> AppResult<Vec<Track>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT t.{} FROM tracks t
             JOIN (
                SELECT track_id, MAX(played_at) AS last_played
                FROM play_history
                GROUP BY track_id
             ) h ON t.id = h.track_id
             ORDER BY h.last_played DESC
             LIMIT ?1",
            Self::TRACK_COLS.replace(", ", ", t.")
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit as i64], Self::map_track)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn create_playlist(&self, name: &str, description: Option<&str>) -> AppResult<Playlist> {
        let conn = self.conn.lock().unwrap();
        let created = now_epoch();
        conn.execute(
            "INSERT INTO playlists(name, description, created_at) VALUES (?1, ?2, ?3)",
            params![name.trim(), description, created],
        )?;
        let id = conn.last_insert_rowid();
        Ok(Playlist {
            id,
            name: name.trim().to_string(),
            description: description.map(|s| s.to_string()),
            track_count: 0,
            created_at: created,
        })
    }

    pub fn list_playlists(&self) -> AppResult<Vec<Playlist>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT p.id, p.name, p.description, COUNT(pt.track_id), p.created_at
             FROM playlists p
             LEFT JOIN playlist_tracks pt ON p.id = pt.playlist_id
             GROUP BY p.id
             ORDER BY p.created_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Playlist {
                id: r.get(0)?,
                name: r.get(1)?,
                description: r.get(2)?,
                track_count: r.get(3)?,
                created_at: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn add_track_to_playlist(&self, playlist_id: i64, track_id: i64) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        let next_pos: i64 = conn.query_row(
            "SELECT COALESCE(MAX(position), 0) + 1 FROM playlist_tracks WHERE playlist_id = ?1",
            params![playlist_id],
            |r| r.get(0),
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO playlist_tracks(playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
            params![playlist_id, track_id, next_pos],
        )?;
        Ok(())
    }

    pub fn remove_track_from_playlist(&self, playlist_id: i64, track_id: i64) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM playlist_tracks WHERE playlist_id = ?1 AND track_id = ?2",
            params![playlist_id, track_id],
        )?;
        Ok(())
    }

    pub fn list_playlist_tracks(&self, playlist_id: i64) -> AppResult<Vec<Track>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT t.{} FROM tracks t
             JOIN playlist_tracks pt ON t.id = pt.track_id
             WHERE pt.playlist_id = ?1
             ORDER BY pt.position ASC",
            Self::TRACK_COLS.replace(", ", ", t.")
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![playlist_id], Self::map_track)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn delete_playlist(&self, playlist_id: i64) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM playlists WHERE id = ?1", params![playlist_id])?;
        Ok(())
    }

    pub fn record_skip(&self, track_id: i64) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE tracks SET skip_count = skip_count + 1 WHERE id = ?1",
            params![track_id],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> AppResult<Option<String>> {
        let conn = self.conn.lock().unwrap();
        Ok(conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn save_search_history(&self, query: &str) -> AppResult<()> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(());
        }
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO search_history(query, searched_at) VALUES (?1, ?2)
             ON CONFLICT(query) DO UPDATE SET searched_at = excluded.searched_at",
            params![trimmed, now_epoch()],
        )?;
        Ok(())
    }

    pub fn list_search_history(&self, limit: usize) -> AppResult<Vec<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT query FROM search_history ORDER BY searched_at DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit as i64], |r| r.get(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn get_cached_lyrics(
        &self,
        key: &str,
    ) -> AppResult<Option<(Option<String>, Option<String>, String)>> {
        let conn = self.conn.lock().unwrap();
        Ok(conn
            .query_row(
                "SELECT synced_lrc, plain_text, provider FROM lyrics_cache WHERE cache_key = ?1",
                params![key],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?)
    }

    pub fn put_cached_lyrics(
        &self,
        key: &str,
        synced_lrc: Option<&str>,
        plain_text: Option<&str>,
        provider: &str,
    ) -> AppResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO lyrics_cache(cache_key, synced_lrc, plain_text, provider, fetched_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(cache_key) DO UPDATE SET
                synced_lrc = excluded.synced_lrc,
                plain_text = excluded.plain_text,
                provider = excluded.provider,
                fetched_at = excluded.fetched_at",
            params![key, synced_lrc, plain_text, provider, now_epoch()],
        )?;
        Ok(())
    }

    pub fn list_tracks_with_affinity(&self, limit: usize) -> AppResult<Vec<(Track, i64)>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT {}, skip_count FROM tracks ORDER BY play_count DESC, added_at DESC LIMIT ?1",
            Self::TRACK_COLS
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            let t = Self::map_track(r)?;
            let skips: i64 = r.get(22)?;
            Ok((t, skips))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_recently_added(&self, limit: usize) -> AppResult<Vec<Track>> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "SELECT {} FROM tracks ORDER BY added_at DESC LIMIT ?1",
            Self::TRACK_COLS
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit as i64], Self::map_track)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn prune_missing_local_files(&self) -> AppResult<usize> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT id, file_path FROM tracks WHERE source_kind = 'local'")?;
        let pairs: Vec<(i64, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);
        let mut removed = 0usize;
        for (id, path) in pairs {
            if !Path::new(&path).exists() {
                conn.execute("DELETE FROM tracks WHERE id = ?1", params![id])?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    pub fn export_playlist_m3u8(&self, playlist_id: i64) -> AppResult<String> {
        let tracks = self.list_playlist_tracks(playlist_id)?;
        let mut out = String::from("#EXTM3U\n");
        for t in tracks {
            let secs = t.duration_ms / 1000;
            out.push_str(&format!(
                "#EXTINF:{secs},{} - {}\n{}\n",
                t.artist, t.title, t.file_path
            ));
        }
        Ok(out)
    }

    pub fn get_listening_stats(&self) -> AppResult<ListeningStats> {
        let conn = self.conn.lock().unwrap();
        let (total_plays, total_listening_ms, liked_count, library_tracks): (i64, i64, i64, i64) =
            conn.query_row(
                "SELECT COALESCE(SUM(play_count), 0),
                        COALESCE(SUM(play_count * duration_ms), 0),
                        COALESCE(SUM(CASE WHEN liked = 1 THEN 1 ELSE 0 END), 0),
                        COUNT(*)
                 FROM tracks",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;

        let mut art_stmt = conn.prepare(
            "SELECT artist, SUM(play_count) AS plays FROM tracks
             WHERE play_count > 0 GROUP BY artist ORDER BY plays DESC LIMIT 5",
        )?;
        let top_artists: Vec<(String, i64)> = art_stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut gen_stmt = conn.prepare(
            "SELECT genre, SUM(play_count) AS plays FROM tracks
             WHERE play_count > 0 AND genre IS NOT NULL AND genre != ''
             GROUP BY genre ORDER BY plays DESC LIMIT 5",
        )?;
        let top_genres: Vec<(String, i64)> = gen_stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;

        let sql = format!(
            "SELECT {} FROM tracks WHERE play_count > 0 ORDER BY play_count DESC LIMIT 10",
            Self::TRACK_COLS
        );
        let mut tr_stmt = conn.prepare(&sql)?;
        let top_tracks: Vec<Track> = tr_stmt
            .query_map([], Self::map_track)?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(ListeningStats {
            total_plays,
            total_listening_ms,
            liked_count,
            library_tracks,
            top_artists,
            top_genres,
            top_tracks,
        })
    }

    /// Verifies that a local file path is either indexed in `tracks` or resides inside a `watched_folders` root.
    pub fn is_local_path_authorized(&self, file_path: &str) -> bool {
        let p = Path::new(file_path);
        if p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return false;
        }
        let Ok(canon_p) = std::fs::canonicalize(p) else {
            return false;
        };
        let conn = self.conn.lock().unwrap();
        let indexed: Option<i64> = conn
            .query_row(
                "SELECT id FROM tracks WHERE file_path = ?1 AND source_kind = 'local' LIMIT 1",
                params![file_path],
                |r| r.get(0),
            )
            .optional()
            .unwrap_or(None);
        if indexed.is_some() {
            return true;
        }
        if let Ok(mut stmt) = conn.prepare("SELECT path FROM watched_folders") {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
                for folder in rows.flatten() {
                    if let Ok(canon_dir) = std::fs::canonicalize(&folder) {
                        if canon_p.starts_with(&canon_dir) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_meta(hash: &str, title: &str) -> ExtractedMetadata {
        ExtractedMetadata {
            title: title.into(),
            artist: "Test Artist".into(),
            album: "Test Album".into(),
            album_artist: None,
            genre: Some("Electronic".into()),
            year: Some(2025),
            track_number: Some(1),
            disc_number: Some(1),
            duration_ms: 180_000,
            sample_rate: Some(44_100),
            bitrate: Some(320),
            codec: Some("FLAC".into()),
            artwork_path: None,
            isrc: None,
            file_hash: hash.into(),
        }
    }

    #[test]
    fn canonical_identity_distinguishes_versions_and_respects_isrc() {
        let db = Database::open_in_memory().unwrap();
        for (i, (album, duration, code)) in [
            ("One", 180000, None), ("One", 180001, None),
            ("Two", 180000, None), ("One", 200000, None),
            ("Three", 180000, Some("US-ABC-24-12345")),
            ("Four", 180000, Some("usabc2412345")),
        ].into_iter().enumerate() {
            let mut meta = sample_meta(&format!("fixture{i}"), "Signal");
            meta.album = album.into();
            meta.duration_ms = duration;
            meta.isrc = code.map(str::to_owned);
            db.upsert_local_track(&format!("fixture{i}.wav"), &meta, 1).unwrap();
        }
        let conn = db.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT canonical_id FROM recording_sources ORDER BY track_id").unwrap();
        let ids = stmt.query_map([], |r| r.get::<_,i64>(0)).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
        assert_eq!(ids.len(), 6);
        assert_eq!(ids[0], ids[1]);
        assert_ne!(ids[0], ids[2]);
        assert_ne!(ids[0], ids[3]);
        assert_eq!(ids[4], ids[5]);
    }

    #[test]
    fn recording_fallback_uses_only_an_indexed_copy_of_the_same_version() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open_in_memory().unwrap();
        let mut indexed = Vec::new();
        for (i, title) in ["Signal", "Signal (Live)", "Signal"].into_iter().enumerate() {
            let mut meta = sample_meta(&format!("test-{i}"),title);
            meta.isrc = Some("USABC2412345".into());
            let file = dir.path().join(format!("source-{i}.wav"));
            if i != 0 { std::fs::write(&file, b"test file").unwrap(); }
            db.upsert_local_track(file.to_str().unwrap(), &meta, 1).unwrap();
            indexed.push(file);
        }
        let tracks = db.list_tracks(10,0).unwrap();
        assert_eq!(db.catalogue_recordings(tracks.clone()).unwrap().len(), 2);
        let missing = tracks.iter().find(|t| t.file_path == indexed[0].to_string_lossy()).unwrap();
        assert_eq!(db.local_recording_source(missing).unwrap().as_deref(), indexed[2].to_str());
    }

    #[test]
    fn migration_is_idempotent() {
        let db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();
        db.migrate().unwrap();
        assert_eq!(db.list_tracks(10, 0).unwrap().len(), 0);
    }

    #[test]
    fn upsert_deduplicates_identical_hash() {
        let db = Database::open_in_memory().unwrap();
        let meta = sample_meta("abc123", "Track One");
        assert_eq!(
            db.upsert_local_track("C:\\music\\1.flac", &meta, 100)
                .unwrap(),
            (true, false, false)
        );
        assert_eq!(
            db.upsert_local_track("C:\\music\\copy.flac", &meta, 100)
                .unwrap(),
            (false, false, true)
        );
        assert_eq!(db.list_tracks(10, 0).unwrap().len(), 1);
    }

    #[test]
    fn fts5_search_and_playlist_crud() {
        let db = Database::open_in_memory().unwrap();
        db.upsert_local_track(
            "C:\\music\\a.flac",
            &sample_meta("h1", "Midnight Horizon"),
            100,
        )
        .unwrap();
        db.upsert_local_track("C:\\music\\b.flac", &sample_meta("h2", "Solar Drift"), 100)
            .unwrap();

        let hits = db.search_tracks("Mid", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Midnight Horizon");

        let pl = db.create_playlist("Chill Mix", Some("Late night")).unwrap();
        db.add_track_to_playlist(pl.id, hits[0].id).unwrap();
        assert_eq!(db.list_playlist_tracks(pl.id).unwrap().len(), 1);

        db.toggle_like(hits[0].id).unwrap();
        assert_eq!(db.list_liked_tracks().unwrap().len(), 1);
    }

    #[test]
    fn upsert_remote_track_preserves_likes_and_playlists() {
        use crate::models::{RemoteTrackResult, SourceKind};
        let db = Database::open_in_memory().unwrap();
        let rt = RemoteTrackResult {
            source_kind: SourceKind::InternetArchive,
            external_id: "gd1977-05-08".into(),
            title: "Morning Dew".into(),
            artist: "Grateful Dead".into(),
            album: Some("Archive Audio".into()),
            duration_ms: 600_000,
            artwork_url: None,
            stream_url: "ia://gd1977-05-08".into(),
            genre: Some("Public Domain".into()),
            is_streamable: true,
            availability: Some("full_track".into()),
            is_exact_recording: false,
            playback_kind: Some("on_demand".into()),
            rights_basis: Some("CC BY 4.0".into()),
            provenance_url: Some("https://archive.org/details/gd1977-05-08".into()),
        };
        let saved = db.upsert_remote_track(&rt).unwrap();
        assert!(saved.id > 0);
        assert_eq!(saved.file_path, "remote://internet_archive/gd1977-05-08");
        db.toggle_like(saved.id).unwrap();
        let pl = db.create_playlist("Online Favs", None).unwrap();
        db.add_track_to_playlist(pl.id, saved.id).unwrap();
        db.record_play(saved.id).unwrap();

        // Re-upserting must return the same persistent ID and preserve liked/playlist/play_count
        let saved2 = db.upsert_remote_track(&rt).unwrap();
        assert_eq!(saved2.id, saved.id);
        assert!(saved2.liked);
        assert_eq!(saved2.play_count, 1);
        assert_eq!(db.list_playlist_tracks(pl.id).unwrap().len(), 1);
    }
}
