# Spotify Cloud Integration Feasibility — PulseWave Phase 5.0

**Investigation Date:** 2026-12-15  
**Target Platform:** Tauri v2 + Microsoft Edge WebView2 (Windows 10/11)

---

## 1. Current Spotify Developer Platform Reality (2024–2026)

Spotify fundamentally restricted its Web API and developer tiers between **November 2024 and 2026**. Any architecture relying on pre-2024 blog posts or tutorials will fail in production.

### 1.1 Tiered Access & Developer Mode Limits
- **Developer Account Requirement:** Creating and running a Development Mode app now requires the developer to hold an active **Spotify Premium** subscription.
- **User Cap in Development Mode:** Newly created apps in **Personal / Development Mode** are capped at **5 allowlisted test users** (slashed from 25). Unlisted users receive `403 Forbidden` on login.
- **Extended Quota / Business Tier Gate:** Moving beyond 5 users requires applying for **Business Tier (Extended Quota Access)** with strict **Know Your Business (KYB)** verification, privacy/security compliance review, and explicit approval (Spotify notes >95% of past extended quota requests failed review). An independent open-source/personal desktop app cannot rely on obtaining Extended Quota.

### 1.2 Deprecated / Blocked Endpoints (Since Nov 27, 2024)
New apps and unextended Development Mode apps receive **`403 Forbidden`** on:
- `GET /v1/recommendations` (seed-based recommendations)
- `GET /v1/audio-features` & `GET /v1/audio-analysis` (BPM, key, valence, energy)
- `GET /v1/artists/{id}/related-artists` ("Fans also like")
- `GET /v1/browse/featured-playlists` & `GET /v1/browse/categories/{id}/playlists`
- **30-second `preview_url`s** removed from multi-get track responses, plus blocked access to Spotify's algorithmic/editorial playlists (such as Daily Mixes / Discover Weekly via standard developer discovery).

---

## 2. Capability-by-Capability Assessment

| Capability | Endpoint / SDK | Free Account | Premium Account | Notes for New PulseWave App |
| --- | --- | --- | --- | --- |
| **OAuth 2.0 PKCE Login** | `accounts.spotify.com/authorize` | Yes (if allowlisted) | Yes (if allowlisted) | **`localhost` is blocked**; must use loopback `http://127.0.0.1:<port>/callback` (or `[::1]`). Max **5 users** in Dev Mode. |
| **Catalogue Search** | `GET /v1/search` | Limited | Limited | Works, but results per request are heavily capped (e.g., max 10 items in dev contexts); must debounce to avoid `429`. |
| **Track / Album / Artist Metadata** | `GET /v1/tracks`, `/albums`, `/artists` | Yes | Yes | Available, excluding removed `preview_url` / audio-features. |
| **Personal Playlists & Liked Songs** | `GET /v1/me/playlists`, `/me/tracks` | Yes | Yes | Works with pagination (`limit` 50–100) and `playlist-read-private` / `user-library-read` scopes. |
| **Listening History & Top Items** | `GET /v1/me/player/recently-played`, `/me/top/{type}` | Yes | Yes | Recently played capped at 50 items; cache locally. |
| **Personalized Recommendations & Daily Mixes** | `GET /v1/recommendations`, editorial browse | **Blocked (`403`)** | **Blocked (`403`)** | **Unavailable to new apps.** Cannot fetch Spotify Daily Mixes or algorithmic recommendations. |
| **Web Playback SDK** | `sdk.scdn.co/spotify-player.js` | **FAILS** | **Works (DRM)** | **Strictly requires Spotify Premium** + `streaming` scope + Widevine EME. |
| **Spotify Connect Control** | `PUT /v1/me/player/play` | **FAILS (`403`)** | **Works** | Remote playback control requires Spotify Premium. |

---

## 3. Tauri v2 & Windows WebView2 Compatibility

- **Widevine DRM Support:** Spotify Web Playback SDK streams encrypted audio via W3C **Encrypted Media Extensions (EME)** requiring **Google Widevine CDM (`com.widevine.alpha`)**.
- **Windows WebView2 Behavior:** Because Tauri v2 on Windows uses **Microsoft Edge WebView2** (Chromium-based), Edge's built-in Widevine CDM is **available out of the box** on standard Windows 10/11 installations. *(Exception: Windows "N" / "KN" editions require the user to install the official Microsoft Media Feature Pack).*
- **Cross-Platform Caveat:** Tauri builds on macOS (`WKWebView`) and Linux (`WebKitGTK`) lack Widevine CDM and fail Spotify Web Playback SDK DRM checks.
- **DSP Pipeline Bypass:** Because Widevine decrypts audio inside Chromium's CDM sandbox, Spotify playback **cannot** be routed through PulseWave's Rust Symphonia decoder, 10-band EQ, ReplayGain, or Rubato resampler.
- **Rate Limits:** Rolling 30-second window; account-wide pooled quota across dev apps. Exceeding triggers `429 Too Many Requests` (`Retry-After` header) or `QUOTA_EXCEEDED`.

---

## 4. Verdict on Spotify Integration

1. **Free / Ad-Free Mainstream Goal:** **NOT ACHIEVABLE.** Free Spotify accounts cannot use Web Playback SDK or Spotify Connect.
2. **Distribution Feasibility:** **LOW.** Development Mode limits PulseWave to **5 allowlisted users** unless approved for Business Tier (KYB), making it unsuitable as a general public backend, though viable as an **optional, user-configured personal Developer Client ID** ("Bring Your Own Client ID + Premium") for advanced users.
3. **Recommendation Replacement Required:** Because `/v1/recommendations`, `/audio-features`, and `/related-artists` return `403`, PulseWave **must** use its own recommendation engine (e.g., ListenBrainz + local behavioral graph) even if Spotify is connected.
