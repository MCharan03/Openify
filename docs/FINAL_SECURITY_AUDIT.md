# Final Security Audit — PulseWave 1.0.0-rc.1

**Audit Date:** 2026-12-13  
**Branch:** `phase-4`  
**Release Gate Status:** **CONDITIONAL (`1.0.0-rc.1`)** — all application-level security findings resolved; `cargo-audit` advisory database fetch blocked by sandbox proxy (`UnknownIssuer`).

## 1. Dependency Audits

| Check | Command | Result | Notes |
| --- | --- | --- | --- |
| npm Audit | `npm audit --audit-level=moderate` | **PASS** (`0 vulnerabilities`) | 271 npm packages in `package-lock.json` |
| RustSec Audit | `cargo audit --file src-tauri/Cargo.lock` | **BLOCKED / NOT TESTED** | `cargo-audit v0.23.0` installed; `git clone https://github.com/RustSec/advisory-db.git` failed with `invalid peer certificate: UnknownIssuer` behind sandbox `HTTPS_PROXY`. Must run on unrestricted host before promoting to `1.0.0`. |
| TLS Policy | Code & `Cargo.toml` inspection | **PASS** | `reqwest` uses `rustls`; `danger_accept_invalid_certs` is never used. |

## 2. Filesystem & Path-Traversal Hardening

### 2.1 Local Playback Authorization (`Database::is_local_path_authorized`)
- **Finding (M4.0)**: `play_queue` previously accepted arbitrary `file_path` strings for `source == "local"` without checking whether the path belonged to the indexed library or watched folders.
- **Remediation (M4.2)**:
  - Implemented `Database::is_local_path_authorized(&self, file_path: &str) -> bool` in `src-tauri/src/db/mod.rs`.
  - Rejects any path containing `Component::ParentDir` (`..`).
  - Canonicalizes the target path and verifies it either matches an indexed row in `tracks` or resides under a canonicalized directory in `watched_folders`.
  - Enforced in `PlaybackController::start_track` (`src-tauri/src/playback/mod.rs`).
- **Verification**: `play_queue_rejects_unindexed_local_path` unit test -> **PASS** (`cargo test --offline`).

### 2.2 Artwork Cache Isolation (`validate_artwork_path`)
- **Control**: `validate_artwork_path` in `src-tauri/src/commands.rs` rejects `Component::ParentDir`, canonicalizes both `artwork_dir` and the requested file path, and verifies `canon.starts_with(&canon_base)`.
- **Verification**: `artwork_path_blocks_traversal` unit test -> **PASS**.

### 2.3 SQL Injection & Input Validation
- All SQLite queries in `src-tauri/src/db/mod.rs` use parameterized `rusqlite::params![]` bindings; FTS5 query tokens are sanitized.

## 3. Tauri Capabilities & CSP
- Tauri v2 capabilities (`src-tauri/capabilities/default.json`) restrict IPC commands to explicitly registered handlers and avoid arbitrary shell execution.
- No provider API keys or secrets are hardcoded in the frontend bundle (`dist/assets/index-C4u4ra1t.js`) or source tree.

## 4. Required Action Before `1.0.0` GA
Run on a host with direct TLS access to GitHub:
```powershell
cargo audit --file src-tauri/Cargo.lock
```
