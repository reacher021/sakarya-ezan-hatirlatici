use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const TIMEZONE: &str = "Europe/Istanbul";

/// Fixed location for v1. Add more `Location` entries later for other cities/districts.
#[derive(Debug, Clone, Copy)]
pub struct Location {
    pub city: &'static str,
    pub district: &'static str,
    pub diyanet_id: u32,
    pub page_url: &'static str,
}

pub const ACTIVE_LOCATION: Location = Location {
    city: "Sakarya",
    district: "Merkez",
    diyanet_id: 9807,
    page_url: "https://namazvakitleri.diyanet.gov.tr/tr-TR/9807/sakarya-icin-namaz-vakti",
};

pub const CITY: &str = ACTIVE_LOCATION.city;
pub const DISTRICT: &str = ACTIVE_LOCATION.district;
pub const DIYANET_LOCATION_ID: u32 = ACTIVE_LOCATION.diyanet_id;
pub const DIYANET_PAGE_URL: &str = ACTIVE_LOCATION.page_url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrayerName {
    Imsak,
    Gunes,
    Ogle,
    Ikindi,
    Aksam,
    Yatsi,
}

impl PrayerName {
    pub fn all() -> [PrayerName; 6] {
        [
            PrayerName::Imsak,
            PrayerName::Gunes,
            PrayerName::Ogle,
            PrayerName::Ikindi,
            PrayerName::Aksam,
            PrayerName::Yatsi,
        ]
    }

    pub fn tr_label(self) -> &'static str {
        match self {
            PrayerName::Imsak => "İmsak",
            PrayerName::Gunes => "Güneş",
            PrayerName::Ogle => "Öğle",
            PrayerName::Ikindi => "İkindi",
            PrayerName::Aksam => "Akşam",
            PrayerName::Yatsi => "Yatsı",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayPrayerTimes {
    /// YYYY-MM-DD in Europe/Istanbul
    pub date: String,
    pub times: HashMap<PrayerName, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeeklyPrayerTimes {
    pub city: String,
    pub district: String,
    pub days: Vec<DayPrayerTimes>,
    pub last_successful_update: String,
    pub next_scheduled_update: String,
    pub provider: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerToggle {
    pub imsak: bool,
    pub gunes: bool,
    pub ogle: bool,
    pub ikindi: bool,
    pub aksam: bool,
    pub yatsi: bool,
}

impl Default for PrayerToggle {
    fn default() -> Self {
        Self {
            imsak: true,
            gunes: false,
            ogle: true,
            ikindi: true,
            aksam: true,
            yatsi: true,
        }
    }
}

impl PrayerToggle {
    pub fn is_enabled(&self, prayer: PrayerName) -> bool {
        match prayer {
            PrayerName::Imsak => self.imsak,
            PrayerName::Gunes => self.gunes,
            PrayerName::Ogle => self.ogle,
            PrayerName::Ikindi => self.ikindi,
            PrayerName::Aksam => self.aksam,
            PrayerName::Yatsi => self.yatsi,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub city: String,
    pub district: String,
    pub notifications_enabled: bool,
    pub lead_minutes: u32,
    pub prayer_notifications: PrayerToggle,
    pub start_with_windows: bool,
    pub volume_auto_enabled: bool,
    /// Target system volume percent while lowered (0-100).
    pub volume_target_percent: u32,
    /// Minutes after prayer time to restore previous volume.
    pub volume_restore_minutes: u32,
    pub sent_notification_keys: HashSet<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            city: CITY.to_string(),
            district: DISTRICT.to_string(),
            notifications_enabled: true,
            lead_minutes: 5,
            prayer_notifications: PrayerToggle::default(),
            start_with_windows: false,
            volume_auto_enabled: true,
            volume_target_percent: 20,
            volume_restore_minutes: 10,
            sent_notification_keys: HashSet::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodayView {
    pub date_label: String,
    pub times: Vec<TodayPrayerRow>,
    pub last_update_label: String,
    pub next_prayer_label: Option<String>,
    pub status_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodayPrayerRow {
    pub name: String,
    pub time: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub settings: Settings,
    pub today: Option<TodayView>,
    pub data_dir: String,
    pub has_cache: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub ok: bool,
    pub message: String,
}
