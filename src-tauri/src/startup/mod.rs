use crate::logging;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

pub fn apply(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let autostart = app.autolaunch();
    let currently = autostart
        .is_enabled()
        .map_err(|e| format!("Başlangıç durumu okunamadı: {e}"))?;

    if enabled && !currently {
        autostart
            .enable()
            .map_err(|e| format!("Windows ile başlat açılamadı: {e}"))?;
        logging::info("Windows ile başlat etkinleştirildi.");
    } else if !enabled && currently {
        autostart
            .disable()
            .map_err(|e| format!("Windows ile başlat kapatılamadı: {e}"))?;
        logging::info("Windows ile başlat kapatıldı.");
    }
    Ok(())
}

pub fn is_enabled(app: &AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}
