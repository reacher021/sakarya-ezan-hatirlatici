# Sakarya Ezan Hatırlatıcı — Kurulum Yolları

Son güncelleme: 27 Temmuz 2026

Bu dosya, bilgisayar yeniden başlatıldığında veya Windows sıfırlandığında uygulamanın ne olacağını ve dosyaların nerede durduğunu açıklar.

---

## Arkadaşlara göndermek (kurulum dosyası)

Arkadaşlara **yalnızca şu setup dosyasını** gönderin (bare `.exe` değil):

| Ne | Tam yol |
|----|---------|
| **Paylaşılacak kurucu (ASCII ad)** | `C:\Users\lenovo\OneDrive\Desktop\SakaryaEzanHatirlatici-Setup.exe` |
| Aynı kopya (proje) | `C:\Users\lenovo\src\serdivan-ezan-hatirlatici\dist-install\SakaryaEzanHatirlatici-Setup.exe` |
| Derleme çıktısı (NSIS) | `C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\bundle\nsis\Sakarya Ezan Hatırlatıcı_0.1.0_x64-setup.exe` |

### Arkadaş için 3 adım

1. `SakaryaEzanHatirlatici-Setup.exe` dosyasını çift tıklayın.
2. Türkçe kurulum sihirbazında **İleri / Kur** ile devam edin (Başlat menüsü ve isteğe bağlı Masaüstü kısayolu oluşur).
3. **Sakarya Ezan Hatırlatıcı** kısayoluyla uygulamayı açın — CMD / Vite / localhost gerekmez.

Kurucu `WebView2Loader.dll` dosyasını kendisi yerleştirir; elle DLL kopyalamaya gerek yoktur.

### WebView2 Runtime

Windows 10/11’de Edge WebView2 Runtime genelde zaten yüklüdür. Yoksa kurucu internet üzerinden WebView2 bootstrapper indirip sessizce kurmayı dener. Offline veya çok eski bir PC’de uygulama açılmazsa: [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) sayfasından **Evergreen Runtime** kurun.

---

## Kısa cevap: Reset’te çalışır mı?

| Durum | Sonuç |
|--------|--------|
| **Normal yeniden başlatma (Restart)** | **Evet, çalışır.** Dosyalar diskte kalır. Masaüstü kısayolu aynı kalır. İstersen Ayarlar’dan **“Windows ile Başlat”** aç. |
| **PC reset / Windows’u sıfırla / format** | **Genelde hayır.** `%AppData%`, `%LocalAppData%` ve masaüstü silinir → uygulama, ayarlar ve kısayol gider. **Tekrar kurmak gerekir** (setup’ı yeniden çalıştırın). |

### Kaynak kod kurtulur mu?

- `C:\Users\lenovo\src\serdivan-ezan-hatirlatici` — OneDrive dışı yerel klasör; **Windows sıfırlamada genelde silinir** (yedek yoksa).
- `C:\Users\lenovo\OneDrive\Desktop\Ezan Hatırlatıcı` — OneDrive’da sync açıksa bulutta kalabilir; sıfırlamadan sonra OneDrive ile geri gelebilir. **Kurulu uygulama (LocalAppData) sync edilmez**, yine elle kurulum gerekir.

---

## Bu makinedeki tam yollar

### Çalıştırma (günlük kullanım — bu PC)

| Ne | Tam yol |
|----|---------|
| Masaüstü kısayol | `C:\Users\lenovo\OneDrive\Desktop\Sakarya Ezan Hatırlatıcı.lnk` |
| Gerçek exe | `C:\Users\lenovo\AppData\Local\SakaryaEzanHatirlatici\app\SakaryaEzanHatirlatici.exe` |
| Zorunlu DLL | `C:\Users\lenovo\AppData\Local\SakaryaEzanHatirlatici\app\WebView2Loader.dll` |

Kısayol hedefi: yukarıdaki exe. Çalışma klasörü: aynı `app` klasörü.

> **Önemli:** Arkadaşlara / dağıtıma **yalnız `.exe` göndermeyin**. Setup kullanın. Elle kurulumda `WebView2Loader.dll` exe’nin yanında olmalıdır. `.vbs` / Script Host kullanmayın (bu makinede WSH kapalı).

