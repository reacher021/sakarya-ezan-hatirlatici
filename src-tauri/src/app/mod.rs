use crate::logging;
use crate::notifications;
use crate::prayer_times::{self, DiyanetProvider, NotificationDue, PrayerTimeProvider};
use crate::settings as settings_store;
use crate::startup;
use crate::storage;
use crate::tray;
use crate::types::{AppSnapshot, CommandResult, PrayerName, Settings, WeeklyPrayerTimes};
use crate::volume::VolumeController;
use parking_lot::Mutex;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub struct SharedState {
    pub settings: Mutex<Settings>,
    pub cache: Mutex<Option<WeeklyPrayerTimes>>,
    pub volume: Mutex<VolumeController>,
    pub last_refresh_warning_at: Mutex<Option<i64>>,
}

impl SharedState {
    pub fn new() -> Self {
        let settings = settings_store::load();
        let cache = prayer_times::load_cache();
        Self {
            settings: Mutex::new(settings),
            cache: Mutex::new(cache),
            volume: Mutex::new(VolumeController::default()),
            last_refresh_warning_at: Mutex::new(None),
        }
    }
}

pub type AppState = Arc<SharedState>;

pub fn bootstrap(app: &AppHandle) -> Result<(), String> {
    storage::ensure_data_dir()?;
    notifications::ensure_permission(app);
    tray::setup(app).map_err(|e| format!("Tepsi kurulamadı: {e}"))?;

    let state = app.state::<AppState>();
    {
        let settings = state.settings.lock();
        let _ = startup::apply(app, settings.start_with_windows);
    }

    refresh_if_needed(app, false)?;
    spawn_background_loop(app.clone());
    logging::info("Uygulama başlatıldı.");
    Ok(())
}

pub fn spawn_background_loop(app: AppHandle) {
    thread::spawn(move || loop {
        if let Err(err) = tick(&app) {
            logging::error(&format!("Arka plan döngüsü hatası: {err}"));
        }
        thread::sleep(Duration::from_secs(20));
    });
}

fn tick(app: &AppHandle) -> Result<(), String> {
    let _ = refresh_if_needed(app, false);
    deliver_due_notifications(app)?;
    restore_volume_if_due(app);
    Ok(())
}

pub fn refresh_if_needed(app: &AppHandle, force: bool) -> Result<CommandResult, String> {
    let state = app.state::<AppState>();
    let needs = {
        let cache = state.cache.lock();
        force || prayer_times::needs_refresh(cache.as_ref())
    };
    if !needs {
        return Ok(CommandResult {
            ok: true,
            message: "Ezan saatleri güncel.".to_string(),
        });
    }

    logging::info(if force {
        "Manuel ezan saati güncellemesi başladı."
    } else {
        "Otomatik ezan saati güncellemesi başladı."
    });

    match DiyanetProvider.get_weekly_prayer_times(
        crate::types::CITY,
        crate::types::DISTRICT,
    ) {
        Ok(data) => {
            prayer_times::save_cache(&data)?;
            *state.cache.lock() = Some(data);
            prune_notification_history(app);
            emit_snapshot(app);
            let message = "Ezan saatleri başarıyla güncellendi.".to_string();
            if force {
                notifications::show_info(app, &message);
            }
            Ok(CommandResult {
                ok: true,
                message,
            })
        }
        Err(err) => {
            logging::error(&format!("Güncelleme başarısız: {err}"));
            let has_cache = state.cache.lock().is_some();
            let message = if has_cache {
                "Ezan saatleri güncellenemedi. Son kaydedilen veriler kullanılmaya devam ediyor."
                    .to_string()
            } else {
                "Ezan saatleri alınamadı. İnternet bağlantını kontrol edip tekrar dene.".to_string()
            };
            maybe_warn_refresh_failure(app, &message);
            emit_snapshot(app);
            Ok(CommandResult {
                ok: false,
                message,
            })
        }
    }
}

