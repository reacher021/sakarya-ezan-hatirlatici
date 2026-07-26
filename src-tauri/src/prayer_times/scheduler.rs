use crate::types::{
    DayPrayerTimes, PrayerName, Settings, TodayPrayerRow, TodayView, WeeklyPrayerTimes,
};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Utc};
use chrono_tz::Europe::Istanbul;

#[derive(Debug, Clone)]
pub struct NotificationDue {
    pub key: String,
    pub prayer: PrayerName,
    pub prayer_time_label: String,
    pub lead_minutes: u32,
    pub prayer_unix: i64,
}

pub fn istanbul_now() -> chrono::DateTime<chrono_tz::Tz> {
    Istanbul.from_utc_datetime(&Utc::now().naive_utc())
}

pub fn today_key() -> String {
    istanbul_now().format("%Y-%m-%d").to_string()
}

pub fn needs_refresh(cache: Option<&WeeklyPrayerTimes>) -> bool {
    let Some(data) = cache else {
        return true;
    };
    let today = today_key();
    if !data.days.iter().any(|d| d.date == today) {
        return true;
    }
    let Ok(last) = NaiveDateTime::parse_from_str(&data.last_successful_update, "%Y-%m-%dT%H:%M:%S")
    else {
        return true;
    };
    let last_dt = Istanbul
        .from_local_datetime(&last)
        .single()
        .unwrap_or_else(|| Istanbul.from_utc_datetime(&last));
    let age = istanbul_now() - last_dt;
    age >= Duration::days(7)
}

pub fn find_today<'a>(cache: &'a WeeklyPrayerTimes) -> Option<&'a DayPrayerTimes> {
    let today = today_key();
    cache.days.iter().find(|d| d.date == today)
}

pub fn build_today_view(cache: Option<&WeeklyPrayerTimes>, settings: &Settings) -> Option<TodayView> {
    let data = cache?;
    let day = find_today(data)?;
    let now = istanbul_now();
    let date_label = format_tr_date(now.date_naive());
    let last_update_label = format_update_label(&data.last_successful_update);

    let mut times = Vec::new();
    for prayer in PrayerName::all() {
        let time = day
            .times
            .get(&prayer)
            .cloned()
            .unwrap_or_else(|| "--:--".to_string());
        times.push(TodayPrayerRow {
            name: prayer.tr_label().to_string(),
            time,
            enabled: settings.prayer_notifications.is_enabled(prayer),
        });
    }

    let next_prayer_label = next_prayer(day, now).map(|(prayer, clock)| {
        format!("Sıradaki vakit: {} — {clock}", prayer.tr_label())
    });

    Some(TodayView {
        date_label,
        times,
        last_update_label,
        next_prayer_label,
        status_message: None,
    })
}

pub fn due_notifications(
    cache: &WeeklyPrayerTimes,
    settings: &Settings,
) -> Vec<NotificationDue> {
    if !settings.notifications_enabled {
        return Vec::new();
    }
    let now = istanbul_now();
    let Some(day) = find_today(cache) else {
        return Vec::new();
    };

    let mut due = Vec::new();
    for prayer in PrayerName::all() {
        if !settings.prayer_notifications.is_enabled(prayer) {
            continue;
        }
        let Some(clock) = day.times.get(&prayer) else {
            continue;
        };
        let Some(prayer_dt) = combine_today_clock(day.date.as_str(), clock) else {
            continue;
        };
        let notify_at = prayer_dt - Duration::minutes(settings.lead_minutes as i64);
        if now < notify_at || now >= prayer_dt {
            continue;
        }
        let key = format!(
            "{}:{}:{}",
            day.date,
            prayer.tr_label(),
            settings.lead_minutes
        );
        if settings.sent_notification_keys.contains(&key) {
            continue;
        }
        due.push(NotificationDue {
            key,
            prayer,
            prayer_time_label: clock.clone(),
            lead_minutes: settings.lead_minutes,
            prayer_unix: prayer_dt.timestamp(),
        });
    }
    due
}

fn next_prayer(
    day: &DayPrayerTimes,
    now: chrono::DateTime<chrono_tz::Tz>,
) -> Option<(PrayerName, String)> {
    for prayer in PrayerName::all() {
        let clock = day.times.get(&prayer)?;
        let dt = combine_today_clock(&day.date, clock)?;
        if dt > now {
            return Some((prayer, clock.clone()));
        }
    }
    None
}

fn combine_today_clock(
    date: &str,
    clock: &str,
) -> Option<chrono::DateTime<chrono_tz::Tz>> {
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let time = NaiveTime::parse_from_str(clock, "%H:%M").ok()?;
    let naive = NaiveDateTime::new(date, time);
    Istanbul.from_local_datetime(&naive).single()
}

fn format_tr_date(date: NaiveDate) -> String {
    let months = [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül",
        "Ekim", "Kasım", "Aralık",
    ];
    format!(
        "{} {} {}",
        date.day(),
        months[(date.month() as usize) - 1],
        date.year()
    )
}

fn format_update_label(raw: &str) -> String {
    if let Ok(dt) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S") {
        return format!("Son güncelleme: {}", format_tr_date(dt.date()));
    }
    format!("Son güncelleme: {raw}")
}

#[allow(dead_code)]
pub fn seconds_until_next_minute() -> u64 {
    let now = istanbul_now();
    (60 - now.second() as u64).max(1)
}
