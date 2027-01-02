<p align="center"><img src="assets/logo/winforge-mark.svg" width="96" alt="WinForge logosu"></p>

# WinForge

**WinForge**, Windows'un parçalarını Rust ile yeniden yazan, tek dosyada taşınan bir masaüstü ekosistemidir:
görev çubuğu, dosya yöneticisi, arama, görev yöneticisi, ayarlar, medya stüdyosu ve daha fazlası.
HuhDept'in MIT/Apache-2.0 lisanslı **WinRust** projesinden çatallanmıştır; bağımsız bir üründür.

English README: [README.md](README.md) · Değişiklikler: [CHANGELOG.md](CHANGELOG.md) · Lisans: MIT OR Apache-2.0

---

## WinForge nedir?

Tek bir kurucu (`WinForgeSetup-x64.exe` / `WinForge.exe`) içinde, isteğe bağlı seçilebilen küçük Rust programlarından
oluşan bir paket:

- **WinForge Core** — tek EXE kurucu, bileşen yöneticisi, işlem günlüğü (transaction ID), geri alma (`rollback`),
  kurtarma (`recover`), 15 dakikalık deneme modu (`try`), imzalı manifest'li otomatik güncelleme.
- **Grafik kurulum** — dil seçimi (English, Русский, Türkçe), bileşen kartları, tek tek veya toplu kurulum.
- **Windows sağ tık dosya dönüştürme** — "WinForge ile Dönüştür" alt menüsü (MediaForge eklentisiyle).
- **WinForge Media Studio** — dosya dönüştürücü (56 çıktı biçimi), fotoğraf düzenleyici, arka plan silme, video araçları.
- **Performans Merkezi** — `rtaskmgr-win32` içinde 7 sekme + performans grafikleri.

## Özellikler

| Alan | Özellik |
|---|---|
| Kurulum | Grafik bileşen seçimi, sessiz kurulum (`install ... --yes`), her değişikliğin işlem günlüğü, başarısız ilk kurulumda otomatik geri alma |
| Bileşen yönetimi | `list`, `install`, `update`, `uninstall`, `rollback`, `recover`, `try`, `autoupdate` komutları ve arayüz |
| Güncelleme | İmzalı `manifest.txt` + `manifest.sig` (Ed25519), SHA-256 doğrulama, aşamalı değiştirme, yedek, hata çalışanı bozmaz; Stable / Developer kanalı; Auto / Notify; saatlik `WinForge-update` görevi |
| Görev çubuğu (`topbar`) | Windows 11 tarzı çubuk, Start menüsü, tepsi, önizlemeler, çoklu monitör, ekran görüntüsü/kaydı |
| Dosya yöneticisi (`rust-explorer`) | Sekmeler, kopyala/taşı/sil/geri al, ZIP/7z/TAR/RAR, önizleme, SHA-256, renk etiketleri; Explorer'ı değiştirme ayrı ve varsayılan kapalı seçenektir |
| Arama (`rust-search`) | NTFS MFT/USN, ReFS, içerik araması, başlatıcı, mod mağazası |
| Görev yöneticisi (`rtaskmgr-win32`) | 7 sekme, Performans Merkezi, hizmetler, Purge (öğe bazlı, asla otomatik değil) |
| Ayarlar (`rust-settings`) | 18 bölüm, 14 görsel stil, açık/koyu tema, gece ışığı, duvar kâğıdı, güncelleme geçmişi |
| Araçlar (`wintools`) | Notepad, Hesap Makinesi, Kayıt Defteri, Olay Görüntüleyicisi, Aygıt Yöneticisi, Disk Yönetimi, Medya Oynatıcı, Bildirimler, Disk Cleaner |
| Temizlik | `debloat` (kategori seçimli, dry-run, geri alma), `purge` (geri alınamaz, açık onay) |
| Medya | `mediaforge` (aşağıda), `photoview`, `rs-wallpaper` (video/görsel duvar kâğıdı) |
| Diğer | Klavye kısayolları (`rust-shortcuts`), disk alanı (`wiztree`, `rs-du`), `view-bar-spotify`, `rusty-lyrics`, `oxid-settings`, `reshell` |

### Dosya Dönüştürme (Windows sağ tık)

MediaForge eklentisi kurulunca her dosyanın sağ tık menüsüne **"WinForge ile Dönüştür"** alt menüsü eklenir:

| Menü komutu | Çıktı |
|---|---|
| WebP'ye dönüştür | `.webp` |
| PNG'ye dönüştür | `.png` |
| JPG'ye dönüştür | `.jpg` |
| MP4 (H.264) olarak dönüştür | `.mp4` (H.264 + AAC) |
| MP4 (H.265 / HEVC) olarak dönüştür | `.mp4` (H.265/HEVC + AAC, `hvc1`) |
| MP3'e dönüştür | `.mp3` |
| WAV'a dönüştür | `.wav` |

