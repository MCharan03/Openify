use std::collections::VecDeque;
use std::io::{Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use symphonia::core::io::MediaSource;

const MAX_BUFFER_BYTES: usize = 8 * 1024 * 1024; // 8 MiB bounded memory cap
const PREBUFFER_BYTES: usize = 64 * 1024; // 64 KiB before playback starts

struct StreamShared {
    buffer: VecDeque<u8>,
    buffer_start_offset: u64,
    total_len: Option<u64>,
    supports_range: bool,
    eof: bool,
    cancelled: bool,
    error: Option<String>,
    generation: u64,
}

/// Progressive, bounded-memory HTTP audio stream implementing Symphonia's `MediaSource`.
/// Downloads asynchronously in the background while allowing immediate decoding and HTTP Range seeking.
pub struct ProgressiveHttpStream {
    url: String,
    pos: u64,
    shared: Arc<(Mutex<StreamShared>, Condvar)>,
    buffering_flag: Arc<AtomicBool>,
    buffered_bytes_metric: Arc<AtomicU64>,
}

impl ProgressiveHttpStream {
    pub fn open(
        url: String,
        buffering_flag: Arc<AtomicBool>,
        buffered_bytes_metric: Arc<AtomicU64>,
    ) -> Result<Self, String> {
        let shared = Arc::new((
            Mutex::new(StreamShared {
                buffer: VecDeque::with_capacity(256 * 1024),
                buffer_start_offset: 0,
                total_len: None,
                supports_range: false,
                eof: false,
                cancelled: false,
                error: None,
                generation: 1,
            }),
            Condvar::new(),
        ));

        buffering_flag.store(true, Ordering::Relaxed);
        spawn_stream_worker(
            url.clone(),
            0,
            1,
            Arc::clone(&shared),
            Arc::clone(&buffering_flag),
            Arc::clone(&buffered_bytes_metric),
        );

        // Wait for initial metadata (Content-Length / error) or prebuffer
        let (lock, cvar) = &*shared;
        let mut guard = lock.lock().unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(15);
        while guard.buffer.len() < PREBUFFER_BYTES && !guard.eof && guard.error.is_none() {
            let now = std::time::Instant::now();
            if now >= deadline {
                return Err("Timed out waiting for initial audio stream buffer".into());
            }
            let (g, _) = cvar.wait_timeout(guard, deadline - now).unwrap();
            guard = g;
        }
        if let Some(ref err) = guard.error {
            return Err(err.clone());
        }
        drop(guard);

        Ok(Self {
            url,
            pos: 0,
            shared,
            buffering_flag,
            buffered_bytes_metric,
        })
    }
}

impl Drop for ProgressiveHttpStream {
    fn drop(&mut self) {
        let (lock, cvar) = &*self.shared;
        let mut guard = lock.lock().unwrap();
        guard.cancelled = true;
        cvar.notify_all();
        self.buffering_flag.store(false, Ordering::Relaxed);
    }
}

fn spawn_stream_worker(
    url: String,
    start_offset: u64,
    generation: u64,
    shared: Arc<(Mutex<StreamShared>, Condvar)>,
    buffering_flag: Arc<AtomicBool>,
    buffered_bytes_metric: Arc<AtomicU64>,
) {
    std::thread::Builder::new()
        .name("pulsewave-http-stream".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    let (lock, cvar) = &*shared;
                    let mut g = lock.lock().unwrap();
                    if g.generation == generation {
                        g.error = Some(format!("HTTP runtime error: {e}"));
                        cvar.notify_all();
                    }
                    return;
                }
            };

            rt.block_on(async move {
                let client = match reqwest::Client::builder()
                    .timeout(Duration::from_secs(30))
                    .user_agent("PulseWave/0.2.0 (https://example.com)")
                    .build()
                {
                    Ok(c) => c,
                    Err(e) => {
                        let (lock, cvar) = &*shared;
                        let mut g = lock.lock().unwrap();
                        if g.generation == generation {
                            g.error = Some(format!("HTTP client error: {e}"));
                            cvar.notify_all();
                        }
                        return;
                    }
                };

                // Exponential backoff retry up to 3 attempts
                let mut attempt = 0u32;
                let mut resp_opt = None;
                let mut last_err = String::new();

                while attempt < 3 {
                    {
                        let g = shared.0.lock().unwrap();
                        if g.cancelled || g.generation != generation {
                            return;
                        }
                    }

                    let mut req = client.get(&url);
                    if start_offset > 0 {
                        req = req.header(reqwest::header::RANGE, format!("bytes={start_offset}-"));
                    }
                    match req.send().await {
                        Ok(resp) if resp.status().is_success() => {
                            resp_opt = Some(resp);
                            break;
                        }
                        Ok(resp) => {
                            let status = resp.status();
                            if status.as_u16() == 404 || status.as_u16() == 403 {
                                last_err = format!("Stream unavailable (HTTP {status})");
                                break;
                            }
                            last_err = format!("Stream HTTP {status}");
                        }
                        Err(e) => {
                            last_err = format!("Stream request failed: {e}");
                        }
                    }
                    attempt += 1;
                    tokio::time::sleep(Duration::from_millis(250 * (1 << attempt))).await;
                }

                let mut resp = match resp_opt {
                    Some(r) => r,
                    None => {
                        let (lock, cvar) = &*shared;
                        let mut g = lock.lock().unwrap();
                        if g.generation == generation {
                            g.error = Some(last_err);
                            cvar.notify_all();
                        }
                        buffering_flag.store(false, Ordering::Relaxed);
                        return;
                    }
                };

                {
                    let (lock, cvar) = &*shared;
                    let mut g = lock.lock().unwrap();
                    if g.generation != generation || g.cancelled {
                        return;
                    }
                    let accepts_ranges = resp
                        .headers()
                        .get(reqwest::header::ACCEPT_RANGES)
                        .and_then(|v| v.to_str().ok())
                        .map(|v| v.eq_ignore_ascii_case("bytes"))
                        .unwrap_or(false)
                        || resp.status().as_u16() == 206;
                    g.supports_range = accepts_ranges;
                    if start_offset == 0 {
                        g.total_len = resp.content_length();
                    }
                    cvar.notify_all();
                }

                loop {
                    // Backpressure: pause reading from network if buffer is full
                    {
                        let (lock, cvar) = &*shared;
                        let mut g = lock.lock().unwrap();
                        while g.buffer.len() >= MAX_BUFFER_BYTES
                            && !g.cancelled
                            && g.generation == generation
                        {
                            buffering_flag.store(false, Ordering::Relaxed);
                            let (next_g, _) =
                                cvar.wait_timeout(g, Duration::from_millis(100)).unwrap();
                            g = next_g;
                        }
                        if g.cancelled || g.generation != generation {
                            return;
                        }
                    }

                    match resp.chunk().await {
                        Ok(Some(chunk)) => {
                            let (lock, cvar) = &*shared;
                            let mut g = lock.lock().unwrap();
                            if g.cancelled || g.generation != generation {
                                return;
                            }
                            g.buffer.extend(chunk.iter().copied());
                            buffered_bytes_metric.store(g.buffer.len() as u64, Ordering::Relaxed);
                            if g.buffer.len() >= PREBUFFER_BYTES {
                                buffering_flag.store(false, Ordering::Relaxed);
                            }
                            cvar.notify_all();
                        }
                        Ok(None) => {
                            let (lock, cvar) = &*shared;
                            let mut g = lock.lock().unwrap();
                            if g.generation == generation {
                                g.eof = true;
                                buffering_flag.store(false, Ordering::Relaxed);
                                cvar.notify_all();
                            }
                            return;
                        }
                        Err(e) => {
                            let (lock, cvar) = &*shared;
                            let mut g = lock.lock().unwrap();
                            if g.generation == generation {
                                g.error = Some(format!("Stream read error: {e}"));
                                buffering_flag.store(false, Ordering::Relaxed);
                                cvar.notify_all();
                            }
                            return;
                        }
                    }
                }
            });
        })
        .ok();
}

