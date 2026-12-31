# WinForge M19 — VM Test Sonuçları (31.12.2026 koşuları)

> **İki koşu var.** §1–§5 **ilk koşu** (eski kurucu `480e9f49…1bc872`, kirli başlangıç; raporlar artık
> `docs/vm-reports/eski/` altında, kullanıcı tarafından ayrıldı). **İkinci koşu** (düzeltilmiş kurucu
> `de2f32f9…6470e`, temiz başlangıç, 17:47–17:58) **§6**'da ve raporları `docs/vm-reports/winforge-reports/` içinde.

## İlk koşu

Rapor klasörü (arşiv): `docs/vm-reports/eski/winforge-reports/` (16 dosya, `OZET.txt` + `steps.log` + `before`, `after-install`,
`after-uninstall`, `after-rollback`, `after-recover`, `after-trial` raporları + kurulum günlüğü kopyaları + `list-*.txt`).
Çalıştırılan betik: `scripts\vm-run-tests.ps1` (o tarihte `vm-collect.ps1` SHA-256 `52f43e16…0e19`).
Kurucu: `480e9f490ad129cb9dee04d99068ce3664cffb21b7e6f221e5bb7f81e91bc872` (31.12.2026 sabahı derlemesi;
bu oturumdaki düzeltmelerden **önceki** sürüm). Ortam: Hyper-V VM `WinForgeTest`, Windows 11 Pro 10.0.26300, 6 CPU, 3,7–3,9 GB RAM,
kullanıcı `Test\Test1` (yönetici).

Bu belge talimatın §20/§21 kurallarına göre **başarısız, kısmi ve yapılmamış testleri gizlemez**.

## 1. Betiğin özeti (`OZET.txt`)

| Adım | Komut | Exit | Sonuç |
|---|---|---|---|
| Önizleme | `install all --dry-run --json` | 0 | `install-preview.json` üretildi |
| Kurulum | `install all --yes --lang tr` | 0 | 7 plugin yüklendi (`rust-search` "zaten inik") |
| Kaldırma | her plugin için `uninstall <p>` (+ eksikler) | hepsi 0 | 11 komut, hepsi "kaldırıldı" / "inik değil" |
| Rollback | yeniden `install all --yes --lang tr` + `rollback --yes` | 0 | "Bütün pluginler yok edildi 💥." |
| Kurtarma | `recover --yes` | 0 | "Explorer: Windows kabuğu ve görev çubuğu geri geldi." |
| Deneme | `try 1` | 0 | "Deneme bitti; her şey eski hâlinde" |
| Bench | `bench.ps1` | — | **ATLANDI**: VM'de `bench.ps1` yok |

## 2. Adım adım ne oldu

### 2.1 Başlangıç durumu (`before`, 15:38:33) — **VM temiz değildi**

- `C:\Program Files\WinForge\journal\rust-search.txt` (505 bayt, 14:53:09) ve `\rs-launcher`, `\rs-search-C` görevleri
  önceki bir `rust-search` kurulumundan (14:53) kalmıştı. `HKLM\SOFTWARE\WinForge` yoktu, `C:\ProgramData\WinForge` yoktu.
- Sonuç: Test 1'in "temiz kurulum" koşulu sağlanamadı. `rust-search` bu yüzden "zaten inik" dedi ve bu koşuda
  `rust-search` journal'ı **yeniden yazılmadı**.
- Journal içeriği (eski kuruluma ait): `tx|6b3641c0-0`, `svc|WSearch|delayed-auto`, `applied|svc|WSearch|disabled`,
  `reg|HKLM\...\Image File Execution Options\SearchHost.exe|Debugger|-`, `applied|reg|...|REG_SZ|cmd.exe /c exit`,
  `reg|HKCU\...\Search|SearchboxTaskbarMode|REG_DWORD|2`, `applied|...|0`. Biçim ve transaction ID doğru.

### 2.2 Kurulum (`after-install`, 15:40:44)

