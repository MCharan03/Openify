pub mod dsp;
pub mod stream;

use crate::audio::dsp::{compute_spectrum_bins, DspProcessor, EqConfig};
use crate::audio::stream::ProgressiveHttpStream;
use crate::error::{AppError, AppResult};
use crate::models::{AudioDeviceInfo, PlaybackStatus};
use crate::sources::AudioStreamInput;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::traits::{Consumer, Observer, Producer, Split};
use ringbuf::HeapRb;
use rubato::{FftFixedInOut, Resampler};
use std::fs::File;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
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
    UpdateDsp(EqConfig),
    Shutdown,
}

pub struct SharedAudioMetrics {
    status_code: AtomicU8,
    pub position_ms: AtomicU64,
    pub duration_ms: AtomicU64,
    pub volume_bits: AtomicU32,
    pub muted: AtomicBool,
    pub buffering: Arc<AtomicBool>,
    pub buffered_bytes: Arc<AtomicU64>,
    pub track_finished: AtomicBool,
    pub active_device: Mutex<Option<String>>,
    pub last_error: Mutex<Option<String>>,
    pub spectrum: Mutex<[u8; 16]>,
    pub dsp_config: Mutex<EqConfig>,
}

impl SharedAudioMetrics {
    pub fn new() -> Self {
        Self {
            status_code: AtomicU8::new(0),
            position_ms: AtomicU64::new(0),
            duration_ms: AtomicU64::new(0),
            volume_bits: AtomicU32::new(0.8_f32.to_bits()),
            muted: AtomicBool::new(false),
            buffering: Arc::new(AtomicBool::new(false)),
            buffered_bytes: Arc::new(AtomicU64::new(0)),
            track_finished: AtomicBool::new(false),
            active_device: Mutex::new(None),
            last_error: Mutex::new(None),
            spectrum: Mutex::new([0u8; 16]),
            dsp_config: Mutex::new(EqConfig::default()),
        }
    }

    pub fn get_status(&self) -> PlaybackStatus {
        match self.status_code.load(Ordering::Acquire) {
            1 => PlaybackStatus::Playing,
            2 => PlaybackStatus::Paused,
            _ => PlaybackStatus::Stopped,
        }
    }

