# WinRust M19 — VM Test Sonuçları (31.12.2026 koşusu)

Rapor klasörü: `docs/vm-reports/winrust-reports/` (16 dosya, `OZET.txt` + `steps.log` + `before`, `after-install`,
`after-uninstall`, `after-rollback`, `after-recover`, `after-trial` raporları + kurulum günlüğü kopyaları + `list-*.txt`).
Çalıştırılan betik: `scripts\vm-run-tests.ps1` (o tarihte `vm-collect.ps1` SHA-256 `52f43e16…0e19`).
Kurucu: `480e9f490ad129cb9dee04d99068ce3664cffb21b7e6f221e5bb7f81e91bc872` (31.12.2026 sabahı derlemesi;
bu oturumdaki düzeltmelerden **önceki** sürüm). Ortam: Hyper-V VM `WinRustTest`, Windows 11 Pro 10.0.26300, 6 CPU, 3,7–3,9 GB RAM,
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

- `C:\Program Files\WinRust\journal\rust-search.txt` (505 bayt, 14:53:09) ve `\rs-launcher`, `\rs-search-C` görevleri
  önceki bir `rust-search` kurulumundan (14:53) kalmıştı. `HKLM\SOFTWARE\WinRust` yoktu, `C:\ProgramData\WinRust` yoktu.
- Sonuç: Test 1'in "temiz kurulum" koşulu sağlanamadı. `rust-search` bu yüzden "zaten inik" dedi ve bu koşuda
  `rust-search` journal'ı **yeniden yazılmadı**.
- Journal içeriği (eski kuruluma ait): `tx|6b3641c0-0`, `svc|WSearch|delayed-auto`, `applied|svc|WSearch|disabled`,
  `reg|HKLM\...\Image File Execution Options\SearchHost.exe|Debugger|-`, `applied|reg|...|REG_SZ|cmd.exe /c exit`,
  `reg|HKCU\...\Search|SearchboxTaskbarMode|REG_DWORD|2`, `applied|...|0`. Biçim ve transaction ID doğru.

### 2.2 Kurulum (`after-install`, 15:40:44)

- Oluşanlar: `C:\Program Files\WinRust\WinRust.exe` (50.046.464 B), `version.txt` (6), `WinRust Updater.exe`,
  `lang.txt` (`tr`), `topbar.exe` süreci (pid 4980), `\WinRust-update [Ready]` görevi,
  `HKLM\SOFTWARE\WinRust\PhotoView\Capabilities` (ApplicationName + 11 uzantı).
- Shell (`explorer.exe`) ve `HKCU\Software\rs-shell` değişmedi (Explorer değiştirme Test 4 kapsamında, açılmadı).
- Tek uyarı: `install.log` → `rtaskmgr-win32: yüklendi geri yükleme noktası oluşturulmadı: SRSetRestorePointW: status 1058`.
  **Ürün hatası değil**: 1058 = `ERROR_SERVICE_DISABLED`, VM'de Sistem Geri Yükleme servisi kapalı. `soft()` ile
  uyarı sayılmış ve günlüğe yazılmış; kurulum exit 0.
- **Kusur (düzeltildi, aşağıda §3.1)**: `topbar.exe` diskte kalırsa geri alma başarısız sayılmıyordu.

### 2.3 Kaldırma (`after-uninstall`, 15:41:18)

- Kaldırılanlar: `rs-launcher`, `rs-search-C` görevleri, `journal` klasörü, `HKCU\Software\rs-shell` yok, PhotoView
  anahtarları (`HKLM\SOFTWARE\WinRust\PhotoView`, `RegisteredApplications` girdisi, `ProgID`) silindi, topbar süreci durdu.