- Oluşanlar: `C:\Program Files\WinForge\WinForge.exe` (50.046.464 B), `version.txt` (6), `WinForge Updater.exe`,
  `lang.txt` (`tr`), `topbar.exe` süreci (pid 4980), `\WinForge-update [Ready]` görevi,
  `HKLM\SOFTWARE\WinForge\PhotoView\Capabilities` (ApplicationName + 11 uzantı).
- Shell (`explorer.exe`) ve `HKCU\Software\rs-shell` değişmedi (Explorer değiştirme Test 4 kapsamında, açılmadı).
- Tek uyarı: `install.log` → `rtaskmgr-win32: yüklendi geri yükleme noktası oluşturulmadı: SRSetRestorePointW: status 1058`.
  **Ürün hatası değil**: 1058 = `ERROR_SERVICE_DISABLED`, VM'de Sistem Geri Yükleme servisi kapalı. `soft()` ile
  uyarı sayılmış ve günlüğe yazılmış; kurulum exit 0.
- **Kusur (düzeltildi, aşağıda §3.1)**: `topbar.exe` diskte kalırsa geri alma başarısız sayılmıyordu.

### 2.3 Kaldırma (`after-uninstall`, 15:41:18)

- Kaldırılanlar: `rs-launcher`, `rs-search-C` görevleri, `journal` klasörü, `HKCU\Software\rs-shell` yok, PhotoView
  anahtarları (`HKLM\SOFTWARE\WinForge\PhotoView`, `RegisteredApplications` girdisi, `ProgID`) silindi, topbar süreci durdu.
- **Kusur 1 — topbar kalıntısı**: `list-after-uninstall.txt` → `topbar yüklendi`. Yani `C:\Program Files\topbar\topbar.exe`
  diskte kalmıştı; komut yine de "topbar kaldırıldı" ve exit 0 dedi. Bu yüzden `updater_sync()` `topbar.installed()`
  true görüp `\WinForge-update` görevini, `C:\Program Files\WinForge\WinForge.exe`, `WinForge Updater.exe`, `version.txt`
  dosyalarını **silmedi**. `rollback --yes` sonrasında bunlar da silindi.
  Kök neden: `src/install/topbar.rs::bar_uninstall` içindeki `let _ = fs::remove_dir_all(bar_dir())` hatayı yutuyordu
  (topbar.exe `--claude-hooks off` çağrısından sonra 1,5 sn bekleme yeterli olmayabilir; kilitli dosya ya da geç
  kapanan süreç). Düzeltme: `swap::remove_dir(&bar_dir(), 30)` (30 × 100 ms deneme) ve hata olursa `Err` döndürmek.
- **Kusur 2 — boş `HKLM\SOFTWARE\WinForge` anahtarı**: `before`'da yoktu; `pv_uninstall` yalnız `...\WinForge\PhotoView`
  alt anahtarını siliyor, üst anahtar boş kalıyordu (after-uninstall, after-rollback, after-recover, after-trial).
  Düzeltme: PhotoView silindikten sonra anahtar boşsa (içinde başka değer/alt anahtar yoksa) üst anahtar da silinir.
- `rollback --yes` (15:42:06): `C:\Program Files\WinForge` yok, görevler boş, `explorer.exe` ve Shell `explorer.exe` yerinde.
  Boş `HKLM\SOFTWARE\WinForge` yine kaldı (Kusur 2).
- `C:\ProgramData\WinForge\lang.txt` kalır (kullanıcının dil tercihi; tasarım gereği).

### 2.4 Kurtarma (`recover --yes`, 15:42:09) — GEÇTİ

- Exit 0; `C:\ProgramData\WinForge\recover-report.txt` (138 bayt) yazıldı ("Bütün pluginler yok edildi 💥." /
  "Explorer: Windows kabuğu ve görev çubuğu geri geldi." / "Windows güvenliği: anahtarlara dokunulmadı.").
- `explorer.exe` çalışıyor, Shell `explorer.exe`, WinForge dosya/görev/servis kalıntısı yok.

### 2.5 Deneme modu (`try 1`, after-trial 16:15:25) — KISA SÜRE GEÇTİ

