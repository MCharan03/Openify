# PulseWave — Independent Ad-Free Desktop Music Player

PulseWave is an independent, clean-room desktop music player built with **Tauri v2**, **Rust**, **React 18**, **TypeScript**, **Tailwind CSS**, and **SQLite + FTS5**. It is designed for local audio libraries (`.mp3`, `.flac`, `.wav`, `.ogg`, `.m4a`, `.aac`) and authorized open streaming sources (starting with the public Audius v1 API).

> [!NOTE]
> PulseWave is 100% independent of Spotify: it uses no Spotify proprietary assets, source code, or private APIs, and does not bypass any DRM or subscription restrictions.

## Key Features (Phase 1)
- **Native Rust Audio Engine**: `symphonia` decoding + `cpal` (WASAPI) output + `ringbuf` lock-free ring buffer on a dedicated non-blocking audio thread.
- **Local Library & FTS5 Search**: Recursive folder scanning (`walkdir`), ID3/Vorbis/FLAC/MP4 tag & artwork extraction (`lofty`), SHA-256 duplicate detection, and instant SQLite FTS5 search.
- **Modern Dark UI**: Collapsible sidebar, Home dashboard, Global Search (Local + Audius Public), Library (Tracks/Albums/Artists), Recently Played, Liked Songs, Playlists, Settings, Queue Drawer, and persistent Player Bar.
- **Unified `MusicSource` Abstraction**: Decouples playback and search from individual providers (`LocalSource`, `AudiusSource`, ready for OpenSubsonic/Jellyfin/Internet Archive in Phase 3).

## Quick Launch Commands

```powershell
# 1. Install frontend dependencies
npm install

# 2. Run frontend unit tests & production build
npm test
npm run build

# 3. Run Rust unit tests (requires Rust MSVC toolchain)
cargo test --manifest-path src-tauri/Cargo.toml

# 4. Launch Tauri desktop app in development mode
npm run tauri dev
```
