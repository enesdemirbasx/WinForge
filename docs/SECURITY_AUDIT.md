# M0 — Güvenlik Denetimi (SECURITY_AUDIT)

Kapsam: v0.9.0 kaynak kodu (statik inceleme), talimatın §3 güvenlik kurallarına göre. Bu belge bilinen
bulguları ve kalan inceleme başlıklarını listeler; canlı sistem değiştirilmedi.

## 1. İncelenen güvenlik mekanizmaları (olumlu bulgular)

| Alan | Mekanizma | Dosya |
|---|---|---|
| Değişiklik öncesi kayıt | Her kayıt defteri/servis/dosya değişikliğinden önce eski değer journal'a yazılır; uninstall geri oynatır | `src/install/journal.rs`, `common/src/journal.rs` |
| Başarısız kurulum | İlk kurulumda hata olursa anında geri alma; güncellemede çalışan kopya korunur | `src/install/mod.rs` |
| Yetki ayrımı | Yönetici olarak çalışan kurulum, kullanıcıya ait dizinlere yalnız `launch::as_user` ile yazar (junction riskine karşı) | `common/src/launch` |
| Ortam güvenliği | Yönetici başlatılan programlarda `trust_env()`: kullanıcının `SystemRoot`/`ProgramFiles`/`COR_PROFILER` değerleri kullanılmaz; `PSModulePath` sistem modülleriyle değiştirilir | `common/src/launch` |
| DLL yükleme | Eksik olabilecek DLL'ler `LOAD_LIBRARY_SEARCH_SYSTEM32` ile yüklenir | `docs/agents/gotchas.md` |
| Güncelleme bütünlüğü | Manifest ed25519 imzalı (`update-key.pub`), yalnız GitHub son sürümü okunur | `src/update/manifest.rs`, `tools/winforge-sign` |
| Çalışan exe değişimi | Sil-kopyala değil, yeniden adlandırma (`.old`) | `src/update/swap.rs` |
| İmza | Kod imzalama sertifikası yok; README/ROADMAP bunu açıkça söylüyor, SmartScreen uyarısı gizlenmiyor | `README.md`, `CODE_SIGNING.md` |

## 2. Talimat §3 kurallarına karşı denetim

| Kural | Depo davranışı | Durum |
|---|---|---|
| Defender/SmartScreen kapatma yok | Kodda böyle bir çağrı yok; aksine README uyarıyı belgeliyor | uyumlu |
| Güvenlik yazılımına istisna ekleme yok | Bulunamadı | uyumlu |
| Code obfuscation yok | Düz Rust; `strip = true` yalnız sembol kaldırır, davranış gizlemez | uyumlu |
| Gizli veri toplama yok | Kaynak kodda telemetri/analitik çağrısı yok; dış uç noktalar §4 / TEST_MATRIX envanterinde | ✅ M13 taraması (§4) |
| Şifre/çerez/kişisel veri toplama yok | Bulunamadı; tarayıcı/parola API'si kullanılmıyor | uyumlu |
| İzinsiz ekran görüntüsü/kaydı yok | Yakalama özellikleri kullanıcı tetiklemeli (snip/kayıt araçları) | uyumlu |
| Gizli uzaktan komut yürütme yok | Yalnız imzalı manifest ile GitHub'dan güncelleme; mod `fetch` yalnız ilan edilmiş https hostlara izinli | ✅ M13 taraması: dış uç nokta listesi tamam (TEST_MATRIX §Ağ) |
| Kullanıcıya gösterilmeden kalıcı görev yok | Kurulum sihirbazı `warn` metinlerini onay kutusu olarak gösterir; komut satırı `--yes` ister; SYSTEM görevi `WinForge-update` kurulumun parçası ve README'de belgeli | uyumlu; log'da görev oluşturma doğrulanmalı |
| Sistem dosyalarını doğrudan silme/değiştirme yok | `wintools`/`rtaskmgr` kayıt defteri yönlendirmesi; `purge` yalnız Store uygulamaları (korumalı ad listesi + testler); OneDrive/Edge/Outlook yalnız açık bayrakla | uyumlu |
| UAC atlatma yok | Kurulum manifesti yönetici ister; paylaşılan görevle başlatılan topbar/rtaskmgr kullanıcının kendi ortamıyla çalışır, gerekçe gotchas'ta belgeli | uyumlu |
| Değişiklik öncesi durumu kaydet / açıkla / yalnız gerekli yetki / başarısızlıkta geri al / kaldırınca geri yükle | journal + rollback + `--dry-run` + `install-touches.ps1` | uyumlu |
| Geri alınamazlar işaretli, kapalı, açık onay | `purge` bulk dışı, IRREVERSIBLE uyarısı, `--ask` YES; `debloat` bulk dışı, `--undo` | uyumlu |
| Geliştirme ve ilk testler VM'de; ana makinede otomatik değişiklik yok | Kaynakta etkileşimsiz otomatik kurulum yok (`--yes` açık bayrak); bu oturumda canlı sistem değiştirilmedi | **VM sağlanmadı — E2E testler ertelendi** |

