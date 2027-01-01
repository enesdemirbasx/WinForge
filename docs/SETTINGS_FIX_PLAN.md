# Ayar değişikliklerinin uygulanmaması — araştırma ve düzeltme planı

Tarih: 2027-01-01 · Kapsam: "Ayarlar'dan bir özellik değiştirdiğimizde düzgün çalışmıyor" bildirimi.

## 1. Sonuç özeti

Bu bilgisayarda **WinForge değil, upstream WinRust 0.9.1 kurulu**. `rust-settings` bir ayarı değiştirip bar'a haber
verirken `WinForgeReloadBarOpts` mesajı gönderiyor; kurulu `topbar.exe` ise `WinRustReloadBarOpts` dinliyor. Aynı adla
kayıtlı olmayan iki pencere mesajı birbirine ulaşmadığı için ayar dosyaya yazılıyor ama bar yeniden yüklenmiyor.

## 2. Bulgular

| # | Bulgu | Kanıt |
|---|---|---|
| 1 | Kurulu uygulama upstream WinRust 0.9.1 | `C:\Program Files\WinRust\WinRust.exe` (58.183.168 B), `version.txt` = `v0.9.1`, Uninstall kaydı "WinRust" 0.9.1. `C:\Program Files\WinForge` ve `C:\ProgramData\WinForge` yok |
| 2 | Kurulum zaman çizelgesi | `C:\ProgramData\plugin-launcher\history.txt`: 1798732157 (31.12.2026 18:49) fork derlemesi 12 plugin ile kuruldu; 1798736113 (19:55) saatlik autoupdate upstream `HuhDept/WinRust` v0.9.1'i çekip `WinRust.exe` + 19 exe'yi üzerine yazdı; 1798764901 (01.01.2027 03:55) "v0.9.1: güncel" |
| 3 | Mesaj adı uyuşmazlığı | Kurulu `C:\Program Files\topbar\topbar.exe`, `WinRust.exe`, `rust-settings.exe` içinde `WinRustReloadBarOpts`; bizim `payload\topbar.exe` ve `payload\rust-settings.exe` içinde `WinForgeReloadBarOpts`. `plugins/rust-settings/src/topbar_opts/mod.rs` (`reload_topbar`) ve `plugins/topbar/src/bar_state.rs` (`register_bar_msgs`) aynı adı kullanıyor — kendi ikililerimiz arasında tutarlı |
| 4 | Pencere sınıfı uyumu | `plugins/topbar/src/startup.rs:198-202`: sınıf ve pencere adı `wide("topbar")`; `plugins/rust-settings/src/look.rs:54-56`: `FindWindowW("topbar","topbar")`. Kendi derlememizde bar penceresi bulunur |
| 5 | `self_exe()` yokluğu | `common/src/install/mod.rs`: `self_exe()` = `%ProgramFiles%\WinForge\WinForge.exe`. Kurulu değilken `autoupdate_state()` ve `winforge_notify_only_on()` `None` döner; "WinForge otomatik güncelleme" ve "yalnız bildir" anahtarları tıklanınca sessizce hiçbir şey yapmıyordu |
| 6 | Fork'un güncelleme adresi | `src/update/channel.rs:6` artık `https://api.github.com/repos/enesdemirbasx/WinForge/releases?per_page=30`. 18:49 derlemesi rename öncesi upstream adresini kullanıyordu; ezilmenin nedeni bu. Yeni derleme upstream'in üzerine yazmaz |
| 7 | Kurulu WinRust ile yan yana kurulum riski | WinRust'un zamanlanmış görevleri (`reshell`, `rs-launcher`, `rs-overlay`, `rtaskmgr`, `topbar`) ve autoupdate'i ortak plugin klasörlerini (`C:\Program Files\topbar`, `rust-settings`, ...) kullanıyor. WinForge'u kurmadan önce eski WinRust kaldırılmalı, yoksa eski görevler yeni dosyaların üzerine yazabilir |

## 3. Bu turda yapılan kod düzeltmeleri

- `plugins/rust-settings/src/topbar_opts/mod.rs`: `reload_topbar` artık `bool` döner (`false` = bar penceresi yok ya da
  `PostMessageW` başarısız). `write_opt` bu durumda alt çubukta "Bar çalışmıyor: bir sonraki başlatmada uygulanacak"
  notunu gösterir (14 dil). Dosya her durumda kaydedilir.
- `plugins/rust-settings/src/input/mod.rs`: `Op::WinForgeAutoUpdate` / `Op::WinForgeNotifyOnly`, WinForge
  `%ProgramFiles%\WinForge` altında kurulu değilken sessiz kalmak yerine "WinForge, Program Files\WinForge altında
  yüklü değil" notunu gösterir (14 dil).

## 4. Kullanıcının yapması gerekenler / sonraki adımlar

1. **Eski WinRust 0.9.1'i kaldır** (Ayarlar → Uygulamalar → WinRust, ya da `WinRust.exe uninstall`). Güvenlik: kaldırma
   işlemi yönetici (UAC) ister.
2. **Yeni WinForge derlemesini kur**: `dist\WinForge Ultimate Installer.exe` (yönetici/UAC). Kurulum
   `%ProgramFiles%\WinForge\WinForge.exe` yazar; böylece `self_exe()` bulunur, WinForge güncelleme anahtarları çalışır,
   iki taraf da `WinForgeReloadBarOpts` kullanır.
3. Kurulumdan sonra doğrulama: Ayarlar'dan bir bar seçeneğini değiştir → bar anında güncellenmeli; bar kapalıyken
   değiştir → "Bar çalışmıyor…" notu görünmeli.
4. Upstream `HuhDept/WinRust` deposuna hiçbir zaman push yapılmaz; güncellemeler yalnız `enesdemirbasx/WinForge`
   sürümlerinden gelir (`src/update/channel.rs`).
