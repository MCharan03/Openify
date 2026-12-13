# PulseWave — Performance Report (M3.9)

| Metric | Observed Spotify (`1.313.2972.0`) | Phase 2 | Phase 3 (Measured) |
| :--- | :---: | :---: | :---: |
| **Release Binary Size** | `> 350 MB` (`libcef.dll` 280.69 MB) | `18.59 MB` | **`18.91 MB`** |
| **Cold Startup Time** | ~2–4 s | `1198 ms` | **`1218 ms` (`1.22 s`)** |
| **Native Core (`pulsewave.exe`)** | `191.18 MB` WS | `47.02 MB` WS / `8.96 MB` Priv | **`36.85 MB` WS / `9.38 MB` Priv** |
| **Combined Idle RAM (with 6 WebView2 processes)** | `~569.23 MB` WS (8 procs) | `427.59 MB` WS / `186.67 MB` Priv | **`435.08 MB` WS / `194.88 MB` Priv** |
| **FTS5 Search Latency** | Network-dependent | `223.3 µs` | **`256.4 µs` (`0.26 ms`)** |
| **Playback Startup Latency** | — | `121.4 ms` (WAV) | **`121.9 ms` (WAV) / `50.1 ms` (MP3)** |

* **WebView2 Subprocess Breakdown**: 6 `msedgewebview2.exe` processes account for `398.23 MB` WS (`185.50 MB` Private). Enabling **Destroy WebView on tray hide** in Settings reduces background RAM to **`pulsewave.exe` alone (`36.85 MB` WS / `9.38 MB` Private)** while keeping audio + SMTC active.
