# WinForge v0.9.0

WinForge'un ilk sürümü: Windows'un görev çubuğunu, dosya yöneticisini, aramasını, görev yöneticisini,
ayarlarını ve daha fazlasını Rust ile yazılmış küçük programlarla değiştiren tek dosyalık kurucu.

## İndirme

- **WinForge Ultimate Installer.exe** — tek dosya: grafik kurulum + tüm bileşenler gömülü (47,7 MB)
- **WinForge.exe** — yalnız kurucu (otomatik güncelleme / Scoop için)

SHA-256 (iki dosya aynı derlemedir):
`d1323812bd1699fd124299489b5994369d503659c41aad9f275a6cf571c616ca`

> **Kod imzası yok.** SmartScreen ilk açılışta uyarı gösterebilir: **More info → Run anyway**, UAC'de **Evet**.

## Bileşenler

topbar · rust-explorer · rust-search · rtaskmgr-win32 · rust-settings · wintools · debloat · purge ·
rs-du · rust-shortcuts · rs-wallpaper · photoview · view-bar-spotify · rusty-lyrics · wiztree ·
oxid-settings · reshell

## Öne çıkanlar

- Tek EXE kurulum: dil seçimi (English, Русский, Türkçe), bileşen kartları, her değişikliğin işlem günlüğü (transaction ID)
- `rollback`, `uninstall`, `recover`, `try` (15 dakikalık deneme modu), imzalı manifest'li otomatik güncelleme (Auto / Notify)
- Explorer değiştirme ayrı seçenek ve **varsayılan kapalı**; Purge asla otomatik değil; VBS/HVCI varsayılan kapalı
- Güvenlik yazılımlarına dokunmaz: Defender/SmartScreen kapatmaz, istisna eklemez, gizli pencere açmaz, veri toplamaz

## Bilinen sınırlar

- Bu derleme VM'de test edilmedi (VM'deki kurulum testleri yeniden adlandırma öncesi derlemeyle yapıldı).
- Kod imzası yok; ARM64 derlemesi yoktur.
- Kurulumdan önce geri dönüş noktası alınması önerilir. Masaüstü açılmazsa: `Ctrl+Alt+Del` → Task Manager →
  Run new task → `explorer.exe` ya da `WinForge Recovery` kısayolu.

## Lisans ve atıf

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`). HuhDept'in WinRust projesi (MIT/Apache-2.0) temel alınmıştır;
değiştirilmiştir. Bu depo bağımsız bir üründür.
