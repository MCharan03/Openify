use crate::error::{AppError, AppResult};
use crate::models::{AudioDeviceInfo, PlaybackStatus};
use crate::sources::AudioStreamInput;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::traits::{Consumer, Observer, Producer, Split};
use ringbuf::HeapRb;
use std::fs::File;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;

pub enum AudioCommand {
    LoadAndPlay {
        input: AudioStreamInput,
        duration_hint_ms: u64,
    },
    Pause,
    Resume,
    Stop,
    Seek(u64),
    SetDevice(Option<String>),
    Shutdown,
}

pub struct SharedAudioMetrics {
    pub status: Mutex<PlaybackStatus>,
    pub position_ms: AtomicU64,
    pub duration_ms: AtomicU64,
    pub volume_bits: AtomicU32, // f32 bits
    pub muted: AtomicBool,
    pub track_finished: AtomicBool,
    pub active_device: Mutex<Option<String>>,
}

impl SharedAudioMetrics {
    pub fn new() -> Self {
        Self {
            status: Mutex::new(PlaybackStatus::Stopped),
            position_ms: AtomicU64::new(0),
            duration_ms: AtomicU64::new(0),
            volume_bits: AtomicU32::new(0.8_f32.to_bits()),
            muted: AtomicBool::new(false),
            track_finished: AtomicBool::new(false),
            active_device: Mutex::new(None),
        }
    }

    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume_bits.load(Ordering::Relaxed))
    }
}

impl Default for SharedAudioMetrics {
    fn default() -> Self {
        Self::new()
    }
}

pub struct AudioEngine {
    tx: mpsc::Sender<AudioCommand>,
    pub metrics: Arc<SharedAudioMetrics>,
    _worker: Option<JoinHandle<()>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let metrics = Arc::new(SharedAudioMetrics::new());
        let worker_metrics = Arc::clone(&metrics);

        let handle = thread::Builder::new()
            .name("pulsewave-audio".into())
            .spawn(move || audio_worker_loop(rx, worker_metrics))
            .expect("Failed to spawn audio thread");

        Self {
            tx,
            metrics,
            _worker: Some(handle),
        }
    }

    pub fn list_output_devices() -> AppResult<Vec<AudioDeviceInfo>> {
        let host = cpal::default_host();
        let default_name = host.default_output_device().and_then(|d| d.name().ok());
        let devices = host
            .output_devices()
            .map_err(|e| AppError::Audio(format!("Failed to enumerate audio devices: {e}")))?;

        let mut out = Vec::new();
        for dev in devices {
            if let Ok(name) = dev.name() {
                let is_default = default_name.as_deref() == Some(name.as_str());
                out.push(AudioDeviceInfo { name, is_default });
            }
        }
        Ok(out)
    }

    pub fn send(&self, cmd: AudioCommand) -> AppResult<()> {
        self.tx
            .send(cmd)
            .map_err(|e| AppError::Audio(format!("Audio thread channel closed: {e}")))
    }

    pub fn set_volume(&self, volume: f32) {
        let clamped = volume.clamp(0.0, 1.0);
        self.metrics
            .volume_bits
            .store(clamped.to_bits(), Ordering::Relaxed);
    }

    pub fn set_muted(&self, muted: bool) {
        self.metrics.muted.store(muted, Ordering::Relaxed);
    }
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        let _ = self.tx.send(AudioCommand::Shutdown);
        if let Some(h) = self._worker.take() {
            let _ = h.join();
        }
    }
}

type ActiveDecoder = (
    Box<dyn symphonia::core::formats::FormatReader>,
    Box<dyn symphonia::core::codecs::Decoder>,
    u32,
    u32,
    u16,
);

type OpenedDecoder = (
    Box<dyn symphonia::core::formats::FormatReader>,
    Box<dyn symphonia::core::codecs::Decoder>,
    u32,
    u32,
    u16,
    u64,
);

