# PulseWave — Progressive Streaming Architecture

## 1. Overview
Phase 2 replaces full-file-download-before-playback with `ProgressiveHttpStream` (`src-tauri/src/audio/stream.rs`), an asynchronous HTTP `MediaSource` implementation for Symphonia.

## 2. Streaming Pipeline
1. **Background Producer (`pulsewave-http-stream`)**: Uses `tokio` + `reqwest` (`rustls-tls`) to stream chunks asynchronously (`resp.chunk().await`).
2. **Pre-Buffering Gate**: Blocks `ProgressiveHttpStream::open` only until **64 KiB** (`PREBUFFER_BYTES`) or EOF/error arrives, enabling playback to begin while the rest of the track downloads.
3. **Bounded Memory Backpressure**: Caps the in-memory `VecDeque<u8>` sliding window at **8 MiB** (`MAX_BUFFER_BYTES`) and trims consumed bytes beyond a **512 KiB** lookback window.
4. **HTTP Range Seeking**: When seeking outside the buffered window on servers advertising `Accept-Ranges: bytes` (or HTTP `206`), increments the stream generation counter, cancels the old producer, and spawns a new `Range: bytes=<offset>-` request.
5. **Resilience & Cancellation**: Retries transient HTTP/network failures up to 3 attempts with exponential backoff (`500 ms`, `1000 ms`, `2000 ms`), and cancels immediately on `Drop` when skipping tracks.
6. **UI Indicators**: Exposes `buffering: bool` and `bufferedBytes: u64` in `PlaybackStateSnapshot`.
