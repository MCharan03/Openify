pub mod audio;
pub mod commands;
pub mod db;
pub mod error;
pub mod indexer;
pub mod metadata;
pub mod models;
pub mod playback;
pub mod sources;

use commands::AppState;
use db::Database;
use playback::PlaybackController;
use sources::AudiusSource;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve app_data_dir");
            let db_path = app_data.join("pulsewave.db");
            let artwork_dir = app_data.join("artwork");

            let db = Arc::new(Database::open(&db_path).expect("Failed to open SQLite database"));
            let playback = Arc::new(PlaybackController::new());
            let audius = Arc::new(
                AudiusSource::new("PulseWavePlayer").expect("Failed to init AudiusSource"),
            );

            // Background playback tick & auto-advance watcher
            let handle = app.handle().clone();
            let pb_clone = Arc::clone(&playback);
            let db_clone = Arc::clone(&db);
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
                    let _ = handle.emit("player://tick", snap);
                })
                .ok();

            // Native system tray
            let show_item = MenuItem::with_id(app, "show", "Show PulseWave", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "quit" => {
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
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::scan_music_folder,
            commands::list_watched_folders,
            commands::list_tracks,
            commands::search_local_tracks,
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
            commands::search_audius_tracks,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PulseWave");
}
