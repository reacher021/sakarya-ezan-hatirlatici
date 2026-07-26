use crate::logging;
use crate::types::{
    DayPrayerTimes, PrayerName, WeeklyPrayerTimes, CITY, DISTRICT, DIYANET_LOCATION_ID,
    DIYANET_PAGE_URL,
};
use chrono::{Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Europe::Istanbul;
use std::collections::HashMap;

pub trait PrayerTimeProvider {
    fn get_weekly_prayer_times(
        &self,
        city: &str,
        district: &str,
    ) -> Result<WeeklyPrayerTimes, String>;
}

/// Official Diyanet namaz vakitleri page (HTML monthly table).
pub struct DiyanetProvider;

impl PrayerTimeProvider for DiyanetProvider {
    fn get_weekly_prayer_times(
        &self,
        city: &str,
        district: &str,
    ) -> Result<WeeklyPrayerTimes, String> {
        fetch_weekly(city, district)
    }
}

fn fetch_weekly(city: &str, district: &str) -> Result<WeeklyPrayerTimes, String> {
    let now = Istanbul.from_utc_datetime(&Utc::now().naive_utc());
    let start = now.date_naive();

    let month_days = fetch_month_from_diyanet()?;
    let by_date: HashMap<String, DayPrayerTimes> = month_days
        .into_iter()
        .map(|d| (d.date.clone(), d))
        .collect();

    let mut days = Vec::new();
    for offset in 0..7 {
        let date = start + Duration::days(offset);
        let key = date.format("%Y-%m-%d").to_string();
        let Some(day) = by_date.get(&key).cloned() else {
            return Err(format!(
                "{key} için Diyanet ezan saati bulunamadı. Sayfa yapısı değişmiş olabilir."
            ));
        };
        validate_day(&day)?;
        days.push(day);
    }

    let last = now.format("%Y-%m-%dT%H:%M:%S").to_string();
    let next = (now + Duration::days(7))
        .format("%Y-%m-%dT%H:%M:%S")
        .to_string();

    logging::info(&format!(
        "Ezan saatleri alındı: {city}/{district} (Diyanet {}), {} gün.",
        DIYANET_LOCATION_ID,
        days.len()
    ));

    Ok(WeeklyPrayerTimes {
        city: city.to_string(),
        district: district.to_string(),
        days,
        last_successful_update: last,
        next_scheduled_update: next,
        provider: format!("diyanet-html-{DIYANET_LOCATION_ID}"),
    })
}

fn fetch_month_from_diyanet() -> Result<Vec<DayPrayerTimes>, String> {
    logging::info(&format!("Ezan Diyanet isteği: {DIYANET_PAGE_URL}"));

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(25))
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36 SakaryaEzanHatirlatici/0.1",
        )
        .build()
        .map_err(|e| format!("HTTP istemcisi oluşturulamadı: {e}"))?;

    let response = client
        .get(DIYANET_PAGE_URL)
        .header("Accept-Language", "tr-TR,tr;q=0.9")
        .send()
        .map_err(|e| format!("Diyanet sayfasına ulaşılamadı: {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "Diyanet yanıtı başarısız: HTTP {}",
            response.status()
        ));
    }

    let html = response
        .text()
        .map_err(|e| format!("Diyanet sayfası okunamadı: {e}"))?;

    parse_monthly_table(&html)
}

fn parse_monthly_table(html: &str) -> Result<Vec<DayPrayerTimes>, String> {
    let decoded = decode_basic_entities(html);
    let table = extract_vakit_table(&decoded).ok_or_else(|| {
        "Diyanet aylık vakit tablosu bulunamadı. Kaynak sayfa değişmiş olabilir.".to_string()
    })?;

    let tbody = table
        .split_once("<tbody>")
        .and_then(|(_, rest)| rest.split_once("</tbody>"))
        .map(|(body, _)| body)
        .unwrap_or(table);

    let mut days = Vec::new();
    for row in split_tags(tbody, "tr") {
        let cells = split_tags(&row, "td")
            .into_iter()
            .map(|c| strip_tags(&c).trim().to_string())
            .filter(|c| !c.is_empty())
            .collect::<Vec<_>>();
        if cells.len() < 8 {
            continue;
        }
        let date = parse_miladi_date(&cells[0])?;
        let mut times = HashMap::new();
        times.insert(PrayerName::Imsak, clean_clock(&cells[2])?);
        times.insert(PrayerName::Gunes, clean_clock(&cells[3])?);
        times.insert(PrayerName::Ogle, clean_clock(&cells[4])?);
        times.insert(PrayerName::Ikindi, clean_clock(&cells[5])?);
        times.insert(PrayerName::Aksam, clean_clock(&cells[6])?);
        times.insert(PrayerName::Yatsi, clean_clock(&cells[7])?);
        days.push(DayPrayerTimes { date, times });
    }

    if days.is_empty() {
        return Err("Diyanet tablosundan hiç gün okunamadı.".to_string());
    }
    Ok(days)
}

