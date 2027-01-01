# WinForge logo tasarımı — Pencere-Örs

## Sonuç önce

**Seçilen kavram: Pencere-Örs (Window-Anvil).** İşaret tek bir siyah siluettir: bir örsün gövdesi
boynuzundan (soldaki çıkıntı) geniş tabanına kadar çizilirken aynı zamanda bir pencere çerçevesine dönüşür —
üstteki kalın şerit pencere başlık çubuğu, ortadaki kare boşluk pencere camı, alttaki genişleyen taban pencere
eşiğidir. **Tek cümlede anlamı:** "Bir pencerenin çerçevesini örs gibi dövmek" — Windows'un parçalarını Rust
ile yeniden dövmek.

- İşaret: `assets/logo/winforge-mark.svg` (siyah), `assets/logo/winforge-mark-white.svg` (beyaz)
- Izgara: 64×64, `viewBox="0 0 64 64"`, işaret kutusu 56×44 (x 4..60, y 10..54), merkez (32, 32)
- Renk: yalnız `#000000` (veya koyu zeminde `#FFFFFF`); gradyan, gölge, doku, 3B yok
- En küçük boyut: 16×16 px (dijital), 24 px rahat; baskıda işaret yüksekliği ≥ 8 mm

## Kısa araştırma notu (dürüst durum)

Bu oturumda dış ağ araması yapılamadı: `WebSearch` çağrısı şu hatayla döndü:

```
API Error: 400 1 validation error:
  {'type': 'missing', 'loc': ['body', 'tools', 0, 'input_schema'], 'msg': 'Field required', 'input': '<dict of 3 items>'}
```

Yani aşağıdaki ilkeler bir internet taramasının sonucu değil, yerleşik logo tasarımı bilgisidir ve
WinForge gibi tek renkli, araç niteliğinde bir marka için süzülmüştür:

1. **Siluet testi:** Logo, dolgusu boşaltılmış hâlde de tanınmalı; küçükte ayırt edici siluet kalmalı.
2. **Tek renk önce:** Marka tek renkte çalışmıyorsa hiçbir zaman çalışmaz; renk süs değil, sonradan eklenen katmandır.
3. **Negatif alan:** Sadelik, çizilen kadar boş bırakılanla da ilgilidir; delik/pencere bir "anlam taşıyan boşluk"tur.
4. **Izgara ve optik düzeltme:** Ölçüler sayısal ızgarada tutulur; ancak ağırlık merkezi geometrik merkezden
   hafifçe kayabilir (optik denge).
5. **Ölçek testi:** 16 px'te hayatta kalmayan ayrıntı lüks değil, gürültüdür; 256 px'te ise siluetin ne olduğu
   açıkça okunmalıdır.
6. **Klişeden kaçınma:** Bir harfin altıgen/kalkan/daire içine konması, devre yolları, sinir ağı düğümleri,
   dişli, kıvılcım, kavisli şeritler "üretilmiş" görünen hazır kalıplardır; marka bunlardan uzak durur.
7. **Sahiplik:** Mevcut bir markanın (GitHub, Vercel, Rust, Figma, Microsoft) siluetine yaklaşmak
   taklit sayılır; benzememek tasarımın bir parçasıdır.

## Marka bağlamı (özet)

WinForge = **Win** + **Forge**. "Windows'u yeniden dövmek": Windows'un parçalarını (görev çubuğu, arama, dosya
yöneticisi, ayarlar…) Rust ile yazılmış küçük programlarla yeniden yapmak. Marka değerleri: sade, keskin,
araç gibi ciddi, sakin, süs yok. Rust çağrışımı olabilir ama dişli klişesine düşmemeli. Eski
`assets/logo.svg` (koyu gradyan yuvarlatılmış kare + turuncu gradyan "W") bu nedenle reddedildi ve
bu çalışma onu değiştirmeden, yeni bir aile kurar.

## Fikir geliştirme ve eleme

Dört ana aday üretildi; her biri 16×16 ve 256×256'da görsel olarak incelendi.

