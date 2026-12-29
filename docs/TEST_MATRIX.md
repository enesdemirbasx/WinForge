# M13 — Zorunlu test başlıkları (20) ve otomasyon düzeyi

Tarih: 29.12.2026. Bu tablo, talimatın 20 zorunlu test başlığını **otomatik birim/entegrasyon** ile
**gerçek Windows uçtan uca (E2E)** düzeylerine ayırır. "Birim ✅" satırı, o başlığın mantığının testli olduğunu
söyler; **canlı sistemde E2E testi yapılmadığını** değiştirmez (yönetici + VM yok; kullanıcı onayı gerekir).

Kaynak: `scripts/check.ps1` MSVC ile 29.12.2026'da `check: OK`, **3109 passed / 0 failed / 55 ignored** (57 test
hedefi; günlük `target/check-msvc.log`). Bu sayıya `plugins/rust-search` ve kök workspace'in tüm birim/entegrasyon
testleri dahildir (Polonya dili `pl` kolları, RTL `WS_EX_LAYOUTRTL` testleri ve 18 bölümlü rust-settings dahil).

| # | Başlık | Otomatik (birim/entegrasyon) | Gerçek Windows E2E | Sonuç |
|---|---|---|---|---|
| 1 | Temiz kurulum | `install-selection`, `cli-list`, `install-preview` (bileşen seçimi, önizleme) ✅ | VM'de `plugin-launcher install` + `--dry-run --json` ⬜ | 🟡 |
| 2 | Bileşen bazında kurulum | `install-selection` (bağımlılık sırası, seçim) ✅ | VM ⬜ | 🟡 |
| 3 | Bileşen kaldırma | `install-selection` + eklenti `uninstall` yolları ✅ (kod) | VM ⬜ | 🟡 |
| 4 | Tam kaldırma | `install-selection` (tüm bileşen + güncelleyici) ✅ | VM'de registry/servis/klasör diff ⬜ | 🟡 |
| 5 | Yeniden kurulum | `install-put`, `install-selection` ✅ | VM ⬜ | 🟡 |
| 6 | Güncelleme | `update-manifest`, `update-swap`, `update-schedule`, `update-stage2`, `tests/update_engine.rs` (imza/hash/geri alma reddi) ✅ | VM'de gerçek sürüm güncellemesi ⬜ | 🟡 |
| 7 | Başarısız kurulumdan geri dönme | `install-journal` (`record_and_apply` 4 test: satır kesme, eski satırı koruma, bozuk journal'da komut çalışmama), `update-swap` ✅ | VM'de kurulum ortasında hata enjeksiyonu ⬜ | 🟡 |
| 8 | Registry geri yükleme | `install-journal` (10), `common/src/journal.rs` (6), `explorer-service-settings`; kod denetimi: `src/install/` içinde journal dışı yazım yok (ROADMAP M12) ✅ | VM: `reg export` öncesi/sonrası diff ⬜ | 🟡 |
| 9 | Sistem servisi geri yükleme | `install-journal` (svc satırı geri oynatma), `explorer-service-state` (13), `explorer-service-settings` ✅ | VM: `WSearch` başlangıç türü geri dönüşü ⬜ | 🟡 |
| 10 | Scheduled Task yönetimi | `install-task` (görev XML/komut kurma-silme mantığı), `update-schedule` ✅ | VM: `schtasks /query` öncesi/sonrası ⬜ | 🟡 |
| 11 | Explorer kurtarma | `explorer-folder-backups` (8), `explorer-guests` (2), `dword_snapshot` (15), `folder_bindings` kod ✅ | VM: kabuk değişimi + `--restore` ⬜ | 🟡 |
| 12 | Görev çubuğu çökme testi | `--restore` yolu (`topbar.rs`, `taskbar.rs`) kod ✅; topbar birim testleri (1030+12+19) ✅ | VM: topbar'ı sonlandır, çubuk geri gelsin mi ⬜ | 🟡 |
| 13 | Dosya işlemleri | `rust-explorer` 601 passed / 6 ignored ✅ | VM: kopyala/taşı/sil/geri dönüşüm kutusu ⬜ | 🟡 |
| 14 | Dosya arama | `rust-search` 54 + 96 passed; `common/src/search`, `mft` birim testleri ✅ | Gerçek diskte `rs.exe` araması: M14'te denendi, yönetici olmadığı için `C: açılamadı (hata 2)` (`docs/PERFORMANCE.md` §2); `dir /s /b C:\` tabanı 61.497 ms. Yönetici ile ölçüm ⬜ | 🟡 |
| 15 | Çoklu monitör | `common/src/bar_displays.rs`, `placement/` birim testleri ✅ | İki monitörle VM ⬜ | 🟡 |
| 16 | Farklı DPI | `place.rs` / ölçekleme birim testleri ✅ (kod) | %125/%150/%200 ölçekli VM ⬜ | 🟡 |
| 17 | Klavye kısayolları | `common::shortcuts` birim testleri, `rust-shortcuts` ✅ | VM: ilke çakışması ve kayıt ⬜ | 🟡 |
| 18 | Uygulama açılış ve kapanışları | Payload üretimi + `install-put`, `python scripts/check-store-manifest.py` ✅ | VM: her bileşeni aç/kapat ⬜ | 🟡 |
| 19 | Bellek ve CPU kullanımı | M14 `scripts/bench-m14.ps1` (release `payload\`): 6 pencere uygulamasında açılış 77–346 ms, WS 15,6–197,5 MB, boşta CPU ≤ 0,05 %1 çekirdek; 256 MB `Copy-Item` 127 ms (`docs/PERFORMANCE.md`) ✅ kısmi | Uzun boşta izleme, topbar/kabuk belleği karşılaştırması, GPU, pencere çizim süresi ⬜ (VM/yönetici) | 🟡 |
| 20 | Yetkisiz erişim kontrolleri | `docs/SECURITY_AUDIT.md` kod incelemesi; journal konumu (`Program Files`), `trust_env`, `LOAD_LIBRARY_SEARCH_SYSTEM32`, imzalı mod listesi ✅ | VM: standart kullanıcı olarak SYSTEM'e yazma denemesi ⬜ | 🟡 |

## Ağ ve komut envanteri (SECURITY_AUDIT §4)

### Dış uç noktalar

| Yer | Uç nokta | Ne zaman | Taşıma |
|---|---|---|---|
| `src/update/`, `common/src/install/updates.rs` | `api.github.com` / `github.com/HuhDept/WinRust/releases` | Güncelleme denetimi/indirme (imza + SHA-256 doğrulaması) | Sistem `curl.exe` (`System32\curl.exe`, `-q`) |
| `common/src/mods.rs` | `raw.githubusercontent.com/HuhDept/WinRust/main/mods/`, `.../store/`, `store/deny.txt` | Mod listesi/indirme; imzalı liste | Sistem `curl.exe` |
| `common/src/store/` | `github.com` sürüm/sayfaları, `raw.githubusercontent.com` | Mağaza dizini/kurulum | `curl.exe` |
| `plugins/rust-search` (mod) | `github.com/Mindus1/rusty-lyrics/releases/latest` | Kullanıcı "Lirik" modunu indirirse | Tarayıcı/indirme, kullanıcı tıklaması |
| `plugins/rust-settings/src/wall/download.rs` | Kullanıcının verdiği `http(s)://` adresi (ör. Unsplash/Pexels bağlantısı) | Kullanıcı duvar kağıdı bağlantısı girerse | WinINet `InternetOpenUrlW` |
| `plugins/topbar/src/shot/upload.rs` | `catbox.moe/user/api.php` | Kullanıcı ekran görüntüsünü **açıkça** yüklerse | Sistem `curl.exe` |
| `plugins/rtaskmgr-win32/src/main.rs` | Yerel `TcpStream::connect` (127.0.0.1, rs-du ile iletişim) | Görev yöneticisi açıkken | Yerel TCP |

Başka dış ağ çağrısı yok: `reqwest`, `tokio` istemcisi, WinHTTP kullanılmıyor (`tokio` yalnız `rs` yardımcı işlemlerinde).

### Çalıştırılan dış komutlar

`src/install/` ve `common/`: `reg.exe`, `sc.exe`, `schtasks.exe`, `icacls.exe`, `taskkill.exe`, `curl.exe`
(hepsi sistem yolu ya da `system_program` ile; yükseltilmiş bağlamda `trust_env` / güvenli PATH kullanılır).
Eklentiler: görev yöneticisi/Rust Explorer kendi Win32 çağrılarını kullanır; PowerShell yalnız topbar profili
bloğu (`profile.ps1`) ve bazı ayarlar için çağrılır.

## Uygulama sınırı

Bu belge "test edildi" iddiası değildir: satırdaki 🟡'ler otomatik testi geçen ama canlı Windows'ta uçtan uca
doğrulanmamış özelliklerdir; final raporda da aynı şekilde işaretlenir.
