# PulseWave — Phase 2 Performance Comparison

| Metric | Observed Spotify (`1.313.2972.0`) | Phase 0 Target | PulseWave Phase 1 | PulseWave Phase 2 (Measured) |
| :--- | :---: | :---: | :---: | :---: |
| **Binary / Install Size** | `> 350 MB` (`libcef.dll` = `280.69 MB`) | `< 25 MB` | `16.90 MB` | **`18.59 MB`** (single embedded exe) |
| **Cold Startup Time** | ~2–4 s | `< 1.5 s` | `1096 ms` | **`1198 ms` (`1.20 s`)** |
| **Native Core RAM (`pulsewave.exe`)** | `191.18 MB` WS (main `Spotify.exe`) | — | `29.79 MB` WS / `7.48 MB` Priv | **`47.02 MB` WS / `8.96 MB` Priv** |
| **Combined Idle RAM (with WebView2)** | `~569.23 MB` WS (8 processes) | `< 200 MB` | `392.11 MB` WS / `187.50 MB` Priv | **`427.59 MB` WS / `186.67 MB` Priv** |
| **FTS5 Search Latency** | Network-dependent | `< 50 ms` | `711.4 µs` | **`223.3 µs` (`0.22 ms`)** |
| **Playback Startup Latency** | — | `< 2000 ms` | `134.05 ms` (WAV) | **`121.40 ms` (WAV) / `50.48 ms` (Audius MP3)** |

> [!NOTE]
> Combined Idle Private Memory (`186.67 MB`) is below the `200 MB` target; Combined Working Set (`427.59 MB`) includes shared Windows `msedgewebview2.exe` pages (`380.57 MB` WS across 6 WebView2 helper processes). Enabling **"Destroy WebView on tray hide"** in Settings drops background RAM to **`pulsewave.exe` alone (~47 MB WS / ~9 MB Private)** while keeping audio + SMTC active.
