# Catalogue Coverage & Provider Feasibility Matrix — PulseWave Phase 5.0

**Date:** 2026-12-15  
**Source Baseline:** Live 20-Query Check in [MUSIC_CATALOGUE_COVERAGE.md](file:///D:/project/Own/MusicPlayer/docs/MUSIC_CATALOGUE_COVERAGE.md)

---

## 1. Current PulseWave `1.0.0-rc.1` Mainstream Coverage Audit

Evaluating the 20 representative queries across **Kannada (4), Telugu (4), Hindi (4), Tamil (4), and English (4)** on PulseWave's current free cloud providers (**Audius + Radio Browser**, excluding personal local/Navidrome files):

| Classification | Count (of 20) | Percentage | Examples from Live Audit |
| --- | --- | --- | --- |
| **Exact Mainstream Studio Master (On-Demand)** | **0 / 20** | **0%** | `puneeth rajkumar`, `kantara`, `rrr`, `sid sriram`, `arijit singh`, `anirudh`, `taylor swift` returned **0%** official label studio masters |
| **Authorized Full-Track Indie / Genre / Public Domain** | **3 / 20** | **15%** | `synthwave`, `ambient`, `classical` (full independent/public-domain tracks on Audius) |
| **Full-Track User Upload / Lofi Mix** | **1 / 20** | **5%** | `hindi lofi` (user-uploaded lofi mixes on Audius) |
| **Remix / Cover / Fan-Edit Only (Not Original)** | **16 / 20** | **80%** | All 16 regional film/pop artist queries + `taylor swift` on Audius |
| **Live Radio Broadcast Available (Not On-Demand)** | **5 / 20** | **25%** | `kannada`, `telugu`, `bollywood`, `hindi lofi` (`Hindi Gold Radio`), `tamil` (`90s-tamil-melodies`, `Radio City chennai`) |

### Per-Language Breakdown (Current Free Cloud APIs)

| Language | Queries Tested | Official Studio Masters | Remixes / Covers (Audius) | Live Radio (Radio Browser) | Local / Navidrome (User-Owned) |
| --- | --- | --- | --- | --- | --- |
| **Kannada** | 4 | **0%** | 100% (remixes/tributes) | Yes (`kannadahits`, etc.) | **100%** of user library |
| **Telugu** | 4 | **0%** | 100% (remixes/fan edits) | Yes (`SVBC TTD Radio`, etc.) | **100%** of user library |
| **Hindi** | 4 | **0%** | 75% remixes + 25% lofi uploads | Yes (`Vividh Bharati`, `Hindi Gold`) | **100%** of user library |
| **Tamil** | 4 | **0%** | 100% (remixes/covers) | Yes (`90s-tamil-melodies`, `Radio City`) | **100%** of user library |
| **English** | 4 | **0%** (pop) / **75%** (indie/classical) | 25% (`taylor swift` remixes) | Yes (genre stations) | **100%** of user library |

---

## 2. Complete Provider Feasibility Matrix

| Provider | Free Account Support | Ad Behavior | Full-Track Playback | Mainstream Coverage (incl. Indian) | Personalized Recs | Auth | API Availability | Integration Complexity | Infra Cost | Licensing & Usage Restrictions |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Spotify** | Metadata/library read only | N/A (SDK blocked on Free) | **Premium only** (Web Playback SDK / Connect) | **~95%+** | **`403 Blocked`** (`/recommendations` deprecated Nov 2024) | OAuth 2.0 PKCE (`127.0.0.1`) | **Severely restricted** (Dev Mode: 5 users, dev must have Premium; Business needs KYB) | Medium (WebView2 Widevine EME bridge; bypasses Rust DSP) | **$0** (dev needs Premium) | Cannot bypass DRM/ads; max 5 users without KYB |
| **Apple Music (MusicKit JS)** | 30s previews only | No ads | **Paid Apple Music sub only** | **~95%+** (strong Indian film catalog) | User library / heavy rotation | Developer JWT + User Apple ID OAuth | **Open to paid Apple Devs** | Medium (WebView2 EME + registered Origin claim; bypasses Rust DSP) | **$99 / yr** (Apple Dev Program) | Requires active Apple Music sub per user; no raw PCM extraction |
| **TIDAL** | No free full playback | No ads | **Paid TIDAL sub only** | High Western; **Not in India** | Limited | OAuth 2.0 PKCE | **Open** (`openapi.tidal.com/v2` + Player SDK) | Medium (Web Player SDK DRM) | **$0** dev | DRM via official SDK; unavailable in India |
| **Deezer** | 30s previews only | N/A | **Paid Deezer sub only** | High Western; **Not in India** | Basic | OAuth 2.0 | **Open** (`api.deezer.com` + JS SDK) | Low–Medium | **$0** | Paid tier required for full tracks; unavailable in India |
| **Qobuz** | No | No ads | **Paid Qobuz sub only** | Audiophile Western; **Not in India** | No | App secret + user token | **Private** (`api@qobuz.com` approval) | High | **$0** | Manual approval; unavailable in India |
| **YouTube Data + IFrame** | **Yes** | **Mandatory YouTube ads** (cannot block) | **Yes (with video)** | **~99%** (official + lyrical videos) | Yes (Data API / related) | API Key / OAuth | **Open** (daily quota) | Low | **$0** | **Prohibits background-only audio**, hidden IFrame, ad removal, and audio caching |
| **JioSaavn / Gaana / Wynk** | — | — | **No** | ~99% Indian | — | — | **No Public API** | **Not Permitted** | — | Scraping violates Terms & TPMs |
| **SoundCloud** | **Yes** | None on direct API streams | **Yes** (if `streamable = true`) | Indie, remixes, lofi (low official film) | Basic | OAuth 2.1 PKCE | **Open** (`api.soundcloud.com`, AAC HLS) | Low (plays in Rust/Symphonia) | **$0** | Respects uploader permissions; rate-limited |
| **Jamendo** | **Yes** | **Ad-free** | **Yes** (500k+ CC tracks) | Indie/instrumental only | Tag/popularity | Client ID | **Open** (`api.jamendo.com`, 35k req/mo) | Low (MP3/OGG in Rust) | **$0** | **Non-commercial only** on free tier (CC-BY-NC) |
| **Audius** *(Active)* | **Yes** | **Ad-free** | **Yes** (`is_streamable`) | Indie/electronic/remixes | Trending | None | **Open** (`api.audius.co`) | Low (already in Rust) | **$0** | Excludes gated tracks |
| **Radio Browser** *(Active)* | **Yes** | Station-dependent | **Live radio only** | High regional radio | Tag/country | `User-Agent` | **Open** | Low (already in Rust) | **$0** | Live broadcast, not on-demand |
| **Navidrome / Jellyfin** *(Active)* | **Yes** | **Ad-free** | **Yes (100% lossless)** | **100% of user's owned files** | Via ListenBrainz | Server URL + token | **Open** | Low (already in Rust) | **$0** (self-hosted) | User owns/hosts files |
