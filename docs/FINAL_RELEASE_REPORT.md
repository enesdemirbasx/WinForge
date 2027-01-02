# WinForge v0.10.0 — Final Sürüm Raporu

Tarih: 2027-01-02 · Depo: `https://github.com/enesdemirbasx/WinForge` · Dal: `work/w0-m0`
Bu rapordaki her madde gerçek durumu yansıtır; yapılmamış veya yalnız simüle edilmiş testler açıkça belirtilmiştir.

## 1. Sürümler

| | Sürüm | Açıklama |
|---|---|---|
| Önceki | **v0.9.0** | HuhDept/WinRust v0.9.0 (`b2ee2549`) türevi; bu makinede kurulu `WinForge.exe` 52.401.664 bayt |
| Yeni | **v0.10.0** | Bağımsız MediaForge (dosya dönüştürme + fotoğraf + video), sağ tık dönüştürme menüsü, yeni kurucu ve belgeler |

- Kurulum öncesi yedek: `C:\Users\enesd\WinForgeBackups\2027-01-02-pre-v0.10.0\` (28 dosya, ~1,1 MB) — korunuyor, silinmedi.
- Git kayıtları: `054d9893` (sürüm dosyaları, 28 dosya), `a96b6730` (Scoop manifesti). Tag: **`v0.10.0`** (önceki etiketlere dokunulmadı).
- GitHub yayını: `https://github.com/enesdemirbasx/WinForge/releases/tag/v0.10.0` — başlık "WinForge v0.10.0", Stable (taslak değil), hedef `work/w0-m0`.

## 2. Bileşenler ve yapılan geliştirmeler

- **WinForge Core** (`WinForge.exe`, 52.422.144 bayt): mevcut eklenti yöneticisi, kurulum/güncelleme/kaldırma motoru, journal + rollback, `autoupdate` görevi.
- **WinForge Media Studio (`mediaforge`)**: 55 çıktı biçimli dönüştürücü; ffmpeg tabanlı **H.265 / HEVC** (`--to hevc`, `libx265`, `hvc1`) dâhil video dönüştürme; fotoğraf düzenleyici (döndür/aynala/kırp, köşe renkli arka plan silme) ve video kesme/ölçeklendirme; Türkçe arayüz; **dosya sağ tık menüsü "WinForge ile Dönüştür"** (7 komut: WebP, PNG, JPG, MP4 H.264, MP4 H.265, MP3, WAV).
- **Tek EXE kurucu**: `WinForgeSetup-x64.exe` = `WinForge.exe` = `dist\WinForge Ultimate Installer.exe` (aynı baytlar, deterministik derleme).
- **Eklentiler**: rust-search, rtaskmgr-win32, topbar, wiztree, photoview, mediaforge, rust-settings, rust-shortcuts, debloat, purge, wintools, rust-explorer-app (12 eklenti).
- **Güncelleme sistemi**: GitHub Releases + imzalı `manifest.txt`/`manifest.sig`, `update-channels` (stable/developer), `WinForge-update` görevi, `update-history.txt`.
- **Belgeler ve topluluk**: `README.md`, `README_TR.md`, `CHANGELOG.md`, `THIRD_PARTY_NOTICES.md`, `COPYRIGHT`, `docs/RELEASE_NOTES_v0.10.0.md`, 4 ekran görüntüsü (`screenshots/media-studio-*.png`), `.github/workflows/build.yml`, Scoop manifesti `bucket/winforge.json` (0.10.0).
- **Kaldırılan özellik/dosya**: yok. Kaynak dosyalar korundu; üçüncü taraf lisans bildirimleri (`LICENSE-MIT`, `LICENSE-APACHE`) yerinde.

## 3. Korunan kullanıcı verileri

- Kaldırma/yeniden kurulum yalnız eklentinin kendi exe'sini ve menü kaydını değiştirir; kullanıcı ayar dosyaları, proje/medya dosyaları ve kurulum öncesi yedek klasörü dokunulmadan korundu.
- `mediaforge` testi sırasında yalnız geçici test klasörü (`%TEMP%\wf-conv-test`) kullanıldı.

## 4. UAC ve yetki akışı

- Kurucu her zaman yönetici gerektirir ve gerçek Windows UAC bildirimi gösterilir; her yükseltilmiş adımda kullanıcı onayı istenmiştir. Bir onay istemi reddedildiğinde (`İşlem kullanıcı tarafından iptal edildi.`) işlem yapılmadı ve aynı adım sonradan tekrar denendi.
- Yükseltilmiş işlemler için `Start-Process -Verb RunAs` ile ayrı `cmd` penceresi kullanıldı; UAC atlatılmadı, gizli PowerShell/CMD açılmadı.
- Bu sürümde ayrı bir `WinForgeElevatedHelper.exe` (asInvoker + requireAdministrator mimarisi) **yoktur**; ayrıcalıklı işlemler tek `WinForge.exe` içinden `runas` ile yapılır (bkz. Bilinen eksikler).

## 5. Test sonuçları

### 5.1 Derleme ve doğrulama (gerçek)

