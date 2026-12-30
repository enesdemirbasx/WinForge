# WinRust Ultimate — Metin ve Çeviri Denetimi (M4, Öncelik 3 kalemi)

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

## Durum

Dil sistemi: **Kısmen tamamlandı** (tr pratikte tam; cs/ko kapsamı sınırlı, İngilizceye düşer).
`FINAL_FEATURE_PARITY.md` satırı bu belgeye bağlıdır.
