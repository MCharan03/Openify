# End-to-End QA & Test Report — PulseWave 1.0.0-rc.1

**Date:** 2026-12-13  
**Branch:** `phase-4`

## 1. Automated Test Execution Summary

| Suite | Command | Outcome | Details |
| --- | --- | --- | --- |
| Rust Linter | `cargo clippy --offline` | **PASS** | Exit code `0`, 0 warnings |
| Rust Unit Tests | `cargo test --offline --lib` | **PASS** | `16 passed; 0 failed` (`0.04s`) — includes `play_queue_rejects_unindexed_local_path` & `artwork_path_blocks_traversal` |
| Rust E2E Integration | `cargo test --offline --test integration_e2e` | **PASS** | `3 passed; 0 failed` (`3.83s`) — local scan/FTS5/WAV playback, Audius live MP3 decode, local HTTP progressive 64 KiB streaming |
| Frontend Unit Tests | `npm test` (Vitest) | **PASS** | `4 passed; 0 failed` (`19.26s`) |
| Frontend Production Build | `npm run build` | **PASS** | `222.15 kB` JS (`63.60 kB` gzip), `35.21 kB` CSS (`6.77 kB` gzip) |
| Release Binary & Launch | `cargo build --offline --release --features tauri/custom-protocol` | **PASS** | `pulsewave.exe` (`18.94 MB`), 2/2 clean launch cycles, DPI-aware screenshot `docs/screenshots/pulsewave-release-home.png` |
| Installer & Uninstaller | `install.ps1` / `uninstall.ps1` | **PASS** | Verified WebView2 detection (`v158.0.4370.61`), `%LOCALAPPDATA%\PulseWave` install, Start Menu shortcut, upgrade overwrite, `%APPDATA%` data preservation, clean uninstall |
| Live Multilingual Search | Audius + Radio Browser (20 queries) | **PASS** | Verified Kannada, Telugu, Hindi, Tamil, English queries |

## 2. Manual / Hardware Tests (`NOT TESTED`)

The following tests require long wall-clock duration, physical hardware events, or an unrestricted network and are **honestly marked `NOT TESTED`**:

| Test Case | Status | Manual Verification Instructions |
| --- | --- | --- |
| 2-Hour Continuous Playback Soak | **NOT TESTED** | Launch `pulsewave.exe`, queue 2+ hours of local FLAC/MP3 + Audius tracks, monitor Task Manager Private Memory & audio continuity over 120 minutes. |
| Windows Suspend & Resume | **NOT TESTED** | Start playback, put Windows to Sleep for 60s, wake host, verify audio resumes cleanly or recovers without crash. |
| Bluetooth / Headphone Disconnect | **NOT TESTED** | Play audio over Bluetooth headphones, power off headset mid-track, verify graceful pause/device fallback without hang. |
| `cargo-audit` Live Advisory DB | **NOT TESTED** | Run `cargo audit --file src-tauri/Cargo.lock` on a host without intercepting `HTTPS_PROXY`. |
