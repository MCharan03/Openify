# Phase 5.1 Acceptance Report — PulseWave 2.0.0-alpha.1

**Date:** 2026-12-15  
**Branch:** `phase-5-glass` (checkpoint tag `phase-4-release-candidate` preserved)  
**Preserved Baseline:** `release\PulseWave-1.0.0-rc.1-win64\` (`1.0.0-rc.1` untouched)  
**Development Release:** `release\PulseWave-2.0.0-alpha.1-win64\` (`pulsewave.exe`, `19.27 MB`, unsigned, SHA-256 `a39266f606a31670b737c9cf6a34b594b1d617f66cf682397e7b2210977281de`)

---

## 1. Executive Summary

PulseWave `2.0.0-alpha.1` delivers:
1. **Soft Light Dynamic Glass UI** across every screen (`TitleBar`, `Sidebar`, `Home`, `Search`, `Explore`, `Library`, `Artist/Album/Playlist`, `QueueDrawer`, `EqPanel`, `LyricsDrawer`, `NowPlayingFull`, `MiniPlayer`, `Settings`).
2. **`DynamicThemeEngine`** extracting soft pastel ambient palettes + WCAG-accessible accents from authorized artwork with an LRU cache and Low-Performance / Battery-Saver fallback.
3. **Hybrid Cloud Recommendation Engine** (`ListenBrainz` + `MusicBrainz` + local SQLite behavioral & regional Unicode mixes) with explicit playability resolution and opt-in scrobbling consent.
4. **Expanded Authorized Provider Layer** (`JamendoSource`, config-gated `SoundCloudSource`, `ProviderCapability` matrix, exact recording / live radio / indie badges).

---

## 2. Feature & Verification Matrix

| Milestone | Feature / Gate | Status | Evidence |
| --- | --- | --- | --- |
| M5.1.0 | Git checkpoint `phase-4-release-candidate` & branch `phase-5-glass`; `1.0.0-rc.1` preserved | **PASS** | `git tag` + `release\PulseWave-1.0.0-rc.1-win64\` intact |
| M5.1.1 | Spotify Dec 2026 tiers, Soloist, Apple MusicKit, SoundCloud Artist Pro, Jamendo, ListenBrainz | **PASS** | `docs/SPOTIFY_SOLOIST_FEASIBILITY.md`, `docs/PROVIDER_CAPABILITY_MATRIX.md` |
| M5.1.2 | `JamendoSource`, config-gated `SoundCloudSource`, `ProviderCapability` metadata | **PASS** | `src-tauri/src/sources/mod.rs`, `src-tauri/src/commands.rs` |
| M5.1.3 | Hybrid ListenBrainz + MusicBrainz + local behavioral & regional mixes + consent guard | **PASS** | `recommendations::tests::hybrid_recommendations_work_offline_with_regional_mixes` (`PASS`) |
| M5.1.4 | Soft Light Dynamic Glass design system (`#F7F7FB`, `#DCD2F3`, `#DCEAF7`, `#F5D5CB`, `#302B40`) | **PASS** | `src/styles/glassTokens.css`, `src/index.css` |
| M5.1.5 | `DynamicThemeEngine` + LRU cache + Low-Perf / Battery-Saver fallback | **PASS** | `src/services/dynamicThemeEngine.ts`, Vitest `App.test.tsx` (`5/5 PASS`) |
| M5.1.6–7 | Full app redesign + custom TitleBar + MiniPlayer + NowPlayingFull + motion/reduced-motion | **PASS** | Live `v2-home.png` verified + Vitest interaction suite (`5/5 PASS` covering EQ, Lyrics, Mini-Player, Search) |
| M5.1.8 | Native Rust Symphonia/CPAL/WASAPI/Rubato/EQ engine preserved | **PASS** | `17/17` Rust unit + `3/3` E2E tests (`27.01 ms` WAV, `50.51 ms` Audius) |
| M5.1.9 | Performance profiling (`1,155 ms` cold startup, `420.82 MB` WS) | **PASS** | `docs/GLASS_UI_PERFORMANCE_REPORT.md` |
| M5.1.10 | Responsive layout & accessibility (focus rings, ARIA labels, reduced motion, contrast) | **PARTIAL** | Automated Vitest + 1280x820 DPI-aware captures verified; 100%/125%/150% multi-DPI manual sweep pending |
| M5.1.12 | Security audits (`npm audit` `0` vulns; path/consent guards PASS; `cargo-audit` blocked by sandbox TLS) | **PARTIAL** | `docs/SECURITY_REPORT.md` |
| M5.1.13 | Demonstration video capture (`ffmpeg` not installed on host) | **NOT TESTED** | `FFMPEG_AVAILABLE=False`; replaced by multi-screen DPI-aware PNG captures |
| M5.1.13 | Separate `PulseWave 2.0.0-alpha.1` Windows package | **PASS** | `release\PulseWave-2.0.0-alpha.1-win64\pulsewave.exe` + `SHA256SUMS.txt` |
