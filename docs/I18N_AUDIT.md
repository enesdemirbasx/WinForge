# WinForge Ultimate — Metin ve Çeviri Denetimi (M4, Öncelik 3 kalemi)

Tarih: 30.12.2026. Araç: `python -X utf8 scripts/i18n-scan.py` (dil başına eksik kol sayısı;
`python -X utf8 scripts/i18n-scan.py tr` o dil için dosya:satır listesi).

## Kural

`t!("русский", "english", ar: .., ja: .., ..)` ve `tf!` çağrılarında yalnız Rusça ve İngilizce zorunludur;
kolu olmayan dil İngilizce metni gösterir (`common/src/lib.rs:176-216`). Bu yüzden eksik kol *hata değil* ama
o dilde İngilizce görünüm demektir. `check-zh-tw.py` belirli tabloları (`tables.rs`, menü öğeleri, kısayol
katalogu) kırılma riskine karşı denetler; bu belge kalan kapsamı dürüstçe sayar.

## Ölçüm (30.12.2026)

Toplam `t!`/`tf!` çağrısı: **4301**; 13 koldan hepsi tam olan: **507**.

| Dil | Eksik kol | Not |
|---|---:|---|
| cs | 3597 | `cs` çoğu çağrıda yok; `tables.rs`'te yalnız birkaç metin; fiilen İngilizce gösterir |
| ko | 2702 | `ko` az kapsamlı; önemli menü/tablo metinleri var, çoğu platform metni İngilizce |
| pt | 491 | |
| ja | 488 | |
| de | 309 | |
| zh | 287 | |
| ar | 256 | RTL |
| fr | 253 | |
| uk | 142 | |
| es | 72 | |
| tr | 55 | Kalanların tamamı teknik birim / sabit / test / CLI kullanım satırı (aşağıda) |
| tw | 7 | Yalnız `common/src/lib.rs` içindeki makro yorumları ve birim testleri |
| pl | 2 | Aynı: `common/src/lib.rs` makro yorumu ve testi |

## Türkçe (tr)

Bu oturumda gerçek cümle olan eksikler kapatıldı:

- `plugins/rs-du/src/clean/mod.rs`: "Rust build folders (target)", "They are rebuilt on the next build.",
  "node_modules folders", "Projects get them back with npm install, …"
- `plugins/rs-shell/src/main.rs`: "done: you get rs-shell instead of explorer at the next sign-in. …",
  "runonce: {} = {}"
- `plugins/wintools/src/notepad/tabs.rs`: "Could not check the disk version of {}: {}. …"

Kalan 55 satır çeviri değil, dilbilgisi bakımından Türkçede de aynı olan teknik terim/şablon/test satırlarıdır:
`"{} MB"`, `"{} GHz"`, `"{} Mbps"`, `"CPU"`, `"Disk"`, `"CPU %"`, `"SYSTEM"`, `"NTSTATUS 0x{:08X}"`,
`"Bluetooth"`, `"Emoji"`, `"Normal"`, `"Program"`, `"Dynamic Island"`, özel ürün adları
("Yandex Browser", "Adobe Genuine Monitor"), `common/src/lib.rs` makro yorumları ve `#[cfg(test)]`
blokları, `wintools` CLI kullanım satırı. Bunlara `tr:` eklemek davranışı değiştirmez.

## Kapsam dışı bırakılan / kalan

- **cs (3597), ko (2702) ve diğer az kapsamlı diller**: mekanik makine çevirisiyle doldurmak kalite güvencesi
  vermez ve talimatın "sahte/tamamlanmamış özelliği tamamlandı gösterme" kuralına aykırıdır. `tables.rs`
  üzerinden kritik menü ve ayar adları çevrili kalır; kalan metinler İngilizce gösterir. Dil başına
  kapatma işi ayrı bir çeviri turu gerektirir; araç (`scripts/i18n-scan.py <dil>`) o tur için hazır.
- **Kullanıcıya görünen sabit metinler**: `scripts/i18n-scan.py` yalnız `t!`/`tf!` çağrılarını sayar;
  çağrı dışında kalan (hiç `t!`ye girmemiş) sabit kullanıcı dizeleri bu araçla ölçülmez ve bu turda ayrıca
  ölçülmedi. Yeni eklenen özelliklerin kullanıcı metinleri `t!`/`tf!` kullanır.

## Sunulan diller (30.12.2026)

Kullanıcı kararı: **dil seçicilerde yalnız tam kalite çevrili diller gösterilir** — `Lang::OFFERED = [En, Ru, Tr]`
(`common/src/i18n.rs`; Rusça kaynak metindir, İngilizce yedektir, Türkçe pratikte tamdır). Kısmi çevrili 12 dil
(cs, ko, ja, pt, zh, zh-TW, es, de, fr, uk, ar, pl) seçicilerden kaldırıldı:

- kurucu dil listesi `src/ui/lang.rs` (`LANGS = Lang::OFFERED`),
- rust-settings arayüz dili satırı `plugins/rust-settings/src/types.rs` (`LANGS = Lang::OFFERED`),
- topbar ayarları `plugins/topbar/src/settings/rows_extra.rs::language_rows` (`Lang::OFFERED`).

Windows arayüz dili (`system_lang`, `lang.txt` yokken) sunulan dillerden değilse İngilizceye düşer. Kullanıcının
daha önce yazdığı `lang.txt` değeri (`ja`, `ar`, …) hâlâ okunur ve uygulanır; bu, mevcut seçimi silmemek içindir
ve `common/tests/{ar,uk,zh_tw}.rs` testlerince doğrulanır. `Lang` enum değerleri ve `t!` kolları silinmedi; bu
diller ileride tamamlanırsa `OFFERED` listesine eklenir.

## Durum

Dil sistemi: **Tamamlandı** — seçicide sunulan diller (En, Ru, Tr) tam kalite; kısmi diller sunulmuyor
(`FINAL_FEATURE_PARITY.md` satırı bu belgeye bağlıdır).
