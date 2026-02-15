mod commands;
mod db;
mod error;
mod live;
mod rate_limiter;
mod riot;
mod services;
mod state;
mod types;

use crate::state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            let app_handle = app.handle().clone();
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| format!("failed to resolve app data dir: {error}"))?;

            std::fs::create_dir_all(&app_data_dir)
                .map_err(|error| format!("failed to create app data dir: {error}"))?;

            let db_path = app_data_dir.join("lol-account-manager.sqlite");
            db::initialize(&db_path)
                .map_err(|error| format!("failed to initialize database: {error}"))?;

            let state = AppState::new(db_path);
            let settings = {
                let conn = state
                    .connection()
                    .map_err(|error| format!("failed to connect to database: {error}"))?;
                db::settings_get(&conn)
                    .map_err(|error| format!("failed to read settings from database: {error}"))?
            };

            live::ensure_companion_window(&app_handle)
                .map_err(|error| format!("failed to create companion window: {error}"))?;

            if settings.auto_open_companion {
                if let Some(companion) = app_handle.get_webview_window("companion") {
                    let _ = companion.show();
                }
            }

            app.manage(state.clone());
            live::start_scheduler(app_handle, state);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings_get,
            commands::settings_upsert,
            commands::settings_validate_riot_key,
            commands::accounts_list,
            commands::accounts_get,
            commands::accounts_create,
            commands::accounts_update,
            commands::accounts_delete,
            commands::accounts_sync,
            commands::history_list,
            commands::live_snapshot,
            commands::companion_show,
            commands::companion_hide,
            commands::devtools_open,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