fn maybe_warn_refresh_failure(app: &AppHandle, message: &str) {
    let state = app.state::<AppState>();
    let now = chrono::Utc::now().timestamp();
    let mut last = state.last_refresh_warning_at.lock();
    let should = match *last {
        Some(prev) => now - prev > 6 * 60 * 60,
        None => true,
    };
    if should {
        notifications::show_warning(app, message);
        *last = Some(now);
    }
}

pub fn deliver_due_notifications(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let (dues, restore_minutes, volume_enabled, target_percent) = {
        let settings = state.settings.lock();
        let cache = state.cache.lock();
        let Some(cache) = cache.as_ref() else {
            return Ok(());
        };
        let dues = prayer_times::due_notifications(cache, &settings);
        (
            dues,
            settings.volume_restore_minutes,
            settings.volume_auto_enabled,
            settings.volume_target_percent,
        )
    };

    for due in dues {
        match notifications::show_prayer_reminder(app, &due) {
            Ok(()) => {
                {
                    let mut settings = state.settings.lock();
                    settings.sent_notification_keys.insert(due.key.clone());
                    let _ = settings_store::save(&settings);
                }
                if volume_enabled {
                    let restore_at = due.prayer_unix + (restore_minutes as i64) * 60;
                    if let Err(err) = state
                        .volume
                        .lock()
                        .lower_for_prayer(target_percent, restore_at)
                    {
                        notifications::show_warning(
                            app,
                            &format!("Bildirim gönderildi ancak ses kısılamadı: {err}"),
                        );
                    }
                }
                emit_snapshot(app);
            }
            Err(err) => {
                logging::error(&err);
                notifications::show_warning(
                    app,
                    "Bildirim gösterilemedi. Windows bildirim izinlerini kontrol et.",
                );
            }
        }
    }
    Ok(())
}

/// Development helper: fire a sample prayer reminder (and volume lower if enabled)
/// without waiting for a real prayer time.
pub fn fire_test_notification(app: &AppHandle) -> Result<CommandResult, String> {
    let state = app.state::<AppState>();
    let (lead_minutes, volume_enabled, target_percent, restore_minutes) = {
        let settings = state.settings.lock();
        (
            settings.lead_minutes,
            settings.volume_auto_enabled,
            settings.volume_target_percent,
            settings.volume_restore_minutes,
        )
    };

    let now = chrono::Utc::now().timestamp();
    let due = NotificationDue {
        key: format!("test-{}", now),
        prayer: PrayerName::Aksam,
        prayer_time_label: "test".to_string(),
        lead_minutes,
        prayer_unix: now,
    };

    notifications::show_prayer_reminder(app, &due)?;

    if volume_enabled {
        let restore_at = now + (restore_minutes as i64) * 60;
        if let Err(err) = state
            .volume
            .lock()
            .lower_for_prayer(target_percent, restore_at)
        {
            notifications::show_warning(
                app,
                &format!("Test bildirimi gönderildi ancak ses kısılamadı: {err}"),
            );
            return Ok(CommandResult {
                ok: true,
                message: format!(
                    "Test bildirimi gönderildi; ses kısma başarısız: {err}"
                ),
            });
        }
    }

    logging::info("Test bildirimi gönderildi.");
    Ok(CommandResult {
        ok: true,
        message: if volume_enabled {
            format!(
                "Test bildirimi gönderildi. Ses kısma açıksa {restore_minutes} dk sonra geri yüklenir."
            )
        } else {
            "Test bildirimi gönderildi.".to_string()
        },
    })
}

fn restore_volume_if_due(app: &AppHandle) {
    let state = app.state::<AppState>();
    let now = chrono::Utc::now().timestamp();
    state.volume.lock().tick_restore(now);
}

