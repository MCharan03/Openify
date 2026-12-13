# Phase 0 — Music Source, Metadata & Lyrics Analysis

> [!IMPORTANT]
> All API endpoints, rate limits, authentication requirements, and licensing terms below are verified against official provider documentation. No proprietary DRM bypass or ad-suppression mechanisms are considered.

---

## 1. Authorized Streaming & Catalogue Sources Comparison

| Source | Catalogue Size & Content | Auth & Playback Permissions | Rate Limits & Caching Rules | Cost & Commercial Terms | Feasibility for Our App |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Local Audio Files** (`.flac`, `.mp3`, `.ogg`, `.m4a`, `.wav`) | User-owned library (unlimited) | Local filesystem read; full offline & DSP permissions | Unlimited | **$0**; unrestricted | **Tier 1 (Core)** |
| **OpenSubsonic / Navidrome** | User-hosted library | Subsonic token/salt auth (`/rest/stream`, `/rest/getArtists`) | Server-defined (self-hosted) | **$0** (AGPL/GPL server, open REST spec) | **Tier 1 (Core Remote)** |
| **Jellyfin** | User-hosted multi-media library | API Key / User Token (`/Audio/{id}/stream`) | Server-defined (self-hosted) | **$0** (GPL server, OpenAPI REST) | **Tier 1 (Core Remote)** |
| **Internet Archive Audio** (`archive.org`) | Millions of items (`etree` live concerts, 78rpm, audiobooks, CC audio) | **None required** for read/stream (`https://archive.org/download/{id}/{file}`) | Polite throttling (~500 reads/s MDAPI ceiling) | **$0**; per-item CC / Public Domain licenses | **Tier 2 (Built-in Free Catalogue)** |
| **Audius** (`api.audius.co/v1`) | Independent/electronic artist catalogue | Read/stream **without auth** (`GET /v1/tracks/:id/stream`); OAuth + Bearer for writes | Free tier: **10 req/s, 500,000 req/month** | **$0** (Free tier); custom contact for unlimited | **Tier 2 (Built-in Free Catalogue)** |
| **Jamendo** (`api.jamendo.com/v3.0`) | ~500,000 independent/CC tracks | `client_id` required | Free tier: **35,000 req/month**; max 200 items/query. **No bulk offline caching** | **$0** (non-commercial only); commercial use requires Jamendo Pro license | **Tier 3 (Optional Non-Commercial)** |
| **SoundCloud** (`api.soundcloud.com`) | Large creator catalogue (AAC HLS `hls_aac_160_url`) | OAuth 2.1 + PKCE; **App registration requires active SoundCloud Artist Pro subscription** | App-tier limits | **Paid** (Artist Pro required for developer keys) | **Tier 3 (Optional / User-Key)** |
| **Spotify Web Playback SDK** | 100M+ commercial tracks | OAuth 2.0; **Strictly requires Spotify Premium** per user; browser EME/DRM only | Spotify Web API quotas | **Non-commercial by default**; no audio modification/sync/offline | **Not Recommended** (cannot run ad-free for free users or in native Rust audio engine) |

---

## 2. Metadata, Artwork, Identification & Lyrics Providers

| Provider | Purpose | Auth & Required Headers | Rate Limits | License & Commercial Notes |
| :--- | :--- | :--- | :--- | :--- |
| **Embedded Tags (`lofty`)** | ID3v2, Vorbis Comments, FLAC, MP4 tags + embedded cover art | None (local file read) | Disk I/O bound | **$0**; no network required |
| **MusicBrainz API** | Canonical Artist, Release, Recording MBIDs, genres/tags | No key for reads; **mandatory descriptive `User-Agent`** | **Strict 1 req/sec per IP** (HTTP 503 if exceeded) | Core data is **CC0 (Public Domain)**; heavy commercial use should use local mirror / MetaBrainz feed |
| **Cover Art Archive** (`coverartarchive.org`) | High-res front/back album art (250px, 500px, 1200px, full) | None (shared MetaBrainz/IA throttling) | ~10 req/sec burst | Hosted on Internet Archive; avoid bulk mirroring |
| **LRCLIB** (`lrclib.net`) | Plain & **synced LRC lyrics** (`/api/get`, `/api/search`, `/api/v2/search`) | No key required; **mandatory `User-Agent`** (or `X-User-Agent`); CORS `*` | IP-based token bucket; HTTP 429 + `Retry-After` (recommend **200–500 ms** delay on scans) | Open crowdsourced lyrics database; cache locally |
| **ListenBrainz** (`api.listenbrainz.org`) | Scrobbling + collaborative filtering recommendations (`/1/cf/recommendation/user/...`) | User Token (`Authorization: Token ...`) for writes/personalized recs; **mandatory `User-Agent`** | Adaptive IP/token limits; HTTP 429 | Open MetaBrainz project; bulk data via official dumps |

---

## 3. Recommended Music Source Strategy

1. **Primary (Day 1)**: **Local Files** (`lofty` + SQLite FTS5) + **OpenSubsonic / Navidrome** + **Jellyfin**. Zero licensing risk, true gapless/lossless FLAC playback, full offline support, and instant search.
2. **Built-in Free Streaming (Phase 3)**: **Internet Archive (`etree` / `opensource_audio`)** + **Audius** (`GET /v1/tracks/:id/stream`). Both allow unauthenticated read/streaming on free tiers and provide an out-of-the-box discovery experience for users without local files.
3. **Metadata & Lyrics Enrichment**: Local tags first -> **LRCLIB** (on-demand + cached in SQLite) -> **MusicBrainz + Cover Art Archive** (throttled to <=1 req/sec in a background queue for missing artwork/MBIDs).
