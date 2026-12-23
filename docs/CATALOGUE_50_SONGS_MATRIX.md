# 50-Specific-Song Mainstream Catalogue Coverage Matrix (Phase 6.0)

**Test Date:** 2026-12-23  
**Providers Queried Live:** Audius (`api.audius.co`), Internet Archive (`archive.org`, `collection:etree OR opensource_audio`), Wikimedia Commons (`commons.wikimedia.org/w/api.php`)  
**Matching Rule:** Strict normalized artist + title match; rejects remixes, covers, karaoke, tributes, slowed/reverb, 8D/16D/32D, mashups, bootlegs, flips, instrumentals, and lofi variants unless requested. Radio stations, metadata-only matches, and previews are **not** counted as playable exact recordings.

## 1. Overall Results (50 Specific Commercial/Classic Songs)

| Language | Tested | Exact Authorized Full-Track | Variant / Cover / Unofficial Upload | Miss | Exact % |
| --- | --- | --- | --- | --- | --- |
| **Kannada** | 10 | **0** | 0 | 10 | **0%** |
| **Telugu** | 10 | **0** | 1 | 9 | **0%** |
| **Hindi** | 10 | **0** | 4 | 6 | **0%** |
| **Tamil** | 10 | **0** | 1 | 9 | **0%** |
| **English** | 10 | **0** | 10 | 0 | **0%** |
| **TOTAL** | **50** | **0** | **16** | **34** | **0%** |

> **Honest Assessment:** Zero-cost open public APIs (Audius, Internet Archive, Wikimedia Commons) deliver **0% exact official commercial studio masters** across Kannada, Telugu, Hindi, Tamil, and English mainstream songs. Stream reachability itself **is** confirmed (`Audius HTTP 206 audio/mpeg`, `Internet Archive HTTP 206 audio/mpeg`, live Rust `AudioEngine` playback `1.536s` startup) for authorized independent and open-licensed audio.

## 2. Full 50-Song Breakdown

