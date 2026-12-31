# WinForge Ultimate — Özellik Karşılaştırması (M0)

Tarih: 29.12.2026. Sütunlar: **WinForge v0.9.0** (orijinal üst akış, `b2ee254`) · **Bu depo (Ultimate
öncesi)** (`23a0a2d0`) · **Talimatın istediği (M0–M21)**. Kanıtlar `docs/CURRENT_PROJECT_AUDIT.md` ve
`docs/FINAL_PARITY_REPORT.md` içindedir. "Var" = kod + otomatik test; "E2E yok" = canlı Windows'ta
uçtan uca doğrulanmadı.

| # | Alan | WinForge v0.9.0 | Bu depo (Ultimate öncesi) | Talimat |
|---|---|---|---|---|
| 1 | Kurulum GUI | Ham Win32 sekmeli/gruplu pencere | 11 pencere-kartı, 3 sayfa, tek pencere | 10 grup başlıklı kartlar, 12 durum, toplu işlem, geçmiş, ön kontrol, yönetim |
| 2 | Bileşen yönetimi | Kur/kaldır | Kur/kaldır (+ Reconfigure wintools) | Ayrıca Starting/Stopped/Enabled/Disabled, başlat/durdur, güncelleme |
| 3 | Deneme modu | 15 dk `try` | Var (`trial.rs`) | Kalıcı iz yok, çökme kurtarma, erken bitirme |
| 4 | Güncelleme | İmzalı manifest, Auto/Notify | Var; kanal yok, modül bazlı yok | Update All/Selected, modül bazlı, geçmiş, kanal, metered, sürüm düşürme koruması |
| 5 | Kurulum öncesi kontrol | Yönetici + geri yükleme noktası | Yönetici + `Checkpoint-Computer` | Windows sürümü, mimari, disk, koruma, çakışma, değişiklik önizleme |
| 6 | İşlem günlüğü | `install.log` | `install.log` | Transaction ID, öncesi durum, rollback günlüğü, GUI görüntüleme |
| 7 | Performans | rtaskmgr Speed 12 satır | Var | 9.1–9.15 ayrık kontroller, 7 profil + Custom, otomatik tetikleyici, baseline ölçüm |
| 8 | Debloat | 7 grup | 7 grup (dry-run) | Kategori bazlı aç/kapa, değişiklik listesi, Undo (var), Base grubu GUI'den |
| 9 | Purge | dry-run + `--apply` | Var | Öğe bazlı seçim, Advanced bölümü, açık onay, asla otomatik değil |
| 10 | VBS/HVCI | Var | rust-settings'te onaysız | Varsayılan kapalı, ayrı manuel onay, yeniden başlatma bildirimi |
| 11 | Defender dışlamaları | Var | Grup halinde + serbest klasör | Her biri ayrı aç/kapa, kapsam uyarısı |
| 12 | NTFS / DNS / Background | Var | Var; sürücü kontrolü yok | Sürücü uygunluk, yedek, doğrulama, rollback |
| 13 | Startup Manager | Var (kısmi) | Var | Logon/Boot Tasks, üçüncü taraf servisler, süreler, boot perf event |
| 14 | What's Slow | Var (kısmi) | Var | DPC, interrupt, hung window, yavaş disk, standby |
| 15 | Topbar/Start/ekran görüntüsü/kayıt | Var | Var | Annotation/mosaic, çoklu monitör — var |
| 16 | Explorer | Var | Var; etiket kısmi | Dosya etiketleri, tüm arşivler, önizleme — kısmi |
| 17 | Arama / Mod Store | Var | Var; içerik araması kısmi | Tamamı |
| 18 | Task Manager / Settings | Var | 7+4 sekme / 18 sayfa | Tamamı |
| 19 | WinTools | Var | Var | Disk Cleaner / Services ayrı ekran |
| 20 | Temalar | 14 stil | 14 stil | 15+ (Caelestia dahil), özel tema içe/dışa aktarma |
| 21 | Masaüstü ek özellikler | Fences, tiling, wallpaper var | Kısmi | Antigravity, video wallpaper aboneliği, sheet/mirror |
| 22 | Dil | 14 dil | 15 dil + kısmi RTL | 15 dil, hardcoded yok |
| 23 | Güvenlik | Defender/SmartScreen kapatılmaz | Aynı | Aynı + hiçbir gizli yöntem |
| 24 | Tek EXE yükleyici | `plugin-launcher.exe` payload gömülü | Var (49,7 MB) | "WinForge Ultimate Installer.exe" + yönetim paneli |
| 25 | Dokümantasyon | README çok dilli | `docs/*` Türkçe | 6 M0 + 6 final raporu |

## Sonuç

Orijinale göre bu depo **eşdeğer veya üstündür** (15 dil, 18 ayar sayfası, RTL kısmi). Talimatın
"Ultimate" kapsamı ise **ek yönetim, performans ve raporlama katmanı** ister; bunlar M1, M3, M4, M6, M7,
M16, M18 altında yapılacaktır. Bu belge uygulama tamamlandıkça `docs/FINAL_FEATURE_PARITY.md` ile
güncellenir; **tamamlanmayan özellik tamamlandı sayılmaz**.