| Test | Sonuç |
|---|---|
| `scripts/build-all.ps1` | Çıkış kodu 0; `done: target\release\plugin-launcher.exe` |
| Deterministik derleme | `target\release\plugin-launcher.exe` ve `dist\WinForgeSetup-x64.exe` aynı SHA-256: `65f7177902d77362a62ded766e42157683708c517e1b35a319176474147baf10` |
| Boyut | 52.422.144 bayt (50,0 MB) |
| İmzalama | `winforge-sign.exe sign manifest.txt manifest.sig` çıkış 0 (129 bayt imza) |

### 5.2 Kurulum ve yükseltme (gerçek, UAC onaylı)

| Test | Sonuç |
|---|---|
| Kurulu sürüm | `C:\Program Files\WinForge\WinForge.exe`, SHA-256 `65f71779…af10`, 52.422.144 bayt |
| `version.txt` | `v0.10.0` |
| ARP kaydı | `DisplayName=WinForge`, `DisplayVersion=0.10.0`, `UninstallString=… rollback --yes` |
| Eklentiler | 12/12 "zaten kurulu" (kurulum exit 0); `C:\Program Files\mediaforge\mediaforge.exe` mevcut |
| Sağ tık menüsü | `HKLM\SOFTWARE\Classes\*\shell\WinForgeConvert` kayıtlı: `MUIVerb="WinForge ile Dönüştür"`, `SubCommands=""`, `Icon`, 7 alt komut (`01webp`…`07wav`), her biri `"…\mediaforge.exe" convert "%1" --to <fmt> --alert` |
| Kurucu günlüğü | 12 satır, hata/uyarı yok, `INSTALL_EXIT=0` |

**Gözlem (düzeltilmedi)**: `install <eklenti> --yes`, eklenti zaten kuruluysa kurulum adımını tamamen atlıyor (`… zaten kurulu`). Bu yüzden mediaforge daha önce (güncelleyiciyle) kurulduğunda sağ tık menüsü kaydolmadı; menü ancak `uninstall mediaforge --yes` + `install mediaforge --yes` ile kaydoldu. İleride güncellemede menü onarımı eklenmeli (bkz. Bilinen eksikler).

### 5.3 Dosya dönüştürme testleri (gerçek dosyalarla)

Girdiler ffmpeg ile üretildi (`in.png`, `in.jpg`, `in.mp4`, `in.wav`, `in.flac`); dönüşümler kurulu `mediaforge.exe` ile yapıldı, çıktılar `ffprobe` ile doğrulandı.

| Test | Çıkış kodu | Çıktı | ffprobe |
|---|---|---|---|
| PNG → WebP | 0 | `in.webp` | `webp 320x240` |
| JPG → PNG | 0 | `in.png` | `png 320x240` |
| PNG → JPG | 0 | `in.jpg` | `mjpeg 320x240` |
| MP4 → H.264 | 0 | `in.mp4` | `h264 320x240` |
| MP4 → H.265 | 0 | `in_h265.mp4` | `hevc 320x240` |
| WAV → MP3 | 0 | `in.mp3` | `mp3 44100 Hz` |
| FLAC → WAV | 0 | `in.wav` | `pcm_s16le 44100 Hz` |
| Çoklu dosya (`a.png b.jpg` → WebP) | 0 | `a.webp`, `b.webp` | iki dosya da oluştu |

- Hata yolu: olmayan girdi → `error: bad.txt: input file not found` ve `error: 1 of 1 job(s) failed`, çıkış kodu 1.
- `--alert` bayrağının hata kutusu (MessageBox) **canlı test edilmedi**.
- Explorer'da sağ tık menüsüne elle tıklama **canlı denenmedi**; komutların registry değerleri ve aynı komut satırının CLI karşılığı doğrulandı.

### 5.4 Güncelleme sistemi

