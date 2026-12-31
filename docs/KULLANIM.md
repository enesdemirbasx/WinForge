# WinForge — Adım Adım Kullanım Kılavuzu

Bu kılavuz sıfırdan başlar: programı derlemek, denemek, kurmak, kullanmak, kaldırmak ve GitHub hesabına
(`enesdemirbasx`) yüklemek. Her adımda **ne yapacağın**, **hangi komutu çalıştıracağın** ve **geri ne
döndüğünü nasıl anlayacağın** yazıyor.

---

## 0. Kısaca bu program nedir?

WinForge, Windows'ta kullandığın birtakım araçları tek bir yükleyiciyle getiren bir uygulama paketidir:

| Araç | Ne işe yarar |
|---|---|
| **topbar** | Windows görev çubuğunun yerine geçen üst çubuk (Başlat, arama, pencere önizleme, ekran görüntüsü) |
| **rust-explorer** | Sekmeli dosya yöneticisi (ZIP/7z/TAR/RAR açabilir, kopyalamayı iptal edebilir) |
| **rust-search** | Çok hızlı dosya arama programı (`rs.exe`) |
| **rtaskmgr-win32** | Görev yöneticisi (7 sekme) |
| **rust-settings** | Windows Ayarlar'ın yerine geçen ayar uygulaması (18 bölüm, Türkçe) |
| **wiztree / photoview** | Disk alanı görüntüleyici ve resim görüntüleyici |
| **wintools / rust-shortcuts** | Bakım araçları ve klavye kısayolları |

Hepsi **bu makinede kaynak koddan derlendi**. İnternetten hazır `.exe` indirilmedi.

---

## 1. Gerekli programlar (bir kere kurulur)

Başlamadan önce bu 3 şey bilgisayarda olmalı:

1. **Windows 11 (64 bit)**
2. **Rust araç zinciri** (MSVC sürümü) — kurulu olup olmadığını terminalde `rustc -V` yazarak anlarsın.
   Çıktı `rustc 1.9x.0 (...)` gibi bir şeyse tamam. Değilse: https://rustup.rs
3. **Visual Studio 2022 Build Tools** (C++ iş yükü) ve **Windows 11 SDK** — derleme için gerekli.
   Bu makinede ikisi de kurulu ve derleme başarılı oldu.

Komutları **PowerShell**'de çalıştır. PowerShell'i açmak için: Başlat → `PowerShell` yaz → **Windows PowerShell**.
Bu kılavuzda her komutun başında hangi pencerede çalışacağı yazar.

---

## 2. Adım 1 — Projeyi derle

**Nerede:** Normal PowerShell penceresi (yönetici gerekmez)

```powershell
cd C:\Users\enesd\Projeler\winforge
powershell -NoProfile -File scripts\build-all.ps1
```

**Ne olur:** 3–4 dakika sürer, sonunda `done: C:\Users\enesd\Projeler\winforge\target\release\plugin-launcher.exe`
satırı görünür.

**Başarılı olup olmadığını nasıl anlarsın:** Son satırlarda `build-exit=0` yazar ya da hiç `error` görmezsin.

**Ortaya çıkan dosyalar:**

| Dosya | Açıklama |
|---|---|
| `target\release\plugin-launcher.exe` | Tek yükleyici. Bütün araçlar bunun içinde. Kurulumda bu dosya **WinForge.exe** olur. |
| `plugins\rust-search\target\release\rs.exe` | Arama programı (ayrıca derlenir) |
| `target\release\SHA256SUMS.txt` | Dosyaların doğrulama özetleri (bozulma kontrolü) |

> Derleme kısa bir test de çalıştırır. Hata verirse önce `scripts\check.ps1` komutunu çalıştırıp çıkan kırmızı
> satırları not al.

---

## 3. Adım 2 — Sistemi değiştirmeden önce dene

**Nerede:** Normal PowerShell

```powershell
cd C:\Users\enesd\Projeler\winforge\target\release
.\plugin-launcher.exe try 15
```

