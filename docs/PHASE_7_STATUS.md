# Phase 7 status

The baseline below is historical. The audio-first update at the end supersedes the initial Jamendo policy and test counts.

**Date:** 2026-12-25  
**Branch:** `phase-7-product`  
**Base:** Phase 6 commit `58097af25649ba44cca94105ec4fea9b1e95d6ca`

This is an in-progress milestone record. Historical completion reports are not treated as current evidence.

## Verified slices

| Area | Status | Evidence |
|---|---|---|
| Windows app startup | PARTIAL | `npm run tauri dev` built and opened the native app earlier in this work. Search-to-play, tray, SMTC, device changes and DPI variants were not exercised. |
| Burgundy Rose shell and theme | PARTIAL | Native Home and Settings were inspected. Semantic Burgundy Rose palette, light/dark switch, rose range controls and text sizing are in code. Full screen-by-screen review is outstanding. |
| Frontend tests/build | PASS | `npm test`: 6 passed. `npm run build`: TypeScript check and Vite build passed; 261.21 kB JS, 71.97 kB gzip. |
| Rust offline tests | PASS | `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline`: 24 unit, 3 integration passed; 1 live Audius test ignored. |
| Test integrity | PASS | Progressive stream integration uses generated WAV data and a loopback server. The invalid-ID check is local and does not call Audius. |
| Jamendo result permission and attribution | PARTIAL | Adapter now requires per-track `audiodownload_allowed=true` and a canonical Creative Commons license URL, passes the license and track URL to the frontend, and no longer calls the genre “Creative Commons.” Deterministic tests pass. No owner Jamendo app ID was available, so live access and terms for PulseWave’s deployment remain unverified. |
| Archive/Wikimedia source evidence | PARTIAL | Recognized rights results carry a license basis and source URL. Source evidence is not yet persisted with remote library records; this does not establish the rights of every recording. |
| Search and playback | NOT TESTED | No real remote result was played in this milestone. A successful provider response alone is not a playback or rights test. |
| Recommendation/scrobble lifecycle | NOT TESTED | Native qualified listening sessions, retry and exactly-once scrobbling remain unresolved. |
| Security, package audit, soak and release | NOT TESTED | No audit, two-hour soak or package/release gate has been run. No dependency was installed and no release was published. |

## Current changes

- Replaced random remote IDs with required persistence before queueing remote results.
- Added backwards-compatible optional `playbackKind`, `rightsBasis` and `provenanceUrl` IPC fields. Search cards distinguish live radio, open-license-reported results and generic provider streams; they state when recording identity is unverified and expose source details where supplied.
- Jamendo now excludes results when permission is false/missing, or the license URL is absent/noncanonical. Evidence comes from the track response rather than a generic genre label.
- Internet Archive and Wikimedia filters require recognized license metadata; their source and license evidence is surfaced in search.
- Search debounce is 180 ms; library loading renders core tracks first and fetches secondary data in the background. Stable callbacks and memoized lists reduce avoidable list work.
- Burgundy Rose semantic tokens, accessible light/dark switch behavior, reduced-motion switch styling and dynamic rose palette are applied to the existing component system.
- README and baseline record now describe the current architecture and source limitations.

## Remaining high-priority work

1. Persist source evidence (license/permission, provenance, playback kind and identity confidence) in a backwards-compatible SQLite migration and retrieve it with remote tracks. Validate access again at playback time, and retain attribution in library/history views.
2. Add provider contract tests with loopback fixtures for Jamendo permissions, Archive file metadata, Wikimedia attribution, URL redirects/expiry, resolver errors and cancellation. Validate provider-specific response identity separately from authorization.
3. Run live tests only with owner-authorized provider configuration. Jamendo requires an owner-created developer application/client ID; do not embed the documented testing ID in the product. Validate current free/API usage terms and produce a reproducible source coverage matrix.
4. Finish search-to-play, queue, seek, persistence, source error and recommendation workflows. Move qualified scrobble session accounting to native playback lifecycle with opt-in and exactly-once handling.
5. Inspect and verify all major Burgundy Rose screens, window sizes and DPI settings, keyboard controls, accessible names/contrast, reduced motion and background/minimized behavior.
6. Run remaining Windows acceptance, security audit, migration/soak and release gates from `CODEX_START.md`. Keep any unavailable host/provider gate explicitly blocked or not tested.

