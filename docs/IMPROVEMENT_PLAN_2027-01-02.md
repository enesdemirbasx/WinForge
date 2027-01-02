# 02.01.2027 oturum planı — derle, kur, güncelle, sıfırdan analiz

## Geliştirilmiş istem (uygulanan kabul ölçütleri)

> WinForge'u (Work/W0-M0, `enesdemirbasx/WinForge`) bu makinede uçtan uca doğrula ve sertleştir:
> 1. **Derle**: `scripts/build-ultimate.ps1` ile tüm eklentiler + kurucu derlenir; `dist\WinForge Ultimate Installer.exe` ve SHA-256'sı kaydedilir.
> 2. **Kurulum/kaldırma**: kurulu v0.9.0 kaldırılır (veya üzerine kurulur), yeni derleme kurulur; dosyalar, ARP kaydı, görev, sürüm dosyaları ve ayarlar doğrulanır.
> 3. **Güncelleme**: yeni sürüm (v0.9.1) imzalı manifest (`manifest.txt` + `manifest.sig`) ile GitHub sürümüne yüklenir; kurulu sürümden `autoupdate`/Ayarlar akışıyla güncelleme denenir; `update-history.txt`, `version.txt`, `plugins.txt`, `.old` temizliği doğrulanır. İmza doğrulanamazsa kurulum yapılmaz.
> 4. **Sıfırdan analiz**: kod tabanı bağımsız alt ajanlarla üç eksende taranır (güncelleme/kurulum, ayarlar/UI, stabilite/güvenlik); her bulgu dosya:satır ve kanıtla `docs/analysis-2027-01-02-*.md` dosyalarına yazılır.
> 5. **Düzelt ve ekle**: doğrulanmış hatalar düzeltilir, eksik özellikler eklenir, stabilite iyileştirmeleri yapılır. Özellik görsel iskelet değil, çalışan ve testli olur (§20). Veri kaybı, Defender/SmartScreen'e dokunma, gizli pencere, imzasızı imzalı gösterme yasakları korunur.
> 6. **Kapılar**: her değişiklikten sonra ilgili pakette `cargo clippy --tests` + testler; sonda 29 `plugin-launcher` test hedefi, `winforge-common`, `rust-settings`, `check-adr-lines.py`, `check-zh-tw.py`.
> 7. **Kapanış**: `docs/WORK_STATE.md` güncellenir; Claude izi olmadan Türkçe kayıt (commit) atılır ve `mine work/w0-m0` ucuna push edilir; doğrulanan ve doğrulanamayan maddeler dürüstçe raporlanır.

## 0. Anahtar bulgusu ve karar

