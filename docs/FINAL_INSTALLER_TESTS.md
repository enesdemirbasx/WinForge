# WinForge Ultimate — Kurulum Testleri (M19 / FINAL_INSTALLER_TESTS)

Tarih: 30.12.2026 (güncelleme 31.12.2026: ikinci VM koşusu, temiz başlangıç, düzeltilmiş kurucu). Bu belge talimatın §20/§21 kurallarına göre
**başarısız veya yapılmamış testleri gizlemez**.

> **Yeni derleme notu (31.12.2026):** Aşağıdaki VM koşuları WinRust adlı eski derlemeyle (`de2f32f9…6470e`) yapıldı. Ürün WinForge olarak yeniden adlandırıldıktan sonra derlenen `dist\WinForge Ultimate Installer.exe` (50.048.512 bayt, SHA-256 `d1323812…ab01`) henüz VM'de test edilmedi.

## 1. Ortam

- Ana bilgisayar: Windows 11 IoT Enterprise 10.0.26300, x64, yönetici olmayan kabuk.
- **Sanal makine**: Hyper-V `WinForgeTest`, Windows 11 Pro 10.0.26300, 6 CPU, 3,7–3,9 GB RAM, kullanıcı `Test\Test1`
  (yönetici). **İki koşu yapıldı** (`scripts\vm-run-tests.ps1` + `scripts\vm-collect.ps1`):
  1) **İlk koşu** (15:38–16:15) eski kurucu `480e9f49…1bc872` ile, VM kirliydi; 2 kusur bulundu ve düzeltildi; raporlar
  `docs/vm-reports/eski/`.
  2) **İkinci koşu** (31.12.2026 17:47–17:58) düzeltilmiş kurucu `de2f32f9…6470e` ile, **temiz başlangıç**: checkpoint'e
  dönülemedi ama VM `recover --yes` ile temizlendi; `before` raporunda `C:\Program Files\WinForge` yok, 12 plugin klasörü
  `(missing)`, `journal files` `(missing)`, görev yok, `HKLM\SOFTWARE\WinForge`/`plugin-launcher`/IFEO `[exit 1]`.
  Raporlar `docs/vm-reports/winforge-reports/`, yorum `docs/M19_VM_TEST_RESULTS.md` §6.
- Ana bilgisayarda **otomatik sistem değişikliği yapılmadı**: kurucu çalıştırılmadı, kabuk değiştirilmedi,
  servis/görev/kayıt defteri yazılmadı (talimat §20).

## 2. Test durumu

