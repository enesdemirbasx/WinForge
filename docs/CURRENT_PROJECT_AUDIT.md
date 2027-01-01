# M0 — Mevcut Proje Denetimi (CURRENT_PROJECT_AUDIT)

Tarih: 29.12.2026. Kaynak: HuhDept/WinRust v0.9.0 (`b2ee254`) + bu depodaki önceki oturum değişiklikleri
(`23a0a2d0`). Yöntem: 3 kod keşif raporu + `src/ui/desk.rs`, `src/ui/layout.rs`, `src/ui/state.rs`,
`src/main.rs` tam okuma. Bu belge **iddia değil kanıttır**: her satırda dosya/yol verilir.

## 1. Depo ve derleme durumu

| Öğe | Durum | Kanıt |
|---|---|---|
| Workspace | Rust edition 2024, MSVC `stable-x86_64-pc-windows-msvc` 1.101.0 | `Cargo.toml`, `target/check-msvc.log` |
| Denetim + test | `check: OK` — **3109 passed / 0 failed / 55 ignored** | `scripts/check.ps1`, `target/check-msvc.log` |
| Release derleme | `build-exit=0`; `target/release/plugin-launcher.exe` 49.667.584 B | `scripts/build-all.ps1`, `target/release/SHA256SUMS.txt` (41/41 OK) |
| Kod satır kuralı | ADR-0001: yeni/değişen `.rs` ≤ 300 satır | `scripts/check-adr-lines.py` |
| Dil | 15 dil (`common/src/i18n.rs`), Türkçe tamam, kısmi RTL (`common/src/rtl.rs`) | `docs/FINAL_PARITY_REPORT.md` |
| Kayıtlar | `work/w0-m0` dalı, son kayıt `23a0a2d0`, çalışma ağacı temiz | `git log`, `git status` |
| Yedek | `target/backup/winforge-pre-ultimate-2026-12-29.bundle` | dosya mevcut |

## 2. Kurulum ve yönetim arayüzü (`src/ui/`)

- **Arayüz teknolojisi**: ham Win32 + GDI/GDI+ (`ui/paint.rs` `paint`, `draw.rs`). Ana pencere
  `src/main.rs:281-309`; tek pencere üç sayfa: 0 seçim, 2 ilerleme, 3 tamamlandı (`state.rs` `PAGE`).
- **Kartlar**: `desk.rs::window(ui, i, l, hot)` her bileşen için ayrı "pencere" kartı çizer; konumlar
  `layout.rs::place(name)` içinde **sabit koordinatlardır** (11 adlandırılmış kart + `topbar` için
  `part_box` geri dönüşü `[0, BAR_T, DESK_W, DESK_H]`). Kart çakışmazlığı testi:
  `tests/installer_desktop.rs` (`every_component_has_a_window`,
  `windows_stay_on_the_desktop_and_apart`).
- **Gruplar**: `main.rs:85-89` `SHELL=0, REPLACE=1, APPS=2, CLEANUP=3`; `Plugin.group` alanı var ama
  `desk.rs`/`layout.rs` **gruplamayı kullanmaz** — kartlar serbest yerleşimlidir. Talimatın istediği 10 grup
  başlığı yoktur.
- **Durum sözcükleri**: `desk.rs::look(i)` — `Installed`, `Applied`, `Will be installed/removed/updated`,
  `Selected`, `Up to date`, `Left as it is`, `Queued`, `Installing…`, `Removing…`, `Failed`
  (`word_color`). Talimatın 12 durumundan **Not installed, Installing, Installed, Update available, Removing,
  Failed** karşılanır; **Running, Stopped, Disabled, Updating, Requires restart** yoktur; `Installed` ile
  `Enabled` ayrımı yoktur (devre dışı bırakma özelliği yoktur).
- **Seçim/eylem mantığı**: `state.rs` (`diff`, `picked`, `ready`, `extras`, `rows`) + `actions.rs`
  (`apply`, `apply_steps`, `start`, `ask`/`close_dialog`). Toplu işlem `apply_steps` bir adım hata verse de
  diğerlerine devam eder (`actions.rs:78-98`), hatalar sonuç sayfasında listelenir. Bağımlılık sırası
  `selection.rs` `plan()` içindedir.
- **Kurulum öncesi kontroller**: yalnız `install/mod.rs:128-134` içindeki `elevated()` ve
  `Checkpoint-Computer` (120 sn, hata yutulur). **Windows sürümü, mimari, disk alanı, sistem koruması,
  çakışan servis/uygulama kontrolü yoktur.**