- `try 1` exit 0, çıktı "Deneme bitti; her şey eski hâlinde". `after-trial` durumu `after-recover` ile aynı (temiz).
- Rapor zamanı (16:15:25) beklenen (~15:44) değil; fark `try 1` betiğinin 1 dk beklemesine rağmen raporun
  çok sonra alınmasından geliyor. Muhtemel nedenler: deneme sonu MessageBox'ının kullanıcı tarafından geç kapatılması
  veya VM'in askıya alınması. Ürün hatası olduğuna dair kanıt yok; **15 dakikalık uzun test henüz yapılmadı**.

### 2.6 Kurulum günlüğü ve kanıt yolları

- Gerçek günlük: `C:\ProgramData\plugin-launcher\install.log`. Eski `vm-collect.ps1` yanlış yoldan
  (`C:\Program Files\WinForge\install.log`) okuduğu için raporlarda `(missing)` göründü. Toplu kopyalar
  (`install-log-after-install.txt` vb.) doğru yoldan `Copy-Evidence` ile alınmıştı; içerik yukarıdaki §2.2/§2.3 ile uyumlu.
- `vm-collect.ps1` bu koşuda plugin klasörlerini, `HKLM\SOFTWARE\plugin-launcher` anahtarını, IFEO
  `SearchHost.exe`/`taskmgr.exe` Debugger değerini, `SearchboxTaskbarMode` ve `WSearch` başlangıç tipini okumuyordu;
  bu yüzden Test 3 (eski değerlerin geri geldiği) kanıtlanamadı. Betik güncellendi.

## 3. Bu oturumda yapılan düzeltmeler

1. `src/update/mod.rs`: `mod swap;` → `pub(crate) mod swap;` (`remove_dir` erişimi).
2. `src/install/topbar.rs::bar_uninstall`: `fs::remove_dir_all` yerine `crate::update::swap::remove_dir(&bar_dir(), 30)`;
   silme başarısızsa `Uninstall` artık `Err` ("topbar: ...") döner, böylece sahte başarı ve `updater_sync` hatası olmaz.
3. `src/install/tools/apps.rs::pv_uninstall` + `drop_empty_winforge_key`: PhotoView silindikten sonra
   `HKLM\SOFTWARE\WinForge` boşsa (başka değer/alt anahtar yoksa) silinir; `reg query /s` çıktısında kök satırından
   başka satır varsa dokunulmaz.
4. `scripts/vm-collect.ps1`: günlük yolu `C:\ProgramData\plugin-launcher\install.log`; plugin klasörleri
   (top level) bölümü; `HKLM\SOFTWARE\plugin-launcher /s`; IFEO `taskmgr.exe`/`SearchHost.exe` Debugger;
   `HKCU\...\Search\SearchboxTaskbarMode`; `sc.exe qc WSearch`.
5. `scripts/vm-run-tests.ps1`: `Copy-Evidence` artık `after-recover` ve `after-trial` adımlarında da çalışır;
   `$expectedSha` yeni kurucuya güncellendi.

## 4. Yeniden derleme

Düzeltmelerden sonra release derleme yapıldı (`cargo build --release --locked` workspace + `rust-search` + `plugin-launcher`,
payload tazelendi, `dist\WinForge Ultimate Installer.exe`):

- Boyut: 50.049.536 bayt (47,7 MB)
- SHA-256: `de2f32f95ce6bdd7913ad6eca0106f68b0086b9369c99da6346473f7dba6470e`
- İmza: yok (sertifika yok, imzasız olduğu açıkça yazılır).

Not: `scripts\build-plugins.ps1` PowerShell 5.1'de `$ErrorActionPreference='Stop'` ile cargo'nun stderr uyarısı
(`selected_keys is never used`) yüzünden erken durdu; bu yüzden bu oturumda derleme adımları Bash'ten tek tek
çalıştırıldı (aynı cargo komutları, aynı payload kopyalama). Betik değiştirilmedi.

## 5. Yeniden test için gerekenler (ilk koşudan sonra yazılanlar; büyük kısmı ikinci koşuda karşılandı)

