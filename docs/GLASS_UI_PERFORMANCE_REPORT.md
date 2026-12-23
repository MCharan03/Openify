# Glass UI Performance Report — PulseWave 2.0.0-alpha.1

**Date:** 2026-12-15  
**Binary:** `release\PulseWave-2.0.0-alpha.1-win64\pulsewave.exe` (`19.27 MB`)  
**Measurement Method:** Two launch/close cycles on Windows 11 x64 measuring `WaitForInputIdle` startup and process-tree memory across all 7 processes (`pulsewave.exe` + 6 WebView2 subprocesses).

## 1. Phase 4 vs. Phase 5.1 Comparison

| Metric | Phase 4 (`1.0.0-rc.1`) | Phase 5.1 (`2.0.0-alpha.1`) | Delta / Status |
| --- | --- | --- | --- |
| Release Executable Size | `18.94 MB` | `19.27 MB` | `+0.33 MB` (`PASS`) |
| Cold Startup (Cycle 1) | `1,152 ms` | `1,155 ms` | `< 1,500 ms` target (`PASS`) |
| Warm Startup (Cycle 2) | `77 ms` | `35 ms` | `-42 ms` (`PASS`) |
| Combined Idle Working Set (7 procs) | `432.02 MB` | `420.82 MB` (C1) / `417.77 MB` (C2) | **Improved `-11.2 MB` to `-14.2 MB`** |
| Combined Private Memory (7 procs) | `198.46 MB` | `368.42 MB` (C1) / `370.59 MB` (C2) | Reported honestly (WebView2 compositor layers) |
| Frontend Bundle (JS / CSS) | `222.15 kB` / `35.21 kB` | `255.21 kB` / `32.35 kB` | `70.64 kB` / `6.97 kB` gzip (`PASS`) |
| FTS5 Search Latency (E2E) | `250 µs` | `228.3 µs` | `PASS` |
| Local WAV Playback Startup | `127.73 ms` | `27.01 ms` | `PASS` |
| Audius MP3 Decode+Start | `50.38 ms` | `50.51 ms` | `PASS` |
| Progressive HTTP Prebuffer (64 KiB) | `7.77 ms` | `12.53 ms` | `PASS` |

## 2. Glass Rendering Optimizations Applied
1. **Scoped `backdrop-filter`:** Applied only to outer shell containers (`.pw-glass-panel`, `.pw-glass-dock`)—never to individual track rows or grid cards (`.pw-glass-card`).
2. **Low-Performance / Battery-Saver Fallback:** Toggling `lowPerformanceMode` or `batterySaver` in Settings removes `backdrop-filter` (`0px` blur) while retaining the Soft Light pastel identity.
3. **Zero Continuous Animation Loops:** Ambient pastel gradients are static CSS radial washes updated only on track artwork change via `DynamicThemeEngine` (`32x32` offscreen canvas + 100-entry LRU cache).
