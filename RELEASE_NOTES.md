# PulseWave 1.0.0-rc.1 Release Notes

**Release Date:** 2026-12-13  
**Tag / Branch:** `phase-4`  
**Status:** Release Candidate (`1.0.0-rc.1`)  
**Binary Signing:** **Unsigned** (Windows SmartScreen may display an "Unknown publisher" prompt on first run).

## Highlights

- **Native Windows Desktop Player**: Built on Tauri v2 + Rust + Symphonia + CPAL/WASAPI + SQLite FTS5 (`pulsewave.exe`, `18.94 MB`).
- **Authorized Local & Streaming Playback**:
  - Local lossless & lossy playback (MP3, FLAC, WAV, OGG, AAC) with automatic folder watching, ID3/Vorbis metadata editing, and duplicate/missing-file pruning.
  - Progressive HTTP streaming (`8 MiB` sliding window) for **Audius** (indie/creative-commons/user-uploaded catalog), **Radio Browser** (live regional & global radio), **Internet Archive**, **Navidrome/OpenSubsonic**, and **Jellyfin**.
- **DSP & Equalizer Controls**: 10-band EQ, Bass Boost, Preamp, Clipping Prevention, ReplayGain, Stereo Balance, Mono Downmix, Fade-In Transition (`ms`), and playback speed control.
- **Playlists & Library**: Create playlists, add/remove tracks directly from any track list, export `.m3u8`, and prune missing local files.
- **Security Hardening**: Canonical path authorization for both local playback (`is_local_path_authorized`) and artwork loading (`validate_artwork_path`).

## Package Artifacts (`release/PulseWave-1.0.0-rc.1-win64/`)

| Artifact | Purpose | SHA-256 |
| --- | --- | --- |
| `pulsewave.exe` | Portable / installable Windows x64 binary (`18.94 MB`, unsigned) | `9d44e9c21895302af8ff70a8dd174ed0fc324f0c39135f01a630e0d01e401a59` |
| `pulsewave.ico` | Application icon | `a6c4069ec61fbad9d3fa72de4cf793c7ce147199ec97864b22c70b50f4f8a054` |
| `install.ps1` | Per-user installer (`%LOCALAPPDATA%\PulseWave`) | `fe412d9acb3b3e22b565c7b5ce933e4fc8f6fc511096d0fd5af35e1ffcf8c415` |
| `uninstall.ps1` | Clean uninstaller (preserves `%APPDATA%` user data) | `fc1f00f21b862f540b0229713d214406fdda088f69d944b30228eeaa08d6acd4` |
| `SBOM.json` | Software Bill of Materials (556 Rust crates, 271 npm packages) | `48db6c4003052ad882cb7f1b341116ee1d415b04158fce3eccffa13d8ff96547` |
| `THIRD_PARTY_NOTICES.md` | Open-source license & API attributions | `f9685dc26403f65b2bc07a8acd2b5fdddf8b0ed87dd7d8914f590ecce716367e` |

## Why `1.0.0-rc.1` Instead of Final `1.0.0`

1. **RustSec Advisory DB Check Pending**: `cargo-audit` could not download `https://github.com/RustSec/advisory-db.git` inside the proxy-restricted agent environment (`UnknownIssuer`). Run `cargo audit --file src-tauri/Cargo.lock` on an unrestricted host before promoting to `1.0.0`.
2. **Manual Soak & Hardware Matrix Pending**: 2-hour continuous playback, Windows sleep/resume, and Bluetooth/headphone disconnect tests are documented in `docs/E2E_TEST_REPORT.md` as `NOT TESTED` for manual sign-off.
3. **Catalogue Scope**: Mainstream commercial labels (e.g., studio Kannada/Telugu/Hindi/Tamil/English film & pop catalogs) are not available on-demand via free public APIs; Audius returns remixes/covers/indie tracks and Radio Browser provides live stations.
