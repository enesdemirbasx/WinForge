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
4. Üç dosyayı VM masaüstüne kopyala: `dist\WinForge Ultimate Installer.exe`, `scripts\vm-collect.ps1` ve
   `scripts\vm-run-tests.ps1` (VM'i **temiz** checkpoint'ten açmış ol).
5. **Hızlı yol (otomatik):** VM'de yönetici PowerShell aç → `Set-ExecutionPolicy -Scope Process Bypass` →
   `cd C:\Users\Public\Desktop` → `.\vm-run-tests.ps1 -Installer 'C:\Users\Public\Desktop\WinForge Ultimate Installer.exe'`
   Bu betik önizleme, kurulum, 11 kaldırma, rollback, recover ve `try 1` adımlarını sırayla koşar, her adımda
   `vm-collect.ps1` raporunu ve günlük kopyasını toplar, `OZET.txt` yazar.
6. Bölüm 4'teki elle yapılan testler (Test 4 Explorer, Test 6 güncelleme, Test 8 çökme kurtarma, Test 9
   UAC/SmartScreen gözlemi, `try 15`) ayrıca koşulur. Elle koşulacak her testin sonunda `vm-collect.ps1` çalıştır.
7. Rapor klasörünü (`C:\Users\Public\Desktop\winforge-reports` ya da `C:\Users\Public\Desktop\vm-report-*.txt`)
   ana makinedeki `docs\vm-reports\` klasörüne kopyala, bana haber ver.

Ayrıntı, hata çözümleri ve her testin "Beklenen" sonucu aşağıdaki bölümlerde.

## 0. Kim ne yapıyor?

| İş | Kim | Nasıl |
|---|---|---|
| Dil seçiciyi yalnız tam kalite dillere kısıtlamak (En, Ru, Tr) | **Ben — yapıldı** | `Lang::OFFERED`, 3 seçici, birim test; bkz. bölüm 6 |
| Veri toplama betiği `scripts\vm-collect.ps1` | **Ben — yapıldı** | salt okunur PowerShell betiği; VM'de çalıştıracaksın (bölüm 3) |
| `dist\WinForge Ultimate Installer.exe` derlemesi | **Ben — yapıldı** | `scripts\build-ultimate.ps1`; SHA-256 bölüm 6'da |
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
| `dist\WinForge Ultimate Installer.exe` | Tek EXE; VM'e kopyalanır (bölüm 2.4) |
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
→ New → ad `WinForgeTest` → ISO: Windows 11 ISO'su → RAM 4096 MB → disk 60 GB → Start. Windows'u kur,
sonra menüdeki "Snapshot" ile `temiz` anlık görüntüsü al. Sonraki bölümlerdeki adımlar aynıdır; yalnız
"Hyper-V Yöneticisi" yerine VirtualBox penceresi, "Checkpoint" yerine "Snapshot" kullanılır. Dosya kopyalama
için VirtualBox'ın "Shared Folders" (paylaşılan klasör) özelliğini kullan.

### 2.2 Windows 11 ISO indir (resmî kaynak)

https://www.microsoft.com/software-download/windows11 → "Windows 11 Diski İndir (ISO)" → dil Türkçe
veya İngilizce → 64-bit → indir (yaklaşık 6 GB). İndirdiğin `.iso` dosyasını bir klasöre kaydet
(ör. `C:\Users\enesd\Downloads\Win11.iso`). Başka bir yerden ISO indirme.

### 2.3 VM oluştur ve Windows 11'i kur (sihirbaz sayfa sayfa)

Hyper-V Yöneticisi'nde **sağ paneldeki "New → Virtual Machine…"** (veya üst menü Action → New) tıkla:

| Sihirbaz sayfası | Ne seçeceksin |
|---|---|
| Before You Begin | Next |
| Specify Name and Location | Ad: `WinForgeTest` (konum varsayılan kalsın) → Next |
| Specify Generation | **Generation 2** → Next (Generation 1'de TPM olmadığı için Windows 11 kurulamaz) |
| Assign Memory | **4096 MB**; "Use Dynamic Memory for this virtual machine" kutusunu **boş bırak** (8 GB varsa 8192) → Next |
| Configure Networking | **Default Switch** → Next |
| Connect Virtual Hard Disk | Varsayılan: yeni disk, **60 GB** → Next |
| Installation Options | **"Install an operating system from a bootable image file"** → Browse → indirdiğin `Win11.iso` → Next |
| Summary | Finish |

**Kuruluma başlamadan önce (önerilir):** VM'i başlatmadan, VM'e sağ tık → **Settings → Security →
"Enable Trusted Platform Module"** kutusunu işaretle → Apply → OK. Windows 11 kurulumu TPM 2.0 ister;
Gen 2 VM'de bu kutu varsayılan olarak kapalıdır.

Sonra VM listesinde `WinForgeTest` satırına **çift tık** (Virtual Machine Connection penceresi açılır)
→ **Action → Start** (ya da açılan pencerede Start düğmesi). Pencereye tıkla, klavye/fare VM'e geçer;
geri dönmek için pencere araç çubuğundaki **Release** (ya da Ctrl+Alt dışı tuşlarla) kullan.

**Windows 11 kurulumu (ekranda ne çıkarsa):**

1. Dil/klavye: Türkçe seç; kurulum ekranı bir süre "Windows kuruluyor" diye çalışır.
2. Ürün anahtarı: **"Ürün anahtarım yok"** seç. (Test için lisans gerekmez.)
3. Sürüm: **Windows 11 Pro** seç → kabul → yükleme devam eder, VM birkaç kez yeniden başlar.
4. Kurulumda **"Bu bilgisayar TPM 2.0'ı desteklemiyor / çalıştıramaz"** ya da **"Bu bilgisayar Windows
   11'i çalıştıramaz"** hatası çıkarsa (Gen 2 VM'de vTPM varsayılan kapalıdır; Windows 11 bunu şart
   koşar): Virtual Machine Connection penceresini kapat, VM'i kapat (Hyper-V Yöneticisi → VM sağ tık →
   **Turn Off**, zorla kapat). Sonra VM'e **sağ tık → Settings → Security** → **"Enable Trusted
   Platform Module"** kutusunu işaretle → **Apply → OK** → VM'i **Start** et; kurulum ISO'dan yeniden
   başlar, bu kez TPM 2.0 görünür. (Gen 2 VM'lerde Secure Boot zaten açıktır; TPM kutusu yalnız
   Generation 2'de görünür.)
   *Kutu pasifse ya da hata verirse (ör. "key protector" hatası):* yönetici PowerShell'de
   `Enable-VMTPM -VMName WinForgeTest` çalıştır; VM kapalı olmalı. Hâlâ olmuyorsa Hyper-V Yöneticisi'nde
   ana makine adına sağ tık → Settings → "Enhanced Session Mode" açık mı bak ve VM'i silip Generation 2
   olarak yeniden oluştur (Generation 1'de TPM yoktur).
5. Bölge/düzen: Türkiye / Türkçe klavye.
6. Ağ: "İnternet'e bağlan" ekranında **Microsoft hesabı istemezsen** (yerel hesap için): ekranda
   **Shift+F10** → açılan siyah pencerede `start ms-cxh:localonly` yaz → Enter → ad: `Test`,
   şifre: kendin belirle (not et). Bu pencere açılmıyorsa normal yoldan Microsoft hesabıyla devam et;
   ilk hesap her iki durumda da yöneticidir.
7. Gizlilik seçenekleri → **Kabul** → masaüstü gelir.
8. **Virtual Machine Connection** penceresinde **Enhanced Session**'a geç: araç çubuğu → "Enhanced
   Session" → çözünürlük/ekran ayarları sorulur → Connect. (Gerekirse VM Ayarları → Integration
   Services → **Guest Service Interface** kutusunu işaretle.)

**Kurulum sonrası (Windows'un içinde):**

9. Başlat → Ayarlar → **Windows Update** → "Güncellemeleri denetle" → hepsi yüklenene kadar bekle
   (bir kez; en fazla 20-30 dk). Yeniden başlatma isterse yap.
10. Başlat → çalıştır → `winver` → sürümün Windows 11 Pro olduğunu doğrula.
11. **Checkpoint al (temiz anlık görüntü):** ana makinedeki Hyper-V Yöneticisi → `WinForgeTest`'e
    **sağ tık → Checkpoint** → **sağ tık → Rename → `temiz`**. VM açıkken de alınabilir. Bu andan
    sonra her bozuk testten sonra `temiz` checkpoint'ine **Apply** diyerek saniyeler içinde
    başlangıç durumuna dönebilirsin (test yaparken VM'i bu checkpoint'ten aç).

### 2.4 Dosyaları VM'e kopyala (iki yol — birini seç)

**A yol — Enhanced Session ile ana makinenin diskini paylaş (en kolay):**
1. VM açık ve oturum açılmış haldeyken Virtual Machine Connection → **Local Resources** →
   **Drives** → **More…** → **`C:`** sürücüsünü işaretle → OK → Connect.
2. VM'in dosya gezgini → **Bu Bilgisayar**: ana makinenin `C:` sürücüsü ek bir sürücü (ör.
   `C on enesd`) olarak görünür.
3. Oradan şu üç dosyayı kopyala ve VM masaüstüne yapıştır:
   - `C:\Users\enesd\Projeler\winforge\dist\WinForge Ultimate Installer.exe` → VM'de
     `C:\Users\Public\Desktop\WinForge Ultimate Installer.exe`
   - `C:\Users\enesd\Projeler\winforge\scripts\vm-collect.ps1` → VM'de
     `C:\Users\Public\Desktop\vm-collect.ps1`
   - `C:\Users\enesd\Projeler\winforge\scripts\vm-run-tests.ps1` → VM'de
     `C:\Users\Public\Desktop\vm-run-tests.ps1`

**B yol — PowerShell Direct (ana makinede yönetici PowerShell; VM açık olmalı):**

```powershell
$vm = 'WinForgeTest'
Copy-VMFile -Name $vm -SourcePath 'C:\Users\enesd\Projeler\winforge\dist\WinForge Ultimate Installer.exe' `
  -DestinationPath 'C:\Users\Public\Desktop\WinForge Ultimate Installer.exe' -CreateFullPath -FileSource Host
Copy-VMFile -Name $vm -SourcePath 'C:\Users\enesd\Projeler\winforge\scripts\vm-collect.ps1' `
  -DestinationPath 'C:\Users\Public\Desktop\vm-collect.ps1' -CreateFullPath -FileSource Host
