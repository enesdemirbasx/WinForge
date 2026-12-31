# WinForge Ultimate — Son Güvenlik Raporu (M21 / FINAL_SECURITY_REPORT)

Kaynak: `docs/SECURITY_AUDIT.md`, `docs/M16_M17_AUDIT.md`, `docs/TEST_MATRIX.md`, bu oturumdaki kod okumaları.
Tarih: 30.12.2026. Kod okuması + statik envanterdir; canlı Windows güvenlik testi (VM) yapılmadı.

## 1. Talimat §2 güvenlik sınırları

| Kural | Durum | Kanıt / Not |
|---|---|---|
| Defender/SmartScreen/Firewall gizlice kapatılmaz | ✅ | `recover.rs::security_note` yalnız `get_dword` okur; `SECURITY` listesinde Firewall yok; profillerde `EXPLICIT_ONLY` yalnız açık onayla |
| Güvenlik yazılımından kaçmak için gizleme/obfuscation yok | ✅ | Kod ya da ikili paketleme/gizleme yok; tüm bileşen release, açık adlarla `payload\` |
| Güvenlik yazılımına istisna eklenmiyor | ✅ | Defender exclusion ekleyen kod yok; tüm sürücü/profil hariç tutma yok |
| Gizli veri toplama yok | ✅ | Telemetri, çerez/şifre toplama yok; dış uçlar `TEST_MATRIX.md` "Dış uç noktalar" tablosunda listeli |
| İzinsiz ekran görüntüsü/kaydı yok | ✅ | Yalnız kullanıcının başlattığı yakalama (`Win+Shift+R`, bölge/OCR) |
| Gizli uzak komut yok | ✅ | Uzak komut kanalı yok; mod fetch imzalı liste (`mods/verified.txt` + `.sig`) |
| Gösterilmeden kalıcı görev yok | ✅ | Journal dışında yazım yok (aşağıda sınır), kurulum kullanıcı onaylı ve kaldırılabilir |
| Windows sistem dosyalarına doğrudan müdahale yok | ✅ | Dosya değişikliği yok; yalnız kayıt defteri/servis/görev ve bunlar journal'lı |
| Kod imzalama | ⚠️ İmzasız | Sertifika yok; `build-ultimate.ps1` ve rapor "unsigned" der, imzalı gösterilmez |
| UAC gizlice geçilmiyor | ✅ | Yükseltme `ShellExecuteW("runas")` ile açık onay ister (`sys/launch.rs`, `recover::run_recover`) |

## 2. Sağlamlaştırma (mevcut)

- Kurucu `IShellLinkW`/`IPersistFile::Save`, `SRSetRestorePointW` — Win32 API; PowerShell `WScript.Shell`/`Checkpoint-Computer` kalktı.
- Yükseltilmiş süreçlerde `trust_env` ve `LOAD_LIBRARY_SEARCH_SYSTEM32`; DLL arama yolu sızmasına karşı.
- Mod sistemı: Rhai sandbox (dosya/ağ/import yok, işlem limiti), izin başlığı (`clipboard`, `windows`, `system`, `keyboard`, `net:<host>`).
- `curl.exe` çağrıları `-q` (kullanıcı `~/.curlrc` yüklenmez); `tokio`/`reqwest` gibi ek ağ kütüphanesi yok.
- Güncelleme manifesti ed25519 imzalı; kurucu kendi dışındaki ikiliyi çalıştırmaz.
- `recover_rules::shell_is_ours` Winlogon `Shell` değerinde yalnız `rs-shell.exe`/`rust-explorer.exe` varsa temizler; kullanıcının başka kabuğuna dokunmaz.

## 3. Açık riskler / sınırlar (gizlenmedi)

1. **Kayıt defteri/servis yazımları**: journal (`journal.rs`) dışında explorer'ın kendi yedekli yazımları da var; canlı `reg export` diff'i VM'de yapılmadı ⬜.
2. **Explorer'ı değiştirme** kullanıcı onayı gerektirir; yedek/geri dönüş birim testli, canlı uçtan uca doğrulanmadı.
3. `CREATE_NO_WINDOW` ile başlatılan yardımcılar kendi eklenti exe'leri ve `schtasks`'tır (PowerShell/CMD değil); `src/install/shell.rs:19` kullanıcının istediği komutu arka plan çalıştırır — kullanıcı isteği doğrultusunda, gizli sistem görevi değil.
4. **İmzasız ikili**: SmartScreen/Defender uyarı verebilir; bu beklenen davranıştır, gizlenmez.
5. **Canlı test yok**: güvenlik iddialarının gerçek Windows'ta (VM) doğrulanması M19'a bağlı ⬜.

## 4. Sonuç

Kod düzeyinde talimat güvenlik maddeleri karşılanıyor; **imzasız paket** ve **VM güvenlik testi eksikliği**
açık kalan iki noktadır. Güvenlik gerilemesi (kapatma/istisna/obfuscation/gizli telemetri) tespit edilmedi.
