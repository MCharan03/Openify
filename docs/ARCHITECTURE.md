# PulseWave — System Architecture

## 1. Module Boundaries

The repository enforces strict separation between UI, IPC, core domain services, and OS integration:

| Layer | Location | Responsibility |
| :--- | :--- | :--- |
| **Frontend UI** | `src/components/`, `src/App.tsx` | React 18 dark-mode UI, views, skeletons, player bar, queue drawer |
| **Application Services** | `src/services/api.ts`, `src-tauri/src/commands.rs` | Typed Tauri `invoke` commands and `player://tick` event bridge |
| **Native Audio Engine** | `src-tauri/src/audio/mod.rs` | Dedicated `pulsewave-audio` thread (`symphonia` -> `ringbuf` -> `cpal` WASAPI) |
| **Playback State** | `src-tauri/src/playback/mod.rs` | Queue management, Fisher-Yates shuffle, repeat modes, auto-advance |
| **Music Source Providers** | `src-tauri/src/sources/mod.rs` | `MusicSource` async trait (`LocalSource`, `AudiusSource`) |
| **Database & Search** | `src-tauri/src/db/mod.rs` | SQLite WAL persistence, schema migrations, FTS5 full-text search |
| **Metadata & Indexer** | `src-tauri/src/metadata/mod.rs`, `src-tauri/src/indexer/mod.rs` | `lofty` tag/artwork extraction, fast SHA-256 deduplication, `walkdir` scanner |
| **OS Integration** | `src-tauri/src/lib.rs` | `TrayIconBuilder` system tray, close-to-tray lifecycle |

## 2. Deviations from Phase 0 Plan
- **Sample Rate Adaptation**: Phase 1 `audio/mod.rs` includes `rubato` in `Cargo.toml` and uses a lightweight linear sample-rate adapter in `push_adapted_samples` for initial bring-up; full `rubato` sinc resampling and `souvlaki` SMTC attachment will be wired once the Rust MSVC build is verified on the host.
- **No `notify` File Watcher Daemon Yet**: Phase 1 implements incremental `scan_music_folder` (skipping unchanged `modified_at` timestamps); live `notify` background watching is prepared in `Cargo.toml` for Phase 2.
