# WinForge logosu — yerleştirme analizi

Bu belge yalnız **analizdir**: hiçbir mevcut dosya değiştirilmedi (görev kuralı). Aşağıda depodaki her logo /
marka işareti noktası, şu an orada ne olduğu, yeni `assets/logo/` ailesinden ne konacağı ve hangi boyut /
varyantın kullanılacağı listelenir. Yeni dosyalar `assets/logo/` altında hazır; eski dosya `assets/logo.svg`
yerinde duruyor.

Öncelik: **P1** = marka kimliğini doğrudan etkiler ve düşük riskli; **P2** = orta; **P3** = opsiyonel / kozmetik.

## 1. Özet tablo

| # | Yer | Dosya:satır / sembol | Şu an ne var | Ne konur | Boyut / varyant | Öncelik |
|---|---|---|---|---|---|---|
| 1 | Depo README başlığı | `README.md:2` | `<img src="assets/logo.svg" width="120" alt="WinForge logo">` | `<picture>`: koyu temada `winforge-mark-white.svg`, açıkta `winforge-mark.svg`; genişlik 96–120 | SVG, siyah + beyaz | P1 |
| 2 | Eski logo dosyası | `assets/logo.svg` | Koyu gradyan kare + turuncu "W" | README yeni yola geçince kaldırılır; geçiş süresince "taşındı" notu ya da silme | — | P1 |
| 3 | Eski logoya atıflar | `common/src/terminal.rs:117` (yorum), `docs/WORK_STATE.md:4` | "assets/logo.svg" adı geçiyor | Yorumu yeni yola çevir; WORK_STATE tarihsel notu opsiyonel | metin | P2 |
| 4 | Terminal ASCII sanatı | `common/src/terminal.rs:118` `GEAR: [&str; 17]`, `:144` `layout`, `:160` `info`, `:193` `fetch`, test `:230–234` | Eski logonun yarısı (dişli + R) yarım blok karakterle | Yeni işaretin yarım blok sanatı (ya da sanatın kaldırılması); testte `GEAR.len()` ve 19 karakter sınırı güncellenir | yazı tabanlı | P2 |
| 5 | Kurucu exe ikonu | `app.rc:1` `1 ICON "app.ico"`, kök `app.ico`, `build.rs:4–7` | WinRust'tan devralınan `app.ico` | `assets/logo/winforge.ico` kopyası (`app.ico` yerine); app.rc değişmez; build.rs `rerun-if-changed=app.ico` (satır 5) yeterli, `assets/logo/winforge.ico` izlenmiyor | ICO 16–256 (7 boyut) | P1 |
| 6 | Pencere ikonları (kurucu + güncelleyici + tüm bileşen pencereleri) | `common/src/icons.rs:53` (`id*100 + variant*10 + look`), `:58` `apply`; çağrılar: `src/main.rs:294`, `src/updater_ui/window.rs:168`, `plugins/.../` (aşağıda) | `apply(hwnd, 1)` → `assets/icons/app/<a|b|c><0-7>.ico` (100..127) | Marka penceresi olan kurucu + güncelleyici için `id=1` "app" sanatı; `scripts/icons/art.js` + `scripts/make-icons.mjs` hattında değişir, ayrı iş | ICO 16/20/24/32/48, 3 varyant × 2 tema × 8 stil | P2 |
| 7 | İkon üretim hattı | `scripts/make-icons.mjs:1,16,17,27,44,48–49,110,113` | Edge ile SVG→ICO üreten betik; `APPS` içinde `app("app","")`, `oxid-settings` için `oxid.png` | WinForge markı bu hattın dışında (elle/vektör); hattı yeni marka uygulamak için `art.js` "app" çizimi değiştirilmeli ya da `app.ico` doğrudan `winforge.ico` kopyası olmalı. Dikkat: betik yeniden çalışırsa `app.ico`'yu geri yazar | — | P2 |
| 8 | oxid-settings pencere ikonu | `plugins/oxid-settings/src/accent.rs:79–80` `logo()`, `plugins/oxid-settings/src/main.rs:227` `WindowIcon`; `oxid.png` (`make-icons.mjs:110`) | `include_bytes!("../oxid.png")` — Oxid halkası | `oxid.png`'yi `winforge-mark-256.png` ile değiştirmek ya da marka dışı bırakmak (bileşen kimliği); karar ürün kararı | PNG 256, RGBA | P3 |
| 9 | Kurucu arayüzü başlık/alt yazı | `src/ui/paint.rs:19` `paint`, `:107` `footer`, `:114` `"WinForge {version}"` metni | Yalnız metin; logo görseli yok | Alt yazının soluna 16–20 px işaret (`winforge-mark-16.png`/`-24.png` ya da tema rengine göre beyaz SVG); `paint.rs:114` koordinatı sağa kaydırılır | PNG 16/24 veya SVG | P1 |
| 10 | Kurucu dil ekranı / dil düğmesi | `src/ui/boxes.rs:25` `lang_box`, `src/ui/paint.rs:142–145`, `src/ui/lang.rs:27` `paint_lang_list`, `src/ui/input.rs:102` `ID_LANG` | Sol altta dil düğmesi + açılır liste; marka görseli yok | Ayrı bir "dil ekranı" ya da splash yok; ilk sayfa masaüstü görünümü (`src/ui/desk.rs:129`). Marka, `:9`'daki alt yazıya eklenen işaretle taşınır; dil düğmesine dokunulmaz | — | P3 |
| 11 | Kurucu sayfa başlığı | `src/ui/desk.rs:242` `headline`, çağrı `:151`; pencere kartları `:166` `window`, `:201` `mark` | Başlık metni + bileşen kartları (harf işaretleri) | İstenirse `headline` yanına 32 px işaret; kartlardaki `mark()` bileşen harfleridir, marka logosu değil — değiştirilmez | PNG 32 veya SVG | P3 |
| 12 | Kurucu iç resimler | `src/ui/art.rs:1–14` `Pic` | Bileşen kartlarının iç çizimleri | WinForge logosu yok; dokunulmaz | — | — |
| 13 | Bileşen exe ikonları | `plugins/<bileşen>/app.ico`, `ReShell/app.ico` (13 dosya), `plugins/oxid-settings/oxid.ico` | Bileşenlerin kendi ikonları (WinRust türevi) | Marka işareti değil; değiştirilmez (yalnız tutarlılık istenirse bileşenlerin kendi sanatı kalır) | — | — |
| 14 | wintools araç ikonları | `plugins/wintools/src/gui/mod.rs:145` `apply(h, id)`, `plugins/wintools/icons/*.ico` | Notepad, Hesap Makinesi vb. kendi ikonları | Dokunulmaz | — | — |
| 15 | Scoop manifesti | `bucket/winforge.json:13` `shortcuts` | `icon` alanı yok | `"icon": "https://raw.githubusercontent.com/enesdemirbasx/WinForge/main/assets/logo/winforge.ico"` eklenebilir; `release.ps1:52–54` yalnız version/download/hash satırlarını değiştirdiği için alan korunur | ICO 256 | P2 |
| 16 | Sürüm varlıkları | `scripts/release.ps1:20–33` `$assets`, `:44`, `:47` `gh release create` | `$dir` içinde yalnız `WinForge.exe`, `manifest.txt`, `manifest.sig` | İstenirse `$dir`'e `winforge.ico` ve `winforge-mark-256.png` kopyalanır; `$assets = Get-ChildItem $dir` otomatik alır. `publish.ps1:20` `.ico/.png`'ı yasaklamıyor, `:22` 5 MB sınırının altında | ICO + PNG | P3 |
| 17 | Yayınlama güvenlik kapısı | `scripts/publish.ps1:16,20,22,25` | `git add -A`; yasaklı uzantılar `.exe|.dll|.pdb|.log|.reg|.pem|.key|.pfx|.env`; >5 MB reddi | `assets/logo/*` (svg/png/ico, en büyük `winforge.ico` ~364 KB) güvenle geçer; değişiklik gerekmez | — | — |
| 18 | CI iş akışı | `.github/workflows/build.yml:6–9` `paths-ignore`, `:64–68` artifact | Yalnız `**.md` ve `docs/**` push'ta derlemeyi tetiklemez; artifact yalnız `plugin-launcher.exe` | `assets/logo/*` push'u derleme tetikler (zararsız). `build-all.ps1` `make-icons.mjs` çalıştırmıyor (grep doğrulaması): ikonlar depoda hazır. İstenirse artifact'a logo eklenebilir | — | P3 |
| 19 | GitHub depo avatarı | GitHub web ayarları (depoda dosya yok) | Eski/boş avatar | `winforge-mark-256.png` **doğrudan kullanılmamalı**: dairesel kırpma köşeleri keser (köşe `(60,10)` merkezden 35,6 birim, yarıçap 32). %70 ölçekli, boşluklu 512×512 avatar türevi üretilip yüklenmeli | PNG 512 (türetilecek) | P1 |
| 20 | GitHub sosyal önizleme | GitHub web ayarları (depoda dosya yok) | Tanımsız | `winforge-social-1280x640.svg` → **1280×640 PNG'ye çevrilip** yüklenmeli; GitHub SVG kabul etmez | PNG 1280×640 | P1 |
| 21 | Bu çalışmanın belgeleri | `assets/logo/README.md`, `docs/LOGO_DESIGN.md`, `docs/LOGO_PLACEMENT.md` | Yeni | — | — | — |

