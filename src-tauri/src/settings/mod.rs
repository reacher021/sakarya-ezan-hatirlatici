use crate::logging;
use crate::storage;
use crate::types::Settings;

pub fn load() -> Settings {
    match storage::settings_path() {
        Ok(path) if path.exists() => match storage::read_json_file::<Settings>(&path) {
            Ok(mut settings) => {
                sanitize(&mut settings);
                logging::info("Ayarlar yüklendi.");
                settings
            }
            Err(err) => {
                logging::error(&format!("Ayarlar bozuk, varsayılan kullanılacak: {err}"));
                let defaults = Settings::default();
                let _ = save(&defaults);
                defaults
            }
        },
        Ok(_) => {
            logging::info("Ayar dosyası yok, varsayılan oluşturuluyor.");
            let defaults = Settings::default();
            let _ = save(&defaults);
            defaults
        }
        Err(err) => {
            logging::error(&format!("Ayar yolu alınamadı: {err}"));
            Settings::default()
        }
    }
}

pub fn save(settings: &Settings) -> Result<(), String> {
    let path = storage::settings_path().map_err(|e| e.to_string())?;
    storage::write_json_file(&path, settings)?;
    logging::info("Ayarlar kaydedildi.");
    Ok(())
}

fn sanitize(settings: &mut Settings) {
    if ![5, 10, 15].contains(&settings.lead_minutes) {
        settings.lead_minutes = 5;
    }
    settings.volume_target_percent = settings.volume_target_percent.min(100);
    if settings.volume_restore_minutes == 0 || settings.volume_restore_minutes > 180 {
        settings.volume_restore_minutes = 10;
    }
    settings.city = crate::types::CITY.to_string();
    settings.district = crate::types::DISTRICT.to_string();
}
