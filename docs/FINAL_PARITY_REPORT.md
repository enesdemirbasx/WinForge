# M15 — Son Eşdeğerlik Raporu (FINAL_PARITY_REPORT)

Tarih: 29.12.2026. Kapsam: HuhDept/WinRust v0.9.0 (`b2ee254`) kaynağı → bu depodaki uygulama.
Bu rapor talimatın §21 kuralına uyar: **bütün özellikler test edilmeden birebir aynı olduğu onaylanmaz**;
otomatik testi geçen ama gerçek Windows'ta uçtan uca doğrulanmayan özellikler "kısmi" sayılır.

Okuma kılavuzu:
- **Orijinalde var mı?** = talimatın istediği özellik WinForge v0.9.0 kaynağında var mı (kaynak incelemesi).
- **Yeni uygulama** = bu depodaki durum (değişiklik/eksik/derleme).
- **Test** = bu oturumda yapılan doğrulama düzeyi: birim/entegrasyon ✅, gerçek Windows E2E ⬜, ölçüm ✅/⬜.
- **Sonuç**: ✅ eşdeğer ve doğrulandı · 🟡 kaynakta var, otomatik test geçti, E2E yok · ⬜ eksik/ölçülmedi.

## 1. Özet tablo

| Özellik | Orijinalde var mı? | Yeni uygulama | Test | Sonuç |
|---|---|---|---|---|
| Kaynaktan derlenebilir (Rust stable, MSVC, Win32, workspace) | Evet | MSVC 1.101.0 `/stable-x86_64-pc-windows-msvc`; `scripts/build-all.ps1` `build-exit=0`; `plugin-launcher.exe` 49.667.584 B | `cargo clippy -D warnings` + testler: **3109 passed / 0 failed / 55 ignored** (57 `test result` satırı, `target/check-msvc.log`); release derleme | ✅ |
| Tek yükleyici + bileşen seçimi + bağımlılık sırası (`plugin-launcher` / `WinForge.exe`) | Evet (`src/main.rs` PLUGINS 4 grup, `selection.rs`) | Değişmedi | `install-selection`, `cli-list`, `install-preview` birim ✅; VM E2E ⬜ | 🟡 |
| Journal / rollback / başarısız kurulumdan dönme | Evet (`src/install/journal*`, `rollback()`) | Değişmedi | `install-journal` (10), `common/src/journal.rs` (6), `update-swap` ✅; VM E2E ⬜ | 🟡 |
| 15 dk "try" modu | Evet (`trial.rs`, `cli.rs try`) | Değişmedi | Birim testleri mevcut ✅; canlı süre testi ⬜ | 🟡 |
| İmzalı manifest'li otomatik güncelleme (ed25519) | Evet (`src/update/`, `update-key.pub`, `winforge-sign`) | Değiştirilmedi; imzasız exe uyarısı açık | `update-manifest`, `update-swap`, `update-schedule`, `tests/update_engine.rs` ✅; gerçek sürüm güncellemesi VM ⬜ | 🟡 |
| topbar / görev çubuğu / Start / tepsi / önizleme / çoklu monitör | Evet (`plugins/topbar`, `ReShell`) | Davranış değişmedi (Türkçe `tr:` metinleri eklendi; arayüz metinleri `common/src/tables.rs` + `t!` üzerinden 15 dilde) | topbar 1030+12+19 passed / 20 ignored ✅; görüntü/etkileşim ⬜ | 🟡 |
| Ekran görüntüsü / kayıt (snip, OCR, bölge, Win+Shift+R) | Evet (topbar içinde) | Değiştirilmedi | Birim testleri ✅; canlı yakalama ⬜ (topbar çalıştırılmadı: görev çubuğunu gizler) | 🟡 |
| rust-explorer: sekmeler, masaüstü, Fences (çitler), ZIP/7z/TAR/RAR, iptal edilebilir kopyalama | Evet (`plugins/rust-explorer`, `fences/` 21 dosya) | Değiştirilmedi | explorer **601 passed / 6 ignored** (arşiv testleri dahil); GUI kopyalama/arşiv hızı ⬜ | 🟡 |
| Explorer'ı değiştirme ayrı opt-in seçenek | Evet (`rx_install` uyarısı, ayrı `rust-explorer-app`) | Değiştirilmedi; canlı sistemde Explorer değiştirilmedi | `explorer-folder-backups` (8), `explorer-service-state` (13), `-explorer-guests` (2), `dword_snapshot` (15) ✅; VM ⬜ | 🟡 |
| rust-search: MFT/USN, ReFS yürüyüşü, içerik araması, mod sandbox, imzalı mod listesi | Evet (`plugins/rust-search`, ayrı proje) | Değiştirilmedi | 54 + 96 passed ✅; gerçek disk araması **ölçülmedi**: yönetici olmadığı için `C: açılamadı (hata 2)` (`docs/PERFORMANCE.md` §2) ⬜ | 🟡 |
| rtaskmgr-win32: 7 sekme + 4 ek, Speed profilleri, `rs-du`, `debloat`, IFEO Debugger | Evet (`plugins/rtaskmgr-win32`) | Değiştirilmedi | 205 passed / 2 ignored ✅; canlı IFEO/VM ⬜; açılış 236 ms, WS 43,1 MB, boşta CPU 0,05 %1 çekirdek ✅ | 🟡 |
| rust-settings: 18 bölüm | **Kısmen**: kodda 16 bölüm (talimat 18 istiyor) | **Sistem** ve **Gizlilik** sayfaları eklendi (`state.rs:52` `PAGE_KEYS` 18 bölüm; `SYSTEM_PAGE`/`PRIVACY_PAGE`/`ABOUT_PAGE`) | 238 passed / 7 ignored ✅; ekran görüntüsü `target/shots/settings-latest.png` ✅ | ✅ **18/18** |
| Ek araçlar: wiztree, photoview, wintools, rust-shortcuts, mod mağazası, Wallpaper Engine, terminal teması, Spotify parçacığı/sözler | Evet (`plugins/*`, `common::store`, `mods/`) | Değiştirilmedi | wiztree 12, photoview 41, wintools 116, rust-shortcuts 10, view-bar-spotify 8, rusty-lyrics 42+2 ignored, rs-wallpaper 1 ✅ | 🟡 |
| 13 tema / stil | **14 stil** kodda (`common/src/style/mod.rs:66 ALL: [Style; 14]`) | Değiştirilmedi | `winforge-common` stil testleri ✅; görsel kıyas sınırlı ⬜ | 🟡 (14/13, sayı uyuşmuyor) |
| 15 dil, Türkçe eksiksiz, RTL, fallback | **14 dil** (`common/src/i18n.rs:9`), `pl` yok; **RTL aynalama yok** (`i18n.rs:24-25`) | 15 dil: `Lang::Pl` eklendi (`tables.rs` 165 anahtar, `shortcuts/catalog.rs` 87 kısayol, `rust-search` `KNOWN` 56 + `SETTINGS` 2, tüm literal `t!`/`tf!` çağrılarında `pl:` kolu; eksik anahtar İngilizceye düşer); RTL: `common/src/rtl.rs::apply` (`WS_EX_LAYOUTRTL`) tüm GUI pencerelerinde çağrılıyor (topbar D2D/BitBlt yüzeyi bilinçli hariç); Türkçe metinler 40+ `.rs` dosyasında tamamlandı (55 bilinçli atlama) | `python scripts/check-zh-tw.py` 0 hata ✅; `check.ps1` ✅; `pl` taraması 0 eksik ✅; `rtl.rs` birim testleri ✅; RTL özel çizim hizaları tümüyle gözden geçirilmedi 🟡 | ✅ **15/15 + RTL kısmi** |
| Türkçe yerelleştirme (eksiksiz, imla) | Kısmi | `tr:` eklemeleri (ReShell, common, plugins/*, src/*); yanlış çeviriler düzeltildi | `check.ps1` ✅ (yeni parametreler tüm dillerde aynı anahtar) | ✅ (Türkçe kolu için) |
| Görsel/etkileşimsel eşdeğerlik | — | Yer tutucu yok; 18 PNG `target/shots/` | Ekran görüntüsü kıyası 10 pencere (açık/koyu) + `settings-latest.png` dahil 18 PNG ✅; topbar/rs/wiztree/installer görüntüsü ve etkileşim ⬜ | 🟡 |
| Windows entegrasyonu ve merkezî rollback (registry, IFEO, Tasks, Services, Shell, ilişkiler, kısayollar) | Evet (`src/install/*.rs`) | Değiştirilmedi; canlı sistemde değişiklik yapılmadı | Kod denetimi + birim testleri ✅ (`TEST_MATRIX` #1–#12, #20); VM E2E, `reg export` diff, görev oluşturma doğrulaması ⬜ | 🟡 |
| 20 zorunlu test başlığı | — | `docs/TEST_MATRIX.md` birim/entegrasyon/E2E ayrımı | Birim/entegrasyon: çoğu ✅; gerçek Windows E2E: **hiçbiri yapılmadı** (VM + yönetici yok) | 🟡 |
| Ağ/komut envanteri ve güvenlik denetimi | — | `docs/SECURITY_AUDIT.md`, `TEST_MATRIX` §Ağ | Kaynak taraması ✅; dış uç noktalar ve dış komutlar listelendi ✅; VM davranış doğrulaması ⬜ | ✅ (statik) / ⬜ (VM) |
| Performans: bellek/CPU/açılış/kopya/arama | `scripts/bench.ps1` (yönetici) + README iddiaları | `scripts/bench-m14.ps1` + `docs/PERFORMANCE.md` | Ölçüldü: 6 pencere açılış 77–346 ms, WS 15,6–197,5 MB, boşta CPU ≤ 0,05 %1 çekirdek; 256 MB `Copy-Item` 127 ms; `dir /s /b C:\` 61,5 s. Ölçülmedi: `rs.exe` arama (yönetici), Windows Search (`0x80040E55`), pencere çizimi, GUI kopyalama, ZIP 5.000 dosya, GPU, kabuk belleği | README iddiaları **doğrulanmadı** | 🟡 |
| Son derleme ve dağıtım: `target/release/`, x64, SHA-256 manifesti | — | 20 release exe + `rs.exe`/`rs-launcher.exe`; `target/release/SHA256SUMS.txt` (41 satır: 20+2+19 payload kopyası); `plugin-launcher.exe` 49.667.584 B | `build-all.ps1` exit 0 ✅ | ✅ (x64) |
| ARM64 | ROADMAP iddiası | Doğrulanmadı (x64 makine) | — | ⬜ |
| Kod imzalama / SmartScreen | Sertifika yok | İmzasız; imzalı gibi gösterilmedi; uyarılar gizlenmedi (talimat §19) | README/`CODE_SIGNING.md` uyarısı korunur | ✅ (dürüst beyan) |
| Dokümantasyon (README/ROADMAP çok dilli) | Var (10 README dili, 3 ROADMAP dili) | `docs/*` (Türkçe); `README.pl.md` ve `ROADMAP.pl.md` eklendi (15 dil); diğer dil kopyaları Türkçe değişikliklerle **senkronize edilmedi** | — | 🟡 kısmi |

## 2. Değişenler (bu oturumda)

- `docs/DISCOVERY.md`, `ARCHITECTURE.md`, `FEATURE_MATRIX.md`, `SECURITY_AUDIT.md`, `DEPENDENCIES.md`,
  `ROADMAP.md`, `TEST_MATRIX.md`, `PERFORMANCE.md`, `FINAL_PARITY_REPORT.md` (yeni/ güncel; Türkçe).
- 40+ `.rs` dosyasında Türkçe çeviri eklemeleri/düzeltmeleri (davranış değişikliği yok; yeni metinler `t!`/`tf!`
  üzerinden tüm dillerde aynı anahtarla).
- `common/src/i18n.rs`: `Lang::Pl` (15. dil) + `common/src/tables.rs` `Pl` kolu (165 anahtar),
  `common/src/shortcuts/catalog.rs` 87 kısayol, `plugins/rust-search/src/quick.rs` `KNOWN` 56 + `SETTINGS` 2,
  `t!`/`tf!` çağrılarında `pl:` kolları; `README.pl.md`, `ROADMAP.pl.md`.
- `common/src/rtl.rs` (yeni): `ex_style`, `apply_with`, `apply` (`WS_EX_LAYOUTRTL`); GUI pencerelerinde çağrılıyor;
  `common/src/i18n.rs` RTL yorumu güncellendi.
- `plugins/rust-settings`: `state.rs` `PAGE_KEYS` 18 bölüm — **Sistem** (`SYSTEM_PAGE`) ve **Gizlilik**
  (`PRIVACY_PAGE`) sayfaları; testler 236 → **238 passed**.
- `scripts/bench-m14.ps1` (yeni; ölçüm).
- `target/release/SHA256SUMS.txt` (üretilen manifest), `target/release/plugin-launcher.exe` (release derleme),
  `payload/` (release yenilendi).
- `docs/KULLANIM.md` (yeni; Türkçe kullanım kılavuzu).
- Yerel kayıtlar yapıldı (`work/w0-m0` dalı, `b2ee254` sonrası) ve kullanıcının GitHub deposuna gönderildi:
  https://github.com/enesdemirbasx/WinForge (public, dal `work/w0-m0`; `origin` üst akış HuhDept/WinRust olarak kaldı).
  İlk push sığ (shallow) klon nedeniyle reddedildi; `git fetch --unshallow origin` sonrası başarılı oldu.

## 3. Açık kalemler ve neden

1. **Gerçek Windows E2E (20 başlık)**: VM yok; kurulum/kaldırma/servis/görev/kabuk değişiklikleri canlı sistemde
   kullanıcı açıkça istemeden çalıştırılmadı (talimat §3, §20). `plugin-launcher.exe` yönetici (requireAdministrator)
   ister; bu oturum yükseltilmedi.
2. **`rs.exe` araması**: MFT için yönetici; yönetici olmadan `C: açılamadı (hata 2)`.
3. **Windows Search karşılaştırması**: bu makinede `0x80040E55`.
4. **RTL (kısmi)**: `common/src/rtl.rs::apply` (`WS_EX_LAYOUTRTL`) tüm GUI pencerelerinde çağrılıyor; pencere düzeni
   aynalanıyor ancak özel çizimli (GDI/GDI+ kendi çizen) metin hizaları ve topbar D2D/BitBlt yüzeyi bu kapsamın
   dışında kaldı; Arapça düzenin gerçek ekran görüntüsü alınmadı.
5. **14 stil vs 13 tema**: sayı uyuşmuyor; görsel kıyas tüm stillerle yapılmadı.
6. **ARM64**: bu makine x64; ARM64 derlemesi doğrulanmadı.
7. **Görsel/etkileşim**: topbar/rs/wiztree/installer görüntüsü ve tıklama/sürükleme testleri yok (topbar çalıştırmak
   görev çubuğunu gizler).
8. **Doküman senkronizasyonu**: `README.pl.md`/`ROADMAP.pl.md` eklendi; `README*.md` ve `ROADMAP*.md`'nin diğer dil
   kopyaları Türkçe değişikliklerle tam olarak senkronize edilmedi.

## 4. Test sayıları (kanıt)

- `scripts/check.ps1` (MSVC): `check: OK`, `check-exit=0`, 57 `test result` satırı, **3109 passed / 0 failed /
  55 ignored** (`target/check-msvc.log`).
- `scripts/build-all.ps1` (MSVC release): `build-exit=0` (`target/build-all-msvc.log`).
- `scripts/bench-m14.ps1`: `bench-exit=0` (`target/bench-m14.log`).
- `python scripts/check-zh-tw.py`: 0 hata.
- `target/release/SHA256SUMS.txt`: 41 satır.

## 5. SON KARAR

# KISMEN TAMAMLANDI

Gerekçe: Kaynak koddan MSVC ile derlenen, otomatik testleri (**3109 passed / 0 failed / 55 ignored**) geçen,
**15 dil** (Türkçe ve Lehçe dahil), **18/18 ayar bölümü**, `WS_EX_LAYOUTRTL` tabanlı **kısmi RTL**, 18 ekran
görüntüsü ve M14 ölçümleriyle birlikte bir uygulama üretildi. Ancak talimatın zorunlu kıldığı **gerçek Windows
uçtan uca testler** (20 başlık, VM + yönetici) yapılmadı; **ARM64 doğrulanmadı, RTL özel çizimli metin hizalarında
tamamlanmadı, topbar/rs/wiztree/installer görsel doğrulaması yapılmadı, performans ölçümlerinin bir kısmı
yönetici/etkileşimli oturum gerektirdiği için alınamadı ve README benchmark iddiaları doğrulanmadı**. Bu nedenle
uygulamanın birebir aynı olduğu onaylanmıyor; eşdeğerliği "kısmi"dir ve yukarıdaki açık kalemler yönetici
yetkisi + sanal makine ile tamamlanmalıdır.
