# WinForge Ultimate — Son Performans Raporu (M21 / FINAL_PERFORMANCE_REPORT)

Kaynak: `docs/PERFORMANCE.md` (ölçüm 29.12.2026 14:50, `scripts/bench-m14.ps1`, ham çıktı `target/bench-m14.log`).
Makine: 12 mantıksal çekirdek, Windows 11 IoT Enterprise 10.0.26300, 15,9 GB RAM. Bu rapor **yalnız ölçülen**
sayıları taşır; ⬜ satırları ölçülmemiştir ve öyle işaretlenir.

## 1. Pencere uygulamaları (ölçüldü)

| Uygulama | Açılış (ms) | WS (MB) | Özel (MB) | Boşta CPU (%1 çekirdek) |
|---|---|---|---|---|
| rust-settings.exe | 176 | 50,9 | 16,3 | 0,03 |
| Task manager.exe | 236 | 43,1 | 15,6 | 0,05 |
| wintools.exe | 193 | 15,6 | 2,4 | 0 |
| rust-explorer.exe | 346 | 38,9 | 10,8 | 0 |
| photoview.exe | 77 | 17,2 | 2,5 | 0 |
| oxid-settings.exe | 345 | 197,5 | 246,1* | 0 |
| wiztree.exe | ⬜ (pencere tutamacı yok) | 20 | 2,7 | 0 |

\* OS `Process` sayacının ham değeri; düzeltilmedi. Boşta CPU 5 sn örneklemedir (≤0,031 sn), uzun süreli izleme değildir.

## 2. Arama, kopyalama (taban)

- `rs.exe notepad`: 30 / 17 / 20 ms → `C: açılamadı (hata 2). Yönetici olarak çalıştırın…` — **arama yapılmadı** (yönetici yok).
- Windows Search: `0x80040E55` (hizmet yanıt vermiyor).
- `dir /s /b` tam C: tabanı: 61.497 ms. Karşılaştırma değil, kaba taban.
- `Copy-Item` 256 MB tek dosya: 127 ms (2.015 MB/s, sayfa önbelleği olabilir). Explorer GUI kopyası ölçülmedi.

## 3. Ölçülmeyenler (⬜)

`rs.exe` gerçek arama süresi, Windows Search karşılaştırması, pencere çizim karesi, Rust Explorer gezinme/kopyalama/
iptal, 5.000 dosya ZIP, 1 GB kopya, GPU kullanımı, kabuk belleği (topbar + explorer.exe kıyası), saatlerce boşta
izleme, uzun işlemde UI yanıtı. README'deki 420→60 ms, 185× gibi iddialar **bu makinede doğrulanmadı** ve
kopyalanmadı (talimat M14).

## 4. Sonuç

- "Boşta gereksiz CPU tüketmemeli": altı pencere için ✅ (≤0,05 %1 çekirdek, kısa örnek).
- "Bellek makul / hızlı açılış": ölçülen değerler yukarıda; hedef tabanla kıyas ⬜ (VM + yönetici gerekli).
- Genel performans iddiası: **kısmen doğrulandı**; tam doğrulama için `scripts/bench.ps1` yönetici + VM oturumu.
