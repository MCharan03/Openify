# Phase 0 — Implementation Roadmap

> [!IMPORTANT]
> **Approval Gate**: Implementation has **not** started. This roadmap will begin only after you review and approve the architecture and music source strategy in Documents `06`–`09`.

---

## Phase 1: Toolchain Setup & Core Local Player (MVP)
**Goal**: Working Windows desktop player with local folder scanning, gapless WASAPI playback, instant search, and Spotify-inspired 3-pane UI.
1. **Environment Setup**: Install `rustup` (stable MSVC toolchain) + Tauri v2 CLI; scaffold `src-tauri` + React 18 / TypeScript / Vite / Tailwind CSS workspace.
2. **Database & Scanner**: Implement SQLite + FTS5 schema and `walkdir` + `lofty` parallel scanner with cover-art disk caching.
3. **Audio Engine**: Implement `symphonia` + `rubato` + `ringbuf` + `cpal` (WASAPI) playback thread with play/pause/seek/volume and gapless track transitions.
4. **Core UI**: Build Sidebar (Library + Playlists), Main View (Tracks/Albums/Artists), Instant Search bar, and Now Playing bar.
5. **Verification**: Automated Rust unit tests for scanner/FTS5/gapless ring buffer; manual playback test across FLAC, MP3, Ogg Vorbis, and WAV.

## Phase 2: Playlists, DSP, Lyrics & Windows Integration
**Goal**: Daily-driver polish, audio DSP, lyrics, and native Windows OS integration.
1. **Playlists & Queue**: Drag-and-drop queue, shuffle/repeat, playlist CRUD, and `.m3u8` import/export.
2. **DSP**: ReplayGain (`ebur128`) normalization, configurable crossfade (0–12s), and 10-band parametric EQ (`biquad`).
3. **Lyrics & Metadata**: Local `.lrc` / `USLT` tag parsing + throttled **LRCLIB** client (200–500 ms delay) + **MusicBrainz / Cover Art Archive** (<=1 req/s) enrichment queue.
4. **Windows OS**: `souvlaki` SMTC (media keys + lock-screen/volume flyout) and `TrayIconBuilder` close-to-tray lifecycle.
5. **Verification**: Measure active RAM (target <=160 MB) and tray-only RAM (target <=30 MB) via `Get-Process`.

## Phase 3: Authorized Remote & Free Streaming Sources
**Goal**: Seamless hybrid local + cloud/self-hosted streaming without ads or proprietary lock-in.
1. **Self-Hosted Adapters**: Implement `OpenSubsonic` (Navidrome) and `Jellyfin` adapters with Windows Credential Manager (`keyring`) token storage.
2. **Free Public Catalogues**: Implement `Internet Archive` (`etree` / `opensource_audio`) and `Audius` (`api.audius.co/v1`) browse, search, and HTTP stream adapters.
3. **Unified Search & Library**: Merge local and remote results cleanly with source badges.

## Phase 4: AI Recommendations, Mini-Player & Packaging
**Goal**: Intelligent discovery and release-ready Windows installer.
1. **Local Similarity Engine**: Metadata/tag/BPM vector similarity for "Play Similar" radio and Smart Mixes.
2. **Optional Cloud/LLM**: ListenBrainz collaborative-filtering integration and optional prompt-to-playlist generator over the local SQLite catalog.
3. **UX Polish**: Always-on-Top Mini-Player window, adaptive album-art accent theming, and MSI/NSIS installer build.
