# PulseWave — Streaming Reliability Report (M3.5)

* **Progressive Buffering**: `ProgressiveHttpStream` (`src-tauri/src/audio/stream.rs`) prebuffers `64 KiB` before playback starts, capped at an `8 MiB` sliding `VecDeque<u8>` with `512 KiB` lookback trimming.
* **Local HTTP Server Test (`m3_5_progressive_http_stream_over_local_http_server`)**: Verified `ProgressiveHttpStream::open` against a local `TcpListener` serving an `11.4 MB` Audius MP3 with `Accept-Ranges: bytes`.
* **HTTP Range Seeking**: Out-of-buffer seeks issue `Range: bytes=<offset>-` and increment stream generation to cancel prior workers cleanly.
* **Retries & Error Handling**: Exponential backoff (`500 ms`, `1000 ms`, `2000 ms`) up to 3 attempts; invalid track IDs cleanly transition `AudioEngine` to `Stopped` with `lastError` populated.
* **Live Endpoints Verified**: Audius (`api.audius.co/v1`) and Radio Browser (`de1.api.radio-browser.info`, Kannada live stations `kannadahits` & `Live FM`).