Copy-VMFile -Name $vm -SourcePath 'C:\Users\enesd\Projeler\winforge\scripts\vm-run-tests.ps1' `
  -DestinationPath 'C:\Users\Public\Desktop\vm-run-tests.ps1' -CreateFullPath -FileSource Host
```

B yol "The guest service interface is not enabled" derse: Hyper-V Yöneticisi → VM kapalıyken **sağ tık
→ Settings → Integration Services → Guest Service Interface** işaretle → OK → VM'i başlat.

### 2.5 Kurulumdan önce VM içinde PowerShell'i hazırla

- VM içinde Başlat → **PowerShell** yaz → **Yönetici olarak çalıştır** (UAC "Evet").
- Her test oturumunda (pencereyi yeniden açarsan) önce şunu yaz (oturumluk izin; kalıcı değişiklik
  yapmaz):

```powershell
Set-ExecutionPolicy -Scope Process Bypass
cd C:\Users\Public\Desktop
```

- İlk raporu (kurulumdan önce durum) al ve **kurucuyu henüz çalıştırma**:

```powershell
.\vm-collect.ps1 -Label before -Installer 'C:\Users\Public\Desktop\WinForge Ultimate Installer.exe'
```

- Ekrana `report written: C:\Users\Public\Desktop\vm-report-before-…txt` yazmalı. Bu dosyayı not al;
  içinde `sha256=` satırı `de2f32f9…6470e` olmalı (ana makinedeki exe ile aynı) ve `admin=True` yazmalı.
  VM'de `C:\Program Files\WinForge\journal` veya `\rs-launcher` / `\rs-search-C` görevleri görünüyorsa VM temiz
  checkpoint'ten açılmamıştır; Hyper-V → VM → Checkpoint → Apply ile temiz duruma dönüp tekrar dene.
  Sonra bölüm 4'teki Test 1'e geç (kurucuyu çift tıkla).


