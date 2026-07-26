# Devam Notu — Sakarya Ezan Hatırlatıcı

Son güncelleme: 27 Temmuz 2026

> **Yeniden başlatma / PC reset / kurulum yolları:** ayrıntılar için → [`KURULUM-YOLLARI.md`](./KURULUM-YOLLARI.md)  
> (Kısa: Restart’ta çalışır; Windows sıfırlamada AppData silinir → tekrar kurulum gerekir.)

---

## Arkadaşlara gönderilecek dosya

**`SakaryaEzanHatirlatici-Setup.exe`**

- Masaüstü: `C:\Users\lenovo\OneDrive\Desktop\SakaryaEzanHatirlatici-Setup.exe`
- Proje: `C:\Users\lenovo\src\serdivan-ezan-hatirlatici\dist-install\SakaryaEzanHatirlatici-Setup.exe`
- Kaynak NSIS: `src-tauri\target\release\bundle\nsis\Sakarya Ezan Hatırlatıcı_0.1.0_x64-setup.exe`

### Arkadaş için kurulum (3 adım)

1. Setup’a çift tıkla  
2. Türkçe sihirbazda kur  
3. Başlat menüsü / Masaüstü kısayolundan aç  

CMD, Vite, localhost, elle DLL kopyalama **gerekmez**. WebView2 Runtime çoğu Win10/11’de vardır; yoksa kurucu internetten indirmeyi dener.

---

## Günlük kullanım (bu PC — çift tıkla)

Masaüstünde şuna **çift tıkla**:

**`Sakarya Ezan Hatırlatıcı.lnk`**  
Tam yol: `C:\Users\lenovo\OneDrive\Desktop\Sakarya Ezan Hatırlatıcı.lnk`

Bu kısayol şunu açar (konsolsuz, doğrudan `.exe`):

`C:\Users\lenovo\AppData\Local\SakaryaEzanHatirlatici\app\SakaryaEzanHatirlatici.exe`

Aynı klasörde zorunlu yan dosya:

`C:\Users\lenovo\AppData\Local\SakaryaEzanHatirlatici\app\WebView2Loader.dll`

- CMD / siyah konsol **açılmaz**
- **`.vbs` / Windows Script Host yok** (bu makinede WSH kapalı)
- Dağıtımda **yalnız exe yok** — arkadaşlara **setup** gönderin
- Chrome / `localhost:1420` gerekmez (release `frontendDist` gömülü)
- Uygulama **sistem tepsisinde** çalışır

---

## Durum

- Ürün: **Sakarya Ezan Hatırlatıcı**
- Kaynak: Diyanet HTML (`9807`)
- Konum: `ACTIVE_LOCATION` → Sakarya / Merkez
- Paket/exe: `sakarya-ezan-hatirlatici`
- Identifier: `com.sakarya.ezanhatirlatici`
- Veri: `%APPDATA%\SakaryaEzanHatirlatici\`
- Dağıtım: **NSIS setup** (`SakaryaEzanHatirlatici-Setup.exe`)
- `Cargo.toml`: `default = ["custom-protocol"]` — düz `cargo build --release` artık `cfg(dev)` / localhost açmaz
- Doğrulama (27 Temmuz): NSIS kurucu üretildi (~5,3 MB), Masaüstü + `dist-install\` kopyalandı; MSI hedefi kapatıldı (WiX `light.exe` bu makinede başarısız)

---

## Release yeniden derleme (kurucu üret)

```powershell
$env:PATH = "C:\mingw64\bin;$env:PATH"
$env:CARGO_TARGET_DIR = "C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target"
cd C:\Users\lenovo\src\serdivan-ezan-hatirlatici
npm run tauri:build

New-Item -ItemType Directory -Path "dist-install" -Force | Out-Null
Copy-Item -LiteralPath "src-tauri\target\release\bundle\nsis\Sakarya Ezan Hatırlatıcı_0.1.0_x64-setup.exe" `
  "dist-install\SakaryaEzanHatirlatici-Setup.exe" -Force
Copy-Item "dist-install\SakaryaEzanHatirlatici-Setup.exe" `
  "$env:USERPROFILE\OneDrive\Desktop\SakaryaEzanHatirlatici-Setup.exe" -Force
```

---

## Bilinen tuzaklar

1. **Yalnız exe kopyalama / gönderme** → `WebView2Loader.dll bulunamadı` — setup kullanın
2. **`custom-protocol` feature yokken** `cargo build --release` → `cfg(dev)` + `localhost:1420` / ERR_CONNECTION_REFUSED
3. **`.vbs` başlatıcı** → WSH kapalı: “Windows Kod Merkezi erişimi bu makinede devre dışı”
4. Türkçe karakterli **exe yolu** riskli; görünen ad için `.lnk` veya setup kısayolu kullan
5. **MSI (WiX)** bu ortamda `light.exe` ile düşebilir — bundle target yalnızca `nsis`

---

## Yapılanlar / sıradakiler

- [x] Paket adı `sakarya-ezan-hatirlatici`
- [x] `ACTIVE_LOCATION`
- [x] Release + konsolsuz GUI
- [x] `custom-protocol` default feature (gömülü frontend)
- [x] Masaüstü `.lnk` → `%LOCALAPPDATA%\...\app\` (exe + WebView2Loader.dll)
- [x] NSIS paket üretildi — arkadaşlara gönderilecek setup hazır
- [ ] İlçe seçimi
- [ ] Test butonu yalnızca debug
- [ ] Klasör adını sakarya yapmak
