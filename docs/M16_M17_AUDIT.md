# M16 ve M17 Kod Düzeyi Denetim (2026-12-30)

Bu belge M16 (kurtarma / geri alma) ve M17 (yalnız GUI yönetimi) maddelerinin kod okumasıyla denetimidir.
Canlı Windows testleri M19 kapsamındadır; burada yalnız kodda karşılığı olanlar işaretlenir.

## M16 — kurtarma ve geri alma

| Madde | Durum | Kanıt |
|---|---|---|
| Merkezi işlem günlüğü | Var | `src/history.rs` (`%ProgramData%\plugin-launcher\history.txt`, `KEEP = 50`, satır başına bir çalıştırma) |
| Transaction ID | Var (kurulumcu işlemleri) | `history::new_id` (`<unix-sn>`), `save_history` çağrıları `src/ui/actions.rs:129`, `src/ui/manage.rs:64` |
| Transaction ID (kayıt defteri/servis günlüğü) | Var (`a3b416c9`) | `common/src/journal.rs` formatında opsiyonel `tx|<id>` satırı (`tx_line`, `Record.tx`, `parse_all`); `Journal::open` `history::new_id` biçiminde kimlik üretir, `set_reg`/`set_svc` yeni tx açtığında satırı yazar, başarısız işlem satırı geri keser; `src/tx.rs` `Tx::rollback` journal geri oynatmasında kullanılır (`src/install/journal.rs::play_back`), `src/main.rs:16` `#[allow(dead_code)]` kaldırıldı. Eski journal'lar `tx: None` ile okunur |
| Rollback yalnız kendi değiştirdiğini geri alsın | Var (journal + debloat) | Journal `applied|...` satırı yazılanı taşır; `tx::Tx::rollback` (ve `ops::restore_with`) yalnız güncel değer hâlâ bizim yazdığımızsa eski değeri yazar, eski değerdeyse sessizce geçer, elle değişmişse 13 dilli `left_alone_msg` ile `soft` uyarısı verir ve dokunmaz (`a3b416c9`, `install-journal` 15, `installer-tx` 6 test; servis artık yoksa eski kabul edilir). Debloat undo'su aynı kuralı `plugins/debloat/src/ours.rs` ile uygular (`bb266c3a`, 27 test). `applied` satırı olmayan eski journal'lar koşulsuz geri yazılır (`record_old`) |
| Kaldırılınca orijinal değerler | Var | `src/install/mod.rs:198` `rollback()`, her eklentinin `actions.1` geri alma işlevi; journal eski değerleri saklar |
| Explorer çökerse kurtarma | Var | `winforge_common::settings::ensure_explorer_shell()` (`src/recover.rs::fix_shell`) |
| topbar çökerse görev çubuğu geri | Var (kod okuma) | `ensure_explorer_shell()` Explorer kabuğunu ve görev çubuğunu başlatır; `fix_shell` Winlogon `Shell` değerinde yalnız `rs-shell.exe`/`rust-explorer.exe` varsa siler (`recover_rules::shell_is_ours`) |
| Kurtarma paneline erişim | Var | Task Manager Center sayfası `section:rec` / `rec:run` → `sys::run_recover()` (`%ProgramFiles%\WinForge\WinForge.exe` ya da `WinForge Updater.exe`, `ShellExecuteW("runas", "recover --yes")`); ayrıca `WinForge.exe recover --yes` CLI. Rust Explorer kabuğu kurulurken masaüstüne `WinForge Recovery.lnk` (`recover --yes`) yazılır (`src/install/lnk.rs::recovery_shortcut`, `explorer/mod.rs`), kaldırılınca silinir |
| Son raporun GUI'de görünmesi | Var | `recover` raporu `%ProgramData%\WinForge\recover-report.txt` dosyasına yazar (`recover_rules::report_path`); Center `rec:run` satır açıklamasına eklenir (`center/mod.rs::last_report`) |
| Defender/SmartScreen/Firewall gizlice kapatılmaz | Var (kod okuma) | `recover.rs::security_note` yalnız `winforge_common::reg::get_dword` okur, hiçbir yazma yok; `SECURITY` listesinde Firewall anahtarı yok; profillerde `EXPLICIT_ONLY` (`defender`, `vbs`) yalnız açık onayla |
| Masaüstü erişilemez kalmaz | Var (kod okuma) | `fix_shell` + `ensure_explorer_shell`; Explorer kapalıysa başlatır. Kabuk değişimi kuruluyken masaüstündeki `WinForge Recovery.lnk` (UAC ister) `WinForge.exe recover --yes` çalıştırır; ayrıca Ctrl+Alt+Del → Görev Yöneticisi → rtaskmgr Center → `rec:run`. Canlı test M19'da |

### Sıradaki M16 işi

1. ~~`src/install/journal` kayıtlarına transaction ID ekle ve `tx::Tx::rollback`'i journal geri oynatmasına bağla~~ (`a3b416c9`).
2. ~~Masaüstünden erişilebilir `WinForge Recovery.lnk` kısayolu~~ (`installer-lnk` 2 test; kurulum/kaldırma `explorer/mod.rs`).

## M17 — yalnız GUI yönetimi

| Madde | Durum | Kanıt |
|---|---|---|
| Ekleme/kaldırma GUI'den | Var | `src/ui/manage.rs::toggle` / `enable_component` / `disable_component`; rtaskmgr Center Purge bölümü (`center/purge.rs`, `purge_rows.rs`, `purge_act.rs`) |
| CLI yalnız betikler için yardımcı | Var | `src/cli.rs`; GUI çalıştırınca kullanıcı CLI'ya zorlanmaz |
| Gizli PowerShell/CMD penceresi açmama | Kısmen | Kurucu tarafı Win32 API'ye taşındı (`IShellLinkW`+`IPersistFile::Save` → `src/install/lnk.rs::shortcut`, `SRSetRestorePointW` → `src/install/mod.rs::restore_point`; PowerShell `WScript.Shell`/`Checkpoint-Computer` kalktı, `installer-lnk` 1 test). Kalan: `src/install/shell.rs:19` ve rtaskmgr tarafı (`boost/mod.rs:256` debloat, `center/purge.rs:133` purge, `data/mod.rs:333` test çocuğu, `startup/mod.rs:154` başlangıç öğesi, `sys/launch.rs:45` `schtasks`) PowerShell/CMD değil kendi eklenti exe'lerini ve `schtasks`'ı konsol penceresi olmadan başlatır; `src/install/shell.rs:19` kullanıcının istediği komutları (PowerShell dahil) arka planda çalıştırır. |
| Kullanıcı adına gizlice güvenlik onayı geçme | Yok (kod okuma) | UAC gereken işlemler `ShellExecuteW("runas")` ile açık onay ister (`sys/launch.rs::relaunch_as_admin`, `run_recover`) |
| Kaldırma öncesi Dry Run + tek tek listeleme | Var | `center/purge_act.rs` onay metni silinecekleri listeler; `--only` dry-run |
