# WinForge Ultimate — Son Geri Alma Raporu (M21 / FINAL_ROLLBACK_REPORT)

Kaynak: `docs/M16_M17_AUDIT.md`, `src/install/journal.rs`, `src/tx.rs`, `src/install/mod.rs`, `src/history.rs`,
`plugins/debloat/src/ours.rs`. Tarih: 30.12.2026. Kod okuması + birim test; canlı VM geri alma testi yapılmadı.

## 1. Mimari

- **Merkezî günlük**: `winforge-common::journal` (`Journal::open`, `set_reg`, `set_svc`) — her kayıt eski değeri,
  yazılanı (`applied|...`), türü ve opsiyonel `tx|<id>` satırını saklar.
- **Transaction ID**: `history::new_id` (`<unix>-<sn>`) — hem `history.txt` (`%ProgramData%\plugin-launcher\history.txt`,
  50 kayıt) hem journal `tx` alanı; eklenti işlemleri aynı kimlik altında izlenir.
- **Geri alma**: `tx::Tx::rollback` (journal geri oynatma `install/journal.rs::play_back`) ve `ops::restore_with`.
  Kural: yalnız **güncel değer hâlâ bizim yazdığımızsa** eski değer yazılır; zaten eskiyse geçilir; kullanıcı elle
  değiştirmişse 13 dilli `left_alone_msg` (`soft` uyarı) verilir, **dokunulmaz**. Servis artık yoksa eski kabul edilir.
  `applied` satırı olmayan eski journal'lar koşulsuz geri yazılır (`record_old`).
- **Debloat**: `plugins/debloat/src/ours.rs` aynı "yalnız kendi değerini geri al" kuralı (27 test).
- **Kaldırma**: `install::mod::rollback()` her eklentinin `actions.1` geri alma işlevini çağırır; journal orijinal değerleri taşır.
- **Hata sonrası**: `set_reg`/`set_svc` başarısız işlemin satırını geri keser (yarım kayıt kalmaz).

## 2. Test durumu

| Konu | Test | Sonuç |
|---|---|---|
| Journal oku/yaz, `applied`, `tx` | `install-journal` | ✅ 15 |
| Transaction rollback: kendi değerini geri al, elle değişmişe dokunma | `installer-tx` | ✅ 6 |
| İşlem geçmişi | `installer-history` | ✅ |
| Debloat undo | `debloat` | ✅ 27 (içinde undo) |
| Kaldırmada orijinal değerlerin dönmesi (VM) | — | ⬜ yapılmadı |
| Explorer/kabuk geri dönüşü (VM) | — | ⬜ yapılmadı |
| Kurtarma (`recover --yes`) uçtan uca (VM) | — | ⬜ yapılmadı |
| Hatalı kurulum sonrası yarım kalan kaydın temizliği (VM) | — | ⬜ yapılmadı |

## 3. Sınırlar

- "Yalnız kendi değiştirdiğini geri al" kuralı journal'da `applied` satırı olan **yeni** kayıtlar için geçerli;
  eski biçimli journal kayıtları eski davranışla koşulsuz geri yazılır (uyumluluk).
- Geri alma kayıt defteri/servis/görev düzeyindedir; kullanıcının kişisel dosyalarına dokunmaz (dosya işlemlerinde veri
  kaybına izin vermeme kuralı §8 — purge/debloat öğeleri kaldırma öncesi dry-run ve tek tek liste gösterir, geri
  alınamayanlar işaretli ve varsayılan kapalıdır).
- Canlı VM testi M19 kapsamındadır; bu nedenle rollback özelliği "tamamlandı, canlı sistem testi eksik" sınıfındadır.
