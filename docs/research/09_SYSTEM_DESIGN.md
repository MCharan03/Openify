# Phase 0 — System Design Document

## 1. Architecture Overview

The application uses a **two-tier clean-room architecture**:
1. **Rust Native Core (Tauri v2 Backend)**: Owns the persistent audio thread, WASAPI output stream, DSP pipeline, SQLite FTS5 database, filesystem watcher, HTTP source adapters, Windows SMTC, and System Tray.
2. **React 18 + TypeScript Frontend (OS WebView2)**: Stateless view layer communicating with Rust via typed Tauri `invoke` commands and `emit` event streams. When minimized/closed to tray, the WebView can be destroyed while the Rust core continues playback uninterrupted.

```mermaid
flowchart TB
    subgraph UI["WebView2 Frontend (React 18 + TypeScript + TanStack Query)"]
        Nav["Sidebar / Your Library"]
        SearchUI["Instant Search View"]
        MainView["Home / Album / Artist / Playlist / Lyrics"]
        NowPlaying["Now Playing Bar & 10-Band EQ"]
    end

    subgraph TauriIPC["Tauri v2 Typed IPC"]
        Cmds["Commands: play_track, seek, set_eq, scan_folders, search_library"]
        Evts["Events: player://tick, player://track-changed, library://scan-progress"]
    end

    subgraph RustBackend["Rust Native Core"]
        Engine["Audio Engine Thread (symphonia + rubato + biquad EQ + ringbuf -> cpal WASAPI)"]
        QueueMgr["Queue & Crossfade Controller"]
        Indexer["Library Scanner (walkdir + notify + lofty)"]
        DB["SQLite + FTS5 + Artwork Disk Cache"]
        Sources["MusicSource Trait (LocalFS, OpenSubsonic, Jellyfin, Audius, InternetArchive)"]
        OS["Windows SMTC (souvlaki) + TrayIconBuilder"]
    end

    UI <--> TauriIPC
    TauriIPC <--> Engine
    TauriIPC <--> QueueMgr
    TauriIPC <--> DB
    Indexer --> DB
    Sources --> Engine
    Engine --> OS
```

---

## 2. Audio Engine Pipeline (Gapless + Crossfade + EQ)

```mermaid
flowchart LR
    Src["Track A / Track B Source (File or HTTP Range Stream)"] --> Demux["Symphonia Demuxer (enable_gapless: true)"]
    Demux --> Dec["Symphonia Decoder (FLAC / MP3 / Vorbis / ALAC / WAV)"]
    Dec --> Resamp["Rubato Resampler (match WASAPI device rate)"]
    Resamp --> RG["ReplayGain / EBU R128 Gain"]
    RG --> EQ["10-Band Biquad Parametric EQ + Crossfade Mixer"]
    EQ --> RB["Lock-Free Ring Buffer (ringbuf)"]
    RB --> WASAPI["CPAL Persistent WASAPI Output Stream"]
```

* **Gapless Mechanism**: The `cpal` WASAPI stream remains open across track boundaries. When Track A has `< 2s` remaining, the decoder thread opens Track B, trims encoder delay/padding via Symphonia, and appends Track B's PCM frames directly into the `ringbuf` (or mixes them during crossfade).
* **Thread Isolation**: Audio decoding and WASAPI callbacks never acquire SQLite locks or perform network I/O on the audio callback thread.

---

## 3. Data Model (SQLite + FTS5)

* `sources (id, kind, name, base_url, config_json, enabled)`
* `artists (id, name, mbid, image_path)`
* `albums (id, title, artist_id, year, mbid, cover_hash)`
* `tracks (id, source_id, external_id, file_path, title, artist_id, album_id, track_no, disc_no, duration_ms, sample_rate, bitrate, codec, replaygain_db, play_count, last_played_at, added_at)`
* `tracks_fts` — `VIRTUAL TABLE USING fts5(title, artist_name, album_title, content=tracks)` for `< 50 ms` search.
* `playlists (id, name, description, is_smart, query_json, created_at)` & `playlist_tracks (playlist_id, track_id, position)`
* `lyrics_cache (track_id, synced_lrc, plain_text, provider, fetched_at)`

---

## 4. Extensible `MusicSource` Abstraction

```rust
#[async_trait]
pub trait MusicSource: Send + Sync {
    fn id(&self) -> &str;
    fn kind(&self) -> SourceKind; // Local, OpenSubsonic, Jellyfin, Audius, InternetArchive
    async fn search(&self, query: &str, limit: usize) -> Result<SearchResults, SourceError>;
    async fn get_stream(&self, track_id: &str) -> Result<AudioStreamInput, SourceError>;
}
```

* **LocalFS**: Returns `tokio::fs::File` / `std::fs::File` for direct `MediaSourceStream` reading.
* **Remote Sources**: Return an HTTP `reqwest` byte-range stream wrapped in a buffered `MediaSource` adapter for Symphonia.
* **Credential Security**: Any user-supplied server tokens (OpenSubsonic/Jellyfin/ListenBrainz) are stored in Windows Credential Manager (`keyring` crate), never in plaintext JSON.

---

## 5. Window Lifecycle & Tray Strategy

1. User clicks **Close (`X`)**: Intercept `tauri::WindowEvent::CloseRequested`, call `api.prevent_close()`, and **destroy** the WebView window (optional user setting: "Minimize to Tray" vs. "Exit").
2. **Rust Core Stays Alive**: Audio playback, queue advancement, `TrayIconBuilder` context menu (Play/Pause, Next, Previous, Show, Quit), and `souvlaki` SMTC remain active at **~10–25 MB RAM**.
3. User clicks **Tray Icon**: Recreate the main `WebviewWindow` and hydrate state from Rust via `invoke("get_player_state")`.
