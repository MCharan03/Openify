# PulseWave — Music Provider Integration

## 1. Unified `MusicSource` Trait (`src-tauri/src/sources/mod.rs`)
All local and remote providers implement `MusicSource`:
- `search(query, limit)`
- `resolve_stream(external_id)`
- `health_check()`

## 2. Implemented Providers
| Provider | Capabilities | Auth & Compliance |
| :--- | :--- | :--- |
| **LocalFS (`LocalSource`)** | Recursive `walkdir` scan, `lofty` tag/artwork extraction, SQLite FTS5 Unicode search (Kannada, Telugu, Hindi, English), SHA-256 deduplication | Local filesystem; offline |
| **Audius (`AudiusSource`)** | Track search, artist search, playlist discovery, trending tracks (by genre + pagination), artist profiles/tracks, public stream resolution, HTTP `429` `Retry-After` handling | Public `api.audius.co/v1`; respects `is_streamable` & `access.stream`; no gated/DRM bypass |
| **Internet Archive (`InternetArchiveSource`)** | `archive.org/advancedsearch.php` (`etree` & `opensource_audio`), `/metadata/{id}` MP3/FLAC/OGG resolution | Unauthenticated public-domain / CC collections |
| **OpenSubsonic / Navidrome (`OpenSubsonicSource`)** | Modular `/rest/stream` adapter | User-configured server URL & token |
| **Jellyfin (`JellyfinSource`)** | Modular `/Audio/{id}/stream` adapter | User-configured server URL & API key |

## 3. Metadata & Lyrics (`src-tauri/src/lyrics_meta/mod.rs`)
* **LRCLIB**: `https://lrclib.net/api/get` with descriptive `User-Agent`, `[mm:ss.xx]` LRC parser, plain-text fallback, and SQLite `lyrics_cache` persistence.
* **MusicBrainz + Cover Art Archive**: `musicbrainz.org/ws/2/recording/` + `coverartarchive.org/release/{mbid}/front-500` fallback, with embedded `lofty` artwork cached locally and served via `get_artwork_data_url`.
