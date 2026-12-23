# Requirements Traceability Matrix — PulseWave 1.0.0-rc.1

| Req ID | Milestone | Requirement | Implementation Evidence | Verification Status |
| --- | --- | --- | --- | --- |
| REQ-01 | M4.0 | Baseline checkpoint & branch | Git tag `phase-3-baseline`, branch `phase-4` | **PASS** |
| REQ-02 | M4.1 | Multilingual catalogue reality check (20 queries) | Audius + Radio Browser live queries (`docs/MUSIC_CATALOGUE_COVERAGE.md`) | **PASS** |
| REQ-03 | M4.2 | Local path authorization & traversal blocking | `Database::is_local_path_authorized` (`src-tauri/src/db/mod.rs`), `validate_artwork_path` (`src-tauri/src/commands.rs`) | **PASS** |
| REQ-04 | M4.2 | Dependency security audit | `npm audit` -> `0 vulnerabilities`; `cargo audit` blocked by sandbox proxy (`UnknownIssuer`) | **PARTIAL** |
| REQ-05 | M4.3 | Lock-free audio status & DSP controls | `AtomicU8` status, `mono` downmix, `crossfade_ms` fade-in (`src-tauri/src/audio/mod.rs`) | **PASS** |
| REQ-06 | M4.3 | Multi-band EQ, Balance, Preamp, ReplayGain, Speed | `src-tauri/src/audio/mod.rs`, `src/components/EqPanel.tsx` | **PASS** |
| REQ-07 | M4.4 | Progressive HTTP streaming & live radio | `8 MiB` sliding buffer (`src-tauri/tests/integration_e2e.rs` `m3_5_...`) | **PASS** |
| REQ-08 | M4.5 | Playlist CRUD, M3U8 export, missing-file pruning UI | `src/components/TrackList.tsx`, `src/App.tsx` | **PASS** |
| REQ-09 | M4.6 | Release binary & WebView2 memory/startup profiling | `pulsewave.exe` (`18.94 MB`), `1,152 ms` cold startup, `432.02 MB` WS / `198.46 MB` priv | **PARTIAL** |
| REQ-10 | M4.7 | Automated E2E + manual soak/hardware tests | 19/19 Rust + 4/4 Vitest PASS; 2h soak, suspend/resume, BT disconnect NOT TESTED | **PARTIAL** |
| REQ-11 | M4.8 | Windows package, installer, SBOM, checksums | `release/PulseWave-1.0.0-rc.1-win64/` (`install.ps1`, `uninstall.ps1`, `SBOM.json`, `SHA256SUMS.txt`) | **PASS** |
| REQ-12 | M4.9–M4.10 | Production docs & honest `1.0.0-rc.1` release gate | `docs/PHASE_4_ACCEPTANCE.md`, `RELEASE_NOTES.md`, `CHANGELOG.md` | **PASS** |
