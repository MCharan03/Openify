# PulseWave

PulseWave is an independent Windows desktop music player built with Tauri v2, Rust, React, TypeScript and SQLite/FTS5. It supports indexed local libraries and several optional remote discovery or personal-server sources. Remote metadata does not imply that a track is authorized or playable; availability depends on the source, the recording and configured access.

## Current capabilities

- Native playback for indexed local audio, progressive remote streaming and a persistent playback queue.
- Library scanning and search, playlists, likes, history, lyrics, EQ, radio, recommendations and Windows player integration.
- Source adapters for Audius, Jamendo (configured client ID), Internet Archive, Wikimedia Commons, Radio Browser, OpenSubsonic/Navidrome and Jellyfin. ListenBrainz and MusicBrainz provide recommendation and metadata features. SoundCloud is not enabled by default.
- Burgundy Rose Soft Light Dynamic Glass appearance, with light, dark and AMOLED choices.

These adapters have different permissions and capabilities. Radio Browser is live radio, not on-demand music. Personal servers require the owner's server and credentials. Jamendo requires a client ID. Search results can be metadata-only or unavailable. PulseWave does not unlock paid catalogs or bypass provider restrictions.

## Development

Use the locked dependencies already present in the checkout. The following commands do not require installing dependencies when caches are populated:

```powershell
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline
npm run tauri dev
```

For project decisions, provider limits, release gates and current verified evidence, see [CODEX_START.md](CODEX_START.md), [PULSEWAVE_DESIGN.md](PULSEWAVE_DESIGN.md), and [docs/PHASE_7_BASELINE.md](docs/PHASE_7_BASELINE.md).
## YouTube key on Windows

Open Settings → Services → YouTube Data API → Add key. Enter the YouTube Data API v3 key in the Windows password field. Each save or validation makes one search request to Google. A failed check preserves the previous credential. Replace key opens a fresh prompt. Remove key requires confirmation.

PulseWave reads the current Windows user's generic credential `PulseWave/YouTube/DataAPI/v1` on this computer first. Other processes running as that user may also access generic credentials. When the entry is absent, Rust checks `YouTube_Data_API_key` then `PULSEWAVE_YOUTUBE_API_KEY`. Removal affects only the saved Windows entry. Keep environment values outside source files, frontend configuration and build scripts.
