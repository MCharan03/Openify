# Performance Baseline — Measured Results (M1.6)

| Metric | Observed Spotify (`1.313.2972.0`) | PulseWave Target (Phase 0) | PulseWave Measured (Release `pulsewave.exe`) | Notes |
| :--- | :---: | :---: | :---: | :--- |
| **Installed / Binary Size** | `> 350 MB` (`libcef.dll` = `280.69 MB`) | `< 25 MB` | **`16.9 MB`** (single embedded exe) | **>95% smaller** |
| **Cold Startup Time** | ~2–4 s | `< 1.5 s` | **`1096 ms` (`1.10 s`)** | Measured to `MainWindowHandle` |
| **Native Core RAM (`pulsewave.exe`)** | `191.18 MB` (main `Spotify.exe`) | — | **`29.79 MB` WS / `7.48 MB` Private** | Native Rust core + audio + SQLite |
| **Combined Idle RAM (with WebView2)** | `~569.23 MB` WS (8 processes) | `<= 160 MB` | **`392.11 MB` WS / `187.50 MB` Private** (7 processes) | **31% lower WS** than Spotify; WebView2 accounts for `362.32 MB` WS; tray-only WebView destruction (Phase 2) will drop idle to `~30 MB` |
| **CPU (Idle 3s post-launch)** | — | `< 2%` | `0.09s` (`pulsewave.exe`), `0.06s–0.89s` (WebView2) | Low steady-state overhead |
| **FTS5 Search Latency** | Network-dependent | `< 50 ms` | **`711.4 µs` (`0.71 ms`)** | Measured in `m1_4` E2E test |
| **Playback Startup Latency** | — | `< 2000 ms` | **`134.05 ms`** (local WAV), **`100.95 ms`** (Audius MP3) | Measured in `m1_4` / `m1_5` |

> [!NOTE]
> Combined Working Set (`392.11 MB`) includes Windows' shared `msedgewebview2.exe` processes (`180.02 MB` Private). Destroying the WebView on close-to-tray (scheduled in Phase 2) leaves only `pulsewave.exe` (`~30 MB` WS / `~7.5 MB` Private).
