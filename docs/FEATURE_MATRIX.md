# M0 — Özellik Matrisi (FEATURE_MATRIX)

Talimatın bölümleri ile depodaki karşılıkları. "Durum" yalnızca **kanıtlanmış** şeyi söyler:
`kaynakta var` = kod mevcut, bu oturumda derlenmedi/çalıştırılmadı; `derlendi/test` = M1 sonrası doldurulacak.

## Genel

| # | Talep | Depodaki karşılık | Durum |
|---|---|---|---|
| 1 | Kaynaktan derlenebilir | Cargo workspace + `scripts\build-all.ps1` | kaynakta var; derleme M1'de |
| 2 | Tek yükleyici / bileşen seçimi / sıra | `src/main.rs` PLUGINS (4 grup, `bulk` bayrağı), `selection.rs`, kurulum sırası topbar→rust-explorer | kaynakta var |
| 3 | Journal / rollback / 15 dk try | `src/install/journal*`, `rollback()`, `trial.rs`, `cli.rs` `try` | kaynakta var |
| 4 | İmzalı manifest otomatik güncelleme | `src/update/` + ed25519 + `update-key.pub` + `tools/winforge-sign` | kaynakta var |
| 5 | 15 dil, Türkçe eksiksiz, RTL, fallback | `common/src/i18n.rs` `Lang` **15 dil**: en, ru, ja, pt, zh, cs, es, de, fr, tr, zh-TW, ko, uk, ar, **pl**; `pl` için `tables.rs` 165 anahtar, `shortcuts/catalog.rs` 87 kısayol, `rust-search` `KNOWN` 56 + `SETTINGS` 2, `t!` çağrılarında `pl:` kolları | 15 dil tamamlandı; eksik kol İngilizceye düşer; `ar` için **RTL kısmi**: `common/src/rtl.rs::apply` (`WS_EX_LAYOUTRTL`) tüm GUI pencerelerinde çağrılıyor, topbar D2D yüzeyi bilinçli hariç; Türkçe kol tamam; `README.pl.md`/`ROADMAP.pl.md` mevcut |
| 6 | 13 tema | `common/src/style/mod.rs` (Normal, Terminal, Dock, Tiling, White Road, Ruby, Sakura, Lagoon, Win98, Win7, Oxid = Mac, + açık/koyu) | kaynakta var; görsel doğrulama M12'de |
| 7 | Win32/MSVC/Rust stable | rustc 1.101 kuruldu, edition 2024, `windows`/`windows-sys` | araç hazır, MSVC linker M1'de doğrulanacak |

## Bileşenler

