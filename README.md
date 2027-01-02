<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/winforge-mark-white.svg">
    <img src="assets/logo/winforge-mark.svg" width="112" alt="WinForge logo">
  </picture>
</p>

<h1 align="center">WinForge</h1>

<p align="center"><b>Windows'un parçalarını Rust ile yeniden döven, tek dosyada taşınan masaüstü ekosistemi.</b><br>
Görev çubuğu, dosya yöneticisi, arama, görev yöneticisi, ayarlar ve daha fazlası — hepsi küçük, hızlı Rust programları.</p>

<p align="center">
  <a href="https://github.com/enesdemirbasx/WinForge/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/enesdemirbasx/WinForge?label=release&color=orange"></a>
  <a href="LICENSE-MIT"><img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4">
  <img alt="Language" src="https://img.shields.io/badge/built%20with-Rust-dea584">
  <img alt="Signed" src="https://img.shields.io/badge/binary-unsigned-lightgrey">
</p>

---

## ⬇️ İndirme

| Dosya | Açıklama | Boyut | SHA-256 |
|---|---|---|---|
| **[WinForgeSetup-x64.exe](https://github.com/enesdemirbasx/WinForge/releases/latest)** | Tek dosya: grafik kurulum + tüm bileşenler (medya stüdyosu dahil) gömülü | 50,0 MB | `65f7177902d77362a62ded766e42157683708c517e1b35a319176474147baf10` |
| **WinForge.exe** | Aynı baytlar (auto-update / Scoop için) | 50,0 MB | aynı derleme |

Sürümler `SHA256SUMS.txt` dosyasıyla birlikte yayımlanır. Türkçe README: [README_TR.md](README_TR.md) · Değişiklikler: [CHANGELOG.md](CHANGELOG.md).

> **Kod imzası yok.** Sertifika kullanılmadığı için Windows SmartScreen ilk açılışta
> *"Windows korumalı bilgisayarınızı korudu"* uyarısı gösterebilir. Dosyayı Windows
> istemiyorsanız çalıştırmayın; çalıştırmaya karar verirseniz **More info → Run anyway** ("Daha fazla bilgi → Yine de çalıştır")
> seçilir ve UAC penceresinde **Evet** denir. Dosya imzalı gibi gösterilmez.

## 🚀 Kurulum

1. Yukarıdaki **WinForgeSetup-x64.exe** dosyasını indirin ve çift tıklayın.
2. SmartScreen uyarısı çıkarsa **More info → Run anyway**; UAC sorarsa **Evet**.
3. İlk açılışta dil seçilir (English, Русский, Türkçe) ve bileşen kartları gelir.
4. Kurmak istediğiniz bileşenleri seçin. **"Explorer'ı değiştir"** ayrı ve **varsayılan olarak kapalıdır**.
5. **Install** düğmesine basın. Kurulum sonunda bileşenler `C:\Program Files\WinForge\` altına, kısayollar ve
   ayarlar ilgili yerlere yazılır.

**Kurulumdan önce bir geri dönüş noktası oluşturmanız önerilir.** Kurucu her şeyi günlüğe yazar:
yaptığı her değişikliği `C:\ProgramData\WinForge\journal\` altındaki işlem günlüğüne (transaction ID ile) yazar;
`rollback` yalnız kendi değiştirdiği değerleri geri alır, `uninstall <bileşen>` bileşeni kaldırır ve eski ayarları iade eder.

### Kurtarma (masaüstü açılmazsa)

- `Ctrl+Alt+Del` → **Task Manager** → **File → Run new task** → `explorer.exe` → Enter.
- Masaüstündeki **WinForge Recovery** kısayoluna çift tıklayın.
- Yönetici terminalde: `& "C:\Program Files\WinForge\WinForge.exe" recover --yes`
- Bileşen kaldırma: `& "C:\Program Files\WinForge\WinForge.exe" uninstall topbar --yes`
- Explorer'ı kalıcı olarak geri açma: `rs-shell.exe --disable`

## 🧩 Bileşenler

| Bileşen | Ne yapar |
|---|---|
| **topbar** | Windows 11 tarzı görev çubuğu: Start menüsü, tepsi, pencere önizlemeleri, çoklu monitör, ekran görüntüsü ve ekran kaydı, ortam kontrolleri |
| **rust-explorer** | Dosya yöneticisi: sekmeler, kopyala/taşı/sil/geri al, ZIP/7z/TAR/RAR, önizleme, SHA-256, klasör/dosya renk etiketleri, "\<klasör\>'de terminal aç" |
| **rust-search** | Dosya arama (NTFS MFT/USN, ReFS yürüyüşü, içerik araması), başlatıcı, **mod mağazası** |
| **rtaskmgr-win32** | Görev yöneticisi: 7 sekme + Performans Merkezi, **Purge** (öğe bazlı, geri alınamaz öğeler işaretli, asla otomatik değil) ve hizmetler ekranı |
| **rust-settings** | Sistem ve gizlilik dahil 18 bölümlük ayarlar, 14 görsel stil, açık/koyu tema |
| **wintools** | Notepad, Hesap Makinesi, Kayıt Defteri Düzenleyicisi, Olay Görüntüleyicisi, Aygıt Yöneticisi, Disk Yönetimi, Medya Oynatıcı, Bildirimler + **Disk Cleaner** |
| **debloat** | Gereksiz Windows bileşenlerini kaldırma: 7 grup, dry-run, kategori seçimi, geri alma |
| **purge** | Derin temizlik: öğe bazlı seçim, dry-run, açık onay, **geri alınamaz** uyarısı |
| **rs-du** | Disk kullanımı analizi + Disk Cleaner arayüzü |
| **rust-shortcuts** | Klavye kısayolları yönetimi |
| **rs-wallpaper** | Video ve görsel duvar kâğıdı: çoklu monitör, Wallpaper Engine abonelikleri, hız/ses, oyunda duraklatma |
| **photoview** | Hızlı fotoğraf görüntüleyici (11 uzantı) |
| **mediaforge** | **WinForge Media Studio**: dosya dönüştürücü (56 çıktı biçimi), fotoğraf düzenleyici, arka plan silme, video araçları (H.264/H.265) + Explorer sağ tık menüsü **"WinForge ile Dönüştür"** |
| **view-bar-spotify**, **rusty-lyrics** | Şu an çalan parça çubuğu ve senkron sözler |
| **wiztree** | Disk alanı ağaç görünümü |
| **oxid-settings** | Tema ve renk ince ayarları |
| **reshell** | Alt görev çubuğu / kabuk yardımcıları |

## 🎬 WinForge Media Studio (`mediaforge`)

Tek pencere, dört sekme (ekran görüntüleri `screenshots/` klasöründe):

- **Dönüştür** — 56 çıktı biçimi: görsel (PNG, JPEG, WebP, AVIF, BMP, GIF, TIFF, ICO, TGA, PNM, JPEG XL, QOI, DDS, HDR…),
  ses (MP3, WAV, FLAC, OGG, Opus, AAC, M4A, WMA, AIFF…), video (MP4 H.264, **MP4 H.265/HEVC**, MKV, WebM, MOV, AVI, GIF…),
  belge/arşiv. Toplu dönüştürme, işler geçmişi.
- **Fotoğraf** — döndür, aynala, kırp, yeniden boyutlandır, parlaklık/kontrast/doygunluk, hazır filtreler, bulanıklık/keskinleştirme,
  metin filigranı; PNG/JPEG/WebP/BMP/ICO kaydet.
- **Arka Plan** — köşe rengine göre arka plan silme (tolerans, yumuşatma, saydam veya düz renk dolgu).
- **Video** — bilgi, kesme, kırpma, ölçekleme, hız, döndürme/aynalama, ses seviyesi, harici ses, H.264/H.265 render, ffmpeg filtresi.
- **Sağ tık menüsü** — eklenti kurulunca her dosyada **"WinForge ile Dönüştür"** alt menüsü: WebP, PNG, JPG,
  MP4 (H.264), MP4 (H.265/HEVC), MP3, WAV. Komutlar `mediaforge.exe convert "%1" --to <biçim> --alert` çağırır.
  Windows 11'de klasik menüde ("Diğer seçenekler") görünür. Eklenti kaldırılınca kayıt silinir.
- Ses/video için sistemde **FFmpeg** (`ffmpeg.exe`, `ffprobe.exe`) gerekir; gömülü değildir.
- **Henüz yok:** fotoğrafta katman, maske, fırça, seçim, eğriler, renk dengesi, proje dosyası; videoda çok kanallı zaman çizelgesi,
  geçiş, anahtar kare, metin ve proje dosyası. Ayrıntı: [README_TR.md](README_TR.md#bilinen-sınırlamalar).

Ek yetenekler: **Desktop Fences** (masaüstü çitleri, Sheets, klasör aynaları), **Speed / Gaming Mode / Work Mode**
performans profilleri (varsayılan kapalı, yalnız bilinen oyunlar ve pil durumunda tetiklenir), **Mod Store**
(imzalı mod listesi), **otomatik güncelleme** (imzalı manifest; Auto / Notify), 15 dakikalık **deneme modu** (`try`).

## ⚠️ Bilmeniz gerekenler

- **Yönetici izni:** Kurucu ve bileşenlerden bazıları (görev yöneticisi, arama, disk temizleme, debloat, purge) yönetici
  olarak çalışır ve sistem ayarlarını değiştirir. Her değişiklik için izin sorulur, değişiklik öncesi değer kaydedilir
  ve kaldırma sırasında geri yüklenir.
- **Değiştirdiği sistem ayarları:** Görev çubuğu (topbar varsayılan açıksa), Windows Arama (`SearchHost.exe` ve `WSearch`
  servisi — rust-search kurulursa), `taskmgr.exe` başlatma yönlendirmesi (rtaskmgr-win32 kurulursa), Explorer (yalnız
  siz "Explorer'ı değiştir" seçeneğini açarsanız). Hangisinin değiştiği kurulum önizlemesinde ve işlem günlüğünde yazılıdır.
- **Geri alınamayanlar:** Purge içindeki bazı öğeler ve "Explorer'ı değiştir" özelliği geri alınamaz olarak işaretlidir;
  Purge asla otomatik çalışmaz ve açık onay ister. **VBS/HVCI** gibi güvenlik özellikleri varsayılan olarak kapalıdır.
- **Güvenlik yazılımları:** WinForge Defender'ı, SmartScreen'i veya başka güvenlik yazılımını devre dışı bırakmaz,
  istisna eklemez, gizli pencere açmaz, kullanıcı verisi toplamaz.
- **Önce sanal makinede deneyin:** Geliştirme ve ilk testler Hyper-V VM üzerinde yapıldı; ana bilgisayarınızda
  denemeden önce geri dönüş noktası alın.
- **ARM64 yoktur**; derleme Windows 10/11 x64 içindir.
- **Bilinen sınırlamalar:** kurucu `requireAdministrator` manifest ile çalışır (normal kullanıcı yetkili `asInvoker` arayüz + ayrı
  yükseltilmiş yardımcı mimarisi henüz yok); Windows 11'in yeni sağ tık menüsü için paketlenmiş kabuk uzantısı yok;
  Media Studio'nun katman/maske/eğri ve zaman çizelgesi/anahtar kare özellikleri henüz yoktur. Tam liste: [README_TR.md](README_TR.md#bilinen-sınırlamalar)
  ve [docs/FINAL_RELEASE_REPORT.md](docs/FINAL_RELEASE_REPORT.md).

## 🛠️ Kaynaktan derleme

Gereksinim: Rust stable (MSVC toolchain), Windows SDK 10.

```powershell
cargo build --release --workspace --exclude plugin-launcher
cd plugins\rust-search; cargo build --release --locked; cd ..\..
cargo build --release --locked -p plugin-launcher
```

`payload.txt` içindeki dosyalar `payload\` klasörüne kopyalanır ve kurucuya gömülür:
`scripts\build-ultimate.ps1` → `dist\WinForgeSetup-x64.exe` (+ aynı baytlar `dist\WinForge.exe`).
Testler: `cargo test --workspace`, `python -X utf8 scripts/check-adr-lines.py`, `python -X utf8 scripts/check-zh-tw.py`.

## 📄 Lisans

WinForge **MIT OR Apache-2.0** çift lisansı altındadır (`LICENSE-MIT`, `LICENSE-APACHE`).

## 🙏 Atıf

WinForge, HuhDept'in MIT/Apache-2.0 lisanslı **WinRust** projesi temel alınarak
yapılmış, değiştirilmiş bir çatallamadır (fork). Bu depo bağımsız bir üründür; orijinal WinRust projesinin resmî
sürümü değildir ve onunla adı, logosu veya dağıtımı bakımından bir bağlantısı yoktur. Telif ve lisans bildirimleri
`LICENSE-*`, `CONTRIBUTORS.md` dosyalarında korunmaktadır.

---

<details>
<summary><b>Türkçe kısa özet</b></summary>

**WinForge**, Windows 11'in görev çubuğunu, dosya yöneticisini, aramasını, görev yöneticisini, ayarlarını ve daha fazlasını
Rust ile yazılmış küçük programlarla değiştiren tek dosyalık bir kurulum paketidir. **WinForgeSetup-x64.exe**
dosyasını indirip çift tıklayın; SmartScreen uyarısında *Daha fazla bilgi → Yine de çalıştır*, UAC'de *Evet* deyin,
bileşenleri seçin. Explorer değiştirme seçeneği ayrıdır ve kapalı gelir. Kurulumdan önce geri dönüş noktası alın;
sorun olursa `Ctrl+Alt+Del → Task Manager → Run new task → explorer.exe` ya da `WinForge Recovery` kısayolu ile dönün.
Dosya imzasızdır. WinRust (HuhDept, MIT/Apache-2.0) temel alınmıştır; değiştirilmiştir.
</details>