- **İşlem geçmişi / kalıcı durum**: UI'da yok; yalnız `%ProgramData%\plugin-launcher\install.log`
  (metin günlük). `list`, `--dry-run --json`, tekil `update <ad>`, `autoupdate` yalnız CLI'da (`cli.rs:79-287`).
- **Deneme modu (15 dk)**: `src/install/trial.rs` + `cli.rs try`; GUI'de "Try 15 min" düğmesi (`ID_TRY`,
  `state.rs:14`).
- **Ayarlar paneli**: `ui/wintools_panel.rs` + `wintools_state.rs` (yalnız wintools için alt panel);
  genel bir ayarlar/yardım ekranı yoktur.
- **Güncelleme penceresi**: `src/updater_ui/` ayrı pencere; Auto/Notify modu oradadır, ana pencerede
  kanal (stable/beta) seçimi yoktur.

## 3. Performans ve optimizasyon yüzeyi

- **rtaskmgr-win32 `Speed` sayfası** (`plugins/rtaskmgr-win32/src/app/model/mod.rs:37`, `boost/mod.rs:20-36`):
  12 satır — Game, Work, MemNow, MemAuto, Calm, Shell, Updaters, Defender, Ntfs, Dns, Background, Vbs.
- **Profiller**: yalnız `Game` ve `Work` (`boost/profiles.rs:145-185`); **otomatik oyun algılama ve profil
  tetikleyicisi yoktur**; `%ProgramData%\WinForge\profile.txt` ile geri yükleme.
- **Bellek**: `mem::purge_standby` (MemNow, bayt farkı gösterilir); MemAuto/Calm bayrak dosyası
  (`common/src/eco.rs`).
- **Debloat motoru** (`plugins/rtaskmgr-win32/.../debloat/`): gruplar `base` (telemetri, Recall/Copilot,
  Start reklamları, Edge), `updaters`, `defender`, `ntfs`, `dns`, `background`, `vbs`; dry-run varsayılan,
  `--apply`/`--undo`/`--status`, undo journal `%ProgramData%\winforge-debloat\undo-<grup>.txt`.
- **Purge** (`plugins/.../purge/main.rs`): dry-run varsayılan; `--apply` geri alınamaz; `--onedrive`,
  `--edge`, `--all`, `--ask`. Öğe bazlı GUI seçimi yoktur.
- **Defender dışlamaları**: debloat `defender` grubu (cargo, rustup, npm-cache, pip, pnpm, NuGet, Gradle,
  m2, Steam, Epic + cargo.exe/rustc.exe) ve `rust-settings` Güvenlik sayfasında serbest klasör ekle/kaldır.
  Öğe bazlı ayrı aç/kapa ve "tarama kapsamını daraltır" onayı tutarlı değil.
- **NTFS**: `common/src/tweaks.rs:19-24` (`NtfsDisableLastAccessUpdate=0x80000001`,
  `NtfsDisable8dot3NameCreation=1`), sürücü uygunluk kontrolü ve yeniden başlatma bildirimi yok.
- **DNS/hosts**: presetler `rust-settings/src/net/dns.rs:14-19,142-165`; hosts ~170 alan adı
  (`debloat/catalog.rs:90-122`).
- **VBS/HVCI**: `tweaks.rs:35-40` ve `rust-settings/src/security/defender.rs:126-136`; **rust-settings'te
  onay istemeden uygulanıyor** — talimatın "ayrı manuel onay" şartıyla çelişir.
- **Startup / What's Slow**: `Page::Startup` (`startup/`), `Page::Insights` (`data/hints.rs`).
- **Ölçüm**: önce/sonra baseline ölçümü ve profil karşılaştırması **yoktur**.

## 4. Bileşen envanteri (özet)

