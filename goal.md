# Project Goal — Serdivan Ezan Hatırlatıcı

## 1. Project Overview

Build a small, lightweight Windows desktop application that runs locally on a single computer and stays in the system tray.

The application is for personal use only. It does not need user accounts, cloud synchronization, a public website, analytics, advertisements, subscriptions, or a remote database.

The main purpose is to retrieve the weekly prayer times for Serdivan, Sakarya, store them locally, and notify the user five minutes before each prayer time.

The notification should be written in Turkish and should remind the user that there are five minutes left to lower or stop any music currently playing.

Example notification:

> Ezan vaktine 5 dakika kaldı. Dinlediğin müziğin sesini kısmayı unutma.

## 2. Language Requirement

All user-facing outputs must be completely in Turkish.

This includes:

- Application interface
- Tray menu items
- Notifications
- Error messages
- Settings labels
- Status messages
- Logs visible to the user
- README and usage instructions
- Installer text
- Application name and descriptions

The implementation instructions in this file may be in English, but the final application must not display English text to the user.

## 3. Target Platform

- Operating system: Windows 10 and Windows 11
- Distribution format: Portable `.exe` or installable `.exe`
- The application must run locally.
- The application must continue working while minimized to the system tray.
- It must not require a browser window.
- It must not require an internet connection all the time.
- Internet is only needed when refreshing prayer times.

## 4. Core User Flow

1. The user launches the application.
2. The application appears in the Windows system tray.
3. On first launch, the application downloads the current prayer times for:
   - Province: Sakarya
   - District: Serdivan
4. The downloaded prayer times are stored locally.
5. The application checks the current time in the background.
6. Five minutes before each prayer time, the application displays a Windows notification.
7. The notification reminds the user to lower or stop the music.
8. Once per week, the application automatically refreshes the prayer time data.
9. If the internet is unavailable, the application continues using the last successfully downloaded data.

## 5. Prayer Times

The application should support the following daily prayer times:

- İmsak
- Güneş
- Öğle
- İkindi
- Akşam
- Yatsı

Default notification behavior:

- Send notifications for İmsak, Öğle, İkindi, Akşam and Yatsı.
- Do not send a notification for Güneş by default.
- The notification settings should allow each prayer time to be enabled or disabled separately.

The default warning time must be five minutes before the prayer time.

The user should be able to change this value later from the settings screen.

Suggested choices:

- 5 dakika önce
- 10 dakika önce
- 15 dakika önce

## 6. Prayer Time Data Source

Use a reliable prayer time data source that supports Sakarya / Serdivan.

Preferred order:

1. An official or stable public source
2. A reliable prayer time API
3. A replaceable provider module that can be updated later

The data provider must be isolated behind a clear interface so the source can be replaced without changing the rest of the application.

Example internal interface:

```ts
interface PrayerTimeProvider {
  getWeeklyPrayerTimes(
    city: string,
    district: string
  ): Promise<WeeklyPrayerTimes>;
}
```

Do not hardcode prayer times.

Validate all downloaded data before saving it.

If the provider returns incomplete or invalid data:

- Do not overwrite valid cached data.
- Show a Turkish error message.
- Continue using the latest valid local data.

## 7. Local Storage

Store all data locally on the user's computer.

Suggested storage location:

```text
%APPDATA%/SerdivanEzanHatirlatici/
```

Suggested files:

```text
settings.json
prayer-times.json
app.log
```

The application should store:

- Province
- District
- Weekly prayer times
- Last successful update date
- Next scheduled update date
- Notification lead time
- Enabled and disabled prayer notifications
- Start with Windows preference
- Notification history needed to prevent duplicates

No sensitive information is required.

## 8. Weekly Update Logic

The application must refresh prayer times once per week.

Recommended behavior:

- Refresh immediately on first launch.
- Refresh if no valid local data exists.
- Refresh if stored data does not include today.
- Refresh if the last successful update was seven or more days ago.
- Refresh automatically in the background.
- Allow manual refresh from the tray menu.

The application must avoid unnecessary requests.

If the weekly update fails:

- Keep using cached data.
- Retry later.
- Do not repeatedly disturb the user.
- Show only a concise Turkish warning when necessary.

Example:

> Ezan saatleri güncellenemedi. Son kaydedilen saatler kullanılmaya devam ediyor.

## 9. Notification Logic

The application must check upcoming prayer times reliably without consuming unnecessary CPU.

For every enabled prayer time:

1. Calculate the notification time.
2. Notification time equals prayer time minus the selected warning duration.
3. Schedule or trigger one notification.
4. Prevent duplicate notifications.
5. Rebuild the schedule after:
   - Application launch
   - System wake
   - Computer clock change
   - Prayer data refresh
   - Settings change

Default notification title:

> Ezan Hatırlatıcısı

Default notification body:

> {vakit} vaktine 5 dakika kaldı. Dinlediğin müziğin sesini kısmayı unutma.

