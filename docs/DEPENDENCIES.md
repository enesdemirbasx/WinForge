# M0 — Bağımlılıklar (DEPENDENCIES)

## 1. Araç zinciri

| Araç | Gerekli | Kurulu / not |
|---|---|---|
| rustc / cargo | ≥ 1.95 (edition 2024, `sysinfo` nedeniyle) | 1.101.0 (rustup stable, `%USERPROFILE%\.cargo\bin`) |
| Rust target | `x86_64-pc-windows-msvc` | Varsayılan; MSVC linker M1 derlemesinde doğrulanacak |
| clippy | `cargo clippy` (uyarılar hata) | rustup `default` profiliyle gelir; doğrulanacak |
| Python | ≥ 3.10 | 3.12.10 (`scripts/check-adr-lines.py`, `check-store-manifest.py`, `check-zh-tw.py`) |
| PowerShell 5.1+ | Betikler | Windows 11'de mevcut |
| Git | Klon | Mevcut |

## 2. Cargo projeleri

- **Workspace** (kök `Cargo.toml`): 20 üye + kök paket `plugin-launcher`.
  Üyeler: `common`, `ReShell`, `plugins/{topbar, rtaskmgr-win32, rs-du, rust-explorer, rust-explorer/picker,
  rs-shell, rs-wallpaper, wiztree, photoview, view-bar-spotify, rusty-lyrics, debloat, purge, rust-settings,
  rust-shortcuts, wintools, oxid-settings}`, `tools/winforge-sign`.
- **Ayrı projeler**: `plugins/rust-search` (`panic = "unwind"`), `vendor/rust-glass` (wgpu/winit).

## 3. Dış crate'ler (Cargo.toml taraması)

| Crate | Sürüm | Nerede | Amaç |
|---|---|---|---|
| `windows` | 0.62 | kök, common (feature), photoview, wintools, rtaskmgr | WinRT/Win32 tür güvenli API'ler |
| `windows-sys` | 0.61.2 | neredeyse tüm crate'ler | Ham Win32 FFI |
| `windows-core` | 0.62 (opsiyonel) | common | WinRT COM |
| `winapi` | 0.3 | rtaskmgr-win32 | eski Win32 sabitleri/çağrıları (64-bit maske notu var) |
| `native-windows-gui` | 1.0.13 | rtaskmgr-win32 | pencere/tepsi/DPI |
| `sysinfo` | 0.40.3 | rtaskmgr-win32 | süreç/sistem/disk bilgisi (Rust 1.95 zorlayıcısı) |
| `ed25519-dalek` | 3.0.0 | kök (update), winforge-sign | imzalı manifest |
| `sha2` | 0.10.8 | kök, common, winforge-sign | SHA-256 |
| `embed-resource` | 3 (build) | kök ve eklentiler | exe gömme, bildirim, ikon |
| `miniz_oxide`, `zip` 9.8.1, `quick-xml` 0.41 | — | common | sıkıştırma, arşiv, XML (Office) |
| `image` | 0.25 | oxid-settings | jpeg/png/bmp/webp |
| `rust-glass` (yerel) | 0.4.0 | oxid-settings, topbar | Liquid Glass renderer |
| `wgpu` 30, `winit` 0.30.13, `accesskit` 0.25, `cosmic-text` 0.19, `zeno` 0.3.3, `bytemuck` 1.25, `pollster` 1, `arboard` 3, `unicode-segmentation` 1, `log` 0.4 | — | vendor/rust-glass | GPU arayüz, metin, erişilebilirlik |
| `getrandom` | 0.2.15 | winforge-sign | anahtar üretimi |
| `rhai` | 1.27.0 (`default-features=false`: std, sync, no_module, no_custom_syntax) | rust-search | mod sistemi betik sandbox'ı |
| `sevenz-rust2` | 0.25.0 (`util, ppmd, bzip2, deflate`) | rust-explorer (dev-dep de) | 7z arşiv okuma/yazma |
| `zip` | 9.8.1 (deflate) | common; rust-explorer dev-dep | ZIP yardımcı (kendi motor `zipx/` yanında) |
| `image-webp` | 0.2.5 | topbar | WebP duvar kağıdı/önizleme |
| `serde_json` | 1 (preserve_order) | topbar | JSON (medya/ayar/hava durumu modu) |
| `pinyin` | 0.11 | topbar | Çince arama (pinyin) |
| `dhat` | 0.3 (opsiyonel, `dhat` feature) | topbar | bellek profili |
| `windows-core` | 0.62 (common, rs-wallpaper), 0.101 (view-bar-spotify) | — | WinRT/COM |
| `windows-numerics` | 0.101 | view-bar-spotify | Direct2D/DirectWrite sayı türleri |
| `regex-lite` | 0.1 | view-bar-spotify | mini oynatıcı düğmesini 74 dilde bulma |
| `windows` | 0.101 | view-bar-spotify | WinRT Media, D2D, DWrite, MFPlay |

