# WinForge Ultimate — Son Özellik Eşdeğerliği (M21)

Tarih: 30.12.2026. Karşılaştırma temeli: HuhDept/WinRust v0.9.0 (`b2ee254`) ile bu depodaki **WinForge Ultimate**.
Bu belge talimatın §21 kuralına uyar: **bütün özellikler gerçek Windows'ta test edilmeden birebir aynı olduğu onaylanmaz.**

Durum sınıfları (talimat §24):
- **Tamamlandı ve test edildi** — birim/entegrasyon testi geçti ve canlı Windows'ta doğrulandı.
- **Tamamlandı, canlı sistem testi eksik** — kod + otomatik test var; gerçek Windows uçtan uca testi (VM + yönetici) yapılmadı.
- **Kısmen tamamlandı** — bir kısmı eksik ya da belirsiz.
- **Eksik** — yok.
- **Desteklenmiyor** — teknik olarak kapsam dışı (gerekçesi yazılı).

"İşlev testi" sütunu: ✅ birim/entegrasyon testi geçti · 🟡 canlı Windows (VM) testi kısmen yapıldı · ⬜ canlı Windows (VM) testi yapılmadı.
31.12.2026 iki VM CLI koşusunun ayrıntıları ve kalanlar: `docs/M19_VM_TEST_RESULTS.md` (ikinci koşu §6).

## 1. Zorunlu özellik tablosu

