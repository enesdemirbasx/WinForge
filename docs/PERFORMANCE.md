# M14 — Performans ölçümleri

Tarih: 29.12.2026 14:50:43. Ölçüm betiği: `scripts/bench-m14.ps1` (yönetici gerektirmez, kalıcı değişiklik
yapmaz; kabuk bileşenlerini çalıştırmaz). Ham çıktı: `target/bench-m14.log`.
İkililer: `payload\` (release, 29.12.2026 14:19–14:22 `build-all.ps1` çıktısı).
Makine: DESKTOP-88FFCCU, 12 mantıksal çekirdek, Windows NT 10.0.26300.0 (Windows 11 IoT Enterprise),
15,9 GB RAM. Yöntem: `Start-Process` → `MainWindowHandle` görünene kadar 25 ms'lik yoklama (açılış süresi),
3 sn boşta bekleme, ardından 5 sn `TotalProcessorTime` farkı (boşta CPU). Bellek: çalışma kümesi (WS) ve özel
(private) bayt, MB. `put`: bileşenin kurulumdaki yeri (`yes` = `payload.txt`, `panel` = ayarlar panelinden).

Bu belge **yalnız ölçülen** sayıları verir. Ölçülemeyenler ayrıca ⬜ listelenir; README'deki benchmark
iddiaları bu makinede doğrulanmamıştır.

## 1. Pencere uygulamaları (ölçüldü)

| Uygulama | Açılış (ms) | WS (MB) | Özel (MB) | Boşta CPU (sn / 5 sn) | Boşta CPU (%1 çekirdek) |
|---|---|---|---|---|---|
| rust-settings.exe | 176 | 50,9 | 16,3 | 0,016 | 0,03 |
| Task manager.exe | 236 | 43,1 | 15,6 | 0,031 | 0,05 |
| wintools.exe | 193 | 15,6 | 2,4 | 0,000 | 0 |
| rust-explorer.exe | 346 | 38,9 | 10,8 | 0,000 | 0 |
| photoview.exe | 77 | 17,2 | 2,5 | 0,000 | 0 |
| oxid-settings.exe | 345 | 197,5 | 246,1 | 0,000 | 0 |
| debloat.exe | penceresiz, hemen çıktı (CLI) | — | — | — | — |
| wiztree.exe | ana pencere tutamacı vermedi (`-1`) | 20 | 2,7 | 0,000 | 0 |

Notlar:
- Boşta CPU tüm ölçülen pencerelerde **≤ 0,05 %1 çekirdek** (5 sn'de ≤ 0,031 sn CPU): "boşta gereksiz CPU
  tüketmemeli" ölçütü bu altı uygulama için karşılanıyor. Bu ölçüm kısa (5 sn) bir örnektir, saatlerce boşta
  kalma testi değildir.
- `oxid-settings.exe` özel baytı (246,1 MB) çalışma kümesinden (197,5 MB) büyük raporlandı: değerler işletim
  sisteminin `Process` sayaçlarının ham çıktısıdır, düzeltilmedi (kaydedilmiş sayfalar WS'ye geri sayılırken
  okuma anları farklı olabilir).
- `debloat.exe` bir komut satırı aracıdır, pencere açmaz; açılış ölçümü bu yöntemle anlamsızdır.
- `wiztree.exe` `MainWindowHandle` yayımlamadığı için açılış süresi yok; bellek ve CPU geçerlidir.
- Bu tablo `rust-settings`/`Task manager`/`rust-explorer`/`wintools` kurulumunun "yer tutucu yok,
  release ikili" olduğunu destekler; 420 ms → 60 ms gibi README iddialarıyla karşılaştırma yapılmadı (README
  iddiası farklı bir makine ve yöntemle ölçülmüştür, §5).

## 2. Dosya arama (kısmen ölçüldü)

| Yöntem | Süre | Sonuç |
|---|---|---|
| `rs.exe notepad` koşu 1/2/3 | 30 / 17 / 20 ms | `C: açılamadı (hata 2). Yönetici olarak çalıştırın ve birimin NTFS olduğundan emin olun.` — **arama yapılmadı** |
| Windows Search (OLE DB `Search.CollatorDSO`) | — | `unavailable (HRESULT özel durum döndürdü: 0x80040E55)` — bu makinede hizmet yok/yanıt vermiyor |
| `cmd /c dir C:\*notepad* /s /b` (Windows kabuğu taraması) | 61.497 ms | 86 satır |

`rs.exe` MFT okumak için yönetici ister (`plugins/rust-search/src/main.rs:1`); bu oturum yönetici kabuğunda
çalışmadığı için **gerçek `rs.exe` arama süresi ölçülmedi**. 61,5 saniyelik `dir /s /b` yalnız kaba bir
"Windows kabuğu tam C: taraması" tabanıdır; `rs.exe` sayısıyla kıyaslanamaz. Yönetici yetkisiyle ölçüm için:
`powershell -NoProfile -File scripts\bench.ps1` (depoda var, yönetici ister).

## 3. Büyük dosya kopyalama (taban ölçüldü)

| İşlem | Süre | Hız | Boyut eşit |
|---|---|---|---|
| `Copy-Item` 256 MB tek dosya (geçici dizin → geçici dizin) | 127 ms | 2.015,4 MB/s | evet |

Bu, aynı diskte Windows PowerShell'in kopyalama tabanıdır (sayfa önbelleği etkili olabilir). Rust Explorer'ın
GUI kopyalama hızı, 5.000 dosyalık ZIP sıkıştırma açma, 1 GB kopya, **ölçülmedi** (§4).

## 4. Ölçülmeyenler (⬜)

| Metrik (talimat M14) | Durum | Neden |
|---|---|---|
| `rs.exe` gerçek arama süresi, C: | ⬜ | yönetici gerekiyor; kullanıcı onayı olmadan yükseltme yapılmadı |
| Windows Search karşılaştırması | ⬜ | hizmet bu makinede 0x80040E55 döndürdü |
| Pencere çizim süresi (ilk kare / boyama) | ⬜ | etkileşimli masaüstü ve ekran yakalama/ölçüm kancası gerekir; betik `MainWindowHandle` süresini verir, kare süresini değil |
| Rust Explorer dosya yöneticisi performansı (gezinme, 10.000+ dosya klasörü, kopyalama hızı, iptal) | ⬜ | GUI etkileşimi ve `.ps1` betiğiyle erişilemeyen sayaçlar gerekir |
| 5.000 dosya ZIP sıkıştırma/açma, 1 GB kopya | ⬜ | `scripts/bench.ps1` kapsamında; yönetici + zaman aşımı nedeniyle koşulmadı |
| GPU kullanımı (rust-glass, D2D/GDI) | ⬜ | etkileşimli oturumda GPU sayaçları (PDH `GPU Engine`) ayrı araç gerektirir |
| Kabuk belleği (topbar + explorer.exe karşılaştırması) | ⬜ | topbar çalıştırılırsa görev çubuğu gizlenir (kullanıcı istemeden başlatılmaz); explorer.exe değiştirilmedi |
| Uzun süreli boşta (saatlerce) bellek/CPU izi | ⬜ | bu koşu 5 sn örnekleme yaptı; uzun izleme VM'de yapılmalı |
| UI bloklanması (uzun disk işlemi sırasında arayüz yanıtı) | ⬜ | elle/etkileşimli test (VM) |

## 5. README benchmark iddiaları — bu makinede doğrulanmadı

README satır 308–339 şu iddiaları verir: arama C: 8.340 ms vs 45 ms (185×), pencere açma 420 vs 60 ms (7×),
kabuk belleği 366 vs 46 MB (8×), ZIP 5.000 dosya 48,4 s vs 0,75 s (64×), 1 GB kopya eşit, boyut karşılaştırması;
ortam "Windows 11 IoT Enterprise 10.0.26300, RTX 4060 Laptop". Bu iddialar **bu ölçümle tekrarlanmadı**:
- `rs.exe` araması yönetici olmadan ölçülemedi (§2);
- Windows Search bu makinede yoktu (§2);
- karşılaştırma yapılan taraf (Windows Explorer kabuğu 366 MB) bu oturumda değiştirilmedi/ölçülmedi;
- `scripts/bench.ps1` yönetici ister ve bu oturumda koşulmadı.

Bu belge README'deki sayıları kopyalamaz; yalnızca kendi ölçtüğünü raporlar. Talimat M14: "Performans
iddialarını test etmeden kopyalama. Gerçek sonuçları ölç ve raporla." — iddiaların doğrulanması yukarıdaki
⬜ kalemler tamamlanınca (yönetici + VM + `scripts/bench.ps1`) yapılabilir.

## 6. Ne değişti / sonuç

- ✅ Ölçüldü: 6 pencere uygulamasının açılış süresi, bellek (WS/özel), boşta CPU; Windows kabuğu `dir /s /b`
  tam C: tarama tabanı; 256 MB tek dosya kopyalama tabanı. Boşta CPU ≤ 0,05 %1 çekirdek.
- ✅ Betik `scripts/bench-m14.ps1` yeniden üretilebilir; `bench-exit=0`.
- ⬜ Açık: `rs.exe` gerçek araması (yönetici), Windows Search, pencere çizim süresi, Rust Explorer GUI kopyalama,
  arşiv/ZIP, GPU, kabuk belleği, uzun boşta izleme, UI bloklanması; README iddiaları doğrulanmadı.
- M14 durumu: 🟡 (ölçüm bölümü yapıldı; yönetici/etkileşimli ölçümler açık).
