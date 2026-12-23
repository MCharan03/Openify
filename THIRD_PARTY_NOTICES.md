# Third-Party Software Notices — PulseWave 1.0.0-rc.1

PulseWave is an independent desktop music player built with Rust, Tauri v2, React, TypeScript, and open-source libraries. Full machine-readable package inventory (556 Rust crates, 271 npm packages) is provided in `SBOM.json`.

## Core Rust & Audio Dependencies

| Component | Version | License | Purpose |
| --- | --- | --- | --- |
| `tauri` | 2.10.3 | Apache-2.0 OR MIT | Desktop application shell, IPC, tray, window lifecycle |
| `symphonia` | 0.5.5 | MPL-2.0 | Audio container/codec demuxing & decoding (MP3, FLAC, WAV, OGG, AAC) |
| `cpal` | 0.17.3 | Apache-2.0 | Cross-platform / WASAPI audio output stream |
| `rubato` | 1.0.1 | MIT | High-quality sample-rate conversion |
| `ringbuf` | 0.4.8 | MIT OR Apache-2.0 | Lock-free SPSC ring buffer for real-time audio callbacks |
| `lofty` | 0.24.0 | MIT OR Apache-2.0 | Audio metadata & embedded artwork extraction/editing |
| `rusqlite` | 0.39.0 | MIT | Bundled SQLite + FTS5 persistence |
| `reqwest` | 0.13.2 | MIT OR Apache-2.0 | Asynchronous HTTP client (rustls TLS) |
| `souvlaki` | 0.8.3 | MIT | Windows System Media Transport Controls (SMTC) |
| `notify` | 8.2.0 | CC0-1.0 | Filesystem watcher for local music folders |
| `tokio` | 1.50.0 | MIT | Async runtime |

## Core Frontend Dependencies

| Component | Version | License | Purpose |
| --- | --- | --- | --- |
| `react` / `react-dom` | 19.2.4 | MIT | UI rendering |
| `lucide-react` | 0.577.0 | ISC | Vector iconography |
| `tailwindcss` | 4.2.1 | MIT | Utility-first styling |
| `vite` | 6.4.1 | MIT | Frontend bundler (build-time) |
| `vitest` | 3.2.4 | MIT | Unit test runner (dev-only) |

## External Data & Audio Providers (Runtime APIs)

- **Audius API**: Public decentralized streaming & discovery API (`https://api.audius.co`), accessed read-only in accordance with provider terms.
- **Radio Browser**: Community-maintained public radio station directory (`https://all.api.radio-browser.info`).
- **LRCLIB**: Open synced/plain lyrics service (`https://lrclib.net`).
- **MusicBrainz & Cover Art Archive**: Open music encyclopedia metadata (`https://musicbrainz.org`, `https://coverartarchive.org`).
- **Navidrome / OpenSubsonic, Jellyfin, Internet Archive**: Optional user-configured or public-domain adapters.
