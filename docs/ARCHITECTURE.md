# M0 — Mimari Belgesi (ARCHITECTURE)

Kaynak: `docs/agents/architecture.md`, `docs/agents/build-and-test.md`, `Cargo.toml`, `src/install/AGENTS.md`.

## 1. Genel yapı

```
WinForge.exe (= plugin-launcher.exe, yönetici)
 ├─ src/main.rs        PLUGINS tablosu (12 girdi) + paylaşılan durum
 ├─ src/cli.rs         komut satırı: list, install, update, uninstall, rollback, try, autoupdate…
 ├─ src/ui/            pencere: bileşen masası (desk.rs, layout.rs, wintools_state.rs)
 ├─ src/update/        kendini güncelleme: manifest.rs, swap.rs, schedule.rs, stage2.rs, release_targets.rs
 ├─ src/install/       her eklenti için Windows değişikliği ve geri alma (mod.rs, journal.rs, session.rs,
 │                     put.rs, search.rs, taskmgr.rs, topbar.rs, trial.rs, lyrics.rs, sid.rs, shell.rs,
 │                     explorer/, tools/)
 └─ payload.txt → build.rs (embed-resource) → gömülü exe'ler
         │ (kurulumda Program Files altına yalnız yöneticinin erişebildiği geçici klasöre çıkarılır)
         ▼
 plugins/* (bağımsız exe'ler) ← dosya, named pipe, kayıt defteri, ortak crate
 common/  (winforge-common)   ← t! / tf! çeviri, stil, reg, svc, proc, MFT, shortcuts, launch, settings,
                               dwrite, content, extract, mods, store, journal biçimi…
```

