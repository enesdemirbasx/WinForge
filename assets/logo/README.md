# WinForge logosu

Tek renkli, düz, anlamlı **Pencere-Örs** işareti. Tasarım gerekçesi ve ölçü kararları için
[`docs/LOGO_DESIGN.md`](../../docs/LOGO_DESIGN.md), depodaki kullanım noktaları için
[`docs/LOGO_PLACEMENT.md`](../../docs/LOGO_PLACEMENT.md).

## Hangi dosya ne için?

| Dosya | Ne için | Renk / zemin |
|---|---|---|
| `winforge-mark.svg` | Vektör ana işaret; web, README, belge, baskı | Siyah `#000000`, saydam zemin (svg içinde zemin yok) |
| `winforge-mark-white.svg` | Koyu zeminlerde aynı işaret | Beyaz `#FFFFFF`, saydam zemin |
| `winforge-mark-16.png` … `-256.png` | Piksel boyutunda işaret; uygulama içi, kısayol, sunum | Siyah `#000000`, saydam zemin (RGBA) |
| `winforge.ico` | Windows yürütülebilir (exe) ve pencere ikonu | 7 boyut birlikte: 16, 24, 32, 48, 64, 128, 256 |
| `winforge-social-1280x640.svg` | GitHub deposu sosyal önizleme kartı | Siyah işaret + `WinForge` kelime markası, açık zemin `#F4F3F0` |

PNG dosyalarının her biri tam kare (kutu) boyutundadır: örneğin `winforge-mark-16.png` 16×16 px'dir ve
işaret bu kutunun içinde 14×11 px yer kaplar (ızgara altındaki boşluk dahil). SVG `viewBox="0 0 64 64"`.

`winforge.ico` içeriği (PIL ile doğrulandı): 16×16, 24×24, 32×32, 48×48, 64×64, 128×128, 256×256.

## En küçük boyut

- **Dijital:** 16×16 px (işaret ~14×11 px). Altına inmeyin; 16 px altında delik kapanır.
- **Rahat boyut:** 24×24 px ve üzeri. 32 / 48 px görev çubuğu ve masaüstü için idealdir.
- **Baskı:** işaret yüksekliği en az 8 mm (kutu ~12 mm). Daha küçükte bacak aralığı dolmaya başlar.
- Pencere başlık çubuğu (16–20 px) için 16 veya 24 px PNG kullanın.

## Boşluk (clearspace)

İşaretin çevresinde her yönde en az **8 birim** (64'lük ızgarada) boşluk bırakın. Bu, bacak genişliğine eşittir:
işaret genişliğinin %14'ü, yüksekliğinin %18'i. Kutu içinde işaret zaten ortalanmıştır
(sol/sağ 4 birim, üst/alt 10 birim); PNG'ler bu boşluğu içerir. Ek boşluk gerekirse en az bir "8 birim" daha ekleyin.

Dairesel kırpma yapan yerlerde (GitHub avatarı gibi) bu boşluk yetmez: köşeler çemberin dışında kalır
(örneğin `(60,10)` noktası merkezden 35,6 birim uzakta, yarıçap 32). Oralarda markayı %70 ölçekle
kare bir tuvale ortalanmış bir avatar türevi kullanın.

## Renkler

| Ad | Değer | Kullanım |
|---|---|---|
| Siyah | `#000000` | Açık zeminlerde tek işaret rengi |
| Beyaz | `#FFFFFF` | Koyu zeminlerde tek işaret rengi |
| Kart zemini | `#F4F3F0` | Yalnız `winforge-social-1280x640.svg` içinde |

Başka renk yoktur. Vurgu rengi (accent) ile boyamayın; marka rengi siyahtır.

## Kullanım

**Yapın**

- Açık zeminde `winforge-mark.svg` / siyah PNG, koyu zeminde `winforge-mark-white.svg`.
- Oranı koruyun; istediğiniz boyuta yalnızca orantılı ölçekleyin.
- GitHub README gibi hem açık hem koyu temada görünen yerlerde `<picture>` ile iki varyantı birlikte verin
  (örnek: `docs/LOGO_PLACEMENT.md`).
- İkon olarak `winforge.ico` (exe) veya uygun PNG'yi kullanın; SVG'yi kare kutuya tam oturtun.

**Yapmayın**

- Gradyan, gölge, ışıma, kabartma, doku, 3B, çerçeve, yuvarlatılmış köşe eklemeyin.
- İşareti döndürmeyin, eğmeyin, yatay/dikey esnetmeyin.
- Boynuzu (sol üstteki çıkıntı) kırpmayın, aynalayamayın; ortadaki pencere deliğini doldurmayın.
- Harf eklemeyin ("W" yazmayın), işaretin üstüne yazı bindirmeyin, daire/altıgen/kalkan içine almayın.
- Siyah varyantı koyu zemine, beyaz varyantı açık zemine koymayın.
- Dört kareli pencere düzenine benzetmeye çalışmayın (Microsoft logosu çağrışımı yasak).

## Sosyal önizleme kartı

`winforge-social-1280x640.svg`: 1280×640, zemin `#F4F3F0`, işaret 190 px yüksekliğinde (genişlik ~242 px)
ve `WinForge` kelime markası siyah dolgulu **path** olarak çizilmiştir (yazı tipi bağımlılığı yok).
Kelime markası `DejaVu Sans Bold` (özgür lisans, Bitstream Vera türevi) anahatlarından dönüştürülmüştür:
112 px, harf aralığı -%1,8.

GitHub sosyal önizleme alanı PNG/JPG/GIF kabul eder (SVG yüklenemez); yüklemeden önce bu SVG'yi
1280×640 PNG'ye çevirin (örneğin `magick -density 96 winforge-social-1280x640.svg winforge-social-1280x640.png`).

## Üretim

Bütün dosyalar tek bir ızgara geometrisinden türetilmiştir; `winforge-mark.svg` içindeki `d` yolu kaynaktır.
SVG'ler ImageMagick (MSVG) ile, PNG'ler 16× süper örnekleme + LANCZOS ile, ICO ise 256 px PNG'den
`magick ... -define icon:auto-resize=256,128,64,48,32,24,16` ile üretilmiştir.
`winforge.ico` dosyasını `scripts/make-icons.mjs` üretmez; o betik bileşen ikonlarını çizer.
