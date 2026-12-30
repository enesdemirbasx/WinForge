# WinRust Ultimate — Çalışma Durumu

> Bu dosya mevcut geliştirme durumunun anlık görüntüsüdür. Tamamlanmayan işler tamamlandı olarak gösterilmez.
> Son güncelleme: 2026-12-30 · Son kayıt (commit): `76777e99` · Dal: `work/w0-m0`

## 1. Özet

| Alan | Durum |
|---|---|
| Hedef | HuhDept/WinRust v0.9.0 eşdeğeri + M0–M21 "Ultimate" masaüstü ekosistemi |
| Aktif milestone | **2.5 Performans Merkezi UI** (tasarım kesin, kodlanmadı) / **2.4 kalan kalemler** |
| Son yeşil derleme ve test | `rtaskmgr-win32` clippy + test yeşil; `debloat` clippy temiz, 27/27 test geçti, ADR 0 ihlal, çeviri 0 hata |
| Çalışma ağacı | Temiz (`git status --short` boş) |

## 2. Tamamlanan Milestone'lar

- **M0–M4**: Temel uygulama kabuğu, görev yöneticisi çekirdeği, sayfalar, tema, çoklu dil altyapısı (13/14 dil `t!`/`tf!`, zh≠tw denetimi).
- **2.2 `perf-core`** (`313010fd`): `winrust-common/src/perf/` — ölçüm, karşılaştırma, depolama, profiller, tetikleyiciler.
- **2.3 Profil + tetikleyici** (`9d8c6cc7`): `profile.rs`, `trigger.rs`, `store.rs`, `measure.rs` tamamlandı ve test edildi.
- **2.4 Commit A** (`76777e99`): debloat item-level kontroller ve kategoriler.
  - `probe.rs` (268), `dns.rs` (138, 2 test), `items.rs` (294, 4 test), `main.rs` (396, 18 test), `catalog.rs`, `journal.rs`, `undo.rs`, `apply.rs` (199, `apply_cat` pub(crate)).
  - CLI: `--items/--item/--cat/--values/--allowlist/--allow/--unallow/--flush/--apply/--undo/--status`.

### Tamamlanan özellikler (kodda ve testte mevcut)

- `common/src/perf/metric.rs`: 9 metrik, `Reading`, `Snapshot` encode/decode.
- `common/src/perf/compare.rs`: `compare_one`/`compare`, `Verdict`, `Change::{delta,pct}` — yalnız gerçek aritmetik, gürültü eşiği ("same", asla "improved").
- `common/src/perf/profile.rs`: 7 profil, 12 eylem, `EXPLICIT_ONLY` = `defender`, `vbs` (yerleşik profillerde asla yok), `Settings` JSON yükle/kaydet (atomik).
- `common/src/perf/trigger.rs`: 19 oyun exe'si, pil tespiti, `decide()` (kapalı→None; oyun→Game; pil→ürün).
- `common/src/perf/store.rs`: before/after anlık görüntü dosyaları (`%ProgramData%\WinRust\perf`).
- `common/src/perf/measure.rs`: gerçek ölçüm (CPU/disk/RAM/serbest/bekleme/arka plan/açılış); CpuTempC ve SearchMs okunamazsa `Unavailable`.
- `common/src/tweaks.rs`: telemetri görevleri, ntfs/bg/vbs registry listeleri.
- debloat: öğe bazlı durum/üret/geri al, DNS hosts yönetimi, günlük ve undo.

## 3. Devam Eden Milestone: 2.5 Performans Merkezi UI

Tasarım kararlaştırıldı, **henüz kod yazılmadı**.