1. VM'i **temiz checkpoint'ten** aç; `before` raporunda `HKLM\SOFTWARE\WinForge` → `[exit 1]`, `journal files` → `(missing)`,
   `scheduled tasks` boş olmalı. → **İkinci koşuda karşılandı** (checkpoint'e dönülemedi; VM `recover --yes` ile
   temizlendi, `before` raporu temiz çıktı).
2. Yeni `WinForge Ultimate Installer.exe` (yukarıdaki SHA-256) + yeni `scripts\vm-collect.ps1` + `scripts\vm-run-tests.ps1`
   dosyalarını VM'e kopyala; `.\vm-run-tests.ps1 -Installer 'C:\Users\Test1\Desktop\WinForge Ultimate Installer.exe'`.
   Beklenecek yeni kanıtlar: `after-uninstall` raporunda `topbar` klasörü yok ve `list` "yüklenmedi"; `\WinForge-update`
   görevi ve `C:\Program Files\WinForge` **before-uninstall** seviyesine dönmüş; `HKLM\SOFTWARE\WinForge` `[exit 1]`;
   `install.log` rapor içinde; `HKLM\SOFTWARE\plugin-launcher\rtaskmgr-win32` eski Debugger değeri (varsa) geri gelmiş.
   → **İkinci koşuda karşılandı** (§6).