## 2. Ayrıntılar

### 2.1 README.md — ilk izlenim

`README.md:1–3`:

```html
<p align="center">
  <img src="assets/logo.svg" width="120" alt="WinForge logo">
</p>
```

GitHub README'si açık ve koyu temada görünür; siyah SVG koyu temada kaybolur. Önerilen yerleştirme
(`width="96"` veya `120`, yükseklik orantılı):

```html
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/winforge-mark-white.svg">
    <img src="assets/logo/winforge-mark.svg" width="96" alt="WinForge logo">
  </picture>
</p>
```

`README.md:114–117` atıf bölümü zaten "orijinal WinRust projesinin resmî sürümü değildir ve onunla adı,
logosu veya dağıtımı bakımından bir bağlantısı yoktur" diyor; yeni özgün logo bu ifadeyi destekler.
README'de ayrıca satır 24–25, 27–30 ve 121–130'daki rozet/özet bölümleri logo içermez, değişmez.

### 2.2 Eski `assets/logo.svg`

Depoda iki yerde anılıyor: `README.md:2` (görsel) ve `common/src/terminal.rs:117` (yorum). Başka referans
yok (Grep doğrulaması). Yeni logo `assets/logo/` klasöründe olduğundan `assets/logo.svg` ile çakışmaz.
Sıra: önce README:2 yeni yola çevrilir, sonra `assets/logo.svg` silinir veya bir geçiş notuyla değiştirilir;
`terminal.rs:117` yorumu yeni yola güncellenir. `docs/WORK_STATE.md:4` tarihsel yeniden adlandırma notudur,
gerçek dosya adını anlatır; değiştirmek zorunlu değildir.

