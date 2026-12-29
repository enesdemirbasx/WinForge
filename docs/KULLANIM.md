# WinRust Kullanım Kılavuzu

Bu depo, HuhDept/WinRust v0.9.0 (`b2ee254`) kaynağından MSVC ile derlenen ve otomatik testleri
(3109 passed / 0 failed / 55 ignored) geçen çalışma ağacını içerir. Aşağıda derleme, kurulum, geri alma
ve kendi GitHub hesabınıza yükleme adımları vardır.

## 1. Ön gereksinimler

- Windows 11 x64.
- Rust 1.95 veya üzeri (`rustup`, `stable-x86_64-pc-windows-msvc`). Bu depoda `rustup override` yoktur;
  araç zinciri aktifse `rustc -V` ile sürümü doğrulayın.
- Visual Studio 2022 Build Tools (C++ iş yükü) ve Windows 11 SDK (10.0.26100.0 bu makinede kuruludur).
- Git (yalnız GitHub'a yüklemek için).

## 2. Derleme ve doğrulama

```powershell
# Tam doğrulama: clippy (uyarılar hata) + tüm testler, iki proje
powershell -NoProfile -File scripts\check.ps1

# Release derleme: payload\ ve target\release\plugin-launcher.exe
powershell -NoProfile -File scripts\build-all.ps1
```

Çıktılar:

- Tek yükleyici: `target\release\plugin-launcher.exe` (bileşenler içine gömülüdür; kurulumda `WinRust.exe`).
- Arama ikilileri: `plugins\rust-search\target\release\rs.exe` ve `rs-launcher.exe`.
- SHA-256 manifesti: `target\release\SHA256SUMS.txt` (`sha256sum -c target/release/SHA256SUMS.txt`).

Kod imzalama sertifikası yoktur: exe imzasızdır, Windows SmartScreen "bilinmeyen yayımcı" uyarısı gösterebilir.
Bu uyarıyı gizleyecek bir şey yapılmamıştır (talimat §19).

## 3. Kurulum

Yükleyici yönetici yetkisi ister (`requireAdministrator`). **Uzun süreli kullanım için sanal makinede deneyin.**

```powershell
# Önce ne değişeceğini gör (salt okunur)
plugin-launcher.exe install topbar --dry-run --json
plugin-launcher.exe install all --dry-run --json

# Kur (yönetici PowerShell)
plugin-launcher.exe install all --yes
plugin-launcher.exe install topbar rust-settings --yes

# Listele
plugin-launcher.exe list

# 15 dakika boyunca denemeden çalıştır (kayıt/servis/görev bırakmaz)
plugin-launcher.exe try 15
```

GUI: `plugin-launcher.exe` dosyasını çift tıklayın; bileşenleri onay kutularıyla seçersiniz.

Bileşen grupları (`src/main.rs` `PLUGINS`):

- **Bulk (varsayılan kuruluma girer):** `rust-search` (`rs`), `rtaskmgr-win32`, `topbar`, `rust-explorer`,
  `wiztree`, `photoview`, `rust-settings`, `rust-shortcuts`.
- **Tek tek, açık onay ister (`bulk = false`):** `rust-explorer-app`, `wintools`, `debloat`, `purge`.
  `all` bunları içermez.
- **Kurulum sırası:** `topbar` → `rust-explorer`; kaldırma ters sıradadır.
- **Explorer değişimi opt-in'dir:** `rectx` kullanmadıkça Windows Explorer devre dışı bırakılmaz; varsayılan
  Explorer olarak kalır. `rust-explorer-app` yalnız uygulamayı kurar.

## 4. Güncelleme, kaldırma ve geri alma

```powershell
plugin-launcher.exe update --yes            # imzalı manifest + SHA-256 doğrulaması
plugin-launcher.exe uninstall topbar --yes
plugin-launcher.exe rollback --yes          # ters sırada tüm eklentileri kaldırır
```

Her bileşen değişiklikten önce eski değerini `Program Files\WinRust\journal\<eklenti>.txt` dosyasına yazar;
kaldırmada `journal().undo()` ile geri yükler. Kurulum ortasında hata olursa eklenti otomatik kaldırılır.
Geri dönüşü olmayan bileşenler (`purge`, `debloat`) özellikle işaretlidir, varsayılan olarak kapalıdır ve
onay ister.

## 5. Ayar uygulaması (rust-settings)

18 bölüm: Görüntü, Ses, Güç/Pil/Depolama, Ağ, Bluetooth, Uygulamalar, Varsayılan uygulamalar, Windows Update,
Kişiselleştirme, Duvar kağıdı/Kilit ekranı, Topbar, Sağ tık menüsü, Güvenlik, Kısayollar, WinRust güncelleme,
Sistem, Gizlilik, Hakkında. `Win+I` ve `ms-settings:` yönlendirmesi desteklenir.

Dil: `settings` içinde veya `common/src/i18n.rs` `Lang` ile 15 dil (en, ru, ja, pt, zh, cs, es, de, fr, tr,
zh-TW, ko, uk, ar, pl). Türkçe ve Lehçe tamdır; eksik anahtar İngilizceye düşer. Arapça için `WS_EX_LAYOUTRTL`
pencere aynalaması uygulanır; özel çizimli metin hizaları tümüyle gözden geçirilmemiştir.

Temalar: `common/src/style/mod.rs` 14 stil (Normal, Terminal, Dock, Tiling, Road, Ruby, Win98, Win7, Win7Dark,
Win11Light, Win11Dark, Mac/Oxid, Sakura, Lagoon). Seçim `style.txt` üzerinden yapılır.

## 6. Kendi GitHub hesabınıza yükleme

Bu depoda `gh` komutu ve kayıtlı GitHub oturumu yoktu; değişiklikler yerel `work/w0-m0` dalına **kaydedildi**,
uzak depoya **gönderilmedi**. Önce GitHub'da boş bir depo oluşturun (ör. `WinRust`), sonra:

```powershell
cd C:\Users\enesd\Projeler\winrust

# 1) Kendi deponuzu uzak adres olarak ekleyin (KULLANICI_ADINIZ yerine sizin GitHub kullanıcı adınız)
git remote add mine https://github.com/KULLANICI_ADINIZ/WinRust.git

# 2) Dalı gönderin (ilk gönderimde GitHub oturumu açılır)
git push -u mine work/w0-m0
```

`gh` CLI kuruluysa tek adımda:

```powershell
gh auth login
gh repo create KULLANICI_ADINIZ/WinRust --private --source . --push
```

Notlar:

- Depo MIT OR Apache-2.0 lisanslıdır; çatal (fork) olarak telif ve lisans bildirimleri korunmuştur.
- `target\` ve `payload\*.exe` `.gitignore` kapsamındadır; derleme çıktıları depoya girmez.
- `origin` uzak adresi HuhDept/WinRust olarak duruyor; ona göndermeyin, kendi deponuzu `mine` adıyla ekleyin.

## 7. Bilinen sınırlar (dürüst durum)

- Gerçek Windows uçtan uca testler (20 başlık): VM + yönetici gerekir; canlı ana makinede uygulanmadı.
- `rs.exe` MFT araması yönetici ister; yönetici olmadan `C: açılamadı (hata 2)`.
- Windows Search karşılaştırması bu makinede `0x80040E55` verdi.
- ARM64 derlemesi doğrulanmadı (x64 makine).
- RTL aynalama kısmi; topbar D2D yüzeyi bilinçli olarak hariç.
- Performans: pencere açılışları, bellek ve CPU `docs/PERFORMANCE.md` içinde; README benchmark iddiaları
  (8.340 vs 45 ms vb.) bu makinede doğrulanmadı.
- Ayrıntılar: `docs/FINAL_PARITY_REPORT.md` (SON KARAR: KISMEN TAMAMLANDI), `docs/TEST_MATRIX.md`,
  `docs/ROADMAP.md`.