- rtaskmgr-win32 içinde yeni `Page::Center` (NAV sonuna, **Boost'tan sonra**; `NAV` türü `[...; 12]` olacak — üstteki yorum: ayarlar açık sayfa numarasını saklıyor, bu yüzden yeni sayfa yalnız sona eklenebilir).
- 6 kolon: Başlık / Durum / Açıklama / Bileşen / Geri Al / Risk.
- Bölüm başlıkları (`rows::section`): Sistem kartları, Optimizasyonlar (mevcut 12 `boost::Id`), Profiller (7), Ölçüm (9 `Metric`).
- `boost::state_text(st)` ortak fonksiyonuna çıkarılacak (şu an Boost dalı ile tekrar ediyor).
- Butonlar: `CenterApply`, `CenterRevert`, `CenterMeasure`; `Act` karşılıkları.
- `Ui::has_table()` Center'ı kapsayacak; `model/build.rs` sıralama filtresine `| Page::Center`; `app/{clicks,actions,mouse,menus,row_actions}.rs` Center dalları; `draw/table.rs` testleri gözden geçirilecek.
- Profil Apply: `profile::actions_of` → `boost::start(id, true, donors)`; profildeki açılır, olmayan mevcut açık eylemler kapanır; `EXPLICIT_ONLY` (defender/vbs) için ayrı `confirm`; öncesi `measure::take` + `store::save_before`, sonrası `save_after` + `compare::compare`; `Settings.active` güncellenip kaydedilir; başarısızlıkta eski hale dönülür.
- Revert: `Default` profili (tüm boost eylemleri kapanır) + kayıt.
- Measure: arka plan thread, `measure::take(~1.5 sn)`; önce "before" yoksa before kaydı, varsa after + `compare` sonucu sayfada gösterilir.
- Tetikleyici (M7) satırı: aç/kapat, yalnız gerçek oyun süreci tespitinde (varsayılan kapalı).
- Tüm metinler 13 dil `t!`/`tf!`, zh≠tw.

## 4. Eksik Özellikler

### 2.4 kalanı (M6 §9.1–9.15)

- DNS preset/custom seçimi.
- Purge öğe seçimi + dry-run + Advanced + açık onay (§9.13: silinecekler tek tek, önce dry run; varsayılan olarak asla otomatik çalışmaz).
- Startup Manager genişletme.
- What's Slow — yalnız ölçülebilen sonuçlar (§9.15).
- Şu kalemlerin item-level kontrolü: Game / Work / Memory / Quiet / Start-Widgets-PhoneLink / Updater / Defender (sonlandırma denetimi, kapsam açıkça yazılmalı) / NTFS / Background / VBS (varsayılan kapalı, ayrıntılı uyarı, ayrı manuel onay, yeniden başlatma bildirimi, önceki ayar kaydı, geri alma; Windows güvenlik arayüzünü gizlice geçme).
- §9.1 Alt+Tab/oyun algılama: tespit yoksa müdahale yok; §9.3 bellek temizleme açıklaması (dosya önbelleği uyarısı, sahte rakam yok); §9.8 eski uyumluluk uyarısı; §9.10 her ayar ayrı aç/kapa; §9.12 değişen servis/registry/görev gösterimi + her işlemde Undo.

### Öncelik 3: Bileşen derinleştirme

- M5, M8–M15 kalanları.

### Öncelik 4

- **M16**: `tx::rollback` + `--recover` kurtarma paneli + masaüstü erişilebilirlik koruması + Defender kapatma denetim testi.
- **M17**: GUI-only (ekleme/kaldırma GUI'den, §9.7).
- **M19**: Gerçek Windows testleri.
- **M20**: Tek EXE `WinRust Ultimate Installer.exe`.
- **M21**: Karşılaştırma tablosu + 6 rapor: `docs/FINAL_FEATURE_PARITY.md`, `FINAL_INSTALLER_TESTS.md`, `FINAL_PERFORMANCE_REPORT.md`, `FINAL_SECURITY_REPORT.md`, `FINAL_ROLLBACK_REPORT.md`, `FINAL_BUILD_REPORT.md`.
- Sonda: `git push mine work/w0-m0`.

## 5. Değiştirilen Dosyalar

Son kayıt `76777e99` ile birleşmiş durumda; bu dosyanın oluşturulması dışında bu oturumda kod dosyası değiştirilmedi.

2.4 Commit A kapsamı (`plugins/debloat/` altında): `probe.rs`, `dns.rs`, `items.rs`, `main.rs`, `catalog.rs`, `journal.rs`, `undo.rs`, `apply.rs`.
Önceki kayıtlardan (`313010fd`, `9d8c6cc7`): `common/src/perf/{mod,metric,compare,profile,trigger,store,measure}.rs`, `common/src/tweaks.rs`.

Bu dosya: `docs/WORK_STATE.md` (yeni).

## 6. Son Başarılı Derleme ve Test Sonuçları

- Son yeşil derleme: `rtaskmgr-win32` (clippy + test).
- `debloat`: `cargo clippy -j 4 -p <paket> --tests` temiz; `cargo test -j 4 -p <paket>` → **27/27 geçti**.
- `python -X utf8 scripts/check-adr-lines.py` → 0 ihlal.
- `python -X utf8 scripts/check-zh-tw.py` → 0 hata.
- debloat CLI salt okunur duman testleri geçti.
- **Not:** Bu sonuçlar `76777e99` temelinde alınmıştır; `WORK_STATE.md` eklendikten sonra yeniden çalıştırılmadı.

## 7. Mevcut Hatalar

- Bilinen kayıtlı hata yok.
- Önceki oturumda düzeltilenler (arşiv için): `merge_hosts` testi işaretçisiz başarısızdı → test gerçek işaretçili blok üretti; `probe::hosts_block` hiç kullanılmıyordu → `#[cfg(test)]`; `catalog::of_task` → `items.rs::Target::file` içinde kullanıldı; clippy `useless_format` ve `assert_eq!(false)` düzeltildi.

## 8. Bir Sonraki Yapılacak Üç Somut İşlem

1. **`Page::Center` iskeleti**: `model/mod.rs`'e `Page::Center` (Boost'tan sonra), `NAV` 12 öğe (13 dil başlık, tr "Performans Merkezi"), 6 kolon, `every_page_with_table_has_valid_default_sort` testi; `main.rs`'e `mod center;`; `boost/mod.rs`'e `state_text(st)` ortak fonksiyonu.
2. **`src/center/` modülü** (≤300 satır/dosya): sistem kartları, 12 optimizasyon satırı (bileşen/geri al/risk, 13 dil), 7 profil satırı, 9 metrik ölçüm satırı; `model/build.rs` Center dalı ve `| Page::Center` sıralama istisnası.
3. **Bağlantılar ve eylemler**: `app/mod.rs` yeni `Btn`/`Act`, `has_table()`, `page_buttons(Center)`; `clicks/actions/mouse/menus/row_actions` Center dalları; profil Apply/Revert + Measure arka plan thread; ardından `scripts\check.ps1 -p rtaskmgr-win32` + ADR + çeviri kontrolleri, hata düzeltme ve kayıt (`Co-Authored-By: Claude Code <noreply@anthropic.com>`).

---

### Çalışma ortamı notları

- Bash: `export PATH="$HOME/.cargo/bin:/c/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64:$PATH"` gerekli; Python `C:\Users\enesd\AppData\Local\Programs\Python\Python312\python.exe -X utf8`; `-j 4`; kabuk yönetici değil.
- ADR-0001: yeni/değişen `.rs` dosyası ≤300 satır (`#[cfg(test)]` sayılmaz); `cargo fmt` çalıştırılmaz.
- Ana bilgisayarda otomatik sistem değişikliği uygulanmaz; yalnız kod ile unit/CLI salt okunur testleri çalıştırılır.