| # | Aday | Fikir | 256 px | 16 px | Karar |
|---|---|---|---|---|---|
| A | **Pencere-Örs** | Örs gövdesi = pencere: başlık şeridi (üst çubuk), delikli cam (göbek), genişleyen eşik (taban), solda boynuz | Örs olduğu kadar pencere; iki okuma birbirini bozmuyor | Delik berrak kare boşluk; gövde tek parça siluet | **Seçildi ve rafine edildi** |
| B | **Örs tabanlı W** | Kalın bir "W" harfi, trapez bir örs tabanı üzerinde duruyor | Okunur ama sıradan bir "W" logosu; çift anlam zayıf | W en azından harf olarak okunur | Elendi — "harf + zemin" klişesi, anlam tek katmanlı |
| C | **Negatif örs** | Dolu kare içinde örs şekli oyulmuş (beyaz boşluk) | Kare içinde örs net | Örs boşluğu beyaz bulanık lekeye dönüşüyor; hangi tarafın örs olduğu kayboluyor | Elendi — 16 px'te okunmuyor, ayrıca "harf/kare içinde şekil" kalıbına yakın |
| D | **Küçük göbekli Pencere-Örs** | A'nın küçük dikdörtgen göbekli, daha kapalı varyantı (delik 16×12) | Daha "pencere" gibi ama örs boynu kalınlaşıyor, ağırlaşıyor | Delik 4×3 px'e düşüyor, ince bacaklar kapanıyor | A'ya katıldı — A'nın büyük camı (14×18) hem pencereyi hem örs belini daha iyi anlatıyor |

Seçilen A adayı üzerinde iki tur rafine yapıldı:

- **Boynuz çalışması:** İlk üçgen boynuz (V1) sola bakan ok gibi okundu. Üstü eğimli, ucu `(4,17)`'de olan ve
  tabanı `x=13`'te dikey biten boynuz, örs boynuzu gibi durdu ve gövdeyle tek parça çizildi.
- **Gövde oranları (V1–V4, W1–W8):** İnce bacaklar 16 px'te kayboluyor, kalın bacaklar camı kapatıyordu.
  W8 seçildi: bacaklar 8 birim, cam 14 birim geniş, başlık şeridi 10..24 arası, taban 42..54 arası.
  Böylece 16 px'te bacaklar 2 px, başlık 3,5 px, cam 3,5×4,5 px, taban 3 px kalıyor — hepsi en az 2 px.

## Izgara ve ölçüler

Bütün koordinatlar 64×64 ızgarada tam sayıdır (`winforge-mark.svg` içindeki tek `d` yolu):

| Parça | Şekil | Ölçü |
|---|---|---|
| Başlık şeridi (örs yüzü) | `(13,10)–(60,10)–(60,24)–(13,24)` | 47 × 14 birim |
| Boynuz | `(4,17)–(13,10)–(13,24)` | uç x=4, yükseklik 14 |
| Sol bacak | `(17,24)–(25,24)–(25,42)–(17,42)` | 8 × 18 birim |
| Sağ bacak | `(39,24)–(47,24)–(47,42)–(39,42)` | 8 × 18 birim |
| Taban / eşik | `(17,42)–(47,42)–(57,54)–(7,54)` | üst 30, alt 50, yükseklik 12 |
| Pencere camı (delik, `evenodd`) | `(25,24)–(39,24)–(39,42)–(25,42)` | 14 × 18 birim |

Özet sayılar:

- Sınırlayıcı kutu (bounding box): 56 × 44 birim (x 4..60, y 10..54); kutu merkezi (32, 32).
- Dikey bantlar: başlık 14 + bel/cam 18 + taban 12 = 44; oranlar yaklaşık 1 : 1,3 : 0,86.
- Taban altı x 7..57 → merkezi tam 32 (simetrik); başlık sağa 60'a uzar, boynuz solu 4'e taşır:
  yatay denge boynuz ile uzun başlık kolu arasında optik olarak kurulmuştur.
