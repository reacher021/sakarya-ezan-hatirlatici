# Sakarya Ezan Hatırlatıcı

Windows sistem tepsisinde çalışan yerel ezan hatırlatma uygulaması. **Sakarya** için Diyanet resmi namaz vakitleri sayfasından haftalık saatleri indirir, yerelde önbelleğe alır ve seçili vakitlerden önce Türkçe bildirim gösterir. İsteğe bağlı olarak bildirim anında sistem sesini kısar ve sonra geri yükler.

English: A Windows system-tray prayer-time reminder for Sakarya (Turkey). Fetches weekly times from the official Diyanet HTML page (location id via `ACTIVE_LOCATION`), caches them locally, and shows Turkish notifications before selected prayers.

## Özellikler / Features

- Sistem tepsisi (pencere kapanınca tepsiye gizlenir)
- Diyanet kaynaklı Sakarya haftalık ezan saatleri
- Yerel veri: `%APPDATA%\SakaryaEzanHatirlatici\`
- Haftalık otomatik + manuel güncelleme
- 5 / 10 / 15 dakika önce bildirim
- Windows ile birlikte başlat
- İsteğe bağlı ses kısma
- Analitik / hesap / telemetri yok

## Son kullanıcı (kurulum)

Arkadaşlara **NSIS kurulum dosyasını** dağıtın (`npm run tauri:build` çıktısı). Tek başına `.exe` kopyalamayın — `WebView2Loader.dll` gerekir.

Kurulum sonrası Başlat menüsü / masaüstü kısayolu ile açılır; konsol penceresi olmamalıdır.

## Geliştirme / Build

**Önemli:** Türkçe karakterli yollar (`ı` vb.) `windres` ile kırılabilir. Yalnızca ASCII yoldan derleyin:

```text
C:\Users\lenovo\src\sakarya-ezan-hatirlatici
```

(veya bu deponun kopyası)

Gereksinimler: Windows 10/11, Node.js 20+, Rust (rustup), MinGW (`C:\mingw64\bin` PATH’te önde), WebView2.

```powershell
cd C:\Users\lenovo\src\sakarya-ezan-hatirlatici
$env:PATH = "C:\mingw64\bin;$env:PATH"
npm install
npm run tauri:build
```

Geliştirme:

```powershell
npm run tauri:dev
```

Release çıktısı (NSIS):

`src-tauri\target\release\bundle\nsis\Sakarya Ezan Hatırlatıcı_0.1.0_x64-setup.exe`

## Lisans

MIT — bkz. [LICENSE](LICENSE).

## Kaynak

Namaz vakitleri: Diyanet İşleri Başkanlığı resmi HTML sayfası (uygulama içinde tanımlı konum kimliği).