### 2.3 Terminal (`cmd --fetch`) ASCII sanatı

- `common/src/terminal.rs:117`: yorum "The right half of assets/logo.svg (the Rust gear with its R) rasterized
  into half blocks; the left half is two squares."
- `:118` `const GEAR: [&str; 17]`
- `:144` `fn layout(...)`, `:160` `fn info()`, `:193` `pub fn fetch()`
- `:230–234` test `every_logo_row_is_printed_with_its_text`: `GEAR.len() + 2` satır ve `GEAR.iter().all(|r|
  r.chars().count() <= 19)`.

Eski logo (dişli + R) burada hâlâ görünüyor; marka açısından README'den sonra en görünür ikinci yer.
Seçenekler: (a) yeni Pencere-Örs'ün yarım blok (▀▄█) sanatı — 64×64 markayı 2 px yüksekliğinde satırlara
indirgemek ~8–10 satır, ≤19 karakter sınırına uyar; (b) sanatı tamamen kaldırıp `layout`'u sadeleştirmek.
Her iki durumda test güncellenmelidir. Bu çalışmada üretilmedi (mevcut dosya değişikliği yasak).

### 2.4 Windows ikonları

- **Exe ikonu:** kök `app.rc:1` → `1 ICON "app.ico"`; `app.rc:2` manifest. `build.rs:4–7` `app.rc`, `app.ico`,
  `app.manifest`, `payload.txt` için `rerun-if-changed` yazar ve `embed_resource::compile("app.rc", ...)` çağırır.
  `assets/logo/winforge.ico` 7 boyut (16, 24, 32, 48, 64, 128, 256) içerir — `make-icons.mjs:44` `EXE_SIZES`
  ile aynı. En düşük riskli uygulama: `winforge.ico` dosyasını kök `app.ico` üzerine kopyalamak; app.rc ve
  build.rs değişmez. Alternatif (app.rc'yi `assets/logo/winforge.ico`'ya yönlendirmek) build.rs'e izleme satırı
  eklemeyi gerektirir.
