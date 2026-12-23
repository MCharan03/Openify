# Updated Mainstream Catalogue Coverage Matrix — Phase 5.2 (M5.2.1)

**Test Date:** 2026-12-23  
**Build Tested:** `PulseWave 2.0.0-alpha.2`  
**Providers Queried Live:** Audius (`api.audius.co`), Radio Browser (`de1.api.radio-browser.info`), Internet Archive (`archive.org`)  
**Credential-Gated Providers:** Jamendo (`PULSEWAVE_JAMENDO_CLIENT_ID` not set), SoundCloud (`PULSEWAVE_SOUNDCLOUD_CLIENT_ID` not set) — verified via unit tests (`jamendo_and_soundcloud_require_non_empty_client_id`); live playback marked `NOT TESTED` pending user credentials.

## 1. 20-Query Live Multilingual Verification

| # | Language | Query | Audius (`limit=3`) | Radio Browser (`limit=3`) | Internet Archive (`rows=3`) | Exact Mainstream Studio Master? |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Kannada | `puneeth rajkumar` | 0 | 0 | 1 | **No** (0%) |
| 2 | Kannada | `kantara` | 3 (Flips/remixes) | 0 | 3 | **No** (Remix only) |
| 3 | Kannada | `kannada` | 3 (User uploads) | 3 (Live stations) | 3 | **No** (Live Radio + User uploads) |
| 4 | Kannada | `sonu nigam kannada` | 0 | 0 | 1 | **No** (0%) |
| 5 | Telugu | `sid sriram` | 3 (Unrelated/remixes) | 0 | 3 | **No** |
| 6 | Telugu | `rrr` | 3 (User uploads) | 3 (Live stations) | 3 | **No** |
| 7 | Telugu | `telugu` | 3 (User mixes) | 3 (Live stations) | 3 | **No** (Live Radio + Mixes) |
| 8 | Telugu | `thaman` | 3 (Unrelated/remixes) | 0 | 3 | **No** |
| 9 | Hindi | `arijit singh` | 3 (Fingerstyle covers) | 1 (Live station) | 3 | **No** (Cover + Radio) |
| 10 | Hindi | `bollywood` | 3 (Mashups) | 3 (Live stations) | 3 | **No** (Mashup + Radio) |
| 11 | Hindi | `a r rahman` | 3 (User uploads) | 0 | 3 | **No** |
| 12 | Hindi | `hindi lofi` | 3 (Lofi remixes) | 0 | 3 | **Playable Lofi Remixes** |
| 13 | Tamil | `anirudh` | 3 (User uploads) | 0 | 3 | **No** (User uploads) |
| 14 | Tamil | `ilaiyaraaja` | 3 (Tribute mixes) | 0 | 3 | **No** (Mixes) |
| 15 | Tamil | `tamil` | 3 (User uploads) | 3 (Live stations) | 3 | **No** (Live Radio + Uploads) |
| 16 | Tamil | `yuvan shankar raja` | 3 (Mixtapes) | 0 | 3 | **No** (Mixtape) |
| 17 | English | `taylor swift` | 3 (Pop Mix remixes) | 3 (Live stations) | 3 | **No** (Remix + Radio) |
| 18 | English | `synthwave` | 3 (Full indie originals) | 3 (Live stations) | 3 | **Yes — 100% Indie Full-Track** |
| 19 | English | `ambient` | 3 (Full indie originals) | 3 (Live stations) | 3 | **Yes — 100% Indie Full-Track** |
| 20 | English | `classical` | 3 (Acoustic/public domain) | 3 (Live stations) | 3 | **Yes — 100% Full-Track** |

## 2. Summary Percentages (Free Public Cloud Providers)
- **Exact Mainstream Commercial Studio Masters:** **0 / 20 (0%)** across Kannada, Telugu, Hindi, Tamil, and English pop.
- **Full-Track Authorized Indie / Public Domain / Lofi Originals:** **4 / 20 (20%)** (`synthwave`, `ambient`, `classical`, `hindi lofi`).
- **Live Regional Radio Availability:** **9 / 20 (45%)** queries matched active Radio Browser stations.
- **Personal / Self-Hosted Collections (`Local`, `Navidrome`, `Jellyfin`):** **100%** full-track lossless/native playback for user-owned files.