## 3. Riskler ve notlar

1. **İmzasız ikili**: Kaynaktan derleme SmartScreen/AV uyarısını kaldırmaz (talimat §19). README uyarısı
   korunur, gizlenmeye çalışılmaz.
2. **Explorer'ı değiştirme**: `rust-explorer` kurulumu Explorer'ı kapatır; yedek/geri dönüş mekanizması
   (`folder_backup.rs`, `guests.rs`, `service_state.rs`, `dword_snapshot.rs`) testli, ancak canlıda uçtan uca
   yazar tarafından da doğrulanmamış. Kullanıcı onayı ve VM testi zorunlu.
3. **Yükseltilmiş programlar**: topbar ve görev yöneticisi görevle (UAC'sız) yönetici başlar; `trust_env` ve
   `LOAD_LIBRARY_SEARCH_SYSTEM32` korumaları mevcut, ancak yeni kod bu kurala uymalı.
4. **Mod sistemi**: Rhai sandbox (dosya/ağ/import yok, işlem limiti), izin başlığı (clipboard, windows, system,
   keyboard, net:<host>), denetlenmiş modların imzalı listesi (`mods/verified.txt` + `.sig`). `net:` izinlerinin
   uygulanması M5'te kodda doğrulanacak.
5. **Ağ uçları**: güncelleme (GitHub API/release), mod fetch. Başka uç nokta bulunursa raporda işaretlenecek.

## 4. Kalan tarama başlıkları — M13'te tamamlandı (29.12.2026)

- ✅ Tüm `common/` + `plugins/` içinde ağ çağrılarının (WinHTTP/curl/urlopen) envanteri → `docs/TEST_MATRIX.md`
  "Dış uç noktalar" tablosu (GitHub releases/API, raw.githubusercontent modlar/mağaza, rusty-lyrics, kullanıcı
  duvar kağıdı URL'si, kullanıcı onaylı catbox yüklemesi, yerel TCP).
- ✅ Tüm `shell` / `Command::new` / `powershell` / `reg.exe` çağrılarının envanteri ve gerekçesi → aynı belge
  "Çalıştırılan dış komutlar" (`reg.exe`, `sc.exe`, `schtasks.exe`, `icacls.exe`, `taskkill.exe`, `curl.exe`).
- ✅ Kayıt defteri yazımlarının journal dışında yapılmadığının denetimi → `docs/ROADMAP.md` "M12 durum kaydı":
  `reg add` taraması yalnız `journal.rs` ve explorer'ın kendi yedekli yazımları; canlı VM'de `reg export` diff'i
  yapılmadı (⬜ final raporda açık).
- ✅ `tokio`/`reqwest` gibi ağ kütüphanesi yok; `curl.exe` çağrıları `-q` ile korunuyor (gotchas).
