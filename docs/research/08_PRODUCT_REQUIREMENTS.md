# Phase 0 — Product Requirements Document (PRD)

## 1. Product Vision & Scope

Build a fast, lightweight, ad-free Windows desktop music player inspired by the clean three-pane UX and responsiveness of Spotify, powered by a **Rust + Tauri v2** native core and **React + TypeScript** UI, playing **local audio files** and **authorized open/self-hosted music sources**.

---

## 2. Explicit Non-Goals & Compliance Boundaries

* **No Spotify Bypass**: Must NOT connect to Spotify private APIs (`spclient`, `apresolve`), intercept Spotify streams, suppress Spotify ads, or bypass DRM/Widevine.
* **No Unauthorized Scraping**: Must respect `User-Agent` and rate limits for MusicBrainz (1 req/s), LRCLIB (200–500 ms), and Audius (10 req/s).
* **No Account Lock-In**: Local playback and library indexing must work 100% offline without requiring any cloud account.

---

## 3. Functional Requirements

| ID | Category | Requirement | Priority |
| :--- | :--- | :--- | :---: |
| **FR-01** | **Local Library** | Watch user-selected folders, extract tags/cover art (`lofty`), and index into SQLite FTS5 automatically on startup and file changes. | P0 |
| **FR-02** | **Audio Playback** | Decode FLAC, MP3, Ogg Vorbis, WAV, ALAC, and AAC via `symphonia` and output via WASAPI (`cpal`) with play, pause, seek, volume, and mute. | P0 |
| **FR-03** | **Gapless & DSP** | Support true gapless playback (persistent WASAPI stream + pre-buffered next track), configurable crossfade (0–12s), ReplayGain normalization, and 10-band EQ. | P0 (Gapless) / P1 (EQ/Crossfade) |
| **FR-04** | **Queue & Playlists** | Persistent play queue (shuffle, repeat off/all/one, drag-and-drop reorder) and local playlist CRUD with `.m3u8` import/export. | P0 |
| **FR-05** | **Search** | Instant (<50 ms) local full-text search across tracks, albums, artists, and playlists via SQLite FTS5. | P0 |
| **FR-06** | **Windows OS Integration** | Integrate with Windows SMTC (`souvlaki`) for media keys and volume flyout, plus System Tray (`TrayIconBuilder`) with background playback when window is closed. | P0 |
| **FR-07** | **Lyrics & Artwork** | Display embedded/cached cover art (fallback to Cover Art Archive) and synced `.lrc` / LRCLIB lyrics with auto-scroll. | P1 |
| **FR-08** | **Authorized Remote Sources** | Connect to user-configured **OpenSubsonic/Navidrome** and **Jellyfin** servers, plus browse/stream **Internet Archive** and **Audius** free catalogues. | P1 / P2 |
| **FR-09** | **AI Recommendations** | Local similarity radio ("Play Similar") via metadata/tag/audio-feature vectors, optional ListenBrainz CF recommendations, and optional LLM prompt-to-playlist over local library. | P2 |
| **FR-10** | **Mini-Player & Themes** | Compact Always-on-Top Mini-Player mode and dark/adaptive album-art theming. | P2 |

---

## 4. Non-Functional Requirements

| ID | Metric | Target | Baseline Comparison (Observed Spotify) |
| :--- | :--- | :--- | :--- |
| **NFR-01** | **Active RAM Usage** | <= 160 MB Working Set (with UI open) | ~569 MB |
| **NFR-02** | **Tray / Background RAM** | <= 30 MB Working Set (WebView destroyed on close-to-tray) | ~50–191+ MB |
| **NFR-03** | **Cold Startup Time** | < 1.5 seconds to interactive UI | ~2–4 seconds |
| **NFR-04** | **Search Latency** | < 50 ms for 50,000+ local tracks (SQLite FTS5) | Network-dependent |
| **NFR-05** | **Audio Stability** | Zero underruns/clicks during track transitions or window minimize/close | Smooth WASAPI |
| **NFR-06** | **Licensing** | 100% permissive or compatible dependencies (MIT / Apache-2.0 / MPL-2.0); no GPL contamination | Proprietary |