Example:

> Akşam vaktine 5 dakika kaldı. Dinlediğin müziğin sesini kısmayı unutma.

## 9b. Automatic Volume Lowering (in scope for this build)

When a prayer notification fires (or at the same lead time):

- Automatically lower system media / session volume (or system volume if media session APIs are impractical on Windows via Tauri)
- Prefer reversible behavior: remember previous volume and restore after prayer time (or after a short configurable window) when feasible
- Do NOT inspect which song is playing / no Spotify-specific integration required for v1
- No microphone access, no listening history storage
- User must be able to enable/disable this in Settings (Turkish UI)
- If OS APIs fail, still show the Turkish notification and show a concise Turkish warning; never crash

## 10. System Tray Requirements

The application must stay accessible through the Windows system tray.

Tray menu items must be in Turkish:

- Bugünün Ezan Saatleri
- Ezan Saatlerini Güncelle
- Ayarlar
- Bildirimleri Aç
- Bildirimleri Kapat
- Windows ile Başlat
- Hakkında
- Çıkış

The tray tooltip should display:

> Serdivan Ezan Hatırlatıcısı

The tray icon should clearly indicate that the application is running.

Closing the settings window must not exit the application.

The application should exit only when the user selects:

> Çıkış

## 11. Today View

Provide a small, simple screen that shows today's prayer times.

Example:

```text
Bugünün Ezan Saatleri

İmsak   04:12
Güneş   05:49
Öğle    13:08
İkindi  17:01
Akşam   20:18
Yatsı   21:48

Son güncelleme: 24 Temmuz 2026
```

The screen should be minimal, calm, and easy to read.

Do not create an unnecessarily complex dashboard.

## 12. Settings

The settings screen should include:

### Konum

- İl: Sakarya
- İlçe: Serdivan

For the MVP, these values may be fixed and read-only.

### Bildirimler

- Ezan bildirimlerini aç veya kapat
- Her prayer time için ayrı açma veya kapatma seçeneği
- Kaç dakika önce bildirileceği

### Otomatik Ses Kısma

- Bildirimde sistem sesini kıs (aç/kapa)
- Hedef ses seviyesi
- Vakit sonrası geri yükleme süresi

### Sistem

- Windows açıldığında uygulamayı başlat
- Ezan saatlerini şimdi güncelle
- Son güncelleme zamanını göster
- Veri klasörünü aç

All settings must persist after the application is closed.

## 13. Start With Windows

Add an optional setting:

> Windows ile Başlat

When enabled, the application should launch automatically after the user signs into Windows.

The implementation should:

- Be reversible
- Avoid requiring administrator permission when possible
- Not create duplicate startup entries
- Remove the startup entry when disabled or uninstalled

## 14. Reliability Requirements

The application must handle:

- No internet connection
- Invalid API response
- Missing local data
- Corrupted settings file
- Computer sleep and wake
- Application restart
- Timezone changes
- Daylight saving or system clock changes
- Duplicate notification prevention
- Prayer time data crossing into a new week
- Provider timeout
- Windows notification permission issues

Use the local timezone:

```text
Europe/Istanbul
```

Do not rely only on a fixed UTC offset.

## 15. Performance Requirements

The application must be lightweight.

Targets:

- Very low idle CPU usage
- Low memory usage
- No constant network polling
- No browser process
- No unnecessary background services
- Fast startup
- Small build size where reasonably possible

Do not fetch prayer times every minute or every hour.

Use local scheduling and cached data.

## 16. Recommended Technical Direction

Choose a technology suitable for a lightweight Windows tray application.

Preferred options:

1. Tauri with TypeScript
2. Electron only if Tauri creates blocking compatibility issues
3. C# with WinUI, WPF, or .NET if it provides a simpler and more reliable Windows implementation

Prefer Tauri because:

- It can create a smaller executable.
- It has lower idle resource usage than Electron.
- It supports system tray applications.
- It supports local storage and native notifications.
- It is suitable for a personal Windows utility.

## 17. Suggested Architecture

Keep the architecture small and understandable.

Suggested modules:

```text
src/
  app/
  tray/
  notifications/
  prayer-times/
    provider/
    cache/
    scheduler/
  settings/
  storage/
  startup/
  ui/
  logging/
  volume/
```

## 18. Logging

Create lightweight local logs for debugging.

Logs should include:

- Application start
- Application exit
- Prayer time refresh attempt
- Successful refresh
- Failed refresh
- Cache load status
- Notification scheduling
- Notification delivery
- Settings changes
- Unexpected errors

Do not log excessively.

User-visible log messages must be in Turkish.

## 19. Security and Privacy

The application is local and personal.

Requirements:

- No analytics
- No advertising SDK
- No telemetry
- No account system
- No tracking
- No cloud database
- No unnecessary permissions
- No microphone access
- No media history collection
- No storage of personal listening data