Komutlar `"mediaforge.exe" convert "%1" --to <biçim> --alert` çağırır; dönüşüm başarısız olursa ileti kutusu gösterilir.
Çıktı, girdi dosyasının yanına aynı adla yeni uzantıyla yazılır (ör. `foto.png` → `foto.webp`); H.265 çıktısı
`foto_h265.mp4`, düzenlenmiş fotoğraf `foto_edited.png`, arka planı silinmiş fotoğraf `foto_nobg.png` olur; ad
çakışırsa `foto (1).webp` gibi numaralanır. Eklenti kaldırılınca menü kaydı
(`HKLM\SOFTWARE\Classes\*\shell\WinForgeConvert`) silinir.

> Windows 11'de bu giriş klasik sağ tık menüsünde (önce **"Show more options / Diğer seçenekler"**) görünür;
> Win11'in yeni menüsü için ayrı bir paketlenmiş kabuk uzantısı (MSIX/Appx) henüz yoktur.

### WinForge Photo Studio (MediaForge — Fotoğraf sekmesi)

- Açma: PNG, JPEG, BMP, WebP, GIF, TIFF, ICO, TGA, PNM, HDR, DDS ve ffmpeg'in çözebildiği diğer görseller.
- Döndürme (90/180/270), yatay/dikey aynalama, kırpma, yeniden boyutlandırma/sığdırma.
- Parlaklık, kontrast, doygunluk; hazır filtreler (grayscale, sepia, invert, warm, cool, vintage, auto).
- Bulanıklık, keskinleştirme, metin filigranı (köşe, ölçek, saydamlık, kenar boşluğu).
- **Arka Plan** sekmesi: köşe rengine göre arka plan silme (tolerans, yumuşatma, saydam veya düz renk dolgu).
- Kaydetme: PNG, JPEG, WebP, BMP, ICO (çok boyutlu, 16–256 px).
- Komut satırı karşılığı: `mediaforge image ...`, `mediaforge bg ...`, `mediaforge ico ...`.
- **Henüz yok:** katmanlar, fırça, seçim, eğriler (curves), renk dengesi, proje dosyası kaydet/aç, geri al/yinele.

### WinForge Video Studio (MediaForge — Video sekmesi + `video` komutu)

- Video bilgisi, kesme (`--from`, `--to`), kırpma (`--crop w:h:x:y`), ölçekleme, hız değişimi, döndürme, aynalama.
- Ses: sessize alma, ses seviyesi (`--volume`), harici ses ekleme (`--audio`), format seçimi (H.264/H.265, MKV, WebM…).
- ffmpeg filtresi (`--filter`), ilerleme çubuğu ve iptal, işler geçmişi.
- **Henüz yok:** çok kanallı zaman çizelgesi (timeline), sürükle-bırak klipler, geçişler, anahtar kareler (keyframe),
  renk düzenleme paneli, zaman çizelgesinde metin, proje dosyası kaydet/aç.

> Ses/video işleri için sistemde **FFmpeg** (`ffmpeg.exe`, `ffprobe.exe`) gerekir: `WINFORGE_FFMPEG` klasörü,
> `%ProgramFiles%\WinForge\ffmpeg` veya `PATH`.

## Kurulum

