# Music Availability & Licensed Catalogue Decision Report — Phase 5.3 (M5.3.1)

**Date:** 2026-12-23  
**Version:** `PulseWave 2.0.0-alpha.3`

## 1. Clear Separation: Metadata Discovery vs. Authorized Audio Playback

| Category | Role | Representative Sources | Mainstream Indian/English Coverage | Cost & Restrictions |
| --- | --- | --- | --- | --- |
| **Metadata & Cloud Discovery** | Track/artist IDs, cover art, lyrics, CF similarity | **MusicBrainz**, **ListenBrainz**, **Cover Art Archive**, **LRCLIB** | **High (~90%+)** metadata | **$0**; no audio bytes |
| **Personal Music Libraries** | User-owned lossless/lossy files | **Local Disk**, **Navidrome / OpenSubsonic**, **Jellyfin** | **100%** of user's collection | **$0**; full Rust DSP |
| **Free Open Music** | Independent, CC, archival & user uploads | **Audius**, **Internet Archive**, **Jamendo** (CC), **SoundCloud** (`streamable`) | **0%** studio masters; **20%** indie/lofi in 20-query check | **$0** (Jamendo/SC need user Client ID; Jamendo free is non-commercial) |
| **Live Radio Broadcasts** | Live regional & global streams | **Radio Browser** | **45%** of 20 queries matched live stations | **$0**; live broadcast only (not on-demand) |
| **30-Second Previews** | Sample clips only | **iTunes Search**, **Deezer Public API** | High metadata/preview | Excluded from full-track playback |
| **Subscription-Gated SDKs** | Full commercial catalog via DRM/EME | **Apple MusicKit JS**, **Spotify Web Playback SDK**, **TIDAL**, **Deezer** | **~95%+** (Apple Music strongest for Indian film) | Apple Dev **$99/yr** + user sub; Spotify Dev Mode **5-user cap** + Premium + KYB for Business; bypasses Rust DSP |

## 2. Strategic Decision
- **No free, ad-free, authorized mainstream commercial API exists.**
- PulseWave `2.0.0-alpha.3` cleanly separates metadata/discovery (`ListenBrainz` + `MusicBrainz`) from playback (`Local`, `Navidrome`, `Jellyfin`, `Audius`, `Internet Archive`, `Radio Browser`, optional `Jamendo`/`SoundCloud`), never mislabels remixes/covers/radio as studio masters, and awaits explicit user approval before committing to any paid subscription SDK ($99/yr Apple Developer Program for MusicKit JS or KYB-verified Spotify Business Tier).
