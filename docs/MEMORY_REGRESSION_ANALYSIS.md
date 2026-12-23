# Memory Regression Analysis — Phase 5.2 (M5.2.4)

**Test Host:** Windows 11 x64 (`WebView2`)  
**Measurement Method:** Process-tree sum across `pulsewave.exe` + all 6 `msedgewebview2.exe` child processes after 3 seconds idle.

## 1. Per-Process Memory Comparison

| Process (`--type`) | `1.0.0-rc.1` WS / Priv | `2.0.0-alpha.1` WS / Priv | `2.0.0-alpha.2` WS / Priv (Dark) | Delta (`alpha.2` vs `1.0.0-rc.1`) |
| --- | --- | --- | --- | --- |
| `pulsewave.exe` (Rust) | `36.54 MB` / `8.70 MB` | `36.72 MB` / `9.36 MB` | `49.80 MB` / `8.90 MB` | `+0.20 MB` Priv (flat) |
| `msedgewebview2` (`browser`) | `121.13 MB` / `35.95 MB` | `121.92 MB` / `35.65 MB` | `121.94 MB` / `35.71 MB` | `-0.24 MB` Priv (flat) |
| `msedgewebview2` (`crashpad`) | `9.78 MB` / `2.63 MB` | `9.76 MB` / `2.62 MB` | `9.81 MB` / `2.67 MB` | `+0.04 MB` Priv |
| `msedgewebview2` (`gpu-process`) | `112.21 MB` / `93.12 MB` | `184.16 MB` / `159.60 MB` | `186.16 MB` / `161.07 MB` | **`+67.95 MB` Priv** |
| `msedgewebview2` (`utility` x2) | `56.59 MB` / `19.21 MB` | `61.83 MB` / `19.57 MB` | `56.54 MB` / `19.14 MB` | `-0.07 MB` Priv |
| `msedgewebview2` (`renderer`) | `75.91 MB` / `35.11 MB` | `100.13 MB` / `58.92 MB` | `96.97 MB` / `53.79 MB` | `+18.68 MB` Priv |
| **TOTAL (7 Processes)** | **`412.16 MB` / `194.72 MB`** | **`514.52 MB` / `285.72 MB`** | **`521.22 MB` / `281.28 MB`** | **`+86.56 MB` Priv** |

## 2. Mode Comparison (`2.0.0-alpha.2`)
- **Soft Light Dynamic Glass (Idle):** `543.65 MB` WS / `305.82 MB` Priv
- **Full-Screen Now Playing:** `560.87 MB` WS / `319.60 MB` Priv
- **Mini-Player Mode:** `558.55 MB` WS / `316.65 MB` Priv
- **Startup Time (`alpha.2`):** `1,249 ms` (`< 1,500 ms` target)

## 3. Root Cause & Mitigation
1. **Root Cause:** `78%` of the private memory increase (`+67.95 MB`) resides inside `msedgewebview2.exe --type=gpu-process`, driven by Chromium's Skia/ANGLE compositor allocating offscreen mipmap/render-target textures for CSS `backdrop-filter: blur(...)` layers composited over full-viewport `radial-gradient` backgrounds. The remaining `+18.68 MB` in `renderer` comes from base64-cached artwork & larger DOM tree.
2. **Mitigations Implemented in `2.0.0-alpha.2`:**
   - Removed `backdrop-filter` from the full-viewport `<main>` container (`.pw-glass-stage`), keeping `backdrop-filter` only on compact chrome (`Sidebar`, `PlayerBar` dock) and trimming `renderer` by `-5.13 MB` (`58.92 MB` -> `53.79 MB`).
   - Added a `MAX_ARTWORK_CACHE = 60` LRU cap in `ArtworkImg.tsx` to prevent unbounded base64 cache growth.
   - Provided **Low-Performance Mode** and **Battery Saver** toggles in Settings (`[data-low-perf="true"]`) to disable `backdrop-filter` completely when minimum GPU memory is desired, plus **Destroy WebView on Tray Minimize** for low background RAM.