- **Pencere ikonları:** `common/src/icons.rs:53` formülü `id * 100 + variant * 10 + look` (satır 1–2 yorumu);
  `:58` `apply(hwnd, id)`. Tüm çağrılar `id = 1` kullanır → resource 100..127, yani "app" sanat seti
  (`assets/icons/app/a0.ico` … `c7.ico`; `app.rc:5` `100 ICON "assets/icons/app/a0.ico"` ile başlar).
  Çağrı noktaları (Grep ile doğrulandı):
  `src/main.rs:294` (kurucu), `src/updater_ui/window.rs:168` (güncelleyici),
  `plugins/photoview/src/main.rs:230`, `plugins/photoview/src/wndproc.rs:77`,
  `plugins/rtaskmgr-win32/src/app/keyboard.rs:190`,
  `plugins/rust-explorer/src/main.rs:181`, `plugins/rust-explorer/src/recycle/ui.rs:20`,
  `plugins/rust-explorer/src/recycle/window.rs:23`, `plugins/rust-explorer/src/wndproc.rs:45`,
  `plugins/rust-search/src/apps_win.rs:86`, `plugins/rust-search/src/issue_win.rs:82`,
  `plugins/rust-search/src/store_win/wnd.rs:79`,
  `plugins/rust-settings/src/main.rs:176`, `plugins/rust-settings/src/wndproc.rs:53`,
  `plugins/topbar/src/settings/wnd.rs:37`, `plugins/topbar/src/settings/wnd.rs:267`,
  `plugins/wiztree/src/main.rs:111`, `plugins/wiztree/src/ui.rs:182`.
  `plugins/wintools/src/gui/mod.rs:145` ise dinamik `id` kullanır (araç ikonları, `plugins/wintools/icons/*.ico`).
  Yani pencere ikonları marka logosu değil, stillere göre renklenen **bileşen ikonlarıdır**; WinForge markasını
  pencere ikonuna taşımak ayrı bir karardır ve `scripts/icons/art.js` ("app" sanatı) + `scripts/make-icons.mjs`
  hattından geçer (Edge gerekir; `make-icons.mjs:1`). Bu çalışma o hattı değiştirmez.
- **oxid-settings:** `plugins/oxid-settings/src/accent.rs:79–80` `logo()` `include_bytes!("../oxid.png")` okur;
  `plugins/oxid-settings/src/main.rs:227` bunu `rust_glass::WindowIcon` olarak pencereye verir. `oxid.png`,
  `scripts/make-icons.mjs:110` satırında (`j.id === "oxid-settings"`) 256 px PNG olarak yazılır. Marka işareti
  konacaksa `winforge-mark-256.png` kopyalanır; ancak bu bileşen kimliği olduğundan P3.
- **Kurucu arayüzü:** özel Win32/GDI+ çizimi; ayrı bir splash ya da dil ekranı yoktur. `src/ui/paint.rs:19`
  `paint` → `desk::paint` (`src/ui/desk.rs:129`) masaüstü sahnesini, `headline` (`desk.rs:242`, çağrı `:151`)
  sayfa başlığını çizer; `paint.rs:107` `footer`, `:114` satırında `"WinForge {version}"` metnini sol alta yazar.
  Dil seçimi `boxes.rs:25` `lang_box` + `paint.rs:142–145` düğmesi + `lang.rs:27` açılır listedir
  (`input.rs:102` `ID_LANG`). Logo görseli şu an hiçbirinde yok. En doğal marka noktası `paint.rs:114`:
  metnin soluna 16 px (`winforge-mark-16.png`) ya da 24 px işaret, metin x koordinatı +20–24 px kaydırılır.
  İstenirse `headline` yanına 32–40 px işaret eklenir; tema rengi `winforge_common::style` paletinden gelir
  (siyah işaret koyu stilde görünmez → koyu temada beyaz varyant).

### 2.5 Scoop, sürüm, CI

- `bucket/winforge.json` 15 satırlık manifest; `:13` `"shortcuts": [["WinForge.exe", "WinForge"]]`. `icon` alanı
  yok; Scoop `icon` alanında URL kabul eder. `scripts/release.ps1:52–54` yalnız version, indirme yolu ve hash
  değerlerini değiştirir; eklenecek `"icon"` satırı korunur. `scripts/publish.ps1:20` yasaklı uzantı listesi
  json'u engellemez.
- `scripts/release.ps1:20–33`: geçici `$dir` oluşturulur, `:24` `plugin-launcher.exe` → `WinForge.exe` kopyalanır,
  `:27–32` manifest ve imza üretilir, `:33` `$assets = @(Get-ChildItem $dir | ForEach-Object FullName)`,
  `:44`/`:47` `gh release create $Version @assets ...`. `$dir`'e konan her dosya sürüm varlığı olur; logo
  eklemek için `:24` civarına `Copy-Item "$root\assets\logo\winforge.ico" $dir` ve gerekiyorsa
  `winforge-mark-256.png` satırı eklenir. Not: `publish.ps1` `.ico`/`.png`'ı yasaklamaz, 5 MB sınırı aşılmaz
  (`winforge.ico` 372.526 bayt, ~364 KiB).
