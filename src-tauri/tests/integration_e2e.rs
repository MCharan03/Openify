use pulsewave_lib::audio::{AudioCommand, AudioEngine};
use pulsewave_lib::db::Database;
use pulsewave_lib::indexer::scan_folder;
use pulsewave_lib::models::{PlaybackStatus, RepeatMode};
use pulsewave_lib::playback::PlaybackController;
use pulsewave_lib::sources::{AudiusSource, MusicSource};
use std::fs::File;
use std::io::Write;
use std::time::{Duration, Instant};
use tempfile::tempdir;

fn write_wav_fixture(path: &std::path::Path, duration_ms: u32, freq_hz: f32) {
    let sample_rate = 44_100u32;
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
        let sample = ((t * freq_hz * 2.0 * std::f32::consts::PI).sin() * 6000.0) as i16;
        f.write_all(&sample.to_le_bytes()).unwrap();
    }
}

#[test]
fn m1_4_end_to_end_scan_search_playback_and_cleanup() {
    let dir = tempdir().unwrap();
    let music_dir = dir.path().join("music");
    let artwork_dir = dir.path().join("artwork");
    let db_path = dir.path().join("pulsewave_test.db");
    std::fs::create_dir_all(&music_dir).unwrap();

    let t1 = music_dir.join("Alpha_Track.wav");
    let t2 = music_dir.join("Beta_Track.wav");
    let t1_dup = music_dir.join("Alpha_Copy.wav");
    write_wav_fixture(&t1, 1500, 440.0);
    write_wav_fixture(&t2, 1500, 523.25);
    std::fs::copy(&t1, &t1_dup).unwrap();

    let db = Database::open(&db_path).unwrap();
    let scan = scan_folder(&db, &music_dir, &artwork_dir).unwrap();
    assert_eq!(scan.scanned_files, 3);
    assert_eq!(scan.added, 2);
    assert_eq!(scan.skipped_duplicates, 1);

    // Measure FTS5 search latency
    let t0 = Instant::now();
    let hits = db.search_tracks("Alpha", 20).unwrap();
    let search_elapsed = t0.elapsed();
    println!("FTS5 search latency: {:?}", search_elapsed);
    assert_eq!(hits.len(), 1);
    assert!(search_elapsed < Duration::from_millis(50));

    // Playlists & persistence across DB reopen
    let pl = db.create_playlist("QA Mix", None).unwrap();
    db.add_track_to_playlist(pl.id, hits[0].id).unwrap();
    drop(db);

    let db_reopened = Database::open(&db_path).unwrap();
    assert_eq!(db_reopened.list_tracks(50, 0).unwrap().len(), 2);
    assert_eq!(db_reopened.list_playlist_tracks(pl.id).unwrap().len(), 1);

    // Native playback controller: play, pause, resume, seek, volume, next, prev, shuffle, repeat, stop
    let mut tracks = db_reopened.list_tracks(50, 0).unwrap();
    let identity = "qa_local_01";
    let (recording, candidate, _) = db_reopened.recording_match(identity, None, Some(tracks[0].id)).unwrap();
    assert_eq!(candidate, Some(tracks[0].id));
    let corrected = db_reopened.recording_match(identity, Some(tracks[1].id), None).unwrap().0;
    assert_ne!(corrected, recording);
    assert_eq!(db_reopened.recording_match("qa_local_02", None, Some(tracks[1].id)).unwrap().0, corrected);
    {
        let reopened = Database::open(&db_path).unwrap();
        assert_eq!(reopened.recording_match(identity, None, Some(tracks[0].id)).unwrap(),
            (corrected, Some(tracks[1].id), true));
        assert_eq!(reopened.recording_match(identity, Some(0), None).unwrap().1, None);
    }
    tracks.push(tracks[0].clone());
    let pb = PlaybackController::new();
    let p0 = Instant::now();
    pb.play_queue(tracks.clone(), 2, &db_reopened).unwrap();

    let mut snap = pb.snapshot();
    for _ in 0..40 {
        if snap.status == PlaybackStatus::Playing {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
        snap = pb.snapshot();
    }
    assert_eq!(
        snap.status,
        PlaybackStatus::Playing,
        "last_error={:?}",
        snap.last_error
    );
    let playback_latency = p0.elapsed();
    println!("Local WAV playback startup latency: {:?}", playback_latency);
    assert!(playback_latency < Duration::from_secs(2));

    let mut invalid = tracks[0].clone();
    invalid.file_path = dir.path().join("unindexed.wav").to_string_lossy().into_owned();
    assert!(pb.play_queue(vec![invalid], 0, &db_reopened).is_err());
    let preserved = pb.snapshot();
    assert_eq!(preserved.queue.len(), tracks.len());
    assert_eq!(preserved.current_track.unwrap().id, tracks[0].id);

    pb.seek(200).unwrap();
    std::thread::sleep(Duration::from_millis(60));
    pb.pause().unwrap();
    std::thread::sleep(Duration::from_millis(40));
    assert_eq!(pb.snapshot().status, PlaybackStatus::Paused);
    pb.toggle_shuffle();
    pb.checkpoint(&db_reopened).unwrap();
    let recovered = PlaybackController::new();
    let fresh_db = Database::open(&db_path).unwrap();
    recovered.restore_queue(&fresh_db).unwrap();
    let saved = recovered.snapshot();
    assert_eq!(saved.queue_index, Some(2));
    assert_eq!(saved.queue.len(), 3);
    assert_eq!(saved.queue[0].id, saved.queue[2].id);
    assert!(saved.shuffle);
    assert_eq!(saved.position_ms, pb.snapshot().position_ms);
    assert_eq!(saved.status, PlaybackStatus::Paused);
    recovered.resume(&fresh_db).unwrap();
    recovered.stop().unwrap();
    pb.toggle_shuffle();

    pb.resume(&db_reopened).unwrap();
    std::thread::sleep(Duration::from_millis(40));
    assert_eq!(pb.snapshot().status, PlaybackStatus::Playing);

    pb.engine.set_volume(0.5);
    assert!((pb.snapshot().volume - 0.5).abs() < 0.01);

    assert!(pb.toggle_shuffle());
    assert_eq!(pb.cycle_repeat(), RepeatMode::All);
    assert!(pb.next(&db_reopened).unwrap().is_some());
    assert!(pb.previous(&db_reopened).unwrap().is_some());

    pb.stop().unwrap();
    std::thread::sleep(Duration::from_millis(40));
    assert_eq!(pb.snapshot().status, PlaybackStatus::Stopped);

    let _devices = AudioEngine::list_output_devices().unwrap();
}

#[tokio::test]
async fn m6_empty_remote_identity_is_rejected_without_network() {
    let audius = AudiusSource::new("PulseWavePlayer").unwrap();
    assert!(audius.resolve_stream(" ").await.is_err());
}

#[tokio::test]
#[ignore = "live network: requires direct HTTPS access to api.audius.co"]
async fn m6_live_audius_search_and_native_playback() {
    let audius = AudiusSource::new("PulseWavePlayer").unwrap();
    let results = audius
        .search("synthwave", 3)
        .await
        .expect("Live Audius HTTPS search failed");
    assert!(!results.is_empty(), "Expected public Audius search results");
    let track = &results[0];
    assert!(track.is_streamable);
    let stream_input = audius
        .resolve_stream(&track.external_id)
        .await
        .expect("Live Audius stream resolution failed");

    let engine = AudioEngine::new();
    let p0 = Instant::now();
    engine
        .send(AudioCommand::LoadAndPlay {
            input: stream_input,
            duration_hint_ms: track.duration_ms,
        })
        .unwrap();

    let mut started = false;
    for _ in 0..80 {
        std::thread::sleep(Duration::from_millis(100));
        if engine.metrics.get_status() == PlaybackStatus::Playing {
            started = true;
            break;
        }
    }
    assert!(
        started,
        "Live Audius stream did not reach Playing state (last_error={:?})",
        engine.metrics.last_error.lock().unwrap()
    );
    println!("Live Audius playback startup latency: {:?}", p0.elapsed());

    engine.send(AudioCommand::Stop).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(engine.metrics.get_status(), PlaybackStatus::Stopped);
}

#[test]
fn m3_5_progressive_http_stream_over_local_http_server() {
    use std::io::{Read, Write as _};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, AtomicU64};
    use std::sync::Arc;

    let temp = tempdir().unwrap();
    let wav_path = temp.path().join("generated_signal.wav");
    write_wav_fixture(&wav_path, 1500, 440.0);
    let wav_bytes = std::fs::read(&wav_path).unwrap();
    let total_len = wav_bytes.len();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();

    let server = std::thread::spawn(move || {
        if let Ok((mut sock, _)) = listener.accept() {
            let mut req_buf = [0u8; 1024];
            let _ = sock.read(&mut req_buf);
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {total_len}\r\nAccept-Ranges: bytes\r\nContent-Type: audio/wav\r\nConnection: close\r\n\r\n"
            );
            let _ = sock.write_all(hdr.as_bytes());
            let _ = sock.write_all(&wav_bytes);
        }
    });

    std::env::set_var("NO_PROXY", "127.0.0.1,localhost");
    let url = format!("http://{addr}/stream.wav");
    let buffering = Arc::new(AtomicBool::new(false));
    let buffered = Arc::new(AtomicU64::new(0));
    let t0 = Instant::now();
    let mut stream =
        pulsewave_lib::audio::stream::ProgressiveHttpStream::open(url, buffering, buffered)
            .unwrap();
    println!(
        "Progressive HTTP prebuffer latency (64 KiB): {:?}",
        t0.elapsed()
    );

    let mut head = [0u8; 4096];
    let n = stream.read(&mut head).unwrap();
    assert!(n > 0);
    server.join().unwrap();
}