### Ayarlar ve önbellek (veri)

| Ne | Tam yol |
|----|---------|
| Veri klasörü | `C:\Users\lenovo\AppData\Roaming\SakaryaEzanHatirlatici\` |
| Ayarlar | `...\settings.json` |
| Namaz vakitleri önbelleği | `...\prayer-times.json` |
| Log | `...\app.log` |

Ortam değişkeniyle: `%APPDATA%\SakaryaEzanHatirlatici\`

### Kaynak ve derleme

| Ne | Tam yol |
|----|---------|
| Kaynak / derleme kökü | `C:\Users\lenovo\src\serdivan-ezan-hatirlatici` |
| Release exe | `C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\sakarya-ezan-hatirlatici.exe` |
| Release DLL | `C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\WebView2Loader.dll` |
| **NSIS kurucu (paylaşım)** | Masaüstü / `dist-install\` → `SakaryaEzanHatirlatici-Setup.exe` |

Masaüstü proje kopyası (dokümantasyon / OneDrive):  
`C:\Users\lenovo\OneDrive\Desktop\Ezan Hatırlatıcı`

---

## Normal yeniden başlatma

1. Bilgisayarı **Yeniden başlat** (Restart) yapın.
2. Dosyalar diskte kalır; ekstra işlem gerekmez.
3. Masaüstündeki **Sakarya Ezan Hatırlatıcı.lnk** ile açın.
4. Açılışta otomatik gelsin istiyorsanız uygulama Ayarlar’ından **“Windows ile Başlat”** seçeneğini açın.

---

## PC reset / Windows sıfırlama sonrası yeniden kurulum

Reset’ten sonra (veya AppData silindiyse) **öncelik: NSIS setup**.

1. `SakaryaEzanHatirlatici-Setup.exe` dosyasını çalıştırın (Masaüstü veya `dist-install\`).
2. Kurulumu bitirin; Başlat menüsü / Masaüstü kısayolundan açın.
3. İsterseniz Ayarlar’dan **“Windows ile Başlat”** açın.

### Elle kopyalama (setup yoksa — geliştirici yolu)

`.vbs` kullanmayın.

1. Klasör oluşturun:  
   `C:\Users\lenovo\AppData\Local\SakaryaEzanHatirlatici\app`
2. Şunları bu klasöre kopyalayın:
   - `...\src-tauri\target\release\sakarya-ezan-hatirlatici.exe` → adını **`SakaryaEzanHatirlatici.exe`** yapın
   - Aynı klasördeki **`WebView2Loader.dll`**
3. Masaüstünde kısayol oluşturun: hedef =  
   `C:\Users\lenovo\AppData\Local\SakaryaEzanHatirlatici\app\SakaryaEzanHatirlatici.exe`  
   Çalışma klasörü = aynı `app` klasörü. Görünen ad: **Sakarya Ezan Hatırlatıcı**.

### Release yoksa — projeden yeniden derleyin

```powershell
$env:PATH = "C:\mingw64\bin;$env:PATH"
$env:CARGO_TARGET_DIR = "C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target"
cd C:\Users\lenovo\src\serdivan-ezan-hatirlatici
npm run tauri:build

# Kurucuyu paylaşım adına kopyala
New-Item -ItemType Directory -Path "dist-install" -Force | Out-Null
Copy-Item -LiteralPath "src-tauri\target\release\bundle\nsis\Sakarya Ezan Hatırlatıcı_0.1.0_x64-setup.exe" `
  "dist-install\SakaryaEzanHatirlatici-Setup.exe" -Force
Copy-Item "dist-install\SakaryaEzanHatirlatici-Setup.exe" `
  "$env:USERPROFILE\OneDrive\Desktop\SakaryaEzanHatirlatici-Setup.exe" -Force
```

---

## Özet

- **Arkadaşlara gönder:** `SakaryaEzanHatirlatici-Setup.exe` (NSIS kurucu).
- **Restart** → sorun yok, her şey yerinde.
- **Reset / format** → setup’ı yeniden çalıştırın.
- Bare `.exe` göndermeyin; DLL ve kısayol setup ile gelir.
