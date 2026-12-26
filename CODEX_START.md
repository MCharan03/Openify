# PulseWave — Codex project handover and Phase 7 execution roadmap

Prepared 25 December 2026 for the owner of MCharan03/Openify. Read alongside AGENTS.md and PULSEWAVE_DESIGN.md. This is a continuation, **not** a greenfield project. Historic results below are from the owner's previous implementation agent unless marked as source inspection; verify them against the actual checkout and host.

## 1. Product intent and decision hierarchy

PulseWave should provide the best practical Spotify-like *functionality* in an original desktop music experience: immediate search, dependable full-length playback, rich personal library, seamless queue, recommendations that actually play, regional Indian music discovery, good lyrics/audio tools, and an elegant design with no advertising inserted by PulseWave.

The owner specifically prioritizes completely free authorized music sources. Coverage of Kannada, Telugu, Hindi, Tamil and English is important. The catalogue is the major unresolved product risk, not memory consumption. Don't claim complete commercial coverage; authorized free provider availability and rights determine actual playable music. The previously investigated proprietary cloud catalogue is not an authorized source for free ad-free full-track playback. Do not attempt to bypass ads, DRM, paid entitlement, private API restrictions, or provider terms. If metadata or an official recording is found but not playable, make that fact clear. The goal is maximum verified useful coverage, not fabricated Spotify parity.

The owner has chosen the **05. Burgundy Rose** color combination and a fresh, premium dynamic glass UI for the whole app. See PULSEWAVE_DESIGN.md for exact colors and the visual references.

## 2. Repository and environment

| Item | Known state to verify |
|---|---|
| GitHub | https://github.com/MCharan03/Openify |
| Product | PulseWave (repository named Openify) |
| Current baseline | phase-6-functional, commit 58097af25649ba44cca94105ec4fea9b1e95d6ca (short: 58097af); owner reports pushed |
| Prior baseline branches | phase-2, phase-3, phase-5-glass; master may be older than Phase 6 |
| Local host | D:\project\Own\MusicPlayer, Windows x64 |
| Stack | Tauri v2 + Rust (MSVC), React/TypeScript + Vite/Tailwind, SQLite FTS5, Symphonia, CPAL/WASAPI, Rubato and Ringbuf |
| Known toolchain at prior checkpoint | Node 22.23.1, npm 10.9.8, rustc/cargo 1.100.1, Visual Studio 2022 BuildTools v143 + Windows SDK, WebView2 runtime |
| Release artifacts | release/PulseWave-1.0.0-rc.1-win64, 2.0.0-alpha.1/2/3, PulseWave-2.0.0-phase6-win64 (preserve existing artifacts; some may exist only on Windows) |
| Latest reported EXE | phase6/pulsewave.exe, unsigned, 19.72 MB; no guarantee binary is committed or accessible |

The prior coding shell used a sandbox HTTPS proxy whose CA failed TLS validation. The owner already installed Rust/MSVC and seeded the Cargo cache using a standard Windows terminal. Prefer `cargo ... --locked --offline` when cached; if missing, ask the owner to run a standard-terminal locked fetch. Do not disable TLS verification. Run online security audits only on properly trusted network access. Check current toolchain rather than enforce historic versions.

### Start with read-only preflight

Run appropriate commands in actual repo, e.g.:

```powershell
cd D:\project\Own\MusicPlayer
git status --short --branch
git remote -v
git branch -avv
git log -5 --oneline --decorate
git show --stat 58097af
node --version
npm --version
rustc --version
cargo --version
```

Check nested AGENTS.md, existing docs, package scripts, Cargo manifests/lockfile, Tauri config, release build paths and test setup. Do not overwrite local modifications. Establish whether baseline is available in current checkout; if needed, fetch the authorized Git remote, without destructive resets. Only after resolving uncommitted changes and confirming the base, create a new development branch such as `phase-7-product`. If an existing newer branch already contains intended work, reconcile with the owner before branching.

For baseline tests, use actual package scripts and commands appropriate to environment. Example:

```powershell
npm ci
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --manifest-path src-tauri/Cargo.toml --locked --offline
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --offline
cargo test --manifest-path src-tauri/Cargo.toml --locked --offline
```

