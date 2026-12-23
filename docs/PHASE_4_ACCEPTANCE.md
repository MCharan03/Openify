# Phase 4 Acceptance Report — PulseWave 1.0.0-rc.1

**Date:** 2026-12-13  
**Workspace:** `D:\project\Own\MusicPlayer`  
**Git Branch / Tag:** `phase-4` (branched from `phase-3-baseline`)  
**Release Designation:** **`PulseWave 1.0.0-rc.1`** (Release Candidate per M4.10 gate)

## 1. Executive Decision

PulseWave passes all automated compilation, linting, unit, integration, UI, packaging, and local security hardening checks. Per **M4.10**, the build is designated **`PulseWave 1.0.0-rc.1`** rather than final `1.0.0` because:
1. `cargo-audit` could not download `RustSec/advisory-db.git` inside the proxy-restricted agent environment (`invalid peer certificate: UnknownIssuer`).
2. Long-duration (2-hour continuous playback) and physical hardware tests (Windows sleep/resume, Bluetooth/headphone disconnect) remain **`NOT TESTED`**.
3. Binaries (`pulsewave.exe`) are **unsigned** (`install.ps1` / `uninstall.ps1` per-user installer verified cleanly as NSIS/WiX are not installed on the host).

## 2. Feature & Verification Matrix

| Category | Feature / Gate | Status | Evidence |
| --- | --- | --- | --- |
| Build & Lint | Release binary (`pulsewave.exe`, `18.94 MB`) | **PASS** | `cargo build --offline --release --features tauri/custom-protocol` |
| Build & Lint | Rust Clippy (`0` warnings) | **PASS** | `cargo clippy --offline` -> exit 0 |
| Build & Lint | Frontend Vite build (`222.15 kB` JS) | **PASS** | `npm run build` -> exit 0 |
| Security | Path-traversal & unindexed local playback block | **PASS** | `is_local_path_authorized` + `validate_artwork_path`, unit tests PASS |
| Security | `npm audit --audit-level=moderate` | **PASS** | `0 vulnerabilities` |
| Security | `cargo audit --file src-tauri/Cargo.lock` | **NOT TESTED** | Blocked by sandbox proxy TLS (`UnknownIssuer`) |
| Audio | Symphonia/CPAL/Rubato/Ringbuf playback & DSP | **PASS** | `16/16` unit + `3/3` E2E tests (`127.73 ms` local, `50.38 ms` Audius) |
| Audio | Balance, Mono downmix, Fade-In (`crossfade_ms`) | **PASS** | Wired in `audio/mod.rs` and `EqPanel.tsx` |
| Audio | True overlap crossfade / pitch-preserved speed | **PARTIAL** | Fade-in envelope implemented; dual-decoder overlap not implemented |
| Streaming | Progressive HTTP `8 MiB` sliding buffer | **PASS** | `m3_5_progressive_http_stream_over_local_http_server` (`7.765 ms`) |
| Catalogue | Multilingual 20-query check (KN/TE/HI/TA/EN) | **PASS** | Audius indie/remix + Radio Browser live stations verified |
| UI/UX | Release Home visual inspection (DPI-aware) | **PASS** | `docs/screenshots/pulsewave-release-home.png` inspected |
| UI/UX | Playlist Add/Remove, Copy M3U8, Prune Missing | **PASS** | Wired in `TrackList.tsx` & `App.tsx`; `4/4` Vitest PASS |
| Performance | Cold startup (`1,152 ms` / `77 ms` warm) | **PASS** | Target `< 1,500 ms` |
| Performance | Combined idle RAM (`432.02 MB` WS / `198.46 MB` Priv) | **PARTIAL** | Exceeds `< 200 MB` WS target due to 6 WebView2 subprocesses |
| Packaging | `release/PulseWave-1.0.0-rc.1-win64/` + `install.ps1`/`uninstall.ps1` | **PASS** | Install, upgrade, shortcut, data preservation & uninstall verified |
| Packaging | `SBOM.json`, `THIRD_PARTY_NOTICES.md`, `SHA256SUMS.txt` | **PASS** | 556 Rust crates + 271 npm packages inventoried |
| Hardware/Soak | 2-hour soak, sleep/resume, BT disconnect | **NOT TESTED** | Manual steps documented in `docs/E2E_TEST_REPORT.md` |

## 3. Release Artifacts & Checksums

Location: `D:\project\Own\MusicPlayer\release\PulseWave-1.0.0-rc.1-win64\`
- `pulsewave.exe`: `9d44e9c21895302af8ff70a8dd174ed0fc324f0c39135f01a630e0d01e401a59` (`18.94 MB`, unsigned)
- `install.ps1`: `fe412d9acb3b3e22b565c7b5ce933e4fc8f6fc511096d0fd5af35e1ffcf8c415`
- `uninstall.ps1`: `fc1f00f21b862f540b0229713d214406fdda088f69d944b30228eeaa08d6acd4`
- `SBOM.json`: `48db6c4003052ad882cb7f1b341116ee1d415b04158fce3eccffa13d8ff96547`
- `THIRD_PARTY_NOTICES.md`: `f9685dc26403f65b2bc07a8acd2b5fdddf8b0ed87dd7d8914f590ecce716367e`
- `pulsewave.ico`: `a6c4069ec61fbad9d3fa72de4cf793c7ce147199ec97864b22c70b50f4f8a054`