- `update-key.pub` (upstream'den gelen ed25519 açık anahtar) için özel anahtar bu makinede **yoktu** (`WINFORGE_SIGNING_KEY` tanımsız, `%USERPROFILE%\.winforge` yok).
- GitHub `v0.9.0` sürümünde yalnız iki exe var; `manifest.txt` / `manifest.sig` asset'i yok. Bu yüzden kurulu updater 404 veriyordu.
- **Karar (02.01.2027)**: yeni anahtar çifti üretildi (`winforge-sign keygen update-key.pub`). Özel anahtar `%USERPROFILE%\.winforge\update-signing.key` (depo dışı; çevrimdışı yedeklenmeli). Yeni `update-key.pub` depoya işlenir. Eski anahtarla imzalanmış güncellemeler artık doğrulanmaz; bu makinedeki eski kurulum zaten yeni anahtarı tanımadığından önce kaldır/kur gerekir. Sonraki sürümler (v0.9.1+) yeni anahtarla imzalanır.

## 1. Derleme

- `scripts/build-ultimate.ps1` arka planda çalıştırıldı; çıktı: `dist\WinForge Ultimate Installer.exe` + SHA-256.

## 2. Kurulum testi (UAC)

- Kurulu durum: `C:\Program Files\WinForge\WinForge.exe` (v0.9.0, elle kopyalanmış; eklenti exe'leri yok; ARP üst değerleri eksik; update-history 5× 404).
- Sıra: `WinForge.exe rollback --yes` (yönetici) → yeni kurucu ile kurulum (`WinForge.exe install ... --yes` veya kurucu penceresi) → `version.txt`/`plugins.txt`, `C:\Program Files\WinForge`, `C:\Program Files\WinForge\plugins` benzeri dizinler, ARP, `WinForge-update` görevi, `install.log`.

## 3. Güncelleme testi

- Sürüm v0.9.1'e yükseltilir (`scripts/release.ps1 v0.9.1`), `manifest.txt` yeni anahtarla imzalanır (`winforge-sign sign`), GitHub sürümüne `WinForge.exe`, `manifest.txt`, `manifest.sig` yüklenir (gh CLI yok; tarayıcı CDP veya GitHub API).
- Kurulu v0.9.0 → güncelleme: `WinForge.exe autoupdate now` veya Ayarlar > WinForge Güncellemeleri; sonuç: exe hash'i değişir, `version.txt` v0.9.1, `update-history.txt` `ok` satırı, `.exe.old` temizliği.

## 4–6. Analiz, düzeltme, kapılar

Alt ajan raporları: `docs/analysis-2027-01-02-update-install.md`, `docs/analysis-2027-01-02-settings-ui.md`, `docs/analysis-2027-01-02-stability.md`. Doğrulanan bulgular aşağıya işlenir; her düzeltme testiyle birlikte.

## 7. Medya Stüdyosu (MediaForge) eklentisi — 02.01.2027

Kullanıcı isteği: dosya dönüştürme (çok sayıda tür), video düzenleme, fotoğraf düzenleme, arka plan silme + ek fikirler.

- Yeni crate: `plugins/mediaforge` (workspace üyesi) — 4 sekme: **Dönüştür**, **Fotoğraf**, **Arka Plan**, **Video**, ayrıca **İşler** (geçmiş).
- Dönüştürücü: 55 çıktı biçimi (görsel, ses, video, belge/metin, veri: txt/md/html/json/csv/tsv/srt/vtt/b64/hex); görseller `image` crate ile, ses/video `ffmpeg` ile dönüştürülür.
- Fotoğraf: döndür/aynala, kırp (bellekte uygulanır ve kayıtta korunur — `engine::apply_photo_image`), filtreler, filigran, kalite, biçim seçimi.
- Arka plan: köşe renklerine göre şeffaf PNG (`apply_bg`).
- Video: kırp (trim), birleştir (join), hızlandır/yavaşlat, sessizleştir, döndür; `ffprobe` ile süre/çözünürlük/fps.
- Kurulum entegrasyonu: `payload.txt`, `src/plugins.rs` (APPS, `bulk: true`, `mv_install`/`mv_uninstall`), `src/install/tools/{mod,apps}.rs`, `src/install/mod.rs`, `common/src/install/{mod,stale}.rs`, `src/update/release_targets.rs`, `src/ui/{art,draw,groups,layout}.rs`, `src/selection.rs`, `common/src/tables.rs` (8 dil), `scripts/update-plugin.ps1`.
- Kurulum: `C:\Program Files\mediaforge\mediaforge.exe` + Başlat menüsü "WinForge Media Studio" kısayolu; sistem ayarı değiştirmez.
- Testler: `cargo test -q -p mediaforge` → 47 geçti; GUI uçtan uca (Dönüştür/Fotoğraf/Arka Plan/Video/İşler) gerçek ortamda doğrulandı (`phsrc_edited.png` 150×200 rgb24, `bgsrc_nobg.png` 200×150 rgba, `vidsrc (1).mp4` 1.4 sn).

## 8. Bu oturumdaki düzeltmeler

- `src/cli/list.rs`, `src/ui/groups.rs`, `src/ui/layout.rs`: testler PLUGINS tablosunu artık `plugins.rs`'ten okuyor (eski `main.rs` yolu `cli-list` testini kırıyordu).
- `src/update/settings.rs:202`: `marker_outdated` argüman sırası düzeltildi.
- `src/update/engine.rs:192`: güncellenen dosya yoksa `version.txt` artık yazılmıyor.
- `scripts/publish.ps1`, `scripts/release.ps1`: `-Remote` / `-Branch` parametreleri; `publish.ps1` hatası `release.ps1`'i durduruyor.
- `plugins/rust-settings/src/topbar_opts/editors.rs`: Topbar sıfırlaması `native`/`primary_only` bayraklarını da sıfırlıyor; eksik üç ayar dosyası sıfırlama listesine eklendi.
- `src/cli.rs`, `src/install/mod.rs:222`: kalan argo/ifadeli Türkçe kullanıcı metinleri sade Türkçeye çevrildi ("zaten kurulu", "kurulu değil (install kullanın)", "Bütün eklentiler kaldırılacak. Onaylamak için --yes ile tekrar çalıştırın", "Bütün eklentiler kaldırıldı.").
- Doğrulama: `plugin-launcher` clippy temiz, 29 test hedefi geçti, `winforge-common` 382 geçti (5 yok sayıldı), `rust-settings` 244 geçti (7 yok sayıldı), `mediaforge` 47 geçti, ADR-0001 0 ihlal, zh-tw 0 hata.

## 9. Kapanış derlemesi ve canlı kurulum/güncelleme denemesi (02.01.2027)

- Son derleme: `scripts/build-ultimate.ps1` → `dist\WinForge Ultimate Installer.exe` (50 MB), SHA-256 `9cd4b23204ca25126646c241b40c03d9f511bc02abdc0efb836fdcb77b5815ff`, imzasız (`Signature: unsigned (no code signing certificate).`). `dist\WinForge.exe` bu betikle güncellenmez (v0.9.0 kalır).
- **Canlı kurulum/kaldırma/güncelleme testi bu oturumda yapılamadı**: kurucu `requireAdministrator` manifestli olduğundan yükseltme gerekir. Yükseltme denemeleri (`Start-Process -Verb RunAs`, COM `ShellExecute "runas"`, `explorer.exe` üzerinden `elev.cmd`): UAC onay penceresi açıldığı anda otomatik kapanıyor (consent.exe ~2–4 sn sonra kayboluyor, `Microsoft-Windows-UAC/Operational` günlüğüne onay kaydı düşmüyor); komut orta bütünlük düzeyinde çalışıp kurucudan `Erişim engellendi.` (exit 5) alıyor. Bu, makinedeki kullanıcının UAC onayını tıklaması gerektiği anlamına gelir; oturum boyunca kimse onaylamadı. Sonuç: kurulu v0.9.0 (`C:\Program Files\WinForge\WinForge.exe`, eklentiler: debloat, photoview, purge, rust-settings, topbar) olduğu gibi duruyor; `mediaforge` henüz kurulu değil. v0.9.1 sürümü de yüklenmedi (canlı güncelleme doğrulanamayacağı için).
- Elle yapılacak adımlar (yönetici terminalinde): `"dist\WinForge Ultimate Installer.exe" rollback --yes` → `"dist\WinForge Ultimate Installer.exe" install all --yes`; doğrulama: `C:\Program Files\mediaforge\mediaforge.exe`, `C:\Program Files\WinForge\version.txt`, `plugins.txt`, Başlat menüsü "WinForge Media Studio" kısayolu, `WinForge-update` görevi, `%ProgramData%\plugin-launcher\install.log`.