The application must not inspect which song is playing.

## 20. MVP Scope

The MVP is complete when the application can:

- Run as a Windows `.exe`
- Stay in the system tray
- Retrieve Serdivan prayer times
- Save the times locally
- Use cached times without internet
- Refresh the times once per week
- Display today's prayer times
- Send one Turkish notification five minutes before each enabled prayer time
- Prevent duplicate notifications
- Allow manual refresh
- Allow notifications to be enabled or disabled
- Optionally start with Windows
- Recover safely from common errors
- Optionally lower and restore system volume around prayer notifications

## 21. Out of Scope for MVP

Do not implement these features in the first version:

- User accounts
- Cloud synchronization
- Mobile application
- Public website
- Spotify integration
- YouTube integration
- Browser extension
- Multiple profiles
- Multiple cities
- Paid features
- Analytics
- Advertisement system
- Complex themes
- Remote control
- AI features

## 22. Future Optional Features

Possible future improvements:

- Detect active media sessions (per-app volume)
- Pause Spotify or browser media
- Add multiple warning times
- Add a short sound before the notification
- Support multiple locations
- Show the next prayer in the tray tooltip
- Add a silent mode
- Add a countdown to the next prayer

## 23. UI Style

The interface should feel:

- Minimal
- Calm
- Clear
- Lightweight
- Respectful
- Native to Windows

Avoid:

- Large dashboards
- Excessive animations
- Bright gradients
- Unnecessary onboarding
- Account creation
- Complicated navigation
- Promotional content

## 24. Turkish Text Examples

Application name:

> Serdivan Ezan Hatırlatıcısı

Notification title:

> Ezan Hatırlatıcısı

Notification message:

> {vakit} vaktine {dakika} dakika kaldı. Dinlediğin müziğin sesini kısmayı unutma.

Successful refresh:

> Ezan saatleri başarıyla güncellendi.

Failed refresh:

> Ezan saatleri güncellenemedi. Son kaydedilen veriler kullanılmaya devam ediyor.

No cached data:

> Ezan saatleri alınamadı. İnternet bağlantını kontrol edip tekrar dene.

Next prayer:

> Sıradaki vakit: Akşam — 20:18

Application running:

> Serdivan Ezan Hatırlatıcısı arka planda çalışıyor.

## 25. Development Rules

- First create a clear implementation plan.
- Then create the project structure.
- Implement one working vertical slice before adding settings.
- Keep dependencies minimal.
- Do not add features outside this document.
- Do not use mocked prayer times in the final build.
- Temporary mock data is allowed only during development and must be clearly marked.
- Add error handling for every network and file operation.
- Use strong types.
- Keep modules small.
- Avoid overengineering.
- Write maintainable code.
- All user-facing content must be Turkish.
- Explain important technical decisions in Turkish.
- Create a Turkish README.
- At the end, provide exact Turkish build and run instructions.

## 26. Delivery Requirements

The final project should include:

- Complete source code
- Turkish README
- Development run command
- Production build command
- Windows `.exe` build instructions
- Local data location
- Explanation of weekly refresh logic
- Explanation of notification scheduling
- Explanation of startup behavior
- Known limitations
- Test checklist

The application should be runnable locally without paid services.

## 27. Acceptance Checklist

The project is accepted only if all answers are “Evet”:

- Uygulama Windows'ta açılıyor mu?
- Sistem tepsisinde çalışıyor mu?
- Pencere kapatılınca arka planda kalıyor mu?
- Sakarya / Serdivan ezan saatlerini alıyor mu?
- Verileri yerel olarak saklıyor mu?
- İnternet kesildiğinde önbelleği kullanıyor mu?
- Haftada bir kez güncelleme yapıyor mu?
- Manuel güncelleme çalışıyor mu?
- Ezan vaktinden beş dakika önce bildirim geliyor mu?
- Aynı vakit için iki bildirim gelmesi engelleniyor mu?
- Bildirim metinleri tamamen Türkçe mi?
- Ayarlar yeniden başlatmadan sonra korunuyor mu?
- Windows ile başlat seçeneği çalışıyor mu?
- Uygulama düşük kaynak tüketiyor mu?
- `.exe` üretilebiliyor mu?
- Kullanıcı verisi dışarı gönderilmiyor mu?

## 28. Final Instruction to the Coding Agent

Build the MVP described in this document, including automatic volume lowering.

Do not broaden the scope further.

Before coding, briefly explain the chosen technical stack and architecture in Turkish.

During implementation, keep every user-visible text in Turkish.

After implementation:

1. Run the project.
2. Fix build errors.
3. Test the tray behavior.
4. Test local caching.
5. Test the weekly update logic.
6. Test duplicate notification prevention.
7. Test Turkish notifications.
8. Produce a Windows `.exe`.
9. Write Turkish installation and usage instructions.
10. Clearly list anything incomplete, mocked, unverified, or postponed.