If Cargo packages are missing and owner has direct trusted access:
```powershell
cargo fetch --manifest-path src-tauri/Cargo.toml --locked
```

For frontend-only visual work, use Vite plus clearly isolated test fixtures if native IPC is unavailable; implement against real IPC contracts, then validate native flows on Windows. During final Windows verification, build the frontend and actual release via configured Tauri scripts; use the existing executable path only after verifying build success. Don't clear user app data.

## 3. What has already been done (do not redo)

| Phase | Work previously delivered |
|---|---|
| 0 / discovery | Read-only REA analysis of installed Spotify architecture; concluded independent clean-room native music player, not a proprietary client clone. Feasibility, stack, system design and initial provider study in docs/research and docs. |
| 1 / foundation | Rust audio engine, local file indexing, FTS5 search, playlists, queue, React desktop shell, Audius feasibility, native compilation and playback tests. Fixed early EOF ring-buffer drain. |
| 2 / expanded player | Progressive HTTP/Range streaming, bounded buffer/retries/cancellation, unified providers, explore/artist/album views, lyrics/full-screen/mini-player, 10-band EQ, resampling, normalization/spectrum, ListenBrainz/metadata foundations, Windows SMTC and tray. |
| 3 / regional and reliability | Kannada/Telugu/Hindi/Tamil/English search and transliteration improvements, Radio Browser, folder watcher, playlist export, listening statistics, balance/mono and callback locking fix. |
| 4 / packaging | 1.0.0-rc.1 unsigned portable/installer and SBOM. Manual 2-hour soak, sleep/resume and Bluetooth/headphone disconnect not completed; Rust audit blocked then. |
| 5.0 / feasibility | Mainstream free catalogue limitations identified. Decision: prioritize free/open and self-hosted sources; opt-in metadata/recommendations rather than proprietary Spotify cloud access. |
| 5.1–5.3 / UI and discovery | Soft Light Dynamic Glass UI throughout, dynamic artwork palette cache, custom titlebar, render profiles, Jamendo adapter and gated SoundCloud, hybrid ListenBrainz/MusicBrainz/local ranking. Later fixed dark theme, clipping, art fallback/CSP, blur memory regression; security dependency updates; prior 2.0.0 alpha releases preserved. |
| 6.0 / current baseline | SourceResolver at actual playback including queue transitions; real OpenSubsonic/Jellyfin search; stable DB identities for remote tracks; qualified ListenBrainz scrobble; stricter recording matches; preference migration; Cargo.lock committed; Wikimedia source; functional QA. |

Phase 6 report states: Vitest 5/5; Rust unit 21/21; deterministic-seeming E2E 3/3 with one ignored live Audius test, then explicit live run 1/1, startup 1.536 s; production frontend build 260.84 kB JS. Treat these as previous claims, not fresh results. The live catalogue check reported 50 specific mainstream tracks (10 per target language), 0 official exact masters found on tested Audius/Internet Archive/Wikimedia sources, 16 variants/unofficial matches, 34 misses. This is not proof of permanent global unavailability: Wikimedia was temporarily overloaded, Jamendo/SoundCloud not configured; query method and rights evidence need checking.

## 4. Source map and evidence to review

Read relevant docs as available; prior docs include PHASE_6_0_REMEDIATION_REPORT.md, CATALOGUE_50_SONGS_MATRIX.md, catalogue_50_raw.txt, JAMENDO_SOUNDCLOUD_REGISTRATION_GUIDE.md, PHASE_5_3_ACCEPTANCE.md, PROVIDER_CAPABILITY_MATRIX.md, CLOUD_RECOMMENDATION_REPORT.md, STREAMING_ARCHITECTURE.md, AUDIO_ENGINE.md, ARCHITECTURE.md, KNOWN_ISSUES.md, SECURITY_REPORT.md, REQUIREMENTS_TRACEABILITY.md, E2E_TEST_REPORT.md and USER_GUIDE.md. Follow real filenames in checkout; some reports may be untracked/local only.

