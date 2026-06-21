mod commands;
mod innertube;
mod models;
mod storage;
mod ytdlp;

use storage::Database;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            tauri::async_runtime::spawn(async {
                innertube::init_visitor().await;
                log::info!("InnerTube visitor initialized");
            });
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;

            let app_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data dir")
                .join("listen-any");
            let db = Database::new(app_dir).expect("Failed to initialize database");
            app.manage(db);

            let resource_path = app.path().resource_dir()
                .expect("Failed to get resource dir");
            let ytdlp_path = resource_path.join("yt-dlp.exe");
            if ytdlp_path.exists() {
                ytdlp::set_path(ytdlp_path);
                log::info!("Using bundled yt-dlp (fallback only)");
            } else {
                log::info!("No bundled yt-dlp found");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::search_songs,
            commands::search_summary,
            commands::search_filtered,
            commands::search_continuation,
            commands::find_artist_id,
            commands::artist_page,
            commands::album_page,
            commands::playlist_page,
            commands::search_all,
            commands::browse_home,
            commands::browse_by_id,
            commands::get_audio_stream,
            commands::download_song,
            commands::get_playlists,
            commands::create_playlist,
            commands::delete_playlist,
            commands::add_to_playlist,
            commands::remove_from_playlist,
            commands::get_favorites,
            commands::add_favorite,
            commands::remove_favorite,
            commands::search_history_get,
            commands::search_history_push,
            commands::search_history_clear,
            commands::save_queue,
            commands::load_queue,
            commands::get_setting,
            commands::set_setting,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
