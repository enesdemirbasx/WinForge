# M19 Canlı VM Test Kılavuzu — Adım Adım (Kullanıcı İçin)

Tarih: 30.12.2026. Bu belge, kod tarafında yapılamayan kalan işler için kullanıcının ne yapacağını
adım adım anlatır. Ana bilgisayarda otomatik sistem değişikliği yapılmadığı için canlı testler sanal
makinede (VM) yapılır (talimat §"Geliştirme ve ilk testler sanal makinede yapılmalıdır").

## Hızlı başlangıç: sırasıyla yapılacaklar

1. **Yönetici PowerShell aç** (Başlat → "PowerShell" → sağ tık → Yönetici olarak çalıştır → Evet).
2. Şunu çalıştır, sonra bilgisayarı yeniden başlat:
   `Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V -All`
3. Başlat → **Hyper-V Yöneticisi** → New → Virtual Machine → Generation 2 → 4096 MB RAM → 60 GB disk
   → Windows 11 ISO'su. Windows'u kur, bir kez Update çalıştır, **Checkpoint** al (`temiz`).
4. İki dosyayı VM masaüstüne kopyala: `dist\WinRust Ultimate Installer.exe` ve `scripts\vm-collect.ps1`.
5. VM'de yönetici PowerShell aç → `Set-ExecutionPolicy -Scope Process Bypass` →
   `cd C:\Users\Public\Desktop` → `.\vm-collect.ps1 -Label before -Installer 'C:\Users\Public\Desktop\WinRust Ultimate Installer.exe'`
