# Cloud Recommendation Architecture — PulseWave Phase 5.0

**Goal:** Deliver Spotify-grade personalization (Daily Mixes, Discover Weekly, Artist Radio, "Fans Also Like", Mood/Language Mixes) without access to Spotify's deprecated `/v1/recommendations`, `/audio-features`, or `/related-artists` endpoints, and without requiring a paid LLM API.

---

## 1. Available Open Data & Algorithmic Building Blocks

| Signal / Source | Mechanism | Licensing & Cost | Role in PulseWave |
| --- | --- | --- | --- |
| **ListenBrainz Collaborative Filtering** | Implicit-feedback ALS & 300-minute session-windowed co-occurrence across millions of community listens | Open MetaBrainz data (CC / open-source); **$0** API | Powers **"Similar Artists"**, **"Similar Recordings"**, and **LB Radio** (`GET /1/lb-radio/artist/{mbid}` with `easy`/`medium`/`hard` exploration modes). |
| **MusicBrainz Metadata Graph** | Canonical Artist/Recording/Release MBIDs, ISRC links, artist credits, language/script tags, folksonomy genres | CC0 / GPL data; **$0** | Resolves local files, Audius/SoundCloud tracks, and streaming tracks into unified MBIDs so collaborative filtering works across providers. |
| **Local Behavioral Telemetry** *(Already in SQLite)* | Track completion %, skip penalty, repeat count, explicit Likes, time-of-day, language tags (Kannada/Telugu/Hindi/Tamil/English) | 100% local user data; **$0** | Personalizes ranking so recommendations adapt to *this user's* skips, repeats, and regional language preferences. |
| **Client-Side Audio Features** *(Optional Rust/Essentia)* | Local BPM, spectral centroid, loudness/RMS, energy extracted during library scan | Open-source DSP; **$0** | Replaces Spotify's deprecated `/v1/audio-features` for local tracks (mood/tempo mixes). |
| **ListenBrainz JSPF Playlists** | Community & weekly discovery playlists in JSON Shareable Playlist Format | Open API; **$0** | Supplies "Discover Weekly"-style exploratory seeds. |

---

## 2. Recommended Hybrid Pipeline ("Resolve-and-Rank")

```text
  [Local Listening History]       [ListenBrainz Public API]        [MusicBrainz MBID Graph]
  (completions, skips, likes)     (LB Radio, similar-artists)       (ISRCs, genres, scripts)
               \                             |                               /
                +----------------------------+------------------------------+
                                             v
                        [PulseWave Hybrid Recommendation Engine]
                        1. Seed Selection (Top Artists / Mood / Time-of-Day)
                        2. Candidate Generation (ListenBrainz CF + Local Graph)
                        3. Playability Resolution (Local -> Navidrome -> SoundCloud/Audius -> Optional BYO-Sub)
                        4. Behavioral Re-Ranking (boost completions/language, penalize skips)
                                             v
                   Daily Mixes  |  Discovery Mix  |  Artist Radio  |  Language Mixes
```

**Why "Playability Resolution" Matters:** A recommendation is useless if the user cannot play it. Every candidate MBID/title from ListenBrainz is resolved against the user's **actually enabled playback sources** in priority order (Local/Navidrome first for zero-latency lossless playback, then open streams, then optional BYO-subscription adapter), or explicitly marked as `Metadata Only` if no playable source is connected.

---

## 3. Local Processing vs. Optional Cloud Backend

| Dimension | Option 1: Client-Side + Public ListenBrainz API *(Recommended Default)* | Option 2: Optional Self-Hosted Cloud Backend (Docker) |
| --- | --- | --- |
| **Infrastructure Cost** | **$0/mo** (no servers to run) | User's own VPS / home server (~$5–$10/mo or $0 on NAS) |
| **Privacy** | Listening history stays in local SQLite; optional opt-in scrobbling to ListenBrainz | Full user ownership; multi-device history sync |
| **Compute & Latency** | Sub-millisecond local SQLite + cached HTTP JSON from `api.listenbrainz.org` | DuckDB / Parquet offline ListenBrainz dumps + vector similarity index |
| **Setup Friction** | **Zero setup** — works out of the box in `pulsewave.exe` | Requires Docker / server URL configuration |
| **Recommendation** | **Default for Phase 5** | Future opt-in companion alongside Navidrome/Jellyfin |
