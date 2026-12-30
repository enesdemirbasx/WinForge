# WinRust Ultimate — Kurulum Testleri (M19 / FINAL_INSTALLER_TESTS)

Tarih: 30.12.2026. Bu belge talimatın §20/§21 kurallarına göre **başarısız veya yapılmamış testleri gizlemez**.

## 1. Ortam

- Ana bilgisayar: Windows 11 IoT Enterprise 10.0.26300, x64, yönetici olmayan kabuk.
- **Sanal makine yok.** Talimat §3 "geliştirme ve ilk testler sanal makinede" der; bu oturumda VM sağlanmadı.
- Ana bilgisayarda **otomatik sistem değişikliği yapılmadı**: kurucu çalıştırılmadı, kabuk değiştirilmedi,
  servis/görev/kayıt defteri yazılmadı (talimat §20).

## 2. Test durumu

| # | Test | Yöntem | Sonuç |
|---|---|---|---|
| 1 | Tek EXE üretimi | `scripts\build-ultimate.ps1` | ✅ 47,7 MB, SHA-256 `480e9f49…1bc872` (31.12.2026 yeniden derleme) |
| 2 | Bileşen seçimi ve bağımlılık sırası | birim `install-selection` | ✅ |
| 3 | Kısayol yazma (`.lnk`, `IShellLinkW`) | birim `installer-lnk` (gerçek `.lnk` yazıp shell'den geri okur) | ✅ |
| 4 | wintools araç bazlı seçim / yönlendirme | `wintools-links` | ✅ |
| 5 | İşlem geçmişi | `installer-history` | ✅ |
| 6 | Ön kontrol (preflight) | `installer-preflight` | ✅ |
| 7 | Journal / tx / rollback | `install-journal` 15, `installer-tx` 6 | ✅ |
| 8 | Güncelleme manifest/imza/değişim | `update-manifest`, `update-swap`, `update-schedule`, `tests/update_engine.rs` | ✅ |
| 9 | **VM'de GUI kurulum: seçili bileşenler** | — | ⬜ **yapılmadı** |
| 10 | **VM'de kaldırma: orijinal değerlerin dönmesi** | — | ⬜ **yapılmadı** |
| 11 | **VM'de Explorer'ı değiştirme ve geri döndürme** | — | ⬜ **yapılmadı** |
| 12 | **VM'de 15 dk deneme modu** | — | ⬜ **yapılmadı** |
| 13 | **VM'de gerçek sürüm güncellemesi** | — | ⬜ **yapılmadı** |
| 14 | **VM'de kurtarma (`recover --yes`, `WinRust Recovery.lnk`)** | — | ⬜ **yapılmadı** |
| 15 | **UAC / SmartScreen davranışı** | — | ⬜ **yapılmadı** (imzasız ikili uyarı verir; gizlenmez) |

## 3. Sonuç

Kurucunun mantık katmanı birim/entegrasyon testleriyle doğrulanmıştır; **gerçek Windows'ta uçtan uca kurulum
testi yapılmamıştır**. Bu nedenle kurulum özelliği "tamamlandı, canlı sistem testi eksik" sınıfındadır ve
uygulamanın birebir aynı olduğu onaylanmaz. VM + yönetici oturumu sağlandığında §2'deki ⬜ satırları
sırayla koşulup bu belge güncellenmelidir.
