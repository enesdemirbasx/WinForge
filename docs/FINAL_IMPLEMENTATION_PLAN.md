# WinForge Ultimate — Son Uygulama Planı (M0)

Tarih: 29.12.2026. Bu plan `docs/CURRENT_PROJECT_AUDIT.md` §5'teki boşlukları öncelik sırasına koyar.
Her adımda: kod → birim testi → `scripts\check.ps1` → `python -X utf8 scripts\check-adr-lines.py` →
`python scripts\check-zh-tw.py` → commit. ADR-0001: yeni/değişen `.rs` ≤ 300 satır.

## Öncelik 1 — Yükleyici GUI (M1, M2, M3)

| Adım | İş | Dosyalar |
|---|---|---|
| 1.1 | Kurulum öncesi kontroller + sistem bilgisi şeridi | `src/preflight.rs`, `desk.rs::headline` |
| 1.2 | Kalıcı işlem geçmişi + transaction sarmalayıcı | `src/history.rs`, `src/tx.rs`, `actions.rs` |
| 1.3 | 12 kart durumu (Running/Stopped/Disabled/Requires restart dahil) + Installed/Enabled ayrımı | `src/ui/status.rs`, `src/prefs.rs` |
| 1.4 | 10 grup başlığı ve grup içi kart yerleşimi | `src/ui/groups.rs`, `layout.rs` |
| 1.5 | Yönetim eylemleri: enable/disable/start/stop + "History" ve "Retry failed" sayfaları | `src/ui/manage.rs`, `src/ui/history_page.rs` |
| 1.6 | İşlem sırasında kapanma engeli + değişiklik özeti | `input.rs`, `actions.rs` |
| 1.7 | Deneme modu çökme kurtarma + erken bitirme | `install/trial.rs` |

## Öncelik 2 — Güncelleme (M4) ve performans merkezi (M6, M7, M18)

| Adım | İş |
|---|---|
| 2.1 | Modül bazlı güncelleme, geçmiş, kanal (stable/developer), metered uyarısı, Auto/Notify ana pencerede |
| 2.2 | `perf-core` ölçüm modülü (baseline/compare; ölçülemeyen "ölçülemedi") |
| 2.3 | 7 profil + Custom, tek tıkla geçiş, isteğe bağlı otomatik tetikleyici |
| 2.4 | 9.1–9.15 ayrık kontroller (Defender exclusions ayrı ayrı, NTFS sürücü kontrolü, VBS/HVCI ayrı onay, Debloat kategori + önizleme, Purge öğe seçimi + Advanced, Startup Manager genişletme, What's Slow genişletme) |
| 2.5 | Değişiklik öncesi/sonrası gerçek ölçüm ekranı |

## Öncelik 3 — Bileşen derinleştirme (M5, M8–M15)

Bileşen başına eksikler (hepsi mevcut kodun üzerine eklenir; yeniden yazılmaz):
- Explorer: dosya etiketi, kalan arşiv/önizleme iyileştirmeleri.
- Search: içerik araması (PDF/Office) genişletme.
- Task Manager: Services Manager ayrı ekran, NPU/Wi-Fi/Ethernet sütunları.
- WinTools: Disk Cleaner ve Services ayrı ekranlar.
- Temalar: Caelestia + özel tema içe/dışa aktarma.
- Masaüstü: Antigravity, video wallpaper aboneliği, Fences Sheets / Folder Mirrors.
- Dil: yeni metinler tüm 15 dile eklenir; hardcoded metin taraması.

## Öncelik 4 — Güvenlik/rollback (M16), GUI-only (M17), test (M19), paket (M20), rapor (M21)

- `tx::rollback` yalnız kendi değiştirdiği değerleri geri alır (arada kullanıcı değiştirdiyse atlar + uyarır).
- `--recover` kurtarma paneli; masaüstü erişilebilirlik koruması.
- Tüm kontroller GUI'de; gizli PowerShell/CMD yok.
- M19 gerçek Windows testleri: VM + yönetici gerektirir; sonuçlar `docs/FINAL_INSTALLER_TESTS.md`'ye
  gerçek çıktıyla yazılır, başarısızlar gizlenmez.
- M20: `WinForge Ultimate Installer.exe` adıyla tek EXE; imza yoksa "imzasız" denir.
- M21: 6 final raporu ve karşılaştırma tablosu; sınıflar: Tamamlandı ve test edildi / Tamamlandı, canlı
  sistem testi eksik / Kısmen / Eksik / Desteklenmiyor.

## Sınırlar ve dürüstlük

- Bu oturumda yönetici yetkisi yok; canlı sistemde kalıcı değişiklik yapılmaz. Bu nedenle **kurulum,
  servis, registry, scheduled task, purge/debloat uygulama** testleri yalnız birim + dry-run düzeyinde
  doğrulanır ve final raporda "canlı sistem testi eksik" sınıfına yazılır.
- Talimatın "bütün milestone'ları tamamla" hedefi için yukarıdaki adımlar sırayla işlenir; tamamlanmayan
  adım final tablosunda açıkça eksik/kısmi gösterilir.
