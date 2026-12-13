# PulseWave — Native Audio & DSP Engine

## 1. Real-Time Pipeline (`src-tauri/src/audio/`)
`Symphonia` (demux/decode) -> `Rubato` (`FftFixedInOut` sample-rate & playback speed conversion) -> `DspProcessor` (Preamp + 10-band Biquad EQ + Bass Boost + Volume Normalization + Soft Limiter) -> `HeapRb<f32>` (2-second lock-free ring buffer) -> `CPAL` WASAPI output callback.

## 2. DSP Capabilities (`src-tauri/src/audio/dsp.rs`)
* **10-Band Parametric/Graphic EQ**: `32, 64, 125, 250, 500, 1k, 2k, 4k, 8k, 16k Hz` peaking biquad filters (`-12 dB` to `+12 dB`).
* **Presets**: `Flat`, `Bass Boost`, `Vocal`, `Electronic`, `Acoustic`, `Late Night`, `Custom`.
* **Preamp & Bass Boost**: `-12` to `+12 dB` preamp, `0` to `+12 dB` low-shelf/low-band boost.
* **Clipping Prevention**: Soft-knee `tanh` limiter above `|0.98|` ensures output never exceeds `[-1.0, 1.0]`.
* **Volume Normalization**: Optional RMS envelope follower targeting `-14 LUFS` equivalent level.
* **Playback Speed**: `0.50x` to `2.00x` via `RubatoState`.
* **Spectrum Visualization**: 16-bin peak energy computed on the decoder worker thread (zero allocation on the CPAL callback).
* **EOF Draining**: `draining_eof` waits until `ringbuf` drains before advancing the queue (`playback/mod.rs`).