| # | Test | Yöntem | Sonuç |
|---|---|---|---|
| 1 | Tek EXE üretimi | release derleme + payload + kurucu | ✅ 47,7 MB, SHA-256 `de2f32f9…6470e` (WinRust adlı eski derleme, VM testlerinde kullanılan). **WinForge rename sonrası yeni derleme (31.12.2026):** `dist\WinForge Ultimate Installer.exe`, 50.048.512 bayt, SHA-256 `d1323812…ab01` — VM'de test edilmedi |
| 2 | Bileşen seçimi ve bağımlılık sırası | birim `install-selection` | ✅ |
| 3 | Kısayol yazma (`.lnk`, `IShellLinkW`) | birim `installer-lnk` (gerçek `.lnk` yazıp shell'den geri okur) | ✅ |
| 4 | wintools araç bazlı seçim / yönlendirme | `wintools-links` | ✅ |
| 5 | İşlem geçmişi | `installer-history` | ✅ |
| 6 | Ön kontrol (preflight) | `installer-preflight` | ✅ |
| 7 | Journal / tx / rollback | `install-journal` 15, `installer-tx` 6 | ✅ |
| 8 | Güncelleme manifest/imza/değişim | `update-manifest`, `update-swap`, `update-schedule`, `tests/update_engine.rs` | ✅ |
| 9 | **VM'de kurulum: seçili bileşenler** | VM CLI: `install all --yes --lang tr` (31.12.2026 **ikinci koşu**, temiz başlangıç, kurucu `de2f32f9…6470e`; GUI çift tık akışı yok) | 🟡 **kısmen (CLI geçti)**: exit 0, 7 plugin yüklendi (`rust-search` uyarı 1: `SRSetRestorePointW: status 1058` — VM'de Sistem Geri Yükleme servisi kapalı, ürün hatası değil; `rtaskmgr-win32`, `topbar`, `wiztree`, `photoview`, `rust-settings`, `rust-shortcuts`), `list` 7 `yüklendi` / 5 `yüklenmedi`, `WinForge.exe` 50.049.536 B + `version.txt` + `lang.txt=tr` + `\WinForge-update` + `\rs-launcher` + `\rs-search-C` + PhotoView anahtarı (11 uzantı) + IFEO Debugger + `SearchboxTaskbarMode 0x0` + `WSearch DISABLED` oluştu. İlk koşudaki iki kusur bu koşuda oluşmadı. **GUI çift tık akışı (seçim ekranı) VM'de denenmedi.** |
| 10 | **VM'de kaldırma: orijinal değerlerin dönmesi** | VM CLI: 11× `uninstall <plugin>`, `rollback --yes` (ikinci koşu) | ✅ **CLI geçti**: 7 plugin kaldırıldı, 4'ü "inik değil", hepsi exit 0; `list-after-uninstall.txt` 12/12 `yüklenmedi`; tüm plugin klasörleri + `C:\Program Files\WinForge` + `journal` silindi; görev yok, süreç yalnız `explorer`; `HKLM\SOFTWARE\WinForge`, `HKCU\Software\rs-shell`, `HKLM\SOFTWARE\plugin-launcher` → `[exit 1]`; IFEO `taskmgr.exe`/`SearchHost.exe` → `[exit 1]`; `SearchboxTaskbarMode` `0x2`; `WSearch AUTO_START (DELAYED)`; Shell `explorer.exe`. İlk koşudaki 2 kusur (topbar kalıntısı → `src/install/topbar.rs` `swap::remove_dir(&bar_dir(), 30)` + `Err`; boş `HKLM\SOFTWARE\WinForge` → `apps.rs::drop_empty_winforge_key`) **düzeldi ve doğrulandı**. `rollback --yes` de temiz son durum verdi. |
| 11 | **VM'de Explorer'ı değiştirme ve geri döndürme** | — | ⬜ **yapılmadı** (elle: Test 4) |
| 12 | **VM'de 15 dk deneme modu** | VM CLI: `try 1` (ikinci koşu 17:55–17:57) | 🟡 **kısmen**: `try 1` exit 0, "Deneme bitti; her şey eski hâlinde"; günlük `trial: 1 min` → `box closed after 60 s, answer 1, topbar running: true` → `trial: ended`; `after-trial` temiz (klasör yok, `HKLM\SOFTWARE\WinForge`/IFEO `[exit 1]`, `SearchboxTaskbarMode 0x2`, görev yok). **`try 15` (15 dk) yapılmadı.** |
| 13 | **VM'de gerçek sürüm güncellemesi** | — | ⬜ **yapılmadı** (ağ/manifest gerekir; elle: Test 6) |
| 14 | **VM'de kurtarma (`recover --yes`, `WinForge Recovery.lnk`)** | VM CLI: `recover --yes` (iki koşuda da; ikinci koşu 17:54:15) | ✅ **geçti** (CLI): exit 0, `recover-report.txt` 138 bayt ("Bütün pluginler yok edildi 💥. / Explorer: Windows kabuğu ve görev çubuğu geri geldi. / Windows güvenliği: anahtarlara dokunulmadı."), Shell `explorer.exe`, explorer çalışıyor, WinForge kalıntısı yok. `WinForge Recovery.lnk` çift tık akışı ve çökme senaryosu (Test 8) ⬜. |
| 15 | **UAC / SmartScreen davranışı** | İmza denetimi (`Get-AuthenticodeSignature`) | 🟡 **kısmen**: imza `NotSigned` (doğru; sertifika yok). UAC/SmartScreen başlığı ve gizli pencere gözlemi elle yapılmadı (Test 9). |
| 16 | Performans (`bench.ps1`) | VM'de `bench.ps1` | ⬜ **atlandı**: VM'de `bench.ps1` yok |

## 3. Sonuç

Kurucunun mantık katmanı birim/entegrasyon testleriyle doğrulanmıştır. 31.12.2026'da VM'de iki uçtan uca CLI koşusu
yapıldı. İlk koşuda iki kusur bulundu (`topbar.exe` kaldırma kalıntısı → sahte başarı, boş `HKLM\SOFTWARE\WinForge`);
ikisi de düzeltilip yeniden derlendi (yeni SHA `de2f32f9…6470e`). **İkinci koşu temiz başlangıçla yapıldı** ve
kurulum → kaldırma → rollback → kurtarma → `try 1` zinciri exit 0 ile geçti; kaldırma sonrası 12 plugin
`yüklenmedi`, tüm klasörler/görevler silindi, IFEO/SearchboxTaskbarMode/WSearch eski değerlerine döndü, yeni tx
`6b366b21-0` journal'a yazıldı; iki kusurun düzeldiği doğrulandı. **Hâlâ yapılmayanlar: GUI çift tık akışı (seçim
ekranı), Explorer değiştirme (Test 4), gerçek sürüm güncellemesi (Test 6), çökme kurtarma (Test 8), UAC/SmartScreen
ve gizli pencere gözlemi (Test 9), `try 15` (Test 5 uzun), `bench.ps1` (Test 10).** Bu yüzden kurulum özelliği
"tamamlandı, canlı sistem testi eksik" sınıfında kalır ve uygulamanın birebir aynı olduğu onaylanmaz.
