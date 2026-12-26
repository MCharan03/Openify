pub mod audio;
mod catalogue;
pub mod commands;
mod youtube;
pub mod db;
pub mod error;
pub mod indexer;
pub mod lyrics_meta;
pub mod metadata;
pub mod models;
pub mod os_integration;
pub mod playback;
pub mod recording_matcher;
pub mod recommendations;
pub mod search;
pub mod sources;

use audio::dsp::EqConfig;
use commands::AppState;
use db::Database;
use indexer::spawn_folder_watcher;
use models::AppPreferences;
use os_integration::SmtcBridge;
use playback::{PlaybackController, SourceResolver};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use sources::{
    AudiusSource, InternetArchiveSource, JamendoSource, RadioBrowserSource, SoundCloudSource,
    WikimediaCommonsSource,
};
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve app_data_dir");
            #[cfg(debug_assertions)]
            let app_data = if std::env::var_os("PULSEWAVE_QA_LIBRARY").is_some() {
                std::env::temp_dir().join(format!("pulsewave-fixtures-{}", std::process::id()))
            } else {
                app_data
            };
            let db_path = app_data.join("pulsewave.db");
            let artwork_dir = app_data.join("artwork");

            let db = Arc::new(Database::open(&db_path).expect("Failed to open SQLite database"));
            let audius = Arc::new(
                AudiusSource::new("PulseWavePlayer").expect("Failed to init AudiusSource"),
            );
            let internet_archive = Arc::new(
                InternetArchiveSource::new().expect("Failed to init InternetArchiveSource"),
            );
            let radio_browser =
                Arc::new(RadioBrowserSource::new().expect("Failed to init RadioBrowserSource"));
            let jamendo = Arc::new(JamendoSource::new().expect("Failed to init JamendoSource"));
            let soundcloud =
                Arc::new(SoundCloudSource::new().expect("Failed to init SoundCloudSource"));
            let wikimedia = Arc::new(
                WikimediaCommonsSource::new().expect("Failed to init WikimediaCommonsSource"),
            );
            let resolver = Arc::new(SourceResolver {
                audius: Arc::clone(&audius),
                internet_archive: Arc::clone(&internet_archive),
                radio_browser: Arc::clone(&radio_browser),
                jamendo: Arc::clone(&jamendo),
                soundcloud: Arc::clone(&soundcloud),
                wikimedia: Arc::clone(&wikimedia),
            });
            let playback = Arc::new(PlaybackController::with_sources(resolver));
            playback.restore_queue(&db)?;

            if let Ok(folders) = db.list_watched_folders() {
                spawn_folder_watcher(Arc::clone(&db), artwork_dir.clone(), folders);
            }

            // Restore saved volume and DSP config
            if let Ok(Some(vol_s)) = db.get_setting("volume") {
                if let Ok(v) = vol_s.parse::<f32>() {
                    playback.engine.set_volume(v);
                }
            }
            if let Ok(Some(dsp_s)) = db.get_setting("dsp_config") {
                if let Ok(cfg) = serde_json::from_str::<EqConfig>(&dsp_s) {
                    let _ = playback.engine.update_dsp(cfg);
                }
            }

            // Initialize Windows SMTC via main window HWND
            let hwnd_ptr = app.get_webview_window("main").and_then(|win| {
                win.window_handle().ok().and_then(|h| match h.as_raw() {
                    RawWindowHandle::Win32(w) => Some(w.hwnd.get() as *mut std::ffi::c_void),
                    _ => None,
                })
            });
            let smtc = Arc::new(SmtcBridge::new(
                hwnd_ptr,
                Arc::clone(&playback),
                Arc::clone(&db),
            ));

            // Background playback tick, auto-advance & SMTC sync
            let handle = app.handle().clone();
            let pb_clone = Arc::clone(&playback);
            let db_clone = Arc::clone(&db);
            let smtc_clone = Arc::clone(&smtc);
            let mut saved_at = std::time::Instant::now();
            std::thread::Builder::new()
                .name("pulsewave-tick".into())
                .spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    if pb_clone
                        .engine
                        .metrics
                        .track_finished
                        .swap(false, std::sync::atomic::Ordering::Relaxed)
                    {
                        let _ = pb_clone.next(&db_clone);
                    }
                    let snap = pb_clone.snapshot();
                    if saved_at.elapsed().as_secs() >= 5 {
                        let _ = pb_clone.checkpoint(&db_clone);
                        saved_at = std::time::Instant::now();
                    }
                    smtc_clone.update_now_playing(
                        snap.current_track.as_ref(),
                        snap.status,
                        snap.position_ms,
                    );
                    let _ = handle.emit("player://tick", snap);
                })
                .ok();

            // Native system tray with WebView destroy/recreate support
            let show_item = MenuItem::with_id(app, "show", "Show PulseWave", true, None::<&str>)?;
            let next_item = MenuItem::with_id(app, "next", "Next Track", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &next_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        } else {
                            let _ = WebviewWindowBuilder::new(
                                app,
                                "main",
                                WebviewUrl::App("index.html".into()),
                            )
                            .title("PulseWave")
                            .inner_size(1280.0, 820.0)
                            .min_inner_size(900.0, 600.0)
                            .build();
                        }
                    }
                    "next" => {
                        if let Some(state) = app.try_state::<AppState>() {
                            let _ = state.playback.next(&state.db);
                        }
                    }
                    "quit" => {
                        if let Some(state) = app.try_state::<AppState>() {
                            let _ = state.playback.checkpoint(&state.db);
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            app.manage(AppState {
                db,
                playback,
                artwork_dir,
                audius,
                internet_archive,
                radio_browser,
                jamendo,
                soundcloud,
                wikimedia,
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let prefs = window
                    .app_handle()
                    .try_state::<AppState>()
                    .and_then(|s| s.db.get_setting("preferences").ok().flatten())
                    .and_then(|j| serde_json::from_str::<AppPreferences>(&j).ok())
                    .unwrap_or_default();

                if prefs.close_to_tray {
                    if prefs.destroy_webview_on_tray {
                        // Destroy WebView window to minimize background RAM; Rust audio core stays alive
                        let _ = window.destroy();
                    } else {
                        let _ = window.hide();
                        api.prevent_close();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::scan_music_folder,
            commands::list_watched_folders,
            commands::list_tracks,
            commands::search_local_tracks,
            commands::search_unified,
            catalogue::search_recordings,
            catalogue::choose_recording,
            commands::search_youtube,
            commands::resolve_recording,
            youtube::youtube_key_status,
            youtube::save_youtube_key,
            youtube::validate_youtube_key,
            youtube::remove_youtube_key,
            commands::list_search_history,
            commands::list_albums,
            commands::list_artists,
            commands::list_liked_tracks,
            commands::toggle_like_track,
            commands::list_recently_played,
            commands::create_playlist,
            commands::list_playlists,
            commands::list_playlist_tracks,
            commands::add_track_to_playlist,
            commands::remove_track_from_playlist,
            commands::delete_playlist,
            commands::play_queue,
            commands::pause_playback,
            commands::resume_playback,
            commands::stop_playback,
            commands::seek_playback,
            commands::next_track,
            commands::previous_track,
            commands::set_volume,
            commands::set_muted,
            commands::toggle_shuffle,
            commands::cycle_repeat,
            commands::get_playback_state,
            commands::list_audio_devices,
            commands::set_audio_device,
            commands::set_dsp_config,
            commands::get_eq_preset_bands,
            commands::search_audius_tracks,
            commands::get_audius_trending,
            commands::get_audius_artist_tracks,
            commands::search_audius_playlists,
            commands::resolve_remote_stream_url,
            commands::persist_remote_track,
            commands::get_recommendations,
            commands::get_lyrics,
            commands::lookup_cover_art,
            commands::get_preferences,
            commands::set_preferences,
            commands::get_artwork_data_url,
            commands::get_regional_radio,
            commands::get_listening_stats,
            commands::list_recently_added,
            commands::prune_missing_files,
            commands::export_playlist_m3u8,
            commands::get_provider_capabilities,
            commands::get_hybrid_recommendations,
            commands::submit_listenbrainz_scrobble,
            commands::app_window_minimize,
            commands::app_window_toggle_maximize,
            commands::app_window_close,
            commands::app_window_set_always_on_top,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PulseWave");
}