| Talimat bileşeni | Depodaki karşılık | Durum |
|---|---|---|
| Topbar, Start, Tray, Quick Settings, Notification, Virtual Desktop, Task View, Window Management | `plugins/topbar` | Var |
| Rust Explorer, rust-explorer-app, Rust Search, Content Search | `plugins/rust-explorer`, `rust-explorer-app`, `rust-search` | Var (içerik araması kısmi) |
| Rust Task Manager, Startup, Disk Usage, What's Slow | `rtaskmgr-win32`, `rs-du`, `Page::Startup`, `Page::Insights` | Var |
| Services Manager | `rtaskmgr-win32` Services sekmesi + `rust-settings` + `rtaskmgr --services` ayrı ekranı (topbar menüsü) | Tamamlandı, canlı sistem testi eksik |
| WinTools (Notepad, Calculator, Regedit, Events, Devices, Disks, Player) | `plugins/wintools` | Var |
| Disk Cleaner, Disk Management | `wintools` + `wiztree` | Kısmi |
| Media Player, Notification Popups, PhotoView, WinForge Disk, Shortcut Manager | `wintools`, `notify_ui`, `photoview`, `wiztree`, `rust-shortcuts` | Var |
| Wallpaper Manager, Live Wallpapers, Wallpaper Engine video | `rust-settings/wall`, `common/src/live_wallpaper.rs`, `rs-wallpaper` | Kısmi (abonelik yok) |
| Mod Store | `common/src/store`, `mods_rt` | Var |
| Spotify Widget/Lyrics | `view-bar-spotify`, `rusty-lyrics` | Var |
| Ajan durum kartı (harici araç hook'u) | `topbar` island | Kaldırıldı |
| Antigravity | — | Yok |
| Desktop Fences, Fencing, Desktop Tiling | `rust-explorer/fences`, `topbar/tiler` | Var (sheet/folder mirrors kısmi) |
| Dynamic Island, Oxid Dock | `topbar/src/island`, `desk/dock` | Var |
| Temalar 14 stil | `common/src/style/mod.rs:66` (Normal, Terminal, Dock, Tiling, Road, Ruby, Win98, Win7, Win7Dark, Win11Light, Win11Dark, Mac, Sakura, Lagoon) | Caelestia yok; 14/15+ |
| Settings 18 sayfa | `plugins/rust-settings/src/state.rs` `PAGE_KEYS` | Var |
| Ekran görüntüsü/ kayıt | `topbar/src/shot`, `clip`, `rec` | Var |
| Dil 15 | `common/src/i18n.rs` | Var |

## 5. Talimatın istediği ama mevcut projede olmayanlar (boşluk listesi)

1. 10 gruplu kart düzeni ve 12 durum (Running/Stopped/Disabled/Updating/Requires restart, Installed ≠ Enabled).
2. Kurulum öncesi sistem/gereksinim/çakışma kontrolleri ve değişikliklerin önceden gösterildiği bir panel.
3. Kalıcı işlem geçmişi + transaction ID + GUI'den erişilen günlük/geri alma paneli.
4. Kurulum sonrası aynı arayüzden **yönetim** (enable/disable, başlat/durdur, kaldırma).
5. Güncelleme: modül bazlı güncelleme, geçmiş, kanal seçimi (Developer), metered uyarısı, GUI'den otomatik
   güncelleme aç/kapa.
6. Performans: 9.3–9.15 kalemlerinin ayrı GUI kontrolleri, Memory/Quiet Background izleme listesi,
   Updater analizi (winget görevi), NTFS sürücü kontrolü + rollback, VBS/HVCI ayrı onay, debloat
   kategori bazlı aç/kapa + değişiklik önizlemesi, purge öğe bazlı seçim + Advanced bölümü, Startup
   Manager gelişmiş bilgiler (Logon/Boot Tasks, üçüncü taraf servisler, başlatılma süresi), What's Slow
   genişletmesi (DPC, interrupt, hung window, disk yavaşlığı, standby).
7. Profil sayısı (7 hazır + Custom) ve tek tıkla geçiş + isteğe bağlı otomatik tetikleyici.
8. Önce/sonra gerçek ölçüm ve baseline (M18).
9. ~~Antigravity entegrasyonu~~ (Desteklenmiyor: belgelenmiş arayüz yok), ~~Caelestia tema~~,
   ~~Explorer'da etiketler (dosya bazlı)~~, ~~Wallpaper Engine video aboneliği~~,
   ~~Services Manager bağımsız ekranı~~ (`rtaskmgr --services`, topbar menüsünde "Hizmetler"),
   ~~Disk Cleaner bağımsız ekranı~~ (`rs-du --clean --gui`) — hepsi tamamlandı; canlı VM testi M19'da.

## 6. Sonuç

Mevcut proje derlenir ve testleri geçer; kurulum GUI'si çalışır bir "seçilen kartları kur/kaldır" akışıdır.
Ancak talimatın M1–M18 kapsamındaki **yönetim paneli, 12 durum, kalıcı geçmiş/transaction, kurulum öncesi
kontroller, performans merkezi (ayrık kontroller + profiller + ölçüm), debloat/purge ayrıntılı GUI ve
güncelleme yönetimi** henüz yoktur. Bu boşluklar `docs/FINAL_IMPLEMENTATION_PLAN.md` ile sıraya kondu.