/// Self-contained decoder + CPAL WASAPI loop running on the dedicated audio thread.
fn audio_worker_loop(rx: mpsc::Receiver<AudioCommand>, metrics: Arc<SharedAudioMetrics>) {
    let mut selected_device: Option<String> = None;
    let mut stream_holder: Option<(cpal::Stream, ringbuf::HeapProd<f32>, u32, u16)> =
        build_cpal_pipeline(selected_device.as_deref(), Arc::clone(&metrics));

    let mut active_decoder: Option<ActiveDecoder> = None;
    let mut draining_eof = false;
    let mut samples_played: u64 = 0;

    loop {
        // Drain pending commands non-blockingly when playing, or block when idle
        let cmd_opt = if *metrics.status.lock().unwrap() == PlaybackStatus::Playing {
            rx.try_recv().ok()
        } else {
            rx.recv().ok()
        };

        if let Some(cmd) = cmd_opt {
            match cmd {
                AudioCommand::Shutdown => {
                    drop(active_decoder);
                    drop(stream_holder);
                    break;
                }
                AudioCommand::Stop => {
                    active_decoder = None;
                    draining_eof = false;
                    *metrics.status.lock().unwrap() = PlaybackStatus::Stopped;
                    metrics.position_ms.store(0, Ordering::Relaxed);
                    samples_played = 0;
                }
                AudioCommand::Pause => {
                    *metrics.status.lock().unwrap() = PlaybackStatus::Paused;
                }
                AudioCommand::Resume => {
                    if active_decoder.is_some() || draining_eof {
                        *metrics.status.lock().unwrap() = PlaybackStatus::Playing;
                    }
                }
                AudioCommand::SetDevice(dev) => {
                    selected_device = dev;
                    stream_holder =
                        build_cpal_pipeline(selected_device.as_deref(), Arc::clone(&metrics));
                }
                AudioCommand::Seek(target_ms) => {
                    if let Some((ref mut format, ref mut decoder, track_id, sr, _)) = active_decoder
                    {
                        let secs = target_ms / 1000;
                        let frac = ((target_ms % 1000) as f64) / 1000.0;
                        if format
                            .seek(
                                SeekMode::Accurate,
                                SeekTo::Time {
                                    time: Time::new(secs, frac),
                                    track_id: Some(track_id),
                                },
                            )
                            .is_ok()
                        {
                            decoder.reset();
                            samples_played = (target_ms * sr as u64) / 1000;
                            metrics.position_ms.store(target_ms, Ordering::Relaxed);
                        }
                    }
                }
                AudioCommand::LoadAndPlay {
                    input,
                    duration_hint_ms,
                } => {
                    draining_eof = false;
                    metrics.track_finished.store(false, Ordering::Relaxed);
                    metrics.position_ms.store(0, Ordering::Relaxed);
                    samples_played = 0;

                    match open_symphonia_decoder(&input) {
                        Ok((format, decoder, track_id, sr, ch, dur_ms)) => {
                            let final_dur = if dur_ms > 0 { dur_ms } else { duration_hint_ms };
                            metrics.duration_ms.store(final_dur, Ordering::Relaxed);
                            active_decoder = Some((format, decoder, track_id, sr, ch));
                            *metrics.status.lock().unwrap() = PlaybackStatus::Playing;
                        }
                        Err(e) => {
                            eprintln!("Failed to open audio stream: {e}");
                            active_decoder = None;
                            *metrics.status.lock().unwrap() = PlaybackStatus::Stopped;
                        }
                    }
                }
            }
        }

        // Decode next packet into ring buffer when playing
        if *metrics.status.lock().unwrap() == PlaybackStatus::Playing {
            if let (
                Some((ref mut format, ref mut decoder, track_id, src_sr, src_ch)),
                Some((_, ref mut prod, dst_sr, dst_ch)),
            ) = (&mut active_decoder, &mut stream_holder)
            {
                if prod.vacant_len() < (*dst_sr as usize * *dst_ch as usize) / 10 {
                    thread::sleep(std::time::Duration::from_millis(5));
                    continue;
                }

                match format.next_packet() {
                    Ok(packet) => {
                        if packet.track_id() != *track_id {
                            continue;
                        }
                        match decoder.decode(&packet) {
                            Ok(decoded) => {
                                let spec = *decoded.spec();
                                let mut sbuf =
                                    SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
                                sbuf.copy_interleaved_ref(decoded);
                                let raw = sbuf.samples();
                                let frames = raw.len() / (*src_ch as usize).max(1);
                                samples_played += frames as u64;
                                let pos_ms = (samples_played * 1000) / (*src_sr as u64).max(1);
                                metrics.position_ms.store(pos_ms, Ordering::Relaxed);

                                // Simple linear channel/rate adaptation for Phase 1
                                push_adapted_samples(raw, *src_ch, *src_sr, *dst_ch, *dst_sr, prod);
                            }
                            Err(SymphoniaError::DecodeError(_)) => continue,
                            Err(_) => {
                                active_decoder = None;
                                draining_eof = true;
                            }
                        }
                    }
                    Err(_) => {
                        // End of stream: drain remaining samples in ring buffer before stopping
                        active_decoder = None;
                        draining_eof = true;
                    }
                }
            } else if draining_eof {
                let empty = stream_holder
                    .as_ref()
                    .map(|(_, prod, _, _)| prod.is_empty())
                    .unwrap_or(true);
                if empty {
                    draining_eof = false;
                    metrics.track_finished.store(true, Ordering::Relaxed);
                    *metrics.status.lock().unwrap() = PlaybackStatus::Stopped;
                } else {
                    thread::sleep(std::time::Duration::from_millis(10));
                }
            } else {
                thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    }
}

fn build_cpal_pipeline(
    device_name: Option<&str>,
    metrics: Arc<SharedAudioMetrics>,
) -> Option<(cpal::Stream, ringbuf::HeapProd<f32>, u32, u16)> {
    let host = cpal::default_host();
    let device = match device_name {
        Some(name) => host
            .output_devices()
            .ok()?
            .find(|d| d.name().ok().as_deref() == Some(name))
            .or_else(|| host.default_output_device()),
        None => host.default_output_device(),
    }?;

    if let Ok(name) = device.name() {
        *metrics.active_device.lock().unwrap() = Some(name);
    }

    let config = device.default_output_config().ok()?;
    let sample_rate = config.sample_rate().0;
    let channels = config.channels();

    let rb = HeapRb::<f32>::new((sample_rate as usize) * (channels as usize) * 2);
    let (prod, mut cons) = rb.split();
    let cb_metrics = Arc::clone(&metrics);

    let stream = device
        .build_output_stream(
            &config.into(),
            move |data: &mut [f32], _| {
                let is_playing = *cb_metrics.status.lock().unwrap() == PlaybackStatus::Playing;
                let vol = if cb_metrics.muted.load(Ordering::Relaxed) {
                    0.0
                } else {
                    cb_metrics.volume()
                };
                if !is_playing {
                    data.fill(0.0);
                    return;
                }
                for sample in data.iter_mut() {
                    *sample = cons.try_pop().unwrap_or(0.0) * vol;
                }
            },
            |err| eprintln!("CPAL stream error: {err}"),
            None,
        )
        .ok()?;

    stream.play().ok()?;
    Some((stream, prod, sample_rate, channels))
}

fn push_adapted_samples(
    raw: &[f32],
    src_ch: u16,
    src_sr: u32,
    dst_ch: u16,
    dst_sr: u32,
    prod: &mut ringbuf::HeapProd<f32>,
) {
    let sc = src_ch.max(1) as usize;
    let dc = dst_ch.max(1) as usize;
    let src_frames = raw.len() / sc;
    if src_frames == 0 {
        return;
    }

    if src_sr == dst_sr && sc == dc {
        for &s in raw {
            let _ = prod.try_push(s);
        }
        return;
    }

    let ratio = src_sr as f64 / dst_sr.max(1) as f64;
    let dst_frames = ((src_frames as f64) / ratio).ceil() as usize;
    for df in 0..dst_frames {
        let sf = ((df as f64) * ratio) as usize;
        let sf_clamped = sf.min(src_frames - 1);
        for c in 0..dc {
            let src_c = c.min(sc - 1);
            let sample = raw[sf_clamped * sc + src_c];
            let _ = prod.try_push(sample);
        }
    }
}

fn open_symphonia_decoder(input: &AudioStreamInput) -> AppResult<OpenedDecoder> {
    let mut hint = Hint::new();
    let mss = match input {
        AudioStreamInput::LocalFile(path) => {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                hint.with_extension(ext);
            }
            let file = File::open(path)?;
            MediaSourceStream::new(Box::new(file), Default::default())
        }
        AudioStreamInput::RemoteUrl(url) => {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| AppError::Audio(format!("Failed to create HTTP runtime: {e}")))?;
            let bytes = rt.block_on(async {
                let client = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(30))
                    .user_agent("PulseWave/0.1.0 (https://example.com)")
                    .build()
                    .map_err(|e| AppError::Audio(format!("HTTP client init failed: {e}")))?;
                let resp = client
                    .get(url)
                    .send()
                    .await
                    .map_err(|e| AppError::Audio(format!("Remote audio fetch failed: {e}")))?;
                if !resp.status().is_success() {
                    return Err(AppError::Audio(format!(
                        "Remote audio server returned HTTP {}",
                        resp.status()
                    )));
                }
                resp.bytes()
                    .await
                    .map_err(|e| AppError::Audio(format!("Remote audio read failed: {e}")))
            })?;
            let cursor = std::io::Cursor::new(bytes.to_vec());
            MediaSourceStream::new(Box::new(cursor), Default::default())
        }
    };

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions {
                enable_gapless: true,
                ..Default::default()
            },
            &MetadataOptions::default(),
        )
        .map_err(|e| AppError::Audio(format!("Unsupported audio format: {e}")))?;

    let format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| AppError::Audio("No default audio track found".into()))?;
    let track_id = track.id;
    let sr = track.codec_params.sample_rate.unwrap_or(44_100);
    let ch = track
        .codec_params
        .channels
        .map(|c| c.count() as u16)
        .unwrap_or(2);
    let dur_ms = match (track.codec_params.n_frames, track.codec_params.sample_rate) {
        (Some(n), Some(r)) if r > 0 => (n * 1000) / (r as u64),
        _ => 0,
    };

    let decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| AppError::Audio(format!("Failed to initialize decoder: {e}")))?;

    Ok((format, decoder, track_id, sr, ch, dur_ms))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    fn write_test_wav(path: &std::path::Path, duration_ms: u32, sample_rate: u32) {
        let num_samples = (sample_rate * duration_ms) / 1000;
        let data_bytes = num_samples * 2; // mono 16-bit PCM
        let mut f = File::create(path).unwrap();
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + data_bytes).to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap(); // PCM
        f.write_all(&1u16.to_le_bytes()).unwrap(); // mono
        f.write_all(&sample_rate.to_le_bytes()).unwrap();
        f.write_all(&(sample_rate * 2).to_le_bytes()).unwrap();
        f.write_all(&2u16.to_le_bytes()).unwrap();
        f.write_all(&16u16.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_bytes.to_le_bytes()).unwrap();
        for i in 0..num_samples {
            let t = (i as f32) / (sample_rate as f32);
            let sample = ((t * 440.0 * 2.0 * std::f32::consts::PI).sin() * 8000.0) as i16;
            f.write_all(&sample.to_le_bytes()).unwrap();
        }
    }

    #[test]
    fn shared_metrics_clamp_volume() {
        let engine = AudioEngine::new();
        engine.set_volume(1.5);
        assert!((engine.metrics.volume() - 1.0).abs() < f32::EPSILON);
        engine.set_volume(-0.2);
        assert!((engine.metrics.volume() - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn symphonia_decodes_generated_wav_fixture() {
        let dir = tempdir().unwrap();
        let wav = dir.path().join("tone.wav");
        write_test_wav(&wav, 200, 44_100);

        let (mut format, mut decoder, track_id, sr, ch, dur_ms) =
            open_symphonia_decoder(&AudioStreamInput::LocalFile(wav)).unwrap();
        assert_eq!(sr, 44_100);
        assert_eq!(ch, 1);
        assert!(dur_ms >= 190 && dur_ms <= 210);

        let pkt = format.next_packet().unwrap();
        assert_eq!(pkt.track_id(), track_id);
        let decoded = decoder.decode(&pkt).unwrap();
        assert!(decoded.frames() > 0);
    }

    #[test]
    fn symphonia_rejects_missing_or_corrupt_file() {
        let dir = tempdir().unwrap();
        let missing = dir.path().join("missing.mp3");
        assert!(open_symphonia_decoder(&AudioStreamInput::LocalFile(missing)).is_err());

        let corrupt = dir.path().join("corrupt.flac");
        std::fs::write(&corrupt, b"not-a-valid-flac-stream").unwrap();
        assert!(open_symphonia_decoder(&AudioStreamInput::LocalFile(corrupt)).is_err());
    }
}
