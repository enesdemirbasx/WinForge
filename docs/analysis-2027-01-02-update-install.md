# Güncelleme / Kurulum Analizi (02.01.2027)

Kapsam: `src/update/*`, `src/install/*`, `src/task.rs`, `scripts/{publish,release,build-*}.ps1`.

## Bulgular ve Durum

| # | Önem | Konum | Sorun | Durum |
|---|---|---|---|---|
| H1 | High | `scripts/publish.ps1`, `scripts/release.ps1` | Origin `enesdemirbasx/WinForge`, dal `main` sabit; `gh` yok; `publish.ps1` hatası `release.ps1`'i durdurmuyordu | **Düzeltildi**: `-Remote` / `-Branch` parametreleri (varsayılan origin/main), `$LASTEXITCODE` kontrolü. `gh release create` adımı çalışma ortamında yok; v0.9.1 sürümü elle yüklenecek |
| M1 | Medium | `src/update/settings.rs:202` | `marker_outdated(&s, current())` argüman sırası ters | **Düzeltildi** → `marker_outdated(current(), &s)` |
| M2 | Medium | `src/update/engine.rs:192` | Hiç dosya güncellenmediği halde `version.txt` yazılıyordu | **Düzeltildi**: `!done.is_empty()` şartı eklendi |
| M3 | Medium (PLAUSIBLE) | `src/update/watch.rs`, `app.manifest` | SYSTEM görevi `--notify`'i kullanıcı oturumunda başlatamayabilir (740) | Açık; canlı güncelleme testinde gözlenecek |
| M4 | Medium (PLAUSIBLE) | `manifest.rs:77`, `engine.rs:181`, `release.ps1:27` | Boşluklu adlar (`Task manager.exe`) GitHub varlığında noktaya döner | Açık: `release.ps1` yalnız `WinForge.exe` yüklüyor; eklenti varlığı yüklenmiyor, etkilenmiyor. Gelecekte adlar normalize edilmeli |
| L1 | Low | `watch.rs:64` | `history::record` kilidin dışında | Açık |
| L2 | Low | `locks.rs:11` | `CreateMutexW` hatası ile "başka güncelleme" aynı `None` | Açık |
| L3 | Low | `release_targets.rs:128`, `updates.rs:241` | Her 403 "rate limit" sayılıyor | Açık |
| L4 | Low (PLAUSIBLE) | `release_targets.rs:101` | SYSTEM proxy kendi HKCU'suna bakabiliyor | Açık |
| L5 | Low | `settings.rs:74-122` | Kaldırmada `%ProgramData%\WinForge` ve `%ProgramData%\plugin-launcher` artıkları kalıyor | Açık |
| L6 | Low | `apply.rs:121` | `swapped_self` mesajında `"WinForge.exe"` araması | Açık |
| L7 | Low (PLAUSIBLE) | `update_view.rs`, `updater_ui`, `rust-settings/winforge_updates.rs` | Güncelleme durumu metinleri tutarsız | Açık |
| L8 | Low | `src/task.rs:109-134` | `exists()` her hatayı "yok" sayıyor | Açık |
| L9 | Low | `src/cli.rs`, `src/install/mod.rs:222` | Argo / ifadeli kullanıcı metinleri | **Düzeltildi**: `src/cli.rs` "zaten inik aslanım", "inik değil (indirmeyi kullansana :( )", "inik değil", "Bütün pluginler yok olacak…" ve `src/install/mod.rs:222` "yok edildi 💥" → sade Türkçe |
| L10 | Low | `docs/DEEP_IMPROVEMENT_PLAN.md:37` | Yanlış dosya yolu | Açık |

Critical bulgu yok.

## Akış Özeti

- `fetch_manifest` (txt → sig → Ed25519 doğrulama → `parse`) → `needs_update` (sha256) → `swap_all` (`.new` kopya, çalışan exe `.old<zaman>` yeniden adlandırma, hata halinde geri alma).
- `autoupdate` (`AutoUpdate == 0` kapalı; kilit alınamazsa "zaten çalışıyor"), `autoupdate now` (onay kutusu, varsayılan Hayır), `autoupdate watch` (zamanlanmış görev `PT1H`, SYSTEM, `HighestAvailable`, `IgnoreNew`, `RunOnlyIfNetworkAvailable`, `PT2H`).
- `rollback --yes` ARP kaldırma komutu olarak kayıtlı.
- Yeni imza anahtarı 02.01.2027'de üretildi; eski v0.9.0 derlemesi eski açık anahtarı gömdüğü için yeni anahtarla imzalanmış v0.9.1 manifestini doğrulayamaz → önce kaldır/yeniden kur gerekir.
