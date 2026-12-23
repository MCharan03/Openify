# Glass Profile Benchmark Report — Phase 5.3 (M5.3.2)

**Date:** 2026-12-23  
**Binary:** `release\PulseWave-2.0.0-alpha.3-win64\pulsewave.exe` (`19.40 MB`)  
**Host:** Windows 11 x64 (WebView2, 7-process tree: `pulsewave.exe` + 6 `msedgewebview2.exe` subprocesses)

## 1. Full vs. Balanced vs. Eco Glass Under Identical Conditions

| Profile | Total Working Set | Total Private Memory | GPU Process Priv | Renderer Priv | Visual Behavior |
| --- | --- | --- | --- | --- | --- |
| **Balanced Glass** *(Default)* | **`498.42 MB`** | **`271.95 MB`** | `159.72 MB` | **`43.93 MB`** | Blur on compact floating dock (`PlayerBar`); lightweight translucent pearl panels elsewhere |
| **Eco Glass** (`Ctrl+G`) | `502.95 MB` | `273.35 MB` | `158.97 MB` | `46.16 MB` | Zero `backdrop-filter` (`0px` blur); retains Pearl + pastel ambient colors & crisp hairline borders |
| **Full Glass** (`Ctrl+G`) | `505.11 MB` | `275.04 MB` | `158.95 MB` | `47.59 MB` | Full blur (`18px` max) on Sidebar, drawers, and dock |

## 2. Target Assessment (`< 220 MB` Priv / `< 400 MB` WS)
- **Progress vs. `2.0.0-alpha.1` / `alpha.2`:** Balanced Glass reduced total Working Set from `543.65 MB` (`alpha.2`) to **`498.42 MB`** (`-45.23 MB`), Private Memory from `305.82 MB` to **`271.95 MB`** (`-33.87 MB`), and Renderer Private Memory from `58.92 MB` (`alpha.1`) -> `53.79 MB` (`alpha.2`) -> **`43.93 MB`** (`alpha.3`).
- **Why `< 220 MB` Priv / `< 400 MB` WS is not met while the main UI is open:** Edge WebView2's baseline Chromium GPU (`~159 MB` Priv) + Browser (`~36 MB` Priv) + Utility (`~19 MB` Priv) processes alone total `~214 MB` before rendering the UI. Toggling **Destroy WebView on Tray Minimize** in Settings reclaims WebView2 memory during background audio playback.
