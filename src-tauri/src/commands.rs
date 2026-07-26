use crate::app::{self, AppState};
use crate::storage;
use crate::types::{AppSnapshot, CommandResult, Settings};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn get_snapshot(app: AppHandle) -> AppSnapshot {
    app::snapshot(&app)
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<CommandResult, String> {
    // Preserve notification history keys from current state.
    let state = app.state::<AppState>();
    let mut merged = settings;
    {
        let current = state.settings.lock();
        merged.sent_notification_keys = current.sent_notification_keys.clone();
    }
    app::update_settings(&app, merged)
}

#[tauri::command]
pub fn refresh_prayer_times(app: AppHandle) -> Result<CommandResult, String> {
    app::refresh_if_needed(&app, true)
}

#[tauri::command]
pub fn open_data_folder() -> Result<CommandResult, String> {
    storage::open_data_dir()?;
    Ok(CommandResult {
        ok: true,
        message: "Veri klasörü açıldı.".to_string(),
    })
}

#[tauri::command]
pub fn hide_to_tray(app: AppHandle) {
    crate::tray::hide_main_window(&app);
}

#[tauri::command]
pub fn test_notification(app: AppHandle) -> Result<CommandResult, String> {
    app::fire_test_notification(&app)
}
