use crate::logging;
use std::fs;
use std::io;
use std::path::PathBuf;

pub fn data_dir() -> io::Result<PathBuf> {
    let base = dirs::data_dir().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Uygulama veri klasörü bulunamadı",
        )
    })?;
    let dir = base.join("SakaryaEzanHatirlatici");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn settings_path() -> io::Result<PathBuf> {
    Ok(data_dir()?.join("settings.json"))
}

pub fn prayer_times_path() -> io::Result<PathBuf> {
    Ok(data_dir()?.join("prayer-times.json"))
}

pub fn log_path() -> io::Result<PathBuf> {
    Ok(data_dir()?.join("app.log"))
}

pub fn read_json_file<T: serde::de::DeserializeOwned>(path: &PathBuf) -> Result<T, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("Dosya okunamadı: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("JSON çözümlenemedi: {e}"))
}

pub fn write_json_file<T: serde::Serialize>(path: &PathBuf, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Klasör oluşturulamadı: {e}"))?;
    }
    let raw = serde_json::to_string_pretty(value)
        .map_err(|e| format!("JSON yazılamadı: {e}"))?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, raw).map_err(|e| format!("Dosya yazılamadı: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Dosya kaydedilemedi: {e}"))?;
    Ok(())
}

pub fn ensure_data_dir() -> Result<PathBuf, String> {
    let dir = data_dir().map_err(|e| e.to_string())?;
    logging::info(&format!("Veri klasörü hazır: {}", dir.display()));
    Ok(dir)
}

pub fn open_data_dir() -> Result<(), String> {
    let dir = ensure_data_dir()?;
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(&dir)
            .spawn()
            .map_err(|e| format!("Klasör açılamadı: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
        Err("Veri klasörü yalnızca Windows'ta açılır.".to_string())
    }
}