- **Kusur 1 — topbar kalıntısı**: `list-after-uninstall.txt` → `topbar yüklendi`. Yani `C:\Program Files\topbar\topbar.exe`
  diskte kalmıştı; komut yine de "topbar kaldırıldı" ve exit 0 dedi. Bu yüzden `updater_sync()` `topbar.installed()`
  true görüp `\WinRust-update` görevini, `C:\Program Files\WinRust\WinRust.exe`, `WinRust Updater.exe`, `version.txt`
  dosyalarını **silmedi**. `rollback --yes` sonrasında bunlar da silindi.
  Kök neden: `src/install/topbar.rs::bar_uninstall` içindeki `let _ = fs::remove_dir_all(bar_dir())` hatayı yutuyordu
  (topbar.exe `--claude-hooks off` çağrısından sonra 1,5 sn bekleme yeterli olmayabilir; kilitli dosya ya da geç
  kapanan süreç). Düzeltme: `swap::remove_dir(&bar_dir(), 30)` (30 × 100 ms deneme) ve hata olursa `Err` döndürmek.
- **Kusur 2 — boş `HKLM\SOFTWARE\WinRust` anahtarı**: `before`'da yoktu; `pv_uninstall` yalnız `...\WinRust\PhotoView`
  alt anahtarını siliyor, üst anahtar boş kalıyordu (after-uninstall, after-rollback, after-recover, after-trial).
  Düzeltme: PhotoView silindikten sonra anahtar boşsa (içinde başka değer/alt anahtar yoksa) üst anahtar da silinir.
- `rollback --yes` (15:42:06): `C:\Program Files\WinRust` yok, görevler boş, `explorer.exe` ve Shell `explorer.exe` yerinde.
  Boş `HKLM\SOFTWARE\WinRust` yine kaldı (Kusur 2).
- `C:\ProgramData\WinRust\lang.txt` kalır (kullanıcının dil tercihi; tasarım gereği).

### 2.4 Kurtarma (`recover --yes`, 15:42:09) — GEÇTİ

- Exit 0; `C:\ProgramData\WinRust\recover-report.txt` (138 bayt) yazıldı ("Bütün pluginler yok edildi 💥." /
  "Explorer: Windows kabuğu ve görev çubuğu geri geldi." / "Windows güvenliği: anahtarlara dokunulmadı.").
- `explorer.exe` çalışıyor, Shell `explorer.exe`, WinRust dosya/görev/servis kalıntısı yok.

### 2.5 Deneme modu (`try 1`, after-trial 16:15:25) — KISA SÜRE GEÇTİ

- `try 1` exit 0, çıktı "Deneme bitti; her şey eski hâlinde". `after-trial` durumu `after-recover` ile aynı (temiz).
- Rapor zamanı (16:15:25) beklenen (~15:44) değil; fark `try 1` betiğinin 1 dk beklemesine rağmen raporun
  çok sonra alınmasından geliyor. Muhtemel nedenler: deneme sonu MessageBox'ının kullanıcı tarafından geç kapatılması
  veya VM'in askıya alınması. Ürün hatası olduğuna dair kanıt yok; **15 dakikalık uzun test henüz yapılmadı**.

### 2.6 Kurulum günlüğü ve kanıt yolları

- Gerçek günlük: `C:\ProgramData\plugin-launcher\install.log`. Eski `vm-collect.ps1` yanlış yoldan
  (`C:\Program Files\WinRust\install.log`) okuduğu için raporlarda `(missing)` göründü. Toplu kopyalar
  (`install-log-after-install.txt` vb.) doğru yoldan `Copy-Evidence` ile alınmıştı; içerik yukarıdaki §2.2/§2.3 ile uyumlu.
- `vm-collect.ps1` bu koşuda plugin klasörlerini, `HKLM\SOFTWARE\plugin-launcher` anahtarını, IFEO
  `SearchHost.exe`/`taskmgr.exe` Debugger değerini, `SearchboxTaskbarMode` ve `WSearch` başlangıç tipini okumuyordu;
  bu yüzden Test 3 (eski değerlerin geri geldiği) kanıtlanamadı. Betik güncellendi.