6. Bölüm 4'teki 10 testi sırayla koş; her testin sonunda o testin yazdığı `-Label` ile `vm-collect.ps1` çalıştır.
7. `vm-report-*.txt` dosyalarını ana makinedeki `docs\vm-reports\` klasörüne kopyala, bana haber ver.

Ayrıntı, hata çözümleri ve her testin "Beklenen" sonucu aşağıdaki bölümlerde.

## 0. Kim ne yapıyor?

| İş | Kim | Nasıl |
|---|---|---|
| Dil seçiciyi yalnız tam kalite dillere kısıtlamak (En, Ru, Tr) | **Ben — yapıldı** | `Lang::OFFERED`, 3 seçici, birim test; bkz. bölüm 6 |
| Veri toplama betiği `scripts\vm-collect.ps1` | **Ben — yapıldı** | salt okunur PowerShell betiği; VM'de çalıştıracaksın (bölüm 3) |
| `dist\WinRust Ultimate Installer.exe` derlemesi | **Ben — yapıldı** | `scripts\build-ultimate.ps1`; SHA-256 bölüm 6'da |
| VM kurulumu, kurucuyu çalıştırma, 10 canlı test | **Sen** | bölüm 2 ve 4; bende VM ve yönetici oturumu yok, ana makinede sistem değişikliği yasak |
| Rapor dosyalarını karşılaştırma, `FINAL_INSTALLER_TESTS.md` §2 ve `FINAL_FEATURE_PARITY.md` satırlarını güncelleme | **Ben** | sen `vm-report-*.txt` dosyalarını `docs\vm-reports\` klasörüne koyunca (bölüm 5) |

Kısacası: **VM'yi sen açıp testleri koşacaksın, topladığın raporları bana getireceksin; kod, belge ve
karşılaştırmayı ben tamamlayacağım.** Toplama işini makineye bırakmak için `vm-collect.ps1` yazdım:
her adımda tek komut çalıştırman yeterli, gerisini betik toplar.

## 1. M19 için neler gerekli

| Gereksinim | Neden |
|---|---|
| Windows 11 sanal makinesi (Hyper-V, VirtualBox veya VMware) | Restart, Winlogon shell değişimi ve Defender denemeleri ana makineyi etkilememeli |
| VM'de yönetici (administrator) kullanıcı | Kurucu yönetici izni ister (UAC), servis/registry yazar |
| VM anlık görüntüsü (checkpoint/snapshot) — temiz, ağ bağlantısı açık | Test başarısız olursa temiz duruma dönülür |
| `dist\WinRust Ultimate Installer.exe` | Tek EXE; VM'e kopyalanır (bölüm 2.4) |
| `scripts\vm-collect.ps1` | VM'de her adımda rapor toplar (bölüm 3) |
| Sabır: 2–3 saat | 5. ve 6. testler gerçek zamanlı (15 dk deneme, güncelleme) |

Not: Exe imzasızdır (kod imzalama sertifikası yok, §19). SmartScreen "Windows korunan bilgisayarınızı
korudu" uyarısı **göstermesi beklenir**; bu bir hata değildir, "Yine de çalıştır" ile ilerlenir. Defender
kapatılmaz, istisna eklenmez.

## 2. VM kurulumu (Hyper-V ile, Windows 11 Pro'da hazır gelir)

> **En sık yapılan hata:** Komutu normal (yönetici olmayan) PowerShell'e yapıştırmak.
> O zaman şu hata çıkar: `Enable-WindowsOptionalFeature : İstenen işlem için yükseltme gerekiyor.`
> Bu, komutun yanlış olduğu anlamına gelmez; **pencere yönetici olarak açılmamış** demektir
> ("yükseltme" = yönetici izni, UAC). Çözümü 2.1'deki 1. adım: pencereyi yönetici olarak aç.

### 2.1 Hyper-V'yi aç — 6 adım

1. **Yönetici PowerShell aç:** Başlat düğmesine bas, "PowerShell" yaz → çıkan "Windows PowerShell"
   sonucuna **sağ tık → Yönetici olarak çalıştır** → "Bu uygulamanın cihazınızda değişiklik yapmasına
   izin verilsin mi?" sorusuna **Evet**. (Kısayol: **Win+X** → **Terminal (Yönetici)**.)
   Pencere başlığında **"Yönetici"** yazıyorsa doğru penceredesin. Yazmıyorsa kapat, tekrar dene.
2. **Windows sürümünü kontrol et** (Hyper-V yalnız Pro, Enterprise, Education'da vardır; Home'da yoktur):
   aynı pencerede `winver` yaz → çıkan pencerede "Windows 11 Pro" yazmalı. "Home" yazıyorsa
   Hyper-V'yi atla, 2.1'in sonundaki **VirtualBox** yoluna geç.
3. **Komutu çalıştır** (her şeyi tek satırda kopyala, Enter):

   ```powershell
   Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V -All
   ```

   Sonuçta `RestartNeeded : True` ya da işlemin tamamlandığını söyleyen bir çıktı gelir.
   Komut birkaç dakika sürebilir.
4. **Bilgisayarı yeniden başlat** (komut bunu kendisi yapmaz; sen Başlat → Yeniden başlat yap).
5. **Hyper-V Yöneticisi'ni aç:** Başlat → "Hyper-V Yöneticisi" yaz → aç (`virtmgmt.msc`).
   Açılıyorsa kurulum tamam. Açılmıyorsa 3. adımdaki komutun çıktısında hata olup olmadığına bak.
6. **Kontrol etmek istersen** (isteğe bağlı, yönetici PowerShell): `Get-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V-All | Select-Object State`
   → `State : Enabled` yazmalı.

**"İstenen işlem için yükseltme gerekiyor" hatası yine çıkarsa:** pencere hâlâ yönetici değildir
(UAC'de "Hayır" denmiş olabilir). 1. adımı tekrarla ve pencerenin başlığında "Yönetici" yazdığından emin ol.
Kurumsal/okul hesabı olan bir bilgisayarda BT yöneticisi Hyper-V'yi kapatmış olabilir; o durumda
VirtualBox'a geç.

**VirtualBox yolu (Hyper-V yoksa veya Home sürümüyse):** https://www.virtualbox.org → Windows yükleyicisi
→ New → ad `WinRustTest` → ISO: Windows 11 ISO'su → RAM 4096 MB → disk 60 GB → Start. Windows'u kur,
sonra menüdeki "Snapshot" ile `temiz` anlık görüntüsü al. Sonraki bölümlerdeki adımlar aynıdır; yalnız
"Hyper-V Yöneticisi" yerine VirtualBox penceresi, "Checkpoint" yerine "Snapshot" kullanılır. Dosya kopyalama
için VirtualBox'ın "Shared Folders" (paylaşılan klasör) özelliğini kullan.

### 2.2 Windows 11 ISO indir (resmî kaynak)

https://www.microsoft.com/software-download/windows11 → "Windows 11 Diski İndir (ISO)" → dil Türkçe
veya İngilizce → 64-bit. Başka bir yerden ISO indirme.

### 2.3 VM oluştur ve kur

1. Hyper-V Yöneticisi → **New → Virtual Machine**.
2. Ad: `WinRustTest`; **Generation 2**.
3. Bellek: **4096 MB** (8 GB verebilirsen 8192), Dynamic Memory kapat.
4. Ağ: **Default Switch** (internet için).
5. Sanal disk: 60 GB (varsayılan).
6. "Install an operating system from a bootable image file" → indirdiğin ISO'yu seç.
7. Finish et → VM'e bağlan (Connect / Bağlan) → Start → Windows kurulumu:
   - "Ürün anahtarım yok" seç, sürüm **Windows 11 Pro**.
   - Yerel hesap oluştur (ilk hesap yöneticidir); adı basit olsun (ör. `Test`).
8. Kurulum bitince: VM Ayarları → **Security → Enable Trusted Platform Module (vTPM)** açık olsun
   (Windows 11 için gerekir; Hyper-V bunu kendisi hazırlar).
9. Windows Update'i bir kez çalıştır, masaüstüne gelecek şekilde bekle.
10. VM'e sağ tık → **Checkpoint** → adı `temiz`. Her test tamamına dönebilmek için bu checkpoint'i koru.

### 2.4 Dosyaları VM'e kopyala

**A yol (en kolay — Enhanced Session):** VM açıkken araç çubuğu → **Enhanced Session** → "Local
Resources" → "Drives" → "More…" → ana makinenin `C:` sürücüsünü işaretle → Connect. VM'in Dosya
Gezgini'nde artık ana makinenin diskleri görünür; iki dosyayı VM masaüstüne kopyala:

- `C:\Users\enesd\Projeler\winrust\dist\WinRust Ultimate Installer.exe` → VM'de
  `C:\Users\Public\Desktop\WinRust Ultimate Installer.exe`
- `C:\Users\enesd\Projeler\winrust\scripts\vm-collect.ps1` → VM'de
  `C:\Users\Public\Desktop\vm-collect.ps1`

**B yol (PowerShell Direct — ana makinede yönetici PowerShell):**

```powershell
$vm = 'WinRustTest'
Copy-VMFile -Name $vm -SourcePath 'C:\Users\enesd\Projeler\winrust\dist\WinRust Ultimate Installer.exe' `
  -DestinationPath 'C:\Users\Public\Desktop\WinRust Ultimate Installer.exe' -CreateFullPath -FileSource Host
Copy-VMFile -Name $vm -SourcePath 'C:\Users\enesd\Projeler\winrust\scripts\vm-collect.ps1' `
  -DestinationPath 'C:\Users\Public\Desktop\vm-collect.ps1' -CreateFullPath -FileSource Host
