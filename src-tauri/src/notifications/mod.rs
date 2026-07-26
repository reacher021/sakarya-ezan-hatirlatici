use crate::logging;
use crate::prayer_times::NotificationDue;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

pub fn ensure_permission(app: &AppHandle) {
    match app.notification().permission_state() {
        Ok(state) => logging::info(&format!("Bildirim izni durumu: {state:?}")),
        Err(err) => logging::warn(&format!("Bildirim izni okunamadı: {err}")),
    }
    if let Err(err) = app.notification().request_permission() {
        logging::warn(&format!("Bildirim izni istenemedi: {err}"));
    }
}

pub fn show_prayer_reminder(app: &AppHandle, due: &NotificationDue) -> Result<(), String> {
    let title = "Ezan Hatırlatıcısı";
    let body = format!(
        "{} vaktine {} dakika kaldı. Dinlediğin müziğin sesini kısmayı unutma.",
        due.prayer.tr_label(),
        due.lead_minutes
    );
    app.notification()
        .builder()
        .title(title)
        .body(&body)
        .show()
        .map_err(|e| format!("Bildirim gösterilemedi: {e}"))?;
    logging::info(&format!("Bildirim gönderildi: {}", due.key));
    Ok(())
}

pub fn show_warning(app: &AppHandle, body: &str) {
    let _ = app
        .notification()
        .builder()
        .title("Ezan Hatırlatıcısı")
        .body(body)
        .show();
    logging::warn(body);
}

pub fn show_info(app: &AppHandle, body: &str) {
    let _ = app
        .notification()
        .builder()
        .title("Ezan Hatırlatıcısı")
        .body(body)
        .show();
    logging::info(body);
}
