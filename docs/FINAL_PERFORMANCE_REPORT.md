# Final Performance Report — PulseWave 1.0.0-rc.1

**Test Date:** 2026-12-13  
**Host OS:** Windows 11 x64 (`WebView2 v158.0.4370.61`)  
**Measurement Method:** Two consecutive launch/close cycles of `src-tauri\target\release\pulsewave.exe` measuring `WaitForInputIdle` cold startup and total process tree Working Set + Private Memory across all 7 processes (`pulsewave.exe` + 6 WebView2 subprocesses).

## 1. Measured Results (Phase 4 Release Binary)

| Metric | Phase 3 Baseline | Phase 4 (`1.0.0-rc.1`) | Target | Status |
| --- | --- | --- | --- | --- |
| Release Executable Size | `18.89 MB` | `18.94 MB` | Compact native binary | **PASS** |
| Cold Startup (Cycle 1) | `1.22 s` | `1,152 ms` (`1.15 s`) | `< 1,500 ms` | **PASS** |
| Warm/Second Launch (Cycle 2) | — | `77 ms` | `< 1,500 ms` | **PASS** |
| Combined Idle Working Set (7 procs) | `435.08 MB` | `432.02 MB` (C1) / `432.26 MB` (C2) | `< 200 MB` (stretch) | **PARTIAL** (WebView2 overhead) |
| Combined Private Memory (7 procs) | `194.88 MB` | `198.46 MB` (C1) / `197.44 MB` (C2) | Reported honestly | **PASS** (recorded) |
| FTS5 Search Latency (E2E) | — | `250 µs` | Responsive `< 50 ms` | **PASS** |
| Local WAV Playback Startup | — | `127.7318 ms` | `< 300 ms` | **PASS** |
| Audius MP3 Decode+Start | — | `50.3825 ms` | `< 300 ms` | **PASS** |
| Progressive HTTP 64 KiB Prebuffer | — | `7.765 ms` | Non-blocking | **PASS** |

## 2. Frontend Bundle Size (`npm run build`)
- `dist/assets/index-C4u4ra1t.js`: `222.15 kB` (`gzip: 63.60 kB`)
- `dist/assets/index-B9WxT-MZ.css`: `35.21 kB` (`gzip: 6.77 kB`)

## 3. Analysis of `< 200 MB` Combined Working Set Target
- Including all 6 Microsoft Edge WebView2 subprocesses (browser, GPU, network, storage, renderer, utility), combined Working Set stabilizes around `432 MB` and Private Memory around `197–198 MB`.
- WebView2's multi-process Chromium baseline makes `< 200 MB` combined Working Set unattainable while the main UI window is open without abandoning WebView2. Background tray mode destroys the WebView while retaining the Rust audio engine to reclaim renderer memory when minimized to tray.
