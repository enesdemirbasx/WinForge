# WinForge Ultimate — Yükleyici Tasarımı (M0)

Tarih: 29.12.2026. Tek EXE: `plugin-launcher.exe` (build çıktısı **WinForge Ultimate Installer.exe** adıyla
kopyalanır). Bileşen payload'ları `build.rs` ile exe içine gömülüdür (`payload.txt`).

## 1. Mevcut yapı (değişmeyecek çekirdek)

- `src/main.rs` — `PLUGINS` tablosu (12 kayıt, `group`, `bulk`, `warn`), `refresh()`,
  `SELECTED`, `INSTALLED`, `STALE`.
- `src/selection.rs` — `plan()` bağımlılık sırası; `src/task.rs`, `src/install/*` — her bileşenin
  değişiklikleri ve geri alma; `src/update/*` — imzalı manifest, swap, zamanlayıcı.
- `src/ui/` — `desk.rs` (kart çizimi), `layout.rs` (sabit yerleşim), `state.rs` (seçim/diff),
  `actions.rs` (iş parçacığı + `apply_steps`), `input.rs` (tıklama/klavye), `paint.rs`/`draw.rs` (GDI+).
- CLI: `cli.rs` (`list`, `install`, `update`, `uninstall`, `rollback`, `try`, `autoupdate`).

## 2. Yeni katmanlar (M1/M3/M4/M16)

| Modül | Sorumluluk | Bağımlılık |
|---|---|---|
| `src/preflight.rs` | Kurulum öncesi kontroller: Windows sürümü (`RtlGetVersion`), mimari, yönetici (`elevated()`), payload dosyaları, disk alanı (`GetDiskFreeSpaceExW`), sistem koruması (`SRService`/`vssadmin` yok, WMI değil: `HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore` + `SRClient` DLL varlığı), çakışan süreç (ör. başka `rust-explorer`/`topbar` çalışıyor). Sonuç: `Vec<Check{ level, ok, text }>`; engelleyici değilse uyarı. | `windows-sys`, `install::elevated` |
| `src/history.rs` | Kalıcı işlem geçmişi: `%ProgramData%\plugin-launcher\history.jsonl` (satır başına `{id, ts, action, items:[{name, ok, err}], rolled_back}`). Transaction ID = `ts` + sayaç. `load()`, `append()`, `last()`. UI'da "History" sayfası ve "Retry failed" düğmesi. | `serde_json` (workspace'te var) |
| `src/tx.rs` | Transaction sarmalayıcı: `begin(action, items)` → öncesi kayıt (`journal/ops.rs` zaten bileşen bazlı tutuyor) → adımlar → başarısızlıkta `rollback` çağrısı → `history::append`. Yalnız kendi yazdığı değerleri geri alır (journal şemasına `tx` alanı eklenir). | `journal`, `install` |
| `src/ui/groups.rs` | 10 grup başlığı ve kart sıralaması: `GROUPS: [&str; 10]`, `card_group(name) -> u8`. Mevcut `layout::place` koordinatları `place_in_group` ile grup bandına taşınır; `tests/installer_desktop.rs` çakışma testi korunur. | `layout`, `main::PLUGINS` |
| `src/ui/status.rs` | 12 durum hesabı: `enum CardState { NotInstalled, Selected, Installing, Installed, Running, Stopped, Disabled, UpdateAvailable, Updating, Removing, Failed, NeedsRestart }`; kaynaklar: `INSTALLED`, `STALE`, `STEPS`, `RESULTS`, `prefs::disabled()` (yeni dosya `%ProgramData%\plugin-launcher\disabled.txt`), süreç kontrolü (`CreateToolhelp32Snapshot`). `desk::look` bu duruma devreder. | `main`, `state`, `history` |
| `src/ui/manage.rs` | M3 yönetim eylemleri: `enable(name)`, `disable(name)` (süreç kapat → değişiklikleri belirle → orijinali geri yükle → durdur), `start(name)`, `stop(name)`. `disabled.txt` + journal kullanır. | `install`, `tx` |
| `src/ui/history_page.rs` | GUI'de geçmiş sayfası (son 20 kayıt, başarısızı yeniden dene). | `history`, `desk` |

## 3. Arayüz akışı

1. **Açılış**: `refresh()` → `preflight::run()` (arka planda) → sistem bilgisi şeridi (Windows sürümü,
   mimari, RAM/disk, yönetici durumu). Engel varsa "Install" devre dışı + neden başlıkta
   (`headline`).
2. **İlk kurulum**: hiçbir bileşen kurulu değilse `reset_selection()` sistem algısıyla uyumlu bileşenleri
   seçer (mevcut `preselected`); uyumsuzsa kart kapanır.
3. **Seçim**: her kartta durum sözcüğü 12 durumdan biri; `Running/Stopped` için küçük nokta rengi.
   Değişiklik özeti başlıkta: "3 will be installed, 1 will be removed".
4. **Çalıştırma**: `actions::start` → `tx::run` → adım adım ilerleme; işlem sırasında pencere kapanma
   engeli (`WM_CLOSE` → `BUSY` ise onay diyaloğu). Hata bağımsız devam; sonuç sayfasında ✓/✗ listesi ve
   "Retry failed".
5. **Yönetim (M3)**: `plugin-launcher.exe` zaten açıkken kurulu bileşenler `Installed`/`Enabled` ayrı
   gösterilir; tıklama menüsü: Start / Stop / Disable / Enable / Update / Remove / Settings.

## 4. Kurallar ve kısıtlar

- ADR-0001: her yeni `.rs` ≤ 300 satır; `desk.rs` 276 satırdan küçük kalmalı, bu yüzden çizim yardımcıları
  `groups.rs`/`status.rs`'e taşınır.
- Yalnız yönetici izni gerekli işlemde UAC: `plugin-launcher.exe` manifesti `requireAdministrator`
  olduğundan EXE baştan yönetici olur; **bileşen içi (debloat/purge/rtaskmgr) işlemler tekrar UAC
  istemez**. Talimatın "UAC yalnız ilgili işlem için" şartı için ayrı, düşük yetkili bir yönetim penceresi
  (`--manager`) ilerideki bir adımdır; bu M0 belgesinde açık kalem olarak kayıtlıdır.
- Gizli PowerShell/CMD açılmaz; tüm dış çağrılar `CommandExt::creation_flags(CREATE_NO_WINDOW)` ve güvenli
  argümanlarla.
- Sınıflandırıcı/oturum kısıtı: canlı sistemde yönetici gerektiren değişiklik test sırasında uygulanmaz;
  testler birim + `--dry-run` düzeyindedir (M19 VM gerektirir).