- Tek Cargo workspace (`target\`), **hariç** iki proje: `plugins/rust-search` (`panic = "unwind"` zorunlu,
  kendi `target\` ve `Cargo.lock`'u) ve `vendor/rust-glass` (wgpu/winit tabanlı ayrı proje).
- Yayın profili: `opt-level = "s"`, `lto = "thin"`, `panic = "abort"`, `strip = true`; `rs-du`,
  `rust-explorer`, `topbar`, `rust-glass` için `opt-level = 3`.

## 2. Bileşenler ve sistem entegrasyonu

| Eklenti (PLUGINS) | Exe | Ne yapar | Sistem entegrasyonu |
|---|---|---|---|
| `topbar` | `topbar.exe`, `reshell.exe`, `oxid-settings.exe`, `rusty-lyrics.exe` | Windows 11 tarzı alt çubuk, stiller, başlatma/tepsi/önizleme | Standart görev çubuğunu gizler; reshell kısayolları (Win+D/E/I…); PowerShell profil bloğu (`profile.ps1`); `try` modu 15 dk geçici çalışma; `--restore` geri getirir |
| `rust-explorer` | `rust-explorer.exe`, `rs-shell.exe` | Dosya yöneticisi, masaüstü ve kabuk yedeği | Explorer'ı kabuk olarak devre dışı bırakır (`rs-shell --overlay`), klasör işleyici kayıtları, servis kırpma — **ayrı onay ile** |
| `rust-explorer-app` | `rust-explorer.exe` | Yalnızca dosya yöneticisi (bulk dışı) | Sadece Program Files + Başlat menüsü kısayolu; Explorer'a dokunmaz |
| `rust-search` | `rs.exe`, `rs-launcher.exe` | NTFS MFT + USN journal, named pipe, Alt+Space başlatıcı, mod sistemi | Zamanlanmış görev (servis), WSearch devre dışı (switch ile korunabilir), SearchHost engeli, görev çubuğu arama kutusu |
| `rtaskmgr-win32` | `Task manager.exe`, `rs-du.exe`, `debloat.exe` | Görev yöneticisi (7 sayfa, Speed profilleri), disk temizleyici | `taskmgr.exe` için IFEO Debugger; sistem dosyası değişmez |
| `rust-settings` | `rust-settings.exe`, `rs-wallpaper.exe` | Ayarlar uygulaması (18 bölüm: Sistem, Görüntü, Ses, Ağ, Wi-Fi, Bluetooth, VPN, Proxy, Güç, Depolama, Uygulamalar, Güncelleme, Kişiselleştirme, Güvenlik, Gizlilik, Kısayollar, Hakkında; Sistem ve Gizlilik yeni eklenen iki sayfa) | Win+I ve `ms-settings:` adreslerini karşılar; canlı duvar kağıdı `wallpaper.txt` |
| `rust-shortcuts` | `rust-shortcuts.exe` | Kısayol ayar arayüzü | `%APPDATA%\WinForge\shortcuts.txt` (ortak `common::shortcuts`) |
| `wintools` | `wintools.exe` | Notepad, Hesap Makinesi, regedit, Olay Görüntüleyici, Aygıt Yöneticisi, Disk Yönetimi, Medya Oynatıcı, bildirimler | Kayıt defteri üzerinden sistem araçlarını değiştirme (dosya değiştirmez), bulk dışı |
| `wiztree` | `wiztree.exe` | MFT tabanlı disk kullanım haritası | Başlat menüsü kısayolu, yönetici olarak çalışır |
| `photoview` | `photoview.exe` | WIC fotoğraf görüntüleyici, EXIF döndürme | "Birlikte aç" kaydı (varsayılan yapmaz) |
| `debloat` | `debloat.exe` | Telemetri, Copilot, Recall, reklam, Edge arka planı kapatma | Servis + ilke kayıtları; eski değerler `%ProgramData%\winforge-debloat\undo.txt`; bulk dışı |
| `purge` | `purge.exe` | Hazır Store uygulamaları ve telemetri görevlerini kaldırma | **Geri alınamaz**, açık onay (`--ask`), bulk dışı |

## 3. Değişiklik günlüğü (journal) ve geri alma

- `src/install/journal.rs` + `common/src/journal.rs`: her sistem değişikliğinden **önce** eski değer
  `%ProgramFiles%\WinForge\journal\<plugin>.txt` dosyasına yazılır (`Journal::set_reg` ve benzerleri).
- `uninstall` bu dosyayı oynatarak özgün durumu geri yükler. İlk kurulum başarısız olursa anında geri alınır;
  güncellemede çalışan kopya bozulmaz.
- Ölümcül olmayan sorunlar `soft(what, result)` ile uyarı sayısına ve `%ProgramData%\plugin-launcher\install.log`
  (UTF-8) dosyasına gider. Başarı: `<plugin>: updated|installed`, hata: `ERROR` / `ОШИБКА`.
- `rollback` ters sırayla çalışır: önce `rust-explorer` (Explorer'ı kapattı), sonra `topbar`.
- `src/install/session.rs`: UAC'yi başka bir yönetici yanıtladıysa HKCU yazımları `HKU\<SID>` üzerinden gerçek
  kullanıcıya gider; kullanıcı belirlenemezse kurulum hiçbir şey yazmadan durur.

## 4. Güncelleme

- SYSTEM zamanlanmış görevi `WinForge-update` saatte bir `WinForge.exe autoupdate watch` çalıştırır (bir kontrol eder çıkar).
- GitHub son sürümünün **imzalı** manifesti okunur (ed25519-dalek, `update-key.pub`, imzalama `tools/winforge-sign`).
- Yalnız değişen exe'ler indirilir; çalışan exe önce `<ad>.exe.old` olarak yeniden adlandırılır, sonra yenisi
  kopyalanır. `src/update/{manifest,swap,schedule,stage2,release_targets}.rs`.

## 5. Ortak veri yolları

| Yol | İçerik |
|---|---|
| `%ProgramFiles%\WinForge\journal\` | Değişiklik günlüğü |
| `%ProgramData%\WinForge\` | `style.txt`, `lang.txt`, `themes.txt` |
| `%ProgramData%\WinForge\lang.txt` | Dil (15 dil: `Lang` enum'u `common/src/i18n.rs`) |
| `%APPDATA%\WinForge\` | `wallpaper.txt`, `shortcuts.txt`, `search-exclude.txt` |
| `%ProgramData%\plugin-launcher\install.log` | Kurulum günlüğü (UTF-8) |
| `%LOCALAPPDATA%\WinForge\` | `<ad>-crash.log`, `vulkan-crash.txt` |

## 6. Stiller ve diller

- 13 görünüm (`common/src/style/mod.rs`): Normal, Terminal, Dock (Floating Dock), Tiling, White Road, Ruby,
  Sakura, Lagoon, Win98, Win7, Oxid (macOS Liquid Glass, `rust-glass`), ayrıca açık/koyu varyantlar.
  `style()` programın kendi görünümü, `bar_style()` çubuğun görünümü; `WINFORGE_STYLE=<ad>` tek süreçte önizleme.
- Stil değişimi pencere mesajıyla yayılır; programlar yeniden çizer.
- **15 dil** (`common/src/i18n.rs` `Lang`): en, ru, ja, pt, zh, cs, es, de, fr, tr, zh-TW, ko, uk, ar, pl
  (Polonyaca `pl:` kolları bu oturumda 15. dil olarak eklendi; `__lang!(pl) => Lang::Pl`, `lang_of_langid`
  `0x15`). Eksik çeviri İngilizceye düşer. `t!` / `tf!` derleme zamanında denetlenir; birim testler Rusça
  beklenir (`lang!()` / `en!()`).
- **RTL (kısmi)**: `common/src/rtl.rs` — `ex_style` / `apply_with` / `apply(hwnd)` Windows `WS_EX_LAYOUTRTL`
  (0x0040_0000) uzantı stilini uygular; Arapça seçilince Win32 iletişim kutuları ve liste pencere stili taşıyan
  pencereler aynalanır. Pencere oluşturulurken ve `style::msg()` alındığında `rtl::apply` çağrılır
  (`src/ui`, `rust-settings`, `rust-shortcuts`, `rusty-lyrics`, `photoview`, `wiztree`, `wintools`,
  `rust-explorer`, `rust-search`, `rtaskmgr-win32`). D2D/Surface ile elle çizilen düzenler (topbar çubuğu,
  flyout'lar, topbar ayarları) aynalanmaz — `i18n.rs:25` notu gereği bu ayrı bir düzen değişikliğidir.

## 7. Test ve kalite düzeni

- `scripts\check.ps1` (clippy uyarıları hata + testler; workspace + `plugins/rust-search`).
- Kök paket `test = false` (manifest yönetici ister); 21 ayrı `[[test]]` hedefi kök `Cargo.toml` içinde, ayrıca
  `tests/update_engine.rs` ve `tests/moderation/*.mjs` (Node).
- `scripts\check-adr-lines.py`: ADR-0001 300 satır sınırı, `GRANDFATHERED` listesi.
- `scripts\shot-window.ps1` / `shot-all.ps1`: pencere ekran görüntüleri `target\shots`.
- `scripts\bench.ps1`: ölçüm; README benchmark'ları yalnız yeni gerçek ölçümle değişir.
- Kod el ile biçimlendirilmiş; `cargo fmt` çalıştırılmaz.
- CI: `.github/workflows/build.yml` (derleme/test), `store-manifest.yml`, `moderation-tests.yml` vb.

## 8. Bilinen sınırlar (`docs/agents/architecture.md`, `docs/known-issues.md`)

- NTFS MFT okuyucu: attribute list'leri izlenmez, dış kayıtlar birleştirilir, klasör dizini boyutları sayılmaz,
  hard link bir kez sayılır, reparse noktaları izlenmez, `$BadClus` hariç.
- Dizin yürüyüşü (ReFS/FAT/exFAT): hard link'ler dizin girdisi başına sayılır, ReFS blok klonları toplamı
  fiziksel kullanımı aşabilir, erişilemeyen klasörler uyarıyla atlanır.
- Bilinen açık sorun: Explorer değiştirildiğinde Microsoft Pinyin aday penceresi (Windows 10, #1120) — çalışma
  yolları belgelenmiş (legacy Pinyin ilkesi veya native desktop modu).
- `src/install/` canlı sistemde uçtan uca çalıştırılmış değil (yazar notu); bu yüzden her kurulum testi VM'de
  ve geri dönüş noktasıyla yapılmalı.
