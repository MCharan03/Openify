# PulseWave — Phase 3 Acceptance Report

**Branch**: `phase-3` (branched from `phase-2-baseline` tag)  
**Release Binary**: `src-tauri/target/release/pulsewave.exe` (**18.89 MB**, unsigned)  
**SHA-256**: `313FF48FEB96FDD46AFB07E1CA517A7E03C1D923EB6A265ACEFB1078400E7785`  
**Screenshot**: `docs/screenshots/pulsewave-phase3-home.png` (`1618x1072` @ 125% Windows DPI)

---

## 1. Milestone & Verification Matrix

| Milestone | Scope | Status | Evidence |
| :--- | :--- | :---: | :--- |
| **M3.0** | Phase 2 audit, `phase-2-baseline` tag, `phase-3` branch | **PASS** | `git tag phase-2-baseline`, `phase-3` branch |
| **M3.1** | Provider expansion (`RadioBrowserSource` Kannada/Telugu/Hindi/Tamil/English, `AudiusSource`, `InternetArchiveSource`, `OpenSubsonicSource`, `JellyfinSource`) | **PASS** | `docs/MUSIC_CATALOGUE_ANALYSIS.md`, live Radio Browser Kannada query (`kannadahits`, `Live FM`) |
| **M3.2** | Intelligent search (Unicode FTS5 preserving combining marks, romanized aliases, Levenshtein typo tolerance) | **PASS** | `search::tests::fuzzy_and_romanized_regional_search_works`, FTS5 `250.8 µs` |
| **M3.3** | UI/UX (Dark/AMOLED/Light themes, Explore + Regional Radio, Listening Stats, Full-Screen Now Playing, Mini-Player, EQ & Lyrics drawers) | **PASS** | `npm test` (4/4), `npm run build` (0 errors), `docs/screenshots/pulsewave-phase3-home.png` |
| **M3.4** | Audio DSP (Lock-free `AtomicU8` CPAL callback, `Rubato`, 10-band EQ, presets, balance, limiter, normalization, speed) | **PASS** | `eq_and_limiter_prevent_clipping`, `rubato_resampler_converts_44100_to_48000`, `symphonia_decodes_generated_wav_fixture` |
| **M3.5** | Progressive HTTP streaming (`ProgressiveHttpStream`, 64 KiB prebuffer, 8 MiB bound, Range seek, backoff) | **PASS** | `m3_5_progressive_http_stream_over_local_http_server` (`20.59 ms` prebuffer), `m1_5` (`50.37 ms` MP3 start) |
| **M3.6** | Personalized mixes & listening statistics | **PASS** | `generates_daily_and_discovery_mixes`, `ListeningStats` UI |
| **M3.7** | Smart library (`notify` watcher, missing-file prune, `.m3u8` export, dedup) | **PASS** | `spawn_folder_watcher`, `prune_missing_local_files`, `export_playlist_m3u8` |
| **M3.8** | Windows SMTC (`souvlaki`), tray, WebView destroy/recreate, autostart | **PASS** | `os_integration.rs`, `lib.rs`, `pulsewave.exe` release build |
| **M3.9** | Performance profiling | **PASS** | Cold startup `1218 ms`, `pulsewave.exe` `36.85 MB` WS / `9.38 MB` Priv, combined `194.88 MB` Priv (`435.08 MB` WS with 6 WebView2 processes) |
| **M3.10–M3.11** | Independent QA & security audit (`7797bb7d-50d5-4a75-99a8-2ad208b95836`) + remediations | **PARTIAL** | `18/18` Rust tests + `4/4` frontend tests + `npm audit` (0 vulns) PASS; `cargo audit` blocked only by sandbox proxy TLS |
| **M3.12–M3.13** | Release executable, checksums & documentation suite | **PASS** | `18.89 MB` `pulsewave.exe` + all 9 Phase 3 docs in `docs/` |
