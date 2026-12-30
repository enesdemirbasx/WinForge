# M16 ve M17 Kod Düzeyi Denetim (2026-12-30)

Bu belge M16 (kurtarma / geri alma) ve M17 (yalnız GUI yönetimi) maddelerinin kod okumasıyla denetimidir.
Canlı Windows testleri M19 kapsamındadır; burada yalnız kodda karşılığı olanlar işaretlenir.

## M16 — kurtarma ve geri alma

| Madde | Durum | Kanıt |
|---|---|---|
| Merkezi işlem günlüğü | Var | `src/history.rs` (`%ProgramData%\plugin-launcher\history.txt`, `KEEP = 50`, satır başına bir çalıştırma) |
| Transaction ID | Var (kurulumcu işlemleri) | `history::new_id` (`<unix-sn>`), `save_history` çağrıları `src/ui/actions.rs:129`, `src/ui/manage.rs:64` |
| Transaction ID (kayıt defteri/servis günlüğü) | **Boşluk** | `src/tx.rs` (`Tx`, `Change`, `Applied`, `rollback`, `left_alone`) yazılı ve testli ama `src/main.rs:16` içinde `#[allow(dead_code)]`; `src/install/journal/` kayıtları ID taşımıyor (`applied|...` satırı ne yazıldığını taşır, kimliği değil); `Applied`/`same`/`old_state` artık `winrust_common::journal` içinde |
| Rollback yalnız kendi değiştirdiğini geri alsın | Var (journal + debloat) | Journal `applied|...` satırı yazılanı taşır; `ops::restore_checked_with` yalnız güncel değer hâlâ bizim yazdığımızsa eski değeri yazar, eski değerdeyse sessizce geçer, elle değişmişse `soft` uyarısıyla dokunmaz (`0ed1d050`, `install-journal` 14 test). Debloat undo'su aynı kuralı `plugins/debloat/src/ours.rs` ile uygular (`bb266c3a`, 27 test). `applied` satırı olmayan eski journal'lar koşulsuz geri yazılır |
| Kaldırılınca orijinal değerler | Var | `src/install/mod.rs:198` `rollback()`, her eklentinin `actions.1` geri alma işlevi; journal eski değerleri saklar |
| Explorer çökerse kurtarma | Var | `winrust_common::settings::ensure_explorer_shell()` (`src/recover.rs::fix_shell`) |
| topbar çökerse görev çubuğu geri | Var (kod okuma) | `ensure_explorer_shell()` Explorer kabuğunu ve görev çubuğunu başlatır; `fix_shell` Winlogon `Shell` değerinde yalnız `rs-shell.exe`/`rust-explorer.exe` varsa siler (`recover_rules::shell_is_ours`) |
| Kurtarma paneline erişim | Var | Task Manager Center sayfası `section:rec` / `rec:run` → `sys::run_recover()` (`%ProgramFiles%\WinRust\WinRust.exe` ya da `WinRust Updater.exe`, `ShellExecuteW("runas", "recover --yes")`); ayrıca `WinRust.exe recover --yes` CLI |
| Son raporun GUI'de görünmesi | Var | `recover` raporu `%ProgramData%\WinRust\recover-report.txt` dosyasına yazar (`recover_rules::report_path`); Center `rec:run` satır açıklamasına eklenir (`center/mod.rs::last_report`) |
| Defender/SmartScreen/Firewall gizlice kapatılmaz | Var (kod okuma) | `recover.rs::security_note` yalnız `winrust_common::reg::get_dword` okur, hiçbir yazma yok; `SECURITY` listesinde Firewall anahtarı yok; profillerde `EXPLICIT_ONLY` (`defender`, `vbs`) yalnız açık onayla |
| Masaüstü erişilemez kalmaz | Kısmen | `fix_shell` + `ensure_explorer_shell`; Explorer kapalıysa başlatır. Ayrı "kurtarma paneli" penceresi (uygulama dışından, Ctrl+Alt+Del → Task Manager → rtaskmgr açıksa Center) yalnız rtaskmgr açılabilirse erişilir; bağımsız kurtarma penceresi yok |

### Sıradaki M16 işi

1. `src/install/journal` kayıtlarına transaction ID ekle ve `tx::Tx::rollback`'i `install::rollback` içine bağla (`#![allow(dead_code)]` kaldır). Değer koruma kuralı journal (`applied`) ve debloat undo'sunda hazır.
2. Bağımsız kurtarma penceresi ya da `WinRust.exe recover` için masaüstünden erişilebilir kısayol (GUI).

## M17 — yalnız GUI yönetimi

| Madde | Durum | Kanıt |
|---|---|---|
| Ekleme/kaldırma GUI'den | Var | `src/ui/manage.rs::toggle` / `enable_component` / `disable_component`; rtaskmgr Center Purge bölümü (`center/purge.rs`, `purge_rows.rs`, `purge_act.rs`) |
| CLI yalnız betikler için yardımcı | Var | `src/cli.rs`; GUI çalıştırınca kullanıcı CLI'ya zorlanmaz |
| Gizli PowerShell/CMD penceresi açmama | **Kısmen** | Kurucu kendi yardımcı komutlarını `CREATE_NO_WINDOW` (`0x0800_0000`) ile görünmez çalıştırır: `src/install/mod.rs:54` (kısayol), `:132` (geri yükleme noktası), `src/install/shell.rs:19`. Bunlar kullanıcıya gösterilen gizli pencereler değil, kurucunun kendi iç komutlarıdır; rtaskmgr tarafında `boost/mod.rs:256` (debloat), `center/purge.rs:133`, `data/mod.rs:333`, `startup/mod.rs:154`, `sys/launch.rs:45` aynı yolla çalışır. Talimatın harfiyen yorumuyla "hiç pencere açmama" hedefi için bu çağrıların Win32 API ile değiştirilmesi gerekir (kısayol: `IShellLinkW`, geri yükleme noktası: `SystemRestore` API'si). |
| Kullanıcı adına gizlice güvenlik onayı geçme | Yok (kod okuma) | UAC gereken işlemler `ShellExecuteW("runas")` ile açık onay ister (`sys/launch.rs::relaunch_as_admin`, `run_recover`) |
| Kaldırma öncesi Dry Run + tek tek listeleme | Var | `center/purge_act.rs` onay metni silinecekleri listeler; `--only` dry-run |