| Area | Relevant path |
|---|---|
| React shell / orchestration | src/App.tsx |
| UI components | src/components/{Sidebar,TrackList,PlayerBar,TitleBar,ArtworkImg,QueueDrawer,LyricsDrawer,EqPanel,NowPlayingFull,MiniPlayer}.tsx |
| Theme/tokens | src/styles/glassTokens.css, src/index.css, src/services/dynamicThemeEngine.ts |
| Bridge/types | src/services/api.ts, src/types/music.ts |
| Native commands + lifecycle | src-tauri/src/{commands,lib,models,error,os_integration}.rs |
| Playback, resolver, streaming, DSP | src-tauri/src/playback/mod.rs, src-tauri/src/audio/{mod,stream,dsp}.rs |
| Providers | src-tauri/src/sources/mod.rs |
| Persistence / scanning | src-tauri/src/db/mod.rs, src-tauri/src/indexer/mod.rs |
| Search / recommendations / metadata | src-tauri/src/search/mod.rs, src-tauri/src/recommendations/mod.rs, src-tauri/src/lyrics_meta/mod.rs |
| Tests, config | src/App.test.tsx, src-tauri/tests/integration_e2e.rs, src-tauri/tauri.conf.json, package.json, src-tauri/Cargo.toml and Cargo.lock |

### Concrete follow-up findings to verify against current HEAD

Earlier source inspection of 58097af identified the following (line numbers may change):

- `playback/mod.rs` around resolver/start_track: explicit provider routing exists, but permissive generic HTTP fallback warrants host/scheme/redirect checks, prevention of unsafe remote/local URL confusion, and strict provider validation. Support explicitly authorized configured local HTTP media servers without blanket arbitrary trust. Inspect Range, cancellation, response-size, timeout, network retry and credential propagation.
- `sources/mod.rs` Internet Archive: license URL may be translated into genre/metadata rather than enforced; first audio file can be picked incorrectly. Represent item AND specific audio file identity; verify the chosen recording and rights basis before offering stream. Do not assume all archive uploads are public domain. Wikimedia: do not default missing license to "Open License"; validate license/provenance and permitted stream origin independently. Never infer copyright from title or service accessibility.
- `sources/mod.rs` / resolver: SoundCloud field exists but no enabled resolver match; maintain disabled with clear reason until a genuinely free, supported, authorized integration is verified. Do not use a paid key or scrape service. OpenSubsonic/Jellyfin adapters must be verified against controlled fixtures and owner-authorized instance when available.
- `App.tsx`: remote negative random ID catch fallback can undermine likes/history; remove production random IDs. If persistence fails, fail gracefully or use explicit transient non-persistable identity. Inspect frontend/native state reconciliation.
- `App.tsx` scrobble/track progress: prior timer qualifies after min(duration/2, 240s) for tracks >=30s, but frontend timer is not authoritative when WebView is destroyed or app is minimized. Implement native playback-session listening events and exactly-once submission with opt-in, retries, repeat/seek/pause handling. Validate `record_play` semantics; request-to-play is not a completed listen.
- `recommendations/mod.rs`: strict normalized title/artist matching is good but duration often None and threshold/comment disagree. Use available MBID/ISRC, normalized artist/title, version and duration tolerance; recording identity and rights evidence are independent; reject unrequested covers/remixes/live versions where the user wants studio originals.
- `integration_e2e.rs`: previous so-called offline suite still appears to probe an invalid remote Audius ID; progressive HTTP test may exit successfully if a temp MP3 is missing. Replace with deterministic non-musical generated audio and a loopback fixture server; missing fixture must fail. Separate opt-in live tests and don't fetch unauthorized recordings. A genuine live failure must be reported; no hidden fallback.
- Recheck current npm/Rust audits (Phase 5.3 reported two high dev-only npm advisories, three unmaintained crate warnings; Phase 6 current status is not established here). Recheck CSP path validation, artwork caching, API response sanitization and secure credential storage. Never disable TLS to resolve network issues.
- Read current README; old master/Phase 1 instructions have been seen previously. Align current documentation with actual providers, configuration, commands and limitations.

Do not blindly apply each observation if later commits already fix it. Document evidence and remaining issues, then implement the relevant changes.

## 5. Phase 7 execution plan — functional product first, then premium integrated UI

