use crate::storage;
use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::OnceLock;
use parking_lot::Mutex;

static LOG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn lock() -> &'static Mutex<()> {
    LOG_LOCK.get_or_init(|| Mutex::new(()))
}

pub fn info(message: &str) {
    write_line("BİLGİ", message);
}

pub fn warn(message: &str) {
    write_line("UYARI", message);
}

pub fn error(message: &str) {
    write_line("HATA", message);
}

fn write_line(level: &str, message: &str) {
    let _guard = lock().lock();
    let stamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let line = format!("[{stamp}] [{level}] {message}\n");
    eprintln!("{}", line.trim_end());
    if let Ok(path) = storage::log_path() {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = file.write_all(line.as_bytes());
        }
    }
}
