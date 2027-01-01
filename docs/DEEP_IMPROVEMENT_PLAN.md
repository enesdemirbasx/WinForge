# Derin iyileştirme planı

Kaynak: kullanıcının 01.01.2027 tarihli "derin düşünme + tüm eksikler" isteği ve üç araştırma raporu (ayar iletimi, güncelleme sistemi, kaldırma).

## 0. Ayar iletimi (TAMAMLANDI — 01.01.2027)

Kök neden: `st::set_*` sessizce yutuyordu ve `style::broadcast()` göndermiyordu; topbar'ın `WinForgeStyleChanged` mesajı gelmeyince `relook(true)` çalışmıyordu. Ayrıca `editors.rs` 62–66 bayrakları `st::set_*` kullanıyordu.

- `common/src/style/bar.rs`: `announced()` sarmalayıcısı; tüm `try_set_*` başarıda `super::broadcast()`; yeni `try_set_floating`, `try_set_tray_all`, `try_set_alttab_per_monitor`, `try_reset_side`; `set_*` bunlar üzerinden.
- `common/src/style/mod.rs`: re-export.
- `common/src/settings/mod.rs`: `try_set_native`; `common/src/desktop.rs`: `try_set_primary_only`.
- `plugins/rust-settings/src/topbar_opts/editors.rs`: `style_wrote()` → hata olursa `write_denied_note()`; 62–66 `try_` çağırır.
- `plugins/topbar/src/bar_proc.rs`: `msg != 0 &&` koruması, `reload_bar_opts` içinde `start_program::reread()`; `start_program.rs`: `reread()`.
- `plugins/topbar/src/startup.rs`: `quiet::msg()` için `ChangeWindowMessageFilterEx`.

Doğrulama: `check-adr-lines` 0, `check-zh-tw` 0, `winforge-common` 380 test, `rust-settings` 238 test, `topbar` clippy temiz.

## 1. Güncelleme sistemi (TAMAMLANDI — 01.01.2027)

Dayanak: `src/update/*` raporundaki 12 madde. Kaynak doğrulaması: `channel.rs:76`, `engine.rs:180`, `apply.rs:5,26,124,241`, `settings.rs:244`, yeni `proxy.rs`, `release_targets.rs:101`, `watch.rs:59-77`.

1. **TAMAMLANDI** — `channel.rs:76` `RelVer::is_pre()` ile `-dev.N` etiketi seçiliyor; `parse_dev_tag` testleri geçiyor.
2. **TAMAMLANDI** — `engine.rs:180` `let rel = cfg.tag.unwrap_or(&m.version);` → geliştirici kanalında indirme etiketli klasörden; etiket yoksa manifest sürümünden.
3. **KISMEN** — `sweep()` (`.exe.old`/`.exe.new`/`update-<pid>`), `from_self` ve `autoupdate_run` sırası, `version.txt`/`plugins.txt` yazımı mevcut ve tutarlı (`apply.rs:123,128,203`). "Yeni sürüm kendini doğrulayana kadar eski `.old` sakla" ayrı bir bekçiyle henüz sağlanmıyor: eski exe bir sonraki çalıştırmada siliniyor; başarısızlıkta dosya adı değiştirmeden önce doğrulama (hash) yapıldığından geri dönüş ihtiyacı doğmuyor. Ek `.old` saklama mekanizması bilinçli olarak eklenmedi (gereksiz risk).
4. **TAMAMLANDI (belge)** — `update-key.pub` ed25519 anahtarı `mod.rs:17-18`; manifest imzası `manifest.rs`. Authenticode imza yok, dosya imzalı gösterilmiyor (§19).
5. **TAMAMLANDI** — `autoupdate_run` her sonucu `history::record` ile yazıyor (tekilleştirmeli); `watch.rs:61-69` notify-only/metered dalındaki `probe_latest` hatası da artık geçmişe yazılıyor. `probe_latest` bilinçli olarak geçmişe yazmıyor: UI/CLI hatayı kullanıcıya doğrudan gösteriyor ve watch dalı ayrıca kaydettiği için çift kayıt olurdu.
6. **TAMAMLANDI** — `watch.rs:60` notify-only ve metered tek koşulda (`notify_only_enabled() || metered_connection()`), davranış aynı (popup) olduğundan ayrı dal gerekmiyor; `net.rs` COM hatasında `metered_connection()` true (indirme yok); `mark_notified` sürüm bazlı; `remind` yeni sürüm yoksa popup göstermiyor.
7. **TAMAMLANDI (kapsam)** — `src/update/**` ve `src/notify_ui/**` kayıt defterini API ile kullanıyor (`reg::*`, `delete_key`; `toast.rs` sildiği değerleri native API ile temizliyor). Kalan `reg.exe` çağrıları `src/install/**` içindedir (kurucu tarafı, kapsam dışı, dokunulmadı).
8. **TAMAMLANDI** — `winforge_apply.rs` `autoupdate approved <ver>` kullanıyor: `approved.is_some()` "AutoUpdate kapalı" kontrolünü atlıyor → Ayarlar'dan elle güncelleme AutoUpdate=0 iken de çalışır; eski exe'ler için (v0.8.6–0.8.8 kod 2) `autoupdate` yedeği var. SYSTEM watch yalnız AutoUpdate açıkken (veya onaylı çağrıda) uygular.
9. **TAMAMLANDI (belge)** — `swap.rs` + `put.rs` retry yeterli; `locks.rs` mevcut.
10. **TAMAMLANDI** — `installed_version_in` `RelVer` ile karşılaştırıyor; `StaleCheck::new` (`release_targets.rs:60`) `marker_outdated` + `disk_payload()`/gömülü hash kullanıyor; tutarlı.
11. **TAMAMLANDI** — yeni `src/update/proxy.rs` (`pick_proxy`, `proxy_for_hive`, 2 test → `[[test]] update-proxy`), `release_targets.rs:101` `system_proxy()` (WINFORGE_SID → HKU\<sid>, yoksa HKCU, SYSTEM'de `install::console_user_sid()` → HKU\<console sid>), curl `-x <proxy>`; `updates.rs` `curl: (6)` için ayrı Türkçe mesaj mevcut. **Canlı proxy arkasında indirme denenmedi** (bu makinede sistem proxy'si yok).
12. **TAMAMLANDI** — `sync_arp_version` `apply.rs:124` (Stage 2 / `from_self` sonu), `apply.rs:241` (`autoupdate_run` swap sonrası) ve `settings.rs:244` çağrılıyor.