impl Read for ProgressiveHttpStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let (lock, cvar) = &*self.shared;
        let mut g = lock.lock().unwrap();

        loop {
            if g.cancelled {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "Stream cancelled",
                ));
            }
            if let Some(ref err) = g.error {
                return Err(std::io::Error::new(std::io::ErrorKind::Other, err.clone()));
            }

            let buf_end = g.buffer_start_offset + g.buffer.len() as u64;
            if self.pos >= g.buffer_start_offset && self.pos < buf_end {
                let local_idx = (self.pos - g.buffer_start_offset) as usize;
                let avail = g.buffer.len() - local_idx;
                let to_copy = avail.min(buf.len());
                for (i, out) in buf[..to_copy].iter_mut().enumerate() {
                    *out = g.buffer[local_idx + i];
                }
                self.pos += to_copy as u64;

                // Trim already-consumed prefix beyond 512 KiB lookback to keep memory bounded
                let keep_back = 512 * 1024;
                let consumed = (self.pos - g.buffer_start_offset) as usize;
                if consumed > keep_back {
                    let drop_n = consumed - keep_back;
                    g.buffer.drain(..drop_n);
                    g.buffer_start_offset += drop_n as u64;
                    cvar.notify_all();
                }
                return Ok(to_copy);
            }

            if g.eof && self.pos >= buf_end {
                return Ok(0);
            }

            self.buffering_flag.store(true, Ordering::Relaxed);
            let (next_g, _) = cvar.wait_timeout(g, Duration::from_millis(200)).unwrap();
            g = next_g;
        }
    }
}

impl Seek for ProgressiveHttpStream {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        let (lock, cvar) = &*self.shared;
        let mut g = lock.lock().unwrap();
        let target = match pos {
            SeekFrom::Start(p) => p,
            SeekFrom::Current(delta) => (self.pos as i64 + delta).max(0) as u64,
            SeekFrom::End(delta) => {
                let len = g.total_len.ok_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::Unsupported, "Unknown stream length")
                })?;
                (len as i64 + delta).max(0) as u64
            }
        };

        let buf_end = g.buffer_start_offset + g.buffer.len() as u64;
        if target >= g.buffer_start_offset && target <= buf_end {
            self.pos = target;
            return Ok(target);
        }

        if !g.supports_range {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "Server does not support HTTP Range seeking",
            ));
        }

        g.generation += 1;
        let next_gen = g.generation;
        g.buffer.clear();
        g.buffer_start_offset = target;
        g.eof = false;
        g.error = None;
        self.pos = target;
        self.buffering_flag.store(true, Ordering::Relaxed);
        cvar.notify_all();
        drop(g);

        spawn_stream_worker(
            self.url.clone(),
            target,
            next_gen,
            Arc::clone(&self.shared),
            Arc::clone(&self.buffering_flag),
            Arc::clone(&self.buffered_bytes_metric),
        );
        Ok(target)
    }
}

impl MediaSource for ProgressiveHttpStream {
    fn is_seekable(&self) -> bool {
        let g = self.shared.0.lock().unwrap();
        g.supports_range || g.total_len.is_some()
    }

    fn byte_len(&self) -> Option<u64> {
        self.shared.0.lock().unwrap().total_len
    }
}