**Ne olur:** Araçlar 15 dakika boyunca kurulsa da kalıcı iz bırakmadan çalışır; süre bitince kendiliğinden geri
temizlenir. Bitişi beklemeden durdurmak istersen pencereyi kapat veya `Ctrl+C` bas.

**İlk çalıştırmada ne görürsün:** Windows'un **"Bilinmeyen yayımcı" (SmartScreen)** penceresi çıkabilir.
Bu normal: dosyanın kod imzası yok. "Daha fazla bilgi" → "Yine de çalıştır" ile devam edebilirsin. Program bu
uyarıyı gizlemeye çalışmaz.

> `try` da yönetici isteyebilir (UAC penceresi açılırsa "Evet" de).

---

## 4. Adım 3 — Kurmak istediğin araçları gör, sonra kur

### 4.1 Önce ne değişeceğini oku (salt okunur, hiçbir şeyi değiştirmez)

```powershell
cd C:\Users\enesd\Projeler\winforge\target\release
.\plugin-launcher.exe install all --dry-run
```

Ekranda hangi aracın kurulacağı ve hangi ayarların değişeceği listelenir.

### 4.2 Kur

**Nerede:** **Yönetici olarak** açılmış PowerShell (Başlat → PowerShell → sağ tık → "Yönetici olarak çalıştır")

```powershell
cd C:\Users\enesd\Projeler\winforge\target\release
.\plugin-launcher.exe install all --yes
```

`all` seçeneği **güvenli araçların hepsini** kurar: topbar, rust-explorer, rust-search, rtaskmgr, wiztree,
photoview, rust-settings, rust-shortcuts.

### 4.3 Tek tek kurmak istersen

```powershell
.\plugin-launcher.exe install topbar rust-settings --yes
```

### 4.4 Bu araçlar `all` içinde YOKTUR — bilerek tek tek kurulur

| Araç | Neden ayrı? |
|---|---|
| `rust-explorer-app` | Windows Explorer'ı değiştirmek isteyip istemediğini sana sorar; ayrıca kurmayı seçmen gerekir |
| `wintools` | Bakım araçları, onay ister |
| `debloat` | Windows uygulamalarını kaldırır — **geri alınamaz** |
| `purge` | Dosyaları temizler — **geri alınamaz** |

> **Kural:** `git` dışındaki bu iki araç (`debloat`, `purge`) geri dönüşü yoktur. Bu yüzden varsayılan olarak
> kapalıdır ve kurarken açıkça sormadan çalışmaz. Emin değilsen kurma.

### 4.5 Kurulanları listele

```powershell
.\plugin-launcher.exe list
```

### 4.6 Grafik arayüzle kurmak istersen

`target\release\plugin-launcher.exe` dosyasına **çift tıkla**. Onay kutulu bir pencere açılır, istediklerini
işaretleyip kur düğmesine basarsın.

### 4.7 Rust Explorer'ı Windows Explorer'ın yerine koymak (isteğe bağlı)

**Varsayılan olarak Windows Explorer değişmez.** Bu özellik ayrı bir seçenektir; sen istemeden Windows
görev çubuğu/klasör penceresi değiştirilmez. Yalnız `rust-explorer-app` bileşenini kurup uygulamayı
açarak kullanabilirsin.

---

## 5. Günlük kullanım

Kurulduktan sonra:

| Ne yapmak istiyorsun | Nasıl |
|---|---|
| Ayarları aç | Başlat menüsü veya `Win+I` → **rust-settings**; ya da kurulum klasöründen `rust-settings.exe` |
| Dil değiştir | Ayar uygulamasında Dil bölümü — 15 dil var (Türkçe, İngilizce, Rusça, Arapça, Lehçe...) |
| Tema değiştir | `style.txt` dosyasındaki stili değiştir (14 stil: Normal, Terminal, Dock, Win11Dark, Sakura...) |
| Dosya ara | `rs.exe` (yönetici olarak açmalısın, aksi halde C: diskini tarayamaz) |
| Görev yöneticisi | Başlat → **Görev Yöneticisi** yerine `rtaskmgr.exe` |
| Ekran görüntüsü | topbar açıkken `Win+Shift+R` |

