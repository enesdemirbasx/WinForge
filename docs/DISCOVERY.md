# M0 — Keşif Raporu (DISCOVERY)

Tarih: 29.12.2026 · Durum: M0 tamamlandı, özellik geliştirilmedi.

## 1. Kaynak künyesi

| Alan | Değer |
|---|---|
| Depo | `https://github.com/HuhDept/WinRust` |
| Sürüm | v0.9.0, commit `b2ee254` ("Release v0.9.0", 26.12.2026) |
| Edinme yolu | `git clone --depth 1 --branch v0.9.0` (yalnızca resmî GitHub deposu, §2.2) |
| Lisans | MIT OR Apache-2.0 (her crate aynı lisans) |
| Çalışma dalı | `work/w0-m0` (v0.9.0 üzerine açıldı, değişiklik yok) |
| İkili dosya | İndirilmedi, çalıştırılmadı (§2.3, §2.4) |

## 2. Lisans ve bildirim değerlendirmesi (§2.6, §2.7)

- `ANTHROPIC-AI-TRAINING-REFUSAL.md` (21.12.2026): WinForge ekibi **Anthropic'in model eğitimi, fine-tune,
  değerlendirme veya iyileştirme amaçlı** kullanımını reddediyor; "diğer şirketler ve bireyler lisans kapsamında
  kullanabilir" diyor.
- Değerlendirme: Bildirim model eğitimi/veri kazıma hakkındadır; geliştiricinin MIT/Apache-2.0 izniyle kodu
  klonlayıp kendi makinesinde bir kodlama aracıyla okuması ve geliştirmesi bildirimin yasakladığı kullanım değildir.
  Proje lisansı kullanım iznini açıkça veriyor.
- Uygulama: `LICENSE-MIT`, `LICENSE-APACHE`, `CONTRIBUTING.md`, `CONTRIBUTORS.md` dosyaları ve her crate'in
  `license = "MIT OR Apache-2.0"` alanı korunur. Hiçbir yeni üçüncü taraf kodu lisanssız eklenmez.

## 3. Depo büyüklüğü (yerel klon)

1.253 `.rs` dosyası, **267.296 satır Rust**. Dağılım:

| Dizin | Dosya | Satır | Rol |
|---|---:|---:|---|
| `plugins/topbar` | 404 | 80.289 | Görev çubuğu + reshell (en büyük bileşen) |
| `plugins/rust-explorer` | 230 | 44.803 | Dosya yöneticisi + masaüstü + kabuk |
| `plugins/rust-settings` | 111 | 20.618 | Ayarlar uygulaması |
| `common` | 107 | 19.936 | `winforge-common` ortak crate'i |
| `plugins/rtaskmgr-win32` | 79 | 15.422 | Görev yöneticisi |
| `vendor/rust-glass` | 40 | 14.415 | Liquid Glass renderer (ayrı proje) |
| `plugins/rust-search` | 52 | 12.085 | NTFS arama servisi (ayrı proje) |
| `plugins/wintools` | 66 | 11.508 | Notepad, Hesap Makinesi, kayıt defteri, olay görüntüleyici… |
| `src` | 64 | 9.863 | Kurulum aracı (`plugin-launcher`) |
| `plugins/view-bar-spotify` | 20 | 4.395 | Spotify parçacığı |
| `plugins/rusty-lyrics` | 18 | 2.726 | Spotify sözleri |
| `plugins/photoview` | 12 | 2.357 | Fotoğraf görüntüleyici |
| `plugins/rs-shell` | 11 | 1.965 | Kabuk yardımcısı |
| `plugins/rust-shortcuts` | 9 | 1.664 | Kısayol ayarları |
| `plugins/debloat` | 6 | 1.132 | Geri alınabilir Windows sadeleştirme |
| `plugins/rs-du` | 7 | 948 | Disk temizleyici |
| `plugins/wiztree` | 5 | 879 | Disk kullanım haritası |
| `plugins/oxid-settings` | 6 | 826 | Oxid dock ayarları (rust-glass) |
| `ReShell` | 4 | 389 | Güvenlik ağı (watchdog) |
| `plugins/purge` | 2 | 375 | Geri alınamaz uygulama kaldırma |
| `plugins/rs-wallpaper` | 2 | 298 | Canlı duvar kağıdı |
| `tools/winforge-sign` | 1 | 46 | Güncelleme imzalama aracı |

## 4. Araç zinciri ve doğrulama durumu

| Araç | Durum |
|---|---|
| rustc / cargo | **Kuruldu**: 1.101.0 (kullanıcı profili, `%USERPROFILE%\.cargo\bin`) — istenen ≥1.95, edition 2024 uyumlu |
| Python | 3.12.10 (ADR-0001 satır denetimi ve depo manifest denetimleri için) |
| MSVC linker | **Henüz doğrulanmadı** (ilk derlemede kontrol edilecek) |
| `scripts\check.ps1` / `build-all.ps1` | **Henüz çalıştırılmadı** — M1'in ilk işi |

## 5. Keşif yöntemi ve sınırlar

- Yerel klon üzerinden okundu: kök `AGENTS.md`, `Cargo.toml`, `payload.txt`, `ROADMAP.md`,
  `docs/agents/{architecture,gotchas,build-and-test,qa}.md`, `docs/known-issues.md`,
  `common/AGENTS.md`, `src/install/AGENTS.md`, `src/main.rs` (`PLUGINS` tablosu), `common/src/i18n.rs`,
  `common/src/style/mod.rs`, `src/cli.rs`, `scripts/` ve `.github/workflows/` listeleri.
- Canlı sistem değiştirilmedi: `install`, `uninstall`, `update`, `rollback`, `try`, `topbar`, `rs`,
  `rust-explorer --desktop` çalıştırılmadı. UAC isteminin geçildiği bir kurulum yapılmadı.
- Sanal makine yok: §3'teki "geliştirme ve ilk testler sanal makinede" kuralı için ayrı bir VM ortamı
  sağlanmadı; bu nedenle yalnızca kaynaktan derleme, birim testler ve pencere ekran görüntüsü betikleriyle
  doğrulama yapılabilir. Bu sınır raporlarda açıkça ayrı tutulur.

## 6. Keşif sonucu

- WinForge tek bir yükleyici (`plugin-launcher.exe` → `WinForge.exe`) ve onun içine gömülü bağımsız exe'lerden
  oluşan bir kabuk yenileme paketidir. Her bileşen ayrı exe; dosya, named pipe ve kayıt defteri üzerinden
  konuşurlar.
- Yükleyici 12 `PLUGINS` girdisi (+ topbar ile gelen `oxid-settings`, `rusty-lyrics`), `payload.txt` 19 exe listeler.
- Test altyapısı mevcut: kök pakette 24 ayrı `[[test]]` hedefi + workspace crate'lerinin birim testleri +
  `plugins/rust-search` kendi projesi.
- Orijinal kaynağın kendisi zaten talimatın istediği çoğu özelliği uygulamış durumda; görev, lisansı ve
  bildirimleri koruyarak bu depoyu derlenebilir, test edilebilir ve doğrulanabilir biçimde çalıştırmak,
  eksik veya boş kalan yerleri tamamlamak ve her adımı kanıtla raporlamaktır.
