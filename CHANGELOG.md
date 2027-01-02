# Değişiklik Günlüğü (Changelog)

Bu dosya WinForge sürümlerindeki kullanıcıya görünen değişiklikleri listeler.
Sürüm numaraları [Semantic Versioning](https://semver.org/lang/tr/) izler: `MAJOR.MINOR.PATCH`.

## [v0.10.0] — 2027-01-02

Medya Stüdyosu (MediaForge), Windows sağ tık dönüştürme menüsü ve güncelleme/kurulum iyileştirmeleri.

### Eklendi

- **MediaForge (WinForge Media Studio)** eklentisi — tek programda dört araç:
  - **Dönüştür:** 56 çıktı biçimi (görsel, ses, video, belge/metin, arşiv dışı dosya türleri; `mediaforge formats` listesi).
    Yeni **MP4 (H.265 / HEVC / AAC)** biçimi (`--to hevc`, `hvc1` etiketi, `+faststart`).
  - **Fotoğraf:** döndürme, aynalama, kırpma, yeniden boyutlandırma, parlaklık/kontrast/doygunluk, hazır filtreler,
    bulanıklık, keskinleştirme, filigran.
  - **Arka Plan:** köşe rengine göre arka plan silme (tolerans, yumuşatma, saydam veya düz renk dolgu).
  - **Video:** kesme (`--from/--to`), kırpma, ölçekleme, hız, döndürme, aynalama, sessize alma, ses seviyesi,
    ses ekleme, ffmpeg filtresi.
  - Komut satırı: `mediaforge convert|image|bg|video|ico|info|formats|history|help`.
  - İşler geçmişi (`mediaforge history`), her komutta isteğe bağlı `--alert` (Explorer'dan çalıştırılan işlemlerde
    hata için ileti kutusu).
- **Windows sağ tık menüsü — "WinForge ile Dönüştür"**: MediaForge eklentisi kurulunca dosyaların sağ tık menüsüne
  WebP, PNG, JPG, MP4 (H.264), MP4 (H.265 / HEVC), MP3, WAV dönüştürme komutları eklenir
  (`HKLM\SOFTWARE\Classes\*\shell\WinForgeConvert`). Eklenti kaldırılınca kayıt anahtarı da silinir.
- `WinForgeSetup-x64.exe` kurucu adı (`WinForge.exe` ile aynı baytlar) ve yayınlarda `SHA256SUMS.txt`.
- Bu değişiklik günlüğü, `README_TR.md`, `THIRD_PARTY_NOTICES.md`, `COPYRIGHT`.

### Düzeltildi

- Kurucuda bozuk Türkçe metin ("gerikaldırma'n mümkün değil" → "kaldırma mümkün değil").
- MediaForge eklenti açıklaması 13 dilde yeni biçim sayısını (56) ve sağ tık menüsünü anlatır.
- Kurulum/güncelleme: bir eklenti güncellenince otomatik güncelleme görevi yeniden eşitlenir ve işlem günlüğe yazılır
  (önceki kayıtlardan devralındı; `v0.10.0` derlemesinde yer alır).

### Not

- FFmpeg kurulu değilse (PATH, `%ProgramFiles%\WinForge\ffmpeg` veya `WINFORGE_FFMPEG`) ses/video dönüştürme
  çalışmaz; görsel dönüştürme ve fotoğraf araçları FFmpeg'siz çalışır.
- Kod imzası yoktur; kurucu imzasız olarak raporlanır.

## [v0.9.0] — 2027-01-01

WinForge adının ilk sürümü (WinRust çatalı): yeniden adlandırma, Window-Anvil logosu, tek EXE kurucu,
bileşen yöneticisi, işlem günlüğü ve `rollback`, imzalı manifest'li otomatik güncelleme.
Ayrıntılar: `docs/RELEASE_NOTES_v0.9.0.md`.