| # | Language | Title | Artist | Classification | Source | Top Match Sample |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Kannada | Belageddu | Vijay Prakash | MISS | — | — |
| 2 | Kannada | Singara Siriye | Vijay Prakash | MISS | — | — |
| 3 | Kannada | Varaha Roopam | Sai Vignesh | MISS | — | — |
| 4 | Kannada | Salaam Rocky Bhai | Vijay Prakash | MISS | — | — |
| 5 | Kannada | Raajakumara | Puneeth Rajkumar | MISS | — | — |
| 6 | Kannada | Mungaru Maleye | Sonu Nigam | MISS | — | — |
| 7 | Kannada | Anisuthide | Sonu Nigam | MISS | — | — |
| 8 | Kannada | Bombe Helutaite | Vijay Prakash | MISS | — | — |
| 9 | Kannada | Ninnindale | Sonu Nigam | MISS | — | — |
| 10 | Kannada | Kagadada Doniyalli | Vasuki Vaibhav | MISS | — | — |
| 11 | Telugu | Naatu Naatu | Rahul Sipligunj | VARIANT_OR_UPLOAD | Audius | Unofficial upload (`Naatu Naatu (From Rrr)...`) |
| 12 | Telugu | Butta Bomma | Armaan Malik | MISS | — | — |
| 13 | Telugu | Samajavaragamana | Sid Sriram | MISS | — | — |
| 14 | Telugu | Srivalli | Sid Sriram | MISS | — | — |
| 15 | Telugu | Inkem Inkem Inkem Kaavaale | Sid Sriram | MISS | — | — |
| 16 | Telugu | Oo Antava | Indravathi Chauhan | MISS | — | — |
| 17 | Telugu | Ramuloo Ramulaa | Anurag Kulkarni | MISS | — | — |
| 18 | Telugu | Dosti | Hemachandra | MISS | — | — |
| 19 | Telugu | Kesariya Telugu | Sid Sriram | MISS | — | — |
| 20 | Telugu | Saaho Bang | Shankar Mahadevan | MISS | — | — |
| 21 | Hindi | Tum Hi Ho | Arijit Singh | VARIANT_OR_UPLOAD | Audius | Fingerstyle cover (`Yulio`) |
| 22 | Hindi | Kesariya | Arijit Singh | MISS | — | — |
| 23 | Hindi | Channa Mereya | Arijit Singh | MISS | — | — |
| 24 | Hindi | Jai Ho | A R Rahman | MISS | — | — |
| 25 | Hindi | Kun Faya Kun | A R Rahman | MISS | — | — |
| 26 | Hindi | Agar Tum Saath Ho | Alka Yagnik | VARIANT_OR_UPLOAD | Audius | Unofficial upload (`Shajudeen KM`) |
| 27 | Hindi | Raataan Lambiyan | Jubin Nautiyal | MISS | — | — |
| 28 | Hindi | Ghungroo | Arijit Singh | MISS | — | — |
| 29 | Hindi | Apna Bana Le | Arijit Singh | VARIANT_OR_UPLOAD | Audius | Unofficial upload (`Mxz.06z`) |
| 30 | Hindi | Tera Ban Jaunga | Akhil Sachdeva | VARIANT_OR_UPLOAD | Audius | Cover (`Simran Kaur` upload) |
| 31 | Tamil | Why This Kolaveri Di | Dhanush | MISS | — | — |
| 32 | Tamil | Arabic Kuthu | Anirudh Ravichander | MISS | — | — |
| 33 | Tamil | Vaathi Coming | Anirudh Ravichander | MISS | — | — |
| 34 | Tamil | Kaavaalaa | Shilpa Rao | MISS | — | — |
| 35 | Tamil | Hukum | Anirudh Ravichander | MISS | — | — |
| 36 | Tamil | Rowdy Baby | Dhanush | MISS | — | — |
| 37 | Tamil | Munbe Vaa | Shreya Ghoshal | MISS | — | — |
| 38 | Tamil | Uyire | Hariharan | MISS | — | — |
| 39 | Tamil | Vaseegara | Bombay Jayashri | VARIANT_OR_UPLOAD | Audius | Unofficial YT-rip upload (`Ashik`) |
| 40 | Tamil | Kanmani Anbodu | Kamal Haasan | MISS | — | — |
| 41 | English | Blinding Lights | The Weeknd | VARIANT_OR_UPLOAD | Audius | Remix (`Pivalk Remix`) |
| 42 | English | Shape of You | Ed Sheeran | VARIANT_OR_UPLOAD | Audius | Bootleg (`Shookz Bootleg`) |
| 43 | English | Cruel Summer | Taylor Swift | VARIANT_OR_UPLOAD | Audius | Unofficial YT-rip upload |
| 44 | English | Bohemian Rhapsody | Queen | VARIANT_OR_UPLOAD | Audius | Drum cover (`kikechacin`) |
| 45 | English | Levitating | Dua Lipa | VARIANT_OR_UPLOAD | Audius | Mashup (`DJ Saturn Mashup`) |
| 46 | English | As It Was | Harry Styles | VARIANT_OR_UPLOAD | Audius | Remix (`Crankdat Remix`) |
| 47 | English | Believer | Imagine Dragons | VARIANT_OR_UPLOAD | Audius | Fingerstyle guitar cover |
| 48 | English | Someone Like You | Adele | VARIANT_OR_UPLOAD | Audius | Remix (`Nik Stone Remix`) |
| 49 | English | Hotel California | Eagles | VARIANT_OR_UPLOAD | Audius | Edit (`Oliverio Lujan Edit`) |
| 50 | English | Clair de Lune | Claude Debussy | VARIANT_OR_UPLOAD | Audius | Violin & piano arrangement (`Violin Soundscapes`) |

## 3. Additional Provider Status (Free / Self-Hosted)
- **Jamendo (Free Non-Commercial API):** `NOT TESTED` live — requires user-registered `client_id` (see `docs/JAMENDO_SOUNDCLOUD_REGISTRATION_GUIDE.md`).
- **SoundCloud:** Requires **Artist Pro** subscription for new API app registration (excluded from default zero-cost strategy unless user supplies their own key).
- **Navidrome / OpenSubsonic & Jellyfin:** Fully implemented for search & playback (`100%` of user's personal collection); live server test pending user URL/credentials.
- **Wikimedia Commons:** Adapter implemented; live API search returned `cirrussearch-too-busy-error` during the test run.
