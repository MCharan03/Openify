# Changelog

All notable changes to **PulseWave** are documented in this file.

## [1.0.0-rc.1] - 2026-12-13 (Phase 4 Release Candidate)

### Security & Hardening
- Added `Database::is_local_path_authorized` in `src-tauri/src/db/mod.rs` and enforced it in `PlaybackController::start_track` (`src-tauri/src/playback/mod.rs`) so `play_queue` cannot open arbitrary unindexed local filesystem paths or parent-directory traversal (`..`) targets.
- Verified `validate_artwork_path` (`src-tauri/src/commands.rs`) canonicalizes both the artwork cache root and requested path while rejecting `ParentDir` components.
- Verified `npm audit --audit-level=moderate` reports `0 vulnerabilities`.

### Audio Engine
- Replaced `Mutex<PlaybackStatus>` with lock-free `AtomicU8` (`get_status` / `set_status`) in `src-tauri/src/audio/mod.rs`.
- Wired `eq_cfg.mono` stereo-to-mono downmix and `eq_cfg.crossfade_ms` smooth fade-in transition envelope inside `push_processed_samples`.
- Maintained non-blocking `ringbuf` SPSC audio callbacks with 10-band EQ, Bass Boost, Preamp, Stereo Balance, Clipping Prevention, ReplayGain, and Rubato resampling.

### User Interface
- Added **Stereo Balance** slider, **Mono Downmix** checkbox, and **Fade-In Transition (ms)** slider to `src/components/EqPanel.tsx`.
- Added **+ Playlist** selector and **Remove from playlist** action to `src/components/TrackList.tsx`.
- Wired `addTrackToPlaylist`, `removeTrackFromPlaylist`, **Copy M3U8** (`exportPlaylistM3u8`), and **Prune Missing** (`pruneMissingFiles`) in `src/App.tsx`.

### Release Engineering & Verification
- Built release binary `pulsewave.exe` (`18.94 MB`, unsigned) and packaged `release/PulseWave-1.0.0-rc.1-win64/` with `install.ps1`, `uninstall.ps1`, `SBOM.json` (556 Rust crates, 271 npm packages), `THIRD_PARTY_NOTICES.md`, and `SHA256SUMS.txt`.
- Verified `cargo test --offline` (16/16 unit + 3/3 E2E), `cargo clippy --offline` (0 warnings), `npm test` (4/4 Vitest), `npm run build`, and 20-query multilingual catalogue check (Audius + Radio Browser).
- Designated `1.0.0-rc.1` because `cargo-audit` could not fetch the RustSec advisory DB inside the sandboxed proxy environment and 2-hour soak / hardware suspend / Bluetooth disconnect tests remain `NOT TESTED`.

## [0.3.0] - Phase 3
- Added progressive HTTP range streaming (`8 MiB` sliding ring buffer), Radio Browser regional radio, LRCLIB synced lyrics, MusicBrainz/Cover Art Archive metadata lookup, Windows SMTC (`souvlaki`), system tray, close-to-tray WebView lifecycle, folder watcher (`notify`), listening statistics, and AMOLED/Light/Dark themes.

## [0.2.0] - Phase 2
- Added Audius, Internet Archive, OpenSubsonic/Navidrome, and Jellyfin providers, 10-band EQ, local recommendation mixes, and FTS5 unified search.

## [0.1.0] - Phase 1
- Initial Tauri v2 + React + Symphonia + CPAL + SQLite FTS5 desktop music player.
