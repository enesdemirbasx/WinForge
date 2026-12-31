# WinForge Ultimate — Güvenlik ve Geri Alma Tasarımı (M0)

Tarih: 29.12.2026. Kaynak: `docs/SECURITY_AUDIT.md`, `src/install/journal.rs`, `src/install/journal/ops.rs`,
`plugins/rtaskmgr-win32/.../debloat/main.rs`.

## 1. Mevcut geri alma mekanizması

- **Bileşen journal'ı**: her değişiklik öncesi eski değer `%ProgramFiles%\WinForge\journal\` içine yazılır
  (`src/install/journal.rs` 70 satır + `journal/ops.rs` 308 satır; satır kesme/bozuk journal testleri
  `install-journal`). Kaldırmada ters sırayla uygulanır.
- **Debloat undo**: `%ProgramData%\winforge-debloat\undo-<grup>.txt`; `--apply`/`--undo`/`--status`.
- **Explorer/kabuk**: `src/install/explorer/*` (service_state, folder_backup, dword_snapshot,
  folder_bindings, service_trim, guests) — geri dönüştesti 8+13+15+2 test.
- **Güncelleme**: `src/update/swap.rs` (ed25519 imza + SHA-256, imzasız paket reddi).

## 2. Talimatın M16 şartları ve mevcut durum

| Şart | Mevcut | Yapılacak |
|---|---|---|
| Merkezî işlem günlüğü + transaction ID | Yok (bileşen başına ayrı log) | `src/history.rs` + `src/tx.rs`: `%ProgramData%\plugin-launcher\history.jsonl`, `{id, ts, action, items, rolled_back}`; UI "History" sayfası |
| Öncesi registry/servis startup/çalışma durumu/task/IFEO/Explorer/Search/taskbar/ayar kaydı | Kısmen (bileşen journal'ları) | `tx::begin` tek kayıt altında toplar; journal satırlarına `tx` alanı eklenir |
| Başarısızlıkta otomatik rollback | Var (`install-journal`, `rollback()`) | `tx::run` başarısız adımda yalnız o transaction'ın satırlarını geri oynatır |
| Rollback yalnız kendi değiştirdiği değerleri geri alır | Kısmen: journal eski değeri geri yazar; arada kullanıcı değiştirdiyse üzerine yazar | `tx::rollback` uygulama öncesi güncel değeri karşılaştırır: değişmişse **atlar ve uyarır** |
| Kaldırmada tüm orijinal değerler | Var | Korunur |
| Explorer/topbar çökme kurtarma | Var (`--restore`, `topbar.rs`, `taskbar.rs`) | Korunur |
| Kurtarma paneline Ctrl+Alt+Del/Task Manager yolundan erişim | CLI `rollback --yes` | `plugin-launcher.exe --recover` penceresi + belge |
| Masaüstünü erişilemez bırakmama | `rx_install` uyarısı + kurtarma talimatı | Çıkışta topbar çalışıyor mu kontrolü; çalışmıyorsa explorer.exe'yi başlatma geri dönüşü |
| Defender/SmartScreen/Firewall gizlice kapatma yok | Kodda yok | Denetim testi: `DisableAntiSpyware` vb. yazan kod araması |

## 3. Değişiklik yapan modül kuralı (§3)

Her modül: (1) öncesi durumu kaydet → (2) değişiklikleri kullanıcıya açıkla (onay kutusu/uyarı metni) →
(3) yönetici iznini yalnız o işlem için iste → (4) başarısızlıkta geri al → (5) kaldırılınca önceki ayarı
geri yükle. Geri alınamayan özellikler (purge) varsayılan kapalı, işaretli, açık onaylıdır.

## 4. Açık güvenlik bulguları (M0)

1. **VBS/HVCI**: `rust-settings/src/security/defender.rs:126-136` onay sormadan uyguluyor → "ayrı manuel
   onay + yeniden başlatma bildirimi" eklenmeli (M6/9.11).
2. **Yönetici bağlamı**: `plugin-launcher.exe` `requireAdministrator`; "UAC yalnız ilgili işlem için"
   şartı için `--manager` düşük yetki modu tasarlandı (M17, açık kalem).
3. **Kod imzalama yok**: sertifika yok; EXE imzalı gösterilmez, SmartScreen atlatma talimatı verilmez
   (§19). Bu davranış korunur.
4. **Ağ uç noktaları**: `docs/TEST_MATRIX.md` §Ağ envanteri; yeni eklenecek hiçbir modül gizli toplama,
   uzaktan komut veya kullanıcı izni olmadan ekran görüntüsü yapamaz.

## 5. Test stratejisi

- Birim testleri: `history` (satır ekle/oku/bozuk dosya), `tx` (rollback sırası, kullanıcı değişikliğini
  atlama), `preflight` (sürüm ayrıştırma, disk eşiği, çakışma listesi).
- Canlı sistem: değişiklik yapan testler yönetici/VM gerektirir; bu oturumda çalıştırılmadı (M19).
