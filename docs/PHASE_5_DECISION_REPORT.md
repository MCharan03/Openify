# Phase 5.0 Decision Report — Cloud Music Backend Strategy

**Date:** 2026-12-15  
**Current Version:** `PulseWave 1.0.0-rc.1`  
**Status:** **Awaiting User Review & Approval Before Any Implementation**

---

## 1. Direct Answer to the Core Question

> **Can PulseWave deliver a completely free, ad-free, mainstream on-demand music experience (Kannada, Telugu, Hindi, Tamil, English) using authorized public APIs?**

**No.** Live verification and current (2024–2026) official provider documentation confirm:
1. **Free Open APIs (Audius, Jamendo, SoundCloud, Internet Archive)** cover independent music, remixes, and lofi (**0% official mainstream commercial film/pop masters** in our 20-query check; **15% full-track indie/classical**).
2. **Radio Browser** provides strong live Kannada, Telugu, Hindi, Tamil, and English radio (**25% of queries**), but radio is **live broadcast**, not on-demand song selection.
3. **Indian Commercial Platforms (JioSaavn, Gaana, Wynk)** have **no public developer APIs** and prohibit scraping.
4. **Spotify** blocked `/v1/recommendations`, `/audio-features`, `/related-artists`, and preview URLs for new apps (Nov 2024), requires the developer to hold **Spotify Premium**, caps Development Mode at **5 allowlisted users** (requiring Business KYB for more), and **strictly requires Spotify Premium** for Web Playback SDK & Spotify Connect.
5. **Apple MusicKit JS, TIDAL, Deezer, Qobuz** all require an **active paid user subscription** for full-track playback (and Apple charges **$99/yr** for Developer Program keys; TIDAL/Deezer/Qobuz are not available in India).
6. **YouTube IFrame API** covers mainstream songs for free, but **prohibits** removing ads, hiding the video player, or playing background-only audio.

---

## 2. Closest Achievable Alternatives & Trade-Offs

### Option A — Hybrid "Open Native + Optional BYO-Subscription" Architecture *(Recommended)*
Keep PulseWave `1.0.0-rc.1`'s fast Rust/Symphonia/EQ engine untouched for all unencrypted sources, upgrade discovery with **ListenBrainz**, expand free indie/remix coverage with **SoundCloud** + **Jamendo**, and offer **optional** WebView2 EME adapters where users bring their own paid subscription:
- **Tier 1 (Zero Cost, Full Rust DSP):** Local Library + **Navidrome/OpenSubsonic** + **Jellyfin** + **Audius** + **SoundCloud** (OAuth 2.1 PKCE, `streamable=true`) + **Jamendo** (500k+ CC tracks) + **Radio Browser**.
- **Tier 2 (Cloud Discovery & Personalization, $0 Infra):** **ListenBrainz** (scrobbling, LB Radio, similar artists/recordings, JSPF discovery playlists) + **MusicBrainz** MBID resolution + PulseWave's local SQLite behavioral ranker.
- **Tier 3 (Optional Mainstream On-Demand via BYO Subscription):**
  - **Apple MusicKit JS Adapter** (if $99/yr Apple Developer key is provisioned; best mainstream Indian film coverage for Apple Music subscribers) and/or
  - **Spotify Personal BYO-Client-ID Adapter** (for users with Spotify Premium who register their own 5-user Dev Mode Client ID via `http://127.0.0.1:<port>/callback`).
  - *Trade-off:* Tier 3 DRM streams play inside WebView2 Widevine EME and **bypass PulseWave's Rust 10-band EQ / Symphonia pipeline**.

### Option B — Pure Open & Self-Hosted Architecture *(Zero Subscription, Zero DRM)*
Skip Spotify/Apple MusicKit entirely. Focus on **Local + Navidrome/Jellyfin + SoundCloud + Jamendo + Audius + Radio Browser + ListenBrainz**.
- *Pros:* $0 developer cost, 100% native Rust Symphonia/EQ DSP on every track, zero Widevine/WebView2 EME complexity, unlimited users.
- *Cons:* Mainstream Kannada/Telugu/Hindi/Tamil/English film & pop songs require the user to host their own files on disk or Navidrome/Jellyfin.

### Option C — YouTube Embedded Video Mode *(Not Recommended for PulseWave)*
Only compliant if video remains visible, ads remain unblocked, and background-only audio is disabled—which contradicts PulseWave's ad-free, background-capable desktop music player design.

---

## 3. Recommended Next Step (Pending Approval)

Approve **Option A** or **Option B** before Phase 5.1 implementation begins:
1. **If Option B (or Phase 5.1 foundation for Option A):** Implement `ListenBrainz` recommendation/scrobbling integration + `SoundCloud` & `Jamendo` source adapters + `MusicBrainz` MBID cross-provider resolver.
2. **If Option A:** Additionally design the `WebView2 EME` dual-path playback bridge (`PlaybackBridge`) for Apple MusicKit JS (requires $99/yr Apple Developer account) and/or BYO-Client-ID Spotify Premium Web Playback SDK.