## 3. Bu oturumda yapılan düzeltmeler

1. `src/update/mod.rs`: `mod swap;` → `pub(crate) mod swap;` (`remove_dir` erişimi).
2. `src/install/topbar.rs::bar_uninstall`: `fs::remove_dir_all` yerine `crate::update::swap::remove_dir(&bar_dir(), 30)`;
   silme başarısızsa `Uninstall` artık `Err` ("topbar: ...") döner, böylece sahte başarı ve `updater_sync` hatası olmaz.
3. `src/install/tools/apps.rs::pv_uninstall` + `drop_empty_winrust_key`: PhotoView silindikten sonra
   `HKLM\SOFTWARE\WinRust` boşsa (başka değer/alt anahtar yoksa) silinir; `reg query /s` çıktısında kök satırından
   başka satır varsa dokunulmaz.
4. `scripts/vm-collect.ps1`: günlük yolu `C:\ProgramData\plugin-launcher\install.log`; plugin klasörleri
   (top level) bölümü; `HKLM\SOFTWARE\plugin-launcher /s`; IFEO `taskmgr.exe`/`SearchHost.exe` Debugger;
   `HKCU\...\Search\SearchboxTaskbarMode`; `sc.exe qc WSearch`.
5. `scripts/vm-run-tests.ps1`: `Copy-Evidence` artık `after-recover` ve `after-trial` adımlarında da çalışır;
   `$expectedSha` yeni kurucuya güncellendi.

## 4. Yeniden derleme

Düzeltmelerden sonra release derleme yapıldı (`cargo build --release --locked` workspace + `rust-search` + `plugin-launcher`,
payload tazelendi, `dist\WinRust Ultimate Installer.exe`):

- Boyut: 50.049.536 bayt (47,7 MB)
- SHA-256: `de2f32f95ce6bdd7913ad6eca0106f68b0086b9369c99da6346473f7dba6470e`
- İmza: yok (sertifika yok, imzasız olduğu açıkça yazılır).

Not: `scripts\build-plugins.ps1` PowerShell 5.1'de `$ErrorActionPreference='Stop'` ile cargo'nun stderr uyarısı
(`selected_keys is never used`) yüzünden erken durdu; bu yüzden bu oturumda derleme adımları Bash'ten tek tek
çalıştırıldı (aynı cargo komutları, aynı payload kopyalama). Betik değiştirilmedi.

## 5. Yeniden test için gerekenler

1. VM'i **temiz checkpoint'ten** aç; `before` raporunda `HKLM\SOFTWARE\WinRust` → `[exit 1]`, `journal files` → `(missing)`,
   `scheduled tasks` boş olmalı.
2. Yeni `WinRust Ultimate Installer.exe` (yukarıdaki SHA-256) + yeni `scripts\vm-collect.ps1` + `scripts\vm-run-tests.ps1`
   dosyalarını VM'e kopyala; `.\vm-run-tests.ps1 -Installer 'C:\Users\Test1\Desktop\WinRust Ultimate Installer.exe'`.
   Beklenecek yeni kanıtlar: `after-uninstall` raporunda `topbar` klasörü yok ve `list` "yüklenmedi"; `\WinRust-update`
   görevi ve `C:\Program Files\WinRust` **before-uninstall** seviyesine dönmüş; `HKLM\SOFTWARE\WinRust` `[exit 1]`;
   `install.log` rapor içinde; `HKLM\SOFTWARE\plugin-launcher\rtaskmgr-win32` eski Debugger değeri (varsa) geri gelmiş.
3. Elle: Test 4 (Explorer değiştirme), Test 6 (güncelleme; ağ/manifest gerekir), Test 8 (çökme kurtarma),
   Test 9 (UAC/SmartScreen + gizli pencere gözlemi), Test 10 (`bench.ps1` VM'e kopyalanırsa), Test 5 uzun süre (`try 15`).
