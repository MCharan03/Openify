# PulseWave v0.3.0 — Release Notes (Phase 3)

## Highlights
- **Intelligent Multilingual Search**: Unicode FTS5 indexing (preserving Kannada, Telugu, Hindi, Tamil combining marks), romanized regional query expansion, and Levenshtein typo tolerance.
- **Regional Live Radio**: Integrated Radio Browser API for Kannada, Telugu, Hindi, Tamil, and English live streams alongside Audius, Internet Archive, OpenSubsonic, and Jellyfin.
- **Professional Audio DSP**: Lock-free `AtomicU8` CPAL WASAPI callback, `Rubato` sample-rate/speed conversion, 10-band EQ + presets, stereo balance, volume normalization, and soft-knee clipping limiter.
- **Smart Library & Windows Integration**: `notify` live folder watcher, missing-file pruning, `.m3u8` export, Listening Statistics, AMOLED/Dark/Light themes, Windows SMTC, and WebView destroy-on-tray mode.
- **Security Hardening**: Canonicalized path-traversal guard on `get_artwork_data_url`, strict TLS, parameterized SQLite queries, and zero npm vulnerabilities.

*Note: The Windows release executable (`pulsewave.exe`) is unsigned.*