**Ayar uygulamasının 18 bölümü:** Görüntü, Ses, Güç/Pil/Depolama, Ağ, Bluetooth, Uygulamalar, Varsayılan
uygulamalar, Windows Update, Kişiselleştirme, Duvar kağıdı/Kilit ekranı, Topbar, Sağ tık menüsü, Güvenlik,
Kısayollar, WinForge güncelleme, **Sistem**, **Gizlilik**, **Hakkında**.

---

## 6. Güncelleme, kaldırma ve geri alma

**Nerede:** Yönetici PowerShell, `target\release` klasörü

```powershell
.\plugin-launcher.exe update --yes            # güncelleme denetle ve uygula
.\plugin-launcher.exe uninstall topbar --yes  # tek aracı kaldır
.\plugin-launcher.exe rollback --yes          # kurulan her şeyi ters sırayla kaldır
```

**Güvenlik ağı:** Program her değişiklikten önce eski ayarı `C:\Program Files\WinForge\journal\` dosyasına
yazar. Kaldırma sırasında bu dosya okunarak eski ayarlar geri yüklenir. Kurulum ortasında bir hata olursa araç
otomatik geri alınır.

**Geri dönüşü olmayan araçlar** (`purge`, `debloat`) varsayılan kapalıdır ve uyarı gösterir.

---

## 7. Doğrulama ve test komutları

```powershell
cd C:\Users\enesd\Projeler\winforge

# Tüm testler + kod denetimi (uyarılar hata sayılır)
powershell -NoProfile -File scripts\check.ps1

# Dosya özetlerini kontrol et
sha256sum -c target/release/SHA256SUMS.txt
```

Beklenen sonuç: `check.ps1` sonunda `check: OK` ve `3109 passed / 0 failed / 55 ignored`; özet kontrolünde 41
satırın hepsi `OK`.

---

## 8. Kendi GitHub hesabına (`enesdemirbasx`) yükleme

Depo yüklendi: **https://github.com/enesdemirbasx/WinForge** (public, varsayılan dal `work/w0-m0`). Yerel `mine`
uzak adresi bu depoyu gösteriyor; sonraki değişiklikleri göndermek için yalnız `git push mine work/w0-m0` yeter.
Aşağıdaki 8.1–8.3 adımları ilk kurulumda gerekliydi; bundan sonra yalnız 8.2 komutu kullanılır.

> İlk `git push` iki nedenle başarısız olmuştu: (1) yerel kopya sığ (shallow) klondu — `git fetch --unshallow origin`
> ile tam geçmiş indirildi; (2) GitHub oturumu bu makinede kapalıydı — tarayıcıdan giriş yapılınca gönderi tamamlandı.
> `remote: fatal: did not receive expected object ...` hatası alırsan bu tek seferlik `git fetch --unshallow origin`
> komutunu çalıştırman yeterlidir.

### 8.1 GitHub'da boş depoyu oluştur (1 dakika)

1. Tarayıcıda https://github.com/new adresine git (hesabın: `enesdemirbasx`).
2. **Repository name** kutusuna `WinForge` yaz.
3. **Public** (herkese açık) veya **Private** (sadece sana görünür) seç — kendi kararın.
   > Depo MIT OR Apache-2.0 lisanslı kaynaktan türetildi; herkese açık yaparsan telif ve lisans bildirimleri
   > otomatik korunur.
4. **Önemli:** "Add a README file", ".gitignore" veya "license" kutularını **işaretleme** (boş depo gerekir,
   yoksa ilk gönderi çakışır).
5. **Create repository** düğmesine bas.

### 8.2 Gönder (tek komut)

**Nerede:** Normal PowerShell

```powershell
cd C:\Users\enesd\Projeler\winforge
git push -u mine work/w0-m0
```

`mine` uzak adresi hazır: `https://github.com/enesdemirbasx/WinForge.git`.

**Ne olur:** İlk seferde küçük bir GitHub oturum penceresi açılır (tarayıcı ya da "Sign in with your browser").
Hesabınla giriş yap, izin ver; gönderi başlar.

