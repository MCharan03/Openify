# Clean-Room Reimplementation Plan: Independent Ad-Free Music Player

> [!NOTE]
> **Clean-Room & Legal Boundary**: This plan proposes a completely independent, open-architecture desktop music player inspired by the modularity and UX strengths observed in Spotify's architecture. It uses **only** local audio files and authorized/open music sources (e.g., user-hosted Subsonic/Navidrome/Jellyfin servers, Internet Archive, or authorized OAuth APIs) and contains **no** DRM circumvention, ad-blocking hacks, or proprietary Spotify protocol code.

---

## 1. Architectural Lessons Learned from Discovery

1. **Decouple UI from Audio/Storage**: Spotify's separation of its React UI (`xpui.spa`) from its native audio/storage engine (`Spotify.dll`) via a typed message bridge (`sp://esperanto/`) keeps UI rendering smooth while native code handles low-latency audio I/O and indexing.
2. **Avoid Heavy Multi-Process Bloat Where Possible**: Running full Chromium (`libcef.dll` ~280 MB + 7 processes = ~570 MB RAM) is heavy for a local/personal player. Using **Tauri v2** (Rust backend + OS-native WebView2 on Windows) cuts binary size by ~95% and memory usage by ~60–75% while retaining a modern React/TypeScript UI.
3. **Structured Local Indexing**: Using an embedded database (SQLite/FTS5 or LMDB) for library metadata and `symphonia` / `rodio` / `cpal` (WASAPI) for native gapless audio playback gives instant search and audiophile-grade output.

---

## 2. Proposed Technology Stack

| Layer | Recommended Technology | Rationale |
| :--- | :--- | :--- |
| **Desktop Shell & IPC** | **Tauri v2** (Rust + Windows WebView2) | Native Windows WebView2 (already present on Windows 10/11), typed Tauri commands/events replacing `sp://esperanto/`, minimal RAM footprint. |
| **Audio Engine (Backend)** | **Rust**: `cpal` (WASAPI) + `symphonia` (FLAC, MP3, Ogg Vorbis, AAC, WAV, Opus) + `rubato` (resampling) | Pure-Rust, zero-copy decoding, native WASAPI shared/exclusive mode, gapless playback, ReplayGain loudness normalization, and FFT spectrum/EQ. |
| **Local Metadata & Search** | **SQLite** (`rusqlite` + FTS5) + `lofty` (ID3/Vorbis/FLAC tag & cover art extraction) | Fast full-text search across 100k+ tracks, playlists, and play history without external dependencies. |
| **Authorized Remote Sources** | Pluggable `MusicSource` trait (REST/HTTPS via `reqwest`): **Subsonic/OpenSubsonic (Navidrome)**, **Jellyfin**, **Internet Archive** | Clean, authorized streaming from user-owned libraries or public-domain catalogs. |
| **Frontend UI** | **React 18 + TypeScript + Vite + Tailwind CSS + TanStack Query** | Matches the ergonomic SPA/query-caching model observed in XPUI without Webpack/CEF overhead. |
| **OS Integration** | `souvlaki` (Windows SMTC media keys & flyout) + `rfd` (native folder picker) | Native Windows media controls, lock-screen metadata, and tray/mini-player support. |

---

## 3. Target System Architecture

```mermaid
flowchart LR
    subgraph Frontend["WebView2 UI (React 18 + TypeScript + TanStack Query)"]
        Views["Home / Search / Library / Playlist / Settings"]
        PlayerBar["Now Playing Bar & Queue"]
        MiniPiP["Document PiP / Compact Mini-Player"]
    end

    subgraph IPC["Tauri IPC Bridge (Commands & Event Streams)"]
        Cmds["Invoke: play, pause, seek, search, scan_library, eq_set"]
        Events["Events: playback_tick, track_changed, scan_progress"]
    end

    subgraph RustCore["Rust Native Core"]
        Audio["Audio Engine (symphonia + rubato + biquad EQ + cpal/WASAPI)"]
        Indexer["Library Scanner (lofty + walkdir)"]
        DB["SQLite + FTS5 (Tracks, Albums, Artists, Playlists, Stats)"]
        Sources["Source Adapters (LocalFS, OpenSubsonic, Jellyfin)"]
        SMTC["Windows SMTC & Tray Controller"]
    end

    Views <--> IPC
    PlayerBar <--> IPC
    MiniPiP <--> IPC
    IPC <--> Audio
    IPC <--> DB
    Indexer --> DB
    Sources --> Audio
    Audio --> SMTC
```

---

## 4. Phased Implementation Roadmap

### Phase 1: Core Local Player & Audio Engine (MVP)
* Scaffold Tauri v2 + React/TypeScript/Tailwind workspace.
* Implement Rust audio thread (`symphonia` + `cpal` WASAPI) with play/pause/seek, gapless queue transitions, and volume control.
* Implement `lofty` + SQLite FTS5 folder scanner for local `.flac`, `.mp3`, `.ogg`, `.m4a`, `.wav` files with embedded album art caching.
* Build core UI: Sidebar (Your Library), Track List, Now Playing Bar, and basic Search.

### Phase 2: Playlists, DSP & Windows Integration
* Add playlist CRUD (create, reorder, export/import `.m3u8`).
* Implement ReplayGain loudness normalization, crossfade, and 10-band parametric EQ (`biquad` / `rustfft`).
* Integrate Windows SMTC (`souvlaki`) for hardware media keys and Windows 11 media flyout.
* Add compact Always-on-Top Mini-Player mode.

### Phase 3: Authorized Remote Sources & Rich Features
* Implement `MusicSource` adapter for **OpenSubsonic / Navidrome** and **Jellyfin** (user-supplied server URL + API token).
* Add local synced lyrics support (`.lrc` sidecar files and embedded `USLT`/`SYLT` tags).
* Add local listening statistics ("Sound Capsule"-style local play counts, top artists/genres, completely private on-device).
