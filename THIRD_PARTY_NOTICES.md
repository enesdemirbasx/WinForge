# Third-Party Notices / Üçüncü Taraf Bildirimleri

WinForge **MIT OR Apache-2.0** lisansı altında yayımlanır (`LICENSE-MIT`, `LICENSE-APACHE`).
Bu dosya, WinForge'un kullandığı üçüncü taraf bileşenleri ve lisanslarını özetler; bağlayıcı metin her bileşenin
kendi lisans dosyasıdır.

## Köken

WinForge, HuhDept'in **WinRust** projesinin (MIT OR Apache-2.0) değiştirilmiş bir çatalıdır (fork). Özgün telif ve
lisans bildirimleri `LICENSE-MIT`, `LICENSE-APACHE` ve `CONTRIBUTORS.md` içinde korunmuştur.

## Rust bağımlılıkları (crate)

Sürümler ve tam kaynak adresleri `Cargo.lock` içindedir. Başlıca bağımlılıklar:

| Crate | Kullanıldığı yer | Lisans |
|---|---|---|
| `windows`, `windows-sys`, `windows-core`, `windows-numerics`, `winapi` | Win32 API çağrıları (tüm eklentiler) | MIT OR Apache-2.0 (winapi: MIT OR Apache-2.0) |
| `image`, `image-webp` | MediaForge ve PhotoView görsel kodlama/çözme | MIT OR Apache-2.0; image-rs ek lisanslar (bazı kodlayıcılar Apache-2.0/MIT/Zlib) |
| `wgpu`, `winit`, `cosmic-text`, `accesskit`, `arboard`, `bytemuck`, `pollster`, `log`, `unicode-segmentation`, `zeno` | `rust-glass` (ayarlar/topbar arayüzü, `vendor/rust-glass`) | MIT OR Apache-2.0 (bazıları Apache-2.0 veya MIT) |
| `native-windows-gui`, `sysinfo`, `winforge-picker`, `dhat` | `rtaskmgr-win32`, Performans Merkezi | MIT; sysinfo MIT; NG: MIT |
| `rhai` | `rust-search` betik motoru | MIT OR Apache-2.0 |
| `sevenz-rust2`, `zip` | Arşiv desteği (`rust-explorer`, `common`) | MIT OR Apache-2.0 |
| `quick-xml`, `miniz_oxide` | XML ve sıkıştırma | MIT OR Apache-2.0 / MIT OR Zlib OR Apache-2.0 |
| `ed25519-dalek`, `getrandom`, `sha2` | Güncelleme imzası doğrulama, özet hesaplama, rastgelelik | MIT OR Apache-2.0 (BSD-3-Clause, MIT, Unlicense parçaları içerebilir) |
| `embed-resource` | Derleme zamanı kaynak gömme (ikon, manifest) | MIT |
| `pinyin`, `regex-lite` | topbar / view-bar-spotify | MIT; regex-lite MIT OR Apache-2.0 |
| `eframe`/`egui` soyundan gelen kod | `vendor/rust-glass` içindeki türetilmiş dosyalar kendi başlıklarındaki lisansı taşır | MIT OR Apache-2.0 |

Her crate'in tam lisans metni kendi paketinde (`LICENSE*` / `Cargo.toml` `license` alanı) ve crates.io'da bulunur.

## FFmpeg (gömülü değildir)

MediaForge ses ve video işleri için **sistemde kurulu** `ffmpeg.exe` / `ffprobe.exe` dosyalarını çağırır
(arama sırası: `WINFORGE_FFMPEG`, `%ProgramFiles%\WinForge\ffmpeg`, `PATH`). WinForge bu programları içermez ve
dağıtmaz. FFmpeg, kullanılan derlemeye göre LGPL-2.1+ veya GPL-2.0+ lisanslıdır; kurulum ve lisans şartları
kullanıcının kendi FFmpeg derlemesine tabidir.

## Sistem bileşenleri

WinForge, Windows SDK başlıkları ile çalışır; Windows işletim sisteminin kendisi veya Microsoft'un araçları yeniden
dağıtılmaz. WinForge'u çatallarken eklenen kaynak dosyalar da MIT OR Apache-2.0 altında sunulur.