Tüm workspace `Cargo.toml` dosyaları bu turda okundu (`common`, `ReShell`, `tools/winforge-sign`, kök ve 17
eklenti); `plugins/rust-search` ve `plugins/rust-glass` ayrı proje olarak okundu. Kalan iş: M1'de
`cargo tree` ile geçişli (transitive) crate listesi ve lisanslarının çıkarılması.
`view-bar-spotify` `publish=false` ve lisans alanı yok (birinci taraf).

## 4. Lisans uyumu

- Tüm birinci taraf crate'ler `MIT OR Apache-2.0`. Dış crate'lerin lisansları `cargo deny`/`cargo tree`
  ile M1'de listelenecek; MIT/Apache/BSD uyumlu olanlar korunur, GPL/proprietary bağımlılık bulunursa
  raporlanır.
- `vendor/rust-glass`: `MIT OR Apache-2.0`, kaynak `MasterKPG/rust-glass` (yerel kopya).
- **Geçişli lisans envanteri (M1, `cargo tree --locked --format "{p}|{l}"`):**
  - Workspace: 289 satır (yinelenenlerle) → ağırlıklı `MIT OR Apache-2.0` / `MIT` / `Apache-2.0`; ayrıca
    `BSD-2/3-Clause`, `Zlib`, `Unicode-3.0`, `BSL-1.0`, `ISC`, `CC0-1.0`, `0BSD`, `bzip2-1.0.6`,
    `Unlicense`. Copyleft: yalnız `self_cell 1.3.0` → `Apache-2.0 OR GPL-2.0-only` (Apache-2.0 seçilir).
  - `plugins/rust-search` (ayrı `Cargo.lock`): 104 satır → ağırlıklı `MIT OR Apache-2.0`; copyleft:
    `smartstring 1.0.1` → `MPL-2.0+` (dosya düzeyinde; Rhai bağımlılığı, değiştirilmeden kullanılırsa uyumlu).
  - Lisans alanı boş iki birinci taraf workspace paketi: `oxid-settings`, `view-bar-spotify` (`publish=false`).
  - GPL/AGPL/proprietary zorunlu bağımlılık bulunmadı.

## 5. Çalışma zamanı bağımlılıkları (hedef sistem)

- Windows 10/11 x64 (bu oturum); ARM64 kaynaktan derlenebilir (ROADMAP) — doğrulanmadı.
- Statik CRT (README: "static CRT"), ek çalışma zamanı kurulumu gerekmez.
- Bazı özellikler donanıma bağlı: Vulkan GPU (yoksa rust-glass yazılım yoluna düşer, `common::vulkan`),
  Core Audio, WLAN API, Bluetooth, WIC.
- Kurulum için yönetici yetkisi; geri dönüşüm noktası oluşturma (sistem özelliğine bağlı).