### 7A. Reproducible baseline, music-source reality and source integrity (P0)
1. Inspect current branch, source and test baseline. Create/update a concise baseline and decision log (not dozens of new reports).
2. Verify current official API/provider terms and free-tier availability with primary documentation. Identify allowed endpoints, rights/provenance, limits, registration and user consent. Do not invent a provider because a URL returns audio.
3. Build a source capability manifest and normalized search/playability model with stable `source + external_id` identity, title, artist, release/version, duration, optional MBID/ISRC, provenance, rights basis, playback kind, and provider errors. Use additive migration and backwards-compatible IPC/types.
4. Separate exact matching from availability: playable authorized full track, metadata-only/unavailable, explicitly labeled variant, live station, and preview (only if offered and authorized). Always verify playback at play time. Cache safe metadata and provider health; respect TTLs and rate limits.
5. Fix P0 resolver identity and test integrity issues, credential handling, source error paths, and rights eligibility. Add test cases for license unknown, mismatch, cover, expired URL, retry and cancellation.

**Provider strategy**
- Local / Navidrome (OpenSubsonic) / Jellyfin: first-class user-authorized library; direct full-track playback only as configured and allowed.
- Audius: artist-authorized streamable tracks using documented access; correct access flags, not assumptions about unrelated commercial originals.
- Jamendo: inspect current free noncommercial tier and permitted streams; use a user-registered free client ID if currently available. Request user registration if necessary; do not hardcode or log secrets.
- Internet Archive and Wikimedia Commons: offer only rights-verified specific recordings, not indiscriminate audio crawling. Preserve individual source attribution and licenses. Respect rights of recordings as well as compositions.
- Radio Browser: live stations only, as clearly separate discovery mode; do not promise station broadcasts are ad-free or on-demand.
- Additional providers: evaluate official lawful free sources, e.g. open artist catalogs, public-domain recording collections or authorized Creative Commons catalogs, only after verifying rights and official playback permissions. Not allowed: arbitrary scraping, unofficial audio mirrors, protected music extraction, subscription bypass, or routes dependent on paid access.
- MusicBrainz/Cover Art Archive/LRCLIB/ListenBrainz: metadata/lyrics/recommendations only as terms and data availability allow. Respect artwork/lyrics rights and attribution. ListenBrainz scrobbling is opt-in (off by default; private token handling).
- Spotify/Apple Music/YouTube/SoundCloud paid or restrictive APIs: not default full-track backends. Don't add these in Phase 7 or circumvent restrictions.

### 7B. Playback, library and discovery quality (P0)
- Optimize parallel provider search with debounce/cancel, Unicode-safe multilingual input, normalized deduplication, understandable partial-failure status, exact-first ranking and relevant deterministic fallback suggestions.
- Curated test matrix: known rights-verified positives for each provider where available; local fixtures for all five languages; separate mainstream request benchmark with genuine misses, identity mismatches, authorized exact results and reasons. Reuse prior 50-song list when appropriate. No downloads of protected music for benchmarking. Distinguish inability to test from miss. Show per-provider evidence and date.
- Search to play in one click for eligible tracks. Resolve and start actual media, progress based on audio state, reliable queue continuation, pause/resume/seek/range and next/previous; validate buffering/recovery, offline and unavailable states. Prevent double plays, invalid IDs and stale events. Retain local library and playlists, likes, history, import/export; ensure transactional persistence and migration.
- Complete recommendation work: local qualified taste history, language preferences, available ListenBrainz/MusicBrainz metadata integration, explainable ranking, deduped playable mixes. Resolve candidate against authorized sources; never present metadata as playable. Useful initial discovery with no history and no account. Native scrobble session lifecycle.
- Test all supported provider pathways; distinguish controlled fake server protocol tests from real network playback. No real credential required for deterministic tests. Avoid adding heavy services unless clear product benefit.

### 7C. Burgundy Rose visual overhaul (P1, coordinate with 7A/7B)
Read PULSEWAVE_DESIGN.md, inspect all three links and supplied video if accessible. Take honest before screenshots and create a functional internal design test screen or prototype using actual reusable components and test data. Apply the selected atmosphere and interaction system to the entire existing application. Rebuild layout and component hierarchy where needed, not just CSS colors. Use existing controls and native IPC; no non-functional decorative controls or fake music.