- Toplam dolu alan ≈ 1237 birim² (64×64 kutunun %30,2'si); alan ağırlık merkezi (33,3, 29,7),
  geometrik merkez (32, 32) — ağırlık hafifçe sağ üstte, boynuz ve başlık kolu nedeniyle; taban genişliği
  bunu dengeler.
- Boşluk (clearspace): 8 birim = bacak genişliği = ızgaranın 1/8'i = işaret genişliğinin %14'ü.

SVG yolu:

```
M13 10H60V24H47V42L57 54H7L17 42V24H13L4 17Z M25 24H39V42H25Z
```

Tek `<path>`, `fill-rule="evenodd"`; dış çevre ve cam deliği aynı yolda. Ek eleman, maske, filtre, `style`
yoktur; 235 baytlık dosya.

## Neden yapay zeka esintisi değil?

Yasaklı kalıplara karşı denetim:

| Kalıp | Bizim işaret |
|---|---|
| Harf (W/F) altıgen, kalkan veya daire içinde | Harf yok; iç içe geçmiş örs + pencere silueti var |
| Devre yolları, sinir ağı düğümleri, çipler | Yok; düz kenarlı 5 çokgen + 1 kare delik |
| Gradyan, ışıma, kavisli kıvılcım/şerit | Yok; tek dolgu rengi, yalnız yatay/dikey/eğik düz kenarlar |
| Dişli, robot, yapay zekâ düğümü | Yok; Rust çağrışımı dişliyle değil, "dövme/örs" fiiliyle kuruluyor |
| Microsoft'un dört kareli penceresi | Tek pencere, tek cam; 4 kareli ızgara yok, mavi yok |
| Bilinen marka silueti | GitHub (kedi/daire), Vercel (üçgen), Rust (R + dişli), Figma (yığın) ile benzerlik yok |
| Yuvarlatılmış "modern" kapsül/karakter | Köşeler keskin; 90° ve iki eğim dışında açı yok |

İşareti "elle çizilmiş mühendislik" gibi hissettiren şey, simetrik olmayanı bilinçli kullanmasıdır: boynuz
yalnız solda, başlık kolu sağa uzun; ama taban tam ortada. Bu, hazır ikon kütüphanelerinde bulunmayan bir
siluettir.

## Denetim

**16 px testi (ölçülü):** 16 px kutuya küçültüldüğünde (×0,25) başlık şeridi 3,5 px, bacaklar 2 px, cam
3,5 × 4,5 px, taban 3 px kalır; hiçbir parça 2 px altına inmez. Piksel piksel bakıldığında: dış siluet
"boynuzlu, iki bacaklı, geniş tabanlı" bir gövde; içinde açık kare delik. `audit.png` denetim sayfasında
16 px orijinal ve 10× büyütülmüş hâli ile 24 / 32 / 48 / 64 / 128 / 256 px'ler incelendi; 16 px'te delik
kapanmadı, boynuz kaybolmadı. Koyu zeminde beyaz varyant aynı netlikte.

**256 px testi:** Boynuz (soldaki üçgen çıkıntı), yüz (üst şerit), bel (iki bacak), cam (kare delik) ve
taban (genişleyen eşik) ayrı ayrı okunur; örs olduğu da pencere olduğu da ilk bakışta görülür.
Yuvarlatılmamış köşeler ve düz kenarlar "araç gibi ciddi" tonu korur.

**Denge ve simetri:** Taban ve cam tam simetrik; üst gövde kasıtlı asimetrik (boynuz solu, başlık kolu
sağı uzatır). Alan merkezinin (33,3, 29,7) merkeze 2,6 birim yakın olması, asimetrinin görsel ağırlığı
kaçırmadığını gösterir. Boşluk her yönde 8 birimle eşit.

**Sadelik:** 5 çokgen + 1 delik; 1 renk; 1 path; yuvarlatma, gradyan, gölge, çizgi kalınlığı yok.
SVG 235 bayt.

**Tek cümlede anlam:** "Bir örsün gövdesi aynı zamanda bir pencere çerçevesidir — Windows'u döverek
yeniden kurmak."

**Bilinen sınır:** 16 px'ten küçük boyutlarda (ör. 12 px favicon) cam deliği kapanır; bu boyut önerilmez.
Dairesel kırpma isteyen yerlerde (GitHub avatarı) köşeler çember dışına taşar; %70 ölçekli, boşluklu bir
avatar türevi gerekir (bkz. `assets/logo/README.md` ve `docs/LOGO_PLACEMENT.md`).
