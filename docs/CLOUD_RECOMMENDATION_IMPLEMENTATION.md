# Cloud Recommendation Implementation — PulseWave 2.0.0-alpha.1

**Backend:** `src-tauri/src/recommendations/mod.rs` (`generate_hybrid_recommendations`, `submit_listenbrainz_listen`)

## 1. Local + Cloud Hybrid Pipeline
1. **Local Behavioral Scoring:** Ranks indexed tracks from SQLite using play counts (`+2.0`), explicit likes (`+5.0`), and skip penalties (`-1.5`), producing **Daily Flow**, **Discovery Mix**, **Favourite Artist Mix**, **Regional Mixes** (Unicode-detected Kannada, Telugu, Hindi, Tamil), and **Recently Discovered**.
2. **Opt-In ListenBrainz + MusicBrainz Collaborative Filtering:**
   - Controlled strictly by user consent (`prefs.listenbrainz_enabled` in **Settings -> Cloud Recs & Privacy**).
   - Resolves the top affinity artist to a canonical MusicBrainz MBID via `https://musicbrainz.org/ws/2/artist/` (`User-Agent: PulseWave/2.0.0-alpha.1`).
   - Fetches collaborative-filtering radio tracks via `https://api.listenbrainz.org/1/lb-radio/artist/{mbid}?mode=medium`.
   - **Playability Resolution:** Matches every ListenBrainz track against the user's local SQLite library first (`playable_local`), then Audius (`playable_remote`), or honestly labels it `unavailable` (`ListenBrainz Metadata Only — not in local library or open catalog`).
3. **Opt-In Scrobbling:** `submit_listenbrainz_listen` posts to `https://api.listenbrainz.org/1/submit-listens` **only** when both `listenbrainz_enabled == true` and a user token is provided.

## 2. Verification
- Rust unit test `recommendations::tests::hybrid_recommendations_work_offline_with_regional_mixes` -> **PASS** (verifies offline fallback, Kannada Unicode mix generation, and consent guard).
