# Phase 5.2 Acceptance Report — PulseWave 2.0.0-alpha.2

**Date:** 2026-12-23  
**Branch:** `phase-5-glass`  
**Preserved Releases:** `PulseWave 1.0.0-rc.1`, `PulseWave 2.0.0-alpha.1`  
**New Release Package:** `D:\project\Own\MusicPlayer\release\PulseWave-2.0.0-alpha.2-win64\pulsewave.exe` (`19.39 MB`, unsigned, SHA-256 `5a1ae4e7c45360e988db902b8d145f7c13e0cabd89202d253a8bd6c0f02c9d1d`)

## Verification Matrix

| Milestone | Scope | Status | Evidence |
| --- | --- | --- | --- |
| M5.2.1 | 20-query multilingual catalogue check (KN/TE/HI/TA/EN) | **PASS** | `docs/UPDATED_CATALOGUE_COVERAGE.md` (0% mainstream studio masters; 20% indie/lofi; 45% live radio) |
| M5.2.1 | Live Jamendo & SoundCloud playback | **NOT TESTED** | Client IDs not configured in host environment; unit validation tests pass (`2/2`) |
| M5.2.2 | ListenBrainz + MusicBrainz cloud recommendations | **PASS** | Fixed `labs.api.listenbrainz.org/similar-artists/json` + MusicBrainz recordings (`docs/CLOUD_RECOMMENDATION_REPORT.md`) |
| M5.2.3 | Soft Light Dynamic Glass visual audit & fixes | **PASS** | Fixed dark-theme ambient bleed, broken remote artwork fallback, drawer overlap, and inspected `v2.2-home.png`, `v2.2-library.png`, `v2.2-lyrics.png`, `v2.2-full.png`, `v2.2-mini.png` |
| M5.2.4 | Memory regression root-cause & per-process profiling | **PASS** | `docs/MEMORY_REGRESSION_ANALYSIS.md` (`gpu-process` `93.12 MB` -> `161.07 MB` Priv explained; `.pw-glass-stage` + LRU artwork cap applied) |
| M5.2.5 | Daily UX & keyboard shortcuts (`Ctrl+1..7`, `Ctrl+T`, `Ctrl+L/E/Q/F/M`) | **PASS** | Verified live via SendKeys + DPI-aware captures |
| M5.2.6 | RustSec `cargo audit` (`0 vulnerabilities`) | **PASS** | Upgraded `rusqlite 0.44.0` + `ringbuf 0.5.3` |
| M5.2.6 | All unit, E2E & frontend tests | **PASS** | `19/19` Rust unit + `3/3` Rust E2E + `5/5` Vitest + `npm run build` |