## 3. Veri toplama betiği `vm-collect.ps1`

Bu betiğin **hiçbir sistem değişikliği yoktur, salt okunurdur**: yalnız dosyaları ve kayıt defterini okur,
`Desktop\vm-report-<etiket>-<tarih>.txt` yazar. Topladıkları: sistem bilgisi, `WinForge Ultimate
Installer.exe` SHA-256 ve imza durumu, `C:\Program Files\WinForge` ve `C:\ProgramData\WinForge` dosya listesi,
ilgili süreçler, WinForge servisleri ve zamanlanmış görevleri, `HKLM\SOFTWARE\WinForge`,
`HKCU\Software\WinForge`, `HKCU\Software\rs-shell`, `Winlogon\Shell` (HKCU+HKLM), `Run` (HKCU+HKLM),
`Policies\...\System` değeri, `journal\*.txt` içerikleri, `C:\ProgramData\plugin-launcher\install.log`,
`recover-report.txt`, `lang.txt`, plugin klasörleri (topbar, rs-search, rtaskmgr, photoview, rust-settings,
rust-shortcuts, winforge-disk, wintools, winforge-files, debloat, purge, rust-explorer),
`HKLM\SOFTWARE\plugin-launcher`, IFEO `taskmgr.exe`/`SearchHost.exe` Debugger değerleri,
`HKCU\...\Search\SearchboxTaskbarMode`, `sc.exe qc WSearch`.

