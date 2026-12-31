# WinRust Ultimate — Kurulum Testleri (M19 / FINAL_INSTALLER_TESTS)

Tarih: 30.12.2026 (güncelleme 31.12.2026: ilk VM koşusu). Bu belge talimatın §20/§21 kurallarına göre
**başarısız veya yapılmamış testleri gizlemez**.

## 1. Ortam

- Ana bilgisayar: Windows 11 IoT Enterprise 10.0.26300, x64, yönetici olmayan kabuk.
- **Sanal makine**: Hyper-V `WinRustTest`, Windows 11 Pro 10.0.26300, 6 CPU, 3,7–3,9 GB RAM, kullanıcı `Test\Test1`
  (yönetici). İlk koşu `scripts\vm-run-tests.ps1` + `scripts\vm-collect.ps1` ile 31.12.2026'da yapıldı; raporlar
  `docs/vm-reports/winrust-reports/`, yorum `docs/M19_VM_TEST_RESULTS.md`. **Koşu temiz checkpoint'ten değil**
  (Önceki `rust-search` kalıntısı vardı), bu yüzden "temiz kurulum" koşulu Test 1'de tam sağlanmadı.
- Ana bilgisayarda **otomatik sistem değişikliği yapılmadı**: kurucu çalıştırılmadı, kabuk değiştirilmedi,
  servis/görev/kayıt defteri yazılmadı (talimat §20).

## 2. Test durumu

| # | Test | Yöntem | Sonuç |
|---|---|---|---|
| 1 | Tek EXE üretimi | release derleme + payload + kurucu | ✅ 47,7 MB (50.049.536 bayt), SHA-256 `de2f32f9…6470e` (31.12.2026 düzeltmeler sonrası) |
| 2 | Bileşen seçimi ve bağımlılık sırası | birim `install-selection` | ✅ |
| 3 | Kısayol yazma (`.lnk`, `IShellLinkW`) | birim `installer-lnk` (gerçek `.lnk` yazıp shell'den geri okur) | ✅ |
| 4 | wintools araç bazlı seçim / yönlendirme | `wintools-links` | ✅ |
| 5 | İşlem geçmişi | `installer-history` | ✅ |
| 6 | Ön kontrol (preflight) | `installer-preflight` | ✅ |
| 7 | Journal / tx / rollback | `install-journal` 15, `installer-tx` 6 | ✅ |
| 8 | Güncelleme manifest/imza/değişim | `update-manifest`, `update-swap`, `update-schedule`, `tests/update_engine.rs` | ✅ |
| 9 | **VM'de kurulum: seçili bileşenler** | VM CLI: `install all --yes --lang tr` (GUI çift tık akışı yok; 31.12.2026 ilk koşu, eski kurucu `480e9f49…1bc872`) | 🟡 **kısmen**: exit 0, 7 plugin yüklendi (`rust-search` zaten inik), `WinRust.exe`/`version.txt`/`lang.txt=tr`/`\WinRust-update`/PhotoView anahtarı oluştu; VM temiz değildi; `rtaskmgr` uyarısı `SRSetRestorePointW: status 1058` (VM'de Sistem Geri Yükleme servisi kapalı, ürün hatası değil). **Düzeltilmiş kurucuyla temiz koşu yapılmadı.** |
| 10 | **VM'de kaldırma: orijinal değerlerin dönmesi** | VM CLI: 11× `uninstall <plugin>`, `rollback --yes` | 🟡 **kısmen**, 2 kusur bulundu ve düzeltildi: (a) `topbar.exe` diskte kaldığı hâlde "kaldırıldı" ve exit 0 deniyordu → `\WinRust-update` + `WinRust.exe` kalıntısı (`src/install/topbar.rs` `swap::remove_dir(&bar_dir(), 30)` + `Err`); (b) boş `HKLM\SOFTWARE\WinRust` anahtarı kalıyordu → `apps.rs::drop_empty_winrust_key`. Journal eski değerlerin geri yazıldığını kanıtlayan sorgular toplanmadı (`vm-collect.ps1` güncellendi). Düzeltilmiş kurucuyla yeniden koşu gerekli. |
| 11 | **VM'de Explorer'ı değiştirme ve geri döndürme** | — | ⬜ **yapılmadı** (elle: Test 4) |
| 12 | **VM'de 15 dk deneme modu** | VM CLI: `try 1` (31.12.2026) | 🟡 **kısmen**: `try 1` exit 0, "Deneme bitti; her şey eski hâlinde", after-trial temiz; rapor zamanı beklenenden geç (16:15; MessageBox'ın geç kapatılması/VM askıya alınması olası, ürün hatası kanıtı yok). **`try 15` yapılmadı.** |
| 13 | **VM'de gerçek sürüm güncellemesi** | — | ⬜ **yapılmadı** (ağ/manifest gerekir; elle: Test 6) |
| 14 | **VM'de kurtarma (`recover --yes`, `WinRust Recovery.lnk`)** | VM CLI: `recover --yes` (31.12.2026) | ✅ **geçti** (CLI): exit 0, `recover-report.txt` 138 bayt ("Bütün pluginler yok edildi 💥. / Explorer: Windows kabuğu ve görev çubuğu geri geldi. / Windows güvenliği: anahtarlara dokunulmadı."), Shell `explorer.exe`, explorer çalışıyor, WinRust kalıntısı yok. `WinRust Recovery.lnk` çift tık akışı ve çökme senaryosu (Test 8) ⬜. |
| 15 | **UAC / SmartScreen davranışı** | İmza denetimi (`Get-AuthenticodeSignature`) | 🟡 **kısmen**: imza `NotSigned` (doğru; sertifika yok). UAC/SmartScreen başlığı ve gizli pencere gözlemi elle yapılmadı (Test 9). |
| 16 | Performans (`bench.ps1`) | VM'de `bench.ps1` | ⬜ **atlandı**: VM'de `bench.ps1` yok |

## 3. Sonuç

Kurucunun mantık katmanı birim/entegrasyon testleriyle doğrulanmıştır. 31.12.2026'da VM'de ilk uçtan uca CLI
koşusu yapıldı: kurulum, kaldırma, rollback, kurtarma ve kısa deneme modu exit 0 ile tamamlandı; iki kusur
bulundu (`topbar.exe` kaldırma kalıntısı → sahte başarı, boş `HKLM\SOFTWARE\WinRust`), ikisi de düzeltilip
yeniden derlendi (yeni SHA `de2f32f9…6470e`). **Düzeltilmiş kurucuyla temiz checkpoint'ten yeniden koşu,
GUI çift tık akışı, Explorer değiştirme, güncelleme, çökme kurtarma, UAC/SmartScreen gözlemi ve `try 15` henüz
yapılmadı.** Bu yüzden kurulum özelliği "tamamlandı, canlı sistem testi eksik" sınıfında kalır ve uygulamanın
birebir aynı olduğu onaylanmaz.
