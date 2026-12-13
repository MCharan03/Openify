# PulseWave — Audio Quality & DSP Report (M3.4)

## 1. Architecture & Real-Time Safety
* **Lock-Free Audio Callback**: `SharedAudioMetrics` uses `AtomicU8` (`status_code`), `AtomicU32` (`volume_bits`), `AtomicBool` (`muted`), and `ringbuf::HeapCons::try_pop()`. Zero mutexes, allocations, or network calls run on the CPAL WASAPI thread.
* **Resampling & Speed**: `rubato::FftFixedInOut` handles sample-rate mismatches (verified `44.1 kHz -> 48 kHz` in `rubato_resampler_converts_44100_to_48000`) and playback speed (`0.5x–2.0x`).
* **10-Band EQ, Balance, Preamp & Limiter**: `DspProcessor` (`src-tauri/src/audio/dsp.rs`) applies peaking biquads, stereo balance attenuation, optional RMS volume normalization, and soft-knee `tanh` clipping protection (`[-1.0, 1.0]`, verified in `eq_and_limiter_prevent_clipping`).
* **EOF Draining**: `draining_eof` ensures `ringbuf` drains completely before advancing tracks (`m1_4` verified `121.9 ms` WAV startup).
* **Supported Formats**: MP3, FLAC, WAV, OGG Vorbis, AAC/M4A via `symphonia` (gapless metadata enabled).
