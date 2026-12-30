# WinRust Ultimate — Son Derleme Raporu (M21 / FINAL_BUILD_REPORT)

Tarih: 30.12.2026. Makine: Windows 11 IoT Enterprise 10.0.26300, x64, MSVC Rust stable.
Bu belge yalnız **gerçekten çalıştırılan** derleme ve denetim adımlarını anlatır; çalıştırılmayan adım "yapılmadı" yazılır.

## 1. Tek EXE kurulum paketi (M20)

| Adım | Komut | Sonuç |
|---|---|---|
| Tüm eklentilerin release derlemesi + payload gömme | `scripts\build-plugins.ps1` (çağrı: `build-all.ps1`) | ✅ `payload\ refreshed` |
| Kurucu (`plugin-launcher`, payload gömülü) | `scripts\build-all.ps1` | ✅ `target\release\plugin-launcher.exe` |
| Ultimate adıyla paket | `scripts\build-ultimate.ps1` (yeni) | ✅ `dist\WinRust Ultimate Installer.exe` — **47,7 MB** (31.12.2026 yeniden derleme: dil seçici kısıtı dahil) |
| SHA-256 | aynı betik | `480e9f490ad129cb9dee04d99068ce3664cffb21b7e6f221e5bb7f81e91bc872` |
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

- **VM kurulum testi**: sanal makine ve yönetici oturumu yok; `WinRust Ultimate Installer.exe` çalıştırılıp
  kurulum/kaldırma uçtan uca denenmedi (bkz. `docs/FINAL_INSTALLER_TESTS.md`).
- **ARM64 derleme**: bu makine x64.
- **İmzalı sürüm**: kod imzalama sertifikası yok.
