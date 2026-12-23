# Music Catalogue Coverage Reality Check (M4.1)

**Test Date:** 2026-12-13  
**Providers Tested Live:** Audius Public API (`api.audius.co`), Radio Browser (`all.api.radio-browser.info`)

## 1. Summary Findings

PulseWave **does not bypass DRM, advertisements, or subscription paywalls**. Consequently, its online catalogue reflects what is legally and publicly exposed by authorized open APIs:
- **Audius**: Strong for independent electronic/synthwave/ambient/creative-commons music and user-uploaded remixes/covers, with full-track streaming. Mainstream commercial film/pop queries (Kannada, Telugu, Hindi, Tamil, English) typically return remixes, slowed/reverb edits, or covers rather than official studio masters.
- **Radio Browser**: Reliable live MP3/AAC internet radio stations across Kannada, Telugu, Hindi, Tamil, and English. Radio streams are **live broadcasts**, not on-demand song playback.
- **Personal Collections & Self-Hosted Servers**: Local library (`MP3`, `FLAC`, `WAV`, `OGG`, `AAC`) plus optional **Navidrome / OpenSubsonic** and **Jellyfin** adapters provide full on-demand ownership for personal libraries.

## 2. Live 20-Query Multilingual Matrix

| # | Language | Query | Audius Result Type | Radio Browser Live Stations | Classification |
| --- | --- | --- | --- | --- | --- |
| 1 | Kannada | `puneeth rajkumar` | User-uploaded tributes/remixes | — | Similar / Remix Only (Audius) |
| 2 | Kannada | `kantara` | Remixes / indie covers | — | Similar / Remix Only (Audius) |
| 3 | Kannada | `kannada` | Indie/remix uploads | `kannadahits` etc. | Live Radio + Remix Uploads |
| 4 | Kannada | `sonu nigam kannada` | User-uploaded clips/remixes | — | Similar / Remix Only (Audius) |
| 5 | Telugu | `sid sriram` | Remixes / covers | — | Similar / Remix Only (Audius) |
| 6 | Telugu | `rrr` | Remixes / EDM edits | — | Similar / Remix Only (Audius) |
| 7 | Telugu | `telugu` | Indie/remix uploads | `SVBC TTD Radio` etc. | Live Radio + Remix Uploads |
| 8 | Telugu | `thaman` | Remixes / fan edits | — | Similar / Remix Only (Audius) |
| 9 | Hindi | `arijit singh` | Remixes / lofi / covers | — | Similar / Remix Only (Audius) |
| 10 | Hindi | `bollywood` | Remixes / DJ mixes | `Vividh Bharati 102.8 FM`, `Hindi Gold Radio` | Live Radio + Remix Uploads |
| 11 | Hindi | `a r rahman` | Covers / remixes | — | Similar / Remix Only (Audius) |
| 12 | Hindi | `hindi lofi` | Full-track lofi uploads | `Hindi Gold Radio` | Authorized Full-Track Uploads + Radio |
| 13 | Tamil | `anirudh` | Remixes / fan edits | — | Similar / Remix Only (Audius) |
| 14 | Tamil | `ilaiyaraaja` | Covers / remixes | — | Similar / Remix Only (Audius) |
| 15 | Tamil | `tamil` | Indie/remix uploads | `90s-tamil-melodies`, `Radio City chennai` | Live Radio + Remix Uploads |
| 16 | Tamil | `yuvan shankar raja` | Remixes / covers | — | Similar / Remix Only (Audius) |
| 17 | English | `taylor swift` | Remixes / covers | — | Similar / Remix Only (Audius) |
| 18 | English | `synthwave` | Original independent full tracks | Electronic stations | **Authorized Full-Track Playback** |
| 19 | English | `ambient` | Original independent full tracks | Ambient stations | **Authorized Full-Track Playback** |
| 20 | English | `classical` | Public-domain / indie recordings | Classical stations | **Authorized Full-Track Playback** |

## 3. Honest Disclosure
Users seeking licensed commercial Indian film music or major-label English pop on-demand must use their own local files or a self-hosted Navidrome/Jellyfin library; PulseWave never mislabels live radio or Audius remixes as official label masters.
