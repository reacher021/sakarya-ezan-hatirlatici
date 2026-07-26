use crate::logging;
use crate::storage;
use crate::types::WeeklyPrayerTimes;

pub fn load_cache() -> Option<WeeklyPrayerTimes> {
    let path = storage::prayer_times_path().ok()?;
    if !path.exists() {
        logging::info("Yerel ezan önbelleği bulunamadı.");
        return None;
    }
    match storage::read_json_file::<WeeklyPrayerTimes>(&path) {
        Ok(data) => {
            if data.days.is_empty() {
                logging::warn("Önbellek boş; yok sayıldı.");
                return None;
            }
            logging::info(&format!(
                "Önbellek yüklendi ({} gün, son güncelleme: {}).",
                data.days.len(),
                data.last_successful_update
            ));
            Some(data)
        }
        Err(err) => {
            logging::error(&format!("Önbellek okunamadı: {err}"));
            None
        }
    }
}

pub fn save_cache(data: &WeeklyPrayerTimes) -> Result<(), String> {
    if data.days.is_empty() {
        return Err("Boş ezan verisi kaydedilemez.".to_string());
    }
    let path = storage::prayer_times_path().map_err(|e| e.to_string())?;
    storage::write_json_file(&path, data)?;
    logging::info("Ezan saatleri önbelleğe yazıldı.");
    Ok(())
}
