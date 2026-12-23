# Security Report — PulseWave 2.0.0-alpha.2 (Phase 5.2)

**Date:** 2026-12-23  
**Branch:** `phase-5-glass`

## 1. Security Audits

| Check | Command / Scope | Result | Details |
| --- | --- | --- | --- |
| **RustSec Dependency Audit** | `cargo audit --file src-tauri\Cargo.lock` | **PASS (`0 vulnerabilities`)** | Loaded `1689` advisories; scanned `556` crates. Upgraded `rusqlite` (`0.32` -> `0.44.0`, `libsqlite3-sys 0.41.0`) to patch `RUSTSEC-2026-0459` and `ringbuf` (`0.4.8` -> `0.5.3`) to patch `RUSTSEC-2026-0293`. Only 3 unfixable transitive `unmaintained` warnings (`chrono`, `instant`, `paste`). |
| **npm Audit** | `npm ci` / `npm audit` | **PARTIAL (`2 high` dev-only)** | Reported `2 high severity vulnerabilities` in dev dependencies after `npm ci` lockfile restore. |
| **Local Playback Path Guard** | `Database::is_local_path_authorized` | **PASS** | `play_queue_rejects_unindexed_local_path` passes. |
| **Artwork Cache Isolation** | `validate_artwork_path` | **PASS** | `artwork_path_blocks_traversal` passes. |
| **CSP & Capabilities** | `tauri.conf.json`, `capabilities/default.json` | **PASS** | `img-src` allows `https:` with `onError` fallback; `connect-src` restricted to Audius, LRCLIB, MusicBrainz, ListenBrainz, Jamendo. |
