# Ayarlar / Arayüz Analizi (02.01.2027)

Kapsam: `plugins/rust-settings`, `common/src/style/*`, `common/src/desktop.rs`, `src/ui/*`.

## Bulgular ve Durum

| # | Önem | Konum | Sorun | Durum |
|---|---|---|---|---|
| 1 | Medium | `plugins/rust-settings/src/topbar_opts/editors.rs` | "Topbar ayarlarını sıfırla" `settings::native()` ve `desktop::primary_only()` bayraklarını sıfırlamıyordu | **Düzeltildi**: `try_set_native(false)` + `try_set_primary_only(false)` eklendi |
| 2 | Medium | aynı dosya | Sıfırlama listesi `topbar-start-win7.txt`, `topbar-shot-key.txt`, `topbar-system-icons.txt` dosyalarını atlıyordu | **Düzeltildi**: üç dosya listeye eklendi |
| 3 | Low | aynı dosya | `extra_toggle_flag` ikinci kez `reload_topbar(0)` çağırıyor | Açık |
| 4 | Low | aynı dosya | Ekran görüntüsü klasörü yazma hatası yutuluyor | Açık |
| 5 | Low | aynı dosya:33 | `open_notepad` SystemRoot yoksa göreli yol | Açık |
| 6 | Low | `common/src/style/palette.rs:134` | `try_set_custom_color` sınır kontrolü yok | Açık |
| 7 | Low | `common/src/desktop.rs:26,33`, `rust-settings/src/frame.rs`, `rows/winforge_apply.rs` | Üretimde `.lock().unwrap()` | Açık |
| 8 | Low | `src/ext/night.rs:36` | Gece ışığı kapanınca Run değeri silinmiyor | Açık |
| 9 | Low | `rust-settings/src/net/mod.rs:41`, `topbar/src/emoji.rs:132`, `topbar/src/fly/draw.rs:249`, `topbar/src/fly/draw/pages/wifi.rs:160`, `topbar/src/settings/mod.rs:225,254`, `wintools/src/main.rs:62`, `common/src/style/glass.rs:62`, `editors.rs:132` | Eksik Türkçe çeviriler; `START_LINKS` yalnız 5 dilli; "Look {n}" sabit | Açık |
| 10 | Low (PLAUSIBLE) | `common/src/style/storage.rs` | `write_file_in` / `is_writable` incelemesi | Açık |

Critical / High bulgu yok.

## Notlar

- `types.rs` tam 300 satır; yeni satır eklenirse ADR-0001 sınırı aşılır.
- Test yardımcıları `split_once("const PLUGINS")` artık `plugins.rs` dosyasını okuyor (`src/cli/list.rs`, `src/ui/groups.rs`, `src/ui/layout.rs`) — tablo `main.rs`'ten `plugins.rs`'e taşındığı için `cli-list` testi başarısız oluyordu, düzeltildi.