fn extract_vakit_table(html: &str) -> Option<&str> {
    // Prefer the monthly table (tab-1 / Aylık).
    let lower = html.to_ascii_lowercase();
    let markers = [
        "table-caption-monthly",
        "aylık namaz vakitleri",
        "aylik namaz vakitleri",
        "vakit-table",
    ];
    for marker in markers {
        if let Some(pos) = lower.find(marker) {
            let before = html[..pos].rfind("<table").unwrap_or(0);
            if let Some(end_rel) = html[before..].find("</table>") {
                return Some(&html[before..before + end_rel + "</table>".len()]);
            }
        }
    }
    None
}

fn split_tags(haystack: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = haystack;
    while let Some(start) = rest.find(&open) {
        let after_open = &rest[start + open.len()..];
        let Some(gt) = after_open.find('>') else {
            break;
        };
        let inner_start = &after_open[gt + 1..];
        let Some(end) = inner_start.find(&close) else {
            break;
        };
        out.push(inner_start[..end].to_string());
        rest = &inner_start[end + close.len()..];
    }
    out
}

fn strip_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    decode_basic_entities(&out)
}

fn decode_basic_entities(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&#231;", "ç")
        .replace("&#199;", "Ç")
        .replace("&#287;", "ğ")
        .replace("&#286;", "Ğ")
        .replace("&#305;", "ı")
        .replace("&#304;", "İ")
        .replace("&#246;", "ö")
        .replace("&#214;", "Ö")
        .replace("&#351;", "ş")
        .replace("&#350;", "Ş")
        .replace("&#252;", "ü")
        .replace("&#220;", "Ü")
        .replace("&uuml;", "ü")
        .replace("&Uuml;", "Ü")
        .replace("&ouml;", "ö")
        .replace("&Ouml;", "Ö")
        .replace("&ccedil;", "ç")
        .replace("&Ccedil;", "Ç")
}

fn parse_miladi_date(raw: &str) -> Result<String, String> {
    // Example: "25 Temmuz 2026 Cumartesi"
    let parts: Vec<_> = raw.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(format!("Geçersiz miladi tarih: {raw}"));
    }
    let day: u32 = parts[0]
        .parse()
        .map_err(|_| format!("Geçersiz gün: {raw}"))?;
    let month = turkish_month(parts[1]).ok_or_else(|| format!("Geçersiz ay: {raw}"))?;
    let year: i32 = parts[2]
        .parse()
        .map_err(|_| format!("Geçersiz yıl: {raw}"))?;
    NaiveDate::from_ymd_opt(year, month, day)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .ok_or_else(|| format!("Geçersiz takvim tarihi: {raw}"))
}

fn turkish_month(name: &str) -> Option<u32> {
    let n = name
        .chars()
        .flat_map(|c| c.to_lowercase())
        .collect::<String>();
    match n.as_str() {
        "ocak" => Some(1),
        "şubat" | "subat" => Some(2),
        "mart" => Some(3),
        "nisan" => Some(4),
        "mayıs" | "mayis" => Some(5),
        "haziran" => Some(6),
        "temmuz" => Some(7),
        "ağustos" | "agustos" => Some(8),
        "eylül" | "eylul" => Some(9),
        "ekim" => Some(10),
        "kasım" | "kasim" => Some(11),
        "aralık" | "aralik" => Some(12),
        _ => None,
    }
}

fn clean_clock(raw: &str) -> Result<String, String> {
    let clock = raw.split_whitespace().next().unwrap_or(raw).trim();
    let parts: Vec<_> = clock.split(':').collect();
    if parts.len() < 2 {
        return Err(format!("Geçersiz saat: {raw}"));
    }
    let hour: u32 = parts[0]
        .parse()
        .map_err(|_| format!("Geçersiz saat: {raw}"))?;
    let minute: u32 = parts[1]
        .parse()
        .map_err(|_| format!("Geçersiz dakika: {raw}"))?;
    if hour > 23 || minute > 59 {
        return Err(format!("Saat aralık dışı: {raw}"));
    }
    Ok(format!("{hour:02}:{minute:02}"))
}

fn validate_day(day: &DayPrayerTimes) -> Result<(), String> {
    for prayer in PrayerName::all() {
        if !day.times.contains_key(&prayer) {
            return Err(format!(
                "{} için {} saati eksik.",
                day.date,
                prayer.tr_label()
            ));
        }
    }
    Ok(())
}

pub fn default_location_weekly() -> Result<WeeklyPrayerTimes, String> {
    DiyanetProvider.get_weekly_prayer_times(CITY, DISTRICT)
}
