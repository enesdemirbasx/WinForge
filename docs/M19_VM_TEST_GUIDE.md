# M19 Canlı VM Test Kılavuzu — Kullanıcının Yapacakları

Tarih: 30.12.2026. Bu belge, kod tarafında yapılamayan kalan işler için kullanıcının
ne yapması gerektiğini adım adım anlatır. Ana bilgisayarda otomatik sistem değişikliği
yapılmadığı için canlı testler sanal makinede (VM) yapılır (talimat §"Geliştirme ve ilk
testler sanal makinede yapılmalıdır").

## 1. M19 için neler gerekli

| Gereksinim | Neden |
|---|---|
| Windows 11 (Hyper-V, VirtualBox veya VMware) sanal makinesi | Restart, Winlogon shell değişimi ve Defender denemeleri ana makineyi etkilememeli |
| VM'de yönetici (administrator) kullanıcı | Kurucu yönetici izni ister (UAC), servis/registry yazar |
| VM anlık görüntüsü (snapshot) — temiz, ağ bağlantısı açık | Her test başarısız olursa temiz duruma dönülür |
| **Ana makinede** `dist\WinRust Ultimate Installer.exe` | Tek EXE; VM'e kopyalanır (paylaşılan klasör veya ISO) |
| Sabır: 2–3 saat | 9–15 arası testler GUI ile, gerçek zamanlı (15 dk deneme, güncelleme) |

Not: Exe imzasızdır (kod imzalama sertifikası yok, §19). SmartScreen "Windows korunan
bilgisayarınızı korudu" uyarısı **göstermesi beklenir**; bu bir hata değildir, "Yine de çalıştır"
ile ilerlenir. Defender kapatılmaz, istisna eklenmez.

## 2. Adım adım test

Her adımda **beklenen** sonucu not al: geçti / kaldı. Kalanları `docs/FINAL_INSTALLER_TESTS.md`
§2 tablosundaki ⬜ satırlarına işlenecek (dosya adını veya ekran görüntüsü yolunu da yaz).

1. **Temiz kurulum (satır 9).** VM'i temiz snapshot'tan aç, `WinRust Ultimate Installer.exe` çalıştır,
   bileşenleri seç (ör. Topbar + Task Manager + Task Manager yanında Search), kur. Beklenen: 3 sayfalık
   grafik kurulum tamamlanır, `%ProgramFiles%\WinRust\WinRust.exe` oluşur, `install.log` hata vermez.
2. **Bileşen kaldırma (satır 10).** Kurulumdan önce `reg query HKCU /s > hkcu_before.txt` ve
   `reg query HKLM\SOFTWARE\WinRust /s > hklm_before.txt` ile kaydet (yönetici CMD). Kur, sonra
   WinRust arayüzünden yalnız kaldır. Beklenen: `hkcu_after.txt` önceki değerlerle aynı, kurucunun
   dokunduğu değerler (`HKCU\Software\rs-shell`, `Winlogon\Shell` vb.) yok.
3. **Journal / geri alma (satır 7, 10).** Kurulum sırasında `%ProgramFiles%\WinRust\journal\<eklenti>.txt`
   dosyasını aç: her satırda `tx|<id>` satırı olmalı. Kaldırmadan sonra aynı dosyalar eski değerleri
   geri yazmalı; elle değiştirdiğin bir değere dokunmamalı.
4. **Explorer'ı değiştirme (satır 11).** Kurulumda "Explorer'ı değiştir" seçeneği ayrı kutu (§8);
   açtıktan sonra oturumu kapat/aç: `rs-shell` + `topbar` gelmeli, `explorer.exe` arka planda olmamalı.
   "Explorer'ı değiştir" kutusunu kapat/aç veya kaldır; beklenen: sistem masası geri döner.
   **Kurtarma yolu:** Ctrl+Alt+Del → Görev Yöneticisi → `explorer.exe` çalıştır → `rs-shell --disable`.
5. **15 dakika deneme modu (satır 12).** Trial kurulumu (hiçbir bileşen kalıcı olmadan) başlat; 15 dk sonra
   görev çubuğunun geri geldiğini doğrula (ekran görüntüsü: 14:59 ve 15:01).
6. **Gerçek sürüm güncellemesi (satır 13).** `scripts\dev-update.ps1` (veya yayındaki manifest) ile
   sürüm atlat: "Auto" modunda kendiliğinden, "Notify" modunda bildirimle güncellenmeli; eski sürüm
   `WinRust Updater.exe` ile değişip yeniden başlamalı.
7. **Kurtarma (satır 14).** Bir testte Explorer'ı/çubuğu boz (ör. `taskkill /f /im topbar.exe`), sonra
   masaüstündeki `WinRust Recovery.lnk` veya `WinRust.exe recover --yes` çalıştır. Beklenen: `Shell`
   değeri düzelir, `explorer.exe` başlar, `%ProgramData%\WinRust\recover-report.txt` yazılır.
8. **Çökme kurtarma (M16).** `rs-shell --overlay` çalışırken `topbar.exe`'yi görev yöneticisinden öldür:
   çubuk ~3 s içinde geri gelmeli; 2 dk içinde 3 kez öldürünce sistem görev çubuğu geri dönmeli.
   (`plugins/rs-shell/src/overlay.rs::overlay_watch`, `restarts.rs`.)
9. **UAC / SmartScreen (satır 15).** SmartScreen uyarısı görünmeli (beklenen, imzasız olduğu için),
   UAC istemi yalnız kurulum/kaldırma için çıkmalı; gizli PowerShell/CMD penceresi açılmamalı (Görev
   Yöneticisi → ayrıntılar / pencere listesi kontrolü).
10. **Performans (`scripts\bench.ps1`).** VM'de çalıştırıp `docs/FINAL_PERFORMANCE_REPORT.md`'deki ⬜
    satırlarını doldur. (Ölçüm VM donanımına bağlı; belgeye VM CPU/RAM notu ekle.)

Sonuçları bu tablo biçiminde geri ver (her satır bir dosya/satır numarasıyla):

```
# | Sonuç | Not / ekran görüntüsü
9 | geçti | install.log temiz, 5 bileşen
10| kaldı | Winlogon\Shell değeri kaldı
...
```

Bu bilgilerle `docs/FINAL_INSTALLER_TESTS.md` §2 ve `docs/FINAL_FEATURE_PARITY.md` "İşlev testi"
sütunu güncellenebilir; o zaman ilgili satırlar "Tamamlandı ve test edildi" sınıfına terfi eder.

## 3. Çeviri (cs / ko) için neler gerekli

`docs/I18N_AUDIT.md`: 4301 `t!`/`tf!` çağrısından **cs 3597**, **ko 2702** tanesinde o dilin kolu yok
(eksik kol İngilizce gösterir). 6300 dizenin kaliteli çevirisi bu oturumda yapılamaz; mekanik çeviri
kullanıcıya yanlış/bozuk metin gösterir ve talimatın "tamamlanmamışı tamamlandı gösterme" kuralına aykırıdır.

Seçenekler:
- **A (en hızlı sonuç):** Ana dili Çekçe / Korece olan bir çevirmen veya güvendiğiniz bir çeviri aracı
  `python -X utf8 scripts/i18n-scan.py cs` çıktısındaki satırları çevirsin; ben kolları koda ekler ve
  test/denetimden geçiririm.
- **B:** Partiler hâlinde ben çevireyim derseniz: "cs için ilk 300 satırı çevir" gibi sırayla ilerleriz;
  her parti ~300 dize, toplam ~21 parti sürer ve Korece için ayrıca ~9 parti. Bu, ayrı bir oturum/çalışma
  demektir; kaliteyi garanti etmek için her partide gözden geçirme gerekir.
- **C:** cs/ko'yu dil listesinden kaldırmak (yalnız tam çevrili diller gösterilir) — kullanıcı kararı;
  şu an ikisi de listede ve İngilizceye düşüyor.

## 4. Antigravity

Google Antigravity'nin belgelenmiş durum/hook arayüzü yok; bu nedenle eklentiye alınmadı
(`docs/FINAL_FEATURE_PARITY.md` §2). Yapılacak bir şey yok; belgelenmiş arayüz yayımlandığında
`topbar --hook` altyapısıyla eklenebilir.
