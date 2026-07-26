mod app;
mod commands;
mod logging;
mod notifications;
mod prayer_times;
mod settings;
mod startup;
mod storage;
mod tray;
mod types;
mod volume;

use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = Arc::new(app::SharedState::new());

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::save_settings,
            commands::refresh_prayer_times,
            commands::open_data_folder,
            commands::hide_to_tray,
            commands::test_notification,
        ])
        .setup(|app| {
            if let Err(err) = app::bootstrap(app.handle()) {
                logging::error(&format!("Başlatma hatası: {err}"));
            }
            if let Some(window) = app.get_webview_window("main") {
                let window_for_close = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window_for_close.hide();
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Sakarya Ezan Hatırlatıcı başlatılamadı");
}
