use crate::db::Database;
use crate::models::{PlaybackStatus, Track};
use crate::playback::PlaybackController;
use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct SmtcBridge {
    controls: Mutex<Option<MediaControls>>,
}

impl SmtcBridge {
    pub fn new(
        hwnd_ptr: Option<*mut std::ffi::c_void>,
        playback: Arc<PlaybackController>,
        db: Arc<Database>,
    ) -> Self {
        let config = PlatformConfig {
            dbus_name: "pulsewave",
            display_name: "PulseWave",
            hwnd: hwnd_ptr,
        };

        let mut controls = match MediaControls::new(config) {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("SMTC init skipped: {e:?}");
                None
            }
        };

        if let Some(ref mut ctrl) = controls {
            let pb = Arc::clone(&playback);
            let db_ref = Arc::clone(&db);
            let _ = ctrl.attach(move |event: MediaControlEvent| match event {
                MediaControlEvent::Play => {
                    let _ = pb.resume(&db_ref);
                }
                MediaControlEvent::Pause => {
                    let _ = pb.pause();
                }
                MediaControlEvent::Toggle => {
                    if pb.snapshot().status == PlaybackStatus::Playing {
                        let _ = pb.pause();
                    } else {
                        let _ = pb.resume(&db_ref);
                    }
                }
                MediaControlEvent::Next => {
                    let _ = pb.next(&db_ref);
                }
                MediaControlEvent::Previous => {
                    let _ = pb.previous(&db_ref);
                }
                MediaControlEvent::Stop => {
                    let _ = pb.stop();
                }
                _ => {}
            });
        }

        Self {
            controls: Mutex::new(controls),
        }
    }

    pub fn update_now_playing(
        &self,
        track: Option<&Track>,
        status: PlaybackStatus,
        position_ms: u64,
    ) {
        if let Ok(mut guard) = self.controls.try_lock() {
            if let Some(ref mut ctrl) = *guard {
                if let Some(t) = track {
                    let _ = ctrl.set_metadata(MediaMetadata {
                        title: Some(&t.title),
                        artist: Some(&t.artist),
                        album: Some(&t.album),
                        duration: Some(Duration::from_millis(t.duration_ms)),
                        cover_url: None,
                    });
                }
                let pb_state = match status {
                    PlaybackStatus::Playing => MediaPlayback::Playing {
                        progress: Some(MediaPosition(Duration::from_millis(position_ms))),
                    },
                    PlaybackStatus::Paused => MediaPlayback::Paused {
                        progress: Some(MediaPosition(Duration::from_millis(position_ms))),
                    },
                    PlaybackStatus::Stopped => MediaPlayback::Stopped,
                };
                let _ = ctrl.set_playback(pb_state);
            }
        }
    }
}

/// Configures optional Windows HKCU Run autostart entry without requiring elevation.
#[cfg(target_os = "windows")]
pub fn set_windows_autostart(enabled: bool) -> Result<(), String> {
    use std::process::Command;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_str = exe.to_string_lossy().to_string();
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if enabled {
        Command::new("reg")
            .args([
                "add",
                key,
                "/v",
                "PulseWave",
                "/t",
                "REG_SZ",
                "/d",
                &format!("\"{exe_str}\""),
                "/f",
            ])
            .output()
            .map_err(|e| e.to_string())?;
    } else {
        let _ = Command::new("reg")
            .args(["delete", key, "/v", "PulseWave", "/f"])
            .output();
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn set_windows_autostart(_enabled: bool) -> Result<(), String> {
    Ok(())
}