**Başarılı olup olmadığını nasıl anlarsın:** Son satırda
`branch 'work/w0-m0' set up to track 'mine/work/w0-m0'` benzeri bir yazı çıkar. Ardından tarayıcıda
https://github.com/enesdemirbasx/WinForge adresine bakınca dosyaları görürsün.

### 8.3 "fatal: could not read Username" veya yetki hatası alırsan

GitHub hesabına bir **kişisel erişim jetonu (token)** üret ve kullanıcı adı sorulduğunda şifre yerine onu yaz:

1. https://github.com/settings/tokens → **Generate new token (classic)** → `repo` kutusunu işaretle → jetonu kopyala.
2. `git push -u mine work/w0-m0` komutunu tekrar çalıştır; kullanıcı adı `enesdemirbasx`, şifre yerine jetonu yapıştır.

### 8.4 Dalı `main` adıyla göndermek istersen (isteğe bağlı)

```powershell
git branch -m work/w0-m0 main
git push -u mine main
```

### 8.5 Neler depoya girmez?

- `target\` klasörü ve `payload\*.exe` — derleme çıktılarıdır, `.gitignore` ile dışarıda bırakılır.
- `origin` uzak adresi **HuhDept/WinRust** (orijinal kaynak). Oraya **gönderme**; kendi depon `mine`.

---

## 9. Sıkça sorulan sorunlar

| Sorun | Neden / çözüm |
|---|---|
| "Windows bilgisayarınızı korudu" (SmartScreen) | Dosyanın imzası yok. "Daha fazla bilgi" → "Yine de çalıştır". Bu normaldir, gizlenmez. |
| "Bu uygulama yönetici izni istiyor" (UAC) | Kurulum ve kaldırma sistem ayarı değiştirir; yönetici izni yalnız o işlem için istenir. |
| `rs.exe` ile `C: açılamadı (hata 2)` | Arama programı MFT'yi okumak için yönetici ister. PowerShell'i yönetici açıp `.\rs.exe` çalıştır. |
| topbar açılınca görev çubuğu kayboldu | topbar görev çubuğunun yerine geçer. Çıkmak için tepsi/sağ tık menüsü ya da `plugin-launcher.exe uninstall topbar --yes`. |
| Ayarlar İngilizce görünüyor | Eksik bir çeviri İngilizceye düşer. Dil seçimini ayar uygulamasının Dil bölümünden Türkçe yap. |
| `git push` "Authentication failed" diyor | 8.3'teki kişisel erişim jetonunu kullan. |
| Derleme hata veriyor | `scripts\check.ps1` çalıştır, kırmızı satırları not al. En sık neden: Visual Studio C++ iş yükü veya Windows SDK eksik. |

---

## 10. Şu anki durum (dürüst özet)

**Tamam:**

- Kaynak koddan derleme başarılı (`build-all.ps1` → `EXIT=0`)
- Testler: **3109 passed / 0 failed / 55 ignored**
- Dosya özetleri: 41/41 OK
- 15 dil, 18/18 ayar bölümü, kısmi RTL (Arapça için pencere aynalama)

**Henüz tamam değil:**

- Gerçek Windows uçtan uca testleri (kurulum/kaldırma/servis/görev/kabuk) **sanal makinede + yöneticiyle**
  yapılmalı; bu makinede yapılmadı.
- ARM64 derlemesi yapılmadı (makine x64).
- RTL yalnız pencere aynalama; özel çizimli metin hizaları ve topbar başlığı bu kapsam dışında.
- topbar / rs / wiztree / yükleyici için ekran görüntüsü ve tıklama testleri yok.
- `rs.exe` araması ve Windows Search karşılaştırması yönetici ölçümü gerektirdiği için alınamadı; README'deki
  hız iddiaları (ör. "8.340 ms yerine 45 ms") bu makinede **doğrulanmadı**.

Ayrıntılar: `docs/FINAL_PARITY_REPORT.md`, `docs/TEST_MATRIX.md`, `docs/ROADMAP.md`.