1. [Releases](https://github.com/enesdemirbasx/WinForge/releases/latest) sayfasından `WinForgeSetup-x64.exe`
   (veya aynı baytları taşıyan `WinForge.exe`) indirin.
2. Çalıştırın. Kod imzası olmadığı için SmartScreen *"Windows korumalı bilgisayarınızı korudu"* diyebilir:
   **More info → Run anyway**. UAC penceresinde **Evet**.
3. Dil seçin (English, Русский, Türkçe), bileşen kartlarından istediklerinizi seçin
   ("Explorer'ı değiştir" ayrı ve **kapalı** gelir).
4. **Install**. Bileşenler `C:\Program Files\WinForge\` ve kendi klasörlerine kurulur; kısayollar ve ayarlar yazılır.
5. Kaldırma: Ayarlar → WinForge kaldırma ekranı ya da yönetici terminalde
   `& "C:\Program Files\WinForge\WinForge.exe" uninstall <bileşen> --yes`.

**Masaüstü açılmazsa:** `Ctrl+Alt+Del` → Task Manager → File → Run new task → `explorer.exe` → Enter;
ya da masaüstündeki **WinForge Recovery** kısayolu; ya da `& "C:\Program Files\WinForge\WinForge.exe" recover --yes`.
Explorer'ı geri açma: `rs-shell.exe --disable`.

### Sistem gereksinimleri

- Windows 10 22H2 veya Windows 11 (x64). ARM64 derlemesi yayımlanmamıştır.
- Yönetici izni: kurucu ve kurulum yükseltilmiş (UAC) çalışır. `debloat`, `purge`, `rtaskmgr-win32` ve `rust-search`
  yönetici yetkisi ister.
- Ses/video dönüştürme ve video araçları için FFmpeg (sistemde kurulu, gömülü değil).
- Görsel araçlar, fotoğraf düzenleme ve kurulum FFmpeg olmadan da çalışır.
- Kod imzalama sertifikası yoktur; dosya imzasız olarak raporlanır.

## Bileşen yönetimi

```powershell
& "C:\Program Files\WinForge\WinForge.exe" list
& "C:\Program Files\WinForge\WinForge.exe" install mediaforge --yes
& "C:\Program Files\WinForge\WinForge.exe" uninstall mediaforge --yes
& "C:\Program Files\WinForge\WinForge.exe" rollback --yes
& "C:\Program Files\WinForge\WinForge.exe" autoupdate channel stable
```

Kurucu; bileşen dosyaları, kısayollar, sağ tık menüsü, Winsock/arama hizmeti gibi her değişikliği işlem günlüğüne
(`%ProgramData%\WinForge\journal\`) eski değeriyle birlikte yazar. `rollback` yalnız WinForge'un değiştirdiği değerleri
ters sırayla geri alır. İlk kurulumda bir adım başarısız olursa o ana kadarki değişiklikler geri alınır; güncellemede
hata çalışan sürümü bozmaz.

## Güncellemeler

- Otomatik güncelleme `WinForge-update` göreviyle saatlik kontrol eder; güncelleme paketi Ed25519 imzalı `manifest.txt`
  ile SHA-256 doğrulamasından geçer, yedek alınır, `.old` takası yapılır, başarısızlıkta geri dönülür.
- `autoupdate now|on|off|watch|apply`, `autoupdate channel stable|developer`, `autoupdate notify on|off`.
- Güncelleme geçmişi: `%ProgramFiles%\WinForge\update-history.txt` ve Ayarlar → Güncelleme geçmişi.

## Güvenlik

- Defender, SmartScreen veya başka bir güvenlik yazılımını devre dışı bırakmaz, istisna eklemez, kod gizlemez.
- Gizli PowerShell/CMD penceresi açmaz; kullanıcı verisi, şifre, çerez toplamaz; izin olmadan ekran görüntüsü almaz.
- Purge asla otomatik çalışmaz ve açık onay ister; VBS/HVCI gibi güvenlik özellikleri varsayılan kapalıdır.
- Explorer'ı değiştirme ayrı bir seçenektir ve varsayılan kapalıdır.
- Kod imzalama sertifikası yoktur; imzalanmış gibi gösterilmez.
- Ayrıntılar: [SECURITY.md](SECURITY.md), [docs/SECURITY_AND_ROLLBACK.md](docs/SECURITY_AND_ROLLBACK.md).

## Ekran görüntüleri

Media Studio (MediaForge) penceresi, gerçek uygulamadan alınmış görüntüler:

| Dönüştür | Fotoğraf |
|---|---|
| ![Dönüştür](screenshots/media-studio-convert.png) | ![Fotoğraf](screenshots/media-studio-photo.png) |
| **Arka Plan** | **Video** |
| ![Arka Plan](screenshots/media-studio-bg.png) | ![Video](screenshots/media-studio-video.png) |

## Lisans ve katkı

- Lisans: **MIT OR Apache-2.0** — [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE),
  [COPYRIGHT](COPYRIGHT), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- Kaynak: WinRust (HuhDept, MIT/Apache-2.0) çatalı; özgün katkıcılar [CONTRIBUTORS.md](CONTRIBUTORS.md) içinde.
- Katkı: [CONTRIBUTING.md](CONTRIBUTING.md) · Davranış kuralları: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) ·
  Güvenlik açığı bildirimi: [SECURITY.md](SECURITY.md).

## Bilinen sınırlamalar

- Kod imzası yoktur (sertifika yok); SmartScreen uyarısı beklenir. ARM64 derlemesi yoktur.
- Sağ tık menüsü Windows 11'de klasik menüde ("Diğer seçenekler") görünür; yeni Win11 menüsü için paketlenmiş kabuk
  uzantısı yoktur.
- Photo Studio'da katman, maske, fırça, seçim, eğriler, renk dengesi, proje kaydet/aç, geri al/yinele yoktur.
- Video Studio çok kanallı zaman çizelgesi, geçiş, anahtar kare, renk paneli, proje kaydet/aç içermez.
- Kurucu (`WinForge.exe`) ve CLI komutları `requireAdministrator` manifest ile çalışır; WinForge arayüzünü normal
  kullanıcı yetkisiyle çalıştıran ayrı bir asInvoker + yükseltilmiş yardımcı mimarisi henüz uygulanmadı.
- FFmpeg gömülü değildir; ses/video işleri için ayrıca kurulmalıdır.
- Ayrıntılı ve güncel eksik listesi: [docs/FINAL_RELEASE_REPORT.md](docs/FINAL_RELEASE_REPORT.md).