| Özellik | WinForge v0.9.0 | Yeni uygulama | İşlev testi | Durum |
|---|---|---|---|---|
| Grafik kurulum | Var | Var (`plugin-launcher`, 3 sayfa, 11 kart) | ✅ birim, 🟡 VM CLI (ikinci koşu, temiz VM: `install all` exit 0, 7 plugin; GUI çift tık ⬜) | Tamamlandı, canlı sistem testi eksik |
| Bileşen seçimi | Var | Var (`selection.rs`, bağımlılık sırası, wintools araç bazlı seçim) | ✅ `install-selection`, `wintools-links` | Tamamlandı, canlı sistem testi eksik |
| Bileşen kaldırma | Var | Var (modüler kaldırma, her bileşenin geri alma işlevi) | ✅ birim, ✅ VM CLI (ikinci koşu: 11 `uninstall` exit 0, 12/12 `yüklenmedi`, tüm klasör/görev/kayıt defteri kalıntısı temizlendi; ilk koşuda bulunan topbar kalıntısı ve boş `HKLM\SOFTWARE\WinForge` kusurları düzeldi ve doğrulandı) | Tamamlandı |
| Otomatik güncelleme | Var | Var (imzalı manifest ed25519, Auto/Notify) | ✅ `update-*`, ⬜ gerçek sürüm güncellemesi | Tamamlandı, canlı sistem testi eksik |
| 15 dakika deneme | Var (`trial.rs`) | Var | ✅ birim, 🟡 VM `try 1` (ikinci koşu: exit 0, tek MessageBox ~60 sn, temiz dönüş; `try 15` ⬜) | Tamamlandı, canlı sistem testi eksik |
| Topbar | Var | Var (Start, tepsi, önizleme, çoklu monitör, ekran görüntüsü/kayıt) | ✅ birim, ⬜ görsel/etkileşim (çalıştırmak görev çubuğunu gizler) | Tamamlandı, canlı sistem testi eksik |
| Explorer | Var | Var (sekmeler, kopyala/taşı/sil/geri al, ZIP/7z/TAR/RAR, önizleme, SHA-256, terminal/VS Code'da açma) | ✅ 601 birim, ⬜ canlı kopyalama/arşiv | Tamamlandı, canlı sistem testi eksik |
| Search | Var | Var (MFT/USN, ReFS yürüyüşü, içerik araması, mod mağazası) | ✅ birim, ⬜ yönetici MFT araması (bu oturumda yönetici yok) | Tamamlandı, canlı sistem testi eksik |
| Task Manager | Var | Var (7 sekme + 4 ek: Center, Purge, Performans profilleri) | ✅ 213 birim, ⬜ canlı IFEO/VM | Tamamlandı, canlı sistem testi eksik |
| Speed | Var | Var (12 satır Speed + 7 profil + Custom + otomatik tetikleyici, varsayılan kapalı) | ✅ birim (`perf::*`), ⬜ oyun sırasında canlı | Tamamlandı, canlı sistem testi eksik |
| Gaming Mode | Var | Var (profil + tetikleyici; yalnız `GAME_EXES` + pil, tahmin üzerine müdahale yok) | ✅ birim, ⬜ canlı | Tamamlandı, canlı sistem testi eksik |
| Work Mode | Var | Var (profil) | ✅ birim | Tamamlandı, canlı sistem testi eksik |
| Debloat | Var | Var (7 grup, dry-run, kategori bazlı, undo) | ✅ 27 test, ⬜ canlı | Tamamlandı, canlı sistem testi eksik |
| Purge | Var | Var (öğe bazlı seçim, dry-run, açık onay, asla otomatik değil, geri alınamaz işaretli) | ✅ birim | Tamamlandı, canlı sistem testi eksik |
| Rollback | Var | Var (merkezî journal + transaction ID + `tx::Tx::rollback`, yalnız kendi değiştirdiğini geri alır) | ✅ `install-journal` 15, `installer-tx` 6, `installer-history`, ✅ VM (ikinci koşu: yeni tx `6b366b21-0` journal'a yazıldı; `rollback --yes` exit 0; IFEO `SearchHost.exe`, `SearchboxTaskbarMode 0x2`, `WSearch AUTO_START (DELAYED)`, Shell `explorer.exe` eski değerlerine döndü) | Tamamlandı |
| WinTools | Var (8 araç) | Var: Notepad, Calculator, Registry Editor, Event Viewer, Device Manager, Disk Management, Media Player, Notification + **Disk Cleaner GUI** (`rs-du --clean --gui`), **Services ekranı** (`rtaskmgr --services`, topbar menüsünde "Hizmetler") | ✅ wintools 116, rs-du 27 birim, ⬜ canlı GUI | Tamamlandı, canlı sistem testi eksik |
| Settings | Var (16 bölüm) | Var (18 bölüm; System + Privacy eklendi) | ✅ 238 birim, ✅ açık/koyu ekran görüntüsü | Tamamlandı, canlı sistem testi eksik |
| Temalar | 14 stil | 14 stil, özel stil okuma, açık/koyu menüler | ✅ `winforge-common` stil testleri, ⬜ tüm stiller görsel kıyas | Tamamlandı, canlı sistem testi eksik |
| Dil sistemi | 14 dil | Seçicide **En, Ru, Tr** (`Lang::OFFERED`, tam kalite çeviri); kısmi çevrili 12 dil (cs, ko, ja, pt, zh, zh-TW, es, de, fr, uk, ar, pl) seçicide sunulmaz; Windows dili sunulanlardan değilse İngilizceye düşer; `t!`/`tf!`, `tables.rs`, `check-zh-tw.py` 0 hata → `docs/I18N_AUDIT.md` | ✅ birim (`pickers_offer_only_complete_translations`), ✅ statik denetim (`scripts/i18n-scan.py`) | Tamamlandı |
| Desktop Fences | Var | Var (çitler, Sheets, Folder Mirrors) | ✅ birim | Tamamlandı, canlı sistem testi eksik |
| Mod Store | Var | Var (`common::store`, manifest doğrulama, imzalı mod listesi) | ✅ `check-store-manifest.py`, birim | Tamamlandı, canlı sistem testi eksik |
| Screenshot / Recording | Var | Var (topbar içinde: bölge, OCR, Win+Shift+R, ekran kaydı) | ✅ birim, ⬜ canlı yakalama | Tamamlandı, canlı sistem testi eksik |
| Multi Monitor | Var | Var (per-monitor duvar kâğıdı, düzen, DPI) | ✅ birim, ⬜ çoklu ekran canlı | Tamamlandı, canlı sistem testi eksik |
| Wallpaper | Var | Var: Wallpaper Manager, Wallpaper Engine video abonelikleri (config.json + `-control openWallpaper`), kişisel video duvar kâğıdı (`rs-wallpaper`), hız/ses, oyunda duraklatma, per-monitor | ✅ birim, ⬜ canlı oynatma | Tamamlandı, canlı sistem testi eksik |
| Spotify Integration | Var | Var (parçacık + sözler `rusty-lyrics`) | ✅ 42+ birim, ⬜ canlı | Tamamlandı, canlı sistem testi eksik |
| Antigravity status | İstenen (M14) | **Yok**: Google Antigravity'nin belgelenmiş bir durum/hook arayüzü yok; sahte bir entegrasyon konulmadı | — | Desteklenmiyor (gerekçe aşağıda) |
| Dosya etiketleri (tek tek dosya) | Kısmi (klasör renk etiketleri var) | Var: klasör ve dosya renk etiketleri (`labels.rs`, 7 renk, aynı `folder-labels.txt`); dosya satırında ad etiket renginde, ikon görünümünde köşe noktası, menüde "Renk etiketi"; dosyalar sol pane "Favorites"e girmez | ✅ birim (`labels` 4 test) | Tamamlandı, canlı sistem testi eksik |
| Sistem yönetimi: Startup/Boot/What's Slow | Var | Var (Logon/Boot Tasks, üçüncü taraf servisler, boot gecikmeleri, DPC/kesinti/yanıt vermeyen pencere) | ✅ birim | Tamamlandı, canlı sistem testi eksik |
| Sistem kurtarma (M16) | Kısmi | Var: `recover --yes`, Center Recovery satırı, rapor dosyası, masaüstü `WinForge Recovery.lnk`, `ensure_explorer_shell` | ✅ birim (`recover_rules`), ✅ VM `recover --yes` exit 0 + `recover-report.txt` (Shell `explorer.exe`), ⬜ `WinForge Recovery.lnk` çift tık + çökme senaryosu (Test 8) | Tamamlandı, canlı sistem testi eksik |
| Tek EXE kurulum | `plugin-launcher.exe` (gömülü payload) | **`WinForge Ultimate Installer.exe`** (`scripts/build-ultimate.ps1` → `dist\`, 47,7 MB, payload gömülü; imzasız olduğu açıkça yazılır) | ✅ derleme (WinForge adıyla yeni derleme `d1323812…ab01`, 50.048.512 bayt, 31.12.2026; **VM'de test edilmedi**), 🟡 VM CLI kurulum/kaldırma/rollback/recover/`try 1` (WinRust adlı eski derleme `de2f32f9…6470e` ile) (31.12.2026 ikinci koşu: temiz VM, düzeltilmiş kurucu `de2f32f9…6470e`, tüm adımlar exit 0; GUI çift tık ⬜) | Tamamlandı, canlı sistem testi eksik |
| Kod imzalama | Sertifika yok | İmzasız; imzalı gibi gösterilmez | — | Desteklenmiyor (sertifika yok, dürüst beyan) |

## 2. Desteklenmeyen / eksik kalanlar ve gerekçeleri

- **Antigravity status integration (M14)**: Google Antigravity için bir ajan aracının hook sistemine benzer
  belgelenmiş bir durum arayüzü yok. Kullanıcıdan süreç adı sezgisiyle "durum" uydurmak talimatın
  "sahte özellik koyma" kuralına aykırı olurdu; bu yüzden eklenmedi. Alternatif: Antigravity'nin
  belgelenmiş bir CLI/hook arayüzü yayımlandığında `topbar --hook` altyapısı üzerine eklenebilir.
- **RTL'in özel çizimli metin hizaları (M4)**: `WS_EX_LAYOUTRTL` tüm GUI pencerelerinde açık; ancak
  kendi GDI/D2D çizimini yapan metinlerin hizası ve topbar yüzeyi kapsam dışında kaldı.
- **Canlı Windows testleri (M19)**: Ana bilgisayarda otomatik sistem değişikliği yapılmadı. 31.12.2026'da Hyper-V
  VM'de iki CLI koşusu yapıldı: ilkinde iki kusur bulunup düzeltildi; ikincisi temiz başlangıçla düzeltilmiş kurucuyla
  yapıldı (kurulum 7 plugin, 11 kaldırma, rollback, recover, `try 1`; tümü exit 0, kalıntı yok, kayıt defteri/servis
  eski değerlerine döndü). Kalanlar: GUI çift tık akışı ve elle yapılacak Test 4 (Explorer), Test 6 (güncelleme),
  Test 8 (çökme kurtarma), Test 9 (UAC/SmartScreen + gizli pencere gözlemi), Test 10 (`bench.ps1`), Test 5 uzun (`try 15`).
  Ayrıntı: `docs/M19_VM_TEST_RESULTS.md` (§6 ikinci koşu), `docs/FINAL_INSTALLER_TESTS.md`.

## 3. Sonuç

Uygulama, **oryantasyon (orientation) ve işlev kapsamı bakımından** v0.9.0'a ek olarak Ultimate katmanını
(merkezî günlük + transaction ID + rollback, performans merkezi, kurtarma, Disk Cleaner GUI, ultra yükleyici adı,
6 kabul raporu) içerir. VM'de CLI kurulum/kaldırma/rollback/recover/`try 1` ilk kez uçtan uca çalıştı; ancak
**GUI akışı, Explorer değiştirme, güncelleme, çökme kurtarma, UAC/SmartScreen gözlemi ve 15 dk deneme henüz
yapılmadığı için talimatın istediği "tamamlandı ve test edildi" sınıfına giren özellik sayısı sınırlıdır**;
büyük çoğunluk "tamamlandı, canlı sistem testi eksik" sınıfındadır ve birebir eşdeğerlik onayı verilmez.
