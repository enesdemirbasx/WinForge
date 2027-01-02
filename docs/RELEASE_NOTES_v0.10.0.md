# WinForge v0.10.0

Medya stüdyosu (MediaForge) kurulum ve güncelleme sistemine bağlandı; Explorer sağ tık menüsüne
**"WinForge ile Dönüştür"** eklendi; kurucu ve yayın dosyaları yeni adlarla (`WinForgeSetup-x64.exe`, `SHA256SUMS.txt`) yayımlanıyor.

## İndirme

- **WinForgeSetup-x64.exe** — tek dosya: grafik kurulum + tüm bileşenler gömülü (52.422.144 bayt / 50,0 MB)
- **WinForge.exe** — aynı baytlar (otomatik güncelleme / Scoop için)
- **SHA256SUMS.txt** — iki dosyanın SHA-256 özetleri

SHA-256 (`WinForgeSetup-x64.exe` ve `WinForge.exe` aynıdır):
`65f7177902d77362a62ded766e42157683708c517e1b35a319176474147baf10`

> **Kod imzası yok.** SmartScreen ilk açılışta uyarı gösterebilir: **More info → Run anyway**, UAC'de **Evet**.

## Bu sürümde yeni

- **mediaforge** bileşeni: **WinForge Media Studio** — Dönüştür (56 çıktı biçimi), Fotoğraf, Arka Plan silme, Video
  (H.264 / **H.265-HEVC `hvc1`**), işler geçmişi. Kurulumda bileşen kartlarından seçilir; kaldırılınca kayıtları silinir.
- **Windows sağ tık menüsü**: "WinForge ile Dönüştür" → WebP, PNG, JPG, MP4 (H.264), MP4 (H.265/HEVC), MP3, WAV.
  Kayıt: `HKLM\SOFTWARE\Classes\*\shell\WinForgeConvert`; komut `mediaforge.exe convert "%1" --to <biçim> --alert`.
  Windows 11'de klasik menüde ("Diğer seçenekler") görünür.
- `mediaforge convert ... --alert`: sağ tık dönüşümü başarısız olursa ileti kutusu gösterir.
- Yeni belgeler: `CHANGELOG.md`, `README_TR.md`, `THIRD_PARTY_NOTICES.md`, `COPYRIGHT`, `screenshots/` (4 gerçek görüntü),
  `docs/FINAL_RELEASE_REPORT.md`.
- Yayın hattı: `scripts/build-ultimate.ps1` → `dist\WinForgeSetup-x64.exe` (+ aynı baytlar `dist\WinForge.exe`);
  `scripts/release.ps1` → `WinForgeSetup-x64.exe` + `SHA256SUMS.txt` + imzalı `manifest.txt`/`manifest.sig`.
- CI: push derlemelerinde `dist/WinForgeSetup-x64.exe` ve `dist/SHA256SUMS.txt` de yüklenir.

## Düzeltmeler

- `update-key` imzalı manifest yayınına başlandı: güncelleyici artık `manifest.txt`/`manifest.sig` dosyalarını bulabiliyor
  (v0.9.0 sürümünde bu dosyalar yoktu; güncelleyici 404 alıyordu).
- MediaForge bileşen açıklaması/uyarısı 13 dilde güncellendi (sağ tık menüsünü anlatıyor).
- Bozuk Türkçe arayüz metinleri düzeltildi.
- `rtaskmgr-win32` purge seçim listesi `#[cfg(test)]`; clippy `bool_assert_comparison` düzeltmesi.

## Bilinen sınırlamalar

- Photo Studio: katman, maske, fırça, seçim, eğriler, renk dengesi, proje kaydet/aç, geri al/yinele yoktur.
- Video Studio: çok kanallı zaman çizelgesi, geçiş, anahtar kare, renk paneli, metin, proje kaydet/aç yoktur.
- Windows 11'in yeni sağ tık menüsü için MSIX/Appx kabuk uzantısı yoktur.
- `WinForge.exe` `requireAdministrator` ile çalışır; asInvoker arayüz + ayrı yükseltilmiş yardımcı mimarisi henüz yoktur.
- FFmpeg gömülü değildir (ses/video işleri için sistemde kurulu olmalıdır).
- Kod imzası yok; ARM64 derlemesi yoktur.

## Lisans ve atıf

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`). HuhDept'in WinRust projesi (MIT/Apache-2.0) temel alınmıştır;
ayrıntılar `THIRD_PARTY_NOTICES.md` ve `COPYRIGHT` dosyalarında.