Kullanımı (VM'de, 2.5'i açtıktan sonra):

```powershell
.\vm-collect.ps1 -Label before -Installer 'C:\Users\Public\Desktop\WinForge Ultimate Installer.exe'
.\vm-collect.ps1 -Label after-install -Installer 'C:\Users\Public\Desktop\WinForge Ultimate Installer.exe'
.\vm-collect.ps1 -Label after-uninstall
.\vm-collect.ps1 -Label after-recover
```

Hangi adımda hangi etiket çalıştırılacağı bölüm 4'te yazılı. Her komutun sonunda ekrana yazılan
`report written: ...` satırındaki dosya senin raporundur.

## 4. Adım adım test (her testte "Beklenen" ve "Topla")

Her adımda sonucu not al: geçti / kaldı. Notlarını bir kâğıda veya aynı etiketle bir `.txt` dosyasına yaz.
Raporların `docs\vm-reports\` klasörüne koyulacak (bölüm 5). **Not (31.12.2026):** ilk koşunun raporları
`docs\vm-reports\eski\` altına taşındı; yeni koşunun raporları yine `docs\vm-reports\winforge-reports\` klasörüne
konur. Yorum: `docs\M19_VM_TEST_RESULTS.md` §6.

### Test 1 — Temiz kurulum (satır 9)
- **Yap:** VM'i `temiz` checkpoint'ten aç. Önce `.\vm-collect.ps1 -Label before -Installer ...` çalıştır.
  Sonra `WinForge Ultimate Installer.exe` çift tıkla. SmartScreen "Windows korunan bilgisayarınızı
  korudu" uyarısı çıkarsa "Diğer bilgi → Yine de çalıştır" (beklenen; imzasız). UAC "Evet".
  Kurucuda bileşenleri seç (ör. Topbar + Task Manager + Task Manager yanında Search), ilerle.
- **Beklenen:** 3 sayfalık grafik kurulum tamamlanır; `C:\Program Files\WinForge\WinForge.exe` oluşur;
  `C:\ProgramData\plugin-launcher\install.log` hata içermez; `HKLM\SOFTWARE\WinForge` yazılır.
- **Topla:** `.\vm-collect.ps1 -Label after-install -Installer ...`

### Test 2 — Bileşen kaldırma ve orijinal değerler (satır 10)
- **Yap:** Test 1'in `after-install` raporunda `Winlogon\Shell` ve `Run` değerlerini gör. Sonra WinForge
  arayüzünden yalnız kaldır (Kaldır düğmesi / bileşen kaldırma sayfası). Kurucu kapanınca:
  `.\vm-collect.ps1 -Label after-uninstall`.
- **Beklenen:** `after-uninstall` raporundaki `HKLM\SOFTWARE\WinForge` boş/ silinmiş; `HKCU\Software\rs-shell`
  yok; `Winlogon\Shell` (HKCU) yeniden `explorer.exe` (ya da önceki değeri); kurucunun dokunduğu
  görev/servis/Registry değerleri yok; `before` raporundaki değerlerle fark yok. Elle değiştirdiğin bir
  değere dokunulmamış olmalı.
- **Topla:** `after-uninstall` (yukarıdaki komut).

### Test 3 — Journal / transaction ID / geri alma (satır 7, 10)
- **Yap:** Kurulumdan sonra `C:\Program Files\WinForge\journal\*.txt` dosyalarını aç (rapor zaten içerir).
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
- **Yap:** `WinForge Ultimate Installer.exe try 15` (veya kurucudaki deneme seçeneği) çalıştır; 15 dakika bekle.
  `try` komutu `--yes` kabul etmez (kötü argüman, exit 2).
- **Beklenen:** 14:59'da hâlâ deneme modunda, 15:01'de sistem görev çubuğu (`explorer.exe`) geri gelmiş;
  kalıcı bileşen kalmamış. Ekran görüntüsü: 14:59 ve 15:01 (Win+Shift+S veya PrtSc).
- **Topla:** 15 dakika sonra `.\vm-collect.ps1 -Label after-trial`.

### Test 6 — Gerçek sürüm güncellemesi (satır 13)
- **Yap:** `scripts\dev-update.ps1` (ana makinede; VM'in ağdan erişebileceği bir yayın/manifest
  noktası gerekir) veya ayarlardaki güncelleme kanalı. "Auto" modunda kendiliğinden, "Notify" modunda
  bildirimle güncellemeli.
- **Beklenen:** Eski sürüm `WinForge Updater.exe` ile değişir ve WinForge yeniden başlar; sürüm numarası
  artar; `install.log` / güncelleme geçmişi yeni sürümü yazar. (Bu adım ağ/manifest gerektirir; VM'de
  yapılamazsa "⚠ ağ/manifest yok — atlandı" diye not et, gizleme.)
- **Topla:** `.\vm-collect.ps1 -Label after-update`.

### Test 7 — Kurtarma (satır 14)
- **Yap:** Bir testte Explorer'ı/çubuğu boz (ör. Görev Yöneticisi'nden `topbar.exe`'yi öldür veya
  `Winlogon\Shell`'i değiştir). Sonra masaüstündeki `WinForge Recovery.lnk` kısayoluna çift tıkla veya
  `WinForge.exe recover --yes` çalıştır.
- **Beklenen:** `Shell` değeri düzelir, `explorer.exe` başlar, `C:\ProgramData\WinForge\recover-report.txt`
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
2. Ana makinede `C:\Users\enesd\Projeler\winforge\docs\vm-reports\` klasörüne şunları koy:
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
  `powershell -ExecutionPolicy Bypass -File scripts\build-ultimate.ps1` → `dist\WinForge Ultimate Installer.exe`.
  Bu derlemenin SHA-256'sı `de2f32f95ce6bdd7913ad6eca0106f68b0086b9369c99da6346473f7dba6470e` (50.049.536 bayt);
  ayrıntı `docs\FINAL_BUILD_REPORT.md`'de. VM'e kopyaladığın exe'nin
  SHA-256'sı `vm-collect.ps1` raporunda çıkar; iki değer aynı olmalı (yanlış exe'yi test etmediğinden
  emin olursun).

## 7. Sorun giderme

- **Masaüstü gelmiyor / çubuk yok:** Ctrl+Alt+Del → Görev Yöneticisi → "Yeni görev" →
  `explorer.exe` → sonra `rs-shell.exe --disable` (veya `C:\Program Files\WinForge\WinForge.exe recover --yes`).
- **Kurulum ortada kaldı:** VM'i `temiz` checkpoint'e geri al (Hyper-V → VM → Checkpoint → Apply).
- **Betik çalışmıyor:** PowerShell yönetici mi? `Set-ExecutionPolicy -Scope Process Bypass` yazdın mı?
  Dosya adı `vm-collect.ps1` mi (`.txt` uzantısı olmamalı)?
- **`.\vm-collect.ps1 : The term '.\vm-collect.ps1' is not recognized…` hatası:** PowerShell o klasörde
  `vm-collect.ps1` adlı dosyayı bulamadı. Kontrol et:
  `Get-ChildItem C:\Users\Public\Desktop, $env:USERPROFILE\Desktop | Where-Object Name -like 'vm-collect*'`
  Dosya yoksa 2.4'teki kopyalamayı yap (dosya `C:\Users\Public\Desktop` yerine kendi masaüstüne
  kopyalanmış olabilir). Dosya başka yerdeyse tam yolunu yaz:
  `& 'C:\Users\Test\Desktop\vm-collect.ps1' -Label before -Installer 'C:\Users\Public\Desktop\WinForge Ultimate Installer.exe'`
  (ya da önce `cd` ile dosyanın bulunduğu klasöre git).
- **Rapor yolu:** Betik raporu komutu çalıştırdığın klasöre yazar (`C:\Users\Public\Desktop`).

## 8. Antigravity

Google Antigravity'nin belgelenmiş durum/hook arayüzü yok; bu nedenle eklentiye alınmadı
(`docs/FINAL_FEATURE_PARITY.md` §2). Yapılacak bir şey yok; belgelenmiş arayüz yayımlandığında
`topbar --hook` altyapısıyla eklenebilir.