Start with shell/home/search/player (test play from search end-to-end), then library/artist/album/playlist, now playing/queue/lyrics/EQ, and settings/mini-player/native window states. Verify each screen as it is connected to real data. Preserve key keyboard workflows; add accessible states, responsive layouts, failure messaging, reduced motion and theme consistency. The user has already chosen the visual direction; do not stall with an unnecessary design-option survey, but show meaningful screenshots for review and list any additional design assumptions.

### 7D. Release hardening and actual acceptance (P0)
- Run native Windows build and user-facing scenarios. Check DPI at 100%/125%/150%, normal/minimum/maximized window, media shortcuts, tray hide/restore, background playback, device change, Bluetooth/headphone disconnect, Windows sleep/resume. Record manual tests separately; if no host access, provide owner steps and mark NOT TESTED.
- Run two-hour soak with authorized fixture/user-provided music, network interruption/reconnect, memory/leak observation, database migration from copied/synthetic prior data. Test stream retry, seek, no corrupted playback state, no DB loss. Report physical hardware tests honestly; no demand to beat arbitrary RAM threshold.
- Verify versions/lockfiles, audits, production dependencies, attribution/license notices, SBOM, checksums and repeatable packaging. Do not sign with unknown certificates; do not publish or push unless authorized. Preserve prior releases and create distinct new pre-release package only after gates pass, e.g. 2.0.0-beta.1 if justified. If blockers remain, keep alpha/pre-release and record gaps.
- Update README, user guide and an acceptance matrix with test commands, date, scope, PASS/FAIL/PARTIAL/BLOCKED/NOT TESTED, evidence and remaining blockers. No misleading commercial catalogue promise.

## 6. Required acceptance matrix

| Gate | Pass condition |
|---|---|
| Source truth | Every playback path uses allowed provider-specific resolution and a documented rights/permission basis; unavailable/unknown results never masquerade as playable. |
| Catalogue usefulness | Real source results are categorized, reproducible and benchmarked by target language; report genuine verified exact matches, variants, metadata-only, misses and blocked sources separately. |
| Daily use | Search -> eligible track plays -> pause/resume -> seek if supported -> next/previous -> like/add playlist -> restart and state restored; test local + enabled remote provider. |
| Provider configuration | Local works without network/account; free registration and unavailable provider state are clear; no paid dependency or secret leakage; correct error recovery. |
| Recommendation integrity | Qualified listening history, stable IDs, opt-in scrobbling, explainable mixes and playability resolution; accurate duplicate/variant handling. |
| Visual quality | All core screens share Burgundy Rose tokens; real album art where allowed, polished layout/motion, clear contrast, responsive DPI, keyboard accessibility; actual screenshots. |
| Reliability | Tests are real, reproducible, no silent skip or simulated production success; controlled stream fixture, explicit live tests; no regressions in prior features. |
| Security/release | Audits and security findings addressed or disclosed; preserve data, old releases, lockfile, no TLS bypass; actual build and packaging verification. |

## 7. Codex workflow and reporting

Keep work progressing through the roadmap without asking to approve every minor code change. Pause for real owner decisions (credentials, unavailable references/host inputs, material architecture changes, legal/service enrollment, destructive actions, or a conflict with the owner’s existing work). If a cloud Codex environment cannot compile Windows Tauri or access native hardware, continue with supported offline/backend/frontend work and explain the exact Windows-only validation needed; do not claim native tests passed.

At the end of each milestone, provide a brief report with user-visible functionality, specific code files, exact tests and evidence, catalogue matrix changes, screenshots when relevant, unresolved limitations, and proposed next slice. Commit only clean, scoped code with tests if the owner authorizes commits; do not automatically push. Avoid continuously expanding the reporting surface instead of shipping features.

**First response / first work:** confirm observed checkout and baseline, distinguish historical claims from what was independently verified, identify critical functional gaps and a focused execution plan. Then begin Phase 7A on the correct branch; proceed to 7B and 7C in testable increments, prioritizing the real app over report writing.