| Test | Sonuç |
|---|---|
| Gerçek güncelleme (önceki oturum, UAC'lı): kurulu v0.9.0 → GitHub v0.10.0 | `update-history.txt`: `1798910772\|stable\|v0.10.0\|ok\|v0.10.0: WinForge.exe güncellendi; … mediaforge.exe güncellendi` — imzalı manifest `update-key.pub` ile doğrulandı, exe + 18 eklenti güncellendi |
| Güncel sürümde `autoupdate` (bu oturum) | `v0.10.0: güncel`, çıkış 0 |
| Simülasyon: `version.txt` geçici `v0.9.0` yapıldı | `current()` derlenmiş sürümü (`CARGO_PKG_VERSION`) kullandığı için yine `güncel` dedi; bu beklenen davranış. Testten sonra `version.txt` yedekten `v0.10.0` olarak geri yüklendi ve geçici geçmiş satırı silindi |
| GitHub asset doğrulaması | `WinForge.exe`, `WinForgeSetup-x64.exe`, `SHA256SUMS.txt`, `manifest.txt`, `manifest.sig` indirildi; SHA-256 ve içerik eşleşti |
| `WinForge-update` görevi | Önceki oturumda yükseltilmiş `schtasks /query` ile `Ready` doğrulandı; bu oturumda yöneticisiz sorgu "Erişim engellendi" verdi (görevin SYSTEM ACL'i), ek yetki istemeden doğrulanmadı |

### 5.5 Derleme hattı / CI / istatistikler

- `.github/workflows/build.yml` değişikliği depoya gönderildi; **GitHub Actions koşusu bu raporda doğrulanmadı**.
- Performans: yeni ölçüm yapılmadı; referans `docs/FINAL_PERFORMANCE_REPORT.md` (29.12.2026: rust-settings 176 ms/50,9 MB, Task manager 236 ms/43,1 MB, wintools 193 ms/15,6 MB, rust-explorer 346 ms/38,9 MB, photoview 77 ms/17,2 MB, oxid-settings 345 ms/197,5 MB; zayıf makinelerde bazı satırlar ⬜ ölçülmedi).
- Test paketleri (önceki oturumlar): `plugin-launcher` 29 test hedefi, `winforge-common` 382, `rust-settings` 244, `mediaforge` 47, `rtaskmgr-win32` 215 (2 yok sayıldı); ADR satır denetimi 0 ihlal, zh-tw 0 hata.

## 6. Bilinen eksikler (tamamlanmadı olarak işaretli)

1. **Photo Studio**: katman (layer), maske, fırça, seçim, curves, renk dengesi, metin, proje kaydet/açma ve PNG/JPEG dışa aktarma özellikleri **yok**; mevcut olanlar döndür/aynala/kırp, köşe renkli arka plan silme ve dönüştürmedir.
2. **Video Studio**: çok kanallı zaman çizelgesi (timeline), kırpma/taşıma, geçiş, keyframe, renk, metin, ses seviyesi ve proje kaydet/açma **yok**; mevcut olanlar ffmpeg tabanlı kesme, kırpma/ölçeklendirme, ses ekleme, filtre ve biçim dönüştürmedir (H.264/H.265 render dâhil).
3. **Windows 11 modern (MSIX) sağ tık menüsü yok**; menü klasik `*\shell` yoluyla tüm Windows sürümlerinde görünen "WinForge ile Dönüştür" alt menüsüdür.
4. **Authenticode kod imzası yok** (sertifika olmadığı için dosyalar imzalanmış gibi gösterilmiyor); güncelleme imzası Ed25519 `manifest.sig` ile ayrıca doğrulanır.
5. **Ayrı `WinForgeElevatedHelper.exe` yok**; ana uygulama normal yetkiyle açılsa da yükseltilmiş işlemler `runas` ile tek exe üzerinden yürütülür.
6. **`install` onarımı**: zaten kurulu eklentide kurulum adımı atlandığı için eksik sağ tık menüsü otomatik onarılmıyor; kaldır+kur gerekiyor.
7. `--alert` hata kutusu ve Explorer sağ tık menüsüne gerçek fare tıklaması canlı test edilmedi; CI iş akışı koşusu doğrulanmadı.
8. Eski testlerin kapsamadığı çeviriler (cs, ko) ve Antigravity entegrasyonu önceki raporlardaki gibi eksiktir.

## 7. Yayın bilgileri

| Alan | Değer |
|---|---|
| Depo | `https://github.com/enesdemirbasx/WinForge` (dal `work/w0-m0`) |
| Release | `https://github.com/enesdemirbasx/WinForge/releases/tag/v0.10.0` |
| Tag | `v0.10.0` |
| Kayıt (commit) | `054d9893`, `a96b6730` |
| Kurucu dosya | `WinForgeSetup-x64.exe` (52.422.144 bayt) |
| SHA-256 | `65f7177902d77362a62ded766e42157683708c517e1b35a319176474147baf10` |
| Lisans | MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE, THIRD_PARTY_NOTICES.md korunuyor) |
| Güncelleme durumu | Stable kanal; kurulu sürüm güncel (`v0.10.0`), `WinForge-update` görevi etkin |
| Üçüncü taraf | ffmpeg (PATH üzerinden, `C:\Users\enesd\tools\ffmpeg\ffmpeg.exe` 9.1) |

## 8. Testlerin gerçek/sanal dökümü

| Test | Tür |
|---|---|
| Derleme, SHA-256, git push, tag, GitHub release + asset indirme/doğrulama | Gerçek |
| UAC'lı kurulum / eklenti kaldır-kur / sağ tık menüsü registry kaydı / ARP | Gerçek (bu makine) |
| 8 dosya dönüştürme + ffprobe codec doğrulaması | Gerçek |
| Sağ tık menüsüne Explorer'dan tıklama, `--alert` kutusu | Yapılmadı |
| v0.9.0 → v0.10.0 gerçek güncelleme kaydı | Gerçek (önceki oturum, UAC'lı) |
| `version.txt` ile eski sürüm simülasyonu | Simüle; `current()` derlenmiş sürümü okuduğu için indirme tetiklenmedi, sonra geri alındı |
| GitHub Actions CI koşusu | Doğrulanmadı |
| Performans ölçümleri | Önceki ölçümlerden aktarıldı, bu oturumda yeni ölçüm yapılmadı |
