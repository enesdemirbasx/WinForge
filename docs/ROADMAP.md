# Milestone Yol Haritası (ROADMAP)

Talimatın M0–M15 planı, bu depodaki karşılıkları ve dürüst durumları.
Durumlar: ✅ tamamlandı · 🟡 sürüyor · ⬜ başlanmadı.

## Özet tablo

| M | Modül | Görev | Bağımlılıklar | Sistem entegrasyonu | Arayüz | Güvenlik | Test | Durum |
|---|---|---|---|---|---|---|---|---|
| M0 | Keşif | Depo analizi, 6 belge | Klon, rustup | Değişiklik yok | — | Statik denetim | — | ✅ |
| M1 | Mimari/altyapı | Araç zinciri, ilk derleme, `check.ps1`, bağımlılık envanteri (`cargo tree`) | M0 | Yok | — | Lisans denetimi | clippy + birim testler | 🟡 |
| M2 | Kurulum/yönetim | Installer, seçim, sıra, journal, rollback, `try` modu, imzalı güncelleme | M1 | Registry/servis/görev/kabuk (journal) | Kurulum masası | Yönetici, `--yes`, dry-run | kök 22 hedef (146 passed) + node 34 | 🟡 |
| M3 | topbar / kabuk | Çubuk, Start, tepsi, önizleme, çoklu monitör, ekran yakalama/kayıt | M1 | Görev çubuğu gizleme, reshell kısayolları | GDI/GDI+/D2D, rust-glass | `trust_env`, `--restore` | topbar 1030+12+19 passed / 20 ignored | 🟡 |
| M4 | rust-explorer | Dosya yöneticisi, masaüstü, sekmeler, arşivler (ZIP/7z/TAR/RAR), Fences, kopyalama iptali | M3 (kabuk modu için) | Klasör işleyici / kabuk (opt-in) | Win32 GDI | Yedek/geri dönüş mekanizmaları | explorer 601 passed / 6 ignored | 🟡 |
| M5 | rust-search | MFT/USN, ReFS yürüyüşü, içerik arama, mod sandbox | M1 | Zamanlanmış görev, WSearch | Ayrı pencere + pipe | Mod izinleri, imzalı mod listesi | rust-search 54+96+1 passed, 6 ignored | 🟡 |
| M6 | rtaskmgr-win32 | 7 sekme (+4 ek), Speed profilleri, `rs-du`, `debloat` | M1 | IFEO Debugger | Win32 | crash.log, gerçek Taskmgr geri dönüşü | rtaskmgr 205 passed / 2 ignored (M1) | 🟡 |
| M7 | rust-settings | 18 bölüm (Sistem ve Gizlilik eklendi) | M1 | Win+I, `ms-settings:` | GDI/GDI+ (macOS görünümü) | Belgesiz çağrı envanteri | rust-settings 238 passed / 7 ignored; ekran görüntüsü `target/shots/settings-latest.png` | 🟡 (18/18 bölüm; belgesiz çağrı envanteri açık) |
| M8 | Ek araçlar | wiztree, photoview, wintools, rust-shortcuts, mod mağazası, Wallpaper Engine, terminal teması, Spotify (Fences rust-explorer içinde, M4'te) | M1 | Kısayol, "Birlikte aç", kayıt yönlendirme | Win32 | `purge`/`debloat` açık onay | birim testler (wiztree 12, photoview 41, wintools 116, rust-shortcuts 10, view-bar-spotify 8, rusty-lyrics 42+2 ignored, rs-wallpaper 1) | 🟡 |
| M9 | Temalar | 13 görünümün doğrulanması (kodda 14 stil) | M3+ | `style.txt` | tümü | — | `winforge-common` stil testleri | 🟡 |
| M10 | Diller | 15/15 dil (`pl` eklendi), Türkçe eksiksizlik (55 bilinçli atlama), **RTL kısmi** (`WS_EX_LAYOUTRTL`, topbar D2D hariç), fallback | M1 | `lang.txt` | tümü | — | `check-zh-tw.py` 0 hata, `pl` taraması 0 eksik, `rtl.rs` testleri, toplu testler | 🟡 |
| M11 | Görsel/etkileşimsel eşdeğerlik | Yer tutucu yok, ekran görüntüsü kıyası | M3–M9 | — | — | — | ekran görüntüleri (`target/shots/`, 18 PNG) | 🟡 |
| M12 | Windows entegrasyonu ve geri alma | Tüm değişikliklerin denetimi ve geri yükleme testi | M2–M8 | Registry/IFEO/Tasks/Services/Shell/ilişkiler/kısayollar | — | Journal tamlığı | VM'de E2E (VM yok) | 🟡 |
| M13 | Test ve kalite | 20 zorunlu test başlığı, ağ/komut envanteri | M1–M8 | — | — | Güvenlik taraması | `docs/TEST_MATRIX.md` (birim/entegrasyon/E2E ayrımı; E2E VM yok) | 🟡 |
| M14 | Performans | Ölçüm, README iddialarının doğrulanması | M11 | — | — | — | `scripts/bench-m14.ps1` + `docs/PERFORMANCE.md` (pencere uygulamaları + kopya tabanı ölçüldü; `rs.exe` araması yönetici yok, GUI/GPU/pencere çizimi ⬜) | 🟡 |
| M15 | Dağıtım | Release derleme, SHA-256 manifesti, doküman, `FINAL_PARITY_REPORT.md` | hepsi | — | — | İmzasız uyarı açık | `build-all.ps1` build-exit=0; `target/release/SHA256SUMS.txt` (41 satır); `FINAL_PARITY_REPORT.md` (SON KARAR: KISMEN TAMAMLANDI) | 🟡 |

## M1 durum kaydı (29.12.2026)

Araç zinciri: MSVC hedefi Windows SDK'sı olmadan bağlanamadığı için (aşağıya bak), M1 doğrulaması geçici
olarak `stable-x86_64-pc-windows-gnu` host toolchain + WinLibs MinGW-w64 UCRT gcc 16.2.0 ile yapıldı
(`rustup override` depo için gnu host seçer; `.cargo/config.toml` değişmedi).

- ✅ **ADR-0001**: `python -X utf8 scripts\check-adr-lines.py` → exit 0, 0 dosya sınır üstünde.
  Not: `plugins/photoview/src/wndproc.rs` ve `plugins/rust-explorer/src/sh/clip.rs` artık ≤300 satır;
  `GRANDFATHERED` listesinden çıkarılmaları önerilir (dokunulmadı).
- ✅ **Lisans envanteri**: `docs/DEPENDENCIES.md` §4 (workspace 289 satır, rust-search 104 satır; GPL yok).
- ✅ **clippy (uyarılar hata)**:
  - `cargo clippy --locked --workspace --exclude plugin-launcher --all-targets -- -D warnings` → exit 0.
    Kök `plugin-launcher` build.rs `payload\*.exe` ister (bkz. aşağıda); payload oluşmadan kök clippy çalışmaz.
  - `plugins/rust-search`: clippy exit 0.
  - `view-bar-spotify`'de 2 clippy hatası düzeltildi: `plugins/view-bar-spotify/src/customize.rs:401` ve
    `plugins/view-bar-spotify/src/scene.rs:680` → `then(|| …)` yerine `then_some(…)`
    (`clippy::unnecessary_lazy_evaluations`). **Bu iki satır upstream koda yapılmış tek kaynak değişikliğidir;
    commit edilmedi.**
- ✅ **Birim testler (gnu, geçici)** — `cargo test --locked --workspace` (kök hariç), 0 failed.
  `topbar` build.rs'i `CARGO_CFG_TARGET_ENV == msvc` koşulu koyduğu için gnu'da zaten derleniyordu;
  `rust-settings`, `wintools`, `view-bar-spotify` için depo dışı geçici bir linker sarmalayıcısı
  (`C:\Users\enesd\Projeler\_araclar\gnu-linker\gcc_wrap.cmd`) rustc'nin `@response` dosyasını açıp
  MSVC'ye özel `/DELAYLOAD`, `/MANIFEST*`, `/IGNORE`, `delayimp.lib` argümanlarını süzüp gcc'yi çağırıyor:

  | Paket | Sonuç |
  |---|---|
  | debloat | 21 passed |
  | oxid-settings | 6 passed |
  | photoview | 41 passed |
  | purge | 6 passed |
  | reshell | 9 passed |
  | rs-du | 24 passed |
  | rs-shell | 32 passed, 1 ignored |
  | rs-wallpaper | 1 passed |
  | rtaskmgr-win32 | 205 passed, 2 ignored |
  | rust-settings | 236 passed, 7 ignored |
  | topbar | 1030 passed, 20 ignored + 12 passed + 19 passed (üç test hedefi) |
  | view-bar-spotify | 8 passed |
  | wintools | 116 passed |
  | rust-explorer | 601 passed, 6 ignored |
  | rust-shortcuts | 10 passed |
  | rusty-lyrics | 42 passed, 2 ignored |
  | winforge-common | 356 passed, 5 ignored + dil testleri (ar/uk/zh_tw …) 1 passed, 1 ignored |
  | winforge-picker | 6 + 6 passed, 1 ignored; desktop.rs 1 ignored |
  | winforge-sign | test yok |
  | wiztree | 12 passed |
  | `plugins/rust-search` (ayrı proje) | 54 passed/5 ignored + 96 passed/1 ignored + 1 doctest |

- ⚠️ **Gnu'da koşulsuz MSVC bayrağı gönderen 3 paket** (depo değiştirilmedi, sarmalayıcıyla geçildi):
  `rust-settings` (`/DELAYLOAD:*.dll`, `/IGNORE:4199`, `delayimp.lib`), `wintools` (`/DELAYLOAD:*.dll`,
  `delayimp.lib`), `view-bar-spotify` (`/MANIFEST:EMBED`, `/MANIFESTINPUT:app.manifest`).
  MSVC'ye özel olmayan bir yolda bu bayraklar anlamsız; upstream'e gnu koşulu (`topbar/build.rs` gibi
  `CARGO_CFG_TARGET_ENV == msvc`) eklenebilir ama kapsam dışı bırakıldı.
- ⚠️ **rtaskmgr gnu link hatası (çözüldü, depo dışı geçici çözüm)**: MinGW'nin `libdxgi.a` import kütüphanesi
  `D3DKMTCloseAdapter` / `D3DKMTQueryAdapterInfo` sembollerini `dxgi.dll`'e bağlıyor; oysa bu semboller
  `gdi32.dll`'de (depo kodu doğru: `gpu.rs` `#[link(name = "gdi32")]` kullanıyor). Test exe'si
  `0xc0000139 STATUS_ENTRYPOINT_NOT_FOUND` ile düşüyordu. `dxgi.dll`'in gerçek export listesinden `dlltool`
  ile temiz bir `libdxgi.a` üretildi (`C:\Users\enesd\Projeler\_araclar\gnu-libfix\`) ve `-L native=…` ile
  testler geçti.
- ✅ **Derleme (gnu, geçici)** — `scripts\build-plugins.ps1` exit 0: `payload\` 19 exe (~47 MB).
  `scripts\build-all.ps1` exit 0: `target\release\plugin-launcher.exe` (50,9 MB, PE32+ GUI x86-64, 19 eklenti gömülü).
  Açık nokta: gnu ld `warning: linker stderr: ... ld.exe: .rsrc merge failure: multiple non-default manifests`;
  exe içinde `requireAdministrator` manifesti bulunuyor. MSVC hedefiyle uyarının kalmadığı doğrulanacak.
- ✅ **Kök testler (gnu)** — `cargo test --locked` (kök): 22 hedef (21 `[[test]]` + `tests\update_engine.rs`),
  146 passed, 1 ignored (`install-task`), 0 failed, exit 0.
- ✅ **Toplu doğrulama (gnu)** — `cargo clippy --locked --workspace --all-targets -j 2 -- -D warnings` exit 0
  (plugin-launcher dahil); `cargo test --locked --workspace -j 2` exit 0 (54 sonuç satırı, 2954 passed, 0 failed,
  49 ignored); `plugins/rust-search`: clippy exit 0, test exit 0 (54 + 96 + 1 passed, 6 ignored).
- ⚠️ **`scripts\check.ps1` tam çalıştırması** arka planda sistemin düşük bellek korumasıyla kesildi (clippy
  aşamasında, komut hatası değil); içindeki tüm komutlar ayrı ayrı `-j 2` ile exit 0 verdi. Betik tek parça halinde
  yeniden koşturulmadı.
- ⬜ **Kalan**: MSVC hedefiyle gerçek `build-all.ps1` (gnu ld manifest uyarısının MSVC'de olmadığının doğrulanması
  dahil) ve `check.ps1` tam çalıştırma (MSVC); ARM64.

## M2 durum kaydı (29.12.2026)

Kaynak: `src/main.rs` (12 eklentilik `PLUGINS` tablosu: 8 `bulk` — `rust-search`, `rtaskmgr-win32`, `topbar`,
`rust-explorer`, `wiztree`, `photoview`, `rust-settings`, `rust-shortcuts`; 4 kapsam dışı — `rust-explorer-app`,
`wintools`, `debloat`, `purge`), `src/cli.rs`, `src/cli/*`, `src/selection.rs`, `src/install/*` (17 dosya + `explorer/` 8 +
`tools/` 3), `src/update/*` (12 dosya), `src/notify_ui/*`, `src/updater_ui/*`, `src/ui/*`.

| Talimat §4 maddesi | Depodaki karşılık | Doğrulama |
|---|---|---|
| Tek installer, gömülü bileşenler | Tek `plugin-launcher.exe`; 19 exe `PAYLOAD` (`build.rs` + `payload.txt`); `app.manifest` `requireAdministrator` | ✅ `build-all.ps1` exit 0, 19 eklenti gömülü (`grep -a` ile exe içinde 21 `asInvoker` + 1 `requireAdministrator`) |
| Bileşen seçimi | GUI onay kutuları (`ui/`), CLI `install <ad>...\|all`, `--wintools <liste>` (`cli/wintools.rs`), `uninstall`, `update`, `list`; `selection.rs` `preselected`/`selected_by_default`/`plan`/`drag` | ✅ kök testler: `cli_list` 2, `cli_wintools` 2, `install_preview` 2, `install_selection` 9, `ui_wintools_state` 4 |
| Bağımlılık sırası | `selection.rs::install_order` tablo sırası (girdi sırasından bağımsız), `plan` ters sırada kaldırır, `linked` (rust-explorer ↔ topbar), `cli.rs` `uninstall` bağımlıyı önce kaldırmayı zorunlu kılar | ✅ `install_selection` testleri (sıra, ters kaldırma, bağlantı, geri alma hafızası) |
| `--yes` / güvenlik onayı | `--yes` yoksa yalnız uyarı yazdırır, değişiklik yapmaz; `bulk=false` (debloat/purge/wintools/rust-explorer-app) asla `all`'a girmez; `update_all` yalnız `bulk` kurulu bileşenleri günceller | ✅ `cli.rs` kodu; `update_all_skips_non_bulk_extras_and_single_extra_needs_yes`, `explicit_cleanup_updates_never_apply_cleanup`; `--yes` E2E canlıda koşulmadı |
| Dry-run / önizleme | `install ... --dry-run --json`: salt okunur JSON önizleme (`cli/preview.rs`); `--dry-run` veya `--json` tek başına geçersizse komut kuruluma düşmez (`PreviewError::Usage`, çıkış 2) | ✅ `install_preview` 2 test; ikili doğrudan çalıştırılmadı (yönetici değil → UAC açardı) |
| Journal / rollback | `install/journal.rs` (`Journal::set_reg`, `set_svc`, `give_back`, `undo`) + `common/src/journal.rs` + `journal/ops.rs`: her değişiklikten önce eski değer Program Files altındaki `WinForge\journal\<eklenti>.txt`'e yazılır; kurulum hatası → `install_plugin` otomatik `uninst()`; `rollback --yes` tüm eklentileri ters tablo sırasıyla kaldırır; `leftovers` kalan artıkları da kaldırılabilir sayar; geri yükleme noktası denemesi (`soft`) | ✅ `install_journal` 10, `install_sid` 12, `install_shell` 3, `explorer_folder_backups` 8, `explorer_guests` 2, `explorer_service_settings` 15, `explorer_service_state` 13, `installer_desktop` 2, `install_task` 3 (1 ignored), `install_lyrics` 5, `install_put` 3 |
| 15 dk `try` modu | `install/trial.rs`: `try [dakika]`, varsayılan **15**, 1..=120; `with_payload` geçici klasörden (Program Files altında) `topbar.exe` çalışır, hiçbir görev/kayıt/servis bırakmaz; süre dolunca veya kullanıcı bitirince `taskkill` + `topbar --restore`; deneme sırasında topbar kurulduysa dokunmaz; kaçak Enter/Esc çıkışı engellenir (`MB_DEFBUTTON2`) | ✅ kod incelemesi (`minutes`: `None => 15`); birim testi yok; canlıda koşulmadı |
| İmzalı manifest'li otomatik güncelleme | `update/manifest.rs`: `verify` **önce Ed25519 imzası** (`update-key.pub`, 32 bayt açık anahtar gömülü; özel anahtar depoda yok), sonra içerik; ad güvenliği (`safe_name`), SHA-256; `engine.rs` yalnız hash'i farklı exe'leri indirir (`fetch_manifest` → `verify` → dosya başına `needs_update`); `BASE = https://github.com/HuhDept/WinRust/releases` (resmî depo); SYSTEM zamanlanmış görev `WinForge-update` `autoupdate watch` **saatlik** (dakika PC'ye göre rastgele); `AutoUpdate` kayıt değeri ≠ 0 ise açık (varsayılan açık), `AutoUpdateNotifyOnly` yalnız bildirir; manuel güncellemede `approved` sürüm eşleşmesi (`check_release`); çalışan exe `.exe.old` olarak yeniden adlandırılır; `--notify`, `--apply-uri`, `--updater` bildirim/PH güncelleyici | ✅ `update_manifest` 8, `update_engine` 27 (Ed25519 `FakeTransport` saldırıları, değişen bayt/yanlış anahtar/tehlikeli ad reddi), `update_stage2` 4, `update_swap` 10, `update_schedule` 1; `notify_ui`/`updater_ui` ayrı birim testi yok |

- ✅ **Kök testler (gnu)** — `cargo test --locked` 22 hedef: 146 passed, 1 ignored (`install-task`), 0 failed (M1 kaydında ayrıntı).
- ✅ **`tests/moderation/*.mjs` (node v22.23.4)** — `node --test tests/moderation/*.test.mjs`: **34 passed, 0 failed**
  (`analyzer`, `deobfuscator`, `github-moderator`, `normalizer`, `winforge`). `scripts/check.ps1` bu testleri çalıştırmıyor.
- ⚠️ **Canlı E2E yok** (yönetici değil, VM yok; kurulum/kaldırma/rollback/try canlı sistemde koşulmadı, UAC açmamak için
  `plugin-launcher.exe` hiç çalıştırılmadı). `install/uninstall/update/rollback/try` uçtan uca M12'de VM'de doğrulanacak.
- ⚠️ **`try` modunun süre testi yok** (yalnız kod incelemesiyle 15 dk varsayılanı doğrulandı).

## M3 durum kaydı (29.12.2026, sürüyor)

Kaynak: `plugins/topbar/src/` (yüzlerce dosya; `main.rs`, `startup.rs`, `second/monitors.rs`, `system_theme.rs`,
`taskbar.rs`, `swipes.rs`, `bar_proc.rs`, `popups/`, `start/`, `tray/`, `preview*`, `rec.rs`, `clip/`, `pins/`,
`options/`, `appmenu/`, `quick/`, `power/`, `notif.rs`, `lunar.rs`, `geometry.rs`, `placement/`, …) + `vendor/rust-glass`.

| Talimat §5 maddesi | Depodaki karşılık | Doğrulama |
|---|---|---|
| Çubuk / Start / tepsi / önizleme / çoklu monitör | `startup.rs` modları (`--restore`, `--shot`, `--clip`, `--preview`), `popups/`, `appmenu/`, `second/monitors.rs` (şerit rezervasyonu, `--restore` öldürülmüş çubuk için de), `geometry.rs`, `placement/` | ✅ birim testler: `topbar` 1030 passed / 20 ignored + 12 + 19 (üç test hedefi), clippy exit 0, `build-plugins.ps1` exit 0 |
| Sistem görev çubuğunu gizleme / geri yükleme | `system_theme.rs` (kullanıcının önceki `SystemUsesLightTheme` değerini yedekler, çıkışta/`--restore`'da döndürür), `taskbar.rs` (`--restore` kullanıcının kendi modunu geri koyar), `swipes.rs` kurtarma | ✅ kod incelemesi; canlı gizleme/geri yükleme yönetici + VM gerektirir → M12 |
| Ortam güvenilirliği (`trust_env`) | `common/src/launch.rs` `trust_env` topbar başlangıcında çağrılır | ✅ kod incelemesi (`main.rs:221`) |
| Ekran yakalama / kayıt | `--shot`, `--clip`, `rec.rs`, `clip/`; betikler `scripts/shot-window.ps1`, `shot-all.ps1` | ⚠️ GUI ekran görüntüsü kıyası M11'de; `shot-*.ps1` bu oturumda çalıştırılmadı |
| Çoklu monitör / DPI | `second/monitors.rs`, `geometry.rs`, `fit.rs`, `arrange.rs`, `alt_order.rs` | ✅ birim testler; çoklu monitör E2E donanım/VM ister |

- ⬜ **Açık**: GUI E2E (gerçek masaüstünde çubuk görsel doğrulaması, görev çubuğu geri yükleme, çoklu monitör) ve
  `scripts/shot-*.ps1` çalıştırması yapılmadı (yönetici + canlı sistem değişikliği; VM yok). M11/M12'de.

## M4 durum kaydı (29.12.2026, sürüyor)

Kaynak: `plugins/rust-explorer/src/` — **222 dosya, 47 430 satır**: `listing/`, `navigate/`, `jobs/` (`copy.rs`,
`delete.rs`, `archive.rs`, `tar_rar.rs`, `walk.rs`, `volume.rs`), `zipx/`, `fences/` (19 dosya: `layout.rs`, `drag.rs`,
`persist.rs`, `merging.rs`, `ole_drop.rs`, …), `desk/`, `desktop/`, `sh/` (`fileop.rs`, `clip.rs`, `menu.rs`, …),
`undo/`, `actions/`, `menu/`/`menus/`, `details/`, `preview.rs`, `thumbq.rs`, `icons_only.rs`, `compact.rs`,
`viewmode.rs`, `undo/`, `progress/`, `recycle/`, `share/`, `checksum.rs`, `batch_rename/`, `appchooser/`, `openwith.rs`,
`placements`/`places.rs`, `pins.rs`, `jump_list.rs`, `wall.rs`, `slideshow.rs`, `task_dialog.rs`, `command-line`
`classic.rs` / `everything.rs` / `exact.rs`.

| Talimat §6 maddesi | Depodaki karşılık | Doğrulama |
|---|---|---|
| Dosya yöneticisi (gezinme, görünüm, kopyala/taşı/sil, geri al) | `listing/`, `navigate/`, `ui/`, `viewmode.rs`, `icons_only.rs`, `compact.rs`, `details/`, `jobs/copy.rs`, `jobs/delete.rs`, `recycle/`, `undo/`, `progress/`, `actions/` | ✅ `cargo test -p rust-explorer`: **601 passed, 6 ignored** (M1), clippy exit 0 |
| Masaüstü | `desk/`, `desk_icons.rs`, `desk_arrow.rs`, `desk_metrics.rs`, `desk_thumbs.rs`, `desk_alpha/`, `desktop/` | ✅ birim testler (601 içinde); GUI E2E yok |
| Sekmeler | `navigate/` (`mod.rs`, `closed.rs`), `listing/`, `sh/tab_drop.rs`, `state.rs` | ✅ kod incelemesi + birim testler |
| Arşivler (ZIP/7z/TAR/RAR) | `zipx/` (kendi ZIP), `jobs/archive.rs`, `jobs/tar_rar.rs`; bağımlılıklar `sevenz-rust2 0.25.0` (util/ppmd/bzip2/deflate), bağımsız ZIP karşılaştırma testleri (`Cargo.toml` yorumu) | ✅ `tar_rar_tests`, arşiv testleri 601 içinde; RAR'ın hangi alt kümeyi (okuma/açma) desteklediği M4 ayrıntı denetiminde listelenecek |
| Fences (masaüstü çitleri) | `fences/` 19 dosya (düzen, sürükle-bırak, kalıcılık, birleştirme, OLE drop, yeniden adlandırma, testler) | ✅ `fences/tests.rs` + 601; görsel doğrulama M11 |
| Kopyalama iptali + veri kaybı önleme | `jobs/copy.rs`: iptal → hedefte oluşturulan kopyaların geri alınması (`rollback`), taşımada son silme aşamasında iptal → taşınmış öğeler kayıtta; `jobs/under.rs`, `copy_conflicts.rs`, `ask_delete.rs` | ✅ kod incelemesi + birim testler |

- ⬜ **Açık**: gerçek masaüstünde GUI E2E (sekmeler, Fences, arşiv açma, büyük kopyalama iptali) ve `--desktop` /
  kabuk değiştirme modu canlıda koşulmadı (yönetici + VM). M11/M12'de.

## M5 durum kaydı (29.12.2026, sürüyor)

Kaynak: `plugins/rust-search/src/` — **51 dosya, 12 976 satır** (ayrı Cargo projesi, paket adı `rs`, `panic="unwind"`,
`lto="thin"`, `strip=true`): `ntfs.rs`, `index/`+`index.rs`, `search.rs`, `quick.rs`, `recent.rs`, `watch.rs`, `refs/`,
`regsweep.rs`, `issue_win.rs`, `links.rs`, `mods_rt/`+`mods_rt.rs` (Rhai 1.27 `no_module`/`no_custom_syntax` kum
havuzu, `dispatch.rs`), `script/`+`script.rs`+`script_host.rs` (`--check` yükleyicisi, `NullHost`), `signed.rs`
(Ed25519 imzalı mod listesi), `store_win/`, `install.rs`, `apps_win.rs`, `store_win.rs`, `bin/rs-launcher/`, `bin/` (rs.exe?).

| Talimat §7 maddesi | Depodaki karşılık | Doğrulama |
|---|---|---|
| MFT/USN dizinleme | `ntfs.rs`, `index/`, `watch.rs`, `search.rs` | ✅ `plugins/rust-search`: `cargo clippy --locked --all-targets -j 2 -- -D warnings` exit 0; `cargo test --locked -j 2` exit 0: **54 passed / 5 ignored + 96 passed / 1 ignored + 1 doctest** |
| ReFS yürüyüşü / hızlı arama | `quick.rs`, `search.rs`, `index/` | ✅ birim testler içinde (ReFS kod yolu ayrıntısı M5 ayrıntı denetiminde) |
| İçerik arama | `search.rs` (depoda `quick.rs`/`search.rs`); içerik mi ad mı ayrımı M5 ayrıntı denetiminde | ⚠️ ayrıntı listelenecek |
| Mod kum havuzu | `mods_rt/` (Rhai, modül yükleme/custom syntax kapalı), `script_host.rs` `NullHost`; mağaza yüklemeden önce `script.rs` `--check` yükler | ✅ birim testler; `rs-launcher --check <file.rhai>` ikilisiyle canlı koşulmadı |
| İmzalı mod listesi | `signed.rs` (`ed25519-dalek 3.0.0`), `store_win/`; `scripts/sign-mods.ps1`, `check-store-manifest.py` | ✅ `test_check_store_manifest.py` bu oturumda koşulmadı (M5'te); `sign-mods.ps1` çalıştırılmadı |
| Zamanlanmış görev / WSearch | `install.rs` (kurulum eklentisi `install/search.rs` WSearch devre dışı + SearchHost engeli) | ✅ `install/search.rs` kod incelemesi; canlı kurulum yok (M12) |

- ⬜ **Açık**: `python scripts/check-store-manifest.py` veya `test_check_store_manifest.py` çalıştırması, `--check`
  ile gerçek mod dosyası denemesi, ReFS ve içerik arama ayrıntı denetimi. `rs.exe` ikilisi bu oturumda çalıştırılmadı.

## M6 durum kaydı (29.12.2026, sürüyor)

Kaynak: `plugins/rtaskmgr-win32/src/` — **78 dosya, 16 658 satır**: `app/` (13 dosya: tıklama, sürükleme, sütun, menü,
klavye, arama, gezinme, satır eylemleri), `data/` (`gather.rs`, `cpu.rs`, `pools.rs`, `refresh.rs`, `warm.rs`, `slow.rs`,
`hints.rs`, `assess.rs`), `draw/`, `perf/` (`cpu`/`disk`/`gpu`/`sysinfo`), `gpu/`+`gpu.rs` (`npu.rs`), `hw/` (`cpu.rs`,
`mem.rs`, `gpu.rs`, `disk.rs`, `drivepool/`), `model/` (`build.rs`, `rows.rs`, `order.rs`, `search.rs`), `sys/` (`process.rs`,
`usage.rs`, `desktops.rs`, `diag.rs`, `launch.rs`), `startup/` (`apps.rs`, `boot_log.rs`, `sources.rs`), `boost/` (`profiles.rs`,
`shell.rs`), `ui/` (`canvas.rs`, `contrast.rs`, `run.rs`, `mod.rs` — tema renkleri, `win98_theme`, `theme_fixed`), `events.rs`,
`net.rs`, `suspect.rs`, `reasons`/`hints`, `restart.rs`, `single.rs`, `store.rs`, `tray_icon.rs`, `typeahead.rs`, `res.rs`,
`crash::record` (`main.rs:147`, `store::dir()/crash.log`).

| Talimat §6 maddesi | Depodaki karşılık | Doğrulama |
|---|---|---|
| Sekmeler (talimat: 7) | `model/mod.rs:14-40`: Processes, Performance, App history, Startup, Users, Details, **Services** (7) + ek: Insights ("Что тормозит"), Rules, Settings, Boost ("Ускорение") = **11 sayfa** | ✅ kod incelemesi |
| Speed profilleri | `boost/profiles.rs`, `boost/mod.rs` (`Id::Calm`, "свёрнуты все окна" vb.), `boost/shell.rs` — gerçek aç/kapa, süreç önceliği | ✅ kod incelemesi; canlı çalıştırılmadı |
| `rs-du` / `debloat` hızlı eylemleri | `boost/mod.rs`, `suspect.rs` içinde `rs-du`/`debloat`/`purge` referansları | ⚠️ çağrıların kullanıcı onayı olmadan (düğmeyle) çalıştığı ayrıntı denetiminde doğrulanacak |
| IFEO `Debugger` ile Task Manager değişimi | `src/install/taskmgr.rs` (`HKLM\...\Image File Execution Options\taskmgr.exe\Debugger`; başka programın Debugger'ı varsa kaydedilip kaldırmada geri konur; yalnız `rtaskmgr` içeren Debugger bu eklentinin sayılır) | ✅ kod incelemesi + journal `set_reg` |
| crash.log ve gerçek Taskmgr geri dönüşü | `main.rs:147` `crash::record`, `restart.rs` | ✅ kod incelemesi; canlı çalıştırılmadı |
| Start/stop, hizmetler, kullanıcılar, ayrıntılar | `sys/`, `startup/`, `net.rs`, `events.rs` | ✅ kod incelemesi |
| Testler | `cargo test --locked -p rtaskmgr-win32` | ✅ gnu geçici yoluyla **205 passed, 2 ignored**, 0 failed (M1 kaydı ve 29.12.2026 yeniden koşusu, exit 0) |

- ⬜ **Açık**: GUI canlı E2E (VM yok), `rs-du`/`debloat` düğmelerinin onay akışı denetimi.

## M7 durum kaydı (29.12.2026, sürüyor)

Kaynak: `plugins/rust-settings/src/` — **110 dosya, 22 482 satır**: `main.rs` (`page_for`, `ms-settings:` ayrıştırma, Win+I
girişi, süreç başlatma/single-instance), `sidebar.rs`, `chrome.rs`, `state.rs`, `handlers.rs`, `events.rs`, `frame.rs`,
`rows/` (`pages.rs`, `system.rs`, `devices.rs`, `layout.rs`, `winforge_apply.rs`, `winforge_updates.rs`, `app_meta.rs`,
`mod.rs`), `display/` (`arrange.rs`, `config.rs`, `refresh.rs`), `audio/`+`audio.rs`, `bt/`, `net/`+`netdata.rs`,
`security/`, `overview/`, `topbar_opts/`, `labels/` (`picker.rs`), `input/`, `live/`, `menu.rs`+`menu/`, `glass/`,
`draw/`, `ext/`, `fields.rs`, `find.rs`, `fx.rs`, `hotspot.rs`, `keys.rs`, `pick_keys.rs`, `power.rs`, `power_mode.rs`,
`prompts.rs`, `backdrop.rs`, `bright.rs`, `default_apps.rs`, `disk.rs`, `look.rs`, `sys.rs`.

| Talimat §7/değişiklik maddesi | Depodaki karşılık | Doğrulama |
|---|---|---|
| Bölümler (talimat: 18) | `state.rs:52` `PAGE_KEYS: [&[&str]; 18]` = **18 sayfa**: Görüntü, Ses, Güç/Pil/Depolama, Ağ, Bluetooth, Uygulamalar, Varsayılan uygulamalar, Windows Update, Kişiselleştirme, Duvar kağıdı/Kilit ekranı, Topbar, Sağ tık menüsü, Güvenlik, Kısayollar, WinForge güncelleme, **Sistem** (`SYSTEM_PAGE = 15`), **Gizlilik** (`PRIVACY_PAGE = 16`), Hakkında (`ABOUT_PAGE = 17`) | ✅ kod incelemesi (`state.rs:52-68`); Sistem ve Gizlilik sayfaları eklendi |
| Win+I ve `ms-settings:` | `main.rs:9,95-98,137,297-333` (`page_for`, `page_for_with`, `ms-settings:` eşlemesi, `TOPBAR_PAGE`/`PERSONAL_PAGE`/`WALL_PAGE`/`WU_PAGE`/`WINFORGE_UPDATE_PAGE`) | ✅ birim testleri içinde; canlı Win+I yönlendirmesi M12'de |
| Görünüm | `draw/`, `glass/`, `look.rs`, `fx.rs`, `backdrop.rs`, `bright.rs`, `chrome.rs` — GDI/GDI+ (macOS görünümü), `/DELAYLOAD`'lar `build.rs`'ta | ✅ clippy + testler (gnu, sarmalayıcıyla) |
| Belgesiz çağrı envanteri | Kurulum/kaldırma davranışı `src/install/` içinde; uygulama içi sistem çağrıları `rows/winforge_apply.rs`, `rows/winforge_updates.rs`, `power.rs`, `security/` | ⚠️ `docs/SECURITY_AUDIT.md` ile karşılaştırma M7 ayrıntı denetiminde |
| Testler | `cargo test --locked -p rust-settings` | ✅ **238 passed, 7 ignored** |
| Ekran görüntüsü | `scripts/shot-window.ps1` (`rust-settings` penceresi) | ✅ `target/shots/settings-latest.png` |

- ✅ Bu turda kapatılanlar: 18 bölüm (Sistem + Gizlilik), canlı ekran görüntüsü (`settings-latest.png`).
- ⬜ **Açık**: belgesiz çağrı envanterinin `SECURITY_AUDIT.md` ile satır satır karşılaştırması.

## M8 durum kaydı (29.12.2026, sürüyor)

| Talimat M8 öğesi | Depodaki karşılık | Boyut | Test (M1 gnu toplu koşusu) | Durum |
|---|---|---|---|---|
| wiztree | `plugins/wiztree/src/` (`scan.rs`, `layout.rs`, `ui.rs`, `main.rs`) — MFT tabanlı disk kullanımı | 947 satır | 12 passed | 🟡 kod var; canlı koşulmadı |
| photoview | `plugins/photoview/src/` (`decode.rs`, `render.rs`, `album.rs`, `anim.rs`, `cache.rs`, `full.rs`, `menu.rs`) | 2 541 satır | 41 passed | 🟡 |
| wintools | `plugins/wintools/src/`: `notepad/` (19 dosya: sekmeler, codec, oturum, yazdırma, çakışma), `calc/` (7 dosya), `player/` (8 dosya: gdip, medya, oynatma listesi), `regedit/`+`regsearch.rs`+`regperm.rs`, `disks/` (`map.rs`, `ops.rs`, `menu.rs`), `devices/` (`guard.rs`, `menu.rs`), `gui/`, `theme/`, `notify/`, `anim.rs`, `redirect.rs`, `look_order.rs` | 65 dosya, 12 450 satır | 116 passed | 🟡 |
| rust-shortcuts | `plugins/rust-shortcuts/src/` (`rows.rs`, `state.rs`, `paint/sections.rs`, `wndproc/actions.rs, input.rs`); ayar deposu `common::shortcuts` | 8 dosya, 1 778 satır | 10 passed | 🟡 |
| Mod mağazası | `plugins/rust-search/src/store_win/`+`store_win.rs`, `mods_rt/`, `signed.rs` (Ed25519), `scripts/sign-mods.ps1`, `check-store-manifest.py`; `mods/` dizini ve imzalı liste | — | M5: birim testler | 🟡 `check-store-manifest.py` exit 0 (`.\\docs\\examples\\winforge.toml: OK`) |
| Wallpaper Engine / canlı duvar kağıdı | `plugins/rs-wallpaper/src/` (2 dosya), `common/src/live_wallpaper.rs` (184 satır), rust-settings duvar kağıdı sayfası | 320 + 184 satır | 1 passed | 🟡 canlı duvar kağıdı motoru için Wallpaper Engine gerekir, bu makinede yok |
| Terminal teması | `common/src/terminal.rs` (236 satır: `enabled`, `enable`, `disable`, `fetch`) — Windows Terminal şeması | 236 satır | birim testleri içinde | 🟡 canlı uygulanmadı |
| Spotify parçacığı / sözler | `plugins/view-bar-spotify/` (19 dosya, `README.md`, `install.ps1`, `pack.ps1`, 3D arka plan), `plugins/rusty-lyrics/` (17 dosya, `docs/`), `src/install/lyrics.rs` | 4 795 + 3 050 satır | 8 + 42 passed, 2 ignored | 🟡 |
| Oxid (Mac görünümü) | `plugins/oxid-settings/` (`accent.rs`, `preview.rs`, `settings.rs`, `welcome.rs`) + `vendor/rust-glass` | 879 satır | 6 passed | 🟡 |
| Fences | rust-explorer içinde (`fences/`, 19 dosya) | — | M4: 601 passed | 🟡 M4'te sayıldı |
| `reshell`, `rs-du`, `rs-shell`, `debloat`, `purge`, `winforge-picker` | `ReShell/` (reshell), `plugins/rust-explorer/picker/` (winforge-picker), `plugins/rs-du`, `rs-shell`, `debloat`, `purge` | rs-du 1 032, rs-shell 2 118, oxid-settings 879, debloat 1 224, purge 408 satır | 9 / 24 / 32+1 ignored / 21 / 6 / 6+6 passed | 🟡 |

- ⬜ **Açık**: M8 araçlarının hiçbiri bu oturumda canlı çalıştırılıp GUI E2E ile doğrulanmadı (VM yok); mod mağazası
  manifest kontrol betiği; Wallpaper Engine entegrasyonu bu makinede denenecek.

## M9 durum kaydı (29.12.2026, sürüyor)

| Talimat M9 öğesi | Depodaki karşılık | Test | Durum |
|---|---|---|---|
| 13 tema | `common/src/style/mod.rs:66` `enum Style`; `ALL: [Style; 14]` = `Normal`, `Terminal`, `Dock`, `Tiling`, `Road`, `Ruby`, `Win98`, `Win7`, `Win7Dark`, `Win11Light`, `Win11Dark`, `Mac` ("oxid"), `Sakura`, `Lagoon` | `winforge-common` birim testleri: `names_round_trip_and_junk_is_normal`, `PALS.len() == ALL.len()` (351 passed / 5 ignored) | 🟡 **talimat 13 diyor, kodda 14 stil var**; her stil için palet (`PALS`) ve isim gidiş-dönüşü testli |
| Stil seçimi / `style.txt` | `style.txt` okuma-yazma (`Style::from_name` / `name()`; Türkçe `title()`: "Yüzen dock", "Döşeme", "Beyaz yol", "Yakut", "Sakura", "Lagün") | birim testler | 🟡 |
| Ekran görüntüsü (`shot-all.ps1` / `shot-window.ps1`) | `scripts/shot-all.ps1`, `scripts/shot-window.ps1` | — | ⬜ canlı GUI oturumu ve stillerin gerçekten çizilmesi gerekir; M11'de |

- ⬜ **Açık**: 14 ↔ 13 tema farkı final raporunda fark olarak işlenecek; canlı ekran görüntüsü kıyası M11'e bağlı.

## M10 durum kaydı (29.12.2026, sürüyor)

| Talimat M10 öğesi | Depodaki karşılık | Test | Durum |
|---|---|---|---|
| 15 dil | `common/src/i18n.rs:9` `enum Lang`: `En`, `Ru`, `Ja`, `Pt`, `Zh`, `Cs`, `Es`, `De`, `Fr`, `Tr`, `ZhTw`, `Ko`, `Uk`, `Ar`, **`Pl`** = **15**; `pl` için `tables.rs` 165 anahtar (`Lang::Pl => match en`), `shortcuts/catalog.rs` 87 kısayol, `rust-search` `KNOWN` 56 + `SETTINGS` 2, tüm literal `t!`/`tf!` çağrılarında `pl:` kolu; eksik anahtar İngilizceye düşer; `README.pl.md`/`ROADMAP.pl.md` | `check-zh-tw.py`: 0 translation errors; `pl` taraması 0 eksik; `winforge-common` 359 passed / 5 ignored (ar/uk/zh_tw testleri dahil) | ✅ **15/15** |
| Türkçe eksiksizlik | `t!`/`tf!` çağrılarında `tr:` kolu. 1251 `.rs` dosyasında (test modülleri hariç) 3801 çağrı: 275 eksikti → `oxid-settings` `settings.rs` 76 + `welcome.rs` 33 + 42 dosyada 166 eklendi → **55 bilinçli atlanan** | `cargo check --workspace --offline` exit 0; `plugins/rust-search` `cargo check --offline` exit 0; gnu toplu testler: rs-shell 32/1 ignored, wiztree, purge 6, reshell 9, winforge-picker 6+6, winforge-common 351/5, oxid-settings 6, plugin-launcher 22 hedef (146), topbar, rtaskmgr-win32 205/2 ignored, rust-explorer 601/6 ignored, rust-settings 236/7 ignored; `plugins/rust-search` 54/5 + 96/1 + 1 doctest | 🟡 kullanıcıya görünen metinlerin tamamı çevrildi; kalan 55: `?` yer tutucuları, birim/format şablonları (`{} MB`, `CPU %`, `Disk {} ({})`, `S: {} R: {}` …), marka adları (`Adobe Genuine Monitor`, `Yandex Browser`), değişmeyen kısaltmalar (`CPU`, `Disk`, `SYSTEM`, `Program`, `Emoji`, `Bluetooth`, `Mbps`), komut kullanım satırları (`wintools notepad | calc | ...`, `runonce: {} = {}`) |
| Fallback | Adlandırılmış kol yoksa Rusça (`Ru`) ya da diğer diller için İngilizce'ye düşer (`t!`/`tf!` makroları `common/src/lib.rs:177-214`) | birim testleri | ✅ |
| RTL (`ar`) | `common/src/rtl.rs` (yeni): `ex_style(current, rtl)` (`WS_EX_LAYOUTRTL = 0x0040_0000`), `apply_with(hwnd, rtl)`, `apply(hwnd)` (`lang().is_rtl()`); GUI pencerelerinde çağrılıyor. `common/src/i18n.rs:24-25` yorumu güncellendi. topbar D2D/BitBlt yüzeyi bilinçli hariç | `rtl.rs` birim testleri (`sets_and_clears_layout_rtl`) ✅ | 🟡 **kısmi**: pencere düzeni aynalanıyor; özel çizimli metin hizaları tümüyle gözden geçirilmedi |

- Not: `tf!` içinde `tr:` kolu **format argümanlarından önce** (son adlandırılmış kolun ardından) yazılmalı; `t!` içinde en sonda. Uygulama için `target/tr_apply3.py` (parantez eşleştirmeli, dize kaçışı farkındalığı; depo kaynağı değil geçici araç) kullanıldı.
- ✅ Bu turda kapatılanlar: `pl` dili (15/15), RTL altyapısı (`rtl.rs`, kısmi), `check.ps1` tam koşusu (MSVC, `check: OK`).
- ⬜ **Açık**: RTL özel çizimli metin hizaları ve Arapça düzenin canlı ekran görüntüsü.

## M11 durum kaydı (29.12.2026, sürüyor)

Canlı GUI oturumunda `scripts/shot-window.ps1` ile pencere görüntüleri alındı (`target/shots/`, depo kaynağı değil).
`WINFORGE_STYLE` yalnızca alt sürecin ortam değişkeni olarak verildi; kullanıcının kalıcı stili değiştirilmedi,
`topbar`/`rs`/`wiztree`/`plugin-launcher` çalıştırılmadı. Görüntüler görsel olarak incelendi:

| Pencere / stil | Dosya | Gözlem | Durum |
|---|---|---|---|
| rust-settings `win11-light` | `settings-win11-light.png` | Türkçe başlık "Ekran ve sistem", kenar çubuğu 15 öğe, Ekran/Ses/Güç/Ağ/Update/Güvenlik kartları canlı veriyle (Parlaklık %100, 240 Hz seçili, "C: 314 dolu / 465 GB to..." kısaltılmış) | ✅ yer tutucu yok; küçük kesme normal kısaltma |
| rust-settings `win11-dark` | `settings-win11-dark.png` | Aynı pencere koyu cam; veriler kısa çizgi (`—`) o an okunamadığında | ✅ |
| rust-settings `oxid` | `settings-oxid.png` | Koyu cam, aynı Türkçe içerik; ses aygıtı "Hoparlör (Razer BlackShark V2 HS 2.4)" | ✅ |
| rust-explorer `win11-light` | `rust-explorer-win11-light.png` | "HIZLI ERİŞİM", "Ad / Değiştirilme tarihi / Tür / Boyut", "16 öğe", `C:\` içeriği | ✅ |
| rust-explorer `win98` / `terminal` / `ruby` | `rust-explorer-win98.png`, `-terminal.png`, `-ruby.png` | Aynı içerik gri / yeşil-siyah / kırmızı-siyah stillerde; kenar çubuğunda "Son kullanılan dos..." dar sütunda kesik | ✅ |
| wintools notepad `win11-light` | `wintools-notepad-win11-light.png` | "Adsız — Not Defteri", "Dosya / Düzen / Görünüm", durum çubuğu "St 1, Sütun 1 · 0 karakter · %100 · Windows (CRLF) · UTF-8" | ✅ |
| wintools calc `win11-light` | `wintools-calc-win11-light.png` | "Hesap Makinesi", "Mod / Geçmiş", mc/mr/m+/m− pasif, tuş takımı; sol üstte `sqrt` küçük | ✅ |
| photoview `win11-light` | `photoview-win11-light.png` | Boş durum: "Bu programla bir resim aç veya buraya sürükle" (ilk açılış) | ✅ |
| `scripts/shot-all.ps1` (light + dark) | `rust-settings/-explorer/-photoview/-wintools-notepad/-wintools-calc-win11-{light,dark}.png` | 10 pencerenin tamamı kaydedildi, exit 0; koyu stiller doğrulandı (notepad koyu, calc koyu mavi vurgulu, explorer koyu, photoview koyu) | ✅ |
| topbar / rs / wiztree / installer | — | ⬜ yönetici + canlı sistem değişikliği; VM yok → çalıştırılmadı (M12) | ⬜ |
| Etkileşim (tıklama, sürükleme, kısayollar) | — | ⬜ otomatik UI testi yok; elle/VM gerekir | ⬜ |

- ⬜ **Açık**: `topbar`/`rs`/`wiztree`/installer görüntüleri, etkileşim testleri (VM).

## M12 durum kaydı (29.12.2026, kısmi — VM yok)

Amaç: kurulan her değişikliğin eski değerini kaydetmesi, kaldırmada geri getirmesi. Canlı sistemde kurulum
yapılmadı (yönetici + VM yok); aşağıdakiler **kaynak denetimi + birim testleri**dir.

### Değişiklik envanteri ve geri alma

| Eklenti | Ne değişiyor | Eski değerin kaydı | Kaldırmada geri alma | Test hedefi | Sonuç |
|---|---|---|---|---|---|
| rust-search | `WSearch` servis başlangıcı (`disabled`), `WSearch` IFEO `Debugger`, `SearchboxTaskbarMode=0`, oturum açma görevi, Başlat kısayolu | `src/install/search.rs` → `Journal::set_svc` / `set_reg` (önce yaz, sonra uygula) | `journal().undo()` en yeniden eskiye; her satır geri alınınca journal silinir | `install-journal` (10), `common/src/journal.rs` (6) | ✅ |
| topbar | Görev çubuğunu gizleme, reshell kısayolları, PowerShell profili (`profile.ps1` blok), mod dosyaları, `viewbar.cmd`, görev | `Journal::set_reg` + blokları işaretli bölgeyle ekleme | Journal geri oynatma + işaretli bölgeyi/`viewbar.cmd`'yi silme (`topbar.rs:160-177`) | `install-shell` (3), `install-lyrics` (5) | ✅ |
| rtaskmgr-win32 | `taskmgr.exe` IFEO `Debugger`, `rs-du.exe`, Başlat kısayolu | `Journal::set_reg` (`taskmgr.rs`) | Journal + dosya/kısayol silme (`taskmgr.rs:46-94`) | `install-journal` | ✅ |
| rust-explorer | Kabuk değişimi: `AutoRestartShell`, Winlogon kabuk, klasör bağlamaları (HKCU\…\shell), `RX_STATE`, `rs-overlay` görevi, servis ayarları (`Trim`) | Kendi yedek mekanizmaları: `dword_snapshot` (`RX_STATE` içinde), `folder_backup` (`exports_*`), `service_state` | `rx_uninstall`: yedeği geri yaz, dışa aktarılan bağlamaları içe al, görevi sil; başarısızlıkta dosya ve yedekler **silinmez** (tekrar denenebilir) | `explorer-folder-backups` (8), `explorer-service-settings`, `explorer-service-state` (13), `explorer-guests` (2); `dword_snapshot` 15 | ✅ kod + test; canlı E2E ⬜ |
| wiztree, photoview, rust-settings, debloat, purge, wintools | Program dosyaları, Başlat kısayolu, `apps.rs` `.reg` geçici dosyası | Dosyalar eklenti dizinine kopyalanır; kaldırmada dizin silinir (`tools/mod.rs:91-112`, `tools/apps.rs:101-103`) | Dizin + kısayol silme | `install-put` (3), `wintools-links` (1) | ✅ |
| Güncelleyici | `WinForge` görevi + installer kopyası | — (kaldırmada silinir) | `updater_sync()` (`install/mod.rs:203`) | `update-schedule`, `update-swap` | ✅ |
| Geri alma sırası | `rollback()` (`src/install/mod.rs:198`): eklentileri ters sırada kaldırır; rust-explorer (Explorer'ı kapatan) topbar'dan **önce** | — | `rx_uninstall` + `rollback()`; canlı sıra testi VM'de | — | ⬜ VM |

### Journal güvenceleri (kod + test)

- Kayıt defteri değişikliği `ops::record_and_apply` üzerinden: satır **önce** eklenir, komut başarısızsa journal eski
  uzunluğuna kesilir; aynı değer ikinci kez yazılmaz (ilk özgün değer korunur); bozuk journal veya serileştirilemeyen
  değer varsa komut **hiç çalışmaz**. Geri oynatma yeni satırdan eskiye; bir satır başarısız olursa uyarı üretir ve
  journal'ı silmez, yeniden denemeye izin verir.
- Journal, kullanıcı tarafından yazılabilen yerde değil: `Program Files\WinForge\journal\<eklenti>.txt`.
- Bilinmeyen değişiklik (journal dışı kayıt defteri yazımı) taraması: `src/install/` içinde `reg add` yalnızca
  `journal.rs` ve rust-explorer'ın kendi yedekli yazımlarında (`explorer/mod.rs`, `service_trim.rs` — `dword_snapshot`
  / `service_state` yedeğiyle); başka yerde doğrudan yazım yok.
- **Açık**: VM'de gerçek `install → doğrula → uninstall → reg diff` E2E'si yapılmadı. M2 kullanıcı onayı gerektirir.

## M14 durum kaydı (29.12.2026, kısmi — yönetici/etkileşimli ölçüm yok)

Betik: `scripts/bench-m14.ps1` (yönetici gerektirmez, kalıcı değişiklik yapmaz). Ham çıktı
`target/bench-m14.log`, rapor `docs/PERFORMANCE.md`. Release `payload\` ikilileri, 14:50:43, DESKTOP-88FFCCU
(12 çekirdek, 15,9 GB RAM).

| Ölçüm | Sonuç | Durum |
|---|---|---|
| Pencere açılışı (6 uygulama) | 77–346 ms (`rust-settings` 176, `Task manager` 236, `wintools` 193, `rust-explorer` 346, `photoview` 77, `oxid-settings` 345) | ✅ |
| Bellek (WS / özel) | `rust-settings` 50,9 / 16,3 MB; `Task manager` 43,1 / 15,6; `wintools` 15,6 / 2,4; `rust-explorer` 38,9 / 10,8; `photoview` 17,2 / 2,5; `oxid-settings` 197,5 / 246,1; `wiztree` 20 / 2,7 | ✅ |
| Boşta CPU (5 sn) | tümü ≤ 0,05 %1 çekirdek (≤ 0,031 sn) | ✅ |
| `rs.exe notepad` (3 koşu) | 30/17/20 ms, `C: açılamadı (hata 2)` — yönetici yok, arama yapılmadı | ⬜ yönetici gerekli |
| Windows Search (OLE DB) | `0x80040E55` — hizmet yok | ⬜ |
| `dir /s /b C:\*notepad*` tabanı | 61.497 ms, 86 satır | ✅ (taban) |
| 256 MB `Copy-Item` | 127 ms, 2.015,4 MB/s, boyut eşit | ✅ (taban) |
| Pencere çizim süresi, Rust Explorer GUI kopyalama, 5.000 dosyalık ZIP, 1 GB kopya, GPU, kabuk belleği | — | ⬜ (etkileşimli/VM) |

README benchmark iddiaları (8.340 vs 45 ms, 420 vs 60 ms, 366 vs 46 MB, 48,4 vs 0,75 s) **bu makinede
doğrulanmadı**; sayılar kopyalanmadı. Depodaki `scripts/bench.ps1` yönetici ister, koşulmadı.

## M15 durum kaydı (29.12.2026, kısmi)

- ✅ Release derleme MSVC ile (yenilendi): `scripts/build-all.ps1` → `EXIT=0`, `target\release\plugin-launcher.exe`
  **49.667.584 B**; `plugins/rust-search/target/release/rs.exe` **1.249.280 B**; `payload\` yenilendi
  (workspace release 3m 46s, rust-search 37,59 s, plugin-launcher 26,76 s).
- ✅ SHA-256 manifesti yenilendi ve doğrulandı: `target/release/SHA256SUMS.txt` (41 satır: 20 release exe + 2
  rust-search exe + 19 payload kopyası; `sha256sum -c` 41/41 OK).
- ✅ `docs/FINAL_PARITY_REPORT.md` (özellik tablosu + SON KARAR).
- ✅ İmzasız uyarı açık (kod imzalama sertifikası yok; SmartScreen/AV uyarıları gizlenmedi — talimat §19).
- ✅ `check.ps1` MSVC: **3109 passed / 0 failed / 55 ignored** (57 `test result` satırı).
- ⬜ ARM64 derlemesi doğrulanmadı (x64 makine). ⬜ VM E2E, RTL özel çizim hizaları (topbar D2D hariç),
  topbar/rs/wiztree/installer görsel doğrulaması, okunamayan/ölçülmeyen performans kalemleri final raporda
  eksik olarak işaretli.

## Bilinen engeller

- **Sanal makine yok**: M2, M12 ve E2E testleri (kurulum/kaldırma) canlı sistemde değişiklik gerektirir; kullanıcı
  açıkça istemeden veya bir VM sağlanmadan çalıştırılmaz.
- ~~**Araç zinciri (MSVC / Windows SDK)**~~ — **29.12.2026 kapatıldı**: kullanıcının seçtiği (b) yoluyla,
  VS Installer (UAC onayı kullanıcı `!` komutuyla verdi) `Microsoft.VisualStudio.Component.Windows11SDK.26100`
  bileşenini kurdu → Windows 11 SDK 10.0.26100.0 (`C:\Program Files (x86)\Windows Kits\10\{Lib,Include,bin}\10.0.26100.0`).
  `rustup override unset` yapıldı; aktif araç zinciri `stable-x86_64-pc-windows-msvc` (1.101.0, host x64-msvc).
  MSVC ile doğrulananlar: `cargo fetch` → `cargo check --workspace --offline` exit 0 (2m 05s);
  `plugins/rust-search` check/build/test exit 0 (54 + 96 passed; `rs.exe` 2.435.072, `rs-launcher.exe` 12.044.800 bayt);
  `vendor/rust-glass` `cargo check` (çevrimiçi) exit 0 (1m 07s; yeni `vendor/rust-glass/Cargo.lock` untracked);
  `cargo build --workspace --offline` exit 0 (3m 34s). Gnu'ya özel `RUSTFLAGS`/`gnu-linker` artık gerekmez.
  - `scripts/check.ps1` MSVC ile **geçti** (29.12.2026, son koşu): clippy `-D warnings` + testler, iki projede de
    `check: OK`, `check-exit=0`; 57 `test result` satırı, toplam **3109 passed / 0 failed / 55 ignored**;
    manifest uyarısı yok. Günlük: `target/check-msvc.log`.
  - `scripts/build-all.ps1` MSVC ile **koşuldu ve geçti** (29.12.2026, M15, yenilendi): `EXIT=0`
    (`target/build-all-msvc.log`): workspace release 3m 46s, rust-search release 37,59 s, `payload\` yenilendi,
    plugin-launcher release 26,76 s → `target\release\plugin-launcher.exe` (49.667.584 B); `SHA256SUMS.txt`
    yeniden üretildi (41/41 OK). Gnu döneminde yazılan `gnu-linker\gcc_wrap.cmd` ve 3 paketin build.rs notu
    (yukarıda) tarihsel kayıttır.
- **Masaüstü çitleri**: depoda **var** (`plugins/rust-explorer/src/fences/`); ilk "yok" notu düzeltildi.
- **7z/TAR/RAR**: depoda var (`sevenz-rust2`, `jobs/tar_rar.rs`, `tar_rar_tests`); M4'te doğrulandı (arşiv testleri 601 içinde).
- **RTL aynalama**: `common/src/rtl.rs` (`WS_EX_LAYOUTRTL`) eklendi; tüm GUI pencerelerinde çağrılıyor (topbar D2D
  yüzeyi bilinçli hariç); özel çizimli metin hizaları ve Arapça canlı görüntü açık — final raporda "RTL kısmi".
- **Dil sayısı**: 15 dil tamam (`Lang::Pl` eklendi; `tables.rs` 165 anahtar, kısayol/arama listeleri, `pl:` kolları).
- **ARM64**: bu oturum x64; ARM64 derlemesi M15'te "doğrulanmadı" olarak raporda kalır.