    pub fn set_status(&self, status: PlaybackStatus) {
        let code = match status {
            PlaybackStatus::Stopped => 0,
            PlaybackStatus::Playing => 1,
            PlaybackStatus::Paused => 2,
        };
        self.status_code.store(code, Ordering::Release);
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

    pub fn update_dsp(&self, cfg: EqConfig) -> AppResult<()> {
        *self.metrics.dsp_config.lock().unwrap() = cfg.clone();
        self.send(AudioCommand::UpdateDsp(cfg))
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

struct RubatoState {
    resampler: FftFixedInOut<f32>,
    in_buf: Vec<Vec<f32>>,
}

impl RubatoState {
    fn new(src_sr: u32, dst_sr: u32, speed: f32, channels: usize) -> Option<Self> {
        let effective_in = ((src_sr as f64) * (speed as f64)).round().max(8000.0) as usize;
        let out_sr = dst_sr.max(8000) as usize;
        if effective_in == out_sr {
            return None;
        }
        let resampler =
            FftFixedInOut::<f32>::new(effective_in, out_sr, 1024, channels.max(1)).ok()?;
        let in_buf = vec![Vec::with_capacity(2048); channels.max(1)];
        Some(Self { resampler, in_buf })
    }
}

fn audio_worker_loop(rx: mpsc::Receiver<AudioCommand>, metrics: Arc<SharedAudioMetrics>) {
    let mut selected_device: Option<String> = None;
    let mut stream_holder: Option<(cpal::Stream, ringbuf::HeapProd<f32>, u32, u16)> =
        build_cpal_pipeline(selected_device.as_deref(), Arc::clone(&metrics));

    let dst_sr_init = stream_holder.as_ref().map(|x| x.2).unwrap_or(44_100);
    let mut dsp = DspProcessor::new(dst_sr_init);
    let mut eq_cfg = metrics.dsp_config.lock().unwrap().clone();
    let mut rubato_state: Option<RubatoState> = None;

    let mut active_decoder: Option<ActiveDecoder> = None;
    let mut draining_eof = false;
    let mut samples_played: u64 = 0;
    let mut fade_in_remaining: u64 = 0;
    let mut fade_in_total: u64 = 0;

    loop {
        let cmd_opt = if metrics.get_status() == PlaybackStatus::Playing {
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
                    rubato_state = None;
                    metrics.set_status(PlaybackStatus::Stopped);
                    metrics.buffering.store(false, Ordering::Relaxed);
                    metrics.position_ms.store(0, Ordering::Relaxed);
                    *metrics.spectrum.lock().unwrap() = [0u8; 16];
                    samples_played = 0;
                }
                AudioCommand::Pause => {
                    metrics.set_status(PlaybackStatus::Paused);
                }
                AudioCommand::Resume => {
                    if active_decoder.is_some() || draining_eof {
                        metrics.set_status(PlaybackStatus::Playing);
                    }
                }
                AudioCommand::UpdateDsp(new_cfg) => {
                    eq_cfg = new_cfg;
                    dsp.update_config(&eq_cfg);
                    if let Some((_, _, _, src_sr, _)) = active_decoder {
                        if let Some((_, _, dst_sr, dst_ch)) = stream_holder {
                            rubato_state = RubatoState::new(
                                src_sr,
                                dst_sr,
                                eq_cfg.playback_speed.clamp(0.5, 2.0),
                                dst_ch as usize,
                            );
                        }
                    }
                }
                AudioCommand::SetDevice(dev) => {
                    selected_device = dev;
                    stream_holder =
                        build_cpal_pipeline(selected_device.as_deref(), Arc::clone(&metrics));
                    if let Some((_, _, dst_sr, dst_ch)) = stream_holder {
                        dsp.set_sample_rate(dst_sr, &eq_cfg);
                        if let Some((_, _, _, src_sr, _)) = active_decoder {
                            rubato_state = RubatoState::new(
                                src_sr,
                                dst_sr,
                                eq_cfg.playback_speed.clamp(0.5, 2.0),
                                dst_ch as usize,
                            );
                        }
                    }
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
                    *metrics.last_error.lock().unwrap() = None;
                    samples_played = 0;

                    match open_symphonia_decoder(&input, Arc::clone(&metrics)) {
                        Ok((format, decoder, track_id, sr, ch, dur_ms)) => {
                            let final_dur = if dur_ms > 0 { dur_ms } else { duration_hint_ms };
                            metrics.duration_ms.store(final_dur, Ordering::Relaxed);
                            if let Some((_, _, dst_sr, dst_ch)) = stream_holder {
                                rubato_state = RubatoState::new(
                                    sr,
                                    dst_sr,
                                    eq_cfg.playback_speed.clamp(0.5, 2.0),
                                    dst_ch as usize,
                                );
                            }
                            if eq_cfg.crossfade_ms > 0 {
                                fade_in_total =
                                    ((sr as u64) * (eq_cfg.crossfade_ms.min(12_000) as u64)) / 1000;
                                fade_in_remaining = fade_in_total;
                            } else {
                                fade_in_total = 0;
                                fade_in_remaining = 0;
                            }
                            active_decoder = Some((format, decoder, track_id, sr, ch));
                            metrics.set_status(PlaybackStatus::Playing);
                        }
                        Err(e) => {
                            *metrics.last_error.lock().unwrap() = Some(e.to_string());
                            active_decoder = None;
                            metrics.buffering.store(false, Ordering::Relaxed);
                            metrics.set_status(PlaybackStatus::Stopped);
                        }
                    }
                }
            }
        }

        if metrics.get_status() == PlaybackStatus::Playing {
            if let (
                Some((ref mut format, ref mut decoder, track_id, src_sr, src_ch)),
                Some((_, ref mut prod, dst_sr, dst_ch)),
            ) = (&mut active_decoder, &mut stream_holder)
            {
                if prod.vacant_len() < (*dst_sr as usize * *dst_ch as usize) / 8 {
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

                                // Update lightweight visualization bins on worker thread
                                *metrics.spectrum.lock().unwrap() = compute_spectrum_bins(raw);

                                push_processed_samples(
                                    raw,
                                    *src_ch,
                                    *src_sr,
                                    *dst_ch,
                                    *dst_sr,
                                    eq_cfg.mono,
                                    &mut fade_in_remaining,
                                    fade_in_total,
                                    &mut rubato_state,
                                    &mut dsp,
                                    prod,
                                );
                            }
                            Err(SymphoniaError::DecodeError(_)) => continue,
                            Err(_) => {
                                active_decoder = None;
                                draining_eof = true;
                            }
                        }
                    }
                    Err(_) => {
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
                    metrics.set_status(PlaybackStatus::Stopped);
                    *metrics.spectrum.lock().unwrap() = [0u8; 16];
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
                let is_playing = cb_metrics.get_status() == PlaybackStatus::Playing;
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

#[allow(clippy::too_many_arguments)]
fn push_processed_samples(
    raw: &[f32],
    src_ch: u16,
    _src_sr: u32,
    dst_ch: u16,
    _dst_sr: u32,
    mono: bool,
    fade_in_remaining: &mut u64,
    fade_in_total: u64,
    rubato_state: &mut Option<RubatoState>,
    dsp: &mut DspProcessor,
    prod: &mut ringbuf::HeapProd<f32>,
) {
    let sc = src_ch.max(1) as usize;
    let dc = dst_ch.max(1) as usize;
    let src_frames = raw.len() / sc;
    if src_frames == 0 {
        return;
    }

    let get_sample = |f: usize, c: usize, fade_rem: u64| -> f32 {
        let base = if mono && sc >= 2 {
            (raw[f * sc] + raw[f * sc + 1]) * 0.5
        } else {
            raw[f * sc + c.min(sc - 1)]
        };
        if fade_rem > 0 && fade_in_total > 0 {
            let done = fade_in_total.saturating_sub(fade_rem);
            let gain = (done as f32 / fade_in_total as f32).clamp(0.0, 1.0);
            base * gain
        } else {
            base
        }
    };

    if let Some(rs) = rubato_state {
        for f in 0..src_frames {
            let rem = *fade_in_remaining;
            for c in 0..dc {
                rs.in_buf[c].push(get_sample(f, c, rem));
            }
            if *fade_in_remaining > 0 {
                *fade_in_remaining -= 1;
            }
        }
        let needed = rs.resampler.input_frames_next();
        while rs.in_buf[0].len() >= needed {
            let chunk: Vec<Vec<f32>> = rs
                .in_buf
                .iter_mut()
                .map(|ch| ch.drain(..needed).collect())
                .collect();
            if let Ok(out_ch) = rs.resampler.process(&chunk, None) {
                let out_frames = out_ch[0].len();
                for f in 0..out_frames {
                    for (c, ch_vec) in out_ch.iter().enumerate() {
                        let s = dsp.process_sample(c, ch_vec[f]);
                        let _ = prod.try_push(s);
                    }
                }
            }
        }
        return;
    }

    for f in 0..src_frames {
        let rem = *fade_in_remaining;
        for c in 0..dc {
            let s = dsp.process_sample(c, get_sample(f, c, rem));
            let _ = prod.try_push(s);
        }
        if *fade_in_remaining > 0 {
            *fade_in_remaining -= 1;
        }
    }
}

fn open_symphonia_decoder(
    input: &AudioStreamInput,
    metrics: Arc<SharedAudioMetrics>,
) -> AppResult<OpenedDecoder> {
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
            hint.with_extension("mp3");
            let stream = ProgressiveHttpStream::open(
                url.clone(),
                Arc::clone(&metrics.buffering),
                Arc::clone(&metrics.buffered_bytes),
            )
            .map_err(AppError::Audio)?;
            MediaSourceStream::new(Box::new(stream), Default::default())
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
        let data_bytes = num_samples * 2;
        let mut f = File::create(path).unwrap();
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + data_bytes).to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap();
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

        let metrics = Arc::new(SharedAudioMetrics::new());
        let (mut format, mut decoder, track_id, sr, ch, dur_ms) =
            open_symphonia_decoder(&AudioStreamInput::LocalFile(wav), metrics).unwrap();
        assert_eq!(sr, 44_100);
        assert_eq!(ch, 1);
        assert!(dur_ms >= 190 && dur_ms <= 210);

        let pkt = format.next_packet().unwrap();
        assert_eq!(pkt.track_id(), track_id);
        let decoded = decoder.decode(&pkt).unwrap();
        assert!(decoded.frames() > 0);
    }

    #[test]
    fn rubato_resampler_converts_44100_to_48000() {
        let rs = RubatoState::new(44_100, 48_000, 1.0, 2).unwrap();
        let mut dsp = DspProcessor::new(48_000);
        let rb = HeapRb::<f32>::new(48_000 * 2);
        let (mut prod, _cons) = rb.split();
        let dummy = vec![0.1_f32; 4096 * 2];
        let mut opt = Some(rs);
        let mut fade_rem = 0u64;
        push_processed_samples(
            &dummy,
            2,
            44_100,
            2,
            48_000,
            false,
            &mut fade_rem,
            0,
            &mut opt,
            &mut dsp,
            &mut prod,
        );
        assert!(prod.occupied_len() > 0);
    }

    #[test]
    fn symphonia_rejects_missing_or_corrupt_file() {
        let dir = tempdir().unwrap();
        let metrics = Arc::new(SharedAudioMetrics::new());
        let missing = dir.path().join("missing.mp3");
        assert!(open_symphonia_decoder(
            &AudioStreamInput::LocalFile(missing),
            Arc::clone(&metrics)
        )
        .is_err());

        let corrupt = dir.path().join("corrupt.flac");
        std::fs::write(&corrupt, b"not-a-valid-flac-stream").unwrap();
        assert!(open_symphonia_decoder(&AudioStreamInput::LocalFile(corrupt), metrics).is_err());
    }
}