```

### 2.5 Metin/komut penceresini hazırla

- VM içinde Başlat → PowerShell → **Yönetici olarak çalıştır** (UAC "Evet").
- Her test penceresinde önce şunu yaz (oturumluk izin, kalıcı değişiklik yapmaz):

```powershell
Set-ExecutionPolicy -Scope Process Bypass
cd C:\Users\Public\Desktop
```

## 3. Veri toplama betiği `vm-collect.ps1`

Bu betiğin **hiçbir sistem değişikliği yoktur, salt okunurdur**: yalnız dosyaları ve kayıt defterini okur,
`Desktop\vm-report-<etiket>-<tarih>.txt` yazar. Topladıkları: sistem bilgisi, `WinRust Ultimate
Installer.exe` SHA-256 ve imza durumu, `C:\Program Files\WinRust` ve `C:\ProgramData\WinRust` dosya listesi,
ilgili süreçler, WinRust servisleri ve zamanlanmış görevleri, `HKLM\SOFTWARE\WinRust`,
`HKCU\Software\WinRust`, `HKCU\Software\rs-shell`, `Winlogon\Shell` (HKCU+HKLM), `Run` (HKCU+HKLM),
`Policies\...\System` değeri, `journal\*.txt` içerikleri, `install.log`, `recover-report.txt`, `lang.txt`.

Kullanımı (VM'de, 2.5'i açtıktan sonra):

```powershell
.\vm-collect.ps1 -Label before -Installer 'C:\Users\Public\Desktop\WinRust Ultimate Installer.exe'
.\vm-collect.ps1 -Label after-install -Installer 'C:\Users\Public\Desktop\WinRust Ultimate Installer.exe'
.\vm-collect.ps1 -Label after-uninstall
.\vm-collect.ps1 -Label after-recover
```

Hangi adımda hangi etiket çalıştırılacağı bölüm 4'te yazılı. Her komutun sonunda ekrana yazılan
`report written: ...` satırındaki dosya senin raporundur.

## 4. Adım adım test (her testte "Beklenen" ve "Topla")

Her adımda sonucu not al: geçti / kaldı. Notlarını bir kâğıda veya aynı etiketle bir `.txt` dosyasına yaz.
Raporların `docs\vm-reports\` klasörüne koyulacak (bölüm 5).

### Test 1 — Temiz kurulum (satır 9)
- **Yap:** VM'i `temiz` checkpoint'ten aç. Önce `.\vm-collect.ps1 -Label before -Installer ...` çalıştır.
  Sonra `WinRust Ultimate Installer.exe` çift tıkla. SmartScreen "Windows korunan bilgisayarınızı
  korudu" uyarısı çıkarsa "Diğer bilgi → Yine de çalıştır" (beklenen; imzasız). UAC "Evet".
  Kurucuda bileşenleri seç (ör. Topbar + Task Manager + Task Manager yanında Search), ilerle.
- **Beklenen:** 3 sayfalık grafik kurulum tamamlanır; `C:\Program Files\WinRust\WinRust.exe` oluşur;
  `C:\Program Files\WinRust\install.log` hata içermez; `HKLM\SOFTWARE\WinRust` yazılır.
- **Topla:** `.\vm-collect.ps1 -Label after-install -Installer ...`

### Test 2 — Bileşen kaldırma ve orijinal değerler (satır 10)
- **Yap:** Test 1'in `after-install` raporunda `Winlogon\Shell` ve `Run` değerlerini gör. Sonra WinRust
  arayüzünden yalnız kaldır (Kaldır düğmesi / bileşen kaldırma sayfası). Kurucu kapanınca:
  `.\vm-collect.ps1 -Label after-uninstall`.
- **Beklenen:** `after-uninstall` raporundaki `HKLM\SOFTWARE\WinRust` boş/ silinmiş; `HKCU\Software\rs-shell`
  yok; `Winlogon\Shell` (HKCU) yeniden `explorer.exe` (ya da önceki değeri); kurucunun dokunduğu
  görev/servis/Registry değerleri yok; `before` raporundaki değerlerle fark yok. Elle değiştirdiğin bir
  değere dokunulmamış olmalı.
- **Topla:** `after-uninstall` (yukarıdaki komut).

### Test 3 — Journal / transaction ID / geri alma (satır 7, 10)
- **Yap:** Kurulumdan sonra `C:\Program Files\WinRust\journal\*.txt` dosyalarını aç (rapor zaten içerir).
- **Beklenen:** Her journal dosyasında `tx|<id>` satırı var ve geri alma `after-uninstall` raporunda
  eski değerleri geri yazmış; yalnız uygulamanın değiştirdiği değerler geri dönmüş.
- **Topla:** Test 1 ve Test 2 raporlarındaki `journal files` bölümü yeterli; ayrı komut gerekmez.

### Test 4 — Explorer'ı değiştirme ve geri dönme (satır 11)
- **Yap:** Kurulumda "Explorer'ı değiştir" kutusunu aç (ayrı seçenek, §8). Oturumu kapat/aç (Sign out →
  Sign in). Gözlemle. Sonra aynı kutuyu kapat veya kaldır; tekrar oturum kapat/aç.
  **Kurtarma yolu (çalışıyorsa dene):** Ctrl+Alt+Del → Görev Yöneticisi → "Yeni görev" → `explorer.exe`
  çalıştır → `rs-shell.exe --disable` (veya `plugin-launcher uninstall rs-shell`).
- **Beklenen:** Açıkken `rs-shell.exe` + `topbar.exe` gelir, `explorer.exe` arka planda çalışmaz.
  Kapatınca sistem masaüstü (`explorer.exe`) geri döner; masaüstü erişilemez kalmaz.
- **Topla:** Oturum açtıktan sonra `.\vm-collect.ps1 -Label after-explorer` (süreçler + `Winlogon\Shell`
  bölümü kanıt olur).

### Test 5 — 15 dakika deneme modu (satır 12)
- **Yap:** `plugin-launcher try 15 --yes` (veya kurucudaki deneme seçeneği) çalıştır; 15 dakika bekle.
- **Beklenen:** 14:59'da hâlâ deneme modunda, 15:01'de sistem görev çubuğu (`explorer.exe`) geri gelmiş;
  kalıcı bileşen kalmamış. Ekran görüntüsü: 14:59 ve 15:01 (Win+Shift+S veya PrtSc).
- **Topla:** 15 dakika sonra `.\vm-collect.ps1 -Label after-trial`.

### Test 6 — Gerçek sürüm güncellemesi (satır 13)
- **Yap:** `scripts\dev-update.ps1` (ana makinede; VM'in ağdan erişebileceği bir yayın/manifest
  noktası gerekir) veya ayarlardaki güncelleme kanalı. "Auto" modunda kendiliğinden, "Notify" modunda
  bildirimle güncellemeli.
- **Beklenen:** Eski sürüm `WinRust Updater.exe` ile değişir ve WinRust yeniden başlar; sürüm numarası
  artar; `install.log` / güncelleme geçmişi yeni sürümü yazar. (Bu adım ağ/manifest gerektirir; VM'de
  yapılamazsa "⚠ ağ/manifest yok — atlandı" diye not et, gizleme.)
- **Topla:** `.\vm-collect.ps1 -Label after-update`.

### Test 7 — Kurtarma (satır 14)
- **Yap:** Bir testte Explorer'ı/çubuğu boz (ör. Görev Yöneticisi'nden `topbar.exe`'yi öldür veya
  `Winlogon\Shell`'i değiştir). Sonra masaüstündeki `WinRust Recovery.lnk` kısayoluna çift tıkla veya
  `WinRust.exe recover --yes` çalıştır.
- **Beklenen:** `Shell` değeri düzelir, `explorer.exe` başlar, `C:\ProgramData\WinRust\recover-report.txt`
  yazılır. Masaüstü erişilebilir kalır.
- **Topla:** `.\vm-collect.ps1 -Label after-recover`.

### Test 8 — Çökme kurtarma (M16)
- **Yap:** `rs-shell --overlay` çalışırken Görev Yöneticisi'nden `topbar.exe`'yi öldür; 3 saniye bekle.
  Sonra 2 dakika içinde 3 kez öldür.
- **Beklenen:** İlk ölümde çubuk ~3 saniyede geri gelir; 2 dakikada 3 ölümcül çökmede sistem görev
  çubuğu (`explorer.exe`) geri döner (program kendini durdurur, masaüstü sahipsiz kalmaz).
  (`plugins/rs-shell/src/overlay.rs::overlay_watch`, `restarts.rs`.)
- **Topla:** `.\vm-collect.ps1 -Label after-crash`.

### Test 9 — UAC / SmartScreen (satır 15)
- **Yap:** Kurulum ve kaldırma sırasında UAC istemini gözle; Görev Yöneticisi → Ayrıntılar ve pencere
  listesinde gizli PowerShell/CMD penceresi ara.
- **Beklenen:** SmartScreen uyarısı yalnız imzasız exe için çıkar (beklenen); UAC istemi yalnız
  kurulum/kaldırma için çıkar; hiçbir gizli PowerShell/CMD penceresi açılmaz; Defender kapatılmaz,
  istisna eklenmez.
- **Topla:** Gözlem notu + Test 1/2 raporlarındaki `processes` bölümü.

### Test 10 — Performans (`scripts\bench.ps1`, satır 16)
- **Yap:** VM'de `powershell -ExecutionPolicy Bypass -File scripts\bench.ps1` çalıştır; çıktıyı ve VM
  CPU/RAM bilgisini not et (rapor `system` bölümünde var).
- **Beklenen:** `docs/FINAL_PERFORMANCE_REPORT.md`'deki ölçüm satırları dolar; VM donanımına bağlıdır,
  belgeye VM CPU/RAM notu eklenir.
- **Topla:** `bench.ps1` çıktısını `docs\vm-reports\bench.txt` olarak kaydet.

Sonuçlarını ayrıca şu tablo biçiminde de özetle (her satır `FINAL_INSTALLER_TESTS.md` §2'deki satır
numarasıyla):

```
# | Sonuç | Not / ekran görüntüsü
9 | geçti | install.log temiz, 3 bileşen
10| kaldı | Winlogon\Shell değeri kaldı
...
```

## 5. Raporları bana getirme (senin yapacağın son adım)

1. VM'den ana makineye `vm-report-*.txt` dosyalarını kopyala: Enhanced Session'daki paylaşılan sürücüyle
   (iki yönlü çalışır), ya da VM'de dosyayı seç → Ctrl+C → ana makinede `docs\vm-reports\` klasörüne
   Ctrl+V.
2. Ana makinede `C:\Users\enesd\Projeler\winrust\docs\vm-reports\` klasörüne şunları koy:
   - `vm-report-*.txt` (tüm etiketler: before, after-install, after-uninstall, after-explorer, …)
   - `note.txt` (test tablon ve kısa gözlemlerin; ekran görüntüleri varsa yolları)
   - `bench.txt` (Test 10 çıktısı; varsa)
3. Bana "raporlar `docs\vm-reports\` klasöründe" de. Ben şunları yapacağım:
   - `before` / `after-install` / `after-uninstall` raporlarını karşılaştırıp Registry, journal ve
     görev/servis farklarını yorumlayacağım;
   - `docs\FINAL_INSTALLER_TESTS.md` §2'deki ⬜ satırlarını geçti/kaldı olarak güncelleyeceğim;
   - `docs\FINAL_FEATURE_PARITY.md` "İşlev testi" sütununu güncelleyeceğim;
   - kalan bir hata varsa kodu düzeltip testleri koşacağım ve `docs\WORK_STATE.md`'yi güncelleyeceğim.

## 6. Yeniden derleme ve çeviri durumu

- **Dil seçici (2. işlem):** Artık dil seçicilerde yalnız **English, Русский, Türkçe** görünür
  (`Lang::OFFERED = [En, Ru, Tr]`, `common/src/i18n.rs`). Kısmi çevrili 12 dil (cs, ko, ja, pt, zh, …)
  seçicide yok. Windows arayüz dili bu üçünden değilse İngilizceye düşer; kullanıcının daha önce yazdığı
  `lang.txt` değeri yine okunur (mevcut seçim silinmez). Ayrıntı: `docs/I18N_AUDIT.md`.
- **Exe'yi yeniden derlemek (gerekirse):**
  `powershell -ExecutionPolicy Bypass -File scripts\build-ultimate.ps1` → `dist\WinRust Ultimate Installer.exe`.
  Bu derlemenin SHA-256'sı `docs\FINAL_BUILD_REPORT.md`'de yazılıdır. VM'e kopyaladığın exe'nin
  SHA-256'sı `vm-collect.ps1` raporunda çıkar; iki değer aynı olmalı (yanlış exe'yi test etmediğinden
  emin olursun).

## 7. Sorun giderme

- **Masaüstü gelmiyor / çubuk yok:** Ctrl+Alt+Del → Görev Yöneticisi → "Yeni görev" →
  `explorer.exe` → sonra `rs-shell.exe --disable` (veya `C:\Program Files\WinRust\WinRust.exe recover --yes`).
- **Kurulum ortada kaldı:** VM'i `temiz` checkpoint'e geri al (Hyper-V → VM → Checkpoint → Apply).
- **Betik çalışmıyor:** PowerShell yönetici mi? `Set-ExecutionPolicy -Scope Process Bypass` yazdın mı?
  Dosya adı `vm-collect.ps1` mi (`.txt` uzantısı olmamalı)?
- **Rapor yolu:** Betik raporu komutu çalıştırdığın klasöre yazar (`C:\Users\Public\Desktop`).

## 8. Antigravity

Google Antigravity'nin belgelenmiş durum/hook arayüzü yok; bu nedenle eklentiye alınmadı
(`docs/FINAL_FEATURE_PARITY.md` §2). Yapılacak bir şey yok; belgelenmiş arayüz yayımlandığında
`topbar --hook` altyapısıyla eklenebilir.
