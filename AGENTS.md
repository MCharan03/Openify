# PulseWave / Openify — instructions for coding agents

## Mission

Evolve the existing Windows desktop music player PulseWave into a complete, dependable, premium consumer music app. The repository is Openify; the installed product remains PulseWave unless the owner decides otherwise.

**Owner's priority order:** (1) genuinely playable music availability through completely free, authorized sources, (2) reliable search, playback, library and recommendations, (3) a fresh premium Burgundy Rose dynamic-glass interface throughout the application, (4) stability, security and accessibility, (5) performance where it materially affects the experience. Do not spend another phase chasing arbitrary RAM numbers.

## Source of truth and startup

- Repository: https://github.com/MCharan03/Openify
- Known Phase 6 baseline: branch `phase-6-functional`, commit `58097af` (full SHA in CODEX_START.md). Inspect actual HEAD, remote branches, worktree and existing AGENTS files before changes; do not assume master is current. If the baseline is unavailable, investigate and report rather than reset.
- Owner's Windows working directory: `D:\project\Own\MusicPlayer`. Adapt paths to the actual environment.
- Read `CODEX_START.md` and `PULSEWAVE_DESIGN.md` first, then the relevant repo documents and implementation. The code and current verified tests take precedence over historic reports.
- Preserve previous releases, Git history, lockfiles and personal library data. No force-push, destructive DB changes, deletion of user work, credential changes, paid-service enrollment, or release publication without specific authorization. Never commit secrets, personal media, or large generated build directories. Do not push unless asked.
- Use a new phase branch after checking the baseline and any current owner changes. Suggested: `phase-7-product`. Do not silently reset or discard work.

## Architecture

Keep Tauri v2 + Rust backend, React/TypeScript/Vite frontend, SQLite/FTS5 library, and native Symphonia/CPAL/WASAPI playback, Rubato DSP and progressive HTTP streaming. Improve existing modules incrementally; a rewrite or new framework needs compelling evidence and approval. Existing providers and state must not regress.

Use a provider capability model that distinguishes metadata, independently verified recording identity, actual authorized playable full-track availability, preview, live radio, and unavailable states. A provider's HTTP 200, matching title, or apparently streamable URL alone is not proof of either recording identity or authorization.

## Non-negotiable music-source boundaries

- No ads introduced by PulseWave. Prioritize free authorized full-length tracks: artists' authorized uploads, explicitly licensed open music, public-domain performances with verified recording rights, and the user's lawful local/self-hosted libraries.
- Do not retrieve copyrighted music from unauthorized sources; no undocumented Spotify private endpoints, DRM/access-control circumvention, ad skipping/removal, session-cookie/token extraction, YouTube audio ripping or other provider restrictions evasion. Do not use third-party code as a workaround for those restrictions.
- Do not promise the entire Spotify catalogue free or conflate metadata with playable music. A full-track result must have a provider-permitted stream and correct recording identity, with provenance/rights basis recorded. Treat unknown licensing as unknown, not open.
- MusicBrainz and ListenBrainz are discovery/metadata/recommendation services, not full-track audio sources. Radio is a live station, not on-demand. Do not substitute covers, remixes, slowed edits or previews for requested originals silently.
- Respect provider terms, attribution, rate limits, OAuth, opt-in telemetry and geographic restrictions. Avoid paid providers for the default product. Free registrations requiring owner action should be reported, not faked. Paid or subscription services are explicitly out of current scope.

## Development behavior

1. Inspect repo status, actual code, tests, API contracts, migrations, and previous documents. Identify gaps with file/line evidence.
2. Establish a reproducible baseline before major changes. Use isolated temporary databases and generated non-musical test signals or explicitly authorized fixtures. Never read or expose real user secrets/library data unnecessarily.
3. Work in small vertical slices with tests and visible running functionality. Fix root causes; avoid fake content, placeholder controls and mocked success in production. Keep visible playability and source health accurate.
4. Preserve existing working features — scan/search/playback, queue, playlists, likes, history, gapless where supported, seek, EQ, radio, metadata/lyrics, mini/full player, Windows media controls, tray behavior and localization.
5. Use a shared component/token system per PULSEWAVE_DESIGN.md. Prioritize polished hierarchy, accessibility, reliable interactions and sensible fallbacks. Do not reproduce exact third-party interfaces or assets; references guide original design.
6. Run tests after each meaningful slice. Separate deterministic offline tests, controlled local integration tests and opt-in live provider tests. A skipped test, proxy failure, missing credential or unavailable hardware is NOT TESTED or BLOCKED, never PASS.
7. Verify actual Windows Tauri behavior on the target host; Linux/Web preview does not prove WASAPI, WebView2, SMTC or tray behavior. Never disable certificate validation or bypass security controls to obtain dependencies.
8. Keep concise living docs (current status, decisions, test evidence, known issues). Update stale README to reflect current capabilities and limits. Avoid creating redundant reports or claiming completed features on a documentation-only basis.
9. At milestone end report: what changed, user-visible outcome, evidence and commands, defects/limitations, decisions made without owner guidance, next action and commit hash. Prefer a working tested increment over a giant unverified implementation.

## Definition of done

A milestone is done only when its stated acceptance tests pass, the actual app launches in an appropriate environment (or that portion is explicitly blocked), relevant visual and functional flows have been checked, and regressions/limitations have been documented. Final release requires the roadmap gates in CODEX_START.md. Keep AI-generated claims and historical agent reports distinct from independently verified facts.
