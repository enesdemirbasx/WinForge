# WinForge Ultimate — Son Derleme Raporu (M21 / FINAL_BUILD_REPORT)

Tarih: 30.12.2026. Makine: Windows 11 IoT Enterprise 10.0.26300, x64, MSVC Rust stable.
Bu belge yalnız **gerçekten çalıştırılan** derleme ve denetim adımlarını anlatır; çalıştırılmayan adım "yapılmadı" yazılır.

## 1. Tek EXE kurulum paketi (M20)

| Adım | Komut | Sonuç |
|---|---|---|
| Tüm eklentilerin release derlemesi + payload gömme | `scripts\build-plugins.ps1` (çağrı: `build-all.ps1`) | ✅ `payload\ refreshed` |
| Kurucu (`plugin-launcher`, payload gömülü) | `scripts\build-all.ps1` | ✅ `target\release\plugin-launcher.exe` |
| Ultimate adıyla paket | `scripts\build-ultimate.ps1` (yeni) | ✅ `dist\WinForge Ultimate Installer.exe` — **47,7 MB** (31.12.2026 yeniden derleme: dil seçici kısıtı + M19 VM raporu düzeltmeleri: topbar kaldırma kalıntısı, boş `HKLM\SOFTWARE\WinForge` anahtarı) |
| SHA-256 | aynı betik | **WinForge adlı yeni derleme (31.12.2026):** `d1323812bd1699fd124299489b5994369d503659c41aad9f275a6cf571c616ca` (50.048.512 bayt, `dist\WinForge Ultimate Installer.exe` = `dist\WinForge.exe`; imzasız, WinForge rename sonrası; **VM'de test edilmedi**). **WinRust adlı eski derleme (VM testlerinde kullanılan):** `de2f32f95ce6bdd7913ad6eca0106f68b0086b9369c99da6346473f7dba6470e` (50.049.536 bayt; önceki: `480e9f49…1bc872`, 50.046.464 bayt) |
| Kod imzası | — | **İmzasız** (sertifika yok). Betik ve bu rapor bunu açıkça yazar; imzalı gibi gösterilmez (talimat §19). |

`scripts\build-ultimate.ps1` yalnız mevcut paketleme akışını sarmalar; davranış değiştirmez, tek dosyayı
`dist\` altında talimatın istediği adla üretir ve `dist/` `.gitignore` ile dışarıda tutulur.

## 2. Derleme uyarıları (bilinen, gizlenmedi)

- `plugins\rtaskmgr-win32\src\center\purge.rs:80`: `selected_keys` kullanılmıyor (`dead_code`).
- `src\update\net.rs:2`: kullanılmayan `use super::*;` (`unused_imports`).
- Diğer tüm workspace paketleri uyarısız derlendi.

## 3. Test ve denetim adımları

| Adım | Komut | Sonuç |
|---|---|---|
| ADR-0001 satır sayısı kuralı | `python -X utf8 scripts/check-adr-lines.py` | ✅ 0 ihlal |
| `t!`/`tf!` zh-TW tutarlılığı | `python -X utf8 scripts/check-zh-tw.py` | ✅ 0 hata |
| Tam test seti (referans, 29.12.2026) | `scripts/check.ps1` (MSVC) | ✅ 3109 geçti / 0 başarısız / 55 yok sayıldı (`target/check-msvc.log`) |
| Bu oturumdaki paket testleri | `cargo clippy -j 4 -p <paket> --tests`, `cargo test -j 4 -p <paket>` | rs-du: 27/27, clippy 0; rtaskmgr-win32: 213/0/2, clippy 0; debloat: 27/27 |
| Tam `scripts/check.ps1` | bu rapor tarihinde yeniden koşulmadı | ⬜ |

## 4. Bileşenler (payload)

`payload.txt` listesi release `payload\` klasörüne kopyalanır ve kurucuya gömülür: kurucu (`plugin-launcher`),
topbar/rs-shell, rust-explorer, rust-search, rtaskmgr-win32, rust-settings, wintools, debloat, purge, rs-du,
rust-shortcuts, rusty-lyrics, photoview, rs-wallpaper, wiztree, oxid-settings, reshell. Yeni Disk Cleaner GUI
(`rs-du --clean --gui`) aynı `rs-du.exe` içinde taşındığı için ayrı payload girdisi gerektirmedi.

## 5. Yapılmayanlar

- **VM kurulum testi**: 31.12.2026'da iki VM koşusu yapıldı (bkz. `docs/M19_VM_TEST_RESULTS.md`). İlkinde iki kusur
  bulunup düzeltildi (topbar kalıntısı, boş `HKLM\SOFTWARE\WinForge`); **ikinci koşu temiz başlangıçla düzeltilmiş
  kurucuyla** (`de2f32f9…6470e`) yapıldı: kurulum, 11 kaldırma, rollback, recover ve `try 1` CLI üzerinden exit 0,
  kaldırma sonrası 12 plugin `yüklenmedi` ve kalıntı yok, eski kayıt defteri/servis değerleri geri geldi. Kalanlar:
  GUI çift tık akışı ve elle yapılacak Test 4/6/8/9/10/`try 15` (`docs/FINAL_INSTALLER_TESTS.md` §2).
- **Not (PowerShell 5.1)**: `scripts\build-plugins.ps1` / `build-ultimate.ps1`, `$ErrorActionPreference='Stop'`
  altında `cargo`nun stderr uyarısı (`selected_keys is never used`) yüzünden PowerShell 5.1'de erken durur.
  Bu oturumdaki derleme aynı cargo komutları ve payload kopyalama Bash'ten tek tek çalıştırılarak üretildi.
- **ARM64 derleme**: bu makine x64.
- **İmzalı sürüm**: kod imzalama sertifikası yok.
