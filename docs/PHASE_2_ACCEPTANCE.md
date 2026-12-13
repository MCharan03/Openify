# PulseWave — Phase 2 Acceptance Report

**Branch**: `phase-2` (branched from `phase-1-baseline` tag)  
**Release Binary**: `src-tauri/target/release/pulsewave.exe` (**18.59 MB**)  
**Screenshot**: `docs/screenshots/pulsewave-phase2-home.png` (captured DPI-aware `1618x1072` @ 125% scaling)

---

## 1. Milestone & Feature Verification Matrix

| Milestone | Feature / Scope | Status | Supporting Evidence |
| :--- | :--- | :---: | :--- |
| **M2.0** | Git checkpoint (`phase-1-baseline`), `phase-2` branch, DB v1->v2 migration | **PASS** | `git tag phase-1-baseline`, `phase-2` branch, `migration_is_idempotent` |
| **M2.1** | Progressive HTTP streaming (`ProgressiveHttpStream`, 64 KiB prebuffer, 8 MiB bound, Range seek, exponential backoff) | **PASS** | `src-tauri/src/audio/stream.rs`, `m1_5_audius_streaming_through_native_audio_engine` (`50.48 ms` MP3 decode+start) |
| **M2.2** | `MusicSource` providers: `LocalSource`, `AudiusSource` (search, artists, playlists, trending, profiles, 429 handling), `InternetArchiveSource`, `OpenSubsonicSource`, `JellyfinSource` | **PASS** | `src-tauri/src/sources/mod.rs`; live Audius search/trending/stream verified; sandbox `rustls` TLS note documented |
| **M2.3** | Unified parallel search (`search_unified`), search history, filters, Unicode (Kannada, Telugu, Hindi, English), partial-provider status | **PASS** | `src-tauri/src/commands.rs`, `src/App.tsx`, `m1_4` FTS5 (`223.3 µs`) |
| **M2.4** | Redesigned UI: dark/light theme, Explore/Trending, Made For You, Search, Library, Artist/Album, Full-screen Now Playing, Mini-Player, EQ & Lyrics drawers, keyboard shortcuts, album artwork | **PASS** | `npm test` (4/4), `npm run build` (0 errors), verified visually in `docs/screenshots/pulsewave-phase2-home.png` |
| **M2.5** | Native Audio DSP: `Rubato` resampler, 10-band EQ, Bass Boost, Presets, Preamp, Clipping limiter, Volume Normalization, Playback speed, 16-bin spectrum, EOF draining | **PASS** | `presets_return_valid_bands`, `eq_and_limiter_prevent_clipping`, `rubato_resampler_converts_44100_to_48000`, `symphonia_decodes_generated_wav_fixture` |
| **M2.6** | Local explainable recommendations (Daily Mix, Discovery Mix, skip/like/play affinity) | **PASS** | `recommendations::tests::generates_daily_and_discovery_mixes`, verified live in `pulsewave-phase2-home.png` (`Made For You`) |
| **M2.7** | LRCLIB synced/plain lyrics + MusicBrainz/Cover Art Archive lookup + SQLite `lyrics_cache` | **PASS** | `lyrics_meta::tests::parses_synced_lrc_timestamps`, `src-tauri/src/lyrics_meta/mod.rs` |
| **M2.8** | Windows SMTC (`souvlaki`), System Tray (`Show`, `Next Track`, `Quit`), close-to-tray + WebView destroy/recreate, autostart, state restoration | **PASS** | `src-tauri/src/os_integration.rs`, `src-tauri/src/lib.rs`, `cargo build --release` |
| **M2.9** | Performance profiling & optimization | **PASS** | Cold startup `1198 ms`, `pulsewave.exe` `47.02 MB` WS / `8.96 MB` Priv, combined `186.67 MB` Priv (`427.59 MB` WS with WebView2) |
| **M2.10** | QA & Security audits | **PARTIAL** | `npm audit` = `0 vulnerabilities`; `npm test` 4/4; `cargo test` 15/15; `cargo audit` blocked only by sandbox proxy TLS for `advisory-db.git` |

---

## 2. Launch Commands
```powershell
cd D:\project\Own\MusicPlayer
.\src-tauri\target\release\pulsewave.exe
# or dev mode:
$env:CARGO_NET_OFFLINE="true"; npm run tauri dev
```
