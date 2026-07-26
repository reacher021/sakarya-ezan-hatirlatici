use crate::logging;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub struct TrayIds;

impl TrayIds {
    pub const TODAY: &'static str = "today";
    pub const REFRESH: &'static str = "refresh";
    pub const SETTINGS: &'static str = "settings";
    pub const NOTIFY_ON: &'static str = "notify_on";
    pub const NOTIFY_OFF: &'static str = "notify_off";
    pub const STARTUP: &'static str = "startup";
    pub const ABOUT: &'static str = "about";
    pub const QUIT: &'static str = "quit";
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let today = MenuItem::with_id(app, TrayIds::TODAY, "Bugünün Ezan Saatleri", true, None::<&str>)?;
    let refresh =
        MenuItem::with_id(app, TrayIds::REFRESH, "Ezan Saatlerini Güncelle", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, TrayIds::SETTINGS, "Ayarlar", true, None::<&str>)?;
    let notify_on =
        MenuItem::with_id(app, TrayIds::NOTIFY_ON, "Bildirimleri Aç", true, None::<&str>)?;
    let notify_off =
        MenuItem::with_id(app, TrayIds::NOTIFY_OFF, "Bildirimleri Kapat", true, None::<&str>)?;
    let startup =
        MenuItem::with_id(app, TrayIds::STARTUP, "Windows ile Başlat", true, None::<&str>)?;
    let about = MenuItem::with_id(app, TrayIds::ABOUT, "Hakkında", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, TrayIds::QUIT, "Çıkış", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &today, &refresh, &settings, &notify_on, &notify_off, &startup, &about, &quit,
        ],
    )?;

    let icon = app
        .default_window_icon()
        .cloned()
        .expect("varsayılan uygulama ikonu gerekli");

    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .tooltip("Sakarya Ezan Hatırlatıcı")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            crate::app::handle_tray_menu(app, event.id.as_ref());
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                crate::app::show_window(app, "today");
            }
        })
        .build(app)?;

    logging::info("Sistem tepsisi hazır.");
    Ok(())
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}