## Official provider references reviewed

- Jamendo says `audiodownload_allowed` indicates whether an application may offer the track download, and warns that the field and download URL must be honored. [Jamendo tracks API](https://developer.jamendo.com/v3.0/tracks) and [tracks file API](https://developer.jamendo.com/v3.0/tracks/file).
- Jamendo requires an application client ID; its public test ID is explicitly limited to read API testing and is not used by PulseWave. [Jamendo authentication](https://developer.jamendo.com/v3.0/authentication).
- Wikimedia requires per-file attribution and license handling. [Wikimedia Commons reuse guidance](https://commons.wikimedia.org/wiki/Commons%3AReusing_content_outside_Wikimedia/en).
- Audius documents API search and streaming; a stream endpoint does not independently prove a matching recording or its rights. [Audius developer overview](https://docs.audius.co/developers/introduction/overview/).
# Audio-first verification update

The Windows QA build indexed one generated non-musical PCM WAV. Library search, playlist creation, adding the track, liking it, playlist playback and the one-entry queue were observed. The full-screen player showed advancing time. Home displayed generated mixes. A single entry cannot demonstrate recommendation quality, queue handoffs or cross-device sync.

MusicBrainz returned metadata for Belageddu (Vijay Prakash), Inkem Inkem Inkem Kaavaale (Sid Sriram) and Hello (Adele). Hindi and Tamil requests returned HTTP 503. This is a small query sample, not a catalogue coverage estimate. No mainstream full-track audio stream was verified.

| Source | Access and resolution | Audio evidence |
|---|---|---|
| Local and personal servers | Indexed files; owner-configured OpenSubsonic or Jellyfin credentials. Coverage depends on the library. | Local PCM passed. Personal servers untested. |
| [MusicBrainz](https://musicbrainz.org/doc/ISRC) | Public metadata. Recording IDs, lengths, releases and available ISRCs support matching. Multiple recordings can share similar tags. | No audio. |
| [Jamendo](https://developer.jamendo.com/v3.0/tracks) | Developer client ID. Search and re-resolution use audio, a separate field from download permission. Check the current [non-commercial plan](https://developer.jamendo.com/v3.0) before deployment. Show creator, provider and source link under the [terms](https://devportal.jamendo.com/api_terms_of_use). | API offers 96 kbps and VBR MP3, Ogg and FLAC. PulseWave requests VBR MP3. Offline policy fixtures passed. Live stream unresolved without a client ID. |
| [Audius](https://docs.audius.co/sdk/tracks/) | Check per-track streaming access and gates. Uploader and title alone cannot establish recording identity. | Live test skipped. |
| [SoundCloud](https://developers.soundcloud.com/blog/api-streaming-urls/) | Restricted client access. Distinguish blocked, preview and playable. | AAC decoding alone does not implement HLS delivery. No new adapter. |
| [Spotify](https://developer.spotify.com/documentation/web-playback-sdk/) and [Apple Music](https://developer.apple.com/musickit/) | Provider-controlled playback with account entitlements. | No verified free native WASAPI recording stream. |
| Radio, archival collections and Commons | Live programming or individually licensed items. Item metadata can encompass multiple recordings, versions or unrelated files. | No exact mainstream source established. |
| [Official YouTube embed](https://developers.google.com/youtube/iframe_api_reference) | User-selected Videos tab only. | Separate video controls. No audio extraction. |

The production web build and eight frontend tests passed. The locked offline Rust run passed 30 unit and three integration tests. The live Audius test was skipped. Light and dark Home, library, playlist, queue, lyrics, equalizer and full now playing were inspected in the desktop session. The native screen audit was interrupted. The last row-width, mix deduplication and playlist-dialog changes need a fresh desktop check. The regional Hindi and Tamil audio outcome remains unknown.

Reference roles: Meld's TrackMatcher separates scoring from playback resolution. Metrolist maintains queue entries independently of the engine. PulseWave keeps its Rust controller, native decoder, CPAL and WASAPI, with separate matching, source resolution and queue checkpoint modules.