| # | Talep | Depodaki karşılık | Dosya/Satır | Durum |
|---|---|---|---|---|
| 8 | topbar / görev çubuğu / Start / tepsiler / önizleme / çoklu monitör | `plugins/topbar` + `ReShell` | 404+4 dosya, ~80.700 satır | kaynakta var |
| 9 | ekran görüntüsü / kayıt | topbar ekran yakalama aracı (snip, OCR, bölge, kayıt Win+Shift+R) | topbar içinde | kaynakta var |
| 10 | rust-explorer: sekmeler, ZIP/7z/RAR/TAR, iptal edilebilir kopyalama | `plugins/rust-explorer` (+ `picker`): kendi ZIP motoru `zipx/`; **7z**: `sevenz-rust2 0.25.0`; **TAR (gz/bz2/xz/zstd) ve RAR**: `jobs/tar_rar.rs` — Windows'un `archiveint.dll` (libarchive) DLL'i `LOAD_LIBRARY_SEARCH_SYSTEM32` ile yüklenir | 230 dosya, 44.803 satır; `fences/` 21 dosya | kaynakta var (ZIP/7z/TAR/RAR); RAR/libarchive sınırı: bazı sağlama toplamları denetlenmez (dosya başı yorumu); M4'te derleme+testle doğrulanacak |
| 11 | Explorer'ı değiştirme ayrı opt-in | `rust-explorer` (kabuk) ve `rust-explorer-app` (yalnız uygulama) ayrı; `rx_install` uyarısı | `src/install/explorer/`, `src/main.rs` | kaynakta var |
| 12 | rust-search: MFT, ReFS, içerik araması, mod sandbox | `plugins/rust-search` (ayrı proje) + `common/src/mft*`, `content/`, `mods` (Rhai sandbox) | 52 dosya, 12.085 satır | kaynakta var |
| 13 | rtaskmgr: 7 sekme + Speed profilleri | `plugins/rtaskmgr-win32` (IFEO Debugger), `rs-du`, `debloat` | 79 dosya, 15.422 satır | kaynakta var |
| 14 | rust-settings bölümleri | `plugins/rust-settings` (`state.rs:52` `PAGE_KEYS`: **18 bölüm**; Sistem ve Gizlilik sayfaları eklendi) | 120+ dosya | derlendi/test; ekran görüntüsü `target/shots/settings-latest.png` |
| 15 | wiztree, photoview | `plugins/wiztree`, `plugins/photoview` | 879 + 2.357 satır | kaynakta var |
| 16 | wintools (Notepad, Calc, Regedit, Event Viewer, Device Manager, Disk Mgmt, Player, bildirimler) | `plugins/wintools` | 66 dosya, 11.508 satır | kaynakta var |
| 17 | Kısayol yöneticisi | `plugins/rust-shortcuts` + `common::shortcuts` | 1.664 satır | kaynakta var |
| 18 | Mod mağazası | `common::store`, `common::mods`, `mods/`, `scripts\sign-mods.ps1` | — | kaynakta var |
| 19 | Wallpaper Engine / canlı duvar kağıdı | `plugins/rs-wallpaper`, `common/src/live_wallpaper.rs`, rust-settings | 298 satır | kaynakta var |
| 20 | Terminal teması | `common/src/terminal.rs` | — | kaynakta var |
| 21 | Spotify parçacığı / sözler | `plugins/view-bar-spotify`, `plugins/rusty-lyrics` | 4.395 + 2.726 satır | kaynakta var |
| 22 | Masaüstü çitleri (Fences) | `plugins/rust-explorer/src/fences/` (21 dosya: `mod, window, text, tests, surface, sheet_menu, selection, rename, painting, persist, ole_drop, mirror, lifecycle, merging, layout, item_drag, drop_choice, drag, commands`) — kalıcılık, seçim, sürükleme, aynalanan klasörler, menü, OLE bırakma | rust-explorer içinde | kaynakta var; `rust-explorer --desktop` ile açılır (M4'te doğrulanacak) |
| 23 | Oxid / Liquid Glass | `vendor/rust-glass` + `plugins/oxid-settings` | 14.415 + 826 satır | kaynakta var |

## Güvenlik ve yönetişim

| # | Talep | Depodaki karşılık | Durum |
|---|---|---|---|
| 24 | Registry / IFEO / Görevler / Servis / Başlangıç / Kabuk / dosya ilişkileri / global kısayollar entegrasyonu | Her eklentinin `src/install/*.rs` dosyası; journal ile geri alma | kaynakta var |
| 25 | Geri alınamaz özellikler işaretli, varsayılan kapalı, açık onay | `purge`: `bulk: false`, IRREVERSIBLE uyarısı, `--ask` YES onayı; `debloat`: `bulk: false`, `--undo` | kaynakta var |
| 26 | Güvenlik yazılımlarını atlatmama, obfuscation yok, gizli veri yok | Kaynakta telemetri/obfuscation yok; ağ yalnız GitHub güncelleme + mod fetch (ilke onaylı) | kaynak incelemesi sürüyor (SECURITY_AUDIT.md) |
| 27 | Sistem dosyalarını doğrudan silmeme/değiştirmeme | `wintools`, `rtaskmgr` kayıt defteri yönlendirmesi kullanır, sistem dosyası değiştirmez; `purge` yalnız Store uygulamaları | kaynakta var |
| 28 | İmza yoksa imzalı göstermeme, SmartScreen/AV gizlememe | README'de imzasız exe uyarısı; `CODE_SIGNING.md` | uyumlu |

## Test ve kalite

| # | Talep | Depodaki karşılık | Durum |
|---|---|---|---|
| 29 | Birim/entegrasyon/E2E ayrımı | 21 `[[test]]` (kök `Cargo.toml`) + workspace birim testleri + `tests/update_engine.rs` + `tests/moderation/*.mjs` (Node/JS moderasyon testleri); E2E VM'de QA listesi (`qa.md`) | birim testler M1'de çalıştırılacak; E2E VM yok |
| 30 | Performans iddialarını ölçmeden kopyalamama | `scripts\bench.ps1`; README tablosu ölçüm sonrası güncellenir | ölçüm M15'te |

## Boşluklar (geçmişten bugüne dürüst durum)

- **Masaüstü çitleri (Desktop Fences)**: **kaynakta mevcut** (`plugins/rust-explorer/src/fences/`, 21 dosya);
  ilk taramadaki "yok" notu düzeltildi. Çalışma durumu M4 derleme/test turunda doğrulanacak.
- **7z/RAR/TAR**: **kaynakta mevcut** — ZIP `zipx/` (kendi motor), 7z `sevenz-rust2 0.25.0`, TAR/RAR
  `jobs/tar_rar.rs` (`archiveint.dll` / libarchive). RAR yazma (oluşturma) desteği kodda aranacak; arşiv
  *açma* kodda var. M4'te doğrulanacak.
- **Arapça RTL**: `common/src/rtl.rs::apply` (`WS_EX_LAYOUTRTL` + ayna bayrağı) her GUI penceresinde çağrılıyor
  (topbar D2D/BitBlt yüzeyi hariç; `i18n.rs` eski yorumu güncellendi). Kısmi: pencere düzeni aynalanıyor, özel
  çizimli metin hizaları tümüyle gözden geçirilmedi.
- **Dil sayısı**: `Lang::Pl` eklendi; 15 dil kodu ve metin tablolarında (165 anahtar + kısayol/arama listeleri)
  tamamlandı; eksik kalan anahtar tabloda listelenmişti, `pl` taraması 0 eksik verdi.
- **ARM64**: ROADMAP "kaynaktan yerel ARM64 derlenebilir" diyor; bu oturum x64.
- **Sanal makine**: yok; E2E kurulum/kaldırma testleri kullanıcının ortamında veya bir VM'de ayrıca yapılmalı.
