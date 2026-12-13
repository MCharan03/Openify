# PulseWave — Phase 2 Security & License Report

## 1. Dependency Security Audits
* **Frontend (`npm audit --audit-level=moderate`)**: **PASS** — **`found 0 vulnerabilities`**.
* **Rust (`cargo audit --file src-tauri/Cargo.lock`)**: **BLOCKED in agent shell** — `cargo-audit v0.23.0` is installed, but cloning `https://github.com/RustSec/advisory-db.git` fails inside the agent sandbox because the local proxy (`HTTPS_PROXY`) presents a root certificate not in `rustls_platform_verifier` (`invalid peer certificate: UnknownIssuer`). TLS verification was **never** disabled. Run `cargo audit --file src-tauri/Cargo.lock` from a standard user terminal to complete the RustSec check.

## 2. Security & Compliance Posture
* **TLS**: All remote HTTP clients (`AudiusSource`, `InternetArchiveSource`, `ProgressiveHttpStream`, `LRCLIB`, `MusicBrainz`) enforce strict TLS via `reqwest` + `rustls-tls`.
* **DRM & Provider Compliance**: Zero Spotify APIs, zero Widevine/EME hooks, zero ad-suppression, and strict respect for `is_streamable` / `access.stream` flags on Audius.
* **Path Traversal Guard**: `get_artwork_data_url` validates `p.starts_with(&state.artwork_dir)` before reading cached artwork bytes.
* **SQL Injection Guard**: All SQLite queries use parameterized `rusqlite::params![]`, and FTS5 queries strip non-alphanumeric characters before prefix matching.

## 3. License Compliance
* **Frontend & Backend Core**: Permissive open-source licenses (`MIT`, `Apache-2.0`, `ISC`, `BSD-3-Clause`, `MPL-2.0`). Zero GPL-3.0 code copied or linked.