UI: sürüm notları (changelog), gerçek ilerleme, kanal seçimi → §3'e taşındı (kanal seçimi §2 kaldırma kısmında tamamlandı).
Kurulu sistemde `WinForge-update` görevinin olmaması: **nedeni bulundu** — kurulu `WinForge.exe` elle kopyalanmış (yanında eklenti exe'leri yok, `settings_installed()` false); görev yalnız `enable()` / `set_autoupdate(true)` / kurucu ile oluşturuluyor ve ARP'de `AutoUpdate` değeri yok. **Düzeltme:** `watch.rs` artık görevi her çalıştığında `task::exists(TASK)` ile kontrol edip eksikse yeniden kaydediyor (self-heal); `task::exists` + test eklendi (`install-task`: 4 passed, 1 ignored).
Görev sorgusu (01.01.2027, canlı makine): `ITaskFolder::GetTask("WinForge-update")` yönetici olmayan çağrıda `0x80070005` "Erişim engellendi." döndürüyor; olmayan görev `0x80070002` döndürüyor. `src/task.rs::task_registered` artık `0x80070005` durumunda `listed_in_root(&root, name)` (`GetTasks(0)` numaralandırması, büyük/küçük harf duyarsız `same_name`) ile görevin adını arıyor: bulunursa `Some(true)`, bulunmazsa `Some(false)`, liste okunamazsa `None`. Bu makinede sonuç `Some(false)` → Ayarlar'da "Otomatik güncelleme" anahtarı OFF görünüyor (`wf-updates9.png`). Kalıntının kök nedeni (System32\Tasks altındaki kısıtlı ACL) yönetici olmadan doğrulanamadı; UAC istemi yüzünden RunAs denemesi yapılmadı.

## 2. Kaldırma (TAMAMLANDI — 01.01.2027)

- Tüm uygulamalar (`plugins/rust-settings/src/ext/apps.rs`): `QuietUninstallString` önceliği (`pick_uninstall`), `WindowsInstaller` MSI için `MsiExec.exe /X{guid} /qn`, `SystemComponent`/`NoRemove`/`ParentKeyName` ve yama (`ReleaseType=Update/Hotfix/Security`) filtresi; `Cmd::Uninstall` iki tık onayı; `ext/uninstall.rs` `CreateProcessW` → `ERROR_ELEVATION_REQUIRED` ise `ShellExecuteExW("runas")`; `watch_uninstall` kaldırma sonrası liste tazeliyor. ADR-0001 için `Uninstall` ayrı dosyaya taşındı.
- WinForge özel kaldırma: `WinForge Updates` sayfasında "WinForge'u kaldır" satırı → `Cmd::RemoveWinForge` → onay (`once_more`) → `rows/winforge_remove.rs` `run_elevated_hidden("rollback --yes")` (UAC); sonuç iletişim kutusu + `WM_CLOSE`. Kanal seçimi: `Op::WinForgeChannel` → `WinForge.exe autoupdate channel developer|stable` → `channel.rs` `AutoUpdateChannel`; CLI `autoupdate channel` kolları. ARP'ye `QuietUninstallString` yazılıyor; `updater_sync` kendi kaldırmasında kalan dosyaları `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)` ile işaretliyor.
- Doğrulama: `rust-settings` 239 test geçti, clippy temiz; tüm `plugin-launcher` test hedefleri (25 hedef) geçti; `check-adr-lines` 0; `check-zh-tw` 0. Canlı UAC ile kaldırma denenmedi (kurulu WinForge silinirdi); `channel` CLI yolu HKLM yazımı için yönetici gerektirir.

## 3. UI ve özellikler (TAMAMLANDI — 01.01.2027)

- **Uygulamalar sıralama etiketleri (tr)**: `rows/system.rs` — `AppOrder::{Date,Size,Name}` tr metinleri "kurulum tarihi/boyut/ad" (diğer dillerdeki "по…/+göre" kalıbıyla tutarsız) yerine "Tarihe göre / Boyuta göre / Ada göre" oldu.
- **Güncelleme geçmişi (yeni özellik)**: `rows/winforge_history.rs` — `%ProgramFiles%\WinForge\update-history.txt` (`ts|channel|version|ok/fail|note`) ayrıştırılır, en yeni 5 deneme "Güncelleme geçmişi" başlığı altında `tarih · sürüm` / `Başarılı|Başarısız` satırlarıyla gösterilir; dosya boşsa bölüm çizilmez. `winforge_updates.rs` `rows.extend(history_rows())`. Saat `SystemTimeToTzSpecificLocalTime` ile yerel saat dilimine çevrilir (UTC başarısızsa dönüşüm son çare). Update paneli (`src/ui/update_view.rs:84`) da `update::format_time_local` kullanır (`src/update/history.rs`). Testler: ayrıştırma/bozuk satır atlama, UTC tarih dönüşümü.
- **Doğrulama (canlı)**: `wf-updates9.png` — "Kurulu sürüm v0.9.0", 404 durum mesajı, 3 anahtar OFF, "WinForge güncellemelerini denetle", "WinForge'u kaldır" ve geçmiş satırları `2027-01-01 21:08 / 20:08 / 19:08 · v0.9.0 · Başarısız` (UTC 18:08 → yerel 21:08). `scripts\shot-window.ps1` 800 ms bekliyor ve sayfa açılış solması sırasında yakalıyor (wf-updates5–8 soluk); bu betik kusuru, kod regresyonu değil.
- **Doğrulanamayanlar**: wiztree görüntüsü alınamadı (yönetici gerekir); yeni bir güncelleme sürümü yayında olmadığı için başarılı güncelleme akışı canlı denenmedi (404).

## 4. Hatalar (TAMAMLANDI — 01.01.2027)

- Bilinen uyarı yok: `installed_launcher` `src/install/lnk.rs` → `src/install/explorer/mod.rs` (private `fn`) taşındı (bağımsız `installer-lnk` test hedefinde dead_code uyarısı veriyordu); `rtaskmgr-win32 selected_keys` ve `src/update/net.rs:2` temizlendi.
- Son test turu (01.01.2027): `cargo clippy -q -p rust-settings --tests --no-deps`, `-p plugin-launcher --tests`, `-p rtaskmgr-win32 --tests` → 0 uyarı; `cargo test -p rust-settings --bin rust-settings` → 244 passed / 0 failed / 7 ignored; `cargo test -p winforge-common` → 382 passed / 0 failed / 5 ignored; 29 `plugin-launcher` `--test` hedefi (install-task, update-manifest, update-swap, update-proxy, install-journal, explorer-service-settings, explorer-service-state, explorer-guests, cli-list, cli-wintools, ui-wintools-state …) tek tek rc=0; `check-adr-lines.py` 0 ihlal; `check-zh-tw.py` 0 hata.
- Her düzeltmeden sonra ilgili paket `clippy --tests` + `test`.