- `.github/workflows/build.yml:6–9`: `paths-ignore` yalnız `**.md`, `docs/**` ve birkaç CI dosyası; `assets/logo/`
  push'u build'i tetikler (zararsız, ~45 dk sınırlı iş). `:58–63` adımları `build-all.ps1`, `check.ps1` vb.;
  `make-icons.mjs` çağrılmaz. `:64–68` artifact yalnız `target/release/plugin-launcher.exe`. Logo dosyaları
  derlemeye dahil değildir; `app.ico` değişirse `build.rs` onu gömülü exe'ye sokar.

### 2.6 GitHub tarafı (depo dışı)

- **Depo avatarı:** 512×512 PNG önerilir. Mevcut `winforge-mark-256.png` mark'ı sıkı kutuyla verir; GitHub
  birçok yerde avatarı daireye kırpar ve köşeler kesilir. Türev: 512×512 saydam (veya `#F4F3F0`) tuval,
  mark yüksekliği ~330 px (kutu genişliğinin ~%70'i), ortalanmış. Dosya bu görevin listesinde yoktu, üretilecek.
- **Sosyal önizleme:** `assets/logo/winforge-social-1280x640.svg` hazır; GitHub sosyal önizleme yüklemesi
  PNG/JPG/GIF ister. Dönüştürme: `magick -density 96 assets/logo/winforge-social-1280x640.svg
  assets/logo/winforge-social-1280x640.png` (MSVG ile SVG doğrulandı). PNG de bu görevin listesinde yoktu.
- **Sürüm varlıkları:** bkz. 2.5; şart değil.

### 2.7 Dokümanlar

- `docs/LOGO_DESIGN.md` — kavram, geliştirme, ızgara, yapay zeka esintisi denetimi, 16 px testi (yeni).
- `docs/LOGO_PLACEMENT.md` — bu dosya (yeni).
- `assets/logo/README.md` — dosya haritası, en küçük boyut, boşluk, kullanım kuralları, renkler (yeni).
- `docs/WORK_STATE.md:4` — 2026-12-31 yeniden adlandırma notunda "özgün `README.md` + `assets/logo.svg`"
  geçiyor; tarihsel kayıt olduğu için değişiklik opsiyonel. Görev kuralı gereği bu çalışmada WORK_STATE.md
  güncellenmedi.
- Bileşen ikonları: `plugins/debloat/app.ico`, `plugins/photoview/app.ico`, `plugins/purge/app.ico`,
  `plugins/rs-du/app.ico`, `plugins/rs-shell/app.ico`, `plugins/rtaskmgr-win32/app.ico`,
  `plugins/rust-explorer/app.ico`, `plugins/rust-search/app.ico`, `plugins/rust-settings/app.ico`,
  `plugins/rust-shortcuts/app.ico`, `plugins/rusty-lyrics/app.ico`, `plugins/topbar/app.ico`,
  `plugins/wiztree/app.ico`, `ReShell/app.ico`, `plugins/oxid-settings/oxid.ico` — bileşen kimliği; WinForge
  markası değildir, değiştirilmez.

## 3. Önerilen uygulama sırası (bu çalışmanın dışında)

1. `assets/logo/winforge.ico` → kök `app.ico` kopyası (P1; exe ve görev çubuğu ikonu).
2. `README.md:2` → `<picture>` ile iki SVG varyant (P1).
3. `winforge-mark-256.png`'den 512×512 boşluklu avatar PNG türet ve GitHub avatarına yükle (P1).
4. Sosyal kart SVG'sini 1280×640 PNG'ye çevirip GitHub sosyal önizlemeye yükle (P1).
5. `src/ui/paint.rs:114` alt yazısına 16/24 px işaret ekle (P1).
6. `common/src/terminal.rs:117–118` ASCII sanatını yeni işarete çevir, testi güncelle (P2).
7. `bucket/winforge.json`'a `icon` alanı ekle (P2).
8. Pencere ikonları (id=1 "app" sanatı) istenirse `scripts/icons/art.js` + `make-icons.mjs` ile yeniden üret (P2).
9. Eski `assets/logo.svg`'yi kaldır, `terminal.rs:117` yorumunu güncelle (P2).
10. `release.ps1`'e logo varlığı ekleme, `oxid.png`, `headline` işareti, `WORK_STATE.md` notu (P3).