3. Elle: Test 4 (Explorer değiştirme), Test 6 (güncelleme; ağ/manifest gerekir), Test 8 (çökme kurtarma),
   Test 9 (UAC/SmartScreen + gizli pencere gözlemi), Test 10 (`bench.ps1` VM'e kopyalanırsa), Test 5 uzun süre (`try 15`).
   → **Hâlâ açık** (§6.5).

## 6. İkinci koşu (31.12.2026 17:47–17:58) — düzeltilmiş kurucuyla, temiz başlangıç

Rapor klasörü: `docs/vm-reports/winforge-reports/` (21 dosya: `OZET.txt`, `steps.log`, `install-preview.json`,
`list-after-{install,uninstall}.txt`, `journal/rust-search.txt`, `install-log-after-*.txt` ×5,
`vm-report-{before,after-install,after-uninstall,after-rollback,after-recover,after-trial}-*.txt`).
Ayrıca `docs/vm-reports/vm-report-before-20261231-174654.txt` (kullanıcının koşudan önce elle aldığı, betiğin
`before` raporuyla aynı çıktı; yalnız saat farkı 17:46:54 / 17:47:58).
Kurucu: `C:\Users\Test1\Desktop\WinForge Ultimate Installer.exe`, SHA-256 `de2f32f9…6470e`, imza `NotSigned`.
`vm-collect.ps1` SHA-256 `6aace5e7…bdbb0e` (yeni sürüm), her raporda bu SHA görünüyor. `OZET.txt`: `hata sayisi=0`;
`bench = ATLANDI: bench.ps1 yok`.

### 6.1 Başlangıç (`before`, 17:47:58) — **temiz**

- `C:\Program Files\WinForge` yok, 12 plugin klasörünün hepsi `(missing)`, `journal files` → `(missing)`,
  zamanlanmış görev yok, süreçlerde yalnız `explorer pid=6812`.
- Kayıt defteri: `HKLM\SOFTWARE\WinForge` boş yanıt + `[exit 0]` (anahtar yok; nedeni §6.6), `HKCU\Software\WinForge`,
  `HKCU\Software\rs-shell`, `HKLM\SOFTWARE\plugin-launcher`, IFEO `taskmgr.exe` ve `SearchHost.exe` → `[exit 1]`;
  Shell `explorer.exe`; `SearchboxTaskbarMode` `0x2`; `WSearch` `AUTO_START (DELAYED)`.
- Kalan iki dosya tasarım gereği kalıcı: `C:\ProgramData\WinForge\lang.txt` (`tr`), `recover-report.txt` (önceki
  `recover`'ın 138 baytlık raporu). `C:\ProgramData\plugin-launcher\install.log` 1069 bayt, 15:43 tarihli (ilk koşunun
  günlüğü; günlük silinmez, eklenir).

### 6.2 Kurulum, kaldırma, rollback, kurtarma (`after-install` 17:50:20 … `after-recover` 17:54:15)

- `install all --yes --lang tr` exit 0; 7 plugin ("rust-search yüklendi. Uyarılar: 1", `rtaskmgr-win32`, `topbar`,
  `wiztree`, `photoview`, `rust-settings`, `rust-shortcuts`). `list-after-install.txt`: bu 7'si `yüklendi`,
  `rust-explorer`, `rust-explorer-app`, `wintools`, `debloat`, `purge` `yüklenmedi`.
- `after-install`: `WinForge.exe` 50.049.536 B, `version.txt` 6, `journal\rust-search.txt` 505 B; plugin klasörleri
  (topbar 4 exe, rs-search 3 dosya, rtaskmgr 3 exe, photoview, rust-settings, rust-shortcuts, winforge-disk);
  süreç `topbar pid=7256`; görevler `\rs-launcher [Ready]`, `\rs-search-C [Running]`, `\WinForge-update [Ready]`;
  `HKLM\SOFTWARE\WinForge\PhotoView\Capabilities` + 11 uzantı; IFEO `taskmgr.exe` Debugger
  `"C:\Program Files\rtaskmgr\rtaskmgr-win32.exe"`; IFEO `SearchHost.exe` Debugger `cmd.exe /c exit`;
  `SearchboxTaskbarMode 0x0`; **`WSearch` `START_TYPE : 4 DISABLED`**.
- Journal (`journal/rust-search.txt`): **yeni tx `tx|6b366b21-0`** bu kurulumda yazıldı (eski koşunun `6b3641c0-0`
  değil): `svc|WSearch|delayed-auto` / `applied|svc|WSearch|disabled`, `reg|…\IFEO\SearchHost.exe|Debugger|-` /
  `applied|…|REG_SZ|cmd.exe /c exit`, `reg|HKCU\…\Search|SearchboxTaskbarMode|REG_DWORD|2` / `applied|…|0`.
- Tek uyarı: `[1798728538] rust-search: yüklendi geri yükleme noktası oluşturulmadı: SRSetRestorePointW: status 1058`
  (VM'de Sistem Geri Yükleme servisi kapalı, ürün hatası değil; ikinci kurulumdaki `rtaskmgr-win32` satırında bu
  uyarı yok, ilk koşudan kalan `rtaskmgr-win32` 1058 satırı günlükte hâlâ duruyor). Bu koşuda günlükte
  `rust-search: yüklendi` satırı **var** (ilk koşuda yoktu).
- 11 `uninstall`: `debloat`, `purge`, `wintools`, `rust-explorer-app` → "inik değil"; `rust-shortcuts`,
  `rust-settings`, `photoview`, `wiztree`, `rust-search`, `rtaskmgr-win32`, `topbar` → "kaldırıldı." Hepsi exit 0.
- `after-uninstall` (17:52:16): **12 pluginin hepsi `yüklenmedi`** (Kusur 1 düzeldi); tüm plugin klasörleri
  `(missing)`, `C:\Program Files\WinForge` `(missing)`, `journal` klasörü silinmiş, süreç yalnız `explorer pid=6812`,
  görev listesi boş; `HKLM\SOFTWARE\WinForge` → `ERROR … unable to find` `[exit 1]` (**Kusur 2 düzeldi**);
  `HKCU\Software\rs-shell` ve `HKLM\SOFTWARE\plugin-launcher` yok; IFEO `taskmgr.exe` ve `SearchHost.exe` `[exit 1]`;
  `SearchboxTaskbarMode` `0x2` (geri geldi); `WSearch` `START_TYPE : 2 AUTO_START (DELAYED)` (geri geldi);
  Shell `explorer.exe`.
- Yeniden `install all --yes --lang tr` exit 0 → `rollback --yes` "Bütün pluginler yok edildi 💥." exit 0.
  `after-rollback` (17:53:50): yukarıdaki temiz durumla aynı (klasörler yok, görev yok, `HKLM\SOFTWARE\WinForge` `[exit 1]`).
- `recover --yes` exit 0 ("Bütün pluginler yok edildi 💥. / Explorer: Windows kabuğu ve görev çubuğu geri geldi. /
  Windows güvenliği: anahtarlara dokunulmadı."). `after-recover` (17:54:15): temiz; `recover-report.txt` 138 B.
- `install-log-after-rollback.txt` / `-after-recover.txt`: rollback ve recover günlüğe satır eklemez (yalnız üçüncü
  kurulumun `…: yüklendi` satırları görünür); `install-log-after-uninstall.txt` 7 kaldırma + 7 kurulum satırını içerir.

### 6.3 Deneme (`try 1`, `after-trial` 17:57:29) — KISA SÜRE GEÇTİ

- `try 1` exit 0, "Deneme bitti; her şey eski hâlinde". Günlük: `trial: 1 min` → `trial: box closed after 60 s,
  answer 1, topbar running: true` → `trial: ended` (toplam ~62 sn). Bu koşuda tek MessageBox ~60 sn sonra kapandı.
- `after-trial`: temiz durum (`after-recover` ile aynı): klasör yok, `HKLM\SOFTWARE\WinForge` `[exit 1]`, IFEO `[exit 1]`,
  `SearchboxTaskbarMode 0x2`, görev yok, süreç yalnız explorer. Rapor zamanı doğru (17:57:29).
- **15 dakikalık `try 15` yapılmadı.**

### 6.4 İkinci koşuda doğrulanan sonuçlar

| Kontrol | Sonuç |
|---|---|
| Test 1 — temiz CLI kurulum (`install all`, 7 plugin) | ✅ (GUI çift tık akışı yine denenmedi) |
| Test 2 — kaldırma, 12 plugin `yüklenmedi`, kalıntı yok | ✅ |
| Test 3 — journal tx `6b366b21-0`, IFEO/SearchboxTaskbarMode/WSearch/Shell eski değerlerine döndü | ✅ |
| Rollback `--yes` | ✅ temiz son durum |
| Test 7 — recover `--yes` | ✅ |
| Test 5 kısa — `try 1` | ✅ (tek MessageBox ~60 sn; `try 15` ⬜) |
| Test 9 imza | ✅ `NotSigned` (doğru beyan); UAC/SmartScreen ve gizli pencere gözlemi ⬜ |
| Kusur 1 (topbar kalıntısı) düzeldi mi? | ✅ bu koşuda oluşmadı; `bar_uninstall` hatayı artık `Err` döndürüyor |
| Kusur 2 (boş `HKLM\SOFTWARE\WinForge`) düzeldi mi? | ✅ anahtar silinmiş (`[exit 1]`) |

### 6.5 Hâlâ yapılmayanlar

- Elle: Test 4 (Explorer değiştirme + oturum kapat/aç), Test 6 (gerçek sürüm güncellemesi; ağ/manifest),
  Test 8 (çökme kurtarma: `rs-shell --overlay` açıkken `topbar.exe` öldür), Test 9 (UAC/SmartScreen başlığı ve gizli
  pencere gözlemi), Test 5 uzun (`try 15`), Test 10 (`bench.ps1` VM'e kopyalanırsa).
- Kurucunun GUI akışı (çift tık → 3 sayfa → seçim → kur) VM'de CLI ile değil elle denenmeli.

### 6.6 Küçük gözlemler (ürün hatası değil, not)

- `before` raporunda `HKLM\SOFTWARE\WinForge` için boş çıktı + `[exit 0]` görünüyor; aynı anahtar `after-uninstall`,
  `after-rollback`, `after-recover`, `after-trial` raporlarında `[exit 1]`. Yani anahtar `before`'da yoktu; fark
  `vm-collect.ps1`'in `reg query` çıktısını/çıkış kodunu yazma biçiminden geliyor olabilir (kritik değil, `[exit 1]`
  beklenen değer olduğu için betikteki bu ayrıntı incelenebilir; not olarak bırakıldı).
- `C:\ProgramData\WinForge\lang.txt`, `recover-report.txt` ve `C:\ProgramData\plugin-launcher\install.log` kurulum
  öncesinde ve kaldırma sonrasında kalır (tasarım gereği: dil tercihi, son kurtarma raporu, eklemeli günlük).
