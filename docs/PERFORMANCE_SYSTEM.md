# WinForge Ultimate — Performans Sistemi Tasarımı (M0)

Tarih: 29.12.2026. Kaynak: `docs/CURRENT_PROJECT_AUDIT.md` §3.

## 1. Mevcut motor

`plugins/rtaskmgr-win32/src/app/model/boost/mod.rs` — `Page::Boost` için 12 satır:
Game, Work, MemNow, MemAuto, Calm, Shell, Updaters, Defender, Ntfs, Dns, Background, Vbs.
Game/Work profilleri `boost/profiles.rs:145-185`. Bellek: `mem::purge_standby` (MemNow), `common/src/eco.rs`
bayrak dosyası (MemAuto/Calm). Altı satır `debloat.exe --apply|--undo <grup>` çağırır.

## 2. Talimatın istediği yapı (M6/M7/M18)

### 2.1 Tek motor `perf-core` (yeni kütüphane ya da `common/src/perf/`)

| Öğe | İşlev | Geri alma |
|---|---|---|
| `Measure` | Baseline: boşta CPU (`GetSystemTimes` 2 sn aralık), RAM (`GlobalMemoryStatusEx`), standby (`GetPerformanceInfo` / `NtQuerySystemInformation`), arka plan proses sayısı, disk boşta IO (`IOCTL_DISK_PERFORMANCE`), açılış süresi (`GetTickCount64` – `GetLocaleInfo` değil: kayıttan `HKLM\...\Diagnosis\BootTime` / Event 100), arama süresi (rs-exe ile, yönetici gerekir → "ölçülemedi" yazılır). | — |
| `Profile` | `Default, Gaming, CompetitiveGaming, Work, Development, PowerSaving, Custom`; her biri `Vec<Action>`; kayıt `%ProgramData%\WinForge\profiles.json`; geçiş öncesi mevcut durum `before-<ts>.json`; tek tıkla uygula/geri dön. | `before-*.json` |
| `Trigger` | İsteğe bağlı: oyun süreci başlayınca Gaming (süreç adı listesi), pilde PowerSaving; kapalı varsayılan. | Profil geri dönüşü |
| `Actions` | 9.1–9.15 tek tek: Game Mode (servis durdur, launcher/sync kapat, EcoQoS + idle priority, izleme, oyun kapanınca geri dön), Work Mode (kullanıcı seçtiği uygulamalar), Memory Optimization (tek seferlik + otomatik + minimize önceliği + tüketici listesi + dosya önbelleği uyarısı), Quiet Background, Start/Widgets/Phone Link (IFEO öncesi yedek), Updater Optimization (üçüncü taraf analiz + winget haftalık görev seçeneği), Defender exclusions (ayrı ayrı + kapsam uyarısı), NTFS (sürücü uygunluk, mevcut değer, yedek, doğrulama), DNS/hosts (preset/custom/flush/ad-block + izin listesi), Background Optimization, VBS/HVCI (ayrı onay + yeniden başlatma), Debloat (kategori bazlı + değişiklik önizleme + Undo), Purge (dry-run + öğe seçimi + Advanced + açık onay), Startup Manager (Logon/Boot Tasks, süreler), What's Slow (DPC/interrupt/hung/disk/boot/standby). | Her eylem `JournalEntry` üretir |
| `Compare` | `Measure` önce/sonra; **yüzde uydurulmaz**: ham değer + fark; artırmayan eylem "iyileştirme yok" diye işaretlenir. | — |

### 2.2 Güvenlik kuralları (birebir uygulanacak)

- Defender/SmartScreen/Firewall gizlice kapatılmaz; VBS/HVCI varsayılan kapalı, ayrı manuel onay,
  Windows güvenlik arayüzü atlanmaz.
- Purge asla otomatik; OneDrive/Edge/Outlook/Teams açıkça seçilmedikçe kaldırılmaz; Store/Settings/Start/
  runtime korunur.
- Defender dışlamaları: tam sürücü veya kullanıcı profili eklenmez; tarama kapsamının daralacağı onayda
  yazılı.
- Hiçbir ölçüm "tahmini yüzde" olarak gösterilmez; ölçülemeyen kalem "ölçülemedi" olarak listelenir.

## 3. Arayüz

- Ayrı bir "Performans Merkezi" sayfası (topbar/rtaskmgr içinde Speed sekmesi genişletilir veya yeni
  `perf-center` penceresi). Ana sayfa kartları: CPU, RAM, Disk, GPU, sıcaklık (WMI erişilebilirse, yoksa
  "kullanılamıyor"), arka plan işlem sayısı, başlangıç programları, son açılış süresi, boşta kaynak, aktif
  profil. Her optimizasyon satırı: açıklama, mevcut durum, etkilenen bileşen, geri alma yöntemi, risk.
- Profil seçici + "Apply" + "Revert"; "Measure before/after" düğmesi.

## 4. Durum (M0 sonu)

Yukarıdakiler **tasarımdır**; kodda henüz `perf-core` yoktur. `docs/FINAL_PERFORMANCE_REPORT.md`
gerçekleşenleri, ölçülenleri ve açık kalanları listeler.