fn prune_notification_history(app: &AppHandle) {
    let state = app.state::<AppState>();
    let today = prayer_times::scheduler::today_key();
    let mut settings = state.settings.lock();
    settings
        .sent_notification_keys
        .retain(|key| key.starts_with(&today) || key.contains(&today));
    // Keep last 14 days roughly by date prefix YYYY-MM-DD
    settings.sent_notification_keys.retain(|key| {
        key.get(0..10)
            .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .map(|d| {
                let now = prayer_times::scheduler::istanbul_now().date_naive();
                (now - d).num_days() <= 14
            })
            .unwrap_or(false)
    });
    let _ = settings_store::save(&settings);
}

pub fn snapshot(app: &AppHandle) -> AppSnapshot {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().clone();
    let cache = state.cache.lock();
    let today = prayer_times::build_today_view(cache.as_ref(), &settings);
    let data_dir = storage::data_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    AppSnapshot {
        settings,
        today,
        data_dir,
        has_cache: cache.is_some(),
    }
}

pub fn emit_snapshot(app: &AppHandle) {
    let snap = snapshot(app);
    let _ = app.emit("app://snapshot", snap);
}

pub fn update_settings(app: &AppHandle, next: Settings) -> Result<CommandResult, String> {
    let state = app.state::<AppState>();
    let mut sanitized = next;
    if ![5, 10, 15].contains(&sanitized.lead_minutes) {
        sanitized.lead_minutes = 5;
    }
    sanitized.city = crate::types::CITY.to_string();
    sanitized.district = crate::types::DISTRICT.to_string();
    sanitized.volume_target_percent = sanitized.volume_target_percent.min(100);
    if sanitized.volume_restore_minutes == 0 {
        sanitized.volume_restore_minutes = 10;
    }

    startup::apply(app, sanitized.start_with_windows)?;
    settings_store::save(&sanitized)?;
    *state.settings.lock() = sanitized;
    emit_snapshot(app);
    Ok(CommandResult {
        ok: true,
        message: "Ayarlar kaydedildi.".to_string(),
    })
}

pub fn set_notifications_enabled(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock();
    settings.notifications_enabled = enabled;
    settings_store::save(&settings)?;
    drop(settings);
    emit_snapshot(app);
    let msg = if enabled {
        "Bildirimler açıldı."
    } else {
        "Bildirimler kapatıldı."
    };
    notifications::show_info(app, msg);
    Ok(())
}

pub fn toggle_startup(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock();
    settings.start_with_windows = !settings.start_with_windows;
    let enabled = settings.start_with_windows;
    settings_store::save(&settings)?;
    drop(settings);
    startup::apply(app, enabled)?;
    emit_snapshot(app);
    let msg = if enabled {
        "Windows ile başlat açıldı."
    } else {
        "Windows ile başlat kapatıldı."
    };
    notifications::show_info(app, msg);
    Ok(())
}

pub fn show_window(app: &AppHandle, view: &str) {
    tray::show_main_window(app);
    let _ = app.emit("app://navigate", view.to_string());
}

pub fn handle_tray_menu(app: &AppHandle, id: &str) {
    match id {
        tray::TrayIds::TODAY => show_window(app, "today"),
        tray::TrayIds::SETTINGS => show_window(app, "settings"),
        tray::TrayIds::REFRESH => {
            let result = refresh_if_needed(app, true).unwrap_or_else(|e| CommandResult {
                ok: false,
                message: e,
            });
            if !result.ok {
                notifications::show_warning(app, &result.message);
            }
        }
        tray::TrayIds::NOTIFY_ON => {
            let _ = set_notifications_enabled(app, true);
        }
        tray::TrayIds::NOTIFY_OFF => {
            let _ = set_notifications_enabled(app, false);
        }
        tray::TrayIds::STARTUP => {
            let _ = toggle_startup(app);
        }
        tray::TrayIds::ABOUT => {
            notifications::show_info(
                app,
                "Sakarya Ezan Hatırlatıcı — Diyanet resmi vakitleri için yerel hatırlatıcı.",
            );
        }
        tray::TrayIds::QUIT => {
            logging::info("Uygulama kapatılıyor.");
            app.exit(0);
        }
        _ => {}
    }
}
