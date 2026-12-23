# Alternative Cloud Music Providers Analysis — PulseWave Phase 5.0

**Investigation Date:** 2026-12-15  
**Focus:** Authorized mainstream, regional Indian (Kannada, Telugu, Hindi, Tamil), and open-catalog providers.

---

## 1. Major Commercial Streaming APIs (Paid / Subscription-Gated)

### 1.1 Apple Music API & MusicKit JS
- **Developer Cost:** **$99 USD / year** (Apple Developer Program membership required to generate a Media Identifier, Media Services Private Key, and signed JWT Developer Tokens; no per-call API fees).
- **End-User Requirement:** Active **Apple Music subscription** for full-track playback; unauthenticated or non-subscribed users receive **30-second previews only**.
- **Mainstream & Indian Coverage:** **Excellent.** Extensive Kannada, Telugu, Hindi, Tamil film/indie, and global English catalogs.
- **WebView2 Compatibility:** Works in Windows Edge WebView2 via EME, **provided** the Developer Token's `Origin` claim explicitly matches the app's registered origin (e.g., custom virtual scheme or `https://localhost` if configured). Background throttling in WebView2 must be managed when minimized.
- **Limitation:** Annual $99 developer fee + every user needs an Apple Music subscription + audio bypasses Rust DSP.

### 1.2 TIDAL Developer API & Player SDK (`openapi.tidal.com/v2`)
- **Developer Cost:** Free registration on TIDAL Developer Dashboard (OAuth 2.0 PKCE).
- **Playback:** Full-track playback (up to 24-bit/192 kHz FLAC / Dolby Atmos) is strictly locked inside official **TIDAL Player SDKs** (`@tidal-music/player-web-components` on WebView2) with DRM and requires an **active paid TIDAL subscription**.
- **Regional Coverage:** Strong Western/hi-fi catalog, moderate Hindi/Tamil/Telugu/Kannada coverage; **TIDAL is not officially available in India**, limiting regional utility for Indian users.

### 1.3 Deezer API & JS SDK (`api.deezer.com`)
- **API Access:** Open JSON REST API for catalog metadata, charts, and user playlists.
- **Playback:** Free/unlogged users get **30-second previews only**. Full-track playback requires the official **Deezer JS SDK** and an active **paid Deezer Premium/HiFi account** (also unavailable in India).

### 1.4 Qobuz
- **API Access:** Closed/restricted (`api@qobuz.com` manual approval required for `app_id` and app secrets). Paid Qobuz subscription required for hi-res playback; not available in India.

### 1.5 Amazon Music
- **API Access:** **No open public developer API.** Restricted to hardware, automotive, and closed enterprise partners.

---

## 2. Indian Regional Platforms (JioSaavn, Gaana, Wynk)

- **Official Public APIs:** **None.** Neither JioSaavn, Gaana, nor Airtel Wynk provides an authorized public developer API for third-party streaming clients.
- **Terms & Legal Status:** JioSaavn explicitly prohibits unauthorized scraping or reverse-engineered endpoint consumption as a violation of Terms and Technological Protection Measures (TPMs).
- **PulseWave Policy:** Unofficial scraper wrappers (e.g., GitHub reverse-engineered JioSaavn endpoints) **must not be used**, as they violate provider terms and break unpredictably.

---

## 3. YouTube Data API v3 + YouTube IFrame Player API

- **Catalog Coverage:** Effectively ~100% of mainstream Kannada, Telugu, Hindi, Tamil, and English music (official music videos, lyrical videos, Topic channels).
- **Free Access:** Yes (ad-supported via official IFrame Player).
- **Why It Conflicts With PulseWave's Core Requirements:**
  1. **Ads Cannot Be Removed:** YouTube Developer Policies strictly forbid blocking, hiding, or skipping native YouTube pre-roll/mid-roll ads.
  2. **Background-Only Audio Prohibited:** YouTube Terms of Service explicitly forbid background-only audio playback (e.g., minimizing/hiding the video or shrinking the IFrame to `1x1` px) without YouTube Premium.
  3. **Visible Video Required:** The video player must remain visible and unobstructed.
  4. **No Local Caching or Rust DSP:** Audio cannot be extracted or piped through Symphonia/EQ.

---

## 4. Open / Indie / Self-Hosted Audio Providers (Zero DRM, Full Rust DSP)

| Provider | Catalog Size & Strength | Full-Track Free Playback | Indian Regional Coverage | Commercial / Legal Notes |
| --- | --- | --- | --- | --- |
| **SoundCloud (`api.soundcloud.com`)** | Huge indie, remix, podcast, lofi, DJ mix catalog | **Yes**, for tracks with `streamable = true` via OAuth 2.1 PKCE (`/tracks/{urn}/streams`, AAC HLS) | Moderate (remixes, indie artists, lofi) | Official OpenAPI + OAuth 2.1 PKCE; respects uploader stream permissions. |
| **Jamendo (`api.jamendo.com`)** | **500,000+ tracks** (Creative Commons independent music) | **Yes** (full MP3/OGG streams) | Low (mostly Western/global indie & instrumental) | Free tier: **non-commercial** (~35k req/mo); commercial apps require Jamendo Licensing. |
| **Audius** *(Already Integrated)* | Large decentralized Web3/indie electronic & remix catalog | **Yes** (`is_streamable` enforced) | Low–Moderate (remixes, covers, lofi) | Free public API; zero DRM. |
| **Radio Browser** *(Already Integrated)* | Global live FM/internet radio directory | **Live streams only** (not on-demand) | **High** (Kannada, Telugu, Hindi, Tamil, English stations) | AGPL-3.0 directory; live broadcast only. |
| **Internet Archive** *(Already Integrated)* | Live concerts (`etree`), public domain audio | **Yes** | Low (archival/classical) | CC / Public Domain. |
| **Navidrome / OpenSubsonic & Jellyfin** *(Already Integrated)* | User's personal library | **Yes** (100% full-track, lossless) | **100%** of user-owned files | Self-hosted; zero licensing risk. |

---

## 5. Pure Metadata Providers (No Audio Playback)

- **MusicBrainz + Cover Art Archive** *(Partially Integrated)*: Open CC0/GPL community database with canonical MBIDs, ISRC mappings, release groups, and multilingual script support.
- **LRCLIB** *(Already Integrated)*: Open synchronized `.lrc` and plain lyrics.
- **iTunes Search / Deezer Public Search**: Useful **only** for rich artwork/metadata enrichment; excluded from full-track playback (30s previews only).
