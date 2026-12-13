# Phase 0 — Technical & Legal Feasibility Review

> [!NOTE]
> **Pre-Implementation Gate**: No code or project scaffolding has been created. This document evaluates the technical, legal, and operational feasibility of building an independent, ad-free desktop music player inspired by the architectural strengths observed in Spotify Windows Desktop (`1.313.2972.0` / `1.3.13.2972`).

---

## 1. Executive Feasibility Verdict

**Verdict: FEASIBLE (High Confidence)** — provided the application operates strictly as a **local-first + authorized-source** player (Local Files + OpenSubsonic/Navidrome + Jellyfin + Internet Archive / Audius / Jamendo non-commercial) and does **not** attempt to wrap, restyle, or bypass Spotify DRM or free-tier advertisements.

### Host Toolchain Readiness (Observed)

| Dependency | Status on Host | Observed Version / Detail | Action Required |
| :--- | :--- | :--- | :--- |
| **WebView2 Runtime** | Installed | `158.0.4370.61` (HKLM EdgeUpdate registry) | None |
| **Node.js / npm** | Installed | `v22.23.1` / `10.9.8` (`C:\nvm4w\nodejs\`) | None |
| **Git** | Installed | `2.56.1.windows.2` | None |
| **Rust (`rustc` / `cargo`)** | Not Installed | `NOT_FOUND` on `PATH` | Install `rustup` + Visual Studio C++ Build Tools |

---

## 2. Desktop Framework Comparison

Comparing candidate architectures against the **observed Spotify Windows baseline** (`Spotify.dll` C++ + `libcef.dll` 280.69 MB, 8 processes, ~569 MB RAM):

| Criterion | **Tauri v2 (Rust + WebView2)** *(Recommended)* | Electron (Chromium + Node.js) | Qt 6 (C++ / QML) | Go + Fyne (e.g., Supersonic) |
| :--- | :--- | :--- | :--- | :--- |
| **Installer / Binary Size** | ~8–15 MB (uses OS WebView2) | ~120–180 MB (bundles Chromium) | ~30–60 MB | ~20–35 MB |
| **Active UI RAM (Window Open)** | ~80–150 MB (WebView2 + Rust core) | ~250–450 MB (compare Spotify: ~569 MB) | ~40–90 MB | ~50–100 MB |
| **Tray-Only Background RAM** | **~10–25 MB** (destroy WebView on hide) or **<80 MB** (WebView2 Low memory level) | ~150–250 MB | ~30–60 MB | ~30–50 MB |
| **Audio Engine Integration** | Native Rust (`symphonia` + `cpal` WASAPI) in-process, zero-copy | Requires native C++ N-API addon or external `mpv` IPC | GStreamer / VLC bindings | `libmpv` CGo bindings |
| **UI Velocity & Styling** | React 18 + TypeScript + Tailwind (matches XPUI ergonomics) | React + TypeScript | QML / C++ (slower iteration) | Fyne widgets (less Spotify-like) |
| **License Compatibility** | Dual **MIT / Apache-2.0** | MIT | LGPL-3.0 / GPL-3.0 | BSD-3-Clause |

---

## 3. Expected Resource Budget vs. Observed Spotify

| Metric | Observed Spotify (`1.3.13.2972`) | Projected Tauri v2 + Rust Player | Reduction / Notes |
| :--- | :--- | :--- | :--- |
| **Process Count** | 8 processes (`Spotify.exe` x7 + `SpotifyLauncher.exe`) | 1 Rust process + WebView2 helper processes (0 WebView2 processes when destroyed in tray mode) | Fewer background helpers |
| **Active RAM (Working Set)** | **~569.23 MB** (measured across 8 processes) | **~90–160 MB** (active UI) | **~70–80% lower** |
| **Background / Tray RAM** | ~50–191+ MB | **~10–25 MB** (WebView destroyed, Rust audio + SMTC active) | **~85–90% lower** |
| **Install Footprint** | >350 MB (`libcef.dll` alone is 280.69 MB) | **<25 MB** | **>90% smaller** |
| **CPU (Idle / Playback)** | Low-moderate (CEF + React + native audio) | **<1–2% CPU** during FLAC/MP3 decoding via `symphonia` | Comparable or lower |
| **Storage (Metadata DB)** | LevelDB + LMDB + Protobuf + CEF Cache | SQLite + FTS5 (~5–20 MB per 10,000 tracks) + Artwork cache | Compact, single-file DB |

---

## 4. Open-Source Players Surveyed (Study vs. Reuse)

| Project | Tech Stack | License | Architectural Lessons & Licensing Boundary |
| :--- | :--- | :--- | :--- |
| **Feishin** (`jeffvli/feishin`) | Electron + React + TypeScript + `mpv` | **GPL-3.0** | Clean Spotify-inspired 3-pane UI, queue management, and OpenSubsonic/Jellyfin adapters. **GPL-3.0 copyleft** prevents closed-source/MIT code reuse; study UX patterns only. |
| **Supersonic** (`supersonic-app/supersonic`) | Go + Fyne + `libmpv` | **GPL-3.0** | Strong OpenSubsonic/Jellyfin client architecture and gapless `mpv` queueing. **GPL-3.0**. |
| **Amberol** (`World/amberol`) | Rust + GTK 4 + GStreamer | **GPL-3.0** | Clean Rust async/UI separation and adaptive album-art theming. **GPL-3.0**. |
| **Tauon Music Box** (`Taiko2k/Tauon`) | C++ (`Phazor` SDL3/FFmpeg) + Python | **GPL-3.0** | Excellent local library scanning, gapless/crossfade DSP (`Phazor`), and Spotipy/ListenBrainz patterns. **GPL-3.0**. |
| **Strawberry** (`strawberrymusicplayer/strawberry`) | C++ + Qt 6 + GStreamer/VLC | **GPL-3.0** | Gold-standard local collection indexing, ReplayGain, and tag editing. **GPL-3.0**. |
| **Tauri + Symphonia + React Ecosystem** | Rust + Tauri v2 + `symphonia` + `cpal` + `souvlaki` | **MIT / Apache-2.0 / MPL-2.0** | Permissive licensing allows clean-room MIT/Apache-2.0 ownership of the entire codebase. |

---

## 5. Audio, AI & Windows Integration Feasibility

* **Audio Pipeline (`symphonia` + `cpal` + `rubato`)**:
  * `symphonia` natively supports **FLAC, MP3 (with Xing/LAME gapless trim), Ogg Vorbis, ALAC, WAV, AIFF**, and **AAC-LC** (note: AAC-LC gapless metadata handling is limited compared to FLAC/MP3/Vorbis).
  * `cpal` uses **WASAPI** on Windows. Keeping a persistent `cpal` output stream fed by a lock-free ring buffer (`ringbuf`) enables true **gapless playback** and **crossfade** without hardware clicks/pops. Sample-rate mismatches are handled via `rubato`, loudness via `ebur128` (ReplayGain), and parametric EQ via `biquad` / `rustfft`.
* **Windows Integration**:
  * **SMTC**: `souvlaki` wraps WinRT `SystemMediaTransportControls` using the Tauri window's `HWND` (via `raw-window-handle`), enabling media keys, lock screen, and Windows 11 volume flyout metadata/artwork.
  * **System Tray & Background Playback**: Tauri v2 `TrayIconBuilder` runs natively in Rust. Destroying the WebView on close-to-tray keeps audio + SMTC alive at ~10–25 MB RAM.
* **AI-Powered Recommendations**:
  * **Zero-cost, privacy-preserving local**: Track/genre/tag TF-IDF + cosine similarity over SQLite metadata, plus optional local audio feature extraction (tempo/BPM, spectral centroid).
  * **Collaborative Filtering (Cloud, Free)**: **ListenBrainz API** (`/1/cf/recommendation/user/{user}/recording`) provides Spark-computed collaborative filtering recommendations using MusicBrainz IDs (MBIDs).
  * **LLM-Assisted Playlists (Optional)**: User-supplied API key or local Ollama model generating mood/prompt playlists matched against the user's indexed SQLite FTS5 library.
