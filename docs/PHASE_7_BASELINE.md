# Phase 7 baseline and first verified slice

**Date:** 2026-12-25  
**Checkout:** `phase-7-product`, created from `phase-6-functional` at `58097af25649ba44cca94105ec4fea9b1e95d6ca`.  
**Scope:** Independent checkout inspection and source integrity fixes. No release, push or dependency installation.

## Repository and history

The working tree was clean for tracked files at Phase 6 HEAD. `origin/phase-6-functional` points to the same commit; the remote branches inspected were Phase 1 through Phase 6, with no later branch. The supplied `AGENTS.md`, `CODEX_START.md` and `PULSEWAVE_DESIGN.md` are untracked workspace files and were preserved. The repository history contains the Phase 1, 2, 3/4, 5.3 and 6 checkpoints. Earlier phase descriptions and reports are historical claims; they were not re-run as Phase 7 evidence.

The implementation remains Tauri v2 + Rust, React/TypeScript/Vite, SQLite/FTS5, Symphonia/CPAL, progressive HTTP streaming and the existing provider adapters. The Burgundy Rose token system and dynamic theme engine already exist. The attached 10.12-second video was directly inspected at one-second intervals: the theme control moves while the lighting transitions from pale reflective material to a dark glass treatment. That is reference guidance, not an asset copied into the app.

## Fresh baseline evidence

Commands run before implementation:

| Command | Result |
|---|---|
| `npm test` | PASS, 5 tests |
| `npm run build` | PASS; Vite 6.4.6, 260.84 kB JS / 71.79 kB gzip |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | FAIL; existing formatting differences in `db/mod.rs`, `playback/mod.rs`, `recommendations/mod.rs`, `sources/mod.rs`, and `tests/integration_e2e.rs` |
| `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` | PASS, 21 unit tests and 3 integration tests; 1 live Audius test ignored |

After the first source-integrity slice:

| Command | Result |
|---|---|
| `npm test` | PASS, 5 tests |
| `npm run build` | PASS; 260.41 kB JS / 71.64 kB gzip |
| `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` | PASS, 22 unit tests and 3 integration tests; 1 live Audius test ignored |

The touched Rust files were formatted. A final `cargo fmt --check` still fails only on pre-existing formatting differences in `db/mod.rs`, `playback/mod.rs` and `recommendations/mod.rs`; those unrelated files were left untouched. The Tauri development app built and launched on Windows in offline mode, and its home/navigation/search/theme/player controls were visible in the accessibility tree. No playback, provider, DPI, tray, sleep/resume or device-change behavior was exercised.

## Changes in this slice

- Removed the random negative-ID fallback for remote results. Search playback and remote recommendation playback now require successful persistence before a queue can be formed; failures are reported in the UI.
- Internet Archive search now excludes items without a supported CC0/CC BY/CC BY-SA/public-domain license URL. Playback resolution rechecks the item license and requires a non-empty supported audio file with a safe filename before forming a URL.
- Wikimedia audio results without a recognized reusable license are excluded instead of being labeled `Open License`. A focused unit test covers missing, restrictive and supported license labels.
- Replaced the progressive-stream test's optional temp MP3 with a generated WAV test signal. Removed an Audius network request from a test that claimed to be offline.
- Updated the README to match the multi-provider architecture and state source limitations.

## Limits and next slice

- Internet Archive rights are item metadata and may not prove the recording or every constituent file's rights. Search has no attribution/rights object in its shared result model yet; do not treat the current filter as a complete source-capability manifest.
- Wikimedia's user-facing license/author attribution flow is incomplete. Recognized license labels alone do not implement all license obligations.
- Audius streamability and uploader claims do not independently establish a commercial recording's identity or rights. Jamendo live access, personal-server flows, provider health, and multilingual authorized positive results remain unverified.
- Current integration coverage still does not cover provider redirects, expired links, credentials, cancellation or retry behavior comprehensively. Recommendation scrobbling still relies on frontend timing.
- Official Wikimedia reuse guidance says each file has its own license and attribution requirements; those requirements need a real UI path. See [Wikimedia Commons reuse guidance](https://commons.wikimedia.org/wiki/Commons%3AReusing_content_outside_Wikimedia/en). Audius documents REST search and streaming endpoints, but a permitted stream endpoint alone does not prove a recording is an authorized exact match; see [Audius developer overview](https://docs.audius.co/developers/introduction/overview/).

## Follow-up verified slice

See [Phase 7 status](PHASE_7_STATUS.md) for the current milestone matrix. After the first slice, the shared remote-result IPC contract gained optional playback kind, rights basis and provenance fields with a regression test for old payloads. Search cards now distinguish live radio, open-license-reported results and provider-reported streams, and avoid inferring “Indie / Remix” from a non-exact match. The selected Burgundy Rose work and performance changes are also listed there.

The Jamendo adapter had been discarding `audiodownload_allowed` and reporting every returned track as “Creative Commons.” It now requires the API permission flag to be explicitly true, requires a canonical Creative Commons license URL, retains that URL and the Jamendo track page in the result, and no longer puts a license string in the genre field. This is still only a partial source-integrity fix: live credentials and playback were not tested, and evidence is not persisted after a remote result is saved to the library.

Latest local checks: `npm test` passed 6/6; `npm run build` passed (261.21 kB JS / 71.97 kB gzip); `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` passed 24 unit and 3 integration tests, with 1 live Audius test ignored. Full gate status and remaining work are in `docs/PHASE_7_STATUS.md`.
